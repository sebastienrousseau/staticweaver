# Changelog

All notable changes to `staticweaver` are documented in this file. See
[README.md](README.md) for an overview of the engine's capabilities, the
[Templating Language](README.md#templating-language) reference, and the
public API.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
(pre-`1.0.0`, breaking changes may occur in minor/patch releases and are
called out explicitly below).

## [0.0.12] - Unreleased

### Fixed

- **`staticweaver-cli` and the `watch` feature build with Rust 1.89
  again**, the version this project promises. `notify` 9 needs 1.91, so
  `cargo install staticweaver-cli` stopped with an error on 1.89 and
  1.90. `notify` goes back to 8.2.2, and a new CI job builds and tests
  every crate, with all features, on the version that `rust-version`
  names.
- **A project that turns on `watch` builds with Rust 1.89 without a
  lockfile, too.** `notify` 8 accepts `notify-types` 2.3, which needs
  1.91, so the feature limits `notify-types` to versions below 2.3. The
  new CI job also builds such a project. The limit has a price: a
  project that uses `notify` 9 itself cannot turn on `watch`.
- **`make deny` passes again.** `notify` 9 also brought in
  `xxhash-rust`, whose licence, BSL-1.0, `deny.toml` does not allow. It
  is no longer a dependency. CI now runs `make deny`.
- **`cargo vet check` passes again.** The exemptions are regenerated for
  the versions in `Cargo.lock`, and the CI job fails when one is
  missing. It used to print a warning and pass.

### Changed

- `thiserror` 2.0.27 (from Dependabot #114). The `notify` 9.0.1 and
  `tokio` 1.55.1 of the same pull request stay out: they need Rust 1.91
  and 1.95. The workspace uses Cargo's resolver 3, so `cargo update`
  picks versions that the promised Rust can build.

- **The shared `rust-ci.yml` and `docs.yml` are pinned to pipelines
  v0.0.8** (`bc5f32f`) by full commit SHA with its version comment.
  `rust-ci.yml` moves from `b73a5af` (v0.0.6), whose callers' inputs
  are unchanged, and `docs.yml` from `@main`, so a change to the
  pipelines default branch no longer reaches this repository's builds
  unreviewed.

- **The API docs move to docs.staticweaver.com**, on Cloudflare Workers
  instead of GitHub Pages, through the shared `docs.yml` with `host:
  cloudflare`. `/` and `/staticweaver` answer with a 301 to
  `/staticweaver/index.html`, every page gets security headers, a
  missing page gets a 404 status, and doc.staticweaver.com answers with
  a 301 to the same path on docs.staticweaver.com.

- **Codecov gets its lines from the engine that `.tarpaulin.toml`
  names.** The shared `rust-ci.yml` passes `--engine ptrace` unless told
  otherwise, which wins over that file and reports lines of calls that
  ran as missed. `ci.yml` now passes `coverage-engine: llvm`. The
  target stays at 97 percent.

## [0.0.11] - 2026-11-22

### Added

- **The command-line tool has a manual page, `man staticweaver`.** It is
  written by hand in `crates/staticweaver-cli/man/`, because the tool
  reads its own arguments, and a test compares it with
  `staticweaver --help` both ways. `make install` and `make uninstall`
  are new and take `PREFIX` and `DESTDIR`; `make man-check`, which CI
  runs, installs into an empty folder and fails when the page is missing
  or `man` warns.

### Fixed

- A closing tag that names a block which is not open (`{{#if a}}...
  {{/each}}`) is now an `InvalidTemplate` error that names the tag
  found and the one expected. The block scanner counted it, so the
  next closing tag underflowed the nesting depth, which panics
  ("attempt to subtract with overflow") where overflow checks are on.
  A stray closer could also swallow the next opener, so that
  `{{#if a}}x{{/each}}{{#if b}}y{{/if}}` matched as one block. Every
  release since 0.0.2 is affected. Correctly nested templates render
  as before.
- CI: a crash found by the nightly Fuzz workflow now fails it.
  `continue-on-error` had reported these crashes as a green run since
  the workflow was added. The inputs that crashed `parse` and
  `dot_path` are committed under `fuzz/regressions/` and replayed by
  `cargo test` and by each nightly run.

### Security

- `url` 2.5.9 (RUSTSEC-2026-0592, stack overflow in `Url::origin()`
  on nested `blob:` URLs), `quinn-udp` 0.5.16 (RUSTSEC-2026-0538,
  receive loop can spin after a truncated datagram) and `rustix`
  1.1.6 (RUSTSEC-2026-0486, xattr functions on a zero-length buffer).
  All three are transitive; only `Cargo.lock` changes.
- `serde`, `serde_core` and `serde_derive` 1.0.230: 1.0.229 was yanked
  from crates.io. Only `Cargo.lock` changes.

### Changed

- `minijinja` 3.1.0 and `notify` 8.2.2 (Dependabot #100); the shared
  `rust-ci.yml` pipeline and `osv-scanner-action` 2.7.1 (Dependabot
  #99).
- `ctrlc` 3.5.3 (Dependabot #102).
- CI: the doc-example coverage gate passes `--coverage` to nightly
  rustdoc, which renamed `--show-coverage` and now rejects the old
  name, failing the Docs job on every pull request.

- Release signing: each `.crate` is now signed into one Sigstore
  bundle, `<crate>-<version>.crate.sigstore.json`, in place of the
  separate `.crate.sig` and `.crate.cert` files. cosign 3 (installed
  by `sigstore/cosign-installer` v4.1.3, from Dependabot #97)
  deprecates the separate files. Verify with `cosign verify-blob
  --bundle`.
- CI: every `dtolnay/rust-toolchain` use pins the action's `master`
  branch and names its channel in `toolchain:`. Dependabot #97 had
  moved the `# stable` pins to the `nightly` branch SHA, which
  installed nightly in the stable jobs and broke the wasm32-wasip2
  build.

### Documentation

- ADRs: items marked "maintainer to confirm" are resolved where the
  repository holds the evidence. ADR-006 now cites issue #33's
  measurement of the 3.4× `escape_heavy` regression and a re-run of
  `cargo bench --bench comparative` at v0.0.2, `4f7469d`, `19f6be9`,
  v0.0.3 and v0.0.10, and records that the AVX2/NEON escape was
  never attempted. ADR-004 cites #48 for not keeping one crate.
  The rest are answered by the maintainer: ADR-001 records why
  `forbid` (no inner `#[allow]` can opt out) and that `unsafe`, a
  SIMD escape included, may only live in a separate audited crate
  behind a feature flag, never in `staticweaver-core`; ADR-002 keeps
  the measured 2.5–3.8× gap, marks the 15–30% and ~1500 LoC figures
  as unmeasured estimates (the 15–30% claim leaves `PERFORMANCE.md`)
  and measures the "small" pillar on the core crate (~4.9k lines);
  ADR-005 names both threats SHA pinning stops. No item is left open.
- README "Project metrics": the source size is now measured on the
  four-crate workspace (~13.7k lines, `staticweaver-core` ~4.9k
  without unit tests); the old figure named modules that no longer
  exist.
- `PERFORMANCE.md`: notes that the SIMD escape "scoped for v0.0.4"
  has not been attempted.

## [0.0.10] - 2026-11-07

0.0.9 was tagged but never published: its release run was cancelled
before the crates.io step, so there is no 0.0.9 on crates.io and no
0.0.9 GitHub release. 0.0.10 is the next published version after
0.0.8 and includes every change listed under 0.0.9 below.

### Changed

- **The repository is a Cargo workspace of four crates** (#48):
  `staticweaver-core` (parser, expression evaluator, renderer, HTML
  escape, `Value`, `Context`, errors), `staticweaver` (the std facade:
  `Engine`, `FsLoader`, `MemoryLoader`, the render cache, remote
  templates), `staticweaver-async` (`AsyncTemplateLoader`,
  `MemoryAsyncLoader`, `TokioFsLoader`) and `staticweaver-cli` (the
  `staticweaver` binary). `staticweaver` re-exports the core and async
  types at their old paths (`staticweaver::context`,
  `staticweaver::error`, `staticweaver::engine::{TemplateLoader,
  FilterFn, TestFn}`, `staticweaver::loader_async`), so code written
  against 0.0.9 compiles unchanged. Internal dependencies are pinned
  to `=0.0.10`; the four crates release in lockstep.
- **Release and CI follow the workspace.** The release workflow
  publishes the four crates in dependency order (core, async,
  staticweaver, cli), skipping any already on crates.io at the
  version, and attaches a CycloneDX SBOM and a Sigstore-signed
  `.crate` for each. CI adds a `no_std` cross-compile matrix
  (`thumbv7em-none-eabihf`, `wasm32-wasip2`) and a WASI example
  build, and checks doc-example coverage per library crate; the Kani
  job targets `staticweaver-core`, where the proofs now live.
  Dependabot drops its stale `askama_escape` ignore rule.
- **The CLI moved to its own crate.** `cargo install staticweaver` no
  longer installs a binary; use `cargo install staticweaver-cli`. The
  binary is still called `staticweaver` and takes the same arguments.
- The render loop was split into one function per tag kind (`#if`,
  `#each`, `#block`, partials, substitution, ...) as it moved into
  `staticweaver-core`. Output and error messages are unchanged: the
  integration, snapshot, differential and property tests moved with
  their crate and pass unmodified, and the unit tests that called the
  private `validate_path` helper now call its public successor
  `validate_name`.

### Documentation

- **Architecture Decision Records** (#54) under `adr/`, in MADR
  format, indexed in `adr/README.md`: ADR-001 forbid `unsafe`,
  ADR-002 reject a bytecode VM, ADR-003 sync by default with async
  opt-in, ADR-004 the workspace split, ADR-005 SHA-pinned GitHub
  Actions, ADR-006 drop `askama_escape`. Each cites the file, section
  or commit its claims come from; reasons and measurements the
  repository does not record are marked "maintainer to confirm".
- The README no longer claims a SIMD HTML escape: the SIMD path left
  with `askama_escape` in v0.0.3 (see `PERFORMANCE.md`); the escape
  is an idempotent byte scan.

### Added

- `staticweaver_core::Renderer`, the borrowed-configuration renderer
  `Engine` now delegates to, and `staticweaver_core::Registry`, the
  name lookup for custom filters and tests.
- `staticweaver_core::path::{validate_name, resolve_template_path}`:
  the template-name containment rule, now public so the facade and
  the async crate share one implementation.
- `staticweaver::context::Map`: names the map type behind
  `Value::Map` (`fnv::FnvHashMap<String, Value>`, as before).
- **`staticweaver-core` builds for `no_std + alloc`** (#49). With
  `default-features = false` the crate is `#![no_std]`:
  `context::Map` (and so `Value::Map` and `Context`) is a `BTreeMap`,
  `EngineError::Io` / `TemplateError::Io` are absent, template names
  are checked with a lexical rule over `/` and `\` that agrees with the
  std rule on Unix-style names (tested), `Context::hash` uses FNV-1a,
  and the `round` / `ceil` / `floor` filters use an exact
  integer-truncation fallback (tested against `std`). Nothing in core
  uses `std::time`; the TTL cache stays in the facade. Rendering into
  a `core::fmt::Write` sink is `Renderer::render_to`; the facade's
  `Engine::render_to` remains the `std::io::Write` shim. `make nostd`
  and a CI job build it for `thumbv7em-none-eabihf` and
  `wasm32-wasip2`, with and without the `json` feature.
- **WASI Preview 2 example** (#50):
  `crates/staticweaver-core/examples/wasi.rs` renders an inheritance
  chain with filters and `#each` from an in-memory loader inside a
  `wasm32-wasip2` component. `make wasi` and a CI job build it; the
  header documents running it with Wasmtime 48.0.2, the version it
  was run with. The README carries a WASI Preview 2 badge backed by
  that CI job.
- **`WatchLoader`** (#52, feature `watch`, pulls `notify` 8):
  `staticweaver::watch::WatchLoader` wraps any `TemplateLoader`,
  caches what it loads, and drops the cache when files under a
  watched directory change. Events are debounced (`DEFAULT_DEBOUNCE`,
  200 ms; `WatchLoader::with_debounce` sets another window); access
  events are ignored so reading a template does not trigger a reload.
  `subscribe()` delivers each batch of changed paths, so a host can
  call `Engine::clear_cache()` and re-render; `invalidate()` and
  `generation()` cover manual use. Example: `examples/watch.rs`. The
  debounce logic is tested with synthetic events; two tests marked
  OS-dependent exercise the real platform watcher with 20 s timeouts.
- **`staticweaver render <file> --watch`** (#53): renders once, then
  re-renders to stdout whenever the template or anything under its
  directory changes, with a `WatchLoader` as the engine's loader so
  partials are cached until they change. Render errors are reported
  and watching continues; Ctrl-C (SIGINT) stops it with exit 0.
  `--watch` with stdin (`-`) is refused. The arg parser stays
  hand-rolled (no clap); the CLI gains the `ctrlc` dependency for
  the signal handler. Smoke tests (Unix) cover startup, a re-render
  after an edit (OS-dependent), and clean shutdown on SIGINT.

## [0.0.9] - 2026-11-07

### Security

- **Remote templates are fetched over HTTPS only.** With the
  `remote-templates` feature, `create_template_folder` now rejects an
  `http://` URL unless its host is loopback (`localhost`, `127.0.0.0/8`,
  `::1`), and refuses any redirect hop that would fall back to
  cleartext HTTP on another host. Templates are rendered into the site,
  so a cleartext fetch let anyone on the network path rewrite them.
  Callers that passed a plain `http://` URL to a remote host get
  `EngineError::InvalidTemplate` and must switch to `https://`.
- **Template names cannot leave the template root through any loader.**
  `FsLoader::load` and `TokioFsLoader::load` joined the name onto their
  root unchecked, so a direct call such as `loader.load("../secret")`
  read a file outside it, and `Engine::render_template_async` passed
  its name to the loader without the check `render_page` applies. Both
  loaders and `render_template_async` now refuse such names with
  `EngineError::InvalidTemplate("invalid template or partial name:
  ...")`, the error the engine already returned. On Windows a name with
  a drive or share prefix (`C:\x`, `C:x`, `\\server\share`) is now
  refused too; it used to replace the root.

### Changed

- **One containment rule for template names**, from the `path` module
  of `euxis-commons` 0.0.9 (new dependency, no transitive
  dependencies). It is lexical: `.` is dropped and `..` removes the
  previous component, so a name is refused only if it is absolute,
  prefixed, contains a null byte, resolves to the root itself, or
  climbs above the root. Differences from the old check: a `..` that
  stays inside the root (`blog/../post`) is now accepted and resolves
  to `post`; on Unix a backslash is an ordinary filename character, so
  `\x` and `a\..\b` are accepted as literal file names instead of
  refused. Symlinks inside the template root are still followed.

### CI

- **Least-privilege workflow token**: `ci.yml` now grants
  `contents: read` at the top level; only `osv-scanner` widens it
  (`security-events: write`). Clears seven CodeQL
  `actions/missing-workflow-permissions` alerts.
- **Every third-party action is pinned by commit SHA**, with the tag
  or branch kept as a comment for Dependabot (the remaining item of
  #51).
- **Release page title**: when the release workflow has to create the
  GitHub Release itself, it titles it `staticweaver <version>` instead
  of the bare tag.
- Test fixtures that only need a failing request now use `https://`
  URLs, clearing five CodeQL `rust/non-https-url` alerts raised on test
  code; the fetcher's own HTTPS rule is unchanged.

## [0.0.8] - 2026-11-01

### Security

- **quinn-proto 0.11.18** for RUSTSEC-2026-0338, -0340 and -0343
  (remote-triggerable panics). The crate sits in `Cargo.lock` as part of
  reqwest's optional HTTP/3 stack and no staticweaver feature builds it,
  but `cargo audit` failed on the lockfile.

### Dependencies

- minijinja 3.0.0 (benchmark comparison), the minor-and-patch group and
  two GitHub Actions updates, from Dependabot.

### Changed

- **Breaking: the MSRV is now Rust 1.89** (was 1.75), one floor shared
  with the maintainer's other Rust crates. The README had also said 1.68
  in two places; every statement now says 1.89, and the comparison table
  lists each engine's declared `rust-version` instead of "newer".
- **`scripts/check-version-consistency.sh` checks the MSRV.** The five
  README statements of the floor must match `rust-version`.
- Padding uses `iter::repeat_n` (1.82), as clippy asks once the floor
  allows it.

## [0.0.6] - 2026-08-10

### Changed

- Bumped `minijinja` 2.21.0 -> 2.23.0 (lockfile only; the manifest
  declares `minijinja = "2"`).
- Bumped `google/osv-scanner-action` v2.3.8 -> v2.5.0 and the shared
  `pipelines` `rust-ci.yml` reference to `d3d0824`.

## [0.0.5] - 2026-07-24

## [0.0.4] - 2026-06-28

### Breaking
- `Engine::render_page`, `render_page_to`, `set_max_cache_size`,
  `clear_cache` now take `&self` (was `&mut self`). Issue #36. Enables
  sharing one `Arc<Engine>` across threads / async tasks without the
  `Arc<Mutex<Engine>>` envelope. Direct callers of `engine.render_cache`
  must now go through `engine.render_cache.lock().unwrap()` because the
  field is wrapped in `std::sync::Mutex` to provide the interior
  mutability the cache needs.
- **MSRV** raised 1.68 → 1.75 to enable async fn in traits (AFIT) used
  by the optional `async` feature. The sync surface would still build on
  1.68, but the documented floor is 1.75 to keep the contract honest.

### Added
- **Concurrency**: `Engine: Send + Sync + Clone`. New `tests/concurrent_render.rs`
  with 6 compile-time + runtime soak tests proving 8 threads × 10 000
  renders share one `Arc<Engine>` without data races (#36).
- **Async**: new `async` and `async-tokio` features. `AsyncTemplateLoader`
  trait, `TokioFsLoader` + `MemoryAsyncLoader` impls, `Engine::render_template_async`
  / `render_page_async` / `render_to_async` / `render_page_to_async`
  methods. Reuses the same `Mutex<Cache<…>>` as the sync path (#37, #38).
- **Observability**: new optional `tracing` feature. `Engine::render_template`
  and `render_page` emit `tracing::instrument` spans
  (`staticweaver.render_template`, `staticweaver.render_page`) with
  template-length / layout / context.len fields (#39).
- **Cache metrics**: new `CacheStats` struct (Copy + Default + Eq) +
  `Cache::stats()` method exposing `inserts`, `hits`, `misses`,
  `evictions`, `ttl_expired` counters. Designed for cheap export to
  prometheus/metrics/opentelemetry. 7 new unit tests (#40).
- **Fuzzing**: new standalone `fuzz/` crate with three libfuzzer
  targets (`parse`, `escape`, `dot_path`) + `.github/workflows/fuzz.yml`
  nightly job (#41).
- **Miri CI job**: nightly `cargo miri test --lib` (`continue-on-error`
  for v0.0.4, hard gate planned for v0.0.5) (#42).
- **Kani formal verification**: `#[cfg(kani)]` module in `src/engine.rs`
  with two proofs against `escape_html_into` (idempotency + no bare
  metachars). Weekly `.github/workflows/kani.yml` (#43).
- **Supply chain**:
  - SBOM + Sigstore on release — `release.yml` now generates CycloneDX
    + SPDX JSON, signs the `.crate` artifact via cosign keyless OIDC,
    attaches everything to the GitHub Release (#44).
  - `cargo-vet init`: `supply-chain/config.toml` with imports for
    Mozilla, Google, bytecode-alliance, Embark. CI gate (#45).
  - OSV-Scanner CI job (GHSA + RUSTSEC + crates.io coverage) (#46).
- **Version-drift CI gate**: `scripts/check-version-consistency.sh`
  enforces that every `staticweaver = "x.y.z"` snippet in `README.md`
  matches `Cargo.toml`. Added after the v0.0.3 release shipped with
  README install snippets stuck at `0.0.2`.

### Changed
- `[lints.rust] missing_docs = "deny"` (was `warn`) — 100% rustdoc
  coverage is now a `cargo build` failure, not just a CI check.

## [0.0.3] - 2026-06-27

### Fixed
- HTML-entity escape is now idempotent — `escape(escape(x)) == escape(x)`.
  Closes sebastienrousseau/static-site-generator#589. Defended by three
  new property tests (#31): idempotency, no bare angle brackets in output,
  every `&` begins a valid entity reference.
- `Context::hash()` is no longer collision-prone (#30). Keys are sorted
  before being fed to the hasher; the previous XOR aggregation could
  produce identical digests for distinct `(key, value)` sets, returning
  a stale render from the `render_page` cache. The same fix is applied
  inside `hash_value` for nested `Value::Map` entries.

### Added
- Opt-in lax mode for unresolved template tags (#28). Strict mode remains
  the default; lax mode emits `""` for any unresolved `{{key}}` and skips
  the attached filter chain. New `tests/lax_mode.rs` matrix locks the
  wire format with 10 strict/lax/differential cases (#32).

### Changed
- HTML escape path rewritten as an inline byte-indexed scan with
  `matches!` over the OWASP 5-char set and bulk-flush via `push_str`
  (#33). Recovers from the 3.4× regression introduced by the
  `askama_escape` removal: `escape_heavy` 78.3 µs → **26.2 µs**
  (−66.6 %), within ~12.5 % of the pre-ssg#589 SIMD baseline (23.3 µs)
  while preserving the idempotency invariant.
- `PERFORMANCE.md` re-stamped (#34) with date / toolchain / CPU on every
  measurement; new Phase-#33 row added to the progression table; the
  `escape_heavy` claim re-labelled to reflect the scalar entity-aware
  path.

### Removed
- Direct dependency on `askama_escape`. The new inline escape path is
  hand-rolled — no new runtime dependency added. See PERFORMANCE.md
  for measured impact.

## [0.0.2] - 2026-04-26

The `v0.0.2` cycle moved staticweaver from a Mustache-tier substituter
into a Tera-tier templating engine: control flow, a small expression
language, partials, template inheritance, and a built-in filter
pipeline — while keeping the project small, safe, and dependency-light.
**220 lib tests** (was 12), **97% line coverage** enforced in CI,
cross-platform matrix on Linux + macOS + Windows.

### Added — engine features

- **Polymorphic `Value` enum** — `Context` now stores
  `FnvHashMap<String, Value>` with `Null`, `Bool`, `Number(i64)`,
  `String`, `List`, and `Map` variants. Adds `set_value`, `get_value`,
  `get_path` for typed and dot-notation access. `Value` implements
  `Display`, `From<String/&str/bool/i32/i64/Vec<V>>`. Backwards-
  compatible `set(String, String)` still wraps as `Value::String`.
- **Dot-notation lookup** — `{{user.name}}` walks `Value::Map`;
  `{{items.0}}` indexes `Value::List` by position.
- **Control-flow blocks** — `{{#if EXPR}}…{{else}}…{{/if}}` and
  `{{#each list}}…{{/each}}`. `#each` exposes `@index`, `@first`,
  `@last`, and `@key` (for `Map` iteration), binding each element to
  `this`. Block bodies render through the same parser, so escaping,
  dot-notation, filters, and nested blocks compose naturally.
- **Expression language** inside `#if`:
  - Comparisons: `==`, `!=`, `<`, `<=`, `>`, `>=`. Equality works
    across types via structural equality; ordered comparisons require
    Number-Number or String-String.
  - Boolean operators: `and`, `or`, `not` with conventional precedence
    (NOT > AND > OR) and short-circuit evaluation.
  - Integer math: `+`, `-`, `*`, `/` with checked arithmetic;
    overflow and division-by-zero return `InvalidTemplate` rather than
    panicking. Multiplicative operators bind tighter than additive.
  - Postfix tests: `is defined`, `is empty`, `is none`, with
    `is not` for negation. `defined` checks key presence on bare-path
    operands; `empty` reports true for empty `String`/`List`/`Map` and
    `Null`; `none` is strictly `Value::Null`.
  - Bare paths like `{{#if user}}` keep their truthiness semantics
    (backwards-compatible).
- **Partials** — `{{> name}}` reads `name.html` from the template
  root and substitutes the parent context. Pass scoped parameters via
  `{{> name k=v}}`. Recursion capped at depth 10.
- **Template inheritance** — `{{#extends "base"}}` plus
  `{{#block "name"}}…{{/block}}` lets a child template override named
  blocks in its parent. Multi-level chains compose; the child wins on
  conflicting block names.
- **In-template assignment** — `{{#set name = LITERAL}}` binds a
  value locally for subsequent tags. Local-scope only — does not leak
  into the parent context.
- **Filter pipeline** — `{{ x | filter | filter:arg }}` with a
  quoted-CSV argument parser. Built-in filters: `uppercase`,
  `lowercase`, `trim`, `truncate`, `capitalize`, `length`, `default`,
  `replace`, `urlencode`, `safe`.
- **Comments** — `{{! one-line }}` and `{{!-- multi-line --}}`,
  stripped before rendering.
- **Whitespace control** — `{{- key -}}` trims adjacent whitespace
  on the corresponding side of the tag.
- **Backslash escape** — `\{{literal}}` emits the delimiter as
  literal text. Even-length backslash runs collapse to literal
  backslashes; odd-length runs escape the following delimiter.
- **HTML escape by default** — `Engine::render_template` /
  `render_page` escape `& < > " '`. Per-tag opt-out: `{{!body}}`.
  Global opt-out: `Engine::new(...).with_html_escape(false)`.
- **Layout-name validation in `render_page`** — rejects `/`, `\`,
  `..`, and null bytes before touching the filesystem.
- **`with_html_escape(bool)`** builder method on `Engine`.
- **Whitespace trimming** around tag keys — `{{ name }}` and
  `{{name}}` are equivalent.
- **Configurable downloader file list** — `DEFAULT_TEMPLATE_FILES`
  exposed as a public constant; new
  `Engine::create_template_folder_with_files(path, &[…])` lets
  callers override the historical six-filename set.
- **Stray closing tags** or `{{else}}` outside a block produce a
  clear `InvalidTemplate` error.
- **String concat operator `~`** in expressions —
  `{{#if name ~ " Lovelace" == "Ada Lovelace"}}…{{/if}}`. Lower
  precedence than math, higher than comparisons. Tera/Twig style.
  All operands coerce via `Display` (Number → `"5"`, Null → `""`).
- **Loop control: `{{#break}}` / `{{#continue}}`** inside `#each`.
  Bubble through nested `#if` / `#block` until the enclosing
  `#each` catches them. Partials and the top-level renderer
  swallow the signal so they remain self-contained.
- **Range iteration in `#each`** — `{{#each START..END}}` (END
  exclusive). Both bounds are full expressions, so paths and
  arithmetic both work: `{{#each 0..items.length}}` and
  `{{#each 0..n + 1}}`. Loop helpers (`@index`, etc.) bind the
  same way as for List/Map iteration.
- **`{{ super() }}` in inherited blocks** — child overrides can
  include the parent block's body. Renders through the full
  pipeline (escape, filters, dot-paths). Outside an override
  context, `super()` is a silent no-op. Does not leak across
  partial boundaries.
- **Custom filters API** — `Engine::add_filter(name, FilterFn)`
  registers a `Fn(&str, &[String]) -> Result<String, EngineError>`
  closure. Custom filters override built-ins of the same name.
- **Custom tests API** — `Engine::add_test(name, TestFn)`
  registers an `Fn(&Value, &[String]) -> Result<bool, EngineError>`
  closure. Custom tests override built-in `defined`/`empty`/`none`
  of the same name.
- **`TemplateLoader` trait** for pluggable template backends.
  Built-in `FsLoader` (default) and `MemoryLoader` (for tests /
  embedded assets). New `Engine::with_loader(Arc<dyn …>, ttl)`
  constructor lets callers plug in custom backends.
- **Per-extension auto-escape policy** — `engine.autoescape_on(
  &[".html", ".xml"])` makes `render_page` auto-escape only
  layouts whose name ends with one of the listed suffixes.
  Matches Tera's behaviour. `render_template` (no layout name)
  is unaffected.
- **Stream rendering** — `render_to<W: io::Write>(template, ctx,
  &mut writer)` and `render_page_to<W: io::Write>(ctx, layout,
  &mut writer)` write directly into any `io::Write` sink. Saves
  the `String → Vec<u8>` conversion in HTTP / file workflows.
- **Line:column in error messages** — every user-facing error from
  `render_template` / `render_page` now carries
  `at line N, column M`. Pointer-arithmetic on slices into the
  original template; works for the main template, partials, and
  inherited base files.
- **15 new built-in filters**: `abs`, `round`, `ceil`, `floor`,
  `number_format` (configurable thousands separator), `repeat`,
  `reverse`, `slice` (Unicode-aware), `pad_start`, `pad_end`,
  `contains`, `starts_with`, `ends_with`. Plus `json` (under
  `--features json`, pulls `serde_json`) for `{{ data | json |
  safe }}`-style state embedding into HTML/JS.
- **CLI binary** — `cargo install staticweaver` now produces a
  `staticweaver` executable. Hand-rolled arg parsing (no `clap`
  dep). Usage: `staticweaver render <template> [--set k=v ...]
  [--no-escape]`. Reads templates from a file path or stdin
  (`-`).

### Added — tooling, governance, and CI

- **`remote-templates` cargo feature** — fetching templates via
  HTTP/S is now opt-in; default build has no networking code.
- **Bounded HTTP downloads** — 1 MiB per-file cap enforced against
  both `Content-Length` and the actual read.
- **`Content-Type` validation** on remote template fetches — rejects
  responses whose MIME type does not look textual (non-`text/*`,
  non-JavaScript, non-JSON, non-XHTML).
- **`#[cfg_attr(docsrs, doc(cfg(feature = "remote-templates")))]`**
  on every feature-gated item so docs.rs renders the
  "available on crate feature `remote-templates` only" badge.
- **100% doc coverage** with examples across every public item;
  doctests exercised in CI under
  `-D rustdoc::broken_intra_doc_links`.
- **Cross-platform CI** — `run-cross-platform: true` in `ci.yml`
  fans every PR to macOS + Windows runners. Multi-OS `verify` job
  in `release.yml`.
- **Coverage gate** — `coverage-gate` CI job fails the build if
  line coverage drops below **98%**. Achieved 98.6% lines /
  98.4% functions / 98.2% regions across all source files.
  `make coverage` produces the same report locally.
- **Property-based robustness tests** —
  `tests/proptest_parser.rs` runs 256 random cases across 6
  properties (~1500 inputs per `cargo test`) asserting the
  engine never panics on arbitrary input — only returns clean
  `EngineError`s.
- **Differential tests vs Minijinja** —
  `tests/differential.rs` renders the same logical
  template+context through both engines and asserts byte-for-byte
  identical output across substitution, escape, if/else, each,
  filters, and dot-path lookups.
- **CLI smoke tests** — `tests/cli_smoke.rs` spawns the
  `staticweaver` binary and exercises every flag (file path,
  stdin, `--set`, `--no-escape`, `--help`, `--version`) plus
  the error paths (missing template, malformed `--set`, render
  errors, unknown subcommand). 10 tests.
- **Axum integration example** — `examples/axum.rs` (gated
  behind `axum-example`) boots a minimal HTTP server
  demonstrating render-to-`Html<String>`, render-to-`Vec<u8>`
  via `render_to`, and per-request context from path
  parameters.
- **Mock-server integration tests** — 6 new tests in
  `tests/download_tests.rs` covering the remote-templates HTTP path
  (happy path, 404, bad `Content-Type`, oversized `Content-Length`,
  JavaScript MIME acceptance, missing Content-Type tolerance). Uses
  `mockito` as a dev-dep.
- **Portable git hooks** — repo-local
  `.githooks/{pre-commit,commit-msg,pre-push}` (POSIX `sh`).
  Installed by `make init`; enforces `commit.gpgsign=true`,
  Conventional-Commits subjects, and runs the full test battery
  before `git push`.
- **`rust-toolchain.toml`** pinned to `stable` with
  `rustfmt` + `clippy`.
- **Shared `examples/support.rs`** spinner/checkmark helpers; all
  examples renamed to one-word filenames (`hello`, `context`,
  `cache`, `engine`, `errors`).
- **`examples/remote.rs`** — feature-gated example demonstrating
  `create_template_folder(Some(url))` against a local `mockito`
  server.
- **`examples/README.md`** — annotated index of all six examples.
- **`CHANGELOG.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`** added.
- **`.github/labeler.yml`** for automatic PR triage by path glob.
- **Docs CI job** — `cargo doc` under strict flags + doctest run
  + 100% example coverage gate.

### Performance

- `Context::hash` rewritten to a commutative XOR-combiner — O(n),
  zero allocation. `context_hash_100_keys` bench: 9.68 µs → 4.86 µs
  (−50%).
- `escape_html_into` rewritten to byte-scan with run flushing.
  `render_template_escape_heavy` bench (10 KiB, 5% metachars):
  41.82 µs → 35.22 µs (−16%). Single-tag baseline: 226 ns → 214 ns
  (−5%).
- Three new criterion benches
  (`render_template_escape_heavy`, `context_hash_100_keys`,
  `render_template_32_tags`) guard these gains against regression.
- **LRU cache eviction** — capacity-pressure inserts now evict the
  least-recently-used entry instead of clearing the whole cache.
- **Phase D — closing the gap on Tera and Minijinja**:
  - **Comparative bench matrix** vs Tera, Minijinja, Askama in
    `benches/comparative.rs` (7 workloads × 4 engines, Criterion
    groups).
  - **SIMD HTML escape** via `askama_escape::Html` — same five-char
    contract as before, ~10× faster on long inputs.
    `escape_heavy/sw`: 34.4 µs → 22.8 µs (−34%, now matches Askama
    at 22.9 µs and beats Tera at 84.2 µs by 3.7×).
  - **Hoisted context clone out of `#each` loop** — was cloning the
    full `Context` per iteration. `each_1000/sw`: 22.6 ms → 640 µs
    (35×).
  - **`Context::set_value_str(&str, V)`** — borrowed-key counterpart
    to `set_value` that reuses the existing slot on update,
    eliminating per-iteration `String` allocs in the loop helpers
    (`this`, `@index`, `@first`, `@last`, `@key`).
    `each_1000/sw`: 640 µs → 563 µs (−12%).
  - **`Context::set_value_string(&str, &str)`** — `Value::String`
    fast path that reuses the destination buffer in place via
    `clear()` + `push_str()` instead of allocating a new `String`.
    Wired into the `#each` iterator for `Value::String` items.
    `each_100/sw`: 67 µs → 55 µs (−18%).
  - **Allocation-free close-tag match in `extract_block`** — was
    allocating a `String` via `format!("/{block}")` on every nested
    tag scan; replaced with `strip_prefix('/')` + equality.
  - **Cumulative each_1000 win: 22.6 ms → 535 µs (42×)**;
    each_100: 326 µs → 54.9 µs (5.9×); escape_heavy: 34.4 µs →
    22.8 µs (1.5×).
  - **Final positioning** (full-quality 5 s measurements):
    wins/ties Minijinja on `simple_sub`, `escape_heavy`,
    `many_sub_32`, `filter_chain` (4 / 7); ties Askama on
    `escape_heavy`; beats Tera on `escape_heavy` 3.7×. Remaining
    2.85–3.6× gap on loops/conditionals is constant-factor per-tag
    overhead in the AST walker; closing it would require a bytecode
    compiler (explicitly out of scope).
  - **`PERFORMANCE.md`** documents the full progression, what the
    engine caches at runtime, and methodology.

### Changed

- **MSRV bumped** from `1.56.0` to `1.68` (real floor from
  `thiserror 2.0`, `regex 1.12`, `serde_json 1.0.149`).
- `criterion` dev-dep bumped `0.5` → `0.8`. Bench files migrated
  to `std::hint::black_box` (the v0.8 deprecation of the
  `criterion::black_box` re-export). `cargo bench --bench
  comparative` runs cleanly under v0.8 with no perf regression.
  Closes Dependabot #13.
- `reqwest` (feature-gated) bumped `0.12` → `0.13`. The TLS
  feature flag was renamed in v0.13: `rustls-tls-native-roots` →
  `rustls` + `rustls-native-certs`. Same behaviour — TLS via
  rustls (no OpenSSL pull-in), system root certs honoured.
  Default builds remain HTTP-free. Closes Dependabot #12.
- `actions/checkout` workflow action bumped `v4` → `v6` across
  `ci.yml` (3 references) and `release.yml` (1 reference).
  Closes Dependabot #9.
- Template parser rewritten — close-delim search starts after the
  opening one (so `{{}}` no longer matches an empty key), nested
  `{{…{{…}}}}` is properly rejected, bare delimiter chars are
  treated as literal text.
- `engine::EngineError` and `error::EngineError` now resolve to the
  same definition; no more silent type mismatch between the two
  module paths.
- `.github/workflows/release.yml` delegated to
  `sebastienrousseau/pipelines/release.yml@99a39f7`, fires on
  `v*.*.*` tags only, includes a `verify` matrix on macOS / Linux /
  Windows.
- `Makefile` `test` target now runs default features,
  `remote-templates` features, and `--doc --all-features` in
  sequence — matches the `pre-push` hook.
- `deny.toml` allowlist kept broad (BSD, ISC, CC0-1.0, Unicode-3.0)
  to cover feature-gated deps; documented in-line.
- Dependabot: daily → weekly, grouped minor/patch, `chore(deps)`
  prefix.
- CI: seven per-job workflows (`audit`, `check`, `coverage`,
  `document`, `lint`, `release`, `test`) consolidated into one
  `ci.yml` that delegates to reusable workflows in
  `sebastienrousseau/pipelines`, pinned by SHA.

### Fixed

- `clippy::identity_op` on the 1 MiB download cap under
  `--features remote-templates`.
- `Makefile`: removed the broken `rustup component add rustfix`
  step — it never existed as a rustup component. `cargo fix` ships
  with the toolchain.
- `tests/error_tests.rs`: replaced `http://localhost:1` with
  `http://nonexistent.invalid./` (RFC 2606 reserved TLD) to prevent
  accidental mask-hits on developer machines.

### Removed

- **Default URL fallback** in `create_template_folder(None)` —
  previously downloaded six files from a hardcoded
  `raw.githubusercontent.com` URL.
- `build.rs` and `version_check` build-dep (Cargo enforces
  `rust-version` natively).
- Unused direct dependencies: `regex`, `serde`, `serde_json`.
- Placeholder `async` feature flag.
- `examples/example.rs` (shared-module wrapper with no unique
  behaviour).
- `.github/workflows/document.yml` — docs are served by docs.rs;
  the `gh-pages` branch was retired.
- Orphaned `.deepsource.toml` (no DeepSource integration was wired
  up).
- Duplicate `.github/CODE-OF-CONDUCT.md` + `.github/SECURITY.md`
  (root versions are canonical).

### Breaking changes

- **`Context::iter()`** now yields `(&String, &Value)` instead of
  `(&String, &String)`.
- **`Deref / DerefMut<Target = FnvHashMap<String, String>>`**
  removed from `Context`. Use `set_value` / `get_value` /
  `get_path` for typed and dot-notation access.
- **`Context::get`, `get_mut`, `remove`** return `Option<&String>`
  / `Option<&mut String>` / `Option<String>` only when the entry is
  a `Value::String`.
- **`TemplateError::EngineError(Box<EngineError>)`** removed
  (one-way `EngineError::Template(TemplateError)` retained).
- **`PageOptions`** removed — dead code, never wired into
  `render_page` / `render_template`. Removed along with the
  `engine::PageOptions` module path and the top-level
  `staticweaver::PageOptions` re-export.
- **`Cache::get`** is now `&mut self` to bump LRU access recency;
  `Cache<K, V>` adds `K: Clone` to its impl bounds.

### Security

- `#![forbid(unsafe_code)]` at the crate root.
- All HTTP paths moved behind the `remote-templates` cargo feature.
- `reqwest` dep tightened to `default-features = false` with
  `rustls-tls-native-roots` (drops OpenSSL pull-in).
- `cargo deny` license allowlist expanded to cover the full
  transitive dep graph; `[advisories] yanked = "deny"` added.
- `cargo update -p fastrand` from yanked 2.4.0 to 2.4.1.

## [0.0.1] - 2025-01-15

Initial public release.

[0.0.2]: https://github.com/sebastienrousseau/staticweaver/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/sebastienrousseau/staticweaver/releases/tag/v0.0.1
