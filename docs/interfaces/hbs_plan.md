# 접점 43: 계획 IR의 부분집합 (`hbs_plan`)

계약 43의 설명 문서다. 코드와 fixture는 `crates/hbs_plan/`에 있다. 계획이 가리키는 시험 파일과 그 다이제스트는 계약 15(`hbs_script.md` 12절)의 것이다.

- 크레이트: `hbs_plan`. 순수 계층의 넷째 층이다. `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`에 의존한다. 허가된 예외는 없다. 시험에서만 `proptest`를 쓴다.
- 하는 일: 해석된 `.hbt` 하나(`Script`)를 레지스트리의 타입과 DUT 프로필의 역할과 한계에 묶어, 엔진이 돌릴 결정적인 계획(`Plan`)과 그 진단을 낸다. 실행 전 점검(`into_runnable`)으로 돌릴 수 있는 계획만 `RunnablePlan`이 된다.
- 하지 않는 일: 파일을 읽지 않고, 글을 해석하지 않고(`hbs_script`), 다이제스트를 계산하지 않는다(`hbs_files`). 장비를 부르지 않는다. 계획은 허가가 아니다: 엔진의 가드가 부를 때마다 선언(레지스트리와 DUT 프로필)을 읽어 정한다(계약 21).
- 상태: 구현되었다(구현 꾸러미 S1-8, ACC-1.10의 계획 부분). 2절의 표면은 모두 3~6절대로 동작한다. "이 단계에 없음"을 돌려주는 갈래는 없다.
- 1단계는 계획 2.2절의 부분집합만 받는다. 부분집합 밖의 줄은 노드가 되지 않고 진단 하나를 받으며, 그런 계획은 돌지 않는다. 줄을 빼고 나머지를 돌리는 일은 없다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 테스트는 역할만 부르고 DUT 프로필이 묶는다. 결합 층은 타입과 프로필을 보고 인자를 묶는다 | 설계 2장, 6.9절의 세 층 |
| 줄마다의 의미와 문맥(본문, `setup`, `teardown`) | 설계 6.6절 |
| 창의 구간, `always`가 보내는 순간부터 판정한다는 것 | 설계 6.5절 |
| 한계는 거부하고 깎지 않는다. 정격 하한 미만은 허용하고 적는다 | 설계 7장. `architecture/quality-rules.md` HB-12 |
| 결정적인 계획, 단계 참조, 원천 위치 | 설계 2장("단계 참조"), 6.10절. 불변식 I3 |
| 크레이트의 몫: 결합, 바이트 범위의 진단, 계획 IR | 설계 11장 |
| 선언한 대로만 안다. 없는 것은 기본값으로 채우지 않는다 | 설계 1장. ADR 0021 |
| 공개 표면, 부분집합, 진단 종류, fixture의 목록 | 꾸러미 S1-C 계획 2.2절, 3.5절, 계약 43, 5장 |
| 두 major의 맨 이름은 모호함(OD-25), 종류 이름은 계약 저자가 정한다(OD-27), 전원만 넣는 줄의 검사는 나중(OD-43), 창 안 판정의 표본 뽑기(OD-12) | 꾸러미 S1-C의 결정 |
| 조건 문법과 `.hbt` 문맥이 받는 피연산자 | `hbs_script.md` 6절. 계획 2.4절 |
| 한계의 묶음(`DutProfile::limit`) | `hbs_bench.md` 3절 |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 13절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 9절 53, 12절).

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Name`, `TypeId`, `EffectClass`, `Nanos`, `Value`, `LimitNote`, `StepRef`, `Digest`, `Diagnostic`은 `hbs_schema`의 것, `LineId`, `ByteRange`, `TextDocument`는 `hbs_text`의 것, `Script`, `CompareOp`는 `hbs_script`의 것, `Registry`는 `hbs_catalog`의 것, `DutProfile`은 `hbs_bench`의 것이다. 이 크레이트는 다시 내보내지 않는다.

```rust
pub struct SourceMap { pub line: LineId, pub range: ByteRange }                        // + Copy
pub struct PlanInput<'a> { pub document: &'a TextDocument, pub script: &'a Script, pub file: &'a Digest,
    pub registry: &'a Registry, pub dut: &'a DutProfile }                             // Clone, Copy, Debug
pub fn build(input: &PlanInput<'_>) -> Plan;

pub struct Plan { /* 비공개: roles, tests, diagnostics */ }
impl Plan {
    pub fn roles(&self) -> &[PlanRole];
    pub fn tests(&self) -> &[PlanTest];
    pub fn diagnostics(&self) -> &[Diagnostic];
    pub fn into_runnable(self) -> Result<RunnablePlan, Plan>;
}
pub struct RunnablePlan { /* 비공개 */ }
impl RunnablePlan { pub fn plan(&self) -> &Plan; }

pub struct PlanRole { pub role: Name, pub type_id: TypeId, pub safe: PlanSafe }
pub struct PlanSafe { pub verb: Name, pub effect: EffectClass, pub confirm: Observation }
pub struct PlanTest { pub step: StepRef, pub source: SourceMap, pub title: String,
    pub setup: Vec<PlanNode>, pub body: Vec<PlanNode>, pub teardown: Vec<PlanNode> }
pub struct PlanNode { pub step: StepRef, pub source: SourceMap, pub kind: PlanNodeKind }
#[non_exhaustive] pub enum PlanNodeKind { Invoke(Invoke), Wait { duration: Nanos }, Check(Observation) }
pub struct Invoke { pub role: Name, pub verb: Name, pub args: Vec<(Name, Value)>, pub below_min: Vec<LimitNote>,
    pub window: Option<PlanWindow> }
pub struct PlanWindow { pub step: StepRef, pub source: SourceMap, pub length: Nanos, pub observers: Vec<Observer> }
pub enum ObserveMode { Expect, Always }                                                // + Copy
pub struct Observer { pub step: StepRef, pub source: SourceMap, pub mode: ObserveMode, pub observation: Observation }
pub struct Observation { pub role: Name, pub reading: Name, pub field: Name, pub poll_period: Nanos, pub test: PlanTestExpr }
pub enum PlanTestExpr { Compare { op: CompareOp, value: Value }, InRange { low: Value, high: Value } }

pub enum PlanKind { RoleUndeclared, RoleTypeMismatch, RoleDuplicate, RoleUnknown, Unresolved, TypeAmbiguous,
    GroupMissing, PrimaryUndeclared, ArgUnknown, ArgMissing, ArgDuplicate, UnitMissing, UnitUnknown,
    DimensionMismatch, ValueType, LimitExceeded, LimitNegative, LimitUnbound, FieldUnknown, OperandNotAllowed,
    EqNeedsTolerance, WindowFromSend, AlwaysNeedsWindow, EmptyWindow, DurationNotWholeNs,
    NotSupportedYet }                                                                  // + Copy
impl PlanKind { pub fn as_str(&self) -> &'static str; }
```

- `PlanKind::NotSupportedYet`은 단계의 끝까지 남는다(계획 C-7). 철자는 `hbs_script`의 같은 갈래와 같다.
- `Plan`의 필드는 비공개다. 계획을 부분에서 짓거나 고치는 공개 함수는 없다. 계획을 짓는 것은 `build`와 `fixtures`뿐이다.
- 이 계약의 타입에는 `Display` 구현이 없다. 진단의 `message`는 그 진단을 낸 크레이트의 것이다: 결합의 진단은 이 크레이트가, 그대로 옮겨 오는 스크립트의 진단은 `hbs_script`가 쓴다. 그 글은 계약이 아니다(4.9절, 8절). `hbs_cli.md`(계약 21)는 진단 줄의 꼴과 명령줄 자신의 오류 글만 가진다.

## 3. 계획 IR

| 타입 | 뜻 | 불변식(`build`가 낸 값에서) |
|---|---|---|
| `SourceMap` | 노드가 온 줄: 계획을 지은 문서 스냅샷의 줄 id와 범위 | 범위는 그 줄의 스크립트 노드 범위(`Node::range`: 들여쓰기와 뒤 주석을 뺀 줄 내용)다. 그 스냅샷에서만 뜻이 있다(I3) |
| `Plan` | 파일 하나의 결정적 낮춤 | 역할은 `uses` 줄의 순서, 테스트는 파일의 순서, 진단은 범위 시작의 순서(4.9절). 순서가 정해지지 않은 맵이 없다 |
| `RunnablePlan` | 사전 점검을 지난 계획 | 진단 가운데 심각도가 `error`나 `unresolved`인 것이 없다 |
| `PlanRole` | `uses` 줄 하나를 레지스트리의 타입과 DUT 프로필의 역할에 묶은 것 | `type_id`는 레지스트리에서 찾은 타입의 id다 |
| `PlanSafe` | 그 타입의 `safe`를 이 역할에 낮춘 것 | `verb`는 타입의 `safe.verb`, `effect`는 그 동작의 효과 등급, `confirm`은 `safe.confirm` 조건을 이 역할의 관측으로 낮춘 것이다. 엔진은 안전 동작이나 확인 읽기를 이름에서 짐작하지 않는다 |
| `PlanTest` | 테스트 하나 | `step`과 `source`는 `test` 줄의 것이다. `title`은 쓴 그대로 줄 끝까지다. 세 목록은 그 구획의 노드를 줄 순서로 담는다 |
| `PlanNode` | 실행되는 줄 하나 | `step`과 `source`는 그 줄의 것이다 |
| `PlanNodeKind` | `Invoke`(동작 줄), `Wait`(`wait D`), `Check`(창 밖의 `expect`) | `#[non_exhaustive]`: 계약 25가 넓힌다 |
| `Invoke` | 동작 하나, 쓴 대로 묶은 것 | `args`는 줄에 쓴 순서이고 값은 쓴 그대로다(`12V`는 `12 V`, 단위를 바꾸지 않는다). `below_min`은 정적 점검이 본 하한 미만이다(표시용. 가드는 따로 계산한다). `window`는 그 줄 아래의 `within` |
| `PlanWindow` | 동작 아래 `within` 줄이 연 창 | `step`과 `source`는 `within` 줄의 것, `length`는 ns, `observers`는 판정 줄을 줄 순서로 |
| `Observer` | 창 안의 판정 줄 하나 | `step`과 `source`는 그 판정 줄의 것 |
| `Observation` | 무엇을 읽고 어떻게 판정하나 | `field`는 읽기의 필드다. 값 하나짜리 읽기는 읽기 자신의 이름을 필드로 가진다. `poll_period`는 그 읽기가 선언한 주기다 |
| `PlanTestExpr` | 판정의 꼴 | 피연산자는 쓴 그대로의 값이다. 단위를 바꾸지 않는다 |

- 단계 참조(`StepRef`)는 `input`이 `PlanInput::file`, `line`이 1부터 센 물리 줄, `path`가 `file`, `test:<k>`(그 파일에서 k번째 테스트), 그리고 `setup`이나 `teardown`이다. 본문의 줄에는 셋째 마디가 없다(설계 14장). 창과 판정 줄의 경로는 그 동작 줄의 경로다.
- 기록의 줄은 계획의 단계 참조를 그대로 쓴다(`hbs_record.md` 4절): 테스트의 `enter`와 `leave`는 `PlanTest::step`, 동작 줄과 그 사전 조건 읽기는 그 `Invoke` 노드의 `step`, 창의 표본 읽기와 판정 줄은 `Observer::step`, 창 밖 `expect`의 읽기와 판정은 `Check` 노드의 `step`, `wait`는 `Wait` 노드의 `step`이다.

## 4. 결합 `build`

### 4.1 역할

- `uses TYPE ROLE [needs G..]` 줄마다 역할 하나를 묶는다. DUT 프로필에 그 역할이 없으면 `role-undeclared`, 프로필이 준 타입 이름이 `uses`의 타입 이름과 다르면 `role-type-mismatch`, 레지스트리가 그 이름을 모르면 `unresolved`, 그 이름의 major가 둘 이상이면 `type-ambiguous`(OD-25), `needs`의 그룹이 타입에 없으면 그룹마다 `group-missing`이다(1단계 타입에는 그룹이 없다). 같은 역할의 둘째 `uses` 줄은 `role-duplicate`이다.
- 묶이지 않은 역할에는 `PlanRole`이 없다. 그 역할을 부르는 줄은 노드가 되지 않고 따로 진단을 받지 않는다: `uses` 줄의 진단 하나가 그 줄들을 대신한다.
- `PlanSafe`: 타입의 `safe.verb`가 `verb`, 그 동작의 효과 등급이 `effect`다. `safe.confirm`(왼쪽이 맨 이름인 조건)은 4.4절과 같은 방법으로 이 역할의 `Observation`이 된다.

### 4.2 테스트와 구획

- `test` 줄마다 `PlanTest` 하나. 테스트 범위의 `setup`, 본문, `teardown`의 줄이 각 목록이 된다.
- 파일 범위의 `setup`, `teardown`은 `not-supported-yet`(범위: 그 줄의 노드 범위)이다.
- `about`과 `hbt` 줄은 노드가 되지 않는다. 스크립트가 `Broken`, `Uninterpreted`로 둔 줄은 노드가 되지 않고 진단을 새로 받지 않는다: 스크립트의 진단이 그대로 계획에 온다.
- **뒤 계약의 꼴(꾸러미 S2-C 계획 W-4).** 이 크레이트가 아직 계획하지 않는 꼴은, 해석기가 그것을 무엇으로 두든 결합의 `not-supported-yet`을 받는다. 1단계 해석기는 그 꼴을 `Unsupported` 줄이나 `ValueExpr::Unsupported` 값으로 두고 자기 진단을 내며(그 진단은 4.9절대로 그대로 온다), 전체 문법의 해석기(S2-N4a)는 그 꼴을 타입으로 읽는다. 계획의 답은 둘 다 같다.
  - 줄: 스크립트가 `Unsupported`로 둔 줄과 그 자리가 받지 않는 타입 있는 줄(계약 22의 새 줄 종류, 벤더 동작 `ROLE.VENDOR.VERB`, `for D`가 있는 `expect`, 창 안에서 `for D`가 있는 `always`. 창 밖의 `always`는 `for D`가 있어도 4.4절의 `always-needs-window`다)은 노드가 되지 않고, 그 줄의 노드 범위에 `not-supported-yet` 하나를 받는다. 그 아래의 줄은 묶지 않고 진단도 내지 않는다. 파일 깊이의 줄도 같다(점이 든 타입 이름의 `uses` 줄도. 13절의 25).
  - 조건: 왼쪽이 인자 없는 `역할.읽기[.필드]`나 맨 이름이고, 시험이 비교나 범위이며, 값이 수, 양, 낱말인 조건만 4.4절대로 묶는다. 그 밖의 조건(읽기의 인자, `call`이나 `$`인 원천, 원천만 쓴 조건, `contains`, `matches`, 셋이 아닌 값)은 그 줄의 다른 어떤 진단보다 먼저 그 줄의 노드 범위에 `not-supported-yet` 하나다. 그래서 `expect main.voltage == 12 V +- 1 V`는 `eq-needs-tolerance`가 아니라 그 줄의 `not-supported-yet`이다.
  - 값: 수, 양, 낱말이 아닌 값(문자열, 허용 오차 `+-`, `0x`·`0b` 수, 바이트, `$` 참조 같은 것)은 동작의 인자와 `wait`·`within`의 길이에서 그 값의 범위에 `not-supported-yet`이다. 묶이지 않은 값이므로 동작 줄과 `wait` 줄은 노드가 없고(4.7절), `within`은 창이 없다(13절의 19).
- 테스트가 하나도 없는 파일은 테스트가 없는 계획이다. 진단이 없으면 돌 수 있다.

### 4.3 동작 줄

- 역할이 이 파일의 `uses`에 없으면 `role-unknown`(범위: 역할 토큰).
- 동작이 그 역할의 타입에 없으면 `unresolved`(범위: 동작 이름 토큰. 심각도 `unresolved`).
- 이름 없는 맨 앞 값이 있는데 동작이 맨 앞 인자를 선언하지 않으면 `primary-undeclared`(범위: 그 값). 1단계 타입은 맨 앞 인자를 선언하지 않는다.
- 인자는 이름으로 묶는다. 선언에 없는 이름은 `arg-unknown`(범위: 인자 이름), 같은 이름 두 번은 둘째의 `arg-duplicate`(범위: 둘째 인자 이름), 필수 인자가 없으면 빠진 인자마다 `arg-missing`(범위: `ROLE.VERB` 토큰, 곧 역할의 시작부터 동작 이름의 끝까지). 기본값은 없다.
- 값과 타입: 양을 선언한 인자에 단위 없는 수는 `unit-missing`, 단위 표에 없는 단위 낱말은 `unit-unknown`(범위: 단위 낱말), 다른 차원의 양은 `dimension-mismatch`, 그 밖에 맞지 않는 값(양 자리의 낱말, 열거에 없는 낱말 등)은 `value-type`(범위: 값 토큰).
- 한계: `limit`이 붙은 인자의 값을 역할의 묶음(`DutProfile::limit(역할, 종류)`)에 댄다. 최대를 넘으면 `limit-exceeded`(범위: 값 토큰, 데이터: `LimitNote { limit: <묶음의 origin>, limit_kind, bound: <최대>, got: <쓴 값>, from: "arg:<인자 이름>" }`). 0보다 작으면 `limit-negative`(범위: 값 토큰, 데이터 없음). 최소 아래는 허용하고 `Invoke::below_min`에 `LimitNote { limit: <min_origin>, bound: <최소>, .. }`를 적는다. 역할에 그 한계 종류의 묶음이 없으면 `limit-unbound`(범위: `ROLE.VERB` 토큰)다(ADR 0021). 비교는 `Quantity::compare`로 한다. 한 값의 한계 판단은 가드의 규칙(`hbs_engine.md` 6.1절)과 같은 차례로 하나만 낸다: 견줄 수 없음, 0보다 작음, 최대 초과, 최소 아래. 거부되는 값(음수, 초과)에는 `below_min`을 붙이지 않는다. 묶인 값이 묶음과 견줄 수 없으면(기준 단위로 바꾸면 `Inexact`나 `Overflow`인 양, 한계 종류와 다른 차원의 인자, 양이 아닌 값에 붙은 한계) 그 값에 `dimension-mismatch`나 `value-type`(범위: 값 토큰)을 내고 그 줄은 노드가 없다(13절의 17).
- `requires_fresh`: 동작이 사전 조건으로 읽는 읽기의 필드 가운데 `limit`이 붙은 필드마다, 역할에 그 한계 종류의 묶음이 없으면 `limit-unbound`(범위: `ROLE.VERB` 토큰). `requires_fresh`가 타입에 없는 읽기를 가리키면(손으로 지은 타입) `unresolved`(범위: `ROLE.VERB` 토큰)이고 노드가 없다(13절의 17). 되읽은 값과 한계의 비교는 실행 때 가드가 한다. 그래서 `on`의 `below_min`은 계획에서 언제나 비어 있다.
- 줄이 다 묶였을 때만 `Invoke` 노드가 생긴다(4.7절).

### 4.4 창과 판정 줄

- 동작 줄 아래 블록 자리의 첫 `within D`(지연과 `full`이 없는 것)가 그 노드의 창이다. `length`는 D를 ns로 바꾼 값이다. 둘째 `within`, 지연이나 `full`이 있는 `within`, 동작 아래가 아닌 자리의 `within`은 `not-supported-yet`(범위: 그 줄의 노드 범위. 설계 6.5절은 받지만 여러 창의 순서와 겹침은 계약 25가 가져온다).
- 판정 줄이 없는 `within`은 `empty-window`(범위: `within` 줄의 노드 범위).
- 창 안의 `expect C`와 `always C`는 `Observer`다. 왼쪽은 `role.reading[.field]`이어야 한다. 맨 이름은 `operand-not-allowed`(범위: 그 이름. 계획 2.4절). 역할이 없으면 `role-unknown`, 읽기가 타입에 없으면 `unresolved`(범위: 읽기 이름. 심각도 `unresolved`), 필드가 그 읽기에 없으면 `field-unknown`(범위: 필드 이름). 필드를 쓰지 않으면 값 하나짜리 읽기여야 하고, 필드가 여럿인 읽기를 필드 없이 쓰면 `field-unknown`(범위: 읽기 이름)이다.
- 조건의 값은 그 필드의 타입으로 묶는다(4.3절의 값 진단과 같다). 양에 `==`나 `!=`는 `eq-needs-tolerance`(범위: 연산자. 허용 오차 `+-`는 계약 22).
- 창 안의 `always`마다 경고 `window-from-send`(범위: 키워드 `always`)를 하나 낸다: 지연 없는 창의 `always`는 보내는 순간부터 판정한다(설계 6.5절). 경고는 계획을 멈추지 않는다.
- 창 밖의 `always`는 `always-needs-window`(범위: 키워드 `always`).
- `Observation`은 `role`, `reading`, `field`(쓰지 않았으면 읽기 이름), 읽기의 `poll_period`, 그리고 `Compare { op, value }`나 `InRange { low, high }`(값은 쓴 그대로)다.

### 4.5 창 밖의 `expect`

창 밖의 `expect C`는 `Check(Observation)` 노드다(설계 6.6절: 그 자리에서 한 번 읽어 판정한다, 레벨만). 왼쪽과 값의 규칙은 4.4절과 같다. 사건 읽기는 1단계 타입에 없다.

### 4.6 `wait`

`wait D`는 `Wait { duration }` 노드다. D는 시간 차원의 양이어야 하고(`unit-missing`, `unit-unknown`, `dimension-mismatch`), ns의 정수배가 아니면 `duration-not-whole-ns`(범위: 값 토큰). `within`의 길이도 같은 규칙이다. 수, 양, 낱말이 아닌 D는 그 값의 `not-supported-yet`이다. `wait until`은 1단계 해석기가 `Unsupported`로 두고, 계획은 그 줄의 노드 범위에 `not-supported-yet`을 낸다. 전체 문법의 해석기가 그 줄을 타입으로 읽어도 같다(4.2절의 뒤 계약의 꼴).

### 4.7 노드가 생기는 때

- 줄의 모든 부분(역할, 동작이나 읽기, 인자와 값)이 묶였을 때만 노드가 생긴다. 묶이지 않은 부분이 있는 줄은 노드가 없고, 그 줄의 진단이 계획을 돌지 못하게 한다. 없는 인자나 묶음을 기본값으로 채운 노드는 없다.
- 한계의 진단(`limit-exceeded`, `limit-negative`, `limit-unbound`)과 경고는 다 묶인 값에 대한 판단이다. 그 줄의 노드는 남는다. 그래서 돌지 않는 계획에도 그 줄이 무엇을 하려 했는지가 보인다(`limit_static`의 `set`).
- 노드가 없는 동작 줄 아래의 `within`과 판정 줄도 노드가 없고 따로 진단을 받지 않는다.

### 4.8 단계 참조와 원천 위치

3절의 규칙이다. `SourceMap::line`은 그 줄의 `LineId`, `SourceMap::range`는 그 줄의 스크립트 노드 범위다. 같은 입력은 같은 id와 범위를 준다.

### 4.9 진단

- 스크립트의 진단은 모두 바뀌지 않고 계획에 온다.
- 계획의 진단은 층 `binding`이다. 심각도는 6절의 표다.
- 계획의 진단 목록은 범위 시작의 순서다. 시작이 같으면 스크립트의 진단이 먼저 그 순서대로, 그다음 결합의 진단이 생긴 순서대로다.
- 진단의 같음은 `message`를 보지 않는다(`hbs_schema.md` 9.2절). 시험은 종류, 범위, 심각도, 층, 데이터를 견준다.

## 5. 사전 점검 `into_runnable`

- 진단 가운데 심각도가 `error`나 `unresolved`인 것이 하나라도 있으면 `Err(plan)`으로 계획을 그대로 돌려준다. 진단을 빼거나 고치지 않는다. 호출자(계약 21의 `hbs run`)는 그 진단으로 `refused` 줄을 쓴다.
- 경고만 있거나 진단이 없으면 `Ok(RunnablePlan)`이다. 테스트가 없는 계획도 돌 수 있다(`hbs run`은 그때 시뮬레이터를 띄우지 않는다).
- 1단계에서 이 점검은 계획만 본다. 벤치에 대한 사전 점검은 계약 25와 3단계다.

## 6. 진단 종류

층은 모두 `binding`이다. 데이터는 `limit-exceeded`만 `Limit(LimitNote)`이고 나머지는 없다.

| 종류 | 심각도 | 언제 | 범위 |
|---|---|---|---|
| `role-undeclared` | error | `uses`의 역할이 DUT 프로필에 없다 | `uses`의 역할 토큰 |
| `role-type-mismatch` | error | 프로필의 역할 타입이 `uses`의 타입과 다르다 | `uses`의 타입 토큰 |
| `role-duplicate` | error | 같은 역할의 둘째 `uses` | 둘째 줄의 역할 토큰 |
| `role-unknown` | error | 동작이나 조건의 역할을 이 파일의 `uses`가 선언하지 않았다 | 그 역할 토큰 |
| `unresolved` | unresolved | 레지스트리에 없는 타입, 타입에 없는 동작이나 읽기 | 그 이름 토큰 |
| `type-ambiguous` | unresolved | 맨 타입 이름의 major가 둘 이상 | `uses`의 타입 토큰 |
| `group-missing` | error | `needs`의 그룹이 타입에 없다 | 그 그룹 토큰 |
| `primary-undeclared` | error | 맨 앞 인자를 선언하지 않은 동작에 이름 없는 값 | 그 값 |
| `arg-unknown` | error | 선언에 없는 인자 이름 | 인자 이름 |
| `arg-missing` | error | 필수 인자가 없다(빠진 인자마다) | `ROLE.VERB` |
| `arg-duplicate` | error | 같은 인자를 두 번 | 둘째 인자 이름 |
| `unit-missing` | error | 양 자리에 단위 없는 수 | 값 |
| `unit-unknown` | error | 단위 표에 없는 단위 낱말 | 단위 낱말 |
| `dimension-mismatch` | error | 다른 차원의 양 | 값 |
| `value-type` | error | 선언한 값 타입에 맞지 않는 값 | 값 |
| `limit-exceeded` | error | 한계에 묶인 값이 묶음의 최대를 넘는다 | 값 |
| `limit-negative` | error | 한계에 묶인 값이 0보다 작다 | 값 |
| `limit-unbound` | error | 인자나 `requires_fresh` 필드의 한계 종류에 역할의 묶음이 없다 | `ROLE.VERB` |
| `field-unknown` | error | 읽기에 없는 필드, 필드가 여럿인 읽기를 필드 없이 | 필드 이름, 또는 읽기 이름 |
| `operand-not-allowed` | error | `.hbt` 조건의 왼쪽이 맨 이름 | 그 이름 |
| `eq-needs-tolerance` | error | 양에 `==`, `!=` | 연산자 |
| `window-from-send` | warning | 지연 없는 창의 `always` | 키워드 `always` |
| `always-needs-window` | error | 창 밖의 `always` | 키워드 `always` |
| `empty-window` | error | 판정 줄이 없는 `within` | `within` 줄의 노드 범위 |
| `duration-not-whole-ns` | error | ns의 정수배가 아닌 시간 | 값 |
| `not-supported-yet` | error | 파일 범위 `setup`·`teardown`, 둘째 `within`, 지연이나 `full`이 있는 `within`, 동작 아래가 아닌 `within`. 뒤 계약의 꼴인 줄, 조건, 값(4.2절): 스크립트가 `Unsupported`로 두었든 타입으로 읽었든 같다 | 그 줄의 노드 범위. 뒤 계약의 꼴인 값은 그 값 |

## 7. 보장

1. `build`는 실패하지 않고 panic하지 않는다. 결합하지 못한 것은 모두 진단이다.
2. `build`는 입력만의 함수다. 같은 입력은 `==`인 계획을 준다. 시계, 주소, 맵의 순서에 기대지 않는다.
3. 스크립트의 진단은 모두 바뀌지 않고 계획에 온다.
4. 모든 노드, 창, 판정 줄, 테스트에 그 줄의 `StepRef`와 `SourceMap`이 있다.
5. 오류나 풀리지 않음 진단이 있는 계획은 `RunnablePlan`이 될 수 없다.
6. 한계 진단은 `LimitNote`를 가진다. 한계의 이름과 값의 출처를 메시지 글로만 알리지 않는다(HB-12).
7. 기본값으로 채운 것이 없다. 없는 단위, 인자, 묶음은 진단이다.
8. 계획은 이 크레이트 밖에서 지을 수도 고칠 수도 없다.

## 8. 호출자가 가정하면 안 되는 것

- `SourceMap`이 나중 판의 문서에서도 맞다. 그 스냅샷에서만 맞다(I3).
- 계획이 DUT 프로필이나 레지스트리를 가진다. 갖지 않는다. 엔진은 따로 받는다.
- 돌 수 있는 계획이 장비를 불러도 된다는 허가다. 가드가 선언에서 정한다(계약 21).
- 돌 수 있는 계획을 벤치에서 돌려도 안전하다. 무장과 관문은 3단계다.
- `below_min`이 가드가 볼 하한 미만의 전부다. 계획은 쓴 값만 보고, 되읽은 값은 실행 때 가드가 본다.
- 경고가 없으면 문제가 없다. 설계 5장의 정적 검사 가운데 1단계에 없는 것(설정 없이 전원만 넣는 줄, 폴 주기보다 짧은 창, 자원)은 계약 25다. `foreign_setpoint.hbt`는 그 검사가 생기면 경고를 받는다(OD-43).
- 계획이 DUT 프로필 역할의 `needs`를 본다. 1단계의 계획은 그것을 읽지 않는다. 없는 그룹의 동작은 이미 `unresolved`로 실패한다. 그 검사와 범위는 계약 25가 정한다(꾸러미 S1-C 결정 12절).
- 낱말 필드에 쓴 순서 비교(`<`, `>` 등)와 범위가 계획에서 거부된다. 1단계의 계획은 막지 않고, 엔진이 실행 때 견줄 수 없는 값으로 다룬다. 그것을 정적으로 막는 종류는 계약 25의 것이다(꾸러미 S1-C 결정 12절).
- `Diagnostic::message`의 글. 진단의 같음은 그것을 보지 않는다.
- `Debug` 출력의 모양.

## 9. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| step, 펼침 지도가 있는 그룹, 반복 노드, `let`, `watch`, 자원, 파일 범위, `$` 값, 사건, 한 동작의 창 여럿, 지연과 `full`이 있는 창, 2.2절 밖의 설계 5장 정적 검사, 벤치에 대한 사전 점검, 편집 영향 | 계약 25가 계약 43을 넓힌다 |
| 허용 오차 `+-`, 문자열과 그 밖의 값 꼴 | 계약 22 |

## 10. fixture

이 계약에는 데이터 파일이 없다. 계획이 가리키는 시험 파일은 계약 15의 것이다.

### 10.1 코드 (`hbs_plan::fixtures`)

cargo 기능 `fixtures` 뒤에 있다. 손으로 만든 값만 돌려준다. `build`, `into_runnable`, 해석기, 복호기를 부르지 않는다. 줄 id와 범위는 `hbs_script::fixtures::line_id`와 `token`으로 시험 파일에서 줄 번호와 글로 찾는다. 선언한 글이 그 줄의 들여쓰기 뒤 내용 전부가 아니면 fixture 이름을 적은 `panic!`으로 멈춘다.

| 이름 | 돌려주는 것 |
|---|---|
| `plan_<id>() -> Plan` | 그 시나리오의 시험 파일, `hbs_catalog::fixtures::registry_std()`, 시나리오의 DUT 프로필(`foreign_setpoint`는 `dut_board_a_foreign()`, 나머지는 `dut_board_a()`)로 `build`가 내야 하는 계획. id는 `pass`, `fail_current`, `fail_teardown`, `limit_static`, `foreign_setpoint`, `nothing`, `no_verdict`, `peer_faults`, `sim_lost`(`pass.hbt`를 돌리므로 `plan_pass()`와 같다) |
| `runnable_<id>() -> RunnablePlan` | 같은 계획의 `RunnablePlan`. `limit_static` 말고 모두 |

- 진단: `pass`와 `fail_current`는 10행의 `always`, `fail_teardown`은 8행과 19행의 `always`에 `window-from-send` 경고. `limit_static`은 5행 `20V`에 `limit-exceeded`(`rail.vbat.max`, `voltage`, 16 V, 20 V, `arg:voltage`). 나머지는 진단이 없다.
- `below_min`: `no_verdict` 5행의 `set`에만 `rail.vbat.min`, `voltage`, 6 V, 5 V, `arg:voltage`.
- 단계 참조는 `hbs_schema::fixtures::step`과 `hbs_script::fixtures::digest_<id>()`로 짓는다. 진단의 `message`는 아무 글이다(같음이 보지 않는다).
- 크레이트 안쪽의 것은 둘이다: `Plan::assemble(roles, tests, diagnostics) -> Plan`과 `RunnablePlan::assemble(plan) -> RunnablePlan`(`pub(crate)`, 기능 `fixtures`일 때만 있다). 받은 부분을 확인 없이 그대로 담는다. 구현을 고치는 꾸러미는 이 시그니처와 뜻을 지킨다.
- 계획 1.4절의 프로세스 없는 사례의 `runnable_<id>()`는 이 계약에 없다(가벼운 절차, `decisions.md` 8절). 엔진의 구현 꾸러미가 자기 시험으로 짓는다(13절의 14).

## 11. 구현 꾸러미가 닫은 것

구현 꾸러미 S1-8이 ACC-1.10의 계획 부분을 닫았다. 시험은 통합 시험 대상 하나(`tests/hbs_plan.rs`)의 모듈과 `src/plan.rs`의 단위 시험이다. 통합 시험은 fixture를 쓰므로 cargo 기능 `fixtures`를 켜고 돈다.

- 시나리오마다 `build(시험 파일의 문서와 스크립트, digest_<id>(), registry_std(), DUT 프로필) == plan_<id>()`. 스크립트는 `hbs_script::parse`로 얻은 것과 손으로 지은 `script_<id>()` 둘 다로 본다(`tests/scenarios/`).
- 결정성: 한 입력으로 두 번 지은 계획이 같고, 같은 바이트를 다시 읽고 선언을 다시 지어 지은 계획도 같다(`tests/scenarios/`, `tests/properties/`).
- `limit_static`이 `20V`의 범위에 노트가 든 `limit-exceeded`를 내고, `set` 노드가 남고, 돌지 않는다. 한계가 넓은 손 지은 프로필로 지으면 진단 없이 돌 수 있다(꾸러미 S1-C 결정 9절 52).
- `registry_two_majors()`로 지으면 `uses` 줄이 `type-ambiguous`다. `dut_no_feeds()`로 지으면 `set`의 한계와 `on`의 사전 조건이 `limit-unbound`다(`tests/scenarios/`).
- 6절의 종류마다 그것을 내는 사례가 하나 이상 있다. 종류, 범위, 심각도, 층, 데이터, 그리고 노드가 남는지(4.7절)와 돌 수 있는지를 견준다(`tests/cases/`). 종류의 철자와 심각도는 6절에서 손으로 적은 표와 견준다(`tests/kind/`).
- 속성 시험은 1단계 부분집합과 그 둘레의 줄로 지은 파일에서 7절의 보장을 본다. 실패 기록 파일이 생기지 않게 `failure_persistence: None`으로 돈다(`tests/properties/`). `into_runnable`은 `tests/runnable/`, fixture와 다른 손의 모양의 견줌은 `tests/nodes/`가 본다(12절).
- `src/fixtures/`, `fixtures/`, 이 문서는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

다른 꾸러미가 이 계약의 fixture로 닫는 것: 엔진(S1-11)은 `runnable_<id>()`로 시나리오를 돌려 `hbs_record::fixtures::events_<id>()`와 견준다. 그 시험 대상의 자체 시험(사건의 단계 참조가 계획의 노드를 가리킨다)은 두 fixture를 함께 보는 크레이트에 둔다(13절의 15).

## 12. 만든 방법

- 계획 fixture는 계획 1.3절의 시간표와 2.2절의 표, 시험 파일의 줄에서 구조체 리터럴로 썼다. `build`나 해석기를 부르지 않았다.
- 크레이트의 시험 `tests/nodes/`가 fixture를 다른 손의 모양에 견준다: 계약 15의 `script_<id>()`(줄마다 노드 하나, 단계 참조의 줄과 경로, 줄 id와 범위, 역할·동작·인자 값, 창의 길이, 판정 줄의 관측), 계약 17의 `supply_v1()`(안전 동작, 효과 등급, 확인 관측, 폴 주기), 계약 16의 `DutProfile::limit`(한계 노트). 같은 스크립트에 `hbs_record`의 시험이 사건 fixture를 견준다.

## 13. 계획의 글자보다 더 정한 것

S1-8이 이 문서만 읽고 구현하므로 계약 단위가 1~15를 정했다(주도 세션이 확인했다, 꾸러미 S1-C 결정 9절 53). 16부터는 S1-8이 구현하며 고른 읽기와 그 뒤의 결정이다(결정 12절).

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `SourceMap::range`는 그 줄의 스크립트 노드 범위(`Node::range`)다 | 계획 3.5절: "back-reference of a node into the document snapshot" |
| 2 | 노드는 줄이 다 묶였을 때만 생긴다. 한계 진단과 경고는 노드를 지우지 않는다. 묶이지 않은 역할의 줄과 노드 없는 동작 아래 줄은 진단을 따로 받지 않는다 | 계획 2.2절: 깨진 줄에는 노드가 없다. 결합 오류가 있는 줄은 말하지 않았다 |
| 3 | 종류 `role-duplicate`, `role-unknown`을 더했다 | 계획 2.2절의 목록에 없다. OD-27 |
| 4 | 심각도: `unresolved`와 `type-ambiguous`는 `unresolved`, `window-from-send`는 `warning`, 나머지는 `error`. 층은 모두 `binding` | 계획: `unresolved`는 풀리지 않음, `window-from-send`는 경고 |
| 5 | 6절 표의 범위. `limit-unbound`와 `arg-missing`은 `ROLE.VERB` 토큰, `window-from-send`는 키워드 `always`, 줄 단위 진단은 노드 범위 | 계획: `limit-exceeded`는 `20V` 토큰, `limit-unbound`는 "the action token", `window-from-send`는 "on the `always` line" |
| 6 | `limit-negative`에는 데이터가 없다 | 계획은 데이터를 말하지 않았다 |
| 7 | 진단의 순서: 범위 시작, 같으면 스크립트 먼저 | 계획: 스크립트 진단은 그대로 온다 |
| 8 | `args`는 줄에 쓴 순서, 값은 쓴 그대로. `Observation::field`는 쓰지 않았으면 읽기 이름 | 계획 3.5절: "operands already converted to `Value`" |
| 9 | `PlanRole`은 `uses` 순서. 필드가 여럿인 읽기를 필드 없이 쓰면 `field-unknown` | 정한 것이 없다 |
| 10 | 동작 아래가 아닌 `within`, 판정 줄이 없는 `within`(`empty-window`)의 범위와 갈래 | 계획 2.2절의 표 |
| 11 | `Plan`과 `RunnablePlan`은 `Clone`이다. `Plan::into_runnable`의 `Err`는 계획을 그대로 돌려준다 | 계획의 기본 파생 |
| 12 | 계약을 병합할 때의 `build`는 역할과 테스트가 없는 계획을 냈다(크레이트 안쪽의 `Plan::stub`). S1-8이 그것을 없앴고, 지금 계획을 짓는 크레이트 안쪽의 생성자는 `Plan::new`다 | 계획 C-1 |
| 13 | `plan_sim_lost()`와 `runnable_sim_lost()`를 더했다(`pass`와 같다) | 계획: fixture는 시뮬레이터 시나리오 일곱과 `peer_faults`. 시나리오마다 네 fixture를 두라는 지시 |
| 14 | 가벼운 절차로 `runnable_limit_runtime()`이 없다. 그 사례는 계획기가 거부하는 계획이 필요하고, `RunnablePlan`은 이 크레이트와 그 fixture만 짓는다. 정해졌다: 선택 (a). 엔진 꾸러미는 한계가 넓은 손 지은 DUT 프로필로 `build`한 계획을 `dut_board_a()`로 돌린다(`unbound_runtime`은 `dut_board_a()`로 지은 계획을 `feeds`가 없는 프로필로). fixture는 더하지 않는다(`hbs_engine.md` 11절) | 계획 1.4절, `decisions.md` 8절, 9절 52와 58 |
| 15 | 사건 fixture의 단계 참조가 계획 fixture의 노드를 가리킨다는 시험은 두 크레이트가 서로 의존하지 않아 여기에 둘 수 없다. 두 fixture를 같은 스크립트 fixture에 견주는 시험을 양쪽에 두었고(12절), 직접 견주는 시험은 두 fixture를 함께 보는 `hbs_engine`의 시험에 둔다(계획 5장 규칙 8) | 계획 5장 규칙 8: "The engine contract unit carries a self-test" |
| 16 | 한 동작 줄의 결합 진단이 생기는 차례(같은 시작의 순서가 이것으로 정해진다): 맨 앞 값, 인자마다 쓴 순서로 `arg-unknown`·`arg-duplicate`·값 진단, 선언 순서로 `arg-missing`, 묶인 인자의 한계 판단, `requires_fresh` 필드의 `limit-unbound`. 겹친 인자의 둘째 값은 보지 않는다. 선언에 없는 이름이 두 번이면 둘 다 `arg-unknown`이다. 한계 판단은 4.3절의 차례로 값 하나에 하나다 | 4.9절: 같은 시작이면 결합의 진단이 생긴 순서. S1-8 보고의 설계 결정 3, 4 |
| 17 | 견줄 수 없는 한계 값은 그 값의 `dimension-mismatch`나 `value-type`이고 노드가 없다(4.3절). 안전 상태를 낮추지 못하는 타입(손으로 지은 것, 또는 확인 조건의 값이 필드 타입에 맞지 않는 타입 파일)의 진단은 `uses` 줄의 타입 토큰에 두고 종류는 4.4절의 것이며 그 역할은 묶이지 않는다. 타입에 없는 `requires_fresh` 읽기는 `ROLE.VERB`의 `unresolved`이고 노드가 없다 | 4.3절은 "비교할 수 없는 값은 위의 값 진단을 이미 받았다"고 적었다. 타입 파일의 범위는 이 문서에 없다. S1-8 보고의 "계약과 다른 점" 첫 셋 |
| 18 | 시간(`wait`, `within`의 길이): 낱말은 `value-type`, 0 아래이거나 `u64` ns를 넘는 시간은 `value-type`, 0 ns는 받는다 | 4.6절. S1-8 보고의 설계 결정 7 |
| 19 | 창: 동작 아래의 첫 `within`이 지연도 `full`도 없으면 그것이 창이다. 그 밖의 `within`은 `not-supported-yet`이고 그 아래 줄은 묶지 않는다. 길이가 묶이지 않은 `within`은 창이 없다: 동작 노드는 남고 `window`는 `None`이며, 그 아래 판정 줄은 여전히 묶어 진단을 낸다 | 4.4절. S1-8 보고의 설계 결정 8 |
| 20 | `empty-window`는 `within` 아래에 머무름(`for D`) 없는 타입 있는 `expect`나 `always`가 하나도 없을 때다. 스크립트가 깨뜨린 줄만 있는 창도, 이 크레이트가 아직 계획하지 않는 판정 줄(`for D`가 있는 `expect`와 `always`, `never`, `let`. 그 줄은 `not-supported-yet`이다)만 있는 창도 든다. 창은 관측 없이 남는다. `window-from-send`는 다 묶인 `always`에만 낸다(4.7절) | 4.4절. S1-8 보고의 설계 결정 9, 10 |
| 21 | 사건 읽기나 폴 주기가 없는 읽기를 조건에 쓰면 그 줄의 `not-supported-yet`이다. 1단계는 폴하는 레벨만 다룬다 | 4.5절. S1-8 보고의 설계 결정 11 |
| 22 | 파일 범위 `setup`·`teardown`과 지원하지 않는 `within` 아래의 줄은 묶지 않고 진단도 내지 않는다 | 4.2절, 4.4절. S1-8 보고의 설계 결정 13 |
| 23 | 줄 번호는 문서에서 그 노드의 `LineId`를 찾아 정한다. 문서에 없는 id(스크립트가 그 문서에서 오지 않은 경우)의 줄은 부분이 없다. 이 어긋남을 알리는 진단 종류는 없다 | 3절. S1-8 보고의 설계 결정 15 |
| 24 | 1단계의 계획은 DUT 프로필 역할의 `needs`를 읽지 않는다. 낱말 필드의 순서 비교와 범위를 정적으로 막지 않는다. 둘 다 계약 25가 정한다(8절) | `hbs_bench.md` 4절이 그룹을 계획이 본다고 적었다. 결정 12절 2, 3 |
| 25 | 점이 든 타입 이름의 `uses` 줄은 1단계 해석기가 `Unsupported(Form)`으로 두어 역할 이름을 알 수 없다. 계획은 그 줄의 노드 범위에 `not-supported-yet`을 내고(4.2절의 뒤 계약의 꼴), 그 역할을 부르는 줄은 `role-unknown`을 받는다. 스크립트 오류에 이어 나오는 진단이고 그대로 둔다 | 결정 12절 4. 꾸러미 S2-C 계획 W-4 |
