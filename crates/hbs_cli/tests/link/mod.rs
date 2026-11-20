//! One module owns the connection to the simulator (`hbs_cli.md` 9, I12, HB-11): outside
//! `src/link.rs` no source of this crate names the launch of the simulator, the connection,
//! the invoke method or the opening of a checked call.

use std::fs;
use std::path::{Path, PathBuf};

/// Identifiers that only `src/link.rs` may write.
const LINK_ONLY: [&str; 5] = [
    "connect_device",
    "Connection",
    "LaunchSpec",
    "DeviceInvoke",
    "into_parts",
];

fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("{} cannot be listed: {error}", folder.display()));
    for entry in entries {
        let path = entry
            .unwrap_or_else(|error| {
                panic!("an entry of {} cannot be read: {error}", folder.display())
            })
            .path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// The identifiers of `source` outside line comments (`//` to the end of the line).
fn identifiers(source: &str) -> Vec<&str> {
    source
        .lines()
        .flat_map(|line| {
            let code = line.find("//").map_or(line, |at| &line[..at]);
            code.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .filter(|word| !word.is_empty())
        })
        .collect()
}

#[test]
fn the_identifier_scan_sees_code_and_skips_comments() {
    let words = identifiers("let (c, e) = connect_device(spec); // the Connection\n");
    assert!(words.contains(&"connect_device"));
    assert!(!words.contains(&"Connection"));
}

#[test]
fn only_the_link_module_names_the_connection_and_the_invoke_path() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let link = src.join("link.rs");
    assert!(link.is_file(), "{} is missing", link.display());
    let mut found = Vec::new();
    sources(&src, &mut found);
    assert!(
        found.contains(&link),
        "the scan did not find {}",
        link.display()
    );
    for path in found.iter().filter(|path| **path != link) {
        let source = fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("{} cannot be read: {error}", path.display()));
        for word in identifiers(&source) {
            assert!(
                !LINK_ONLY.contains(&word),
                "{} names `{word}`; only src/link.rs may (hbs_cli.md 9)",
                path.display()
            );
        }
    }
}
