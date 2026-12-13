// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Stack-bytecode compiler and cooperative step-budgeted Virtual Machine ([`KlastScriptVm`])
//! for **KlastScript**.
//!
//! Compiling the recursive-descent AST into flat bytecode [`Chunk`]s allows any KlastScript
//! program—even inside deeply nested loops or recursive user functions—to:
//! 1. Yield cooperatively back to the KlastOS actor scheduler every [`DEFAULT_STEP_BUDGET`]
//!    (`256`) instructions so `while true do end` never freezes the system.
//! 2. Suspend mid-expression on asynchronous actor operations (`sleep_ms`, `input`, `gpio_mode`,
//!    `gpio_write`, `gpio_read`, `canvas_open`) and resume seamlessly when the reply arrives.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use klastos_gfx::{TuiCanvas, TuiCanvasMode};

use crate::ast::{BinOp, Expr, Program, Stmt, UnaryOp};
use crate::parser::parse_program;
use crate::value::{ScriptError, Span, Value, format_print_line};

/// Default cooperative instruction budget executed per scheduler slice (`256` VM steps).
pub const DEFAULT_STEP_BUDGET: usize = 256;

/// Maximum nested function call depth (guards bare-metal memory against infinite recursion).
pub const MAX_CALL_DEPTH: usize = 64;

/// Maximum elements allowed in a single KlastScript list.
pub const MAX_LIST_LEN: usize = 8_192;

/// High-level 2D drawing operation buffered by `canvas_*` built-ins for `CompositorActor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanvasOp {
    /// `canvas_clear(hex_color)`
    Clear {
        /// 24-bit RGB color (`0x00RRGGBB`).
        color: u32,
    },
    /// `canvas_rect(x, y, w, h, hex_color)`
    FillRect {
        /// Window-local X coordinate.
        x: u32,
        /// Window-local Y coordinate.
        y: u32,
        /// Rectangle width in pixels.
        w: u32,
        /// Rectangle height in pixels.
        h: u32,
        /// 24-bit RGB fill color (`0x00RRGGBB`).
        color: u32,
    },
    /// `canvas_border(x, y, w, h, hex_color)`
    DrawBorder {
        /// Window-local X coordinate.
        x: u32,
        /// Window-local Y coordinate.
        y: u32,
        /// Rectangle width in pixels.
        w: u32,
        /// Rectangle height in pixels.
        h: u32,
        /// 24-bit RGB stroke color (`0x00RRGGBB`).
        color: u32,
    },
    /// `canvas_text(x, y, text, hex_color)`
    DrawText {
        /// Window-local X coordinate.
        x: u32,
        /// Window-local Y coordinate.
        y: u32,
        /// UTF-8 text string.
        text: String,
        /// 24-bit RGB glyph color (`0x00RRGGBB`).
        color: u32,
    },
}

/// Lifecycle execution state of a cooperative [`KlastScriptVm`] instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionState {
    /// VM constructed with no loaded program.
    Idle,
    /// Actively executing or ready for the next 256-step cooperative turn.
    Running,
    /// Suspended inside `input(prompt)` or `input_num(prompt)` awaiting keyboard line input.
    WaitingForInput,
    /// Suspended inside `dialog_msg`, `dialog_ask`, or `dialog_choice` awaiting TUI dialog interaction.
    WaitingForDialog,
    /// Suspended inside `sleep_ms(ms)` awaiting timer deadline expiration.
    Sleeping,
    /// Suspended awaiting a hardware/window actor reply (`GpioActor` or `CompositorActor`).
    WaitingForHost,
    /// Program or REPL snippet completed (or unwound on error/interrupt).
    Finished,
}

/// Asynchronous host actor service request raised when a KlastScript built-in needs I/O,
/// timer scheduling, TUI dialogs, GPIO hardware access, or `CompositorActor` window creation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostRequest {
    /// `input(prompt)` or `input_num(prompt)` — prints `prompt` and suspends in
    /// [`ExecutionState::WaitingForInput`] until a line of user text arrives.
    Input {
        /// Optional prompt text printed without a trailing newline.
        prompt: String,
        /// `true` for `input_num(prompt)` (validates integer and re-prompts on invalid text).
        numeric: bool,
        /// Call-site source location.
        span: Span,
    },
    /// `dialog_msg(title, message)` — renders a framed `[ OK ]` TUI message box and waits for `Enter` or `Space`.
    DialogMsg {
        /// Dialog header title.
        title: String,
        /// Word-wrapped dialog body text.
        message: String,
        /// Call-site source location.
        span: Span,
    },
    /// `dialog_ask(title, question)` — renders a framed TUI text-input box and returns the entered `String`.
    DialogAsk {
        /// Dialog header title.
        title: String,
        /// Question prompt shown above the input field.
        question: String,
        /// Call-site source location.
        span: Span,
    },
    /// `dialog_choice(title, question, options_list)` — renders an interactive numbered/arrow-selectable
    /// TUI menu and returns the selected 0-based index (`0..len-1`).
    DialogChoice {
        /// Dialog header title.
        title: String,
        /// Question prompt shown above the menu options.
        question: String,
        /// Non-empty menu option labels (`1..=16` items).
        options: Vec<String>,
        /// Call-site source location.
        span: Span,
    },
    /// `sleep_ms(duration_ms)` — yields cooperatively until `duration_ms` elapses.
    SleepMs {
        /// Sleep duration in milliseconds.
        duration_ms: u64,
        /// Call-site source location.
        span: Span,
    },
    /// `gpio_mode(pin, "INPUT" | "OUTPUT")` — sends [`GpioCmd::SetMode`] to `GpioActor`.
    GpioMode {
        /// BCM GPIO pin number (`0..=53`).
        pin: u8,
        /// `true` for `"OUTPUT"`, `false` for `"INPUT"`.
        is_output: bool,
        /// Call-site source location.
        span: Span,
    },
    /// `gpio_write(pin, 0 | 1)` — sends [`GpioCmd::Write`] to `GpioActor`.
    GpioWrite {
        /// BCM GPIO pin number (`0..=53`).
        pin: u8,
        /// `true` for logic `1` (`HIGH`), `false` for logic `0` (`LOW`).
        high: bool,
        /// Call-site source location.
        span: Span,
    },
    /// `gpio_read(pin)` — sends [`GpioCmd::Read`] to `GpioActor` and resumes with `Int(0 | 1)`.
    GpioRead {
        /// BCM GPIO pin number (`0..=53`).
        pin: u8,
        /// Call-site source location.
        span: Span,
    },
    /// `servo_angle(pin, degrees)` — drives 50 Hz servo PWM (`0..=180°` -> `1000..=2000 µs`) on `BCM 12` or `BCM 18`.
    ServoAngle {
        /// BCM GPIO pin number (`12` or `18`).
        pin: u8,
        /// Clamped target horn angle (`0..=180`).
        degrees: u8,
        /// Call-site source location.
        span: Span,
    },
    /// `dht_read(pin, model)` — reads `[temperature_celsius, humidity_percent]` from a `DHT11`/`DHT22` sensor (or `null`).
    DhtRead {
        /// BCM GPIO pin number (`0..=53`, typically `4`).
        pin: u8,
        /// `true` for `DHT22` / `AM2302`, `false` for `DHT11`.
        is_dht22: bool,
        /// Call-site source location.
        span: Span,
    },
    /// `tone(pin, freq_hz, duration_ms)` — plays a square-wave audio tone (`50..=8000 Hz`) on hardware PWM (`BCM 12, 13, 18, 19`),
    /// yielding cooperatively to the scheduler during playback and silencing the pin afterward.
    Tone {
        /// BCM GPIO pin number (`12`, `13`, `18`, or `19`).
        pin: u8,
        /// Clamped square-wave frequency in Hertz (`50..=8000`, or `0` for silence).
        freq_hz: u16,
        /// Playback duration in milliseconds.
        duration_ms: u32,
        /// Call-site source location.
        span: Span,
    },
    /// `no_tone(pin)` — immediately silences any active PWM tone on `pin`.
    NoTone {
        /// BCM GPIO pin number (`12`, `13`, `18`, or `19`).
        pin: u8,
        /// Call-site source location.
        span: Span,
    },
    /// `ultrasonic_cm(trig_pin, echo_pin)` — measures `HC-SR04` echo distance in centimeters (`2..=400`), or `null` on timeout.
    UltrasonicCm {
        /// `TRIG` output BCM GPIO pin number.
        trig_pin: u8,
        /// `ECHO` input BCM GPIO pin number.
        echo_pin: u8,
        /// Call-site source location.
        span: Span,
    },
    /// `oled_init()` — initializes the 0.96" `128×64` **SSD1306** OLED over `I2C1` (`BCM 2/3`, `0x3C`).
    OledInit {
        /// Call-site source location.
        span: Span,
    },
    /// `oled_clear()` — clears the off-screen `128×64` OLED buffer.
    OledClear {
        /// Call-site source location.
        span: Span,
    },
    /// `oled_text(x, y, text)` — draws `8×8` bitmap text onto the `128×64` OLED buffer.
    OledText {
        /// Horizontal pixel coordinate (`0..128`).
        x: i32,
        /// Vertical pixel coordinate (`0..64`).
        y: i32,
        /// Text string to draw.
        text: String,
        /// Call-site source location.
        span: Span,
    },
    /// `oled_rect(x, y, w, h, filled)` — draws an outlined or filled rectangle on the `128×64` OLED buffer.
    OledRect {
        /// Top-left X coordinate.
        x: i32,
        /// Top-left Y coordinate.
        y: i32,
        /// Rectangle width in pixels.
        w: i32,
        /// Rectangle height in pixels.
        h: i32,
        /// `true` for solid fill, `false` for 1-px outline.
        filled: bool,
        /// Call-site source location.
        span: Span,
    },
    /// `oled_line(x1, y1, x2, y2)` — draws a 1-px line segment on the `128×64` OLED buffer.
    OledLine {
        /// Start X coordinate.
        x1: i32,
        /// Start Y coordinate.
        y1: i32,
        /// End X coordinate.
        x2: i32,
        /// End Y coordinate.
        y2: i32,
        /// Call-site source location.
        span: Span,
    },
    /// `oled_show()` — flushes the `1024`-byte `128×64` buffer to the physical SSD1306 OLED (and logs an ASCII preview in QEMU).
    OledShow {
        /// Call-site source location.
        span: Span,
    },
    /// `file_read(path)` — reads UTF-8 text from `path` on the FAT32 SD card via `StorageActor` (or `null` if missing).
    FileRead {
        /// Canonical FAT32 path (e.g., `"/alarm_log.txt"`).
        path: String,
        /// Call-site source location.
        span: Span,
    },
    /// `file_write(path, text)` / `file_append(path, text)` — writes or appends UTF-8 text on the FAT32 SD card.
    FileWrite {
        /// Canonical FAT32 path (e.g., `"/alarm_log.txt"`).
        path: String,
        /// UTF-8 text payload.
        content: String,
        /// `true` for `file_append`, `false` for `file_write` (create/truncate).
        append: bool,
        /// Call-site source location.
        span: Span,
    },
    /// `canvas_open(title)` — opens a graphical `CompositorActor` window for 2D drawing.
    CanvasOpen {
        /// Window title displayed in `KlastWM`.
        title: String,
        /// Call-site source location.
        span: Span,
    },
    /// `canvas_present()` — flushes buffered [`CanvasOp`]s immediately to `CompositorActor`.
    CanvasPresent {
        /// Call-site source location.
        span: Span,
    },
}

impl HostRequest {
    /// Source [`Span`] of the built-in call that triggered this host request.
    pub const fn span(&self) -> Span {
        match self {
            Self::Input { span, .. }
            | Self::DialogMsg { span, .. }
            | Self::DialogAsk { span, .. }
            | Self::DialogChoice { span, .. }
            | Self::SleepMs { span, .. }
            | Self::GpioMode { span, .. }
            | Self::GpioWrite { span, .. }
            | Self::GpioRead { span, .. }
            | Self::ServoAngle { span, .. }
            | Self::DhtRead { span, .. }
            | Self::Tone { span, .. }
            | Self::NoTone { span, .. }
            | Self::UltrasonicCm { span, .. }
            | Self::OledInit { span }
            | Self::OledClear { span }
            | Self::OledText { span, .. }
            | Self::OledRect { span, .. }
            | Self::OledLine { span, .. }
            | Self::OledShow { span }
            | Self::FileRead { span, .. }
            | Self::FileWrite { span, .. }
            | Self::CanvasOpen { span, .. }
            | Self::CanvasPresent { span } => *span,
        }
    }

    /// Corresponding [`ExecutionState`] while the VM is suspended on this request.
    pub const fn execution_state(&self) -> ExecutionState {
        match self {
            Self::Input { .. } => ExecutionState::WaitingForInput,
            Self::DialogMsg { .. } | Self::DialogAsk { .. } | Self::DialogChoice { .. } => {
                ExecutionState::WaitingForDialog
            }
            Self::SleepMs { .. } => ExecutionState::Sleeping,
            Self::GpioMode { .. }
            | Self::GpioWrite { .. }
            | Self::GpioRead { .. }
            | Self::ServoAngle { .. }
            | Self::DhtRead { .. }
            | Self::Tone { .. }
            | Self::NoTone { .. }
            | Self::UltrasonicCm { .. }
            | Self::OledInit { .. }
            | Self::OledClear { .. }
            | Self::OledText { .. }
            | Self::OledRect { .. }
            | Self::OledLine { .. }
            | Self::OledShow { .. }
            | Self::FileRead { .. }
            | Self::FileWrite { .. }
            | Self::CanvasOpen { .. }
            | Self::CanvasPresent { .. } => ExecutionState::WaitingForHost,
        }
    }
}

/// Outcome of executing up to `budget` instructions via [`KlastScriptVm::run_steps`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmStepOutcome {
    /// Executed the full `budget` slice; more instructions remain (yield and re-schedule).
    Yielded,
    /// Suspended awaiting an asynchronous actor reply; call [`KlastScriptVm::resume_host_call`]
    /// or [`KlastScriptVm::fail_host_call`] once the reply message arrives.
    HostCall(HostRequest),
    /// Current script or REPL snippet completed cleanly, returning an optional final expression value.
    Finished(Option<Value>),
}

#[derive(Debug, Clone)]
enum Op {
    Const(usize),
    Null,
    True,
    False,
    Pop,
    GetLocal(usize),
    SetLocal(usize),
    GetGlobal(String),
    SetGlobal(String),
    MakeList(usize),
    GetIndex,
    SetLocalIndex(usize),
    SetGlobalIndex(String),
    Neg,
    Not,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Jump(usize),
    JumpIfFalse(usize),
    JumpIfFalseKeep(usize),
    JumpIfTrueKeep(usize),
    Call { callee: String, argc: usize },
    Return,
}

#[derive(Debug, Clone)]
struct Chunk {
    ops: Vec<Op>,
    spans: Vec<Span>,
    constants: Vec<Value>,
    num_locals: usize,
}

impl Chunk {
    fn new() -> Self {
        Self {
            ops: Vec::new(),
            spans: Vec::new(),
            constants: Vec::new(),
            num_locals: 0,
        }
    }

    fn emit(&mut self, op: Op, span: Span) -> usize {
        let idx = self.ops.len();
        self.ops.push(op);
        self.spans.push(span);
        idx
    }

    fn add_const(&mut self, val: Value) -> usize {
        self.constants.push(val);
        self.constants.len() - 1
    }

    fn patch_jump(&mut self, op_idx: usize, target: usize) {
        match &mut self.ops[op_idx] {
            Op::Jump(dst)
            | Op::JumpIfFalse(dst)
            | Op::JumpIfFalseKeep(dst)
            | Op::JumpIfTrueKeep(dst) => *dst = target,
            _ => {}
        }
    }
}

#[derive(Debug, Clone)]
struct CompiledFunc {
    arity: usize,
    chunk: Chunk,
}

#[derive(Debug, Clone)]
struct CallFrame {
    func_id: usize,
    ip: usize,
    bp: usize,
}

struct LoopCtx {
    break_jumps: Vec<usize>,
    continue_jumps: Vec<usize>,
}

struct FuncCompiler<'a> {
    chunk: Chunk,
    is_top_level: bool,
    locals: Vec<String>,
    loops: Vec<LoopCtx>,
    functions: &'a mut Vec<CompiledFunc>,
    func_map: &'a mut BTreeMap<String, usize>,
    keep_last_expr: bool,
}

impl<'a> FuncCompiler<'a> {
    fn new(
        is_top_level: bool,
        params: &[String],
        functions: &'a mut Vec<CompiledFunc>,
        func_map: &'a mut BTreeMap<String, usize>,
        keep_last_expr: bool,
    ) -> Self {
        let mut chunk = Chunk::new();
        let mut locals = Vec::new();
        for p in params {
            locals.push(p.clone());
        }
        chunk.num_locals = locals.len();
        Self {
            chunk,
            is_top_level,
            locals,
            loops: Vec::new(),
            functions,
            func_map,
            keep_last_expr,
        }
    }

    fn alloc_local(&mut self, name: String) -> usize {
        if let Some(pos) = self.locals.iter().rposition(|n| n == &name) {
            return pos;
        }
        let slot = self.locals.len();
        self.locals.push(name);
        if self.locals.len() > self.chunk.num_locals {
            self.chunk.num_locals = self.locals.len();
        }
        slot
    }

    fn alloc_hidden_local(&mut self, tag: &str) -> usize {
        let slot = self.locals.len();
        self.locals.push(format!("${tag}_{slot}"));
        if self.locals.len() > self.chunk.num_locals {
            self.chunk.num_locals = self.locals.len();
        }
        slot
    }

    fn lookup_local(&self, name: &str) -> Option<usize> {
        if self.is_top_level && !name.starts_with('$') {
            return None;
        }
        self.locals.iter().rposition(|n| n == name)
    }

    fn compile_stmts(&mut self, stmts: &[Stmt]) -> Result<bool, ScriptError> {
        let mut last_kept = false;
        for (i, stmt) in stmts.iter().enumerate() {
            let is_last = i + 1 == stmts.len();
            if is_last && self.keep_last_expr && let Stmt::Expr { expr, .. } = stmt {
                self.compile_expr(expr)?;
                last_kept = true;
                continue;
            }
            self.compile_stmt(stmt)?;
        }
        Ok(last_kept)
    }

    fn compile_stmt(&mut self, stmt: &Stmt) -> Result<(), ScriptError> {
        match stmt {
            Stmt::Let { name, expr, span } => {
                self.compile_expr(expr)?;
                if self.is_top_level {
                    self.chunk.emit(Op::SetGlobal(name.clone()), *span);
                } else {
                    let slot = self.alloc_local(name.clone());
                    self.chunk.emit(Op::SetLocal(slot), *span);
                }
            }

            Stmt::Assign { name, expr, span } => {
                self.compile_expr(expr)?;
                if let Some(slot) = self.lookup_local(name) {
                    self.chunk.emit(Op::SetLocal(slot), *span);
                } else {
                    self.chunk.emit(Op::SetGlobal(name.clone()), *span);
                }
            }

            Stmt::IndexAssign {
                name,
                index,
                expr,
                span,
            } => {
                self.compile_expr(index)?;
                self.compile_expr(expr)?;
                if let Some(slot) = self.lookup_local(name) {
                    self.chunk.emit(Op::SetLocalIndex(slot), *span);
                } else {
                    self.chunk.emit(Op::SetGlobalIndex(name.clone()), *span);
                }
            }

            Stmt::FuncDef {
                name,
                params,
                body,
                span,
            } => {
                // Pre-register function ID before compiling body so recursion works naturally!
                let func_id = if let Some(&existing_id) = self.func_map.get(name) {
                    existing_id
                } else {
                    let id = self.functions.len();
                    self.functions.push(CompiledFunc {
                        arity: params.len(),
                        chunk: Chunk::new(),
                    });
                    self.func_map.insert(name.clone(), id);
                    id
                };

                let mut sub = FuncCompiler::new(
                    false,
                    params,
                    self.functions,
                    self.func_map,
                    false,
                );
                sub.compile_stmts(body)?;
                sub.chunk.emit(Op::Null, *span);
                sub.chunk.emit(Op::Return, *span);

                let compiled_chunk = sub.chunk;
                self.functions[func_id] = CompiledFunc {
                    arity: params.len(),
                    chunk: compiled_chunk,
                };
            }

            Stmt::If {
                branches,
                else_body,
                span,
            } => {
                let mut end_jumps = Vec::new();
                for (cond, body) in branches {
                    self.compile_expr(cond)?;
                    let jmp_false = self.chunk.emit(Op::JumpIfFalse(0), cond.span());
                    for s in body {
                        self.compile_stmt(s)?;
                    }
                    let jmp_end = self.chunk.emit(Op::Jump(0), *span);
                    end_jumps.push(jmp_end);
                    let next_branch_ip = self.chunk.ops.len();
                    self.chunk.patch_jump(jmp_false, next_branch_ip);
                }
                if let Some(ebody) = else_body {
                    for s in ebody {
                        self.compile_stmt(s)?;
                    }
                }
                let after_if = self.chunk.ops.len();
                for j in end_jumps {
                    self.chunk.patch_jump(j, after_if);
                }
            }

            Stmt::While { cond, body, span } => {
                let loop_start = self.chunk.ops.len();
                self.compile_expr(cond)?;
                let exit_jmp = self.chunk.emit(Op::JumpIfFalse(0), cond.span());

                self.loops.push(LoopCtx {
                    break_jumps: Vec::new(),
                    continue_jumps: Vec::new(),
                });
                for s in body {
                    self.compile_stmt(s)?;
                }
                let loop_ctx = self.loops.pop().unwrap();
                for cj in loop_ctx.continue_jumps {
                    self.chunk.patch_jump(cj, loop_start);
                }
                self.chunk.emit(Op::Jump(loop_start), *span);

                let loop_end = self.chunk.ops.len();
                self.chunk.patch_jump(exit_jmp, loop_end);
                for bj in loop_ctx.break_jumps {
                    self.chunk.patch_jump(bj, loop_end);
                }
            }

            Stmt::ForRange {
                var,
                start,
                end,
                inclusive,
                body,
                span,
            } => {
                let idx_slot = self.alloc_hidden_local("for_idx");
                let end_slot = self.alloc_hidden_local("for_end");
                let user_local = if self.is_top_level {
                    None
                } else {
                    Some(self.alloc_local(var.clone()))
                };

                self.compile_expr(start)?;
                self.chunk.emit(Op::SetLocal(idx_slot), *span);
                self.compile_expr(end)?;
                self.chunk.emit(Op::SetLocal(end_slot), *span);

                let cond_ip = self.chunk.ops.len();
                self.chunk.emit(Op::GetLocal(idx_slot), *span);
                self.chunk.emit(Op::GetLocal(end_slot), *span);
                self.chunk
                    .emit(if *inclusive { Op::LtEq } else { Op::Lt }, *span);
                let exit_jmp = self.chunk.emit(Op::JumpIfFalse(0), *span);

                // Copy current induction index into visible loop variable `var`
                self.chunk.emit(Op::GetLocal(idx_slot), *span);
                if let Some(slot) = user_local {
                    self.chunk.emit(Op::SetLocal(slot), *span);
                } else {
                    self.chunk.emit(Op::SetGlobal(var.clone()), *span);
                }

                self.loops.push(LoopCtx {
                    break_jumps: Vec::new(),
                    continue_jumps: Vec::new(),
                });
                for s in body {
                    self.compile_stmt(s)?;
                }
                let loop_ctx = self.loops.pop().unwrap();

                let step_ip = self.chunk.ops.len();
                for cj in loop_ctx.continue_jumps {
                    self.chunk.patch_jump(cj, step_ip);
                }
                self.chunk.emit(Op::GetLocal(idx_slot), *span);
                let one_c = self.chunk.add_const(Value::Int(1));
                self.chunk.emit(Op::Const(one_c), *span);
                self.chunk.emit(Op::Add, *span);
                self.chunk.emit(Op::SetLocal(idx_slot), *span);
                self.chunk.emit(Op::Jump(cond_ip), *span);

                let after_loop = self.chunk.ops.len();
                self.chunk.patch_jump(exit_jmp, after_loop);
                for bj in loop_ctx.break_jumps {
                    self.chunk.patch_jump(bj, after_loop);
                }
            }

            Stmt::ForEach {
                var,
                iterable,
                body,
                span,
            } => {
                let seq_slot = self.alloc_hidden_local("for_seq");
                let idx_slot = self.alloc_hidden_local("for_pos");
                let len_slot = self.alloc_hidden_local("for_len");
                let user_local = if self.is_top_level {
                    None
                } else {
                    Some(self.alloc_local(var.clone()))
                };

                self.compile_expr(iterable)?;
                self.chunk.emit(Op::SetLocal(seq_slot), *span);
                let zero_c = self.chunk.add_const(Value::Int(0));
                self.chunk.emit(Op::Const(zero_c), *span);
                self.chunk.emit(Op::SetLocal(idx_slot), *span);

                self.chunk.emit(Op::GetLocal(seq_slot), *span);
                self.chunk.emit(
                    Op::Call {
                        callee: String::from("len"),
                        argc: 1,
                    },
                    *span,
                );
                self.chunk.emit(Op::SetLocal(len_slot), *span);

                let cond_ip = self.chunk.ops.len();
                self.chunk.emit(Op::GetLocal(idx_slot), *span);
                self.chunk.emit(Op::GetLocal(len_slot), *span);
                self.chunk.emit(Op::Lt, *span);
                let exit_jmp = self.chunk.emit(Op::JumpIfFalse(0), *span);

                self.chunk.emit(Op::GetLocal(seq_slot), *span);
                self.chunk.emit(Op::GetLocal(idx_slot), *span);
                self.chunk.emit(Op::GetIndex, *span);
                if let Some(slot) = user_local {
                    self.chunk.emit(Op::SetLocal(slot), *span);
                } else {
                    self.chunk.emit(Op::SetGlobal(var.clone()), *span);
                }

                self.loops.push(LoopCtx {
                    break_jumps: Vec::new(),
                    continue_jumps: Vec::new(),
                });
                for s in body {
                    self.compile_stmt(s)?;
                }
                let loop_ctx = self.loops.pop().unwrap();

                let step_ip = self.chunk.ops.len();
                for cj in loop_ctx.continue_jumps {
                    self.chunk.patch_jump(cj, step_ip);
                }
                self.chunk.emit(Op::GetLocal(idx_slot), *span);
                let one_c = self.chunk.add_const(Value::Int(1));
                self.chunk.emit(Op::Const(one_c), *span);
                self.chunk.emit(Op::Add, *span);
                self.chunk.emit(Op::SetLocal(idx_slot), *span);
                self.chunk.emit(Op::Jump(cond_ip), *span);

                let after_loop = self.chunk.ops.len();
                self.chunk.patch_jump(exit_jmp, after_loop);
                for bj in loop_ctx.break_jumps {
                    self.chunk.patch_jump(bj, after_loop);
                }
            }

            Stmt::Return { expr, span } => {
                if let Some(e) = expr {
                    self.compile_expr(e)?;
                } else {
                    self.chunk.emit(Op::Null, *span);
                }
                self.chunk.emit(Op::Return, *span);
            }

            Stmt::Break { span } => {
                let Some(loop_ctx) = self.loops.last_mut() else {
                    return Err(ScriptError::syntax(
                        *span,
                        "'break' can only be used inside a 'while' or 'for' loop",
                    ));
                };
                let jmp = self.chunk.emit(Op::Jump(0), *span);
                loop_ctx.break_jumps.push(jmp);
            }

            Stmt::Continue { span } => {
                let Some(loop_ctx) = self.loops.last_mut() else {
                    return Err(ScriptError::syntax(
                        *span,
                        "'continue' can only be used inside a 'while' or 'for' loop",
                    ));
                };
                let jmp = self.chunk.emit(Op::Jump(0), *span);
                loop_ctx.continue_jumps.push(jmp);
            }

            Stmt::Expr { expr, span } => {
                self.compile_expr(expr)?;
                self.chunk.emit(Op::Pop, *span);
            }
        }
        Ok(())
    }

    fn compile_expr(&mut self, expr: &Expr) -> Result<(), ScriptError> {
        match expr {
            Expr::Int(n, span) => {
                let cid = self.chunk.add_const(Value::Int(*n));
                self.chunk.emit(Op::Const(cid), *span);
            }
            Expr::Bool(true, span) => {
                self.chunk.emit(Op::True, *span);
            }
            Expr::Bool(false, span) => {
                self.chunk.emit(Op::False, *span);
            }
            Expr::Null(span) => {
                self.chunk.emit(Op::Null, *span);
            }
            Expr::Str(s, span) => {
                let cid = self.chunk.add_const(Value::Str(s.clone()));
                self.chunk.emit(Op::Const(cid), *span);
            }
            Expr::List(items, span) => {
                if items.len() > MAX_LIST_LEN {
                    return Err(ScriptError::syntax(*span, "list literal exceeds maximum size"));
                }
                for item in items {
                    self.compile_expr(item)?;
                }
                self.chunk.emit(Op::MakeList(items.len()), *span);
            }
            Expr::Var(name, span) => {
                if let Some(slot) = self.lookup_local(name) {
                    self.chunk.emit(Op::GetLocal(slot), *span);
                } else {
                    self.chunk.emit(Op::GetGlobal(name.clone()), *span);
                }
            }
            Expr::Unary { op, rhs, span } => {
                self.compile_expr(rhs)?;
                match op {
                    UnaryOp::Neg => self.chunk.emit(Op::Neg, *span),
                    UnaryOp::Not => self.chunk.emit(Op::Not, *span),
                };
            }
            Expr::Binary {
                op: BinOp::And,
                lhs,
                rhs,
                span,
            } => {
                self.compile_expr(lhs)?;
                let short_jmp = self.chunk.emit(Op::JumpIfFalseKeep(0), *span);
                self.chunk.emit(Op::Pop, *span);
                self.compile_expr(rhs)?;
                let end_ip = self.chunk.ops.len();
                self.chunk.patch_jump(short_jmp, end_ip);
            }
            Expr::Binary {
                op: BinOp::Or,
                lhs,
                rhs,
                span,
            } => {
                self.compile_expr(lhs)?;
                let short_jmp = self.chunk.emit(Op::JumpIfTrueKeep(0), *span);
                self.chunk.emit(Op::Pop, *span);
                self.compile_expr(rhs)?;
                let end_ip = self.chunk.ops.len();
                self.chunk.patch_jump(short_jmp, end_ip);
            }
            Expr::Binary { op, lhs, rhs, span } => {
                self.compile_expr(lhs)?;
                self.compile_expr(rhs)?;
                let code = match op {
                    BinOp::Add => Op::Add,
                    BinOp::Sub => Op::Sub,
                    BinOp::Mul => Op::Mul,
                    BinOp::Div => Op::Div,
                    BinOp::Rem => Op::Rem,
                    BinOp::Eq => Op::Eq,
                    BinOp::NotEq => Op::NotEq,
                    BinOp::Lt => Op::Lt,
                    BinOp::LtEq => Op::LtEq,
                    BinOp::Gt => Op::Gt,
                    BinOp::GtEq => Op::GtEq,
                    BinOp::And | BinOp::Or => unreachable!(),
                };
                self.chunk.emit(code, *span);
            }
            Expr::Call { callee, args, span } => {
                for a in args {
                    self.compile_expr(a)?;
                }
                self.chunk.emit(
                    Op::Call {
                        callee: callee.clone(),
                        argc: args.len(),
                    },
                    *span,
                );
            }
            Expr::Index {
                target,
                index,
                span,
            } => {
                self.compile_expr(target)?;
                self.compile_expr(index)?;
                self.chunk.emit(Op::GetIndex, *span);
            }
        }
        Ok(())
    }
}

/// Exact integer square root `floor(sqrt(n))` over `u128` via bit-by-bit Newton/digit iteration.
fn isqrt_u128(n: u128) -> u128 {
    if n < 2 {
        return n;
    }
    let mut x0 = 1u128 << ((128 - n.leading_zeros()).div_ceil(2));
    loop {
        let x1 = (x0 + n / x0) >> 1;
        if x1 >= x0 {
            return x0;
        }
        x0 = x1;
    }
}

/// Resumable cooperative Virtual Machine executing KlastScript `.ks` programs and REPL sessions.
pub struct KlastScriptVm {
    functions: Vec<CompiledFunc>,
    func_map: BTreeMap<String, usize>,
    globals: BTreeMap<String, Value>,
    frames: Vec<CallFrame>,
    stack: Vec<Value>,
    exec_state: ExecutionState,
    awaiting_host_reply: bool,
    pending_host_span: Span,
    pending_output: String,
    pending_canvas_ops: Vec<CanvasOp>,
    tui_canvas: TuiCanvas,
    tui_canvas_shown: bool,
    rng_state: u64,
    total_steps_executed: u64,
}

impl Default for KlastScriptVm {
    fn default() -> Self {
        Self::new()
    }
}

impl KlastScriptVm {
    /// Creates an empty [`KlastScriptVm`] with clean global state.
    pub fn new() -> Self {
        Self {
            functions: Vec::new(),
            func_map: BTreeMap::new(),
            globals: BTreeMap::new(),
            frames: Vec::new(),
            stack: Vec::new(),
            exec_state: ExecutionState::Idle,
            awaiting_host_reply: false,
            pending_host_span: Span::default(),
            pending_output: String::new(),
            pending_canvas_ops: Vec::new(),
            tui_canvas: TuiCanvas::default(),
            tui_canvas_shown: false,
            rng_state: 0x9E37_79B9_7F4A_7C15,
            total_steps_executed: 0,
        }
    }

    /// Reference to the VM's built-in Braille/ASCII plane-geometry [`TuiCanvas`].
    pub const fn tui_canvas(&self) -> &TuiCanvas {
        &self.tui_canvas
    }

    /// Returns `true` and clears the flag if `canvas_show()` was invoked since the last check
    /// (used by `ScriptActor` for optional vector pixel-mode forwarding into `CompositorActor`).
    pub fn take_tui_canvas_shown(&mut self) -> bool {
        let was = self.tui_canvas_shown;
        self.tui_canvas_shown = false;
        was
    }

    /// Mixes hardware timer ticks or keystroke timing jitter into the VM's 64-bit SplitMix64 PRNG
    /// (used by `rand_int(min, max)`).
    pub fn seed_rng(&mut self, entropy: u64) {
        self.rng_state = self
            .rng_state
            .wrapping_add(entropy ^ 0xBF58_476D_1CE4_E5B9);
        let _ = self.next_rand_u64();
    }

    fn next_rand_u64(&mut self) -> u64 {
        self.rng_state = self.rng_state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng_state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Current cooperative [`ExecutionState`] of this VM (`Running`, `WaitingForInput`,
    /// `WaitingForDialog`, `Sleeping`, `WaitingForHost`, `Finished`, or `Idle`).
    pub const fn execution_state(&self) -> ExecutionState {
        self.exec_state
    }

    /// Parses and compiles `source`, preparing the VM to execute from top-level entry frame `0`.
    ///
    /// When `repl_mode` is `true`, previously defined `let` globals and `func` definitions are
    /// preserved across evaluations, and a trailing bare expression returns its [`Value`].
    pub fn load_source(&mut self, source: &str, repl_mode: bool) -> Result<(), ScriptError> {
        let program: Program = parse_program(source)?;
        self.load_program(&program, repl_mode)
    }

    /// Compiles an already-parsed [`Program`] AST into this VM.
    pub fn load_program(&mut self, program: &Program, repl_mode: bool) -> Result<(), ScriptError> {
        if !repl_mode {
            self.functions.clear();
            self.func_map.clear();
            self.globals.clear();
        }
        self.frames.clear();
        self.stack.clear();
        self.awaiting_host_reply = false;

        // Slot 0 is reserved for `<main>` (or the latest REPL snippet entry chunk).
        if self.functions.is_empty() {
            self.functions.push(CompiledFunc {
                arity: 0,
                chunk: Chunk::new(),
            });
        }

        let mut compiler = FuncCompiler::new(
            true,
            &[],
            &mut self.functions,
            &mut self.func_map,
            repl_mode,
        );
        let kept_expr = compiler.compile_stmts(&program.stmts)?;
        let end_span = Span::default();
        if !kept_expr {
            compiler.chunk.emit(Op::Null, end_span);
        }
        compiler.chunk.emit(Op::Return, end_span);

        let num_locals = compiler.chunk.num_locals;
        self.functions[0] = CompiledFunc {
            arity: 0,
            chunk: compiler.chunk,
        };

        self.stack.resize(num_locals, Value::Null);
        self.frames.push(CallFrame {
            func_id: 0,
            ip: 0,
            bp: 0,
        });
        self.exec_state = ExecutionState::Running;
        Ok(())
    }

    /// Returns `true` if the VM currently has an active execution stack that hasn't finished.
    pub fn is_running(&self) -> bool {
        !self.frames.is_empty()
    }

    /// Returns `true` if the VM is suspended waiting for [`Self::resume_host_call`].
    pub const fn is_awaiting_host(&self) -> bool {
        self.awaiting_host_reply
    }

    /// Total bytecode steps executed by this VM instance.
    pub const fn total_steps_executed(&self) -> u64 {
        self.total_steps_executed
    }

    /// Drains any accumulated `print(...)` output text since the last drain.
    pub fn take_output(&mut self) -> Option<String> {
        if self.pending_output.is_empty() {
            None
        } else {
            Some(core::mem::take(&mut self.pending_output))
        }
    }

    /// Drains buffered 2D [`CanvasOp`] commands emitted since the last flush.
    pub fn take_canvas_ops(&mut self) -> Vec<CanvasOp> {
        core::mem::take(&mut self.pending_canvas_ops)
    }

    /// Returns `true` if buffered 2D [`CanvasOp`]s are waiting to be flushed to `CompositorActor`.
    pub fn has_pending_canvas_ops(&self) -> bool {
        !self.pending_canvas_ops.is_empty()
    }

    /// Aborts any in-progress execution frame stack (used on `Ctrl+C` inside the REPL so user
    /// globals & functions stay intact while returning cleanly to the `ks> ` prompt).
    pub fn abort_current_execution(&mut self) {
        self.frames.clear();
        self.stack.clear();
        self.awaiting_host_reply = false;
        self.exec_state = ExecutionState::Finished;
    }

    /// Supplies the asynchronous return [`Value`] for a pending [`VmStepOutcome::HostCall`].
    pub fn resume_host_call(&mut self, return_value: Value) {
        if self.awaiting_host_reply {
            self.awaiting_host_reply = false;
            self.exec_state = ExecutionState::Running;
            self.stack.push(return_value);
        }
    }

    /// Converts an asynchronous host failure (e.g., `GpioActor` rejecting a protected system pin)
    /// into a line-accurate [`ScriptError`] and unwinds current execution cleanly.
    pub fn fail_host_call(&mut self, message: impl Into<String>) -> ScriptError {
        let span = self.pending_host_span;
        self.abort_current_execution();
        ScriptError::runtime(span, message)
    }

    /// Executes up to `budget` bytecode instructions before yielding cooperatively.
    pub fn run_steps(&mut self, budget: usize) -> Result<VmStepOutcome, ScriptError> {
        let res = self.run_steps_inner(budget);
        if res.is_err() {
            self.abort_current_execution();
        }
        res
    }

    fn run_steps_inner(&mut self, budget: usize) -> Result<VmStepOutcome, ScriptError> {
        if self.awaiting_host_reply {
            return Err(ScriptError::runtime(
                self.pending_host_span,
                "VM stepped while still awaiting host actor response",
            ));
        }
        if self.frames.is_empty() {
            self.exec_state = ExecutionState::Finished;
            return Ok(VmStepOutcome::Finished(None));
        }
        self.exec_state = ExecutionState::Running;

        let max_steps = budget.max(1);
        for _ in 0..max_steps {
            let frame_idx = self.frames.len() - 1;
            let func_id = self.frames[frame_idx].func_id;
            let ip = self.frames[frame_idx].ip;
            let bp = self.frames[frame_idx].bp;

            let op = self.functions[func_id].chunk.ops[ip].clone();
            let span = self.functions[func_id].chunk.spans[ip];
            self.frames[frame_idx].ip = ip + 1;
            self.total_steps_executed = self.total_steps_executed.saturating_add(1);

            match op {
                Op::Const(cid) => {
                    let val = self.functions[func_id].chunk.constants[cid].clone();
                    self.stack.push(val);
                }
                Op::Null => self.stack.push(Value::Null),
                Op::True => self.stack.push(Value::Bool(true)),
                Op::False => self.stack.push(Value::Bool(false)),
                Op::Pop => {
                    let _ = self.pop_val(span)?;
                }
                Op::GetLocal(slot) => {
                    let val = self.stack[bp + slot].clone();
                    self.stack.push(val);
                }
                Op::SetLocal(slot) => {
                    let val = self.pop_val(span)?;
                    self.stack[bp + slot] = val;
                }
                Op::GetGlobal(name) => {
                    let Some(val) = self.globals.get(&name).cloned() else {
                        return Err(ScriptError::runtime(
                            span,
                            format!("undefined variable '{name}' (use 'let {name} = ...' first)"),
                        ));
                    };
                    self.stack.push(val);
                }
                Op::SetGlobal(name) => {
                    let val = self.pop_val(span)?;
                    self.globals.insert(name, val);
                }
                Op::MakeList(count) => {
                    let start = self.stack.len().saturating_sub(count);
                    let items = self.stack.split_off(start);
                    self.stack.push(Value::List(items));
                }
                Op::GetIndex => {
                    let idx_val = self.pop_val(span)?;
                    let target = self.pop_val(span)?;
                    let idx = idx_val.as_int(span, "index")?;
                    match target {
                        Value::List(items) => {
                            if idx < 0 || (idx as usize) >= items.len() {
                                return Err(ScriptError::runtime(
                                    span,
                                    format!(
                                        "list index {idx} out of bounds (length is {})",
                                        items.len()
                                    ),
                                ));
                            }
                            self.stack.push(items[idx as usize].clone());
                        }
                        Value::Str(s) => {
                            let chars: Vec<char> = s.chars().collect();
                            if idx < 0 || (idx as usize) >= chars.len() {
                                return Err(ScriptError::runtime(
                                    span,
                                    format!(
                                        "string index {idx} out of bounds (length is {})",
                                        chars.len()
                                    ),
                                ));
                            }
                            let mut single = String::with_capacity(4);
                            single.push(chars[idx as usize]);
                            self.stack.push(Value::Str(single));
                        }
                        other => {
                            return Err(ScriptError::runtime(
                                span,
                                format!("cannot index into {}", other.type_name()),
                            ));
                        }
                    }
                }
                Op::SetLocalIndex(slot) => {
                    let val = self.pop_val(span)?;
                    let idx = self.pop_val(span)?.as_int(span, "list index")?;
                    Self::mutate_list_elem(&mut self.stack[bp + slot], idx, val, span)?;
                }
                Op::SetGlobalIndex(name) => {
                    let val = self.pop_val(span)?;
                    let idx = self.pop_val(span)?.as_int(span, "list index")?;
                    let Some(target) = self.globals.get_mut(&name) else {
                        return Err(ScriptError::runtime(
                            span,
                            format!("undefined list variable '{name}'"),
                        ));
                    };
                    Self::mutate_list_elem(target, idx, val, span)?;
                }
                Op::Neg => {
                    let v = self.pop_val(span)?.as_int(span, "unary '-'")?;
                    let neg = v.checked_neg().ok_or_else(|| {
                        ScriptError::runtime(span, "integer overflow in unary '-'")
                    })?;
                    self.stack.push(Value::Int(neg));
                }
                Op::Not => {
                    let v = self.pop_val(span)?;
                    self.stack.push(Value::Bool(!v.is_truthy()));
                }
                Op::Add => {
                    let rhs = self.pop_val(span)?;
                    let lhs = self.pop_val(span)?;
                    match (&lhs, &rhs) {
                        (Value::Int(a), Value::Int(b)) => {
                            let sum = a.checked_add(*b).ok_or_else(|| {
                                ScriptError::runtime(span, "integer overflow in '+'")
                            })?;
                            self.stack.push(Value::Int(sum));
                        }
                        (Value::Str(_), _) | (_, Value::Str(_)) => {
                            let mut s = lhs.to_display_string();
                            s.push_str(&rhs.to_display_string());
                            self.stack.push(Value::Str(s));
                        }
                        (Value::List(a), Value::List(b)) => {
                            if a.len() + b.len() > MAX_LIST_LEN {
                                return Err(ScriptError::runtime(
                                    span,
                                    "concatenated list exceeds maximum allowed length",
                                ));
                            }
                            let mut joined = Vec::with_capacity(a.len() + b.len());
                            joined.extend_from_slice(a);
                            joined.extend_from_slice(b);
                            self.stack.push(Value::List(joined));
                        }
                        _ => {
                            return Err(ScriptError::runtime(
                                span,
                                format!(
                                    "cannot apply '+' to {} and {}",
                                    lhs.type_name(),
                                    rhs.type_name()
                                ),
                            ));
                        }
                    }
                }
                Op::Sub => self.exec_int_binop(span, "'-'", i64::checked_sub)?,
                Op::Mul => self.exec_int_binop(span, "'*'", i64::checked_mul)?,
                Op::Div => {
                    let b = self.pop_val(span)?.as_int(span, "'/'")?;
                    let a = self.pop_val(span)?.as_int(span, "'/'")?;
                    if b == 0 {
                        return Err(ScriptError::runtime(span, "division by zero"));
                    }
                    let q = a.checked_div(b).ok_or_else(|| {
                        ScriptError::runtime(span, "integer overflow in '/'")
                    })?;
                    self.stack.push(Value::Int(q));
                }
                Op::Rem => {
                    let b = self.pop_val(span)?.as_int(span, "'%'")?;
                    let a = self.pop_val(span)?.as_int(span, "'%'")?;
                    if b == 0 {
                        return Err(ScriptError::runtime(span, "modulo by zero"));
                    }
                    let r = a.checked_rem(b).ok_or_else(|| {
                        ScriptError::runtime(span, "integer overflow in '%'")
                    })?;
                    self.stack.push(Value::Int(r));
                }
                Op::Eq => {
                    let rhs = self.pop_val(span)?;
                    let lhs = self.pop_val(span)?;
                    self.stack.push(Value::Bool(lhs == rhs));
                }
                Op::NotEq => {
                    let rhs = self.pop_val(span)?;
                    let lhs = self.pop_val(span)?;
                    self.stack.push(Value::Bool(lhs != rhs));
                }
                Op::Lt => self.exec_cmp_op(span, "'<'", |a, b| a < b, |a, b| a < b)?,
                Op::LtEq => self.exec_cmp_op(span, "'<='", |a, b| a <= b, |a, b| a <= b)?,
                Op::Gt => self.exec_cmp_op(span, "'>'", |a, b| a > b, |a, b| a > b)?,
                Op::GtEq => self.exec_cmp_op(span, "'>='", |a, b| a >= b, |a, b| a >= b)?,
                Op::Jump(target) => {
                    self.frames[frame_idx].ip = target;
                }
                Op::JumpIfFalse(target) => {
                    let cond = self.pop_val(span)?;
                    if !cond.is_truthy() {
                        self.frames[frame_idx].ip = target;
                    }
                }
                Op::JumpIfFalseKeep(target) => {
                    let cond = self.peek_val(span)?;
                    if !cond.is_truthy() {
                        self.frames[frame_idx].ip = target;
                    }
                }
                Op::JumpIfTrueKeep(target) => {
                    let cond = self.peek_val(span)?;
                    if cond.is_truthy() {
                        self.frames[frame_idx].ip = target;
                    }
                }
                Op::Call { callee, argc } => {
                    if let Some(&target_func_id) = self.func_map.get(&callee) {
                        let arity = self.functions[target_func_id].arity;
                        if argc != arity {
                            return Err(ScriptError::runtime(
                                span,
                                format!(
                                    "function '{callee}' expects {arity} argument(s), got {argc}"
                                ),
                            ));
                        }
                        if self.frames.len() >= MAX_CALL_DEPTH {
                            return Err(ScriptError::runtime(
                                span,
                                format!(
                                    "maximum recursion depth ({MAX_CALL_DEPTH}) exceeded in '{callee}'"
                                ),
                            ));
                        }
                        let new_bp = self.stack.len() - argc;
                        let total_locals = self.functions[target_func_id].chunk.num_locals;
                        if total_locals > argc {
                            self.stack
                                .resize(new_bp + total_locals, Value::Null);
                        }
                        self.frames.push(CallFrame {
                            func_id: target_func_id,
                            ip: 0,
                            bp: new_bp,
                        });
                    } else if let Some(host_req) = self.invoke_builtin(&callee, argc, span)? {
                        self.awaiting_host_reply = true;
                        self.pending_host_span = span;
                        self.exec_state = host_req.execution_state();
                        return Ok(VmStepOutcome::HostCall(host_req));
                    }
                }
                Op::Return => {
                    let ret_val = self.pop_val(span)?;
                    let popped = self.frames.pop().unwrap();
                    self.stack.truncate(popped.bp);
                    if self.frames.is_empty() {
                        self.exec_state = ExecutionState::Finished;
                        let out = if ret_val == Value::Null {
                            None
                        } else {
                            Some(ret_val)
                        };
                        return Ok(VmStepOutcome::Finished(out));
                    }
                    self.stack.push(ret_val);
                }
            }
        }

        Ok(VmStepOutcome::Yielded)
    }

    fn pop_val(&mut self, span: Span) -> Result<Value, ScriptError> {
        self.stack
            .pop()
            .ok_or_else(|| ScriptError::runtime(span, "internal VM operand stack underflow"))
    }

    fn peek_val(&self, span: Span) -> Result<&Value, ScriptError> {
        self.stack
            .last()
            .ok_or_else(|| ScriptError::runtime(span, "internal VM operand stack empty"))
    }

    fn mutate_list_elem(
        target: &mut Value,
        idx: i64,
        val: Value,
        span: Span,
    ) -> Result<(), ScriptError> {
        match target {
            Value::List(items) => {
                if idx < 0 || (idx as usize) >= items.len() {
                    return Err(ScriptError::runtime(
                        span,
                        format!(
                            "list index {idx} out of bounds (length is {})",
                            items.len()
                        ),
                    ));
                }
                items[idx as usize] = val;
                Ok(())
            }
            other => Err(ScriptError::runtime(
                span,
                format!("cannot assign index on {}", other.type_name()),
            )),
        }
    }

    fn exec_int_binop<F>(&mut self, span: Span, label: &str, op: F) -> Result<(), ScriptError>
    where
        F: FnOnce(i64, i64) -> Option<i64>,
    {
        let b = self.pop_val(span)?.as_int(span, label)?;
        let a = self.pop_val(span)?.as_int(span, label)?;
        let res = op(a, b)
            .ok_or_else(|| ScriptError::runtime(span, format!("integer overflow in {label}")))?;
        self.stack.push(Value::Int(res));
        Ok(())
    }

    fn exec_cmp_op<FI, FS>(
        &mut self,
        span: Span,
        label: &str,
        int_cmp: FI,
        str_cmp: FS,
    ) -> Result<(), ScriptError>
    where
        FI: FnOnce(i64, i64) -> bool,
        FS: FnOnce(&str, &str) -> bool,
    {
        let rhs = self.pop_val(span)?;
        let lhs = self.pop_val(span)?;
        match (&lhs, &rhs) {
            (Value::Int(a), Value::Int(b)) => self.stack.push(Value::Bool(int_cmp(*a, *b))),
            (Value::Str(a), Value::Str(b)) => self.stack.push(Value::Bool(str_cmp(a, b))),
            _ => {
                return Err(ScriptError::runtime(
                    span,
                    format!(
                        "cannot compare {} and {} with {label}",
                        lhs.type_name(),
                        rhs.type_name()
                    ),
                ));
            }
        }
        Ok(())
    }

    fn pop_args(&mut self, argc: usize) -> Vec<Value> {
        let start = self.stack.len().saturating_sub(argc);
        self.stack.split_off(start)
    }

    fn check_arity(name: &str, got: usize, expected: usize, span: Span) -> Result<(), ScriptError> {
        if got != expected {
            Err(ScriptError::runtime(
                span,
                format!("built-in '{name}' expects {expected} argument(s), got {got}"),
            ))
        } else {
            Ok(())
        }
    }

    fn parse_pin(val: &Value, span: Span, fn_name: &str) -> Result<u8, ScriptError> {
        let p = val.as_int(span, fn_name)?;
        if !(0..=53).contains(&p) {
            return Err(ScriptError::runtime(
                span,
                format!("{fn_name}: GPIO pin {p} out of BCM283x range (0..53)"),
            ));
        }
        Ok(p as u8)
    }

    fn invoke_builtin(
        &mut self,
        name: &str,
        argc: usize,
        span: Span,
    ) -> Result<Option<HostRequest>, ScriptError> {
        let args = self.pop_args(argc);
        match name {
            "print" => {
                let line = format_print_line(&args);
                self.pending_output.push_str(&line);
                self.stack.push(Value::Null);
                Ok(None)
            }

            "input" | "input_num" => {
                if args.len() > 1 {
                    return Err(ScriptError::runtime(
                        span,
                        format!("built-in '{name}' expects 0 or 1 argument, got {}", args.len()),
                    ));
                }
                let prompt = args
                    .first()
                    .map_or_else(String::new, Value::to_display_string);
                Ok(Some(HostRequest::Input {
                    prompt,
                    numeric: name == "input_num",
                    span,
                }))
            }

            "rand_int" => {
                Self::check_arity("rand_int", args.len(), 2, span)?;
                let lo = args[0].as_int(span, "rand_int(min, max)")?;
                let hi = args[1].as_int(span, "rand_int(min, max)")?;
                if lo > hi {
                    return Err(ScriptError::runtime(
                        span,
                        format!("rand_int(min, max): min ({lo}) cannot exceed max ({hi})"),
                    ));
                }
                let span_u128 = (hi as i128 - lo as i128 + 1) as u128;
                let r = (self.next_rand_u64() as u128) % span_u128;
                let chosen = (lo as i128 + r as i128) as i64;
                self.stack.push(Value::Int(chosen));
                Ok(None)
            }

            "dialog_msg" => {
                Self::check_arity("dialog_msg", args.len(), 2, span)?;
                let title = args[0].to_display_string();
                let message = args[1].to_display_string();
                Ok(Some(HostRequest::DialogMsg {
                    title,
                    message,
                    span,
                }))
            }

            "dialog_ask" => {
                Self::check_arity("dialog_ask", args.len(), 2, span)?;
                let title = args[0].to_display_string();
                let question = args[1].to_display_string();
                Ok(Some(HostRequest::DialogAsk {
                    title,
                    question,
                    span,
                }))
            }

            "dialog_choice" => {
                Self::check_arity("dialog_choice", args.len(), 3, span)?;
                let title = args[0].to_display_string();
                let question = args[1].to_display_string();
                let options = match &args[2] {
                    Value::List(items) => {
                        if items.is_empty() {
                            return Err(ScriptError::runtime(
                                span,
                                "dialog_choice options_list cannot be empty",
                            ));
                        }
                        if items.len() > 16 {
                            return Err(ScriptError::runtime(
                                span,
                                "dialog_choice supports at most 16 menu options",
                            ));
                        }
                        items.iter().map(Value::to_display_string).collect()
                    }
                    other => {
                        return Err(ScriptError::runtime(
                            span,
                            format!(
                                "dialog_choice expects List of options as 3rd argument, got {}",
                                other.type_name()
                            ),
                        ));
                    }
                };
                Ok(Some(HostRequest::DialogChoice {
                    title,
                    question,
                    options,
                    span,
                }))
            }

            "str" => {
                Self::check_arity("str", args.len(), 1, span)?;
                self.stack.push(Value::Str(args[0].to_display_string()));
                Ok(None)
            }

            "int" => {
                Self::check_arity("int", args.len(), 1, span)?;
                let v = match &args[0] {
                    Value::Int(n) => *n,
                    Value::Bool(b) => i64::from(*b),
                    Value::Str(s) => {
                        let t = s.trim();
                        if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                            i64::from_str_radix(hex, 16)
                        } else {
                            t.parse::<i64>()
                        }
                        .map_err(|_| {
                            ScriptError::runtime(
                                span,
                                format!("int() could not parse \"{s}\" as an integer"),
                            )
                        })?
                    }
                    other => {
                        return Err(ScriptError::runtime(
                            span,
                            format!("cannot convert {} to Int", other.type_name()),
                        ));
                    }
                };
                self.stack.push(Value::Int(v));
                Ok(None)
            }

            "len" => {
                Self::check_arity("len", args.len(), 1, span)?;
                let n = match &args[0] {
                    Value::Str(s) => s.chars().count() as i64,
                    Value::List(xs) => xs.len() as i64,
                    other => {
                        return Err(ScriptError::runtime(
                            span,
                            format!("len() expects String or List, got {}", other.type_name()),
                        ));
                    }
                };
                self.stack.push(Value::Int(n));
                Ok(None)
            }

            "type" => {
                Self::check_arity("type", args.len(), 1, span)?;
                self.stack
                    .push(Value::Str(String::from(args[0].type_name())));
                Ok(None)
            }

            "push" | "append" => {
                Self::check_arity(name, args.len(), 2, span)?;
                let mut iter = args.into_iter();
                let first = iter.next().unwrap();
                let item = iter.next().unwrap();
                match first {
                    Value::List(mut xs) => {
                        if xs.len() >= MAX_LIST_LEN {
                            return Err(ScriptError::runtime(
                                span,
                                "list reached maximum allowed capacity",
                            ));
                        }
                        xs.push(item);
                        self.stack.push(Value::List(xs));
                        Ok(None)
                    }
                    other => Err(ScriptError::runtime(
                        span,
                        format!("{name}() expects List as first argument, got {}", other.type_name()),
                    )),
                }
            }

            "range" => {
                Self::check_arity("range", args.len(), 2, span)?;
                let a = args[0].as_int(span, "range(start, end)")?;
                let b = args[1].as_int(span, "range(start, end)")?;
                let count = (b - a).max(0) as usize;
                if count > MAX_LIST_LEN {
                    return Err(ScriptError::runtime(
                        span,
                        format!("range({a}, {b}) exceeds maximum list length ({MAX_LIST_LEN})"),
                    ));
                }
                let list: Vec<Value> = (a..b).map(Value::Int).collect();
                self.stack.push(Value::List(list));
                Ok(None)
            }

            "abs" | "math_abs" => {
                Self::check_arity(name, args.len(), 1, span)?;
                let n = args[0].as_int(span, "math_abs()")?;
                self.stack.push(Value::Int(n.saturating_abs()));
                Ok(None)
            }

            "sqrt" | "math_sqrt" => {
                Self::check_arity(name, args.len(), 1, span)?;
                let n = args[0].as_int(span, "math_sqrt()")?;
                if n < 0 {
                    return Err(ScriptError::runtime(
                        span,
                        format!("math_sqrt() expects non-negative integer, got {n}"),
                    ));
                }
                self.stack.push(Value::Int(isqrt_u128(n as u128) as i64));
                Ok(None)
            }

            "min" | "math_min" => {
                Self::check_arity(name, args.len(), 2, span)?;
                let a = args[0].as_int(span, "math_min()")?;
                let b = args[1].as_int(span, "math_min()")?;
                self.stack.push(Value::Int(a.min(b)));
                Ok(None)
            }

            "max" | "math_max" => {
                Self::check_arity(name, args.len(), 2, span)?;
                let a = args[0].as_int(span, "math_max()")?;
                let b = args[1].as_int(span, "math_max()")?;
                self.stack.push(Value::Int(a.max(b)));
                Ok(None)
            }

            "canvas_create" => {
                Self::check_arity("canvas_create", args.len(), 2, span)?;
                let w = args[0].as_int(span, "canvas_create width")?;
                let h = args[1].as_int(span, "canvas_create height")?;
                if w <= 0 || h <= 0 {
                    return Err(ScriptError::runtime(
                        span,
                        "canvas_create(width, height) dimensions must be positive",
                    ));
                }
                let prev_mode = self.tui_canvas.mode();
                self.tui_canvas = TuiCanvas::new(w as u32, h as u32);
                self.tui_canvas.set_mode(prev_mode);
                self.stack.push(Value::Null);
                Ok(None)
            }

            "canvas_mode" => {
                Self::check_arity("canvas_mode", args.len(), 1, span)?;
                let m = args[0].to_display_string().trim().to_ascii_lowercase();
                match m.as_str() {
                    "braille" | "unicode" => self.tui_canvas.set_mode(TuiCanvasMode::Braille),
                    "ascii" | "text" => self.tui_canvas.set_mode(TuiCanvasMode::Ascii),
                    _ => {
                        return Err(ScriptError::runtime(
                            span,
                            format!("canvas_mode expects \"braille\" or \"ascii\", got \"{m}\""),
                        ));
                    }
                }
                self.stack.push(Value::Null);
                Ok(None)
            }

            "canvas_show" => {
                Self::check_arity("canvas_show", args.len(), 0, span)?;
                let rendered = self.tui_canvas.render_framed();
                self.pending_output.push_str(&rendered);
                self.tui_canvas_shown = true;
                self.stack.push(Value::Null);
                Ok(None)
            }

            "geo_axes" => {
                Self::check_arity("geo_axes", args.len(), 3, span)?;
                let ox = args[0].as_int(span, "geo_axes origin_x")? as i32;
                let oy = args[1].as_int(span, "geo_axes origin_y")? as i32;
                let step = args[2].as_int(span, "geo_axes step")?.max(1) as i32;
                self.tui_canvas.draw_axes(ox, oy, step);
                self.stack.push(Value::Null);
                Ok(None)
            }

            "geo_point" => {
                if args.len() != 2 && args.len() != 3 {
                    return Err(ScriptError::runtime(
                        span,
                        format!("built-in 'geo_point' expects 2 or 3 arguments, got {}", args.len()),
                    ));
                }
                let x = args[0].as_int(span, "geo_point x")? as i32;
                let y = args[1].as_int(span, "geo_point y")? as i32;
                let label = if args.len() == 3 {
                    args[2].to_display_string()
                } else {
                    String::new()
                };
                self.tui_canvas.plot_point(x, y, &label);
                self.stack.push(Value::Null);
                Ok(None)
            }

            "geo_line" => {
                Self::check_arity("geo_line", args.len(), 4, span)?;
                let x1 = args[0].as_int(span, "geo_line x1")? as i32;
                let y1 = args[1].as_int(span, "geo_line y1")? as i32;
                let x2 = args[2].as_int(span, "geo_line x2")? as i32;
                let y2 = args[3].as_int(span, "geo_line y2")? as i32;
                self.tui_canvas.draw_line(x1, y1, x2, y2);
                self.stack.push(Value::Null);
                Ok(None)
            }

            "geo_triangle" => {
                Self::check_arity("geo_triangle", args.len(), 6, span)?;
                let x1 = args[0].as_int(span, "geo_triangle x1")? as i32;
                let y1 = args[1].as_int(span, "geo_triangle y1")? as i32;
                let x2 = args[2].as_int(span, "geo_triangle x2")? as i32;
                let y2 = args[3].as_int(span, "geo_triangle y2")? as i32;
                let x3 = args[4].as_int(span, "geo_triangle x3")? as i32;
                let y3 = args[5].as_int(span, "geo_triangle y3")? as i32;
                self.tui_canvas.draw_triangle(x1, y1, x2, y2, x3, y3);
                self.stack.push(Value::Null);
                Ok(None)
            }

            "geo_rect" => {
                Self::check_arity("geo_rect", args.len(), 4, span)?;
                let x = args[0].as_int(span, "geo_rect x")? as i32;
                let y = args[1].as_int(span, "geo_rect y")? as i32;
                let w = args[2].as_int(span, "geo_rect width")? as i32;
                let h = args[3].as_int(span, "geo_rect height")? as i32;
                self.tui_canvas.draw_rect(x, y, w, h);
                self.stack.push(Value::Null);
                Ok(None)
            }

            "geo_circle" => {
                Self::check_arity("geo_circle", args.len(), 3, span)?;
                let cx = args[0].as_int(span, "geo_circle cx")? as i32;
                let cy = args[1].as_int(span, "geo_circle cy")? as i32;
                let r = args[2].as_int(span, "geo_circle radius")?;
                if r < 0 {
                    return Err(ScriptError::runtime(
                        span,
                        "geo_circle radius cannot be negative",
                    ));
                }
                self.tui_canvas.draw_circle(cx, cy, r as i32);
                self.stack.push(Value::Null);
                Ok(None)
            }

            "geo_distance" => {
                Self::check_arity("geo_distance", args.len(), 4, span)?;
                let x1 = args[0].as_int(span, "geo_distance x1")? as i128;
                let y1 = args[1].as_int(span, "geo_distance y1")? as i128;
                let x2 = args[2].as_int(span, "geo_distance x2")? as i128;
                let y2 = args[3].as_int(span, "geo_distance y2")? as i128;
                let dx = x2 - x1;
                let dy = y2 - y1;
                let d2 = (dx * dx + dy * dy) as u128;
                // Compute `round(sqrt(d2))` purely in integer arithmetic via `(isqrt(4 * d2) + 1) / 2`
                let rounded = ((isqrt_u128(d2.saturating_mul(4)) + 1) / 2) as i64;
                self.stack.push(Value::Int(rounded));
                Ok(None)
            }

            "geo_triangle_area" => {
                Self::check_arity("geo_triangle_area", args.len(), 6, span)?;
                let x1 = args[0].as_int(span, "geo_triangle_area x1")? as i128;
                let y1 = args[1].as_int(span, "geo_triangle_area y1")? as i128;
                let x2 = args[2].as_int(span, "geo_triangle_area x2")? as i128;
                let y2 = args[3].as_int(span, "geo_triangle_area y2")? as i128;
                let x3 = args[4].as_int(span, "geo_triangle_area x3")? as i128;
                let y3 = args[5].as_int(span, "geo_triangle_area y3")? as i128;
                let shoelace2 = (x1 * (y2 - y3) + x2 * (y3 - y1) + x3 * (y1 - y2)).abs();
                self.stack.push(Value::Int((shoelace2 / 2) as i64));
                Ok(None)
            }

            "geo_rect_area" => {
                Self::check_arity("geo_rect_area", args.len(), 2, span)?;
                let w = args[0].as_int(span, "geo_rect_area w")?.saturating_abs() as i128;
                let h = args[1].as_int(span, "geo_rect_area h")?.saturating_abs() as i128;
                self.stack.push(Value::Int((w * h) as i64));
                Ok(None)
            }

            "geo_rect_perim" => {
                Self::check_arity("geo_rect_perim", args.len(), 2, span)?;
                let w = args[0].as_int(span, "geo_rect_perim w")?.saturating_abs() as i128;
                let h = args[1].as_int(span, "geo_rect_perim h")?.saturating_abs() as i128;
                self.stack.push(Value::Int((2 * (w + h)) as i64));
                Ok(None)
            }

            "sleep_ms" => {
                Self::check_arity("sleep_ms", args.len(), 1, span)?;
                let ms = args[0].as_int(span, "sleep_ms(ms)")?;
                if ms < 0 {
                    return Err(ScriptError::runtime(
                        span,
                        "sleep_ms(ms) duration cannot be negative",
                    ));
                }
                Ok(Some(HostRequest::SleepMs {
                    duration_ms: ms as u64,
                    span,
                }))
            }

            "gpio_mode" => {
                Self::check_arity("gpio_mode", args.len(), 2, span)?;
                let pin = Self::parse_pin(&args[0], span, "gpio_mode")?;
                let is_output = match &args[1] {
                    Value::Str(s) => {
                        let upper = s.trim().to_ascii_uppercase();
                        match upper.as_str() {
                            "OUTPUT" | "OUT" => true,
                            "INPUT" | "IN" => false,
                            _ => {
                                return Err(ScriptError::runtime(
                                    span,
                                    format!(
                                        "gpio_mode expects \"INPUT\" or \"OUTPUT\", got \"{s}\""
                                    ),
                                ));
                            }
                        }
                    }
                    other => {
                        return Err(ScriptError::runtime(
                            span,
                            format!(
                                "gpio_mode expects \"INPUT\" or \"OUTPUT\" string, got {}",
                                other.type_name()
                            ),
                        ));
                    }
                };
                Ok(Some(HostRequest::GpioMode {
                    pin,
                    is_output,
                    span,
                }))
            }

            "gpio_write" => {
                Self::check_arity("gpio_write", args.len(), 2, span)?;
                let pin = Self::parse_pin(&args[0], span, "gpio_write")?;
                let high = match &args[1] {
                    Value::Int(0) | Value::Bool(false) => false,
                    Value::Int(1) | Value::Bool(true) => true,
                    Value::Int(other) => {
                        return Err(ScriptError::runtime(
                            span,
                            format!("gpio_write level must be 0 (LOW) or 1 (HIGH), got {other}"),
                        ));
                    }
                    other => {
                        return Err(ScriptError::runtime(
                            span,
                            format!(
                                "gpio_write level must be 0 or 1, got {}",
                                other.type_name()
                            ),
                        ));
                    }
                };
                Ok(Some(HostRequest::GpioWrite { pin, high, span }))
            }

            "gpio_read" => {
                Self::check_arity("gpio_read", args.len(), 1, span)?;
                let pin = Self::parse_pin(&args[0], span, "gpio_read")?;
                Ok(Some(HostRequest::GpioRead { pin, span }))
            }

            "servo_angle" => {
                Self::check_arity("servo_angle", args.len(), 2, span)?;
                let pin = Self::parse_pin(&args[0], span, "servo_angle")?;
                let raw_deg = args[1].as_int(span, "servo_angle degrees")?;
                let degrees = raw_deg.clamp(0, 180) as u8;
                Ok(Some(HostRequest::ServoAngle { pin, degrees, span }))
            }

            "dht_read" => {
                if args.is_empty() || args.len() > 2 {
                    return Err(ScriptError::runtime(
                        span,
                        format!(
                            "dht_read(pin, model) expects 1 or 2 arguments, got {}",
                            args.len()
                        ),
                    ));
                }
                let pin = Self::parse_pin(&args[0], span, "dht_read")?;
                let is_dht22 = if args.len() == 1 {
                    false
                } else {
                    match &args[1] {
                        Value::Int(11) => false,
                        Value::Int(22) => true,
                        Value::Str(s) => match s.trim().to_ascii_uppercase().as_str() {
                            "DHT11" | "11" => false,
                            "DHT22" | "AM2302" | "22" => true,
                            _ => {
                                return Err(ScriptError::runtime(
                                    span,
                                    format!(
                                        "dht_read expects model \"DHT11\" or \"DHT22\", got \"{s}\""
                                    ),
                                ));
                            }
                        },
                        other => {
                            return Err(ScriptError::runtime(
                                span,
                                format!(
                                    "dht_read expects model \"DHT11\" or \"DHT22\", got {}",
                                    other.type_name()
                                ),
                            ));
                        }
                    }
                };
                Ok(Some(HostRequest::DhtRead {
                    pin,
                    is_dht22,
                    span,
                }))
            }

            "tone" => {
                Self::check_arity("tone", args.len(), 3, span)?;
                let pin = Self::parse_pin(&args[0], span, "tone")?;
                let raw_hz = args[1].as_int(span, "tone freq_hz")?;
                let raw_ms = args[2].as_int(span, "tone duration_ms")?;
                if raw_hz < 0 {
                    return Err(ScriptError::runtime(
                        span,
                        format!("tone() frequency cannot be negative, got {raw_hz}"),
                    ));
                }
                if raw_ms < 0 {
                    return Err(ScriptError::runtime(
                        span,
                        format!("tone() duration_ms cannot be negative, got {raw_ms}"),
                    ));
                }
                let freq_hz = if raw_hz == 0 {
                    0
                } else {
                    raw_hz.clamp(50, 8_000) as u16
                };
                let duration_ms = raw_ms.min(60_000) as u32;
                Ok(Some(HostRequest::Tone {
                    pin,
                    freq_hz,
                    duration_ms,
                    span,
                }))
            }

            "no_tone" => {
                Self::check_arity("no_tone", args.len(), 1, span)?;
                let pin = Self::parse_pin(&args[0], span, "no_tone")?;
                Ok(Some(HostRequest::NoTone { pin, span }))
            }

            "ultrasonic_cm" => {
                Self::check_arity("ultrasonic_cm", args.len(), 2, span)?;
                let trig_pin = Self::parse_pin(&args[0], span, "ultrasonic_cm trig_pin")?;
                let echo_pin = Self::parse_pin(&args[1], span, "ultrasonic_cm echo_pin")?;
                Ok(Some(HostRequest::UltrasonicCm {
                    trig_pin,
                    echo_pin,
                    span,
                }))
            }

            "oled_init" => {
                Self::check_arity("oled_init", args.len(), 0, span)?;
                Ok(Some(HostRequest::OledInit { span }))
            }

            "oled_clear" => {
                Self::check_arity("oled_clear", args.len(), 0, span)?;
                Ok(Some(HostRequest::OledClear { span }))
            }

            "oled_text" => {
                Self::check_arity("oled_text", args.len(), 3, span)?;
                let x = args[0].as_int(span, "oled_text x")? as i32;
                let y = args[1].as_int(span, "oled_text y")? as i32;
                let text = args[2].to_display_string();
                Ok(Some(HostRequest::OledText { x, y, text, span }))
            }

            "oled_rect" => {
                if args.len() != 4 && args.len() != 5 {
                    return Err(ScriptError::runtime(
                        span,
                        format!(
                            "oled_rect(x, y, w, h, filled) expects 4 or 5 arguments, got {}",
                            args.len()
                        ),
                    ));
                }
                let x = args[0].as_int(span, "oled_rect x")? as i32;
                let y = args[1].as_int(span, "oled_rect y")? as i32;
                let w = args[2].as_int(span, "oled_rect w")? as i32;
                let h = args[3].as_int(span, "oled_rect h")? as i32;
                let filled = if args.len() == 4 {
                    false
                } else {
                    match &args[4] {
                        Value::Bool(b) => *b,
                        Value::Int(0) => false,
                        Value::Int(_) => true,
                        other => {
                            return Err(ScriptError::runtime(
                                span,
                                format!(
                                    "oled_rect filled argument expects Bool (true/false) or 0/1, got {}",
                                    other.type_name()
                                ),
                            ));
                        }
                    }
                };
                Ok(Some(HostRequest::OledRect {
                    x,
                    y,
                    w,
                    h,
                    filled,
                    span,
                }))
            }

            "oled_line" => {
                Self::check_arity("oled_line", args.len(), 4, span)?;
                let x1 = args[0].as_int(span, "oled_line x1")? as i32;
                let y1 = args[1].as_int(span, "oled_line y1")? as i32;
                let x2 = args[2].as_int(span, "oled_line x2")? as i32;
                let y2 = args[3].as_int(span, "oled_line y2")? as i32;
                Ok(Some(HostRequest::OledLine {
                    x1,
                    y1,
                    x2,
                    y2,
                    span,
                }))
            }

            "oled_show" => {
                Self::check_arity("oled_show", args.len(), 0, span)?;
                Ok(Some(HostRequest::OledShow { span }))
            }

            "file_read" => {
                Self::check_arity("file_read", args.len(), 1, span)?;
                let raw = args[0].to_display_string();
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    return Err(ScriptError::runtime(
                        span,
                        "file_read(path) path cannot be empty",
                    ));
                }
                let path = if trimmed.starts_with('/') {
                    String::from(trimmed)
                } else {
                    format!("/{trimmed}")
                };
                Ok(Some(HostRequest::FileRead { path, span }))
            }

            "file_write" | "file_append" => {
                Self::check_arity(name, args.len(), 2, span)?;
                let raw = args[0].to_display_string();
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    return Err(ScriptError::runtime(
                        span,
                        format!("{name}(path, text) path cannot be empty"),
                    ));
                }
                let path = if trimmed.starts_with('/') {
                    String::from(trimmed)
                } else {
                    format!("/{trimmed}")
                };
                let content = args[1].to_display_string();
                let append = name == "file_append";
                Ok(Some(HostRequest::FileWrite {
                    path,
                    content,
                    append,
                    span,
                }))
            }

            "canvas_open" => {
                Self::check_arity("canvas_open", args.len(), 1, span)?;
                let title = args[0].to_display_string();
                Ok(Some(HostRequest::CanvasOpen { title, span }))
            }

            "canvas_clear" => {
                Self::check_arity("canvas_clear", args.len(), 1, span)?;
                let color = args[0].as_rgb_color(span)?;
                self.pending_canvas_ops.clear();
                self.pending_canvas_ops.push(CanvasOp::Clear { color });
                self.stack.push(Value::Null);
                Ok(None)
            }

            "canvas_rect" => {
                Self::check_arity("canvas_rect", args.len(), 5, span)?;
                let x = args[0].as_int(span, "canvas_rect x")?.max(0) as u32;
                let y = args[1].as_int(span, "canvas_rect y")?.max(0) as u32;
                let w = args[2].as_int(span, "canvas_rect w")?.max(0) as u32;
                let h = args[3].as_int(span, "canvas_rect h")?.max(0) as u32;
                let color = args[4].as_rgb_color(span)?;
                self.pending_canvas_ops
                    .push(CanvasOp::FillRect { x, y, w, h, color });
                self.stack.push(Value::Null);
                Ok(None)
            }

            "canvas_border" => {
                Self::check_arity("canvas_border", args.len(), 5, span)?;
                let x = args[0].as_int(span, "canvas_border x")?.max(0) as u32;
                let y = args[1].as_int(span, "canvas_border y")?.max(0) as u32;
                let w = args[2].as_int(span, "canvas_border w")?.max(0) as u32;
                let h = args[3].as_int(span, "canvas_border h")?.max(0) as u32;
                let color = args[4].as_rgb_color(span)?;
                self.pending_canvas_ops
                    .push(CanvasOp::DrawBorder { x, y, w, h, color });
                self.stack.push(Value::Null);
                Ok(None)
            }

            "canvas_text" => {
                Self::check_arity("canvas_text", args.len(), 4, span)?;
                let x = args[0].as_int(span, "canvas_text x")?.max(0) as u32;
                let y = args[1].as_int(span, "canvas_text y")?.max(0) as u32;
                let text = args[2].to_display_string();
                let color = args[3].as_rgb_color(span)?;
                self.pending_canvas_ops
                    .push(CanvasOp::DrawText { x, y, text, color });
                self.stack.push(Value::Null);
                Ok(None)
            }

            "canvas_present" => {
                Self::check_arity("canvas_present", args.len(), 0, span)?;
                Ok(Some(HostRequest::CanvasPresent { span }))
            }

            _ => Err(ScriptError::runtime(
                span,
                format!("unknown function '{name}'"),
            )),
        }
    }
}
