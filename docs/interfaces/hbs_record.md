# 접점 19: 기록 핵심과 머리의 가릴 필드 (`hbs_record`), 계약 29c가 넓힘

계약 19의 설명 문서 가운데 순수 부분(`hbs_record`)이다. 2단계의 계약 29c(묶음 B의 기록 부분 B, 꾸러미 S2-C2 행 d3)가 타입, 철자, 머리의 팩 목록과 단위 선언으로 넓혔다(15절). 꾸러미 S2-C3의 29c 단위가 기록 줄의 값(머리가 선언하지 않은 단위의 양을 쓴 그대로 지니는 값), 머리의 선택과 이미지 해시, 값의 `as` 철자 `path`와 `role`을 더했다(17절). 꾸러미 S2-C3 행 j0이 2단계 가드의 거부와 신원 확인, 거부된 읽기, 사전 점검의 거절, 보내는 것이 없는 안전 계획의 줄을 더했다(18절). 꾸러미 S2-C3의 수정 회차가 가드가 거부한 읽기의 원인, 호스트가 넘기지 않은 워터마크, 그리고 검토가 고치게 한 글과 기준을 더했다(19절). 2단계의 기준 기록이 입력으로 쓰는 계약 29의 시나리오 글은 16절이다(행 g). 1단계 시나리오를 2단계의 적재와 팩으로 다시 낸 기록 `a_<id>`와 2단계 기준 실행의 다이제스트 파일 `fixtures/s2/digests/runs.txt`는 16.6절이다(행 j3). 실행 폴더와 기록 파일의 몫(`hbs_run_store`)은 같은 계약의 저장 부분이고 `hbs_run_store.md`가 적는다. 줄을 바이트로 쓰고 읽는 것은 `hbs_wire`(계약 18)다. 코드와 fixture는 `crates/hbs_record/`에, 기준 기록은 `fixtures/s1/runs/`(1단계)와 `fixtures/s2/runs/`, `fixtures/s2/demo/runs/`(2단계)에, 다이제스트는 `fixtures/s1/digests/runs.txt`와 `fixtures/s2/digests/runs.txt`에 있다. 기록 부분 B는 묶음 B와 함께 2단계 끝에 동결했다(`hbs_wire.md` 14.1절).

- 크레이트: `hbs_record`. 순수 계층의 다섯째 층이다. `hbs_text`, `hbs_schema`, `hbs_script`에 의존한다. `hbs_script`는 내보내기(`src/export.rs`)와 줄 단위 내보내기(`src/lines.rs`)가 실행 폴더에 저장한 입력 사본의 테스트를 `hbs_script::parse`로 읽는 데 쓴다. fixture에서만, 기능 `fixtures`가 켜는 선택 의존으로 `hbs_catalog`, `hbs_bench`를 쓴다(머리가 인용하는 다이제스트가 그 크레이트의 fixture에 있다). 시험에서만 `proptest`를 쓴다. `hbs_plan`에는 의존하지 않는다: 단계 참조는 `hbs_schema`의 이름이므로 기록은 계획기 없이 읽고 접힌다.
- 하는 일: 엔진과 호스트가 내는 기록 줄의 타입 있는 모델, 기록을 판정과 종료 코드로 접는 fold, 종료 코드.
- 하지 않는 일: 바이트를 읽거나 쓰지 않는다(`hbs_wire`, `hbs_run_store`). 필드 이름을 모른다. 판정을 계산하지 않는다(엔진). 기록을 고치지 않는다.
- 기록이 실행의 진실이다. 결과와 종료 코드는 기록에서 접어 얻고 다른 곳에 저장하지 않는다.
- 상태: 1단계의 표면은 구현되었다(구현 꾸러미 S1-9, ACC-1.10의 기록 부분). 계약 29c가 넓힌 표면(15절, 17절)은 타입과 철자가 진짜이고, 그 줄의 fold(기록 부분 B, 6.5절)와 범위 깊이의 상한, 건너뜀 규칙의 종료 코드는 구현 꾸러미 S2-N11이 구현했다(12절, 14절의 41~53). 이 크레이트에 "이 단계에 없음"은 없다. 그 줄과 값의 바이트는 S2-N12(`hbs_wire`), 첨부 파일은 S2-N13(`hbs_run_store`)이 닫았다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 기록의 줄, 머리, 꼬리, 끝 상태표, 원천과 시계가 모든 줄에 붙는다 | 설계 7장, 14장의 기록 줄 |
| 판정 낱말 여덟과 무게, 문맥이 결과의 종류를 정한다, 판정 없음은 통과가 아니다 | 설계 6.6절, 6.7절. ADR 0024 C. `quality-rules.md` ER-8 |
| 종료 코드 0~4 | 설계 7장 |
| 단계를 섞지 않는다, 위치를 섞지 않는다, 시각에는 시계 이름이 붙는다, 없는 것은 없다고 보인다 | 설계 1장의 정직성 규칙 |
| 모르는 것은 값이다: 모르는 결과, 알아듣지 못한 응답은 원문과 함께 남긴다 | `quality-rules.md` FB-2, FB-5, ER-3, I7 |
| 한계 거부는 값이 어긴 규칙(최대 초과, 음의 값, 견줄 수 없음)과 값의 출처를 적고, 최대 초과와 하한 미만은 한계의 이름도 적는다 | 설계 7장. HB-12 |
| 공개 표면, 줄의 꼴(3.10절), fold 규칙(3.7절), 다이제스트(3.11절), fixture의 목록 | 꾸러미 S1-C 계획 3.7절, 3.10절, 3.11절, 계약 19, 5장 |
| 시뮬레이션 실행의 안전 계획과 끝 안전화(OD-9), 줄의 꼴과 가릴 필드(OD-13), fold의 무게와 정리 실패(OD-14), 사전 조건의 원인(OD-29), 실행의 고장(OD-31), 끝 상태와 종료 코드(OD-34), `setup`·`teardown`의 판정 줄은 검사가 아니다(OD-35) | 꾸러미 S1-C의 결정 |
| 엔진의 줄 순서와 판정 줄이 적는 것(계획 2.3절), 응답의 대응표(계약 21) | 꾸러미 S1-C 계획 |
| 계약 29c: 줄 종류와 멤버, 머리의 팩 목록(`id`, `version`, `digest`, `state`, 읽지 않은 자리의 항목)과 단위 선언, 값의 `as`, 새 입력 종류, fold 규칙 B, 첨부 | 꾸러미 S2-C 계획 4절 계약 29(29c, "The unit table of a record"), 2절의 9, 13, 14, 18, 19, 부록 C 3.3. 결정 OD-6, OD-8, OD-9, OD-62, OD-69. [ADR 0028](../adr/0028-stage-2-contract-decisions.md) B, D, E. S2-C 결정 7절, 11절, 12절의 1 |
| 계약 29c(S2-C3): 기록 쪽 값(`LineValue`, `LineQuantity`, `LineLimitNote`, `UnknownUnit`), 머리의 선택(`selection`)과 이미지 해시(`images`), `as`의 `path`와 `role`, 머리 단위 선언의 문제가 보이는 자리, `MAX_SCOPE_DEPTH`의 셈 | 계획 2절의 18, 계약 29 "The unit table of a record". OD-66 (a), 설계 7장("실행을 시작할 때 해시를 내어 기록 머리에 남긴다"). S2-C 결정 23절의 3, 5, 6과 그 넘김("d3 7"), 24절의 9, 10. 꾸러미 S2-C3 지시의 "결정 23절의 넓힘" 2~6 |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 14절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 9절 53, 12절). 계약 29c의 행이 정한 것은 14절의 23부터, S2-C3의 29c 단위가 정한 것은 35부터, 구현 꾸러미 S2-N11이 정한 것은 41부터다. 그 확인은 14절의 머리에 적었다.

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Name`, `TypeId`, `TypeName`, `Digest`, `StepRef`, `Source`, `ClockName`, `Origin`, `EffectClass`, `Value`, `Quantity`, `Decimal`, `Verdict`, `SkipReason`, `UnitDecl`, `LimitNote`, `Detail`, `Nanos`, `TimeSpan`, `TimeInterval`, `Severity`, `Layer`는 `hbs_schema`의 것, `ByteRange`, `Position`은 `hbs_text`의 것이다. `// 29c` 표시는 계약 29c가 더하거나 바꾼 것이다(15절). `// 29c(S2-C3)` 표시는 그 가운데 꾸러미 S2-C3의 29c 단위가 더하거나 바꾼 것이다(17절). `// 29c(j0)` 표시는 꾸러미 S2-C3 행 j0이 더하거나 바꾼 것이다(18절). `// 29c(수정)` 표시는 꾸러미 S2-C3의 수정 회차가 더하거나 바꾼 것이다(19절). `AddressRange`는 `hbs_schema`의 것이다.

```rust
pub const RECORD_VERSION: u32 = 4;                                                            // FX-STOP: 1에서 2, FX-GEN2: 3, FX-ASK1: 4
pub const RECORD_VERSIONS_READ: [u32; 4] = [1, 2, 3, RECORD_VERSION];                         // FX-STOP, FX-GEN2, FX-ASK1
pub struct Header { pub record: u32, pub protocol: u32, pub tool: Tool, pub run: String, pub started_utc: String,
    pub target: Source, pub clock: ClockName, pub checked: Vec<String>, pub dut: DutRef, pub sim_model: Option<Digest>,
    pub registry: Digest, pub input_digest: Digest, pub inputs: Vec<InputRef>, pub roles: Vec<RoleRef>, pub flags: Vec<String>,
    pub packs: Vec<PackItem>, pub units: Vec<PackUnit>,                                         // 29c: packs, units
    pub selection: RunSelection, pub images: Vec<ImageRef>,                                    // 29c(S2-C3): selection, images
    pub path_kinds: Vec<Option<PathKind>> }                                                    // FX-CLI5(기록 판 3)
impl Header { pub fn path_kind(&self, index: usize) -> Option<PathKind>; }                      // FX-CLI5. 진짜
pub enum PathKind { FromRoot, AsReceived }                                                     // FX-CLI5. + Copy. as_str/parse: from_root, as_received
pub struct RunSelection { pub tests: Vec<String>, pub tags: Vec<Name> }                        // 29c(S2-C3). + Default
impl RunSelection { pub fn is_empty(&self) -> bool; }                                          // 진짜
pub struct ImageRef { pub name: Name, pub input: Digest }                                      // 29c(S2-C3)
pub enum PackPlace { Product, User, Project }                                                  // 29c, + Copy
pub enum PackItem { Pack(PackRef), NotRead { place: PackPlace } }                              // 29c
pub struct PackRef { pub id: TypeName, pub version: String, pub digest: Digest, pub state: String }   // 29c
pub struct PackUnit { pub pack: TypeName, pub unit: UnitDecl }                                 // 29c
pub struct Tool { pub name: String, pub version: String }
pub struct DutRef { pub name: Name, pub input: Digest }
pub enum InputKind { Test, Dut, Sim, Type, Import, Procedure, ListedDut }                      // + Copy. 29c: 뒤의 셋
pub struct InputRef { pub kind: InputKind, pub path: String, pub input: Digest }
pub struct RoleRef { pub role: Name, pub type_id: TypeId, pub source: Source, pub driver: Option<String> }
#[non_exhaustive] pub enum RefusalStage { Preflight }                                           // + Copy
pub struct Refused { pub stage: RefusalStage, pub diagnostics: Vec<RefusedDiagnostic>,
    pub preflight: Vec<PreflightRefusal> }                                                     // 29c(j0): preflight
pub struct PreflightRefusal { pub kind: String, pub subject: String, pub place: Option<RefusedPlace> }   // 29c(j0)
pub struct RefusedPlace { pub input: Digest, pub position: Position, pub range: ByteRange }    // 29c(j0)
pub struct RefusedDiagnostic { pub input: Digest, pub position: Position, pub range: ByteRange, pub severity: Severity,
    pub layer: Layer, pub kind: String, pub exceeded: Option<LineLimitNote>,                     // 29c(S2-C3): LineLimitNote
    pub about: Option<RefusedAbout> }                                                          // 29c(수정): about
pub enum RefusedAbout { Profile(Name), SafeOrder { profile: Name, name: Name }, File(Digest) }   // 29c(수정)
#[non_exhaustive] pub enum FaultKind { LaunchFailed, HandshakeFailed, OpenFailed, PortLost, SimNotExited,
    IdentityMismatch }                                                                         // + Copy. 29c(j0): IdentityMismatch
pub struct FaultEvent { pub kind: FaultKind, pub detail: Option<Detail>, pub at: Option<Nanos>, pub clock: Option<ClockName> }
pub enum LineOutcome { Done, DeviceRejected, AdapterRejected, Failed, Unknown, NotSent }       // + Copy
pub struct SafePlanLine { pub channel: String, pub target: Name, pub delay_ms: u64, pub grace_ms: u64 }
pub struct SafePlanEvent { pub role: Name, pub revision: u64, pub plan: Vec<SafePlanLine>, pub outcome: LineOutcome, pub detail: Option<Detail>,
    pub nothing: Option<SafeNothing> }                                                         // 29c(j0): nothing
pub enum SafeNothing { Position(Name), NoneDeclared }                                          // 29c(j0). as_str: position, none_declared
#[non_exhaustive] pub enum ScopeKind { Test, FileSetup, FileTeardown, Step, Call, Iteration }  // + Copy. 29c: 뒤의 다섯
pub struct IterInfo { pub index: u32, pub count: Option<u32>, pub vars: Vec<(Name, LineValue)> }   // 29c
pub struct Enter { pub step: StepRef, pub scope: ScopeKind, pub title: Option<String>, pub at: Nanos, pub clock: ClockName,
    pub iter: Option<IterInfo> }                                                               // 29c: title이 Option, iter
pub enum Flow { RanToEnd, StoppedOnFail, StoppedOnError, PortLost, StoppedOnWatch, Skipped, FileSetupFailed }   // + Copy. 29c: 뒤의 셋
pub struct Leave { pub step: StepRef, pub scope: ScopeKind, pub flow: Flow, pub at: Nanos, pub clock: ClockName,
    pub reason: Option<SkipReason> }                                                           // 29c: reason
pub enum PreconditionCause { ReadFailed, ReadRejected, ReadRefused, ReadNotSent, ReadUnknown, FieldMissing, ValueUnreadable,
    OriginLowered }                                                                            // + Copy. 29c(수정): ReadRefused
pub struct UnboundNote { pub limit_kind: Name, pub from: String }
pub enum LimitRule { AboveMax, Negative, Incomparable }                                         // + Copy
pub enum LimitRefusal { AboveMax(LineLimitNote), Negative { limit_kind: Name, got: LineQuantity, from: String },
    Incomparable { limit_kind: Name, got: LineValue, from: String } }                          // 29c(S2-C3): 줄의 값
impl LimitRefusal { pub fn rule(&self) -> LimitRule; }
#[non_exhaustive] pub enum RefusalError { LimitRefused(Vec<LimitRefusal>), LimitUnbound(Vec<UnboundNote>),
    PreconditionUnverified { reading: Name, cause: PreconditionCause }, EffectRefused { effect: EffectClass },
    GroupNotOffered { group: Name }, OutsideRegion(Vec<RegionNote>),                           // 29c(j0): 뒤의 다섯
    ImageUnavailable { from: String, image: Option<Name>, cause: ImageCause },
    IdentityMismatch(Box<IdentityNote>), IdentityUnverified { check: u32, cause: IdentityCause },
    ArgUnfit(Vec<UnfitArg>) }                                                                  // S2-N14(결정 47의 C9): ArgUnfit
pub struct UnfitArg { pub from: String, pub got: LineValue }                                   // S2-N14(결정 47의 C9)
pub struct RegionNote { pub from: String, pub range: AddressRange }                            // 29c(j0)
pub enum ImageCause { NoEntry, Missing, Unreadable, NoSegments }                               // 29c(j0), + Copy. NoSegments: 꾸러미 S2-RF-N 행 r1
pub struct IdentityNote { pub check: u32, pub field: Name, pub expected: Vec<LineValue>, pub got: LineValue }   // 29c(j0)
pub enum IdentityCause { ReadFailed, ReadRejected, ReadRefused, ReadNotSent, ReadUnknown, FieldMissing, NotKnown,
    OriginWeak, ValueUnreadable }                                                              // 29c(j0), + Copy. 29c(수정): ReadRefused
impl RefusalError { pub fn as_str(&self) -> &'static str; }
pub enum ActionOutcome { Issued(LineOutcome), Refused(RefusalError) }
impl ActionOutcome { pub fn as_str(&self) -> &'static str; }
pub struct ActionEvent { pub step: StepRef, pub role: Name, pub verb: Name, pub args: Vec<(Name, LineValue)>, pub t: Option<TimeSpan>,
    pub clock: Option<ClockName>, pub outcome: ActionOutcome, pub below_min: Vec<LineLimitNote>, pub detail: Option<Detail>,
    pub engine_release: bool }                                                                 // 29c: engine_release. 29c(S2-C3): args, below_min
pub enum ReadCause { Line, Window, Precondition, SafeConfirm, Watch, Let, WaitUntil, Identity } // + Copy. 29c: Watch, Let, WaitUntil. 29c(j0): Identity
pub struct ReadValue { pub field: Name, pub value: LineValue, pub origin: Origin, pub t: TimeInterval, pub clock: ClockName }   // 29c(S2-C3): value
pub struct ReadEvent { pub step: Option<StepRef>, pub role: Name, pub reading: Name, pub cause: ReadCause, pub t: Option<TimeSpan>,
    pub clock: Option<ClockName>, pub outcome: ActionOutcome, pub values: Vec<ReadValue>, pub detail: Option<Detail>,
    pub args: Vec<(Name, LineValue)> }                                                         // 29c: args. 29c(j0): outcome가 ActionOutcome
pub struct WaitEvent { pub step: StepRef, pub t: TimeSpan, pub clock: ClockName, pub late: Option<u64>, pub until_met: bool }   // 29c: late가 Option, until_met
pub enum Mode { Expect, Always, Never, WatchAlways, WatchNever, Let, WaitUntil }               // + Copy. 29c: 뒤의 다섯
pub enum VerdictNote { StimulusUnconfirmed }                                                   // 29c, + Copy
pub struct UnrunPlan { pub planned_step: StepRef, pub blocked_by: StepRef }
pub struct VerdictEvent { pub step: StepRef, pub unrun: Option<UnrunPlan>, pub mode: Mode, pub window: Option<TimeSpan>, pub evidence: Option<TimeInterval>,
    pub clock: Option<ClockName>, pub value: Option<LineValue>, pub origin: Option<Origin>, pub samples: u32, pub gap: Option<u64>,
    pub verdict: Verdict, pub hold: Option<u64>, pub through: Option<Nanos>, pub notes: Vec<VerdictNote> }   // 29c: hold, through, notes. 29c(S2-C3): value
pub struct SafeChannelLine { pub channel: String, pub commanded: Option<bool> }
pub struct SafeEvent { pub role: Name, pub t: Option<TimeSpan>, pub clock: Option<ClockName>, pub outcome: LineOutcome,
    pub channels: Vec<SafeChannelLine>, pub detail: Option<Detail> }
pub enum EndState { Confirmed, Commanded, Failed, Unknown }                                    // + Copy
pub struct EndStateEvent { pub role: Name, pub channel: String, pub state: EndState }
// 29c: 묶음 B와 실행의 새 줄
pub struct StreamRef(pub u32);                                                                 // + Copy, Hash. 글 `s<n>`
impl StreamRef { pub fn as_text(&self) -> String; pub fn parse(text: &str) -> Option<StreamRef>; }   // 진짜
pub struct SubscribeEvent { pub stream: StreamRef, pub role: Name, pub reading: Name, pub t: Option<TimeSpan>,
    pub clock: Option<ClockName>, pub outcome: LineOutcome, pub detail: Option<Detail> }
pub struct MarkEvent { pub stream: StreamRef, pub step: StepRef, pub mark_seq: Option<u64>, pub t: Option<TimeSpan>,
    pub clock: Option<ClockName>, pub outcome: LineOutcome, pub detail: Option<Detail> }
pub enum StreamItemLine { Understood { t: TimeInterval, clock: ClockName, origin: Origin, data: Vec<(Name, LineValue)> }, Raw(String) }
pub struct StreamEvent { pub stream: StreamRef, pub seq: u64, pub at: Nanos, pub clock: ClockName, pub items: Vec<StreamItemLine>,
    pub through: Option<LineThrough> }                                                         // 29c(수정): through가 LineThrough
pub enum LineThrough { Understood { ns: Nanos, clock: ClockName }, Raw { ns: Nanos, clock: String } }   // 29c(수정)
pub struct LetEvent { pub step: StepRef, pub name: Name, pub source: LetSource, pub value: LineValue, pub origin: Option<Origin>,
    pub evidence: Option<TimeInterval>, pub clock: Option<ClockName> }                        // FX-ENG4: source, Option<Origin>
#[non_exhaustive] pub enum LetSource { Reading { role: Name, reading: Name }, Command { command: String, output: Name },
    From(Name) }                                                                               // FX-ENG4 (기록 판 2 절의 FX-ENG4 하위 절)
pub enum ResourceOp { Start, Stop, Attach }                                                    // + Copy
pub enum ResourceOutcome { Done, NotStarted, Failed }                                          // + Copy
pub struct ResourceEvent { pub step: Option<StepRef>, pub op: ResourceOp, pub handle: Name, pub reading: Option<(Name, Name)>,
    pub outcome: ResourceOutcome, pub engine_release: bool, pub path: Option<String>, pub items: Option<u64>, pub detail: Option<Detail> }
#[non_exhaustive] pub enum EventBody { Header(Header), Refused(Refused), Fault(FaultEvent), SafePlan(SafePlanEvent),
    Enter(Enter), Leave(Leave), Action(ActionEvent), Read(ReadEvent), Wait(WaitEvent), Verdict(VerdictEvent),
    Safe(SafeEvent), EndState(EndStateEvent), Tail,
    Subscribe(SubscribeEvent), Mark(MarkEvent), Stream(StreamEvent), Let(LetEvent), Resource(ResourceEvent),   // 29c: 뒤의 다섯
    /* 3단계와 FX-STOP의 갈래는 각 절 */ RunEnd(RunEndEvent) }                                  // FX-END(기록 판 3)
pub struct Event { pub n: u64, pub source: Source, pub body: EventBody }
// 필드 없는 라벨마다: as_str(&self) -> &'static str, parse(text: &str) -> Option<Self> (닫힌 표, 4.3절)
// 29c(S2-C3): 줄의 값(4.5절). `From`과 `known`은 진짜다
pub struct UnknownUnit { pub value: Decimal, pub symbol: String }
pub enum LineValue { Known(Value), UnknownUnit(UnknownUnit), UnknownUnitValue { symbol: String } }   // S2-N12: UnknownUnitValue(19.5절)
impl LineValue { pub fn known(&self) -> Option<&Value>; }
impl From<Value> for LineValue;                                                                // Known
pub enum LineQuantity { Known(Quantity), UnknownUnit(UnknownUnit) }
impl LineQuantity { pub fn known(&self) -> Option<&Quantity>; }
impl From<Quantity> for LineQuantity;                                                          // Known
pub struct LineLimitNote { pub limit: String, pub limit_kind: Name, pub bound: LineQuantity, pub got: LineQuantity, pub from: String }
impl From<LimitNote> for LineLimitNote;                                                        // 멤버 그대로, 두 양은 Known

pub const MAX_SCOPE_DEPTH: usize = 64;                                                         // 29c
pub struct LineResult { pub step: StepRef, pub verdict: Verdict, pub blocked_by: Option<StepRef>,
    pub evidence: Option<Box<LineEvidence>> }                                                   // FX-ENG1: evidence
pub struct LineEvidence { pub value: Option<LineValue>, pub origin: Option<Origin> }             // FX-ENG1
impl LineEvidence { pub fn of(event: &VerdictEvent) -> Option<Box<LineEvidence>>; }            // FX-ENG1
pub struct ScopeResult { pub step: StepRef, pub scope: ScopeKind, pub title: Option<String>, pub iter: Option<IterInfo>,
    pub verdict: Verdict, pub children: Vec<ScopeResult>, pub lines: Vec<LineResult> }         // 29c
pub struct TestResult { pub step: StepRef, pub title: String, pub verdict: Verdict, pub checks: u32, pub setup_failed: bool,
    pub cleanup_failed: bool, pub lines: Vec<LineResult>,
    pub scopes: Vec<ScopeResult>, pub engine_released: bool, pub file_setup_failed: bool,      // 29c: 뒤의 셋
    pub stopped: Option<StopKind>,                                                             // FX-STOP
    pub cut_by: Option<NotRunReason> }                                                         // FX-END: 끊은 끝의 이유
pub struct FileResult { pub input: Digest, pub setup_failed: bool, pub cleanup_failed: bool, pub engine_released: bool }   // 29c
pub struct EndStateResult { pub role: Name, pub channel: String, pub state: EndState }
pub struct RunResult { pub complete: bool, pub refused: bool, pub faults: Vec<FaultKind>, pub source: Source,
    pub tests: Vec<TestResult>, pub end_states: Vec<EndStateResult>,
    pub files: Vec<FileResult>, pub attachments: Vec<String>,                                  // 29c: 뒤의 둘
    pub stops: Vec<StopEvent>, pub not_run: Vec<NotRunEvent>, pub node_errors: Vec<NodeErrorEvent>,   // FX-STOP
    pub ends: Vec<RunEndEvent> }                                                               // FX-END
pub struct RunEndEvent { pub reason: NotRunReason, pub step: Option<StepRef>, pub at: Nanos, pub clock: ClockName }   // FX-END
impl NotRunReason { pub fn has_own_line(&self) -> bool; }                                      // FX-END: stopped, control_lost, port_lost
impl NotRunReason { pub fn cut_line(&self) -> NotEvaluatedReason;                                // FX-ENG5: 끝이 끊은 판정 줄의 이유, 같은 철자
    pub fn of_cut_line(reason: NotEvaluatedReason) -> Option<NotRunReason>; }                    // FX-ENG5: 거꾸로. 앞의 실패·오류는 None
pub enum ExitCode { Clean = 0, Failed = 1, Errored = 2, NothingRan = 3, Unconfirmed = 4 }       // + Copy
pub enum FoldError { NoHeader, UnknownRecordVersion { record: u32 }, OutOfOrder { n: u64 }, AfterTail { n: u64 },
    MixedSource { n: u64 }, Misplaced { n: u64 },
    TooDeep { n: u64 } }                                                                       // 29c: TooDeep
pub fn fold(events: &[Event]) -> Result<RunResult, FoldError>;                                 // 29c의 줄: 6.5절(S2-N11)
pub fn exit_code(result: &RunResult) -> ExitCode;
```

- `FoldError`는 `#[non_exhaustive]`가 아니다(C-5). 29c의 두 변형이 그 `match`를 깨는 자리(`hbs_cli`의 메시지 표)는 행 d3이 맞췄다(W-3). 단계 골격 `NotInThisStage`는 S2-N11이 없앴고, 같은 꾸러미가 `hbs_cli`의 그 갈래(`src/text.rs`)와 그 글을 고정한 단위 시험의 사례, `hbs_cli.md` 8.4절의 그 행을 지웠다(꾸러미 S2-C 결정 34절의 12).
- `LineValue`와 `LineQuantity`도 `#[non_exhaustive]`가 아니다(C-5): `LineValue`의 세 갈래와 `LineQuantity`의 두 갈래가 기록 줄의 값과 양이 될 수 있는 것의 전부다(4.5절). `LineThrough`도 그렇다: 두 갈래가 `event` 줄의 워터마크가 설 수 있는 꼴의 전부다(19절). `RefusedAbout`도 그렇다: 세 갈래가 계약 25의 진단이 한계 노트 밖에 싣는 데이터의 전부이고(`hbs_schema::DiagnosticData`의 `Profile`, `SafeOrder`, `File`), 그 열거에 데이터 갈래를 더하는 계약이 여기에도 갈래를 더한다(19.2절).

- 이 계약의 타입에는 `Display` 구현이 없다. 오류 열거(`FoldError`)에도 없다. 사용자가 보는 글은 `hbs_cli.md`(계약 21)가 가진다.

## 3. 기록

- 기록은 줄의 열이다. 줄 하나가 `Event` 하나다. `n`은 0부터 빈틈없이 센다. 쓰는 쪽이 매긴다. 모든 줄의 `source`는 머리의 `target`이다(I13). 쓰는 쪽(`hbs_run_store`)이 찍는다.
- 첫 줄은 머리(`n` 0), 마지막 줄은 꼬리다. 꼬리가 없는 기록은 미완이다.
- 엔진이 내는 줄: 머리, `refused`, 꼬리, 호스트 자신의 고장 말고 전부. 호스트가 내는 줄: 머리, `refused`, `fault`, 꼬리(계약 21의 순서).
- 줄 종류마다 구조체 하나다. 멤버의 이름과 순서는 `hbs_wire`만 안다. 이 문서는 그 글의 모양을 4절에 적어 두 쪽이 한 기준을 보게 한다.

## 4. 줄의 꼴 (`run.jsonl`)

`hbs_wire::record`가 쓰고 읽는 바이트의 모양이다. 기준 기록은 이 모양을 손으로 쓴 것이다.

### 4.1 공통

- 한 줄에 JSON 객체 하나. LF, UTF-8, BOM 없음, 공백 없음. 키는 `k`, `n`, 아래 표의 멤버 순서, 마지막에 `source`(설계 14장의 동작 줄 순서).
- `?`가 붙은 멤버는 할 말이 없으면 없다. "없음" 대신 0, `false`, 빈 문자열을 쓰지 않는다. `?`가 없는 목록 멤버는 비어 있어도 `[]`로 있다.
- 시각 멤버(`t`, `at`, `window`, `evidence`)가 하나라도 있는 줄에는 `clock`이 있고, 없는 줄에는 없다. 시뮬레이션 실행은 모든 줄에 `"source":"simulated"`, 시각이 있는 모든 줄에 `"clock":"virtual"`을 쓴다. 머리의 `clock`은 실행의 시계다.
- `step`: `{"in":"sha256:…","line":N,"path":[…]}`. 경로 마디는 `ScopeSeg::as_text`의 일곱이다: `"file"`, `"test:<k>"`, `"setup"`, `"teardown"`, `"step:<k>"`, `"call:<line>"`, `"iter:<i>"`. 쓰는 쪽과 읽는 쪽이 같은 일곱을 안다(계약 29c, S2-C 결정 11절과 12절의 1). 1단계 기록의 경로에는 앞의 넷만 있고, 테스트 본문의 줄에는 셋째 마디가 없다. 뒤의 셋이 든 경로의 자리 규칙은 6.5절의 규칙 7이다.
- 양: `{"value":"<십진수>","unit":"<기호>"}`. 낱말: `{"value":"<낱말>"}`. 십진수는 `Decimal`의 표준 글(쓴 자릿수를 지킨다: `2.0`은 `2.0`). 읽는 쪽은 표준 글이 아닌 십진수(`+12`, `-0`, `-0.0` 같은 것)를 받지 않는다: 그 줄은 `WrongType { field: "value" }`다(`hbs_wire.md` 8절). 기호는 그 기록의 단위 표에서 찾고, 표에 없는 기호의 양은 쓴 그대로 지닌다(`UnknownUnit`, 4.5절).
- 구간: `[ns,ns]`. 이른 쪽 경계를 모를 수 있는 곳(`evidence`, 읽은 값의 `t`)은 `[null,ns]`.
- 한계 항목: `{"limit","limit_kind","bound","got","from"}`(`bound`와 `got`은 양). 묶음 없는 항목: `{"limit_kind","from"}`.
- 거부 항목(`limit_refused`의 `refusal`, `LimitRefusal`): 먼저 `rule`(값이 어긴 규칙, `LimitRule`의 철자)이고, 그 뒤는 그 규칙에 맞는 멤버만이다.

  | `rule` | 멤버 | 뜻 |
  |---|---|---|
  | `above_max` | `rule`, `limit`, `limit_kind`, `bound`, `got`, `from` | 묶음의 최대를 넘었다. 뒤의 다섯은 한계 항목(`LimitNote`) 그대로이고 `bound`는 그 최대다 |
  | `negative` | `rule`, `limit_kind`, `got`, `from` | 0보다 작다(설계 7장: 음의 값은 거부한다). 역할의 한계를 어긴 것이 아니므로 `limit`과 `bound`가 없다. `got`은 양 |
  | `incomparable` | `rule`, `limit_kind`, `got`, `from` | 역할의 그 종류 묶음과 견줄 수 없다(다른 차원, 양이 아닌 값). 어긴 한계가 없으므로 `limit`과 `bound`가 없다. `got`은 계획이나 답이 가진 값 그대로(양이나 낱말) |

  정적 쪽의 같은 구분은 `hbs_plan`의 진단 종류 `limit-exceeded`와 `limit-negative`다. 하한 미만(`below_min`)과 정적 진단의 `exceeded`는 한계 항목 그대로이고 `rule`이 없다. `got`은 어느 규칙이든 계획이 쓴 값이나 읽은 값 그대로다(단위를 바꾸지 않는다). 기준: `foreign_setpoint.run.jsonl`(`above_max` 둘), `variants.lines`의 `n` 45(`negative`와 `incomparable`).
- 자세한 것(`Detail`): `{"kind"}` 또는 `{"kind","text"}`.
- 숫자 `n`, `record`, `protocol`, `revision`, `delay_ms`, `grace_ms`, `line`, `column`, `samples`, `gap`, `late`와 ns는 JSON 정수다. 계약 29c의 `seq`, `mark_seq`, `items`(`resource`의 수), `hold`, `index`, `count`도 그렇다.

### 4.2 줄 종류

| `k` | `n`과 `source` 사이의 멤버 | 타입의 필드와 규칙 |
|---|---|---|
| `header` | `record`, `protocol`, `tool` {`name`, `version`}, `run`, `started_utc`, `target`, `clock`, `checked`, `dut` {`name`, `in`}, `sim_model` ({`in`} \| `null`), `registry`, `input_digest`, `inputs` [{`kind`, `path`, `in`}], `roles` [{`role`, `type`, `source`, `driver`}], `flags` | `Header`. `n`은 0. `record`는 `RECORD_VERSION`, `protocol`은 `hbs_wire::PROTOCOL`. `tool.name`은 `hbs`. `checked`는 시뮬레이션 실행에서 `["test","plan","engine"]`. `sim_model`의 `null`은 "DUT 모델 없음". `driver`는 시뮬레이션 실행에서 `null`. `inputs`는 명령줄 순서의 시험 파일, DUT 프로필, 모델(있을 때), 타입 파일. `roles`는 계획의 역할 순서. `type`은 `TypeId`의 글(`supply@1`). `flags`는 1단계에서 `[]`. 계약 29c: `flags` 뒤에 `packs`?, `units`?, `selection`?, `images`?(아래 표) |
| `refused` | `stage`, `diagnostics` [{`in`, `line`, `column`, `range` [시작, 끝], `severity`, `layer`, `kind`, `exceeded`?}] | `Refused`. 머리 뒤, 꼬리 앞에만. 계획을 거부한 진단(심각도 `error`와 `unresolved`)을 계획의 순서로. 메시지 글은 없다. `line`과 `column`은 범위 시작의 위치(`TextDocument::position`), `exceeded`는 한계 진단의 노트. 정적 검사의 거부와 사전 점검의 거절(18.1절)이 함께 `stage` `preflight`를 쓴다: 묶음 B 동결의 이름 붙인 한계 8이고 닫는 것은 3단계 기록 계약이다(꾸러미 S2-C 결정 51절의 8, `hbs_wire.md` 14.1절) |
| `fault` | `kind`, `detail`?, `at`?, `clock`? | `FaultEvent`. 테스트가 아니라 실행의 고장(OD-31). `at`은 엔진 시계가 돌고 있을 때 |
| `safe_plan` | `role`, `revision`, `plan` [{`channel`, `target`, `delay_ms`, `grace_ms`}], `outcome`, `detail`? | `SafePlanEvent`. 장비를 연 뒤 역할마다 하나. `outcome`은 `done`, `adapter_rejected`, `not_sent`, `unknown` |
| `enter` | `step`, `scope`, `title`, `at`, `clock` | `Enter`. 1단계의 범위는 `test`뿐 |
| `leave` | `step`, `scope`, `flow`, `at`, `clock` | `Leave`. `flow`는 본문이 왜 끝났는지다. 판정이 아니다 |
| `action` | `step`, `verb`, `args`?, `t`?, `clock`?, `outcome`, `error`?, `refusal`?, `precondition`?, `below_min`?, `detail`? | `ActionEvent`. `verb`는 `<role>.<verb>`. `args`는 인자가 없으면 없다(줄에 쓴 순서). `t`는 요청을 썼을 때 [보낸 순간, 답이나 결과를 안 순간]. `outcome`은 `LineOutcome`의 철자나 `refused`. `error`는 `refused`일 때만: `limit_refused`, `limit_unbound`, `precondition_unverified`, `effect_refused`. `refusal`은 `limit_refused`(거부 항목, 4.1절. 거부한 값마다 하나, 값이 어긴 규칙과 함께)와 `limit_unbound`(묶음 없는 항목)에. `precondition`은 {`reading`, `cause`}(읽기 이름과 원인). `effect_refused`는 효과 등급의 철자를 `detail.kind`에 쓴다(4.6절). `below_min`은 하한 미만의 한계 항목, 없으면 없다 |
| `read` | `step`?, `reading`, `cause`, `t`?, `clock`?, `outcome`, `values`?, `detail`? | `ReadEvent`. `step`은 `safe_confirm`에만 없다. `reading`은 `<role>.<reading>`. `t`는 요청을 썼을 때의 엔진 시계 구간. `outcome`은 `refused`를 뺀 여섯. `values` {필드: 양이나 낱말에 `origin`, `t` [ns \| `null`, ns], `clock`을 더한 것}은 `done`일 때만 있다. 값마다 어댑터가 알린 시각과 시계를 그대로 둔다(설계 7장) |
| `wait` | `step`, `t`, `clock`, `late` | `WaitEvent`. `late`는 하한을 넘은 ns |
| `verdict` | `step`, `unrun`?, `mode`, `window`?, `evidence`?, `clock`?, `value`?, `origin`?, `samples`, `gap`?, `verdict`, `reason`? | `VerdictEvent`. 5.2절의 표. `reason`은 `inconclusive`, `not_evaluated`, `skipped`에만 |
| `safe` | `role`, `t`?, `clock`?, `outcome`, `channels` [{`channel`, `commanded` (true \| false \| null)}], `detail`? | `SafeEvent`. `device.safe`의 결과. `commanded`의 `null`은 응답이 말하지 않았다는 것. 응답에 채널이 없으면 `channels`는 `[]` |
| `end_state` | `role`, `channel`, `state` | `EndStateEvent`. 끝 상태표(5.3절) |
| `tail` | (없음) | `EventBody::Tail`. 마지막 줄 |

**계약 29c가 넓힌 줄** (부록 C 3.3.1). 있던 줄의 멤버 순서는 그대로이고, 새 멤버는 아래에 적은 자리에 온다. 자리를 적지 않은 새 멤버는 `source` 바로 앞에 이 표의 순서로 붙는다. `?`는 4.1절의 규칙이다. 1단계 기록의 줄에는 이 멤버가 하나도 없으므로 그 바이트는 그대로다.

| `k` | 바뀐 것 | 타입의 필드와 규칙 |
|---|---|---|
| `header` | `flags` 뒤에 `packs`?, `units`?, `selection`?, `images`? | `packs` [항목]: 팩은 {`id`, `version`, `digest`, `state`}, 읽지 않은 팩 자리는 {`place`, `state`}이고 그 `state`는 `not_read`다(`PackItem`, OD-8, OD-62). 팩 항목의 `state`는 레지스트리가 그 팩에 준 상태의 철자(계약 26) 그대로다. `units` [{`pack`, `symbol`, `dimension`, `factor`}]: 실행의 레지스트리가 가진, 제품 단위가 아닌 단위 선언 하나마다 하나이고 `factor`는 십진수의 표준 글이다(`PackUnit`). 2단계 실행의 머리에는 언제나 `packs`가 있다(사용자 자리를 읽지 않은 항목 하나는 있다). `inputs[].kind`는 `import`(import한 명령 파일), `procedure`(프로필의 절차 파일), `listed_dut`(`duts` 줄이 나열한 프로필과 그 사슬의 파일, OD-69)를 더한다. 실행 프로필의 사슬 파일은 모두 `dut`이고 잎이 먼저다. `selection` {`tests` [글], `tags` [이름]}: 실행이 받은 선택을 쓴 그대로다(OD-66 (a), `RunSelection`). `tests`는 `--test`의 글(제목이나 id)을, `tags`는 `--tag`의 이름을 각각 명령줄 차례로 담고, 안의 두 목록은 비어도 `[]`로 있다. 둘 다 비면(선택을 받지 않아 모든 테스트를 고른 실행) `selection`이 없다. 기록은 선택이 무엇을 골랐는지 적지 않는다: 그것은 계획(`hbs_plan::Selection`, 계약 25)과 기록의 테스트 줄이 말한다. `images` [{`name`, `in`}]: 실행을 시작할 때 낸 이미지 해시다(설계 7장, `ImageRef`). `name`은 프로필의 `[image]` 항목 이름, `in`은 그 파일 바이트의 다이제스트다. 해시가 있는 이미지만 든다: 읽지 못한 이미지는 해시가 없다. 실행 입력 다이제스트에는 이미지 줄이 없다(계획 3.5절): 이미지는 이 멤버가 이름 붙인다. 어느 이미지가 어떤 차례로 드는지, 같은 파일이 `dut`와 `listed_dut`에 함께 들 때의 규칙은 머리를 채우는 계약 50(꾸러미 S2-C3 행 i3)이 정했다: 이미지는 프로필 `[image]`의 차례로 사실이 `Present`인 것만 들고, 두 목록에 든 파일은 든 자리마다 있다(꾸러미 S2-C 결정 34절 머리, `hbs_cli.md` 20.8절, 20.15절의 14) |
| `refused` | `diagnostics`의 항목마다 `exceeded` 뒤에 `profile`?, `safe_order`?, `file`? | 진단의 데이터(계약 25의 `DiagnosticData`)를 지닌다(`RefusedAbout`, 꾸러미 S2-C 결정 39절의 2, 19.2절). `Profile { profile, limit }`은 `profile`(그 프로필의 이름)이고 `limit`이 있으면 `exceeded`도 있다. `SafeOrder { profile, role }`은 `profile`과 `safe_order`(차례가 든, 프로필에 없는 이름이나 차례가 빠뜨린 역할)다. `File { input }`은 `file`(그 파일의 다이제스트 글, `in`과 같은 꼴)이다. `None`과 `Limit`에는 셋 다 없다. 그래서 한 항목에 서는 것은 `profile` 하나, `profile`과 `safe_order`, `file` 하나 가운데 하나다 |
| `enter` | `scope` +5, `title`?, 끝에 `iter`? | `scope`는 `file_setup`, `file_teardown`, `step`, `call`, `iteration`을 더한다. `title`은 테스트, 제목 있는 `step`, `call`(그룹의 한정 이름)에 있다. `iter` {`index`, `count`?, `vars` {이름: 값}}은 `iteration`에만 있다(S1). `index`는 그 회차의 차례이고 1부터 센다: 첫 회차가 `1`, 둘째가 `2`다(`IterInfo::index`). `count`는 회차가 시작할 때 회차의 수를 알 때만 있다. `vars`는 그 회차의 반복 변수와 값이고, 반복이 변수를 이름 붙인 차례다 |
| `leave` | `flow` +3, 끝에 `reason`? | `flow`는 `stopped_on_watch`, `skipped`, `file_setup_failed`를 더한다. `reason`은 `skipped`에만 있고 `SkipReason`의 철자다(`not_applicable`, `feature_missing`)(S3, S4) |
| `action` | `detail` 뒤에 `release`? | `release`는 엔진이 범위 끝에 지닌 것을 풀려고 낸 동작에만 있고 값은 `engine`이다(`engine_release`). 그때 `step`은 그 범위의 단계다(H2) |
| `read` | `cause` +3, `reading` 뒤에 `args`? | `cause`는 `watch`, `let`, `wait_until`을 더한다. `args` {이름: 값}은 읽기 인자다(L4) |
| `wait` | `late`?, 끝에 `until`? | `late`는 `wait D`의 줄에만 있다. 맞은 `wait until`은 `until`(값 `met`)이 있고 `late`가 없다(X4) |
| `verdict` | `mode` +5, `window` 뒤에 `hold`?, `gap` 뒤에 `through`?, `reason` 뒤에 `notes`? | `mode`는 `never`, `watch_always`, `watch_never`, `let`, `wait_until`을 더한다. `hold`는 `for` 길이(ns), `through`는 그 줄을 정할 때의 실행 시계 워터마크(ns, 사건 관찰자만. 그 줄을 무장한 장벽 자신의 워터마크 위의 것이 없으면 없다: `hbs_engine.md` 16.13절, 꾸러미 S2-C 결정 47절의 C2), `notes` [`stimulus_unconfirmed`]. 사건 관찰자의 `samples`는 판정 구간 안에서 거르개를 지난 항목의 수이고 `gap`은 없다 |
| `subscribe` | 새 줄 | `stream`(엔진의 `s<n>`), `reading`(`<역할>.<이름>`), `t`?, `clock`?, `outcome`, `detail`? (`SubscribeEvent`). 구독마다 하나. `reading`의 이름은 그 구독이 받는 것이다: 사건 읽기의 구독이면 그 사건 읽기, `start`가 시작한 타입 스트림의 구독이면 그 스트림이다(`s3_cycle`의 `start bus.log as trace`는 `bus.log`. `Effect::Subscribe`의 `reading`, `hbs_engine.md` 16.1절). 스트림의 항목은 그 스트림이 `records`하는 읽기(`bus.log`는 `frame`)의 선언에 대 읽는다(`StreamItem`). `outcome`은 `safe_plan`의 철자 |
| `mark` | 새 줄 | `stream`, `step`(그 표시가 열거나 닫는 판정 줄이나 `watch` 줄), `mark_seq`?, `t`?, `clock`?, `outcome`, `detail`? (`MarkEvent`). `mark_seq`는 `done`에만. `t`는 그 교환의 엔진 시계 구간 |
| `event` | 새 줄 | `stream`, `seq`, `at`, `clock`, `items` [{`t` [ns \| `null`, ns], `clock`, `origin`, `data` {필드: 값}} \| {`raw`}], `through`? [ns, 시계 이름] 또는 `through_raw`? [ns, 글] (`StreamEvent`, `LineThrough`). 엔진에 넘긴 `device.event` 하나마다 하나(OD-P-7). `at`은 그 메시지가 지닌 순간이다(`Input::Stream`의 `at`, 실행 시계, "지금"이 아니다. `hbs_engine.md` 16.1절, 꾸러미 S2-C 결정 39절의 6, 16.5절의 읽기 1). 항목의 `t`와 `clock`은 어댑터의 것이다. `data`의 필드는 그 구독이 받는 사건 읽기(스트림의 구독이면 그 스트림이 `records`하는 읽기)의 필드다. 호스트가 알아듣지 못한 항목은 `{"raw":"<받은 JSON 글>"}`이고 증거가 아니다. `through`는 호스트가 알아듣고 엔진에 넘긴 워터마크이고 받은 그대로다, 그 시계가 무엇이든(`LineThrough::Understood`). `through_raw`는 호스트가 워터마크로 넘기지 않은 것이다(`LineThrough::Raw`. 호스트는 그것을 `StreamBatch::through`의 `Raw`로 엔진에 주고 엔진은 세지 않는다, `hbs_engine.md` 16.1절. `hbs_cli.md` 21.3절의 5: 시계가 이 판이 모르는 철자이거나, 메시지 수준에 모르는 멤버가 있다. 뒤의 경우 그 줄의 항목은 모두 `raw`다): 받은 `through_ns`(JSON 정수)와 받은 `clock`의 글 그대로이고, 기록되고 쓰이지 않는다(B16). 둘은 함께 있지 않다 |
| `let` | 새 줄 | `step`, `name`, `reading`, `value`, `origin`, `evidence`?, `clock`? (`LetEvent`, X1, X2). 기록 판 2는 `reading` 자리에 `command`나 `from`을, 이름 복사에는 `origin`이 없는 꼴을 더한다(기록 판 2 절의 FX-ENG4 하위 절). `name`은 `let`이 묶는 이름이고 `$`가 없다(`$idle`의 `idle`). `reading`은 `<role>.<reading>`이다: `LetEvent`의 `role`과 `reading`을 점 하나로 잇는다(`main.current`). `read`, `subscribe`, `resource`의 `reading`과 같은 철자다. `evidence`는 그 값의 증거 구간 [ns \| `null`, ns]이고 `clock`은 `evidence`가 있을 때만, 함께 있다 |
| `resource` | 새 줄 | `step`?(엔진이 풀 때 없다), `op`(`start` \| `stop` \| `attach`), `handle`, `reading`?(`start`에, `<역할>.<스트림>`: 그 `start`가 시작한 스트림, `subscribe`의 `reading`과 같은 이름), `outcome`(`done` \| `not_started` \| `failed`), `release`?(`engine`), `path`?(`attach`에, `attachments/<handle>.jsonl`), `items`?(`stop`과 `attach`에, 잡은 줄의 수), `detail`? (`ResourceEvent`, H1~H4) |

꾸러미 S2-C3 행 j0이 넓힌 줄과 멤버(가드 거부 둘째 묶음, 거부된 읽기, 신원 읽기, 신원 불일치의 고장, 사전 점검의 거절, 보내는 것이 없는 안전 계획, 채널이 없는 장치의 채널)는 18절이다.

이 표의 줄과 멤버를 쓰고 읽는 본문은 S2-N12(`hbs_wire`)다. 이 판의 `hbs_wire::record::encode_line`과 `decode_line`은 이 표의 새 줄 종류와 새 멤버를 이 표의 자리와 차례로 쓰고 읽는다(`hbs_wire.md` 8절, 22절). 넓힌 철자 표(4.3절)와 경로 마디(4.1절)도 쓰고 읽는다. S2-N12 전에는 `encode_line`이 새 줄 종류와, 무엇을 담은 새 멤버(`packs`, `units`, `selection`, `images`, 제목 없는 `enter`, `iter`, `reason`, `release`, 읽기의 `args`, `late` 없는 `wait`, `until`, `hold`, `through`, `notes`, 진단의 `profile`, `safe_order`, `file`)를 `Unencodable`로 거절했다. 담은 것을 바이트에서 빠뜨리지 않으려는 것이었다. 그때 `decode_line`은 그런 멤버를 모르는 멤버로 알렸고, 새 줄 종류는 `k`의 `WrongType`이었다.

`detail`이 있는 때: `action`과 `read`는 `outcome`이 `device_rejected`, `adapter_rejected`, `failed`, `not_sent`, `unknown`일 때(`unknown`이면 `kind`가 원인: `deadline`, `reply_lost`, `outcome_unknown`, `io`, `not_understood`). `safe_plan`과 `safe`는 `done`이 아닐 때. 줄이 담는 결과의 철자는 `safe_plan`과 `safe`가 `done`, `adapter_rejected`, `not_sent`, `unknown`, `read`와 `action`이 여섯 모두다.

### 4.3 철자

닫힌 표다. `parse`는 `as_str`이 주는 철자만, 같은 대소문자로 안다. 기록 줄의 라벨에는 모르는 철자를 지닐 자리가 없다: 이 판이 모르는 철자가 든 줄을 `hbs_wire::record::decode_line`은 그 멤버의 `WrongType { field }`로 거절한다. 어떤 라벨도 그 자리를 대신하지 않는다. 모르는 철자를 원문 그대로 지니는 것(`hbs_wire`의 `Known::Unrecognized`)은 묶음 A의 다섯 멤버(`mode`, `outcome`, `origin`, `clock`, 오류의 `kind`)뿐이다(`hbs_wire.md` 5절). 장비가 준 모르는 출처나 시계는 기록 줄의 철자가 되지 않는다: 호스트는 그 답을 알아듣지 못한 답으로 적는다(5.4절, `peer_faults`의 테스트 8).

| 라벨 | 철자 |
|---|---|
| `InputKind` | `test dut sim type import procedure listed_dut` |
| `PackPlace` | `product user project` |
| `RefusalStage` | `preflight` |
| `FaultKind` | `launch_failed handshake_failed open_failed port_lost sim_not_exited identity_mismatch`(뒤의 하나는 행 j0) |
| `LineOutcome` | `done device_rejected adapter_rejected failed unknown not_sent` |
| `ActionOutcome` | 위의 여섯과 `refused` |
| `RefusalError` | `limit_refused limit_unbound precondition_unverified effect_refused group_not_offered outside_region image_unavailable identity_mismatch identity_unverified arg_unfit`(`group_not_offered`부터 다섯은 행 j0, 마지막 하나는 꾸러미 S2-N14 수정 회차: 꾸러미 S2-C 결정 47절의 C9, 18.1절) |
| `ImageCause` | `no_entry missing unreadable no_segments`(앞의 셋은 행 j0, `no_segments`는 꾸러미 S2-RF-N 행 r1: 읽었고 구간이 하나도 없는 이미지, `hbs_engine.md` 16.11절의 5. 단계 전체 검토의 safety-1) |
| `IdentityCause` | `read_failed read_rejected read_refused read_not_sent read_unknown field_missing not_known origin_weak value_unreadable`(행 j0. `read_refused`는 수정 회차) |
| `SafeNothing`의 `reason` | `position none_declared`(행 j0. 라벨에 위치 이름을 싣는 갈래가 있어 `as_str`만 있다) |
| `LimitRule` | `above_max negative incomparable` |
| `ScopeKind` | `test file_setup file_teardown step call iteration` |
| `Flow` | `ran_to_end stopped_on_fail stopped_on_error port_lost stopped_on_watch skipped file_setup_failed` |
| `PreconditionCause` | `read_failed read_rejected read_refused read_not_sent read_unknown field_missing value_unreadable origin_lowered`(`read_refused`는 수정 회차: 가드가 그 읽기를 거부했다, 19절) |
| `ReadCause` | `line window precondition safe_confirm watch let wait_until identity`(뒤의 하나는 행 j0) |
| `Mode` | `expect always never watch_always watch_never let wait_until` |
| `VerdictNote` | `stimulus_unconfirmed` |
| `ResourceOp` | `start stop attach` |
| `ResourceOutcome` | `done not_started failed` |
| `EndState` | `confirmed commanded failed unknown` |

`Source`, `ClockName`, `Origin`, `Verdict`(`verdict`와 `reason` 두 멤버), `Severity`, `Layer`, `EffectClass`, `SkipReason`의 철자는 `hbs_schema.md` 7절의 것이다.

계약 29c의 낱말 하나짜리 멤버는 라벨 타입 없이 그 철자 하나만 갖는다: `release`는 `engine`(필드 `engine_release`), `wait`의 `until`은 `met`(필드 `until_met`), 읽지 않은 팩 자리 항목의 `state`는 `not_read`(`PackItem::NotRead`). 쓰는 쪽과 읽는 쪽은 `hbs_wire`이고 다른 철자는 그 멤버의 `WrongType`이다. `StreamRef`의 글은 `s`와 엔진 번호(부호와 앞자리 0이 없는 십진수, `u32`)이고 `as_text`와 `parse`가 서로의 역이다. 팩 항목의 `state`는 이 크레이트가 닫는 표가 아니다(위 4.2절, 14절의 23).

### 4.4 가릴 머리 필드

기록을 기준과 견줄 때 가리는 곳은 머리의 넷뿐이다(TS-15): `tool.version`, `run`, `started_utc`, `inputs[].path`. 계약 29c가 더한 머리 멤버(`packs`, `units`, `selection`, `images`)에는 경로가 없으므로 2단계에도 넷 그대로다(`hbs_wire.md` 14.1절). 기록 판 3의 `inputs[].path_kind`(FX-CLI5)는 경로와 함께 가린다: 둘 다 실행이 받은 폴더와 시작한 자리가 그 파일을 어떻게 적느냐다(아래 「기록 판 3: 입력 경로의 종류」). 기준 기록은 그 자리에 글 `*`을 가진다. 목록과 그것을 적용하는 함수는 `hbs_wire::record`의 `MASKED_HEADER_FIELDS`와 `mask_header`다. 그 밖의 무엇도 견줌에서 봐주지 않는다.

### 4.5 값의 철자와 기록 쪽 값 (계약 29c, OD-6)

- 양은 `{"value":"<십진수>","unit":"<기호>"}`, 낱말은 `{"value":"<낱말>"}`이다. 1단계 그대로이고 그 줄의 바이트는 바뀌지 않는다.
- 양도 낱말도 아닌 값은 `value` 뒤에 멤버 `as`로 종류를 적는다([ADR 0028](../adr/0028-stage-2-contract-decisions.md) D, 이 철자의 주인은 계약 29다. ADR 0027 C의 4가 계약 24에 준 것을 대신한다): 글 `{"value":"BOOT OK","as":"text"}`, 정수 `{"value":"291","as":"int"}`(부호 있는 십진 글), 참거짓 `{"value":true,"as":"bool"}`(JSON 참거짓), 바이트 `{"value":"0102","as":"bytes"}`(소문자 16진, 가름표 없음), 주소 `{"value":"536870912","as":"address"}`(십진 글), 경로 `{"value":"build/ecu_a/app.elf","as":"path"}`(`Value::Path`의 글 그대로), 역할 `{"value":"main","as":"role"}`(`Value::Role`의 역할 이름). `as`가 없는 값은 글로 읽지 않는다. `as`의 철자는 `text int bool bytes address path role unit`의 여덟이다(`unit`은 아래의 단위 값). 같은 규칙이 묶음 A의 `values`와 `args`, 묶음 B의 `data`에도 있다(`hbs_wire.md`, 한 함수가 세 자리를 읽는다).
- 이미지 값은 경로 값이므로 `as`가 `path`다: 값은 그것이 이미지라는 것을 지니지 않고, 선언된 타입(`ValueType::Image`)이 말한다. `path`와 `role`은 꾸러미 S2-C3의 29c 단위가 더했다(S2-C 결정 23절의 5, 행 j1이 `s2_flash`의 `probe.load image=…`를 쓰기 전).
- 단위 기호의 값(`Value::Unit`, 계약 14를 계약 24가 넓힌 것)의 기록 철자는 `as`가 `unit`이고 값의 글은 그 단위의 기호다: `{"value":"mA","as":"unit"}`(꾸러미 S2-C 결정 31절의 10, 14절의 39). 쓰고 읽는 본문은 S2-N12다: 이 판의 `hbs_wire`는 그 값을 그 철자로 쓰고 읽는다(표에 없는 기호는 아래 "단위 값"). S2-N12 전에는 그 값을 쓰지 않았다(`Unencodable`).
- **기록 쪽 값.** 기록 줄의 값 자리는 모두 `LineValue`이고(인자, 읽은 값, 판정의 `value`, `let`의 값, 회차의 `vars`, 사건 항목의 `data`, `incomparable`의 `got`), 양만 서는 자리는 `LineQuantity`다(한계 항목 `LineLimitNote`의 `bound`와 `got`, `negative`의 `got`). `LineValue`의 갈래는 셋이다: 이 판이 읽은 값(`Known`), 쓴 그대로 지닌 양(`UnknownUnit`), 쓴 그대로 지닌 단위 값(`UnknownUnitValue { symbol }`, 아래 "단위 값"). `LineQuantity`의 갈래는 앞의 둘이다. 엔진과 호스트는 자기가 가진 값을 `Known`으로 쓴다(`From<Value>`, `From<Quantity>`, `From<LimitNote>`). `UnknownUnit`과 `UnknownUnitValue`를 주는 것은 바이트를 읽는 쪽(`hbs_wire`)뿐이다. 이 타입은 `hbs_record`에 있고 `hbs_schema::Value`에 두지 않는다(S2-C 결정 23절의 3): 쓴 그대로의 단위는 기록을 읽을 때만 생기는 사정이고, 계획과 엔진의 값은 언제나 단위를 안다.
- **팩 단위의 양.** 팩 단위의 양은 그 기록 자기 머리의 `units`와 제품 단위 표로 지은 단위 표로 읽는다. 살아 있는 레지스트리로 읽지 않는다(계획 계약 29 "The unit table of a record", 2절의 18). 그 표에 없는 기호의 양은 줄 오류가 아니고 짐작도 아니다: `UnknownUnit { value, symbol }`, 곧 그 줄이 쓴 수와 기호다("이 버전이 모르는 값"). 수는 다른 수처럼 표준 글만 받는다(4.1절). 이 판은 그 단위를 모르므로 그 값에 차원도 배율도 주지 않고, 아무것도 그 값을 견주거나 바꾸거나 판정에 쓰지 않는다. 그 값을 0, 제품 단위의 양, 낱말로 바꾸지 않는다(정직성 규칙 2, 6). fold는 값을 읽지 않으므로 그 값은 결과를 바꾸지 않는다(6절, 8절의 9).
- **쓰기.** `UnknownUnit`은 지닌 그대로 {`value`: 그 수의 표준 글, `unit`: 그 기호}로 쓴다. 다시 읽어 같은 값이 되지 않는 것은 쓰지 않는다(`Unencodable`, `hbs_wire.md` 8절의 "쓰지 않는 것"): 쓰는 단위 표가 그 기호를 가지면(다시 읽으면 `Known`이 된다), 그리고 기호가 빈 글이면(읽기는 빈 기호를 `WrongType { field: "unit" }`로 거절한다, `hbs_wire.md` 8.1절). 필드가 공개라 쓰는 쪽은 그런 값을 지을 수 있으므로 이 규칙은 쓰기가 본다(검토의 F19).
- **단위 값**(꾸러미 S2-C 결정 42절의 2, 19.5절). 단위 기호의 값(`as` `unit`)도 그 기록의 단위 표로 읽는다. 그 표에 없는 기호의 단위 값은 줄 오류가 아니고 짐작도 아니다: `LineValue::UnknownUnitValue { symbol }`, 곧 그 줄이 쓴 기호다(양의 `UnknownUnit`과 같은 "이 버전이 모르는 값"). 기호는 빈 글이 아닌 글이면 글자가 무엇이든 지닌다. 빈 기호는 단위를 이름 짓지 않으므로 줄이 아니다(`hbs_wire`의 읽기는 `WrongType { field: "value" }`). 이 판은 그 단위를 모르므로 그 값에 차원도 배율도 주지 않고, 아무것도 그 값을 견주거나 판정에 쓰지 않으며, 다른 단위나 낱말로 바꾸지 않는다(정직성 규칙 2, 6). 쓰기는 `{"value":"<기호>","as":"unit"}`이고, 다시 읽어 같은 값이 되지 않는 둘은 쓰지 않는다(`Unencodable`): 기호가 빈 글이면, 그리고 쓰는 단위 표가 그 기호를 가지면(다시 읽으면 `Known`의 `Value::Unit`이 된다). 단위 값은 값 자리에만 서므로 이 갈래는 `LineValue`에만 있다. `LineValue::known`은 이 갈래에 `None`이다.
- **머리 단위 선언의 문제가 보이는 자리**(S2-C 결정 24절의 9). 머리의 `units`에서 `with_units`가 받지 않는 선언(이름이 아닌 기호, 0 이하의 배율, 모르는 차원, 둘 이상이 선언한 기호, `hbs_schema.md` 4.6절)은 기록의 오류가 아니다. 그 문제는 두 자리에서 보인다.
  1. 머리: 머리를 읽는 쪽은 그 선언을 거르지 않고 쓴 그대로 `Header::units`에 둔다. `hbs_wire::record::unit_table(&header)`가 표와 함께 그 문제의 목록을 돌려주므로, 기록을 보여 주는 쪽은 그 목록을 머리 곁에 보인다. 저장소(`RunStore::append`, `read_run`)는 그 목록을 따로 내지 않는다: `read_run`이 돌려주는 머리에서 같은 목록이 언제든 다시 나오므로 둘째 사본을 두지 않는다.
  2. 그 선언을 쓰는 값: 문제로 표에 들지 못한 기호의 양은 `UnknownUnit`, 단위 값은 `UnknownUnitValue`이고 그 기호를 지닌다. 어느 값도 쓰지 않는 선언의 문제는 값을 바꾸지 않고 머리에만 있다.
- **이 판.** `as`, `UnknownUnit`, `UnknownUnitValue`를 쓰고 읽는 본문은 S2-N12다(`hbs_wire.md` 8절, 8.1절, 22절). S2-N12 전에는 `hbs_wire`가 양과 낱말이 아닌 값과 `UnknownUnit`을 쓰지 않았고(`Unencodable`), 표에 없는 기호의 양을 읽으면 1단계의 답 `WrongType { field: "unit" }`을 지켰다(1단계 시험 `hbs_wire/tests/lines`의 `a_value_is_a_quantity_of_the_product_table_or_a_word`가 박아 두었고, S2-N12가 W-2의 (a)의 넘김으로 그 기대를 바꿨다).

### 4.6 타입과 줄이 한 곳에서 만나는 두 자리

- 거부된 동작(`ActionOutcome::Refused`)의 `detail`은 `None`이다: 상대가 말한 것이 없다. 줄의 `detail`은 `EffectRefused { effect }`일 때만 있고 `{"kind":"<효과 등급>"}`이다. 다른 거부는 `detail`이 없다. 거부된 읽기(`ReadEvent::outcome`이 `Refused`, 18.1절)도 같다.
- `PreconditionUnverified`의 `reading`은 읽기 이름(`setpoint`)이다. 역할은 줄의 `verb`가 말한다.

## 5. 기준 기록이 고정한 엔진의 줄

엔진의 규칙은 계약 21(계획 2.3절)이 정한다. 기준 기록이 바이트로 고정하므로, 계획이 글로 정하지 않은 자리를 여기 적는다. 엔진의 설명 문서가 같은 말을 쓴다.

### 5.1 순서

- 머리, 역할마다 `safe_plan`, 테스트마다(`enter`, `setup`의 줄, 본문의 줄, `teardown`의 줄, `leave`), 끝 안전화(역할마다 `safe`, 확인 읽기, 채널마다 `end_state`), 꼬리.
- 동작 줄 앞에 그 동작의 사전 조건 읽기(`cause` `precondition`)가 오고, 그 읽기의 단계는 동작의 단계다.
- 창: 표본의 순간마다 아직 판정되지 않은 판정 줄의 읽기를 줄 순서로 하나씩. 판정 줄의 `verdict`는 그것을 정한 표본 읽기 바로 뒤, 같은 순간의 다음 줄 읽기 앞에 온다.
- `on fail stop`: 실패한 판정 줄 뒤로 본문의 남은 판정 줄마다 `not_evaluated`(`earlier_failure`) 줄을 쓰고 `teardown`으로 간다. `wait`와 동작은 줄을 쓰지 않는다.
- 본문의 동작이나 읽기가 `done`으로 끝나지 않으면 본문이 끝나고(`stopped_on_error`) `teardown`으로 간다. 남은 판정 줄은 `not_evaluated`(`earlier_error`)다.
- 읽기가 `done`으로 끝나지 않은 창 밖 `expect`는 판정 줄 `error`를 받는다: `window`, `evidence`, `value`, `origin`, `gap` 없이 `samples` 0.
- 포트를 잃으면(OD-31): 걸려 있던 요청의 줄(쓴 요청은 `unknown`에 `reply_lost`나 `deadline`, 쓰지 못한 요청은 `not_sent`), `fault`(`port_lost`), 진행 중인 테스트의 `leave`(`port_lost`), 아직 끝 상태가 없는 연 역할의 채널마다 `end_state`, 꼬리. 판정 줄, `teardown`, `safe`는 쓰지 않는다: 흐름 낱말이 나머지를 "돌지 않음"으로 말한다.
  - `fault`의 자세한 것과 쓰지 못한 요청 줄(`not_sent`)의 자세한 것은 포트를 잃은 실제 이유다(5.4절의 목록).
  - 끝 상태: 끝 상태표(5.3절)가 먼저다. 끝 안전화의 확인 읽기가 걸려 있을 때 잃으면 그 역할의 채널은 표대로다: 확인 읽기는 쓸 수 없음이므로 `safe`가 `done`이고 그 채널의 `commanded`가 참이면 `commanded`(지령됨(확인 불가)), 아니면 `unknown`. 그 밖의 채널(안전화를 아직 보내지 못한 역할, 안전 요청이 걸려 있던 역할)은 `unknown`이다.
- 답이 오지 않은 교환의 `t` 끝은 엔진이 결과를 안 순간(`Input::PortLost`의 `now`)이다.

### 5.2 판정 줄이 적는 것

| 줄과 결과 | `window` | `evidence` | `value`, `origin` | `samples`, `gap` |
|---|---|---|---|---|
| 창 안 `expect`, 통과 | 창 | 들어맞은 표본의 구간 | 그 표본의 것 | 그때까지의 표본 수, 간격 |
| 창 안 `expect`, 실패 | 창 | 첫 표본의 시작부터 마지막 표본의 끝 | 마지막 표본의 것. 파생 읽기(`hbs_engine.md` 3.1절)의 줄이 판정 구간 안에 수를 뽑지 못한 원천 줄을 받았으면 그 가운데 마지막 줄의 원문(글)과 그 출처다(FX-ENG3 요청 4, FX-GEN2: 못 읽은 응답이 실패의 이유로 보인다) | 전부, 간격 |
| `always`, 통과 | 창 | 첫 표본의 시작부터 마지막 표본의 끝 | 마지막 표본의 값, 표본 가운데 가장 낮은 출처 | 전부, 간격 |
| `always`, 실패 | 창 | 어긴 표본의 구간 | 그 표본의 것 | 그때까지의 표본 수, 간격 |
| 판정 불가 | 창 | 받은 표본의 범위, 없으면 없다 | 값 없음. 약한 근거면 `origin` | 받은 수, 표본이 있으면 간격 |
| 창 밖 `expect` | 없음 | 읽기의 구간 | 읽기의 것 | 1, 간격 없음 |
| 미평가 | 없음 | 없음 | 없음 | 0, 없음 |
| 읽기가 끝나지 않은 창 밖 `expect`(오류) | 없음 | 없음 | 없음 | 0, 없음 |

간격(`gap`)은 보낸 순간에서 첫 표본까지를 포함해 표본 사이의 가장 긴 거리다(계획 2.3절). 그래서 표본 하나로 판정된 줄은 보낸 순간에서 그 표본을 물은 순간까지의 거리다. 기준 기록처럼 보낸 순간에 답이 오고 첫 표본을 그 순간에 물으면 0이다(`hbs_engine.md` 5.4절).

`samples`는 그 줄이 판정에 쓴 표본의 수다. 미평가 줄은 판정하지 않았으므로 0이다: 같은 창에서 그 줄을 위해 앞서 받은 표본의 읽기 줄(`cause` `window`)이 기록에 있어도 그렇다(창 안에서 본문이 멈춰 미평가를 받은 줄). 기준 기록에는 이 경우가 없다.

### 5.3 끝 상태

| 확인 읽기 | `commanded`가 참 | `commanded`가 거짓, 또는 `safe`가 `done`이 아님 |
|---|---|---|
| `done`, 선언한 출처, 조건이 맞음 | `confirmed` | `confirmed` |
| `done`, 선언한 출처, 조건이 틀림 | `failed` | `failed` |
| 쓸 수 없음(`done` 아님, 낮거나 약한 출처, 필드 없음, 읽을 수 없는 값) | `commanded` | `unknown` |

한 채널에 동작 항목이 여럿인 계획에서 이 표의 `commanded`(그 채널의 원소들 가운데 가장 나쁜 것)와, 확인 읽기가 읽지 않는 항목이 있는 채널의 끝 상태는 「P3-C2A」다(계약 변경 P3-C2A, ADR 0075). 한 채널에 동작 항목이 하나인 계획에서는 이 표 그대로다.

### 5.4 호스트가 쓰는 자세한 것의 `kind`

호출과 교환의 줄(`action`, `read`, `safe_plan`, `safe`):

| 자리 | `kind` | `text` |
|---|---|---|
| 응답 `outcome` `rejected`, `failed` | `rejected`, `failed` | 응답이 준 글이 있을 때 |
| 오류 `not_sent`, `rejected`, `unsupported`, `out_of_range` | 오류 종류의 철자 | 오류의 `detail` |
| 오류 `outcome_unknown`, `io` | 오류 종류의 철자 | 오류의 `detail` |
| 알아듣지 못한 응답 | `not_understood` | 받은 `result`나 `error` 멤버의 JSON 글 그대로 |
| 쓴 요청의 답을 잃음(`Outstanding::Written(ReplyLost)`). 받은 메시지가 포트를 잃게 해 버린 쓴 요청도 맞는 낱말이 없어 이 낱말이다(`hbs_cli.md` 21.9절의 3, 꾸러미 S2-C 결정 51절의 C9 (a)). 그 넓은 쓰임은 묶음 B 동결의 이름 붙인 한계 4이고 닫는 것은 3단계 기록 계약이다(`hbs_wire.md` 14.1절) | `reply_lost` | 없음 |
| 쓴 요청의 호스트 한도가 지남(`Outstanding::Written(Deadline)`) | `deadline` | 없음 |
| 쓰지 못한 요청(`Outstanding::NotWritten`) | 포트를 잃은 이유(아래 목록) | 그 목록대로 |
| 구독이 이미 `STREAM_BUDGET`개라 보내지 않은 구독(`subscribe` 줄의 `not_sent`, 계약 29f, 부록 C B8) | `stream_budget` | 없음 |
| 연 끝점이 알리지 않은 그룹의 멤버라 가드가 거부해 묻지 않은 구독(`subscribe` 줄의 `not_sent`, `t`와 `clock` 없음. 이 자세한 것은 호스트가 아니라 엔진이 쓴다. `hbs_engine.md` 16.11절의 "읽기 호출", 꾸러미 S2-C 결정 47절의 C5). 그 구독으로 시작하려던 `start`의 `resource` 줄(`failed`)도 같은 자세한 것을 지닌다 | `group_not_offered`(거부의 철자 그대로) | 그 그룹 이름 |

**포트를 잃은 이유.** 연결이 왜 끝났는지, 왜 요청을 실을 수 없었는지를 말하는 낱말의 목록은 이것 하나다. `fault` `port_lost`의 자세한 것(`Input::PortLost::detail`)과 쓰지 못한 요청 줄(`not_sent`)의 자세한 것이 이 낱말을 쓴다. 연결의 끝이 다른 고장(`launch_failed`, `handshake_failed`, `open_failed`)을 낳았으면 그 고장의 자세한 것도 이 낱말이다. 자세한 것은 실제로 일어난 이유다: 요청이 쓰이기 전에 거절되었으면 그 순간의 실제 끝 이유이고, 아는 이유 대신 다른 낱말을 쓰지 않는다. 계약 21(`hbs_cli.md`)은 이 목록을 가리키고 다른 낱말을 쓰지 않는다. 연결의 끝이 아닌 고장의 자세한 것(띄우기 실패, 다른 프로토콜, 다른 다이제스트 같은 것)은 계약 21이 정한다.

| `kind` | 언제 | `text` |
|---|---|---|
| `stdout_closed` | `hbs_rpc::EndReason::StdoutClosed`: 어댑터의 stdout이 EOF에 닿았다 | 없음 |
| `pipe_read_failed` | `EndReason::Fault(e)`이고 `e.kind`가 `ErrorKind::Read`: 파이프 읽기가 실패했다 | `e`의 글(`Display`) |
| `pipe_write_failed` | `EndReason::Fault(e)`이고 `e.kind`가 `ErrorKind::Write`: 파이프 쓰기가 실패했다 | `e`의 글 |
| `connection_fault` | `EndReason::Fault(e)`이고 `e.kind`가 그 밖의 것: 연결을 끝낸 고장(줄 길이 넘침 `LineLimit`, LF 없이 끝남 `UnterminatedLine`, 수신 큐 넘침 `QueueFull` 같은 형식 위반이나 넘침) | `e`의 글 |
| `owner_dropped` | `EndReason::OwnerDropped`: 호스트가 연결을 놓았다. 연결 모듈이 실행 내내 연결을 쥐므로 1단계 호스트에서는 닿지 않는다 | 없음 |
| `input_closed` | `EndReason::InputClosed`: 받는 쪽(`serve_stdio`)의 끝이다. 호스트의 연결(`connect_device`)에는 오지 않는다 | 없음 |
| `deadline` | 호스트 한도(`sim_reply`)가 지나도록 답이 없다. 시뮬레이터가 답하지 않으면 잃은 것이다(계획 3.12절 규칙 6). 쓰기 전의 `Closed` 거절에서 끝 이유가 그 한도 안에 오지 않은 때도 이것이다(아래 글머리) | 없음 |
| `not_understood` | 실행을 이어 갈 수 없는 답: `sim.advance`의 오류 응답, 보낸 `to_ns`와 다른 값, 알아듣지 못한 답(시뮬레이터의 시계를 믿을 수 없다) | 받은 `result`나 `error` 멤버의 JSON 글 그대로 |
| `transport` | 연결은 끝나지 않았는데 `hbs_rpc`가 요청을 쓰기 전에 거절했다(송신 큐가 가득 참 `QueueFull`, 대기 한도 `PendingLimit`, 번호 소진 `IdExhausted` 같은 보내기 전 오류) | 그 오류의 글 |
| `unencodable` | 요청을 부호화할 수 없다(`hbs_wire`가 거절한 인자) | 거절의 글 |
| `credit_exceeded` | 구독의 남은 credit이 0인데 `device.event`가 왔다(부록 C B9, 계약 29f) | 그 `subscription` |
| `subscription_unknown` | 구독 표에 없는 `subscription`의 `device.event`가 왔다(B9, 계약 29f) | 그 `subscription`. 그 글이 비면 이 줄을 기록할 수 없다(빈 `text`는 거절되어 종료 4이고 기록은 미완이다): 묶음 B 동결의 이름 붙인 한계 5이고 닫는 것은 3단계 기록 계약이다(꾸러미 S2-C 결정 51절, `hbs_wire.md` 14.1절) |

- 앞의 여섯은 `hbs_rpc::EndReason`의 갈래마다 하나다(`Fault`는 오류 종류로 셋). `EndReason`은 닫힌 열거이므로 호스트의 대응은 빠짐이 없다. 그 뒤의 넷은 호스트가 정하는 이유다. 마지막 둘(`credit_exceeded`, `subscription_unknown`)은 묶음 B의 받기가 정하는 이유이고(`hbs_cli.md` 21.3절, 21.6절), 첫 표의 `stream_budget`과 함께 꾸러미 S2-C3 행 j0이 더했다(꾸러미 S2-C 결정 34절의 10).
- 연결이 끝난 뒤 쓰려던 요청이 거절되면(`hbs_rpc`의 `Closed`) 자세한 것은 `transport`가 아니라 그 연결의 끝 이유의 낱말이다. 연결의 입력은 끝 이유가 저장되기 전에 닫힐 수 있으므로(어댑터가 나갔고 그 출력을 아직 끝까지 읽는 중), 호스트는 끝 이유를 연결의 종료 신호(`Connection::termination()`, `hbs_rpc.md`)로 호스트 한도(`sim_reply`)까지 기다린다. 그 안에 오지 않으면 자세한 것은 `deadline`이다: 한도가 답 없이 지났다. `transport`는 끝난 연결에 쓰지 않는다(`hbs_cli.md` 6.5절, 꾸러미 S1-R 판정의 honesty-2와 그 뒤의 판정).
- 오류의 글(`e`의 글, `transport`의 `hbs_rpc` 오류 글, `unencodable`의 `hbs_wire` 거절 글)은 사람이 읽는 글이고 그 모양은 계약이 아니다. 낱말(`kind`)이 계약이다. `not_understood`의 `text`는 받은 원문 그대로다.

## 6. fold

`fold(events)`는 기록을 결과로 접는다. 결과의 어느 것도 기록에 저장하지 않는다. S3-N4r부터 `RecordFold`와 같은 핵을 쓰며 파일마다 백만 줄 상한을 적용한다(20.3·21절). 슬라이스를 만들지 않는 호출자는 머리 한 줄로 시작하고 push/finish를 쓴다.

### 6.1 기록이 아닌 것 (`FoldError`)

기록의 처음부터 보아 첫 문제를 돌려준다. 한 줄에 문제가 둘 이상이면 그 줄은 이 차례로 본다: 첫 줄이면 먼저 머리인지(`NoHeader`)와 판(`UnknownRecordVersion`)을, 그다음 번호(`OutOfOrder`), 원천(`MixedSource`), 꼬리 뒤(`AfterTail`), 자리(`Misplaced`), 깊이(`TooDeep`)다. 판을 먼저 보는 것은 모르는 판의 다른 멤버를 믿을 수 없어서다(14절의 20). 자리를 깊이보다 먼저 본다: 자리가 없는 `enter`는 깊이와 상관없이 `Misplaced`다(14절의 44).

| 오류 | 언제 |
|---|---|
| `NoHeader` | 줄이 없거나 첫 줄이 머리가 아니다 |
| `UnknownRecordVersion { record }` | 머리의 `record`가 읽는 판(`RECORD_VERSIONS_READ`, 1, 2, 3, 4)이 아니다(FX-STOP, FX-GEN2, FX-ASK1) |
| `OutOfOrder { n }` | 자리 i의 줄이 `n` i를 갖지 않는다(`n`은 그 줄의 것) |
| `MixedSource { n }` | 줄의 `source`가 머리의 `target`이 아니다 |
| `AfterTail { n }` | 꼬리 뒤에 줄이 있다 |
| `Misplaced { n }` | 기록에 자리가 없는 줄: 둘째 머리, 테스트가 열려 있는데 온 `enter`, 열린 테스트가 없거나 단계가 다른 `leave`, 단계가 있는데 열린 테스트 밖이거나 다른 테스트를 가리키는 줄(`action`, 단계 있는 `read`, `wait`, `verdict`), `safe_confirm`이 아닌데 단계가 없는 `read`와 그 반대. 계약 29c의 줄에서는 6.5절의 규칙 7과 14절의 41~44, 49가 넓힌 것(범위가 열리는 자리, 가장 안쪽 범위의 `leave`, 흐름과 맞지 않는 이유, 단계 있는 `mark`, `let`, `resource`, 열린 범위가 없을 때의 엔진 해제, 결과가 지닐 수 없는 멤버를 든 `enter`) |
| `TooDeep { n }` | 계약 29c: `enter`가 범위를 `MAX_SCOPE_DEPTH`(64)보다 깊게 연다. 테스트가 한 겹(파일의 `setup`이나 `teardown`도 한 겹), 그 안의 `step`, `call`, `iteration`이 한 겹씩이다: 64겹째는 받고 65겹째를 여는 `enter`가 이것이다. 기록은 바깥 입력이므로 fold와 그 결과의 drop이 끝없이 되돌지 않는다(ER-5): fold는 열린 범위를 목록에 쥐고 되돌지 않는다. 가장 깊은 계획과의 셈은 14절의 38이다 |

- 단계가 있는 줄은 두 조건을 다 채울 때만 열린 테스트의 줄이다: `in`이 그 테스트의 `enter` 단계의 것과 같고, 경로가 그 테스트의 경로이거나(본문) 그 뒤에 `setup` 하나나 `teardown` 하나가 붙은 것이다. 그 밖(다른 파일, 다른 테스트, `[file]`, `[file, test:1, setup, setup]`, `[file, test:1, teardown, setup]` 같은 경로)은 `Misplaced`다. 1단계 기록의 경로 마디는 4.1절의 앞의 넷뿐이다(14절의 21). 뒤의 셋(`step:<k>`, `call:<line>`, `iter:<i>`)이 든 줄은 그 마디가 연 범위의 줄이고, 그 범위가 열려 있지 않으면 `Misplaced`다(6.5절의 규칙 7, 14절의 41).

### 6.2 결과

- `complete`: 마지막 줄이 꼬리다. 꼬리가 없으면 미완이다(`false`).
- `refused`: `refused` 줄이 있다. `faults`: `fault` 줄의 종류를 기록 순서로. `source`: 머리의 `target`.
- `tests`: 범위가 `test`인 `enter` 하나에 `TestResult` 하나, 기록 순서로. `step`과 `title`은 `enter`의 것이다. `lines`는 그 테스트 안의 `verdict` 줄 전부(`setup`, 본문, `teardown`, 어느 깊이든)를 기록 순서로. `scopes`, `engine_released`, `file_setup_failed`, 그리고 `files`와 `attachments`는 6.5절이다.
- `end_states`: `end_state` 줄마다 하나, 기록 순서로.

### 6.3 테스트의 판정 (계획 3.7절, OD-14, OD-35)

1. 줄의 문맥은 단계 경로로 읽는다: `setup` 마디, `teardown` 마디, 둘 다 없으면 본문.
2. 본문: 본문 `verdict` 줄 가운데 무게(`Verdict::weight`)가 있는 줄마다 그 판정, 그리고 `done`으로 끝나지 않은 본문의 `action`(거부 포함)이나 `read`마다 `Error`가 판정 후보다.
3. `setup`: `done`으로 끝나지 않은 동작이나 읽기, `pass`가 아닌 판정 줄이 있으면 `setup_failed`이고 판정 후보 `Error`를 준다(준비 실패). `teardown`: 같은 것들이 `cleanup_failed`만 세운다. 판정도 종료 코드도 바꾸지 않는다.
4. `leave`의 `flow`가 `port_lost`이거나 `leave` 없이 끝난 테스트는 판정 후보 `Error`를 준다.
5. 2~4가 준 후보 가운데 가장 무거운 것이 판정이다. 무게가 같으면 기록에서 먼저 온 것이다(설계 6.7절: 부모는 자식 가운데 가장 무거운 것). 그래서 본문의 `aborted` 판정 줄은 3번과 4번의 `Error`보다 무겁다(14절의 22). 2~4가 아무것도 주지 않으면: 본문에 미평가(`not_evaluated`) 판정 줄이 있으면 그 첫 줄의 판정이다(`미평가(이유)`는 이유를 지닌다, 정직성 규칙 2). 판정 줄이 하나도 없으면 `NoVerdict`다(판정 없음, `ux.md` 3절: "판정 줄이 하나도 없는 테스트"). 판정 없음은 통과가 아니다. 이 규칙은 어느 층에서나 같다: 테스트와 6.5절의 범위(`step`, `call`, 회차)가 같은 규칙으로 접힌다(꾸러미 S2-C 결정 39절의 7, `fix.md`의 C14).
   - **건너뜀 줄.** 미평가 줄이 없으면 첫 건너뜀(`skipped`)의 판정, 그것도 없으면 판정 없음이다: 차례는 미평가, 건너뜀, 판정 없음이다(꾸러미 S2-C 결정 40절의 5, 19.4절의 1에 대한 답). `no_verdict` 판정 줄은 아무것도 주지 않는다. 테스트에서는 본문의 줄(어느 깊이든)만 이 차례에 든다: `setup`과 `teardown`의 줄은 3번대로 준비 실패와 정리 실패만 세운다.
   - **넘김(S2-N11).** 1단계 시험 둘이 앞의 답(후보가 없으면 미평가 줄이 있어도 `NoVerdict`)을 박아 두었고, S2-N11이 이 규칙으로 둘의 기대만 고쳤다(결정 23절의 11과 같은 꼴): `tests/verdicts/`의 `weightless_lines_give_no_verdict_and_no_check`(미평가 둘, 건너뜀 둘, 판정 없음 하나의 본문이 이제 첫 미평가 줄의 판정 `not_evaluated`(`earlier_failure`)다. `checks`는 그대로 0. 단계 끝 손질 S2-D3이 이름을 그 기대에 맞춰 `weightless_lines_give_the_first_not_evaluated_verdict_and_no_check`로 바꿨다)와 `tests/properties/`의 `a_well_formed_record_folds_by_the_rules_of_its_lines`(그 판정 모형 `expected`가 후보가 없으면 본문의 첫 미평가 줄, 첫 건너뜀 줄, 판정 없음의 차례를 준다). 기준 기록에는 무게 있는 줄 없이 미평가 줄만 가진 테스트가 없으므로 기준의 결과는 두 답에서 같다(`suite`의 step `Glitch`는 범위이고 16.5절의 읽기 10이 이 규칙대로 적었다).
6. `checks`: 본문 `verdict` 줄 가운데 무게가 있는 줄의 수. `not_evaluated`, `skipped`, `no_verdict`는 무게가 없다. `setup`과 `teardown`의 판정 줄은 세지 않는다.
7. `flow`는 판정을 정하지 않는다.

### 6.4 계약 29c의 줄 (S2-N11이 접는다)

계약 29c의 꼴인 줄은 6.1~6.3절의 규칙과 6.5절의 규칙 B로 접힌다. 행 d3이 둔 골격(번호, 원천, 꼬리 뒤 다음, 자리 앞의 `NotInThisStage`)은 S2-N11이 없앴다. 줄마다 어디에 서고 무엇을 주는지는 이렇다.

- `subscribe`와 `event` 줄, 단계 없는 `resource` 줄은 머리와 꼬리 사이 어디든 서고(규칙 7) 판정 후보를 주지 않는다(규칙 2, 4). `event` 줄의 워터마크가 어느 꼴이든(`through`, `through_raw`, 없음) 그렇다(19절).
- `mark`, `let`, `wait`(맞은 `wait until`도), 단계 있는 `resource` 줄은 그 단계의 자리에 선다. 명시한 `start`가 `failed`이면 같은 결과의 동작 줄처럼 접는다(판정 72). 준비에서는 준비 오류이고 본문에서는 오류 판정(끝 상태가 확인되면 종료 2)이다. 정리에서는 본문 판정을 보존하고 그 단계와 원인을 정리 실패로 기록한다. 그 밖의 자원 줄은 판정 후보를 주지 않는다. `done`으로 끝난 `attach`는 그 파일을 `attachments`에 넣는다(14절의 50).
- `test`가 아닌 범위의 `enter`와 `leave`는 범위를 열고 닫는다(규칙 1, 3). 흐름 `stopped_on_watch`, `skipped`, `file_setup_failed`와 `reason`은 규칙 3이다.
- 엔진이 풀려고 낸 `action`(`engine_release`)과 `resource`는 규칙 5다: 그 동작은 본문의 교환이 아니다.
- 원인이 `watch`, `let`, `wait_until`, `identity`(행 j0)이거나 `args`가 있거나 결과가 `refused`(행 j0)인 `read`는 1단계의 읽기처럼 그 줄의 교환이다: `done`으로 끝나지 않으면(거부 포함) 문맥의 오류, 준비 실패, 정리 실패다.
- 모드가 `never`, `watch_always`, `watch_never`, `let`, `wait_until`인 `verdict`는 그 판정의 무게를 갖고 본문에서는 검사다(규칙 1, 2). `hold`, `through`, `notes`는 fold가 읽지 않는다.

행 j0의 나머지 꼴은 1단계 규칙으로 접힌다(18절): 둘째 묶음의 거부로 끝난 `action`은 다른 거부처럼 `done`으로 끝나지 않은 동작이다(fold는 거부의 종류를 읽지 않는다). 고장 `identity_mismatch`는 다른 고장처럼 `faults`에 들고 종료 2다. 사전 점검의 거절을 실은 `refused`는 계획이 거부한 실행처럼 `refused`다. 안전 계획의 `nothing`은 fold가 읽지 않는다.

머리의 `packs`, `units`, `selection`, `images`, 새 입력 종류는 결과를 바꾸지 않는다: fold는 머리에서 판과 대상만 읽는다. 줄의 값(`LineValue`, `LineQuantity`)도 읽지 않으므로 `UnknownUnit`인 값은 그 줄의 결과를 바꾸지 않는다(4.5절). 1단계 기록의 결과에서 계약 29c의 멤버는 "선언 없음"이다: `scopes`는 `[]`, `engine_released`와 `file_setup_failed`는 거짓, `files`와 `attachments`는 `[]`. 그래서 1단계의 모든 기록과 시험은 넓힘 전과 같은 결과로 접힌다(W-1). 바뀐 것은 넘김의 기대뿐이다(6.3절의 규칙 5, 7절).

### 6.5 기록 부분 B의 fold 규칙 (S2-N11이 닫는다)

부록 C 3.3.4의 규칙이다. S2-N11이 이 목록에서 표 사례를 하나씩 써서(`tests/part_b/`) 6.4절의 골격을 없앴다. 계약이 정하지 않아 그 꾸러미가 고른 읽기는 14절의 41~53이다.

1. `scope`가 `test`인 `enter`만 `TestResult`를 연다. 그 안의 `step`, `iteration`, `call`은 겹쳐서 `ScopeResult`가 된다. 범위의 판정은 자식 가운데 가장 무거운 것이다(설계 6.7절). 무게 있는 후보가 없는 범위는 6.3절의 규칙 5대로 첫 미평가 줄의 판정, 미평가 줄이 없으면 첫 건너뜀 줄의 판정이고(꾸러미 S2-C 결정 40절의 5), 그것도 없으면 판정 없음이다(16.5절의 읽기 10). `checks`는 본문 어느 깊이의 무게 있는 판정 줄이든 센다. `watch`의 판정도 센다.
2. `let` 줄, 맞은 `wait until`, 실패한 명시적 시작 이외의 `resource` 줄, `event` 줄은 무게가 없다. 모드 `let`이나 `wait_until`의 판정 줄은 그 판정의 무게를 갖는다.
3. 흐름 `skipped`의 `leave`는 `Verdict::Skipped(reason)`을 준다. `file_setup_failed`는 `Error`와 `file_setup_failed`를 준다. `stopped_on_watch`는 그것만으로 아무것도 정하지 않는다(그 `watch`의 판정 줄이 정한다).
4. `done`이 아닌 `subscribe`와 `mark` 줄은 자기 판정 후보를 주지 않는다. 그 줄이 망친 관찰자는 이미 판정 불가를 지닌다.
5. 엔진이 푼 것은 `engine_released`를 세운다. 판정도 종료 코드도 바꾸지 않는다. `done`이 아닌 풀기는 `cleanup_failed`(테스트 범위)나 파일의 `cleanup_failed`를 세운다.
6. 종료 코드: 판정이 `Skipped`인 테스트는 돌지 않았다. 돈 테스트가 없으면(고른 것이 없거나 모두 건너뜀) 3이다. 파일의 `setup_failed`는 이미 `Error` 테스트를 주므로 2다. 그 밖은 7절 그대로다. S2-N11이 이 규칙을 `exit_code`에 넣었다(7절의 4행, 14절의 30과 51).
7. `Misplaced`는 계약 25의 경로 문법으로 넓어진다: 줄은 그 경로가 앞부분인 열린 범위 가운데 가장 안쪽의 것에 속한다. `subscribe`, `event`, 단계 없는 `resource` 줄은 머리와 꼬리 사이 어디든 온다.

8. 준비 줄의 정상 응답이 실패한 뒤 시작하지 않은 범위의 미평가 줄은 가장 가까운 열린 상위 범위에 속한다. `step`은 소속 위치, `unrun.planned_step`은 계획한 검사의 전체 위치, `unrun.blocked_by`는 실행을 막은 줄의 전체 위치다. 접은 줄은 계획 위치와 원인을 보존한다. 미평가의 표본 수는 0이고 값·시간·근거는 없다. 열지 않은 범위나 실행한 검사의 수를 늘리지 않는다. 다른 판정이나 잘못된 소속은 `Misplaced`다. 준비 중 제어 EOF·PortLost는 중단 사건과 leave를 쓰며 미평가 줄을 추가하지 않는다. 파일 준비가 막은 테스트의 흐름은 `FileSetupFailed`다(판정 41).
   본문 실패나 watch 위반에는 2단계 바이트가 동결되어 있다. 따라서 `unrun` 없이 `step`에 전체 계획 경로를 둔다. `earlier_failure` 또는 `earlier_error` 미평가이고 값·증거·표본 없이 가장 가까운 열린 상위 범위 아래의 계획 경로여야 한다. 접기는 그 범위에 줄을 두고 계획 위치를 보존한다(판정 42).
정리 실패는 `RunResult.cleanup_failures`에 원래 사건 번호 `n`, 선택 위치 `step`, 기록에 있는 원인 `kind`를 순서대로 보존한다(판정 38). 단계 없는 자원 해제의 위치는 비워 둔다. 교환의 가드 거부는 거부 종류, 보낸 교환은 상세 원인이 있으면 그 종류, 없으면 교환 결과를 싣는다.

9. 제어 상실의 `engine_release`가 테스트 또는 파일을 명시하면 그 해제의 소속에 정리 실패를 기록한다. 파일 정리 블록이 없으면 마지막 테스트 뒤 닫힌 그 파일의 결과에 속한다. 본문 판정과 검사 수는 보존한다. 멤버가 없는 사건은 원래 위치의 준비·본문·정리 규칙을 따른다.

- `files`: 기록이 파일 범위(`file_setup`, `file_teardown`)를 가진 시험 파일마다 하나, 기록 순서로. `attachments`: `attach`가 결과에 넣은 첨부 파일의 경로, 기록 순서로. 둘 다 1단계 기록에서는 `[]`다.

## 7. 종료 코드 `exit_code`

첫 규칙이 이긴다.

| 순서 | 코드 | 언제 |
|---|---|---|
| 1 | 4 `Unconfirmed` | 기록이 미완이다(`complete`가 거짓), 또는 벤치나 연습 세션의 채널 끝 상태가 하나라도 `confirmed` 이외다(판정 64 K1) |
| 2 | 2 `Errored` | 거부, 고장, 위치와 관계없는 제어 상실, 사람의 정지(기록 판 2, FX-STOP), 실행의 끝이 남긴 돌지 않은 선택 테스트(`not_run`, FX-ENG4: 실행이 끊겼다), 줄이 따로 없는 실행의 끝(`run_end`, 기록 판 3, FX-END: 끊은 테스트가 없어도), 시뮬레이션의 미확인 끝 상태, 또는 테스트 판정 `Error`·`Aborted` |
| 3 | 1 `Failed` | 판정이 `Fail`이나 `Inconclusive`인 테스트가 있다 |
| 4 | 3 `NothingRan` | 돈 테스트가 없다: 들어간 테스트가 없거나, 모든 테스트의 판정이 `Skipped`다(6.5절의 규칙 6) |
| 5 | 0 `Clean` | 그 밖. `NoVerdict` 테스트도 여기다. 이 코드가 그 테스트를 통과라 부르지 않는다 |

계약 29c가 바꾼 것은 4행뿐이다(6.5절 규칙 6, "모두 건너뛴 실행은 3"). 1단계 시험 `no_test_is_3_and_the_weightless_words_are_0`(`tests/exit/mod.rs`)이 `Skipped` 테스트 하나만 든 결과를 0으로 박아 두었고, S2-N11이 넘김으로(꾸러미 S2-C 결정 23절의 11) 그 `Skipped` 행 둘의 기대만 3으로 고쳤다. 미평가(`not_evaluated`) 행 둘과 판정 없음은 그대로 0이다: 그 테스트는 돌았다.

## 8. 보장

1. 줄의 철자 표는 닫혀 있고 `as_str`과 `parse`는 서로의 역이다.
2. `exit_code`는 7절의 순서 그대로다. 미완은 다른 무엇보다 먼저 4다.
3. `NoVerdict`는 통과로도, 그 자체로 0이 아닌 코드로도 바뀌지 않는다.
4. 기록에 없는 것을 결과에 지어 넣지 않는다. 결과의 모든 것은 기록의 줄에서 온다.
5. 시뮬레이션 실행의 모든 줄은 그렇다고 말한다(I13). 머리와 다른 원천의 줄은 결과가 아니라 fold 오류다.
6. `fold`는 어떤 입력에도 panic하지 않는다. 같은 줄은 같은 결과를 준다.
7. 계약 29c의 철자 표도 닫혀 있고, `StreamRef`의 `as_text`와 `parse`는 서로의 역이다.
8. 1단계의 줄은 계약 29c 뒤에도 같은 결과로 접힌다(넘김의 기대 말고, 6.3절과 7절). 계약 29c의 꼴인 줄은 6.4절과 6.5절대로 접히고, 자리가 없으면 `Misplaced`, 너무 깊으면 `TooDeep`이다. fold는 깊이와 상관없이 되돌지 않는다.
9. 단위를 모르는 양은 쓴 그대로의 수와 기호로 남고 다른 값이 대신하지 않는다(`UnknownUnit`, 4.5절). 그 값이 든 줄은 같은 줄의 값을 읽었을 때와 같은 결과로 접힌다. `LineValue::known`과 `LineQuantity::known`은 그 값에 `None`이다.

## 9. 호출자가 가정하면 안 되는 것

- `leave.flow`가 판정이다. 아니다.
- `done`인 동작이 통과다. `outcome`은 교환이 어떻게 끝났는지일 뿐이다.
- `setup`이나 `teardown`의 통과한 판정 줄이 테스트를 통과로 만든다(OD-35).
- 사용법 오류나 적재 오류 뒤에 실행 폴더가 있다.
- 머리의 가릴 필드가 실행마다 같다.
- `Unknown`이 `Failed`와 같다. 다르다(ER-3).
- 거부 항목에 언제나 한계의 이름과 최대가 있다. `above_max`에만 있다(4.1절).
- 포트를 잃은 자세한 것이 언제나 `stdout_closed`다. 실제 끝 이유다(5.4절).
- 읽은 값의 `t`와 `clock`이 엔진의 판정에 쓰였다. 적기만 한다(설계 7장).
- 머리에 `packs`가 없으면 팩이 없었다. 1단계 기록은 팩을 말하지 않을 뿐이다.
- 팩 항목의 `state`가 이 크레이트의 닫힌 표의 철자다. 계약 26의 철자를 그대로 지닌다.
- `units`가 제품 단위를 담는다. 제품 단위가 아닌 선언만 담는다.
- `StreamRef`의 번호가 시간이나 구독 순서를 말한다. 이름일 뿐이다.
- `event` 줄의 `through`를 엔진이 워터마크로 썼다. 다른 시계의 것은 기록되고 쓰이지 않는다(B16). `through_raw`는 호스트가 엔진에 워터마크로 넘기지도 않은 것이다(19절).
- 파일 범위가 없을 때 빈 루트가 생긴다. 아니다. S3-N4r부터 실제 파일 준비·정리 루트의 판정 줄과 자식 범위만 `setup`/`teardown`에 지닌다(20.3절).
- 범위의 판정이 그 범위의 `lines`에서만 온다. 자식 범위와 그 범위의 교환, 떠난 흐름도 후보다(6.5절의 규칙 1, 16.5절의 읽기 10).
- 기록 줄의 값이 언제나 `Known`이다. 머리가 선언하지 않은 단위의 양은 `UnknownUnit`이다(4.5절). `UnknownUnit`에 차원이나 배율이 있다. 없다.
- 머리의 `units`가 모두 단위 표에 들었다. 표에 든 것은 `unit_table`이 말하고, 들지 못한 것은 그 문제의 목록에 있다(4.5절).
- `selection`이 없으면 실행이 테스트를 하나도 고르지 않았다. 선택을 받지 않았다는 것이다(모든 테스트를 고른 실행). 기록에 없는 테스트가 무엇인지는 `selection`이 말하지 않는다.
- `images`가 프로필의 모든 이미지를 든다. 해시를 낸 이미지만 든다(4.2절).
- 줄이 없는 테스트는 모두 선택이 뺀 것이다. 신원 불일치로 실행이 멈추면 남은 테스트에도 줄이 없고, 그 앞의 고장 줄 `identity_mismatch`가 그것을 말한다(18절).
- 사전 점검의 거절에 언제나 자리가 있다. 프로필이나 대상에 대한 거절(이미지, 쌍둥이가 없는 타입)에는 자리가 없다(18절).
- 채널 글이 언제나 `1` 같은 수다. 채널이 없는 장치의 채널은 끝점 id(`twin`)다(18절).
- `Debug` 출력의 모양.

## 10. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| 무장·일시 정지·안전 사다리 사건의 발생, 벤치 머리 채움 | 뜻은 계약 32a(S3-C1b e), 실행은 S3-N2와 관문 뒤 S3-ON. 기록 타입은 무장을 허가하지 않는다 |
| "기록 정리" | 5단계 |

2단계의 구현 꾸러미가 닫은 행은 표에서 뺐다: 계약 29c의 줄과 멤버, `as`가 붙은 값과 `UnknownUnit`, 머리의 `selection`과 `images`, 단위 기호 값 `as: "unit"`, 행 j0의 멤버, `refused` 줄의 진단 데이터의 바이트는 S2-N12(`hbs_wire`, 4.2절, 4.5절, 18절, 19.2절), 첨부 파일 `attachments\<handle>.jsonl`은 S2-N13(`hbs_run_store`), 머리의 `selection`과 `images`를 채우는 것은 계약 50의 규칙과 S2-N16b, 넘기지 않은 워터마크(`LineThrough::Raw`)를 엔진에 주고 `event` 줄에 쓰는 것은 S2-N16b와 S2-N14(결정 39절, `fix.md`의 C10)가 닫았다. S2-N12 전에는 데이터를 지닌 `refused` 줄이 쓰이지 않았다(`Unencodable`): 거부된 실행의 기록이 그 데이터를 소리 없이 잃지 않게 하려는 것이었다.

## 11. fixture

### 11.1 데이터 (주인: 계약 19)

`.gitattributes`의 `* -text` 아래에서 바이트 그대로다. 모두 UTF-8, LF, BOM 없음, 끝 줄바꿈 하나, 탭과 빈 줄이 없다.

**기준 기록** `fixtures/s1/runs/<id>.run.jsonl`. 시뮬레이터 시나리오 일곱과 재생 상대 시나리오 둘(계획 1.3절). 가릴 자리는 `*`다.

| id | 줄 | 끝 상태 | 종료 |
|---|---|---|---|
| `pass` | 32 | `confirmed` | 0 |
| `fail_current` | 37 | `confirmed` | 1 |
| `fail_teardown` | 40 | `confirmed` | 1 |
| `limit_static` | 3 | 없음 | 2 |
| `foreign_setpoint` | 13 | `confirmed` | 2 |
| `nothing` | 2 | 없음 | 3 |
| `no_verdict` | 13 | `confirmed` | 0 |
| `peer_faults` | 41 | `failed` | 2 |
| `sim_lost` | 11 | `unknown` | 2 |

- `peer_faults`는 `peer_faults.hbt`의 열 테스트를 쓰인 그대로 돈다(`decisions.md` 7절 28): 1 켜고 둔다(판정 없음), 2 응답 `rejected`, 3 응답 `failed`, 4 오류 `not_sent`, 5 오류 `rejected`, 6 오류 `outcome_unknown`, 7 오류 `io`, 8 이 판이 모르는 출처(`estimated`), 9 타입 밖의 값(`dimmed`), 10 이른 쪽 경계를 모르는 값(`[null,0]`, 판정은 통과). 끝에서 `device.safe`가 `commanded` 거짓을 답하고 확인 읽기가 `on`이다(끝 상태 `failed`). 응답의 원문과 오류의 `detail` 글은 이 기록이 정했고, 계약 18의 대화록이 같은 글을 쓴다.
- `sim_lost`는 `pass.hbt`를 돌다 첫 창 표본의 요청을 쓴 뒤 상대가 끝난다.

**변형 줄** `fixtures/s1/runs/variants.lines`. 첫 줄 `hbs-lines 1 record`, 그다음 46줄. 시나리오 기록에 없는 줄 종류, 멤버, 철자마다 한 줄: 모델 없는 머리, 거부(심각도 `unresolved`, 층 `syntax`·`structure`, `exceeded` 없음), 고장 넷(`launch_failed`, `handshake_failed`, `open_failed`, `sim_not_exited`), 저장되지 않은 안전 계획 셋, `limit_unbound`, 사전 조건의 원인 일곱, `effect_refused`, 기한이 지난 동작(소수와 `mA`), 쓰지 못한 동작과 확인 읽기, `done`이 아닌 읽기 셋, 출처 `commanded`·`acknowledged`·`commanded_unconfirmed`·`unknown`과 시계 `adapter`·`device`·`engine`, 늦은 `wait`, 판정 불가의 이유 여섯, `not_evaluated`(`earlier_error`), `skipped` 둘, `aborted`, `no_verdict`, `[null,ns]` 근거, `done`이 아닌 `safe` 셋, `commanded` `null`과 채널 둘, 끝 상태 `commanded`, 최대가 아닌 규칙의 거부 항목(`negative`와 `incomparable`을 한 동작 줄에). 각 줄은 홀로 선다(기록이 아니다). `n`은 자리(0부터), 다이제스트는 한 자리를 64번 되풀이한 가짜다.

**알아듣지 못한 응답의 원문** `fixtures/s1/runs/peer_faults_results.lines`. 첫 줄 `hbs-lines 1 raw result`, 그다음 두 줄: `peer_faults`의 테스트 8과 9에서 재생 상대가 보내는 `result` 멤버의 JSON 글 그대로. 기록은 각각을 `not_understood` 자세한 것의 `text`로 가진다. Rust 글자로 쓰지 않고 데이터로 두었다: 전송 필드 이름은 `hbs_wire`에만 있다(설계 11장 규칙 5, `wire-keys.txt`의 훑기).

**다이제스트** `fixtures/s1/digests/runs.txt`. 첫 줄 `hbs-digests 1`, 그다음 열 줄: `sha256:<소문자 16진수 64자>`, U+0020 둘, 저장소 뿌리에서의 경로. 꼴은 `tests.txt`와 같다(`hbs_script.md` 12.1절). 경로는 해시한 글을 담은 `fixtures/s1/runs/digest_texts/`의 파일이다: `registry.txt`(레지스트리 다이제스트), `run_<id>.txt`(실행 입력 다이제스트) 아홉.

**해시한 글** `fixtures/s1/runs/digest_texts/`. 계획 3.11절의 글 그대로다.

- `registry.txt`: `type supply@1 <supply.type.toml의 다이제스트>` LF.
- `run_<id>.txt`: `test <시험 파일>`, `dut <DUT 프로필>`, `sim <모델>`, `registry <레지스트리 다이제스트>`, 줄마다 LF. 다이제스트는 `tests.txt`, `duts.txt`, `types.txt`의 값이다. `sim_lost`는 `pass`와 입력이 같아 글과 다이제스트가 같다.

### 11.2 코드 (`hbs_record::fixtures`)

cargo 기능 `fixtures` 뒤에 있다. 손으로 만든 값만 돌려준다. `fold`, `exit_code`, 코덱을 부르지 않고, 들여온 기준 기록을 읽지 않는다.

| 이름 | 돌려주는 것 |
|---|---|
| `TEXT_RUN_<ID>` | 기준 기록의 글 아홉(`include_str!`) |
| `TEXT_VARIANTS`, `TEXT_DIGESTS_RUNS`, `TEXT_RAW_RESULTS` | `variants.lines`, `runs.txt`, `peer_faults_results.lines`의 글 |
| `events_<id>() -> Vec<Event>` | 기준 기록의 타입 있는 모양, 줄마다 |
| `line_variants() -> Vec<Event>` | `variants.lines`의 타입 있는 모양, 줄마다 |
| `events_truncated() -> Vec<Event>` | 꼬리 앞에서 끊긴 `pass`의 기록 |
| `result_<id>() -> RunResult`, `exit_<id>() -> ExitCode` | 그 기록의 fold와 종료 코드. `result_truncated()`, `exit_truncated()`(4)도 있다 |
| `registry_digest()`, `run_input_digest_<id>()` | `runs.txt`의 값 |

- 머리가 인용하는 파일 다이제스트는 주인의 fixture에서 온다: `hbs_script::fixtures::digest_<id>()`, `hbs_bench::fixtures::digest_dut_*()`와 `digest_sim_*()`, `hbs_catalog::fixtures::digest_supply_v1()`.
- 계획 1.4절의 프로세스 없는 사례의 `events_<id>()`와 `result_<id>()`는 이 계약에 없다(가벼운 절차, `decisions.md` 8절). 엔진의 구현 꾸러미가 자기 시험으로 쓴다.
- 빌더(`header`, `enter`, `leave`, `action_event`, `read_event`, `wait_event`, `verdict_event`, `test_result`, `run_result` 등, S2-C1 행 c)는 계약 29c의 멤버를 "선언 없음"(빈 목록, 빈 선택, `None`, 거짓)으로 채운다. `Option`이 된 `Enter::title`과 `WaitEvent::late`는 인자 그대로이고 빌더가 `Some`으로 싼다. 줄의 값이 `LineValue`가 된 자리(`action_event`의 `args`와 `below_min`, `read_value`의 `value`)도 인자는 전처럼 `Value`와 `LimitNote`이고 빌더가 `Known`으로 싼다(17절). 1단계 fixture의 사건과 결과에서도 그 멤버는 모두 "선언 없음"이고 값은 모두 `Known`이다.
- 계약 29c의 기준 기록과 fixture(`fixtures/s2/runs/`, `events_<id>()`, `line_variants_b()`, 부록 C 3.3.6)는 S2-C3의 행 j1이 썼다: 파일, 줄 수, 머리, 이름은 16.5절이다. 1단계 시나리오를 2단계로 다시 낸 기록 `a_<id>`와 `fixtures/s2/digests/runs.txt`는 행 j3이 썼다(16.6절).

## 12. 구현 꾸러미가 닫은 것

구현 꾸러미 S1-9가 ACC-1.10의 기록 부분을 닫았다. 시험은 통합 시험 대상 하나(`tests/hbs_record.rs`)의 모듈이다. 통합 시험은 fixture를 쓰므로 cargo 기능 `fixtures`를 켜고 돈다.

- 시나리오마다 `fold(&events_<id>()) == Ok(result_<id>())`와 `exit_code(&result_<id>()) == exit_<id>()`(`tests/fold/`, `tests/exit/`).
- 끊긴 기록은 미완이고 4로 접힌다(꼬리 앞의 모든 자르기). 원천이 섞인 기록은 `MixedSource`다. 6.1절의 오류마다 사례 하나, 그리고 한 줄 안의 검사 차례(`tests/fold/`).
- 6.3절의 판정 규칙과 6.2절의 결과는 손으로 지은 작은 기록으로 하나씩 본다(`tests/verdicts/`). `fold`의 속성은 `tests/properties/`가 `failure_persistence: None`으로 본다.
- 철자 표는 `tests/spelling/`, 데이터 파일의 바이트와 다이제스트는 `tests/files/`, 결과 fixture가 기록에서 옮기는 부분은 `tests/results/`, 사건의 단계가 시험 파일의 맞는 줄을 가리킨다는 것은 `tests/steps/`가 본다(13절).
- `src/fixtures/`, `fixtures/`, 이 문서는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

계약 29c의 행(S2-C2 행 d3)이 더한 시험: 넓힌 철자 표 전체와 새 표, `StreamRef`의 글(`tests/spelling/`), 6.4절의 꼴마다 `NotInThisStage`와 그 차례, 머리의 새 멤버가 결과를 바꾸지 않음(`tests/later_forms/`. S2-N11이 골격의 시험을 본문의 시험 `tests/part_b/`로 바꿨다, 아래). `hbs_wire`의 `tests/widened/`와 `tests/lines/`의 경로 시험이 4.1절, 4.2절 끝의 쓰기 거절, 4.3절의 새 철자를 보았다(S2-N12가 쓰기 거절의 시험을 그 멤버를 쓰고 읽는 본문의 시험으로 바꿨다, `hbs_wire.md` 22.2절).

S2-C3의 29c 단위가 더한 시험(17절): `tests/line_values/`(`From`과 `known`, `LineLimitNote`가 멤버를 그대로 옮김, `RunSelection::is_empty`, 값이 `UnknownUnit`인 줄과 선택과 이미지 해시가 든 머리가 결과를 바꾸지 않음). `hbs_wire`의 `tests/line_values/`가 그 멤버와 값의 쓰기 거절과 읽기의 모르는 멤버를, `tests/bundle_b/`가 `as`의 일곱 철자를 보았다(그때의 판. S2-N12가 `unit`을 더해 여덟이고 쓰기 거절의 시험을 본문의 시험으로 바꿨다, `hbs_wire.md` 22.2절).

구현 꾸러미 S2-N11이 기록 부분 B의 fold(6.4절, 6.5절), 범위 깊이의 상한(6.1절의 `TooDeep`), 건너뜀 규칙의 종료 코드(7절의 4행)를 구현하고 `FoldError::NotInThisStage`를 없앴다(부록 C 3.3.6의 기록 부분). 계약이 정하지 않아 고른 읽기는 14절의 41~53이다. 더한 시험과 바꾼 시험:

- `tests/stage_two_runs/`: 일곱 기준 기록마다 `fold(&events_<id>()) == Ok(result_<id>())`와 그 종료 코드(`every_stage_two_record_folds_to_its_result_and_exit`), 꼬리 앞의 모든 자르기가 미완이고 4이며 그때 열린 테스트는 오류라는 것(`every_cut_of_every_stage_two_record_is_incomplete_and_4`). `demo_fan_limit`은 `tests/stage_two_records/`가 본다.
- `tests/part_b/`(골격의 시험 `tests/later_forms/`를 대신한다): 규칙 1~7마다 표 사례(범위의 겹침과 가장 무거운 자식, 같은 무게에서 앞 줄, 미평가·건너뜀·판정 없음의 차례, 무게 없는 줄, 새 모드의 무게, 새 읽기 원인의 교환, 흐름, `done`이 아닌 구독과 표시, 엔진의 해제, 파일 범위, 준비와 정리 안의 범위, 첨부, 끝나지 않은 범위, 모두 건너뛴 실행), 자리가 없는 줄의 `Misplaced` 사례와 어디든 서는 줄, 깊이의 상한(64겹은 받고 65겹째가 `TooDeep`, 파일 범위에서도, 자리를 먼저 본다), `a_peer_faults`의 해제, 머리의 새 멤버. `tests/part_b/properties.rs`: 겹친 범위의 본문이 평평한 모형(부분 나무 전체의 후보)대로 접힌다는 것, 그리고 부분 B의 아무 줄이나 panic 없이 같은 답으로 접히고 오류는 처음부터 본 첫 문제라는 것.
- `tests/record_answers/`: 신원 읽기와 거부된 읽기의 골격 시험을 본문의 시험(`the_identity_read_and_a_refused_read_fold_as_reads_of_their_test`)으로 바꿨다.
- 넘김: 6.3절의 규칙 5(시험 둘의 기대)와 7절의 4행(시험 하나의 `Skipped` 행 둘의 기대). 1단계 `tests/properties/`의 `check_error`에서 없앤 갈래의 줄은 기대가 아니라 컴파일이 요구한 맞춤이다.
- 변이 열여섯을 넣어 저마다 하나 이상의 시험이 잡는 것을 보고 되돌렸다: 같은 무게에서 줄의 차례를 버림, 미평가보다 건너뜀을 먼저, 준비 안 범위의 판정이 테스트에 감, 깊이 상한을 하나 어긋냄, 종료 코드의 건너뜀 규칙을 버림, 해제를 교환으로, 그룹 파일의 줄을 부르는 파일과 견줌, `done`이 아닌 첨부를 넣음, `leave`의 종류를 보지 않음, 건너뜀 흐름이 아무것도 주지 않음, 자식을 떠날 때의 자리로 견줌, 겹친 줄을 `checks`에서 뺌, 끝나지 않은 범위를 오류로 두지 않음, 한 파일의 뒤 범위 깃발을 합치지 않음, 무게 없는 자식의 미평가를 부모에 넘기지 않음, 범위 아래 마디의 줄을 그 범위에 둠.

다른 꾸러미가 이 계약의 fixture로 닫는 것: `hbs_wire`(S1-12, 병합됨)는 기준 기록의 모든 줄과 `variants.lines`의 줄이 복호되어 같은 바이트로 다시 쓰이고 `events_<id>()`·`line_variants()`의 줄과 같다는 것을 확인한다. `hbs_run_store`(S1-13)는 쓴 파일이 `mask_header` 뒤에 기준과 바이트로 같다는 것을, 엔진(S1-11)은 내보낸 줄이 머리와 꼬리를 뺀 `events_<id>()`와 같다는 것을 확인한다. 계산한 레지스트리·실행 입력 다이제스트가 `runs.txt`와 같다는 것은 `hbs_cli`(S1-15)의 시나리오 시험이 본다(`hbs_files.md` 11절).

## 13. 만든 방법

- 기준 기록은 계획 1.3절의 시간표, 3.10절의 꼴, 2.3절의 판정 표에서 줄마다 손으로 썼다. 타입 있는 사건 fixture도 같은 근거에서 따로 썼다. 두 모양은 `hbs_wire`의 시험이 견준다.
- 파일 다이제스트와 해시한 글의 다이제스트는 `sha256sum fixtures/s1/runs/digest_texts/*.txt fixtures/s1/types/supply.type.toml fixtures/s1/project/tests/*.hbt fixtures/s1/project/duts/*`의 값이고, `runs.txt`와 다른 다이제스트 파일의 값과 같다. 같은 값을 `Get-FileHash -Algorithm SHA256`로도 얻는다. 계약 단위는 타입 파일을 그때의 자리 `packs/std/types/supply.type.toml`에서 해시했다. 전환 꾸러미 S2-CX가 그 자리에 2단계 파일을 옮기고 1단계 바이트를 얼린 사본 `fixtures/s1/types/supply.type.toml`로 남겼으므로(`hbs_catalog.md` 12.1절), 옛 경로를 지금 해시하면 2단계 바이트의 값(`std.txt`)이 나온다.
- 기준 기록은 쓴 뒤 독립된 점검 스크립트로 보았다: 줄마다 JSON이고 공백이 없다, 키 순서가 4.2절의 표다, `n`이 0부터 빈틈없다, 시각과 `clock`이 함께 다닌다, 다이제스트가 다이제스트 파일의 값이다, 단계 참조가 시험 파일에서 맞는 종류의 줄을 가리키고 경로가 그 자리와 맞다.
- 크레이트의 시험이 손의 모양들을 서로 견준다: 줄 수와 사건 수, 기록이 인용하는 다이제스트가 정확히 그 입력의 것, 타입 있는 머리의 다이제스트, 해시한 글이 다른 단위의 다이제스트로 지은 3.11절의 글, 사건의 단계가 계약 15의 `script_<id>()`에서 맞는 줄을 가리킨다는 것(계획 fixture는 `hbs_plan`의 시험이 같은 스크립트에 견준다), 결과 fixture가 기록에서 옮기는 부분(테스트, 판정 줄, 끝 상태, 고장, 거부, 꼬리)과 `checks`의 수.

## 14. 계획의 글자보다 더 정한 것

판정 39에 따라 시작하지 않은 반복·step·그룹의 검사는 계획 위치를 보존한 미평가 한 줄로 남긴다. 들어감·나감이나 회차를 만들지 않는다. 정상 응답으로 확인한 준비 실패는 `unrun`에 계획 위치와 원인을 두고, 본문 실패·watch 위반은 동결된 2단계 바이트대로 `step`에 계획 위치를 둔다. 두 꼴의 소속은 6.5절의 규칙 8을 따른다.

S1-9와 이웃 계약(18, 21)이 이 문서만 읽고 구현하므로 계약 단위가 1~19를 정했다(주도 세션이 확인했다, 꾸러미 S1-C 결정 9절 53). 20~22는 S1-9가 구현하며 고른 읽기이고 주도 세션이 받아들였다(결정 12절, S1-9의 1과 2). 23부터는 2단계의 행이 정했다: 계약 29c의 행(꾸러미 S2-C2 행 d3과 e2, 23~34), S2-C3의 29c 단위(35~40), 구현 꾸러미 S2-N11(41~53). 23~28과 33~38은 주도 세션이 확인했다(꾸러미 S2-C 결정 57절. 그 근거는 S2-C2의 수용, 결정 23~25절, 그리고 29c 단위의 수용, 결정 31절이다). 29(결정 31절의 9, 35절의 7), 30(S2-N11), 39(결정 31절의 10), 40(결정 24절의 9, 31절의 12), 41~53(결정 41절의 1)은 근거 칸의 결정이 닫았다. 31과 32는 그때의 판이고 35와 36이 대신한다.

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `FoldError::Misplaced { n }`를 더했다(6.1절) | 계획의 `FoldError`에 없다. 자리 없는 줄을 결과로 접지 않으려면 오류가 필요하다 |
| 2 | 판정 줄의 `verdict`는 그것을 정한 표본 바로 뒤에 온다 | 계획 2.3절: 순간마다 줄 순서로 읽는다 |
| 3 | 읽기가 끝나지 않은 창 밖 `expect`는 판정 줄 `error`(표본 0)를 받는다(`peer_faults` 8, 9) | 설계 6.7절: 부모는 자식 가운데 가장 무거운 것(오류 포함). 계획 2.3절의 표에 그 행이 없다 |
| 4 | 포트를 잃으면 판정 줄도 `not_evaluated`도 쓰지 않는다(`sim_lost`) | 계획 2.3절의 줄 목록과 OD-31 |
| 5 | 답이 오지 않은 교환의 `t` 끝은 결과를 안 순간이다 | 계획 3.10절: `t`는 요청을 썼을 때 있다 |
| 6 | 포트를 잃은 기록의 자세한 것은 실제로 일어난 끝 이유이고, 그 낱말은 5.4절의 목록 하나다(`hbs_rpc::EndReason`의 갈래마다 하나와 호스트의 넷). 알아듣지 못한 응답의 `text`는 받은 `result`나 `error` 멤버의 원문 그대로다. 계약 21의 문서가 같은 낱말을 쓴다. `sim_lost`의 상대는 요청을 받은 뒤 끝나므로 그 기록의 자세한 것은 `stdout_closed`다 | 계약 21의 표: "the end reason", "what was not understood and the raw text". 패키지 검토 B-F1, B-F7의 결정 |
| 7 | `peer_faults`의 응답 원문(`peer_faults_results.lines`)과 `detail` 글(`port closed`, `channel 1 is locked`, `no answer from the device`, `read failed`). 계약 18의 대화록은 같은 원문과 글을 쓴다 | 계획: 계약 18과 19의 저자가 정한다 |
| 8 | 거부된 동작의 `ActionEvent::detail`은 `None`이고, `effect_refused`의 줄 `detail`은 `EffectRefused::effect`에서 쓴다(4.6절) | 계획: "`effect_refused` names the effect class in `detail.kind`" |
| 9 | `values`는 `done`일 때만 있다. `safe`의 `channels`는 언제나 있고 응답이 없으면 `[]`다 | 계획 3.10절: `values?`, `channels`에는 `?`가 없다 |
| 10 | `Int`, `Bool`, `Text` 값은 1단계 기록에 철자가 없다(4.5절) | 계획 3.10절은 양과 낱말만 적었다 |
| 11 | 판정의 무게가 같으면 기록에서 먼저 온 줄, 아무것도 없으면 `NoVerdict`(flow를 읽지 않는다)(6.3절) | 계획 3.7절: "`verdict` is `NoVerdict` when the test ran to its end with `checks == 0`" |
| 12 | `TestResult::lines`는 `setup`·본문·`teardown`의 판정 줄 전부다 | 계획은 `lines`의 범위를 말하지 않았다 |
| 13 | `variants.lines`의 줄 번호는 자리, 다이제스트는 가짜, 한 줄이 판정 `no_verdict`를 가진다(타입이 담을 수 있는 철자를 모두 손으로 고정한다) | 계획 5장: 시나리오에 없는 모든 철자 |
| 14 | `runs.txt`는 해시한 글을 같은 폴더의 파일로 두고 그 다이제스트를 적는다(`digest_texts/`) | 계획 1.2절: "each with the exact text that was hashed". 다이제스트 파일의 줄 꼴은 `tests.txt`와 같다(주도 세션의 지시) |
| 15 | `result_truncated()`, `exit_truncated()`를 더했다 | 계획: `events_truncated()`의 기대 종료 4 |
| 16 | 사건 fixture의 단계가 계획 fixture의 노드를 가리킨다는 직접 시험은 두 크레이트가 서로 의존하지 않아 여기 둘 수 없다. 두 fixture를 같은 스크립트 fixture에 견주는 시험을 양쪽에 두었다. 직접 시험은 `hbs_engine`의 시험이 둔다 | 계획 5장 규칙 8 |
| 17 | 실행 중 한계 거부의 항목은 값이 어긴 규칙(`rule`: `above_max`, `negative`, `incomparable`)을 먼저 적고 그 규칙에 맞는 멤버만 가진다(4.1절). 음의 값과 견줄 수 없는 값은 어기지 않은 한계의 이름과 최대를 들지 않는다. 타입은 `LimitRefusal`이고 `RefusalError::LimitRefused`가 그 목록을 담는다. 최대를 넘은 값의 철자가 `exceeded`가 아닌 것은 그 이름이 `wire-fields.txt`에 있어 순수 크레이트의 철자가 될 수 없어서다(계획 3.9절). 그 대신 `below_min`과 짝인 `above_max`다 | 설계 7장: "최대값 초과와 음의 값은 거부한다 ... 한계와 그 출처를 이름으로 든다". 계획 계약 19의 `LimitRefused(Vec<LimitNote>)`. 패키지 검토 A-F2의 결정 |
| 18 | `samples`는 그 줄이 판정에 쓴 표본의 수다. 미평가 줄은 0이다(5.2절) | 계획 2.3절의 표. 패키지 검토의 계약 문제 A의 2에 대한 결정 |
| 19 | 끝 안전화의 확인 읽기 중에 포트를 잃으면 그 역할의 채널은 끝 상태표를 따른다(5.1절) | 계획 2.3절의 끝 상태표와 포트 잃음 규칙. 계약 문제 A의 4에 대한 결정 |
| 20 | 한 줄에 문제가 둘 이상일 때의 검사 차례(6.1절): 첫 줄은 머리인지와 판을 먼저, 그다음 번호, 원천, 꼬리 뒤, 자리 | 6.1절: "처음부터 보아 첫 문제". S1-9 보고의 설계 결정 1 |
| 21 | 테스트의 줄로 받는 단계는 1단계의 경로뿐이다: `in`이 열린 테스트의 것과 같고, 경로가 그 테스트의 경로이거나 그 뒤에 `setup` 하나나 `teardown` 하나가 붙은 것. 그 밖은 `Misplaced`다(6.1절) | 4.1절이 1단계의 경로 마디를 넷으로 닫았다. S1-9 보고의 설계 결정 2 |
| 22 | 6.3절의 규칙 2~4는 각자 판정 후보를 주고 가장 무거운 것이 판정이며, 무게가 같으면 기록에서 먼저 온 것이다. 그래서 본문의 `aborted`는 준비 실패나 포트 잃음의 `Error`보다 무겁다 | 설계 6.7절: 부모는 자식 가운데 가장 무거운 것. S1-9 보고의 설계 결정 3 |
| 23 | 팩 항목의 `state`는 `String`이고 레지스트리가 준 상태의 철자(계약 26) 그대로다. 이 크레이트는 그 표를 닫지 않는다 | 계획 계약 26: 제품 자리의 검증되지 않은 팩의 상태 이름은 그 계약의 작성자가 정한다(OD-46). `ux.md` 3절의 그 낱말은 `제품 자리(미검증)`이다(꾸러미 S2-C 결정 23절의 12). 3단계가 허용 상태를 더한다. 기록 줄이 싣는 그 철자는 묶음 B 동결 때 있는 그대로 얼었고 계약 26은 철자를 더하기만 한다(꾸러미 S2-C 결정 57절의 3, `hbs_wire.md` 14.1절의 "빌린 철자"). 기록이 다른 계약의 고정 철자를 글로 지니는 것은 `RefusedDiagnostic::kind`와 같다. S2-C2 행 d3 |
| 24 | 읽지 않은 팩 자리는 `PackItem::NotRead { place }`이고 줄에서 {`place`, `state`: `not_read`}다. `PackPlace`는 `product user project`다 | 계획 OD-8, OD-62: "a place that was not read is one entry that says so". 모양은 정하지 않았다. 자리의 이름은 설계 4장 |
| 25 | `units`의 항목은 선언한 팩을 함께 지닌다(`PackUnit { pack, unit }`, 줄의 `pack`) | 계획: "(symbol, dimension name, factor)". `UnitTable::with_units`가 팩마다의 선언을 받고, 팩 차원의 단위는 그 팩이 선언해야 받는다. 팩 이름 없이는 머리에서 그 표를 다시 지을 때 팩을 짐작해야 한다 |
| 26 | `packs`, `units`는 `flags` 뒤에 붙는다. 2단계 실행의 머리에는 사용자 자리의 항목 하나로 `packs`가 언제나 있다 | 계획 OD-8: "optional members appended to the header" |
| 27 | 새 입력 종류의 철자: `import`, `procedure`, `listed_dut`. 실행 프로필의 사슬 파일은 모두 `dut`(잎이 먼저) | 계획 OD-8, OD-69(행 d3: 입력 종류), OD-47 |
| 28 | `StreamRef`의 글은 `s`와 부호, 앞자리 0이 없는 십진수(`u32`)다. `s0`도 글이다 | 부록 C 3.3.3: "text `s<n>`". `ScopeSeg`의 수와 같은 규칙 |
| 29 | (S2-N11까지) fold는 계약 29c의 꼴인 줄을 꼬리 뒤 다음, 자리 앞에서 `NotInThisStage { n }`로 거절했다. S2-N11이 그 골격을 없앴다(41~53행). `TooDeep`은 자리를 본 다음이다(44행). `MAX_SCOPE_DEPTH`는 64다. 그 값이 가장 깊은 계획보다 얕지 않은 까닭은 38행의 셈 하나다: 반복의 한도가 펼친 계획의 반복을 호출을 지나 세므로 가장 깊은 테스트는 18겹이다. 꾸러미 S2-C3의 수정 회차가 이 행의 앞 이유("`hbs_script::MAX_DEPTH` 16의 네 배")를 뺐다: 38행과 다른 양을 견주었다(검토의 F20) | 부록 C 3.3.3: "S for the new lines". 계획 계약 29: 깊이의 상수와 그 변형. 값과 이유는 작성자의 몫(RS-5). 계약 26의 `MAX_CALL_DEPTH`가 정해지면 이 값이 그보다 얕지 않은지 행 f와 S2-N11이 본다 |
| 30 | (S2-N11까지) 6.5절 규칙 6(모두 건너뛴 실행은 3)은 `exit_code`에 넣지 않았다. S2-N11이 넣었다(51행) | 부록 C 3.3.6은 계약 단위가 건너뜀 행을 진짜로 넣으라 했다. 1단계 시험이 `Skipped` 테스트 하나의 결과를 0으로 박아 두었고 W-1은 그 기대를 바꾸지 못하게 한다. 주도 세션이 그 기대를 S2-N11의 넘김으로 정했다(꾸러미 S2-C 결정 23절의 11) |
| 31 | 경로 값과 역할 값에는 기록 철자가 없다. S2-C3이 바꿨다: 35행 | OD-6의 `as` 목록은 `text int bool bytes address`뿐이다. `s2_flash`의 `load`는 이미지 인자(경로 값)를 가진다 |
| 32 | 머리의 선택(OD-66 (a): "the header carries the selection as written")과 이미지 해시(설계 7장)의 멤버를 더하지 않았다. S2-C3이 더했다: 36행 | 계획의 행 표는 그 멤버를 어느 행에도 주지 않았다(OD-66은 행 h1, i1, i3, j1). 이 행의 몫은 팩 목록과 단위 선언과 입력 종류다 |
| 33 | `wait`의 `until`(`met`)과 `release`(`engine`)는 라벨 타입이 아니라 참거짓 필드다(`until_met`, `engine_release`) | 부록 C 3.3.3의 표면 그대로. 3.3.1의 철자 표 목록에 든 `WaitUntil`은 이 한 낱말짜리 멤버다 |
| 34 | `enter`의 `iter.index`는 1부터 센다. `let` 줄의 `reading`은 `<role>.<reading>`이고 `name`에는 `$`가 없다(4.2절) | 부록 C 3.3.1은 `iter`? {`index`, `count`?, `vars`}와 `let`의 멤버 `reading`만 적었다. 1부터 세는 것은 `IterInfo::index`의 문서 주석과 설계 6.8절의 회차(`37/1000`)다. `LetEvent`는 `role`과 `reading`을 따로 가지므로 한 멤버에 싣는 철자는 `read`, `subscribe`, `resource`의 `reading`과 같게 했다. 꾸러미 S2-C2 검토 F16 |
| 35 | `as`의 철자에 `path`(`Value::Path`, 이미지 값도)와 `role`(`Value::Role`)을 더했다. 글은 경로를 쓴 그대로, 역할 이름이다. 이미지 값의 철자는 따로 없다(4.5절) | S2-C 결정 23절의 5: "S2-C3 adds them to the `as` list (contract 29) before row j1 writes `s2_flash`". 철자 이름과 이미지가 경로 철자를 쓰는 것은 이 단위가 정했다: `Value`에 이미지 갈래가 없고(`ValueType::Image`의 값은 `Value::Path`, `hbs_schema.md`) 값은 자기 타입을 지니지 않는다. `ValueKind`(`hbs_wire`)가 한 표이므로 묶음 A, B의 `as`에도 같은 두 철자가 선다 |
| 36 | 머리의 `selection` {`tests`, `tags`}(둘 다 비면 없다)과 `images` [{`name`, `in`}](해시를 낸 이미지만). `flags`, `packs`, `units` 뒤, 그 차례다. 타입은 `RunSelection`(빈 것이 "선택 없음")과 `ImageRef`다(4.2절) | S2-C 결정 23절의 6: "the selection as written (OD-66 (a)) and the image hashes (design 7) go into the record header; S2-C3 adds them (row i3 with the run input)", "the header's image hashes name the images". 꼴과 멤버 이름은 이 단위가 정했다: 선택은 `hbs_plan::Selection`과 같은 두 목록(기록은 계획에 의존하지 않으므로 같은 모양의 제 타입), 이미지는 다른 다이제스트 멤버처럼 `in`. 어느 이미지가 드는지와 그 차례는 머리를 채우는 계약 50(행 i3)의 몫이고 그 계약이 정했다(4.2절의 `header`, 꾸러미 S2-C 결정 34절 머리) |
| 37 | 기록 줄의 값 자리는 `LineValue`, 양만 서는 자리는 `LineQuantity`, 한계 항목은 `LineLimitNote`다. 갈래는 `Known`과 `UnknownUnit { value: Decimal, symbol: String }` 둘이다. 수는 표준 글로 읽은 `Decimal`이고 기호만 글이다. `UnknownUnit`을 쓸 때 쓰는 표가 그 기호를 가지면 `Unencodable`이다(4.5절) | 계획 2절의 18, 계약 29: "a symbol the header does not declare decodes to a value that keeps its text, never a line error and never a guess". S2-C 결정 23절의 3: 그 타입은 `hbs_record`의 것이다. 값만이 아니라 한계 항목의 양에도 둔 것은 팩 한계 종류(`demo_fan_limit`의 `exceeded`)가 팩 단위의 양을 지니기 때문이다: 한 자리라도 빠지면 그 자리에서 줄 오류가 된다. 수까지 글로 두지 않은 것은 표준 글이 아닌 수가 다른 바이트로 다시 쓰이기 때문이다(4.1절) |
| 38 | `MAX_SCOPE_DEPTH`(64)와 가장 깊은 계획: 계약 25의 계획은 테스트 하나, `step` 하나(`step` 안의 `step`은 글로도 그룹 호출로도 `step-in-step`), 호출 `hbs_catalog::MAX_CALL_DEPTH`(8)겹, 반복 `hbs_plan::MAX_LOOP_DEPTH`(8)겹을 겹칠 수 있고, 반복은 회차마다 범위 하나다. `MAX_LOOP_DEPTH`가 펼친 계획의 반복을 호출을 지나 세면 가장 깊은 테스트는 1 + 1 + 8 + 8 = 18겹이고 64보다 얕다. 파일 준비는 `step`과 반복을 직접 받지 않으므로(`hbs_script.md` 19.1절) 더 얕다. 파일마다 따로 세면(테스트 파일과 그룹 파일 여덟이 각자 여덟 겹) 1 + 1 + 8 + 9 × 8 = 82겹이고 64보다 깊다. 그래서 64는 앞의 읽기에서만 서고, 계약 25가 그 읽기를 정했다: `MAX_LOOP_DEPTH`는 펼친 계획의 깊이를 호출 너머까지 센다(`hbs_plan.md` 4.10절의 12, 꾸러미 S2-C 결정 31절의 9, 35절이 받아들인 S2-N9a의 시험) | S2-C 결정 23절의 넘김("d3 7")과 24절의 10. 꾸러미 S2-C2 검토의 셈(15 + 8 × 15)은 `step` 안의 `step`과 반복의 한도가 정해지기 전의 것이다. 행 f의 컴파일 때 단언(`MAX_SCOPE_DEPTH >= MAX_CALL_DEPTH`)은 다른 양을 견준다. S2-N14가 `MAX_SCOPE_DEPTH >= 2 + MAX_CALL_DEPTH + MAX_LOOP_DEPTH`를 단언한다(결정 35절의 7) |
| 39 | 단위 기호의 값(`Value::Unit`)의 기록 철자는 `as: "unit"`이고 값의 글은 그 단위의 기호다(4.5절). 쓰고 읽는 본문은 S2-N12다 | S2-C3의 29c 단위는 철자를 두지 않고 주도 세션에 요청했다: 지시가 `path`와 `role`만 더하게 했다. `Value::Unit`은 읽기 인자 `unit`의 값(계약 24, 행 h1의 `Value::Unit`)이라 `read` 줄의 `args`에 설 수 있다. 꾸러미 S2-C 결정 31절의 10이 답했고 S2-N11이 이 행을 맞췄다(결정 36절) |
| 40 | 머리 단위 선언의 문제는 머리 자신(쓴 그대로의 `units`와 `unit_table`의 문제 목록)과 그 기호를 쓰는 값(`UnknownUnit`)에서 보인다. 저장소는 그 목록을 따로 돌려주지 않는다(4.5절) | S2-C 결정 24절의 9: "where `with_units` problems of a record's header go (store, `read_run`): the S2-C3 29c unit decides it with the text-carrying value". 목록은 머리의 순수한 함수이고 `read_run`은 머리를 돌려주므로, 저장소의 둘째 사본은 같은 것의 두 출처가 된다 |
| 41 | 줄의 자리(6.5절의 규칙 7): 범위를 여는 `enter`의 단계 경로가 그 범위의 경로다. `step`, `call`, 회차, 파일 범위는 정확히 자기 경로의 줄을, 테스트는 자기 경로와 그 뒤에 `setup`이나 `teardown` 하나가 붙은 경로의 줄을 받는다. 가장 안쪽의 앞부분 범위가 받지 못하는 줄(남은 마디가 있다)은 바깥 범위로 가지 않고 `Misplaced`다. 범위 안의 줄은 그 `enter`의 파일(`in`)에 있다. `call` 안의 줄만은 그룹의 파일에 있고 기록이 그 다이제스트를 이름 짓지 않으므로 견주지 않는다 | 부록 C 3.3.4의 7: "a line belongs to the innermost open scope whose path is a prefix of its path". `hbs_plan.md` 3.2절: "`call`이 펼친 그룹의 줄: `call` 줄의 경로. `input`과 `line`은 그룹 파일의 것이다"(`demo_fan`의 `060ece…` 줄). 1단계 6.1절의 `in` 조건(14절의 21)을 그룹이 아닌 범위에 지킨다 |
| 42 | 범위가 열리는 자리: 테스트와 파일 범위는 열린 범위가 없을 때만 열린다(파일 범위 안의 테스트, 테스트 안의 파일 범위는 `Misplaced`). `step`, `call`, 회차는 가장 안쪽의 열린 범위 안에서만 열리고, 그 경로는 그 범위의 경로 뒤에 자기 마디 하나(테스트 바로 아래에서는 `setup`이나 `teardown` 뒤에 하나)가 붙은 것이며 마디의 종류가 범위의 종류다(`step:<k>`, `call:<line>`, `iter:<i>`). 그 `enter`도 41행의 파일 규칙을 따른다. 테스트와 파일 범위를 여는 줄의 경로는 보지 않는다. 결과가 지닐 수 없는 멤버를 든 `enter`(제목이 없거나 회차가 있는 테스트, 제목이나 회차가 있는 파일 범위)는 `Misplaced`다: 그 멤버를 결과에서 소리 없이 빠뜨리지 않는다 | `hbs_plan.md` 3.2절: "범위를 여는 노드의 단계 참조는 그것이 여는 범위의 경로를 가진다", 회차는 "그 줄의 경로 바로 뒤에 `iter:<i>`". 1단계 fold는 테스트의 경로를 보지 않았다(W-1). `TestResult::title`은 글이고 회차가 없으며 `FileResult`에는 제목도 회차도 없다(4.2절: 제목은 테스트, 제목 있는 `step`, `call`에, `iter`는 회차에만). `FoldError`는 닫힌 열거라(C-5) 꼴의 오류를 따로 두지 않았다 |
| 43 | `leave`는 가장 안쪽의 열린 범위를 그 `enter`의 단계와 종류로 이름 짓는다. 다른 범위의 `leave`(안쪽 범위가 열려 있는데 온 바깥 범위의 것 포함)와, 이유가 흐름과 맞지 않는 `leave`(이유 없는 `skipped`, `skipped`가 아닌데 이유가 있는 것)는 `Misplaced`다 | 6.1절: "단계가 다른 `leave`". 16.5절의 읽기 6: 열린 범위가 여럿이면 안쪽부터 `leave`. 4.2절: "`reason`은 `skipped`에만 있고". `Verdict::Skipped`는 이유를 지니므로 이유 없는 건너뜀을 접을 수 없다 |
| 44 | 한 `enter`가 자리와 깊이를 다 어기면 `Misplaced`다: 자리를 먼저 본다. 깊이는 열린 범위의 수이고 테스트나 파일 범위가 한 겹이다(파일 준비 안의 `call`도 겹을 센다) | 6.1절은 자리와 깊이의 차례를 말하지 않았다. 부록 C 3.3.3의 "a test counts one". 파일 범위는 테스트 자리의 바깥 범위이고 `call`을 받는다(`hbs_script.md` 19.1절) |
| 45 | 후보의 차례: 무게가 같으면 그 후보를 준 줄이 기록에서 먼저 온 것이 이긴다. 자식 범위의 후보는 그 줄의 자리를 지니고 부모에 간다(자식이 떠난 때가 아니다). 그래서 자식의 줄 뒤, 자식이 떠나기 전에 온 부모의 줄(테스트의 `watch`)과 무게가 같으면 자식의 줄이 이긴다. 무게 있는 후보가 없으면 그 범위의 줄과 자식(어느 깊이든)의 첫 미평가, 그다음 첫 건너뜀(흐름 `skipped`의 `leave` 포함), 그다음 판정 없음이다 | 6.3절의 규칙 5: "무게가 같으면 기록에서 먼저 온 것". 설계 6.7절: 부모는 자식 가운데 가장 무거운 것. 결정 39절의 7(C14)과 40절의 5. 자식의 판정을 떠날 때의 자리로 견주면 같은 기록의 판정이 범위의 겹침에 따라 달라진다 |
| 46 | 흐름: `port_lost`와 `file_setup_failed`는 어느 범위(테스트, `step`, `call`, 회차)에서나 `Error`이고, `skipped`는 `Skipped(이유)`다. 테스트는 `file_setup_failed`도 세운다. 기록이 그 안에서 끝난 범위(떠나지 않은 범위)는 테스트처럼 `Error`다. 파일 범위는 판정이 없어 흐름이 아무것도 정하지 않는다 | 6.3절의 규칙 4(테스트), 16.5절의 읽기 10(범위의 `leave` `port_lost`), 6.5절의 규칙 3("`leave`는 … 준다": 범위를 가리지 않는다). 떠나지 않은 범위는 계약이 말하지 않았다: 테스트의 규칙을 그대로 썼다 |
| 47 | 테스트의 `setup`이나 `teardown` 안의 `step`, `call`, 회차는 그 테스트의 범위 결과(`scopes`)에 들고 16.5절의 읽기 10대로 제 판정을 갖지만, 그 판정은 테스트로 가지 않는다: 그 안의 줄이 6.3절의 규칙 3대로 준비 실패(오류)나 정리 실패를 세우고, 그 판정 줄은 검사가 아니다 | 6.5절의 규칙 1: "그 안의 `step`, `iteration`, `call`은 겹쳐서 `ScopeResult`가 된다". OD-35: `setup`과 `teardown`의 판정 줄은 검사가 아니다. 범위의 판정이 테스트로 가면 준비 안의 통과가 테스트를 통과로 만든다 |
| 48 | 파일 범위의 결과(`FileResult`): 파일 범위(`file_setup`, `file_teardown`)는 그 `in`의 결과 하나로 모이고(처음 온 차례, 깃발은 합친다), 준비와 정리의 줄이 6.3절의 규칙 3대로 `setup_failed`(`done`이 아닌 교환, `pass`가 아닌 판정 줄)와 `cleanup_failed`를 세운다. 파일 범위의 판정 줄과 그 안의 `step`, `call`, 회차는 `FileResult`에 자리가 없어 결과에 남지 않는다(줄은 기록에 있다) | 6.5절: "`files`: 기록이 파일 범위를 가진 시험 파일마다 하나". 설계 6.7절: "파일 setup이 실패하면 그 파일의 테스트는 전부 오류". `FileResult`의 멤버는 깃발 넷뿐이다. 그 한계는 주도 세션에 요청했고(S2-N11 보고) 2단계의 한계로 남는다: 결과가 그것을 실을지는 3단계 결과 계약(`hbs_runs`, `hbs_view_results`)이 정한다(꾸러미 S2-C 결정 41절의 2) |
| 49 | 엔진의 해제(규칙 5): 해제하는 `action`과 단계 있는 `resource`는 자기 단계의 자리에 서고, 그 자리를 둔 테스트나 파일 범위의 것이다(안쪽 범위가 열려 있어도). 그 동작은 본문의 교환이 아니다: `done`이 아니면 정리 실패이고 오류가 아니다. 단계 없는 해제 `resource`는 열린 테스트나 파일 범위의 것이고, 열린 범위가 없으면 해제할 범위가 없으므로 `Misplaced`다. 파일 범위의 해제는 그 파일 `teardown` 범위 안(그 `leave` 앞)에 와야 접힌다. `teardown`이 없는 파일의 해제는 그 파일의 마지막 테스트 뒤, 열린 범위 밖에 온다: 동작 줄은 그 단계가 가리키는 파일 범위의 것이고 단계 없는 `resource`는 마지막으로 나간 파일 범위의 것이다(그런 파일 범위가 없으면 `Misplaced`) | `hbs_engine.md` 16.10절의 H2와 16.5절의 읽기 8("범위의 `leave` 앞"). 해제의 `resource`에는 단계가 없고(4.2절, `variants.lines`의 `n` 53) 해제의 동작 줄은 그 범위의 단계를 지닌다(H2): 기준 기록의 꼴이다. `teardown`이 없는 파일의 자리는 꾸러미 S2-C 결정 47절의 C1이다: 그런 파일에는 테스트 뒤에 열린 파일 범위가 없으므로 해제는 열린 범위 밖에 서고, 결정 41절의 3 (a)("파일 범위 안, 그 `leave` 바로 앞")를 이것으로 고쳤다. 구현 꾸러미 S2-N14 행 r1이 fold를 그 자리에 맞췄다(`tests/part_b/`의 `a_release_after_the_last_test_of_a_file_without_teardown_is_the_files`) |
| 50 | `attachments`에는 `done`으로 끝난 `attach`의 `path`만 든다 | 6.5절: "`attach`가 결과에 넣은 첨부 파일의 경로". `done`이 아닌 `attach`는 파일을 결과에 넣지 않았다(H3) |
| 51 | 종료 코드 7절의 4행: 판정이 `Skipped`가 아닌 테스트가 하나도 없으면 3이다(들어간 테스트가 없을 때를 포함한다). 1단계 시험 `no_test_is_3_and_the_weightless_words_are_0`의 `Skipped` 행 둘의 기대를 0에서 3으로 바꿨다 | 6.5절의 규칙 6, 꾸러미 S2-C 결정 23절의 11(넘김). 미평가 행은 그대로 0이다: 미평가는 돈 테스트의 판정이다 |
| 52 | 6.3절의 규칙 5(C14, 결정 40절의 5)의 넘김: `weightless_lines_give_no_verdict_and_no_check`(지금 이름 `weightless_lines_give_the_first_not_evaluated_verdict_and_no_check`, 6.3절)의 판정 기대(`no_verdict` → 첫 미평가 줄의 `not_evaluated`(`earlier_failure`))와 `a_well_formed_record_folds_by_the_rules_of_its_lines`의 판정 모형(후보가 없으면 본문의 첫 미평가, 첫 건너뜀, 판정 없음) | 6.3절의 "넘김"과 19.3절의 8. 결정 23절의 11과 같은 꼴 |
| 53 | 골격을 없앤 하류: `hbs_cli`의 `src/text.rs`에서 `FoldError::NotInThisStage`의 갈래 줄과, 그 글을 고정한 단위 시험 `the_fold_errors_of_contract_29c_name_their_line`의 그 사례. `hbs_cli.md` 8.4절의 그 행 | 꾸러미 S2-C 결정 34절의 12 |

## 15. 계약 29c의 넓힘 (S2-C2 행 d3)

- **표면.** 2절의 `// 29c` 표시. 새 타입: `PackPlace`, `PackItem`, `PackRef`, `PackUnit`, `IterInfo`, `VerdictNote`, `StreamRef`, `SubscribeEvent`, `MarkEvent`, `StreamItemLine`, `StreamEvent`, `LetEvent`, `ResourceOp`, `ResourceOutcome`, `ResourceEvent`, `ScopeResult`, `FileResult`, `MAX_SCOPE_DEPTH`. `EventBody`의 새 갈래 다섯. 넓힌 라벨: `InputKind` +3, `ScopeKind` +5, `Flow` +3, `ReadCause` +3, `Mode` +5. `FoldError` +2.
- **모양이 바뀐 것(W-3).** `Header`(+`packs`, `units`), `Enter`(`title`이 `Option`, +`iter`), `Leave`(+`reason`), `ActionEvent`(+`engine_release`), `ReadEvent`(+`args`), `WaitEvent`(`late`가 `Option`, +`until_met`), `VerdictEvent`(+`hold`, `through`, `notes`), `TestResult`(+`scopes`, `engine_released`, `file_setup_failed`), `RunResult`(+`files`, `attachments`), `FoldError`(+`TooDeep`, `NotInThisStage`), `InputKind`, `Flow`, `ReadCause`, `Mode`(새 변형, `#[non_exhaustive]`가 아니다). 이 행이 하류의 리터럴, 패턴, `match`를 "선언 없음"으로 맞췄다: `hbs_engine`(src의 줄 리터럴, `Effect`의 크기 검사, 시험), `hbs_wire`(읽기, 쓰기, 경로 마디, 시험), `hbs_run_store`(시험), `hbs_cli`(머리, `FoldError`의 메시지, 시험).
- **진짜인 것.** 철자 표와 `StreamRef`의 글. 경로 마디의 쓰기와 읽기(4.1절). 넓힌 라벨의 쓰기와 읽기(`hbs_wire`가 이 크레이트의 표로 쓴다). 6.4절의 골격(자리를 보기 전의 거절. S2-N11이 본문으로 바꿨다).
- **이 단계에 없는 것.** 6.4절의 줄의 fold(`NotInThisStage`. S2-N11이 닫았다). 새 줄과 멤버의 바이트, `as`가 붙은 값(그때 `hbs_wire`는 쓰기를 거절했다. S2-N12가 닫았다: 이 판은 쓰고 읽는다, 4.2절 끝). 첨부 파일.
- **판.** `RECORD_VERSION`, `PROTOCOL`, 기준 파일의 판 줄은 오르지 않는다(OD-9, ADR 0028 E). 1단계 기록의 바이트는 모두 그대로다.

## 16. 계약 29의 시나리오 글 (S2-C2 행 g)

계획 1.2절과 1.3절이 계약 29에 준 테스트 파일 넷이다. 계약 29의 저자가 부록 C 2절의 뜻에서 썼다(계획 7.1절 행 g). 이 파일들이 기준 기록(`fixtures/s2/runs/<id>.run.jsonl`)과 대화록의 입력이다. 기록과 대화록은 꾸러미 S2-C3의 행 j1, j2가 손으로 쓴다. 행 j1은 기록을 쓰기 전에 이 글을 고칠 수 있고, 그때 같은 커밋에서 스크립트 fixture, 계획 fixture, `.plan` 글, 다이제스트 줄을 다시 낸다(계획 7.1절). 데모 프로젝트의 시나리오 `demo_fan`, `demo_fan_limit`는 계약 30의 것이다([`demo-pack.md`](demo-pack.md) 3.7절).

### 16.1 파일

모두 `fixtures/s2/example/tests/` 아래다(예제 프로젝트, 프로필 `ecu_a`). LF, BOM 없음, 탭 없음, 끝 줄바꿈 하나, 들여쓰기는 두 칸 단위, 표준 표기(`hbs_script.md` 25절)다. `about` 줄과 줄 끝 주석은 한국어다. 바이트와 줄은 `wc -lc`로, 다이제스트는 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 셌고 같았다.

| 파일 | 시나리오 | 바이트 | 줄 | sha256 |
|---|---|---|---|---|
| `suite.hbt` | `suite` | 1487 | 53 | `c5df6e40b9c880d5b10bc9723c612221bae45086bdbd5caf806008a3f2b1f5c2` |
| `stream_faults.hbt` | `stream_faults` | 1086 | 44 | `a00c9461097631662f8321a0e510c6c5285a1166d42b1bd0b36e2aa752ca4883` |
| `pair_a.hbt` | `pair`(첫 파일) | 250 | 13 | `9367dc8abe6ea0f6f021ce346a5cb85bf368bbb4811553ffe17a64ba92d6c334` |
| `pair_b.hbt` | `pair`(둘째 파일) | 448 | 18 | `c44ac829d242aaa060c48a655cfb0272a7b53fff669ad19caef47164e30dae0b` |

- 다이제스트 파일 `fixtures/s2/digests/scenarios.txt`: 첫 줄 `hbs-digests 1`, 그다음 위 표의 차례로 네 줄 `sha256:<16진수>  <저장소에서의 경로>`(`tests.txt`의 꼴).
- fixture(`hbs_script::fixtures`): `TEXT_SUITE`, `TEXT_STREAM_FAULTS`, `TEXT_PAIR_A`, `TEXT_PAIR_B`, `TEXT_DIGESTS_SCENARIOS`, 그리고 파일마다 `document_<id>()`, `script_<id>()`(문법 전체를 읽는 `parse`가 낼 스크립트, 손으로 지었다), `digest_<id>()`.
- 시험: `hbs_script/tests/s2_scenarios`(바이트, 다이제스트 파일, 스크립트가 모든 노드 줄을 범위와 함께 든다, 파일마다 시나리오가 요구하는 꼴을 든다, 그리고 행 j1이 더한 `parse(&document_<id>()) == script_<id>()`: 이 네 파일과 데모의 세 파일, 행 g의 요청 2), `hbs_files/tests/fixture_files`(SHA-256이 `scenarios.txt`와 fixture의 값이다). 행 g는 저장소 밖에서 병합된 main의 `parse`(S2-N4a)가 네 파일에서 이 스크립트를 진단 없이 내는 것과, main의 `hbs fmt --check`가 네 파일을 표준 표기로 보는 것을 확인했다(꾸러미 S2-C2 보고).
- 행 j1이 `stream_faults.hbt`의 step 제목 둘을 바꿨다(16.3절): 첫 실행이 35행을, 둘째 실행이 41행을(`Event without credit` → `Unknown subscription`). 둘 다 같은 길이의 ASCII 글이라 바이트 수, 줄, 다른 모든 줄의 범위는 그대로이고 다이제스트만 바뀌었다(지금 값은 위 표). 바꿀 때마다 같은 커밋에서 `scenarios.txt`, `hbs_script::fixtures`의 `digest_stream_faults()`와 `script_stream_faults()`의 제목, `hbs_plan::fixtures::plan_stream_faults()`의 제목, `fixtures/s2/plans/stream_faults.plan`의 `file` 줄과 제목, `hbs_script/tests/s2_scenarios`의 제목 목록, 위 표를 다시 냈다(계획 7.1절 행 j1).

### 16.2 `suite`: 실제 시뮬레이터, `ecu_a`

계획 1.3절이 요구하는 꼴: 파일 준비와 정리, 테스트 셋, 위반이 있는 `watch never`, 창 안과 밖의 `let`, `never`, `within D .. T`, `full`, 한 동작 아래의 창 둘, 블록 자리의 창, 맞는 `wait until`과 시간이 다 된 `wait until`, `on fail continue`, `repeat`, `duts`로 건너뛰는 테스트, 엔진이 놓는 보유. 기대하는 경과(모델 `ecu_a.sim.toml`의 규칙 `M2`: `main`이 9 V 이상으로 켜졌고 `ign`이 닫혔고 디버거가 붙지 않았으면 300 ms 뒤에 배너 `BOOT OK`와 250 mA):

| 자리 | 줄 | 기대 |
|---|---|---|
| 파일 준비 | `main.set …`, `main.on` | `main`의 보유 `output`을 파일 범위가 잡는다. `main.on`의 순간(시각 0)에 모델 `M7`의 프레임 `0x700`이 나지만 구독이 없어 전해지지 않는다(B5). `M8`은 100 ms 대기에 든다(`hbs_sim.md` 13.8절의 2) |
| `Boot windows` | `let idle = main.current` | 창 밖의 `let`: 한 번 읽어 0 A(`ign`이 열려 있다) |
| | `ign.close`와 창 둘 | 보내기 전에 `uart.line`과 `bus.frame`을 구독하고 장벽을 친다(E1). 파일 준비, `let idle`, 이 줄 사이에 `sim.advance`가 없고 호출은 시간을 움직이지 않으므로(`hbs_sim.md` 1절) 구독은 시각 0에 선다. 구독에는 거르개가 없으므로(`device.subscribe`에 거르는 인자가 없다) `M8`의 프레임 `0x123`은 100 ms에 `bus.frame`의 스트림으로 전해진다: `sim.advance`가 100 ms에서 멈추고(V3) 기록에 그 `event` 줄이 남는다. 그 항목은 둘째 창의 판정 구간 앞이고 `id=0x7FF`에도 맞지 않으므로 어느 판정도 바꾸지 않는다. `ign`의 보유 `contact`를 이 테스트가 잡는다 |
| | `within 3 s`: `expect uart.line contains "BOOT OK"`, `let banner = uart.line` | 300 ms의 배너로 통과. `let`은 그 항목의 값(판정 줄 없음, X2) |
| | `within 200 ms .. 1 s full`: `expect main.current in 0.1 A .. 0.5 A for 200 ms`, `never bus.frame id=0x7FF` | 판정 구간 [d + 200 ms, d + 1 s]. 250 mA가 300 ms부터 이어지므로 `for 200 ms`는 통과(L2). `full`이라 창은 d + 1 s까지 열리고, 판정 구간에 `id=0x7FF`인 프레임이 없으므로 `never`는 창 끝에서 통과(E7). `ign.close`가 확인되지 않는 자극이므로 그 판정 줄에 주석 `stimulus_unconfirmed`이 붙는다(아래 23행의 경고) |
| | `wait until main.current > 0.1 A timeout 2 s` | 첫 표본에서 맞음(`wait` 줄의 `until`) |
| | 블록 자리 `within 500 ms`: `always main.voltage in 11 V .. 13 V` | 위 줄이 끝난 순간부터. 12 V이므로 창 끝에서 통과 |
| | `expect main.current > $idle` | 250 mA > 0 A, 통과(X3) |
| | `repeat 3`: `uart.send_line text="status"`, `expect uart.state == open` | 회차마다 통과(`enter`의 `iter`) |
| | (정리 없음) | 남은 보유 `contact`를 엔진이 역할의 안전 동작 `ign.open`으로 놓는다(H2, `action`의 `release`). 테스트는 통과이고 `engine_released`다 |
| `Ignition glitch` | `on fail continue`, `watch never uart.line contains "BOOT OK"` | 감시는 준비 뒤에 무장한다(T1) |
| | step `Current that never comes`: `wait until main.current > 1 A timeout 500 ms` | 0 A이므로 시간이 다 되어 실패(`mode` `wait_until`, X4). `on fail continue`라 다음 step으로 간다 |
| | step `Glitch`: `ign.close`, `wait 1 s`, `expect main.current < 0.1 A` | 300 ms의 배너가 감시를 어긴다: 실패, 본문이 멈추고(`stopped_on_watch`) `expect`는 미평가(앞의 실패)(T2) |
| | 정리 `ign.open` | 돈다. 보유를 놓는다 |
| `Second profile only` | `duts ecu_b`, `expect main.voltage in 23 V .. 25 V` | `ecu_a`의 실행에서 건너뜀(해당 없음): `enter`와 `leave`(`skipped`, `not_applicable`)만(S4) |
| 파일 정리 | `main.off` | 파일 범위의 보유를 놓는다 |

테스트의 판정은 통과, 실패, 건너뜀이고 기대하는 종료 코드는 1이다.

정적 검사의 기대 진단은 경고 둘이다.

- 17행 `ign.close`의 `left-held`(놓는 줄이 없는 보유 `contact`, `hbs_plan.md` 4.13절, 꾸러미 S2-C 결정 29절의 3). 그 보유를 위 표의 "(정리 없음)" 행대로 엔진이 테스트 끝에 놓는다(`action`의 `release`).
- 23행 `never`의 `stimulus-unconfirmed`(꾸러미 S2-C 결정 39절의 1, `fix.md`의 C1). `ign.close`의 확인 읽기 `state`는 출처가 멤버 없는 능력 그룹 `readback`에 기댈 수 있고, `ecu_a`의 `ign`은 `needs`에 그 그룹을 들지 않는다: 그런 확인은 역할의 `needs`가 그 그룹을 들 때만 선다(설계 3장 "되읽기 없는 릴레이는 지령(미확인)", `hbs_plan.md` 3.6절). 기록에는 그 `never` 판정 줄(`n` 27)의 `notes`로 보인다. 행 j1의 기록은 이 줄에 주석이 없었고, 수정 회차가 바이트와 `events_suite()`에 함께 더했다. 판정, 줄 수, 다른 줄은 그대로다.

### 16.3 `stream_faults`: 재생 상대를 `hbs-sim.exe` 자리에, `ecu_a`

테스트 하나, `on fail continue`, 부록 C 1절의 잘못 하나에 step 하나(동작 하나와 그 아래 창 하나). 어느 메시지가 어느 잘못을 내는지는 대화록(재생 상대의 각본, 행 j2)이 정한다. 아래는 각 step이 마련된 잘못이다.

| step | 동작과 창 | 마련된 잘못과 기대 |
|---|---|---|
| `Item before the barrier` | `ign.close`, `within 1 s`: `expect uart.line contains "BOOT OK"` | 장벽의 비우기로 맞는 항목이 장벽 앞에 온다(B13). 증거가 아니므로 실패 |
| `Gap in the sequence` | `uart.send_line text="status"`, `within 1 s`: `expect uart.line contains "OK"` | `seq`의 빈틈(B12): 관측 공백 |
| `Foreign clock and items not understood` | `bus.send id=0x100 data=hex"01"`, `within 1 s`: `expect bus.frame id=0x123` | 실행이 쓰지 않는 시계의 `through_ns`(B16), 모르는 멤버, 모르는 출처, 맞지 않는 값의 항목(`raw`). 이 step이 고정하는 것은 그 셋이 증거가 아니라는 것(판정 불가(관측 공백))과 다른 시계의 워터마크가 받은 그대로 기록된다는 것(`event` 줄의 `through` [3 s, `adapter`])이다. 다른 시계의 `through_ns`를 워터마크로 잘못 세는 엔진은 이 기준으로 잡히지 않는다(아래 "셋째 step의 한계") |
| `Subscribe refused` | `main.set …`, `within 0 s .. 500 ms`: `never main.trip` | `device.subscribe`가 오류로 답한다: 그 관찰자는 곧 판정 불가, 동작은 그래도 보낸다(E2) |
| `Mark refused` | `uart.send_line text="again"`, `within 1 s`: `expect uart.line contains "AGAIN"` | `device.mark`가 오류로 답한다(E2) |
| `Matching item of a weak origin` | `uart.send_line text="quiet"`, `within 0 s .. 500 ms`: `never uart.line contains "PANIC"`, `expect uart.line contains "QUIET"` | 판정 구간 안에 `"QUIET"`에 맞는 항목이 오지만 그 출처가 지령(미확인)(`commanded_unconfirmed`)이다: `expect`는 판정 불가(약한 근거)(E8). `"PANIC"`은 오지 않고 창 끝까지의 관측이 완전하므로(`sim.advance`의 답이 워터마크, B16 (c)) `never`는 통과이고, 38행의 관찰자가 확인되지 않는 자극 뒤의 `never`이므로 판정 줄에 주석 `stimulus_unconfirmed`이 붙는다(E7, 38행의 경고 `stimulus-unconfirmed`) |
| `Unknown subscription` | `ign.open`, `within 1 s`: `expect uart.line contains "BYE"` | 호스트가 받은 적 없는 구독 id(`u3`, 넷째 step에서 거절된 구독의 다음 번호)의 `device.event`: 포트를 잃는다(`subscription_unknown`, B9). 걸린 대기의 줄은 없고, 고장 줄, 열린 step과 테스트의 `leave`(`port_lost`), 연 역할의 채널마다 `end_state` `unknown`이 온다(`hbs_engine.md` 5.8절). 마지막 step이다 |

- `log` 알림은 어느 자리에서든 하나 이상(stderr 한 줄, 계획 4절 계약 29의 29f).
- **셋째 step의 한계**(검토의 F37). 계획 1.3절은 `stream_faults`가 "watermark on a foreign clock"을 보이기를 바란다. 이 step에서 그 워터마크는 판정에 닿지 않는다: `sim.advance`의 답(3 s = je)이 이미 B16 (c)의 워터마크를 주고, `Raw` 항목 셋이 판정을 이미 판정 불가(관측 공백)로 만든다. 그래서 `adapter` 시계의 `through_ns` 3 s를 실행 시계의 워터마크로 세는 엔진이나 호스트도 바이트가 같은 기록을 낸다. 시뮬레이션 실행에서는 여섯째 step을 고친 까닭(아래)이 여기에도 선다: je에 닿은 창에는 언제나 je 이상의 워터마크가 있으므로, 다른 시계의 워터마크가 판정을 바꾸는 사례는 시뮬레이션 실행의 기록으로 짓지 못한다. 그 변이를 잡는 것은 프로세스 없는 사례 `foreign_clock_watermark`(`hbs_engine.md` 16.15절, 각본 포트, S2-N14)다. 이 기록이 그 변이에 대해 보이는 것은 줄(`through`가 `adapter` 시계로 남는다)뿐이다.
- 정적 검사의 기대 진단은 경고 하나다: 38행 `never`의 `stimulus-unconfirmed`(`uart.send_line`에는 확인 읽기가 없다, `hbs_plan.md` 4.13절, 꾸러미 S2-C 결정 29절의 3).
- **여섯째 step을 고친 이유**(행 j1, 꾸러미 S2-C 결정 23절의 넘김 "g 8"). 행 g는 이 step을 "창 끝에 워터마크가 없다"(`Window end without a watermark`)로 썼다. 그런데 시뮬레이션 실행에서는 그 잘못을 낼 수 없다. 재생 상대도 `hbs-sim.exe`의 자리에서 시뮬레이션 실행을 돌므로 B16 (c)가 선다: 구독을 실은 연결에서 답한 모든 `sim.advance`의 `delivered_through_ns`가 그 구독의 워터마크다. 엔진이 판정 구간의 끝 je에서 `never`와 `expect`를 정하려면 시각이 je에 닿아야 하고, 그 시각은 je를 답한 `sim.advance`로만 온다(V5: 답이 je보다 작으면 그 진행 동안 받은 스트림 메시지가 있어야 하고 그때 엔진은 다시 나아간다. 없으면 포트를 잃는다). 그래서 je에 닿은 창에는 언제나 je 이상의 워터마크가 있고, 관측의 빈틈은 순서 번호의 빈틈(둘째 step)이나 포트 잃음(일곱째 step)으로만 생긴다. 고친 step은 같은 줄들(36~39행)로 실제 시뮬레이터가 내지 않는 다른 잘못, 곧 약한 출처의 맞는 항목(E8)을 낸다. 실제 쌍둥이는 읽기가 선언한 출처(`uart.line`은 `measured`)로만 항목을 찍는다. 제목만 같은 길이의 글로 바꿔 줄과 범위가 그대로다(38행의 경고와 그 범위 912..917도 그대로).
- **일곱째 step을 고친 이유**(행 j1 둘째 실행). 행 g는 이 step을 "credit 없는 `device.event`"(`Event without credit`, `credit_exceeded`)로 썼다. 그런데 계약 29f의 호스트에서는 그 잘못이 나지 않는다: 구독마다 처음 credit이 `STREAM_CREDIT`(1)이고, 호스트는 메시지를 하나씩 차례로 받아 credit 하나를 쓰고, 엔진에 넘기고 줄을 덧붙인 뒤 곧바로 credit 하나를 돌려준다(`hbs_cli.md` 21.3절의 3, 4, 7, B8). 그래서 호스트가 다음 메시지를 볼 때 그 구독의 남은 credit은 언제나 1이다. 상대가 credit을 받기 전에 메시지를 잇달아 보내도 호스트의 셈은 자기가 준 credit이므로 넘치지 않는다. 같은 B9의 다른 위반, 곧 구독 표에 없는 구독의 메시지(`subscription_unknown`)는 날 수 있으므로 같은 줄들(41~44행)로 그것을 내고 제목만 같은 길이(20자)의 `Unknown subscription`으로 바꿨다. `credit_exceeded`(5.4절)를 내는 기준은 없다: 이 단계의 기준 기록과 대화록 어디에도 credit 없는 메시지가 없다(`hbs_wire.md` 20.5절의 7은 모르는 구독이다). 이 판단은 꾸러미 S2-C3 보고의 행 j1 요청 2로 주도 세션에 올렸고, 그 답은 꾸러미 S2-C 결정 39절의 5(`fix.md`의 C11)다: 원격 측정이 안전 연결을 넘치게 하지 못한다는 보장(B8)은 3단계 안전 관문의 항목이다(묶음 B 동결의 이름 붙인 한계 6, `hbs_wire.md` 14.1절). `credit_exceeded`는 B9의 그 갈래가 쓰는 낱말로 5.4절에 남는다. 이 판단은 닫혔다.

### 16.4 `pair`: 실제 시뮬레이터, `ecu_a`, `--tag pair`, 파일 둘

`hbs run pair_a.hbt pair_b.hbt --dut ecu_a --simulated --tag pair`. 파일 범위는 인자 차례로 돌고, 장비 열기와 끝 안전화는 실행에 한 번이다(OD-66).

| 파일 | 자리 | 기대 |
|---|---|---|
| `pair_a.hbt` | 파일 준비 `main.set …`, `main.on`, 테스트 `Supply on`(`tags pair`): `expect main.voltage in 11 V .. 13 V`, 파일 정리 `main.off` | 통과 |
| `pair_b.hbt` | 파일 준비 `ign.close`, 테스트 `Ignition still open`(`tags pair`): `expect ign.state == open`, 파일 정리 `ign.open` | 닫혀 있으므로 실패 |
| | 테스트 `Console open`(`tags manual`) | `--tag pair`가 고르지 않는다. 기록에 그 테스트의 줄이 없다(아래) |

둘째 파일의 실패가 실행의 종료 코드를 1로 만든다: 종료 코드가 두 파일에 걸친다는 것이 기준에 보인다.

**선택이 뺀 테스트가 기록에 보이는 것**(행 j1이 정했다, 꾸러미 S2-C 결정 23절의 넘김 "g 7"). 계약 50(`hbs_cli.md` 20.7절, 20.12절의 3)과 29d(`hbs_engine.md` 16.9절)가 이미 같은 답을 적었고 이 기록이 그것을 따른다.

1. 선택이 뺀 테스트(`Console open`)는 기록에 줄이 하나도 없다: `enter`도 `leave`도 없다. 건너뛴 테스트(`duts`, `needs`, 흐름 `skipped`와 그 이유, 6.5절의 규칙 3)와 다르다: 건너뜀은 고른 테스트가 이 실행의 프로필에서 돌 수 없다는 것이고, 고르지 않은 테스트는 이 실행이 맡지 않은 것이다.
2. 머리의 `selection`이 받은 선택을 쓴 그대로 싣는다: `{"tests":[],"tags":["pair"]}`(4.2절). 기록을 읽는 쪽은 선택이 뺀 것을 머리의 `selection`과 입력 저장소의 테스트 파일로 안다: 머리의 `inputs`가 실행이 읽은 테스트 파일의 다이제스트를 들고, 그 바이트는 실행 폴더의 입력 저장소에 있다(`hbs_run_store.md` 4절의 `store_input`, `hbs_cli.md` 20.7절의 7). 그 파일의 테스트 가운데 받은 선택이 고르지 않은 것이 뺀 것이다. 기록의 줄은 무엇을 뺐는지 적지 않는다(9절). 결정 34절의 3 "the record shows it as such"는 이 읽기다(꾸러미 S2-C 결정 39절, `fix.md`의 C17).
3. `pair_b.hbt`에는 고른 테스트(`Ignition still open`)가 있고 건너뛰지 않으므로 그 파일 범위(준비 `ign.close`, 정리 `ign.open`)가 돈다(`hbs_engine.md` 16.9절의 S4는 고른 테스트가 모두 건너뛸 때만 파일 범위를 돌지 않는다). 고른 테스트가 하나도 없는 파일은 아무것도 돌지 않고 기록에 줄이 없다(파일 범위의 `enter`도 없다, 꾸러미 S2-C 결정 34절의 3, `hbs_engine.md` 16.9절, 행 j0).
4. 결과(`RunResult::tests`)와 종료 코드는 기록의 fold이므로 고르지 않은 테스트를 모른다.
5. 고르지 않은 테스트만 쓰는 역할(`uart`: `Console open`만 쓴다)은 열지 않는다(결정 34절의 3, `hbs_engine.md` 16.9절의 `roles_to_open`). 그래서 이 기록에는 `uart`의 `safe_plan`, `safe`, 확인 읽기, `end_state`가 없다. 머리의 `roles`는 계획의 역할 차례 그대로이고 `uart`가 든다: 계획이 그 역할을 묶었다.

### 16.5 행 j1이 쓴 기준 (꾸러미 S2-C3 행 j1)

계획 7.1절의 행 j1(기록, 첨부, `events_<id>()`, `result_<id>()`, `exit_<id>()`, 기록의 `variants.lines`, 데모 실행, 단계 참조의 이른 견줌)이다. 첫 실행(`c54888f`)이 `demo_fan_limit`과 변형 줄을 쓰고 물음 셋에 막혔다. 행 j0이 그 답을 이 문서 18절과 이웃 계약에 적었고(꾸러미 S2-C 결정 34절의 1~3), 둘째 실행이 나머지 일곱 기록과 첨부를 썼다.

**기준 기록.** 줄 수는 머리와 꼬리를 센 것이다.

| id | 파일 | 줄 | 끝 상태 | 종료 |
|---|---|---|---|---|
| `s1_boot` | `fixtures/s2/runs/s1_boot.run.jsonl` | 37 | `ign` `1`, `main` `1`, `uart` `twin` 모두 `confirmed` | 0 |
| `s2_flash` | `fixtures/s2/runs/s2_flash.run.jsonl` | 31 | `main` `1` `confirmed`(`probe`는 끝 상태가 없다) | 0 |
| `s3_cycle` | `fixtures/s2/runs/s3_cycle.run.jsonl`, 첨부 `s3_cycle.trace.jsonl`(6줄) | 68 | `main` `1`, `bus` `twin` `confirmed` | 0 |
| `suite` | `fixtures/s2/runs/suite.run.jsonl` | 93 | `ign`, `main`, `uart`, `bus` `confirmed` | 1 |
| `stream_faults` | `fixtures/s2/runs/stream_faults.run.jsonl`, 항목 원문 `stream_faults_raw.lines` | 54 | 넷 다 `unknown` | 2 |
| `pair` | `fixtures/s2/runs/pair.run.jsonl` | 32 | `ign`, `main` `confirmed` | 1 |
| `demo_fan` | `fixtures/s2/demo/runs/demo_fan.run.jsonl` | 42 | `cooler` `twin`, `main` `1` `confirmed` | 0 |
| `demo_fan_limit` | `fixtures/s2/demo/runs/demo_fan_limit.run.jsonl` | 3 | 없음 | 2 |

**머리(예제 프로젝트, `ecu_a`).** `dut`는 `ecu_a.dut.toml`, `sim_model`은 `ecu_a.sim.toml`, `registry`는 `registry.txt`의 `registry example`이다. `inputs`는 테스트 파일(받은 차례), 프로필, 모델, `duts` 줄이 `ecu_b`를 나열하면(`s3_cycle`, `suite`) 그 사슬의 `listed_dut` 둘(`ecu_b`, 그다음 `ecu_a`, 잎이 먼저), 그다음 프로필의 역할 차례(`main`, `ign`, `probe`, `uart`, `bus`)로 std 타입 파일 다섯이다(`hbs_cli.md` 20.8절의 A11). `roles`는 계획의 역할 차례다(`pair`는 열지 않는 `uart`도 든다, 16.4절의 5). `packs`는 `acme.relay8` 0.1.0(`not_enabled`, 프로젝트 자리)과 `std` 0.3.0(`product`)이고, 어느 팩도 단위를 선언하지 않아 `units`가 없다. 계약 변경 S3-CS가 이 기준을 제자리에서 다시 냈다: std 팩 개정(0.2.0 → 0.3.0), std 확인(`product_unverified` → `product`), 명령줄이 사용자 자리를 읽어 그 자리의 `not_read` 항목이 없어짐(사용자 팩이 없는 PC의 답). 함께 바뀐 값은 `registry`, `input_digest`, std 타입 파일 `in`이다. `images`는 프로필의 `[image]` `app`의 해시(`example.txt`의 `build/ecu_a/app.elf`) 하나다: 적재가 모든 실행에서 이미지 사실을 내므로(`hbs_cli.md` 20.4절의 A9) `s2_flash`만이 아니다. `selection`은 `pair`에만 있다(`{"tests":[],"tags":["pair"]}`). `demo_fan`의 머리는 `demo_fan_limit`의 머리(아래)에서 테스트 파일이 `fan.hbt`이고 `roles`가 계획의 `main`, `cooler`인 것이다.

**실행 입력 다이제스트**(`hbs_files.md` 29.3절). 다이제스트는 `tests.txt`, `scenarios.txt`, `example.txt`, `model.txt`, `demo.txt`, `registry.txt`의 값이다. 값은 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 셌다. 행 j3이 `fixtures/s2/digests/runs.txt`에 블록으로 실었다(16.6절).

| id | 해시한 글의 줄 | 값 |
|---|---|---|
| `s1_boot` | `test` `s1_boot.hbt`, `dut` `ecu_a.dut.toml`, `sim` `ecu_a.sim.toml`, `registry` `registry example` | `sha256:1bfc09da25479a04bdbdb88da72502417e5bca36bdcf94a59e5f64a983005e6d` |
| `s2_flash` | `test` `s2_flash.hbt`, 그다음 `s1_boot`과 같다 | `sha256:15035a1a1ff9237789179b4af01b14ad71043192a1d5ac89a6b37332b3d827d8` |
| `s3_cycle` | `test` `s3_cycle.hbt`, `dut`, `sim`, `listed_dut` `ecu_b.dut.toml`, `listed_dut` `ecu_a.dut.toml`, `registry` | `sha256:ff7bb7bdc77da92932644edacb3ba80769de38ed9c021ff6a52c288c3c5a02ea` |
| `suite` | `test` `suite.hbt`, 그다음 `s3_cycle`과 같다 | `sha256:68353726198d2f857356694c47fa13848480acd8fdf7f584fe2a26915fd131e5` |
| `stream_faults` | `test` `stream_faults.hbt`(고친 글), 그다음 `s1_boot`과 같다 | `sha256:1b0a85636425d7b7048b47694bae56cb5d63a5a46c126b09c840ad7fee2fd081` |
| `pair` | `test` `pair_a.hbt`, `test` `pair_b.hbt`, 그다음 `s1_boot`과 같다 | `sha256:c072be4bac4c2469efa8f165c9618cef1a069c880e23e95cfed00887a1c17d6a` |
| `demo_fan` | `test` `fan.hbt`, `dut` `rig_a.dut.toml`, `sim` `rig_a.sim.toml`, `registry` `registry demo` | `sha256:b2054f0a091ecc5774869f10ffb3f407f9be903a0fa7ea1b182e87b05ef38ebc` |

예: `s3_cycle`의 글은 아래 여섯 줄이다(줄마다 LF).

```
test sha256:c83b197dfa41e4538a6755d46a8a5a022306f69439789cc70607e178572c6be5
dut sha256:6d71555454721557bcd40601b4adf44b82ef7bed63d492089eee3d6458e028e7
sim sha256:26dd6dc39341bae4f97e129c6359737ee8d4af7d1bc9b4c0295fc55a6041e345
listed_dut sha256:7ad8d7de75131bb8d98bf8399f973b12750dda93dfacb159f064e861e6550c9c
listed_dut sha256:6d71555454721557bcd40601b4adf44b82ef7bed63d492089eee3d6458e028e7
registry sha256:e4e0192f7e8175625f42a9ecdaac7780a71bc9af95810ec669d98513918961d3
```

**경과.** 시각은 가상 ns다. 모든 실행에서 안전 계획 저장은 프로필의 `safe_order`가 이름 짓는 연 역할을 먼저(`ecu_a`: `ign`, `main`. `rig_a`: `cooler`, `main`), 그다음 나머지를 연 차례로이고, 끝 안전화도 같은 차례다(`hbs_engine.md` 16.12절). 채널이 없는 타입(`console`, `can`, `debugger`, `demo.fan`)의 채널은 `twin`이다(18.1절).

- `s1_boot`: step 1이 `main.set`, 사전 조건 읽기, `main.on`(시각 0). step 2가 `uart.line`을 구독하고(`s1`) 17행에 장벽을 친 뒤 `ign.close`. 18행의 표본은 0, 100, 200 ms에 0 A. 300 ms의 `sim.advance`가 배너를 `s1`의 `seq` 1로 넘기고(V3), 그 `event` 줄 뒤에 17행이 통과(`through` 300 ms)한다. 같은 순간의 표본부터 0.25 A이고 500 ms에 `for 200 ms`가 통과한다(`hold`, 근거 [300 ms, 500 ms], 표본 6). 정리가 `ign.open`, `main.off`.
- `s2_flash`: 준비가 `main`을 켜고 `probe.connect`. step 1의 `probe.load` 앞에 가드의 신원 읽기 하나(원인 `identity`, `read32 addr=0x1FFF0000 mask=0xFFFFFFFF`, `0xEC0A0001`)가 오고 맞으므로 `load`(인자 `image` 경로, 결합이 채운 `verify` 참)가 나간다. `wait until`의 표본은 0~400 ms에 0, 500 ms에 3이고 `wait` 줄은 [0, 500 ms]다. step 2의 `read32 addr=0x20000000`이 `0xCAFE0001`로 통과. `probe`의 안전 계획은 항목이 없고 `nothing`이 `leave`를 말하며, 끝 안전화에 `probe`의 줄이 없다.
- `s3_cycle`: 준비가 `main`을 켜고 `start bus.log as trace`(`bus.log`를 `s1`로 구독, `resource` `start`). 회차마다(`off_time` 100 ms, 1 s, 5 s) `call power_cycle`이 `main.off`, `wait`, 사전 조건 읽기, `main.on`을 펼치고, `main.on`의 순간 `M7`의 프레임 `0x700`이 그 답과 경주한다(`s1`, 둘째 회차부터 `s2`에도). 호출이 끝난 뒤 창을 무장한다: 첫 회차는 `bus.frame`을 `s2`로 구독하고 장벽(`mark_seq` 0), 다음 회차는 장벽만(`mark_seq` 2, 4)이라 `0x700`은 창 이전이다. 100 ms 뒤 `M8`의 `0x123`이 `s1`, `s2`의 차례로 오고 `s2`의 항목에서 26행이 통과한다. 정리가 `stop trace`(잡은 줄 6), `attach trace`(`attachments/trace.jsonl`), `main.off`.
- `suite`, `stream_faults`, `pair`는 16.2~16.4절의 표대로이고, 이 기록이 그 경과를 줄로 적었다.
- `demo_fan`: 파일 준비가 `main`을 켠다. 테스트마다 `call demo.spin_up`이 팩 명령 파일(`demo.txt`의 `commands/fan.hbt`)의 5행과 6행으로 펼쳐지고, 호출이 끝난 순간부터 창이다. 첫 테스트는 `cooler.alarm`을 `s1`로 구독하고 장벽을 친 뒤 속도 표본 0, 100, 200 ms(1200 rpm)로 `for 200 ms`가 통과하고, 경보가 없으므로 `never`가 1 s에 통과한다(주석 `stimulus_unconfirmed`). 둘째 테스트는 장벽만 치고, 1.2 s의 경보 `{code 7, text "overspeed"}`로 통과한다. 정리가 `cooler.stop`, 파일 정리가 `main.off`.

**`fixtures/s2/demo/runs/demo_fan_limit.run.jsonl`**(계약 30의 시나리오, [`demo-pack.md`](demo-pack.md) 3.7절). 세 줄: 머리, `refused`, 꼬리. 종료 2. 계획(`hbs_plan::fixtures::plan_demo_fan_limit()`)에 오류가 하나 있어 무엇도 띄우지 않고 역할을 열지 않는다(1단계 `limit_static`과 같은 꼴).

- 머리: `dut` `rig_a`, `sim_model`은 `rig_a.sim.toml`, `registry`는 데모 프로젝트의 레지스트리 내용 다이제스트(`demo.txt`의 `registry demo`), `inputs`는 테스트 파일, 프로필, 모델, 그리고 프로필의 역할 차례(`cooler`, `main`)로 타입 파일 둘(`demo.fan@1`의 `fan.type.toml`, std의 `supply.type.toml`. `hbs_cli.md` 20.8절의 A11), `roles`는 계획의 역할 `cooler` 하나, `packs`는 `demo`(`not_enabled`), `std` 0.3.0(`product`. 계약 변경 S3-CS의 재발행 전에는 0.2.0 `product_unverified`와 사용자 자리 `not_read`), `units`는 `demo`의 `rpm`(`demo.rotation`, 배율 1). 선택과 이미지는 없다.
- `refused`: 계획의 오류 하나, `limit-exceeded`(5행 26열, 범위 176..183의 `3500rpm`, 층 `binding`). `exceeded`는 `limit.fan_speed.max`, 한계 종류 `speed`, `bound` 3000 rpm, `got` 3500 rpm, `from` `arg:speed`다. 두 양은 팩 단위이고 머리의 `units`로 지은 표로 읽으면 아는 양이다(4.5절).
- 실행 입력 다이제스트(`hbs_files.md` 29.3절)의 해시한 글은 아래 네 줄이고 값은 `sha256:3053828d8d6a2028f142887a505ac69fb76fe7b7c1c6275f3a48330a066206a8`다(`sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 셌다). 행 j3이 `fixtures/s2/digests/runs.txt`에 이 글을 블록으로 싣는다.

  ```
  test sha256:05fc17af876d7d5e70676cadccee7f31a2951e28ac3af10aa74dff617a7cc0ca
  dut sha256:405f9cfddf7cc428213d234641b4896e9878226cda75b8036705c206f2c597f1
  sim sha256:1341610dd544030fe3d7f72270901a28fae821faea677426eaf8f2d15d578176
  registry sha256:c385be2e275956c9531ca70567026fd07ccf96ecb0600ddfa7aceb6c8a327461
  ```

- 1단계 fold가 이 기록을 이미 접는다: 머리의 2단계 멤버와 거부의 팩 단위 양은 결과를 바꾸지 않는다(6.4절). 그래서 `fold(&events_demo_fan_limit()) == Ok(result_demo_fan_limit())`가 지금 시험이다.

**`fixtures/s2/runs/variants.lines`**(기록 부분 B의 변형 줄, 부록 C 3.3.6). 첫 줄 `hbs-lines 1 record`, 그다음 57줄. 4.2절의 넓힌 줄과 새 줄, 4.3절의 새 철자, 4.5절의 값 꼴마다 한 줄 이상이다: 머리 둘(사슬, `import`, `procedure`, `listed_dut`, 팩 항목과 읽지 않은 자리 셋, 팩 단위 둘, 선택 둘, 이미지 둘. 그리고 시험만 든 선택), 파일 범위, 제목 있는 `step`과 없는 `step`, `call`, `count`가 있는 회차와 없는 회차, 새 흐름 셋과 건너뜀의 이유 둘, 엔진이 낸 동작, `as`의 일곱 철자, 표에 없는 단위의 인자와 한계 항목, 새 읽기 원인 셋과 읽기 인자, 맞은 `wait until`, 새 모드 다섯과 `hold`, `through`, `notes`, 판정 불가인 `let` 판정, 구독 셋(`done`, `adapter_rejected`, `not_sent`), 표시 둘(`mark_seq` 0, 답 없음), 사건 줄 셋(이른 쪽 경계를 모르는 약한 출처의 항목, `raw` 항목과 다른 시계의 `through`, 워터마크만), `let` 셋(증거, `[null,ns]` 증거, 증거 없음), 자원 여섯(`start`, `stop`, `attach`, `not_started`, `failed`, 엔진의 `stop`). 그 뒤의 셋은 꾸러미 S2-C3의 수정 회차가 더했다(19절): 호스트가 넘기지 않은 워터마크(`through_raw`, 이 판이 모르는 시계 글 `monotonic`)만 든 사건 줄(`n` 54), 가드가 거부한 사전 조건 읽기의 원인 `read_refused`를 든 거부된 동작(`n` 55), 진단 데이터 셋을 든 `refused` 줄(`n` 56: 목록의 프로필 `ecu_c`에서 찾은 `limit-exceeded`의 `exceeded`와 `profile`, `safe-order-unknown`의 `profile`과 `safe_order`, `role-conflict`의 `file`. 4.2절, 19.2절). 파일은 58줄 그대로이고, 뒤에 더한 거부 철자 `arg_unfit`(꾸러미 S2-C 결정 47절의 C9)과 이미지 원인 `no_segments`(결정 55절의 1)의 줄은 이 파일에 없다: 그 둘의 기준은 `hbs_wire`의 `tests/record_answers/`가 손으로 쓴 바이트와 이 크레이트의 `tests/record_answers/`의 철자 표다. 표에 없는 기호의 단위 값(`UnknownUnitValue`)은 19.5절이 따로 적는다.

- 줄마다 홀로 선다: 기록이 아니고 `n`은 자리(0부터), 다이제스트는 16진 한 자리를 64번 되풀이한 가짜다. 줄은 제품 단위 표로 읽는다: 머리 줄의 `units`는 다른 줄의 표가 아니다. 그래서 `rpm`의 양은 `UnknownUnit`이다(4.5절).
- `raw` 항목의 글은 `42`다: 멤버가 없는 JSON 글이라 Rust 글자에 전송 필드 이름이 서지 않는다(설계 11장 규칙 5).
- 단위 기호 값(`as: "unit"`, 꾸러미 S2-C 결정 31절의 10)의 줄은 없다: 그 철자는 4.5절과 14절의 39가 적고(S2-N11이 맞췄다), 쓰고 읽는 본문과 그 시험은 S2-N12다.

**만든 방법.** 시나리오마다 시간표를 한 번 손으로 썼다: 계획 fixture(`plan_<id>()`, `.plan` 글), 모델(`ecu_a.sim.toml`, `rig_a.sim.toml`), 타입 파일, 쌍둥이의 기준 표(`hbs_sim.md` 13.8~13.10절), 이 문서 4~5절과 18절, `hbs_engine.md` 5절과 16절에서 줄마다 정했다. 꾸러미 worktree의 `target\` 아래에 둔 작은 스크립트(커밋하지 않았다)가 그 시간표 하나에서 바이트(4절의 멤버 차례)와 타입 있는 꼴(`src/fixtures/build_b.rs`의 도움 함수 호출)을 함께 적었다. 그래서 두 꼴은 같은 손의 값이고, 시험 대상 코드(`hbs_wire`, `hbs_engine`, `fold`)가 낸 것이 아니다. 결과 fixture(`src/fixtures/results_b.rs`)는 따로 손으로 썼고, 시험이 기록과 견준다(아래).

**기록이 정한 읽기.** 계약의 글이 정하지 않아 이 기록이 고른 것이다(꾸러미 S2-C3 보고의 행 j1 요청). 3, 5, 7, 9, 11은 주도 세션이 확인했다(S2-C 결정 57절). 1(결정 39절의 6), 2(결정 55절의 2가 엔진을 이 읽기에 맞췄다), 4의 `through`(결정 39절의 F36, 47절의 5), 6(결정 47절의 6), 8(결정 41절의 3, 47절의 8), 10(결정 39절의 7, 40절의 5), 12(검토의 F35, 행 r3)는 그 결정이 닫았다.

| # | 고른 것 | 계약이 말한 것 |
|---|---|---|
| 1 | 시뮬레이션 실행에서 `sim.advance` 동안 온 메시지의 `Stream::at`(기록 `event` 줄의 `at`)은 그 메시지의 순간이다(항목과 `through`의 가상 시각). 그래서 그 메시지가 정한 판정의 근거는 [순간, 순간]이고 창은 그 순간에 끝난다(E10). 꾸러미 S2-C 결정 39절의 6(`fix.md`의 C12)이 받아들였고 `hbs_engine.md` 16.1절, 16.14절이 같은 글을 쓴다 | `hbs_cli.md` 21.2절의 `Stream { at: 지금 }`과 6.5절("`now`는 `TimeReached`를 줄 때마다 그 시각이 된다")을 그대로 읽으면 대기 중의 메시지가 앞 순간을 받는다. `hbs_engine.md` 16.3절은 `Stream::at`이 엔진 시계를 준다고 하고 E10은 "그 사건의 순간에 창을 끝낸다"고 한다 |
| 2 | 파일 범위(`file_setup`, `file_teardown`)의 `enter`와 `leave`의 단계는 그 범위의 첫 줄이다(경로 `file`, `setup` / `file`, `teardown`) | 계획 IR의 `FileScope`에는 `setup`·`teardown` 줄 자신의 단계가 없다(`hbs_plan.md` 3.2절). 키워드 줄을 쓰려면 계약 25가 그 단계를 실어야 한다 |
| 3 | 창의 무장은 필요한 스트림을 줄 차례로 모두 구독한 뒤, 줄 차례로 스트림마다 장벽 하나다. `mark` 줄의 단계는 그 스트림을 처음 쓰는 판정 줄이다 | E1: "subscribe if needed, then one mark per stream, in line order" |
| 4 | `done`이 아닌 구독이나 장벽의 관찰자는 동작의 답 뒤에, 창이 열릴 때 판정 불가(관측 공백) 줄을 `window`와 함께 받는다. 그 창은 곧 끝난다. 구독이 `done`이 아니면 스트림이 없으므로 `through`가 없다(`stream_faults`의 넷째 step). 장벽만 `done`이 아니면 스트림은 살아 있고 그 워터마크를 알므로 `through`가 있다(다섯째 step: 셋째 step의 `sim.advance`가 답한 3 s, B16 (c)). 수정 회차가 다섯째 step의 줄(`n` 34)에 `through`를 더했다(검토의 F36): 행 j1은 두 경우 모두 `through`를 뺐다 | E2: "at once". 동작 앞에서는 창(`d`)을 아직 모른다. `hbs_engine.md` 16.13절의 "사건 줄, 판정 불가 … 알면 `through`" |
| 5 | 감시 위반이 `wait D`를 끊으면 그 대기 줄은 없다(끝에 닿지 않았다). 위반의 판정 줄 바로 뒤에 그 step의 남은 판정 줄이 미평가(앞의 실패)를 받고, step과 테스트의 흐름은 `stopped_on_watch`다 | T2. 대기 중에 끊긴 대기의 줄은 정하지 않았다(포트를 잃을 때는 쓰지 않는다, 5.1절) |
| 6 | 포트를 잃을 때 열린 범위가 여럿이면 안쪽부터 `leave`(`port_lost`)를 쓴다. 무장한 관찰자의 판정 줄은 쓰지 않는다. 기록 판 3부터는 판정하지 않은 그 줄을 `not_evaluated(port_lost)`로 쓴다(FX-PORT, 아래 「포트 상실이 끊은 판정 줄」). 이 기록(판 1)은 그대로다 | `hbs_engine.md` 5.8절(테스트 하나)과 16.15절의 `port_lost_in_stream`("5.8절대로") |
| 7 | 맞은 `wait until`의 `t`는 [그 줄의 시작, 맞은 표본의 순간]이다. 시간이 다 된 `wait until`의 판정 줄은 `window` [줄의 시작, 기한], 근거는 첫 표본부터 마지막 표본까지, 값과 출처는 마지막 표본의 것이다 | X4. 변형 줄 `n` 29, 36의 꼴 |
| 8 | 엔진이 범위 끝에 놓는 동작(H2)은 그 범위의 `leave` 앞에 온다 | H2: "범위의 끝(테스트: `teardown` 뒤)" |
| 9 | 사건 관찰자의 `samples`는 판정 구간 안에서 거르개를 지난 알아들은 항목의 수다: 조건에 맞지 않아도 센다(`stream_faults`의 둘째 step: 1). `Raw` 항목은 세지 않는다 | 4.2절: "판정 구간 안에서 거르개를 지난 항목의 수" |
| 10 | 결과의 범위(`ScopeResult`): `lines`는 그 범위가 가장 안쪽인 판정 줄(6.5절의 규칙 7)이다. 판정은 자식과 그 줄의 판정, 그 범위에서 `done`으로 끝나지 않은 동작과 읽기의 `Error`, `leave` `port_lost`의 `Error` 가운데 가장 무거운 것이다. 무게 있는 후보가 없으면 그 범위의 첫 미평가 줄의 판정이고(`suite`의 step `Glitch`), 그것도 없으면 판정 없음이다(판정 줄이 없는 step과 `call`). 이 읽기는 꾸러미 S2-C 결정 39절의 7(`fix.md`의 C14)이 받아들여 어느 층에서나 같은 규칙이 되었다(6.3절의 규칙 5). 미평가 줄 없이 건너뜀 줄이 있는 범위는 첫 건너뜀 줄의 판정이다(결정 40절의 5). `TestResult::lines`는 깊이와 상관없이 그 테스트의 모든 판정 줄이다. `call` 아래 창의 판정 줄은 `call` 줄이 선 범위의 것이다(`hbs_plan.md` 3.2절) | 6.5절의 규칙 1: "범위의 판정은 자식 가운데 가장 무거운 것". 설계 6.7절. 무게 없는 줄만 가진 범위는 말하지 않았다 |
| 11 | `stream_faults`의 재생 상대는 열기에서 실제 시뮬레이터와 같은 그룹, 정격, 채널을 알린다: 넷째 step의 `main.trip`(그룹 `protection`) 구독은 가드가 아니라 상대가 거절한다 | 16.3절은 "`device.subscribe`가 오류로 답한다"만 적었다 |
| 12 | 신원 읽기의 인자는 프로필 `[identify]`의 조건이 쓴 인자에, 그 읽기의 타입이 선언한 기본값을 더한 것이다(`s2_flash`의 `probe.read32`: 조건이 쓴 `addr`와 기본값 `mask` = `0xFFFFFFFF`, `n` 9). 인자의 차례는 계획의 결합과 같다: 조건이 쓴 인자, 그 뒤에 쓰지 않은 매개변수의 기본값을 선언 차례로(`hbs_plan.md` 3.4절). 수정 회차가 이 행을 적었다(검토의 F35) | 꾸러미 S2-C 결정 23절의 7: 타입이 선언한 기본값은 호출 앞에서 채우고 세계는 채우지 않는다. `hbs_sim.md` 13.14절의 3: `read32`의 쌍둥이 항목이 `{mask}`를 쓰므로 `mask`가 없는 읽기는 세계가 `Rejected`로 답한다. 그래서 기본값 없이 읽으면 이 실행은 신원 확인 불가(`read_rejected`)가 되어 `load`가 나가지 않는다. 결합이 채운 기본값은 계획에 서지만(`PlanValue::Default`) `[identify]`의 조건은 계획이 아니라 `Engine::new`가 묶는다. 그 묶음이 같은 규칙으로 기본값을 채운다는 글은 `hbs_engine.md` 16.11절의 "조건의 묶음"에 있다(수정 회차의 행 r3이 더했다) |

**fixture와 시험.** `hbs_record::fixtures`(`src/fixtures/records_b.rs`, `results_b.rs`, 도움 함수 `build_b.rs`): 기록마다 `TEXT_RUN_<ID>`, `events_<id>()`, `result_<id>()`, `exit_<id>()`, `run_input_digest_<id>()`. 그리고 `TEXT_TRACE_S3_CYCLE`과 `trace_s3_cycle()`(첨부), `TEXT_RAW_ITEMS_STREAM_FAULTS`(셋째 step의 알아듣지 못한 항목 셋의 원문, 첫 줄 `hbs-lines 1 raw item`. 전송 멤버 이름을 담으므로 Rust 글자가 아니라 데이터 파일이다, 설계 11장 규칙 5), 이 크레이트가 의존하지 않는 `hbs_files`의 값 둘(`digest_pack_acme_relay8()`, `digest_image_ecu_a()`). 첫 실행의 `demo_fan_limit`과 변형 줄 fixture는 `src/fixtures/stage2.rs`에 있다.

- `tests/stage_two_runs/`: 줄의 바이트 성질과 줄마다 종류와 자리가 타입 있는 꼴과 같음, 머리의 `inputs` 차례와 기록이 인용하는 다이제스트가 정확히 그 입력, 단계 파일, 레지스트리, 팩, 이미지, 실행 입력 다이제스트의 것임, 두 값이 다이제스트 파일의 값임, 첨부가 그 잡기의 스트림 줄 그대로(타입 있는 꼴과 `n` 밖의 바이트)이고 `stop`과 `attach`가 그 수를 셈, 알아듣지 못한 항목이 데이터 파일의 글이고 기록 바이트가 그것을 JSON 글로 지님, 결과 fixture가 그 기록의 테스트, 판정 줄, 범위, `checks`, 끝 상태, 파일 범위, 첨부, 고장을 지니고 `exit_code(&result_<id>()) == exit_<id>()`임.
- `tests/stage_two_records/`(첫 실행): `demo_fan_limit`과 변형 줄.
- `hbs_engine/tests/steps/stage_two.rs`의 `the_stage_two_records_name_places_of_their_plans`가 이른 견줌이다(계획 5절): 여덟 기록의 머리 역할이 계획의 역할이고, 단계가 있는 줄마다(엔진이 넣는 `iter:<i>`를 뺀 경로로) 계획의 맞는 자리를 가리키며 제목, 역할, 동작, 인자, 읽기와 그 인자, 모드, 주석, 슬롯 이름, 장벽의 스트림, 핸들, 안전 동작이 같고, 파일 범위가 그 첫 줄에서 열리고, `demo_fan_limit`의 거부가 계획의 오류다.
- `fold(&events_<id>()) == Ok(result_<id>())`는 S2-N11, 바이트와 타입 있는 꼴의 멤버마다의 견줌은 S2-N12, 첨부의 쓰기와 다시 읽기는 S2-N13, 엔진이 쌍둥이 포트와 각본 포트로 이 기록을 내는 것은 S2-N14의 것이다. S2-N11의 `tests/stage_two_runs/`가 일곱 기록의 fold와 그 종료 코드, 그리고 꼬리 앞의 모든 자르기를 본다(12절).

**행 h1의 경고가 기록에 보이는 자리**(꾸러미 S2-C 결정 29절의 3). 경고는 기록 줄이 아니다(`refused`는 `error`와 `unresolved`만 싣는다). 그 판단은 이렇게 보인다: `suite` 17행 `left-held`는 테스트 끝에 엔진이 그 보유를 놓는 `action`의 `release`(`engine`)와 fold의 `engine_released`, `suite` 23행, `stream_faults` 38행과 `demo_fan` 16행 `stimulus-unconfirmed`는 그 `never` 판정 줄의 `notes`(`stimulus_unconfirmed`, E7)다. `suite` 23행의 경고와 주석은 수정 회차가 더했다(16.2절, 꾸러미 S2-C 결정 39절의 1).

**기록을 쓸 때의 입력**(꾸러미 S2-C3 지시의 행 j1, S2-C2 행 e1의 요청 8). `s3_cycle`: 모델 `M7`의 프레임은 프레임 스트림의 구독이 생긴 뒤(둘째 반복부터) 장벽 앞에 놓인다. `M3`, `M4`는 시각 0에 `World::new` 안에서 쓴다. `s1_boot`: 배너는 `ign.close` 뒤 300 ms에 나고 250 mA의 전류도 그때부터다.

### 16.6 1단계 시나리오의 재발행 `a_<id>`와 `runs.txt` (꾸러미 S2-C3 행 j3)

계획 7.1절의 행 j3이다: 1단계 시나리오 아홉을 2단계의 적재와 std 팩으로 다시 낸 기록(`fixtures/s2/runs/a_<id>.run.jsonl`, 계획 1.3절의 `a_pass` … `a_sim_lost`, OD-1 (a), W-5), 그 대화록(`hbs_wire.md` 21절), 그리고 2단계 기준 실행의 다이제스트 파일 `fixtures/s2/digests/runs.txt`다. 입력은 `fixtures/s1/project/**` 그대로다(프로젝트 파일이 없다).

**기록 아홉.** 저마다 1단계 기록(`fixtures/s1/runs/<id>.run.jsonl`)에서 아래만 다르다. 그 밖의 줄은 바이트로 같다.

| id | 줄 | 1단계와 다른 것 |
|---|---|---|
| `a_pass`, `a_fail_current`, `a_fail_teardown`, `a_limit_static`, `a_foreign_setpoint`, `a_nothing`, `a_no_verdict`, `a_sim_lost` | 1단계와 같다(32, 37, 40, 3, 13, 2, 13, 11) | 머리 |
| `a_peer_faults` | 42(1단계 41) | 머리, 그리고 첫 테스트의 `leave` 앞에 엔진이 놓는 `main.off` 한 줄(`n` 6, 그 뒤의 `n`은 하나씩 밀린다) |

- **머리**(`hbs_cli.md` 20.8절). `registry`는 레지스트리 내용 다이제스트 `registry.txt`의 `registry std`(`sha256:99db3013…`, 프로젝트 파일 없이 std 팩만 고른 레지스트리. 1단계 머리의 `registry`는 타입 집합 다이제스트였다, `hbs_cli.md` 20.15절의 12). `input_digest`는 `runs.txt`의 `run a_<id>`. `inputs`의 `type`은 2단계 `supply.type.toml`(`std.txt`의 `sha256:9325d513…`) 하나다: `board_a`의 역할은 `main` 하나다(A11). `packs`는 `std` 0.3.0(`registry.txt`의 `pack std 0.3.0`, `product`) 하나이고 `flags` 뒤, `source` 앞에 선다(계약 변경 S3-CS가 제자리에서 다시 냈다. 그 전에는 `std` 0.2.0 `product_unverified`와 사용자 자리 `not_read`였다). 프로젝트 자리의 항목은 없다(프로젝트가 없다). 팩이 단위를 선언하지 않아 `units`가 없고, 선택과 이미지도 없다. `dut`, `sim_model`, `roles`와 나머지 입력은 1단계 그대로다.
- **`a_peer_faults`의 해제**(`hbs_engine.md` 16.10절의 H2, 16.5절의 읽기 8). 2단계 `supply@1`은 `on`과 `off`를 쌍 `output`으로 선언한다. 첫 테스트 "Output is switched on and left on"은 6행의 `main.on`을 놓지 않으므로, 엔진이 테스트 끝에 역할의 안전 동작으로 놓는다: `{"k":"action","n":6,"step":<첫 테스트의 enter 단계(3행, file, test:1)>,"verb":"main.off","t":[0,0],"clock":"virtual","outcome":"done","release":"engine","source":"simulated"}`. 그 테스트의 흐름(`ran_to_end`)과 끝 안전화의 줄은 그대로다: 재생 상대의 각본이 끝 안전화에서 `commanded` 거짓과 `on`을 답한다(1단계 그대로). fold는 그 테스트에 `engine_released`를 세운다(6.5절, 판정과 종료 코드는 그대로). 계획의 경고는 6행 `main.on`의 `left-held`다(`hbs_plan.md` 4.13.4).
- **다른 여덟에 해제가 없는 까닭.** `limit_static`과 `nothing`은 아무 테스트도 돌지 않는다. `main.on`을 쓰는 다른 테스트는 모두 `teardown`에서 `main.off`로 놓거나(`pass`, `fail_current`, `fail_teardown`, `no_verdict`, `foreign_setpoint`. `foreign_setpoint`의 `on`은 가드에서 거부되어 보유도 없다), 포트를 잃어 놓을 길이 없다(`sim_lost`: 5.8절과 16.5절의 읽기 6대로 그 뒤에 줄이 없다).
- **2단계의 다른 규칙이 이 줄을 바꾸지 않는 까닭.** 가드의 실제 한계(`hbs_engine.md` 16.11절의 4)는 묶음과 쌍둥이 정격(30 V, 5 A)의 교집합이고, `board_a`의 묶음(`rail.vbat`의 16 V, 3 A, 하한 6 V)이 더 좁아 거부와 하한 노트의 `limit`과 `bound`가 1단계 그대로다(`a_foreign_setpoint`, `a_no_verdict`). 부르는 멤버(`set`, `on`, `off`, 레벨 읽기 넷)는 그룹에 들지 않는다. 엔진은 계획의 실효 주기로 표본 순간을 정하지 않는다(`hbs_engine.md` 16.5절). 쌍둥이 규칙(`current > $ocp`)은 0.25 A에서 서지 않는다. 경고(`needs-hold`, `energize-unset`, `left-held`)는 기록 줄이 아니다.
- **`err`**는 이 기록의 일이 아니다(S2-N16b가 고정한다). 1단계의 기대(`hbs_cli.md` 10절)에 2단계 검사의 경고(`hbs_plan.md` 4.13.4: `pass`, `fail_current`, `fail_teardown`, `sim_lost`의 `needs-hold`, `foreign_setpoint`의 `energize-unset`, `peer_faults`의 `left-held`)가 더해진다. 2단계에는 레지스트리 문제의 줄(사용자 자리를 읽지 않음)도 더해졌고, 계약 변경 S3-CS 뒤로는 사용자 팩이 없는 PC에서 그 줄이 없다(`hbs_cli.md` 20.9절).

**`fixtures/s2/digests/runs.txt`.** LF, BOM 없음, ASCII, 끝 줄바꿈 하나. 첫 줄 `hbs-digests 1`, 그다음 블록 스물이다. 블록은 `registry.txt`의 꼴이다(`hbs_files.md` 29.4절): 줄 `sha256:<16진수 64자>`, U+0020 둘, 이름표, 그 뒤에 U+0020 둘로 시작하는 해시한 글의 줄들. 둘째 칸은 경로가 아니라 이름표다.

| 이름표 | 해시한 글 | 값을 인용하는 것 |
|---|---|---|
| `run <id>`: `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `demo_fan`, `demo_fan_limit` | 16.5절의 실행 입력 다이제스트의 글(`hbs_files.md` 29.3절) | 그 기록 머리의 `input_digest`, `run_input_digest_<id>()` |
| `run a_<id>`: `a_pass`, `a_fail_current`, `a_fail_teardown`, `a_limit_static`, `a_foreign_setpoint`, `a_nothing`, `a_no_verdict`, `a_peer_faults`, `a_sim_lost` | `fixtures/s1/runs/digest_texts/run_<id>.txt`의 `test`, `dut`, `sim` 줄과 `registry <registry std>`. `a_pass`와 `a_sim_lost`는 같은 글이다(1단계처럼 같은 입력) | 그 기록 머리의 `input_digest` |
| `types ecu_a`, `types rig_a`, `types board_a` | 그 프로필로 도는 실행이 시뮬레이터에 주는 타입 파일의 줄 `type <타입 id> <파일 다이제스트>`, 바이트 차례(`hbs_wire.md` 20.3절) | 대화록 `initialize`의 `manifest_sha256`(양쪽): 예제의 여섯과 `sim_streams`, `demo_fan`, `a_<id>` 여덟 |

- 값은 해시한 글을 꾸러미 worktree의 `target\` 아래 파일에 써서 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 셌고 같았다. `a_pass` `819d9885…d2`, `a_fail_current` `4655860c…64`, `a_fail_teardown` `f2a6d741…2d`, `a_limit_static` `93320466…ca`, `a_foreign_setpoint` `817bb79b…16`, `a_nothing` `ec768484…bc`, `a_no_verdict` `4f375c57…20`, `a_peer_faults` `2b25bd95…46`, `a_sim_lost` `819d9885…d2`. `types board_a`는 `b7a3def220029fe85b60c970574ced5704cd52d2bda8d95e608e32cdeeb26a91`다.
- 1단계 `fixtures/s1/digests/runs.txt`와 `digest_texts/`는 1단계 기록의 것으로 그대로 남는다(`fixtures/README.md` 2단계 절의 덧붙임 5: 얼린 1단계 기준).

판정 30.3에서 같은 std 0.3.0의 기술 바이트를 고쳐 2단계 머리 17개, 대화록 16개와 다이제스트 파일 4개를 다시 냈다. 다이제스트 블록은 들여쓰기 두 칸을 제거한 각 줄과 끝 LF를 UTF-8로 이어 SHA-256으로 센다. 제품 실행 파일을 거치지 않고 Node.js `crypto.createHash("sha256")`로 `registry.txt`, `demo.txt`, `runs.txt`의 각 블록과 대조한다.

**만든 방법.** 1단계 기준은 손으로 쓴 것이다. 그 위에 이 절이 정한 바뀜(머리 멤버 셋과 `packs`, `a_peer_faults`의 해제 한 줄과 `n`)만 꾸러미 worktree의 `target\` 아래 작은 스크립트(커밋하지 않았다)가 줄마다 글로 바꾸어 적었다. 제품 코드를 부르지 않았다. 시험은 다른 길(`serde_json`으로 1단계 줄을 읽어 바꾼 뒤 다시 쓴 바이트)로 같은 줄을 짓고 견준다. 계약 변경 S3-CS의 재발행도 같은 방법이다: 머리의 다이제스트 값과 `packs`만 글로 바꾸었고, 새 다이제스트는 `registry.txt`, `demo.txt`, `runs.txt`의 블록을 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 센 값이다(`fixtures/README.md` 2단계 절의 덧붙임 7).

**시험.**

- `hbs_wire/tests/reissues/`: 기록마다 머리가 1단계 머리에 위의 바뀜만 한 것이고(값은 `registry.txt`와 `runs.txt`에서 읽는다. 2단계 `supply.type.toml`의 다이제스트는 `types board_a`의 `type supply@1` 줄에서 타입 id로 찾는다: 옮겨 둔 경로를 글로 적지 않는다, `fixtures/README.md` 덧붙임 1, 검토 F42), 나머지 줄이 1단계 줄과 바이트로 같다. `a_peer_faults`의 해제 줄과 그 자리(첫 테스트의 `main.on` 뒤, `leave` 앞)와 단계. `runs.txt`의 블록이 이름표의 차례대로 있고, 열일곱 기록(16.5절의 여덟과 `a_<id>` 아홉)의 머리가 그 블록의 값을 인용하며 해시한 글이 머리의 `inputs`(타입 파일 밖)와 `registry`다. `types` 블록의 파일 다이제스트가 그 프로필 기록의 `type` 입력이고 대화록이 그 값을 인용한다. 대화록은 `hbs_wire.md` 21절.
- `hbs_cli/tests/run_digests/`: 블록마다 값이 해시한 글의 SHA-256이고(`hbs_files::digest`), `run` 블록의 글이 그 실행이 읽는 파일(테스트 파일, 프로필 사슬, 모델, 목록의 프로필)의 다이제스트와 레지스트리 내용 다이제스트(`registry.txt`, `demo.txt`)로 지은 글이며 값이 `run_inputs_digest`이고, 행 j1의 여덟은 `run_input_digest_<id>()`와 같다. `types` 블록이 그 타입 파일의 `registry_digest`다.
- 잡는 변이는 각 시험의 주석에 있다. 변이 여덟(머리의 `registry`를 1단계 값으로, 해제 줄의 `release` 빼기, 본문 값 하나, `a_sim_faults`의 메서드를 되돌리기, 열기 답의 정격, `runs.txt`의 해시한 줄 한 자리, 대화록의 타입 집합을 1단계 값으로, `a_peer_faults`의 호출 번호)을 넣어 저마다 하나 이상의 시험이 잡는 것을 보고 되돌렸다.
- 구현 꾸러미가 닫는 것: S2-N12는 이 기록의 모든 줄이 읽히고 같은 바이트로 쓰인다는 것(1단계의 `events_<id>()`가 본문의 타입 있는 꼴이다), S2-N11은 fold(`a_peer_faults`의 `engine_released`. `tests/part_b/`의 `the_reissued_peer_faults_record_shows_the_release_of_its_first_test`가 1단계 `events_peer_faults()`에 그 해제 줄을 손으로 넣어 본다), S2-N16b는 `hbs run`이 낸 기록이 `mask_header` 뒤에 이 기록과 같고 머리의 다이제스트가 `runs.txt`의 값이라는 것과 각 실행의 `err`이다.

## 17. 계약 29c의 넓힘, 둘째 (꾸러미 S2-C3의 29c 단위)

꾸러미 S2-C2의 보고와 그 판정이 꾸러미 S2-C3에 넘긴 계약 29c의 넓힘이다(S2-C 결정 23절의 3, 5, 6, 24절의 9, 10). 2절의 `// 29c(S2-C3)` 표시가 그 표면이다.

- **표면.** 새 타입: `UnknownUnit`, `LineValue`, `LineQuantity`, `LineLimitNote`(4.5절), `RunSelection`, `ImageRef`(4.2절). `Header`에 `selection`, `images`. `hbs_wire::device::ValueKind`에 `Path`, `Role`(`as`의 `path`, `role`, `hbs_wire.md` 18절).
- **모양이 바뀐 것(W-3).** 값 자리의 타입: `ActionEvent::args`, `ReadEvent::args`, `IterInfo::vars`, `StreamItemLine::Understood::data`는 `Vec<(Name, LineValue)>`, `ReadValue::value`, `LetEvent::value`, `LimitRefusal::Incomparable::got`는 `LineValue`, `VerdictEvent::value`는 `Option<LineValue>`, `LimitRefusal::Negative::got`는 `LineQuantity`, `ActionEvent::below_min`은 `Vec<LineLimitNote>`, `LimitRefusal::AboveMax`와 `RefusedDiagnostic::exceeded`는 `LineLimitNote`다. `Header`에 두 멤버. 이 단위가 하류의 리터럴을 기계적으로 맞췄다(동작과 기대는 그대로, 값은 모두 `Known`, 선택은 비고 이미지는 없다):
  - `hbs_engine` src: `run.rs`(동작 줄의 인자와 `below_min`, 읽은 값), `judge.rs`(판정의 값), `guard.rs`(거부 항목). 엔진은 자기가 가진 `Value`, `Quantity`, `LimitNote`를 `From`으로 싼다.
  - `hbs_engine` 시험: `tests/guard`, `tests/lines`, `tests/steps`의 기대 리터럴과 견줌.
  - `hbs_cli` src: `run.rs`의 머리 리터럴(`selection`, `images`는 빈 것이고 계약 50이 채운다)과 거부 진단의 `exceeded`.
  - `hbs_wire`: `line_read.rs`, `line_write.rs`(18절), 시험 `tests/generated`, `tests/lines`, `tests/widened`의 리터럴.
  - `hbs_run_store`: 시험 `tests/append`의 값 리터럴.
  - 이 크레이트의 fixture(`build.rs`, `builders.rs`, `scenarios.rs`, `variants.rs`)와 시험(`tests/builders`, `tests/later_forms`, `tests/spelling`, `tests/support`)의 리터럴. 빌더의 인자는 그대로다(11.2절).
- **진짜인 것.** `From` 셋, `LineValue::known`, `LineQuantity::known`, `RunSelection::is_empty`. `as`의 일곱 철자 표(`hbs_wire`. S2-N12가 `unit`을 더해 여덟이다, 4.5절).
- **이 단계에 없는 것.** `selection`, `images`, `as`가 붙은 값, `UnknownUnit`의 바이트(쓰기와 읽기. S2-N12가 닫았다: 이 판은 쓰고 읽는다, 4.5절). 머리의 두 멤버를 채우는 규칙과 본문(계약 50, S2-N16b). `Value::Unit`의 기록 철자(14절의 39. 결정 31절의 10이 `as` `unit`으로 정했고 S2-N12가 쓰고 읽는다, 4.5절).
- **고친 앞 단계의 시험.** 1단계와 1부의 시험은 위의 리터럴(W-3)만 바뀌었고 기대는 그대로다. 2부의 시험 하나의 기대가 바뀌었다: `hbs_wire/tests/bundle_b`의 `log_levels_and_value_kinds_are_closed_tables`가 `ValueKind`의 표를 다섯으로 박아 두고 `path`와 `role`을 철자가 아닌 글로 들었다. 지시(결정 23절의 5)가 그 두 철자를 더하게 했으므로 표를 일곱으로 바꾸고, 철자가 아닌 글의 목록에서 둘을 빼고 `Path`, `image`, `unit`을 넣었다.
- **판.** `RECORD_VERSION`, `PROTOCOL`, 기준 파일의 판 줄은 오르지 않는다(OD-9, ADR 0028 E). 1단계 기록의 바이트는 모두 그대로다: 새 멤버는 선택 멤버이고 1단계의 값은 모두 `Known`의 양과 낱말이다.
- **`MAX_SCOPE_DEPTH`.** 값은 64 그대로이고, 가장 깊은 계획과의 셈을 14절의 38에 적었다. 64는 `repeat-limit`이 펼친 계획의 반복 깊이를 셀 때만 가장 깊은 계획보다 얕지 않고, 계약 25가 그렇게 센다(`hbs_plan.md` 4.10절의 12, 결정 31절의 9).

## 18. 계약 29c의 넓힘, 셋째 (꾸러미 S2-C3 행 j0)

꾸러미 S2-C 결정 34절의 1, 2, 9, 10이 계약 29c에 준 것이다. 행 j1이 `s2_flash`, `pair`와 채널이 없는 역할을 여는 기록을 쓰기 전에 그 줄의 꼴과 철자를 정한다. 2절의 `// 29c(j0)` 표시가 표면이다. 엔진 쪽의 규칙(언제 어느 줄을 쓰는지)은 `hbs_engine.md` 16.9절, 16.11절, 16.12절, 호스트 쪽은 `hbs_cli.md` 20.7절과 20.8절이다.

### 18.1 줄의 꼴

4.2절의 표와 4.1절의 규칙에 더한다. 새 멤버는 적은 자리에 오고, `?`는 4.1절의 규칙이다. 1단계와 앞의 넓힘의 기록에는 이 멤버가 하나도 없으므로 그 바이트는 그대로다.

| `k` | 바뀐 것 | 타입의 필드와 규칙 |
|---|---|---|
| `refused` | `diagnostics` 뒤에 `refusals`? | `Refused::preflight`. 사전 점검(계약 25의 `preflight`)이 거절한 실행이다. 항목 {`kind`, `subject`, `in`?, `line`?, `column`?, `range`?}마다 거절 하나, 사전 점검의 차례다(`PreflightRefusal`). `kind`는 `hbs_plan::PreflightKind::as_str`의 철자(`image-missing` 따위, `hbs_plan.md` 6.3절), `subject`는 거절이 이름 짓는 것(역할, 멤버, 이미지)이다. `in`, `line`, `column`, `range`는 함께 있거나 함께 없다: 거절이 테스트 파일의 줄을 가리키면(`Refusal::source`) 그 파일의 다이제스트와 그 줄 범위의 시작 위치와 범위, 가리키지 않으면(프로필의 이미지, 쌍둥이가 없는 타입) 넷 다 없다. 자리를 지어내지 않는다. 사전 점검의 거절에는 `severity`와 `layer`가 없다: 사전 점검은 계획의 검사 층(`syntax`, `structure`, `binding`)이 아닌 다른 단계이고(설계 1장의 규칙 3), 멤버 `refusals`가 그 단계를 말한다. 그 줄의 `stage`는 `preflight`이고 `diagnostics`는 `[]`다: 거부하는 진단이 있는 계획은 사전 점검에 오지 않는다(`hbs_plan.md` 6.1절). 정적 검사의 거부도 같은 `stage`를 쓰므로 그 낱말은 두 단계를 가르지 않는다(묶음 B 동결의 이름 붙인 한계 8, 4.2절의 `refused`). 주석(`notes`, `dut-model-missing`)은 거절이 아니고 이 줄에 없다 |
| `fault` | `kind` +1 | `identity_mismatch`: 신원 확인이 보드가 그 프로필의 것이 아님을 보였고 실행이 멈췄다(`hbs_engine.md` 16.11절의 7). `detail`이 없고 `at`과 `clock`은 엔진 시계다. 두 값은 그 앞의 거부된 `action` 줄이 지닌다. 그 뒤의 테스트와 파일에는 줄이 없다 |
| `safe_plan` | `detail` 뒤에 `nothing`? | `SafePlanEvent::nothing`. 항목이 없는 안전 계획의 까닭(OD-64 (a)): {`reason`: `position`, `position`: 프로필이 준 위치의 이름}(위치가 보내는 것이 없다, 디버거의 `leave`), {`reason`: `none_declared`}(타입에 안전 상태가 없다). 항목이 있는 계획에는 없다 |
| `action` | `error` +5와 그 멤버 | 2단계 가드의 거부(`hbs_engine.md` 16.11절). `group_not_offered`: `group`(그 멤버의 능력 그룹 이름). `outside_region`: `region` [{`from`, `first`, `last`}](영역 밖의 주소 인자마다, 그다음 이미지 구간마다. `from`은 `arg:<이름>`, `first`와 `last`는 양 끝을 포함한 주소이고 4.5절의 주소 값이다: `{"value":"<십진 글>","as":"address"}`. 같은 줄의 `args`에 선 주소와 한 철자다(검토의 F32). 주소 인자는 두 끝이 같다). `image_unavailable`: `image` {`from`, `name`?, `cause`}(`name`은 쓴 경로가 그 값인 `[image]` 항목의 이름이고 그런 항목이 없으면 없다. `cause`는 `ImageCause`의 철자). `identity_mismatch`: `identity` {`check`, `field`, `expected` [값], `got` 값}(`check`는 프로필 `[identify] check`에서 그 조건의 자리, 1부터. `expected`는 조건이 견주는 값들을 조건이 쓴 차례로: `OP 값`이면 하나, `in 낮은 .. 높은`이면 둘. 연산자와 읽기는 프로필의 것이다). `identity_unverified`: `identity` {`check`, `cause`}(`cause`는 `IdentityCause`의 철자. 가드가 그 신원 읽기를 거부했으면 `read_refused`, 19절). 값은 4.5절의 철자다. **꾸러미 S2-N14 수정 회차가 하나를 더했다**(꾸러미 S2-C 결정 47절의 C9): `arg_unfit`: `refusal` [{`from`, `got`}](값이 그 매개변수가 선언한 타입이 아니거나 선언한 범위(`Param::range`, 양 끝 포함) 밖인 인자마다, 인자 차례로. `from`은 `arg:<이름>`, `got`은 호출이 가진 값 그대로이고 4.5절의 값이다. 멤버 이름 `refusal`, `from`, `got`은 `limit_refused`의 것과 같고 새 멤버 이름은 없다. 항목이 없는 `arg_unfit`은 쓰지 않는다. 엔진 쪽 규칙은 `hbs_engine.md` 16.11절의 4) |
| `read` | `cause` +1, `outcome` +1 | `cause`는 `identity`를 더한다: 가드가 `destructive` 호출 앞에 `[identify]`의 조건마다 하는 읽기이고, 단계는 그 동작의 것이며 그 동작 줄 앞에 온다. `outcome`은 `refused`를 더한다(`ReadEvent::outcome`이 `ActionOutcome`이다): 가드가 거부한 읽기(능력 그룹, 읽기 인자의 한계)이고 `t`, `clock`, `values`가 없으며 `outcome` 뒤에 거부된 `action` 줄과 같은 `error`와 그 멤버(`refusal`, `precondition`, `group` 따위)가 온다. `effect_refused`이면 그 멤버는 `action` 줄처럼 `detail` {`kind`: 효과 등급의 철자}다(4.6절). 그 `detail`은 상대가 말한 것이 아니므로(`ReadEvent::detail`은 `None`이다) 다른 거부의 읽기에는 `detail`이 없다(꾸러미 S2-C 결정 44절의 C2). 거부된 읽기가 사전 조건 읽기나 신원 읽기이면 뒤의 동작 줄의 원인은 `read_refused`다(19절) |

**채널이 없는 장치의 채널**(꾸러미 S2-C 결정 34절의 1). `per_channel = false`인 타입(std의 `console`, `can`, `debugger`, `raw`, 데모의 `fan`)의 장치는 채널이 하나이고 그 이름은 끝점 id다. 그래서 `safe_plan`의 `plan[].channel`, `safe`의 `channels[].channel`, `end_state`의 `channel`은 그 이름(시뮬레이터에서 `twin`, `hbs_sim.md` 21.2절)이다. 줄의 꼴은 그대로이고 철자 표도 그대로다: 채널은 받은 글이다.

### 18.2 fold

6.4절과 같다. 원인이 `identity`이거나 결과가 `refused`인 `read`는 S2-N11이 접는다: 다른 읽기처럼 그 줄의 교환이고, 거부된 읽기는 `done`으로 끝나지 않은 읽기다(`hbs_engine.md` 16.11절의 "읽기의 거부"). 나머지는 1단계 규칙으로 이미 접힌다: 둘째 묶음의 거부로 끝난 `action`은 `done`으로 끝나지 않은 동작이고(테스트는 그 문맥의 오류), `identity_mismatch`의 고장은 `faults`에 들어 종료 2이고, 사전 점검의 거절을 실은 `refused`는 `refused`가 참이고 종료 2이며, `nothing`은 결과를 바꾸지 않는다. 신원 불일치로 돌지 않은 테스트는 결과에 없다(선택이 뺀 테스트처럼, 8절의 4).

### 18.3 이 단계에 없는 것과 S2-N12

- 바이트(S2-N12, `hbs_wire.md` 19절). S2-N12가 닫았다: 이 판의 `encode_line`과 `decode_line`은 거부된 읽기, `refusals`, `nothing`, 둘째 묶음의 거부를 18.1절의 꼴로 쓰고 읽는다. S2-N12 전에는 `encode_line`이 그것을 `Unencodable`로 거절했고, `decode_line`은 `refusals`와 `nothing`을 모르는 멤버로 알렸으며 `read`의 `outcome` `refused`와 둘째 묶음의 `error` 철자는 그 멤버의 `WrongType`이었다. 새 라벨 철자 둘(`read`의 `cause` `identity`, `fault`의 `kind` `identity_mismatch`)은 이 크레이트의 표로 지금 쓰고 읽는다(15절의 "넓힌 라벨" 그대로).
- 그 줄을 쓰는 엔진(S2-N14)과 호스트(S2-N16b).

### 18.4 모양이 바뀐 것(W-3)과 하류에서 맞춘 곳

- `Refused`에 `preflight`, `SafePlanEvent`에 `nothing`, `ReadEvent::outcome`이 `LineOutcome`에서 `ActionOutcome`으로. `RefusalError`, `FaultKind`(둘 다 `#[non_exhaustive]`)에 갈래, `ReadCause`(닫힌 표)에 `Identity`.
- 맞춘 곳(동작과 기대는 그대로, 1단계의 값은 모두 빈 목록, `None`, `ActionOutcome::Issued`): 이 크레이트의 fixture(`build.rs`, `builders.rs`, `scenarios.rs`, `stage2.rs`, `variants.rs`. 빌더 `read_event`와 `refused`의 인자는 그대로이고 빌더가 싼다), 시험(`tests/builders`, `tests/properties`, `tests/support`, `tests/verdicts`, 그리고 `tests/steps`의 `ReadCause` 표에 `Identity`), fold(읽기의 결과 견줌), `hbs_wire`의 읽기와 쓰기(18.3절)와 시험 `tests/lines`의 한 줄, `hbs_engine`의 `src/run.rs`(읽기 줄과 안전 계획 줄)와 시험 `tests/surface`의 한 견줌, `hbs_cli`의 `src/run.rs`(`refused` 줄)와 시험 `tests/scenarios/peer.rs`의 한 견줌.
- 시험 `tests/record_answers/`(행 j0): 새 거부 철자가 서로와 앞의 넷과 다르다, 새 표가 닫혀 있다, 신원 읽기와 거부된 읽기는 `NotInThisStage`다(S2-N11이 본문의 시험 `the_identity_read_and_a_refused_read_fold_as_reads_of_their_test`로 바꿨다: 다른 읽기처럼 접힌다), 둘째 묶음의 거부는 테스트의 오류이고 종료 2다, 신원 불일치의 고장은 종료 2다(그 앞의 테스트가 통과해도), 사전 점검이 거절한 실행은 `refused`이고 종료 2다(자리 없는 거절도), 보내는 것이 없는 안전 계획은 결과를 바꾸지 않는다.

### 18.5 정한 것

주도 세션이 확인했다. 2, 4, 5, 6행은 S2-C 결정 57절이 확인했고, 1행은 꾸러미 S2-C 결정 39절의 8(`fix.md`의 C16)이 받아들였다: 그 꼴이 결정 34절의 9를 대신한다. 3행은 결정 44절의 C2, 7행은 결정 34절의 1, 8행은 결정 34절의 10이다.

| # | 정한 것 | 결정이 말한 것 |
|---|---|---|
| 1 | 사전 점검의 거절은 `refused` 줄의 둘째 목록 `refusals`이고 항목은 `kind`, `subject`, 자리(있을 때)다. 층과 심각도는 없다: 목록이 단계를 말한다. 자리가 없는 거절은 네 자리 멤버가 모두 없다. 결정 39절의 8이 받아들였다 | 결정 34절의 9(결정 39절의 8이 이 꼴로 고쳤다): "give the refused line's diagnostic a layer and kind spelling for preflight and say what stands when a `Refusal` has no source". `hbs_schema::Layer`는 닫힌 셋(`syntax`, `structure`, `binding`)이라 사전 점검의 층을 그 안에 짓지 않았다. 계획의 진단(`diagnostics`)에 사전 점검의 거절을 섞으면 그 항목이 요구하는 입력, 위치, 범위, 층, 심각도를 지어내야 한다 |
| 2 | 그룹 없음 `group_not_offered`(`group`), 영역 밖 `outside_region`(`region`의 목록), 이미지 사실 없음 `image_unavailable`(`image`, 원인 셋), 신원 불일치 `identity_mismatch`(`identity`: 조건의 자리, 필드, 견주는 값들, 읽은 값), 신원 확인 불가 `identity_unverified`(`identity`: 조건의 자리, 원인 여덟) | 결정 34절의 2: "the error spellings and members of the stage-2 guard refusals (no group, outside the region, no image fact, identity mismatch with both values, identity not verifiable with its cause)". 설계 7장: "두 값을 기록한다". 조건의 연산자와 읽기 인자는 프로필(기록의 입력)에 있어 다시 적지 않았다 |
| 3 | 거부된 읽기는 `read` 줄의 결과 `refused`이고 `action`과 같은 `error`와 멤버를 쓴다(`effect_refused`이면 `detail` {`kind`}) | 결정 34절의 2: "a refused read". `effect_refused`의 `detail`은 결정 44절의 C2가 본문대로 정했다 |
| 4 | 신원 읽기의 원인은 `identity`이다 | 결정 34절의 2: "the identity read and its cause" |
| 5 | 신원 불일치가 실행을 멈춘 것은 고장 줄 `identity_mismatch`다 | 결정 34절의 2: "the line that says a run stopped on an identity mismatch". 새 줄 종류 대신 고장 줄을 쓴 것은, 그것이 테스트가 아니라 실행이 멈춘 까닭이고(OD-31의 `fault`), fold가 이미 고장을 종료 2로 접기 때문이다 |
| 6 | 보내는 것이 없는 안전 계획의 까닭은 `nothing` {`reason`, `position`?}이다 | 결정 34절의 2("the lines `s2_flash` needs")와 행 i1의 요청 3, OD-64 (a): "the `safe_plan` line names the role and the declared position as the reason". `s2_flash`의 `probe`(`leave`)가 이 줄을 쓴다 |
| 7 | 채널이 없는 장치의 채널 글은 끝점 id다 | 결정 34절의 1 |
| 8 | 5.4절에 `credit_exceeded`, `subscription_unknown`, `stream_budget` | 결정 34절의 10 |

## 19. 꾸러미 S2-C3의 수정 회차 (꾸러미 S2-C 결정 39절)

꾸러미 S2-C3의 검토(`9af6608`)가 낸 결함과 계약의 문제 가운데 이 계약에 닿는 것을 결정 39절이 판정했고 `fix.md`가 적었다. 이 절은 그 회차가 기록 쪽에서 한 것이다. 2절의 `// 29c(수정)` 표시가 표면이다. 판정은 결정의 것이고, 철자와 꼴은 이 회차의 읽기다.

### 19.1 표면, 기준, 글

- **가드가 거부한 읽기의 원인**(검토의 F8). `PreconditionCause`와 `IdentityCause`에 `ReadRefused`(`read_refused`)를 더했다. 동작의 사전 조건 읽기나 신원 읽기를 가드가 거부하면(능력 그룹, 읽기 인자의 한계, `hbs_engine.md` 16.11절의 "읽기의 거부") 그 동작은 `precondition_unverified`나 `identity_unverified`로 거부되고 원인은 `read_refused`다. 앞의 원인은 모두 장비, 어댑터, 링크, 값의 것이라(`read_rejected`는 장비나 어댑터의 거부) 누가 거부했는지를 틀리게 말했다. 무엇을 거부했는지는 그 앞의 `read` 줄(결과 `refused`)이 지닌다. 엔진 쪽의 글은 `hbs_engine.md` 6.2절의 표와 16.11절이다. 두 표는 닫힌 표이고 `#[non_exhaustive]`가 아니며, 다른 크레이트가 갈래마다 `match`하지 않으므로 하류의 맞춤은 없다.
- **호스트가 넘기지 않은 워터마크**(`fix.md`의 C10, B16 "recorded and not used"). `StreamEvent::through`가 `Option<LineThrough>`다. `Understood { ns, clock }`은 앞의 `(Nanos, ClockName)`이고 줄의 `through`다(바이트 그대로). `Raw { ns, clock }`은 호스트가 엔진에 워터마크로 넘기지 않은 것(`hbs_cli.md` 21.3절의 5: 이 판이 모르는 시계 철자, 메시지 수준의 모르는 멤버)이고 줄의 `through_raw` [ns, 글]이다(4.2절). 모르는 시계는 라벨이 될 수 없으므로(4.3절) 그 글을 그대로 지닌다. 하류에서 바뀐 곳은 없다: `hbs_wire`의 시험이 짓는 사건 줄은 `through: None`이다. 엔진이 그것을 받는 자리는 행 r3이 더했다(19.2절). 그 줄을 쓰는 본문은 S2-N16b와 S2-N14, 바이트는 S2-N12다.
- **`refused` 줄의 진단 데이터**(`fix.md`의 C3, 결정 39절의 2, 행 r3). `RefusedDiagnostic::about: Option<RefusedAbout>`(19.2절). 하류에서 맞춘 곳: `hbs_wire`의 기록 읽기(`about: None`, 세 멤버는 모르는 멤버로 알린다)와 쓰기(`Some`이면 `Unencodable`, 8절. 그 회차의 판이다: S2-N12가 세 멤버를 쓰고 읽는 본문으로 바꿨다, 19.2절), `hbs_cli`의 `refused` 줄(`src/run.rs`의 `refused`가 데이터마다 채운다, `hbs_cli.md` 6.1절의 8), 이 크레이트의 fixture 빌더 넷과 그 시험. G 차선 크레이트는 이 타입을 쓰지 않는다.
- **기준 기록 둘의 바이트와 타입 있는 꼴.** `suite.run.jsonl`의 `n` 27(23행 `never`)에 `notes` [`stimulus_unconfirmed`](`fix.md`의 C1, 16.2절). `stream_faults.run.jsonl`의 `n` 34(다섯째 step의 `expect`)에 `through` 3 000 000 000(검토의 F36, 16.5절의 읽기 4). 두 기록의 줄 수, 판정, 결과 fixture, 종료 코드는 그대로다. 실행 입력 다이제스트(`runs.txt`)는 테스트 파일, 프로필, 모델, 레지스트리의 것이라 그대로이고, 기록 파일 자신의 다이제스트를 인용하는 곳은 없다.
- **변형 줄 셋.** `fixtures/s2/runs/variants.lines`의 `n` 54(`through_raw`), `n` 55(`read_refused`), `n` 56(진단 데이터 셋, 행 r3), 그리고 `line_variants_b()`의 같은 자리(16.5절).
- **글.** 4.5절의 쓰기(F19: 빈 기호), 14절의 29와 38, 17절(F20: `MAX_SCOPE_DEPTH`의 이유 하나), 18.1절의 `region`(F32), 4.2절의 `subscribe`, `event`, `resource`의 `reading`(F33, `hbs_engine.md` 16.1절에 맞춤), `src/fixtures/stage2.rs`의 모듈 주석(F34), 16.5절의 읽기 12(F35), 16.3절의 셋째 step의 한계(F37), 16.3절의 일곱째 step(F38), 6.3절의 규칙 5(C14), 18.5절의 1(C16), 16.4절의 2(C17).
- **F39.** 16.6절의 `run a_<id>` 줄임 아홉과 `types board_a`, 16.5절의 값 여덟과 `s3_cycle`·`demo_fan_limit`의 해시한 글은 `fixtures/s2/digests/runs.txt`와 같다. 꾸러미 S2-C3m의 `b809c98`이 다이제스트를 다시 내며 맞췄고, 이 회차는 줄마다 다시 견주었다.

**시험.**

- `tests/record_answers/`의 `a_read_the_guard_refused_is_a_cause_of_its_own`(사전 조건 원인 여덟이 저마다 한 철자이고 `read_refused`가 두 표에서 같다)과 `the_tables_row_j0_added_are_closed`의 신원 원인 아홉. 잡는 변이: 빠지거나 틀린 `read_refused` 행, 다른 원인과 겹친 철자.
- `tests/stage_two_runs/`의 `the_notes_of_a_verdict_line_are_in_both_forms`(줄의 바이트가 지닌 `stimulus_unconfirmed`의 수가 타입 있는 꼴의 주석 수와 같고, 주석이 있는 줄은 `suite` 27, `stream_faults` 41, `demo_fan` 19다). 잡는 변이: 한 꼴에만 있는 주석, 다른 줄의 주석.
- `tests/stage_two_runs/`의 `every_armed_event_observer_carries_the_watermark_of_its_stream`(기준 기록에서 장벽이 무장한 사건 관찰자의 판정 줄 열넷은 장벽이 `done`이든 아니든 `through`가 있다. 이 시험은 규칙이 아니라 기준 여덟의 성질을 본다: 규칙은 4.2절의 `verdict`와 꾸러미 S2-C 결정 47절의 5(C2)이고, 장벽 자신의 워터마크 위의 것이 없으면 `through`가 없다). 잡는 변이: 거부된 장벽의 줄에서 빠진 `through`.
- `tests/stage_two_records/`의 변형 줄 시험: 줄 수 57, `through_raw`의 시계 글이 어느 라벨의 철자도 아니고, `read_refused`의 원인과 진단 데이터 셋(목록의 프로필의 한계, `safe_order`, `file`)이 든다. 잡는 변이: 빠진 변형 줄, 다른 갈래로 바뀐 데이터.
- `hbs_engine/tests/steps/stage_two.rs`의 `the_stage_two_records_name_places_of_their_plans`는 두 쪽을 본다(행 r3이 둘째 쪽을 더했다): 주석이 있는 판정 줄의 계획 자리가 미확인이고(`plan_suite()`의 23행 `stimulus_unconfirmed`), 미확인 자리에서 통과한 `never`(와 감시의 부재)의 판정 줄은 주석을 지닌다(`hbs_engine.md` 16.4절의 E7). 잡는 변이: 다른 줄의 주석, `events_suite()`의 `n` 27에서 빠진 주석. 손으로 적은 줄 목록인 위의 `the_notes_of_a_verdict_line_are_in_both_forms`는 두 꼴이 같은 줄에 주석을 지니는지 본다.
- `hbs_wire/tests/record_answers/`의 `the_data_of_a_refusing_diagnostic_is_s2_n12s`(행 r3): 데이터를 지닌 진단은 세 갈래 모두 쓰이지 않고(`Unencodable`), 세 멤버를 붙인 `refused` 줄은 앞과 같은 값으로 읽히며 멤버마다 모르는 멤버의 경로가 하나다. 잡는 변이: 데이터를 바이트에서 빠뜨리고 쓰는 쓰기, 멤버를 알리지 않고 먹는 읽기. 그 회차의 판의 시험이다: S2-N12가 본문의 시험 `the_data_of_a_refusing_diagnostic_is_written_after_its_note_and_read_back`(세 꼴을 손으로 쓴 바이트로 쓰고 읽는다)으로 바꿨다(`hbs_wire.md` 19.3절).
- `hbs_cli`의 `run::tests::a_refused_line_keeps_the_data_of_its_diagnostic`(행 r3): 데이터의 갈래마다 `exceeded`와 `about`. 잡는 변이: 빠진 프로필이나 이름이나 파일, 바뀐 두 이름, 지어낸 `about`.

### 19.2 `refused`의 진단 데이터와 넘기지 않은 워터마크

이 둘은 수정 회차의 앞 행(기록 단위)이 꼴을 정했고, 마지막 행 r3이 타입과 하류를 한 커밋에서 더했다(공개 구조체의 필드는 `hbs_wire`와 `hbs_cli`의 리터럴과 함께 더해야 컴파일된다).

- **`refused` 줄의 진단 데이터**(`fix.md`의 C3, 결정 39절의 2). 진단의 데이터(`hbs_schema::DiagnosticData`, 계약 25)를 거부의 항목이 지닌다. 꼴은 이렇다: 항목의 `exceeded`?(지금 그대로) 뒤에 `profile`?, `safe_order`?, `file`?(4.2절의 "계약 29c가 넓힌 줄").
  - `Limit(note)`: `exceeded`(지금 그대로).
  - `Profile { profile, limit }`: `profile`(그 프로필의 이름), 그리고 `limit`이 있으면 `exceeded`(그 한계 노트).
  - `SafeOrder { profile, role }`: `profile`과 `safe_order`(차례가 든, 프로필에 없는 이름이나 차례가 빠뜨린 역할. 계획 글이 쓰는 낱말과 같다, `hbs_plan.md` 5절).
  - `File { input }`: `file`(그 파일의 다이제스트 글, `in`과 같은 꼴).
  - `None`: 넷 다 없다.
  - 타입: `RefusedDiagnostic`에 `about: Option<RefusedAbout>`, `pub enum RefusedAbout { Profile(Name), SafeOrder { profile: Name, name: Name }, File(Digest) }`(`#[non_exhaustive]`가 아니다, 2절). `exceeded`는 그대로 한계 노트이고 `Limit`과 `Profile`의 `limit`에서 온다.
  - 결정의 글은 `Profile` 데이터만 들지만 이 꼴은 `SafeOrder`와 `File`도 싣는다: 같은 회차의 C5와 C2가 `safe-order-unknown`(오류)과 `role-conflict`(오류)에 그 데이터를 주었고, 그 진단이 거부한 실행의 기록에서 모르는 이름과 앞 파일이 빠지면 정직성 규칙 2를 어긴다(검토의 계약의 문제 3이 든 예가 `safe-order-unknown`이다). 주도 세션이 확인했다(19.3절의 9, 꾸러미 S2-C 결정 40절: 셋으로 넓힌 것을 받아들였다).
  - 채우는 쪽: 호스트(`hbs_cli`의 `refused`, `hbs_cli.md` 6.1절의 8)가 진단마다 데이터를 옮긴다.
  - 바이트: 세 멤버를 쓰고 읽는 본문은 S2-N12다. 이 판의 쓰기는 `about`이 `Some`인 항목을 `exceeded` 뒤의 그 멤버로 쓰고, 읽기는 세 멤버를 `about`으로 읽는다(`hbs_wire.md` 8절, 16절의 49). 그래서 그런 진단으로 거부된 실행의 기록은 그 데이터를 지닌 `refused` 줄과 꼬리로 덧붙는다(`hbs_cli.md` 6.1절의 8). S2-N12 전에는 쓰기가 그 줄을 `Unencodable`로 거절했고 읽기는 세 멤버를 모르는 멤버로 알리고 `about`을 `None`으로 두었다. 그래서 그때 그런 실행은 기록을 덧붙이지 못하고 그 저장소 오류로 멈췄다. 어느 판도 그 데이터를 뺀 줄을 쓰지 않는다. 1단계의 꼴로 쓴 입력에서는 그런 진단이 없다: 그 데이터를 내는 꼴(`duts` 줄, `$dut`, `call dut.`, 프로필의 `safe_order`, 시험 파일 둘)은 모두 2단계의 것이다. 기준은 변형 줄 `n` 56이다.
- **넘기지 않은 워터마크를 엔진에 주는 자리**(C10). 기록 줄은 엔진이 쓴다(3절). 그래서 호스트가 `LineThrough::Raw`를 엔진에 넘겨야 기록에 남는다. 엔진의 입력 `StreamBatch::through`는 `Option<LineThrough>`다(`hbs_engine.md` 16.1절, 16.24절의 6): `Understood`는 호스트가 읽은 워터마크(그 시계가 무엇이든, B15)이고 엔진은 실행 시계의 것만 센다(B16). `Raw`는 호스트가 워터마크로 넘기지 않은 것이고 엔진은 세지 않고 그 `event` 줄의 `through_raw`로 쓴다. 호스트 쪽 글은 `hbs_cli.md` 21.3절의 5다. 그 본문은 S2-N14(엔진)와 S2-N16b(호스트)다. 엔진 쪽은 꾸러미 S2-N14 행 r2가 채웠다: `Raw`는 세지 않고 그 `event` 줄의 `through_raw`로 쓴다(`hbs_engine.md` 16.27절).

### 19.3 정한 것

주도 세션이 확인했다(꾸러미 S2-C 결정 40절).

| # | 정한 것 | 근거와 계획·결정이 말한 것 |
|---|---|---|
| 1 | 가드가 거부한 사전 조건 읽기와 신원 읽기의 원인은 `read_refused`이고 두 표에서 같은 철자다 | 검토의 F8. `hbs_engine.md` 16.11절 "이 절의 모든 규칙은 이 문서의 글이고 S2-N14가 고르는 것이 아니다". 장비나 어댑터의 원인으로 쓰면 기록이 누가 거부했는지를 틀리게 말한다(정직성 규칙 1, 5) |
| 2 | 호스트가 넘기지 않은 워터마크는 `event` 줄의 `through_raw` [ns, 받은 시계의 글]이다(`LineThrough::Raw`). 넘긴 것은 앞의 `through` 그대로다. 넘기지 않은 까닭은 줄이 말한다: 시계 글이 이 판의 철자가 아니거나, 아니면 메시지 수준의 모르는 멤버이고 그때 항목은 모두 `raw`다 | `fix.md`의 C10: "버리는 워터마크는 기록에 남는다(B16 'recorded and not used'): 그 줄의 철자를 29c가 정한다". 4.3절: 모르는 철자는 라벨이 되지 않는다. 항목의 `raw`처럼 까닭의 낱말을 따로 두지 않았다 |
| 3 | 다시 읽어 같은 값이 되지 않는 `UnknownUnit`(쓰는 표가 가진 기호, 빈 기호)은 쓰지 않는다(`Unencodable`) | 검토의 F19. `hbs_wire.md` 8절의 "쓰지 않는 것". 같은 규칙이 `hbs_wire.md` 8절의 "쓰지 않는 것", 8.1절의 "표에 없는 기호", 16절의 35에 있다(같은 회차가 고쳤다) |
| 4 | `outside_region`의 `first`, `last`는 4.5절의 주소 값이다 | 검토의 F32: 한 줄 안에서 같은 주소가 `args`와 `region`에 다른 철자로 섰다. 바이트는 S2-N12다 |
| 5 | `subscribe`와 `resource`의 `reading`은 그 구독이 받는 사건 읽기나 `start`의 스트림의 이름이고, 스트림의 항목은 그 스트림이 `records`하는 읽기에 대 읽는다 | 검토의 F33. `hbs_engine.md` 16.1절(앞 단위가 고쳤다), 16.14절, `hbs_sim.md` H35·H41. `s3_cycle`의 `bus.log`가 그 기준이다 |
| 6 | 장벽만 `done`이 아닌 관찰자의 판정 줄은 그 스트림의 워터마크(`through`)를 지닌다. 구독이 `done`이 아니면 없다 | 검토의 F36. `hbs_engine.md` 16.13절의 "알면 `through`", B16 (c) |
| 7 | 신원 읽기의 인자는 조건이 쓴 인자와 타입이 선언한 기본값이다(16.5절의 읽기 12) | 검토의 F35. 결정 23절의 7, `hbs_sim.md` 13.14절의 3. 계약 29d의 글은 `hbs_engine.md` 16.11절의 "조건의 묶음"(행 r3) |
| 8 | 무게 있는 후보가 없고 미평가 줄이 있는 범위는 어느 층에서나 첫 미평가 줄의 판정이다. 판정 없음은 판정 줄이 없는 범위다. 이 판의 `fold`와 1단계 시험 둘은 앞의 답이었고 S2-N11이 넘김으로 맞췄다(6.3절) | `fix.md`의 C14, 결정 39절의 7 |
| 9 | `refused` 줄의 진단 데이터의 꼴(19.2절): `Profile`, `SafeOrder`, `File`의 셋을 싣는다. 이 판(S2-N12)의 쓰기와 읽기는 그 줄을 그 꼴로 쓰고 읽는다. S2-N12 전의 쓰기는 그것을 지닌 줄을 거절했고 호스트는 그 저장소 오류로 멈췄다 | `fix.md`의 C3, 결정 39절의 2(`Profile`만 들었다). 셋으로 넓힌 까닭은 19.2절 |
| 10 | 엔진은 넘기지 않은 워터마크를 `StreamBatch::through`의 `LineThrough::Raw`로 받는다. 기록의 꼴과 한 타입이다 | `fix.md`의 C10: "버리는 워터마크는 기록에 남는다". 기록 줄은 엔진이 쓰므로 엔진의 입력에 그 자리가 있어야 한다(19.2절, `hbs_engine.md` 16.24절의 6) |

### 19.4 정하지 않은 것과 다른 계약에 필요한 것

1. (닫힘) 판정 줄이 있으나 모두 `skipped`나 `no_verdict`인 범위(미평가 줄이 없다)의 판정(6.3절). C14는 미평가 줄이 있는 범위와 판정 줄이 없는 범위만 정했다. 꾸러미 S2-C 결정 40절의 5가 답했다: 미평가, 건너뜀, 판정 없음의 차례. S2-N11이 그대로 접는다.
2. (닫힘) `hbs_engine.md` 16.11절의 "조건의 묶음"이 기본값을 채우는 규칙을 적는다(행 r3, 16.5절의 읽기 12).
3. (닫힘) `through_raw`와 19.2절의 멤버는 `hbs_wire.md`의 8절(쓰지 않는 멤버의 목록)과 20.4절(대화록과 기록의 대응)에 섰다(행 r3). 새 기록 키 `through_raw`, `profile`, `safe_order`, `file`이 `tools/policy/wire-fields.txt`나 `wire-keys.txt`의 이름인지(묶음 B와 기록 B부의 "distinctive names")는 그 파일의 주인이 정한다(주도 세션에 요청했다). 주도 세션이 넷을 `wire-keys.txt`에 더했다(꾸러미 S2-C 결정 40절, 커밋 `1220610`).
4. 메시지 수준의 모르는 멤버 자신(이름과 값)은 기록에 남지 않는다: `event` 줄은 항목의 원문과 워터마크만 지닌다. C10은 그것을 남길지 말하지 않았고, 꾸러미 S2-C 결정 40절의 6이 정했다: 2단계에는 닿지 않는다(묶음 B를 말하는 것은 `hbs-sim.exe`뿐이고 그런 멤버를 보내지 않는다). 묶음 B 동결의 이름 붙인 한계 3이고, 닫는 것은 3단계 어댑터 계약이다. 바깥 팩 드라이버가 돌기 전에 닫는다(`hbs_wire.md` 14.1절).
5. (닫힘, FX-ENG2: `node_error` 줄. 기록 판 2 절 뒤의 FX-ENG2 절) 판정 줄이 없는 노드(`wait $d`, `repeat $n`)가 그 값 때문에 오류일 때 그 원인을 적는 줄이 없다: 기록에는 그 값을 채운 `let` 줄과 흐름 `stopped_on_error`만 남는다(`hbs_engine.md` 16.11절의 "인자가 아닌 자리의 실행 때 값", 16.26절의 요청 2, 16.31절의 요청 1). 2단계의 한계다(꾸러미 S2-C 결정 49절의 2). 묶음 B 동결의 이름 붙인 한계 9이고, 닫는 것은 3단계 기록 계약이다(arch-3과 함께, `hbs_wire.md` 14.1절).

### 19.5 표에 없는 기호의 단위 값 (꾸러미 S2-C 결정 42절의 2, 구현 꾸러미 S2-N12)

S2-N12의 첫 실행이 짚은 틈이다. 단위 기호의 값(`Value::Unit`, `as` `unit`)은 읽기 인자 `unit`의 값이라 `read` 줄의 `args`에 선다. 그 기호가 기록의 단위 표에 없으면(머리의 선언이 `with_units`에서 빠진 팩 단위) `LineValue`에 그 값을 지닐 갈래가 없어, 쓰는 쪽이 쓴 줄이 다시 읽히지 않았다(정직성 규칙 2와 같은 바이트의 틈). 주도 세션이 갈래를 더하게 했다. 계약 29c의 작은 바뀜이다.

- **표면(W-3).** `LineValue::UnknownUnitValue { symbol: String }`(2절). `LineValue`는 `#[non_exhaustive]`가 아니다. 그 열거를 갈래마다 `match`하는 곳은 `hbs_wire`(`src/line_write.rs`)와 이 크레이트의 시험 하나(`tests/stage_two_records/`의 `value_kind`)뿐이고 둘 다 같은 커밋에서 맞췄다. `LineQuantity`는 그대로다: 단위 값은 양만 서는 자리에 서지 않는다.
- **규칙.** 4.5절의 "단위 값". 양의 `UnknownUnit`과 같은 규칙이다: 빈 글이 아닌 기호를 쓴 그대로 지니고, 다시 읽어 같은 값이 되지 않는 둘(빈 기호, 쓰는 표가 가진 기호)은 쓰지 않는다. 바이트는 `hbs_wire.md` 8절, 8.1절, 16절의 56이다.
- **fold.** 값을 읽지 않으므로 그 값이 든 줄은 같은 결과로 접힌다(8절의 9와 같다).
- **기준.** 기준 기록과 `variants.lines`에는 그 값의 줄이 없다(기준 파일은 고치지 않는다). 그 줄은 `hbs_wire`의 시험이 손으로 쓴다(`tests/line_values/`).
- **시험.** `tests/line_values/`의 `a_value_the_writer_holds_is_known_and_a_kept_text_is_not`(그 갈래의 `known()`은 `None`이다. 잡는 변이: 그 갈래에 값을 지어 주는 `known`)과 `a_line_whose_value_keeps_its_text_folds_as_the_line_with_its_value`(그 값을 인자, 읽은 값, 판정의 값에 둔 `pass`가 `result_pass()`로 접힌다. 잡는 변이: 값을 읽는 fold).

## 20. 계약 53: 3단계 기록 (S3-C2a r1)

설계 7·8장, ADR 0032 K·U, N 계획 OD-29·60~68·85와 부록 1 R-6, 부록 3 X-2에서 온다. 판은 `RECORD_VERSION = 1` 그대로다. 아래는 타입·철자·읽기와 접기의 계약이다. 상태를 만드는 무장/가드/사다리는 계약 32a이고, 기록 타입으로 장비를 열거나 무장할 수 없다. 화면의 번역은 `ux.md` 3절을 쓴다.

### 20.1 머리와 기존 줄의 확장

선택 멤버는 없으면 쓰지 않는다. 옛 1·2단계의 머리와 줄은 바이트가 같다. 자세한 바이트 차례는 `hbs_wire.md` 26절이다.

| 자리 | 공개 타입과 값 | 뜻과 원천 |
|---|---|---|
| Header.arming | Option<Box<ArmingHeader>> | rehearsal, permit(선택 허가 id), fingerprint, jobs. 시뮬레이션에서 없음은 무장 해당 없음이다. 빈 허가나 가짜 Job 확인으로 대신하지 않는다 |
| ArmingHeader.jobs | Vec<JobCheck> | connection별 in_job, kill_on_close, breakaway가 각각 Result<bool, String>. 관측 실패는 원문 오류다. 직속 Job만 확인한 값이며 상위 Job의 증거가 아니다(계약 31) |
| Header.bench | Option<Box<BenchHeader>> | devices: Vec<DeviceIdentity>. 각 항목 device, state, expected: Vec<(Name,String)>, reported: IdentityReport |
| IdentityReport | NoQuery / Absent / Unreadable { raw } / Fields(Vec<(String,String)>) | 질의 없음·응답 없음·해석 실패 원문·필드 목록을 구분한다. 필드 순서와 중복도 보존한다 |
| RoleRef.verification | Vec<CapabilityVerification> | capability: Base / Group(Name) / SafetyEof, level: VerificationLevel. 빈 목록은 선언된 수준 없음이고 성공을 뜻하지 않는다 |
| Header.flags | 기존 Vec<String>, 알려진 RunFlag 두 값 | debug, manual_intervention. development는 없다. 모르는 문자열은 보존한다 |
| SafeChannelLine.reason, EndStateEvent.reason | Option<Detail> | 지령되지 않았거나 끝 상태를 확인하지 못한 이유. unsupported/rejected/device_rejected/io/world_error의 의미는 wire 24.2절. 응답 원문은 text, 없음은 None |
| StreamEvent.unknown_fields | Vec<UnknownMember { path, raw }> | 메시지 수준 미지 멤버의 경로와 값의 원문 JSON. 수신 순서, 공백, 중복 목록을 보존한다. 빈 목록일 때 멤버를 생략한다 |

`Header.target = Bench`, `RoleRef.driver`, `Header.clock`은 기존 자리다. 벤치 시각은 Engine/Adapter/Device 중 실제 원천의 이름을 붙이며 Virtual로 대신하지 않는다. `VerificationLevel`은 Declared(선언됨), SelfSimulated(자기 시뮬레이션과 일치) **둘뿐**이다. 어떤 값도 `--require verified`를 만족하지 않는다. 시뮬레이션 통과로 실장비 검증을 만들지 않는다.

신원 판정의 단일 소유자는 `hbs_bench::identity_state`와 `IdentityState`다. `IdentityLabel`은 그 네 결과를 기록에 옮기는 표식이고 별도 비교기가 아니다. 기록은 expected와 reported를 함께 지녀 없는 값, 중복, 불일치를 재확인할 수 있다. record의 정상 의존성에 bench가 없으므로 판정 타입을 다시 만들거나 의존성을 늘리지 않고 기록용 표식/원문만 둔다. NotDeclared·Unverifiable를 Matched로 대신하지 않는다.

### 20.2 새 줄과 철자

모든 시각은 Nanos와 ClockName의 쌍이다. until/deadline은 같은 시계의 절대 시각이다. 반복 갱신이나 keep은 새 줄이며 예전 줄을 덮지 않는다.

| EventBody | 본문 타입과 순서 | 접기에서의 뜻 |
|---|---|---|
| Arm | ArmEvent: state, reason?, at, clock | armed/refused/disarmed/kept. armed는 없는 이유를 만들지 않는다. 실제 무장 검사 상세가 있으면 reason의 kind=arming_checks와 text에 장비별 예산·검사 안 함·승인·without_watchdog 사실을 남긴다(32a 17.11, S3-C1b e의 작은 계약 변경). text는 상태를 해석하는 프로토콜이 아니다. refused/disarmed는 이유를 가진다. 거부/풀림의 논리는 32a |
| Pause | PauseEvent: action, at, until?, clock | paused/resumed/kept. paused/kept는 기한을 지니고 resumed는 기한 없음. 5단계의 가상 시계 시뮬레이션에서 paused는 기한 생략 가능(wire의 실행 디버그 제어 절). 창 안 정지의 판정 이유는 기존 PausedInWindow |
| Ladder | LadderEvent: connection, step, at, deadline?, clock, detail? | 안전 사다리의 실제 걸음. wait_t1/wait_t2는 기한을 적고, 모르는 결과는 unknown 그대로 |
| Connection | ConnectionEvent: connection, action, at, clock, detail? | 응답 없음, 연결 잃음, 다시 띄움, 다시 띄우지 못함을 구분. 판 5에서 사다리의 늦은 결과 넷(ENG-LATE) |
| ControlLost | ControlLostEvent: reason, step?, engine_release?, at, clock | EOF/심장박동 만료/출력 실패. step은 중단된 실행 위치다. 본문은 Aborted, 준비는 setup_failed와 Error, 정리는 cleanup_failed로 접고 검사 개수와 판정 줄을 만들지 않는다. 실행 위치가 없으면 step을 적지 않는다. 안전 순서의 원인이며 정지 성공을 뜻하지 않는다 |
| JournalFailure | JournalFailureEvent: device, detail, at, clock | 통전 기록부를 쓰지 못한 사실. FaultKind::JournalWriteFailed와 구분하여 장비와 원인을 남긴다 |
| NodeError | NodeErrorEvent: step, phase, cause, value? | 판정 줄 없는 wait/repeat/for_each의 오류. 위치와 기계적 원인 kind, 원문 text, 알고 있는 값만 적는다. 엔진이 쓰는 kind는 `value_unavailable`, `invalid_duration`, `invalid_count`다(기록 판 2 절 뒤의 FX-ENG2 절) |

| 타입 | 철자(순서대로) |
|---|---|
| VerificationLevel | declared, self_simulated |
| IdentityLabel | matched, not_declared, unverifiable, mismatched |
| ArmState | armed, refused, disarmed, kept |
| RevocationReason | fingerprint_changed, safety_requested, connection_lost, adapter_restarted, idle_expired, pause_expired, suspended |
| PauseAction | paused, resumed, kept |
| LadderStep | cancel, wait_t1, end_adapter, restart_safe_only, safe, wait_t2, unknown |
| ConnectionAction | unresponsive, lost, restarted, restart_failed. 판 5에서 restarted_late, restart_failed_late, ended_late, end_failed_late(사다리의 늦은 결과, 「기록 판 5」의 「ENG-LATE가 더한 것」) |
| ControlLoss | eof, heartbeat_expired, output_failed, protocol_fault(기록 판 2, FX-STOP) |
| NodePhase | wait, repeat, for_each |
| StageThreeDetail | received_message_lost, empty_subscription |
| RefusalStage의 추가 | static_check |
| FaultKind의 추가 | journal_write_failed |

**이름 붙은 한계 · 실장비 검증 수준(판정 83.1).** 현재 생산하는 능력별 수준은 위 표의 두 값이다. 다른 철자를 받은 화면은 FB-2에 따라 `이 버전이 모르는 값 {철자}`를 표시한다. `이 장비에서 읽기 검증`과 `이 장비에서 동작·안전 검증`을 기록하는 생산자가 생기는 단계에서 각 수준의 계약 철자, 실제 기록, 화면 대응을 같은 커밋으로 추가한다.

철자 표의 parse는 모르는 글에 None을 준다. Detail의 kind는 기존 열린 문자열이므로 원문을 잃지 않는다. received_message_lost는 **쓴 요청의 답을 기다리다가 받은 메시지 때문에** 포트를 잃은 경우다. 답 자체가 오지 않은 reply_lost와 다르다(R6). empty_subscription은 빈 subscription을 받았다는 원인이고 `text: ""`를 지어 넣지 않는다(R7). 유효하지 않은 다른 구독 문자열은 기존 subscription_unknown과 원문을 쓴다.

### 20.3 접기, 상한, 종료 코드

- `RecordFold::new(&Event) -> Result<RecordFold,FoldError>`는 첫 머리를 받는다. `push(&mut self,&Event)`는 다음 한 줄, `finish(self)`는 EOF를 받는다. 오류 뒤에는 중단한다. 열린 범위와 결과만 보관하고 전체 사건 목록을 복제하지 않는다. `fold(&[Event])`와 이 세 입구는 S3-N4r에서 같은 접기 핵을 쓴다.
- `MAX_RECORD_LINES: u64 = 1_000_000`. 머리/꼬리를 포함해 기록 파일마다, 첨부 파일마다 센다. 최대 줄 수까지 허용하고 다음 줄에서 `FoldError::TooManyLines { n, limit }` 또는 저장소의 TooManyLines가 난다. 26개 기존 기준보다 크면서 무한 입력과 결과 할당을 막는 유한 상한이다. 기록의 줄 바이트 한도와 범위 깊이 한도도 계속 적용된다.
- 쓰는 쪽 상한/쓰기 실패는 “기록을 쓸 수 없음”의 엔진 입력(HB-24)으로 이어진다. 줄을 버리고 실행을 계속하거나 꼬리를 덧붙여 완료로 만들지 않는다. 읽는 쪽은 이름 붙은 오류이며 부분 결과를 정상 결과로 내지 않는다. 찢긴 마지막 줄은 기존처럼 trailing과 미완이다.
- Arm/Pause/Ladder/Connection은 상태 사실이며 판정이나 통과를 만들지 않는다. ControlLost/JournalFailure는 원인을 보존하고, 그 때문에 미완인 기록은 계속 미완이다. NodeError는 해당 테스트/범위에 Error를 올리되 가짜 판정 줄이나 검사 개수를 더하지 않는다. 오류 원문은 기록 줄에 남는다.
- static_check는 정적 검사 거부, preflight는 사전 점검 거부다. 옛 `preflight`와 비지 않은 diagnostics는 바이트 그대로 읽고 정적 검사 거부로 해석한다. 원문 철자를 재작성하지 않는다. 거부 종료는 기존처럼 2다.
- `FileResult.setup`/`teardown`: Option<Box<ScopeResult>>. 파일의 setup/teardown 루트, 안의 판정 줄과 자식 범위를 담는다. 없으면 None이며 빈 가짜 범위나 Pass가 아니다. r1에서는 기존 결과에 둘 다 None, N4r부터 실제 enter/leave에서 채운다.
- 판정 64 K1~K3. 기록이 미완이면 4다. 완료 기록의 미확인 끝 상태는 벤치·연습이면 4, 시뮬레이션이면 2다. 머리의 대상과 arming.rehearsal을 따른다. 안전 지령 답과 독립적으로 사용 가능한 확인 읽기가 안전을 보이면 확인됨이다. 위치 없는 control_lost도 실행 중단이며 정리·끝 안전 도중의 제어 상실도 2다. 앞의 4가 우선한다. 정리 중에는 기존 본문 판정을 보존한다.

### 20.4 단계 경계, 기준, 맞춤

r1은 위 타입·철자와 상수를 제공한다. S3-N4w가 새 종류·선택 멤버·flag·stage·fault·detail 철자의 encode_line/decode_line을 구현했다(wire 27절). S3-N4r가 접기와 저장을 구현하고 FoldError의 단계 오류를 없앴다(21절). 기존 A·B 기록의 바이트를 보존한다. 파일 준비·정리 루트는 계약 53대로 채우고 미확인 끝 상태의 종료 코드는 20.3절을 따른다. N4w는 variants.lines의 첫 세 머리에 누락된 필수 sim_model:null을 보정했다. 독립 값과 기존 머리 계약은 바뀌지 않는다.

S3-C2f r2가 `fixtures/s3/runs/variants.lines`를 손으로 쓴다. 첫 줄 `hbs-lines 1 record`, UTF-8/LF/BOM 없음, 빈 줄 없음, 마지막 LF 하나. 이후 한 줄당 사건 하나, n은 0부터 위치, source는 마지막이다. 위 새 종류와 각 선택 멤버·모든 닫힌 철자에 적어도 한 사례, 신원 네 상태와 원문/중복 값, Job 성공/실패, 무장 해당 없음/연습 표시, 미지 멤버와 지령되지 않은 이유를 담는다. 같은 자리의 타입 있는 사건은 fixtures 기능 뒤에 따로 손으로 쓴다. R8 정적 거부의 재발행과 R6 해당 사례 목록은 Step 0/부록 2를 따른다. 벤치 온전한 실행 기록은 S3-ON 소유다.

W-3: record의 fixture/builders와 기존 시험은 새 자리를 None/빈 목록으로 채웠다. wire의 읽기/생성 시험, engine/src/run.rs의 StreamEvent/SafeChannelLine/EndStateEvent와 줄 시험, cli/src/run.rs의 Header/RoleRef, cli/src/output.rs의 FileResult 시험을 맞췄다. FoldError를 빠짐없이 보는 속성 시험과 cli/src/text.rs의 StoreError/FoldError 표시·시험도 새 갈래를 안다. 1·2단계 바이트 fixture는 고치지 않았다.

### 20.8 가드의 정격 하한과 쓰기 폭 (S3-N2 작은 계약 변경)

- `LimitRule::BelowRatingMin` / `below_rating_min`과 `LimitRefusal::BelowRatingMin(LineLimitNote)`를 더한다. 장비 정격 하한 아래의 거부이고 `limit`은 `rating`, `bound`는 그 장비 하한이다. DUT 레일 하한 아래의 허용된 `below_min`과 다르다(판정 24.2). `above_max`와 같은 항목 멤버를 갖는다.
- `RefusalError::SpanUnavailable { from, got, cause }` / `span_unavailable`은 주소 쓰기의 전체 범위를 구할 수 없다는 거부다. `got`은 원래 주소 값, `from`은 `arg:<이름>`이다. `WriteSpanCause`의 철자는 `missing`(선언 없음), `zero`(폭 0), `overflow`(끝 주소 넘침)다. `span` 객체에 그 세 멤버를 순서대로 적는다. 모르는 폭을 1이나 0으로 바꾸지 않는다.
- `RegionNote.range`는 주소 쓰기에도 첫 주소와 마지막 주소를 모두 담는다. `last = first + bytes - 1`이며 이 전체 범위가 단일 허용 영역 안에 있어야 한다. 18.1절의 두 끝이 같다는 옛 주소 인자 설명을 이 규칙으로 대체한다.
- 손 기준 `fixtures/s3/runs/guard-refusals.lines`(판 `hbs-lines 1 record`)과 `fixtures::guard_refusals`는 두 형태를 독립적으로 적었다. 기존 단계의 기준 바이트는 고치지 않는다.

### 20.9 정리 전체 기한의 기록 (S3-N2 작은 계약 변경)

`NodePhase::Teardown`의 철자는 `teardown`이다. 정리 범위의 절대 기한이 만료하면 아직 남은 정리 노드의 step으로 NodeError를 쓰고 `cause.kind = teardown_expired`, 값 없음으로 남긴다. 이 사건은 그 정리 범위의 실패이며 몸통 검증을 통과로 바꾸지 않는다. 계약 53 손 기준 `variants.lines`의 n=42와 독립 Rust 값이 이 모양을 보인다. 계약 33c의 node_error 코덱은 같은 phase 철자 표를 쓴다.

## 21. S3-N4r 구현과 검증

- `fold`는 첫 머리로 RecordFold를 만들고 나머지를 push한 뒤 finish한다. RecordFold는 머리나 Event 목록을 보관하지 않고 열린 범위와 결과, 다음 번호와 첫 오류만 가진다. 처음 오류 뒤 push와 finish는 같은 오류다. 상한 다음 줄은 내용·번호를 접기 전에 TooManyLines다. 그 안의 검사는 기존 판/번호/원천/꼬리/자리/깊이 순서다.
- 상태 관측 줄과 머리의 추가 메타데이터는 판정을 만들지 않는다. NodeError는 단계 경로의 열린 범위에 실패한 교환과 같은 Error 후보를 주되 판정 줄과 검사 개수를 만들지 않는다. 준비와 정리 문맥의 기존 깃발 규칙도 그대로다. 원문 상태와 원인은 사건/저장 바이트에 남고, 집계가 이를 해석한 다른 상태를 만들지 않는다.
- 파일 루트도 ScopeResult 하나를 만든다. 자기 판정 줄과 자식 결과를 보존하고 EOF에서 열려 있으면 Error다. 파일의 준비·정리 깃발과 엔진 해제 규칙은 바뀌지 않는다. 같은 입력의 같은 파일 루트를 두 번 열면 결과의 Option 하나로 표현할 수 없어 Misplaced로 거부한다. 앞 루트를 덮어 지우지 않는다. 준비와 정리의 도착 순서는 제한하지 않는다.
- 기존 독립 결과 fixture의 suite(7·11행), pair(a:4·8행, b:5·8행), demo_fan(5·9행)에 실제 파일 루트를 손으로 채웠다. 모두 판정 없음이며 사건 바이트·테스트 판정·검사 개수·종료 코드는 바꾸지 않았다. part_b 시험의 두 파일 결과 기대도 루트와 실제 판정 줄을 손으로 명시했다.
- `tests/incremental/`은 모든 기존 타입 기준과 각 접두, 새 타입 변형과 고정 씨앗의 잘못된 입력까지 통째/흐르는 결과를 대조한다. 상태 사실, 정적 거부와 옛 철자, journal 고장, NodeError의 문맥, 벤치 끝 상태 우선순위, 마지막 허용 줄과 오류 후 중단을 각각 단언한다. 파일 읽기의 26개 동결 바이트 대조는 run_store의 같은 이름 시험이 맡는다.
- 메모리 시험은 시험 전용 System 할당기 위임 계수로 원천이 다음 줄을 내기 전에 앞 사건의 큰 원문 할당과 그 복제본까지 해제됐는지 본다. 시계·IO·별도 스레드·외부 의존성은 쓰지 않는다. 파일 루트의 자식·판정 줄 보존, 중복 루트 거부, 열린 루트의 Error도 별도 시험이다.

기록과 첨부의 한 줄은 끝 LF를 포함해 `hbs_record::MAX_RECORD_LINE_BYTES`(4 MiB)까지다. 256 KiB RPC 원문에서 제어 문자가 JSON 이스케이프로 여섯 배까지 늘어날 수 있다. 쓰기는 한도를 넘는 줄을 추가하기 전에 기록 실패를 낸다. 읽기는 한도보다 한 바이트까지만 더 읽고 초과한 줄을 거부한다. LF가 없는 마지막 줄은 번호와 원문 바이트를 담은 오류다.


### 테스트 시작 전 무장 거부의 접기와 종료 코드 (판정 48)

테스트가 한 번도 시작되지 않았고 마지막 무장 사건이 refused면 접기 결과는 그 사건과 원래 reason을 지닌다. 실행 요약이 장비·한계의 상세와 함께 까닭을 보인다. 종료 코드 표에서 미완 또는 미확인 채널의 4가 먼저이고, 그 뒤 이 무장 오류는 2다. 실행 중 해제와 뒤에 테스트가 시작된 기록은 기존 규칙으로 접는다.

## 코드 명령이 남기는 값

command_value 줄은 step, command, label, value, 선택 사항 origin, at, clock을 담는다. at은 호스트가 받은 엔진 시각이다. host.record 주석은 팩이 준 값으로 origin이 없다. command.run의 출력은 선언의 이름과 타입, 단위, 출처 상한을 확인한 뒤 기록한다. 원천은 실행 기록 작성자가 붙인다. 이 줄 자체에는 판정이 없다.

대화형 벤치 실행 준비에서 장비를 구동하기 전에 세션이 거부한 경우에는 `RefusalStage::BenchSession`과 `BenchRefusal { kind, detail }`을 보존한다. 이때 정적 진단과 사전 점검의 거절은 빈 목록이다. 기록의 바이트와 닫힌 이유 표는 `hbs_wire.md` 31.1절에 있다.

### 수동 조작 기록

수동 사건은 원래 실행 줄이 없고 역할·동사 또는 읽기·인자·호출 위치·결과와 시계를 가진다. 수동 동사의 지령 이전에 기록을 받아야 한다. 응답과 확인한 읽기는 실제 결과에 맞춰 뒤에 남긴다. 쓰기 실패는 장비 호출을 막고 안전 순서를 거친다. 진행 중인 실행에서 실제 수동 변경을 접수한 사실은 덧붙인 수동 사건에서 수동 개입으로 표시한다. 유휴 변경은 전용 실행 머리의 플래그에도 남긴다. 관측만 한 수동 읽기와 변경은 별개다.

수동 기록의 종류는 `manual`이다. 순서대로 `session, revision, halted_token?, role, reading|verb, args?, effect, at, clock, outcome`을 적는다. 정지 토큰이 없으면 유휴 조작이다. 요청이 가드를 통과해 전송을 준비하면 `outcome=requested`를 먼저 저장한다. 결과는 같은 요청의 역할·멤버·위치와 실제 시각을 가진 뒤 사건이다. 가드 거부는 `outcome=refused`와 기존 action 거부 구조를, 링크의 결말은 기존 LineOutcome과 detail을 쓴다. 실제 읽은 값은 step 없는 read 사건의 `cause=manual`과 반환된 필드·출처·시계·시각에 남긴다. 수동 조작을 테스트 줄이나 판정 수로 세지 않는다. [수동 사건 손 기준](../../fixtures/s5/control/manual.lines)

직접 선택한 끝점의 유휴 기록은 manual_session 종류의 공유 입력 하나에 연결 때 확정한 ManualBinding 본문을 UTF-8로 보존한다. 기록의 입력 이름은 manual-session.json이다. 입력 묶음 다이제스트에는 기존 유휴 묶음과 이 입력이 모두 들어간다. SHA-256에 넣는 글은 두 줄이며, 첫 줄은 base와 기존 묶음 다이제스트, 다음 줄은 manual_session과 이 입력 다이제스트다. 각 이름 뒤에는 공백 하나가 오고 각 줄은 LF로 끝난다. 수동 세션 한계와 DUT 파일의 한계는 서로 다른 출처로 표시한다.

5단계의 머리 플래그 `development_pack`은 실행 입력에 선택된 개발 중 팩을 표시한다. 팩 id·판·내용 해시는 머리의 팩 목록에서 읽는다.

## 기록 판 2: 사람의 정지 (FX-STOP, FR 판정 D-1, FR-FNA-2·3, FR-FNB-13)

전체 검토 FR의 판단 D-1을 구체로 한 계약 변경이다. 정지한 실행이 통과·종료 코드 0으로 접히고 돌지 않은 테스트가 사라지던 것(FR-FNA-2), 정지 뒤 남은 판정 줄 때문에 꼬리까지 있는 기록을 접기가 거부하던 것(FR-FNA-3), 잘못된 제어 줄 하나를 `eof`로 적던 것(FR-FNB-13)을 고친다.

**판.** `RECORD_VERSION`은 2다. 쓰는 쪽(`hbs_cli`의 실행과 수동 기록)은 판 2를 쓴다. 접기는 판 1과 판 2를 모두 받는다(`RECORD_VERSIONS_READ`). 판 1 기록은 지금처럼 접힌다: 저장소의 기준 기록은 모두 판 1이고 바이트를 바꾸지 않았다(`hbs_record::fixtures::REFERENCE_RECORD`). 판 2에만 있는 줄과 철자(`stop`, `not_run`, `ControlLoss::ProtocolFault`)는 판 1 기록에 자리가 없다: `Misplaced`. 판 1 기록에 견주는 `hbs_cli` 시험은 머리의 `record` 한 멤버만 판 2로 바꿔 견준다(`fixtures/s7/stop/record-version.cases`, 손으로 씀).

**새 줄.** 멤버의 차례와 바이트는 `hbs_wire.md`의 FX-STOP 절이다.

| `k` | 멤버 | 타입과 뜻 |
|---|---|---|
| `stop` | `kind`, `step`?, `at`, `clock` | `StopEvent`. 사람이 정지를 요청했고 엔진이 받아들였다. `kind`는 `StopKind`: `stop`(첫 정지: 지금 동작의 끝이나 기한 뒤 정리), `second_stop`(두 번째 정지: 취소, 정리 생략). 디버그 Stop과 실행 정지가 같은 줄이다. `step`은 받아들인 때의 위치다: 준비·본문·정리에서 걷던 노드, 또는 watch를 무장하던 테스트. 그 밖(테스트 사이, watch를 닫는 중, 해제 중, 끝 안전화)에는 없다. `at`과 `clock`은 엔진 시계다 |
| `not_run` | `step`, `title`, `reason` | `NotRunEvent`. 실행이 고른 테스트가 정지 때문에 돌지 않았다. `step`은 그 테스트의 단계(`[file, test:<k>]`), `title`은 그 테스트의 제목, `reason`은 `NotRunReason`의 철자 `stopped`다. 이유이지 판정 낱말이 아니다: 그 테스트는 `미평가(정지)`다 |

**철자.** `StopKind`: `stop second_stop`. `NotRunReason`: `stopped`. `ControlLoss`에 `protocol_fault`를 더한다: 제어 쪽 입력은 열려 있는데 엔진 제어가 받을 수 없는 줄이 왔다(JSON이 아님, UTF-8이 아님, 줄 길이 넘침, 묻지 않은 응답, 프로토콜이 아닌 메시지). 진단 줄이 같은 고장을 통신 원문과 함께 말한다(`hbs_cli.md` FX-STOP 절). 쓰기 실패는 `output_failed`, 입력의 끝(EOF, 읽기 실패, 끝에서 잘린 마지막 줄)은 `eof` 그대로다.

**접기(6.5절 규칙 8을 정지에 넓힘).**

1. `stop` 줄은 머리와 꼬리 사이 어디든 선다. `step`이 있으면 열린 테스트나 파일 범위 안의 자리여야 한다. 그 자리는 줄의 자리이거나, 아직 들어가지 않은 `step`·`call`을 열려던 노드면 가장 가까운 열린 범위다(디버그 중단점이 그룹 호출 앞에 멈춘 경우). 같은 자리 규칙을 `control_lost`의 `step`에도 쓴다. 자리가 없으면 `Misplaced`다.
2. 준비나 본문의 정지는 그 테스트를 끊는다: 그 자리의 범위와 테스트에 `Aborted` 후보를 주고, `TestResult::stopped`에 그 정지의 종류를 둔다(테스트가 열려 있는 동안 준비나 본문에 온 마지막 정지). 파일 준비의 정지는 그 루트에 `Aborted`를 준다. 아무것도 실패하지 않았으므로 준비 실패나 파일 준비 실패를 세우지 않고 검사 수를 늘리지 않는다.
3. 그 뒤 엔진이 쓰는, 정지 때문에 돌지 않은 판정 줄의 `not_evaluated`는 준비 실패를 세우지 않는다. 아직 들어가지 않은 범위 아래의 그 줄은 실패가 없어도 가장 가까운 열린 상위 범위에 속하고 계획 경로를 지닌다(규칙 8, 판정 42의 꼴). 정리 문맥의 줄에는 넓히지 않는다. 그 줄의 이유는 `stopped`다(FX-ENG2, 아래 「정지의 미평가 이유」). 앞선 실패나 오류가 이미 멈추게 했으면 그 이유(`earlier_failure`, `earlier_error`)다. FX-STOP 때 쓴 `earlier_error`의 기록도 지금처럼 접힌다.
4. 정리 중의 첫 정지는 아무것도 끊지 않는다(정리는 이어진다). 정리 중의 두 번째 정지는 남은 정리를 건너뛴다: 정리 실패이고 `cleanup_failures`에 종류 `second_stop`으로 남는다. 본문 판정은 그대로다.
5. `not_run` 줄은 열린 범위 밖에서, 그 이유의 끝을 적은 줄 뒤에만, 테스트의 단계를 지닐 때만 선다. 이유 `stopped`는 `stop` 줄 뒤다. FX-ENG4가 정지 밖의 끝에 넓혔다(아래 FX-ENG4 하위 절). 그 밖은 `Misplaced`다. 접은 결과는 `RunResult::not_run`에 기록 순서로 있다. `RunResult::tests`에는 들어간 테스트만 있다.
6. `RunResult::stops`는 `stop` 줄을, `RunResult::node_errors`는 `node_error` 줄을 기록 순서로 지닌다(결과 줄이 위치와 원인을 보이도록, FR-GAP-7). 노드 오류의 판정 규칙은 그대로다(20.3절).
7. 종료 코드: `stop` 줄이 하나라도 있으면 2다(7절 2행). 미완이나 미확인 끝 상태의 4가 먼저다.

**엔진이 쓰는 것**(`hbs_engine.md` FX-STOP 절). 정지를 받아들이면 `stop` 줄. 정지가 끊은 부분은 남은 판정 줄의 미평가(`stopped`, FX-ENG2)와 `stopped_on_error` 흐름. 걷기가 정지로 끝날 때 아직 들어가지 않은 선택 테스트마다 `not_run` 줄(현재 파일의 남은 테스트, 그 뒤 파일의 테스트). `duts`·`needs`로 건너뛰는 테스트는 지금처럼 건너뜀(`enter`와 `leave`)이다. 파일 준비를 정지가 끊으면 그 파일의 테스트는 파일 준비 실패가 아니라 `not_run`이다.

**정하지 않았던 것(FX-ENG4가 닫음).** "안전 상태로"(`SessionControl::Safety`)는 사람의 정지 줄이 아니다. 그것과 제어 상실, 포트 상실, 만료로 끝난 실행의 남은 선택 테스트에도 `not_run` 줄이 있다: 아래 FX-ENG4 하위 절.

**시험.** `tests/stop/`(접기의 사례, 판 1의 자리 없음, 철자), `hbs_wire`의 `tests/stop_lines/`(손 바이트), `hbs_engine`의 `tests/stage_three/fx_stop.rs`와 `tests/debug/`(엔진이 쓰는 줄), `hbs_cli`의 `src/run.rs` `stop`(명령줄과 재생 상대, 결과 줄과 내보내기), `tests/fx_stop/`(엔진 모드, 실제 시뮬레이터의 디버그 Stop, 잘못된 제어 줄).

### 정지의 미평가 이유와 판정 줄 없는 노드의 오류 (FX-ENG2, FR 판정 96의 D-1, FR-FNA-4)

**철자.** `not_evaluated`의 이유에 `stopped`를 더한다(`hbs_schema::NotEvaluatedReason::Stopped`). 사람의 정지가 끊은 판정 줄이고, 그 앞에 실패도 오류도 없었다. 화면 글은 정지의 것이다: `미평가(정지)` / `Not evaluated (Stop)`.

**접기.** `not_evaluated`(`stopped`) 줄은 이 열린 테스트나 파일 범위의 준비나 본문을 끊은 `stop` 줄 뒤에만 선다. 그 자리는 위 규칙 3과 같다(들어간 범위의 줄은 제자리, 아직 들어가지 않은 범위의 줄은 가장 가까운 열린 범위에 계획 경로로). 값, 증거, 표본이 없고 `unrun`이 없다(정지는 실패한 줄이 아니라서 그것을 막은 줄이 없다). 정리 문맥에는 서지 않는다(첫 정지는 정리를 끊지 않는다). 그 밖은 `Misplaced`다: `stop` 줄이 없는 테스트, 판 1 기록(정지 줄이 설 수 없다), 정리, `unrun`이 있는 줄. 무게가 없고 준비 실패를 세우지 않는다.

**판정 줄 없는 노드의 오류.** `wait`, `repeat`, `for each`가 실행 때의 값 때문에 돌 수 없으면 엔진이 그 노드의 단계로 `node_error` 줄을 쓴다(20.2절 표의 `NodeError`). 원인의 `kind`는 셋이다.

| `phase` | `cause.kind` | `cause.text` | `value` | 때 |
|---|---|---|---|---|
| `wait`, `repeat`, `for_each` | `value_unavailable` | `$<이름>` | 없음 | 그 노드가 읽는 이름에 값이 없다: 그 `let`이 오류로 끝났거나 닿지 않았다(X3). `for each`는 값이 없는 첫 이름이다 |
| `wait` | `invalid_duration` | 없음 | 읽은 값 | 시간이 아닌 값(0보다 작은 시간 등). 깎지 않는다 |
| `repeat` | `invalid_count` | 없음 | 읽은 값 | 0부터 `MAX_REPEAT`까지의 정수가 아닌 횟수. 0이나 상한으로 바꾸지 않는다 |

판정 줄이 있는 노드는 그 판정 줄이 오류를 진다(지금처럼). `let`이 판정으로 값을 내지 못한 이름(실패)을 읽는 노드는 돌지 않고 줄이 없다: 그 실패가 이미 판정에 있다. 접기는 20.3절대로다: 본문에서는 오류, 준비에서는 준비 실패, 정리에서는 정리 실패(원인의 `kind`). 19.4절의 5(묶음 B 동결의 이름 붙인 한계 9)를 닫는다.

**시험.** `tests/stop/`의 `the_lines_a_stop_cut_are_not_evaluated_stopped_and_only_after_a_stop`. `hbs_engine`의 `tests/stage_three/fx_stop.rs`(정지가 끊은 들어가지 않은 step의 줄이 `stopped`), `tests/stage_two/fx_eng2.rs`의 `a_node_without_a_judging_line_writes_its_error`와 `tests/stage_two/slots.rs`의 `a_time_a_let_read_below_zero_is_the_nodes_error`.

### 모든 끝의 돌지 않은 테스트와 `let`의 원천 (FX-ENG4, FR 판정 96의 FX-ENG2 요청 1·3·7, FR-FNA-25)

판 2의 철자 표를 넓히는 작은 계약 변경이다. `RECORD_VERSION`은 2 그대로다. 판 1 기록에는 아래의 새 꼴이 설 자리가 없다(`Misplaced`).

**돌지 않은 테스트의 이유.** 선택한 테스트가 모두 돌기 전에 실행이 끝나고 기록부가 아직 쓸 수 있으면, 엔진은 들어가지 않은 선택 테스트마다 `not_run` 줄을 그 끝의 이유로 쓴다(`hbs_engine.md` 17.12.1절). 기록부 자체가 실패한 끝은 더 쓰지 않는다: 접기가 미완 기록으로 보인다(그대로). `NotRunReason`은 `#[non_exhaustive]`이고 철자는 이 차례다.

| 철자 | 끝 | 그 끝을 적은 줄 |
|---|---|---|
| `stopped` | 사람의 정지(FX-STOP) | `stop` |
| `safety_requested` | "안전 상태로"(`SessionControl::Safety`, 콘솔 창 닫기·로그오프·시스템 종료) | 없다(시뮬레이터에는 줄이 없다. 세션은 `arm` `disarmed`) |
| `control_lost` | 제어 쪽을 잃음 | `control_lost` |
| `port_lost` | 시뮬레이터의 포트나 세션의 접속점을 잃음 | `fault` `port_lost` |
| `idle_expired` | 무장한 세션의 유휴 한계 만료 | 없다(`arm` `disarmed`) |
| `pause_expired` | 일시 정지 한계 만료 | 없다(`arm` `disarmed`) |
| `safe_plan_unstored` | 실행에 필요한 안전 계획이 저장되지 않음 | 없다 |
| `suspended` | 호스트의 절전 | 없다 |
| `identity_mismatch` | 파괴적 호출 앞의 신원 불일치 | 없다(거부된 동작 줄과 `fault`) |
| `run_error` | 그 밖에 엔진이 만나 안전 순서로 실행을 끝낸 오류(통전 기록부 쓰기 실패, 끝나지 않은 코드 명령이나 수동 호출, 바뀐 접속, 무장 기한 등). 원인은 앞의 줄에 있다 | 없다 |

위 표의 "없다"는 FX-ENG4 때의 사실이다. 기록 판 3부터 그 끝들은 `run_end` 줄이 적는다(아래 「끝 자체를 적는 줄」, FX-END). 셋째 열이 `stop`, `control_lost`, `fault` `port_lost`인 셋이 `NotRunReason::has_own_line`이다.

**접기(규칙 5를 넓힘).** `not_run` 줄은 판 2에서, 열린 범위 밖에서, 테스트의 단계(`[file, test:<k>]`)를 지닐 때 선다. 그 끝을 적은 줄이 모든 기록에 있는 이유는 그 줄 뒤에만 선다: `stopped`는 `stop` 뒤, `control_lost`는 `control_lost` 뒤, `port_lost`는 `fault` `port_lost` 뒤. 나머지 이유는 줄이 따로 없는 끝이라 `not_run` 줄이 그 끝의 기록이다(FX-END 뒤의 엔진은 그 앞에 `run_end` 줄을 쓰지만, 그 전에 쓴 기록에는 없으므로 `not_run`은 `run_end` 없이도 선다). 그 밖은 `Misplaced`다. 결과는 `RunResult::not_run`이다.

**종료 코드(7절 2행).** `not_run` 줄이 하나라도 있으면 2다: 실행이 끊겼다(설계 7장의 `중단`). 미완이나 미확인 끝 상태의 4가 먼저다. 그래서 시뮬레이터의 "안전 상태로"가 남은 테스트를 두고 끝난 실행은 0이 아니다(FX-ENG4 전에는 0이었다).

**끊긴 파일 준비의 테스트.** 끝이 파일 준비를 끊으면 그 파일의 선택 테스트는 이렇다. 파일 준비가 앞서 실패했거나 그 끝이 기록에서 파일 준비의 실패면(제어 상실, 포트 상실, 신원 불일치: 접기가 파일 준비 실패로 읽는다) 지금처럼 파일 준비 실패(`enter`·`leave` `file_setup_failed`)다. 아니면(정지, 안전 상태로, 만료, 절전, 저장되지 않은 계획, 실행 오류) `not_run`과 그 끝의 이유다.

**`let`의 원천(FR-FNA-25).** `let` 줄은 그 값을 어디서 얻었는지를 셋 가운데 정확히 하나로 적는다(`LetSource`).

| 멤버 | `LetSource` | 뜻 |
|---|---|---|
| `reading` | `Reading { role, reading }` | 역할의 읽기(`<역할>.<읽기>`). 판 1과 같다 |
| `command` | `Command { command, output }` | `let x = call …`: 코드 명령의 선언된 출력 하나. `command`는 그 명령의 `command_value` 줄과 같은 철자의 id(`<이름>@<major>`), `output`은 출력 이름. 판 2 |
| `from` | `From(name)` | `let y = $x`: 다른 이름의 값을 옮긴 것. `$`가 없는 이름. 판 2 |

`origin`은 읽기와 코드 명령의 출력에는 언제나 있다. 이름 복사에는 그 이름이 지닌 출처이고, 그 이름이 출처를 지니지 않으면(계획이 적은 값을 도는 반복 변수) 없다. 이름 복사에는 증거 구간과 시계가 없다: 그 값의 시각은 옮겨 온 이름의 줄에 있다. 값이 없는 이름(오류로 끝났거나 닿지 않은 `let`)을 옮긴 `let`은 값이 없어 줄이 없다. 접기는 `let` 줄을 그 단계의 자리에 두고 판정하지 않는다(6.5절). 판 1 기록에서 `command`와 `from`은 `Misplaced`다. 화면 표시는 FX-UI2e다.

**사건 줄의 약한 항목(D-3을 넓힘, `hbs_engine.md` 16.4절 E8).** 기준 기록 `fixtures/s2/runs/stream_faults.run.jsonl`의 n 40, 41을 손으로 다시 썼다. 약한 출처의 맞는 항목이 이제 `expect`를 끝내지 않으므로 `never`(38행, 통과)와 `expect`(39행, 판정 불가(약한 근거), `through` 3.5 s)가 둘 다 창 끝에 줄 차례로 정해진다(n 40이 `never`, n 41이 `expect`). `events_stream_faults()`, `result_stream_faults()`도 같이 고쳤다. 다른 기준 기록의 바이트는 그대로다.

**시험.** `tests/ends/`(철자, 이유마다의 접기와 종료 코드, 줄이 없는 자리, `let`의 세 원천과 판 1의 자리 없음), `tests/stage_two_runs/`(`stream_faults`의 주석 줄 번호), `hbs_wire`의 `tests/end_lines/`(손 바이트), `hbs_engine`의 `tests/stage_three/fx_eng4.rs`와 `tests/stage_two/guard.rs`의 `a_mismatched_identity_leaves_the_later_tests_unrun`(엔진이 쓰는 줄, 접기, JUnit·CSV), `hbs_cli`의 `tests/fx_eng4/`(재생 상대의 포트 상실: 결과 줄, 종료 코드, 손 기준 `fixtures/s7/ends/port-lost.*`).

### 기록 판 3: 실행에 쓰인 절차 파일 (FX-GEN2, FR 판정 99의 D-22)

판단 D-22의 기록 몫이다. 계획은 실행 프로필의 사슬에서 `procedures`를 쓴 층마다의 절차 파일과 그것이 import한 파일의 줄을 돌린다(`hbs_plan.md` 4.10의 20). 판 2의 머리는 절차 파일을 하나(가장 가까운 층의 것)만 적어서, `hbs run`은 다른 절차 파일의 줄을 돌리는 실행을 멈췄다(기록에 없는 입력으로 돌지 않으려고).

**판.** `RECORD_VERSION`은 3이다. 쓰는 쪽(`hbs_cli`)은 판 3을 쓴다. 접기는 판 1, 2, 3을 모두 받는다(`RECORD_VERSIONS_READ`). 판 2에만 있는 줄과 철자는 판 3에도 선다(판 2의 규칙은 `record < 2`로만 막는다). FX-GEN2 때 새 줄과 새 멤버는 없었다(FX-END가 판 3에 `run_end` 줄을 더했다: 아래 하위 절). 판을 올린 것은 머리의 `procedure` 입력의 뜻이 바뀌었기 때문이다: 판 1·2의 머리에서 그것은 가장 가까운 층의 절차 파일 하나이고, 판 3의 머리에서는 실행에 쓰인 절차 파일 모두다. 판 2를 읽는 쪽이 판 3의 첫 `procedure`를 프로필의 하나뿐인 절차 파일로 읽지 않게 한다.

**머리의 `procedure` 입력**(`InputKind::Procedure`, `hbs_cli.md` 20.8절). 실행 프로필의 사슬에서 `procedures`를 쓴 층마다, 가까운 층부터, 그 절차 파일 하나, 각각 뒤에 그 import의 닫힘의 파일들(닫힘의 차례)이다. 항목마다 경로와 다이제스트가 있고, 실행 입력 다이제스트에 같은 차례의 `procedure` 줄로 든다(`hbs_files.md` 29.3절). 같은 파일이 두 층의 닫힘에 들면 든 자리마다 항목이다(`hbs_cli.md` 20.8절의 "같은 파일이 두 목록에 들 때").

**접기.** 판 1·2의 머리에 `procedure` 입력이 둘 이상이면 그 머리는 그 판에 자리가 없다: `Misplaced { n: 0 }`. 판 3에서는 몇 개든 받는다. 그 밖의 접기는 그대로다.

**판 1·2와 기준 기록.** 저장소의 기준 기록(판 1)과 판 2의 손 기록은 바이트를 바꾸지 않았고 지금처럼 접힌다(`tests/fold`의 판 1·2 사례, 판 1 기준 기록의 모든 시험). 판 1 기준 기록에 견주는 `hbs_cli` 시험은 머리의 `record` 한 멤버만 판 3으로 바꿔 견준다(`fixtures/s7/stop/record-version.cases`, 손으로 고침). 새 판의 손 기준은 `fixtures/s8/procedure_layers/layers.run.jsonl`이다: 잎과 부모가 각자 `procedures`를 쓰고 부모의 절차 파일이 공통 파일을 import한 사슬로 도는 실행의 기록(머리의 가릴 필드는 `*`, 다이제스트는 제품 코드 밖에서 해시).

**뿌리에서 쓴 경로의 표시(FX-MRG2 요청 1의 쓰는 쪽)는 FX-GEN2가 이 판에 넣지 않았다.** FX-CLI5가 판 3의 선택 멤버로 더했다(아래 하위 절).

**시험.** `tests/fold/mod.rs`의 `the_record_version_is_3_and_versions_1_and_2_are_still_read`, `only_a_header_of_version_3_names_more_than_one_procedure_file`, `a_header_of_another_record_version_is_refused`. `hbs_cli`의 `tests/fx_gen/fx_gen2.rs`의 `procedures`, `the_reference_record_of_version_3`.

#### 기록 판 3: 입력 경로의 종류 (FX-CLI5, FR 판정 96의 FX-GEN2 요청 1, FX-MRG2 요청 1)

판 3의 머리에 선택 멤버 하나를 더하는 작은 계약 변경이다. `RECORD_VERSION`은 3 그대로다(판 3은 아직 내보낸 적이 없는 판이다).

**고친 틈.** 머리의 입력 경로는 프로젝트 뿌리 안이면 뿌리에서 쓴 상대 경로이고 밖이면 받은 글 그대로다(`hbs_cli.md` 7.5절, FX-STOP). 글만으로는 어느 쪽인지 알 수 없다: 뿌리 밖에서 `other/x.hbt`로 받은 글은 뿌리에서 쓴 경로와 꼴이 같다. 그래서 읽는 쪽(결과 화면)이 기록과 문서를 대어 보지 못하는 경우가 남았다(FX-MRG2 보고의 남은 것 1·2).

**멤버.** 머리 `inputs`의 항목마다 선택 멤버 `path_kind`가 그 `path`가 무엇인지 말한다. 바이트의 자리는 `hbs_wire.md` 8절의 머리 행이다.

| 철자 | 뜻 |
|---|---|
| `from_root` | 실행의 프로젝트 뿌리에서 쓴 경로. 보통 이름을 `/`로 잇는다 |
| `as_received` | 실행이 받은 글 그대로. 그 파일이 뿌리 밖이거나 실행에 프로젝트가 없다 |

멤버가 없는 항목은 지금처럼 받은 글 그대로의 뜻이다(판 1·2의 모든 경로). 쓰는 쪽(`hbs_cli`의 `hbs run`, 엔진 모드의 실행, 수동 기록)은 모든 입력에 싣는다: 실행의 경로는 `run_inputs::header_path`가 정한 대로(`hbs_cli.md` 7.5절), 수동 기록의 경로는 모두 `as_received`다.

**타입.** `Header::path_kinds: Vec<Option<PathKind>>`는 `inputs`와 같은 자리의 멤버다. `None`은 그 항목에 멤버가 없음이다. 어느 항목에도 멤버가 없으면 빈 목록이다(판 1·2의 머리, 그리고 멤버 없이 지은 머리). 그 밖에는 항목마다 하나다. 읽는 쪽은 `Header::path_kind(index)`로 읽는다(목록 밖은 `None`). 이 꼴은 `InputRef`에 필드를 더하지 않으려고 고른 것이다: `InputRef`를 구조체 식으로 짓는 범위 밖 크레이트의 시험(`hbs_runs/tests`)이 깨진다. `hbs_wire`는 길이가 `inputs`와 다른 비지 않은 목록을 쓰지 않는다(`Unencodable`).

**접기.** 판 3에서 받는다. 판 1·2의 머리에 멤버가 하나라도 있으면 그 머리는 그 판에 자리가 없다: `Misplaced { n: 0 }`. 그 밖의 접기는 그대로다. 결과(`RunResult`)는 경로를 지니지 않는다: 읽는 쪽은 머리를 본다(화면은 FX-UI3).

**견줌.** 기준 기록을 견줄 때 `inputs[].path_kind`는 `inputs[].path`와 함께 `*`으로 가린다(`hbs_wire::record::MASKED_HEADER_FIELDS`, 위 「견줌」). 판 1 기준 기록에 견주는 `hbs_cli` 시험은 `record` 멤버를 바꾸고(`fixtures/s7/stop/record-version.cases`) 입력마다 가린 멤버를 더해(`fixtures/s7/paths/path-kind.cases`, 손으로 씀) 견준다. 판 3 기준 `fixtures/s8/procedure_layers/layers.run.jsonl`의 입력마다 가린 멤버를 더했다.

**손 기준.** `fixtures/s7/paths/paths.run.jsonl`: 뿌리 안의 테스트·프로필·모델(`from_root`)과 제품 자리의 타입 파일(`as_received`, 문서용 경로 `C:\EXAMPLE\…`)이 섞인 판 3 기록(머리와 꼬리).

**시험.** `tests/fold/mod.rs`의 `only_a_header_of_version_3_says_what_its_paths_are`. `hbs_wire`의 `tests/path_kinds/`(손 기준의 왕복과 접기, 멤버 없는 항목, 표 밖의 철자와 길이가 다른 목록, 가림). `hbs_cli`의 `run_inputs::tests::a_header_path_is_from_the_project_root_or_as_received`, `tests/headers`의 `every_input_says_whether_its_path_is_from_the_root_or_as_received`(실제 실행의 머리: 예제 프로젝트, 데모 프로젝트, 프로젝트 없는 1단계 실행).

### 끝 자체를 적는 줄 (FX-END, FR 판정 96의 FX-ENG4 요청 1)

판 3의 철자 표에 줄 종류 하나를 더하는 작은 계약 변경이다. `RECORD_VERSION`은 3 그대로다(판 3은 아직 내보낸 적이 없는 판이다). 판 1·2 기록에는 이 줄이 설 자리가 없다(`Misplaced`).

**고친 틈.** FX-ENG4 뒤에도 자기 줄이 없는 끝("안전 상태로", 절전, 유휴·일시 정지 한계 만료, 저장되지 않은 안전 계획, 신원 불일치, 실행 오류)이 마지막 테스트를 끊으면 남은 선택 테스트가 없어 `not_run` 줄도 없었다. 기록 어디에도 그 끝이 없었다: 끊긴 테스트는 `stopped_on_error`로 떠날 뿐이라 그 전까지의 판정 줄대로 통과나 판정 없음으로 접혔고 종료는 0일 수 있었다. 설계 7장은 「중단」을 2로 본다.

**새 줄.** 멤버의 차례와 바이트는 `hbs_wire.md` 8.3절이다.

| `k` | 멤버 | 타입과 뜻 |
|---|---|---|
| `run_end` | `reason`, `step`?, `at`, `clock` | `RunEndEvent`. 자기 줄이 없는 실행의 끝을 엔진이 받아들였다. 꼴은 `stop` 줄과 같다. `reason`은 `NotRunReason`의 철자이고 자기 줄이 없는 끝의 것만 선다(`NotRunReason::has_own_line`이 거짓: `safety_requested`, `idle_expired`, `pause_expired`, `safe_plan_unstored`, `suspended`, `identity_mismatch`, `run_error`). `step`은 받아들인 때의 위치다: 정지 줄과 같은 규칙(준비·본문·정리에서 걷던 노드, 또는 watch를 무장하던 테스트. 테스트 사이, watch를 닫는 중, 해제 중, 걷기 밖에는 없다). `at`은 엔진이 그 끝을 받아들인 시각, `clock`은 기록의 시계다 |

엔진은 실행의 첫 끝(`not_run`의 이유가 되는 끝)에 이 줄을 쓴다. 그 끝이 자기 줄이 있는 끝(사람의 정지, 제어 상실, 포트 상실)이면 쓰지 않는다. 그 뒤의 끝은 실행의 끝을 바꾸지 않는다(`hbs_engine.md` 17.12.2절). FX-END 때는 그래서 한 실행에 많아야 하나였다. FX-ENG5부터는 남은 절차를 건너뛰게 한 뒤의 끝도 이 줄이 있고, 같은 끝은 한 번이다(아래 「끝이 끊은 판정 줄과 뒤의 끝」).

**접기.**

1. `run_end` 줄은 판 3에서 머리와 꼬리 사이 어디든 선다. 자기 줄이 있는 이유(`stopped`, `control_lost`, `port_lost`)의 `run_end`는 `Misplaced`다: 그 끝은 자기 줄이 적는다.
2. `step`이 있으면 정지 줄의 자리 규칙(기록 판 2 절의 규칙 1)대로 열린 테스트나 파일 범위 안에 선다. 자리가 없으면 `Misplaced`다.
3. 준비나 본문의 끝은 그 테스트를 끊는다: 그 자리의 범위와 테스트에 `Aborted` 후보를 준다. 아무것도 실패하지 않았으므로 준비 실패를 세우지 않고 검사 수를 늘리지 않는다. 파일 준비의 끝은 그 루트에 `Aborted`를 준다.
4. **끊은 끝의 이유(`TestResult::cut_by`, 판단의 "`TestResult::stopped`를 끝의 이유로 넓힘").** 테스트의 준비나 본문을 끊은 첫 끝의 이유다: 사람의 정지는 `stopped`(정지의 종류는 지금처럼 `TestResult::stopped`), `run_end`의 끝은 그 이유. 테스트는 `중단(그 끝의 이유)`다. 다른 크레이트가 `stopped`의 꼴을 쓰므로 그 필드는 바꾸지 않고 넓은 필드를 더했다. 제어 상실과 포트 상실은 지금처럼 자기 줄과 흐름이 접는다(이 필드는 없다).
5. 정리의 끝은 남은 정리를 건너뛴 것이다(설계 7장: 그런 끝은 정리 없이 안전 순서로 간다): 정리 실패이고 `cleanup_failures`에 그 끝의 철자로 남는다. 본문 판정은 그대로다.
6. `step`이 없는 끝은 테스트를 바꾸지 않는다.
7. `RunResult::ends`가 `run_end` 줄을 기록 순서로 지닌다. 종료 코드(7절 2행): `run_end` 줄이 하나라도 있으면 2다(끊은 테스트가 없어도). 미완이나 미확인 끝 상태의 4가 먼저다.
8. `not_run` 줄의 규칙(위 FX-ENG4 하위 절)은 그대로다. `run_end` 없이 쓴 판 3 기록(FX-END 전)도 지금처럼 접힌다.

**판정 줄의 미평가 이유.** FX-END 때는 늘리지 않았다. 자기 줄이 없는 끝이 걷기를 끊으면 엔진은 열린 범위를 `stopped_on_error`로 떠날 뿐이고 남은 판정 줄을 쓰지 않았다(정지와 달리). FX-ENG5가 그 줄을 그 끝의 미평가로 넓혔다(아래 하위 절).

**내보내기(판 2 그대로, 아래 절).** 그 끝이 끊은 테스트의 `reason`과 JUnit `error`의 `message`는 그 끝의 철자다. `[run]`의 이유에는 `run_end`의 철자를 한 번 더한다(fault 종류 다음, 같은 철자는 한 번).

**손 기준.** `fixtures/s7/ends/make-safe.run.jsonl`(손으로 씀): 1단계 `no_verdict.hbt`의 하나뿐인 테스트의 `wait`에서 "안전 상태로"가 온 시뮬레이션 실행. 그 보고는 `make-safe.csv`, `make-safe.xml`이다. 같은 기록에서 `run_end` 줄만 빼면(FX-END 전의 기록) 판정 없음과 종료 0으로 접힌다. `fixtures/s7/ends/identity-mismatch.csv`·`.xml`은 실제 `hbs.exe`와 `hbs-sim.exe`의 신원 불일치 실행의 보고다(`hbs_cli.md` 7.7절).

**시험.** `tests/run_end/`(끝마다 본문을 끊음, 준비와 step, 정리의 끝, 자리 없는 끝, 첫 끝이 이유, 판 1·2와 자기 줄이 있는 이유의 자리 없음), `hbs_wire`의 `tests/run_end_lines/`(손 바이트, 없는 꼴의 거부, 손 기준 기록의 왕복·접기·보고), `hbs_engine`의 `tests/stage_three/fx_end.rs`(끝마다 마지막 테스트를 끊는 시뮬레이션·연습 실행: 줄, 접기, 종료 코드, JUnit·CSV), `tests/stage_two/guard.rs`의 `a_mismatched_identity_stops_the_run`, `hbs_cli`의 `tests/fx_end/`.

### 끝이 끊은 판정 줄과 뒤의 끝 (FX-ENG5, FR 판정 96의 FX-END 요청 3a·3b)

판 3의 철자 표를 넓히는 작은 계약 변경이다. `RECORD_VERSION`은 3 그대로다. 판 1·2 기록에는 아래의 새 철자가 설 자리가 없다(`Misplaced`). 엔진 쪽은 `hbs_engine.md` 17.12.3절이다.

**끝이 끊은 판정 줄의 이유(3b).** `not_evaluated`의 이유에 끝의 철자를 더한다(`hbs_schema::NotEvaluatedReason`): `safety_requested`, `control_lost`, `port_lost`, `idle_expired`, `pause_expired`, `safe_plan_unstored`, `suspended`, `identity_mismatch`, `run_error`. `NotRunReason`의 철자와 같다(`NotRunReason::cut_line`, `NotRunReason::of_cut_line`). 사람의 정지가 끊은 줄의 `stopped`(판 2, FX-ENG2)와 같은 규칙이다: 실행의 끝이 준비나 본문을 끊었고 그 앞에 실패도 오류도 없었다. 새 상태 낱말이 아니라 이유의 철자다. 판정 낱말은 ux 3절의 `미평가`이고 이유의 낱말은 그 끝의 것이다(`미평가(안전 상태로)`, `hbs_cli.md` 7.8절).

**접기(그 줄).**

1. 그 줄은 판 3에서만 선다. 판 1·2에서는 `Misplaced`다. 판 1에도 있는 `control_lost`, `fault` `port_lost` 줄 뒤라도 그렇다.
2. 그 끝의 줄이 이 열린 테스트나 파일 범위의 준비나 본문을 끊은 뒤에만 선다. 그 줄은 `run_end`(`step`이 준비나 본문), `control_lost`(`step`이 준비나 본문), `stop`(판 2, 위 FX-ENG2 하위 절 그대로)이다. 끝의 줄 앞, 다른 끝의 줄 뒤, 정리 문맥, `unrun`이 있는 줄, 값·증거·표본·시각이 있는 줄은 `Misplaced`다.
   - `port_lost`는 FX-ENG5 때 철자만 있고 자리가 없었다(엔진이 포트 상실이 끊은 줄을 쓰지 않았다). FX-PORT부터 판 3의 `fault` `port_lost` 줄이 끝의 줄이다: 아래 하위 절 「포트 상실이 끊은 판정 줄」.
3. 자리는 정지의 규칙 3과 같다: 들어간 범위의 줄은 제자리, 아직 들어가지 않은 범위의 줄은 가장 가까운 열린 범위에 계획 경로로. 무게가 없어 검사 수를 늘리지 않고, 준비 실패를 세우지 않는다. 제어 상실은 지금처럼 그것이 선 준비의 실패다(20.3절).
4. 6.5절 규칙 8(아직 들어가지 않은 범위의 미평가 줄)을 정지에서 모든 끝으로 넓힌다: 끝이 준비나 본문을 끊은 범위에서는 앞선 실패나 오류의 줄(`earlier_failure`, `earlier_error`)도 계획 경로로 선다. 엔진은 끝이 오기 전에 실패나 오류가 그 부분을 멈추게 했으면 그 이유로 쓴다.

**뒤의 끝(3a).** `run_end` 줄은 실행의 첫 끝에만 서지 않는다. 그 뒤에 받아들인 끝이 남은 절차를 건너뛰게 했으면(예: 사람의 첫 정지가 이어 가게 한 정리 중의 "안전 상태로") 그 끝도 `run_end` 줄이 있다. 건너뛰게 한 것이 없는 뒤의 끝(앞 끝의 안전 순서 중에 온 끝)은 줄이 없다.

1. 같은 이유의 `run_end` 줄이 둘이면 둘째는 `Misplaced`다: 같은 끝은 한 번이다.
2. 테스트의 이유(`TestResult::cut_by`)는 그 테스트의 준비나 본문을 끊은 첫 끝 그대로다. 뒤의 끝은 기록의 사실이다(`RunResult::ends`, 결과 줄 2e행).
3. 정리에 선 뒤의 끝은 남은 정리를 건너뛴 것이다: 정리 실패이고 `cleanup_failures`에 그 끝의 철자로 남는다(위 「끝 자체를 적는 줄」의 규칙 5 그대로). 본문 판정은 그대로다.
4. 종료 코드 규칙은 그대로다: `run_end` 줄이 있으면 2, 미완이나 미확인 끝 상태의 4가 먼저다.
5. 내보내기(판 2 그대로): `[run]`의 이유는 `run_end` 줄마다 그 철자를 더한다(같은 철자는 한 번). 사람의 정지 뒤의 "안전 상태로"는 `stop; safety_requested`다.

**판 1·2와 앞의 기준 기록.** 바이트를 바꾸지 않았고 지금처럼 접힌다: 판 1 기준 기록, FX-STOP·FX-ENG4·FX-END의 손 기준(`fixtures/s7/stop/`, `fixtures/s7/ends/`의 `port-lost`, `make-safe`)과 그 시험(`tests/stop/`, `tests/ends/`, `tests/run_end/`, `hbs_wire`의 `tests/stop_lines/`, `tests/end_lines/`, `tests/run_end_lines/`).

**손 기준(새 파일).** 1단계 `s1/project/tests/pass.hbt`를 `board_a`로 도는 시뮬레이션 실행의 기록과 그 보고다. 손으로 썼다(머리와 창의 줄은 1단계 기준 기록 `fixtures/s1/runs/pass.run.jsonl`의 1~22행을 판 3 머리 아래에 옮겼다).

- `fixtures/s7/ends/cut-lines.run.jsonl`, `.csv`, `.xml`: `wait`(11행) 중 "안전 상태로". `run_end` 다음에 그 끝이 끊은 12행의 `expect`가 `not_evaluated(safety_requested)`다. 접으면 `중단(안전 상태로)`, 검사 2, 종료 2.
- `fixtures/s7/ends/stop-then-make-safe.run.jsonl`, `.csv`, `.xml`: `wait`(11행) 중 사람의 첫 정지, 그 정지가 끊은 12행(`not_evaluated(stopped)`), 정리의 `main.off`(14행)에 답하는 동안 "안전 상태로"의 `run_end`. 접으면 `중단(정지)`, 정리 실패 `safety_requested`, `RunResult::ends`에 그 끝, 종료 2. `[run]`은 `stop; safety_requested`.

**시험.** `tests/cut_lines/`(끝마다 끊은 줄의 접기, 자리 없는 꼴, 판 1·2, 뒤의 끝과 같은 끝 두 번), `hbs_wire`의 `tests/cut_lines/`(손 바이트, 손 기준 기록의 왕복·접기·보고, 그 줄이 없던 기록과의 차이), `hbs_engine`의 `tests/stage_three/fx_eng5.rs`, `hbs_cli`의 `tests/fx_end/`.

#### 포트 상실이 끊은 판정 줄 (FX-PORT, FR 판정 96의 FX-ENG5 요청 1)

판 3의 접기 규칙을 넓히는 계약 변경이다. `RECORD_VERSION`은 3 그대로이고 새 철자나 줄 종류는 없다(`not_evaluated`의 `port_lost`는 FX-ENG5가 더했다). 엔진 쪽은 `hbs_engine.md` 17.12.4절이다.

**고친 틈.** FX-ENG5 뒤에도 포트 상실(시뮬레이터의 포트, 세션의 접속점)이 끊은 실행에서는 돌지 않은 판정 줄이 기록에 없었다: 범위를 `port_lost` 흐름으로 떠날 뿐이었다. 정직성 규칙 2·6(없는 것은 없다고 보인다)에 어긋났다.

**접기.**

1. 판 3에서 `fault` `port_lost` 줄은 그때 열린 테스트나 파일 범위를 끊는다: 그 뒤의 `not_evaluated(port_lost)` 줄이 그 범위에 선다. 그 줄에는 위치가 없으므로 열린 범위가 무엇이든 끊는다. 자리 규칙은 위 접기의 2~4 그대로다: 정리 문맥의 줄, `unrun`이 있는 줄, 값·증거·표본·시각이 있는 줄, `fault` 앞의 줄, 다른 끝의 이유는 `Misplaced`다. 열린 범위가 없을 때의 `fault`(테스트 사이, 걷기 밖)는 아무것도 끊지 않는다.
2. 그 범위에서 준비 문맥의 `not_evaluated` 줄은 이유가 무엇이든 준비 실패를 세우지 않는다: 다른 끝이 준비를 끊은 뒤와 같다(위 접기의 3). 앞선 실패가 멈추게 한 줄(`earlier_failure`, `earlier_error`)은 그 실패의 줄이 이미 준비 실패를 세웠다. FX-ENG5의 속성 시험 모형이 찾은 반례(포트 상실 뒤 준비의 미평가 줄이 준비 실패를 세우지 않음)는 이 규칙이다.
3. 테스트의 판정과 끝의 사실은 그대로다: 흐름 `port_lost`의 `leave`가 오류를 주고, `TestResult::cut_by`는 없다(포트 상실은 지금처럼 자기 줄과 흐름이 접는다, 위 「끝 자체를 적는 줄」의 규칙 4). 끊은 줄은 무게가 없어 검사를 늘리지 않는다. 종료 코드는 그대로다(`fault`가 2, 미완이나 미확인 끝 상태의 4가 먼저).
4. 판 1·2에서 `fault` `port_lost`는 아무것도 끊지 않는다: 그 판의 기록은 지금처럼 접히고(준비 문맥의 미평가 줄은 지금처럼 준비 실패다), `not_evaluated(port_lost)`는 위 접기의 1대로 `Misplaced`다.

**판 1·2와 앞의 기준 기록.** 바이트를 바꾸지 않았고 지금처럼 접힌다: `fixtures/s1/runs/sim_lost.run.jsonl`, `fixtures/s2/runs/a_sim_lost.run.jsonl`, `stream_faults.run.jsonl`과 그것을 접는 시험(`tests/fold`, `tests/stage_two_runs`, `hbs_wire`의 `tests/lines`, `tests/stage_two_lines`, `tests/reissues`, `hbs_run_store`의 기준 시험, `hbs_cli`의 `tests/headers`). FX-PORT 전의 엔진이 쓴 판 3 기록(끊은 줄 없음)도 지금처럼 접힌다.

**손 기준(새 파일, `fixtures/s7/ports/`).** 엔진이 쓰는 기록은 판 3이라 포트 상실 실행을 기준 기록과 견주던 시험은 이 판 3 기준과 견준다. 손으로 썼다: 판 1 기준의 머리에서 `record`만 3으로 바꾸고, `fault` 뒤에 끊은 줄을 넣고, 그 뒤의 `n`을 다시 매겼다.

- `sim_lost.run.jsonl`: 1단계 `sim_lost`(`pass.hbt`, 창의 첫 표본에서 잃음). `fault` 뒤에 창의 정해지지 않은 9행(`expect`), 10행(`always`), 그 뒤의 12행(`expect`)이 `not_evaluated(port_lost)`다. 접으면 테스트 오류, 검사 0, 끊은 세 줄이 테스트의 줄, 끝 상태 알 수 없음, 종료 2. 타입 있는 꼴과 접기는 `fixtures::events_sim_lost_cut`, `result_sim_lost_cut`이다.
- `a_sim_lost.run.jsonl`: 2단계 다시 낸 `a_sim_lost`의 머리(`record` 3)와 위 기록의 머리 뒤 줄 그대로. `hbs run`이 쓰는 기록(가린 머리)이다. `hbs_cli`의 비교는 입력마다 가린 `path_kind`를 더한다(`fixtures/s7/paths/path-kind.cases`).
- `stream_faults.run.jsonl`: 2단계 `stream_faults`. 일곱째 step의 `fault` 뒤에 그 창의 정해지지 않은 44행(`expect`)이 `not_evaluated(port_lost)`다. 접으면 일곱째 step과 테스트의 줄에 그 줄이 더해질 뿐이다(step은 흐름 `port_lost`의 오류). 타입 있는 꼴과 접기는 `fixtures::events_stream_faults_cut`, `result_stream_faults_cut`이다.

**시험.** `tests/cut_lines/`(`port_lost`가 끝의 이유 표에 듦, 자리 없는 꼴: `fault` 앞·다른 고장 뒤·정리·다른 끝의 이유·테스트 밖의 `fault`·판 1·2, `a_lost_port_cuts_the_setup_from_version_3_only`, `the_records_a_lost_port_cut_fold_to_their_results`), `tests/properties/`(모형이 끊은 줄 `Cut`을 다룬다: 잘 지은 기록의 접기와 준비 실패 규칙, `a_line_a_lost_port_cut_stands_after_its_fault_outside_the_teardown`), `hbs_wire`의 `tests/port_lines/`(손 기준의 왕복·타입 있는 꼴·접기, 판 1 기준과의 차이, 판 1·2에서의 `Misplaced`, `a_sim_lost`의 머리와 줄), `hbs_engine`의 `tests/stage_three/fx_port.rs`, `hbs_cli`의 `scenarios::peer::sim_lost`, 멈춤 시험, `streams::stream_faults_with_the_replay_peer`와 `streams::watermark`(판 3 기준과 견줌).

### 기록 판 4: 사람의 줄 (FX-ASK1, GEN-R-21, ADR 0043)

**판.** `RECORD_VERSION`은 4다. 쓰는 쪽(`hbs_cli`의 실행과 수동 기록)은 판 4를 쓴다. 접기는 판 1~4를 모두 받는다(`RECORD_VERSIONS_READ`). 판 1~3의 기록과 기준 기록의 바이트는 그대로이고 지금처럼 접힌다. 판 4의 새 줄과 철자는 판 1~3 기록에 설 자리가 없다(`Misplaced`).

**표면(더하기만).**

```rust
pub enum OperatorAnswer { Yes, No, Confirmed, NoOperator, Timeout }   // yes no confirmed none timeout
impl OperatorAnswer { pub fn of_ask(self) -> bool; pub fn of_operator(self) -> bool;
    pub fn ask_verdict(self) -> Option<Verdict>; pub fn cut(self) -> Option<NotEvaluatedReason>; }
pub struct PersonEvent { pub step: StepRef, pub text: String, pub answer: OperatorAnswer, pub t: TimeSpan, pub clock: ClockName }
// EventBody::Ask(PersonEvent), EventBody::Operator(PersonEvent)                   // 판 4
// Mode::Ask ("ask"), NodePhase::Operator ("operator")                             // 판 4
// LineEvidence { value, origin, answer: Option<OperatorAnswer> }                  // 판 4: 판정한 `ask`의 답
pub struct PersonCut { pub step: StepRef, pub answer: OperatorAnswer, pub after: usize }
impl PersonCut { pub fn verdict(&self) -> Verdict; }                           // 판 4: 끊은 `operator`
// TestResult::operator_cut: Option<PersonCut>                                     // 판 4(판정 C2)
pub const OPERATOR_ANSWER: &str = "operator_answer";                            // 내보내기의 출처 칸
```

`hbs_schema`의 `InconclusiveReason`과 `NotEvaluatedReason`에 `NoOperator`(`no_operator`), `OperatorTimeout`(`operator_timeout`)을 더했다. 둘 다 `#[non_exhaustive]`다.

**줄.** `ask`, `operator`는 사람의 줄이다(`hbs_wire.md` 8.6). 단계, 보인 글(`$` 참조를 푼 것), 답, `t`(물은 순간과 끝난 순간), 시계를 담는다. 답한 사람의 신원은 없다. 출처는 줄 종류가 말한다: 장비의 `Origin`이 아니므로 장비가 "사람의 답"이라고 말할 길이 없다.

**접기.**

1. `ask` 줄은 자기 단계의 자리에 서고 답은 `ask`의 것(`confirmed` 밖)이다. 바로 다음 줄은 같은 단계의 모드 `ask` 판정 줄이어야 한다. 그 줄의 판정은 그 답의 것(`yes` 통과, `no` 실패, `none` `inconclusive(no_operator)`, `timeout` `inconclusive(operator_timeout)`)이고, 판정 밖에는 아무것도 담지 않는다(표본 0, 창·증거·값·출처·시계·간격·노트 없음). 어긋나면 `Misplaced`다. 그 판정 줄은 다른 판정 줄처럼 자리를 정한다. 다만 테스트 준비 문맥에서 답이 `none`이나 `timeout`인 판정 줄은 준비 실패를 세우지 않고 아래 4의 `operator`처럼 그 준비를 끊는다(주도 세션 판정 C1): 그 범위와 테스트에 `inconclusive(<이유>)`를 주고, 그 뒤의 `not_evaluated(<이유>)` 줄이 4의 자리 규칙으로 선다. 준비의 `no`는 준비 실패이고, 파일 준비의 판정 줄은 통과가 아니면 지금처럼 파일 준비 실패다.
2. `ask` 줄 없는 모드 `ask` 판정 줄은 돌지 않은 `ask`다: `not_evaluated(<이유>)`(일반 규칙대로)나, 글을 보이지 못한 `error`뿐이다.
3. `inconclusive(no_operator)`와 `inconclusive(operator_timeout)`은 모드 `ask`의 판정 줄에만 선다.
4. `operator` 줄은 자기 단계의 자리에 서고 답은 `operator`의 것(`confirmed`, `none`, `timeout`)이다. `confirmed`는 아무것도 주지 않는다. `none`과 `timeout`은:
   - 테스트의 준비나 본문에서: 그 범위와 테스트에 `inconclusive(<이유>)`를 준다. 준비 실패는 세우지 않는다(아무것도 실패하지 않았다). 그 뒤의 `not_evaluated(no_operator)`나 `not_evaluated(operator_timeout)` 줄이 그 범위에 선다(위 「끝이 끊은 판정 줄」의 자리 규칙: 담은 것 없음, `unrun` 없음, 정리 문맥 아님, 들어가지 않은 범위는 가까운 열린 범위). 준비 문맥의 그 줄은 준비 실패를 세우지 않는다.
   - 파일 준비에서: 뿌리에 `inconclusive(<이유>)`를 주고 파일 준비 실패를 세운다. 그 파일의 테스트는 `file_setup_failed`로 나간다(엔진이 오류의 멈춤처럼 다룬다).
   - 정리에서: 정리 실패이고(`cleanup_failures`의 `kind`는 이유의 철자) 아무것도 끊지 않는다.
   - 그 `operator` 줄(또는 1의 준비의 `ask`) 없는 `not_evaluated(no_operator|operator_timeout)` 줄은 `Misplaced`다. 정리 문맥의 그 줄도 `Misplaced`다(정리에서는 아무것도 끊지 않는다).
   - 테스트의 준비나 본문을 끊은 첫 `operator` 줄은 `TestResult::operator_cut`에 남는다(단계, 답, 그 앞에 선 테스트의 판정 줄 수 `after`). 내보내기가 근거 줄로 쓴다.
5. 단계 `operator`의 `node_error`는 판 4에만 선다.
6. 테스트의 판정은 지금 규칙대로 가장 무거운 것이다: 끊긴 테스트는 판정 불가(그 이유)이고 종료 코드는 1이다(다른 규칙이 2나 4를 먼저 주지 않으면).

**내보내기.** JUnit과 CSV(판 2)는 판정한 `ask`가 테스트를 정한 줄이면 그 `ask` 줄의 답을 관측값(`observed`)으로, `operator_answer`를 출처(`origin`)로 싣는다. 테스트를 정한 줄은 기록 차례로 처음 테스트의 판정을 가진 줄이고, `operator`가 끊은 테스트에서는 그 `operator` 줄도 후보다(판정 C2): 판정이 끊음의 `inconclusive(<이유>)`이고 그 앞에 같은 판정의 판정 줄이 없으면 근거 줄(`evidence_line`)은 그 `operator` 줄, 기대(`expected`)는 입력 사본에 적힌 그 줄, 관측은 답(`none`, `timeout`), 출처는 `operator_answer`다. 줄 단위 내보내기(판 1)는 판정한 `ask`의 행에 답을 값으로, `operator_answer`를 출처로, `ask` 줄의 시계와 `t`를 구간으로 싣는다. 이유 `no_operator`, `operator_timeout`은 다른 이유와 같은 칸에 선다. 내보내기의 판 번호는 그대로다(칸이 같고 값의 철자만 늘었다).

**손 기준(새 파일, `fixtures/s9/operator/`).** `operator.hbt`(준비에서 전원, `ask`, `operator`, 확인 하나, 정리), `operator.run.jsonl`(그 테스트를 `hbs run --simulated`가 쓰는 가린 머리의 판 4 기록: 머리는 2단계 `a_pass`의 머리에서 `record`, 다이제스트, 입력 다이제스트를 손으로 셈한 것이다), `operator.xml`(JUnit), CSV와 줄 단위 CSV는 `hbs_cli`의 `tests/fx_ask1/`이 바이트로 적는다. `record-version.cases`(판 1·3의 머리 앞부분과 이 판의 것: 판 1·3 기준을 이 판의 쓰는 쪽과 견줄 때 `record`만 바꾼다). 수정 회차 1: `cut.hbt`(본문의 `operator`만이 끊은 테스트, 준비의 `ask`가 끊은 테스트, 준비의 `operator`가 끊은 테스트), `cut.run.jsonl`(같은 꼴의 가린 머리의 판 4 기록), `cut.xml`(JUnit). CSV는 `hbs_cli`의 `tests/fx_ask1/`이 바이트로 적는다.

**시험.** `hbs_wire`의 `tests/person_lines/`(줄의 왕복과 답의 거부, 손 기준 둘의 접기, 자리 없는 꼴: 판 3, 판정 줄 없는 `ask`, 답과 다른 판정, 끊음 없는 미평가, 모드 `expect`의 `inconclusive(no_operator)`, `ask` 줄 없이 판정된 모드 `ask`, 판 3의 단계 `operator`인 `node_error`, 정리 안의 `not_evaluated(no_operator)`), `hbs_engine`의 `tests/stage_three/fx_ask1.rs`(엔진이 쓴 줄의 접기), `hbs_cli`의 `tests/fx_ask1/`(실제 실행과 내보내기), `tests/fold/mod.rs`의 `the_record_version_is_4_and_versions_1_to_3_are_still_read`.

### 시작한 쪽 (계약 59, ADR 0045)

AI 조작이 시작한 실행을 사람이 시작한 실행과 기록에서 가른다. 판 4의 머리에 선택 멤버 하나를 더하는 자라는 규칙이다(`interfaces.md` 5장, FX-CLI5의 `path_kind` 전례). `RECORD_VERSION`은 4 그대로다.

**표면(이 꾸러미, 진짜).**

```rust
pub mod started_by {
    pub enum StartedBy { Agent { agent: AgentName, approval: AgentApproval } }           // + Copy. by(): agent
    pub enum StartedByRecord { Read(StartedBy), Unrecognized(String) }                   // 머리 멤버의 읽은 값. 모르는 철자는 멤버의 원문
    pub enum AgentName { Claude, Codex, Copilot }                                         // ALL, as_str, parse: claude codex copilot
    pub enum AgentApproval { Asked, KindAllowed, WithoutApproval }                        // ALL, as_str, parse: asked kind_allowed without_approval
}
```

**머리 멤버(구현 꾸러미 AIC-R).** `Header::started_by: Option<StartedByRecord>`. 엔진 모드의 실행에서 앱이 `run.start`의 `requested_by`로 알린 값이다(`hbs_wire.md`의 「시작한 쪽」). 앱은 AI 조작이 시작한 실행에만 알린다. 없으면 `None`이다: 사람의 시작, 명령줄 `hbs run`, 이 판 앞의 기록. 앱과 엔진이 한 설치의 같은 판이므로 `None`은 "이 앱의 AI 조작이 시작하지 않음"이다. 그 가운데 어느 것인지는 말하지 않는다(사람으로 짓지 않는다).

- **짓는 자리.** `Header`를 구조체 식으로 짓는 자리는 모두 `started_by: None`을 더했다(값이 없는 머리다): `hbs_cli`의 `src/run.rs`(실행의 머리. 엔진 모드의 시작이 알렸으면 실행 다리가 뒤에 적는다, `hbs_cli.md`의 「엔진 제어의 시작한 쪽」), `src/bench/manual.rs`(수동 세션의 기록), `src/output.rs`의 시험, 이 크레이트의 `src/fixtures/`(`build.rs`, `builders.rs`, `records_b.rs` 둘, `stage2.rs` 둘, `variants.rs`. 주도 세션이 받은 fixture 모듈의 예외: 새 필드를 `None`으로 더한 줄 하나씩이고 그 밖의 값과 차례는 그대로다)와 `tests/builders/mod.rs`. `hbs_wire`의 `src/line_read.rs`는 그 멤버를 읽어 채운다. 계약이 든 나머지 자리는 고칠 것이 없었다: `stage3.rs`는 앞의 머리를 고쳐 쓰고, `hbs_wire`의 `tests/generated/`는 나머지를 빌더로 채우며(`..`), `hbs_cli`의 `tests/fx_start/mod.rs`는 머리를 읽을 뿐이다.

- **원천.** 그 값은 제어 쪽(앱)이 알린 것이다. 엔진은 확인하지 않고, 결과 화면은 "앱이 알린 시작한 쪽"으로 보인다(HB-25: 원천은 호스트가 아는 것만 적는다. 엔진이 아는 것은 앱이 그렇게 말했다는 것이다).
- **접기.** 판 4의 머리에서 받는다. 판 1~3의 머리에 멤버가 있으면 그 머리는 그 판에 자리가 없다: `Misplaced { n: 0 }`. 결과(`RunResult`)는 머리를 지니지 않으므로 읽는 쪽은 머리를 본다. 판정, 종료 코드, 내보내기의 바이트는 그 멤버와 상관없다.
- **견줌.** 가리지 않는다. 기준 기록의 바이트는 그대로다(멤버가 없다).
- **손 기준.** `fixtures/s10/control/agent-started.run.jsonl`(머리에 `{"by":"agent","agent":"claude","approval":"asked"}`). 그 본문은 `fixtures/s9/operator/answered.run.jsonl`과 바이트로 같다(`hbs_control_mcp`의 `tests/control_mcp.rs`가 본다).
- **접기의 자리.** `RecordFold::new`가 머리에서 본다(판 1·2의 `path_kind`와 같은 자리): 판이 4보다 작고 멤버가 있으면 `FoldError::Misplaced { n: 0 }`이다. 값이 무엇이든 같다(`Unrecognized`도).
- **시험(꾸러미 AIC-R).** 이 크레이트의 `tests/fold/mod.rs`의 `only_a_header_of_version_4_says_who_started_the_run`(판 4의 머리에서 읽는 값과 원문 모두 결과와 종료 코드가 멤버 없는 것과 같음, 판 1~3에서는 `Misplaced { n: 0 }`, 멤버 없는 판 1~3은 그대로 접힘). `hbs_wire`의 `tests/started_by/`(손 기준의 읽기와 바이트 왕복, 원천 기록과 같은 접기와 종료 코드, 판 1~3의 `Misplaced`, 모르는 철자의 원문, 꼴이 틀린 멤버의 거부). 엔진이 `requested_by`를 그대로 적음은 `hbs_cli`의 `tests/fx_ask2/started_by.rs`다.
- **사람이 읽는 글(꾸러미 FU-GB).** 시작한 쪽의 글은 이 모듈이 한 번 짓는다. 결과 보기의 행과 이력 세부(`hbs_view_results`), 실행 패널의 행(조립이 `StartedByWords`로 준다), `hbs export`의 알림 줄(`hbs_cli`)이 이것을 부르고, 아이콘은 `warns`로 고른다(승인 없이 진행이면 Warning, 그 밖과 모르는 철자는 Info). 전에는 세 곳이 같은 짝짓기를 따로 했다. 글의 바이트는 그대로다.

  ```rust
  impl AgentName { pub fn display_name(self) -> &'static str }            // Claude, Codex, Copilot (두 언어 같음)
  impl AgentApproval { pub fn word(self) -> StatusWord }                  // Allowed, AlwaysAllowedInThisConversation, ProceededWithoutApproval
  impl StartedBy {
      pub fn text_in(self, lang: Language) -> String;                     // 시작 · AI 에이전트 · <이름> · <승인>
      pub fn warns(self) -> bool;                                         // 승인 없이 진행
  }
  impl StartedByRecord {
      pub fn text_in(&self, lang: Language) -> String;                    // 모르는 철자: 시작 · 이 버전이 모르는 값 <원문>
      pub fn warns(&self) -> bool;                                        // 모르는 철자는 false
  }
  ```

  - 낱말은 `hbs_schema`의 `StatusWord`다: `StartedByAnAiAgent`(ux 3의 「시작 · AI 에이전트」), 승인 축의 셋, 모르는 철자의 `ValueUnknownToThisVersion`. 모르는 철자의 행 머리(`시작` / `Started`)는 `StartedByAnAiAgent`의 ` · ` 앞이다(FB-2). 이름은 기록의 철자(`claude`)가 아니다.
  - 시험: `src/started_by.rs`의 `the_words_of_who_started_the_run_are_ux_3s_and_only_proceeding_without_approval_warns`(손으로 적은 아홉 값과 모르는 철자, 두 언어, `warns`). 세 길의 바이트가 전과 같음은 `hbs_view_results`의 `tests/results/started_by.rs`, `hbstudio`의 `assembly_operate.rs`의 `the_run_panels_started_by_row_keeps_its_words_and_icon`, `hbs_cli`의 `src/export.rs`의 `the_note_of_who_started_the_run_is_the_results_row_after_the_export_head`와 `tests/aic_cli`가 본다.

### 기록 판 5: 로컬 벤치 층, 실행 묶음, 계산 출처 (계약 변경 P2-C, ADR 0057·0058·0059)

2단계 개선의 기록 몫을 판 하나로 모은다(계획 `IMP\plan.md` 6절: 3단계의 세션·집계·아티팩트·비밀은 판 6). 바이트는 `hbs_wire.md`의 「P2-C」, 손 기준은 `fixtures/s11/`이다.

**판.** `RECORD_VERSION`은 5가 된다. 올리는 것은 물결 2에서 판 5의 멤버를 처음 쓰는 구현 꾸러미다(LB-N, CALC-N1, SUITE-N1 가운데 먼저 병합하는 것): 그 꾸러미가 `RECORD_VERSION = 5`, `RECORD_VERSIONS_READ = [1, 2, 3, 4, 5]`, 판 1·3·4 기준을 쓰는 쪽과 견주는 시험의 머리 앞부분(`fixtures/s11/record5/record-version.cases`)을 바꾼다. 꾸러미 CALC-N1이 올렸다(계산 출처의 몫): `hbs_cli`의 시험 지원 `reversioned`가 그 사례 파일로 판 1·3·4의 기준 머리를 판 5로 읽고, `hbs_record`·`hbs_wire`의 판 고정 시험이 5를 본다. 판 5는 내보낸 적이 없는 판이므로 뒤의 두 꾸러미가 같은 판에 자기 몫을 더한다(FX-CLI5의 전례). 이 계약 꾸러미의 코드는 판 4를 쓴다: 손 기준과, 새 라벨의 타입과 철자만 있다(아래 「표면」).

**LB-N이 더한 것.** 판 올림(`RECORD_VERSION = 5`, `RECORD_VERSIONS_READ = [1, 2, 3, 4, 5]`)은 먼저 병합한 CALC-N1이 했고, LB-N은 main을 합치며 같은 판 5에 벤치 층의 몫을 더했다(판은 한 번 올랐다). 머리에 장비의 `layer`를 적는 기록은 벤치 실행도 수동 세션도 `inputs`에 두 층(`bench`, 있으면 `bench_local`)의 바이트를 `dut` 사슬 뒤에 넣는다(판정 J131: 층과 바이트는 같은 바이트에서 나온다). LB-N의 몫: `InputKind::Bench`(`bench`), `InputKind::BenchLocal`(`bench_local`), `DeviceIdentity::layer: Option<version5::DeviceLayers>`(머리 장비의 `layer`), 그리고 접기 규칙 5의 짝인 머리의 자리 규칙: 판 5보다 앞의 머리에 입력 종류 `bench`·`bench_local`이나 장비의 `layer`가 있으면 `Misplaced { n: 0 }`(`RecordFold::new`, 판 4의 `started_by`와 같은 자리). 쓰는 쪽은 장비의 층 객체가 비면(키가 하나도 없으면) 쓰지 않고 오류이고, 읽는 쪽은 빈 객체 `{}`와 모르는 층 철자를 `WrongType`으로 거부한다(4.3절, "없는 것을 `{}`로 쓰지 않는다"). 판 1·3·4 기준을 판 5의 쓰는 쪽과 견주는 `hbs_cli`의 시험 도움(`tests/support`의 `reversioned`)은 `fixtures/s11/record5/record-version.cases`를 읽는다. 시험: `tests/fold/mod.rs`의 `only_a_header_of_version_5_names_the_bench_layers`(판 고정 시험 `the_record_version_is_5_and_versions_1_to_4_are_still_read`는 두 꾸러미가 같이 쓴다), `hbs_wire`의 `tests/bench_layer_header/`(`v5.lines` 첫 줄의 읽기·쓰기·가림, 판 4의 `Misplaced`, 층 철자와 빈 객체의 거부). 계산의 몫은 아래 「CALC-N1이 더한 것」이고, 묶음의 몫(`Header::suite`, `EventBody::SuiteStop`, 그 철자들)은 SUITE-N1이 더한다.

**판 1~4.** 기록과 기준 기록의 바이트는 그대로이고 지금처럼 접힌다. 판 5의 새 줄, 새 멤버, 새 철자는 판 1~4의 기록에 자리가 없다: `Misplaced`(머리의 것이면 `n: 0`). 판 5의 기록이 새 멤버를 하나도 쓰지 않으면(묶음도 로컬 층도 계산도 없는 실행) 그 본문의 바이트는 판 4의 것과 같고 머리의 `record`만 다르다.

**철자 표.** 판 5가 4.3절의 닫힌 표에 더하는 것이다.

| 라벨 | 더하는 철자 | 뜻 |
|---|---|---|
| `InputKind` | `bench bench_local suite suite_scope` | 벤치 실행의 공용 층 파일, 로컬 층 파일. 묶음 실행의 묶음 파일, 범위 파일 |
| `ScopeKind` | `suite_setup suite_teardown` | 묶음 범위의 준비와 정리 |
| `Flow` | `suite_setup_failed` | 묶음 준비가 실패해 본문에 들지 않은 테스트(`file_setup_failed`와 같은 꼴) |
| `NotRunReason` | `suite_stopped` | `stop_on`이 멈추게 한 뒤에 남은 선택 테스트. 그 끝을 적은 줄은 `suite_stop`이다(`has_own_line`) |
| `ScopeSeg`(경로 마디) | `suite` | 묶음 범위의 줄의 첫 마디: `["suite","setup"]`, `["suite","teardown"]`과 그 아래 `call:<줄>`, `iter:<i>` |
| `Origin`(`hbs_schema`) | `computed` | 계산 값의 출처(ADR 0059). 사다리(`rank`) 밖이다 |
| `BenchLayer`(새 라벨, `hbs_schema`) | `shared local` | 벤치 값을 쓴 층(ADR 0057). 벤치 모델(`hbs_bench::local`)과 같은 표다 |
| `StopOn`(새 라벨, `hbs_schema`) | `fail inconclusive error` | 묶음의 중단 정책 |
| `ConnectionAction` | `restarted_late restart_failed_late ended_late end_failed_late` | 사다리의 늦은 결과(꾸러미 ENG-LATE, 아래 「ENG-LATE가 더한 것」) |

**머리.**

| 멤버 | 자리 | 뜻 |
|---|---|---|
| `inputs[]`의 `bench`, `bench_local` | 벤치 실행: `dut` 사슬 뒤, `import` 앞. `bench` 하나, 로컬 층이 있으면 `bench_local` 하나 | 공용 층과 로컬 층의 정확한 바이트(입력 저장소). 실행 입력 다이제스트에는 들지 않는다(`hbs_files.md` 41.3) |
| `inputs[]`의 `suite`, `suite_scope` | 묶음 실행: 맨 앞. `suite` 하나, 범위가 있으면 `suite_scope` 하나 | 묶음 파일과 범위 파일. 범위 파일의 `import` 닫힘은 `import`로 테스트 파일들의 닫힘 앞에 든다. 실행 입력 다이제스트에 든다 |
| `bench.devices[].layer?` | `reported` 뒤 | 객체 `{address?, unit?, expect?, settings?}`(이 차례). 값이 있는 키마다 그 층(`shared`, `local`). 판 5의 벤치 실행에는 장비마다 있다. 없으면 판 5 앞의 기록이다 |
| `suite?` | 머리의 끝(`started_by?` 뒤) | `{name, in, stop_on}`. `name`은 묶음의 이름, `in`은 묶음 파일의 다이제스트(`inputs`의 `suite`와 같다), `stop_on`은 낱말 목록(비어도 `[]`로 있다). 묶음 실행에만 있다 |

**새 줄.**

| `k` | 멤버 | 타입과 뜻 |
|---|---|---|
| `suite_stop` | `step`, `verdict`, `at`, `clock` | `SuiteStopEvent`. 판정이 `stop_on`에 드는 테스트가 끝났다. `step`은 그 테스트의 단계(`[file, test:<k>]`), `verdict`는 그 테스트의 판정 철자(`fail`, `inconclusive`, `error`), `at`·`clock`은 엔진 시계다. 그 테스트의 `leave` 바로 뒤에 쓴다 |

**줄의 새 멤버.**

| `k` | 바뀐 것 | 뜻 |
|---|---|---|
| `command_value` | `origin?` 뒤에 `from?` | 출처가 `computed`일 때만 있다: 인자의 근원 출처 `[{arg, origin}]` |
| `let` | `origin` 뒤에 `computed_from?` | 출처가 `computed`일 때만 있다. 꼴은 `from`과 같다. `let`의 `from`은 이름 복사의 근원 이름(판 2)이라 같은 이름을 쓰지 않는다. 계산 값의 `let`에는 `evidence`와 `clock`이 없다(계산 값에는 장비의 시각이 없다) |
| `verdict` | `origin?` 뒤에 `computed_from?` | 판정한 값의 출처가 `computed`일 때만 있다. 그 줄에는 `window`, `evidence`, `clock`이 없고 `samples`는 1이다 |

- **근원의 목록.** 원소는 `{arg, origin}`이고 인자의 선언 차례다. 출처가 있는 값을 받은 인자만 든다(리터럴, `$dut.` 값, 계획이 적은 값을 도는 반복 변수는 출처가 없다). 계산 값을 받은 인자는 그 값의 근원들로 푼다: 한 인자에 원소가 여럿일 수 있고, 한 인자 안의 차례는 `hbs_schema::Origin`의 철자 표의 차례이며, 같은 (인자, 출처)는 한 번이다. 그래서 `computed`는 원소의 `origin`이 되지 않는다. 출처 있는 인자가 하나도 없으면 `[]`다.
- **약한 근원.** 근원에 `unknown`이나 `commanded_unconfirmed`가 있는 값의 조건은 참도 거짓도 아니다: 판정 불가(`weak_origin`). 그 판정 줄에는 값이 없고 `origin` `computed`와 `computed_from`이 있다(5.2절의 「판정 불가」: 약한 근거면 `origin`).
- **「모름」 낱말의 근원(판정 J132 4).** 인자가 받은 값이 그 필드가 선언한 「모름」 낱말(L5, `hbs_engine.md` 16.5절)이면 그 원소에 선택 멤버 `weak`가 `origin` 뒤에 선다. 철자는 하나, `not_known`이다(신원 점검의 까닭 `not_known`과 같은 낱말, 4.3절의 낱말 하나짜리 멤버처럼 라벨 타입 없이 참거짓 필드 `ComputedInput::not_known`). 참일 때만 쓰고, 다른 철자나 `false`는 그 멤버의 `WrongType`이다. 계산 값을 받은 인자는 그 값의 원소에서 온다: 같은 (인자, 출처)로 합친 원소는 그 가운데 하나라도 「모름」이면 `weak`를 갖는다. 그런 원소가 하나라도 있는 계산 값의 조건은 판정 불가(`weak_origin`)이고, 그 낱말에 직접 건 조건과 같다. 예: `{"arg":"state","origin":"setpoint_readback","weak":"not_known"}`. 판 5 안의 넓힘이고 판은 그대로다.
- **이름 복사.** `let y = $x`의 `x`가 계산 값이면 `y`의 줄은 `from` `x`, `origin` `computed`, `computed_from`(그 값의 것 그대로)이다.

**접기(판 5에서만).**

1. `suite_stop`은 기록에 하나까지이고, 그 단계의 테스트의 `leave` 바로 뒤에 열린 범위 밖에서 선다. `verdict`는 그 테스트를 접은 판정과 같고 머리 `suite.stop_on`에 그 낱말이 있어야 한다. 어긋나면 `Misplaced`다. 결과는 `RunResult::suite_stop`이다.
2. `not_run`의 `suite_stopped`는 `suite_stop` 뒤에만 선다(규칙 5를 넓힘). 그 테스트는 `미평가(묶음 중단)`이다. `suite_stop` 뒤에는 어떤 테스트의 `enter`도 서지 않는다(돈 테스트도, `enter`·`leave`만 쓴 테스트도): 남은 선택 테스트는 모두 `suite_stopped`다. 어기면 그 `enter`가 `Misplaced`다(판정 J143). 지금 파일의 파일 정리와 묶음 정리의 범위는 선다.
3. `suite_setup`·`suite_teardown` 범위와 경로 마디 `suite`는 머리에 `suite`가 있는 기록에만 선다. `suite_setup`은 어느 테스트의 `enter`보다 앞, `suite_teardown`은 모든 테스트의 `leave`(와 `not_run`) 뒤다. 묶음 준비의 실패는 `RunResult::suite_setup_failed`를 세우고, 그 뒤의 선택 테스트는 `enter`와 `leave` `suite_setup_failed`로 나가 `Error`(`suite_setup_failed`)다(`file_setup_failed`와 같은 규칙). 묶음 정리의 실패는 정리 실패다(`cleanup_failures`).
   - **묶음 범위의 단계.** 묶음 범위의 `enter`·`leave`의 단계는 그 부분의 키워드 줄이다(`hbs_engine.md`의 「실행 묶음」). 엔진이 묶음 범위의 보유를 놓는 줄(`action`과 `resource`의 `release`)은 묶음 범위의 단계를 싣는다: 정리 안이면 정리의 단계, 정리가 없으면 모든 항목 뒤 열린 범위 밖에서 준비의 단계(`suite`, `setup`)다. 접기는 단계로 그 범위를 가린다: 범위 밖의 해제가 준비의 단계를 실으면 그 준비가 선 묶음 범위(정리가 없는 것)의 것이고, 다른 묶음 단계는 `Misplaced`다. 단계 없는 엔진 해제(`resource`)는 열린 범위의 것이거나 범위 밖이면 마지막으로 떠난 파일 범위의 것이고, 묶음 범위의 것이 되지 않는다. 남은 파일 범위가 없거나 `suite_teardown`이 열린 뒤면 `Misplaced`다(판정 J143의 F3).
   - **묶음 범위의 해제 중의 제어 상실.** `control_lost`의 `engine_release` `file`이 묶음 범위의 단계를 실으면 그 범위의 해제 중의 상실이다: 범위 밖이면 그 준비의 단계를 지닌 정리 없는 묶음 범위의, 열린 `suite_teardown` 안이면 그 정리의 단계여야 한다. 파일 범위와 같이 그 범위에 `engine_released`와 정리 실패를 세운다(판정 J143의 F5).
4. 출처 `computed`의 줄에 그 근원 멤버(`from`, `computed_from`)가 없거나, 다른 출처의 줄에 있으면 `Misplaced`다. 접기는 값을 읽어 판정하지 않는다(6.4절. 원소의 `weak`도 읽지 않는다: 판정 불가는 판정 줄이 이미 적는다). CALC-N1의 구현은 둘을 더 본다: 근원의 원소 가운데 출처가 `computed`인 것(원소는 근원으로 푼 출처다), 그리고 장비가 준 값(`read`의 `values`, `event`의 알아들은 항목)의 출처 `computed`도 `Misplaced`다. 판 1~4의 기록에서는 출처 `computed`와 근원 멤버 모두 `Misplaced`다.
5. 머리의 `bench.devices[].layer`, `suite`, 입력 종류의 새 철자는 결과를 바꾸지 않는다(접기는 머리에서 판, 대상, `suite.stop_on`만 읽는다).

**종료 코드(7절).** 판 5의 `not_run` `suite_stopped`는 2를 주지 않는다: 선언한 정책대로 끝난 실행이고 끊긴 실행이 아니다. 그래서 `stop_on = ["fail"]`이고 첫 테스트가 실패해 멈춘 묶음은 1이다. 그 밖의 규칙(4가 먼저, 그 밖의 `not_run`은 2)은 그대로다.

**내보내기.** 판 번호는 그대로다(묶음 없는 기록의 바이트가 그대로다). 묶음 기록의 JUnit은 `<properties>`의 `dut_model` 뒤(시뮬레이션이 아니면 `dut_digest` 뒤)에 `<property>` 둘: `suite`(묶음 이름), `suite_digest`(묶음 파일의 다이제스트 글). CSV는 열을 더하지 않는다. `suite_stopped`의 돌지 않은 테스트는 다른 `not_run`처럼 한 행이다(`verdict` `not_evaluated`, `reason` `suite_stopped`, JUnit `skipped`). 계산 값을 결정한 줄의 `origin`은 `computed`다. 여러 기록을 한 보고서로 내는 것은 `hbs_cli.md`의 「실행 묶음」이다.

**표면(이 꾸러미, 진짜 철자).**

```rust
// hbs_schema::BenchLayer { Shared, Local }: + Copy. ALL, as_str, parse: shared local (벤치 모델과 한 철자 표)
// hbs_schema::StopOn { Fail, Inconclusive, Error }: ALL, as_str, parse, stops (hbs_bench.md 34.1)
pub mod version5 {                                 // hbs_record::version5
    pub struct DeviceLayers { pub address: Option<BenchLayer>, pub unit: Option<BenchLayer>,
        pub expect: Option<BenchLayer>, pub settings: Option<BenchLayer> }        // 머리 장비의 `layer`. + Copy, Default
    pub struct SuiteHeader { pub name: Name, pub input: Digest, pub stop_on: Vec<StopOn> }       // 머리의 `suite`
    pub struct SuiteStopEvent { pub step: StepRef, pub verdict: VerdictKind, pub at: Nanos, pub clock: ClockName }   // SUITE-N1: Verdict → VerdictKind
    pub struct ComputedInput { pub arg: Name, pub origin: Origin, pub not_known: bool } // `from`, `computed_from`의 원소. `not_known`: 판정 J132 4
}
```

기존 타입의 멤버와 갈래(`Header::suite`, `DeviceIdentity::layer`, `EventBody::SuiteStop`, `InputKind`·`ScopeKind`·`Flow`·`NotRunReason`의 갈래, `CommandValue::from`, `LetEvent::computed_from`, `VerdictEvent::computed_from`, `RunResult::suite_stop`·`suite_setup_failed`)는 그 몫의 구현 꾸러미가 더한다: 지금 더하면 이 크레이트 밖의 구조체 식과 빠짐없는 `match`가 깨지고(「시작한 쪽」의 전례), 접기의 규칙 없이 갈래만 서기 때문이다. `hbs_schema::Origin::Computed`는 CALC-N1이 더한다.

**CALC-N1이 더한 것.** `CommandValue::from`, `LetEvent::computed_from`, `VerdictEvent::computed_from`(모두 `Option<Vec<version5::ComputedInput>>`, 출처가 `computed`일 때만 `Some`, 빈 목록도 `Some`), `hbs_schema::Origin::Computed`, 접기 규칙 4, `RECORD_VERSION = 5`. 바이트는 `hbs_wire`가 쓰고 읽는다(`origin` 바로 뒤, 원소는 `{"arg","origin","weak"?}`). 수정 회차 1이 판정 J132 4로 `ComputedInput::not_known`(멤버 `weak`)을 더했다. 계산의 실패(`node_error`)의 철자는 `hbs_engine.md`의 「계산 코드 명령」이다: `cause`의 `kind`는 결과(`failed`, `rejected`), `text`는 팩의 `detail`이다.

**SUITE-N1이 더한 것.** 같은 판 5에 묶음의 몫을 더했다(판은 그대로 5다).

- 표면: `Header::suite: Option<version5::SuiteHeader>`(머리의 끝, `started_by` 뒤), `EventBody::SuiteStop(version5::SuiteStopEvent)`, `InputKind::Suite`·`SuiteScope`(`suite`, `suite_scope`), `ScopeKind::SuiteSetup`·`SuiteTeardown`(`suite_setup`, `suite_teardown`), `Flow::SuiteSetupFailed`(`suite_setup_failed`), `NotRunReason::SuiteStopped`(`suite_stopped`, `has_own_line`이 참: 그 줄은 `suite_stop`이다). `RunResult::suite_stop: Option<SuiteStopEvent>`, `RunResult::suite_setup_failed: bool`, 그리고 묶음 범위의 접기 `RunResult::suite_scope: Option<FileResult>`(준비와 정리의 뿌리, 정리 실패, 엔진의 해제: 파일 범위의 접기와 같은 꼴이고 `input`은 범위 파일의 다이제스트다. `files`에는 들지 않는다), `TestResult::suite_setup_failed: bool`(그 테스트가 `suite_setup_failed`로 떠났다: 오류(묶음 준비 실패)).
- **`SuiteStopEvent::verdict`는 `VerdictKind`다(계약 표면에서 바꿈).** 줄의 멤버는 판정 철자(`fail`, `inconclusive`, `error`)뿐이고 이유가 없다: `Verdict`로는 `inconclusive`를 이유 없이 읽을 수 없어 왕복이 되지 않는다. 정지 낱말도 이유를 가리지 않는다(`StopOn::stops`). 접기는 그 줄의 낱말이 테스트를 접은 판정의 낱말과 같은지 보고, 머리의 `stop_on`이 그 테스트의 판정에 맞는지는 접은 판정으로 본다.
- `NotRunReason::cut_line`은 `Option<NotEvaluatedReason>`이 되었다: 묶음 중단은 테스트 사이에 오므로 끊는 줄이 없다(`None`).
- 접기의 읽기: 규칙 1은 바로 앞 줄이 그 테스트의 `leave`인지로 본다(`Folder`가 떠난 테스트의 단계와 판정을 한 줄 동안 쥔다). 규칙 3: `suite_setup`은 어느 테스트, 파일 범위, `not_run`보다 앞에 한 번이고, `suite_teardown`이 열린 뒤에는 테스트, 파일 범위, `not_run`, `suite_stop`이 서지 않는다. 경로 첫 마디 `suite`는 묶음 범위의 `enter`에만 서고(파일 범위나 테스트의 경로에 `suite`가 있으면 `Misplaced`), 묶음 범위의 경로는 정확히 `suite`, `setup`·`teardown`이다. 흐름 `suite_setup_failed`는 머리에 `suite`가 있는 기록에만 선다. 판 5보다 앞의 머리에 `suite`나 입력 종류 `suite`·`suite_scope`가 있으면 `Misplaced { n: 0 }`이다. 규칙 2의 넓힘: `suite_stop`을 쥔 뒤의 테스트 `enter`는 `Misplaced`다(`Folder::enter`). 해제(규칙 3의 묶음 범위의 단계): 범위 밖의 `action`·`resource` 해제가 경로 `suite`로 시작하면 `Folder::suite_released`가 받는다. 그 단계는 정리 없는 묶음 범위의 준비의 단계와 같아야 한다(`released_outside`, 파일 범위의 제어 상실이 범위를 찾는 길과 같다). 단계 없는 범위 밖 해제는 `file_released`가 마지막 파일 범위에 주고, 묶음 범위로 넘어가는 길은 없다. `suite_teardown`이 열린 뒤의 그런 해제는 `Misplaced`다. 범위 밖의 `control_lost`(`engine_release` `file`)도 `released_outside`로 범위를 찾고, 범위 안이면 열린 `file_teardown`이나 `suite_teardown`의 단계와 같아야 한다.
- 종료 코드: `not_run`의 이유가 `suite_stopped`뿐이면 2를 주지 않는다.
- 내보내기: 묶음 기록의 JUnit `<properties>`에 `dut_model`(없으면 `dut_digest`) 뒤 `suite`, `suite_digest`를 더했다(폴더 하나의 내보내기. 여러 폴더는 SUITE-N2가 `hbs_cli`에 구현했다: `hbs_cli.md`의 「여러 기록의 내보내기」. 폴더마다의 바이트는 이 절 그대로다).
- `TestFold`(새 공개 타입): 엔진의 중단 정책이 테스트의 판정을 기록의 접기 그대로 읽는 길이다. 줄을 차례로 받아 테스트의 `enter`부터 `leave`까지를 그 테스트 하나의 `Folder`로 접고, `leave` 바로 뒤에 `left()`가 판정을 준다. 테스트 밖의 줄은 보지 않고 테스트 하나의 열린 범위만 쥔다.
- 시험: `tests/suites/`(`a_suite_stopped_by_its_policy_folds_and_exits_1`, `each_misplaced_suite_line_does_not_fold`, `only_a_header_of_version_5_names_a_suite`, `a_failed_suite_setup_fails_each_test_and_its_teardown_is_a_cleanup`, `a_release_of_a_suite_scope_is_the_suites_by_its_step`, `the_fold_of_one_test_gives_the_records_verdict_at_its_leave`. 수정 회차 1: `suite_stop` 뒤의 테스트 `enter` 둘(돈 테스트, `enter`·`leave`만 쓴 테스트)과 두 번째 `suite_stop`, 단계로 가리는 묶음 범위의 해제(`action`, `resource`, 정리 안, 정리 뒤, 단계 없는 해제), 묶음 범위의 해제 중 제어 상실). `nightly.run.jsonl`의 줄마다의 왕복과 접기(종료 1)는 `hbs_wire`의 `tests/suite_lines/`, `v5.lines`의 묶음 줄(`suite_setup_failed`)도 그 시험이다. JUnit의 두 속성은 `hbs_cli`의 `tests/suites`가 실제 실행의 기록으로 본다.

**ENG-LATE가 더한 것(판정 J128).** 같은 판 5에 사다리의 늦은 결과의 몫을 더했다(판은 그대로 5다. 판 5는 아직 내보낸 적이 없는 판이다).

- **뜻.** 사다리가 `end_adapter`나 `restart_safe_only` 걸음의 기한에 접속점의 채널을 `unknown`으로 닫은 뒤에 온 그 걸음의 답이다(`hbs_engine.md` 17.9.1절). `connection` 줄의 `action` 넷이다:
  - `restarted_late`: 안전 전용 재시작이 늦게 성공해 연결을 열었다. 엔진은 그 연결에 아무것도 보내지 않고 그 어댑터를 끝낸다. `detail`은 없다.
  - `restart_failed_late`: 늦은 재시작이 실패했다. `detail`은 호스트가 준 원인 그대로다.
  - `ended_late`: 그 뒤의 어댑터 종료가 확인되었다(사다리의 종료가 늦게 답했거나, 엔진이 늦게 연 어댑터를 끝냈다). `detail`은 없다.
  - `end_failed_late`: 그 종료가 확인되지 않았다. `detail`은 호스트가 준 원인 그대로다.
- **자리와 접기.** 다른 `connection` 줄처럼 상태 사실이고 판정도 결함도 만들지 않는다. 끝 상태(기한에 쓴 `unknown`)를 바꾸지 않는다. 그 접속점의 `unknown` 끝 상태 줄과 사다리의 `unknown` 줄 뒤, 꼬리 앞에 선다(엔진이 그렇게 쓴다. 접기는 차례를 보지 않는다). 판 1~4 기록에서는 넷 모두 `Misplaced`다(`fold.rs`의 `LATE_CONNECTION_SINCE`).
- **표면.** `ConnectionAction::{RestartedLate, RestartFailedLate, EndedLate, EndFailedLate}`와 `ConnectionAction::is_late()`(넷이면 참).
- **시험.** `tests/stage_three/mod.rs`의 `stage_three_spelling_tables_keep_their_distinctions`(철자 표)와 `late_connection_lines_stand_only_from_version_5`(판 5에서 넷이 상태 사실로 접히고 끝 상태는 그대로, 판 1~4에서 `Misplaced`, 앞 판의 넷은 모든 판에서 접힘, `is_late`. 잡는 변이: 판 5에서 거부함, 앞 판에서 받음, 앞 판의 동작을 늦은 것으로 셈). 바이트는 `hbs_wire`의 `tests/late_lines/`가 `v5.lines`의 n 11~14로 본다.

**내보내기의 근원(판정 J132 1).** 이 판의 내보내기(JUnit, CSV, 줄 단위 CSV)는 결정한 줄의 `origin`을 그대로 싣는다: 계산 값이면 `computed`다. 근원(`from`, `computed_from`)은 내보내기 판 2에 싣지 않는다(위 「내보내기」: CSV는 열을 더하지 않는다). 근원은 기록에 있다. 근원의 열은 뒤의 내보내기 판 변경(3단계)이 다룬다. 초안 DRAFT-2 5.6의 수용 5는 「`from`이 기록에 실린다」로 읽는다(주도 세션의 판정 J132 1).

**손 기준.** `fixtures/s11/suites/nightly.run.jsonl`(묶음 실행), `fixtures/s11/calc/calc.run.jsonl`(계산, 머리의 자리 표시는 `fixtures/README.md`), `fixtures/s11/record5/v5.lines`(그 밖의 꼴. n 11~14는 ENG-LATE의 늦은 결과), `fixtures/s11/record5/record-version.cases`.

**시험(이 판).** `src/version5.rs`의 `the_spellings_of_version_5_are_the_contracts`(층이 없는 장비의 값, 멈춤 낱말), `hbs_schema`의 `src/label.rs`의 `each_bench_layer_reads_back`과 `each_stop_word_reads_back_and_stops_on_its_own_verdict_only`(새 라벨의 철자와 읽기, `stops`). 접기, 종료 코드, 내보내기의 시험은 그 몫의 구현 꾸러미가 쓴다: `tests/fold/mod.rs`의 판 5 읽기와 판 1~4의 `Misplaced`, `nightly.run.jsonl`의 결과와 종료 1, `v5.lines`의 줄마다의 접기. CALC-N1의 시험: `tests/fold/mod.rs`의 `the_record_version_is_5_and_versions_1_to_4_are_still_read`, `tests/computed/`(판 5에서 계산 줄의 접기와 약한 근원, 판 1~4의 `Misplaced`, 규칙 4의 여섯 꼴과 장비 값의 `computed`, 계산 줄 없는 판 5가 판 4처럼 접힘). `v5.lines`의 계산 줄 셋의 바이트는 `hbs_wire`의 `tests/computed_lines/`, 엔진이 쓰는 계산 줄은 `hbs_engine`의 `tests/stage_two/calc.rs`, `calc.run.jsonl`은 `hbs_cli`의 `tests/calc/`가 본다.

## 내보내기 판 2 (FX-ENG1, FR-VER-13·GEN-X-08·GEN-R-18)

`EXPORT_VERSION`은 2다. 판 1(아래 절)의 규칙은 그대로이고 아래를 더한다. 언어 옵션은 여전히 바이트에 영향을 주지 않는다.

- **실행한 DUT 프로필(GEN-X-08).** 기록 머리의 `dut`(이름과 다이제스트)를 싣는다. JUnit은 `<properties>` 안의 `clock` 다음 `<property>` 요소 둘이다: 이름 `dut`(값은 프로필 이름)와 `dut_digest`(다이제스트 글). `testsuite`의 속성이 아니다. CSV는 `verification` 다음 열 `dut`, `dut_digest`이고 모든 행에 같은 값이다. 그래서 같은 테스트를 다른 보드로 돌린 결과는 바이트가 다르다.
- **DUT 모델(FR-VER-13).** 시뮬레이션 실행에만 있다. 머리의 `sim_model`이 없으면(DUT 모델 없음) 글 `none`, 있으면 그 모델의 다이제스트 글이다. JUnit은 `dut_digest` 다음 `<property>` 요소 `dut_model`, CSV는 `dut_digest` 다음 열 `dut_model`이다. 벤치 실행에는 그 요소가 없고 열은 비어 있다.
- **실패의 근거(FR-VER-13).** 판정이 실패, 판정 불가, 오류인 테스트는 결정한 줄을 싣는다: 그 테스트의 판정 줄 가운데 판정이 테스트의 판정과 같은 첫 줄(기록 순서)이다. 그런 줄이 없으면(동작의 오류, 제어 상실 같은 것) 근거가 없다. 근거는 기록에 있는 사실뿐이다.
  - `evidence_line`: 그 줄의 물리 줄 번호(기록의 단계).
  - `expected`: 실행 폴더의 입력 사본에서 그 줄의 내용을 앞뒤 공백 없이 쓴 그대로. 사본은 다이제스트를 확인하고 읽으며, 없거나 다르면 판 1처럼 내보내기가 원인과 함께 실패한다.
  - `observed`: 그 판정 줄이 기록한 `value`의 글. 양은 수와 기호(`0.25 A`), 낱말과 글은 쓴 그대로, 바이트는 소문자 16진, 주소는 십진이다. 값이 없으면 없다.
  - `origin`: 그 판정 줄이 기록한 출처의 철자. 없으면 없다.
  - JUnit은 `failure`나 `error` 요소의 속성 `evidence_line`, `expected`, `observed`, `origin`이다(`message` 다음, 없는 것은 쓰지 않는다). CSV는 `dut_model` 다음 열 `evidence_line`, `expected`, `observed`, `origin`이고 근거가 없으면 비어 있다.
  - **머리의 입력에 없는 파일의 줄(FX-MEAS2, FX-MEAS 요청 6).** 결정한 줄이 머리의 입력에 없는 파일(팩의 그룹 파일: 머리는 팩을 적고 그 파일을 적지 않는다. 예: `call lab.check_voltage`의 `expect`)에 있으면 실행에 그 파일의 사본이 없다. 그 사본은 읽지 않고(`load`를 부르지 않는다) `expected`가 빈 글이다: CSV는 빈 칸, JUnit은 `expected=""`. `evidence_line`(그 파일의 물리 줄), `observed`, `origin`은 위와 같이(판 4의 사람의 줄이면 그 답과 `operator_answer`) 싣고 내보내기는 이어 간다. 결정한 줄이 테스트를 끊은 `operator` 줄(FX-ASK1)이어도 같다. 전에는 그 사본을 찾다 내보내기 전체가 `InputUnavailable`로 실패했다. 머리가 적은 입력(들여온 파일 포함)의 사본이 없거나 다르거나 그 줄이 없으면 지금처럼 원인과 함께 실패한다. 줄 단위 내보내기의 `text`와 같은 규칙이다(아래 「사본」). 판 2의 바이트가 바뀐 것은 전에 실패하던 이 경우뿐이고 `EXPORT_VERSION`은 2 그대로다.
- **테스트 파일의 신원(GEN-R-18).** `id`가 없는 테스트의 classname과 `file`(CSV의 `file` 열, JUnit의 `file` 속성)은 머리 `inputs[].path`를 쓴 꼴에 기대지 않게 고친 글이다: 가름표는 `/`, `.` 마디는 없고, `..`는 앞 마디를 되돌린다(`tests\boot.hbt`, `./tests/boot.hbt`, `tests/x/../boot.hbt`는 모두 `tests/boot.hbt`). 절대 경로(`/`나 `\`로 시작하거나 첫 마디에 `:`가 있는 경로, 드라이브와 UNC 포함)는 그 PC의 폴더(사용자 이름이 들 수 있다)라 싣지 않고, 그 파일은 입력 다이제스트로 이름 붙인다. 고친 글이 같은 다이제스트에 둘 이상이면 판 1처럼 다이제스트다. 기록은 받은 경로 글을 그대로 지닌다(4.2절): 프로젝트 상대 경로를 기록에 쓰는 것은 기록을 쓰는 쪽(`hbs_cli`)의 몫이다.
- **접기 결과.** 근거를 위해 `LineResult::evidence`가 실패, 판정 불가, 오류인 판정 줄의 `value`와 `origin`을 기록 그대로 지닌다(둘 다 없으면 `None`). 다른 판정의 줄은 `None`이다. fold는 값을 읽어 판정하지 않으므로 판정과 종료 코드는 바뀌지 않는다(6.4절).
- CSV 머리: `export_version,kind,source,rehearsal,file,line,id,title,verdict,reason,checks,verification,dut,dut_digest,dut_model,evidence_line,expected,observed,origin`.
- **사람의 정지(FX-STOP, 기록 판 2).** 판 2에 열을 더하지 않고 싣는다. 정지가 끊은 테스트(`Aborted`, `TestResult::stopped`)의 이유는 그 정지의 종류다: `reason` 열과 JUnit `error`의 `message`가 `stop`이나 `second_stop`. 선택했으나 정지 때문에 돌지 않은 테스트(`RunResult::not_run`)는 들어간 테스트들 뒤에 기록 순서로 한 행씩 온다: `verdict` `not_evaluated`, `reason` `stopped`, `checks` 0, JUnit은 `skipped`. 실행 단위 `[run]`의 이유에 정지의 종류를 기록 순서로 더한다(`control_lost` 다음). FX-ENG4: 다른 끝이 남긴 돌지 않은 테스트도 같은 행으로 오고(`reason`은 그 끝의 철자), `[run]`의 이유에는 줄이 따로 없는 끝의 철자(`stopped`, `control_lost`, `port_lost` 밖의 것)를 fault 종류 다음에 한 번씩 더한다. 그래서 테스트가 하나도 들어가지 않고 끝났어도 `[run]`은 `no_tests`가 아니라 그 끝의 오류다. 손 기준은 `fixtures/s7/stop/`의 `first-stop`, `second-stop`(재생 상대, `hbs run`), `debug-stop`(실제 시뮬레이터, 디버그 Stop)의 csv와 xml이다. FX-END(기록 판 3의 `run_end`): 자기 줄이 없는 끝이 끊은 테스트(`Aborted`, `TestResult::cut_by`)의 이유는 그 끝의 철자이고(사람의 정지는 지금처럼 정지의 종류), `[run]`의 이유는 그 끝을 `run_end` 줄에서도 읽는다(같은 철자는 한 번). 그래서 남은 테스트가 없어도 `[run]`이 그 끝의 오류다. 손 기준은 `fixtures/s7/ends/`의 `make-safe`, `identity-mismatch`의 csv와 xml이다.
- 손 기준 `fixtures/s7/export/`의 xml과 csv 아홉 파일(찢긴 기록의 `torn-tail.csv` 포함, FX-CLI와 FX-MRG)을 판 2로 손으로 고쳤다. `outcomes.tsv`(판정 대응표)는 바뀌지 않았다. 시험: `hbs_record`의 `tests/export/`(근거, DUT 프로필, 모델 없음, 경로의 신원), `hbs_cli`의 `tests/export/`(같은 손 기준).

### 줄 단위 내보내기 판 1 (FX-MEAS, 판정 99의 GEN-R-17)

내보내기 판 2(JUnit, CSV)는 테스트 단위 한 행이라 잰 값, 경계, 단위가 없었다. 측정을 쓰는 외부 도구(생산 테스트, 추세 보기)는 `run.jsonl`을 직접 해석해야 했다. 새 형식 하나를 더한다. 판 2의 두 형식과 그 바이트는 그대로다.

```rust
pub const LINE_EXPORT_VERSION: u32 = 1;
pub struct RecordLines { /* 비공개 */ }                                  // Clone, Debug, Default, PartialEq, Eq
impl RecordLines { pub fn new() -> RecordLines; pub fn push(&mut self, event: &Event); }
pub fn export_lines(header: &Header, run: &RunResult, lines: &RecordLines,
    load: impl FnMut(&Digest) -> Result<ExportSource, ExportError>) -> Result<String, ExportError>;
```

- **모으기(`RecordLines`).** 기록을 줄마다 넘겨받는다(`push`). 기록을 쥐지 않고 판정 줄(`verdict`)과 측정 줄(`let`)만 기록 순서로 쥔다. 테스트의 `enter`가 그 뒤 줄의 자리(테스트의 단계와 제목)를 열고 그 `leave`가 닫는다. 파일의 준비와 정리(`file_setup`, `file_teardown`)도 같다. 다른 줄은 넘긴다. 줄마다 접는 읽기(`RecordFold`, `hbs_run_store::fold_run_to_torn`의 `observe`)가 같은 줄을 여기에도 넘긴다. `RunResult`에 멤버를 더하지 않았다: 범위 밖 크레이트가 그 구조체를 구조체 식으로 짓는다.
- **바이트.** UTF-8, BOM 없음, CRLF, 머리 행 하나, 그다음 모은 줄마다 한 행(기록 순서). 쉼표, 큰따옴표, CR, LF가 든 칸은 큰따옴표로 감싸고 안의 큰따옴표는 두 번 쓴다(판 2의 CSV와 같다). 언어 선택은 바이트를 바꾸지 않는다.
- **열.** `export_version,source,rehearsal,dut,file,test_line,id,title,n,kind,part,line_file,line,text,mode,name,verdict,reason,value,unit,origin,samples,op,min,min_unit,min_from,max,max_unit,max_from,clock,from_ns,to_ns`.

  | 열 | 값 |
  |---|---|
  | `export_version` | `LINE_EXPORT_VERSION`(1) |
  | `source`, `rehearsal` | 머리의 `target`(원천: `simulated`, `bench`)과 접기의 연습 표지(`true`, `false`) |
  | `dut` | 머리의 `dut` 이름 |
  | `file`, `test_line`, `id`, `title` | 그 줄이 선 테스트: 테스트 파일(판 2의 `file`과 같은 이름: 프로젝트 상대 경로, 절대 경로나 모호한 경로면 다이제스트), `test` 줄의 물리 줄, 입력 사본에서 읽은 `id`, 기록의 제목. 파일의 준비·정리의 줄은 `file`만 있다 |
  | `n` | 기록 줄 번호 |
  | `kind` | `verdict`(판정 줄) 또는 `measurement`(`let` 줄, 설계 6.4절: `let`은 측정값으로 기록된다). 창 안의 `let`은 기록에 판정 줄(`mode` `let`)과 `let` 줄이 둘 다 있으므로 두 행이다 |
  | `part` | 단계 경로의 `setup`, `teardown`, 그 밖은 `body` |
  | `line_file`, `line`, `text` | 그 줄의 파일(같은 이름 규칙), 물리 줄, 입력 사본에서 그 줄의 내용을 앞뒤 공백 없이 쓴 그대로. 돌지 않은 범위의 판정 줄(`unrun`)은 계획한 줄(`planned_step`)이다 |
  | `mode` | 판정 줄의 `mode` 철자. 측정 줄은 비어 있다 |
  | `name` | 측정 줄의 이름(`$` 없음). 판정 줄은 비어 있다 |
  | `verdict`, `reason` | 판정 줄의 판정 낱말과 이유의 철자(판 2와 같은 철자). 측정 줄은 비어 있다 |
  | `value`, `unit` | 그 줄이 기록한 값. 양은 수(표준 글)와 단위 기호로 나눈다. 이 판이 모르는 단위의 양은 쓴 수와 기호 그대로다. 그 밖의 값은 판 2의 `observed`와 같은 글이고 `unit`이 비어 있다. 값이 없으면 둘 다 비어 있다 |
  | `origin` | 그 줄의 출처 철자. 없으면 비어 있다 |
  | `samples` | 판정 줄의 표본 수(기록 그대로, 미평가의 0 포함). 측정 줄은 비어 있다 |
  | `op`, `min`, `min_unit`, `min_from`, `max`, `max_unit`, `max_from` | 판정 줄의 조건을 입력 사본에 쓴 그대로 읽은 비교와 끝. 아래 「경계」 |
  | `clock`, `from_ns`, `to_ns` | 그 줄의 시계 철자와 증거 구간 `evidence`의 두 끝(ns). 이른 쪽 끝을 모르면(`null`) `from_ns`가 비어 있다. 증거 구간이 없으면 둘 다 비어 있다 |

- **경계.** 판정 줄은 경계를 싣지 않는다(4.2절의 `verdict` 멤버). 그래서 경계는 그 줄의 입력 사본, 곧 판 2가 `expected`를 읽는 같은 사본에서 조건을 쓴 그대로 읽는다(`hbs_script::parse`). 계획이나 프로필에서 다시 계산하지 않는다(판정의 판단 2).
  - `op`는 쓴 비교다: `in`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `contains`, `matches`. 사건이 일어나는지만 보는 줄(조건 없이 읽기만)과 조건이 없는 줄(`let`의 판정 줄)은 비어 있다.
  - `in L .. H`는 `min`이 L, `max`가 H다(양 끝 포함). `>=`와 `>`는 `min`, `<=`와 `<`는 `max`다. 포함인지는 `op`가 말한다.
  - `==`, `!=`(허용 오차 `+-`가 있어도), `contains`, `matches`는 끝을 쓰지 않는다. 허용 오차의 끝은 계산해야 나오는 값이라 싣지 않는다.
  - 끝이 쓴 수면 `min`(`max`)과 `min_unit`(`max_unit`)이 그 수와 쓴 단위다. 단위 없는 수와 정수는 십진 글이다(`0x10`은 `16`).
  - 끝이 참조면 값은 기록에 없으므로 비어 있고 `min_from`(`max_from`)이 그 출처다: `$dut.<경로>`는 프로필 경로(`rail.vbat.max`, `role.main.rail.min`. 한계 항목의 `limit`과 같은 꼴), `$이름`은 `$이름`(필드가 있으면 `$이름.필드`). 쓴 수의 끝은 출처가 비어 있다.
- **사본.** 사본을 읽고 확인하는 규칙은 판 2와 같다: 테스트의 `id`를 읽으려고 그 테스트 파일의 사본을, 줄의 글과 경계를 읽으려고 그 줄 파일의 사본을 다이제스트로 확인하고 한 번씩 읽는다. 없거나 다르면, 사본에 그 테스트 줄이나 그 줄이 없으면, 한 테스트에 `id`가 둘이면, 접기의 원천이 머리와 다르면 내보내기가 원인과 함께 실패한다(`ExportError`의 같은 갈래). 다만 머리의 입력에 없는 파일(팩의 그룹 파일: 머리는 팩을 적고 그 파일을 적지 않는다)은 실행에 사본이 없으므로 읽지 않는다: 그 줄의 `line_file`은 다이제스트이고 `text`와 경계가 비어 있다.
- **기록 판.** 판 1~4의 기록을 모두 내보낸다. 줄의 멤버를 기록 그대로 옮길 뿐이므로 판마다 다른 규칙이 없다. 판 4의 판정한 `ask`는 그 `ask` 줄의 답과 시간을 싣는다(「기록 판 4: 사람의 줄」).
- **진입점(판정 97).** 명령줄은 `hbs export <폴더> --format csv-lines`다(`hbs_cli.md`의 FX-MEAS 절). 결과 화면의 [줄 단위 CSV로 내보내기]는 FX-MEAS2가 더했다(아래 하위 절).
- **미완 기록(BB-FN, 판정 BB-X의 BB-X-2).** 이 판에는 실행 단위 행이 없어, 미완 기록(꼬리가 없거나 마지막 줄이 찢긴 기록)의 줄 단위 내보내기는 그 줄까지의 행을 싣고 바이트로는 미완을 말하지 않는다. 바이트와 판은 그대로다. 미완은 진입점이 바이트 밖에서 말한다: 명령줄은 세 형식 모두 stderr의 알림이다(`hbs_cli.md` 「FR 수정 FX-CLI」의 `hbs export` 문단 아래 「꼬리 줄이 없는 기록」).
- **손 기준(손으로 씀).** `hbs_record::fixtures`의 `LINES_SUITE`(`fixtures/s2/runs/suite.run.jsonl`, 기록 판 1: `let` 둘, 창, `for`, `never`, `always`, `$idle` 끝, 반복, `wait until`, `watch never`, 앞의 실패가 남긴 미평가), `LINES_SIM_LOST_CUT`(`fixtures/s7/ports/sim_lost.run.jsonl`, 판 3: 포트 상실이 끊은 줄 셋, 값·출처·시각 없음), `LINES_RAILS`(`fixtures/s9/measurements/rails.run.jsonl`과 `rails.hbt`, 판 3: 파일 준비의 판정 줄, 측정 하나, `$dut.role.main.rail.min .. $dut.role.main.rail.max`, 쓴 상한, 허용 오차, `$floor` 끝, 실패한 범위와 그것이 남긴 미평가), `LINES_NONE`(머리 행만). CRLF를 탈출 `\r\n`으로 쓴 Rust 글이다. `rails.run.jsonl`도 손으로 썼다(`input_digest`는 가짜 `sha256:000…`). 실제 `hbs.exe`와 시뮬레이터가 `rails.hbt`를 `board_a`로 돈 실행의 줄 단위 내보내기가 `LINES_RAILS`와 같다(시험).
- **시험.** `hbs_record`의 `tests/lines/`(손 기준 셋, 조건의 꼴마다의 끝, 값의 꼴과 빈 칸, 측정 줄, 들여온 파일과 팩 파일의 줄, 돌지 않은 줄, 범위의 주인, 사본의 실패, 판 2의 바이트), `hbs_cli`의 `tests/fx_meas/`(실제 `hbs.exe`: 판 1·3 손 기록의 손 기준, 두 언어, 판 2의 형식과 모르는 형식, `rails.hbt`의 실제 실행, 회귀 fixture 다섯 보드의 실행과 그 줄 단위 내보내기).

#### FX-MEAS2 · 한 짓기와 결과 화면 (판정 99의 GEN-R-17 화면 몫, FX-MEAS 요청 1·3·6)

```rust
pub enum ExportKind { Report(ExportFormat), Lines }                     // Clone, Copy, Debug, PartialEq, Eq
impl From<ExportFormat> for ExportKind;                                 // Report(format)
pub fn export_report(header: &Header, run: &RunResult, lines: &RecordLines, kind: ExportKind,
    load: impl FnMut(&Digest) -> Result<ExportSource, ExportError>) -> Result<String, ExportError>;
```

- **한 짓기(판단 1).** `export_report`는 `kind`가 `Report(format)`이면 `export(header, run, format, load)`, `Lines`이면 `export_lines(header, run, lines, load)`다. 바이트와 실패는 그 함수의 것 그대로다. `Report`는 `lines`를 읽지 않는다. 명령줄(`hbs export`, `hbs_cli.md` FX-MEAS2 절)과 결과 화면(`hbs_runs::RunResults::export`, `hbs_runs.md` FX-MEAS2 절)이 둘 다 이 함수로 짓는다. 화면 쪽에 따로 짓는 코드는 없다.
- **`ExportKind`.** FX-MEAS가 `hbs_cli`에 둔 같은 이름의 종류를 이 크레이트로 옮겼다. `hbs_cli::ExportKind`와 `hbs_runs::ExportKind`는 이 타입을 다시 내보낸 것이다. `--format`의 `junit`, `csv`, `csv-lines`가 `Report(Junit)`, `Report(Csv)`, `Lines`다.
- **판 2의 근거(요청 6).** 위 「실패의 근거」의 머리의 입력에 없는 파일의 줄. 손 기준(손으로 씀): `fixtures/s9/measurements/group_fail.run.jsonl`(기록 판 3, 회귀 fixture `fixtures/s8/multi_profile`의 `nova_base`로 `group_fail.hbt`를 돈 실행. `lab.check_voltage`의 창, 팩의 `commands/check.hbt` 10행이 3.3 V로 실패한다. `tool.version`, `started_utc`, 설치 자리의 절대 경로를 `*`로, `input_digest`를 가짜 `sha256:000…`으로 가렸다)과 `hbs_record::fixtures`의 `GROUP_FAIL_CSV`(CRLF를 탈출 `\r\n`으로 쓴 Rust 글), `GROUP_FAIL_JUNIT`. `TEXT_RUN_GROUP_FAIL`, `TEXT_GROUP_FAIL_TEST`, `GROUP_FAIL_TEST_HEX`는 그 기록과 테스트 파일, 사본의 이름이다. 실제 `hbs.exe`와 시뮬레이터가 그 테스트를 돈 실행의 판 2 내보내기도 이 손 기준과 같다(시험). 지금 손 기준(`fixtures/s7/`)의 바이트는 그대로다.
- **시험.** `hbs_record`의 `tests/group_evidence/`(머리에 없는 파일의 근거: 빈 `expected`, 그 사본을 묻지 않음, 다른 바이트는 그대로. 머리가 적은 파일은 사본이 없거나 다르거나 줄이 없으면 실패. 종류마다 그 함수의 보고), `hbs_cli`의 `tests/fx_meas/group_file.rs`(실제 `hbs.exe`: 손 기록의 손 기준, 두 언어, 실제 실행의 같은 바이트).

## 내보내기 판 1 (S7-CX, 기존 계약 19)

`export(&Header, &RunResult, ExportFormat, load)`은 같은 기록의 머리와 접은 결과를 받아 UTF-8 문자열 또는 표현할 수 없는 이유를 돌려준다. `ExportFormat::Junit`과 `ExportFormat::Csv`가 있다. 호출자의 load는 실행 폴더에 보관한 입력 사본을 읽고 바이트에서 확인한 digest와 원문을 제공한다. 내보내기는 기록의 digest와 일치하는 테스트 입력을 한 번씩 해석한다. 사본 누락·해시 불일치·해당 물리 줄에 테스트 없음·한 테스트의 복수 id는 오류다. 시각과 검증을 추정하지 않는다. 언어 옵션은 이 형식의 바이트에 영향을 주지 않는다. 역할별 능력 검증은 머리에 있는 순서와 철자로 싣는다. 없으면 빈 칸이다. 연습은 원천과 함께 별도 표시한다.

- JUnit은 LF를 쓰고 XML 선언 뒤에 testsuite 하나를 둔다. 묶음 이름은 `hbs [simulated]` 또는 `hbs [bench]`이며 연습 표지가 있으면 ` [rehearsal]`을 붙인다. properties에 export_version, 기록의 run과 clock, 역할·능력별 검증을 넣는다. 명시 id가 있으면 classname은 hbs.id, name은 선언된 id이고 file과 title은 기록의 경로와 제목이다. id가 없는 testcase의 classname은 해당 입력의 경로, 같은 다이제스트로 경로가 여럿이거나 경로가 없으면 원천 digest다. 이 경우 원문 제목은 name, 물리 줄은 line, 실제 판정 줄 수는 checks다.
- 통과는 빈 testcase, 실패는 failure, 오류·중단·판정 불가는 error, 미평가·건너뜀·판정 없음은 skipped다. message에 원래 사유 철자를 싣고, 판정 없음은 no_verdict_line과 checks=0이다. 종료되지 않은 기록, 제어 상실, 거부·사고, 확인되지 않은 끝 상태는 실행 수준의 별도 testcase `[run]`에 error로 싣는다. 완료했으나 테스트가 하나도 없으면 같은 자리에 skipped를 쓴다. 묶음의 tests는 실행 수준 항목을 포함한 testcase 수다. 실행 수준 행의 checks는 비어 있다.
- CSV는 UTF-8, BOM 없음, CRLF, 표 머리와 테스트별 행이다. 열은 `export_version,kind,source,rehearsal,file,line,id,title,verdict,reason,checks,verification`이다. kind는 test 또는 run이다. verdict의 영어 기계 철자과 reason의 원철자를 나눠 보존한다. 쉼표, 인용 부호, CR 또는 LF가 있는 셀은 큰따옴표로 감싸며 안의 큰따옴표는 두 번 쓴다. run 행은 파일·줄·제목·판정 줄 수가 빈다.
- 문서 속 사용자 글의 XML 유효 문자는 이스케이프하며 속성의 탭·LF·CR도 문자 참조로 보존한다. XML 1.0에서 표현할 수 없는 문자는 그 코드값을 가진 오류다. CSV의 원문은 그대로 남긴다. 결과의 원천이 머리와 다르면 두 형식 모두 거부한다.

손 기준은 `fixtures/s7/export/`에 있다. 별표는 기존 손 기록이 경로와 실행 이름에 사용한 실제 값이다. 기존 1단계 기록 `no_verdict.run.jsonl`과 함께 읽는다.

실행 단위 [run]의 이유는 incomplete, control_lost, refused, arm.<상태>, 기록 순서의 fault 종류, 확인되지 않은 끝 상태의 <역할>/<채널>=<상태> 순으로 적는다. 여러 이유는 세미콜론과 공백 하나로 잇는다. confirmed는 오류를 더하지 않는다. 완료되고 테스트가 없으며 다른 오류가 없으면 no_tests로 건너뛴다. 한 입력 digest가 여러 경로에 있으면 테스트 행의 file에는 그 digest를 쓴다.

## AI 조작: 테스트 id의 읽기 (계약 59, 꾸러미 AIC-F 수정 회차 2)

- `pub fn input_test_ids(header: &Header, digest: &Digest, document: &TextDocument) -> Result<HashMap<u32, Option<Name>>, ExportError>`: 입력 사본의 테스트마다 그 `test` 줄의 1부터 센 줄로 id(`id` 줄의 이름, 없으면 `None`)를 준다. `id` 줄이 둘인 테스트는 `ExportError::AmbiguousId`다. CSV 내보내기가 테스트의 id를 짓는 그 읽기다. 기록된 경로의 확장자가 `.py`인 입력은 `def` 줄의 함수 이름이 id이고, `.csv`인 입력의 테스트에는 id가 없다(ADR 0076). `hbs_runs::RunResults::test_id`가 이것으로 AI 조작 `get_record`의 `tests[].id`를 준다.

## 기록 판 6: 슬롯, 순서 기대, 끝 읽기 (계약 변경 SLOT-C, ADR 0067)

[ADR 0067](../adr/0067-slot-time-and-ordered-expectations.md)의 기록 몫이다. 바이트는 `hbs_wire.md`의 「SLOT-C」, 손 기준은 `fixtures/s13/slot/record6/`이다. 걷기가 줄을 쓰는 차례는 `hbs_engine.md`의 「SLOT-C」다.

**판.** `RECORD_VERSION`은 6이 된다. 올리는 것은 꾸러미 SLOT-N2다: `RECORD_VERSION = 6`, `RECORD_VERSIONS_READ = [1, 2, 3, 4, 5, 6]`, 판 고정 시험, 기준 기록의 머리를 판 6으로 견주는 시험 도움이 읽는 사례 파일(`fixtures/s13/slot/record6/record-version.cases`: 판 1·3·4·5·6의 머리 앞부분). SLOT-N2가 올렸다: 이 크레이트는 판 6을 쓰고 판 1~6을 읽는다.

**판 1~5.** 기록과 기준 기록의 바이트는 그대로이고 지금처럼 접힌다. 판 6의 새 줄, 새 멤버, 새 철자는 판 1~5의 기록에 자리가 없다: `Misplaced`. 슬롯이 없는 판 6 기록의 본문 바이트는 판 5의 것과 같고 머리의 `record`만 다르다.

**철자 표.** 판 6이 4.3절의 닫힌 표에 더하는 것이다.

| 라벨 | 더하는 철자 | 뜻 |
|---|---|---|
| `Mode` | `expect_at_end` | 끝 읽기(`expect C at end`)의 판정 줄 |
| `VerdictNote` | `slot_overrun` | 시간을 넘긴 슬롯의 판정 줄(`stimulus_unconfirmed` 뒤) |
| `SlotAnchor`(새 라벨) | `start grid after_overrun after_end_read after_pause` | 슬롯의 기준점 |
| `OverrunCause`(새 라벨) | `lines prepare arrival paused` | 늦은 것: 줄, 다음 슬롯의 준비, 도착, 일시 정지 |

**새 줄.**

| `k` | 멤버 | 타입과 뜻 |
|---|---|---|
| `slot` | `step`, `length`, `anchor`, `nominal`, `lines_done`, `held_to?`, `overrun?`, `clock` | `version6::SlotEvent`. 슬롯 하나가 끝났다. `step`은 `slot` 줄, `length`는 W(ns), `anchor`는 기준점, `nominal`은 [S, E](계산한 값), `lines_done`은 step의 줄이 끝난(또는 끊긴) 순간, `held_to`는 유지가 풀린 순간(시간을 지켰고 끊기지 않은 슬롯만), `overrun`은 `{by, cause, step?}`(넘긴 슬롯만: 넘긴 ns, 늦은 것, `lines`면 E에 돌던 줄, `prepare`면 다음 슬롯의 `slot` 줄). 도착은 그 step의 `enter`의 `at`이다 |

**줄의 새 멤버.**

| `k` | 바뀐 것 | 뜻 |
|---|---|---|
| `verdict` | `mode` 뒤에 `ordinal?` | 순서 기대의 줄만(머리 줄 포함): 자리 k, 1부터 |
| `verdict` | `gap?` 뒤에 `read_late?` | 끝 읽기의 줄만: 요청이 E보다 늦은 ns(0 포함). 그 줄의 `window`는 그 슬롯의 [S, E], `evidence`는 [요청, 응답]이다 |

**자리(엔진이 쓰는 차례).** 슬롯의 판정 줄은 슬롯의 끝에 줄 차례로 서고, 그 바로 뒤에 `slot` 줄, 그 뒤에 step의 `leave`다. 격자의 다음 슬롯의 준비 줄(`subscribe`, `mark`)은 앞 step의 범위 안, `slot` 줄 앞에 서고 그 `step`은 다음 슬롯의 줄이다.

**접기(판 6에서만).**

1. `slot` 줄은 열린 step 범위 안에 서고 그 `step`의 경로가 그 범위의 경로다. 한 step 범위에 하나까지이고 그 범위의 `leave` 바로 앞에 선다. 어기면 `Misplaced`다.
2. `held_to`와 `overrun`이 함께 있으면 `Misplaced`다. 둘 다 없으면 끊긴 슬롯이다: 그 step의 `leave`의 흐름이 `ran_to_end`가 아니어야 한다.
3. 결과: `TestResult::slot_overruns`(넘긴 슬롯마다 `slot` 줄의 단계와 `Overrun`, 줄 차례)와 `LineResult::notes`(판정 줄의 표지)다. 파일·실행 묶음의 setup과 teardown(그것이 부른 그룹의 step)에 선 넘긴 슬롯은 `FileResult::slot_overruns`다(회차 3, 판정 J192 F5). 넘김은 판정을 바꾸지 않는다: 접기는 판정을 지금처럼 판정 줄과 흐름에서 정한다.
4. `ordinal`과 `read_late`는 판정을 바꾸지 않는다(결과의 줄이 싣는다). `ordinal`이 `mode` `expect` 밖에 있거나 `read_late`가 `expect_at_end` 밖에 있으면 `Misplaced`다.

**종료 코드(7절).** 바뀌지 않는다. 넘김은 경고이고 종료 코드에 들지 않는다(소유자 답 Q-1).

**내보내기 판 3.** `EXPORT_VERSION`은 3이 된다(SLOT-N2). 판 2의 바이트에 다음을 더한다. 경고 하나의 글은 `slot_overrun:<slot 줄>:<넘긴 ns>:<cause>`다(`fixtures/s13/slot/export/headers.txt`).

- CSV: 머리 행 끝에 열 `warnings`. 테스트 행은 그 테스트의 넘긴 슬롯마다의 경고를 기록 차례로 `;`로 잇는다(없으면 빈 칸). 돌지 않은 테스트의 행은 빈 칸이다. 실행의 경고(실행 묶음과 파일의 setup·teardown에 선 넘긴 슬롯, `FileResult::slot_overruns`, 묶음의 것 먼저)는 `[run]` 행의 `warnings`다: 실행에 문제가 없어 `[run]` 행이 없던 실행이면 `verdict`와 `reason`이 빈 `[run]` 행 하나가 그 경고를 싣는다(회차 3, 판정 J192 F5).
- JUnit: `export_version` 속성이 3이다. 넘긴 슬롯이 있는 테스트의 `testcase`는 첫 자식으로 `<properties>`를 갖고 그 안에 넘긴 슬롯마다 `<property name="warning" value="<경고>"/>`를 기록 차례로 둔다. 실행의 경고는 묶음(`testsuite`)의 `<properties>` 끝에 같은 꼴의 `warning` 속성으로 둔다(회차 3).

**줄 단위 내보내기 판 2.** `LINE_EXPORT_VERSION`은 2가 된다(SLOT-N2). 머리 행 끝에 열 `notes`(판정 줄의 표지를 `;`로 이음: `stimulus_unconfirmed`, `slot_overrun`). `slot` 줄마다 행 하나를 더한다: `kind` `slot`, `from_ns`·`to_ns`는 `nominal`, `clock`, 넘겼으면 `reason`에 `cause`, `value`에 넘긴 ns, `unit` `ns`, `notes`에 `slot_overrun`. 다른 열은 비운다.

**표면(이 꾸러미, 진짜 철자).**

```rust
pub mod version6 {                                 // hbs_record::version6
    pub struct SlotEvent { pub step: StepRef, pub length: u64, pub anchor: SlotAnchor, pub nominal: TimeSpan,
        pub lines_done: Nanos, pub held_to: Option<Nanos>, pub overrun: Option<Overrun>, pub clock: ClockName }
    pub enum SlotAnchor { Start, Grid, AfterOverrun, AfterEndRead, AfterPause }      // + Copy, ALL, as_str, parse
    pub struct Overrun { pub by: u64, pub cause: OverrunCause, pub step: Option<StepRef> }
    pub enum OverrunCause { Lines, Prepare, Arrival, Paused }                       // + Copy, ALL, as_str, parse
}
```

기존 타입의 멤버와 갈래(`EventBody::Slot(SlotEvent)`, `VerdictEvent::ordinal: Option<u32>`(`mode` 뒤), `VerdictEvent::read_late: Option<u64>`(`gap` 뒤), `Mode::ExpectAtEnd`, `VerdictNote::SlotOverrun`, `TestResult::slot_overruns: Vec<(StepRef, Overrun)>`, `FileResult::slot_overruns: Vec<(StepRef, Overrun)>`(회차 3), `LineResult::notes: Vec<VerdictNote>`)는 SLOT-N2가 더했다(기록 판 5의 전례). 철자 상수 `version6::EXPECT_AT_END`, `SLOT_OVERRUN`은 그 철자가 `Mode`와 `VerdictNote`의 `as_str`로 옮겨 가며 없어졌다. 상수 `EXPORT_VERSION`은 3, `LINE_EXPORT_VERSION`은 2다.

**손 기준.** `fixtures/s13/slot/record6/v6.lines`(`hbs-lines 1 record`: 판 6 머리, `slot` 줄 열(기준점 다섯, 넘김의 늦은 것 넷, 끊긴 슬롯), 순서 기대의 판정 줄 넷(통과, 실패의 값, 없음, 자리를 정하지 못함), 끝 읽기 둘(실패, 넘긴 슬롯의 통과와 표지), 넘긴 슬롯의 판정 줄 둘(표지 하나, 표지 둘의 차례)), `record-version.cases`, `export/headers.txt`(`hbs-export-headers 1`).

**구현이 정한 읽기(SLOT-N2).**

- 접기 규칙 1의 「열린 step 범위」는 가장 안쪽의 step 범위다. 끊긴 슬롯(`held_to`도 `overrun`도 없음)의 `leave`가 `ran_to_end`면 `Misplaced`다.
- 판 6에서 `mark` 줄의 `step`은 열린 범위 안의 줄이거나, 가장 안쪽의 열린 범위가 step일 때 같은 목록에서 바로 다음 step의 줄이다(같은 파일, 경로는 그 step의 경로에서 step 서수만 하나 큰 것): 격자의 다음 슬롯의 준비 줄(위 「자리」). 그 밖의 아직 들어가지 않은 step(둘 뒤, 다른 테스트, 다른 파일)의 줄은 `Misplaced`다(회차 3, 판정 J192의 9: 앞 판은 열린 범위 아래의 아직 들어가지 않은 자손을 모두 받았다). 판 1~5의 규칙은 그대로다.
- 접기 규칙 1의 「바로 앞」은 그대로다. 엔진은 슬롯 줄의 실패로 슬롯 끝에서 멈출 때 판정 줄을 슬롯 끝에 쓰고 `slot` 줄을 `leave` 바로 앞에 쓴다: 디버거의 「실패에서 일시 정지」가 그 사이에 선다(`hbs_engine.md`의 「SLOT-C」, 회차 3).
- 판정만 싣는 줄(사람의 답이 정한 판정 줄, 미평가 줄 같은 것: `fold.rs`의 `bare`)에는 `ordinal`과 `read_late`도 없다. 있으면 그 줄은 판정만 싣는 줄이 아니다.
- 줄 단위 내보내기의 `slot` 행에서 「다른 열은 비운다」의 「다른 열」은 줄의 내용 열(`mode`, `name`, `verdict`, `origin`, `samples`, 경계)이다. 행이 어느 테스트, 어느 줄인지 말하는 열(`source`, `rehearsal`, `dut`, `file`, `test_line`, `id`, `title`, `n`, `part`, `line_file`, `line`, `text`)은 다른 행처럼 채운다. 시간을 지킨 슬롯의 행은 `reason`, `value`, `unit`, `notes`가 빈 칸이다.
- 내보내기와 줄 단위 내보내기의 손 기준(판 2, 판 1)은 그대로 기준이다. 시험은 `fixtures::export_v3_of_v2`와 `line_export_v2_of_v1`(`src/fixtures/versions.rs`)로 그 바이트에 이 판이 더하는 것(`export_version` 값, 열 `warnings`·`notes`의 빈 칸이나 손으로 준 표지)만 더해 견준다. 머리의 판을 바꿔 견주던 전례와 같다.

**시험(이 판).** `src/version6.rs`의 `the_spellings_of_version_6_are_the_contracts`(새 철자의 읽기, 앞 판의 `Mode`·`VerdictNote`에서 읽히지 않음). `tests/slots`: 접기 규칙 1~4, 판 1~5 기록 속 판 6 줄의 `Misplaced`, `record-version.cases`의 머리, 넘긴 슬롯의 경고가 든 내보내기 판 3과 줄 단위 판 2를 `export/headers.txt`와 견줌. `hbs_wire`의 `tests/slot_lines`가 `v6.lines`의 줄마다의 바이트 왕복을 본다.

## 기록 판 7: 세션, 아티팩트, 집계의 근거, 비밀의 표지 (계약 변경 P3-C2, ADR 0061·0062)

[ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md)과 [ADR 0062](../adr/0062-secrets-and-masking.md)의 기록 몫이다. 3단계의 기록 변경(세션, 아티팩트, 집계의 근거, 비밀의 표지와 가림, 표 파일 입력)은 이 판 하나에 모인다(ADR 0061 결정 15. 판 6은 ADR 0067이 차지했다. 초안 DRAFT-3의 「판 5」는 그 뒤 두 판이 먼저 섰다). 바이트는 [hbs_wire.md](hbs_wire.md)의 「P3-C2」, 엔진이 줄을 쓰는 차례는 [hbs_engine.md](hbs_engine.md)의 「P3-C2」, 아티팩트를 재는 규칙은 [hbs_run_store.md](hbs_run_store.md)의 「P3-C2」, 손 기준은 `fixtures/s15/record7/`이다.

**판.** `RECORD_VERSION`은 7이다. 꾸러미 P3-N3R(P3-N3의 기록 몫)이 올렸다: `RECORD_VERSION = 7`(`version7::VERSION`), `RECORD_VERSIONS_READ = [1, 2, 3, 4, 5, 6, 7]`, 판 고정 시험, 머리의 판을 견주는 시험 도움이 읽는 사례 파일(`fixtures/s15/record7/record-version.cases`: 판 6의 사례에 판 7의 머리 앞부분을 더한 것). 판 7의 멤버 가운데 지금 실행이 쓰는 것은 집계의 `basis`다(꾸러미 P3-AGG). 집계를 읽지 않는 실행의 기록은 머리의 `record`만 판 6과 다르다.

**판 1~6.** 기록과 기준 기록의 바이트는 그대로이고 지금처럼 접힌다. 판 7의 새 줄, 새 멤버, 새 철자는 판 1~6의 기록에 자리가 없다: `Misplaced`. 세션, 아티팩트, 집계, 비밀이 없는 판 7 기록의 본문 바이트는 판 6의 것과 같고 머리의 `record`만 다르다.

**철자 표.** 판 7이 4.3절의 닫힌 표에 더하는 것이다.

| 라벨 | 더하는 철자 | 뜻 |
|---|---|---|
| `ResourceOp` | `update ended` | 세션의 갱신. 어댑터가 알린(또는 엔진이 정한) 세션의 끝 |
| `ResourceOutcome` | `device_rejected adapter_rejected unknown not_sent refused` | 세션 호출의 결과: 동작 줄의 결과 철자(`done`, `failed`는 이미 있다) |
| `InputKind` | `table` | 세션의 표 인자가 부른 표 파일(ADR 0061 결정 7) |
| `SessionWord`(새 라벨) | `running finished failed stopped unknown` | 세션의 상태. `hbs_catalog::session::SessionState`의 낱말 그대로다(기록은 레지스트리 없이 읽으므로 표를 따로 지니고, `hbs_engine`의 시험이 두 표를 견준다) |
| `ArtifactOutcome`(새 라벨) | `saved not_produced missing mismatch too_large incomplete` | 아티팩트 하나의 결과(아래). `ux.md`의 고정 낱말 차례(저장됨, 없음(선언만), 파일 없음, 해시 불일치, 한도 초과, 미완)다. 「저장됨」의 철자가 `stored`가 아닌 것은 `stored`가 안전 계획 답의 멤버 이름이라 `tools/policy/wire-fields.txt`가 `hbs_wire` 밖의 글자 값으로 막기 때문이다 |
| `SecretStore`(새 라벨) | `read not_read` | 실행이 이 PC의 비밀 저장소를 읽었는가 |
| `InconclusiveReason`(`hbs_schema`) | `samples_lost` | 집계가 잃었거나 창을 덮지 못함: 「표본 잃음」 / Samples lost |

`artifact` 줄의 `detail.kind`는 닫힌 표가 아니라 지금의 `Detail`이고 이 판이 쓰는 낱말은 여섯이다: `max_bytes`, `run_total`(한도 초과의 까닭), `not_a_file`(파일 없음: 그 이름에 폴더, 링크, 재분석 지점이 있음), `outside_run_folder`(파일 없음: 실행 폴더 아래 경로의 마디에 링크나 재분석 지점이 있음, 수정 회차 1), `not_reported`, `read_failed`(미완의 까닭. `read_failed`의 `text`는 시스템의 글). `resource` 줄 `ended`의 `detail.kind`: `port_lost`, `adapter_restarted`, `event_gap`, `not_understood`(알아듣지 못한 세션 사건, 수정 회차 1)(세션 사건의 빈 번호, `hbs_wire.md`의 「P3-C2」).

**새 줄 `artifact`.**

| 멤버 | 뜻 |
|---|---|
| `step?` | 그 아티팩트를 선언한 호출의 줄. 엔진이 해제한 세션의 정지, 안전 순서가 멈춘 세션은 없다 |
| `handle?` | 세션의 아티팩트이면 그 핸들 |
| `call` | 그 호출의 폴더 이름: 장비 호출과 세션 시작의 일련(`c<n>`), 코드 명령 실행의 `cmd<n>` |
| `name`, `media` | 선언의 이름과 미디어 타입, 선언 그대로 |
| `path` | `artifacts/<call>/<name>`, 실행 폴더 기준, 구분자 `/` |
| `bytes?`, `digest?` | 호스트가 잰 크기와 다이제스트(`sha256:`가 붙은 꼴). 잰 것이 없으면 없다 |
| `reported?` | `{bytes, digest}`: 보고가 있었고 결과가 `saved`가 아닐 때 그 보고 |
| `outcome` | `ArtifactOutcome` |
| `detail?` | 위의 낱말 |

| `outcome` | 지니는 것 |
|---|---|
| `saved` | `bytes`, `digest`. `reported`는 없다(같은 값이다) |
| `not_produced` | 셋 다 없다 |
| `missing` | `reported`만 |
| `mismatch` | `bytes`, `digest`, `reported`(서로 다르다) |
| `too_large` | `bytes`(잰 크기). `digest`는 없다(한도 너머를 읽지 않는다). 보고가 있었으면 `reported` |
| `incomplete` | `bytes`. 끝까지 읽었으면 `digest`. 보고가 있었으면 `reported` |

- **자리.** 그 호출의 줄(`action`, 세션 정지의 `resource`, 코드 명령의 줄) 바로 뒤에 선언 차례로 선다. 호출의 줄이 없는 것(안전 순서가 멈춘 세션)은 끝 안전화의 `safe` 줄 뒤, `end_state` 줄 앞이다.
- **시뮬레이션.** 쌍둥이는 아티팩트를 만들지 않는다: 아티팩트를 선언한 멤버의 호출마다 `not_produced`이고 `source`는 `simulated`다. 시뮬레이션 실행의 코드 명령이 낸 아티팩트는 저장된다(그 팩은 실제 프로세스다).

**넓힌 줄과 멤버.**

| `k` | 바뀐 것 | 뜻 |
|---|---|---|
| `header` | `suite?` 뒤에 `secrets?` | `{store, names}`: 계획이 비밀을 부르는 실행에만. `store`는 `read`(벤치: 저장소에서 값을 풀었다) 또는 `not_read`(시뮬레이션, ADR 0062 결정 8). `names`는 계획이 부르는 비밀의 이름을 처음 부른 차례로. 값도 그 해시도 없다 |
| `header` | `inputs[].kind`에 `table` | 표 파일. 입력 목록에서 `listed_dut` 뒤, `type` 앞이고 계획이 처음 부른 차례로 경로마다 하나다(`hbs_cli.md`의 「P3-C2」) |
| `resource` | `reading?` 뒤에 `session?`, `session_id?`, `args?`, `t?`, `at?`, `clock?`. `outcome` 뒤에 `error?`, `refusal?`, `state?`, `values?` | 세션의 줄에만(아래). 스트림 핸들의 줄은 판 6 그대로다 |
| `read` | `reading` 뒤에 `handle?`. `values?` 뒤에 `basis?` | `handle`: 핸들 읽기 `h.<필드>`의 읽기(`device.session_read`)이고 그때 `reading`은 `<역할>.<세션>`이다. `basis`: 집계 읽기의 답의 근거 |
| `verdict` | `read_late?` 뒤에 `basis?` | 집계 읽기를 판정한 줄에 그 근거(판정에 쓴 표본의 것) |
| `safe_plan` | `plan`의 원소의 `grace_ms` 뒤에 `session_id?` | 꾸러미 P3-SES가 더함: 세션 항목이 멈추는 세션(`SafePlanLine::session_id`). `target`은 그 세션의 선언 이름이다. 동작 항목에는 없다 |
| `safe` | `channels` 뒤에 `sessions?` | `device.safe`의 답의 `sessions`: `[{session_id, commanded, state, reason?}]`(`version7::SafeSessionLine`), 계획 차례. `commanded`는 `channels`의 것과 같이 참, 거짓, `null`(답이 말하지 않음)이고 `state`는 `SessionWord`다(답이 말하지 않았으면 `unknown`). `reason`은 채널의 `reason`과 같은 꼴 `{kind, text?}`이고 받은 까닭과 원문 그대로다(수정 회차 1, 판정 J206의 F3). 계획에 세션 항목이 없었으면 없다 |
| 모든 줄 | `source` 앞에 `redacted?` | 호스트가 그 줄의 글을 가린 곳의 수(1 이상, `hbs_wire.md`의 「P3-C2」의 가림) |
| 값의 자리 | 표지 `{"secret":"<이름>"}`, `{"sensitive":"<역할>.<읽기>"}` | 값이 서는 모든 자리(인자, 읽은 값, 판정의 `value`, `let`의 값, 회차의 `vars`, `command_value`)에 값 대신 선다. 비밀의 해시는 싣지 않는다(ADR 0062 「근거」) |

**세션의 `resource` 줄.**

| `op` | `step` | 멤버 | `outcome` |
|---|---|---|---|
| `start` | 그 줄 | `session`(`<역할>.<세션>`), `session_id`, `args`, `t`, `clock`, `state`, `values?` | 동작 줄의 결과 철자 일곱(`refused`면 `error`, `refusal?`, `detail?`는 동작 줄과 같은 규칙, 4.2절). 거부된 시작은 `session_id`가 없다(일련을 받지 않는다) |
| `update` | 그 줄 | `session_id`, `args`, `t`, `clock`, `state`, `values?` | 같다. 시작하지 않은 핸들의 갱신은 `not_started`(H3) |
| `stop` | 그 줄, 엔진의 해제는 없음(`release`: `engine`) | `session_id`, `t`, `clock`, `state`, `values?` | 같다. 엔진의 해제가 `done`이 아니면 정리 실패(H2 그대로) |
| `attach` | 그 줄 | `session_id` | `done`: 그 세션의 `saved` 아티팩트를 그 테스트의 첨부로 넣는다. `path`와 `items`는 없다(스트림 핸들의 것이다) |
| `ended` | 없음 | `session_id`, `at`, `clock`, `state`, `detail?` | `done`: 어댑터가 사건으로 알렸다. `unknown`: 엔진이 정했다(연결 상실, 어댑터 재시작, 사건의 빈 번호. `detail.kind`가 까닭) |

- `state`는 그 호출 뒤 엔진이 아는 세션의 상태다: 답이 `done`이면 답의 `state`, `ended`이면 그 상태. 답이 없거나 알아듣지 못한 호출의 `state`는 `unknown`이다(0이나 `stopped`로 채우지 않는다, ADR 0061 결정 2).
- `t`는 호출의 [보낸 순간, 답을 안 순간](엔진 시계), `at`은 엔진이 끝을 안 순간이다. 어댑터가 사건에 적은 시각은 기록하지 않는다: 엔진의 앎의 시각만이 판정의 시간 논리에 든다(설계 7장 「시간, 정직하게」).
- `values`는 `read` 줄의 `values`와 같은 꼴이다.

**접기(판 7에서만).**

1. 세션의 `start`, `update`, `stop`, `attach` 줄은 그 단계의 자리에 선다(판 6의 단계 있는 `resource` 줄과 같다). `ended` 줄과 단계 없는 `artifact` 줄은 머리와 꼬리 사이 어디든 서고(규칙 7) 판정 후보를 주지 않는다.
2. 결과가 `done`이 아닌 세션의 `start`, `update`, 명시한 `stop`은 같은 결과의 동작 줄처럼 접는다(판 6의 명시한 `start`의 규칙을 넓힌다): 준비에서는 준비 오류, 본문에서는 오류 판정, 정리에서는 정리 실패.
3. `ended` 줄의 `state`가 `failed`나 `unknown`이면 결과의 경고 「세션 끝」(`TestResult::session_ends`, 그 줄이 선 가장 안쪽의 열린 테스트. 테스트 밖이면 `FileResult`)이다. 판정은 바꾸지 않는다: 세션의 실패가 판정에 닿는 길은 테스트가 쓴 핸들 읽기(`h.state`)와 그 기대뿐이다. 실행의 끝에 남은 세션은 아래 「세션 끝」이 종료 코드에 넣는다. 열린 범위가 없으면 그 세션을 시작한 파일의(묶음의 범위가 시작했으면 묶음의) `FileResult`이고, 그런 범위가 없으면 `RunResult::session_warnings`다.
4. `artifact` 줄은 판정 후보를 주지 않는다. 결과는 그 줄을 단계의 범위(그 테스트, 파일, 실행)의 아티팩트로 지닌다(`TestResult::artifacts`, `FileResult::artifacts`, `RunResult::artifacts`). 단계 없는 줄은 그 줄이 선 열린 테스트나 파일의 것이고 열린 것이 없으면 실행의 것이다. 열린 범위 밖의 단계 있는 줄은 엔진이 파일이나 묶음의 범위를 놓은 줄(그 `setup`의 단계)의 것이고 그 파일이나 묶음의 아티팩트다. 다른 단계는 `Misplaced`다. 결과 낱말은 지운 것 없이 그대로 실린다: `saved`가 아닌 것을 통과로 보이지 않는다.
5. 판정 줄의 `basis`, 줄의 `redacted`, 머리의 `secrets`는 접기가 읽지 않는다(값을 읽지 않는 지금 규칙). 결과는 머리의 `secrets`를 그대로 싣는다.
6. 표지는 값이 아니다. 표지가 선 자리의 값을 견주거나 0이나 빈 글로 바꾸지 않는다.

**종료 코드(7절).** 아래 「세션 끝」의 행이 채널의 끝 상태와 같이 든다. 그 밖은 바뀌지 않는다. (바로잡음, 계약 변경 P3-C2A: 「세션 끝」의 규칙의 글이 이 절에 빠져 있었다. 사례 파일과 그 시험이 지닌 규칙을 아래 「P3-C2A」에 옮겨 적었다.)

**내보내기.** 내보내기 판(3)과 줄 단위 판(2)은 이 판에서 바뀌지 않는다: 아티팩트와 세션 끝을 내보내기에 싣는 것은 결과 화면과 함께 P3-G2가 요청하는 계약 변경이다(DRAFT-3 C3 「JUnit·CSV: 참조만」). 표지는 내보내기에서도 표지다.

**표면(이 꾸러미, 진짜 철자).**

```rust
pub mod version7 {                                 // hbs_record::version7
    pub const VERSION: u32 = 7;
    pub enum SessionWord { Running, Finished, Failed, Stopped, Unknown }              // + Copy, Hash, ALL, as_str, parse
    pub enum ArtifactOutcome { Saved, NotProduced, Missing, Mismatch, TooLarge, Incomplete }   // + Copy, Hash, ALL, as_str, parse
    pub struct ArtifactReport { pub bytes: u64, pub digest: Digest }
    pub struct ArtifactEvent { pub step: Option<StepRef>, pub handle: Option<Name>, pub call: String, pub name: Name,
        pub media: String, pub path: String, pub bytes: Option<u64>, pub digest: Option<Digest>,
        pub reported: Option<ArtifactReport>, pub outcome: ArtifactOutcome, pub detail: Option<Detail> }
    pub struct Basis { pub samples: u64, pub lost: u64, pub from: Nanos, pub to: Nanos, pub clock: ClockName }   // + Copy
    pub enum SecretMarker { Stored(Name), Sensitive { role: Name, reading: Name } }
    pub enum SecretStore { Read, NotRead }                                           // + Copy, Hash, ALL, as_str, parse
    pub struct SecretsHeader { pub store: SecretStore, pub names: Vec<Name> }
    pub struct SafeSessionLine { pub session_id: String, pub commanded: Option<bool>, pub state: SessionWord,
        pub reason: Option<Detail> }                                                  // 수정 회차 1
    pub struct SessionEndRow { pub session_id: String, pub handle: Name, pub end: EndState }   // 수정 회차 1
    pub struct SessionPart { /* 아래 「P3-N3R이 더한 것」 */ }                          // + Default
    pub struct SessionEndWarning { pub n: u64, pub session_id: String, pub handle: Name, pub state: SessionWord,
        pub detail: Option<Detail> }
    impl SecretMarker { pub fn as_text(&self) -> String }                            // [secret:<이름>], [sensitive:<역할>.<읽기>]
}
```

**P3-N3R이 더한 것.** `ResourceOp::{Update, Ended}`, `ResourceOutcome`의 다섯 갈래, `InputKind::Table`, `ResourceEvent::session: Option<Box<SessionPart>>`(`SessionPart { session: Option<(Name, Name)>, session_id: Option<String>, args: Vec<(Name, LineValue)>, t: Option<TimeSpan>, at: Option<Nanos>, clock: Option<ClockName>, refusal: Option<RefusalError>, state: Option<SessionWord>, values: Vec<ReadValue> }`. 세션의 멤버가 하나도 없는 줄은 `None`이다: 스트림 핸들의 줄과, 시작하지 않은 핸들의 `stop`·`attach`), `EventBody::Artifact(ArtifactEvent)`, `ReadEvent::handle: Option<Name>`, `ReadEvent::basis`·`VerdictEvent::basis: Option<Basis>`, `Header::secrets: Option<SecretsHeader>`, `LineValue::Secret(SecretMarker)`, `Event::redacted: Option<u64>`, `SafeEvent::sessions: Vec<SafeSessionLine>`, 결과의 `TestResult::session_ends`·`FileResult::session_ends: Vec<SessionEndWarning>`, `RunResult::session_ends: Vec<SessionEndRow>`·`session_warnings: Vec<SessionEndWarning>`·`secrets`, 세 결과의 `artifacts: Vec<ArtifactEvent>`, 위의 접기 규칙. 세션의 `attach`가 넣는 것은 그 세션의 `saved` 아티팩트의 경로이고(`RunResult::attachments`) `attach` 줄 뒤에 온 것도 든다. `artifact` 줄에는 세션의 이름이 없으므로 그 핸들의 마지막 세션 줄이 부른 세션의 것으로 본다. `hbs_schema::InconclusiveReason::SamplesLost`도 이 꾸러미가 더했다.

**손 기준.**

| 파일 | 판 | 무엇 |
|---|---|---|
| `fixtures/s15/record7/v7.lines` | `hbs-lines 1 record` | 줄 차례로: 판 7의 머리 둘(벤치: 표 입력과 `secrets` `read`. 시뮬레이션: `not_read`), 세션 `periodic`의 시작, 갱신, 가드가 거부한 갱신(`arg_unfit`), 핸들 필드의 읽기(`handle`), `h.state`의 판정, 집계 읽기 둘과 그 판정(창보다 짧은 근거의 판정 불가 `samples_lost`, 덮은 근거의 통과), 스스로 끝난 `burst`의 `ended`와 정지(`finished`), 엔진의 해제(`release`), 연결 상실의 `ended`(`unknown`, `port_lost`), 비밀 인자의 표지, 민감한 읽기·`let`·인자의 표지, 벤치의 장비에 사는 세션의 시작(표 인자의 쓴 경로)과 정지, 아티팩트 결과 여섯, 가린 글과 `redacted`, 살아 있는 세션을 멈춘 `safe` 줄의 `sessions`(멈춤, 받은 까닭이 든 멈추지 못함, 답이 말하지 않음) |
| `fixtures/s15/record7/session-ends.cases` | `hbs-session-ends 1` | 「세션 끝」의 사례 열넷(행 없음 넷, `commanded` 셋, `failed` 둘, `unknown` 다섯) |
| `fixtures/s15/record7/record-version.cases` | `hbs-record-version 2` | 판 1·3·4·5·6·7의 머리 앞부분 |
| `fixtures/s15/record7/digests.txt` | `hbs-digests 1` | 표 줄이 든 실행 입력 다이제스트의 견본(`hbs_cli.md`의 「P3-C2」) |
| `fixtures/s15/record7/files.txt` | `hbs-digests 1` | 표 파일 `ramp.csv`와 아티팩트 손 파일 둘(`fixtures/s15/artifacts/trace.csv`, `dump.txt`)의 다이제스트 |

**시험(이 판).** `src/version7.rs`의 `the_spellings_of_version_7_are_the_contracts`, `the_added_spellings_are_the_earlier_labels`, `the_record_version_cases_end_with_version_7`. `tests/sessions`: 「세션 끝」의 사례(`the_session_end_cases_fold_as_written`)와 종료 코드, 판 1~6 기록 속 판 7의 줄·멤버·표지의 `Misplaced`, 위 접기 규칙. 바이트는 `hbs_wire`의 `tests/record7`이 본다(멤버 차례, 결과마다 지니는 멤버, 값이 서지 않음, 줄마다의 왕복과 값, 거부하는 꼴).

## 계약 변경 UXR-C4: 기록은 바뀌지 않는다 (ADR 0072)

UI/UX 리뷰 물결 3은 기록의 줄과 멤버를 더하지 않는다. `RECORD_VERSION`과 읽는 판의 목록, 기준 기록의 바이트는 그대로다. 새 화면이 기대는 기록의 사실만 적는다.

- **수동 읽기의 값.** 원천은 지금의 `read` 사건이다: `step` 없는 `read`의 `cause` `manual`과 그 `values`(「수동 조작 기록」). 전송의 수동 결과가 싣는 `readings`(`hbs_wire.md`의 「UXR-C4」)는 엔진이 그 사건에 쓴 값의 사본이다. 둘이 다르면 기록이 맞다. 모니터의 수동 결과 줄은 그 사건 번호를 함께 보인다.
- **멈춘 까닭.** 멈춤의 들여다보기가 싣는 `stopped_by.verdicts`는 엔진이 기록에 쓴 `verdict` 줄의 멤버(`step`, `mode`, `verdict`, `reason`, `value`, `origin`, `evidence`, `clock`)의 사본이다. 5.2절의 표가 그 값의 뜻이다.
- **이름의 값.** 멈춤의 `bindings`는 엔진의 슬롯 상태이고 기록의 줄이 아니다. 그 이름의 증거(읽기, 구간, 시계, 원천 멤버 `reading`·`command`·`from`)는 지금처럼 `let` 줄에 있다.
- **기록 걷기.** 걷기를 판정 행에서 여는 자리는 그 `verdict` 줄의 `step`이다. 걷기는 기록이 가진 위치만 따른다(지금과 같다).
- **기록에 쓰지 않는 것.** 중단점의 켬·끔과 저장, 닫은 대화, 검토의 선택, 기록 걷기의 열림과 닫힘은 화면의 상태다. 허가를 거둔 것과 적합성 시험의 수준은 PC 저장소의 것이고 실행 기록에 줄이 없다(무장한 실행의 머리가 쓴 허가를 적는 것은 지금 그대로다).

## P3-C2A · `safe` 줄의 한 채널의 여러 원소, 세션 끝의 규칙의 글 (계약 변경 P3-C2A, ADR 0075)

[ADR 0075](../adr/0075-session-stop-safety.md)의 기록 몫이다. 판과 바이트는 바뀌지 않는다: 새 줄과 새 멤버가 없고 `RECORD_VERSION`과 「기록 판 7」의 손 기준이 그대로다.

- **`safe` 줄의 `channels`.** 받은 원소 그대로다. 실행한 계획이 한 채널에 동작 항목을 여럿 지녔으면 그 채널이 그 수만큼 선다(손 기록 `fixtures/s15/record7/v7.lines`의 `safe` 줄이 그 꼴이다). 한 채널의 말은 가장 나쁜 원소이고(`hbs_cli.md`의 SR4) 첫 원소가 아니다. 어느 원소가 어느 동작의 답인지는 줄이 말하지 않는다(L-SAFE-FOLD). 채널이 어떻게 끝났는지는 `end_state` 줄이 말하고, 접기는 지금처럼 `safe` 줄의 `channels`를 읽지 않는다. 확인 읽기가 읽지 않는 항목이 있는 채널의 `end_state`는 `confirmed`가 아니다(`hbs_engine.md`의 「P3-C2A」). 한 채널에 동작 항목이 하나 이하인 계획의 줄은 바이트 그대로다.
- **세션 끝(「기록 판 7」이 가리키고 글이 빠져 있던 규칙).** 사례 파일 `fixtures/s15/record7/session-ends.cases`가 지닌 규칙을(시험은 `tests/sessions`) 옮겨 적는다. 새 규칙이 아니다.
  - 세션 하나의 사실은 기록의 줄 차례로 그 `session_id`의 `resource` 줄(`start`, `update`, `stop`), `ended` 줄, `safe` 줄의 `sessions`의 원소다.
  - 핸들을 잡지 않은 시작의 세션과(`hbs_engine.md`의 「시작의 결과」 표: 결과가 `done`이나 `unknown`이면 잡았고, `device_rejected`나 `failed`이면 상태가 `failed`로 알려지지 않았을 때 잡았다. P3-N3R의 지시), 마지막 사실이 결과 `done`이고 상태가 `stopped`, `finished`, `failed` 가운데 하나인 `stop` 줄인 세션은 행이 없다.
  - 그 밖의 세션은 마지막 사실로 정한다: `ended` 줄이나 `safe`의 원소이고 상태가 `stopped`, `finished`, `failed`면 `commanded`, `stop` 줄이나 `safe`의 원소이고 상태가 `running`이면 `failed`, 그 밖은 `unknown`이다.
- **낱말 하나.** 5.4절의 첫 표(호출과 교환의 줄)에 `session_budget`을 더한다: 그 연결에서 사건을 낼 수 있는 세션이 이미 가득이라 보내지 않은 세션의 시작(`resource` 줄 `start`의 `not_sent`, `text` 없음, `hbs_link.md`의 SE5). 계약 밖의 세션 사건이 잃게 한 연결의 고장 줄은 지금의 낱말(`not_understood`와 받은 원문, 넘친 큐는 `connection_fault`)을 쓴다.
