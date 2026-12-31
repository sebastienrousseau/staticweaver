// Copyright © 2024-2026 StaticWeaver. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Integration tests for the feature-gated remote-template downloader.
//!
//! Every test boots a local `mockito` server on a random loopback port and
//! asserts the wire-level contract: HTTP status handling, `Content-Type`
//! validation, and the 1 MiB body cap (both the `Content-Length` fast path
//! and the post-read re-check).
//!
//! Only compiled under `--features remote-templates`; the default test run
//! skips this file entirely.

#![cfg(feature = "remote-templates")]

use staticweaver::{Engine, EngineError};
use std::time::Duration;

/// Files the downloader pulls on every call. Kept in lock-step with the
/// list in `engine::Engine::download_files_from_url`.
const FILES: &[&str] = &[
    "contact.html",
    "index.html",
    "page.html",
    "post.html",
    "main.js",
    "sw.js",
];

fn engine() -> Engine {
    Engine::new("templates", Duration::from_secs(60))
}

/// Mount a 200 OK response for every file the downloader requests.
fn mount_all_ok(
    server: &mut mockito::ServerGuard,
) -> Vec<mockito::Mock> {
    FILES
        .iter()
        .map(|f| {
            server
                .mock("GET", format!("/{f}").as_str())
                .with_status(200)
                .with_header("Content-Type", "text/html; charset=utf-8")
                .with_body("<html>ok</html>")
                .create()
        })
        .collect()
}

#[test]
fn happy_path_writes_every_file() {
    let mut server = mockito::Server::new();
    let _mocks = mount_all_ok(&mut server);

    let path = engine()
        .create_template_folder(Some(&server.url()))
        .expect("download should succeed");

    for f in FILES {
        let p = std::path::Path::new(&path).join(f);
        assert!(p.exists(), "{f} was not written to {path}");
        let body = std::fs::read_to_string(&p).unwrap();
        assert_eq!(body, "<html>ok</html>");
    }
}

#[test]
fn non_2xx_status_surfaces_as_render_error() {
    let mut server = mockito::Server::new();
    let _m = server
        .mock("GET", "/contact.html")
        .with_status(404)
        .with_body("not found")
        .create();

    let err = engine()
        .create_template_folder(Some(&server.url()))
        .expect_err("404 must not succeed");

    match err {
        EngineError::Render(msg) => {
            assert!(msg.contains("contact.html"), "{msg}");
            assert!(msg.contains("404"), "{msg}");
        }
        other => panic!("expected Render, got {other:?}"),
    }
}

#[test]
fn binary_content_type_is_rejected() {
    let mut server = mockito::Server::new();
    let _m = server
        .mock("GET", "/contact.html")
        .with_status(200)
        .with_header("Content-Type", "application/octet-stream")
        .with_body(vec![0u8; 16])
        .create();

    let err = engine()
        .create_template_folder(Some(&server.url()))
        .expect_err("non-textual payload must not succeed");

    match err {
        EngineError::Render(msg) => {
            assert!(msg.contains("Content-Type"), "{msg}");
            assert!(msg.contains("application/octet-stream"), "{msg}");
        }
        other => panic!("expected Render, got {other:?}"),
    }
}

#[test]
fn oversized_content_length_is_rejected_before_read() {
    let mut server = mockito::Server::new();
    // Mockito sets Content-Length from the body. A 2 MiB body trips the
    // 1 MiB cap check on the `Content-Length` branch.
    let big = vec![b'x'; 2 * 1024 * 1024];
    let _m = server
        .mock("GET", "/contact.html")
        .with_status(200)
        .with_header("Content-Type", "text/html")
        .with_body(big)
        .create();

    let err = engine()
        .create_template_folder(Some(&server.url()))
        .expect_err("2 MiB body must not succeed");

    match err {
        EngineError::Render(msg) => {
            assert!(
                msg.contains("too large")
                    || msg.contains("Content-Length"),
                "expected size-rejection message, got: {msg}"
            );
        }
        other => panic!("expected Render, got {other:?}"),
    }
}

#[test]
fn javascript_content_type_is_accepted() {
    // `main.js` + `sw.js` in the fixed file list are JavaScript. Verify the
    // `application/javascript` MIME family passes the Content-Type gate.
    let mut server = mockito::Server::new();
    let _mocks: Vec<_> = FILES
        .iter()
        .map(|f| {
            let ct = if f.ends_with(".js") {
                "application/javascript"
            } else {
                "text/html"
            };
            server
                .mock("GET", format!("/{f}").as_str())
                .with_status(200)
                .with_header("Content-Type", ct)
                .with_body("// ok")
                .create()
        })
        .collect();

    let _path = engine()
        .create_template_folder(Some(&server.url()))
        .expect("JS files must pass Content-Type check");
}

#[test]
fn empty_content_type_is_accepted() {
    // Real-world servers sometimes omit Content-Type. The downloader is
    // permissive for missing headers (documented in `engine.rs`).
    let mut server = mockito::Server::new();
    let _mocks: Vec<_> = FILES
        .iter()
        .map(|f| {
            server
                .mock("GET", format!("/{f}").as_str())
                .with_status(200)
                .with_body("<html></html>")
                .create()
        })
        .collect();

    let _path = engine()
        .create_template_folder(Some(&server.url()))
        .expect("missing Content-Type header must be tolerated");
}

#[test]
fn plain_http_to_a_remote_host_is_rejected() {
    // Template assets fetched over cleartext HTTP from a non-loopback
    // host can be rewritten in transit, and a private-network address
    // is not loopback either. Were the request attempted, it would fail
    // with a connection error, not the policy error this test expects.
    // (A private address also keeps CodeQL's rust/non-https-url query,
    // which does not model the policy check, from reporting the
    // literal.)
    let err = engine()
        .create_template_folder(Some("http://10.0.0.1/site"))
        .expect_err("plain-HTTP remote URL must not be fetched");

    match err {
        EngineError::InvalidTemplate(msg) => {
            assert!(msg.contains("https"), "{msg}");
        }
        other => panic!("expected InvalidTemplate, got {other:?}"),
    }
}

#[test]
fn redirect_to_plain_http_remote_is_rejected() {
    // A loopback server (allowed) that redirects to cleartext HTTP on a
    // remote host must not be followed.
    let mut server = mockito::Server::new();
    let _m = server
        .mock("GET", "/contact.html")
        .with_status(302)
        .with_header(
            "Location",
            "http://templates.invalid/contact.html",
        )
        .create();

    let err = engine()
        .create_template_folder(Some(&server.url()))
        .expect_err("downgrade redirect must not be followed");

    let chain = format!("{err:?}");
    assert!(chain.contains("refusing plain-HTTP"), "{chain}");
}

#[test]
fn a_permitted_redirect_is_followed() {
    let mut server = mockito::Server::new();
    // The first mock that fits answers, so the redirect comes first.
    let _moved = server
        .mock("GET", "/contact.html")
        .with_status(302)
        .with_header("Location", "/moved.html")
        .create();
    let _target = server
        .mock("GET", "/moved.html")
        .with_status(200)
        .with_header("Content-Type", "text/html")
        .with_body("<p>moved</p>")
        .create();
    let _mocks = mount_all_ok(&mut server);

    let path = engine()
        .create_template_folder(Some(&server.url()))
        .expect("a redirect to the same server must be followed");
    let page = std::path::Path::new(&path).join("contact.html");
    assert_eq!(std::fs::read_to_string(page).unwrap(), "<p>moved</p>");
}

#[test]
fn a_redirect_loop_ends_with_an_error() {
    let mut server = mockito::Server::new();
    let _loop = server
        .mock("GET", "/contact.html")
        .with_status(302)
        .with_header("Location", "/contact.html")
        .expect(10)
        .create();

    let error = engine()
        .create_template_folder(Some(&server.url()))
        .expect_err("a redirect loop must end");
    let chain = format!("{error:?}");
    assert!(chain.contains("too many redirects"), "{chain}");
    _loop.assert();
}

#[test]
fn a_body_over_the_cap_without_a_stated_length_is_rejected() {
    // A chunked response has no Content-Length, so only the check after
    // the read can refuse it.
    let mut server = mockito::Server::new();
    let _m = server
        .mock("GET", "/contact.html")
        .with_status(200)
        .with_header("Content-Type", "text/html")
        .with_chunked_body(|w| {
            w.write_all(&vec![b'x'; 1024 * 1024 + 1])
        })
        .create();

    let error = engine()
        .create_template_folder(Some(&server.url()))
        .expect_err("a body over 1 MiB must be rejected");
    let message = error.to_string();
    assert!(message.contains("too large after read"), "{message}");
}
