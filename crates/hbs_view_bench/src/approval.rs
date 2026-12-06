//! The person reviews the engine's observation. This view only sends a request.
use crate::editor::{said, said_in};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, div, prelude::*, px,
};
use hbs_schema::language::LocalizedText;
use hbs_station::{
    BenchApproval, BenchEvidence, BenchObservation, BenchPermitRequest, BenchPhase, BenchRequest,
    Known, Station, status_text_in,
};
use hbs_ui::{
    Button, InputTextStyle, TextInput, Toggle, UiAppearance, focus_handle,
    icons::Icon,
    modal::ModalSpec,
    tree::{Tree, TreeEvent, TreeFrame, TreeRow, TreeSource},
};
use std::{collections::BTreeSet, rc::Rc, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalPurpose {
    Arm,
    Permit,
}
impl ApprovalPurpose {
    fn label(self, lang: hbs_ui::UiLanguage) -> &'static str {
        match self {
            Self::Arm => lang.label("Arm", "무장"),
            Self::Permit => lang.label("Issue unattended permit", "무인 실행 허가 발급"),
        }
    }
    fn valid(self, state: &Known<BenchPhase>) -> bool {
        matches!(
            (self, state),
            (
                Self::Arm,
                Known::Known(BenchPhase::Disarmed | BenchPhase::SafeConfirmed)
            ) | (Self::Permit, Known::Known(BenchPhase::Armed))
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Exception {
    Protection,
    Safety,
}
/// A device exception the person approves: its kind and the device.
type Choice = (Exception, String);
/// The rows of the evidence tree, each with the device exception its activation turns over and
/// whether that exception is approved: an approval row carries the kit's toggle in that state
/// (package AIC-TGL).
struct Rows {
    items: Vec<(TreeRow, Option<Choice>, Option<bool>)>,
}
impl TreeSource for Rows {
    fn len(&self) -> usize {
        self.items.len()
    }
    fn position(&self, id: &str) -> Option<usize> {
        let i = id.parse::<usize>().ok()?;
        (i < self.len()).then_some(i)
    }
    fn row(&self, i: usize) -> Option<TreeRow> {
        self.items.get(i).map(|(r, _, _)| r.clone())
    }
    fn parent(&self, _: usize) -> Option<usize> {
        None
    }
    fn toggle(&self, i: usize) -> Option<bool> {
        self.items.get(i).and_then(|(_, _, approved)| *approved)
    }
}
type Decisions = BTreeSet<(Exception, String)>;
impl Rows {
    fn push(&mut self, label: String, detail: String, action: Option<(Exception, String)>) {
        self.push_with(label, detail, action, None);
    }
    /// A row; `approved` is the state of the toggle of a row whose activation turns its
    /// exception over, `None` for every other row.
    fn push_with(
        &mut self,
        label: String,
        detail: String,
        action: Option<(Exception, String)>,
        approved: Option<bool>,
    ) {
        let id = self.items.len().to_string().into();
        self.items.push((
            TreeRow {
                id,
                depth: 0,
                label: label.into(),
                detail: Some(detail.into()),
                expanded: None,
                icon: Some(if action.is_some() {
                    Icon::Warning
                } else {
                    Icon::Info
                }),
            },
            action,
            approved,
        ));
    }
    fn evidence(
        &mut self,
        lang: hbs_ui::UiLanguage,
        device: Option<&hbs_station::BenchDevice>,
        e: &BenchEvidence,
    ) {
        let (label, value) = super::evidence::describe(lang, device, e);
        self.push(label, value, None);
    }
    fn build(
        lang: hbs_ui::UiLanguage,
        report: &BenchObservation,
        checks: Option<&Decisions>,
    ) -> Self {
        let mut rows = Self { items: vec![] };
        for e in &report.evidence {
            let device = e
                .subject
                .role
                .as_ref()
                .and_then(|role| {
                    report
                        .channels
                        .iter()
                        .find(|ch| ch.role.as_ref() == Some(role))
                })
                .and_then(|ch| report.devices.iter().find(|d| d.device == ch.device));
            rows.evidence(lang, device, e);
        }
        for device in &report.devices {
            rows.push(
                device.device.clone(),
                format!(
                    "{} · {}",
                    status_text_in(crate::bench_labels(lang), &device.state),
                    status_text_in(crate::bench_labels(lang), &device.identity)
                ),
                None,
            );
            for e in &device.evidence {
                rows.evidence(lang, Some(device), e);
            }
            for (kind, needed, label) in [
                (
                    Exception::Protection,
                    device.unreadable_protection,
                    hbs_schema::language::StatusWord::CannotVerifySetpoint
                        .label_with(lang.labels()),
                ),
                (
                    Exception::Safety,
                    device.unverified_safety,
                    lang.label("No safety or EOF verification", "안전·EOF 검증 없음"),
                ),
            ] {
                if needed == Some(false) {
                    continue;
                }
                let choice = (kind, device.device.clone());
                // The arming dialog's approval of a needed exception is a toggle in its row
                // (package AIC-TGL): on while the person approved it.
                let approved = match (needed, checks) {
                    (Some(true), Some(checks)) => Some(checks.contains(&choice)),
                    _ => None,
                };
                let state = match (needed, approved) {
                    (None, _) => lang.label("Approval requirement unknown", "승인 요건 알 수 없음"),
                    (_, None) => {
                        lang.label("Device-specific approval required", "장비별 승인 필요")
                    }
                    (_, Some(true)) => lang.label("Approved", "승인"),
                    (_, Some(false)) => lang.label("Not approved", "승인 안 함"),
                };
                rows.push_with(
                    format!("{} · {label}", device.device),
                    state.into(),
                    approved.map(|_| choice),
                    approved,
                );
            }
        }
        for ch in &report.channels {
            rows.push(
                format!("{} · {} · {}", ch.device, ch.endpoint, ch.channel),
                format!(
                    "{} · {}",
                    ch.role
                        .as_deref()
                        .unwrap_or(lang.label("No wiring", "배선 없음")),
                    ch.outcome.as_ref().map_or_else(
                        || hbs_schema::language::StatusWord::Unknown
                            .label_with(lang.labels())
                            .into(),
                        |v| status_text_in(crate::bench_labels(lang), v).into_owned()
                    )
                ),
                None,
            );
        }
        rows
    }
}
pub struct ApprovalClosed;
/// The longest permit the dialog issues, in hours: a year. A bench run outlasts no such span; a
/// larger number is a slip (milliseconds or seconds typed as hours) and is refused (FR-UXB-8).
pub const PERMIT_HOURS_MAX: i64 = 24 * 366;
/// A UTC instant in seconds since 1970-01-01 as `YYYY-MM-DD HH:MM:SS UTC` (proleptic Gregorian
/// calendar, the civil-from-days arithmetic of H. Hinnant's public domain date algorithms).
pub(crate) fn utc_text(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let rest = seconds.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}
/// The expiry `hours` (as typed) after `now` (UTC seconds), or why there is none in both
/// languages (review I9: the dialog keeps it and draws it in the language of the moment).
pub(crate) fn permit_expiry(now: i64, hours: &str) -> Result<i64, LocalizedText> {
    let wanted = hours
        .trim()
        .parse::<i64>()
        .ok()
        .filter(|h| (1..=PERMIT_HOURS_MAX).contains(h));
    match wanted.and_then(|h| now.checked_add(h * 3_600)) {
        Some(at) => Ok(at),
        None => Err(said(|lang| {
            hbs_ui::ui_format!(
                lang,
                "Expiry · Unavailable (a whole number of hours from 1 to {PERMIT_HOURS_MAX})",
                "만료 · 쓸 수 없음(1부터 {PERMIT_HOURS_MAX}까지의 정수 시간)"
            )
        })),
    }
}
/// The bench panel's line of an issued permit: its id as the command line takes it, its expiry
/// and what it binds (FR-GAP-1).
pub(crate) fn permit_line(lang: hbs_ui::UiLanguage, p: &hbs_station::IssuedPermit) -> String {
    let bundle = p.test_bundle.as_ref().map_or_else(
        || lang.label("No test bundle", "테스트 묶음 없음").to_owned(),
        |hex| hbs_ui::ui_format!(lang, "Test bundle sha256:{hex}", "테스트 묶음 sha256:{hex}"),
    );
    let mut line = hbs_ui::ui_format!(
        lang,
        "Unattended permit · {} · Expires {} · {bundle} · Command line: hbs run … --arm {}",
        "무인 실행 허가 · {} · 만료 {} · {bundle} · 명령줄: hbs run … --arm {}",
        p.id,
        utc_text(p.expires_utc),
        p.id
    );
    if p.without_watchdog {
        line.push_str(lang.label(
            " · Unattended operation without a watchdog allowed",
            " · 워치독 없는 무인 실행 허용",
        ));
    }
    line
}
fn system_utc() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}
const SAFETY_NOTICE: &str = "소프트웨어는 비상 정지가 아니다.";
const HARDWARE_NOTICE: &str =
    "호스트가 멈추거나 프로세스 트리가 강제 종료되면 계측기 워치독과 OVP/OCP만 동작한다.";
pub struct ApprovalDialog {
    station: Entity<Station>,
    purpose: ApprovalPurpose,
    report: Arc<BenchObservation>,
    tree: Entity<Tree>,
    rows: Option<Rc<Rows>>,
    epoch: Rc<()>,
    checks: Decisions,
    expiration: Entity<TextInput>,
    bundle: Entity<TextInput>,
    without_watchdog: bool,
    toggle: FocusHandle,
    cancel: FocusHandle,
    confirm: FocusHandle,
    /// Why the last press did not act, in both languages: drawn in the window's language of
    /// the moment (review I9, ACC-7.25).
    message: Option<LocalizedText>,
    unverified_device: Option<SharedString>,
    look: Entity<UiAppearance>,
    /// The UTC clock in seconds; tests set a fixed one.
    clock: fn() -> i64,
    /// The expiry the typed hours give, computed when they were typed, with the text it was
    /// computed from: the time shown is the time sent. Why there is none is kept in both
    /// languages.
    expiry: Option<(SharedString, Result<i64, LocalizedText>)>,
    /// The current test's run input digest, offered as the test bundle, or why there is none
    /// in both languages.
    offered_bundle: Option<Result<(Arc<std::path::Path>, String), LocalizedText>>,
    use_bundle: FocusHandle,
}
impl ApprovalDialog {
    /// Offers the run input digest of the current test as the permit's test bundle (the bundle
    /// a run of that test presents, design 7), or says why there is none (FR-UXB-8), in both
    /// languages: the dialog draws the half of the window's language of the moment.
    pub fn offer_test_bundle(
        &mut self,
        offer: Result<(Arc<std::path::Path>, hbs_schema::Digest), LocalizedText>,
        cx: &mut Context<Self>,
    ) {
        self.offered_bundle = Some(offer.map(|(path, digest)| (path, digest.hex().to_owned())));
        cx.notify();
    }
    fn fill_bundle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(Ok((_, hex))) = &self.offered_bundle {
            let hex = hex.clone();
            let _ = self
                .bundle
                .update(cx, |input, cx| input.set_value(&hex, window, cx));
        }
    }
    fn typed_expiry(&mut self, text: SharedString, cx: &mut Context<Self>) {
        let value = permit_expiry((self.clock)(), &text);
        self.expiry = Some((text, value));
        cx.notify();
    }
    pub fn open(
        station: Entity<Station>,
        purpose: ApprovalPurpose,
        look: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut App,
    ) -> Result<Entity<Self>, LocalizedText> {
        let bench = station.read(cx).snapshot().bench.clone();
        let report = bench
            .current_observation()
            .filter(|r| r.fingerprint.is_some() && purpose.valid(&r.state))
            .cloned()
            .ok_or_else(|| {
                said(|lang| {
                    lang.label(
                        "Current connection requires an arming observation",
                        "현재 연결의 무장 관찰이 필요함",
                    )
                    .to_owned()
                })
            })?;
        Ok(cx.new(|cx| Self::new(station, purpose, report, look, window, cx)))
    }
    fn new(
        station: Entity<Station>,
        purpose: ApprovalPurpose,
        report: Arc<BenchObservation>,
        look: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let lang = look.read(cx).snapshot().language;
        let tree = cx.new(|cx| {
            Tree::new(
                lang.label("No evidence to display", "표시할 근거 없음"),
                look.clone(),
                0,
                cx,
            )
        });
        let expiration =
            cx.new(|cx| TextInput::new(look.clone(), InputTextStyle::Ui, 1, window, cx));
        let bundle = cx.new(|cx| TextInput::new(look.clone(), InputTextStyle::Ui, 2, window, cx));
        for input in [&expiration, &bundle] {
            cx.subscribe(input, |_, _, event: &hbs_ui::TextInputEvent, cx| {
                if matches!(event, hbs_ui::TextInputEvent::Cancelled) {
                    cx.emit(ApprovalClosed);
                }
            })
            .detach();
        }
        cx.subscribe(
            &expiration,
            |this, _, event: &hbs_ui::TextInputEvent, cx| {
                if let hbs_ui::TextInputEvent::Changed(text) = event {
                    this.typed_expiry(text.clone(), cx);
                }
            },
        )
        .detach();
        cx.subscribe(&tree, |this, _, event: &TreeEvent, cx| {
            if let TreeEvent::Activated { id } = event
                && let Some(action) = this.rows.as_ref().and_then(|r| {
                    r.items
                        .get(id.parse::<usize>().ok()?)
                        .and_then(|(_, a, _)| a.clone())
                })
            {
                if !this.checks.remove(&action) {
                    this.checks.insert(action);
                }
                this.project(cx);
            }
        })
        .detach();
        let unverified_device = if purpose == ApprovalPurpose::Permit {
            report
                .devices
                .iter()
                .find(|d| {
                    report
                        .channels
                        .iter()
                        .any(|ch| ch.device == d.device && ch.role.is_some())
                        && (d.unverified_safety != Some(false)
                            || d.unreadable_protection != Some(false))
                })
                .map(|d| SharedString::from(d.device.clone()))
        } else {
            None
        };
        let mut previous = lang;
        cx.observe(&look, move |dialog, look, cx| {
            let language = look.read(cx).snapshot().language;
            if language != previous {
                previous = language;
                dialog.tree.update(cx, |t, cx| {
                    t.set_empty_label(
                        language.label("No evidence to display", "표시할 근거 없음"),
                        cx,
                    )
                });
                dialog.project(cx);
            }
        })
        .detach();
        let mut dialog = Self {
            station,
            purpose,
            report,
            tree,
            rows: None,
            epoch: Rc::new(()),
            checks: Decisions::new(),
            expiration,
            bundle,
            without_watchdog: false,
            toggle: focus_handle(3, cx),
            cancel: focus_handle(5, cx),
            confirm: focus_handle(4, cx),
            message: None,
            unverified_device,
            look,
            clock: system_utc,
            expiry: None,
            offered_bundle: None,
            use_bundle: focus_handle(3, cx),
        };
        dialog.project(cx);
        dialog
    }
    fn permit_reason(&self, lang: hbs_ui::UiLanguage) -> Option<SharedString> {
        self.unverified_device
            .as_ref()
            .map(|device| permit_refusal(lang, device).into())
    }
    fn project(&mut self, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        self.epoch = Rc::new(());
        let epoch = self.epoch.clone();
        let report = self.report.clone();
        let checks = (self.purpose == ApprovalPurpose::Arm).then(|| self.checks.clone());
        self.rows = None;
        let job = cx.background_spawn(async move { Rows::build(lang, &report, checks.as_ref()) });
        cx.spawn(async move |this, cx| {
            let rows = Rc::new(job.await);
            let _ = this.update(cx, |v, cx| {
                if !Rc::ptr_eq(&epoch, &v.epoch) {
                    return;
                }
                v.tree.update(cx, |t, cx| t.set_source(rows.clone(), cx));
                v.rows = Some(rows);
                cx.notify();
            });
        })
        .detach();
    }
    pub fn frame(&self, cx: &App) -> TreeFrame {
        self.tree.read(cx).frame()
    }
    fn choose(&mut self, choice: usize, cx: &mut Context<Self>) {
        match self.answer(choice, cx) {
            Ok(()) => cx.emit(ApprovalClosed),
            Err(reason) => {
                self.message = Some(reason);
                cx.notify();
            }
        }
    }
    fn form_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mods = event.keystroke.modifiers;
        if mods.alt || mods.platform || mods.control || mods.function {
            return;
        }
        if event.keystroke.key == "escape" && !mods.shift {
            if !event.is_held {
                cx.emit(ApprovalClosed);
            }
            cx.stop_propagation();
            return;
        }
        if event.keystroke.key != "tab" {
            return;
        }
        let mut order = vec![self.cancel.clone(), self.tree.focus_handle(cx)];
        if self.purpose == ApprovalPurpose::Permit {
            order.extend([
                self.expiration.focus_handle(cx),
                self.bundle.focus_handle(cx),
            ]);
            if matches!(self.offered_bundle, Some(Ok(_))) {
                order.push(self.use_bundle.clone());
            }
            order.push(self.toggle.clone());
        }
        if self.unverified_device.is_none() {
            order.push(self.confirm.clone());
        }
        let current = order.iter().position(|f| f.is_focused(window)).unwrap_or(0);
        let next = if mods.shift {
            (current + order.len() - 1) % order.len()
        } else {
            (current + 1) % order.len()
        };
        window.focus(&order[next], cx);
        cx.stop_propagation();
    }
    /// Validate the exact observation and selected device exceptions at activation. Why it
    /// refused is in both languages.
    pub fn answer(&mut self, choice: usize, cx: &mut Context<Self>) -> Result<(), LocalizedText> {
        if choice == 0 {
            return Ok(());
        }
        if choice != 1 {
            return Err(said(|lang| {
                lang.label("Unknown arming option", "알 수 없는 무장 선택")
                    .to_owned()
            }));
        }
        let bench = self.station.read(cx).snapshot().bench.clone();
        let r = &self.report;
        if !bench
            .current_observation()
            .is_some_and(|current| Arc::ptr_eq(current, r))
            || !self.purpose.valid(&r.state)
            || self.rows.is_none()
        {
            return Err(said(|lang| {
                lang.label(
                    "Arming observation is stale. Check again.",
                    "무장 관찰이 낡아 새로 확인해야 함",
                )
                .to_owned()
            }));
        }
        if let Some(device) = &self.unverified_device {
            return Err(said(|lang| permit_refusal(lang, device)));
        }
        let mut approval = BenchApproval {
            session: r.session,
            fingerprint: r.fingerprint.clone().ok_or_else(|| {
                said(|lang| {
                    lang.label("No safety fingerprint", "안전 지문 없음")
                        .to_owned()
                })
            })?,
            unreadable_protection: vec![],
            unverified_safety: vec![],
        };
        for d in &r.devices {
            if !r
                .channels
                .iter()
                .any(|ch| ch.device == d.device && ch.role.is_some())
            {
                continue;
            }
            for (kind, needed, approved) in [
                (
                    Exception::Protection,
                    d.unreadable_protection,
                    &mut approval.unreadable_protection,
                ),
                (
                    Exception::Safety,
                    d.unverified_safety,
                    &mut approval.unverified_safety,
                ),
            ] {
                match needed {
                    None => {
                        return Err(said(|lang| {
                            hbs_ui::ui_format!(
                                lang,
                                "{} · Device-specific approval requirement unknown",
                                "{} · 장비별 승인 요건 알 수 없음",
                                d.device
                            )
                        }));
                    }
                    Some(true) if !self.checks.contains(&(kind, d.device.clone())) => {
                        return Err(said(|lang| {
                            hbs_ui::ui_format!(
                                lang,
                                "{} · Device-specific approval required",
                                "{} · 장비별 승인 필요",
                                d.device
                            )
                        }));
                    }
                    Some(true) => approved.push(d.device.clone()),
                    Some(false) => {}
                }
            }
        }
        let req = match self.purpose {
            ApprovalPurpose::Arm => BenchRequest::Arm(approval),
            ApprovalPurpose::Permit => {
                // The expiry shown is the expiry sent: computed when the hours were typed.
                let typed = SharedString::from(self.expiration.read(cx).value().to_owned());
                if self.expiry.as_ref().is_none_or(|(text, _)| *text != typed) {
                    self.typed_expiry(typed, cx);
                }
                let expires_utc = match self.expiry.as_ref().map(|(_, value)| value.clone()) {
                    Some(Ok(at)) => at,
                    Some(Err(reason)) => return Err(reason),
                    None => {
                        return Err(said(|lang| {
                            lang.label("Expiry hours required", "만료까지의 시간 필요")
                                .to_owned()
                        }));
                    }
                };
                if (self.clock)() >= expires_utc {
                    return Err(said(|lang| {
                        hbs_ui::ui_format!(
                            lang,
                            "Expiry {} has passed · Type the hours again",
                            "지난 만료 시각: {} · 시간을 다시 적을 것",
                            utc_text(expires_utc)
                        )
                    }));
                }
                let value = self.bundle.read(cx).value().trim();
                let test_bundle = if value.is_empty() {
                    None
                } else {
                    Some(
                        hbs_schema::Digest::new(&format!("sha256:{value}"))
                            .ok_or_else(|| {
                                said(|lang| {
                                    lang.label(
                                        "Invalid test bundle SHA-256",
                                        "테스트 묶음 SHA-256 형식",
                                    )
                                    .to_owned()
                                })
                            })?
                            .hex()
                            .into(),
                    )
                };
                BenchRequest::IssuePermit(BenchPermitRequest {
                    approval,
                    expires_utc,
                    without_watchdog: self.without_watchdog.then_some(true),
                    test_bundle,
                })
            }
        };
        self.station
            .update(cx, |s, cx| s.request_bench(req, cx))
            .map_err(|e| LocalizedText::render(|language| e.message_in(language)))
    }
}
/// Why no unattended permit is issued while `device`, wired to a role, lacks the verification
/// it needs.
fn permit_refusal(lang: hbs_ui::UiLanguage, device: &str) -> String {
    hbs_ui::ui_format!(
        lang,
        "{} · Unavailable (unattended permits require safety and EOF verification and confirmed protection readback)",
        "{} · 쓸 수 없음(무인 실행 허가에는 안전·EOF 검증과 보호 되읽기 확인이 필요함)",
        device
    )
}
impl EventEmitter<ApprovalClosed> for ApprovalDialog {}
impl Focusable for ApprovalDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.cancel.clone()
    }
}
impl Render for ApprovalDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let mut view = div()
            .on_key_down(cx.listener(Self::form_key))
            .flex()
            .flex_col()
            .child(self.purpose.label(lang))
            .children(
                [lang.label("Software cannot provide an emergency stop.",SAFETY_NOTICE),lang.label("If the host stops or the process tree is terminated, only the instrument watchdog and OVP/OCP remain active.",HARDWARE_NOTICE)]
                    .map(|notice| div().debug_selector(move || notice.into()).child(notice)),
            )
            .child(div().h(style.metrics.scaled_px(APPROVAL_LIST_HEIGHT)).child(self.tree.clone()));
        if self.purpose == ApprovalPurpose::Permit {
            // The kit's toggle (package AIC-TGL): the name stays, the switch shows the state.
            let label = lang.label(
                "Allow unattended operation without a watchdog",
                "워치독 없는 무인 실행 허용",
            );
            let this = cx.weak_entity();
            let expiry: SharedString = match &self.expiry {
                Some((_, Ok(at))) => hbs_ui::ui_format!(
                    lang,
                    "Expires · {} · UTC seconds {at}",
                    "만료 시각 · {} · UTC 초 {at}",
                    utc_text(*at)
                )
                .into(),
                Some((_, Err(reason))) => said_in(reason, lang).to_owned().into(),
                None => lang
                    .label("Expires · Unset", "만료 시각 · 설정 안 함")
                    .into(),
            };
            let offer = match &self.offered_bundle {
                Some(Ok((path, _))) => {
                    let this = cx.weak_entity();
                    Some(
                        Button::new(
                            "permit-current-bundle",
                            hbs_ui::ui_format!(
                                lang,
                                "Use the current test's inputs · {}",
                                "지금 테스트의 입력으로 채우기 · {}",
                                path.display()
                            ),
                            &self.use_bundle,
                            self.look.clone(),
                        )
                        .on_activate(move |window, cx| {
                            let _ = this.update(cx, |s, cx| s.fill_bundle(window, cx));
                        })
                        .into_any_element(),
                    )
                }
                Some(Err(reason)) => Some({
                    let reason = said_in(reason, lang);
                    hbs_ui::painted_text(hbs_ui::ui_format!(
                        lang,
                        "Current test's inputs · Unavailable ({reason})",
                        "지금 테스트의 입력 · 쓸 수 없음({reason})"
                    ))
                    .into_any_element()
                }),
                None => None,
            };
            view = view
                .child(lang.label("Expiry · Hours from now", "만료 · 지금부터 시간 수"))
                .child(self.expiration.clone())
                .child(hbs_ui::painted_text(expiry))
                .child(lang.label(
                    "Test bundle SHA-256 (optional)",
                    "테스트 묶음 SHA-256 · 선택",
                ))
                .child(self.bundle.clone())
                .children(offer)
                .child(
                    Toggle::new(
                        "permit-no-watchdog",
                        label,
                        self.without_watchdog,
                        &self.toggle,
                        self.look.clone(),
                    )
                    .on_toggle(move |_, _, cx| {
                        let _ = this.update(cx, |s, cx| {
                            s.without_watchdog = !s.without_watchdog;
                            cx.notify()
                        });
                    }),
                );
        }
        if let Some(reason) = self
            .message
            .as_ref()
            .map(|message| SharedString::from(said_in(message, lang).to_owned()))
            .or_else(|| self.permit_reason(lang))
        {
            view = view.child(hbs_ui::painted_text(reason));
        }
        let mut buttons = div().flex();
        for (choice, id, label, focus) in [
            (
                0,
                "approval-cancel",
                lang.label("Cancel", "취소"),
                &self.cancel,
            ),
            (
                1,
                "approval-confirm",
                self.purpose.label(lang),
                &self.confirm,
            ),
        ] {
            let dialog = cx.weak_entity();
            buttons = buttons.child(
                Button::new(id, label, focus, self.look.clone())
                    .disabled(choice == 1 && self.unverified_device.is_some())
                    .on_activate(move |_, cx| {
                        let _ = dialog.update(cx, |d, cx| d.choose(choice, cx));
                    }),
            );
        }
        view.child(buttons)
    }
}

/// Shows the successful inspection before opening any of its devices.
pub struct ConnectionReview {
    look: Entity<UiAppearance>,
    station: Entity<Station>,
    files: hbs_station::BenchFiles,
    context: Entity<hbs_workspace::WorkspaceContext>,
    generation: u64,
    report: Arc<BenchObservation>,
    tree: Entity<Tree>,
    ready: bool,
}
impl ConnectionReview {
    pub fn spec() -> Result<ModalSpec, hbs_ui::modal::ModalError> {
        ModalSpec::bilingual(
            ["Bench connection".into(), "벤치 연결".into()],
            [
                "Review open effects and wiring for each device.".into(),
                "장비별 열기 효과와 배선을 확인하세요.".into(),
            ],
            None,
            vec![
                ["Cancel".into(), "취소".into()],
                ["Connect".into(), "연결".into()],
            ],
            0,
            0,
        )
    }
    pub fn new(
        station: Entity<Station>,
        context: Entity<hbs_workspace::WorkspaceContext>,
        files: hbs_station::BenchFiles,
        report: Arc<BenchObservation>,
        look: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        let lang = look.read(cx).snapshot().language;
        let tree = cx.new(|cx| {
            Tree::new(
                lang.label("No devices to display", "표시할 장비 없음"),
                look.clone(),
                0,
                cx,
            )
        });
        let mut previous = lang;
        cx.observe(&look, move |review, appearance, cx| {
            let language = appearance.read(cx).snapshot().language;
            if language != previous {
                previous = language;
                review.tree.update(cx, |t, cx| {
                    t.set_empty_label(
                        language.label("No devices to display", "표시할 장비 없음"),
                        cx,
                    )
                });
                review.project(cx);
            }
        })
        .detach();
        let generation = context.read(cx).snapshot().generation;
        let mut review = Self {
            look,
            station,
            context,
            generation,
            files,
            report,
            tree,
            ready: false,
        };
        review.project(cx);
        review
    }
    fn project(&mut self, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let source = self.report.clone();
        let task = cx.background_spawn(async move { Rows::build(lang, &source, None) });
        cx.spawn(async move |v, cx| {
            let rows = task.await;
            let _ = v.update(cx, |r, cx| {
                if r.look.read(cx).snapshot().language == lang {
                    r.tree.update(cx, |t, cx| t.set_source(Rc::new(rows), cx));
                    r.ready = true;
                    cx.notify();
                }
            });
        })
        .detach();
    }
    /// Asks the station to connect after [Connect]; why it refused, in both languages.
    pub fn answer(&mut self, choice: usize, cx: &mut Context<Self>) -> Result<(), LocalizedText> {
        if choice == 0 {
            return Ok(());
        }
        let snap = self.station.read(cx).snapshot();
        if choice != 1
            || !self.ready
            || self.context.read(cx).snapshot().generation != self.generation
            || snap.bench.stale
            || snap.bench.connection.is_some()
            || snap.bench.preflight_stale
            || snap.bench.pending.is_some()
            || !snap
                .bench
                .preflight
                .as_ref()
                .is_some_and(|r| Arc::ptr_eq(r, &self.report))
        {
            return Err(said(|lang| {
                lang.label(
                    "Preflight is stale. Check again.",
                    "사전 점검이 낡아 새로 확인해야 함",
                )
                .to_owned()
            }));
        }
        self.station
            .update(cx, |s, cx| {
                s.request_bench(BenchRequest::Connect(self.files.clone()), cx)
            })
            .map_err(|e| LocalizedText::render(|language| e.message_in(language)))
    }
    pub fn frame(&self, cx: &App) -> TreeFrame {
        self.tree.read(cx).frame()
    }
}
impl Render for ConnectionReview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .h(px(self
                .look
                .read(cx)
                .snapshot()
                .metrics
                .rem_pixels(CONNECTION_LIST_HEIGHT_REM)))
            .child(self.tree.clone())
    }
}

/// The device list's height in the approval dialog at the default UI size: a list height, not
/// a spacing step.
const APPROVAL_LIST_HEIGHT: f32 = 250.;
/// The connection review's list height in rem: a list height, not a spacing step.
const CONNECTION_LIST_HEIGHT_REM: f32 = 20.;

#[cfg(all(test, feature = "fixtures"))]
#[path = "../tests/approval/mod.rs"]
mod tests;
