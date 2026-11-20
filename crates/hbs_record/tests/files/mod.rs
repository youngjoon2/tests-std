//! The data files of contract 19: the bytes of each reference record, of `variants.lines`, of
//! the digest file and of the texts it hashes, and the digests the records cite.

use hbs_catalog::fixtures::digest_supply_v1;
use hbs_record::fixtures::{
    TEXT_DIGESTS_RUNS, TEXT_RAW_RESULTS, TEXT_RUN_PEER_FAULTS, TEXT_VARIANTS, events_peer_faults,
    line_variants, registry_digest, run_input_digest_fail_current, run_input_digest_fail_teardown,
    run_input_digest_foreign_setpoint, run_input_digest_limit_static, run_input_digest_no_verdict,
    run_input_digest_nothing, run_input_digest_pass, run_input_digest_peer_faults,
    run_input_digest_sim_lost,
};
use hbs_record::{EventBody, InputKind};
use hbs_schema::{Digest, Source};

use crate::support::{lines, scenarios};

/// LF line ends, no carriage return, no BOM, no tab, one final line feed, no empty line.
fn assert_plain_lines(name: &str, text: &str) {
    assert!(!text.starts_with('\u{feff}'), "{name}: BOM");
    assert!(!text.contains('\r'), "{name}: carriage return");
    assert!(!text.contains('\t'), "{name}: tab");
    assert!(text.ends_with('\n'), "{name}: no final line feed");
    assert!(
        lines(text).iter().all(|line| !line.is_empty()),
        "{name}: empty line"
    );
}

#[test]
fn every_reference_record_has_one_line_per_typed_event() {
    for scenario in scenarios() {
        assert_plain_lines(scenario.id, scenario.record);
        assert_eq!(
            lines(scenario.record).len(),
            (scenario.events)().len(),
            "{}",
            scenario.id
        );
    }
    // Plan 1.3, counted from the timelines: header to tail.
    let counts: Vec<usize> = scenarios()
        .iter()
        .map(|scenario| lines(scenario.record).len())
        .collect();
    assert_eq!(counts, [32, 37, 40, 3, 13, 2, 13, 41, 11]);
}

#[test]
fn variants_lines_has_its_version_line_and_one_line_per_typed_variant() {
    assert_plain_lines("variants.lines", TEXT_VARIANTS);
    let all = lines(TEXT_VARIANTS);
    assert_eq!(all[0], "hbs-lines 1 record");
    assert_eq!(all.len() - 1, line_variants().len());
    assert_eq!(line_variants().len(), 45);
}

/// The digest of the bytes a test includes here is not computed (this crate computes no
/// digest); the listed values are compared with the values the fixtures give.
fn digest_lines() -> Vec<(String, String)> {
    let all = lines(TEXT_DIGESTS_RUNS);
    assert_eq!(all[0], "hbs-digests 1");
    all[1..]
        .iter()
        .map(|line| {
            let Some((digest, path)) = line.split_once("  ") else {
                panic!("`{line}` is not `<digest>  <path>`");
            };
            assert!(Digest::new(digest).is_some(), "`{digest}`");
            assert!(!path.contains(' '), "`{path}`");
            (digest.to_owned(), path.to_owned())
        })
        .collect()
}

#[test]
fn runs_txt_lists_the_registry_and_every_run_input_digest() {
    assert_plain_lines("runs.txt", TEXT_DIGESTS_RUNS);
    let listed = digest_lines();
    let expected = [
        (registry_digest(), "registry"),
        (run_input_digest_pass(), "run_pass"),
        (run_input_digest_fail_current(), "run_fail_current"),
        (run_input_digest_fail_teardown(), "run_fail_teardown"),
        (run_input_digest_limit_static(), "run_limit_static"),
        (run_input_digest_foreign_setpoint(), "run_foreign_setpoint"),
        (run_input_digest_nothing(), "run_nothing"),
        (run_input_digest_no_verdict(), "run_no_verdict"),
        (run_input_digest_peer_faults(), "run_peer_faults"),
        (run_input_digest_sim_lost(), "run_sim_lost"),
    ];
    assert_eq!(listed.len(), expected.len());
    for ((digest, path), (fixture, file)) in listed.iter().zip(expected.iter()) {
        assert_eq!(digest, fixture.as_str(), "{file}");
        assert_eq!(path, &format!("fixtures/s1/runs/digest_texts/{file}.txt"));
    }
    // `sim_lost` runs the inputs of `pass`.
    assert_eq!(run_input_digest_sim_lost(), run_input_digest_pass());
}

const HASHED_REGISTRY: &str =
    include_str!("../../../../fixtures/s1/runs/digest_texts/registry.txt");

/// The hashed texts of the run input digests, in the order of `runs.txt`.
const HASHED_RUNS: [(&str, &str); 9] = [
    (
        "pass",
        include_str!("../../../../fixtures/s1/runs/digest_texts/run_pass.txt"),
    ),
    (
        "fail_current",
        include_str!("../../../../fixtures/s1/runs/digest_texts/run_fail_current.txt"),
    ),
    (
        "fail_teardown",
        include_str!("../../../../fixtures/s1/runs/digest_texts/run_fail_teardown.txt"),
    ),
    (
        "limit_static",
        include_str!("../../../../fixtures/s1/runs/digest_texts/run_limit_static.txt"),
    ),
    (
        "foreign_setpoint",
        include_str!("../../../../fixtures/s1/runs/digest_texts/run_foreign_setpoint.txt"),
    ),
    (
        "nothing",
        include_str!("../../../../fixtures/s1/runs/digest_texts/run_nothing.txt"),
    ),
    (
        "no_verdict",
        include_str!("../../../../fixtures/s1/runs/digest_texts/run_no_verdict.txt"),
    ),
    (
        "peer_faults",
        include_str!("../../../../fixtures/s1/runs/digest_texts/run_peer_faults.txt"),
    ),
    (
        "sim_lost",
        include_str!("../../../../fixtures/s1/runs/digest_texts/run_sim_lost.txt"),
    ),
];

#[test]
fn the_hashed_texts_are_the_lines_of_plan_3_11_over_the_owners_digests() {
    // One line `type <type id> <file digest>` per loaded type file, sorted by bytes.
    assert_eq!(
        HASHED_REGISTRY,
        format!("type supply@1 {}\n", digest_supply_v1().as_str())
    );
    for ((id, text), scenario) in HASHED_RUNS.iter().zip(scenarios()) {
        assert_eq!(*id, scenario.id);
        let expected = format!(
            "test {}\ndut {}\nsim {}\nregistry {}\n",
            (scenario.test)().as_str(),
            (scenario.dut)().as_str(),
            (scenario.sim)().as_str(),
            registry_digest().as_str()
        );
        assert_eq!(*text, expected, "{id}");
        assert_plain_lines(id, text);
    }
}

/// Every `sha256:` digest a text holds, in order.
fn cited(text: &str) -> Vec<&str> {
    let prefix = "sha256:";
    text.match_indices(prefix)
        .map(|(at, _)| {
            text.get(at..at + prefix.len() + 64)
                .unwrap_or_else(|| panic!("a digest is cut at byte {at}"))
        })
        .collect()
}

#[test]
fn every_record_cites_exactly_the_digests_of_its_inputs() {
    for scenario in scenarios() {
        let mut expected = [
            (scenario.test)(),
            (scenario.dut)(),
            (scenario.sim)(),
            registry_digest(),
            (scenario.input)(),
            digest_supply_v1(),
        ];
        expected.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        let mut found: Vec<&str> = cited(scenario.record);
        for digest in &found {
            assert!(Digest::new(digest).is_some(), "{}: `{digest}`", scenario.id);
        }
        found.sort_unstable();
        found.dedup();
        let expected: Vec<&str> = expected.iter().map(Digest::as_str).collect();
        assert_eq!(found, expected, "{}", scenario.id);
    }
}

#[test]
fn every_typed_header_cites_the_digests_of_its_inputs() {
    for scenario in scenarios() {
        let events = (scenario.events)();
        let EventBody::Header(header) = &events[0].body else {
            panic!("{}: the first line is not the header", scenario.id);
        };
        assert_eq!(header.target, Source::Simulated);
        assert_eq!(header.dut.input, (scenario.dut)(), "{}", scenario.id);
        assert_eq!(header.sim_model, Some((scenario.sim)()), "{}", scenario.id);
        assert_eq!(header.registry, registry_digest(), "{}", scenario.id);
        assert_eq!(header.input_digest, (scenario.input)(), "{}", scenario.id);
        let inputs: Vec<(InputKind, Digest)> = header
            .inputs
            .iter()
            .map(|input| (input.kind, input.input.clone()))
            .collect();
        assert_eq!(
            inputs,
            [
                (InputKind::Test, (scenario.test)()),
                (InputKind::Dut, (scenario.dut)()),
                (InputKind::Sim, (scenario.sim)()),
                (InputKind::Type, digest_supply_v1()),
            ],
            "{}",
            scenario.id
        );
        // The four masked places hold the mask.
        assert_eq!(header.tool.version, "*");
        assert_eq!(header.run, "*");
        assert_eq!(header.started_utc, "*");
        assert!(header.inputs.iter().all(|input| input.path == "*"));
    }
}

#[test]
fn the_raw_results_of_peer_faults_are_the_texts_of_both_records() {
    assert_plain_lines("peer_faults_results.lines", TEXT_RAW_RESULTS);
    let all = lines(TEXT_RAW_RESULTS);
    assert_eq!(all[0], "hbs-lines 1 raw result");
    assert_eq!(all.len(), 3);
    // The typed record holds each text as the detail of a read that was not understood.
    let texts: Vec<String> = events_peer_faults()
        .iter()
        .filter_map(|event| match &event.body {
            EventBody::Read(read) => read.detail.as_ref().and_then(|detail| detail.text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, all[1..]);
    // The written record holds each text once, as a JSON string: quotes escaped.
    for raw in &all[1..] {
        let escaped = raw.replace('"', "\\\"");
        assert_eq!(TEXT_RUN_PEER_FAULTS.matches(&escaped).count(), 1, "{raw}");
    }
}
