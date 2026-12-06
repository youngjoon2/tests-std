//! The product text of the crates outside the screen, read from their sources (package UXR-L1,
//! ADR 0070, `ux.md` 13, ACC-7.24, ACC-7.26 and ACC-7.27 on the side of those crates).
//!
//! The rule is about what product code writes, and most of it is said only on a failure that no
//! test of this build reaches on purpose, so the sources themselves are held, as
//! `fx_cli2/sources.rs` holds the bench session's: every string literal of the product code (the
//! `src` folders without their `#[cfg(test)]` modules, `tests.rs` files and `fixtures` folders)
//! is read, outside comments.
//!
//! - The one-text doors (`hbs_schema.md` 「UXR-C1」): each place in product code that still
//!   gives one text to both languages by a door that goes away is in the hand list below; the
//!   crates of this package and of the screen side (package UXR-L2) have none.
//! - A Korean literal of these crates holds no English sentence, no 합쇼체, no particle that
//!   depends on the last sound right after a value, and no two-form particle.
//! - The banned variants of glossary 7.2 and 7.3 are absent, and the old raw markers are absent
//!   from every crate (package UXR-L2: one marker form, read from the declaration).

use std::path::{Path, PathBuf};

mod grammar;
mod vocabulary;

/// The crates of package UXR-L1: the non-screen crates whose product text it pairs.
const PAIRED: [&str; 19] = [
    "hbs_text",
    "hbs_schema",
    "hbs_script",
    "hbs_catalog",
    "hbs_bench",
    "hbs_keymap",
    "hbs_plan",
    "hbs_sim",
    "hbs_debug",
    "hbs_files",
    "hbs_machine_store",
    "hbs_transport",
    "hbs_engine_client",
    "hbs_cli",
    "hbs_simhost",
    "hbs_driver_std",
    "hbs_driver_gdb",
    "hbs_driver_t32",
    "hbs_cmd_calc",
];

/// The places in product code that still use a one-text door, by crate, file (from the crate's
/// `src`) and door, with how many times: only the crates of the named limit (`hbs_engine`,
/// `hbs_wire`, `hbs_rpc`, `hbs_link`, `hbs_adapter`, `hbs_record`, `hbs_run_store`), which a
/// later language package changes (`ux.md` 13.4); the screen side has none since package
/// UXR-L2. The doors are written as the text that opens them: `::same(`
/// (`LocalizedText::same`), `LocalizedText::from` (`From<String>`, `From<&str>` named) and
/// `translation: None`. An implicit `.into()` to a `LocalizedText` is not seen here (its type is
/// not in the text). UXR-L1 and UXR-L2 compiled the crates without the doors to find those: the
/// screen side has none left (UXR-L2 took away the `?` in `hbs_workspace/src/example.rs`,
/// UXR-L3 the `.into()` of `hbs_assist/src/review_state.rs`). Since UXR-L3 the gate's API rule
/// `one-text-doors` (`tools/policy/layers.json`) refuses the named doors outside `hbs_link` too.
const DOORS: &[(&str, &str, &str, usize)] = &[("hbs_link", "command/process.rs", "::same(", 2)];

/// The doors, as they are written.
const DOOR_TEXTS: [&str; 3] = ["::same(", "LocalizedText::from", "translation: None"];

fn crates_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The `.rs` files of `folder` and below, without `fixtures` folders, `tests` folders and
/// `tests.rs` files, in a stable order.
fn product_files(folder: &Path, found: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "fixtures" && name != "tests" {
                product_files(&path, found);
            }
        } else if name.ends_with(".rs") && name != "tests.rs" {
            found.push(path);
        }
    }
}

/// One string literal: its line and its text between the quotes, as written.
struct Literal {
    line: usize,
    text: String,
}

/// The source without the bodies of `#[cfg(test)]` items (a module or a function): from the
/// attribute to the brace that closes the item's first brace.
fn without_tests(source: &str) -> String {
    // The braces and attributes are looked for in the code alone: a brace in a string or a
    // comment does not count. `blank` has the bytes of `source` at the same places.
    let mut blank = source.as_bytes().to_vec();
    for (whole, _) in pieces(source) {
        for byte in &mut blank[whole] {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
    }
    let blank = String::from_utf8_lossy(&blank).into_owned();
    let mut kept = String::with_capacity(source.len());
    let mut from = 0;
    while let Some(found) = blank[from..].find("#[cfg(test)]") {
        let at = from + found;
        kept.push_str(&source[from..at]);
        let Some(open) = blank[at..].find(['{', ';']).map(|open| at + open) else {
            from = source.len();
            break;
        };
        if blank.as_bytes()[open] == b';' {
            // `#[cfg(test)] mod tests;`: the module is its own file.
            from = open + 1;
            continue;
        }
        let mut depth = 0usize;
        let mut end = source.len();
        for (index, byte) in blank.bytes().enumerate().skip(open) {
            match byte {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = index + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        // Keep the line count: the lines of the cut body stay as empty lines.
        kept.push_str(&"\n".repeat(source[at..end].matches('\n').count()));
        from = end;
    }
    kept.push_str(&source[from..]);
    kept
}

/// What the scanner found at one place of a source: a comment, or a string literal with the
/// range of its text between the quotes.
enum Piece {
    Comment,
    Literal { text: std::ops::Range<usize> },
}

/// The comments and string literals of `source`, each with its whole range: plain and byte
/// strings with their escapes as written, raw strings, line and block comments. A character
/// literal is skipped, so a quote in one opens no string; a lifetime is not a character literal.
fn pieces(source: &str) -> Vec<(std::ops::Range<usize>, Piece)> {
    let bytes = source.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let rest = &source[at..];
        if rest.starts_with("//") {
            let end = at + rest.find('\n').unwrap_or(rest.len());
            found.push((at..end, Piece::Comment));
            at = end;
            continue;
        }
        if rest.starts_with("/*") {
            let end = at + rest.find("*/").map_or(rest.len(), |end| end + 2);
            found.push((at..end, Piece::Comment));
            at = end;
            continue;
        }
        let word_before =
            at > 0 && (bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_');
        let raw = rest
            .strip_prefix("br")
            .or_else(|| rest.strip_prefix('r'))
            .filter(|after| !word_before && after.starts_with(['"', '#']));
        if let Some(after) = raw {
            let hashes = after.len() - after.trim_start_matches('#').len();
            if after[hashes..].starts_with('"') {
                let start = at + (rest.len() - after.len()) + hashes + 1;
                let close = format!("\"{}", "#".repeat(hashes));
                let end = start + source[start..].find(&close).unwrap();
                found.push((at..end + close.len(), Piece::Literal { text: start..end }));
                at = end + close.len();
                continue;
            }
        }
        match bytes[at] {
            b'"' => {
                let start = at + 1;
                let mut end = start;
                while bytes[end] != b'"' {
                    end += if bytes[end] == b'\\' { 2 } else { 1 };
                }
                found.push((at..end + 1, Piece::Literal { text: start..end }));
                at = end + 1;
            }
            b'\'' => {
                let mut chars = rest[1..].char_indices();
                at += match (chars.next(), chars.next()) {
                    (Some((_, '\\')), _) => rest[3..].find('\'').map_or(1, |end| end + 4),
                    (Some(_), Some((index, '\''))) => index + 2,
                    _ => 1,
                };
            }
            _ => at += rest.chars().next().map_or(1, char::len_utf8),
        }
    }
    found
}

/// The string literals of `source` outside comments, with their lines.
fn literals(source: &str) -> Vec<Literal> {
    pieces(source)
        .into_iter()
        .filter_map(|(whole, piece)| match piece {
            Piece::Literal { text } => Some(Literal {
                line: source[..whole.start].matches('\n').count() + 1,
                text: source[text].to_owned(),
            }),
            Piece::Comment => None,
        })
        .collect()
}

/// The files of the modules that `source` (the file at `path`) declares out of line under
/// `#[cfg(test)]` (`#[cfg(test)] mod loader_cases;`): only tests compile them.
fn test_modules(path: &Path, source: &str) -> Vec<PathBuf> {
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    let folder = if ["lib.rs", "main.rs", "mod.rs"].contains(&name.as_str()) {
        path.parent().unwrap().to_path_buf()
    } else {
        path.with_extension("")
    };
    let mut found = Vec::new();
    let mut rest = source;
    while let Some(at) = rest.find("#[cfg(test)]") {
        rest = &rest[at + "#[cfg(test)]".len()..];
        let item = rest.trim_start();
        let item = item.strip_prefix("pub(crate) ").unwrap_or(item);
        let Some(item) = item.strip_prefix("mod ") else {
            continue;
        };
        let Some((module, after)) = item.split_once(|c: char| !(c.is_alphanumeric() || c == '_'))
        else {
            continue;
        };
        if after.is_empty() || item[module.len()..].trim_start().starts_with(';') {
            found.push(folder.join(format!("{module}.rs")));
            found.push(folder.join(module).join("mod.rs"));
        }
    }
    found
}

/// The product files of the crate `name` with their source without test items.
fn sources(name: &str) -> Vec<(String, String)> {
    let src = crates_folder().join(name).join("src");
    let mut files = Vec::new();
    product_files(&src, &mut files);
    let mut tests_only = Vec::new();
    for path in &files {
        tests_only.extend(test_modules(path, &std::fs::read_to_string(path).unwrap()));
    }
    files
        .into_iter()
        .filter(|path| !tests_only.contains(path))
        .map(|path| {
            let shown = path
                .strip_prefix(&src)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let text = std::fs::read_to_string(&path).unwrap();
            (shown, without_tests(&text))
        })
        .collect()
}

fn hangul(text: &str) -> bool {
    text.chars().any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c))
}

/// Every crate folder under `crates`, in order.
fn every_crate() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(crates_folder())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| crates_folder().join(name).join("src").is_dir())
        .collect();
    names.sort();
    names
}

/// The doors in product code, counted per crate, file and door. The definitions of the doors
/// in `hbs_schema` are not uses.
fn doors_in_product_code() -> Vec<(String, String, &'static str, usize)> {
    let mut found = Vec::new();
    for name in every_crate() {
        for (file, source) in sources(&name) {
            if name == "hbs_schema" && (file == "language.rs" || file == "diagnostic.rs") {
                continue;
            }
            let code = code_only(&source);
            for door in DOOR_TEXTS {
                let count = code.matches(door).count();
                if count > 0 {
                    found.push((name.clone(), file.clone(), door, count));
                }
            }
        }
    }
    found
}

/// `source` without its comments and string literals (each replaced by a space), so a door
/// named in a comment or a message is not a use.
fn code_only(source: &str) -> String {
    let mut code = String::with_capacity(source.len());
    let mut kept = 0;
    for (whole, _) in pieces(source) {
        code.push_str(&source[kept..whole.start]);
        code.push(' ');
        kept = whole.end;
    }
    code.push_str(&source[kept..]);
    code
}

/// ACC-7.24: the places of the one-text doors in product code are the hand list, and none is in
/// a crate of package UXR-L1 or on the screen side (package UXR-L2).
/// Catches: a door used again in any crate (`LocalizedText::same`, a named `From`, a finding
/// made with `translation: None`), or one taken away without the list (a later package then
/// shortens the list).
#[test]
fn the_one_text_doors_are_the_listed_places() {
    let found = doors_in_product_code();
    let listed: Vec<(String, String, &str, usize)> = DOORS
        .iter()
        .map(|(name, file, door, count)| ((*name).to_owned(), (*file).to_owned(), *door, *count))
        .collect();
    assert_eq!(found, listed);
    for (name, file, door, _) in &found {
        assert!(
            !PAIRED.contains(&name.as_str()) && !screen_side(name),
            "{name}/src/{file} still opens the door {door}"
        );
    }
}

/// The places of `code` (comments and literals blanked, `code_only`) that make or change a
/// finding by its fields: a struct literal or pattern of `Diagnostic` (`Diagnostic {` and
/// `hbs_schema::Diagnostic {`, not a variant of another type such as `LinkEvent::Diagnostic {`
/// nor `RefusedDiagnostic {`) and the field `translation` named at all. Each is its line.
fn findings_by_fields(code: &str) -> Vec<usize> {
    let line = |at: usize| code[..at].matches('\n').count() + 1;
    let mut found = Vec::new();
    // An unqualified `Diagnostic {` is `hbs_schema`'s only where the file imports it (an enum
    // of the file may have a variant of that name, as `hbs_link`'s `LinkEvent` has).
    let imported = code.match_indices("hbs_schema::").any(|(at, path)| {
        let rest = &code[at + path.len()..];
        let item = match rest.strip_prefix('{') {
            Some(inside) => &inside[..inside.find(';').unwrap_or(inside.len())],
            None => {
                &rest[..rest
                    .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .unwrap_or(rest.len())]
            }
        };
        item.split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|word| word == "Diagnostic")
    });
    for (at, _) in code.match_indices("Diagnostic") {
        let before = &code[..at];
        let joined = before
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_');
        let path = before.trim_end_matches(|c: char| c.is_alphanumeric() || c == '_' || c == ':');
        let qualifier = &before[path.len()..];
        let ours = (qualifier.is_empty() && imported) || qualifier == "hbs_schema::";
        // A type before a body is no literal: `-> Diagnostic {`, `impl Diagnostic {`.
        let head = path.trim_end();
        let a_type = head.ends_with("->")
            || ["impl", "for", "struct"]
                .iter()
                .any(|word| head.ends_with(word));
        if !joined
            && ours
            && !a_type
            && code[at + "Diagnostic".len()..]
                .trim_start()
                .starts_with('{')
        {
            found.push(line(at));
        }
    }
    for (at, _) in code.match_indices("translation") {
        let bytes = code.as_bytes();
        let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
        let end = at + "translation".len();
        if (at == 0 || !word(bytes[at - 1])) && (end == code.len() || !word(bytes[end])) {
            found.push(line(at));
        }
    }
    found.sort_unstable();
    found
}

/// ACC-7.24, ADR 0070 B.3 (package UXR-L3): product code makes a finding only by
/// `Diagnostic::paired` and changes its words only by `Diagnostic::reword`, so every finding it
/// makes holds its words in both languages; a text from outside in a finding is carried as
/// `LocalizedText::raw` or `raw_marked` makes it. No product code of any crate but
/// `hbs_schema/src/diagnostic.rs` writes a `Diagnostic` literal or names its field
/// `translation` (a finding in one text for both languages is `translation: None`, and the
/// Korean in `message` with an English translation was the other form before).
/// Catches: `Diagnostic { …, translation: None, … }` written again in `hbs_plan`, a
/// `diagnostic.translation = Some((English, …))` beside a Korean `message` (`hbs_plan`'s
/// `report_with` before), a list that reads `translation.is_some()` to tell a raw finding.
#[test]
fn product_code_makes_findings_only_in_both_languages() {
    let mut faults = Vec::new();
    for name in every_crate() {
        for (file, source) in sources(&name) {
            if name == "hbs_schema" && file == "diagnostic.rs" {
                continue;
            }
            for line in findings_by_fields(&code_only(&source)) {
                faults.push(format!("{name}/src/{file}:{line}"));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The crates whose tests still make or change a finding by its fields (a `Diagnostic` literal
/// with `message` and `translation`): their test files are outside the paths of package UXR-FIN,
/// which moved the tests and fixtures of the other crates to `Diagnostic::paired` and
/// `Diagnostic::reword`. While a crate is listed the fields stay public (`hbs_schema.md` 9.2); a
/// later package moves these and closes the fields.
const FIELD_BOUND_TESTS: [&str; 4] = ["hbs_bench", "hbs_catalog", "hbs_plan", "hbs_script"];

/// Every `.rs` file of `folder` and below, tests and fixtures included, in a stable order.
fn every_rust_file(folder: &Path, found: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            every_rust_file(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

/// `hbs_schema.md` 9.2 (package UXR-FIN): the tests, fixtures and examples of every crate make
/// a finding by `Diagnostic::paired` and change its words by `Diagnostic::reword`, as product code
/// does, but the hand list of crates outside the package's paths; `hbs_schema`, which declares
/// the fields, is not read. The list is exactly the crates that still do (it shrinks when one is
/// moved).
/// Catches: a hand finding written again as a literal with `translation: None` in a view's
/// tests (`hbs_view_steps`, `hbs_view_command` before), `diagnostic.translation = …` in the app's
/// tests (`hbstudio`'s `lang/source.rs` before), a Korean-only finding in `hbs_workspace`'s
/// fixture, and a listed crate whose tests no longer do (the list is then shortened).
#[test]
fn only_the_listed_crates_make_findings_by_their_fields() {
    let mut found: Vec<String> = Vec::new();
    let mut places = Vec::new();
    for name in every_crate() {
        if name == "hbs_schema" {
            continue;
        }
        let mut files = Vec::new();
        every_rust_file(&crates_folder().join(&name), &mut files);
        for path in files {
            let source = std::fs::read_to_string(&path).unwrap();
            let lines = findings_by_fields(&code_only(&source));
            if lines.is_empty() {
                continue;
            }
            if !found.contains(&name) {
                found.push(name.clone());
            }
            if !FIELD_BOUND_TESTS.contains(&name.as_str()) {
                places.push(format!("{}:{lines:?}", path.display()));
            }
        }
    }
    assert!(places.is_empty(), "{}", places.join("\n"));
    assert_eq!(found, FIELD_BOUND_TESTS);
}

/// The forms of `hbs_workspace::document_words` that said the system's text without its raw
/// marker, which package UXR-FIN took away (`system_text_in` and the `…_system_…` functions say
/// it after the marker).
const BARE_SYSTEM_TEXT: [&str; 7] = [
    "io_text_in",
    "open_error_text_in",
    "save_cause_text_in",
    "save_cause_text_with_paths",
    "step_cause_text_in",
    "step_cause_text_with_paths",
    "create_failed_cause_in",
];

/// The names `code` reaches through `document_words::`: the item after the path, or each item
/// of a `use` group (`document_words::{a, b}`).
fn document_words_names(code: &str) -> Vec<String> {
    let mut names = Vec::new();
    for (at, path) in code.match_indices("document_words::") {
        let rest = code[at + path.len()..].trim_start();
        let group = match rest.strip_prefix('{') {
            Some(inside) => &inside[..inside.find('}').unwrap_or(inside.len())],
            None => rest,
        };
        for item in group.split(',') {
            let name: String = item
                .trim()
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() {
                names.push(name);
            }
            if !rest.starts_with('{') {
                break;
            }
        }
    }
    names
}

/// The bare forms `code` defines (`fn io_text_in(`), or the `SystemWords` choice between a
/// bare and a marked form.
fn bare_forms_defined(code: &str) -> Vec<String> {
    let mut found: Vec<String> = BARE_SYSTEM_TEXT
        .iter()
        .filter(|name| code.contains(&format!("fn {name}(")))
        .map(|name| (*name).to_owned())
        .collect();
    if code.contains("SystemWords") {
        found.push("SystemWords".to_owned());
    }
    found
}

/// `ux.md` 1 and 13.1 (packages UXR-L3 and UXR-FIN): a product text that holds the system's text
/// shows it after the operating system's raw marker
/// (`hbs_workspace::document_words::system_text_in`). No bare form is left: no product file
/// reaches one through `document_words::`, and `document_words.rs` defines none, nor a choice
/// between a bare and a marked form (the hand list of views that still showed the bare text is
/// gone since UXR-FIN).
/// Catches: `io_text_in` called again in `hbstudio`'s notices (as UXR-WORK's
/// `assembly_work.rs` did), `hbs_workspace`'s own causes, a view or the explorer; a bare form
/// put back into `document_words.rs`, or `SystemWords` with it.
#[test]
fn the_systems_text_is_never_bare() {
    let mut found = Vec::new();
    for name in every_crate() {
        for (file, source) in sources(&name) {
            let code = code_only(&source);
            for item in document_words_names(&code) {
                if BARE_SYSTEM_TEXT.contains(&item.as_str()) {
                    found.push(format!("{name}/src/{file}: {item}"));
                }
            }
            if name == "hbs_workspace" && file == "document_words.rs" {
                for item in bare_forms_defined(&code) {
                    found.push(format!("{name}/src/{file}: defines {item}"));
                }
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
    assert_eq!(
        document_words_names(
            "use x::document_words::{io_text_in, system_text_in};\nlet a = crate::document_words::save_cause_text_in(l, e);"
        ),
        ["io_text_in", "system_text_in", "save_cause_text_in"]
    );
    assert_eq!(
        bare_forms_defined("pub fn io_text_in(l: L) {}\npub type SystemWords = fn();"),
        ["io_text_in", "SystemWords"]
    );
    assert!(bare_forms_defined("pub fn system_text_in(l: L) {}").is_empty());
}

/// The crates of the screen side (`ux.md` 13.4, package UXR-L2): the models, the views, the
/// kit, the shell and the app.
fn screen_side(name: &str) -> bool {
    name.starts_with("hbs_view_")
        || [
            "hbs_ui",
            "hbs_shell",
            "hbstudio",
            "hbs_runs",
            "hbs_station",
            "hbs_workspace",
            "hbs_assist",
        ]
        .contains(&name)
}

/// The English sentence in a Korean text: two ASCII words of two letters or more with one space
/// between them, outside backticked spans, `{…}` arguments and the text after a raw marker.
fn english_sentence(korean: &str) -> Option<String> {
    let mut plain = String::new();
    let mut in_tick = false;
    let mut depth = 0usize;
    for c in korean.chars() {
        match c {
            '`' => {
                in_tick = !in_tick;
                plain.push(' ');
            }
            '{' if !in_tick => depth += 1,
            '}' if !in_tick && depth > 0 => {
                depth -= 1;
                plain.push(' ');
            }
            _ if in_tick || depth > 0 => {}
            _ => plain.push(c),
        }
    }
    let plain = plain.split("원문").next().unwrap_or("").to_owned();
    let words: Vec<&str> = plain.split(' ').collect();
    words.windows(2).find_map(|pair| {
        let word = |text: &str| text.len() >= 2 && text.bytes().all(|b| b.is_ascii_alphabetic());
        let found = format!("{} {}", pair[0], pair[1]);
        (word(pair[0]) && word(pair[1]) && !ENGLISH_NAMES.contains(&found.as_str()))
            .then_some(found)
    })
}

/// The proper names and spellings of two words that a Korean text may hold as they are
/// (`ux.md` 13.1: proper names, keywords and the command line's commands are one form in both
/// languages): the protocol name, the script's `on fail` line, `hbs <command>`, the debugger's
/// steps that `ux.md` 3 writes alike in both languages, and the themes' names.
const ENGLISH_NAMES: &[&str] = &[
    "Modbus TCP",
    "Step Over",
    "Step In",
    "Step Out",
    "One Dark",
    "One Light",
    "on fail",
    "fail stop",
    "fail continue",
    "hbs run",
    "hbs check",
    "hbs plan",
    "hbs fmt",
    "hbs export",
    "hbs convert",
    "hbs engine",
    "hbs pack",
    "hbs probe",
    "hbs safe",
    "hbs permit",
    "pack test",
    "pack enable",
    "pack dev",
    "pack digest",
    "pack install",
    "pack disable",
    "pack list",
    "permit list",
];

/// Literals that hold both languages by their contract: the line `hbs-sim.exe` writes to its
/// standard error when its transport broke (`hbs_sim.md` 24), which has no language selection.
const BOTH_LANGUAGES: &[(&str, &str)] = &[(
    "hbs_simhost/src/lib.rs",
    "The transport broke while serving · 서빙 중에 전송이 끊김",
)];

/// ACC-7.23 (the source side) and ACC-7.27: a Korean literal of product code holds no English
/// sentence, and is written by the rules of `ux.md` 13.3. Every crate is read but the ones
/// `grammar::EXEMPT` names with its reason (package UXR-L2 widened it from the crates of UXR-L1
/// to the screen side and the rest; UXR-L3 took `hbs_assist` in, and took away the hand list of
/// the lines `fixtures/s2/errors/boot.messages` pinned with a particle after a value).
/// Catches: a Korean template that took the English sentence back (or kept an English clause, as
/// `ELF 형식이 아니다(바이트 52): the program header table …` did), a 합쇼체 ending (`…없습니다`,
/// `…디버깅합니다`), a particle fixed after a value (`{name}이`, `` `{key}`를 ``), and a
/// two-form particle (`이(가)`).
#[test]
fn the_korean_texts_hold_no_english_sentence_and_follow_the_grammar() {
    let mut faults = Vec::new();
    for name in grammar::checked_crates() {
        for (file, source) in sources(&name) {
            for literal in literals(&source) {
                if !hangul(&literal.text) {
                    continue;
                }
                let at = format!("{name}/src/{file}:{}", literal.line);
                let both = BOTH_LANGUAGES.iter().any(|(both_file, piece)| {
                    format!("{name}/src/{file}") == *both_file && literal.text.contains(piece)
                });
                if let Some(words) = english_sentence(&literal.text).filter(|_| !both) {
                    faults.push(format!("{at}: English `{words}` in {}", literal.text));
                }
                if let Some(ending) = grammar::formal_ending(&literal.text) {
                    faults.push(format!("{at}: 합쇼체 `{ending}` in {}", literal.text));
                }
                for two in ["이(가)", "을(를)", "은(는)", "과(와)", "(으)로", "(이)"] {
                    if literal.text.contains(two) {
                        faults.push(format!("{at}: two forms `{two}` in {}", literal.text));
                    }
                }
                if let Some(particle) = particle_after_value(&literal.text) {
                    faults.push(format!(
                        "{at}: particle `{particle}` after a value in {}",
                        literal.text
                    ));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A particle whose form depends on the last sound of the word before it, written right after a
/// value: after `}` (an argument) or after the closing backtick of a backticked span that holds
/// an argument (`` `{key}`를 ``). A backticked spelling written out (`` `always`는 ``) is no value:
/// its last sound is known. A particle is the listed form followed by no Hangul letter.
fn particle_after_value(text: &str) -> Option<String> {
    const PARTICLES: [&str; 18] = [
        "으로", "이다", "이고", "이며", "이면", "이라", "이나", "이든", "로", "이", "가", "을",
        "를", "은", "는", "과", "와", "다",
    ];
    let chars: Vec<char> = text.chars().collect();
    let mut tick_open = false;
    let mut tick_holds_value = false;
    for (index, c) in chars.iter().enumerate() {
        let closes_value = match c {
            '`' => {
                tick_open = !tick_open;
                if tick_open {
                    tick_holds_value = false;
                }
                !tick_open && tick_holds_value
            }
            '{' if tick_open => {
                tick_holds_value = true;
                false
            }
            '}' => !tick_open,
            _ => false,
        };
        if !closes_value {
            continue;
        }
        let after: String = chars[index + 1..].iter().collect();
        for particle in PARTICLES {
            if let Some(rest) = after.strip_prefix(particle) {
                let next_is_hangul = rest
                    .chars()
                    .next()
                    .is_some_and(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c));
                if !next_is_hangul {
                    return Some(particle.to_owned());
                }
            }
        }
    }
    None
}

/// The banned variants of glossary 7.2 (Korean) and 7.3 (English), as they would stand in a
/// literal.
const BANNED: &[&str] = &[
    "해시",
    "아니오",
    "좌측",
    "우측",
    "하단",
    "무인 허가",
    "장비 저장 폴더",
    "파서",
    "File finder",
    "Safe plan",
    "machine store",
    "Machine store",
];

/// ACC-7.26 on the side of these crates: no literal of their product code holds a banned
/// variant.
/// Catches: `해시` written again for a digest, `Safe plan` for the safety plan.
#[test]
fn no_banned_variant_stands_in_these_crates() {
    let mut faults = Vec::new();
    for name in PAIRED {
        for (file, source) in sources(name) {
            for literal in literals(&source) {
                for banned in BANNED {
                    if literal.text.contains(banned) {
                        faults.push(format!(
                            "{name}/src/{file}:{}: `{banned}` in {}",
                            literal.line, literal.text
                        ));
                    }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The raw markers of before the one form (`ux.md` 13.1: every form gathers into the marker of
/// the fixed vocabulary, `hbs_schema::language::RawSource`), as they would stand in a literal.
const OLD_MARKERS: &[&str] = &[
    "parser message",
    "Parser message",
    "OS message",
    "Engine detail",
    "Engine text",
    "Reader message",
    "Transport message",
    "Raw identity",
    "엔진 세부 원문",
    "TOML 해석기 원문",
    "파서 원문",
    "읽기 원문",
    "통신 원문",
    "신원 원문",
];

/// A marker word typed into a literal before its text, as a template would hold it: the marker
/// is then not read from the declaration (`RawSource::marked_in`, `LocalizedText::raw_marked`).
const TYPED_MARKERS: &[&str] = &["raw text:", "Raw text:", "원문:"];

/// The crates that read every marker from the declaration: every crate the source checks read
/// (`grammar::checked_crates`) but `hbs_schema`, which declares them. Package UXR-L2 began with
/// the screen side and the command line; UXR-L3 added `hbs_assist`, the product drivers, the
/// simulator host, the calc program, the PC store and `hbs_plan`; UXR-FIN the transport, which
/// wrote the marker words out before it depended on `hbs_schema` (the hand list of crates that
/// write them out is gone). The crates of the named limit (`grammar::EXEMPT`) are not read.
fn reads_markers(name: &str) -> bool {
    name != "hbs_schema"
        && grammar::checked_crates()
            .iter()
            .any(|checked| checked == name)
}

/// ACC-7.26 and `ux.md` 13.1: on the screen and the command line the raw marker has one form,
/// read from the declaration. No literal of the product code of any crate holds an old marker
/// form, and no literal of the crates that read the markers types a marker word before its text.
/// Catches: `OS message` or `Engine detail` written again, `통신 원문` back in `hbs_assist`, a
/// marker typed into a template (`"… · 운영체제 원문: {detail}"` in a driver, `Parser raw text:`
/// in `hbs_driver_std`'s TOML refusal, `원문: {text}` back in `hbs_transport`'s `os_part`)
/// instead of `RawSource::marked_in`.
#[test]
fn no_old_raw_marker_stands_in_product_code() {
    let mut faults = Vec::new();
    for name in every_crate() {
        let typed: &[&str] = if reads_markers(&name) {
            TYPED_MARKERS
        } else {
            &[]
        };
        for (file, source) in sources(&name) {
            for literal in literals(&source) {
                for old in OLD_MARKERS.iter().chain(typed) {
                    if literal.text.contains(old) {
                        faults.push(format!(
                            "{name}/src/{file}:{}: `{old}` in {}",
                            literal.line, literal.text
                        ));
                    }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The checks above see what they claim to see: each finds its fault in a hand-made line.
/// Catches: a check that passes because it reads nothing.
#[test]
fn each_check_finds_its_fault_in_a_hand_made_line() {
    let source = "fn f() {\n    // \"주석 the comment\"\n    g(\"키가 없다: `{key}`\", 'a');\n    h(r#\"the quoted \"raw\" text\"#);\n    i(\"{name}이 없다\");\n}\n#[cfg(test)]\nmod tests {\n    fn t() { u(\"시험 the test\"); }\n}\n";
    let shown: Vec<String> = literals(&without_tests(source))
        .into_iter()
        .map(|literal| format!("{}:{}", literal.line, literal.text))
        .collect();
    assert_eq!(
        shown,
        [
            "3:키가 없다: `{key}`",
            "4:the quoted \"raw\" text",
            "5:{name}이 없다"
        ]
    );
    assert_eq!(english_sentence("키가 없다: `{key}`"), None);
    assert_eq!(
        english_sentence("ELF 형식이 아니다: the program header"),
        Some("the program".to_owned())
    );
    assert_eq!(
        english_sentence("읽지 못했다 · 운영체제 원문: access is denied"),
        None
    );
    assert_eq!(particle_after_value("{name}이 없다"), Some("이".to_owned()));
    assert_eq!(
        particle_after_value("`{key}`를 쓴다"),
        Some("를".to_owned())
    );
    assert_eq!(particle_after_value("{n}개를 쓴다"), None);
    assert_eq!(particle_after_value("{path}에 없다"), None);
    assert_eq!(particle_after_value("`always`는 창 안에만 쓴다"), None);
    assert_eq!(
        code_only("a(\"translation: None\"); // ::same(\nb"),
        "a( );  \nb"
    );
    let made = "fn f() -> Diagnostic {\n    Diagnostic { message }\n}\nfn g() {\n    hbs_schema::Diagnostic {\n        translation: None,\n    };\n    LinkEvent::Diagnostic { bytes };\n    RefusedDiagnostic { x };\n    d.translation = t;\n    translations(x);\n    Diagnostic::paired(a);\n}\n";
    let imported = format!("use hbs_schema::{{Diagnostic, Severity}};\n{made}");
    assert_eq!(findings_by_fields(&imported), [3, 6, 7, 11]);
    // Without the import an unqualified `Diagnostic {` is another type's (an enum variant).
    let variant = "enum LinkEvent {\n    Diagnostic { bytes: Vec<u8> },\n}\n";
    assert!(findings_by_fields(variant).is_empty());
}
