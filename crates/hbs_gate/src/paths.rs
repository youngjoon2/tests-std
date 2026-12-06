//! The stage `paths` (core mode): every changed path is one the scope file authorizes. A path of
//! the protected set needs its exact `protected` entry (a `path` glob never covers one), a path
//! below `vendor/` the entry `path vendor/**` itself, any other a `path` glob. Two paths that
//! differ only in letter case are two paths, each checked. The messages are those of
//! tools\gate.ps1 before E-1.

use crate::gate::Failure;
use crate::host::Host;
use crate::scope::{self, Scope};

/// The folder of the vendored sources, protected as one folder (tools\README.md, "Scope file").
pub const VENDOR: &str = "vendor";

/// Whether the tree path is below `vendor/`, in any letter case.
pub fn below_vendor(path: &str) -> bool {
    path.get(..VENDOR.len() + 1)
        .is_some_and(|head| head.eq_ignore_ascii_case("vendor/"))
}

/// Whether one of the globs matches all of `path`, with letter case.
fn any_glob(path: &str, globs: &[String]) -> bool {
    let path: Vec<char> = path.chars().collect();
    globs.iter().any(|glob| {
        let glob: Vec<char> = glob.chars().collect();
        scope::glob_matches(&glob, &path)
    })
}

/// Checks the changed paths against the scope file.
pub fn run(scope: &Scope, changed: &[String], host: &dyn Host) -> Result<(), Failure> {
    let vendor_scoped = scope
        .paths
        .iter()
        .any(|glob| *glob == format!("{VENDOR}/**"));
    let mut errors = Vec::new();
    for path in changed {
        if below_vendor(path) {
            if !vendor_scoped {
                errors.push(format!(
                    "protected path not authorized: {path} is below {VENDOR}/, which needs the scope entry 'path {VENDOR}/**' itself (a wider glob does not cover it)"
                ));
            }
            continue;
        }
        if scope::is_protected(path) {
            if !scope.protected.iter().any(|entry| entry == path) {
                let hint = if any_glob(path, &scope.paths) {
                    " (a path glob matches it, but globs never cover protected paths)"
                } else {
                    ""
                };
                errors.push(format!(
                    "protected path not authorized: {path} needs an exact 'protected {path}' entry{hint}"
                ));
            }
        } else if !any_glob(path, &scope.paths) {
            errors.push(format!("outside scope: {path}"));
        }
    }
    if !errors.is_empty() {
        let reason = format!(
            "{} changed path(s) not authorized by the scope (listed above)",
            errors.len()
        );
        return Err(Failure::listed(errors, reason));
    }
    host.line(&format!(
        "[gate] Paths: {} changed path(s) authorized (committed since base, index, working tree, untracked)",
        changed.len()
    ));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scripted::Scripted;

    const BASE: &str = "0123456789abcdef0123456789abcdef01234567";

    fn check(scope: &str, changed: &[&str], host: &Scripted) -> Result<(), Failure> {
        let scope = match scope::parse(format!("base {BASE}\n{scope}").as_bytes()) {
            Ok(scope) => scope,
            Err(error) => panic!("{error:?}"),
        };
        let changed: Vec<String> = changed.iter().map(|path| path.to_string()).collect();
        run(&scope, &changed, host)
    }

    fn errors(scope: &str, changed: &[&str]) -> Failure {
        match check(scope, changed, &Scripted::default()) {
            Ok(()) => panic!("expected a failure"),
            Err(failure) => failure,
        }
    }

    #[test]
    fn outside_and_protected_paths_as_the_self_tests_name_them() {
        let failure = errors(
            "path crates/hbs_text/src/**\npath ops/**\n",
            &[
                "crates/hbs_text/Cargo.toml",
                "crates/hbs_text/src/lib.rs",
                "docs/committed.md",
                "notes.txt",
                "ops/new.ps1",
            ],
        );
        assert_eq!(
            failure,
            Failure::listed(
                vec![
                    "protected path not authorized: crates/hbs_text/Cargo.toml needs an exact 'protected crates/hbs_text/Cargo.toml' entry".to_string(),
                    "outside scope: docs/committed.md".to_string(),
                    "outside scope: notes.txt".to_string(),
                    "protected path not authorized: ops/new.ps1 needs an exact 'protected ops/new.ps1' entry (a path glob matches it, but globs never cover protected paths)".to_string(),
                ],
                "4 changed path(s) not authorized by the scope (listed above)"
            )
        );
    }

    #[test]
    fn paths_that_differ_only_in_letter_case_are_two() {
        let failure = errors("path crates/**\n", &["docs/Case.md", "docs/case.md"]);
        assert_eq!(
            failure.details,
            ["outside scope: docs/Case.md", "outside scope: docs/case.md"]
        );
        // The glob is matched with letter case; the protected set without.
        assert_eq!(
            errors("path Crates/**\n", &["crates/x.rs"]).details,
            ["outside scope: crates/x.rs"]
        );
        assert_eq!(
            errors("path crates/**\n", &["crates/x/CARGO.TOML"]).details,
            [
                "protected path not authorized: crates/x/CARGO.TOML needs an exact 'protected crates/x/CARGO.TOML' entry (a path glob matches it, but globs never cover protected paths)"
            ]
        );
    }

    #[test]
    fn vendor_needs_its_own_entry() {
        assert_eq!(
            errors("path **\n", &["Vendor/x-1.0.0/Cargo.toml"]).details,
            [
                "protected path not authorized: Vendor/x-1.0.0/Cargo.toml is below vendor/, which needs the scope entry 'path vendor/**' itself (a wider glob does not cover it)"
            ]
        );
        let host = Scripted::default();
        assert_eq!(
            check("path vendor/\n", &["vendor/x-1.0.0/Cargo.toml"], &host),
            Ok(())
        );
        assert_eq!(
            host.printed(),
            [
                "[gate] Paths: 1 changed path(s) authorized (committed since base, index, working tree, untracked)"
            ]
        );
    }

    #[test]
    fn an_exact_protected_entry_authorizes_its_path_only() {
        let host = Scripted::default();
        assert_eq!(
            check("protected tools/gate.ps1\n", &["tools/gate.ps1"], &host),
            Ok(())
        );
        assert_eq!(
            errors("protected tools/gate.ps1\n", &["tools/Gate.ps1"]).details,
            [
                "protected path not authorized: tools/Gate.ps1 needs an exact 'protected tools/Gate.ps1' entry"
            ]
        );
    }

    #[test]
    fn below_vendor_in_any_letter_case_only_as_a_folder() {
        assert!(below_vendor("vendor/a"));
        assert!(below_vendor("VENDOR/a"));
        assert!(!below_vendor("vendor"));
        assert!(!below_vendor("vendors/a"));
        assert!(!below_vendor("crates/vendor/a"));
        assert!(!below_vendor("v\u{00E9}ndor/a"));
    }
}
