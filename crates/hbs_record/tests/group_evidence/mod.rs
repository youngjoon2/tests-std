//! FX-MEAS2 (FX-MEAS request 6; `hbs_record.md` 「내보내기 판 2」): the deciding line of a failed
//! test that stands in a file the header does not list as an input (a pack's group file: the
//! header names the pack, not its files). The run holds no copy of that file, so the report of
//! export version 2 writes the line's number, value and origin with an empty `expected` and goes
//! on; a file the header lists still needs its copy. And the one entry the command line and the
//! results screen make their reports with (`export_report`). Each test names the change it
//! catches.

use std::cell::RefCell;

use hbs_record::fixtures::{events_fail_current, input_ref};
use hbs_record::{
    EventBody, ExportError, ExportFormat, ExportKind, ExportSource, Header, InputKind, RecordLines,
    RunResult, export, export_lines, export_report, fold,
};
use hbs_schema::{Digest, Verdict};
use hbs_text::TextDocument;

/// The header and the fold of `fail_current`: its window of line 9 fails with 0.25 A measured.
fn fail_current() -> (Header, RunResult) {
    let events = events_fail_current();
    let EventBody::Header(header) = &events[0].body else {
        panic!("the record starts with its header");
    };
    let run = fold(&events).unwrap_or_else(|error| panic!("a hand record folds: {error:?}"));
    (header.clone(), run)
}

/// The group file of a pack the deciding line is moved to.
fn group() -> Digest {
    hbs_schema::fixtures::digest('8')
}

/// A pack's group file whose line 10 is the window of the moved line.
const GROUP_TEXT: &str = "group check_voltage\n  about Judges the meter\n  param meter lab.dmm\n  param lo voltage\n  param hi voltage\n  param settle duration = 100 ms\n\n  meter.configure function=dcv\n  wait $settle\n  expect meter.dcv in $lo .. $hi\n";

/// `fail_current` with the deciding line of its failed test, the window of line 9, standing at
/// line 10 of [`group`] instead, as a failed `expect` of a called pack group does.
fn decided_in_group(run: &mut RunResult) {
    let line = run.tests[0]
        .lines
        .iter_mut()
        .find(|line| line.verdict == Verdict::Fail)
        .unwrap_or_else(|| panic!("the failed test has its failed line"));
    line.step.input = group();
    line.step.line = 10;
}

/// A loader that gives the run's copy of the test file of `fail_current` and, with `group_copy`,
/// [`GROUP_TEXT`] as the copy of [`group`]; every other digest is refused. Each digest asked for
/// is written down in `asked`.
fn copies<'a>(
    asked: &'a RefCell<Vec<Digest>>,
    group_copy: bool,
) -> impl FnMut(&Digest) -> Result<ExportSource, ExportError> + 'a {
    move |digest: &Digest| {
        asked.borrow_mut().push(digest.clone());
        let text = if *digest == hbs_script::fixtures::digest_fail_current() {
            hbs_script::fixtures::TEXT_FAIL_CURRENT
        } else if group_copy && *digest == group() {
            GROUP_TEXT
        } else {
            return Err(ExportError::InputUnavailable {
                digest: digest.clone(),
                detail: "no copy".to_owned(),
            });
        };
        Ok(ExportSource {
            digest: digest.clone(),
            document: TextDocument::parse(text.as_bytes())
                .unwrap_or_else(|error| panic!("{error:?}")),
        })
    }
}

/// The deciding line in a file the header does not list: both formats write its line, value and
/// origin with an empty `expected`, nothing is loaded for that file, and the bytes are those of
/// the same record decided in its test file but for the line's number and text. Catches: a
/// report that fails as a whole for want of the file's copy (before FX-MEAS2), a text made up
/// for the line, a value or origin left out with the text, a copy asked for that the run cannot
/// hold, another byte of the report changed.
#[test]
fn a_deciding_line_in_a_file_the_header_does_not_list_has_no_text_and_the_report_goes_on() {
    let (header, mut run) = fail_current();
    decided_in_group(&mut run);
    let asked = RefCell::new(Vec::new());
    let csv = export(&header, &run, ExportFormat::Csv, copies(&asked, true))
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert!(csv.ends_with(",10,,0.25 A,measured,\r\n"), "{csv}");
    let xml = export(&header, &run, ExportFormat::Junit, copies(&asked, true))
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert!(
        xml.contains(
            "<failure type=\"fail\" evidence_line=\"10\" expected=\"\" observed=\"0.25 A\" origin=\"measured\"/>"
        ),
        "{xml}"
    );
    assert!(
        !asked.borrow().contains(&group()),
        "the copy of a file the header does not list was asked for: {:?}",
        asked.borrow()
    );
    let (_, decided_in_the_test) = fail_current();
    let csv_before = export(
        &header,
        &decided_in_the_test,
        ExportFormat::Csv,
        copies(&asked, false),
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(
        csv,
        csv_before.replace(",9,expect main.current in 0.4 A .. 0.5 A,", ",10,,")
    );
    let xml_before = export(
        &header,
        &decided_in_the_test,
        ExportFormat::Junit,
        copies(&asked, false),
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(
        xml,
        xml_before.replace(
            "evidence_line=\"9\" expected=\"expect main.current in 0.4 A .. 0.5 A\"",
            "evidence_line=\"10\" expected=\"\""
        )
    );
}

/// The same line in a file the header lists (an imported file): its copy is read and checked as
/// before. Without the copy, or with a copy of other bytes, the report fails with its cause; a
/// copy without the line fails it too; with the copy the line is written as the copy writes it.
/// Catches: the empty text of a pack's file given to a listed file whose copy is missing or
/// wrong (a report that hides a missing copy).
#[test]
fn a_deciding_line_in_a_file_the_header_lists_still_needs_its_copy() {
    let (mut header, mut run) = fail_current();
    decided_in_group(&mut run);
    header.inputs.push(input_ref(
        InputKind::Import,
        "commands/check.hbt".to_owned(),
        group(),
    ));
    let asked = RefCell::new(Vec::new());
    for format in [ExportFormat::Csv, ExportFormat::Junit] {
        let missing = export(&header, &run, format, copies(&asked, false));
        assert!(
            matches!(&missing, Err(ExportError::InputUnavailable { digest, .. }) if *digest == group()),
            "{missing:?}"
        );
        let mut other = copies(&asked, true);
        let wrong = export(&header, &run, format, |digest: &Digest| {
            let mut copy = other(digest)?;
            if *digest == group() {
                copy.digest = hbs_schema::fixtures::digest('9');
            }
            Ok(copy)
        });
        assert!(
            matches!(&wrong, Err(ExportError::DigestMismatch { .. })),
            "{wrong:?}"
        );
    }
    let csv = export(&header, &run, ExportFormat::Csv, copies(&asked, true))
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert!(
        csv.ends_with(",10,expect meter.dcv in $lo .. $hi,0.25 A,measured,\r\n"),
        "{csv}"
    );
    run.tests[0]
        .lines
        .iter_mut()
        .filter(|line| line.step.input == group())
        .for_each(|line| line.step.line = 40);
    let short = export(&header, &run, ExportFormat::Csv, copies(&asked, true));
    assert!(
        matches!(&short, Err(ExportError::MissingTest { line: 40, .. })),
        "{short:?}"
    );
}

/// The one entry of both reports: each kind is the report of its own function over the same
/// record, a format is the kind of its report, and a failure is the function's. Catches: a kind
/// made into the other report (the line report for `csv`, the CSV for the line report), and an
/// entry that changes a byte or a failure of the function it stands for.
#[test]
fn each_kind_of_report_is_its_own_functions_report() {
    let events = events_fail_current();
    let (header, run) = fail_current();
    let mut lines = RecordLines::new();
    for line in &events {
        lines.push(line);
    }
    let asked = RefCell::new(Vec::new());
    for format in [ExportFormat::Junit, ExportFormat::Csv] {
        assert_eq!(ExportKind::from(format), ExportKind::Report(format));
        assert_eq!(
            export_report(&header, &run, &lines, format.into(), copies(&asked, false)),
            export(&header, &run, format, copies(&asked, false))
        );
    }
    let report = export_report(
        &header,
        &run,
        &lines,
        ExportKind::Lines,
        copies(&asked, false),
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(
        Ok(report.clone()),
        export_lines(&header, &run, &lines, copies(&asked, false))
    );
    assert!(
        report.starts_with("export_version,source,rehearsal,dut,"),
        "{report}"
    );
    let missing = |_: &Digest| {
        Err(ExportError::InputUnavailable {
            digest: hbs_schema::fixtures::digest('7'),
            detail: "missing".to_owned(),
        })
    };
    for kind in [ExportKind::Report(ExportFormat::Csv), ExportKind::Lines] {
        assert_eq!(
            export_report(&header, &run, &lines, kind, missing),
            Err(ExportError::InputUnavailable {
                digest: hbs_schema::fixtures::digest('7'),
                detail: "missing".to_owned(),
            })
        );
    }
}
