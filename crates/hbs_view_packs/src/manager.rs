use super::*;
use gpui::{AnyElement, EventEmitter};
use hbs_station::{SessionState, StationEvent};
pub(super) struct Controls {
    pub(super) folder: Entity<TextInput>,
    interpreter: Entity<TextInput>,
    id: Entity<TextInput>,
    focus: [FocusHandle; 6],
    _subscriptions: Vec<Subscription>,
}
impl Controls {
    pub fn new(
        look: &Entity<UiAppearance>,
        tab: isize,
        w: &mut Window,
        cx: &mut Context<PacksPanel>,
    ) -> Self {
        let mut input =
            |i| cx.new(|cx| TextInput::new(look.clone(), InputTextStyle::Content, tab + i, w, cx));
        let folder = input(0);
        let interpreter = input(1);
        let id = input(2);
        let mut subs = Vec::new();
        for edit in [&folder, &interpreter] {
            subs.push(cx.subscribe_in(edit, w, |p, _, e: &TextInputEvent, w, cx| {
                if matches!(e, TextInputEvent::Changed(_)) {
                    p.after_reload = None;
                    p.invalidate(cx);
                    if let Some(c) = &p.controls
                        && !c.id.read(cx).value().is_empty()
                        && let Err(e) = c.id.update(cx, |f, cx| f.set_value("", w, cx))
                    {
                        p.message = Some(e.to_string().into());
                        cx.notify();
                    }
                }
            }));
        }
        subs.push(cx.subscribe(&id, |p, _, e: &TextInputEvent, cx| {
            if matches!(e, TextInputEvent::Changed(_)) {
                p.confirmation = None;
                cx.notify()
            }
        }));
        Self {
            folder,
            interpreter,
            id,
            focus: std::array::from_fn(|i| hbs_ui::focus_handle(tab + 3 + i as isize, cx)),
            _subscriptions: subs,
        }
    }
}
fn reported_state(raw: &str) -> String {
    for s in [
        PackState::Product,
        PackState::ProductUnverified,
        PackState::Development,
        PackState::Changed,
        PackState::NotEnabled,
        PackState::Enabled,
    ] {
        if s.as_str() == raw {
            return state(s).into();
        }
    }
    format!("이 버전이 모르는 값 {raw}")
}
const OPS: [(Op, &str, &str); 5] = [
    (Op::Inspect, "pack-inspect", "폴더 검사"),
    (Op::Install, "pack-install", "이 판 설치"),
    (Op::Enable, "pack-enable", "허용"),
    (Op::Disable, "pack-disable", "허용 해제"),
    (Op::Develop, "pack-develop", "개발 중으로 지정"),
];
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackConfirmation {
    serial: u64,
    revision: u64,
    action: PackAction,
    pub title: SharedString,
    pub text: SharedString,
}
impl PackConfirmation {
    pub fn id(&self) -> SharedString {
        format!("hbstudio.pack.{}", self.serial).into()
    }
}
impl EventEmitter<PackConfirmation> for PacksPanel {}
impl PacksPanel {
    pub(super) fn invalidate(&mut self, cx: &mut Context<Self>) {
        self.revision = self.revision.wrapping_add(1);
        self.pending_read = None;
        self.confirmation = None;
        self.report = None;
        self.detail.borrow_mut().clone_from(&Arc::from([]));
        self.details.update(cx, |l, cx| l.set_count(0, cx));
        self.message = None;
        cx.notify();
    }
    fn action(&self, op: Op, cx: &App) -> Result<PackAction, String> {
        if self.busy {
            return Err("요청 응답 대기 중".into());
        }
        let c = self.controls.as_ref().ok_or("팩 관리자 초기화 필요")?;
        let path = c.folder.read(cx).value();
        if !Path::new(path).is_absolute() {
            return Err("팩 폴더의 절대 경로 필요".into());
        }
        let interp = c.interpreter.read(cx).value();
        let id = c.id.read(cx).value();
        let mut a = PackAction {
            operation: Known::Known(op),
            folder: path.into(),
            project: self
                .project
                .as_deref()
                .and_then(Path::to_str)
                .map(str::to_owned),
            interpreter: (!interp.is_empty()).then(|| interp.to_owned()),
            expected: None,
            confirmation: None,
        };
        if op != Op::Inspect {
            let r = self
                .report
                .as_ref()
                .filter(|r| r.folder == path)
                .ok_or("선택한 폴더의 검사 결과 필요")?;
            if op != Op::Disable
                && let Some(reason) = &r.conflict
            {
                return Err(reason.clone());
            }
            if matches!(op, Op::Enable | Op::Disable | Op::Develop)
                && !matches!(r.place.as_str(), "user" | "project")
            {
                return Err("사용자 또는 프로젝트 팩 자리 필요".into());
            }
            if op == Op::Install && r.place == "user" {
                return Err("이미 설치된 사용자 팩 판".into());
            }
            if op == Op::Develop && r.place != "project" {
                return Err("현재 프로젝트의 팩만 개발 중으로 지정할 수 있음".into());
            }
            if matches!(op, Op::Enable | Op::Develop) {
                if id != r.pin.id {
                    return Err("표시한 팩 id 입력 필요".into());
                }
                if r.needs_interpreter != a.interpreter.is_some() {
                    return Err("인터프리터 선언과 명시한 경로가 일치해야 함".into());
                }
                a.confirmation = Some(id.into());
            }
            a.expected = Some(r.pin.clone());
        }
        Ok(a)
    }
    pub fn answer_prompt(&mut self, id: &str, choice: usize, cx: &mut Context<Self>) -> bool {
        let Some(c) = self.confirmation.clone().filter(|c| c.id().as_ref() == id) else {
            return false;
        };
        self.resolve_confirmation(&c, choice == 1, cx);
        true
    }
    pub fn resolve_confirmation(
        &mut self,
        c: &PackConfirmation,
        approve: bool,
        cx: &mut Context<Self>,
    ) {
        if self.confirmation.as_ref() != Some(c) {
            return;
        }
        self.confirmation = None;
        if approve
            && self.revision == c.revision
            && let Known::Known(op) = c.action.operation
            && self.action(op, cx).ok().as_ref() == Some(&c.action)
        {
            self.dispatch(c.action.clone(), cx);
        }
        cx.notify();
    }
    pub(super) fn request(&mut self, op: Op, cx: &mut Context<Self>) {
        let action = match self.action(op, cx) {
            Ok(a) => a,
            Err(e) => {
                self.message = Some(e.into());
                cx.notify();
                return;
            }
        };
        if op == Op::Inspect {
            self.dispatch(action, cx);
            return;
        }
        let Some(pin) = &action.expected else {
            return;
        };
        let Some((_, _, title)) = OPS.iter().find(|(candidate, _, _)| *candidate == op) else {
            return;
        };
        let Some(report) = &self.report else {
            return;
        };
        let mut details = vec![
            format!("{} {} · {}", pin.id, pin.version, pin.digest),
            action.folder.clone(),
            format!("라이선스 · {}", report.license),
        ];
        if report.argv.is_empty() {
            details.push("코드 없음".into());
        }
        details.extend(report.argv.iter().map(|v| format!("실행 argv · {v:?}")));
        if let Some(v) = &action.interpreter {
            details.push(format!("인터프리터 · {v}"));
        }
        details.extend(report.transports.iter().map(|v| format!("통신 수단 · {v}")));
        details.extend(report.verification.iter().cloned());
        details.extend(
            report
                .digest_exclusions
                .iter()
                .map(|v| format!("해시 범위 밖 · {v}")),
        );
        if !report.sandbox {
            details.push("샌드박스 없음".into());
        }
        let Some(next) = self.next_prompt.checked_add(1) else {
            self.message = Some("팩 확인 번호를 모두 사용함".into());
            cx.notify();
            return;
        };
        self.next_prompt = next;
        let prompt = PackConfirmation {
            serial: self.next_prompt,
            revision: self.revision,
            title: (*title).into(),
            text: details.join("\n").into(),
            action,
        };
        self.confirmation = Some(prompt.clone());
        cx.emit(prompt);
    }
    pub(super) fn station_event(&mut self, e: &StationEvent, cx: &mut Context<Self>) {
        match e {
            StationEvent::SessionReady { .. } => {
                if let Some((stamp, a)) = self.pending_read.take()
                    && stamp == self.revision
                {
                    self.dispatch(a, cx);
                }
            }
            StationEvent::Changed(s)
                if matches!(
                    s.session,
                    SessionState::Ending | SessionState::Ended(_) | SessionState::ControlEnded(_)
                ) =>
            {
                self.invalidate(cx);
                self.message = Some("팩 요청을 처리할 엔진 연결 없음".into());
                cx.notify();
            }
            _ => {}
        }
    }
    fn dispatch(&mut self, a: PackAction, cx: &mut Context<Self>) {
        let Some(s) = self.station.clone() else {
            return;
        };
        let Some((generation, control)) = s.read(cx).ready_control() else {
            if a.operation == Known::Known(Op::Inspect)
                && matches!(
                    s.read(cx).snapshot().session,
                    SessionState::Idle | SessionState::Starting | SessionState::Ended(_)
                )
            {
                self.pending_read = Some((self.revision, a));
                self.message = Some("세션 시작 중".into());
                if s.read(cx).snapshot().session != SessionState::Starting
                    && let Err(e) = s.update(cx, |s, cx| s.start_session(cx))
                {
                    self.pending_read = None;
                    self.message = Some(e.to_string().into());
                }
            } else {
                self.message = Some("쓸 수 없음(엔진 세션 연결 없음)".into());
            }
            cx.notify();
            return;
        };
        if a.operation == Known::Known(Op::Inspect) {
            self.invalidate(cx);
        }
        self.busy = true;
        let revision = self.revision;
        self.message = Some("응답 대기 중".into());
        cx.notify();
        let reply = control.borrow().manage_pack(&a);
        let changed = a.operation != Known::Known(Op::Inspect);
        cx.spawn(async move |panel, cx| {
            let result = reply.await;
            let _ = panel.update(cx, |v, cx| {
                v.busy = false;
                let current = revision == v.revision
                    && v.station
                        .as_ref()
                        .is_some_and(|s| s.read(cx).snapshot().generation == generation);
                if let Ok(r) = &result
                    && changed
                {
                    if current {
                        v.after_reload = Some((v.project.clone(), r.folder.clone()));
                    }
                    if let Some(reg) = &v.registries {
                        reg.update(cx, |r, cx| r.reload(cx));
                    }
                    v.message = Some(
                        format!(
                            "팩 상태 · {} {} · {}",
                            r.pin.id,
                            r.pin.version,
                            reported_state(&r.state)
                        )
                        .into(),
                    );
                }
                if current {
                    match result {
                        Err(e) => {
                            v.invalidate(cx);
                            v.message = Some(format!("팩 작업 실패 · {e:?}").into());
                        }
                        Ok(r) => {
                            v.show_report(r, cx);
                            if !changed {
                                v.message = None;
                            }
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn show_report(&mut self, r: PackReport, cx: &mut Context<Self>) {
        let report = Arc::new(r);
        self.report = Some(report.clone());
        let data = report.clone();
        let work = cx.background_spawn(async move {
            let mut lines = vec![
                format!(
                    "{} {} · {} · {}",
                    data.pin.id, data.pin.version, data.pin.digest, data.license
                ),
                data.folder.clone(),
                reported_state(&data.state),
            ];
            if data.argv.is_empty() {
                lines.push("코드 없음".into());
            }
            for argv in &data.argv {
                lines.push(format!("실행 argv · {argv:?}"));
            }
            lines.extend(data.transports.iter().map(|v| format!("통신 수단 · {v}")));
            lines.extend(data.verification.iter().cloned());
            lines.extend(data.files.iter().map(|s| format!("해시 범위 · {s}")));
            lines.extend(
                data.digest_exclusions
                    .iter()
                    .map(|s| format!("해시 범위 밖 · {s}")),
            );
            if !data.sandbox {
                lines.push("샌드박스 없음".into());
            }
            if let Some(reason) = &data.conflict {
                lines.push(reason.clone());
            }
            lines
                .into_iter()
                .map(SharedString::from)
                .collect::<Arc<[_]>>()
        });
        cx.spawn(async move |v, cx| {
            let lines = work.await;
            let _ = v.update(cx, |v, cx| {
                if v.report.as_ref().is_some_and(|r| Arc::ptr_eq(r, &report)) {
                    let n = lines.len();
                    *v.detail.borrow_mut() = lines;
                    v.details.update(cx, |l, cx| l.set_count(n, cx));
                    cx.notify();
                }
            });
        })
        .detach();
    }
    pub(super) fn controls_view(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let c = self.controls.as_ref()?;
        let mut form = div().flex().flex_wrap();
        for (label, input) in [
            ("팩 폴더 절대 경로", &c.folder),
            ("인터프리터 절대 경로", &c.interpreter),
            ("허용할 팩 id", &c.id),
        ] {
            form = form.child(
                div()
                    .min_w(gpui::px(180.))
                    .flex()
                    .flex_col()
                    .child(label)
                    .child(input.clone()),
            );
        }
        let mut buttons = div().flex().flex_wrap();
        for (i, (op, key, title)) in OPS.iter().copied().enumerate() {
            let v = cx.weak_entity();
            let disabled = self.action(op, cx).is_err();
            buttons = buttons.child(
                Button::new(key, title, &c.focus[i], self.look.clone())
                    .disabled(disabled)
                    .on_activate(move |_, cx| {
                        let _ = v.update(cx, |p, cx| p.request(op, cx));
                    }),
            );
        }
        let view = cx.weak_entity();
        buttons = buttons.child(
            Button::new("pack-refresh", "새로 고침", &c.focus[5], self.look.clone()).on_activate(
                move |_, cx| {
                    let _ = view.update(cx, |v, cx| {
                        if let Some(reg) = &v.registries {
                            reg.update(cx, |r, cx| r.reload(cx));
                        }
                    });
                },
            ),
        );
        let reason = self
            .action(
                if self.report.is_some() {
                    Op::Enable
                } else {
                    Op::Inspect
                },
                cx,
            )
            .err()
            .map(|r| SharedString::from(format!("쓸 수 없음({r})")));
        Some(
            div()
                .flex()
                .flex_col()
                .child(form)
                .child(buttons)
                .children(reason)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests;
