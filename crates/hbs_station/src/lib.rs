//! The simulation engine session. Contract 36 in docs/interfaces/hbs_station.md.
mod bench;
pub mod monitor;
mod words;
pub use words::{Severity, StatusWord, channel_severity, phase_severity, status_text_in};
#[cfg(feature = "fixtures")]
pub mod fixtures;
mod session;
pub use bench::*;
mod permits;
use gpui::{Context, EventEmitter, Task};
/// How words name the host locations they hold (judgment J91): as written for a person's screen,
/// by their places for an AI operation's words.
pub use hbs_engine_client::Places;
/// The client's error a refused, unsent or lost recovery keeps (FX-SAFE), so that a view can
/// word it, with the end of the engine it may name.
pub use hbs_engine_client::{ClientError, EngineEnd};
use hbs_engine_client::{ClientEvent, EngineControl};
pub use hbs_engine_client::{ControlMethod, HEARTBEAT_INTERVAL_MS};
pub use permits::*;
use std::{cell::RefCell, path::Path, rc::Rc, sync::Arc};

/// Only the composition root resolves the executable beside the application.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnginePlace(Arc<Path>);

impl EnginePlace {
    pub fn new(path: impl Into<Arc<Path>>) -> Option<Self> {
        let path = path.into();
        path.is_absolute().then_some(Self(path))
    }
    pub fn path(&self) -> &Path {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineUnavailable {
    NoPlace,
    Missing {
        path: Arc<Path>,
    },
    /// The engine file is there and could not be started: the client's error, worded in the
    /// language of the screen that shows it (S7-LANG4). Shared, so that the station's errors
    /// stay small.
    SpawnFailed {
        path: Arc<Path>,
        error: Arc<hbs_engine_client::ClientError>,
    },
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionEnd {
    Closed,
    Exited { code: i64 },
    ExitedWithoutCode,
    Unavailable(EngineUnavailable),
}
impl SessionEnd {
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        self.message_with(lang, Places::Written)
    }
    /// [`SessionEnd::message_in`] with each location the end names as `show` names it
    /// ([`EngineUnavailable::message_with_paths`]).
    pub fn message_with_paths(
        &self,
        lang: hbs_schema::language::Language,
        show: &dyn Fn(&Path) -> String,
    ) -> String {
        self.message_with(lang, Places::Shown(show))
    }
    fn message_with(&self, lang: hbs_schema::language::Language, places: Places<'_>) -> String {
        match self {
            Self::Closed => lang.label("Closed", "닫힘").into(),
            Self::Exited { code } => {
                hbs_schema::human_format!(lang, "Exit code {code}", "종료 코드 {code}")
            }
            Self::ExitedWithoutCode => lang
                .label("Exit code unknown", "종료 코드 알 수 없음")
                .into(),
            Self::Unavailable(reason) => reason.message_with(lang, places),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionState {
    Idle,
    Starting,
    Ready,
    Ending,
    ControlEnded(EngineEnd),
    Ended(SessionEnd),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StationSnapshot {
    pub engine: Result<EnginePlace, EngineUnavailable>,
    pub session: SessionState,
    pub bench: BenchSnapshot,
    pub generation: u64,
    /// The monitor of the last simulation run that sent its values (FX-SIMMON). It outlives
    /// the run and its engine session until another run's first batch replaces it.
    pub run_monitor: Option<Arc<monitor::RunMonitor>>,
    /// Whose values the monitor shows ([`StationSnapshot::monitor`]).
    pub monitor_shown: monitor::MonitorShown,
}

#[derive(Clone)]
pub enum StationEvent {
    ClientError {
        generation: u64,
        error: hbs_engine_client::ClientError,
    },
    Changed(Arc<StationSnapshot>),
    SessionReady {
        generation: u64,
        control: Rc<RefCell<EngineControl>>,
    },
    Control {
        generation: u64,
        event: Arc<ClientEvent>,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StationError {
    /// Why a manual operation cannot go now, in both screen languages.
    ManualUnavailable(hbs_schema::language::LocalizedText),
    Unavailable(EngineUnavailable),
    SessionBusy,
    BenchPending,
    BenchDataStale,
    NoSession,
    GenerationExhausted,
}
impl StationError {
    /// The reason alone, in `lang`.
    pub fn reason_in(&self, lang: hbs_schema::language::Language) -> String {
        self.reason_with(lang, Places::Written)
    }
    /// [`StationError::reason_in`] with each location the reason names as `show` names it
    /// ([`EngineUnavailable::message_with_paths`]).
    pub fn reason_with_paths(
        &self,
        lang: hbs_schema::language::Language,
        show: &dyn Fn(&Path) -> String,
    ) -> String {
        self.reason_with(lang, Places::Shown(show))
    }
    fn reason_with(&self, lang: hbs_schema::language::Language, places: Places<'_>) -> String {
        match self {
            Self::Unavailable(e) => {
                // The engine fault starts with fixed words; the following path and detail stay exact.
                let mut reason = e.message_with(lang, places);
                if lang == hbs_schema::language::Language::English
                    && let Some(first) = reason.get_mut(..1)
                {
                    first.make_ascii_lowercase();
                }
                reason
            }
            Self::ManualUnavailable(reason) => reason.text(lang).to_owned(),
            Self::BenchDataStale => lang
                .label(
                    "cannot verify current bench state",
                    "현재 벤치 상태를 확인할 수 없음",
                )
                .into(),
            Self::BenchPending => lang
                .label("awaiting bench response", "벤치 요청의 응답을 기다리는 중")
                .into(),
            Self::SessionBusy => lang
                .label("engine session already open", "엔진 세션이 열려 있음")
                .into(),
            Self::GenerationExhausted => lang
                .label("session numbers exhausted", "세션 번호를 모두 사용함")
                .into(),
            Self::NoSession => lang
                .label("no open engine session", "열린 엔진 세션 없음")
                .into(),
        }
    }
    /// `쓸 수 없음(이유)` with the reason, in `lang` (`ux.md` 3).
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        hbs_schema::language::unavailable(lang, &self.reason_in(lang))
    }
    /// [`StationError::message_in`] with each location the reason names as `show` names it.
    pub fn message_with_paths(
        &self,
        lang: hbs_schema::language::Language,
        show: &dyn Fn(&Path) -> String,
    ) -> String {
        hbs_schema::language::unavailable(lang, &self.reason_with_paths(lang, show))
    }
}
impl EngineUnavailable {
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        self.message_with(lang, Places::Written)
    }
    /// [`EngineUnavailable::message_in`] with each location it names as `show` names it: the
    /// engine's file, the places the process's error of a failed start names (the program it
    /// started, the folder it started it in: `hbs_rpc::Error::said_with_paths`), and those in the
    /// engine's own words of a start it answered with an error (judgment J91,
    /// `ClientError::detail_with`). An AI operation's words name them by their place (contract
    /// 59, 7). The words are those of `message_in` but for those names.
    pub fn message_with_paths(
        &self,
        lang: hbs_schema::language::Language,
        show: &dyn Fn(&Path) -> String,
    ) -> String {
        self.message_with(lang, Places::Shown(show))
    }
    fn message_with(&self, lang: hbs_schema::language::Language, places: Places<'_>) -> String {
        match self {
            Self::NoPlace => lang
                .label("Engine location unknown", "엔진 자리를 모름")
                .into(),
            Self::Missing { path } => hbs_schema::human_format!(
                lang,
                "Engine file missing: {}",
                "엔진 파일이 없음: {}",
                places.path(path)
            ),
            Self::SpawnFailed { path, error } => {
                // The client's words of its error (`ClientError::detail_with`): the process's
                // error with its locations, and the engine's words, named by `places`.
                hbs_schema::human_format!(
                    lang,
                    "Could not start engine: {}: {}",
                    "엔진을 띄울 수 없음: {}: {}",
                    places.path(path),
                    error.detail_with(lang, places)
                )
            }
        }
    }
    /// The engine's file the reason names (`None` for an unknown place).
    pub fn path(&self) -> Option<&Path> {
        match self {
            Self::NoPlace => None,
            Self::Missing { path } | Self::SpawnFailed { path, .. } => Some(path),
        }
    }
}

pub struct Station {
    snapshot: Arc<StationSnapshot>,
    place: Option<EnginePlace>,
    control: Option<Rc<RefCell<EngineControl>>>,
    heartbeat: Option<Task<()>>,
    abandoned: bool,
    bench_port: Option<Rc<RefCell<dyn hbs_engine_client::BenchControl>>>,
    bench_serial: u64,
    /// The number of the last recovery without a connection (FX-SAFE).
    recovery_number: u64,
    /// The number of the last read of this PC's energization ledger that began, and that of the
    /// read the snapshot's `ledger` is (BB-X-4, [`LedgerTicket`]).
    ledger_begun: u64,
    ledger_held: u64,
    /// The number of the last request of this PC's permits (UXR-W3I).
    permit_number: u64,
}
impl EventEmitter<StationEvent> for Station {}
impl Station {
    pub fn new(place: Option<EnginePlace>, _: &mut Context<Self>) -> Self {
        Self {
            control: None,
            heartbeat: None,
            abandoned: false,
            bench_port: None,
            bench_serial: 0,
            recovery_number: 0,
            ledger_begun: 0,
            ledger_held: 0,
            permit_number: 0,
            place: place.clone(),
            snapshot: Arc::new(StationSnapshot {
                engine: place.ok_or(EngineUnavailable::NoPlace),
                session: SessionState::Idle,
                bench: BenchSnapshot::default(),
                generation: 0,
                run_monitor: None,
                monitor_shown: monitor::MonitorShown::Bench,
            }),
        }
    }
    /// The configured place survives a failed launch. A later explicit start checks it again.
    pub fn can_attempt_launch(&self) -> bool {
        self.place.is_some()
    }
    /// The ready handle for a request on an already-open engine.
    pub fn ready_control(&self) -> Option<(u64, Rc<RefCell<EngineControl>>)> {
        if self.snapshot.session != SessionState::Ready {
            return None;
        }
        Some((self.snapshot.generation, self.control.clone()?))
    }
    pub fn snapshot(&self) -> Arc<StationSnapshot> {
        self.snapshot.clone()
    }
}

pub use hbs_engine_client::{
    DigestExclusion, DigestMatch, DigestSubject, PackAction, PackArgv, PackConflict, PackGrant,
    PackInspection, PackMember, PackOperation, PackPin, PackReport, PackTransport,
    PackVerification, ReportPlace, ReportState, VerificationLevel,
};

#[cfg(test)]
mod engine_words {
    use super::*;
    use hbs_schema::language::Language;

    /// Review FU3 (fix round 2, N2 and N3): an engine that cannot be used names each location
    /// its words carry (its file, the program and folder a failed start's error names) as the
    /// caller names them, and with the path as the caller's answer the words are those of
    /// `message_in`; so do the station's refusal and the session's end that hold it. Catches a
    /// location written by itself in an AI operation's words, and words that drift from the
    /// screen's.
    #[test]
    fn an_engines_words_name_its_locations_as_the_caller_names_them() {
        let program = Path::new(r"C:\EXAMPLE\install\hbs.txt");
        let folder = Path::new(r"C:\EXAMPLE\install");
        // A launch the process layer refuses before anything starts: its error names the
        // program it was asked to start.
        let launch = || futures::executor::block_on(hbs_engine_client::launch(program)).err();
        let Some(error) = launch() else {
            panic!("a program that is no .exe starts");
        };
        // The process layer's refusal of a missing working folder (the folder the engine is
        // started in), worded as it words itself (`hbs_rpc`'s
        // `a_missing_working_folder_is_the_path_of_its_refusal`; its kind is no part of them):
        // its error names that folder.
        let Some(hbs_engine_client::ClientError::Launch(mut cwd)) = launch() else {
            panic!("a program that is no .exe starts");
        };
        cwd.operation = "validate cwd".into();
        cwd.detail = "existing absolute directory required".into();
        cwd.path = Some(folder.to_path_buf());
        // The screen's words, by hand (they are what they were before the places), and an AI
        // operation's words with the program and the folder by their places.
        let reasons = [
            (
                EngineUnavailable::Missing {
                    path: program.into(),
                },
                [
                    r"Engine file missing: C:\EXAMPLE\install\hbs.txt",
                    r"엔진 파일이 없음: C:\EXAMPLE\install\hbs.txt",
                ],
                "Engine file missing: PROGRAM",
            ),
            (
                EngineUnavailable::SpawnFailed {
                    path: program.into(),
                    error: Arc::new(error),
                },
                [
                    r"Could not start engine: C:\EXAMPLE\install\hbs.txt: validate executable · an .exe path is required · C:\EXAMPLE\install\hbs.txt",
                    r"엔진을 띄울 수 없음: C:\EXAMPLE\install\hbs.txt: validate executable · an .exe path is required · C:\EXAMPLE\install\hbs.txt",
                ],
                "Could not start engine: PROGRAM: validate executable · an .exe path is required · PROGRAM",
            ),
            (
                EngineUnavailable::SpawnFailed {
                    path: program.into(),
                    error: Arc::new(hbs_engine_client::ClientError::Launch(cwd)),
                },
                [
                    r"Could not start engine: C:\EXAMPLE\install\hbs.txt: validate cwd · existing absolute directory required · C:\EXAMPLE\install",
                    r"엔진을 띄울 수 없음: C:\EXAMPLE\install\hbs.txt: validate cwd · existing absolute directory required · C:\EXAMPLE\install",
                ],
                "Could not start engine: PROGRAM: validate cwd · existing absolute directory required · FOLDER",
            ),
        ];
        let placed = |path: &Path| {
            if path == program {
                "PROGRAM".to_owned()
            } else if path == folder {
                "FOLDER".to_owned()
            } else {
                "OTHER".to_owned()
            }
        };
        for (reason, [english, korean], operation) in reasons {
            assert_eq!(reason.path(), Some(program));
            let station = StationError::Unavailable(reason.clone());
            let end = SessionEnd::Unavailable(reason.clone());
            for (lang, screen) in [(Language::English, english), (Language::Korean, korean)] {
                assert_eq!(reason.message_in(lang), screen);
                assert_eq!(end.message_in(lang), screen);
                let display = |path: &Path| path.display().to_string();
                assert_eq!(reason.message_with_paths(lang, &display), screen);
                assert_eq!(
                    station.message_with_paths(lang, &display),
                    station.message_in(lang)
                );
                assert_eq!(
                    station.reason_with_paths(lang, &display),
                    station.reason_in(lang)
                );
                for words in [
                    reason.message_with_paths(lang, &placed),
                    station.message_with_paths(lang, &placed),
                    end.message_with_paths(lang, &placed),
                ] {
                    assert!(!words.contains("install"), "{words}");
                    assert!(!words.contains("OTHER"), "{words}");
                }
            }
            assert_eq!(
                reason.message_with_paths(Language::English, &placed),
                operation
            );
            assert_eq!(
                station.message_with_paths(Language::English, &placed),
                format!(
                    "Unavailable ({}{})",
                    operation[..1].to_lowercase(),
                    &operation[1..]
                )
            );
        }
    }

    /// Judgment J91 (review FU3 lens A re-review, the same shape as R-F2): the engine's own words
    /// in an error reply (its text, its detail, its host's reason) name their host locations as
    /// the caller names them, in the words of a start the engine answered with an error and in a
    /// bench fault; the person's words keep them as written. Catches an engine's error reply
    /// given to an AI operation with the absolute path of this PC's store or of a bench file.
    #[test]
    fn an_engines_error_words_name_their_locations_as_the_caller_names_them() {
        let store = r"C:\EXAMPLE\machine\permits.json";
        let reply = hbs_engine_client::ErrorObject {
            code: 106,
            message: "invalid_request".into(),
            data: hbs_engine_client::ErrorData {
                kind: hbs_engine_client::Known::Known(
                    hbs_engine_client::ControlErrorKind::InvalidRequest,
                ),
                detail: Some(format!("{store}: EXAMPLE system text")),
                reason: Some(Box::new(hbs_engine_client::ErrorReason {
                    english: r"hbs: C:\EXAMPLE\desk.bench.toml: invalid TOML: EXAMPLE".into(),
                    korean: r"hbs: C:\EXAMPLE\desk.bench.toml: TOML이 아니다: EXAMPLE".into(),
                })),
            },
        };
        let error = ClientError::Remote(reply);
        let fault = BenchFault::Client(error.clone());
        let started = EngineUnavailable::SpawnFailed {
            path: Path::new(r"C:\EXAMPLE\install\hbs.exe").into(),
            error: Arc::new(error),
        };
        let placed = |path: &Path| {
            if path.ends_with("permits.json") {
                "STORE".to_owned()
            } else if path.ends_with("hbs.exe") {
                "PROGRAM".to_owned()
            } else {
                "BENCH".to_owned()
            }
        };
        assert_eq!(
            fault.description_with(Language::English, Places::Shown(&placed)),
            "Code 106 · Invalid request · Engine raw text: STORE: EXAMPLE system text · Reason · hbs: BENCH: invalid TOML: EXAMPLE"
        );
        assert_eq!(
            started.message_with_paths(Language::Korean, &placed),
            "엔진을 띄울 수 없음: PROGRAM: 코드 106 · 요청이 올바르지 않음 · 엔진 원문: STORE: EXAMPLE system text · 이유 · hbs: BENCH: TOML이 아니다: EXAMPLE"
        );
        for lang in Language::ALL {
            for screen in [fault.description_in(lang), started.message_in(lang)] {
                assert!(screen.contains(store), "{screen}");
                assert!(screen.contains(r"C:\EXAMPLE\desk.bench.toml"), "{screen}");
            }
            assert_eq!(
                fault.description_with(lang, Places::Written),
                fault.description_in(lang)
            );
        }
    }
}
