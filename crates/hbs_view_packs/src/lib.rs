//! Installed packs and explicitly chosen folders. The resident engine owns writes.
#[cfg(feature = "fixtures")]
pub mod fixtures;
mod manager;
mod problems;
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, Render, SharedString, Subscription,
    Window, div, prelude::*,
};
use hbs_catalog::{PackEntry, PackPlace, PackState, RegistrySnapshot};
use hbs_station::{Known, PackAction, PackOperation as Op, PackReport, Station};
use hbs_ui::{
    Button, InputTextStyle, TextInput, TextInputEvent, UiAppearance,
    list::{ListSelection, VirtualList},
};
use hbs_workspace::{ProjectFileState, Registries, RegistryEvent, RegistryState};
pub use manager::PackConfirmation;
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

#[derive(Clone)]
struct Item {
    label: SharedString,
    pack: Option<(usize, PackPlace)>,
}
fn state(lang: hbs_ui::UiLanguage, s: PackState) -> &'static str {
    match s {
        PackState::Product => {
            hbs_schema::language::StatusWord::ProductLocationVerified.label_with(lang.labels())
        }
        PackState::ProductUnverified => {
            hbs_schema::language::StatusWord::ProductLocationUnverified.label_with(lang.labels())
        }
        PackState::Development => {
            hbs_schema::language::StatusWord::InDevelopment.label_with(lang.labels())
        }
        PackState::Changed => {
            hbs_schema::language::StatusWord::ChangedSinceApproval.label_with(lang.labels())
        }
        PackState::NotEnabled => {
            hbs_schema::language::StatusWord::NotPermitted.label_with(lang.labels())
        }
        PackState::Enabled => {
            hbs_schema::language::StatusWord::ExplicitlyPermitted.label_with(lang.labels())
        }
    }
}
fn place_name(lang: hbs_ui::UiLanguage, place: PackPlace) -> &'static str {
    match place {
        PackPlace::Product => lang.label("Product", "제품"),
        PackPlace::User => lang.label("User", "사용자"),
        PackPlace::Project => lang.label("Project", "프로젝트"),
    }
}
pub struct PacksPanel {
    list: Entity<VirtualList>,
    rows: Rc<RefCell<Arc<[Item]>>>,
    registry: Option<Arc<RegistrySnapshot>>,
    look: Entity<UiAppearance>,
    tab: isize,
    controls: Option<manager::Controls>,
    station: Option<Entity<Station>>,
    registries: Option<Entity<Registries>>,
    project: Option<PathBuf>,
    subscriptions: Vec<Subscription>,
    report: Option<Arc<PackReport>>,
    details: Entity<VirtualList>,
    detail: Rc<RefCell<Arc<[SharedString]>>>,
    busy: bool,
    disabled: [bool; 5],
    disabled_reason: Option<SharedString>,
    next_prompt: u64,
    revision: u64,
    message: Option<SharedString>,
    /// The trust-record problem the message line shows, kept as a value so a language change
    /// words it again at once rather than at the next registry event.
    trust_shown: Option<hbs_workspace::StoreError>,
    after_reload: Option<(Option<PathBuf>, String)>,
    pending_read: Option<(u64, PackAction)>,
    confirmation: Option<PackConfirmation>,
}
impl PacksPanel {
    pub fn new(look: Entity<UiAppearance>, tab: isize, cx: &mut Context<Self>) -> Self {
        let lang = look.read(cx).snapshot().language;
        let rows = Rc::new(RefCell::new(Arc::<[Item]>::default()));
        let visible = rows.clone();
        let list = cx.new(|cx| {
            VirtualList::new(
                0,
                lang.label("No packs to display", "표시할 팩 없음"),
                look.clone(),
                tab,
                move |i, _, _, _| {
                    div()
                        .children(visible.borrow().get(i).map(|r| r.label.clone()))
                        .into_any_element()
                },
                cx,
            )
        });
        let detail = Rc::new(RefCell::new(Arc::<[SharedString]>::default()));
        let lines = detail.clone();
        let details = cx.new(|cx| {
            VirtualList::new(
                0,
                lang.label("No details for the selected pack", "선택한 팩의 상세 없음"),
                look.clone(),
                tab + 12,
                move |i, _, _, _| {
                    div()
                        .children(lines.borrow().get(i).cloned())
                        .into_any_element()
                },
                cx,
            )
        });
        let mut last = lang;
        cx.observe(&look, move |panel, look, cx| {
            let language = look.read(cx).snapshot().language;
            if language != last {
                let previous = last;
                last = language;
                panel.list.update(cx, |list, cx| {
                    list.set_empty_label(
                        language.label("No packs to display", "표시할 팩 없음"),
                        cx,
                    )
                });
                panel.details.update(cx, |list, cx| {
                    list.set_empty_label(
                        language.label("No details for the selected pack", "선택한 팩의 상세 없음"),
                        cx,
                    )
                });
                if let Some(reg) = panel.registry.clone() {
                    panel.project_registry(reg, cx);
                }
                if let Some(report) = panel.report.clone() {
                    panel.show_report((*report).clone(), cx);
                }
                // The trust-record line, if it is still the one shown, in the new language.
                if let Some(problem) = &panel.trust_shown {
                    let before = trust_line(previous, problem);
                    if panel.message.as_ref() == Some(&before) {
                        panel.message = Some(trust_line(language, problem));
                    }
                }
                panel.refresh_buttons(cx);
                cx.notify();
            }
        })
        .detach();
        Self {
            list,
            rows,
            registry: None,
            look,
            tab,
            controls: None,
            station: None,
            registries: None,
            project: None,
            subscriptions: vec![],
            report: None,
            details,
            detail,
            busy: false,
            disabled: [true; 5],
            disabled_reason: None,
            next_prompt: 0,
            revision: 0,
            message: None,
            trust_shown: None,
            after_reload: None,
            pending_read: None,
            confirmation: None,
        }
    }
    pub fn bind(
        &mut self,
        station: Entity<Station>,
        reg: Entity<Registries>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.controls = Some(manager::Controls::new(&self.look, self.tab + 1, w, cx));
        self.station = Some(station.clone());
        self.registries = Some(reg.clone());
        self.subscriptions.push(cx.subscribe_in(
            &reg,
            w,
            |v, _, RegistryEvent::Changed(s), w, cx| v.registry_event(s, w, cx),
        ));
        self.subscriptions.push(
            cx.subscribe(&station, |v, _, e: &hbs_station::StationEvent, cx| {
                v.station_event(e, cx)
            }),
        );
        self.subscriptions.push(cx.subscribe_in(
            &self.list,
            w,
            |v, _, e: &ListSelection, w, cx| {
                let lang = v.look.read(cx).snapshot().language;
                let item = v.rows.borrow().get(e.index).and_then(|r| r.pack);
                let path = item.and_then(|(i, place)| {
                    let pack = v.registry.as_ref()?.registry.packs().get(i)?;
                    v.registries.as_ref()?.read(cx).pack_folder(pack, place)
                });
                v.invalidate(cx);
                if let (Some(path), Some(c)) = (path, &v.controls) {
                    let Some(path) = path.to_str() else {
                        v.message = Some(
                            lang.label("UTF-8 pack path required", "UTF-8 팩 경로 필요")
                                .into(),
                        );
                        cx.notify();
                        return;
                    };
                    if let Err(e) = c.folder.update(cx, |f, cx| f.set_value(path, w, cx)) {
                        v.message = Some(e.message_in(lang).into());
                    }
                }
            },
        ));
        self.registry_event(&reg.read(cx).state(), w, cx);
    }
    fn registry_event(&mut self, s: &RegistryState, w: &mut Window, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        match s {
            RegistryState::Ready(r) => {
                self.project = match r.project_file() {
                    ProjectFileState::Read(file) => file.path.parent().map(Path::to_path_buf),
                    _ => None,
                };
                self.set_registry(Arc::new(r.snapshot().clone()), cx);
                let selection = self.after_reload.take();
                if r.trust_problem().is_none()
                    && let Some((project, folder)) = selection
                    && project == self.project
                    && let Some(c) = &self.controls
                {
                    if c.folder.read(cx).value() != folder
                        && let Err(e) = c
                            .folder
                            .update(cx, |edit, cx| edit.set_value(&folder, w, cx))
                    {
                        self.message = Some(e.message_in(lang).into());
                        cx.notify();
                        return;
                    }
                    cx.defer_in(w, move |v, _, cx| {
                        if !v.busy
                            && v.project == project
                            && v.controls
                                .as_ref()
                                .is_some_and(|c| c.folder.read(cx).value() == folder)
                        {
                            v.request(Op::Inspect, cx);
                        }
                    });
                }
                self.trust_shown = r.trust_problem().cloned();
                if let Some(problem) = r.trust_problem() {
                    let reason = problem.message_in(lang.select(
                        hbs_schema::language::Language::English,
                        hbs_schema::language::Language::Korean,
                    ));
                    self.message = Some(trust_text(lang, &reason));
                    cx.notify();
                }
            }
            other => {
                self.invalidate(cx);
                self.registry = None;
                self.project = None;
                self.list.update(cx, |l, cx| l.set_count(0, cx));
                self.message = Some(match other {
                    RegistryState::Loading { .. } => lang.label("Searching", "찾는 중").into(),
                    _ => lang
                        .label("Unknown registry state", "레지스트리 상태 알 수 없음")
                        .into(),
                });
                cx.notify();
            }
        }
    }
    pub fn set_registry(&mut self, reg: Arc<RegistrySnapshot>, cx: &mut Context<Self>) {
        if self.registry.as_ref().is_some_and(|r| Arc::ptr_eq(r, &reg)) {
            return;
        }
        self.invalidate(cx);
        self.list.update(cx, |l, cx| {
            l.clear_selection(cx);
            l.set_count(0, cx)
        });
        self.registry = Some(reg.clone());
        self.project_registry(reg, cx);
    }
    fn project_registry(&mut self, reg: Arc<RegistrySnapshot>, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let source = reg.clone();
        let work = cx.background_spawn(async move {
            let mut rows: Vec<_> = source
                .registry
                .packs()
                .iter()
                .enumerate()
                .flat_map(|(i, p)| {
                    p.places.iter().map(move |place| Item {
                        label: format!(
                            "{} {} · {} · {} · {} · {}",
                            p.id.as_str(),
                            p.version,
                            place_name(lang, *place),
                            state(lang, p.state),
                            p.license,
                            p.digest.as_str()
                        )
                        .into(),
                        pack: Some((i, *place)),
                    })
                })
                .collect();
            rows.extend(source.registry.problems().iter().map(|p| {
                Item {
                    label: hbs_ui::ui_format!(
                        lang,
                        "Registry · {}",
                        "레지스트리 · {}",
                        problems::label(lang, p)
                    )
                    .into(),
                    pack: None,
                }
            }));
            Arc::<[Item]>::from(rows)
        });
        cx.spawn(async move |v, cx| {
            let rows = work.await;
            let _ = v.update(cx, |v, cx| {
                if v.look.read(cx).snapshot().language == lang
                    && v.registry.as_ref().is_some_and(|r| Arc::ptr_eq(r, &reg))
                {
                    let n = rows.len();
                    *v.rows.borrow_mut() = rows;
                    v.list.update(cx, |l, cx| l.set_count(n, cx));
                    cx.notify();
                }
            });
        })
        .detach();
    }
    pub fn selected(&self, cx: &App) -> Option<&PackEntry> {
        let (i, _) = self
            .rows
            .borrow()
            .get(self.list.read(cx).selected()?)?
            .pack?;
        self.registry.as_ref()?.registry.packs().get(i)
    }
}
/// The message line of a trust record that cannot be read for `reason`, in `lang`.
fn trust_text(lang: hbs_ui::UiLanguage, reason: &str) -> SharedString {
    hbs_ui::ui_format!(
        lang,
        "Cannot read the grant · {reason}",
        "허용 기록을 읽지 못함 · {reason}"
    )
    .into()
}
/// The same line from the problem itself, in `lang`.
fn trust_line(lang: hbs_ui::UiLanguage, problem: &hbs_workspace::StoreError) -> SharedString {
    let model = lang.select(
        hbs_schema::language::Language::English,
        hbs_schema::language::Language::Korean,
    );
    trust_text(lang, &problem.message_in(model))
}
impl Focusable for PacksPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.list.focus_handle(cx)
    }
}
impl Render for PacksPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .child(div().min_h_0().flex_1().child(self.list.clone()))
            .children(self.controls_view(cx))
            .children(self.message.clone())
            .child(div().min_h_0().flex_1().child(self.details.clone()))
    }
}
