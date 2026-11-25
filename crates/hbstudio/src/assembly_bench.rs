//! Bench operations and window closure share the resident engine and its observed session.
use super::{Assembly, finder::FinderKind, folder_root};
use crate::NoticeLevel;
use gpui::{AppContext, Context, Entity, SharedString, Subscription};
use hbs_shell::{BenchCloseRequest, FinderEvent, FinderId, FinderItem, FinderSpec, OneLine, Shell};
use hbs_station::{BenchFiles, BenchRequest, DiscoveryQuery, SessionState, Station, StationEvent};
use hbs_ui::modal::Modal;
use hbs_view_bench::{
    ApprovalDialog, ApprovalPurpose, BenchAction, BenchEditor, BenchPageAction, BenchPanel,
    ConnectionReview,
};
use hbs_workspace::{ContextEvent, NavTarget};
use std::{path::Path, sync::Arc};
/// The finder of the bench panel's [Discover]: the drivers and transports to discover with.
const DISCOVERY_FINDER: &str = "hbstudio.bench.discover-pick";
/// Words made in the window's language when they are shown.
type Wording = Box<dyn Fn(hbs_ui::UiLanguage) -> String>;
#[derive(Clone)]
pub(super) enum PathPurpose {
    Folder,
    Document,
    Import,
    ImportDestination(std::path::PathBuf, Option<std::path::PathBuf>),
    Export(
        hbs_workspace::DocumentId,
        hbs_workspace::scenario_file::Format,
    ),
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum InspectStep {
    Reading,
    Engine,
    Sent,
}
struct Inspection {
    generation: u64,
    connect: bool,
    step: InspectStep,
    files: Option<BenchFiles>,
}
/// A press of [Connect] or [Run preflight] that waits for the DUT or bench a finder asks for
/// (FX-WIZ, FR-UXB-20): the choice goes on with the press, a dismissal ends it.
struct Resume {
    connect: bool,
    scope: Option<hbs_station::monitor::ManualBinding>,
    asked: FinderKind,
}
/// One row of the discovery finder: the query, and the pack state that refuses its driver.
#[derive(Clone)]
struct DiscoveryChoice {
    query: DiscoveryQuery,
    refused: Option<[&'static str; 2]>,
}
#[derive(Default)]
pub(super) struct BenchRuntime {
    pub(super) change: Option<super::selection::WiringChange>,
    path: Option<PathPurpose>,
    inspection: Option<Inspection>,
    review: Option<Entity<ConnectionReview>>,
    close_target: Option<(u64, u64)>,
    close: Option<BenchCloseRequest>,
    resume: Option<Resume>,
    /// The rows of the discovery finder on screen.
    discovery_choices: Vec<DiscoveryChoice>,
    /// The discovery chosen while no engine session was ready to take it.
    discovery: Option<DiscoveryQuery>,
}
impl Assembly {
    pub fn bench_panel(&self) -> Option<Entity<BenchPanel>> {
        self.parts.bench.borrow().clone()
    }
    pub(super) fn register_bench_events(
        &self,
        shell: &Entity<Shell>,
        cx: &mut Context<Self>,
    ) -> Vec<Subscription> {
        let mut events = vec![
            cx.subscribe(shell, |this, _, pick: &hbs_shell::ContextChoice, cx| {
                this.pick_context(*pick, cx)
            }),
            cx.subscribe(&self.models.station, |this, _, event: &StationEvent, cx| {
                if let StationEvent::Changed(_) = event {
                    this.bench_changed(cx);
                }
            }),
            cx.subscribe(
                &self.models.context,
                |this, _, ContextEvent::Changed(value), cx| {
                    this.refresh_choices(cx);
                    this.models.station.update(cx, |s, cx| {
                        s.select_bench_files(value.dut.as_deref(), value.bench.as_deref(), cx)
                    });
                    if this
                        .bench
                        .inspection
                        .as_ref()
                        .is_some_and(|p| p.generation != value.generation)
                    {
                        this.bench.inspection = None;
                        this.translated_notice(
                            NoticeLevel::Warning,
                            |lang| lang.label("Preflight is stale", "사전 점검이 낡음"),
                            cx,
                        );
                    }
                },
            ),
            cx.subscribe(shell, |this, _, request: &BenchCloseRequest, cx| {
                let snapshot = this.models.station.read(cx).snapshot();
                let bench = &snapshot.bench;
                if bench.window_close_session() != Some(request.session()) {
                    return;
                }
                this.bench.close = Some(request.clone());
                if matches!(
                    snapshot.session,
                    SessionState::Ended(_) | SessionState::ControlEnded(_)
                ) {
                    this.review_bench_close(
                        [
                            "Unavailable (no open engine session)",
                            "쓸 수 없음(열린 엔진 세션 없음)",
                        ],
                        cx,
                    );
                    return;
                }
                if bench.connection.is_none() {
                    this.review_bench_close(["Last bench observation", "마지막 벤치 관찰"], cx);
                    return;
                }
                if let Err(e) = this
                    .models
                    .station
                    .update(cx, |s, cx| s.request_bench(BenchRequest::Close, cx))
                {
                    if matches!(e, hbs_station::StationError::NoSession) {
                        this.review_bench_close(
                            [
                                "Unavailable (no open engine session)",
                                "쓸 수 없음(열린 엔진 세션 없음)",
                            ],
                            cx,
                        );
                    } else {
                        let lang = crate::text::model_language(this.parts.look().language);
                        this.finish_bench_close(Err(e.message_in(lang)), cx);
                    }
                }
            }),
        ];
        if let Some(panel) = self.bench_panel() {
            events.push(cx.subscribe(&panel, |this, _, action: &BenchAction, cx| {
                this.bench_action(*action, cx)
            }));
        }
        // After the assembly's own handling of the same answer (its subscription is older):
        // the discovery finder's choice, and a press waiting for a DUT or bench.
        events.push(cx.subscribe(shell, |this, _, event: &FinderEvent, cx| {
            this.bench_finder_event(event, cx)
        }));
        // Every bench page (a bench file's field view, made with its tab) asks for the panel's
        // actions through the same handling as the panel (FX-WIZ, FR-UXA-46).
        let weak = cx.weak_entity();
        events.push(cx.observe_new(
            move |_: &mut BenchEditor, _, cx: &mut Context<BenchEditor>| {
                let weak = weak.clone();
                cx.subscribe_self(move |_, request: &BenchPageAction, cx| {
                    let request = *request;
                    let _ = weak.update(cx, |this, cx| this.bench_page_action(request, cx));
                })
                .detach();
            },
        ));
        self.announce_left_energized(cx);
        events
    }
    /// At start, the energization ledger's channels left by an earlier session are named in a
    /// notice, with what to do: the bench panel lists them too, but only once it is opened
    /// (FR-GAP-12). A ledger that cannot be read says so.
    fn announce_left_energized(&self, cx: &mut Context<Self>) {
        let root = match &self.models.machine_root {
            Some(Ok(root)) => root.clone(),
            _ => return,
        };
        let read = cx.background_spawn(async move { hbs_workspace::energize_channels(&root) });
        cx.spawn(async move |this, cx| {
            let result = read.await;
            let _ = this.update(cx, |this, cx| match result {
                Ok(channels) if channels.is_empty() => {}
                Ok(channels) => this.translated_notice(
                    NoticeLevel::Warning,
                    |lang| {
                        let word = hbs_schema::language::StatusWord::MayStillBeEnergized
                            .label_with(lang.labels());
                        let names = channels
                            .iter()
                            .map(|key| {
                                hbs_ui::ui_format!(
                                    lang,
                                    "Bench {} · Device {} · Endpoint {} · Channel {} · Role {}",
                                    "벤치 {} · 장비 {} · 끝점 {} · 채널 {} · 역할 {}",
                                    key.bench.as_str(),
                                    key.device.as_str(),
                                    key.endpoint.as_str(),
                                    key.channel,
                                    key.role.as_str()
                                )
                            })
                            .collect::<Vec<_>>()
                            .join("; ");
                        hbs_ui::ui_format!(
                            lang,
                            "{word} · {names} · Connect the bench and make it safe, or check the devices directly",
                            "{word} · {names} · 벤치를 연결해 안전 상태로 보내거나 장비를 직접 확인하세요"
                        )
                    },
                    cx,
                ),
                Err(error) => this.translated_notice(
                    NoticeLevel::Warning,
                    |lang| {
                        let error = error.message_in(crate::text::model_language(lang));
                        hbs_ui::ui_format!(
                            lang,
                            "Energization ledger · Unavailable ({error})",
                            "통전 기록부 · 쓸 수 없음({error})"
                        )
                    },
                    cx,
                ),
            });
        })
        .detach();
    }
    /// The status bar button, Ctrl+Shift+F12 and the bench panel's button: a request that
    /// cannot go is not dropped silently. The notice gives the reason the bench panel gives, and
    /// when no engine session carries the request, that the devices are to be checked directly
    /// (FR-UXB-5).
    pub(super) fn make_safe(&mut self, cx: &mut Context<Self>) {
        let snap = self.models.station.read(cx).snapshot();
        if snap.bench.can_request_safety() {
            self.bench_request(BenchRequest::MakeSafe, cx);
            return;
        }
        let unreachable = !matches!(
            snap.bench.pending,
            Some(hbs_station::BenchOperation::MakeSafe | hbs_station::BenchOperation::Close)
        );
        self.translated_notice(
            NoticeLevel::Warning,
            move |lang| {
                let reason = snap
                    .bench
                    .safety_request_unavailable_in(crate::text::model_language(lang).labels())
                    .unwrap_or_default();
                let mut text = hbs_ui::ui_format!(
                    lang,
                    "Make safe · Unavailable ({reason})",
                    "안전 상태로 · 쓸 수 없음({reason})"
                );
                if unreachable {
                    text.push_str(lang.label(
                        " · The request was not sent: check the devices directly",
                        " · 요청을 보내지 않음: 장비를 직접 확인하세요",
                    ));
                }
                text
            },
            cx,
        );
    }
    fn bench_request(&mut self, request: BenchRequest, cx: &mut Context<Self>) {
        if let Err(e) = self
            .models
            .station
            .update(cx, |s, cx| s.request_bench(request, cx))
        {
            self.error_notice(NoticeLevel::Warning, &e, cx);
        }
    }
    fn bench_action(&mut self, action: BenchAction, cx: &mut Context<Self>) {
        if !action.enabled(&self.models.station.read(cx).snapshot().bench) {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Unavailable in the current bench state",
                        "현재 벤치 상태에서 쓸 수 없음",
                    )
                },
                cx,
            );
            return;
        }
        match action {
            BenchAction::Close => self.bench_request(BenchRequest::Close, cx),
            BenchAction::MakeSafe => self.make_safe(cx),
            BenchAction::Keep => self.bench_request(BenchRequest::Keep, cx),
            BenchAction::Setup => {
                let p = self.models.project.read(cx).state();
                if let Some(root) = folder_root(&p) {
                    self.setup_at(root, cx);
                } else {
                    self.welcome_action(hbs_view_welcome::WelcomeAction::SetUpBench, cx);
                }
            }
            // Discovery only: the addresses a driver finds on a transport (FR-UXB-20).
            BenchAction::Discover => self.discovery_finder(cx),
            BenchAction::PickDocument => self.show_finder(FinderKind::Bench, cx),
            BenchAction::OpenDocument => {
                if let Some(path) = self.models.context.read(cx).snapshot().bench.clone() {
                    self.open_document(&path, NavTarget::Start, cx);
                } else {
                    self.show_finder(FinderKind::Bench, cx);
                }
            }
            BenchAction::Arm | BenchAction::IssuePermit => self.approval(
                if action == BenchAction::Arm {
                    ApprovalPurpose::Arm
                } else {
                    ApprovalPurpose::Permit
                },
                cx,
            ),
            BenchAction::Connect | BenchAction::Preflight => {
                self.inspect(action == BenchAction::Connect, cx)
            }
        }
    }
    fn inspect(&mut self, connect: bool, cx: &mut Context<Self>) {
        self.inspect_with_scope(connect, None, cx);
    }
    pub(super) fn inspect_with_scope(
        &mut self,
        connect: bool,
        scope: Option<hbs_station::monitor::ManualBinding>,
        cx: &mut Context<Self>,
    ) {
        if self.bench.inspection.is_some() {
            return;
        }
        let context = self.models.context.read(cx).snapshot();
        let Some(dut) = context.dut.clone() else {
            self.ask(FinderKind::Dut, connect, scope, cx);
            return;
        };
        let Some(bench) = context.bench.clone() else {
            self.ask(FinderKind::Bench, connect, scope, cx);
            return;
        };
        let generation = context.generation;
        self.bench.inspection = Some(Inspection {
            generation,
            connect,
            step: InspectStep::Reading,
            files: None,
        });
        let work =
            cx.background_spawn(async move { hbs_workspace::saved_bench_files(&bench, &dut) });
        cx.spawn(async move |this, cx| {
            let result = work.await.and_then(|(b, chain)| {
                Station::bench_files(
                    (&b.path, b.digest.hex()),
                    &chain
                        .iter()
                        .map(|i| (i.path.as_ref(), i.digest.hex()))
                        .collect::<Vec<_>>(),
                )
                .map(|mut files| {
                    files.manual = scope.map(Box::new);
                    files
                })
            });
            let _ = this.update(cx, |this, cx| {
                let Some(p) = this
                    .bench
                    .inspection
                    .as_mut()
                    .filter(|p| p.generation == generation && p.step == InspectStep::Reading)
                else {
                    return;
                };
                match result {
                    Ok(files) => {
                        p.files = Some(files);
                        p.step = InspectStep::Engine;
                        this.begin_inspect(cx);
                    }
                    Err(e) => {
                        this.bench.inspection = None;
                        this.translated_notice(
                            NoticeLevel::Error,
                            |l| e.text(crate::text::model_language(l)).to_owned(),
                            cx,
                        );
                    }
                }
            });
        })
        .detach();
    }
    fn begin_inspect(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self
            .bench
            .inspection
            .as_mut()
            .filter(|p| p.step == InspectStep::Engine)
        else {
            return;
        };
        let Some(files) = p.files.clone() else {
            return;
        };
        let snapshot = self.models.station.read(cx).snapshot();
        let r = match snapshot.session {
            SessionState::Idle | SessionState::Ended(_) => {
                self.models.station.update(cx, |s, cx| s.start_session(cx))
            }
            SessionState::Ready => {
                let dirty = self
                    .models
                    .documents
                    .read(cx)
                    .ids()
                    .into_iter()
                    .filter_map(|id| self.models.documents.read(cx).snapshot(id))
                    .any(|d| {
                        d.dirty
                            && std::iter::once(&files.bench)
                                .chain(&files.profile_chain)
                                .any(|i| Path::new(&i.path) == d.path.as_ref())
                    });
                if dirty {
                    self.bench.inspection = None;
                    self.translated_notice(
                        NoticeLevel::Warning,
                        |lang| {
                            lang.label(
                                "Unsaved · Bench or DUT profile",
                                "저장 안 됨 · 벤치 또는 DUT 프로필",
                            )
                        },
                        cx,
                    );
                    return;
                }
                p.step = InspectStep::Sent;
                self.models.station.update(cx, |s, cx| {
                    s.request_bench(BenchRequest::Preflight(files), cx)
                })
            }
            SessionState::Starting => return,
            _ => Err(hbs_station::StationError::SessionBusy),
        };
        if let Err(e) = r {
            self.bench.inspection = None;
            self.error_notice(NoticeLevel::Error, &e, cx);
        }
    }
    /// Asks for the missing DUT or bench with its finder; the choice goes on with the press
    /// (FX-WIZ, FR-UXB-20). A finder that does not come up leaves nothing waiting.
    fn ask(
        &mut self,
        kind: FinderKind,
        connect: bool,
        scope: Option<hbs_station::monitor::ManualBinding>,
        cx: &mut Context<Self>,
    ) {
        self.bench.resume = Some(Resume {
            connect,
            scope,
            asked: kind,
        });
        self.show_finder(kind, cx);
        // After the finder's own deferred opening.
        let weak = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = weak.update(cx, |this, cx| {
                if this
                    .shell
                    .as_ref()
                    .is_none_or(|shell| shell.read(cx).finder().is_none())
                {
                    this.bench.resume = None;
                }
            });
        });
    }
    /// A finder answered. The discovery finder's choice is discovered. A press waiting for the
    /// DUT or bench goes on once the choice is applied, with the same check the press had; a
    /// dismissal, another finder or a choice that did not apply ends it, and nothing is done.
    fn bench_finder_event(&mut self, event: &FinderEvent, cx: &mut Context<Self>) {
        let (finder, item) = match event {
            FinderEvent::Confirmed { finder, item } => (finder, Some(item)),
            FinderEvent::Dismissed { finder } => (finder, None),
        };
        if finder.as_str() == DISCOVERY_FINDER {
            let choices = std::mem::take(&mut self.bench.discovery_choices);
            if let Some(choice) = item
                .and_then(|i| i.parse::<usize>().ok())
                .and_then(|i| choices.get(i))
            {
                self.discover(choice.clone(), cx);
            }
            return;
        }
        let Some(resume) = self.bench.resume.take() else {
            return;
        };
        let asked = match resume.asked {
            FinderKind::Dut => &self.fixed.dut_finder,
            FinderKind::Bench => &self.fixed.bench_finder,
            FinderKind::File => return,
        };
        if finder != asked || item.is_none() {
            return;
        }
        let context = self.models.context.read(cx).snapshot();
        let chosen = match resume.asked {
            FinderKind::Dut => context.dut.is_some(),
            _ => context.bench.is_some(),
        };
        if chosen {
            self.resume_press(resume.connect, resume.scope, cx);
        }
    }
    /// A press goes on: the same check as when it was pressed, then the same inspection.
    fn resume_press(
        &mut self,
        connect: bool,
        scope: Option<hbs_station::monitor::ManualBinding>,
        cx: &mut Context<Self>,
    ) {
        let action = if connect {
            BenchAction::Connect
        } else {
            BenchAction::Preflight
        };
        if !action.enabled(&self.models.station.read(cx).snapshot().bench) {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Unavailable in the current bench state",
                        "현재 벤치 상태에서 쓸 수 없음",
                    )
                },
                cx,
            );
            return;
        }
        self.inspect_with_scope(connect, scope, cx);
    }
    /// A bench page's [Discover], [Identity check] or [Connect]: the panel's action. The page's
    /// file is the bench of a preflight or connection: chosen as the bench finder chooses it
    /// (the same human decision and its check), then the press goes on (FX-WIZ, FR-UXA-46).
    fn bench_page_action(&mut self, request: BenchPageAction, cx: &mut Context<Self>) {
        let action = request.action;
        if action == BenchAction::Discover
            || !action.enabled(&self.models.station.read(cx).snapshot().bench)
        {
            self.bench_action(action, cx);
            return;
        }
        let Some(path) = self
            .models
            .documents
            .read(cx)
            .snapshot(request.document)
            .map(|d| d.path.clone())
        else {
            return;
        };
        let chosen = |this: &Self, cx: &mut Context<Self>| {
            this.models.context.read(cx).snapshot().bench.as_deref() == Some(path.as_ref())
        };
        if !chosen(self, cx) {
            self.change_wiring(hbs_shell::ContextChoice::Bench, path.clone(), cx);
            if !chosen(self, cx) {
                return;
            }
        }
        self.bench_action(action, cx);
    }
    /// The bench panel's [Discover]: a finder of the drivers the registry declares, each with
    /// each of its transports; the choice is discovered. A driver whose pack this PC does not
    /// allow is listed with its pack state and refused.
    fn discovery_finder(&mut self, cx: &mut Context<Self>) {
        let ready = self
            .models
            .registries()
            .map(|r| r.read(cx).state())
            .and_then(|state| match state.as_ref() {
                hbs_workspace::RegistryState::Ready(ready) => Some(ready.clone()),
                _ => None,
            });
        let Some(ready) = ready else {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Discovery · Unavailable (registry not ready)",
                        "탐색 · 쓸 수 없음(레지스트리 준비 중)",
                    )
                },
                cx,
            );
            return;
        };
        let lang = self.parts.look().language;
        let model = crate::text::model_language(lang);
        let mut choices = Vec::new();
        let mut items = Vec::new();
        for driver in ready.bench_drivers() {
            for transport in &driver.transports {
                let label = OneLine::new(format!(
                    "{} · {}",
                    driver.driver.as_str(),
                    transport.as_str()
                ));
                let Some(label) = label else {
                    continue;
                };
                items.push(FinderItem {
                    id: choices.len().to_string().into(),
                    label,
                    detail: OneLine::new(driver.description(model)),
                });
                choices.push(DiscoveryChoice {
                    query: DiscoveryQuery {
                        driver: driver.driver.as_str().to_owned(),
                        transport: transport.as_str().to_owned(),
                    },
                    refused: (!driver.selectable()).then(|| {
                        [
                            hbs_workspace::Language::English,
                            hbs_workspace::Language::Korean,
                        ]
                        .map(|lang| driver.pack_status(lang))
                    }),
                });
            }
        }
        let (Some(id), Some(placeholder), Some(empty)) = (
            FinderId::new(DISCOVERY_FINDER),
            OneLine::new(lang.label("Driver and transport to discover", "탐색할 드라이버와 전송")),
            OneLine::new(lang.label("No driver and transport match", "맞는 드라이버와 전송 없음")),
        ) else {
            return;
        };
        let spec = FinderSpec {
            id,
            placeholder,
            empty,
            items: items.into(),
            pending: false,
            incomplete: None,
        };
        self.bench.discovery_choices = choices;
        // A palette command owns the main window until its dispatch returns.
        let weak = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = weak.update(cx, |this, cx| {
                let opened = this.in_main_window(cx, |shell, w, cx| {
                    shell.update(cx, |s, cx| s.open_finder(spec, w, cx))
                });
                if let Some(Err(error)) = opened {
                    this.bench.discovery_choices.clear();
                    this.error_notice(NoticeLevel::Warning, &error, cx);
                }
            });
        });
    }
    /// Discovers with the chosen driver and transport, starting the engine session when there
    /// is none, as the setup wizard does: the same request of the station. Nothing is opened.
    fn discover(&mut self, choice: DiscoveryChoice, cx: &mut Context<Self>) {
        if let Some(words) = choice.refused {
            self.translated_notice(
                NoticeLevel::Warning,
                move |lang| {
                    let reason = lang.select(words[0], words[1]);
                    hbs_ui::ui_format!(
                        lang,
                        "Discovery · Unavailable ({reason})",
                        "탐색 · 쓸 수 없음({reason})"
                    )
                },
                cx,
            );
            return;
        }
        self.bench.discovery = Some(choice.query);
        if matches!(
            self.models.station.read(cx).snapshot().session,
            SessionState::Idle | SessionState::Ended(_)
        ) && let Err(e) = self.models.station.update(cx, |s, cx| s.start_session(cx))
        {
            self.bench.discovery = None;
            self.error_notice(NoticeLevel::Error, &e, cx);
            return;
        }
        self.send_discovery(cx);
    }
    fn send_discovery(&mut self, cx: &mut Context<Self>) {
        if self.bench.discovery.is_none() {
            return;
        }
        match self.models.station.read(cx).snapshot().session {
            SessionState::Ready => {
                let Some(query) = self.bench.discovery.take() else {
                    return;
                };
                self.bench_request(BenchRequest::Discover(query), cx);
            }
            SessionState::Ended(_) | SessionState::ControlEnded(_) => {
                self.bench.discovery = None;
                self.translated_notice(
                    NoticeLevel::Error,
                    |lang| {
                        lang.label(
                            "The engine session for discovery has ended",
                            "탐색의 엔진 세션이 끝남",
                        )
                    },
                    cx,
                );
            }
            _ => {}
        }
    }
    fn bench_changed(&mut self, cx: &mut Context<Self>) {
        self.send_discovery(cx);
        let snap = self.models.station.read(cx).snapshot();
        let b = &snap.bench;
        let target = b.window_close_target();
        if target.is_some() && self.bench.close_target != target {
            self.bench.close = None;
        }
        if let Some(q) = self.bench.close.as_ref() {
            if matches!(
                snap.session,
                SessionState::Ended(_) | SessionState::ControlEnded(_)
            ) {
                self.review_bench_close(
                    [
                        "Unavailable (no open engine session)",
                        "쓸 수 없음(열린 엔진 세션 없음)",
                    ],
                    cx,
                );
            } else if b.close_confirmed(q.session()) {
                self.finish_bench_close(Ok(()), cx);
            } else if b
                .observation
                .as_ref()
                .is_some_and(|r| r.session == q.session() && r.closed)
                || b.pending.is_none()
            {
                self.review_bench_close(["Last bench observation", "마지막 벤치 관찰"], cx);
            }
        }
        self.publish_bench_status(cx);
        self.refresh_choices(cx);
        let Some(p) = &self.bench.inspection else {
            return;
        };
        if p.step == InspectStep::Engine {
            match snap.session {
                SessionState::Ready => self.begin_inspect(cx),
                SessionState::Ended(_) | SessionState::ControlEnded(_) => {
                    self.bench.inspection = None;
                    self.translated_notice(
                        NoticeLevel::Error,
                        |lang| {
                            lang.label(
                                "The engine session for preflight has ended",
                                "사전 점검의 엔진 세션이 끝남",
                            )
                        },
                        cx,
                    );
                }
                _ => (),
            }
        } else if p.step == InspectStep::Sent && b.pending.is_none() {
            let p = self.bench.inspection.take();
            if let Some(p) = p
                && p.connect
                && !b.preflight_stale
                && !b.stale
                && b.error.is_none()
                && let (Some(files), Some(report)) = (p.files, b.preflight.clone())
            {
                self.connection_review(files, report, cx);
            }
        }
    }
    fn review_bench_close(&mut self, reason: [&str; 2], cx: &mut Context<Self>) {
        let Some(q) = self.bench.close.take() else {
            return;
        };
        let snapshot = self.models.station.read(cx).snapshot();
        let b = &snapshot.bench;
        // The evidence in both languages, the order of `reason`: the shell shows the half of
        // its window's language.
        let languages = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean];
        let evidence =
            [0, 1].map(|i| b.close_review(languages[i].labels(), q.session(), reason[i]));
        if let Some(Err(e)) = self.in_main_window(cx, |shell, w, cx| {
            shell.update(cx, |s, cx| s.review_bench_close(&q, evidence, w, cx))
        }) {
            self.error_notice(NoticeLevel::Error, &e, cx);
        }
    }
    fn finish_bench_close(&mut self, result: Result<(), String>, cx: &mut Context<Self>) {
        let Some(q) = self.bench.close.take() else {
            return;
        };
        let result = match result {
            Ok(()) => Ok(()),
            Err(e) => {
                let Some(line) = OneLine::new(crate::status::one_line(&e)) else {
                    return;
                };
                Err(line)
            }
        };
        if let Some(Err(e)) = self.in_main_window(cx, |shell, w, cx| {
            shell.update(cx, |s, cx| s.finish_bench_close(&q, result, w, cx))
        }) {
            self.error_notice(NoticeLevel::Error, &e, cx);
        }
    }
    pub(super) fn publish_bench_status(&mut self, cx: &mut Context<Self>) {
        let b = &self.models.station.read(cx).snapshot().bench;
        let status: Option<SharedString> =
            (b.window_close_target().is_some() || b.stale || b.selection_changed).then(|| {
                b.status_in(crate::text::model_language(self.parts.look().language).labels())
                    .into()
            });
        if self.bench.close.is_none() {
            let target = b.window_close_target();
            let reused = matches!((self.bench.close_target, target), (Some((old_generation, old_session)), Some((generation, session))) if generation != old_generation && session == old_session);
            self.bench.close_target = target;
            self.in_main_window(cx, |shell, w, cx| {
                shell.update(cx, |s, cx| {
                    if reused {
                        s.set_connected_bench(None, w, cx);
                    }
                    s.set_connected_bench(target.map(|(_, session)| session), w, cx)
                })
            });
        }
        self.in_main_window(cx, |shell, _, cx| {
            shell.update(cx, |s, cx| s.set_bench_status(status.clone(), cx))
        });
        if let Some(v) = &self.settings_view {
            v.update(cx, |v, cx| v.set_bench_status(status, cx));
        }
    }
    fn approval(&mut self, purpose: ApprovalPurpose, cx: &mut Context<Self>) {
        let Some(look) = self.main_appearance.clone() else {
            return;
        };
        let station = self.models.station.clone();
        let Some(id) = hbs_shell::DialogId::new("hbstudio.bench.approval") else {
            return;
        };
        let bundle = (purpose == ApprovalPurpose::Permit).then(|| self.current_test_bundle(cx));
        let result = self.in_main_window(cx, |shell, w, cx| {
            let lang = look.read(cx).snapshot().language;
            let view = ApprovalDialog::open(station, purpose, look, w, cx)?;
            if let Some(offer) = bundle {
                let offer = offer.map_err(|reason| reason(lang));
                view.update(cx, |d, cx| d.offer_test_bundle(offer, cx));
            }
            shell
                .update(cx, |s, cx| s.open_dialog(id.clone(), view.clone(), w, cx))
                .map_err(|e| e.text_in(lang))?;
            Ok::<_, String>(view)
        });
        match result {
            Some(Ok(view)) => cx
                .subscribe(
                    &view,
                    move |this, _, _: &hbs_view_bench::ApprovalClosed, cx| {
                        if let Some(Err(e)) = this.in_main_window(cx, |shell, w, cx| {
                            shell.update(cx, |s, cx| s.close_dialog(&id, w, cx))
                        }) {
                            this.error_notice(NoticeLevel::Warning, &e, cx);
                        }
                    },
                )
                .detach(),
            Some(Err(e)) => self.notice(NoticeLevel::Warning, e, cx),
            None => (),
        }
    }
    /// The active test's run input digest: the test bundle a run of it presents (FR-UXB-8).
    fn current_test_bundle(
        &self,
        cx: &mut Context<Self>,
    ) -> Result<(Arc<Path>, hbs_schema::Digest), Wording> {
        let Some(doc) = self.active_document(cx) else {
            return Err(Box::new(|lang: hbs_ui::UiLanguage| {
                lang.label("No open test document", "열린 테스트 문서 없음")
                    .to_owned()
            }));
        };
        let Some(analysis) = self.models.analysis() else {
            return Err(Box::new(|lang: hbs_ui::UiLanguage| {
                lang.label("No current analysis", "현재 분석이 없음")
                    .to_owned()
            }));
        };
        match analysis.read(cx).run_inputs(doc) {
            hbs_workspace::RunInputsState::Ready(ready) => {
                Ok((ready.test.path.clone(), ready.digest.clone()))
            }
            hbs_workspace::RunInputsState::Unavailable(reason) => Err(Box::new(move |lang| {
                hbs_view_run::run_inputs_reason(lang, &reason)
            })),
        }
    }
    fn connection_review(
        &mut self,
        files: BenchFiles,
        report: Arc<hbs_station::BenchObservation>,
        cx: &mut Context<Self>,
    ) {
        let Some(look) = self.main_appearance.clone() else {
            return;
        };
        let station = self.models.station.clone();
        let context = self.models.context.clone();
        let result = self.in_main_window(cx, |shell, w, cx| {
            let lang = look.read(cx).snapshot().language;
            let spec = ConnectionReview::spec().map_err(|e| e.text_in(lang).to_owned())?;
            let view = cx
                .new(|cx| ConnectionReview::new(station, context, files, report, look.clone(), cx));
            let modal = cx.new(|cx| Modal::new(spec, look, w, cx).with_content(view.clone()));
            shell
                .update(cx, |s, cx| {
                    s.open_prompt_modal("hbstudio.bench.connect", modal, w, cx)
                })
                .map_err(|e| e.text_in(lang))?;
            Ok::<_, String>(view)
        });
        match result {
            Some(Ok(v)) => self.bench.review = Some(v),
            Some(Err(e)) => self.notice(NoticeLevel::Warning, e, cx),
            None => (),
        }
    }
    pub(super) fn before_path(&mut self, purpose: PathPurpose, cx: &mut Context<Self>) -> bool {
        if self
            .models
            .station
            .read(cx)
            .snapshot()
            .bench
            .connection
            .is_none()
        {
            return false;
        }
        // A palette/menu command already owns the main window until its dispatch returns.
        let weak = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = weak.update(cx, |this, cx| this.path_warning(purpose, cx));
        });
        true
    }
    fn path_warning(&mut self, purpose: PathPurpose, cx: &mut Context<Self>) {
        let spec = hbs_ui::modal::ModalSpec::bilingual(
    ["System path dialog".into(),"시스템 경로 창".into()],
    ["The make-safe shortcut (Ctrl+Shift+F12) is unavailable while the system path dialog is open.".into(),"시스템 경로 창이 열린 동안에는 안전 상태로 키(Ctrl+Shift+F12)를 쓸 수 없습니다.".into()],None,
    vec![["Cancel".into(),"취소".into()],["Open path dialog".into(),"경로 창 열기".into()]],0,0,);
        match spec {
            Ok(spec) => match self.in_main_window(cx, |shell, w, cx| {
                shell.update(cx, |s, cx| {
                    s.open_prompt("hbstudio.system-path", spec, w, cx)
                })
            }) {
                Some(Ok(())) => self.bench.path = Some(purpose),
                Some(Err(e)) => self.error_notice(NoticeLevel::Warning, &e, cx),
                None => self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| lang.label("Unavailable (no main window)", "쓸 수 없음(주 창 없음)"),
                    cx,
                ),
            },
            Err(e) => self.error_notice(NoticeLevel::Error, &e, cx),
        }
    }
    pub(super) fn bench_answer(&mut self, id: &str, choice: usize, cx: &mut Context<Self>) -> bool {
        if self.format_answer(id, choice, cx) {
            return true;
        }
        if self.selection_answer(id, choice, cx) {
            return true;
        }
        if id == "hbstudio.system-path" {
            if let Some(kind) = self.bench.path.take()
                && choice == 1
            {
                match kind {
                    PathPurpose::Import
                    | PathPurpose::ImportDestination(..)
                    | PathPurpose::Export(..) => self.file_path(kind, cx),
                    PathPurpose::Folder => self.system_folder(cx),
                    PathPurpose::Document => self.system_new_document(cx),
                }
            }
            return true;
        }
        if id != "hbstudio.bench.connect" {
            return false;
        }
        let Some(review) = self.bench.review.take() else {
            return true;
        };
        if let Err(e) = review.update(cx, |v, cx| v.answer(choice, cx)) {
            self.notice(NoticeLevel::Warning, e, cx);
        }
        true
    }
}
