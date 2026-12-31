#!/usr/bin/env bash
# A new project that uses the library must build on the promised Rust.
#
# The workspace has a lockfile and Cargo's resolver 3. A project on edition
# 2021 has neither: Cargo gives it the newest version of every dependency,
# also one that needs a newer Rust. So this builds such a project, with every
# feature, on the toolchain in use.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
project="$(mktemp -d)"
trap 'rm -rf "$project"' EXIT

mkdir "$project/src"
echo 'fn main() {}' > "$project/src/main.rs"
cat > "$project/Cargo.toml" <<EOF
[package]
name = "fresh-project"
version = "0.0.1"
edition = "2021"

[dependencies.staticweaver]
path = "$root/crates/staticweaver"
features = ["async-tokio", "json", "remote-templates", "tracing", "watch"]

[workspace]
EOF

cd "$project"
CARGO_TARGET_DIR="$project/target" cargo check
