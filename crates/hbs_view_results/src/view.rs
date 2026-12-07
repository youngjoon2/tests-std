use crate::{
    LinkState, RecordAction, ResultsEvent, ResultsFrame, ResultsServices, ResultsViewError,
    record::{self, HeaderFact, Item, Items, RowRef},
    words,
};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, Subscription,
    Window, canvas, div, prelude::*,
};
use hbs_runs::{EntryState, HistoryState, RunEntry, RunResults, Runs, RunsEvent};
use hbs_schema::language::LocalizedText;
use hbs_ui::{
    UiAppearance, focus_scope,
    icons::Icon,
    tree::{Tree, TreeEvent, TreeMarked, TreeMenuChosen, TreeMenuRequested, TreeSource},
};
use hbs_workspace::{DocumentEvent, DocumentId, Documents, NavLineEvent, NavRequestId, Navigator};
use std::{cell::RefCell, collections::HashMap, path::Path, rc::Rc, sync::Arc};

struct LineRequest {
    number: NavRequestId,
    row: Option<RowRef>,
    path: Arc<Path>,
}

#[derive(Default)]
struct Painted {
    count: Option<usize>,
    details: Arc<[hbs_ui::tree::TreeRowFrame]>,
    history: Arc<[hbs_ui::tree::TreeRowFrame]>,
    rows: Arc<[hbs_ui::tree::TreeRowFrame]>,
}
pub struct ResultsView {
    language: hbs_ui::UiLanguage,
    services: ResultsServices,
    appearance: Entity<UiAppearance>,
    history: Entity<Tree>,
    rows: Entity<Tree>,
    details: Entity<hbs_ui::list::VirtualList>,
    detail_items: Rc<RefCell<Arc<[HeaderFact]>>>,
    docked_tools: bool,
    export_menu: Entity<hbs_ui::menu::Menu>,
    history_rows: Rc<Items>,
    displayed_history: Option<Arc<[RunEntry]>>,
    rows_data: Rc<Items>,
    base: Option<Items>,
    cursor: Option<hbs_runs::debug::RecordedWalk>,
    moving: bool,
    /// The record walk is open (contract change UXR-C4, package UXR-W3K): a walk move of this
    /// view or `여기서 기록 걷기` opens it, the host or another record closes it.
    walk_open: bool,
    /// The number of the walk's moves and of its openings and closings ([`crate::WalkTarget`]).
    walk_moves: u64,
    /// What the host said of the walk's line in the document now, for the place of that number
    /// of moves: `옮겨짐`, `사라짐` or why it could not compare (`ux.md` 7.2 「따라온다」).
    walk_link: Option<(u64, LocalizedText)>,
    removal: Option<(gpui::SharedString, hbs_runs::SelectedRemoval)>,
    /// The confirmation of the marked records' deletion (FX-RES): its prompt and its records.
    removals: Option<(gpui::SharedString, Vec<hbs_runs::SelectedRemoval>)>,
    selecting_removal: bool,
    next_prompt: u64,
    /// A button's focus for each action, in [`RecordAction::ALL`]'s order.
    actions: [FocusHandle; RecordAction::ALL.len()],
    /// Only the failures of the record are shown (FX-RES).
    failures_only: bool,
    /// The record row the rows tree has selected, by its item: the start of the next and the
    /// previous failure (FX-RES).
    row_selected: Option<usize>,
    /// The entries of the history rows a person marked, by their number (FX-RES).
    marked: Arc<[usize]>,
    /// An export of a record under way (FX-RES).
    export: Option<export::Export>,
    /// Whether a system path window would leave the make-safe key without effect now.
    path_guard: Option<crate::PathGuard>,
    record: Option<Arc<RunResults>>,
    /// The test whose row is selected once the record shown next has its rows (package
    /// UXR-TEST, [`ResultsView::reveal`]).
    reveal_test: Option<(Arc<Path>, Arc<str>)>,
    wanted: Option<Arc<Path>>,
    cleared: bool,
    pending: Option<LineRequest>,
    aliases: Arc<HashMap<Arc<Path>, DocumentId>>,
    generation: u64,
    comparison: u64,
    history_generation: u64,
    frame: ResultsFrame,
    /// The message line in both languages; `frame.message` is its half of the window's
    /// language (review I9).
    message: Option<LocalizedText>,
    message_icon: Icon,
    painted: Rc<RefCell<Painted>>,
    /// The splitter after the history column and the width a person dragged it to, in DIP at
    /// the default UI size (package UXR-WORK); `None` keeps the first width.
    history_split: Entity<hbs_ui::split::Splitter>,
    history_width: Option<u32>,
    _subscriptions: Vec<Subscription>,
}
pub fn create_results(
    services: ResultsServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ResultsView> {
    let lang = appearance.read(cx).snapshot().language;
    cx.new(|cx| {
        let history = cx.new(|cx| {
            let mut tree = Tree::new(
                lang.label("No run history", "실행 이력 없음"),
                appearance.clone(),
                tab_index,
                cx,
            );
            // Several records can be marked to be deleted at once (FX-RES, judgment 97 4).
            tree.allow_marks(cx);
            // A history row's context menu (package UXR-TEST, `ux.md` 2.1.3).
            tree.allow_menu(cx);
            tree
        });
        let detail_items = Rc::new(RefCell::new(Arc::<[HeaderFact]>::default()));
        let display = detail_items.clone();
        let copy = detail_items.clone();
        let details = cx.new(|cx| {
            let look = appearance.clone();
            let mut list = hbs_ui::list::VirtualList::new(
                0,
                lang.label("No details", "상세 없음"),
                appearance.clone(),
                tab_index + 2 + RecordAction::ALL.len() as isize,
                move |i, style, _, _| {
                    let data = display.borrow();
                    let Some(item) = data.get(i) else {
                        return div().into_any_element();
                    };
                    let value = div()
                        .flex()
                        .items_center()
                        .min_w_0()
                        .gap(gpui::px(style.metrics.space()))
                        .when(
                            matches!(item.icon, Icon::Warning | Icon::Error | Icon::Success),
                            |d| {
                                d.child(item.icon.draw_status(
                                    style.theme,
                                    match item.icon {
                                        Icon::Error => hbs_ui::theme::Token::Error,
                                        Icon::Warning => hbs_ui::theme::Token::Warning,
                                        _ => hbs_ui::theme::Token::Icon,
                                    },
                                    style.metrics,
                                ))
                            },
                        )
                        .child(
                            hbs_ui::TruncatedLabel::new(
                                ("record-detail", i),
                                item.value.clone(),
                                look.clone(),
                            )
                            .with_tooltip(item.label.clone()),
                        );
                    // A line that is one phrase (who started the run) runs across the row; a
                    // fact has its key column (BB3-UI F9).
                    match &item.key {
                        Some(key) => style.section_row(key.clone(), value),
                        None => style.section_line(value),
                    }
                    .into_any_element()
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            list.set_copy_text(move |i, _| copy.borrow().get(i).map(|item| item.label.clone()));
            list
        });
        let rows = cx.new(|cx| {
            let mut tree = Tree::new(
                lang.label("No record selected", "고른 기록 없음"),
                appearance.clone(),
                tab_index + 1,
                cx,
            );
            // A record row's context menu: `여기서 기록 걷기` (package UXR-W3K, `ux.md` 7.2).
            tree.allow_menu(cx);
            tree
        });
        let export_menu = cx.new(|cx| {
            let entries = [
                ("Export JUnit XML", "JUnit XML로 내보내기"),
                ("Export CSV", "CSV로 내보내기"),
                ("Export line CSV", "줄 단위 CSV로 내보내기"),
            ]
            .map(|(en, ko)| hbs_ui::menu::MenuEntry::new(ko).with_english(Some(en.into())));
            let (title_en, title_ko) = ("Export", "내보내기");
            hbs_ui::menu::Menu::new(
                title_ko,
                entries.into(),
                appearance.clone(),
                tab_index + 2 + RecordAction::ExportJunit.slot() as isize,
                cx,
            )
            .with_english(title_en)
        });
        let subs = vec![
            cx.subscribe(
                &export_menu,
                |view: &mut ResultsView, _, selected: &hbs_ui::menu::MenuSelected, cx| {
                    let actions = [
                        RecordAction::ExportJunit,
                        RecordAction::ExportCsv,
                        RecordAction::ExportLines,
                    ];
                    if let Some(&action) = actions.get(selected.index)
                        && let Err(e) = view.perform(action, cx)
                    {
                        view.notice(|lang| e.text_in(lang), cx);
                    }
                },
            ),
            cx.observe(&appearance, |v: &mut ResultsView, appearance, cx| {
                let lang = appearance.read(cx).snapshot().language;
                if lang == v.language {
                    return;
                }
                v.language = lang;
                v.history.update(cx, |tree, cx| {
                    tree.set_empty_label(lang.label("No run history", "실행 이력 없음"), cx)
                });
                v.rows.update(cx, |tree, cx| {
                    tree.set_empty_label(lang.label("No record selected", "고른 기록 없음"), cx)
                });
                if let Some(history) = v.frame.history.clone() {
                    v.set_history(history, cx);
                }
                v.update_marks(cx);
                v.update_position();
                if let (Some(folder), Some(record)) = (v.wanted.clone(), v.record.clone()) {
                    v.project_record(folder, record, true, cx);
                }
                cx.notify();
            }),
            cx.subscribe_in(&history, window, ResultsView::history_event),
            cx.subscribe(&history, |v: &mut ResultsView, _, _: &TreeMarked, cx| {
                v.update_marks(cx)
            }),
            cx.subscribe_in(
                &history,
                window,
                |v: &mut ResultsView, _, _: &TreeMenuRequested, window, cx| {
                    v.open_history_menu(window, cx)
                },
            ),
            cx.subscribe(
                &history,
                |v: &mut ResultsView, _, chosen: &TreeMenuChosen, cx| {
                    v.history_menu_chosen(chosen.index, cx)
                },
            ),
            cx.subscribe_in(&rows, window, ResultsView::row_event),
            cx.subscribe_in(
                &rows,
                window,
                |v: &mut ResultsView, _, _: &TreeMenuRequested, window, cx| {
                    v.open_row_menu(window, cx)
                },
            ),
            cx.subscribe(
                &rows,
                |v: &mut ResultsView, _, chosen: &TreeMenuChosen, cx| {
                    v.row_menu_chosen(chosen.index, cx)
                },
            ),
            cx.subscribe_in(&services.runs, window, ResultsView::run_event),
            cx.subscribe_in(&services.documents, window, ResultsView::document_event),
            cx.subscribe(&services.navigator, ResultsView::line_event),
        ];
        let history_split = cx.new(|cx| {
            hbs_ui::split::Splitter::new(
                hbs_ui::split::SplitAxis::Horizontal,
                hbs_ui::split::column_extent(HISTORY_WIDTH as u32, HISTORY_MIN_WIDTH),
                appearance.clone(),
                // After the record actions and the details (the places of `tab_index`).
                tab_index + 3 + RecordAction::ALL.len() as isize,
                cx,
            )
        });
        let mut subs = subs;
        subs.push(cx.subscribe(
            &history_split,
            |v: &mut ResultsView, _, changed: &hbs_ui::split::SplitChanged, cx| {
                v.history_width = Some(hbs_ui::split::column_width_of(changed.first_rem));
                cx.notify();
            },
        ));
        let state = services.runs.read(cx).snapshot().history.clone();
        let mut view = ResultsView {
            language: lang,
            services,
            appearance,
            history,
            rows,
            export_menu,
            details,
            detail_items,
            docked_tools: false,
            history_rows: Rc::default(),
            displayed_history: None,
            rows_data: Rc::default(),
            base: None,
            cursor: None,
            moving: false,
            walk_open: false,
            walk_moves: 0,
            walk_link: None,
            removal: None,
            removals: None,
            selecting_removal: false,
            next_prompt: 0,
            actions: std::array::from_fn(|i| hbs_ui::focus_handle(tab_index + 2 + i as isize, cx)),
            failures_only: false,
            row_selected: None,
            marked: Arc::from([]),
            export: None,
            path_guard: None,
            record: None,
            reveal_test: None,
            wanted: None,
            cleared: false,
            pending: None,
            aliases: Arc::default(),
            generation: 0,
            comparison: 0,
            history_generation: 0,
            message: None,
            message_icon: Icon::Info,
            frame: ResultsFrame {
                position: None,
                position_words: None,
                history_rows: Arc::from([]),
                visible_rows: Arc::from([]),
                detail_rows: Arc::from([]),
                history: None,
                shown: None,
                rows_built: None,
                message: None,
                failures_only: false,
                marked: Arc::from([]),
                marks: None,
                walking: false,
            },
            painted: Rc::default(),
            history_split,
            history_width: None,
            _subscriptions: subs,
        };
        view.set_history(state, cx);
        view
    })
}
impl ResultsView {
    pub fn services(&self) -> &ResultsServices {
        &self.services
    }
    pub fn frame(&self) -> ResultsFrame {
        let mut f = self.frame.clone();
        let painted = self.painted.borrow();
        f.rows_built = painted.count;
        f.history_rows = painted.history.clone();
        f.visible_rows = painted.rows.clone();
        f.detail_rows = painted.details.clone();
        f.message = self.message_text();
        f
    }
    /// The message line in the window's language.
    fn message_text(&self) -> Option<gpui::SharedString> {
        let lang = crate::model_language(self.language);
        self.message
            .as_ref()
            .map(|message| message.text(lang).to_owned().into())
    }
    /// The message line `make` in each language, with `icon`.
    pub(super) fn say(&mut self, icon: Icon, make: impl Fn(hbs_ui::UiLanguage) -> String) {
        self.message_icon = icon;
        self.message = Some(crate::said(make));
    }
    /// `찾는 중` while a record is read.
    fn searching(&mut self) {
        self.say(Icon::Search, |lang| {
            lang.label("Searching", "찾는 중").to_owned()
        });
    }
    pub fn detail_focus_handle(&self, cx: &App) -> FocusHandle {
        self.details.focus_handle(cx)
    }
    /// Select an already painted history source by folder through its normal selection event.
    #[cfg(feature = "fixtures")]
    pub fn select_history_record(
        &mut self,
        folder: &Path,
        cx: &mut Context<Self>,
    ) -> Result<(), hbs_ui::tree::TreeError> {
        let index = self
            .displayed_history
            .as_deref()
            .and_then(|entries| {
                entries
                    .iter()
                    .position(|entry| entry.folder.as_ref() == folder)
            })
            .ok_or(hbs_ui::tree::TreeError::UnknownId)?;
        let id = self.history_rows.id_of(index);
        self.history.update(cx, |tree, cx| tree.select(&id, cx))
    }

    /// Shows the record in `folder` with the row of the test titled `test` selected and in
    /// view (package UXR-TEST: `결과로 가기` of an explorer row or a run marker, `ux.md` 2.1.3):
    /// the history's row of the record is selected, as a press on it does, and once the record's
    /// rows are made the test's row is. A record the history does not list is read all the same.
    /// The focus is the caller's.
    pub fn reveal(
        &mut self,
        folder: Arc<Path>,
        test: Option<Arc<str>>,
        cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        self.reveal_test = test.map(|title| (folder.clone(), title));
        let shown = self.frame.shown.as_ref().map(|shown| shown.folder.clone());
        if shown.as_deref() == Some(folder.as_ref()) && self.base.is_some() {
            self.select_revealed(cx);
            return Ok(());
        }
        let index = self.displayed_history.as_deref().and_then(|entries| {
            entries
                .iter()
                .position(|entry| entry.folder.as_ref() == folder.as_ref())
        });
        if let Some(index) = index {
            let id = self.history_rows.id_of(index);
            if self
                .history
                .update(cx, |tree, cx| tree.select(&id, cx))
                .is_ok()
            {
                return Ok(());
            }
        }
        self.generation += 1;
        self.comparison += 1;
        self.pending = None;
        self.replace_record(None, cx);
        self.set_rows(Items::default(), cx);
        self.wanted = Some(folder.clone());
        self.searching();
        self.services
            .runs
            .update(cx, |runs, cx| runs.open_record(&folder, cx))
            .map_err(ResultsViewError::Run)
    }

    /// Selects the row of the test [`ResultsView::reveal`] asked for, when the rows shown are of
    /// its record: the first test row of that title, its parents unfolded.
    fn select_revealed(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = self.frame.shown.clone() else {
            return;
        };
        let Some((folder, title)) = self.reveal_test.take() else {
            return;
        };
        if shown.folder != folder {
            self.reveal_test = Some((folder, title));
            return;
        }
        let target = self.rows_data.items.iter().position(|item| {
            item.result
                .and_then(|i| shown.rows.get(i))
                .is_some_and(|row| {
                    row.title == title
                        && matches!(row.step.path.last(), Some(hbs_schema::ScopeSeg::Test(_)))
                })
        });
        let Some(target) = target else {
            return;
        };
        self.select_item(target, cx);
        cx.notify();
    }

    /// Selects the record row of the item `target` and brings it into view, its parents
    /// unfolded; `false` when the tree does not show it (only the failures are shown and it is
    /// none).
    pub(super) fn select_item(&mut self, target: usize, cx: &mut Context<Self>) -> bool {
        let id = self.rows_data.id_of(target);
        if self.rows_data.position(&id).is_none() {
            let mut items = (*self.rows_data).clone();
            let mut at = items.items[target].parent;
            while let Some(i) = at {
                items.folded.remove(&i);
                at = items.items[i].parent;
            }
            items.filter(self.failures_only);
            self.rows_data = Rc::new(items);
            self.rows
                .update(cx, |tree, cx| tree.set_source(self.rows_data.clone(), cx));
        }
        let selected = self
            .rows
            .update(cx, |tree, cx| tree.select(&id, cx))
            .is_ok();
        if selected {
            self.row_selected = Some(target);
        }
        selected
    }

    pub fn history_tooltip(&self, index: usize) -> Option<gpui::SharedString> {
        self.history_rows.row_tooltip(index)
    }
    pub fn record_tooltip(&self, index: usize) -> Option<gpui::SharedString> {
        self.rows_data.row_tooltip(index)
    }

    pub fn show(
        &mut self,
        folder: Arc<Path>,
        record: Arc<RunResults>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        self.generation += 1;
        self.comparison += 1;
        self.pending = None;
        self.wanted = Some(folder.clone());
        self.aliases = Arc::default();
        self.replace_record(Some(record.clone()), cx);
        self.set_rows(Items::default(), cx);
        self.project_record(folder, record, false, cx);
        Ok(())
    }
    /// Makes the record's rows. With `relabel` (only the window's language changed), a message
    /// line other than `찾는 중` stays (review I9).
    fn project_record(
        &mut self,
        folder: Arc<Path>,
        record: Arc<RunResults>,
        relabel: bool,
        cx: &mut Context<Self>,
    ) {
        let lang = self.language;
        self.comparison += 1;
        let kept = relabel && self.message.is_some() && self.message_icon != Icon::Search;
        if !kept {
            self.searching();
        }
        let g = self.generation;
        let task = cx.background_spawn(async move { record::read(lang, folder, &record, g) });
        cx.spawn(async move |this, cx| {
            let base = task.await;
            this.update(cx, |this, cx| {
                if this.generation != g || this.language != lang {
                    cx.background_spawn(async move { drop(base) }).detach();
                    return;
                }
                this.base = Some(base.clone());
                this.set_rows(base, cx);
                if !kept {
                    this.message = None;
                }
                this.select_revealed(cx);
                this.compare(cx);
            })
            .ok();
        })
        .detach();
    }
    /// A current run without a record replaces the previous result, leaving history navigable.
    pub fn show_unavailable(&mut self, reason: LocalizedText, cx: &mut Context<Self>) {
        self.clear_record(cx);
        self.message_icon = Icon::Warning;
        self.message = Some(reason);
    }
    /// Closes the record this view shows (its rows, its walk, its line requests); the history
    /// stays.
    pub(super) fn clear_record(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        self.comparison += 1;
        self.pending = None;
        self.wanted = None;
        self.cleared = true;
        self.aliases = Arc::default();
        self.replace_record(None, cx);
        self.set_rows(Items::default(), cx);
    }
    fn replace_record(&mut self, record: Option<Arc<RunResults>>, cx: &mut Context<Self>) {
        self.moving = false;
        // Another record, or none: its walk is closed (`ux.md` 7.2).
        self.walk_open = false;
        self.walk_moves += 1;
        self.walk_link = None;
        self.removal = None;
        self.removals = None;
        self.selecting_removal = false;
        let old_cursor = std::mem::replace(
            &mut self.cursor,
            record.as_deref().and_then(RunResults::recorded_walk),
        );
        let previous = std::mem::replace(&mut self.record, record);
        // After the record: the position line reads its `let` lines (FX-UI2e).
        self.update_position();
        let base = self.base.take();
        cx.background_spawn(async move { drop((previous, base, old_cursor)) })
            .detach();
    }
    fn set_rows(&mut self, mut items: Items, cx: &mut Context<Self>) {
        // Only the failures, when they are asked for (FX-RES): the same items, fewer rows.
        let same = items.generation == self.rows_data.generation;
        if same {
            items.folded.clone_from(&self.rows_data.folded);
        }
        items.filter(self.failures_only);
        self.detail_items.replace(items.header.clone());
        self.details
            .update(cx, |list, cx| list.set_count(items.header.len(), cx));
        self.row_selected = self
            .row_selected
            .filter(|at| same && items.only.as_ref().is_none_or(|only| only.contains(at)));
        self.frame.failures_only = self.failures_only;
        self.frame.shown = items.shown.clone();
        self.painted.borrow_mut().count = None;
        self.painted.borrow_mut().rows = Arc::from([]);
        let items = Rc::new(items);
        self.rows
            .update(cx, |t, cx| t.set_source(items.clone(), cx));
        let old = std::mem::replace(&mut self.rows_data, items);
        let old = Rc::try_unwrap(old).ok();
        cx.background_spawn(async move { drop(old) }).detach();
        cx.notify();
    }
    fn compare(&mut self, cx: &mut Context<Self>) {
        let Some(base) = self.base.clone() else {
            return;
        };
        let Some(record) = self.record.clone() else {
            return;
        };
        let documents = self.services.documents.read(cx);
        let docs: Vec<_> = documents
            .ids()
            .into_iter()
            .filter_map(|id| documents.snapshot(id))
            .collect();
        self.set_rows(base.clone(), cx);
        self.comparison += 1;
        let g = self.comparison;
        let aliases = self.aliases.clone();
        let pending = self.pending.as_ref().and_then(|request| request.row);
        let task =
            cx.background_spawn(
                async move { record::compare(base, &record, &docs, &aliases, pending) },
            );
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                if this.comparison != g {
                    cx.background_spawn(async move { drop(result) }).detach();
                    return;
                }
                this.set_rows(result, cx);
            })
            .ok();
        })
        .detach();
    }
    pub fn go_to(
        &mut self,
        row: usize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        self.follow(RowRef::Result(row), cx)
    }
    /// Enter on a cause row (a node error, a refused call): its line in the open document, as
    /// a result row goes to its own (FR-GAP-7).
    pub fn go_to_cause(
        &mut self,
        cause: usize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        self.follow(RowRef::Cause(cause), cx)
    }
    /// Enter on the row of a selected test a person's stop left unrun (judgment D-1): its `test`
    /// line in the open document, as a result row goes to its own.
    pub fn go_to_unrun(
        &mut self,
        unrun: usize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        self.follow(RowRef::Unrun(unrun), cx)
    }
    fn follow(&mut self, n: RowRef, cx: &mut Context<Self>) -> Result<(), ResultsViewError> {
        let previous = self.pending.take();
        let shown = self.frame.shown.as_ref();
        let (step, link) = match n {
            RowRef::Result(i) => shown
                .and_then(|r| r.rows.get(i))
                .map(|row| (row.step.clone(), row.link.clone())),
            RowRef::Cause(i) => shown
                .and_then(|r| r.causes.get(i))
                .map(|row| (row.step.clone(), row.link.clone())),
            RowRef::Unrun(i) => shown
                .and_then(|r| r.unrun.get(i))
                .map(|row| (row.step.clone(), row.link.clone())),
        }
        .ok_or_else(|| ResultsViewError::unavailable("No result rows", "결과 행 없음"))?;
        if !matches!(
            link,
            LinkState::Same(_) | LinkState::Moved(_) | LinkState::Searching | LinkState::NotOpen
        ) {
            self.notice(|lang| words::link(lang, &link), cx);
            return Ok(());
        }
        if previous.as_ref().is_some_and(|p| p.row == Some(n)) {
            self.pending = previous;
            return Ok(());
        }
        let record = self
            .record
            .as_ref()
            .ok_or_else(|| ResultsViewError::unavailable("No record selected", "고른 기록 없음"))?;
        let path: Arc<Path> = record
            .input_path(&step.input)
            .ok_or_else(|| {
                ResultsViewError::unavailable(
                    "Recorded input path is undetermined",
                    "기록의 입력 경로를 정할 수 없음",
                )
            })?
            .as_ref()
            .into();
        if !path.is_absolute() {
            return Err(ResultsViewError::unavailable(
                "The recorded input path is relative",
                "기록의 입력 경로가 절대 경로가 아님",
            ));
        }
        let recorded = record
            .input_text(&step.input)
            .map_err(ResultsViewError::Record)?
            .ok_or_else(|| {
                ResultsViewError::unavailable("Executed bytes unavailable", "실행한 바이트 없음")
            })?;
        let number = self.services.navigator.update(cx, |nav, cx| {
            nav.request_line(path.clone(), recorded, step.line, cx)
        });
        self.pending = Some(LineRequest {
            number,
            row: Some(n),
            path,
        });
        self.message = None;
        self.compare(cx);
        cx.notify();
        Ok(())
    }
    fn line_event(&mut self, _: Entity<Navigator>, e: &NavLineEvent, cx: &mut Context<Self>) {
        let NavLineEvent::Answered { number, result } = e else {
            return;
        };
        let Some(pending) = self.pending.take_if(|p| p.number == *number) else {
            return;
        };
        match result {
            Ok((id, _line)) => {
                if self.services.documents.read(cx).snapshot(*id).is_none() {
                    self.notice(
                        |lang| {
                            lang.label("Unavailable (document closed)", "쓸 수 없음(문서가 닫힘)")
                                .to_owned()
                        },
                        cx,
                    );
                    return;
                }
                Arc::make_mut(&mut self.aliases).insert(pending.path, *id);
                self.compare(cx);
            }
            Err(reason) => {
                self.compare(cx);
                self.notice_said(reason.clone(), cx);
            }
        }
    }
    /// A warning `make` in each language: the message line, and the assembly's notice.
    fn notice(&mut self, make: impl Fn(hbs_ui::UiLanguage) -> String, cx: &mut Context<Self>) {
        self.notice_said(crate::said(make), cx)
    }
    fn notice_said(&mut self, text: LocalizedText, cx: &mut Context<Self>) {
        self.message_icon = Icon::Warning;
        self.message = Some(text.clone());
        cx.emit(ResultsEvent::Notice(text));
        cx.notify();
    }
    fn set_history(&mut self, state: HistoryState, cx: &mut Context<Self>) {
        let lang = self.language;
        self.history_generation += 1;
        let generation = self.history_generation;
        self.frame.history = Some(state.clone());
        let entries = match &state {
            HistoryState::Ready(entries) => Some(entries.clone()),
            _ => None,
        };
        let task = cx.background_spawn(async move {
            let rows: Vec<_> = match state {
                HistoryState::NotRead => vec![Item::new(
                    lang.label("Run history has not been read", "실행 이력 읽지 않음"),
                    Icon::Info,
                )],
                HistoryState::Reading => {
                    vec![Item::new(lang.label("Searching", "찾는 중"), Icon::Search)]
                }
                HistoryState::Failed { out, detail } => vec![Item::new(
                    hbs_ui::ui_format!(
                        lang,
                        "Unavailable ({}: {})",
                        "쓸 수 없음({}: {})",
                        out.display(),
                        detail.text(lang.select(
                            hbs_schema::language::Language::English,
                            hbs_schema::language::Language::Korean
                        ))
                    ),
                    Icon::Warning,
                )],
                HistoryState::Ready(entries) => entries
                    .iter()
                    .map(|entry| {
                        let chip = words::history_chip(lang, entry);
                        // A folder that is not listed as a run (judgment D-12) is one row: its
                        // reason, which names the folder. It has no start, stage or size.
                        if entry.started_utc.is_none()
                            && let EntryState::Unreadable(e) = &entry.state
                        {
                            let mut row = Item::new(
                                hbs_ui::ui_format!(
                                    lang,
                                    "Record · {}",
                                    "기록 · {}",
                                    e.message_in(lang.select(
                                        hbs_workspace::Language::English,
                                        hbs_workspace::Language::Korean,
                                    ))
                                ),
                                Icon::Warning,
                            );
                            row.detail = Some(chip.label.into());
                            row.detail_style = chip.style;
                            return row;
                        }
                        let (word, icon) = match &entry.state {
                            EntryState::Unreadable(e) => (
                                e.message_in(lang.select(
                                    hbs_workspace::Language::English,
                                    hbs_workspace::Language::Korean,
                                )),
                                Icon::Warning,
                            ),
                            EntryState::Recorded { complete, exit } => (
                                if *complete {
                                    hbs_ui::ui_format!(
                                        lang,
                                        "Exit code {}",
                                        "종료 코드 {}",
                                        *exit as i32
                                    )
                                } else {
                                    hbs_ui::ui_format!(
                                        lang,
                                        "{} · Exit code {}",
                                        "{} · 종료 코드 {}",
                                        lang.label("Incomplete record", crate::RECORD_INCOMPLETE),
                                        *exit as i32
                                    )
                                },
                                if *complete { Icon::File } else { Icon::Warning },
                            ),
                        };
                        let size = match &entry.owned_bytes {
                            Ok(n) => crate::bytes_text(lang, *n),
                            Err(reason) => hbs_ui::ui_format!(
                                lang,
                                "Unknown size ({})",
                                "크기 알 수 없음({})",
                                reason.text(lang.select(
                                    hbs_schema::language::Language::English,
                                    hbs_schema::language::Language::Korean
                                ))
                            ),
                        };
                        let full = hbs_ui::ui_format!(
                            lang,
                            "Record · {} UTC · {} · {} · {} · {word} · {size}",
                            "기록 · {} UTC · {} · {} · {} · {word} · {size}",
                            entry.started_utc.as_deref().unwrap_or(
                                hbs_schema::language::StatusWord::Unknown.label_with(lang.labels())
                            ),
                            entry
                                .target
                                .map(|s| words::stage(lang, s, entry.refusal))
                                .unwrap_or_else(|| hbs_schema::language::StatusWord::Unknown
                                    .label_with(lang.labels())
                                    .into()),
                            entry.source.map(|v| words::source(lang, v)).unwrap_or(
                                hbs_schema::language::StatusWord::Unknown.label_with(lang.labels())
                            ),
                            entry.folder.display()
                        );
                        // Contract change UXR-C2 (`ux.md` 7): `{날짜} {시:분} UTC · {시험 파일} ·
                        // {원천} · {DUT}`, the run told apart by its row alone.
                        let utc = entry
                            .started_utc
                            .as_deref()
                            .unwrap_or(lang.label("Unknown time", "시각 알 수 없음"));
                        let short = words::history_time(utc);
                        let source = entry
                            .source
                            .map(|s| words::source(lang, s))
                            .unwrap_or(lang.label("Unknown source", "원천 알 수 없음"));
                        let dut = entry
                            .header
                            .as_ref()
                            .map(|h| h.dut.name.as_str())
                            .unwrap_or(lang.label("Unknown DUT", "DUT 알 수 없음"));
                        let file = entry
                            .header
                            .as_ref()
                            .and_then(|h| words::history_file(lang, h))
                            .unwrap_or_else(|| {
                                lang.label("Unknown test file", "테스트 파일 알 수 없음")
                                    .to_owned()
                            });
                        // The test file and the DUT give their room first; the date, the time,
                        // `UTC` and the source word stay whole (package UXR-RUN2).
                        let head = format!("{short} UTC · ");
                        let file_at = head.len()..head.len() + file.len();
                        let label = format!("{head}{file} · {source} · {dut}");
                        let dut_at = label.len() - dut.len()..label.len();
                        let mut row = Item::new(label, icon);
                        row.names = [file_at, dut_at]
                            .into_iter()
                            .filter(|range| !range.is_empty())
                            .collect();
                        let full =
                            if matches!(entry.state, EntryState::Recorded { complete: true, .. }) {
                                format!("{full} · {}", chip.facts)
                            } else {
                                full
                            };
                        row.facts = Some(match &entry.header {
                            Some(h) => format!("{full} · {}", words::run_summary(lang, h)).into(),
                            None => full.into(),
                        });
                        row.detail = Some(chip.label.into());
                        row.detail_style = chip.style;
                        row
                    })
                    .collect(),
            };
            Items {
                language: lang,
                items: rows.into(),
                generation,
                history: true,
                ..Items::default()
            }
        });
        cx.spawn(async move |this, cx| {
            let items = task.await;
            this.update(cx, |this, cx| {
                if this.history_generation != generation {
                    return;
                }
                this.history_rows = Rc::new(items);
                this.displayed_history = entries;
                this.history.update(cx, |tree, cx| {
                    tree.set_source(this.history_rows.clone(), cx)
                });
                this.update_marks(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
    fn history_event(
        &mut self,
        _: &Entity<Tree>,
        e: &TreeEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let TreeEvent::Selected { id } = e else {
            return;
        };
        let Some(index) = self.history_rows.position(id) else {
            return;
        };
        let Some(entry) = self.displayed_history.as_ref().and_then(|e| e.get(index)) else {
            return;
        };
        let folder = entry.folder.clone();
        let unreadable = match &entry.state {
            EntryState::Unreadable(e) => Some(crate::said(|lang| {
                e.message_in(crate::model_language(lang))
            })),
            EntryState::Recorded { .. } => None,
        };
        self.generation += 1;
        self.comparison += 1;
        self.pending = None;
        self.replace_record(None, cx);
        self.aliases = Arc::default();
        self.set_rows(Items::default(), cx);
        if let Some(reason) = unreadable {
            self.wanted = Some(folder);
            self.notice_said(reason, cx);
            return;
        }
        self.wanted = Some(folder.clone());
        self.searching();
        if let Err(e) = self
            .services
            .runs
            .update(cx, |r, cx| r.open_record(&folder, cx))
        {
            self.wanted = None;
            self.notice(|lang| e.message_in(crate::model_language(lang)), cx);
        }
        cx.notify();
    }
    fn record_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        if key.modifiers.control
            && !key.modifiers.shift
            && !key.modifiers.alt
            && !key.modifiers.platform
            && !key.modifiers.function
            && key.key == "c"
        {
            let active = if self.history.focus_handle(cx).is_focused(window) {
                Some((&self.history, &self.history_rows))
            } else if self.rows.focus_handle(cx).is_focused(window) {
                Some((&self.rows, &self.rows_data))
            } else {
                None
            };
            if let Some((tree, source)) = active
                && let Some(text) = tree
                    .read(cx)
                    .selected()
                    .and_then(|id| source.item_of(id.as_ref()))
                    .and_then(|(_, item)| item.facts.clone())
            {
                hbs_ui::clipboard::write_text(text.to_string(), cx);
                cx.stop_propagation();
            }
        } else if key.key == "enter"
            && key.modifiers == gpui::Modifiers::none()
            && self.rows.focus_handle(cx).is_focused(window)
            && let Some(id) = self.rows.read(cx).selected()
            && let Some((_, item)) = self.rows_data.item_of(&id)
            && (item.result.is_some() || item.cause.is_some() || item.unrun.is_some())
        {
            self.row_event(&self.rows.clone(), &TreeEvent::Activated { id }, window, cx);
            cx.stop_propagation();
        }
    }
    fn row_event(
        &mut self,
        _: &Entity<Tree>,
        e: &TreeEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let TreeEvent::ToggleRequested { id, expand } = e {
            let Some((i, _)) = self.rows_data.item_of(id) else {
                return;
            };
            let mut items = (*self.rows_data).clone();
            if *expand {
                items.folded.remove(&i);
            } else {
                items.folded.insert(i);
            }
            items.filter(self.failures_only);
            self.rows_data = Rc::new(items);
            self.rows
                .update(cx, |t, cx| t.set_source(self.rows_data.clone(), cx));
            cx.notify();
            return;
        }
        if let TreeEvent::Selected { id } = e {
            cx.notify();
            self.row_selected = self.rows_data.item_of(id).map(|(index, _)| index);
            return;
        }
        let TreeEvent::Activated { id } = e else {
            return;
        };
        let Some((_, item)) = self.rows_data.item_of(id) else {
            return;
        };
        let result = match (item.result, item.cause, item.unrun) {
            (Some(i), _, _) => self.go_to(i, w, cx),
            (None, Some(i), _) => self.go_to_cause(i, w, cx),
            (None, None, Some(i)) => self.go_to_unrun(i, w, cx),
            (None, None, None) => return,
        };
        if let Err(e) = result {
            self.notice(|lang| e.text_in(lang), cx);
        }
    }
    fn run_event(
        &mut self,
        _: &Entity<Runs>,
        e: &RunsEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match e {
            RunsEvent::Changed(s) => {
                let unchanged = match (self.frame.history.as_ref(), &s.history) {
                    (Some(HistoryState::Ready(a)), HistoryState::Ready(b)) => Arc::ptr_eq(a, b),
                    (Some(a), b) => a == b,
                    (None, _) => false,
                };
                if !unchanged {
                    self.set_history(s.history.clone(), cx);
                }
            }
            RunsEvent::RemovalFinished { folder, result }
                if self.wanted.as_ref() == Some(folder) =>
            {
                match result {
                    Ok(()) => {
                        self.show_unavailable(
                            LocalizedText {
                                english: "Selected record deleted".to_owned(),
                                korean: "선택한 기록 삭제됨".to_owned(),
                            },
                            cx,
                        );
                    }
                    Err(e) => self.notice(|lang| e.message_in(crate::model_language(lang)), cx),
                }
            }
            RunsEvent::RemovalsFinished { results } => self.removals_finished(results, cx),
            RunsEvent::Opened { folder, results }
                if self.wanted.as_ref().map_or(!self.cleared, |f| f == folder) =>
            {
                match results {
                    Ok(r) => {
                        let _ = self.show(folder.clone(), r.clone(), w, cx);
                    }
                    Err(e) => self.notice(|lang| e.message_in(crate::model_language(lang)), cx),
                }
            }
            _ => {}
        }
    }
    fn document_event(
        &mut self,
        _: &Entity<Documents>,
        e: &DocumentEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match e {
            DocumentEvent::Opened { .. } | DocumentEvent::Changed { .. } => self.compare(cx),
            DocumentEvent::Closed { id } => {
                Arc::make_mut(&mut self.aliases).retain(|_, open| open != id);
                self.compare(cx);
            }
            _ => {}
        }
    }
}
impl EventEmitter<ResultsEvent> for ResultsView {}

impl Focusable for ResultsView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.rows.focus_handle(cx)
    }
}
struct ResultsTools {
    view: Entity<ResultsView>,
    _changed: Subscription,
}
impl Render for ResultsTools {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.view.update(cx, |v, cx| {
            div().flex().min_w_0().children(v.action_row(cx))
        })
    }
}
impl ResultsView {
    /// Live failure navigation, export and playback controls for the panel header.
    pub fn header_tools(&mut self, cx: &mut Context<Self>) -> gpui::AnyView {
        self.docked_tools = true;
        let view = cx.entity();
        cx.notify();
        cx.new(|cx| ResultsTools {
            _changed: cx.observe(&view, |_, _, cx| cx.notify()),
            view,
        })
        .into()
    }
}
impl Render for ResultsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let lang = style.language;
        let counted = self.painted.clone();
        let rows = self.rows.clone();
        let history = self.history.clone();
        let details = self.details.clone();
        let detail_items = self.detail_items.clone();
        let has = self.frame.shown.is_some();
        focus_scope(
            "results",
            &self.focus_handle(cx),
            self.appearance.read(cx).snapshot(),
        )
        .capture_key_down(cx.listener(Self::record_key))
        .relative()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .when(!self.docked_tools, |d| d.children(self.action_row(cx)))
        .child(self.walk_band(cx))
        // The status lines stack in one place in one form (review L10).
        .children(
            [
                self.marks_line(),
                self.failures_line(),
                self.message_text().and_then(|msg| {
                    let tone = if self.message_icon == Icon::Warning {
                        hbs_ui::StatusTone::Warning
                    } else {
                        hbs_ui::StatusTone::Info
                    };
                    hbs_ui::StatusLabel::new(msg, self.message_icon, tone, self.appearance.clone())
                        .ok()
                        .map(IntoElement::into_any_element)
                }),
            ]
            .into_iter()
            .flatten()
            .map(|line| style.status_line().child(line)),
        )
        .child(
            div()
                .min_h_0()
                .flex_1()
                .flex()
                .child(
                    div()
                        .debug_selector(|| "results-history-column".to_string())
                        .map(|column| match self.history_width {
                            Some(width) => column.w(hbs_ui::split::column_px(style.metrics, width)),
                            None => column.w(style.metrics.scaled_px(HISTORY_WIDTH)),
                        })
                        .max_w(gpui::relative(0.5))
                        .flex_shrink_0()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().flex_1().min_h_0().child(self.history.clone())),
                )
                // The line between the columns is the splitter's (package UXR-WORK).
                .child(
                    div()
                        .debug_selector(|| "results-history-split".to_string())
                        .flex_shrink_0()
                        .h_full()
                        .child(self.history_split.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().flex_1().min_h_0().child(self.rows.clone()))
                        .when(has, |column| {
                            let item = self.row_selected.and_then(|i| self.rows_data.items.get(i));
                            let fact = item.and_then(|item| item.facts.clone());
                            // A computed value's inputs, a row each (CALC-G). The rows are as
                            // many as the command's arguments: a bounded list, prepared with
                            // the row.
                            let inputs = item.map(|item| item.inputs.clone());
                            // A verdict row's meaning and what it compared (package UXR-RUN2),
                            // made with the row.
                            let meaning = item.and_then(|item| item.meaning.clone());
                            let compared = item.and_then(|item| item.compared.clone());
                            column.child(
                                style
                                    .section(lang.label("Details", "상세"))
                                    .h(gpui::relative(0.32))
                                    .min_h_0()
                                    .flex()
                                    .flex_col()
                                    .when_some(meaning, |d, v| {
                                        d.child(style.section_row(
                                            lang.label("Meaning", "뜻"),
                                            hbs_ui::TruncatedLabel::new(
                                                "verdict-details-meaning",
                                                v,
                                                self.appearance.clone(),
                                            ),
                                        ))
                                    })
                                    .when_some(compared, |d, (expected, observed)| {
                                        d.child(style.section_row(
                                            lang.label("Expected", "기대"),
                                            self.compared_cells(expected, observed, style),
                                        ))
                                    })
                                    .when_some(fact, |d, v| {
                                        d.child(style.section_row(
                                            lang.label("Evidence", "근거"),
                                            hbs_ui::TruncatedLabel::new(
                                                "evidence-details-full",
                                                v,
                                                self.appearance.clone(),
                                            ),
                                        ))
                                    })
                                    .children(inputs.into_iter().flat_map(|lines| {
                                        lines
                                            .iter()
                                            .enumerate()
                                            .map(|(k, line)| {
                                                style.section_row(
                                                    lang.label("Input", "근원"),
                                                    hbs_ui::TruncatedLabel::new(
                                                        ("evidence-details-input", k),
                                                        line.clone(),
                                                        self.appearance.clone(),
                                                    ),
                                                )
                                            })
                                            .collect::<Vec<_>>()
                                    }))
                                    .child(div().flex_1().min_h_0().child(self.details.clone())),
                            )
                        }),
                ),
        )
        .child(
            canvas(
                |_, _, _| {},
                move |_, _, _, cx| {
                    let frame = rows.read(cx).frame();
                    *counted.borrow_mut() = Painted {
                        count: has.then_some(frame.constructed),
                        details: details
                            .read(cx)
                            .frame()
                            .painted
                            .into_iter()
                            .filter_map(|(index, bounds)| {
                                let items = detail_items.borrow();
                                let item = items.get(index)?;
                                Some(hbs_ui::tree::TreeRowFrame {
                                    index,
                                    bounds,
                                    label: Some(item.label.clone()),
                                    detail: None,
                                    icon: Some(item.icon),
                                    depth: 0,
                                    expanded: None,
                                    selected: details.read(cx).selected() == Some(index),
                                    marked: false,
                                    fault: None,
                                })
                            })
                            .collect(),
                        rows: frame.rows.into(),
                        history: history.read(cx).frame().rows.into(),
                    };
                },
            )
            .absolute()
            .w(gpui::px(style.metrics.line()))
            .h(gpui::px(style.metrics.line())),
        )
    }
}

impl ResultsView {
    /// The expected and the observed side by side in one row of the details (package UXR-RUN2,
    /// `ux.md` 7 「판정 행과 실패 훑기」): the expected words, then the key `관측` / `Observed` in
    /// the key's colour and the observed words. Each half gives its room as one label and keeps
    /// its whole words in its tooltip.
    fn compared_cells(
        &self,
        expected: gpui::SharedString,
        observed: gpui::SharedString,
        style: hbs_ui::UiStyle,
    ) -> gpui::Div {
        let lang = style.language;
        div()
            .debug_selector(|| "verdict-details-compared".into())
            .flex()
            .items_center()
            .min_w_0()
            .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap))
            .child(
                div()
                    .debug_selector(|| "verdict-details-expected".into())
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .child(hbs_ui::TruncatedLabel::new(
                        "verdict-details-expected-words",
                        expected,
                        self.appearance.clone(),
                    )),
            )
            .child(
                div()
                    .flex_none()
                    .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                    .child(hbs_ui::painted_text(lang.label("Observed", "관측"))),
            )
            .child(
                div()
                    .debug_selector(|| "verdict-details-observed".into())
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .child(hbs_ui::TruncatedLabel::new(
                        "verdict-details-observed-words",
                        observed,
                        self.appearance.clone(),
                    )),
            )
    }
}

/// The history column's width at the default UI size (the mock's `.split`, 330): a column
/// width, not a spacing step.
const HISTORY_WIDTH: f32 = 330.;
/// The least width a drag leaves the history column, at the default UI size (package
/// UXR-WORK): a column width.
const HISTORY_MIN_WIDTH: u32 = 120;

impl ResultsView {
    /// The width a person dragged the history column to, in DIP at the default UI size (package
    /// UXR-WORK, `ux.md` 1); `None` while it has its first width.
    pub fn history_width(&self) -> Option<u32> {
        self.history_width
    }

    /// The splitter after the history column: a person drags it, or moves it with its keys.
    pub fn history_split(&self) -> Entity<hbs_ui::split::Splitter> {
        self.history_split.clone()
    }

    /// Gives the history column the width the UI state kept (package UXR-WORK); `None` is the
    /// first width. A width below the least is the least.
    pub fn set_history_width(&mut self, width: Option<u32>, cx: &mut Context<Self>) {
        let width = width.map(|width| width.max(HISTORY_MIN_WIDTH));
        self.history_width = width;
        let extent =
            hbs_ui::split::column_extent(width.unwrap_or(HISTORY_WIDTH as u32), HISTORY_MIN_WIDTH);
        self.history_split
            .update(cx, |split, cx| split.set_extent(extent, cx));
        cx.notify();
    }
}

#[cfg(test)]
#[path = "../tests/results/history_selection.rs"]
mod history_selection;

mod actions;
mod export;
mod failures;
mod playback;
mod remove;
