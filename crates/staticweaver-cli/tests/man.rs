// Copyright © 2024-2026 StaticWeaver. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The manual page `man/staticweaver.1` says what the program does.
//!
//! `staticweaver` reads its own arguments, so nothing can generate the page. These
//! tests compare it with `staticweaver --help`, both ways.

use std::collections::BTreeSet;
use std::process::Command;

const PAGE: &str = include_str!("../man/staticweaver.1");

/// Runs `staticweaver` and returns what it prints; it must end with 0 and be
/// silent on the standard error.
fn stdout_of(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_staticweaver"))
        .args(args)
        .output()
        .expect("staticweaver should run");
    assert!(out.status.success(), "staticweaver {args:?}: {out:?}");
    assert!(out.stderr.is_empty(), "staticweaver {args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// The arguments and options that a help text lists, each as it is written
/// there, such as `--help, -h`: the start of each line of the sections ARGS
/// and OPTIONS that is not the rest of a description.
fn listed_in_help(help: &str) -> BTreeSet<String> {
    help.lines()
        .skip_while(|line| *line != "ARGS")
        .take_while(|line| *line != "EXAMPLES")
        .filter_map(|line| line.strip_prefix("  "))
        .filter(|line| !line.starts_with(' '))
        .filter_map(|line| line.split("  ").next())
        .map(str::to_string)
        .collect()
}

/// The lines of one section of the page.
fn section(name: &str) -> Vec<&'static str> {
    PAGE.lines()
        .skip_while(|line| *line != format!(".SH {name}"))
        .skip(1)
        .take_while(|line| !line.starts_with(".SH "))
        .collect()
}

/// The arguments and options that the page lists: the line after each
/// `.TP`, without its fonts.
fn listed_in_page() -> BTreeSet<String> {
    ["ARGUMENTS", "OPTIONS"]
        .into_iter()
        .flat_map(|name| {
            let lines = section(name);
            lines
                .windows(2)
                .filter(|pair| pair[0] == ".TP")
                .map(|pair| plain(pair[1]))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// A line of the page without its fonts and escapes.
fn plain(line: &str) -> String {
    line.replace("\\fB", "")
        .replace("\\fI", "")
        .replace("\\fR", "")
        .replace("\\-", "-")
        .replace("\\(ga", "`")
}

#[test]
fn page_and_help_list_the_same() {
    let help = listed_in_help(&stdout_of(&["--help"]));
    assert!(help.contains("--help, -h"), "help was: {help:?}");
    assert_eq!(listed_in_page(), help);
}

#[test]
fn page_names_the_version_of_the_program() {
    let version = stdout_of(&["--version"]);
    assert_eq!(
        version,
        format!("staticweaver {}\n", env!("CARGO_PKG_VERSION"))
    );
    let title = PAGE.lines().find(|l| l.starts_with(".TH ")).unwrap();
    assert!(
        title.contains(&format!("\"{}\"", version.trim_end())),
        "title was: {title}"
    );
}

#[test]
fn page_and_help_name_the_same_commands() {
    let usage = stdout_of(&["--help"]);
    let in_help: BTreeSet<_> = usage
        .lines()
        .skip_while(|line| *line != "USAGE")
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.strip_prefix("  staticweaver "))
        .filter_map(|line| line.split(' ').next())
        .map(str::to_string)
        .collect();
    let in_page: BTreeSet<_> = section("SYNOPSIS")
        .into_iter()
        .filter_map(|line| line.strip_prefix(".B staticweaver "))
        .map(plain)
        .collect();
    assert!(in_help.contains("render"), "usage was: {in_help:?}");
    assert_eq!(in_page, in_help);
}
