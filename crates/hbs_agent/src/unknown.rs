//! Studio's literal unconfirmed-value notation, independent of CSV and Params syntax.

use hbs_doc::{ChangePart, Document, DocumentDiff, Span};

// T062 decision 2 / AI-5 / document 01 §3: the prompt and proposal scan share
// this notation. It is a Studio convention, not a hilbench grammar assumption.
pub const UNKNOWN_MARKER_PREFIX: &str = "⟦미확정";
pub const UNKNOWN_MARKER_SEPARATOR: &str = ":";
pub const UNKNOWN_MARKER_SUFFIX: &str = "⟧";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnknownReason {
    /// Exact reason in the proposal's entire target source, without trimming.
    Text(Span),
    /// Missing immediate colon or missing closing bracket on this physical line.
    Malformed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnknownMarker {
    /// Zero-based index in this proposal's DocumentDiff::changes().
    pub change_index: usize,
    /// One-based physical line in the target source.
    pub line: usize,
    /// Absolute UTF-8 byte range: whole valid marker, or just a malformed prefix.
    pub span: Span,
    pub reason: UnknownReason,
}

/// Run once when a proposal is collected. Reasons remain spans so nested prefixes
/// cannot turn a linear scan into quadratic copied strings (T062 cost constraint).
pub(crate) fn collect_unknown(diff: &DocumentDiff, target: &Document) -> Vec<UnknownMarker> {
    let mut markers = Vec::new();
    for (change_index, change) in diff.changes().iter().enumerate() {
        if change.part != ChangePart::Lines {
            continue;
        }
        let range = &change.target.physical_lines;
        for line in &target.lines()[range.start - 1..range.end - 1] {
            // hbs_doc supplies the exact content boundary, excluding its ending.
            let content = &target.source()[line.content.start..line.content.end];
            let mut closings = content.match_indices(UNKNOWN_MARKER_SUFFIX).peekable();
            for (offset, _) in content.match_indices(UNKNOWN_MARKER_PREFIX) {
                let after_prefix = offset + UNKNOWN_MARKER_PREFIX.len();
                let reason_start = after_prefix + UNKNOWN_MARKER_SEPARATOR.len();
                let mut marker = UnknownMarker {
                    change_index,
                    line: line.number,
                    span: Span {
                        start: line.span.start + offset,
                        end: line.span.start + after_prefix,
                    },
                    reason: UnknownReason::Malformed,
                };
                if content[after_prefix..].starts_with(UNKNOWN_MARKER_SEPARATOR) {
                    // The iterator only advances: even many unclosed/nested
                    // prefixes scan the suffix positions once on this line.
                    while closings.peek().is_some_and(|(end, _)| *end < reason_start) {
                        closings.next();
                    }
                    if let Some(&(end, _)) = closings.peek() {
                        marker.span.end = line.span.start + end + UNKNOWN_MARKER_SUFFIX.len();
                        marker.reason = UnknownReason::Text(Span {
                            start: line.span.start + reason_start,
                            end: line.span.start + end,
                        });
                    }
                }
                markers.push(marker);
            }
        }
    }
    markers
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ApplyError, AttachmentId, Proposal};
    use hbs_doc::{Edit, Editor};
    use std::sync::Arc;

    fn proposal(base: &str, target: &str) -> Proposal {
        let editor = Editor::new(Document::from_text(base));
        Proposal::new(
            AttachmentId(1),
            editor.revision(),
            editor.document(),
            &Document::from_text(target),
        )
    }

    #[test]
    fn literal_markers_report_exact_target_lines_spans_and_untrimmed_reasons() {
        // T062 decision 2 / criteria 6: raw physical lines, not CSV/Params values.
        // BOM is its own change; every other target line belongs to change 1.
        let source = concat!(
            "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n",
            "1,1,⟦미확정: 명령⟧,,,\r\n",
            "1,2,Fake,\"key=⟦미확정: 값⟧\",⟦미확정: 시간 ⟧,\n",
            "1,3,Fake,,,\"⟦미확정: \"\"인용\"\"⟧\"\r",
            "1,4,Fake,,,⟦미확정: 끝",
        );
        let p = proposal("", source);
        let observed: Vec<_> = p
            .unknown_markers()
            .iter()
            .map(|marker| {
                (
                    marker.change_index,
                    marker.line,
                    &source[marker.span.start..marker.span.end],
                    p.unknown_reason(marker),
                )
            })
            .collect();
        assert_eq!(
            observed,
            vec![
                (1, 2, "⟦미확정: 명령⟧", Some(" 명령")),
                (1, 3, "⟦미확정: 값⟧", Some(" 값")),
                (1, 3, "⟦미확정: 시간 ⟧", Some(" 시간 ")),
                (1, 4, "⟦미확정: \"\"인용\"\"⟧", Some(" \"\"인용\"\"")),
                (1, 5, "⟦미확정", None),
            ]
        );
        // Hand-counted: BOM=3, header + CRLF=52, "1,1,"=4 bytes.
        assert_eq!(p.unknown_markers()[0].span.start, 59);
        assert_eq!(p.diff().target_source().as_bytes(), source.as_bytes());
        assert!(source.starts_with('\u{feff}'));
        assert!(source.contains("\r\n"));
        assert!(!source.ends_with(['\r', '\n']));
    }

    #[test]
    fn malformed_prefixes_are_blocking_and_closers_never_cross_physical_lines() {
        // T062 decision 2 / criteria 6,10. Each literal prefix is an occurrence,
        // including an inner one; only an immediate colon starts a valid reason.
        let source = concat!(
            "⟦미확정 닫음⟧\n",
            "⟦미확정: 닫지 않음\r\n",
            "⟧\r",
            "⟦미확정: 바깥 ⟦미확정: 안쪽⟧\n",
            "⟦미확정:⟧⟦미확정",
        );
        let p = proposal("", source);
        let observed: Vec<_> = p
            .unknown_markers()
            .iter()
            .map(|m| (m.line, p.unknown_reason(m)))
            .collect();
        assert_eq!(
            observed,
            vec![
                (1, None),
                (2, None),
                (4, Some(" 바깥 ⟦미확정: 안쪽")),
                (4, Some(" 안쪽")),
                (5, Some("")),
                (5, None),
            ]
        );
        assert_eq!(p.unknown_markers()[0].reason, UnknownReason::Malformed);
        assert_eq!(p.unknown_markers()[1].reason, UnknownReason::Malformed);
    }

    #[test]
    fn base_only_unchanged_bom_and_other_notations_have_no_markers() {
        // T062 decision 2 / criterion 7: deleted/base-only, unchanged and BOM
        // changes cannot supply a target marker. Other spellings are not inferred.
        for (base, target) in [
            ("⟦미확정: 삭제⟧\n# keep\n", "# keep\n"),
            ("⟦미확정: 교체⟧\n", "[미확정],TBD,,\n"),
            ("⟦미확정: 그대로⟧\nold\n", "⟦미확정: 그대로⟧\nnew\n"),
            ("⟦미확정: 그대로⟧\n", "\u{feff}⟦미확정: 그대로⟧\n"),
            ("\u{feff}⟦미확정: 그대로⟧\n", "⟦미확정: 그대로⟧\n"),
        ] {
            let p = proposal(base, target);
            assert!(p.unknown_markers().is_empty(), "{base:?} -> {target:?}");
            assert_eq!(p.diff().base_source(), base);
            assert_eq!(p.diff().target_source(), target);
        }
    }

    const BASE: &str = concat!(
        "TC#,Sequence,Command,Params,WindowTime,Description\n",
        "1,1,Fake,,,one\n",
        "1,2,Fake,,,two\n",
        "# keep A\n",
        "1,3,Fake,,,three\n",
        "# keep B\n",
        "1,4,Fake,,,four\n",
    );
    const TARGET: &str = concat!(
        "TC#,Sequence,Command,Params,WindowTime,Description\n",
        "1,1,Fake,,,⟦미확정: 첫 값⟧\n",
        "1,2,Fake,,,TWO\n",
        "# keep A\n",
        "1,3,Fake,,,⟦미확정 세 값\n",
        "# keep B\n",
        "1,4,Fake,,,FOUR\n",
        "# history A\n",
    );

    fn append(editor: &mut Editor, text: &str) {
        let end = editor.document().as_bytes().len();
        editor
            .apply(&[Edit::Replace {
                span: Span { start: end, end },
                text: text.to_owned(),
            }])
            .unwrap();
    }

    fn with_history() -> (Editor, Proposal) {
        let mut editor = Editor::new(Document::from_text(BASE));
        append(&mut editor, "# history A\n");
        append(&mut editor, "# history B\n");
        editor.undo().unwrap();
        let p = Proposal::new(
            AttachmentId(1),
            editor.revision(),
            editor.document(),
            &Document::from_text(TARGET),
        );
        (editor, p)
    }

    #[test]
    fn marked_selection_is_atomic_and_lists_every_marked_change() {
        // T062 decision 3 / criterion 8. Change 0 also contains the clean TWO row:
        // no partial application inside a changed block (hbs_doc §8.2).
        let (mut editor, p) = with_history();
        assert_eq!(p.diff().changes().len(), 3);
        let before = editor.snapshot();
        let ids: Vec<_> = before.rows().iter().map(|row| row.id).collect();
        let revision = editor.revision();
        assert!(editor.can_undo() && editor.can_redo());
        assert_eq!(
            p.apply(&mut editor, &[2, 1, 0, 1]),
            Err(ApplyError::Unconfirmed {
                changes: vec![0, 1]
            })
        );
        assert!(Arc::ptr_eq(&before, &editor.snapshot()));
        assert_eq!(editor.revision(), revision);
        assert_eq!(
            editor
                .document()
                .rows()
                .iter()
                .map(|r| r.id)
                .collect::<Vec<_>>(),
            ids
        );
        assert!(editor.can_undo() && editor.can_redo());
        // Check history contents as well as nonempty flags: refusal did not push,
        // clear, replace or consume either stack.
        editor.redo().unwrap();
        assert_eq!(
            editor.document().source(),
            format!("{BASE}# history A\n# history B\n")
        );
        editor.undo().unwrap();
        assert_eq!(editor.document().source(), before.source());
        editor.undo().unwrap();
        assert_eq!(editor.document().source(), BASE);
        editor.redo().unwrap();
        assert_eq!(editor.document().source(), before.source());
        assert_eq!(
            editor
                .document()
                .rows()
                .iter()
                .map(|r| r.id)
                .collect::<Vec<_>>(),
            ids
        );
        // The refusal must not consume row IDs either. A matching untouched
        // history gives an independent continuation with the same next ID.
        let (mut control, _) = with_history();
        append(&mut editor, "1,5,Fake,,,five\n");
        append(&mut control, "1,5,Fake,,,five\n");
        assert_eq!(
            editor
                .document()
                .rows()
                .iter()
                .map(|r| r.id)
                .collect::<Vec<_>>(),
            control
                .document()
                .rows()
                .iter()
                .map(|r| r.id)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn same_proposal_can_apply_only_unmarked_changes_after_rejection() {
        // T062 decision 3 / criterion 8: omission is the caller's decision.
        let (mut editor, p) = with_history();
        assert_eq!(
            p.apply(&mut editor, &[0, 1, 2]),
            Err(ApplyError::Unconfirmed {
                changes: vec![0, 1]
            })
        );
        let before = editor.document().source().to_owned();
        assert!(p.apply(&mut editor, &[2]).unwrap().changed);
        assert_eq!(
            editor.document().source(),
            format!("{}# history A\n", BASE.replace("four", "FOUR"))
        );
        editor.undo().unwrap();
        assert_eq!(editor.document().source(), before);
        assert_eq!(p.diff().target_source(), TARGET);
    }

    #[test]
    fn arbitrary_utf8_and_many_nested_markers_are_deterministic() {
        // T062 criterion 10: bounded fixed-seed inputs, no filesystem/processes.
        let fragments = [
            "a",
            "한글",
            "🧪",
            "\0",
            "\r",
            "\n",
            "\"",
            ",",
            "⟦미확정",
            ":",
            "⟧",
        ];
        let mut seed = 0x062a_u64;
        for _ in 0..128 {
            let mut target = String::new();
            for _ in 0..48 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                target.push_str(fragments[(seed >> 32) as usize % fragments.len()]);
            }
            let p = proposal("", &target);
            let again = proposal("", &target);
            assert_eq!(p.unknown_markers(), again.unknown_markers());
            // With an empty base every non-BOM target line is newly inserted.
            assert_eq!(p.unknown_markers().len(), target.matches("⟦미확정").count());
            for marker in p.unknown_markers() {
                assert!(target.is_char_boundary(marker.span.start));
                assert!(target.is_char_boundary(marker.span.end));
                assert!(target[marker.span.start..marker.span.end].starts_with("⟦미확정"));
            }
        }
        for suffix in ["", "⟧"] {
            let target = format!("{}{suffix}", "⟦미확정:".repeat(4096));
            let p = proposal("", &target);
            assert_eq!(p.unknown_markers().len(), 4096);
            assert_eq!(p.unknown_markers(), proposal("", &target).unknown_markers());
            assert_eq!(
                p.unknown_reason(&p.unknown_markers()[4095]),
                if suffix.is_empty() { None } else { Some("") }
            );
        }
    }
}
