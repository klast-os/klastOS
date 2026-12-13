// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `ScriptActor`: isolated cooperative execution actor for **KlastScript** (`.ks`) programs
//! and interactive `repl` sessions.
//!
//! Executes at most [`DEFAULT_STEP_BUDGET`] (`256`) bytecode instructions per scheduler turn
//! before yielding via [`Message::ScriptStep`], keeping UART, `CompositorActor`, `Ctrl+C`, and
//! `kill <actor_id>` responsive even when running infinite loops (`while true do end`).

use alloc::format;
use alloc::string::String;
use alloc::vec;

use klastos_gfx::{GeoPrimitive, Rect};
use klastos_hal::{DhtModel, PinLevel, PinMode};
use klastos_kernel::{
    Actor, ActorId, Context, DrawList, GpioCmd, GpioEvent, Message, ScriptDialogRequest,
    ScriptDialogResponse, StorageCmd, StorageEvent, SystemCmd, WindowId, WmAction,
};
use klastos_klastscript::{
    CanvasOp, DEFAULT_STEP_BUDGET, ExecutionState, HostRequest, KlastScriptVm, Program,
    ScriptError, Value, VmStepOutcome,
};

use crate::compositor::COMPOSITOR_ACTOR_NAME;
use crate::gpio::GPIO_ACTOR_NAME;
use crate::storage::STORAGE_ACTOR_NAME;

/// Symbolic actor directory name registered for `.ks` file execution actors.
pub const SCRIPT_ACTOR_NAME: &str = "kscript";

/// Symbolic actor directory name registered for interactive KlastScript REPL actors.
pub const REPL_ACTOR_NAME: &str = "ks-repl";

const MAX_RETAINED_CANVAS_COMMANDS: usize = 1_024;
const DEFAULT_CANVAS_BG: u32 = 0x0D1117;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GpioWaitKind {
    Unit,
    ReadLevel,
    OledInit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WaitState {
    Idle,
    Running,
    Sleeping { deadline_us: u64 },
    WaitingInput { numeric: bool },
    WaitingDialog,
    WaitingGpio(GpioWaitKind),
    WaitingStorage { is_read: bool },
    WaitingCanvasOpen,
}

/// Isolated KlastOS actor hosting a [`KlastScriptVm`] instance.
pub struct ScriptActor {
    actor_name: &'static str,
    script_label: String,
    initial_program: Option<Program>,
    repl_mode: bool,
    background: bool,
    console_owner: Option<ActorId>,
    step_budget: usize,
    vm: KlastScriptVm,
    wait_state: WaitState,
    active_tone_pin: Option<u8>,
    pending_input_prompt: String,
    step_queued: bool,
    canvas_window: Option<WindowId>,
    canvas_win_w: u32,
    canvas_win_h: u32,
    geo_forwarded: bool,
    retained_draw_list: DrawList,
    canvas_dirty: bool,
}

impl ScriptActor {
    /// Constructs a [`ScriptActor`] to execute a parsed `.ks` file once upon [`Message::Bootstrap`].
    pub fn new_file(
        script_label: impl Into<String>,
        program: Program,
        console_owner: Option<ActorId>,
        background: bool,
    ) -> Self {
        let mut retained = DrawList::new();
        retained.clear(DEFAULT_CANVAS_BG);
        Self {
            actor_name: SCRIPT_ACTOR_NAME,
            script_label: script_label.into(),
            initial_program: Some(program),
            repl_mode: false,
            background,
            console_owner,
            step_budget: DEFAULT_STEP_BUDGET,
            vm: KlastScriptVm::new(),
            wait_state: WaitState::Idle,
            active_tone_pin: None,
            pending_input_prompt: String::new(),
            step_queued: false,
            canvas_window: None,
            canvas_win_w: 480,
            canvas_win_h: 360,
            geo_forwarded: false,
            retained_draw_list: retained,
            canvas_dirty: false,
        }
    }

    /// Constructs a persistent interactive REPL [`ScriptActor`] evaluated via [`Message::ScriptEvalLine`].
    pub fn new_repl(console_owner: ActorId) -> Self {
        let mut retained = DrawList::new();
        retained.clear(DEFAULT_CANVAS_BG);
        Self {
            actor_name: REPL_ACTOR_NAME,
            script_label: String::from("<repl>"),
            initial_program: None,
            repl_mode: true,
            background: false,
            console_owner: Some(console_owner),
            step_budget: DEFAULT_STEP_BUDGET,
            vm: KlastScriptVm::new(),
            wait_state: WaitState::Idle,
            active_tone_pin: None,
            pending_input_prompt: String::new(),
            step_queued: false,
            canvas_window: None,
            canvas_win_w: 480,
            canvas_win_h: 360,
            geo_forwarded: false,
            retained_draw_list: retained,
            canvas_dirty: false,
        }
    }

    fn emit_text(&self, text: String, awaiting_input: bool, ctx: &mut Context<'_>) {
        if text.is_empty() && !awaiting_input {
            return;
        }
        if let Some(owner) = self.console_owner {
            if ctx
                .send(
                    owner,
                    Message::ScriptOutput {
                        from: ctx.self_id(),
                        text: text.clone(),
                        awaiting_input,
                    },
                )
                .is_ok()
            {
                return;
            }
        }
        if !text.is_empty() {
            ctx.emit_console(text);
        }
    }

    fn drain_vm_outputs(&mut self, ctx: &mut Context<'_>) {
        if let Some(out) = self.vm.take_output() {
            self.emit_text(out, false, ctx);
        }

        if self.vm.has_pending_canvas_ops() {
            self.geo_forwarded = false;
            let ops = self.vm.take_canvas_ops();
            for op in ops {
                match op {
                    CanvasOp::Clear { color } => {
                        self.retained_draw_list.commands.clear();
                        self.retained_draw_list.clear(color);
                    }
                    CanvasOp::FillRect { x, y, w, h, color } => {
                        if self.retained_draw_list.commands.len() < MAX_RETAINED_CANVAS_COMMANDS {
                            self.retained_draw_list
                                .fill_rect(Rect::new(x, y, w, h), color);
                        }
                    }
                    CanvasOp::DrawBorder { x, y, w, h, color } => {
                        if self.retained_draw_list.commands.len() < MAX_RETAINED_CANVAS_COMMANDS {
                            self.retained_draw_list
                                .draw_border(Rect::new(x, y, w, h), color);
                        }
                    }
                    CanvasOp::DrawText { x, y, text, color } => {
                        if self.retained_draw_list.commands.len() < MAX_RETAINED_CANVAS_COMMANDS {
                            self.retained_draw_list.draw_text(x, y, text, color, None);
                        }
                    }
                }
            }
            self.canvas_dirty = true;
        }

        if self.vm.take_tui_canvas_shown() {
            self.geo_forwarded = true;
            if self.canvas_window.is_some() {
                self.rebuild_geo_pixel_draw_list();
                self.canvas_dirty = true;
            }
        }
    }

    /// Projects the VM's plane-geometry [`TuiCanvas`] primitives onto `self.retained_draw_list`
    /// at full graphical pixel resolution whenever a `CompositorActor` window is active.
    fn rebuild_geo_pixel_draw_list(&mut self) {
        let tc = self.vm.tui_canvas();
        let cw = tc.width().max(1);
        let ch = tc.height().max(1);
        let avail_w = self.canvas_win_w.saturating_sub(32).max(64);
        let avail_h = self.canvas_win_h.saturating_sub(48).max(64);
        let scale = (avail_w / cw).min(avail_h / ch).clamp(2, 8) as i32;

        let plot_w = (cw as i32) * scale;
        let plot_h = (ch as i32) * scale;
        let pad_x = ((self.canvas_win_w as i32).saturating_sub(plot_w) / 2).max(8);
        let pad_y = ((self.canvas_win_h as i32).saturating_sub(plot_h) / 2).max(20);

        let mut dl = DrawList::with_capacity(tc.primitives().len() * 4 + 8);
        dl.clear(0x090E17);
        dl.fill_rect(
            Rect::new(pad_x as u32, pad_y as u32, plot_w as u32, plot_h as u32),
            0x0D1624,
        );
        dl.draw_border(
            Rect::new(
                (pad_x - 1).max(0) as u32,
                (pad_y - 1).max(0) as u32,
                (plot_w + 2) as u32,
                (plot_h + 2) as u32,
            ),
            0x1E3A5F,
        );

        for prim in tc.primitives() {
            match prim {
                GeoPrimitive::Axes {
                    origin_px,
                    origin_py,
                    step,
                } => {
                    let ox = pad_x + origin_px * scale;
                    let oy = pad_y + origin_py * scale;
                    dl.draw_line(pad_x, oy, pad_x + plot_w - 1, oy, 0x334155);
                    dl.draw_line(ox, pad_y, ox, pad_y + plot_h - 1, 0x334155);

                    let tick_px = (*step).max(2) * scale;
                    let mut tx = ox + tick_px;
                    while tx < pad_x + plot_w {
                        dl.draw_line(tx, oy - 3, tx, oy + 3, 0x64748B);
                        tx += tick_px;
                    }
                    let mut txn = ox - tick_px;
                    while txn >= pad_x {
                        dl.draw_line(txn, oy - 3, txn, oy + 3, 0x64748B);
                        txn -= tick_px;
                    }
                    let mut ty = oy + tick_px;
                    while ty < pad_y + plot_h {
                        dl.draw_line(ox - 3, ty, ox + 3, ty, 0x64748B);
                        ty += tick_px;
                    }
                    let mut tyn = oy - tick_px;
                    while tyn >= pad_y {
                        dl.draw_line(ox - 3, tyn, ox + 3, tyn, 0x64748B);
                        tyn -= tick_px;
                    }
                    dl.draw_text(
                        (pad_x + plot_w - 14).max(0) as u32,
                        (oy + 4).max(0) as u32,
                        "X",
                        0x94A3B8,
                        None,
                    );
                    dl.draw_text(
                        (ox + 6).max(0) as u32,
                        (pad_y + 2).max(0) as u32,
                        "Y",
                        0x94A3B8,
                        None,
                    );
                    dl.draw_text(
                        (ox - 12).max(0) as u32,
                        (oy + 4).max(0) as u32,
                        "0",
                        0x64748B,
                        None,
                    );
                }
                GeoPrimitive::Line {
                    px1,
                    py1,
                    px2,
                    py2,
                } => {
                    dl.draw_line(
                        pad_x + px1 * scale,
                        pad_y + py1 * scale,
                        pad_x + px2 * scale,
                        pad_y + py2 * scale,
                        0x38BDF8,
                    );
                }
                GeoPrimitive::Circle { pcx, pcy, radius } => {
                    dl.draw_circle(
                        pad_x + pcx * scale,
                        pad_y + pcy * scale,
                        radius * scale,
                        0x34D399,
                    );
                }
                GeoPrimitive::Point { px, py, label } => {
                    let sx = pad_x + px * scale;
                    let sy = pad_y + py * scale;
                    dl.fill_rect(
                        Rect::new((sx - 2).max(0) as u32, (sy - 2).max(0) as u32, 5, 5),
                        0xFBBF24,
                    );
                    if !label.is_empty() {
                        dl.draw_text(
                            (sx + 6).max(0) as u32,
                            (sy - 14).max(0) as u32,
                            label.clone(),
                            0xF8FAFC,
                            None,
                        );
                    }
                }
            }
        }
        self.retained_draw_list = dl;
    }

    fn flush_canvas_if_dirty(&mut self, ctx: &mut Context<'_>) {
        if !self.canvas_dirty {
            return;
        }
        let Some(win_id) = self.canvas_window else {
            return;
        };
        let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME) else {
            return;
        };
        if ctx
            .send(
                comp_id,
                Message::SubmitDrawList {
                    window_id: win_id,
                    draw_list: self.retained_draw_list.clone(),
                },
            )
            .is_ok()
        {
            self.canvas_dirty = false;
        }
    }

    fn close_canvas_window(&mut self, ctx: &mut Context<'_>) {
        if let Some(win_id) = self.canvas_window.take()
            && let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME)
        {
            let _ = ctx.send(
                comp_id,
                Message::WmCommand {
                    reply_to: None,
                    action: WmAction::CloseWindow(win_id),
                },
            );
        }
        self.canvas_dirty = false;
    }

    fn silence_active_tone(&mut self, ctx: &mut Context<'_>) {
        if let Some(pin) = self.active_tone_pin.take()
            && let Some(gpio_id) = ctx.lookup_actor(GPIO_ACTOR_NAME)
        {
            let _ = ctx.send(
                gpio_id,
                Message::GpioRequest {
                    reply_to: ctx.self_id(),
                    cmd: GpioCmd::StopTone { pin },
                },
            );
        }
    }

    fn send_gpio_request(
        &mut self,
        cmd: GpioCmd,
        kind: GpioWaitKind,
        ctx: &mut Context<'_>,
    ) {
        let Some(gpio_id) = ctx.lookup_actor(GPIO_ACTOR_NAME) else {
            let err = self
                .vm
                .fail_host_call("'gpio' service actor is not running");
            self.report_error(&err, ctx);
            return;
        };
        if ctx
            .send(
                gpio_id,
                Message::GpioRequest {
                    reply_to: ctx.self_id(),
                    cmd,
                },
            )
            .is_ok()
        {
            self.wait_state = WaitState::WaitingGpio(kind);
        } else {
            self.active_tone_pin = None;
            let err = self.vm.fail_host_call("failed to contact GpioActor");
            self.report_error(&err, ctx);
        }
    }

    fn schedule_next_step(&mut self, ctx: &mut Context<'_>) {
        if !self.step_queued {
            if ctx.send(ctx.self_id(), Message::ScriptStep).is_ok() {
                self.step_queued = true;
            }
        }
    }

    fn report_error(&mut self, err: &ScriptError, ctx: &mut Context<'_>) {
        self.drain_vm_outputs(ctx);
        self.flush_canvas_if_dirty(ctx);
        self.wait_state = WaitState::Idle;
        let msg = format!("[KlastScript {}] {}\n", self.script_label, err);
        if self.repl_mode {
            self.emit_text(msg, false, ctx);
            if let Some(owner) = self.console_owner {
                let _ = ctx.send(
                    owner,
                    Message::ScriptReplReady {
                        from: ctx.self_id(),
                    },
                );
            }
        } else {
            self.close_canvas_window(ctx);
            if let Some(owner) = self.console_owner {
                let _ = ctx.send(
                    owner,
                    Message::ScriptExited {
                        from: ctx.self_id(),
                        summary: Some(msg),
                    },
                );
            } else {
                ctx.emit_console(msg);
            }
            ctx.exit_self();
        }
    }

    fn finish_turn_completed(&mut self, final_val: Option<Value>, ctx: &mut Context<'_>) {
        self.drain_vm_outputs(ctx);
        self.flush_canvas_if_dirty(ctx);
        self.wait_state = WaitState::Idle;

        if self.repl_mode {
            if let Some(val) = final_val {
                self.emit_text(format!("=> {}\n", val.to_repr_string()), false, ctx);
            }
            if let Some(owner) = self.console_owner {
                let _ = ctx.send(
                    owner,
                    Message::ScriptReplReady {
                        from: ctx.self_id(),
                    },
                );
            }
        } else {
            if let Some(owner) = self.console_owner {
                let _ = ctx.send(
                    owner,
                    Message::ScriptExited {
                        from: ctx.self_id(),
                        summary: None,
                    },
                );
            }
            // If the script did not open a persistent 2D canvas window, reclaim the actor slot immediately.
            if self.canvas_window.is_none() {
                ctx.exit_self();
            }
        }
    }

    /// Returns the underlying KlastScript VM's current cooperative [`ExecutionState`].
    pub const fn vm_execution_state(&self) -> ExecutionState {
        self.vm.execution_state()
    }

    fn parse_input_integer(raw: &str) -> Option<i64> {
        let t = raw.trim();
        if t.is_empty() {
            return None;
        }
        if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
            i64::from_str_radix(hex, 16).ok()
        } else {
            t.parse::<i64>().ok()
        }
    }

    fn dispatch_dialog(&mut self, dialog: ScriptDialogRequest, ctx: &mut Context<'_>) {
        self.flush_canvas_if_dirty(ctx);
        let Some(owner) = self.console_owner else {
            let err = self
                .vm
                .fail_host_call("TUI dialogs require an interactive ShellActor console");
            self.report_error(&err, ctx);
            return;
        };
        if ctx
            .send(
                owner,
                Message::ScriptDialogOpen {
                    from: ctx.self_id(),
                    dialog,
                },
            )
            .is_ok()
        {
            self.wait_state = WaitState::WaitingDialog;
        } else {
            let err = self.vm.fail_host_call("failed to open TUI dialog in ShellActor");
            self.report_error(&err, ctx);
        }
    }

    fn handle_host_request(&mut self, req: HostRequest, ctx: &mut Context<'_>) {
        match req {
            HostRequest::Input {
                prompt, numeric, ..
            } => {
                self.flush_canvas_if_dirty(ctx);
                self.pending_input_prompt = prompt.clone();
                self.wait_state = WaitState::WaitingInput { numeric };
                debug_assert_eq!(self.vm_execution_state(), ExecutionState::WaitingForInput);
                self.emit_text(prompt, true, ctx);
            }

            HostRequest::DialogMsg { title, message, .. } => {
                self.dispatch_dialog(ScriptDialogRequest::Msg { title, message }, ctx);
            }

            HostRequest::DialogAsk {
                title, question, ..
            } => {
                self.dispatch_dialog(ScriptDialogRequest::Ask { title, question }, ctx);
            }

            HostRequest::DialogChoice {
                title,
                question,
                options,
                ..
            } => {
                self.dispatch_dialog(
                    ScriptDialogRequest::Choice {
                        title,
                        question,
                        options,
                    },
                    ctx,
                );
            }

            HostRequest::SleepMs { duration_ms, .. } => {
                self.flush_canvas_if_dirty(ctx);
                if duration_ms == 0 {
                    self.vm.resume_host_call(Value::Null);
                    self.wait_state = WaitState::Running;
                    self.schedule_next_step(ctx);
                } else {
                    let deadline_us = ctx
                        .now_micros()
                        .saturating_add(duration_ms.saturating_mul(1_000));
                    self.wait_state = WaitState::Sleeping { deadline_us };
                }
            }

            HostRequest::GpioMode { pin, is_output, .. } => {
                let mode = if is_output {
                    PinMode::Output
                } else {
                    PinMode::Input
                };
                self.send_gpio_request(GpioCmd::SetMode { pin, mode }, GpioWaitKind::Unit, ctx);
            }

            HostRequest::GpioWrite { pin, high, .. } => {
                let level = if high { PinLevel::High } else { PinLevel::Low };
                self.send_gpio_request(GpioCmd::Write { pin, level }, GpioWaitKind::Unit, ctx);
            }

            HostRequest::GpioRead { pin, .. } => {
                self.send_gpio_request(GpioCmd::Read { pin }, GpioWaitKind::ReadLevel, ctx);
            }

            HostRequest::ServoAngle { pin, degrees, .. } => {
                self.send_gpio_request(
                    GpioCmd::SetServoAngle { pin, degrees },
                    GpioWaitKind::Unit,
                    ctx,
                );
            }

            HostRequest::DhtRead { pin, is_dht22, .. } => {
                let model = if is_dht22 {
                    DhtModel::Dht22
                } else {
                    DhtModel::Dht11
                };
                self.send_gpio_request(
                    GpioCmd::ReadDht { pin, model },
                    GpioWaitKind::ReadLevel,
                    ctx,
                );
            }

            HostRequest::Tone {
                pin,
                freq_hz,
                duration_ms,
                ..
            } => {
                self.flush_canvas_if_dirty(ctx);
                if freq_hz > 0 && duration_ms > 0 {
                    self.active_tone_pin = Some(pin);
                }
                self.send_gpio_request(
                    GpioCmd::StartTone {
                        pin,
                        freq_hz,
                        duration_ms,
                    },
                    GpioWaitKind::Unit,
                    ctx,
                );
            }

            HostRequest::NoTone { pin, .. } => {
                if self.active_tone_pin == Some(pin) {
                    self.active_tone_pin = None;
                }
                self.send_gpio_request(GpioCmd::StopTone { pin }, GpioWaitKind::Unit, ctx);
            }

            HostRequest::UltrasonicCm {
                trig_pin, echo_pin, ..
            } => {
                self.send_gpio_request(
                    GpioCmd::ReadUltrasonic { trig_pin, echo_pin },
                    GpioWaitKind::ReadLevel,
                    ctx,
                );
            }

            HostRequest::OledInit { .. } => {
                self.send_gpio_request(GpioCmd::OledInit, GpioWaitKind::OledInit, ctx);
            }

            HostRequest::OledClear { .. } => {
                self.send_gpio_request(GpioCmd::OledClear, GpioWaitKind::Unit, ctx);
            }

            HostRequest::OledText { x, y, text, .. } => {
                self.send_gpio_request(
                    GpioCmd::OledText { x, y, text },
                    GpioWaitKind::Unit,
                    ctx,
                );
            }

            HostRequest::OledRect {
                x,
                y,
                w,
                h,
                filled,
                ..
            } => {
                self.send_gpio_request(
                    GpioCmd::OledRect {
                        x,
                        y,
                        w,
                        h,
                        filled,
                    },
                    GpioWaitKind::Unit,
                    ctx,
                );
            }

            HostRequest::OledLine {
                x1, y1, x2, y2, ..
            } => {
                self.send_gpio_request(
                    GpioCmd::OledLine { x1, y1, x2, y2 },
                    GpioWaitKind::Unit,
                    ctx,
                );
            }

            HostRequest::OledShow { .. } => {
                self.send_gpio_request(GpioCmd::OledShow, GpioWaitKind::Unit, ctx);
            }

            HostRequest::FileRead { path, .. } => {
                let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) else {
                    self.vm.resume_host_call(Value::Null);
                    self.wait_state = WaitState::Running;
                    self.schedule_next_step(ctx);
                    return;
                };
                if ctx
                    .send(
                        storage_id,
                        Message::StorageRequest {
                            reply_to: ctx.self_id(),
                            cmd: StorageCmd::ReadFile { path },
                        },
                    )
                    .is_ok()
                {
                    self.wait_state = WaitState::WaitingStorage { is_read: true };
                } else {
                    self.vm.resume_host_call(Value::Null);
                    self.wait_state = WaitState::Running;
                    self.schedule_next_step(ctx);
                }
            }

            HostRequest::FileWrite {
                path,
                content,
                append,
                ..
            } => {
                let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) else {
                    self.vm.resume_host_call(Value::Bool(false));
                    self.wait_state = WaitState::Running;
                    self.schedule_next_step(ctx);
                    return;
                };
                if ctx
                    .send(
                        storage_id,
                        Message::StorageRequest {
                            reply_to: ctx.self_id(),
                            cmd: StorageCmd::WriteFile {
                                path,
                                data: content.into_bytes(),
                                append,
                            },
                        },
                    )
                    .is_ok()
                {
                    self.wait_state = WaitState::WaitingStorage { is_read: false };
                } else {
                    self.vm.resume_host_call(Value::Bool(false));
                    self.wait_state = WaitState::Running;
                    self.schedule_next_step(ctx);
                }
            }

            HostRequest::CanvasOpen { title, .. } => {
                let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME) else {
                    let err = self
                        .vm
                        .fail_host_call("'compositor' actor is not running for canvas_open()");
                    self.report_error(&err, ctx);
                    return;
                };
                let win_title = format!("KlastScript - {title}");
                if let Some(existing_win) = self.canvas_window {
                    let _ = ctx.send(
                        comp_id,
                        Message::SetWindowTitle {
                            window_id: existing_win,
                            title: win_title,
                        },
                    );
                    self.vm.resume_host_call(Value::Int(existing_win.0 as i64));
                    self.wait_state = WaitState::Running;
                    self.schedule_next_step(ctx);
                } else if ctx
                    .send(
                        comp_id,
                        Message::CreateWindow {
                            owner: ctx.self_id(),
                            title: win_title,
                            accepts_input: false,
                        },
                    )
                    .is_ok()
                {
                    self.wait_state = WaitState::WaitingCanvasOpen;
                } else {
                    let err = self.vm.fail_host_call("failed to request canvas window");
                    self.report_error(&err, ctx);
                }
            }

            HostRequest::CanvasPresent { .. } => {
                self.flush_canvas_if_dirty(ctx);
                self.vm.resume_host_call(Value::Null);
                self.wait_state = WaitState::Running;
                self.schedule_next_step(ctx);
            }
        }
    }

    fn pump_vm(&mut self, ctx: &mut Context<'_>) {
        if self.wait_state != WaitState::Running {
            return;
        }
        match self.vm.run_steps(self.step_budget) {
            Ok(VmStepOutcome::Yielded) => {
                self.drain_vm_outputs(ctx);
                self.flush_canvas_if_dirty(ctx);
                self.schedule_next_step(ctx);
            }
            Ok(VmStepOutcome::HostCall(req)) => {
                self.drain_vm_outputs(ctx);
                self.handle_host_request(req, ctx);
            }
            Ok(VmStepOutcome::Finished(final_val)) => {
                self.finish_turn_completed(final_val, ctx);
            }
            Err(err) => {
                self.report_error(&err, ctx);
            }
        }
    }
}

impl Actor for ScriptActor {
    fn name(&self) -> &'static str {
        self.actor_name
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {
                self.vm
                    .seed_rng(ctx.now_ticks() ^ ((ctx.self_id().0 as u64).wrapping_mul(0x9E37_79B9)));
                if let Some(owner) = self.console_owner {
                    let _ = ctx.send(
                        owner,
                        Message::ScriptStarted {
                            from: ctx.self_id(),
                            label: self.script_label.clone(),
                            repl_mode: self.repl_mode,
                            background: self.background,
                        },
                    );
                }
                if self.repl_mode {
                    if let Some(owner) = self.console_owner {
                        let _ = ctx.send(
                            owner,
                            Message::ScriptReplReady {
                                from: ctx.self_id(),
                            },
                        );
                    }
                } else if let Some(program) = self.initial_program.take() {
                    match self.vm.load_program(&program, false) {
                        Ok(()) => {
                            self.wait_state = WaitState::Running;
                            self.pump_vm(ctx);
                        }
                        Err(err) => self.report_error(&err, ctx),
                    }
                }
            }

            Message::ScriptStep => {
                self.step_queued = false;
                if self.wait_state == WaitState::Running {
                    self.pump_vm(ctx);
                }
            }

            Message::Tick { .. } => {
                if let WaitState::Sleeping { deadline_us } = self.wait_state
                    && ctx.now_micros() >= deadline_us
                {
                    self.vm.resume_host_call(Value::Null);
                    self.wait_state = WaitState::Running;
                    self.pump_vm(ctx);
                } else if self.wait_state == WaitState::Running && !self.step_queued {
                    self.pump_vm(ctx);
                }
            }

            Message::ScriptEvalLine { code } => {
                if !self.repl_mode {
                    return;
                }
                self.vm.seed_rng(ctx.now_ticks());
                match self.vm.load_source(&code, true) {
                    Ok(()) => {
                        self.wait_state = WaitState::Running;
                        self.pump_vm(ctx);
                    }
                    Err(err) => self.report_error(&err, ctx),
                }
            }

            Message::ScriptInputLine { line } => {
                if let WaitState::WaitingInput { numeric } = self.wait_state {
                    self.vm.seed_rng(ctx.now_ticks());
                    if numeric {
                        match Self::parse_input_integer(&line) {
                            Some(n) => {
                                self.pending_input_prompt.clear();
                                self.vm.resume_host_call(Value::Int(n));
                                self.wait_state = WaitState::Running;
                                self.pump_vm(ctx);
                            }
                            None => {
                                // Invalid integer for `input_num`: stay in `WaitingForInput` and re-prompt cleanly!
                                let reprompt = format!(
                                    "  [!] '{}' nu este un numar intreg valid (enter a valid integer).\n{}",
                                    line.trim(),
                                    self.pending_input_prompt
                                );
                                self.emit_text(reprompt, true, ctx);
                            }
                        }
                    } else {
                        self.pending_input_prompt.clear();
                        self.vm.resume_host_call(Value::Str(line));
                        self.wait_state = WaitState::Running;
                        self.pump_vm(ctx);
                    }
                }
            }

            Message::ScriptDialogReply { response } => {
                if self.wait_state == WaitState::WaitingDialog {
                    self.vm.seed_rng(ctx.now_ticks());
                    let ret = match response {
                        ScriptDialogResponse::Ack => Value::Null,
                        ScriptDialogResponse::Text(s) => Value::Str(s),
                        ScriptDialogResponse::Selected(idx) => Value::Int(idx as i64),
                    };
                    self.vm.resume_host_call(ret);
                    self.wait_state = WaitState::Running;
                    self.pump_vm(ctx);
                }
            }

            Message::GpioResponse(ev) => {
                if let WaitState::WaitingGpio(kind) = self.wait_state {
                    match ev {
                        GpioEvent::Ok { level, .. } => {
                            let ret = if kind == GpioWaitKind::ReadLevel {
                                Value::Int(level.unwrap_or(PinLevel::Low).as_int())
                            } else {
                                Value::Null
                            };
                            self.vm.resume_host_call(ret);
                            self.wait_state = WaitState::Running;
                            self.pump_vm(ctx);
                        }
                        GpioEvent::ServoOk { degrees, .. } => {
                            self.vm.resume_host_call(Value::Int(degrees as i64));
                            self.wait_state = WaitState::Running;
                            self.pump_vm(ctx);
                        }
                        GpioEvent::ToneOk { .. } => {
                            self.active_tone_pin = None;
                            self.vm.resume_host_call(Value::Null);
                            self.wait_state = WaitState::Running;
                            self.pump_vm(ctx);
                        }
                        GpioEvent::DhtSample { reading, .. } => {
                            let ret = match reading {
                                Some(r) => Value::List(vec![
                                    Value::Int(r.temperature_c as i64),
                                    Value::Int(r.humidity_pct as i64),
                                ]),
                                None => Value::Null,
                            };
                            self.vm.resume_host_call(ret);
                            self.wait_state = WaitState::Running;
                            self.pump_vm(ctx);
                        }
                        GpioEvent::UltrasonicSample { reading, .. } => {
                            let ret = match reading {
                                Some(r) => Value::Int(r.distance_cm as i64),
                                None => Value::Null,
                            };
                            self.vm.resume_host_call(ret);
                            self.wait_state = WaitState::Running;
                            self.pump_vm(ctx);
                        }
                        GpioEvent::OledOk { connected, .. } => {
                            let ret = if kind == GpioWaitKind::OledInit {
                                Value::Bool(connected)
                            } else {
                                Value::Null
                            };
                            self.vm.resume_host_call(ret);
                            self.wait_state = WaitState::Running;
                            self.pump_vm(ctx);
                        }
                        GpioEvent::Error { message, .. } => {
                            self.active_tone_pin = None;
                            let err = self.vm.fail_host_call(message);
                            self.report_error(&err, ctx);
                        }
                        GpioEvent::StatusReport { .. } => {}
                    }
                }
            }

            Message::StorageResponse(ev) => {
                if let WaitState::WaitingStorage { is_read } = self.wait_state {
                    let ret = if is_read {
                        match ev {
                            StorageEvent::FileData { data, .. } => {
                                Value::Str(String::from_utf8_lossy(&data).into_owned())
                            }
                            _ => Value::Null,
                        }
                    } else {
                        match ev {
                            StorageEvent::Ok { .. } => Value::Bool(true),
                            _ => Value::Bool(false),
                        }
                    };
                    self.vm.resume_host_call(ret);
                    self.wait_state = WaitState::Running;
                    self.pump_vm(ctx);
                }
            }

            Message::WindowCreated {
                window_id,
                content_width,
                content_height,
                ..
            } => {
                self.canvas_window = Some(window_id);
                self.canvas_win_w = content_width;
                self.canvas_win_h = content_height;
                if self.geo_forwarded {
                    self.rebuild_geo_pixel_draw_list();
                }
                self.canvas_dirty = true;
                self.flush_canvas_if_dirty(ctx);
                if self.wait_state == WaitState::WaitingCanvasOpen {
                    self.vm.resume_host_call(Value::Int(window_id.0 as i64));
                    self.wait_state = WaitState::Running;
                    self.pump_vm(ctx);
                }
            }

            Message::WindowResized {
                window_id,
                content_width,
                content_height,
                ..
            } => {
                if self.canvas_window == Some(window_id) {
                    self.canvas_win_w = content_width;
                    self.canvas_win_h = content_height;
                    if self.geo_forwarded {
                        self.rebuild_geo_pixel_draw_list();
                    }
                    self.canvas_dirty = true;
                    self.flush_canvas_if_dirty(ctx);
                }
            }

            Message::WindowClosed { window_id } => {
                if self.canvas_window == Some(window_id) {
                    self.canvas_window = None;
                    if !self.repl_mode && self.wait_state == WaitState::Idle {
                        ctx.exit_self();
                    }
                }
            }

            Message::ScriptInterrupt { reason } => {
                self.silence_active_tone(ctx);
                self.vm.abort_current_execution();
                self.wait_state = WaitState::Idle;
                self.step_queued = false;
                if self.repl_mode {
                    self.emit_text(format!("^C [{reason}]\n"), false, ctx);
                    if let Some(owner) = self.console_owner {
                        let _ = ctx.send(
                            owner,
                            Message::ScriptReplReady {
                                from: ctx.self_id(),
                            },
                        );
                    }
                } else {
                    self.close_canvas_window(ctx);
                    if let Some(owner) = self.console_owner {
                        let _ = ctx.send(
                            owner,
                            Message::ScriptExited {
                                from: ctx.self_id(),
                                summary: Some(format!("^C [{}: {reason}]\n", self.script_label)),
                            },
                        );
                    }
                    ctx.exit_self();
                }
            }

            Message::TerminateActor { reply_to, reason } => {
                self.silence_active_tone(ctx);
                self.vm.abort_current_execution();
                self.wait_state = WaitState::Idle;
                self.close_canvas_window(ctx);
                let note = format!(
                    "[killed {} ({}) — {}]\n",
                    ctx.self_id(),
                    self.script_label,
                    reason
                );
                if let Some(requester) = reply_to {
                    let _ = ctx.send(
                        requester,
                        Message::ScriptExited {
                            from: ctx.self_id(),
                            summary: Some(note),
                        },
                    );
                } else if let Some(owner) = self.console_owner {
                    let _ = ctx.send(
                        owner,
                        Message::ScriptExited {
                            from: ctx.self_id(),
                            summary: Some(note),
                        },
                    );
                }
                ctx.exit_self();
            }

            Message::SystemControl(SystemCmd::PrepareShutdown) => {
                self.silence_active_tone(ctx);
                self.vm.abort_current_execution();
                self.wait_state = WaitState::Idle;
                self.close_canvas_window(ctx);
                ctx.exit_self();
            }

            Message::Ping {
                reply_to,
                seq,
                sent_ticks,
            } => {
                let _ = ctx.send(
                    reply_to,
                    Message::Pong {
                        from: ctx.self_id(),
                        seq,
                        sent_ticks,
                    },
                );
            }

            _ => {}
        }
    }
}
