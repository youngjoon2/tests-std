//! Record version 5, rule 4 (contract change P2-C, ADR 0059; `hbs_record.md`, "기록 판 5"): the
//! inputs of a computed value stand exactly on the lines whose origin is `computed` (`from` of a
//! `command_value`, `computed_from` of a `let` and of a verdict), never with another origin and
//! never in a record of version 1 to 4; no input is itself `computed`; and no value a device
//! gave is computed. The fold judges no value: a computed verdict line folds as any verdict
//! line. Each test names its slip.

use hbs_record::version5::ComputedInput;
use hbs_record::{
    CommandValue, EventBody, ExportFormat, ExportSource, FoldError, LetEvent, LetSource,
    LineOutcome, LineValue, Mode, ReadCause, ReadValue, RunResult, StreamEvent, StreamItemLine,
    StreamRef, VerdictEvent, export, fold,
};
use hbs_schema::fixtures::{name, volts};
use hbs_schema::{
    ClockName, InconclusiveReason, Nanos, Origin, StepRef, TimeInterval, Value, Verdict,
};

use crate::support::record::{enter, header_version, in_body, leave, numbered, read, test_step};

fn input(arg: &str, origin: Origin) -> ComputedInput {
    ComputedInput {
        arg: name(arg),
        origin,
        not_known: false,
    }
}

fn value() -> LineValue {
    LineValue::Known(Value::Quantity(volts(1, 1)))
}

fn command_value(origin: Option<Origin>, from: Option<Vec<ComputedInput>>) -> EventBody {
    EventBody::CommandValue(CommandValue {
        step: in_body(1, 1),
        command: "calc.diff@1".to_owned(),
        label: "value".to_owned(),
        value: value(),
        origin,
        from,
        at: Nanos(0),
        clock: ClockName::Virtual,
    })
}

fn let_line(origin: Option<Origin>, computed_from: Option<Vec<ComputedInput>>) -> EventBody {
    EventBody::Let(LetEvent {
        step: in_body(1, 1),
        name: name("dv"),
        source: LetSource::Command {
            command: "calc.diff@1".to_owned(),
            output: name("value"),
        },
        value: value(),
        origin,
        computed_from,
        evidence: None,
        clock: None,
    })
}

fn verdict_line(
    step: StepRef,
    origin: Option<Origin>,
    computed_from: Option<Vec<ComputedInput>>,
    verdict: Verdict,
) -> EventBody {
    let judged = !matches!(verdict, Verdict::Inconclusive(_));
    EventBody::Verdict(VerdictEvent {
        unrun: None,
        step,
        mode: Mode::Expect,
        ordinal: None,
        window: None,
        evidence: None,
        clock: None,
        value: judged.then(value),
        origin,
        computed_from,
        samples: 1,
        gap: None,
        read_late: None,
        verdict,
        hold: None,
        through: None,
        notes: Vec::new(),
        basis: None,
    })
}

/// A record of `version` with one test holding `lines`.
fn folded(version: u32, lines: Vec<EventBody>) -> Result<RunResult, FoldError> {
    let mut bodies = vec![header_version(version), enter(1)];
    bodies.extend(lines);
    bodies.push(leave(1, hbs_record::Flow::RanToEnd));
    bodies.push(EventBody::Tail);
    fold(&numbered(bodies))
}

/// The lines of a computed value: its result, its `let`, its verdict, each with its inputs.
fn computed_lines(verdict: Verdict, inputs: Vec<ComputedInput>) -> Vec<EventBody> {
    vec![
        command_value(Some(Origin::Computed), Some(inputs.clone())),
        let_line(Some(Origin::Computed), Some(inputs.clone())),
        verdict_line(in_body(1, 2), Some(Origin::Computed), Some(inputs), verdict),
    ]
}

/// In a record of version 5 the computed lines fold, the verdict line deciding the test as any
/// verdict line does: pass, and 판정 불가(약한 근거) for a weak input; an empty list of inputs is
/// a list. The slips: a fold that refuses the lines of version 5, one that reads a value or an
/// input to judge (the verdict is the line's).
#[test]
fn computed_lines_fold_in_a_record_of_version_5() {
    let passed = folded(
        5,
        computed_lines(Verdict::Pass, vec![input("a", Origin::Measured)]),
    )
    .unwrap();
    assert_eq!(passed.tests[0].verdict, Verdict::Pass);
    assert_eq!(passed.tests[0].step, test_step(1));
    let weak = Verdict::Inconclusive(InconclusiveReason::WeakOrigin);
    let inconclusive = folded(
        5,
        computed_lines(
            weak,
            vec![
                input("a", Origin::CommandedUnconfirmed),
                input("b", Origin::Measured),
            ],
        ),
    )
    .unwrap();
    assert_eq!(inconclusive.tests[0].verdict, weak);
    let planned_only = folded(5, computed_lines(Verdict::Fail, Vec::new())).unwrap();
    assert_eq!(planned_only.tests[0].verdict, Verdict::Fail);
}

/// The origin `computed` and the inputs have no place in a record of version 1 to 4: each line
/// that holds them is `Misplaced`, the record's lines of before stay readable. The slip: a
/// reader of an earlier version that takes a computed value for a value of its origins.
#[test]
fn computed_lines_have_no_place_before_version_5() {
    for version in [1, 2, 3, 4] {
        for line in computed_lines(Verdict::Pass, vec![input("a", Origin::Measured)]) {
            assert_eq!(
                folded(version, vec![line.clone()]),
                Err(FoldError::Misplaced { n: 2 }),
                "version {version}: {line:?}"
            );
        }
        let measured = command_value(Some(Origin::Measured), None);
        assert!(folded(version, vec![measured]).is_ok(), "version {version}");
    }
}

/// Rule 4 in a record of version 5: a computed line without its inputs, a line of another
/// origin (or none) with inputs, an input that is itself computed, a read whose value a device
/// gave as computed and an `event` line whose understood item a device gave as computed are each
/// `Misplaced`. The slips: a computed value whose ground is not recorded, inputs set on a
/// measured value, an input not resolved to its own origins, a device value of the code
/// commands' origin (on a read and on a stream item, review F3).
#[test]
fn rule_4_places_the_inputs_with_the_computed_origin_only() {
    let measured = Some(vec![input("a", Origin::Measured)]);
    for line in [
        command_value(Some(Origin::Computed), None),
        let_line(Some(Origin::Computed), None),
        verdict_line(in_body(1, 2), Some(Origin::Computed), None, Verdict::Pass),
        command_value(Some(Origin::Measured), measured.clone()),
        command_value(None, measured.clone()),
        let_line(Some(Origin::Measured), measured.clone()),
        verdict_line(
            in_body(1, 2),
            Some(Origin::Measured),
            measured,
            Verdict::Pass,
        ),
        command_value(
            Some(Origin::Computed),
            Some(vec![input("a", Origin::Computed)]),
        ),
    ] {
        assert_eq!(
            folded(5, vec![line.clone()]),
            Err(FoldError::Misplaced { n: 2 }),
            "{line:?}"
        );
    }
    let EventBody::Read(mut device) = read(in_body(1, 1), ReadCause::Line, LineOutcome::Done)
    else {
        panic!("read() gives a read line");
    };
    device.values.push(ReadValue {
        field: name("output"),
        value: value(),
        origin: Origin::Computed,
        t: TimeInterval {
            earliest: Some(Nanos(0)),
            latest: Nanos(0),
        },
        clock: ClockName::Virtual,
    });
    assert_eq!(
        folded(5, vec![EventBody::Read(device)]),
        Err(FoldError::Misplaced { n: 2 })
    );
    let stream = |origin: Origin| {
        EventBody::Stream(StreamEvent {
            stream: StreamRef(1),
            seq: 1,
            at: Nanos(0),
            clock: ClockName::Virtual,
            items: vec![StreamItemLine::Understood {
                t: TimeInterval {
                    earliest: Some(Nanos(0)),
                    latest: Nanos(0),
                },
                clock: ClockName::Virtual,
                origin,
                data: vec![(name("text"), Value::Text("PANIC".to_owned()).into())],
            }],
            through: None,
            unknown_fields: Vec::new(),
        })
    };
    assert_eq!(
        folded(5, vec![stream(Origin::Computed)]),
        Err(FoldError::Misplaced { n: 2 })
    );
    // The same item of a device origin is no misplaced line (whatever else the fold says of a
    // stream it saw no subscription for).
    assert_ne!(
        folded(5, vec![stream(Origin::Measured)]),
        Err(FoldError::Misplaced { n: 2 })
    );
}

/// What the fold reads of a version-5 record is the version's: a record of version 5 holding
/// no computed line folds as the same lines of version 4 do. The slip: version 5 changing the
/// fold of the lines it does not widen.
#[test]
fn a_record_of_version_5_without_computed_lines_folds_as_version_4() {
    let lines = || {
        vec![
            command_value(Some(Origin::Measured), None),
            verdict_line(in_body(1, 2), Some(Origin::Measured), None, Verdict::Fail),
        ]
    };
    let four = folded(4, lines()).unwrap();
    let five = folded(5, lines()).unwrap();
    assert_eq!(four, five);
}

/// The report of a test a computed verdict decided (`hbs_record.md`, "기록 판 5", 「내보내기」):
/// the deciding line's origin is `computed` and its value the computed one, in both formats, and
/// no column is added (the inputs have no column in export version 2). The slips: a computed
/// value reported with another origin, a column or attribute made up for the inputs.
#[test]
fn a_test_a_computed_line_decided_reports_the_origin_computed() {
    let mut bodies = vec![header_version(5), enter(1)];
    bodies.extend(computed_lines(
        Verdict::Fail,
        vec![input("a", Origin::Measured)],
    ));
    bodies.push(leave(1, hbs_record::Flow::RanToEnd));
    bodies.push(EventBody::Tail);
    let events = numbered(bodies);
    let EventBody::Header(header) = &events[0].body else {
        panic!("the record starts with its header");
    };
    let run = fold(&events).unwrap();
    let copy = |digest: &hbs_schema::Digest| {
        let text = "\n\n\n\n\n\n\n\n\ntest Test 1\n  let dv = call calc.diff a=$v b=1V\n  expect $dv <= 0 V\n";
        Ok(ExportSource {
            digest: digest.clone(),
            document: hbs_text::TextDocument::parse(text.as_bytes())
                .unwrap_or_else(|error| panic!("{error:?}")),
        })
    };
    // The hand record's test file is no input of its header, so the line's text is empty (the
    // rule of a deciding line in a file the header does not list, export version 2).
    let csv = export(header, &run, ExportFormat::Csv, copy).unwrap();
    assert!(csv.ends_with(",12,,0.1 V,computed,\r\n"), "{csv}");
    assert!(
        csv.starts_with("export_version,kind,source,rehearsal,file,line,id,title,verdict,reason,checks,verification,dut,dut_digest,dut_model,evidence_line,expected,observed,origin,warnings\r\n"),
        "{csv}"
    );
    let xml = export(header, &run, ExportFormat::Junit, copy).unwrap();
    assert!(
        xml.contains(" evidence_line=\"12\" expected=\"\" observed=\"0.1 V\" origin=\"computed\""),
        "{xml}"
    );
}
