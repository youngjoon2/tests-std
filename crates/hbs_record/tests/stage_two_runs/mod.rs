//! S2-C3 row j1, second run (`docs/interfaces/hbs_record.md` 16.5): the seven stage-2 reference
//! records `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `demo_fan`, the
//! attachment of `s3_cycle` and the raw item texts of `stream_faults`.
//!
//! - Their bytes, and the agreement of each line with its typed form in kind and place.
//! - The digests each record cites: exactly its inputs, its registry, its packs, its image
//!   and its run input digest; the header's inputs in the order of `hbs_cli.md` 20.8.
//! - The attachment is the capture of its stream: line for line the `event` lines of `s1`,
//!   numbered within the file, and the `resource` lines count them.
//! - The result fixtures against the records they fold: tests, verdict lines, scopes, checks,
//!   end states, file scopes, attachments, faults; and `exit_code` of the result is the exit
//!   fixture.
//!
//! - The fold (S2-N11): `fold(&events_<id>()) == Ok(result_<id>())` and its exit code for every
//!   record, and every cut of a record before its tail is incomplete and 4.
//!
//! The member-by-member comparison of the bytes with the typed form is the codec's (S2-N12,
//! design 11 rule 5: this crate reads no JSON and names no member); the steps against the
//! plans are in `hbs_engine`'s `tests/steps`.

use hbs_bench::fixtures::{
    digest_dut_ecu_a, digest_dut_ecu_b, digest_dut_rig_a, digest_sim_ecu_a, digest_sim_rig_a,
};
use hbs_catalog::fixtures::{
    digest_demo_fan_type, digest_demo_pack, digest_demo_registry, digest_example_registry,
    digest_std_can, digest_std_console, digest_std_debugger, digest_std_pack, digest_std_relay,
    digest_std_supply,
};
use hbs_record::fixtures::{
    TEXT_RAW_ITEMS_STREAM_FAULTS, TEXT_RUN_DEMO_FAN, TEXT_RUN_PAIR, TEXT_RUN_S1_BOOT,
    TEXT_RUN_S2_FLASH, TEXT_RUN_S3_CYCLE, TEXT_RUN_STREAM_FAULTS, TEXT_RUN_SUITE,
    TEXT_TRACE_S3_CYCLE, digest_image_ecu_a, digest_pack_acme_relay8, events_demo_fan, events_pair,
    events_s1_boot, events_s2_flash, events_s3_cycle, events_stream_faults, events_suite,
    exit_demo_fan, exit_pair, exit_s1_boot, exit_s2_flash, exit_s3_cycle, exit_stream_faults,
    exit_suite, result_demo_fan, result_pair, result_s1_boot, result_s2_flash, result_s3_cycle,
    result_stream_faults, result_suite, run_input_digest_demo_fan, run_input_digest_pair,
    run_input_digest_s1_boot, run_input_digest_s2_flash, run_input_digest_s3_cycle,
    run_input_digest_stream_faults, run_input_digest_suite, trace_s3_cycle,
};
use hbs_record::{
    Event, EventBody, ExitCode, FaultKind, InputKind, LineResult, ResourceOp, RunResult, ScopeKind,
    ScopeResult, StreamItemLine, VerdictNote, exit_code, fold,
};
use hbs_schema::{Digest, ScopeSeg, StepRef, Verdict};
use hbs_script::fixtures::{
    digest_demo_fan, digest_demo_spin_up, digest_pair_a, digest_pair_b, digest_s1_boot,
    digest_s2_flash, digest_s3_cycle, digest_stream_faults, digest_suite,
};

use crate::stage_two_records::{assert_kinds_and_places, assert_plain_lines, cited, kind};
use crate::support::lines;

/// One stage-2 reference record with its fixtures.
struct Run {
    id: &'static str,
    text: &'static str,
    events: fn() -> Vec<Event>,
    result: fn() -> RunResult,
    exit: fn() -> ExitCode,
}

fn runs() -> [Run; 7] {
    [
        Run {
            id: "s1_boot",
            text: TEXT_RUN_S1_BOOT,
            events: events_s1_boot,
            result: result_s1_boot,
            exit: exit_s1_boot,
        },
        Run {
            id: "s2_flash",
            text: TEXT_RUN_S2_FLASH,
            events: events_s2_flash,
            result: result_s2_flash,
            exit: exit_s2_flash,
        },
        Run {
            id: "s3_cycle",
            text: TEXT_RUN_S3_CYCLE,
            events: events_s3_cycle,
            result: result_s3_cycle,
            exit: exit_s3_cycle,
        },
        Run {
            id: "suite",
            text: TEXT_RUN_SUITE,
            events: events_suite,
            result: result_suite,
            exit: exit_suite,
        },
        Run {
            id: "stream_faults",
            text: TEXT_RUN_STREAM_FAULTS,
            events: events_stream_faults,
            result: result_stream_faults,
            exit: exit_stream_faults,
        },
        Run {
            id: "pair",
            text: TEXT_RUN_PAIR,
            events: events_pair,
            result: result_pair,
            exit: exit_pair,
        },
        Run {
            id: "demo_fan",
            text: TEXT_RUN_DEMO_FAN,
            events: events_demo_fan,
            result: result_demo_fan,
            exit: exit_demo_fan,
        },
    ]
}

#[test]
fn every_stage_two_record_is_plain_lines_that_are_its_typed_form() {
    for run in runs() {
        assert_plain_lines(run.id, run.text);
        let events = (run.events)();
        assert_kinds_and_places(run.id, &lines(run.text), &events);
        let kinds: Vec<&str> = events.iter().map(|event| kind(&event.body)).collect();
        assert_eq!(kinds.first(), Some(&"header"), "{}: first line", run.id);
        assert_eq!(kinds.last(), Some(&"tail"), "{}: last line", run.id);
    }
}

/// The notes of a verdict line are in both forms of a record: a line holds the spelling of
/// `stimulus_unconfirmed` exactly as many times as its typed verdict holds that note, and no
/// other line holds it. The warning of `suite` line 23 (S2-C decisions 39 item 1: `ign.close`
/// is not confirmed, because `ecu_a`'s `ign` does not need `readback`), of `stream_faults`
/// line 38 and of `demo_fan` line 16 shows on the `never` line it judges (`hbs_record.md`
/// 16.5). Catches: the note on one form and not the other, or on another line.
#[test]
fn the_notes_of_a_verdict_line_are_in_both_forms() {
    let spelling = format!("\"{}\"", VerdictNote::StimulusUnconfirmed.as_str());
    let mut noted = Vec::new();
    for run in runs() {
        for (event, line) in (run.events)().iter().zip(lines(run.text)) {
            let notes = match &event.body {
                EventBody::Verdict(verdict) => verdict
                    .notes
                    .iter()
                    .filter(|note| **note == VerdictNote::StimulusUnconfirmed)
                    .count(),
                _ => 0,
            };
            assert_eq!(
                line.matches(&spelling).count(),
                notes,
                "{}: notes of line {}",
                run.id,
                event.n
            );
            if notes > 0 {
                noted.push((run.id, event.n));
            }
        }
    }
    // `stream_faults` 40: the `never` beside the weak item, judged at the window's end before
    // the `expect` there since FX-ENG4 (the weak item no longer ends the `expect`).
    assert_eq!(
        noted,
        [("suite", 27), ("stream_faults", 40), ("demo_fan", 19)]
    );
}

/// An event observer that a barrier armed (its step is the step of a `mark` line, done or not:
/// `hbs_record.md` 16.5 reading 3) judges with the watermark of its stream, so its verdict line
/// carries `through` (`hbs_engine.md` 16.13 "알면 `through`"): every simulated run knows one
/// once the stream stands (B16 (c)). A refused barrier does not take the stream's watermark
/// away (`stream_faults`, fifth step: the 3 s of the third step's `sim.advance`); only an
/// observer whose subscription failed has no stream and no `through`. Catches: the `through`
/// dropped from the line of a refused mark, or from any armed observer.
#[test]
fn every_armed_event_observer_carries_the_watermark_of_its_stream() {
    let mut armed_lines = 0;
    for run in runs() {
        let events = (run.events)();
        let armed: Vec<&StepRef> = events
            .iter()
            .filter_map(|event| match &event.body {
                EventBody::Mark(mark) => Some(&mark.step),
                _ => None,
            })
            .collect();
        for event in &events {
            let EventBody::Verdict(verdict) = &event.body else {
                continue;
            };
            if !armed.contains(&&verdict.step)
                || matches!(verdict.verdict, Verdict::NotEvaluated(_))
            {
                continue;
            }
            armed_lines += 1;
            assert!(
                verdict.through.is_some(),
                "{}: line {} judges without a watermark",
                run.id,
                event.n
            );
        }
    }
    assert_eq!(armed_lines, 14);
}

/// The type files the simulator is given for the example project: one per role of `ecu_a` in
/// its order (`main`, `ign`, `probe`, `uart`, `bus`), `hbs_cli.md` 20.8 (A11).
fn example_types() -> Vec<Digest> {
    vec![
        digest_std_supply(),
        digest_std_relay(),
        digest_std_debugger(),
        digest_std_console(),
        digest_std_can(),
    ]
}

/// The header's inputs as (kind, digest), in order.
fn inputs_of(events: &[Event]) -> Vec<(InputKind, Digest)> {
    let Some(EventBody::Header(header)) = events.first().map(|event| &event.body) else {
        panic!("the first line is not the header");
    };
    header
        .inputs
        .iter()
        .map(|input| (input.kind, input.input.clone()))
        .collect()
}

/// The header of every record cites its inputs in the order of `hbs_cli.md` 20.8 (tests,
/// profile chain, model, listed profiles leaf first, type files), and the record cites no
/// digest but these, its step files, its registry, its packs, its image and its run input
/// digest. A dropped, added or reordered input, or a digest of another file, fails here.
#[test]
fn every_stage_two_record_cites_exactly_its_inputs_registry_packs_and_image() {
    let example_packs = [digest_pack_acme_relay8(), digest_std_pack()];
    for run in runs() {
        let events = (run.events)();
        let (tests, listed, run_digest) = match run.id {
            "s1_boot" => (vec![digest_s1_boot()], false, run_input_digest_s1_boot()),
            "s2_flash" => (vec![digest_s2_flash()], false, run_input_digest_s2_flash()),
            "s3_cycle" => (vec![digest_s3_cycle()], true, run_input_digest_s3_cycle()),
            "suite" => (vec![digest_suite()], true, run_input_digest_suite()),
            "stream_faults" => (
                vec![digest_stream_faults()],
                false,
                run_input_digest_stream_faults(),
            ),
            "pair" => (
                vec![digest_pair_a(), digest_pair_b()],
                false,
                run_input_digest_pair(),
            ),
            _ => (vec![digest_demo_fan()], false, run_input_digest_demo_fan()),
        };
        let mut expected_inputs: Vec<(InputKind, Digest)> = tests
            .iter()
            .map(|test| (InputKind::Test, test.clone()))
            .collect();
        let mut expected: Vec<Digest> = tests.clone();
        expected.push(run_digest);
        if run.id == "demo_fan" {
            expected_inputs.extend([
                (InputKind::Dut, digest_dut_rig_a()),
                (InputKind::Sim, digest_sim_rig_a()),
                (InputKind::Type, digest_demo_fan_type()),
                (InputKind::Type, digest_std_supply()),
            ]);
            // The lines of the pack group `demo.spin_up` name the pack's command file.
            expected.extend([
                digest_demo_spin_up(),
                digest_demo_registry(),
                digest_demo_pack(),
                digest_std_pack(),
            ]);
        } else {
            expected_inputs.push((InputKind::Dut, digest_dut_ecu_a()));
            expected_inputs.push((InputKind::Sim, digest_sim_ecu_a()));
            if listed {
                expected_inputs.push((InputKind::ListedDut, digest_dut_ecu_b()));
                expected_inputs.push((InputKind::ListedDut, digest_dut_ecu_a()));
            }
            for digest in example_types() {
                expected_inputs.push((InputKind::Type, digest));
            }
            expected.push(digest_example_registry());
            expected.extend(example_packs.iter().cloned());
            expected.push(digest_image_ecu_a());
        }
        assert_eq!(inputs_of(&events), expected_inputs, "{}: inputs", run.id);
        expected.extend(expected_inputs.into_iter().map(|(_, digest)| digest));
        let mut expected: Vec<&str> = expected.iter().map(Digest::as_str).collect();
        expected.sort_unstable();
        expected.dedup();
        let mut found = cited(run.text);
        found.sort_unstable();
        found.dedup();
        assert_eq!(found, expected, "{}: cited digests", run.id);
    }
}

/// The two digests of the example project that no dependency of this crate holds are the
/// values of the digest files that own them (`registry.txt`: the pack `acme.relay8`;
/// `example.txt`: the image of `ecu_a`).
#[test]
fn the_pack_and_image_digests_are_the_values_of_their_digest_files() {
    let registry = include_str!("../../../../fixtures/s2/digests/registry.txt");
    let example = include_str!("../../../../fixtures/s2/digests/example.txt");
    let pack_line = format!(
        "{}  pack acme.relay8 0.1.0",
        digest_pack_acme_relay8().as_str()
    );
    assert!(lines(registry).contains(&pack_line.as_str()), "{pack_line}");
    let image_line = format!(
        "{}  fixtures/s2/example/build/ecu_a/app.elf",
        digest_image_ecu_a().as_str()
    );
    assert!(
        lines(example).contains(&image_line.as_str()),
        "{image_line}"
    );
}

/// The part of a line after its kind and its place: everything but `n` (the first three
/// comma-separated pieces are `{"k":"<kind>"`, `"n":<n>` and the rest begins after them).
fn after_place(line: &str) -> (&str, &str) {
    let mut pieces = line.splitn(3, ',');
    let head = pieces.next().unwrap_or_default();
    let _place = pieces.next();
    (head, pieces.next().unwrap_or_default())
}

/// `s3_cycle.trace.jsonl` is the capture `trace`: line for line the `event` lines of the
/// stream that `start bus.log as trace` subscribed, from its start to its stop, each numbered
/// within the file, and the `stop` and `attach` lines count them. A line missing from the
/// attachment, one of another stream, a changed byte, or a count that disagrees fails here.
#[test]
fn the_attachment_of_s3_cycle_is_the_capture_of_its_stream() {
    assert_plain_lines("s3_cycle.trace.jsonl", TEXT_TRACE_S3_CYCLE);
    let trace = trace_s3_cycle();
    let written = lines(TEXT_TRACE_S3_CYCLE);
    assert_kinds_and_places("s3_cycle.trace.jsonl", &written, &trace);
    let events = events_s3_cycle();
    // The capture's stream: the subscription of the started reading.
    let started = events.iter().find_map(|event| match &event.body {
        EventBody::Resource(resource) if resource.op == ResourceOp::Start => {
            resource.reading.clone()
        }
        _ => None,
    });
    let Some((role, reading)) = started else {
        panic!("s3_cycle starts no capture");
    };
    let stream = events.iter().find_map(|event| match &event.body {
        EventBody::Subscribe(subscribe)
            if subscribe.role == role && subscribe.reading == reading =>
        {
            Some(subscribe.stream)
        }
        _ => None,
    });
    let captured: Vec<(&Event, &str)> = events
        .iter()
        .zip(lines(TEXT_RUN_S3_CYCLE))
        .filter(|(event, _)| {
            matches!(&event.body, EventBody::Stream(line) if Some(line.stream) == stream)
        })
        .collect();
    assert_eq!(captured.len(), trace.len(), "lines of the attachment");
    for ((event, record_line), (attached, attached_line)) in
        captured.iter().zip(trace.iter().zip(&written))
    {
        assert_eq!(
            attached.body, event.body,
            "line {} of the attachment",
            attached.n
        );
        assert_eq!(
            after_place(attached_line),
            after_place(record_line),
            "bytes of line {} of the attachment",
            attached.n
        );
    }
    let counted: Vec<(ResourceOp, Option<u64>, Option<String>)> = events
        .iter()
        .filter_map(|event| match &event.body {
            EventBody::Resource(resource) if resource.op != ResourceOp::Start => {
                Some((resource.op, resource.items, resource.path.clone()))
            }
            _ => None,
        })
        .collect();
    let items = u64::try_from(trace.len()).ok();
    assert_eq!(
        counted,
        [
            (ResourceOp::Stop, items, None),
            (
                ResourceOp::Attach,
                items,
                Some("attachments/trace.jsonl".to_owned())
            ),
        ]
    );
    assert_eq!(
        result_s3_cycle().attachments,
        ["attachments/trace.jsonl".to_owned()]
    );
}

/// `stream_faults_raw.lines` holds the three item texts of `stream_faults` that the host could
/// not read; the typed record holds them as its `raw` items, and the record bytes hold each as
/// a JSON string (quote and backslash escaped).
#[test]
fn the_raw_items_of_stream_faults_are_the_texts_of_its_data_file() {
    assert_plain_lines("stream_faults_raw.lines", TEXT_RAW_ITEMS_STREAM_FAULTS);
    let all = lines(TEXT_RAW_ITEMS_STREAM_FAULTS);
    assert_eq!(all.first(), Some(&"hbs-lines 1 raw item"));
    let texts = &all[1..];
    assert_eq!(texts.len(), 3);
    let raw: Vec<String> = events_stream_faults()
        .into_iter()
        .flat_map(|event| match event.body {
            EventBody::Stream(stream) => stream.items,
            _ => Vec::new(),
        })
        .filter_map(|item| match item {
            StreamItemLine::Raw(text) => Some(text),
            StreamItemLine::Understood { .. } => None,
        })
        .collect();
    assert_eq!(raw, texts);
    for text in texts {
        let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
        assert!(TEXT_RUN_STREAM_FAULTS.contains(&escaped), "{text}");
    }
}

/// A verdict line of a test and the step of the scope it belongs to (the test's step when no
/// inner scope holds it).
struct Judged {
    step: StepRef,
    line: LineResult,
}

fn in_section(step: &StepRef) -> bool {
    step.path
        .iter()
        .any(|segment| matches!(segment, ScopeSeg::Setup | ScopeSeg::Teardown))
}

/// The scopes of a test in the result, outermost first, in record order.
fn flatten<'a>(scopes: &'a [ScopeResult], into: &mut Vec<&'a ScopeResult>) {
    for scope in scopes {
        into.push(scope);
        flatten(&scope.children, into);
    }
}

/// The step of the scope a line belongs to: the innermost open scope whose path is a prefix of
/// the line's (`hbs_record.md` 6.5, rule 7).
fn innermost<'a>(open: &'a [StepRef], step: &StepRef) -> Option<&'a StepRef> {
    open.iter()
        .rev()
        .find(|scope| scope.input == step.input && step.path.starts_with(&scope.path))
}

/// Each result fixture holds what its record says: one test per test `enter` with its step
/// and title, the verdict lines of the test in record order, the scopes the record enters
/// (step, kind, title, round) with the verdict lines of each, the weighted body lines as
/// `checks`, the end states, the file scopes, the attachments, the faults; and `exit_code` of
/// the result is the exit fixture. The verdict of a scope and of a test is the fold's reading
/// (`hbs_record.md` 16.5) and is not derived here. A result that drops, adds or moves a line,
/// a scope, an end state, a file or an attachment, or a test whose checks disagree, fails here.
#[test]
fn the_result_fixtures_hold_what_their_records_say() {
    for run in runs() {
        let id = run.id;
        let events = (run.events)();
        let result = (run.result)();
        assert!(result.complete, "{id}");
        assert!(!result.refused, "{id}");
        let mut tests: Vec<(StepRef, String)> = Vec::new();
        let mut judged: Vec<Vec<Judged>> = Vec::new();
        let mut entered: Vec<Vec<(StepRef, ScopeKind, Option<String>)>> = Vec::new();
        let mut open: Vec<StepRef> = Vec::new();
        let mut ends = Vec::new();
        let mut files: Vec<Digest> = Vec::new();
        let mut attachments = Vec::new();
        let mut faults = Vec::new();
        for event in &events {
            match &event.body {
                EventBody::Enter(enter) if enter.scope == ScopeKind::Test => {
                    tests.push((enter.step.clone(), enter.title.clone().unwrap_or_default()));
                    judged.push(Vec::new());
                    entered.push(Vec::new());
                    open = vec![enter.step.clone()];
                }
                EventBody::Enter(enter)
                    if matches!(enter.scope, ScopeKind::FileSetup | ScopeKind::FileTeardown) =>
                {
                    if !files.contains(&enter.step.input) {
                        files.push(enter.step.input.clone());
                    }
                }
                EventBody::Enter(enter) => {
                    if let Some(scopes) = entered.last_mut() {
                        scopes.push((enter.step.clone(), enter.scope, enter.title.clone()));
                    }
                    open.push(enter.step.clone());
                }
                EventBody::Leave(leave) if leave.scope == ScopeKind::Test => open.clear(),
                EventBody::Leave(leave) => {
                    if open.last() == Some(&leave.step) {
                        open.pop();
                    }
                }
                EventBody::Verdict(verdict) => {
                    let scope = innermost(&open, &verdict.step).cloned();
                    if let (Some(lines), Some(scope)) = (judged.last_mut(), scope) {
                        lines.push(Judged {
                            step: scope,
                            line: LineResult {
                                evidence: evidence_of(verdict),
                                notes: verdict.notes.clone(),
                                blocked_by: None,
                                step: verdict.step.clone(),
                                verdict: verdict.verdict,
                            },
                        });
                    }
                }
                EventBody::EndState(end) => {
                    ends.push((end.role.clone(), end.channel.clone(), end.state));
                }
                EventBody::Resource(resource) if resource.op == ResourceOp::Attach => {
                    attachments.extend(resource.path.clone());
                }
                EventBody::Fault(fault) => faults.push(fault.kind),
                _ => {}
            }
        }
        assert_eq!(result.tests.len(), tests.len(), "{id}: tests");
        for (index, test) in result.tests.iter().enumerate() {
            let (step, title) = &tests[index];
            assert_eq!(&test.step, step, "{id}: step of test {index}");
            assert_eq!(&test.title, title, "{id}: title of test {index}");
            let lines: Vec<LineResult> = judged[index].iter().map(|j| j.line.clone()).collect();
            assert_eq!(test.lines, lines, "{id}: lines of test {index}");
            let checks = judged[index]
                .iter()
                .filter(|j| j.line.verdict.weight().is_some() && !in_section(&j.line.step))
                .count();
            assert_eq!(
                usize::try_from(test.checks).ok(),
                Some(checks),
                "{id}: checks of test {index}"
            );
            let mut scopes = Vec::new();
            flatten(&test.scopes, &mut scopes);
            let shape: Vec<(StepRef, ScopeKind, Option<String>)> = scopes
                .iter()
                .map(|scope| (scope.step.clone(), scope.scope, scope.title.clone()))
                .collect();
            assert_eq!(shape, entered[index], "{id}: scopes of test {index}");
            for scope in scopes {
                let own: Vec<LineResult> = judged[index]
                    .iter()
                    .filter(|j| j.step == scope.step)
                    .map(|j| j.line.clone())
                    .collect();
                assert_eq!(
                    scope.lines, own,
                    "{id}: lines of the scope {:?}",
                    scope.step
                );
            }
        }
        let result_ends: Vec<_> = result
            .end_states
            .iter()
            .map(|end| (end.role.clone(), end.channel.clone(), end.state))
            .collect();
        assert_eq!(result_ends, ends, "{id}: end states");
        let result_files: Vec<Digest> =
            result.files.iter().map(|file| file.input.clone()).collect();
        assert_eq!(result_files, files, "{id}: file scopes");
        assert_eq!(result.attachments, attachments, "{id}: attachments");
        assert_eq!(result.faults, faults, "{id}: faults");
        assert_eq!(exit_code(&result), (run.exit)(), "{id}: exit code");
    }
    assert_eq!(result_stream_faults().faults, [FaultKind::PortLost]);
}

/// Annex C 3.3.6, the record part (S2-N11): each stage-2 reference record folds to its result
/// fixture, and the exit code of that is its exit fixture (`s1_boot`, `s2_flash`, `s3_cycle`,
/// `demo_fan` 0, `suite` and `pair` 1, `stream_faults` 4). The result fixtures were written by
/// hand from the rules of section 6.5 and the readings of 16.5 (row j1); the fold was not run
/// to make them.
/// Catches: any rule of part B folded otherwise than the references say (a scope's verdict, a
/// check, a file scope, an attachment, a release, a skipped test, the port lost in a step).
#[test]
fn every_stage_two_record_folds_to_its_result_and_exit() {
    let mut codes = Vec::new();
    for run in runs() {
        let folded = fold(&(run.events)());
        assert_eq!(folded, Ok((run.result)()), "{}", run.id);
        let Ok(result) = folded else {
            continue;
        };
        let code = exit_code(&result);
        assert_eq!(code, (run.exit)(), "{}", run.id);
        codes.push(code as i32);
    }
    assert_eq!(codes, [0, 0, 0, 1, 2, 1, 0]);
}

/// Every cut of a stage-2 record before its tail folds, is incomplete and exits 4; each test
/// entered before the cut is a result, and one still open at the cut is an error.
/// Catches: a cut inside a step, a call, an iteration or a file scope that is no record, or
/// whose open test keeps the verdict of its lines so far.
#[test]
fn every_cut_of_every_stage_two_record_is_incomplete_and_4() {
    for run in runs() {
        let events = (run.events)();
        for cut in 1..events.len() {
            let kept = &events[..cut];
            let folded = fold(kept);
            let Ok(result) = folded else {
                panic!("{} cut at {cut}: {folded:?}", run.id);
            };
            assert!(!result.complete, "{} cut at {cut}", run.id);
            assert_eq!(
                exit_code(&result),
                ExitCode::Unconfirmed,
                "{} cut at {cut}",
                run.id
            );
            let mut entered = 0;
            let mut open = false;
            for event in kept {
                match &event.body {
                    EventBody::Enter(enter) if enter.scope == ScopeKind::Test => {
                        entered += 1;
                        open = true;
                    }
                    EventBody::Leave(leave) if leave.scope == ScopeKind::Test => open = false,
                    _ => {}
                }
            }
            assert_eq!(result.tests.len(), entered, "{} cut at {cut}", run.id);
            if open {
                let last = result.tests.last().map(|test| test.verdict);
                assert_eq!(last, Some(Verdict::Error), "{} cut at {cut}", run.id);
            }
        }
    }
}

/// The evidence a failed, inconclusive or erring verdict line keeps in its result (export
/// version 2): its value and origin as written, when it has either. Written here from the
/// contract's sentence, not with the fold's own function.
fn evidence_of(verdict: &hbs_record::VerdictEvent) -> Option<Box<hbs_record::LineEvidence>> {
    let failing = matches!(
        verdict.verdict,
        hbs_schema::Verdict::Fail
            | hbs_schema::Verdict::Inconclusive(_)
            | hbs_schema::Verdict::Error
    );
    (failing && (verdict.value.is_some() || verdict.origin.is_some())).then(|| {
        Box::new(hbs_record::LineEvidence {
            value: verdict.value.clone(),
            origin: verdict.origin,
            answer: None,
        })
    })
}
