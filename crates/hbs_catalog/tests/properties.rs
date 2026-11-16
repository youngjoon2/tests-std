use hbs_catalog::{
    Catalog, Command, ContractId, Evidence, Knowledge, Lookup, NameSource, Versions,
};
use proptest::{prelude::*, test_runner::RngSeed};
use std::ops::Range;

fn text() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop_oneof![
            3 => prop::sample::select(vec!['a', 'A', 'b', 'B', '가', '글', '🧪', '\0', '\r', '\n', 'Ä', 'ä', '\u{301}']),
            1 => any::<char>(),
        ],
        0..64,
    )
    .prop_map(|chars| chars.into_iter().collect())
}

fn catalog(records: Vec<(String, Vec<String>)>) -> Catalog {
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        records
            .into_iter()
            .map(|(name, aliases)| {
                let mut command = Command::new(name, Evidence::unverified(contract_id("HC-159")));
                command.aliases = Knowledge::unverified(aliases, contract_id("HC-159"));
                command
            })
            .collect(),
    )
}

type Hit = (usize, NameSource, String, Vec<Range<usize>>);

fn verify(catalog: &Catalog, query: &str) {
    let query_chars: Vec<char> = query.chars().collect();
    let mut exact = Vec::new();
    let mut partial = Vec::new();
    for (index, command) in catalog.commands().iter().enumerate() {
        let names = std::iter::once((NameSource::Name, &command.name)).chain(
            command
                .aliases
                .value()
                .into_iter()
                .flatten()
                .enumerate()
                .map(|(i, a)| (NameSource::Alias(i), a)),
        );
        for (source, name) in names {
            let chars: Vec<char> = name.chars().collect();
            // Independent scalar-vector oracle (WU-7 / HC-188), no byte offsets
            // or production search helpers. Query length and every char matter.
            let equal = |slice: &[char]| {
                slice.len() == query_chars.len()
                    && slice
                        .iter()
                        .zip(&query_chars)
                        .all(|(a, b)| a.eq_ignore_ascii_case(b))
            };
            if equal(&chars) {
                exact.push((
                    index,
                    source,
                    name.clone(),
                    std::iter::once(0..chars.len()).collect(),
                ));
            }
            if !query_chars.is_empty() {
                let ranges: Vec<_> = chars
                    .windows(query_chars.len())
                    .enumerate()
                    .filter(|(_, window)| equal(window))
                    .map(|(start, _)| start..start + query_chars.len())
                    .collect();
                if !ranges.is_empty() {
                    partial.push((index, source, name.clone(), ranges));
                }
            }
        }
    }
    let flatten = |found: Vec<hbs_catalog::CommandMatch<'_>>| -> Vec<Hit> {
        found
            .into_iter()
            .flat_map(|candidate| {
                assert_eq!(
                    candidate.matching_evidence,
                    Evidence::unverified(contract_id("HC-188"))
                );
                candidate.names.into_iter().map(move |name| {
                    (
                        candidate.command_index,
                        name.source,
                        name.spelling.to_owned(),
                        name.locations.into_iter().map(|r| r.characters).collect(),
                    )
                })
            })
            .collect()
    };
    let expected_commands: std::collections::BTreeSet<_> = exact.iter().map(|hit| hit.0).collect();
    let actual_exact = match catalog.lookup(query) {
        Lookup::Missing => {
            assert_eq!(expected_commands.len(), 0);
            Vec::new()
        }
        Lookup::Unique(candidate) => {
            assert_eq!(expected_commands.len(), 1);
            flatten(vec![candidate])
        }
        Lookup::Ambiguous(candidates) => {
            assert!(expected_commands.len() > 1);
            assert_eq!(candidates.len(), expected_commands.len());
            flatten(candidates)
        }
    };
    // ER-5 / TS-1: correctness and total coverage, not merely absence of panic.
    assert_eq!(actual_exact, exact);
    assert_eq!(flatten(catalog.search(query)), partial);
    assert_eq!(catalog.search(query), catalog.search(query));
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        rng_seed: RngSeed::Fixed(8008),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn arbitrary_unicode_matches_scalar_oracle(
        records in prop::collection::vec((text(), prop::collection::vec(text(), 0..4)), 0..10),
        query in text(),
    ) {
        let snapshot = catalog(records);
        verify(&snapshot, &query);
        verify(&snapshot, "");
        for command in snapshot.commands() {
            verify(&snapshot, &command.name);
            let middle: String = command.name.chars().skip(1).take(3).collect();
            verify(&snapshot, &middle);
            if let Some(aliases) = command.aliases.value() {
                for alias in aliases { verify(&snapshot, alias); }
            }
        }
    }
}

#[test]
fn long_unicode_and_control_inputs_are_not_truncated() {
    // ER-5 / WU-7: 100,006 scalars, including non-BMP and control characters.
    let prefix = "가🧪\0\r\n".repeat(20_000);
    let name = format!("{prefix}FakeZz");
    let snapshot = catalog(vec![(name.clone(), vec![format!("{prefix}FakeAlias")])]);
    let Lookup::Unique(found) = snapshot.lookup(&name) else {
        panic!("long exact input lost")
    };
    assert_eq!(found.names[0].locations[0].characters, 0..100_006);
    assert_eq!(
        snapshot.search("zZ")[0].names[0].locations[0].characters,
        100_004..100_006
    );
    assert_eq!(
        snapshot.search("\0\r\n")[0].names[0].locations.len(),
        20_000
    );
    assert!(snapshot.search(&format!("{name}FakeAbsent")).is_empty());
    assert_eq!(
        snapshot.lookup(&format!("{name}FakeAbsent")),
        Lookup::Missing
    );
}

fn contract_id(text: &str) -> ContractId {
    match ContractId::new(text) {
        Ok(contract) => contract,
        Err(error) => panic!("invalid test contract: {error}"),
    }
}
