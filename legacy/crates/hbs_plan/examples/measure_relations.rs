//! Fake in-memory release measurement. No IO, runner, devices or growing history.
use hbs_catalog::{
    Catalog, Command, CommandKind, CommandRole, ContractId, Evidence, Knowledge, Versions,
};
use hbs_doc::{Column, Document, Edit};
use hbs_plan::{EditSession, calculate_relations, compare_edits};
use std::{hint::black_box, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contract = ContractId::new("HC-190")?;
    let mut commands = Vec::new();
    for (name, role) in [
        ("FakeBegin", CommandRole::ResourceStart),
        ("FakeEnd", CommandRole::ResourceStop),
        ("FakeDefine", CommandRole::ContextDefinition),
        ("FakeReference", CommandRole::ContextReference),
    ] {
        let mut command = Command::new(name, Evidence::unverified(contract.clone()));
        command.kind = Knowledge::unverified(CommandKind::Action, ContractId::new("HC-154")?);
        command.roles = Knowledge::unverified(vec![role], contract.clone());
        command.lifecycle.context_param =
            Knowledge::unverified("key".into(), ContractId::new("HC-159")?);
        commands.push(command);
    }
    let catalog = Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        commands,
    );
    let mut source = String::from("TC#,Sequence,Command,Params,WindowTime,Description\n");
    // 2,500 groups: two resources/context events, crossing TC boundaries.
    for index in 0..10_000 {
        let name = ["FakeBegin", "FakeDefine", "FakeReference", "FakeEnd"][index % 4];
        source.push_str(&format!(
            "{},1,{name},key=FAKE-{},100,fake\n",
            index + 1,
            index / 4
        ));
    }
    let document = Document::from_text(&source);
    let mut relation_times = Vec::new();
    let mut compare_times = Vec::new();
    let mut snapshot_times = Vec::new();
    for sample in 0..8 {
        let start = Instant::now();
        let relations = calculate_relations(black_box(&document), Some(black_box(&catalog)));
        if sample == 0 {
            println!(
                "rows=10000 events={} resources={} contexts={} bytes={}",
                relations.events.len(),
                relations.resources.len(),
                relations.contexts.len(),
                source.len()
            );
        }
        drop(black_box(relations));
        let relation_ns = start.elapsed().as_nanos();
        // Only two document states per sample. Parsing and applying the one-cell
        // edit are excluded; capture (full plan/relations) is measured separately.
        let mut session = EditSession::new(document.clone());
        let before = session.snapshot(Some(&catalog));
        let row = session
            .editor()
            .document()
            .rows()
            .get(5000)
            .ok_or("missing fake row")?
            .id;
        session.apply(&[Edit::SetCell {
            row,
            column: Column::WindowTime,
            value: "300".into(),
        }])?;
        let start = Instant::now();
        let after = session.snapshot(Some(&catalog));
        let snapshot_ns = start.elapsed().as_nanos();
        let start = Instant::now();
        drop(black_box(compare_edits(
            black_box(&before),
            black_box(&after),
        )));
        let compare_ns = start.elapsed().as_nanos();
        if sample > 0 {
            relation_times.push(relation_ns);
            snapshot_times.push(snapshot_ns);
            compare_times.push(compare_ns);
        }
    }
    println!(
        "release; warmup=1 samples=7; parse/edit excluded; relations includes T013 plan and drop; compare includes allocation/drop; snapshots shared"
    );
    report("relations", &mut relation_times)?;
    report("after_snapshot", &mut snapshot_times)?;
    report("compare", &mut compare_times)?;
    // Structural worst case: every start has the same key, no end until EOF.
    // The number of relation facts and source-row references must remain linear.
    for count in [5_000, 10_000] {
        let mut source = String::from("TC#,Sequence,Command,Params,WindowTime,Description\n");
        for index in 0..count {
            source.push_str(&format!("{},1,FakeBegin,key=FAKE-SAME,0,fake\n", index + 1));
        }
        let result = calculate_relations(&Document::from_text(&source), Some(&catalog));
        let references: usize = result
            .resources
            .iter()
            .map(|link| link.state.rows.len())
            .sum();
        println!(
            "overlap_rows={count} events={} resources={} overlaps={} state_row_refs={references}",
            result.events.len(),
            result.resources.len(),
            result
                .resources
                .iter()
                .filter(|link| link.overlaps_previous.is_some())
                .count()
        );
    }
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
