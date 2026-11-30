use super::*;
use hbs_schema::{Quantity, TypeId, Value};
use hbs_station::monitor::{ManualArgument, ManualLimit};

pub(super) struct Direct {
    device: Field,
    endpoint: Field,
    channel: Field,
    role: Field,
    type_id: Field,
    safe: Field,
    type_key: Option<(TypeId, hbs_schema::Digest)>,
    limits: Vec<(Name, Field, Field)>,
    selected: Result<Arc<ManualBinding>, SharedString>,
}
impl Direct {
    pub fn new(
        look: &Entity<UiAppearance>,
        tab: isize,
        w: &mut Window,
        cx: &mut Context<MonitorPanel>,
    ) -> Self {
        let lang = look.read(cx).snapshot().language;
        // Every field but the session role, a new name, picks from the names the bench files,
        // an opened bench and the registry give (FR-UXB-18).
        let mut field =
            |en: &'static str, ko: &'static str, i, which: Option<MonitorPick>| match which {
                Some(which) => Field::picker([en.into(), ko.into()], look, tab + i, which, w, cx),
                None => Field::new([en.into(), ko.into()], look, tab + i, w, cx),
            };
        Self {
            device: field(
                "Device in bench file",
                "벤치 파일의 장비",
                0,
                Some(MonitorPick::Device),
            ),
            endpoint: field("Endpoint", "끝점", 1, Some(MonitorPick::Endpoint)),
            channel: field("Channel", "채널", 2, Some(MonitorPick::Channel)),
            role: field("Session role", "세션 역할", 3, None),
            type_id: field("Type@version", "타입@판", 4, Some(MonitorPick::TypeVersion)),
            safe: field(
                "Safe position",
                "안전 위치",
                5,
                Some(MonitorPick::SafePosition),
            ),
            type_key: None,
            limits: vec![],
            selected: Err(lang
                .label("Direct selection requires input", "직접 선택 입력 필요")
                .into()),
        }
    }
    pub fn field(&self, which: MonitorPick) -> Option<&Field> {
        match which {
            MonitorPick::Device => Some(&self.device),
            MonitorPick::Endpoint => Some(&self.endpoint),
            MonitorPick::Channel => Some(&self.channel),
            MonitorPick::TypeVersion => Some(&self.type_id),
            MonitorPick::SafePosition => Some(&self.safe),
            MonitorPick::Role | MonitorPick::Member => None,
        }
    }
    pub fn field_mut(&mut self, which: MonitorPick) -> Option<&mut Field> {
        match which {
            MonitorPick::Device => Some(&mut self.device),
            MonitorPick::Endpoint => Some(&mut self.endpoint),
            MonitorPick::Channel => Some(&mut self.channel),
            MonitorPick::TypeVersion => Some(&mut self.type_id),
            MonitorPick::SafePosition => Some(&mut self.safe),
            MonitorPick::Role | MonitorPick::Member => None,
        }
    }
    /// Rebuilds the selection from the fields, and gives the pickers their names. Answers the
    /// candidate lists the kit refused.
    pub fn refresh(
        &mut self,
        reg: Option<&RegistrySnapshot>,
        b: &BenchSnapshot,
        tab: isize,
        look: &Entity<UiAppearance>,
        w: &mut Window,
        cx: &mut Context<MonitorPanel>,
    ) -> Vec<ComboBoxCandidateError> {
        let lang = look.read(cx).snapshot().language;
        let device = self.device.text(cx).to_owned();
        let endpoint = self.endpoint.text(cx).to_owned();
        let type_text = self.type_id.text(cx).to_owned();
        let mut refused = Vec::new();
        for (field, offers) in [
            (&mut self.device, names::devices(lang, b)),
            (&mut self.endpoint, names::endpoints(lang, b, &device)),
            (
                &mut self.channel,
                names::channels(lang, b, &device, &endpoint),
            ),
            (&mut self.type_id, reg.map(names::types).unwrap_or_default()),
            (
                &mut self.safe,
                reg.map(|r| names::safe_positions(lang, r, &type_text))
                    .unwrap_or_default(),
            ),
        ] {
            refused.extend(field.offer(&offers, cx).err());
        }
        let result: Result<Arc<ManualBinding>, String> = (|| {
            if b.connection.is_some() {
                return Err(lang
                    .label(
                        "close the current connection before opening a new manual session",
                        "기존 연결을 닫은 뒤 새 수동 세션을 열 수 있음",
                    )
                    .into());
            }
            let reg = reg.ok_or(lang.label("no type registry", "타입 레지스트리 없음"))?;
            let id = TypeId::parse(self.type_id.text(cx))
                .ok_or(lang.label("versioned device type required", "판이 있는 장비 타입 필요"))?;
            let ty = reg
                .registry
                .type_by_id(&id)
                .ok_or(lang.label("unregistered type version", "등록되지 않은 타입 판"))?;
            let key = (id, reg.content.clone());
            if self.type_key.as_ref() != Some(&key) {
                self.limits = ty
                    .limit_kinds
                    .iter()
                    .enumerate()
                    .map(|(i, n)| {
                        let base = tab + 2 * i as isize;
                        (
                            n.clone(),
                            Field::new(
                                [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(
                                    |language| {
                                        hbs_ui::ui_format!(
                                            language,
                                            "{} minimum (optional)",
                                            "{} 최소 (선택)",
                                            n.as_str()
                                        )
                                        .into()
                                    },
                                ),
                                look,
                                base,
                                w,
                                cx,
                            ),
                            Field::new(
                                [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(
                                    |language| {
                                        hbs_ui::ui_format!(
                                            language,
                                            "{} maximum",
                                            "{} 최대",
                                            n.as_str()
                                        )
                                        .into()
                                    },
                                ),
                                look,
                                base + 1,
                                w,
                                cx,
                            ),
                        )
                    })
                    .collect();
                self.type_key = Some(key);
            }
            let need = |f: &Field| {
                let s = f.text(cx);
                if s.trim().is_empty() {
                    Err(hbs_ui::ui_format!(
                        lang,
                        "enter {}",
                        "{} 입력 필요",
                        f.title(lang)
                    ))
                } else {
                    Ok(s.to_owned())
                }
            };
            let limits = self
                .limits
                .iter()
                .map(|(n, min, max)| {
                    Ok(ManualLimit {
                        kind: n.as_str().into(),
                        max: amount(lang, &need(max)?, reg.registry.units())?,
                        min: if min.text(cx).is_empty() {
                            None
                        } else {
                            Some(amount(lang, min.text(cx), reg.registry.units())?)
                        },
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            if limits.is_empty() {
                return Err(lang
                    .label(
                        "no manual session limit declared by the type",
                        "타입에서 선언한 수동 세션 한계 없음",
                    )
                    .into());
            }
            let role = need(&self.role)?;
            if Name::new(&role).is_none() {
                return Err(lang.label("invalid role name", "역할 이름 오류").into());
            }
            Ok(Arc::new(ManualBinding {
                role,
                type_id: ty.id.to_string(),
                safe_position: (!self.safe.text(cx).is_empty()).then(|| self.safe.text(cx).into()),
                target: ManualTarget::Endpoint {
                    device: need(&self.device)?,
                    endpoint: need(&self.endpoint)?,
                    channel: need(&self.channel)?,
                    limits,
                },
            }))
        })();
        self.selected = result.map_err(Into::into);
        refused
    }
    pub fn element(
        &self,
        look: &Entity<UiAppearance>,
        focus: &FocusHandle,
        cx: &mut Context<MonitorPanel>,
    ) -> AnyElement {
        let lang = look.read(cx).snapshot().language;
        let mut fields = div().flex().flex_wrap();
        for field in [
            &self.device,
            &self.endpoint,
            &self.channel,
            &self.role,
            &self.type_id,
            &self.safe,
        ] {
            fields = fields.child(field.element(lang, look.read(cx).snapshot().metrics));
        }
        for (_, min, max) in &self.limits {
            fields = fields
                .child(min.element(lang, look.read(cx).snapshot().metrics))
                .child(max.element(lang, look.read(cx).snapshot().metrics));
        }
        let choice = self.selected.as_ref().ok().cloned();
        let view = cx.weak_entity();
        div()
            .flex()
            .flex_col()
            .child(fields)
            .children(self.selected.as_ref().err().cloned())
            .child(
                Button::new(
                    "scope-preflight",
                    lang.label(
                        "Preflight and connect direct selection",
                        "직접 선택 사전 점검·연결",
                    ),
                    focus,
                    look.clone(),
                )
                .disabled(choice.is_none())
                .on_activate(move |_, cx| {
                    if let Some(choice) = &choice {
                        let _ = view.update(cx, |v, cx| {
                            if v.form
                                .as_ref()
                                .and_then(|f| f.direct.as_ref())
                                .and_then(|d| d.selected.as_ref().ok())
                                .is_some_and(|current| current == choice)
                            {
                                cx.emit(ScopeRequest((**choice).clone()));
                            }
                        });
                    }
                }),
            )
            .into_any_element()
    }
}
fn amount(
    lang: hbs_ui::UiLanguage,
    text: &str,
    units: &UnitTable,
) -> Result<ManualArgument, String> {
    let value = Quantity::parse(text, units).map_err(|e| {
        let cause = e.message_in(crate::schema_language(lang));
        hbs_ui::ui_format!(
            lang,
            "Limit quantity {text} · {cause}",
            "한계 수량 {text} · {cause}"
        )
    })?;
    manual_argument(&Value::Quantity(value)).map_err(|fault| {
        let what = hbs_ui::ui_format!(lang, "Limit quantity {text}", "한계 수량 {text}");
        super::unsendable(lang, &what, |l| fault.message_in(l))
    })
}
