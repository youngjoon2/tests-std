use hbs_record::{ExportError, ExportFormat, Header, RunResult, export};
use hbs_schema::{ClockName, Source, Verdict, VerdictKind};
fn no_verdict() -> (Header, RunResult) {
    let events = hbs_record::fixtures::events_no_verdict();
    let hbs_record::EventBody::Header(header) = &events[0].body else {
        panic!("missing header")
    };
    (
        header.clone(),
        hbs_record::fold(&events).unwrap_or_else(|e| panic!("Invalid hand record: {e:?}")),
    )
}
#[test]
fn completed_simulation_without_judging_lines_is_skipped_and_preserves_zero_checks() {
    let (header, run) = no_verdict();
    assert_eq!(
        export(&header, &run, ExportFormat::Junit)
            .unwrap()
            .as_bytes(),
        include_bytes!("../../../../fixtures/s7/export/no-verdict.xml")
    );
    assert_eq!(
        export(&header, &run, ExportFormat::Csv).unwrap().as_bytes(),
        include_bytes!("../../../../fixtures/s7/export/no-verdict.csv")
    );
}
#[test]
fn every_bench_verdict_keeps_source_checks_reason_and_reported_capability() {
    let (mut h, mut r) = no_verdict();
    h.target = Source::Bench;
    h.clock = ClockName::Engine;
    h.run = "example".into();
    r.source = Source::Bench;
    h.roles[0].source = Source::Bench;
    h.roles[0].verification = vec![hbs_record::CapabilityVerification {
        capability: hbs_record::Capability::Base,
        level: hbs_record::VerificationLevel::Declared,
    }];
    let template = r.tests.pop().unwrap();
    h.inputs
        .iter_mut()
        .find(|i| i.input == template.step.input)
        .unwrap()
        .path = "samples.hbt".into();
    let table = include_str!("../../../../fixtures/s7/export/outcomes.tsv");
    for (index, line) in table.lines().skip(2).enumerate() {
        let cols: Vec<_> = line.split('\t').collect();
        let mut t = template.clone();
        t.verdict = Verdict::from_parts(
            VerdictKind::parse(cols[0]).unwrap(),
            (!cols[1].is_empty()).then_some(cols[1]),
        )
        .unwrap();
        t.checks = cols[2].parse().unwrap();
        t.title = if index == 0 { "A & \"B\", C" } else { cols[0] }.into();
        t.step.line = (index + 1) as u32;
        r.tests.push(t);
    }
    assert_eq!(
        export(&h, &r, ExportFormat::Junit).unwrap().as_bytes(),
        include_bytes!("../../../../fixtures/s7/export/bench.xml")
    );
    assert_eq!(
        export(&h, &r, ExportFormat::Csv).unwrap().as_bytes(),
        include_bytes!("../../../../fixtures/s7/export/bench.csv")
    );
}
#[test]
fn record_failures_are_run_level_and_raw_values_are_never_sanitized_into_another_title() {
    let (h, mut r) = no_verdict();
    r.complete = false;
    r.rehearsal = true;
    r.control_lost = true;
    let xml = export(&h, &r, ExportFormat::Junit).unwrap();
    assert!(xml.contains("hbs [simulated] [rehearsal]"));
    assert!(xml.contains("classname=\"hbs.run\" name=\"[run]\""));
    assert!(xml.contains("type=\"오류\" message=\"incomplete; control_lost\""));
    r.tests[0].title = "first\nsecond\tlast".into();
    assert!(
        export(&h, &r, ExportFormat::Junit)
            .unwrap()
            .contains("first&#10;second&#9;last")
    );
    r.tests[0].title = "bad\u{0}title".into();
    assert_eq!(
        export(&h, &r, ExportFormat::Junit),
        Err(ExportError::InvalidXmlCharacter('\0'))
    );
    assert!(
        export(&h, &r, ExportFormat::Csv)
            .unwrap()
            .contains("bad\0title")
    );
    r.source = Source::Bench;
    assert_eq!(
        export(&h, &r, ExportFormat::Csv),
        Err(ExportError::SourceMismatch)
    );
}
