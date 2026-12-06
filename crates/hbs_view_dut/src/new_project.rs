//! The new project wizard (package FX-NEWPRJ, FR-GAP-3; UC-7.8 flow 1 and 2, DUT-5): a project
//! that starts in simulation, without devices. It goes one step at a time: folder and project
//! name → DUT profile name → roles → limits → check and write (`hbs_view_dut.md`).
//!
//! - The pickers offer what the registry declares (`hbs_workspace::new_project_types`): its
//!   types, the chosen type's safe positions, the roles added, the limit kinds of a role's type.
//!   A type a new project cannot use is offered off with its reason. The lists are made when a
//!   field's text or a choice changes, never in render, as the bench setup wizard's (FX-WIZ).
//! - A value no list holds is refused at its step with the reason; [Next] checks the step and is
//!   the only way forward. Going back keeps what was typed and added.
//! - Nothing is written before [Create] on the last step: the place is checked without writing,
//!   the files are composed by `NewProject::compose` and written by
//!   `hbs_workspace::create_new_project` into an absent or empty folder only.
use crate::{Said, said};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Render, SharedString,
    Subscription, Window, div, prelude::*,
};
use hbs_schema::{Name, TypeId, language::LocalizedText};
use hbs_ui::{
    Button, InputError, InputTextStyle, TextInput, TextInputEvent, UiAppearance, UiLanguage,
    UiPhrase,
    combobox::{ComboBox, ComboBoxCandidate, ComboBoxEvent},
    focus_handle,
};
use hbs_workspace::{
    CreatedProject, NewProject, NewProjectFiles, NewProjectLimit, NewProjectRole, NewProjectType,
    Registries, RegistryEvent, RegistryReady, RegistryState,
};
use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

/// What the wizard reports to the assembly.
#[derive(Clone, Debug)]
pub enum NewProjectEvent {
    /// Closed without writing.
    Cancel,
    /// The project was written; the assembly opens it.
    Created(CreatedProject),
}

/// The wizard's steps, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NewProjectStep {
    Place,
    Profile,
    Roles,
    Limits,
    Confirm,
}
impl NewProjectStep {
    pub const ALL: [Self; 5] = [
        Self::Place,
        Self::Profile,
        Self::Roles,
        Self::Limits,
        Self::Confirm,
    ];
    pub fn title(self, lang: UiLanguage) -> &'static str {
        match self {
            Self::Place => lang.label("Folder and project name", "폴더와 프로젝트 이름"),
            Self::Profile => lang.label("DUT profile", "DUT 프로필"),
            Self::Roles => lang.label("Roles", "역할"),
            Self::Limits => lang.label("Limits", "한계"),
            Self::Confirm => lang.label("Check and create", "확인과 만들기"),
        }
    }
    fn before(self) -> Option<Self> {
        Self::ALL.get((self as usize).checked_sub(1)?).copied()
    }
    fn after(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }
}

/// A field of the wizard. The fields with a list are picked with the kit's combo box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewProjectField {
    Folder,
    Project,
    Dut,
    Role,
    Type,
    Safe,
    LimitRole,
    LimitKind,
    Min,
    Max,
}
impl NewProjectField {
    pub const ALL: [Self; 10] = [
        Self::Folder,
        Self::Project,
        Self::Dut,
        Self::Role,
        Self::Type,
        Self::Safe,
        Self::LimitRole,
        Self::LimitKind,
        Self::Min,
        Self::Max,
    ];
    pub fn step(self) -> NewProjectStep {
        match self {
            Self::Folder | Self::Project => NewProjectStep::Place,
            Self::Dut => NewProjectStep::Profile,
            Self::Role | Self::Type | Self::Safe => NewProjectStep::Roles,
            Self::LimitRole | Self::LimitKind | Self::Min | Self::Max => NewProjectStep::Limits,
        }
    }
    /// Whether the field picks from a list (a combo box) rather than takes a new name or value.
    pub fn picks(self) -> bool {
        matches!(
            self,
            Self::Type | Self::Safe | Self::LimitRole | Self::LimitKind
        )
    }
    pub fn label(self, lang: UiLanguage) -> &'static str {
        match self {
            Self::Folder => lang.label("Folder", "폴더"),
            Self::Project => lang.label("Project name", "프로젝트 이름"),
            Self::Dut => lang.label("DUT profile name", "DUT 프로필 이름"),
            Self::Role => lang.label("Role name", "역할 이름"),
            Self::Type => lang.label("Device type", "장비 타입"),
            Self::Safe => lang.label("Safe position", "안전 위치"),
            Self::LimitRole => lang.label("Role of the limit", "한계의 역할"),
            Self::LimitKind => lang.label("Limit kind", "한계 종류"),
            Self::Min => lang.label("Minimum value and unit (optional)", "최소값과 단위 · 선택"),
            Self::Max => lang.label("Maximum value and unit", "최대값과 단위"),
        }
    }
}

/// A name a picker offers, with what its declaration says beside it and why it cannot be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewProjectOffer {
    pub name: String,
    pub detail: Option<String>,
    pub refused: Option<String>,
}

/// The offers whose name holds the field's text (ASCII letters in either case), in their order,
/// the found part marked; every offer for an empty text. The kit neither filters nor sorts.
fn candidates(text: &str, offers: &[NewProjectOffer]) -> Vec<ComboBoxCandidate> {
    let needle = text.trim().to_ascii_lowercase();
    offers
        .iter()
        .filter_map(|o| {
            let mut c = ComboBoxCandidate::new(o.name.clone(), o.name.clone());
            c.detail = o.detail.clone().map(Into::into);
            c.disabled_reason = o.refused.clone().map(Into::into);
            if !needle.is_empty() {
                let at = o.name.to_ascii_lowercase().find(&needle)?;
                c.matches = std::iter::once(at..at + needle.len()).collect();
            }
            Some(c)
        })
        .collect()
}

/// `{field} · Unavailable ({reason})`: a value the step refuses, with why.
fn refused(lang: UiLanguage, field: NewProjectField, reason: &str) -> String {
    let label = field.label(lang);
    hbs_ui::ui_format!(
        lang,
        "{label} · Unavailable ({reason})",
        "{label} · 쓸 수 없음({reason})"
    )
}

/// [`refused`] in both languages, `reason` in each.
fn refused_said(field: NewProjectField, reason: impl Fn(UiLanguage) -> String) -> LocalizedText {
    said(|lang| refused(lang, field, &reason(lang)))
}
/// The refusal of a name `field` does not take, in both languages.
fn invalid_name(field: NewProjectField) -> LocalizedText {
    refused_said(field, |lang| {
        lang.label(
            "Invalid name: letters, digits and _, not starting with a digit",
            "이름 형식: 글자, 숫자, _이고 숫자로 시작하지 않음",
        )
        .to_owned()
    })
}
/// `쓸 수 없음(앞 단계를 먼저 마쳐야 함)` in both languages.
fn finish_first() -> LocalizedText {
    said(|lang| {
        lang.label(
            "Unavailable (finish the steps before it first)",
            "쓸 수 없음(앞 단계를 먼저 마쳐야 함)",
        )
        .to_owned()
    })
}
/// `Stale registry` in both languages.
fn stale_registry() -> Said {
    Said::Both(said(|lang| {
        lang.label("Stale registry", "레지스트리가 낡음").to_owned()
    }))
}
/// The registry's `쓸 수 없음(레지스트리 준비 중)` in both languages.
fn registry_not_ready() -> LocalizedText {
    said(|lang| crate::registry_not_ready(lang).to_owned())
}
/// `입력 오류 · <why>` of a field that refused a text, in both languages.
fn input_said(error: InputError) -> Said {
    Said::Both(said(|lang| {
        let reason = error.message_in(lang);
        hbs_ui::ui_format!(lang, "Input error · {reason}", "입력 오류 · {reason}")
    }))
}

fn model(lang: UiLanguage) -> hbs_workspace::Language {
    lang.select(
        hbs_workspace::Language::English,
        hbs_workspace::Language::Korean,
    )
}

struct Pick {
    combo: Entity<ComboBox>,
    /// The text and the candidates last given for it: a rebuild that finds the same keeps the
    /// list and its highlight.
    offered: Option<(String, Vec<ComboBoxCandidate>)>,
    /// The text a choice put in the field: the change it makes opens no list.
    placed: Option<String>,
}
struct Input {
    input: Entity<TextInput>,
    pick: Option<Pick>,
    _sub: Subscription,
}

/// The wizard's buttons besides the step strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewProjectAct {
    Back,
    Next,
    AddRole,
    RemoveRole,
    ApplyLimit,
    RemoveLimit,
    Create,
    Close,
}
impl NewProjectAct {
    pub const ALL: [Self; 8] = [
        Self::Back,
        Self::Next,
        Self::AddRole,
        Self::RemoveRole,
        Self::ApplyLimit,
        Self::RemoveLimit,
        Self::Create,
        Self::Close,
    ];
    /// The button's id, its debug selector.
    pub fn id(self) -> &'static str {
        match self {
            Self::Back => "new-project-back",
            Self::Next => "new-project-next",
            Self::AddRole => "new-project-add-role",
            Self::RemoveRole => "new-project-remove-role",
            Self::ApplyLimit => "new-project-apply-limit",
            Self::RemoveLimit => "new-project-remove-limit",
            Self::Create => "new-project-create",
            Self::Close => "new-project-close",
        }
    }
    fn label(self, lang: UiLanguage) -> &'static str {
        match self {
            Self::Back => lang.label("Back", "이전"),
            Self::Next => lang.label("Next", "다음"),
            Self::AddRole => lang.label("Add role", "역할 추가"),
            Self::RemoveRole => lang.label("Remove role", "역할 빼기"),
            Self::ApplyLimit => lang.label("Apply limit", "한계 적용"),
            Self::RemoveLimit => lang.label("Remove limit", "한계 빼기"),
            Self::Create => lang.label("Create", "만들기"),
            Self::Close => lang.label("Close", "닫기"),
        }
    }
    /// Whether the button belongs on `step`.
    fn shown(self, step: NewProjectStep) -> bool {
        match self {
            Self::AddRole | Self::RemoveRole => step == NewProjectStep::Roles,
            Self::ApplyLimit | Self::RemoveLimit => step == NewProjectStep::Limits,
            Self::Create => step == NewProjectStep::Confirm,
            Self::Back | Self::Next | Self::Close => true,
        }
    }
}

/// The place, the profile's name and the files the steps passed so far chose.
#[derive(Clone, Default)]
struct Chosen {
    place: Option<(PathBuf, String, PathBuf)>,
    dut: Option<Name>,
    files: Option<NewProjectFiles>,
}

pub struct NewProjectWizard {
    registries: Entity<Registries>,
    look: Entity<UiAppearance>,
    inputs: Vec<Input>,
    step: NewProjectStep,
    step_focus: [FocusHandle; 5],
    focus: [FocusHandle; 8],
    chosen: Chosen,
    roles: Vec<NewProjectRole>,
    limits: Vec<NewProjectLimit>,
    /// The roles and limits added, one line each, in the window's language: made when they
    /// change, not in render.
    summary: Vec<SharedString>,
    /// What the last step, check, press or write said, kept as said and drawn in the window's
    /// language of the moment (review I9, ACC-7.25); `None` while nothing is said.
    status: Option<Said>,
    /// A [Create] is writing.
    writing: bool,
    /// The project was written: the wizard does nothing more.
    created: bool,
    draft: Rc<()>,
    /// The form's scroll place and its vertical bar: a step taller than its window scrolls with
    /// the kit's bar (BB3-UI F1, `ux.md` 4).
    scroll: gpui::ScrollHandle,
    bar: hbs_ui::scrollbar::Scrollbar,
}
impl EventEmitter<NewProjectEvent> for NewProjectWizard {}
impl gpui::Focusable for NewProjectWizard {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        match NewProjectField::ALL
            .into_iter()
            .find(|f| f.step() == self.step)
        {
            Some(field) => self.inputs[field as usize].input.focus_handle(cx),
            None => self.focus[NewProjectAct::Create as usize].clone(),
        }
    }
}
impl NewProjectWizard {
    /// A wizard over the registry supply `registries`, its folder field holding `folder` (the
    /// folder a person chose in the system window).
    pub fn new(
        registries: Entity<Registries>,
        folder: &Path,
        look: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let inputs: Vec<Input> = NewProjectField::ALL
            .iter()
            .enumerate()
            .map(|(i, field)| Self::field(*field, &look, 10 + i as isize, window, cx))
            .collect();
        // A folder the field does not take stays out of it, and the status says why; the place
        // step then asks for one.
        let status = match inputs[NewProjectField::Folder as usize]
            .input
            .update(cx, |i, cx| {
                i.set_value(&folder.display().to_string(), window, cx)
            }) {
            Ok(()) => None,
            Err(error) => Some(input_said(error)),
        };
        cx.subscribe(&registries, |this, _, _: &RegistryEvent, cx| {
            // What the registry declares may have changed: the steps are checked again from the
            // first, with what was typed and added kept.
            if this.writing || this.created {
                return;
            }
            this.draft = Rc::new(());
            this.chosen = Chosen::default();
            this.step = NewProjectStep::Place;
            this.offer_all(cx);
            cx.notify();
        })
        .detach();
        cx.observe(&look, |this, _, cx| {
            for p in this.inputs.iter_mut().filter_map(|i| i.pick.as_mut()) {
                p.offered = None;
            }
            this.offer_all(cx);
            this.summarize(cx);
            cx.notify();
        })
        .detach();
        let scroll = gpui::ScrollHandle::new();
        let mut w = Self {
            registries,
            look,
            inputs,
            step: NewProjectStep::Place,
            step_focus: std::array::from_fn(|i| focus_handle(60 + i as isize, cx)),
            focus: std::array::from_fn(|i| focus_handle(40 + i as isize, cx)),
            chosen: Chosen::default(),
            roles: Vec::new(),
            limits: Vec::new(),
            summary: Vec::new(),
            status,
            writing: false,
            created: false,
            draft: Rc::new(()),
            bar: hbs_ui::scrollbar::Scrollbar::new(
                hbs_ui::scrollbar::ScrollAxis::Vertical,
                scroll.clone(),
            ),
            scroll,
        };
        w.offer_all(cx);
        w
    }
    /// The form's bar as last painted (BB3-UI F1): `None` while the step fits its window.
    pub fn scrollbar_frame(&self) -> Option<hbs_ui::scrollbar::ScrollbarFrame> {
        self.bar.frame()
    }
    /// The wizard an AI operation opens (contract 59, 3.2, `new_project`): besides the folder
    /// [`Self::new`] puts in, the project name of step 1 and the DUT profile name of step 2 are
    /// filled in with `project` and `profile` as given. The wizard stays at its first step and
    /// checks nothing here: the person goes on with [다음], and the steps check the fields as
    /// they check what a person typed. A text the field does not take stays out of it, and the
    /// status says why (as for the folder).
    pub fn fill_names(
        &mut self,
        project: &str,
        profile: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for (field, text) in [
            (NewProjectField::Project, project),
            (NewProjectField::Dut, profile),
        ] {
            let filled = self.inputs[field as usize]
                .input
                .update(cx, |i, cx| i.set_value(text, window, cx));
            if let Err(error) = filled {
                self.status = Some(input_said(error));
            }
        }
        cx.notify();
    }
    fn field(
        field: NewProjectField,
        look: &Entity<UiAppearance>,
        tab: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Input {
        if field.picks() {
            let combo =
                cx.new(|cx| ComboBox::new(look.clone(), InputTextStyle::Ui, tab, window, cx));
            let input = combo.read(cx).input();
            let sub = cx.subscribe_in(&combo, window, move |w, combo, event, window, cx| {
                w.pick_event(field, combo, event, window, cx)
            });
            Input {
                input,
                pick: Some(Pick {
                    combo,
                    offered: None,
                    placed: None,
                }),
                _sub: sub,
            }
        } else {
            let input =
                cx.new(|cx| TextInput::new(look.clone(), InputTextStyle::Ui, tab, window, cx));
            let sub = cx.subscribe(&input, |w, _, event: &TextInputEvent, cx| match event {
                TextInputEvent::Cancelled => w.cancel(cx),
                TextInputEvent::Rejected(error) => w.input_rejected(*error, cx),
                // The kit's words, in one language: kept as made.
                TextInputEvent::RenderFailed(reason) => {
                    w.status = Some(Said::Once(reason.clone()));
                    cx.notify();
                }
                TextInputEvent::Changed(_) | TextInputEvent::Confirmed(_) => {}
            });
            Input {
                input,
                pick: None,
                _sub: sub,
            }
        }
    }
    fn lang(&self, cx: &App) -> UiLanguage {
        self.look.read(cx).snapshot().language
    }
    /// Escape or [Close]: closes without writing, except while a write goes on (its result is
    /// still to be reported).
    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.writing {
            self.status = Some(unavailable_said(SAVING_REASON));
            cx.notify();
            return;
        }
        cx.emit(NewProjectEvent::Cancel);
    }
    fn ready(&self, cx: &App) -> Option<RegistryReady> {
        match self.registries.read(cx).state().as_ref() {
            RegistryState::Ready(r) => Some(r.clone()),
            _ => None,
        }
    }
    fn types(&self, cx: &App) -> Vec<NewProjectType> {
        self.ready(cx)
            .map(|ready| hbs_workspace::new_project_types(&ready))
            .unwrap_or_default()
    }
    fn value<'a>(&self, field: NewProjectField, cx: &'a App) -> &'a str {
        self.inputs[field as usize].input.read(cx).value().trim()
    }
    /// The step on screen.
    pub fn step(&self) -> NewProjectStep {
        self.step
    }
    /// The text input of `field` (for a picker, the input of its combo box).
    pub fn input(&self, field: NewProjectField) -> Entity<TextInput> {
        self.inputs[field as usize].input.clone()
    }
    /// The combo box of a field that picks from a list; `None` for a field that takes a new
    /// name or value.
    pub fn picker(&self, field: NewProjectField) -> Option<Entity<ComboBox>> {
        self.inputs[field as usize]
            .pick
            .as_ref()
            .map(|p| p.combo.clone())
    }
    /// The status line in the window's language: what the last step, check or write said.
    pub fn message(&self, cx: &App) -> &str {
        self.status_in(self.lang(cx))
    }
    /// The status line in `lang`; empty while nothing is said.
    fn status_in(&self, lang: UiLanguage) -> &str {
        self.status.as_ref().map_or("", |said| said.text(lang))
    }
    /// The roles added, in order.
    pub fn roles(&self) -> &[NewProjectRole] {
        &self.roles
    }
    /// The limits applied, in order.
    pub fn limits(&self) -> &[NewProjectLimit] {
        &self.limits
    }
    /// The files the last step composed, shown before [Create]; `None` before that step.
    pub fn files(&self) -> Option<&NewProjectFiles> {
        self.chosen.files.as_ref()
    }
    /// What `field`'s picker offers now, built from the registry's declarations and the roles
    /// added; never from a name's meaning.
    pub fn offers(&self, field: NewProjectField, cx: &App) -> Vec<NewProjectOffer> {
        let lang = self.lang(cx);
        let types = self.types(cx);
        let type_of = |text: &str| {
            TypeId::parse(text).and_then(|id| types.iter().find(|t| t.id == id).cloned())
        };
        match field {
            NewProjectField::Type => types
                .iter()
                .map(|t| NewProjectOffer {
                    name: t.id.to_string(),
                    detail: t.title.clone(),
                    refused: t.refused.as_ref().map(|r| r.text(model(lang)).to_owned()),
                })
                .collect(),
            NewProjectField::Safe => type_of(self.value(NewProjectField::Type, cx))
                .map(|t| {
                    t.safe_positions
                        .iter()
                        .map(|p| NewProjectOffer {
                            name: p.as_str().to_owned(),
                            detail: (t.safe_default.as_ref() == Some(p))
                                .then(|| lang.label("Default", "기본").to_owned()),
                            refused: None,
                        })
                        .collect()
                })
                .unwrap_or_default(),
            NewProjectField::LimitRole => self
                .roles
                .iter()
                .map(|r| NewProjectOffer {
                    name: r.name.as_str().to_owned(),
                    detail: Some(r.kind.to_string()),
                    refused: None,
                })
                .collect(),
            NewProjectField::LimitKind => {
                let role = self.value(NewProjectField::LimitRole, cx);
                self.roles
                    .iter()
                    .find(|r| r.name.as_str() == role)
                    .and_then(|r| types.iter().find(|t| t.id == r.kind))
                    .map(|t| {
                        let detail =
                            hbs_ui::ui_format!(lang, "Limit kind · {}", "한계 종류 · {}", t.id);
                        t.limit_kinds
                            .iter()
                            .map(|k| NewProjectOffer {
                                name: k.as_str().to_owned(),
                                detail: Some(detail.clone()),
                                refused: None,
                            })
                            .collect()
                    })
                    .unwrap_or_default()
            }
            _ => Vec::new(),
        }
    }
    /// Gives `field`'s picker the offers that hold its text, unless it has them already.
    fn offer(&mut self, field: NewProjectField, cx: &mut Context<Self>) {
        let offers = self.offers(field, cx);
        let Some(pick) = self.inputs[field as usize].pick.as_mut() else {
            return;
        };
        let text = pick.combo.read(cx).input().read(cx).value().to_owned();
        let list = candidates(&text, &offers);
        if pick
            .offered
            .as_ref()
            .is_some_and(|(given, old)| *given == text && *old == list)
        {
            return;
        }
        match pick
            .combo
            .update(cx, |c, cx| c.set_candidates(text.clone(), list.clone(), cx))
        {
            Ok(taken) => pick.offered = taken.then_some((text, list)),
            Err(error) => {
                pick.offered = None;
                self.status = Some(Said::Both(said(|lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "List of names not shown · Candidate {} · {}",
                        "이름 목록을 보일 수 없음 · 후보 {} · {}",
                        error.index,
                        error.kind.message_in(lang)
                    )
                })));
            }
        }
    }
    fn offer_all(&mut self, cx: &mut Context<Self>) {
        for field in NewProjectField::ALL.into_iter().filter(|f| f.picks()) {
            self.offer(field, cx);
        }
    }
    fn input_rejected(&mut self, error: InputError, cx: &mut Context<Self>) {
        self.status = Some(input_said(error));
        cx.notify();
    }
    fn pick_event(
        &mut self,
        field: NewProjectField,
        combo: &Entity<ComboBox>,
        event: &ComboBoxEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            ComboBoxEvent::Changed(value) => {
                // A new text: the list answers it again, and a chosen name opens no list.
                let placed = self.inputs[field as usize]
                    .pick
                    .as_mut()
                    .is_some_and(|pick| {
                        pick.offered = None;
                        pick.placed
                            .take()
                            .is_some_and(|placed| placed == value.as_ref())
                    });
                self.offer(field, cx);
                // The positions offered are the chosen type's; the kinds, the chosen role's.
                match field {
                    NewProjectField::Type => self.offer(NewProjectField::Safe, cx),
                    NewProjectField::LimitRole => self.offer(NewProjectField::LimitKind, cx),
                    _ => {}
                }
                if placed {
                    combo.update(cx, |c, cx| c.close(cx));
                }
                cx.notify();
            }
            ComboBoxEvent::Selected { id, .. } => {
                let input = combo.read(cx).input();
                let text = id.to_string();
                if let Some(pick) = self.inputs[field as usize].pick.as_mut() {
                    pick.placed = Some(text.clone());
                }
                if let Err(error) = input.update(cx, |i, cx| i.set_value(&text, window, cx)) {
                    self.input_rejected(error, cx);
                }
                cx.notify();
            }
            // Escape on a closed list: the field gives the key up, as a plain field does.
            ComboBoxEvent::Cancelled => self.cancel(cx),
            ComboBoxEvent::Rejected(error) => self.input_rejected(*error, cx),
            // The kit's words, in one language: kept as made.
            ComboBoxEvent::RenderFailed(reason) => {
                self.status = Some(Said::Once(reason.clone()));
                cx.notify();
            }
            ComboBoxEvent::Confirmed(_) | ComboBoxEvent::OpenChanged(_) => {}
        }
    }
    /// Shows `step`, its first field focused. Back is always allowed; forward only through
    /// [`NewProjectWizard::next`].
    fn show(&mut self, step: NewProjectStep, window: &mut Window, cx: &mut Context<Self>) {
        self.step = step;
        self.offer_all(cx);
        let handle = gpui::Focusable::focus_handle(self, cx);
        window.focus(&handle, cx);
        cx.notify();
    }
    /// Goes back to an earlier step; what was typed and added stays.
    pub fn back_to(&mut self, step: NewProjectStep, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(reason) = self.busy() {
            self.status = Some(unavailable_said(reason));
            cx.notify();
            return;
        }
        if step > self.step {
            self.status = Some(Said::Both(finish_first()));
            cx.notify();
            return;
        }
        self.draft = Rc::new(());
        self.show(step, window, cx);
    }
    /// [Next]: checks the step on screen against the declarations and the steps before it and
    /// goes on, or says why not and stays. The place is checked on the background executor
    /// without writing; the roles and the limits by the writer's own composition.
    pub fn next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(reason) = self.busy() {
            self.status = Some(unavailable_said(reason));
            cx.notify();
            return;
        }
        let checked = match self.step {
            NewProjectStep::Place => self.check_place(window, cx),
            NewProjectStep::Profile => self.check_profile(window, cx),
            NewProjectStep::Roles | NewProjectStep::Limits => self.compose_then(window, cx),
            NewProjectStep::Confirm => Err(said(|lang| {
                lang.label(
                    "Create the project or close",
                    "프로젝트를 만들거나 닫으세요",
                )
                .to_owned()
            })),
        };
        if let Err(message) = checked {
            self.status = Some(Said::Both(message));
            cx.notify();
        }
    }
    fn check_place(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), LocalizedText> {
        let folder = self.value(NewProjectField::Folder, cx).to_owned();
        if folder.is_empty() {
            return Err(refused_said(NewProjectField::Folder, |lang| {
                lang.label("Folder required", "폴더 필요").to_owned()
            }));
        }
        let name = self.value(NewProjectField::Project, cx).to_owned();
        if Name::new(&name).is_none() {
            return Err(invalid_name(NewProjectField::Project));
        }
        let folder = PathBuf::from(folder);
        let at = folder.clone();
        let named = name.clone();
        let job = cx.background_spawn(async move { hbs_workspace::new_project_place(&at, &named) });
        let epoch = Rc::new(());
        self.draft = epoch.clone();
        self.status = None;
        cx.spawn_in(window, async move |this, cx| {
            let result = job.await;
            let _ = this.update_in(cx, |this, window, cx| {
                if !Rc::ptr_eq(&this.draft, &epoch) || this.step != NewProjectStep::Place {
                    return;
                }
                match result {
                    Ok(root) => {
                        this.chosen.place = Some((folder, name, root));
                        this.status = None;
                        this.show(NewProjectStep::Profile, window, cx);
                    }
                    Err(reason) => {
                        this.status =
                            Some(Said::Both(refused_said(NewProjectField::Folder, |lang| {
                                reason.text(model(lang)).to_owned()
                            })));
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        Ok(())
    }
    fn check_profile(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), LocalizedText> {
        let dut = Name::new(self.value(NewProjectField::Dut, cx))
            .ok_or_else(|| invalid_name(NewProjectField::Dut))?;
        self.chosen.dut = Some(dut);
        self.status = None;
        self.show(NewProjectStep::Roles, window, cx);
        Ok(())
    }
    /// The draft of the steps so far.
    fn draft_of(&self, limits: Vec<NewProjectLimit>) -> Result<NewProject, LocalizedText> {
        let dut = self.chosen.dut.clone().ok_or_else(finish_first)?;
        Ok(NewProject {
            dut,
            roles: self.roles.clone(),
            limits,
        })
    }
    /// [Next] on the roles or the limits: the writer composes the draft on the background
    /// executor (nothing is written); a refusal stays on the step, and leaving the limits keeps
    /// the files for the last step.
    fn compose_then(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), LocalizedText> {
        let ready = self.ready(cx).ok_or_else(registry_not_ready)?;
        let draft = self.draft_of(self.limits.clone())?;
        let generation = ready.snapshot().generation;
        let from = self.step;
        let job = cx.background_spawn(async move { draft.compose(&ready) });
        let epoch = Rc::new(());
        self.draft = epoch.clone();
        self.status = None;
        cx.spawn_in(window, async move |this, cx| {
            let result = job.await;
            let _ = this.update_in(cx, |this, window, cx| {
                if !Rc::ptr_eq(&this.draft, &epoch) || this.step != from {
                    return;
                }
                if this
                    .ready(cx)
                    .is_none_or(|r| r.snapshot().generation != generation)
                {
                    this.status = Some(stale_registry());
                    cx.notify();
                    return;
                }
                match (result, from.after()) {
                    (Ok(files), Some(step)) => {
                        this.chosen.files = (step == NewProjectStep::Confirm).then_some(files);
                        this.status = None;
                        this.show(step, window, cx);
                    }
                    (Ok(_), None) => {}
                    (Err(reason), _) => {
                        this.status = Some(Said::Both(reason));
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        Ok(())
    }
    /// [Add role]: the role's name, a type the registry declares that a new project can use, and
    /// a safe position that type declares (needed when it has no default); a role of the same
    /// name is replaced. Nothing is written.
    pub fn add_role(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), LocalizedText> {
        if self.ready(cx).is_none() {
            return Err(registry_not_ready());
        }
        let role = Name::new(self.value(NewProjectField::Role, cx))
            .ok_or_else(|| invalid_name(NewProjectField::Role))?;
        let text = self.value(NewProjectField::Type, cx);
        let kind = TypeId::parse(text)
            .and_then(|id| self.types(cx).into_iter().find(|t| t.id == id))
            .ok_or_else(|| {
                refused_said(NewProjectField::Type, |lang| {
                    lang.label(
                        "Not a type the registry declares",
                        "레지스트리가 선언한 타입이 아님",
                    )
                    .to_owned()
                })
            })?;
        if let Some(reason) = &kind.refused {
            return Err(refused_said(NewProjectField::Type, |lang| {
                reason.text(model(lang)).to_owned()
            }));
        }
        let word = self.value(NewProjectField::Safe, cx);
        let safe = if word.is_empty() {
            if kind.needs_safe_position() {
                return Err(refused_said(NewProjectField::Safe, |lang| {
                    lang.label(
                        "A safe position is required: the type has no default",
                        "안전 위치 필요: 타입에 기본 위치가 없음",
                    )
                    .to_owned()
                }));
            }
            None
        } else {
            let found = Name::new(word).filter(|w| kind.safe_positions.contains(w));
            if found.is_none() {
                return Err(refused_said(NewProjectField::Safe, |lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "Safe position {word} is not declared by the type",
                        "타입이 선언하지 않은 안전 위치 {word}"
                    )
                }));
            }
            found
        };
        let added = NewProjectRole {
            name: role.clone(),
            kind: kind.id,
            safe,
        };
        match self.roles.iter_mut().find(|r| r.name == role) {
            Some(previous) => {
                if previous.kind != added.kind {
                    // Its limits were the old type's kinds.
                    self.limits.retain(|l| l.role != role);
                }
                *previous = added;
            }
            None => self.roles.push(added),
        }
        self.chosen.files = None;
        self.summarize(cx);
        self.status = Some(Said::Both(said(|lang| {
            hbs_ui::ui_format!(lang, "Role {} added", "역할 {} 추가함", role.as_str())
        })));
        // The next role is named afresh; the type and its position stay for one of the same.
        let input = self.input(NewProjectField::Role);
        if let Err(error) = input.update(cx, |i, cx| i.set_value("", window, cx)) {
            self.input_rejected(error, cx);
        }
        self.offer(NewProjectField::LimitRole, cx);
        Ok(())
    }
    /// [Remove role]: the role named in the role's field, with its limits.
    pub fn remove_role(&mut self, cx: &mut Context<Self>) -> Result<(), LocalizedText> {
        let name = self.value(NewProjectField::Role, cx).to_owned();
        let at = self
            .roles
            .iter()
            .position(|r| r.name.as_str() == name)
            .ok_or_else(|| {
                refused_said(NewProjectField::Role, |lang| {
                    lang.label("Not a role added", "추가한 역할이 아님")
                        .to_owned()
                })
            })?;
        self.roles.remove(at);
        self.limits.retain(|l| l.role.as_str() != name);
        self.chosen.files = None;
        self.summarize(cx);
        self.offer(NewProjectField::LimitRole, cx);
        self.status = None;
        Ok(())
    }
    /// The limit the limits step's fields name: a role added, a limit kind its type declares
    /// and a maximum.
    fn limit_of(&self, cx: &App) -> Result<NewProjectLimit, LocalizedText> {
        let text = self.value(NewProjectField::LimitRole, cx);
        let role = self
            .roles
            .iter()
            .find(|r| r.name.as_str() == text)
            .ok_or_else(|| {
                refused_said(NewProjectField::LimitRole, |lang| {
                    lang.label("Not a role added", "추가한 역할이 아님")
                        .to_owned()
                })
            })?;
        let text = self.value(NewProjectField::LimitKind, cx);
        let declared = self
            .types(cx)
            .into_iter()
            .find(|t| t.id == role.kind)
            .map(|t| t.limit_kinds)
            .unwrap_or_default();
        let kind = Name::new(text)
            .filter(|k| declared.contains(k))
            .ok_or_else(|| {
                refused_said(NewProjectField::LimitKind, |lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "Limit kind {text} is not declared by the type",
                        "타입이 선언하지 않은 한계 종류 {text}"
                    )
                })
            })?;
        Ok(NewProjectLimit {
            role: role.name.clone(),
            kind,
            min: Some(self.value(NewProjectField::Min, cx).to_owned()).filter(|m| !m.is_empty()),
            max: self.value(NewProjectField::Max, cx).to_owned(),
        })
    }
    /// [Apply limit]: the limit's role and kind are checked against the roles and the role's
    /// type; then the writer composes the draft with it on the background executor, so a value
    /// and unit its decoder does not read is refused here. A limit of the same role and kind is
    /// replaced. Nothing is written.
    pub fn apply_limit(&mut self, cx: &mut Context<Self>) -> Result<(), LocalizedText> {
        let ready = self.ready(cx).ok_or_else(registry_not_ready)?;
        let limit = self.limit_of(cx)?;
        if limit.max.is_empty() {
            return Err(refused_said(NewProjectField::Max, |lang| {
                lang.label("A value and unit is required", "값과 단위 필요")
                    .to_owned()
            }));
        }
        let mut limits = self.limits.clone();
        match limits
            .iter_mut()
            .find(|l| l.role == limit.role && l.kind == limit.kind)
        {
            Some(previous) => *previous = limit,
            None => limits.push(limit),
        }
        let draft = self.draft_of(limits.clone())?;
        let generation = ready.snapshot().generation;
        let job = cx.background_spawn(async move { draft.compose(&ready) });
        let epoch = Rc::new(());
        self.draft = epoch.clone();
        self.status = None;
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                if !Rc::ptr_eq(&this.draft, &epoch) || this.step != NewProjectStep::Limits {
                    return;
                }
                if this
                    .ready(cx)
                    .is_none_or(|r| r.snapshot().generation != generation)
                {
                    this.status = Some(stale_registry());
                    cx.notify();
                    return;
                }
                match result {
                    Ok(_) => {
                        this.limits = limits;
                        this.chosen.files = None;
                        this.summarize(cx);
                        this.status = Some(Said::Both(said(|lang| {
                            lang.label("Limit applied", "한계 적용함").to_owned()
                        })));
                    }
                    Err(reason) => this.status = Some(Said::Both(reason)),
                }
                cx.notify();
            });
        })
        .detach();
        Ok(())
    }
    /// [Remove limit]: the limit of the role and kind the fields name.
    pub fn remove_limit(&mut self, cx: &mut Context<Self>) -> Result<(), LocalizedText> {
        let role = self.value(NewProjectField::LimitRole, cx).to_owned();
        let kind = self.value(NewProjectField::LimitKind, cx).to_owned();
        let at = self
            .limits
            .iter()
            .position(|l| l.role.as_str() == role && l.kind.as_str() == kind)
            .ok_or_else(|| {
                refused_said(NewProjectField::LimitKind, |lang| {
                    lang.label("Not a limit applied", "적용한 한계가 아님")
                        .to_owned()
                })
            })?;
        self.limits.remove(at);
        self.chosen.files = None;
        self.summarize(cx);
        self.status = None;
        Ok(())
    }
    /// [Create]: writes the files the last step showed into the place the first step checked,
    /// on the background executor (`hbs_workspace::create_new_project`, which checks the place
    /// again and replaces nothing). The result is the status; a project made is reported.
    pub fn create(&mut self, cx: &mut Context<Self>) -> Result<(), LocalizedText> {
        let (Some((folder, name, _)), Some(files)) =
            (self.chosen.place.clone(), self.chosen.files.clone())
        else {
            return Err(finish_first());
        };
        self.writing = true;
        let job = cx.background_spawn(async move {
            hbs_workspace::create_new_project(&folder, &name, &files)
        });
        self.status = Some(Said::Both(said(|lang| saving(lang).to_owned())));
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                this.writing = false;
                match result {
                    Ok(created) => {
                        this.created = true;
                        this.status = Some(Said::Both(said(|lang| {
                            format!(
                                "{} · {}",
                                hbs_schema::language::StatusWord::Saved.text(model(lang)),
                                created.root.display()
                            )
                        })));
                        cx.emit(NewProjectEvent::Created(created));
                    }
                    Err(reason) => {
                        this.status = Some(Said::Both(said(|lang| {
                            hbs_ui::ui_format!(
                                lang,
                                "Could not save · {}",
                                "저장하지 못함 · {}",
                                reason.text(model(lang))
                            )
                        })));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
        Ok(())
    }
    /// Why nothing can be asked now, in both languages: a write is going on or done.
    fn busy(&self) -> Option<UiPhrase> {
        if self.writing {
            Some(SAVING_REASON)
        } else if self.created {
            Some(UiPhrase::new("saved", "저장됨"))
        } else {
            None
        }
    }
    /// The lines of the roles and limits added, in the window's language.
    fn summarize(&mut self, cx: &App) {
        let lang = self.lang(cx);
        let mut lines: Vec<SharedString> = self
            .roles
            .iter()
            .map(|r| {
                let mut line = hbs_ui::ui_format!(
                    lang,
                    "Role {} · {}",
                    "역할 {} · {}",
                    r.name.as_str(),
                    r.kind
                );
                if let Some(word) = &r.safe {
                    line.push_str(&hbs_ui::ui_format!(
                        lang,
                        " · Safe position {}",
                        " · 안전 위치 {}",
                        word.as_str()
                    ));
                }
                line.into()
            })
            .collect();
        lines.extend(self.limits.iter().map(|l| {
            let min = l
                .min
                .as_deref()
                .map(|m| hbs_ui::ui_format!(lang, " · Minimum {m}", " · 최소 {m}"));
            SharedString::from(hbs_ui::ui_format!(
                lang,
                "Limit {} · {}.{}{} · Maximum {}",
                "한계 {} · {}.{}{} · 최대 {}",
                l.limit_name(),
                l.role.as_str(),
                l.kind.as_str(),
                min.unwrap_or_default(),
                l.max
            ))
        }));
        self.summary = lines;
    }
    /// Runs the button `act`, or says why it cannot.
    pub fn act(&mut self, act: NewProjectAct, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(reason) = self.act_phrase(act) {
            self.status = Some(unavailable_said(reason));
            cx.notify();
            return;
        }
        let result = match act {
            NewProjectAct::Back => {
                if let Some(step) = self.step.before() {
                    self.back_to(step, window, cx);
                }
                Ok(())
            }
            NewProjectAct::Next => {
                self.next(window, cx);
                Ok(())
            }
            NewProjectAct::AddRole => self.add_role(window, cx),
            NewProjectAct::RemoveRole => self.remove_role(cx),
            NewProjectAct::ApplyLimit => self.apply_limit(cx),
            NewProjectAct::RemoveLimit => self.remove_limit(cx),
            NewProjectAct::Create => self.create(cx),
            NewProjectAct::Close => {
                self.cancel(cx);
                Ok(())
            }
        };
        if let Err(message) = result {
            self.status = Some(Said::Both(message));
        }
        cx.notify();
    }
    /// Why `act` cannot act on the step on screen, in the window's language; `None` while it
    /// can.
    pub fn act_reason(&self, act: NewProjectAct, cx: &App) -> Option<&'static str> {
        let lang = self.lang(cx);
        self.act_phrase(act).map(|reason| reason.text(lang))
    }
    /// Why `act` cannot act on the step on screen, in both languages; `None` while it can.
    fn act_phrase(&self, act: NewProjectAct) -> Option<UiPhrase> {
        if act == NewProjectAct::Close {
            return self.writing.then_some(SAVING_REASON);
        }
        if let Some(reason) = self.busy() {
            return Some(reason);
        }
        match act {
            NewProjectAct::Back if self.step == NewProjectStep::Place => {
                Some(UiPhrase::new("no step before", "앞 단계 없음"))
            }
            NewProjectAct::Next if self.step == NewProjectStep::Confirm => {
                Some(UiPhrase::new("no step after", "다음 단계 없음"))
            }
            NewProjectAct::Create if self.chosen.files.is_none() => Some(UiPhrase::new(
                "finish the steps before it first",
                "앞 단계를 먼저 마쳐야 함",
            )),
            _ => None,
        }
    }
    fn field_element(&self, field: NewProjectField) -> AnyElement {
        let input = &self.inputs[field as usize];
        match &input.pick {
            Some(pick) => pick.combo.clone().into_any_element(),
            None => input.input.clone().into_any_element(),
        }
    }
}

/// `저장 중` (ux.md 3, `Saving`): the files of the project are being written.
fn saving(lang: UiLanguage) -> &'static str {
    hbs_schema::language::StatusWord::Saving.text(model(lang))
}

/// The reason of `쓸 수 없음(저장 중)`: the files of the project are being written.
const SAVING_REASON: UiPhrase = UiPhrase::new("saving", "저장 중");

/// `쓸 수 없음({reason})`.
fn unavailable(lang: UiLanguage, reason: &str) -> String {
    hbs_ui::ui_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})")
}

/// `쓸 수 없음({reason})` in both languages.
fn unavailable_said(reason: UiPhrase) -> Said {
    Said::Both(said(|lang| unavailable(lang, reason.text(lang))))
}

impl Render for NewProjectWizard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang(cx);
        let mut root = div()
            .id("new-project-form")
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape"
                    && event.keystroke.modifiers == gpui::Modifiers::default()
                {
                    this.cancel(cx);
                    cx.stop_propagation();
                }
            }))
            .debug_selector(|| "new-project-form".into())
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .flex()
            .flex_col()
            .child(lang.label("New project", "새 프로젝트"));
        let mut strip = div().flex().flex_wrap();
        for (i, step) in NewProjectStep::ALL.into_iter().enumerate() {
            let this = cx.weak_entity();
            let reason = (step > self.step).then(|| {
                SharedString::from(lang.label(
                    "Unavailable (finish the steps before it first)",
                    "쓸 수 없음(앞 단계를 먼저 마쳐야 함)",
                ))
            });
            strip = strip.child(
                Button::new(
                    SharedString::from(format!("new-project-step-{}", i + 1)),
                    format!("{} {}", i + 1, step.title(lang)),
                    &self.step_focus[i],
                    self.look.clone(),
                )
                .selected(step == self.step)
                .unavailable(reason)
                .on_activate(move |window, cx| {
                    let _ = this.update(cx, |w, cx| w.back_to(step, window, cx));
                }),
            );
        }
        root = root.child(strip);
        for field in NewProjectField::ALL
            .into_iter()
            .filter(|f| f.step() == self.step)
        {
            root = root
                .child(hbs_ui::painted_text(SharedString::from(field.label(lang))))
                .child(self.field_element(field));
        }
        if matches!(self.step, NewProjectStep::Roles | NewProjectStep::Limits) {
            for line in &self.summary {
                root = root.child(hbs_ui::painted_text(line.clone()));
            }
        }
        if self.step == NewProjectStep::Confirm {
            if let Some((_, _, place)) = &self.chosen.place {
                root = root.child(hbs_ui::painted_text(SharedString::from(
                    hbs_ui::ui_format!(
                        lang,
                        "Project folder · {}",
                        "프로젝트 폴더 · {}",
                        place.display()
                    ),
                )));
            }
            if let Some(files) = &self.chosen.files {
                for (file, _) in files.files() {
                    root = root.child(hbs_ui::painted_text(SharedString::from(
                        hbs_ui::ui_format!(lang, "File · {file}", "파일 · {file}"),
                    )));
                }
            }
            for line in &self.summary {
                root = root.child(hbs_ui::painted_text(line.clone()));
            }
        }
        let mut buttons = div().flex().flex_wrap();
        for (i, act) in NewProjectAct::ALL.into_iter().enumerate() {
            if !act.shown(self.step) {
                continue;
            }
            let this = cx.weak_entity();
            let reason = self
                .act_reason(act, cx)
                .map(|reason| SharedString::from(unavailable(lang, reason)));
            buttons = buttons.child(
                Button::new(act.id(), act.label(lang), &self.focus[i], self.look.clone())
                    .unavailable(reason)
                    .on_activate(move |window, cx| {
                        let _ = this.update(cx, |w, cx| w.act(act, window, cx));
                    }),
            );
        }
        // A step taller than its window scrolls with the kit's bar (BB3-UI F1).
        let style = self.look.read(cx).snapshot();
        div()
            .relative()
            .size_full()
            .child(
                root.child(buttons)
                    .child(hbs_ui::painted_text(SharedString::from(
                        self.status_in(lang).to_owned(),
                    ))),
            )
            .child(self.bar.element(style))
    }
}
