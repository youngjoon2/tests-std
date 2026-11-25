//! A rendered submit button captures the exact controls and generation it describes.
use super::*;
use gpui::{AnyElement, EventEmitter};
use hbs_catalog::{DeviceType, Param};
use hbs_schema::{Name, TreeKind, TypeName, UnitTable, ValueType};
use hbs_station::{
    BenchSnapshot,
    monitor::{ManualAt, ManualBinding, ManualKind, ManualRequest, ManualTarget, manual_argument},
};
use hbs_ui::{Button, InputTextStyle, TextInput, TextInputEvent};
mod direct;

#[derive(Clone, Debug)]
pub struct ScopeRequest(pub ManualBinding);
impl EventEmitter<ScopeRequest> for MonitorPanel {}
struct Field {
    title: [SharedString; 2],
    edit: Entity<TextInput>,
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
        let edit = cx.new(|cx| TextInput::new(look.clone(), InputTextStyle::Content, tab, w, cx));
        let sub = cx.subscribe_in(
            &edit,
            w,
            |p, _, event: &TextInputEvent, w, cx| match event {
                TextInputEvent::Changed(_) => p.rebuild_form(w, cx),
                TextInputEvent::Rejected(e) => {
                    let lang = p.look.read(cx).snapshot().language;
                    let e = e.message_in(lang);
                    p.message = Some(
                        hbs_ui::ui_format!(lang, "Input error · {e}", "입력 오류 · {e}").into(),
                    );
                    cx.notify();
                }
                TextInputEvent::RenderFailed(reason) => {
                    p.message = Some(reason.clone());
                    cx.notify();
                }
                _ => {}
            },
        );
        Self {
            title: label,
            edit,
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
    fn element(&self, lang: hbs_ui::UiLanguage) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .min_w(gpui::px(100.))
            .max_w(gpui::px(240.))
            .child(self.title(lang).clone())
            .child(self.edit.clone())
            .into_any_element()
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
    last: Option<SharedString>,
    direct: Option<direct::Direct>,
    focus: [FocusHandle; 5],
}
impl Controls {
    pub fn new(
        look: Entity<UiAppearance>,
        tab: isize,
        w: &mut Window,
        cx: &mut Context<MonitorPanel>,
    ) -> Self {
        let lang = look.read(cx).snapshot().language;
        Self {
            role: Field::new(["Role".into(), "역할".into()], &look, tab, w, cx),
            member: Field::new(["Member".into(), "멤버".into()], &look, tab + 1, w, cx),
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
            last: None,
            direct: None,
            focus: std::array::from_fn(|i| hbs_ui::focus_handle(tab + 2 + i as isize, cx)),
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
            "Role type declaration missing from this connection",
            "이 연결에서 역할의 타입 선언을 찾을 수 없음",
        ))?;
    let EvidenceValue::Text(id) = value else {
        return Err(lang
            .label("Cannot read the role type", "역할 타입의 값을 읽을 수 없음")
            .into());
    };
    let name =
        TypeName::new(id).ok_or(lang.label("Invalid role type name", "역할의 타입 이름 오류"))?;
    match reg.registry.lookup(&name) {
        TypeLookup::Found(t) => Ok(t),
        _ => Err(hbs_ui::ui_format!(
            lang,
            "Cannot resolve the role type version · {}",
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
    let name = Name::new(name).ok_or(lang.label("Member name required", "멤버 이름 필요"))?;
    match kind {
        ManualKind::Read => ty
            .reading(&name)
            .filter(|r| r.class == ReadingClass::Level && r.derived.is_none())
            .map(|r| r.params.as_slice())
            .ok_or_else(|| {
                lang.label(
                    "No level readings available for direct read",
                    "직접 읽을 수 있는 레벨 읽기 없음",
                )
                .into()
            }),
        ManualKind::Invoke => ty
            .verb(&name)
            .map(|v| v.params.as_slice())
            .ok_or_else(|| lang.label("No declared verb", "선언된 동사 없음").into()),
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
    let member = f.member.text(cx).to_owned();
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
                .map(|v| v.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )
        .into(),
    );
    let declared = parameters(lang, f.kind, &member, ty).inspect_err(|_| {
        f.parameter_key = None;
        f.params.clear();
    })?;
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
                .ok_or(lang.label("No record folder", "기록 폴더 없음"))?
                .into(),
        },
    };
    let mut req = ManualRequest {
        session: obs.session,
        revision: obs
            .revision
            .ok_or(lang.label("No observation revision", "관찰 판 없음"))?,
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
                "Enter {}",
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
                .map_err(|fault| unsendable(lang, param.name.as_str(), &fault))?,
        ));
    }
    Ok(req)
}
/// A value the wire cannot carry (`hbs_wire`'s `WireError`, whose own `Display` is English
/// only): what it is, in the window's language, and the codec's fault as its spelling.
pub(super) fn unsendable(
    lang: hbs_ui::UiLanguage,
    what: &str,
    fault: &impl std::fmt::Debug,
) -> String {
    hbs_ui::ui_format!(
        lang,
        "{what} · Value cannot be sent ({fault:?})",
        "{what} · 보낼 수 없는 값({fault:?})"
    )
}
impl MonitorPanel {
    fn submit(&mut self, req: &Arc<ManualRequest>, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        if self.form.as_ref().and_then(|f| f.request.as_ref().ok()) != Some(req) {
            self.message = Some(
                lang.label(
                    "Manual input or connection revision changed",
                    "수동 요청 입력 또는 연결 판이 바뀜",
                )
                .into(),
            );
            cx.notify();
            return;
        }
        if let Some(s) = &self.station
            && let Err(e) = s.update(cx, |s, cx| {
                s.request_bench(BenchRequest::Manual(Box::new((**req).clone())), cx)
            })
        {
            self.message = Some(e.message_in(crate::schema_language(lang)).into());
            cx.notify();
        }
    }
    pub(super) fn rebuild_form(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let (Some(f), Some(station)) = (&mut self.form, &self.station) else {
            return;
        };
        let s = station.read(cx).snapshot();
        let b = &s.bench;
        f.summary = None;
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
        let request = reg
            .ok_or_else(|| {
                lang.label("No type registry", "타입 레지스트리 없음")
                    .to_owned()
            })
            .and_then(|reg| draft(lang, f, b, reg, self.out.as_deref(), w, cx));
        f.request = request.map(Arc::new).map_err(|why| {
            hbs_ui::ui_format!(lang, "Unavailable ({why})", "쓸 수 없음({why})").into()
        });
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
        if let Some(d) = &mut f.direct {
            d.refresh(reg, b, self.tab + 24, &self.look, w, cx);
        }
        cx.notify();
    }
    pub(super) fn controls(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let lang = self.look.read(cx).snapshot().language;
        let f = self.form.as_ref()?;
        let mut toolbar = div().flex().flex_wrap();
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
            toolbar = toolbar.child(
                Button::new(key, title, &f.focus[i], self.look.clone())
                    .selected(f.kind == kind)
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
        let view = cx.weak_entity();
        let req = f.request.clone().ok();
        toolbar = toolbar.child(
            Button::new(
                "manual-send",
                lang.label("Manual request", "수동 요청"),
                &f.focus[2],
                self.look.clone(),
            )
            .disabled(req.is_none())
            .on_activate(move |_, cx| {
                if let Some(req) = &req {
                    let _ = view.update(cx, |p, cx| {
                        p.submit(req, cx);
                    });
                }
            }),
        );
        let view = cx.weak_entity();
        toolbar = toolbar.child(
            // The button names the operation, opening the form of a manual session limit; the
            // fixed word `수동 세션 한계` names the limit's source in the fields (ux.md 3).
            Button::new(
                "manual-direct",
                lang.label("Enter manual session limit", "수동 세션 한계 입력"),
                &f.focus[3],
                self.look.clone(),
            )
            .selected(f.direct.is_some())
            .on_activate(move |w, cx| {
                let _ = view.update(cx, |p, cx| {
                    if let Some(f) = &mut p.form
                        && f.direct.take().is_none()
                    {
                        f.direct = Some(direct::Direct::new(&p.look, p.tab + 16, w, cx));
                    }
                    p.rebuild_form(w, cx);
                });
            }),
        );
        let mut fields = div()
            .flex()
            .flex_wrap()
            .child(f.role.element(lang))
            .child(f.member.element(lang));
        for (_, field) in &f.params {
            fields = fields.child(field.element(lang));
        }
        let mut body = div()
            .flex()
            .flex_col()
            // The bench state is a status: icon and words (ux.md 3, FR-UXB-10).
            .children(f.bench_status.clone().and_then(|text| {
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
            }))
            .children(f.scope_status.clone())
            .child(toolbar)
            .child(fields)
            .children(f.summary.clone())
            .children(f.request.as_ref().err().cloned())
            .children(f.last.clone());
        if let Some(d) = &f.direct {
            body = body.child(d.element(&self.look, &f.focus[4], cx));
        }
        Some(body.into_any_element())
    }
}

#[cfg(test)]
#[path = "../tests/form/controls.rs"]
mod tests;
