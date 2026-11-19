// Test-only public observation oracle; no private parser/editor access.
use hbs_doc::*;

pub fn assert_reparsed(doc: &Document) {
    let fresh = Document::from_text(doc.source());
    let normalize = |doc: &Document| {
        let position = |id| doc.rows().iter().position(|row| row.id == id);
        let lines: Vec<_> = doc
            .lines()
            .iter()
            .map(|line| {
                let kind = match line.kind {
                    LineKind::Data(id) => format!("data:{:?}", position(id)),
                    LineKind::Unresolved { row, reason } => {
                        format!("unresolved:{:?}:{reason:?}", position(row))
                    }
                    kind => format!("{kind:?}"),
                };
                (line.number, line.span, line.content, line.ending, kind)
            })
            .collect();
        let rows: Vec<_> = doc
            .rows()
            .iter()
            .map(|row| {
                assert_eq!(doc.row(row.id).map(|r| r.span), Some(row.span));
                format!(
                    "{:?}",
                    (
                        row.line,
                        row.span,
                        &row.cells,
                        &row.tc,
                        &row.sequence,
                        &row.window_time,
                        &row.params
                    )
                )
            })
            .collect();
        let cases: Vec<_> = doc
            .test_cases()
            .iter()
            .map(|case| {
                (
                    case.number,
                    case.assumptions,
                    case.slots
                        .iter()
                        .map(|slot| {
                            (
                                slot.sequence,
                                slot.assumptions,
                                slot.rows.iter().map(|id| position(*id)).collect::<Vec<_>>(),
                            )
                        })
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        format!(
            "{:?}",
            (
                doc.bom(),
                doc.header(),
                doc.diagnostics(),
                lines,
                rows,
                cases
            )
        )
    };
    assert_eq!(normalize(doc), normalize(&fresh));
}
