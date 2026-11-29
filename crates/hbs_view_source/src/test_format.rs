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
    Grid(crate::csv_grid::Grid),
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
    task: Option<Task<()>>,
    _watch: Vec<Subscription>,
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
            task: None,
            _watch: watch,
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
    fn show_grid(&mut self, grid: crate::csv_grid::Grid, cx: &mut Context<Self>) {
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
        let look = self.appearance.clone();
        let table = cx.new(|cx| {
            Table::new(
                cols,
                data.rows.len(),
                lang.label("Empty document", "빈 문서"),
                look.clone(),
                0,
                move |i, j, style, _, _| {
                    let Some(row) = data.rows.get(i) else {
                        return div().into_any_element();
                    };
                    let Some(text) = row.cells.get(j) else {
                        return div().into_any_element();
                    };
                    div()
                        .flex()
                        .min_w_0()
                        .w_full()
                        .when(row.alternate, |d| {
                            d.bg(style.theme.color(hbs_ui::theme::Token::PanelBackground))
                        })
                        .child(hbs_ui::TruncatedLabel::new(
                            ("csv-cell", j),
                            text.clone(),
                            look.clone(),
                        ))
                        .into_any_element()
                },
                cx,
            )
        });
        let subscription = cx.subscribe(&table, |view, _, event, cx| {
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
        let work = cx.background_spawn(async move {
            let text = if raw {
                std::borrow::Cow::Borrowed(doc.text.as_str())
            } else if let Some(r) = ready {
                match convert(&doc.text, source, &r.registry) {
                    Ok(s) if source == Format::Hbt => {
                        return Preview::Grid(crate::csv_grid::Grid::converted(
                            &s, &doc.text, lang,
                        ));
                    }
                    Err(err) if source == Format::Hbt => {
                        return Preview::Grid(crate::csv_grid::Grid::refusals(&err, lang));
                    }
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
                    Preview::Grid(grid) => s.show_grid(grid, cx),
                }
                cx.notify();
            });
        }));
    }
}
impl EventEmitter<TestFormatEvent> for TestFormatView {}
impl Focusable for TestFormatView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.grid.as_ref().map_or_else(
            || self.tree.focus_handle(cx),
            |(_, t, _)| t.focus_handle(cx),
        )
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
        let badge = lang.label("Read-only", "읽기 전용");
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .debug_selector(move || format!("format-badge-{badge}"))
                    .child(badge),
            )
            .map(|root| {
                let Some((grid, table, _)) = &self.grid else {
                    return root.child(div().flex_1().min_h_0().child(self.tree.clone()));
                };
                let row = table.read(cx).selected().and_then(|i| grid.rows.get(i));
                root.when(grid.refused, |d| {
                    d.child(
                        hbs_schema::language::StatusWord::CannotConvert.label_with(lang.labels()),
                    )
                })
                .child(div().flex_1().min_h_0().child(table.clone()))
                .when_some(row, |d, row| {
                    d.child(
                        style
                            .section(lang.label("Details", "상세"))
                            .id("csv-details")
                            .flex()
                            .flex_col()
                            .max_h(gpui::relative(0.35))
                            .overflow_y_scroll()
                            .child(style.code_box(row.raw.clone()))
                            .when(!grid.refused, |d| {
                                d.child(style.code_box(row.source.clone()))
                            }),
                    )
                })
            })
    }
}

#[cfg(test)]
#[cfg(feature = "fixtures")]
mod grid_tests {
    use super::*;

    #[gpui::test]
    fn csv_headers_fit_at_ui14_and_details_follow_the_painted_selection(
        cx: &mut gpui::TestAppContext,
    ) {
        for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
            let doc = hbs_workspace::fixtures::snapshot_lf(
                "test 1\n  step 1\n    wait 2 ms\n    wait 5 ms\n",
            );
            let (view, w) = cx.add_window_view(|window, cx| {
                let look = cx.new(|cx| UiAppearance::defaults(window, cx));
                look.update(cx, |look, cx| {
                    let font = hbs_ui::metrics::FontSize::new(14).unwrap();
                    look.set_fonts(font, font, cx);
                    look.set_language(lang, cx);
                });
                let docs = cx.new(Documents::new);
                TestFormatView::new(doc.id, Format::Hbt, false, docs, None, look, cx)
            });
            let csv = "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Wait,waitTime=2,0,\n1,1,Wait,waitTime=5,0,\n";
            view.update(w, |v, cx| {
                v.show_grid(crate::csv_grid::Grid::converted(csv, &doc.text, lang), cx)
            });
            w.run_until_parked();
            w.update(|window, cx| window.draw(cx).clear(cx));
            let (frame, rows) = w.update(|_, cx| view.read(cx).csv_frame(cx).unwrap());
            assert_eq!(rows.len(), 2);
            assert_eq!(frame.columns.len(), 7);
            for (title, column) in [
                "TC#",
                "Sequence",
                "Command",
                "Params",
                "WindowTime",
                "Description",
                ".hbt",
            ]
            .into_iter()
            .zip(frame.columns)
            {
                let width = w.update(|window, _| {
                    window
                        .text_system()
                        .shape_line(
                            title.into(),
                            gpui::px(14.),
                            &[gpui::TextRun {
                                len: title.len(),
                                font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                                ..Default::default()
                            }],
                            None,
                        )
                        .width
                });
                assert!(
                    column.size.width >= width + gpui::px(7.),
                    "{title}: {column:?}, {width:?}"
                );
            }
            w.simulate_click(frame.rows[1].1.center(), gpui::Modifiers::none());
            w.run_until_parked();
            w.update(|window, cx| window.draw(cx).clear(cx));
            assert_eq!(
                w.update(|_, cx| view.read(cx).csv_frame(cx).unwrap().0.selected),
                Some(1)
            );
            assert!(w.debug_bounds("text:1,1,Wait,waitTime=5,0,").is_some());
            assert!(w.debug_bounds("text:    wait 5 ms").is_some());
            assert!(
                w.debug_bounds(lang.label("text:Details", "text:상세"))
                    .is_some()
            );
        }
    }
}
