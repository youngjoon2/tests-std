//! The stage `toolchain`: cargo is on PATH, the variables that would send a build elsewhere are
//! unset, and `rustc -vV` in the tree names the pinned toolchain. Nothing is built before it
//! passes. The messages are those of tools\gate.ps1 before E-1.

use std::path::Path;

use crate::gate::Failure;
use crate::host::{Host, Output, Program, RunError};

pub const RELEASE: &str = "1.98.1";
pub const HOST: &str = "x86_64-pc-windows-msvc";

/// Variables that must be unset: a build elsewhere, another toolchain, other clippy lists.
const UNSET: [&str; 3] = ["CARGO_TARGET_DIR", "RUSTUP_TOOLCHAIN", "CLIPPY_CONF_DIR"];

/// The value after `<key>: ` at the start of the first line that has it.
fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        line.strip_prefix(key)
            .and_then(|rest| rest.strip_prefix(": "))
            .filter(|value| !value.is_empty())
    })
}

pub fn run(tree: &Path, host: &dyn Host) -> Result<(), Failure> {
    match host.run(&Program::new("cargo", tree, Output::Quiet).arg("--version")) {
        Ok(_) => {}
        Err(RunError::NotFound) => {
            return Err(Failure::new(
                "cargo is not on PATH; run .\\ops\\env.ps1 in this shell first. No build started.",
            ));
        }
        Err(RunError::Other(reason)) => {
            return Err(Failure::new(format!(
                "cargo did not start: {reason}. No build started."
            )));
        }
    }
    for variable in UNSET {
        if host.is_set(variable) {
            return Err(Failure::new(format!(
                "{variable} is set; unset it (tools\\README.md). No build started."
            )));
        }
    }
    host.line("> rustc -vV");
    let ran = match host.run(&Program::new("rustc", tree, Output::Capture).arg("-vV")) {
        Ok(ran) => ran,
        Err(error) => {
            return Err(Failure::new(format!(
                "rustc -vV did not start: {}. No build started.",
                crate::inputs::not_started(&error)
            )));
        }
    };
    if !ran.succeeded() {
        return Err(Failure::new(format!(
            "rustc -vV failed (exit {}). No build started.",
            ran.exit()
        )));
    }
    let info = String::from_utf8_lossy(&ran.stdout);
    let release = field(&info, "release").unwrap_or("");
    let host_triple = field(&info, "host").unwrap_or("");
    if !release.eq_ignore_ascii_case(RELEASE) || !host_triple.eq_ignore_ascii_case(HOST) {
        return Err(Failure::new(format!(
            "Wrong toolchain: release={release}, host={host_triple}; required Rust {RELEASE} / {HOST}. No build started."
        )));
    }
    host.line(&format!("[gate] Rust {release} / {host_triple}"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scripted::Scripted;

    const MSVC: &str = "rustc 1.98.1 (48a229cea 2026-09-01)\nbinary: rustc\nhost: x86_64-pc-windows-msvc\nrelease: 1.98.1\n";

    fn host(rustc: &str) -> Scripted {
        Scripted::default()
            .answer("cargo --version", 0, "cargo 1.98.1\n")
            .answer("rustc -vV", 0, rustc)
    }

    fn reason(host: &Scripted) -> String {
        match run(Path::new("X:\\tree"), host) {
            Ok(()) => panic!("expected a failure"),
            Err(failure) => failure.reason,
        }
    }

    #[test]
    fn the_pinned_toolchain_passes_from_the_tree() {
        let host = host(MSVC);
        assert_eq!(run(Path::new("X:\\tree"), &host), Ok(()));
        assert_eq!(
            host.printed(),
            ["> rustc -vV", "[gate] Rust 1.98.1 / x86_64-pc-windows-msvc"]
        );
        assert!(
            host.calls
                .borrow()
                .iter()
                .all(|call| call.dir == Path::new("X:\\tree"))
        );
    }

    #[test]
    fn a_gnu_host_and_another_release() {
        let gnu = MSVC.replace("msvc", "gnu");
        assert_eq!(
            reason(&host(&gnu)),
            "Wrong toolchain: release=1.98.1, host=x86_64-pc-windows-gnu; required Rust 1.98.1 / x86_64-pc-windows-msvc. No build started."
        );
        let old = MSVC.replace("release: 1.98.1", "release: 1.97.0");
        assert_eq!(
            reason(&host(&old)),
            "Wrong toolchain: release=1.97.0, host=x86_64-pc-windows-msvc; required Rust 1.98.1 / x86_64-pc-windows-msvc. No build started."
        );
        assert_eq!(
            reason(&host("rustc 1.98.1\n")),
            "Wrong toolchain: release=, host=; required Rust 1.98.1 / x86_64-pc-windows-msvc. No build started."
        );
    }

    #[test]
    fn cargo_missing_starts_no_rustc() {
        let host = Scripted::default().absent("cargo --version");
        assert_eq!(
            reason(&host),
            "cargo is not on PATH; run .\\ops\\env.ps1 in this shell first. No build started."
        );
        assert_eq!(host.shown_calls(), ["cargo --version"]);
    }

    #[test]
    fn each_variable_that_must_be_unset() {
        for variable in UNSET {
            let host = host(MSVC).set(variable);
            assert_eq!(
                reason(&host),
                format!("{variable} is set; unset it (tools\\README.md). No build started.")
            );
            assert_eq!(host.shown_calls(), ["cargo --version"]);
        }
    }

    #[test]
    fn rustc_fails_or_is_missing() {
        let host = Scripted::default()
            .answer("cargo --version", 0, "")
            .answer("rustc -vV", 1, "");
        assert_eq!(
            reason(&host),
            "rustc -vV failed (exit 1). No build started."
        );
        let host = Scripted::default()
            .answer("cargo --version", 0, "")
            .absent("rustc -vV");
        assert_eq!(
            reason(&host),
            "rustc -vV did not start: it is not on PATH. No build started."
        );
    }
}
