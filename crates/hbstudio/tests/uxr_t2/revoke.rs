//! Package UXR-T2 (review UXR-W3I F2): a permit's revoke starts from one place only, the answer of
//! the shell's question, whatever a command is called. The rule is one of structure, so it is
//! read from the sources: each step a revoke has to go through is named only where it is today.
//! What the answer does is tested in `uxr_w3i` (no request before it, none on [Cancel]).

use std::{fs, path::Path};

/// The names a revoke has to use, from the app's answer down to the line on the wire, and where
/// the shipped sources name them: `<crate>/src/<file>` and the function around the name. A place
/// more is another way to a revoke.
const STEPS: [(&str, &[(&str, &str)]); 5] = [
    // The app's answer of the question: made once, called only with the shell's answer.
    (
        "permits_answer",
        &[
            ("hbstudio/src/assembly_tabs.rs", "prompt_event"),
            ("hbstudio/src/assembly_w3i.rs", "permits_answer"),
        ],
    ),
    // The station's request: the list's read and the answer.
    (
        "request_permits",
        &[
            ("hbs_station/src/permits.rs", "request_permits"),
            ("hbstudio/src/assembly_w3i.rs", "list_permits"),
            ("hbstudio/src/assembly_w3i.rs", "permits_answer"),
        ],
    ),
    // The engine client's request: the station alone sends it.
    (
        "manage_permit",
        &[
            ("hbs_engine_client/src/bench.rs", "manage_permit"),
            ("hbs_engine_client/src/bench.rs", "manage_permit"),
            ("hbs_station/src/fixtures/bench.rs", "manage_permit"),
            ("hbs_station/src/permits.rs", "request_permits"),
        ],
    ),
    // The wire's method: sent by the client, answered by the engine.
    (
        "PermitManage",
        &[
            ("hbs_cli/src/engine_control.rs", "serving"),
            ("hbs_engine_client/src/bench.rs", "manage_permit"),
            // The spelling, in the table after that function.
            ("hbs_wire/src/control.rs", "parse"),
        ],
    ),
    // The store's write: the engine alone does it.
    (
        "revoke_permit",
        &[
            ("hbs_cli/src/permits.rs", "manage"),
            ("hbs_machine_store/src/write.rs", "revoke_permit"),
        ],
    ),
];

/// Where `source` names `name` as a whole word outside its comments: the function around each.
fn named(source: &str, name: &str) -> Vec<String> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut function = String::new();
    let mut found = Vec::new();
    for line in source.lines() {
        let code = line.trim_start();
        if code.starts_with("//") {
            continue;
        }
        for (at, _) in code.match_indices("fn ") {
            if !code[..at].ends_with(word) {
                let rest = &code[at + "fn ".len()..];
                let end = rest.find(|c| !word(c)).unwrap_or(rest.len());
                if end > 0 {
                    function = rest[..end].to_owned();
                }
            }
        }
        for (at, _) in code.match_indices(name) {
            if !code[..at].ends_with(word) && !code[at + name.len()..].starts_with(word) {
                found.push(function.clone());
            }
        }
    }
    found
}

/// Every Rust file beneath `folder`.
fn sources(folder: &Path, found: &mut Vec<std::path::PathBuf>) {
    let entries = fs::read_dir(folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

/// The places of `name` in the sources of every crate, as [`STEPS`] writes them, in order.
fn places(files: &[(String, String)], name: &str) -> Vec<(String, String)> {
    let mut places: Vec<(String, String)> = files
        .iter()
        .flat_map(|(file, source)| {
            named(source, name)
                .into_iter()
                .map(move |function| (file.clone(), function))
        })
        .collect();
    places.sort();
    places
}

/// The only way to a revoke is the answer of the shell's question. Catches, under any name, a
/// command, a key, a menu entry, an AI operation, a view or an event that revokes a permit or
/// answers the question itself: each has to name one of the steps in a place more.
#[test]
fn a_permit_is_revoked_only_by_the_answer_of_the_question() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    for entry in fs::read_dir(crates).unwrap() {
        let folder = entry.unwrap().path().join("src");
        if folder.is_dir() {
            let mut found = Vec::new();
            sources(&folder, &mut found);
            for path in found {
                let name = path.strip_prefix(crates).unwrap();
                let name = name.to_string_lossy().replace('\\', "/");
                files.push((name, fs::read_to_string(&path).unwrap()));
            }
        }
    }
    for (name, expected) in STEPS {
        let expected: Vec<(String, String)> = expected
            .iter()
            .map(|(file, function)| ((*file).to_owned(), (*function).to_owned()))
            .collect();
        assert_eq!(places(&files, name), expected, "{name}");
    }
    // Of the app's two requests, the list's read lists and the answer revokes.
    let app: Vec<(String, String)> = files
        .into_iter()
        .filter(|(file, _)| file.starts_with("hbstudio/"))
        .collect();
    let requests = |request: &str| {
        let places = places(&app, request);
        places.into_iter().map(|(_, f)| f).collect::<Vec<_>>()
    };
    assert_eq!(requests("PermitRequest::List"), ["list_permits"]);
    assert_eq!(requests("PermitRequest::Revoke"), ["permits_answer"]);
    // The type is imported under its own name and named nowhere else: no other name of a revoke.
    assert_eq!(places(&app, "PermitRequest").len(), 3);
}

/// The reading of the sources itself: a whole word outside comments, with the function around it.
/// Catches a reading that misses a call, or that counts a longer name or a comment.
#[test]
fn a_name_is_found_with_the_function_around_it() {
    let source = "/// revoke\nfn first(&self) {\n    // revoke\n    self.revoke(1);\n}\n\
                  pub(super) fn other() {\n    revoked(); x.revoke_all(); revoke\n}\n";
    assert_eq!(named(source, "revoke"), ["first", "other"]);
}
