//! Every Korean text of the bench session and of the PC store host has its English (FX-CLI
//! request 4). Most of those words are said only when a bench is open and a worker, the store or
//! the system fails, which no test of this build can cause on purpose (a worker that does not
//! end, a counter exhausted, a store write that fails while a device is locked); the process
//! tests in `bench_session` and the tests in `machine` reach the rest. So the sources themselves
//! are held: a string literal with a Hangul letter, outside a comment, is the second of a pair
//! whose first is a literal without one (`human_text!`, `console_format!`, `label`,
//! `human_format!`). The slip it catches: a Korean-only literal written again in these files,
//! which a console with `--lang en` would show.

/// The files of the brief (FX-CLI2 goal 3) and `monitor.rs` (the bench monitor's projection,
/// which FX-SIMMON moved out of `bench/` to share it with a simulation run's), as compiled.
const FILES: [(&str, &str); 10] = [
    (
        "bench/interactive.rs",
        include_str!("../../src/bench/interactive.rs"),
    ),
    ("bench/manual.rs", include_str!("../../src/bench/manual.rs")),
    (
        "bench/manual_scope.rs",
        include_str!("../../src/bench/manual_scope.rs"),
    ),
    (
        "bench/observation.rs",
        include_str!("../../src/bench/observation.rs"),
    ),
    (
        "bench/selection.rs",
        include_str!("../../src/bench/selection.rs"),
    ),
    (
        "bench/service.rs",
        include_str!("../../src/bench/service.rs"),
    ),
    (
        "bench/drive/live.rs",
        include_str!("../../src/bench/drive/live.rs"),
    ),
    (
        "bench/drive/commands.rs",
        include_str!("../../src/bench/drive/commands.rs"),
    ),
    ("monitor.rs", include_str!("../../src/monitor.rs")),
    ("machine.rs", include_str!("../../src/machine.rs")),
];

fn hangul(text: &str) -> bool {
    text.chars().any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c))
}

/// One string literal: its line, its text between the quotes, and the source between the end
/// of the literal before it and its own start.
struct Literal<'a> {
    line: usize,
    text: &'a str,
    before: &'a str,
}

/// The string literals of `source` outside line comments (these files have no block comment and
/// no raw string). A character literal is skipped, so a quote in one does not open a string.
fn literals(source: &str) -> Vec<Literal<'_>> {
    let bytes = source.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    let mut previous_end = 0;
    while at < bytes.len() {
        if source[at..].starts_with("//") {
            at = source[at..].find('\n').map_or(bytes.len(), |end| at + end);
            continue;
        }
        match bytes[at] {
            b'"' => {
                let start = at + 1;
                let mut end = start;
                while bytes[end] != b'"' {
                    end += if bytes[end] == b'\\' { 2 } else { 1 };
                }
                found.push(Literal {
                    line: source[..at].matches('\n').count() + 1,
                    text: &source[start..end],
                    before: &source[previous_end..at],
                });
                previous_end = end + 1;
                at = end + 1;
            }
            b'\'' if bytes.get(at + 1) == Some(&b'\\') && bytes.get(at + 3) == Some(&b'\'') => {
                at += 4;
            }
            b'\'' if bytes.get(at + 2) == Some(&b'\'') => at += 3,
            _ => at += 1,
        }
    }
    found
}

#[test]
fn every_korean_text_of_the_bench_session_is_the_second_of_a_pair() {
    let mut lonely = Vec::new();
    for (file, source) in FILES {
        let found = literals(source);
        assert!(!found.is_empty(), "{file}: no literal read");
        for (index, literal) in found.iter().enumerate() {
            if !hangul(literal.text) {
                continue;
            }
            let paired = index
                .checked_sub(1)
                .map(|before| &found[before])
                .is_some_and(|english| {
                    !english.text.is_empty()
                        && !hangul(english.text)
                        && literal.before.trim() == ","
                });
            if !paired {
                lonely.push(format!("{file}:{}: {}", literal.line, literal.text));
            }
        }
    }
    assert!(
        lonely.is_empty(),
        "Korean texts without English: {lonely:#?}"
    );
}

/// The scan itself: a lone Korean literal is found, a pair and a comment are not.
#[test]
fn the_scan_finds_a_lone_korean_literal_and_passes_a_pair() {
    let source =
        "// 주석 \"가\"\nerror(\"한국어\");\nhuman_text!(\"English\", \"영어\");\nlet q = '\"';\n";
    let found = literals(source);
    let texts: Vec<&str> = found.iter().map(|literal| literal.text).collect();
    assert_eq!(texts, ["한국어", "English", "영어"]);
    assert_eq!(found[2].before.trim(), ",");
    assert_eq!(found[0].line, 2);
}
