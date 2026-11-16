//! Opt-in catalog release measurement, entirely fake in-memory data. No time thresholds.
//! This example is not part of the product library or its public surface.
use hbs_catalog::{Catalog, Command, ContractId, Evidence, Knowledge, Versions};
use std::{hint::black_box, time::Instant};

fn measure(label: &str, queries: &[String], iterations: usize, mut operation: impl FnMut(&str)) {
    for query in queries {
        operation(black_box(query));
    }
    for sample in 1..=5 {
        let start = Instant::now();
        for index in 0..iterations {
            operation(black_box(&queries[index % queries.len()]));
        }
        let elapsed = start.elapsed();
        println!(
            "{label} sample={sample} iterations={iterations} total_ms={:.3} us_per_query={:.3}",
            elapsed.as_secs_f64() * 1_000.0,
            elapsed.as_secs_f64() * 1_000_000.0 / iterations as f64
        );
    }
}

fn main() {
    let commands = (0..2_000)
        .map(|index| {
            let mut command = Command::new(
                format!("FakeCommand{index:04}"),
                Evidence::unverified(ContractId::Hc159),
            );
            command.aliases = Knowledge::unverified(
                vec![format!("FakeAlias한글🧪{index:04}")],
                ContractId::Hc159,
            );
            command
        })
        .collect();
    let catalog = Catalog::new(
        Versions {
            runner: Knowledge::unverified("FAKE-MEASURE-RUNNER".into(), ContractId::Hc158),
            catalog: Knowledge::unverified("FAKE-MEASURE-CATALOG".into(), ContractId::Hc158),
            kb: Knowledge::NotProvided,
        },
        commands,
    );
    let exact: Vec<_> = (0..2_000)
        .map(|index| format!("fAKEcOMMAND{index:04}"))
        .collect();
    println!(
        "commands=2000 aliases=2000; construction and warmup excluded; query result allocation/drop included"
    );
    measure("lookup_name_hit", &exact, 100_000, |q| {
        black_box(catalog.lookup(q));
    });
    measure("lookup_name_miss", &["FakeAbsent".into()], 100_000, |q| {
        black_box(catalog.lookup(q));
    });
    // Ten commands per selective query; all 2,000 for the broad query.
    measure(
        "search_selective",
        &["cOMMAND019".into(), "한글🧪199".into()],
        2_000,
        |q| {
            black_box(catalog.search(q));
        },
    );
    measure("search_all", &["fAkE".into()], 200, |q| {
        black_box(catalog.search(q));
    });
}
