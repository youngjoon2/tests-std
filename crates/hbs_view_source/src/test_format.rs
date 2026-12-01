//! Read-only test source and converted documents. No editor or save command
//! is installed on this view.
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render,
    SharedString, Subscription, Task, Window,
};
use gpui::{div, prelude::*};
use hbs_ui::{
    UiAppearance,
    tree::{Tree, TreeEvent, TreeRow, TreeSource},
};
use hbs_workspace::{
    DocumentEvent, DocumentId, Documents, Registries, RegistryEvent, RegistryState,
    scenario_file::{Format, convert},
};
use std::{rc::Rc, sync::Arc};

enum Preview {
    Text(Lines),
    Grid(crate::csv_grid::Grid, f32),
}

struct Lines {
    rows: Vec<SharedString>,
    numbered: bool,
    /// The 1-based line of the source each row is about, for a refusal row; Enter on it goes
    /// there (FR-UXA-57).
    targets: Vec<Option<usize>>,
}

/// What the view asks of its owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestFormatEvent {
    /// Show the source of the document at this 1-based line: a refusal row was activated.
    GoToLine(usize),
}
impl TreeSource for Lines {
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn row(&self, i: usize) -> Option<TreeRow> {
        let text = self.rows.get(i)?.clone();
        let num: SharedString = (i + 1).to_string().into();
        Some(TreeRow {
            id: num.clone(),
            depth: 0,
            label: if self.numbered { num } else { text.clone() },
            detail: self.numbered.then_some(text),
            icon: None,
            expanded: None,
        })
    }
    fn position(&self, id: &str) -> Option<usize> {
        let i = id.parse::<usize>().ok()?.checked_sub(1)?;
        (i < self.len()).then_some(i)
    }
    fn parent(&self, _: usize) -> Option<usize> {
        None
    }
}
type CsvExport = Rc<dyn Fn(&mut Window, &mut App)>;

pub struct TestFormatView {
    tree: Entity<Tree>,
    grid: Option<(
        Rc<crate::csv_grid::Grid>,
        Entity<hbs_ui::table::Table>,
        Subscription,
    )>,
    /// The source lines of the rows shown (`Lines::targets`).
    targets: Rc<Vec<Option<usize>>>,
    documents: Entity<Documents>,
    registries: Option<Entity<Registries>>,
    appearance: Entity<UiAppearance>,
    id: DocumentId,
    source: Format,
    raw: bool,
    pending: bool,
    export_focus: FocusHandle,
    export: Option<CsvExport>,
    task: Option<Task<()>>,
    _watch: Vec<Subscription>,
    /// The chosen CSV row's details: at most 35 % of the view, longer ones scroll with the kit's
    /// vertical bar (BB3-UI F1, `ux.md` 4).
    details_scroll: gpui::ScrollHandle,
    details_bar: hbs_ui::scrollbar::Scrollbar,
}
impl TestFormatView {
    pub fn new(
        id: DocumentId,
        source: Format,
        raw: bool,
        documents: Entity<Documents>,
        registries: Option<Entity<Registries>>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        let lang = appearance.read(cx).snapshot().language;
        let tree = cx.new(|cx| {
            Tree::new(
                lang.label("Empty document", "빈 문서"),
                appearance.clone(),
                0,
                cx,
            )
        });
        let mut watch = vec![
            cx.subscribe(&tree, |s: &mut Self, _, e: &TreeEvent, cx| {
                if let TreeEvent::Activated { id } = e
                    && let Some(line) = id
                        .parse::<usize>()
                        .ok()
                        .and_then(|row| s.targets.get(row.checked_sub(1)?).copied().flatten())
                {
                    cx.emit(TestFormatEvent::GoToLine(line));
                }
            }),
            cx.subscribe(&documents, move |s: &mut Self, _, e: &DocumentEvent, cx| {
                if matches!(e,DocumentEvent::Changed{id:d,..} if *d==id) {
                    s.invalidate(cx)
                }
            }),
            cx.observe(&appearance, |s, _, cx| s.invalidate(cx)),
        ];
        if let Some(r) = &registries {
            watch.push(cx.subscribe(r, |s, _, _: &RegistryEvent, cx| s.invalidate(cx)))
        }
        let details_scroll = gpui::ScrollHandle::new();
        let mut s = Self {
            grid: None,
            tree,
            targets: Rc::new(Vec::new()),
            documents,
            registries,
            appearance,
            id,
            source,
            raw,
            pending: true,
            export_focus: hbs_ui::focus_handle(1, cx),
            export: None,
            task: None,
            _watch: watch,
            details_bar: hbs_ui::scrollbar::Scrollbar::new(
                hbs_ui::scrollbar::ScrollAxis::Vertical,
                details_scroll.clone(),
            ),
            details_scroll,
        };
        s.invalidate(cx);
        s
    }
    #[cfg(feature = "fixtures")]
    pub fn painted_lines(&self, cx: &App) -> Vec<hbs_ui::tree::TreeRowFrame> {
        self.tree.read(cx).frame().rows
    }
    /// Last painted CSV grid, including the display cells of each visible row.
    #[cfg(feature = "fixtures")]
    pub fn csv_frame(
        &self,
        cx: &App,
    ) -> Option<(hbs_ui::table::TableFrame, Vec<Vec<SharedString>>)> {
        let (grid, table, _) = self.grid.as_ref()?;
        let frame = table.read(cx).frame();
        let cells = frame
            .rows
            .iter()
            .map(|(index, _)| grid.rows[*index].cells.clone())
            .collect();
        Some((frame, cells))
    }
    /// The details' bar as last painted (BB3-UI F1): `None` while no row is chosen or its
    /// details fit.
    #[cfg(feature = "fixtures")]
    pub fn details_scrollbar(&self) -> Option<hbs_ui::scrollbar::ScrollbarFrame> {
        self.details_bar.frame()
    }
    /// The tree of the lines, for tests that activate a row as the kit does.
    #[cfg(feature = "fixtures")]
    pub fn tree(&self) -> Entity<Tree> {
        self.tree.clone()
    }
    fn invalidate(&mut self, cx: &mut Context<Self>) {
        self.grid = None;
        self.task.take();
        self.pending = true;
        let lang = self.appearance.read(cx).snapshot().language;
        self.targets = Rc::new(Vec::new());
        self.tree.update(cx, |t, cx| {
            t.set_empty_label(lang.label("Empty document", "빈 문서"), cx);
            t.set_source(
                Rc::new(Lines {
                    rows: vec![lang.label("Loading", "읽는 중").into()],
                    numbered: false,
                    targets: Vec::new(),
                }),
                cx,
            )
        });
        cx.notify();
    }
    /// Installs the same export action the File menu invokes for this document.
    pub fn bind_csv_export(
        &mut self,
        export: impl Fn(&mut Window, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.export = Some(Rc::new(export));
        cx.notify();
    }
    fn show_grid(
        &mut self,
        grid: crate::csv_grid::Grid,
        min_table_width: f32,
        cx: &mut Context<Self>,
    ) {
        use hbs_ui::table::{Table, TableEvent};
        let lang = self.appearance.read(cx).snapshot().language;
        let cols = match grid.columns(lang) {
            Ok(cols) => cols,
            Err(e) => {
                self.tree.update(cx, |t, cx| {
                    t.set_source(
                        Rc::new(Lines {
                            rows: vec![e.message_in(lang).into()],
                            targets: vec![],
                            numbered: false,
                        }),
                        cx,
                    )
                });
                return;
            }
        };
        let grid = Rc::new(grid);
        let data = grid.clone();
        let slots = grid.clone();
        let look = self.appearance.clone();
        let focus = self.tree.focus_handle(cx);
        let table = cx.new(|cx| {
            Table::with_focus(
                cols,
                data.rows.len(),
                lang.label("Empty document", "빈 문서"),
                look.clone(),
                focus,
                move |i, j, style, _, _| {
                    let Some(text) = data.rows.get(i).and_then(|row| row.cells.get(j)) else {
                        return div().into_any_element();
                    };
                    use hbs_ui::theme::Token;
                    let (code, right, small, ink) = match (data.refused, j) {
                        (true, 0) | (false, 0) => (false, true, true, Token::TextMuted),
                        (true, 1) => (false, false, false, Token::Error),
                        (true, 3) => (true, false, false, Token::TextMuted),
                        (true, _) => (false, false, false, Token::Text),
                        (false, 1 | 2 | 5) => (true, true, false, Token::SyntaxNumber),
                        (false, 3) => (true, false, false, Token::SyntaxKeyword),
                        (false, 7) => (false, false, true, Token::TextMuted),
                        (false, _) => (true, false, false, Token::Text),
                    };
                    let full = if data.refused && j == 3 {
                        data.rows[i].source.clone()
                    } else {
                        text.clone()
                    };
                    let appearance = look.clone();
                    div()
                        .id(("csv-cell", j))
                        .debug_selector(move || format!("csv-cell-{i}-{j}"))
                        .w_full()
                        .min_w_0()
                        .truncate()
                        .when(code, |d| {
                            d.font_family(hbs_ui::metrics::CODE_FONT_FAMILY)
                                .text_size(gpui::px(style.metrics.content_font_size()))
                        })
                        .when(right, |d| d.text_right())
                        .when(small, |d| {
                            d.text_size(gpui::px(style.metrics.secondary_size()))
                        })
                        .text_color(style.theme.color(ink))
                        .tooltip(move |_, cx| {
                            cx.new(|cx| hbs_ui::Tooltip::new(full.clone(), appearance.clone(), cx))
                                .into()
                        })
                        .child(text.clone())
                        .into_any_element()
                },
                cx,
            )
            .with_min_width_rem(min_table_width)
            .with_header_style(hbs_ui::table::TableHeaderStyle::Data)
            .with_right_aligned_header(0)
            .with_row_background(move |i| {
                if slots.rows[i].alternate {
                    hbs_ui::theme::Token::PanelBackground
                } else {
                    hbs_ui::theme::Token::EditorBackground
                }
            })
        });
        let subscription = cx.subscribe(&table, move |view, _, event, cx| {
            if let TableEvent::Activated { row } = event
                && let Some((grid, _, _)) = &view.grid
                && grid.refused
                && let Some(line) = grid.rows.get(*row).and_then(|r| r.line)
            {
                cx.emit(TestFormatEvent::GoToLine(line));
            }
            cx.notify();
        });
        if !grid.rows.is_empty() {
            let _ = table.update(cx, |t, cx| t.select(0, cx));
        }
        self.grid = Some((grid, table, subscription));
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        let Some(doc) = self.documents.read(cx).snapshot(self.id) else {
            return;
        };
        let ready = self
            .registries
            .as_ref()
            .and_then(|r| match &*r.read(cx).state() {
                RegistryState::Ready(r) => Some(r.snapshot().clone()),
                _ => None,
            });
        let raw = self.raw;
        let source = self.source;
        let metrics = self.appearance.read(cx).snapshot().metrics;
        let fonts = cx.text_system().clone();
        let work = cx.background_spawn(async move {
            let preview = |grid: crate::csv_grid::Grid| {
                let width = grid.min_width_rem(metrics, fonts.clone());
                Preview::Grid(grid, width)
            };
            let text = if raw {
                std::borrow::Cow::Borrowed(doc.text.as_str())
            } else if let Some(r) = ready {
                if source == Format::Hbt {
                    // The converter's rows, cells and source lines (package FU3-PLAN).
                    return match Format::csv_table(&doc.text, &r.registry) {
                        Ok(table) => {
                            preview(crate::csv_grid::Grid::converted(&table, &doc.text, lang))
                        }
                        Err(err) => preview(crate::csv_grid::Grid::refusals(&err, lang)),
                    };
                }
                match convert(&doc.text, source, &r.registry) {
                    Ok(s) => std::borrow::Cow::Owned(s),
                    Err(err) => {
                        return Preview::Text(Lines {
                            numbered: false,
                            rows: err
                                .iter()
                                .map(|e| e.label(super::model_language(lang)).into())
                                .collect::<Vec<SharedString>>(),
                            targets: err.iter().map(|e| Some(e.line)).collect(),
                        });
                    }
                }
            } else {
                return Preview::Text(Lines {
                    numbered: false,
                    rows: vec![
                        lang.label(
                            "Unavailable (registry not ready)",
                            "쓸 수 없음(레지스트리 준비 중)",
                        )
                        .into(),
                    ],
                    targets: Vec::new(),
                });
            };
            let rows = text
                .split_inclusive('\n')
                .map(|line| {
                    let (content, ending) = if let Some(s) = line.strip_suffix("\r\n") {
                        (s, "CRLF")
                    } else if let Some(s) = line.strip_suffix('\n') {
                        (s, "LF")
                    } else {
                        (line, "")
                    };
                    if raw && !ending.is_empty() {
                        SharedString::from(format!("{content}  ⟨{ending}⟩"))
                    } else {
                        SharedString::from(Arc::<str>::from(content))
                    }
                })
                .collect();
            Preview::Text(Lines {
                rows,
                numbered: true,
                targets: Vec::new(),
            })
        });
        self.task = Some(cx.spawn(async move |this, cx| {
            let lines = work.await;
            let _ = this.update(cx, |s, cx| {
                match lines {
                    Preview::Text(lines) => {
                        s.targets = Rc::new(lines.targets.clone());
                        s.tree.update(cx, |t, cx| t.set_source(Rc::new(lines), cx));
                    }
                    Preview::Grid(grid, width) => s.show_grid(grid, width, cx),
                }
                cx.notify();
            });
        }));
    }
}
impl EventEmitter<TestFormatEvent> for TestFormatView {}
impl Focusable for TestFormatView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.tree.focus_handle(cx)
    }
}
impl Render for TestFormatView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Hidden formats do not parse on every keystroke. A visible frame requests
        // the current snapshot after layout; the conversion runs on the background executor.
        if std::mem::take(&mut self.pending) {
            let weak = cx.weak_entity();
            cx.defer(move |cx| {
                let _ = weak.update(cx, |view, cx| view.refresh(cx));
            });
        }
        let style = self.appearance.read(cx).snapshot();
        let lang = style.language;
        let root = div().size_full().min_h_0().flex().flex_col();
        let Some((grid, table, _)) = &self.grid else {
            return root.child(div().flex_1().min_h_0().child(self.tree.clone()));
        };
        let file = self
            .documents
            .read(cx)
            .snapshot(self.id)
            .and_then(|d| d.path.file_name().map(|n| n.to_string_lossy().into_owned()));
        let file = file
            .as_deref()
            .unwrap_or(lang.label("Unknown file", "파일 알 수 없음"));
        let gap = gpui::px(style.metrics.padding());
        let badge = if grid.refused {
            hbs_schema::language::StatusWord::CannotConvert.label_with(lang.labels())
        } else {
            lang.label("Read-only", "읽기 전용")
        };
        let title = if grid.refused {
            hbs_ui::ui_format!(
                lang,
                "{} lines of {file} have no CSV form",
                "{file}의 {}줄을 CSV로 변환할 수 없음",
                grid.count
            )
        } else {
            hbs_ui::ui_format!(lang, "CSV form of {file}", "{file}의 CSV 형식")
        };
        let note = if grid.refused {
            lang.label(
                "A CSV file is made only when every line converts",
                "모든 줄을 변환할 수 있을 때만 CSV 파일을 만듭니다",
            )
            .to_owned()
        } else {
            hbs_ui::ui_format!(
                lang,
                "{} rows · {} slots · edit in .hbt",
                "{}행 · 슬롯 {}개 · .hbt에서 편집",
                grid.rows.len(),
                grid.count
            )
        };
        let export = self.export.clone();
        let strip = div()
            .flex()
            .when(grid.refused, |d| d.flex_wrap())
            .items_center()
            .gap(gap)
            .px(gap)
            .py(gpui::px(style.metrics.space()))
            .child(
                div()
                    .debug_selector(move || format!("format-badge-{badge}"))
                    .flex()
                    .items_center()
                    .gap(gpui::px(style.metrics.space()))
                    .border_1()
                    .border_color(style.theme.color(if grid.refused {
                        hbs_ui::theme::Token::ErrorBorder
                    } else {
                        hbs_ui::theme::Token::Border
                    }))
                    .when(grid.refused, |d| {
                        d.child(hbs_ui::icons::Icon::Error.draw(
                            style.theme,
                            hbs_ui::theme::Token::Error,
                            style.metrics,
                        ))
                    })
                    .px(gap)
                    .child(badge),
            )
            .child(hbs_ui::painted_text(title))
            .child(
                div()
                    .debug_selector(|| "format-note".into())
                    .min_w_0()
                    .flex_1()
                    // The refusal's note stands at the strip's right end (견본 6판 `csvRefusals`);
                    // the conversion's counts follow its title.
                    .when(grid.refused, |d| {
                        d.flex_basis(gpui::px(style.metrics.rem_pixels(12.)))
                            .flex()
                            .justify_end()
                    })
                    .text_size(gpui::px(style.metrics.secondary_size()))
                    .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                    .child(hbs_ui::painted_text(note)),
            )
            .when(!grid.refused, |d| {
                d.child(
                    hbs_ui::Button::new(
                        "format-export-csv",
                        lang.label("Export as CSV…", "CSV로 내보내기…"),
                        &self.export_focus,
                        self.appearance.clone(),
                    )
                    .disabled(export.is_none())
                    .unavailable(export.is_none().then(|| {
                        lang.label(
                            "Unavailable (export action not connected)",
                            "쓸 수 없음(내보내기 명령이 연결되지 않음)",
                        )
                        .into()
                    }))
                    .on_activate(move |w, cx| {
                        if let Some(export) = &export {
                            export(w, cx)
                        }
                    }),
                )
            });
        let body = root
            .child(strip)
            .child(div().flex_1().min_h_0().child(table.clone()));
        let row = table.read(cx).selected().and_then(|i| grid.rows.get(i));
        if grid.refused {
            self.details_bar.clear();
            return body
                .when_some(row, |body, row| {
                    body.child(
                        div()
                            .px(gap)
                            .py(style.metrics.scaled_px(6.))
                            .min_w_0()
                            .text_size(gpui::px(style.metrics.secondary_size()))
                            .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                            .child(hbs_ui::painted_text(row.cells[2].clone()))
                            .child(style.code_box(row.source.clone())),
                    )
                })
                .child(
                    div()
                        .p(gap)
                        .text_size(gpui::px(style.metrics.secondary_size()))
                        .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                        .child(lang.label(
                            "Double-click a row or press Enter to go to that line in .hbt.",
                            "행을 두 번 누르거나 Enter를 누르면 .hbt의 해당 줄로 이동합니다.",
                        )),
                );
        }
        if row.is_none() {
            self.details_bar.clear();
        }
        // Details taller than their 35 % scroll with the kit's bar (BB3-UI F1, `ux.md` 4).
        let details_bar = self.details_bar.element(style);
        body.when_some(row, |d, row| {
            d.child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .max_h(gpui::relative(0.35))
                    .child(
                        style
                            .section(lang.label("Details", "상세"))
                            .id("csv-details")
                            .debug_selector(|| "csv-details".into())
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.details_scroll)
                            .relative()
                            .child(
                                div()
                                    .absolute()
                                    .right(style.metrics.scaled_px(10.))
                                    .top(style.metrics.scaled_px(4.))
                                    .max_w(gpui::relative(0.65))
                                    .child(
                                        hbs_ui::TruncatedLabel::new(
                                            "csv-slot",
                                            hbs_ui::ui_format!(
                                                lang,
                                                "Slot {}",
                                                "슬롯 {}",
                                                row.mapping
                                            ),
                                            self.appearance.clone(),
                                        )
                                        .secondary(),
                                    ),
                            )
                            .child(style.section_row_with_label_width(
                                hbs_ui::ui_format!(lang, "CSV row {}", "CSV {}행", row.cells[0]),
                                style.code_box(row.raw.clone()),
                                gpui::px(90.),
                            ))
                            .child(style.section_row_with_label_width(
                                row.cells[7].clone(),
                                style.code_box(row.source.clone()),
                                gpui::px(90.),
                            )),
                    )
                    .child(details_bar),
            )
        })
    }
}

#[cfg(test)]
#[cfg(feature = "fixtures")]
#[path = "../tests/part2/csv_grid.rs"]
mod grid_tests;
