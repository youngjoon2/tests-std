//! The picker key rows with their evidence, and the cases of the label matcher and of the
//! ordering rule (S1-CG plan 4.1).
//!
//! Written by hand from S1-CG plan 3.2 and `ux.md` 2.1.2. Byte ranges are counted by hand:
//! a Hangul syllable is three bytes, `İ` (U+0130) two, ASCII one.

use super::Evidence;
use crate::picker::{MatchRank, PickerAction};
use std::ops::Range;

/// The hand-written copy of `PICKER_KEYMAP`, row by row, with the evidence of each row.
pub fn expected_picker_keymap() -> Vec<(&'static str, PickerAction, Evidence)> {
    vec![
        (
            "down",
            PickerAction::Next,
            Evidence::Zed {
                action: "menu::SelectNext",
                context: Some("Picker > Editor"),
            },
        ),
        (
            "up",
            PickerAction::Previous,
            Evidence::Zed {
                action: "menu::SelectPrevious",
                context: Some("Picker > Editor"),
            },
        ),
        // Zed binds these to the first and last item without context; which binding runs
        // in the query field is not confirmed (reference 10.6). The kit pages by the rows
        // shown, as its combo box does (S1-CG GD-17).
        ("pagedown", PickerAction::PageDown, Evidence::Ours),
        ("pageup", PickerAction::PageUp, Evidence::Ours),
        (
            "enter",
            PickerAction::Confirm,
            Evidence::Zed {
                action: "menu::Confirm",
                context: None,
            },
        ),
        (
            "escape",
            PickerAction::Dismiss,
            Evidence::Zed {
                action: "menu::Cancel",
                context: Some("Picker > Editor"),
            },
        ),
    ]
}

/// One call of `match_label` and its answer: `None`, or the rank and the byte ranges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchCase {
    pub query: &'static str,
    pub label: &'static str,
    pub expected: Option<(MatchRank, Vec<Range<usize>>)>,
}

/// `expected` gives each byte range as `(start, end)`.
fn case(
    query: &'static str,
    label: &'static str,
    expected: Option<(MatchRank, &[(usize, usize)])>,
) -> MatchCase {
    MatchCase {
        query,
        label,
        expected: expected.map(|(rank, ranges)| {
            (
                rank,
                ranges.iter().map(|&(start, end)| start..end).collect(),
            )
        }),
    }
}

/// The matcher table: every rank, Latin and Hangul, letter case, a query with a space,
/// joined neighbours of a scattered match, no match.
pub fn match_cases() -> Vec<MatchCase> {
    use MatchRank::{Prefix, Scattered, Substring, WordStart};
    // "workspace: new file": w0 o1 r2 k3 s4 p5 a6 c7 e8 :9 space10 n11 e12 w13 space14 f15
    // i16 l17 e18.
    let palette = "workspace: new file";
    vec![
        // An empty query matches everything, with nothing marked.
        case("", "탭: 저장", Some((Prefix, &[]))),
        case("work", palette, Some((Prefix, &[(0, 4)]))),
        // Letter case is ignored on both sides.
        case("WORK", palette, Some((Prefix, &[(0, 4)]))),
        case("work", "Workspace", Some((Prefix, &[(0, 4)]))),
        // A prefix wins over a later word start.
        case("a", "a b a", Some((Prefix, &[(0, 1)]))),
        case("new", palette, Some((WordStart, &[(11, 14)]))),
        case("new f", palette, Some((WordStart, &[(11, 16)]))),
        // 탭 0..3, ':' 3, 저 4..7, 장 7..10.
        case("저장", "탭:저장", Some((WordStart, &[(4, 10)]))),
        // 탭 0..3, ':' 3, space 4, 저 5..8, 장 8..11.
        case("저장", "탭: 저장", Some((WordStart, &[(5, 11)]))),
        // The occurrence after the space wins over the earlier one inside a word.
        case("ab", "cab ab", Some((WordStart, &[(4, 6)]))),
        case("pace", palette, Some((Substring, &[(5, 9)]))),
        case("장", "탭: 저장", Some((Substring, &[(8, 11)]))),
        // 가 0..3, A 3, B 4.
        case("ab", "가AB", Some((Substring, &[(3, 5)]))),
        // The first scalar of the lower case of İ is i; the range covers İ's two bytes.
        case("i", "İstanbul", Some((Prefix, &[(0, 2)]))),
        case(
            "wnf",
            palette,
            Some((Scattered, &[(0, 1), (11, 12), (15, 16)])),
        ),
        // Neighbouring characters join into one range: w o, then f i.
        case("wofi", palette, Some((Scattered, &[(0, 2), (15, 17)]))),
        case("탭장", "탭: 저장", Some((Scattered, &[(0, 3), (8, 11)]))),
        case("xyz", palette, None),
        case("저장", "탭: 닫기", None),
        // The characters appear, but not in the order of the query.
        case("fw", palette, None),
        case("workspaces", "work", None),
    ]
}

/// A query, the labels in the caller's own order, and the labels that match in the order a
/// caller shows them: rank, then where the first range starts, counted in Unicode scalars of
/// the label (decision B3), then the label length in scalars, then the caller's own order.
/// With an empty query the caller keeps its own order and does not call the matcher. One
/// case gives another order when the start is counted in bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderCase {
    pub query: &'static str,
    pub labels: Vec<&'static str>,
    pub order: Vec<&'static str>,
}

pub fn order_cases() -> Vec<OrderCase> {
    vec![
        // Latin. Prefix; word start at 6, then at 11; substring; scattered (n0 e2 w4).
        OrderCase {
            query: "new",
            labels: vec![
                "file: new",
                "workspace: new file",
                "new window",
                "renew",
                "n e w x",
            ],
            order: vec![
                "new window",
                "file: new",
                "workspace: new file",
                "renew",
                "n e w x",
            ],
        },
        // Hangul. Prefix; two word starts at scalar 3 (bytes 5 and 7), the shorter label
        // first; scattered last.
        OrderCase {
            query: "저장",
            labels: vec!["모두 저장하기", "탭: 저장", "저 장", "저장"],
            order: vec!["저장", "탭: 저장", "모두 저장하기", "저 장"],
        },
        // Letter case. Two prefixes, the shorter label first; a word start; a substring.
        OrderCase {
            query: "Tab",
            labels: vec!["TAB: x", "a tab", "Table", "stab"],
            order: vec!["Table", "TAB: x", "a tab", "stab"],
        },
        // A query with a space.
        OrderCase {
            query: "new f",
            labels: vec!["renew file", "workspace: new file", "new folder"],
            order: vec!["new folder", "workspace: new file", "renew file"],
        },
        // The start counts scalars, not bytes. "문서: TOML 저장": 문 서 : space T O M L space,
        // so 저 is scalar 9 (byte 13). "보관함 기록: 저장": 보 관 함 space 기 록 : space, so
        // 저 is scalar 8 (byte 18). Both are word starts; in bytes the order would be the
        // caller's own.
        OrderCase {
            query: "저장",
            labels: vec!["문서: TOML 저장", "보관함 기록: 저장"],
            order: vec!["보관함 기록: 저장", "문서: TOML 저장"],
        },
        // Equal on rank, start and length: the caller's own order.
        OrderCase {
            query: "ab",
            labels: vec!["abd", "abc"],
            order: vec!["abd", "abc"],
        },
        OrderCase {
            query: "xyz",
            labels: vec!["탭: 저장", "workspace: new file"],
            order: vec![],
        },
        OrderCase {
            query: "",
            labels: vec!["탭: 이전 탭", "탭: 저장", "견본: 열기"],
            order: vec!["탭: 이전 탭", "탭: 저장", "견본: 열기"],
        },
    ]
}
