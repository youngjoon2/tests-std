# 접점 21: 실행 엔진의 경계, 가드와 `CheckedCall` (`hbs_engine`)

계약 21의 설명 문서 가운데 엔진 부분(`hbs_engine`)이다. 입력을 넘기는 규칙, `hbs run`의 순서, 응답의 대응표, 연결의 소유는 같은 계약의 CLI 부분(`hbs_cli.md`)이 적는다. 코드는 `crates/hbs_engine/`에 있다. 계약 32a의 연습 세션 생성은 개발 전용 fixture 모듈에 갇힌다(12·17절).

- 크레이트: `hbs_engine`. 순수 계층의 다섯째 층이다. `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`과, 허가된 예외로 `hbs_record`에 의존한다(엔진이 기록 줄을 `hbs_record::EventBody`로 낸다. 호스트에 사본 모델이 없다). 시험에서만 `hbs_text`, `proptest`, `hbs_sim`을 쓴다. `hbs_sim`은 일반 의존이 될 수 없다: 엔진은 쌍둥이를 모른다.
- 하는 일: 돌 수 있는 계획 하나를 한 실행으로 돈다. 호스트가 넣는 입력(`Input`)마다 호스트가 할 일(`Effect`)을 순서대로 돌려주는 상태 기계다(OD-1). 모든 장비 호출을 가드에 통과시키고, 창 안의 판정 줄을 표본으로 판정하고, 끝에서 연 역할을 안전화하고, 기록의 줄을 낸다.
- 하지 않는 일: IO, 시계, 스레드가 없다. 시간은 입력의 `now`와 `at`으로만 안다. 프로토콜과 필드 이름을 모른다(`hbs_wire`). 파일을 읽지 않고 다이제스트를 계산하지 않는다. 기록의 번호와 원천을 매기지 않는다(`hbs_run_store`). 결과와 종료 코드를 접지 않는다(`hbs_record::fold`). 응답을 해석하지 않는다: 알아듣지 못한 응답은 호스트가 이미 `Unknown(NotUnderstood)`로 바꿔 넘긴다.
- 상태: 계약 21의 표면은 구현되었다(구현 꾸러미 S1-11, ACC-1.5. 별도 검토 뒤 수정 회차 하나). 2절의 표면은 모두 3~7절대로 동작한다. 계약 29의 단위 29d(꾸러미 S2-C3 행 i1)가 16절에서 표면과 동작을 넓혔다. 구현 꾸러미 S2-N14가 그 동작을 세 행으로 채운다. 행 r1(노드와 범위)이 계획을 1단계 모양으로 낮추던 길을 없앴다: 엔진은 계약 25의 계획 IR을 그대로 걷는다(`src/walk.rs`). 행 r2(스트림)가 묶음 B의 입력과 효과(구독, 장벽, 스트림 메시지, 잡기), 워터마크, 사건 읽기를 관찰하는 줄을 채웠다(`src/stream.rs`, 16.27절). 행 r3(시나리오와 마무리)이 시나리오 일곱을 기준 기록에 대어 닫고(`tests/stage_two/scenarios.rs`, 16.15절), `EngineError::NotInThisStage`를 없앴다(16.2절, 16.29절). 계약 32a가 더한 단계 골격과 S3-N2의 몫은 17절에 따로 적는다. 별도 검토 뒤 수정 회차 하나가 세 행으로 결함과 계약의 문제를 고쳤다(꾸러미 S2-C 결정 47절: 16.31~16.33절). 이 판의 엔진이 돌리지 않는 선언(파생 읽기, 안전 동작의 규칙을 어기는 타입, 인자를 단 `start`)은 `EngineError::Unsupported`로 적힌 한계다(3절. 뒤의 둘은 계약 변경 S3-CS 행 CS-a가 2단계의 "필수 매개변수가 있는 안전 동작" 자리에 두었다).

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 엔진은 IO가 없는 순수 상태 기계다. 시계와 장비를 주입받는다. 기한과 판정의 시간 논리가 여기에 있고 주입한 시계로 시험한다 | 설계 7장 "프로세스 모델" |
| 모든 호출이 가드를 지난다. 가드만 `CheckedCall`을 만들고 장비 링크는 그것만 받는다. 효과 등급, 한계, 사전 조건. 위반은 거부이고 깎지 않는다. 한계와 그 출처를 이름으로 든다. 정격 하한 미만은 허용하고 적는다 | 설계 7장 "가드와 한계". ADR 0021. `architecture/quality-rules.md` HB-11, HB-12, I7, I12 |
| 판정은 엔진 시계의 구간으로 한다. 장비가 준 시각은 기록하고 판정에 쓰지 않는다. 대기마다 늦은 정도를 기록한다 | 설계 7장 "시간, 정직하게" |
| 안전 계획, 안전 순서는 전원을 넣은 역순, 확인은 엔진이 직접 읽어서 한다, 채널별 끝 상태표 | 설계 7장 "안전 계획과 사다리". HB-17, I15 |
| 시뮬레이션 실행에서 엔진이 시간을 소유한다. 시뮬레이션 실행이 검증하는 것은 테스트, 계획, 엔진이다 | 설계 7장 "시뮬레이션과 사전 점검" |
| 창의 구간, 보내는 순간부터 판정하는 `always`, 판정 불가의 이유 | 설계 6.5절 |
| 문맥(본문, `setup`, `teardown`)이 결과의 종류를 정한다. 준비 실패, 정리 실패, `on fail stop` | 설계 6.6절 |
| 판정 낱말과 무게, 판정 없음은 통과가 아니다 | 설계 6.7절. ADR 0024 C. ER-8 |
| 모르는 것은 값이다. 알 수 없음은 실패가 아니다. 기한이 지난 것과 답을 잃은 것은 다르다 | 설계 1장의 정직성 규칙. FB-2, FB-5, ER-3 |
| 시뮬레이션 실행의 모든 줄은 그렇다고 말한다. 원천은 호스트가 적는다 | I13. HB-25 |
| 공개 표면, 엔진의 실행 규칙(계획 2.3절), 경계의 타입(3.6절), 가상 시간 규약(3.12절), 프로세스 없는 사례(1.4절) | 꾸러미 S1-C 계획 계약 21 |
| 상태 기계(OD-1), 안전 계획과 끝 안전화(OD-9), 창 안의 표본 뽑기(OD-12), 정리 실패(OD-14), `on`의 사전 조건과 원인(OD-29), 실행의 고장(OD-31), `setup`·`teardown`의 판정 줄은 검사가 아니다(OD-35), 모르는 철자와 필드(OD-41) | 꾸러미 S1-C의 결정(`decisions.md`) |
| 기준 기록이 바이트로 고정한 엔진의 줄 | `hbs_record.md` 5절 |
| 계획 IR, 단계 참조와 기록 줄의 대응 | `hbs_plan.md` 3절 |
| 한계의 묶음(`DutProfile::limit`) | `hbs_bench.md` 3절 |
| 타입의 동작, 읽기, 필드, 출처의 상한, `requires_fresh`, `safe` | `hbs_catalog.md` 3절 |
| 수용 기준 ACC-1.5 | 설계 12장. `spec/requirements.md` |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 15절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 9절 53, 15절).

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Name`, `Value`, `EffectClass`, `Origin`, `Source`, `ClockName`, `Nanos`, `TimeSpan`, `TimeInterval`, `StepRef`, `Detail`, `Rating`은 `hbs_schema`의 것, `EventBody`, `SafePlanLine`, `StreamRef`, `LineThrough`는 `hbs_record`의 것, `RunnablePlan`은 `hbs_plan`의 것, `Registry`는 `hbs_catalog`의 것, `DutProfile`은 `hbs_bench`의 것이다. 이 크레이트는 다시 내보내지 않는다. `// 29d` 표시는 계약 29d가 더한 것이다(16.1절).

```rust
#[non_exhaustive] pub enum RunTarget { Simulated, Bench }                                    // + Copy
impl RunTarget { pub fn source(&self) -> Source; pub fn clock(&self) -> ClockName; }
pub struct RunConfig { pub target: RunTarget, pub session: SessionShape, pub call_deadline_ms: u64 }             // + Copy

pub enum EngineError { ContextMismatch { role: Name },
    Unsupported { role: Name, member: Name, cause: UnsupportedCause },                 // S2-N14 수정 회차(결정 47의 C8), S3-CS CS-a, 3절
    UnexpectedInput { detail: String }, AlreadyFinished }
pub enum UnsupportedCause { DerivedReading, SafeVerbRule, StartArguments }            // + Copy. S2-N14 수정 회차, S3-CS CS-a(SafeVerbParams를 대신한다)
pub struct Engine { /* 비공개 */ }                                                     // Debug만
impl Engine {
    pub fn new(plan: RunnablePlan, registry: Arc<Registry>, dut: Arc<DutProfile>, config: RunConfig) -> Result<Engine, EngineError>;
    pub fn handle(&mut self, input: Input) -> Result<Vec<Effect>, EngineError>;
    pub fn is_finished(&self) -> bool;
    pub fn waiting_until(&self) -> Option<Nanos>;                                       // FX-BENCH: 걸린 대기의 at, 4.1절의 "거둔 대기"
}
pub fn roles_to_open(plan: &RunnablePlan, registry: &Registry, dut: &DutProfile)
    -> Result<Vec<Name>, EngineError>;                                                 // 29d(행 j0), 16.9절. S2-N14 수정 회차(결정 47의 C4): 뒤의 둘

pub struct CheckedCall { /* 비공개 */ }                                                // Debug, PartialEq, Eq만
impl CheckedCall { pub fn role(&self) -> &Name; pub fn into_parts(self) -> CallParts; }
pub struct CallParts { pub serial: CallSerial, pub role: Name, pub member: Name, pub kind: CallKind,
    pub args: Vec<(Name, Value)>, pub effect: EffectClass, pub cause: CallCause, pub step: Option<StepRef> }
pub struct CallSerial(pub u64);                                                        // + Copy, Hash, PartialOrd, Ord
impl CallSerial { pub fn as_text(&self) -> String; }
pub enum CallKind { Verb, Reading }                                                    // + Copy
pub enum CallCause { Line, Window, Precondition, SafeConfirm }                         // + Copy

pub struct OpenedRole { pub role: Name, pub channels: Vec<String>,
    pub ratings: Vec<Rating>, pub groups: Vec<Name> }                                  // 29d: 뒤의 둘
pub struct StreamItem { pub values: Vec<(Name, Value)>, pub origin: Origin, pub t: TimeInterval, pub clock: ClockName }   // 29d
pub enum ItemIn { Understood(StreamItem), Raw(String) }                                // 29d
pub struct StreamBatch { pub seq: u64, pub items: Vec<ItemIn>, pub through: Option<LineThrough>, pub unknown_fields: Vec<hbs_record::UnknownMember> }   // 29d. 29d(수정): through가 LineThrough
pub struct Observed { pub name: Name, pub value: Value, pub origin: Origin, pub t: TimeInterval, pub clock: ClockName }
pub enum UnknownCause { Deadline, ReplyLost, AdapterSaidUnknown, Io, NotUnderstood }   // + Copy
impl UnknownCause { pub fn as_str(&self) -> &'static str; }
pub enum CallReply { Done { values: Vec<Observed> }, Aggregate { values: Vec<Observed>, basis: hbs_record::version7::Basis } /* P3-AGG */, DeviceRejected { detail: Detail }, Failed { detail: Detail },
    AdapterRejected { detail: Detail }, NotSent { detail: Detail }, Unknown { cause: UnknownCause, detail: Detail } }
pub enum ExchangeOutcome { Done, AdapterRejected { detail: Detail }, NotSent { detail: Detail },
    Unknown { cause: UnknownCause, detail: Detail } }
pub struct SafeChannelResult { pub channel: String, pub commanded: Option<bool> }
pub enum Outstanding { None, NotWritten, Written(UnknownCause) }                       // + Copy
pub enum RunEnd { Completed, PortLost }                                                // + Copy
#[non_exhaustive] pub enum Input {
    Started { now: Nanos, opened: Vec<OpenedRole> },
    Reply { serial: CallSerial, reply: CallReply, at: TimeSpan },
    SafePlanResult { role: Name, revision: u64, outcome: ExchangeOutcome },
    SafeResult { role: Name, outcome: ExchangeOutcome, channels: Vec<SafeChannelResult>, at: TimeSpan },
    TimeReached { now: Nanos },
    PortLost { detail: Detail, now: Nanos, outstanding: Outstanding },
    Subscribed { stream: StreamRef, outcome: ExchangeOutcome, at: TimeSpan },            // 29d
    Marked { stream: StreamRef, outcome: ExchangeOutcome, mark_seq: Option<u64>, at: TimeSpan },   // 29d
    Stream { stream: StreamRef, batch: StreamBatch, at: Nanos } }                      // 29d
#[non_exhaustive] pub enum Effect {                                                    // Debug, PartialEq, Eq만
    Call { call: CheckedCall, deadline_ms: u64 },
    StoreSafePlan { role: Name, revision: u64, entries: Vec<SafePlanLine> },
    Safe { role: Name },
    WaitUntil { at: Nanos },
    Record(EventBody),
    Finished(RunEnd),
    Subscribe { stream: StreamRef, role: Name, reading: Name },                        // 29d
    Mark { stream: StreamRef },                                                        // 29d
    Capture { handle: Name, body: EventBody } }                                        // 29d
```

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `RunTarget` | 실행이 무엇을 모는가 | 3단계의 대상은 시뮬레이터와 안전 관문 이후의 벤치다(HB-22, 17.1절). `#[non_exhaustive]` |
| `RunTarget::source` | 대상이 원천 라벨이 되는 유일한 곳 | `Simulated` → `Source::Simulated`, `Bench` → `Source::Bench`. 기록 머리, 기록 저장소, 모든 줄이 이 라벨을 쓴다 |
| `RunTarget::clock` | 시뮬레이터 대상의 기본 시계 | `Simulated` → `ClockName::Virtual`(계획 3.12절 규칙 5: 시뮬레이션 실행에서 엔진 시계는 가상 시계다). 계약 32a에서는 세션까지 아는 `RunConfig::clock()`이 기록과 엔진의 시계를 정한다(17.1절) |
| `RunConfig` | 한 실행의 엔진 설정 | `call_deadline_ms`는 엔진이 모든 호출에 붙이는 값이다. 값은 호스트의 상수(`hbs_cli::CALL_DEADLINE_MS`, OD-40)이고 엔진은 싣기만 한다 |
| `Engine` | 계획 하나의 실행 하나 | 비공개 상태. `Clone`이 아니다: 복사본 둘이 한 확인된 호출을 두 요청으로 만들 수 있다 |
| `CheckedCall` | 가드를 지난 장비 호출 | 공개 생성자, `Clone`, `Default`, fixture가 없다. 필드는 가드 모듈 안에서만 보인다. `into_parts(self)`가 써 버린다. 확인된 호출 하나는 요청 하나가 한 번 된다(I7) |
| `CallParts` | 확인된 호출의 내용, 부호화용 | 평범한 데이터다. 가졌다고 보낼 수 있는 것이 아니다: 링크의 장비 호출 입구는 `CheckedCall`만 받는다(`hbs_cli.md`) |
| `CallSerial` | 실행 안에서 호출 하나의 정체 | 4.3절. 글 꼴 `c<n>`이 요청의 `call` 멤버다 |
| `CallKind` | `Verb`(동작), `Reading`(레벨 읽기. 읽기 이름을 멤버로 하는 호출로 간다, OD-2) | |
| `CallCause` | 왜 부르나 | `Line`(동작 줄, 창 밖 `expect`의 읽기), `Window`(창의 표본), `Precondition`(`requires_fresh` 읽기), `SafeConfirm`(끝의 확인 읽기), `Arming`(무장 중 보호 호출). 이유이지 허가가 아니다 |
| `OpenedRole` | 호스트가 역할 하나에 연 것 | 채널의 정체는 호스트가 안다. 엔진은 여기서 배워 안전 계획과 끝 상태에 쓴다. `ratings`와 `groups`는 계약 29d(16.1절) |
| `Observed` | 호출이 돌려준 값 하나 | 호스트가 선언된 타입과 출처 상한에 이미 대 보았다. `t`와 `clock`은 어댑터가 알린 그대로이고 기록만 한다. 판정에 쓰지 않는다(설계 7장) |
| `UnknownCause` | 결과를 모르는 이유 | 철자 `deadline reply_lost outcome_unknown io not_understood`(`as_str`). `unknown` 기록 줄의 자세한 것의 `kind`다(`hbs_record.md` 4.2절, 5.4절) |
| `CallReply` | 호스트가 본 호출의 결과 | 대응표는 `hbs_cli.md`가 가진다. `Unknown`은 `Failed`도 `Done`도 아니다 |
| `ExchangeOutcome` | 안전 계획 저장과 안전 요청의 결과 | `CallReply`에서 장비의 답 둘(`DeviceRejected`, `Failed`)이 없는 꼴 |
| `SafeChannelResult` | 어댑터가 채널 하나에 대해 말한 것 | `commanded`의 `None`은 답이 말하지 않았다는 것 |
| `Outstanding` | 포트를 잃을 때 걸려 있던 교환의 요청에 대해 호스트가 아는 것 | 5.8절 |
| `RunEnd` | 실행이 어떻게 끝났나 | `Completed`, `PortLost` |
| `Input`, `Effect` | 호스트와 엔진 사이의 전부 | 4절. 둘 다 `#[non_exhaustive]`: 계약 29d가 묶음 B의 갈래를 더했고(16.1절) 계약 32가 넓힌다. `Effect`는 `Clone`이 아니다 |

- 이 계약의 타입에는 `Display` 구현이 없다. 오류 열거(`EngineError`)에도 없다. 사용자가 보는 글은 `hbs_cli.md`가 가진다. `UnexpectedInput::detail`은 사람이 읽는 글이고 계약이 아니다.
- 가드 모듈(`src/guard.rs`)이 `CheckedCall`을 정의하고 짓는다. 필드가 그 모듈 밖에서 보이지 않으므로 짓는 코드는 그 모듈에만 있을 수 있다(8절 2).

## 3. 엔진 짓기 (`Engine::new`)

`new`는 계획을 선언에 대 본다. 첫 문제가 `Err(EngineError::ContextMismatch { role })`이고, `role`은 문제가 난 역할이다. 계획의 역할 순서로, 역할 안에서는 아래 순서로 본다.

1. DUT 프로필에 그 이름의 역할이 있고, 그 역할의 타입 이름이 계획 역할의 `type_id.name`이다.
2. 레지스트리에 `type_id`와 정확히 같은 id의 타입이 있다(맨 이름 찾기가 아니다).
3. `PlanRole::safe`가 그 타입의 `safe`를 낮춘 것이다: `verb`가 타입의 `safe.verb`, `effect`가 그 동작의 효과 등급, `confirm`이 `safe.confirm` 조건의 읽기, 필드, 연산자, 값이다.
4. 계획의 노드가 부르는 역할이 계획의 역할이고, 그 노드가 부르는 동작, 읽기, 필드가 그 타입에 있다. 관측(`Observation`)의 읽기는 레벨 읽기이고 `poll_period`가 그 읽기가 선언한 주기다. 동작 노드가 부르는 동작의 `requires_fresh` 읽기마다 그 타입의 레벨 읽기다.
5. 동작 노드(`Invoke`)의 인자 이름이 그 동작의 선언(`Verb::params`)과 맞는다: 선언에 없는 이름이 없고, 선언의 필수 인자(`Param::required`)가 모두 있다. 문제가 있으면 `ContextMismatch { role }`(그 노드의 역할)이다.

- 계획의 역할을 모두 본 뒤, 계획이 묶지 않은 역할을 부르는 노드가 있으면 계획 순서로 첫 그런 노드의 역할이 `role`이다.
- `new`는 계획을 낮추지 않는다(꾸러미 S2-N14 행 r1): `src/fit.rs`가 계약 25의 계획 IR을 그대로 선언에 대 보고, 실행이 그 노드를 걷는다. 위 1~5번은 계약 25의 모든 꼴에 선다: 역할의 안전 상태는 프로필의 역할이 쓴 위치(`hbs_bench::Role::safe`)에 대한 타입의 안전 상태(`DeviceType::safe_for`)이고, 계획의 위치가 그 위치와 같아야 한다. 동작은 그 역할에 대해 쪽을 알아야 하고(`effect_of`가 `Some`, 16.11절의 1), 관측과 `let`과 `wait until`의 읽기는 계획이 든 등급과 폴 주기와 필드와 인자(읽기의 매개변수)로, `start`의 스트림은 타입의 스트림과 그 매개변수로 맞는다. 계획에 `destructive` 호출이 있으면 `[identify]`의 조건을 묶는다(16.11절의 "조건의 묶음"). 사건 읽기의 인자는 거르개이고 저마다 좁히는 필드를 이름 붙여야 한다(`Param::filter`, E4). 맞춤 앞에, 이 판이 모르는 꼴(계약 25 뒤의 `#[non_exhaustive]` 갈래)이 든 계획은 역할을 대지 않는 오류 `Err(EngineError::UnexpectedInput { detail })`다(16.2절). 이것이 꾸러미 S1-11 수정 전달의 F5 보류(어느 역할을 댈지)를 닫는다(꾸러미 S2-C 계획 9절: "the wildcard arm answers an error variant without a role"). 파생 읽기(`console.number`)의 관찰도 4번대로 그 선언에 대 본다: 읽기가 그 타입의 것이고 등급과 인자(추출기의 입력이고 거르개가 아니다)가 맞아야 한다. 파생 읽기에는 필드가 없으므로(`hbs_catalog.md` 16.5절) 그 줄은 계획기가 짓는 꼴대로 읽기 자신의 이름을 읽는다. 추출기가 읽는 선언이면(`hbs_catalog.md` 16.4.1절의 `number_source`) 입력 `pattern`은 계획 때 아는 값(쓴 값, `$dut.` 값, 기본값)이고 추출기가 읽는 패턴이며 `unit`은 단위 값이어야 한다(3.1절, FX-ENG3). 추출기가 읽지 못하는 선언의 관찰은 아래의 "이 판의 엔진이 돌리지 않는 선언"이다(꾸러미 S2-C 결정 47절의 C8). 그다음, 설계가 사건 읽기를 두지 않는 자리(창 밖 `expect`, `wait until`, 창 밖 `let`, 창 안의 `always`와 `for D`, `watch always`)에서 사건 읽기를 관찰하는 계획은 그 줄의 역할로 `ContextMismatch`다(E9, 설계 6.6절. 엔진에는 그 길이 없다, 16.27절의 16).
- 사건 읽기의 자리 다음에, 시간에 걸쳐 읽는 줄(창 안의 판정 줄과 `let`, `wait until`, `watch`)의 원천이 `$name`이나 `call`인 계획은 역할을 대지 않는 `Err(EngineError::UnexpectedInput { detail })`다(FX-ENG2, FR 판정 96의 D-4). 설계가 그런 줄에 뜻을 정하지 않았고 계획기가 `source-not-sampled`로 거부하므로(`hbs_plan.md` 4.4.1절) 계획기를 거친 계획은 여기 닿지 않는다. 엔진은 그런 줄을 돌리는 길이 없고, 실행 중의 엔진 오류로 끝나지 않도록 짓기에서 거부한다.
- 이 점검으로 가드와 판정 규칙의 찾기는 실패하지 않는다. 계획이 틀렸거나 계획기를 돌아 지은 계획이어도, 장비 호출의 점검은 계획이 아니라 선언에서 온다(6절). 안전 동작, 확인 읽기, 폴 주기도 선언과 다른 계획으로는 바꿀 수 없다.
- 가드는 선언이 기술하지 않는 호출을 지나보내지 않는다(계획 2.3절). 선언에 없는 인자를 단 호출과 필수 인자가 빠진 호출은 장비 쪽의 판단에 맡기지 않고 엔진이 생기기 전에 거부한다(5번). 계획기는 같은 것을 `arg-unknown`과 `arg-missing`으로 거부하므로, 이 점검에 걸리는 계획은 계획을 지은 선언과 엔진에 준 선언이 다른 것뿐이다.
- `new`는 인자의 값을 보지 않는다. 한계가 붙은 인자의 값은 호출마다 가드가 본다(6.1절). 1단계 `supply@1`의 인자는 모두 한계가 붙어 있다.
- `new`는 한계를 보지 않는다. 한계는 호출마다 가드가 본다. 그래서 계획기가 넓은 한계로 지은 계획도 좁은 프로필로 돌면 가드가 거부한다(11절의 `limit_runtime`).
- **이 판의 엔진이 돌리지 않는 선언**(꾸러미 S2-N14 수정 회차, 꾸러미 S2-C 결정 47절의 C8. 2와 3은 계약 변경 S3-CS 행 CS-a). 위의 모든 `ContextMismatch` 뒤에, 계획의 역할 차례로 아래 셋 가운데 하나가 있는 첫 역할이 `Err(EngineError::Unsupported { role, member, cause })`다. 한 역할 안에서는 1, 2, 3의 차례다.
  1. 그 역할의 파생 읽기(`Reading::derived`) 가운데 추출기가 그 선언을 읽지 못하는 것(`hbs_catalog::extract::number_source`가 `None`: 다른 추출기 낱말, `pattern`·`unit` 밖의 입력, 필드, 텍스트 필드가 없는 원천)을 관찰하는 줄이 실행이 적용하는 부분에 있다(창의 `expect`와 `never`, 창 안 `let`, `watch never`. 3.1절): `member`는 계획 차례로 첫 그런 줄의 읽기이고 `cause`는 `UnsupportedCause::DerivedReading`이다. 엔진은 그 선언으로 값을 지어내지 않는다. 선언이 그 읽기에 필드를 달면(복호기가 내지 않는 손 지은 타입) 이 갈래다. 추출기가 읽는 선언(std의 `console.number`)은 엔진이 돌린다(3.1절, FX-ENG3가 결정 47절의 C8 한계를 닫았다). 설계가 사건 읽기를 두지 않는 자리의 관찰은 그 앞의 `ContextMismatch`다(E9).
  2. 그 역할의 타입이 안전 동작의 규칙(`hbs_catalog.md` 26.1절, 관문 I3, ADR 0032 F)을 어긴다: 타입의 안전 상태(고정 안전 상태, 또는 동작을 보내는 위치 모두. 역할이 고른 위치만이 아니다) 가운데 그 동작이 안전 쪽으로 `de_energize`가 아니거나 매개변수(필수든 기본값이 있든)를 선언하는 것이 있다. 규칙은 `hbs_catalog::safe_verb_faults(&타입.safe, &타입.verbs)` 하나이고 타입 파일의 복호기가 같은 함수를 부른다(N 계획 T-7). `member`는 선언 차례로 첫 그런 안전 상태의 동작이고 `cause`는 `UnsupportedCause::SafeVerbRule`이다. 엔진은 안전 동작을 인자 없이 부르고(범위의 해제 H2, 저장하는 안전 계획 16.12절) 선언된 기본값을 채우지 않는다(꾸러미 S2-C 결정 49절의 4). 팩 자리에서 온 타입은 복호기가 이미 거부하므로 이 갈래는 손으로 지은 타입에만 선다. 2단계의 갈래 `SafeVerbParams`(필수 매개변수만, 역할의 위치만, 결정 47절의 C10)를 이것이 대신한다.
  3. 그 역할의 `start` 줄이 스트림에 인자를 준다(`PlanStart::args`가 비지 않았다. 계획기가 채운 선언된 기본값도 인자다): `member`는 계획 차례로 첫 그런 줄의 스트림이고 `cause`는 `UnsupportedCause::StartArguments`다. `Effect::Subscribe`에는 인자가 없어 엔진은 그 인자를 보낼 수 없고, 보내지 않은 채 도는 실행은 그 줄이 말한 실행이 아니다(묶음 B 동결의 이름 붙인 한계 7, 꾸러미 S2-C 결정 57절의 3, 16.26절의 3). 인자 없는 `start`는 그대로 돈다.

  세 경우 모두 선언과 계획은 맞으므로 `ContextMismatch`(`hbs_cli.md` 8.4절의 "내부 결함")가 아니다. 1과 3은 단계 골격이 아니라 이 판의 엔진에 적힌 한계이고, 2는 타입이 어긴 안전 규칙이다. 사용자 글은 `hbs_cli.md` 8.4절의 `쓸 수 없음(<역할>.<멤버>: <까닭>)`이다. `roles_to_open`도 같은 답을 준다(16.9절): 호스트는 아무것도 열기 전에 그 오류로 멈춘다.

### 3.1 적용되는 부분과 파생 읽기 (FX-ENG3, FR 판정 96의 판단 2·3, FR-ALL-06, FR-ALL-07)

**맞춤의 범위(판단 2, FR-ALL-06).** `new`와 `roles_to_open`의 줄 점검은 실행이 적용하는 부분만 본다(`src/fit.rs`의 `applied`).

- 적용하는 부분은 파일 범위마다, 선택이 고른 테스트 가운데 건너뛰지 않는 것(`duts`, `needs`. 건너뛴 테스트에는 노드가 없다)과, 그런 테스트가 있는 파일의 `setup`과 `teardown`이다. 16.9절의 "실행이 돌리지 않는 부분"이 아닌 것이다.
- 그 부분의 줄에만 3절의 4·5번, 이 판이 모르는 꼴(`UnexpectedInput`), E9의 자리, D-4의 원천, 코드 명령의 선언, 계획이 묶지 않은 역할, `[identify]`의 묶음, 위의 "이 판의 엔진이 돌리지 않는 선언"의 1과 3이 선다.
- 선택이 남긴 테스트의 무엇도 고른 테스트의 시작을 막지 않는다. 그 테스트는 기록에 `not_run`이나 미평가로도 나타나지 않는다. 고르지 않은 것이기 때문이다.
- 계획의 역할은 모두 1~3번으로 맞춘다(`uses` 줄이 묶은 역할이고, 선언과 계획이 같은지의 점검이다). 안전 동작의 규칙(위의 2)도 계획의 모든 역할에 선다: 줄이 아니라 역할 타입의 안전 규칙이다(`tests/stage_two/guard.rs`의 `a_type_with_a_destructive_safe_verb_is_refused_by_engine_new`).
- 열 역할(16.9절)은 그대로다.

**파생 읽기(판단 3, FR-ALL-07).** 추출기가 읽는 선언(`hbs_catalog.md` 16.4.1절)의 파생 읽기를 관찰하는 줄(창의 `expect`와 `never`, 창 안 `let`, `watch never`)을 엔진이 돌린다. 뽑는 함수는 계획과 같은 `hbs_catalog::extract`다.

1. **구독.** 그 줄은 파생 읽기가 계산되는 원천 읽기(`from`, std에서 `uart.line`)를 구독하고 장벽을 친다. 파생 읽기는 구독하지 않는다(쌍둥이가 거부한다, `hbs_sim.md` H50). `subscribe` 줄의 읽기는 원천이다. 같은 원천을 읽는 다른 줄과 구독 하나를 함께 쓴다(B4).
2. **항목.** 원천의 항목마다 그 텍스트 필드에 줄의 `pattern`으로 `NumberPattern::extract`를 한다. 수가 나오면 그것이 파생 읽기의 항목 하나다: 값은 그 수에 줄의 `unit`을 붙인 양(바꾸지 않는다), 출처와 시각과 시계는 원천 항목의 것이다. 수가 나오지 않는 항목은 파생 읽기의 항목이 아니다(거르개에 걸리지 않은 항목처럼 표본도 증거도 아니다). 원천 항목에 그 텍스트 필드가 없으면 E4대로 오류다.
3. **판정.** 그 항목으로 16.4절의 사건 줄 규칙이 그대로 판정한다(E1~E10, 창 안 `let`). 기록의 판정 줄과 `let` 줄의 값은 단위가 붙은 양이고, `let` 줄의 `reading`은 파생 읽기(`uart.number`)다. 원문은 원천의 `event` 줄에 그대로 있다.
4. **값을 뽑지 못한 응답.** 판정 구간 안에 그 읽기에 대한 줄(`Extracted::Unread`: 패턴의 앞 글과 뒤 글이 있으나 그 사이가 수가 아님)이 왔고 줄이 창 끝에 실패로 끝나면(완전한 관측의 `expect`와 `let`), 그 판정 줄의 `value`는 구간 안의 마지막 그런 줄의 원문(글)이고 `origin`은 그 줄의 출처다. 실패의 이유가 원문과 함께 기록에 실린다. 0이나 통과로 채우지 않는다. `let`이 값을 얻지 못하면 그 이름을 읽는 뒤의 줄은 미평가다(5.5절). 판정 불가와 통과에는 이 값이 없다. 기록 형식은 바꾸지 않았다(`value`는 판정 줄의 기존 멤버다).
5. **입력.** 엔진은 `pattern`과 `unit`을 줄을 지을 때 풀고(`$dut.` 값 포함), 맞춤이 계획 때 아는 값인지 보았다(3절). 계획기는 같은 함수로 `pattern-invalid`를 낸다(`hbs_plan.md` 4.4.2절).

**시험.** `tests/stage_two/fx_eng3.rs`: `a_test_the_selection_left_out_does_not_stop_the_chosen_one`(FR-ALL-06), `a_derived_reading_is_judged_on_the_number_its_pattern_finds`, `a_line_whose_number_cannot_be_read_fails_with_its_text`, `never_on_a_derived_reading_meets_only_its_numbers`(FR-ALL-07). `tests/stage_two/streams.rs`의 파생 읽기 셋은 이 절에 맞게 바꿨다: 추출기가 읽는 선언은 맞고 돌며(`a_derived_reading_fits_and_always_on_an_event_is_refused_by_the_planner`), 필드를 단 손 지은 선언은 `Unsupported`다.

## 4. 구동

### 4.1 입력과 효과의 짝

`handle`이 돌려주는 `Ok` 목록은 언제나 `Record`가 0개 이상이고 그 뒤에 아래 다섯 가운데 정확히 하나로 끝난다. 다섯 가운데 둘을 담는 목록은 없다. 그래서 1단계에서 걸려 있는 교환은 언제나 하나다.

| 끝 효과 | 호스트가 하는 일 | 그 답인 입력 |
|---|---|---|
| `Call { call, deadline_ms }` | 그 호출을 한 번 보낸다 | `Reply { serial, .. }`(그 호출의 번호) |
| `StoreSafePlan { role, revision, entries }` | 역할 장비의 안전 계획을 저장한다 | `SafePlanResult { role, revision, .. }`(같은 역할과 판) |
| `Safe { role }` | 역할 장비의 저장된 안전 계획을 실행한다 | `SafeResult { role, .. }`(같은 역할) |
| `WaitUntil { at }` | 엔진 시계가 `at`에 닿게 한다(시뮬레이션: `sim.advance { to_ns: at }`, 계획 3.12절 규칙 5) | `TimeReached { now }`(`now ≥ at`) |
| `Finished(end)` | 실행이 끝났다. 뒤에 아무것도 없다 | 없음 |

- 실행의 첫 입력은 `Started`다. 어느 끝 효과에도 `PortLost`가 답이 될 수 있다(5.8절).
- 효과는 목록의 순서로 한다. `Record`는 그 자리에서 기록에 덧붙인다.
- 엔진은 지금과 같은 시각을 요청하지 않는다: `WaitUntil { at }`의 `at`은 언제나 엔진의 지금보다 늦다.
- **거둔 대기 (FX-BENCH, 검토의 F1).** 엔진은 걸린 대기를 효과 없이 거둔다: 사람의 정지(`SessionControl::Stop`), 일시 정지 요청(`Pause`), 재개(`Resume`), 안전화의 시작(안전 사다리, 시뮬레이터 안전화), 포트를 잃음. 거둔 대기에는 답이 없다: 그 뒤의 `TimeReached`는 `UnexpectedInput`("no wait is outstanding")이다. 그래서 호스트는 대기의 사본을 두지 않고 `Engine::waiting_until() -> Option<Nanos>`로 걸린 대기를 읽는다. 그것은 걸린 교환이 대기일 때 마지막 `WaitUntil`의 `at`이고, 아니면 `None`이다. 벤치 호스트는 이것으로 대기의 시각을 재고(그 시각이 지나면 `TimeReached`), 스트림 메시지 뒤의 이른 답(16.3절의 V5)도 이것이 `Some`일 때만 준다. 전에는 호스트가 `WaitUntil`의 사본을 들고 있어, 정지·일시 정지·재개 뒤에 그 사본의 시각이 지나거나 스트림 메시지가 오면 거둔 대기에 답해 실행이 끊겼다(`IncompleteBench`, 정리와 끝 안전화가 기록되지 않음). 시험: `tests/stage_three/fx_bench.rs`의 `a_stop_a_pause_and_a_resume_withdraw_the_wait`, `hbs_cli`의 `bench_run::interactive::fx_bench`.

### 4.2 엔진의 시계

- 엔진 시계는 입력이 준다. `Started::now`가 처음 값이고, `Reply::at.end`, `SafeResult::at.end`, `TimeReached::now`, `PortLost::now`가 그 뒤의 값이다. `SafePlanResult`는 시계를 움직이지 않는다.
- `Reply::at`과 `SafeResult::at`은 엔진 시계의 [보낸 순간, 호스트가 결과를 안 순간]이다. 기록 줄의 `t`가 이것이다(시뮬레이션에서는 점이다). 엔진은 `at.start`가 지금보다 이르거나 `at.end`가 `at.start`보다 이르면 받지 않는다.
- 엔진이 쓰는 모든 시각의 시계 이름은 `RunConfig::clock()`이다.
- 엔진이 더해서 짓는 시각(대기의 끝, 창의 끝 d + T, 표본 순간)은 `u64` ns를 넘으면 `u64::MAX`에서 멈춘다. 그 너머의 시각은 요청하지 않는다. `late`처럼 빼서 짓는 값은 0 아래로 내려가지 않는다.

### 4.3 호출 번호

- 실행의 첫 `Effect::Call`이 `CallSerial(1)`이고, 그 뒤의 `Effect::Call`마다 하나씩 는다. 동작, 사전 조건 읽기, 창의 표본, 창 밖 `expect`의 읽기, 확인 읽기가 모두 호출이다.
- 가드가 거부한 호출은 번호를 받지 않는다(`CheckedCall`이 없다). 안전 계획 저장, 안전 요청, 대기는 호출이 아니다.
- `as_text`는 `c`와 십진수다(`c1`, `c12`). 기준 대화록의 `call` 멤버가 이 글이다.

### 4.4 받지 않는 입력

- 걸려 있는 교환에 답하지 않는 입력은 `Err(UnexpectedInput { detail })`이다: `Started` 전의 다른 입력, 둘째 `Started`, 번호가 다른 `Reply`, 역할이나 판이 다른 `SafePlanResult`, 역할이 다른 `SafeResult`, `at`보다 이른 `TimeReached`, 4.2절의 시각을 어기는 입력, 5.8절이 받지 않는 `PortLost`, 걸린 `Subscribe`가 없거나 스트림이 다른 `Subscribed`, 걸린 `Mark`가 없거나 스트림이 다른 `Marked`, `Done`인데 `mark_seq`가 없거나 `Done`이 아닌데 있는 `Marked`, `Done`으로 답한 구독이 없는 스트림의 `Stream`, 엔진 시계보다 이른 `at`의 `Stream`, 그 `WaitUntil` 뒤에 `Stream`이 없었는데 `at`보다 이른 `TimeReached`(16.3절, V5).
- 3단계의 안전 순서가 17.9절의 장비별 묶음 조건을 어기면 `SafeOrderRefused(Box<PreflightRefusal>)`로 답한다. 접속점이나 장비가 빈 값이거나 역할에 라우팅이 여럿인 호스트 입력은 `UnexpectedInput`이다.
- `Started::opened`는 계획의 역할을 저마다 정확히 한 번, 호스트가 연 순서로 담는다. 1단계는 역할마다 채널이 정확히 하나다. 채널이 하나가 아닌 `device.open`의 답은 호스트가 `fault` `open_failed`(종료 2)로 받는다(`hbs_cli.md` 11.2절). 그래서 그런 역할은 엔진에 오지 않고, 역할마다 채널이 하나가 아닌 `Started`는 호스트의 결함이며 `UnexpectedInput`이다(15절의 6).
- `Finished` 뒤의 모든 입력은 `Err(AlreadyFinished)`다.
- 오류는 엔진을 바꾸지 않는다. 같은 엔진에 맞는 입력을 다시 넣을 수 있다. 호스트에게 오류는 자기 결함이다.

## 5. 실행

엔진의 줄 순서와 줄이 담는 것은 `hbs_record.md` 5절이 기준 기록으로 고정한 것과 같다. 이 절이 엔진 쪽의 규칙이다.

### 5.1 실행의 순서

1. `Started`: 계획에 테스트가 없으면 `[Finished(Completed)]`만 돌려준다. 안전 계획도 줄도 없다(호스트는 그런 계획으로 시뮬레이터나 엔진을 띄우지 않는다). 그때도 `Started`는 4.4절의 역할 규칙으로 본다.
2. 연 순서로 역할마다 `StoreSafePlan { role, revision: 1, entries }`. 항목은 채널마다 하나 {`channel`, `target`: `PlanRole::safe.verb`, `delay_ms`: 0, `grace_ms`: 0}이다(OD-9, OD-33). 답이 오면 `Record(SafePlan)`(같은 판, 같은 항목, 결과와 자세한 것). 저장이 `Done`이 아니어도 실행은 이어진다(15절의 9).
3. 파일 순서로 테스트마다 5.2절.
4. 끝 안전화(5.7절).
5. `Finished(Completed)`. 꼬리는 호스트가 쓴다.

### 5.2 테스트

- `Record(Enter)`(`PlanTest::step`, 범위 `test`, 제목, 지금). 그다음 `setup`의 노드, 본문의 노드, `teardown`의 노드를 줄 순서로 돈다. 마지막에 `Record(Leave)`(같은 단계, `flow`, 지금).
- `teardown`은 테스트에 들어간 뒤에는 언제나 돈다. 포트를 잃었을 때만 돌지 않는다(5.8절). 1단계에는 `teardown` 전체의 기한이 없다(설계 6.7절). 호출마다 자기 기한이 있다.
- 테스트는 서로 독립이다. 다음 테스트의 시각은 앞 테스트가 끝난 엔진 시계에서 이어진다.
- `flow`: 본문이 끝까지 돌면 `ran_to_end`, 실패로 멈추면 `stopped_on_fail`, 오류로 멈추면(준비 실패 포함) `stopped_on_error`, 포트를 잃으면 `port_lost`. 판정이 아니다.

노드마다:

| 노드 | 엔진이 하는 일과 줄 |
|---|---|
| `Invoke` | 가드(6절). 거부되면 `Record(Action)`(`outcome` 거부, `t` 없음). 지나면 `Call`, 답이 오면 `Record(Action)`(`t` = `at`, 결과, 가드의 `below_min`, 결과가 `done`이 아니면 자세한 것). 창이 있고 동작이 `done`이면 창을 연다(5.3절). 창이 있는데 동작이 `done`이 아니면 그 판정 줄은 돌지 않은 판정 줄이다(5.5절) |
| `Check` | 읽기 하나(`cause` `line`, 단계는 그 노드의 것), `Record(Read)`, `Record(Verdict)`(5.4절) |
| `Wait { duration }` | 지금 + `duration`이 지금보다 늦으면 `WaitUntil`. 닿으면 `Record(Wait)`(`t` = [시작, 닿은 순간], `late` = 닿은 순간 − (시작 + `duration`)). `duration`이 0이면 기다리지 않고 `t` = [지금, 지금], `late` 0 |

- 동작 줄의 `args`는 계획의 `Invoke::args` 그대로다(쓴 그대로의 값). 사전 조건 읽기의 줄은 동작 줄 바로 앞에 오고 단계는 동작의 것이다.
- 동작의 답 `Done { values }`에 값이 있어도 동작 줄에 쓰지 않는다. 동작 줄에는 값의 자리가 없다(`hbs_record.md` 4.2절).
- 읽기 줄의 `values`는 `done`일 때 답의 값을 답의 순서로 담는다(`Observed`의 `t`와 `clock`은 그대로). `done`이 아니면 `values`가 비고 결과의 자세한 것을 담는다.

### 5.3 창 (OD-12)

동작 노드 아래 창 하나(`PlanWindow`). 계획 2.3절의 규칙을 구간으로 적는다.

- 판정 구간은 [s, d + T]다. s는 동작의 보낸 순간(`at.start`), d는 답을 안 순간(`at.end`), T는 창의 `length`다.
- 판정 줄마다 표본 순간은 d, d + p, d + 2p, …(d + T보다 이른 것)와 d + T다. p는 그 줄 관측의 `poll_period`다. 이것은 시뮬레이션의 가상 시계의 시간표다. 벤치와 연습에서는 다음 표본을 앞당겨 묻는다(5.3.2절). 엔진은 아직 판정되지 않은 줄들의 표본 순간을 합쳐 시간 순서로 찾아간다. 순간마다, 지금이 그 순간보다 이르면 `WaitUntil`로 닿고, 그 순간을 가진 미판정 줄을 줄 순서로 하나씩 읽는다(`cause` `window`, 단계는 그 판정 줄의 것). 지난 순간도 건너뛰지 않고 늦게 찾아간다.
- 표본마다 구간은 [물은 순간, 답한 순간] = 그 읽기의 `at`이다.
- 표본이 통과의 근거가 되는 것은 그 구간이 [s, d + T] 안에 있을 때뿐이다.
- 덮임이 온전한 것은 첫 표본을 s + p보다 늦지 않게 물었고, 뒤의 표본마다 앞 표본에서 p보다 늦지 않게 물었고, d + T나 그 뒤에 물은 표본이 있을 때다(시각이 창 끝을 지났다: 폴링 줄의 워터마크). 거리는 d + T까지만 잰다: d + T 뒤에 물은 표본은 앞 표본에서 d + T까지의 거리를 준다. `gap`은 이 거리들(s에서 첫 표본까지 포함) 가운데 가장 긴 것이다. 줄은 d + T나 그 뒤에 물은 첫 표본으로 끝난다. 시뮬레이션에서는 그 표본을 정확히 d + T에 묻는다(5.3.1절, FX-ENG2가 바꿨다. 전에는 물은 순간이 정확히 d + T인 표본을 요구했다).
- 표본 하나는 이 차례로 본다. 창 밖 `expect`의 읽기도 같은 차례다(그 줄의 꼴은 5.4절).
  1. 읽기가 `done`으로 끝나지 않았거나 관측 필드가 없으면 그 줄은 오류다.
  2. 출처가 알 수 없음이나 지령(미확인)인 표본(`Origin::is_weak`)은 참도 거짓도 아니다. 그 표본은 센다. `always`와 `never`는 그 자리에서 판정 불가(약한 근거)다. `expect`(`for D`도)와 `wait until`은 끝나지 않는다: 다음 표본을 읽는다(FX-ENG2, 판단 D-3, 5.3.1절).
  3. 값을 판정 값과 견줄 수 없으면 그 줄은 오류다. 그 표본은 세지 않는다.
  4. 그다음에 아래의 모드대로 견준다.
- `expect`: 맞고 안에 있는 첫 표본에서 통과. 맞는 표본이 창 끝에 걸치면(물은 순간 ≤ d + T < 답한 순간) 판정 불가(가장자리에 걸침). 창 끝까지 판정되지 않았으면 이 차례로 본다: 덮임이 온전하지 않으면 판정 불가(관측 공백), 창 안에 든 표본이 없으면 판정 불가(표본 없음), 창 안의 약한 표본이 있었으면 판정 불가(약한 근거, 그 출처), 그 밖은 실패.
- `always`: 창 안의 표본이 맞지 않으면 그 자리에서 실패. 어긴 표본이 창 끝에 걸치면 그 자리에서 판정 불가(가장자리에 걸침). 맞는 표본이 창 안에 들지 않으면(끝에 걸치거나 끝 뒤에 물었다) 그 표본은 통과의 근거도 반대의 근거도 아니다. 창 끝에서는 이 차례로 본다: 덮임이 온전하지 않으면 판정 불가(관측 공백), 창 안에 든 표본이 하나 이하면 판정 불가(표본 부족), 둘 이상이면 통과. 통과의 근거는 창 안에 든 표본뿐이다(5.4절의 표). FX-ENG2가 "맞는 표본이 창 끝에 걸쳤으면 판정 불가(가장자리에 걸침)"를 지웠다(15절의 20): 벤치와 연습에서는 d + T의 표본이 언제나 끝에 걸치거나 끝 뒤에 있어 어느 `always`도 통과할 수 없었다.
- 판정 줄의 `verdict` 줄은 그것을 정한 표본의 읽기 줄 바로 뒤, 같은 순간의 다음 읽기 앞에 온다.
- 창은 그 줄이 모두 판정되면 끝난다. 쌍둥이에서는 모든 구간이 점이고 s = d이므로 이 규칙이 계획 1.3절의 시간표를 준다.
- 오류인 줄의 꼴은 5.4절의 표다. 그 뒤는 5.5절의 문맥이 정한다.
- 비교: 양은 `Quantity::compare`로(단위를 바꿔서), 정수와 주소는 수로 견준다. 셋 다 차례와 같음이 있고 `InRange`를 받는다. 낱말과 참거짓은 같음과 다름(`==`, `!=`)만 받는다. 글은 글을 담고(`contains`) 와일드카드에 맞는다(`matches`). 바이트는 바이트를 담는다(`contains`: 그 바이트가 그 차례로 이어서 든다. 빈 바이트는 언제나 든다). 그 밖(종류가 다른 두 값, 차원이 다른 양, 낱말·참거짓·바이트의 차례와 범위)은 견줄 수 없음이다. `InRange`는 양 끝을 포함한다. 엔진은 낱말에서 뜻을 읽지 않는다(OD-44). 창 밖 `expect`(5.4절)와 끝의 확인 읽기(5.7절)도 같은 비교를 쓴다. 바이트의 `contains`와 주소의 차례·범위는 FX-ENG2가 더했다(판단 D-5): 계획이 받는 비교는 엔진이 판정한다(바이트의 차례·범위는 계획이 `order-on-word`로 거부한다, `hbs_plan.md` 4.12절).

#### 5.3.1 벤치와 연습의 시각, 약한 표본 (FX-ENG2, FR 판정 96의 D-2, D-3)

벤치와 연습의 시각은 점이 아니다. 호스트는 `WaitUntil { at }`의 시각이 지난 뒤 자기 시계의 지금으로 `TimeReached`를 주고(그래서 표본은 그 순간보다 늦게 묻는다), 읽기는 시간이 걸린다. 판정 규칙은 설계 6.5~6.7절의 문장대로이고, 시뮬레이션의 점 시각은 그 특수한 경우다.

- **통과는 창 안의 근거로만.** 표본이 근거가 되는 것은 그 구간이 판정 구간 안에 통째로 들 때다. d + T의 표본은 벤치에서 언제나 d + T나 그 뒤에 묻는다: 창 끝을 지났다는 증거(덮임)이고 판정의 근거가 아니다. 걸치는 표본(물은 순간 ≤ d + T < 답한 순간)이 판정을 정하는 값이면(`expect`의 맞음, `always`의 어김) 지금처럼 판정 불가(가장자리에 걸침)다.
- **부재 통과.** `always`, `never`, `for D`의 통과와 `expect`의 실패는 덮임이 온전할 때만이다: 시각이 창 끝을 지났고(d + T나 그 뒤에 물은 표본) 표본 간격이 선언한 주기 안이다(위의 덮임). 벤치의 호스트가 표본 순간보다 늦게 답한 만큼 간격이 늘어나고, 간격이 주기를 넘으면 판정 불가(관측 공백)다. 엔진은 다음 표본을 앞당겨 물어 정해진 여유 안의 늦음을 흡수한다(5.3.2절). 여유를 넘는 늦음은 공백이다. FX-BENCH 전에는 앞당김이 없어서, 호스트가 대기에 조금이라도 늦게 답하면 첫 간격부터 주기를 넘었다(FX-ENG2 보고의 계약의 문제).
- **`wait until`의 시간 초과는 실패다**(설계 6.6절). 덮임이 온전하지 않아도, 약한 표본이 있었어도 실패다: 조건이 참인 표본을 그 시간 안에 보지 못했다. 실패는 문맥대로 멈춘다(본문이면 남은 판정 줄은 미평가(앞의 실패)). 전에는 덮임이 온전하지 않으면 판정 불가였고, 판정 불가는 멈추지 않아 다음 줄이 조건이 선 것처럼 돌았다.
- **약한 표본**(판단 D-3). 약한 출처, 그 필드가 선언한 "모름" 낱말(L5), 약한 근거의 `let`에서 온 값(X3)의 표본은 참도 거짓도 아니다. 창 안 `expect`(`for D`도)와 `wait until`을 끝내지 않고 다음 표본을 읽는다. 창 안 `expect`는 구간 안에서 한 번이라도 참이면 통과다. 끝까지 참인 표본이 없고 창 안의 약한 표본이 있으면 판정 불가(약한 근거)이고 `origin`은 그 출처다. `for D`의 줄은 약한 표본에서 끊긴다. `always`, `never`, 감시는 지금처럼 그 자리에서 판정 불가다. 사건 줄의 `expect`도 같다(FX-ENG4, 16.4절의 E8).
- **줄이 모두 결정되면 창이 끝난다.** 엔진은 그 순간 다음 노드로 간다(5.3절). 벤치에서 사건 하나가 줄을 정해도, 걸린 대기는 호스트가 답할 때까지 걸려 있다: 호스트가 스트림 메시지 뒤에 일찍 `TimeReached`를 주면(V5, 16.3절) 엔진은 그 순간까지 판정하고 다음으로 간다. 아직 기다릴 것이 있으면 새 `WaitUntil`을 낸다. 벤치 호스트는 대기 중에 받은 스트림 메시지를 넘긴 뒤 곧 `TimeReached { now }`를 준다(FX-BENCH, `hbs_cli.md`의 「벤치 호스트의 대기와 스트림 메시지」). 전에는 대기를 끝까지 갔다.
- 시험: `tests/stage_two/fx_eng2.rs`(재생하는 호스트: 시간이 걸리는 읽기, 늦게 답한 대기, 응답과 경주한 사건, 약한 표본)와 `tests/stage_three/fx_eng2.rs`(연습 세션의 엔진 시계와 무장). 점 시각의 기준(`tests/windows`, `tests/stage_two`의 기준 기록)은 그대로다. 바꾼 기대는 `tests/windows`의 `weak_origin_is_inconclusive`와 `a_meeting_always_sample_across_the_end_is_no_evidence`, `tests/context`의 약한 표본 사례다.

#### 5.3.2 폴링 표본의 앞당김 (FX-BENCH, FR 판정 96의 FX-ENG2 요청 5)

벤치와 연습의 호스트는 대기의 시각이 지난 뒤에야 `TimeReached`를 준다(5.3.1절). 엔진은 그 늦음을 정해진 여유 안에서 흡수하도록 다음 표본을 앞당겨 묻는다. 간격 규칙은 엄격한 그대로다.

앞당김은 주기의 1/4이다(코드 상수 `judge::POLL_LEAD_DIVISOR = 4`, 크레이트 안의 것이고 공개 표면이 아니다).

- **자리.** 가상 시계가 아닌 실행(무장하는 실행: 벤치와 연습)에서, 폴링하는 판정 줄(창의 줄, 감시, `wait until`, 창 안의 `let`)의 다음 표본 순간은 앞 표본의 순간 + (p − p / `POLL_LEAD_DIVISOR`)이고, 늦어도 d + T(줄의 끝)다. 첫 표본의 순간(d, 지연 창의 d + D, 감시를 무장한 순간, `wait until`의 시작)은 그대로다. 순간은 첫 순간에서 시작하는 한 격자에 있고, 표본을 물은 순간(호스트의 늦음)에 따라 움직이지 않는다. 지난 순간은 5.3절대로 건너뛰지 않고 늦게 찾아간다.
- **여유.** 두 표본을 물은 거리는 (p − p / `POLL_LEAD_DIVISOR`) + (이 표본이 제 순간보다 늦게 물린 만큼) − (앞 표본이 제 순간보다 늦게 물린 만큼)이다. 첫 표본은 d에 곧바로 묻는다. 그래서 호스트가 대기마다 p / `POLL_LEAD_DIVISOR`까지 늦게 답해도 거리는 p를 넘지 않는다. 첫 대기에 그보다 늦거나, 늦음이 앞 대기보다 그보다 더 늘면 거리가 p를 넘어 판정 불가(관측 공백)다. 허용 폭은 없다: 덮임의 규칙(5.3절)은 바뀌지 않는다.
- **같은 순간의 읽기(5.5절).** 한 창에서 주기와 첫 순간이 같은 줄들은 모든 순간을 함께 갖는다. 그래서 창 안의 실패는 시간표에서처럼 그 표본 순간의 남은 읽기를 마친 뒤 멈추고, 그 읽기가 다른 줄을 판정할 수 있다(FX-BENCH 수정 회차, 검토의 F4. 첫 회차는 다음 순간을 물은 순간에서 잡아 줄마다 순간이 갈라졌다).
- **시뮬레이션.** 가상 시계에서는 호스트가 시각에 정확히 닿는다(`sim.advance { to_ns: at }`). 늦음이 없으므로 앞당기지 않고 5.3절의 시간표 그대로 묻는다. 점 시각의 기준 기록은 바이트 그대로다.
- **최소 읽기 간격.** 타입 파일은 읽기의 주기(`poll_period`)만 선언하고, 최소 읽기 간격을 선언하는 키는 타입 파일에도 기술 파일에도 없다. 기술 파일의 `command_interval`은 한 연결의 명령 사이 간격이고 드라이버가 스스로 지킨다(`hbs_bench.md`의 기술 파일). 엔진에 오지 않고, 한 줄의 표본 간격이 아니다. 그래서 앞당김은 비율만 쓴다.
- 앞당긴 만큼 벤치의 표본이 는다(주기 p의 줄은 늦음이 없으면 0.75p마다 묻는다).
- 시험: `tests/stage_three/fx_bench.rs`(연습 세션이 재생하는 호스트다: 여유 안의 늦음에서 `always` 통과, 여유를 넘는 늦음에서 관측 공백과 그 간격, 늦음이 없을 때의 간격, 한 창의 두 줄이 실패의 순간에 함께 읽힘). 바꾼 기대는 `tests/stage_three/fx_eng2.rs`의 `a_rehearsal_window_passes_an_always_and_fails_an_expect`(표본 수)다.

### 5.4 판정 줄이 적는 것

`hbs_record.md` 5.2절의 표가 기준이다. 이 문서가 더한 행은 창 안의 오류다.

| 줄과 결과 | `window` | `evidence` | `value`, `origin` | `samples`, `gap` |
|---|---|---|---|---|
| 창 안 `expect`, 통과 | 창 | 맞은 표본의 구간 | 그 표본의 것 | 그때까지의 표본 수, 간격 |
| 창 안 `expect`, 실패 | 창 | 첫 표본의 시작부터 마지막 표본의 끝 | 마지막 표본의 것 | 전부, 간격 |
| `always`, 통과 | 창 | 창 안에 든 첫 표본의 시작부터 마지막 표본의 끝 | 창 안에 든 마지막 표본의 값, 그 표본들 가운데 가장 낮은 출처(`Origin::rank`) | 창 안에 든 표본의 수, 간격. 창 끝에 걸치거나 끝 뒤에 물은 표본은 근거가 아니다(FX-ENG2, 5.3.1절. 시뮬레이션에서는 모든 표본이 창 안이다) |
| `always`, 실패 | 창 | 어긴 표본의 구간 | 그 표본의 것 | 그때까지의 표본 수, 간격 |
| 창 안, 판정 불가 | 창 | 받은 표본의 범위, 없으면 없다 | 값 없음. 약한 근거면 `origin` | 받은 수, 표본이 있으면 간격 |
| 창 안, 오류(표본 읽기가 `done`이 아님 등) | 창 | 앞서 받은 표본의 범위, 없으면 없다 | 없음 | 앞서 받은 수, 표본이 있으면 간격 |
| 창 밖 `expect`, 통과·실패 | 없음 | 읽기의 구간 | 읽기의 것 | 1, 간격 없음 |
| 창 밖 `expect`, 판정 불가(약한 근거) | 없음 | 읽기의 구간 | 값 없음, `origin` | 1, 간격 없음 |
| 창 밖 `expect`, 오류(읽기가 `done`이 아님 등) | 없음 | 없음 | 없음 | 0, 없음 |
| 미평가 | 없음 | 없음 | 없음 | 0, 없음 |

- `clock`은 `window`나 `evidence`가 있을 때만 있다. 1단계 엔진의 근거 구간은 엔진 시계의 교환 구간이므로 이른 쪽 경계가 늘 있다.
- 표본 하나로 판정된 창의 줄의 `gap`은 s에서 그 표본을 물은 순간까지의 거리다(5.3절의 `gap`). 쌍둥이처럼 s = d이고 첫 표본을 d에 물으면 0이고, 답이 늦은 동작의 창에서 첫 표본으로 판정된 줄은 그 거리다. 창 밖 `expect`에는 `gap`이 없다.

### 5.5 문맥 (설계 6.6절, OD-35)

판정 줄은 `Check` 노드와 창의 `Observer`다. "돌지 않은 판정 줄"은 아직 판정되지 않은 창의 줄과 그 뒤 노드의 판정 줄(돌지 않는 동작의 창 줄 포함)이다. 돌지 않은 판정 줄은 줄 순서로 미평가 줄을 받고, 읽기도 동작도 없다. `lines_of`는 시작하지 않은 반복의 안을 회차 없이 한 번 걸으며 step과 그룹 호출의 원래 계획 경로를 보존한다. 준비 줄이 정상 응답으로 실패해 아직 열지 않은 범위의 검사를 남길 때 소속은 가장 가까운 열린 상위 범위이고, `unrun`에는 검사와 실행을 막은 줄의 위치를 각각 적는다. 그 범위의 enter/leave는 내지 않는다(판정 39). 준비 중 제어 EOF와 PortLost는 중단 사건과 leave를 쓰고 곧장 안전화하며, 파일 준비가 막은 테스트는 FileSetupFailed로 남긴다(판정 41). 본문 실패나 watch 위반 뒤의 미평가는 기존 `step` 하나에 전체 계획 경로를 쓴다(판정 42).

| 문맥 | 무엇이 멈추게 하나 | 멈춘 뒤 |
|---|---|---|
| 본문 | 실패 판정(`on fail stop`). 판정 불가는 멈추지 않는다 | 창 안의 실패는 그 표본 순간의 남은 읽기를 마친 뒤 멈춘다. 그 사이 같은 순간의 읽기가 오류 판정을 내면 그 자리에서 멈추고, 이유는 먼저 온 실패를 따른다. 창 밖 `expect`의 실패는 그 자리에서 멈춘다. 돌지 않은 본문 판정 줄은 미평가(앞의 실패). `flow` `stopped_on_fail`. `teardown`으로 |
| 본문 | `done`으로 끝나지 않은 동작이나 읽기, 가드의 거부, 오류 판정 | 그 자리에서 멈춘다. 돌지 않은 본문 판정 줄은 미평가(앞의 오류). `flow` `stopped_on_error`. `teardown`으로 |
| `setup` | 위의 모든 것과 통과가 아닌 판정(실패, 판정 불가, 오류) | 창 안의 실패와 판정 불가는 그 표본 순간의 읽기를 마친 뒤 멈춘다. 창 밖 `expect`의 통과가 아닌 판정과 그 밖의 것(오류 판정, `done`이 아닌 동작이나 읽기, 거부)은 그 자리에서 멈춘다. 돌지 않은 `setup`의 판정 줄과 본문의 모든 판정 줄은 미평가(앞의 오류). 본문은 돌지 않는다(준비 실패). `flow` `stopped_on_error`. `teardown`으로 |
| `teardown` | 멈추지 않는다 | 잘못된 것은 정리 실패일 뿐이다. 남은 노드가 모두 돌고 열린 창은 끝까지 간다. 창 안의 오류 판정도 그 줄만의 것이고 창의 다른 줄은 이어서 판정된다. 동작이 `done`으로 끝나지 않으면(가드의 거부 포함) 그 동작의 창은 열리지 않는다: 그 창의 판정 줄은 줄 순서로 미평가를 받고 이유는 앞의 오류(`earlier_error`)다. 그다음 노드로 간다. 판정을 다시 쓰지 않는다 |

- 범위 끝의 암묵적 해제 도중 제어가 끊기면 ControlLost의 `engine_release`에 그 범위(test 또는 file)를 쓰고 해제의 원래 step을 보존한다. 남은 해제와 끝 안전화를 계속한다(판정 40).
- 본문을 먼저 멈추게 한 것이 `flow`와 미평가의 이유를 정한다.
- 사람의 정지(FX-STOP)가 준비나 본문을 끊으면 돌지 않은 판정 줄은 미평가(정지, `stopped`)다. 앞선 실패나 오류가 이미 멈추게 하고 있었으면(그 순간의 읽기를 기다리는 실패, 스트림 메시지가 낸 오류) 그 이유가 정한다. 정지는 실패한 줄이 아니므로 그 줄에는 막은 줄(`unrun`)이 없다(FX-ENG2, 판단 D-1, `hbs_record.md`의 FX-ENG2 절).
- `setup`과 `teardown`의 판정 줄은 테스트의 검사가 아니다. 엔진은 줄을 쓸 뿐이고, 판정은 fold가 단계 경로로 접는다(`hbs_record.md` 6.3절).

### 5.6 가드가 거부한 동작의 줄

- `outcome`은 `ActionOutcome::Refused(error)`, `t`와 `clock`은 없다. `detail`은 `None`이다(`effect_refused`의 줄 `detail`은 부호기가 `EffectRefused::effect`에서 쓴다, `hbs_record.md` 4.6절). `below_min`은 비어 있다: 거부된 값은 허용된 값이 아니다.
- 거부는 그 문맥에서 `done`으로 끝나지 않은 동작과 같다(5.5절).

### 5.7 끝 안전화 (OD-9)

- 순서: 연 역할 가운데 `energize` 호출을 낸(확인된 호출을 돌려준) 역할을 그 첫 `energize` 호출의 역순으로, 그다음 나머지를 연 순서로(설계 7장: 전원을 넣은 역순).
- 역할마다 `Safe { role }`. 답이 오면 `Record(Safe)`(`t` = `at`, 결과, 채널마다 어댑터가 말한 것, 결과가 `done`이 아니면 자세한 것. 답에 채널이 없으면 빈 목록). 그다음 안전 요청의 결과와 상관없이 확인 읽기 하나(`PlanRole::safe.confirm`의 읽기, `cause` `safe_confirm`, 단계 없음), `Record(Read)`, 채널마다 `Record(EndState)`.
- 끝 상태는 어댑터의 말이 아니라 읽기에서 나온다(HB-17, I15):

| 확인 읽기 | 그 채널의 `commanded`가 참이고 안전 요청이 `done` | `commanded`가 거짓이나 없음, 또는 안전 요청이 `done`이 아님 |
|---|---|---|
| `done`, 선언한 출처, 조건이 맞음 | 확인됨(`confirmed`) | 확인됨 |
| `done`, 선언한 출처, 조건이 틀림 | 실패(`failed`) | 실패 |
| 쓸 수 없음(`done`이 아님, 선언한 출처가 아님, 필드 없음, 견줄 수 없는 값) | 지령됨(확인 불가)(`commanded`) | 알 수 없음(`unknown`) |

- 모든 역할을 마치면 `Finished(Completed)`.

### 5.8 포트를 잃음 (OD-31)

`Input::PortLost { detail, now, outstanding }`는 걸려 있던 교환의 답 자리에 온다. 엔진은 아래를 줄 순서로 돌려주고 끝난다.

1. 걸려 있던 교환의 줄:

| 걸려 있던 것 | `Written(ReplyLost)` | `Written(Deadline)` | `NotWritten` | `None` |
|---|---|---|---|---|
| `Call`(동작, 읽기) | `unknown`, `t` = [보낸 순간, `now`], 자세한 것 `{kind: reply_lost}` | `unknown`, `t` 같음, `{kind: deadline}` | `not_sent`, `t` 없음, 자세한 것은 `PortLost::detail` | 받지 않는다 |
| `StoreSafePlan` | `safe_plan` 줄 `unknown`, `{kind: reply_lost}` | `unknown`, `{kind: deadline}` | `not_sent`, `PortLost::detail` | 받지 않는다 |
| `Safe` | `safe` 줄 `unknown`, `t` = [보낸 순간, `now`], 채널 `[]`, `{kind: reply_lost}` | `unknown`, `{kind: deadline}` | `not_sent`, `t` 없음, 채널 `[]`, `PortLost::detail` | 받지 않는다 |
| `WaitUntil` | 줄이 없다 | 줄이 없다 | 줄이 없다 | 줄이 없다 |

   - 보낸 순간은 그 효과를 낸 때의 엔진 시계다. `Written`의 다른 원인(`AdapterSaidUnknown`, `Io`, `NotUnderstood`)은 받지 않는다(`UnexpectedInput`). 자세한 것의 `kind`는 `UnknownCause::as_str`이다.
   - 대기 중에 잃으면 대기 줄을 쓰지 않는다: 닿았다는 것을 모른다.
2. `Record(Fault)`: 종류 `port_lost`, 자세한 것 `PortLost::detail`, `at` = `now`, 시계. `PortLost::detail`은 호스트가 아는 실제 끝 이유이고 그 낱말은 `hbs_record.md` 5.4절의 목록 하나다. 엔진은 그것을 읽지 않고 그대로 옮긴다(쓰지 못한 요청의 줄에도).
3. 진행 중인 테스트가 있으면 `Record(Leave)`(`flow` `port_lost`, `now`). 그 테스트의 남은 노드, `teardown`, 미평가 줄은 쓰지 않는다: 흐름 낱말이 나머지를 "돌지 않음"으로 말한다. FX-PORT부터는 미평가 줄을 쓴다: 잃었을 때 걷던 준비·본문의 돌지 않는 판정 줄이 `leave` 앞에 `not_evaluated(port_lost)`다(17.12.4절). 남은 노드와 `teardown`은 그대로 돌지 않는다.
4. 연 역할의 채널 가운데 아직 끝 상태 줄이 없는 것마다, 연 순서로 `Record(EndState)`. 끝 상태표(5.7절)가 먼저다.
   - 끝 안전화의 확인 읽기가 걸려 있었으면 그 역할의 채널은 표대로다. 잃은 확인 읽기는 쓸 수 없음이므로, 그 역할의 안전 요청이 `done`이었고 그 채널의 `commanded`가 참이면 지령됨(확인 불가)(`commanded`), 아니면 알 수 없음(`unknown`)이다.
   - 그 밖의 채널은 알 수 없음이다: 테스트 중이나 안전 계획 저장 중에 잃은 실행의 모든 채널, 안전 요청이 걸려 있던 역할의 채널, 아직 안전화를 보내지 못한 역할의 채널.
   - 안전 요청은 보내지 않는다.
5. `Finished(PortLost)`.

- 기준: `sim_lost.run.jsonl`(창의 첫 표본에서 잃음), `variants.lines`의 쓰지 못한 동작과 확인 읽기, 기한이 지난 동작, `done`이 아닌 안전 계획과 안전. FX-PORT부터 엔진이 쓰는 줄의 기준은 끊긴 줄을 더한 판 3의 `fixtures/s7/ports/sim_lost.run.jsonl`이다(17.12.4절).

## 6. 가드

가드는 엔진이 내는 모든 호출을 지난다. 점검은 선언에서 온다: 역할의 타입은 레지스트리에서, 역할의 한계는 DUT 프로필(`DutProfile::limit`)에서. 계획 노드의 값은 점검할 대상일 뿐 점검의 근거가 아니다. 거부된 호출에는 `CheckedCall`도 `Effect::Call`도 번호도 없다.

### 6.1 동작 호출의 점검 (순서대로, 첫 거부가 답이다)

1. 효과 등급: 타입이 그 동작에 선언한 등급이 시뮬레이션 대상에서 허용되는가. `observe`, `setpoint`, `stimulate`, `energize`, `de_energize`는 허용, `destructive`와 `unguarded`는 `effect_refused`(그 전제 조건이 1단계 부분집합 밖이다. 1단계에는 보드 신원 확인이 없다).
2. 묶음: 한계가 붙은 매개변수(인자 줄 순서)와 그 동작의 `requires_fresh` 읽기마다 한계가 붙은 필드(선언 순서)의 한계 종류에 역할의 묶음이 있는가. 없는 것을 모두 모아 `limit_unbound`(`UnboundNote { limit_kind, from }`, `from`은 `arg:<이름>`이나 `<역할>.<읽기>.<필드>`). 기본값은 없다(ADR 0021).
3. 인자: 한계가 붙은 인자마다 값을 묶음(`LimitBinding`)에 대고, 값마다 아래 표의 첫 규칙이 답이다. 거부할 값을 인자 줄 순서로 모두 모아 `limit_refused`. 항목(`hbs_record::LimitRefusal`)은 값이 실제로 어긴 규칙을 가른다(`hbs_record.md` 4.1절). `from`은 `arg:<이름>`, `got`은 계획이 가진 값 그대로다(단위를 바꾸지 않는다).

   | 값 | 항목 |
   |---|---|
   | 묶음의 최대나 최소와 견줄 수 없다: 양이 아니거나 `Quantity::compare`가 오류다(다른 차원 등) | `Incomparable { limit_kind, got, from }` |
   | 수가 0보다 작고, DUT 한계(`LimitBinding`)가 `min`을 0보다 작게 쓰지 않았다 | `Negative { limit_kind, got, from }`. 한계가 `min`을 0보다 작게 쓰면(게이지압의 -2 kPa) 음의 값도 다른 값처럼 아래 행으로 본다: 최대 초과는 거부, 최소 아래는 적고 보낸다(FX-ENG2, 판단 D-25. 계획의 `limit-negative`와 같은 규칙, `hbs_plan.md` 4.12절). 정격은 이것을 바꾸지 않는다 |
   | 최대를 넘는다 | `AboveMax(LimitNote { limit: <묶음의 origin>, limit_kind, bound: <최대>, got, from })` |
   | 최소 아래다 | 거부하지 않는다. `below_min`에 `LimitNote { limit: <min_origin>, limit_kind, bound: <최소>, got, from }`. 묶음에 `min`과 `min_origin`이 둘 다 있을 때만 적는다. `DutProfile::limit`이 주는 묶음은 둘이 함께 있거나 함께 없다(`hbs_bench.md` 3절). 손으로 지어 `min`만 가진 묶음(`LimitBinding`)에는 노트가 없다 |

   - 음의 값과 견줄 수 없는 값의 항목은 어기지 않은 한계의 이름과 최대를 들지 않는다. 정적 쪽의 `limit-exceeded`와 `limit-negative`(`hbs_plan.md` 6절)와 같은 구분이다.
   - 같은 차원의 다른 단위(`V` 인자에 `12000 mV`)는 견줄 수 있는 값이다. `compare`가 단위를 바꿔서 견준다.
4. 사전 조건: `requires_fresh` 읽기마다 지금 읽는다(OD-29. 1단계에는 신선함의 기억이 없다: `on` 앞에서 언제나 다시 읽는다). 그 읽기도 가드를 지나는 호출이다(`Reading`, `cause` `precondition`, 단계는 동작의 것, 등급 `observe`). 읽기가 여럿이면 선언 순서로 하나씩 읽고 답마다 6.2절로 판단한다. 첫 거부가 답이고 그 뒤의 읽기는 하지 않는다. 모두 지나면 동작 호출을 낸다.

- 읽기 호출(창의 표본, 창 밖 `expect`, 확인 읽기, 사전 조건)은 등급 `observe`이고 인자와 한계가 없다. 가드는 그 읽기가 타입에 있는 레벨 읽기인지만 본다(3절이 이미 보았다).
- 1단계 가드가 하지 않는 것은 10절의 표다. 1단계 가드를 가드 전부로 여기지 않는다.

### 6.2 사전 조건 읽기의 판단

| 읽기의 결과 | 동작 |
|---|---|
| `Failed` | 거부 `precondition_unverified`, 원인 `read_failed` |
| `DeviceRejected`, `AdapterRejected` | 원인 `read_rejected` |
| 가드가 그 읽기를 거부했다(2단계만: 능력 그룹, 읽기 인자의 한계, 16.11절의 "읽기의 거부") | 원인 `read_refused`. 거부한 것은 장비나 어댑터가 아니라 가드이고 요청은 쓰이지 않았다. 무엇을 거부했는지는 그 앞의 `read` 줄(결과 `refused`)이 지닌다 |
| `NotSent` | 원인 `read_not_sent` |
| `Unknown`(원인이 무엇이든) | 원인 `read_unknown` |
| `Done`: 한계가 붙은 필드마다 선언 순서로, 첫 문제 | 필드가 없음 `field_missing`, 값이 양이 아니거나 그 차원이 필드가 선언한 차원(필드의 `unit`의 차원)이 아님 `value_unreadable`, 출처가 그 읽기가 선언한 출처가 아님 `origin_lowered` |
| `Done`, 모든 필드를 쓸 수 있음 | 필드마다 묶음에 대고 6.1절 3번의 표를 쓴다(`from`은 `<역할>.<읽기>.<필드>`, `got`은 읽은 값 그대로). 거부할 필드를 선언 순서로 모두 모아 `limit_refused`. 없으면 동작 호출을 낸다. 최소 아래인 필드는 그 동작 줄의 `below_min`에 적는다 |

- `value_unreadable`은 차원이 다를 때다. 같은 차원의 다른 단위(`V` 필드에 `12000 mV`)는 읽을 수 있는 값이다: 선언의 단위로 바꿔서 견준다(`Quantity::compare`, `hbs_schema.md` 4.4절). 기록에는 읽은 그대로(`12000 mV`) 남는다.
- `PreconditionUnverified`의 `reading`은 읽기 이름이다. 사전 조건 읽기 줄은 결과가 무엇이든 동작 줄 앞에 기록된다.
- 가드는 필드의 있음과 타입을 스스로 본다. 호스트의 점검에 기대지 않는다.
- 기준: `foreign_setpoint`(30 V와 5 A를 되읽고 두 필드를 `above_max`로 든 `limit_refused`), `no_verdict`(되읽은 5 V가 `below_min`), `variants.lines`의 `negative`와 `incomparable` 항목.

## 7. 호스트가 주는 결과의 뜻

- `CallReply`와 `ExchangeOutcome`은 호스트가 응답을 대응표(`hbs_cli.md`)로 바꾼 것이다. 엔진은 갈래를 그대로 줄의 결과로 옮긴다: `Done` → `done`, `DeviceRejected` → `device_rejected`, `AdapterRejected` → `adapter_rejected`, `Failed` → `failed`, `NotSent` → `not_sent`, `Unknown` → `unknown`. 자세한 것은 호스트가 준 그대로 줄에 쓴다(`hbs_record.md` 5.4절의 낱말).
- `Reply`는 쓴 요청에만 온다. 그래서 `Reply`로 온 `NotSent`(어댑터의 오류 `not_sent`)의 줄에는 `t`가 있다. 쓰지 못한 요청은 `PortLost`의 `NotWritten`으로 온다(15절의 10).
- 알아듣지 못한 응답은 `Unknown(NotUnderstood)`이다. 엔진은 그것을 `Failed`나 `Done`으로 읽지 않는다. 출처가 상한보다 낮은 값은 오류가 아니고 알린 그대로 오며, 그 값의 가치는 가드와 판정 규칙이 정한다(HB-25).
- 대응은 엔진이 왜 물었는지에 기대지 않는다.

## 8. 보장

1. 거부된 호출은 `Effect::Call`을 만들지 않는다. 거부된 동작의 줄에는 `t`가 없다.
2. `CheckedCall`은 가드 모듈만 짓는다. 확인된 호출 하나는 `into_parts`로 한 번만 쓰인다. `Effect`와 `Engine`은 복사되지 않는다.
3. 가드의 점검은 레지스트리와 DUT 프로필에서 온다. 계획이 그것을 끌 수 없다(3절, 6절).
4. 엔진은 결정적이다: 같은 계획, 같은 선언, 같은 설정, 같은 입력은 같은 효과를 준다. 시계를 읽지 않고, 순서가 정해지지 않은 맵에 기대지 않는다.
5. 걸려 있는 교환은 언제나 하나다(4.1절). 엔진은 지금과 같은 시각을 요청하지 않는다.
6. 모든 호출에 `RunConfig::call_deadline_ms`가 붙는다.
7. 엔진이 쓰는 모든 시각에는 시계 이름이 붙고, 그 이름은 `RunTarget::clock`이다. 장비가 알린 시각은 기록되고 판정에 쓰이지 않는다. 이름 붙은 예외가 하나 있다(계약 29d, 16.4절): 시뮬레이션 실행에서 사건 항목의 알린 이른 쪽 경계(E3)와 실행 시계의 워터마크(B16 (a)).
8. 모르는 것은 알 수 없음으로 남는다: `Unknown`은 실패로도 `done`으로도 기록되지 않는다. 판정할 근거가 없는 줄은 통과나 실패가 아니라 판정 불가나 오류다. 판정 줄이 없는 테스트에 통과를 지어 넣지 않는다.
9. 포트를 잃으면 걸려 있던 교환이 먼저 기록되고, 그다음 고장, 흐름 `port_lost`, 알 수 없음인 끝 상태가 온다(5.8절). FX-PORT부터는 고장과 흐름 사이에 그 상실이 끊은 판정 줄의 `not_evaluated(port_lost)`가 온다(17.12.4절).
10. `handle`은 어떤 입력에도 panic하지 않는다. 오류는 엔진을 바꾸지 않는다.

## 9. 호출자가 가정하면 안 되는 것

- `CheckedCall`을 두 번 보낼 수 있다. `CallParts`를 가지면 보내도 된다.
- 엔진이 시간을 잰다. 엔진은 입력이 준 시각만 안다.
- 돌 수 있는 계획이 장비를 불러도 된다는 허가다. 가드가 호출마다 선언에서 정한다.
- `Record`가 기록 줄의 전부다. 머리, `refused`, 꼬리, 호스트 자신의 고장(`launch_failed`, `handshake_failed`, `open_failed`, `sim_not_exited`)은 호스트가 쓴다.
- `done`인 동작이 통과다. `flow`가 판정이다.
- 1단계 가드가 설계 7장의 가드 전부다(10절).
- `UnexpectedInput::detail`의 글, `Debug` 출력의 모양.
- 엔진이 안전 계획을 다시 저장하거나, 걸려 있던 호출을 다시 보낸다. 재시도는 없다.

## 10. 이전 단계에서 넘긴 것

계약 32a의 세션 대상과 무장·가드·제어·기한·사다리는 17절을 따른다. 레벨 스트림 소비자, 파생 읽기, 확인 읽기 원천의 타입 키는 4단계 이후다(ADR 0032 L). 아래 표는 이전 단계의 출처를 남긴다.

| 넘긴 것 | 어디서 오나 |
|---|---|
| 벤치 대상(`RunTarget::Bench`), 무장과 토큰, 제품이 정의하지 않은 동작을 `energize` 이상으로 치기 | 3단계 안전 관문, 계약 32 |
| 장비 정격과의 비교 | 계약 29d(16.11절의 4). 정격의 자료는 계약 24 |
| 무효화 사건이 있는 신선함의 기억(`requires_fresh`) | 계약 32 |
| 디버거 영역, 이미지 구간, 보드 신원, 허용 목록 | 계약 29d(16.11절, 시뮬레이션 대상만). 자료는 계약 23, 24, 25. 벤치 대상은 계약 32 |
| 사다리, 통전 기록부, 장비 잠금, 건강 점검, 병렬 안전화, 콘솔 제어 처리기 | 계약 31, 32와 `hbs_machine_store` |
| 제어 입력(Stop, "안전 상태로"), 동시에 걸린 호출 여럿 | 계약 32, 33. `Input`과 `Effect`를 넓히고 구동 방식은 바꾸지 않는다. 스트림 사건은 계약 29d(16절) |
| 채널을 고르는 호출(역할마다 채널 여럿) | 계약 32 |
| 폴링 대신 스트림으로 하는 창 판정, `device.mark`와 워터마크 | 계약 29d(16.4절). 사건 읽기만이다. 스트림으로 하는 레벨 판정은 2단계에 없다(OD-56) |
| 단계, 그룹, 반복, `let`, `watch`, 한 동작의 창 여럿, 지연과 `full`이 있는 창의 실행 | 계약 29d(16.4~16.10절)가 계약 25의 계획 IR 위에서 |
| `teardown` 전체의 기한 | 계약 32a 17.8절. 본문 S3-N2 |
| 낱말 `unknown`을 "모름"으로 선언하는 키 | 계약 24(`ReadingField::not_known`, OD-39). 엔진의 규칙은 계약 29d(16.5절의 L5) |
| 링크가 호스트 고리를 맡는 것(`hbs_link`) | 3단계 |

1단계 가드와 나중의 가드:

| 점검(설계 7장) | 1단계 | 오는 곳 |
|---|---|---|
| 효과 등급과 대상 | 시뮬레이션 대상. `destructive`, `unguarded` 거부 | 시뮬레이션 대상의 `allow_unguarded`와 `[identify]`: 계약 29d(16.11절). 무장, 토큰, 정의되지 않은 동작: 계약 32, 3단계 관문 |
| 선언이 기술하는 호출인가(동작, 읽기, 인자 이름) | `Engine::new`가 계획 전체를 선언에 대 본다(3절) | |
| 한계가 붙은 인자와 역할의 한계 | 있다. 최대 초과, 음의 값, 견줄 수 없는 값을 거부한다 | 장비 정격: 계약 29d(16.11절) |
| `requires_fresh` | `on` 앞에서 언제나 읽는다. 신선함의 기억이 없다 | 무효화 사건: 계약 32 |
| 디버거 영역, 이미지 구간, 보드 신원, 허용 목록 | 없다(그 키는 복호에서 거부된다) | 시뮬레이션 대상: 계약 29d(16.11절). 벤치 대상: 계약 32 |
| 능력 그룹 | 없다(1단계 타입에 그룹이 없다) | 계약 29d(16.11절의 2) |
| 안전 계획, 사다리, 통전 기록부, 장비 잠금, 건강, 콘솔 제어 처리기 | 안전 계획을 저장하고 끝에서 한 번 실행한다. 사다리는 없다 | 계약 31, 32와 `hbs_machine_store` |

## 11. 프로세스 없는 사례 (계획 1.4절)

이 사례들은 엔진이 지켜야 할 동작이다. 가벼운 절차(`decisions.md` 8절)로 계약에는 그 fixture(계획, 포트 각본, 기대 사건, 기대 fold)가 없다. S1-11이 이 표와 3~7절에서 자기 시험으로 썼다(시험의 자리는 13절). 모두 `tests/` 안의 각본 포트(효과마다 각본의 답과 구간을 주고 호출 기록을 남긴다)나 훅을 단 쌍둥이 포트 위에서 돈다.

| id | 각본에 쓰는 것 | 보아야 하는 것 |
|---|---|---|
| `limit_runtime` | `limit_static`의 본문(`main.set voltage=20V limit=2A`)을 돌 수 있는 계획으로 | 가드가 `main.set`을 `limit_refused`로 거부하고 항목은 `above_max`(`rail.vbat.max`, 16 V, 20 V, `from` `arg:voltage`) 하나다. 포트의 호출 기록에 그 호출이 없다. 테스트 오류 |
| `limit_rules` (둘) | `main.on`의 사전 조건 읽기에 `voltage` = `-5 V`인 `done`. 그리고 한계 종류 `current`의 묶음이 `V`의 양인 손 지은 DUT 프로필 | `on`이 `limit_refused`로 거부되고 항목은 각각 `negative`(`voltage`, `-5 V`, `from` `main.setpoint.voltage`)와 `incomparable`(`current`, 읽은 값, `from` `main.setpoint.limit`)이다. 두 항목에 한계의 이름과 최대가 없다. `on`의 호출이 없다 |
| `unbound_runtime` | `feeds`가 없는 역할의 손 지은 DUT 프로필(`dut_no_feeds()`), `main.on` | 한계 종류를 든 `limit_unbound`. 호출이 없다(사전 조건 읽기도 없다, 6.1절) |
| `effect_refused` | `destructive` 동작이 있는 손 지은 타입(`registry_with_destructive()`의 `erase`) | `effect_refused`. 호출이 없다 |
| `args_mismatch` (둘) | `registry_std()`로 돌릴 계획을, `set`의 인자만 다른 같은 id(`supply@1`)의 손 지은 타입으로 짓는다: 선언에 없는 인자(`ramp`)가 더 있는 `set`, 필수 인자 `limit`이 없는 `set` | `Engine::new`가 `ContextMismatch { role: main }`이다(3절 5번). 엔진이 없으므로 호출도 줄도 없다 |
| `precondition_<cause>` (일곱) | `main.setpoint`의 사전 조건 읽기에 `failed`, 장비 `rejected`, `not_sent`, 잃은 답, 필드 `limit`이 없는 `done`, 타입이 틀린 값, 출처 `commanded` | `on`이 `precondition_unverified`로 거부되고 원인이 `read_failed`, `read_rejected`, `read_not_sent`, `read_unknown`, `field_missing`, `value_unreadable`, `origin_lowered`. `on`의 호출이 없다 |
| `setup_expect_fails` | 읽은 값이 맞지 않는 `setup`의 `expect` | 테스트 오류(준비 실패), 본문이 돌지 않는다, `teardown`이 돈다 |
| `teardown_expect_fails` | 통과하는 본문 `expect`, 실패하는 `teardown`의 `expect` | 테스트 통과, 정리 실패. `teardown`이 이어진다 |
| `teardown_action_fails` | `teardown`의 `main.off`에 `failed` | 판정이 그대로, 정리 실패 |
| `earlier_error` | 본문의 동작에 `failed` | 테스트 오류. 뒤의 판정 줄은 미평가(앞의 오류) |
| `weak_origin` | 출처가 `commanded_unconfirmed`인 창의 표본(창의 모든 표본. FX-ENG2: 약한 표본 하나는 창 안 `expect`를 끝내지 않는다, 5.3.1절) | 줄 판정 불가(약한 근거, 창 끝에서), 테스트 판정 불가 |
| `observation_gap` | 보낸 뒤 250 ms에 답이 오는 `main.on` | `always`가 판정 불가(관측 공백): 보낸 순간에서 첫 표본까지가 폴 주기를 넘는다 |
| `edge_straddle` | 창의 마지막 표본을 창 끝에 묻고 그 뒤에 답한다. `expect`를 맞추는 표본은 그것뿐이다 | 판정 불가(가장자리에 걸침) |
| `too_few_samples` | `always`를 담은 `within 0 s` | 판정 불가(표본 부족) |
| `reply_<kind>` (표) | 동작에 `CallReply`의 갈래마다 | 동작 줄이 맞는 결과와 자세한 것을 보인다. `unknown`은 `failed`로 기록되지 않는다 |
| `end_state_<cell>` (표) | 5.7절 끝 상태표의 칸마다 | 칸마다 `safe` 줄과 `end_state` 줄 |
| `two_roles` | 공급 역할 둘(`dut_two_roles()`), 첫째에 `on`, 그다음 둘째에 `on` | 끝에서 둘째를 첫째보다 먼저 안전화한다(전원을 넣은 역순) |
| `port_lost` | 창 한가운데의 `Input::PortLost`를 세 번: 표본 요청을 쓰고 연결이 끝남, 쓰고 한도가 지남, 쓰지 못함 | 걸려 있던 읽기가 `unknown`(`reply_lost`나 `deadline`)이나 `not_sent`(자세한 것은 `PortLost::detail`), 그다음 `fault`(자세한 것은 `PortLost::detail`), `flow` `port_lost`인 `leave`, 연 역할의 모든 채널에 알 수 없음, `Finished(PortLost)`. FX-PORT부터는 `fault`와 `leave` 사이에 창의 정해지지 않은 두 줄(9, 10행)과 그 뒤의 검사(12행)가 `not_evaluated(port_lost)`다(17.12.4절) |
| `port_lost_confirming` (둘) | 끝 안전화에서 `device.safe`가 `done`, 채널의 `commanded`가 참(그리고 거짓)인 뒤 확인 읽기의 요청을 쓰고 연결이 끝남 | 확인 읽기가 `unknown`(`reply_lost`), `fault`, 그 채널의 끝 상태가 `commanded`(거짓이면 `unknown`), `Finished(PortLost)`(5.8절 4번) |

각본이 쓰는 공개 표면:

- 포트에 주는 것: `Input`의 여섯 갈래와 그 안의 `CallReply`(여섯 갈래), `ExchangeOutcome`(넷), `UnknownCause`(다섯), `Outstanding`(셋), `Observed`(필드 이름, 값, 출처, 알린 구간과 시계), `SafeChannelResult`(`commanded`의 참, 거짓, 없음), 구간 `at`(답이 늦은 사례: `observation_gap`, `edge_straddle`).
- 엔진이 내는 것: `Effect`의 여섯 갈래. 호출은 `CheckedCall::into_parts`로 열어 `CallParts`(번호, 역할, 멤버, 종류, 인자, 등급, 이유, 단계)를 각본과 견주고 호출 기록에 남긴다. 기대 줄은 `Effect::Record`의 `EventBody`와 `==`로 견준다.
- 계획과 선언: 사례의 계획은 `hbs_plan::build`로 시험 안에서 짓는다. `hbs_text::TextDocument`와 `hbs_script::parse`가 글을 주고, `DutProfile`과 `DeviceType`은 공개 필드로 손으로 지을 수 있다. 계획기가 거부할 계획이 필요한 두 사례는 엔진에 주는 선언이 계획을 지은 선언과 달라서 생긴다: `limit_runtime`은 최대가 20 V 이상인 손 지은 프로필로 지은 계획을 `dut_board_a()`로 돌리고, `unbound_runtime`은 `dut_board_a()`로 지은 계획을 `dut_no_feeds()`로 돌린다. `Engine::new`는 한계를 보지 않으므로(3절) 둘 다 받는다. 이 짓는 법은 정해졌다(`decisions.md` 9절 52와 58의 선택 (a), 15절의 13). 가드가 한계를 계획이 아니라 실행 때의 DUT 프로필에서 읽는다는 것을 이 두 사례가 보인다. `args_mismatch`도 같은 방법이다: 엔진에 주는 선언(같은 id의 손 지은 타입)이 계획을 지은 선언과 인자에서 다르다.
- 쌍둥이 포트: 시뮬레이터 시나리오(`pass`, `fail_current`, `fail_teardown`, `foreign_setpoint`, `no_verdict`)는 `tests/` 안에서 `hbs_sim::World` 위의 포트로 돈다. `Call`은 `World::invoke`, `WaitUntil`은 `World::advance`, `Safe`는 저장된 안전 계획의 항목마다 `invoke(역할, target, [])`이고, 모든 구간은 [지금, 지금], 값의 시계는 `virtual`이다(계획 3.12절).

## 12. fixture

- 계약 32a는 `fixtures::rehearsal_config`를 더했다(17.1절). 계획 계약 21의 `script_<id>() -> PortScript`는 가벼운 절차로 없어졌고(`decisions.md` 8절), `CheckedCall`을 짓는 fixture는 계약이 금한다. 각본 포트의 타입과 각본은 S1-11의 `tests/` 안의 것이다.
- cargo 기능 `fixtures`는 위 생성 표면을 가두고 하류 기능도 전달한다: `hbs_schema`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_record`의 fixture를 켜는 전달이다. 이 크레이트의 시험은 그 fixture를 쓴다(`--all-features`).
- 엔진의 시험이 쓰는 fixture: `hbs_plan::fixtures::runnable_<id>()`와 `plan_<id>()`, `hbs_record::fixtures::events_<id>()`, `hbs_catalog::fixtures::registry_std()`와 `registry_with_destructive()`, `hbs_bench::fixtures::dut_board_a()`, `dut_board_a_foreign()`, `dut_no_feeds()`, `dut_two_roles()`, `sim_board_a()`, `sim_board_a_foreign()`.

## 13. 구현 꾸러미가 닫은 것

구현 꾸러미 S1-11이 ACC-1.5를 닫았다. 별도 검토 뒤 수정 회차가 하나 있었다(꾸러미 S1-11의 수정 전달, ADR 0026). 시험은 통합 시험 대상 하나(`tests/hbs_engine.rs`)의 모듈과 문서 예(`compile_fail`)다. 통합 시험은 fixture를 쓰므로 cargo 기능 `fixtures`를 켜고 돈다(켜지 않으면 `compile_error!`로 멈춘다).

- 엔진에 닿는 시뮬레이터 시나리오(`pass`, `fail_current`, `fail_teardown`, `foreign_setpoint`, `no_verdict`)를 쌍둥이 포트로 돌려, 낸 `Record`의 몸이 머리와 꼬리를 뺀 `events_<id>()`의 몸과 줄마다 같다. 호출 기록은 `hbs_sim.md` 13.2절과 같고, 거부된 동작의 호출은 포트 기록에 없다. 테스트가 없는 계획은 `Started`에서 끝난다(`tests/scenarios/`).
- 재생 상대 시나리오 둘의 엔진 쪽: `peer_faults`와 `sim_lost`를 그 대화록의 답을 주는 각본 포트로 돌려 같은 견줌을 한다(`peer_faults`의 읽기 원문은 호스트가 이미 `Unknown(NotUnderstood)`로 바꾼 것으로 준다)(`tests/replay/`). 계획의 ACC-1.5 목록 밖이다. 두 기준 기록이 엔진의 줄을 바이트로 고정하므로 이 문서가 더했다.
- 11절의 사례마다 시험 하나 이상이고, 거부 사례마다 포트 기록에 그 호출이 없다: 3절의 규칙과 `args_mismatch`는 `tests/fitting/`, 가드의 사례(한계, 묶음, 효과 등급, 사전 조건의 원인, 규칙의 차례)는 `tests/guard/`, 문맥(준비 실패, 정리 실패, 앞의 오류, 창 안의 오류와 판정 불가)은 `tests/context/`, 창의 판정 불가(약한 근거, 관측 공백, 어긴 표본과 맞는 표본의 가장자리 걸침, 표본 부족)와 표본 순간, `always` 통과 줄의 출처는 `tests/windows/`, 결과의 대응은 `tests/replies/`, 끝 상태표의 칸과 두 역할은 `tests/safing/`, 포트를 잃음은 `tests/lost/`, 정수와 참거짓의 비교와 참거짓 확인 읽기는 `tests/compare/`다.
- 결정성: 같은 입력을 두 번 넣은 두 엔진이 같은 효과를 낸다. 4.4절의 받지 않는 입력마다 오류이고 엔진이 바뀌지 않는다(`tests/scenarios/`, `tests/inputs/`, 속성 시험 `tests/properties/`. 속성 시험은 `failure_persistence: None`).
- 계약 때의 `tests/steps/`(두 fixture의 대조)와 `tests/surface/`는 남았다. 계약 때의 `tests/skeleton/`은 `tests/fitting/`으로 바뀌었다.
- `docs/interfaces/`의 문서와 다른 크레이트의 `src/fixtures/`, `fixtures/`는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

## 14. 만든 방법

- 표면은 계획 3.6절의 표와 계약 21의 시그니처를 그대로 옮겼다. 3~7절은 계획 2.3절, 기준 기록이 고정한 줄(`hbs_record.md` 5절)과 그 기록의 바이트, 계약 16·17·43의 fixture에서 썼다.
- 계약 때 쓴 시험(`tests/hbs_engine.rs`의 모듈 `steps`, `support`, `surface`, 문서 예 7). 계약 때의 `skeleton`(돌 수 있는 계획 여덟이 모두 이 단계의 오류로 답한다)은 S1-11이 `fitting`으로 바꾸었다:
  - `steps`: 계획 5장 규칙 8. 시나리오 아홉마다 `events_<id>()`의 모든 단계 참조가 `plan_<id>()`의 자리를 가리키고 그 자리의 종류가 줄과 맞는다(들어감·나감은 테스트, 동작과 사전 조건 읽기는 동작 노드, 창 읽기와 그 판정은 같은 모드의 판정 줄, 줄 읽기와 그 판정은 창 밖 `expect`, 대기는 대기 노드). 두 모양이 함께 가진 것이 같다: 제목, 역할, 동작, 인자, 인자의 하한 미만 노트, 읽기, 모드, 대기 길이(`t`의 길이 − `late`), 안전 계획의 `target`, 확인 읽기의 읽기, 머리의 역할, `limit_static`의 거부 진단(파일, 종류, 범위, 심각도, 층, 한계 노트). 계획의 자리마다 단계가 하나다.
  - `surface`: `source`·`clock`, `as_text`, 원인 철자 다섯과 그 철자가 계약 19의 기록 fixture(시나리오 아홉과 `line_variants()`)의 모든 `unknown` 줄의 자세한 것에 쓰이고 다섯 모두 나온다는 것, 경계 타입의 공개 필드와 파생.
  - 문서 예(`compile_fail`): `CheckedCall`을 밖에서 짓기, 복사, 기본값, 두 번 쓰기, `Effect`와 `Engine`의 복사, `RunTarget`의 갈래를 다 적은 `match`.

## 15. 계획의 글자보다 더 정한 것

S1-11과 이웃 단위(계약 18의 대화록, 계약 21의 CLI 부분)가 이 문서만 읽고 구현하므로 계약 단위가 1~18을 정했다(주도 세션이 확인했다, 꾸러미 S1-C 결정 9절 53). 19부터는 S1-11이 구현하며 고른 읽기와 검토가 낸 계약의 문제이고 주도 세션이 받아들였다(결정 15절, 꾸러미 S1-11의 수정 전달).

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `RunTarget::clock()`을 더했다(대상이 시계 이름이 되는 유일한 곳) | 계획: `source()`만. 3.12절 규칙 5: 시뮬레이션 실행의 엔진 시계는 가상 시계 |
| 2 | 호출 번호는 1부터, 확인된 호출마다 하나. 거부된 호출은 번호가 없다. `CallSerial`은 `Copy, Hash, PartialOrd, Ord`다(4.3절). 같은 가지에서 쓰고 있는 대화록 초안이 같은 번호를 쓴다 | 계획: "strictly increasing; text form `c<n>`". 시작 값은 없다 |
| 3 | `UnknownCause::as_str`(다섯 철자)를 더했다. 엔진이 포트를 잃은 호출의 자세한 것을 그것으로 쓴다 | `hbs_record.md` 4.2절, 5.4절의 낱말 |
| 4 | 파생: `RunTarget`, `RunConfig`, `CallKind`, `CallCause`, `UnknownCause`, `Outstanding`, `RunEnd`에 `Copy`. `Engine`은 `Debug`만, `CheckedCall`과 `Effect`는 `Debug, PartialEq, Eq` | 계획: 기본은 `Clone, Debug, PartialEq, Eq`, `Effect`와 `CheckedCall`은 `Clone`이 아니다. `decisions.md` 6절 19(필드 없는 라벨에 `Copy`) |
| 5 | `Engine::new`가 역할과 타입 말고도 `PlanSafe`가 타입의 `safe`를 낮춘 것인지, 노드의 동작·읽기·필드가 타입에 있는지, 관측의 `poll_period`가 선언과 같은지, 동작 노드의 인자 이름이 선언과 맞는지(선언에 없는 인자가 없고 필수 인자가 모두 있다) 본다. 인자가 맞지 않는 계획도 `ContextMismatch { role }`이다(3절) | 계획: 역할이 프로필에 같은 타입으로 있고 레지스트리에 그 타입이 있는지. 계획 2.3절: 가드는 선언을 읽고 계획 노드를 읽지 않는다. 인자 이름의 대조는 패키지 검토 A-F6의 결정(가드는 선언이 기술하지 않는 호출을 지나보내지 않는다) |
| 6 | 1단계 엔진은 역할마다 채널이 정확히 하나라고 본다. 채널이 하나가 아닌 `device.open`의 답은 호스트가 `fault` `open_failed`(종료 2)로 받으므로, 그렇지 않은 `Started`는 호스트의 결함이고 `UnexpectedInput`이다(4.4절). `CallParts`에 채널이 없어 확인 읽기 하나로 채널 여럿을 확인할 수 없다 | 계획: `OpenedRole { channels: Vec<String> }`. 3.8절의 시뮬레이션 세션은 채널 `1` 하나. 호스트 쪽은 패키지 검토 A-F5, B-F2의 결정 |
| 7 | 본문의 실패는 그 표본 순간의 남은 읽기를 마친 뒤 멈춘다. 창 안의 오류는 그 자리에서 멈춘다. 처음 멈추게 한 것이 `flow`와 미평가의 이유를 정한다(5.5절) | 계획: "a 실패 verdict stops the body". 기준 `fail_current`: 창 끝에서 `expect`가 실패한 뒤 같은 순간의 `always`를 읽고 통과시킨다 |
| 8 | `setup`이 멈추면 돌지 않은 `setup`의 판정 줄과 본문의 모든 판정 줄이 미평가(앞의 오류)를 받는다. `flow`는 `stopped_on_error`. 창 안의 오류인 판정 줄의 꼴(5.4절의 더한 행). 견줄 수 없는 값은 오류다 | 계획 2.3절: "ends setup ..., the body is not run". 미평가 줄과 창 안의 오류는 말하지 않았다 |
| 9 | 안전 계획 저장이 `done`이 아니어도 테스트를 돈다. 3단계(계약 31, 32)가 저장되지 않은 안전 계획이 무장을 막는지 정한다 | 계획에 없다 |
| 10 | `Reply`는 쓴 요청에만 오고 그 줄에는 언제나 `t`가 있다. 쓰지 못한 요청은 `PortLost`의 `NotWritten`이다. 계획의 대응표 행 "the request could not be written → `NotSent`"는 1단계에서 연결이 끝난 경우뿐이라면 `PortLost`로 가야 한다: `hbs_cli.md`가 그렇게 적어야 3.10절의 "`t` present when the request was written"과 맞는다 | 계약 21의 대응표, 계획 3.10절 |
| 11 | 포트를 잃을 때: 대기 중이면 대기 줄이 없다. `Outstanding::None`은 대기에만 받는다. 끝 상태는 아직 줄이 없는 채널에만 쓴다(끝 안전화 중에 잃으면 이미 확인한 역할은 그대로다). 끝 상태표가 먼저다: 확인 읽기가 걸려 있었으면 그 역할의 채널은 표대로(안전 요청이 `done`이고 `commanded`가 참이면 지령됨(확인 불가), 아니면 알 수 없음)이고, 아직 안전화를 보내지 못한 채널은 알 수 없음이다(5.8절 4번) | 계획: "end state 알 수 없음 for every channel of every opened role"와 2.3절의 끝 상태표. 테스트 밖에서 잃는 경우는 말하지 않았다. 두 규칙이 겹치는 칸은 패키지 검토의 계약 문제 A의 4에 대한 결정 |
| 12 | 창의 표본 순간: 줄마다 자기 폴 주기의 순간, 합친 순간을 시간 순서로, 지난 순간도 늦게 찾아간다. "d + T에 물은 표본"은 물은 순간이 d + T나 그 뒤인 것이다(FX-ENG2, 판단 D-2. 전에는 정확히 d + T). 창 끝에서 관측 공백이 표본 부족보다 먼저다(5.3절) | 계획 2.3절. OD-12. 설계 6.5절 "워터마크가 창 끝을 지났고" |
| 13 | `limit_runtime`과 `unbound_runtime`의 계획을 짓는 법(11절): 계획을 지은 선언과 엔진에 주는 선언을 달리한다(한계가 넓은 손 지은 프로필로 지은 계획을 `dut_board_a()`로, `dut_board_a()`로 지은 계획을 `feeds`가 없는 프로필로 돌린다). 정해졌다: 선택 (a). 표면은 그대로 된다 | `decisions.md` 9절 52와 58. `hbs_plan.md` 13절의 14 |
| 14 | 한계 거부의 항목은 값이 실제로 어긴 규칙을 가른다(6.1절): 최대 초과는 `above_max`(한계의 이름과 최대를 든다), 음의 값은 `negative`, 묶음과 견줄 수 없는 값은 `incomparable`(둘 다 어기지 않은 한계를 들지 않는다). 규칙은 값마다 견줄 수 없음, 음의 값, 최대 초과의 순서로 본다. 같은 차원의 다른 단위는 견줄 수 있다 | 설계 7장: "최대값 초과와 음의 값은 거부한다 ... 한계와 그 출처를 이름으로 든다". 정적 쪽의 `limit-negative`. 패키지 검토 A-F2와 계약 문제 A의 1의 결정. 기록의 꼴은 `hbs_record.md` 4.1절 |
| 15 | 묶음 점검(`limit_unbound`)을 사전 조건 읽기 앞에 둔다: 선언만으로 거부되는 호출에는 읽기도 없다(6.1절) | 계획 2.3절은 읽은 뒤의 조건 목록에 "has a binding"을 둔다. 사례 `unbound_runtime`: "no call" |
| 16 | `energize`를 "낸" 역할: 가드가 확인된 호출을 돌려준 역할(결과와 상관없이) | 계획: "energized in reverse order of their first `energize` call" |
| 17 | 이 크레이트에 fixture 모듈이 없다(뼈대가 둔 빈 모듈을 지웠다). 사건과 계획의 직접 대조(계획 5장 규칙 8)는 `tests/steps/`에 있다 | `report.md`의 요청 51. `hbs_record.md` 14절의 16, `hbs_plan.md` 13절의 15 |
| 18 | `teardown`의 동작이 `done`으로 끝나지 않으면 그 창의 판정 줄은 미평가이고 이유는 앞의 오류(`earlier_error`)다. `teardown`은 이어진다(5.5절) | 계획 2.3절: "Teardown: anything that goes wrong is 정리 실패; teardown continues". 패키지 검토 A-F4의 결정 |
| 19 | 답이 늦은 동작의 창에서 첫 표본으로 판정된 줄의 `gap`은 s에서 그 표본을 물은 순간까지의 거리다. "표본 하나는 0"은 s = d이고 첫 표본을 d에 물을 때뿐이다(5.4절) | 계획 2.3절: `gap`은 보낸 순간에서 첫 표본까지를 포함한다. S1-11 보고의 "계약과 다른 점" 1 |
| 20 | (FX-ENG2가 지웠다, 판단 D-2) `always`의 맞는 표본이 창 끝에 걸치면 판정 불가(가장자리에 걸침)다. 차례는 덮임 점검 다음, 표본 부족 앞이다(5.3절). 지금: 그 표본은 근거가 아니고, 통과는 창 안의 표본 둘 이상으로 한다 | 5.3절은 이 경우를 정하지 않았다: "덮임이 온전하고 표본이 둘 이상이면 통과"와 "표본이 통과의 근거가 되는 것은 그 구간이 [s, d + T] 안에 있을 때뿐"이 다른 답을 준다. 검토의 계약 문제 1, F7 |
| 21 | 엔진이 더해 짓는 시각은 `u64` ns를 넘으면 `u64::MAX`에서 멈춘다(4.2절) | 정하지 않았다. S1-11 보고의 "계약과 다른 점" 3 |
| 22 | 표본과 창 밖 `expect`의 판단 차례: `done`이 아님과 필드 없음은 오류, 약한 출처는 판정 불가(그 표본은 센다. FX-ENG2: 창 안 `expect`와 `wait until`에서는 끝내지 않는다, 5.3.1절), 견줄 수 없는 값은 오류(그 표본은 세지 않는다), 그다음 비교(5.3절) | 정하지 않았다. S1-11 보고의 "계약과 다른 점" 4 |
| 23 | 정수끼리는 양처럼 차례와 같음으로, 참거짓끼리는 같음과 다름으로 견준다. 그 밖의 종류가 다른 값, 낱말과 참거짓의 차례와 범위는 견줄 수 없음이다(5.3절) | 5.3절의 비교는 양과 낱말만 말했다. `fit`은 정수와 참거짓의 확인 조건을 받는다. 검토의 계약 문제 2, F6 |
| 24 | 동작의 `requires_fresh` 읽기가 여럿이면 선언 순서로 하나씩 읽고 첫 거부가 답이다(6.1절) | 정하지 않았다. S1-11 보고의 "계약과 다른 점" 6 |
| 25 | `Engine::new`는 동작의 `requires_fresh` 읽기가 그 타입의 레벨 읽기인지도 본다(3절 4번) | 3절 4번은 노드가 부르는 동작, 읽기, 필드만 적었다. S1-11 보고의 "계약과 다른 점" 7 |
| 26 | 하한 미만 노트는 묶음에 `min`과 `min_origin`이 둘 다 있을 때만 쓴다(6.1절) | 6.1절의 표는 `min_origin`이 있다고 보았다. 복호한 프로필에서는 닿지 않으므로 지금대로 둔다. 검토의 계약 문제 3 |
| 27 | 문맥마다 멈추는 때: 본문의 창에서 실패가 멈춤을 기다리는 동안 같은 순간의 읽기가 오류를 내면 그 자리에서 멈추고 이유는 먼저 온 실패를 따른다. `setup`의 창에서는 실패와 판정 불가가 그 순간의 읽기를 마친 뒤 멈춘다. 창 밖 `expect`는 멈출 판정이면 곧바로 멈춘다. `teardown`의 창에서 오류는 그 줄만의 것이다(5.5절) | 계획 2.3절과 이 표의 7, 8은 이 겹침을 말하지 않았다. S1-11 보고의 "계약과 다른 점" 9, 검토 F2 |
| 28 | 동작의 `Done` 답에 값이 있어도 줄에 쓰지 않는다. 테스트가 없는 계획의 `Started`도 4.4절의 역할 규칙으로 본다(5.1절, 5.2절) | 정하지 않았다. S1-11 보고의 "계약과 다른 점" 10 |
| 29 | 1단계에 없는 노드 갈래가 든 계획은 `ContextMismatch`이고, 그 `role`은 계획의 첫 역할(없으면 프로필의 이름)이다(3절). 어느 역할을 댈지는 계약 25가 정한다. **계약 29d가 바꿨다:** 그런 계획은 `NotInThisStage`이고 역할을 대지 않는다. **꾸러미 S2-N14 행 r3이 그 갈래를 없앴다:** 역할을 대지 않는 `UnexpectedInput`이다(16.2절, 16.29절의 1) | 3절은 정하지 않았다. 1단계 계획 IR로는 닿지 않는다. 검토의 계약 문제 4, F5 보류. 꾸러미 S2-C 계획 2절의 1과 9절, 결정 29절의 1 |

## 16. 계약 29d: 엔진 경계의 넓힘 (꾸러미 S2-C3 행 i1)

계약 29의 단위 29d다. 묶음 B(구독, credit, 장벽, 워터마크)와 계약 25의 계획 IR 위에서 엔진이 하는 일, 2단계의 가드와 끝 안전화를 적는다. 이 절의 동작은 구현 꾸러미 S2-N14(물결 4)가 쓰고, 이 단계의 골격은 16.2절이다.

- 근거: 꾸러미 S2-C 계획 4절 계약 29(가드, 끝 안전화), 1.4절(프로세스 없는 사례), 3.4절(이름 붙은 예외), 2절의 13(`StreamRef`), 부록 C 2.6~2.13절과 3.4절, 결정 1절(OD-5 (a), OD-56 (a), OD-64 (a), OD-65 (a), OD-66 (a), OD-67 (a)), 25절(F2), 29절의 1. 설계 6.5~6.8절, 7장, 8장.
- 나눔: 줄의 뜻 B1~B17과 가상 시간 규칙 V1~V6은 `hbs_wire.md` 17.2절과 6.1절, 기록 줄의 꼴과 철자는 `hbs_record.md` 4.2절, 시뮬레이터 호스트의 서비스는 `hbs_sim.md` 17~27절(단위 29e), 호스트의 credit과 받기는 `hbs_cli.md`(단위 29f)가 가진다. 이 절은 엔진 쪽 규칙(E, L, W, T, X, S, H와 가드, 끝 안전화)이다. 규칙의 번호는 부록 C의 것이고 시험이 인용한다.
- "실행 시계"는 `RunTarget::clock()`이고 2단계에서는 언제나 `virtual`이다.

### 16.1 넓힌 표면

2절의 코드 블록에 `// 29d`로 적었다.

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `OpenedRole::ratings` | 연 끝점이 알린 정격 | 호스트가 `device.open` 답의 끝점 멤버 `ratings`를 `hbs_wire::device::ratings_from_wire`로 읽은 `Received<Vec<Rating>>`의 값이다(`hbs_wire.md` 17.3절). 한계 종류마다 하나, 받은 차례다. 알린 정격이 없으면(`{}`) 비었다. 그 `unknown_fields`는 본문의 모르는 멤버처럼 호스트가 다룬다(계약 29f, `hbs_cli.md` 11절). 엔진은 정격을 짓거나 짐작하지 않는다 |
| `OpenedRole::groups` | 연 끝점이 알린 능력 그룹 | 그 끝점의 `groups`(`Endpoint::groups`)를 받은 차례로. 이름이 아닌 글을 받으면 어떻게 하는지는 계약 29f다. 시뮬레이션 열기의 `groups`와 `ratings`는 쌍둥이가 선언한 것이다(`hbs_sim.md` 2절의 `TwinOpened`) |
| `StreamItem` | 호스트가 그 구독이 받는 사건 읽기의 선언에 대 읽은 항목 하나 | 그 사건 읽기는 사건 읽기의 구독이면 그 읽기이고, 스트림(`start`)의 구독이면 그 스트림이 `records`하는 읽기다(`Stream::records`, `hbs_catalog.md` 16.1절. `s3_cycle`의 `bus.log`는 `frame`, `hbs_sim.md` 21.2절과 H35·H41). `records`가 없는 스트림의 구독은 항목을 받지 않는다. `values`는 받은 차례의 필드이고 값은 선언된 타입에 맞춘 것이다(`data_from_wire`). `origin`은 항목의 출처이고 그 읽기의 상한 안이다. `t`와 `clock`은 어댑터가 알린 것이다 |
| `ItemIn::Raw` | 호스트가 선언에 대 읽지 못한 항목 | 받은 JSON 글 그대로다(모르는 멤버, 모르는 `origin`이나 `clock`, 맞지 않는 값, `hbs_wire.md` 17.4절). 증거가 아니다. 기록의 `event` 줄에 `raw`로 남는다 |
| `StreamBatch` | `device.event` 메시지 하나 | `seq`(B10), 항목(`EVENT_ITEMS_MAX`개까지), `through`. `through`는 기록의 `event` 줄과 같은 `hbs_record::LineThrough`다: `Understood { ns, clock }`은 호스트가 읽은 워터마크이고 받은 그대로다, 그 시계가 무엇이든(B15). 엔진은 실행 시계의 것만 센다(B16). `Raw { ns, clock }`은 호스트가 워터마크로 넘기지 않은 것이고(`hbs_cli.md` 21.3절의 5: 이 판이 모르는 시계 철자, 메시지 수준의 모르는 멤버), 엔진은 세지 않고 그 `event` 줄의 `through_raw`로 쓴다(기록되고 쓰이지 않는다, B16. 꾸러미 S2-C 결정 39절, `S2-C3/fix.md`의 C10, 16.24절의 6) |
| `Input::Subscribed` | `Effect::Subscribe`의 답 | `at`은 [보낸 순간, 답을 안 순간]이다. 호스트가 보내기 전에 거절한 구독(스트림 예산, B8)은 `NotSent`이고 `at`은 [지금, 지금]이다 |
| `Input::Marked` | `Effect::Mark`의 답 | `mark_seq`는 `Done`일 때만 있다. 엔진은 자기 교환 구간 `at`을 쓰고, 어댑터가 알린 `t`를 쓰지 않는다(B14) |
| `Input::Stream` | 메시지 하나를 넘긴 것 | 어느 효과의 답도 아닌 유일한 입력이다(16.3절). `at`은 그 메시지가 지닌 순간이고 엔진 시계의 것이다: 시뮬레이션 실행에서는 그 메시지가 선 `sim.advance`의 답(그 사건의 순간)이고, 다른 교환 아래에서는 지금이다(`hbs_wire.md` 20.4절, `hbs_record.md` 16.5절의 읽기 1, 꾸러미 S2-C 결정 39절의 6). "지금"(앞 순간)이 아니다: 그러면 대기 동안 온 항목의 증거 구간 [e, a](16.4절의 E3)가 뒤집힌다 |
| `Effect::Subscribe` | 역할의 사건 읽기 하나(관찰자, 감시, 창 안 `let`), 또는 `start`가 시작하는 타입의 스트림 하나(`[stream.<s>]`)를 스트림 `stream`으로 구독한다 | 끝 효과. `reading`은 그 사건 읽기나 스트림의 이름이고 `device.subscribe`의 `stream`이다(`s3_cycle`의 `start bus.log as trace`는 `log`. 기록의 `subscribe` 줄은 `<역할>.<그 이름>`, `bus.log`). 받는 항목은 `StreamItem`의 행대로다. `stream`은 실행 안에서 구독한 차례로 1부터다(`s1`, `s2`, …, `StreamRef::as_text`) |
| `Effect::Mark` | 그 스트림에 장벽을 둔다 | 끝 효과 |
| `Effect::Capture` | 시작한 잡기 `handle`의 첨부에 줄 하나를 덧붙인다 | 끝 효과가 아니다(`Record`처럼). `body`는 그 스트림의 `event` 줄이다(H4) |

- S3-N4l 작은 계약 변경: StreamBatch의 unknown_fields는 받은 메시지 수준 멤버의 이름과 JSON 원문을 받은 차례로 지닌다. 엔진은 이를 StreamEvent.unknown_fields에 그대로 옮겨 쓴다. 메타데이터가 있는 메시지의 항목과 워터마크는 여전히 Raw이며 증거로 세지 않는다. 기준은 wire의 손으로 쓴 중첩·이스케이프 시험과 CLI watermark 프로세스 시험이다.
- `StreamRef`는 `hbs_record`의 것이다. 부록 C의 `StreamId`는 없다: 엔진과 기록의 스트림 이름은 하나다(계획 2절의 13). `StreamBatch::through`의 `LineThrough`도 그렇다: 엔진이 받는 워터마크와 기록이 지니는 워터마크는 한 타입이다(수정 회차).
- 파생: 새 구조체와 `ItemIn`은 `Clone, Debug, PartialEq, Eq`. `Effect`는 그대로 `Debug, PartialEq, Eq`다.
- `Engine::new`와 `Engine::handle`의 호출 모양은 그대로다. 계약 32a는 `RunConfig`에 `session`을 더했으며 `Copy`는 유지한다(17.1절). 여러 시험 파일의 실행도 `Engine::new` 하나가 받는 계획 하나다(`hbs_plan::build_run`, OD-66 (a)). `RunnablePlan::images`와 `RunnablePlan::selected`(행 j0)는 계약 25가 더했다(`hbs_plan.md` 6절). `roles_to_open`(행 j0)은 실행이 여는 역할이다(16.9절). 어느 물결 꾸러미도 이 표면을 더하지 않는다(계획 계약 29의 가드 5).
- W-3(모양이 바뀐 것): `OpenedRole`의 두 필드와 `EngineError`의 갈래 하나다. `EngineError`는 `#[non_exhaustive]`가 아니다(C-5). 하류에서 맞춘 곳은 16.21절이다. 그 갈래(`NotInThisStage`)는 꾸러미 S2-N14 행 r3이 없앴다(16.2절).

### 16.2 이 단계의 골격 (꾸러미 S2-N14 뒤: 없다)

계약 행 i1이 둔 골격(엔진이 계획을 1단계 모양으로 낮추고, 그 밖의 꼴, 모든 테스트가 아닌 선택, 이 엔진이 빠뜨릴 선언, 정격이나 그룹을 알린 열기, 묶음 B의 입력이 `NotInThisStage`)은 구현 꾸러미 S2-N14가 세 행으로 없앴다. 그 목록과 차례는 16.22~16.24절의 표가 기록으로 지닌다. 행 r1은 노드와 범위를, 행 r2는 묶음 B의 입력 셋(`Subscribed`, `Marked`, `Stream`)과 효과 셋(`Subscribe`, `Mark`, `Capture`), 장벽과 워터마크, 사건 읽기의 관찰(창의 `expect`와 `never`, 창 안 `let`, `watch never`)을 본문으로 바꿨다(16.27절). 행 r2 뒤에 남았던 둘은 행 r3이 아래의 답으로 바꾸고 갈래 `EngineError::NotInThisStage`를 없앴다(16.29절). 둘 다 맞춤의 답이고 엔진은 생기지 않는다.

1. **이 판이 모르는 꼴.** 계약 25의 `#[non_exhaustive]` 열거(`PlanNodeKind`, `ObservedSource`, `PlanTestExpr`, `PlanValue`)에 뒤에 더해질 갈래가 든 계획은 맞춤 앞에 `UnexpectedInput { detail }`이다. 역할을 대지 않는다(꾸러미 S2-C 계획 9절의 S1-11 F5 행: "the wildcard arm answers an error variant without a role"). 역할 없는 갈래는 `UnexpectedInput`과 `AlreadyFinished`뿐이고, 끝나지 않은 엔진의 답은 앞의 것이다. 오늘의 계획기로는 지을 수 없는 계획이므로 호출자의 결함이다(`hbs_cli.md` 8.4절의 "내부 결함"). 그 갈래는 다른 크레이트의 열거에 대한 와일드카드 갈래라 시험으로 닿지 않는다.
2. **파생 읽기의 관찰.** 엔진이 사건 읽기에서 계산하는 읽기(`Reading::derived`, std의 `console.number`)를 관찰하는 계획은 `Unsupported { role, member: <그 읽기>, cause: UnsupportedCause::DerivedReading }`다(3절의 "이 판의 엔진이 돌리지 않는 선언", 꾸러미 S2-C 결정 47절의 C8). 추출기 `number`의 입력(`pattern`, `unit`)과 패턴의 문법은 "엔진의 것"(`hbs_catalog.md` 16.4절)인데 이 문서에 없다. 엔진은 그것을 지어내지 않는다. 선언이 그런 읽기에 필드를 달아도(복호기가 내지 않는 손 지은 타입) 같다. 이것은 단계 골격이 아니라 이 판의 엔진에 적힌 한계이고 3단계의 엔진 완성이 다시 본다. (행 r3은 이 계획을 3절 4번에서 그 줄의 역할로 `ContextMismatch`로 두었고 사용자 글이 "내부 결함"이었다. 수정 회차가 바꿨다, 16.33절)

- 오류는 4.4절대로 엔진을 바꾸지 않는다.
- **진짜.** 계약 25의 모든 꼴, 16.3~16.14절, 16.11절의 가드 전부, 16.2절의 3에 있던 선언은 진짜다. 1~15절도 그대로 선다: 1단계, 1부, 2부의 시험은 바뀌지 않고 통과한다(W-1).
- **`ContextMismatch`로 남던 계약 24의 꼴**(`SafeDecl::ByRole`, `SafeDecl::None`, `EffectDecl::BySafeSide`)은 3절대로 역할의 위치로 맞춘다. 행 d2의 시험(`tests/fitting/`)은 그 새 답으로 옮겼다(16.19절).
- **시험.** `tests/stage_two/`(16.19절).

### 16.3 구동 (부록 C 3.4.2절)

- `Subscribe`와 `Mark`는 `Call`처럼 끝 효과다. 2단계에서도 걸린 교환은 언제나 하나다(4.1절. 병렬 안전화와 취소는 계약 32). `Capture`는 `Record`처럼 끝 효과가 아니다. 4.1절의 표에 두 줄이 더해진다: `Subscribe { stream, .. }`의 답은 `Subscribed { stream, .. }`, `Mark { stream }`의 답은 `Marked { stream, .. }`(같은 스트림)다.
- `Input::Stream`은 효과에 답하지 않는 유일한 입력이다. `Started` 뒤 `Finished` 전 어느 때든 받는다. 그 스트림의 `Subscribed`가 `Done`이었어야 한다. `handle`은 그때 `Record`와 `Capture`를 0개 이상 돌려주고 끝 효과는 주지 않는다. 걸려 있던 교환은 그대로 걸려 있다. 모르는 스트림의 `Stream`과 `Subscribed`가 `Done`이 아니었거나 아직 오지 않은 스트림의 `Stream`은 `UnexpectedInput`이다.
  - **걸린 교환이 없을 때(FX-END, FX-BENCH 수정 회차의 판정).** 장비와 걸린 교환이 없는 동안(동작이 통전 기록부의 쓰기나 안전 계획의 저장을 기다리는 권한 대기, 코드 명령이 도는 동안)에 온 `Stream`도 같다: `event` 줄을 쓰고, 그 항목을 줄 판정 규칙대로 다룬다(16.4절). 벤치는 스트림 메시지를 언제든 보낸다. 전에는 이것이 엔진 오류(`UnexpectedInput`, 자리 잃음)였고 벤치 실행이 안전 순서의 기록 없이 거기서 끝났다. 시험: `tests/stage_three/fx_end.rs`의 `a_message_while_no_exchange_is_outstanding_is_written_and_judged`.
- 엔진 시계(4.2절)에 더한다: `Subscribed::at.end`, `Marked::at.end`, `Stream::at`이 엔진 시계를 준다. 4.2절의 규칙(지금보다 이른 시각은 받지 않는다)이 이 셋에도 선다.
- `TimeReached { now }`의 `now`가 걸린 `WaitUntil { at }`의 `at`보다 이르면, 그 `WaitUntil`을 낸 뒤 `Stream`을 하나 이상 받았을 때만 받는다(V5). 엔진은 그 순간까지 판정하고, 아직 기다려야 하면 새 `WaitUntil`을 낸다. 아니면 1단계처럼 `UnexpectedInput`이다.
- 엔진은 credit을 모른다(B8은 호스트의 것). `seq`(B12), 장벽(B13), 워터마크(B16)는 안다: 판정이 그것으로 정해지고, 주입한 시계로 시험한다(TS-13).
- 사건이 정한 판정은 그 사건을 받을 때 기록된다(판정 줄이 그 `event` 줄 뒤에 온다). 예외는 창이 열리기 전에(장벽의 답 뒤, 동작의 답 앞, 또는 감시를 무장하는 동안) 온 항목이 정한 판정이다: 그 판정은 창이 열릴 때(그 동작 줄 뒤, 감시는 무장이 끝날 때) 쓴다. 판정 줄의 `window`가 `d`를 알아야 하기 때문이다(16.27절의 3, 꾸러미 S2-C 결정 47절의 C7). 다음 노드로는 걸린 교환의 답이 온 뒤에만 간다. 시뮬레이션 실행에서는 창이 사건의 순간에 끝난다(V3). 벤치에서도 그렇다: 벤치 호스트는 대기 중에 받은 스트림 메시지를 넘긴 뒤 곧 엔진이 아직 가진 그 대기에 `TimeReached`를 주고(V5), 엔진은 그 순간까지 판정해 다음 노드로 간다(FX-BENCH, 5.3.1절). 기록에서 다음 노드가 언제 시작하는지에 기대는 것은 그 노드 자신의 시각뿐이다.
- 결정성(8절의 4)은 스트림 입력도 담는다: 같은 입력을 같은 차례로 넣으면 같은 효과다.
- 설계 8장이 뒤에 요구하는 것을 막지 않는다: 명령 사이의 일시 정지는 그것을 걸친 창을 판정 불가(창 안에서 일시 정지)로 만들고, 그동안의 스트림 자료는 증거 없이 기록된다. 그래서 관찰자는 "무장됨"과 "세는 중"을 "기록 중"과 따로 둔다(T4). `InconclusiveReason::PausedInWindow`는 남겨 둔다. 중단점은 관측 줄에서 창이 붙은 줄로 옮긴다: `MarkEvent::step`과 관찰자의 단계가 둘을 가른다.

### 16.4 사건 관찰자의 창 판정 (부록 C 2.6절)

판정 구간 `[js, je]`는 설계 6.5절대로 `[s, d + T]`이고, `within D .. T`면 `[d + D, d + T]`다. 호출 창(`call` 아래)과 블록 창에서는 `s` = `d`다.

- E1. 무장은 붙은 줄을 보내기 전이다(설계 6.5절). 창의 관찰자가 필요로 하는 스트림마다, 필요하면 구독하고(B3), 줄 순서로 스트림마다 `Effect::Mark` 하나. 장벽이 모두 답한 뒤에만 동작을 낸다. 블록 창과 호출 창은 실행이 `within` 줄에 닿을 때 무장하고, `s`는 마지막 장벽의 답 뒤의 엔진 시각이다.
- E2. `done`으로 끝나지 않은 장벽이나 구독은 그 스트림의 관찰자를 무장하지 않은 채로 둔다: 관찰자마다 곧바로 판정 불가(관측 공백)이고, 자세한 것은 `mark`나 `subscribe` 줄에 있다. 동작은 그래도 낸다(창에 다른 줄이 있다. 관측할 수 없는 `expect`는 테스트가 쓴 자극을 건너뛸 까닭이 아니다).
- E3. 항목의 증거 구간은 실행 시계의 `[e, a]`다: `a`는 그 메시지가 지닌 순간(`Stream::at`, 16.1절: 시뮬레이션 실행에서는 그 메시지가 선 `sim.advance`의 답), `e`는 항목의 `clock`이 실행 시계면 항목이 알린 이른 쪽 경계, 아니면 장벽의 엔진 시계 끝이다. 항목은 `[e, a]`가 `[js, je]` 안에 통째로 들 때만 통과의 근거다(설계 6.5절).
- E4. 맞춤: 엔진이 관찰자의 거르개 인자를 대고, 그다음 고른 필드의 조건을 본다(필드를 쓰지 않으면 타입의 기본 필드, `Reading::default_field`. 비교가 없으면 "일어난다"). 항목에 그 필드가 없거나 견줄 수 없는 값이면 그 줄은 오류다(5.3절의 표본 차례 1, 3과 같다). 자리가 거르개보다 먼저다: 판정 구간과 겹치지 않는 항목(지연 창의 `js` 앞, 통째로 `je` 뒤)은 기록되고 판정하지 않으며, 그 거르개 필드가 없거나 견줄 수 없어도 줄을 오류로 정하지 않는다(꾸러미 S2-C 결정 47절의 C6).
- E5. `[js, je]`의 덮음은 워터마크(B16)가 `je` 이상이고, 장벽 뒤에 받은 메시지에 빈틈(B12)이 없고, 포트가 살아 있고, 장벽 뒤에 받은 메시지에 `Raw` 항목이 없을 때 온전하다. 아니면 온전하지 않다.
- E6. `expect`: 안에 든 첫 맞는 항목에서 통과. 구간이 `je`에 걸치는(지연 창이면 `js`에도) 맞는 항목은 판정 불가(가장자리에 걸침). `je`까지 맞는 것이 없으면: 덮음이 온전하면 실패, 장벽 뒤에 아무것도 보지 못했으면(항목도 워터마크도 없다) 판정 불가(표본 없음), 그 밖은 판정 불가(관측 공백).
- E7. `never`: 안에 든 첫 맞는 항목에서 실패. 걸치는 맞는 항목은 판정 불가(가장자리에 걸침). `je`에서 덮음이 온전하면 통과, 아니면 E6처럼 판정 불가. 계획의 관찰자가 "자극 미확인"(`Observer::stimulus_unconfirmed`, `hbs_plan.md` 3.6절)을 지니면, 통과한 `never`(와 감시의 통과한 부재)의 판정 줄에 주석 `stimulus_unconfirmed`를 단다(`VerdictNote`). 엔진은 그 깃발을 이끌어 내지 않는다.
- E8. 출처가 알 수 없음이나 지령(미확인)인 항목(`Origin::is_weak`)이 그 줄을 정할 것이면 판정 불가(약한 근거)다(설계 6.7절). 맞지 않는 약한 항목은 아무것도 정하지 않는다.
  - **FX-ENG4(FR 판정 96, D-3을 사건 줄에 넓힘).** `expect`에서는 약한 맞는 항목이 줄을 끝내지 않는다. 그 필드가 선언한 "모름" 낱말의 항목과 약한 근거의 오른쪽(X3)을 지닌 줄의 항목도 같다: 참도 거짓도 아니다. 그 뒤의 강한 맞는 항목이 안에 들면 통과다(그 항목의 순간에). `je`까지 강한 맞음이 없고 그런 항목이 안에 들거나 걸쳤으면, 덮음이 온전할 때 판정 불가(약한 근거)이고 `origin`은 마지막 그런 항목의 출처(X3면 오른쪽의 출처)다. 덮음이 온전하지 않으면 E6대로 판정 불가(관측 공백)다(폴링 줄처럼 공백이 먼저). 창이 열리기 전에 온 그런 항목(16.27절의 3)도 창이 그 순간에 열리면 센다. `never`와 사건 감시는 지금처럼 그 항목에서 판정 불가다.
- E9. 사건 읽기의 `always`와 `expect … for`는 엔진에 오지 않는다(계획의 오류, 설계 6.6절). 엔진에는 그 길이 없다.
- E10. 창은 그 줄이 모두 판정되면 끝나고, `full`이면 `je`에 끝난다(설계 6.5절). V3로, 마지막 줄을 정한 사건은 창을 그 사건의 순간에 끝낸다.

**이름 붙은 예외(8절의 7, 계획 3.4절).** E3이 항목이 알린 이른 쪽 경계를 쓰는 것과 B16 (a)가 실행 시계의 `through_ns`를 워터마크로 세는 것은 시뮬레이션 실행에서만 선다. 가상 시간이 `sim.advance`로 엔진의 것이기 때문이다. 다른 대상에서는 E3의 `e`가 장벽의 끝이고 어댑터의 워터마크를 세지 않는다. 다만 지연 없는 창(`[s, d + T]`)의 줄이 그 동작을 보낸 뒤에 받은 항목은 `e`가 보낸 순간이다(FX-END, 「FX-BENCH의 요청에 대한 판정」 3): 창이 열렸으면 그 `js`(= `s`, 동작 줄의 `t`의 시작), 열리기 전이면 엔진이 그 동작을 보낸 순간(D-2의 `counted_from_send`). 보낸 뒤에 받은 항목만 그 창의 증거다. 보내기 전에 받은 항목은 지금처럼 장벽의 끝이다: 창보다 앞이거나 `js`에 걸친다. 전에는 이 경우에도 `e`가 장벽의 끝이라, 동작을 보내기 전의 시각인 그 끝 때문에 항목이 늘 `js`에 걸쳤고 공통 계수기가 검증되지 않은 벤치에서는 사건 `expect`가 통과할 수 없었다. 시험: `tests/stage_three/fx_end.rs`의 `an_event_received_after_the_send_is_evidence_from_the_send`, `an_event_received_before_the_send_is_no_evidence_of_its_window`, `hbs_cli`의 `fx_bench::an_event_that_decides_the_window_ends_it_on_a_bench`(실제 드라이버, 통과로 바뀜). 어댑터의 시각을 엔진 시계로 옮기는 것은 계약 32다. 그래서 묶음 B와 함께 얼어붙은 뜻이 어댑터가 자기 시각으로 판정을 정하게 하지 않는다. 그 대응이 없는 것은 묶음 B 동결의 이름 붙인 한계 2다(`hbs_wire.md` 14.1절).

### 16.5 레벨 관측의 더함 (부록 C 2.7절)

레벨은 2단계에서도 폴링으로 본다. 스트림으로 하는 레벨 판정(`telemetry`)은 이 단계에 없다(OD-56 (a)). 레벨 스트림의 소비자가 없는 것은 묶음 B 동결의 이름 붙인 한계 1이고 닫는 것은 계약 32다(`hbs_wire.md` 14.1절).

- L1. 레벨의 `never`: 안의 표본이 맞으면 그 자리에서 실패. 끝에서는 `always`의 규칙으로 통과(덮음이 온전하고 표본이 둘 이상), 판정 불가의 경우도 같다(5.3절).
- L2. `expect C for D`: 엔진은 잇단 표본의 줄 가운데 모두 맞고, 저마다 앞의 표본에서 `p`보다 늦지 않게 물었고, 첫 표본의 증거 시작과 마지막 표본의 증거 끝이 `D` 이상 떨어지고, `[js, je]` 안에 드는 첫 줄을 찾는다. 그런 줄의 마지막 표본에서 통과. `je`까지 없으면 덮음이 온전할 때 실패다. `je`에 닿은 맞는 줄이 `D`보다 짧으면 실패다(지속이 들어가지 못했다). `D`가 `p`보다 짧아 표본 하나뿐인 줄은 판정 불가(표본 부족)다(설계 6.5절 "그 길이를 덮는 표본이 둘 이상"). 표본 하나의 교환 구간이 `D` 이상이어도 그 줄은 통과가 아니다: 다음 표본이 이어 붙으면 그 표본에서 통과하고, `je`까지 그런 줄이 없으면 판정 불가(표본 부족)다(꾸러미 S2-C 결정 47절의 F9, 16.32절의 5).
- L3. 지연 창: 첫 표본은 `d + D`에 묻고, 덮음은 `js` = `d + D`부터 센다.
- L4. 인자가 있는 읽기(`read32 addr=…`, `var name=…`)는 그 인자를 `device.invoke`의 `args`에 실어 읽는다. 기록의 `read` 줄은 그 인자를 `args`에 적는다(`hbs_record.md` 4.2절).
- L5. 레벨 읽기의 값이 그 필드가 선언한 "모름" 낱말(`ReadingField::not_known`, `hbs_catalog.md` 16.8절)이면 그 값 위의 조건은 참도 거짓도 아니다: 그 줄은 판정 불가(약한 근거)다. 엔진이 조건을 평가하는 모든 자리가 이 규칙을 따른다: 판정(이 절과 16.4절), 감시(16.7절), `wait until`과 창 안의 `let`(16.8절), 가드의 신원 점검(16.11절의 7), 끝 상태표(16.12절). 선언하지 않은 낱말은 그냥 낱말이다(1단계의 `unknown`, OD-44).

판정 줄의 꼴은 16.13절이다.

### 16.6 창 여럿과 그 차례 (부록 C 2.8절)

- W1. 한 동작 아래의 창은 모두 그 동작을 보내기 전에 무장하고 함께 돈다. 다음 노드는 모두 끝난 뒤에 돈다(설계 6.5절).
- W2. 열린 모든 창과 감시의 표본 순간과 스트림 입력은 시간 차례로 다룬다. 한 순간에서는 스트림 입력이 먼저다(시간 답보다 먼저 왔다, V5). 그다음 표본을 줄 순서로 읽는다. 이것이 기준 기록의 차례를 정한다.
- 폴링 관측자가 여럿이면 줄마다 자기 폴 주기의 순간을 갖고, 합친 순간을 5.3절대로 찾아간다. 계획의 `effective_period`(`hbs_plan.md` 3.6절)는 계획의 추정이고, 엔진은 그것으로 표본 순간을 정하지 않는다.

### 16.7 `watch` (부록 C 2.9절)

- T1. 감시는 테스트의 `setup` 뒤에 무장하고 `teardown` 앞에 푼다(설계 6.6절). 사건 감시는 구독하고 무장할 때 장벽을 둔다. 레벨 감시는 무장할 때와 그 뒤 `p`마다 표본을 읽고(읽기의 원인은 `watch`), 호출이 걸려 있는 동안 지난 순간은 건너뛰지 않고 늦게 찾아간다(5.3절). 시뮬레이션 실행의 멈춤 동안에는 새 표본을 읽지 않는다(17.8.2절).
- T2. 위반(`never`가 맞음, `always`의 표본이 맞지 않음): 위반의 순간을 담은 판정 실패, 본문이 멈추고, 남은 판정 줄은 미평가(앞의 실패), `teardown`이 돈다. `on fail continue`에서도 그렇다(설계 6.7절 "오류와 `watch` 위반은 언제나 정리로 간다"). 흐름 낱말은 `stopped_on_watch`다. 같은 순간에 창 줄의 실패가 기다리고 있어도 그렇다: `on fail continue`의 실패는 그 step만 멈추므로, 같은 순간의 위반(과 오류)이 본문을 멈추고 흐름과 미평가의 이유를 정한다. `on fail stop`이면 먼저 온 것이 정한다(5.5절, 16.32절의 1). 감시를 무장하는 동안 온 항목이 정한 위반은 본문의 첫 노드 앞에서 본문을 멈춘다(16.32절의 4).
- T3. 위반 없이 풀 때: 푸는 순간까지의 덮음이 온전하면 통과(사건은 푸는 순간을 `je`로 한 E5, 닫는 `Effect::Mark` 하나 뒤에. 레벨은 1단계의 덮음 규칙과 표본 둘 이상), 아니면 그 이유와 함께 판정 불가다.
- T4. 무장한 관찰자가 없는 동안 오는 스트림 자료는 기록되고 증거가 아니다(설계 8장이 일시 정지에 대해 말한 것이 창 사이에도 선다).
- 판정 줄의 모드는 `watch_always`와 `watch_never`이고 `window`는 [무장, 풀거나 위반한 순간]이다(16.13절).

### 16.8 `let`과 `wait until` (부록 C 2.10절)

- X1. 창 밖의 `let`: 읽기 하나(원인 `let`). 값은 출처, 증거, 읽기와 함께 `let` 줄에 기록된다. `done`으로 끝나지 않은 읽기는 문맥대로 오류다(설계 6.6절 "읽지 못하면 오류").
- X2. 창 안의 `let`: 안의 첫 표본(레벨)이나 거르개를 지난 안의 첫 항목(사건). `je`까지 값이 없으면 모드 `let`의 판정 줄: 덮음이 온전하면 실패, 아니면 판정 불가. 값을 얻은 `let`은 판정 줄을 쓰지 않고 검사가 아니다: `let` 줄만 있는 테스트는 판정 없음이다(설계 6.4절, 6.7절).
- X3. 뒤의 `$name`은 기록된 값을 그 단위와 출처와 함께 읽는다. 오른쪽이 약한 출처의 `let`에서 온 조건은 판정 불가(약한 근거)다. 값을 내지 못한 `let`의 `$name`을 읽는 줄은 그것을 멈춘 것에 따라 미평가(앞의 실패)나 오류다. `on fail continue`에서도 엔진은 값을 대신 넣지 않는다. 멈춤이 돌지 않게 한 `let`도 값을 내지 못한 것이고, 그 멈춤에 따른다: 실패나 위반의 멈춤(`on fail continue`의 step 멈춤 포함)이면 미평가(앞의 실패), 오류의 멈춤이면 오류다(16.32절의 3).
- X4. `wait until C timeout D`: 그 줄과 그 뒤 `p`마다 표본을 읽는다(원인 `wait_until`). 첫 맞는 표본에서 나아가고 `wait` 줄을 쓴다(`until` = `met`, `late`가 없다: 그 줄에서 그 표본까지는 늦음이 아니다). 약한 표본은 대기를 끝내지 않는다. 기한에 닿으면 모드 `wait_until`의 판정 줄: 실패(설계 6.6절. FX-ENG2, 판단 D-2: 덮음이 온전하지 않아도 실패다, 5.3.1절). 맞은 대기는 검사가 아니다.

### 16.9 범위, 흐름, 선택 (부록 C 2.11절)
벤치 실행에서 고른 계획의 roles_to_open이 비면 잠금·장비 열기·어댑터 시작 전에 사전 점검이 거부한다(판정 47).

- **반복 변수의 출처(P3-AGG).** `for each`의 값이 이름(`$x`)이면 그 회차의 변수는 그 이름의 출처, 「모름」, 계산의 근원, 표본 잃음을 그대로 지닌다(X3). 계획이 적은 값에는 없다.
- S1. `enter`와 `leave`는 파일 `setup`, 파일 `teardown`, 테스트, `step`, `repeat`와 `for each`의 회차, `call`마다 쓴다(`hbs_record.md` 4.2절의 `scope`). 회차의 `enter`는 차례, 회차 수(알 때), 반복 변수를 지닌다. 엔진은 회차의 단계 경로에서 그 줄의 경로 바로 뒤에 `iter:<i>`를 넣는다(`hbs_plan.md` 3절).
- S2. `on fail stop`과 `continue`, 단계 수준의 미평가는 설계 6.7절대로다. 부모는 가장 무거운 자식을 갖는다. 그것은 fold가 하고 엔진은 줄만 쓴다(`hbs_record.md` 6.5절).
- S3. 파일 `setup`이 실패하면 파일 `teardown`이 돈다. 그 파일의 고른 테스트마다 흐름 `file_setup_failed`의 `enter`와 `leave`가 오고 그 사이에 줄이 없다. fold가 저마다 오류("파일 준비 실패")로 접는다.
- S4. `duts`나 `needs`로 건너뛴 테스트(`PlanTest::skip`)는 흐름 `skipped`와 그 이유(`not_applicable`, `feature_missing`)의 `enter`와 `leave`를 받는다. 그 무엇도 돌지 않고 그 `setup`도 돌지 않는다. 파일의 고른 테스트가 모두 건너뛰면 그 파일의 `setup`과 `teardown`도 돌지 않는다.
- S5. 파일 `setup`의 자원은 파일 범위의 것이고 테스트를 넘어 남는다(설계 6.7절).
- S6. `teardown` 전체의 기한은 정하지 않는다(OD-59: 계약 32). 호출마다 자기 기한이 있다.
- **여러 파일(OD-66 (a)).** 실행 하나는 계획 하나(`build_run`)이고, 파일 범위를 인자의 차례로 돈다. 열기, 안전 계획 저장, 끝 안전화는 실행에 한 번이다.
- **선택이 뺀 테스트(OD-66 (a)).** 엔진은 고른 테스트만 돌고, 고르지 않은 테스트는 기록에 줄이 없다(머리의 `selection`이 선택을 쓴 그대로 지닌다, `hbs_record.md` 4.2절). 고른 테스트의 목록은 사전 점검이 내고(`Preflight::selected`, 건너뛴 테스트도 든다), 호출자가 `RunnablePlan::with_selected`로 실어 엔진에 준다(계약 25, `hbs_plan.md` 6.1절, 행 j0). 엔진은 `RunnablePlan::selected`만 본다: 선택을 다시 풀지 않는다.
- **열지 않는 역할(행 j0, 꾸러미 S2-C 결정 34절의 3).** 실행은 계획의 역할 가운데, 실행이 돌지 않는 부분만 쓰는 역할을 열지 않는다. 돌지 않는 부분은 선택이 뺀 테스트와, 고른 테스트가 없는 파일의 `setup`과 `teardown`이다. 고른 테스트가 쓰는 역할(건너뛴 테스트도 고른 것이다), 도는 파일 범위가 쓰는 역할, 아무 줄도 쓰지 않는 역할(1단계처럼 연다)은 연다. 쓰는 것은 줄이 그 역할을 부르는 것이다: 동작, 관찰과 창의 읽기, `let`, `wait until`, `start`, 그룹 호출의 역할 묶음, 감시, 그리고 도는 부분에 신원을 읽는 호출(16.11절의 7: `destructive` 동작, 또는 `destructive`인 안전 동작으로 놓는 보유를 잡는 쌍의 동작)이 있으면 `[identify]`의 조건이 읽는 역할. 그 목록은 `roles_to_open(plan, registry, dut)`이 계획의 차례로 준다: 동작이 `destructive`인지는 그 역할의 타입과 위치(`effect_of`)가, 조건은 실행의 프로필이 말하므로 엔진에 주는 레지스트리와 프로필을 받는다(꾸러미 S2-N14 수정 회차, 꾸러미 S2-C 결정 47절의 C4). 도는 부분은 위의 "쓰는" 부분과 같다(건너뛴 테스트도 고른 것이다). 그 함수는 `Engine::new`의 맞춤을 그대로 하므로, 엔진이 받지 않을 계획에는 같은 오류로 답한다. 호스트는 그것을 그 차례로 열고(`hbs_cli.md` 20.7절), `Started`의 역할은 그 목록이어야 한다(4.4절의 규칙: 계획의 역할 대신 이 목록). 저장하는 안전 계획과 끝 안전화는 연 역할만 다룬다. 그래서 `pair`(`--tag pair`)는 `Console open`만 쓰는 `uart`를 열지 않고, 기록에 그 역할의 `safe_plan`, `safe`, `end_state`가 없다.
- **고른 테스트가 없는 파일(행 j0, 결정 34절의 3).** 그 파일은 아무것도 돌지 않는다: 파일 `setup`과 `teardown`도 돌지 않고 그 파일의 줄은 기록에 하나도 없다(파일 범위의 `enter`도 없다). 선택이 뺀 테스트와 같다. 기록은 머리의 `selection`과 `inputs`의 그 파일(`test`)로 그것을 보인다: 파일이 실행의 입력이었고 선택이 그 테스트를 고르지 않았다. 고른 테스트가 모두 건너뛴 파일은 S4대로 테스트마다 건너뜀의 `enter`와 `leave`가 있고 파일 범위는 돌지 않는다.

### 16.10 보유와 범위의 해제 (부록 C 2.12절)

- H1. 보유는 (역할, 채널)에 생긴다. 타입이 상태 쌍(`pair`)으로 선언한 동작 가운데 역할의 안전 동작이 아닌 것이 쌍의 보유를 만들고, 역할의 안전 동작이 그것을 끝낸다(`hbs_catalog.md` 16.3절). `start … as h`가 핸들 `h`를 만들고 `stop h`가 끝낸다. 어느 동작이 잡는지는 선언(쌍의 소속)과 선언된 안전 동작에서만 온다. 효과 등급이나 동작의 이름에서 읽지 않는다. 같은 (역할, 채널, 쌍)의 보유는 하나이고, 다시 잡으면 그 보유가 가장 새것이 된다.
- 보유는 그것을 만든 동작이 선 범위의 것이다: 파일 `setup`에서 만든 것은 파일 범위, 테스트의 `setup`, 본문, `teardown`에서 만든 것은 그 테스트(S5).
- H2. 범위의 끝(테스트: `teardown` 뒤, 파일: 파일 `teardown` 뒤)에 엔진은 그 범위가 아직 쥔 것을 새것부터 놓는다: 쌍의 보유는 역할의 안전 동작으로(가드를 지난다), 핸들은 그 `stop`으로. 놓을 때마다 `release` = `engine`으로 기록되고(`ActionEvent::engine_release`, `ResourceEvent::engine_release`), fold가 그 테스트나 파일에 `engine_released`를 세운다(설계 6.7절 "엔진이 해제"를 경고로). `done`으로 끝나지 않은 놓기는 정리 실패다.
  - **해제 줄의 단계와 자리**(기준 기록이 답이다, 꾸러미 S2-C 결정 41절의 3 (b)와 47절의 C1). 쌍을 놓는 동작 줄의 단계는 그 범위의 단계다: 테스트는 테스트의 단계(`a_peer_faults`, `suite`), 파일 범위는 그 줄이 서는 파일 범위 부분의 단계(파일 `teardown` 안이면 그 첫 줄의 단계). 핸들을 놓는 `resource` 줄에는 단계가 없다(`variants.lines`의 `n` 53, `hbs_record.md` 4.2절). 해제는 그 범위의 `leave` 바로 앞에 온다(`hbs_record.md` 16.5절의 읽기 8): 테스트는 `teardown` 뒤 테스트의 `leave` 앞, 파일 범위는 파일 `teardown` 범위 안 그 `leave` 앞이다. `teardown`이 없는 파일은 마지막 테스트 뒤, `teardown`이 설 자리에 열린 범위 밖으로 쓰고 동작 줄의 단계는 파일 `setup`의 단계다: 그런 파일에는 테스트 뒤에 열린 파일 범위가 없다(기록의 파일 범위는 `file_setup`과 `file_teardown`뿐이다). 결정 47절의 C1이 이 자리를 받아들여 결정 41절의 3 (a)("파일 범위 안, 그 `leave` 바로 앞")를 이것으로 고쳤다. fold는 그 해제를 단계가 가리키는 파일 범위의 것으로, 단계 없는 `resource`는 마지막으로 나간 파일 범위의 것으로 접는다(`hbs_record.md` 14절의 49).
- H3. `done`으로 끝나지 않은 `start`의 핸들은 시작하지 않은 것으로 기록된다. 그 뒤의 `stop h`와 `attach h`는 결과 `not_started`의 `resource` 줄을 쓰고 실행은 이어진다(설계 6.6절).
- H4. 잡기는 그 스트림의 항목을 시작부터 멈춤까지, 오는 대로 첨부 파일 하나에 쓴다(`Effect::Capture`, OD-P-8 (a)). `attach h`는 그 파일을 결과에 넣는 줄을 더한다. 엔진 쪽의 항목당 비용은 상수이고 끝까지 메모리에 쌓는 것이 없다.
- H5. 실행 끝의 안전화(16.12절)는 모든 범위의 해제 뒤에 온다.
- **안전 동작이 아닌 동작이 켠 것(꾸러미 S2-C 결정 25절의 F2).** 어느 쌍에도 들지 않는 energize 동작이 켠 상태는 보유가 아니다. std 팩에서 그런 동작은 `debugger.power_on`(그룹 `target_power`) 하나다(`hbs_catalog.md` 16.3절). 그 상태를 끝내는 동작을 어느 선언도 말하지 않고, 엔진은 동작의 이름(`power_off`)에서 짐작하지 않는다(정직성 규칙 1). 그래서 범위의 해제도 끝 안전화도 그것을 내리지 않는다. 이 계약은 그것을 내리는 규칙을 주지 않고, **3단계 안전 관문의 항목**으로 이름 붙인다: "안전 동작이 아닌 동작이 켠 것(디버거의 대상 전원)을 범위 끝과 실행 끝에 내리는 규칙: 그것을 끝내는 동작의 선언과 엔진의 규칙". 그 규칙이 생기거나 그런 동작이 std 팩에서 없어지기 전에는 그 관문을 통과한 것으로 보지 않는다. 2단계에서 그것이 어디에도 닿지 않는 까닭: 실장비 연결과 무장은 그 관문까지 꺼져 있고(AGENTS 3절), `target_power`에는 쌍둥이 항목이 없어 `power_on`을 쓰는 실행은 사전 점검에서 "시뮬레이션할 수 없음"이다(`hbs_catalog.md` 16.3절).

### 16.11 2단계의 가드 (OD-5 (a), OD-67 (a), 부록 C 2.13절)

가드는 여전히 모든 점검을 선언과 연 끝점의 보고에서 가져오고 플러그인 층 아래에 있다(6절, 8절의 3). 무장, 토큰, 벤치 대상은 계약 32다. 아래는 시뮬레이션 대상에서만 선다(관문 전에는 다른 대상이 없다). 이 절의 모든 규칙은 이 문서의 글이고 S2-N14가 고르는 것이 아니다.

**동작 호출의 점검 (6.1절을 넓힌다. 순서대로, 첫 거부가 답이다)**

1. **효과 등급과 대상.** 동작의 효과 등급은 그 역할에 대한 것이다(`DeviceType::effect_of(동작, 역할의 위치)`, `hbs_catalog.md` 16.2절). `observe`, `setpoint`, `stimulate`, `energize`, `de_energize`는 허용한다. `unguarded`는 프로필의 `allow_unguarded`가 그 동작(`<역할>.<동작>`, 벤더 동작이면 `<역할>.<벤더>.<동작>`)을 들 때만 지나고, 아니면 `effect_refused`다. `destructive`는 프로필에 `[identify]`가 있을 때만 지나고(5번과 7번이 마저 본다), 없으면 1단계처럼 `effect_refused`다. 쪽을 모르는 동작(`effect_of`가 `None`)을 부르는 계획은 `Engine::new`의 맞춤이 받지 않는다(`ContextMismatch`).
2. **그룹.** 동작이 능력 그룹에 들면(`Verb::group`) 그 그룹이 그 역할의 `OpenedRole::groups`에 있어야 한다. 없으면 거부("그룹 없음")이고 호출이 없다. 사전 점검은 이것을 알 수 없다: 아무것도 열지 않았다(설계 7장).
3. **묶음.** 6.1절의 2 그대로(`limit_unbound`). 정격은 묶음이 아니다: 정격만 있고 묶음이 없는 한계 종류는 `limit_unbound`다(ADR 0021: 기본값은 없다).
4. **인자의 선언된 값과 실제 한계.** 먼저(꾸러미 S2-N14 수정 회차, 꾸러미 S2-C 결정 47절의 C9와 F1) 인자마다 그 값이 매개변수가 선언한 값인지 본다: 선언된 타입(차원이 맞는 양, 정수, 참거짓, 글, 열거의 낱말, 바이트, 주소, 경로(이미지도 경로다), 실행 프로필에서 그 타입 이름의 역할, 단위)이고 선언된 범위(`Param::range`, 양 끝 포함) 안이다. 범위의 끝과 견줄 수 없는 값(다른 차원, 다른 종류)은 안이 아니다. 아닌 인자를 인자 차례로 모두 모아 `arg_unfit`(항목 {`from`: `arg:<이름>`, `got`: 보내려던 값})이고 깎지 않는다. 이 점검은 값이 어디서 왔든 선다: 실행이 채운 이름(`let`의 값)은 실행 때에야 값을 알고(계획기의 `range-exceeded`는 "슬롯의 값은 실행 때의 일"이라 적었다), 다른 선언으로 지은 계획은 선언과 다른 타입의 값을 지닐 수 있다(3절). 그래서 5번의 영역이 보는 주소 인자와 이미지 인자는 언제나 그 타입의 값이다: 주소가 아닌 값의 `address` 인자나 경로가 아닌 값의 `image` 인자는 영역을 보지 않은 채 지나지 않고 여기서 거부된다(한계 점검의 `incomparable`과 같은 꼴, fail-closed). 그다음 한계가 붙은 인자마다 실제 한계는 역할의 묶음이고, 연 끝점이 그 한계 종류의 정격을 알렸으면 `hbs_bench::intersect(묶음, None, 정격)`이 준 `Covered`의 실제 한계다(`hbs_bench.md` 21절). 값은 6.1절 3번의 표로 실제 한계에 댄다. 최대를 정격이 정했으면(`max_from` = `Rating`) `above_max` 항목의 `limit`은 `rating`이고 `bound`는 정격의 최대다(`hbs_bench.md` 21절의 마지막). 하한 미만 노트의 `bound`는 실제 최소이고 `limit`은 실제 한계의 `min_origin`이다. `intersect`가 `Err(Compare)`이면 그 인자는 `incomparable`로 거부된다: 실제 한계를 구할 수 없다. 가드는 `nominal`을 주지 않는다: 장비가 레일의 정격 값에 닿는지(`Short`)는 사전 점검의 일이다(설계 3장). 넘는 호출은 거부이고 깎지 않는다.
5. **영역(`destructive` 동작만).** 그 동작의 인자 가운데 타입이 `address`인 것마다 그 주소가, 타입이 `image`인 것마다 그 이미지의 구간마다가 역할의 `flash_regions` 가운데 하나 안에 통째로 들어야 한다(`AddressRange`, 양 끝 포함). 이미지 인자의 값(경로 값)은 프로필의 `[image]` 항목 가운데 쓴 경로가 그 값과 같은 첫 항목으로, 그 이름의 사실을 `RunnablePlan::images`에서 찾는다. 그런 항목이나 사실이 없거나 사실이 `Present`가 아니면 거부다(설계 7장 "읽지 못하는 형식은 거부한다"). 사실이 `Present`인데 구간이 하나도 없으면(끝 레코드만 있는 Intel HEX, 파일 크기가 0보다 큰 `PT_LOAD`가 없는 ELF) 그것도 거부다: `image_unavailable`, 원인 `no_segments`. 구간이 없는 이미지는 영역 안임을 보이는 것이 없으므로 영역 점검을 참으로 지나지 않는다(fail-closed, 단계 전체 검토의 safety-1, 꾸러미 S2-R 판정). 그런 `load`도 장비에서는 지우기 같은 쓰기를 할 수 있고, 선언은 그것을 말하지 않는다. 영역이 없는 역할의 그런 동작도 거부다: 주소와 구간은 어느 영역에도 들지 않고(`outside_region`), 구간이 없는 이미지는 위의 `no_segments`다. 사전 점검도 같은 규칙이다(`hbs_plan.md` 6.2절의 `ImageNoSegments`). `address`와 `image` 인자가 없는 `destructive` 동작(`debugger.write_reg`)에는 이 점검이 없다. 선언은 쓰기의 너비를 말하지 않으므로(`write32`가 몇 바이트를 쓰는지), 가드는 주어진 주소 하나를 본다: 쓰기 전체가 영역 안인지는 보지 않는다(16.17절, 16.18절).
6. **사전 조건 읽기.** 6.1절의 4와 6.2절 그대로이고, 필드는 4번의 실제 한계에 댄다.
7. **신원(`destructive` 동작만, OD-67 (a)).** 신원을 읽는 호출은 `destructive` 동작의 호출이고, 범위 끝의 해제(H2)도 가드의 같은 점검을 지나므로 역할의 안전 동작이 그 역할에 `destructive`이면 그 해제도 그렇다(단계 전체 검토의 safety-2: 복호기는 안전 동작의 등급을 막지 않는다). 실행의 신원이 아직 확인되지 않았으면, 그 호출 바로 앞에 프로필 `[identify]`의 조건마다 파일 차례로 읽기 하나(가드의 호출, 등급 `observe`, 단계는 그 동작의 것, 줄은 동작 줄 앞). 이것이 마지막 점검이다: 보내는 점검 가운데 그것만이 `destructive` 동작에만 묶인다. 모든 조건을 읽은 뒤 조건마다 아래 셋 가운데 하나로 가르고, 답은 이 차례다: 틀린 조건이 하나라도 있으면 불일치, 아니면 보이지 못한 조건이 하나라도 있으면 확인 불가, 아니면 확인. 결과:
   - 모든 조건이 맞음(`done`, 선언한 출처, 조건이 참): 신원이 실행 내내 확인되고 호출이 나간다. 뒤의 `destructive` 호출은 다시 읽지 않는다.
   - 조건 하나라도 틀림(`done`, 선언한 출처, 조건이 거짓): "신원 불일치". 그 앞이나 뒤의 조건이 일치를 보이지 못했어도 그렇다: 알려진 틀린 값 하나가 다른 보드임을 보였고, 보이지 못한 조건은 그것을 지우지 못한다(꾸러미 S2-C 결정 39절이 받아들인 검토의 F7). 그 호출은 거부되고, 기록이 파일 차례로 첫 틀린 조건의 두 값(조건이 기대한 값과 읽은 값)을 지닌다. 실행은 안전화된다: 열린 범위를 안쪽부터 흐름 `stopped_on_error`로 나가고, `teardown`, 파일 `teardown`, 남은 테스트와 파일은 돌지 않으며, 끝 안전화(16.12절)로 간다. 엉뚱한 보드에는 안전 동작과 확인 읽기 말고는 아무것도 가지 않는다(설계 7장 "다르면 그 호출을 거부하고 안전화하며 두 값을 기록한다"). 해제 앞의 불일치도 같다: 해제의 `action` 줄(`release`)이 이 거부이고, 고장 줄, 열린 범위의 `leave`, 끝 안전화가 뒤따른다. 거부된 해제(정리 실패)처럼 다음 해제로 가지 않는다(단계 전체 검토의 safety-2).
   - 묶인 조건이 모자람: 프로필이 `[identify]`를 선언했는데 묶인 조건의 수가 선언한 조건의 수와 다르거나, 읽은 것의 수가 묶인 조건의 수와 다르면 확인이 아니다. 빈 목록을 확인으로 읽지 않는다(fail-closed, 단계 전체 검토의 safety-2). `Engine::new`가 신원을 읽는 호출이 있는 계획의 조건을 모두 묶으므로(아래 "조건의 묶음") 실행은 여기에 닿지 않는다. 닿으면 엔진은 그 동작의 역할로 `ContextMismatch`를 답하고 아무것도 보내지 않는다.
   - 틀린 조건이 없고 읽기 하나라도 일치를 보이지 못함(`done`이 아님, 가드가 거부한 읽기, 필드 없음, 선언된 "모름" 낱말(L5), 약한 출처(`Origin::is_weak`), 견줄 수 없는 값): "신원 확인 불가"와 파일 차례로 첫 그런 조건의 원인. 그 호출은 거부되고 `destructive`의 무엇도 보내지 않는다. 신원은 확인되지 않은 채로 남아, 뒤의 `destructive` 호출이 다시 읽는다. 실행은 문맥대로 이어진다(5.5절, 거부).
   - `[identify]`가 없는 프로필: 1번에서 `effect_refused`(1단계 그대로).
   - 열기 답의 불투명한 `identity`는 쓰지 않는다(계약 31, 32를 위해 열어 둔다).
   - 조건의 묶음: `Engine::new`가, 계획에 신원을 읽는 호출이 있을 때(`destructive` 동작, 또는 `destructive`인 안전 동작으로 놓는 보유를 잡는 쌍의 동작: `hbs_plan::needs_identity`), `[identify]`의 조건마다 왼쪽이 계획의 역할의 레벨 읽기이고 인자가 그 읽기의 매개변수에 맞으며 비교 값이 그 필드의 타입에 묶이는지 본다(3절의 확인 조건처럼). 묶이지 않으면 그 조건의 역할로 `ContextMismatch`다(왼쪽이 역할을 부르지 않으면 계획의 첫 역할). 묶는 규칙은 하나이고 계획기의 것이다(`hbs_plan::identity_check`, `hbs_plan.md` 6.4절, 단계 전체 검토의 e2e-1): 사전 점검이 같은 함수로 묶고 묶이지 않는 조건마다 `identify-unbound`로 실행을 거절하므로(시뮬레이터를 띄우기 전, `hbs_plan.md` 6.2절), 사전 점검을 지난 계획에서 엔진은 이 `ContextMismatch`를 내지 않는다. 값은 줄의 글자 값처럼 묶인다(`hbs_plan.md` 3.3절). 같은 매개변수를 두 번 쓴 조건은 묶이지 않는다. 묶은 조건의 읽기 인자는 조건이 쓴 인자에, 조건이 쓰지 않은 매개변수마다 그 읽기의 타입이 선언한 기본값을 선언 차례로 더한 것이다. 계획의 결합이 줄의 인자를 채우는 규칙과 같고(`hbs_plan.md` 3.4절, 꾸러미 S2-C 결정 23절의 7), 세계는 채우지 않는다. 신원 읽기의 `read` 줄의 `args`가 그 값을 적는다(`s2_flash`의 `probe.read32`: 조건이 쓴 `addr`, 그 뒤에 기본값 `mask`. `hbs_record.md` 16.5절의 읽기 12, 꾸러미 S2-C 결정 39절이 받아들인 검토의 F35). 기본값이 없는 매개변수를 조건이 쓰지 않으면 인자가 그 읽기의 매개변수에 맞지 않는 것이다(위의 `ContextMismatch`).

- **읽기 호출.** 2단계의 읽기(창의 표본, 창 밖 `expect`, 감시, `let`, `wait until`, 확인 읽기, 사전 조건, 신원)는 등급 `observe`다. 가드는 1단계처럼 그 읽기가 타입의 레벨 읽기인지 보고(3절), 더해 2번의 그룹과 4번의 선언된 값을 본다. 읽기 인자에 한계가 붙었으면(std 팩에는 없다) 3번과 4번의 한계를 본다. 읽기는 쓰지 않으므로 5번은 없다.
- **구독**(꾸러미 S2-N14 수정 회차, 꾸러미 S2-C 결정 47절의 C5). 구독(사건 읽기의 관찰자, 감시, 창 안 `let`, `start`의 스트림)은 호출이 아니지만(`CheckedCall`이 없다) 호출처럼 2번의 그룹 점검을 지난다: 열린 끝점이 알리지 않은 그룹의 멤버(사건 읽기나 스트림의 `group`)는 구독하지 않는다. 그 구독은 호스트에게 묻지 않고(`Effect::Subscribe`가 없다), `subscribe` 줄이 `t`와 `clock` 없이 결과 `not_sent`와 자세한 것 {`kind`: `group_not_offered`, `text`: 그 그룹}으로 그것을 말한다(`hbs_record.md` 5.4절). 그 스트림 번호는 쓰인다(B8의 보내지 않은 구독처럼). 그 구독은 `done`으로 끝나지 않은 구독이다: 그 관찰자는 E2대로 곧바로 판정 불가(관측 공백)이고, 그 스트림의 `start`는 그 자세한 것으로 실패한다(H3). C7 동안(S2-N16b 앞) 제품 길의 열기는 그룹을 비웠으므로, 제품 길에서는 그룹 멤버의 구독을 묻지 않았다(더 엄격한 쪽, 결정 39절의 9와 같다). S2-N16b부터 제품 길의 열기는 열기 답의 그룹을 엔진에 준다(`hbs_cli`의 `reply::opened`, `hbs_cli.md` 11.3절).
- **엔진이 낸 호출도 지난다.** 범위의 해제(H2), 감시의 표본, `let`과 `wait until`의 읽기, 신원 읽기는 모두 가드를 지난다(HB-11).
- **값.** 가드가 보는 값은 보내는 값이다: 쓴 그대로(`PlanValue::Literal`), 프로필의 값(`Dut`의 `value`), 타입이나 그룹이 선언한 기본값(`Default`, 꾸러미 S2-C 결정 23절의 7: 계획의 결합이 채우고 세계는 채우지 않는다), 실행이 채운 이름의 값(`Slot`: `let`과 반복 변수). 동작 줄과 읽기 줄의 `args`가 그 값을 적는다(L4). 값을 얻지 못한 이름을 쓰는 줄은 X3대로이고 가드에 가지 않는다. 가드는 이 모든 값을 4번에서 그 매개변수의 선언된 타입과 범위에 댄다.
- **인자가 아닌 자리의 실행 때 값**(꾸러미 S2-N14 수정 회차, 꾸러미 S2-C 결정 47절의 C9, F4, F7). 이름의 값이 호출의 인자가 아닌 자리에 오면 그 자리가 받는 값인지는 노드가 시작할 때 엔진이 본다. `repeat $n`의 회차는 0부터 `MAX_REPEAT`(계획기의 상한, `hbs_plan.md`의 `repeat-limit`)까지의 정수이고, 시간(`wait $d`, `within $t`의 길이와 지연, `for $d`, `timeout $t`)은 0부터 `u64` ns까지의 ns 정수배다(`Quantity::to_nanos`). 아니면 그 노드의 오류다: 값을 내지 못한 이름의 오류(X3, 16.25절의 8)와 같은 꼴로, 노드의 판정 줄은 오류이고 노드는 문맥의 오류다(본문과 `setup`은 `stopped_on_error`로 멈추고 `teardown`은 이어간다). 0회차나 상한, 0 ns로 바꾸지 않는다. 창이 있는 노드는 그 창의 모든 시간을 보내기 전에 본다: 창을 판정할 수 없는 동작은 보내지 않는다. 판정 줄이 없는 노드(`wait`, 반복)는 그 원인을 적는 줄이 없다: 기록에는 그 값을 채운 `let` 줄의 값과 흐름 `stopped_on_error`가 남는다(16.26절의 요청 2와 같은 빈자리, 16.31절의 요청). 이것은 2단계의 한계이고 묶음 B 동결의 이름 붙인 한계 9다: 닫는 것은 3단계 기록 계약이다(꾸러미 S2-C 결정 49절의 2, `hbs_record.md` 19.4절, `hbs_wire.md` 14.1절).
- **거부의 기록**(기록의 철자는 계약 29c, `hbs_record.md` 18절, 행 j0). 가드의 거부는 1단계처럼 결과 `refused`의 `action` 줄이다(5.6절). 1번(`effect_refused`), 3번(`limit_unbound`), 4번(`limit_refused`), 6번(`precondition_unverified`)은 1단계의 철자 그대로다. 2번은 `group_not_offered`(멤버 `group`: 그 멤버의 그룹), 4번의 선언된 값은 `arg_unfit`(멤버 `refusal`: 인자마다 {`from`, `got`}, 꾸러미 S2-N14 수정 회차), 5번은 `outside_region`(멤버 `region`: 영역 밖의 주소나 이미지 구간마다 {`from`, `first`, `last`}, 인자 차례 그다음 구간 차례)과 `image_unavailable`(멤버 `image` {`from`, `name`?, `cause`}, `cause`는 `no_entry`(쓴 경로의 `[image]` 항목이 없음), `missing`, `unreadable`, `no_segments`(읽었고 구간이 없음, 꾸러미 S2-RF-N 행 r1)), 7번은 `identity_mismatch`(멤버 `identity` {`check`, `field`, `expected`, `got`}: 조건의 자리(1부터), 읽은 필드, 조건이 견주는 값들, 읽은 값)와 `identity_unverified`(멤버 `identity` {`check`, `cause`}, `cause`는 `read_failed`, `read_rejected`, `read_refused`, `read_not_sent`, `read_unknown`, `field_missing`, `not_known`, `origin_weak`, `value_unreadable`)다.
- **읽기의 거부.** 가드가 거부한 읽기(2번의 그룹, 3번과 4번의 인자 한계)는 결과 `refused`의 `read` 줄이다(`ReadEvent::outcome`이 `ActionOutcome::Refused`): `t`, `clock`, `values`, `detail`이 없고 `error`와 그 멤버는 `action` 줄과 같다. 그 읽기는 문맥대로 `done`으로 끝나지 않은 읽기다(5.5절). 그 읽기가 동작의 사전 조건 읽기(6번)이거나 신원 읽기(7번)이면, 그 동작은 `precondition_unverified`나 `identity_unverified`로 거부되고 원인은 `read_refused`다(`PreconditionCause::ReadRefused`, `IdentityCause::ReadRefused`, 6.2절의 표). 장비와 어댑터의 원인(`read_rejected`, `read_not_sent`)으로 쓰지 않는다: 거부한 것은 가드다(꾸러미 S2-C 결정 39절이 받아들인 검토의 F8, `hbs_record.md` 19절).
- **신원 읽기의 줄.** 7번의 읽기는 원인 `identity`의 `read` 줄이고 단계는 그 동작의 것이며 동작 줄 앞에 온다. 조건마다 하나, 파일 차례다. 읽기는 모든 조건에 대해 먼저 하고, 그다음 모든 조건을 가른다(7번의 차례: 틀림이 하나라도 있으면 불일치이고 `identity`의 `check`는 첫 틀린 조건의 자리, 없고 보이지 못함이 있으면 확인 불가이고 `check`는 첫 그런 조건의 자리). 보이지 못한 조건이 틀린 조건 앞에 있어도 답은 불일치다.
- **신원 불일치가 실행을 멈춘 줄.** 불일치로 거부한 `action` 줄 바로 뒤에 고장 줄 `fault`(`kind` `identity_mismatch`, `at`과 `clock`은 엔진 시계, 자세한 것 없음)를 쓴다. 그다음 열린 범위를 안쪽부터 `leave`(흐름 `stopped_on_error`), 그다음 끝 안전화(16.12절), 꼬리다. 남은 테스트와 파일에는 줄이 없다: 고장 줄이 그 까닭을 말하고, 선택이 뺀 테스트(줄이 없지만 고장 줄도 없다)와 갈린다. fold는 그 고장으로 실행을 종료 2로 접는다(`hbs_record.md` 7절의 2).
- 장비 상태 낱말 "신원 불일치", "신원 확인 불가"는 `ux.md` 3절에 있다.

### 16.12 끝 안전화 (부록 C H5를 바꾼다, OD-64 (a), OD-65 (a))

- **차례.** 프로필이 `safe_order`를 선언했으면, 그 목록의 역할 가운데 연 것을 선언한 차례로 먼저, 그다음 나머지 연 역할을 5.7절의 차례(첫 `energize` 호출의 역순, 그다음 연 차례)로 안전하게 한다. 선언하지 않았으면 5.7절 그대로다(설계 7장). 목록에 있고 열지 않은 역할은 건너뛴다. 목록이 빠뜨린 역할의 경고(`safe-order-incomplete`)는 계약 25의 정적 검사다(`hbs_plan.md`).
- **저장하는 안전 계획.** 5.1절의 2에서 역할마다 `StoreSafePlan`을 내는 차례는, `safe_order`가 있으면 그 목록의 연 역할을 선언한 차례로 먼저, 그다음 나머지를 연 차례로다. 저장할 때는 energize의 차례를 아직 모르므로 나머지는 연 차례다. 항목의 `delay_ms`는 그대로 0이다: 장치 사이의 차례를 시작 지연으로 싣는 것은 계약 31, 32다(OD-33). 호스트의 중단 길이 쓰는 차례는 계약 50이다(꾸러미 S1-R의 safety-4).
- **아무것도 보내지 않는 역할(OD-64 (a)).** 위치가 보내는 것이 없는 역할(`RoleSafe::Nothing`, 디버거의 `leave`)과 안전 상태가 없는 타입의 역할(`RoleSafe::NoneDeclared`)의 안전 계획은 항목 없이 저장한다(`entries`가 빈 목록. 그런 위치는 항목을 주지 않는다, `hbs_catalog.md` 16.2절). 끝 안전화에서 그 역할에는 `Safe`도 확인 읽기도 없고 `end_state` 줄도 없다: 끝 상태표에 들지 않는다. 아무것도 지령하지 않았으므로 어느 상태도 주장하지 않는다(정직성 규칙 6). 종료 규칙은 바뀌지 않는다. 안전 계획을 저장한 줄(`safe_plan`)이 그 역할과 선언된 위치를 이유로 말한다(OD-64 (a)): 멤버 `nothing` {`reason`: `position`, `position`: 위치의 이름}, 안전 상태가 없는 타입은 {`reason`: `none_declared`}(`SafePlanEvent::nothing`, `hbs_record.md` 18절, 행 j0).
- **끝 상태표에 더하는 행(계획 계약 29의 끝 안전화).** 확인 읽기가 `done`이고 선언한 출처인데 그 필드의 값이 선언된 "모름" 낱말이면 조건은 참도 거짓도 아니다(L5). 그 칸은 "쓸 수 없음"의 행과 같다: 그 채널의 `commanded`가 참이고 안전 요청이 `done`이면 지령됨(확인 불가)(`commanded`), 아니면 알 수 없음(`unknown`). 실패(`failed`)는 결코 아니다.

| 확인 읽기 | `commanded`가 참이고 안전 요청이 `done` | `commanded`가 거짓이나 없음, 또는 안전 요청이 `done`이 아님 |
|---|---|---|
| `done`, 선언한 출처, 값이 선언된 "모름" 낱말 | 지령됨(확인 불가)(`commanded`) | 알 수 없음(`unknown`) |

- **채널이 없는 역할**(꾸러미 S2-C 결정 34절의 1, 행 j0). `per_channel = false`인 타입(std의 `debugger`, `console`, `can`, `raw`, demo의 `fan`)의 장치에는 채널이 하나 있고 그 이름은 끝점 id다(시뮬레이터에서 `twin`, `hbs_sim.md` 21.2절). 열기 답이 그 이름을 채널로 알리므로 `OpenedRole::channels`는 `["twin"]`이고, 4.4절의 규칙(역할마다 채널이 정확히 하나)이 그대로 선다. 엔진은 그 이름을 안전 계획의 항목(`SafePlanLine::channel`), 안전 답의 채널, 끝 상태 줄(`end_state.channel`)에 연 채널로 쓴다: 동결된 꼴 그대로이고 채널 `1`을 지어내지 않는다. 엔진은 이름의 모양을 보지 않는다("채널의 정체는 호스트가 안다", 2절의 `OpenedRole`). 채널이 없는 `Started`(빈 `channels`)는 그대로 `UnexpectedInput`이다.

### 16.13 판정 줄이 적는 것, 더한 행 (부록 C 3.4.3절)

5.4절의 표에 더한다. `hbs_record.md` 4.2절이 멤버를 가진다(`hold`, `through`, `notes`).

| 줄과 결과 | `evidence` | `value`, `origin` | `samples`, `gap`, `through` |
|---|---|---|---|
| 사건 `expect`, 통과 | 맞은 항목의 구간(E3) | 그 항목의 고른 필드, 그 출처 | 그때까지 안에 든 항목 수. `gap` 없음. 알면 `through` |
| 사건 `expect`, 실패 | 없음 | 없음 | 안에 든 항목 수. `through`(`je` 이상) |
| 사건 `never`, 통과 | 없음 | 없음 | 안에 든 항목 수. `through` |
| 사건 `never`, 실패 | 맞은 항목의 구간 | 그 항목의 것 | 그때까지 안에 든 항목 수. 알면 `through` |
| 사건 줄, 판정 불가 | 없음, 또는 걸친 항목의 구간 | 없음. 약한 근거면 `origin` | 안에 든 항목 수. 알면 `through`. 워터마크가 `je`에 닿지 않은 관측 공백이면 `je` 아래이고, 빈틈(B12)이나 `Raw` 항목이 만든 관측 공백(E5)이면 `je` 이상일 수 있다(`stream_faults`의 둘째와 셋째 step, 꾸러미 S2-C 결정 39절, 계약의 문제 13) |
| `expect … for`, 통과 | 그 줄의 첫 표본부터 마지막 표본까지 | 마지막 표본의 것 | 그때까지의 표본 수. `gap`. `hold` |
| 창 안 `let`, 값 없음 | 없음 | 없음 | 관찰자의 종류대로 |
| 감시 | 같은 창 줄대로. `window`는 [무장, 풀거나 위반한 순간] | | |

- 사건 관찰자의 `samples`는 판정 구간 안에서 거르개를 지난 항목의 수이고 `gap`은 없다(`hbs_record.md` 4.2절). `through`는 그 줄을 정할 때의 실행 시계 워터마크다. 그 줄을 무장한 장벽 자신의 워터마크(B16 (b), 장벽의 엔진 시계 끝) 위의 것이 없으면 `through`가 없다(워터마크 없음): 장벽의 값(`through=0` 같은)을 그 줄의 워터마크로 쓰지 않는다(꾸러미 S2-C 결정 47절의 C2, 16.32절의 6). 위 표의 "알면 `through`"와 `through`가 그 뜻이다.

### 16.14 쌍둥이 포트의 스트림 (계획 1.4절)

엔진의 시험(S2-N14)은 시뮬레이터 시나리오를 `hbs_sim::World`를 쌍둥이 포트로 삼아 돌린다(11절의 마지막, 개발 의존). 그 포트가 스트림을 어떻게 주는지를 여기 한 번 적는다. 시뮬레이터 호스트(S2-N15)의 서비스(`hbs_sim.md` 20.1절과 21.2절, 단위 29e)와 같은 뜻이다. 둘이 다르면 `hbs_sim.md`가 맞고 이 절을 고친다. 행 j0이 두 곳을 맞췄다(꾸러미 S2-C 결정 34절의 8: 구독을 거르는 것과 나눈 순간의 `through`).

- **열기.** 역할마다 `World::opened`의 `groups`와 `rating`이 `OpenedRole`의 `groups`와 `ratings`다. `channels`는 타입이 `per_channel`이면 `World::opened`의 `channels`(`["1"]`)이고, 아니면 끝점 id 하나 `["twin"]`이다(`hbs_sim.md` 21.2절의 `device.open`, 16.12절). 포트의 끝점 id는 시뮬레이터와 같은 `twin`이다: 두 길의 기록이 같은 기준(`events_<id>()`)에 견주어지기 때문이다.
- **구독.** `Subscribe { stream, role, reading }`: `reading`이 그 타입의 사건 읽기이거나(부록 C), 그 타입의 스트림 가운데 쌍둥이가 내는 것(`twin.streams`)이면 받는다. 쌍둥이가 내지 않는 스트림과 그 밖의 이름은 `Subscribed`의 `AdapterRejected`(`unsupported`)다(`hbs_sim.md` 21.2절, H35). 시뮬레이터는 파생 사건 읽기의 구독에도 까닭을 적은 `unsupported`로 답하지만(`hbs_sim.md` H50) 엔진은 파생 읽기를 구독하지 않으므로(3절의 `Unsupported`의 `DerivedReading`, 16.33절) 이 포트에는 닿지 않는다. 같은 (역할, 이름)의 둘째 구독은 `AdapterRejected`(`rejected`, B4), 아니면 `Done`. `at`은 [지금, 지금]. 열기가 알린 그룹으로는 거르지 않는다: 그것은 가드의 2번이다(16.11절).
- **사건.** `World::invoke`와 `World::advance` 뒤에 포트는 `take_events`로 사건을 꺼내고, 구독하지 않은 스트림의 것은 버린다(B5). 세계를 지을 때(시각 0) 고르기가 낸 사건(모델의 조건 없는 `emit`)도 그 자리에서 꺼내 버린다: 그때는 구독이 없다(`hbs_sim.md` 21.2절, 꾸러미 S2-C 결정 33절의 5). 구독한 스트림의 사건은 (순간, 구독한 차례, 낸 차례)로, 구독과 순간마다 메시지 하나로 묶는다. 사건 읽기의 구독은 그 읽기의 사건을, 쌍둥이가 내는 스트림의 구독은 그 스트림이 `records`하는 읽기의 사건을 받는다. 한 메시지의 항목은 `EVENT_ITEMS_MAX`개까지이고 넘으면 메시지 여럿이다. `seq`는 구독마다 1부터다. `through`는 (그 순간, `virtual`)이고, 한 순간을 나눈 메시지에서는 그 순간의 마지막 메시지만 싣는다(`hbs_sim.md` 27절 H27): 항목을 아직 쥐고 있는 메시지는 워터마크를 말할 수 없다(B15). 항목은 `Understood`이고 필드는 `TwinEvent::fields`, 출처는 타입이 그 읽기에 선언한 것, `t` = [순간, 순간], `clock` = `virtual`이다(V1). 메시지는 그 요청의 답 앞에 `Input::Stream`으로 넣는다(V2). 그 `at`은 메시지가 지닌 순간이다: 대기의 `advance`가 멈춘 순간(그 사건의 순간, 아래 "대기"의 `TimeReached`와 같은 값)이고, `invoke`와 장벽 아래에서는 지금이다(16.1절, `hbs_wire.md` 20.4절, 꾸러미 S2-C 결정 39절의 6). 대기 앞의 순간이 아니다.
- **대기.** `WaitUntil { at }`: 포트는 `next_event_time(at)`이 준 바뀜 시각까지 `advance`하고 사건을 꺼낸다. 구독한 스트림의 사건이 있으면 그 순간에 멈추고, 그 메시지들 뒤에 `TimeReached { now: 그 순간 }`이다. 없으면 다음 바뀜 시각을 다시 묻는다. `at`까지 없으면 `advance(at)` 뒤 `TimeReached { now: at }`이다(V3, 계획 2절의 6).
- **장벽.** `Mark { stream }`: 걸린 항목을 먼저 메시지로 넣고(V2), `Marked { Done, mark_seq: 그 구독의 마지막 seq(없으면 0), at: [지금, 지금] }`.
- **credit.** 포트에는 credit이 없다: 엔진은 credit을 모른다. 호스트의 credit(B8)은 S2-N15와 S2-N16b의 일이다.
- 1단계 시나리오에는 구독이 없으므로 그 포트는 11절의 마지막 글대로다.

### 16.15 프로세스 없는 사례 (부록 C 3.4.4절과 계획 1.4절)

S2-N14가 이 표에서 자기 시험을 쓴다(W-6). 계획과 프로필은 손으로 짓고 파일은 없다. 11절의 각본 포트와 쌍둥이 포트 위에서 돈다.

| id | 각본에 쓰는 것 | 보아야 하는 것 |
|---|---|---|
| `event_pass_early` | 창 3 s, `s + 300 ms`의 맞는 항목 | 그 항목에서 통과. 다음 노드가 그 순간에 시작한다 |
| `event_before_barrier` | 맞는 항목 하나를 `seq` 1로 흘려보낸 뒤 장벽이 `mark_seq` 1로 답하고, 그 뒤 항목이 없고, 워터마크가 `je` | 실패. 그 항목은 기록되고 증거가 아니다(설계 6.5절, ACC-3.6 "장벽 이전의 밀린 사건이 기대를 만족시키지 못한다") |
| `absence_without_watermark` | `never`, 항목 없음, 시간이 `je`에 닿음, 워터마크가 `je` 아래 | 판정 불가(관측 공백). 결코 통과가 아니다(ACC-3.6 "워터마크 없는 부재는 통과가 되지 않는다") |
| `absence_nothing_observed` | `never`, 항목 없음, 워터마크 없음, 쓸 수 있는 장벽 답 없음 | 판정 불가(표본 없음). 장벽 자신의 워터마크 위로 아무것도 오지 않았으므로 판정 줄에 `through`가 없다(꾸러미 S2-C 결정 47절의 C2: "쓸 수 있는 장벽 답 없음"을 이렇게 읽는다, 16.27절의 6) |
| `fail_without_watermark` | `expect`, 맞는 것 없음, 워터마크가 `je` 아래 | 판정 불가(관측 공백). 실패가 아니다 |
| `seq_gap` | 창 안에서 `seq` 1 다음 3, 워터마크가 `je` | `never`가 판정 불가(관측 공백) |
| `foreign_clock_watermark` | `je` 위의 `through`가 시계 `adapter` | 쓰지 않는다. 판정 불가(관측 공백). `event` 줄이 그것을 보인다 |
| `edge_item` | 알린 이른 쪽 경계는 안이고 `je` 뒤에 넘긴 맞는 항목 | 판정 불가(가장자리에 걸침) |
| `unknown_earlier_bound` | 동작 바로 뒤 시계 `adapter`의 항목 | 증거가 `s` 앞인 장벽의 끝에서 시작한다: 판정 불가(가장자리에 걸침) |
| `raw_item` | `Raw` 항목 | 원문으로 기록된다. 덮음이 온전하지 않다 |
| `weak_item` | 출처 `commanded_unconfirmed`의 맞는 항목 | 판정 불가(약한 근거) |
| `mark_failed`, `subscribe_failed` | `done`이 아닌 결과마다 | 관찰자가 판정 불가(관측 공백). 동작은 그래도 나간다 |
| `delayed_window`, `full_window`, `two_windows`, `block_window`, `call_window` | 16.4~16.6절 | 구간, 차례, 끝의 순간 |
| `hold_*` | L2: 줄을 찾음, 빈틈이 줄을 끊음, `D`가 `p`보다 짧음 | `hold`가 있는 통과. 실패. 판정 불가(표본 부족) |
| `watch_*` | T1~T3: 본문에서 위반, 대기 중 위반, 깨끗한 끝, 풀 때 덮음이 온전하지 않음 | 흐름 `stopped_on_watch`, `on fail continue`에서도 `teardown`이 돈다 |
| `let_*`, `wait_until_*` | X1~X4 | 줄들, 검사로 세지 않음 |
| `scope_*` | S1~S5: `on fail continue`, 파일 `setup` 실패, 건너뜀, 겹친 반복 | `enter`와 `leave` 줄, 미평가의 이유 |
| `release_*` | H2, H3: 테스트 끝에 남은 보유, 파일 끝에 남은 보유, 놓기 실패, 시작하지 않은 핸들의 `stop` | 새것부터 `release` 줄, 정리 실패, `not_started` |
| `stream_outside_window` | 무장한 것이 없을 때의 항목 | 기록되고 증거가 아니다(T4) |
| `port_lost_in_stream` | 장벽이 걸려 있을 때 `PortLost` | 5.8절대로. 무장한 관찰자의 판정 줄은 쓰지 않는다: 5.8절의 3대로 흐름 `port_lost`가 나머지를 "돌지 않음"으로 말한다. 흐름 `port_lost`. 부록의 "무장한 관찰자는 판정 불가"를 이 글로 고쳐 읽는다(꾸러미 S2-C 결정 47절의 C3). FX-PORT부터는 판정하지 않되 그 줄을 `not_evaluated(port_lost)`로 쓴다(17.12.4절): 판정 불가도 통과도 아니다 |
| `safe_order_declared` | 선언된 `safe_order`가 energize의 역순과 다른 프로필 | 끝 안전화와 저장한 안전 계획이 선언한 차례를 따른다 |
| `safe_order_partial` | 연 역할 하나를 빠뜨린 `safe_order` | 목록의 역할이 먼저, 그다음 빠진 역할이 5.7절의 차례(OD-65 (a)) |
| `identity_mismatch` | `[identify]`의 읽기가 프로필이 선언한 것과 다른 값 | `destructive` 호출이 거부되고, 실행이 안전화되고, 거부가 두 값과 함께 불일치를 이름 붙인다(16.11절의 7) |
| `identity_unreadable` | 읽기가 `done`이 아님, 필드 없음, 선언된 "모름" 낱말, 약한 출처(행마다 하나) | `destructive` 호출이 자기 거부 종류로 거부되고 아무것도 보내지 않는다 |
| `identity_mismatch_after_unverifiable` | 조건 둘: 첫 조건의 읽기는 일치를 보이지 못하고(`unknown`이나 약한 출처), 둘째 조건의 읽기는 `done`이고 선언한 출처이며 값이 다르다 | 신원 확인 불가가 아니라 불일치다: 둘째 조건의 두 값(`check` 2)을 지닌 거부, 고장 줄 `identity_mismatch`, 끝 안전화(16.11절의 7) |
| `region_unreadable` | `ImageFact`가 `Present`가 아닌 `load`, 영역 밖의 주소에 쓰기 | 거부. 아무것도 보내지 않는다 |
| `group_not_offered` | 연 끝점이 알리지 않은 그룹의 멤버 | 호출할 때 거부된다 |
| `rating_refused` | 묶음보다 낮은 정격, 그 사이의 값 | `limit_refused`, `above_max`의 `limit`이 `rating`. 호출이 없다 |
| `confirm_not_known` | 끝 상태의 확인 읽기가 선언된 "모름" 낱말 | 그 채널이 지령됨(확인 불가)이나 알 수 없음. 결코 실패가 아니다 |
| `position_sends_nothing` | 위치가 아무것도 보내지 않는 역할 | 항목 없는 안전 계획, `Safe`와 확인 읽기와 `end_state`가 없다(OD-64 (a)) |

- 속성: `Stream` 입력을 효과 사이에 아무렇게나 끼워 넣어도, 사건 `never` 줄은 워터마크가 `je`에 닿고 빈틈이 없을 때만 통과다(부록 C 3.4.4절의 끝).
- 시나리오: 실제 시뮬레이터 시나리오 다섯(`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `demo_fan`)과 `pair`를 쌍둥이 포트로, `stream_faults`를 각본 포트로 돌려 `hbs_record::fixtures::events_<id>()`와 견준다(계획 1.4절. 기준은 행 j1). `demo_fan_limit`은 계획이 돌 수 없어 엔진에 오지 않는다: 그 기준 기록에는 엔진의 줄이 없다. 시험은 행 r3의 `tests/stage_two/scenarios.rs`다(16.19절, 16.29절).

### 16.16 보장 (더함)

- 8절의 1~10이 넓힌 표면에도 선다. 7에는 16.4절의 이름 붙은 예외 하나가 있다.
- 걸린 교환은 언제나 하나다. `Stream`은 걸린 교환을 바꾸지 않는다.
- 엔진의 메모리는 스트림마다 상수다: 항목을 쌓지 않는다. 관찰자마다 센 수, 첫 맞음, 마지막 워터마크만 지닌다(AGENTS 11절).
- 가드의 모든 점검은 레지스트리, DUT 프로필, 연 끝점의 보고(`OpenedRole`), IO 층이 낸 이미지 사실(`RunnablePlan::images`)에서 온다. 계획의 값은 점검할 대상일 뿐이다. 정격과 한계를 넘는 호출은 거부이고 깎지 않는다.
- 모르는 것은 값이다: 읽지 못한 항목은 원문으로 기록되고 증거가 아니다. 워터마크가 없는 부재는 통과가 아니다. "모름" 낱말 위의 조건은 참도 거짓도 아니다.

### 16.17 호출자가 가정하면 안 되는 것 (더함)

- 사건이 판정을 정한 순간에 다음 줄이 나간다. `mark_seq`나 어댑터가 알린 `t`가 판정에 쓰인다.
- 엔진이 항목을 쌓아 둔다. 실패한 `Subscribe`를 엔진이 다시 낸다. 구독이 실행 끝 전에 끝난다.
- 받은 `ratings`가 실제 장비의 정격이다(시뮬레이션의 정격은 쌍둥이의 선언이다).
- 영역 점검이 쓰기 전체를 덮는다(16.11절의 5: 주소 하나다). 신원 점검이 열기 답의 `identity`를 쓴다.
- 범위의 해제와 끝 안전화가 실행이 켠 모든 것을 내린다(16.10절의 마지막: 쌍에 들지 않는 energize 동작).

### 16.18 2단계 끝에서 넘긴 것

| 넘긴 것 | 어디서 오나 |
|---|---|
| 스트림으로 하는 레벨 판정 | 2단계에 없다(OD-56 (a)). 묶음 B는 레벨 스트림의 소비자 없이 얼어붙었다: 이름 붙인 한계 1, 4단계 이후로 옮긴다(ADR 0032 L, N OD-27; `hbs_wire.md` 14.1절) |
| 어댑터 시각과 워터마크를 엔진 시계로 옮기기(벤치) | 계약 32(묶음 B 동결의 이름 붙인 한계 2, `hbs_wire.md` 14.1절) |
| `start … arg=v`의 인자를 보내기 | 묶음 B 동결의 이름 붙인 한계 7: 맞춤은 인자를 받지만 `Effect::Subscribe`에 인자가 없다. 사용자 팩을 읽기 전에 `Engine::new`가 인자를 단 `start`를 `Unsupported`의 `StartArguments`로 거부한다(꾸러미 S2-C 결정 57절의 3, 16.26절의 3, 3절의 3. 계약 변경 S3-CS 행 CS-a가 넣었다) |
| 판정 줄이 없는 노드의 오류 원인을 적는 줄 | 3단계 기록 계약(묶음 B 동결의 이름 붙인 한계 9, 꾸러미 S2-C 결정 49절의 2, 16.11절) |
| `teardown` 전체의 기한 | 계약 32(OD-59) |
| 안전 동작이 아닌 동작이 켠 것을 내리는 규칙 | 3단계 안전 관문의 항목(16.10절) |
| 무효화 사건이 있는 신선함, 병렬 안전화, 취소, 무장과 토큰, 벤치 대상 | 계약 31~33, 3단계 |
| 쓰기의 너비를 아는 영역 점검 | S3-CS의 `span` 선언, 계약 32a 17.7절. 본문 S3-N2 |

### 16.19 이 행의 시험 (`tests/stage_two/`)

계약 행 i1의 시험(골격의 `NotInThisStage`를 고정한 `lowering`, `declarations`와 모듈의 시험 다섯)은 구현 꾸러미 S2-N14 행 r1이 동작의 시험으로 바꿨다. 행 r3이 시나리오(`scenarios`)를 더했다. 사례는 3.4.4절 표의 행이고, 계획은 글에서 `hbs_plan::build_run`으로 짓고, 포트는 std 팩과 예제 프로필 `ecu_a`의 쌍둥이(`hbs_sim::World`, 모델 `ecu_a.sim.toml`)에 각본의 답을 끼우는 훅을 단 하네스의 쌍둥이 포트다. 기대는 줄마다 짧게 적은 글(`describe`)의 목록이다. 시험마다 잡는 변이는 그 문서 주석에 있다.

| 모듈 | 사례 |
|---|---|
| `mod.rs` | 시나리오 계획 여섯(`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`)을 받는다(행 r2). 걸린 장벽 없는 `Marked`, 구독 없는 스트림의 `Stream`, 걸린 구독 없는 `Subscribed`는 어느 걸음에서든 `UnexpectedInput`이고 실행을 바꾸지 않는다. 정격과 그룹을 알린 열기를 받는다. 선택이 고른 테스트만 돌고 그 역할만 연다(`roles_to_open`, `pair --tag pair`의 `uart`) |
| `forms` | 계약 25의 꼴 하나씩 다른 글(창 안 `never`, `for`, 지연, `full`, 창 안 `let`, 둘째 창, `$dut` 값, 기본값, 인자 있는 읽기, `+-`, `contains`, `matches`, `watch`, 건너뜀, `on fail continue`, 파일 `setup`·`teardown`, `step`, `wait until`, 창 밖 `let`, 블록 창, `repeat`, `for each`)을 모두 받는다. 사건 읽기의 관찰을 받고, 맞지 않는 프로필은 그 역할을 댄다(행 r2). 파일 범위 둘을 받는다. 위치가 고르는 안전 상태와 안전 상태가 없는 타입이 맞고, 다른 위치는 맞지 않는다 |
| `runs` | `delayed_window`, `full_window`, `two_windows`, `block_window`, `call_window`, `hold_*`(줄을 찾음, 맞지 않는 표본이 끊음, 시간 빈틈이 끊음, `D` < `p`), `let_*`(창 밖, 읽기 실패, 창 안, 창 안에서 값 없음, 약한 출처), `wait_until_*`(맞음, 기한) |
| `scopes` | `scope_*`(`on fail continue`와 `stop`, 파일 `setup` 실패, 건너뜀, 겹친 반복), `watch_*`(깨끗한 끝, 대기 중 위반과 `continue`, 풀 때 빈틈), `release_*`(테스트 끝, 새것부터, 파일 끝 `teardown` 안과 `teardown` 없이(fold), 놓기 실패, 시작하지 않은 핸들과 엔진이 멈춘 핸들) |
| `guard` | 신원 확인(F35의 기본값), 다시 읽지 않음, `identity_mismatch`, `identity_unreadable`(넷), 확인 불가 뒤 다시 읽음, `identity_mismatch_after_unverifiable`(F7), `[identify]` 없는 `effect_refused`, `region_unreadable`(사실 없음, 항목 없음, 영역 밖 주소), `group_not_offered`(동작, 읽기), `rating_refused`, `allow_unguarded`. 수정 회차 행 r1(16.31절): 다른 타입의 주소와 이미지 인자(F1), 영역 끝에 걸친 이미지 구간과 읽지 못한 이미지(F10), 알리지 않은 그룹의 구독(C5), 신원이 읽는 역할을 엶(C4) |
| `declarations` | "모름" 낱말(L5: 창 밖 `expect`, 창의 줄), `confirm_not_known`, `safe_order_declared`, `safe_order_partial`, `position_sends_nothing`, 안전 쪽에 따른 효과. 수정 회차 행 r1: 필수 매개변수가 있는 안전 동작의 `Unsupported`(C10, 16.31절). 계약 변경 S3-CS 행 CS-a가 그 시험을 안전 동작의 규칙으로 바꿨다: 매개변수(필수와 기본값이 있는 것)가 있는 안전 동작의 `SafeVerbRule`, 그리고 `hbs_catalog::fixtures::safe_verb_cases`의 사례마다 복호기와 같은 답(`the_engine_refuses_each_case_of_the_safe_verb_rule_the_decoder_refuses`) |
| `streams`(행 r2) | `event_pass_early`, `event_before_barrier`, `absence_without_watermark`, `absence_nothing_observed`, `fail_without_watermark`, `foreign_clock_watermark`(C10의 `through_raw`와 함께), `seq_gap`(C13), `edge_item`, `unknown_earlier_bound`, `raw_item`, `weak_item`, `mark_failed`, `subscribe_failed`, 사건 줄의 `delayed_window`, `full_window`, `two_windows`, `block_window`, `call_window`, 사건 감시(대기 중 위반, 동작의 답 중 위반, 풀 때 통과와 빈틈), 사건의 창 안 `let`(값, 실패, 공백), 거르개 인자, `stream_outside_window`, `port_lost_in_stream`(걸린 장벽, 무장한 관찰자의 줄 없음), 잡기(H4), 자리에 맞지 않는 스트림 입력(V5, 4.4절), 거절된 구독의 메시지, 사건 읽기 `always`의 `ContextMismatch`, 파생 읽기의 `Unsupported`(수정 회차 행 r3, C8: 창의 `expect`와 `never`, 창 안 `let`, `watch never`, 필드를 단 손 지은 타입, `roles_to_open`의 같은 답, 맞춤 뒤의 차례) |
| `scenarios`(행 r3) | 16.14절의 쌍둥이 포트(`Served`: 구독, `take_events`와 (순간, 구독, 낸 차례)의 메시지, `EVENT_ITEMS_MAX`로 나눔, 순간의 마지막 메시지에만 `through`, 대기의 이른 멈춤, 안전 요청의 항목마다 꺼냄)로 `s1_boot`, `s2_flash`(이미지 사실 `app`, `hbs_files.md` 15절의 구간), `s3_cycle`(첨부 `trace_s3_cycle()`과 함께), `suite`, `pair`(`--tag pair`), `demo_fan`(계약 30의 `registry_demo()`, `rig_a`)이 `events_<id>()`의 몸과 줄마다 같다. `stream_faults`는 대화록의 답을 주는 각본 포트(`Replay`)로 같다. `demo_fan_limit`은 돌 수 있는 계획이 없고 기준에 엔진의 줄이 없으며, 넓은 한계로 지은 같은 파일을 `rig_a`로 돌리면 가드가 정적 거부와 같은 한계 주석으로 거부한다. 결정성(같은 입력, 같은 효과). 수정 회차 행 r3: `stream_faults`의 열기는 대화록에서 손으로 적은 값이다(F14). 시각 0에 조건 없는 `emit`이 낸 사건은 구독에 가지 않는다(F15, 결정 33절의 5) |
| `never`(꾸러미 S2-AN, 2단계 ACC 확인의 G3) | 레벨 `never`(L1)와 레벨 `watch never`(T1~T3). 창(블록 자리): 조건을 맞춘 첫 표본에서 실패(그 표본이 증거, 구간 [0, 1000] ms, 본문이 멈춤), 창 앞쪽의 맞는 표본에서도 그 자리에서 실패, 덮음이 온전하고 맞지 않는 표본 여섯이면 끝에서 통과, 길이 0인 창의 표본 하나는 판정 불가(표본 부족), 빈틈은 판정 불가(관측 공백). 감시: 깨끗하게 풀면 통과, 대기 중 위반은 그 순간 본문을 멈춤(`on fail continue`에도, 흐름 `stopped_on_watch`), 빈틈은 판정 불가(관측 공백), 무장한 순간에 풀린 감시의 표본 하나는 판정 불가(표본 부족). 엔진은 계약대로 판정했고 제품 코드는 바뀌지 않았다 |
| `slots`(수정 회차 행 r1) | 실행 때 채운 값과 그 자리(결정 47절의 C9): 선언된 범위 밖과 다른 타입의 동작 인자(`arg_unfit`, 범위 안은 지난다), 다른 타입의 읽기 인자, 0 미만과 `MAX_REPEAT` 너머의 `repeat` 회차(F4), 0 아래의 `wait`과 창의 시간(F7). 16.31절 |
| `properties`(행 r2) | 3.4.4절의 속성: 효과 사이에 아무렇게나 끼운 `Stream` 입력(차례 번호의 빈틈, 알아듣지 못한 항목, 두 시계의 워터마크, 이른 `TimeReached`, `je`를 넘긴 늦은 답)에서, 맞는 항목이 없는 사건 `never` 줄은 워터마크가 `je`에 닿고 장벽 뒤에 빈틈과 `Raw` 항목이 없을 때 정확히 통과이고 그 밖에는 판정 불가다. 통과는 그 워터마크를 `through`로 적는다. 워터마크가 `je`에 닿았는지는 판정 줄이 적은 `through`가 아니라 기록의 `event` 줄(워터마크와 그 시계)과 포트가 대기에 답한 시각(B16의 (a), (b), (c))에서 따로 셈한다(수정 회차 행 r3, F5). 두 쪽에 모두 닿는 고정 사례 하나 |

- `tests/fitting/`의 `a_safe_state_or_an_effect_chosen_by_the_role_does_not_fit_yet`(행 d2)는 `..._fits_by_its_position`이 되었다: 안전 쪽에 따른 동작과 위치가 고르는 안전 상태는 맞고, 계획이 든 쪽이 아닌 안전 동작과 안전 상태가 없는 타입은 맞지 않는다.
- 하네스(`tests/harness/`)는 `Effect::Subscribe`를 받고 쌍둥이가 알리는 그룹과 정격으로 역할을 여는 길을 더했다. 행 r2가 `Effect::Mark`(스트림마다 넘긴 마지막 `seq`로 답한다), `Effect::Capture`(`Ran::captures`), 답 앞에 스트림 메시지를 넘기는 길(`Port::feed`, `Feed`)을 더했다. `tests/inputs/`의 탐침은 걸음마다 묶음 B의 받지 않는 입력 셋(걸린 장벽 없는 `Marked`, 구독 없는 `Stream`, 걸린 구독 없는 `Subscribed`)을 더 넣는다. 1단계 시험의 기대는 그대로다.
- `hbs_record/tests/part_b/`의 `a_release_after_the_last_test_of_a_file_without_teardown_is_the_files`가 fold 쪽 자리를 본다(16.10절의 H2).

### 16.20 정해지지 않은 것 (주도 세션에 요청)

이 계약 행이 정할 수 없어 남긴 것이다. 꾸러미 S2-C3 보고의 행 i1 요청과 같다. 1~3은 꾸러미 S2-C 결정 34절이 답했고 행 j0이 이 문서와 이웃 계약에 적었다(16.23절). 4는 3단계 안전 관문의 목록에 들었다(결정 34절의 12).

1. **(답함: 결정 34절의 2, `hbs_record.md` 18절, 16.11절과 16.12절) 기록의 철자(`hbs_record.md`, 단위 29c).** 16.11절의 거부 둘째 묶음(그룹 없음, 영역 밖, 이미지 사실 없음, 신원 불일치와 두 값, 신원 확인 불가와 원인)의 `error` 철자와 멤버, 거부된 읽기의 줄, 신원 읽기의 `cause`, 신원 불일치가 실행을 멈춘 것을 말하는 줄(남은 테스트가 돌지 않았다는 것이 기록에서 보여야 한다: 선택이 뺀 테스트도 기록에 줄이 없다), 아무것도 보내지 않는 역할의 `safe_plan` 줄이 지닐 위치(OD-64 (a)).
2. **(답함: 결정 34절의 1, 16.12절) 채널이 없는 역할(16.12절).** 안전 계획 항목, `device.safe` 답, `end_state` 줄의 채널.
3. **(답함: 결정 34절의 5, 16.9절) 선택이 엔진에 오는 길(16.9절).** `Preflight::selected`를 실행 가능한 계획에 싣는 것(계약 25. 예: `RunnablePlan::images`와 같은 꼴).
4. **(답함: 결정 34절의 12, 3단계 안전 관문의 목록) 3단계 안전 관문의 항목(16.10절).** 설계 12장의 관문 목록에 더하는 것.

### 16.21 하류에서 맞춘 곳 (W-3)

- `hbs_cli` `src/session.rs`: `OpenedRole` 리터럴에 빈 `ratings`와 `groups`. 행 i1 때의 호스트는 열기 답의 두 멤버를 읽지 않았고(`reply::opened`), 1단계 시뮬레이터는 둘 다 비운다(`"groups":[]`, `"ratings":{}`). S2-N16b부터 호스트가 답에서 짓는다(16.1절, `hbs_cli.md` 11.3절).
- `hbs_cli` `src/text.rs`의 `engine`은 `EngineError`를 빠짐없이 가리므로 `NotInThisStage`의 갈래가 있어야 컴파일된다. 행 i1이 그 갈래 하나를 더했다: `hbs: 쓸 수 없음(이 단계에 없음): 이 단계가 돌리지 않는 실행`(같은 파일의 다른 단계 표지 줄의 꼴). 그 글은 `hbs_cli.md` 8.4절의 행이고, 시험 `text::tests::the_engine_and_fold_errors_have_the_words_of_8_4`가 고정한다(행 i3). S2-N14가 갈래를 없앨 때 그 줄, 그 단언, 8.4절의 행이 함께 간다(꾸러미 S2-C 결정 34절의 12). 행 r3이 갈래와 함께 그 셋을 없앴다.
- 행 j0(W-3): `hbs_record::ReadEvent::outcome`이 `ActionOutcome`이 되어 `src/run.rs`의 읽기 줄은 `ActionOutcome::Issued`로 싼다. `SafePlanEvent::nothing`은 행 j0 때 이 엔진이 보내는 것이 없는 역할을 돌리지 않아 언제나 `None`이었고, 행 r1 뒤에는 16.12절대로 채운다. 시험 `tests/surface`의 견줌 하나가 같은 꼴로 바뀌었다(기대는 그대로).
- `hbs_engine` 시험의 `OpenedRole` 리터럴 셋(16.19절).

### 16.22 계획의 글자보다 더 정한 것 (계약 29d)

꾸러미 S2-C 결정 34절이 행 i1의 이 읽기를 받아들였다. 그 뒤에 수정 회차가 넓히거나 바꾼 것은 16.24절이다(이 표의 1과 7에 닿는다).

| # | 정한 것 | 계획과 부록이 말한 것 |
|---|---|---|
| 1 | 골격의 `NotInThisStage`를 계획의 꼴에만이 아니라, 엔진이 빠뜨릴 선언(`safe_order`, 부르는 그룹 멤버. 16.24절의 1이 넷을 더했다)과 정격이나 그룹을 알린 열기에도 둔다(16.2절). 어느 것이든 1단계 엔진이 받으면 계약의 점검을 소리 없이 건너뛴다 | 부록 C 3.4.4: 새 입력 갈래와 새 노드 갈래만. 계획 W-2 (b): 1단계에서 지을 수 없던 입력은 단계 표지 |
| 2 | 계약 24의 꼴(`ByRole`, `SafeDecl::None`, `BySafeSide`)은 `ContextMismatch`로 남는다(16.2절) | 행 d2의 시험이 고정했다. 결정 29절의 1은 계약 25의 꼴만 말한다 |
| 3 | 묶음 B의 입력은 `Started` 전에도 `NotInThisStage`다. `Finished` 뒤는 `AlreadyFinished`(4.4절 그대로) | 부록 C: "the new `Input` variants answer `Err(NotInThisStage)`" |
| 4 | 가드의 차례: 효과 등급과 대상(`allow_unguarded`, `[identify]`가 있어야 `destructive`), 그룹, 묶음, 실제 한계(묶음과 정격을 한 걸음으로), 영역, 사전 조건 읽기, 신원(16.11절). 선언만으로 거부할 것은 모두 보내는 점검 앞이다 | 계획 계약 29의 가드 1: 6.1절의 넷을 먼저 그대로, 그다음 그룹, 정격과 한계, `allow_unguarded`, 영역, 신원. 그 차례는 사전 조건 읽기(보낸다)를 그룹과 영역 앞에 두고, 한계를 두 번 본다. 1단계의 결정 15절(15절의 15: 선언만으로 거부되는 호출에는 읽기도 없다)과 `effect_refused`의 1단계 자리를 지키려고 바꿨다 |
| 5 | `intersect`의 `Err(Compare)`는 `incomparable`. 가드는 `nominal`을 주지 않는다 | 계획: "a call beyond it is refused, never clipped". 정하지 않았다 |
| 6 | 영역: 주소 인자는 주소 하나, 이미지 인자는 쓴 경로가 같은 첫 `[image]` 항목의 사실의 구간마다, 영역 하나 안에 통째로. `address`와 `image` 인자가 없는 `destructive` 동작에는 영역 점검이 없다 | 계획: "compared as `AddressRange`s with the segments in `RunnablePlan::images`". 설계 7장: "쓰기 동작은 주소로 검사한다" |
| 7 | 신원: 확인되면 실행 내내 확인. 확인 불가면 다음 `destructive` 호출이 다시 읽는다. 불일치면 실행을 멈추고 `teardown` 없이 끝 안전화로 간다. 조건은 `Engine::new`가 묶는다 | 계획: "different, the call is refused and the run is safed". 설계 7장. 언제 다시 읽는지와 "안전화"의 꼴은 정하지 않았다 |
| 8 | 저장하는 안전 계획의 차례가 선언된 `safe_order`를 따른다(목록의 연 역할, 그다음 연 차례). 지연은 0 | 계획: "the stored safe plan and the end safing follow the profile's `safe_order`". 지연을 말하지 않았다 |
| 9 | 끝 상태의 "모름" 행은 "쓸 수 없음"의 행과 같다: 지령됨(확인 불가)이나 알 수 없음 | 계획 1.4절 `confirm_not_known`: "end state 알 수 없음, never 실패". 안전 요청이 `done`이고 `commanded`가 참인 칸을 말하지 않았다. 그 칸의 1단계 답(지령됨(확인 불가))이 "지령했고 확인하지 못했다"를 그대로 말한다 |
| 10 | 안전 상태가 없는 타입의 역할(`NoneDeclared`)도 위치가 보내는 것이 없는 역할처럼 다룬다(16.12절) | OD-64 (a)는 위치만 말한다 |
| 11 | 보유는 그것을 만든 범위의 것이고, 같은 (역할, 채널, 쌍)의 보유는 하나다. 쌍의 보유는 역할의 안전 동작이 끝낸다 | 부록 C H1: "ended by the pair's second verb". `hbs_catalog.md` 16.3절이 안전 동작으로 정했다(`relay`의 `pulse`) |
| 12 | 안전 동작이 아닌 동작이 켠 것은 3단계 안전 관문의 항목으로 이름 붙인다(16.10절) | 꾸러미 S2-C 결정 25절의 F2: 규칙을 적거나 관문의 항목으로 이름 붙인다 |
| 13 | `Stream::at`, `Subscribed::at.end`, `Marked::at.end`가 엔진 시계를 주고 4.2절의 규칙을 따른다 | 부록 C: `Stream`의 `at`은 "넘긴 순간". 시계 규칙은 말하지 않았다 |
| 14 | 사건 관찰자의 덮음에 `Raw` 항목도 든다(E5) | 부록 C 3.4.4의 `raw_item`: "coverage incomplete". E5의 글에는 없었다 |
| 15 | 효과 등급은 그 역할에 대한 것(`effect_of`)이고, 쪽을 모르는 동작을 부르는 계획은 `ContextMismatch`다(16.11절의 1) | 계획 4절 계약 24의 `effect_of`. 가드가 그것을 쓰는 자리는 말하지 않았다 |

### 16.23 꾸러미 S2-C3 행 j0이 정한 것 (꾸러미 S2-C 결정 34절의 답)

결정 34절의 1, 2, 3, 5, 8, 10을 이 계약의 글로 적었다. 주도 세션이 확인했다(꾸러미 S2-C 결정 40절).

| # | 정한 것 | 결정이 말한 것 |
|---|---|---|
| 1 | 채널이 없는 장치의 채널 하나는 끝점 id이고 열기 답이 그것을 알린다. 엔진은 4.4절 그대로이고 그 이름을 안전 계획, 안전 답, 끝 상태에 쓴다(16.12절) | 34절의 1: "named by its endpoint id; the open answer, the safe plan, `device.safe` and the record keep their frozen shapes with that name" |
| 2 | 가드 거부 둘째 묶음의 철자와 멤버, 거부된 읽기(`read` 줄의 `refused`), 신원 읽기의 원인 `identity`, 신원 불일치 뒤의 고장 줄 `identity_mismatch`와 그 차례, 보내는 것이 없는 역할의 `nothing`(16.11절, 16.12절, `hbs_record.md` 18절) | 34절의 2: "contract 29c names them". 고장 줄을 쓰는 것은 이 행의 읽기다. 이 행이 읽은 신원 조건의 차례(파일 차례로 처음 서지 않는 조건이 답)는 수정 회차가 바꿨다(16.24절의 2) |
| 3 | 실행이 여는 역할은 `roles_to_open`이고, 돌지 않는 부분만 쓰는 역할은 열지 않는다. 고른 테스트가 없는 파일은 줄이 없다(16.9절) | 34절의 3: "a role that only tests outside the selection use is not opened; a file with no selected test runs nothing (no file setup or teardown) and the record shows it as such". 고른 테스트가 없는 파일의 범위가 쓰는 역할도 열지 않는 것, 아무 줄도 쓰지 않는 역할은 여는 것(1단계 그대로), 그 목록을 엔진 크레이트의 함수 하나가 주는 것(호스트와 엔진이 같은 목록을 쓰게)은 이 행의 읽기다 |
| 4 | 엔진은 `RunnablePlan::selected`를 받는다. 이 단계의 엔진은 모든 테스트가 아닌 선택을 `NotInThisStage`로 받지 않는다(16.2절의 2) | 34절의 5: "contract 25 gives `RunnablePlan` the selected tests" |
| 5 | 쌍둥이 포트의 구독과 `through`는 `hbs_sim.md` 21.2절과 같다(16.14절) | 34절의 8 |
| 6 | 16.21절의 낡은 문장을 고쳤다 | 34절의 10 |

### 16.24 꾸러미 S2-C3 수정 회차가 정한 것 (꾸러미 S2-C 결정 39절)

꾸러미 S2-C3의 검토(`9af6608`)가 낸 결함과 계약의 문제를 결정 39절이 판정했고, 이 회차가 이 계약의 글로 적었다. 판정은 결정의 것이고, 자리와 꼴(1에서 각 선언이 서는 자리, 2의 `check`가 가리키는 조건)은 이 회차의 읽기다. 주도 세션이 확인했다(꾸러미 S2-C 결정 40절).

| # | 정한 것 | 근거와 계획·부록이 말한 것 |
|---|---|---|
| 1 | 16.2절의 3에 이 엔진이 빠뜨릴 선언 넷을 더한다: 줄이 부르는, 안전 동작이 아닌 쌍의 동작(`Verb::pair`), 조건이 읽는 필드의 "모름" 낱말(`ReadingField::not_known`), `[identify]`와 줄의 `destructive` 호출, `allow_unguarded`가 든 줄의 `unguarded` 호출. 저마다 2단계 엔진이 1단계 엔진과 다르게 하는 자리에서만 서고, 맞춤보다 먼저다(16.2절의 4) | 검토의 F2(결정 39절이 받아들였다: "이 단계의 엔진이 돌리지 않는 선언은 16.2절의 목록에 들고 그 답이다"). 계획 W-2 (b) "nothing is decoded with a part ignored", 결정 23절의 16 "none is dropped silently". `[identify]`와 `allow_unguarded`는 1단계 답 `effect_refused`가 더 엄격해 장비 위험은 없었지만 같은 빈자리다 |
| 2 | 신원의 답은 모든 조건을 읽고 가른 뒤에 정한다: 틀린 조건이 하나라도 있으면 불일치(첫 틀린 조건의 두 값), 아니면 보이지 못한 조건이 있으면 확인 불가(첫 그런 조건의 원인), 아니면 확인. 보이지 못한 조건이 앞에 있어도 불일치다(16.11절의 7, 16.15절의 `identity_mismatch_after_unverifiable`) | 검토의 F7, 결정 39절: "알려진 틀린 조건이 하나라도 있으면 신원 불일치(두 값), 고장 `identity_mismatch`, 끝 안전화다". 설계 7장 "다르면 그 호출을 거부하고 안전화하며 두 값을 기록한다". 행 j0의 읽기(처음 서지 않는 조건이 답)는 앞의 확인 불가가 뒤의 불일치를 가렸다 |
| 3 | `Input::Stream`의 `at`은 그 메시지가 지닌 순간이다: 시뮬레이션 실행에서는 그 메시지가 선 `sim.advance`의 답, 다른 교환 아래에서는 지금(16.1절, 16.4절의 E3, 16.14절) | 계약의 문제 12, 결정 39절의 6("`Input::Stream`'s `at` is the message's instant, not 'now'"). `hbs_wire.md` 20.4절과 `hbs_record.md` 16.5절의 읽기 1. 부록 C의 "넘긴 순간"을 "지금"으로 읽으면 대기 동안 온 항목의 [e, a]가 뒤집힌다 |
| 4 | 사건 줄의 판정 불가에서 `through`는 관측 공백이어도 `je` 이상일 수 있다: 빈틈(B12)이나 `Raw` 항목이 만든 공백(16.13절) | 계약의 문제 13(결정 39절: 기록의 읽기가 맞다) |
| 5 | `Effect::Subscribe`는 사건 읽기나 `start`의 스트림을 구독하고, `StreamItem`은 그 구독이 받는 사건 읽기(스트림이면 그것이 `records`하는 읽기)의 선언에 대 읽는다(16.1절) | 검토의 F33. 16.14절과 `hbs_sim.md` 21.2절, H35·H41이 이미 스트림의 구독을 받는다(결정 34절의 8) |
| 6 | `StreamBatch::through`는 `Option<hbs_record::LineThrough>`다. 호스트가 워터마크로 넘기지 않은 것(`Raw`)도 엔진에 오고, 엔진은 세지 않고 `event` 줄의 `through_raw`로 쓴다(16.1절). 이 단계의 엔진은 `Input::Stream`을 받지 않으므로(16.2절의 6) 자리만 섰다. 꾸러미 S2-N14 행 r2가 본문을 채웠다(16.27절, `tests/stage_two/streams`의 `foreign_clock_watermark`) | 계약의 문제 10, 결정 39절(`fix.md`의 C10): "버리는 워터마크는 기록에 남는다(B16 'recorded and not used'): 그 줄의 철자를 29c가 정한다". 기록 줄은 엔진이 쓰므로(5절) 엔진의 입력에 그 자리가 없으면 그 결정이 서지 않는다. 기록의 꼴은 `hbs_record.md` 19.2절, 호스트 쪽은 `hbs_cli.md` 21.3절의 5다(행 r3) |
| 7 | 신원 조건의 읽기 인자는 조건이 쓴 인자와, 쓰지 않은 매개변수의 선언된 기본값이다(16.11절의 "조건의 묶음") | 검토의 F35(결정 39절이 받아들였다). 결정 23절의 7: 기본값은 호출 앞에서 채우고 세계는 채우지 않는다. `hbs_record.md` 16.5절의 읽기 12가 그 기록을 고정했다(행 r3) |

### 16.25 꾸러미 S2-N14 행 r1이 정한 것 (노드와 범위)

계약과 부록과 설계의 글이 정하지 않아 행 r1이 고른 읽기다. 주도 세션이 확인했다(S2-C 결정 57절). 기준 기록(`s2_flash`, `pair`는 행 r1의 엔진이 쌍둥이 포트로 줄마다 같게 낸다, `suite`, `s3_cycle`, `variants.lines`)과 맞춘 것은 그 기록을 근거로 적었다.

| # | 정한 것 | 근거 |
|---|---|---|
| 1 | 폴링 줄(열린 창의 줄, `wait until`, 테스트의 감시)은 한 일정으로 다룬다: 엔진이 교환을 내기 전에, 지금까지 닿은 표본 순간 가운데 가장 이른 것을 줄 순서로 읽는다. 줄 순서는 감시(테스트 머리), 그다음 노드의 창(창 차례, 줄 차례), 그다음 `wait until`이다. 가드의 사전 조건·신원 읽기와 그것이 허락한 동작 사이에는 표본을 읽지 않는다. 기다릴 것이 남으면 `WaitUntil`은 다음 표본 순간과 노드가 기다리는 순간(`wait D`의 끝, `full` 창의 `je`) 가운데 이른 것이다 | W2와 5.3절. T1 "호출이 걸려 있는 동안 지난 순간은 늦게 찾아간다". 동작과 그 사전 조건 사이에 표본을 끼우는 것은 정하지 않았다 |
| 2 | `on fail continue`에서 실패는 가장 안쪽 `step`을 멈춘다: 그 step의 남은 판정 줄은 미평가(앞의 실패), step의 안쪽 범위와 step은 `stopped_on_fail`로 나가고, step 다음 노드가 돈다. step 밖의 실패는 아무것도 멈추지 않는다(창의 다른 줄은 이어서 판정된다). 본문이 끝까지 돌면 테스트의 흐름은 `ran_to_end`다. 오류와 감시 위반은 `continue`에서도 본문을 멈춘다. 같은 순간에 기다리던 step의 실패가 있어도 그렇다(수정 회차, 16.32절의 1) | 설계 6.7절 "그 step의 남은 줄은 미평가 … `on fail continue`를 쓰면 다음 step을 돈다. 오류와 watch 위반은 언제나 정리로 간다". `suite`의 둘째 테스트. step 밖의 실패는 정하지 않았다 |
| 3 | 멈춤의 미평가 줄은 돌지 않는 판정 줄을 실행의 차례로 적는다: 가장 안쪽 틀의 현재 노드(열린 창의 미판정 관찰자, 돌지 않은 동작의 창), 그 틀의 남은 노드, 그 틀의 `leave`, 그다음 바깥 틀(`call`이면 그 창의 줄), 그 틀의 남은 노드와 `leave`. 시작하지 않은 반복의 줄은 회차 없이 한 번, 시작하지 않은 회차는 줄이 없다. `let`과 `wait until`은 실패하지 않으면 검사가 아니므로 돌지 않으면 줄이 없다. `setup`이 멈추면 감시의 줄이 `setup`의 남은 줄과 본문의 줄 사이에 온다. 돌지 않은 창 안 `let`의 두 자리는 다르다(꾸러미 S2-C 결정 57절의 3, 16.32절의 요청 3): 자기 인자(사건이면 거르개)가 값이 없는 이름인 창 안 `let`은 창이 열릴 때 X3대로 줄(미평가나 오류)을 쓰고, 노드가 돌지 않아 함께 돌지 않은 창 안 `let`은 이 규칙대로 줄이 없다 | 5.5절 "돌지 않은 판정 줄은 줄 순서로". `suite`의 n 71, 72(미평가 뒤 step의 `leave`). 겹친 범위와 반복의 줄은 정하지 않았다 |
| 4 | 레벨 감시의 창은 [무장, 풀거나 위반한 순간]이고 위반한 순간은 그 표본의 답이 온 순간이다. 풀 때 그 순간에 이미 물은 표본이 없으면 닫는 표본 하나를 읽고 1단계 덮음 규칙(`je` = 푸는 순간)으로 판정한다. 위반은 오류처럼 그 자리에서 본문을 멈춘다(같은 순간의 다른 읽기를 기다리지 않는다). 풀 때 판정한 감시는 아무것도 멈추지 않는다 | T1~T3. "레벨은 1단계의 덮음 규칙"은 `je`에 물은 표본을 요구한다(5.3절). `variants.lines`의 `watch_always` 통과(11 표본, [0, 1 s]) |
| 5 | `wait until C timeout D`는 [시작, 시작 + D]의 창 `expect`(s = d = 시작)처럼 판정한다. 맞은 표본에서 `wait` 줄(`t` = [시작, 그 표본의 답이 온 순간], `until` `met`, `late` 없음)을 쓰고 판정 줄은 없다. 그 밖은 모드 `wait_until`의 판정 줄(실패, 판정 불가, 오류)이고 문맥대로 그 자리에서 멈춘다. FX-ENG2(판단 D-2, D-3): 약한 표본은 대기를 끝내지 않고, 기한에 닿으면 덮음과 약한 표본에 상관없이 실패다(판정 불가는 걸치는 맞은 표본의 가장자리 걸침뿐이다, 5.3.1절) | X4, `hbs_record.md` 16.5절의 읽기 7. `suite`, `s2_flash` |
| 6 | 창 안 `let`의 표본은 원인 `window`로 읽는다. 안에 든 첫 표본이 값을 준다(약한 출처도 값이고 뒤의 조건을 약하게 한다). `je`에 걸친 표본은 판정 불가(가장자리에 걸침), 읽기가 `done`이 아니면 오류이고, 모드 `let`의 판정 줄에는 근거가 없다 | X2, 16.13절의 "창 안 `let`, 값 없음" 행. 표본의 원인은 정하지 않았다 |
| 7 | 창 밖 `let`은 원인 `let`의 읽기 하나이고 근거는 그 읽기의 구간이다. `done`이 아니거나 필드가 없으면 그 이름은 값이 없고 문맥의 오류다(본문과 `setup`은 멈추고 `teardown`은 이어간다) | X1, 설계 6.6절 "읽지 못하면 오류" |
| 8 | 값이 없는 이름(X3): 그 `let`이 판정으로 값을 내지 못했으면 그것을 읽는 판정 줄은 미평가(앞의 실패)이고, 오류로 내지 못했으면 판정 줄은 오류이고 노드는 문맥의 오류다. 판정 줄이 없는 노드(동작, 대기, `start`, 반복)는 돌지 않는다. FX-ENG2(FR-FNA-4): 그런 노드 가운데 `wait`, `repeat`, `for each`가 오류로 돌지 않으면(값이 없는 이름, 시간이 아닌 시간, 범위 밖의 횟수) 그 노드의 단계로 `node_error` 줄을 쓴다(`value_unavailable`, `invalid_duration`, `invalid_count`, `hbs_record.md`의 FX-ENG2 절). 그래서 판정 줄 없이 오류로 멈춘 테스트가 통과로 접히지 않는다. 멈춤이 돌지 않게 한 `let`도 그 멈춤에 따라 값이 없다(수정 회차, 16.32절의 3). 창이 열릴 때 오류인 줄(창 안의 판정 줄이 오류로 값을 내지 못한 이름을 읽는다)은 본문이나 `setup`을 멈추지 않는다: 이름을 오류로 비우는 길(읽기 실패, 거부된 읽기)은 그 자리에서 이미 본문과 `setup`을 멈추고, 멈춤이 비운 이름도 그 멈춤 뒤의 것이라, 그런 창을 단 노드는 본문과 `setup`에서 돌지 않는다. `teardown`은 원래 멈추지 않는다(꾸러미 S2-C 결정 57절의 3, 16.32절의 요청 2). 그렇지 않은 길이 발견되면 엔진을 고친다(3단계 검토 항목) | X3 "그것을 멈춘 것에 따라 미평가(앞의 실패)나 오류". 판정 줄이 없는 노드가 남길 줄의 꼴은 없다(16.26절의 요청) |
| 9 | 쌍의 보유는 쌍의 동작(역할의 안전 동작이 아닌 것)의 확인된 호출을 호스트에 준 때 생기고(결과와 상관없이), 역할의 안전 동작의 호출이 `done`으로 끝날 때 그 역할의 모든 보유가 끝난다(어느 범위의 것이든). 다시 잡으면 가장 새것이 되고 다시 잡은 범위의 것이 된다. 보유와 핸들은 함께 새것부터 놓는다. 놓기는 인자 없는 안전 동작이 가드를 지나는 것이고, 거부되거나 `done`이 아닌 놓기도 줄을 쓰고 다음 놓기로 간다. 보내는 안전 상태가 없는 역할의 쌍은 보유를 만들지 않는다(놓을 동작이 없다) | H1, H2. 15절의 16("energize를 낸 역할")과 같은 꼴. `a_peer_faults`, `suite` |
| 10 | `start`는 (역할, 스트림)마다 한 번 구독한다(B4). 이미 있는 구독을 쓰고, 그 구독이 `done`이 아니었으면 `start`는 그 자세한 것으로 실패한다. `stop`과 `attach`는 시작한 핸들(멈춘 것도)에 `done`과 잡은 줄의 수, 시작하지 않은 핸들에 `not_started`를 쓴다. 범위 끝에 아직 시작된 핸들은 엔진이 멈춘다(단계 없는 `resource` `stop`, `release`). 실패한 `start` 아래의 창 줄은 미평가(앞의 오류)다. 잡은 줄의 수는 이 행에서 0이다(잡기는 다음 행) | H3, H4. `variants.lines`의 `n` 48~53 |
| 11 | 파일 범위(`file_setup`, `file_teardown`)의 `enter`·`leave`의 단계는 그 부분의 첫 줄이고(`hbs_record.md` 16.5절의 읽기 2), 실패한 파일 `setup`의 흐름은 `stopped_on_error`다. 그 단계의 경로는 그 부분의 경로(`file`, `setup` / `file`, `teardown`)이고 첫 노드의 경로가 아니다: 첫 줄이 `call`이면 그 노드의 단계는 경로가 `call:<줄>`로 끝나고, 그 `call`의 `enter`는 파일 범위의 경로 바로 안에 서야 한다(`hbs_record.md` 14절의 42행). 그 부분에 서는 해제 줄의 단계도 같다. S2-N14의 판은 첫 노드의 단계를 그대로 주어, 파일 `setup`이 `call`로 시작하는 설계 14장의 `boot.hbt`의 기록을 fold가 받지 않았다(꾸러미 S2-RF-N 행 r2가 고쳤다, 단계 전체 검토의 e2e-8). 건너뛴 테스트(S4)는 파일 `setup`이 실패해도 건너뜀(그 이유)이다 | S3과 S4가 겹치는 테스트는 정하지 않았다 |
| 12 | 2단계 읽기의 `CallCause`(공개 표면을 넓히지 않는다): 감시, `wait until`, 창 안 `let`의 표본은 `Window`, 창 밖 `let`은 `Line`, 신원 읽기는 `Precondition`, 놓기의 동작과 그 사전 조건은 `Line`과 `Precondition`이다. 기록의 원인(`ReadCause`)은 16.7~16.11절대로다 | 2절의 `CallCause`는 네 갈래이고 "이유이지 허가가 아니다" |
| 13 | 신원: 선언한 출처가 아닌 읽기는 약하든 그냥 낮든 `origin_weak`로 확인 불가다. `[image]` 항목은 있는데 실행의 이미지 사실이 없으면 `missing`이다. 왼쪽이 읽기가 아닌 조건은 묶이지 않는다(맨 이름이면 그 이름, 그 밖은 계획의 첫 역할로 `ContextMismatch`) | 16.11절의 7과 5. 원인 목록에 `origin_lowered`가 없다 |
| 14 | `L2`: 줄은 맞지 않는 표본과, 앞 표본에서 `p`보다 늦게 물은 표본에서 끊긴다. `D`에 닿는 줄의 표본이 `je`에 걸치면 판정 불가(가장자리에 걸침). `je`에서는 덮음 공백, 그다음 표본 하나짜리 줄이 `je`에 닿고 `D` < `p`면 표본 부족, 아니면 실패다. 표본 하나가 `D`에 닿은 줄은 통과가 아니고, `je`까지 둘 이상의 줄이 없으면 표본 부족이다(수정 회차, 16.32절의 5) | L2의 셋째, 넷째 문장의 차례는 정하지 않았다 |
| 15 | "모름" 낱말인 `let` 값은 값으로 남고 그것을 읽는 조건을 약하게 한다(판정 불가, 약한 근거). 판정 줄의 `origin`은 그 근거의 출처다 | L5, X3 |
| 16 | 고른 테스트가 없는 실행의 `Started`는 `Finished(Completed)`만 준다(5.1절의 1을 고른 테스트로 읽는다) | 5.1절의 1, 16.9절 |
| 17 | 감시와 `wait until`과 창 안 `let`의 표본, 신원 읽기, 사전 조건 읽기, 확인 읽기는 모두 가드의 읽기 점검(레벨 읽기, 그룹, 인자 한계)을 지난다. 거부된 표본은 그 자리에서 그 줄의 오류이고, 거부된 확인 읽기는 끝 상태표의 "쓸 수 없음" 행이다 | 16.11절의 "읽기 호출", "엔진이 낸 호출도 지난다" |

### 16.26 주도 세션에 요청 (꾸러미 S2-N14 행 r1)

행 r2가 요청 3(`start`의 인자)과 4(알 수 없는 꼴의 최종 답)를 그대로 남긴다.

1. **`roles_to_open`과 `[identify]`.** 16.9절은 도는 부분에 `destructive` 동작이 있으면 `[identify]`의 조건이 읽는 역할을 연다고 하지만, `roles_to_open(plan)`은 계획만 받아 프로필의 조건도 동작의 효과 등급도 모른다. 행 r1은 아무 줄도 쓰지 않는 역할을 열고(1단계 그대로), 줄이 쓰는 역할은 그 부분이 돌 때만 연다. 그래서 `[identify]`만 읽고 돌지 않는 부분이 쓰는 역할은 열리지 않고, 그 신원 읽기는 열지 않은 역할의 읽기가 된다(엔진은 `UnexpectedInput`으로 답한다). 표면(계약 29d)을 바꿀지, 사전 점검이 그 실행을 거절할지 정해야 한다. (수정 회차가 답했다: 꾸러미 S2-C 결정 47절의 C4, `roles_to_open`이 레지스트리와 프로필을 받는다. 16.31절)
2. **(답함: 결정 49절의 2. 2단계의 한계이고 3단계 기록 계약이 닫는다, 묶음 B 동결의 이름 붙인 한계 9, `hbs_wire.md` 14.1절) 판정 줄이 없는 노드가 값 없는 이름을 읽을 때**(16.25절의 8). 동작, 대기, `start`, 반복은 줄 없이 돌지 않는다. 그 사실을 보일 기록 줄의 꼴이 없다(정직성 규칙 2).
3. **(답함: 결정 57절의 3. 묶음 B 동결의 이름 붙인 한계 7이다: 맞춘 인자는 보내지 않고, 3단계에 사용자 팩을 읽기 전에 `Engine::new`가 인자를 단 `start`를 거부한다. 2단계에는 매개변수가 있는 스트림을 선언한 팩이 없다. 계약 변경 S3-CS 행 CS-a가 그 거부를 넣었다: 3절의 3, `UnsupportedCause::StartArguments`) `start`의 인자.** `Effect::Subscribe`에 인자가 없어 `start … arg=v`의 인자를 보낼 수 없다. std 팩에서 매개변수가 있는 스트림을 `start`하는 기준은 없다.
4. **알 수 없는 꼴의 최종 답**(행 r1의 16.2절의 2, 행 r2 뒤의 16.2절의 1). 마지막 행이 `NotInThisStage`를 없애면 역할 없는 갈래는 `UnexpectedInput`과 `AlreadyFinished`뿐이다. 계획 7.4절의 "역할 없는 오류 갈래"를 어느 것으로 할지 정해야 한다. (행 r3이 `UnexpectedInput`으로 읽었다. 16.29절의 1)
5. (답함: 결정 57절의 1) 16.25절의 읽기 1~17의 확인.

### 16.27 꾸러미 S2-N14 행 r2가 정한 것 (스트림)

계약과 부록과 설계의 글이 정하지 않아 행 r2가 고른 읽기다. 주도 세션이 확인했다(S2-C 결정 57절). 기준 기록(`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `pair`, `demo_fan`, 그리고 `stream_faults`의 줄들)과 맞춘 것은 그 기록을 근거로 적었다.

| # | 정한 것 | 근거 |
|---|---|---|
| 1 | B16 (c)의 엔진 쪽: 시뮬레이션 실행에서 `TimeReached { now }`(호스트가 `sim.advance`의 답 `delivered_through_ns`를 넘긴 것, V5)는 `Done`으로 답한 모든 구독의 워터마크다. 장벽의 `Done` 답은 그 구독의 워터마크를 엔진 시계 끝으로 올리고(b), 실행 시계의 `through`가 올린다(a). 낮은 값은 아무것도 바꾸지 않는다(B17) | B16, V3. `stream_faults` 첫 step의 `through` 1 s는 (c)뿐이다 |
| 2 | 무장의 자리: 동작 노드는 가드의 선언 점검(`admit`: 효과 등급, 그룹, 묶음, 한계, 영역) 뒤, 사전 조건 읽기와 신원 읽기 앞에 무장한다. 선언만으로 거부된 동작에는 `subscribe`와 `mark` 줄이 없다. 블록 창, 호출 창, 감시는 그 줄에 닿을 때 무장하고 `s`(감시는 무장의 순간)는 마지막 장벽의 답 뒤의 엔진 시각이다. 사건 감시와 레벨 감시가 함께 있으면 레벨 감시의 첫 표본도 그 순간이다 | E1, T1. 16.22절의 4(선언만으로 거부할 것은 보내는 점검 앞). 사전 조건 읽기와 장벽의 차례는 정하지 않았다 |
| 3 | 창이 열리기 전에 온 항목(장벽의 답 뒤, 동작의 답 앞): 동작을 보내기 전에 온 항목은 `js` 이하의 순간에 넘겨졌다(엔진 시계는 뒤로 가지 않는다, 4.2절). 그래서 줄마다 가장 늦은 넘긴 순간의 항목만 상수 메모리로 쥔다(안에 든 수, 첫 정하는 항목). 창이 바로 그 순간에 열리면 그것을 세고 정하며, 늦게 열리면 모두 창 이전이다. FX-ENG2(판단 D-2): 지연 없는 창의 `js`는 동작을 보낸 순간 `s`다. 동작을 보낸 뒤 답 앞에 온 항목(응답과 경주한 사건)은 `[s, …]`에 대어 세고 정한다. 벤치에서는 보냄과 답 사이에 시간이 있어 그런 항목이 창 안에 들고, 시뮬레이션에서는 보냄과 답이 한 순간이라 그 규칙이 같은 답을 준다. 전의 규칙은 그런 항목을 창 이전으로 버렸다. 그런 항목이 정한 판정 줄은 사건을 받을 때가 아니라 창이 열릴 때(동작 줄 뒤에) 쓴다: 판정 줄의 `window`가 `d`를 알아야 한다. 주도 세션이 받아들였다(꾸러미 S2-C 결정 47절의 C7, 16.3절에 적었다) | 16.3절 "사건이 정한 판정은 그 사건을 받을 때 기록된다", E3, 16.16절(메모리 상수). `stream_faults` 둘째 step(동작의 답 앞의 항목이 `samples` 1) |
| 4 | E3의 `e`: 항목의 `clock`이 실행 시계이고 알린 이른 쪽 경계가 있으며 넘긴 순간 이하이면 그 경계, 아니면(다른 시계, `null`, 넘긴 순간보다 늦은 경계) 그 줄을 무장한 장벽의 엔진 시계 끝이다 | E3은 다른 시계만 말했다. `[null, ns]`와 거꾸로 선 구간은 정하지 않았다 |
| 5 | "안"은 `[e, a]`가 `[js, je]` 안에 통째로 드는 것, "걸침"은 안이 아니면서 겹치는 것이다(어느 끝이든, 지연 없는 창의 `js`도). 걸친 맞는 항목은 판정 불가(가장자리에 걸침), 겹치지 않는 항목은 아무것도 정하지 않고 세지 않는다 | E6("지연 창이면 `js`에도"), 3.4.4절의 `unknown_earlier_bound`(지연 없는 창의 `s` 앞에서 시작하는 증거가 걸침) |
| 6 | E6의 "장벽 뒤에 아무것도 보지 못함"(판정 불가(표본 없음)): 장벽의 `mark_seq` 뒤의 차례 번호인 메시지가 하나도 오지 않았고(항목이 없어도, 다른 시계의 워터마크만 지녀도 메시지는 본 것이다) 워터마크가 무장할 때의 값(장벽 자신의 (b)) 위로 오르지 않았다. 덮음이 온전한지를 먼저 본다. 장벽 자신의 워터마크 위로 아무것도 오지 않았으면 판정 줄에 `through`가 없다(결정 47절의 C2, 16.32절의 6) | E6, 3.4.4절의 `absence_nothing_observed`와 `foreign_clock_watermark`(관측 공백) |
| 7 | 항목 하나를 줄이 보는 차례: 자리(겹치지 않으면 끝: 기록되고 판정하지 않는다), 거르개(필드가 없거나 견줄 수 없으면 오류, 다르면 그 줄의 항목이 아니다), 안이면 센다, 고른 필드(없으면 오류). 수정 회차가 자리를 거르개 앞에 두었다(결정 47절의 C6, 16.32절의 7). `let`은 안이면 값, 걸치면 가장자리에 걸침. 판정 줄은 그다음 "모름" 낱말이나 약한 근거의 오른쪽(X3)이면 판정 불가(약한 근거), 조건(견줄 수 없으면 오류, 맞지 않으면 끝), 맞는 항목의 약한 출처면 판정 불가(약한 근거, 걸친 것보다 먼저), 걸치면 가장자리에 걸침, 아니면 `expect` 통과, `never` 실패. FX-ENG4: `expect`에서 판정 불가(약한 근거)의 두 자리는 줄을 끝내지 않고 그 출처를 쥔다(E8) | E4, E8, L5, X3과 5.3절의 표본 차례 |
| 8 | 메시지 하나의 차례: 그 메시지의 `event` 줄, 잡기마다의 `Capture`, 그 메시지의 워터마크(판정 줄의 `through`에 든다), 차례 번호와 `Raw` 항목의 덮음, 그다음 항목 차례로, 한 항목 안에서는 줄 차례로(테스트의 감시, 그다음 현재 노드의 창 차례, 줄 차례) | W2. `s1_boot`(300 ms의 `through`가 판정 줄에), `suite`(통과 줄 뒤에 같은 항목의 `let`) |
| 9 | `je`의 판정: 엔진 시계가 `je`에 닿으면(어느 답이든) 그 순간의 표본보다 먼저 연 창의 사건 줄을 끝에서 정한다. 그 판정이 멈추게 하면 창의 줄처럼 그 순간의 읽기를 마친 뒤 멈춘다. `je`가 남은 사건 줄은 대기의 목표가 된다 | E6, E7, 5.5절 |
| 10 | 스트림 메시지가 낸 멈춤: 창 줄의 실패와 판정 불가는 그 메시지의 순간 `a`의 읽기를 마친 뒤, 오류와 감시 위반은 걸린 교환이 답한 뒤 곧바로(그 순간의 다른 읽기를 기다리지 않고) 멈춘다. 가드의 사전 조건·신원 읽기와 그 동작 사이에 온 위반이면 그 동작은 나가지 않는다. 엔진은 걸린 교환의 답이 온 뒤에만 다음으로 간다 | 16.3절, T2, 16.25절의 4 |
| 11 | 사건 감시를 풀 때: 레벨 감시의 닫는 표본 뒤에, 정해지지 않은 사건 감시의 스트림마다(줄 차례로 그 첫 감시의 단계로) 닫는 장벽 하나, 그다음 저마다 `je` = 푸는 순간으로 끝에서 정한다. 푸는 동안 정해진 감시는 아무것도 멈추지 않는다. 구독이나 장벽이 `done`이 아닌 감시는 무장할 때 곧바로 판정 불가(관측 공백), `window`는 [무장, 무장]이다 | T3, E2. 16.25절의 4(정해진 감시의 창은 정한 순간까지) |
| 12 | 빈틈(B12): 메시지의 `seq`가 그 구독의 앞 메시지(장벽과 상관없이) 더하기 1이 아니면 빈틈이고, 그때 무장한 줄의 덮음을 깬다. `Raw` 항목은 장벽의 `mark_seq` 뒤의 메시지에 있으면 깬다 | B12, E5 |
| 13 | `Marked`의 `mark_seq`는 `Done`일 때만 있고 `Done`이면 반드시 있다. 어긋나면 받지 않는다 | 16.1절 "`mark_seq`는 `Done`일 때만" |
| 14 | `Stream`은 걷기 동안과 끝 안전화 동안 받는다. 끝 안전화에서는 아무 줄도 관찰하지 않는다: 기록되고 증거가 아니다(T4) | 16.3절 "`Started` 뒤 `Finished` 전 어느 때든" |
| 15 | 잡기(H4): 시작한 핸들마다, 그 스트림의 메시지마다 그 `event` 줄 하나를 `Capture`로 낸다. `stop`과 `attach`의 `items`가 그 줄의 수다. 멈춘 뒤에는 잡지 않는다 | H4, `s3_cycle`의 `items` 6과 첨부 여섯 줄 |
| 16 | 맞춤(3절): 파생 읽기는 `NotInThisStage`(16.2절의 2. 행 r3이 그 줄의 역할로 `ContextMismatch`로 바꿨고, 수정 회차가 결정 47절의 C8대로 `Unsupported`의 `DerivedReading`으로 바꿨다, 16.33절). 설계가 사건 읽기를 두지 않는 자리의 관찰은 그 줄의 역할로 `ContextMismatch`다. 계획기는 창 안 `always`와 `watch always`의 사건 읽기를 그 줄에서 `always-on-event`로 거부하므로(꾸러미 S2-C 결정 49절의 1, 꾸러미 S2-N9c, `hbs_plan.md` 13.6절) `build`를 거친 계획은 그 꼴을 들지 않는다: 이 답은 E9의 방어로 남는다(16.28절의 요청 2) | E9 "엔진에는 그 길이 없다", 설계 6.6절 |
| 17 | 사건 줄의 오류 판정에도 `through`(정할 때의 워터마크)를 적는다. 약한 근거와 "모름"은 거르개를 지난 안이나 걸친 첫 항목에서 판정 불가다(FX-ENG4: `never`만. `expect`는 `je`에서, E8) | 16.13절 "사건 관찰자만"; 오류 행은 정하지 않았다 |
| 18 | 포트를 잃으면 걸린 장벽은 호출처럼 줄을 받는다(`unknown`이나 `not_sent`, `mark_seq` 없음). 무장한 관찰자의 판정 줄은 쓰지 않는다. 주도 세션이 5.8절의 3을 맞다고 했다(결정 47절의 C3, 16.15절의 `port_lost_in_stream` 행). FX-PORT가 바꿨다: 그 줄은 판정 없이 `not_evaluated(port_lost)`다(17.12.4절) | 5.8절, `hbs_record.md` 16.5절의 읽기 6 |

- **확인.** 16.14절의 쌍둥이 포트(구독, `take_events`와 순간·구독·낸 차례의 메시지, 순간을 나눈 메시지의 마지막에만 `through`, 대기의 V3, 장벽 앞의 비우기)를 시험 안에 짜서 `s1_boot`, `s2_flash`(이미지 사실과 함께), `s3_cycle`, `suite`, `pair`(`--tag pair`), `demo_fan`을 돌리면 이 행의 엔진이 `events_<id>()`의 몸과 줄마다 같은 줄을 낸다. 그 시험은 마지막 행(시나리오)의 몫이라 이 행은 커밋하지 않았다.

### 16.28 주도 세션에 요청 (꾸러미 S2-N14 행 r2)

1. **파생 읽기의 추출기.** `hbs_catalog.md` 16.4절은 `number`의 패턴 문법을 "엔진의 것(계약 29d)"이라 하지만 이 문서에 없다. 엔진은 지어내지 않고 그런 관찰을 `NotInThisStage`로 둔다(16.2절의 2). 마지막 행이 `NotInThisStage`를 없애려면 그 글(패턴의 문법, 뽑는 수, 단위를 붙이는 규칙, 맞지 않는 줄의 답)이나 다른 답(사전 점검의 거부 등)이 필요하다. (행 r3이 그 글 없이 `ContextMismatch`로 두었다. 수정 회차가 답했다: 결정 47절의 C8, 3절의 `Unsupported`, 16.33절)
2. **계획기가 받던 사건 읽기의 `always`.** E9는 사건 읽기의 `always`와 `expect … for`가 엔진에 오지 않는다고 하지만 이 행 때의 계획기는 창 안 `always uart.line …`와 `watch always uart.line …`을 받았다(`for`만 `hold-on-event`). 엔진은 그런 계획을 그 역할의 `ContextMismatch`로 받지 않는다. 계약 25의 진단이 필요한지 정해야 한다. (결정 47절은 이것을 정하지 않았고, 요청은 16.33절의 요청 1로 남았다. 결정 49절의 1이 답했다: 계약 25의 정적 검사가 그 줄을 `always-on-event`로 거부한다, 꾸러미 S2-N9c, `hbs_plan.md` 13.6절. 엔진의 `ContextMismatch`는 E9의 방어로 그대로다)
3. **그룹 멤버인 사건 읽기의 구독.** 16.11절의 2(그룹)는 호출의 점검이고 구독은 호출이 아니다(`CheckedCall`이 없다). 이 행의 엔진은 구독에 그룹을 보지 않는다(`stream_faults` 넷째 step의 `main.trip`은 상대가 거절한다, `hbs_record.md` 16.5절의 읽기 11). C7 동안 제품 길의 열기는 그룹을 비우므로, 그룹 멤버의 사건을 관찰하는 실행도 구독은 나간다. 구독에도 그룹 점검을 둘지 정해야 한다. (수정 회차가 답했다: 결정 47절의 C5, 16.11절의 "구독", 16.31절)
4. **3.4.4절의 두 행을 지은 법.** 시뮬레이션 실행에서는 `je`에 닿는 시각이 언제나 `sim.advance`의 답이라 워터마크가 `je` 이상이다(16.27절의 1, `hbs_record.md` 16.3절). 그래서 `absence_without_watermark`, `fail_without_watermark`, `foreign_clock_watermark`, `absence_nothing_observed`는 같은 창의 레벨 줄의 읽기를 `je` 너머에 답해 엔진 시계가 대기의 답 없이 `je`를 지나게 지었다. `absence_nothing_observed`의 "쓸 수 있는 장벽 답 없음"은 `done`이 아닌 장벽이면 E2(관측 공백)와 어긋나므로 장벽 자신의 워터마크를 "본 것"으로 세지 않는 것으로 읽었다(16.27절의 6). (수정 회차가 답했다: 결정 47절의 C2, 판정 줄에 `through`가 없다. 16.32절의 6)
5. 16.27절의 읽기 1~18의 확인. 특히 3(창이 열리기 전의 항목이 정한 판정은 창이 열릴 때 쓴다)은 16.3절의 "사건을 받을 때 기록된다"를 동작의 답 앞에 온 항목에서 지킬 수 없어 고른 것이다. (수정 회차가 답했다: 결정 47절의 C7, 16.3절. 읽기 1~18은 결정 57절의 1이 확인했다)

### 16.29 꾸러미 S2-N14 행 r3이 정한 것 (시나리오와 마무리)

계약과 부록과 설계의 글이 정하지 않아 행 r3이 고른 읽기다. 주도 세션이 확인했다(S2-C 결정 57절). 시나리오의 기준 기록(행 j1)과 다르게 답해야 하는 곳은 없었다: 엔진은 일곱 기록의 엔진 줄을 줄마다 그대로 낸다.

| # | 정한 것 | 근거 |
|---|---|---|
| 1 | 이 판이 모르는 꼴(계약 25 뒤의 `#[non_exhaustive]` 갈래)이 든 계획의 답은 맞춤 앞의 `UnexpectedInput { detail }`이다. 역할을 대지 않는다. 역할 없는 갈래 둘 가운데 `AlreadyFinished`는 끝난 엔진의 것이고, 그런 계획은 이 판의 계획기가 짓지 못하므로 호출자의 결함이다(`hbs_cli.md` 8.4절의 "내부 결함") | 꾸러미 S2-C 계획 9절의 S1-11 F5 행("the wildcard arm answers an error variant without a role"), 16.26절의 요청 4 |
| 2 | 파생 읽기(`Reading::derived`)를 관찰하는 계획은 3절 4번에서 그 줄의 역할로 `ContextMismatch`다. 선언이 그 읽기에 필드를 달아도 그렇다(`fit.rs`의 `reading_fits`). 추출기의 글이 없으므로 엔진은 그 값을 셈하지 않는다. (수정 회차가 바꿨다: 결정 47절의 C8, 3절의 `Unsupported`의 `DerivedReading`, 16.33절) | 3절 4번("필드가 그 타입에 있다"), `hbs_catalog.md` 16.5절(파생 읽기에는 필드가 없다), 16.28절의 요청 1, 사건 읽기를 두지 않는 자리의 답(E9, 16.27절의 16)과 같은 꼴. 사용자에게 보이는 글은 16.30절의 요청 1 |
| 3 | 16.14절의 쌍둥이 포트를 시험 안에 짰다(`tests/stage_two/scenarios.rs`의 `Served`). 세계를 지을 때(시각 0) 난 사건은 구독이 없으므로 버린다. 대기는 `next_event_time`의 걸음으로 가고 구독이 받는 항목이 걸린 첫 순간에 멈춘다. 안전 요청은 저장된 항목마다 `invoke` 뒤에 사건을 꺼내 답 앞에 넘긴다. 메시지의 `at`은 그 사건의 순간이다(C12). 한 메시지의 항목은 32개까지다(`EVENT_ITEMS_MAX`, 엔진의 시험은 `hbs_wire`를 보지 않으므로 손으로 적은 값) | 16.14절, `hbs_sim.md` 21.2절, 꾸러미 S2-C 결정 33절의 5와 39절의 6 |
| 4 | `stream_faults`의 각본 포트(`Replay`)는 대화록의 요청을 차례로 대 보고(다른 요청이면 시험이 진다) 호스트가 대응한 꼴로 답한다: 오류 답 `rejected`는 `AdapterRejected { kind: rejected, text: <detail> }`, 모르는 구독의 메시지(`u3`)는 걸린 대기의 답으로 `PortLost { subscription_unknown, "u3", now: 3.5 s, outstanding: None }`(대기에는 줄이 없다, 5.8절), 읽지 못한 항목은 `stream_faults_raw.lines`의 원문, 다른 시계의 워터마크는 `Understood { 3 s, adapter }`. 열기의 순서, 채널, 그룹, 정격은 대화록이 알린 것이다: 수정 회차부터 시험이 대화록의 `device.open` 답에서 손으로 적고(F14), 쌍둥이의 선언에서 짓지 않는다. 순서는 `roles_to_open`의 답과 견준다. `log`와 credit은 호스트의 것이라 엔진에 오지 않는다 | `hbs_cli.md` 21.3절, 21.5절의 `subscription_unknown`, 5.8절. `stream_faults.transcript` |
| 5 | `s2_flash`의 이미지 사실은 `app`이 `Present`이고 다이제스트가 `digest_image_ecu_a()`, 구간이 `0x08000000 ..= 0x0800000F`다 | `hbs_files.md` 15절. 엔진의 시험은 `hbs_files`를 보지 않는다 |
| 6 | `demo_fan_limit`의 엔진 몫: 계획이 돌 수 없어(`into_runnable`이 `Err`) 엔진은 그 실행을 받지 않고, 기준 기록에 엔진의 줄이 없다(머리, `refused`, 꼬리는 호스트의 것). 가드가 팩의 한계 종류(`speed`)를 실행의 프로필로 잡는 것은 한계가 넓은 프로필로 지은 같은 파일을 `rig_a`로 돌려 보인다: 거부의 항목이 정적 거부의 한계 주석(`limit.fan_speed.max`, 3000 rpm, 3500 rpm, `arg:speed`)과 같고 호출이 없다 | 11절의 `limit_runtime`과 같은 짓는 법(15절의 13). ACC-2.6의 프로세스 없는 부분 |
| 7 | 컴파일 때 단언 `MAX_SCOPE_DEPTH >= 2 + MAX_CALL_DEPTH + MAX_LOOP_DEPTH`는 `src/lib.rs`에 있다(`hbs_record`, `hbs_catalog`, `hbs_plan`의 상수) | 꾸러미 S2-C 결정 31절의 9, 35절의 7 |

**계약 24의 멤버마다 엔진이 따르는 곳**(꾸러미 S2-C 결정 23절의 16: 어느 것도 소리 없이 버리지 않는다).

| 멤버 | 엔진이 하는 일 | 시험 |
|---|---|---|
| 읽기 인자(`Reading::params`, 레벨의 질의 인자) | 3절 4번: 이름이 그 읽기의 매개변수이고 필수가 모두 있다. L4: `device.invoke`의 `args`로 싣고 `read` 줄의 `args`에 적는다. 한계가 붙은 읽기 인자는 가드의 3번과 4번(16.11절 "읽기 호출". std 팩에는 없다) | `forms`(인자 있는 읽기), `scenarios`의 `s2_flash`(`probe.read32 addr`) |
| 기본값이 있는 인자(`Param::default`) | 줄의 인자는 계획의 결합이 채우고(`PlanValue::Default`) 엔진은 그 값을 보내고 가드에 대고 줄에 적는다(16.11절 "값"). `[identify]`의 조건은 엔진이 맞춤에서 선언 차례로 채운다(F35) | `forms`(기본값), `guard`(F35), `s2_flash`(`mask`) |
| 사건 읽기의 거르개(`Param::filter`) | E4. 맞춤은 사건 읽기의 인자마다 거르개를 요구한다 | `streams`(거르개 인자), `s3_cycle` |
| 그룹 멤버(`Verb::group`, `Reading::group`, `Stream::group`) | 가드의 2번(`group_not_offered`, 동작과 읽기). 구독도 그 점검을 지난다(수정 회차, 결정 47절의 C5: 16.11절의 "구독"). 제품 길의 열기는 열기 답의 그룹을 엔진에 준다(`hbs_cli`의 `reply::opened`, `hbs_cli.md` 11.3절, S2-N16b부터): 연 끝점이 알리지 않은 그룹의 호출과 구독은 거부된다. S2-N16b 앞(C7 동안)의 제품 길은 그룹을 비워 주었다(꾸러미 S2-C 결정 39절의 9) | `guard`(`group_not_offered` 동작, 읽기, `a_subscription_of_a_group_not_offered_is_not_asked_for`) |
| 스트림(`DeviceType::streams`, `Stream::records`, `Stream::params`) | `start`의 맞춤(3절), 구독, 잡기(H4). `start`의 인자는 보낼 자리가 없다(16.26절의 요청 3): 묶음 B 동결의 이름 붙인 한계 7이다(꾸러미 S2-C 결정 57절의 3, `hbs_wire.md` 14.1절) | `s3_cycle`(첨부), `streams`(잡기) |
| 사건(`ReadingClass::Event`, `Reading::default_field`) | E1~E10, 창 안 `let`, `watch never`. 필드를 쓰지 않으면 기본 필드(E4). 파생 읽기는 이 판의 엔진이 돌리지 않는다(`Unsupported`의 `DerivedReading`, 결정 47절의 C8, 16.2절의 2) | `streams`, `s1_boot`, `suite`, `demo_fan` |
| 정격(`Twin::rating`, 연 끝점의 `OpenedRole::ratings`) | 가드의 4번(`intersect`, `above_max`의 `limit`이 `rating`). 제품 길의 열기는 열기 답의 정격을 엔진에 준다(`reply::opened`, S2-N16b부터): 정격과 묶음이 함께 선다. S2-N16b 앞(C7 동안)의 제품 길은 정격을 비워 묶음만 섰다 | `guard`(`rating_refused`) |
| 상태 쌍(`Verb::pair`) | H1, H2: 쌍의 보유와 범위 끝의 놓기(역할의 안전 동작, 가드를 지난다) | `scopes`(`release_*`), `suite` |
| "모름" 낱말(`ReadingField::not_known`) | L5: 판정, 감시, `wait until`, `let`, 신원(`not_known`), 끝 상태표 | `declarations`, `guard`(`identity_unreadable`) |
| 쪽에 따른 효과(`EffectDecl::BySafeSide`), 위치의 안전 상태(`SafeDecl::ByRole`, `SafeDecl::None`) | 3절, 16.11절의 1, 16.12절 | `fitting`, `declarations` |
| 범위(`Param::range`) | 글자, `$dut`, `for each`의 값은 계획기의 `range-exceeded`(`hbs_plan.md`)다. 수정 회차(결정 47절의 C9)부터 가드가 보내는 모든 인자의 값을 선언된 타입과 범위에 대고 밖이면 `arg_unfit`으로 거부한다(16.11절의 4). 슬롯(`let`)의 값이 그 길로 실행 때 막힌다 | `slots`(`an_argument_a_let_filled_is_held_against_its_declared_type_and_range`, `a_reading_argument_a_let_filled_is_held_against_its_declared_type`), `guard`(`an_address_or_image_argument_of_another_type_is_refused`) |
| 그 밖(`Verb::confirmed_by`, `outputs`, `timing`, `typical`, `Param::primary`, `title`, `help`, `DeviceType::units`, 쌍둥이의 멤버) | 엔진의 일이 아니다: `confirmed_by`는 계획기의 `stimulus-unconfirmed`이고 엔진은 그 표시를 E7의 주석으로 옮길 뿐이다. 엔진이 그 읽기를 부르지 않으므로 사전 점검도 그 쌍둥이 항목을 요구하지 않는다(`hbs_plan.md` 6.2절, 단계 전체 검토의 e2e-4). 단위는 계획기가 묶은 값을 `Quantity::compare`로 견준다. 쌍둥이는 `hbs_sim`의 것이다 | |

### 16.30 주도 세션에 요청 (꾸러미 S2-N14 행 r3)

1. **파생 읽기가 사용자에게 보이는 글.** `hbs check`와 사전 점검은 파생 읽기를 받으므로(`hbs_plan.md`: "파생 읽기는 엔진의 것이다"), `expect uart.number …`가 든 파일은 검사를 지나고 `hbs run`에서 엔진이 `ContextMismatch { role: uart }`로 받지 않는다. 그 글은 `hbs_cli.md` 8.4절의 "내부 결함: 계획의 역할 uart이 선언과 맞지 않는다"다: 내부 결함도 선언의 어긋남도 아니다. 추출기의 글(패턴의 문법, 뽑는 수, 단위, 맞지 않는 줄의 답, 계약 29d)이나 계약 25의 정적 또는 사전 점검 거부가 있어야 정직한 글이 된다. (수정 회차가 답했다: 결정 47절의 C8. 엔진은 그런 계획을 `Unsupported`의 `DerivedReading`으로 받지 않고, 글은 `hbs_cli.md` 8.4절의 `쓸 수 없음(<역할>.<읽기>: 이 판의 엔진은 파생 읽기를 읽지 않는다)`이다, 16.33절)
2. **슬롯 값의 범위.** `hbs_plan.md`의 `range-exceeded` 행은 "슬롯의 값은 실행 때의 일이다"라 하지만 이 문서(16.11절의 가드)에는 `Param::range`의 규칙이 없다. 그래서 `let`의 값이 범위 밖인 인자는 엔진이 막지 않는다(한계가 붙었으면 한계는 본다). 가드의 점검으로 둘지 정해야 한다. (수정 회차가 답했다: 결정 47절의 C9, 16.11절의 4, 16.31절)
3. **범위 밖의 낡은 글**(이 행의 범위는 `hbs_cli.md`의 그 행뿐이다). `hbs_cli.md` 8.4절 끝의 글머리(`Engine(NotInThisStage)`를 든다, 꾸러미 S2-C 결정 46절의 6: S2-N16b), 20.11절의 "`EngineError::NotInThisStage`의 8.4절 글(`the_engine_and_fold_errors_have_the_words_of_8_4`에 더했다)", 21.7절의 "이 판의 엔진은 스트림이 있는 계획에 `NotInThisStage`로 답한다". (결정 47절의 C11: 셋 모두 S2-N16b의 몫이다. S2-N16b가 고쳤다)
4. 행 r1의 요청(16.26절의 1~3, 5)과 행 r2의 요청(16.28절의 2~5)은 그대로 남는다. (그 뒤에 모두 답했다: 16.26절과 16.28절의 각 항목)
5. (답함: 결정 57절의 1) 16.29절의 읽기 1~7과 계약 24의 멤버 표의 확인.

### 16.31 꾸러미 S2-N14 수정 회차 행 r1이 정한 것 (가드와 안전, 꾸러미 S2-C 결정 47절)

검토(`review.md`, `53aaa6f`)의 결함과 계약의 문제를 결정 47절이 판정했고(`fix.md`), 행 r1이 그 가운데 F1(차단), C9(F4, F7 포함), C10, C4, C5, F10을 고쳤다. 판정은 결정의 것이고, 아래 자리와 꼴은 이 행의 읽기다. 주도 세션이 확인했다(꾸러미 S2-C 결정 49절).

| # | 정한 것 | 근거 |
|---|---|---|
| 1 | 선언된 값의 점검은 16.11절 4번의 앞쪽이다: 3번(묶음, 선언만으로 거부할 것) 뒤, 실제 한계 앞. 보내는 모든 인자를 본다(글자, 프로필의 값, 기본값, 이름의 값): 계획기가 본 값도 엔진이 받은 선언에 다시 댄다. 거부할 인자를 인자 차례로 모두 모아 `arg_unfit` 하나다. 동작 호출과 읽기 호출에 선다 | 결정 47절의 C9("슬롯에서 온 인자를 실행 때 선언된 타입과 범위에 견주고, 밖이면 그 호출을 거부한다"), F1("선언된 타입과 다른 값을 지닌 `address`·`image` 인자는 … 거부다"), 3절("장비 호출의 점검은 계획이 아니라 선언에서 온다"). `limit_refused`가 값을 모두 모으는 꼴 |
| 2 | 타입은 값의 꼴로 본다: 양은 선언된 차원, 열거는 그 낱말 가운데 하나, 역할은 실행 프로필에서 그 타입 이름의 역할, 이미지는 경로 값. 이 판이 모르는 타입은 맞지 않는다(fail-closed). 범위의 끝과 견줄 수 없는 값은 범위 밖이다 | `hbs_plan.md`의 결합 규칙(값과 그 타입), 계획기의 `range_fault`(견줄 수 없는 끝은 `value-type`) |
| 3 | 5번의 영역은 4번이 그 타입임을 본 주소 값과 경로 값만 받는다(`Write`). 그래서 영역 점검에 열린 갈래가 없다 | F1(행 검토가 짚은 `_ => {}` 갈래) |
| 4 | 새 거부 낱말은 `arg_unfit` 하나다. 멤버는 `refusal` [{`from`, `got`}]이고 세 멤버 이름은 `limit_refused`의 것과 같다: 새 전송 키는 없다(`hbs_record.md` 4.3절, 18.1절, `hbs_wire.md` 19.1절) | 결정 47절의 C9("맞는 것이 없으면 새 낱말 하나"). 기존 낱말 가운데 `incomparable`은 한계 종류를, `outside_region`은 주소 구간을 지녀 타입이나 범위 밖의 값을 적을 자리가 없다 |
| 5 | `repeat`의 회차와 시간은 노드가 시작할 때 본다: 회차는 0..=`MAX_REPEAT`의 정수, 시간은 `to_nanos`가 받는 양. 밖이면 그 노드의 오류이고 그 꼴은 오류로 값을 내지 못한 이름의 꼴(16.25절의 8)과 같다: 노드의 판정 줄은 오류, 본문과 `setup`은 `stopped_on_error`, `teardown`은 이어간다. 창의 길이, 지연, `for`는 그 창을 단 노드(동작, 블록 창, `call`, `start`)가 무엇이든 보내기 전에 본다. 값을 내지 못한 이름이 창의 시간이면 X3대로다(앞에는 걸린 입력이 없는 자리에서 엔진이 `UnexpectedInput`으로 멈췄다) | 결정 47절의 C9("그 노드의 오류(원인과 함께)이고 말없이 0이나 다른 값으로 바꾸지 않는다"), F4, F7, `hbs_plan.md` 4.6절(시간의 정적 규칙) |
| 6 | 가드가 거부한 구독은 호스트에게 묻지 않는다. 그 `subscribe` 줄은 `t`와 `clock`이 없고 결과 `not_sent`, 자세한 것 {`kind`: `group_not_offered`, `text`: 그룹}이다. 스트림 번호는 쓰인다. 그 구독은 `done`이 아닌 구독이라 관찰자는 E2, `start`는 H3대로다 | 결정 47절의 C5. `subscribe` 줄의 결과는 `safe_plan`의 철자라 `refused`가 없다(`hbs_record.md` 4.2절): 호스트가 보내기 전에 거절한 구독(B8의 `stream_budget`)과 같은 결과와 자세한 것으로 적었다. 시각은 다르다: B8의 거절은 `Subscribed`의 `at` [지금, 지금]으로 와서 그 줄에 `t`와 `clock`이 있고, 가드의 거부에는 둘 다 없다 |
| 7 | `roles_to_open(plan, registry, dut)`은 `Engine::new`의 맞춤을 그대로 하고 그 답의 역할 목록이다. `[identify]`의 조건이 읽는 역할은 그 조건의 왼쪽 `Operand::Reading`의 역할이고, 도는 부분(역할을 여는 그 부분)에 `destructive` 동작이 있을 때만 더한다 | 결정 47절의 C4("`roles_to_open`이 그것을 알 수 있게 표면을 넓힌다"), 16.9절 |
| 8 | `Unsupported`는 맞춤의 모든 `ContextMismatch` 뒤에 계획의 역할 차례로 첫 역할에 선다. 필수 매개변수만 그 갈래다(기본값이 있는 매개변수는 아니다) | 결정 47절의 C10, C8("그 선언을 이름 짓는 정직한 갈래로 `Engine::new`가 거부"). `hbs_cli.md` 8.4절의 글 |

**시험**(`tests/stage_two/`). `guard`: `an_address_or_image_argument_of_another_type_is_refused`(F1: 정수 주소와 글 이미지, 영역도 신원 읽기도 호출도 없다), `an_image_across_a_region_or_unreadable_is_refused`(F10: 영역 끝에 걸친 구간, 읽지 못한 이미지), `a_subscription_of_a_group_not_offered_is_not_asked_for`(C5: 사건 읽기와 `start`), `a_destructive_call_opens_the_roles_its_identity_reads`(C4). `slots`(새 파일): `an_argument_a_let_filled_is_held_against_its_declared_type_and_range`, `a_reading_argument_a_let_filled_is_held_against_its_declared_type`(C9), `a_repeat_count_outside_zero_to_max_repeat_is_the_nodes_error`(F4), `a_time_a_let_read_below_zero_is_the_nodes_error`(F7). `declarations`: `a_safe_verb_with_a_required_parameter_is_not_run`(C10). 하네스의 `Case::plan_registry`는 계획을 다른 레지스트리로 짓고 엔진과 쌍둥이에 사례의 것을 준다(11절의 `args_mismatch`와 같은 짓는 법).

**주도 세션에 요청**

1. **(답함: 결정 49절의 2. 2단계의 한계이고 3단계 기록 계약이 닫는다, 묶음 B 동결의 이름 붙인 한계 9, `hbs_record.md` 19.4절) 판정 줄이 없는 노드의 오류의 원인.** `wait $d`와 `repeat $n`이 그 값 때문에 오류일 때 그 원인을 적는 줄의 꼴이 없다: 기록에는 그 값을 채운 `let` 줄과 흐름 `stopped_on_error`만 남는다(16.26절의 요청 2와 같은 빈자리). 이 행은 새 낱말을 C9의 거부 하나만 받았으므로 줄을 더하지 않았다.
2. **(답함: 결정 49절의 3, 확인했다) 거부된 구독의 꼴.** 6행의 `not_sent`와 자세한 것을 확인해야 한다. 호출이면 가드의 거부는 결과 `refused`이고 그 줄은 오류다. 구독은 E2대로 판정 불가(관측 공백)다.
3. **(답함: 결정 49절의 4, 3단계 안전 관문의 목록) 안전 동작의 기본값.** 엔진은 해제와 저장하는 안전 계획에서 안전 동작을 인자 없이 부르고 선언된 기본값도 채우지 않는다(F35는 `[identify]`의 조건에만 섰다). std 팩의 안전 동작에는 매개변수가 없어 지금은 닿지 않는다.
4. (답함: 결정 49절) 위 1~8행의 확인. `UnsupportedCause`에는 행 r3이 파생 읽기의 갈래를 더한다(결정 47절의 C8). (행 r3이 더했다: `DerivedReading`, 16.33절)

### 16.32 꾸러미 S2-N14 수정 회차 행 r2가 정한 것 (판정과 흐름, 꾸러미 S2-C 결정 47절)

검토(`review.md`, `53aaa6f`)의 결함과 계약의 문제를 결정 47절이 판정했고(`fix.md`), 행 r2가 그 가운데 F2, F3, F8, F9, F11, F12와 C2, C3, C6, C7을 고쳤다. 판정은 결정의 것이고, 아래 자리와 꼴은 이 행의 읽기다. 주도 세션이 확인했다(꾸러미 S2-C 결정 49절).

| # | 정한 것 | 근거 |
|---|---|---|
| 1 | 멈춤 둘이 한 순간에 오면 본문을 먼저 멈추게 한 것이 흐름, 미평가의 이유, 나가는 모든 범위의 `leave`를 정한다. 기다리는 멈춤(창 줄의 실패, `setup`에서 창 줄의 판정 불가)은 그 순간의 읽기를 마칠 때까지 기다리고, 그 사이에 곧바로 멈추는 것(오류, 감시 위반)이 오면 그 자리에서 멈추되 이유는 먼저 온 것을 따른다. `on fail continue`의 실패는 가장 안쪽 step만 멈추므로 본문을 멈추게 한 것이 아니다: 같은 순간의 오류나 위반이 본문을 멈추고 흐름(`stopped_on_error`, `stopped_on_watch`)과 이유(앞의 오류, 앞의 실패)를 정한다. 스트림 메시지가 교환이 걸린 동안 낸 곧바로 멈춤은 그 교환의 답보다 먼저 왔다: 그 답이 `done`이 아니어도 그 멈춤이 정한다. 한 번 쓴 멈춤은 남지 않는다(다음 걸음에 빈 부분을 다시 멈추지 않는다) | 결정 47절의 F2, 5.5절("이유는 먼저 온 실패를 따른다", "본문을 먼저 멈추게 한 것이 `flow`와 미평가의 이유를 정한다"), T2, 설계 6.7절 "오류와 watch 위반은 언제나 정리로 간다" |
| 2 | 노드 사이에서(앞 노드가 끝나고 다음 노드가 시작하기 전에) 본문이 멈추면, 시작하지 않은 그 노드의 판정 줄도 미평가다 | 5.5절의 "돌지 않은 판정 줄", 16.25절의 3 |
| 3 | 멈춤이 돌지 않게 한 `let`(남은 노드, 시작하지 않은 반복의 몸, 열린 창에서 값을 얻지 못한 창 안 `let`)은 그 멈춤에 따라 값이 없다: 미평가(앞의 실패)로 멈추면 그 이름을 읽는 줄은 미평가(앞의 실패)이고, 미평가(앞의 오류)로 멈추면 오류다. `setup`이 멈춰 돌지 않은 본문의 `let`은 앞의 오류다. 값이 없는 이름 때문에 돌지 않은 노드의 `let`과, 인자(사건이면 거르개)가 값이 없는 이름인 창 안 `let`은 그 이름과 같은 이유로 값이 없다. 반복의 앞 회차가 준 값은 멈춘 회차의 값이 아니다 | 결정 47절의 F3, X3 "그것을 멈춘 것에 따라 미평가(앞의 실패)나 오류다. `on fail continue`에서도", `let` 이름의 범위(계획기: 테스트, 반복 안의 것은 그 몸) |
| 4 | 감시를 무장하는 동안(다른 스트림의 장벽이 걸린 동안) 넘겨진 항목이 감시를 정하면, 그 판정 줄은 무장이 끝날 때 쓰고(16.27절의 3과 같은 꼴), 위반과 오류는 본문의 첫 노드 앞에서 본문을 멈춘다: 본문은 돌지 않고 그 판정 줄은 모두 미평가다. E2의 판정 불가는 아무것도 멈추지 않는다 | 결정 47절의 F8, T2 |
| 5 | L2: 표본 하나의 교환 구간이 `D` 이상이어도 통과가 아니다. 다음 표본이 그 줄에 이어 붙으면(앞 표본에서 `p`보다 늦지 않게 물음) 그 표본에서 통과한다. 그런 표본 하나가 있었고 `je`까지 표본 둘 이상의 줄이 `D`에 닿지 않았으면, 덮음이 온전할 때 판정 불가(표본 부족)다: 지속이 들어가지 못했다는 것(실패)을 보이지 못했다 | 결정 47절의 F9, 설계 6.5절 "그 길이를 덮는 표본이 둘 이상", L2의 끝 문장 |
| 6 | 사건 줄의 판정 줄은 그 줄을 무장한 장벽 자신의 워터마크(B16 (b): 장벽의 엔진 시계 끝) 위의 워터마크가 있을 때만 `through`를 쓴다. 그 위로 아무것도 오지 않았으면 `through`가 없다(워터마크 없음). 장벽 앞에 넘겨진 메시지가 장벽의 끝보다 높은 워터마크를 지녔으면 그것은 장벽 자신의 것이 아니므로 쓴다. 판정 불가(표본 없음)의 "오르지 않음"은 그대로 무장할 때의 워터마크에 견준다(16.27절의 6) | 결정 47절의 C2, 정직성 규칙 6. 3.4.4절의 `absence_nothing_observed`, `unknown_earlier_bound` |
| 7 | 항목 하나를 줄이 보는 차례는 자리가 먼저다: 판정 구간과 겹치지 않는 항목은 기록되고 판정하지 않는다(거르개 필드가 없거나 견줄 수 없어도). 그다음 거르개, 안이면 셈, 고른 필드, 조건(16.27절의 7) | 결정 47절의 C6 |
| 8 | 포트를 잃으면 무장한 관찰자의 판정 줄을 쓰지 않는다(16.27절의 18). 16.15절의 `port_lost_in_stream` 행을 5.8절의 3으로 고쳐 읽는다. FX-PORT부터는 `not_evaluated(port_lost)`로 쓴다(17.12.4절) | 결정 47절의 C3 |
| 9 | 창이 열리기 전에 온 항목이 정한 판정은 창이 열릴 때 쓴다(16.27절의 3). 16.3절에 적었다 | 결정 47절의 C7 |

**시험**(`tests/stage_two/`). `runs`: `an_error_at_the_instant_of_a_fail_stops_the_body_under_continue`(F2 (가): step 안과 밖, `on fail stop`과 견줌), `a_let_a_fail_left_unrun_is_not_evaluated_where_it_is_read`(F3 (가), (나)), `a_let_of_a_node_that_did_not_run_gives_no_value_for_its_reason`(F3: 값 없는 이름 때문에 돌지 않은 노드의 창 안 `let`, 인자가 값 없는 이름인 창 안 `let`, 레벨과 사건), `a_hold_of_one_long_sample_is_no_pass`(F9: 둘째 표본에서 통과, `je`에서 표본 부족). `streams`: `a_watch_violated_with_a_window_fail_of_its_instant_stops_the_body`(F2 (나): `continue`, `stop`, step 안과 밖), `a_watch_violated_after_a_window_fail_of_its_instant_keeps_the_fail_first`(1의 먼저 온 실패), `a_watch_violated_before_an_action_fails_is_the_one_stop`(F2 (다)), `an_event_watch_violated_while_the_watches_are_armed_stops_the_body`(F8, 2), `an_item_outside_the_window_is_not_held_against_the_filter`(C6: 지연 창의 `js` 앞, `je` 뒤), `absence_nothing_observed`와 `unknown_earlier_bound`(C2), `call_event_window`(F11: 호출의 마지막 답과 창의 장벽에 끼어든 항목), `a_capture_takes_the_lines_of_its_stream`(F12: 다른 스트림의 메시지).

**주도 세션에 요청**

1. (답함: 결정 49절) 위 1~9행의 확인. 특히 1의 "`on fail continue`의 실패는 본문을 멈추게 한 것이 아니다"와 4(무장 중의 위반)는 계약 글이 정하지 않은 읽기다.
2. **(답함: 결정 57절의 3, 길 (a). 16.25절의 8이 적는다) 창이 열릴 때 오류인 줄은 본문을 멈추지 않는다**(받아들인 결함 밖이라 이 행은 고치지 않았다). 창 안의 판정 줄이 오류로 값을 내지 못한 이름을 읽으면(X3) 창이 열릴 때 그 줄은 오류이지만, 엔진은 그 오류로 본문이나 `setup`을 멈추지 않는다(동작은 이미 나갔고, 창의 다른 줄은 판정된다). 16.25절의 8은 "노드는 문맥의 오류"라 적었다. 레벨 줄, 사건 줄, 이름을 관찰하는 창 줄이 다 그렇다.
3. **(답함: 결정 57절의 3, 길 (a). 두 꼴 그대로이고 16.25절의 3이 적는다) 돌지 않은 창 안 `let`의 줄.** 인자가 값이 없는 이름인 창 안 `let`은 창이 열릴 때 모드 `let`의 미평가(또는 오류) 줄을 쓰고, 값이 없는 이름 때문에 돌지 않은 동작의 창 안 `let`은 줄이 없다(16.25절의 3 "`let`은 실패하지 않으면 검사가 아니므로 돌지 않으면 줄이 없다"). 두 자리가 다르다. 이 행은 둘 다 그대로 두고 이름의 값만 맞췄다(3행).

### 16.33 꾸러미 S2-N14 수정 회차 행 r3이 정한 것 (마무리, 꾸러미 S2-C 결정 47절)

검토(`review.md`, `53aaa6f`)의 결함과 계약의 문제를 결정 47절이 판정했고(`fix.md`), 행 r3이 그 가운데 F5, F6(C8, C10의 정직한 갈래), F13~F17, C1과 문서를 고쳤다. 판정은 결정의 것이고, 아래 자리와 꼴은 이 행의 읽기다. 주도 세션이 확인했다(꾸러미 S2-C 결정 49절).

(꾸러미 FX-ENG3가 파생 읽기의 한계를 닫았다: 추출기가 읽는 선언의 파생 읽기는 엔진이 돌리고, `Unsupported`의 `DerivedReading`은 추출기가 읽지 못하는 선언에만 선다. 3절과 3.1절. 아래는 그때의 결정이다.)

| # | 정한 것 | 근거 |
|---|---|---|
| 1 | 파생 읽기의 관찰도 맞춤(3절 4번)에서 선언에 대 본다: 그 타입의 읽기, 등급, 인자(그 읽기의 매개변수. 추출기의 입력이고 거르개가 아니다), 필드(필드가 없는 파생 읽기는 계획기가 짓는 꼴대로 읽기 자신의 이름, 필드를 단 손 지은 선언은 그 필드). 맞지 않으면 그 역할의 `ContextMismatch`다. 맞으면 모든 `ContextMismatch` 뒤에 `Unsupported { role, member: <읽기>, cause: DerivedReading }`이다. 관찰하는 자리는 창의 `expect`와 `never`, 창 안 `let`, `watch never`이고, 설계가 사건 읽기를 두지 않는 자리는 그 앞의 `ContextMismatch`다(E9) | 결정 47절의 C8("그 선언을 이름 짓는 정직한 갈래로 `Engine::new`가 거부"), F6, `hbs_catalog.md` 16.4~16.5절, 계획기의 읽기 원천(필드 없는 파생 읽기의 필드 이름은 그 읽기의 이름) |
| 2 | `Unsupported`의 차례: 계획의 역할 차례로 첫 역할이고, 한 역할 안에서는 파생 읽기(계획 차례로 첫 그런 줄)가 안전 동작의 필수 매개변수보다 먼저다 | 16.31절의 8(C10의 자리)과 같은 꼴. 결정은 두 까닭 사이의 차례를 정하지 않았다 |
| 3 | 사건 읽기의 `always`(창 안, `watch always`)를 든 계획은 그대로 그 역할의 `ContextMismatch`다(E9의 방어). 이 행 때의 계획기는 그 꼴을 받았고 결정 47절은 그 자리의 답을 정하지 않았다(요청 1). 그 뒤 결정 49절의 1이 계획기의 거부(`always-on-event`, 꾸러미 S2-N9c)로 답했으므로 `build`를 거친 계획은 그 꼴을 들지 않는다 | E9, 16.28절의 요청 2, 검토 F6의 "같은 꼴", 결정 49절의 1 |
| 4 | 3.4.4절 속성의 확인(`properties`)은 "워터마크가 `je`에 닿음"을 판정 줄의 `through`에서 읽지 않는다. 판정 줄 앞의 `event` 줄이 지닌 실행 시계(`virtual`) 워터마크(B16 (a)), 장벽 자신의 것(b), 포트가 `je` 앞에 물은 대기에 답한 시각(c) 가운데 가장 큰 값을 따로 셈하고 `je`와 견준다. 통과는 그 값을 `through`로 적는다(C2). 선택의 첫 바이트가 깨끗한 실행(빈틈과 `Raw` 없음)과 워터마크가 메시지의 순간을 앞서지 않는 실행을 고르므로, `je` 앞의 마지막 읽기가 `je` 너머에 답해 워터마크가 `je` 아래로 남는 쪽도 돈다 | 결정 47절의 F5, 3.4.4절의 속성, B16, 16.27절의 1 |
| 5 | `stream_faults`의 열기(차례, 채널, 그룹, 정격)는 대화록의 `device.open` 답(`rpc:2`~`rpc:5`)을 시험이 손으로 적은 값이고, 차례는 `roles_to_open`의 답과 견준다. 쌍둥이의 선언에서 짓지 않는다 | F14, 16.29절의 4 |
| 6 | 세계를 지을 때(시각 0) 조건 없는 `emit`이 낸 사건은 어느 구독에도 가지 않는다: 쌍둥이 포트가 세계를 지은 뒤 곧바로 꺼내 버린다. 시험은 그 사건이 났음을 먼저 보이고, 첫 요청이 그 읽기를 구독하는 실행에 그 메시지가 없음을 본다 | F15, 꾸러미 S2-C 결정 33절의 5, `hbs_sim.md` 21.2절, B5 |
| 7 | `teardown`이 없는 파일의 해제 자리는 결정 47절의 C1이다(16.10절의 H2, `hbs_record.md` 14절의 49, fold와 걷기의 주석). 동작은 바뀌지 않았다 | 결정 47절의 C1 |

**시험**(`tests/stage_two/`). `streams`: `a_derived_reading_is_not_run_and_always_on_an_event_is_refused_by_the_planner`(C8: 창의 `expect`와 `never`, 창 안 `let`, `watch never`, `roles_to_open`의 같은 답. 사건 읽기의 `always`는 계획기의 거부: `uart.line`의 범위에 선 `always-on-event` 하나이고 계획은 실행할 수 없다. 꾸러미 S2-N9c가 옛 이름 `…_does_not_fit`과 `ContextMismatch`의 기대를 바꿨다), `a_derived_reading_with_a_field_is_not_run_either`(필드를 단 손 지은 선언), `a_derived_reading_is_answered_after_the_fit`(2: 다른 역할의 어긋남이 먼저다). `properties`: `a_never_passes_only_on_complete_coverage`(F5, 4행), `the_property_meets_a_pass_a_gap_and_a_short_watermark`(세 쪽에 닿는 고정 사례). `scenarios`: `stream_faults_gives_the_reference_lines`(F14), `the_events_of_the_settling_at_time_0_reach_no_subscription`(F15), `the_scenarios_run_the_same_each_time`(F13: 두 번이 아니라 여덟 번 돌리고, 문서 주석이 잡는 것만 적는다. 같은 순간 사이의 도착 차례에 기대는 엔진은 이 시험이 보지 못한다). `hbs_cli`의 `text::tests::the_engine_and_fold_errors_have_the_words_of_8_4`에 `DerivedReading`의 글을 더했다. F16: 쓰지 않는 매개변수와 `let _`를 없앴다(`walk.rs`의 `frame_current`와 `answered`, 하네스의 `Port::subscribe`와 `Port::feed`, `runs`와 `scopes`).

**주도 세션에 요청**

1. **사건 읽기의 `always`**(16.28절의 요청 2). 이 행 때의 계획기가 받았고 엔진은 `ContextMismatch`로 받지 않으므로, 사용자는 `hbs: 내부 결함: 계획의 역할 uart이 선언과 맞지 않는다`를 보았다. E9대로 계획의 오류이므로 "내부 결함"은 틀리지 않지만 "선언과 맞지 않는다"는 까닭이 아니다. 정직한 답은 계약 25의 진단(계획기의 거부)이고 이 꾸러미의 범위 밖이었다. (결정 49절의 1이 답했다: 꾸러미 S2-N9c의 `always-on-event`가 그 줄을 거부하므로 편집기와 `hbs check`가 그 줄에 진단을 보이고, 계획은 엔진에 오지 않는다. `hbs_plan.md` 13.6절)
2. (답함: 결정 49절) 위 1~7행의 확인.

### 16.34 꾸러미 S2-RF-N 행 r1이 정한 것 (안전, 단계 전체 검토의 수정)

단계 전체 검토(`S2-R\review.md`)의 safety-1, safety-2, e2e-1, e2e-4를 꾸러미 S2-R의 판정대로 고쳤다. 아래 자리와 꼴은 이 행의 읽기다. 주도 세션이 받아들였다(꾸러미 S2-C 결정 55절의 1).

| # | 정한 것 | 근거 |
|---|---|---|
| 1 | 구간이 없는 `Present` 이미지의 `destructive` 동작은 16.11절 5번의 거부다: `image_unavailable`, 원인 `no_segments`(새 철자 하나, `hbs_record.md` 4.3절의 `ImageCause`). 그 이미지의 사실을 찾은 뒤, 구간을 보기 전에 선다. 영역이 있는 역할이든 없는 역할이든 같다 | 판정 "빈 이미지는 영역 검사를 참으로 지나지 않는다(fail-closed)". 기존 낱말로는 적을 수 없다: `outside_region`은 항목이 없으면 쓰지 않고(`hbs_wire.md`의 `Unencodable`), `unreadable`은 읽은 파일에 맞지 않는다 |
| 2 | 신원을 읽는 호출은 `hbs_plan::needs_identity`가 참인 호출이다: 그 동작이 역할에 `destructive`이거나, 역할의 안전 동작이 아닌 쌍의 동작이고 그 역할의 안전 동작(범위 끝에 그 보유를 놓는 것)이 `destructive`다. 맞춤(조건의 묶음), `roles_to_open`(신원 조건의 역할을 여는 것), 사전 점검이 이 함수 하나를 쓴다 | 판정의 safety-2. 해제는 가드의 `admit`을 지나므로 1번의 등급과 7번의 신원을 줄의 호출과 똑같이 받는다 |
| 3 | `guard::identity`는 선언한 조건의 수를 받는다. 선언이 없거나, 묶인 조건이 그 수와 다르거나, 읽은 것이 묶인 조건의 수와 다르면 `Identity::Unbound`이고 확인이 아니다. 엔진은 그것을 그 동작의 역할의 `ContextMismatch`로 답한다 | 판정의 safety-2 "선언했는데 읽은 조건이 없으면 확인이 아니다". 2번 뒤로 실행은 닿지 않는다: 단위 시험 `guard::tests`가 그 갈래를 본다 |
| 4 | 해제 앞의 신원 불일치는 실행을 멈춘다(16.11절 7번의 불일치와 같은 줄과 차례). 확인 불가는 거부된 해제처럼 정리 실패이고 다음 해제가 이어진다 | 판정의 safety-2 "불일치는 멈춘다". 확인 불가는 줄의 호출에서도 실행을 멈추지 않는다 |
| 5 | 조건의 묶음은 `hbs_plan::identity_check` 하나다. 엔진의 묶음(`fit::bind_identity`)은 그것을 부르고 시험을 `value::resolve_test`로 엔진의 꼴로 옮길 뿐이다. 앞의 엔진 쪽 묶음과 다른 점: 값은 계획기의 글자 값 규칙(`hbs_plan.md` 3.3절)으로 묶인다(글 필드에 `'…'`도 받는다), 같은 매개변수를 두 번 쓴 조건은 묶이지 않는다 | 판정의 e2e-1 "사전 점검이 엔진의 묶음과 같은 규칙으로". 두 구현을 두지 않는다(AGENTS 10절) |
| 6 | 사전 점검이 요구하는 쌍둥이 항목은 엔진이 스스로 부르는 멤버 그대로다(`hbs_plan.md` 6.2절). `confirmed_by`는 빠지고, 안전 동작의 `requires_fresh`(보유를 놓는 해제가 그 앞에 읽는다)가 들고, `[identify]`의 읽기는 신원을 읽는 호출이 있을 때만이다 | 판정의 e2e-4. 16.29절 표의 "그 밖" 행 |

**시험.** `tests/stage_two/guard`: `an_image_without_a_segment_is_refused_whatever_the_regions`(1), `a_type_with_a_destructive_safe_verb_is_refused_by_engine_new`(2), `roles_to_open_refuses_a_destructive_safe_verb_before_opening_a_role`(4), `the_engine_binds_the_identity_by_the_rule_preflight_holds`(5: 묶이지 않는 조건 셋과 묶이는 하나에서 `identity_refusals`와 `Engine::new`가 같은 답). 단위 시험 `guard::tests::an_identity_over_conditions_not_bound_or_not_read_is_not_verified`(3). 계약 변경 S3-CS가 2와 4의 두 시험을 바꿨다(꾸러미 S3-C 결정 14절의 R1): 안전 동작이 `destructive`인 타입은 안전 동작의 규칙(3절의 2, `hbs_catalog.md` 26.1절)을 어기므로, 첫째는 `Engine::new`가 선택과 상관없이 그 타입을 `Unsupported { cause: SafeVerbRule }`로 거부하고, 둘째는 `roles_to_open`이 같은 답으로 아무것도 열기 전에 거부하는 것을 본다. 두 시험의 이름은 S3-CS 수정 회차가 지금 보는 동작대로 바꿨다(검토 F8. 옛 이름은 `a_destructive_release_reads_the_identity_first`, `an_identity_mismatch_before_a_release_stops_the_run`). 이제 닿지 않는 갈래(`hbs_plan::needs_identity`의 `destructive` 안전 동작 갈래와 엔진의 같은 몫, 16.11절 7번의 그 문장)는 S3-N2가 없앤다.

**주도 세션에 요청**

1. (답함: 결정 55절의 1, 받아들였다) 새 철자 `no_segments`(`ImageCause`)의 확인. `ImageCause`는 `#[non_exhaustive]`가 아닌 공개 열거다: 갈래를 하나 더했다(이 저장소에서 그것을 남김없이 가르는 것은 `hbs_record`의 철자 표뿐이다).
2. (답함: 결정 55절의 1) 위 1~6행의 확인.

## 17. 계약 32a: 세션 안전의 경계 (S3-C1b e)

근거는 설계 3·4·7·8·16장, ADR 0032 C·E·F·G·I·K·L·N·T·U, N 계획 4절과 OD-7·11·20~36·46·86·90, 부록 1 1.2절, 판정 24~28절이다. 17절이 이전 절의 3단계 예정 문장을 대신한다. 표면은 `src/safety.rs`, 세션 모양은 `src/target.rs`, 개발 입구는 `src/fixtures/mod.rs`다. 엔진은 무장·제어·안전 사다리를 순수 상태 전이로 수행한다. 제품 호스트가 실제 장비를 연결하고 효과의 결과를 엔진에 돌려준다.

### 17.1 세션, 대상, 개발 입구

| 세션 | 생성 | 접속점 | 무장 | 값과 기록의 원천 | 엔진 시계 |
|---|---|---|---|---|---|
| 시뮬레이터 | `RunConfig { target: Simulated, session: SessionShape::SIMULATOR, call_deadline_ms }` | 시뮬레이터 하나 | 해당 없음 | `simulated` | `virtual` |
| 연습 | `fixtures::rehearsal_config(call_deadline_ms)`를 `Engine::new`에 준다 | 이미 열린 값으로 1~16개, 결함 상대·쌍둥이 | 벤치와 같은 규칙 | `simulated` | `engine` |
| 벤치 | `RunConfig { target: RunTarget::Bench, session: SessionShape::SIMULATOR, call_deadline_ms }` | 1~16개 실제 드라이버 | 있음 | `bench` | `engine` |

`RunTarget`은 `Simulated`와 `Bench`다. `RunConfig`는 `Copy`다. `SessionShape`는 비공개 필드가 있는 값이며 제품은 `SIMULATOR`만 만들 수 있다. `RunConfig::requires_arming()`은 대상이 벤치이거나 세션이 연습이면 참이다. `SessionShape::SIMULATOR`를 쓴 벤치에도 무장이 필요하다. 이 값은 무장 허가가 아니다. `RunTarget::source()`가 원천을 정하고, `RunConfig::clock()`이 대상과 세션에서 시계를 정한다. `RunTarget::clock()`은 대상 자체의 기본 시계이며 시뮬레이터는 가상, 벤치는 엔진 시계다. 연습 세션의 `target.clock()`을 기록 시계로 쓰면 안 된다.

연습 생성의 공개 이름은 `hbs_engine::fixtures::rehearsal_config` 하나다. `#[cfg(feature = "fixtures")]`는 lib의 모듈 선언과 `SessionShape::REHEARSAL`에만 붙고, 뒤 항목은 `pub(crate)`다. 제품 열거형에는 cfg 갈래가 없다. 설정의 비공개 필드, 공개 생성자 없음, fixture 경로 정책이 제품의 생성을 막는다. 전송 주소, 벤치 파일, 실행 파일, 포트, transport 객체를 받는 생성자는 없다. `SessionDescription`도 열린 장비의 이름과 값만 받는다. 시험 빌드의 기능 통일로 fixture가 제품 실행 파일에 링크돼도 제품 코드가 부를 길은 정책이 막는다(Step 0 4절). 가드의 `CheckedCall` 생성자는 fixture에도 없다. 단독 안전 명령의 `RecoveryConfirmation::for_plan`은 기록된 각 목표가 현재 타입·안전 위치에서 인자 없는 deenergize이며 열린 끝점이 해당 그룹을 제공하는지 검사한다. 확인 읽기는 선언한 안전 술어의 단일 필드 수준 읽기에 한한다. 끝점이 확인 그룹을 제공하지 않으면 확인할 수 없다. 독립 복구 세션은 따로 연 장비 연결 하나다. 엔진의 `RecoverySession`이 그 연결을 소유하고 확인 호출의 번호를 1부터 차례로 낸다. 같은 연결을 쓰는 역할과 채널은 번호열을 공유한다. 연결이 살아 있는 동안 발급기를 다시 만들거나 번호를 지정할 수 없다. 다른 연결에서는 첫 번호가 다시 1이다. 단독 안전 전용 연결의 확인 읽기는 링크의 `confirm_recovery`로 보낸다. 제어 모드 사다리에서 안전 전용으로 다시 연 경우에는 기존 실행 엔진의 번호와 가드를 따른다.

시뮬레이터 세션의 기존 입력·효과·기준 기록은 그대로다. S3-N2 뒤에도 시뮬레이터 설정에 SessionOpened나 Arm을 넣어 연습 모양으로 바꿀 수 없다(UnexpectedInput). Stop 같은 실행 제어와 RecordFailed의 처리만 그 세션에 맞게 받는다. `Header.arming = None`이 시뮬레이터의 무장 해당 없음을 뜻하고, 연습의 `ArmingHeader.rehearsal = true`가 시험임을 말한다(계약 53). 원천과 검증 수준을 벤치나 실장비 검증으로 올리지 않는다.

### 17.2 입력 값과 호스트의 책임

`Input::Safety(Box<SafetyInput>)`가 새 입력 무리를 담고 `Effect::Safety(SafetyEffect)`가 새 호스트 일을 담는다. 두 내부 열거형도 `#[non_exhaustive]`다. 기존 `OpenedRole`, `Started`, `CallReply`, `SafeChannelResult`, `Outstanding`은 바꾸지 않았다. 장비 호출은 기존 `Effect::Call`이며 **항상 `CheckedCall`**이다. `CallCause::Arming`은 무장 중 보호 쓰기·읽기의 이유다. 토큰이 아니다. 그 호출에는 테스트 줄 위치가 없으며 step=None이다. 테스트의 StepRef를 지어 Action/Read 줄로 적지 않고 실제 결과를 Arm의 검사 상세로 기록한다(17.11절).

| 값 | 담는 것과 검증 |
|---|---|
| `SessionDescription` | bench/profile 이름, 안전 fingerprint, 선택 test_bundle digest, connections, devices. IO 자료는 호스트가 읽고 값만 넘긴다 |
| `SessionConnection` | name, 요청 기한, 선택 EOF 종료 기한과 latency 한도, common_counter, 실제 JobCheck. 연결 이름 유일, 수 1~16. 기한은 유효한 양수, 빠진 선언을 0으로 채우지 않는다. 0으로 선언한 EOF 종료 기한과 latency 한도도 유효한 양수가 아니다: 빠진 선언처럼 그 장비의 예산이 알 수 없음이고 무장은 `safety_bound_unknown`으로 거부된다(FX-ENG1) |
| `SessionDevice` | 장비·연결·끝점 이름, 역할들의 열린 채널·정격·그룹, expected/reported 신원, 드라이버 declared_groups, 드라이버 팩 상태, 현재 다이제스트의 능력별 검증 수준, 보호 되읽기 가능 여부 |
| 역할 묶음 | 장비·끝점과 계획 역할의 대응은 호스트가 준다. 역할은 열어야 할 역할마다 한 번, 역할당 선택 채널 하나. 같은 장비의 서로 다른 역할은 채널을 나눌 수 있다. 연결 참조 누락·중복 역할·빈 채널·충돌한 묶음은 `UnexpectedInput` |
| `OpenedRole.endpoint`, `SessionPlanEntry`, `SessionSafeResult` | 장비 안에서 끝점과 채널 이름의 쌍으로 배선·안전 동작·응답을 식별한다. 같은 물리 채널에 두 역할이 배선되면 세션을 거부한다(판정 45). |
| `RecoveryConfirmation`, `RecoverySession` | 단독 안전 복구 때 기록한 안전 목표와 현재 타입의 확인 읽기를 대조한다. 복구 세션이 가드를 지난 호출마다 번호를 낸다. |
| `SessionIdentity` | 장비, bench의 IdentityState, ReportedIdentity. 엔진은 expected와 reported에서 `hbs_bench::identity_state`를 직접 부른다. 상태만 받아 신원을 믿지 않는다 |
| `SessionPermit` | 이름, PermitBinding, expires_utc(Unix UTC 초), without_watchdog. 바인딩은 fingerprint/bench/profile/신원 상태와 원문/선택 test_bundle. 저장 타입과는 호스트가 값으로 변환 |
| `ArmRequest` | 사람이 요청했다는 사실, 선택 허가, 현재 fingerprint, 지금 UTC, 되읽기 불가 승인 장비 목록, 안전·EOF 검증 부족 승인 장비 목록. 두 승인은 서로를 대신하지 않는다 |
| `SessionChannel` | 장비/끝점/역할/채널. 저장 호스트는 세션의 bench와 소유자 값을 붙여 계약 51에 쓴다. 장비 주소는 엔진에 오지 않는다 |

신뢰·허가·적합성·잠금·통전 저장소와 프로세스 API는 엔진 의존성이 아니다. 잠금은 세션을 열기 전에 호스트가 건다. 정규 주소 하나가 잠금 키이며 unit과 신원은 제외된다(판정 28, 계약 51). 엔진의 장비 이름은 그 키를 대신하지 않는다. `ProductUnverified`나 허용되지 않은 드라이버 팩은 **프로세스를 띄우기 전** 링크가 거부한다. 엔진의 무장 전 확인은 둘째 울타리다(OD-90).

### 17.3 입력과 효과의 짝

| 입력 | 효과·기록과 차례 | 3단계 생산자 |
|---|---|---|
| `SessionOpened` | 열린 값 검증, 신원 판정, 장비별 `StorePlan`; 호스트 머리의 신원/수준/Job도 이 값과 같다 | 연습 호스트와 벤치 호스트 |
| `PlanStored { device, revision, outcome }` | 해당 판만 확정. 무장 전에 모두 done이어야 한다; 실패하면 무장 거부 | StorePlan을 수행한 링크 |
| `Arm` | 건강 선언이 있는 장비에 Health, 가드를 지난 보호 Call/Reply, 읽기와 검증, 성공/거부 Arm 줄 | 직접 요청/허가를 받은 호스트; 제어 33c에는 벤치 무장 메시지가 없음 |
| `HealthResult` | 성공·건강 확인만 다음 검사. healthy None은 미확인; false/거절/unknown은 무장 거부 또는 실행 중 안전화 | device.health의 호스트 변환 |
| `Control(Stop)` | 요청 기록, 현재 교환의 끝/기한 뒤 정리와 안전화. 두 번째는 Safety | 33c stop, 콘솔 Stop |
| `Control(Safety)` | 취소, 정리 생략, 안전화, 토큰 해제 | 두 번째 stop 또는 시험. 전용 제어 메시지는 4단계 |
| `Control(Pause/Resume/KeepArmed/KeepPaused)` | 명령 경계에서 정지·재개, 기한 재계산, Pause/Arm 줄 | 주입 시험; 3단계 33c에 이 메시지는 없음 |
| `ControlLost` | 현재 실행 위치를 담은 ControlLost 줄, 취소, 안전 순서, 꼬리·끝. 실행 전체는 준비·본문·정리·끝 안전 중 어디서든 중단이다. 준비와 정리 실패는 기존 범위에 기록한다. 남은 정리를 절대 기한 안에서 마치고 안전화한다. 정리 중 일시 정지였으면 정지를 풀고 `Pause(resumed)`를 쓴 뒤 정리를 잇는다(재개할 제어 쪽이 없다). 토큰을 거둔 뒤 답이 온 사전 조건·신원 읽기의 동작은 엔진 오류가 아니라 그 줄의 거부된 동작 줄(5.6절)이고 정리는 다음 줄로 간다(FX-ENG1). 미확인 끝 상태의 종료 코드 4는 벤치·연습에 적용한다(판정 38·40·64 K1~K3) | EOF/heartbeat_expired/output_failed를 감지한 호스트 |
| `Console` | Interrupt/Break는 Stop, Close/Logoff/Shutdown은 정리 없이 제한 시간의 안전 순서 | 콘솔 사건을 옮기는 호스트 함수(N4e) |
| `Suspend` | 안전 순서와 토큰 해제 | 절전 알림을 옮기는 호스트 함수(N4e) |
| `RecordFailed` | 정리를 건너뛰고 안전화. 그 입력 이후 Record/Capture 효과 없음 | 기록 저장 실패·줄 상한을 알아본 호스트 |
| `Wake` | 유휴/정지 기한, 사다리, kick의 만료를 처리하고 가장 이른 다음 WakeAt | 호스트 주입 시계; 독립 kick 타이머 없음 |
| `ConnectionFailed` | Closed는 lost, Unresponsive는 unresponsive 기록. 해당 접속점의 사다리, 나머지는 안전화 | EOF·연결 종료, 살아 있는 큐의 QueueFull/응답 기한 |
| `AdapterEnded` | 종료가 확인된 접속점만 RestartSafeOnly. 실패/unknown은 이름과 원인을 남기고 기한 내 unknown. 기한 뒤의 답과 늦게 연 어댑터를 닫은 답은 늦은 결과(17.9.1절): `ended_late`·`end_failed_late` 줄, 재시작 없음 | 사다리의 EndAdapter 결과 |
| `Restarted` | 성공한 열린 값도 safe-only. 저장 계획을 다시 넣고 Safe 뒤 가드를 지난 SafeConfirm 읽기로 도달을 확인한다. 미확인은 T2 뒤 unknown이며 다시 무장하지 않는다. 기한 뒤의 답은 늦은 결과(17.9.1절): `restarted_late`(그 어댑터를 쓰지 않고 EndAdapter)·`restart_failed_late` 줄 | 사다리의 재시작 결과 |
| `Safed` | 채널별 commanded/reason 보존, 확인 가능한 채널은 가드의 확인 읽기, 끝 상태와 Journal 지움 | device.safe 결과. 성공 응답 자체는 확인이 아님 |
| `Invalidated` | 장비의 신선함 전부 무효. Reconnected는 연결 토큰 해제, UsbReattached는 채널 unknown·단계 오류·안전 순서 | 호스트 알림 또는 시험. USB 재포착은 묶음 C 메시지가 없어 시험 입력까지만 |
| `FingerprintChanged` | 같으면 유지, 달라지면 해제 이유 fingerprint_changed와 안전화 | 호스트가 새 안전 지문을 계산한 때 |
| `KickRejected` | 그 장비 접속점의 안전화/사다리. 이유 보존 | 해당 장비에 보낸 kick 알림의 쓰기 거절을 본 링크 |
| `JournalResult` | 의도 쓰기 성공 뒤에만 보류한 energize/이미지 호출. 실패는 호출 없이 안전화 | 계약 51을 호출한 CLI 호스트 |

`SafetyEffect`는 StorePlan/Safe/Health/EndAdapter/RestartSafeOnly의 끝 교환, Cancel/Kick/Journal의 비끝 효과, WakeAt을 가진다. 안전 계획과 안전 답은 장비 이름으로 서로 짝짓는다. `SessionSafeResult`는 채널별 commanded와 이유를 모두 남긴다. 일반 실행 중 걸린 교환은 하나, 안전화·사다리 중에는 **접속점마다 하나**까지다(OD-21). 같은 접속점의 장비들은 직렬, 서로 다른 접속점은 병렬이다. Journal은 끝 교환은 아니지만 성공 답을 받기 전 해당 호출을 막는다. 잘못된 장비/번호/판/시각/상태의 답은 `UnexpectedInput`이고 입력 전 상태가 유지된다.

### 17.4 무장 상태와 효과 등급

화면 상태 낱말은 `ux.md` 3절 벤치 축을 그대로 쓴다. 아래는 엔진 상태와 허용의 계약이며 UI를 구현하지 않는다.

| 상태 | 허용과 전이 |
|---|---|
| 연결 안 됨 | 장비 호출 없음. 유효한 SessionOpened 뒤 연결됨 |
| 연결됨 | 보통 호출은 observe와 de_energize만. 무장 요청 중의 **엔진이 정한 보호 절차만** Arming 원인의 가드 호출로 넣을 수 있다. 사용자 setpoint를 이 예외로 보내지 않는다 |
| 무장됨 | 토큰이 유효하고 역할의 검증/승인과 나머지 가드를 통과한 호출. 실행 시작 뒤 실행 중 |
| 실행 중 | 선언된 모든 효과 등급이 가드 대상. unguarded 허용 목록과 destructive 신원/영역 검사는 무장으로 면제되지 않는다 |
| 일시 정지 | 새 본문 호출 없음. watch·필요한 관측·kick·안전화는 계속. Resume는 명령 경계에서 재개 |
| 안전화 중 | 취소, 안전 계획, 안전 동작과 확인 읽기, 사다리만. 새 energize·stimulate·destructive 없음 |
| 안전(확인됨) | 직접 확인 읽기의 증거. 정상 종료/Stop의 끝 상태가 모두 확인되면 토큰 유지 가능 |
| 안전 지령됨(확인 불가) | 그 장비가 확인할 수 없고 지령은 확인된 경우. 실장비 도달을 뜻하지 않음 |
| 안전 미확인 | 실패 또는 unknown을 채널별로 보존. 토큰으로 다시 실행하지 못함 |

제품이 정의한 동작은 **Product 상태인 제품 팩의 타입이 선언한 동작**뿐이다(OD-22). 이름이 std인지만 보지 않는다. 바깥 팩 타입·벤더 동작·확인되지 않은 제품 타입의 동작은 선언보다 낮추지 않고 energize 이상으로 취급한다. destructive/unguarded의 더 강한 검사도 유지한다. `device.safe`는 invoke가 아니므로 이 승격 때문에 막지 않는다. 안전·EOF 벡터가 현재 팩 다이제스트에서 SelfSimulated가 아닌 장비 역할은 기본적으로 observe만이며, 사람이 장비별로 승인한 것만 다음 검사를 받을 수 있다. 허가로 이 승인을 지어내지 않는다. Development 상태를 3단계 사용 길로 만들지 않는다.

### 17.5 무장 검사, 토큰, 허가

1. 접속점/역할/드라이버 신뢰와 장비 신원을 본다. 보낼 안전 계획을 저장하지 못한 장비가 하나라도 있으면 무장을 거부한다. 한 연결에 kick 대상 장비가 8개를 넘으면 `kick_capacity`로 거부한다(판정 26 b(6)); 잘라내거나 kick을 누락하지 않는다.
2. 호스트는 검사한 기술 파일의 `[health]` 선언 유무를 장비별 `SessionDevice.health_declared`로 넘긴다. 엔진은 이 선언이 있는 장비에 `Health`를 보낸다. 선언 없는 건강 능력은 검사하지 않았다고 남기며 건강함을 만들지 않는다. 건강 확인은 안전 도달의 증거가 아니다.
3. 보호·워치독 쓰기를 선언한 역할의 타입이 Product 팩으로 확인되지 않으면 어떤 보호 쓰기 전에도 pack_not_allowed로 거부한다. 보고한 그룹과 드라이버 선언의 교집합에 있는 보호/워치독을 가드로 넣고 받아들인 값을 되읽는다. 보호·워치독 그룹은 타입이 `protects`로 선언한 그룹이고 이름으로 고르지 않는다(17.15.1절, 판단 D-26). OVP/OCP는 해당 레일 한계 최대 이하, **nominal 이상**이어야 한다(설계의 “받아들인 값이 한계의 최대 이하이고 정격 이상이면 통과”, 판정 24.2의 해석). nominal이 없는 칸은 아래쪽 검사 안 함으로 기록한다. 알 수 없는 단위/값/응답을 성공으로 바꾸지 않는다.
4. 일부 보호만 들어가면 알려진 원래 값으로 돌리거나 더 조이는 안전 동작을 하고 무장을 거부한다. 복구를 확인하지 못한 채널은 unknown이고 사다리로 보낸다. 저장된 이전 값이 없으면 원래 값을 추정해 쓰지 않는다.
5. 되읽기 불가 장비는 `설정값을 확인할 수 없음`이며 `approve_unreadable_protection`의 해당 장비가 있어야 한다. 안전·EOF 검증 승인과는 별개다. 사람이 승인한 사실과 확인하지 못한 검사를 남긴다.
6. 사람이 요청했거나 유효한 허가가 있어야 한다. 사람 요청도 나머지 검사를 면제하지 않는다. 허가는 fingerprint/bench/profile/장비 신원 상태 및 원문을 정확히 묶고, 선택 test_bundle이 있으면 그것도 일치해야 한다. 신원 목록은 장비 이름으로 비교하며 중복·누락은 불일치다. `utc_seconds >= expires_utc`이면 만료다. 변수/주석/배너가 바뀌어도 안전 지문이 같으면 허가가 산다.
7. 허가를 쓰는 실행의 energize 이상 역할 모두에 계측기 watchdog이 있어야 한다. 빠진 장비가 있으면 허가의 `without_watchdog`가 명시적으로 참일 때만 받고 그 사실을 무장 기록에 남긴다. 허가가 되읽기/검증 부족의 장비별 사람 승인을 대신하지 않는다. 변경된/비활성/미확인 제품/개발 중 팩은 허가로 허용되지 않는다. 3단계 제품에는 허가 발급 API·명령·제어 메시지가 없다.
8. 모든 검사를 마친 뒤 **엔진 메모리에만** 토큰을 둔다. 묶임은 안전 지문과 신원이다. 어떤 공개 값·효과·기록·로그·디버그 요청에도 토큰을 내보내지 않는다. `CheckedCall`과 디버그 가드 토큰도 무장 토큰이 아니다.

해제 이유는 계약 53의 `RevocationReason`: fingerprint_changed / safety_requested / connection_lost / adapter_restarted / idle_expired / pause_expired / suspended다. 이유마다 한 번 `Arm(Disarmed)`를 적는다. 재연결도 connection_lost다. 없는 토큰을 반복해서 해제했다고 쓰지 않는다. 같은 지문, 변수나 배너만의 변경은 해제하지 않는다. 재무장은 장비별 신선함을 무효화한다.

무장 거부의 `Detail.kind`는 이 표의 닫힌 기계적 이유를 쓰고 `text`에 실제 장비·한계·원문 원인을 남긴다. 철자는 새 wire 필드가 아니라 계약 53의 열린 Detail 값이다.

| 이유 | 조건 |
|---|---|
| arm_authority_missing | 사람 요청도 허가도 없음 |
| fingerprint_mismatch | 요청과 현재 안전 지문이 다름 |
| identity_mismatch | 기대와 보고가 Mismatched |
| permit_binding_mismatch | 허가의 묶임 불일치/장비 목록 모순 |
| permit_expired | 허가 만료 |
| permit_plan_unfit | 허가의 검사에 필요한 선택 계획의 역할·효과를 현재 선언으로 확인할 수 없음 |
| arming_interrupted | 제어·안전화가 무장 중의 검사를 중단함 |
| permit_watchdog_missing | watchdog 없는 역할인데 명시 플래그 없음 |
| device_approval_missing | 되읽기 불가 또는 안전·EOF 검증 부족의 장비별 승인 없음 |
| pack_not_allowed | 드라이버 팩이 Product/Enabled가 아님. ProductUnverified도 이 이유와 실제 상태. 보호·워치독 쓰기를 하는 역할의 타입이 Product 팩으로 확인되지 않을 때도 해당 |
| safe_plan_unstored | 현재 안전 계획이 장비에 저장되지 않음 |
| health_unconfirmed | 선언된 건강 점검이 건강을 확인하지 못함 |
| protection_unconfirmed | 보호 쓰기/되읽기/한계 검증 실패 또는 미확인. 워치독의 무장 상태를 타입이 선언하지 않았거나 확인 읽기가 그것을 싣지 않음(17.15.1절) |
| safety_bound_unknown | 사다리·EOF·지연 상한을 계산할 선언이 없음, 수치 넘침 또는 담을 수 없는 시작 지연 |
| kick_capacity | 한 접속점의 watchdog 대상 장비(타입이 워치독으로 선언한 그룹을 알린 장비, 17.15.1절)가 8개 초과 |

### 17.6 장비 신원: 변환과 기록

JSON을 읽는 것은 호스트/드라이버이고 엔진은 `ReportedIdentity`만 받는다. `identity_state`를 복제하지 않는다. 기술 파일의 식별 응답 템플릿이 필드 이름과 텍스트를 선언하면 그 선언대로 Fields를 만들고, 응답 일부를 읽지 못했으면 원문 전체 Unreadable이다.

| 드라이버 선언과 열기 답 | ReportedIdentity |
|---|---|
| identify = none, 질의하지 않았고 보고 없음 | NoQuery |
| 식별 질의가 있는데 identity 멤버가 없음 | Absent |
| identity가 null | Absent |
| identity가 객체, 모든 값이 문자열 | Fields, 키·값 바이트와 받은 순서 보존; 빈 객체는 Fields([]) |
| 객체에 문자열 아닌 값이 하나라도 있음 | Unreadable { raw: identity 값의 원문 JSON } |
| identity가 문자열/수/배열/불리언 등 객체 아님 | Unreadable { raw }, 문자열을 임의로 serial로 바꾸지 않음 |
| 중복 키 객체가 원문으로 전달됨 | 읽개가 보존한 모든 쌍을 Fields에 둔다. 같은 기대 키의 중복은 Mismatched(Repeated). 디코더가 중복을 거부한 응답은 읽기 실패로 남기며 필드를 고르지 않음 |
| identify = none인데 응답이 신원을 실음 | 응답은 버리지 않고 위 객체/원문 규칙으로 남김. “질의 없음”이라는 선언으로 실제 보고를 지우지 않음 |

| 판정 | 무장 뜻(판정 24.1) |
|---|---|
| Matched | 신원 검사를 통과. 다른 무장 조건은 별도 |
| NotDeclared | 막지 않지만 선언 없음 그대로 표시·지문·기록. Matched 아님 |
| Unverifiable | 막지 않지만 확인할 수 없음 그대로 표시·지문·기록. Matched 아님 |
| Mismatched | 무장 거부. 기대가 있는데 Absent/Unreadable/Fields([])이면 Missing으로 이 상태 |

상태와 함께 expected·reported를 기록 머리 `BenchHeader.devices`에 넣는다(53의 DeviceIdentity/IdentityReport). 거부의 text에도 실제 상태와 원문을 보존한다. Absent·Unreadable(raw)·Fields([])가 같은 Missing으로 판정되어도 기록은 셋을 가른다. fingerprint를 만드는 호스트는 신원 상태와 이 구별을 잃지 않는 원문 표현을 `IdentityNote`에 넘긴다. raw에 제어 문자가 있으면 fingerprint 함수의 오류를 그대로 드러내며 지우거나 바꿔 지문을 만들지 않는다.

### 17.7 가드의 벤치 재검토 (I5)

| 점검 | 시뮬레이션의 자료 | 연습·벤치의 자료 | 추가/변경 규칙 |
|---|---|---|---|
| 효과·대상 | 타입 선언, 무장 없음 | 같은 선언, 실제 팩 상태, 토큰/승인 | 17.4절. 제품이 정의하지 않은 것은 energize 이상 |
| 그룹 | 쌍둥이의 그룹 | 드라이버 선언과 열기 보고 | 교집합만 사용. 선언하지 않은 그룹을 응답만으로 허용하지 않음 |
| 묶음·한계 | 프로필 묶음 | 같은 프로필 | 계획의 결과를 믿지 않고 호출 때 선언으로 재검사 |
| 정격 | 쌍둥이 rating | 열린 장비 rating | `intersect`의 rating_min과 min_from을 사용. 장비 하한 미만 거부; 레일 min 미만은 허용하고 “정격 하한 미만” 주석. 장비 하한과 DUT min을 혼동하지 않음 |
| 쓰기 영역 | flash_regions/읽은 이미지 구간 | 같은 자료 | address 인자는 선언 span 전부가 영역 하나 안에 있어야 함. 끝 계산 넘침/영역 걸침 거부. destructive address에 span이 없으면 선언은 적재되지만 그 호출은 거부 |
| 이미지 | CS의 형식·구간 판독 | 같은 판독 결과 | ELF/HEX 내용 판독, raw는 명시 binary+base만. format_unknown/선언 불일치/빈 구간 거부. 가드는 검사한 구간만 믿음 |
| 보드 신원 | 첫 destructive 직전 identify 읽기 | 같은 선언 | 16.34절 그대로. 불일치는 단계 오류와 안전화, 약한/없는/모르는 읽기는 호출 거부. 장비 신원과 다른 검사 |
| 장비 신원 | 사용 안 함 | expected와 reported | 17.6절, bench 함수 하나. Mismatched 무장 금지 |
| 허용 목록 | allow_unguarded | 같은 목록 + 무장 | 벤더 선언 출처는 34·35. 허용 목록이 한계·신선함·토큰을 면제하지 않음 |
| 신선함 | 언제나 읽음 | 장비별 무효화 세대 | 마지막 무효화 뒤 읽은 setpoint만 증거. 실패/unknown은 신선하지 않음. clear_trip도 requires_fresh 적용 |
| 값 | 타입·단위·값 선언 | 같은 선언과 실제 보고 | 음수/최대 초과/비교 불가 거부, 값을 깎지 않음 |
| 놓는 동작 | 상태 쌍과 released_by | 같은 선언 | 범위 끝과 실행 끝에 놓고 저장 계획에도 넣음. safe verb 규칙은 catalog 함수 하나 |

신선함은 시각 동률로 판단하지 않고 사건의 선후를 따른다. 연결/재무장/remote-local/trip/재시작/자기가 보낸 unguarded·벤더 동작 뒤 해당 장비의 기억을 모두 무효화한다. 호스트 알림과 엔진이 직접 아는 사건을 구별한다. `on`과 `clear_trip`은 그 뒤 새 읽기와 한계 확인 없이는 나가지 않는다. 시뮬레이터의 언제나 읽는 규칙은 유지한다.

### 17.8 유휴, 정지, 정리 기한과 kick

코드 상수는 `IDLE_LIMIT_MS = 300000`(무장한 채 실행하지 않는 시간의 5분 상한), `PAUSE_LIMIT_MS = 60000`(정지 유지 1분 상한), `TEARDOWN_LIMIT_MS = 10000`(범위별 정리 10초 상한)이다. 길게 유지하려면 명시 keep이 필요하고, 프로필의 idle_limit/pause_limit은 더 짧게만 만든다. 프로필의 시간 단위를 정확히 바꿔 작은 쪽을 쓰며 넘침을 허용하지 않는다. 실행을 시작하면 유휴 기한을 거둔다. 실행 중에는 다시 세지 않으며 일시 정지는 별도 기한을 쓴다. 단조 시계의 `now >= deadline`에서 만료다. 일시 정지는 현재 명령 뒤에 걸리고 걸친 창은 `PausedInWindow`다. 정지 중 스트림 자료는 기록하되 판정 증거로 세지 않는다. watch는 시계가 실제인 실행(벤치, 연습)에서 계속 감시한다. 시뮬레이션 실행의 멈춤 동안에는 가상 시계가 서고 watch는 새 표본을 읽지 않는다(17.8.2절). keep은 해당 카운트다운을 다시 세고 Arm(Kept) 또는 Pause(Kept)를 남긴다.

정리 전체 기한은 **시뮬레이터에도** 적용한다. 각 범위의 teardown 진입 때 한 번 시작하고, 개별 호출이 성공해도 늘리지 않는다. 만료하면 남은 정리 노드를 실행하지 않고 정리 실패를 남기되 끝 안전화는 한다. 첫 Stop은 걸린 동작의 답/기한 뒤 이 정리를 거친다. 두 번째 Stop과 Safety는 cancel 뒤 중단 불가 동작의 유예만 존중하고 정리를 건너뛴다.

`KICK_PERIOD_MS = 250`이다. 각 장비의 arm 되읽기가 state와 주기를 확인하는 즉시 그 장비에 첫 Kick을 내고, 이후 엔진 Wake에서만 주기 Kick을 낸다. 다른 장비의 무장 절차가 진행 중이어도 확인한 장비의 주기는 계속된다. 호스트나 연결 스레드의 독립 주기 발행은 없다. 대상 장비는 접속점마다 최대 8개다. 장비가 알리지 않은 watchdog을 지어내거나 무장 안 된 장비에 자동 kick을 보내지 않는다. 사용자가 명시적으로 부르는 타입의 watchdog.kick은 일반 가드 호출로 남는다. 시뮬레이터 세션은 자동 kick/health를 새로 발생시키지 않는다. 연습에서 쌍둥이에 보내는 kick/health는 결함 모드·선언의 답을 계약 33b대로 받는다. 이 실제 쌍둥이 처리(기존 unsupported/stderr 제한 포함)는 S3-F1과 32b 채택 때 닫는다.

#### 17.8.1 FX-ASK1: 사람의 줄의 기다림 (설계 6.6절, 7장, 8장, ADR 0043)

계획의 `PlanNodeKind::Ask { text }`와 `Operator { text }`(`hbs_plan.md` 2절)를 엔진이 이렇게 돈다.

- **표면(더하기만).** `Effect::Person(PersonRequest)`와 `Input::Person { now, answer: hbs_record::OperatorAnswer }`, `PersonRequest { step, line: PersonLine, text, until, limit_ms }`, `PersonLine { Ask, Operator }`. 효과는 끝 효과이고 그 답이 `Input::Person`이다. 엔진 안의 기다림은 `Pending::Person { until }`다. `waiting_until()`은 시계가 실제인 실행에서 그 `until`을 준다.
- **글.** 노드를 시작할 때 글을 그 자리의 값으로 푼다(`$` 참조, 글 인자와 같다). 값이 없는 이름이면 다른 노드처럼 `unfilled`다: `ask`는 그 판정 줄이 `error`(또는 앞의 실패이면 `not_evaluated(earlier_failure)`)이고, `operator`는 `node_error` 줄(단계 `operator`, 원인 `value_unavailable`)이다.
- **한계.** `until`은 물은 순간에 `PAUSE_LIMIT_MS`를 더한 것이다. DUT 프로필의 `pause_limit`은 더 짧게만 만든다(17.8절의 일시 정지와 같은 상수와 같은 프로필 키). `limit_ms`는 그 길이다.
- **답의 검사.** `ask`는 `yes`, `no`, `none`, `timeout`, `operator`는 `confirmed`, `none`, `timeout`만 받는다. 그 밖은 `unexpected`이고 실행은 그대로다. 묻는 줄이 없으면(`Pending::Person`이 아니면) 거부한다.
- **시간.** 시뮬레이터 세션에서는 기다리는 동안 가상 시간이 흐르지 않는다: 엔진은 `WaitUntil`을 내지 않고, 답의 `now`는 엔진의 지금과 같아야 한다(다르면 거부). `timeout`은 한계를 실제 시간으로 잰 호스트가 준다. 시계가 실제인 실행(연습, 벤치)에서는 `now >= until`인 입력(`TimeReached`, `Wake`, 그 밖)이 오면 엔진이 그 줄을 `timeout`으로 끝낸다. 한계에 닿은 뒤의 답도 받지 않는다: `now >= until`인 `Input::Person`은 답이 무엇이든(`yes`, `no`, `confirmed`, `none`) 그 줄을 `timeout`으로 끝낸다(수정 회차 1의 F1). 스트림 메시지(`Input::Stream`)는 엔진의 시계를 옮기지만 기다림을 끝내지 않는다. 그 뒤의 답이나 `TimeReached`가 옮겨진 시계로 같은 규칙을 따른다. 그 전에 호스트가 준 `timeout`은 거부한다. 기다리는 동안 kick은 지금처럼 돈다(`Wake`는 기다림과 상관없이 받는다).
- **줄.** 답이 오면(또는 시간이 넘으면) `ask`나 `operator` 줄을 쓴다: 단계, 보인 글, 답, `t = [물은 순간, 끝난 순간]`, 실행의 시계. `ask`는 바로 뒤에 모드 `ask`의 판정 줄을 쓴다. 판정은 `yes` 통과, `no` 실패, `none` `inconclusive(no_operator)`, `timeout` `inconclusive(operator_timeout)`이고 그 줄은 판정 밖에 아무것도 담지 않는다(`samples` 0, 창·증거·값·출처 없음). 그 판정은 창 밖의 판정 줄처럼 멈춤을 정한다(본문의 실패는 `on fail`대로, 준비에서는 통과가 아니면 준비 실패, 정리는 계속). 다만 테스트 준비의 `ask`에 답이 없으면(`none`, `timeout`) 준비 실패가 아니다: 판정 줄 뒤에 `operator`처럼 그 준비를 끊는다(아래, 주도 세션 판정 C1). 준비의 `no`는 준비 실패 그대로이고, 파일 준비의 `ask`는 통과가 아니면 파일 준비 실패 그대로다.
- **사람의 줄의 끊음.** `operator`의 답이 `none`이나 `timeout`이면, 준비나 본문에서는 멈춤 `Unanswered(<이유>)`가 그 부분을 끊는다. 테스트 준비의 `ask`가 `none`이나 `timeout`이면 같은 멈춤이 그 준비를 끊는다. 돌지 않은 판정 줄은 `not_evaluated(no_operator)`나 `not_evaluated(operator_timeout)`이고(FX-ENG5의 `cut_part`와 같은 규칙, 막은 줄 없음), 열린 범위는 `stopped_on_error`로 나간다. 준비를 끊으면 테스트의 watch와 본문 줄도 그 이유로 미평가다. 테스트는 정리와 해제를 거쳐 `stopped_on_error`로 나가고 다음 테스트가 돈다. 실행의 끝(`Control::end`)은 아니다. 파일 준비를 끊으면 오류의 멈춤처럼 그 파일의 테스트는 `file_setup_failed`다. 정리 안에서는 아무것도 끊지 않고 다음 줄로 간다. 디버그의 "실패에서 멈추기"는 이 멈춤에서 멈추지 않는다.
- **제어.** 정지, 일시 정지, 재개, 시뮬레이터의 안전화는 `Pending::Person`을 기다림처럼 거둔다. 정지는 사람의 답을 기다리지 않고, 묻던 `ask`의 판정 줄은 정지의 미평가다. 일시 정지 뒤 재개하면 같은 줄이 다시 묻는다(처음 물은 순간과 한계는 그대로). 엔진 시계로 그대로라는 뜻이다(FX-ASK3 C1): 시뮬레이션에서는 묻는 동안과 멈춘 동안 가상 시계가 서 있으므로 다시 묻는 순간도 처음 물은 순간이고, 남은 길이가 다시 한계 전체다. 엔진은 실제 시간을 모르므로, 한계를 실제 시간으로 재는 클라이언트는 재개할 때마다 처음부터 잰다(`hbs_cli.md`의 「엔진 제어의 사람의 줄」). 시계가 실제인 실행에서는 남은 길이만 남는다. 포트 상실 때 묻던 줄에는 줄이 없다.
- **명령줄 호스트.** `hbs_cli`의 시뮬레이터 호스트와 벤치 호스트는 사람에게 물을 통로가 없다: 요청마다 그 자리에서 `none`으로 답한다(`hbs_cli.md` 7.9). 엔진 모드는 제어 통로로 클라이언트의 사람에게 묻는다: `run.person_asked`, `run.person_answer`, `run.person_ended`(꾸러미 FX-ASK2, [`hbs_wire.md`](hbs_wire.md) 25.1.2절, `hbs_cli.md`의 「엔진 제어의 사람의 줄」).
- **시험.** `tests/stage_three/fx_ask1.rs`: 답마다의 판정, `operator`의 끊음과 정리·다음 테스트, 정리와 파일 준비의 `operator`, 테스트 준비의 `operator`와 `ask`(답 없음은 끊음, `no`는 준비 실패), 글의 `$dut.` 풀이, 가상 시간과 프로필이 줄인 한계, 실제 시계의 `timeout`, 한계 뒤의 답과 스트림이 옮긴 시계 뒤의 답, 다른 줄의 답의 거부.

#### 17.8.2 FX-HALTCLK: 시뮬레이션 실행의 멈춤과 가상 시계 (설계 8장, FX-LIVE 요청 2)

시뮬레이션 실행(시계가 가상 시계인 실행, `RunConfig::clock()`이 `Virtual`)이 멈춘 동안 가상 시계는 선다. 멈춤은 일시 정지, 중단점, 단계의 끝, 실패에서 멈추기다(디버그 상태 `Paused`, `AtBreakpoint`, `AtFailure`. 엔진 안에서는 모두 일시 정지가 걸린 상태다).

- **기다림 없음.** 멈춘 동안 엔진은 `watch`의 다음 표본을 위한 `WaitUntil`을 내지 않는다. 시간이 가지 않으니 새 표본 순간이 오지 않는다. 걸린 교환이 없으면 실행은 쉰다: `waiting_until()`은 `None`이고, 다음 입력은 사람의 조작(계속, 단계 실행, 정지, 수동 조작)이나 실행 밖에서 온 사건(제어 상실, 포트 상실)이다. 멈춘 순간에 이미 닿은 표본(그 순간의 다른 읽기가 걸려 있는 동안 일시 정지가 걸렸을 때)은 그 순간의 것이므로 읽는다. 시계는 옮기지 않는다.
- **계속.** 계속하면 `watch`는 멈춘 시각에서 자기 시간표대로 다음 표본을 읽는다(무장한 순간부터 `p`마다, 5.3절). 기록의 시각은 멈춘 시간만큼 건너뛰지 않는다: 계속한 뒤의 줄은 멈춘 시각에서 잇는다. 멈춤에 걸친 창이 없으면 기록의 시각은 같은 실행을 멈추지 않고 돈 기록의 시각과 같다(멈춤 자신의 `pause` 줄은 빼고). 멈춤에 걸친 창은 전과 같이 판정 불가(창 안에서 일시 정지)로 닫힌다.
- **사람의 기다림과 같은 뜻.** 사람의 줄의 답을 기다리는 동안 가상 시간이 서는 17.8.1절과 같다. 실행의 시계 축이 사람이 생각하는 시간으로 늘어나지 않는다.
- **시계가 실제인 실행은 그대로.** 벤치와 연습에서는 실제 시간이 가므로 멈춘 동안에도 `watch`가 표본을 읽는다: 엔진이 다음 표본의 `WaitUntil`을 낸다(FX-ENG1 절의 FR-FNA-24). 정지 중에 온 스트림 자료는 지금처럼 기록하되 증거가 아니다. 일시 정지 한계(실제 시간, 17.8절)는 그대로다.
- **사건 `watch`.** 시뮬레이션의 스트림 메시지는 `sim.advance`의 답 아래에서만 오므로 멈춘 동안에는 오지 않는다. 사건 `watch`는 전에도 멈춤에 기다림을 내지 않았다.
- **호스트.** 시뮬레이션 세션의 호스트(`hbs_cli`)는 엔진의 `WaitUntil`을 `sim.advance`로 보낸다. 엔진이 기다림을 내지 않으므로 보낼 것이 없고, 호스트는 바꾸지 않았다. 호스트는 디버그 조작을 자기 가상 시각(엔진이 마지막으로 받은 시각)에 넣는다.
- **기록 판과 설정.** 기록 판, 기록 줄의 꼴, 설정은 그대로다.
- **시험.** `tests/stage_three/fx_haltclk.rs`의 `a_simulated_halt_asks_no_wait_and_the_watch_samples_on_from_the_halted_instant`: 레벨 `watch`가 무장된 시뮬레이션 실행이 중단점, 일시 정지, 실패에서 멈추기로 멈추면 기다림 없이 쉬고(`waiting_until()`이 `None`, 멈춤과 재개 사이에 줄이 없음), 계속한 뒤 `watch`가 멈춘 시각에서 다시 읽고, 기록의 시각이 멈추지 않은 같은 실행과 같다. `a_sample_of_the_halted_instant_is_read_and_nothing_after_it`: 같은 순간의 두 `watch` 가운데 앞의 읽기가 걸린 동안 일시 정지가 걸리면 뒤의 `watch`는 그 순간의 표본을 읽고, 그다음은 기다림 없이 쉰다. `a_rehearsal_halt_keeps_its_watch_sampling`: 같은 테스트의 연습 세션(벤치 꼴)에서는 멈춘 동안 `watch`가 주기 안마다 읽는다. `tests/stage_three/fx_eng1.rs`의 `a_paused_wait_until_does_not_read_while_the_watch_does`는 연습 세션에서 돈다(전에는 시뮬레이터였다).

### 17.9 저장 안전 계획, 순서와 사다리

**장비 교차 한계(판정 31, FR 판정 96의 D-9).** 엔진이 지은 완전한 역할 순서에서, 장비 A의 두 역할 사이에 다른 장비 B의 역할이 끼면 안전 계획 작성 시 실행을 거부한다. B가 같은 접속점에 있든 다른 접속점에 있든 같다: 한 장비의 역할들은 시작 지연 하나를 쓰므로, 그 사이에 적힌 다른 장비의 차례를 지킬 수 없다. 무장 검사에도 같은 거부가 선다. 세션을 열 때 한 접속점에 다중 역할 장비와 다른 장비가 함께 있으면 그 접속점의 열린 역할 전체를 safe_order에 장비끼리 붙여 명시해야 한다. 그 접속점에서 빠진 역할은 `safe_order_incomplete`로 사전 점검에서 거부한다. 모두 명시했으나 장비가 교차하면 `safe_order_interleaved`다. 단일 장비 접속점과 모든 장비가 한 역할씩인 접속점은 열린 역할을 모두 명시할 필요가 없다. 벤치 호스트는 열 역할의 배선에서 접속점과 장비를 구해 드라이버 시작과 장비 열기 전에 검사한다. 시뮬레이션 호스트도 첫 안전 계획과 energize 전에 엔진의 순수 함수 `validate_session_order`를 호출한다. `SafeOrderBinding { role, connection, device }`는 호스트가 아는 실제 라우팅이며 역할 이름에서 장비를 추정하지 않는다. 진단 `safe_order_interleaved`의 글에는 돌아온 역할, 끼어든 역할, 두 장비와 두 접속점, 그 장비의 앞 역할을 적고, 빠뜨린 역할까지 safe_order에서 장비끼리 붙여 쓰도록 알린다. 다른 접속점의 역할이 서로 다른 두 장비 사이에 끼는 것은 허용하고 항목별 지연이 그 차례를 보존한다. 손 기준은 `fixtures/s3/adapter/safe-order.cases`(판 2), 관문 연결은 L4다. 4단계 O1에서 접속점 전체 계획을 한 번에 시작하는 확장을 다시 검토한다.

**안전화 회차와 호스트 기한(판정 32).** 한 접속점에서 연속된 device.safe는 같은 회차의 시작을 공유한다(34의 3.1절). 엔진은 서로 다른 접속점에 병렬로 Safe를 내고 같은 접속점의 장비는 직렬로 보낸다. 같은 접속점의 모든 Safe가 끝난 뒤 확인 읽기를 한다. 확인 읽기가 회차를 닫기 때문이다. `SafetyEffect::Safe { device, deadline_ms }`는 저장 항목의 남은 delay/grace와 T1/T2 교환 구간으로 계산한 한도를 호스트에 준다. 호스트는 이것을 기존 wire Safe.deadline_ms로 옮긴다. 새 wire 멤버가 아니다. 늦은 앞 요청의 시간을 뒤 지연에 다시 더하지 않는다.

보유가 바뀔 때 장비의 안전 계획 판을 올려 저장한다. 이전 판에 대한 답으로 새 판을 저장했다고 하지 않는다. 무장 전 미저장은 거부, 무장 후 새 판 미저장은 해당 energize 호출을 보내지 않고 안전화다. 빈 계획은 저장한 빈 계획으로 알려야 하며, 미저장 계획에서 EOF가 나면 어댑터는 안전 동작을 지어내지 않는다(34r/F1).

safe_order에 있는 열린 역할 먼저, 빠진 역할은 energize 역순과 열린 순서(16.12절). released_by와 상태 쌍의 놓는 동작을 계획에 포함한다. 같은 채널의 중단 불가 호출에 해당하는 `grace_ms`는 **진행 중 동작의 유예**이지 일반 지연이 아니다. 연습·벤치의 `Timing::Uninterruptible` 호출은 그 장비에 보내는 요청 기한 전체를 grace_ms로 저장하고, 다른 호출은 0이다. 진행 여부는 어댑터가 알므로 저장된 유예를 유휴 채널에 적용하지 않는다. 이 값은 중단 불가 호출을 보내기 전에 저장되어야 한다. `delay_ms`는 앞선 장비들의 최악 안전화 시간 합이다. 한 장비의 역할들은 같은 시작 지연을 쓰며, 장비 안에서는 안전 계획의 항목 차례로 실행한다. 서로 다른 접속점에 계획을 보내는 일은 한 실패에 막히지 않으며, 각 장치의 시작 지연이 순서를 보존한다.

상수 `T1_MS = 1000`, `T2_MS = 5000`은 협력 취소와 두 번째 안전 요청의 기본 여유다. 장비별 기본 구간은 `max(T1, request_deadline)`와 `max(T2, request_deadline)`로 넓힌다. 최악 안전화 예산은 두 구간 + 선언 EOF 종료 한도 + 선언 latency 한도 + 해당 진행 동작의 grace다. 시작 지연에는 앞선 각 장비의 예산을 한 번씩 더한다. 모든 합/밀리초→나노초는 checked 연산이며 넘침·빠진 필수 선언·어댑터가 수락할 수 없는 지연은 `safety_bound_unknown`으로 무장을 거부한다. 알 수 없는 시간을 0으로 쓰지 않는다. 무장 때 장비별 계산 항과 합을 기록한다. 이 예산은 선언에 대한 상한이지 Windows 지터나 실제 안전 도달의 증명은 아니다.

| 걸음(53의 LadderStep) | 진입 효과/기한 | 성공·실패 |
|---|---|---|
| cancel | 걸린 번호의 Cancel, 중단 불가 grace 고려 | 새 일반 호출 없음. 취소 알림 자체에 성공 답을 지어내지 않음 |
| wait_t1 | T1 구간까지 WakeAt | 정상 안전화가 확인되면 종료. 아니면 다음 |
| end_adapter | 해당 접속점 EndAdapter 한 번 | AdapterEnded 확인 뒤만 재시작. 실패/unknown을 숨기고 새 프로세스를 겹쳐 열지 않음. 기한에 unknown으로 닫고 그 답을 기다림(17.9.1절) |
| restart_safe_only | RestartSafeOnly 한 번 | 재연결 값으로 신선함/토큰 무효, 저장 계획 전달. 실패면 unknown으로 진행. 기한에 unknown으로 닫고 그 답을 기다림(17.9.1절) |
| safe | 장비별 Safe | safe-only는 저장 계획과 안전 확인만; 일반 invoke/무장으로 복귀하지 않음 |
| wait_t2 | T2 구간까지 WakeAt | 채널별 도달 확인; 기한에 모르는 채널은 unknown |
| unknown | 원인과 알 수 없는 채널 기록 | 나머지 접속점의 안전화는 계속. 자동 반복 사다리/재시도 없음 |

Closed와 살아 있는 큐의 QueueFull은 각각 lost/unresponsive로 구별하고 둘 다 사다리를 탄다(I13). 안전 순서 도중의 거절·기한·죽음도 같은 사다리다. 사다리의 후반 걸음 자체가 실패해도 앞 걸음으로 돌아가지 않고 남은 기한에 unknown을 닫는다. 보낼 동작이 없는 역할에는 끝 상태 줄을 만들지 않는다(I12). 비상 호스트가 빈 계획의 device.safe를 보내도 답만으로 안전 상태를 만들지 않는다. 레일을 대는 전원의 꺼짐이 직접 확인되면 레일은 확인됨이나, 그것으로 릴레이 자신의 미확인 상태를 덮지 않는다.

#### 17.9.1 늦은 결과 (꾸러미 ENG-LATE, 판정 J128)

사다리는 `end_adapter`와 `restart_safe_only` 걸음의 기한에 그 접속점의 채널을 `unknown`으로 닫는다(위 표). 그 걸음에 호스트가 줄 답(`AdapterEnded`, `Restarted`)은 그 뒤에도 꼭 한 번 온다. 그 답이 **늦은 결과**다. 전에는 엔진이 그것을 받을 데가 없어 `UnexpectedInput`(`no safe-only restart is pending`)이었고, 벤치 호스트는 그것을 내부 오류로 보고 벤치 세션을 끝냈다(`hbs_cli.md`의 「꾸러미 LOAD-2」).

- **늦음은 시각으로 정한다.** 답의 `now`가 그 걸음의 기한 이상이면 늦은 결과다. 호스트가 그 답과 기한의 `Wake` 가운데 무엇을 먼저 주든 같다: 기한 뒤의 답은 먼저 그 접속점을 `unknown`으로 닫고(기한의 `Wake`가 쓰는 줄과 같다) 늦은 결과로 받는다. 기한 전의 답은 지금처럼 사다리의 것이다.
- **받는 쪽은 엔진이다.** 기한에 닫힌 접속점은 그 걸음의 답 하나를 빚지고 그것을 기다린다. 다른 접속점의 안전화는 그대로 이어진다. 실행의 끝(`Finished`)은 빚진 답이 모두 온 뒤다. 그래서 늦은 결과는 그 실행의 기록에 들고, 대화형 벤치는 그동안 `안전화 중`이다. 엔진은 이 기다림에 기한을 따로 두지 않는다: 답이 꼭 한 번, 한도 안에 오는 것은 호스트의 책임이다(링크의 재시작은 기다림마다 10 s, 종료는 5 s. `hbs_link.md` 2절과 3절).
- **빚진 답만 받는다.** 재시작을 빚진 접속점은 `Restarted`만, 종료를 빚진 접속점과 늦게 연 어댑터를 닫는 접속점은 `AdapterEnded`만 받는다. 다른 답과 두 번째 답은 지금처럼 `UnexpectedInput`이고 엔진은 그대로다. 빚진 접속점의 연결 상실(`ConnectionFailed`)은 `connection`과 `fault` 줄을 지금처럼 쓰되 끝 상태를 다시 쓰지 않고, 그 접속점은 계속 기다린다. `end_adapter`나 `restart_safe_only` 걸음의 기한 전 연결 상실도 그 접속점을 `unknown`으로 닫고 그 걸음의 답을 기다리게 한다.
- **늦은 결과는 사다리의 성공이 아니다.** 포기한 사다리를 늦은 결과로 바꾸지 않는다: 끝 상태 줄(채널마다 하나)은 기한에 쓴 `unknown` 그대로이고, 무장은 돌아오지 않으며, 다시 시작하는 사다리도 재시도도 없다. 늦게 끝이 확인된 어댑터도 재시작하지 않는다.
- **적는 자리.** 늦은 결과마다 `connection` 줄 하나다. 철자는 기록 판 5의 것이다(`hbs_record.md`의 「기록 판 5」의 「ENG-LATE가 더한 것」). `at`과 `clock`은 엔진 시계의 그 답의 시각이다.

  | 답 | 줄의 `action` | `detail` | 그 뒤 |
  |---|---|---|---|
  | 늦은 `Restarted`, done | `restarted_late` | 없음 | `SafetyEffect::EndAdapter` 하나. 그 접속점은 그 닫기의 답을 빚진다 |
  | 늦은 `Restarted`, done이 아님 | `restart_failed_late` | 호스트가 준 원인 그대로 | 그 접속점이 끝난다 |
  | 늦은 `AdapterEnded`(사다리의 종료, 또는 늦게 연 어댑터의 닫기), done | `ended_late` | 없음 | 그 접속점이 끝난다. 재시작하지 않는다 |
  | 늦은 `AdapterEnded`, done이 아님 | `end_failed_late` | 호스트가 준 원인 그대로 | 그 접속점이 끝난다 |

- **늦게 열린 어댑터의 처리: 닫기만 한다(판정 J150이 받음).** 엔진은 그 어댑터에 저장 계획, `device.safe`, 확인 읽기, 일반 호출, kick을 내지 않고 곧바로 `EndAdapter`를 낸다. 안전화를 닫기 앞에도 뒤에도 두지 않는다.
  - 까닭: 사다리는 무장 때 기록한 최악 안전화 예산 안에서만 장비에 명령을 낸다. 기한 뒤에 안전 동작을 보내면 선언한 시간 관계가 깨지고, 기록의 끝 상태(`unknown`)에 없는 명령이 생긴다. 사람은 `알 수 없음`을 보고 손을 쓰며, 그 뒤에 소프트웨어가 장비를 바꾸면 놀람이 된다. 대가는 그 늦은 어댑터로 전원을 끌 기회를 버리는 것이다. 그 판단은 `알 수 없음`으로 사람에게 넘긴다.
  - **보장의 범위.** 이 규칙은 엔진의 효과에 대한 것이다: 사다리가 기한에 끝 상태를 닫은 뒤 엔진은 그 접속점에 장비 효과를 내지 않는다(닫기 하나뿐). 재시작 스레드의 안전 전용 열기 자체는 기한 전에 사다리가 청한 걸음이고 장비에 닿을 수 있다(신원 질의 같은 열기의 교환).
  - **드라이버 쪽 전제.** 「닫기는 장비의 출력을 바꾸지 않는다」는 드라이버와 장비의 성질이다: 안전 전용 열기(`mode: safe_only`)는 출력을 바꾸는 정상 열기 동작을 하지 않고(`hbs_adapter`의 safe_only 규칙, 기술 파일 드라이버는 정상 열기의 바이트를 쓰지 않음), 그 어댑터에는 저장한 안전 계획이 없어 EOF에도 보낼 것이 없으며, 강제 종료(`terminate`)는 운영체제가 프로세스를 끝낼 뿐 장비에 쓰지 않는다. 연결이 끊기는 것 자체에 출력을 바꾸는 장비(통신 감시로 꺼지는 장비, 선 신호에 반응하는 장비)는 이 전제 밖이고 엔진이 보장하지 않는다.
  - 재시작이 장비를 다시 연 사실로 신선함을 모두 무효화하고 토큰을 거두는 규칙(`adapter_restarted`)은 그대로다(토큰은 사다리가 이미 거두었다). 어댑터를 끝내는 효과는 이제 두 자리다: 사다리의 `end_adapter` 걸음과 이 닫기.
- **끝난 접속점(꾸러미 ENG-LATE 수정 회차 1, 판정 J150).** 사다리가 `end_adapter`로 어댑터를 끝낸 접속점은, 제때(기한 전)의 안전 전용 재시작이 다시 연 때까지 열린 어댑터가 없다. 그 장비는 그 벤치 세션에서 `adapter_gone`(원인 `adapter_ended`)이다. 늦은 실패, 늦게 열려 닫힌 어댑터, 제때의 재시작 실패, 확인되지 않은 종료가 모두 그렇다. 엔진은 그 장비에 아무것도 내지 않는다:
  - 무장은 호출 전에 거부한다: `safe_plan_unstored`(글은 `<장비>: adapter_ended`). 그 장비의 저장 계획을 쥔 어댑터가 없다.
  - 수동 요청은 `UnexpectedInput`으로 거부한다(호스트는 그 요청을 거부로 답한다).
  - 계획을 저장하지 않는다(`StorePlan` 없음).
  - 뒤의 안전화 회차는 그 접속점의 채널을 요청 없이 곧바로 `unknown`으로 닫는다(원인 `adapter_ended`, 사다리 `unknown` 줄 하나). `Safe`, `Cancel`, `EndAdapter`, `RestartSafeOnly`를 내지 않는다.
  - 벤치로 돌아갈 때(`return_to_bench`) 그 장비는 확인된 끝으로 세지 않는다. 무장 미리보기는 계획이 저장되지 않은 것으로 보인다.
  - 까닭: 전에는 이 장비에 보낸 요청을 호스트가 거부했다. 벤치 세션이 링크 오류로 끝나거나, 끝난 어댑터가 결코 알리지 않는 연결 상실을 기다렸다(`hbs_link.md`의 「꾸러미 ENG-LATE」). 제때의 재시작이 다시 연 장비는 이 표시를 지운다(그 어댑터는 안전 전용이다).
- **호스트 결함 때.** 빚진 답이 끝내 오지 않으면(호스트의 결함, 링크의 한도는 그것을 막는다) 그 실행은 `안전화 중`에 머문다: 엔진은 끝나지 않고, 제어 쪽의 끝이나 심장박동 만료도 그 실행을 끝내지 않으며(엔진은 그 사실을 기록하고 계속 기다린다), 호스트는 장비 잠금을 쥔다. `hbs.exe`를 끝내면 남은 어댑터는 stdin의 EOF로 저장한 안전 계획을 실행하고 끝난다(`SafeOnEof`, 늦게 연 안전 전용 어댑터는 저장 계획이 없어 보낼 것이 없다). 남은 잠금과 통전 의도는 다음 시작의 절차가 다룬다(계약 51).
- **화면.** 벤치 호스트는 그 줄을 다른 `connection` 줄처럼 벤치 관찰에 옮긴다: 장비 상태 `상태 알 수 없음`, 접속점 근거의 출처 `기록`, 그 원인과 그 접속점의 늦은 결과의 차례. 벤치의 까닭은 그 접속점의 늦은 결과를 차례대로 이은 것이고 끝에 늘 `상태 알 수 없음`이 붙는다(`hbs_cli.md`의 「꾸러미 ENG-LATE」, `ux.md` 3절). 늦은 닫기가 늦은 재시작을 가리지 않고, 늦은 결과가 안전 도달로 읽히지 않는다.
- **시험.** `tests/stage_three/late_results.rs`: `a_late_failed_restart_is_recorded_after_the_unknown_end_and_the_run_ends_with_it`(기한에 `unknown`, 실행은 끝나지 않음, 늦은 실패의 줄과 원인, 끝 상태 한 번, 장비에 보냄 없음, 그 답으로 실행의 끝. 잡는 변이: 기한에 실행이 끝남, 사다리의 `restart_failed`로 적음, 끝 상태를 다시 씀), `a_late_opened_adapter_gets_nothing_and_is_ended_unused`(늦게 연 어댑터에 저장·안전·읽기 없이 `EndAdapter` 하나, 닫기의 답 둘(done, unknown)의 줄과 그 답으로 실행의 끝, 끝 상태는 `unknown` 하나. 잡는 변이: 늦은 어댑터로 안전화하거나 확인함, 닫지 않음), `a_late_adapter_end_is_recorded_and_never_restarts`(잡는 변이: 늦은 종료 뒤의 재시작), `an_answer_at_its_deadline_is_late_whichever_the_host_passes_first`(기한의 답은 `Wake` 없이도 늦은 결과, 그 직전의 답은 사다리의 것. 잡는 변이: 도착 차례로 늦음을 정함), `a_late_lane_takes_only_the_answer_it_owes`(빚지지 않은 답의 거부, 장비 목록이 틀린 늦은 재시작의 거부, 연결 상실 뒤의 기다림. 잡는 변이: 아무 답이나 받음, 다른 장비의 재시작을 받음, 연결 상실이 그 접속점을 끝냄), `a_connection_whose_adapter_the_ladder_ended_gets_nothing_more`(수정 회차 1: 늦은 실패와 늦은 닫기 뒤 벤치로 돌아가 무장이 호출 전에 `safe_plan_unstored`로 거부되고, 수동 읽기가 거부되고, 다음 안전화가 보냄 없이 `adapter_ended`로 `unknown`. 잡는 변이: 끝난 어댑터에 무장 호출이나 수동 읽기를 보냄, 다음 회차가 safe를 보내거나 사다리를 다시 오름), `an_on_time_restart_gives_the_connection_an_adapter_again`(제때의 재시작이 표시를 지워 재시작 회차의 safe가 감. 잡는 변이: 제때 다시 연 장비도 끝난 것으로 봄). 바뀐 시험: `durability.rs`의 `cancellation_restart_and_second_attempt_have_one_bounded_path`(종료와 재시작의 기한 뒤 실행이 끝나지 않고 늦은 답으로 끝남), `interruption/late.rs`의 `late_reopen_and_restored_plan_replies_cannot_complete_the_other_lane`(늦은 재열기가 받아지되 다른 접속점을 끝내지 않음), `ladder_positions.rs`의 `cancel_reopen_and_restoring_the_plan_fail_on_the_affected_connection_only`(재열기 중 연결 상실 뒤의 늦은 답).

### 17.10 통전 기록부와 기록 실패

내부에서 `Cleared`를 보류한 동안에도 무장과 장비 무효화 세대를 다시 대조한다. 안전 계획의 최신 판 저장과 각 의도 쓰기의 성공 답이 오기 전에는 CheckedCall도 호출 번호도 만들지 않는다. 실행 중 새 안전 계획을 지을 수 없거나 보류 중 세대 무효화·저장 실패·안전화가 오면 아직 보내지 않은 동작을 원래 위치에 NotSent와 원인으로 기록하고 마지막 유효한 계획으로 안전화한다. 놓는 동작의 완료와 진행 중 동작의 끝도 계획을 다시 계산해 필요한 판을 저장하며, 같은 접속점에 저장과 일반 호출을 겹치지 않는다.

연습·벤치에서 (장비, 끝점, 역할, 채널)의 첫 energize 이상 호출 **앞**에 `Journal(Intend(Energize))`를 내고 `JournalResult(Ok)` 뒤에만 호출한다. 이미지 변경 앞에는 ImageChange 의도도 쓴다. `JournalSerial`은 호출 번호와 별개이며 잘못된 번호의 성공 답은 효과가 없다. 실패하면 호출을 보내지 않고 JournalFailure와 fault(journal_write_failed)를 남기고 안전화한다. 기록 자체도 실패했으면 새 기록 효과는 내지 않는다.

확인 가능한 장비는 직접 확인됨에서, 확인 능력 없는 장비는 지령됨에서 Settle을 낸다. 실패/unknown은 남긴다. Settle은 통전 의도만 지운다. 이미지 변경 의도는 해당 이미지 동작이 성공한 ImageCompleted에서만 지운다. 중단된 굽기는 안전화 후에도 이미지 상태 알 수 없음으로 남는다. 지움 실패를 성공으로 보고하지 않고 다음 시작의 잔존 의도를 보존한다. 저장된 의도는 실제 통전 측정이 아니다.

RecordFailed 뒤에는 정리 대신 안전 순서로 가며 Record와 Capture를 더 내지 않는다. 안전 동작/사다리/Journal의 필요 효과는 계속된다. 종료 4와 미완 기록의 안내는 호스트(N4e) 몫이다. 엔진은 fold·파일을 직접 고치지 않는다.

### 17.11 시계, 워터마크와 기록

연습·벤치의 `engine`은 호스트가 주입하는 시스템 공통 단조 카운터다. `common_counter`는 **설치 배치로 제품 런타임을 확인하고 initialize 선언도 확인한 호스트**만 참으로 준다. 그 연결의 adapter 시각만 같은 기준으로 옮길 수 있고, E3/B16의 증거는 변환이 확인된 시각에만 적용한다. 장비 시계, 바깥 코드 어댑터, 결함 상대의 시각은 기록만 한다. 시뮬레이터의 virtual 규칙은 그대로다. `Stream::at`은 연습에서 호스트 수신 순간이며, 변환 신뢰가 없는 watermark가 관측 공백을 메우지 않는다. 받은 시각이 없는 사건은 도착 시각과 이른 쪽 미지 경계로 적는다. 시계 이름을 지워서 비교하지 않는다.

기록은 **hbs_record의 기존 타입**을 쓴다: ArmEvent, PauseEvent, LadderEvent, ConnectionEvent, ControlLostEvent, JournalFailureEvent, NodeErrorEvent와 머리의 ArmingHeader/BenchHeader/CapabilityVerification. 검증은 Declared/SelfSimulated 둘뿐이다. 새 EventBody나 임의 상태 철자를 엔진에 정의하지 않는다. 기록 판 2의 `StopEvent`와 `NotRunEvent`도 `hbs_record`의 타입이다(FX-STOP 절). 시뮬레이터의 예전 머리에는 새 선택 칸을 채우지 않는다.

무장 성공 시 실제 검사 결과가 있으면 `ArmEvent.reason = Detail { kind: "arming_checks", text: Some(실제 검사 상세) }`로 남긴다. 상세에는 장비별 안전 예산의 계산 항과 합, 보호 설정/되읽기 결과, nominal이 없어 아래쪽 검사 안 한 칸, 검사하지 않은 건강 능력, 두 장비별 승인 목록, 허가의 without_watchdog 사실을 명시한다. 없는 검사 결과를 성공으로 채우지 않는다. 이것은 거부 원인이 아니라 성공에 이른 **실제 검사 기록**이다. 계약 53의 열린 Detail에 뜻을 추가한 작은 계약 변경이며 53 문서 20.2절도 함께 명시한다. 원문 text는 소비자가 상태 판정을 위해 해석하는 새 프로토콜이 아니다. 기계 판정은 engine의 값과 state, 거부 kind로 한다. Job과 신원 원문/수준은 머리의 정식 필드를 쓴다.

### 17.12 종료 경로

`RunEnd::Interrupted`는 제어·세션 안전으로 실행을 끝낸 경우다. 성공을 뜻하는 Completed로 바꾸지 않는다. 기존 `Flow::StoppedOnError`는 중단으로 남은 본문이 실행되지 않은 범위에도 사용한다. 제어를 잃은 원인은 ControlLost 사건으로, 무장 해제 원인은 Arm 사건으로 보존한다. 사람의 첫 Stop은 호스트의 제어 입력과 Interrupted 결과로 구별하며 가짜 제어 상실 사건을 만들지 않는다. 기록 판 2부터 엔진은 받아들인 첫·두 번째 Stop을 `stop` 줄로 쓰고, 그 정지로 돌지 않은 선택 테스트를 `not_run` 줄로 쓴다(FX-STOP 절). FX-ENG4부터는 다른 끝(Safety, 제어 상실, 포트 상실, 만료, 절전 등)이 남긴 선택 테스트도 그 끝의 이유로 `not_run` 줄을 쓴다(17.12.1절). 시뮬레이터의 두 번째 Stop/Safety는 `SafetyEffect::CancelSimulator { serial }`로 한 포트의 기존 device.cancel을 요청한다. 접속점 이름이나 연습 SessionDescription을 만들어 넣지 않는다. 첫 Stop은 현재 교환 뒤 정리를 거치고, 두 번째 Stop/Safety는 취소와 요청 기한 뒤 정리를 건너뛴다. 시뮬레이터를 새 세계로 다시 띄워 안전을 확인했다고 하지 않는다.

| 계기 | 엔진 동작 | 검증 경로와 한계 |
|---|---|---|
| 정상 종료 | 정리·범위 해제·끝 상태, 안전 확인 뒤 무장 유지 | N2 순수 시험 |
| 첫 Stop | 현재 동작의 끝/기한 후 정리·안전화 | N2, 제어 대화록 |
| Safety/두 번째 Stop | 취소·유예·정리 생략·안전 순서·해제 | N2 주입, 두 번째 stop 호스트 |
| 오류/watch 위반 | 정리, 끝 안전화 | 기존 시나리오와 N2 |
| 어댑터 멈춤/죽음 | 해당 접속점 사다리, 나머지 병렬 | G5 결함 상대 |
| USB 다시 잡힘 | 해당 장비 채널 unknown, 단계 오류, 안전화 | 엔진 입력까지만. 묶음 C에 알림이 없어 제품 길 미도달; 4단계 transport 2부 |
| 제어 EOF/심장박동/출력 실패 | 중단·안전 순서·꼬리·끝 | G1/G3, 엔진 모드 |
| 유휴/정지 한계 | 안전 순서와 토큰 해제 | 주입한 시계 경계 |
| Ctrl+C/Ctrl+Break | Stop | 호스트 변환 함수 주입; 실제 신호 미검증 |
| 콘솔 닫기/로그오프/시스템 종료 | 정리 생략, 주어진 시간 안 안전 순서 | N4e 함수 주입; 실제 OS 계기는 자동 확인 불가 |
| 절전 | 안전 순서·해제 | N4e 절전 억제/알림의 함수 시험. 실제 절전 시험 없음 |
| 엔진 충돌 | 엔진 입력 없음. 어댑터 EOF 안전 계획 | G4, SafeOnEof와 F1 |
| 트리 강제 종료 | 소프트웨어 동작 없음, 다음 시작의 잔존 의도(바로잡음: 그 "시작"은 엔진 프로세스가 뜰 때가 아니라 장비를 잠그기 전의 길(벤치 연결, 탐침, 연결 없는 안전화, 명령줄 벤치 실행)이 모두 지나는 `hbs_cli`의 `src/bench/mod.rs`의 `before_lock`이다. 장비를 잠그지 않는 엔진 세션은 남은 채널을 알리지 않고 앱이 통전 기록부를 따로 읽어 보인다. [ADR 0047](../adr/0047-containment-and-orphan-check-at-bench-binding.md)) | G7, 저장 호스트와 testkit 대역 |
| 호스트 멈춤/정전 | 계측기 watchdog/OVP/OCP만 | 소유자 확인 필요, 실장비 없음 |
| 기록을 쓸 수 없음 | 정리 생략·안전 순서, 이후 기록 없음 | Q7, N2와 호스트 시험 |

#### 17.12.1 FX-ENG4: 모든 끝의 돌지 않은 테스트, `let`의 원천, 사건 줄의 약한 항목 (FR 판정 96의 FX-ENG2 요청 1·3·7, FX-STOP 요청 2, FR-FNA-25)

기록 쪽 꼴은 `hbs_record.md` 기록 판 2 절의 FX-ENG4 하위 절이다.

- **끝마다의 `not_run`.** 선택한 테스트가 모두 돌기 전에 실행이 끝나면, 엔진은 걷기가 들어가지 않은 선택 테스트마다 `not_run` 줄을 그 끝의 이유로 쓴다(정지의 규칙과 같다: 현재 파일의 남은 테스트, 그 뒤 파일의 테스트. `duts`·`needs`로 건너뛰는 테스트는 건너뜀 그대로). 이유는 먼저 온 끝이다(`Control::unrun`, 처음 한 번만 정한다):
  - 사람의 Stop은 `stopped`, `SessionControl::Safety`(콘솔 닫기 포함)는 `safety_requested`, 제어 상실(정리 중의 제어 상실도)은 `control_lost`, 시뮬레이터의 `PortLost`와 세션의 `ConnectionFailed`는 `port_lost`, 유휴·일시 정지 한계 만료는 `idle_expired`·`pause_expired`, 절전은 `suspended`, 저장되지 않은 안전 계획(시뮬레이터의 해제 계획, 세션의 계획과 권한 대기)은 `safe_plan_unstored`, 신원 불일치(걷기, 코드 명령의 콜백, 수동 조작)는 `identity_mismatch`.
  - 그 밖에 안전 순서로 실행을 끝내는 오류(통전 기록부 쓰기 실패, 끝나지 않은 코드 명령이나 수동 호출, 바뀐 접속, 무장 기한, kick 거부 등)는 `run_error`다: 안전화를 시작하는 `begin_scoped_safety`가 원인 있는 끝에서 아직 이유가 없으면 그것을 정한다.
  - 쓰는 자리는 걷기가 끊기는 곳 셋과 걷기 자신이다. 시뮬레이터의 안전화(`control_boundary`), 세션 사다리의 끝(`advance_safety`), 시뮬레이터의 포트 상실(`port_lost`)은 열린 범위를 떠난 뒤 쓴다(`Run::cut_walk`). 첫 정지와 정리 중의 제어 상실은 걷기가 그 테스트를 떠난 뒤 쓴다. 신원 불일치로 걷기가 멈추면 그 자리에서 쓴다.
  - 걷기가 시작되기 전(시뮬레이터가 첫 안전 계획을 저장하는 동안)에 끝나면 선택 테스트가 모두 `not_run`이다. 무장한 세션이 시작에서 유휴 한계를 넘었으면 그렇다.
  - 기록부가 실패한 끝(`RecordFailed`)은 그 뒤 줄을 쓰지 않는다(그대로).
- **끊긴 파일 준비.** 끝이 파일 준비를 끊었을 때 그 파일의 선택 테스트는, 파일 준비가 앞서 실패했거나 그 끝이 기록에서 파일 준비의 실패면(`control_lost`, `port_lost`, `identity_mismatch`) 지금처럼 `file_setup_failed`이고, 아니면 그 끝의 `not_run`이다. 시뮬레이터의 두 번째 Stop이 파일 준비를 끊으면 전에는 그 테스트들을 `file_setup_failed`와 `not_run`으로 두 번 썼다. 이제 `not_run`만이다.
- **`let`의 원천(FR-FNA-25, 설계 6.4절 "측정값으로 기록된다").** `let x = call …`은 명령이 출력을 주면 `let` 줄을 쓴다: 원천 `command`(그 명령의 id와 출력 이름), 값, 명령이 준 출처, 명령의 구간과 엔진 시계(`walk::output_let`). `let y = $x`는 `$x`에 값이 있으면 원천 `from`(`x`), 그 값과 `$x`가 지닌 출처로 `let` 줄을 쓴다. 증거 구간과 시계는 없다. 반복 변수처럼 출처가 없는 이름이면 출처도 없다. 값이 없는 이름을 옮기면 줄을 쓰지 않는다(그 이름의 줄이나 노드 오류가 까닭이다).
- **사건 줄의 약한 항목.** 16.4절 E8의 FX-ENG4 항목이다. 바뀐 기준: `stream_faults`의 n 40, 41.
- **시험.** `tests/stage_three/fx_eng4.rs`(시뮬레이션과 연습 세션의 Safety, 제어 상실, 절전, 정리 중의 제어 상실, 시뮬레이터의 포트 상실, 세션의 접속점 상실, 일시 정지 만료, 시작의 유휴 만료, 통전 기록부 실패, 저장되지 않은 해제 계획, 끊긴 파일 준비, 이름 복사의 `let`. 끝마다 `not_run`과 이유, 접기, 종료 코드, `hbs_record::export`의 JUnit·CSV), `tests/stage_two/guard.rs`의 `a_mismatched_identity_leaves_the_later_tests_unrun`, `tests/stage_two/streams.rs`의 `a_strong_match_after_weak_items_passes_the_expect`와 바꾼 `weak_item`, `src/fixtures/command_callbacks.rs`의 `the_let_of_a_command_output_names_the_command_and_its_output`. 바꾼 기대: `tests/lost`의 `port_lost_at_every_other_exchange`(첫 안전 계획 중의 포트 상실이 남긴 테스트), `tests/stage_three/positions.rs`(머리의 판 2), `tests/stage_two/scenarios.rs`의 `stream_faults` 기준.
- **남은 것(FX-END가 닫음).** FX-ENG4 때 코드 명령은 벤치 세션에서만 돌아 `let x = call …`의 줄을 걷기를 거쳐 시험하지 못했다. 시뮬레이션의 `host_only` 코드 명령(D-8, FX-ENG3)이 들어와 FX-END가 그 시험을 더했다: `tests/stage_two/fx_end.rs`의 `a_command_output_and_its_copy_leave_their_let_lines_through_the_walk`(`let s = call acme.speed …`와 `let w = $s`의 `let` 줄, 원천 `command`와 `from`), `hbs_cli`의 `fx_simcmd::a_host_only_code_command_runs_to_its_verdict_and_record`(실제 호스트, 같은 단정).
- **끝 자체를 적는 줄.** 줄이 따로 없는 끝이 남긴 테스트가 없을 때의 틈은 17.12.2절이 닫았다.

#### 17.12.2 FX-END: 끝 자체를 적는 줄 (FR 판정 96의 FX-ENG4 요청 1)

기록 쪽 꼴은 `hbs_record.md` 기록 판 2 절의 「끝 자체를 적는 줄」 하위 절이다.

- **줄.** 실행의 첫 끝(`Control::unrun`, 17.12.1절)이 자기 줄이 없는 끝이면(`NotRunReason::has_own_line`이 거짓) 엔진은 그 끝의 `run_end` 줄을 한 번 쓴다: 이유, 받아들인 때의 위치, 받아들인 시각(`Control::end(reason, now)`가 그 끝과 함께 둔다), 기록의 시계. 사람의 정지는 `stop`, 제어 상실은 `control_lost`, 포트 상실은 `fault` `port_lost`가 이미 적으므로 `run_end`를 쓰지 않는다. 첫 끝 뒤에 온 끝은 실행의 끝을 바꾸지 않는다. FX-END 때는 그래서 줄이 없었다(예: 첫 정지 뒤의 "안전 상태로"). FX-ENG5부터는 남은 절차를 건너뛰게 한 뒤의 끝도 줄이 있다(17.12.3절).
- **위치.** 정지 줄과 같은 함수(`walk::stop_step`)다: 준비·본문·정리에서 걷던 노드, watch를 무장하던 테스트. 테스트 사이, watch를 닫는 중, 해제 중, 걷기 밖(시뮬레이터가 첫 안전 계획을 저장하는 동안, 끝 안전화)에는 없다.
- **쓰는 자리.** 끝을 받아들이는 자리는 여럿이고 그 가운데 몇은 걷기가 한 걸음을 가는 중이다(예: 걷기가 낸 동작이 해제 계획을 저장하지 못함). 그래서 받아들일 때는 이유와 시각만 두고, 줄은 걷기가 서 있을 때 쓴다: 다음 `advance`의 고리 머리, 원인 있는 안전화의 시작(`begin_scoped_safety`), 걷기를 끊는 `Run::cut_walk`(열린 범위를 떠나기 전), 걷기 안의 신원 불일치(`walk::mismatched`, 범위를 떠나기 전). 그래서 그 줄은 늘 그 끝이 끊은 범위의 `leave` 앞에 있다. `Started` 전(기록이 아직 없다)과 실행이 끝난 뒤에는 쓰지 않는다.
- **끝마다.** "안전 상태로"(시뮬레이터와 연습 세션), 절전, 일시 정지 한계 만료(연습 세션. 시뮬레이터의 일시 정지에는 한계가 없다), 저장되지 않은 해제 계획(시뮬레이터), 신원 불일치(걷기, 코드 명령의 콜백, 수동 조작), 원인 있는 안전화의 실행 오류(예: 통전 기록부 쓰기 실패). 유휴 한계는 실행이 시작할 때 거두므로 시작에서만 끝낸다: 그 줄에는 위치가 없고 모든 선택 테스트가 `not_run`이다.
- **끊은 부분.** FX-END 때는 걷기가 열린 범위를 `stopped_on_error`로 떠나고 남은 판정 줄을 쓰지 않았다(정지의 `not_evaluated(stopped)`와 달랐다). FX-ENG5부터는 그 줄이 그 끝의 미평가다(17.12.3절). 접기가 끊긴 테스트를 `중단(그 끝)`으로 읽는 근거는 `run_end` 줄이다.
- **시험.** `tests/stage_three/fx_end.rs`: 안전 상태로와 절전(시뮬레이터와 연습), 일시 정지 만료(연습), 해제 계획(시뮬레이터), 통전 기록부 실패(연습), 신원 불일치(`ecu_a`의 쌍둥이), 시작의 유휴 만료, 정리 중의 안전 상태로. 각 시험이 보는 것: `run_end` 줄과 위치·시각, 테스트를 떠나기 전, `not_run` 없음, 접기(`Aborted`, `cut_by`), 종료 코드, `hbs_record::export`의 JUnit·CSV. 바꾼 기대: `tests/stage_two/guard.rs`의 `a_mismatched_identity_stops_the_run`(`run_end` 줄이 `fault`와 `leave` 사이에 선다).

#### 17.12.3 FX-ENG5: 뒤의 끝과 끝이 끊은 판정 줄 (FR 판정 96의 FX-END 요청 3a·3b)

기록 쪽 꼴은 `hbs_record.md` 기록 판 2 절의 「끝이 끊은 판정 줄과 뒤의 끝」 하위 절이다.

- **뒤의 끝(3a).** 실행의 끝 뒤에 받아들인 끝은 `Control`이 한 번씩 둔다(`Control::end`가 실행의 끝을 돌려주고, 뒤의 끝은 `later`에 둔다). 줄을 쓰는 자리(`say_end`, 17.12.2절의 자리들)에서 저울질한다:
  - 그 끝이 왔을 때 걷기가 이어지고 있었으면(실행의 끝이 걷기를 이어 가게 한 끝: 사람의 첫 정지, 정리 중의 제어 상실이 정리를 잇는다) 그 끝이 걷기가 남긴 절차를 건너뛰게 한다. 그 끝이 걷기를 끊는 끝이 되고(`Control::cutting`), 자기 줄이 없는 끝이면 `run_end` 줄을 쓴다. 꼴, 위치(`walk::stop_step`), 시각(받아들인 때)은 첫 끝의 줄과 같다.
  - 걷기가 이미 끊기는 중이거나 끝났으면(앞 끝의 안전 순서가 진행 중: 세션의 사다리, 시뮬레이터의 다음 경계의 끊음, 끝 안전화) 건너뛰게 한 것이 없어 줄이 없다.
  - 같은 끝은 한 번이다: 실행의 끝과 같은 이유, 이미 저울질한 이유는 다시 두지 않는다.
  - 걷기가 이어지는지는 `Run::say_end`가 본다: 걷는 중이고, 세션의 안전 순서(`Run::safety`)가 없고, 시뮬레이터의 안전화 표시가 없다. 걷기 안의 신원 불일치(`walk::mismatched`)는 걷기가 이어지는 중이다.
- **이름 붙은 비상.** 끝을 받아들이는 자리가 비상(`Run::emergency`)을 세우면 그 끝을 곁에 둔다(`Run::emergency_end`). 안전 순서의 시작(`begin_scoped_safety`)은 이름 없는 비상만 `run_error`로 받는다. 그래서 첫 끝 뒤의 "안전 상태로"가 `run_error` 줄을 따로 남기지 않고, 이름 없는 오류(통전 기록부 쓰기 실패, kick 거부 등)는 뒤의 끝일 때도 `run_error`다.
- **실행의 끝은 그대로.** `not_run`의 이유는 실행의 끝이다(17.12.1절). 걷기 안의 신원 불일치가 뒤의 끝이면(첫 정지의 정리 중) 남은 테스트는 정지의 `not_run`이다. FX-END 때는 불일치의 철자였다. 종료 코드 규칙은 그대로다.
- **끝이 끊은 판정 줄(3b).** 걷기를 끊을 때(`Run::cut_walk`, `walk::mismatched`) 걷기를 끊는 끝(`Control::cutting`)이 선 부분의 판정 줄 가운데 돌지 않는 줄은 그 끝의 미평가다(`walk::leave_all`, `walk::cut_part`). 이유의 철자는 `NotRunReason`의 철자다(`NotRunReason::cut_line`, `hbs_schema::NotEvaluatedReason`). 정지의 `stopped`와 같은 규칙이다(FX-ENG2, 위 FX-STOP 절):
  - 파일 준비, 준비, 본문의 프레임마다 안쪽부터, 그 프레임의 돌지 않는 판정 줄(지금 노드의 열린 창에서 정해지지 않은 줄, 아직 시작하지 않은 노드의 줄, 그 뒤 노드의 줄)을 쓰고 그 프레임의 범위를 떠난다. 아직 들어가지 않은 범위 아래의 줄은 계획 경로를 지닌다.
  - 준비를 끊으면 테스트의 watch 줄과 본문의 줄도 미평가다. 본문을 끊으면 무장한 watch 가운데 정해지지 않은 줄도 미평가다(그 끝이 watch를 닫지 않았다). watch를 무장하던 테스트(`TestAt::Arming`)를 끊으면 watch 줄과 본문의 줄이 미평가다.
  - 앞선 실패나 오류가 있으면 그 이유를 따른다: 디버거에 잡아 둔 실패, 스트림 메시지가 낸 오류나 watch 위반, 그 순간의 읽기를 기다리던 실패. `on fail continue`의 실패는 그 step의 프레임에만 그렇다. 막은 줄이 있으면(준비의 실패) 그 줄 아래에 계획 경로로 쓴다. 그 밖의 줄은 그 끝의 미평가다.
  - 정리(테스트·파일의 teardown, 해제)는 쓰지 않는다: 첫 정지는 정리를 끊지 않고, 정리를 건너뛴 끝은 그 끝의 줄이 정리 실패로 말한다. watch를 닫는 중(`TestAt::Disarm`)에는 끝의 위치가 없어 줄을 쓰지 않는다(정지와 같다, 남은 것).
  - 걷기는 그 뒤 돌지 않으므로 이름 칸(slot)은 바꾸지 않는다.
- **포트 상실(FX-ENG5 때).** FX-ENG5는 포트 상실(`port_lost`)이 끊은 줄을 쓰지 않았다(`walk::leave_all`의 예외): 1·2단계의 기준 기록과 그것을 견주는 시험이 그 꼴을 박아 두어 그 꾸러미의 범위 밖이었다(FX-ENG5 보고의 요청 1). FX-PORT가 그 예외를 지웠다(17.12.4절).
- **정지가 watch 무장을 끊을 때.** 사람의 정지가 watch를 무장하던 테스트를 찾으면 FX-STOP 때는 테스트를 바로 정리로 보내고 watch 줄과 본문의 줄을 쓰지 않았다. 이제 그 줄들이 `not_evaluated(stopped)`다(위 FX-STOP 절의 "끊은 부분의 남은 판정 줄은 미평가"와 같은 규칙).
- **시험.** `tests/stage_three/fx_eng5.rs`: 첫 정지의 정리 중의 "안전 상태로"(시뮬레이터와 연습: 두 줄, 정리 실패, 종료 코드), 같은 끝 두 번과 kick 거부의 `run_error`, 안전 순서 중의 절전·"안전 상태로"(줄 없음), 본문을 끊은 "안전 상태로"·절전·일시 정지 만료(시뮬레이터와 연습: 본문의 줄과 watch 줄), 준비를 끊은 "안전 상태로", watch를 무장하던 테스트를 끊은 "안전 상태로"와 정지, 앞선 실패의 이유, 첫 정지의 정리 중의 신원 불일치(정지의 `not_run`). 바꾼 기대: `tests/stage_three/positions.rs`의 `failed_setup_and_interrupted_setup_keep_distinct_evidence_for_the_same_plan`(제어 상실이 끊은 줄이 `not_evaluated(control_lost)`). `hbs_cli`의 `tests/fx_end/`(실제 `hbs.exe`와 `hbs-sim.exe`의 신원 불일치가 끊은 19행).

#### 17.12.4 FX-PORT: 포트 상실이 끊은 판정 줄 (FR 판정 96의 FX-ENG5 요청 1)

계약 변경이다. 기록 쪽 꼴은 `hbs_record.md` 「끝이 끊은 판정 줄과 뒤의 끝」의 하위 절 「포트 상실이 끊은 판정 줄」이다.

- **줄.** 시뮬레이터의 `PortLost`와 세션의 `ConnectionFailed`가 걷기를 끊으면 그 상실이 선 준비·본문의 돌지 않는 판정 줄을 `not_evaluated(port_lost)`로 쓴다. `walk::leave_all`의 `PortLost` 예외를 지웠고, 규칙은 17.12.3절의 다른 끝과 같다: 파일 준비·준비·본문의 프레임마다 안쪽부터, 준비를 끊으면 watch 줄과 본문의 줄까지, 본문을 끊으면 정해지지 않은 무장 watch까지, watch를 무장하던 테스트를 끊으면 watch 줄과 본문의 줄. 앞선 실패나 오류가 있으면 그 이유(`earlier_failure`, `earlier_error`)와 막은 줄을 따른다(FX-ENG2와 같다). 정리(teardown, 해제)는 쓰지 않는다: 정리 중에 잃으면 그 줄은 없다.
- **차례.** 걸려 있던 교환의 줄, `fault` `port_lost`(5.8절의 1, 2), 끊은 줄, 범위의 `leave`(`port_lost`, 정리 중이면 `stopped_on_error`), `not_run`, 끝 상태. 세션의 접속점 상실은 `connection`과 `fault` 줄을 바로 쓰고, 끊은 줄과 `leave`는 사다리가 끝난 뒤 걷기를 끊을 때(`advance_safety`의 `Run::cut_walk`) 쓴다. 어느 쪽이든 끊은 줄은 `fault` 뒤, 그 테스트의 `leave` 앞이다. `run_end` 줄은 없다: 포트 상실은 자기 줄(`fault`)이 있는 끝이다.
- **접기.** 판 3에서 `fault` `port_lost`가 열린 테스트나 파일 범위를 끊는다(`hbs_record.md`). 판 1·2의 기록은 지금처럼 접힌다. 준비나 본문이 끊긴 테스트는 지금처럼 오류다(흐름 `port_lost`): 끊은 줄은 무게가 없어 검사를 늘리지 않고 준비 실패를 세우지 않으며 `TestResult::cut_by`도 없다(제어 상실처럼 자기 줄과 흐름이 접는다).
- **기준.** 엔진이 쓰는 기록은 판 3이라 포트 상실 실행을 기준 기록과 견주는 시험은 판 3의 손 기준과 견준다: `fixtures/s7/ports/sim_lost.run.jsonl`(1단계 `sim_lost`에 판 3과 끊은 9·10·12행), `a_sim_lost.run.jsonl`(같은 줄, 2단계 다시 낸 머리), `stream_faults.run.jsonl`(2단계 `stream_faults`에 판 3과 일곱째 step의 끊은 44행). 타입 있는 꼴과 접기는 `hbs_record::fixtures`의 `events_sim_lost_cut`, `result_sim_lost_cut`, `events_stream_faults_cut`, `result_stream_faults_cut`이다. 판 1 기준(`fixtures/s1/runs/sim_lost`, `fixtures/s2/runs/a_sim_lost`, `stream_faults`)은 바이트를 바꾸지 않았고 그것을 접는 시험은 그대로다.
- **시험.** `tests/stage_three/fx_port.rs`: 본문을 끊은 시뮬레이터의 포트 상실과 연습 세션의 접속점 상실(8행 검사와 4행 watch, 차례, 정리 없음, 접기, 종료 코드), 준비를 끊은 포트 상실(준비 실패 없음), 앞선 실패의 이유, 정리 중의 포트 상실(줄 없음), 파일 준비를 끊은 포트 상실(파일 범위의 줄, 테스트는 지금처럼 파일 준비 실패). 바꾼 기대: `tests/lost`의 `port_lost_in_a_window`(9·10·12행), `tests/replay`의 `sim_lost_gives_the_reference_lines`(판 3 기준), `tests/stage_two/scenarios.rs`의 `stream_faults_gives_the_reference_lines`(판 3 기준), `tests/stage_two/streams.rs`의 `the_port_lost_while_a_barrier_is_outstanding`(무장하던 관찰자와 열린 창의 줄), `tests/stage_three/positions.rs`의 `failed_setup_and_interrupted_setup_keep_distinct_evidence_for_the_same_plan`(포트 상실이 끊은 줄이 `not_evaluated(port_lost)`).

### 17.13 S3-N2가 닫을 프로세스 없는 사례

각 행은 순수 값과 주입 시계로 시험한다. 결함 상대가 필요한 관문 입력은 행 h, 프로세스의 사다리는 32b/GATE다.

| 사례 | 입력/상태 | 기대 |
|---|---|---|
| A1 연결 | 유효/누락/중복 SessionOpened | 유효만 연결됨·계획 저장; 나머지 오류, 호출 없음 |
| A2 연결됨의 등급 | observe/de_energize 및 나머지 등급 | 앞 둘만 허용. Arming 보호 절차를 일반 명령이 흉내 못 냄 |
| A3 무장 | 모든 계획 저장·건강·보호 확인과 사람 요청 | 한 번 armed, 유효 토큰으로 실행. 중복 요청은 새 권한을 발급하지 않음 |
| A4 부분 보호 | 첫 설정 성공, 둘째 실패; 원래 값 유/무 | 알려진 복구/조임만, 무장 거부; 미확인 채널 안전화 |
| A5 nominal | 보호가 nominal 미만/최대 초과/경계, nominal 없음 | 앞 둘 거부, 경계 통과, 없음은 검사 안 함 기록 |
| A6 장비별 승인 | 되읽기/검증 승인 각각 유/무, 다른 장비 승인 | 정확한 장비/종류만 인정; 허가로 대체 안 됨 |
| A7 신원 | 네 상태, Absent/Unreadable/빈 필드, 중복 기대 키 | Mismatched만 신원으로 거부, 원문과 상태 모두 유지 |
| A8 허가 | 바인딩의 각 항목 변경, 신원 순서만 변경, 중복·누락, 만료 직전/같음/뒤 | 값 일치만, 순서는 의미 없음, 만료 경계에서 거부 |
| A9 watchdog 허가 | energize 역할 하나에 없음, 플래그 거짓/참 | 거짓 거부; 참 명시 기록. 선언되지 않은 watchdog 안 만듦 |
| A10 팩 | Product/Enabled와 나머지, 제품 타입/외부 타입/벤더 | 허용 팩만 무장, 비제품 동작은 energize 이상. 시뮬레이터는 기존 동작 |
| T1 토큰 | 각 RevocationReason의 사건, 같은 지문, 배너/변수 변경 | 이유별 한 번 해제, 같은 지문과 비안전 변경은 유지 |
| T2 유휴/정지 | 상수/프로필 중 짧은 기한 직전·같음·뒤, keep | 경계에 안전화·해제, keep은 기록하고 다시 셈 |
| T3 Pause | 명령 도중 요청, 창에 걸침, 정지 중 event/watch | 명령 경계 정지, 창 판정 불가, event 기록만, watch 지속 |
| T4 정리 전체 | 개별 요청이 계속 성공하며 전체 기한 초과 | 남은 정리 중단, 정리 실패, 끝 안전화 수행. 시뮬레이터도 같음 |
| L1 사다리 | cancel→T1→종료→safe-only→safe→T2 | 이름/순서/기한 일치, 각 경계 직전엔 다음 걸음 없음 |
| L2 사다리 결함 | 각 걸음의 거절/기한/연결 끊김/unknown | 앞 단계로 반복하지 않고 기한 내 unknown; 원인 보존 |
| L3 병렬 | 접속점 둘, 하나가 응답 없음 | 건강한 쪽 안전화가 막히지 않음, 같은 접속점 두 교환은 없음 |
| L4 안전 순서 | 일부 safe_order, released_by, grace 진행 중 | 빠진 역할도 순서대로, 누적 시작 지연, grace는 해당 진행 호출만 |
| L5 계획 저장 | 이전 판 답/새 판 저장 실패/빈 계획 | 이전 판으로 새 판 성공 안 함, energize 안 보냄, 빈 계획은 구별 |
| L6 시간 선언 | 빠진 EOF/latency, 넘침, kick 장비 8/9 | 모르는 예산 무장 거부, 8 허용·9 거부, 누락 kick 없음 |
| L7 늦은 결과(ENG-LATE) | 종료·재시작 걸음의 기한 뒤에 온 답, 그 답과 `Wake`의 차례, 늦게 열린 어댑터 | 기한에 unknown, 그 답을 늦은 결과 줄로 받고 실행은 그 뒤에 끝남; 늦게 연 어댑터는 보냄 없이 닫음(17.9.1절) |
| F1 신선함 | 각 무효화 사건 뒤 on/clear_trip, 같은 시각의 읽기 전후 | 사건 뒤 읽은 값만 증거. 벤더/unguarded는 장비 전체 무효 |
| F2 하한 | rating_min 바로 아래/같음, 레일 min 아래 | 장비 하한 아래 거부, 레일 하한 아래 허용+주석, 값 깎지 않음 |
| F3 너비 | span 없음/0/넘침/영역 걸침/마지막 바이트 | destructive 너비 미확인 거부, 한 영역에 전부 든 것만 허용 |
| F4 이미지 | 미지/깨진/선언 불일치/빈 구간/raw base 유무 | 판독기의 거부 유지, 허용 구간만 가드 사용 |
| F5 안전 규칙 | 인자 있는 safe verb/잘못된 효과, 인자 있는 start | 기존 Unsupported 그대로; catalog 규칙 한 함수 |
| J1 의도 | 첫 energize 앞 Journal 성공/실패/엉뚱한 serial | 성공 뒤에만 Call, 실패는 안전화, 엉뚱한 성공은 상태 불변 |
| J2 지움 | 확인됨/지령됨/실패/unknown; 이미지 중단 | 가장 좋은 가능 수준에서만 통전 지움, 이미지 unknown 유지 |
| J3 기록 실패 | 본문/정리/안전화 중 RecordFailed | 이후 Record/Capture 없음, 안전 동작은 수행, 호스트 종료 4 |
| C1 제어 잃음 | 호출 대기/시간 대기/구독/장벽/정리/안전화 | 각 자리에서 중단·안전 순서, 꼬리·끝, 안전화 생략 없음 |
| C2 Stop | 첫 요청, 둘째 요청, 중단 불가 진행 | 첫 요청은 끝/기한 뒤 정리, 둘째는 유예 뒤 정리 없이 안전화 |
| C3 OS 입력 | Console의 다섯 갈래/Suspend/UsbReattached | 17.12의 경로, USB는 미지 채널과 오류 |
| O1 보내는 것 없음 | 빈 안전 위치 역할, 빈 계획 장비 | device.safe 답만으로 끝 상태 생성 안 함, 열린 장비 이름 보존 |
| O2 시각 | 공통 카운터 확인/불가, 외부·결함 상대 watermark | 확인한 변환만 E3/B16에 사용; 원문/시계 기록 유지 |
| O3 kick | 기한 직전·같음, 엔진 Wake 없음, 쓰기 거절 | 주입 Wake에서만 발행, 멈춘 엔진은 kick 없음, 거절은 안전화 |

### 17.14 단계 표지, 하류 맞춤, 보장과 한계

S3-N2가 연습 세션 생성과 모든 SafetyInput 갈래를 순수 상태 전이로 구현했다. 비공개 무장 권한은 효과나 기록에 나오지 않고, 계획 저장과 기록부 의도 확인 뒤에만 CheckedCall을 만든다. 기존 단계 표지 시험은 입력·기한·거절·중단·안전화의 동작 시험으로 교체했다. S3-ON은 관문 뒤 `RunTarget::Bench`와 명령줄의 벤치 세션을 연결했다.

W-3 맞춤: CLI와 engine 시험의 RunConfig는 SIMULATOR를 명시한다. 구현된 세션을 막던 오류 갈래와 CLI의 대응 문구는 제거했다. CLI는 시뮬레이터의 장비·역할 묶임으로 17.9절의 순서를 실행 전에 확인한다. 판정 30에 따른 std supply의 보호·워치독 읽기 추가는 팩과 레지스트리 다이제스트를 바꾸므로, 계약 29의 손 기준과 기대 표의 해당 다이제스트도 함께 다시 냈다. 기존 시나리오의 장비 교환과 판정은 그대로다.

`tests/stage_three`의 arming·durability·control·interruption·releases·images는 주입한 시계와 손으로 준 장비 답으로 17.13절의 전이와 실패를 검사한다. fault_positions는 길이가 다른 계획의 모든 호출·대기·정리·끝 안전화 교환 경계에 제어 상실 세 갈래와 기록 실패를 넣는다. 스트림 구독·장벽 도중의 상실과 기한은 interruption에서 별도로 검사한다. 단계 밖 입력은 거부 전후의 다음 답을 대조하며, fixture 설정의 원천·시계, 상수와 SessionShape 비공개 필드의 compile_fail도 검사한다. 기존 시뮬레이터 시험은 함께 돈다.

놓는 동작의 의무는 해제 호출이 성공할 때만 지운다. 실패·결과 불명에서는 저장된 안전 계획과 실행 끝의 의무가 남는다. 시뮬레이터에서도 `released_by` 선언의 통전 전에 늘어난 계획을 저장하고, 저장 답이 성공한 뒤에만 호출을 낸다. 해제가 성공해 계획에서 빠진 역할은 실제 해제 답에 근거해 지령됨으로 끝나며 확인됨으로 바꾸지 않는다. 장비의 endpoint·channel 이름은 해당 장비 안의 이름이다. 다른 장비가 같은 이름을 보고한 것을 한 물리 채널로 추론하지 않는다. USB 재포착은 예전 경로를 쓸 수 없음으로 만들고 그 경로에 다시 요청하지 않는다.

안전 계획 저장과 안전 요청의 기한 초과·연결 상실도 교환의 결과로 기록한다. 쓰지 않았다는 호스트 사실이 있으면 미전송, 쓴 뒤 답을 잃었거나 기한만 지났으면 불명이다. 대기를 끝낸 뒤의 늦은 답은 다음 저장이나 안전 요청을 시작하지 못한다. 접속점 안전화가 진행 중인 교환을 버려 성공으로 바꾸지 않는다.

보장: 토큰은 밖으로 나가지 않는다. 무장은 가드·신원·허가·한계의 면제가 아니다. 사다리·취소·저장 실패를 성공으로 삼지 않는다. 원문과 미지 값을 보존한다. `hbs_link`는 프로세스/큐/재시작과 reserve를 맡고 엔진은 그 값을 주입받는다. 어댑터 종료 호출은 사다리의 자리뿐이다: `end_adapter` 걸음과, 늦게 열린 재시작의 닫기(17.9.1절, 꾸러미 ENG-LATE). 기록된 고아는 계약 51·32b의 별도 다음 시작 절차다. 접속점 16과 kick 장비 8을 넘기면 거부한다.

가정 금지: 보고된 정격이 실제 정격이다, 건강 응답이 안전 도달이다, 지령됨이 확인됨이다, 사다리가 항상 장비를 안전하게 한다, Job 확인이 모든 상위 Job을 증명한다, 서로 다른 주소가 서로 다른 장비다. 별칭/USB COM 변경은 계약 51의 이름 붙은 한계다. G7의 고아 종료는 기록된 프로세스 하나이며 자손 전체를 보장하지 않는다. 실제 장비·Windows 지터·정전은 자동 시험으로 닫지 못한다.

4단계 이후: 레벨 스트림 소비자, 파생 읽기, 확인 읽기 원천의 타입 키(OD-27). `sim.advance`의 아는 거절은 새 낱말로 나누지 않는다(OD-28). 3단계에는 개발 중 팩 사용, DLL 적재, 벤치 제어/디버그 제어 메시지, USB 재포착 알림 생산자가 없다. 제품이 안 쓰는 메시지나 우회 설정을 더하지 않는다.

### 17.15 무장 보호 되읽기와 워치독 주기 (S3-N2, 판정 30)

`WATCHDOG_PERIOD = 2_000_000_000 ns`(2 s)를 계측기에 요청하고, 되읽은 주기가 `WATCHDOG_MIN_PERIOD = 1_000_000_000 ns` 이상이고 요청 주기 이하일 때만 통과한다. 각각 kick 주기의 8배와 4배다. 새 설정이 아니다. 이 구간 밖, 단위 불일치, 알 수 없는 값은 받아들인 원문 값과 함께 `protection_unconfirmed`다. Windows 지터와 실제 계측기 시간 특성은 실장비 없는 3단계가 증명하지 못하는 이름 붙은 한계이며 16장 F7.7(e)와 4단계에서 다시 본다.

보호·워치독 그룹의 setpoint 동작을 선언된 인자와 한계로만 구성한다. 보호 인자는 연결된 한계의 최대와 계측기 정격의 작은 쪽을 요청한다. 되읽기는 그 동작의 `confirmed_by`가 가리키는 level 읽기이고, 보호 인자는 같은 한계 종류와 차원의 필드, 워치독 인자는 같은 이름의 duration 필드로 대응한다. 워치독 읽기는 `state`가 `armed`임도 확인한다(FX-D26부터 그 필드와 낱말은 타입의 `armed` 선언이다, 17.15.1절). `confirmed_by` 또는 대응 필드/능력이 없으면 장비별 되읽기 불가 승인이 있어야 하고 확인하지 않았다고 기록한다. 이 승인은 선언된 읽기가 실패하거나 한계를 어긴 답을 통과시키지 않는다. 출처는 읽기가 선언한 출처와 같아야 한다.

장비 정격 하한의 거부는 계약 53의 `below_rating_min`이며 DUT 하한의 허용된 `below_min`과 다르다. 쓰기 주소는 타입의 span 전체를 단일 허용 영역과 비교한다. 누락/0/넘침은 `span_unavailable`로 원래 주소와 원인을 남긴다. 손 기준은 `fixtures/s3/runs/guard-refusals.lines`다.

#### 17.15.1 보호와 워치독의 선언 (FX-D26, FR 판정 99의 판단 D-26)

무장은 하드웨어 보호와 계측기 워치독을 그룹 이름 글자로 알아보지 않는다. 타입의 선언(`hbs_catalog.md` 16.5.1절의 `protects`, `armed`)만 읽는다. 위 17.5절과 17.15절의 "보호·워치독 그룹"은 이 선언을 단 그룹이다.

1. **무장할 동작.** 역할이 연 끝점이 알린 그룹(끝점이 보고하고 드라이버가 선언한 것) 가운데 타입이 `protects`를 선언한 그룹의 `setpoint` 동작이다. `"hardware"`는 17.5절 3의 보호 쓰기(한계에 묶인 인자, 최대 이하·nominal 이상의 되읽기), `"watchdog"`은 워치독 쓰기(시간 인자, 17.15절의 주기)다. 선언하지 않은 그룹은 이름이 `protection`이나 `watchdog`이어도 보통 그룹이다: 무장이 쓰지 않고, 그 그룹 때문에 무장을 거부하지도 않는다(검증된 제품 팩의 타입이 아니어서 서던 `pack_not_allowed`가 그 예였다). 막을 일은 선언한 그룹의 역할에 이유로 선다.
2. **가드의 무장 입구.** 무장의 보호 호출을 짓는 입구는 선언한 그룹의 `setpoint` 동작만 받는다. 사용자가 부르는 보통 그룹의 동작은 지금처럼 일반 가드 호출이다.
3. **kick 용량.** 한 연결의 kick 대상 장비(17.5절 1의 `kick_capacity`)는 연 역할이, 타입이 워치독으로 선언한 그룹을 알린 장비다. 타입을 풀지 못한 역할은 세지도 빼지도 않는다: 무장을 `protection_unconfirmed`로 거부하고 글에 그 역할과 원인을 남긴다(`<역할>: the type of the opened role is not known: <원인>`, 수정 회차 1, 검토 F2. `prepare`가 같은 경우를 거부하는 이유와 같다). 엔진이 맞춘 역할만 열리므로 정상 길에서는 생기지 않는다. 시험은 `src/fixtures/kick_lane.rs`(맞춘 역할 하나가 빠진 문맥으로 아홉 장비의 무장을 물으면 `kick_capacity`가 아니라 그 역할의 거부).
4. **무장 상태.** 워치독이 무장되었다는 것은 `armed`가 선언한 읽기의 필드가 선언한 낱말이고 출처가 그 읽기가 선언한 출처라는 것이다. 17.15절의 "`state`가 `armed`"를 이 선언이 대신한다.
   - 워치독 그룹이 `armed`를 선언하지 않았으면 무장 여부를 모른다. 안전한 쪽으로 다루지 않는다: 어떤 호출보다 먼저 `protection_unconfirmed`로 거부하고, 글에 역할·동작·타입·그룹과 무장 상태를 선언하지 않았다는 사실을 남긴다(`<역할>.<동작>: the type <id> declares no armed state of its watchdog group <그룹>`). 되읽기 불가 승인(`approve_unreadable_protection`)으로도 풀리지 않는다: 승인은 장비의 되읽기에 대한 것이고 타입이 뜻을 말하지 않는 것을 대신하지 않는다.
   - 되읽기를 쓰는 장비(`confirmed_by`와 대응 필드가 있다)에서 `armed`의 읽기가 그 동작의 `confirmed_by`가 아니거나 그 읽기에 `armed`의 필드가 없으면, 그 되읽기로 무장 상태를 확인할 수 없다. 어떤 호출보다 먼저 `protection_unconfirmed`로 거부한다(`… the armed state <읽기>.<필드> is not read by <읽기>, the reading that confirms it`).
5. **std.** 제품 std 0.6.0의 `supply`가 두 그룹에 선언을 단다(`protection`은 `hardware`, `watchdog`은 `watchdog`과 `armed = { reading = "watchdog_state", field = "state", word = "armed" }`, `hbs_catalog.md` 17.5절). 지금 판 0.7.1에도 그 선언은 그대로다(0.7.0은 쌍둥이의 줄만, 0.7.1은 매니페스트의 판과 라이선스만 바꿨다, `hbs_catalog.md` 17.6절, 17.7절). 무장이 쓰는 동작, 되읽기, 거부, kick이 이름으로 고르던 때와 같다. 동결 0.3.0의 supply는 선언이 없어 그 두 그룹이 보통 그룹이다.
6. **선언이 없는 타입의 무장**(수정 회차 1, 검토의 계약의 문제 2와 주도 세션의 판정). 타입이 선언하지 않은 것은 보호가 아니다(AGENTS 2절의 1). 엔진은 타입 팩의 제품 상태로 역할을 거부하지 않는다: 보는 것은 드라이버 팩의 상태(17.5절 1의 `pack_not_allowed`)와, 보호를 선언한 그룹의 쓰기를 하는 타입의 팩(17.5절 3)뿐이다. 그래서 보호를 선언한 그룹이 없는 타입(동결 0.3.0이나 0.5.0 바이트의 std `supply`가 표와 맞지 않아 `ProductUnverified`인 제품 자리를 포함한다)은 보호와 워치독을 쓰지 않고 소프트웨어 한계로 무장된다. 이때 벤치 호스트는 그 역할의 레일과 한계에 `software_only` 근거를 단다(`hbs_cli.md` 「벤치 호스트의 보호 선언」). 신뢰하지 않는 타입(제품 팩으로 확인되지 않은 타입)의 동작은 17.4절대로 `energize` 이상으로 다뤄진다. 무인 허가는 확인된 워치독이 없어 `permit_watchdog_missing`이다(17.5절 7). 이름으로 고르던 엔진에서 그런 무장이 `pack_not_allowed`였던 것은 이름 기반 선택이 만든 우연이었다. 시험은 `fx_d26::ordinary_groups_named_protection_and_watchdog_neither_block_arming_nor_are_written`의 팩 없는 경우다.
7. **시험.** `tests/stage_three/fx_d26.rs`: 이름이 `protection`·`watchdog`인 보통 그룹이 제품 팩에서도 팩 밖에서도 무장을 막지 않고 쓰이지 않으며 kick 용량을 채우지 않는다. 다른 이름(`guard`, `dog`)에 선언한 그룹이 std처럼 쓰이고 되읽히고 kick된다. 제품 std supply의 무장 호출 차례와 kick과 검사 글. `armed`가 없는 워치독의 거부(되읽기 승인과 함께도). 선언한 필드와 낱말의 되읽기(`disarmed`를 선언하면 `armed` 답은 확인이 아니다, 필드 `mode`). 확인 읽기가 싣지 않는 `armed`의 거부. `stage_three`의 무장 시험은 `std_registry_declared()`(선언을 단 supply)로 그대로 돈다. 돌려 본 변이: 그룹 이름으로 고르는 엔진(무장할 동작과 kick 용량)에서는 일곱 가운데 std supply의 시험 밖의 여섯이 실패했고(std의 것은 같은 결과라 통과한다), `armed`를 무시하고 `state == armed`를 보는 엔진에서는 둘(선언 없는 워치독, 선언한 필드와 낱말)이 실패했다.

### 장비 열기와 통전 기록부 (S3-ON, 판정 43·45·46)

한 장비의 역할마다 프로필 사슬을 푼 target에 드라이버 기본값을 적용한다. 유효값이 서로 다르면 시뮬레이션·연습·벤치 세션 모두 그 장비를 열기 전에 거부하며 장비, 역할, 다른 키를 보인다. 일반 쌍둥이는 역할마다 장비 하나를 연다. 4단계의 벤치 세션은 여러 끝점을 여는 장비에 잠금·신원·안전 계획 판 하나를 둔다. 같은 채널 이름도 끝점이 다르면 별도 배선이다. 통전 기록부와 복구는 그 쌍을 보존하고, 역할별 실행 기록은 해당 역할의 배선만 담는다. 장비마다 유효한 열기 target은 하나다.

엔진이 통전을 요청하기 전, 호스트는 의도와 같은 기록부 항목에 그 채널의 안전 동작, 순서, 지연, 유예와 계획 판을 쓴다. 이미 통전 중인 채널에 새 판이 적용되면 다음 통전 명령 전 그 항목도 갱신한다. 쓰기 실패는 JournalResult로 돌려주고 해당 통전을 보내지 않는다. 장비·끝점·채널, 주소·unit, 드라이버·기대 신원, 프로필과 실제로 연 target의 결합은 호스트가 보존한다.

3단계 제품 벤치의 common_counter는 false다. 원래 표본 시각과 어댑터 시계 이름은 기록하고, 창과 순서는 장벽의 표지·응답, 확인된 워터마크와 호스트 수신 순간으로 판정한다. latency_bound_ms는 저장 안전 계획의 시작 지연에만 쓴다(판정 50). 이 범위로 정할 수 없으면 판정 불가다(판정 49).

### 4단계 대화형 벤치 세션

연결은 저장한 벤치 파일과 DUT 사슬 전체의 경로·다이제스트를 대조한다. 처음에는 선택한 테스트가 없다. 엔진은 실제 DUT 역할의 안전 위치·확인 읽기를 타입에서 풀고 모든 배선을 검사한다. 연결·첫 안전 계획 저장·사람의 무장 승인·테스트 선택은 각각 다른 사건이다. 무장 거절이나 미응답은 테스트 시작을 만들지 않는다. CLI의 무인 실행과 대화형 세션은 같은 엔진 가드·장비 링크·PC 잠금과 통전 기록부를 쓴다.

제어 통로가 끊기거나 박동 기한이 지나면 테스트 선택 전에도 안전 사다리가 작동한다. 세션이 요청 없이 바뀌면 호스트는 세션 내에서 증가하는 관찰 번호와 채널별 증거를 보낸다. 장비가 안전 지령에 답해도 엔진이 타입의 읽기로 확인할 때까지 그 채널은 지령된 상태다. 확인 실패 뒤의 닫기 요청에는 남은 원인이 보인다.

### 4단계 벤치의 무인 허가

`Engine::permit_binding`은 무장된 유휴 세션에서 사람의 명시적 승인, 열린 장비별 확인, 안전 지문, 현재 유휴 기한, 미래 만료를 검사한다. 묶음 선택이 없으면 현재 열린 역할의 허용 동작과 해제 동작이 전원을 댈 수 있는지 검사한다. 호스트가 검증한 바이트와 선택 계획을 `select_verified_bench_run`으로 함께 넘긴 경우에는 그 다이제스트에 한해 선택된 동작의 워치독 의무를 검사한다. 선택에 관계없이 DUT에서 레일을 공급하는 모든 열린 역할이 포함된다. 각 역할에 묶인 장비의 선언·열기·설정 되읽기가 확인된 워치독을 요구한다. 사용 때 같은 장비의 설정 되읽기가 성공한 뒤에만 무장한다. 안전/EOF 미검증이나 보호 되읽기 예외가 필요한 장비가 있으면 무인 허가를 발급하거나 쓰지 못한다. 만료는 Unix UTC 초이며 발급 때 수명은 1초부터 86,400초까지다. 하루가 지나면 사람이 벤치의 상태를 다시 검토하도록 정한 코드 상한이다. 호스트가 여덟 채널 등의 끝 확인을 마쳐 유휴 상태로 복귀한 뒤에만 발급할 수 있다. 워치독 예외는 명시값을 따르고 결과에는 현재 벤치·DUT·신원 원문 및 선택 다이제스트가 들어간다. 쓰기는 PC 저장소의 호스트 전용 메서드를 쓴다.

### 열린 벤치의 무장 전 표시

엔진은 저장된 안전 계획의 실제 순서, 장비별 최악 안전화 시간 또는 산출 실패 이유, 유휴·일시 정지 한계와 두 장비별 예외를 조회로 제공한다. 보호 요청값은 실제 무장과 같은 선언 검사에서 얻고 되읽기 이름이 없으면 그 사실을 보인다. 조회는 장비 호출을 발행하지 않으며 사람 승인·토큰 발급은 기존 무장 검사에서만 일어난다.

## 5단계 계약 39 · 코드 명령

엔진은 활성 명령 ID, 기한, 역할 바인딩, 효과, 출력 선언을 소유한다. host.invoke는 실제 역할의 동사나 읽기에 기존 가드·무장·한계·기록 순서를 적용한다. 부모 명령 밖, 다른 역할, 선언 밖 효과, 지나간 기한의 콜백으로 장비 호출이 생기지 않는다. [손 기준과 묶음 D](hbs_wire.md#32-계약-39--코드-명령의-묶음-d)

### 시뮬레이션 세션의 `host_only` 코드 명령 (FX-ENG3, FR 판정 96의 D-8, FR-FNA-16)

설계 5장대로 `sim = "host_only"`인 코드 명령은 시뮬레이션 세션에서 돈다. 설계 16장 5.8의 S5-OD-3을 판단 D-8이 닫는다(결정 기록 [ADR 0041](../adr/0041-host-only-code-commands-in-simulation.md)).

- **엔진.** `RunTarget::Simulated`의 실행이 `host_only`를 선언한 코드 명령을 시작한다(`Effect::Command(Launch)`). 그 밖의 코드 명령은 시뮬레이션 대상에서 시작하지 않는다: 엔진 오류(`UnexpectedInput`)이고, 사전 점검이 그 계획을 먼저 `cannot-simulate`로 거부한다(`hbs_plan.md` 6.2.1절). 벤치는 전과 같다.
- **콜백.** 시뮬레이션 세션에서도 콜백은 벤치와 같은 길이다. `host.invoke`는 가드를 지나 `CheckedCall`이 되고(`cause` `line`, 단계는 명령의 줄) 호스트가 그것을 쌍둥이에 보낸다. `host.wait`는 가상 시계의 대기다. 출력은 선언과 콜백 근거를 넘지 못한다(위 표의 "측정").
- **기록.** 원천(`source`)은 시뮬레이션 세션이다(`RunTarget::source`). 코드 명령의 줄(`command_value`)과 장비 호출의 줄(`read`, `action`)은 지금 기록 형식대로 각자 남는다.
- **호스트.** 코드 명령은 호스트에서 팩이 선언한 인터프리터로 돈다(AGENTS 4절의 argv 규칙). 명령 자신이 장비나 포트를 열지 않는다는 것이 `host_only`의 선언이고 엔진은 그 선언을 믿는다. 시뮬레이션 세션의 호스트가 명령 프로세스를 띄우고 `Effect::Command`를 잇는 일은 `hbs_cli`의 몫이다: `hbs_cli.md`의 「시뮬레이션 실행의 `host_only` 코드 명령」 절(FX-SIMCMD)이 허락, 사전 점검 대상, 프로세스와 실제 시간 한도를 정한다.
- **시험.** `tests/stage_two/fx_eng3.rs`의 `a_host_only_code_command_runs_in_a_simulated_session`: 시뮬레이션 세션에서 `host_only` 명령의 콜백 하나가 가드를 지난 읽기 호출이 되고 그 답이 명령에 돌아가 출력이 판정되고 기록된다. `host_only`가 아닌 같은 명령은 시작하지 않는다.

### 계약 39의 디버그·수동·코드 명령 제어 (판정 80)

| 자리 | 실행 엔진이 확인하고 남기는 것 |
|---|---|
| 디버그 제어 | 현재 실행과 토큰, 엔진 상태가 조작을 허용해야 한다. 수동 읽기나 동사가 끝나기 전의 Continue와 Step은 그 요청만 거부하고 토큰을 보존한다. 화면의 상태 표는 이 결정을 투영한다. |
| 정지 | 첫 정지는 줄 사이와 진행 중 호출에서 같은 정리 순서를 쓴다. 보낸 호출은 그 기한까지 답을 기다리며 재전송하지 않는다. 결과가 불명이면 비상 사다리로 간다. 둘째 정지는 정리를 건너뛰고 안전으로 간다. |
| 수동 조작 | 정지 위치와 토큰 또는 유휴 세대와 기초 리비전을 확인한다. 변경은 무장과 효과 가드를 지나며 요청 기록과 해당 통전 기록을 먼저 쓴다. 응답·거부·결과 불명은 해당 수동 사건에 남는다. |
| 코드 명령 | 선택한 팩과 선언된 형식 역할을 실제 역할에 묶는다. 콜백은 선언한 효과, 능력과 인자, 장비 한계, 선행 읽기와 신원을 같은 가드에서 확인한다. 가드가 거부하면 명령 위치의 역할·동사·인자·거부 사유를 기록한다. |
| 실행 중 콜백 | 활성 부모 한 개에 콜백 한 개만 걸린다. 끝난 부모에는 장비 호출이 없고 워치독 기한과 제어 상실은 대기 중에도 효력이 있다. 신원 불일치는 원인과 거부를 기록하고 끝 안전으로 간다. |
| 측정 | 장비 콜백이 얻은 출처·원천의 값을 확인한다. 팩의 주석은 측정 근거가 되지 않고 출력은 선언과 실제 콜백 근거를 넘을 수 없다. |

#### FX-LIVE: 멈춤의 들여다보기 (FR-GAP-5, FR-UXB-1, 설계 8장 "실시간 들여다보기")

`Engine::inspection() -> Result<Option<Inspection>, EngineError>`는 디버그로 멈춘 실행이 쥔 것을 준다. 엔진이 이미 가진 상태이고, 이것을 위해 호출을 만들지 않는다(효과가 없다). 멈춤(디버그 상태가 `AtBreakpoint`, `Paused`, `AtFailure`이고 실행이 일시 정지)이 아니면 `None`이다: 진행 중인 실행의 값은 읽는 순간 낡을 수 있다. 시작 전, 끝난 뒤에도 `None`이다.

- **잡고 있는 자원**(`Inspection::held`, `Bounded<HeldEntry>`). 범위가 쥔 보유(16.10의 H1)를 오래된 것부터: `HeldWhat::Pair { role, pair, release }`(상태 쌍과 그것을 놓는 안전 동작), `HeldWhat::Release { role, release }`(쌍에 들지 않는 energize 동작의 `released_by`), `HeldWhat::Handle { handle, role, stream }`(`start … as h`). `HeldBy`는 `Test`, `File`, `Manual`이고 `step`은 그것을 잡은 줄(회차가 든 단계, 수동 조작의 보유는 `None`)이다. 보유가 잡힐 때 그 줄과 핸들의 스트림을 함께 둔다.
- **타깃 상태**(`targets`, `Bounded<TargetEntry>`). 실행이 연 역할 가운데 타입 id가 설계 3장의 `debugger@1`인 것, 연 차례로. 타입 id로만 알아본다(역할 이름이나 동작에서 읽지 않는다. 점 없는 id는 std 팩의 것뿐이다). 비면 타깃이 없다. `TargetEntry::last`는 이 실행이 그 역할의 읽기 `state`를 마지막으로 읽은 것(`TargetRead { reading, outcome, state }`: 기록의 결과 `ActionOutcome`과, `done`이고 답에 필드 `state`가 있으면 그 `ReadValue`)이고, 읽지 않았으면 `None`(모른다)이다. 세는 것은 이 실행의 기록에 든 `read` 줄뿐이다(수정 회차 1의 F1). 엔진은 `handle`이 낸 기록 줄 가운데 기록이 받는 `read`(기록이 실패한 뒤 버린 줄은 아니다)를 원인과 상관없이 적어 둔다: 실행의 줄의 읽기와, 이 실행의 멈춤에서 사람이 한 수동 읽기(`cause: manual`, 실행의 기록에 든다)가 센다. 실행의 시작(실행이 시작 전 단계를 떠나는 입력)이 그 앞에 적어 둔 것을 지운다: 벤치 세션의 유휴에서 한 수동 읽기(유휴 출력 뿌리의 기록에 든다)와 앞 실행의 읽기는 세지 않는다. 보낸 동작(`connect`, `go`)에서 상태를 짐작하지 않는다.
- **준비된 관측자**(`observers`, `Bounded<ObserverEntry>`). 무장했고 판정하지 않은 줄: 테스트의 `watch`(무장 중인 것 포함), 그다음 현재 부분의 틀마다 바깥부터 창 전에 무장한 사건 줄, 열린 창의 줄, `wait until`. `ObserverEntry { step, mode, role, reading, from }`이고 `from`은 판정 구간의 시작 `js`(`watch`는 무장한 순간, 엔진 시계)이며 창이 열리기 전의 사건 줄은 `None`이다. 일시 정지는 열린 창의 줄을 판정 불가로 닫으므로 멈춤에는 남지 않는다.
- **상한.** 세 목록은 `INSPECTION_ENTRIES_MAX`(64, [출발점], 코드 상수)개까지이고 넘친 수를 `Bounded::omitted`가 센다. 제어 통로의 같은 상한(`hbs_wire`의 `control::INSPECTION_ENTRIES_MAX`)과 같다는 것은 `hbs_cli`가 컴파일 때 단언한다(이 크레이트는 순수 계층이라 wire를 모른다). `Inspection::source`는 실행의 원천(`RunTarget::source`)이다.
- **멈춘 동안 바뀜.** 같은 멈춤 안에서도 `inspection()`은 엔진이 지금 쥔 것이다: 그 멈춤의 수동 호출이 안전 동작으로 보유를 끝내거나(16.10의 H1) 수동 보유를 잡으면, 수동 읽기가 타깃의 `state`를 읽으면 다음 부름이 그것을 준다. 디버그 토큰은 국면이 바뀔 때만 바뀌므로 그대로다. 호스트가 바뀐 것을 같은 토큰으로 다시 보낸다(`hbs_cli.md`의 FX-LIVE 절).
- **시험.** `tests/live`: 실패 멈춤의 파일 범위 쌍(줄 6)과 테스트의 핸들(줄 13), 0 ns에 무장한 사건 `watch`, 타깃 없음, 원천 시뮬레이션, 계속한 뒤 `None`. `wait until` 중의 일시 정지에 남은 그 줄(구간 0 ns부터). `debugger@1` 역할의 중단점에서 읽지 않음, 실패 멈춤에서 `done`과 낱말 `halted`. 읽기가 실패한 타깃의 결과와 상태 없음. `src/inspect.rs`의 단위 시험: 상한을 넘은 목록의 앞 64개와 센 수. 벤치 꼴(유휴 읽기를 세지 않음, 멈춤의 수동 호출과 읽기 뒤의 들여다보기, 원천 `bench`)은 `hbs_cli` `tests/bench_run/interactive/live.rs`가 실제 엔진으로 본다.

## FX-ENG1: 정지·제어 상실·끝 안전화 (FR 판정 96)

전체 검토 FR의 엔진 지적을 고친 계약 변경이다. 위 17.2, 17.3, 17.9절의 행도 함께 고쳤다.

- **정리 중 제어 상실과 일시 정지(FR-FNA-1).** 정리 중 `ControlLost`는 무장을 거두고 첫 Stop처럼 남은 정리를 잇는다. 그때 일시 정지였거나 정지가 요청되어 있었으면 정지를 푼다. 정지가 걸려 있었으면 `Pause(resumed)` 줄을 쓴다. 걸려 있던 대기와 교환은 그대로 걸려 있고 그 답이 걷기를 잇는다. 정리 전체 기한(17.8절)은 그대로다.
- **토큰을 거둔 뒤의 사전 읽기 답(FR-FNA-8).** 사전 조건 읽기나 신원 읽기의 답이 온 때 가드가 동작을 다시 보고 무장이 바뀌어 거부하면, 그 동작은 거부된 동작 줄(5.6절, 보통 `effect_refused`)이다. 엔진 오류(`ContextMismatch`)가 아니다. 그 부분의 규칙대로 정리는 다음 줄로, 본문과 준비는 멈춘다. 선언이 그 호출을 기술하지 않는 경우(`Undeclared`)만 전과 같이 엔진 오류다.
- **일시 정지 중의 줄(FR-FNA-24, 설계 8장).** 일시 정지 중에는 현재 노드의 줄(창, `wait until`)을 표본하지 않는다. `watch`만 계속 읽는다(시계가 실제인 실행. 시뮬레이션 실행의 멈춤에서는 `watch`도 새 표본을 읽지 않는다, 17.8.2절). 재개하면 그 줄은 다음 표본부터 잇는다.
- **선언된 0 기한(FR-FNA-26).** 17.2절의 행이다.
- **장비 사이에 낀 `safe_order`(FR-FNA-27, D-9).** 17.9절의 장비 교차 한계다. `validate_safe_order`와 `validate_session_order`가 같은 규칙을 쓴다.
- **끝 안전화의 끝 상태(FR-FNA-6).** 사다리의 끝 상태는 엔진이 읽은 대로다(5.7절의 표).
  - 확인 읽기가 답했지만 확인할 수 없는 값(약한 출처, 필드 없음, "모름" 낱말)이면 그 장비가 닿는 최선이다. 표대로 `commanded`나 `unknown`을 쓰고 사다리를 오르지 않는다. `commanded`면 통전 기록부를 지령됨에서 지운다(17.10절).
  - 확인 읽기가 `failed`이거나 답하지 않았으면(`done`이 아닌 읽기) 첫 회차에서 사다리를 한 번 오른다. 읽은 값은 읽기 줄에 남는다. 안전 전용 재시작 회차의 확인 읽기는 읽은 그대로 끝 상태가 된다: `failed`는 `failed`다. 알 수 없음으로 바꾸지 않는다.
  - 재시작 회차에서 한 장비의 안전 요청이 `done`으로 끝나지 않아도 같은 접속점의 다음 장비는 안전 요청과 확인 읽기를 받는다. 실패한 장비는 그 뒤 T2까지 기다려 `unknown`으로 끝난다. 앞 회차에서 끝 상태를 얻은 역할은 재시작 회차에서 다시 읽지 않는다(끝 상태 줄은 채널마다 하나다).
- **확인 읽기가 읽지 않는 해제(FR-FNA-7, 17.14절).** 안전 위치가 있는 역할이 그 위치의 동작과 다른 `released_by` 동작으로 놓는 보유를 끝 안전화에 지니거나, 실행 중에 그런 해제가 `done`으로 끝났으면(그 뒤 다시 energize하지 않았다), 그 채널의 끝 상태는 위치의 확인 읽기와 해제 몫(안전 답의 지령, 5.7절 표의 "쓸 수 없음" 행) 가운데 약한 쪽이다. `failed`는 `failed`로 남는다. 위치가 확인되어도 해제 몫은 지령됨이므로 끝 상태는 `commanded`이고 확인됨이 아니다. 뒤에 넓힘(계약 변경 P3-C2A, ADR 0075): 장비에 사는 세션의 `stopped_by` 동작 항목이 그 채널의 저장 계획에 있을 때도 같은 규칙이고, 「안전 답의 지령」은 엔진이 그 채널의 원소들을 접은 `commanded`다(아래 「P3-C2A」).
- **엔진 글(FR-FNA-28의 엔진 몫).** `safe_order_interleaved`의 `subject`와 무인 허가의 `pack_not_allowed` 자세한 것은 기록에 남는 글이다. 엔진의 다른 자세한 것처럼 영어로 쓰고, 화면 언어로 옮기는 것은 철자(`kind`)를 보이는 쪽이다. `safe_order_incomplete`의 `subject`는 `hbs_cli` 시험이 한국어 글을 박아 두어 이 꾸러미에서 바꾸지 않았다(보고의 요청).
- **사람의 정지(FR-FNA-2, FR-FNA-3, D-1).** 이 꾸러미에서 고치지 않았다(FX-STOP이 고쳤다, 아래 절). 정지의 사실을 싣는 새 기록 줄과 기록 판 올림은 `hbs_wire`의 쓰기·읽기와 판 고정 시험을 바꿔야 하고, 그 크레이트는 이 꾸러미의 범위 밖이다. 17.12절의 "가짜 제어 상실 사건을 만들지 않는다"와 17.11절의 "새 EventBody를 엔진에 정의하지 않는다"는 그 계약 변경 때 함께 바꾼다.
- **시험.** `tests/stage_three/fx_eng1.rs`(시뮬레이션과 연습 세션), `tests/stage_three/control.rs`의 safe order 두 시험, `tests/stage_three/arming.rs`의 0 기한 사례.

## FX-STOP: 사람의 정지와 기록 (FR 판정 96, D-1)

기록 판 2의 줄을 엔진이 쓴다(`hbs_record.md`의 "기록 판 2" 절).

- **정지의 줄.** `SessionControl::Stop`(실행 정지, 디버그 Stop, 콘솔의 Ctrl+C·Ctrl+Break)을 받아들이면 `stop` 줄을 쓴다. 엔진이 센 정지가 1이면 `stop`, 2이면 `second_stop`이고, 그 뒤의 정지는 아무것도 더 바꾸지 않아 줄이 없다. 위치는 받아들인 때 걷던 노드다(`control_lost`와 같은 위치). 해제 중, 테스트의 watch를 닫는 중, 걷기 밖(시작 전, 끝 안전화)에는 위치가 없다. 시각은 그때의 엔진 시계다. 제어 상실과 "안전 상태로"는 이 줄을 쓰지 않는다.
- **정지가 끊은 것.** 끊은 부분의 남은 판정 줄은 미평가(`stopped`, FX-ENG2. FX-STOP 때는 `earlier_error`)이고 범위는 `stopped_on_error`로 떠난다. 걷기 안의 사유는 오류와 다른 `Stop::Person`이다: 파일 준비를 정지가 끊으면 그 파일의 테스트를 파일 준비 실패로 쓰지 않는다.
- **돌지 않은 테스트.** 사람의 정지 뒤 걷기가 끝날 때(첫 정지의 정리 뒤, 두 번째 정지의 안전화 끝) 아직 들어가지 않은 선택 테스트마다 `not_run`(이유 `stopped`)을 한 번 쓴다: 현재 파일의 남은 테스트, 그 뒤 파일의 테스트. `duts`·`needs`로 건너뛰는 테스트는 건너뜀 그대로다. 파일 준비가 실패한 파일의 테스트는 그 파일의 파일 준비 실패 그대로다.
- **`safe_order_incomplete`의 글(FR-FNA-28의 남은 몫, FX-ENG1 요청 2).** 거부의 `subject`는 다른 엔진 글처럼 영어 기록 글이다(`role <r> of device <d> on connection <c> is not in safe_order, which names other roles of that connection`). `safe_order_interleaved`의 `subject`에서 할 일의 문장을 뺐다. 할 일은 명령줄이 콘솔 언어로 붙인다(`hbs_cli.md` FX-STOP 절).
- **시험.** `tests/stage_three/fx_stop.rs`(첫 정지, 두 번째 정지, 준비의 정지, 파일 준비의 정지를 쌍둥이 상대로), `tests/debug/`의 `a_debug_stop_at_a_breakpoint_is_the_stop_line_of_any_run`, `tests/stage_three/control.rs`의 safe order 글.

## P2-C · 실행 묶음 (계약 변경 P2-C, ADR 0058)

[ADR 0058](../adr/0058-run-suites.md)의 엔진 몫이다. 순수 핵의 일이고 시계를 읽지 않는다. 구현은 꾸러미 SUITE-N1이고 별도 검토를 받는다(엔진, 기록).

- **걷기.** 계획의 맨 바깥 노드가 묶음 범위다(`hbs_plan.md`의 「실행 묶음의 계획」). 엔진은 그 준비를 첫 항목의 파일 준비 앞에 한 번 돌리고(`enter`·`leave` `suite_setup`), 항목을 차례로 걷고, 준비에 들어갔으면 언제나 묶음 정리를 돌린다(`enter`·`leave` `suite_teardown`, 마지막 항목의 파일 정리 뒤, 끝 안전화 앞). 정리 중의 실패는 정리 실패이고 계속한다(파일 정리와 같다).
- **단계.** 묶음 범위의 `enter`·`leave`의 단계는 그 부분의 키워드 줄(`setup` 줄, `teardown` 줄)이고 경로는 `suite`, `setup`·`teardown`이다. 그 부분의 첫 노드 줄이 아니다(손 기록 `fixtures/s11/suites/nightly.run.jsonl`: 범위 파일 3행의 `setup`, 6행의 `teardown`). 돌 줄이 없는 부분은 범위가 서지 않는다. 범위 안의 줄은 제 줄의 단계를 싣는다(`suite`, `setup`, …).
- **묶음 준비의 실패.** 준비의 줄이 실패하거나 오류면(파일 준비와 같은 규칙) 묶음 정리로 간다. 선택 테스트마다 `enter`와 `leave`(흐름 `suite_setup_failed`)를 쓰고, 항목 파일의 파일 준비와 정리는 돌지 않는다. 테스트는 `오류(묶음 준비 실패)`다. 준비의 범위가 닫히기 전이나 뒤에 다른 끝(정지, 제어 상실 등)이 겹쳐도 같다: 선택 테스트마다 `suite_setup_failed`가 남고 건너뛰는 테스트는 `skipped`다(파일 준비 실패에 정지가 겹친 때와 같은 결과, 판정 J143). 그 테스트들은 그 끝의 `not_run`이 아니다.
- **중단 정책.** 판정이 정해진 테스트마다(돈 테스트, 그리고 걷기가 `enter`·`leave`만 쓴 테스트: 파일 준비 실패로 `오류(파일 준비 실패)`가 된 테스트, 건너뛴 테스트) 그 `leave` 뒤에 엔진은 그 테스트의 판정(기록의 접기와 같은 규칙: 판정 줄과 흐름의 가장 무거운 것)을 `stop_on`에 댄다(`hbs_schema::StopOn::stops`, 판정 J143). 묶음 준비가 실패한 묶음은 정책을 보지 않는다(모든 선택 테스트가 그 실패의 것이다). 맞으면:
  1. 그 `leave` 바로 뒤에 `suite_stop`(그 테스트의 단계, 판정, 지금, 시계)을 쓴다.
  2. 아직 들어가지 않은 선택 테스트마다 `not_run`(이유 `suite_stopped`)을 쓴다: 현재 파일의 남은 테스트, 그 뒤 항목의 테스트(17.12.1절의 차례). 현재 파일의 준비가 실패했어도 그 남은 테스트는 `suite_stopped`다: `suite_stop` 뒤에는 어떤 테스트도 들어가지 않는다(기록의 규칙).
  3. 현재 파일의 파일 정리(준비에 들어갔으면)와 묶음 정리를 돌린다. 뒤 항목의 파일 준비는 돌지 않는다.
  4. 끝 안전화와 꼬리는 지금과 같다. 무장은 지금 규칙대로 유지된다(정상 종료).
- 다른 끝(정지, 제어 상실, 포트 상실, 만료 등)이 먼저 오면 그 끝의 규칙이 이긴다: `not_run`의 이유는 먼저 온 끝이다(`Control::unrun`, 17.12.1절). `suite_stop` 뒤에 온 끝은 남은 정리를 그 끝의 규칙대로 다룬다.
- **보유.** 묶음 범위가 잡은 자원(상태 쌍, 핸들)은 파일 사이에 유지된다. 묶음 정리 뒤에 남은 것은 엔진이 놓고 「엔진이 해제」로 경고한다(16.10절의 H2, 범위 끝의 규칙 그대로).
- **해제의 단계.** 엔진이 묶음 범위의 보유를 놓는 줄은 모두 묶음 범위의 단계를 싣는다: 상태 쌍을 놓는 `action`(`release`)과 핸들을 멈추는 `resource`(`release`) 모두다. 정리가 있으면 정리의 범위 안에서 정리의 키워드 줄, 정리가 없으면 마지막 항목 뒤 열린 범위 밖에서 준비의 키워드 줄이다(정리 없는 파일과 같은 자리, 판정 J143). 단계 없는 엔진 해제(`resource`)는 테스트와 파일 범위의 것뿐이다. 그래서 기록의 접기는 단계로 묶음 범위의 해제를 가리고, 단계 없는 해제가 묶음 범위에 붙지 않는다(`hbs_record.md`의 「기록 판 5」).
- **해제 중의 제어 상실.** 묶음 범위의 해제 중 제어 상실은 파일 범위의 해제 중과 같다(판정 J143): `control_lost`는 그 해제의 단계(위)와 `engine_release` `file`을 싣고, 정리 중의 상실이라 남은 해제를 이어 간 뒤 끝 안전화로 간다. 정리 없는 묶음의 범위 밖 해제도 그렇다.
- **정책의 접기가 줄을 받지 못하면.** 정책은 실행이 쓴 줄을 기록의 접기로 접어 판정을 읽는다. 접기가 줄을 거부하거나, 한 입력의 답이 이미 넘긴 것보다 짧아졌거나, 떠난 테스트의 판정이 접히지 않았으면 정책은 판정을 읽을 수 없다. 그 결함을 빈 것으로 읽지 않는다. 정책이 아직 멈출 수 있는 때(걷는 중이고 먼저 온 끝이 없음)면 정책은 아무것도 정하지 않고 실행은 걷기 중에 엔진이 만난 다른 오류처럼 끝난다: 이름 없는 비상(`suite_unfolded`, 글은 결함)이라 다음 차례에 끝이 `run_error`이고 그 `run_end` 줄, 열린 범위를 떠남, 돌지 않은 테스트, 안전 순서가 지금처럼 돈다(17.12절, `begin_scoped_safety`). 입력을 엔진 오류(`EngineError`)로 거부하지 않는다: 그러면 실행이 안전 순서 없이 멈춘다(판정 J143). 먼저 온 끝이 있으면 정책이 정할 것이 없어 접기를 버리고 그 끝은 그대로 간다.
- **종료 코드.** 기록의 접기가 정한다(`hbs_record.md`의 「기록 판 5」): `suite_stopped`는 2를 주지 않는다.
- **시험(SUITE-N1).** 주입한 시계와 쌍둥이 상대로: 준비 한 번과 실패 뒤의 정리, `stop_on = ["fail"]`에서 첫 실패 뒤의 `suite_stop`과 `not_run`(종료 1), `stop_on`이 빈 묶음은 끝까지 돎, 묶음 범위의 보유를 엔진이 놓고 경고함, 같은 묶음을 두 번 돌린 시뮬레이션 기록의 본문이 같음, `fixtures/s11/suites/nightly.run.jsonl`과 바이트로 같음(가린 머리 밖). 수정 회차 1(판정 J143)이 더한 것: 묶음 준비의 실패에 겹친 정지, 파일 준비 실패로 오류가 된 테스트의 정책, 묶음 범위의 준비·테스트·정리·해제에서의 정지·두 번째 정지·"안전 상태로"·제어 상실·포트 상실, 먼저 온 끝과 정책, 묶음 범위 핸들의 해제 단계, 정책의 접기의 결함.
- **구현(SUITE-N1).**
  - 걷기(`walk.rs`): `Walk::suite`(`SuiteAt`: 처음 걸음 전, 묶음 없음, 파일들(`failed`, `stopped`), 끝)와 `FileAt`의 세 갈래 `SuiteSetup`, `SuiteTeardown`, `SuiteRelease`. 묶음 범위의 준비·정리는 파일 준비·정리와 같은 부분 규칙(`Part::FileSetup`·`FileTeardown`: 준비는 통과가 아닌 줄에서 멈추고 정리는 이어 간다)이고 보유의 주인은 `Owner::Suite`다. `enter`·`leave`와 해제의 단계는 `suite_step`(그 부분의 키워드 줄, 계획의 `SuiteScope::setup_step`·`teardown_step`, 경로 `suite`, `setup`·`teardown`)이다.
  - 첫 걸음: 계획이 묶음의 것이고 `Plan::suite_runs`이면 준비가 있을 때 `enter suite_setup`, 없으면 바로 파일들이다. 준비가 끝나면 `leave suite_setup`(멈췄으면 `stopped_on_error`)이고, 사람의 정지가 아닌 것이 멈추게 했으면 준비 실패다. 그때 걷기는 모든 파일의 선택 테스트를 `enter`·`leave`(`suite_setup_failed`, 건너뛰는 테스트는 `skipped`, `suite_setup_failed` 함수)로 쓰고 묶음 정리로 간다. 파일 준비·정리는 돌지 않는다. 준비 실패 뒤에 끝이 겹치면(정지 갈래가 먼저 걸음을 받거나 `cut_walk`가 끊으면) `unrun`이 끝의 `not_run` 대신 같은 줄을 쓴다(판정 J143의 F1).
  - 끝(`suite_end`): 마지막 파일 뒤, 정책의 중단 뒤, 사람의 첫 정지와 정리 중의 제어 상실 뒤(파일 정리처럼 묶음 정리도 돈다)에 정리가 있으면 `enter suite_teardown`, 정리와 해제, `leave suite_teardown`이다. 정리가 없으면 해제는 준비의 단계로 범위 밖에 선다(정리 없는 파일과 같은 길). 해제의 `action`과 `resource`는 그 단계를 싣고(핸들의 `resource`도: `Owner::Suite`의 해제만), 해제 중의 제어 상실은 `control_loss_step`이 그 단계를, `release_scope`가 `File`을 주어 정리 중의 상실로 이어 간다. 그다음 걷기가 끝나고 끝 안전화다. 두 번째 정지와 그 밖의 끊는 끝은 `leave_all`이 열린 묶음 범위를 떠나고(준비가 실패해 있었으면 그 테스트들은 `suite_setup_failed`) 정리를 건너뛴다(지금 규칙). 포트 상실의 흐름은 묶음 정리와 해제 안이면 `stopped_on_error`다(`in_cleanup`).
  - 정책(`suite_policy`): `stop_on`이 빈 묶음은 보지 않는다. 테스트가 돌고 떠나면(`TestStepped::Left`), 그리고 걷기가 파일 준비 실패나 건너뜀으로 테스트의 `enter`·`leave`를 쓰면 그 판정을 정책에 댄다(판정 J143의 F2). 판정은 기록의 접기 그대로다: `Run`이 실행이 쓴 줄을 차례로 `hbs_record::TestFold`(테스트 하나씩의 접기)에 넣고, 그 테스트의 `leave`가 접힌 뒤의 판정을 읽는다(`Run::suite_verdict`; 한 입력의 답 가운데 걷기가 이미 넘긴 효과의 수는 `Run::suite_fed`이고, 입력의 답이 끝나면 나머지 줄을 넘긴다, `fold_answer`). 맞으면 `suite_stop`(그 테스트의 단계, 판정 낱말, 지금, 시계)과 `unrun(…, suite_stopped)`을 쓰고 현재 파일의 남은 테스트를 건너 파일 정리, 묶음 정리로 간다. `unrun`은 묶음 중단에서만 준비가 실패한 현재 파일의 남은 테스트도 센다. 끝이 먼저 왔으면(`Control::unrun`: 받아들인 모든 끝이 거기 있다. 정지 수는 그 안에 든다) 정책은 보지 않고 접기를 버린다. 묶음 준비가 실패했거나 이미 멈춘 묶음도 그렇다.
  - 접기의 결함(판정 J143의 F6): `fold_answer`는 답이 이미 넘긴 효과의 수보다 짧으면 결함을 돌려주고(빈 것으로 읽지 않는다), 접기가 거부한 줄에서 멈춘다. 결함은 접기를 버리고, 걷는 중이고 먼저 온 끝이 없으면 `Run::suite_fault`가 이름 없는 비상(`suite_unfolded`)을 세운다. `advance`의 다음 차례가 그것을 `begin_scoped_safety`로 받아 끝이 `run_error`이고 안전 순서가 돈다. `Run::handle`은 결함으로 오류를 돌려주지 않는다.
  - `NotRunReason::cut_line`은 `Option`이 되었다: 묶음 중단은 줄을 끊지 않는다(`None`). 걷기는 `cut_reason`으로 끝의 이유를 받는다.
  - 시험: `tests/stage_three/suites.rs`(`the_suites_setup_runs_once_and_its_teardown_after_a_failure`, `a_failed_suite_setup_fails_every_test_and_the_teardown_runs`, `a_stop_word_stops_the_suite_after_the_first_failed_test`, `the_engine_releases_what_the_suites_scope_holds_at_its_end`, `the_same_suite_run_twice_writes_the_same_record`; 수정 회차 1: `a_stop_over_a_failed_suite_setup_keeps_every_test_the_failures`, `a_stop_word_reads_a_test_its_failed_file_setup_made_an_error`, `a_persons_stop_in_a_test_still_runs_the_suites_teardown`, `a_stop_in_the_suites_setup_leaves_every_test_unrun`, `a_control_loss_in_the_suites_setup_fails_every_test`, `an_end_in_the_suites_teardown_leaves_it_and_unruns_nothing`, `an_end_in_the_suites_release_leaves_its_teardown`, `an_end_that_came_first_wins_over_the_stop_words`, `a_lost_control_or_port_in_the_suites_teardown_is_a_cleanups`, `a_control_loss_while_the_suites_scope_is_released_finishes_the_release`, `the_suites_handle_released_at_its_end_carries_the_suites_step`), `src/run.rs`의 `suite_fold_tests`(줄어든 답과 거부된 줄의 결함, 걷는 중의 결함은 `run_error`의 비상, 먼저 온 끝 뒤에는 비상 없음). 손 기록 `nightly.run.jsonl`과의 바이트 대조는 실제 `hbs.exe engine`과 시뮬레이터로 `hbs_cli`의 `tests/suites`가 한다(머리는 호스트가 쓴다).

## P2-C · 계산 코드 명령 (계약 변경 P2-C, ADR 0059)

[ADR 0059](../adr/0059-calc-code-commands.md)의 엔진 몫이다(계약 39의 코드 명령 길에 더한다). 꾸러미 CALC-N1이 구현했고 별도 검토를 받는다(프로토콜, 기록, 정직성 렌즈).

- **계산 명령.** 출력이 `computed`인 명령(`hbs_catalog.md`의 「넓힌 코드 명령」)은 역할과 효과가 없다. 엔진은 그 호출에 장비 호출을 만들지 않는다. 그 호출 안에 온 콜백 입력(`Callback`, 기다림, 주석)은 거부하고(호스트가 `computed_command`로 답한다, `hbs_wire.md`의 「P2-C」) 그 호출은 그대로 기다린다. 콜백이 가드에 닿지 않고 가상 시계를 옮기지 않는다.
- **출력의 대조.** 받은 출력은 선언의 이름, 타입, 따르는 차원(그 호출에서 그 인자가 받은 값의 차원, `like_unit` 인자가 받은 단위), 출처 `computed`와 같아야 한다. 다르면 그 호출은 알아듣지 못한 결과이고 그 줄은 이유가 보이는 오류다(지금의 출력 대조와 같은 길). 계산 출력의 시각은 엔진이 결과를 안 순간이다.
- **근원.** 엔진은 인자마다 받은 값의 출처를 안다: 읽기와 코드 명령의 출력은 출처가 있고, 리터럴·`$dut.` 값·계획이 적은 값을 도는 반복 변수는 없다(이름을 도는 반복 변수는 그 이름의 출처를 지닌다, P3-AGG). 계산 값은 근원의 목록을 지닌다(`hbs_record.md`의 「근원의 목록」): 계산 값을 받은 인자는 그 값의 근원들로 풀어 적는다. 엔진은 그 목록을 그 값의 `command_value`(`from`), 그 값을 묶은 `let`(`computed_from`), 그 값으로 판정한 줄(`computed_from`)에 적는다. `let y = $x`는 `x`의 출처와 근원을 옮긴다.
- **약한 근원.** 근원에 약한 출처(`Origin::is_weak`: `unknown`, `commanded_unconfirmed`)가 있는 계산 값의 조건은 참도 거짓도 아니다: 그 판정 줄은 판정 불가(`weak_origin`)이고 값이 없다(지금의 약한 근거 규칙, 설계 6.7절). 계산 값 자신의 `is_weak`는 그 근원에서 정한다.
- **「모름」 낱말의 근원(L5, 판정 J132 4).** 인자가 받은 값이 그 필드가 선언한 「모름」 낱말(16.5절의 L5)이면 그 근원 원소는 「모름」이다(`ComputedInput::not_known`, 기록의 `"weak":"not_known"`, `hbs_record.md`의 「「모름」 낱말의 근원」). 계산 값을 받은 인자는 그 값의 원소에서 옮긴다(같은 출처로 합친 원소는 하나라도 「모름」이면 「모름」). 그런 원소가 하나라도 있는 계산 값의 조건은 판정 불가(약한 근거)다: 같은 값에 직접 건 조건과 같고, 그 줄은 값 없이 출처 `computed`와 근원을 적는다. 그 값을 지닌 이름을 연산자로 쓰면 그 줄의 출처는 그 원소의 출처다(`weak_ground`).
- **실패.** 결과가 `failed`면 그 줄은 지금의 코드 명령 실패와 같은 길의 오류이고(그 판정 줄은 오류, `let`은 그 이름에 값이 없다), 원인의 글에 받은 `detail`(까닭 낱말)이 실린다. 값을 0이나 빈 글로 채우지 않는다. 기록 철자(CALC-N1이 정함): 그 줄의 `node_error`(단계 `command`, 계약 39의 실패 줄 그대로)의 `cause`는 `{"kind":"<outcome>","text":"<detail>"}`이다: `kind`는 결과의 철자(`failed`, `rejected`), `text`는 받은 `detail` 그대로(`division_by_zero`). 결과 줄은 `(command: failed · division_by_zero)`다. `detail` 없는 실패는 지금처럼 `{"kind":"command-outcome","text":"<outcome>"}`이다(판 4의 바이트 그대로). 호스트가 그 값을 짓는다(`hbs_cli.md`의 「P2-C · 계산 코드 명령」).
- **구현(CALC-N1).** `command::Active::computed`가 계산 명령의 근원 목록을 지닌다(`hbs_catalog::is_computed`의 정의만). 근원은 `value::inputs_of`가 그 줄의 계획 값(`PlanValue::Slot`의 채워진 이름)에서 짓는다: 출처 있는 이름은 그 출처, 계산 값을 지닌 이름은 그 근원들(인자 안에서 `Origin::ALL`의 차례, 겹침 없이, 이름의 `Filled::not_known`과 원소의 `not_known`을 합쳐). 원소가 약한지는 `value::weak_input`(약한 출처, 또는 「모름」)이 정하고 `Filled::weak`, `judge::computed`, `weak_ground`가 그것을 쓴다(수정 회차 1, 리뷰 F1). 콜백은 `Active::computed`가 있으면 가드 전에 `Answer::RefusedComputed`로 거부되고 기다림은 그대로다. 호스트는 그 답을 계약 낱말 `computed_command`로 쓴다(호스트는 보통 그 전에 스스로 같은 답을 한다. 수정 회차 1, 리뷰 F6: 앞 판은 `Answer::Rejected({kind: rejected, …})`라 팩이 `rejected`를 받았다). 출력과 인자의 대조는 `command::place_in_call`(따르는 타입을 그 호출의 차원으로)과 `unit_in_call`(`like_unit`의 단위), 출처는 `Origin::at_most`(계산은 같음)로 본다. 판정은 `judge::computed`다: 근원에 약한 출처가 있으면 판정 불가(약한 근거), 값 없음, 출처 `computed`와 근원. 그 밖은 값, 출처 `computed`, 근원, 표본 1, 창·증거·시계 없음. 연산자의 약한 이름(X3)은 그 이름의 출처로 판정 불가다(지금 규칙). 그 이름이 계산 값이면 그 출처는 첫 약한 근원의 출처이고 그 줄에 근원은 없다(`weak_ground`: 출처 `computed`는 근원 없이 서지 않는다, 기록 판 5의 규칙 4). `let`의 계산 값은 `Filled::inputs`가 지니고 이름 복사가 옮긴다.
- **시험(CALC-N1).** 주입한 시계로: 출력이 선언과 다르면 오류, 콜백 거부 뒤에도 호출이 이어짐(그리고 장비 호출 0, 답은 `Answer::RefusedComputed`), 측정 근원의 계산 판정 통과, 지령(미확인) 근원의 판정 불가, 계산의 계산(근원이 풀림), 이름 복사, 실패의 `node_error`, 열거 인자에 「모름」 낱말을 준 계산의 판정 불가와 근원의 `not_known`(`a_not_known_word_makes_the_computed_condition_inconclusive`, 손으로 쓴 타입 `lab.door@1`). 근원의 차례·겹침·「모름」 합침은 `src/value.rs`의 단위 시험(`the_inputs_follow_the_arguments_and_the_spelling_table_each_origin_once`)이 본다. 실제 `hbs-cmd-calc.exe`와 끝까지 도는 시험은 CALC-N2(`fixtures/s11/calc/calc.run.jsonl`)다. 시험: `tests/stage_two/calc.rs`.

## SLOT-C · 슬롯의 시간, 순서 기대, 끝 읽기 (계약 변경 SLOT-C, ADR 0067)

[ADR 0067](../adr/0067-slot-time-and-ordered-expectations.md)의 엔진 몫이다(설계 6.5·6.7절, 7장 「시간, 정직하게」). 모두 순수 핵의 일이고 시계를 읽지 않는다: 시각은 지금처럼 입력이 준다. 가드는 그대로이고(모든 호출이 지금 길로 간다) 호스트에 가는 대기는 지금처럼 `Effect::WaitUntil { at }` 하나다. 구현은 꾸러미 SLOT-N2이고 별도 검토를 받는다(엔진, 기록).

### 표면

SLOT-C가 골격으로 두고 SLOT-N2가 채운 것(`hbs_engine::slot`, 순수 규칙 셋). SLOT-N2는 골격의 오류 `SlotError`를 없앴다: 세 함수는 실패하지 않으므로 값을 그대로 답한다.

```rust
pub struct PreviousSlot { pub nominal_end: Nanos, pub overran: bool, pub paused: bool, pub end_read: Option<Nanos> }
pub struct SlotStart { pub anchor: SlotAnchor, pub start: Nanos }                  // SlotAnchor: hbs_record::version6
pub struct SlotFacts { pub start: Nanos, pub length: u64, pub arrived: Nanos,
    pub lines_done: Option<Nanos>, pub next_ready: Option<Nanos>, pub paused: bool }
pub struct SlotOverrun { pub by: u64, pub cause: OverrunCause }                   // OverrunCause: hbs_record::version6
pub struct KeyedEvent { pub evidence: TimeInterval, pub weak: bool }
pub enum Placement { Event(usize), Missing, Unplaced(InconclusiveReason) }
pub fn slot_start(previous: Option<&PreviousSlot>, ready: Nanos) -> SlotStart;
pub fn slot_overrun(facts: &SlotFacts) -> Option<SlotOverrun>;
pub fn place_ordered(lines: usize, window: (Nanos, Nanos), events: &[KeyedEvent], observed: bool)
    -> Vec<Placement>;
```

### 걷기

1. **들어감.** `slot`이 있는 step에 들어가면(`enter`의 `at`이 도착이다) 슬롯 아래 사건 줄의 관측자를 준비한다(구독과 장벽: 창과 같은 기제, `subscribe`·`mark` 줄). 레벨 줄은 S에 첫 표본을 읽는다(창의 폴링 그대로).
2. **기준점.** `slot_start`가 정한다.

   | 앞 형제(`PreviousSlot`) | 기준점 | S |
   |---|---|---|
   | 없음(사슬의 처음, 계획의 `PlannedAnchor::Start`) | `start` | 준비가 끝난 순간 |
   | 시간을 지켰고 끝 읽기·일시 정지가 없음 | `grid` | 앞 슬롯의 명목 끝 |
   | 넘김 | `after_overrun` | 준비가 끝난 순간 |
   | 일시 정지(넘기지 않음) | `after_pause` | 준비가 끝난 순간 |
   | 끝 읽기(넘김·일시 정지 없음) | `after_end_read` | 마지막 끝 읽기의 응답 순간 |

   넘김이 일시 정지보다, 일시 정지가 끝 읽기보다 먼저다. 격자의 다음 슬롯의 준비는 앞 슬롯의 줄이 끝난 뒤, 유지에 들기 전에 한다(그 `subscribe`·`mark` 줄은 앞 step의 범위 안, 유지 앞에 서고 `step`은 다음 슬롯의 줄이다). 그래서 격자의 S는 다음 step에 도착하기 전일 수 있다.
3. **줄.** step의 줄은 지금처럼 차례로 돈다. 슬롯 아래 판정 줄은 [S, E]에서 판정한다(17절의 창의 판정 그대로: 증거 구간이 통째로 안, 실패와 「없었다」의 통과는 창 전체를 관측했을 때만).
4. **유지.** 줄이 다 끝나고 다음 슬롯을 준비하면 `WaitUntil { at: E }`다. 깬 순간이 `held_to`다(늦음은 `held_to − E`). 판정 줄이 일찍 결정되어도 E까지 간다.
5. **끝 읽기.** 깬 뒤(넘긴 슬롯이면 줄이 끝난 뒤 곧) 슬롯 아래의 끝 읽기를 줄 차례로 하나씩 읽는다(지금의 창 밖 `expect`와 같은 한 번의 읽기). 판정 줄은 `mode` `expect_at_end`, `window`가 [S, E], `evidence`가 [요청, 응답], `read_late`가 요청 − E다. 약한 근거는 지금처럼 판정 불가다.
6. **끝.** 슬롯의 판정 줄을 슬롯 아래의 줄 차례(순서 기대는 그 줄들의 차례)로 쓰고, 그다음 `slot` 줄, 그다음 step의 `leave`다. 슬롯의 판정 줄은 결정된 순간이 아니라 슬롯의 끝에 쓴다: 넘김의 표지를 그 줄에 실을 수 있고(기록은 덧붙이기만 한다), 슬롯 안의 실패가 그 step을 끊지 않기 때문이다(아래 「실패 뒤」). 판정 줄의 시각 멤버(`evidence`, `through`)는 결정의 근거 그대로다.

### 넘김(경고)

`slot_overrun`이 E에 아는 사실로 정한다.

| 차례 | 조건 | `cause` | `by` | `overrun.step` |
|---|---|---|---|---|
| 1 | 도착이 E보다 늦다 | `arrival` | 줄이 끝난 순간 − E | 없음 |
| 2 | 슬롯 안에 일시 정지가 있었고 슬롯이 E 뒤에 끝났다 | `paused` | 끝난 순간 − E. 끝난 순간은 줄, 다음 슬롯의 준비, 유지가 풀린 순간 가운데 늦은 것이다(회차 3, 판정 J192) | 없음 |
| 3 | E에 줄이 끝나지 않았다 | `lines` | 줄이 끝난 순간 − E | E에 돌던 줄 |
| 4 | E에 다음 슬롯의 준비가 끝나지 않았다 | `prepare` | 준비가 끝난 순간 − E | 다음 슬롯의 `slot` 줄 |

- 넘긴 슬롯은 유지가 없고(`held_to` 없음) 끝난 순간은 줄과 준비가 모두 끝난 순간이다. 그 슬롯의 판정 줄마다 표지 `slot_overrun`이 붙는다(`stimulus_unconfirmed` 뒤). 판정은 증거의 규칙대로이고 넘김이 바꾸지 않는다: 판정 불가로 돌리지 않고, 실패나 통과로 바꾸지 않으며, 종료 코드도 그대로다(소유자 답 Q-1).
- 깨우는 지터(유지가 E보다 늦게 풀림)는 넘김이 아니다. 문턱은 없다. 일시 정지가 든 슬롯은 다르다: 유지 중에 멈추고 E 뒤에 풀렸으면 넘김 `paused`이고 `by`는 풀린 순간 − E다(ADR 0067 결정 4, 판정 J192).
- 시뮬레이션의 가상 시계는 늦게 깨우지 않는다. 줄의 가상 시간(대기, 창, 모델의 지연)이 E를 넘기면 넘김이다.

### 순서 기대(자리 대기, 가정 A2)

- `place_ordered`: 판정 구간 안 그 열쇠의 사건을 스트림 차례로 i1, i2, …라 하면 k번째 줄은 ik다. 사건이 k개가 안 되고 창 전체를 관측했으면 `Missing`(실패, 값 없음), 관측하지 못했으면 지금의 판정 불가(`observation_gap`)다. 줄 수보다 많은 사건은 보지 않는다(A3).
- 시작 가장자리에 걸친 사건(증거 구간이 S를 품음)이나 관측 공백이 있으면 그 자리부터 아직 결정 안 된 줄은 모두 `Unplaced`(`edge_straddle`, `observation_gap`)다. 관측 공백(차례 번호의 빈자리, 알아듣지 못한 항목, 잡아 둔 항목의 상한 넘김)의 「그 자리」는 공백 앞까지 받은 그 열쇠의 사건 수 다음 자리다: 공백 앞의 사건이 채운 자리는 그대로 판정한다(`stream.rs`의 `keyed_before_break`, 회차 3). 출처가 약한 사건은 그 줄을 판정 불가(`weak_origin`)로 두고 자리는 쓴다.
- 판정 줄은 `ordinal` k(1부터)와 댄 사건의 증거 구간, 값을 싣는다. 머리 줄도 `ordinal` 1이다.
- 순서 기대 밖의 줄(같은 열쇠의 맨 `expect`, `never`)은 자리와 상관없이 모든 사건을 본다. 같은 스트림에 장벽을 겹쳐 치지 않는다: 한 열쇠의 관측자는 한 구독을 나눈다.
- 시각을 찍지 않는 어댑터의 사건(보고 시각이 증거가 아닌 벤치, 16.4절의 예외)은 증거 구간이 [장벽의 끝, 받은 순간]이다. 격자 슬롯에서는 다음 슬롯의 장벽이 앞 슬롯의 줄이 끝날 때 서므로 장벽의 끝이 S보다 이르다: S 앞에 받은 사건은 구간 밖이라 세지 않고, S 뒤에 받은 사건은 모두 S를 품어 가장자리에 걸친다(`edge_straddle`, 그 사건을 댄 자리부터 판정 불가). 거짓 통과는 없다. `within` 창의 순서 기대도 같은 규칙이다(창은 결정되면 끝난다, 6.5절). (회차 3, 판정 J192: 앞 판의 글 「장벽과 S 사이에 온 사건이 S를 품는다」를 구현과 같게 고쳤다.)
- **이름 붙은 한계(시각을 찍지 않는 사건과 격자, 판정 J192).** 위 규칙 때문에 시각을 찍지 않는 어댑터에서는 사슬의 둘째 이후 슬롯(격자)의 사건 기대가 판정 불가(`edge_straddle`)가 되기 쉽다. 사슬의 첫 슬롯은 장벽이 S에 서므로 그렇지 않다. CSV 변환은 기대를 격자 슬롯으로 내므로 그런 벤치에서 특히 그렇다. 판정은 정직하다(통과로 바꾸지 않는다).

### 실패 뒤, 일시 정지, 끝

- **실패 뒤(설계 6.7절).** 슬롯 아래 판정 줄의 실패는 그 step의 줄을 끊지 않는다. 슬롯의 끝에 멈춤이 일어난다: `on fail stop`이면 step의 흐름은 `stopped_on_fail`이고 테스트의 남은 step은 미평가(`earlier_failure`), `continue`면 step의 흐름은 `stopped_on_fail`이고 다음 step을 돈다(지금의 `Stop::StepFailure`와 같은 흐름). step 맨 위의 줄(창 밖 `expect`, `within`의 판정)이 실패하면 지금처럼 거기서 끊긴다: 슬롯은 유지 없이 끝나고(`held_to`도 `overrun`도 없는 `slot` 줄) 결정 안 된 슬롯 줄은 미평가(`earlier_failure`)다. 판정 불가와 경고는 멈추게 하지 않는다(`stop_of`). 오류는 언제나 정리로 간다(A8).
- **슬롯 줄의 오류(회차 3, 판정 J192의 7).** 슬롯의 끝까지 미루는 것은 판정의 실패뿐이다. 슬롯 아래 줄의 **오류**(가드가 거부한 읽기, 장비가 실패한 읽기, 묶이지 않은 값의 오류처럼 `Stop::Error`가 되는 것)는 그 자리에서 슬롯을 끊고 지금의 오류 길(정리)로 간다: 다음 걷기 걸음이 그 오류를 보고 멈추며, step의 남은 동작 줄은 나가지 않는다. 기록은 끊긴 슬롯의 규칙(아래 「끝」)을 따른다: 결정된 슬롯 줄(그 오류 줄 포함)은 그 판정으로, 결정 안 된 줄은 미평가(`earlier_error`), `slot` 줄은 유지 없이(E가 지났으면 넘김), step은 `stopped_on_error`로 떠난다. 슬롯이 열리자마자 오류인 줄이면 step의 첫 줄도 시작하지 않는다. 끝 읽기의 오류도 같다: 남은 끝 읽기를 묻지 않는다.
- **슬롯 끝의 멈춤과 `slot` 줄(회차 3, 판정 J192).** 슬롯 줄의 실패로 슬롯 끝에서 멈출 때, 판정 줄은 슬롯 끝에 쓰고 `slot` 줄은 그 step의 `leave` 바로 앞에 쓴다. 디버거의 「실패에서 일시 정지」가 그 사이에 선다(`pause` 줄, 멈춘 동안의 읽기와 스트림 줄): 사람이 이어 가거나 멈추면 `slot` 줄, `leave` 차례다. 그래서 접기 규칙 1(`slot` 줄은 그 범위의 `leave` 바로 앞)이 그대로 선다.
- **일시 정지(설계 8장).** 슬롯이 열린 동안의 일시 정지는 창과 같다: `pause_windows`가 슬롯의 결정 안 된 판정 줄에도 판정 불가(`paused_in_window`)를 준다. 지금 그 함수는 걷기 틀의 `Work::Windows`만 돈다: 슬롯의 관측자도 그 길에 든다. 다음 슬롯의 기준점은 `after_pause`(넘겼으면 `after_overrun`)다. 회차 3(판정 J192): 슬롯 사이(앞 슬롯의 `leave` 뒤, 다음 슬롯의 `enter` 앞, 예를 들어 다음 step 줄의 중단점)나 다음 슬롯이 관측자를 준비하는 동안의 일시 정지도 다음 슬롯을 `after_pause`로 만든다: S는 일시 정지 뒤 걷기가 그 슬롯에 닿아 준비가 끝난 순간이다. 미리 준비된 사건 줄은 그대로 쓴다: 장벽부터 끊기지 않고 관측했으므로 새 구간 [S, E]를 판정할 수 있고, 일시 정지 동안 잡아 둔 항목이 상한을 넘으면 관측 공백이다. 유지 중의 일시 정지가 E 뒤에 풀리면 넘김 `paused`다(위 「넘김」).
- **끝(정지, 안전 상태로, 제어 상실 등).** 슬롯이 열린 채 실행이 끊기면 결정된 판정 줄을 그 판정으로, 결정 안 된 줄을 지금의 끊긴 줄의 규칙(그 끝의 이유)으로 쓰고 `slot` 줄(유지 없음, E가 지났으면 넘김)을 쓴 뒤 지금처럼 범위를 떠난다.
- **사람의 줄.** 슬롯 step에는 오지 않는다(계획의 `ask-in-slot`, `operator-in-slot`).

### 구현 (꾸러미 SLOT-N2)

- **자리.** 규칙 셋은 `src/slot.rs`다. 걷기의 몫은 `src/walk/slots.rs`다: 슬롯의 상태(`SlotRun`)는 그 step의 걷기 틀에 있고 단계는 `Opening`(관측자 준비) → `Lines`(step의 줄) → `Ending`(다음 슬롯의 준비, 유지, 끝 읽기) → `Over`다. 순서 기대는 사건 줄 하나다(`src/stream.rs`의 `EventKind::Ordered`): 줄마다의 자리는 그 줄이 결정될 때 `place_ordered`가 정한다. 맞춤(`src/fit.rs`)은 슬롯 아래 줄의 역할 사용을 다른 줄처럼 센다.
- **준비가 끝난 순간.** 기준점 표의 「준비가 끝난 순간」은 슬롯 아래 사건 줄의 `subscribe`·`mark` 응답이 다 온 순간이고, 사건 줄이 없으면 `enter`의 순간이다. 레벨 줄의 첫 표본은 S에 읽는다. step의 첫 줄은 그 첫 표본보다 먼저 시작한다(`endread.hbt`의 기대 줄의 차례).
- **슬롯 줄의 판정과 오류.** 슬롯 아래 줄이 결정한 판정은 슬롯의 끝까지 잡아 둔다(`SlotRun`). 오류는 잡아 두지 않는다(회차 3): 걷기의 걸음마다 `slots::erred`가 열린 슬롯의 오류 줄을 찾아 멈춤(`Stop::Error`)을 정하고, 슬롯이 열리자마자 오류면 `slots::top_erred`가 step의 첫 줄을 막는다.
- **멈춤의 자리.** 줄이 끝나 슬롯이 유지하거나 끝 읽기를 하거나 끝에서 멈추는 동안 사람의 정지와 제어 상실이 적는 자리(`stop`, `control_lost`의 `step`)는 그 `slot` 줄이다(`slots::standing`, 회차 3. 앞 판은 자리를 적지 않아 끊긴 슬롯 줄을 접기가 거부했다).
- **유지 뒤에 풀린 값(회차 3, 판정 J192 F2).** 격자의 다음 슬롯의 사건 줄은 앞 슬롯의 줄이 끝날 때 준비한다. 그때 값이 비어 있던 줄(앞 슬롯의 `let`이 유지 중에 채우는 이름을 읽는 줄)은 다음 슬롯에 들어갈 때 그때의 값으로 다시 만들고 그때 무장한다(`begin`). 그 `let`이 끝내 값을 얻지 못했으면 그 줄은 미평가(`earlier_failure`)다. 값이 그때 알려진 다른 준비된 줄은 그대로 쓴다(`SlotRun::ready`).
- **잡아 둔 사건.** 장벽이 서기 전 슬롯의 사건 줄이 받은 항목은 최대 `MAX_HELD_ITEMS`(4096)까지 잡아 두고 줄이 열릴 때 다시 본다. 넘으면 그 줄의 관측은 끊긴 것이다(판정 불가 `observation_gap`).
- **끊긴 슬롯과 사슬.** step 맨 위의 실패, 정지, 실행의 끝으로 끊긴 슬롯은 사슬을 끊는다: 같은 목록의 다음 슬롯은 `start`다.
- **끝 읽기의 원천.** 끝 읽기는 레벨 읽기만 받는다(계획의 `at-end-needs-level`). 맞춤은 사건 읽기의 끝 읽기와, 슬롯 아래 `always`·`for D` 사건 줄을 창과 같이 거부한다(`misplaced_in_slot`). `$name`이나 `call`을 읽는 슬롯 줄도 창과 같이 거부한다(`unsampled_in_slot`).
- **격자의 준비.** 다음 슬롯의 `subscribe`·`mark` 줄의 `step`은 다음 슬롯에서 스트림이 필요한 첫 줄이다.
- **계획기 몫.** `hbs_plan`은 단계 거부 `not-in-this-stage`를 없앴고(`hbs_plan.md`의 「SLOT-C」), `StepSlot`에 `slot` 줄 자체의 자리 `step: StepRef`를 더했다(기록의 `slot` 줄과 넘김의 `overrun.step`이 그 자리를 쓴다). 엔진 맞춤의 단계 거부(`NOT_IN_THIS_STAGE`)도 없앴다.
- **손 기준의 고침(회차 2, 판정 J189).** `cases.timeline`의 일곱 사례(`overrun`, `ordered_in_order`, `ordered_swapped`, `ordered_one`, `ordered_between`, `ordered_more`, `end_read`)는 `on fail` 줄이 없는(그래서 `on fail stop`인) 테스트에서 슬롯 줄이 실패하는데도 그 step을 `ran_to_end`로 떠나고 다음 step을 돈다고 적었다. 위 「실패 뒤」와 ADR 0067 결정 7대로 고쳤다(계약 fixture의 고침, 주도 세션이 허락): 한 step뿐인 `ordered_*` 다섯은 step을 `stopped_on_fail`로 떠난다. `overrun.hbt`와 `endread.hbt`에는 `on fail continue`를 넣어, 실패한 슬롯 뒤의 슬롯이 그 기준점(`after_overrun`, `after_end_read`)을 계속 보이게 했다(그 두 파일의 줄 번호가 하나씩 내려갔다). 까닭은 그 파일 머리 주석에도 있다. 시험은 열두 사례를 손 줄과 그대로 견준다.

### 손 기준과 시험

| 파일 | 판 | 무엇 |
|---|---|---|
| `fixtures/s13/slot/engine/cases.timeline` | `hbs-slot-timeline 1` | 주입한 시계의 사례 열둘과 그 기대 줄: 격자(깨움마다 1 µs 늦음), 넘김(응답이 E 뒤, 다음 슬롯 `after_overrun`), 순서 기대의 다섯 경우(`01,02`, `02,01`, `01`, `01,99,02`, `01,02,03`)와 같은 열쇠의 `never`, 시작 가장자리, 끝 읽기(E 앞에서만 참인 레벨, 같은 줄의 창 기대는 통과, 다음 슬롯 `after_end_read`), 실패 뒤(`on fail stop`, `continue`), step 맨 위의 실패 |
| `fixtures/s13/slot/engine/*.hbt` | 판 없음(`hbt 1`) | 사례의 테스트 파일 |

- 시험(SLOT-N2). `src/slot.rs`의 단위 시험 셋(기준점 표, 넘김의 차례, k번째 사건). `tests/slots`: `every_case_of_the_hand_timeline`(사례 열둘을 주입한 시계로 돌려 기대 줄과 그대로 견주고, 쓴 기록을 판 6으로 접어 같은 판정과 표지, 넘김 경고가 나오는지 봄), `an_overrun_alone_leaves_a_pass_and_exit_code_zero`(사례 `overrun`의 변형: 넘김만 있는 통과는 종료 0, 판정 J164), `a_slot_after_an_end_read_starts_at_the_reply`(사례 `end_read`의 변형: 끝 읽기가 통과하면 step은 `ran_to_end`), `the_grid_prepares_the_next_slot_before_the_hold`, `an_ordered_expectation_of_a_window_is_judged_in_place`, `a_pause_in_a_slot_leaves_its_lines_paused_and_the_next_slot_after_the_pause`. `tests/fitting`의 `a_plan_with_a_slot_fits`. 회차 3(판정 J192)의 `tests/slots/round3.rs`: 실패에서 일시 정지한 기록이 접힘, 슬롯 줄의 오류가 슬롯을 곧 끊음, 유지 중에 채운 값으로 다음 슬롯을 판정함과 끝내 비면 미평가, 유지 중 일시 정지가 E 뒤에 풀리면 `paused`, 슬롯 사이의 일시 정지 뒤 `after_pause`, 늦은 준비(`prepare`), 늦은 도착(`arrival`), 유지 중 사람의 정지와 E 뒤의 포트 상실로 끊긴 슬롯, 잡아 둔 항목의 상한 넘김, 스트림 공백이 순서 기대와 `never`에 주는 판정, 넘긴 슬롯의 끝 읽기(`read_late`와 표지), setup 안(그룹의 step)의 슬롯 실패가 준비 실패가 됨, 파일 setup 안 슬롯의 넘김이 파일의 경고가 됨. 실제 `hbs.exe`와 시뮬레이터로 끝까지 도는 시험은 `hbs_cli`의 `tests/slot_run`이다.

## P3-C2 · 세션의 가드와 안전, 핸들 읽기, 집계의 판정 (계약 변경 P3-C2, ADR 0061 결정 2·4·6·8)

[ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md)의 엔진 몫이다(설계 7장). 선언은 [hbs_catalog.md](hbs_catalog.md)의 「P3-C1」, 계획의 노드와 결합은 [hbs_plan.md](hbs_plan.md)의 「P3-C1」, 전송은 [hbs_wire.md](hbs_wire.md)의 「P3-C2」(묶음 E), 기록은 [hbs_record.md](hbs_record.md)의 「기록 판 7」이다. 모두 순수 핵의 일이고 시계를 읽지 않는다. 구현은 꾸러미 P3-N2이고 별도 검토를 받는다(안전, 엔진).

### 표면

P3-C2가 둔 것(`hbs_engine::resources`):

```rust
pub struct SessionSerial(pub u64);                    // + Copy, Hash, Ord. as_text: "r<n>" (진짜)
pub const SAFE_PLAN_ENTRIES_MAX: usize = 128;         // 한 장치의 저장 안전 계획의 항목 상한(수정 회차 1)
pub enum Cover { Judge, SamplesLost }                 // + Copy
pub fn aggregate_cover(basis: &hbs_record::version7::Basis, window_ns: u64) -> Cover;   // P3-AGG
```

**P3-N2가 더하는 것.** 세션의 호출도 가드가 만든 `CheckedCall`이다: `CallKind`에 갈래 넷(`SessionStart`, `SessionUpdate`, `SessionRead`, `SessionStop`)과 그 호출이 지니는 세션 일련·세션 이름. 호스트의 입구는 지금처럼 `CheckedCall` 하나다(AGENTS 3절: 장비 링크는 가드가 만든 `CheckedCall`만 받는다). 답과 사건의 입력(`CallReply`의 세션 답과 근거, 세션 사건 `Input`), 저장 안전 계획 항목의 세션 갈래(`SafePlanLine`), 걷기의 세션 노드(`hbs_plan`의 `PlanNodeKind::StartSession`, `Update`, `ObservedSource::Handle`, P3-N1), 기록 판 7의 줄. 꼴은 P3-N2가 이 절의 규칙 안에서 정하고 보고한다.

### 가드 (6절, 16.11절을 넓힌다)

- **시작과 갱신.** 세션의 선언된 효과 등급(`Session::effect`)을 가진 동작과 같은 점검을 지난다(16.11절의 1~7: 효과 등급과 대상, 그룹, 묶음, 인자의 선언된 값과 실제 한계, 영역과 신원은 그 등급이 `destructive`일 때). 갱신의 등급은 그 세션의 시작과 같다. 넘는 호출은 거부이고 깎지 않는다. 거부는 결과 `refused`의 `resource` 줄이다(`error`, `refusal`, `detail`은 동작 줄의 규칙, 기록 판 7). 거부된 시작은 세션 일련도 호출 일련도 받지 않고 핸들을 잡지 않는다(H3: 그 뒤의 `update`, `stop`, `attach`는 `not_started`).
- **무장(17.4절).** 제품이 정의하지 않은 세션(타입의 팩 자리가 제품이 아닌 것, `PackPlace`)은 무장 검사와 지문에서 등급을 `energize`와 그 세션의 등급 가운데 높은 것으로 친다(ADR 0061 결정 6). 무장 대화상자는 그 세션을 「가드가 모델하지 않는 것」으로 적는다: 가드는 시작과 갱신의 인자만 보고, 세션이 그 뒤에 내보내는 하나하나는 보지 않는다(P3-C4의 화면).
- **정지.** 정지는 안전 쪽이다: 놓는 동작(H2의 해제)처럼 효과 등급의 거부 없이 지난다. 그룹은 시작 때 본 것이다.
- **읽기.** `h.<필드>`의 `device.session_read`는 등급 `observe`의 읽기다(16.11절의 「읽기 호출」).

### 시작의 차례: 안전 계획이 먼저 (ADR 0061 결정 6)

1. 가드가 시작을 통과시키면 세션 일련(`SessionSerial`)과 호출 일련을 준다. 세션 일련은 엔진의 세션 하나(시뮬레이션 실행과 명령줄 벤치 실행은 그 실행, 엔진 제어의 벤치 세션은 `bench.connect`부터 그 끝까지의 모든 실행과 수동 조작)에서 1부터 이어 세고 다시 쓰지 않는다(수정 회차 1, 판정 J206의 F1). 그래서 한 어댑터 연결의 수명 안에서 한 이름은 한 세션만 가리키고, 앞 실행이 `unknown`으로 남긴 세션과 새 세션이 기록에서 갈린다.
2. 그 채널의 첫 `energize` 이상 호출이면 지금처럼 통전 기록부의 의도를 먼저 쓴다(17.10절).
3. 그 장치의 안전 계획을 새 판으로 짓고 저장한다(`StoreSafePlan`): 그 세션의 세션 항목(`session_id` = 세션 일련의 글, `target` = 세션 이름)을 더하고, 세션이 `resides = "device"`이면 그 타입의 `stopped_by` 동작 항목도 더한다(이미 있으면 하나).
4. 저장이 `done`으로 답한 뒤에만 `device.session_start`를 보낸다. 저장이 `done`이 아니면 시작을 보내지 않는다: `resource` 줄 `start`의 결과 `not_sent`와 원인이고, 그 뒤는 17.10절의 「무장 후 새 판 미저장은 해당 호출을 보내지 않고 안전화」 그대로다(시뮬레이션은 지금의 계획 저장 실패와 같다).
5. 시작의 결과에 따라 핸들과 세션 항목을 아래 표대로 한다(수정 회차 1, 판정 J206의 F4). 답의 결과는 `hbs_cli.md`의 「P3-C2」의 「세션 메서드의 답」 표가 정한다.

| 시작의 결과 | 엔진이 아는 상태 | 핸들 | 세션 항목 |
|---|---|---|---|
| `refused`(가드) | 없음 | 시작하지 않음(H3) | 없음(일련도 저장도 없다) |
| `not_sent`, 저장 전(안전 계획의 상한, 아래) | 없음 | 시작하지 않음 | 없음(저장하지 않았다) |
| `not_sent`, 저장이 `done`이 아님 | 없음 | 시작하지 않음 | 17.10절의 안전화(새 판을 저장하지 못한 채다) |
| `not_sent`, 저장 뒤(자리를 만들지 못함, `artifact_space`, 어댑터의 오류 `not_sent`) | 없음 | 시작하지 않음 | 빼고 새 판을 저장한다 |
| `adapter_rejected` | 없음 | 시작하지 않음 | 빼고 새 판을 저장한다 |
| `device_rejected`, `failed`, 답의 상태 `failed` | `failed` | 시작하지 않음 | 빼고 새 판을 저장한다 |
| `device_rejected`, `failed`, 답의 상태 `unknown` | `unknown` | 잡음(범위 끝에 놓기를 시도한다) | 남는다 |
| `done`, `running` | `running` | 잡음 | 남는다 |
| `done`, `finished` | `finished` | 잡음(범위 끝에 놓는다) | 빼고 새 판을 저장한다 |
| `unknown`(기한, 답 잃음, 알아듣지 못함, 어댑터의 오류 `outcome_unknown`·`io`) | `unknown` | 잡음 | 남는다: 세션이 돌 수 있다 |

- **일반 규칙.** 세션 항목은 엔진이 그 세션을 `running`이나 `unknown`으로 아는 동안 남고, 그 밖이 되면 뺀다. 핸들은 시작의 결과가 `done`이나 `unknown`(또는 장비가 답했지만 상태가 `unknown`)이면 잡힌다.
- **안전 계획의 상한(결정 11).** 새 판이 그 장치의 안전 계획 상한(`hbs_engine::resources::SAFE_PLAN_ENTRIES_MAX`, 128, 어댑터의 상한과 같다)을 넘으면 엔진은 그 판을 저장하지 않고 그 시작을 보내지 않는다: 결과 `not_sent`, `detail.kind` `safe_plan_full`. 실행 전체를 안전화하지 않는다: 그 세션 없이도 안전 계획은 온전하다(지금의 판이 그대로 저장되어 있다). 실패하는 것은 그 시작 하나이고 문맥대로 이어진다.
- **걸려 있는 시작과 안전화(결정 10).** 시작의 요청을 보낸 뒤 답 전에 안전화나 EOF가 오면, 저장된 계획에 그 세션 항목이 이미 있다. 어댑터는 시작을 받은 순간 그 id를 표에 넣으므로(`hbs_adapter.md`의 「P3-C2」) 진행 중인 시작이 끝난 뒤 그 항목으로 멈춘다. 엔진은 그 시작의 답을 기다리지 않고 지금의 안전 순서를 탄다.

### 저장 안전 계획의 꼴 (17.9절을 넓힌다)

- **한 장치의 계획.** 세션 항목(엔진이 `running`이나 `unknown`으로 아는 세션마다, 새것부터), 그다음 `stopped_by` 동작 항목(그 동작으로 멈출, 장비에 사는 세션이 `running`이나 `unknown`인 동안), 그다음 지금의 채널 항목이다. `delay_ms`와 `grace_ms`는 그 장치의 것 그대로다(한 장치의 항목은 시작 지연 하나를 쓰고 항목 차례로 실행한다). 그래서 `device.safe`와 stdin EOF는 세션을 먼저 멈추고 채널의 안전 위치로 간다.
- **빼는 때.** 세션의 정지가 `done`으로 답했고 그 상태가 `stopped`, `finished`, `failed`이면, 또는 세션 사건이 `finished`나 `failed`를 알렸으면 그 항목을 뺀 새 판을 저장한다(보유가 바뀔 때 판을 올리는 지금 규칙). `unknown`인 세션의 항목은 남는다.
- **판의 차례.** 같은 접속점에 저장과 일반 호출을 겹치지 않는 지금 규칙(17.10절) 그대로다. 세션의 시작은 그 판의 저장 답 뒤에만 나간다.

### 해제와 모든 종료 경로 (16.10절의 H1·H2, 17.12절을 넓힌다)

- **보유.** 세션 핸들은 그것을 잡은 범위의 보유다(H1). 범위의 끝에 엔진은 그 범위가 쥔 것을 지금처럼 새것부터 놓는다: 세션은 `device.session_stop`(`release` = `engine`, 단계 없는 `resource` 줄), 그리고 「엔진이 해제」 경고다. 스스로 끝난 세션도 놓는다(그 정지의 답은 `finished`와 그 아티팩트다). `done`으로 끝나지 않은 놓기는 정리 실패다(H2 그대로).
- **종료 경로.**

| 계기 | 세션에 일어나는 것 |
|---|---|
| 정상 종료, 첫 Stop | 정리, 그다음 범위의 해제가 세션을 멈춘다 |
| 「안전 상태로」, 두 번째 Stop, 제어 EOF, 심장박동 만료, 유휴·정지 한계 | 안전 순서: `device.safe`가 저장 계획대로 세션 항목을 먼저 멈춘다. 답의 `sessions`가 그 뒤의 상태다(기록의 `safe` 줄) |
| 엔진 충돌, 호스트 프로세스의 끝 | 어댑터가 stdin EOF로 저장 계획을 실행한다: 세션 항목이 먼저다(`hbs_adapter.md`의 「P3-C2」) |
| 어댑터 멈춤·죽음, 연결 상실 | 그 연결의 `running`인 세션은 모두 `unknown`이다(`resource` 줄 `ended`, 결과 `unknown`, `detail.kind` `port_lost`). `resides = "adapter"`인 세션은 어댑터와 함께 끝났지만 엔진은 그것을 보지 못했으므로 `stopped`로 적지 않는다. 사다리가 탄다(17.9절): 안전 전용 재시작에 저장 계획이 다시 가고 `device.safe`가 `stopped_by` 동작을 보낸다 |
| 장치를 다시 잡음(USB) | 그 장치의 세션은 `unknown`(`detail.kind` `adapter_restarted`) |
| 세션 사건의 빈 번호(뒤에 고침, `hbs_link.md`의 「P3-C2A」: 한 세션의 사건은 하나이고 `seq`가 1이 아닌 사건이 이 줄이다) | 그 세션은 `unknown`(`detail.kind` `event_gap`) |

- **`unknown`은 남는다.** 엔진은 `unknown`인 세션을 `stopped`나 `finished`로 바꾸지 않는다. 바꾸는 것은 그 세션에 대한 어댑터의 다음 답(정지, 안전의 `sessions`)뿐이다.
- **세션의 끝(수정 회차 1, 판정 J206의 F2).** 세션은 채널이 아니므로 `end_state` 줄을 만들지 않는다. 대신 접기가 기록의 세션 줄과 `safe` 줄의 `sessions`에서 실행의 「세션 끝」 행을 짓는다(`hbs_record.md`의 「기록 판 7」의 「세션 끝」): 실행이 보고 `done`으로 받은 정지로 끝나지 않은 세션마다 그 이름과 끝 상태(`commanded`, `failed`, `unknown`)이고, 채널의 끝 상태처럼 종료 코드에 든다. `confirmed`는 없다: 엔진에는 세션이 멈춘 것을 스스로 확인할 읽기가 없고 어댑터의 `stopped`는 어댑터의 말이다(HB-17). 그래서 엔진이 쓰는 줄은 그대로다: `safe` 줄의 `sessions`(받은 `reason`까지), 그리고 연결이 끝난 세션의 `ended` 줄이다.
- **일시 정지(설계 8장).** 벤치에서는 세션이 계속 돈다. 시뮬레이션에서는 가상 시계가 서므로 쌍둥이의 세션도 선다. 멈춤의 들여다보기에 세션을 싣는 것(`held`의 `session`)은 P3-C4다.

### 핸들 읽기 (ADR 0061 결정 4)

- **`h.state`.** 엔진이 아는 값이고 읽기를 보내지 않는다: 마지막 답의 `state`, 세션 사건, 위 표의 `unknown`. 값의 출처는 `acknowledged`(어댑터가 답이나 사건으로 알렸다), 근거 구간은 엔진이 그것을 안 순간 [안 순간, 안 순간](엔진 시계)이다. `unknown`은 상태 필드의 「모름」 낱말이라(`state_field()`의 `not_known`) 그 조건은 참도 거짓도 아니다: 약한 표본의 지금 규칙(5.3.1절, L5)이다. 엔진은 상태를 알게 된 순간마다 그 핸들을 읽는 관측자(창, `wait until`, `watch`)를 그 값으로 평가한다: 폴링하지 않는다. `h.state`는 멈춘 뒤에도 마지막 앎을 읽는다.
- **`h.<필드>`.** 세션의 `poll_period`로 `device.session_read`를 낸다(레벨 읽기의 폴링 규칙 그대로). 기록은 `handle`이 든 `read` 줄이다.

### 집계의 판정 (ADR 0061 결정 8)

- **규칙.** 집계 읽기의 답마다 `aggregate_cover(basis, W)`다. W는 그 읽기의 `over` 인자의 값(ns)이다. `lost` > 0이거나 `to − from` < W이면 `SamplesLost`, 아니면 `Judge`다. 구간의 길이만 견준다: 그 시각은 어댑터 시계이고 엔진의 시간 논리와 잇지 않는다. `basis`가 없거나 구간이 뒤집힌 답은 호스트가 알아듣지 못함으로 넘기므로(결과 `unknown`) 엔진에 그 근거가 오지 않는다.
- **표본.** `SamplesLost`인 표본은 약한 표본과 같은 규칙으로 다룬다(5.3.1절): 참도 거짓도 아니고, 그 줄이 그 표본으로 끝나면 판정 불가이며 이유는 `samples_lost`(「표본 잃음」)다. 창 밖 `expect`는 그 한 번의 읽기가 `SamplesLost`이면 판정 불가다.
- **기록.** 집계 읽기의 `read` 줄은 답의 근거를 `basis`로 싣고, 그 줄을 판정한 `verdict` 줄은 판정을 정한 표본의 근거를 싣는다(기록 판 7).
- **구현(꾸러미 P3-AGG).** 호스트는 집계 읽기의 답을 `CallReply::Aggregate { values, basis }`로, 그 밖의 `done` 답을 `Done`으로 준다. 엔진은 답마다 그 호출의 `over` 인자(호출에 없으면 선언한 기본값)로 `aggregate_cover`를 본다. 집계에 근거 없는 `Done`이 오거나 집계가 아닌 읽기에 근거가 오면(호스트의 결함) 그 표본도 `SamplesLost`다.
  - 판정 불가(표본 잃음)의 줄은 그 값과 근거를 보인다(`fixtures/s15/record7/v7.lines`). `wait until`의 시간 초과는 5.3.1절 그대로 실패다.
  - 그런 표본의 값을 받은 이름(`let`, 그 복사, `for each`의 변수)과 그 이름을 인자로 준 계산(ADR 0059)의 조건도 판정 불가(표본 잃음)다. 이름을 판정한 줄에는 근거가 없다(읽기가 없다).
  - **빠진 필드.** 집계의 답에 그 줄의 필드가 없으면(항목 없는 `min`·`max`) 그 표본도 참도 거짓도 아니고 이유는 `no_sample`(「표본 없음」)이다(근거가 덮지 못했으면 `samples_lost`가 먼저다). 값과 출처를 채우지 않고, 같은 답의 다른 필드는 그대로 판정한다. 창 밖의 `let`은 모드 `let`의 판정 불가 줄을 쓰고 그 이름은 값이 없다(X3의 미평가(앞의 실패)).
  - 약한 표본처럼 가드에서도 증거가 아니다: `requires_fresh`의 읽기는 `origin_lowered`, 신원 읽기는 `origin_weak`, 안전 확인 읽기는 확인이 아니고, 코드 명령의 콜백이 읽은 값은 그 명령의 측정 출력을 받치지 않는다(`command::Answer::Invoked`의 `lost`가 그것을 호스트에 알리고, 호스트는 그 값을 출력의 증거로 지니지 않는다). 무장의 보호 되읽기는 집계를 받지 않는다(`protection_unconfirmed`).

### 단계 거부

P3-N1의 결합이 세션, 갱신, 핸들 읽기, 집계 읽기, 비밀, 표 인자의 줄에 `not-in-this-stage`를 내는 동안 엔진의 맞춤도 그런 노드를 받지 않는다(`ContextMismatch`의 지금 갈래). 꾸러미 P3-SES가 세션의 시뮬레이션 몫을 없앴다(비밀, 민감한 읽기, 표 인자, 아티팩트를 남기는 세션은 아직이다). 집계 읽기의 몫은 꾸러미 P3-AGG가 없앴다. 무장하는 실행(벤치, 연습)은 세션을 쓰는 계획을 받지 않는다(`UnexpectedInput`).

### 구현 (꾸러미 P3-SES, 시뮬레이션)

- **꼴.** `CallKind::SessionStart`·`SessionUpdate`·`SessionRead`·`SessionStop`(세션 일련을 지닌다), `CallReply::Session { outcome: SessionOutcome, state }`, `Input::SessionEvent { session, state, fault, at }`(`Stream`처럼 어느 효과의 답도 아니다), `Input::SafeResult`의 `sessions`, `SafePlanLine::session_id`. 본문은 `src/live.rs`, 줄의 걷기는 `walk.rs`다.
- **계획의 새 판.** 끝난 세션을 뺀 판은 걷기의 다음 줄 앞에 저장한다(`refresh_session_plans`). 저장하지 못하면 지금의 계획 저장 실패와 같다.
- **`h.state`의 표본.** 창·`wait until`·`watch`·슬롯의 줄은 열릴 때, 상태를 알게 된 순간, 끝에서 평가한다(`for D`는 D마다도). 표본 사이의 거리는 공백이 아니다: 상태는 잃지 않는 답과 사건으로 온다. 근거 구간은 평가한 순간이고, 창 밖의 줄은 상태를 안 순간이다.
- **시작하지 않은 핸들.** `h.state`와 `h.<필드>`는 오류다(`read` 줄은 `not_sent`, `not_started`). `update`는 `not_started`이고 오류, `stop`과 `attach`는 H3 그대로다.
- **들여다보기.** 잡은 세션은 `HeldWhat::Handle`이고 `stream` 자리가 세션의 이름이다(P3-C4까지).
- **시험.** `tests/resources/sessions.rs`, 실제 실행은 `hbs_cli`의 `tests/p3_ses`.

### 손 기준과 시험

| 파일 | 판 | 무엇 |
|---|---|---|
| `fixtures/s15/aggregate/basis.cases` | `hbs-basis 1` | 답 하나마다 근거와 그 결과: 판정 셋(덮음, 창보다 긴 구간, 표본 없이 덮음), `samples_lost` 넷(잃음 하나, 짧은 구간, 세계가 늦게 시작함, 잃음과 짧음), 알아듣지 못함 둘(뒤집힌 구간, 근거 없음) |
| `fixtures/s15/bundle_e/session.transcript`, `bench.transcript` | `hbs-transcript 1 bundle E …` | 계획의 저장이 시작보다 먼저인 차례, 세션 항목이 먼저인 계획, 안전의 `sessions`(`hbs_wire.md`의 「P3-C2」) |

- 이 꾸러미(P3-C2)의 시험(`tests/resources`): `a_session_s_name_is_its_serial`, `the_record_s_session_words_are_the_registry_s`(기록의 `SessionWord`와 레지스트리의 `SessionState`가 같은 낱말, 같은 차례), `the_hand_cases_keep_the_rule`(`basis.cases`가 위 규칙대로이고 세 결과에 사례가 있다).
- 꾸러미 P3-AGG의 시험(같은 폴더): `every_hand_case_is_judged_by_its_basis`, `a_sample_that_lost_items_is_neither_true_nor_false_in_any_line`, `a_name_of_a_sample_that_lost_items_judges_nothing`. 시뮬레이션 실행은 `hbs_cli`의 `tests/p3_agg`(`fixtures/s15/aggregate/project`)다.
- P3-N2의 시험(주입 시계): 시작 전에 안전 계획의 저장이 답하고 그 뒤에만 시작이 나감(저장 실패면 시작 없음), 한 장치의 계획에서 세션 항목이 먼저이고 장비에 사는 세션이면 `stopped_by` 항목이 있음, 정지·끝남 뒤 항목이 빠진 새 판, 범위 끝의 해제가 새것부터이고 「엔진이 해제」, 위 표의 모든 종료 경로에서 세션이 멈추거나 `unknown`으로 남음, 잃은 세션은 `unknown`이고 `stopped`로 적지 않음, `h.state`가 사건으로 깨고 폴링하지 않음, `basis.cases`의 사례마다 `aggregate_cover`의 답, 근거를 잃은 집계의 판정 불가 `samples_lost`, 제품이 정의하지 않은 세션의 무장 등급. `hbs_sim`의 시험은 `hbs_sim.md`의 「P3-C1」이다(쌍둥이가 시간선의 호출마다 그 답과 사건을 냄).

## UXR-C4 · 멈춤의 이름과 멈춘 까닭 (계약 변경 UXR-C4, ADR 0072의 결정 2)

「FX-LIVE: 멈춤의 들여다보기」의 `Inspection`을 넓힌다. 설계 8장의 "멈춘 자리의 이름"과 "멈춘 까닭"의 엔진 몫이다. 전송의 꼴은 `hbs_wire.md`의 「UXR-C4」다.

- **상태.** 구현됨(꾸러미 UXR-W3J, 아래 「꾸러미 UXR-W3J」). 3단계 엔진 꾸러미 P3-N2보다 먼저 병합되었다. 아래 「확인한 것과 확인하지 못한 것」의 답도 그 절에 있다.
- **원칙.** 엔진이 이미 쥔 상태만 준다. 이것을 위해 호출을 만들지 않고(효과가 없다), 식을 계산하지 않고, 값을 다시 읽지 않는다. 멈춤이 아니면 지금처럼 `None`이다.

### 표면 (구현 꾸러미가 넣는다)

```rust
// Inspection에 더한다 (FX-LIVE의 셋 뒤)
pub bindings: Bounded<BindingEntry>,          // 멈춘 자리의 이름. 상한과 넘친 수는 다른 목록과 같다
pub stopped_by: Option<StoppedBy>,            // 실패에서 멈춘 멈춤(AtFailure)에만
pub struct BindingEntry { pub name: Name, pub kind: BindingKind, pub step: StepRef, pub state: BindingState }
pub enum BindingKind { Let, Loop }                                                        // + Copy
pub enum BindingState { Value { value: Value, origin: Option<Origin>, not_known: bool, inputs: Option<Vec<ComputedInput>> },
    Empty, Missing(MissingWhy), Sensitive }
pub enum MissingWhy { Failed, Errored }                                                   // + Copy
pub struct StoppedBy { pub cause: StopCause, pub step: Option<StepRef>, pub verdicts: Bounded<VerdictEvent> }
pub enum StopCause { Failure, Error }                                                     // + Copy
```

타입의 이름과 모양은 구현 꾸러미가 계약 변경 없이 다듬을 수 있다. 아래의 뜻이 계약이다.

### 이름 (`bindings`)

- **무엇을 싣는가.** 계획의 슬롯(`hbs_plan::PlanSlot`) 가운데 종류가 `let` 이름이거나 반복 변수인 것이다. 핸들은 싣지 않는다(`held`의 `Handle`이 있다).
- **범위.** 멈춘 자리의 파일 범위와 테스트에서 이름 붙은 것이다: 그 슬롯을 이름 붙인 줄(`PlanSlot::step`)이 멈춘 자리의 테스트 안이거나, 그 파일의 파일 준비·정리 안이다. 멈춘 자리가 파일 준비나 정리이면 파일 범위의 것만이다. 다른 테스트와 다른 파일의 슬롯은 싣지 않는다. 그 테스트가 부른 그룹 안에서 이름 붙은 슬롯은 그 테스트의 것이다. 차례는 계획의 슬롯 차례(`Plan::slots`)다.
- **`step`.** 그 이름을 붙인 줄이다(계획의 꼴). 같은 이름의 슬롯이 둘이면(다른 step, 다른 호출) 줄이 그 둘을 가른다. 엔진은 "지금 자리에서 보이는 이름"을 언어의 범위 규칙으로 좁히지 않는다: 그 테스트에서 이름 붙은 것을 모두 주고, 닿지 않은 것은 닿지 않았다고 준다.
- **상태.** 그 슬롯이 지금 쥔 것 그대로다(16.8절의 X3, 17.12.1절의 「`let`의 원천」).

  | 상태 | 언제 | 지니는 것 |
  |---|---|---|
  | `Value` | 슬롯이 채워져 있다 | 값(단위와 함께), `let`이면 그 값의 출처, 반복 변수면 출처 없음(이름을 도는 변수의 출처도 이 꼴에는 싣지 않는다: 전송의 `loop`에 그 자리가 없다), 필드가 "모름"으로 선언한 낱말이면 `not_known`, 계산 값이면 그 입력의 출처(`inputs`, 「P2-C · 계산 코드 명령」) |
  | `Empty` | 이 실행이 그 이름의 줄에 아직 닿지 않았다 | 없음 |
  | `Missing(Failed)` | 그 `let`이 판정으로 값 없이 끝났다(실패나 판정 불가) | 없음 |
  | `Missing(Errored)` | 그 `let`이 `done`으로 끝나지 않았거나, 멈춤이 돌지 않게 했다 | 없음 |
  | `Sensitive` | 그 `let`이 민감한 읽기를 읽는다(`PlanSlot::sensitive`, ADR 0062) | 없음. 채워져 있어도 값을 주지 않는다 |

- **없는 값.** 값이 없는 상태를 0, 빈 낱말, 기본값으로 채우지 않는다(`on fail continue`에서도 엔진은 값을 대신 넣지 않는다, X3).
- **시각.** 슬롯은 값의 증거 구간과 시계를 쥐지 않는다. 그것은 엔진이 쓴 그 `let` 줄(기록)에 있다. 그래서 이름의 값에는 시각이 없다.
- **원천.** `Inspection::source`(실행의 원천) 하나다. `let`이 값을 어디서 얻었는지(읽기, 코드 명령의 출력, 다른 이름)는 기록의 그 `let` 줄의 것이고 이 목록에 없다.
- **멈춘 동안.** 같은 멈춤 안에서 이름의 상태는 바뀌지 않는다: 멈춤의 수동 호출은 슬롯을 채우거나 비우지 않는다.

### 멈춘 까닭 (`stopped_by`)

- 디버그 상태가 `AtFailure`인 멈춤에만 `Some`이다. 중단점과 사람의 일시 정지에는 `None`이다.
- `cause`: 그 부분을 멈추게 한 것이 실패 판정이면 `Failure`(`on fail stop`의 멈춤과 `on fail continue`의 step 멈춤), 오류면 `Error`(5.5절의 표: `done`으로 끝나지 않은 동작이나 읽기, 가드의 거부, 오류 판정, 준비의 통과 아닌 판정)다.
- `step`: 멈추게 한 줄이다(실행의 꼴). 엔진이 그 줄을 알 때만 `Some`이다.
- `verdicts`: 그 멈춤을 낸 판정 줄들이고 엔진이 기록에 쓴 차례, 쓴 값 그대로다(같은 순간의 읽기가 판정 여럿을 낼 수 있다, 5.5절). 판정 줄이 아닌 것이 멈추게 했으면 비어 있다. 상한은 `INSPECTION_ENTRIES_MAX`다.
- 엔진은 그 줄에 쓴 것만 준다. 견준 경계나 풀린 `$dut` 값을 다시 계산해 더하지 않는다.

### 확인한 것과 확인하지 못한 것 (꾸러미 UXR-C4)

- **확인.** 엔진이 슬롯마다 비어 있음, 채워짐(값과 `let`의 출처, 모름 낱말의 표시, 계산 입력), 값을 내지 못함(판정 / 오류)을 쥔다는 것은 16.8절의 X3, 16.9절의 S1, 17.12.1절의 글과, 코드(`value.rs`의 슬롯 상태, `hbs_plan`의 `PlanSlot`의 이름·종류·이름 붙인 줄·`sensitive`)에서 읽었다.
- **코드에서만 읽은 것.** 실패에서 멈추는 것은 사람의 정지가 없고 그 부분이 실패나 오류로 멈출 때다. `watch` 위반과 답 없는 사람의 줄은 실패에서 멈추지 않는다. 둘 다 코드(`walk.rs`의 `stop_now`)에서 읽었고 이 문서의 앞 절에서는 그 글을 찾지 못했다. 그래서 `StopCause`에는 그 둘의 갈래가 없다. 코드가 다르면 구현 꾸러미가 보고한다.
- **확인 못 함.** 멈춘 동안 엔진이 멈추게 한 판정 줄의 값·출처·증거 구간을 쥐고 있는지. 코드에서 본 것은 멈춘 종류와 그때 판정하던 줄의 (단계 참조, 모드)의 목록뿐이다. 쥐고 있지 않으면 구현 꾸러미가 그 줄을 쓸 때의 값을 멈춤이 풀릴 때까지 지니게 넓히거나, `verdicts`의 그 멤버가 비어 화면이 `알 수 없음`을 보인다. 어느 쪽인지 구현 꾸러미가 보고한다.
- **확인 못 함.** 반복의 다음 회차가 시작할 때 앞 회차에서 채운 `let` 슬롯이 남는지 비는지. 이 계약은 엔진이 쥔 상태를 그대로 주라고만 정한다.
- **확인 못 함.** 멈추게 한 줄(`step`)을 엔진이 늘 아는지. 준비의 실패는 그 줄을 지닌다(`walk.rs`의 `setup_failure`). 본문의 것은 보지 못했다.

### 시험 (구현 꾸러미)

- 손 계획으로: 중단점에서 채운 `let`과 그 출처, 닿지 않은 `let`의 `Empty`, 반복 변수의 값과 출처 없음, 값을 내지 못한 `let`의 두 까닭, 민감한 `let`의 `Sensitive`(값이 어디에도 없음), 다른 테스트의 슬롯이 없음, 상한을 넘은 목록의 수.
- 실패에서 멈춘 멈춤의 `cause`와 판정 줄(기록에 쓴 줄과 같은 값), 오류의 멈춤, 중단점과 일시 정지의 `None`, 계속한 뒤의 `None`.
- 이 꾸러미는 fixture를 두지 않는다. 손 기준은 `hbs_wire.md`의 「UXR-C4」의 표를 구현 꾸러미가 쓴다.

## 꾸러미 UXR-W3J · 멈춤의 이름과 멈춘 까닭 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 J)

위 「UXR-C4」를 구현했다.

- **표면.** `Inspection::bindings: Bounded<BindingEntry>`, `Inspection::stopped_by: Option<StoppedBy>`, `BindingEntry { name, kind, step, state }`, `BindingKind { Let, Loop }`, `BindingState { Value { value, origin, not_known, inputs }, Empty, Missing(MissingWhy), Sensitive }`, `MissingWhy { Failed, Errored }`, `StoppedBy { cause, step, verdicts: Bounded<VerdictEvent> }`, `StopCause { Failure, Error }`. 이름과 모양은 계약의 글 그대로다(판정 줄의 사본은 `hbs_record::VerdictEvent` 그 자체다).
- **이름(`inspect.rs`, `walk.rs`의 `Walk::names`).** 멈춘 자리가 테스트 안이면 그 테스트의 준비·본문·정리와 그 파일의 파일 준비·정리의 줄이 이름 붙인 슬롯(`let`과 `for each` 변수, 부른 그룹 안 포함), 파일 준비·정리이면 파일 범위의 것만, 실행 묶음의 준비·정리이면 묶음의 것만이다. 계획의 슬롯 차례이고 핸들은 없다. 상태는 슬롯 그대로다: 채워짐 → `Value`, 비어 있음 → `Empty`, 값을 내지 못함 → `Missing(Failed | Errored)`. `PlanSlot::sensitive`인 슬롯은 채워져 있어도 `Sensitive`다(`binding_state`).
- **멈춘 까닭(`walk.rs`의 `stop_now`, `debug.rs`의 `FailureStop`, `inspect.rs`의 `VerdictLedger`).** 걷기는 부분을 멈추게 한 판정 줄의 단계를 `Section::stop_lines`에 적는다(`note_stop`, 창 줄의 표본, 바깥 판정 줄, 이름 없는 노드의 오류 줄, 슬롯 끝의 판정). 판정 줄이 아닌 것(동작·읽기가 `done`으로 끝나지 않음, 이름에 값이 없어 노드가 돌지 못함)은 그 노드의 줄을 `Section::stop_at`에 적는다. 실패에서 멈출 때 디버거가 까닭(`Failure`: `on fail stop`과 `on fail continue`의 step 멈춤, `Error`: 그 밖, 준비의 멈춤 전부), 줄(`stop_at`, 없으면 첫 판정 줄), 판정 줄의 단계 목록을 쥐고, 위치가 바뀌면(`Debugger::change`) 버린다. 판정 줄의 값은 엔진이 기록에 쓴 줄 그대로다: `Engine`이 그 실행의 통과 아닌 판정 줄 가운데 최근 `VERDICT_LEDGER_MAX`(256, `INSPECTION_ENTRIES_MAX`의 4배) 줄을 쥐고, 들여다보기가 멈추게 한 단계마다 가장 최근 줄을 기록의 차례로 옮긴다. 실행의 시작이 앞의 줄을 잊는다.
- **확인한 것(「확인 못 함」의 답).**
  - 멈춘 엔진은 판정 줄의 값·출처·증거 구간을 쥐고 있지 않았다(멈춘 종류와 판정하던 줄의 단계·모드뿐). 그래서 위 판정 줄의 장부를 더했다. 실패에서 멈춘 관찰의 판정 줄은 기록의 그 줄과 같다(시험 `names::a_halt_names_its_test_and_file_names_and_a_failure_its_verdict`, 호스트의 `fx_live::a_failure_halt_carries_the_names_and_the_records_verdict_when_asked`).
  - 반복의 다음 회차가 시작할 때 앞 회차의 `let` 슬롯은 비지 않고 남는다(`round`는 반복 변수만 채운다). 걷기는 그대로다.
- **회차의 규칙(수정 회차 1, 주도 세션의 결정).** 멈춤에 싣는 이름의 값은 그 회차에서 그 `let`이 돈 값만이다. 회차가 시작하면(`round`) 그 반복 노드 안의 `let` 슬롯마다 "앞 회차의 것" 표시를 켜고(`Slots::begin_round`), 그 슬롯이 이 회차에서 쓰이면(`Slots::set`: 값, 값을 내지 못함, 복사) 끈다. 표시가 켜진 슬롯은 들여다보기에서 `Empty`(아직 닿지 않음)다: 앞 회차의 값이나 까닭을 싣지 않는다. 걷기가 슬롯을 읽는 방식(16.8절 X3)은 바뀌지 않는다: 표시는 들여다보기만 읽는다. 반복 변수는 그 회차의 값이다.
  - **안쪽 반복(수정 회차 2).** 회차가 표시를 켜는 슬롯은 그 반복 노드 안의 모든 이름이다: `let`(부른 그룹, 창, `step` 슬롯 포함)과 안쪽 `for each`의 변수. 그래서 바깥 반복의 새 회차에서 안쪽 반복이 아직 그 회차에 시작하지 않았으면 안쪽 반복 변수와 안쪽 `let`은 `Empty`다(바깥 첫 회차의 마지막 안쪽 회차 값을 싣지 않는다). 안쪽 반복의 회차가 그 변수를 채우면 표시가 꺼진다. 자기 반복 변수는 회차 시작에 곧 채워지므로 늘 그 회차의 값이다.
  - **반복 밖에서 본 반복 안의 이름.** 반복이 끝난 뒤(반복 노드 다음 줄에서의 멈춤) 그 반복 안의 이름은 마지막 회차가 남긴 상태 그대로다: 반복 변수는 마지막 회차의 값, `let`은 마지막 회차에 돈 값(또는 그 까닭)이다. 끝난 반복은 새 회차를 열지 않으므로 표시가 켜지지 않는다. 그 값은 마지막 회차의 것이고 지금 진행 중인 회차의 것이 아니다(그 줄의 `{파일} · {n}줄`이 이름 붙인 줄이다).
- **정리 부분의 메모(수정 회차 2).** 계속하는 부분(정리)은 멈추지 않으므로 멈춤의 메모(`Section::stop_notes`)를 적지 않는다: 값이 없어 노드가 돌지 못한 경우도 `goes_on`을 먼저 본다(`unfilled`). 메모는 멈추는 부분에서만 쌓이고 그 부분의 `stop_now`가 비운다.
  - 멈추게 한 줄은 판정 줄의 멈춤과 동작·읽기·이름 없음의 멈춤에서 안다. 그 밖의 길(적힌 줄 없이 멈춤)이 있으면 `step`이 없다.
  - 이름 붙은 한계(주도 세션 판정): 순서 기대의 멈춤은 그 기대의 머리 줄 단계로 적힌다(`close_events`가 `line.step`으로 `note_stop`한다). 멈춤을 결정한 판정이 머리 줄이 아닌 순서 줄이면 사본에 그 줄이 없다.
  - 민감한 읽기의 `let`은 엔진이 아직 돌리지 않는다(`fit.rs`의 `NOT_IN_THIS_STAGE`): `Sensitive`는 단위 시험(`a_slot_is_its_names_state_and_a_sensitive_one_gives_no_value`)만 본다.
- **읽는 일은 실행을 바꾸지 않는다.** 이름과 까닭은 `Engine::inspection`이 쥔 상태에서 짓는다. 호출, 읽기, 기록 줄, 안전 계획을 만들지 않는다. 장부는 효과를 바꾸지 않고 본다.
- **시험.** `tests/names`(손 계획, 쌍둥이): 둘째 회차의 `let` 앞 중단점에서 그 `let`이 `Empty`이고 반복 변수는 둘째 회차의 값, 그 줄을 넘으면 이번 회차의 값(`a_loop_rounds_let_is_not_reached_until_it_runs_in_that_round`, 수정 회차 1; 실제 엔진은 `hbs_cli`의 `fx_live::a_second_rounds_let_is_not_reached_before_it_runs_in_that_round`). 중단점의 이름(파일 준비의 `let`, 테스트의 `let`, 반복 변수와 그 복사, 닿지 않은 `let`, 다른 테스트의 이름 없음)과 실패의 까닭·판정 줄(기록의 줄과 같음)·계속한 뒤의 없음, 읽기가 실패한 `let`의 `Missing(Errored)`와 판정 줄 없는 `Error`, 상한을 넘은 이름의 수. `inspect.rs`의 단위 시험: 슬롯 상태와 민감, 장부의 차례와 상한.

## P3-C2A · 안전의 답의 접기와 끝 상태 (계약 변경 P3-C2A, ADR 0075)

[ADR 0075](../adr/0075-session-stop-safety.md)의 엔진 몫이고 「P3-C2」와 FR-FNA-7(「FX-ENG1」)을 넓힌다. 계약만 있고 구현은 엔진 조각이다(별도 검토: 안전).

- **접기.** `SafeResult`와 `Safed`의 `channels`는 호스트가 저장한 계획에 대어 알아들은 답의 원소 그대로이고 한 채널을 여러 번 들 수 있다(`hbs_cli.md`의 SR3, SR4). 엔진은 답을 받는 자리 한 곳에서 한 채널의 원소들을 가장 나쁜 원소 하나로 접고(SR4의 차례), 그 뒤의 모든 판단(끝 상태, 통전 기록부의 정산, `end_state` 줄의 `reason`)은 접힌 결과만 쓴다. `safe` 줄은 받은 원소를 그대로 싣는다. 엔진은 원소의 수를 다시 보지 않는다: 같은 채널을 두 번 든 `Safed`를 받지 않는 지금의 검사는 엔진 조각에서 없어진다.
- **끝 상태(5.7절의 표와 FR-FNA-7을 넓힌다).** 안전 요청이 실행한 계획이 그 채널에 안전 위치의 동작(`SafeFit::Reach`의 `verb`)이 아닌 동작 항목(놓는 동작, 장비에 사는 세션의 `stopped_by` 동작)을 지녔으면, 그 채널의 끝 상태는 5.7절 표의 결과와 그 표의 「쓸 수 없음」 행의 결과 가운데 약한 쪽이다(약한 차례는 `failed`, `unknown`, `commanded`, `confirmed`). 확인 읽기는 안전 위치만 읽기 때문이다. 그래서 그런 채널은 `confirmed`가 되지 않는다: 접힌 `commanded`가 참이면 `commanded`, 거짓이거나 답이 그 채널을 말하지 않았으면 `unknown`, 확인 읽기의 조건이 틀리면 `failed`다. `stopped_by`가 그 역할의 안전 위치의 동작이면 항목은 하나이고 지금 표 그대로다.
- **세션의 호출과 안전 순서.** 엔진은 걸린 호출을 하나만 지니고(4.1절) 세션의 정지를 급한 멈춤으로 쓰지 않는다: 급한 멈춤은 안전 순서다. 안전 순서가 시작될 때 걸려 있던 세션 호출은 다른 호출처럼 취소를 청한다. `not_sent`로 온 시작(안전화가 앞질렀다, 또는 `session_budget`)은 「시작의 결과」 표의 「`not_sent`, 저장 뒤」 행이고, 안전 실행 뒤에 온 정지의 `done`은 그 세션이 받은 정지로 끝난 것이다(`hbs_adapter.md`의 SO4·SO6, `hbs_link.md`의 SE5).
- **세션 사건.** 한 세션의 사건은 하나다. 계약 밖의 사건과 자리를 넘긴 상대는 연결 상실로 오고, 그 뒤는 「P3-C2」의 「어댑터 멈춤·죽음, 연결 상실」 행 그대로다(`hbs_link.md`의 「P3-C2A」).

## 꾸러미 PY1 · 도는 테스트가 청하는 줄 ([ADR 0076](../adr/0076-python-command-sets-and-csv-runs.md))

- **`hbs_engine::program`.** 살아 있는 계획의 테스트에서 걷기가 몸의 끝에 닿으면 `Effect::Program`으로 다음 줄을 청한다. `Input::Ask`의 줄은 묶여 몸의 끝에 붙고, 다른 줄과 똑같이 걷는다: 가드, 판정, 슬롯, 놓기, 기록에 둘째 길이 없다. 결과(`Answer`: 판정, 값)가 돌아간다.
- **슬롯 안의 기대.** 늦게 청한 기대도 슬롯의 창(시작부터의 증거)으로 판정한다. 슬롯의 판정은 끝에서 나므로 그 줄의 답에는 판정이 없고, `Leave`의 답이 슬롯의 판정이다.
- **실패와 오류.** 실패한 기대는 아무것도 멈추지 않는다. 거부된 호출과 묶이지 않는 줄은 오류이고 `Effect::Cancel`로 프로그램을 끝낸다. 어떻게 끝나든(`End`) 걷기가 몸을 떠나 잡은 것을 놓는다.
- **상한.** 테스트 하나에 줄 20,000개(`MAX_ASKS`), 열린 자리 48개(`MAX_OPEN`).
