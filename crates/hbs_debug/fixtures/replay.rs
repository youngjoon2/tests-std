//! FAKE, memory-only UI contract fixture; never an installed runner snapshot.
//! Include this file from an integration test, not a product library.
#![cfg(test)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use hbs_catalog::{Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, Versions};
use hbs_debug::{Breakpoints, Location, Operation};
use hbs_doc::{Document, Editor, Revision};
use hbs_plan::{Plan, SlotKey};

pub const DOCUMENT: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n",
    "2,1,FakeAction,,0,fake later TC\n",
    "1,2,Wait,waitTime=50,0,fake wait\n",
    "1,1,FakeAction,,100,fake first action\n",
    "1,1,FakeExpect,,1000,fake observation\n",
    "1,1,FakeAction,,300,fake second action\n",
    "1,3,FakeExpect,,0,fake observation only\n",
);

pub fn snapshot() -> Catalog {
    let commands = [
        ("FakeAction", CommandKind::Action),
        ("FakeExpect", CommandKind::Expect),
        ("Wait", CommandKind::Wait),
    ]
    .into_iter()
    .map(|(name, kind)| {
        let mut command = Command::new(
            name,
            Evidence::unverified(ContractId::new("HC-159").unwrap()),
        );
        command.kind = Knowledge::unverified(kind, ContractId::new("HC-154").unwrap());
        command
    })
    .collect();
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        commands,
    )
}

pub struct Scenario {
    pub plan: Arc<Plan>,
    pub revision: Revision,
    pub breakpoints: Breakpoints,
    /// Handwritten expected positions, not a trace captured from Session.
    pub steps: Vec<(Operation, Location)>,
}

pub fn scenario() -> Scenario {
    let editor = Editor::new(Document::from_text(DOCUMENT));
    let rows = editor.document().rows();
    let slot11 = SlotKey { tc: 1, sequence: 1 };
    let slot12 = SlotKey { tc: 1, sequence: 2 };
    let slot13 = SlotKey { tc: 1, sequence: 3 };
    let slot21 = SlotKey { tc: 2, sequence: 1 };
    let steps = vec![
        // ux 7 L205; T019 decision 7: step over encounters the interior breakpoint.
        (
            Operation::StepOver,
            Location::Command {
                slot: slot11,
                row: rows[4].id,
            },
        ),
        // T019 decision 3: slot end is an order marker, not an observation-window end.
        (Operation::StepOut, Location::SlotEnd(slot11)),
        (Operation::StepIn, Location::SlotBoundary(slot12)),
        // HC-153 and document 03 section 3 L42: fixture-classified Wait is a step.
        (
            Operation::StepIn,
            Location::Command {
                slot: slot12,
                row: rows[1].id,
            },
        ),
        (Operation::StepOver, Location::SlotEnd(slot12)),
        (Operation::StepOver, Location::SlotBoundary(slot13)),
        // T019 decision 2: an observation-only slot contains no command step.
        (Operation::StepIn, Location::SlotEnd(slot13)),
        (Operation::StepOut, Location::SlotBoundary(slot21)),
        // ux 7 L202; HC-040: continue stops at the next resolved breakpoint.
        (
            Operation::Continue,
            Location::Command {
                slot: slot21,
                row: rows[0].id,
            },
        ),
        (Operation::Continue, Location::PlanEnd),
    ];
    Scenario {
        plan: Arc::new(hbs_plan::calculate(editor.document(), Some(&snapshot()))),
        revision: editor.revision(),
        breakpoints: Breakpoints::new([rows[4].id, rows[0].id]),
        steps,
    }
}
