use super::*;
use hbs_schema::{ClockName, Nanos, Origin, Source};
const HAND: &str = include_str!("../../../../fixtures/s5/control/manual.transcript");
fn body(line: &str) -> Option<&str> {
    let (_, body) = line
        .split_once("\"params\":")
        .or_else(|| line.split_once("\"result\":"))?;
    body.strip_suffix('}')
}
#[test]
fn current_session_roles_explicit_limits_and_observation_clocks_match_the_hand_conversation() {
    let rows: Vec<_> = HAND
        .lines()
        .skip(1)
        .map(body)
        .collect::<Option<_>>()
        .unwrap();
    assert_eq!(rows.len(), 7);
    let idle = ManualRequest::decode(&raw(rows[0])).unwrap().value;
    assert_eq!(
        (idle.session, idle.revision, idle.kind.clone()),
        (7, 4, Known::Known(ManualKind::Read))
    );
    assert!(matches!(&idle.target,ManualTarget::Role(r) if r=="main"));
    check(idle, rows[0]);
    let first = MonitorUpdate::decode(&raw(rows[1])).unwrap().value;
    let r = &first.readings[0];
    assert_eq!(
        (r.origin.clone(), r.source.clone()),
        (Known::Known(Origin::Measured), Known::Known(Source::Bench))
    );
    assert_eq!(r.age(ClockName::Engine, Nanos(14)), Some(Nanos(1)));
    assert_eq!(r.age(ClockName::Device, Nanos(14)), None);
    assert!(
        matches!(&r.value,Some(EvidenceValue::Quantity{value,unit}) if value.to_string()=="2" && unit=="A")
    );
    check(first, rows[1]);
    let reply = ManualResult::decode(&raw(rows[2])).unwrap().value;
    assert_eq!((reply.session, reply.number), (7, 2));
    check(reply, rows[2]);
    let paused = ManualRequest::decode(&raw(rows[3])).unwrap().value;
    assert!(matches!(&paused.at,ManualAt::Halted{run,token:3} if run=="00000001"));
    assert_eq!(paused.args[0].1.unit.as_deref(), Some("V"));
    assert_eq!(paused.kind, Known::Known(ManualKind::Invoke));
    check(paused, rows[3]);
    let endpoint = ManualRequest::decode(&raw(rows[4])).unwrap().value;
    assert!(
        matches!(&endpoint.target,ManualTarget::Endpoint{limits,..} if limits.len()==1 && limits[0].kind=="voltage")
    );
    check(endpoint, rows[4]);
    let gap = MonitorUpdate::decode(&raw(rows[5])).unwrap().value;
    assert_eq!(gap.lost, 1);
    assert!(gap.console.is_empty() && gap.readings.is_empty());
    assert_eq!(gap.issues.len(), 1);
    let issue = &gap.issues[0];
    assert_eq!(issue.kind, Known::Known(MonitorIssueKind::ReadUnavailable));
    assert_eq!(issue.role.as_deref(), Some("main"));
    assert_eq!(issue.reading.as_deref(), Some("current"));
    assert_eq!(issue.detail.as_ref().unwrap().kind, "device_rejected");
    assert_eq!(
        issue.detail.as_ref().unwrap().text.as_deref(),
        Some("example line")
    );
    check(gap, rows[5]);
    let denied = ManualResult::decode(&raw(rows[6])).unwrap().value;
    assert_eq!(denied.outcome, Known::Known(ManualCompletion::GuardRefused));
    assert_eq!(denied.detail.as_ref().unwrap().kind, "effect_refused");
    check(denied, rows[6]);
    for bad in [
        rows[0].replace("\"idle\":", "\"halted\":{},\"idle\":"),
        rows[4].replace("\"endpoint\":{", "\"role\":\"main\",\"endpoint\":{"),
        rows[4].replace(
            "\"limits\":[{\"kind\":\"voltage\",\"max\":{\"value\":\"12\",\"unit\":\"V\"}}]",
            "\"limits\":[]",
        ),
    ] {
        assert!(ManualRequest::decode(&raw(&bad)).is_err());
    }
}

#[test]
fn monitor_subscription_correlates_the_current_generation_in_both_directions() {
    let transcript = include_str!("../../../../fixtures/s5/control/observe.transcript");
    let bodies: Vec<_> = transcript
        .lines()
        .skip(1)
        .map(body)
        .collect::<Option<_>>()
        .unwrap();
    assert_eq!(bodies.len(), 2);
    for row in bodies {
        check(BenchConnection { session: 7 }, row);
    }
}

/// FX-SIMMON: the hand transcript of a simulation run's monitor. Every batch names the run
/// (member `run`, the bench's `session` absent) and reads back to its own bytes, as every credit
/// and the subscribed start do; a batch or a credit with both sessions or none, an empty run, and
/// a bench start that subscribes are refused. The slips: a run batch written with `session`, a
/// batch read that takes either member, the subscription accepted on a bench start.
#[test]
fn a_runs_batches_and_credits_name_the_run_and_only_a_simulated_start_subscribes() {
    let hand = include_str!("../../../../fixtures/s9/sim_monitor/run-monitor.transcript");
    let params = |line: &str| -> Option<String> {
        let message = line
            .strip_prefix("< ")
            .or_else(|| line.strip_prefix("> "))?;
        let (_, body) = message.split_once("\"params\":")?;
        body.strip_suffix('}').map(str::to_owned)
    };
    let lines: Vec<&str> = hand.lines().skip(1).collect();
    let with = |method: Method| -> Vec<String> {
        lines
            .iter()
            .filter(|line| line.contains(&format!("\"method\":\"{}\"", method.as_str())))
            .filter_map(|line| params(line))
            .collect()
    };
    let batches = with(Method::RunMonitorChanged);
    assert_eq!(batches.len(), 5);
    for (n, bytes) in batches.iter().enumerate() {
        let batch = MonitorUpdate::decode(&raw(bytes)).unwrap().value;
        assert_eq!(batch.session, MonitorSession::Run("*".into()));
        assert_eq!(batch.sequence, n as u64 + 1);
        assert_eq!(batch.clock, Known::Known(hbs_schema::ClockName::Virtual));
        assert!(
            batch
                .readings
                .iter()
                .all(|r| r.source == Known::Known(hbs_schema::Source::Simulated))
        );
        check(batch, bytes);
    }
    let credits = with(Method::RunMonitorCredit);
    assert_eq!(credits.len(), 5);
    for (n, bytes) in credits.iter().enumerate() {
        let credit = MonitorCredit::decode(&raw(bytes)).unwrap().value;
        assert_eq!(
            credit,
            MonitorCredit {
                session: MonitorSession::Run("*".into()),
                sequence: n as u64 + 1,
            }
        );
        check(credit, bytes);
    }
    let start = &with(Method::Start)[0];
    let subscribed = Start::decode(&raw(start)).unwrap().value;
    assert_eq!(subscribed.monitor, Some(true));
    check(subscribed.clone(), start);
    // The bench connection's credit keeps its bytes.
    let bench = MonitorCredit {
        session: MonitorSession::Bench(7),
        sequence: 2,
    };
    check(bench, r#"{"session":7,"sequence":2}"#);
    for refused in [
        r#"{"session":7,"run":"00000001","sequence":2}"#,
        r#"{"sequence":2}"#,
        r#"{"run":"","sequence":2}"#,
    ] {
        assert!(MonitorCredit::decode(&raw(refused)).is_err(), "{refused}");
    }
    let mut bench_start = subscribed;
    bench_start.target = Known::Known(Target::Bench);
    bench_start.bench_session = Some(7);
    assert!(bench_start.encode().is_err());
    let read_back = start.replace(
        r#""target":"simulated""#,
        r#""target":"bench","bench_session":7"#,
    );
    assert!(Start::decode(&raw(&read_back)).is_err());
}

#[test]
fn a_lost_answer_cannot_be_read_as_a_device_rejection_or_a_not_sent() {
    let cases = include_str!("../../../../fixtures/s5/control/manual-results.cases");
    let mut lines = cases.lines();
    assert_eq!(lines.next(), Some("hbs-cases 1 manual-result"));
    let rows: Vec<_> = lines.collect();
    assert_eq!(rows, ManualCompletion::ALL.map(|v| v.as_str()));
    for (word, kind) in rows.iter().zip(ManualCompletion::ALL) {
        let bytes = format!(
            r#"{{"session":7,"directory":"example/runs/one","number":2,"outcome":"{word}"}}"#
        );
        let read = ManualResult::decode(&raw(&bytes)).unwrap().value;
        assert_eq!(read.outcome, Known::Known(kind));
        check(read, &bytes);
    }
}

#[test]
fn explicit_manual_session_pins_the_same_device_type_channel_and_limits_for_inspection_and_open() {
    let hand = include_str!("../../../../fixtures/s5/control/manual-scope-options.transcript");
    let mut rows = hand.lines();
    assert_eq!(rows.next(), Some("hbs-transcript 1 control"));
    for verb in ["bench.preflight", "bench.connect"] {
        let line = rows.next().unwrap();
        assert!(line.contains(verb));
        let bytes = body(line).unwrap();
        let files = BenchFiles::decode(&raw(bytes)).unwrap().value;
        let binding = files.manual.as_deref().unwrap();
        assert_eq!(
            (
                &*binding.role,
                &*binding.type_id,
                binding.safe_position.as_deref()
            ),
            ("aux", "demo.fan@1", Some("off"))
        );
        assert!(
            matches!(&binding.target,ManualTarget::Endpoint{device,endpoint,channel,limits} if device=="fan" && endpoint=="ep1" && channel=="ep1" && limits.len()==1 && limits[0].kind=="speed" && limits[0].max.unit.as_deref()==Some("rpm") && limits[0].min.as_ref().unwrap().value.get()==r#""10""#)
        );
        assert!(BenchFiles::decode(&raw(&bytes.replace("demo.fan@1", "demo.fan"))).is_err());
        check(files, bytes);
    }
    assert!(rows.next().is_none());
}

#[test]
fn pack_inspection_returns_the_argv_boundaries_and_grants_match_exact_content() {
    let mut lines = include_str!("../../../../fixtures/s5/control/pack-management.transcript")
        .lines()
        .skip(1);
    let inspect = body(lines.next().unwrap()).unwrap();
    let query = PackAction::decode(&raw(inspect)).unwrap().value;
    assert_eq!(query.operation, Known::Known(PackOperation::Inspect));
    assert!(query.expected.is_none());
    check(query, inspect);
    let report = body(lines.next().unwrap()).unwrap();
    let seen = PackReport::decode(&raw(report)).unwrap().value;
    let inspection = seen.inspection.as_ref().unwrap();
    assert_eq!(
        inspection.commands[0].program.as_deref(),
        Some("C:/example/runtime.exe")
    );
    assert_eq!(
        inspection.commands[0].args,
        [
            "-X",
            "utf8",
            "-u",
            "-B",
            "C:/example/packs/example/entry.py",
            "one argument"
        ]
    );
    assert_eq!(inspection.transports[0].transport, "tcp");
    assert_eq!(
        inspection.verification[0].level,
        Known::Known(VerificationLevel::Declared)
    );
    assert_eq!(seen.place, Known::Known(ReportPlace::Input));
    assert_eq!(seen.state, Known::Known(ReportState::NotEnabled));
    assert!(!inspection.sandbox && inspection.needs_interpreter);
    assert_eq!(inspection.license, "MIT");
    let conflicted = format!(
        r#"{},"conflict":"ambiguous_pin"}}"#,
        report.strip_suffix('}').unwrap()
    );
    let item = PackReport::decode(&raw(&conflicted)).unwrap().value;
    assert_eq!(
        item.conflict,
        Some(Known::Known(PackConflict::AmbiguousPin))
    );
    check(item, &conflicted);
    let pin = seen.pin.clone();
    check(seen, report);
    let enable = body(lines.next().unwrap()).unwrap();
    let req = PackAction::decode(&raw(enable)).unwrap().value;
    assert_eq!(req.operation, Known::Known(PackOperation::Enable));
    assert_eq!(req.project.as_deref(), Some("C:/example/project"));
    assert_eq!(req.expected, Some(pin));
    assert_eq!(req.confirmation.as_deref(), Some("example"));
    check(req, enable);
    assert!(lines.next().is_none());
}

/// ADR 0060: the stated digest of a request (`expected_digest`) and the matched digest of a
/// report (`digest_match`), from the hand transcript `fixtures/s10/control/pack-digest.transcript`
/// (an archive's inspection, a folder's install). Each line reads to its values and writes back
/// to its bytes; a digest not of the one text form is refused both ways; a request without the
/// member keeps the bytes of before (the stage-5 transcript above). Catches the member dropped,
/// written in another place, or read without its form.
#[test]
fn a_stated_digest_and_its_match_cross_with_their_bytes() {
    use hbs_wire::control::{DigestMatch, DigestSubject};
    let mut lines = include_str!("../../../../fixtures/s10/control/pack-digest.transcript")
        .lines()
        .skip(1);
    let digest = |c: char| format!("sha256:{}", c.to_string().repeat(64));
    let inspect = body(lines.next().unwrap()).unwrap();
    let query = PackAction::decode(&raw(inspect)).unwrap().value;
    assert_eq!(query.operation, Known::Known(PackOperation::Inspect));
    assert_eq!(query.expected_digest, Some(digest('1')));
    assert!(query.folder.ends_with(".zip"));
    check(query.clone(), inspect);
    let report = body(lines.next().unwrap()).unwrap();
    let seen = PackReport::decode(&raw(report)).unwrap().value;
    assert_eq!(
        seen.digest_match,
        Some(DigestMatch {
            subject: Known::Known(DigestSubject::Archive),
            digest: digest('1'),
        })
    );
    assert_eq!(seen.place, Known::Known(ReportPlace::Input));
    check(seen.clone(), report);
    let install = body(lines.next().unwrap()).unwrap();
    let req = PackAction::decode(&raw(install)).unwrap().value;
    assert_eq!(req.operation, Known::Known(PackOperation::Install));
    assert_eq!(req.expected_digest, Some(digest('2')));
    check(req, install);
    let installed = body(lines.next().unwrap()).unwrap();
    let done = PackReport::decode(&raw(installed)).unwrap().value;
    assert_eq!(
        done.digest_match.as_ref().map(|m| &m.subject),
        Some(&Known::Known(DigestSubject::Pack))
    );
    check(done, installed);
    assert!(lines.next().is_none());
    // The one text form, both ways.
    for wrong in ["1111", "sha256:ABCD", &digest('1').to_uppercase()] {
        assert!(PackAction::decode(&raw(&inspect.replace(&digest('1'), wrong))).is_err());
        assert!(PackReport::decode(&raw(&report.replace(&digest('1'), wrong))).is_err());
        let mut bad = query.clone();
        bad.expected_digest = Some(wrong.to_owned());
        assert!(bad.encode().is_err());
        let mut bad = seen.clone();
        if let Some(m) = bad.digest_match.as_mut() {
            m.digest = wrong.to_owned();
        }
        assert!(bad.encode().is_err());
    }
    // An unknown subject is a value, not a refusal.
    let other = PackReport::decode(&raw(&report.replace("\"archive\"", "\"bundle\"")))
        .unwrap()
        .value;
    assert_eq!(
        other.digest_match.map(|m| m.subject),
        Some(Known::Unrecognized("bundle".into()))
    );
}
