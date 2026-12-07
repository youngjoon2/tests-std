//! The bench panel projects engine observations outside paint (contract 38).
mod approval;
mod editor;
mod evidence;
mod found;
pub mod ledger;
mod permit_list;
mod run_confirm;
mod setup;
pub use approval::{ApprovalClosed, ApprovalDialog, ApprovalPurpose, ConnectionReview};
pub use permit_list::{
    PermitListDialog, PermitListEvent, PermitRead, permit_failure_in, permit_header_in,
    permit_line_in,
};
pub use run_confirm::{
    BENCH_RERUN_TITLE, BENCH_RUN_TITLE, BenchRunAnswer, BenchRunConfirmation, BenchRunOrigin,
    BenchRunRequest, BenchRunSelection,
};
pub use setup::{BenchSetupWizard, SetupField, SetupMode, SetupStep, SetupWizardEvent};
mod rows;
pub use editor::{
    AddDeviceRefusal, BenchEditor, BenchEditorEvent, BenchEditorServices, BenchPageAction,
    BenchPageChoice,
};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, div, prelude::*,
};
use hbs_station::{BenchObservation, BenchPhase, BenchSnapshot, Known, Station, StationEvent};
use hbs_ui::{
    StatusTone, UiAppearance,
    icons::Icon,
    metrics::KeyWidth,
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
            (Self::Arm, "bench-arm", lang.label("Arm…", "무장…")),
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
                "waiting for a bench reply",
                "벤치 요청의 응답을 기다리는 중",
            )
        } else if s.stale || s.selection_changed {
            hbs_ui::UiPhrase::new(
                "the current bench state is unknown",
                "현재 벤치 상태를 확인할 수 없음",
            )
        } else if needs_none && s.connection.is_some() {
            hbs_ui::UiPhrase::new("a bench is connected", "벤치가 연결되어 있음")
        } else if !needs_none && s.connection.is_none() {
            hbs_ui::UiPhrase::new("disconnected", "연결 안 됨")
        } else {
            hbs_ui::UiPhrase::new(
                "not possible in the current bench state",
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
    ledger_value: SharedString,
    /// The icon of the ledger line; `None` while it is searched for.
    ledger_severity: Option<hbs_station::Severity>,
    ledger_read: Option<gpui::Task<()>>,
    bench_file: Option<Arc<std::path::Path>>,
    profile_file: Option<Arc<std::path::Path>>,
    role_types:
        Option<Arc<Result<hbs_workspace::BenchRolesProfile, hbs_schema::language::LocalizedText>>>,
    /// The selected bench's saved declarations with this PC's local layer over them and the
    /// layer of each device's values (ADR 0057).
    declaration:
        Option<Arc<Result<hbs_workspace::LayeredBench, hbs_schema::language::LocalizedText>>>,
    declaration_read: Option<gpui::Task<()>>,
    bindings: Vec<gpui::Subscription>,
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
    /// The idle limit's line as a value: worded when drawn, so a language change leaves no
    /// line in the language before (review I9).
    countdown: Option<IdleCountdown>,
    clock: Option<(std::time::Instant, hbs_station::BenchIdleTime)>,
    tick: Option<gpui::Task<()>>,
    /// The panel's scroll place and its vertical bar: a low dock, a large UI size or the lines of
    /// a countdown, a permit and a reason make the panel taller than its region (BB3-UI F1).
    scroll: gpui::ScrollHandle,
    bar: hbs_ui::scrollbar::Scrollbar,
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
                p.refresh_ledger_text(cx);
            }
        })
        .detach();
        let scroll = gpui::ScrollHandle::new();
        let mut panel = Self {
            machine_root,
            station: station.clone(),
            ledger: None,
            ledger_searching: false,
            recovery: None,
            ledger_value: lang.label("Searching", "찾는 중").into(),
            ledger_severity: None,
            ledger_read: None,
            bench_file: None,
            declaration: None,
            role_types: None,
            profile_file: None,
            declaration_read: None,
            bindings: Vec::new(),
            tree,
            look,
            focus: std::array::from_fn(|i| hbs_ui::focus_handle(tab_index + 1 + i as isize, cx)),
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
            bar: hbs_ui::scrollbar::Scrollbar::new(
                hbs_ui::scrollbar::ScrollAxis::Vertical,
                scroll.clone(),
            ),
            scroll,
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
    /// Binds the panel to the saved declarations of the selected bench. A save of that
    /// document refreshes the declarations even when the selection stays the same.
    pub fn bind_context(
        &mut self,
        context: &Entity<hbs_workspace::WorkspaceContext>,
        documents: &Entity<hbs_workspace::Documents>,
        cx: &mut Context<Self>,
    ) {
        self.bindings = vec![
            cx.subscribe(context, |p, _, event: &hbs_workspace::ContextEvent, cx| {
                let hbs_workspace::ContextEvent::Changed(s) = event;
                if p.bench_file != s.bench || p.profile_file != s.dut {
                    p.profile_file = s.dut.clone();
                    p.bench_file = s.bench.clone();
                    p.read_declaration(cx);
                }
            }),
            cx.subscribe(
                documents,
                |p, docs, event: &hbs_workspace::DocumentEvent, cx| {
                    // A saved local layer of a bench (ADR 0057) changes the selected bench's
                    // values as its own file does.
                    if let hbs_workspace::DocumentEvent::Saved { id, .. } = event
                        && docs.read(cx).snapshot(*id).is_some_and(|s| {
                            Some(s.path.as_ref()) == p.bench_file.as_deref()
                                || p.bench_file.is_some()
                                    && hbs_workspace::kind_of(&s.path)
                                        == hbs_workspace::FileKind::BenchLocal
                                || p.profile_file.is_some()
                                    && hbs_workspace::kind_of(&s.path)
                                        == hbs_workspace::FileKind::DutProfile
                        })
                    {
                        p.read_declaration(cx);
                    }
                },
            ),
        ];
        self.profile_file = context.read(cx).snapshot().dut.clone();
        self.bench_file = context.read(cx).snapshot().bench.clone();
        self.read_declaration(cx);
    }
    /// Name declared by the selected bench, or its selected filename while no declaration is readable.
    pub fn header_subtitle(&self) -> Option<SharedString> {
        if let Some(Ok(layered)) = self.declaration.as_deref() {
            return Some(layered.bench.name.as_str().to_owned().into());
        }
        Some(
            self.bench_file
                .as_ref()?
                .file_name()?
                .to_string_lossy()
                .into_owned()
                .into(),
        )
    }
    /// Reads the selected bench's saved declarations again: this PC's local layer of a bench
    /// was written outside a document (the bench page's 「이 PC」 section, ADR 0057).
    pub fn local_layer_written(&mut self, cx: &mut Context<Self>) {
        if self.bench_file.is_some() {
            self.read_declaration(cx);
        }
    }
    fn read_declaration(&mut self, cx: &mut Context<Self>) {
        self.declaration_read = None;
        self.declaration = None;
        self.role_types = None;
        self.project(cx);
        cx.notify();
        let Some(path) = self.bench_file.clone() else {
            return;
        };
        let profile = self.profile_file.clone();
        let read = cx.background_spawn(async move {
            (
                hbs_workspace::saved_bench_declaration(&path),
                profile.map(|p| Arc::new(hbs_workspace::saved_bench_roles(&p))),
            )
        });
        self.declaration_read = Some(cx.spawn(async move |panel, cx| {
            let (declaration, roles) = read.await;
            let declaration = Arc::new(declaration);
            let _ = panel.update(cx, |p, cx| {
                p.role_types = roles;
                p.declaration = Some(declaration);
                p.project(cx);
                cx.notify();
            });
        }));
    }
    fn refresh(&mut self, snapshot: &BenchSnapshot, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        self.status = snapshot.status_in(crate::bench_labels(lang)).into();
        self.status_severity = snapshot.status_severity();
        self.permits = snapshot
            .permits
            .iter()
            .filter(|_| {
                snapshot
                    .current_observation()
                    .is_some_and(|o| o.state == Known::Known(BenchPhase::Armed))
            })
            .map(|p| {
                let mut line = approval::permit_line(lang, p);
                // UXR-W3I: a permit the engine answered as revoked in this app run says so; the
                // line stays, as the fact that it was issued.
                if snapshot
                    .pc_permits
                    .revoked
                    .iter()
                    .any(|id| id.as_ref() == p.id)
                {
                    line.push_str(lang.label(" · Revoked", " · 거둠"));
                }
                line.into()
            })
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
                .current_observation()
                .filter(|r| !r.closed && r.state == Known::Known(BenchPhase::Armed))
                .map(|_| IdleCountdown::Unknown);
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
        self.tick = None;
        self.countdown = None;
        let Some((received, sample)) = self.clock else {
            return;
        };
        let interval =
            std::time::Duration::from_nanos(sample.deadline_ns.saturating_sub(sample.observed_ns));
        let left = interval.saturating_sub(now.saturating_duration_since(received));
        self.countdown = Some(if left.is_zero() {
            IdleCountdown::Reached
        } else {
            IdleCountdown::Left {
                seconds: left.as_secs() + u64::from(left.subsec_nanos() != 0),
            }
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
        let declaration = self.declaration.clone();
        let roles = self.role_types.clone();
        let work = cx.background_spawn(async move {
            let mut rows = Rows::prepare(lang, report.as_deref(), &collapsed);
            if let Some(declaration) = declaration.as_deref() {
                rows.add_declaration(declaration, roles.as_deref());
            }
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
        let searching: (SharedString, Option<Severity>) =
            (lang.label("Searching", "찾는 중").into(), None);
        (self.ledger_value, self.ledger_severity) = match (&self.machine_root, &self.ledger) {
            _ if self.ledger_searching => searching,
            (None, _) => (
                lang.label(
                    "Unavailable (no store location)",
                    "쓸 수 없음(저장소 위치 없음)",
                )
                .into(),
                Some(Severity::Warning),
            ),
            // No ledger can be read at a store location that is itself an error: its own words.
            (Some(Err(error)), _) => {
                let error = error.message_in(model_language(lang));
                (
                    hbs_ui::ui_format!(lang, "Unavailable ({error})", "쓸 수 없음({error})").into(),
                    Some(Severity::Warning),
                )
            }
            (_, None) => searching,
            (_, Some(LedgerReading::Failed(read))) => {
                let why = lang.select(&read.english, &read.korean);
                (
                    hbs_ui::ui_format!(lang, "Unavailable ({why})", "쓸 수 없음({why})").into(),
                    Some(Severity::Warning),
                )
            }
            (_, Some(LedgerReading::Read(channels))) => (
                {
                    let count = channels.len();
                    let noun = hbs_ui::english_noun(count, "channel", "channels");
                    hbs_ui::ui_format!(lang, "Last read: {count} {noun}", "마지막 조회 {count}채널")
                }
                .into(),
                Some(if channels.is_empty() {
                    Severity::Info
                } else {
                    Severity::Warning
                }),
            ),
        };
    }
    /// The ledger line's words for its status selector (`status:<icon>:<words>`): `통전 기록부 ·
    /// <value>`. Made when a windowless test asks, not each time the value changes: nothing else
    /// reads them (BB3-UI F9).
    fn ledger_line(&self, lang: hbs_ui::UiLanguage) -> String {
        format!(
            "{} · {}",
            lang.label("Energization ledger", "통전 기록부"),
            self.ledger_value
        )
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
    /// The idle limit's line while the bench is armed: the countdown made from the engine's
    /// clock sample, `유휴 한계 도달 · 엔진 관찰 대기`, or `유휴 한계 · 남은 시간 알 수 없음`; `None`
    /// while it is not armed. The status bar shows the same words (package UXR-FLOW).
    pub fn countdown(&self) -> Option<IdleCountdown> {
        self.countdown
    }
    /// What is left of the idle limit by the engine's clock sample, as the countdown counts it;
    /// `None` without a sample.
    pub fn idle_left(&self, now: std::time::Instant) -> Option<std::time::Duration> {
        let (received, sample) = self.clock?;
        let interval =
            std::time::Duration::from_nanos(sample.deadline_ns.saturating_sub(sample.observed_ns));
        Some(interval.saturating_sub(now.saturating_duration_since(received)))
    }
    /// The detail line under the status: the fault of the last request, with the host's reason
    /// when it gave one, or the reason the engine reported; in the panel's language.
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }
}
/// The idle limit's line while the bench is armed (package UXR-FLOW), as a value: the panel, the
/// status bar's signal and the notice word it in the language of the moment (review I9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdleCountdown {
    /// About this many seconds are left by the engine's clock sample (rounded up).
    Left { seconds: u64 },
    /// The sample's interval has run out; the engine's next observation says what happened.
    Reached,
    /// Armed, with no clock sample of the engine.
    Unknown,
}

impl IdleCountdown {
    /// The line in `lang`.
    pub fn text_in(self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            IdleCountdown::Left { seconds } => hbs_ui::ui_format!(
                lang,
                "About {} s until idle limit · Engine clock",
                "유휴 한계까지 약 {}초 · 엔진 시계 기준",
                seconds
            ),
            IdleCountdown::Reached => lang
                .label(
                    "Idle limit reached · Awaiting engine observation",
                    "유휴 한계 도달 · 엔진 관찰 대기",
                )
                .into(),
            IdleCountdown::Unknown => lang
                .label(
                    "Idle limit · Time remaining unknown",
                    "유휴 한계 · 남은 시간 알 수 없음",
                )
                .into(),
        }
    }
}

impl Render for BenchPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        // The mock's bench panel (package FU3-UI, owner check 3): the Bench section, the
        // buttons and the safety lines in `padding: 10px 12px` with gaps of 10, a key column of
        // 84; the device list below them runs to the panel's edges under its rule.
        let gap = style.metrics.gap(hbs_ui::metrics::Space::Gap);
        let mut controls = div()
            .flex()
            .flex_wrap()
            .gap(gpui::px(style.metrics.space()));
        let mut safe = None;
        let mut safety_disabled = false;
        for (i, (action, id, text)) in BenchAction::items(lang).into_iter().enumerate() {
            if !matches!(
                action,
                BenchAction::Discover
                    | BenchAction::Connect
                    | BenchAction::Arm
                    | BenchAction::MakeSafe
            ) && !(action == BenchAction::Keep && self.countdown.is_some())
            {
                continue;
            }
            let this = cx.weak_entity();
            let button = hbs_ui::Button::new(id, text, &self.focus[i], self.look.clone())
                .disabled(!self.enabled[i])
                .unavailable(self.reasons[i].clone())
                .on_activate(move |_, cx| {
                    let _ = this.update(cx, |p, cx| {
                        if p.enabled[i] {
                            cx.emit(action)
                        }
                    });
                });
            if action == BenchAction::MakeSafe {
                safety_disabled = !self.enabled[i];
                safe = Some(
                    div().w_full().child(
                        button
                            .icon(Icon::Shield)
                            .full_width_with_shortcut("Ctrl+Shift+F12"),
                    ),
                );
            } else {
                controls = controls.child(button);
            }
        }
        let look = &self.look;
        let file: SharedString = self.bench_file.as_deref().map_or_else(
            || lang.label("Not selected", "선택 안 됨").into(),
            |p| {
                p.file_name()
                    .unwrap_or(p.as_os_str())
                    .to_string_lossy()
                    .into_owned()
                    .into()
            },
        );
        let (icon, _) = self
            .ledger_severity
            .map_or((Icon::Search, StatusTone::Info), severity_style);
        let ledger = div()
            .debug_selector(|| format!("status:{}:{}", icon.file_name(), self.ledger_line(lang)))
            .flex()
            .min_w_0()
            .items_center()
            .gap(gpui::px(style.metrics.space()))
            .child(icon.draw(style.theme, hbs_ui::theme::Token::IconMuted, style.metrics))
            .child(hbs_ui::TruncatedLabel::new(
                "bench-ledger-value",
                self.ledger_value.clone(),
                look.clone(),
            ));
        let summary = style
            .section_with_info(
                lang.label("Bench", "벤치"),
                style.info_mark(
                    "bench-summary-info",
                    lang.label(
                        "The bench file maps DUT roles to devices and channels.",
                        "벤치 파일은 DUT 역할을 장치와 채널에 연결한다.",
                    ),
                    look.clone(),
                ),
            )
            .debug_selector(|| "bench-summary".into())
            .child(style.section_row_with_label_width(
                lang.label("Bench file", "벤치 파일"),
                hbs_ui::TruncatedLabel::new("bench-file-value", file, look.clone()),
                KeyWidth::Narrow,
            ))
            .child(style.section_row_with_label_width(
                lang.label("State", "상태"),
                div().children(state_label(
                    self.status.clone(),
                    severity_style(self.status_severity),
                    look,
                )),
                KeyWidth::Narrow,
            ))
            .child(style.section_row_with_label_width(
                lang.label("Ledger", "통전 기록부"),
                ledger,
                KeyWidth::Narrow,
            ));
        let top = div()
            .debug_selector(|| "bench-panel-top".into())
            .flex()
            .flex_col()
            .flex_shrink_0()
            .min_w_0()
            // The section stands at the section margin, so its words are on the start line
            // with the buttons and lines under it (review L2).
            .px(style.metrics.start_line())
            .py(gap)
            .gap(gap)
            .child(
                div()
                    .mx(style.section_margin() - style.metrics.start_line())
                    .child(summary),
            )
            .child(controls)
            .children(safe)
            .when(safety_disabled, |d| {
                d.child(
                    div()
                        .flex()
                        .min_w_0()
                        .items_center()
                        .gap(gpui::px(style.metrics.space()))
                        .child(Icon::Info.draw(
                            style.theme,
                            hbs_ui::theme::Token::IconMuted,
                            style.metrics,
                        ))
                        .child(
                            hbs_ui::TruncatedLabel::new(
                                "bench-safe-reason",
                                self.safe_label.clone(),
                                look.clone(),
                            )
                            .secondary()
                            .color(hbs_ui::theme::Token::TextMuted),
                        ),
                )
            })
            .children(self.permits.iter().cloned().map(hbs_ui::painted_text))
            .children(self.countdown.and_then(|c| {
                state_label(
                    c.text_in(lang).into(),
                    (Icon::Warning, StatusTone::Warning),
                    look,
                )
            }))
            .children(self.detail.clone().and_then(|d| {
                state_label(
                    d,
                    if self.detail_fault {
                        (Icon::Error, StatusTone::Error)
                    } else {
                        (Icon::Warning, StatusTone::Warning)
                    },
                    look,
                )
            }));
        // A panel taller than its region scrolls with the kit's bar (BB3-UI F1, `ux.md` 4).
        div()
            .relative()
            .size_full()
            .min_w_0()
            .child(
                div()
                    .id("bench-panel")
                    .debug_selector(|| "bench-panel".into())
                    .size_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(top)
                    .child(
                        div()
                            .debug_selector(|| "bench-device-list".into())
                            .flex_1()
                            .min_h(gpui::px(
                                style.metrics.row_height() + style.metrics.tree_row_height(),
                            ))
                            .border_t_1()
                            .border_color(style.theme.color(hbs_ui::theme::Token::BorderVariant))
                            .child(self.tree.clone()),
                    ),
            )
            .child(self.bar.element(style))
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

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_bench_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(
            env!("CARGO_MANIFEST_DIR"),
            &[
                // the approval dialog's list height
                "APPROVAL_LIST_HEIGHT",
                // the connection review's list height
                "CONNECTION_LIST_HEIGHT_REM",
                // the setup dialog's width
                "SETUP_WIDTH",
                // the setup dialog's greatest height
                "SETUP_HEIGHT_REM",
                // the permit list's height
                "PERMIT_LIST_HEIGHT_REM",
                // the permit list dialog's width
                "PERMIT_DIALOG_WIDTH",
            ],
        );
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
