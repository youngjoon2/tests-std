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
        let mut field = |name: &'static str, i| Field::new(name, look, tab + i, w, cx);
        Self {
            device: field("벤치 파일의 장비", 0),
            endpoint: field("끝점", 1),
            channel: field("채널", 2),
            role: field("세션 역할", 3),
            type_id: field("타입@판", 4),
            safe: field("안전 위치", 5),
            type_key: None,
            limits: vec![],
            selected: Err("직접 선택 입력 필요".into()),
        }
    }
    pub fn refresh(
        &mut self,
        reg: Option<&RegistrySnapshot>,
        b: &BenchSnapshot,
        tab: isize,
        look: &Entity<UiAppearance>,
        w: &mut Window,
        cx: &mut Context<MonitorPanel>,
    ) {
        let result: Result<Arc<ManualBinding>, String> = (|| {
            if b.connection.is_some() {
                return Err("기존 연결을 닫은 뒤 새 수동 세션을 열 수 있음".into());
            }
            let reg = reg.ok_or("타입 레지스트리 없음")?;
            let id = TypeId::parse(self.type_id.text(cx)).ok_or("판이 있는 장비 타입 필요")?;
            let ty = reg
                .registry
                .type_by_id(&id)
                .ok_or("등록되지 않은 타입 판")?;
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
                            Field::new(format!("{} 최소 (선택)", n.as_str()), look, base, w, cx),
                            Field::new(format!("{} 최대", n.as_str()), look, base + 1, w, cx),
                        )
                    })
                    .collect();
                self.type_key = Some(key);
            }
            let need = |f: &Field| {
                let s = f.text(cx);
                if s.trim().is_empty() {
                    Err(format!("{} 입력 필요", f.title))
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
                        max: amount(&need(max)?, reg.registry.units())?,
                        min: if min.text(cx).is_empty() {
                            None
                        } else {
                            Some(amount(min.text(cx), reg.registry.units())?)
                        },
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            if limits.is_empty() {
                return Err("타입에서 선언한 수동 세션 한계 없음".into());
            }
            let role = need(&self.role)?;
            if Name::new(&role).is_none() {
                return Err("역할 이름 오류".into());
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
    }
    pub fn element(
        &self,
        look: &Entity<UiAppearance>,
        focus: &FocusHandle,
        cx: &mut Context<MonitorPanel>,
    ) -> AnyElement {
        let mut fields = div().flex().flex_wrap();
        for field in [
            &self.device,
            &self.endpoint,
            &self.channel,
            &self.role,
            &self.type_id,
            &self.safe,
        ] {
            fields = fields.child(field.element());
        }
        for (_, min, max) in &self.limits {
            fields = fields.child(min.element()).child(max.element());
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
                    "직접 선택 사전 점검·연결",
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
fn amount(text: &str, units: &UnitTable) -> Result<ManualArgument, String> {
    let value = Quantity::parse(text, units).map_err(|e| format!("한계 수량 {text} · {e:?}"))?;
    manual_argument(&Value::Quantity(value)).map_err(|e| format!("한계 수량 {text} · {e:?}"))
}
