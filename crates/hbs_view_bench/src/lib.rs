//! The bench panel projects engine observations outside paint (contract 38).
mod approval;
mod editor;
mod evidence;
mod found;
pub mod ledger;
mod run_confirm;
mod setup;
pub use approval::{ApprovalClosed, ApprovalDialog, ApprovalPurpose, ConnectionReview};
pub use run_confirm::{
    BENCH_RUN_TITLE, BenchRunAnswer, BenchRunConfirmation, BenchRunRequest, BenchRunSelection,
};
pub use setup::{BenchSetupWizard, SetupField, SetupStep, SetupWizardEvent};
mod rows;
pub use editor::{BenchEditor, BenchEditorEvent, BenchEditorServices, BenchPageAction};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, div, prelude::*,
};
use hbs_station::{BenchObservation, BenchPhase, BenchSnapshot, Known, Station, StationEvent};
use hbs_ui::{
    StatusTone, UiAppearance,
    icons::Icon,
    tree::{Tree, TreeEvent, TreeFrame},
};
use rows::Rows;
/// The bench panel's rows of an observation, for the facts of an AI operation that answers what
/// the panel shows (package AIC-F fix round 1, G5).
pub use rows::{ObservedRow, ObservedRowKind, observed_rows};
use std::{collections::HashSet, rc::Rc, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchAction {
    Setup,
    OpenDocument,
    PickDocument,
    Preflight,
    Discover,
    Connect,
    Arm,
    Keep,
    MakeSafe,
    Close,
    IssuePermit,
}
impl BenchAction {
    fn items(lang: hbs_ui::UiLanguage) -> [(Self, &'static str, &'static str); 11] {
        [
            (
                Self::Setup,
                "bench-setup",
                lang.label("Bench setup", "벤치 설정"),
            ),
            (
                Self::PickDocument,
                "bench-choose",
                lang.label("Choose bench file", "벤치 파일 고르기"),
            ),
            (
                Self::OpenDocument,
                "bench-page",
                lang.label("Bench page", "벤치 쪽"),
            ),
            (
                Self::Discover,
                "bench-discover",
                lang.label("Discover", "탐색"),
            ),
            // The operation's name; the stage word `사전 점검` (ux.md 3) labels its result.
            (
                Self::Preflight,
                "bench-inspect",
                lang.label("Run preflight", "사전 점검 시작"),
            ),
            (
                Self::Connect,
                "bench-connect",
                lang.label("Connect", "연결"),
            ),
            (Self::Arm, "bench-arm", lang.label("Arm", "무장")),
            (
                Self::Keep,
                "bench-keep",
                lang.label("Keep armed", "무장 유지"),
            ),
            (
                Self::MakeSafe,
                "bench-safe",
                lang.label("Make safe", "안전 상태로"),
            ),
            (
                Self::IssuePermit,
                "bench-permit",
                lang.label("Unattended permit", "무인 실행 허가"),
            ),
            (
                Self::Close,
                "bench-close",
                lang.label("Close connection", "연결 닫기"),
            ),
        ]
    }
    pub fn enabled(self, s: &BenchSnapshot) -> bool {
        let fresh = s.fresh();
        let state = s.current_observation().map(|r| &r.state);
        let armed = state == Some(&Known::Known(BenchPhase::Armed));
        match self {
            Self::OpenDocument => true,
            Self::PickDocument => s.connection.is_none() && s.pending.is_none(),
            Self::Setup | Self::Preflight | Self::Connect | Self::Discover => {
                fresh && s.connection.is_none()
            }
            Self::Arm => {
                fresh
                    && s.observation
                        .as_ref()
                        .is_some_and(|r| r.fingerprint.is_some())
                    && matches!(
                        state,
                        Some(Known::Known(
                            BenchPhase::Disarmed | BenchPhase::SafeConfirmed
                        ))
                    )
            }
            Self::Keep | Self::IssuePermit => fresh && armed,
            Self::MakeSafe => s.can_request_safety(),
            Self::Close => s.connection.is_some() && s.pending.is_none(),
        }
    }
    /// Why the action cannot run in `s`'s state, in both languages; `None` while it can
    /// ([`BenchAction::enabled`]). The bench panel's buttons, the bench page's and the palette's
    /// rows give this reason for the same state (FR-GAP-17, FX-WIZ). That of `안전 상태로` is
    /// the station's one judgment, the status bar's, the settings window's and Ctrl+Shift+F12's
    /// (`BenchSnapshot::make_safe_unavailable`, FX-SAFE3): its words can hold the text of an
    /// energization ledger that could not be read.
    pub fn unavailable(self, s: &BenchSnapshot) -> Option<ActionReason> {
        if self.enabled(s) {
            return None;
        }
        if self == Self::MakeSafe {
            return s.make_safe_unavailable().map(|reason| ActionReason {
                english: reason.english.into(),
                korean: reason.korean.into(),
            });
        }
        let needs_none = matches!(
            self,
            Self::Setup | Self::Preflight | Self::Connect | Self::Discover | Self::PickDocument
        );
        let phrase = if s.pending.is_some() {
            hbs_ui::UiPhrase::new(
                "Waiting for a bench reply",
                "벤치 요청의 응답을 기다리는 중",
            )
        } else if s.stale || s.selection_changed {
            hbs_ui::UiPhrase::new(
                "The current bench state is unknown",
                "현재 벤치 상태를 확인할 수 없음",
            )
        } else if needs_none && s.connection.is_some() {
            hbs_ui::UiPhrase::new("A bench is connected", "벤치가 연결되어 있음")
        } else if !needs_none && s.connection.is_none() {
            hbs_ui::UiPhrase::new("Disconnected", "연결 안 됨")
        } else {
            hbs_ui::UiPhrase::new(
                "Not possible in the current bench state",
                "현재 벤치 상태에서는 할 수 없음",
            )
        };
        Some(phrase.into())
    }
}
/// Why a bench action cannot run, in both languages ([`BenchAction::unavailable`]). Most are
/// fixed words; that of `안전 상태로` is the station's, made at run time (FX-SAFE3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionReason {
    pub english: SharedString,
    pub korean: SharedString,
}
impl ActionReason {
    /// The words in `lang`.
    pub fn text(&self, lang: hbs_ui::UiLanguage) -> &str {
        lang.select(&self.english, &self.korean)
    }
}
impl From<hbs_ui::UiPhrase> for ActionReason {
    fn from(phrase: hbs_ui::UiPhrase) -> Self {
        Self {
            english: phrase.english.into(),
            korean: phrase.korean.into(),
        }
    }
}
/// A `통전 가능성 남음` row was activated (Enter, Space or a double press): make the ledger's
/// channels of that bench safe without a connection (FX-SAFE). The assembly finds the bench
/// file and asks the engine; the panel sends nothing itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerSafe {
    /// The bench name the ledger recorded for the channel.
    pub bench: SharedString,
}
pub struct BenchPanel {
    machine_root: Option<Result<hbs_workspace::StoreRoot, hbs_workspace::StoreError>>,
    /// The station the panel's own ledger reads are given to.
    station: Entity<Station>,
    /// The station's last read of this PC's energization ledger, whoever read it (FX-SAFE fix
    /// F2): the `통전 가능성 남음` rows, the ledger line and what a row asks for are this read.
    ledger: Option<hbs_station::LedgerReading>,
    /// The panel's own read is under way.
    ledger_searching: bool,
    /// The station's last recovery without a connection, shown with its answer (FX-SAFE).
    recovery: Option<Arc<hbs_station::LedgerRecovery>>,
    ledger_status: SharedString,
    /// The icon of the ledger line; `None` while it is searched for.
    ledger_severity: Option<hbs_station::Severity>,
    ledger_read: Option<gpui::Task<()>>,
    ledger_focus: FocusHandle,
    tree: Entity<Tree>,
    look: Entity<UiAppearance>,
    focus: [FocusHandle; 11],
    enabled: [bool; 11],
    /// Why each button is off: `쓸 수 없음(이유)`, as the palette and the bench page say it.
    reasons: [Option<SharedString>; 11],
    /// The last discovery the station holds: rows of the tree (FX-WIZ).
    seen: found::Seen,
    safe_label: SharedString,
    detail: Option<SharedString>,
    report: Option<Arc<BenchObservation>>,
    collapsed: Arc<HashSet<SharedString>>,
    projection: Rc<()>,
    status: SharedString,
    /// How [`BenchPanel::status`] reads: the icon beside its words (FR-UXB-10).
    status_severity: hbs_station::Severity,
    /// Whether [`BenchPanel::detail`] is a fault (an error) or a reported reason.
    detail_fault: bool,
    /// One line per issued permit, with the id the command line takes (FR-GAP-1).
    permits: Arc<[SharedString]>,
    countdown: Option<SharedString>,
    clock: Option<(std::time::Instant, hbs_station::BenchIdleTime)>,
    tick: Option<gpui::Task<()>>,
}
impl EventEmitter<BenchAction> for BenchPanel {}
impl EventEmitter<LedgerSafe> for BenchPanel {}
impl Focusable for BenchPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.tree.focus_handle(cx)
    }
}
impl BenchPanel {
    pub fn new(
        station: Entity<Station>,
        machine_root: Option<Result<hbs_workspace::StoreRoot, hbs_workspace::StoreError>>,
        look: Entity<UiAppearance>,
        tab_index: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        let lang = look.read(cx).snapshot().language;
        let tree = cx.new(|cx| {
            Tree::new(
                lang.label("No devices to display", "표시할 장비 없음"),
                look.clone(),
                tab_index,
                cx,
            )
        });
        cx.subscribe(&tree, |panel, _, event: &TreeEvent, cx| match event {
            TreeEvent::ToggleRequested { id, expand } => {
                let collapsed = Arc::make_mut(&mut panel.collapsed);
                if *expand {
                    collapsed.remove(id);
                } else {
                    collapsed.insert(id.clone());
                }
                panel.project(cx);
            }
            // FX-SAFE: the `통전 가능성 남음` row's own action.
            TreeEvent::Activated { id } => {
                if let Some(key) = panel
                    .ledger_channels()
                    .iter()
                    .find(|key| rows::energize_id(key) == *id)
                {
                    cx.emit(LedgerSafe {
                        bench: key.bench.clone().into(),
                    });
                }
            }
            _ => {}
        })
        .detach();
        let model = station.clone();
        let mut last = lang;
        cx.observe(&look, move |p, look, cx| {
            let next = look.read(cx).snapshot().language;
            if last != next {
                last = next;
                p.tree.update(cx, |t, cx| {
                    t.set_empty_label(next.label("No devices to display", "표시할 장비 없음"), cx)
                });
                p.refresh(&model.read(cx).snapshot().bench, cx);
                p.project(cx);
                p.refresh_clock(std::time::Instant::now(), cx);
                p.refresh_ledger_text(cx);
            }
        })
        .detach();
        let mut panel = Self {
            machine_root,
            station: station.clone(),
            ledger: None,
            ledger_searching: false,
            recovery: None,
            ledger_status: lang.label("Searching", "찾는 중").into(),
            ledger_severity: None,
            ledger_read: None,
            ledger_focus: hbs_ui::focus_handle(tab_index + 5, cx),
            tree,
            look,
            focus: std::array::from_fn(|i| {
                let position = match BenchAction::items(lang)[i].0 {
                    BenchAction::MakeSafe => 1,
                    BenchAction::Setup | BenchAction::PickDocument | BenchAction::OpenDocument => {
                        2 + i as isize
                    }
                    _ if i < 8 => 3 + i as isize,
                    _ => 2 + i as isize,
                };
                hbs_ui::focus_handle(tab_index + position, cx)
            }),
            enabled: [false; 11],
            reasons: Default::default(),
            seen: found::Seen::default(),
            safe_label: lang.label("Make safe", "안전 상태로").into(),
            detail: None,
            report: None,
            collapsed: Arc::default(),
            projection: Rc::new(()),
            countdown: None,
            clock: None,
            tick: None,
            status: "".into(),
            status_severity: hbs_station::Severity::Info,
            detail_fault: false,
            permits: Arc::default(),
        };
        panel.refresh(&station.read(cx).snapshot().bench, cx);
        panel.read_ledger(cx);
        cx.subscribe(&station, |panel, _, event: &StationEvent, cx| {
            if let StationEvent::Changed(snapshot) = event {
                panel.refresh(&snapshot.bench, cx);
            }
        })
        .detach();
        panel
    }
    fn refresh(&mut self, snapshot: &BenchSnapshot, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        self.status = snapshot.status_in(crate::bench_labels(lang)).into();
        self.status_severity = snapshot.status_severity();
        self.permits = snapshot
            .permits
            .iter()
            .map(|p| approval::permit_line(lang, p).into())
            .collect();
        if snapshot.preflight_stale {
            self.status_severity = match self.status_severity {
                hbs_station::Severity::Error => hbs_station::Severity::Error,
                _ => hbs_station::Severity::Warning,
            };
            self.status = hbs_ui::ui_format!(
                lang,
                "{} · Preflight · Stale",
                "{} · 사전 점검 · 낡음",
                self.status
            )
            .into();
        }
        let clock = snapshot
            .observation
            .as_ref()
            .filter(|r| {
                !snapshot.stale
                    && !snapshot.selection_changed
                    && !r.closed
                    && Some(r.session) == snapshot.connection
                    && r.state == Known::Known(BenchPhase::Armed)
            })
            .and_then(|r| snapshot.idle_received.zip(r.idle_time));
        if self.clock != clock {
            self.clock = clock;
            self.tick = None;
            self.refresh_clock(std::time::Instant::now(), cx);
        }
        if self.clock.is_none() {
            self.countdown = snapshot
                .observation
                .as_ref()
                .filter(|r| !r.closed && r.state == Known::Known(BenchPhase::Armed))
                .map(|_| {
                    lang.label(
                        "Idle limit · Time remaining unknown",
                        "유휴 한계 · 남은 시간 알 수 없음",
                    )
                    .into()
                });
        }
        // The reason of every off button, this one's in its label, is `BenchAction::unavailable`'s
        // (FX-WIZ2), the palette's and the bench page's for the same state.
        self.safe_label = BenchAction::MakeSafe.unavailable(snapshot).map_or_else(
            || lang.label("Make safe", "안전 상태로").into(),
            |reason| {
                let reason = reason.text(lang);
                hbs_ui::ui_format!(
                    lang,
                    "Make safe · Unavailable ({reason})",
                    "안전 상태로 · 쓸 수 없음({reason})"
                )
                .into()
            },
        );
        self.enabled = BenchAction::items(lang).map(|(action, _, _)| action.enabled(snapshot));
        // `안전 상태로` carries its reason in its label.
        self.reasons = BenchAction::items(lang).map(|(action, _, _)| {
            action
                .unavailable(snapshot)
                .filter(|_| action != BenchAction::MakeSafe)
                .map(|reason| {
                    let reason = reason.text(lang);
                    hbs_ui::ui_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})")
                        .into()
                })
        });
        let seen = found::Seen::of(snapshot);
        let seen_changed = seen != self.seen;
        self.seen = seen;
        let report = found::shown(snapshot).map(|(report, _)| report);
        self.detail_fault = snapshot.error.is_some();
        self.detail = snapshot
            .error
            .as_deref()
            .map(|fault| {
                fault
                    .description_in(lang.select(
                        hbs_workspace::Language::English,
                        hbs_workspace::Language::Korean,
                    ))
                    .into()
            })
            .or_else(|| {
                report.and_then(|r| r.detail.as_deref()).map(|reason| {
                    hbs_station::bench_reason_in(crate::bench_labels(lang), reason).into()
                })
            });
        let changed = match (&self.report, report) {
            (Some(old), Some(new)) => !Arc::ptr_eq(old, new),
            (None, None) => false,
            _ => true,
        };
        let recovery_changed = match (&self.recovery, &snapshot.recovery) {
            (Some(old), Some(new)) => !Arc::ptr_eq(old, new),
            (None, None) => false,
            _ => true,
        };
        if recovery_changed {
            self.recovery = snapshot.recovery.clone();
        }
        // What is left after an answer is the ledger's next read (the assembly's), never the
        // answer counted off the rows (FX-SAFE).
        let ledger_changed = self.ledger != snapshot.ledger;
        if ledger_changed {
            self.ledger = snapshot.ledger.clone();
            self.refresh_ledger_text(cx);
        }
        if changed || seen_changed || recovery_changed || ledger_changed {
            self.report = report.cloned();
            self.project(cx);
        }
        cx.notify();
    }
    fn refresh_clock(&mut self, now: std::time::Instant, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        self.tick = None;
        self.countdown = None;
        let Some((received, sample)) = self.clock else {
            return;
        };
        let interval =
            std::time::Duration::from_nanos(sample.deadline_ns.saturating_sub(sample.observed_ns));
        let left = interval.saturating_sub(now.saturating_duration_since(received));
        self.countdown = Some(if left.is_zero() {
            lang.label(
                "Idle limit reached · Awaiting engine observation",
                "유휴 한계 도달 · 엔진 관찰 대기",
            )
            .into()
        } else {
            hbs_ui::ui_format!(
                lang,
                "About {} s until idle limit · Engine clock",
                "유휴 한계까지 약 {}초 · 엔진 시계 기준",
                left.as_secs() + u64::from(left.subsec_nanos() != 0)
            )
            .into()
        });
        if !left.is_zero() {
            let delay = left.min(std::time::Duration::from_secs(1));
            self.tick = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(delay).await;
                let _ = this.update(cx, |this, cx| {
                    this.refresh_clock(std::time::Instant::now(), cx);
                    cx.notify();
                });
            }));
        }
    }
    fn project(&mut self, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let stamp = Rc::new(());
        self.projection = stamp.clone();
        let report = self.report.clone();
        let collapsed = self.collapsed.clone();
        let ledger: Arc<[hbs_station::LedgerChannel]> = match &self.ledger {
            Some(hbs_station::LedgerReading::Read(channels)) => channels.clone(),
            _ => Arc::default(),
        };
        let seen = self.seen.clone();
        let recovery = self.recovery.clone();
        let work = cx.background_spawn(async move {
            let mut rows = Rows::prepare(lang, report.as_deref(), &collapsed);
            rows.add_discovery(&seen, &collapsed);
            if let Some(recovery) = &recovery {
                rows.add_recovery(recovery, &collapsed);
            }
            rows.add_energize_channels(&ledger);
            rows
        });
        cx.spawn(async move |this, cx| {
            let rows = work.await;
            let _ = this.update(cx, |panel, cx| {
                if Rc::ptr_eq(&stamp, &panel.projection) {
                    panel
                        .tree
                        .update(cx, |tree, cx| tree.set_source(Rc::new(rows), cx));
                }
            });
        })
        .detach();
    }
    /// The channels of the station's last ledger read: the `통전 가능성 남음` rows.
    fn ledger_channels(&self) -> &[hbs_station::LedgerChannel] {
        match &self.ledger {
            Some(hbs_station::LedgerReading::Read(channels)) => channels,
            _ => &[],
        }
    }
    fn refresh_ledger_text(&mut self, cx: &App) {
        use hbs_station::{LedgerReading, Severity};
        let lang = self.look.read(cx).snapshot().language;
        let searching: (SharedString, Option<Severity>) = (
            lang.label("Energization ledger · Searching", "통전 기록부 · 찾는 중")
                .into(),
            None,
        );
        (self.ledger_status, self.ledger_severity) = match (&self.machine_root, &self.ledger) {
            _ if self.ledger_searching => searching,
            (None, _) => (
                lang.label(
                    "Energization ledger · Unavailable (no store location)",
                    "통전 기록부 · 쓸 수 없음(저장소 위치 없음)",
                )
                .into(),
                Some(Severity::Warning),
            ),
            // No ledger can be read at a store location that is itself an error: its own words.
            (Some(Err(error)), _) => {
                let error = error.message_in(model_language(lang));
                (
                    hbs_ui::ui_format!(
                        lang,
                        "Energization ledger · Unavailable ({error})",
                        "통전 기록부 · 쓸 수 없음({error})"
                    )
                    .into(),
                    Some(Severity::Warning),
                )
            }
            (_, None) => searching,
            (_, Some(LedgerReading::Failed(read))) => {
                let why = lang.select(&read.english, &read.korean);
                (
                    hbs_ui::ui_format!(
                        lang,
                        "Energization ledger · Unavailable ({why})",
                        "통전 기록부 · 쓸 수 없음({why})"
                    )
                    .into(),
                    Some(Severity::Warning),
                )
            }
            (_, Some(LedgerReading::Read(channels))) => (
                hbs_ui::ui_format!(
                    lang,
                    "Energization ledger · {} channels at last read",
                    "통전 기록부 · 마지막 조회 {}채널",
                    channels.len()
                )
                .into(),
                Some(if channels.is_empty() {
                    Severity::Info
                } else {
                    Severity::Warning
                }),
            ),
        };
    }
    /// The panel's [통전 기록부 다시 읽기]: reads this PC's energization ledger in the background
    /// and gives the station what it read, so the station's availability of "안전 상태로"
    /// without a connection and its channels are those of the rows shown (FX-SAFE fix F2). The
    /// read takes its number from the station before it reads (BB-X-4): when it ends after a
    /// read that began later (the assembly's) was given, the station keeps that one, and so do
    /// the rows.
    pub fn read_ledger(&mut self, cx: &mut Context<Self>) {
        let root = match &self.machine_root {
            Some(Ok(root)) => root.clone(),
            Some(Err(error)) => {
                let reading = ledger::reading(&Err(error.clone()));
                self.station.update(cx, |s, cx| s.note_ledger(reading, cx));
                self.ledger_read_done(cx);
                return;
            }
            None => {
                self.refresh_ledger_text(cx);
                cx.notify();
                return;
            }
        };
        // No number left: the station holds that failure, and nothing is read.
        let Some(number) = self.station.update(cx, |s, cx| s.begin_ledger_read(cx)) else {
            self.ledger_read = None;
            self.ledger_read_done(cx);
            return;
        };
        self.ledger_searching = true;
        self.refresh_ledger_text(cx);
        let read = cx.background_spawn(async move { hbs_workspace::energize_channels(&root) });
        self.ledger_read = Some(cx.spawn(async move |view, cx| {
            let result = read.await;
            let _ = view.update(cx, |panel, cx| {
                let reading = ledger::reading(&result);
                panel
                    .station
                    .update(cx, |s, cx| s.note_ledger_read(number, reading, cx));
                panel.ledger_read_done(cx)
            });
        }));
        cx.notify();
    }
    /// The panel's own read ended (or could not begin): the rows and the ledger line are the
    /// station's last read, which is this read unless one that began later was given first.
    fn ledger_read_done(&mut self, cx: &mut Context<Self>) {
        self.ledger_searching = false;
        self.ledger = self.station.read(cx).snapshot().bench.ledger.clone();
        self.refresh_ledger_text(cx);
        self.project(cx);
        cx.notify();
    }
    pub fn frame(&self, cx: &App) -> TreeFrame {
        self.tree.read(cx).frame()
    }
    pub fn status(&self) -> &str {
        &self.status
    }
    /// The detail line under the status: the fault of the last request, with the host's reason
    /// when it gave one, or the reason the engine reported; in the panel's language.
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }
}
impl Render for BenchPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let mut files = div().flex().flex_wrap();
        let mut controls = div().flex().flex_wrap();
        let mut safe = None;
        let view = cx.weak_entity();
        let ledger_button = hbs_ui::Button::new(
            "bench-read-ledger",
            lang.label("Reread energization ledger", "통전 기록부 다시 읽기"),
            &self.ledger_focus,
            self.look.clone(),
        )
        .disabled(!matches!(self.machine_root, Some(Ok(_))))
        .on_activate(move |_, cx| {
            let _ = view.update(cx, |panel, cx| panel.read_ledger(cx));
        });
        for (i, (action, id, text)) in BenchAction::items(lang).iter().copied().enumerate() {
            let this = cx.weak_entity();
            let button = hbs_ui::Button::new(id, text, &self.focus[i], self.look.clone())
                .disabled(!self.enabled[i])
                .unavailable(self.reasons[i].clone())
                .on_activate(move |_, cx| {
                    let _ = this.update(cx, |panel, cx| {
                        if panel.enabled[i] {
                            cx.emit(action)
                        }
                    });
                });
            if action == BenchAction::MakeSafe {
                let reason = hbs_ui::painted_text(self.safe_label.clone())
                    .flex_1()
                    .min_w_0();
                safe = Some(
                    div()
                        .w_full()
                        .flex_none()
                        .flex()
                        .flex_col()
                        .items_start()
                        .child(button)
                        .when(!self.enabled[i], |d| {
                            d.child(
                                div()
                                    .w_full()
                                    .flex()
                                    .items_start()
                                    .gap(gpui::px(style.metrics.space()))
                                    .text_size(gpui::px(style.metrics.ui_font_size()))
                                    .child(Icon::Info.draw(
                                        style.theme,
                                        hbs_ui::theme::Token::IconMuted,
                                        style.metrics,
                                    ))
                                    .child(reason),
                            )
                        }),
                );
            } else if matches!(
                action,
                BenchAction::Setup | BenchAction::PickDocument | BenchAction::OpenDocument
            ) {
                files = files.child(button);
            } else {
                controls = controls.child(button);
            }
        }
        // Every state line has its icon beside its words (ux.md 3, FR-UXB-10).
        let look = &self.look;
        let ledger_severity = self.ledger_severity;
        div()
            .id("bench-panel")
            .size_full()
            .min_w_0()
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .children(state_label(
                self.status.clone(),
                severity_style(self.status_severity),
                look,
            ))
            .children(safe)
            .children(self.permits.iter().cloned().map(hbs_ui::painted_text))
            .children(
                self.countdown
                    .clone()
                    .and_then(|c| state_label(c, (Icon::Warning, StatusTone::Warning), look)),
            )
            .children(self.detail.clone().and_then(|d| {
                let style = if self.detail_fault {
                    (Icon::Error, StatusTone::Error)
                } else {
                    (Icon::Warning, StatusTone::Warning)
                };
                state_label(d, style, look)
            }))
            .children(state_label(
                self.ledger_status.clone(),
                ledger_severity.map_or((Icon::Search, StatusTone::Info), severity_style),
                look,
            ))
            .child(
                style
                    .section(lang.label("Bench configuration", "벤치 구성"))
                    .child(files.child(ledger_button)),
            )
            .child(controls)
            .child(
                style
                    .section(lang.label("Devices", "장비"))
                    .flex_1()
                    .min_h(gpui::px(
                        style.metrics.row_height() + style.metrics.tree_row_height(),
                    ))
                    .child(self.tree.clone()),
            )
    }
}

#[cfg(test)]
#[path = "../tests/panel/mod.rs"]
mod tests;

/// The icon and tone of a status of the given severity (FR-UXB-10).
pub(crate) fn severity_style(severity: hbs_station::Severity) -> (Icon, StatusTone) {
    match severity {
        hbs_station::Severity::Info => (Icon::Info, StatusTone::Info),
        hbs_station::Severity::Success => (Icon::Success, StatusTone::Success),
        hbs_station::Severity::Warning => (Icon::Warning, StatusTone::Warning),
        hbs_station::Severity::Error => (Icon::Error, StatusTone::Error),
    }
}
/// A state line drawn by the kit's status label: icon and words. A blank line draws nothing.
pub(crate) fn state_label(
    text: SharedString,
    (icon, tone): (Icon, StatusTone),
    look: &Entity<UiAppearance>,
) -> Option<gpui::AnyElement> {
    hbs_ui::StatusLabel::new(text, icon, tone, look.clone())
        .ok()
        .map(|label| div().min_w_0().flex_none().child(label).into_any_element())
}
/// The language of the model's and the station's texts for the window's language.
pub(crate) fn model_language(lang: hbs_ui::UiLanguage) -> hbs_workspace::Language {
    lang.select(
        hbs_workspace::Language::English,
        hbs_workspace::Language::Korean,
    )
}
fn bench_labels(lang: hbs_ui::UiLanguage) -> hbs_station::BenchLabels {
    match lang {
        hbs_ui::UiLanguage::English => |en, _| en,
        hbs_ui::UiLanguage::Korean => |_, ko| ko,
    }
}
