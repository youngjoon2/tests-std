//! T075 prerequisite probes. These exercise the existing dependency contracts;
//! they do not claim that the requested slot-command service is implemented.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use futures::FutureExt;
use gpui::TestAppContext;
use hbs_catalog::{Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, Versions};
use hbs_doc::{Column, Document, Edit, Editor, LineEnding, RowPosition};
use hbs_plan::{EditSession, ImpactKind, ImpactNotice, Outcome, Reason, SlotKey, compare_edits};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\r\n";

fn background(probe: impl FnOnce() + Send + 'static) {
    let cx = TestAppContext::single();
    let task = cx.update(|cx| cx.background_executor().spawn(async move { probe() }));
    cx.run_until_parked();
    task.now_or_never().expect("headless probe must complete");
}

#[test]
fn row_positions_cannot_insert_immediately_after_a_slot_before_comments() {
    background(|| {
        // T075 decision 1: the end of a slot is immediately after its last row.
        // DOC-1 / document 02 section 5 L82: preserve the surrounding source.
        // Interface 1 section 6.2: Before addresses data candidates; End is EOF.
        let source = format!(
            "\u{feff}{HEADER}1,1,FakeAction,,100,first\r\n\
             # fake comment\n\n2,1,FakeAction,,200,other"
        );
        let expected = format!(
            "\u{feff}{HEADER}1,1,FakeAction,,100,first\r\n\
             1,1,FakeNew,,300,new\r\n\
             # fake comment\n\n2,1,FakeAction,,200,other"
        );
        let original = Document::from_text(&source);
        let ids = original.rows().iter().map(|row| row.id).collect::<Vec<_>>();
        assert_eq!(ids.len(), 2);
        let slot = &original.test_cases()[0].slots[0];
        assert_eq!(slot.rows, vec![ids[0]]);

        // Exhaust the public insertion coordinates of this two-row document.
        // None addresses the boundary preceding the comment and blank line.
        for at in [
            RowPosition::Before(ids[0]),
            RowPosition::Before(ids[1]),
            RowPosition::End,
        ] {
            let mut editor = Editor::new(original.clone());
            editor
                .apply(&[Edit::InsertRow {
                    at,
                    values: ["1", "1", "FakeNew", "", "300", "new"].map(str::to_owned),
                    separator: LineEnding::CrLf,
                }])
                .unwrap();
            assert_ne!(editor.document().source(), expected);
            if at == RowPosition::Before(ids[1]) {
                assert_eq!(
                    editor.document().source(),
                    format!(
                        "\u{feff}{HEADER}1,1,FakeAction,,100,first\r\n\
                         # fake comment\n\n1,1,FakeNew,,300,new\r\n\
                         2,1,FakeAction,,200,other"
                    )
                );
            }
            editor.undo().unwrap();
            assert_eq!(editor.document().as_bytes(), source.as_bytes());
            assert_eq!(
                editor
                    .document()
                    .rows()
                    .iter()
                    .map(|row| row.id)
                    .collect::<Vec<_>>(),
                ids
            );
        }
    });
}

#[test]
fn expect_slot_move_retains_plan_uncertainty_instead_of_claiming_changed() {
    background(|| {
        // All classification/role metadata is fabricated, not hilbench evidence.
        let classification = ContractId::new("HC-154").unwrap();
        let mut command = Command::new("FakeExpect", Evidence::unverified(classification.clone()));
        command.kind = Knowledge::unverified(CommandKind::Expect, classification);
        command.roles = Knowledge::unverified(Vec::new(), ContractId::new("HC-190").unwrap());
        let catalog = Catalog::new(
            Versions {
                runner: Knowledge::NotProvided,
                catalog: Knowledge::NotProvided,
                kb: Knowledge::NotProvided,
            },
            vec![command],
        );
        let source = format!("{HEADER}1,1,FakeExpect,,1000,fake");
        let mut session = EditSession::new(Document::from_text(&source));
        let row = session.editor().document().rows()[0].id;
        let before = session.snapshot(Some(&catalog));
        session
            .apply(&[Edit::SetCell {
                row,
                column: Column::Sequence,
                value: "2".into(),
            }])
            .unwrap();
        let impacts = compare_edits(&before, &session.snapshot(Some(&catalog)));
        let placement = impacts
            .impacts
            .iter()
            .find(|impact| impact.kind == ImpactKind::ExpectPlacement)
            .unwrap();

        // Document 03 section 6 L81 / document 02 section 1 L25:
        // evidence scope changes. Interface 6 section 11 explicitly keeps its
        // actual range undetermined. T075 acceptance 6's Changed conflicts with it.
        assert_eq!(impacts.impacts.len(), 5);
        assert_eq!(placement.rows, vec![row]);
        assert_eq!(
            placement.slots,
            vec![
                SlotKey { tc: 1, sequence: 1 },
                SlotKey { tc: 1, sequence: 2 }
            ]
        );
        assert!(
            placement
                .notices
                .contains(&ImpactNotice::EvidenceScopeChanges)
        );
        assert!(matches!(
            &placement.change.outcome,
            Outcome::Undetermined(issues)
                if issues.iter().any(|issue| issue.reason == Reason::EvidenceRangeNotModeled)
        ));
        assert_eq!(
            session.editor().document().source(),
            format!("{HEADER}1,2,FakeExpect,,1000,fake")
        );
        session.undo().unwrap();
        assert_eq!(session.editor().document().source(), source);
        assert_eq!(session.editor().document().rows()[0].id, row);
    });
}
