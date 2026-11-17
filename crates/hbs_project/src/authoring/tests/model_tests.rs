use super::*;
use crate::fixtures::plan_knowledge as knowledge;
use crate::{
    derived::DerivedResult,
    run::{RecordedAuthoringState, RunAuthoringSource, RunSource},
};

#[test]
fn locations_use_current_source_ids_within_a_lifetime_and_never_retarget() {
    let f = Fixture::new(
        "tc 1\n  slot 1\n    FakeA\ntc 1\n  slot 1\nraw \"1,1,FakeRaw,,,\\n\"",
        None,
    );
    let initial = f.snapshot();
    let plan = f.plan();
    let row = plan.document.rows()[0].id;
    let raw = plan.document.rows()[1].id;
    let source_line = f.line(3);
    assert_eq!(
        initial.locate_row(&plan.stamp, row).unwrap(),
        SourceLocation {
            line: source_line,
            number: 3
        }
    );
    assert_eq!(initial.locate_row(&plan.stamp, raw).unwrap().number, 6);
    assert_eq!(
        initial
            .locate_slot(&plan.stamp, hbs_plan::SlotKey { tc: 1, sequence: 1 })
            .unwrap()
            .iter()
            .map(|l| l.number)
            .collect::<Vec<_>>(),
        [2, 5]
    );
    assert_eq!(
        initial.rows_for_line(&initial.stamp, source_line).unwrap(),
        [row]
    );
    f.edit(vec![Edit::InsertLine {
        at: LinePosition::Before(source_line),
        value: NewLine::Comment {
            text: "# inserted".into(),
        },
        separator: LineEnding::Lf,
    }]);
    assert_eq!(f.snapshot().locate_row(&plan.stamp, row).unwrap().number, 4);
    f.edit(vec![Edit::DeleteLine { line: source_line }]);
    assert_eq!(
        f.snapshot().locate_row(&plan.stamp, row),
        Err(SourceLocationError::NotInCurrentPlan)
    );
    f.apply(DocumentCommand::Undo);
    assert_eq!(
        f.snapshot().locate_row(&plan.stamp, row).unwrap().line,
        source_line
    );
    f.edit(vec![Edit::Replace {
        range: 0..4,
        text: "tc".into(),
    }]);
    assert!(matches!(
        f.snapshot().locate_row(&plan.stamp, raw),
        Err(SourceLocationError::NoPlan(_))
    ));
    f.apply(DocumentCommand::Reload);
    assert_eq!(
        f.snapshot().locate_row(&plan.stamp, row),
        Err(SourceLocationError::NoCorrespondence)
    );
    assert_eq!(
        f.snapshot().rows_for_line(&initial.stamp, source_line),
        Err(SourceLocationError::NoCorrespondence)
    );
}

fn analysis(f: &Fixture) -> DerivedResult {
    f.cx.read(|cx| {
        f.document
            .read(cx)
            .derived()
            .unwrap()
            .read(cx)
            .last_applied()
            .unwrap()
            .clone()
    })
}

#[test]
fn inherited_wait_warning_uses_supplied_classification_origin_and_exact_analysis_stamp() {
    let source = "tc 1\n  slot 1 window 100\n    FakeDirect\n    FakeDirect @7\n    FakeDirect waitTime=50\n    WaitByName\n    FakeAction\n";
    let f = Fixture::new(source, None);
    let WaitWarnings::Ready {
        warnings,
        cannot_check,
        ..
    } = f.snapshot().wait_warnings(Some(&analysis(&f)))
    else {
        panic!()
    };
    assert!(warnings.is_empty());
    assert_eq!(cannot_check.len(), 5);
    let catalog = knowledge::catalog(vec![
        knowledge::supplied("FakeDirect", hbs_catalog::CommandKind::Wait, vec![], ""),
        knowledge::supplied("WaitByName", hbs_catalog::CommandKind::Action, vec![], ""),
        knowledge::supplied("FakeAction", hbs_catalog::CommandKind::Action, vec![], ""),
    ]);
    f.cx.update(|cx| {
        f.project
            .update(cx, |p, cx| p.set_catalog(Some(Arc::new(catalog)), cx))
    });
    f.cx.run_until_parked();
    let old = analysis(&f);
    let WaitWarnings::Ready {
        warnings,
        cannot_check,
        stamp,
        ..
    } = f.snapshot().wait_warnings(Some(&old))
    else {
        panic!()
    };
    assert!(cannot_check.is_empty());
    assert_eq!(warnings.len(), 1);
    assert_eq!(stamp, f.plan().stamp);
    assert_eq!(warnings[0].source.number, 3);
    assert_eq!(warnings[0].slot.number, 2);
    assert_eq!(warnings[0].row, f.plan().document.rows()[0].id);
    assert_eq!(warnings[0].inherited_window, "100");
    assert!(WaitWarning::NOTICE.contains("HC-154"));
    f.edit(vec![Edit::SetField {
        line: f.line(3),
        field: Field::Description,
        value: "new".into(),
    }]);
    assert!(matches!(
        f.snapshot().wait_warnings(Some(&old)),
        WaitWarnings::Stale
    ));
    f.edit(vec![Edit::Replace {
        range: 0..4,
        text: "tc".into(),
    }]);
    assert!(matches!(
        f.snapshot().wait_warnings(Some(&old)),
        WaitWarnings::NoPlan(_)
    ));
}

#[test]
fn run_source_mapping_regenerates_bytes_and_returns_historical_numbers_only_when_changed() {
    let source = "# historical\r\ntc 1\r\n  slot 1\r\n    FakeA\r\n    FakeA";
    let csv = "TC#,Sequence,Command,Params,WindowTime,Description\n# historical\n1,1,FakeA,,,\n1,1,FakeA,,,\n";
    let mut run = RunSource {
        path: "C:/fake/fake.csv".into(),
        bytes: Arc::from(csv.as_bytes()),
        revision_label: "r7".into(),
        revision: None,
        stamp: None,
        authoring: Some(RunAuthoringSource {
            path: "C:/fake/fake.hbtc".into(),
            bytes: Arc::from(source.as_bytes()),
        }),
    };
    for (current, matches) in [
        (Some(source.as_bytes()), true),
        (Some(b"changed".as_slice()), false),
        (None, false),
    ] {
        let RecordedAuthoringState::Ready(map) = run.authoring_map(current) else {
            panic!()
        };
        let result = map
            .lookup(hbs_doc::ExternalReference {
                tc: "1",
                sequence: "1",
                command: Some("FakeA"),
            })
            .unwrap();
        let hbs_doc::RowLookup::Ambiguous { candidates, .. } = result else {
            panic!()
        };
        assert_eq!(
            candidates
                .iter()
                .map(|row| map.locate_row(*row).unwrap().executed_line)
                .collect::<Vec<_>>(),
            [4, 5]
        );
        assert_eq!(
            map.locate_row(candidates[0]).unwrap().current_line,
            matches.then_some(4)
        );
        assert_eq!(map.current_source_matches, matches);
    }
    run.bytes = Arc::from(b"different CSV".as_slice());
    assert!(matches!(
        run.authoring_map(Some(source.as_bytes())),
        RecordedAuthoringState::CsvMismatch
    ));
    run.authoring = None;
    assert!(matches!(
        run.authoring_map(None),
        RecordedAuthoringState::NoAuthoring
    ));
}
