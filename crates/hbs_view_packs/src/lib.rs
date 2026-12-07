//! Installed packs and explicitly chosen folders. The resident engine owns writes.
#[cfg(feature = "fixtures")]
pub mod fixtures;
// Package UXR-W3O: what changed since a pack was allowed, and the conformance test.
mod conformance;
mod manager;
mod problems;
// Package UXR-W3H: the bench setup wizard's template request and allow entry.
mod wizard;
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, Render, SharedString, Subscription,
    Window, div, prelude::*,
};
use hbs_catalog::{PackEntry, PackPlace, PackState, RegistrySnapshot};
use hbs_schema::language::{Language, LocalizedText};
use hbs_station::{Known, PackAction, PackOperation as Op, PackReport, Station};
use hbs_ui::{
    Button, InputTextStyle, TextInput, TextInputEvent, TruncatedLabel, UiAppearance,
    icons::Icon,
    list::{ListMenuChosen, ListMenuRequested, ListSelection, VirtualList},
};
use hbs_workspace::{ProjectFileState, Registries, RegistryEvent, RegistryState};
pub use manager::PackConfirmation;
/// The words the pack manager shows of a pack's state and of a registry problem, for an AI
/// operation that answers what the manager shows (package AIC-F fix round 2, H2).
pub use problems::{fact_label as registry_problem_fact_in, label as registry_problem_text_in};
pub use state as pack_state_text_in;
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};
pub use wizard::{AllowReady, TemplateAnswer};

#[derive(Clone)]
struct Item {
    columns: Option<(SharedString, SharedString, SharedString)>,
    label: SharedString,
    /// The icon of the state the row says (FR-UXB-10): its pack state, or a registry problem.
    icon: Option<Icon>,
    pack: Option<(usize, PackPlace)>,
}
/// One drawn line of the selected pack's detail, with the icon of a state it says.
#[derive(Clone, Debug)]
struct DetailLine {
    field: Option<(SharedString, SharedString)>,
    text: SharedString,
    icon: Option<Icon>,
    heading: bool,
    /// The button at the line's end (package UXR-W3O).
    button: Option<RowButton>,
}
/// A button in the detail list: the conformance test at the head of the drivers and their
/// levels, and the allowing again at the end of what changed since the pack was allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowButton {
    Test,
    AllowAgain,
}
impl RowButton {
    /// The operation it asks, through the same request as that operation's other buttons.
    fn op(self) -> Op {
        match self {
            Self::Test => Op::Test,
            Self::AllowAgain => Op::Enable,
        }
    }
}
/// The icon of a pack state: a pack that runs as permitted is information, every other state
/// is a warning (ux.md 3: the state words are not alone; a pack not permitted must not look
/// like a permitted one).
fn state_icon(s: PackState) -> Icon {
    match s {
        PackState::Product | PackState::Enabled => Icon::Info,
        PackState::ProductUnverified
        | PackState::Development
        | PackState::Changed
        | PackState::NotEnabled => Icon::Warning,
    }
}
/// A list or detail row: the icon of its state beside its words. The row carries the kit's
/// status selector, `status:<icon file>:<words>`, for windowless tests.
fn icon_row(
    id: (&'static str, usize),
    text: SharedString,
    icon: Option<Icon>,
    style: hbs_ui::UiStyle,
    look: &Entity<UiAppearance>,
) -> gpui::AnyElement {
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
        .when_some(icon, |row, icon| {
            let token = match icon {
                Icon::Warning => hbs_ui::theme::Token::Warning,
                Icon::Error => hbs_ui::theme::Token::Error,
                Icon::Success => hbs_ui::theme::Token::Success,
                _ => hbs_ui::theme::Token::Info,
            };
            let words = text.clone();
            row.debug_selector(move || format!("status:{}:{words}", icon.file_name()))
                .child(icon.draw(style.theme, token, style.metrics).flex_shrink_0())
        })
        .child(TruncatedLabel::new(id, text, look.clone()).content_style(false))
        .into_any_element()
}
/// A detail line without a key, `content`, at the key column of the rows above: the 10 DIP inset
/// of a section's rows (package FU3-UI, owner check 3: the Drivers and Types lines stood 10 DIP
/// left of the Pack section's keys). The content carries `pack-detail-line-{i}` for the tests.
fn key_column(i: usize, style: hbs_ui::UiStyle, content: gpui::AnyElement) -> gpui::AnyElement {
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .px(style.section_text_inset())
        .child(
            div()
                .debug_selector(move || format!("pack-detail-line-{i}"))
                .flex()
                .flex_1()
                .min_w_0()
                .child(content),
        )
        .into_any_element()
}
/// A button at the end of a section's header, in the plain weight of the other buttons.
fn header_end(button: impl IntoElement) -> gpui::Div {
    div()
        .flex_1()
        .flex()
        .justify_end()
        .font_weight(gpui::FontWeight::NORMAL)
        .child(button)
}
/// The words the pack manager shows of a pack's state (package AIC-F fix round 2, H2: the
/// words of `list_packs`' `state`).
pub fn state(lang: hbs_ui::UiLanguage, s: PackState) -> &'static str {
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
    install_open: bool,
    station: Option<Entity<Station>>,
    registries: Option<Entity<Registries>>,
    project: Option<PathBuf>,
    /// The user pack place the assembly gave ([`PacksPanel::set_user_pack_place`]): the place
    /// an off button's next step names for an install (package PKG-HINT-G).
    user_packs: Option<Arc<Path>>,
    subscriptions: Vec<Subscription>,
    report: Option<Arc<PackReport>>,
    details: Entity<VirtualList>,
    detail: Rc<RefCell<Arc<[DetailLine]>>>,
    busy: bool,
    disabled: [bool; 6],
    /// Why each operation's button is off, beside that button (FR-UXB-23, FR-ALL-21).
    reasons: [Option<SharedString>; 6],
    /// The same reasons for the buttons in the detail list, which its rows read while drawn.
    row_reasons: Rc<RefCell<[Option<SharedString>; 6]>>,
    /// The folder of the pack chosen in the list: what the details and their operations are
    /// about, whatever the install dialog's field holds (package UXR-W3O fix round 1, F1). A
    /// folder of that dialog that is inspected ends the choice.
    chosen: Option<String>,
    /// Why [Inspect folder] at the head of the details is off.
    header_reason: Option<SharedString>,
    /// The operation that waits for the inspection it asked first (package UXR-W3O): an allow
    /// then waits for the typed pack id, a conformance test goes on.
    flow: Option<Op>,
    /// The message of the conformance test that runs, kept over another choice in the panel.
    testing: Option<LocalizedText>,
    /// A run is in progress (the assembly says it): a conformance test is off then.
    run_active: bool,
    next_prompt: u64,
    revision: u64,
    /// The message line in both languages, made at its event (review I9): drawn in the
    /// window's language of the moment, so a language change leaves no line in the one before.
    message: Option<LocalizedText>,
    after_reload: Option<(Option<PathBuf>, String)>,
    pending_read: Option<(u64, PackAction)>,
    confirmation: Option<PackConfirmation>,
    /// The folder whose allow flow the bench setup wizard opened, until its inspection is
    /// shown (package UXR-W3H).
    allowing: Option<Arc<Path>>,
    /// The wizard's template request that waits for the engine session to be ready.
    pending_template: Option<(Arc<Path>, PackAction)>,
}
impl PacksPanel {
    pub fn new(look: Entity<UiAppearance>, tab: isize, cx: &mut Context<Self>) -> Self {
        let lang = look.read(cx).snapshot().language;
        let rows = Rc::new(RefCell::new(Arc::<[Item]>::default()));
        let visible = rows.clone();
        let copied = rows.clone();
        let list = cx.new(|cx| {
            let row_look = look.clone();
            let mut list = VirtualList::new(
                0,
                lang.label("No packs to display", "표시할 팩 없음"),
                look.clone(),
                tab,
                move |i, style, _, _| match visible.borrow().get(i) {
                    Some(Item {
                        columns: Some((name, place, state)),
                        icon,
                        label,
                        ..
                    }) => div()
                        .when_some(*icon, |row, icon| {
                            let words = label.clone();
                            row.debug_selector(move || {
                                format!("status:{}:{words}", icon.file_name())
                            })
                        })
                        .size_full()
                        .flex()
                        .items_center()
                        .gap(gpui::px(style.metrics.space()))
                        .child(
                            Icon::Pack
                                .draw(style.theme, hbs_ui::theme::Token::Icon, style.metrics)
                                .flex_shrink_0(),
                        )
                        .child(
                            div().min_w_0().max_w(gpui::relative(0.5)).child(
                                TruncatedLabel::new(
                                    ("pack-name", i),
                                    name.clone(),
                                    row_look.clone(),
                                )
                                .with_tooltip(label.clone()),
                            ),
                        )
                        .child(
                            div().max_w(gpui::relative(0.15)).min_w_0().child(
                                TruncatedLabel::new(
                                    ("pack-place", i),
                                    place.clone(),
                                    row_look.clone(),
                                )
                                .secondary()
                                .color(hbs_ui::theme::Token::TextMuted),
                            ),
                        )
                        .child(div().flex_1().min_w_0())
                        .children(icon.map(|icon| {
                            icon.draw(
                                style.theme,
                                if icon == Icon::Warning {
                                    hbs_ui::theme::Token::Warning
                                } else {
                                    hbs_ui::theme::Token::Info
                                },
                                style.metrics,
                            )
                            .flex_shrink_0()
                        }))
                        .child(
                            div().flex_shrink_0().whitespace_nowrap().child(
                                TruncatedLabel::new(
                                    ("pack-state", i),
                                    state.clone(),
                                    row_look.clone(),
                                )
                                .secondary()
                                .with_tooltip(label.clone()),
                            ),
                        )
                        .into_any_element(),
                    Some(r) => {
                        icon_row(("pack-label", i), r.label.clone(), r.icon, style, &row_look)
                    }
                    None => div().into_any_element(),
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            // Ctrl+C copies the chosen row's words (FR-UXB-13): its id, version and state.
            list.set_copy_text(move |i, _| copied.borrow().get(i).map(|r| r.label.clone()));
            list
        });
        let detail = Rc::new(RefCell::new(Arc::<[DetailLine]>::default()));
        let lines = detail.clone();
        let copied = detail.clone();
        let row_reasons = Rc::<RefCell<[Option<SharedString>; 6]>>::default();
        let button_reasons = row_reasons.clone();
        let button_focus: [FocusHandle; 2] =
            std::array::from_fn(|_| hbs_ui::focus_handle(tab + 12, cx));
        let button_owner = cx.weak_entity();
        let details = cx.new(|cx| {
            let row_look = look.clone();
            let mut list = VirtualList::new(
                0,
                lang.label("No details for the selected pack", "선택한 팩의 상세 없음"),
                look.clone(),
                tab + 12,
                move |i, style, _, _| {
                    // Each heading opens a closed group of the rows under it (review L5): the
                    // group's side lines run down its rows and its last row closes it.
                    let lines = lines.borrow();
                    let button = lines.get(i).and_then(|line| line.button).map(|which| {
                        let (at, key, label) = match which {
                            RowButton::Test => (
                                0,
                                "pack-test",
                                style.language.label("Conformance test", "적합성 시험"),
                            ),
                            RowButton::AllowAgain => (
                                1,
                                "pack-allow-again",
                                style.language.label("Allow again…", "다시 허용…"),
                            ),
                        };
                        let owner = button_owner.clone();
                        let reason = manager::OPERATIONS
                            .iter()
                            .position(|op| *op == which.op())
                            .and_then(|op| button_reasons.borrow()[op].clone());
                        div().flex_shrink_0().child(
                            Button::new(key, label, &button_focus[at], row_look.clone())
                                .compact_padding()
                                .disabled_reason(reason)
                                .on_activate(move |_, cx| {
                                    let _ = owner.update(cx, |p, cx| p.request(which.op(), cx));
                                }),
                        )
                    });
                    let first = lines.get(i).is_some_and(|line| line.heading);
                    let last = lines.get(i + 1).is_none_or(|line| line.heading);
                    let row = match lines.get(i) {
                        Some(line) if line.heading => style
                            .section_header(line.text.clone(), None)
                            .flex_1()
                            .children(button.map(header_end))
                            .into_any_element(),
                        Some(DetailLine {
                            field: Some((key, value)),
                            icon,
                            text,
                            ..
                        }) => style
                            .section_row_with_label_width(
                                key.clone(),
                                if icon.is_some() {
                                    icon_row(
                                        ("pack-value", i),
                                        value.clone(),
                                        *icon,
                                        style,
                                        &row_look,
                                    )
                                } else {
                                    TruncatedLabel::new(
                                        ("pack-value", i),
                                        value.clone(),
                                        row_look.clone(),
                                    )
                                    .with_tooltip(text.clone())
                                    .into_any_element()
                                },
                                hbs_ui::metrics::KeyWidth::Narrow,
                            )
                            .into_any_element(),
                        // A line without a key stands at the key column of the rows above, the
                        // 10 DIP inset of a section's rows (package FU3-UI, owner check 3).
                        Some(line) if line.icon == Some(Icon::Info) => key_column(
                            i,
                            style,
                            div()
                                .flex()
                                .items_center()
                                .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
                                .child(Icon::Info.draw(
                                    style.theme,
                                    hbs_ui::theme::Token::TextMuted,
                                    style.metrics,
                                ))
                                .child(
                                    TruncatedLabel::new(
                                        ("pack-detail-label", i),
                                        line.text.clone(),
                                        row_look.clone(),
                                    )
                                    .secondary()
                                    .color(hbs_ui::theme::Token::TextMuted),
                                )
                                .into_any_element(),
                        ),
                        Some(line) => key_column(
                            i,
                            style,
                            div()
                                .flex()
                                .flex_1()
                                .min_w_0()
                                .items_center()
                                .child(icon_row(
                                    ("pack-detail-label", i),
                                    line.text.clone(),
                                    line.icon,
                                    style,
                                    &row_look,
                                ))
                                .children(button)
                                .into_any_element(),
                        ),
                        None => div().into_any_element(),
                    };
                    style.section_list_row(row, first, last).into_any_element()
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            // Ctrl+C copies the chosen detail line as drawn (FR-UXB-13): a digest, a path.
            list.set_copy_text(move |i, _| copied.borrow().get(i).map(|line| line.text.clone()));
            list
        });
        let mut last = lang;
        cx.observe(&look, move |panel, look, cx| {
            let language = look.read(cx).snapshot().language;
            if language != last {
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
                } else if !panel.detail.borrow().is_empty() {
                    // The registry's detail of the chosen pack, worded again (review I9).
                    let chosen = panel
                        .list
                        .read(cx)
                        .selected()
                        .and_then(|i| panel.rows.borrow().get(i)?.pack);
                    if let Some((index, place)) = chosen {
                        panel.show_entry(panel.registry.clone(), index, place, cx);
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
            install_open: false,
            station: None,
            registries: None,
            project: None,
            user_packs: None,
            subscriptions: vec![],
            report: None,
            details,
            detail,
            busy: false,
            disabled: [true; 6],
            reasons: Default::default(),
            row_reasons,
            chosen: None,
            header_reason: None,
            flow: None,
            testing: None,
            run_active: false,
            next_prompt: 0,
            revision: 0,
            message: None,
            after_reload: None,
            pending_read: None,
            confirmation: None,
            allowing: None,
            pending_template: None,
        }
    }
    /// The user pack place of this PC (`hbs_workspace::PackPlaceInputs::user`), the one the
    /// engine beside the app installs into: an off button's next step names its `<id>\<version>`
    /// folder for an install (package PKG-HINT-G). `None` leaves that step out, as the engine
    /// does when it has no user pack place.
    pub fn set_user_pack_place(&mut self, place: Option<Arc<Path>>, cx: &mut Context<Self>) {
        self.user_packs = place;
        self.refresh_buttons(cx);
        cx.notify();
    }
    pub fn bind(
        &mut self,
        station: Entity<Station>,
        reg: Entity<Registries>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.controls = Some(manager::Controls::new(&self.look, self.tab + 1, w, cx));
        // A pack row's context menu (package UXR-TEST, `ux.md` 2.1.3): the actions of the
        // pack's detail head and More menu, each through its own confirmation.
        self.list.update(cx, |list, cx| list.allow_menu(cx));
        self.subscriptions.push(cx.subscribe_in(
            &self.list,
            w,
            |v, list, _: &ListMenuRequested, w, cx| {
                let entries = v.row_menu(cx);
                list.update(cx, |list, cx| list.open_menu(entries, w, cx));
            },
        ));
        self.subscriptions.push(
            cx.subscribe(&self.list, |v, _, chosen: &ListMenuChosen, cx| {
                v.row_menu_chosen(chosen.entry, cx)
            }),
        );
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
                let item = v.rows.borrow().get(e.index).and_then(|r| r.pack);
                let path = item.and_then(|(i, place)| {
                    let pack = v.registry.as_ref()?.registry.packs().get(i)?;
                    v.registries.as_ref()?.read(cx).pack_folder(pack, place)
                });
                v.chosen = path.as_deref().and_then(Path::to_str).map(str::to_owned);
                v.invalidate(cx);
                if let (Some(path), Some(c)) = (path, &v.controls) {
                    let Some(path) = path.to_str() else {
                        v.message = Some(said(|lang| {
                            lang.label("UTF-8 pack path required", "UTF-8 팩 경로 필요")
                                .into()
                        }));
                        cx.notify();
                        return;
                    };
                    // A stated digest belongs to the input it was typed for, not to a listed pack.
                    if let Err(e) = c
                        .folder
                        .update(cx, |f, cx| f.set_value(path, w, cx))
                        .and_then(|()| c.expected.update(cx, |f, cx| f.set_value("", w, cx)))
                    {
                        v.message = Some(said(|lang| e.message_in(lang)));
                    }
                }
                // The chosen pack's detail at once, from the registry (FR-UXB-23): after the
                // folder's own change has cleared the last report.
                if let Some((index, place)) = item {
                    let registry = v.registry.clone();
                    cx.defer_in(w, move |v, _, cx| v.show_entry(registry, index, place, cx));
                }
            },
        ));
        self.registry_event(&reg.read(cx).state(), w, cx);
    }
    fn registry_event(&mut self, s: &RegistryState, w: &mut Window, cx: &mut Context<Self>) {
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
                    // The installed folder is read again without the digest stated for the input
                    // (an archive's SHA-256 is not the installed folder's pack digest).
                    if c.folder.read(cx).value() != folder
                        && let Err(e) = c
                            .folder
                            .update(cx, |edit, cx| edit.set_value(&folder, w, cx))
                            .and_then(|()| c.expected.update(cx, |f, cx| f.set_value("", w, cx)))
                    {
                        self.message = Some(said(|lang| e.message_in(lang)));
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
                if let Some(problem) = r.trust_problem() {
                    self.message = Some(said(|lang| trust_line(lang, problem)));
                    cx.notify();
                }
            }
            other => {
                self.chosen = None;
                self.invalidate(cx);
                self.registry = None;
                self.project = None;
                self.list.update(cx, |l, cx| l.set_count(0, cx));
                let loading = matches!(other, RegistryState::Loading { .. });
                self.message = Some(said(|lang| {
                    if loading {
                        lang.label("Searching", "찾는 중").into()
                    } else {
                        lang.label("Unknown registry state", "레지스트리 상태 알 수 없음")
                            .into()
                    }
                }));
                cx.notify();
            }
        }
    }
    pub fn set_registry(&mut self, reg: Arc<RegistrySnapshot>, cx: &mut Context<Self>) {
        if self.registry.as_ref().is_some_and(|r| Arc::ptr_eq(r, &reg)) {
            return;
        }
        self.chosen = None;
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
                        columns: Some((
                            format!("{} {}", p.id.as_str(), p.version).into(),
                            place_name(lang, *place).into(),
                            state(lang, p.state).into(),
                        )),
                        icon: Some(state_icon(p.state)),
                        label: format!(
                            "{} {} · {} · {}",
                            p.id.as_str(),
                            p.version,
                            place_name(lang, *place),
                            state(lang, p.state)
                        )
                        .into(),
                        pack: Some((i, *place)),
                    })
                })
                .collect();
            rows.extend(source.registry.problems().iter().map(|p| {
                Item {
                    columns: None,
                    label: hbs_ui::ui_format!(
                        lang,
                        "Registry · {}",
                        "레지스트리 · {}",
                        problems::label(lang, p)
                    )
                    .into(),
                    icon: Some(Icon::Warning),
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
    /// Shows the registry's detail of the pack `index` at `place` while no folder report
    /// replaced it and the registry is still the one it was chosen from.
    fn show_entry(
        &mut self,
        registry: Option<Arc<RegistrySnapshot>>,
        index: usize,
        place: PackPlace,
        cx: &mut Context<Self>,
    ) {
        let Some(reg) = registry.filter(|r| {
            self.report.is_none()
                && self
                    .registry
                    .as_ref()
                    .is_some_and(|now| Arc::ptr_eq(now, r))
        }) else {
            return;
        };
        let Some(pack) = reg.registry.packs().get(index) else {
            return;
        };
        let lang = self.look.read(cx).snapshot().language;
        // The pack's CSV map as the registry indexed it (package CSVD-G, ADR 0066).
        let maps = reg.registry.csv_maps();
        let map = maps.iter().find(|map| {
            map.origin.pack == pack.id
                && map.origin.version == pack.version
                && map.origin.place == place
        });
        let lines: Arc<[DetailLine]> = entry_lines(lang, pack, place, &reg.registry, map).into();
        let n = lines.len();
        *self.detail.borrow_mut() = lines;
        self.details.update(cx, |l, cx| l.set_count(n, cx));
        cx.notify();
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
/// The detail of a pack the registry lists, before any folder inspection: what the registry
/// itself read (FR-UXB-23). [Inspect folder] adds what only the engine reads (the run lines,
/// the interpreter, the files in the digest).
fn entry_lines(
    lang: hbs_ui::UiLanguage,
    p: &PackEntry,
    place: PackPlace,
    registry: &hbs_catalog::Registry,
    csv_map: Option<&hbs_catalog::CsvMapSummary>,
) -> Vec<DetailLine> {
    let contents = if p.selected {
        let commands = registry
            .commands()
            .iter()
            .filter(|c| match &c.origin {
                hbs_catalog::CommandOrigin::Type(t) => p.types.binary_search(t).is_ok(),
                hbs_catalog::CommandOrigin::Pack(id) => id == &p.id,
                _ => false,
            })
            .count();
        let twins = p
            .types
            .iter()
            .filter_map(|t| registry.type_by_id(t))
            .filter(|t| t.twin.is_some())
            .count();
        let (types, drivers) = (p.types.len(), p.drivers.len());
        let noun = hbs_ui::english_noun;
        let (type_noun, driver_noun, command_noun, twin_noun) = (
            noun(types, "type", "types"),
            noun(drivers, "driver", "drivers"),
            noun(commands, "command", "commands"),
            noun(twins, "twin", "twins"),
        );
        hbs_ui::ui_format!(
            lang,
            "{types} {type_noun} · {drivers} {driver_noun} · {commands} {command_noun} · {twins} {twin_noun}",
            "타입 {types}개 · 드라이버 {drivers}개 · 명령 {commands}개 · 쌍둥이 {twins}개"
        )
    } else {
        lang.label(
            "Unavailable (pack declarations not contributed)",
            "쓸 수 없음(팩 선언이 등록되지 않음)",
        )
        .into()
    };
    let mut lines: Vec<(SharedString, Option<Icon>)> = vec![
        (
            format!(
                "{} {} · {}",
                p.id.as_str(),
                p.version,
                place_name(lang, place)
            )
            .into(),
            None,
        ),
        (
            format!("{} {} · {}", p.id.as_str(), p.version, p.digest.as_str()).into(),
            None,
        ),
        (
            hbs_ui::ui_format!(
                lang,
                "Pack location · {}",
                "팩 자리 · {}",
                place_name(lang, place)
            )
            .into(),
            None,
        ),
        (state(lang, p.state).into(), Some(state_icon(p.state))),
        (
            hbs_ui::ui_format!(lang, "License · {}", "라이선스 · {}", p.license).into(),
            None,
        ),
    ];
    if !p.selected {
        lines.push((
            lang.label(
                "Declarations not contributed (conflict or pin)",
                "선언을 주지 않음(충돌 또는 고정)",
            )
            .into(),
            Some(Icon::Warning),
        ));
    }
    lines.push((
        format!("{} · {contents}", lang.label("Contents", "내용")).into(),
        None,
    ));
    let driver_heading = lines.len();
    lines.push((lang.label("Drivers", "드라이버").into(), None));
    for d in &p.drivers {
        lines.push((
            hbs_ui::ui_format!(
                lang,
                "Driver · {} · Implements {} · Transport {}",
                "드라이버 · {} · 구현 {} · 통신 수단 {}",
                d.id.as_str(),
                d.implements
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", "),
                d.transports
                    .iter()
                    .map(|t| t.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
            .into(),
            None,
        ));
    }
    if p.drivers.is_empty() {
        lines.push((
            lang.label("No declared drivers", "선언된 드라이버 없음")
                .into(),
            None,
        ));
    }
    let types_heading = lines.len();
    lines.push((lang.label("Types", "타입").into(), None));
    for t in &p.types {
        lines.push((t.to_string().into(), None));
    }
    if let Some(map) = csv_map {
        lines.push((csv_map_text(lang, map).into(), None));
    }
    lines.push((
        lang.label(
            "Inspect the folder for capability verification, run lines, interpreter and files",
            "능력별 검증 수준·실행 줄·인터프리터·파일은 폴더 검사로 봄",
        )
        .into(),
        Some(Icon::Info),
    ));
    lines
        .into_iter()
        .enumerate()
        .map(|(i, (text, icon))| DetailLine {
            field: match i {
                1 => Some((
                    lang.label("Digest", "다이제스트").into(),
                    p.digest.as_str().to_owned().into(),
                )),
                2 => Some((
                    lang.label("Pack location", "팩 자리").into(),
                    place_name(lang, place).into(),
                )),
                3 => Some((
                    lang.label("Permission", "허용").into(),
                    state(lang, p.state).into(),
                )),
                4 => Some((
                    lang.label("License", "라이선스").into(),
                    p.license.to_string().into(),
                )),
                n if n + 1 == driver_heading => Some((
                    lang.label("Contents", "내용").into(),
                    contents.clone().into(),
                )),
                _ => None,
            },
            text: if i == 0 {
                lang.label("Pack", "팩").into()
            } else {
                text
            },
            icon,
            heading: i == 0 || i == driver_heading || i == types_heading,
            button: None,
        })
        .collect()
}
/// The line of a pack's CSV map (package CSVD-G; the pack manager's part of `DRAFT-REV` R-07):
/// `대응표: 명령 <n>개` / `CSV map: <n> commands`, then for each type its entries name that the
/// pack does not contribute ` · 바깥 타입 <타입>(<공급 팩>)` / ` · outer type <type> (<pack>)`, the
/// pack being the selected one that contributes it, or `선택된 팩 없음` / `no selected pack`.
pub fn csv_map_text(lang: hbs_ui::UiLanguage, map: &hbs_catalog::CsvMapSummary) -> String {
    let commands = map.commands;
    let noun = hbs_ui::english_noun(commands, "command", "commands");
    let mut text = hbs_ui::ui_format!(
        lang,
        "CSV map: {commands} {noun}",
        "대응표: 명령 {commands}개"
    );
    for (id, provider) in &map.outside {
        let provider = provider.as_ref().map_or_else(
            || lang.label("no selected pack", "선택된 팩 없음").to_owned(),
            |pack| pack.as_str().to_owned(),
        );
        text.push_str(&hbs_ui::ui_format!(
            lang,
            " · outer type {id} ({provider})",
            " · 바깥 타입 {id}({provider})"
        ));
    }
    text
}

/// The message line of a trust record that cannot be read, from the problem itself, in `lang`.
fn trust_line(lang: hbs_ui::UiLanguage, problem: &hbs_workspace::StoreError) -> String {
    let reason = problem.message_in(model_language(lang));
    hbs_ui::ui_format!(
        lang,
        "Cannot read the grant · {reason}",
        "허용 기록을 읽지 못함 · {reason}"
    )
}
/// The model's language of the kit's `lang`.
fn model_language(lang: hbs_ui::UiLanguage) -> Language {
    lang.select(Language::English, Language::Korean)
}
/// A message line in both languages, `make` in each (review I9, ACC-7.25): the panel keeps the
/// pair and draws the half of the window's language of the moment.
fn said(make: impl Fn(hbs_ui::UiLanguage) -> String) -> LocalizedText {
    LocalizedText::render(|language| {
        make(match language {
            Language::English => hbs_ui::UiLanguage::English,
            Language::Korean => hbs_ui::UiLanguage::Korean,
        })
    })
}
impl PacksPanel {
    /// The message line in `lang` (an answer, a refusal with its reason, a wait), `None` while
    /// there is none.
    fn message_in(&self, lang: hbs_ui::UiLanguage) -> Option<&str> {
        self.message
            .as_ref()
            .map(|message| message.text(model_language(lang)))
    }
}
impl Focusable for PacksPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.list.focus_handle(cx)
    }
}
impl Render for PacksPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let heading = self
            .list
            .read(cx)
            .selected()
            .and_then(|i| self.rows.borrow().get(i)?.pack)
            .and_then(|(i, place)| {
                let p = self.registry.as_ref()?.registry.packs().get(i)?;
                Some(format!(
                    "{} {} · {}",
                    p.id.as_str(),
                    p.version,
                    place_name(lang, place)
                ))
            })
            .filter(|_| self.report.is_none())
            .unwrap_or_else(|| lang.label("Details", "상세").to_owned());
        if let Some(dialog) = self.install_dialog(cx) {
            return div()
                .size_full()
                .bg(style.theme.color(hbs_ui::theme::Token::EditorBackground))
                .child(dialog);
        }
        div()
            .debug_selector(|| "pack-manager".into())
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .children(self.controls_view(cx))
            .children(
                self.message_in(lang)
                    .map(|text| hbs_ui::painted_text(SharedString::from(text.to_owned()))),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_wrap()
                    .child(
                        div()
                            .px(gpui::px(style.metrics.space()))
                            .flex_grow(1.)
                            .flex_basis(style.metrics.scaled_px(LIST_BASIS))
                            .min_h(style.metrics.scaled_px(LIST_MIN_HEIGHT))
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(div().flex_1().min_h_0().child(self.list.clone())),
                    )
                    .child(
                        // The pack's name heads the details column; its groups below are the
                        // closed sections (review L5), not sections inside a section.
                        div()
                            .flex_grow(1.)
                            .flex_basis(style.metrics.scaled_px(DETAILS_BASIS))
                            .min_h(style.metrics.scaled_px(DETAILS_MIN_HEIGHT))
                            .min_w_0()
                            .border_l_1()
                            .border_color(style.theme.color(hbs_ui::theme::Token::Border))
                            .flex()
                            .flex_col()
                            .child(
                                style
                                    .section_header(heading, None)
                                    .children(self.inspect_chosen_button(cx).map(header_end)),
                            )
                            .children(self.permissions(cx))
                            .child(div().min_h_0().flex_1().child(self.details.clone())),
                    ),
            )
    }
}

/// The pack list's and the details' flex bases and least heights at the default UI size: the
/// widths at which the two wrap and the heights under which they scroll, not spacing steps.
const LIST_BASIS: f32 = 265.;
const LIST_MIN_HEIGHT: f32 = 70.;
const DETAILS_BASIS: f32 = 375.;
const DETAILS_MIN_HEIGHT: f32 = 155.;

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_packs_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(
            env!("CARGO_MANIFEST_DIR"),
            &[
                // the pack list's wrapping width
                "LIST_BASIS",
                // the pack list's least height
                "LIST_MIN_HEIGHT",
                // the details' wrapping width
                "DETAILS_BASIS",
                // the details' least height
                "DETAILS_MIN_HEIGHT",
                // the id field's width
                "ID_FIELD_BASIS",
                // the id field's least width
                "ID_FIELD_MIN_WIDTH",
            ],
        );
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
