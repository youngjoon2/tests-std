use super::*;
use crate::slots::*;
use hbs_plan::SlotKey;
#[path = "../../../fixtures/authoring_slots.rs"]
mod fixture;
use crate::fixtures::plan_knowledge as knowledge;
const SLOT: SlotKey = SlotKey { tc: 1, sequence: 1 };

fn preview(f: &Fixture, command: SlotCommand) -> (SlotPreviewId, Arc<SlotPreview>) {
    let stamp = f.snapshot().stamp;
    let id = f.cx.update(|cx| {
        f.document
            .update(cx, |d, cx| d.request_slot_preview(stamp, command, cx))
    });
    f.cx.run_until_parked();
    let result = f.cx.read(
        |cx| match &f.document.read(cx).slot_preview().unwrap().status {
            SlotPreviewStatus::Ready(preview) => preview.clone(),
            state => panic!("preview: {state:?}"),
        },
    );
    (id, result)
}
fn accept(f: &Fixture, id: &SlotPreviewId) -> Arc<AuthoringReceipt> {
    let task =
        f.cx.update(|cx| f.document.update(cx, |d, cx| d.apply_slot_preview(id, cx)))
            .unwrap();
    ready(&f.cx, task).unwrap()
}
fn numbers() -> Numbers {
    Numbers {
        tc: "8".into(),
        sequence: "9".into(),
    }
}

#[test]
fn every_authoring_slot_command_previews_exact_bytes_applies_and_undoes_once() {
    let f = Fixture::new(fixture::SOURCE, Some(fixture::CSV.as_bytes()));
    assert_eq!(f.plan().csv.bytes, fixture::CSV.as_bytes());
    let ids: Vec<_> = f.plan().document.rows().iter().map(|row| row.id).collect();
    let a = ids[0];
    let b = ids[1];
    let c = ids[2];
    let s = fixture::SOURCE;
    let csv = fixture::CSV;
    let first_block = "  slot 1 window 10\r\n    FakeA p=one | first\r\n    FakeB @7 | second\r\n# between\r\n\r\n";
    let last_block = "  slot 1 window 30\r\n    FakeE\r\n";
    let first_csv = "1,1,FakeA,p=one,10,first\n1,1,FakeB,,7,second\n# between\n\n";
    let tc_first = format!("tc 1\r\n{first_block}  slot 2 window 20\r\n    FakeC\r\n");
    let tc_last = format!("tc 1\r\n{last_block}");
    let duplicated_slots = "tc \"8\"\r\n  slot 9 window 10\r\n    FakeA p=one | first\r\n    FakeB @7 | second\r\n# between\r\n\r\ntc \"8\"\r\n  slot 9 window 30\r\n    FakeE\r\n";
    let duplicated_tc = "tc 8\r\n  slot 1 window 10\r\n    FakeA p=one | first\r\n    FakeB @7 | second\r\n# between\r\n\r\n  slot 2 window 20\r\n    FakeC\r\ntc 8\r\n  slot 1 window 30\r\n    FakeE\r\n";
    let new_block = "tc \"8\"\r\n  slot \"9\"\r\nraw \"8,9,,,,\\n\"\r\n";
    let cases = vec![
        (SlotCommand::SetRow { row: a, field: RowField::Command, value: "FakeNew".into() }, s.replacen("FakeA", "FakeNew", 1), csv.replacen("FakeA", "FakeNew", 1)),
        (SlotCommand::SetRow { row: a, field: RowField::WindowTime, value: "50".into() }, s.replacen("FakeA p=one", "FakeA @50 p=one", 1), csv.replacen("p=one,10", "p=one,50", 1)),
        (SlotCommand::SetRow { row: a, field: RowField::Description, value: "changed".into() }, s.replacen("first", "changed", 1), csv.replacen("first", "changed", 1)),
        (SlotCommand::Param { row: a, command: ParamCommand::SetValue { index: 0, value: "two".into() } }, s.replacen("p=one", "p=two", 1), csv.replacen("p=one", "p=two", 1)),
        (SlotCommand::Param { row: a, command: ParamCommand::Rename { index: 0, key: "q".into() } }, s.replacen("p=one", "q=one", 1), csv.replacen("p=one", "q=one", 1)),
        (SlotCommand::Param { row: a, command: ParamCommand::Insert { index: 1, key: "q".into(), value: "two".into() } }, s.replacen("p=one", "p=one;q=two", 1), csv.replacen("p=one", "p=one;q=two", 1)),
        (SlotCommand::Param { row: a, command: ParamCommand::Remove { index: 0 } }, s.replacen("p=one", "\"\"", 1), csv.replacen("p=one", "", 1)),
        (SlotCommand::SetWindow { slot: SLOT, value: "50".into() }, s.replace("window 10", "window 50").replace("window 30", "window 50"), csv.replace("p=one,10", "p=one,50").replace("FakeE,,30", "FakeE,,50")),
        (SlotCommand::InsertRow { slot: SLOT, at: SlotPosition::Before(b), row: NewRow { command: "FakeNew".into(), params: "x=y".into(), window_time: "4".into(), description: "new".into() }, newline: None }, s.replacen("    FakeB", "    FakeNew @4 x=y | new\r\n    FakeB", 1), csv.replacen("1,1,FakeB", "1,1,FakeNew,x=y,4,new\n1,1,FakeB", 1)),
        (SlotCommand::DeleteRow { row: a }, s.replace("    FakeA p=one | first\r\n", ""), csv.replace("1,1,FakeA,p=one,10,first\n", "")),
        (SlotCommand::DuplicateRow { row: a, newline: None }, s.replacen("    FakeA p=one | first\r\n", "    FakeA p=one | first\r\n    FakeA p=one | first\r\n", 1), csv.replacen("1,1,FakeA,p=one,10,first\n", "1,1,FakeA,p=one,10,first\n1,1,FakeA,p=one,10,first\n", 1)),
        (SlotCommand::MoveRow { slot: SLOT, row: b, at: SlotPosition::Before(a), newline: None }, s.replacen("    FakeA p=one | first\r\n    FakeB @7 | second\r\n", "    FakeB @7 | second\r\n    FakeA p=one | first\r\n", 1), csv.replacen("1,1,FakeA,p=one,10,first\n1,1,FakeB,,7,second\n", "1,1,FakeB,,7,second\n1,1,FakeA,p=one,10,first\n", 1)),
        (SlotCommand::Renumber { target: NumberTarget::Row(a), numbers: NumberChange { tc: Some("8".into()), sequence: Some("9".into()) } }, s.replacen("    FakeA p=one | first\r\n", "tc \"8\"\r\n  slot \"9\" window \"10\"\r\n    FakeA p=one | first\r\ntc \"1\"\r\n  slot \"1\" window \"10\"\r\n", 1), csv.replacen("1,1,FakeA", "8,9,FakeA", 1)),
        (SlotCommand::Renumber { target: NumberTarget::Slot(SLOT), numbers: NumberChange { tc: None, sequence: Some("9".into()) } }, s.replace("slot 1 window", "slot 9 window"), csv.replace("1,1,Fake", "1,9,Fake")),
        (SlotCommand::Renumber { target: NumberTarget::TestCase(1), numbers: NumberChange { tc: Some("8".into()), sequence: None } }, s.replace("tc 1\r\n", "tc 8\r\n"), csv.replace("1,1,Fake", "8,1,Fake").replace("1,2,Fake", "8,2,Fake")),
        (SlotCommand::DuplicateSlot { slot: SLOT, numbers: numbers(), newline: None }, s.replacen("tc 3\r\n", &format!("{duplicated_slots}tc 3\r\n"), 1), csv.replacen("broken,line", "8,9,FakeA,p=one,10,first\n8,9,FakeB,,7,second\n# between\n\n8,9,FakeE,,30,\nbroken,line", 1)),
        (SlotCommand::DeleteSlot { slot: SLOT }, s.replace(first_block, "").replace(last_block, ""), csv.replace(first_csv, "").replace("1,1,FakeE,,30,\n", "")),
        (SlotCommand::DuplicateTestCase { tc: 1, new_tc: "8".into(), newline: None }, s.replacen("tc 3\r\n", &format!("{duplicated_tc}tc 3\r\n"), 1), csv.replacen("broken,line", "8,1,FakeA,p=one,10,first\n8,1,FakeB,,7,second\n# between\n\n8,2,FakeC,,20,\n8,1,FakeE,,30,\nbroken,line", 1)),
        (SlotCommand::DeleteTestCase { tc: 1 }, s.replace(&tc_first, "").replace(&tc_last, ""), csv.replace(first_csv, "").replace("1,2,FakeC,,20,\n", "").replace("1,1,FakeE,,30,\n", "")),
        (SlotCommand::NewSlot { numbers: numbers(), at: DocumentPosition::After(c), newline: None }, s.replacen("tc 2\r\n", &format!("{new_block}tc 2\r\n"), 1), csv.replacen("2,1,FakeD", "8,9,,,,\n2,1,FakeD", 1)),
        (SlotCommand::NewTestCase { numbers: numbers(), at: DocumentPosition::After(c), newline: None }, s.replacen("tc 2\r\n", &format!("{new_block}tc 2\r\n"), 1), csv.replacen("2,1,FakeD", "8,9,,,,\n2,1,FakeD", 1)),
    ];
    for (command, source, csv) in cases {
        let label = format!("{command:?}");
        let (id, p) = preview(&f, command);
        assert_eq!(f.snapshot().source.source(), s, "preview mutated: {label}");
        assert_eq!(
            p.authoring().unwrap().generated_csv(),
            csv.as_bytes(),
            "preview CSV: {label}"
        );
        assert!(
            matches!(accept(&f, &id).result, AuthoringResult::Edited(Ok(ref o)) if o.changed),
            "{label}"
        );
        assert_eq!(f.snapshot().source.source(), source, "source: {label}");
        assert_eq!(f.plan().csv.bytes, csv.as_bytes(), "applied CSV: {label}");
        f.apply(DocumentCommand::Undo);
        assert_eq!(f.snapshot().source.source(), s, "undo source: {label}");
        assert_eq!(
            f.plan().csv.bytes,
            fixture::CSV.as_bytes(),
            "undo CSV: {label}"
        );
        assert!(!f.snapshot().can_undo, "one step: {label}");
    }
}

#[test]
fn authoring_window_overrides_row_renumber_and_move_impacts_keep_id_correspondence() {
    let f = Fixture::new(fixture::SOURCE, None);
    let rows: Vec<_> = f.plan().document.rows().iter().map(|r| r.id).collect();
    let (_, p) = preview(
        &f,
        SlotCommand::SetWindow {
            slot: SLOT,
            value: "50".into(),
        },
    );
    assert_eq!(
        p.cells().iter().map(|cell| cell.row).collect::<Vec<_>>(),
        [rows[0], rows[4]]
    );
    assert_eq!(p.authoring().unwrap().changed_lines().len(), 2);
    let (_, p) = preview(
        &f,
        SlotCommand::Renumber {
            target: NumberTarget::Row(rows[0]),
            numbers: NumberChange {
                tc: Some("8".into()),
                sequence: Some("9".into()),
            },
        },
    );
    assert_eq!(
        p.cells()
            .iter()
            .map(|cell| (cell.row, cell.column))
            .collect::<Vec<_>>(),
        [
            (rows[0], hbs_doc::Column::Tc),
            (rows[0], hbs_doc::Column::Sequence)
        ]
    );
    assert!(!p.authoring().unwrap().reparented().is_empty());
    assert!(p.inserted().is_empty() && p.removed().is_empty());
    let catalog = Arc::new(knowledge::catalog(vec![
        knowledge::supplied("FakeA", hbs_catalog::CommandKind::Action, vec![], ""),
        knowledge::supplied("FakeB", hbs_catalog::CommandKind::Wait, vec![], ""),
    ]));
    f.cx.update(|cx| {
        f.project.update(cx, |project, cx| {
            project.set_catalog(Some(catalog.clone()), cx)
        })
    });
    f.cx.run_until_parked();
    let command = SlotCommand::MoveRow {
        slot: SLOT,
        row: rows[1],
        at: SlotPosition::Before(rows[0]),
        newline: None,
    };
    let (_, p) = preview(&f, command.clone());
    let plan = f.plan();
    let csv_preview = crate::slots::prepare(
        &plan.document,
        plan.stamp.clone(),
        p.catalog_generation().clone(),
        Some(&catalog),
        &command,
    )
    .unwrap();
    assert_eq!(p.impacts(), csv_preview.impacts());
    assert!(p.inserted().is_empty() && p.removed().is_empty());
    assert_eq!(
        p.moved().iter().map(|r| r.row).collect::<Vec<_>>(),
        [rows[1]]
    );
    let moved = p.authoring().unwrap().moved_lines();
    assert_eq!(moved.len(), 1);
    assert_eq!((moved[0].before.number, moved[0].after.number), (5, 4));
    assert_eq!(moved[0].before.line, moved[0].after.line);
}

#[test]
fn params_use_the_csv_pair_editor_decoded_value() {
    let f = Fixture::new(SOURCE, None);
    f.edit(vec![Edit::SetField {
        line: f.line(3),
        field: Field::Params,
        value: "p=one;q=two".into(),
    }]);
    let plan = f.plan();
    let row = plan.document.rows()[0].id;
    for command in [
        ParamCommand::SetValue {
            index: 0,
            value: "x;y=z".into(),
        },
        ParamCommand::Rename {
            index: 0,
            key: "renamed".into(),
        },
        ParamCommand::Insert {
            index: 1,
            key: "new".into(),
            value: "a;b".into(),
        },
        ParamCommand::Remove { index: 0 },
    ] {
        let command = SlotCommand::Param { row, command };
        let (_, p) = preview(&f, command.clone());
        let csv_preview = crate::slots::prepare(
            &plan.document,
            plan.stamp.clone(),
            p.catalog_generation().clone(),
            None,
            &command,
        )
        .unwrap();
        assert_eq!(p.cells()[0].after_value, csv_preview.cells()[0].after_value);
    }
}

#[test]
fn preview_rejection_staleness_supersession_and_queued_recheck_leave_source_intact() {
    let f = Fixture::new(SOURCE, None);
    let row = f.plan().document.rows()[0].id;
    let command = SlotCommand::SetWindow {
        slot: SLOT,
        value: "500".into(),
    };
    let (id, _) = preview(&f, command.clone());
    let (next, _) = preview(&f, command.clone());
    assert_eq!(
        f.cx.update(|cx| f.document.update(cx, |d, cx| d.apply_slot_preview(&id, cx)))
            .err(),
        Some(SlotError::Superseded)
    );
    f.edit(vec![Edit::SetField {
        line: f.line(3),
        field: Field::Description,
        value: "changed".into(),
    }]);
    assert_eq!(
        f.cx.read(|cx| f.document.read(cx).slot_preview_freshness(cx)),
        Some(Freshness::Stale)
    );
    assert_eq!(
        f.cx.update(|cx| f
            .document
            .update(cx, |d, cx| d.apply_slot_preview(&next, cx)))
            .err(),
        Some(SlotError::Stale)
    );
    f.apply(DocumentCommand::Undo);
    let stamp = f.snapshot().stamp;
    f.cx.update(|cx| {
        f.document.update(cx, |d, cx| {
            d.request_slot_preview(
                stamp,
                SlotCommand::SetRow {
                    row,
                    field: RowField::Command,
                    value: String::new(),
                },
                cx,
            )
        })
    });
    f.cx.run_until_parked();
    f.cx.read(|cx| {
        assert!(matches!(
            &f.document.read(cx).slot_preview().unwrap().status,
            SlotPreviewStatus::Failed(SlotError::AuthoringEdit(
                hbs_script::EditError::EmptyCommand
            ))
        ))
    });
    assert_eq!(f.snapshot().source.source(), SOURCE);
    let (id, _) = preview(&f, command);
    let (release, gate) = futures::channel::oneshot::channel();
    let pause = f.send(DocumentCommand::Pause(gate));
    let pending = f.send(AuthoringCommand::Edit {
        base: None,
        edits: vec![Edit::SetField {
            line: f.line(3),
            field: Field::Description,
            value: "queued".into(),
        }],
    });
    let apply =
        f.cx.update(|cx| f.document.update(cx, |d, cx| d.apply_slot_preview(&id, cx)))
            .unwrap();
    assert_eq!(
        f.cx.update(|cx| f.document.update(cx, |d, cx| d.apply_slot_preview(&id, cx)))
            .err(),
        Some(SlotError::AlreadySubmitted)
    );
    release.send(()).unwrap();
    ready(&f.cx, pause).unwrap();
    ready(&f.cx, pending).unwrap();
    assert!(matches!(
        ready(&f.cx, apply).unwrap().result,
        AuthoringResult::Edited(Err(AuthoringError::Stale { .. }))
    ));
    assert_eq!(
        f.snapshot().source.source(),
        "tc 1\n  slot 1 window 300\n    FakeA | queued\n    FakeB\n"
    );
    let invalid = Fixture::new("tc\n", None);
    let stamp = invalid.snapshot().stamp;
    invalid.cx.update(|cx| {
        invalid.document.update(cx, |d, cx| {
            d.request_slot_preview(
                stamp,
                SlotCommand::SetWindow {
                    slot: SLOT,
                    value: "1".into(),
                },
                cx,
            )
        })
    });
    invalid.cx.run_until_parked();
    invalid.cx.read(|cx| {
        assert!(matches!(
            &invalid.document.read(cx).slot_preview().unwrap().status,
            SlotPreviewStatus::Failed(SlotError::AuthoringPlan(_))
        ))
    });
    assert_eq!(invalid.snapshot().source.source(), "tc\n");
}

#[test]
fn measure_t086_authoring_slot_previews() {
    // 10,000 data rows in 100 blocks. The edited slot has 100 rows; report that scope.
    let mut source = String::from("tc 1\n");
    for slot in 1..=100 {
        source.push_str(&format!("  slot {slot} window 10\n"));
        for _ in 0..100 {
            source.push_str("    FakeA\n");
        }
    }
    let f = Fixture::new(&source, None);
    let row = f.plan().document.rows()[0].id;
    for command in [
        SlotCommand::SetWindow {
            slot: SLOT,
            value: "20".into(),
        },
        SlotCommand::Renumber {
            target: NumberTarget::Row(row),
            numbers: NumberChange {
                tc: Some("2".into()),
                sequence: Some("3".into()),
            },
        },
    ] {
        let label = format!("{command:?}");
        let start = Instant::now();
        let (_, p) = preview(&f, command);
        eprintln!(
            "T086 measure: {label}, source_bytes={}, source_lines={}, data_rows=10000, elapsed={:?}",
            source.len(),
            f.snapshot().source.lines().len(),
            start.elapsed()
        );
        assert!(p.changed());
        assert!(p.inserted().is_empty() && p.removed().is_empty());
        assert_eq!(f.snapshot().source.source(), source);
    }
}

#[test]
fn slot_tc_renumber_and_new_block_preserve_siblings_behind_comments() {
    let source = "tc 1\n  slot 1 window 10\n    FakeA\n# keep\n  slot 2 window 20\n    FakeB";
    let f = Fixture::new(source, None);
    let row = f.plan().document.rows()[0].id;
    let (id, p) = preview(
        &f,
        SlotCommand::Renumber {
            target: NumberTarget::Slot(SLOT),
            numbers: NumberChange {
                tc: Some("8".into()),
                sequence: Some("9".into()),
            },
        },
    );
    assert_eq!(p.authoring().unwrap().generated_csv(), b"TC#,Sequence,Command,Params,WindowTime,Description\n8,9,FakeA,,10,\n# keep\n1,2,FakeB,,20,\n");
    accept(&f, &id);
    assert_eq!(
        f.snapshot().source.source(),
        "tc 1\ntc \"8\"\n  slot 9 window 10\n    FakeA\n# keep\ntc \"1\"\n  slot 2 window 20\n    FakeB"
    );
    f.apply(DocumentCommand::Undo);
    let (id, p) = preview(
        &f,
        SlotCommand::NewSlot {
            numbers: numbers(),
            at: DocumentPosition::After(row),
            newline: None,
        },
    );
    assert_eq!(p.authoring().unwrap().generated_csv(), b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeA,,10,\n8,9,,,,\n# keep\n1,2,FakeB,,20,\n");
    accept(&f, &id);
    assert_eq!(
        f.snapshot().source.source(),
        "tc 1\n  slot 1 window 10\n    FakeA\ntc \"8\"\n  slot \"9\"\nraw \"8,9,,,,\\n\"\ntc \"1\"\n  slot \"1\" window \"10\"\n# keep\n  slot 2 window 20\n    FakeB"
    );
    f.apply(DocumentCommand::Undo);
    assert_eq!(f.snapshot().source.source(), source);
}

#[test]
fn source_eof_duplication_and_noop_preserve_history_and_both_bytes() {
    let source = "tc 1\r\n  slot 1 window 300\r\n    FakeA";
    let f = Fixture::new(source, None);
    let row = f.plan().document.rows()[0].id;
    let (id, p) = preview(
        &f,
        SlotCommand::DuplicateRow {
            row,
            newline: Some(Newline::Lf),
        },
    );
    assert_eq!(
        p.authoring().unwrap().generated_csv(),
        b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeA,,300,\n1,1,FakeA,,300,\n"
    );
    accept(&f, &id);
    assert_eq!(
        f.snapshot().source.source(),
        "tc 1\r\n  slot 1 window 300\r\n    FakeA\n    FakeA"
    );
    f.apply(DocumentCommand::Undo);
    let original = f.snapshot();
    let (id, p) = preview(
        &f,
        SlotCommand::SetWindow {
            slot: SLOT,
            value: "300".into(),
        },
    );
    assert!(!p.changed());
    assert!(p.cells().is_empty());
    assert!(matches!(accept(&f, &id).result, AuthoringResult::Edited(Ok(ref o)) if !o.changed));
    assert_eq!(f.snapshot().stamp, original.stamp);
    assert!(f.snapshot().can_redo);
    assert!(!f.snapshot().can_undo);
    let (id, p) = preview(
        &f,
        SlotCommand::DuplicateSlot {
            slot: SLOT,
            numbers: numbers(),
            newline: Some(Newline::CrLf),
        },
    );
    assert_eq!(
        p.authoring().unwrap().generated_csv(),
        b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeA,,300,\n8,9,FakeA,,300,\n"
    );
    accept(&f, &id);
    assert_eq!(
        f.snapshot().source.source(),
        "tc 1\r\n  slot 1 window 300\r\n    FakeA\r\ntc \"8\"\r\n  slot 9 window 300\r\n    FakeA"
    );
    f.apply(DocumentCommand::Undo);
    assert_eq!(f.snapshot().source.source(), source);
}

#[test]
fn latest_preview_wins_and_catalog_generation_alone_invalidates_ready_result() {
    let f = Fixture::new(SOURCE, None);
    let catalog = Arc::new(knowledge::snapshot());
    f.cx.update(|cx| {
        f.project
            .update(cx, |p, cx| p.set_catalog(Some(catalog.clone()), cx))
    });
    f.cx.run_until_parked();
    let stamp = f.snapshot().stamp;
    let first = f.cx.update(|cx| {
        f.document.update(cx, |d, cx| {
            d.request_slot_preview(
                stamp.clone(),
                SlotCommand::SetWindow {
                    slot: SLOT,
                    value: "10".into(),
                },
                cx,
            )
        })
    });
    let last = f.cx.update(|cx| {
        f.document.update(cx, |d, cx| {
            d.request_slot_preview(
                stamp.clone(),
                SlotCommand::SetWindow {
                    slot: SLOT,
                    value: "20".into(),
                },
                cx,
            )
        })
    });
    f.cx.run_until_parked();
    assert_eq!(
        f.cx.read(|cx| f.document.read(cx).slot_preview().unwrap().id.clone()),
        last
    );
    assert_eq!(
        f.cx.update(|cx| f
            .document
            .update(cx, |d, cx| d.apply_slot_preview(&first, cx)))
            .err(),
        Some(SlotError::Superseded)
    );
    f.cx.update(|cx| {
        f.project
            .update(cx, |p, cx| p.set_catalog(Some(catalog.clone()), cx))
    });
    assert_eq!(
        f.cx.read(|cx| f.document.read(cx).slot_preview_freshness(cx)),
        Some(Freshness::Current)
    );
    f.cx.update(|cx| {
        f.project.update(cx, |p, cx| {
            p.set_catalog(Some(Arc::new((*catalog).clone())), cx)
        })
    });
    assert_eq!(
        f.cx.read(|cx| f.document.read(cx).slot_preview_freshness(cx)),
        Some(Freshness::Stale)
    );
    assert_eq!(
        f.cx.update(|cx| f
            .document
            .update(cx, |d, cx| d.apply_slot_preview(&last, cx)))
            .err(),
        Some(SlotError::Stale)
    );
    assert_eq!(f.snapshot().stamp, stamp);
    let warnings =
        f.cx.read(|cx| f.document.read(cx).request_wait_warnings(cx));
    assert!(matches!(ready(&f.cx, warnings), WaitWarnings::Stale));
}
