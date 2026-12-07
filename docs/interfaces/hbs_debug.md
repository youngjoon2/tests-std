# 접점 54: 디버그 모델 (`hbs_debug`)

계약 54의 설명 문서다. 코드는 `crates/hbs_debug/`에 있다. S3-C4 d의 계약을 S3-N7이 구현했다(9절).

- 크레이트: `hbs_debug`. 순수 계층의 다섯째 층이다. `hbs_text`, `hbs_schema`, `hbs_plan`에 의존한다. 같은 층의 `hbs_engine`, `hbs_record`, `hbs_sim`에는 의존하지 않는다(`tools/policy/layers.json`의 `pureOrder`). 외부 크레이트가 없고 시험에서만 `proptest`를 쓴다. 매니페스트와 `clippy.toml`은 꾸러미 S3-C0의 것이다. `fixtures` 기능이 없다: 다른 크레이트의 시험이 이 크레이트의 fixture를 쓰지 않는다.
- 하는 일: 문서의 줄에 건 중단점을 모으고(`Breakpoints`) 계획에 대어 푼다(`resolve_breakpoints`). 파일을 다시 읽은 뒤 부르는 쪽이 지은 줄 대응으로 중단점을 다시 붙인다(`reattach`). 원천 넷(계획 재생, 시뮬레이션 실행, 벤치 실행, 기록)이 함께 쓰는 위치 값을 가진다(`Position`). 조작 여섯(Continue, Step Over, Step In, Step Out, Pause, Stop)마다 무엇이 되는지를 두 표로 가진다: 계획 재생의 자리마다 도착이나 쓸 수 없는 이유(재생 표, 5.4절), 실행 중 상태마다 보낼 요청이나 쓸 수 없는 이유(실행 중 조작 표, 5.5절). 계획 재생을 걷고(`Replay`), 실행 중 위치와 상태를 거울로 지닌다(`Live`).
- 하지 않는 일: 파일을 읽지 않고, 시계를 읽지 않고, 장비와 엔진을 부르지 않는다. 엔진의 사건과 기록을 읽지 않는다: 그것을 이 크레이트의 입력 어휘로 옮기는 것은 부르는 쪽이다(5단계). 줄 비교를 부르지 않는다: 다시 붙이기는 부르는 쪽이 지은 줄 대응을 받는다. 판정을 내지 않는다. 화면 낱말을 짓지 않는다: 이유는 코드 철자뿐이다.
- 소비자: 3단계에는 제품 소비자가 없다(S3-CG 계획 D-20, 부록 `part-views.md`의 B-15). 디버그 화면과 그 낱말, 엔진의 디버그 메시지(묶음 C)는 5단계다([ADR 0032](../adr/0032-stage-3-contract-decisions.md) I의 2). 3단계의 규범은 ACC-3.12이고, S3-N7이 이 문서의 두 표에서 시험을 쓴다. 수정 물결 3의 꾸러미 FX-REPLAY부터 계획 재생(`Replay`)의 제품 소비자는 실행·디버그 패널이다(`hbs_runs`가 다시 내보내고 `hbs_view_run`이 지닌다, 4.4절).
- 상태: 중단점 해석과 다시 붙이기, 반복을 펼치지 않는 재생, 실행 상태 거울을 구현했다. 두 조작 표와 기존 철자는 유지하고 판정 16절이 허용한 중단점 이유 둘을 더했다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 중단점은 어느 줄에나 걸리고 그 동작을 보내기 전에 멈춘다. 관측 줄의 중단점은 그 창이 붙은 줄로 옮겨지고 옮겨졌다고 보인다 | 설계 8장. `spec/ux.md` 7절. 요구 DEB-1 |
| 중단점은 `step` 줄, 명령, `call`에 건다. 위치는 줄 id의 경로와 반복 회차다. 다시 읽은 뒤에는 줄 비교로 다시 붙이고 못 붙인 것은 `위치 잃음`이다 | 설계 6.10절. DEB-1. ux 3절의 `위치 잃음`. `architecture/quality-rules.md` FB-8 |
| Step Over는 창을 포함해 줄 하나(또는 step 하나)를 돈다. Step In은 동작 하나를 나아가고 그룹 안으로 들어간다. Step Out은 그룹이나 step을 나온다. Continue, Pause, Stop은 가드 토큰을 실어 보내므로 낡은 요청이 동작하지 못한다 | 설계 8장. DEB-2. ux 7.1절 |
| step 키는 정지 중에만 동작하고 진행 중에는 step을 보내지 않는다. 정지는 언제나 정리를 거친다. 두 번째 Stop은 정리를 건너뛰고 안전 순서로 간다. 요청됨과 끝남을 구분한다. 프레임은 테스트 → 그룹 → step이다 | ux 7절, 7.1절 |
| 위치 모델은 하나이고 원천은 넷이다(계획 재생, 시뮬레이션 실행, 벤치 실행, 기록). 같은 조작으로 걷는다 | 설계 8장. DEB-6. ux 7절 |
| 계획과 실행 중 위치를 섞지 않고 시각에는 시계 이름이 붙는다. 신선도는 현재 / 낡음이고, 낡음은 이전의 판이나 다른 DUT 프로필·벤치·대상에서 만들어졌다는 것이다 | `AGENTS.md` 2절의 4. ux 3절. `spec/glossary.md`의 "판"과 "신선도" |
| 반복은 계획의 노드이고 메모리에 펼치지 않는다. 행에는 반복 값과 회차가 붙는다 | 설계 6.8절. ux 6절. `quality-rules.md` RS-9 |
| 크레이트의 몫: 중단점, 조작, 재생 표, 실행 중 위치의 거울 | 설계 11장 |
| 덮는 것(중단점과 풀기, 위치 모델, 조작과 두 표, 거울), 표면의 요지, 호출자가 가정하면 안 되는 것 넷, 건질 것과 옮기지 않을 것 | 3단계 계약 계획 S3-C(N 차선, 아래 "N 계획") 4절의 "계약 54", 부록 3(`part-adapter.md`) 1.6절 |
| 입력 어휘는 이 크레이트의 것이고 엔진 사건과 기록에서 옮기는 것은 부르는 쪽이다. 다시 붙이기는 부르는 쪽이 지은 줄 대응을 받고 줄 비교를 부르지 않는다 | N 계획 OD-79 (a), (i). 부록 3의 OD-adapter-16과 X-9 |
| 동작이 없는 줄: 블록의 머리(`test`, `step`, `setup`, `teardown`)는 그 블록의 첫 동작 앞으로 옮기고 옮겨졌다고 보인다. 주석, 빈 줄, 선언 줄은 걸 수 없음(이유)다. 이 크레이트는 이유를 코드 철자로만 지니고 화면 낱말은 5단계 디버그 화면의 계약이 `ux.md` 3절에 더한다 | N 계획 OD-80 (c), T-14. 부록 3 OD-adapter-17 |
| 디버그 요청의 가드 토큰은 무장 토큰이 아니다. 무장 토큰은 엔진 밖으로 나가지 않는다 | N 계획 4절 계약 32a의 "더한 것" 9. 부록 1(`part-engine.md`) R-8 |
| 실행 중 조작 표는 이 크레이트의 어휘로 적는다. 엔진의 안전 순서는 S3-N2의 것이고 3단계 제어 메시지에 없는 "안전 상태로"와 무관하다. 끝난 세션의 Stop은 말없이 무시되지 않고 "이미 끝남"의 답이다 | S3-C 판정 8절의 6. ADR 0032 I의 4 |
| 계약 번호와 크레이트, 계약 꾸러미 | ADR 0032 A, B. 설계 16장 3.4절. N 계획 7.2절 |
| S3-N7의 수용 초안 1~6 | 부록 3 4절의 S3-N7 |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 11절, 정하지 않고 열어 둔 것은 10절에 모았다.

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `LineId`, `Revision`은 `hbs_text`의 것, `StepRef`, `ClockName`, `Source`는 `hbs_schema`의 것, `RunnablePlan`은 `hbs_plan`의 것이다. 이 크레이트는 다시 내보내지 않는다. 이 계약의 타입에는 `Display`와 `std::error::Error` 구현이 없다. 사용자가 보는 글은 그것을 보이는 층이 싣는다.

```rust
// 중단점 (breakpoint.rs)
pub enum Breakpoint { Set(LineId), Off(LineId), Lost(LineId) }                      // + Copy, Hash. Off: UXR-W3M
pub struct Breakpoints { /* 비공개: 넣은 차례 */ }                                    // + Default. 진짜
impl Breakpoints {
    pub fn new() -> Breakpoints;
    pub fn entries(&self) -> &[Breakpoint];
    pub fn contains(&self, line: LineId) -> bool;
    pub fn set(&mut self, line: LineId) -> bool;
    pub fn clear(&mut self, line: LineId) -> bool;
    pub fn remove(&mut self, at: usize) -> Option<Breakpoint>;
    pub fn is_on(&self, line: LineId) -> bool;                                        // UXR-W3M
    pub fn set_enabled(&mut self, line: LineId, on: bool) -> bool;                    // UXR-W3M
}
pub enum HeadOf { FileSetup, FileTeardown, TestSetup { test: u32 }, TestTeardown { test: u32 } }   // + Copy, Hash
pub struct BlockHead { pub line: LineId, pub of: HeadOf }                            // + Copy, Hash
pub struct DebugDocument<'a> { pub file: u32, pub breakpoints: &'a Breakpoints,
    pub heads: &'a [BlockHead] }                                                     // Clone, Copy, Debug
pub enum Resolution { At { nodes: Vec<StepRef> }, Moved { to: LineId, nodes: Vec<StepRef> },
    NotSettable(NotSettable), Lost, Off }                                            // Off: UXR-W3M
pub enum NotSettable { NotInPlan, NotSelected, Watch, EmptyBlock }                   // 철자 5.6절
pub fn resolve_breakpoints(plan: &RunnablePlan, document: &DebugDocument<'_>)
    -> Result<Vec<(Breakpoint, Resolution)>, DebugError>;
pub struct LineMapping { pub links: Vec<(LineId, Option<LineId>)> }
pub fn reattach(breakpoints: &Breakpoints, mapping: &LineMapping) -> Result<Breakpoints, DebugError>;

// 위치 (position.rs)
pub enum PositionSource { PlanReplay, Simulated, Bench, Record }                     // + Copy, Hash
pub enum PositionClock { Plan, Run(ClockName) }                                       // + Copy, Hash
pub enum Location { Before(StepRef), End, Unplaced(StepRef), NotKnown }
pub enum Freshness { Current, Stale }                                                 // + Copy, Hash
pub struct Position { pub source: PositionSource, pub location: Location, pub clock: PositionClock,
    pub freshness: Freshness }
pub struct Basis { pub documents: Vec<(u32, Revision)> }
pub enum BasisChange { Document { file: u32, revision: Revision }, Input }           // + Copy

// 조작과 이유 (operation.rs)
pub enum Operation { Continue, StepOver, StepIn, StepOut, Pause, Stop }              // 철자 5.1절
pub enum Unavailable { NothingRunning, PlanEnd, Stale, RoundsUnknown, AlreadyEnded,
    NotHalted, AlreadyHalted, StopRequested, StateUnknown, StopAlreadyRequested }    // 철자 5.2절

// 두 표 (table.rs)
pub enum ReplayRow { Line, Scope, End, Stale, Stopped }                              // 철자 5.6절
pub enum Arrival { NextBreakpoint, PastLine, Inside, PastFrame, EndReplay }          // 철자 5.3절
pub enum ReplayCell { Arrive(Arrival), Unavailable(Unavailable) }                    // + Copy
pub struct ReplayEntry { pub row: ReplayRow, pub operation: Operation, pub cell: ReplayCell }   // + Copy
pub const REPLAY_TABLE: [ReplayEntry; 30];                                            // 진짜. 5.4절
pub fn replay_cell(row: ReplayRow, operation: Operation) -> ReplayCell;               // 진짜
pub enum LiveState { Running, AtBreakpoint, Paused, AtFailure, StopRequested, Ended, Unknown,
    SkippingCleanup }                                                                // 철자 5.6절
pub enum Request { Continue, StepOver, StepIn, StepOut, Pause, Stop, StopSkippingCleanup }       // 철자 5.6절
pub enum LiveCell { Send(Request), Unavailable(Unavailable) }                        // + Copy
pub struct LiveEntry { pub state: LiveState, pub operation: Operation, pub cell: LiveCell }      // + Copy
pub const LIVE_TABLE: [LiveEntry; 48];                                                // 진짜. 5.5절
pub fn live_cell(state: LiveState, operation: Operation) -> LiveCell;                 // 진짜

// 재생 (replay.rs)
pub struct Replay { /* 비공개 */ }                                                    // Clone, Debug
impl Replay {
    pub fn start(plan: Arc<RunnablePlan>, basis: Basis, documents: &[DebugDocument<'_>])
        -> Result<Replay, DebugError>;
    pub fn start_at_nodes(plan: Arc<RunnablePlan>, basis: Basis, nodes: &[StepRef])
        -> Result<Replay, DebugError>;                                              // 4.4절
    pub fn position(&self) -> Position;
    pub fn row(&self) -> ReplayRow;
    pub fn availability(&self, operation: Operation) -> Result<(), Unavailable>;
    pub fn execute(&mut self, operation: Operation) -> ReplayOutcome;
    pub fn observe_basis(&mut self, change: BasisChange) -> Freshness;
}
pub enum ReplayOutcome { Moved { hit: Vec<(u32, LineId)> }, Stopped, Unavailable(Unavailable) }

// 거울 (live.rs)
pub struct GuardToken(/* 비공개 u64 */);                                             // + Copy, Hash
impl GuardToken { pub const fn new(raw: u64) -> GuardToken; pub const fn raw(self) -> u64; }   // 진짜
pub enum RunState { Running, AtBreakpoint, Paused, AtFailure, StopRequested, Ended }  // + Copy, Hash
pub struct StateReport { pub state: RunState, pub token: Option<GuardToken>, pub at: Option<StepRef> }
pub enum LiveInput { State(StateReport), NotUnderstood { raw: String }, SecondStopAccepted }
pub struct ControlRequest { pub request: Request, pub token: Option<GuardToken> }    // + Copy
pub struct Live { /* 비공개 */ }                                                      // Clone, Debug
impl Live {
    pub fn start(plan: Arc<RunnablePlan>, basis: Basis, source: Source, clock: ClockName)
        -> Result<Live, DebugError>;
    pub fn observe(&mut self, input: LiveInput);
    pub fn state(&self) -> LiveState;
    pub fn token(&self) -> Option<GuardToken>;
    pub fn unread(&self) -> Option<&str>;
    pub fn position(&self) -> Position;
    pub fn request(&self, operation: Operation) -> Result<ControlRequest, Unavailable>;
    pub fn observe_basis(&mut self, change: BasisChange) -> Freshness;
}

// 오류 (error.rs)
pub enum DebugError { NoSuchFile { file: u32 }, FileTwice { file: u32 }, LineTwice { line: LineId },
    UnknownNode { node: StepRef } }
```

- 철자가 있는 열거(`Operation`, `Unavailable`, `NotSettable`, `ReplayRow`, `Arrival`, `LiveState`, `Request`)의 파생 trait은 `Clone, Copy, Debug, PartialEq, Eq, Hash`다. 저마다 `pub const ALL: &[Self]`(모든 값, 선언한 차례)와 `pub fn as_str(self) -> &'static str`(코드 철자, 5절)를 가진다. 값의 `ALL` 안 자리가 그 값의 판별값이다. 철자를 읽어 값으로 바꾸는 함수는 없다: 이 철자를 받는 쪽이 아직 없다.
- 철자는 화면 글이 아니다. 화면은 조작을 키와 메뉴의 글로, 이유를 고정 꼴 `쓸 수 없음(이유)`로 보이고, 그 낱말은 5단계 디버그 화면의 계약이 `ux.md` 3절에 더한다(N 계획 OD-80, T-14).

| 이름 | 뜻 |
|---|---|
| `Breakpoints` | 문서 하나의 중단점 모음(3.1절) |
| `DebugDocument` | 계획의 파일 하나를 부르는 쪽이 지닌 그대로: 그 파일의 `Plan::files` 번호, 중단점 모음, 계획이 줄 없이 지닌 블록의 머리(3.2절) |
| `resolve_breakpoints(plan, document)` | 문서의 중단점을 계획에 대어 푼다(3.2절) |
| `reattach(breakpoints, mapping)` | 다시 읽은 문서에 중단점을 다시 붙인다(3.3절) |
| `Position` | 위치 값 하나(4.1절) |
| `Basis`, `BasisChange` | 재생이나 거울을 연 바탕과 그 바뀜(4.3절) |
| `REPLAY_TABLE`, `replay_cell` | 재생 표와 그 칸(5.4절) |
| `LIVE_TABLE`, `live_cell` | 실행 중 조작 표와 그 칸(5.5절) |
| `Replay` | 계획 재생(4.2절, 5.3절) |
| `Live` | 실행 중 위치와 상태의 거울(6절) |
| `DebugError` | 답이 없는 까닭(2.1절) |

### 2.1 오류

| 갈래 | 뜻 | 내는 곳 |
|---|---|---|
| `NoSuchFile { file }` | 문서나 바탕이 계획의 `Plan::files`에 없는 파일 번호를 적었다 | `resolve_breakpoints`, `Replay::start`, `Live::start` |
| `FileTwice { file }` | 두 문서, 또는 바탕의 두 항목이 같은 파일 번호를 적었다 | `Replay::start`, `Live::start` |
| `LineTwice { line }` | 줄 대응이 같은 옛 줄을 두 번 적었다. 첫 일치로 옮기지 않는다(FB-8) | `reattach` |
| `UnknownNode { node }` | 계획에 이 판이 모르는 종류의 노드가 있다(`PlanNodeKind`는 `#[non_exhaustive]`다). 그 노드의 단계 참조를 들고, 그 노드의 자리를 짐작하지 않는다 | `resolve_breakpoints`, `Replay::start`, `Live::start` |

## 3. 중단점

### 3.1 중단점 모음 (`Breakpoints`)

- 중단점은 문서 하나의 줄(그 버퍼의 `LineId`)에 걸린다. 모음은 부르는 쪽이 갖고, 재생과 실행을 넘어 산다. 한 모음의 `Set` 줄은 모두 한 버퍼의 줄이다: `LineId`는 다른 버퍼에서 뜻이 없다(`hbs_text.md` 2절).
- 차례는 넣은 차례다. `LineId`에는 순서가 없고(`hbs_text.md` 2절) 그 값을 차례로 쓰지 않는다.
- `Set(line)`은 그 줄에 건 중단점이다. `Lost(line)`은 다시 붙이지 못한 중단점이다(3.3절). `Lost`의 `line`은 다시 읽기 전 계보의 id이고 지금 버퍼에서 뜻이 없다. 화면은 그것을 `위치 잃음`으로 보인다(ux 3절의 고정 문구. 그 화면은 5단계다).
- `set(line)`: 그 줄에 `Set`이 없으면 끝에 넣고 `true`다. 있으면 아무것도 바꾸지 않고 `false`다(중복 없음). 같은 id의 `Lost`가 있어도 `Set`을 넣는다: `Lost`의 id는 다른 계보의 것이다.
- `clear(line)`: 그 줄의 `Set`을 빼고 `true`, 없으면 `false`다. 남은 항목의 차례는 그대로다. `Lost`는 id로 빼지 않는다.
- `remove(at)`: `entries()`의 `at`째(0부터) 항목을 빼어 돌려준다. 그런 자리가 없으면 `None`이고 아무것도 바꾸지 않는다. 잃은 중단점은 이것으로만 없어진다.
- `contains(line)`: 그 줄에 `Set`이 있는가.
- 수: `Set`은 줄마다 하나라 문서의 줄 수를 넘지 않는다. `Lost`는 사람이 지울 때까지 남는다.

### 3.2 계획에 대어 풀기 (`resolve_breakpoints`)

`resolve_breakpoints(plan, document)`는 `document.breakpoints`의 항목마다 그 항목과 풀림을 `entries()`의 차례로 돌려준다. 계획은 값으로만 받는다. 아래에서 "이 파일"은 `document.file`, "노드의 줄"은 `SourceMap`의 `file`이 이 파일이고 `line`이 그 줄인 것이다. "자리 노드"와 "고른 테스트"는 4.2절의 것이다.

| 중단점 | 풀림 | 근거 |
|---|---|---|
| `Lost` 항목 | `Lost` | 3.3절 |
| 자리 노드의 줄: 동작 줄, `call`, `start`, `stop`, `attach`, `wait`, `wait until`, 창 밖의 `expect`와 `let`, 블록 자리의 `within` | `At { nodes }` | 설계 8장("그 동작을 보내기 전에 멈춘다"), 6.10절("명령, call에 건다") |
| `step` 줄 | `Moved { to, nodes }`: 그 step 안의 첫 자리 노드의 줄 | OD-80 (c) |
| `test` 줄 | `Moved { to, nodes }`: 그 테스트의 첫 자리 노드의 줄. setup, 본문, teardown의 차례 | OD-80 (c) |
| `setup`·`teardown` 줄: 부르는 쪽이 `document.heads`에 `BlockHead`로 적은 줄 | `Moved { to, nodes }`: 그 블록의 첫 자리 노드의 줄 | OD-80 (c). 11절의 7 |
| 창 안의 판정 줄(`expect`, `always`, `never`)과 `let` 줄 | `Moved { to, nodes }`: 그 창이 붙은 줄. 동작·`start`·`call` 줄 아래의 창이면 그 줄, 블록 자리의 창이면 그 `within` 줄 | 설계 8장, ux 7절 |
| 동작·`start`·`call` 줄 아래의 `within` 줄 | `Moved { to, nodes }`: 그 창이 붙은 줄 | 11절의 8 |
| 앞의 어느 줄이지만 그 노드가 모두 고르지 않은 테스트(그리고 고른 테스트가 없는 파일의 파일 setup·teardown)에 있는 줄 | `NotSettable(NotSelected)` | 11절의 9 |
| 그 밖의 줄: 이 파일의 어느 노드, 창, 판정 줄, `let` 줄, 테스트의 줄도 아니고 `BlockHead`로 적히지 않은 줄. 주석, 빈 줄, 선언 줄(`uses`, `about` 같은 것), 아무도 부르지 않는 그룹의 줄, 건너뛴 테스트의 본문 줄이 여기에 든다 | `NotSettable(NotInPlan)` | OD-80 (c). `AGENTS.md` 2절의 2와 6 |
| `repeat`·`for each` 줄 | `Moved { to, nodes }`: 안의 첫 자리 노드 | S3-C 판정 16절 |
| 테스트 머리의 `watch` 줄 | `NotSettable(Watch)` | S3-C 판정 16절 |
| 자리 노드가 하나도 없는 블록의 머리 | `NotSettable(EmptyBlock)` | S3-C 판정 16절 |

- `nodes`는 그 줄(`Moved`이면 `to`)의 노드들의 단계 참조이고 계획의 꼴(`iter:` 조각 없음, `hbs_plan.md` 3.2절)이다. 한 줄이 노드 여럿이면 여럿이다: 두 `call` 줄이 부른 그룹의 줄은 부른 자리마다 노드가 따로다. 계획의 차례로 적고, 고른 테스트의 것만 든다.
- "첫 자리 노드"는 그 블록의 노드를 계획의 차례로 볼 때 처음 나오는 자리 노드다. 반복 줄은 자리 노드가 아니므로 그 안으로 들어가 찾는다. `call`은 자리 노드다(그 줄 앞에서 멈춘다).
- `to`는 언제나 이 파일의 줄이다: 블록의 첫 자리 노드와 창이 붙은 줄은 그 블록이나 창과 같은 파일에 있다.
- 계획이 `setup`과 `teardown` 머리의 줄을 지니지 않으므로(`PlanTest`와 `FileScope`에는 그 노드들만 있다) 그 줄은 스크립트를 가진 부르는 쪽이 `BlockHead`로 알린다(11절의 7). 알리지 않은 그런 줄은 `NotInPlan`이다. `BlockHead`가 이 파일에 없는 테스트를 적었으면 그 줄은 `NotInPlan`이다.
- 같은 줄의 중단점이 `Set` 하나뿐이므로 답에도 줄마다 하나다. 서로 다른 두 중단점이 같은 `to`로 옮겨질 수 있다(창 안의 두 판정 줄, 동작 줄과 그 아래 판정 줄).

### 3.3 다시 붙이기 (`reattach`)

- 입력은 다시 읽기 전 계보의 모음과, 부르는 쪽이 지은 줄 대응(옛 `LineId`마다 새 `LineId` 또는 없음)이다. 이 크레이트는 줄 비교를 부르지 않는다(OD-79 (i)). 부르는 쪽은 `hbs_text::compare_lines`의 답에서 대응을 짓는다: 옛 줄 자리 `k`의 id를 `links[k]`가 `Same(id)`나 `Moved(id)`면 그 `id`에, `Gone`이면 없음에 댄다(`hbs_text.md` 10.9절의 "하류").
- 답은 새 계보의 모음이다. 항목마다 그 차례대로: `Set(old)`는 대응이 `Some(new)`이면 `Set(new)`, 대응이 `None`이거나 대응에 `old`가 없으면 `Lost(old)`다. `Lost`는 그대로 `Lost`다: 그 id는 이 대응의 옛 계보의 것이 아닐 수 있어 대응에 대지 않는다.
- 두 `Set`이 같은 새 줄로 가면 먼저 온 것 하나가 그 자리에 남는다: 같은 줄의 중단점은 하나다. 뒤의 것은 `Lost`가 되지 않는다(그 줄에 중단점이 있다).
- 대응이 같은 옛 줄을 두 번 적으면 `Err(LineTwice { line })`이고 모음을 짓지 않는다.
- 줄 비교가 한도를 넘으면(`CompareError::OverLimit`) 대응이 없다. 그 값은 `위치 잃음`이 아니라 `쓸 수 없음(비교 한도를 넘음)`이므로(`hbs_text.md` 10.7절) 부르는 쪽은 모든 줄을 없음으로 적은 대응을 지어 부르지 않는다. 그때 중단점을 어떻게 보일지는 열려 있다(10절의 3).
- 다시 붙이기는 계획을 보지 않는다. 다시 붙인 모음을 새 계획에 대어 푸는 것은 3.2절이다.

## 4. 위치 모델

### 4.1 위치 값 (`Position`)

- **원천**(`source`): `PlanReplay`(계획 재생, 장비 없음), `Simulated`(시뮬레이션 실행), `Bench`(벤치 실행), `Record`(끝난 기록). 어느 원천인지는 화면이 ux 3절의 위치 축(`계획`, `실행 중`, `기록`)과 원천 축의 낱말로 보인다. `Record`는 값으로만 있다: 기록 걷기는 5단계이고(설계 16장 1.2절) 3단계에는 그 값을 짓는 쪽이 없다.
- **자리**(`location`): `Before(step)`은 그 줄 앞이다. `step`은 실행의 꼴인 단계 참조다: 계획의 단계 참조(`hbs_plan.md` 3.2절)에, 그 노드를 감싼 반복마다 그 반복 줄의 경로 바로 뒤에 `iter:<i>`(1부터 센 회차)를 넣은 것이다. 엔진과 기록이 쓰는 꼴이고(같은 절), 같은 자리는 원천과 상관없이 같은 값이다. `End`는 계획이나 실행의 끝이다. `Unplaced(step)`은 실행이 알린 단계 참조가 계획의 자리를 가리키지 않는 것이다: 알린 그대로 지니고 자리로 바꾸지 않는다(6절). `NotKnown`은 위치를 모르는 것이다. 실행 중 위치를 아직 받지 않았거나, 재생의 첫 자리 앞에 회차를 모르는 반복이 있으면 이 값이다(11절 25).
- **시계**(`clock`): `Plan`은 계획 재생의 위치다(계획 시간. 어떤 시계도 돌지 않았다). `Run(clock)`은 그 실행의 시계다. 위치 값은 시각을 싣지 않는다. 시각을 위치 위에 겹쳐 보이는 쪽이 이 시계 이름을 함께 보인다(ux 3절).
- **신선도**(`freshness`): 4.3절.

### 4.2 재생의 자리와 차례

- **자리 노드.** 계획 노드 가운데 반복(`Repeat`, `ForEach`)이 아닌 것이다. 반복은 자리가 아니다: 그 안의 노드가 회차마다 자리다. 동작·`start`·`call` 줄 아래의 창(`PlanWindow`)과 창 안의 판정 줄과 `let` 줄은 자리가 아니다: 창은 붙은 줄의 일부다. 블록 자리의 창(`Window` 노드)은 자리 노드다.
- **자리.** 자리 노드 하나와, 그것을 감싼 반복마다의 회차다. 값은 4.1절의 `Before`다. 재생은 자리를 미리 늘어놓지 않는다(RS-9, 5.3절).
- **회차.** `repeat N`은 N회다: `Literal`과 `Dut`의 정수, 감싼 `for each`의 변수(슬롯)이면 그 회차의 값. `for each`는 나열한 값의 수만큼이다. 회차가 0인 반복은 자리가 없다. 계획이 횟수를 모르는 반복(`let`의 슬롯을 횟수로 쓴 `repeat`)은 회차를 짓지 않는다: 그 반복의 안이나 그 너머로 가야 하는 조작은 `rounds-unknown`이다(5.3절).
- **차례(실행 차례).** 엔진이 그 계획을 도는 차례다(`hbs_engine.md` 16.9절, `hbs_plan.md` 6.1절의 고른 테스트). 고른 테스트(`RunnablePlan::selected`)가 하나라도 있는 파일 범위마다 파일 setup, 고른 테스트마다 그 테스트의 setup, 본문, teardown, 그리고 파일 teardown이다. 고른 테스트가 없는 파일 범위는 자리가 없다. 건너뛴 테스트는 노드가 없어 자리가 없다. 노드 목록 안에서는 노드의 차례이고, `step`과 `call`은 자기 자리 다음에 그 안의 노드, 반복은 회차마다 그 안의 노드다. 재생은 판정을 내지 않으므로 실패 뒤의 갈래(미평가, 정리로 감)를 걷지 않는다: 모든 노드를 이 차례로 걷는다.
- **사람의 줄(꾸러미 FX-ASK2).** `ask`와 `operator`(`PlanNodeKind::Ask`, `Operator`, `hbs_plan.md` 2절)는 `wait`처럼 자기 줄 하나의 자리 노드다: 창도 자식도 없고, 재생 표의 행은 `line`이다. 재생은 사람에게 묻지 않고 그 자리에 섰다가 걷는다. 그 줄의 중단점은 그 노드로 풀린다. 전에는 색인이 두 노드를 몰라 그런 줄이 든 계획에서 `UnknownNode`였다(재생도 실행 중 거울도 열리지 않았다). 시험: `src/index.rs`의 `a_person_line_is_a_place_the_walk_stands_on`, `hbstudio`의 `tests/fx_ask2`(앱의 계획 재생이 F10으로 그 줄에 선다).
- **처음.** 재생은 첫 자리에서 연다. 자리가 없는 계획은 `End`에서 연다.
- **프레임.** 자리를 감싼 가장 안쪽의 `step`, 그룹(`call`이 펼친 노드), 테스트(그 setup, 본문, teardown), 파일 setup, 파일 teardown이다. 반복은 프레임이 아니다(ux 7절: 프레임은 테스트 → 그룹 → step). `step`과 `call`의 자리는 그것이 여는 범위가 아니라 그것이 선 범위에 든다(그 노드의 단계 참조는 여는 범위의 경로를 가지지만, `hbs_plan.md` 3.2절).
- **재생 표의 행.** 멈춘 재생은 `stopped`, 아니면 낡은 재생은 `stale`, 아니면 자리의 종류다: `step`이나 `call`의 자리는 `scope`, 그 밖의 자리는 `line`, 끝은 `end`.

### 4.3 신선도와 바탕

- **바탕**(`Basis`)은 재생이나 거울을 연 때의 문서의 판이다: 편집 버퍼가 있는 계획 파일마다 그 `Plan::files` 번호와 그 버퍼의 `Revision`. 버퍼 없이 읽은 파일은 적지 않는다.
- `observe_basis(Document { file, revision })`: 바탕에 바로 그 `(file, revision)`이 있으면 신선도가 그대로다. 아니면(그 파일의 다른 판, 바탕에 없던 파일) 낡음이 된다.
- `observe_basis(Input)`: 판 밖의 입력(DUT 프로필, 벤치, 대상, 레지스트리, 버퍼 없이 읽은 파일)이 바뀌었다고 부르는 쪽이 알린다. 낡음이 된다. 이 크레이트는 그 입력을 보지 않으므로 부르는 쪽이 알린 것만 안다.
- 한 번 낡으면 다시 현재가 되지 않는다. 같은 글로 되돌아와도(되돌리기는 새 판이다, `hbs_text.md` 4.4절) 처음의 판을 다시 알려도 낡음이다. 답은 그 알림 뒤의 신선도다.
- 재생이 낡으면 재생 표의 행이 `stale`이 된다(Stop만 된다). 거울에서는 낡음이 위치 값의 신선도만 바꾸고 실행 중 조작 표의 행을 바꾸지 않는다: 실행은 엔진의 것이고, 낡은 요청은 엔진이 토큰으로 거른다.

### 4.4 풀린 노드로 여는 재생 (`Replay::start_at_nodes`, 꾸러미 FX-REPLAY)

판정 96 물결 3의 계획 재생 화면(FR-GAP-4, FR-UXB-2, FR-ALL-09)을 위해 넓힌 표면이다. 앞의 `start`는 넓히지 않고 그대로다.

- **왜.** `start`는 문서의 중단점을 스스로 푼다(3.2절). 그러려면 `setup`·`teardown` 머리의 줄을 `BlockHead`로 받아야 하는데, 그 줄은 스크립트를 가진 쪽(작업공간)만 안다(11절의 7). 화면의 재생은 디버그 실행과 같은 중단점을 써야 한다: 작업공간이 이미 그 머리와 함께 풀어 둔 노드(`hbs_workspace::BreakpointBasis::resolve`의 `steps`, 디버그 실행이 엔진에 보내는 그 목록)다. 그래서 풀린 노드를 그대로 받는 입구를 둔다.
- **입력.** `nodes`는 계획 꼴의 단계 참조(`iter:` 조각 없음)이고 3.2절의 `At`·`Moved`가 주는 `nodes`와 같은 꼴이다. 차례와 중복은 뜻이 없다. 부르는 쪽이 어떤 중단점을 어떻게 풀었는지(정리 줄을 뺐는지 같은 것)는 이 크레이트가 보지 않는다.
- **중단점 자리.** 고른 테스트의 자리 노드 가운데 단계 참조가 `nodes`에 있는 것의 자리다(모든 회차). 고르지 않은 테스트의 노드, 자리 노드가 아닌 노드(반복 줄), 계획에 없는 참조는 자리가 되지 않는다(지어내지 않는다, 7절의 5). 그 밖은 `start`와 같다: 첫 자리에서 열고, 바탕과 신선도(4.3절), 재생 표(5.4절), 도착 규칙(5.3절)도 같다.
- **`hit`.** `start`의 `hit`은 그 자리를 가리킨 중단점의 줄이다. 이 입구로 연 재생에서는 그 자리 노드 자신의 (파일, 줄) 하나다(`SourceMap`). 어느 중단점이 그 노드를 가리켰는지는 그 노드를 푼 부르는 쪽이 안다. 중단점에 섰는지(`hit`이 비었는지)는 두 입구가 같다.
- **오류.** `start`와 같다: 바탕의 `NoSuchFile`, `FileTwice`, 계획의 `UnknownNode`. 문서가 없으므로 문서의 오류는 없다.
- 시험: `tests/resolution/`의 `a_replay_opened_at_resolved_nodes_stops_where_the_documents_replay_stops`(같은 중단점을 문서로 연 재생과 Continue마다 같은 자리, 고르지 않은 테스트의 노드는 자리가 아님, `hit`은 노드의 줄), `tests/surface/`의 서명.

## 5. 조작과 두 표

### 5.1 조작

| 조작 | 철자 | 뜻 | 키(ux 7.1절) |
|---|---|---|---|
| Continue | `continue` | 재생: 다음 중단점까지. 실행 중: 멈춘 실행을 잇는다 | F5 |
| Step Over | `step-over` | 창을 포함해 줄 하나. `call`이면 그 그룹 전부, `step`이면 그 step 전부 | F10 |
| Step In | `step-in` | 동작 하나를 나아가고 그룹과 step 안으로 들어간다 | F11 |
| Step Out | `step-out` | 지금 프레임(4.2절)을 나온다 | Shift-F11 |
| Pause | `pause` | 진행 중인 실행을 명령 사이에서 멈춘다 | F6 |
| Stop | `stop` | 실행 중: 정리를 거쳐 끝낸다. 재생: 재생을 끝낸다 | Shift-F5 |

### 5.2 쓸 수 없는 이유

| 철자 | 뜻 | 나오는 곳 |
|---|---|---|
| `nothing-running` | 재생은 조작 사이에 스스로 나아가지 않는다: 멈출 진행이 없다 | 재생 표 |
| `plan-end` | 재생이 계획 끝에 있다: 더 나아갈 자리가 없다 | 재생 표 |
| `stale` | 재생이 낡았다(4.3절) | 재생 표 |
| `rounds-unknown` | 도착을 정하려면 계획이 모르는 반복의 회차가 필요하다(4.2절) | 재생의 도착 규칙(5.3절). 표의 칸이 아니다 |
| `already-ended` | 이미 끝났다: 멈춘 재생, 끝난 실행 | 두 표 |
| `not-halted` | 실행이 멈춰 있지 않다(진행 중) | 실행 중 조작 표 |
| `already-halted` | 실행이 이미 멈춰 있다 | 실행 중 조작 표 |
| `stop-requested` | 정지가 요청되어 실행이 끝으로 간다: 첫 정지 뒤에는 정리를 거치고, 두 번째 정지 뒤에는 정리를 건너뛴다 | 실행 중 조작 표 |
| `state-unknown` | 실행의 상태를 모른다 | 실행 중 조작 표 |
| `stop-already-requested` | 두 정지가 다 요청되었고 엔진이 두 번째 정지를 받아들였다: 더 보낼 정지가 없다(S3-C 판정 93절의 3) | 실행 중 조작 표 |

### 5.3 도착 (재생)

| 철자 | 도착 자리 |
|---|---|
| `next-breakpoint` | 지금 자리 뒤 실행 차례로 첫 중단점 자리. 없으면 끝 |
| `past-line` | 지금 자리의 노드를 지난 첫 자리: 그 창, `call`이면 펼친 그룹, `step`이면 그 안 전부를 지난다. 없으면 끝 |
| `inside` | 그 범위 안의 첫 자리. 범위 안에 자리가 없으면 `past-line`의 자리 |
| `past-frame` | 지금 자리의 프레임(4.2절)을 지난 첫 자리. 없으면 끝 |
| `end-replay` | 재생이 지금 자리에서 끝난다. 자리는 그대로다 |

- **중단점 자리.** `Replay::start`가 문서마다 3.2절로 푼 중단점 가운데 `At`과 `Moved`의 `nodes`에 든 노드의 자리다. 모든 회차가 그 자리다.
- **가는 길의 중단점.** 이동(`next-breakpoint`, `past-line`, `inside`, `past-frame`)은 지금 자리 뒤의 첫 중단점 자리가 도착 자리보다 앞이면 그 자리에서 멈춘다: 중단점은 그 동작을 보내기 전에 멈춘다(설계 8장). 지금 자리의 중단점은 떠나는 것을 막지 않는다.
- **답.** 이동하면 `ReplayOutcome::Moved { hit }`이고 `hit`은 도착한 자리를 가리키는 중단점의 (파일, 줄)이다: 문서의 차례, 그 모음의 차례. Stop은 `Stopped`, 쓸 수 없으면 `Unavailable(이유)`이고 자리와 행은 그대로다. `availability`는 `execute`가 낼 답을 바꾸지 않고 말한다.
- **계획이 모르는 회차.** 도착이나 가는 길이 횟수를 모르는 반복의 안이나 너머로 가야 하면 `Unavailable(RoundsUnknown)`이고 자리는 그대로다. 표의 칸이 아니라 칸의 도착 규칙이 낼 수 있는 답이다.
- **일의 크기.** 한 조작이 짓는 위치 값은 그 도착 하나다. 한 조작이 걷는 일은 계획의 노드 수에 묶이고 반복의 회차 수에 비례하지 않는다(RS-9): 중단점이 없는 반복은 회차를 세지 않고 지난다.

### 5.4 재생 표

행은 4.2절, 칸의 도착은 5.3절이다. 칸은 `도착`(자리), `이유`(쓸 수 없음) 가운데 하나다. 행마다 조작 여섯이 한 번씩 있고 차례는 `ReplayRow::ALL` 다음 `Operation::ALL`이다(`REPLAY_TABLE`의 차례와 같다).

| 행 | 조작 | 칸 | 근거 |
|---|---|---|---|
| `line` | `continue` | 도착 `next-breakpoint` | 설계 8장(중단점은 그 동작을 보내기 전에 멈춘다), ux 7.1절(F5 계속) |
| `line` | `step-over` | 도착 `past-line` | 설계 8장(Step Over는 창을 포함해 줄 하나를 돈다) |
| `line` | `step-in` | 도착 `past-line` | 설계 8장(Step In은 동작 하나를 나아간다). 안에 자리가 없는 줄이라 들어갈 곳이 없다 |
| `line` | `step-out` | 도착 `past-frame` | 설계 8장(Step Out은 그룹이나 step을 나온다), ux 7절(프레임은 테스트 → 그룹 → step) |
| `line` | `pause` | 이유 `nothing-running` | 설계 8장(계획 재생은 장비 없이 계획 시간으로 위치를 걷는다. 일시 정지는 진행을 명령 사이에서 멈춘다). 재생은 조작 사이에 나아가지 않는다 |
| `line` | `stop` | 도착 `end-replay` | ux 7.1절(Shift-F5 정지). 재생에는 장비도 정리도 없다 |
| `scope` | `continue` | 도착 `next-breakpoint` | 설계 8장, ux 7.1절 |
| `scope` | `step-over` | 도착 `past-line` | 설계 8장(줄 하나(또는 step 하나)를 돈다): `call`이면 그 그룹 전부, `step`이면 그 step 전부 |
| `scope` | `step-in` | 도착 `inside` | 설계 8장(Step In은 그룹 안으로 들어간다) |
| `scope` | `step-out` | 도착 `past-frame` | 설계 8장. `step`과 `call`의 자리는 그것이 선 프레임에 든다(4.2절) |
| `scope` | `pause` | 이유 `nothing-running` | `line`의 `pause`와 같다 |
| `scope` | `stop` | 도착 `end-replay` | ux 7.1절 |
| `end` | `continue` | 이유 `plan-end` | 부록 3 S3-N7 초안 1(계획 끝에서 Continue는 쓸 수 없음(이유)). ux 3절(길이 없으면 이유와 함께 꺼 둔다) |
| `end` | `step-over` | 이유 `plan-end` | 같은 초안. 끝 뒤에 자리가 없다 |
| `end` | `step-in` | 이유 `plan-end` | 같은 초안 |
| `end` | `step-out` | 이유 `plan-end` | 같은 초안 |
| `end` | `pause` | 이유 `nothing-running` | `line`의 `pause`와 같다 |
| `end` | `stop` | 도착 `end-replay` | 같은 초안(Stop은 된다) |
| `stale` | `continue` | 이유 `stale` | 부록 3 S3-N7 초안 4(낡은 재생에서 Stop만 된다). 용어집의 "낡음" |
| `stale` | `step-over` | 이유 `stale` | 같은 초안 |
| `stale` | `step-in` | 이유 `stale` | 같은 초안 |
| `stale` | `step-out` | 이유 `stale` | 같은 초안 |
| `stale` | `pause` | 이유 `stale` | 같은 초안 |
| `stale` | `stop` | 도착 `end-replay` | 같은 초안 |
| `stopped` | `continue` | 이유 `already-ended` | 끝난 재생에는 할 일이 없다. 이유는 끝난 세션의 Stop과 같은 "이미 끝남"이다(S3-C 판정 8절의 6, 11절의 21) |
| `stopped` | `step-over` | 이유 `already-ended` | 같은 판정 |
| `stopped` | `step-in` | 이유 `already-ended` | 같은 판정 |
| `stopped` | `step-out` | 이유 `already-ended` | 같은 판정 |
| `stopped` | `pause` | 이유 `already-ended` | 같은 판정 |
| `stopped` | `stop` | 이유 `already-ended` | 같은 판정(끝난 세션의 Stop은 "이미 끝남"의 답) |

### 5.5 실행 중 조작 표

행은 거울이 마지막으로 본 상태(6절)다. 칸은 `요청`(보낼 요청), `이유`(쓸 수 없음) 가운데 하나다. 요청은 언제나 마지막으로 본 상태의 가드 토큰을 싣는다(6절, `ControlRequest`). 행마다 조작 여섯이 한 번씩 있고 차례는 `LiveState::ALL` 다음 `Operation::ALL`이다(`LIVE_TABLE`의 차례와 같다). 요청은 이 크레이트의 어휘이고 3단계의 제어 메시지가 아니다. 엔진의 디버그 메시지로 옮기는 것은 부르는 쪽이다(5단계, OD-79 (a)).

| 상태 | 조작 | 칸 | 근거 |
|---|---|---|---|
| `running` | `continue` | 이유 `not-halted` | 설계 8장(Continue는 멈춘 실행을 잇는다). 진행 중에는 이을 멈춤이 없다 |
| `running` | `step-over` | 이유 `not-halted` | ux 7.1절(step 키는 정지 중에만 동작한다. 진행 중에는 step을 보내지 않는다) |
| `running` | `step-in` | 이유 `not-halted` | ux 7.1절 |
| `running` | `step-out` | 이유 `not-halted` | ux 7.1절 |
| `running` | `pause` | 요청 `pause` | 설계 8장(일시 정지는 명령 사이에서 걸린다), ux 7.1절(F6, 가드 토큰) |
| `running` | `stop` | 요청 `stop` | ux 7절(정지는 언제나 정리를 거친다), ux 7.1절(가드 토큰) |
| `at-breakpoint` | `continue` | 요청 `continue` | 설계 8장, ux 7.1절(F5, 가드 토큰) |
| `at-breakpoint` | `step-over` | 요청 `step-over` | ux 7.1절(정지 중에만 동작한다), 설계 8장 |
| `at-breakpoint` | `step-in` | 요청 `step-in` | ux 7.1절, 설계 8장 |
| `at-breakpoint` | `step-out` | 요청 `step-out` | ux 7.1절, 설계 8장 |
| `at-breakpoint` | `pause` | 이유 `already-halted` | 설계 8장(일시 정지는 진행을 멈춘다). 이미 멈춰 있다 |
| `at-breakpoint` | `stop` | 요청 `stop` | ux 7절 |
| `paused` | `continue` | 요청 `continue` | 설계 8장, ux 7.1절 |
| `paused` | `step-over` | 요청 `step-over` | ux 7.1절 |
| `paused` | `step-in` | 요청 `step-in` | ux 7.1절 |
| `paused` | `step-out` | 요청 `step-out` | ux 7.1절 |
| `paused` | `pause` | 이유 `already-halted` | 이미 멈춰 있다 |
| `paused` | `stop` | 요청 `stop` | ux 7절 |
| `at-failure` | `continue` | 요청 `continue` | 설계 8장(실패에서 멈추기: 정리 전에 멈춘다). 멈춤이다 |
| `at-failure` | `step-over` | 요청 `step-over` | ux 7.1절(정지 중에만). 엔진이 어디로 가는지는 엔진의 것이다(10절의 4) |
| `at-failure` | `step-in` | 요청 `step-in` | 같다 |
| `at-failure` | `step-out` | 요청 `step-out` | 같다 |
| `at-failure` | `pause` | 이유 `already-halted` | 이미 멈춰 있다 |
| `at-failure` | `stop` | 요청 `stop` | ux 7절 |
| `stop-requested` | `continue` | 이유 `stop-requested` | ux 7절(정지는 언제나 정리를 거친다. 요청됨과 끝남을 구분해 보인다): 요청된 정지는 거두지 않는다 |
| `stop-requested` | `step-over` | 이유 `stop-requested` | 같다 |
| `stop-requested` | `step-in` | 이유 `stop-requested` | 같다 |
| `stop-requested` | `step-out` | 이유 `stop-requested` | 같다 |
| `stop-requested` | `pause` | 이유 `stop-requested` | 같다 |
| `stop-requested` | `stop` | 요청 `stop-skipping-cleanup` | ux 7절(두 번째 Stop은 정리를 건너뛰고 안전 순서로 간다). S3-C 판정 8절의 6(이 크레이트의 어휘로 적는다) |
| `ended` | `continue` | 이유 `already-ended` | 끝난 실행에는 할 일이 없다. 이유는 끝난 세션의 Stop과 같은 "이미 끝남"이다(S3-C 판정 8절의 6, 11절의 21) |
| `ended` | `step-over` | 이유 `already-ended` | 같은 판정 |
| `ended` | `step-in` | 이유 `already-ended` | 같은 판정 |
| `ended` | `step-out` | 이유 `already-ended` | 같은 판정 |
| `ended` | `pause` | 이유 `already-ended` | 같은 판정 |
| `ended` | `stop` | 이유 `already-ended` | 같은 판정(끝난 세션의 Stop은 말없이 무시되지 않고 "이미 끝남"의 답이다) |
| `unknown` | `continue` | 이유 `state-unknown` | 부록 3 S3-N7 초안 2(상태를 모르면 Stop 밖의 조작은 쓸 수 없음) |
| `unknown` | `step-over` | 이유 `state-unknown` | 같은 초안 |
| `unknown` | `step-in` | 이유 `state-unknown` | 같은 초안 |
| `unknown` | `step-out` | 이유 `state-unknown` | 같은 초안 |
| `unknown` | `pause` | 이유 `state-unknown` | 같은 초안 |
| `unknown` | `stop` | 요청 `stop` | ux 7절(정지는 언제나 된다), 같은 초안 |
| `skipping-cleanup` | `continue` | 이유 `stop-requested` | `stop-requested`와 같다: 요청된 정지는 거두지 않는다 |
| `skipping-cleanup` | `step-over` | 이유 `stop-requested` | 같다 |
| `skipping-cleanup` | `step-in` | 이유 `stop-requested` | 같다 |
| `skipping-cleanup` | `step-out` | 이유 `stop-requested` | 같다 |
| `skipping-cleanup` | `pause` | 이유 `stop-requested` | 같다 |
| `skipping-cleanup` | `stop` | 이유 `stop-already-requested` | S3-C 판정 93절의 3: 두 번째 정지가 받아들여진 뒤에는 보낼 정지가 없다. ux 3절(기능으로 가는 길이 없으면 숨기지 않고 이유와 함께 꺼 둔다) |

두 표에서 서는 규칙(ux 7.1절과 부록 3 S3-N7 초안 2):

- step은 멈춤(`at-breakpoint`, `paused`, `at-failure`)에서만 요청이다.
- Continue, Pause, Stop의 요청은 마지막으로 본 상태의 가드 토큰을 싣는다. step의 요청도 싣는다(11절의 4).
- Stop은 `ended`와 `skipping-cleanup` 밖의 모든 상태에서 요청이다. `ended`에서는 `already-ended`, `skipping-cleanup`에서는 `stop-already-requested`다. `stop-requested`의 Stop은 정리를 건너뛰는 정지다.
- 상태를 모르면 Stop 밖의 조작은 쓸 수 없다.
- 재생에서 Pause는 되지 않는다. 낡은 재생에서는 Stop만 되고, 멈춘 재생에서는 아무것도 되지 않는다.

### 5.6 그 밖의 철자

재생 표의 행(`ReplayRow`):

| 철자 | 뜻 |
|---|---|
| `line` | 안에 자리가 없는 노드의 자리 |
| `scope` | `step`이나 `call`의 자리 |
| `end` | 계획 끝 |
| `stale` | 낡은 재생 |
| `stopped` | 멈춘 재생 |

실행 중 조작 표의 행(`LiveState`):

| 철자 | 뜻 |
|---|---|
| `running` | 진행 중 |
| `at-breakpoint` | 중단점에서 멈춤 |
| `paused` | 일시 정지 |
| `at-failure` | 실패에서 멈춤(정리 전) |
| `stop-requested` | 정지 요청됨 |
| `ended` | 끝남 |
| `unknown` | 모름 |
| `skipping-cleanup` | 엔진이 두 번째 정지를 받아들였다: 정리를 건너뛰고 안전 순서로 간다 |

요청(`Request`):

| 철자 | 뜻 |
|---|---|
| `continue` | 멈춘 실행을 잇는다 |
| `step-over` | Step Over |
| `step-in` | Step In |
| `step-out` | Step Out |
| `pause` | 명령 사이에서 멈춘다 |
| `stop` | 정리를 거쳐 끝낸다 |
| `stop-skipping-cleanup` | 두 번째 정지: 정리를 건너뛰고 안전 순서로 간다 |

중단점을 걸 수 없는 이유(`NotSettable`):

| 철자 | 뜻 |
|---|---|
| `not-in-plan` | 계획에 그 줄의 노드, 창, 판정 줄, 테스트가 없고 블록의 머리로 적히지도 않았다(3.2절) |
| `not-selected` | 그 줄의 노드가 이 실행이 고르지 않은 테스트에만 있다(3.2절) |
| `watch` | 테스트 머리의 감시는 독립된 실행 자리가 아니다 |
| `empty-block` | 블록 안에 옮겨 갈 자리 노드가 없다 |

- 한 열거 안의 철자는 서로 다르다. 조작의 철자와 이유의 철자(`Unavailable`, `NotSettable`)는 겹치지 않는다. 요청의 철자가 조작의 철자와 같은 것은 그 조작의 요청이라서다. 행의 `stale`과 이유의 `stale`은 같은 사실(낡은 재생)의 행과 이유다.
- 철자는 소문자 ASCII 낱말을 `-`로 잇는다.

## 6. 실행 중 위치의 거울 (`Live`)

- **입력 어휘.** `LiveInput::State(StateReport { state, token, at })`는 엔진이 알린 실행 상태(여섯), 그 상태에 엔진이 붙인 가드 토큰, 실행 중 위치(실행의 꼴인 단계 참조)다. `LiveInput::NotUnderstood { raw }`는 부르는 쪽이 이 어휘로 옮기지 못한 알림이고 받은 그대로의 글을 지닌다(`AGENTS.md` 2절의 2). `LiveInput::SecondStopAccepted`는 엔진이 요청 `stop-skipping-cleanup`을 받아들였다는 답이다(부르는 쪽이 그 답을 읽었다. S3-C 판정 93절의 3). 엔진은 그 뒤에도 상태 `StopRequested`를 알리므로, 두 정지가 다 받아들여졌다는 것은 이 입력으로만 안다.
- **옮김은 부르는 쪽이다.** 엔진의 디버그 메시지와 기록에서 이 어휘로 옮기는 것은 5단계의 부르는 쪽이다(OD-79 (a)). 3단계에는 디버그 메시지가 없다(ADR 0032 I의 2). 그 메시지가 이 어휘와 맞는다는 것은 그 메시지를 정하는 5단계 계약이 보인다(부록 3 1.6절의 fixture, X-1의 (5)).
- **처음.** `Live::start` 바로 뒤에는 아무것도 보지 않았다: 상태 `unknown`, 토큰 없음, 위치 `NotKnown`.
- **`observe`.** `State`를 받으면 상태가 그 상태, 토큰이 그 토큰(없으면 없음)이 된다. 위치는 `at`이 계획의 자리를 가리키면 `Before(at)`, 가리키지 않으면 `Unplaced(at)`, `at`이 없으면 `NotKnown`이다. 상태가 `Ended`이면 위치는 `End`다. `NotUnderstood`를 받으면 상태가 `unknown`, 위치가 `NotKnown`이 되고 토큰은 마지막으로 본 상태의 것 그대로다. 그 글은 `unread()`가 준다(다음 `State`까지). `SecondStopAccepted`를 받은 뒤에는 `ended` 밖의 상태가 모두 `skipping-cleanup`이다: 받은 때의 상태가 `ended`가 아니면 곧바로, 그 뒤의 `State`(`Ended` 밖)와 `NotUnderstood`에서도 그렇다. 토큰, 위치, `unread()`는 위의 규칙대로 바뀐다. `Ended`를 받으면 `ended`이고, 끝난 거울은 이 입력으로 바뀌지 않는다.
- **자리를 가리키는가.** 단계 참조에서 `iter:` 조각을 뺀 것이 고른 테스트의 자리 노드 하나의 계획 단계 참조이고, `iter:` 조각이 그 노드를 감싼 반복마다 하나씩 그 반복 줄의 경로 바로 뒤에 있고, 회차가 1부터 그 반복의 회차 안(계획이 회차를 알 때)이면 가리킨다. 그 밖(창 안의 관측, 반복 줄, 빠지거나 넘친 회차, 계획에 없는 줄)은 `Unplaced`다: 계획에 위치를 정하지 못한 것을 지어낸 위치로 바꾸지 않는다.
- **원천과 시계.** `Live::start`의 `source`(`Simulated`, `Bench`)가 위치의 원천, `clock`이 `Run(clock)`이다.
- **`request(operation)`.** 실행 중 조작 표의 칸(지금 상태, 조작)이다. `요청 r`이면 `Ok(ControlRequest { request: r, token })`이고 `token`은 마지막으로 본 상태의 가드 토큰이다(그 상태에 없었거나 아무 상태도 보지 않았으면 `None`. Stop은 그래도 요청이다). `이유 why`면 `Err(why)`다.
- **요청은 거울을 바꾸지 않는다.** 거울은 엔진이 알린 것(상태의 알림과 두 번째 정지를 받아들인 답)으로만 바뀐다. 그래서 "두 번째 Stop"은 거울이 `stop-requested`를 본 뒤의 Stop이다. 엔진이 첫 Stop을 알리기 전에 한 번 더 누른 Stop은 다시 `stop`이다. 두 번째 Stop을 보낸 것만으로는 거울이 바뀌지 않고, 엔진이 그것을 받아들인 답(`SecondStopAccepted`) 뒤에 Stop이 `stop-already-requested`가 된다.
- **가드 토큰.** 엔진이 상태마다 붙이는 값이고, 요청이 그것을 실어 엔진이 낡은 요청을 거른다(DEB-2, 설계 8장). 이 크레이트는 그것을 옮기기만 하고 견주거나 줄 세우지 않는다. **디버그 요청의 가드 토큰은 무장 토큰이 아니다. 무장 토큰은 엔진 밖으로 나가지 않는다**(계약 32a).
- **신선도.** 4.3절. 거울의 낡음은 위치를 그린 문서가 바뀌었다는 것이고 실행 중 조작 표를 바꾸지 않는다.

## 7. 보장

1. 조작, 이유, 표의 행과 칸의 철자는 5절의 것이다. 한 열거 안의 철자는 겹치지 않고, 조작의 철자와 이유의 철자도 겹치지 않는다.
2. 두 표는 행 × 조작의 모든 칸을 정확히 한 번 담는다. 칸마다 도착, 요청, 이유 가운데 하나다. `replay_cell`과 `live_cell`은 그 칸이다. 5.4절과 5.5절이 같은 칸에 같은 값을 적는다.
3. ux 7.1절의 규칙과 부록 3 S3-N7 초안 2가 실행 중 조작 표에서 선다(5.5절 끝의 목록).
4. 재생 표: 낡은 재생에서 Stop만 된다. 계획 끝에서 나아가는 조작은 `plan-end`이고 Stop은 된다. 멈춘 재생에서는 모든 조작이 `already-ended`다. 재생에서 Pause는 되지 않는다.
5. 위치를 지어내지 않는다. 계획에 자리가 없는 것은 자리가 되지 않는다(`Unplaced`, `NotKnown`, `NotInPlan`). 회차를 지어내지 않는다(`rounds-unknown`).
6. 반복을 펼치지 않는다. 자리는 노드와 회차다. 한 조작이 짓는 위치 값은 그 도착 하나이고, 한 조작의 일은 회차 수에 비례하지 않는다.
7. 중단점 모음은 넣은 차례이고 같은 줄의 `Set`이 둘이 아니다. 다시 붙이기는 차례를 지키고 잃은 중단점을 버리지 않는다. 잃은 중단점은 원래 줄의 id를 지닌다.
8. 낡음은 되돌아오지 않는다.
9. 모든 함수는 입력만의 함수다. 같은 입력에 같은 답이고 시계, 주소, 맵의 순서에 기대지 않는다. panic하지 않는다.

## 8. 호출자가 가정하면 안 되는 것

- 재생 위치가 실행 위치다. 재생은 계획의 차례만 걷는다. 실행은 판정, 시간, 장비의 답에 따라 실패 뒤 정리로 가고 같은 차례로 걷지 않는다.
- 거울의 상태가 엔진의 상태다. 거울은 마지막으로 본 알림의 것이다. 낡은 요청은 엔진이 토큰으로 거른다.
- `Lost`인 중단점은 지워졌다. 남는다. 사람이 `remove`로 지울 때까지 원래 줄의 id와 함께 있다.
- 재생이 판정을 낸다. 내지 않는다. 재생은 차례만 걷는다.
- `At`의 노드에 실행이 반드시 닿는다. 회차가 0인 반복 안의 노드, 그 실행이 실패 뒤 건너뛰는 노드에는 닿지 않는다.
- `Moved`의 `to`가 사람이 뜻한 줄이다. 3.2절의 규칙이 고른 줄이다.
- `NotInPlan`의 줄에 동작이 없다. 계획에 그 줄의 노드가 없다는 것뿐이다(아무도 부르지 않는 그룹, 건너뛴 테스트).
- 위치 값에 시각이 있다. 없다. 시계 이름만 있다.
- 재생의 "현재"가 계획의 모든 입력이 그대로라는 뜻이다. 부르는 쪽이 알린 바뀜만 안다(4.3절).
- `Unplaced`는 엔진의 잘못이다. 그 단계 참조가 이 계획의 자리가 아니라는 것뿐이다.
- 요청을 지으면 상태가 바뀐다. 거울은 엔진이 알린 것(알림과 두 번째 정지를 받아들인 답)으로만 바뀐다.
- `GuardToken`의 값에 뜻이 있다. 엔진이 견주는 값이고 이 크레이트는 옮기기만 한다.
- 철자가 화면 글이다. 코드 철자다.
- `Debug` 출력의 모양.

## 9. 구현과 시험

- S3-N7이 중단점 해석, 다시 붙이기, 재생, 실행 상태 거울을 구현했다. 조작 표 30칸·42칸의 데이터와 공개 시그니처는 유지했다.
- S7-LANG3이 S3-C 판정 93절의 3대로 실행 중 조작 표에 행 `skipping-cleanup`(칸 여섯, 표는 48칸), 이유 `stop-already-requested`, 거울의 입력 `LiveInput::SecondStopAccepted`를 더했다. 새 값은 `ALL`의 끝에 붙여 앞 값의 판별값과 표의 앞 42칸은 그대로다. `tests/behavior/`의 `after_the_accepted_second_stop_no_stop_is_offered_until_the_run_ends`가 거울을 본다.
- `tests/behavior/`는 세 손 계획에서 재생 표의 모든 칸에 실제로 도달해 조작하고, 실행 중 표의 모든 칸을 보고된 상태와 토큰으로 검사한다. 회차, 위치 원천과 시계, 낡음, 선택과 입력 오류도 검사한다.
- `tests/resolution/`은 동작·창·블록·반복·감시의 중단점, 이동 중 중단점과 회차별 정지, 프레임 경계, 다시 붙이기의 계보와 차례를 검사한다. 여러 옛 줄이 같은 새 줄로 이어지는 대응은 속성 시험으로 확인한다.
- `tests/spelling/`, `tests/tables/`, `tests/document/`, `tests/breakpoints/`, `tests/surface/`는 기존 계약의 철자, 표, 문서 일치, 모음과 공개 표면을 유지한다. 철자 시험에 판정 16절의 두 이유만 더했다.
- 내부 색인은 계획 노드마다 한 항목이다. 반복을 한 번만 저장하고 현재 위치는 노드 번호와 감싼 반복의 회차를 갖는다. 탐색은 현재 반복의 남은 부분과 다음 몸체 한 번을 보고 나머지 `repeat` 회차를 건너뛴다. `for each`는 계획이 명시한 값 목록을 읽으며 반복 회차만큼 위치를 만들지 않는다. 밖으로 나가는 이동도 그 범위 안의 중단점을 먼저 찾는다.
- `tests/behavior/`는 C4p의 백만 회 손 계획으로 시작·걸음·프레임 이탈을 확인한다. `src/walk.rs`의 비용 시험은 별도의 내부 손 노드 색인으로 조사한 노드 수와 색인 크기를 확인한다. 내부 시험은 계획 fixture에 닿지 않는다. 시간 측정이나 타이머는 쓰지 않는다.
- fixture는 `hbs_plan::fixtures`의 손 계획과 C4p의 `runnable_many_cycles`다. 새 크레이트 간 fixture는 없다. 노드 없는 줄의 id는 같은 손 `.hbt`의 글로 만든 `hbs_text::fixtures::document_lf`에서 얻는다.
## 10. 열린 것

계획, 설계, 판정이 정하지 않아 이 계약이 짓지 않은 것이다. 주도 세션이 정하고 S3-N7의 지시가 싣는다.

1. **중단점의 몇 줄: 닫힘.** 판정 16절과 11절 22번대로 구현했다. 반복 머리는 첫 자리로 옮기고 감시와 빈 블록은 각각 이유를 준다. 인자 줄과 `in` 줄은 `not-in-plan`이다.
2. **`setup`·`teardown` 머리의 줄.** 계획 IR이 그 줄을 지니지 않아 부르는 쪽이 `BlockHead`로 알린다(3.2절, 11절의 7). 계획 IR에 그 줄을 더하거나(`hbs_plan`의 계약 변경) 이 크레이트에 `hbs_script` 간선을 더하면(매니페스트) 그 입력이 없어진다.
3. **비교 한도를 넘은 다시 읽기.** 대응이 없을 때 중단점을 어떻게 보일지(예: 다시 붙이지 않은 채 `쓸 수 없음(비교 한도를 넘음)`). 5단계 디버그 화면의 계약이 정한다.
4. **`at-failure`의 step.** 멈춤이므로 요청이다(ux 7.1절의 글자). 엔진이 그 요청에서 어디로 가는지(정리의 첫 줄인지)는 엔진의 디버그 계약(5단계)이 정한다.
5. **큰 반복의 fixture: 닫힘.** S3-C4p의 `runnable_many_cycles`는 백만 회 반복을 손으로 적었다. N7의 비용 시험이 이 계획을 사용한다.

## 11. 계획의 글자보다 더 정한 것 (S3-C4 d)

주도 세션이 수락할 때 본다.

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | 이름: 2절의 모든 타입, 함수, 갈래. `Replay`, `Live`, `reattach`는 계획의 것이고, `Breakpoints`, `Resolution`, `Operation`, `Position`, `Unavailable`, `ControlRequest`도 부록 3 1.6절의 요지를 따랐다. `Source`는 `hbs_schema::Source`와 겹쳐 `PositionSource`로, 요지의 `Location`은 자리, `PlanPoint`는 계획 꼴 단계 참조의 목록(`nodes`)으로 했다 | 지시의 "이름": 계획이 준 이름은 `Replay`, `Live`, `reattach`뿐이다 |
| 2 | 조작과 이유와 표의 철자(5절): 소문자 ASCII 낱말을 `-`로 잇는다 | T-14의 "`hbs_debug` 이유의 코드 철자". `hbs_plan`의 진단 종류(`limit-exceeded`)와 같은 꼴이다 |
| 3 | 재생 표의 행 다섯(`line`, `scope`, `end`, `stale`, `stopped`)과 그 차례(멈춤, 낡음, 자리의 종류). 반복은 자리가 아니고 프레임도 아니다 | 부록 3 1.6절의 3은 "위치 종류마다"만 말한다. 낡음과 멈춤을 행으로 두어야 S3-N7 초안 4(낡은 재생에서 Stop만)와 판정 8절의 6이 표에 선다. 반복을 자리로 두면 회차마다 머리 자리가 생기고 머리 줄의 중단점이 열린 채다(10절의 1). ux 7절의 프레임에 반복이 없다 |
| 4 | 실행 중 조작 표에서 step의 요청도 가드 토큰을 싣는다 | DEB-2는 "요청은 가드 토큰을 실어 보낸다"이고 ux 7.1절은 Continue·Pause·Stop을 이름 짓되 step을 빼지 않는다. step도 그 멈춤에서만 뜻이 있어 낡은 step이 동작하면 안 된다 |
| 5 | 실행 중 조작 표의 셋: `at-failure`에서 step은 요청이다. 멈춤에서 Pause는 `already-halted`다. `stop-requested`에서 Stop 밖은 `stop-requested`다 | ux 7.1절은 step을 멈춤에만 둔다(멈춤이면 보낸다). 일시 정지는 진행을 멈추는 것이다. ux 7절: 정지는 언제나 정리를 거친다 |
| 6 | 상태를 모를 때와 토큰이 없을 때의 Stop: 요청이고 토큰은 `None`일 수 있다 | ux 7절 "정지는 언제나", 부록 3 S3-N7 초안 2. 토큰이 없다고 Stop을 막으면 "언제나"가 서지 않는다 |
| 7 | `setup`·`teardown` 머리는 부르는 쪽이 `BlockHead`로 알린다 | 계획 IR(`PlanTest`, `FileScope`)에 그 줄이 없고 이 크레이트의 간선에 `hbs_script`가 없다(S3-C0의 매니페스트). OD-79 (a): 입력 어휘는 이 크레이트의 것이고 옮김은 부르는 쪽이다. `test`와 `step` 줄은 계획이 지닌다. 다른 길은 10절의 2 |
| 8 | 동작·`start`·`call` 줄 아래의 `within` 줄은 판정 줄처럼 그 창이 붙은 줄로 옮긴다 | 설계 8장은 관측 줄만 말한다. 창은 붙은 줄의 일부이고(설계 6.5절) 창의 머리를 그 안의 줄과 달리 두면 같은 창의 줄들이 다른 답을 받는다 |
| 9 | 고르지 않은 테스트에만 노드가 있는 줄은 `not-selected`다 | 설계 8장의 "그 동작을 보내기 전에 멈춘다"는 그 실행이 그 동작에 닿을 때다. `At`으로 보이면 닿지 않는 중단점을 걸린 것처럼 보인다(정직성 6) |
| 10 | 주석, 빈 줄, 선언 줄은 모두 `not-in-plan`이고 서로 가르지 않는다. `not-selected`와 판정 16절의 `watch`, `empty-block`은 따로다 | 계획만으로 주석과 빈 줄과 선언 줄을 가를 수 없다. 화면이 셋을 갈라 보이려면 그 스크립트를 가진 화면이 한다 |
| 11 | 계획이 모르는 회차는 `rounds-unknown`이고 표의 칸이 아니라 도착 규칙의 답이다 | `AGENTS.md` 2절의 2·6: 모르는 것은 값이다. 횟수가 슬롯인 반복(`hbs_plan` 4.10절의 3)을 재생이 지어내지 않는다 |
| 12 | 이동은 가는 길의 첫 중단점에서 멈추고, 지금 자리의 중단점은 떠나는 것을 막지 않는다 | 설계 8장: 중단점은 그 동작을 보내기 전에 멈춘다. 옛 원천의 시험(12절)과 같다 |
| 13 | 재생에서 Pause는 `nothing-running`이다 | 재생은 조작 사이에 나아가지 않는다(설계 8장의 계획 재생). 옛 원천도 재생의 Pause를 쓸 수 없음으로 두었다 |
| 14 | 신선도의 바탕은 파일마다의 `Revision`이고, 판 밖의 입력은 `BasisChange::Input`으로 부르는 쪽이 알린다 | 용어집의 "낡음": 이전의 판이나 다른 DUT 프로필·벤치·대상. 계획은 여러 파일이고 `Revision`은 버퍼마다다(`hbs_text.md` 2절). 낡음이 되돌아오지 않는 것은 부록 3 1.6절의 2 |
| 15 | 거울의 낡음은 실행 중 조작 표를 바꾸지 않는다 | 실행 중 조작 표의 행은 실행 상태다(부록 3 1.6절의 3). 낡은 요청은 엔진이 토큰으로 거른다 |
| 16 | `GuardToken`은 `u64` 하나를 감싼다 | 그 값의 꼴은 5단계 디버그 메시지가 정한다. 이 크레이트는 옮기기만 하므로 견줄 수 있는 작은 값이면 된다. 그 메시지가 다른 꼴이면 그 계약이 이 타입을 바꾼다(3단계에 부르는 쪽이 없다) |
| 17 | `DebugError`는 2.1절의 네 오류다 | S3-N7에서 구현과 함께 단계 표지를 없앴다 |
| 18 | `Replay`와 `Live`는 공개된 시작 함수로만 만들어진다. 상태 조회는 원래 시그니처를 유지한다 | N 계획 W-2 |
| 19 | 중단점 모음은 넣은 차례와 중복 없음의 계약을 유지한다 | 3.1절 |
| 20 | 다시 붙이기에서 두 `Set`이 같은 새 줄로 가면 하나로 남고, 대응이 같은 옛 줄을 두 번 적으면 오류다 | 줄 비교는 옛 줄 둘을 새 줄 하나에 잇지 않는다(`hbs_text.md` 10.6절). 부르는 쪽이 다른 대응을 지으면 모음의 "중복 없음"을 지키고, 같은 옛 줄의 두 답에서 하나를 고르지 않는다(FB-8) |
| 21 | 멈춘 재생과 끝난 실행에서는 Stop 밖의 조작도 `already-ended`다 | 판정 8절의 6은 끝난 세션의 Stop을 "이미 끝남"의 답으로 정했다. 다른 조작에도 같은 사실(이미 끝났다)이 까닭이라 이유를 따로 짓지 않았다 |
| 22 | 반복 머리는 첫 자리로 옮기고, 감시는 `watch`, 빈 블록은 `empty-block`이다. 고르지 않은 테스트의 줄이면 `not-selected`가 우선한다 | S3-C 판정 16절. 인자 줄과 `in` 줄은 계획에 없으므로 `not-in-plan`이다 |
| 23 | 노드 색인은 재생과 거울이 공유하는 구현이며, 거울의 시작도 알 수 없는 노드 종류를 거부한다 | 위치 없는 것을 지어내지 않음. 오류의 기존 `UnknownNode`를 쓴다 |
| 24 | 알려진 선언 기본값 정수도 반복 횟수로 읽는다. 반복 횟수의 슬롯은 감싼 `for each`의 값만 읽는다 | `PlanValue::Default`는 선언이 제공한 값이며 추정값이 아니다 |
| 25 | 첫 자리 탐색부터 회차를 모르면 위치는 `NotKnown`으로 남고 진행 조작은 `rounds-unknown`이다. Stop은 위치를 바꾸지 않고 재생을 끝낸다 | 자리가 없음을 뜻하는 `End`나 임의 회차를 만들지 않음. `line` 행의 도착 규칙에서 거부한다 |

## 12. 읽은 옛 원천

지시가 허락한 원료로 `legacy/crates/hbs_debug`의 `src/model.rs`, `src/live_model.rs`, `src/live.rs`(앞부분), `tests/contract.rs`(조작 행렬의 시험, 낡음의 시험)를 읽었다. 건진 것은 생각뿐이다: 위치의 종류 × 조작의 행렬과 그 시험, 낡음이 붙어 살고 되돌리기로 돌아온 같은 글도 낡음인 것, 낡은 재생에서 Stop이 되는 것, 재생의 Pause가 쓸 수 없는 것, 위치 없는 것을 지어내지 않는 것, 중단점의 넣은 차례와 중복 없음, 지금 자리의 중단점이 떠나는 것을 막지 않는 것. 코드와 옛 어휘(행, 칸, 실행 도구의 낱말)는 옮기지 않았다(NM-1, `tools/policy/names.json`).

실행 디버거는 정리 본문과 정리 머리에 중단점을 걸지 않는다. 위치 해석이 가리킨 노드가 모두 정리 범위면 표식에는 정리 줄이라 멈출 수 없다는 이유가 붙는다. 잃은 줄, 해석 또는 엔진 확인을 기다리는 줄, 걸 수 없는 줄은 각각 다른 모양이다.

## SLOT-N1 · 창의 순서 기대 (판정 J177, ADR 0067)

창의 항목 `WindowEntry::Ordered`(순서 기대)의 줄마다 창의 다른 줄처럼 중단점 자리를 둔다(`index.rs`). 슬롯이 든 계획은 SLOT-N1 때 계획기가 `not-in-this-stage`로 거부했고, SLOT-N2가 그 거부를 없앴다: 디버그 실행도 슬롯을 돌린다. 슬롯이 열린 동안의 멈춤은 창 안의 멈춤과 같다(`hbs_engine.md`의 「SLOT-C」의 「일시 정지」, 시험 `hbs_engine`의 `tests/slots`의 `a_pause_in_a_slot_leaves_its_lines_paused_and_the_next_slot_after_the_pause`).

## 꾸러미 UXR-RUN · 계획 재생의 입구 (계약 변경 UXR-C2, ADR 0071의 결정 1)

- 디버그 키(F5, F6, F10, F11, Shift-F11)는 새 계획 재생을 열지 않는다. 재생을 여는 것은 명령 `디버그: 계획 재생` / `Debug: Plan replay`(`hbstudio.debug.plan_replay`, 메뉴 Debug와 팔레트)뿐이고, 활성 `.hbt` 탭의 재생을 첫 자리에 연다(4.2절의 재생 그대로). 열린 재생은 지금처럼 디버그 키로 걷는다(차례: 진행 중인 실행 → 결과 패널 포커스의 기록 → 패널의 재생). 걸을 것이 없으면 디버그 키는 `쓸 수 없음(현재 디버그 위치에서 할 수 없는 동작)`을 알린다.
- F5는 걸을 것이 없으면 계속이 아니라 `디버그: 디버그 시작`이다(`hbstudio.md`의 「꾸러미 UXR-RUN」). AI 조작 `replay_plan`의 판단은 `디버그: 계획 재생`의 판단이다.

## 계약 변경 UXR-C4 · 꺼 둔 중단점, 걸을 것의 차례 (ADR 0072의 결정 2)

- **상태.** 구현했다: 꺼 둔 중단점은 꾸러미 UXR-W3M(묶음 M, 아래 「꾸러미 UXR-W3M」), 걸을 것의 차례는 꾸러미 UXR-W3K(묶음 K)다. 이 크레이트는 3단계 엔진 꾸러미와 겹치지 않는다.

### 꺼 둔 중단점 (3.1절, 3.2절, 3.3절을 넓힌다)

```rust
pub enum Breakpoint { Set(LineId), Off(LineId), Lost(LineId) }                       // Off: 걸려 있고 꺼 둔 것
impl Breakpoints {
    pub fn is_on(&self, line: LineId) -> bool;                                        // 그 줄에 Set이 있는가
    pub fn set_enabled(&mut self, line: LineId, on: bool) -> bool;                    // 그 자리에서 Set ↔ Off
}
pub enum Resolution { /* 앞의 넷 */ Off }                                              // 꺼 둔 중단점: 풀지 않는다
```

- `Off(line)`은 그 줄에 걸려 있고 사람이 꺼 둔 중단점이다. 지운 것이 아니다: 모음에 남고 차례를 지킨다. 한 줄의 중단점은 여전히 하나다: 같은 줄에 `Set`과 `Off`가 함께 있지 않다.
- `contains(line)`은 그 줄에 `Set`이나 `Off`가 있는가다. `is_on(line)`은 `Set`이 있는가다.
- `set(line)`: 그 줄에 아무것도 없으면 끝에 `Set`을 넣고 `true`, `Set`이 있으면 `false`, `Off`가 있으면 그 자리에서 `Set`으로 바꾸고 `true`다.
- `clear(line)`: 그 줄의 `Set`이나 `Off`를 빼고 `true`, 없으면 `false`다.
- `set_enabled(line, on)`: 그 줄의 항목을 그 자리에서 `on`이면 `Set`, 아니면 `Off`로 바꾼다. 바뀌었으면 `true`, 그 줄에 항목이 없거나 이미 그 상태면 `false`다. `Lost`는 켜고 끄지 않는다(그 id는 다른 계보의 것이다).
- **풀기.** `resolve_breakpoints`는 `Off` 항목에 `Resolution::Off`를 답한다. 노드가 없다: 꺼 둔 중단점은 어디서도 멈추지 않는다. 그 줄이 걸 수 없는 줄인지도 풀지 않는다(켜면 그때 풀린다). `Replay::start`는 `Off`를 중단점 자리로 삼지 않고, 부르는 쪽은 디버그 시작에 보낼 노드에 `Off`의 것을 넣지 않는다(`start_at_nodes`의 입력도 같다).
- **다시 붙이기.** `reattach`는 `Off(old)`를 대응이 있으면 `Off(new)`, 없으면 `Lost(old)`로 옮긴다. 두 항목이 같은 새 줄로 가면 먼저 온 것 하나가 남는다(3.3절 그대로. 남는 것이 `Off`이면 그 줄은 꺼 둔 채다).
- **철자와 낱말.** 화면의 낱말은 `ux.md` 3절의 「물결 3의 낱말」 `중단점 꺼 둠` / `Breakpoint off`다. 이 크레이트는 낱말을 짓지 않는다.
- **보장(7절의 7을 넓힌다).** 모음은 넣은 차례이고 한 줄에 `Set`이나 `Off`가 하나다. 켜고 끄기는 차례를 바꾸지 않는다.

### 프로젝트 단위의 유지는 부르는 쪽의 일이다

- 모음은 지금처럼 문서 하나의 것이고 부르는 쪽이 갖는다(3.1절). 문서를 닫아도, 앱을 다시 띄워도 중단점이 남는 것은 작업공간이 프로젝트의 UI 상태에 저장하고 되살리기 때문이다(`ux.md` 7.2절, `hbs_workspace`의 계약 변경). 이 크레이트는 저장의 꼴을 모른다.
- 되살릴 때 부르는 쪽이 저장한 (줄 번호, 그 줄의 글)을 버퍼의 `LineId`로 옮긴다. 저장한 번호의 줄이 저장한 글과 같을 때만 옮기고(`ux.md` 7.2절의 엄격한 규칙), 그 줄에 `set`이나 `set_enabled(…, false)`로 넣는다. 옮기지 못한 것은 이 모음에 넣지 않는다: 그것에는 이 버퍼의 어느 계보의 `LineId`도 없어 `Lost(LineId)`로 지을 수 없다. 부르는 쪽이 저장한 줄 번호와 글과 함께 따로 지니고 화면이 같은 낱말 `중단점 위치 잃음`으로 보인다.
- 문서가 열려 있지 않은 입력 파일의 중단점을 디버그 실행과 계획 재생이 쓰는 것(`ux.md` 7.2절)도 부르는 쪽의 일이다: 그 파일을 버퍼 없이 읽어 같은 규칙으로 줄을 찾고, 그 줄의 노드를 `resolve_breakpoints`(문서와 모음을 지어)나 제 길로 풀어 `start_at_nodes`와 디버그 시작에 준다. 이 크레이트의 표면은 그것을 위해 바뀌지 않는다.

### 걸을 것의 차례

- 디버그 조작이 무엇을 걷는지는 화면의 계약이다(`ux.md` 7.1절, 7.2절). 계약 변경 UXR-C4가 차례의 둘째를 "결과 패널에 포커스가 있을 때의 기록"에서 "열린 기록 걷기"로 바꿨다: 진행 중인 실행 → 열린 기록 걷기 → 열린 계획 재생. 걷기와 재생은 함께 열려 있지 않다.
- 이 크레이트의 두 표(5.4절, 5.5절), 재생(`Replay`), 위치 값(`Position`, 원천 `Record`)은 그대로다. 기록 걷기는 지금처럼 결과 쪽 모델이 지닌다.

### 시험 (구현 꾸러미)

- `tests/breakpoints/`: `Off`의 넣기·켜기·끄기·지우기와 차례, 한 줄에 하나, `Lost`는 켜지지 않음. 속성 시험: 임의의 켜고 끄기 뒤에도 차례와 줄마다 하나가 선다.
- `tests/resolution/`: `Off`는 `Resolution::Off`이고 재생이 그 줄에 서지 않는다. 켠 뒤에는 같은 줄의 `At`이나 `Moved`다. 다시 붙이기가 `Off`를 `Off`로 옮긴다.

## 꾸러미 UXR-W3K: 걸을 것의 차례의 구현 (ADR 0072의 묶음 K)

- 「계약 변경 UXR-C4」의 「걸을 것의 차례」는 조립이 구현했다(`hbstudio.md`의 「꾸러미 UXR-W3K」): 진행 중인 실행 → 열린 기록 걷기(포커스와 상관없이) 또는 결과 보기에 포커스가 있을 때의 기록(그 조작이 걷기를 연다) → 열린 계획 재생. 걷기와 재생은 함께 열려 있지 않다. 이 크레이트의 표면과 두 표는 바뀌지 않았다. 꺼 둔 중단점(묶음 M)은 꾸러미 UXR-W3M이 구현했다.

## 꾸러미 UXR-W3M: 꺼 둔 중단점의 구현 (ADR 0072의 묶음 M)

- 「계약 변경 UXR-C4」의 「꺼 둔 중단점」을 그 글대로 구현했다(`breakpoint.rs`): `Breakpoint::Off`, `Breakpoints::is_on`, `Breakpoints::set_enabled`, `Resolution::Off`. `contains`는 `Set`과 `Off`를 보고, `set`은 `Off`를 그 자리에서 켜고, `clear`는 `Off`도 뺀다. `resolve_breakpoints`는 `Off`를 풀지 않고(`Resolution::Off`), `Replay::start`는 그 줄에 서지 않는다. `reattach`는 `Off`를 `Off`로 옮기고 대응이 없으면 `Lost`다. 두 항목이 같은 새 줄로 가면 먼저 온 것이 남는다(그것이 `Off`면 꺼 둔 채).
- 두 표, 재생, 거울, 철자는 바뀌지 않았다.
- **프로젝트 단위의 유지**는 부르는 쪽의 일 그대로다(`hbs_workspace.md`의 「꾸러미 UXR-W3M」): 작업공간이 문서를 닫을 때 (줄 번호, 그 줄의 글, 켬·끔)을 지니고 다시 열 때 엄격한 규칙으로 `set`과 `set_enabled`로 넣는다. 닫힌 입력 파일의 중단점은 작업공간이 디스크의 글에 같은 규칙으로 붙여 모음을 짓고 `resolve_breakpoints`로 푼다.
- **시험.** `tests/breakpoints/`: 꺼도 그 자리에 남음(`turning_off_keeps_the_breakpoint_in_its_place`), `set`이 `Off`를 켜고 `clear`가 `Off`를 뺌, `Lost`는 켜고 끄지 않음, 속성 시험 `any_toggling_keeps_the_order_and_one_entry_per_line`(임의의 넣기·지우기·켜고 끄기 뒤에 단순 모형과 같은 차례, 줄마다 하나). `tests/resolution/`: `Off`는 `Resolution::Off`이고 재생이 그 줄에 서지 않으며 켠 뒤에는 새로 건 것과 같이 풀림(`an_off_breakpoint_resolves_to_off_and_a_replay_does_not_stop_there`), 다시 붙이기가 `Off`를 `Off`로 옮김(`reattaching_keeps_an_off_breakpoint_off`).