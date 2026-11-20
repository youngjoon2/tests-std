//! One module owns the connection to the simulator (`hbs_cli.md` 9, I12, HB-11): outside
//! `src/link.rs` no source of this crate names the launch of the simulator, the connection,
//! the invoke method or its body, sends a request on a connection, or opens a checked call.
//! A second way to send a device call (an `Invoke` body sent with `request_in` on a connection
//! that `src/link.rs` handed out) names one of them.

use std::fs;
use std::path::{Path, PathBuf};

use hbs_wire::device::Method;

/// Identifiers that only `src/link.rs` may write: the launch of the simulator and its spec,
/// the connection, the invoke method of the `hbs_wire` method table, the `hbs_wire` body of an
/// invoke request, and the opening of a checked call.
const LINK_ONLY: [&str; 6] = [
    "connect_device",
    "Connection",
    "LaunchSpec",
    "DeviceInvoke",
    "Invoke",
    "into_parts",
];

/// The methods that send a request on a connection: only `src/link.rs` may call them. A
/// variable or a field of the same name is no call.
const LINK_ONLY_CALLS: [&str; 2] = ["request", "request_in"];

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

/// The source without its line comments (`//` to the end of the line).
fn code(source: &str) -> String {
    source
        .lines()
        .map(|line| line.find("//").map_or(line, |at| &line[..at]))
        .collect::<Vec<_>>()
        .join("\n")
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// What only `src/link.rs` may write, as `source` holds it outside line comments: the
/// identifiers of [`LINK_ONLY`], the method calls of [`LINK_ONLY_CALLS`] (after a `.`, before
/// a `(` or a turbofish) and the name of the invoke method on the wire.
fn findings(source: &str) -> Vec<String> {
    let code: Vec<char> = code(source).chars().collect();
    let mut found = Vec::new();
    let mut at = 0;
    while at < code.len() {
        if !is_word(code[at]) {
            at += 1;
            continue;
        }
        let start = at;
        while at < code.len() && is_word(code[at]) {
            at += 1;
        }
        let word: String = code[start..at].iter().collect();
        let before = code[..start].iter().rev().find(|c| !c.is_whitespace());
        let after = code[at..].iter().find(|c| !c.is_whitespace());
        if LINK_ONLY.contains(&word.as_str()) {
            found.push(format!("`{word}`"));
        } else if LINK_ONLY_CALLS.contains(&word.as_str())
            && before == Some(&'.')
            && matches!(after, Some('(' | ':'))
        {
            found.push(format!("the call `.{word}(`"));
        }
    }
    let method = Method::DeviceInvoke.as_str();
    let text: String = code.iter().collect();
    for _ in text.matches(method) {
        found.push(format!("the method name `{method}`"));
    }
    found
}

#[test]
fn the_scan_sees_code_and_skips_comments() {
    let found = findings("let (c, e) = connect_device(spec); // the Connection, device.invoke\n");
    assert_eq!(found, ["`connect_device`"]);
}

#[test]
fn the_scan_finds_the_second_way_to_send_a_device_call() {
    let source = format!(
        "let body = hbs_wire::device::Invoke {{ call, verb, args }};\n\
         let sent = link\n    .request_in(Lane::Normal, \"{}\", Some(&raw));\n\
         let other = conn.request::<()>(name, None);\n",
        Method::DeviceInvoke.as_str()
    );
    assert_eq!(
        findings(&source),
        [
            "`Invoke`",
            "the call `.request_in(`",
            "the call `.request(`",
            "the method name `device.invoke`",
        ]
    );
}

#[test]
fn a_variable_or_a_field_named_request_is_no_call() {
    let source = "fn start(request: &RunRequest) -> usize {\n    \
                  let tests = request.tests.len();\n    self.request.out.len() + tests\n}\n";
    assert_eq!(findings(source), Vec::<String>::new());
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
        let named = findings(&source);
        assert!(
            named.is_empty(),
            "{} writes {}; only src/link.rs may (hbs_cli.md 9)",
            path.display(),
            named.join(", ")
        );
    }
}
