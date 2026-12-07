//! Live observations and explicit manual requests for the selected generation.
mod form;
mod results;
mod series;
pub use form::{ManualFormFrame, MonitorPick, SIMULATION_SESSION, ScopeRequest, guard_effect};
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, Render, SharedString, Subscription,
    Window, div, prelude::*,
};
use hbs_catalog::{ReadingClass, RegistrySnapshot, TypeLookup};
use hbs_station::{
    BenchRequest, EvidenceKind, EvidenceValue, Known, Severity, Station, StationEvent,
    monitor::{MonitorSession, MonitorSnapshot, RunMonitor, ShownMonitor},
};
use hbs_ui::{UiAppearance, debug_display::StripChart, list::VirtualList};
pub use results::ManualRow;
pub use series::Row;
use std::{cell::RefCell, rc::Rc, sync::Arc};

/// What the composition knows of a simulation run whose values the monitor may show
/// (FX-SIMMON): which run it is, the roles its plan binds, and its state in the run's words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunFacts {
    /// The engine session (the station's generation) and the run's id: the run monitor they
    /// name is this run's.
    pub generation: u64,
    pub run: Arc<str>,
    /// The station's next run monitor number when the run was asked to start
    /// (`hbs_runs::RunView::monitor_from`, MON-FIX2): within one engine session the next run can
    /// have the ended run's id, and a run monitor of that session and id with a smaller number is
    /// the ended run's.
    pub monitor_from: u64,
    /// The roles of the run's plan with the type each binds: the monitor draws a strip for a
    /// reading its type declares a level. `None` when no plan of the run's own bytes is known:
    /// the values are shown without strips.
    pub roles: Option<Arc<[(hbs_schema::Name, hbs_schema::TypeId)]>>,
    /// The run's state in the fixed words of the run state axis (`실행 중`, `정지 요청됨`, and
    /// at its end `끝남`, `정지 완료`, …, ux 3) with the severity of its icon. `None` while the
    /// composition knows none.
    pub state: Option<(hbs_schema::language::LocalizedText, Severity)>,
}

impl RunFacts {
    /// These can be the facts of the run whose values `shown` are (MON-FIX2): the engine session
    /// and the id are the run's, and the station opened the monitor after the run was asked to
    /// start (`RunMonitor::is_of`).
    fn of(&self, shown: &RunMonitor) -> bool {
        shown.is_of(self.generation, &self.run, self.monitor_from)
    }
}

/// The monitor's head (FX-SIMMON): whose values it shows, a bench connection or a simulation
/// run with its state, and the severity of its icon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorHead {
    pub text: SharedString,
    pub severity: Severity,
}

/// Whose values a set of rows shows (MON-FIX): the engine session, the session the batches
/// name and the station's number of a run monitor. A run id and a bench connection number repeat
/// across engine sessions, and a run id within one after a run finished, so the session the
/// batches name alone does not tell two runs apart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Whose {
    generation: u64,
    session: Option<MonitorSession>,
    opened: u64,
}
impl Whose {
    /// Whose values the station shows: a run's by its engine session, a bench connection's by the
    /// station's (the bench monitor is the current engine session's).
    fn shown(state: &hbs_station::StationSnapshot) -> Self {
        let (generation, monitor) = match state.monitor() {
            ShownMonitor::Run(run) => (run.generation, &run.monitor),
            ShownMonitor::Bench(monitor) => (state.generation, monitor),
        };
        Self {
            generation,
            session: monitor.session.clone(),
            opened: monitor.opened,
        }
    }
}

// Relative shares of the six text columns; the numeric strip fills the remaining width.
const MONITOR_WIDTHS: [f32; 6] = [0.16, 0.14, 0.16, 0.12, 0.22, 0.09];

pub struct MonitorPanel {
    list: Entity<VirtualList>,
    rows: Rc<RefCell<Arc<[Row]>>>,
    snapshot: Arc<MonitorSnapshot>,
    /// Whose values `snapshot` and the rows are: rows of another's never stay (MON-FIX).
    whose: Whose,
    station: Option<Entity<Station>>,
    registry: Option<Arc<RegistrySnapshot>>,
    form: Option<form::Controls>,
    levels: Arc<series::Levels>,
    preparing: bool,
    look: Entity<UiAppearance>,
    tab: isize,
    visible: bool,
    attempted: Option<u64>,
    /// What the panel said after an event (a refusal of the station, a manual request that
    /// changed, a field that refused a text), kept as said and drawn in the window's language of
    /// the moment (review I9, ACC-7.25).
    message: Option<Said>,
    out: Option<Arc<std::path::Path>>,
    subscription: Option<Subscription>,
    authority: Option<Arc<hbs_station::StationSnapshot>>,
    /// The simulation run the composition last told of ([`MonitorPanel::set_run`]).
    run: Option<RunFacts>,
    /// The last facts of the run whose values were shown when another run's facts came, with the
    /// station's number of the run monitor they were shown with: they stay with those values (its
    /// end words, its strips) until the monitor shows another run monitor (FX-SIMMON fix F2,
    /// MON-FIX2).
    kept: Option<(RunFacts, u64)>,
    head: Option<MonitorHead>,
    docked_header: bool,
    table_scroll: gpui::ScrollHandle,
    table_bar: hbs_ui::scrollbar::Scrollbar,
    /// The chosen row's details: at most 30 % of the panel, longer words scroll them with the
    /// kit's vertical bar (BB3-UI F1, `ux.md` 4).
    details_scroll: gpui::ScrollHandle,
    details_bar: hbs_ui::scrollbar::Scrollbar,
    /// The manual results of the bench connection (UXR-C4) and the list that draws them under
    /// the manual line.
    manual_rows: Rc<RefCell<Arc<[ManualRow]>>>,
    manual_list: Entity<VirtualList>,
}
impl MonitorPanel {
    pub fn new(look: Entity<UiAppearance>, tab: isize, cx: &mut Context<Self>) -> Self {
        let lang = look.read(cx).snapshot().language;
        let table_scroll = gpui::ScrollHandle::new();
        let details_scroll = gpui::ScrollHandle::new();
        let rows = Rc::new(RefCell::new(Arc::<[Row]>::default()));
        let visible = rows.clone();
        let row_look = look.clone();
        let list = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                lang.label("No observations to display", "표시할 관측 없음"),
                look.clone(),
                tab,
                move |i, style, _, _| {
                    let guard = visible.borrow();
                    let mut row = div()
                        .size_full()
                        .flex()
                        .items_center()
                        .border_b_1()
                        .border_color(style.theme.color(hbs_ui::theme::Token::BorderVariant));
                    if let Some(r) = guard.get(i) {
                        if let Some(cells) = &r.cells {
                            for (j, cell) in cells.iter().enumerate() {
                                let text = hbs_ui::TruncatedLabel::new(
                                    ("monitor-cell", i * 6 + j),
                                    cell.clone(),
                                    row_look.clone(),
                                )
                                .with_tooltip(r.label.clone());
                                row = row.child(
                                    div()
                                        .min_w_0()
                                        .px(gpui::px(style.metrics.space()))
                                        .w(gpui::relative(MONITOR_WIDTHS[j]))
                                        .child(if j == 1 { text.code() } else { text }),
                                );
                            }
                        } else {
                            row = row.child(hbs_ui::TruncatedLabel::new(
                                ("monitor-note", i),
                                r.label.clone(),
                                row_look.clone(),
                            ));
                        }

                        if let Some(series) = &r.strip {
                            row = row.child(
                                div()
                                    .ml(gpui::px(style.metrics.space()))
                                    .debug_selector(move || format!("monitor-strip-{i}"))
                                    .flex_1()
                                    .min_w_0()
                                    .h(gpui::px(style.metrics.row_height()))
                                    .child(StripChart::new(series.clone()).element(style)),
                            );
                        }
                    }
                    row.into_any_element()
                },
                cx,
            );
            // More readings than the table's height scroll with the kit's bar (BB3-UI F1).
            list.set_scrollbar(true, cx);
            list
        });
        let manual_rows = Rc::new(RefCell::new(Arc::<[ManualRow]>::default()));
        let manual_list = manual_results_list(manual_rows.clone(), &look, tab + MANUAL_TAB, cx);
        cx.subscribe(&list, |_, _, _: &hbs_ui::list::ListSelection, cx| {
            cx.notify()
        })
        .detach();
        let mut prior = lang;
        cx.observe(&look, move |panel, look, cx| {
            let language = look.read(cx).snapshot().language;
            if language != prior {
                prior = language;
                panel.list.update(cx, |l, cx| {
                    l.set_empty_label(
                        language.label("No observations to display", "표시할 관측 없음"),
                        cx,
                    )
                });
                panel.set_snapshot_inner(panel.snapshot.clone(), panel.whose.clone(), cx);
            }
        })
        .detach();
        Self {
            list,
            rows,
            snapshot: Arc::default(),
            whose: Whose::default(),
            levels: Arc::default(),
            station: None,
            registry: None,
            form: None,
            preparing: false,
            look,
            tab,
            visible: false,
            attempted: None,
            message: None,
            out: None,
            subscription: None,
            authority: None,
            run: None,
            kept: None,
            head: None,
            docked_header: false,
            table_bar: hbs_ui::scrollbar::Scrollbar::new(
                hbs_ui::scrollbar::ScrollAxis::Horizontal,
                table_scroll.clone(),
            ),
            table_scroll,
            details_bar: hbs_ui::scrollbar::Scrollbar::new(
                hbs_ui::scrollbar::ScrollAxis::Vertical,
                details_scroll.clone(),
            ),
            details_scroll,
            manual_rows,
            manual_list,
        }
    }
    /// The rows of the bench connection's manual results, as drawn under the manual line
    /// (UXR-C4): the newest result first.
    pub fn manual_rows(&self) -> Arc<[ManualRow]> {
        self.manual_rows.borrow().clone()
    }
    /// The list that draws them.
    pub fn manual_list(&self) -> Entity<VirtualList> {
        self.manual_list.clone()
    }
    /// Other rows are other results or other words of them: no row stays chosen across them.
    pub(crate) fn set_manual_rows(&mut self, rows: Vec<ManualRow>, cx: &mut Context<Self>) {
        if **self.manual_rows.borrow() == *rows {
            return;
        }
        let count = rows.len();
        *self.manual_rows.borrow_mut() = rows.into();
        self.manual_list.update(cx, |list, cx| {
            list.clear_selection(cx);
            list.set_count(count, cx);
        });
    }
    /// What the composition knows of the simulation run it last started (FX-SIMMON): the
    /// monitor of that run draws strips from its plan's role types and names its state in its
    /// head. Facts of another run do not apply to the run monitor shown; the facts of the run
    /// shown stay with its values when another run's come, until the monitor shows another
    /// run monitor (the next run's first batch). `None` while the composition knows no simulation
    /// run's facts, as while a run it started has no id yet (MON-FIX2: the ended run's facts then
    /// stay with its own run monitor only, and never head the next run's first batch when it
    /// comes before the next run's facts).
    pub fn set_run(&mut self, facts: Option<RunFacts>, w: &mut Window, cx: &mut Context<Self>) {
        if self.run == facts {
            return;
        }
        let shown = self.shown_run(cx);
        let of_shown = |f: &RunFacts| shown.as_ref().is_some_and(|run| f.of(run));
        if let Some(old) = self.run.take()
            && let Some(run) = &shown
            && old.of(run)
            && !facts.as_ref().is_some_and(of_shown)
        {
            self.kept = Some((old, run.monitor.opened));
        }
        self.run = facts;
        self.authority = None;
        self.station_changed(w, cx);
    }
    /// The head as made last: whose values the monitor shows. `None` while it shows none.
    pub fn head(&self) -> Option<&MonitorHead> {
        self.head.as_ref()
    }
    /// The run monitor whose values the station shows, if a run's.
    fn shown_run(&self, cx: &App) -> Option<RunMonitor> {
        let state = self.station.as_ref()?.read(cx).snapshot();
        match state.monitor() {
            ShownMonitor::Run(run) => Some(run.clone()),
            ShownMonitor::Bench(_) => None,
        }
    }
    /// The facts the composition gave of the run `shown`, when they are that run's: the newest
    /// facts, or the kept ones of the run monitor shown before them.
    fn facts_of(&self, shown: &RunMonitor) -> Option<&RunFacts> {
        self.run
            .as_ref()
            .filter(|f| f.of(shown))
            .or_else(|| self.kept_of(shown))
    }
    /// The kept facts, when `shown` is the run monitor they were kept with.
    fn kept_of(&self, shown: &RunMonitor) -> Option<&RunFacts> {
        self.kept
            .as_ref()
            .filter(|(f, opened)| f.of(shown) && shown.monitor.opened == *opened)
            .map(|(f, _)| f)
    }
    pub fn bind(&mut self, station: Entity<Station>, w: &mut Window, cx: &mut Context<Self>) {
        let mut previous = self.look.read(cx).snapshot().language;
        cx.observe_in(&self.look, w, move |panel, look, w, cx| {
            let next = look.read(cx).snapshot().language;
            if next != previous {
                previous = next;
                panel.authority = None;
                panel.station_changed(w, cx);
                panel.rebuild_form(w, cx);
            }
        })
        .detach();
        self.form = Some(form::Controls::new(self.look.clone(), self.tab + 1, w, cx));
        self.subscription = Some(
            cx.subscribe_in(&station, w, |v, _, e: &StationEvent, w, cx| {
                if matches!(e, StationEvent::Changed(_)) {
                    v.station_changed(w, cx);
                }
            }),
        );
        self.station = Some(station);
        self.station_changed(w, cx);
    }
    pub fn set_visible(&mut self, visible: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.visible == visible {
            return;
        }
        self.visible = visible;
        if visible {
            self.attempted = None;
            self.station_changed(w, cx);
        }
    }
    pub fn set_inputs(
        &mut self,
        registry: Option<Arc<RegistrySnapshot>>,
        out: Option<Arc<std::path::Path>>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.registry.as_ref().map(|r| (&r.content, r.generation))
            == registry.as_ref().map(|r| (&r.content, r.generation))
            && self.out == out
        {
            return;
        }
        self.registry = registry;
        self.out = out;
        self.authority = None;
        self.station_changed(w, cx);
    }
    fn station_changed(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        if !self.visible {
            return;
        }
        let Some(station) = self.station.clone() else {
            return;
        };
        let state = station.read(cx).snapshot();
        let bench = &state.bench;
        let previous = self.authority.replace(state.clone());
        let same = previous.as_ref().is_some_and(|old| {
            if old.generation != state.generation {
                return false;
            }
            // Whose values are shown (FX-SIMMON): the session and, for a run, which run.
            let same_session = match (old.monitor(), state.monitor()) {
                (ShownMonitor::Run(a), ShownMonitor::Run(b)) => {
                    a.generation == b.generation
                        && a.run == b.run
                        && a.monitor.opened == b.monitor.opened
                }
                (ShownMonitor::Bench(_), ShownMonitor::Bench(_)) => true,
                _ => false,
            };
            let old = &old.bench;
            same_session
                && old.connection == bench.connection
                && old.pending == bench.pending
                && match (&old.error, &bench.error) {
                    (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                    (None, None) => true,
                    _ => false,
                }
                && old.stale == bench.stale
                && old.selection_changed == bench.selection_changed
                && old.halted_position() == bench.halted_position()
                && match (&old.observation, &bench.observation) {
                    (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                    (None, None) => true,
                    _ => false,
                }
                && Arc::ptr_eq(&old.manual_results, &bench.manual_results)
        });
        let shown = state.monitor();
        // Kept facts go once the monitor shows another run monitor than theirs.
        if !matches!(shown, ShownMonitor::Run(run) if self.kept_of(run).is_some()) {
            self.kept = None;
        }
        let mut changed = false;
        if !same {
            let levels = match (shown, &self.registry) {
                (ShownMonitor::Bench(_), Some(registry)) => bench
                    .observation
                    .as_ref()
                    .map(|report| reading_levels(report, &registry.registry))
                    .unwrap_or_default(),
                (ShownMonitor::Run(run), Some(registry)) => self
                    .facts_of(run)
                    .and_then(|f| f.roles.as_deref())
                    .map(|roles| run_levels(roles, &registry.registry))
                    .unwrap_or_default(),
                (_, None) => series::Levels::new(),
            };
            changed = *self.levels != levels;
            if changed {
                self.levels = Arc::new(levels);
            }
            self.rebuild_form(w, cx);
        }
        self.head = head(lang, shown, bench.connection, |run| self.facts_of(run));
        let monitor = shown.snapshot().clone();
        let whose = Whose::shown(&state);
        if changed || !Arc::ptr_eq(&monitor, &self.snapshot) || whose != self.whose {
            self.set_snapshot_inner(monitor, whose, cx);
        }
        if let Some(id) = bench.connection
            && self.attempted != Some(id)
            && bench.observing != Some(id)
            && bench.current_observation().is_some()
            && bench.pending.is_none()
        {
            self.attempted = Some(id);
            if let Err(e) = station.update(cx, |s, cx| s.request_bench(BenchRequest::Observe, cx)) {
                self.message = Some(Said::Both(hbs_schema::language::LocalizedText::render(
                    |language| e.message_in(language),
                )));
            }
        }
        cx.notify();
    }
    /// Shows `snapshot` as the values of the session they are now: the same engine session's,
    /// with the session and the run monitor's number the snapshot gives.
    pub fn set_snapshot(&mut self, snapshot: Arc<MonitorSnapshot>, cx: &mut Context<Self>) {
        if !Arc::ptr_eq(&self.snapshot, &snapshot) {
            let whose = Whose {
                generation: self.whose.generation,
                session: snapshot.session.clone(),
                opened: snapshot.opened,
            };
            self.set_snapshot_inner(snapshot, whose, cx);
        }
    }
    /// Rows of the values of another than `whose` are taken off at once, before the rows of
    /// `snapshot` are made in the background (MON-FIX): the list never shows one session's
    /// values under the head of another, not even for the frames the new rows take.
    fn set_snapshot_inner(
        &mut self,
        snapshot: Arc<MonitorSnapshot>,
        whose: Whose,
        cx: &mut Context<Self>,
    ) {
        let lang = self.look.read(cx).snapshot().language;
        if self.whose != whose {
            *self.rows.borrow_mut() = Arc::from([]);
            self.list.update(cx, |l, cx| l.set_count(0, cx));
            self.whose = whose;
        }
        self.snapshot = snapshot;
        if self.preparing {
            return;
        }
        self.preparing = true;
        let snapshot = self.snapshot.clone();
        let whose = self.whose.clone();
        let levels = self.levels.clone();
        let generation = self.authority.as_ref().map(|s| s.generation);
        let source = snapshot.clone();
        let kinds = levels.clone();
        let task =
            cx.background_spawn(
                async move { Arc::<[Row]>::from(series::rows(lang, &source, &kinds)) },
            );
        cx.spawn(async move |view, cx| {
            let rows = task.await;
            let _ = view.update(cx, |v, cx| {
                v.preparing = false;
                if v.look.read(cx).snapshot().language == lang
                    && v.whose == whose
                    && generation == v.authority.as_ref().map(|s| s.generation)
                    && Arc::ptr_eq(&levels, &v.levels)
                {
                    let count = rows.len();
                    let changed = v.list.read(cx).selected().is_some_and(|i| {
                        let previous = v.rows.borrow();
                        match (previous.get(i), rows.get(i)) {
                            (Some(old), Some(new)) => match (&old.cells, &new.cells) {
                                (Some(a), Some(b)) => a[0] != b[0],
                                _ => old.label != new.label,
                            },
                            _ => true,
                        }
                    });
                    let old = std::mem::replace(&mut *v.rows.borrow_mut(), rows);
                    cx.background_spawn(async move { drop(old) }).detach();
                    v.list.update(cx, |l, cx| {
                        if changed {
                            l.clear_selection(cx);
                        }
                        l.set_count(count, cx);
                    });
                }
                if v.look.read(cx).snapshot().language != lang
                    || !Arc::ptr_eq(&snapshot, &v.snapshot)
                    || v.whose != whose
                    || !Arc::ptr_eq(&levels, &v.levels)
                    || generation != v.authority.as_ref().map(|s| s.generation)
                {
                    v.set_snapshot_inner(v.snapshot.clone(), v.whose.clone(), cx);
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub fn snapshot(&self) -> &Arc<MonitorSnapshot> {
        &self.snapshot
    }
    pub fn rows(&self) -> Arc<[Row]> {
        self.rows.borrow().clone()
    }
}
impl Focusable for MonitorPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.list.focus_handle(cx)
    }
}
struct MonitorHeader {
    panel: Entity<MonitorPanel>,
    _changed: gpui::Subscription,
}
impl Render for MonitorHeader {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().children(self.panel.read(cx).head_element(cx))
    }
}
impl MonitorPanel {
    pub fn header_tools(&mut self, cx: &mut Context<Self>) -> gpui::AnyView {
        self.docked_header = true;
        let panel = cx.entity();
        cx.notify();
        cx.new(|cx| MonitorHeader {
            _changed: cx.observe(&panel, |_, _, cx| cx.notify()),
            panel,
        })
        .into()
    }
    fn head_element(&self, cx: &gpui::App) -> Option<gpui::AnyElement> {
        self.head.as_ref().and_then(|head| {
            let (icon, tone) = match head.severity {
                Severity::Info => (hbs_ui::icons::Icon::Info, hbs_ui::StatusTone::Info),
                Severity::Success => (hbs_ui::icons::Icon::Success, hbs_ui::StatusTone::Success),
                Severity::Warning => (hbs_ui::icons::Icon::Warning, hbs_ui::StatusTone::Warning),
                Severity::Error => (hbs_ui::icons::Icon::Error, hbs_ui::StatusTone::Error),
            };
            let effect = self.form.as_ref().and_then(|f| f.effect_label());
            hbs_ui::StatusLabel::new(head.text.clone(), icon, tone, self.look.clone())
                .ok()
                .map(|label| {
                    let style = self.look.read(cx).snapshot();
                    div()
                        .flex()
                        .items_center()
                        .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                        .child(label.chip())
                        .children(effect.map(|word| {
                            div()
                                .text_size(gpui::px(style.metrics.secondary_size()))
                                .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                                .child(word.clone())
                        }))
                        .into_any_element()
                })
        })
    }
}
impl Render for MonitorPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The head is a status: icon and words (ux.md 3).
        let head = (!self.docked_header)
            .then(|| self.head_element(cx))
            .flatten();
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let selected = self
            .list
            .read(cx)
            .selected()
            .and_then(|i| self.rows.borrow().get(i).map(|r| r.label.clone()));
        if selected.is_none() {
            self.details_bar.clear();
        }
        div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .children(head)
            .child(
                div()
                    .relative()
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("monitor-table")
                            .debug_selector(|| "monitor-viewport".into())
                            .h_full()
                            .track_scroll(&self.table_scroll)
                            .min_h_0()
                            .w_full()
                            .overflow_x_scroll()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .h_full()
                                    .min_w(gpui::px(style.metrics.rem_pixels(TABLE_MIN_WIDTH_REM)))
                                    .w_full()
                                    .child(
                                        style
                                            .table_header(hbs_ui::table::TableHeaderStyle::Readings)
                                            .px(style.metrics.start_line())
                                            .children(
                                                [
                                                    lang.label("Role.read.field", "역할.읽기.필드"),
                                                    lang.label("Value", "값"),
                                                    lang.label("Origin", "출처"),
                                                    lang.label("Source", "원천"),
                                                    lang.label("Clock · Interval", "시계 · 구간"),
                                                    lang.label("Age", "나이"),
                                                ]
                                                .into_iter()
                                                .zip(MONITOR_WIDTHS)
                                                .map(|(title, width)| {
                                                    div()
                                                        .min_w_0()
                                                        .w(gpui::relative(width))
                                                        .px(gpui::px(style.metrics.space()))
                                                        .child(hbs_ui::painted_text(title))
                                                }),
                                            )
                                            .child(
                                                div().pl(gpui::px(style.metrics.space())).child(
                                                    hbs_ui::painted_text(lang.label("Strip", "띠")),
                                                ),
                                            ),
                                    )
                                    .child(div().min_h_0().flex_1().child(self.list.clone())),
                            ),
                    )
                    .child(self.table_bar.element(style)),
            )
            .children(selected.map(|text| {
                // Words longer than the details' 30 % scroll them with the kit's bar.
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .max_h(gpui::relative(0.3))
                    .child(
                        style
                            .section(lang.label("Details", "상세"))
                            .id("monitor-details")
                            .debug_selector(|| "monitor-details".into())
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.details_scroll)
                            .child(hbs_ui::painted_text(text)),
                    )
                    .child(self.details_bar.element(style))
            }))
            .children(
                self.message.as_ref().map(|said| {
                    hbs_ui::painted_text(SharedString::from(said.text(lang).to_owned()))
                }),
            )
            .children(self.controls(cx))
            .children(self.manual_results(style))
    }
}
impl MonitorPanel {
    /// The manual results under the manual line: at most [`MANUAL_ROWS_SHOWN`] rows and 30 % of
    /// the panel high, more scroll with the kit's bar.
    fn manual_results(&self, style: hbs_ui::UiStyle) -> Option<gpui::Div> {
        let count = self.manual_rows.borrow().len();
        (count != 0).then(|| {
            div()
                .debug_selector(|| "manual-results".into())
                .flex_shrink_0()
                .w_full()
                .h(gpui::px(
                    style.metrics.row_height() * count.min(MANUAL_ROWS_SHOWN) as f32,
                ))
                .max_h(gpui::relative(0.3))
                .child(self.manual_list.clone())
        })
    }
}

/// The rows of the manual results drawn before they scroll. A code constant, not a setting.
const MANUAL_ROWS_SHOWN: usize = 6;

/// The manual results' place in the panel's Tab order, after the manual form's fields.
const MANUAL_TAB: isize = 40;

/// The list of the manual results: the readings table's columns without a strip, a row's whole
/// words in its tooltip and on Ctrl+C.
fn manual_results_list(
    rows: Rc<RefCell<Arc<[ManualRow]>>>,
    look: &Entity<UiAppearance>,
    tab: isize,
    cx: &mut Context<MonitorPanel>,
) -> Entity<VirtualList> {
    let (drawn, copied, row_look) = (rows.clone(), rows, look.clone());
    cx.new(|cx| {
        let mut list = VirtualList::new(
            0,
            SharedString::default(),
            look.clone(),
            tab,
            move |i, style, _, _| {
                let mut row = div()
                    .size_full()
                    .flex()
                    .items_center()
                    .border_b_1()
                    .border_color(style.theme.color(hbs_ui::theme::Token::BorderVariant));
                let guard = drawn.borrow();
                let Some(r) = guard.get(i) else {
                    return row.into_any_element();
                };
                let cell = |id: usize, text: SharedString| {
                    hbs_ui::TruncatedLabel::new(("manual-result", id), text, row_look.clone())
                        .with_tooltip(r.label.clone())
                };
                match &r.cells {
                    Some(cells) => {
                        for (j, text) in cells.iter().enumerate() {
                            let label = cell(i * 6 + j, text.clone());
                            row = row.child(
                                div()
                                    .min_w_0()
                                    .px(gpui::px(style.metrics.space()))
                                    .w(gpui::relative(MONITOR_WIDTHS[j]))
                                    .child(if r.value && j == 1 {
                                        label.code()
                                    } else {
                                        label
                                    }),
                            );
                        }
                    }
                    None => {
                        row = row.child(
                            div()
                                .min_w_0()
                                .px(gpui::px(style.metrics.space()))
                                .child(cell(i * 6, r.label.clone())),
                        );
                    }
                }
                row.into_any_element()
            },
            cx,
        );
        list.set_scrollbar(true, cx);
        list.set_copy_text(move |i, _| copied.borrow().get(i).map(|r| r.label.clone()));
        list
    })
}

/// The level readings of a bench connection's roles and the verification the engine's
/// observation gives for each reading's capability on the device its role is wired to: both
/// from `hbs_station::monitor::bench_readings`, the one finder the run panel uses too (FU-RUN2;
/// the role's type by its `role_type` evidence and the registry, the reading's group, the
/// device's evidence). A role typed twice keeps its last type's readings. The words of the level
/// are `hbs_station::monitor::reading_text_in`'s.
fn reading_levels(
    report: &hbs_station::BenchObservation,
    registry: &hbs_catalog::Registry,
) -> series::Levels {
    hbs_station::monitor::bench_readings(report, registry)
        .map(|r| {
            (
                (r.role.to_owned(), r.reading.name.as_str().to_owned()),
                series::ReadingInfo {
                    level: r.reading.class == ReadingClass::Level,
                    verification: r.verification.cloned(),
                },
            )
        })
        .collect()
}

/// The level readings of a simulation run's roles (FX-SIMMON): each role's type, by the exact
/// version its plan binds, declares which of its readings are levels. The run's values have no
/// verification level (their source is the simulation).
fn run_levels(
    roles: &[(hbs_schema::Name, hbs_schema::TypeId)],
    registry: &hbs_catalog::Registry,
) -> series::Levels {
    let mut levels = series::Levels::new();
    for (role, id) in roles {
        let Some(t) = registry.type_by_id(id) else {
            continue;
        };
        for r in &t.readings {
            levels.insert(
                (role.as_str().into(), r.name.as_str().into()),
                series::ReadingInfo {
                    level: r.class == ReadingClass::Level,
                    verification: None,
                },
            );
        }
    }
    levels
}

/// The head of the values `shown` (FX-SIMMON): `벤치 연결 <n>` for a bench connection's, with
/// `연결 안 됨` (the fixed word) once that connection is not the station's open one
/// (`connection`): the engine closed it, and its values stay until another session's (FU-RUN);
/// `시뮬레이션 실행 <run>` for a run's, with its state in the run's words when the composition
/// gave that run's facts. No head while no session sent values.
fn head<'a>(
    lang: hbs_ui::UiLanguage,
    shown: ShownMonitor<'a>,
    connection: Option<u64>,
    facts: impl FnOnce(&'a RunMonitor) -> Option<&'a RunFacts>,
) -> Option<MonitorHead> {
    match shown {
        ShownMonitor::Bench(monitor) => match monitor.session.as_ref()? {
            MonitorSession::Bench(n) => {
                let mut text = hbs_ui::ui_format!(lang, "Bench connection {n}", "벤치 연결 {n}");
                if connection != Some(*n) {
                    text.push_str(" · ");
                    text.push_str(
                        hbs_schema::language::StatusWord::Disconnected.label_with(lang.labels()),
                    );
                }
                Some(MonitorHead {
                    text: text.into(),
                    severity: Severity::Info,
                })
            }
            MonitorSession::Run(_) => None,
        },
        ShownMonitor::Run(run) => {
            let stage = hbs_schema::language::StatusWord::SimulationRun.label_with(lang.labels());
            let mut text = format!("{stage} {}", run.run);
            let mut severity = Severity::Info;
            if let Some((words, level)) = facts(run).and_then(|f| f.state.as_ref()) {
                text.push_str(" · ");
                text.push_str(words.text(schema_language(lang)));
                severity = *level;
            }
            Some(MonitorHead {
                text: text.into(),
                severity,
            })
        }
    }
}

/// The readings table's narrowest width in rem, under which it scrolls: a table width, not a
/// spacing step.
const TABLE_MIN_WIDTH_REM: f32 = 44.;

#[cfg(test)]
#[path = "../tests/levels/verification.rs"]
mod verification_tests;

#[cfg(test)]
#[path = "../tests/session/mod.rs"]
mod session_tests;

/// The language of the station's texts for the panel's language.
/// A message line in both languages, `make` in each (review I9, ACC-7.25): the panel keeps the
/// pair and draws the half of the window's language of the moment.
pub(crate) fn said(make: impl Fn(hbs_ui::UiLanguage) -> String) -> Said {
    Said::Both(hbs_schema::language::LocalizedText::render(|language| {
        make(match language {
            hbs_schema::language::Language::English => hbs_ui::UiLanguage::English,
            hbs_schema::language::Language::Korean => hbs_ui::UiLanguage::Korean,
        })
    }))
}
/// A message line kept from the event that made it (review I9, ACC-7.25).
#[derive(Clone, Debug)]
pub(crate) enum Said {
    /// In both languages: drawn in the window's language of the moment.
    Both(hbs_schema::language::LocalizedText),
    /// Words that come in one language only (a text input's `RenderFailed`): kept as made.
    Once(SharedString),
}
impl Said {
    /// The line in `lang`.
    pub(crate) fn text(&self, lang: hbs_ui::UiLanguage) -> &str {
        match self {
            Self::Both(text) => text.text(schema_language(lang)),
            Self::Once(text) => text,
        }
    }
}
pub(crate) fn schema_language(lang: hbs_ui::UiLanguage) -> hbs_schema::language::Language {
    lang.select(
        hbs_schema::language::Language::English,
        hbs_schema::language::Language::Korean,
    )
}

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_monitor_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(
            env!("CARGO_MANIFEST_DIR"),
            &[
                // a manual field's least width
                "FIELD_MIN_WIDTH",
                // a manual field's greatest width
                "FIELD_MAX_WIDTH",
                // the readings table's least width
                "TABLE_MIN_WIDTH_REM",
            ],
        );
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
