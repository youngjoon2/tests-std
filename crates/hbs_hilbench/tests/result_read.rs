#![allow(clippy::unwrap_used)]

use hbs_doc::{Span, Uncertainty};
use hbs_hilbench::*;

const HEADER: &str =
    "TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode";
const EXAMPLE: &[u8] = include_bytes!("../fixtures/result-example.csv");
const FIXTURES: [&[u8]; 10] = [
    EXAMPLE,
    include_bytes!("../fixtures/result-repeated.csv"),
    include_bytes!("../fixtures/result-quoted.csv"),
    include_bytes!("../fixtures/result-bom-crlf.csv"),
    include_bytes!("../fixtures/result-header-only.csv"),
    include_bytes!("../fixtures/result-header-params.csv"),
    include_bytes!("../fixtures/result-header-order.csv"),
    include_bytes!("../fixtures/result-broken.csv"),
    include_bytes!("../fixtures/result-open-quote.csv"),
    include_bytes!("../fixtures/result-continuation.csv"),
];

fn lines(file: &ResultFile) -> Vec<&ResultLine> {
    file.parts
        .iter()
        .filter_map(|part| match part {
            ResultPart::Line(line) => Some(line),
            _ => None,
        })
        .collect()
}

fn check_partition(bytes: &[u8]) -> ResultFile {
    let file = ResultFile::parse(bytes, hbs_hilbench::ResultHeader::Original).unwrap();
    assert_eq!(file.as_bytes(), bytes);
    assert_eq!(
        file,
        ResultFile::parse(bytes, hbs_hilbench::ResultHeader::Original).unwrap()
    );
    let mut end = 0;
    let mut joined = Vec::new();
    for part in &file.parts {
        let span = part.span();
        assert_eq!(span.start, end);
        assert!(span.start <= span.end);
        joined.extend_from_slice(file.bytes(span).unwrap());
        end = span.end;
        if let ResultPart::Line(line) = part {
            assert!(line.span.start <= line.content.start && line.content.end <= line.span.end);
            for cell in &line.cells {
                assert!(line.content.start <= cell.span.start && cell.span.end <= line.content.end);
                assert!(cell.span.start <= cell.span.end);
                assert!(std::str::from_utf8(file.bytes(cell.span).unwrap()).is_ok());
            }
            assert_eq!(line.values().is_some(), line.kind == ResultLineKind::Row);
        }
    }
    assert_eq!(end, bytes.len());
    assert_eq!(joined, bytes);
    for limitation in [
        ResultLimitation::InputCorrespondenceUnknown,
        ResultLimitation::ReportingCompletenessUnknown,
    ] {
        assert!(file.limitations.contains(&limitation));
    }
    for error in &file.shape_errors {
        assert_eq!(error.evidence, file.evidence);
    }
    file
}

#[test]
fn documented_example_is_only_nine_text_cells_with_source_positions() {
    // Document 05 §6 L83–84: structural example, not a HW observation (L87).
    let file = check_partition(EXAMPLE);
    assert!(file.shape_errors.is_empty());
    assert_eq!(
        file.limitations,
        [
            ResultLimitation::InputCorrespondenceUnknown,
            ResultLimitation::ReportingCompletenessUnknown
        ]
    );
    let rows = lines(&file);
    let row = rows[1];
    assert_eq!(row.number, 2);
    assert_eq!(
        row.values(),
        Some(ResultValues {
            tc: "1",
            sequence: "1",
            command: "ExpectCanRx",
            parameters: "network=B;id=0x123",
            window_time: "0",
            description: "no frame",
            details: "Executed=No; Received=No",
            result: "Fail",
            reason_code: "NO_FRAME_TIMEOUT",
        })
    );
    let values = [
        "1",
        "1",
        "ExpectCanRx",
        "network=B;id=0x123",
        "0",
        "no frame",
        "Executed=No; Received=No",
        "Fail",
        "NO_FRAME_TIMEOUT",
    ];
    let mut offset = HEADER.len() + 1;
    for (cell, expected) in row.cells.iter().zip(values) {
        assert_eq!(
            cell.span,
            Span {
                start: offset,
                end: offset + expected.len()
            }
        );
        assert_eq!(cell.decoded.as_deref(), Some(expected));
        assert_eq!(file.bytes(cell.span), Some(expected.as_bytes()));
        offset += expected.len() + 1;
    }
    assert_eq!(row.span.end, EXAMPLE.len());
    assert_eq!(row.content.end, EXAMPLE.len() - 1);
}

#[test]
fn repeated_commands_remain_separate_in_file_order() {
    // Document 05 §6 L91: duplicates must be left for the later ambiguous lookup.
    let file = check_partition(FIXTURES[1]);
    let rows: Vec<_> = lines(&file)
        .into_iter()
        .filter_map(ResultLine::values)
        .collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (rows[0].tc, rows[0].sequence, rows[0].command),
        ("1", "1", "FakeRepeat")
    );
    assert_eq!(
        (rows[1].tc, rows[1].sequence, rows[1].command),
        ("1", "1", "FakeRepeat")
    );
    assert_eq!(rows[0].description, "fake first");
    assert_eq!(rows[1].description, "fake second");
}

#[test]
fn quoting_unicode_whitespace_dash_empty_and_large_number_are_opaque() {
    let file = check_partition(FIXTURES[2]);
    let row = lines(&file)[1];
    assert_eq!(
        row.values(),
        Some(ResultValues {
            tc: "18446744073709551616",
            sequence: " 01 ",
            command: " Fake😀 ",
            parameters: "FakeKey=\"가,나😀\"; Other=none",
            window_time: "-",
            description: "",
            details: " fake; key=value, \"인용😀\" ",
            result: " FakeResult ",
            reason_code: "",
        })
    );
    assert_eq!(
        file.bytes(row.cells[3].span),
        Some("\"FakeKey=\"\"가,나😀\"\"; Other=none\"".as_bytes())
    );
    let all_empty = check_partition(format!("{HEADER}\n,,,,,,,,").as_bytes());
    let empty = lines(&all_empty)[1].values().unwrap();
    assert_eq!(
        (empty.tc, empty.sequence, empty.command, empty.result),
        ("", "", "", "")
    );
    let dashes = check_partition(format!("{HEADER}\n-,-,-,-,-,-,-,-,-").as_bytes());
    assert_eq!(lines(&dashes)[1].values().unwrap().tc, "-");
}

#[test]
fn exact_and_fully_quoted_headers_work_without_input_header_semantics() {
    let quoted = HEADER
        .split(',')
        .map(|name| format!("\"{name}\""))
        .collect::<Vec<_>>()
        .join(",");
    for header in [HEADER.to_owned(), quoted] {
        let file = check_partition(
            format!("# fake preamble\n\n{header}\n1,1,Fake,-,-,-,-,-,-").as_bytes(),
        );
        assert!(file.shape_errors.is_empty());
        assert_eq!(lines(&file)[2].kind, ResultLineKind::Header);
        assert_eq!(lines(&file)[3].values().unwrap().command, "Fake");
    }
}

#[test]
fn invalid_headers_report_exact_differing_positions_and_never_bind_rows() {
    for (header, positions) in [
        (HEADER.replace("Parameters", "Params"), vec![3]),
        (HEADER.replace("TC#,Sequence", "Sequence,TC#"), vec![0, 1]),
        (HEADER.replace("TC#", "tc#"), vec![0]),
        (HEADER.replace("TC#", "FakeUnknown"), vec![0]),
        (HEADER.replace(",ReasonCode", ""), vec![8]),
        (format!("{HEADER},FakeExtra"), vec![9]),
    ] {
        let file = check_partition(format!("{header}\n1,1,Fake,-,-,-,-,-,-\n").as_bytes());
        let [error] = file.shape_errors.as_slice() else {
            panic!("{:?}", file.shape_errors)
        };
        let ResultShapeProblem::Header {
            line,
            span,
            differences,
            ..
        } = &error.kind
        else {
            panic!("{error:?}")
        };
        assert_eq!(*line, 1);
        assert_eq!(file.bytes(*span), Some(format!("{header}\n").as_bytes()));
        assert_eq!(
            differences.iter().map(|d| d.index).collect::<Vec<_>>(),
            positions
        );
        for difference in differences {
            assert_eq!(difference.expected, HEADER.split(',').nth(difference.index));
            assert_eq!(
                difference.actual.as_deref(),
                header.split(',').nth(difference.index)
            );
        }
        assert_eq!(lines(&file)[1].kind, ResultLineKind::Unbound);
        assert!(lines(&file)[1].values().is_none());
        assert_eq!(lines(&file)[1].cells[2].decoded.as_deref(), Some("Fake"));
    }
}

#[test]
fn missing_header_invalid_utf8_and_header_only_have_explicit_limits() {
    for bytes in [b"".as_slice(), b"# fake\n\n\t", b"\xef\xbb\xbf"] {
        let file = check_partition(bytes);
        assert!(matches!(
            file.shape_errors[0].kind,
            ResultShapeProblem::MissingHeader
        ));
        assert!(file.limitations.contains(&ResultLimitation::NoRows));
    }
    let file = check_partition(FIXTURES[4]);
    assert!(file.shape_errors.is_empty());
    assert_eq!(
        file.limitations,
        [
            ResultLimitation::InputCorrespondenceUnknown,
            ResultLimitation::ReportingCompletenessUnknown,
            ResultLimitation::NoRows
        ]
    );
    for bytes in [b"\xff".as_slice(), b"abc\xc3", b"\xef\xbb\xbf\xff\r\n"] {
        let file = check_partition(bytes);
        let error = std::str::from_utf8(bytes).unwrap_err();
        assert_eq!(
            file.shape_errors[0].kind,
            ResultShapeProblem::InvalidUtf8 {
                valid_up_to: error.valid_up_to(),
                error_len: error.error_len()
            }
        );
        assert_eq!(
            file.parts,
            [ResultPart::Undecoded(Span {
                start: 0,
                end: bytes.len()
            })]
        );
        assert!(!file.limitations.contains(&ResultLimitation::NoRows));
    }
}

#[test]
fn broken_rows_and_non_rows_are_retained_with_reasons() {
    let file = check_partition(FIXTURES[7]);
    let rows = lines(&file);
    assert_eq!(rows.len(), 7);
    assert_eq!(
        rows[1].problems,
        [ResultLineProblem::ColumnCount {
            expected: 9,
            actual: 3
        }]
    );
    for row in &rows[1..4] {
        assert_eq!(row.kind, ResultLineKind::Broken);
        assert!(row.values().is_none());
    }
    for row in &rows[2..4] {
        assert!(row.problems.iter().any(|p| matches!(p, ResultLineProblem::Csv(issue) if issue.reason == Uncertainty::CsvQuotePlacement)));
        assert!(row.cells[2].decoded.is_none());
    }
    assert_eq!(
        rows[4].kind,
        ResultLineKind::NonRow(ResultNonRow::CommentLike)
    );
    assert_eq!(rows[5].kind, ResultLineKind::NonRow(ResultNonRow::Blank));
    assert_eq!(
        rows[6].kind,
        ResultLineKind::NonRow(ResultNonRow::WhitespaceOnly)
    );
    assert!(
        file.limitations
            .contains(&ResultLimitation::BrokenLinesPresent)
    );
    assert!(
        file.limitations
            .contains(&ResultLimitation::NonRowLinesPresent)
    );
    assert!(!file.limitations.contains(&ResultLimitation::OpenQuoteAtEnd));
    let extra = check_partition(format!("{HEADER}\n1,1,Fake,-,-,-,-,-,-,extra").as_bytes());
    assert_eq!(
        lines(&extra)[1].problems,
        [ResultLineProblem::ColumnCount {
            expected: 9,
            actual: 10
        }]
    );
}

#[test]
fn open_quote_and_unresolved_tail_never_recover_as_new_rows() {
    let eof = check_partition(FIXTURES[8]);
    assert!(eof.limitations.contains(&ResultLimitation::OpenQuoteAtEnd));
    assert!(lines(&eof)[1].problems.iter().any(|p| matches!(p, ResultLineProblem::Csv(issue) if issue.reason == Uncertainty::UnclosedCsvQuote)));
    let tail = check_partition(FIXTURES[9]);
    let rows = lines(&tail);
    assert_eq!(rows.len(), 5);
    for row in &rows[1..] {
        assert_eq!(row.kind, ResultLineKind::Broken);
        assert!(row.problems.iter().any(|p| matches!(p, ResultLineProblem::Csv(issue) if issue.reason == Uncertainty::QuotedLineBreak)));
        assert!(row.values().is_none());
    }
    for row in &rows[2..] {
        assert!(row.cells.is_empty());
        assert!(
            !row.problems
                .iter()
                .any(|p| matches!(p, ResultLineProblem::ColumnCount { .. }))
        );
    }
    assert!(
        !tail
            .limitations
            .contains(&ResultLimitation::NonRowLinesPresent)
    );
    assert!(
        tail.limitations
            .contains(&ResultLimitation::CsvConventionsUnverified)
    );
    for header in ["\"TC#", "\"TC#\n# fake\n\n"] {
        let file = check_partition(header.as_bytes());
        assert!(matches!(
            file.shape_errors[0].kind,
            ResultShapeProblem::Header { .. }
        ));
        assert!(file.limitations.contains(&ResultLimitation::OpenQuoteAtEnd));
        assert!(lines(&file).iter().all(|line| line.values().is_none()));
    }
}

#[test]
fn every_result_and_shape_error_exposes_only_unverified_contracts() {
    for bytes in FIXTURES.into_iter().chain([b"".as_slice(), b"\xff"]) {
        let file = check_partition(bytes);
        let ids: Vec<_> = file
            .evidence
            .contracts
            .iter()
            .map(|c| (c.id.as_str(), c.status))
            .collect();
        for id in ["HC-116", "HC-124", "HC-125", "HC-126", "HC-127", "HC-128"] {
            assert!(ids.contains(&(id, ContractStatus::DocumentedUnverified)));
        }
        for id in ["HC-146", "HC-175", "HC-225"] {
            assert!(ids.contains(&(id, ContractStatus::AssumedUnverified)));
        }
        assert!(!ids.iter().any(|(id, _)| *id == "HC-186"));
        assert_eq!(
            file.evidence.encoding,
            ResultEncodingPolicy::Utf8OnlyUnverifiedProposal
        );
    }
}

#[test]
fn fixture_byte_properties_are_intentional() {
    for (index, bytes) in FIXTURES.into_iter().enumerate() {
        assert!(std::str::from_utf8(bytes).is_ok());
        assert_eq!(bytes.starts_with(&[0xef, 0xbb, 0xbf]), index == 3);
        assert_eq!(bytes.ends_with(b"\n"), ![4, 8, 9].contains(&index));
        assert_eq!(bytes.contains(&b'\r'), [3, 9].contains(&index));
        if index == 3 {
            assert_eq!(bytes.iter().filter(|&&b| b == b'\r').count(), 2);
            assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 2);
            assert!(
                bytes
                    .windows(2)
                    .filter(|pair| pair[0] == b'\r')
                    .all(|pair| pair == b"\r\n")
            );
            let file = check_partition(bytes);
            assert_eq!(file.parts[0], ResultPart::Bom(Span { start: 0, end: 3 }));
            assert_eq!(lines(&file)[0].span.start, 3);
            assert_eq!(lines(&file)[1].number, 2);
            assert_eq!(lines(&file)[1].values().unwrap().command, "FakeCommand");
        }
        if index == 9 {
            assert!(bytes.ends_with(b"\r"));
        }
    }
}

fn step(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed
}

#[test]
fn small_generated_bytes_utf8_and_fixture_neighborhoods_partition_losslessly() {
    let mut seed = 92;
    for _ in 0..512 {
        let size = (step(&mut seed) % 96) as usize;
        let bytes: Vec<_> = (0..size).map(|_| (step(&mut seed) >> 32) as u8).collect();
        check_partition(&bytes);
        let text: String = (0..size)
            .map(|_| char::from_u32((step(&mut seed) % 0x110000) as u32).unwrap_or('😀'))
            .collect();
        check_partition(text.as_bytes());
        let atoms = [
            "a", "한😀", ",", "\"", "\"\"", "\r", "\n", "#", "\u{feff}", " ", "-", ";=",
        ];
        let text = (0..size)
            .map(|_| atoms[(step(&mut seed) % atoms.len() as u64) as usize])
            .collect::<String>();
        check_partition(text.as_bytes());
        check_partition(format!("{HEADER}\n{text}").as_bytes());
    }
    for bytes in FIXTURES {
        for length in 0..=bytes.len() {
            check_partition(&bytes[..length]);
        }
        for index in 0..bytes.len() {
            let mut changed = bytes.to_vec();
            changed[index] = b'"';
            check_partition(&changed);
        }
    }
}
