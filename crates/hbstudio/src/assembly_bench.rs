//! Bench operations and window closure share the resident engine and its observed session.
use super::{Assembly, finder::FinderKind, folder_root};
use crate::NoticeLevel;
use gpui::{AppContext, Context, Entity, SharedString, Subscription};
use hbs_schema::language::LocalizedText;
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
/// `text` in both languages, made in each.
fn both(text: impl Fn(hbs_ui::UiLanguage) -> String) -> LocalizedText {
    let [english, korean] = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(text);
    LocalizedText { english, korean }
}
#[derive(Clone)]
pub(super) enum PathPurpose {
    OpenFile,
    Folder,
    Document,
    Import,
    /// The new `.hbt` of an import of the source file, with the folder open when it was chosen,
    /// and whether the CSV is imported as a draft (ADR 0056, package CSVD-G).
    ImportDestination(std::path::PathBuf, Option<std::path::PathBuf>, bool),
    Export(
        hbs_workspace::DocumentId,
        hbs_workspace::scenario_file::Format,
    ),
    /// The agent path of the setting `key`, [찾아보기…] of the settings window (package UXR-W3N).
    AgentPath(hbs_workspace::SettingKey),
    /// The file of an image override of the run settings (FX-START, FR-FNB-27).
    Image(
        gpui::Entity<hbs_view_run::RunSettingsView>,
        hbs_schema::Name,
    ),
}
/// Why an inspection's files were not made ready: their read (which names the files) or the
/// station's refusal of them (which names none).
enum InspectRead {
    Files(hbs_workspace::BenchFilesError),
    Station(hbs_schema::language::LocalizedText),
}

impl InspectRead {
    /// The words in `lang`, each file named as `show` names it.
    fn message_in(
        &self,
        lang: hbs_schema::language::Language,
        show: &dyn Fn(&Path) -> String,
    ) -> String {
        match self {
            Self::Files(error) => error.message_with_paths(lang, show),
            Self::Station(why) => why.text(lang).to_owned(),
        }
    }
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
    /// FX-SAFE: this PC's energization ledger as last read, and its recoveries.
    left: LeftEnergized,
}
/// The prompt that names the ledger's channels at start and when a project opens (FX-SAFE).
const LEFT_PROMPT: &str = "hbstudio.bench.left-energized";
/// Why the ledger is read (FX-SAFE).
#[derive(Clone, Copy, PartialEq, Eq)]
enum LedgerRead {
    /// At start: its channels are a notice and the prompt.
    Start,
    /// A project opened: the prompt names that project's bench files.
    Project,
    /// The engine answered a recovery: what is left.
    Answer,
    /// The user requested a fresh station snapshot from the Bench menu.
    Manual,
}
/// FX-SAFE (FR judgment 96, FR-GAP-12): the prompt that named this PC's energization ledger,
/// and the bench files waiting to be made safe without a connection. What the ledger holds is
/// the station's last read (`BenchSnapshot::ledger`, the assembly's or the bench panel's), so
/// the panel's rows, the availability and the channels asked for are one read (fix F2). The
/// ledger is read again after every answer; nothing here counts a channel off.
#[derive(Default)]
struct LeftEnergized {
    /// The project folder the ledger was last read for.
    folder: Option<Arc<Path>>,
    /// The channels and folder the last prompt named: the same are not asked again.
    prompted: Option<Prompted>,
    /// Whether that prompt is on screen.
    prompting: bool,
    /// Bench files waiting for their recovery, in the order asked.
    queue: std::collections::VecDeque<Waiting>,
    /// The recovery sent last and not answered yet, by the station's number.
    sent: Option<(u64, Waiting)>,
    /// An engine session was started for the waiting recoveries and is not ready yet.
    opening: bool,
}
/// The ledger channels a prompt named, with the project folder it named their files in.
type Prompted = (Vec<hbs_station::LedgerChannel>, Option<Arc<Path>>);
/// A bench file to make safe without a connection, with the ledger channels asked for.
#[derive(Clone)]
struct Waiting {
    bench: Arc<Path>,
    channels: Vec<hbs_station::LedgerChannel>,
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
                    this.permits_station_changed(cx);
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
                        this.inspection_failed(
                            NoticeLevel::Warning,
                            |lang| {
                                lang.label("Preflight is stale", "사전 점검이 낡음")
                                    .to_owned()
                            },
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
                        let reason = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
                            .map(|lang| e.message_in(crate::text::model_language(lang)));
                        this.finish_bench_close(Err(reason), cx);
                    }
                }
            }),
        ];
        if let Some(panel) = self.bench_panel() {
            events.push(cx.subscribe(&panel, |this, _, action: &BenchAction, cx| {
                this.bench_action(*action, cx)
            }));
            // FX-SAFE: a `통전 가능성 남음` row makes its bench safe without a connection.
            events.push(
                cx.subscribe(&panel, |this, _, row: &hbs_view_bench::LedgerSafe, cx| {
                    this.make_ledger_safe(Some(row.bench.as_ref()), cx)
                }),
            );
        }
        // FX-SAFE: the ledger is read again when a project opens, and its channels are named
        // with that project's bench files.
        events.push(cx.subscribe(
            &self.models.project,
            |this, _, event: &hbs_workspace::ProjectEvent, cx| {
                if let hbs_workspace::ProjectEvent::Changed(state) = event {
                    this.project_for_ledger(state, cx);
                }
            },
        ));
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
                // Made while the assembly opens its tab: told once that is done.
                let (assembly, page) = (weak.clone(), cx.weak_entity());
                cx.defer(move |cx| {
                    let _ = assembly.update(cx, |this, cx| this.bench_page_made(page, cx));
                });
                let weak = weak.clone();
                cx.subscribe_self(move |_, request: &BenchPageAction, cx| {
                    let request = *request;
                    let _ = weak.update(cx, |this, cx| this.bench_page_action(request, cx));
                })
                .detach();
            },
        ));
        self.read_left_energized(LedgerRead::Start, cx);
        events
    }
    pub(super) fn refresh_bench_ledger(&mut self, cx: &mut Context<Self>) {
        self.read_left_energized(LedgerRead::Manual, cx);
    }

    /// The energization ledger's channels left by an earlier session: at start they are named
    /// in a notice, with what to do: the bench panel lists them too, but only once it is opened
    /// (FR-GAP-12). A ledger that cannot be read says so. Every read is given to the station
    /// (`Station::note_ledger_read`), the one read the panel's rows and "안전 상태로" without a
    /// connection go by; a read at start or for an opened project names its channels in the
    /// prompt with its action, a read after an answer does not ask again (FX-SAFE). The read
    /// takes its number from the station before it reads (BB-X-4), so one that ends after a
    /// read that began later (the bench panel's, or another of the assembly's) changes nothing.
    fn read_left_energized(&self, why: LedgerRead, cx: &mut Context<Self>) {
        let root = match &self.models.machine_root {
            Some(Ok(root)) => root.clone(),
            Some(Err(error)) => {
                let reading = hbs_view_bench::ledger::reading(&Err(error.clone()));
                self.models
                    .station
                    .update(cx, |s, cx| s.note_ledger(reading, cx));
                return;
            }
            None => return,
        };
        // No number left: the station holds that failure, and nothing is read.
        let Some(number) = self
            .models
            .station
            .update(cx, |s, cx| s.begin_ledger_read(cx))
        else {
            return;
        };
        let read = cx.background_spawn(async move { hbs_workspace::energize_channels(&root) });
        cx.spawn(async move |this, cx| {
            let result = read.await;
            let _ = this.update(cx, |this, cx| {
                let reading = hbs_view_bench::ledger::reading(&result);
                let held = this
                    .models
                    .station
                    .update(cx, |s, cx| s.note_ledger_read(number, reading, cx));
                this.left_energized_read(why, held, cx);
            });
        })
        .detach();
    }
    /// A read of the ledger for `why` ended; `held` says whether the station took it. What is
    /// said and asked is the station's last read: this read's, or that of a read that began
    /// later and was given first (BB-X-4), never a read the station refused. The start notice
    /// is said once the start's read ended, of that last read; another read that the station
    /// refused says nothing (the later read says its own failure).
    fn left_energized_read(&mut self, why: LedgerRead, held: bool, cx: &mut Context<Self>) {
        let last = self.models.station.read(cx).snapshot().bench.ledger.clone();
        if let Some(reading) = last
            && (held || why == LedgerRead::Start)
        {
            self.say_left_energized(reading, why == LedgerRead::Start, cx);
        }
        if matches!(why, LedgerRead::Start | LedgerRead::Project) {
            self.offer_left_energized(cx);
        }
    }
    /// The start notice of the ledger's channels, with the way without a connection (the
    /// prompt's and the status bar's [안전 상태로]) and the direct check (FX-SAFE R1); a read
    /// that failed is said whenever it happens.
    fn say_left_energized(
        &mut self,
        reading: hbs_station::LedgerReading,
        start: bool,
        cx: &mut Context<Self>,
    ) {
        match reading {
            hbs_station::LedgerReading::Read(_) if !start => {}
            hbs_station::LedgerReading::Read(channels) if channels.is_empty() => {}
            hbs_station::LedgerReading::Read(channels) => self.translated_notice(
                    NoticeLevel::Warning,
                    move |lang| {
                        let word = hbs_schema::language::StatusWord::MayStillBeEnergized
                            .label_with(lang.labels());
                        let names = channels
                            .iter()
                            .map(|channel| {
                                hbs_view_bench::ledger::channel_names(
                                    lang,
                                    hbs_view_bench::ledger::names(channel),
                                )
                            })
                            .collect::<Vec<_>>()
                            .join("; ");
                        hbs_ui::ui_format!(
                            lang,
                            "{word} · {names} · Make safe sends their saved safety plan without connecting the bench, or check the devices directly",
                            "{word} · {names} · [안전 상태로]로 벤치를 연결하지 않고 저장된 안전 계획을 보내거나 장비를 직접 확인하세요"
                        )
                    },
                    cx,
                ),
            hbs_station::LedgerReading::Failed(read) => self.translated_notice(
                NoticeLevel::Warning,
                move |lang| {
                    let why = lang.select(&read.english, &read.korean);
                    hbs_ui::ui_format!(
                        lang,
                        "Energization ledger · Unavailable ({why})",
                        "통전 기록부 · 쓸 수 없음({why})"
                    )
                },
                cx,
            ),
        }
    }
    /// The status bar button, the settings window's, Ctrl+Shift+F12 and the bench panel's
    /// button: a request that cannot go is not dropped silently. The notice gives the reason the
    /// two windows' buttons are drawn off with (`make_safe_unavailable`: the bench panel's, or a
    /// ledger that could not be read, FX-SAFE3), and when no engine session carries the
    /// request, that the devices are to be checked directly (FR-UXB-5).
    pub(super) fn make_safe(&mut self, cx: &mut Context<Self>) {
        let snap = self.models.station.read(cx).snapshot();
        if snap.bench.session_safety_available() {
            self.bench_request(BenchRequest::MakeSafe, cx);
            return;
        }
        // Without a connection to ask, the ledger's channels go through the engine (FX-SAFE).
        if snap.bench.recovery_available() {
            self.make_ledger_safe(None, cx);
            return;
        }
        let unreachable = !matches!(
            snap.bench.pending,
            Some(
                hbs_station::BenchOperation::MakeSafe
                    | hbs_station::BenchOperation::Close
                    | hbs_station::BenchOperation::Recover
            )
        );
        let reason = snap.bench.make_safe_unavailable();
        self.translated_notice(
            NoticeLevel::Warning,
            move |lang| {
                let reason = reason.as_ref().map_or("", |reason| {
                    lang.select(reason.english.as_str(), reason.korean.as_str())
                });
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
    pub(super) fn bench_command(&mut self, action: BenchAction, cx: &mut Context<Self>) {
        self.bench_action(action, cx);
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
            BenchAction::Arm | BenchAction::IssuePermit => {
                self.approval(
                    if action == BenchAction::Arm {
                        ApprovalPurpose::Arm
                    } else {
                        ApprovalPurpose::Permit
                    },
                    cx,
                );
            }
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
            // The files' read names them (the notice by their paths, an operation by their
            // places); the station's own refusal names none.
            let result = work.await.map_err(InspectRead::Files).and_then(|saved| {
                // The bench's local layer as read beside it (ADR 0057): the engine reads it
                // at its one place and refuses another (`bench_local_mismatch`).
                Station::bench_files(
                    (&saved.bench.path, saved.bench.digest.hex()),
                    saved
                        .bench_local
                        .as_ref()
                        .map(|local| (local.path.as_ref(), local.digest.hex())),
                    &saved
                        .chain
                        .iter()
                        .map(|i| (i.path.as_ref(), i.digest.hex()))
                        .collect::<Vec<_>>(),
                )
                .map(|mut files| {
                    files.manual = scope.map(Box::new);
                    files
                })
                .map_err(InspectRead::Station)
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
                        let root = this.project_root(cx);
                        let operate = super::operate::spoken(|lang| {
                            e.message_in(lang, &|path| {
                                super::operate::bench_input_place(lang, root.as_deref(), path)
                            })
                        });
                        this.inspection_failed_placed(
                            NoticeLevel::Error,
                            |l| {
                                e.message_in(crate::text::model_language(l), &|path| {
                                    path.display().to_string()
                                })
                            },
                            operate,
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
                let mut dirty: Vec<Arc<Path>> = self
                    .models
                    .documents
                    .read(cx)
                    .ids()
                    .into_iter()
                    .filter_map(|id| self.models.documents.read(cx).snapshot(id))
                    .filter(|d| {
                        // The bench's local layer is the bench's too (ADR 0057).
                        d.dirty
                            && std::iter::once(&files.bench)
                                .chain(&files.bench_local)
                                .chain(&files.profile_chain)
                                .any(|i| Path::new(&i.path) == d.path.as_ref())
                    })
                    .map(|d| d.path.clone())
                    .collect();
                if !dirty.is_empty() {
                    // The words name the files (package UXR-FLOW, review U3), and the next
                    // action opens the first one's tab, where the person saves it.
                    dirty.sort();
                    let names = dirty
                        .iter()
                        .map(|path| crate::next_action::file_name(path))
                        .collect::<Vec<_>>()
                        .join(", ");
                    let first = dirty[0].clone();
                    self.bench.inspection = None;
                    let render = move |lang: hbs_ui::UiLanguage| {
                        hbs_ui::ui_format!(lang, "Unsaved · {names}", "저장 안 됨 · {names}")
                    };
                    let reason = super::operate::render(&render);
                    self.acting_notice(
                        NoticeLevel::Warning,
                        render,
                        Some(crate::NextAction::OpenFile(first)),
                        cx,
                    );
                    self.operate_bench_failed(super::operate::BenchPress::Inspection, reason, cx);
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
            let operate = super::operate::station_words(&e, self.project_root(cx).as_deref());
            self.inspection_failed_placed(
                NoticeLevel::Error,
                |lang| crate::notices::NoticeError::notice_text(&e, lang),
                operate,
                cx,
            );
        }
    }
    /// The press's inspection ended without reaching the engine's answer: the person's notice
    /// says why, and an AI operation's `bench_connect` that waits on it ends with the same words
    /// (contract 59, 3.4).
    fn inspection_failed(
        &mut self,
        level: NoticeLevel,
        render: impl Fn(hbs_ui::UiLanguage) -> String,
        cx: &mut Context<Self>,
    ) {
        let reason = super::operate::render(&render);
        self.translated_notice(level, render, cx);
        self.operate_bench_failed(super::operate::BenchPress::Inspection, reason, cx);
    }
    /// [`Self::inspection_failed`] whose words name a host location: the notice names it by its
    /// path, the operation that waits by its place (`operate`, contract 59, 7).
    fn inspection_failed_placed(
        &mut self,
        level: NoticeLevel,
        render: impl Fn(hbs_ui::UiLanguage) -> String,
        operate: hbs_assist::operate::Words,
        cx: &mut Context<Self>,
    ) {
        self.translated_notice(level, render, cx);
        self.operate_bench_failed(super::operate::BenchPress::Inspection, operate, cx);
    }
    /// Whether a press of [연결] or [사전 점검] is between its press and the engine's answer (its
    /// files read, its engine session starting, its preflight sent).
    pub(super) fn inspection_running(&self) -> bool {
        self.bench.inspection.is_some()
    }
    /// Whether a discovery waits for its engine session.
    pub(super) fn discovery_waiting(&self) -> bool {
        self.bench.discovery.is_some()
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
            // The bench's finders name no place: an item with one is the item (package UXR-NAV).
            FinderEvent::Confirmed { finder, item }
            | FinderEvent::ConfirmedAt { finder, item, .. } => (finder, Some(item)),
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
            let operate = super::operate::station_words(&e, self.project_root(cx).as_deref());
            self.translated_notice(
                NoticeLevel::Error,
                |lang| crate::notices::NoticeError::notice_text(&e, lang),
                cx,
            );
            self.operate_bench_failed(super::operate::BenchPress::Discovery, operate, cx);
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
                self.discovery_failed(
                    |lang| {
                        lang.label(
                            "The engine session for discovery has ended",
                            "탐색의 엔진 세션이 끝남",
                        )
                        .to_owned()
                    },
                    cx,
                );
            }
            _ => {}
        }
    }
    /// The discovery's engine session did not come: the person's notice says why, and an AI
    /// operation's `bench_discover` that waits on it ends with the same words (contract 59, 3.4).
    fn discovery_failed(
        &mut self,
        render: impl Fn(hbs_ui::UiLanguage) -> String,
        cx: &mut Context<Self>,
    ) {
        let reason = super::operate::render(&render);
        self.translated_notice(NoticeLevel::Error, render, cx);
        self.operate_bench_failed(super::operate::BenchPress::Discovery, reason, cx);
    }
    fn bench_changed(&mut self, cx: &mut Context<Self>) {
        self.bench_state_changed(cx);
        // An AI operation's bench press ends on what the person's path made of the change (the
        // inspection taken, the review opened, the discovery sent), not on the change alone.
        self.operate_station(cx);
    }
    fn bench_state_changed(&mut self, cx: &mut Context<Self>) {
        self.send_discovery(cx);
        self.recovery_changed(cx);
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
                    self.inspection_failed(
                        NoticeLevel::Error,
                        |lang| {
                            lang.label(
                                "The engine session for preflight has ended",
                                "사전 점검의 엔진 세션이 끝남",
                            )
                            .to_owned()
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
    /// The end of a bench close: `Err` holds why a safe end was not confirmed, in English and
    /// in Korean. The shell gets the window's half; the notice keeps both, so it follows a
    /// language change (review I9).
    fn finish_bench_close(&mut self, result: Result<(), [String; 2]>, cx: &mut Context<Self>) {
        let Some(q) = self.bench.close.take() else {
            return;
        };
        let lang = self.parts.look().language;
        let (shown, failure) = match result {
            Ok(()) => (Ok(()), None),
            Err([english, korean]) => {
                let shown = crate::status::one_line(lang.select(&english, &korean));
                let Some(line) = OneLine::new(shown) else {
                    return;
                };
                (Err(line), Some([english, korean]))
            }
        };
        match self.in_main_window(cx, |shell, w, cx| {
            shell.update(cx, |s, cx| s.finish_bench_close(&q, shown, w, cx))
        }) {
            Some(Err(e)) => self.error_notice(NoticeLevel::Error, &e, cx),
            // The shell ended the close as `SafetyUnconfirmed`: the notice says why, here.
            Some(Ok(true)) => {
                if let Some([english, korean]) = failure {
                    self.translated_notice(
                        NoticeLevel::Error,
                        |lang| crate::status::one_line(lang.select(&english, &korean)),
                        cx,
                    );
                }
            }
            Some(Ok(false)) | None => {}
        }
    }
    pub(super) fn publish_bench_status(&mut self, cx: &mut Context<Self>) {
        let b = &self.models.station.read(cx).snapshot().bench;
        // A recovery without a connection is said while it waits for the engine (FX-SAFE).
        let recovering = b.pending == Some(hbs_station::BenchOperation::Recover);
        let bench_state: SharedString = b
            .status_in(crate::text::model_language(self.parts.look().language).labels())
            .into();
        let status =
            (b.window_close_target().is_some() || b.stale || b.selection_changed || recovering)
                .then(|| bench_state.clone());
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
            v.update(cx, |v, cx| v.set_bench_status(Some(bench_state), cx));
        }
        // The connected bench is one input of the status bar's [안전 상태로] (FX-SAFE3).
        self.sync_settings_safety(cx);
    }
    /// The settings window draws [안전 상태로] when the main window's status bar does
    /// (FX-SAFE3): by the two inputs the assembly gives the shell, the connected bench
    /// (`set_connected_bench`, the close target kept here) or a button offered without one
    /// (`set_safety_offered`: `BenchSnapshot::safety_offered`), the shell's own rule
    /// (`hbs_shell.md` 「연결 없이 그리는 안전 단추」). Called after either input is given, so the
    /// two windows end each change alike whichever of the station's handlers runs first.
    pub(super) fn sync_settings_safety(&mut self, cx: &mut gpui::App) {
        let (Some(view), Some(handle)) = (self.settings_view.clone(), self.settings_window) else {
            return;
        };
        let drawn = self.bench.close_target.is_some()
            || self
                .models
                .station
                .read(cx)
                .snapshot()
                .bench
                .safety_offered();
        // `Err` when the settings window is gone: nothing is drawn there.
        let _ = handle.update(cx, |_, window, cx| {
            view.update(cx, |v, cx| v.set_safety_drawn(drawn, window, cx))
        });
    }
    /// The arming or permit dialog the bench panel's buttons open; the dialog, or `None` when
    /// it did not open (a notice says why). An AI bench run's arming opens the same one
    /// (contract 59, 4.3).
    pub(super) fn approval(
        &mut self,
        purpose: ApprovalPurpose,
        cx: &mut Context<Self>,
    ) -> Option<Entity<ApprovalDialog>> {
        let look = self.main_appearance.clone()?;
        let station = self.models.station.clone();
        let id = hbs_shell::DialogId::new("hbstudio.bench.approval")?;
        let bundle = (purpose == ApprovalPurpose::Permit).then(|| self.current_test_bundle(cx));
        // Why it did not open, in both languages: the notice keeps both (review I9).
        let result = self.in_main_window(cx, |shell, w, cx| {
            let view = ApprovalDialog::open(station, purpose, look, w, cx)?;
            if let Some(offer) = bundle {
                let offer = offer.map_err(both);
                view.update(cx, |d, cx| d.offer_test_bundle(offer, cx));
            }
            shell
                .update(cx, |s, cx| s.open_dialog(id.clone(), view.clone(), w, cx))
                .map_err(|e| both(|lang| e.text_in(lang)))?;
            Ok::<_, LocalizedText>(view)
        });
        match result {
            Some(Ok(view)) => {
                cx.subscribe(
                    &view,
                    move |this, _, _: &hbs_view_bench::ApprovalClosed, cx| {
                        if let Some(Err(e)) = this.in_main_window(cx, |shell, w, cx| {
                            shell.update(cx, |s, cx| s.close_dialog(&id, w, cx))
                        }) {
                            this.error_notice(NoticeLevel::Warning, &e, cx);
                        }
                    },
                )
                .detach();
                Some(view)
            }
            Some(Err(e)) => {
                self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| e.text(crate::text::model_language(lang)).to_owned(),
                    cx,
                );
                None
            }
            None => None,
        }
    }
    /// A bench action an AI operation asks for: the bench panel's button's own handling.
    /// Whether the person's connection review of the bench panel's [연결] is open.
    pub(super) fn connection_review_open(&self) -> bool {
        self.bench.review.is_some()
    }
    /// Whether the main window shows one of the person's windows (a dialog or a prompt).
    pub(super) fn window_open(&self, cx: &gpui::App) -> bool {
        self.shell
            .as_ref()
            .is_some_and(|shell| shell.read(cx).overlay().is_some())
    }
    pub(super) fn operate_bench_action(&mut self, action: BenchAction, cx: &mut Context<Self>) {
        self.bench_action(action, cx);
    }
    /// `bench_discover` (contract 59, 3.4): the discovery finder's choice of `driver` and
    /// `transport`, as the registry names them, discovered as the finder's choice is. The query,
    /// or why it cannot be: the registry's state, a pair the registry does not hold, a driver
    /// whose pack this PC does not allow.
    pub(super) fn discover_for_operation(
        &mut self,
        driver: &str,
        transport: &str,
        cx: &mut Context<Self>,
    ) -> Result<DiscoveryQuery, hbs_assist::operate::Words> {
        let words = |english: String, korean: String| hbs_assist::operate::Words {
            en: english,
            ko: korean,
        };
        let ready = self
            .models
            .registries()
            .map(|r| r.read(cx).state())
            .and_then(|state| match state.as_ref() {
                hbs_workspace::RegistryState::Ready(ready) => Some(ready.clone()),
                _ => None,
            })
            .ok_or_else(|| words("registry not ready".into(), "레지스트리 준비 중".into()))?;
        let choice = ready
            .bench_drivers()
            .iter()
            .find_map(|d| {
                (d.driver.as_str() == driver)
                    .then(|| {
                        d.transports
                            .iter()
                            .find(|t| t.as_str() == transport)
                            .map(|_| d)
                    })
                    .flatten()
            })
            .map(|d| DiscoveryChoice {
                query: DiscoveryQuery {
                    driver: driver.to_owned(),
                    transport: transport.to_owned(),
                },
                refused: (!d.selectable()).then(|| {
                    [
                        hbs_workspace::Language::English,
                        hbs_workspace::Language::Korean,
                    ]
                    .map(|lang| d.pack_status(lang))
                }),
            })
            .ok_or_else(|| {
                super::operate::render(|lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "No such transport in the registry {driver} · {transport}",
                        "레지스트리에 없는 전송 {driver} · {transport}"
                    )
                })
            })?;
        if let Some([english, korean]) = choice.refused {
            return Err(words(english.into(), korean.into()));
        }
        let query = choice.query.clone();
        self.discover(choice, cx);
        Ok(query)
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
        // Why it did not open, in both languages: the notice keeps both (review I9).
        let result = self.in_main_window(cx, |shell, w, cx| {
            let spec =
                ConnectionReview::spec().map_err(|e| both(|lang| e.text_in(lang).to_owned()))?;
            let view = cx
                .new(|cx| ConnectionReview::new(station, context, files, report, look.clone(), cx));
            let modal = cx.new(|cx| Modal::new(spec, look, w, cx).with_content(view.clone()));
            shell
                .update(cx, |s, cx| {
                    s.open_prompt_modal("hbstudio.bench.connect", modal, w, cx)
                })
                .map_err(|e| both(|lang| e.text_in(lang)))?;
            Ok::<_, LocalizedText>(view)
        });
        match result {
            Some(Ok(v)) => self.bench.review = Some(v),
            Some(Err(e)) => self.translated_notice(
                NoticeLevel::Warning,
                |lang| e.text(crate::text::model_language(lang)).to_owned(),
                cx,
            ),
            None => (),
        }
        // An AI operation's `bench_connect` waits while the review is open (C3), and ends when
        // it could not open.
        self.operate_station(cx);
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
    ["The make-safe shortcut (Ctrl+Shift+F12) is unavailable while the system path dialog is open.".into(),"시스템 경로 창이 열린 동안에는 안전 상태로 키(Ctrl+Shift+F12)를 쓸 수 없다.".into()],None,
    vec![["Cancel".into(),"취소".into()],["Open path dialog".into(),"경로 창 열기".into()]],0,0,);
        let opened = match spec {
            Ok(spec) => match self.in_main_window(cx, |shell, w, cx| {
                shell.update(cx, |s, cx| {
                    s.open_prompt("hbstudio.system-path", spec, w, cx)
                })
            }) {
                Some(Ok(())) => {
                    self.bench.path = Some(purpose);
                    true
                }
                Some(Err(e)) => {
                    self.error_notice(NoticeLevel::Warning, &e, cx);
                    false
                }
                None => {
                    self.translated_notice(
                        NoticeLevel::Warning,
                        |lang| lang.label("Unavailable (no main window)", "쓸 수 없음(주 창 없음)"),
                        cx,
                    );
                    false
                }
            },
            Err(e) => {
                self.error_notice(NoticeLevel::Error, &e, cx);
                false
            }
        };
        // The run settings that stepped aside for the warning come back without it (FX-START).
        if !opened {
            self.run_settings_back(cx);
        }
    }
    pub(super) fn bench_answer(&mut self, id: &str, choice: usize, cx: &mut Context<Self>) -> bool {
        if self.format_answer(id, choice, cx) {
            return true;
        }
        if self.selection_answer(id, choice, cx) {
            // Package UXR-W3H: the setup wizard that waited behind it comes back.
            self.after_wiring_question(cx);
            return true;
        }
        if id == LEFT_PROMPT {
            self.bench.left.prompting = false;
            if choice == 1 {
                self.make_ledger_safe(None, cx);
            }
            return true;
        }
        if id == "hbstudio.system-path" {
            match self.bench.path.take() {
                // The run settings come back whatever the answer, then the window opens over
                // them when it was asked for (FX-START).
                Some(PathPurpose::Image(view, name)) => {
                    self.run_settings_back(cx);
                    if choice == 1 {
                        self.image_file(view, name, cx);
                    }
                }
                Some(kind) if choice == 1 => match kind {
                    PathPurpose::Import
                    | PathPurpose::ImportDestination(..)
                    | PathPurpose::Export(..) => self.file_path(kind, cx),
                    PathPurpose::OpenFile => self.system_open_file(cx),
                    PathPurpose::Folder => self.system_folder(cx),
                    PathPurpose::Document => self.system_new_document(cx),
                    PathPurpose::AgentPath(key) => self.agent_path_window(key, cx),
                    // Taken by the arm above.
                    PathPurpose::Image(..) => {}
                },
                Some(_) | None => {}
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
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| e.text(crate::text::model_language(lang)).to_owned(),
                cx,
            );
        }
        // An AI operation's `bench_connect` waits for this review (C3): its end is now.
        self.operate_station(cx);
        true
    }
}

/// FX-SAFE (FR judgment 96, FR-GAP-12; `hbstudio.md` "연결 없이 안전 상태로"): the channels this
/// PC's energization ledger holds are named at start and when a project opens, with their
/// bench files and [안전 상태로]; that action, the status bar's [안전 상태로] without a
/// connection and a `통전 가능성 남음` row of the bench panel ask the engine to make them safe
/// on `hbs safe --bench`'s path (`bench.recover`). The notice says the engine's answer; the
/// ledger is read again for what is left.
impl Assembly {
    /// A project's folder opened (or changed): the ledger is read again for it.
    fn project_for_ledger(&mut self, state: &hbs_workspace::ProjectState, cx: &mut Context<Self>) {
        match state {
            hbs_workspace::ProjectState::Ready(snapshot) => {
                let root = snapshot.root().clone();
                if self.bench.left.folder.as_ref() != Some(&root) {
                    self.bench.left.folder = Some(root);
                    self.read_left_energized(LedgerRead::Project, cx);
                } else {
                    self.offer_left_energized(cx);
                }
            }
            hbs_workspace::ProjectState::Scanning { .. } => {}
            _ => self.bench.left.folder = None,
        }
    }

    /// Names the ledger's channels with their bench files in the prompt whose second answer
    /// is [안전 상태로]. Not while the project is being scanned (its bench files are not known
    /// yet), not twice for the same channels and folder, not over another prompt: then the
    /// same words go to the notices.
    fn offer_left_energized(&mut self, cx: &mut Context<Self>) {
        let channels = self
            .models
            .station
            .read(cx)
            .snapshot()
            .bench
            .ledger_channels()
            .to_vec();
        if channels.is_empty() || self.bench.left.prompting || self.main_window.is_none() {
            return;
        }
        let state = self.models.project.read(cx).state();
        let root = match &*state {
            hbs_workspace::ProjectState::Scanning { .. } => return,
            hbs_workspace::ProjectState::Ready(snapshot) => Some(snapshot.root().clone()),
            _ => None,
        };
        let asked = Some((channels.clone(), root));
        if self.bench.left.prompted == asked {
            return;
        }
        self.bench.left.prompted = asked;
        let lines = |lang: hbs_ui::UiLanguage| {
            channels
                .iter()
                .map(|key| {
                    let file = match bench_file(&state, &key.bench) {
                        Ok(path) => hbs_ui::ui_format!(
                            lang,
                            "Bench file {}",
                            "벤치 파일 {}",
                            path.display()
                        ),
                        Err(why) => {
                            let why = lang.select(&why[0], &why[1]);
                            hbs_ui::ui_format!(
                                lang,
                                "Bench file · Unavailable ({why})",
                                "벤치 파일 · 쓸 수 없음({why})"
                            )
                        }
                    };
                    format!(
                        "{} · {} · {file}",
                        hbs_schema::language::StatusWord::MayStillBeEnergized
                            .label_with(lang.labels()),
                        hbs_view_bench::ledger::channel_names(
                            lang,
                            hbs_view_bench::ledger::names(key)
                        )
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        let [english, korean] =
            [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(lines);
        let spec = hbs_ui::modal::ModalSpec::bilingual(
            [
                "Channels that may still be energized".into(),
                "통전 가능성 남은 채널".into(),
            ],
            [
                "An earlier session left these channels in this PC's energization ledger. Make safe sends each bench's saved safety plan through the engine without connecting the bench, as hbs safe --bench does.".into(),
                "앞 세션이 이 PC의 통전 기록부에 남긴 채널이다. [안전 상태로]는 벤치를 연결하지 않고 엔진으로 벤치마다 저장된 안전 계획을 보낸다(hbs safe --bench와 같음).".into(),
            ],
            Some([english.clone().into(), korean.clone().into()]),
            vec![
                ["Close".into(), "닫기".into()],
                ["Make safe".into(), "안전 상태로".into()],
            ],
            0,
            0,
        );
        let opened = match spec {
            Ok(spec) => self.in_main_window(cx, |shell, w, cx| {
                shell.update(cx, |s, cx| s.open_prompt(LEFT_PROMPT, spec, w, cx))
            }),
            Err(error) => {
                self.error_notice(NoticeLevel::Error, &error, cx);
                return;
            }
        };
        match opened {
            Some(Ok(())) => self.bench.left.prompting = true,
            // Another question is on screen: the same words stay among the notices, and the
            // status bar's [안전 상태로] does the same.
            _ => self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    format!(
                        "{} · {}",
                        lang.label(
                            "Channels that may still be energized",
                            "통전 가능성 남은 채널"
                        ),
                        lang.select(&english, &korean).replace('\n', "; ")
                    )
                },
                cx,
            ),
        }
    }

    /// Makes the ledger's channels safe without a connection: those of `bench` (a ledger row's
    /// bench name), or of every bench, as the station's last ledger read holds them (the read
    /// the panel's rows show). When they cannot go, the notice gives the present reason. Each
    /// bench name's file is looked up in the open project; one that cannot be found is said and
    /// not sent. The rest wait for the engine one by one; one that cannot go at once says that
    /// it waits (fix F4).
    fn make_ledger_safe(&mut self, bench: Option<&str>, cx: &mut Context<Self>) {
        let snap = self.models.station.read(cx).snapshot();
        if let Some(reason) = snap.bench.recovery_unavailable(bench) {
            self.translated_notice(
                NoticeLevel::Warning,
                move |lang| {
                    let reason = lang.select(&reason.english, &reason.korean);
                    hbs_ui::ui_format!(
                        lang,
                        "Make safe without a connection · Unavailable ({reason})",
                        "연결 없이 안전 상태로 · 쓸 수 없음({reason})"
                    )
                },
                cx,
            );
            return;
        }
        let state = self.models.project.read(cx).state();
        let mut benches: Vec<(&str, Vec<hbs_station::LedgerChannel>)> = Vec::new();
        for key in snap.bench.ledger_channels() {
            let name = key.bench.as_str();
            if bench.is_some_and(|wanted| wanted != name) {
                continue;
            }
            match benches.iter_mut().find(|(b, _)| *b == name) {
                Some((_, keys)) => keys.push(key.clone()),
                None => benches.push((name, vec![key.clone()])),
            }
        }
        let mut pressed = Vec::new();
        for (name, keys) in benches {
            match bench_file(&state, name) {
                Ok(path) => {
                    let sent = self
                        .bench
                        .left
                        .sent
                        .as_ref()
                        .is_some_and(|(_, w)| w.bench == path);
                    if !sent && !self.bench.left.queue.iter().any(|w| w.bench == path) {
                        self.bench.left.queue.push_back(Waiting {
                            bench: path.clone(),
                            channels: keys,
                        });
                    }
                    pressed.push(path);
                }
                Err(why) => self.translated_notice(
                    NoticeLevel::Warning,
                    move |lang| {
                        let why = lang.select(&why[0], &why[1]);
                        hbs_ui::ui_format!(
                            lang,
                            "Make safe · Bench {name} · Bench file · Unavailable ({why}) · The request was not sent: check the devices directly",
                            "안전 상태로 · 벤치 {name} · 벤치 파일 · 쓸 수 없음({why}) · 요청을 보내지 않음: 장비를 직접 확인하세요"
                        )
                    },
                    cx,
                ),
            }
        }
        self.pump_recovery(cx);
        // A press that did not go at once is not silent: it waits for the engine session or
        // for the answer of the bench request before it (fix F4).
        let ready = self.models.station.read(cx).snapshot().session == SessionState::Ready;
        for path in pressed {
            if !self.bench.left.queue.iter().any(|w| w.bench == path) {
                continue;
            }
            self.translated_notice(
                NoticeLevel::Warning,
                move |lang| {
                    let labels = lang.labels();
                    let words = format!(
                        "{} · {}",
                        hbs_schema::language::StatusWord::Requested.label_with(labels),
                        hbs_schema::language::StatusWord::AwaitingEngineResponse.label_with(labels)
                    );
                    let why = if ready {
                        lang.label(
                            "sent after the answer of the bench request before it",
                            "앞선 벤치 요청의 답 뒤에 보냄",
                        )
                    } else {
                        lang.label(
                            "sent once the engine session is ready",
                            "엔진 세션이 준비되면 보냄",
                        )
                    };
                    hbs_ui::ui_format!(
                        lang,
                        "Make safe without a connection · Bench file {} · {words} · {why}",
                        "연결 없이 안전 상태로 · 벤치 파일 {} · {words} · {why}",
                        path.display()
                    )
                },
                cx,
            );
        }
    }

    /// Sends the next waiting recovery when an engine session is ready and no bench request
    /// waits, starting the session when there is none (as a discovery does).
    fn pump_recovery(&mut self, cx: &mut Context<Self>) {
        if self.bench.left.sent.is_some() || self.bench.left.queue.is_empty() {
            return;
        }
        let snap = self.models.station.read(cx).snapshot();
        match &snap.session {
            // The session started for these recoveries ended before it was ready: they are
            // not sent, and no other session is started in its place.
            SessionState::Ended(end) if self.bench.left.opening => {
                self.bench.left.opening = false;
                self.bench.left.queue.clear();
                let end = end.clone();
                self.translated_notice(
                    NoticeLevel::Error,
                    move |lang| {
                        let end = end.message_in(crate::text::model_language(lang));
                        hbs_ui::ui_format!(
                            lang,
                            "Make safe without a connection · Unavailable (the engine session ended: {end}) · The request was not sent: check the devices directly",
                            "연결 없이 안전 상태로 · 쓸 수 없음(엔진 세션이 끝남: {end}) · 요청을 보내지 않음: 장비를 직접 확인하세요"
                        )
                    },
                    cx,
                );
                return;
            }
            SessionState::Idle | SessionState::Ended(_) => {
                match self.models.station.update(cx, |s, cx| s.start_session(cx)) {
                    Ok(()) => self.bench.left.opening = true,
                    Err(e) => {
                        self.bench.left.queue.clear();
                        self.error_notice(NoticeLevel::Error, &e, cx);
                    }
                }
                return;
            }
            SessionState::Ready => {
                self.bench.left.opening = false;
                if snap.bench.pending.is_some() {
                    return;
                }
            }
            _ => return,
        }
        let Some(waiting) = self.bench.left.queue.pop_front() else {
            return;
        };
        let Some(path) = waiting.bench.to_str() else {
            let path = waiting.bench.clone();
            self.translated_notice(
                NoticeLevel::Error,
                move |lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "Make safe · Bench file {} · Unavailable (the path cannot be sent over the control channel)",
                        "안전 상태로 · 벤치 파일 {} · 쓸 수 없음(경로를 제어 통로에 보낼 수 없음)",
                        path.display()
                    )
                },
                cx,
            );
            return self.pump_recovery(cx);
        };
        let request = hbs_station::RecoveryRequest {
            bench: Arc::from(path),
            asked: Arc::from(waiting.channels.as_slice()),
        };
        match self.models.station.update(cx, |s, cx| {
            s.request_bench(BenchRequest::Recover(request), cx)
        }) {
            Ok(()) => {
                let number = self
                    .models
                    .station
                    .read(cx)
                    .snapshot()
                    .bench
                    .recovery
                    .as_ref()
                    .map(|r| r.number);
                if let Some(number) = number {
                    self.bench.left.sent = Some((number, waiting));
                }
            }
            Err(e) => self.error_notice(NoticeLevel::Error, &e, cx),
        }
    }

    /// The station changed: a recovery that came back is said with the engine's answer, the
    /// ledger is read again, and the next one goes.
    fn recovery_changed(&mut self, cx: &mut Context<Self>) {
        let snap = self.models.station.read(cx).snapshot();
        let answered = match (&self.bench.left.sent, &snap.bench.recovery) {
            (Some((number, _)), Some(recovery)) => {
                recovery.number == *number
                    && recovery.answer != hbs_station::RecoveryAnswer::Pending
            }
            _ => false,
        };
        if answered && let Some(recovery) = snap.bench.recovery.clone() {
            self.bench.left.sent = None;
            let level = if recovery.confirmed() {
                NoticeLevel::Warning
            } else {
                NoticeLevel::Error
            };
            self.translated_notice(
                level,
                |lang| {
                    let (state, _) = hbs_view_bench::ledger::recovery_state(lang, &recovery);
                    let mut text = hbs_ui::ui_format!(
                        lang,
                        "Make safe without a connection · {state}",
                        "연결 없이 안전 상태로 · {state}"
                    );
                    for (word, detail, _) in hbs_view_bench::ledger::recovery_lines(lang, &recovery)
                    {
                        text.push_str(&format!("; {word} · {detail}"));
                    }
                    text
                },
                cx,
            );
            self.read_left_energized(LedgerRead::Answer, cx);
        }
        self.pump_recovery(cx);
    }
}

/// The bench file of bench `name` in the open project: the one file `<name>.bench.toml`
/// (design 14: a bench's name is its file's name; `hbs_bench.md` `name-mismatch`). No file,
/// several files or no project is said with why, in English and Korean; none is picked.
fn bench_file(state: &hbs_workspace::ProjectState, name: &str) -> Result<Arc<Path>, [String; 2]> {
    let snapshot = match state {
        hbs_workspace::ProjectState::Ready(snapshot) => snapshot,
        hbs_workspace::ProjectState::Scanning { .. } => {
            return Err([
                "the project is being scanned".into(),
                "프로젝트를 훑는 중".into(),
            ]);
        }
        _ => return Err(["no open project".into(), "열린 프로젝트 없음".into()]),
    };
    let file = format!("{name}.bench.toml");
    let found: Vec<Arc<Path>> = snapshot
        .files()
        .iter()
        .filter(|item| *item.name == *file)
        .filter(|item| snapshot.kind(item.entry) == Some(hbs_workspace::FileKind::Bench))
        .filter_map(|item| {
            let entry = snapshot.entries().get(usize::try_from(item.entry).ok()?)?;
            Some(Arc::from(snapshot.root().join(&entry.path)))
        })
        .collect();
    let why = match found.as_slice() {
        [one] => return Ok(one.clone()),
        [] if matches!(snapshot.scan(), hbs_workspace::ScanState::Truncated { .. }) => {
            hbs_schema::human_text!(
                "no {file} in the project's list, which is cut short",
                "잘린 프로젝트 목록에 {file} 없음"
            )
        }
        [] => hbs_schema::human_text!("no {file} in the project", "프로젝트에 {file} 없음"),
        several => {
            let n = several.len();
            let paths = several
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ");
            let noun = hbs_ui::english_noun(n, "file", "files");
            hbs_schema::human_text!("{n} {noun} {file}: {paths}", "{file} 파일 {n}개: {paths}")
        }
    };
    Err([why.english, why.korean])
}
