//! Edit cases: one `Documents::edit` call on a byte document, with what must come of it. The
//! bytes and spans are written by hand from the rules of `hbs_workspace.md` 3.3 and 3.5.

use hbs_text::ByteRange;

use super::documents::{DOC_CRLF_BOM, DOC_LF, DOC_MIXED_NO_FINAL_NEWLINE, DOC_ODDITIES};
use crate::ChangeSpan;

/// One edit of a document file and its outcome.
///
/// A test writes `initial` into a file, opens it, applies `patches` in one `edit` call,
/// undoes, redoes and saves. The redo after the undo has `undo_span` with `old` and `new`
/// swapped: the smallest replacement between two texts is the same in both directions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditCase {
    pub name: &'static str,
    /// The file's bytes before the edit; one of the byte documents.
    pub initial: &'static [u8],
    /// The patches of the one call as `(start, end, text)`: ranges in `initial`, ascending,
    /// not overlapping, on character boundaries.
    pub patches: &'static [(usize, usize, &'static str)],
    /// The bytes after the edit, after the redo, and in the file after the save.
    pub edited: &'static [u8],
    /// `last_change.span` of the edit: from the start of the first patch to the end of the
    /// last one.
    pub edit_span: ChangeSpan,
    /// `last_change.span` of the undo, which turns `edited` back into `initial`: the smallest
    /// replacement, the equal bytes counted from the front first and then from the back
    /// within the rest, both cuts on scalar boundaries.
    pub undo_span: ChangeSpan,
}

const fn span(old: (usize, usize), new: (usize, usize)) -> ChangeSpan {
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

/// The edit cases. Every byte document but the oddities' has more than one case; the byte
/// order mark, the CRLF endings, the mixed endings and the missing final newline of the
/// initial bytes are in the edited bytes too.
pub fn edit_cases() -> Vec<EditCase> {
    vec![
        // `5` (56..57) of `voltage=5V` becomes `3.3`.
        EditCase {
            name: "lf_value_replaced",
            initial: DOC_LF,
            patches: &[(56, 57, "3.3")],
            edited: concat!(
                "uses supply main\n",
                "\n",
                "test 전원 켜기\n",
                "  main.set voltage=3.3V limit=1A\n",
                "  main.on\n",
                "  expect main.voltage in 4.9V .. 5.1V\n",
            )
            .as_bytes(),
            edit_span: span((56, 57), (56, 59)),
            undo_span: span((56, 59), (56, 57)),
        },
        // A CRLF line inserted at the start of `  ign.open` (57). From the front the texts
        // agree up to 59 (the two spaces), so the undo removes `wait 10ms\r\n  ` (59..72).
        EditCase {
            name: "crlf_bom_line_inserted",
            initial: DOC_CRLF_BOM,
            patches: &[(57, 57, "  wait 10ms\r\n")],
            edited: concat!(
                "\u{feff}uses relay ign\r\n",
                "\r\n",
                "test 점화 릴레이\r\n",
                "  ign.close\r\n",
                "  wait 10ms\r\n",
                "  ign.open\r\n",
            )
            .as_bytes(),
            edit_span: span((57, 57), (57, 70)),
            undo_span: span((59, 72), (59, 59)),
        },
        // The line `  ign.close\r\n` (44..57) deleted. From the front the texts agree up to
        // 50 (`  ign.`), so the undo inserts `close\r\n  ign.` (50..63 of the initial bytes).
        EditCase {
            name: "crlf_bom_line_deleted",
            initial: DOC_CRLF_BOM,
            patches: &[(44, 57, "")],
            edited: concat!(
                "\u{feff}uses relay ign\r\n",
                "\r\n",
                "test 점화 릴레이\r\n",
                "  ign.open\r\n",
            )
            .as_bytes(),
            edit_span: span((44, 57), (44, 44)),
            undo_span: span((50, 50), (50, 63)),
        },
        // An LF line inserted at the start of the CRLF line `  expect` (39). The texts agree
        // from the front up to 41 and from the back over the 56 bytes that remain.
        EditCase {
            name: "mixed_lf_line_inserted",
            initial: DOC_MIXED_NO_FINAL_NEWLINE,
            patches: &[(39, 39, "  uart.clear\n")],
            edited: concat!(
                "uses console uart\r\n",
                "\n",
                "test 부팅 배너\n",
                "  uart.clear\n",
                "  expect uart.line contains BOOT\r\n",
                "  # 끝 줄바꿈 없음",
            )
            .as_bytes(),
            edit_span: span((39, 39), (39, 52)),
            undo_span: span((41, 54), (41, 41)),
        },
        // Text appended to the last line, which has no ending and still has none.
        EditCase {
            name: "no_final_newline_text_appended",
            initial: DOC_MIXED_NO_FINAL_NEWLINE,
            patches: &[(97, 97, " 그대로")],
            edited: concat!(
                "uses console uart\r\n",
                "\n",
                "test 부팅 배너\n",
                "  expect uart.line contains BOOT\r\n",
                "  # 끝 줄바꿈 없음 그대로",
            )
            .as_bytes(),
            edit_span: span((97, 97), (97, 107)),
            undo_span: span((97, 107), (97, 97)),
        },
        // Every `main` (12..16, 39..43, 70..74, 87..91) becomes `psu` in one call: one change
        // from the start of the first patch to the end of the last.
        EditCase {
            name: "four_patches_are_one_change",
            initial: DOC_LF,
            patches: &[
                (12, 16, "psu"),
                (39, 43, "psu"),
                (70, 74, "psu"),
                (87, 91, "psu"),
            ],
            edited: concat!(
                "uses supply psu\n",
                "\n",
                "test 전원 켜기\n",
                "  psu.set voltage=5V limit=1A\n",
                "  psu.on\n",
                "  expect psu.voltage in 4.9V .. 5.1V\n",
            )
            .as_bytes(),
            edit_span: span((12, 91), (12, 87)),
            undo_span: span((12, 87), (12, 91)),
        },
        // `켜` (EC BC 9C, 30..33) becomes `제` (EC A0 9C). The two share their first and their
        // last byte; the undo span stops at the scalar boundaries 30 and 33, not at 31 and 32.
        EditCase {
            name: "hangul_change_stops_at_scalar_boundaries",
            initial: DOC_LF,
            patches: &[(30, 33, "제")],
            edited: concat!(
                "uses supply main\n",
                "\n",
                "test 전원 제기\n",
                "  main.set voltage=5V limit=1A\n",
                "  main.on\n",
                "  expect main.voltage in 4.9V .. 5.1V\n",
            )
            .as_bytes(),
            edit_span: span((30, 33), (30, 33)),
            undo_span: span((30, 33), (30, 33)),
        },
        // The conflict resolved for the other side: the marks and the first side (189..223)
        // and the closing mark (247..266) deleted in one call. The kept line and the closing
        // mark end alike (` 남의 쪽\n`), so the undo span is shorter than the edit span.
        EditCase {
            name: "merge_conflict_resolved_with_two_patches",
            initial: DOC_ODDITIES,
            patches: &[(189, 223, ""), (247, 266, "")],
            edited: concat!(
                "# 한글 제목: 전원 시험의 이상한 줄\n",
                "uses supply main\n",
                "\n",
                "test 이상한 줄\n",
                "\tmain.set voltage=5V limit=1A\n",
                "  about 전각\u{3000}공백과 \u{201c}둥근 따옴표\u{201d}, \u{2018}작은 따옴표\u{2019}\n",
                "  main.on  # 남의 쪽\n",
                "  expect main.voltage in 4.9V .. \"5.1V\n",
            )
            .as_bytes(),
            edit_span: span((189, 266), (189, 213)),
            undo_span: span((189, 201), (189, 254)),
        },
    ]
}
