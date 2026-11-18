use super::*;
use hbs_doc::{Edit, Editor, LineEnding, RowPosition};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

fn prepared(document: &Document) -> PreparedSlots {
    prepare_analysis(&hbs_plan::calculate_analysis(document, None))
}

#[test]
fn params_expand_below_parent_and_shared_selection_stays_on_parent() {
    let document = Document::from_text(&format!(
        "{HEADER}1,1,FakeAction,empty=;zero=0;flag=false,100,a\n1,1,FakeAction,text=한글,100,b\n"
    ));
    let id = document.rows()[0].id;
    let prepared = prepared(&document);
    let visible = prepared.project_with_params(&BTreeSet::new(), &HashSet::from([id]));
    // T105 decision 5: one fixed-height row per pair immediately after its
    // parent, followed by an explicit insertion position at the cell's end.
    let parent = visible.index_of(SelectionTarget::Row(id)).unwrap();
    assert_eq!(parent, 2);
    assert_eq!(visible.rows.len(), 8);
    assert_eq!(visible.rows[parent].kind, SlotRowKind::Row);
    let pairs = &visible.rows[parent + 1..parent + 4];
    assert_eq!(
        pairs
            .iter()
            .map(|row| (row.command.as_deref(), row.params.as_deref()))
            .collect::<Vec<_>>(),
        [
            (Some("empty"), Some("")),
            (Some("zero"), Some("0")),
            (Some("flag"), Some("false")),
        ]
    );
    // 문서 02 §2 L44: empty is not absent, zero, or false.
    assert_eq!(pairs[0].annotation.as_ref(), "빈 값(키는 있음)");
    assert_eq!(pairs[1].annotation.as_ref(), "0 글자");
    assert_eq!(pairs[2].annotation.as_ref(), "false 글자");
    for (index, pair) in pairs.iter().enumerate() {
        assert_eq!(pair.kind, SlotRowKind::Param);
        assert_eq!(pair.param_index, Some(index));
        assert_eq!(pair.target, SelectionTarget::Row(id));
        assert_eq!(
            visible.index_of_item(pair.target, pair.kind, pair.param_index),
            Some(parent + 1 + index)
        );
        assert_eq!(visible.index_of(pair.target), Some(parent));
    }
    let end = &visible.rows[parent + 4];
    assert_eq!(end.kind, SlotRowKind::ParamEnd);
    assert_eq!(end.param_index, Some(3));
    assert_eq!(visible.rows[parent + 5].kind, SlotRowKind::Row);
}

#[test]
fn omitted_params_have_no_pair_and_an_explicit_insertion_position() {
    let document = Document::from_text(&format!(
        "{HEADER}1,1,FakeAction,,100,omitted\n1,1,FakeAction,-,100,dash\n"
    ));
    let ids: HashSet<_> = document.rows().iter().map(|row| row.id).collect();
    let prepared = prepared(&document);
    let visible = prepared.project_with_params(&BTreeSet::new(), &ids);
    let end_rows: Vec<_> = visible
        .rows
        .iter()
        .filter(|row| row.kind == SlotRowKind::ParamEnd)
        .collect();
    // 문서 02 §1 L19, §2 L44; HC-148 keeps the raw dash distinct.
    assert_eq!(end_rows.len(), 2);
    assert_eq!(
        end_rows[0].annotation.as_ref(),
        "Params 생략(쌍 없음) · 쌍 넣기"
    );
    assert!(end_rows[1].annotation.contains("`-`"));
    assert!(end_rows[1].annotation.contains("연동 미검증"));
    assert!(end_rows.iter().all(|row| row.param_index == Some(0)));
    assert!(
        !visible
            .rows
            .iter()
            .any(|row| row.kind == SlotRowKind::Param)
    );
    let first = end_rows[0].editable.as_ref().unwrap();
    let second = end_rows[1].editable.as_ref().unwrap();
    assert_eq!(first.params.raw.as_ref(), "");
    assert_eq!(second.params.raw.as_ref(), "-");
}

#[test]
fn unresolved_whole_params_never_offer_partial_pairs_and_keep_raw_reason() {
    for (cell, reason) in [
        ("good=ok;bad", "Params 쌍 형식 미확정"),
        ("key=1;key=2", "중복 Params 키"),
        ("key=1;KEY=2", "Params 키 대소문자 후보"),
        (" key=1", "둘레 공백 의미 미확정"),
    ] {
        let document = Document::from_text(&format!("{HEADER}1,1,FakeAction,{cell},100,a\n"));
        let id = document.rows()[0].id;
        let prepared = prepared(&document);
        let visible = prepared.project_with_params(&BTreeSet::new(), &HashSet::from([id]));
        // 접점 1 §6.5, T105 decision 5: unresolved is a whole-cell barrier.
        assert_eq!(visible.rows.len(), 3);
        let parent = &visible.rows[2];
        let editable = parent.editable.as_ref().unwrap();
        assert!(editable.params.pairs.is_empty());
        assert_eq!(editable.params.raw.as_ref(), cell);
        assert_eq!(editable.params.unavailable.as_deref(), Some(reason));
        assert!(parent.annotation.contains("Params 쌍 편집 불가"));
        assert!(parent.annotation.contains(reason));
        assert!(parent.annotation.contains(cell));
    }
}

#[test]
fn decoded_editor_values_preserve_csv_quotes_and_params_quoting() {
    let document = Document::from_text(&format!(
        "{HEADER}1,1,FakeAction,\"text=\"\"한글;값=둘\"\"\",\"300\",\"  쉼표, 큰따옴표 \"\"값\"\"  \"\n"
    ));
    let prepared = prepared(&document);
    let row = &prepared.rows[2];
    let editable = row.editable.as_ref().unwrap();
    // 문서 02 §2 L35–42: CSV decoding precedes Params decoding.
    assert_eq!(row.window_time.as_deref(), Some("\"300\""));
    assert_eq!(editable.window_time.as_deref(), Some("300"));
    assert_eq!(
        editable.description.as_deref(),
        Some("  쉼표, 큰따옴표 \"값\"  ")
    );
    assert_eq!(editable.params.raw.as_ref(), "\"text=\"\"한글;값=둘\"\"\"");
    assert!(editable.params.unavailable.is_none());
    assert_eq!(editable.params.pairs[0].key.as_ref(), "text");
    assert_eq!(editable.params.pairs[0].value.as_ref(), "한글;값=둘");
}

#[test]
fn expanded_state_uses_original_analysis_ids_after_insertion_and_fold() {
    let mut editor = Editor::new(Document::from_text(&format!(
        "{HEADER}1,1,FakeAction,key=old,100,a\n"
    )));
    let original = editor.document().rows()[0].id;
    editor
        .apply(&[Edit::InsertRow {
            at: RowPosition::Before(original),
            values: ["1", "1", "FakeNew", "new=value", "100", "inserted"].map(str::to_owned),
            separator: LineEnding::Lf,
        }])
        .unwrap();
    let prepared = prepared(editor.document());
    let expanded = HashSet::from([original]);
    let visible = prepared.project_with_params(&BTreeSet::new(), &expanded);
    let parent = visible.index_of(SelectionTarget::Row(original)).unwrap();
    let editable = visible.rows[parent].editable.as_ref().unwrap();
    // IDs from the reparse do not follow Editor identity after an insertion.
    let reparsed = Document::from_text(editor.document().source());
    assert_ne!(reparsed.rows()[1].id, original);
    assert_eq!(editable.row, original);
    assert_eq!(editable.line, 3);
    assert_eq!(visible.rows[parent + 1].kind, SlotRowKind::Param);
    assert_eq!(visible.rows[parent + 1].command.as_deref(), Some("key"));
    assert_eq!(visible.rows[parent + 1].params.as_deref(), Some("old"));
    let key = SlotKey { tc: 1, sequence: 1 };
    let folded = prepared.project_with_params(&BTreeSet::from([key]), &expanded);
    assert_eq!(folded.rows.len(), 2);
    assert_eq!(folded.index_of(SelectionTarget::Row(original)), Some(1));
    assert!(
        folded
            .index_of_item(SelectionTarget::Row(original), SlotRowKind::Param, Some(0))
            .is_none()
    );
    let reopened = prepared.project_with_params(&BTreeSet::new(), &expanded);
    assert_eq!(reopened.rows.len(), visible.rows.len());
    assert_eq!(reopened.rows[parent + 1].params.as_deref(), Some("old"));
}
