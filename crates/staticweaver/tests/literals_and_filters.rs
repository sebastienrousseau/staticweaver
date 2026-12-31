// Copyright © 2024-2026 StaticWeaver. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The words `true`, `false` and `null` in a template are values, not
//! texts, and a filter without its argument has a defined result.

use staticweaver::engine::MemoryLoader;
use staticweaver::{Context, Engine};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

/// Renders `template`; `{{> show ...}}` tells whether `v` is true.
fn render(template: &str) -> String {
    let mut files = HashMap::new();
    let _ = files.insert(
        "show".to_string(),
        "{{#if v}}yes{{else}}no{{/if}}".to_string(),
    );
    let engine = Engine::with_loader(
        Arc::new(MemoryLoader::new(files)),
        Duration::from_secs(60),
    );
    let mut context = Context::new();
    context.set("name".to_string(), "Ada LOVELACE".to_string());
    engine.render_template(template, &context).unwrap()
}

#[test]
fn set_reads_false_and_null_as_values() {
    // As texts they would not be empty, so `#if` would take them as true.
    for (literal, expected) in
        [("true", "yes"), ("false", "no"), ("null", "no")]
    {
        let template = format!(
            "{{{{#set v = {literal}}}}}{{{{#if v}}}}yes{{{{else}}}}no{{{{/if}}}}"
        );
        assert_eq!(render(&template), expected, "{literal}");
    }
}

#[test]
fn a_partial_reads_false_and_null_as_values() {
    for (literal, expected) in
        [("true", "yes"), ("false", "no"), ("null", "no")]
    {
        let template = format!("{{{{> show v={literal}}}}}");
        assert_eq!(render(&template), expected, "{literal}");
    }
    assert_eq!(render("{{> show v=\"false\"}}"), "yes");
}

#[test]
fn lowercase_changes_every_letter() {
    assert_eq!(render("{{name | lowercase}}"), "ada lovelace");
}

#[test]
fn a_search_filter_without_an_argument_finds_nothing() {
    for filter in ["contains", "starts_with", "ends_with"] {
        assert_eq!(
            render(&format!("{{{{name | {filter}}}}}")),
            "false",
            "{filter}"
        );
    }
}
