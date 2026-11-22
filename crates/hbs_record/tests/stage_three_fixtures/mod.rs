//! The record-side self-checks use kind/position and typed facts, never wire field names.

use hbs_record::fixtures::{
    TEXT_RUN_S3_DEMO_FAN_LIMIT, TEXT_RUN_S3_LIMIT_STATIC, TEXT_VARIANTS_C,
    events_s3_demo_fan_limit, events_s3_limit_static, exit_s3_demo_fan_limit, exit_s3_limit_static,
    line_variants_c, result_s3_demo_fan_limit, result_s3_limit_static,
};
use hbs_record::{EventBody, IdentityReport, RefusalStage, VerificationLevel, exit_code};
use hbs_schema::Source;

const OLD_LIMIT: &str = include_str!("../../../../fixtures/s2/runs/a_limit_static.run.jsonl");
const OLD_FAN: &str = include_str!("../../../../fixtures/s2/demo/runs/demo_fan_limit.run.jsonl");

fn plain(text: &str) {
    assert!(!text.starts_with('\u{feff}'));
    assert!(!text.contains(['\r', '\t']));
    assert!(text.ends_with('\n') && !text.ends_with("\n\n"));
    assert!(
        text.lines()
            .all(|line| !line.is_empty() && line.trim_end() == line)
    );
}

fn kind(body: &EventBody) -> &'static str {
    match body {
        EventBody::Header(_) => "header",
        EventBody::Arm(_) => "arm",
        EventBody::Pause(_) => "pause",
        EventBody::Ladder(_) => "ladder",
        EventBody::Connection(_) => "connection",
        EventBody::ControlLost(_) => "control_lost",
        EventBody::JournalFailure(_) => "journal_failure",
        EventBody::NodeError(_) => "node_error",
        EventBody::Safe(_) => "safe",
        EventBody::EndState(_) => "end_state",
        EventBody::Stream(_) => "event",
        EventBody::Refused(_) => "refused",
        EventBody::Fault(_) => "fault",
        EventBody::Tail => "tail",
        other => panic!("unexpected hand variant: {other:?}"),
    }
}

#[test]
fn the_three_files_have_plain_bytes_and_each_line_matches_its_typed_kind_place_and_source() {
    // Mutation: a missing/renumbered/swapped line, or bench provenance on a rehearsal fact.
    assert_eq!(TEXT_VARIANTS_C.lines().next(), Some("hbs-lines 1 record"));
    let variants = line_variants_c();
    assert_eq!(variants.len(), 43);
    for (text, events, skip) in [
        (TEXT_VARIANTS_C, variants, 1),
        (TEXT_RUN_S3_LIMIT_STATIC, events_s3_limit_static(), 0),
        (TEXT_RUN_S3_DEMO_FAN_LIMIT, events_s3_demo_fan_limit(), 0),
    ] {
        plain(text);
        let written: Vec<_> = text.lines().skip(skip).collect();
        assert_eq!(written.len(), events.len());
        for ((line, event), n) in written.into_iter().zip(events).zip(0u64..) {
            let parts: Vec<_> = line.split('"').collect();
            assert_eq!(parts[3], kind(&event.body));
            assert_eq!(parts[6], format!(":{n},"));
            assert_eq!(event.n, n);
            assert!(line.ends_with(&format!("\"{}\"}}", event.source.as_str())));
        }
    }
}

#[test]
fn reissued_records_change_only_the_refusal_stage_and_keep_hand_results() {
    // Mutation: reissued header/digest/diagnostic changes, or a changed exit-code expectation.
    for (old, new, events, result, expected) in [
        (
            OLD_LIMIT,
            TEXT_RUN_S3_LIMIT_STATIC,
            events_s3_limit_static(),
            result_s3_limit_static(),
            exit_s3_limit_static(),
        ),
        (
            OLD_FAN,
            TEXT_RUN_S3_DEMO_FAN_LIMIT,
            events_s3_demo_fan_limit(),
            result_s3_demo_fan_limit(),
            exit_s3_demo_fan_limit(),
        ),
    ] {
        assert_eq!(old.lines().count(), 3);
        assert_eq!(new, old.replace("\"preflight\"", "\"static_check\""));
        assert_eq!(events.len(), 3);
        let EventBody::Header(header) = &events[0].body else {
            panic!("header")
        };
        assert_eq!(header.record, 1);
        assert!(header.arming.is_none() && header.bench.is_none());
        let EventBody::Refused(refusal) = &events[1].body else {
            panic!("expected a rejected run")
        };
        assert_eq!(refusal.stage, RefusalStage::StaticCheck);
        assert_eq!(refusal.diagnostics.len(), 1);
        assert!(result.refused && result.complete);
        assert_eq!(exit_code(&result), expected);
    }
    // Whole fold of StaticCheck is still an explicit N4r boundary (fold.rs). Do not pin
    // that temporary error as the expected result of these new references.
}

#[test]
fn the_hand_headers_distinguish_unknown_identity_job_failures_and_real_verification_levels() {
    // Mutation: absent/unreadable/duplicate reports collapse, false becomes an error, or levels inflate.
    let events = line_variants_c();
    let EventBody::Header(bench) = &events[0].body else {
        panic!("bench header")
    };
    assert_eq!(events[0].source, Source::Bench);
    assert_eq!(
        bench.roles[0]
            .verification
            .iter()
            .map(|v| v.level)
            .collect::<Vec<_>>(),
        [
            VerificationLevel::Declared,
            VerificationLevel::SelfSimulated,
            VerificationLevel::Declared
        ]
    );
    let jobs = &bench.arming.as_ref().unwrap().jobs;
    assert_eq!(jobs[0].in_job, Ok(true));
    assert_eq!(jobs[1].in_job, Ok(false));
    assert!(
        jobs[2].in_job.is_err() && jobs[2].kill_on_close.is_err() && jobs[2].breakaway.is_err()
    );
    let devices = &bench.bench.as_ref().unwrap().devices;
    assert_eq!(devices.len(), 8);
    assert_eq!(
        devices.iter().map(|v| v.state).collect::<Vec<_>>(),
        [
            hbs_record::IdentityLabel::Matched,
            hbs_record::IdentityLabel::NotDeclared,
            hbs_record::IdentityLabel::Mismatched,
            hbs_record::IdentityLabel::Mismatched,
            hbs_record::IdentityLabel::Mismatched,
            hbs_record::IdentityLabel::Mismatched,
            hbs_record::IdentityLabel::Mismatched,
            hbs_record::IdentityLabel::Unverifiable,
        ]
    );
    assert_eq!(devices[7].reported, IdentityReport::NoQuery);
    assert!(!devices[7].expected.is_empty());
    assert_eq!(devices[1].reported, IdentityReport::NoQuery);
    assert_eq!(devices[2].reported, IdentityReport::Absent);
    assert!(matches!(&devices[3].reported, IdentityReport::Unreadable { raw } if !raw.is_empty()));
    let IdentityReport::Fields(duplicate) = &devices[6].reported else {
        panic!("duplicate fields")
    };
    assert_eq!(duplicate.len(), 2);
    assert_eq!(duplicate[0].0, duplicate[1].0);
    assert!(duplicate[1].1.is_empty());
    let EventBody::Header(rehearsal) = &events[1].body else {
        panic!("rehearsal")
    };
    assert_eq!(events[1].source, Source::Simulated);
    assert!(rehearsal.arming.as_ref().unwrap().rehearsal);
    assert!(rehearsal.arming.as_ref().unwrap().permit.is_none());
    let EventBody::Header(simulated) = &events[2].body else {
        panic!("simulation")
    };
    assert!(simulated.arming.is_none() && simulated.bench.is_none());
}
