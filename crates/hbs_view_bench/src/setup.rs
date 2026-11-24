//! The setup page authors ordinary files. Inventory is read-only and an inventory hint
//! is displayed separately from an expected identity entered by the person.
use super::BenchEditorServices;
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Render, SharedString, Window, div,
    prelude::*,
};
use hbs_schema::{Name, TypeId, TypeName};
use hbs_station::{BenchRequest, DiscoveryCandidate, DiscoveryQuery, SessionState, StationEvent};
use hbs_ui::{
    Button, InputTextStyle, TextInput, UiAppearance, focus_handle,
    menu::{Menu, MenuEntry, MenuSelected},
};
use hbs_workspace::{
    BenchSetup, RegistryEvent, RegistryReady, RegistryState, SetupDevice, SetupLimits, SetupRail,
    SetupRole, SetupWrite, SetupWriteEvent,
};
use std::{
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

fn discovery_issue(lang: hbs_ui::UiLanguage, issue: &hbs_station::DiscoveryIssue) -> String {
    use hbs_station::{DiscoveryIssueKind as K, Known};
    use hbs_workspace::AddressProblem as P;
    let label = match &issue.kind {
        Known::Unrecognized(raw) => format!(
            "{} {raw}",
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
        ),
        Known::Known(k) => match k {
            K::TransportMissing => lang.label("No transport kind", "전송 종류 없음"),
            K::TransportMismatch => lang.label("Transport mismatch", "전송 불일치"),
            K::TransportUnknown => P::TransportUnknown.description_in(lang.select(
                hbs_workspace::Language::English,
                hbs_workspace::Language::Korean,
            )),
            K::UsbIdentity => P::UsbIdentity.description_in(lang.select(
                hbs_workspace::Language::English,
                hbs_workspace::Language::Korean,
            )),
            K::SerialForm => P::SerialForm.description_in(lang.select(
                hbs_workspace::Language::English,
                hbs_workspace::Language::Korean,
            )),
            K::ComNumberRange => P::ComNumberRange.description_in(lang.select(
                hbs_workspace::Language::English,
                hbs_workspace::Language::Korean,
            )),
            K::TcpForm => P::TcpForm.description_in(lang.select(
                hbs_workspace::Language::English,
                hbs_workspace::Language::Korean,
            )),
            K::HostName => P::HostName.description_in(lang.select(
                hbs_workspace::Language::English,
                hbs_workspace::Language::Korean,
            )),
            K::Ipv6Host => P::Ipv6Host.description_in(lang.select(
                hbs_workspace::Language::English,
                hbs_workspace::Language::Korean,
            )),
            K::HostForm => P::HostForm.description_in(lang.select(
                hbs_workspace::Language::English,
                hbs_workspace::Language::Korean,
            )),
            K::Ipv4Form => P::Ipv4Form.description_in(lang.select(
                hbs_workspace::Language::English,
                hbs_workspace::Language::Korean,
            )),
            K::PortForm => P::PortForm.description_in(lang.select(
                hbs_workspace::Language::English,
                hbs_workspace::Language::Korean,
            )),
            K::PortRange => P::PortRange.description_in(lang.select(
                hbs_workspace::Language::English,
                hbs_workspace::Language::Korean,
            )),
            K::InterfaceOsError => lang.label("I/O error", "입출력 오류"),
            K::InterfaceProperty => {
                lang.label("Cannot verify device properties", "장비 속성 확인 불가")
            }
            K::InterfaceUnavailable => lang.label("Cannot verify address", "주소 확인 불가"),
        }
        .to_owned(),
    };
    let mut parts = vec![label];
    if let Some(index) = issue.index {
        parts.push(hbs_ui::ui_format!(
            lang,
            "Interface {index}",
            "인터페이스 {index}"
        ));
    }
    if let Some(code) = issue.code {
        parts.push(hbs_ui::ui_format!(lang, "Code {code}", "코드 {code}"));
    }
    parts.extend(
        [
            &issue.transport,
            &issue.address,
            &issue.operation,
            &issue.detail,
        ]
        .into_iter()
        .flatten()
        .cloned(),
    );
    parts.join(" · ")
}

#[derive(Clone, Debug)]
pub enum SetupWizardEvent {
    Cancel,
    Saved { dut: PathBuf, bench: PathBuf },
}
#[derive(Clone, Copy)]
enum Field {
    Dut,
    Bench,
    Instance,
    Tcp,
    IdentityKey,
    IdentityValue,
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
}
impl Field {
    fn fields(lang: hbs_ui::UiLanguage) -> [(Self, &'static str); 21] {
        [
            (Self::Dut, lang.label("DUT profile name", "DUT 프로필 이름")),
            (Self::Bench, lang.label("Bench name", "벤치 이름")),
            (Self::Instance, lang.label("Device name", "장비 이름")),
            (Self::Tcp, lang.label("TCP address", "TCP 주소")),
            (
                Self::IdentityKey,
                lang.label("Expected identity field", "기대 신원 항목"),
            ),
            (
                Self::IdentityValue,
                lang.label("Expected identity value", "기대 신원 값"),
            ),
            (Self::Role, lang.label("Role name", "역할 이름")),
            (
                Self::Route,
                lang.label("Endpoint/channel (optional)", "끝점·채널 · 선택"),
            ),
            (
                Self::Groups,
                lang.label(
                    "Required groups, comma-separated",
                    "필요한 그룹 · 쉼표 구분",
                ),
            ),
            (
                Self::Safe,
                lang.label("Safe position (optional)", "안전 위치 · 선택"),
            ),
            (
                Self::LimitKind,
                lang.label("Limit kind (optional)", "한계 종류 · 선택"),
            ),
            (Self::LimitName, lang.label("Limit name", "한계 이름")),
            (
                Self::Min,
                lang.label("Minimum value and unit (optional)", "최소값과 단위 · 선택"),
            ),
            (
                Self::Max,
                lang.label("Maximum value and unit", "최대값과 단위"),
            ),
            (
                Self::Feeds,
                lang.label("Supplied rail", "전원을 공급하는 레일"),
            ),
            (Self::Switches, lang.label("Switched rail", "전환하는 레일")),
            (
                Self::Rail,
                lang.label("Rail declaration · Name", "레일 선언 · 이름"),
            ),
            (Self::Nominal, lang.label("Rated voltage", "정격 전압")),
            (Self::Low, lang.label("Minimum voltage", "최소 전압")),
            (Self::High, lang.label("Maximum voltage", "최대 전압")),
            (Self::Current, lang.label("Maximum current", "최대 전류")),
        ]
    }
}
#[derive(Clone, Copy)]
enum Choice {
    Type,
    Driver,
    Transport,
    Address,
}
struct Selection {
    kind: Option<TypeId>,
    driver: Option<TypeName>,
    transport: Option<String>,
    address: Option<DiscoveryCandidate>,
}
pub struct BenchSetupWizard {
    services: BenchEditorServices,
    folder: Arc<Path>,
    look: Entity<UiAppearance>,
    inputs: Vec<Entity<TextInput>>,
    focus: [FocusHandle; 4],
    menus: [Option<Entity<Menu>>; 4],
    selection: Selection,
    devices: Vec<SetupDevice>,
    roles: Vec<SetupRole>,
    candidates: Arc<[DiscoveryCandidate]>,
    waiting: Option<(String, String)>,
    sent: bool,
    status: SharedString,
    added: SharedString,
    writer: Option<Entity<SetupWrite>>,
    draft: Rc<()>,
}
/// One line per file: its path and its save state in the window's language.
fn save_states(writer: &Entity<SetupWrite>, look: &UiAppearance, cx: &App) -> SharedString {
    let lang = look.snapshot().language;
    writer
        .read(cx)
        .states_in(lang.select(
            hbs_workspace::Language::English,
            hbs_workspace::Language::Korean,
        ))
        .into_iter()
        .map(|(p, s)| format!("{} · {s}", p.display()))
        .collect::<Vec<_>>()
        .join("\n")
        .into()
}
impl gpui::Focusable for BenchSetupWizard {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.inputs[Field::Dut as usize].focus_handle(cx)
    }
}
impl EventEmitter<SetupWizardEvent> for BenchSetupWizard {}
impl BenchSetupWizard {
    pub fn new(
        services: BenchEditorServices,
        folder: Arc<Path>,
        look: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let lang = look.read(cx).snapshot().language;
        let inputs = Field::fields(lang)
            .iter()
            .map(|(key, _)| {
                cx.new(|cx| {
                    TextInput::new(
                        look.clone(),
                        InputTextStyle::Content,
                        10 + *key as isize,
                        window,
                        cx,
                    )
                })
            })
            .collect();
        cx.subscribe(&services.registries, |this, _, _: &RegistryEvent, cx| {
            this.draft = Rc::new(());
            this.waiting = None;
            this.sent = false;
            this.selection = Selection {
                kind: None,
                driver: None,
                transport: None,
                address: None,
            };
            this.menus = Default::default();
            this.types(cx);
            cx.notify();
        })
        .detach();
        // The two files' save states follow a change of the screen language (UI-14).
        cx.observe(&look, |this, look, cx| {
            if let Some(writer) = this.writer.clone() {
                this.status = save_states(&writer, look.read(cx), cx);
                cx.notify();
            }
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
        let mut w = Self {
            services,
            folder,
            look,
            inputs,
            focus: std::array::from_fn(|i| focus_handle(30 + i as isize, cx)),
            menus: Default::default(),
            selection: Selection {
                kind: None,
                driver: None,
                transport: None,
                address: None,
            },
            devices: vec![],
            roles: vec![],
            candidates: Arc::from([]),
            waiting: None,
            sent: false,
            status: "".into(),
            added: "".into(),
            writer: None,
            draft: Rc::new(()),
        };
        w.types(cx);
        w
    }
    fn ready(&self, cx: &App) -> Option<RegistryReady> {
        match self.services.registries.read(cx).state().as_ref() {
            RegistryState::Ready(r) => Some(r.clone()),
            _ => None,
        }
    }
    fn menu(&mut self, choice: Choice, label: String, values: Vec<String>, cx: &mut Context<Self>) {
        let entries = values.iter().cloned().map(MenuEntry::new).collect();
        self.menu_entries(choice, label, values, entries, cx);
    }
    fn menu_entries(
        &mut self,
        choice: Choice,
        label: String,
        values: Vec<String>,
        entries: Vec<MenuEntry>,
        cx: &mut Context<Self>,
    ) {
        let i = choice as usize;
        let menu = cx.new(|cx| Menu::new(label, entries, self.look.clone(), i as isize, cx));
        cx.subscribe(&menu, move |w, source, event: &MenuSelected, cx| {
            if w.menus[i].as_ref() == Some(&source)
                && let Some(value) = values.get(event.index)
            {
                w.choose(choice, value, cx);
            }
        })
        .detach();
        self.menus[i] = Some(menu);
    }
    fn types(&mut self, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        if let Some(r) = self.ready(cx) {
            self.menu(
                Choice::Type,
                lang.label("Select device type", "장비 타입 선택").into(),
                r.snapshot()
                    .registry
                    .types()
                    .iter()
                    .map(|kind| kind.id.to_string())
                    .collect(),
                cx,
            );
        }
    }
    fn choose(&mut self, choice: Choice, value: &str, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let Some(ready) = self.ready(cx) else {
            return;
        };
        let drivers = ready.bench_drivers();
        match choice {
            Choice::Type => {
                let Some(kind) = TypeId::parse(value) else {
                    return;
                };
                let mut choices = Vec::new();
                let mut entries = Vec::new();
                for driver in drivers.iter().filter(|d| d.implements.contains(&kind)) {
                    choices.push(driver.driver.as_str().to_owned());
                    let entry = if driver.selectable() {
                        MenuEntry::new(driver.description(lang.select(
                            hbs_workspace::Language::English,
                            hbs_workspace::Language::Korean,
                        )))
                    } else {
                        match MenuEntry::new(driver.identity_label(lang.select(
                            hbs_workspace::Language::English,
                            hbs_workspace::Language::Korean,
                        )))
                        .disabled(driver.pack_status(lang.select(
                            hbs_workspace::Language::English,
                            hbs_workspace::Language::Korean,
                        ))) {
                            Ok(entry) => entry,
                            Err(e) => {
                                self.status = e.into();
                                cx.notify();
                                return;
                            }
                        }
                    };
                    entries.push(entry);
                }
                self.selection = Selection {
                    kind: Some(kind),
                    driver: None,
                    transport: None,
                    address: None,
                };
                self.menus[2] = None;
                self.menus[3] = None;
                self.menu_entries(
                    Choice::Driver,
                    lang.label("Select driver", "드라이버 선택").into(),
                    choices,
                    entries,
                    cx,
                );
            }
            Choice::Driver => {
                let Some(d) = drivers.iter().find(|d| {
                    d.selectable()
                        && d.driver.as_str() == value
                        && self
                            .selection
                            .kind
                            .as_ref()
                            .is_some_and(|t| d.implements.contains(t))
                }) else {
                    return;
                };
                self.selection.driver = Some(d.driver.clone());
                self.selection.transport = None;
                self.selection.address = None;
                self.menus[3] = None;
                self.menu(
                    Choice::Transport,
                    lang.label("Select transport", "전송 선택").into(),
                    d.transports.iter().map(|n| n.as_str().to_owned()).collect(),
                    cx,
                );
            }
            Choice::Transport => {
                self.selection.transport = Some(value.into());
                self.selection.address = None;
                self.menus[3] = None;
            }
            Choice::Address => {
                self.selection.address =
                    self.candidates.iter().find(|a| a.address == value).cloned();
            }
        }
        self.waiting = None;
        self.sent = false;
        self.status = if let Some(c) = &self.selection.address {
            let usb_limit =
                if c.address.starts_with("serial:usb=") || c.address.starts_with("hid:usb=") {
                    lang.label(
                        " · USB serial address · Unverified on hardware",
                        " · USB 시리얼 주소 · 실장비 미검증",
                    )
                } else {
                    ""
                };
            hbs_ui::ui_format!(
                lang,
                "Discovery clue · Manufacturer {} · Model {} · Serial {} · Location {}{usb_limit}",
                "탐색 단서 · 제조사 {} · 모델 {} · 시리얼 {} · 위치 {}{usb_limit}",
                c.hint
                    .vendor
                    .as_deref()
                    .unwrap_or(lang.label("None", "없음")),
                c.hint
                    .model
                    .as_deref()
                    .unwrap_or(lang.label("None", "없음")),
                c.hint
                    .serial
                    .as_deref()
                    .unwrap_or(lang.label("None", "없음")),
                c.hint
                    .location
                    .as_deref()
                    .unwrap_or(lang.label("None", "없음"))
            )
            .into()
        } else if matches!(choice, Choice::Driver) {
            drivers
                .iter()
                .find(|d| d.driver.as_str() == value)
                .map(|d| {
                    d.description(lang.select(
                        hbs_workspace::Language::English,
                        hbs_workspace::Language::Korean,
                    ))
                })
                .unwrap_or_else(|| value.into())
                .into()
        } else {
            value.to_owned().into()
        };
        cx.notify();
    }
    fn discover(&mut self, cx: &mut Context<Self>) -> Result<(), String> {
        let lang = self.look.read(cx).snapshot().language;
        let driver = self
            .selection
            .driver
            .as_ref()
            .ok_or(lang.label("Driver selection required", "드라이버 선택 필요"))?
            .as_str()
            .to_owned();
        let transport = self
            .selection
            .transport
            .clone()
            .ok_or(lang.label("Transport selection required", "전송 선택 필요"))?;
        self.candidates = Arc::from([]);
        self.waiting = Some((driver, transport));
        self.sent = false;
        self.selection.address = None;
        self.menus[3] = None;
        if matches!(
            self.services.station.read(cx).snapshot().session,
            SessionState::Idle | SessionState::Ended(_)
        ) {
            self.services
                .station
                .update(cx, |s, cx| s.start_session(cx))
                .map_err(|e| e.message_in(crate::model_language(lang)))?;
        }
        self.inventory_event(cx);
        Ok(())
    }
    fn inventory_event(&mut self, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let Some((driver, transport)) = self.waiting.clone() else {
            return;
        };
        let snap = self.services.station.read(cx).snapshot();
        if let SessionState::Ended(end) = &snap.session {
            let model = crate::model_language(lang);
            self.status = hbs_schema::language::unavailable(model, &end.message_in(model)).into();
            self.waiting = None;
            cx.notify();
            return;
        }
        if snap.session != SessionState::Ready {
            return;
        }
        if !self.sent {
            self.sent = true;
            if let Err(e) = self.services.station.update(cx, |s, cx| {
                s.request_bench(
                    BenchRequest::Discover(DiscoveryQuery { driver, transport }),
                    cx,
                )
            }) {
                self.waiting = None;
                self.status = e
                    .message_in(lang.select(
                        hbs_workspace::Language::English,
                        hbs_workspace::Language::Korean,
                    ))
                    .into();
            } else {
                self.status = lang.label("Searching", "찾는 중").into();
            }
        } else if snap.bench.pending.is_none() {
            self.waiting = None;
            if let Some(err) = &snap.bench.error {
                let description = err.description_in(lang.select(
                    hbs_workspace::Language::English,
                    hbs_workspace::Language::Korean,
                ));
                self.status =
                    hbs_ui::ui_format!(lang, "Discovery · {}", "탐색 · {}", description).into();
            } else if let Some(found) = &snap.bench.candidates {
                self.candidates = found.clone();
                self.status = if found.is_empty() {
                    lang.label("No discovered addresses", "탐색된 주소 없음")
                        .into()
                } else {
                    hbs_ui::ui_format!(
                        lang,
                        "{} addresses discovered",
                        "탐색된 주소 {}개",
                        found.len()
                    )
                    .into()
                };
                if !snap.bench.discovery_issues.is_empty() {
                    self.status = format!(
                        "{} · {}",
                        self.status,
                        snap.bench
                            .discovery_issues
                            .iter()
                            .map(|issue| discovery_issue(lang, issue))
                            .collect::<Vec<_>>()
                            .join(" · ")
                    )
                    .into();
                }
                self.menu(
                    Choice::Address,
                    lang.label("Select discovered address", "탐색한 주소 선택")
                        .into(),
                    found.iter().map(|a| a.address.clone()).collect(),
                    cx,
                );
            }
        }
        cx.notify();
    }
    fn value<'a>(&self, field: Field, cx: &'a App) -> &'a str {
        self.inputs[field as usize].read(cx).value().trim()
    }
    fn add(&mut self, cx: &mut Context<Self>) -> Result<(), String> {
        let lang = self.look.read(cx).snapshot().language;
        let name = |key| {
            Name::new(self.value(key, cx)).ok_or_else(|| {
                hbs_ui::ui_format!(
                    lang,
                    "Invalid name · {}",
                    "이름 형식 · {}",
                    Field::fields(lang)[key as usize].1
                )
            })
        };
        let device = name(Field::Instance)?;
        let role = name(Field::Role)?;
        let kind = self
            .selection
            .kind
            .clone()
            .ok_or(lang.label("Device type selection required", "장비 타입 선택 필요"))?;
        let driver = self
            .selection
            .driver
            .clone()
            .ok_or(lang.label("Driver selection required", "드라이버 선택 필요"))?;
        let transport = self
            .selection
            .transport
            .as_deref()
            .ok_or(lang.label("Transport selection required", "전송 선택 필요"))?;
        let address = if transport == "tcp" {
            self.value(Field::Tcp, cx).to_owned()
        } else {
            self.selection
                .address
                .as_ref()
                .ok_or(lang.label(
                    "Discovered address selection required",
                    "탐색한 주소 선택 필요",
                ))?
                .address
                .clone()
        };
        if address.split_once(':').map(|(t, _)| t) != Some(transport) {
            return Err(lang
                .label(
                    "Selected transport and address disagree",
                    "선택한 전송과 주소가 다름",
                )
                .into());
        }
        let mut expect = vec![];
        if !self.value(Field::IdentityKey, cx).is_empty()
            || !self.value(Field::IdentityValue, cx).is_empty()
        {
            let value = self.value(Field::IdentityValue, cx);
            if value.is_empty() {
                return Err(lang
                    .label("Expected identity value required", "기대 신원 값 필요")
                    .into());
            }
            expect.push((name(Field::IdentityKey)?, value.into()));
        }
        let limits = if [Field::LimitKind, Field::LimitName, Field::Min, Field::Max]
            .iter()
            .all(|f| self.value(*f, cx).is_empty())
        {
            vec![]
        } else {
            vec![SetupLimits {
                kind: name(Field::LimitKind)?,
                name: name(Field::LimitName)?,
                min: (!self.value(Field::Min, cx).is_empty())
                    .then(|| self.value(Field::Min, cx).into()),
                max: self.value(Field::Max, cx).into(),
            }]
        };
        let route = self.value(Field::Route, cx);
        let optional = |f| {
            if self.value(f, cx).is_empty() {
                Ok(None)
            } else {
                name(f).map(Some)
            }
        };
        let rail = if [
            Field::Rail,
            Field::Nominal,
            Field::Low,
            Field::High,
            Field::Current,
        ]
        .iter()
        .all(|k| self.value(*k, cx).is_empty())
        {
            None
        } else {
            Some(SetupRail {
                name: name(Field::Rail)?,
                nominal: self.value(Field::Nominal, cx).into(),
                min: self.value(Field::Low, cx).into(),
                max: self.value(Field::High, cx).into(),
                max_current: self.value(Field::Current, cx).into(),
            })
        };
        let binding = SetupRole {
            rail,
            feeds: optional(Field::Feeds)?,
            switches: optional(Field::Switches)?,
            role: role.clone(),
            kind,
            device: device.clone(),
            route: if route.is_empty() {
                vec![]
            } else {
                route.split('.').map(str::to_owned).collect()
            },
            needs: self
                .value(Field::Groups, cx)
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| Name::new(s).ok_or(lang.label("Invalid group name", "그룹 이름 형식")))
                .collect::<Result<Vec<_>, _>>()?,
            safe: if self.value(Field::Safe, cx).is_empty() {
                None
            } else {
                Some(name(Field::Safe)?)
            },
            limits,
        };
        let declaration = SetupDevice {
            name: device.clone(),
            driver,
            address,
            expect,
        };
        let mut devices = self.devices.clone();
        let mut roles = self.roles.clone();
        if let Some(existing) = devices.iter().find(|d| d.name == device) {
            if *existing != declaration {
                return Err(lang
                    .label(
                        "Conflicting connections or identities for the same device",
                        "같은 장비에 서로 다른 연결 또는 신원",
                    )
                    .into());
            }
        } else {
            devices.push(declaration);
        }
        if let Some(previous) = roles.iter_mut().find(|r| r.role == role) {
            *previous = binding;
        } else {
            roles.push(binding);
        }
        let ready = self
            .ready(cx)
            .ok_or(lang.label("Registry not ready", "레지스트리 준비 안 됨"))?;
        let candidate = BenchSetup {
            dut: name(Field::Dut)?,
            bench: name(Field::Bench)?,
            devices,
            roles,
        };
        let generation = ready.snapshot().generation;
        let job = cx.background_spawn(async move {
            candidate
                .compose(
                    &ready,
                    lang.select(
                        hbs_workspace::Language::English,
                        hbs_workspace::Language::Korean,
                    ),
                )
                .map(|_| candidate)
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
                    this.status = lang.label("Stale registry", "레지스트리가 낡음").into();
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
                        this.status = lang.label("Before save", "저장 전").into();
                    }
                    Err(e) => this.status = e.into(),
                }
                cx.notify();
            });
        })
        .detach();
        Ok(())
    }
    fn save(&mut self, cx: &mut Context<Self>) -> Result<(), String> {
        let lang = self.look.read(cx).snapshot().language;
        if self.writer.is_some() {
            return Err(lang
                .label("Check document save state", "문서 저장 상태를 확인해야 함")
                .into());
        }
        let ready = self
            .ready(cx)
            .ok_or(lang.label("Registry not ready", "레지스트리 준비 안 됨"))?;
        let draft = BenchSetup {
            dut: Name::new(self.value(Field::Dut, cx))
                .ok_or(lang.label("Invalid DUT name", "DUT 이름 형식"))?,
            bench: Name::new(self.value(Field::Bench, cx))
                .ok_or(lang.label("Invalid bench name", "벤치 이름 형식"))?,
            devices: self.devices.clone(),
            roles: self.roles.clone(),
        };
        let generation = ready.snapshot().generation;
        let job = cx.background_spawn(async move {
            draft.compose(
                &ready,
                lang.select(
                    hbs_workspace::Language::English,
                    hbs_workspace::Language::Korean,
                ),
            )
        });
        let epoch = Rc::new(());
        self.draft = epoch.clone();
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                if !Rc::ptr_eq(&this.draft, &epoch) || this.writer.is_some() {
                    return;
                }
                if this
                    .ready(cx)
                    .is_none_or(|r| r.snapshot().generation != generation)
                {
                    this.status = lang.label("Stale registry", "레지스트리가 낡음").into();
                    cx.notify();
                    return;
                }
                match result {
                    Err(e) => this.status = e.into(),
                    Ok(texts) => {
                        let writer = cx.new(|cx| {
                            SetupWrite::new(
                                this.services.documents.clone(),
                                &this.folder,
                                texts,
                                cx,
                            )
                        });
                        cx.subscribe(&writer, |this, writer, event: &SetupWriteEvent, cx| {
                            this.status = save_states(&writer, this.look.read(cx), cx);
                            if let SetupWriteEvent::Saved { dut, bench } = event {
                                cx.emit(SetupWizardEvent::Saved {
                                    dut: dut.clone(),
                                    bench: bench.clone(),
                                });
                            }
                            cx.notify();
                        })
                        .detach();
                        writer.update(cx, |w, cx| w.begin(cx));
                        this.writer = Some(writer);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        Ok(())
    }
}
impl Render for BenchSetupWizard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.look.read(cx).snapshot().language;
        let mut root = div()
            .id("bench-setup-form")
            .on_key_down(cx.listener(|_, event: &gpui::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape"
                    && event.keystroke.modifiers == gpui::Modifiers::default()
                {
                    cx.emit(SetupWizardEvent::Cancel);
                    cx.stop_propagation();
                }
            }))
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(lang.label("Bench setup", "벤치 설정"));
        for m in self.menus.iter().flatten() {
            root = root.child(m.clone());
        }
        for (key, label) in Field::fields(lang) {
            if matches!(key, Field::Tcp) && self.selection.transport.as_deref() != Some("tcp") {
                continue;
            }
            root = root.child(label).child(self.inputs[key as usize].clone());
        }
        let mut buttons = div().flex();
        for (i, (id, label)) in [
            (
                "setup-discover",
                lang.label("Discover addresses", "주소 탐색"),
            ),
            ("setup-add", lang.label("Apply role", "역할 적용")),
            (
                "setup-save",
                if self.writer.as_ref().is_some_and(|w| w.read(cx).can_retry()) {
                    lang.label("Retry save", "저장 다시 시도")
                } else {
                    lang.label("Save both documents", "두 문서 저장")
                },
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let this = cx.weak_entity();
            buttons = buttons.child(
                Button::new(id, label, &self.focus[i], self.look.clone())
                    .disabled(
                        self.writer
                            .as_ref()
                            .is_some_and(|w| i != 2 || !w.read(cx).can_retry()),
                    )
                    .on_activate(move |_, cx| {
                        let _ = this.update(cx, |s, cx| {
                            let result = match i {
                                0 => s.discover(cx),
                                1 => s.add(cx),
                                _ => match &s.writer {
                                    Some(w) => {
                                        w.update(cx, |w, cx| w.begin(cx));
                                        Ok(())
                                    }
                                    None => s.save(cx),
                                },
                            };
                            if let Err(e) = result {
                                s.status = e.into();
                            }
                            cx.notify();
                        });
                    }),
            );
        }
        let view = cx.weak_entity();
        buttons = buttons.child(
            Button::new(
                "setup-cancel",
                lang.label("Close", "닫기"),
                &self.focus[3],
                self.look.clone(),
            )
            .on_activate(move |_, cx| {
                let _ = view.update(cx, |_, cx| cx.emit(SetupWizardEvent::Cancel));
            }),
        );
        root.child(buttons)
            .child(self.added.clone())
            .child(hbs_ui::painted_text(self.status.clone()))
    }
}

#[cfg(all(test, feature = "fixtures"))]
#[path = "../tests/setup/mod.rs"]
mod tests;
