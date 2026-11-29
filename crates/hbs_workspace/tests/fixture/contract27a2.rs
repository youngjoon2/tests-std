//! The properties of the fixtures of contract 27 row a2 (`hbs_workspace.md` 27.24): each write
//! of `set_cases()` gives the bytes a plain model of the patch rules of `hbs_files.md` 21 and
//! the write rule of 27.20 gives, keeps what those rules keep, and the cases cover what S2-CG
//! plan 4.5 names; each case of `broken_cases()` is a broken text of `settings_cases()` and its
//! place and excerpt are what contract 23's excerpt rule gives at the parser's range. The
//! models are small and independent of the crate; they check the hand-written values, they do
//! not make them (the patch functions of `hbs_files` are not called).

use std::collections::HashSet;

use hbs_files::{TomlError, excerpt, parse_toml};
use hbs_schema::TreeKind;
use hbs_workspace::fixtures::{
    SETTINGS_DUPLICATE_KEY, SETTINGS_SYNTAX_ERROR, SetCase, SetChange, broken_cases, set_cases,
    settings_cases,
};
use hbs_workspace::{SETTING_KEYS, SettingKey, SettingValue, SettingsFile, THEME_MODE_WORDS};

const BOM: &[u8] = b"\xEF\xBB\xBF";

fn file_key(key: SettingKey) -> &'static str {
    SETTING_KEYS[key.index()].1
}

/// The value token a write puts in the file (`hbs_files.md` 21): a basic string with the
/// escapes of TOML's table for `\` and `"`, a decimal integer, or `true` / `false`. No case
/// holds a control character, whose escape the rule does not spell out.
fn token(value: &SettingValue) -> String {
    let text = |text: &str| {
        assert!(
            !text.chars().any(char::is_control),
            "a control character in {text:?}"
        );
        format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
    };
    match value {
        SettingValue::Language(l) => text(l.code()),
        SettingValue::Mode(mode) => match THEME_MODE_WORDS.iter().find(|(m, _)| m == mode) {
            Some((_, word)) => text(word),
            None => panic!("no word for {mode:?}"),
        },
        SettingValue::Depth(depth) => text(depth.word()),
        SettingValue::Px(px) => px.to_string(),
        SettingValue::Path(path) => text(path),
        SettingValue::Flag(flag) => flag.to_string(),
    }
}

/// One physical line: where it starts, where its content ends (before a CR LF or LF), and
/// where it ends (after its line break, or at the end of the bytes).
struct Line {
    start: usize,
    content_end: usize,
    end: usize,
}

fn lines(bytes: &[u8]) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut start = 0;
    while start < bytes.len() {
        match bytes[start..].iter().position(|&byte| byte == b'\n') {
            Some(at) => {
                let lf = start + at;
                let content_end = if lf > start && bytes[lf - 1] == b'\r' {
                    lf - 1
                } else {
                    lf
                };
                lines.push(Line {
                    start,
                    content_end,
                    end: lf + 1,
                });
                start = lf + 1;
            }
            None => {
                lines.push(Line {
                    start,
                    content_end: bytes.len(),
                    end: bytes.len(),
                });
                start = bytes.len();
            }
        }
    }
    lines
}

/// The line break of a document (`hbs_files.md` 21): that of its first line with one, LF when
/// no line has one.
fn document_line_break(bytes: &[u8]) -> &[u8] {
    lines(bytes)
        .iter()
        .find(|line| line.content_end < line.end)
        .map_or(b"\n", |line| &bytes[line.content_end..line.end])
}

/// The bytes after the write of `case` by the rules: a set of a key the root holds replaces
/// its value token; a set of a key it does not hold inserts the line break of the last line
/// and `key = token` at the end of that line's content, or, when the last line has no line
/// break, the document's line break first and none after the new line (rule (b)), or into an
/// empty document `key = token` and LF (rule (a)); a reset removes the key's line with its own
/// line break; a reset of a key the root does not hold changes nothing.
fn model(case: &SetCase) -> Vec<u8> {
    let before = case.before;
    let tree = match parse_toml(before) {
        Ok(tree) => tree,
        Err(error) => panic!("{}: the text before is no TOML: {error:?}", case.name),
    };
    let key = file_key(case.key);
    let entry = tree.root.get(key);
    let joined = |parts: &[&[u8]]| parts.concat();
    match (&case.change, entry) {
        (SetChange::Set(value), Some(entry)) => {
            let range = entry.value.range;
            joined(&[
                &before[..range.start],
                token(value).as_bytes(),
                &before[range.end..],
            ])
        }
        (SetChange::Set(value), None) => {
            let line = format!("{key} = {}", token(value));
            let all = lines(before);
            let Some(last) = all.last() else {
                // Rule (a): an empty document.
                return [line.as_bytes(), b"\n"].concat();
            };
            let own = &before[last.content_end..last.end];
            let ending = if own.is_empty() {
                // Rule (b): the last line has no line break.
                document_line_break(before)
            } else {
                own
            };
            assert!(
                ending == b"\n" || ending == b"\r\n",
                "{}: a line break is LF or CR LF",
                case.name
            );
            joined(&[
                &before[..last.content_end],
                ending,
                line.as_bytes(),
                &before[last.content_end..],
            ])
        }
        (SetChange::Reset, Some(entry)) => {
            let all = lines(before);
            let Some(line) = all.iter().find(|line| {
                line.start <= entry.key_range.start && entry.key_range.start < line.end
            }) else {
                panic!("{}: the key is on no line", case.name);
            };
            assert!(
                entry.value.range.end <= line.content_end,
                "{}: one line",
                case.name
            );
            assert!(
                line.content_end < line.end,
                "{}: the line has its own line break",
                case.name
            );
            assert!(
                !(line.start == 0 && before.starts_with(BOM)),
                "{}: the first line of a text with a byte order mark",
                case.name
            );
            joined(&[&before[..line.start], &before[line.end..]])
        }
        (SetChange::Reset, None) => before.to_vec(),
    }
}

fn text(bytes: &[u8]) -> &str {
    match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => panic!("not UTF-8: {error}"),
    }
}

/// Each case's bytes after are what the rules give for its bytes before.
#[test]
fn each_write_gives_the_bytes_of_the_patch_rules() {
    for case in set_cases() {
        assert_eq!(
            text(&model(&case)),
            text(case.after),
            "{}: the bytes after",
            case.name
        );
    }
}

/// After the write the file holds what the write asked for: the set value under its key, or
/// no key; every other root key keeps its value bytes.
#[test]
fn each_write_leaves_the_value_it_asked_for() {
    for case in set_cases() {
        let before = match parse_toml(case.before) {
            Ok(tree) => tree,
            Err(error) => panic!("{}: {error:?}", case.name),
        };
        let after = match parse_toml(case.after) {
            Ok(tree) => tree,
            Err(error) => panic!("{}: the bytes after are no TOML: {error:?}", case.name),
        };
        let key = file_key(case.key);
        match (&case.change, after.root.get(key)) {
            (SetChange::Set(value), Some(entry)) => {
                let written = match (&entry.value.kind, value) {
                    (TreeKind::Text(word), SettingValue::Language(l)) => word == l.code(),
                    (TreeKind::Integer(n), SettingValue::Px(px)) => *n == i128::from(*px),
                    (TreeKind::Text(word), SettingValue::Mode(mode)) => {
                        THEME_MODE_WORDS.iter().any(|(m, w)| m == mode && w == word)
                    }
                    (TreeKind::Text(path), SettingValue::Path(expected)) => **path == **expected,
                    (TreeKind::Bool(flag), SettingValue::Flag(expected)) => flag == expected,
                    _ => false,
                };
                assert!(written, "{}: {:?} is not {value:?}", case.name, entry.value);
            }
            (SetChange::Reset, None) => {}
            (change, entry) => panic!("{}: {change:?} left {entry:?}", case.name),
        }
        for other in before.root.entries.iter().filter(|entry| entry.key != key) {
            let Some(kept) = after.root.get(&other.key) else {
                panic!("{}: {} went", case.name, other.key);
            };
            assert_eq!(
                &case.after[kept.value.range.start..kept.value.range.end],
                &case.before[other.value.range.start..other.value.range.end],
                "{}: {}",
                case.name,
                other.key
            );
        }
    }
}

/// The cases cover what S2-CG plan 4.5 names: the value token, where a new line goes, the
/// file's line break (CRLF, and the last line's in a mixed file), whole-line removal, string
/// escapes; CRLF and no final line break for sets and resets; a byte order mark; comments, an
/// unknown key and an invalid value that keep their bytes; each kind of setting; a reset with
/// nothing to remove; and rules (a) and (b) of `hbs_files.md` 21 (the contract change of
/// package S2-G3b). The names are unique.
#[test]
fn the_write_cases_cover_the_rules() {
    let cases = set_cases();
    let names: HashSet<&str> = cases.iter().map(|case| case.name).collect();
    assert_eq!(names.len(), cases.len());
    let holds = |case: &SetCase| {
        parse_toml(case.before)
            .ok()
            .is_some_and(|tree| tree.root.get(file_key(case.key)).is_some())
    };
    let any = |what: &str, test: &dyn Fn(&SetCase) -> bool| {
        assert!(cases.iter().any(test), "no case: {what}");
    };
    let is_set = |case: &SetCase| matches!(case.change, SetChange::Set(_));
    let is_reset = |case: &SetCase| case.change == SetChange::Reset;
    let crlf = |case: &SetCase| case.before.windows(2).any(|pair| pair == b"\r\n");
    let no_final = |case: &SetCase| !case.before.ends_with(b"\n");
    any("rule (a): an insert into an empty file", &|c| {
        is_set(c) && c.before.is_empty()
    });
    any(
        "rule (b): an insert after a last line without a line break",
        &|c| is_set(c) && !holds(c) && !c.before.is_empty() && no_final(c) && !crlf(c),
    );
    any("rule (b) in a CR LF document", &|c| {
        is_set(c) && !holds(c) && !c.before.is_empty() && no_final(c) && crlf(c)
    });
    any("set of a key the file holds", &|c| is_set(c) && holds(c));
    any("set of a key the file does not hold", &|c| {
        is_set(c) && !holds(c)
    });
    any("reset of a key the file holds", &|c| {
        is_reset(c) && holds(c)
    });
    any("reset with nothing to remove", &|c| {
        is_reset(c) && !holds(c)
    });
    any("insert with CRLF", &|c| is_set(c) && !holds(c) && crlf(c));
    any("reset with CRLF", &|c| is_reset(c) && holds(c) && crlf(c));
    any("set without a final line break", &|c| {
        is_set(c) && no_final(c)
    });
    any("reset without a final line break", &|c| {
        is_reset(c) && no_final(c)
    });
    any("a byte order mark", &|c| {
        c.before.starts_with(BOM) && c.after.starts_with(BOM)
    });
    any("a mixed file", &|c| {
        crlf(c)
            && c.before
                .windows(2)
                .any(|pair| pair[1] == b'\n' && pair[0] != b'\r')
    });
    any("escapes", &|c| text(c.after).contains(r"\\"));
    any("a path with Hangul and a space", &|c| {
        matches!(&c.change, SetChange::Set(SettingValue::Path(path))
            if path.contains(' ') && path.chars().any(|ch| ('가'..='힣').contains(&ch)))
    });
    any("a comment kept", &|c| {
        text(c.after).contains('#') && is_set(c)
    });
    any("a comment removed with its line", &|c| {
        is_reset(c) && text(c.before).matches('#').count() > text(c.after).matches('#').count()
    });
    any("an unknown key kept", &|c| {
        text(c.after).contains("buffer_font_size = 14")
    });
    any("an invalid value kept", &|c| {
        text(c.after).contains("\"sepia\"")
    });
    any("an invalid value replaced", &|c| {
        text(c.before).contains("theme_mode = 1") && !text(c.after).contains("theme_mode = 1")
    });
    any("a path setting", &|c| c.key.is_path());
    any("the mode", &|c| c.key == SettingKey::ThemeMode);
    any("a font size", &|c| c.key == SettingKey::UiFontSize);
    let flag = |c: &SetCase| c.key == SettingKey::AgentOperationsWithoutApproval;
    any("setting 11 turned on over false", &|c| {
        flag(c) && c.change == SetChange::Set(SettingValue::Flag(true)) && holds(c)
    });
    any("setting 11 turned off", &|c| {
        flag(c) && c.change == SetChange::Set(SettingValue::Flag(false))
    });
    any("setting 11 over the text \"true\"", &|c| {
        flag(c) && text(c.before).contains("= \"true\"") && !text(c.after).contains('"')
    });
    any("setting 11 inserted", &|c| {
        flag(c) && is_set(c) && !holds(c)
    });
    any("setting 11 reset", &|c| flag(c) && is_reset(c) && holds(c));
}

/// A write keeps the kind of every line break it does not remove: a CRLF text has no bare LF
/// after it, and the byte order mark stays where it was. An empty file has no line break to
/// keep: the one line written into it ends with LF (rule (a)).
#[test]
fn each_write_keeps_the_line_breaks_and_the_byte_order_mark() {
    for case in set_cases() {
        let bare_lf = |bytes: &[u8]| {
            bytes
                .iter()
                .enumerate()
                .any(|(at, &byte)| byte == b'\n' && (at == 0 || bytes[at - 1] != b'\r'))
        };
        if case.before.is_empty() {
            assert!(
                case.after.ends_with(b"\n") && !case.after.ends_with(b"\r\n"),
                "{}: one line with LF",
                case.name
            );
            continue;
        }
        let crlf = case.before.windows(2).any(|pair| pair == b"\r\n");
        if crlf && !bare_lf(case.before) {
            assert!(!bare_lf(case.after), "{}: a bare LF", case.name);
        }
        assert_eq!(
            case.before.starts_with(BOM),
            case.after.starts_with(BOM),
            "{}: the byte order mark",
            case.name
        );
        assert_eq!(
            case.before.ends_with(b"\n"),
            case.after.ends_with(b"\n"),
            "{}: the final line break",
            case.name
        );
    }
}

/// The broken cases are the two broken texts of `settings_cases()`, in its order.
#[test]
fn the_broken_cases_are_the_broken_settings_texts() {
    let broken: Vec<(&str, &[u8])> = settings_cases()
        .into_iter()
        .filter(|case| matches!(case.expected.file, SettingsFile::Broken(_)))
        .map(|case| (case.name, case.text))
        .collect();
    let cases: Vec<(&str, &[u8])> = broken_cases()
        .into_iter()
        .map(|case| (case.name, case.text))
        .collect();
    assert_eq!(cases, broken);
    assert_eq!(
        cases,
        [
            ("duplicate_key", SETTINGS_DUPLICATE_KEY),
            ("syntax_error", SETTINGS_SYNTAX_ERROR)
        ]
    );
}

/// Each broken case's place and excerpt are contract 23's at the start of the range the parser
/// gives, and the excerpt is the whole text of that line (the texts are short), with the
/// column inside it or just after it.
#[test]
fn each_broken_case_names_the_parsers_place() {
    for case in broken_cases() {
        let range = match parse_toml(case.text) {
            Err(TomlError::Syntax {
                range: Some(range), ..
            }) => range,
            other => panic!("{}: not a syntax error with a range: {other:?}", case.name),
        };
        let Some(found) = excerpt(case.text, range) else {
            panic!("{}: no excerpt at {range:?}", case.name);
        };
        assert_eq!(
            (found.line, found.column, found.text.as_str()),
            (case.line, case.column, case.excerpt),
            "{}",
            case.name
        );
        let Some(line) = text(case.text).lines().nth(case.line - 1) else {
            panic!("{}: no line {}", case.name, case.line);
        };
        assert_eq!(line, case.excerpt, "{}", case.name);
        assert!(
            case.column <= line.chars().count() + 1,
            "{}: the column is on the line",
            case.name
        );
    }
}
