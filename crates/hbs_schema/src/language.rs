//! Language of human-readable presentation. Wire, record and document values use their
//! own vocabulary regardless of this selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Language {
    #[default]
    English,
    Korean,
}
impl Language {
    pub const ALL: [Self; 2] = [Self::English, Self::Korean];
    pub const fn labels(self) -> fn(&'static str, &'static str) -> &'static str {
        match self {
            Self::English => |en, _| en,
            Self::Korean => |_, ko| ko,
        }
    }
    pub const fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Korean => "ko",
        }
    }
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.code() == code)
    }
    pub const fn label(self, english: &'static str, korean: &'static str) -> &'static str {
        self.text(Phrase::new(english, korean))
    }
    pub const fn text(self, phrase: Phrase) -> &'static str {
        match self {
            Self::English => phrase.english,
            Self::Korean => phrase.korean,
        }
    }
}

/// Static labels and templates must supply both languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phrase {
    pub english: &'static str,
    pub korean: &'static str,
}
impl Phrase {
    pub const fn new(english: &'static str, korean: &'static str) -> Self {
        assert!(!english.is_empty() && !korean.is_empty());
        assert!(
            matching_arguments(english, korean),
            "translations require the same substitution arguments"
        );
        Self { english, korean }
    }
}
// Braced names are substitution arguments. Compare their multiplicities, allowing a
// translation to reorder arguments. Braces in source values are never inspected.
pub const fn matching_arguments(a: &str, b: &str) -> bool {
    const fn count(hay: &[u8], key: &[u8], start: usize, end: usize) -> usize {
        let mut found = 0;
        let mut i = 0;
        while i < hay.len() {
            if hay[i] == b'{' {
                let mut j = 0;
                while start + j < end && i + j < hay.len() && hay[i + j] == key[start + j] {
                    j += 1;
                }
                if j == end - start {
                    found += 1;
                }
            }
            i += 1;
        }
        found
    }
    const fn valid(a: &[u8], b: &[u8]) -> bool {
        let mut i = 0;
        while i < a.len() {
            if a[i] == b'}' {
                return false;
            }
            if a[i] == b'{' {
                let start = i;
                i += 1;
                while i < a.len() && a[i] != b'}' {
                    if a[i] == b'{' {
                        return false;
                    }
                    i += 1;
                }
                if i == a.len() || count(a, a, start, i + 1) != count(b, a, start, i + 1) {
                    return false;
                }
            }
            i += 1;
        }
        true
    }
    valid(a.as_bytes(), b.as_bytes()) && valid(b.as_bytes(), a.as_bytes())
}

macro_rules! vocabulary {
    ($($id:ident => ($en:literal, $ko:literal),)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum StatusWord { $($id,)* }
        impl StatusWord {
            pub const ALL: &'static [Self] = &[$(Self::$id,)*];
            pub fn label_with(self, select: fn(&'static str,&'static str)->&'static str)->&'static str {
                let p=self.phrase();select(p.english,p.korean)
            }
            pub const fn phrase(self) -> Phrase {
                match self { $(Self::$id => Phrase::new($en, $ko),)* }
            }
            pub const fn text(self, language: Language) -> &'static str {
                language.text(self.phrase())
            }
        }
    }
}
vocabulary! {
    Saved => ("Saved", "저장됨"),
    StaticCheck => ("Static check", "정적 검사"),
    Preflight => ("Preflight", "사전 점검"),
    SimulationRun => ("Simulation run", "시뮬레이션 실행"),
    BenchRun => ("Bench run", "벤치 실행"),
    Plan => ("Plan", "계획"),
    Running => ("Running", "실행 중"),
    Measurement => ("Measurement", "측정"),
    Record => ("Record", "기록"),
    Commanded => ("Commanded", "지령"),
    Acknowledged => ("Acknowledged", "응답 확인"),
    CommandedUnconfirmed => ("Commanded (unconfirmed)", "지령(미확인)"),
    SetpointReadback => ("Setpoint readback", "설정값 되읽기"),
    Unknown => ("Unknown", "알 수 없음"),
    OperatorAnswer => ("Operator answer", "사람의 답"),
    // A value a code command computed from its arguments (ADR 0059); its inputs' origins follow
    // in parentheses (`ux.md` 3).
    Computed => ("Computed", "계산"),
    Simulation => ("Simulation", "시뮬레이션"),
    BenchDriver => ("Bench driver", "벤치 드라이버"),
    Disconnected => ("Disconnected", "연결 안 됨"),
    Connecting => ("Connecting", "연결 중"),
    Connected => ("Connected", "연결됨"),
    IdentityMismatch => ("Identity mismatch", "신원 불일치"),
    IdentityUnverifiable => ("Identity unverifiable", "신원 확인 불가"),
    NoResponse => ("No response", "응답 없음"),
    StateUnknown => ("State unknown", "상태 알 수 없음"),
    Match => ("Match", "일치"),
    NoDeclaration => ("No declaration", "선언 없음"),
    CannotVerify => ("Cannot verify", "확인할 수 없음"),
    Mismatch => ("Mismatch", "불일치"),
    InUseBySession => ("In use by session X", "세션 X가 사용 중"),
    MayStillBeEnergized => ("May still be energized", "통전 가능성 남음"),
    InJob => ("In Job", "Job 안"),
    OutsideJob => ("Outside Job", "Job 밖"),
    TerminateOnClose => ("Terminate on close", "닫힐 때 종료"),
    KeepRunningOnClose => ("Keep running on close", "닫힐 때 종료 안 함"),
    BreakawayAllowed => ("Breakaway allowed", "분리 가능"),
    BreakawayProhibited => ("Breakaway prohibited", "분리 불가"),
    Disarmed => ("Disarmed", "무장 안 됨"),
    Armed => ("Armed", "무장됨"),
    Paused => ("Paused", "일시 정지"),
    MakingSafe => ("Making safe", "안전화 중"),
    SafeConfirmed => ("Safe (confirmed)", "안전(확인됨)"),
    SafeStateCommandedUnverifiable => ("Safe state commanded (unverifiable)", "안전 지령됨(확인 불가)"),
    SafetyUnconfirmed => ("Safety unconfirmed", "안전 미확인"),
    Confirmed => ("Confirmed", "확인됨"),
    CommandedUnverifiable => ("Commanded (unverifiable)", "지령됨(확인 불가)"),
    Failed => ("Failed", "실패"),
    Declared => ("Declared", "선언됨"),
    MatchesOwnSimulation => ("Matches own simulation", "자기 시뮬레이션과 일치"),
    ReadVerifiedOnThisDevice => ("Read verified on this device", "이 장비에서 읽기 검증"),
    OperationAndSafetyVerifiedOnThisDevice => ("Operation and safety verified on this device", "이 장비에서 동작·안전 검증"),
    Passed => ("Passed", "통과"),
    Indeterminate => ("Indeterminate (reason)", "판정 불가(이유)"),
    NotEvaluated => ("Not evaluated (reason)", "미평가(이유)"),
    Error => ("Error", "오류"),
    Skipped => ("Skipped (reason)", "건너뜀(이유)"),
    Aborted => ("Aborted", "중단"),
    NoVerdict => ("No verdict", "판정 없음"),
    Current => ("Current", "현재"),
    Stale => ("Stale", "낡음"),
    Unavailable => ("Unavailable (reason)", "쓸 수 없음(이유)"),
    Unchanged => ("Unchanged", "같음"),
    Moved => ("Moved", "옮겨짐"),
    Gone => ("Gone", "사라짐"),
    DocumentIsNotOpen => ("Document is not open", "문서가 열려 있지 않음"),
    Requested => ("Requested", "요청됨"),
    AwaitingEngineResponse => ("Awaiting engine response", "엔진 응답 대기"),
    OpeningSession => ("Opening session", "세션 시작 중"),
    Starting => ("Starting", "시작 중"),
    StopRequested => ("Stop requested", "정지 요청됨"),
    Stopped => ("Stopped", "정지 완료"),
    Finished => ("Finished", "끝남"),
    NoActiveRun => ("No active run", "진행 중인 실행 없음"),
    ActionCommand => ("Action command", "동작 지령"),
    EndOfPreviousLine => ("End of previous line", "앞 줄 끝"),
    EndOfCall => ("End of call", "call 끝"),
    ConditionMet => ("Condition met", "조건 성립"),
    WindowStart => ("Window start", "창 시작"),
    // A slot's lines count from its start (ADR 0067).
    SlotStart => ("Slot start", "슬롯 시작"),
    ControlLost => ("Control lost", "제어 상실"),
    PausedBreakpoint => ("Paused · Breakpoint", "일시 정지 · 중단점"),
    PausedFailureOrError => ("Paused · Failure or error", "일시 정지 · 실패 또는 오류"),
    PauseLimitReachedAwaitingEngineObservation => ("Pause limit reached · Awaiting engine observation", "일시 정지 한계 도달 · 엔진 관찰 대기"),
    BreakpointAwaitingConfirmation => ("Breakpoint awaiting confirmation", "중단점 확인 대기"),
    BreakpointLocationLost => ("Breakpoint location lost", "중단점 위치 잃음"),
    CannotPauseOnATeardownLine => ("Cannot pause on a teardown line", "정리 줄에서는 멈출 수 없음"),
    LineOutsideThePlan => ("Line outside the plan", "계획에 없는 줄"),
    OutsideSelectedRunScope => ("Outside selected run scope", "선택한 실행 범위 밖"),
    ObserverDeclaration => ("Observer declaration", "관측자 선언 줄"),
    BlockHasNoExecutableLine => ("Block has no executable line", "실행할 줄이 없는 블록"),
    // A breakpoint the person turned off: it stays and never stops (contract change UXR-C4,
    // ADR 0072 decision 2; `ux.md` 7.2, package UXR-W3M). Not a cleared one.
    BreakpointOff => ("Breakpoint off", "중단점 꺼 둠"),
    UnavailableCouldNotSend => ("Unavailable (could not send)", "쓸 수 없음(보내지 못함)"),
    UnavailableGuardRefused => ("Unavailable (guard refused)", "쓸 수 없음(가드 거부)"),
    UnavailableDeviceRefused => ("Unavailable (device refused)", "쓸 수 없음(장비 거부)"),
    UnavailableDriverRefused => ("Unavailable (driver refused)", "쓸 수 없음(드라이버 거부)"),
    ManualSessionLimit => ("Manual session limit", "수동 세션 한계"),
    BenchFile => ("Bench file", "벤치 파일"),
    // A bench value this PC's local layer wrote (ADR 0057).
    BenchLocalLayer => ("Local bench layer", "벤치 로컬 층"),
    DutProfile => ("DUT profile", "DUT 프로필"),
    DriverDeclaration => ("Driver declaration", "드라이버 선언"),
    Engine => ("Engine", "엔진"),
    File => ("File", "파일"),
    // The reasons of a run suite (ADR 0058): not evaluated after the stop policy stopped the
    // suite, an error because the suite's setup failed.
    SuiteStopped => ("Suite stopped", "묶음 중단"),
    SuiteSetupFailed => ("Suite setup failed", "묶음 준비 실패"),
    Unsaved => ("Unsaved", "저장 안 됨"),
    Saving => ("Saving", "저장 중"),
    Problem => ("Problem", "문제"),
    Warning => ("Warning", "경고"),
    Hint => ("Hint", "힌트"),
    // The "AI 조작" axis: the state of one operation card (contract 59, 4.1), in the order a
    // card passes through them.
    CheckingAvailability => ("Checking availability", "가용성 확인 중"),
    AwaitingApproval => ("Awaiting approval", "허용 기다림"),
    Performing => ("Performing", "수행 중"),
    AwaitingArmingConfirmation => ("Awaiting arming confirmation", "무장 확인 기다림"),
    AwaitingBenchRunConfirmation => ("Awaiting bench run confirmation", "벤치 실행 확인 기다림"),
    AwaitingPreRunConfirmation => ("Awaiting pre-run confirmation", "실행 전 확인 기다림"),
    AwaitingTheWizard => ("Awaiting the wizard", "마법사 기다림"),
    Performed => ("Performed", "수행함"),
    CouldNotPerform => ("Could not perform (reason)", "수행하지 못함(이유)"),
    Refused => ("Refused (reason)", "거부됨(이유)"),
    Withdrawn => ("Withdrawn", "철회됨"),
    // The "AI 조작 승인" axis: how a performing, waiting or ended card was approved.
    Allowed => ("Allowed", "허용됨"),
    AlwaysAllowedInThisConversation => ("Always allowed (this conversation)", "늘 허용(이 대화)"),
    ProceededWithoutApproval => ("Proceeded without approval", "승인 없이 진행"),
    // The "키의 출처" axis: where a binding of the effective table comes from (ADR 0064,
    // `hbs_keymap.md` 9.2), the key editor's source column.
    KeySourceDefault => ("Default", "기본"),
    KeySourceUser => ("User", "사용자"),
    KeySourceLocked => ("Locked", "잠김"),
    KeySourceFixed => ("Fixed", "고정"),
    // The "키의 충돌" axis: a binding the effective table's conflicts leave behind or make wait
    // (`hbs_keymap.md` 10).
    KeyOverriddenByUser => ("Overridden (user key)", "가려짐(사용자 키)"),
    KeyOverridden => ("Overridden", "가려짐"),
    KeyConflict => ("Key conflict", "키 겹침"),
    KeyConflictWaiting => ("Key conflict (1 s wait)", "키 겹침(대기 1초)"),
    // A step's slot (ADR 0067): the warning of a slot that did not keep its time, where a slot
    // started, and what was late (`Paused` is the word of the debug axis above).
    SlotTimeOverrun => ("Slot time overrun", "슬롯 시간 넘김"),
    FirstSlot => ("First slot", "첫 슬롯"),
    Grid => ("Grid", "격자"),
    AfterOverrun => ("After overrun", "넘김 뒤"),
    AfterEndRead => ("After end read", "끝 읽기 뒤"),
    AfterPause => ("After pause", "일시 정지 뒤"),
    LinesLate => ("Lines late", "줄이 늦음"),
    NextSlotNotReady => ("Next slot not ready", "다음 슬롯 준비가 늦음"),
    ArrivedLate => ("Arrived late", "늦게 도착"),
    OutcomeUnknown => ("Outcome unknown", "결과 불명"),
    IncompleteRecord => ("Incomplete record", "기록 미완"),
    AttachmentDoesNotMatchTheRecord => ("Attachment does not match the record", "첨부가 기록과 맞지 않음"),
    Unresolved => ("Unresolved", "풀리지 않음"),
    NotPermitted => ("Not permitted", "허용 안 됨"),
    NotProvided => ("Not provided", "제공 안 됨"),
    Unset => ("Unset", "설정 안 함"),
    BeforeWindow => ("Before window", "창 이전"),
    StimulusUnconfirmed => ("Stimulus unconfirmed", "자극 미확인"),
    SoftwareLimitOnly => ("Software limit only", "소프트웨어 한계뿐"),
    CannotVerifySetpoint => ("Cannot verify setpoint", "설정값을 확인할 수 없음"),
    BelowRatedMinimum => ("Below rated minimum", "정격 하한 미만"),
    VendorSpecific => ("Vendor-specific", "벤더 고유"),
    ManualIntervention => ("Manual intervention", "수동 개입"),
    ReleasedByEngine => ("Released by engine", "엔진이 해제"),
    SetupFailed => ("Setup failed", "준비 실패"),
    FileSetupFailed => ("File setup failed", "파일 준비 실패"),
    TeardownFailed => ("Teardown failed", "정리 실패"),
    ExtendPause => ("Extend pause", "정지 유지"),
    StepOver => ("Step Over", "Step Over"),
    StepIn => ("Step In", "Step In"),
    StepOut => ("Step Out", "Step Out"),
    OnlyIndentationChanged => ("Only indentation changed", "들여쓰기만 바뀜"),
    ParentChanged => ("Parent changed", "소속 바뀜"),
    UnknownDurationOrCount => ("Unknown duration or count", "모름"),
    NoSelection => ("No selection", "선택 없음"),
    NotACommandLine => ("Not a command line", "명령 줄 아님"),
    NoDutModel => ("No DUT model", "DUT 모델 없음"),
    CannotSimulate => ("Cannot simulate", "시뮬레이션할 수 없음"),
    ImageStateUnknown => ("Image state unknown", "이미지 상태 알 수 없음"),
    LateRestartNotUsed => ("Late restart (not used)", "늦은 재시작(쓰지 않음)"),
    LateRestartFailed => ("Late restart failed", "늦은 재시작 실패"),
    LateAdapterEnd => ("Late adapter end", "늦은 어댑터 종료"),
    LateAdapterEndUnconfirmed => ("Late adapter end unconfirmed", "늦은 어댑터 종료 확인 못 함"),
    NoAdapterEndedByLadder => ("No adapter (ended by the ladder)", "어댑터 없음(사다리가 끝냄)"),
    NoCode => ("No code", "코드 없음"),
    InDevelopment => ("In development", "개발 중"),
    ChangedSinceApproval => ("Changed since approval", "허용 뒤 바뀜"),
    TemplateUnverified => ("Template (unverified)", "템플릿(미검증)"),
    NoSandbox => ("No sandbox", "샌드박스 없음"),
    ProductLocationUnverified => ("Product location (unverified)", "제품 자리(미검증)"),
    ProductLocationVerified => ("Product location (verified)", "제품 자리(확인됨)"),
    ValueUnknownToThisVersion => ("Value unknown to this version", "이 버전이 모르는 값"),
    AgentOpening => ("Opening agent session", "에이전트 세션 여는 중"),
    AgentClosing => ("Closing agent session", "에이전트 세션 닫는 중"),
    AgentClosed => ("Agent session closed", "에이전트 세션 닫힘"),
    AgentInfo => ("Agent info", "에이전트 정보"),
    AgentWarning => ("Agent warning", "에이전트 경고"),
    AgentError => ("Agent error", "에이전트 오류"),
    ExplicitlyPermitted => ("Explicitly permitted", "명시 허용"),
    CannotConvert => ("Cannot convert", "변환할 수 없음"),
    // The CSV draft import (ADR 0056): the line a CSV row that did not convert stays as, the
    // word of a document that holds such lines (`<n>` is their count), and the two reasons of a
    // draft alone (the others are the refusal's reasons).
    UnconvertedLine => ("Unconverted line", "변환 안 된 줄"),
    DraftUnconvertedLines => ("Draft (<n> unconverted lines)", "초안(변환 안 된 줄 <n>)"),
    AnotherRowOfTheSlot => ("Another row of the slot", "슬롯의 다른 행"),
    HoldingNotReleased => ("Holding not released", "놓지 않은 보유"),
    NoOperator => ("No operator", "운영자 없음"),
    OperatorDidNotAnswerInTime => ("Operator did not answer in time", "운영자 응답 시간 넘김"),
    // Why a bench device is unavailable: neither layer of the bench writes its address (ADR 0057).
    NoAddress => ("No address", "주소 없음"),
    // Why an AI operation's argument is not taken (contract 59, 4.4); the path follows the word
    // after one space.
    PathInsideAConversationFolder => ("Path inside a conversation folder", "대화 폴더 안의 경로"),
    NotARecentFolder => ("Not a recent folder", "최근 폴더가 아님"),
    PathOutsideTheProject => ("Path outside the project", "프로젝트 밖의 경로"),
    CouldNotCheckThePath => ("Could not check the path", "경로를 확인하지 못함"),
    NoSuchFileInTheProject => ("No such file in the project", "프로젝트에 없는 파일"),
    // The lines under the conversation panel's head (contract 59, 4.1, 4.2, 6).
    AiOperationsUnavailable => ("AI operations · Unavailable (reason)", "AI 조작 · 쓸 수 없음(이유)"),
    AiOperationsProceedingWithoutApproval => ("AI operations · Proceeding without approval (setting 11)", "AI 조작 · 승인 없이 진행(설정 11)"),
    AiOperationsAlwaysAllowed => ("AI operations · Always allowed (this conversation)", "AI 조작 · 늘 허용(이 대화)"),
    // The row of a record an AI operation started (contract 59, 8); the agent and the approval
    // follow after ` · `.
    StartedByAnAiAgent => ("Started · AI agent", "시작 · AI 에이전트"),
    // Why the conversation's operation channel ended (contract 59, 6); a failed pipe adds `: `
    // and the system's text.
    ChannelClosed => ("Channel closed", "통로가 닫힘"),
    // The bench setup wizard's Driver step for the type the product's debugger pack templates
    // implement, while no driver of the registry implements it (package ONB-2, IMP-003).
    NoDebuggerPack => ("No debugger pack", "디버거 팩 없음"),
    // A stated digest held against the bytes read (ADR 0060): a pack folder's digest, or the
    // SHA-256 of a pack archive, which an archive's install needs.
    DigestMatches => ("Digest matches", "다이제스트 일치"),
    DigestMismatch => ("Digest mismatch", "다이제스트 불일치"),
    UnavailableNoExpectedDigest => ("Unavailable (no expected digest)", "쓸 수 없음(기대 다이제스트 없음)"),
    // The lines of a slot (ADR 0067): the event a line of an ordered expectation was judged on
    // (`{k}` its place), the verdict line of an end read, the computed interval of a slot.
    EventOrdinal => ("Event {k}", "{k}번째 사건"),
    EndRead => ("End read", "끝 읽기"),
    Nominal => ("Nominal", "명목"),
    // The raw marker (`ux.md` 13.1, ADR 0070, package UXR-L2): before a text from outside the
    // product that a product text shows unchanged, with its sender's name when it is known
    // ([`RawSource`]). It is followed by `: ` and the text, or heads a column of such texts.
    RawText => ("Raw text", "원문"),
    OsRawText => ("OS raw text", "운영체제 원문"),
    DeviceRawText => ("Device raw text", "장비 원문"),
    ParserRawText => ("Parser raw text", "해석기 원문"),
    PackRawText => ("Pack raw text", "팩 원문"),
    AgentRawText => ("Agent raw text", "에이전트 원문"),
    EngineRawText => ("Engine raw text", "엔진 원문"),
    // A test row of the explorer whose test no record of the chosen DUT profile and target
    // holds (contract change UXR-C2, ADR 0071; `ux.md` 2.1.3, package UXR-TEST). No verdict and
    // no pass: it stands alone in the verdict's place. Also a reason: `쓸 수 없음(기록 없음)`.
    NoRecord => ("No record", "기록 없음"),
    // A conformance test of the app, whatever its result (contract change UXR-C4, ADR 0072
    // decision 4; `ux.md` 2.4, package UXR-W3O): it was held against the independent simulator.
    NotVerifiedOnRealEquipment => ("Not verified on real equipment", "실장비 검증 아님"),
}

/// Who sent a text from outside the product that a product text shows unchanged (`ux.md` 13.1,
/// the raw marker's senders). [`RawSource::Unnamed`] is a text whose sender the showing crate
/// does not know.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RawSource {
    Unnamed,
    /// The operating system: the text of a failed system call.
    Os,
    /// A device's reply.
    Device,
    /// A third-party parser (the TOML parser's message, for one).
    Parser,
    /// A pack's process or a pack's text.
    Pack,
    /// An AI agent.
    Agent,
    /// The engine side of the named limit (`ux.md` 13.1): its prose is still one English text.
    Engine,
}
impl RawSource {
    /// The marker of this sender in the fixed vocabulary.
    pub const fn word(self) -> StatusWord {
        match self {
            Self::Unnamed => StatusWord::RawText,
            Self::Os => StatusWord::OsRawText,
            Self::Device => StatusWord::DeviceRawText,
            Self::Parser => StatusWord::ParserRawText,
            Self::Pack => StatusWord::PackRawText,
            Self::Agent => StatusWord::AgentRawText,
            Self::Engine => StatusWord::EngineRawText,
        }
    }
    /// `{marker}: {text}` in `language`: the text unchanged after its marker.
    pub fn marked_in(self, language: Language, text: &str) -> String {
        format!("{}: {text}", self.word().text(language))
    }
}

impl crate::Origin {
    /// The word of `ux.md` 3's origin axis for this origin (package CALC-G): the one table the
    /// screens read, `측정` / `Measurement` for `measured`, `계산` / `Computed` for `computed`.
    /// A computed value's inputs are not in it: who holds them says them beside the word.
    pub const fn word(self) -> StatusWord {
        match self {
            Self::Commanded => StatusWord::Commanded,
            Self::Acknowledged => StatusWord::Acknowledged,
            Self::CommandedUnconfirmed => StatusWord::CommandedUnconfirmed,
            Self::SetpointReadback => StatusWord::SetpointReadback,
            Self::Measured => StatusWord::Measurement,
            Self::Unknown => StatusWord::Unknown,
            Self::Computed => StatusWord::Computed,
        }
    }
}

/// Render the reason inside the fixed two-language availability label.
pub fn unavailable(language: Language, reason: &str) -> String {
    let pattern = StatusWord::Unavailable.text(language);
    let prefix = pattern.split_once('(').map_or(pattern, |(head, _)| head);
    format!("{prefix}({reason})")
}

/// Select the product-owned template before interpolating document or device values.
#[macro_export]
macro_rules! human_format {
    ($language:expr,$english:literal,$korean:literal $(,$arg:expr)* $(,)?) => {
        match $language {
            $crate::language::Language::English => format!($english $(,$arg)*),
            $crate::language::Language::Korean => format!($korean $(,$arg)*),
        }
    };
}

/// Both presentations of a generated diagnostic. User and pack data are interpolated unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalizedText {
    pub english: String,
    pub korean: String,
}
impl LocalizedText {
    /// The one door that gives one text to both languages, for text from outside the product
    /// only (`ux.md` 13.1): the system's words, a device's reply, what a user or a pack wrote,
    /// a third-party parser's message, what an AI agent sent, and, while the named limit lasts,
    /// the prose of the engine side. Never a literal of product code, a `format!` of one, a
    /// `Display` or `Debug` of a product type, or one half of a pair. The text is kept as given;
    /// the raw marker is the showing crate's.
    pub fn raw(text: String) -> Self {
        Self {
            english: text.clone(),
            korean: text,
        }
    }
    /// A text from outside the product after the raw marker of its sender, in both languages
    /// (`{marker}: {text}`, [`RawSource::marked_in`]). The text is kept as given.
    pub fn raw_marked(source: RawSource, text: &str) -> Self {
        Self::render(|language| source.marked_in(language, text))
    }
    /// A one-text door that goes away (`hbs_schema.md` 「UXR-C1」): a crate of the named limit
    /// or of the screen side still uses it, at the places the test of ACC-7.24 lists. New code
    /// uses [`LocalizedText::raw`] for outside text or writes both languages.
    pub fn same(text: String) -> Self {
        Self::raw(text)
    }
    pub fn text(&self, lang: Language) -> &str {
        match lang {
            Language::English => &self.english,
            Language::Korean => &self.korean,
        }
    }
}
/// Format product text in each language before interpolating source values.
#[macro_export]
macro_rules! human_text {
    (|$lang:ident| $en:literal, $ko:literal $(, $arg:expr)* $(,)?) => {
        $crate::language::LocalizedText::render(|$lang| {
            $crate::human_format!($lang, $en, $ko $(, $arg)*)
        })
    };
    ($en:literal, $ko:literal $(, $arg:expr)* $(,)?) => {
        $crate::language::LocalizedText {
            english: format!($en $(, $arg)*),
            korean: format!($ko $(, $arg)*),
        }
    };
}

/// A one-text door that goes away, like [`LocalizedText::same`].
impl From<String> for LocalizedText {
    fn from(value: String) -> Self {
        Self::raw(value)
    }
}
/// A one-text door that goes away, like [`LocalizedText::same`].
impl From<&str> for LocalizedText {
    fn from(value: &str) -> Self {
        Self::raw(value.to_owned())
    }
}
impl LocalizedText {
    pub fn render(make: impl Fn(Language) -> String) -> Self {
        Self {
            english: make(Language::English),
            korean: make(Language::Korean),
        }
    }
}
