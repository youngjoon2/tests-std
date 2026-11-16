//! Fake, in-memory release measurement; no runner, files, network or device access.
use std::{hint::black_box, time::Instant};

use hbs_catalog::{Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, Versions};
use hbs_doc::{Column, Document, Edit, Editor};
use hbs_plan::calculate;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contract = ContractId::new("HC-154")?;
    let mut action = Command::new("FakeAction", Evidence::unverified(contract.clone()));
    action.kind = Knowledge::unverified(CommandKind::Action, contract.clone());
    let mut expectation = Command::new("FakeExpectation", Evidence::unverified(contract.clone()));
    expectation.kind = Knowledge::unverified(CommandKind::Expect, contract.clone());
    let catalog = Catalog::new(
        Versions {
            runner: Knowledge::unverified("FAKE-RUNNER-T013".into(), contract.clone()),
            catalog: Knowledge::unverified("FAKE-CATALOG-T013".into(), contract),
            kb: Knowledge::NotProvided,
        },
        vec![action, expectation],
    );
    let mut source = String::from("TC#,Sequence,Command,Params,WindowTime,Description\n");
    for index in 0..10_000 {
        let name = if index % 2 == 0 {
            "FakeAction"
        } else {
            "FakeExpectation"
        };
        source.push_str(&format!(
            "{},{},{name},,100,fake\n",
            index / 100 + 1,
            index % 100 / 2 + 1
        ));
    }
    let document = Document::from_text(&source);
    let mut initial = Vec::new();
    let mut edits = Vec::new();
    let mut recalculations = Vec::new();
    for sample in 0..12 {
        // One fresh editor per sample: history/snapshots do not accumulate.
        let mut editor = Editor::new(document.clone());
        let row = editor
            .document()
            .rows()
            .get(5000)
            .ok_or("missing fake row")?
            .id;
        let start = Instant::now();
        drop(black_box(calculate(
            black_box(editor.document()),
            Some(black_box(&catalog)),
        )));
        let initial_ns = start.elapsed().as_nanos();
        let start = Instant::now();
        editor.apply(&[Edit::SetCell {
            row,
            column: Column::WindowTime,
            value: "300".into(),
        }])?;
        let edit_ns = start.elapsed().as_nanos();
        let start = Instant::now();
        drop(black_box(calculate(
            black_box(editor.document()),
            Some(black_box(&catalog)),
        )));
        let recalc_ns = start.elapsed().as_nanos();
        if sample > 0 {
            initial.push(initial_ns);
            edits.push(edit_ns);
            recalculations.push(recalc_ns);
        }
    }
    println!(
        "rows=10000 slots=5000 bytes={} samples=11 warmup=1; plan allocation/drop included; parse excluded",
        source.len()
    );
    report("initial_plan", &mut initial)?;
    report("edit_only", &mut edits)?;
    report("recalculated_plan", &mut recalculations)?;
    Ok(())
}

fn report(label: &str, samples: &mut [u128]) -> Result<(), &'static str> {
    samples.sort_unstable();
    let min = samples.first().ok_or("no samples")?;
    let median = samples.get(samples.len() / 2).ok_or("no median")?;
    let max = samples.last().ok_or("no samples")?;
    println!("{label}_ns min={min} median={median} max={max}");
    Ok(())
}
