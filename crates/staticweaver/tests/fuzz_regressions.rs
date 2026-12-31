// Copyright © 2024-2026 StaticWeaver. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Replays every input that once crashed a fuzz target.
//!
//! The nightly Fuzz workflow finds these inputs; this test keeps the
//! fixed ones fixed on every `cargo test`, without cargo-fuzz or a
//! nightly toolchain. It mirrors what each target in
//! `fuzz/fuzz_targets/` does with its input.

use staticweaver::{Context, Engine};
use std::fs;
use std::path::Path;
use std::time::Duration;

/// Runs `replay` over every committed input of `target`.
fn replay_all(target: &str, replay: impl Fn(&str, &[u8])) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fuzz/regressions")
        .join(target);
    let mut replayed = 0;
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.display().to_string();
        replay(&name, &fs::read(&path).unwrap());
        replayed += 1;
    }
    assert!(replayed > 0, "no inputs in {}", dir.display());
}

/// Every committed input has a mismatched block closer, so each must
/// come back as an error rather than a panic.
fn assert_rejected(name: &str, template: &str) {
    let engine = Engine::new("", Duration::from_secs(60));
    let result = engine.render_template(template, &Context::new());
    assert!(result.is_err(), "{name}: rendered {result:?}");
}

#[test]
fn parse_inputs_are_rejected_without_panicking() {
    replay_all("parse", |name, data| {
        assert_rejected(name, std::str::from_utf8(data).unwrap());
    });
}

#[test]
fn dot_path_inputs_are_rejected_without_panicking() {
    replay_all("dot_path", |name, data| {
        // Same split as fuzz/fuzz_targets/dot_path.rs.
        let split = usize::from(data[0]) % data.len();
        let path = &data[1..][..split.min(data.len() - 1)];
        let path = std::str::from_utf8(path).unwrap();
        assert_rejected(name, &format!("{{{{{path}}}}}"));
    });
}
