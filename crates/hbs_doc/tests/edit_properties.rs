// Assertions unwrap expected valid UTF-8 coordinates and successful supported form inputs.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hbs_doc::*;
use proptest::prelude::*;
use proptest::test_runner::RngSeed;

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description";

fn text() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            Just("\r\n".to_owned()),
            Just("\n".to_owned()),
            Just("\r".to_owned()),
            Just("\"".to_owned()),
            Just(";".to_owned()),
            Just("=".to_owned()),
            Just(",".to_owned()),
            Just("\u{feff}".to_owned()),
            Just("한글😀".to_owned()),
            Just("1,1,Fake,key=0;bool=false,0,fake\n".to_owned()),
            any::<char>().prop_map(|c| c.to_string()),
        ],
        0..60,
    )
    .prop_map(|parts| parts.concat())
}
fn boundaries(source: &str) -> Vec<usize> {
    source
        .char_indices()
        .map(|(i, _)| i)
        .chain([source.len()])
        .collect()
}
fn ids(doc: &Document) -> Vec<RowId> {
    doc.rows().iter().map(|r| r.id).collect()
}

fn form_text() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        any::<char>().prop_filter("single physical cell", |c| !matches!(c, '\r' | '\n')),
        0..24,
    )
    .prop_map(|chars| chars.into_iter().collect())
}

// Independent fixture notation, from HC-146/150; never call the editor to build an oracle.
fn csv_field(value: &str, quoted: bool) -> String {
    if quoted || value.contains([',', '"']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}
fn param_literal(value: &str, quoted: bool) -> String {
    if quoted || value.contains([';', '=']) {
        format!("\"{value}\"")
    } else {
        value.to_owned()
    }
}

// A small reference document made of independently retained source pieces (text, is_data_row).
// At most eight data rows; shrinking does not retain large documents or unbounded edit histories.
fn row_source() -> impl Strategy<Value = Vec<(String, bool)>> {
    (
        any::<bool>(),
        any::<bool>(),
        proptest::collection::vec(
            (
                1u8..99,
                1u8..99,
                form_text(),
                any::<bool>(),
                0usize..3,
                form_text(),
                any::<bool>(),
            ),
            1..9,
        ),
    )
        .prop_map(|(bom, final_ending, rows)| {
            let mut pieces = vec![(
                format!("{}{HEADER}\r\n", if bom { "\u{feff}" } else { "" }),
                false,
            )];
            let last = rows.len() - 1;
            for (i, (tc, seq, description, quoted, ending, comment, gap)) in
                rows.into_iter().enumerate()
            {
                let ending = if i == last && !final_ending {
                    ""
                } else {
                    ["\n", "\r\n", "\r"][ending]
                };
                pieces.push((
                    format!(
                        "{tc},{seq},Fake,key=0;bool=false,0,{}{ending}",
                        csv_field(&description, quoted)
                    ),
                    true,
                ));
                if gap && (i < last || final_ending) {
                    pieces.push((format!("# {comment}\n\r\n"), false));
                }
            }
            pieces
        })
}

fn assert_history_roundtrip(edit: &mut Editor, before: &Document) {
    let after = edit.snapshot();
    if edit.can_undo() {
        assert!(edit.undo().unwrap().changed);
        assert_eq!(edit.document().serialize(), before.serialize());
        assert_eq!(ids(edit.document()), ids(before));
        assert_reparsed(edit.document());
        assert!(edit.redo().unwrap().changed);
        assert_eq!(edit.document().serialize(), after.serialize());
        assert_eq!(ids(edit.document()), ids(&after));
        assert_reparsed(edit.document());
    } else {
        assert_eq!(after.serialize(), before.serialize());
        assert_eq!(ids(&after), ids(before));
    }
}
#[derive(Debug, PartialEq, Eq)]
struct CellView<'a> {
    span: Span,
    column: Option<Column>,
    decoded: Result<&'a str, Uncertainty>,
    input: Input<&'a str>,
    assumptions: &'static [Assumption],
}
fn cell_view(c: &Cell) -> CellView<'_> {
    CellView {
        span: c.span(),
        column: c.column(),
        decoded: c.decoded(),
        input: c.input(),
        assumptions: c.assumptions(),
    }
}

/// T006 8: independent parse of final bytes, compare every public structural observation except ID.
fn assert_reparsed(doc: &Document) {
    let fresh = Document::from_text(doc.source());
    assert_eq!(doc.bom(), fresh.bom());
    assert_eq!(doc.diagnostics(), fresh.diagnostics());
    let position = |id| doc.rows().iter().position(|r| r.id == id).unwrap();
    let fresh_position = |id| fresh.rows().iter().position(|r| r.id == id).unwrap();
    for (line, new) in doc.lines().iter().zip(fresh.lines()) {
        assert_eq!(
            (line.number, line.span, line.content, line.ending),
            (new.number, new.span, new.content, new.ending)
        );
        match (line.kind, new.kind) {
            (LineKind::Data(a), LineKind::Data(b)) => assert_eq!(position(a), fresh_position(b)),
            (
                LineKind::Unresolved { row: a, reason: ar },
                LineKind::Unresolved { row: b, reason: br },
            ) => {
                assert_eq!(ar, br);
                assert_eq!(position(a), fresh_position(b));
            }
            (a, b) => assert_eq!(a, b),
        }
    }
    assert_eq!(doc.lines().len(), fresh.lines().len());
    // Header has no row identities; Debug includes all fields and cell source maps.
    assert_eq!(
        format!("{:?}", doc.header()),
        format!("{:?}", fresh.header())
    );
    assert_eq!(doc.rows().len(), fresh.rows().len());
    let mut unique = std::collections::HashSet::new();
    for (row, new) in doc.rows().iter().zip(fresh.rows()) {
        assert!(unique.insert(row.id));
        assert_eq!(doc.row(row.id).unwrap().span, row.span);
        assert_eq!((row.line, row.span), (new.line, new.span));
        assert_eq!(row.tc, new.tc);
        assert_eq!(row.sequence, new.sequence);
        assert_eq!(row.window_time, new.window_time);
        assert_eq!(
            row.cells.iter().map(cell_view).collect::<Vec<_>>(),
            new.cells.iter().map(cell_view).collect::<Vec<_>>()
        );
        assert_eq!(format!("{:?}", row.params), format!("{:?}", new.params));
    }
    assert_eq!(doc.test_cases().len(), fresh.test_cases().len());
    for (case, new) in doc.test_cases().iter().zip(fresh.test_cases()) {
        assert_eq!(
            (case.number, case.assumptions, case.slots.len()),
            (new.number, new.assumptions, new.slots.len())
        );
        for (slot, new) in case.slots.iter().zip(&new.slots) {
            assert_eq!(
                (slot.sequence, slot.assumptions),
                (new.sequence, new.assumptions)
            );
            assert_eq!(
                slot.rows.iter().map(|&r| position(r)).collect::<Vec<_>>(),
                new.rows
                    .iter()
                    .map(|&r| fresh_position(r))
                    .collect::<Vec<_>>()
            );
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 512, failure_persistence: None, rng_seed: RngSeed::Fixed(0x543030365f7231),
        ..ProptestConfig::default()
    })]

    #[test]
    fn arbitrary_raw_edits_are_local_keep_untouched_ids_and_reparse(
        source in text(), replacement in text(), a in any::<usize>(), b in any::<usize>(), with_header in any::<bool>()
    ) {
        // TS-2 ②; I1; T006 1/4/8/14. Prefix/suffix oracle is independent string slicing.
        let source = if with_header { format!("{HEADER}\n{source}") } else { source };
        let mut edit = Editor::new(Document::from_text(&source));
        let old = edit.snapshot();
        let points = boundaries(&source);
        let (a,b) = (points[a % points.len()], points[b % points.len()]);
        let span = Span { start: a.min(b), end: a.max(b) };
        edit.apply(&[Edit::Replace { span, text: replacement.clone() }]).unwrap();
        let doc = edit.document();
        prop_assert_eq!(doc.source(), format!("{}{}{}", &source[..span.start], replacement, &source[span.end..]));
        let shift = replacement.len() as isize - (span.end-span.start) as isize;
        for row in old.rows() {
            let full = old.lines()[row.line-1].span;
            let target = if full.end <= span.start { Some(full) }
            else if full.start >= span.end { Some(Span { start: full.start.checked_add_signed(shift).unwrap(), end: full.end.checked_add_signed(shift).unwrap() }) }
            else { None };
            if let Some(target) = target
                && let Some(new) = doc.rows().iter().find(|r| doc.lines()[r.line-1].span == target) {
                prop_assert_eq!(row.id, new.id);
            }
        }
        assert_reparsed(doc);
        if edit.can_undo() {
            let after = edit.snapshot();
            edit.undo().unwrap();
            prop_assert_eq!(edit.document().serialize(), old.serialize());
            prop_assert_eq!(ids(edit.document()), ids(&old));
            edit.redo().unwrap();
            prop_assert_eq!(edit.document().serialize(), after.serialize());
            prop_assert_eq!(ids(edit.document()), ids(&after));
        }
    }

    #[test]
    fn generated_form_edits_are_local_and_read_back(
        prefix in text(), suffix in text(), quoted in any::<bool>(), which in 0usize..5,
        value in proptest::collection::vec(any::<char>().prop_filter("single physical cell", |c| !matches!(c,'\r'|'\n')), 0..80)
    ) {
        // HC-146; TS-2 ②; arbitrary Unicode, malformed surrounding comments and mixed endings.
        // Encode arbitrary context into physical comments so the target boundaries remain known.
        let comment = |s: String| format!("# {}\r\n", s.replace(['\r','\n'], " fake "));
        let old = if quoted { "\"old\"" } else { "old" };
        let source = format!("\u{feff}{}{HEADER}\n1,1,Fake,key=0,0,{old}\r\n{}", comment(prefix), comment(suffix));
        let mut edit = Editor::new(Document::from_text(&source));
        let id = edit.document().rows()[0].id;
        let column = [Column::Tc, Column::Sequence, Column::Command, Column::WindowTime, Column::Description][which];
        let span = edit.document().row(id).unwrap().cell(column).unwrap().span();
        let value: String = value.into_iter().collect();
        edit.apply(&[Edit::SetCell { row: id, column, value: value.clone() }]).unwrap();
        let doc = edit.document();
        let cell = doc.row(id).unwrap().cell(column).unwrap();
        prop_assert_eq!(cell.decoded(), Ok(value.as_str()));
        prop_assert_eq!(&doc.source()[..span.start], &source[..span.start]);
        prop_assert_eq!(&doc.source()[cell.span().end..], &source[span.end..]);
        assert_reparsed(doc);
    }

    #[test]
    fn generated_params_edits_preserve_other_pairs(
        old in "[a-z0-9]{0,30}", value in "[a-z0-9한글😀;,=]{0,40}", quoted in any::<bool>()
    ) {
        // Document 02 §2 L41-44 / HC-150: only target value may change inside Params.
        let params = format!("left=0;key={old};right=false");
        let params = if quoted { format!("\"{params}\"") } else { params };
        let mut edit = Editor::new(Document::from_text(&format!("{HEADER}\r\n1,1,Fake,{params},0,fake")));
        let id = edit.document().rows()[0].id;
        let before = edit.snapshot();
        let span = before.row(id).unwrap().cell(Column::Params).unwrap().span();
        edit.apply(&[Edit::SetParamValue { row: id, index: 1, value: value.clone() }]).unwrap();
        let doc = edit.document();
        let row = doc.row(id).unwrap();
        let new = row.cell(Column::Params).unwrap().span();
        prop_assert_eq!(&doc.source()[..span.start], &before.source()[..span.start]);
        prop_assert_eq!(&doc.source()[new.end..], &before.source()[span.end..]);
        for index in [0,2] {
            prop_assert_eq!(doc.text(row.params.pairs[index].span), before.text(before.row(id).unwrap().params.pairs[index].span));
        }
        let expected = match value.as_str() { "" => Input::Empty, "0" => Input::Value(ParamValue::ZeroLiteral), "false" => Input::Value(ParamValue::FalseLiteral), _ => Input::Value(ParamValue::Text(value)) };
        prop_assert_eq!(&row.params.pairs[1].value, &expected);
        assert_reparsed(doc);
    }

    #[test]
    fn after_insertion_preserves_arbitrary_tail_bytes_and_undo(
        tail in text(), description in form_text(), bom in any::<bool>(),
        crlf in any::<bool>(), anchor_crlf in any::<bool>()
    ) {
        // T076 acceptance 4: arbitrary UTF-8 includes malformed/open CSV, comments and blank lines.
        // A known anchor makes every generated case an actual successful After insertion.
        let ending = if anchor_crlf { "\r\n" } else { "\n" };
        let prefix = format!("{}{HEADER}\n1,1,Fake,,0,anchor{ending}", if bom { "\u{feff}" } else { "" });
        let source = format!("{prefix}{tail}");
        let mut edit = Editor::new(Document::from_text(&source));
        let before = edit.snapshot();
        let anchor = before.rows()[0].id;
        let newline = if crlf { "\r\n" } else { "\n" };
        let added = format!("1,1,FakeNew,,0,{}{newline}", csv_field(&description, false));
        edit.apply(&[Edit::InsertRow {
            at: RowPosition::After(anchor),
            values: ["1".into(), "1".into(), "FakeNew".into(), "".into(), "0".into(), description],
            separator: if crlf { LineEnding::CrLf } else { LineEnding::Lf },
        }]).unwrap();
        let doc = edit.document();
        prop_assert_eq!(doc.source(), format!("{prefix}{added}{tail}"));
        prop_assert_eq!(&doc.as_bytes()[..prefix.len()], prefix.as_bytes());
        prop_assert_eq!(&doc.as_bytes()[prefix.len() + added.len()..], tail.as_bytes());
        let inserted = doc.rows()[1].id;
        prop_assert!(!ids(&before).contains(&inserted));
        prop_assert_eq!(ids(doc).into_iter().filter(|id| *id != inserted).collect::<Vec<_>>(), ids(&before));
        assert_reparsed(doc);
        assert_history_roundtrip(&mut edit, &before);
    }

    #[test]
    fn generated_row_operations_preserve_all_other_bytes_ids_and_reparse(
        pieces in row_source(), source_choice in any::<usize>(), destination_choice in any::<usize>(),
        crlf in any::<bool>(), description in form_text(), tc in 1u8..99, seq in 1u8..99,
        after in any::<bool>()
    ) {
        // T006 4/7/8/14/15; I1/I2; document 02 §5 L82-84. Oracle splices whole source pieces,
        // independently of the production replacement-span/identity-translation algorithm.
        let source: String = pieces.iter().map(|(text, _)| text.as_str()).collect();
        let indices: Vec<_> = pieces.iter().enumerate().filter_map(|(i, (_, data))| data.then_some(i)).collect();
        let selected = source_choice % indices.len();
        let destination = destination_choice % (indices.len() + 1);
        let from = indices[selected];
        let to = indices.get(destination).map_or(pieces.len(), |&i| i + usize::from(after));
        let separator = if crlf { LineEnding::CrLf } else { LineEnding::Lf };
        let newline = if crlf { "\r\n" } else { "\n" };
        let values = [tc.to_string(), seq.to_string(), "FakeNew".into(), "added=0".into(), "0".into(), description];
        for operation in 0..4 {
            let mut edit = Editor::new(Document::from_text(&source));
            let before = edit.snapshot();
            let original = ids(&before);
            let row = original[selected];
            let at = original.get(destination).map_or(RowPosition::End, |&id| {
                if after { RowPosition::After(id) } else { RowPosition::Before(id) }
            });
            let mut old_ids = original.iter();
            let mut expected: Vec<_> = pieces.iter().map(|(text, data)| (text.clone(), *data, if *data { old_ids.next().copied() } else { None })).collect();
            let command = match operation {
                0 => Edit::InsertRow { at, values: values.clone(), separator },
                1 => Edit::DeleteRow { row },
                2 => Edit::DuplicateRow { row, at, separator },
                _ => Edit::MoveRow { row, at, separator },
            };
            let position: usize = pieces[..to].iter().map(|(text, _)| text.len()).sum();
            let start: usize = pieces[..from].iter().map(|(text, _)| text.len()).sum();
            let no_move = operation == 3 && (position == start || position == start + pieces[from].0.len());
            if operation == 1 {
                expected.remove(from);
            } else if !no_move {
                let mut added = if operation == 0 {
                    format!("{}{newline}", values.iter().map(|v| csv_field(v, false)).collect::<Vec<_>>().join(","))
                } else { pieces[from].0.clone() };
                if !added.ends_with(['\r', '\n']) && to < pieces.len() { added.push_str(newline); }
                let mut insertion = to;
                if operation == 3 {
                    expected.remove(from);
                    if insertion > from { insertion -= 1; }
                }
                if insertion == expected.len() && expected.last().is_some_and(|(text, _, _)| !text.ends_with(['\r', '\n'])) {
                    added.insert_str(0, newline);
                }
                expected.insert(insertion, (added, true, if operation == 3 { Some(row) } else { None }));
            }
            edit.apply(&[command]).unwrap();
            let doc = edit.document();
            let expected_text: String = expected.iter().map(|(text, _, _)| text.as_str()).collect();
            prop_assert_eq!(doc.source(), expected_text);
            let expected_rows: Vec<_> = expected.iter().filter(|(_, data, _)| *data).collect();
            prop_assert_eq!(doc.rows().len(), expected_rows.len());
            for (actual, (_, _, expected_id)) in doc.rows().iter().zip(expected_rows) {
                if let Some(id) = expected_id {
                    prop_assert_eq!(actual.id, *id);
                    let old = before.row(*id).unwrap();
                    prop_assert_eq!(actual.cells.iter().map(Cell::decoded).collect::<Vec<_>>(), old.cells.iter().map(Cell::decoded).collect::<Vec<_>>());
                } else {
                    prop_assert!(!original.contains(&actual.id));
                    let wanted: Vec<_> = if operation == 0 { values.iter().map(|s| Ok(s.as_str())).collect() }
                        else { before.row(row).unwrap().cells.iter().map(Cell::decoded).collect() };
                    prop_assert_eq!(actual.cells.iter().map(Cell::decoded).collect::<Vec<_>>(), wanted);
                }
            }
            assert_reparsed(doc);
            assert_history_roundtrip(&mut edit, &before);
        }
    }

    #[test]
    fn generated_param_operations_preserve_untouched_pairs_and_reparse(
        pieces in row_source(), target in any::<usize>(), index in any::<usize>(), quoted in any::<bool>(),
        pairs in proptest::collection::vec(("[a-z0-9한글😀,;=]{0,16}", any::<bool>()), 0..7),
        value in "[a-z0-9한글😀,;=]{0,20}", key_suffix in 0u16..1000, dash in any::<bool>()
    ) {
        // T006 4/5/8; document 02 §2 L35-44, §5 L82; HC-146/150.
        // Keep the original pair spellings, including redundant value/CSV quotes.
        let pair_texts: Vec<_> = pairs.iter().enumerate().map(|(i, (value, quoted))| format!("p{i}={}", param_literal(value, *quoted))).collect();
        let logical = if pairs.is_empty() && dash { "-".into() } else { pair_texts.join(";") };
        let original_cell = csv_field(&logical, quoted);
        let csv_quoted = original_cell.starts_with('"');
        let mut pieces = pieces;
        let row_indices: Vec<_> = pieces.iter().enumerate().filter_map(|(i, (_, data))| data.then_some(i)).collect();
        let selected = target % row_indices.len();
        let piece = &mut pieces[row_indices[selected]].0;
        let ending = if piece.ends_with("\r\n") { "\r\n" } else if piece.ends_with('\n') { "\n" } else if piece.ends_with('\r') { "\r" } else { "" };
        *piece = format!("8,7,Fake,{original_cell},0,\"kept\"{ending}");
        let source: String = pieces.iter().map(|(text, _)| text.as_str()).collect();
        let new_key = format!("new{key_suffix}");
        for operation in 0..4 {
            if operation != 0 && pairs.is_empty() { continue; }
            let mut edit = Editor::new(Document::from_text(&source));
            let before = edit.snapshot();
            let row = &before.rows()[selected];
            let id = row.id;
            let span = row.cell(Column::Params).unwrap().span();
            let index = index % (pairs.len() + usize::from(operation == 0));
            let mut expected = pair_texts.clone();
            let mut expected_values = pairs.iter().enumerate().map(|(i, (v, _))| (format!("p{i}"), v.clone())).collect::<Vec<_>>();
            let command = match operation {
                0 => {
                    expected.insert(index, format!("{new_key}={}", param_literal(&value, false)));
                    expected_values.insert(index, (new_key.clone(), value.clone()));
                    Edit::InsertParam { row: id, index, key: new_key.clone(), value: value.clone() }
                },
                1 => {
                    expected.remove(index);
                    expected_values.remove(index);
                    Edit::RemoveParam { row: id, index }
                },
                2 => {
                    expected[index] = format!("{new_key}={}", param_literal(&pairs[index].0, pairs[index].1));
                    expected_values[index].0 = new_key.clone();
                    Edit::RenameParam { row: id, index, key: new_key.clone() }
                },
                _ => {
                    if pairs[index].0 != value { expected[index] = format!("p{index}={}", param_literal(&value, false)); }
                    expected_values[index].1 = value.clone();
                    Edit::SetParamValue { row: id, index, value: value.clone() }
                },
            };
            edit.apply(&[command]).unwrap();
            let doc = edit.document();
            let expected_cell = csv_field(&expected.join(";"), csv_quoted);
            prop_assert_eq!(doc.source(), format!("{}{}{}", &source[..span.start], expected_cell, &source[span.end..]));
            prop_assert_eq!(ids(doc), ids(&before));
            let actual = &doc.row(id).unwrap().params.pairs;
            prop_assert_eq!(actual.len(), expected_values.len());
            for (pair, (key, value)) in actual.iter().zip(&expected_values) {
                prop_assert_eq!(pair.key.as_deref(), Some(key.as_str()));
                let wanted = match value.as_str() { "" => Input::Empty, "0" => Input::Value(ParamValue::ZeroLiteral), "false" => Input::Value(ParamValue::FalseLiteral), _ => Input::Value(ParamValue::Text(value.clone())) };
                prop_assert_eq!(&pair.value, &wanted);
            }
            for (old_index, pair) in row.params.pairs.iter().enumerate() {
                if operation != 0 && old_index == index { continue; }
                let new_index = match operation { 0 if old_index >= index => old_index + 1, 1 if old_index > index => old_index - 1, _ => old_index };
                prop_assert_eq!(doc.text(actual[new_index].span), before.text(pair.span));
            }
            assert_reparsed(doc);
            assert_history_roundtrip(&mut edit, &before);
        }
    }

    #[test]
    fn random_mixed_edit_sequences_restore_every_snapshot_and_redo(
        source in text(), operations in proptest::collection::vec((any::<usize>(),any::<usize>(),text(),any::<bool>()), 1..35)
    ) {
        // TS-2 ③; T006 8/9/11/15. Raw + form edits share one history and every ID mapping.
        let mut edit = Editor::new(Document::from_text(&format!("{HEADER}\n1,1,Fake,key=0,0,fake\n{source}")));
        let mut states = vec![edit.snapshot()];
        let mut rev = edit.revision();
        for (a,b,value,form) in operations {
            let row = edit.document().rows().iter().find(|r| r.cell(Column::Description).is_some());
            let command = if form && row.is_some() {
                Edit::SetCell { row: row.unwrap().id, column: Column::Description, value: value.replace(['\r','\n'], "") }
            } else {
                let points = boundaries(edit.document().source());
                let (a,b) = (points[a % points.len()],points[b % points.len()]);
                Edit::Replace { span: Span { start: a.min(b), end: a.max(b) }, text: value }
            };
            if edit.apply(&[command]).unwrap().changed {
                prop_assert!(edit.revision() > rev);
                rev = edit.revision();
                states.push(edit.snapshot());
            }
            assert_reparsed(edit.document());
        }
        for expected in states.iter().rev().skip(1) {
            prop_assert!(edit.undo().unwrap().changed);
            prop_assert!(edit.revision() > rev); rev = edit.revision();
            prop_assert_eq!(edit.document().serialize(), expected.serialize());
            prop_assert_eq!(ids(edit.document()), ids(expected));
        }
        prop_assert!(!edit.can_undo());
        for expected in states.iter().skip(1) {
            prop_assert!(edit.redo().unwrap().changed);
            prop_assert!(edit.revision() > rev); rev = edit.revision();
            prop_assert_eq!(edit.document().serialize(), expected.serialize());
            prop_assert_eq!(ids(edit.document()), ids(expected));
        }
        prop_assert!(!edit.can_redo());
    }
}
