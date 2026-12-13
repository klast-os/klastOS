// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Host-side check: every localized example under `examples/en/` and `examples/ro/`
//! must tokenize and parse cleanly, and both language folders must stay in sync.

use std::fs;
use std::path::PathBuf;

fn examples_dir(lang: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join(lang)
}

fn ks_files(lang: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(examples_dir(lang))
        .unwrap_or_else(|e| panic!("cannot read examples/{lang}: {e}"))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|ext| ext == "ks"))
        .collect();
    files.sort();
    files
}

#[test]
fn all_localized_examples_parse() {
    for lang in ["en", "ro"] {
        let files = ks_files(lang);
        assert!(!files.is_empty(), "examples/{lang} has no .ks files");
        for path in files {
            let src = fs::read_to_string(&path).expect("example must be valid UTF-8");
            if let Err(err) = klastos_klastscript::parse_program(&src) {
                panic!("{} failed to parse: {:?}", path.display(), err);
            }
        }
    }
}

#[test]
fn english_and_romanian_example_sets_match() {
    // Each English example has exactly one Romanian counterpart.
    let pairs = [
        ("hello.ks", "salut.ks"),
        ("blink.ks", "led_intermitent.ks"),
        ("greet.ks", "bun_venit.ks"),
        ("guess_number.ks", "ghiceste_numarul.ks"),
        ("riddles.ks", "ghicitori.ks"),
        ("geometry.ks", "geometrie.ks"),
        ("dice.ks", "zaruri.ks"),
        ("canvas.ks", "panza.ks"),
        ("morse_sos.ks", "sos_morse.ks"),
        ("traffic_light.ks", "semafor.ks"),
        ("button_game.ks", "joc_buton.ks"),
        ("led_bar.ks", "bara_led.ks"),
        ("servo_gate.ks", "bariera_servo.ks"),
        ("weather_station.ks", "statie_meteo.ks"),
        ("music_box.ks", "cutiuta_muzicala.ks"),
        ("ultrasonic_radar.ks", "radar_ultrasonic.ks"),
        ("room_alarm.ks", "alarma_camera.ks"),
        ("smart_lamp.ks", "lampa_automata.ks"),
        ("pocket_oled.ks", "consola_oled.ks"),
    ];
    let en: Vec<String> = ks_files("en")
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    let ro: Vec<String> = ks_files("ro")
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(en.len(), pairs.len(), "unexpected English examples: {en:?}");
    assert_eq!(ro.len(), pairs.len(), "unexpected Romanian examples: {ro:?}");
    for (en_name, ro_name) in pairs {
        assert!(en.iter().any(|n| n == en_name), "missing examples/en/{en_name}");
        assert!(ro.iter().any(|n| n == ro_name), "missing examples/ro/{ro_name}");
    }
}

#[test]
fn piezo_ultrasonic_and_oled_builtins_suspend_and_resume() {
    use klastos_klastscript::{HostRequest, KlastScriptVm, Value, VmStepOutcome};

    let src = r#"
        tone(18, 440, 200)
        no_tone(18)
        let dist = ultrasonic_cm(23, 24)
        let ok = oled_init()
        oled_clear()
        oled_rect(0, 0, 128, 64, false)
        oled_text(8, 12, "Dist: " + str(dist) + " cm")
        oled_line(8, 28, 120, 28)
        oled_rect(8, 36, dist * 2, 10, true)
        oled_show()
        file_append("/alarm_log.txt", "Alert 1\n")
        let log_txt = file_read("/alarm_log.txt")
        print("ok=", ok, "dist=", dist, "log=", log_txt)
    "#;

    let mut vm = KlastScriptVm::new();
    vm.load_source(src, false).expect("compile script");

    // 1. tone(18, 440, 200)
    match vm.run_steps(256).unwrap() {
        VmStepOutcome::HostCall(HostRequest::Tone {
            pin,
            freq_hz,
            duration_ms,
            ..
        }) => {
            assert_eq!((pin, freq_hz, duration_ms), (18, 440, 200));
        }
        other => panic!("expected Tone, got {other:?}"),
    }
    vm.resume_host_call(Value::Null);

    // 2. no_tone(18)
    match vm.run_steps(256).unwrap() {
        VmStepOutcome::HostCall(HostRequest::NoTone { pin, .. }) => assert_eq!(pin, 18),
        other => panic!("expected NoTone, got {other:?}"),
    }
    vm.resume_host_call(Value::Null);

    // 3. ultrasonic_cm(23, 24)
    match vm.run_steps(256).unwrap() {
        VmStepOutcome::HostCall(HostRequest::UltrasonicCm {
            trig_pin, echo_pin, ..
        }) => {
            assert_eq!((trig_pin, echo_pin), (23, 24));
        }
        other => panic!("expected UltrasonicCm, got {other:?}"),
    }
    vm.resume_host_call(Value::Int(37));

    // 4. oled_init()
    match vm.run_steps(256).unwrap() {
        VmStepOutcome::HostCall(HostRequest::OledInit { .. }) => {}
        other => panic!("expected OledInit, got {other:?}"),
    }
    vm.resume_host_call(Value::Bool(true));

    // 5. oled_clear()
    match vm.run_steps(256).unwrap() {
        VmStepOutcome::HostCall(HostRequest::OledClear { .. }) => {}
        other => panic!("expected OledClear, got {other:?}"),
    }
    vm.resume_host_call(Value::Null);

    // 6. oled_rect(0, 0, 128, 64, false)
    match vm.run_steps(256).unwrap() {
        VmStepOutcome::HostCall(HostRequest::OledRect {
            x,
            y,
            w,
            h,
            filled,
            ..
        }) => {
            assert_eq!((x, y, w, h, filled), (0, 0, 128, 64, false));
        }
        other => panic!("expected OledRect, got {other:?}"),
    }
    vm.resume_host_call(Value::Null);

    // 7. oled_text(...)
    match vm.run_steps(256).unwrap() {
        VmStepOutcome::HostCall(HostRequest::OledText { x, y, text, .. }) => {
            assert_eq!((x, y), (8, 12));
            assert_eq!(text, "Dist: 37 cm");
        }
        other => panic!("expected OledText, got {other:?}"),
    }
    vm.resume_host_call(Value::Null);

    // 8. oled_line(8, 28, 120, 28)
    match vm.run_steps(256).unwrap() {
        VmStepOutcome::HostCall(HostRequest::OledLine { x1, y1, x2, y2, .. }) => {
            assert_eq!((x1, y1, x2, y2), (8, 28, 120, 28));
        }
        other => panic!("expected OledLine, got {other:?}"),
    }
    vm.resume_host_call(Value::Null);

    // 9. oled_rect(8, 36, 74, 10, true)
    match vm.run_steps(256).unwrap() {
        VmStepOutcome::HostCall(HostRequest::OledRect {
            x,
            y,
            w,
            h,
            filled,
            ..
        }) => {
            assert_eq!((x, y, w, h, filled), (8, 36, 74, 10, true));
        }
        other => panic!("expected filled OledRect, got {other:?}"),
    }
    vm.resume_host_call(Value::Null);

    // 10. oled_show()
    match vm.run_steps(256).unwrap() {
        VmStepOutcome::HostCall(HostRequest::OledShow { .. }) => {}
        other => panic!("expected OledShow, got {other:?}"),
    }
    vm.resume_host_call(Value::Null);

    // 11. file_append("/alarm_log.txt", "Alert 1\n")
    match vm.run_steps(256).unwrap() {
        VmStepOutcome::HostCall(HostRequest::FileWrite {
            path,
            content,
            append,
            ..
        }) => {
            assert_eq!(path, "/alarm_log.txt");
            assert_eq!(content, "Alert 1\n");
            assert!(append);
        }
        other => panic!("expected FileWrite(append=true), got {other:?}"),
    }
    vm.resume_host_call(Value::Bool(true));

    // 12. file_read("/alarm_log.txt")
    match vm.run_steps(256).unwrap() {
        VmStepOutcome::HostCall(HostRequest::FileRead { path, .. }) => {
            assert_eq!(path, "/alarm_log.txt");
        }
        other => panic!("expected FileRead, got {other:?}"),
    }
    vm.resume_host_call(Value::Str(String::from("Alert 1")));

    // 13. Finish & check output
    match vm.run_steps(256).unwrap() {
        VmStepOutcome::Finished(_) => {}
        other => panic!("expected Finished, got {other:?}"),
    }
    assert_eq!(
        vm.take_output().as_deref(),
        Some("ok= true dist= 37 log= Alert 1\n")
    );
}

#[test]
fn projects_7_8_9_examples_execute_cleanly_in_vm() {
    use klastos_klastscript::{HostRequest, KlastScriptVm, Value, VmStepOutcome};

    for (lang, music_f, radar_f, alarm_f) in [
        ("en", "music_box.ks", "ultrasonic_radar.ks", "room_alarm.ks"),
        ("ro", "cutiuta_muzicala.ks", "radar_ultrasonic.ks", "alarma_camera.ks"),
    ] {
        // 1. Project 7: play preset melody once (choice = 0), then exit (choice = 2)
        let music_src = fs::read_to_string(examples_dir(lang).join(music_f)).unwrap();
        let mut vm = KlastScriptVm::new();
        vm.load_source(&music_src, false).expect("compile music_box");
        let mut choice_turn = 0;
        let mut tone_count = 0;
        loop {
            match vm.run_steps(4096).expect("run music_box") {
                VmStepOutcome::Yielded => continue,
                VmStepOutcome::Finished(_) => break,
                VmStepOutcome::HostCall(req) => match req {
                    HostRequest::GpioMode { .. }
                    | HostRequest::SleepMs { .. }
                    | HostRequest::NoTone { .. }
                    | HostRequest::DialogMsg { .. } => vm.resume_host_call(Value::Null),
                    HostRequest::Tone { freq_hz, .. } => {
                        assert!(freq_hz >= 262 && freq_hz <= 392);
                        tone_count += 1;
                        vm.resume_host_call(Value::Null);
                    }
                    HostRequest::DialogChoice { .. } => {
                        let c = if choice_turn == 0 { 0 } else { 2 };
                        choice_turn += 1;
                        vm.resume_host_call(Value::Int(c));
                    }
                    other => panic!("unexpected HostRequest in {music_f}: {other:?}"),
                },
            }
        }
        assert_eq!(tone_count, 15, "{music_f} should play 15 Ode to Joy notes");

        // 2. Project 8: sweep 5 radar angles and render Braille TUI radar screen
        let radar_src = fs::read_to_string(examples_dir(lang).join(radar_f)).unwrap();
        let mut vm = KlastScriptVm::new();
        vm.load_source(&radar_src, false).expect("compile ultrasonic_radar");
        let mock_dists = [42, 35, 24, 15, 31];
        let mut ultra_idx = 0;
        loop {
            match vm.run_steps(4096).expect("run ultrasonic_radar") {
                VmStepOutcome::Yielded => continue,
                VmStepOutcome::Finished(_) => break,
                VmStepOutcome::HostCall(req) => match req {
                    HostRequest::ServoAngle { pin, degrees, .. } => {
                        assert_eq!(pin, 18);
                        assert!(degrees <= 180);
                        vm.resume_host_call(Value::Int(degrees as i64));
                    }
                    HostRequest::SleepMs { .. } | HostRequest::DialogMsg { .. } => {
                        vm.resume_host_call(Value::Null);
                    }
                    HostRequest::UltrasonicCm {
                        trig_pin, echo_pin, ..
                    } => {
                        assert_eq!((trig_pin, echo_pin), (24, 25));
                        let d = mock_dists[ultra_idx];
                        ultra_idx += 1;
                        vm.resume_host_call(Value::Int(d));
                    }
                    other => panic!("unexpected HostRequest in {radar_f}: {other:?}"),
                },
            }
        }
        assert_eq!(ultra_idx, 5);
        let radar_out = vm.take_output().unwrap_or_default();
        assert!(radar_out.contains("15cm") && radar_out.contains("42cm"));

        // 3. Project 9: run simulated intruder drill (choice = 1) and verify /alarm_log.txt appends
        let alarm_src = fs::read_to_string(examples_dir(lang).join(alarm_f)).unwrap();
        let mut vm = KlastScriptVm::new();
        vm.load_source(&alarm_src, false).expect("compile room_alarm");
        let mut log_buf = String::new();
        loop {
            match vm.run_steps(4096).expect("run room_alarm") {
                VmStepOutcome::Yielded => continue,
                VmStepOutcome::Finished(_) => break,
                VmStepOutcome::HostCall(req) => match req {
                    HostRequest::GpioMode { .. }
                    | HostRequest::GpioWrite { .. }
                    | HostRequest::Tone { .. }
                    | HostRequest::NoTone { .. }
                    | HostRequest::SleepMs { .. }
                    | HostRequest::DialogMsg { .. } => vm.resume_host_call(Value::Null),
                    HostRequest::GpioRead { pin, .. } => {
                        assert_eq!(pin, 17);
                        vm.resume_host_call(Value::Int(0));
                    }
                    HostRequest::DialogChoice { .. } => vm.resume_host_call(Value::Int(1)),
                    HostRequest::FileWrite {
                        path,
                        content,
                        append,
                        ..
                    } => {
                        assert_eq!(path, "/alarm_log.txt");
                        assert!(append);
                        log_buf.push_str(&content);
                        vm.resume_host_call(Value::Bool(true));
                    }
                    HostRequest::FileRead { path, .. } => {
                        assert_eq!(path, "/alarm_log.txt");
                        vm.resume_host_call(Value::Str(log_buf.clone()));
                    }
                    other => panic!("unexpected HostRequest in {alarm_f}: {other:?}"),
                },
            }
        }
        assert_eq!(
            log_buf.lines().count(),
            2,
            "{alarm_f} simulated drill should append 2 alarm events"
        );
    }
}

#[test]
fn projects_10_11_examples_execute_cleanly_in_vm() {
    use klastos_klastscript::{HostRequest, KlastScriptVm, Value, VmStepOutcome};

    for (lang, lamp_f, oled_f) in [
        ("en", "smart_lamp.ks", "pocket_oled.ks"),
        ("ro", "lampa_automata.ks", "consola_oled.ks"),
    ] {
        // 1. Project 10 (Mode 0 = Streetlight, Mode 1 = Beam-Break Counter)
        let lamp_src = fs::read_to_string(examples_dir(lang).join(lamp_f)).unwrap();
        for mode_idx in [0i64, 1i64] {
            let mut vm = KlastScriptVm::new();
            vm.load_source(&lamp_src, false).expect("compile smart_lamp");
            let mut read_seq = 0usize;
            let mut led_highs = 0usize;
            let mut dialog_body = String::new();
            loop {
                match vm.run_steps(4096).expect("run smart_lamp") {
                    VmStepOutcome::Yielded => continue,
                    VmStepOutcome::Finished(_) => break,
                    VmStepOutcome::HostCall(req) => match req {
                        HostRequest::GpioMode { .. } | HostRequest::SleepMs { .. } => {
                            vm.resume_host_call(Value::Null);
                        }
                        HostRequest::GpioWrite { pin, high, .. } => {
                            assert_eq!(pin, 17);
                            if high {
                                led_highs += 1;
                            }
                            vm.resume_host_call(Value::Null);
                        }
                        HostRequest::GpioRead { pin, .. } => {
                            assert_eq!(pin, 22);
                            // Simulate 3 multi-sample beam breaks: samples 4..=6, 15..=16, 30
                            let blocked = matches!(read_seq, 4..=6 | 15..=16 | 30);
                            read_seq += 1;
                            vm.resume_host_call(Value::Int(if blocked { 1 } else { 0 }));
                        }
                        HostRequest::DialogChoice { .. } => {
                            vm.resume_host_call(Value::Int(mode_idx));
                        }
                        HostRequest::DialogMsg { message, .. } => {
                            dialog_body = message;
                            vm.resume_host_call(Value::Null);
                        }
                        other => panic!("unexpected HostRequest in {lamp_f}: {other:?}"),
                    },
                }
            }
            if mode_idx == 1 {
                assert_eq!(
                    led_highs, 3,
                    "{lamp_f} rising-edge counter should flash LED once for each of 3 objects"
                );
                assert!(dialog_body.ends_with('3'), "expected count 3 in {dialog_body:?}");
            } else {
                assert!(led_highs >= 5, "{lamp_f} streetlight should turn ON during dark scans");
            }
        }

        // 2. Project 11: Standalone Pocket OLED Console + GPIO 23 page-switch button
        let oled_src = fs::read_to_string(examples_dir(lang).join(oled_f)).unwrap();
        let mut vm = KlastScriptVm::new();
        vm.load_source(&oled_src, false).expect("compile pocket_oled");
        let mut btn_reads = 0usize;
        let mut oled_shows = 0usize;
        let mut saw_page_2 = false;
        loop {
            match vm.run_steps(4096).expect("run pocket_oled") {
                VmStepOutcome::Yielded => continue,
                VmStepOutcome::Finished(_) => break,
                VmStepOutcome::HostCall(req) => match req {
                    HostRequest::GpioMode { pin, .. } => {
                        assert_eq!(pin, 23);
                        vm.resume_host_call(Value::Null);
                    }
                    HostRequest::OledInit { .. } => vm.resume_host_call(Value::Bool(true)),
                    HostRequest::OledClear { .. }
                    | HostRequest::OledRect { .. }
                    | HostRequest::SleepMs { .. } => vm.resume_host_call(Value::Null),
                    HostRequest::OledText { text, .. } => {
                        if text.contains("2/2") {
                            saw_page_2 = true;
                        }
                        vm.resume_host_call(Value::Null);
                    }
                    HostRequest::OledShow { .. } => {
                        oled_shows += 1;
                        vm.resume_host_call(Value::Null);
                    }
                    HostRequest::DhtRead { pin, .. } => {
                        assert_eq!(pin, 4);
                        vm.resume_host_call(Value::List(vec![Value::Int(23), Value::Int(48)]));
                    }
                    HostRequest::UltrasonicCm {
                        trig_pin, echo_pin, ..
                    } => {
                        assert_eq!((trig_pin, echo_pin), (24, 25));
                        vm.resume_host_call(Value::Int(34));
                    }
                    HostRequest::GpioRead { pin, .. } => {
                        assert_eq!(pin, 23);
                        let pressed = btn_reads == 3;
                        btn_reads += 1;
                        vm.resume_host_call(Value::Int(if pressed { 1 } else { 0 }));
                    }
                    other => panic!("unexpected HostRequest in {oled_f}: {other:?}"),
                },
            }
        }
        assert!(oled_shows >= 9, "{oled_f} should flush at least 9 OLED frames");
        assert!(saw_page_2, "{oled_f} should switch to page 2/2 on GPIO 23 press");
    }
}

#[test]
fn electronics_manual_listings_match_examples_line_for_line() {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");

    for lang in ["en", "ro"] {
        let md_path = repo_root
            .join("docs")
            .join("manual")
            .join(lang)
            .join("04_electronics_and_gpio.md");
        let md = fs::read_to_string(&md_path).expect("read electronics manual chapter");
        let needle_prefix = format!("(`/examples/{lang}/");

        let mut extracted: Vec<(String, String)> = Vec::new();
        let mut search_from = 0usize;
        while let Some(rel_idx) = md[search_from..].find(&needle_prefix) {
            let start_name = search_from + rel_idx + needle_prefix.len();
            let end_name = start_name
                + md[start_name..]
                    .find("`)")
                    .expect("closing `) on code heading");
            let fname = md[start_name..end_name].to_string();

            let fence_open = end_name
                + md[end_name..]
                    .find("```lua\n")
                    .expect("opening ```lua fence after heading")
                + "```lua\n".len();
            let fence_close = fence_open
                + md[fence_open..]
                    .find("\n```")
                    .expect("closing ``` fence");
            let book_listing = md[fence_open..fence_close].to_string();
            extracted.push((fname, book_listing));
            search_from = fence_close + 4;
        }

        assert_eq!(
            extracted.len(),
            11,
            "expected all 11 electronics projects in {}",
            md_path.display()
        );

        for (fname, book_listing) in extracted {
            let disk_path = examples_dir(lang).join(&fname);
            let disk_src = fs::read_to_string(&disk_path)
                .unwrap_or_else(|e| panic!("missing {}: {e}", disk_path.display()));
            assert_eq!(
                book_listing.trim_end(),
                disk_src.trim_end(),
                "manual code listing for /examples/{lang}/{fname} drifted from {}",
                disk_path.display()
            );
        }
    }
}
