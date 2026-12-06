//! Grammar, style and formats of product text over every crate (package UXR-L2, ADR 0070 B.5 and
//! B.8, `ux.md` 13.2 and 13.3, ACC-7.27 and ACC-7.28):
//!
//! - which crates the source checks read, and why the others are not read;
//! - the 합쇼체 endings a Korean text does not use (the Korean test in `mod.rs` asks here);
//! - an English template that takes a count says `1 <singular>`: with 1 put into its count, no
//!   `1 <plural>` stands;
//! - every system open window of the app is made by the kit's `hbs_ui::path_window::open_one`,
//!   which gives the window's confirm button its short words in the window's language.

use super::{code_only, every_crate, literals, sources};

/// The crates the source checks do not read, each with why. Every other crate under `crates` is
/// read, so a new crate is read until it is named here.
pub(super) const EXEMPT: &[(&str, &str)] = &[
    (
        "hbs_engine",
        "named limit (`ux.md` 13.1): the engine's prose is paired by the language package after \
         stage 3's engine packages",
    ),
    ("hbs_wire", "named limit (`ux.md` 13.1)"),
    ("hbs_rpc", "named limit (`ux.md` 13.1)"),
    ("hbs_link", "named limit (`ux.md` 13.1)"),
    ("hbs_adapter", "named limit (`ux.md` 13.1)"),
    ("hbs_record", "named limit (`ux.md` 13.1)"),
    ("hbs_run_store", "named limit (`ux.md` 13.1)"),
    (
        "hbs_testkit",
        "a dev dependency only: its words are a test's failure text, not the product's",
    ),
    (
        "hbs_gate",
        "the gate: its words are for the developer at the tree, not product text",
    ),
    (
        "hbs_control_mcp",
        "its fixed text goes to an AI agent and is English (`ux.md` 13.1, AST-17), no text for a \
         person",
    ),
];

/// The crates the source checks read: every crate but the exempt ones. Catches an exempt name
/// that no crate has any more (a renamed crate would else be read by no check).
pub(super) fn checked_crates() -> Vec<String> {
    let every = every_crate();
    for (name, _) in EXEMPT {
        assert!(every.iter().any(|c| c == name), "{name} is no crate");
    }
    every
        .into_iter()
        .filter(|name| !EXEMPT.iter().any(|(exempt, _)| exempt == name))
        .collect()
}

/// The 합쇼체 ending in `text`, if any (`ux.md` 13.3: it is not used): a syllable closed by ㅂ
/// before `니다` or `니까` (`…습니다`, `…입니다`, `…합니다`, `…됩니다`, `…습니까`), or `십시오`.
/// The 해요체 of a question or a request (`…할까요?`, `…누르세요`) is not one.
pub(super) fn formal_ending(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    for (index, c) in chars.iter().enumerate() {
        let closed_by_b = ('\u{AC00}'..='\u{D7A3}').contains(c) && (*c as u32 - 0xAC00) % 28 == 17;
        if closed_by_b
            && chars.get(index + 1) == Some(&'니')
            && matches!(chars.get(index + 2), Some('다' | '까'))
        {
            return Some(chars[index..index + 3].iter().collect());
        }
    }
    text.contains("십시오").then(|| "십시오".to_owned())
}

/// A word after a count that is a modifier, not the noun: the noun is the next word
/// (`{n} more files`).
const MODIFIERS: [&str; 5] = ["more", "other", "new", "hidden", "proposed"];

/// Words ending in `s` that follow a value and are no plural noun: verbs whose subject is the
/// value (`{key} belongs to`, `{range:?} does not`, `line {n} exceeds`, `{word} means`,
/// `DUT profile {p} names no procedure file`), and units written the same at 1 (`{n} ns`).
const NOT_PLURAL: &[&str] = &[
    "is",
    "has",
    "was",
    "does",
    "belongs",
    "exceeds",
    "means",
    "declares",
    "duplicates",
    "names",
    "lacks",
    "conflicts",
    "needs",
    "requires",
    "holds",
    "gives",
    "represents",
    "pairs",
    "forbids",
    "transports",
    "ns",
    "ms",
    "us",
];

/// English templates that keep a plural after a count that is never 1, each with why: the file
/// (from `crates`), a piece of the literal, the reason.
const PLURAL_KEPT: &[(&str, &str, &str)] = &[
    (
        "hbs_bench/src/descriptor/rsp.rs",
        "expected {low} to {high} items",
        "a range: the noun follows its upper end, plural in English also at `0 to 1`",
    ),
    (
        "hbs_cli/src/bench/mod.rs",
        "{label} bytes",
        "the value is the transfer's label (`sent`, a name), no count",
    ),
    (
        "hbs_cli/src/bench/mod.rs",
        "{label} identity differences",
        "the value is the transfer's label, no count",
    ),
    (
        "hbs_cli/src/bench/mod.rs",
        "{label} control lines",
        "the value is the transfer's label, no count",
    ),
    (
        "hbs_cli/src/diagnostic.rs",
        "the {valid_up_to} bytes before the first invalid one",
        "the message of an `unreachable!` defect, never shown",
    ),
    (
        "hbs_cli/src/load_text.rs",
        "profile roles use {count} types. Simulator limit is {TYPE_INPUTS_MAX}",
        "said only when the count is above the limit",
    ),
    (
        "hbs_cli/src/run.rs",
        "would be {units} characters long",
        "said only when the length is above the bound `RUN_FOLDER_UNITS_MAX`",
    ),
    (
        "hbs_plan/src/record_lines.rs",
        "writes at least {items} items at its highest rate",
        "said only when the count is above the attachment's line limit",
    ),
    (
        "hbs_plan/src/record_lines.rs",
        "writes at least {lines} record lines",
        "said only when the count is above the record's line limit",
    ),
    (
        "hbs_plan/src/message.rs",
        "This test lists {count} profiles on line {line}.",
        "said only of a test line that lists several profiles",
    ),
    (
        "hbs_simhost/src/session.rs",
        "names {count} channels; a simulated device has one",
        "said only when the count is not one",
    ),
    (
        "hbs_simhost/src/session.rs",
        "a refused {method} produced events",
        "the value is a method's name and `produced` its verb, no count",
    ),
    (
        "hbs_transport/src/words.rs",
        "{data_bits} data bits cannot take {stop} stop bits",
        "data bits are 5 to 8, never 1; `{stop} stop bits` says `1 stop bits` at 1, a fault this \
         check found when it learned the noun before the counted one (package UXR-FIN2) in a crate \
         outside that package's paths: reported to the lead",
    ),
    (
        "hbstudio/src/assembly_operate.rs",
        "The result exceeds the line bound ({bytes} bytes)",
        "a size above the line bound of many bytes",
    ),
    (
        "hbs_files/src/executable_pack/archive.rs",
        "{count} entries, limit {limit}",
        "the count is above the limit, which is at least 1",
    ),
];

/// One placeholder of a template: its name (before any `:`) and where its text ends.
struct Placeholder {
    name: String,
    end: usize,
}

/// The placeholders of a format string, without the escaped braces `{{` and `}}`.
fn placeholders(template: &str) -> Vec<Placeholder> {
    let bytes = template.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'{' if bytes.get(at + 1) == Some(&b'{') => at += 2,
            b'}' if bytes.get(at + 1) == Some(&b'}') => at += 2,
            b'{' => {
                let Some(close) = template[at..].find('}') else {
                    break;
                };
                let inside = &template[at + 1..at + close];
                let name = inside.split(':').next().unwrap_or("").trim().to_owned();
                found.push(Placeholder {
                    name,
                    end: at + close + 1,
                });
                at += close + 1;
            }
            _ => at += 1,
        }
    }
    found
}

/// A placeholder that names a limit or a constant of the code (`{limit}`, `{FIND_MATCHES_MAX}`):
/// a bound above 1, never a count of what is there.
fn names_a_bound(name: &str) -> bool {
    ["limit", "max", "most"]
        .iter()
        .any(|bound| name.contains(bound))
        || (name.bytes().any(|b| b.is_ascii_uppercase())
            && name
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'))
}

/// The noun (with a modifier before it, if any) that follows the placeholder ending at `end`:
/// ` more files` gives `more files`.
fn noun_after(template: &str, end: usize) -> Option<(Option<&str>, &str)> {
    let rest = template[end..].strip_prefix(' ')?;
    let word = |text: &str| -> usize {
        text.bytes()
            .take_while(|b| b.is_ascii_lowercase() || *b == b'-')
            .count()
    };
    let first = &rest[..word(rest)];
    if rest[first.len()..].starts_with('=') {
        return None;
    }
    if MODIFIERS.contains(&first) {
        let after = rest[first.len()..].strip_prefix(' ')?;
        let noun = &after[..word(after)];
        (!noun.is_empty()).then_some((Some(first), noun))
    } else if first.is_empty() {
        None
    } else {
        // A noun before the counted noun (`{left} test files`, package UXR-FIN2: the check took
        // only the first word, `test`, and so let `1 test files` pass): the counted noun is the
        // plural after it. A word of grammar before a plural is no such noun.
        let compound = (!plural(first)
            && !NOT_PLURAL.contains(&first)
            && !FUNCTION_WORDS.contains(&first))
        .then(|| rest[first.len()..].strip_prefix(' '))
        .flatten()
        .map(|after| (&after[..word(after)], after))
        .filter(|(second, after)| plural(second) && !after[second.len()..].starts_with('='));
        Some(match compound {
            Some((second, _)) => (Some(first), second),
            None => (None, first),
        })
    }
}

/// Words of grammar that can follow a value before a plural noun and are no noun of it
/// (`{n} of entries`, `{path} and files`).
const FUNCTION_WORDS: &[&str] = &[
    "a", "an", "and", "are", "as", "at", "be", "been", "by", "for", "from", "had", "have", "in",
    "into", "is", "no", "not", "of", "on", "or", "per", "than", "the", "to", "was", "were", "with",
];

/// A plural noun: an `s` at its end that is not `ss`, and not a listed verb or unit. A key
/// written before `=` (`needs={}`) is a word of the text, not a noun after a count (see
/// `noun_after`).
fn plural(noun: &str) -> bool {
    noun.len() > 2 && noun.ends_with('s') && !noun.ends_with("ss") && !NOT_PLURAL.contains(&noun)
}

/// The singulars a plural may come from: `entries` from `entry`, `addresses` from `address`,
/// `files` from `file`.
fn singulars(noun: &str) -> Vec<String> {
    let mut found = Vec::new();
    if let Some(stem) = noun.strip_suffix("ies") {
        found.push(format!("{stem}y"));
    }
    if let Some(stem) = noun.strip_suffix("es") {
        found.push(stem.to_owned());
    }
    if let Some(stem) = noun.strip_suffix('s') {
        found.push(stem.to_owned());
    }
    found
}

/// What `template` says with 1 in each count: the `1 <plural>` pieces (`1 files`, `1 more
/// lines`). A count is a placeholder followed by a plural noun; a bound (`{limit}`) is no count,
/// nor is a size compared with a bound of the same noun (`{size} bytes, limit {limit} bytes`).
fn plural_after_one(template: &str) -> Vec<String> {
    let found = placeholders(template);
    let bound_nouns: Vec<&str> = found
        .iter()
        .filter(|p| names_a_bound(&p.name))
        .filter_map(|p| noun_after(template, p.end).map(|(_, noun)| noun))
        .collect();
    found
        .iter()
        .filter(|p| !names_a_bound(&p.name))
        .filter_map(|p| noun_after(template, p.end))
        .filter(|(_, noun)| plural(noun) && !bound_nouns.contains(noun))
        .map(|(modifier, noun)| match modifier {
            Some(modifier) => format!("1 {modifier} {noun}"),
            None => format!("1 {noun}"),
        })
        .collect()
}

/// Whether one of `texts` (the literals of the template's file) is the singular of the
/// `1 <plural>` piece: the singular noun alone (as `english_noun(n, "file", "files")` takes
/// it), or `1 <singular>` in a literal (as `"1 more line"` says it).
fn singular_written(texts: &[String], one_plural: &str) -> bool {
    let (head, noun) = one_plural.rsplit_once(' ').unwrap_or(("1", one_plural));
    singulars(noun).iter().any(|singular| {
        let phrase = format!("{head} {singular}");
        texts.iter().any(|text| {
            text == singular
                || text.match_indices(&phrase).any(|(at, _)| {
                    !text[at + phrase.len()..].starts_with(|c: char| c.is_ascii_alphabetic())
                })
        })
    })
}

/// ACC-7.27 (`ux.md` 13.3): no English template of product code says `1 <plural>` when 1 is put
/// into its count. A template whose file also writes the singular (`"1 more line"`, or the
/// noun pair of `hbs_ui::english_noun`) chooses by the count; the rest are in `PLURAL_KEPT` with
/// why.
/// Catches: `{n} entries` put back in the explorer's suite row (`1 entries`), `{} types ·
/// {} drivers` in the pack manager, `{n} records marked` in the results history, and a noun
/// before the counted one, `{left} test files not searched` put back in the 「찾기」 panel.
#[test]
fn the_english_templates_say_one_in_the_singular() {
    let mut faults = Vec::new();
    let mut kept_used = vec![false; PLURAL_KEPT.len()];
    for name in checked_crates() {
        for (file, source) in sources(&name) {
            let shown = format!("{name}/src/{file}");
            let texts: Vec<String> = literals(&source).into_iter().map(|l| l.text).collect();
            for literal in literals(&source) {
                if super::hangul(&literal.text) || !literal.text.contains('{') {
                    continue;
                }
                for one in plural_after_one(&literal.text) {
                    if singular_written(&texts, &one) {
                        continue;
                    }
                    let kept = PLURAL_KEPT.iter().position(|(kept_file, piece, _)| {
                        *kept_file == shown && literal.text.contains(piece)
                    });
                    match kept {
                        Some(index) => kept_used[index] = true,
                        None => faults.push(format!(
                            "{shown}:{}: `{one}` from {}",
                            literal.line, literal.text
                        )),
                    }
                }
            }
        }
    }
    for (used, (file, piece, _)) in kept_used.iter().zip(PLURAL_KEPT) {
        if !used {
            faults.push(format!("{file}: `{piece}` is kept but no longer written"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// ACC-7.28 (ADR 0070 B.5, `ux.md` 13.2): every system open window of the app's product code is
/// made by `hbs_ui::path_window::open_one`, so it gets the short words of its confirm button
/// in the window's language; no product code makes `PathPromptOptions` by hand.
/// Catches: a `PathPromptOptions { …, prompt: None }` put back in `hbstudio`'s
/// `assembly_run.rs`, or a window that asks with a sentence of its own.
#[test]
fn every_open_window_is_made_by_the_kit() {
    let mut faults = Vec::new();
    let mut windows = 0;
    for name in checked_crates() {
        for (file, source) in sources(&name) {
            let shown = format!("{name}/src/{file}");
            let code = code_only(&source);
            if shown != "hbs_ui/src/path_window.rs" && code.contains("PathPromptOptions") {
                faults.push(format!("{shown}: makes PathPromptOptions"));
            }
            for (at, call) in code.match_indices("prompt_for_paths(") {
                windows += 1;
                let argument = code[at + call.len()..].trim_start();
                if !argument.starts_with("hbs_ui::path_window::open_one(") {
                    faults.push(format!("{shown}: a path window not made by open_one"));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    // The open windows of the app: the folder and file opening, the image file of the run
    // settings, the test file import, the welcome's folder, the pack manager's [Browse…].
    assert_eq!(
        windows, 5,
        "the open windows of the app changed: look at each"
    );
}

/// The checks of this module see what they claim to see, on hand-made lines.
/// Catches: a detector that passes because it reads nothing (a plural not found, a bound read
/// as a count, a 해요체 question read as 합쇼체).
#[test]
fn the_grammar_checks_find_their_faults_in_hand_made_lines() {
    assert_eq!(plural_after_one("{n} entries"), ["1 entries"]);
    assert_eq!(
        plural_after_one("{} more files (in the list)"),
        ["1 more files"]
    );
    assert_eq!(plural_after_one("{n} {noun}"), Vec::<String>::new());
    // A noun before the counted one (package UXR-FIN2), and a word of grammar that is none.
    assert_eq!(
        plural_after_one("{left} test files not searched"),
        ["1 test files"]
    );
    assert_eq!(plural_after_one("{n} of entries"), Vec::<String>::new());
    assert!(singular_written(
        &["1 test file".to_owned()],
        "1 test files"
    ));
    assert_eq!(
        plural_after_one("Too large: {size} bytes, limit {limit} bytes"),
        Vec::<String>::new()
    );
    assert_eq!(
        plural_after_one("More than {FIND_MATCHES_MAX} matches"),
        Vec::<String>::new()
    );
    assert_eq!(
        plural_after_one("{key} belongs to {x}"),
        Vec::<String>::new()
    );
    assert_eq!(
        plural_after_one("{n} ns · {{literal}} files"),
        Vec::<String>::new()
    );
    assert_eq!(
        plural_after_one("type={} needs={} feeds={}"),
        Vec::<String>::new()
    );
    let texts = ["1 more line".to_owned(), "{more} more lines".to_owned()];
    assert!(singular_written(&texts, "1 more lines"));
    assert!(singular_written(&["entry".to_owned()], "1 entries"));
    assert!(!singular_written(&["1 filesystem".to_owned()], "1 files"));
    assert_eq!(
        formal_ending("문서가 열려 있지 않습니다"),
        Some("습니다".to_owned())
    );
    assert_eq!(
        formal_ending("벤치 테스트를 디버깅합니다."),
        Some("합니다".to_owned())
    );
    assert_eq!(formal_ending("변경 내용을 저장할까요?"), None);
    assert_eq!(formal_ending("키를 누르세요"), None);
    assert_eq!(formal_ending("문서가 열려 있지 않음"), None);
}
