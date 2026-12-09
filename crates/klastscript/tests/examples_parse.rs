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
