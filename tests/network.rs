//! Tolerant real-network tests: confirm each registry's *real* response shape
//! still parses, against packages large enough that their lower bounds are
//! stable. They skip (rather than fail) when the network is unavailable, so a
//! flaky/offline runner does not break the build - while still catching real
//! API-shape drift when the network is up (CI runners have network).

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_downstat");

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

fn run(args: &[&str]) -> Out {
    let o = Command::new(BIN)
        .args(args)
        .output()
        .expect("spawn downstat");
    Out {
        code: o.status.code().unwrap(),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

/// The `kind` from the error envelope on the last line of stderr.
fn error_kind(stderr: &str) -> Option<String> {
    let envelope: serde_json::Value = serde_json::from_str(stderr.trim().lines().last()?).ok()?;
    envelope["error"]["kind"].as_str().map(str::to_string)
}

/// Returns the single registry stat, or None to skip (network down). Only an
/// `unavailable` error skips: a `parse` error is the API-shape drift these
/// tests exist to catch, so it fails.
fn single_registry(args: &[&str], registry: &str) -> Option<serde_json::Value> {
    let out = run(args);
    if out.code == 2 && error_kind(&out.stderr).as_deref() == Some("unavailable") {
        eprintln!("skipping (network unavailable): {}", out.stderr.trim());
        return None;
    }
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    let v: serde_json::Value = serde_json::from_str(&out.stdout).expect("json");
    let r = v["packages"][0]["registries"][0].clone();
    assert_eq!(r["registry"], registry, "unexpected registry in {args:?}");
    assert_eq!(r["found"], true);
    Some(r)
}

#[test]
fn real_pypi_downloads_parse() {
    let Some(r) = single_registry(&["requests", "--only", "pypi", "-o", "json"], "pypi") else {
        return;
    };
    let Some(recent) = r["downloads"]["recent"].as_u64() else {
        assert_eq!(
            r["note"].as_str(),
            Some("downloads via pypistats unavailable"),
            "missing PyPI count without an upstream-unavailable note: {r}"
        );
        eprintln!("skipping (pypistats unavailable)");
        return;
    };
    assert!(recent > 1_000_000);
}

#[test]
fn real_npm_downloads_parse() {
    let Some(r) = single_registry(&["express", "--only", "npm", "-o", "json"], "npm") else {
        return;
    };
    assert!(r["downloads"]["recent"].as_u64().unwrap() > 1_000_000);
}

#[test]
#[ignore = "queries live GitHub release data; run with `make test-network`"]
fn real_github_release_downloads_parse() {
    // GitHub repo is derived from ripgrep's crates.io metadata.
    let Some(r) = single_registry(&["ripgrep", "--only", "github", "-o", "json"], "github") else {
        return;
    };
    // Only the latest release's assets are summed, so the count is small right
    // after a release; assert the shape, not a magnitude.
    assert!(r["downloads"]["total"].as_u64().is_some());
}
