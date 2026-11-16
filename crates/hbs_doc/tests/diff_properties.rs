// Assertions unwrap expected successful, locally constructed selections and UTF-8 spans.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support;
use hbs_doc::*;
use proptest::prelude::*;
use proptest::test_runner::RngSeed;

fn text() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            any::<char>().prop_map(|c| c.to_string()),
            Just("\n".into()),
            Just("\r\n".into()),
            Just("\r".into()),
            Just("\u{feff}".into()),
            Just("1,1,Fake,key=0;bool=false,0,fake\n".into()),
            Just("TC#,Sequence,Command,Params,WindowTime,Description\n".into()),
            Just("# comment\n".into()),
            Just("\"".into()),
            Just(",".into()),
        ],
        0..30,
    )
    .prop_map(|parts| parts.concat())
}

fn verify_selection(base: &Document, diff: &DocumentDiff, selection: &[usize]) {
    // TS-2 / interfaces.md 4.1: independent concatenation oracle over disjoint source regions.
    let mut expected = String::new();
    let mut cursor = 0;
    for (i, change) in diff.changes().iter().enumerate() {
        assert!(cursor <= change.base.span.start);
        if selection.contains(&i) {
            expected.push_str(&base.source()[cursor..change.base.span.start]);
            expected.push_str(diff.target_text(i).unwrap());
            cursor = change.base.span.end;
        }
    }
    expected.push_str(&base.source()[cursor..]);
    let mut editor = Editor::new(base.clone());
    editor.apply_diff(diff, selection).unwrap();
    assert_eq!(editor.document().source(), expected);
    support::assert_reparsed(editor.document());
    // I2 / hbs_doc §6.4: surviving unselected physical rows retain their original IDs.
    for row in base.rows() {
        let span = base.lines()[row.line - 1].span;
        let mut shift = 0isize;
        let mut touched = false;
        for &index in selection {
            let change = &diff.changes()[index];
            let patch = change.base.span;
            if patch.end <= span.start {
                shift += diff.target_text(index).unwrap().len() as isize
                    - (patch.end - patch.start) as isize;
            } else if patch.start < span.end {
                touched = true;
            }
        }
        if !touched {
            let shifted = Span {
                start: span.start.checked_add_signed(shift).unwrap(),
                end: span.end.checked_add_signed(shift).unwrap(),
            };
            if let Some(new) = editor
                .document()
                .rows()
                .iter()
                .find(|r| editor.document().lines()[r.line - 1].span == shifted)
            {
                assert_eq!(new.id, row.id);
            }
        }
    }
    if editor.can_undo() {
        let after = editor.snapshot();
        editor.undo().unwrap();
        assert_eq!(format!("{:?}", editor.document()), format!("{base:?}"));
        assert!(!editor.can_undo());
        editor.redo().unwrap();
        assert_eq!(format!("{:?}", editor.document()), format!("{after:?}"));
    }
}

// Small independent quadratic oracle is TEST ONLY, capped at 12 lines per side.
fn lcs_length(a: &[u8], b: &[u8]) -> usize {
    let mut table = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..a.len() {
        for (j, value) in b.iter().enumerate() {
            table[i + 1][j + 1] = if a[i] == *value {
                table[i][j] + 1
            } else {
                table[i][j + 1].max(table[i + 1][j])
            };
        }
    }
    table[a.len()][b.len()]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, failure_persistence: None, rng_seed: RngSeed::Fixed(0x543031325f7231), ..ProptestConfig::default() })]

    #[test]
    fn arbitrary_small_documents_all_none_subset_and_reparse(a in text(), b in text(), choices in proptest::collection::vec(any::<bool>(), 1..40)) {
        let base = Document::from_text(&a);
        let target = Document::from_text(&b);
        let diff = base.diff(&target);
        let all: Vec<_> = (0..diff.changes().len()).collect();
        let selected: Vec<_> = all.iter().copied().filter(|i| choices[i % choices.len()]).collect();
        let mut editor = Editor::new(base.clone());
        editor.apply_diff(&diff, &all).unwrap();
        prop_assert_eq!(editor.document().source(), b);
        verify_selection(&base, &diff, &[]);
        verify_selection(&base, &diff, &all);
        verify_selection(&base, &diff, &selected);
    }

    #[test]
    fn duplicate_line_lcs_is_maximal_and_each_subset_is_local(a in proptest::collection::vec(0u8..4, 0..13), b in proptest::collection::vec(0u8..4, 0..13), choices in any::<u32>()) {
        // T012 criteria 1/3/6: equal rows are LCS anchors, repeated text never matches by ID.
        let source = |rows: &[u8]| rows.iter().map(|n| format!("1,1,Fake{n},,0,fake\n")).collect::<String>();
        let header = "TC#,Sequence,Command,Params,WindowTime,Description\n";
        let base = Document::from_text(&format!("{header}{}", source(&a)));
        let target = Document::from_text(&format!("{header}{}", source(&b)));
        let diff = base.diff(&target);
        let removed: usize = diff.changes().iter().map(|c| c.base.lines.len()).sum();
        let added: usize = diff.changes().iter().map(|c| c.target.lines.len()).sum();
        prop_assert_eq!(a.len()-removed, lcs_length(&a, &b));
        prop_assert_eq!(b.len()-added, lcs_length(&a, &b));
        let selected: Vec<_> = (0..diff.changes().len()).filter(|i| choices & (1 << i) != 0).collect();
        verify_selection(&base, &diff, &selected);
    }
}
