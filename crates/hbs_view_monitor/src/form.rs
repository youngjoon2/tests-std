//! A rendered submit button captures the exact controls and generation it describes.
use super::*;
use gpui::{AnyElement, EventEmitter};
use hbs_catalog::{DeviceType, Param};
use hbs_schema::{Name, TreeKind, TypeName, UnitTable, ValueType};
use hbs_station::{
    BenchSnapshot,
    monitor::{ManualAt, ManualBinding, ManualKind, ManualRequest, ManualTarget, manual_argument},
};
use hbs_ui::{
    Button, InputError, InputTextStyle, TextInput, TextInputEvent,
    combobox::{ComboBox, ComboBoxCandidate, ComboBoxCandidateError, ComboBoxEvent},
};
mod direct;
mod names;
pub use names::guard_effect;

#[derive(Clone, Debug)]
pub struct ScopeRequest(pub ManualBinding);
impl EventEmitter<ScopeRequest> for MonitorPanel {}

/// A field of the manual form whose value is picked from the names the connection's observation,
/// the bench files and the registry know (FR-UXB-18). The session role of the direct selection
/// is a new name and has no picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonitorPick {
    Role,
    Member,
    /// The direct selection's device of the bench file.
    Device,
    Endpoint,
    Channel,
    /// The direct selection's `type@version`.
    TypeVersion,
    SafePosition,
}

/// What the manual form shows besides its fields (FR-UXB-18).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManualFormFrame {
    /// The role's line: its type, its level readings, its verbs each with its effect class.
    pub summary: Option<SharedString>,
    /// The effect class line before [Manual request], and whether it is drawn as a warning.
    pub effect: Option<(SharedString, bool)>,
    /// Why [Manual request] is off: `Unavailable (reason)`.
    pub unavailable: Option<SharedString>,
    /// The monitor shows a simulation run's values and no bench is connected (FX-SIMMON): the
    /// manual controls ([Read], [Verb], [Manual request], [Enter manual session limit]) are off
    /// and `unavailable` says [`SIMULATION_SESSION`].
    pub simulation: bool,
}

/// Why the manual read and change controls are off while the monitor shows a simulation
/// run's values (FX-SIMMON; S5-OD-10 keeps manual operation in a simulation open). A screen
/// label, not a state word: it is shown as `쓸 수 없음(<label>)`.
pub const SIMULATION_SESSION: hbs_ui::UiPhrase = hbs_ui::UiPhrase::new(
    "no manual operation in a simulation session",
    "시뮬레이션 세션에는 수동 조작이 없음",
);

fn unavailable(lang: hbs_ui::UiLanguage, why: &str) -> SharedString {
    hbs_ui::ui_format!(lang, "Unavailable ({why})", "쓸 수 없음({why})").into()
}

/// The list of a picker: the kit's combo box, and what it was last given.
struct Pick {
    combo: Entity<ComboBox>,
    /// The field's text and the candidates last given for it: a rebuild that finds the same
    /// keeps the list and its highlight.
    offered: Option<(String, Vec<ComboBoxCandidate>)>,
    /// The name a choice put in the field: the change it makes opens no list.
    placed: Option<SharedString>,
}
struct Field {
    title: [SharedString; 2],
    /// The field's text input; for a picker, the input of its combo box.
    edit: Entity<TextInput>,
    pick: Option<Pick>,
    placeholder_language: Option<hbs_ui::UiLanguage>,
    _sub: Subscription,
}
impl Field {
    fn new(
        label: [SharedString; 2],
        look: &Entity<UiAppearance>,
        tab: isize,
        w: &mut Window,
        cx: &mut Context<MonitorPanel>,
    ) -> Self {
        let edit = cx.new(|cx| TextInput::new(look.clone(), InputTextStyle::Ui, tab, w, cx));
        let sub = cx.subscribe_in(
            &edit,
            w,
            |p, _, event: &TextInputEvent, w, cx| match event {
                TextInputEvent::Changed(_) => p.rebuild_form(w, cx),
                TextInputEvent::Rejected(e) => p.input_rejected(*e, cx),
                // The kit's words, in one language: kept as made.
                TextInputEvent::RenderFailed(reason) => {
                    p.message = Some(Said::Once(reason.clone()));
                    cx.notify();
                }
                _ => {}
            },
        );
        Self {
            title: label,
            placeholder_language: None,
            edit,
            pick: None,
            _sub: sub,
        }
    }
    /// A field with a picker: its text is typed, or chosen from the list with the keyboard or
    /// the pointer. A name not in the list can be typed; the form refuses it with its reason.
    fn picker(
        label: [SharedString; 2],
        look: &Entity<UiAppearance>,
        tab: isize,
        which: MonitorPick,
        w: &mut Window,
        cx: &mut Context<MonitorPanel>,
    ) -> Self {
        let combo = cx.new(|cx| ComboBox::new(look.clone(), InputTextStyle::Ui, tab, w, cx));
        let edit = combo.read(cx).input();
        let sub = cx.subscribe_in(&combo, w, move |p, combo, event: &ComboBoxEvent, w, cx| {
            p.pick_event(which, combo, event, w, cx)
        });
        Self {
            title: label,
            placeholder_language: None,
            edit,
            pick: Some(Pick {
                combo,
                offered: None,
                placed: None,
            }),
            _sub: sub,
        }
    }
    fn text<'a>(&self, cx: &'a App) -> &'a str {
        self.edit.read(cx).value()
    }
    fn title(&self, lang: hbs_ui::UiLanguage) -> &SharedString {
        match lang {
            hbs_ui::UiLanguage::English => &self.title[0],
            hbs_ui::UiLanguage::Korean => &self.title[1],
        }
    }
    fn placeholder(&mut self, lang: hbs_ui::UiLanguage, w: &mut Window, cx: &mut App) {
        if self.placeholder_language != Some(lang) {
            let title = self.title(lang).clone();
            // TextInput also emits Rejected to the field subscription.
            if self
                .edit
                .update(cx, |input, cx| input.set_placeholder(title, w, cx))
                .is_ok()
            {
                self.placeholder_language = Some(lang);
            }
        }
    }
    fn element(&self, lang: hbs_ui::UiLanguage, metrics: hbs_ui::metrics::UiMetrics) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .min_w(metrics.scaled_px(FIELD_MIN_WIDTH))
            .max_w(metrics.scaled_px(FIELD_MAX_WIDTH))
            .child(self.title(lang).clone())
            .child(match &self.pick {
                Some(pick) => pick.combo.clone().into_any_element(),
                None => self.edit.clone().into_any_element(),
            })
            .into_any_element()
    }
    fn manual_element(&self, look: &Entity<UiAppearance>, style: hbs_ui::UiStyle) -> AnyElement {
        let title = self.title(style.language).clone();
        let popup = title.clone();
        let look = look.clone();
        div()
            .id(("manual-field", self.edit.entity_id().as_u64()))
            .flex()
            .items_center()
            .gap(gpui::px(style.metrics.space()))
            .min_w(style.metrics.scaled_px(FIELD_MIN_WIDTH))
            .max_w(style.metrics.scaled_px(FIELD_MAX_WIDTH))
            .when(self.pick.is_none(), |field| field.child(title))
            .child(match &self.pick {
                Some(pick) => pick.combo.clone().into_any_element(),
                None => self.edit.clone().into_any_element(),
            })
            .tooltip(move |_, cx| {
                cx.new(|cx| hbs_ui::Tooltip::new(popup.clone(), look.clone(), cx))
                    .into()
            })
            .into_any_element()
    }
    /// Gives the picker the offers that hold the field's text, unless it has them already. A
    /// field without a picker takes nothing.
    fn offer(
        &mut self,
        offers: &[names::Offer],
        cx: &mut App,
    ) -> Result<(), ComboBoxCandidateError> {
        let Some(pick) = &mut self.pick else {
            return Ok(());
        };
        let text = self.edit.read(cx).value().to_owned();
        let list = names::candidates(&text, offers);
        if pick
            .offered
            .as_ref()
            .is_some_and(|(given, old)| *given == text && *old == list)
        {
            return Ok(());
        }
        let taken = pick
            .combo
            .update(cx, |c, cx| c.set_candidates(text.clone(), list.clone(), cx))?;
        pick.offered = taken.then_some((text, list));
        Ok(())
    }
}
pub(super) struct Controls {
    look: Entity<UiAppearance>,
    parameter_tab: isize,
    role: Field,
    member: Field,
    kind: ManualKind,
    parameter_key: Option<(String, String, ManualKind, hbs_schema::Digest)>,
    params: Vec<(Param, Field)>,
    bench_status: Option<SharedString>,
    /// How the bench status reads: the icon beside its words (FR-UXB-10).
    bench_severity: hbs_station::Severity,
    scope_status: Option<SharedString>,
    request: Result<Arc<ManualRequest>, SharedString>,
    summary: Option<SharedString>,
    /// The effect class of the member the form would send, and its words (FR-UXB-18). `None`:
    /// the form names no declared member of the role's type.
    effect: Option<(names::Effect, SharedString)>,
    last: Option<SharedString>,
    direct: Option<direct::Direct>,
    focus: [FocusHandle; 5],
    /// The monitor shows a simulation run's values and no bench is connected (FX-SIMMON).
    simulation: bool,
}
impl Controls {
    pub(super) fn effect_label(&self) -> Option<&SharedString> {
        self.effect.as_ref().map(|(_, label)| label)
    }
    pub fn new(
        look: Entity<UiAppearance>,
        tab: isize,
        w: &mut Window,
        cx: &mut Context<MonitorPanel>,
    ) -> Self {
        let lang = look.read(cx).snapshot().language;
        Self {
            role: Field::picker(
                ["Role".into(), "역할".into()],
                &look,
                tab,
                MonitorPick::Role,
                w,
                cx,
            ),
            member: Field::picker(
                ["Member".into(), "멤버".into()],
                &look,
                tab + 1,
                MonitorPick::Member,
                w,
                cx,
            ),
            look,
            parameter_tab: tab + 8,
            bench_status: None,
            bench_severity: hbs_station::Severity::Info,
            scope_status: None,
            kind: ManualKind::Read,
            parameter_key: None,
            params: Vec::new(),
            request: Err(lang
                .label(
                    "Unavailable (no current connection)",
                    "쓸 수 없음(현재 연결 없음)",
                )
                .into()),
            summary: None,
            effect: None,
            last: None,
            direct: None,
            focus: std::array::from_fn(|i| hbs_ui::focus_handle(tab + 2 + i as isize, cx)),
            simulation: false,
        }
    }
    fn field(&self, which: MonitorPick) -> Option<&Field> {
        match which {
            MonitorPick::Role => Some(&self.role),
            MonitorPick::Member => Some(&self.member),
            _ => self.direct.as_ref().and_then(|d| d.field(which)),
        }
    }
    fn field_mut(&mut self, which: MonitorPick) -> Option<&mut Field> {
        match which {
            MonitorPick::Role => Some(&mut self.role),
            MonitorPick::Member => Some(&mut self.member),
            _ => self.direct.as_mut().and_then(|d| d.field_mut(which)),
        }
    }
}
fn role_type<'a>(
    lang: hbs_ui::UiLanguage,
    report: &hbs_station::BenchObservation,
    role: &str,
    reg: &'a RegistrySnapshot,
) -> Result<&'a DeviceType, String> {
    let value = report
        .evidence
        .iter()
        .find(|e| {
            e.kind == Known::Known(EvidenceKind::RoleType)
                && e.subject.role.as_deref() == Some(role)
        })
        .and_then(|e| e.requested.as_ref())
        .ok_or(lang.label(
            "role type declaration missing from this connection",
            "이 연결에서 역할의 타입 선언을 찾을 수 없음",
        ))?;
    let EvidenceValue::Text(id) = value else {
        return Err(lang
            .label("cannot read the role type", "역할 타입의 값을 읽을 수 없음")
            .into());
    };
    let name =
        TypeName::new(id).ok_or(lang.label("invalid role type name", "역할의 타입 이름 오류"))?;
    match reg.registry.lookup(&name) {
        TypeLookup::Found(t) => Ok(t),
        _ => Err(hbs_ui::ui_format!(
            lang,
            "cannot resolve the role type version · {}",
            "역할 타입의 판을 정할 수 없음 · {}",
            name.as_str()
        )),
    }
}
fn parameters<'a>(
    lang: hbs_ui::UiLanguage,
    kind: ManualKind,
    name: &str,
    ty: &'a DeviceType,
) -> Result<&'a [Param], String> {
    let name = Name::new(name).ok_or(lang.label("member name required", "멤버 이름 필요"))?;
    match kind {
        ManualKind::Read => ty
            .reading(&name)
            .filter(|r| r.class == ReadingClass::Level && r.derived.is_none())
            .map(|r| r.params.as_slice())
            .ok_or_else(|| {
                lang.label(
                    "no level readings available for direct read",
                    "직접 읽을 수 있는 레벨 읽기 없음",
                )
                .into()
            }),
        ManualKind::Invoke => ty
            .verb(&name)
            .map(|v| v.params.as_slice())
            .ok_or_else(|| lang.label("no declared verb", "선언된 동사 없음").into()),
    }
}
fn draft(
    lang: hbs_ui::UiLanguage,
    f: &mut Controls,
    bench: &BenchSnapshot,
    reg: &RegistrySnapshot,
    out: Option<&std::path::Path>,
    w: &mut Window,
    cx: &mut Context<MonitorPanel>,
) -> Result<ManualRequest, String> {
    let obs = bench
        .current_observation()
        .ok_or_else(|| bench.status_in(lang.labels()))?;
    let scope = bench.files.as_ref().and_then(|f| f.manual.as_deref());
    let role = scope
        .map(|s| s.role.clone())
        .unwrap_or_else(|| f.role.text(cx).to_owned());
    let ty = role_type(lang, obs, &role, reg)?;
    let safe = names::safe_word(obs, &role);
    let product = names::product_type(reg, ty);
    let member = f.member.text(cx).to_owned();
    // Each verb with the effect class its type declares for the role (FR-UXB-18).
    f.summary = Some(
        hbs_ui::ui_format!(
            lang,
            "{} · {} · Read {} · Verb {}",
            "{} · {} · 읽기 {} · 동사 {}",
            role,
            ty.id,
            ty.readings
                .iter()
                .filter(|r| r.class == ReadingClass::Level && r.derived.is_none())
                .map(|r| r.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            ty.verbs
                .iter()
                .map(|v| format!(
                    "{} ({})",
                    v.name.as_str(),
                    names::effect_words(
                        lang,
                        names::Effect::of_verb(names::effect(ty, v, safe.as_ref()), product)
                    )
                ))
                .collect::<Vec<_>>()
                .join(", ")
        )
        .into(),
    );
    let declared = parameters(lang, f.kind, &member, ty).inspect_err(|_| {
        f.parameter_key = None;
        f.params.clear();
    })?;
    // What the request would do, before it is sent: a read is `observe` (`hbs_engine.md` 16.11),
    // a verb the class its type declares, `알 수 없음` when that is not known, and beside it the
    // class the guard takes it as when it raises it (FX-UI3).
    let class = match f.kind {
        ManualKind::Read => names::Effect::read(),
        ManualKind::Invoke => names::Effect::of_verb(
            Name::new(&member)
                .and_then(|name| ty.verb(&name))
                .and_then(|verb| names::effect(ty, verb, safe.as_ref())),
            product,
        ),
    };
    f.effect = Some((class, names::effect_label(lang, class).into()));
    let key = (role.clone(), member.clone(), f.kind, reg.content.clone());
    if f.parameter_key.as_ref() != Some(&key) {
        f.params = declared
            .iter()
            .enumerate()
            .map(|(i, param)| {
                let label = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(|lang| {
                    format!(
                        "{} · {}{}",
                        param.name.as_str(),
                        param.value_type.declaration(reg.registry.units()),
                        if param.required {
                            lang.label(" · Required", " · 필수")
                        } else {
                            ""
                        }
                    )
                    .into()
                });
                (
                    param.clone(),
                    Field::new(label, &f.look, f.parameter_tab + i as isize, w, cx),
                )
            })
            .collect();
        f.parameter_key = Some(key);
    }
    let at = match bench.halted_position() {
        Some(p) => p,
        None => ManualAt::Idle {
            output_parent: out
                .and_then(|p| p.to_str())
                .ok_or(lang.label("no record folder", "기록 폴더 없음"))?
                .into(),
        },
    };
    let mut req = ManualRequest {
        session: obs.session,
        revision: obs
            .revision
            .ok_or(lang.label("no observation revision", "관찰 판 없음"))?,
        at,
        target: scope.map_or_else(|| ManualTarget::Role(role), |s| s.target.clone()),
        kind: Known::Known(f.kind),
        member,
        args: vec![],
    };
    bench
        .manual_available(&req)
        .map_err(|e| e.reason_in(crate::schema_language(lang)))?;
    for (param, field) in &f.params {
        let raw = field.text(cx);
        if raw.is_empty() && !param.required {
            continue;
        }
        if raw.is_empty() && param.value_type != ValueType::Text {
            return Err(hbs_ui::ui_format!(
                lang,
                "enter {}",
                "{} 입력 필요",
                param.name.as_str()
            ));
        }
        let typed = hbs_catalog::read_setting_value(
            &TreeKind::Text(raw.to_string()),
            &param.value_type,
            reg.registry.units(),
        )
        .map_err(|e| format!("{} · {}", param.name.as_str(), e.as_str()))?;
        req.args.push((
            param.name.as_str().into(),
            manual_argument(&typed)
                .map_err(|fault| unsendable(lang, param.name.as_str(), |l| fault.message_in(l)))?,
        ));
    }
    Ok(req)
}
/// A value the wire cannot carry: what it is and the codec's fault, both in the window's
/// language. `fault` words the fault in the language it is given: the callers give
/// `hbs_wire::WireError::message_in` (package FU-LANG; its `Display` is English only, and its
/// `Debug` spelling is no words of the screen).
pub(super) fn unsendable(
    lang: hbs_ui::UiLanguage,
    what: &str,
    fault: impl FnOnce(hbs_schema::language::Language) -> String,
) -> String {
    let fault = fault(crate::schema_language(lang));
    hbs_ui::ui_format!(
        lang,
        "{what} · Value cannot be sent ({fault})",
        "{what} · 보낼 수 없는 값({fault})"
    )
}
impl MonitorPanel {
    /// The combo box of a picker of the manual form (FR-UXB-18). `None` before
    /// [`MonitorPanel::bind`], and for a picker of the direct selection while that form is
    /// closed.
    pub fn picker(&self, which: MonitorPick) -> Option<Entity<ComboBox>> {
        self.form
            .as_ref()?
            .field(which)?
            .pick
            .as_ref()
            .map(|p| p.combo.clone())
    }
    /// What the manual form shows besides its fields; `None` before [`MonitorPanel::bind`].
    pub fn manual_form(&self) -> Option<ManualFormFrame> {
        let f = self.form.as_ref()?;
        Some(ManualFormFrame {
            summary: f.summary.clone(),
            effect: f
                .effect
                .as_ref()
                .map(|(class, words)| (words.clone(), names::effect_warns(*class))),
            unavailable: f.request.as_ref().err().cloned(),
            simulation: f.simulation,
        })
    }
    fn input_rejected(&mut self, error: InputError, cx: &mut Context<Self>) {
        self.message = Some(crate::said(|lang| {
            let reason = error.message_in(lang);
            hbs_ui::ui_format!(lang, "Input error · {reason}", "입력 오류 · {reason}")
        }));
        cx.notify();
    }
    fn pick_event(
        &mut self,
        which: MonitorPick,
        combo: &Entity<ComboBox>,
        event: &ComboBoxEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            ComboBoxEvent::Changed(value) => {
                // A new text: the list answers it again, and a chosen name opens no list.
                let placed = self
                    .form
                    .as_mut()
                    .and_then(|f| f.field_mut(which))
                    .and_then(|f| f.pick.as_mut())
                    .is_some_and(|pick| {
                        pick.offered = None;
                        pick.placed.take().is_some_and(|placed| placed == *value)
                    });
                self.rebuild_form(w, cx);
                if placed {
                    combo.update(cx, |c, cx| c.close(cx));
                }
            }
            ComboBoxEvent::Selected { id, .. } => {
                if let Some(pick) = self
                    .form
                    .as_mut()
                    .and_then(|f| f.field_mut(which))
                    .and_then(|f| f.pick.as_mut())
                {
                    pick.placed = Some(id.clone());
                }
                let input = combo.read(cx).input();
                if let Err(error) = input.update(cx, |i, cx| i.set_value(id, w, cx)) {
                    self.input_rejected(error, cx);
                }
            }
            ComboBoxEvent::Rejected(error) => self.input_rejected(*error, cx),
            // The kit's words, in one language: kept as made.
            ComboBoxEvent::RenderFailed(reason) => {
                self.message = Some(Said::Once(reason.clone()));
                cx.notify();
            }
            ComboBoxEvent::Confirmed(_)
            | ComboBoxEvent::Cancelled
            | ComboBoxEvent::OpenChanged(_) => {}
        }
    }
    fn submit(&mut self, req: &Arc<ManualRequest>, cx: &mut Context<Self>) {
        if self.form.as_ref().and_then(|f| f.request.as_ref().ok()) != Some(req) {
            self.message = Some(crate::said(|lang| {
                lang.label(
                    "Manual input or connection revision changed",
                    "수동 요청 입력 또는 연결 판이 바뀜",
                )
                .to_owned()
            }));
            cx.notify();
            return;
        }
        if let Some(s) = &self.station
            && let Err(e) = s.update(cx, |s, cx| {
                s.request_bench(BenchRequest::Manual(Box::new((**req).clone())), cx)
            })
        {
            self.message = Some(Said::Both(hbs_schema::language::LocalizedText::render(
                |language| e.message_in(language),
            )));
            cx.notify();
        }
    }
    pub(super) fn rebuild_form(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let (Some(f), Some(station)) = (&mut self.form, &self.station) else {
            return;
        };
        f.role.placeholder(lang, w, cx);
        f.member.placeholder(lang, w, cx);
        let s = station.read(cx).snapshot();
        let b = &s.bench;
        f.summary = None;
        f.effect = None;
        f.bench_severity = b.status_severity();
        f.bench_status = Some(match &b.error {
            Some(e) => format!(
                "{} · {}",
                b.status_in(lang.labels()),
                e.description_in(crate::schema_language(lang))
            )
            .into(),
            None => b.status_in(lang.labels()).into(),
        });
        f.scope_status = b
            .files
            .as_deref()
            .and_then(|v| v.manual.as_deref())
            .and_then(|s| {
                let ManualTarget::Endpoint {
                    device,
                    endpoint,
                    channel,
                    limits,
                } = &s.target
                else {
                    return None;
                };
                let limit = limits
                    .iter()
                    .map(|l| {
                        let amount = |a: &hbs_station::monitor::ManualArgument| {
                            format!(
                                "{} {}",
                                a.value.get(),
                                a.unit
                                    .as_deref()
                                    .unwrap_or(lang.label("No unit", "단위 없음"))
                            )
                        };
                        hbs_ui::ui_format!(
                            lang,
                            "{} · Min {} · Max {}",
                            "{} · 최소 {} · 최대 {}",
                            l.kind,
                            l.min
                                .as_ref()
                                .map_or_else(|| lang.label("None", "없음").into(), amount),
                            amount(&l.max)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" · ");
                Some(
                    hbs_ui::ui_format!(
                        lang,
                        "Manual session limit · {} ({}) · {device}.{endpoint}.{channel} · {limit}",
                        "수동 세션 한계 · {} ({}) · {device}.{endpoint}.{channel} · {limit}",
                        s.role,
                        s.type_id
                    )
                    .into(),
                )
            });
        let reg = self.registry.as_deref();
        // The values shown are a simulation run's and no bench is connected (FX-SIMMON): there
        // is nothing to read or change by hand, and the controls say why.
        f.simulation = matches!(s.monitor(), hbs_station::monitor::ShownMonitor::Run(_))
            && b.connection.is_none();
        let request = if f.simulation {
            Err(SIMULATION_SESSION.text(lang).to_owned())
        } else {
            reg.ok_or_else(|| {
                lang.label("no type registry", "타입 레지스트리 없음")
                    .to_owned()
            })
            .and_then(|reg| draft(lang, f, b, reg, self.out.as_deref(), w, cx))
        };
        f.request = request.map(Arc::new).map_err(|why| unavailable(lang, &why));
        if f.summary.is_none() {
            f.parameter_key = None;
            f.params.clear();
        }
        f.last = b.last_manual.as_ref().map(|r| {
            hbs_ui::ui_format!(
                lang,
                "Manual record · {} · Event {} · {}{}",
                "수동 기록 · {} · 사건 {} · {}{}",
                r.directory,
                r.number,
                match &r.outcome {
                    Known::Known(v) => hbs_ui::debug_display::manual_outcome_in(lang, v.as_str()),
                    Known::Unrecognized(raw) => format!(
                        "{} {raw}",
                        hbs_schema::language::StatusWord::ValueUnknownToThisVersion
                            .label_with(lang.labels())
                    ),
                },
                r.detail
                    .as_ref()
                    .map_or_else(String::new, |d| match &d.text {
                        Some(t) => format!(" · {} · {t}", d.kind),
                        None => format!(" · {}", d.kind),
                    })
            )
            .into()
        });
        // The pickers' names (FR-UXB-18): the roles the current connection observed, and the
        // members of the type it gives the role, with their effect classes.
        let obs = b.current_observation();
        let role = b
            .files
            .as_ref()
            .and_then(|v| v.manual.as_deref())
            .map(|s| s.role.clone())
            .unwrap_or_else(|| f.role.text(cx).to_owned());
        let roles = obs.map(|o| names::roles(lang, o)).unwrap_or_default();
        let members = obs
            .zip(reg)
            .and_then(|(o, reg)| {
                let ty = role_type(lang, o, &role, reg).ok()?;
                Some(names::members(
                    lang,
                    f.kind,
                    ty,
                    names::safe_word(o, &role).as_ref(),
                    names::product_type(reg, ty),
                ))
            })
            .unwrap_or_default();
        let mut refused = Vec::new();
        for (field, offers) in [(&mut f.role, roles), (&mut f.member, members)] {
            refused.extend(field.offer(&offers, cx).err());
        }
        if let Some(d) = &mut f.direct {
            refused.extend(d.refresh(reg, b, self.tab + 24, &self.look, w, cx));
        }
        if let Some(e) = refused.first() {
            self.message = Some(crate::said(|lang| {
                hbs_ui::ui_format!(
                    lang,
                    "List of names not shown · Candidate {} · {}",
                    "이름 목록을 보일 수 없음 · 후보 {} · {}",
                    e.index,
                    e.kind.message_in(lang)
                )
            }));
        }
        cx.notify();
    }
    /// Entry for the shell's monitor header menu. The simulation reason is shared with Send.
    pub fn manual_limit_menu(&self, _cx: &gpui::App) -> Option<hbs_ui::menu::MenuEntry> {
        let form = self.form.as_ref()?;
        let label = hbs_ui::UiPhrase::new("Enter manual session limit", "수동 세션 한계 입력");
        let entry =
            hbs_ui::menu::MenuEntry::new(label.korean).with_english(Some(label.english.into()));
        if form.simulation {
            let [english, korean] = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
                .map(|lang| unavailable(lang, SIMULATION_SESSION.text(lang)));
            entry.disabled_in(english, korean).ok()
        } else {
            Some(entry)
        }
    }

    pub fn toggle_manual_limit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = &mut self.form else { return };
        if form.simulation {
            return;
        }
        if form.direct.take().is_none() {
            form.direct = Some(direct::Direct::new(&self.look, self.tab + 16, window, cx));
        }
        self.rebuild_form(window, cx);
    }

    pub(super) fn controls(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let lang = self.look.read(cx).snapshot().language;
        let f = self.form.as_ref()?;
        // In a simulation session every manual control is off with the one reason (FX-SIMMON):
        // drawn inert, its tooltip the reason, and a press does nothing.
        let off = f
            .simulation
            .then(|| f.request.as_ref().err().cloned())
            .flatten();
        let style = self.look.read(cx).snapshot();
        let mut toolbar = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(gpui::px(style.metrics.space()));
        let mut modes = style.segment_group();
        for (i, (key, title, kind)) in [
            ("monitor-read", lang.label("Read", "읽기"), ManualKind::Read),
            (
                "monitor-verb",
                lang.label("Verb", "동사"),
                ManualKind::Invoke,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let view = cx.weak_entity();
            modes = modes.child(
                Button::new(key, title, &f.focus[i], self.look.clone())
                    .kind(hbs_ui::ButtonKind::Segment)
                    .selected(f.kind == kind)
                    .disabled(f.simulation)
                    .unavailable(off.clone())
                    .on_activate(move |w, cx| {
                        let _ = view.update(cx, |p, cx| {
                            if let Some(f) = &mut p.form {
                                f.kind = kind;
                                f.parameter_key = None;
                                f.params.clear();
                            }
                            p.rebuild_form(w, cx);
                        });
                    }),
            );
        }
        if !f.simulation {
            toolbar = toolbar.child(modes);
        }
        // Before [Manual request]: the effect class of what it would send, a warning when it
        // puts power on, cannot be undone or checked, or is not known (FR-UXB-18). The guard and
        // the confirmations of the request are unchanged.
        if let Some((class, words)) = &f.effect {
            let (icon, tone) = if names::effect_warns(*class) {
                (hbs_ui::icons::Icon::Warning, hbs_ui::StatusTone::Warning)
            } else {
                (hbs_ui::icons::Icon::Info, hbs_ui::StatusTone::Info)
            };
            toolbar = toolbar.children(
                hbs_ui::StatusLabel::new(words.clone(), icon, tone, self.look.clone())
                    .ok()
                    .map(IntoElement::into_any_element),
            );
        }
        let view = cx.weak_entity();
        let req = f.request.clone().ok();
        toolbar = toolbar.child(
            Button::new(
                "manual-send",
                lang.label("Send", "보내기"),
                &f.focus[2],
                self.look.clone(),
            )
            .disabled(req.is_none())
            .unavailable(off.clone())
            .on_activate(move |_, cx| {
                if let Some(req) = &req {
                    let _ = view.update(cx, |p, cx| {
                        p.submit(req, cx);
                    });
                }
            }),
        );
        let mut fields = div()
            .items_center()
            .gap(gpui::px(style.metrics.space()))
            .flex()
            .flex_wrap()
            .child(f.role.manual_element(&self.look, style))
            .child(f.member.manual_element(&self.look, style));
        for (_, field) in &f.params {
            fields = fields.child(field.manual_element(&self.look, style));
        }
        // The lines under the table start at the table's text column: the header's 10 DIP and
        // a cell's inset, as in the mock the manual row and the cells share the 10 px column
        // (package FU3-UI, owner check 3: `Manual` stood 3 to 4 px left of the table's words).
        let column = style.metrics.start_line() + gpui::px(style.metrics.space());
        let mut body = div()
            .px(column)
            .flex()
            .flex_col()
            // The bench state is a status: icon and words (ux.md 3, FR-UXB-10).
            .children(
                f.bench_status
                    .clone()
                    .filter(|_| !f.simulation)
                    .and_then(|text| {
                        let (icon, tone) = match f.bench_severity {
                            hbs_station::Severity::Info => {
                                (hbs_ui::icons::Icon::Info, hbs_ui::StatusTone::Info)
                            }
                            hbs_station::Severity::Success => {
                                (hbs_ui::icons::Icon::Success, hbs_ui::StatusTone::Success)
                            }
                            hbs_station::Severity::Warning => {
                                (hbs_ui::icons::Icon::Warning, hbs_ui::StatusTone::Warning)
                            }
                            hbs_station::Severity::Error => {
                                (hbs_ui::icons::Icon::Error, hbs_ui::StatusTone::Error)
                            }
                        };
                        hbs_ui::StatusLabel::new(text, icon, tone, self.look.clone())
                            .ok()
                            .map(IntoElement::into_any_element)
                    }),
            )
            .children(f.scope_status.clone())
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap(gpui::px(style.metrics.space()))
                    .child(hbs_ui::painted_text(lang.label("Manual", "수동 조작")))
                    .child(fields)
                    .child(toolbar),
            )
            .children(f.summary.clone().map(hbs_ui::painted_text))
            .children(f.request.as_ref().err().cloned().map(|t| {
                div()
                    .text_size(gpui::px(style.metrics.secondary_size()))
                    .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                    .child(hbs_ui::painted_text(t))
            }))
            .children(f.last.clone());
        if let Some(d) = &f.direct {
            body = body.child(d.element(&self.look, &f.focus[4], cx));
        }
        Some(body.into_any_element())
    }
}

/// The narrowest and widest field of the manual form at the default UI size: field widths, not
/// spacing steps.
const FIELD_MIN_WIDTH: f32 = 100.;
const FIELD_MAX_WIDTH: f32 = 240.;

#[cfg(test)]
#[path = "../tests/form/controls.rs"]
mod tests;

#[cfg(test)]
#[path = "../tests/form/pickers.rs"]
mod picker_tests;
