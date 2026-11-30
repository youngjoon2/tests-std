//! Table data projected only from the converter's successful output or complete refusal list.
use gpui::SharedString;
use hbs_script::NodeKind;
use hbs_text::TextDocument;
use hbs_ui::{
    UiLanguage,
    table::{ColumnWidth, TableColumn, TableColumns, TableError},
};
use hbs_workspace::scenario_file::{Reason, Refusal};

pub(super) struct Row {
    pub cells: Vec<SharedString>,
    pub raw: SharedString,
    pub mapping: SharedString,
    pub source: SharedString,
    pub line: Option<usize>,
    pub alternate: bool,
}
pub(super) struct Grid {
    pub rows: Vec<Row>,
    pub refused: bool,
    pub count: usize,
}
/// Remove only the common source margin, keeping relative indentation in a selected CSV mapping.
fn source_excerpt(raw: &str) -> String {
    let margin = raw
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start_matches([' ', '\t']).len())
        .min()
        .unwrap_or(0);
    raw.lines()
        .map(|line| {
            let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
            &line[indent.min(margin)..]
        })
        .collect::<Vec<_>>()
        .join("\n")
}

impl Grid {
    /// Preserve the complete parameter cell for every converted row. Measure while
    /// preparing the grid, using the font and zoom the window will draw.
    pub fn min_width_rem(
        &self,
        metrics: hbs_ui::metrics::UiMetrics,
        fonts: std::sync::Arc<gpui::TextSystem>,
    ) -> f32 {
        if self.refused {
            return 55.;
        }
        let text = gpui::WindowTextSystem::new(fonts);
        let font = gpui::font(hbs_ui::metrics::CODE_FONT_FAMILY);
        let width = self
            .rows
            .iter()
            .map(|row| {
                let params = &row.cells[4];
                let run = gpui::TextRun {
                    len: params.len(),
                    font: font.clone(),
                    ..Default::default()
                };
                f32::from(
                    text.layout_line(params, gpui::px(metrics.content_font_size()), &[run], None)
                        .width,
                )
            })
            .fold(0., f32::max);
        // The seven fixed columns occupy 42.5 rem. The table insets each cell
        // by the regular padding on both sides and draws a one-DIP separator.
        42.5 + ((width.ceil() + metrics.padding() * 2. + metrics.line() * 2.)
            / metrics.rem_pixels(1.))
        .max(13.)
    }

    pub fn columns(&self, lang: UiLanguage) -> Result<TableColumns, TableError> {
        use ColumnWidth::{Flex, Rem};
        let fields: &[(&str, ColumnWidth)] = if self.refused {
            &[
                (lang.label("Line", "줄"), Rem(3.)),
                (lang.label("Reason", "이유"), Rem(12.)),
                (lang.label("Detail", "세부"), Rem(18.)),
                (lang.label("Original", "원문"), Flex),
            ]
        } else {
            &[
                ("#", Rem(3.)),
                ("TC#", Rem(3.)),
                ("Sequence", Rem(5.5)),
                ("Command", Rem(7.)),
                ("Params", Flex),
                ("WindowTime (ms)", Rem(10.)),
                ("Description", Rem(8.)),
                (".hbt", Rem(6.)),
            ]
        };
        TableColumns::new(
            fields
                .iter()
                .map(|(name, width)| TableColumn {
                    id: (*name).into(),
                    title: (*name).into(),
                    width: width.clone(),
                })
                .collect(),
        )
    }
    pub fn converted(output: &str, doc: &TextDocument, lang: UiLanguage) -> Self {
        let script = hbs_script::parse(doc);
        let mut sources = Vec::new();
        for test in &script.nodes {
            let NodeKind::Test(tc) = &test.kind else {
                continue;
            };
            for step in &test.children {
                let NodeKind::Step(Some(seq)) = &step.kind else {
                    continue;
                };
                for node in &step.children {
                    let statement = if matches!(node.kind, NodeKind::Within(_)) {
                        node.children.first()
                    } else {
                        Some(node)
                    };
                    sources.push((
                        &tc.value,
                        &seq.value,
                        doc.line(node.line),
                        statement.and_then(|n| doc.line(n.line)),
                    ));
                }
            }
        }
        let mut previous = None;
        let mut alternate = false;
        let mut slots = std::collections::HashSet::new();
        let mut rows = Vec::new();
        for (i, raw) in output.lines().skip(1).enumerate() {
            let mut cells = display_cells(raw);
            let slot = (cells.first().cloned(), cells.get(1).cloned());
            if previous.as_ref().is_some_and(|p| p != &slot) {
                alternate = !alternate;
            }
            slots.insert(slot.clone());
            previous = Some(slot);
            let source = sources.get(i).and_then(|(tc, seq, first, last)| {
                (cells.first()?.as_str() == tc.as_str() && cells.get(1)?.as_str() == seq.as_str())
                    .then(|| first.zip(*last))
                    .flatten()
            });
            let unknown = lang.label("Unknown", "알 수 없음");
            let span = source.map(|(first, last)| {
                if first.number == last.number {
                    first.number.to_string()
                } else {
                    format!("{}–{}", first.number, last.number)
                }
            });
            let range = span.as_deref().unwrap_or(unknown);
            let hbt = if source.is_some_and(|(first, last)| first.number != last.number) {
                hbs_ui::ui_format!(lang, "lines {range}", "{range}줄")
            } else {
                hbs_ui::ui_format!(lang, "line {range}", "{range}줄")
            };
            let mapping = hbs_ui::ui_format!(
                lang,
                "TC {} · Sequence {}",
                "TC {} · Sequence {}",
                cells[0],
                cells[1]
            );
            cells.insert(0, (i + 2).to_string().into());
            cells.push(hbt.into());
            rows.push(Row {
                cells,
                raw: raw.into(),
                mapping: mapping.into(),
                source: source
                    .and_then(|(first, last)| {
                        doc.as_str().get(first.content.start..last.content.end)
                    })
                    .map(source_excerpt)
                    .unwrap_or_else(|| unknown.to_owned())
                    .into(),
                line: source.map(|(_, l)| l.number),
                alternate,
            });
        }
        Self {
            rows,
            refused: false,
            count: slots.len(),
        }
    }
    pub fn refusals(errors: &[Refusal], lang: UiLanguage) -> Self {
        let language = crate::model_language(lang);
        let rows = errors
            .iter()
            .map(|error| {
                let reason = match error.reason {
                    Reason::Syntax => lang.label("Invalid syntax", "형식 오류"),
                    Reason::Params => lang.label("Invalid parameters", "매개변수 오류"),
                    Reason::Unresolved => {
                        hbs_schema::language::StatusWord::Unresolved.text(language)
                    }
                    Reason::Conflict => lang.label("Conflicting mappings", "대응 충돌"),
                    Reason::Structure => {
                        lang.label("Unrepresentable structure", "표현할 수 없는 구조")
                    }
                    Reason::Timing => {
                        lang.label("Different observation interval", "관측 시각 불일치")
                    }
                    Reason::Limit => lang.label("Document limit", "문서 한도"),
                    Reason::Declaration => lang.label("Invalid pack declaration", "팩 선언 오류"),
                };
                let detail = error
                    .translated
                    .as_ref()
                    .filter(|(l, _)| *l == language)
                    .map_or(&error.detail, |(_, s)| s);
                Row {
                    cells: vec![
                        error.line.to_string().into(),
                        reason.into(),
                        detail.clone().into(),
                        error
                            .original
                            .trim_start_matches([' ', '\t'])
                            .to_owned()
                            .into(),
                    ],
                    mapping: hbs_ui::ui_format!(lang, ".hbt line {}", ".hbt {}줄", error.line)
                        .into(),
                    raw: error.label(language).into(),
                    source: error.original.clone().into(),
                    line: Some(error.line),
                    alternate: false,
                }
            })
            .collect();
        Self {
            rows,
            refused: true,
            count: errors
                .iter()
                .map(|e| e.line)
                .collect::<std::collections::HashSet<_>>()
                .len(),
        }
    }
}

// Only canonical, single-record strings already emitted by the converter reach this function.
fn display_cells(raw: &str) -> Vec<SharedString> {
    let mut cells = Vec::with_capacity(7);
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.next_if_eq(&'"').is_some() => field.push('"'),
            '"' => quoted = !quoted,
            ',' if !quoted => cells.push(std::mem::take(&mut field).into()),
            _ => field.push(ch),
        }
    }
    cells.push(field.into());
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoded_fields_slot_bands_and_details_follow_the_source() {
        let doc = TextDocument::parse(
            b"test 1\n  step 1\n    wait 2 ms\n    wait 3 ms\n  step 5\n    wait 7 ms\n",
        )
        .unwrap();
        let csv = "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Wait,waitTime=2,0,\"say \"\"ok\"\", now\"\n1,1,Wait,waitTime=3,0,\n1,5,Wait,waitTime=7,0,\n";
        let grid = Grid::converted(csv, &doc, UiLanguage::English);
        assert_eq!(grid.rows[0].cells[6].as_str(), "say \"ok\", now");
        assert_eq!(
            grid.rows
                .iter()
                .map(|r| (r.alternate, r.line))
                .collect::<Vec<_>>(),
            [(false, Some(3)), (false, Some(4)), (true, Some(6))]
        );
        assert_eq!(grid.rows[2].source.as_str(), "wait 7 ms");
        assert_eq!(grid.rows[1].raw.as_str(), "1,1,Wait,waitTime=3,0,");
        assert_eq!(
            grid.columns(UiLanguage::English)
                .unwrap()
                .as_slice()
                .iter()
                .map(|c| c.title.as_str())
                .collect::<Vec<_>>(),
            [
                "#",
                "TC#",
                "Sequence",
                "Command",
                "Params",
                "WindowTime (ms)",
                "Description",
                ".hbt"
            ]
        );
    }

    #[test]
    fn a_windowed_record_keeps_the_slot_and_both_source_lines() {
        let doc = TextDocument::parse(
            b"test 3\n  step 7\n    within 1 s\n      expect meter.value == 2\n",
        )
        .unwrap();
        let csv =
            "TC#,Sequence,Command,Params,WindowTime,Description\n3,7,Check,expected=2,1000,\n";
        let grid = Grid::converted(csv, &doc, UiLanguage::English);
        let row = &grid.rows[0];
        assert_eq!(row.cells[7].as_str(), "lines 3–4");
        assert_eq!(row.source.as_str(), "within 1 s\n  expect meter.value == 2");
        assert_eq!(row.mapping.as_str(), "TC 3 · Sequence 7");
    }

    #[test]
    fn refusal_keeps_the_source_and_uses_the_translated_detail() {
        let error = Refusal {
            line: 7,
            original: "  ask ready".into(),
            reason: Reason::Structure,
            detail: "No CSV description cell for this comment".into(),
            translated: Some((hbs_schema::language::Language::Korean, "작업자 입력".into())),
        };
        let grid = Grid::refusals(std::slice::from_ref(&error), UiLanguage::English);
        assert_eq!(grid.rows[0].cells[2].as_str(), error.detail);
        let grid = Grid::refusals(&[error], UiLanguage::Korean);
        assert!(grid.refused);
        assert_eq!(grid.rows[0].source.as_str(), "  ask ready");
        assert_eq!(
            grid.rows[0]
                .cells
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>(),
            ["7", "표현할 수 없는 구조", "작업자 입력", "ask ready"]
        );
        assert_eq!(grid.rows[0].line, Some(7));
    }
}
