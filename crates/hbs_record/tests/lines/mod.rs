//! The line report of a record (FX-MEAS, judgment 99, GEN-R-17; `hbs_record.md` 「줄 단위
//! 내보내기 판 1」): one row per judging line and per `let` line, in record order, with what the
//! line recorded and the bounds its condition writes in the run's copy of the input. The hand
//! reports of `hbs_record::fixtures` are the byte references; the other tests build the lines
//! by hand. Each test names a change it catches.

use hbs_record::fixtures::{
    LINES_NONE, LINES_SIM_LOST_CUT, LINES_SUITE, enter, event, events_no_verdict,
    events_sim_lost_cut, events_suite, export_v3_of_v2, leave, line_export_v2_of_v1, verdict_event,
};
use hbs_record::{
    Event, EventBody, ExportError, ExportFormat, ExportSource, Flow, Header, LetEvent, LetSource,
    LineValue, Mode, RecordLines, RunResult, ScopeKind, UnknownUnit, UnrunPlan, export,
    export_lines, fold,
};
use hbs_schema::fixtures::{amps, decimal, digest, name, step, volts};
use hbs_schema::{
    ClockName, Digest, Nanos, NotEvaluatedReason, Origin, ScopeSeg, Source, TimeInterval, Value,
    Verdict,
};
use hbs_text::TextDocument;

use ScopeSeg::{File, Setup, Teardown, Test};

/// The header, the fold and the gathered lines of a record.
fn parts(events: &[Event]) -> (Header, RunResult, RecordLines) {
    let EventBody::Header(header) = &events[0].body else {
        panic!("the record starts with its header");
    };
    let run = fold(events).unwrap_or_else(|error| panic!("a hand record folds: {error:?}"));
    let mut lines = RecordLines::new();
    for line in events {
        lines.push(line);
    }
    (header.clone(), run, lines)
}

/// A loader that gives `text` as the copy of `digest`, and refuses every other digest.
fn copy_of(
    digest: Digest,
    text: impl Into<String>,
) -> impl FnMut(&Digest) -> Result<ExportSource, ExportError> {
    let text: String = text.into();
    move |asked: &Digest| {
        if *asked != digest {
            return Err(ExportError::InputUnavailable {
                digest: asked.clone(),
                detail: "not a copy of this test".to_owned(),
            });
        }
        Ok(ExportSource {
            digest: digest.clone(),
            document: TextDocument::parse(text.as_bytes())
                .unwrap_or_else(|error| panic!("{error:?}")),
        })
    }
}

/// The notes of the line report of `suite` (line report version 2): its `never` at line 23 of the
/// test file, line 27 of the record, passed after a stimulus the declarations cannot confirm.
const SUITE_NOTES: &[(u64, &str)] = &[(27, "stimulus_unconfirmed")];

/// Record version 1: `suite`, with its windows, `let` lines, iterations, a `$name` bound, `wait
/// until`, `watch never` and a line left unrun, is the hand report byte for byte. Catches: a
/// `let` line left out (the gap of GEN-R-17), a column out of place, a bound read from a plan or
/// a profile, a value without its unit, a cell filled where the record holds nothing (the
/// `never` line's value, the unrun line's evidence).
#[test]
fn the_line_report_of_a_record_of_version_1_is_the_hand_report() {
    let events = events_suite();
    let (header, run, lines) = parts(&events);
    assert_eq!(header.record, 1);
    let report = export_lines(
        &header,
        &run,
        &lines,
        copy_of(
            hbs_script::fixtures::digest_suite(),
            hbs_script::fixtures::TEXT_SUITE,
        ),
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(report, line_export_v2_of_v1(LINES_SUITE, SUITE_NOTES));
}

/// Record version 3: the lines a lost port cut have their bounds as the copy writes them and
/// nothing else: no value, no origin, no time, `0` samples as recorded. Catches: a value or a
/// time made up for a line that never sampled, the bounds of a cut line left out.
#[test]
fn the_line_report_of_a_record_of_version_3_is_the_hand_report() {
    let events = events_sim_lost_cut();
    let (header, run, lines) = parts(&events);
    assert_eq!(header.record, 3);
    let report = export_lines(
        &header,
        &run,
        &lines,
        copy_of(
            hbs_script::fixtures::digest_pass(),
            hbs_script::fixtures::TEXT_PASS,
        ),
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(report, line_export_v2_of_v1(LINES_SIM_LOST_CUT, &[]));
}

/// A record without a judging or `let` line has the header row alone, and the reports of export
/// version 2 are the bytes they were (`fixtures/s7/export`). Catches: a row for the test
/// itself, a change of the JUnit or CSV bytes.
#[test]
fn a_record_without_lines_is_the_header_row_and_version_2_keeps_its_bytes() {
    let events = events_no_verdict();
    let (header, run, lines) = parts(&events);
    let copy = || {
        copy_of(
            hbs_script::fixtures::digest_no_verdict(),
            hbs_script::fixtures::TEXT_NO_VERDICT,
        )
    };
    assert_eq!(
        export_lines(&header, &run, &lines, copy()),
        Ok(line_export_v2_of_v1(LINES_NONE, &[]))
    );
    assert_eq!(
        export(&header, &run, ExportFormat::Csv, copy()),
        Ok(export_v3_of_v2(include_str!(
            "../../../../fixtures/s7/export/no-verdict.csv"
        )))
    );
    assert_eq!(
        export(&header, &run, ExportFormat::Junit, copy()),
        Ok(export_v3_of_v2(include_str!(
            "../../../../fixtures/s7/export/no-verdict.xml"
        )))
    );
}

/// The test file of the synthetic lines below: a test with an `id`, a step and a teardown, and
/// one condition of each form on lines 4 to 19.
const FORMS: &str = "uses supply main\n\ntest Forms\n  id forms\n  expect main.current in 0.1 A .. 0.5 A\n  expect main.current >= 100 mA\n  expect main.current > 0.1 A\n  expect main.voltage <= $dut.rail.vbat.max\n  expect main.voltage < $limit.high\n  expect main.voltage == 12 V +- 5 %\n  expect main.voltage != 0 V\n  expect main.output == on\n  expect uart.line contains \"a,b\"\n  expect uart.line matches \"BOOT*\"\n  expect bus.frame id=0x123\n  expect main.count in 0x10 .. 20\n  expect main.voltage in $dut.role.main.rail.min .. 13 V\n  let level = main.voltage\n  step Inner\n    expect main.voltage == 12 V\n  teardown\n    expect main.output == off\n";

fn forms() -> Digest {
    digest('f')
}

/// A body line of the test of `FORMS`.
fn at(line: u32) -> hbs_schema::StepRef {
    step(&forms(), line, &[File, Test(1)])
}

fn judged(n: u64, line: u32, mode: Mode) -> Event {
    event(
        n,
        Source::Simulated,
        EventBody::Verdict(verdict_event(at(line), mode, 1, Verdict::Pass)),
    )
}

/// The header and the fold of `no_verdict`, whose test file the loaders below replace.
fn simulated() -> (Header, RunResult) {
    let events = events_no_verdict();
    let (header, run, _) = parts(&events);
    (header, run)
}

/// The row of the report whose column `n` is `n`, split at its commas (no cell of these rows
/// holds a comma but the ones a test reads whole).
fn row(report: &str, n: u64) -> Vec<String> {
    report
        .split("\r\n")
        .skip(1)
        .find(|row| row.split(',').nth(8) == Some(&n.to_string()))
        .unwrap_or_else(|| panic!("no row {n} in {report}"))
        .split(',')
        .map(str::to_owned)
        .collect()
}

/// The comparison and the bounds of a row: `op`, `min`, `min_unit`, `min_from`, `max`,
/// `max_unit`, `max_from`.
fn bounds(cells: &[String]) -> Vec<&str> {
    cells[22..29].iter().map(String::as_str).collect()
}

/// Each form of a condition gives the ends it writes, as written: `in` both, `>=` and `>` the
/// lower, `<=` and `<` the upper; a `$dut.` path and a `$name` are the source of an end whose
/// value the record does not hold; `==`, `!=`, a tolerance, `contains`, `matches` and an event
/// write no end. Catches: an exclusive bound shown as the other end, a tolerance computed into
/// bounds, a referenced bound filled from a profile, an integer bound in another base.
#[test]
fn each_form_of_a_condition_gives_the_ends_it_writes() {
    let (mut header, run) = simulated();
    header.inputs[0].input = forms();
    let lines_and_modes = [
        (5, Mode::Expect),
        (6, Mode::Expect),
        (7, Mode::Expect),
        (8, Mode::Expect),
        (9, Mode::Expect),
        (10, Mode::Expect),
        (11, Mode::Expect),
        (12, Mode::Expect),
        (13, Mode::Expect),
        (14, Mode::Expect),
        (15, Mode::Expect),
        (16, Mode::Expect),
        (17, Mode::Expect),
    ];
    let opened = |title: &str| {
        event(
            1,
            Source::Simulated,
            EventBody::Enter(enter(
                at(3),
                ScopeKind::Test,
                title.to_owned(),
                Nanos(0),
                ClockName::Virtual,
            )),
        )
    };
    let mut lines = RecordLines::new();
    lines.push(&opened("Forms"));
    for (n, (line, mode)) in (2..).zip(lines_and_modes) {
        lines.push(&judged(n, line, mode));
    }
    let report = export_lines(&header, &run, &lines, copy_of(forms(), FORMS))
        .unwrap_or_else(|error| panic!("{error:?}"));
    // Row n is the line 3 + n of `FORMS`.
    let expected: [(u64, [&str; 7]); 12] = [
        (2, ["in", "0.1", "A", "", "0.5", "A", ""]),
        (3, [">=", "100", "mA", "", "", "", ""]),
        (4, [">", "0.1", "A", "", "", "", ""]),
        (5, ["<=", "", "", "", "", "", "rail.vbat.max"]),
        (6, ["<", "", "", "", "", "", "$limit.high"]),
        (7, ["==", "", "", "", "", "", ""]),
        (8, ["!=", "", "", "", "", "", ""]),
        (9, ["==", "", "", "", "", "", ""]),
        (11, ["matches", "", "", "", "", "", ""]),
        (12, ["", "", "", "", "", "", ""]),
        (13, ["in", "16", "", "", "20", "", ""]),
        (14, ["in", "", "", "role.main.rail.min", "13", "V", ""]),
    ];
    for (n, want) in expected {
        assert_eq!(bounds(&row(&report, n)), want, "row {n}: {report}");
    }
    // A cell with a comma or a quote is quoted, its quotes doubled: the line of `contains`.
    assert!(
        report.contains(
            ",10,verdict,body,*,13,\"expect uart.line contains \"\"a,b\"\"\",expect,,pass,,,,,1,contains,,,,,,,,,,\r\n"
        ),
        "{report}"
    );
    // And a title so written.
    let mut quoted = RecordLines::new();
    quoted.push(&opened("Forms, all \"quoted\""));
    quoted.push(&judged(2, 5, Mode::Expect));
    let report = export_lines(&header, &run, &quoted, copy_of(forms(), FORMS))
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert!(
        report.contains(",*,3,forms,\"Forms, all \"\"quoted\"\"\",2,verdict,body,"),
        "{report}"
    );
}

/// What the lines hold, as they hold it: a quantity's number and unit, a unit this version does
/// not know as written, a word, bytes in lowercase hex; no value, no origin and no time where the
/// line has none; `0` samples as recorded. A `let` is a measurement with its name; a line of an
/// imported file names that file and its line; a line of a file the header does not list (a
/// pack's group file) has no copy, so no text and no bound; a line of an unentered scope is the
/// planned line, not its owner. Catches: a value turned into 0 or a default, an unknown unit
/// dropped, the owner's line in place of the planned one, the test's file in place of the
/// group's, a report that fails or makes up a text for a pack's line.
#[test]
fn a_row_holds_what_its_line_recorded_and_nothing_else() {
    let (mut header, run) = simulated();
    header.inputs[0].input = forms();
    let group = digest('9');
    let mut valued = verdict_event(at(5), Mode::Expect, 3, Verdict::Pass);
    valued.value = Some(LineValue::Known(Value::Quantity(amps(25, 2))));
    valued.origin = Some(Origin::Measured);
    valued.evidence = Some(TimeInterval {
        earliest: None,
        latest: Nanos(7),
    });
    valued.clock = Some(ClockName::Virtual);
    let mut unknown = verdict_event(at(6), Mode::Expect, 1, Verdict::Fail);
    unknown.value = Some(LineValue::UnknownUnit(UnknownUnit {
        value: decimal(15, 1),
        symbol: "rpm".to_owned(),
    }));
    let mut word = verdict_event(at(12), Mode::Expect, 1, Verdict::Pass);
    word.value = Some(LineValue::Known(Value::Word(name("on"))));
    let mut bytes = verdict_event(at(15), Mode::Expect, 1, Verdict::Pass);
    bytes.value = Some(LineValue::Known(Value::Bytes(vec![0xDE, 0x0A])));
    let mut unrun = verdict_event(
        at(4),
        Mode::Expect,
        0,
        Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
    );
    unrun.unrun = Some(UnrunPlan {
        planned_step: step(&forms(), 20, &[File, Test(1), ScopeSeg::Step(1)]),
        blocked_by: at(5),
    });
    let measured = LetEvent {
        step: at(18),
        name: name("level"),
        source: LetSource::Reading {
            role: name("main"),
            reading: name("voltage"),
        },
        value: LineValue::Known(Value::Quantity(volts(12, 0))),
        origin: Some(Origin::Measured),
        computed_from: None,
        evidence: Some(TimeInterval {
            earliest: Some(Nanos(5)),
            latest: Nanos(6),
        }),
        clock: Some(ClockName::Virtual),
    };
    let in_group = verdict_event(
        step(&group, 2, &[File, Test(1), ScopeSeg::Call(19)]),
        Mode::Expect,
        1,
        Verdict::Pass,
    );
    // A line of a pack's group file: the header does not list the file, the run has no copy.
    let pack_file = digest('8');
    let in_pack = verdict_event(
        step(&pack_file, 4, &[File, Test(1), ScopeSeg::Call(19)]),
        Mode::Expect,
        1,
        Verdict::Pass,
    );
    header.inputs.push(hbs_record::fixtures::input_ref(
        hbs_record::InputKind::Import,
        "commands/check.hbt".to_owned(),
        group.clone(),
    ));
    let torn_down = verdict_event(
        step(&forms(), 22, &[File, Test(1), Teardown]),
        Mode::Expect,
        1,
        Verdict::Pass,
    );
    let mut lines = RecordLines::new();
    let opened = EventBody::Enter(enter(
        at(3),
        ScopeKind::Test,
        "T".to_owned(),
        Nanos(0),
        ClockName::Virtual,
    ));
    for (n, body) in [
        (1, opened),
        (2, EventBody::Verdict(valued)),
        (3, EventBody::Verdict(unknown)),
        (4, EventBody::Verdict(word)),
        (5, EventBody::Verdict(bytes)),
        (6, EventBody::Verdict(unrun)),
        (7, EventBody::Let(measured)),
        (8, EventBody::Verdict(in_group)),
        (9, EventBody::Verdict(torn_down)),
        (10, EventBody::Verdict(in_pack)),
        (
            11,
            EventBody::Leave(leave(
                at(3),
                ScopeKind::Test,
                Flow::RanToEnd,
                Nanos(9),
                ClockName::Virtual,
            )),
        ),
    ] {
        lines.push(&event(n, Source::Simulated, body));
    }
    let group_text = "group check\n  expect main.voltage < 14 V\n";
    let mut forms_copy = copy_of(forms(), FORMS);
    let mut group_copy = copy_of(group.clone(), group_text);
    let report = export_lines(&header, &run, &lines, |asked: &Digest| {
        if *asked == group {
            group_copy(asked)
        } else {
            forms_copy(asked)
        }
    })
    .unwrap_or_else(|error| panic!("{error:?}"));
    // value, unit, origin, samples; clock, from_ns, to_ns.
    let values = |cells: &[String]| [18, 19, 20, 21, 29, 30, 31].map(|at| cells[at].clone());
    assert_eq!(
        values(&row(&report, 2)),
        ["0.25", "A", "measured", "3", "virtual", "", "7"]
    );
    assert_eq!(
        values(&row(&report, 3)),
        ["1.5", "rpm", "", "1", "", "", ""]
    );
    assert_eq!(values(&row(&report, 4)), ["on", "", "", "1", "", "", ""]);
    assert_eq!(values(&row(&report, 5)), ["de0a", "", "", "1", "", "", ""]);
    let unrun = row(&report, 6);
    assert_eq!(values(&unrun), ["", "", "", "0", "", "", ""]);
    // kind, part, line_file, line; the verdict and its reason.
    assert_eq!(&unrun[9..13], ["verdict", "body", "*", "20"]);
    assert_eq!(&unrun[16..18], ["not_evaluated", "earlier_failure"]);
    let measured = row(&report, 7);
    assert_eq!(
        &measured[9..18],
        [
            "measurement",
            "body",
            "*",
            "18",
            "let level = main.voltage",
            "",
            "level",
            "",
            ""
        ]
    );
    assert_eq!(
        values(&measured),
        ["12", "V", "measured", "", "virtual", "5", "6"]
    );
    let in_group = row(&report, 8);
    // The test is the test of `FORMS`; the line is the imported file's, with its own text and
    // bounds.
    assert_eq!(&in_group[4..8], ["*", "3", "forms", "T"]);
    assert_eq!(
        &in_group[10..14],
        [
            "body",
            "commands/check.hbt",
            "2",
            "expect main.voltage < 14 V"
        ]
    );
    assert_eq!(bounds(&in_group), ["<", "", "", "", "14", "V", ""]);
    assert_eq!(&row(&report, 9)[10..13], ["teardown", "*", "22"]);
    // The pack's line: its file by its digest, no text and no bound, nothing loaded for it.
    let in_pack = row(&report, 10);
    assert_eq!(&in_pack[10..14], ["body", pack_file.as_str(), "4", ""]);
    assert_eq!(bounds(&in_pack), ["", "", "", "", "", "", ""]);
    assert_eq!(&in_pack[16..18], ["pass", ""]);
    assert_eq!(
        report.split("\r\n").filter(|row| !row.is_empty()).count(),
        10
    );
}

/// A file's setup and teardown own their lines; a line after the test's `leave` belongs to no
/// test; every line kind but `verdict` and `let` is passed over. Catches: a line of a file scope
/// given the previous test, an action or a read reported as a row.
#[test]
fn the_scopes_own_their_lines_and_other_lines_are_no_rows() {
    let (mut header, run) = simulated();
    header.inputs[0].input = forms();
    let setup_line = verdict_event(
        step(&forms(), 12, &[File, Setup]),
        Mode::Expect,
        1,
        Verdict::Pass,
    );
    let mut lines = RecordLines::new();
    for (n, body) in [
        (
            1,
            EventBody::Enter(enter(
                step(&forms(), 12, &[File, Setup]),
                ScopeKind::FileSetup,
                String::new(),
                Nanos(0),
                ClockName::Virtual,
            )),
        ),
        (2, EventBody::Verdict(setup_line.clone())),
        (
            3,
            EventBody::Leave(leave(
                step(&forms(), 12, &[File, Setup]),
                ScopeKind::FileSetup,
                Flow::RanToEnd,
                Nanos(0),
                ClockName::Virtual,
            )),
        ),
        (
            4,
            EventBody::Wait(hbs_record::fixtures::wait_event(
                at(5),
                hbs_schema::TimeSpan {
                    start: Nanos(0),
                    end: Nanos(1),
                },
                ClockName::Virtual,
                0,
            )),
        ),
        (5, EventBody::Verdict(setup_line)),
        (6, EventBody::Tail),
    ] {
        lines.push(&event(n, Source::Simulated, body));
    }
    let report = export_lines(&header, &run, &lines, copy_of(forms(), FORMS))
        .unwrap_or_else(|error| panic!("{error:?}"));
    // file, test_line, id, title, then part.
    let owned = row(&report, 2);
    assert_eq!(&owned[4..8], ["*", "", "", ""]);
    assert_eq!(owned[10], "setup");
    let after = row(&report, 5);
    assert_eq!(&after[4..8], ["", "", "", ""]);
    assert_eq!(
        report.split("\r\n").filter(|row| !row.is_empty()).count(),
        3
    );
}

/// The report fails as `export` fails: a copy the loader does not give, a copy of other bytes,
/// a test line or a judging line the copy does not hold, two ids on one test, a fold of another
/// source. Catches: a report of empty texts for a missing copy, a row of a line the copy does
/// not hold.
#[test]
fn a_missing_or_wrong_copy_and_a_line_it_does_not_hold_fail_the_report() {
    let (header, run, lines) = parts(&events_suite());
    let missing = export_lines(&header, &run, &lines, |asked: &Digest| {
        Err(ExportError::InputUnavailable {
            digest: asked.clone(),
            detail: "missing".to_owned(),
        })
    });
    assert!(matches!(missing, Err(ExportError::InputUnavailable { .. })));
    let other = export_lines(&header, &run, &lines, |asked: &Digest| {
        Ok(ExportSource {
            digest: digest('1'),
            document: TextDocument::parse(asked.as_str().as_bytes())
                .unwrap_or_else(|error| panic!("{error:?}")),
        })
    });
    assert!(matches!(other, Err(ExportError::DigestMismatch { .. })));
    // A copy without the lines the record names.
    let short = export_lines(
        &header,
        &run,
        &lines,
        copy_of(hbs_script::fixtures::digest_suite(), "uses supply main\n"),
    );
    assert!(
        matches!(short, Err(ExportError::MissingTest { .. })),
        "{short:?}"
    );
    // Two ids on the test line 13.
    let twice =
        hbs_script::fixtures::TEXT_SUITE.replacen("  tags suite\n", "  id one\n  id two\n", 1);
    let ambiguous = export_lines(
        &header,
        &run,
        &lines,
        copy_of(hbs_script::fixtures::digest_suite(), twice),
    );
    assert!(
        matches!(ambiguous, Err(ExportError::AmbiguousId { line: 13, .. })),
        "{ambiguous:?}"
    );
    let mut bench = run.clone();
    bench.source = Source::Bench;
    assert_eq!(
        export_lines(
            &header,
            &bench,
            &lines,
            copy_of(
                hbs_script::fixtures::digest_suite(),
                hbs_script::fixtures::TEXT_SUITE
            )
        ),
        Err(ExportError::SourceMismatch)
    );
}
