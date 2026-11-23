//! The properties of the hand-made fixtures of contract 45 (TS-3, TS-8): each byte document
//! has the bytes its name and comment promise, the two expected open errors match the bytes,
//! and the edit cases agree with a plain model of their rules. The models here are small and
//! independent of the crate; they check the hand-written values, they do not make them.
//!
//! `contract27` holds the same for the fixtures of contract 27 row a, `contract27a2` for row
//! a2, `contract27b` for row b.

mod contract27;
mod contract27a2;
mod contract27b;
mod projection;

use std::collections::HashSet;
use std::path::{Component, Path};

use hbs_text::fixtures::document_lf;
use hbs_text::{ByteRange, LineEnding};
use hbs_workspace::fixtures::{
    DOC_CRLF_BOM, DOC_LF, DOC_MIXED_NO_FINAL_NEWLINE, DOC_ODDITIES, EditCase, FILE_NAMES, NOT_UTF8,
    NOT_UTF8_ERROR, OVER_LIMIT_ERROR, doc_at_limit, doc_over_limit, edit_cases, snapshot_lf,
};
use hbs_workspace::{ChangeSpan, DOCUMENT_MAX_BYTES, OpenError};

const BOM: &[u8] = b"\xEF\xBB\xBF";

/// The line endings of `bytes` in order: `"\r\n"`, `"\n"`, or `""` for a last line without
/// one. A carriage return without a line feed is content.
fn endings(bytes: &[u8]) -> Vec<&'static str> {
    let mut endings = Vec::new();
    let mut rest = bytes;
    while !rest.is_empty() {
        match rest.iter().position(|&byte| byte == b'\n') {
            Some(at) => {
                endings.push(if at > 0 && rest[at - 1] == b'\r' {
                    "\r\n"
                } else {
                    "\n"
                });
                rest = &rest[at + 1..];
            }
            None => {
                endings.push("");
                rest = &[];
            }
        }
    }
    endings
}

fn lines(bytes: &[u8]) -> Vec<&str> {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.split('\n').collect(),
        Err(error) => panic!("not UTF-8: {error}"),
    }
}

#[test]
fn doc_lf_has_lf_endings_only_and_a_final_newline() {
    assert_eq!(DOC_LF.len(), 116);
    assert!(!DOC_LF.starts_with(BOM));
    assert!(!DOC_LF.contains(&b'\r'));
    assert_eq!(endings(DOC_LF), ["\n"; 6]);
    assert!(lines(DOC_LF)[2].contains("전원"));
}

#[test]
fn doc_crlf_bom_starts_with_a_bom_and_ends_every_line_with_crlf() {
    assert_eq!(DOC_CRLF_BOM.len(), 69);
    assert!(DOC_CRLF_BOM.starts_with(BOM));
    assert_eq!(endings(DOC_CRLF_BOM), ["\r\n"; 5]);
    let carriage_returns = DOC_CRLF_BOM.iter().filter(|&&byte| byte == b'\r').count();
    assert_eq!(carriage_returns, 5, "a carriage return outside CRLF");
    assert_eq!(lines(DOC_CRLF_BOM)[1], "\r");
}

#[test]
fn doc_mixed_mixes_endings_and_has_no_final_newline() {
    assert_eq!(DOC_MIXED_NO_FINAL_NEWLINE.len(), 97);
    assert!(!DOC_MIXED_NO_FINAL_NEWLINE.starts_with(BOM));
    assert_eq!(
        endings(DOC_MIXED_NO_FINAL_NEWLINE),
        ["\r\n", "\n", "\n", "\r\n", ""]
    );
    assert!(!DOC_MIXED_NO_FINAL_NEWLINE.ends_with(b"\n"));
    assert!(!DOC_MIXED_NO_FINAL_NEWLINE.ends_with(b"\r"));
}

#[test]
fn doc_oddities_holds_the_list_of_ts3() {
    assert_eq!(DOC_ODDITIES.len(), 305);
    assert!(!DOC_ODDITIES.starts_with(BOM));
    assert_eq!(endings(DOC_ODDITIES), ["\n"; 12]);
    let lines = lines(DOC_ODDITIES);
    let text = std::str::from_utf8(DOC_ODDITIES).unwrap();
    // A comment line with a Hangul title.
    assert!(lines[0].starts_with("# 한글 제목"));
    // A line that starts with a tab.
    assert!(lines.iter().any(|line| line.starts_with('\t')));
    // A full-width space and the four curly quotes.
    for oddity in ['\u{3000}', '\u{201c}', '\u{201d}', '\u{2018}', '\u{2019}'] {
        assert!(text.contains(oddity), "{oddity:?}");
    }
    // Merge-conflict marks at line starts, in their order.
    let marks: Vec<usize> = ["<<<<<<< ", "=======", ">>>>>>> "]
        .iter()
        .map(|mark| {
            lines
                .iter()
                .position(|line| line.starts_with(mark))
                .unwrap()
        })
        .collect();
    assert!(marks[0] < marks[1] && marks[1] < marks[2], "{marks:?}");
    // A comment after a statement.
    assert!(
        lines
            .iter()
            .any(|line| line.trim_start().starts_with("main.on") && line.contains(" # "))
    );
    // A broken line: a quote that is never closed.
    assert!(lines.iter().any(|line| line.matches('"').count() % 2 == 1));
}

#[test]
fn not_utf8_fails_at_the_offset_written_by_hand() {
    let error = std::str::from_utf8(NOT_UTF8).unwrap_err();
    assert_eq!(
        OpenError::InvalidUtf8 {
            valid_up_to: error.valid_up_to(),
            error_len: error.error_len(),
        },
        NOT_UTF8_ERROR
    );
    assert_eq!(&NOT_UTF8[..23], b"uses supply main\n\ntest ");
}

#[test]
fn the_limit_documents_are_at_and_one_byte_over_the_limit() {
    let at_limit = doc_at_limit();
    let over_limit = doc_over_limit();
    assert_eq!(at_limit.len(), 2_097_152);
    assert_eq!(over_limit.len(), 2_097_153);
    assert_eq!(at_limit.len() as u64, DOCUMENT_MAX_BYTES);
    assert!(std::str::from_utf8(&at_limit).is_ok());
    assert!(std::str::from_utf8(&over_limit).is_ok());
    assert!(over_limit.starts_with(&at_limit));
    assert_eq!(
        OVER_LIMIT_ERROR,
        OpenError::TooLarge {
            bytes: over_limit.len() as u64,
            limit: DOCUMENT_MAX_BYTES,
        }
    );
}

/// The patches applied by plain byte replacement, the plain model of `hbs_text.md` 4.2.
fn spliced(case: &EditCase) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut at = 0;
    for &(start, end, text) in case.patches {
        bytes.extend_from_slice(&case.initial[at..start]);
        bytes.extend_from_slice(text.as_bytes());
        at = end;
    }
    bytes.extend_from_slice(&case.initial[at..]);
    bytes
}

fn span(old: (usize, usize), new: (usize, usize)) -> ChangeSpan {
    ChangeSpan {
        old: ByteRange {
            start: old.0,
            end: old.1,
        },
        new: ByteRange {
            start: new.0,
            end: new.1,
        },
    }
}

fn continuation(byte: u8) -> bool {
    byte & 0xC0 == 0x80
}

/// The smallest replacement from `old` to `new` (`hbs_workspace.md` 3.5): equal bytes from the
/// front, then from the back within the rest, each cut moved back to a scalar boundary. With
/// `boundaries` false the cuts stay where the bytes differ, to show what the rule changes.
fn smallest(old: &[u8], new: &[u8], boundaries: bool) -> ChangeSpan {
    let mut front = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    while boundaries && front > 0 && old.get(front).is_some_and(|&byte| continuation(byte)) {
        front -= 1;
    }
    let room = old.len().min(new.len()) - front;
    let mut back = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(room)
        .take_while(|(a, b)| a == b)
        .count();
    while boundaries && back > 0 && continuation(old[old.len() - back]) {
        back -= 1;
    }
    span((front, old.len() - back), (front, new.len() - back))
}

#[test]
fn every_edit_case_agrees_with_its_rules() {
    let documents: [&[u8]; 4] = [
        DOC_LF,
        DOC_CRLF_BOM,
        DOC_MIXED_NO_FINAL_NEWLINE,
        DOC_ODDITIES,
    ];
    let mut names = HashSet::new();
    for case in edit_cases() {
        let name = case.name;
        assert!(names.insert(name), "{name}: the name is used twice");
        assert!(
            documents.contains(&case.initial),
            "{name}: not a byte document"
        );
        let initial = std::str::from_utf8(case.initial).unwrap();
        assert!(!case.patches.is_empty(), "{name}");
        let mut previous_end = 0;
        for &(start, end, _) in case.patches {
            assert!(
                previous_end <= start && start <= end,
                "{name}: order or overlap"
            );
            assert!(
                initial.is_char_boundary(start) && initial.is_char_boundary(end),
                "{name}: {start}..{end} is not on character boundaries"
            );
            previous_end = end;
        }
        assert_eq!(case.edited, spliced(&case), "{name}: edited bytes");
        assert!(std::str::from_utf8(case.edited).is_ok(), "{name}");

        let first = case.patches[0].0;
        let last = case.patches[case.patches.len() - 1].1;
        let inserted: usize = case.patches.iter().map(|(_, _, text)| text.len()).sum();
        let removed: usize = case.patches.iter().map(|(start, end, _)| end - start).sum();
        assert_eq!(
            case.edit_span,
            span((first, last), (first, last + inserted - removed)),
            "{name}: edit span"
        );
        assert_eq!(
            case.undo_span,
            smallest(case.edited, case.initial, true),
            "{name}: undo span"
        );
        // The redo goes the other way with the same replacement.
        assert_eq!(
            smallest(case.initial, case.edited, true),
            span(
                (case.undo_span.new.start, case.undo_span.new.end),
                (case.undo_span.old.start, case.undo_span.old.end)
            ),
            "{name}: redo span"
        );

        // What a save must keep (`ux.md` 4.7): the byte order mark, and the ending of the
        // last line.
        assert_eq!(
            case.edited.starts_with(BOM),
            case.initial.starts_with(BOM),
            "{name}"
        );
        assert_eq!(
            endings(case.edited).last(),
            endings(case.initial).last(),
            "{name}: final newline"
        );
    }
}

/// The cases cover what the behaviour tests must show: every byte document is edited, one
/// call holds several patches, the undo span is not always the edit span turned around, and
/// it differs from a cut where the bytes differ.
#[test]
fn the_edit_cases_cover_the_rules() {
    let cases = edit_cases();
    for document in [
        DOC_LF,
        DOC_CRLF_BOM,
        DOC_MIXED_NO_FINAL_NEWLINE,
        DOC_ODDITIES,
    ] {
        assert!(cases.iter().any(|case| case.initial == document));
    }
    assert!(cases.iter().any(|case| case.patches.len() > 1));
    assert!(cases.iter().any(|case| {
        case.undo_span
            != span(
                (case.edit_span.new.start, case.edit_span.new.end),
                (case.edit_span.old.start, case.edit_span.old.end),
            )
    }));
    assert!(
        cases
            .iter()
            .any(|case| case.undo_span != smallest(case.edited, case.initial, false))
    );
}

#[test]
fn snapshot_lf_is_a_clean_snapshot_without_history() {
    let snapshot = snapshot_lf("uses supply main\n\ntest 전원\n");
    assert_eq!(
        *snapshot.text,
        document_lf("uses supply main\n\ntest 전원\n")
    );
    assert_eq!(snapshot.text.lines().len(), 3);
    assert_eq!(snapshot.text.lines()[2].ending, LineEnding::Lf);
    assert!(!snapshot.dirty);
    assert!(!snapshot.can_undo);
    assert!(!snapshot.can_redo);
    assert_eq!(snapshot.last_change, None);
    assert_eq!(snapshot.saving, None);
    assert_eq!(snapshot.save_error, None);
    assert!(snapshot.path.is_absolute());
    assert_eq!(
        &*snapshot.path,
        Path::new(r"C:\hbs-fixture\한글 폴더\벤치 시험 1.hbt")
    );
    assert_eq!(snapshot_lf("other\n").id, snapshot.id);
}

#[test]
fn file_names_are_single_relative_names_with_hangul_and_spaces() {
    for name in FILE_NAMES {
        let mut components = Path::new(name).components();
        assert!(
            matches!(components.next(), Some(Component::Normal(_))),
            "{name}"
        );
        assert_eq!(components.next(), None, "{name}");
        assert!(name.contains(' '), "{name}");
        assert!(
            name.chars().any(|c| ('\u{ac00}'..='\u{d7a3}').contains(&c)),
            "{name}"
        );
    }
    assert!(FILE_NAMES[1].ends_with(".hbt"));
    assert_ne!(FILE_NAMES[1].to_ascii_uppercase(), FILE_NAMES[1]);
}
