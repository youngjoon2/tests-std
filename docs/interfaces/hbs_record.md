# 접점 19: 기록 핵심과 머리의 가릴 필드 (`hbs_record`)

계약 19의 설명 문서 가운데 순수 부분(`hbs_record`)이다. 실행 폴더와 기록 파일의 몫(`hbs_run_store`)은 같은 계약의 저장 부분이고 `hbs_run_store.md`가 적는다. 줄을 바이트로 쓰고 읽는 것은 `hbs_wire`(계약 18)다. 코드와 fixture는 `crates/hbs_record/`에, 기준 기록은 `fixtures/s1/runs/`에, 다이제스트는 `fixtures/s1/digests/runs.txt`에 있다.

- 크레이트: `hbs_record`. 순수 계층의 다섯째 층이다. `hbs_text`, `hbs_schema`에 의존한다. fixture에서만, 기능 `fixtures`가 켜는 선택 의존으로 `hbs_script`, `hbs_catalog`, `hbs_bench`를 쓴다(머리가 인용하는 다이제스트가 그 크레이트의 fixture에 있다). 시험에서만 `proptest`를 쓴다. `hbs_plan`에는 의존하지 않는다: 단계 참조는 `hbs_schema`의 이름이므로 기록은 계획기 없이 읽고 접힌다.
- 하는 일: 엔진과 호스트가 내는 기록 줄의 타입 있는 모델, 기록을 판정과 종료 코드로 접는 fold, 종료 코드.
- 하지 않는 일: 바이트를 읽거나 쓰지 않는다(`hbs_wire`, `hbs_run_store`). 필드 이름을 모른다. 판정을 계산하지 않는다(엔진). 기록을 고치지 않는다.
- 기록이 실행의 진실이다. 결과와 종료 코드는 기록에서 접어 얻고 다른 곳에 저장하지 않는다.
- 상태: 구현되었다(구현 꾸러미 S1-9, ACC-1.10의 기록 부분). 2절의 표면은 모두 3~8절대로 동작한다. "이 단계에 없음"을 돌려주는 갈래는 없다.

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

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 14절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 9절 53, 12절).

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Name`, `TypeId`, `Digest`, `StepRef`, `Source`, `ClockName`, `Origin`, `EffectClass`, `Value`, `Quantity`, `Verdict`, `LimitNote`, `Detail`, `Nanos`, `TimeSpan`, `TimeInterval`, `Severity`, `Layer`는 `hbs_schema`의 것, `ByteRange`, `Position`은 `hbs_text`의 것이다.

```rust
pub const RECORD_VERSION: u32 = 1;
pub struct Header { pub record: u32, pub protocol: u32, pub tool: Tool, pub run: String, pub started_utc: String,
    pub target: Source, pub clock: ClockName, pub checked: Vec<String>, pub dut: DutRef, pub sim_model: Option<Digest>,
    pub registry: Digest, pub input_digest: Digest, pub inputs: Vec<InputRef>, pub roles: Vec<RoleRef>, pub flags: Vec<String> }
pub struct Tool { pub name: String, pub version: String }
pub struct DutRef { pub name: Name, pub input: Digest }
pub enum InputKind { Test, Dut, Sim, Type }                                                    // + Copy
pub struct InputRef { pub kind: InputKind, pub path: String, pub input: Digest }
pub struct RoleRef { pub role: Name, pub type_id: TypeId, pub source: Source, pub driver: Option<String> }
#[non_exhaustive] pub enum RefusalStage { Preflight }                                           // + Copy
pub struct Refused { pub stage: RefusalStage, pub diagnostics: Vec<RefusedDiagnostic> }
pub struct RefusedDiagnostic { pub input: Digest, pub position: Position, pub range: ByteRange, pub severity: Severity,
    pub layer: Layer, pub kind: String, pub exceeded: Option<LimitNote> }
#[non_exhaustive] pub enum FaultKind { LaunchFailed, HandshakeFailed, OpenFailed, PortLost, SimNotExited }   // + Copy
pub struct FaultEvent { pub kind: FaultKind, pub detail: Option<Detail>, pub at: Option<Nanos>, pub clock: Option<ClockName> }
pub enum LineOutcome { Done, DeviceRejected, AdapterRejected, Failed, Unknown, NotSent }       // + Copy
pub struct SafePlanLine { pub channel: String, pub target: Name, pub delay_ms: u64, pub grace_ms: u64 }
pub struct SafePlanEvent { pub role: Name, pub revision: u64, pub plan: Vec<SafePlanLine>, pub outcome: LineOutcome, pub detail: Option<Detail> }
#[non_exhaustive] pub enum ScopeKind { Test }                                                   // + Copy
pub struct Enter { pub step: StepRef, pub scope: ScopeKind, pub title: String, pub at: Nanos, pub clock: ClockName }
pub enum Flow { RanToEnd, StoppedOnFail, StoppedOnError, PortLost }                            // + Copy
pub struct Leave { pub step: StepRef, pub scope: ScopeKind, pub flow: Flow, pub at: Nanos, pub clock: ClockName }
pub enum PreconditionCause { ReadFailed, ReadRejected, ReadNotSent, ReadUnknown, FieldMissing, ValueUnreadable, OriginLowered }   // + Copy
pub struct UnboundNote { pub limit_kind: Name, pub from: String }
pub enum LimitRule { AboveMax, Negative, Incomparable }                                         // + Copy
pub enum LimitRefusal { AboveMax(LimitNote), Negative { limit_kind: Name, got: Quantity, from: String },
    Incomparable { limit_kind: Name, got: Value, from: String } }
impl LimitRefusal { pub fn rule(&self) -> LimitRule; }
#[non_exhaustive] pub enum RefusalError { LimitRefused(Vec<LimitRefusal>), LimitUnbound(Vec<UnboundNote>),
    PreconditionUnverified { reading: Name, cause: PreconditionCause }, EffectRefused { effect: EffectClass } }
impl RefusalError { pub fn as_str(&self) -> &'static str; }
pub enum ActionOutcome { Issued(LineOutcome), Refused(RefusalError) }
impl ActionOutcome { pub fn as_str(&self) -> &'static str; }
pub struct ActionEvent { pub step: StepRef, pub role: Name, pub verb: Name, pub args: Vec<(Name, Value)>, pub t: Option<TimeSpan>,
    pub clock: Option<ClockName>, pub outcome: ActionOutcome, pub below_min: Vec<LimitNote>, pub detail: Option<Detail> }
pub enum ReadCause { Line, Window, Precondition, SafeConfirm }                                 // + Copy
pub struct ReadValue { pub field: Name, pub value: Value, pub origin: Origin, pub t: TimeInterval, pub clock: ClockName }
pub struct ReadEvent { pub step: Option<StepRef>, pub role: Name, pub reading: Name, pub cause: ReadCause, pub t: Option<TimeSpan>,
    pub clock: Option<ClockName>, pub outcome: LineOutcome, pub values: Vec<ReadValue>, pub detail: Option<Detail> }
pub struct WaitEvent { pub step: StepRef, pub t: TimeSpan, pub clock: ClockName, pub late: u64 }
pub enum Mode { Expect, Always }                                                                // + Copy
pub struct VerdictEvent { pub step: StepRef, pub mode: Mode, pub window: Option<TimeSpan>, pub evidence: Option<TimeInterval>,
    pub clock: Option<ClockName>, pub value: Option<Value>, pub origin: Option<Origin>, pub samples: u32, pub gap: Option<u64>,
    pub verdict: Verdict }
pub struct SafeChannelLine { pub channel: String, pub commanded: Option<bool> }
pub struct SafeEvent { pub role: Name, pub t: Option<TimeSpan>, pub clock: Option<ClockName>, pub outcome: LineOutcome,
    pub channels: Vec<SafeChannelLine>, pub detail: Option<Detail> }
pub enum EndState { Confirmed, Commanded, Failed, Unknown }                                    // + Copy
pub struct EndStateEvent { pub role: Name, pub channel: String, pub state: EndState }
#[non_exhaustive] pub enum EventBody { Header(Header), Refused(Refused), Fault(FaultEvent), SafePlan(SafePlanEvent),
    Enter(Enter), Leave(Leave), Action(ActionEvent), Read(ReadEvent), Wait(WaitEvent), Verdict(VerdictEvent),
    Safe(SafeEvent), EndState(EndStateEvent), Tail }
pub struct Event { pub n: u64, pub source: Source, pub body: EventBody }
// 필드 없는 라벨마다: as_str(&self) -> &'static str, parse(text: &str) -> Option<Self> (닫힌 표, 4.3절)

pub struct LineResult { pub step: StepRef, pub verdict: Verdict }
pub struct TestResult { pub step: StepRef, pub title: String, pub verdict: Verdict, pub checks: u32, pub setup_failed: bool,
    pub cleanup_failed: bool, pub lines: Vec<LineResult> }
pub struct EndStateResult { pub role: Name, pub channel: String, pub state: EndState }
pub struct RunResult { pub complete: bool, pub refused: bool, pub faults: Vec<FaultKind>, pub source: Source,
    pub tests: Vec<TestResult>, pub end_states: Vec<EndStateResult> }
pub enum ExitCode { Clean = 0, Failed = 1, Errored = 2, NothingRan = 3, Unconfirmed = 4 }       // + Copy
pub enum FoldError { NoHeader, UnknownRecordVersion { record: u32 }, OutOfOrder { n: u64 }, AfterTail { n: u64 },
    MixedSource { n: u64 }, Misplaced { n: u64 } }
pub fn fold(events: &[Event]) -> Result<RunResult, FoldError>;
pub fn exit_code(result: &RunResult) -> ExitCode;
```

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
- `step`: `{"in":"sha256:…","line":N,"path":[…]}`. 경로 마디는 `"file"`, `"test:<k>"`, `"setup"`, `"teardown"`이다(`ScopeSeg::as_text`). 본문의 줄에는 셋째 마디가 없다.
- 양: `{"value":"<십진수>","unit":"<기호>"}`. 낱말: `{"value":"<낱말>"}`. 십진수는 `Decimal`의 표준 글(쓴 자릿수를 지킨다: `2.0`은 `2.0`). 읽는 쪽은 표준 글이 아닌 십진수(`+12`, `-0`, `-0.0` 같은 것)를 받지 않는다: 그 줄은 `WrongType { field: "value" }`다(`hbs_wire.md` 8절).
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
- 숫자 `n`, `record`, `protocol`, `revision`, `delay_ms`, `grace_ms`, `line`, `column`, `samples`, `gap`, `late`와 ns는 JSON 정수다.

### 4.2 줄 종류

| `k` | `n`과 `source` 사이의 멤버 | 타입의 필드와 규칙 |
|---|---|---|
| `header` | `record`, `protocol`, `tool` {`name`, `version`}, `run`, `started_utc`, `target`, `clock`, `checked`, `dut` {`name`, `in`}, `sim_model` ({`in`} \| `null`), `registry`, `input_digest`, `inputs` [{`kind`, `path`, `in`}], `roles` [{`role`, `type`, `source`, `driver`}], `flags` | `Header`. `n`은 0. `record`는 `RECORD_VERSION`, `protocol`은 `hbs_wire::PROTOCOL`. `tool.name`은 `hbs`. `checked`는 시뮬레이션 실행에서 `["test","plan","engine"]`. `sim_model`의 `null`은 "DUT 모델 없음". `driver`는 시뮬레이션 실행에서 `null`. `inputs`는 명령줄 순서의 시험 파일, DUT 프로필, 모델(있을 때), 타입 파일. `roles`는 계획의 역할 순서. `type`은 `TypeId`의 글(`supply@1`). `flags`는 1단계에서 `[]` |
| `refused` | `stage`, `diagnostics` [{`in`, `line`, `column`, `range` [시작, 끝], `severity`, `layer`, `kind`, `exceeded`?}] | `Refused`. 머리 뒤, 꼬리 앞에만. 계획을 거부한 진단(심각도 `error`와 `unresolved`)을 계획의 순서로. 메시지 글은 없다. `line`과 `column`은 범위 시작의 위치(`TextDocument::position`), `exceeded`는 한계 진단의 노트 |
| `fault` | `kind`, `detail`?, `at`?, `clock`? | `FaultEvent`. 테스트가 아니라 실행의 고장(OD-31). `at`은 엔진 시계가 돌고 있을 때 |
| `safe_plan` | `role`, `revision`, `plan` [{`channel`, `target`, `delay_ms`, `grace_ms`}], `outcome`, `detail`? | `SafePlanEvent`. 장비를 연 뒤 역할마다 하나. `outcome`은 `done`, `adapter_rejected`, `not_sent`, `unknown` |
| `enter` | `step`, `scope`, `title`, `at`, `clock` | `Enter`. 1단계의 범위는 `test`뿐 |
| `leave` | `step`, `scope`, `flow`, `at`, `clock` | `Leave`. `flow`는 본문이 왜 끝났는지다. 판정이 아니다 |
| `action` | `step`, `verb`, `args`?, `t`?, `clock`?, `outcome`, `error`?, `refusal`?, `precondition`?, `below_min`?, `detail`? | `ActionEvent`. `verb`는 `<role>.<verb>`. `args`는 인자가 없으면 없다(줄에 쓴 순서). `t`는 요청을 썼을 때 [보낸 순간, 답이나 결과를 안 순간]. `outcome`은 `LineOutcome`의 철자나 `refused`. `error`는 `refused`일 때만: `limit_refused`, `limit_unbound`, `precondition_unverified`, `effect_refused`. `refusal`은 `limit_refused`(거부 항목, 4.1절. 거부한 값마다 하나, 값이 어긴 규칙과 함께)와 `limit_unbound`(묶음 없는 항목)에. `precondition`은 {`reading`, `cause`}(읽기 이름과 원인). `effect_refused`는 효과 등급의 철자를 `detail.kind`에 쓴다(4.6절). `below_min`은 하한 미만의 한계 항목, 없으면 없다 |
| `read` | `step`?, `reading`, `cause`, `t`?, `clock`?, `outcome`, `values`?, `detail`? | `ReadEvent`. `step`은 `safe_confirm`에만 없다. `reading`은 `<role>.<reading>`. `t`는 요청을 썼을 때의 엔진 시계 구간. `outcome`은 `refused`를 뺀 여섯. `values` {필드: 양이나 낱말에 `origin`, `t` [ns \| `null`, ns], `clock`을 더한 것}은 `done`일 때만 있다. 값마다 어댑터가 알린 시각과 시계를 그대로 둔다(설계 7장) |
| `wait` | `step`, `t`, `clock`, `late` | `WaitEvent`. `late`는 하한을 넘은 ns |
| `verdict` | `step`, `mode`, `window`?, `evidence`?, `clock`?, `value`?, `origin`?, `samples`, `gap`?, `verdict`, `reason`? | `VerdictEvent`. 5.2절의 표. `reason`은 `inconclusive`, `not_evaluated`, `skipped`에만 |
| `safe` | `role`, `t`?, `clock`?, `outcome`, `channels` [{`channel`, `commanded` (true \| false \| null)}], `detail`? | `SafeEvent`. `device.safe`의 결과. `commanded`의 `null`은 응답이 말하지 않았다는 것. 응답에 채널이 없으면 `channels`는 `[]` |
| `end_state` | `role`, `channel`, `state` | `EndStateEvent`. 끝 상태표(5.3절) |
| `tail` | (없음) | `EventBody::Tail`. 마지막 줄 |

`detail`이 있는 때: `action`과 `read`는 `outcome`이 `device_rejected`, `adapter_rejected`, `failed`, `not_sent`, `unknown`일 때(`unknown`이면 `kind`가 원인: `deadline`, `reply_lost`, `outcome_unknown`, `io`, `not_understood`). `safe_plan`과 `safe`는 `done`이 아닐 때. 줄이 담는 결과의 철자는 `safe_plan`과 `safe`가 `done`, `adapter_rejected`, `not_sent`, `unknown`, `read`와 `action`이 여섯 모두다.

### 4.3 철자

닫힌 표다. `parse`는 `as_str`이 주는 철자만, 같은 대소문자로 안다. 기록 줄의 라벨에는 모르는 철자를 지닐 자리가 없다: 이 판이 모르는 철자가 든 줄을 `hbs_wire::record::decode_line`은 그 멤버의 `WrongType { field }`로 거절한다. 어떤 라벨도 그 자리를 대신하지 않는다. 모르는 철자를 원문 그대로 지니는 것(`hbs_wire`의 `Known::Unrecognized`)은 묶음 A의 다섯 멤버(`mode`, `outcome`, `origin`, `clock`, 오류의 `kind`)뿐이다(`hbs_wire.md` 5절). 장비가 준 모르는 출처나 시계는 기록 줄의 철자가 되지 않는다: 호스트는 그 답을 알아듣지 못한 답으로 적는다(5.4절, `peer_faults`의 테스트 8).

| 라벨 | 철자 |
|---|---|
| `InputKind` | `test dut sim type` |
| `RefusalStage` | `preflight` |
| `FaultKind` | `launch_failed handshake_failed open_failed port_lost sim_not_exited` |
| `LineOutcome` | `done device_rejected adapter_rejected failed unknown not_sent` |
| `ActionOutcome` | 위의 여섯과 `refused` |
| `RefusalError` | `limit_refused limit_unbound precondition_unverified effect_refused` |
| `LimitRule` | `above_max negative incomparable` |
| `ScopeKind` | `test` |
| `Flow` | `ran_to_end stopped_on_fail stopped_on_error port_lost` |
| `PreconditionCause` | `read_failed read_rejected read_not_sent read_unknown field_missing value_unreadable origin_lowered` |
| `ReadCause` | `line window precondition safe_confirm` |
| `Mode` | `expect always` |
| `EndState` | `confirmed commanded failed unknown` |

`Source`, `ClockName`, `Origin`, `Verdict`(`verdict`와 `reason` 두 멤버), `Severity`, `Layer`, `EffectClass`의 철자는 `hbs_schema.md` 7절의 것이다.

### 4.4 가릴 머리 필드

기록을 기준과 견줄 때 가리는 곳은 머리의 넷뿐이다(TS-15): `tool.version`, `run`, `started_utc`, `inputs[].path`. 기준 기록은 그 자리에 글 `*`을 가진다. 목록과 그것을 적용하는 함수는 `hbs_wire::record`의 `MASKED_HEADER_FIELDS`와 `mask_header`다. 그 밖의 무엇도 견줌에서 봐주지 않는다.

### 4.5 1단계 기록에 쓰는 값

값(`Value`)은 양과 낱말만 쓴다. `Int`, `Bool`, `Text` 값은 1단계 타입에 없고 기록의 철자도 아직 없다: 낱말과 글을 `{"value":…}` 하나로는 가를 수 없다. 그런 값을 쓰는 타입을 들이는 계약이 철자를 정하고 이 문서를 넓힌다. 그때까지 `hbs_wire`는 그 값을 쓰지 않는다(`Unencodable`).

### 4.6 타입과 줄이 한 곳에서 만나는 두 자리

- 거부된 동작(`ActionOutcome::Refused`)의 `detail`은 `None`이다: 상대가 말한 것이 없다. 줄의 `detail`은 `EffectRefused { effect }`일 때만 있고 `{"kind":"<효과 등급>"}`이다. 다른 거부는 `detail`이 없다.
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
| 창 안 `expect`, 실패 | 창 | 첫 표본의 시작부터 마지막 표본의 끝 | 마지막 표본의 것 | 전부, 간격 |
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

### 5.4 호스트가 쓰는 자세한 것의 `kind`

호출과 교환의 줄(`action`, `read`, `safe_plan`, `safe`):

| 자리 | `kind` | `text` |
|---|---|---|
| 응답 `outcome` `rejected`, `failed` | `rejected`, `failed` | 응답이 준 글이 있을 때 |
| 오류 `not_sent`, `rejected`, `unsupported`, `out_of_range` | 오류 종류의 철자 | 오류의 `detail` |
| 오류 `outcome_unknown`, `io` | 오류 종류의 철자 | 오류의 `detail` |
| 알아듣지 못한 응답 | `not_understood` | 받은 `result`나 `error` 멤버의 JSON 글 그대로 |
| 쓴 요청의 답을 잃음(`Outstanding::Written(ReplyLost)`) | `reply_lost` | 없음 |
| 쓴 요청의 호스트 한도가 지남(`Outstanding::Written(Deadline)`) | `deadline` | 없음 |
| 쓰지 못한 요청(`Outstanding::NotWritten`) | 포트를 잃은 이유(아래 목록) | 그 목록대로 |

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

- 앞의 여섯은 `hbs_rpc::EndReason`의 갈래마다 하나다(`Fault`는 오류 종류로 셋). `EndReason`은 닫힌 열거이므로 호스트의 대응은 빠짐이 없다. 뒤의 넷은 호스트가 정하는 이유다.
- 연결이 끝난 뒤 쓰려던 요청이 거절되면(`hbs_rpc`의 `Closed`) 자세한 것은 `transport`가 아니라 그 연결의 끝 이유의 낱말이다. 연결의 입력은 끝 이유가 저장되기 전에 닫힐 수 있으므로(어댑터가 나갔고 그 출력을 아직 끝까지 읽는 중), 호스트는 끝 이유를 연결의 종료 신호(`Connection::termination()`, `hbs_rpc.md`)로 호스트 한도(`sim_reply`)까지 기다린다. 그 안에 오지 않으면 자세한 것은 `deadline`이다: 한도가 답 없이 지났다. `transport`는 끝난 연결에 쓰지 않는다(`hbs_cli.md` 6.5절, 꾸러미 S1-R 판정의 honesty-2와 그 뒤의 판정).
- 오류의 글(`e`의 글, `transport`의 `hbs_rpc` 오류 글, `unencodable`의 `hbs_wire` 거절 글)은 사람이 읽는 글이고 그 모양은 계약이 아니다. 낱말(`kind`)이 계약이다. `not_understood`의 `text`는 받은 원문 그대로다.

## 6. fold

`fold(events)`는 기록을 결과로 접는다. 결과의 어느 것도 기록에 저장하지 않는다.

### 6.1 기록이 아닌 것 (`FoldError`)

기록의 처음부터 보아 첫 문제를 돌려준다. 한 줄에 문제가 둘 이상이면 그 줄은 이 차례로 본다: 첫 줄이면 먼저 머리인지(`NoHeader`)와 판(`UnknownRecordVersion`)을, 그다음 번호(`OutOfOrder`), 원천(`MixedSource`), 꼬리 뒤(`AfterTail`), 자리(`Misplaced`)다. 판을 먼저 보는 것은 모르는 판의 다른 멤버를 믿을 수 없어서다(14절의 20).

| 오류 | 언제 |
|---|---|
| `NoHeader` | 줄이 없거나 첫 줄이 머리가 아니다 |
| `UnknownRecordVersion { record }` | 머리의 `record`가 `RECORD_VERSION`이 아니다 |
| `OutOfOrder { n }` | 자리 i의 줄이 `n` i를 갖지 않는다(`n`은 그 줄의 것) |
| `MixedSource { n }` | 줄의 `source`가 머리의 `target`이 아니다 |
| `AfterTail { n }` | 꼬리 뒤에 줄이 있다 |
| `Misplaced { n }` | 기록에 자리가 없는 줄: 둘째 머리, 테스트가 열려 있는데 온 `enter`, 열린 테스트가 없거나 단계가 다른 `leave`, 단계가 있는데 열린 테스트 밖이거나 다른 테스트를 가리키는 줄(`action`, 단계 있는 `read`, `wait`, `verdict`), `safe_confirm`이 아닌데 단계가 없는 `read`와 그 반대 |

- 단계가 있는 줄은 두 조건을 다 채울 때만 열린 테스트의 줄이다: `in`이 그 테스트의 `enter` 단계의 것과 같고, 경로가 그 테스트의 경로이거나(본문) 그 뒤에 `setup` 하나나 `teardown` 하나가 붙은 것이다. 그 밖(다른 파일, 다른 테스트, `[file]`, `[file, test:1, setup, setup]`, `[file, test:1, teardown, setup]` 같은 경로)은 `Misplaced`다. 1단계의 경로 마디는 4.1절의 넷뿐이다(14절의 21).

### 6.2 결과

- `complete`: 마지막 줄이 꼬리다. 꼬리가 없으면 미완이다(`false`).
- `refused`: `refused` 줄이 있다. `faults`: `fault` 줄의 종류를 기록 순서로. `source`: 머리의 `target`.
- `tests`: `enter` 하나에 `TestResult` 하나, 기록 순서로. `step`과 `title`은 `enter`의 것이다. `lines`는 그 테스트 안의 `verdict` 줄 전부(`setup`, 본문, `teardown`)를 기록 순서로.
- `end_states`: `end_state` 줄마다 하나, 기록 순서로.

### 6.3 테스트의 판정 (계획 3.7절, OD-14, OD-35)

1. 줄의 문맥은 단계 경로로 읽는다: `setup` 마디, `teardown` 마디, 둘 다 없으면 본문.
2. 본문: 본문 `verdict` 줄 가운데 무게(`Verdict::weight`)가 있는 줄마다 그 판정, 그리고 `done`으로 끝나지 않은 본문의 `action`(거부 포함)이나 `read`마다 `Error`가 판정 후보다.
3. `setup`: `done`으로 끝나지 않은 동작이나 읽기, `pass`가 아닌 판정 줄이 있으면 `setup_failed`이고 판정 후보 `Error`를 준다(준비 실패). `teardown`: 같은 것들이 `cleanup_failed`만 세운다. 판정도 종료 코드도 바꾸지 않는다.
4. `leave`의 `flow`가 `port_lost`이거나 `leave` 없이 끝난 테스트는 판정 후보 `Error`를 준다.
5. 2~4가 준 후보 가운데 가장 무거운 것이 판정이다. 무게가 같으면 기록에서 먼저 온 것이다(설계 6.7절: 부모는 자식 가운데 가장 무거운 것). 그래서 본문의 `aborted` 판정 줄은 3번과 4번의 `Error`보다 무겁다(14절의 22). 2~4가 아무것도 주지 않으면 `NoVerdict`다(판정 없음). 통과가 아니다.
6. `checks`: 본문 `verdict` 줄 가운데 무게가 있는 줄의 수. `not_evaluated`, `skipped`, `no_verdict`는 무게가 없다. `setup`과 `teardown`의 판정 줄은 세지 않는다.
7. `flow`는 판정을 정하지 않는다.

## 7. 종료 코드 `exit_code`

첫 규칙이 이긴다.

| 순서 | 코드 | 언제 |
|---|---|---|
| 1 | 4 `Unconfirmed` | 기록이 미완이다(`complete`가 거짓) |
| 2 | 2 `Errored` | 거부됐다, 고장이 있다, 판정이 `Error`나 `Aborted`인 테스트가 있다, `confirmed`가 아닌 끝 상태가 있다(OD-34) |
| 3 | 1 `Failed` | 판정이 `Fail`이나 `Inconclusive`인 테스트가 있다 |
| 4 | 3 `NothingRan` | 들어간 테스트가 없다 |
| 5 | 0 `Clean` | 그 밖. `NoVerdict` 테스트도 여기다. 이 코드가 그 테스트를 통과라 부르지 않는다 |

## 8. 보장

1. 줄의 철자 표는 닫혀 있고 `as_str`과 `parse`는 서로의 역이다.
2. `exit_code`는 7절의 순서 그대로다. 미완은 다른 무엇보다 먼저 4다.
3. `NoVerdict`는 통과로도, 그 자체로 0이 아닌 코드로도 바뀌지 않는다.
4. 기록에 없는 것을 결과에 지어 넣지 않는다. 결과의 모든 것은 기록의 줄에서 온다.
5. 시뮬레이션 실행의 모든 줄은 그렇다고 말한다(I13). 머리와 다른 원천의 줄은 결과가 아니라 fold 오류다.
6. `fold`는 어떤 입력에도 panic하지 않는다. 같은 줄은 같은 결과를 준다.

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
- `Debug` 출력의 모양.

## 10. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| `let`, `watch`, 반복, 그룹, 첨부, 무장, 플래그, 일시 정지의 줄 | 계약 25, 29, 33 |
| 벤치 실행의 머리(`target` `bench`, 드라이버), 3단계의 끝 상태 반쪽("벤치 끝 상태 확인 안 됨") | 3단계(계약 32와 관문) |
| `Int`, `Bool`, `Text` 값의 철자 | 그 값 타입을 쓰는 타입을 들이는 계약(계약 24) |
| JUnit, CSV 내보내기 | 7단계(EXE-6). ADR 0024 C의 `NoVerdict` 규칙은 이미 fold에 있다 |
| "기록 정리" | 5단계 |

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

## 12. 구현 꾸러미가 닫은 것

구현 꾸러미 S1-9가 ACC-1.10의 기록 부분을 닫았다. 시험은 통합 시험 대상 하나(`tests/hbs_record.rs`)의 모듈이다. 통합 시험은 fixture를 쓰므로 cargo 기능 `fixtures`를 켜고 돈다.

- 시나리오마다 `fold(&events_<id>()) == Ok(result_<id>())`와 `exit_code(&result_<id>()) == exit_<id>()`(`tests/fold/`, `tests/exit/`).
- 끊긴 기록은 미완이고 4로 접힌다(꼬리 앞의 모든 자르기). 원천이 섞인 기록은 `MixedSource`다. 6.1절의 오류마다 사례 하나, 그리고 한 줄 안의 검사 차례(`tests/fold/`).
- 6.3절의 판정 규칙과 6.2절의 결과는 손으로 지은 작은 기록으로 하나씩 본다(`tests/verdicts/`). `fold`의 속성은 `tests/properties/`가 `failure_persistence: None`으로 본다.
- 철자 표는 `tests/spelling/`, 데이터 파일의 바이트와 다이제스트는 `tests/files/`, 결과 fixture가 기록에서 옮기는 부분은 `tests/results/`, 사건의 단계가 시험 파일의 맞는 줄을 가리킨다는 것은 `tests/steps/`가 본다(13절).
- `src/fixtures/`, `fixtures/`, 이 문서는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

다른 꾸러미가 이 계약의 fixture로 닫는 것: `hbs_wire`(S1-12, 병합됨)는 기준 기록의 모든 줄과 `variants.lines`의 줄이 복호되어 같은 바이트로 다시 쓰이고 `events_<id>()`·`line_variants()`의 줄과 같다는 것을 확인한다. `hbs_run_store`(S1-13)는 쓴 파일이 `mask_header` 뒤에 기준과 바이트로 같다는 것을, 엔진(S1-11)은 내보낸 줄이 머리와 꼬리를 뺀 `events_<id>()`와 같다는 것을 확인한다. 계산한 레지스트리·실행 입력 다이제스트가 `runs.txt`와 같다는 것은 `hbs_cli`(S1-15)의 시나리오 시험이 본다(`hbs_files.md` 11절).

## 13. 만든 방법

- 기준 기록은 계획 1.3절의 시간표, 3.10절의 꼴, 2.3절의 판정 표에서 줄마다 손으로 썼다. 타입 있는 사건 fixture도 같은 근거에서 따로 썼다. 두 모양은 `hbs_wire`의 시험이 견준다.
- 파일 다이제스트와 해시한 글의 다이제스트는 `sha256sum fixtures/s1/runs/digest_texts/*.txt packs/std/types/supply.type.toml fixtures/s1/project/tests/*.hbt fixtures/s1/project/duts/*`로 계산하고 `runs.txt`와 다른 다이제스트 파일의 값과 같은지 보았다. 같은 값을 `Get-FileHash -Algorithm SHA256`로도 얻는다.
- 기준 기록은 쓴 뒤 독립된 점검 스크립트로 보았다: 줄마다 JSON이고 공백이 없다, 키 순서가 4.2절의 표다, `n`이 0부터 빈틈없다, 시각과 `clock`이 함께 다닌다, 다이제스트가 다이제스트 파일의 값이다, 단계 참조가 시험 파일에서 맞는 종류의 줄을 가리키고 경로가 그 자리와 맞다.
- 크레이트의 시험이 손의 모양들을 서로 견준다: 줄 수와 사건 수, 기록이 인용하는 다이제스트가 정확히 그 입력의 것, 타입 있는 머리의 다이제스트, 해시한 글이 다른 단위의 다이제스트로 지은 3.11절의 글, 사건의 단계가 계약 15의 `script_<id>()`에서 맞는 줄을 가리킨다는 것(계획 fixture는 `hbs_plan`의 시험이 같은 스크립트에 견준다), 결과 fixture가 기록에서 옮기는 부분(테스트, 판정 줄, 끝 상태, 고장, 거부, 꼬리)과 `checks`의 수.

## 14. 계획의 글자보다 더 정한 것

S1-9와 이웃 계약(18, 21)이 이 문서만 읽고 구현하므로 계약 단위가 1~19를 정했다(주도 세션이 확인했다, 꾸러미 S1-C 결정 9절 53). 20부터는 S1-9가 구현하며 고른 읽기이고 주도 세션이 받아들였다(결정 12절, S1-9의 1과 2).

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
