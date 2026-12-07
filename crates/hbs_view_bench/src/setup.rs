//! The bench setup wizard (FX-WIZ, FR-UXB-21; ADR 0072 decision 1, `ux.md` 2.3, DUT-7,
//! DUT-11). It goes in the design's order, one step at a time: device type → driver → roles
//! and limits → this PC's values → files to write.
//!
//! - A step's pickers offer what the registry declares for the choices of the steps before it
//!   (types, drivers, transports, the driver's identity fields, channels and groups, the type's
//!   safe positions and limit kinds) and what the discovery found (addresses and the clues the
//!   system gave of them). The lists are made when a field's text or a choice changes, never in
//!   render, and searched by the text typed.
//! - A value typed that is in no list is refused at its step with the reason; the next step is
//!   reached only through [Next], which checks the step. Going back keeps what was typed.
//! - A new bench is written in two layers: the shared layer of schema 2 (the name, each
//!   device's driver, the wiring) and this PC's local layer (each device's address and expected
//!   identity). A device added to a bench that is there changes only the lines it touches. The
//!   files are shown, path and text, before they are saved; the save writes what was shown.
//! - The driver step of a type no driver implements says why, lists the app folder's templates
//!   whose manifest declares a driver of the type, and offers [Place in project] and [Allow…].
//!   The wizard only asks: the assembly sends the template request through the pack manager's
//!   request and opens the pack manager's allow flow with its two confirmations.
//! - Nothing is placed, allowed, saved, chosen or checked without a person's press.
mod driver;
mod files;

use super::BenchEditorServices;
use crate::editor::{Said, in_both, said};
use driver::{DriverGuide, Placing, RowAction};
use files::{Preview, PreviewRow};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Render, SharedString,
    Subscription, Window, div, prelude::*,
};
use hbs_catalog::{SafeDecl, SafePosition};
use hbs_schema::language::LocalizedText;
use hbs_schema::{Name, TypeId, TypeName};
use hbs_station::{BenchRequest, DiscoveryCandidate, DiscoveryQuery, SessionState, StationEvent};
use hbs_ui::{
    Button, InputError, InputTextStyle, TextInput, TextInputEvent, UiAppearance, UiLanguage,
    combobox::{ComboBox, ComboBoxCandidate, ComboBoxEvent},
    focus_handle,
};
use hbs_workspace::{
    BenchAddition, BenchDriverFields, BenchSetup, ExistingBench, RegistryEvent, RegistryReady,
    RegistryState, SetupDevice, SetupLimits, SetupPlan, SetupRail, SetupRole, SetupWrite,
    SetupWriteEvent, TemplateShelf,
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

#[derive(Clone, Debug)]
pub enum SetupWizardEvent {
    /// Close the wizard now: nothing typed or applied is lost, or the files were saved.
    Cancel,
    /// The person asked to close while roles were applied or values typed: the assembly asks
    /// once before it closes (`ux.md` 2.3 「닫기」). `roles` is the number of applied roles.
    AskClose { roles: usize },
    /// Every file of the plan was written; `dut` and `bench` are the profile and the shared
    /// layer the setup wrote or changed.
    Saved {
        files: Vec<PathBuf>,
        dut: PathBuf,
        bench: PathBuf,
    },
    /// [Place in project] on a template row: the template folder to place. The answer comes
    /// back through [`BenchSetupWizard::template_answer`].
    PlaceTemplate { folder: Arc<Path> },
    /// [Allow…] on a pack row: the pack folder whose allow flow (inspection, the typed pack id,
    /// the confirmation) the assembly opens. The wizard stays on its step.
    Allow { folder: Arc<Path> },
    /// The end screen's [Choose as bench]: the status bar's choice of these files, with its own
    /// confirmation of a wiring change.
    ChooseBench { dut: PathBuf, bench: PathBuf },
    /// The end screen's [Start preflight]: the bench panel's same request.
    Preflight,
    /// Open the pack manager, with the pack `pack` chosen when given (the end screen's
    /// conformance test, the driver step's install of a pack).
    OpenPackManager { pack: Option<TypeName> },
}

/// What the wizard writes: a new bench, or a device added to the bench and DUT profile the
/// status bar chose (`ux.md` 2.3 「있는 벤치에 더하기」).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetupMode {
    New,
    Add { dut: Arc<Path>, bench: Arc<Path> },
}

/// The wizard's steps, in the design's order (ADR 0072 decision 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SetupStep {
    Type,
    Driver,
    Role,
    ThisPc,
    Files,
}
impl SetupStep {
    pub const ALL: [Self; 5] = [
        Self::Type,
        Self::Driver,
        Self::Role,
        Self::ThisPc,
        Self::Files,
    ];
    pub fn title(self, lang: UiLanguage) -> &'static str {
        match self {
            Self::Type => lang.label("Device type", "장비 타입"),
            Self::Driver => lang.label("Driver", "드라이버"),
            Self::Role => lang.label("Roles and limits", "역할과 한계"),
            Self::ThisPc => lang.label("Values of this PC", "이 PC 값"),
            Self::Files => lang.label("Files to write", "쓸 파일"),
        }
    }
    fn before(self) -> Option<Self> {
        Self::ALL.get((self as usize).checked_sub(1)?).copied()
    }
    fn after(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }
}

/// A field of the wizard. The fields with a list are picked with the kit's combo box. The
/// order is the order of the steps, and in a step the tab order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupField {
    Type,
    Driver,
    Device,
    Role,
    Route,
    Groups,
    Safe,
    LimitKind,
    LimitName,
    Min,
    Max,
    Feeds,
    Switches,
    Rail,
    Nominal,
    Low,
    High,
    Current,
    Dut,
    Bench,
    Transport,
    Address,
    IdentityKey,
    IdentityValue,
}
impl SetupField {
    pub const ALL: [Self; 24] = [
        Self::Type,
        Self::Driver,
        Self::Device,
        Self::Role,
        Self::Route,
        Self::Groups,
        Self::Safe,
        Self::LimitKind,
        Self::LimitName,
        Self::Min,
        Self::Max,
        Self::Feeds,
        Self::Switches,
        Self::Rail,
        Self::Nominal,
        Self::Low,
        Self::High,
        Self::Current,
        Self::Dut,
        Self::Bench,
        Self::Transport,
        Self::Address,
        Self::IdentityKey,
        Self::IdentityValue,
    ];
    pub fn step(self) -> SetupStep {
        match self {
            Self::Type => SetupStep::Type,
            Self::Driver => SetupStep::Driver,
            Self::Transport | Self::Address | Self::IdentityKey | Self::IdentityValue => {
                SetupStep::ThisPc
            }
            _ => SetupStep::Role,
        }
    }
    /// Whether the field picks from a list (a combo box) rather than takes a new name or value.
    pub fn picks(self) -> bool {
        matches!(
            self,
            Self::Type
                | Self::Driver
                | Self::Transport
                | Self::Address
                | Self::IdentityKey
                | Self::IdentityValue
                | Self::Route
                | Self::Groups
                | Self::Safe
                | Self::LimitKind
        )
    }
    fn label(self, lang: UiLanguage) -> &'static str {
        match self {
            Self::Type => lang.label("Device type", "장비 타입"),
            Self::Driver => lang.label("Driver", "드라이버"),
            Self::Transport => lang.label("Transport", "전송"),
            Self::Address => lang.label("Address", "주소"),
            Self::Device => lang.label("Device name", "장비 이름"),
            Self::IdentityKey => lang.label("Expected identity field", "기대 신원 항목"),
            Self::IdentityValue => lang.label("Expected identity value", "기대 신원 값"),
            Self::Role => lang.label("Role name", "역할 이름"),
            Self::Route => lang.label("Endpoint/channel (optional)", "끝점·채널 · 선택"),
            Self::Groups => lang.label(
                "Required groups, comma-separated",
                "필요한 그룹 · 쉼표 구분",
            ),
            Self::Safe => lang.label("Safe position (optional)", "안전 위치 · 선택"),
            Self::LimitKind => lang.label("Limit kind (optional)", "한계 종류 · 선택"),
            Self::LimitName => lang.label("Limit name", "한계 이름"),
            Self::Min => lang.label("Minimum value and unit (optional)", "최소값과 단위 · 선택"),
            Self::Max => lang.label("Maximum value and unit", "최대값과 단위"),
            Self::Feeds => lang.label("Supplied rail", "전원을 공급하는 레일"),
            Self::Switches => lang.label("Switched rail", "전환하는 레일"),
            Self::Rail => lang.label("Rail declaration · Name", "레일 선언 · 이름"),
            Self::Nominal => lang.label("Rated voltage", "정격 전압"),
            Self::Low => lang.label("Minimum voltage", "최소 전압"),
            Self::High => lang.label("Maximum voltage", "최대 전압"),
            Self::Current => lang.label("Maximum current", "최대 전류"),
            Self::Dut => lang.label("DUT profile name", "DUT 프로필 이름"),
            Self::Bench => lang.label("Bench name", "벤치 이름"),
        }
    }
}

/// The type the product's debugger pack templates implement (package ONB-2, IMP-003): the type
/// that `hbs-driver-gdb` and `hbs-driver-t32` take at their start, as a declaration. The Driver
/// step's guidance is for this type alone, never for a type whose name only looks like it.
const DEBUGGER_TYPE: &str = "debugger@1";
/// The debugger pack templates the app folder carries, each complete with its driver
/// (`target\app\templates\<folder>\`, laid out by `ops\build-app.ps1` and `ops\build-app.cmd`):
/// the folder, the pack id (the folder name a project's pack place needs) and what the driver
/// talks to, in English and Korean. `tests/setup` holds this table to the templates' manifests.
const DEBUGGER_TEMPLATES: [(&str, &str, &str, &str); 2] = [
    (
        "rsp_debugger",
        "example.rsp_debugger",
        "GDB remote server",
        "GDB 원격 서버",
    ),
    ("t32_debugger", "example.t32_debugger", "TRACE32", "TRACE32"),
];

/// What the Driver step says when no debugger pack is installed: the fixed word `디버거 팩
/// 없음` / `No debugger pack` and the way to install one from the app folder's templates. Made
/// outside render, when the step's offers are made.
#[derive(Clone, Debug, PartialEq, Eq)]
struct DebuggerGuidance {
    word: SharedString,
    install: SharedString,
}

/// The guidance for `kind` when it is [`DEBUGGER_TYPE`] and no driver of a selected pack of
/// `registry` implements it: no descriptor driver and no executable one (the debugger drivers
/// are executable drivers, which the wizard's driver list does not hold). `None` for any other
/// type, and while a pack declares a driver of the type, allowed on this PC or not.
fn missing_debugger_pack(
    lang: UiLanguage,
    kind: &TypeId,
    registry: &hbs_catalog::Registry,
) -> Option<DebuggerGuidance> {
    if TypeId::parse(DEBUGGER_TYPE).as_ref() != Some(kind) || driver::implemented(registry, kind) {
        return None;
    }
    let templates = DEBUGGER_TEMPLATES
        .iter()
        .map(|(folder, id, english, korean)| {
            let what = lang.label(english, korean);
            format!("templates\\{folder}\\ → {id}\\ · {what}")
        })
        .collect::<Vec<_>>()
        .join(", ");
    Some(DebuggerGuidance {
        word: hbs_schema::language::StatusWord::NoDebuggerPack
            .label_with(lang.labels())
            .into(),
        install: hbs_ui::ui_format!(
            lang,
            "To install: copy a template of the app folder to the folder of its pack id below the project's .hbstudio\\packs\\ ({templates}), declare the target in target.toml and allow the pack in the pack manager; then write the device of its driver in the bench file, which this wizard does not offer (manual, \"Debugger packs\")",
            "설치: 앱 폴더의 템플릿 하나를 프로젝트의 .hbstudio\\packs\\ 아래 팩 id의 폴더로 복사하고({templates}), target.toml에 타깃을 적고 팩 관리자에서 허용하세요. 그 드라이버의 장비는 이 마법사가 고르지 않으니 벤치 파일에 적으세요(설명서 「디버거 팩」)"
        )
        .into(),
    })
}

/// A name a picker offers, with what its declaration or the discovery says beside it, and why
/// it cannot be chosen (a driver of a pack this PC does not allow).
#[derive(Clone, Debug)]
struct Offer {
    name: String,
    detail: Option<String>,
    refused: Option<String>,
}
impl Offer {
    fn named(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            detail: None,
            refused: None,
        }
    }
}

/// The part of a field's text a picker searches and a choice replaces: the whole text, or for
/// the groups the name after the last comma.
fn searched(field: SetupField, text: &str) -> &str {
    match field {
        SetupField::Groups => text.rsplit(',').next().unwrap_or(text).trim(),
        _ => text.trim(),
    }
}
/// The text a choice of `name` leaves in the field whose text is `text`.
fn placed(field: SetupField, text: &str, name: &str) -> String {
    match (field, text.rsplit_once(',')) {
        (SetupField::Groups, Some((kept, _))) => format!("{kept}, {name}"),
        _ => name.to_owned(),
    }
}
/// The offers whose name holds the searched text (ASCII letters in either case), in their
/// order, the found part marked; every offer for an empty text. The kit neither filters nor
/// sorts (`hbs_ui.md` T068).
fn candidates(field: SetupField, text: &str, offers: &[Offer]) -> Vec<ComboBoxCandidate> {
    let needle = searched(field, text).to_ascii_lowercase();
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
/// The names a field's text lists: one, or for the groups each between the commas.
fn names(field: SetupField, text: &str) -> Vec<&str> {
    match field {
        SetupField::Groups => text
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect(),
        _ => Some(text.trim())
            .filter(|s| !s.is_empty())
            .into_iter()
            .collect(),
    }
}
/// The safe positions a type declares for a role to name (`SafeDecl::ByRole`), in file order;
/// none for a type with one fixed safe state or none (FX-WIZ2).
fn positions(safe: &SafeDecl) -> &[SafePosition] {
    match safe {
        SafeDecl::ByRole { positions, .. } => positions,
        SafeDecl::Fixed(_) | SafeDecl::None => &[],
    }
}
/// What the safe position picker offers for a type's declaration: its positions, the default
/// marked `Default` (FX-WIZ2).
fn safe_offers(lang: UiLanguage, safe: &SafeDecl) -> Vec<Offer> {
    let default = match safe {
        SafeDecl::ByRole { default, .. } => default.as_ref(),
        SafeDecl::Fixed(_) | SafeDecl::None => None,
    };
    positions(safe)
        .iter()
        .map(|p| Offer {
            name: p.word.as_str().to_owned(),
            detail: (default == Some(&p.word)).then(|| lang.label("Default", "기본").to_owned()),
            refused: None,
        })
        .collect()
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

/// What the steps passed so far chose; a step's [Next] sets its part.
#[derive(Clone, Default)]
struct Chosen {
    kind: Option<TypeId>,
    driver: Option<TypeName>,
    /// The device the `이 PC 값` step gives values to: the one the role step named at its
    /// [Next].
    device: Option<Name>,
}

/// The bench an addition goes to, as read when the wizard opened.
#[derive(Clone, Debug)]
struct Target {
    dut: Arc<Path>,
    bench: Arc<Path>,
    /// What the bench declares, or why it cannot take a device.
    existing: Option<Result<ExistingBench, LocalizedText>>,
}

/// The wizard's buttons besides the step strip and the rows of the driver step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Back,
    Next,
    Discover,
    Apply,
    Save,
    ChooseBench,
    Preflight,
    Conformance,
    Close,
}
const ACTS: [Act; 9] = [
    Act::Back,
    Act::Next,
    Act::Discover,
    Act::Apply,
    Act::Save,
    Act::ChooseBench,
    Act::Preflight,
    Act::Conformance,
    Act::Close,
];

pub struct BenchSetupWizard {
    services: BenchEditorServices,
    /// The project's folder: a new bench's files are written there, and its `.gitignore` is
    /// read for the local layer's line.
    folder: Arc<Path>,
    mode: SetupMode,
    target: Option<Target>,
    look: Entity<UiAppearance>,
    inputs: Vec<Input>,
    step: SetupStep,
    step_focus: [FocusHandle; 5],
    focus: [FocusHandle; 9],
    chosen: Chosen,
    devices: Vec<SetupDevice>,
    roles: Vec<SetupRole>,
    /// The discovery the wizard asked for and whether it went to the engine.
    waiting: Option<(DiscoveryQuery, bool)>,
    /// The discovery answer the address picker was last given.
    found: Option<Arc<[DiscoveryCandidate]>>,
    /// What the last step, discovery, press or save said, kept as said and drawn in the
    /// window's language of the moment (review I9, ACC-7.25); `None` while nothing is said.
    status: Option<Said>,
    added: SharedString,
    /// The Driver step's guidance while no debugger pack is installed for the chosen type
    /// ([`missing_debugger_pack`]); made with the step's offers.
    debugger: Option<DebuggerGuidance>,
    /// The app folder's templates as read once (`None`: not read yet, or no place was given).
    shelf: Option<Result<Arc<TemplateShelf>, LocalizedText>>,
    /// The template requests the wizard asked for and their answers, by template folder.
    placing: HashMap<Arc<Path>, Placing>,
    /// The driver step's reason, rows and next steps; made with the step's offers.
    guide: DriverGuide,
    /// The files the `쓸 파일` step shows and [Save] writes, and their preview.
    plan: Option<Arc<SetupPlan>>,
    preview: Preview,
    writer: Option<Entity<SetupWrite>>,
    /// The profile and shared layer a save wrote: the end screen's choices.
    saved: Option<(PathBuf, PathBuf)>,
    /// The bench file the status bar has chosen, as the assembly last gave it: the end
    /// screen's preflight is of the saved bench only once it is the chosen one.
    chosen_bench: Option<Arc<Path>>,
    draft: Rc<()>,
    /// The body's scroll place and its vertical bar: a step whose rows are taller than the
    /// dialog's body scrolls it with the kit's bar (BB3-UI F1, `ux.md` 4).
    body_scroll: gpui::ScrollHandle,
    body_bar: hbs_ui::scrollbar::Scrollbar,
}
/// One line per file: its path and its save state, in both languages.
fn save_states(writer: &Entity<SetupWrite>, cx: &App) -> Said {
    let writer = writer.read(cx);
    Said::Both(LocalizedText::render(|language| {
        writer
            .states_in(language)
            .into_iter()
            .map(|(p, s)| format!("{} · {s}", p.display()))
            .collect::<Vec<_>>()
            .join("\n")
    }))
}
/// [`refused`] in both languages, `reason` in each.
fn refused_said(field: SetupField, reason: impl Fn(UiLanguage) -> String) -> LocalizedText {
    said(|lang| refused(lang, field, &reason(lang)))
}
/// `Registry not ready` in both languages.
fn registry_not_ready() -> LocalizedText {
    said(|lang| {
        lang.label("Registry not ready", "레지스트리 준비 안 됨")
            .to_owned()
    })
}
/// `Device type selection required` in both languages.
fn type_required() -> LocalizedText {
    said(|lang| {
        lang.label("Device type selection required", "장비 타입 선택 필요")
            .to_owned()
    })
}
/// `Driver selection required` in both languages.
fn driver_required() -> LocalizedText {
    said(|lang| {
        lang.label("Driver selection required", "드라이버 선택 필요")
            .to_owned()
    })
}
/// `Discovered address selection required` in both languages.
fn address_required() -> LocalizedText {
    said(|lang| {
        lang.label(
            "Discovered address selection required",
            "탐색한 주소 선택 필요",
        )
        .to_owned()
    })
}
/// `Conflicting drivers for the same device` in both languages.
fn conflicting() -> LocalizedText {
    said(|lang| {
        lang.label(
            "Conflicting connections or identities for the same device",
            "같은 장비에 서로 다른 연결 또는 신원",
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
/// `Invalid name · <field>` in both languages.
fn invalid_name(field: SetupField) -> LocalizedText {
    said(|lang| {
        hbs_ui::ui_format!(
            lang,
            "Invalid name · {}",
            "이름 형식 · {}",
            field.label(lang)
        )
    })
}
/// `{field} · Unavailable ({reason})`: a value the step refuses, with why.
fn refused(lang: UiLanguage, field: SetupField, reason: &str) -> String {
    let label = field.label(lang);
    hbs_ui::ui_format!(
        lang,
        "{label} · Unavailable ({reason})",
        "{label} · 쓸 수 없음({reason})"
    )
}
impl gpui::Focusable for BenchSetupWizard {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        match SetupField::ALL
            .into_iter()
            .find(|f| f.step() == self.step && self.field_shown(*f))
        {
            Some(first) => self.inputs[first as usize].input.focus_handle(cx),
            None => self.focus[Act::Save as usize].clone(),
        }
    }
}
impl EventEmitter<SetupWizardEvent> for BenchSetupWizard {}
impl BenchSetupWizard {
    /// The wizard of a new bench, written into `folder`.
    pub fn new(
        services: BenchEditorServices,
        folder: Arc<Path>,
        look: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::with_mode(services, folder, SetupMode::New, look, window, cx)
    }
    /// The wizard of `mode`: a new bench written into `folder`, or a device added to the bench
    /// and DUT profile of [`SetupMode::Add`] (read at once; `folder` is the project's).
    pub fn with_mode(
        services: BenchEditorServices,
        folder: Arc<Path>,
        mode: SetupMode,
        look: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let inputs = SetupField::ALL
            .iter()
            .enumerate()
            .map(|(i, field)| Self::field(*field, &look, 10 + i as isize, window, cx))
            .collect();
        cx.subscribe(&services.registries, |this, _, _: &RegistryEvent, cx| {
            this.registry_changed(cx);
        })
        .detach();
        // The files' save states, and whatever else the wizard said, follow a change of the
        // screen language (UI-14, review I9): the status is kept in both languages.
        cx.observe(&look, |this, _, cx| {
            for p in this.inputs.iter_mut().filter_map(|i| i.pick.as_mut()) {
                p.offered = None;
            }
            this.offer_all(cx);
            cx.notify();
        })
        .detach();
        cx.subscribe(&services.station, |this, _, event: &StationEvent, cx| {
            if matches!(
                event,
                StationEvent::Changed(_) | StationEvent::SessionReady { .. }
            ) {
                this.inventory_event(cx);
            }
        })
        .detach();
        let body_scroll = gpui::ScrollHandle::new();
        let target = match &mode {
            SetupMode::New => None,
            SetupMode::Add { dut, bench } => Some(Target {
                dut: dut.clone(),
                bench: bench.clone(),
                existing: None,
            }),
        };
        let mut w = Self {
            services,
            folder,
            mode,
            target,
            look,
            inputs,
            step: SetupStep::Type,
            step_focus: std::array::from_fn(|i| focus_handle(60 + i as isize, cx)),
            focus: std::array::from_fn(|i| focus_handle(40 + i as isize, cx)),
            chosen: Chosen::default(),
            devices: vec![],
            roles: vec![],
            waiting: None,
            found: None,
            status: None,
            added: "".into(),
            debugger: None,
            shelf: None,
            placing: HashMap::new(),
            guide: DriverGuide::default(),
            plan: None,
            preview: Preview::default(),
            writer: None,
            saved: None,
            chosen_bench: None,
            draft: Rc::new(()),
            body_bar: hbs_ui::scrollbar::Scrollbar::new(
                hbs_ui::scrollbar::ScrollAxis::Vertical,
                body_scroll.clone(),
            ),
            body_scroll,
        };
        w.read_target(cx);
        w.offer_all(cx);
        w
    }
    fn field(
        field: SetupField,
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
                TextInputEvent::Cancelled => w.request_close(cx),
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
    fn ready(&self, cx: &App) -> Option<RegistryReady> {
        match self.services.registries.read(cx).state().as_ref() {
            RegistryState::Ready(r) => Some(r.clone()),
            _ => None,
        }
    }
    fn value<'a>(&self, field: SetupField, cx: &'a App) -> &'a str {
        self.inputs[field as usize].input.read(cx).value().trim()
    }
    /// Whether `field` is on the wizard: the names of the new files are not asked when a
    /// device is added to files that are there.
    fn field_shown(&self, field: SetupField) -> bool {
        !(matches!(self.mode, SetupMode::Add { .. })
            && matches!(field, SetupField::Dut | SetupField::Bench))
    }
    /// The step on screen.
    pub fn step(&self) -> SetupStep {
        self.step
    }
    /// What the wizard writes.
    pub fn mode(&self) -> &SetupMode {
        &self.mode
    }
    /// The text input of `field` (for a picker, the input of its combo box).
    pub fn input(&self, field: SetupField) -> Entity<TextInput> {
        self.inputs[field as usize].input.clone()
    }
    /// The combo box of a field that picks from a list; `None` for a field that takes a new
    /// name or value.
    pub fn picker(&self, field: SetupField) -> Option<Entity<ComboBox>> {
        self.inputs[field as usize]
            .pick
            .as_ref()
            .map(|p| p.combo.clone())
    }
    /// The status line in the window's language: what the last step, discovery or save said.
    pub fn message(&self, cx: &App) -> &str {
        self.status_in(self.lang(cx))
    }
    /// The status line in `lang`; empty while nothing is said.
    fn status_in(&self, lang: UiLanguage) -> &str {
        self.status.as_ref().map_or("", |said| said.text(lang))
    }
    /// The files the `쓸 파일` step shows and [Save] writes; `None` before that step.
    pub fn plan(&self) -> Option<&SetupPlan> {
        self.plan.as_deref()
    }
    /// The lines the `쓸 파일` step shows, in `lang` (heads, notes and the files' lines).
    pub fn preview_lines(&self, lang: UiLanguage) -> Vec<String> {
        self.preview.lines(lang)
    }
    /// Whether the files were saved (the end screen is on).
    pub fn saved(&self) -> bool {
        self.saved.is_some()
    }
    /// The shared layer a save wrote; `None` before a save.
    pub fn saved_bench(&self) -> Option<&Path> {
        self.saved.as_ref().map(|(_, bench)| bench.as_path())
    }
    /// The bench file the status bar has chosen now (the assembly gives it at the start and at
    /// each change of the choice).
    pub fn set_chosen_bench(&mut self, bench: Option<Arc<Path>>, cx: &mut Context<Self>) {
        self.chosen_bench = bench;
        cx.notify();
    }
    /// Whether the saved bench is the chosen one: the end screen's [Run preflight] checks the
    /// bench it names, never another (`hbs_view_bench.md` 「꾸러미 UXR-W3H」).
    fn saved_bench_chosen(&self) -> bool {
        self.saved
            .as_ref()
            .is_some_and(|(_, bench)| self.chosen_bench.as_deref() == Some(bench.as_path()))
    }
    /// The driver step's rows in `lang`: the row's words, what it says of itself, and whether
    /// its button places a template, allows a pack, or none.
    pub fn driver_rows(&self, lang: UiLanguage) -> Vec<(String, String, Option<&'static str>)> {
        self.guide.rows_in(lang)
    }
    /// The driver step's lines above its rows in `lang`: the reason, the next steps, and what
    /// the templates' list says when it has no row.
    pub fn driver_lines(&self, lang: UiLanguage) -> Vec<String> {
        self.guide.lines_in(lang)
    }
    /// The press of the driver step's row `index`: [Place in project] or [Allow…], or what it
    /// says when its button is off.
    pub fn press_row(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(row) = self.guide.rows.get(index) else {
            return;
        };
        if let Some(reason) = &row.off {
            let reason = reason.clone();
            self.status = Some(Said::Both(said(|lang| {
                hbs_ui::ui_format!(
                    lang,
                    "Unavailable ({})",
                    "쓸 수 없음({})",
                    lang.select(&reason[0], &reason[1])
                )
            })));
            cx.notify();
            return;
        }
        match &row.action {
            RowAction::Place(folder) => {
                self.placing.insert(folder.clone(), Placing::Waiting);
                cx.emit(SetupWizardEvent::PlaceTemplate {
                    folder: folder.clone(),
                });
                self.offer_all(cx);
            }
            RowAction::Allow(folder) => cx.emit(SetupWizardEvent::Allow {
                folder: folder.clone(),
            }),
            RowAction::Install => cx.emit(SetupWizardEvent::OpenPackManager { pack: None }),
            RowAction::None => {}
        }
        cx.notify();
    }
    /// The engine's answer to the template request for `folder`: the placed pack's state
    /// word, or why nothing was placed (in both languages). The row says it; the registry's
    /// reload then shows the pack in the project.
    pub fn template_answer(
        &mut self,
        folder: &Path,
        answer: Result<LocalizedText, LocalizedText>,
        cx: &mut Context<Self>,
    ) {
        let Some(key) = self.placing.keys().find(|k| k.as_ref() == folder).cloned() else {
            return;
        };
        self.placing.insert(key, Placing::Answered(answer));
        self.offer_all(cx);
        cx.notify();
    }
    /// [Close] and Escape: closes at once when nothing would be lost (or after a save), and
    /// otherwise asks the assembly to ask once (`ux.md` 2.3 「닫기」).
    pub fn request_close(&mut self, cx: &mut Context<Self>) {
        let typed = self
            .inputs
            .iter()
            .any(|i| !i.input.read(cx).value().trim().is_empty());
        if self.saved.is_some() || (self.roles.is_empty() && !typed) {
            cx.emit(SetupWizardEvent::Cancel);
        } else {
            cx.emit(SetupWizardEvent::AskClose {
                roles: self.roles.len(),
            });
        }
    }
    /// The chosen driver's declaration in the registry.
    fn driver(&self, ready: &RegistryReady) -> Option<BenchDriverFields> {
        let id = self.chosen.driver.as_ref()?;
        ready
            .bench_drivers()
            .iter()
            .find(|d| d.driver == *id)
            .cloned()
    }
    /// The discovery answer for the chosen driver and the transport typed, when the station
    /// holds one: the addresses a person picks from.
    fn discovered(&self, cx: &App) -> Option<Arc<[DiscoveryCandidate]>> {
        let driver = self.chosen.driver.as_ref()?;
        let transport = self.value(SetupField::Transport, cx);
        let snapshot = self.services.station.read(cx).snapshot();
        let bench = &snapshot.bench;
        let query = bench.discovery.as_ref()?;
        (query.driver == driver.as_str() && query.transport == transport)
            .then(|| bench.candidates.clone())
            .flatten()
    }
    /// What `field`'s picker offers now. Built from the registry's declarations for the choices
    /// of the steps before it and from the discovery's answer; never from a name's meaning.
    fn offers(&self, field: SetupField, cx: &App) -> Vec<Offer> {
        let lang = self.lang(cx);
        let model = crate::model_language(lang);
        let Some(ready) = self.ready(cx) else {
            return Vec::new();
        };
        let registry = &ready.snapshot().registry;
        let kind = self
            .chosen
            .kind
            .as_ref()
            .and_then(|id| registry.type_by_id(id));
        match field {
            SetupField::Type => registry
                .types()
                .iter()
                .map(|t| Offer {
                    name: t.id.to_string(),
                    detail: t.title.clone(),
                    refused: None,
                })
                .collect(),
            SetupField::Driver => {
                let Some(id) = &self.chosen.kind else {
                    return Vec::new();
                };
                ready
                    .bench_drivers()
                    .iter()
                    .filter(|d| d.implements.contains(id))
                    .map(|d| Offer {
                        name: d.driver.as_str().to_owned(),
                        detail: Some(d.description(model)),
                        refused: (!d.selectable()).then(|| d.pack_status(model).to_owned()),
                    })
                    .collect()
            }
            SetupField::Transport => self
                .driver(&ready)
                .map(|d| {
                    d.transports
                        .iter()
                        .map(|t| Offer::named(t.as_str()))
                        .collect()
                })
                .unwrap_or_default(),
            SetupField::Address => self
                .discovered(cx)
                .map(|found| {
                    found
                        .iter()
                        .map(|c| Offer {
                            name: c.address.clone(),
                            detail: Some(crate::found::clue(lang, c)),
                            refused: None,
                        })
                        .collect()
                })
                .unwrap_or_default(),
            // The fields the driver's identity reply captures (FX-WIZ2).
            SetupField::IdentityKey => {
                let Some(id) = &self.chosen.driver else {
                    return Vec::new();
                };
                let detail =
                    hbs_ui::ui_format!(lang, "Identity field · {}", "신원 항목 · {}", id.as_str());
                ready
                    .bench_driver_identity(id)
                    .unwrap_or_default()
                    .iter()
                    .map(|field| Offer {
                        name: field.as_str().to_owned(),
                        detail: Some(detail.clone()),
                        refused: None,
                    })
                    .collect()
            }
            SetupField::IdentityValue => {
                let address = self.value(SetupField::Address, cx);
                let Some(found) = self.discovered(cx) else {
                    return Vec::new();
                };
                let Some(c) = found.iter().find(|c| c.address == address) else {
                    return Vec::new();
                };
                [
                    (&c.hint.vendor, lang.label("Manufacturer", "제조사")),
                    (&c.hint.model, lang.label("Model", "모델")),
                    (&c.hint.serial, lang.label("Serial", "시리얼")),
                    (&c.hint.location, lang.label("Location", "위치")),
                ]
                .into_iter()
                .filter_map(|(value, what)| {
                    Some(Offer {
                        name: value.clone()?,
                        detail: Some(hbs_ui::ui_format!(
                            lang,
                            "Discovery clue · {what}",
                            "탐색 단서 · {what}"
                        )),
                        refused: None,
                    })
                })
                .collect()
            }
            // The channels the driver's descriptor declares, by their decimal names (FX-WIZ2).
            SetupField::Route => {
                let Some(id) = &self.chosen.driver else {
                    return Vec::new();
                };
                let detail = hbs_ui::ui_format!(lang, "Channel · {}", "채널 · {}", id.as_str());
                ready
                    .bench_driver_channels(id)
                    .into_iter()
                    .flatten()
                    .map(|number| Offer {
                        name: number.to_string(),
                        detail: Some(detail.clone()),
                        refused: None,
                    })
                    .collect()
            }
            SetupField::Groups => self
                .driver(&ready)
                .map(|d| d.groups.iter().map(|g| Offer::named(g.as_str())).collect())
                .unwrap_or_default(),
            SetupField::Safe => kind.map(|t| safe_offers(lang, &t.safe)).unwrap_or_default(),
            SetupField::LimitKind => kind
                .map(|t| {
                    t.limit_kinds
                        .iter()
                        .map(|k| Offer::named(k.as_str()))
                        .collect()
                })
                .unwrap_or_default(),
            _ => Vec::new(),
        }
    }
    /// Gives `field`'s picker the offers that hold its text, unless it has them already.
    fn offer(&mut self, field: SetupField, cx: &mut Context<Self>) {
        let offers = self.offers(field, cx);
        let Some(pick) = self.inputs[field as usize].pick.as_mut() else {
            return;
        };
        let text = pick.combo.read(cx).input().read(cx).value().to_owned();
        let list = candidates(field, &text, &offers);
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
        for field in SetupField::ALL.into_iter().filter(|f| f.picks()) {
            self.offer(field, cx);
        }
        self.debugger = self.debugger_guidance(cx);
        // While the registry loads again (a template placed, a pack allowed) the step keeps
        // what it said: the rows come back with the new registry.
        if self.ready(cx).is_some() || self.chosen.kind.is_none() {
            self.guide = self.driver_guide(cx);
        }
    }
    /// [`missing_debugger_pack`] for the type the Type step chose, with the registry's drivers.
    fn debugger_guidance(&self, cx: &App) -> Option<DebuggerGuidance> {
        let kind = self.chosen.kind.as_ref()?;
        let ready = self.ready(cx)?;
        missing_debugger_pack(self.lang(cx), kind, &ready.snapshot().registry)
    }
    /// The driver step's reason, template rows and allow rows for the chosen type.
    fn driver_guide(&mut self, cx: &mut Context<Self>) -> DriverGuide {
        let (Some(kind), Some(ready)) = (self.chosen.kind.clone(), self.ready(cx)) else {
            return DriverGuide::default();
        };
        let registries = self.services.registries.read(cx);
        let project = registries.project_pack_place();
        let no_project = match ready.project_file() {
            hbs_workspace::ProjectFileState::NoFolder => Some(["no open folder", "열린 폴더 없음"]),
            hbs_workspace::ProjectFileState::Read(_) if project.is_some() => None,
            _ => Some(["no project file", "프로젝트 파일 없음"]),
        };
        let guide = driver::guide(driver::Inputs {
            kind: &kind,
            ready: &ready,
            registries,
            shelf: self.shelf.as_ref(),
            placing: &self.placing,
            no_project,
        });
        let mut guide = guide;
        guide.focus(&mut self.guide, cx);
        guide
    }
    /// Reads the app folder's templates once, on the background executor.
    fn read_shelf(&mut self, cx: &mut Context<Self>) {
        if self.shelf.is_some() {
            return;
        }
        let Some(place) = self.services.registries.read(cx).templates_place().cloned() else {
            return;
        };
        let job = cx.background_spawn(async move { hbs_workspace::read_templates(&place) });
        cx.spawn(async move |this, cx| {
            let shelf = job.await;
            let _ = this.update(cx, |this, cx| {
                this.shelf = Some(shelf.map(Arc::new));
                this.offer_all(cx);
                cx.notify();
            });
        })
        .detach();
    }
    /// Reads what the bench of an addition declares, on the background executor: the texts an
    /// open document holds, the disk's otherwise.
    fn read_target(&mut self, cx: &mut Context<Self>) {
        let Some(target) = &self.target else {
            return;
        };
        let (dut, bench) = (target.dut.to_path_buf(), target.bench.to_path_buf());
        let given = match self.open_texts(&[&dut, &bench], cx) {
            Ok(given) => given,
            Err(why) => {
                if let Some(target) = self.target.as_mut() {
                    target.existing = Some(Err(why));
                }
                return;
            }
        };
        let lang = self.lang(cx);
        let job = cx.background_spawn(async move {
            let texts = hbs_workspace::read_addition_texts(&dut, &bench, &given)?;
            in_both(crate::model_language(lang), |language| {
                hbs_workspace::existing_bench(&texts.bench, language)
            })
        });
        cx.spawn(async move |this, cx| {
            let existing = job.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(target) = this.target.as_mut() {
                    target.existing = Some(existing);
                }
                cx.notify();
            });
        })
        .detach();
    }
    /// The texts the open documents of `paths` hold, or why the wizard cannot use them: a
    /// document with unsaved edits is `쓸 수 없음(저장 안 된 편집 {파일})`.
    fn open_texts(
        &self,
        paths: &[&Path],
        cx: &App,
    ) -> Result<Vec<(PathBuf, String)>, LocalizedText> {
        let documents = self.services.documents.read(cx);
        let mut given = Vec::new();
        for id in documents.ids() {
            let Some(s) = documents.snapshot(id) else {
                continue;
            };
            let Some(path) = paths.iter().find(|p| **p == s.path.as_ref()) else {
                continue;
            };
            if s.dirty {
                return Err(said(|lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "Unavailable (unsaved edits {})",
                        "쓸 수 없음(저장 안 된 편집 {})",
                        path.display()
                    )
                }));
            }
            given.push((
                path.to_path_buf(),
                String::from_utf8_lossy(s.text.as_bytes()).into_owned(),
            ));
        }
        Ok(given)
    }
    /// The registry changed (a pack placed or allowed, a project file saved): the offers are
    /// made again and the wizard stays on its step while the choices before it still hold; a
    /// type that is gone goes back to the first step, a driver that cannot be chosen any more
    /// to the driver step (`hbs_view_packs.md` 「템플릿과 벤치 설정 마법사」).
    fn registry_changed(&mut self, cx: &mut Context<Self>) {
        self.draft = Rc::new(());
        self.waiting = None;
        if let Some(ready) = self.ready(cx) {
            let kind_holds = self
                .chosen
                .kind
                .as_ref()
                .is_some_and(|id| ready.snapshot().registry.type_by_id(id).is_some());
            let driver_holds = self.driver(&ready).is_some_and(|d| d.selectable());
            if self.saved.is_none() {
                if !kind_holds && self.step > SetupStep::Type {
                    self.chosen = Chosen::default();
                    self.step = SetupStep::Type;
                } else if !driver_holds && self.step > SetupStep::Driver {
                    self.chosen.driver = None;
                    self.chosen.device = None;
                    self.step = SetupStep::Driver;
                }
                if self.step < SetupStep::Files {
                    self.plan = None;
                    self.preview = Preview::default();
                }
            }
        }
        self.offer_all(cx);
        cx.notify();
    }
    fn input_rejected(&mut self, error: InputError, cx: &mut Context<Self>) {
        self.status = Some(Said::Both(said(|lang| {
            let reason = error.message_in(lang);
            hbs_ui::ui_format!(lang, "Input error · {reason}", "입력 오류 · {reason}")
        })));
        cx.notify();
    }
    fn pick_event(
        &mut self,
        field: SetupField,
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
                if field == SetupField::Transport {
                    // The addresses offered are those of the transport now typed.
                    self.offer(SetupField::Address, cx);
                }
                if field == SetupField::Address {
                    // The clues offered are those of the address now typed.
                    self.offer(SetupField::IdentityValue, cx);
                }
                if placed {
                    combo.update(cx, |c, cx| c.close(cx));
                }
                cx.notify();
            }
            ComboBoxEvent::Selected { id, .. } => {
                let input = combo.read(cx).input();
                let text = placed(field, input.read(cx).value(), id);
                if let Some(pick) = self.inputs[field as usize].pick.as_mut() {
                    pick.placed = Some(text.clone());
                }
                if let Err(error) = input.update(cx, |i, cx| i.set_value(&text, window, cx)) {
                    self.input_rejected(error, cx);
                }
                if field == SetupField::Address {
                    self.status = self.discovered(cx).and_then(|found| {
                        found
                            .iter()
                            .find(|c| c.address == id.as_ref())
                            .map(|c| Said::Both(said(|lang| crate::found::clue(lang, c))))
                    });
                }
                cx.notify();
            }
            // Escape on a closed list: the field gives the key up, as a plain field does.
            ComboBoxEvent::Cancelled => self.request_close(cx),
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
    /// [`BenchSetupWizard::next`].
    fn show(&mut self, step: SetupStep, window: &mut Window, cx: &mut Context<Self>) {
        self.step = step;
        if step == SetupStep::Driver {
            self.read_shelf(cx);
        }
        self.offer_all(cx);
        let handle = gpui::Focusable::focus_handle(self, cx);
        window.focus(&handle, cx);
        cx.notify();
    }
    /// Goes back to an earlier step; what was typed stays. After a save the steps stay where
    /// they are: the files were written.
    pub fn back_to(&mut self, step: SetupStep, window: &mut Window, cx: &mut Context<Self>) {
        if step > self.step || self.saved.is_some() {
            self.status = Some(Said::Both(said(|lang| {
                lang.label(
                    "Unavailable (finish the steps before it first)",
                    "쓸 수 없음(앞 단계를 먼저 마쳐야 함)",
                )
                .to_owned()
            })));
            cx.notify();
            return;
        }
        if self.writer.is_none() {
            self.plan = None;
            self.preview = Preview::default();
        }
        self.show(step, window, cx);
    }
    /// [Next]: checks the step on screen against what the steps before it chose and goes on, or
    /// says why not and stays. The `이 PC 값` step's [Next] makes the files of the last step
    /// (the writer's composition, the engine's decoders) before it is left.
    pub fn next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let checked = match self.step {
            SetupStep::Type => self.check_type(cx),
            SetupStep::Driver => self.check_driver(cx),
            SetupStep::Role => self.check_roles(cx),
            SetupStep::ThisPc => match self.check_this_pc(cx) {
                Ok(()) => {
                    self.make_plan(window, cx);
                    return;
                }
                Err(e) => Err(e),
            },
            SetupStep::Files => Err(said(|lang| {
                lang.label(
                    "Save the files or go back",
                    "파일을 저장하거나 앞으로 가세요",
                )
                .to_owned()
            })),
        };
        match checked {
            Ok(()) => {
                if let Some(step) = self.step.after() {
                    self.status = None;
                    self.show(step, window, cx);
                }
            }
            Err(message) => {
                self.status = Some(Said::Both(message));
                cx.notify();
            }
        }
    }
    fn check_type(&mut self, cx: &App) -> Result<(), LocalizedText> {
        let ready = self.ready(cx).ok_or_else(registry_not_ready)?;
        let text = self.value(SetupField::Type, cx);
        if text.is_empty() {
            return Err(type_required());
        }
        let id = TypeId::parse(text)
            .filter(|id| ready.snapshot().registry.type_by_id(id).is_some())
            .ok_or_else(|| {
                refused_said(SetupField::Type, |lang| {
                    lang.label(
                        "No type the registry declares",
                        "레지스트리가 선언한 타입이 아님",
                    )
                    .to_owned()
                })
            })?;
        self.chosen.kind = Some(id);
        Ok(())
    }
    fn check_driver(&mut self, cx: &App) -> Result<(), LocalizedText> {
        let lang = self.lang(cx);
        let ready = self.ready(cx).ok_or_else(registry_not_ready)?;
        let kind = self.chosen.kind.as_ref().ok_or_else(type_required)?;
        // No driver of the debugger type at all: no name can pass, and what is missing is a
        // pack (the guidance under the step says how to install one).
        if missing_debugger_pack(lang, kind, &ready.snapshot().registry).is_some() {
            return Err(refused_said(SetupField::Driver, |lang| {
                hbs_schema::language::StatusWord::NoDebuggerPack
                    .label_with(lang.labels())
                    .to_owned()
            }));
        }
        // No driver of a selected pack implements the type: the step says why and what to do.
        if !driver::implemented(&ready.snapshot().registry, kind) {
            return Err(refused_said(SetupField::Driver, |lang| {
                driver::no_driver(lang).to_owned()
            }));
        }
        let text = self.value(SetupField::Driver, cx);
        if text.is_empty() {
            return Err(driver_required());
        }
        let driver = ready
            .bench_drivers()
            .iter()
            .find(|d| d.driver.as_str() == text && d.implements.contains(kind))
            .ok_or_else(|| {
                refused_said(SetupField::Driver, |lang| {
                    lang.label(
                        "No driver declared for this type",
                        "이 타입을 구현한다고 선언한 드라이버가 아님",
                    )
                    .to_owned()
                })
            })?;
        if !driver.selectable() {
            return Err(refused_said(SetupField::Driver, |lang| {
                driver.pack_status(crate::model_language(lang)).to_owned()
            }));
        }
        if self.chosen.driver.as_ref() != Some(&driver.driver) {
            self.chosen.device = None;
        }
        self.chosen.driver = Some(driver.driver.clone());
        Ok(())
    }
    /// The role step's [Next]: a role applied, and the device named in its field one that a
    /// role wires: that device's values come next.
    fn check_roles(&mut self, cx: &App) -> Result<(), LocalizedText> {
        if self.roles.is_empty() {
            return Err(said(|lang| {
                lang.label("Apply a role first", "역할을 먼저 적용하세요")
                    .to_owned()
            }));
        }
        let device = Name::new(self.value(SetupField::Device, cx))
            .ok_or_else(|| invalid_name(SetupField::Device))?;
        if !self.roles.iter().any(|r| r.device == device) {
            return Err(refused_said(SetupField::Device, |lang| {
                hbs_ui::ui_format!(
                    lang,
                    "no role applied to device {}",
                    "역할을 적용하지 않은 장비 {}",
                    device.as_str()
                )
            }));
        }
        if let Some(d) = self.devices.iter().find(|d| d.name == device) {
            self.chosen.driver = Some(d.driver.clone());
        }
        self.chosen.device = Some(device);
        Ok(())
    }
    fn check_transport(&self, cx: &App) -> Result<String, LocalizedText> {
        let ready = self.ready(cx).ok_or_else(registry_not_ready)?;
        let driver = self.driver(&ready).ok_or_else(driver_required)?;
        let text = self.value(SetupField::Transport, cx);
        if text.is_empty() {
            return Err(said(|lang| {
                lang.label("Transport selection required", "전송 선택 필요")
                    .to_owned()
            }));
        }
        if !driver.transports.iter().any(|t| t.as_str() == text) {
            return Err(refused_said(SetupField::Transport, |lang| {
                lang.label(
                    "Transport not declared by the driver",
                    "드라이버에 선언되지 않은 전송",
                )
                .to_owned()
            }));
        }
        Ok(text.to_owned())
    }
    /// The `이 PC 값` step: a declared transport, an address the discovery found for the driver
    /// and that transport (an address of `tcp`, which no driver enumerates, is typed and read by
    /// the composition), and an expected identity of a field the driver's identity reply
    /// captures. They become the chosen device's values; nothing is written.
    fn check_this_pc(&mut self, cx: &App) -> Result<(), LocalizedText> {
        let device = self.chosen.device.clone().ok_or_else(|| {
            said(|lang| {
                lang.label(
                    "Roles and limits step required",
                    "역할과 한계 단계를 먼저 마쳐야 함",
                )
                .to_owned()
            })
        })?;
        let transport = self.check_transport(cx)?;
        let address = self.value(SetupField::Address, cx).to_owned();
        if address.is_empty() {
            return Err(address_required());
        }
        if address.split_once(':').map(|(t, _)| t) != Some(transport.as_str()) {
            return Err(refused_said(SetupField::Address, |lang| {
                lang.label(
                    "Selected transport and address disagree",
                    "선택한 전송과 주소가 다름",
                )
                .to_owned()
            }));
        }
        if transport != "tcp"
            && !self
                .discovered(cx)
                .is_some_and(|found| found.iter().any(|c| c.address == address))
        {
            return Err(refused_said(SetupField::Address, |lang| {
                lang.label(
                    "Not an address discovered for this driver and transport",
                    "이 드라이버와 전송으로 탐색한 주소가 아님",
                )
                .to_owned()
            }));
        }
        let mut expect = vec![];
        if !self.value(SetupField::IdentityKey, cx).is_empty()
            || !self.value(SetupField::IdentityValue, cx).is_empty()
        {
            let value = self.value(SetupField::IdentityValue, cx);
            if value.is_empty() {
                return Err(said(|lang| {
                    lang.label("Expected identity value required", "기대 신원 값 필요")
                        .to_owned()
                }));
            }
            let key = Name::new(self.value(SetupField::IdentityKey, cx))
                .ok_or_else(|| invalid_name(SetupField::IdentityKey))?;
            // A field the chosen driver's identity reply captures (FX-WIZ2).
            let ready = self.ready(cx).ok_or_else(registry_not_ready)?;
            let driver = self.chosen.driver.as_ref().ok_or_else(driver_required)?;
            match ready.bench_driver_identity(driver) {
                Some(fields) if fields.contains(&key) => {}
                Some(_) => {
                    return Err(refused_said(SetupField::IdentityKey, |lang| {
                        hbs_ui::ui_format!(
                            lang,
                            "Identity field {} is not declared by the driver",
                            "드라이버가 선언하지 않은 신원 항목 {}",
                            key.as_str()
                        )
                    }));
                }
                None => {
                    return Err(refused_said(SetupField::IdentityKey, |lang| {
                        lang.label(
                            "The driver declares no identity query",
                            "드라이버가 신원 질의를 선언하지 않음",
                        )
                        .to_owned()
                    }));
                }
            }
            expect.push((key, value.to_owned()));
        }
        let entry = self
            .devices
            .iter_mut()
            .find(|d| d.name == device)
            .ok_or_else(conflicting)?;
        entry.address = Some(address);
        entry.expect = expect;
        Ok(())
    }
    /// The names of the files of a new bench, from their fields.
    fn new_names(&self, cx: &App) -> Result<(Name, Name), LocalizedText> {
        let dut = Name::new(self.value(SetupField::Dut, cx)).ok_or_else(|| {
            said(|lang| lang.label("Invalid DUT name", "DUT 이름 형식").to_owned())
        })?;
        let bench = Name::new(self.value(SetupField::Bench, cx)).ok_or_else(|| {
            said(|lang| {
                lang.label("Invalid bench name", "벤치 이름 형식")
                    .to_owned()
            })
        })?;
        Ok((dut, bench))
    }
    /// Makes the files of the `쓸 파일` step on the background executor: a new bench's three
    /// files, or the plan of an addition over the texts the files hold now; and whether the
    /// project's `.gitignore` has the local layer's line. The step is shown when both are made;
    /// a refusal stays on the `이 PC 값` step.
    fn make_plan(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let lang = self.lang(cx);
        let Some(ready) = self.ready(cx) else {
            self.status = Some(Said::Both(registry_not_ready()));
            cx.notify();
            return;
        };
        let generation = ready.snapshot().generation;
        let folder = self.folder.clone();
        let job = match self.mode.clone() {
            SetupMode::New => {
                let (dut, bench) = match self.new_names(cx) {
                    Ok(names) => names,
                    Err(e) => {
                        self.status = Some(Said::Both(e));
                        cx.notify();
                        return;
                    }
                };
                let setup = BenchSetup {
                    dut,
                    bench,
                    devices: self.devices.clone(),
                    roles: self.roles.clone(),
                };
                let folder = folder.clone();
                cx.background_spawn(async move {
                    in_both(crate::model_language(lang), |language| {
                        setup.compose(&ready, language).map(|t| t.plan(&folder))
                    })
                })
            }
            SetupMode::Add { dut, bench } => {
                let given = match self.open_texts(&[&dut, &bench], cx) {
                    Ok(given) => given,
                    Err(e) => {
                        self.status = Some(Said::Both(e));
                        cx.notify();
                        return;
                    }
                };
                let Some(device) = self.devices.first().cloned() else {
                    self.status = Some(Said::Both(conflicting()));
                    cx.notify();
                    return;
                };
                let roles = self.roles.clone();
                cx.background_spawn(async move {
                    let texts = hbs_workspace::read_addition_texts(&dut, &bench, &given)?;
                    let addition = BenchAddition {
                        dut_path: dut.to_path_buf(),
                        dut_text: texts.dut,
                        bench_path: bench.to_path_buf(),
                        bench_text: texts.bench,
                        local_path: texts.local_path,
                        local_text: texts.local,
                        device,
                        roles,
                    };
                    in_both(crate::model_language(lang), |language| {
                        addition.plan(&ready, language)
                    })
                })
            }
        };
        let ignore =
            cx.background_spawn(async move { hbs_workspace::gitignore_lists_local_layer(&folder) });
        let epoch = Rc::new(());
        self.draft = epoch.clone();
        self.status = None;
        cx.spawn_in(window, async move |this, cx| {
            let plan = job.await;
            let ignore = ignore.await;
            let _ = this.update_in(cx, |this, window, cx| {
                if !Rc::ptr_eq(&this.draft, &epoch) || this.step != SetupStep::ThisPc {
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
                match plan {
                    Ok(plan) => {
                        this.preview = Preview::of(&plan, &ignore);
                        this.plan = Some(Arc::new(plan));
                        this.status = None;
                        this.show(SetupStep::Files, window, cx);
                    }
                    Err(e) => {
                        this.status = Some(Said::Both(e));
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }
    /// [Discover addresses]: asks the engine for the chosen driver's addresses on the transport
    /// typed. Nothing is opened.
    fn discover(&mut self, cx: &mut Context<Self>) -> Result<(), LocalizedText> {
        let transport = self.check_transport(cx)?;
        let driver = self
            .chosen
            .driver
            .as_ref()
            .ok_or_else(driver_required)?
            .as_str()
            .to_owned();
        self.waiting = Some((DiscoveryQuery { driver, transport }, false));
        if matches!(
            self.services.station.read(cx).snapshot().session,
            SessionState::Idle | SessionState::Ended(_)
        ) {
            self.services
                .station
                .update(cx, |s, cx| s.start_session(cx))
                .map_err(|e| LocalizedText::render(|language| e.message_in(language)))?;
        }
        self.inventory_event(cx);
        Ok(())
    }
    fn inventory_event(&mut self, cx: &mut Context<Self>) {
        // A new discovery answer, the wizard's or the panel's for the same query, changes the
        // addresses offered and the clues of the address chosen.
        let found = self.discovered(cx);
        let same = match (&self.found, &found) {
            (Some(old), Some(new)) => Arc::ptr_eq(old, new),
            (old, new) => old.is_none() && new.is_none(),
        };
        if !same {
            self.found = found;
            self.offer(SetupField::Address, cx);
            self.offer(SetupField::IdentityValue, cx);
        }
        let Some((query, sent)) = self.waiting.clone() else {
            return;
        };
        let snap = self.services.station.read(cx).snapshot();
        if let SessionState::Ended(end) = &snap.session {
            self.status = Some(Said::Both(LocalizedText::render(|language| {
                hbs_schema::language::unavailable(language, &end.message_in(language))
            })));
            self.waiting = None;
            cx.notify();
            return;
        }
        if snap.session != SessionState::Ready {
            return;
        }
        if !sent {
            self.waiting = Some((query.clone(), true));
            match self.services.station.update(cx, |s, cx| {
                s.request_bench(BenchRequest::Discover(query), cx)
            }) {
                Ok(()) => {
                    self.status = Some(Said::Both(said(|lang| {
                        lang.label("Searching", "찾는 중").to_owned()
                    })))
                }
                Err(e) => {
                    self.waiting = None;
                    self.status = Some(Said::Both(LocalizedText::render(|language| {
                        e.message_in(language)
                    })));
                }
            }
        } else if snap.bench.pending.is_none() {
            self.waiting = None;
            let seen = crate::found::Seen::of(&snap.bench);
            let [english, korean] =
                [UiLanguage::English, UiLanguage::Korean].map(|lang| seen.line(lang));
            if let (Some((english, _, _)), Some((korean, _, _))) = (english, korean) {
                self.status = Some(Said::Both(LocalizedText {
                    english: english.to_string(),
                    korean: korean.to_string(),
                }));
            }
        }
        cx.notify();
    }
    /// [Apply role]: the role step's names checked against the declarations of the chosen type
    /// and driver (and, for an addition, against the bench's devices and wiring), then the
    /// whole draft checked by the writer's composition without this PC's values; nothing is
    /// written.
    fn add(&mut self, cx: &mut Context<Self>) -> Result<(), LocalizedText> {
        let lang = self.lang(cx);
        let ready = self.ready(cx).ok_or_else(registry_not_ready)?;
        let name =
            |field: SetupField| Name::new(self.value(field, cx)).ok_or_else(|| invalid_name(field));
        let kind = self.chosen.kind.clone().ok_or_else(type_required)?;
        let driver = self.driver(&ready).ok_or_else(driver_required)?;
        let device_name = name(SetupField::Device)?;
        let role = name(SetupField::Role)?;
        // An addition: no device or wire of the bench is overwritten, and one device is added.
        if let Some(target) = &self.target {
            let existing = match &target.existing {
                Some(Ok(existing)) => existing,
                Some(Err(why)) => return Err(why.clone()),
                None => {
                    return Err(said(|lang| {
                        lang.label("Reading the bench file", "벤치 파일을 읽는 중")
                            .to_owned()
                    }));
                }
            };
            if existing.devices.contains(&device_name) {
                return Err(said(|lang| {
                    hbs_workspace::device_there(&device_name, crate::model_language(lang))
                }));
            }
            if existing.wired.contains(&role) {
                return Err(said(|lang| {
                    hbs_workspace::role_wired(&role, crate::model_language(lang))
                }));
            }
            if self.devices.iter().any(|d| d.name != device_name) {
                return Err(said(|lang| {
                    lang.label(
                        "Unavailable (one device is added at a time)",
                        "쓸 수 없음(장비는 한 번에 하나만 더함)",
                    )
                    .to_owned()
                }));
            }
        }
        // A channel the driver's descriptor declares, by its decimal name (FX-WIZ2): the wiring
        // `<device>.<channel>`; an endpoint is declared by no registry value.
        let route = self.value(SetupField::Route, cx);
        let route = if route.is_empty() {
            vec![]
        } else {
            let declared = ready
                .bench_driver_channels(&driver.driver)
                .is_some_and(|channels| {
                    route.parse::<u32>().is_ok_and(|number| {
                        channels.contains(&number) && number.to_string() == route
                    })
                });
            if !declared {
                return Err(refused_said(SetupField::Route, |lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "Endpoint or channel {route} is not declared by the driver",
                        "드라이버가 선언하지 않은 끝점·채널 {route}"
                    )
                }));
            }
            vec![route.to_owned()]
        };
        let mut needs = Vec::new();
        for group in names(SetupField::Groups, self.value(SetupField::Groups, cx)) {
            let group = Name::new(group)
                .filter(|g| driver.groups.contains(g))
                .ok_or_else(|| {
                    refused_said(SetupField::Groups, |lang| {
                        hbs_ui::ui_format!(
                            lang,
                            "Group {group} is not declared by the driver",
                            "드라이버가 선언하지 않은 그룹 {group}"
                        )
                    })
                })?;
            needs.push(group);
        }
        // A safe position the chosen type declares (FX-WIZ2).
        let safe = self.value(SetupField::Safe, cx);
        let safe = if safe.is_empty() {
            None
        } else {
            let declared = ready
                .snapshot()
                .registry
                .type_by_id(&kind)
                .map(|t| positions(&t.safe))
                .unwrap_or_default();
            let word = Name::new(safe)
                .filter(|word| declared.iter().any(|p| p.word == *word))
                .ok_or_else(|| {
                    refused_said(SetupField::Safe, |lang| {
                        hbs_ui::ui_format!(
                            lang,
                            "Safe position {safe} is not declared by the type",
                            "타입이 선언하지 않은 안전 위치 {safe}"
                        )
                    })
                })?;
            Some(word)
        };
        let limits = if [
            SetupField::LimitKind,
            SetupField::LimitName,
            SetupField::Min,
            SetupField::Max,
        ]
        .iter()
        .all(|f| self.value(*f, cx).is_empty())
        {
            vec![]
        } else {
            let declared = ready
                .snapshot()
                .registry
                .type_by_id(&kind)
                .map(|t| t.limit_kinds.clone())
                .unwrap_or_default();
            let text = self.value(SetupField::LimitKind, cx);
            let limit_kind = Name::new(text)
                .filter(|k| declared.contains(k))
                .ok_or_else(|| {
                    refused_said(SetupField::LimitKind, |lang| {
                        hbs_ui::ui_format!(
                            lang,
                            "Limit kind {text} is not declared by the type",
                            "타입이 선언하지 않은 한계 종류 {text}"
                        )
                    })
                })?;
            vec![SetupLimits {
                kind: limit_kind,
                name: name(SetupField::LimitName)?,
                min: (!self.value(SetupField::Min, cx).is_empty())
                    .then(|| self.value(SetupField::Min, cx).into()),
                max: self.value(SetupField::Max, cx).into(),
            }]
        };
        let optional = |f| {
            if self.value(f, cx).is_empty() {
                Ok(None)
            } else {
                name(f).map(Some)
            }
        };
        let rail = if [
            SetupField::Rail,
            SetupField::Nominal,
            SetupField::Low,
            SetupField::High,
            SetupField::Current,
        ]
        .iter()
        .all(|k| self.value(*k, cx).is_empty())
        {
            None
        } else {
            Some(SetupRail {
                name: name(SetupField::Rail)?,
                nominal: self.value(SetupField::Nominal, cx).into(),
                min: self.value(SetupField::Low, cx).into(),
                max: self.value(SetupField::High, cx).into(),
                max_current: self.value(SetupField::Current, cx).into(),
            })
        };
        let binding = SetupRole {
            rail,
            feeds: optional(SetupField::Feeds)?,
            switches: optional(SetupField::Switches)?,
            role: role.clone(),
            kind,
            device: device_name.clone(),
            route,
            needs,
            safe,
            limits,
        };
        let mut devices = self.devices.clone();
        let mut roles = self.roles.clone();
        if let Some(existing) = devices.iter().find(|d| d.name == device_name) {
            if existing.driver != driver.driver {
                return Err(conflicting());
            }
        } else {
            devices.push(SetupDevice {
                name: device_name,
                driver: driver.driver.clone(),
                address: None,
                expect: vec![],
            });
        }
        if let Some(previous) = roles.iter_mut().find(|r| r.role == role) {
            *previous = binding;
        } else {
            roles.push(binding);
        }
        let (dut, bench) = match (&self.target, self.new_names(cx)) {
            (None, Ok(names)) => names,
            (None, Err(e)) => return Err(e),
            // An addition is checked under placeholder names: its files are named already.
            (Some(_), _) => (role.clone(), role.clone()),
        };
        let candidate = BenchSetup {
            dut,
            bench,
            devices,
            roles,
        };
        let generation = ready.snapshot().generation;
        // The composition's refusal in both languages (review I9).
        let job = cx.background_spawn(async move {
            in_both(crate::model_language(lang), |language| {
                candidate.check(&ready, language)
            })
            .map(|()| candidate)
        });
        let epoch = Rc::new(());
        self.draft = epoch.clone();
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                if !Rc::ptr_eq(&this.draft, &epoch) {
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
                    Ok(candidate) => {
                        this.devices = candidate.devices;
                        this.roles = candidate.roles;
                        this.added = this
                            .roles
                            .iter()
                            .map(|r| format!("{} → {}", r.role.as_str(), r.device.as_str()))
                            .collect::<Vec<_>>()
                            .join(", ")
                            .into();
                        this.status = Some(Said::Both(said(|lang| {
                            lang.label("Before save", "저장 전").to_owned()
                        })));
                    }
                    Err(e) => this.status = Some(Said::Both(e)),
                }
                cx.notify();
            });
        })
        .detach();
        Ok(())
    }
    /// [Save]: writes the files the `쓸 파일` step shows, the bytes shown.
    fn save(&mut self, cx: &mut Context<Self>) -> Result<(), LocalizedText> {
        if self.writer.is_some() {
            return Err(said(|lang| {
                lang.label("Check document save state", "문서 저장 상태를 확인해야 함")
                    .to_owned()
            }));
        }
        let plan = self.plan.clone().ok_or_else(|| {
            said(|lang| {
                lang.label(
                    "Files to write step required",
                    "쓸 파일 단계를 먼저 마쳐야 함",
                )
                .to_owned()
            })
        })?;
        let dut = plan
            .files
            .iter()
            .find(|f| f.kind == hbs_workspace::SetupFileKind::DutProfile)
            .map(|f| f.path.clone())
            .or_else(|| match &self.mode {
                SetupMode::Add { dut, .. } => Some(dut.to_path_buf()),
                SetupMode::New => None,
            });
        let bench = plan
            .files
            .iter()
            .find(|f| f.kind == hbs_workspace::SetupFileKind::Bench)
            .map(|f| f.path.clone());
        let (Some(dut), Some(bench)) = (dut, bench) else {
            return Err(conflicting());
        };
        let writer =
            cx.new(|cx| SetupWrite::new(self.services.documents.clone(), (*plan).clone(), cx));
        cx.subscribe(&writer, move |this, writer, event: &SetupWriteEvent, cx| {
            this.status = Some(save_states(&writer, cx));
            if let SetupWriteEvent::Saved { files } = event {
                this.saved = Some((dut.clone(), bench.clone()));
                cx.emit(SetupWizardEvent::Saved {
                    files: files.clone(),
                    dut: dut.clone(),
                    bench: bench.clone(),
                });
            }
            cx.notify();
        })
        .detach();
        writer.update(cx, |w, cx| w.begin(cx));
        self.writer = Some(writer);
        Ok(())
    }
    fn act(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        let result = match act {
            Act::Back => {
                if let Some(step) = self.step.before() {
                    self.back_to(step, window, cx);
                }
                Ok(())
            }
            Act::Next => {
                self.next(window, cx);
                Ok(())
            }
            Act::Discover => self.discover(cx),
            Act::Apply => self.add(cx),
            Act::Save => match &self.writer {
                Some(w) => {
                    w.update(cx, |w, cx| w.begin(cx));
                    Ok(())
                }
                None => self.save(cx),
            },
            Act::ChooseBench => {
                if let Some((dut, bench)) = self.saved.clone() {
                    cx.emit(SetupWizardEvent::ChooseBench { dut, bench });
                }
                Ok(())
            }
            Act::Preflight => {
                cx.emit(SetupWizardEvent::Preflight);
                Ok(())
            }
            Act::Conformance => {
                let pack = self.ready(cx).and_then(|ready| {
                    let driver = self.devices.first()?.driver.clone();
                    ready
                        .bench_drivers()
                        .iter()
                        .find(|d| d.driver == driver)
                        .map(|d| d.pack.clone())
                });
                cx.emit(SetupWizardEvent::OpenPackManager { pack });
                Ok(())
            }
            Act::Close => {
                self.request_close(cx);
                Ok(())
            }
        };
        if let Err(e) = result {
            self.status = Some(Said::Both(e));
        }
        cx.notify();
    }
    /// Why `act` cannot act on the step on screen, in `lang`; `None` while it can.
    fn act_reason(&self, act: Act, lang: UiLanguage, cx: &App) -> Option<String> {
        let saving = self.writer.is_some();
        let writing = || {
            lang.label("the files are being written", "파일을 쓰는 중")
                .to_owned()
        };
        match act {
            Act::Back if self.step == SetupStep::Type => {
                Some(lang.label("no step before", "앞 단계 없음").to_owned())
            }
            Act::Next if self.step == SetupStep::Files => {
                Some(lang.label("no step after", "다음 단계 없음").to_owned())
            }
            Act::Discover | Act::Apply | Act::Next | Act::Back if saving => Some(writing()),
            Act::Save
                if self
                    .writer
                    .as_ref()
                    .is_some_and(|w| !w.read(cx).can_retry()) =>
            {
                Some(writing())
            }
            Act::Preflight if !self.saved_bench_chosen() => Some(
                lang.label("the saved bench is not chosen", "저장한 벤치를 고르지 않음")
                    .to_owned(),
            ),
            Act::Preflight => {
                let snapshot = self.services.station.read(cx).snapshot();
                crate::BenchAction::Preflight
                    .unavailable(&snapshot.bench)
                    .map(|r| r.text(lang).to_owned())
            }
            _ => None,
        }
    }
    fn act_label(&self, act: Act, cx: &App) -> &'static str {
        let lang = self.lang(cx);
        match act {
            Act::Back => lang.label("Back", "이전"),
            Act::Next => lang.label("Next", "다음"),
            Act::Discover => lang.label("Discover addresses", "주소 탐색"),
            Act::Apply => lang.label("Apply role", "역할 적용"),
            Act::Save if self.writer.as_ref().is_some_and(|w| w.read(cx).can_retry()) => {
                lang.label("Retry save", "저장 다시 시도")
            }
            Act::Save => lang.label("Save", "저장"),
            Act::ChooseBench => lang.label("Choose as bench", "벤치로 고르기"),
            Act::Preflight => lang.label("Run preflight", "사전 점검 시작"),
            Act::Conformance => lang.label(
                "Conformance test in the pack manager",
                "팩 관리자에서 적합성 시험",
            ),
            Act::Close => lang.label("Close", "닫기"),
        }
    }
    /// Whether `act` belongs on the step on screen.
    fn act_shown(&self, act: Act) -> bool {
        let done = self.saved.is_some();
        match act {
            Act::Discover => self.step == SetupStep::ThisPc,
            Act::Apply => self.step == SetupStep::Role,
            Act::Save => self.step == SetupStep::Files && !done,
            Act::ChooseBench | Act::Preflight | Act::Conformance => done,
            Act::Back | Act::Next => !done,
            Act::Close => true,
        }
    }
    fn field_element(&self, field: SetupField) -> AnyElement {
        let input = &self.inputs[field as usize];
        match &input.pick {
            Some(pick) => pick.combo.clone().into_any_element(),
            None => input.input.clone().into_any_element(),
        }
    }
    /// The driver step's lines and rows: the reason, the rows with their buttons, the next
    /// steps.
    fn driver_section(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.step != SetupStep::Driver || self.guide.is_empty() {
            return None;
        }
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let gap = gpui::px(style.metrics.padding());
        let mut section = div()
            .debug_selector(|| "bench-setup-driver-guide".into())
            .flex()
            .flex_col()
            .gap(gap)
            .px(gap);
        if let Some(reason) = &self.guide.reason
            && let Some(label) = crate::state_label(
                lang.select(&reason[0], &reason[1]).clone(),
                (hbs_ui::icons::Icon::Warning, hbs_ui::StatusTone::Warning),
                &self.look,
            )
        {
            section = section.child(label);
        }
        for (i, row) in self.guide.rows.iter().enumerate() {
            let this = cx.weak_entity();
            let mut line = div()
                .flex()
                .items_center()
                .justify_between()
                .gap(gap)
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(hbs_ui::painted_text(row.label.clone()))
                        .child(
                            div()
                                .text_size(gpui::px(style.metrics.secondary_size()))
                                .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                                .child(hbs_ui::painted_text(
                                    lang.select(&row.detail[0], &row.detail[1]).clone(),
                                )),
                        ),
                );
            if let Some(button) = row.button_label(lang) {
                let off = row.off.as_ref().map(|r| {
                    SharedString::from(hbs_ui::ui_format!(
                        lang,
                        "Unavailable ({})",
                        "쓸 수 없음({})",
                        lang.select(&r[0], &r[1])
                    ))
                });
                line = line.child(
                    Button::new(
                        SharedString::from(format!("setup-driver-row-{i}")),
                        button,
                        &row.focus,
                        self.look.clone(),
                    )
                    .kind(hbs_ui::ButtonKind::Text)
                    .unavailable(off)
                    .on_activate(move |_, cx| {
                        let _ = this.update(cx, |w, cx| w.press_row(i, cx));
                    }),
                );
            }
            section = section.child(line);
        }
        for text in &self.guide.notes {
            section = section.child(
                div()
                    .text_size(gpui::px(style.metrics.secondary_size()))
                    .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                    .child(hbs_ui::painted_text(
                        lang.select(&text[0], &text[1]).clone(),
                    )),
            );
        }
        Some(section.into_any_element())
    }
    /// The `쓸 파일` step: each file's head and lines, the notes above them.
    fn files_section(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.step != SetupStep::Files {
            return None;
        }
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let gap = gpui::px(style.metrics.padding());
        let mut section = div()
            .debug_selector(|| "bench-setup-files".into())
            .flex()
            .flex_col()
            .px(gap);
        for row in self.preview.rows.iter() {
            section = section.child(match row {
                PreviewRow::Head(text) => div()
                    .pt(gap)
                    .child(hbs_ui::painted_text(
                        lang.select(&text[0], &text[1]).clone(),
                    ))
                    .into_any_element(),
                PreviewRow::Note(text, warning) => {
                    let text = lang.select(&text[0], &text[1]).clone();
                    let (icon, tone) = if *warning {
                        (hbs_ui::icons::Icon::Warning, hbs_ui::StatusTone::Warning)
                    } else {
                        (hbs_ui::icons::Icon::Info, hbs_ui::StatusTone::Info)
                    };
                    crate::state_label(text.clone(), (icon, tone), &self.look)
                        .unwrap_or_else(|| hbs_ui::painted_text(text).into_any_element())
                }
                PreviewRow::Line(text) => div()
                    .font_family(hbs_ui::metrics::CODE_FONT_FAMILY)
                    .text_size(gpui::px(style.metrics.secondary_size()))
                    .whitespace_nowrap()
                    .child(hbs_ui::painted_text(text.clone()))
                    .into_any_element(),
            });
        }
        Some(section.into_any_element())
    }
}
impl Render for BenchSetupWizard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let mut root = div()
            .id("bench-setup-form")
            .on_key_down(cx.listener(|w, event: &gpui::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape"
                    && event.keystroke.modifiers == gpui::Modifiers::default()
                {
                    w.request_close(cx);
                    cx.stop_propagation();
                }
            }))
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.body_scroll)
            .flex()
            .flex_col();
        let gap = gpui::px(style.metrics.padding());
        let mut strip = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(gpui::px(style.metrics.space()));
        for (i, step) in SetupStep::ALL.into_iter().enumerate() {
            let this = cx.weak_entity();
            let reason = (step > self.step).then(|| {
                SharedString::from(lang.label(
                    "Unavailable (finish the steps before it first)",
                    "쓸 수 없음(앞 단계를 먼저 마쳐야 함)",
                ))
            });
            strip = strip.child(
                Button::new(
                    SharedString::from(format!("setup-step-{}", i + 1)),
                    format!("{} {}", i + 1, step.title(lang)),
                    &self.step_focus[i],
                    self.look.clone(),
                )
                .kind(hbs_ui::ButtonKind::Text)
                .full_width_with_shortcut("")
                .selected(step == self.step)
                .unavailable(reason)
                .on_activate(move |window, cx| {
                    let _ = this.update(cx, |w, cx| w.back_to(step, window, cx));
                }),
            );
        }
        let mut fields = div().min_w_0().flex_1().flex().flex_col();
        // The values of this PC go to the local layer only (`ux.md` 2.3).
        if self.step == SetupStep::ThisPc {
            fields = fields.child(div().pb(gap).child(hbs_ui::painted_text(lang.label(
                "Values of this PC · Written to the local bench layer",
                "이 PC의 값 · 벤치 로컬 층에 씀",
            ))));
        }
        let first = SetupField::ALL
            .into_iter()
            .find(|f| f.step() == self.step && self.field_shown(*f));
        for field in SetupField::ALL
            .into_iter()
            .filter(|f| f.step() == self.step && self.field_shown(*f))
        {
            fields = fields.child(
                style
                    .section_row(field.label(lang), self.field_element(field))
                    .when(first == Some(field), |r| r.border_t_0()),
            );
        }
        // The steps and the fields keep their height: a body lower than them scrolls (BB3-UI
        // F1). Before, the row shrank to the body and the rows under its bottom could not be
        // reached.
        root = root.child(
            div()
                .flex()
                .flex_1()
                .flex_shrink_0()
                .gap(gap)
                .p(gap)
                .child(strip)
                .child(fields),
        );
        if self.step == SetupStep::ThisPc {
            root = root.child(lang.label(
                "A TCP address is typed: tcp:<host>:<port>",
                "TCP 주소는 직접 적음: tcp:<호스트>:<포트>",
            ));
        }
        // No debugger pack for the chosen type: the fixed word and how to install one (ONB-2).
        if self.step == SetupStep::Driver
            && let Some(missing) = &self.debugger
        {
            let mut guidance = div()
                .debug_selector(|| "bench-setup-debugger-pack".into())
                .flex()
                .flex_col()
                .gap(gap)
                .px(gap);
            if let Some(label) = crate::state_label(
                missing.word.clone(),
                (hbs_ui::icons::Icon::Warning, hbs_ui::StatusTone::Warning),
                &self.look,
            ) {
                guidance = guidance.child(label);
            }
            root = root.child(
                guidance.child(
                    div()
                        .text_size(gpui::px(style.metrics.secondary_size()))
                        .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                        .child(hbs_ui::painted_text(missing.install.clone())),
                ),
            );
        }
        if let Some(section) = self.driver_section(cx) {
            root = root.child(section);
        }
        if let Some(section) = self.files_section(cx) {
            root = root.child(section);
        }
        let mut buttons = div()
            .flex()
            .flex_wrap()
            .gap(gap)
            .items_center()
            .justify_end();
        for (i, act) in ACTS.into_iter().enumerate() {
            if !self.act_shown(act) {
                continue;
            }
            let this = cx.weak_entity();
            let reason = self.act_reason(act, lang, cx).map(|reason| {
                SharedString::from(hbs_ui::ui_format!(
                    lang,
                    "Unavailable ({reason})",
                    "쓸 수 없음({reason})"
                ))
            });
            buttons = buttons.child(
                Button::new(
                    match act {
                        Act::Back => "setup-back",
                        Act::Next => "setup-next",
                        Act::Discover => "setup-discover",
                        Act::Apply => "setup-add",
                        Act::Save => "setup-save",
                        Act::ChooseBench => "setup-choose-bench",
                        Act::Preflight => "setup-preflight",
                        Act::Conformance => "setup-conformance",
                        Act::Close => "setup-cancel",
                    },
                    self.act_label(act, cx),
                    &self.focus[i],
                    self.look.clone(),
                )
                .kind(
                    if matches!(act, Act::Save)
                        || (matches!(act, Act::Next) && self.step != SetupStep::Files)
                        // The next thing to do while the saved bench is not chosen.
                        || (matches!(act, Act::ChooseBench) && !self.saved_bench_chosen())
                    {
                        hbs_ui::ButtonKind::Primary
                    } else {
                        hbs_ui::ButtonKind::Text
                    },
                )
                .unavailable(reason)
                .on_activate(move |window, cx| {
                    let _ = this.update(cx, |w, cx| {
                        // A press of a button that cannot act says why (FR-UXA-18).
                        let [english, korean] = [UiLanguage::English, UiLanguage::Korean]
                            .map(|lang| w.act_reason(act, lang, cx));
                        if let (Some(english), Some(korean)) = (english, korean) {
                            w.status = Some(Said::Both(said(|lang| {
                                let reason = lang.select(&english, &korean);
                                hbs_ui::ui_format!(
                                    lang,
                                    "Unavailable ({reason})",
                                    "쓸 수 없음({reason})"
                                )
                            })));
                            cx.notify();
                            return;
                        }
                        w.act(act, window, cx)
                    });
                }),
            );
        }
        // The body is the dialog's size; taller rows scroll it with the kit's bar (BB3-UI F1).
        let body = div()
            .debug_selector(|| "bench-setup-body".into())
            .relative()
            .w(style
                .metrics
                .scaled_px(SETUP_WIDTH)
                .min(window.viewport_size().width * 0.85))
            .h((window.viewport_size().height * 0.55)
                .min(gpui::px(style.metrics.rem_pixels(SETUP_HEIGHT_REM))))
            .child(root)
            .child(self.body_bar.element(style));
        let view = cx.weak_entity();
        let title = match self.mode {
            SetupMode::New => lang.label("Bench setup", "벤치 설정"),
            SetupMode::Add { .. } => lang.label("Add device", "장비 더하기"),
        };
        hbs_ui::modal::DialogFrame::new(style, title, body, move |_, cx| {
            let _ = view.update(cx, |w, cx| w.request_close(cx));
        })
        .left(
            div()
                .flex()
                .flex_col()
                .text_size(gpui::px(style.metrics.secondary_size()))
                .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                .child(self.added.clone())
                .child(hbs_ui::painted_text(SharedString::from(
                    self.status_in(lang).to_owned(),
                ))),
        )
        .right(buttons)
    }
}

/// The setup dialog's width at the default UI size: a dialog width, not a spacing step.
const SETUP_WIDTH: f32 = 560.;
/// The setup dialog's greatest height in rem: a dialog height, not a spacing step.
const SETUP_HEIGHT_REM: f32 = 32.;

#[cfg(test)]
#[cfg(feature = "fixtures")]
#[path = "../tests/setup/mod.rs"]
mod tests;
