//! T019 acceptance 26: bounded, fake, in-memory release measurement.
//! This standalone example is not linked into the product library.
//! No runner, files, network, devices, or desktop interaction.

use std::{fmt::Write, hint::black_box, sync::Arc, time::Instant};

use hbs_catalog::{Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, Versions};
use hbs_debug::{Breakpoints, Location, Operation, OperationOutcome, Session};
use hbs_doc::{Document, Editor, Revision};
use hbs_plan::{Plan, calculate};

const SAMPLES: usize = 7;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if cfg!(debug_assertions) {
        return Err("run this measurement with --release".into());
    }
    let catalog = fake_catalog()?;
    println!(
        "FAKE T019 replay; samples={SAMPLES} warmup=1; all times median nanoseconds; \
         parse/plan/breakpoint-input preparation and session drop excluded; \
         start includes index allocation and breakpoint resolution; \
         continue/step exclude session start; step includes loop/result checks; \
         one session alive at a time"
    );
    println!(
        "rows,layout,slots,positions,step_calls,start_0_ns,start_1000_ns,continue_ns,step_all_ns"
    );
    for row_count in [10_000, 20_000] {
        for rows_per_slot in [row_count, 10] {
            measure(row_count, rows_per_slot, &catalog)?;
        }
    }
    Ok(())
}

fn fake_catalog() -> Result<Catalog, Box<dyn std::error::Error>> {
    let contract = ContractId::new("HC-154")?;
    let mut command = Command::new("FakeReplayAction", Evidence::unverified(contract.clone()));
    command.kind = Knowledge::unverified(CommandKind::Action, contract);
    Ok(Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![command],
    ))
}

fn measure(
    row_count: usize,
    rows_per_slot: usize,
    catalog: &Catalog,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut source = String::from("TC#,Sequence,Command,Params,WindowTime,Description\n");
    for index in 0..row_count {
        writeln!(
            source,
            "1,{},FakeReplayAction,,0,fake measurement",
            index / rows_per_slot + 1
        )?;
    }
    let editor = Editor::new(Document::from_text(&source));
    let revision = editor.revision();
    let plan = Arc::new(calculate(editor.document(), Some(catalog)));
    let empty = Breakpoints::default();
    let thousand = Breakpoints::new(
        plan.rows
            .iter()
            .step_by(row_count / 1_000)
            .take(1_000)
            .map(|row| row.id),
    );
    if thousand.rows().len() != 1_000 {
        return Err("fake input did not produce 1000 distinct row breakpoints".into());
    }
    let slot_count = row_count / rows_per_slot;
    // One boundary and one end per slot, one position per Action, and final PlanEnd.
    // 문서 03 §1 L8~L9; T019 decisions 2, 3, 9 and acceptance 11.
    let step_calls = row_count + 2 * slot_count;
    let mut start_zero = Vec::with_capacity(SAMPLES);
    let mut start_thousand = Vec::with_capacity(SAMPLES);
    let mut continued = Vec::with_capacity(SAMPLES);
    let mut stepped = Vec::with_capacity(SAMPLES);
    for sample in 0..=SAMPLES {
        let start_zero_ns = time_start(&plan, revision, &empty)?;
        let start_thousand_ns = time_start(&plan, revision, &thousand)?;
        let continue_ns = time_continue(&plan, revision, &empty)?;
        let step_ns = time_steps(&plan, revision, &empty, step_calls)?;
        if sample > 0 {
            start_zero.push(start_zero_ns);
            start_thousand.push(start_thousand_ns);
            continued.push(continue_ns);
            stepped.push(step_ns);
        }
    }
    let layout = if rows_per_slot == row_count {
        "one_slot"
    } else {
        "ten_rows_per_slot"
    };
    println!(
        "{row_count},{layout},{slot_count},{},{step_calls},{},{},{},{}",
        step_calls + 1,
        median(&mut start_zero)?,
        median(&mut start_thousand)?,
        median(&mut continued)?,
        median(&mut stepped)?,
    );
    Ok(())
}

fn time_start(
    plan: &Arc<Plan>,
    revision: Revision,
    breakpoints: &Breakpoints,
) -> Result<u128, Box<dyn std::error::Error>> {
    let start = Instant::now();
    let session = black_box(Session::start(
        black_box(Arc::clone(plan)),
        revision,
        black_box(breakpoints),
    )?);
    let elapsed = start.elapsed().as_nanos();
    black_box(session.position());
    // Session destruction occurs after timing; no sample keeps previous sessions alive.
    drop(session);
    Ok(elapsed)
}

fn time_continue(
    plan: &Arc<Plan>,
    revision: Revision,
    breakpoints: &Breakpoints,
) -> Result<u128, Box<dyn std::error::Error>> {
    let mut session = Session::start(Arc::clone(plan), revision, breakpoints)?;
    let start = Instant::now();
    let result = black_box(session.execute(black_box(Operation::Continue)));
    let elapsed = start.elapsed().as_nanos();
    if result.position.location != Location::PlanEnd
        || !matches!(result.outcome, OperationOutcome::Moved { .. })
    {
        return Err("continue did not reach the fake plan end".into());
    }
    Ok(elapsed)
}

fn time_steps(
    plan: &Arc<Plan>,
    revision: Revision,
    breakpoints: &Breakpoints,
    step_calls: usize,
) -> Result<u128, Box<dyn std::error::Error>> {
    let mut session = Session::start(Arc::clone(plan), revision, breakpoints)?;
    let start = Instant::now();
    for _ in 0..step_calls {
        let result = black_box(session.execute(black_box(Operation::StepIn)));
        if !matches!(result.outcome, OperationOutcome::Moved { .. }) {
            return Err("step in did not advance through the fake plan".into());
        }
    }
    let elapsed = start.elapsed().as_nanos();
    if session.position().location != Location::PlanEnd {
        return Err("step count did not end at the fake plan end".into());
    }
    Ok(elapsed)
}

fn median(samples: &mut [u128]) -> Result<u128, &'static str> {
    samples.sort_unstable();
    samples.get(samples.len() / 2).copied().ok_or("no samples")
}
