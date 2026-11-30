//! Table data projected only from the converter's rows or its complete refusal list. The cells,
//! the source lines of a row and the reason words are the converter's values
//! (`hbs_plan::scenario_csv`, package FU3-PLAN): the view does not read the CSV text back, walk
//! the source in the converter's order or keep a table of the reasons.
use gpui::SharedString;
use hbs_text::TextDocument;
use hbs_ui::{
    UiLanguage,
    table::{ColumnWidth, TableColumn, TableColumns, TableError},
};
use hbs_workspace::scenario_file::Refusal;

/// One row of the converter's CSV table (`Format::csv_table`), as the view takes it.
pub(super) struct Converted<'a> {
    /// The row's line in the CSV text.
    pub line: usize,
    /// The row as the CSV text writes it.
    pub record: &'a str,
    /// The six cells before CSV quoting.
    pub cells: &'a [String; 6],
    /// The 1-based HBT lines of the row's slot and of the row.
    pub source: (usize, usize),
}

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
    /// The rows of the converter's table, in its order: each row's cells, its line in the CSV
    /// text and its source lines are the converter's; the view adds the band of the slot and
    /// the source's words.
    pub fn converted<'a>(
        converted: impl IntoIterator<Item = Converted<'a>>,
        doc: &TextDocument,
        lang: UiLanguage,
    ) -> Self {
        let mut previous = None;
        let mut alternate = false;
        let mut slots = std::collections::HashSet::new();
        let mut rows = Vec::new();
        let unknown = lang.label("Unknown", "알 수 없음");
        for row in converted {
            let [tc, sequence, ..] = row.cells;
            let slot = (tc.as_str(), sequence.as_str());
            if previous.is_some_and(|p| p != slot) {
                alternate = !alternate;
            }
            slots.insert(slot);
            previous = Some(slot);
            let (first, last) = row.source;
            let lines = doc
                .lines()
                .get(first.wrapping_sub(1))
                .zip(doc.lines().get(last.wrapping_sub(1)));
            let hbt = match lines {
                Some(_) if first == last => hbs_ui::ui_format!(lang, "line {first}", "{first}줄"),
                Some(_) => hbs_ui::ui_format!(lang, "lines {first}–{last}", "{first}–{last}줄"),
                None => hbs_ui::ui_format!(lang, "line {unknown}", "{unknown}줄"),
            };
            let mapping = hbs_ui::ui_format!(
                lang,
                "TC {tc} · Sequence {sequence}",
                "TC {tc} · Sequence {sequence}"
            );
            let mut cells: Vec<SharedString> = Vec::with_capacity(8);
            cells.push(row.line.to_string().into());
            cells.extend(
                row.cells
                    .iter()
                    .map(|cell| SharedString::from(cell.clone())),
            );
            cells.push(hbt.into());
            rows.push(Row {
                cells,
                raw: row.record.to_owned().into(),
                mapping: mapping.into(),
                source: lines
                    .and_then(|(first, last)| {
                        doc.as_str().get(first.content.start..last.content.end)
                    })
                    .map(source_excerpt)
                    .unwrap_or_else(|| unknown.to_owned())
                    .into(),
                line: lines.map(|_| last),
                alternate,
            });
        }
        Self {
            count: slots.len(),
            rows,
            refused: false,
        }
    }
    pub fn refusals(errors: &[Refusal], lang: UiLanguage) -> Self {
        let language = crate::model_language(lang);
        let rows = errors
            .iter()
            .map(|error| Row {
                cells: vec![
                    error.line.to_string().into(),
                    error.reason.label(language).into(),
                    error.detail_in(language).to_owned().into(),
                    error
                        .original
                        .trim_start_matches([' ', '\t'])
                        .to_owned()
                        .into(),
                ],
                mapping: hbs_ui::ui_format!(lang, ".hbt line {}", ".hbt {}줄", error.line).into(),
                raw: error.label(language).into(),
                source: error.original.clone().into(),
                line: Some(error.line),
                alternate: false,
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Catches a view that reads the cells back out of the record (CSV unquoting of its own):
    /// the cells and the record are the converter's two values, drawn as given.
    #[test]
    fn the_cells_are_the_converter_s_and_not_the_record_read_back() {
        let doc = TextDocument::parse(b"test 1\n  step 1\n    wait 2 ms\n").unwrap();
        let cells = ["1", "1", "Wait", "waitTime=2", "0", "say \"ok\", now"].map(String::from);
        let grid = Grid::converted(
            [Converted {
                line: 2,
                record: "the record as written",
                cells: &cells,
                source: (3, 3),
            }],
            &doc,
            UiLanguage::English,
        );
        assert_eq!(grid.rows[0].cells[6].as_str(), "say \"ok\", now");
        assert_eq!(grid.rows[0].raw.as_str(), "the record as written");
        assert_eq!(grid.rows[0].source.as_str(), "wait 2 ms");
    }
}
