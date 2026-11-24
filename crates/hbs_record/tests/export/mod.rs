use hbs_record::ExportSource;
use hbs_record::{ExportError, ExportFormat, Header, RunResult, export};
use hbs_schema::{ClockName, Digest, Source, Verdict, VerdictKind};
fn input(digest: &Digest, bytes: &[u8]) -> Result<ExportSource, ExportError> {
    let document =
        hbs_text::TextDocument::parse(bytes).map_err(|e| ExportError::InputUnavailable {
            digest: digest.clone(),
            detail: format!("{e:?}"),
        })?;
    Ok(ExportSource {
        digest: digest.clone(),
        document,
    })
}
fn sample(_: &Digest) -> Result<ExportSource, ExportError> {
    input(
        &hbs_script::fixtures::digest_no_verdict(),
        include_bytes!("../../../../fixtures/s1/project/tests/no_verdict.hbt"),
    )
}
fn bench_digest() -> Digest {
    Digest::new("sha256:cd8d10553149075b9781646cd9c76d8b822a93c24166af50e5ac3a46303cb906")
        .unwrap_or_else(|| panic!("Invalid bench fixture digest"))
}
fn bench(_: &Digest) -> Result<ExportSource, ExportError> {
    input(
        &bench_digest(),
        include_bytes!("../../../../fixtures/s7/export/bench.hbt"),
    )
}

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
        export(&header, &run, ExportFormat::Junit, sample)
            .unwrap()
            .as_bytes(),
        include_bytes!("../../../../fixtures/s7/export/no-verdict.xml")
    );
    assert_eq!(
        export(&header, &run, ExportFormat::Csv, sample)
            .unwrap()
            .as_bytes(),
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
    let mut template = r.tests.pop().unwrap();
    let test_input = h
        .inputs
        .iter_mut()
        .find(|i| i.input == template.step.input)
        .unwrap();
    test_input.input = bench_digest();
    test_input.path = "samples.hbt".into();
    template.step.input = bench_digest();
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
        export(&h, &r, ExportFormat::Junit, bench)
            .unwrap()
            .as_bytes(),
        include_bytes!("../../../../fixtures/s7/export/bench.xml")
    );
    assert_eq!(
        export(&h, &r, ExportFormat::Csv, bench).unwrap().as_bytes(),
        include_bytes!("../../../../fixtures/s7/export/bench.csv")
    );
}
#[test]
fn record_failures_are_run_level_and_raw_values_are_never_sanitized_into_another_title() {
    let (h, mut r) = no_verdict();
    r.complete = false;
    r.rehearsal = true;
    r.control_lost = true;
    let xml = export(&h, &r, ExportFormat::Junit, sample).unwrap();
    assert!(xml.contains("hbs [simulated] [rehearsal]"));
    assert!(xml.contains("classname=\"hbs.run\" name=\"[run]\""));
    assert!(xml.contains("type=\"error\" message=\"incomplete; control_lost\""));
    r.tests[0].title = "first\nsecond\tlast".into();
    assert!(
        export(&h, &r, ExportFormat::Junit, sample)
            .unwrap()
            .contains("first&#10;second&#9;last")
    );
    r.tests[0].title = "bad\u{0}title".into();
    assert_eq!(
        export(&h, &r, ExportFormat::Junit, sample),
        Err(ExportError::InvalidXmlCharacter('\0'))
    );
    assert!(
        export(&h, &r, ExportFormat::Csv, sample)
            .unwrap()
            .contains("bad\0title")
    );
    r.source = Source::Bench;
    assert_eq!(
        export(&h, &r, ExportFormat::Csv, sample),
        Err(ExportError::SourceMismatch)
    );
}

#[test]
fn missing_input_mismatched_digest_and_missing_test_line_fail_the_projection() {
    let (h, mut r) = no_verdict();
    for format in [ExportFormat::Junit, ExportFormat::Csv] {
        assert!(matches!(
            export(&h, &r, format, |d| Err(ExportError::InputUnavailable {
                digest: d.clone(),
                detail: "missing input".into()
            })),
            Err(ExportError::InputUnavailable { .. })
        ));
        assert!(matches!(
            export(&h, &r, format, |d| {
                let mut s = sample(d)?;
                s.digest = hbs_schema::fixtures::digest('9');
                Ok(s)
            }),
            Err(ExportError::DigestMismatch { .. })
        ));
    }
    r.tests[0].step.line = 2;
    assert!(matches!(
        export(&h, &r, ExportFormat::Csv, sample),
        Err(ExportError::MissingTest { line: 2, .. })
    ));
}

#[test]
fn rehearsal_run_issue_and_ambiguous_path_match_the_hand_report() {
    let (mut h, mut r) = no_verdict();
    let mut alias = h
        .inputs
        .iter()
        .find(|i| i.input == r.tests[0].step.input)
        .unwrap()
        .clone();
    alias.path = "alias.hbt".into();
    h.inputs.push(alias);
    h.run = "a\tb\rc\nd".into();
    r.complete = false;
    r.rehearsal = true;
    r.control_lost = true;
    assert_eq!(
        export(&h, &r, ExportFormat::Junit, sample)
            .unwrap()
            .as_bytes(),
        include_bytes!("../../../../fixtures/s7/export/run-edge.xml")
    );
    assert_eq!(
        export(&h, &r, ExportFormat::Csv, sample)
            .unwrap()
            .as_bytes(),
        include_bytes!("../../../../fixtures/s7/export/run-edge.csv")
    );
}

#[test]
fn confirmed_end_is_clear_and_each_other_run_outcome_has_its_record_spelling() {
    use hbs_record::{ArmEvent, ArmState, EndState, EndStateResult, FaultKind};
    let (h, mut r) = no_verdict();
    let end = |state| EndStateResult {
        role: hbs_schema::fixtures::name("main"),
        channel: "7".into(),
        state,
    };
    r.end_states = vec![end(EndState::Confirmed)];
    assert!(
        !export(&h, &r, ExportFormat::Junit, sample)
            .unwrap()
            .contains("[run]")
    );
    for (state, word) in [
        (EndState::Unknown, "unknown"),
        (EndState::Failed, "failed"),
        (EndState::Commanded, "commanded"),
    ] {
        r.end_states = vec![end(state)];
        let reason = format!("main/7={word}");
        assert!(
            export(&h, &r, ExportFormat::Junit, sample)
                .unwrap()
                .contains(&format!("<error type=\"error\" message=\"{reason}\"/>"))
        );
        assert!(
            export(&h, &r, ExportFormat::Csv, sample)
                .unwrap()
                .contains(&format!(",error,{reason},,"))
        );
    }
    r.tests.clear();
    r.end_states.clear();
    assert!(
        export(&h, &r, ExportFormat::Junit, sample)
            .unwrap()
            .contains("<skipped type=\"skipped\" message=\"no_tests\"/>")
    );
    assert!(
        export(&h, &r, ExportFormat::Csv, sample)
            .unwrap()
            .contains(",skipped,no_tests,,")
    );
    r.refused = true;
    r.arm_refusal = Some(ArmEvent {
        state: ArmState::Refused,
        reason: None,
        at: hbs_schema::Nanos(0),
        clock: ClockName::Engine,
    });
    r.faults.push(FaultKind::PortLost);
    r.end_states.push(end(EndState::Failed));
    let reason = "refused; arm.refused; port_lost; main/7=failed";
    assert!(
        export(&h, &r, ExportFormat::Junit, sample)
            .unwrap()
            .contains(&format!("<error type=\"error\" message=\"{reason}\"/>"))
    );
    assert!(
        export(&h, &r, ExportFormat::Csv, sample)
            .unwrap()
            .contains(&format!(",error,{reason},,"))
    );
}

#[test]
fn duplicate_test_ids_fail_both_formats_and_user_characters_follow_each_encoding() {
    let (h, mut run) = no_verdict();
    for format in [ExportFormat::Csv, ExportFormat::Junit] {
        assert!(matches!(
            export(&h, &run, format, |d| input(
                d,
                b"\n\ntest Example\n  id one\n  id two\n"
            )),
            Err(ExportError::AmbiguousId { line: 3, .. })
        ));
    }
    for (title, csv, xml) in [
        ("one\rtwo", "\"one\rtwo\"", "one&#13;two"),
        ("one\ntwo", "\"one\ntwo\"", "one&#10;two"),
        ("<source>", "<source>", "&lt;source&gt;"),
    ] {
        run.tests[0].title = title.into();
        assert!(
            export(&h, &run, ExportFormat::Csv, sample)
                .unwrap()
                .contains(&format!(",{csv},"))
        );
        assert!(
            export(&h, &run, ExportFormat::Junit, sample)
                .unwrap()
                .contains(&format!("name=\"{xml}\""))
        );
    }
}
