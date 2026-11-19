//! Fake in-memory release measurement. No files, processes, devices or growing history.
use std::{hint::black_box, time::Instant};

use hbs_catalog::{
    Catalog, Command, CommandKind, CommandRole, ContractId, Evidence, EvidenceKind, Knowledge,
    Versions,
};
use hbs_doc::Document;
use hbs_plan::{CheckKind, calculate_analysis};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contract = ContractId::new("HC-190")?;
    let mut commands = Vec::new();
    for (index, name) in [
        "FakeBegin",
        "FakeRx",
        "FakeState",
        "FakeStored",
        "FakeOther",
        "FakeDefine",
        "FakeReference",
        "FakeEnd",
        "FakeWait",
        "FakeMissing",
    ]
    .iter()
    .enumerate()
    {
        let mut command = Command::new(*name, Evidence::unverified(contract.clone()));
        command.kind = Knowledge::known(match index {
            1..=4 | 9 => CommandKind::Expect,
            8 => CommandKind::Wait,
            _ => CommandKind::Action,
        });
        command.roles = Knowledge::unverified(
            vec![match index {
                0 => CommandRole::ResourceStart,
                7 => CommandRole::ResourceStop,
                5 => CommandRole::ContextDefinition,
                _ => CommandRole::ContextReference,
            }],
            contract.clone(),
        );
        command.lifecycle.context_param = Knowledge::known("key".into());
        command.evidence_kind = match index {
            1 => Knowledge::unverified(EvidenceKind::ReceptionWindow, contract.clone()),
            2 => Knowledge::unverified(EvidenceKind::StateCapture, contract.clone()),
            3 => Knowledge::unverified(EvidenceKind::StoredResult, contract.clone()),
            4 => Knowledge::unverified(EvidenceKind::Other("fake future".into()), contract.clone()),
            _ => Knowledge::NotProvided,
        };
        commands.push(command);
    }
    let mut source = String::from("TC#,Sequence,Command,Params,WindowTime,Description\n");
    for index in 0..10_000 {
        let name = &commands[index % 10].name;
        let params = if index % 10 == 8 {
            "key=FAKE-K;waitTime=0"
        } else {
            "key=FAKE-K"
        };
        source.push_str(&format!(
            "{},{},{name},{params},300,fake\n",
            index / 10 + 1,
            index % 10 + 1
        ));
    }
    let catalog = Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        commands,
    );
    let document = Document::from_text(&source);
    let mut samples = Vec::new();
    for sample in 0..8 {
        let start = Instant::now();
        let analysis = black_box(calculate_analysis(
            black_box(&document),
            Some(black_box(&catalog)),
        ));
        let elapsed = start.elapsed().as_nanos();
        if sample == 0 {
            println!(
                "rows=10000 bytes={} evidence={} checks={}",
                source.len(),
                analysis.evidence.len(),
                analysis.checks.len()
            );
            for kind in [
                CheckKind::ExplicitWaitTime,
                CheckKind::ActiveResource,
                CheckKind::ReferenceBeforeDefinition,
            ] {
                println!("{kind:?} {:?}", analysis.check_summary(kind));
            }
        } else {
            samples.push(elapsed);
        }
        drop(analysis);
    }
    samples.sort_unstable();
    println!(
        "release; warmup=1 samples=7; calculate_analysis includes plan, relations, evidence, checks and owned inputs; parsing/drop excluded"
    );
    println!(
        "analysis_ns min={} median={} max={}",
        samples.first().ok_or("no samples")?,
        samples.get(3).ok_or("no median")?,
        samples.last().ok_or("no samples")?
    );
    Ok(())
}
