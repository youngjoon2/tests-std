#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use hbs_script::*;

pub const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

pub fn cells(bytes: &[u8]) -> Vec<Vec<String>> {
    let doc = hbs_doc::Document::parse(bytes).unwrap();
    doc.rows()
        .iter()
        .map(|row| {
            COLUMNS
                .iter()
                .map(|column| row.cell(*column).unwrap().decoded().unwrap().to_owned())
                .collect()
        })
        .collect()
}

pub fn ids(doc: &Document) -> Vec<LineId> {
    (1..=doc.lines().len())
        .map(|number| doc.line_id(number).unwrap())
        .collect()
}

pub fn assert_import(input: &[u8], imported: &ImportedCsv) {
    let original = hbs_doc::Document::parse(input).unwrap();
    assert_eq!(imported.original, input);
    assert_eq!(&import_csv(input).unwrap(), imported);
    assert!(!imported.source.starts_with('\u{feff}'));
    assert!(!imported.source.contains('\r'));
    let script = Document::from_text(&imported.source);
    assert!(
        script.diagnostics().is_empty(),
        "{:?}",
        script.diagnostics()
    );
    let generated = script.generate().unwrap();
    let csv = hbs_doc::Document::parse(&generated.bytes).unwrap();
    assert_eq!(csv.lines().len(), original.lines().len());
    assert_eq!(generated.map.csv_to_source.len(), csv.lines().len());
    assert_eq!(imported.csv_to_source.len(), original.lines().len());
    let mut output_line = 2;
    for line in original.lines() {
        let source = imported.csv_to_source[line.number - 1];
        if line.kind == hbs_doc::LineKind::Header {
            assert_eq!(source, None);
            continue;
        }
        let source = source.unwrap();
        assert_eq!(generated.map.source_to_csv[source - 1], Some(output_line));
        let emitted = &generated.map.csv_to_source[output_line - 1];
        assert_eq!(emitted.source_line, Some(source));
        let output = &generated.bytes[emitted.bytes.clone()];
        let raw = imported.raw.iter().find(|raw| raw.csv_line == line.number);
        if let Some(raw) = raw {
            assert_eq!(raw.source_line, source);
            assert!(!raw.reasons.is_empty());
            assert_eq!(emitted.kind, CsvLineKind::Raw);
            assert_eq!(output, original.text(line.span).unwrap().as_bytes());
        }
        match line.kind {
            hbs_doc::LineKind::Blank => {
                assert!(raw.is_none());
                assert_eq!(output, b"\n");
            }
            hbs_doc::LineKind::Comment => {
                assert!(raw.is_none());
                assert_eq!(
                    output,
                    (original.text(line.content).unwrap().trim_start().to_owned() + "\n")
                        .as_bytes()
                );
            }
            hbs_doc::LineKind::Data(id) => {
                let row = original.row(id).unwrap();
                let values: Option<Vec<_>> = COLUMNS
                    .iter()
                    .map(|column| row.cell(*column).and_then(|cell| cell.decoded().ok()))
                    .collect();
                let structural = matches!(row.tc.input, hbs_doc::Input::Value(_))
                    && matches!(row.sequence.input, hbs_doc::Input::Value(_))
                    && values.as_ref().is_some_and(|values| {
                        !values[2].is_empty()
                            && values.iter().all(|value| !value.contains(['\r', '\n']))
                    });
                assert_eq!(raw.is_none(), structural);
                if structural {
                    let hbs_doc::LineKind::Data(output_id) = csv.lines()[output_line - 1].kind
                    else {
                        panic!("lost structured row")
                    };
                    let output_row = csv.row(output_id).unwrap();
                    let output_values: Vec<_> = COLUMNS
                        .iter()
                        .map(|column| output_row.cell(*column).unwrap().decoded().unwrap())
                        .collect();
                    assert_eq!(output_values, values.unwrap());
                }
            }
            hbs_doc::LineKind::Unresolved { .. } => assert!(raw.is_some()),
            hbs_doc::LineKind::Header => unreachable!(),
        }
        output_line += 1;
    }
}
