//! Live observations and explicit manual requests for the selected generation.
mod form;
mod series;
pub use form::{ManualFormFrame, MonitorPick, ScopeRequest, guard_effect};
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, Render, SharedString, Subscription,
    Window, div, prelude::*,
};
use hbs_catalog::{ReadingClass, RegistrySnapshot, TypeLookup};
use hbs_station::{
    BenchRequest, EvidenceKind, EvidenceValue, Known, Station, StationEvent,
    monitor::MonitorSnapshot,
};
use hbs_ui::{UiAppearance, debug_display::StripChart, list::VirtualList};
pub use series::Row;
use std::{cell::RefCell, rc::Rc, sync::Arc};

pub struct MonitorPanel {
    list: Entity<VirtualList>,
    rows: Rc<RefCell<Arc<[Row]>>>,
    snapshot: Arc<MonitorSnapshot>,
    station: Option<Entity<Station>>,
    registry: Option<Arc<RegistrySnapshot>>,
    form: Option<form::Controls>,
    levels: Arc<series::Levels>,
    preparing: bool,
    look: Entity<UiAppearance>,
    tab: isize,
    visible: bool,
    attempted: Option<u64>,
    message: Option<SharedString>,
    out: Option<Arc<std::path::Path>>,
    subscription: Option<Subscription>,
    authority: Option<Arc<hbs_station::StationSnapshot>>,
}
impl MonitorPanel {
    pub fn new(look: Entity<UiAppearance>, tab: isize, cx: &mut Context<Self>) -> Self {
        let lang = look.read(cx).snapshot().language;
        let rows = Rc::new(RefCell::new(Arc::<[Row]>::default()));
        let visible = rows.clone();
        let list = cx.new(|cx| {
            VirtualList::new(
                0,
                lang.label("No observations to display", "표시할 관측 없음"),
                look.clone(),
                tab,
                move |i, style, _, _| {
                    let guard = visible.borrow();
                    let mut row = div().flex().items_center().gap_2();
                    if let Some(r) = guard.get(i) {
                        row = row.child(r.label.clone());
                        if let Some(series) = &r.strip {
                            row = row.child(
                                div()
                                    .w(gpui::px(110.))
                                    .h(gpui::px(18.))
                                    .child(StripChart::new(series.clone()).element(style)),
                            );
                        }
                    }
                    row.into_any_element()
                },
                cx,
            )
        });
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
                panel.set_snapshot_inner(panel.snapshot.clone(), cx);
            }
        })
        .detach();
        Self {
            list,
            rows,
            snapshot: Arc::default(),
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
        }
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
            let old = &old.bench;
            old.connection == bench.connection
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
                && match (&old.last_manual, &bench.last_manual) {
                    (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                    (None, None) => true,
                    _ => false,
                }
        });
        let mut changed = false;
        if !same {
            let levels = match (&bench.observation, &self.registry) {
                (Some(report), Some(registry)) => reading_levels(lang, report, &registry.registry),
                _ => series::Levels::new(),
            };
            changed = *self.levels != levels;
            if changed {
                self.levels = Arc::new(levels);
            }
            self.rebuild_form(w, cx);
        }
        if changed || !Arc::ptr_eq(&bench.monitor, &self.snapshot) {
            self.set_snapshot_inner(bench.monitor.clone(), cx);
        }
        if let Some(id) = bench.connection
            && self.attempted != Some(id)
            && bench.observing != Some(id)
            && bench.current_observation().is_some()
            && bench.pending.is_none()
        {
            self.attempted = Some(id);
            if let Err(e) = station.update(cx, |s, cx| s.request_bench(BenchRequest::Observe, cx)) {
                self.message = Some(e.message_in(schema_language(lang)).into());
            }
        }
        cx.notify();
    }
    pub fn set_snapshot(&mut self, snapshot: Arc<MonitorSnapshot>, cx: &mut Context<Self>) {
        if !Arc::ptr_eq(&self.snapshot, &snapshot) {
            self.set_snapshot_inner(snapshot, cx);
        }
    }
    fn set_snapshot_inner(&mut self, snapshot: Arc<MonitorSnapshot>, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        if self.snapshot.session != snapshot.session {
            *self.rows.borrow_mut() = Arc::from([]);
            self.list.update(cx, |l, cx| l.set_count(0, cx));
        }
        self.snapshot = snapshot;
        if self.preparing {
            return;
        }
        self.preparing = true;
        let snapshot = self.snapshot.clone();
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
                    && v.snapshot.session == snapshot.session
                    && generation == v.authority.as_ref().map(|s| s.generation)
                    && Arc::ptr_eq(&levels, &v.levels)
                {
                    let count = rows.len();
                    let old = std::mem::replace(&mut *v.rows.borrow_mut(), rows);
                    cx.background_spawn(async move { drop(old) }).detach();
                    v.list.update(cx, |l, cx| l.set_count(count, cx));
                }
                if v.look.read(cx).snapshot().language != lang
                    || !Arc::ptr_eq(&snapshot, &v.snapshot)
                    || !Arc::ptr_eq(&levels, &v.levels)
                {
                    v.set_snapshot_inner(v.snapshot.clone(), cx);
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
impl Render for MonitorPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .children(self.controls(cx))
            .children(self.message.clone())
            .child(div().min_h_0().flex_1().child(self.list.clone()))
    }
}

fn reading_levels(
    lang: hbs_ui::UiLanguage,
    report: &hbs_station::BenchObservation,
    registry: &hbs_catalog::Registry,
) -> series::Levels {
    let mut levels = series::Levels::new();
    for e in &report.evidence {
        if e.kind == Known::Known(EvidenceKind::RoleType)
            && let (Some(role), Some(EvidenceValue::Text(name))) = (&e.subject.role, &e.requested)
            && let Some(name) = hbs_schema::TypeName::new(name)
            && let TypeLookup::Found(t) = registry.lookup(&name)
        {
            let device = report
                .channels
                .iter()
                .find(|c| c.role.as_ref() == Some(role))
                .and_then(|c| report.devices.iter().find(|d| d.device == c.device));
            for r in &t.readings {
                let cap = r.group.as_ref().map_or("base", hbs_schema::Name::as_str);
                let verification = device
                    .and_then(|d| {
                        d.evidence.iter().find(|e| {
                            e.kind == Known::Known(EvidenceKind::Verification)
                                && e.subject.name.as_deref() == Some(cap)
                        })
                    })
                    .and_then(|e| e.observed.as_ref())
                    .and_then(|v| {
                        if let EvidenceValue::Text(raw) = v {
                            Some(raw)
                        } else {
                            None
                        }
                    });
                let verification = match verification.map(String::as_str) {
                    Some("declared") => hbs_schema::language::StatusWord::Declared
                        .label_with(lang.labels())
                        .into(),
                    Some("self_simulated") => lang
                        .label("Matches own simulation", "자기 시뮬레이션과 일치")
                        .into(),
                    Some(raw) => format!(
                        "{} {raw}",
                        hbs_schema::language::StatusWord::ValueUnknownToThisVersion
                            .label_with(lang.labels())
                    ),
                    None => lang
                        .label("Verification level unknown", "검증 수준 알 수 없음")
                        .into(),
                };
                levels.insert(
                    (role.clone(), r.name.as_str().into()),
                    series::ReadingInfo {
                        level: r.class == ReadingClass::Level,
                        verification,
                    },
                );
            }
        }
    }
    levels
}

#[cfg(test)]
#[path = "../tests/levels/verification.rs"]
mod verification_tests;

/// The language of the station's texts for the panel's language.
pub(crate) fn schema_language(lang: hbs_ui::UiLanguage) -> hbs_schema::language::Language {
    lang.select(
        hbs_schema::language::Language::English,
        hbs_schema::language::Language::Korean,
    )
}
