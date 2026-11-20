# 접점 44: 쌍둥이 모델과 시뮬레이터 호스트의 부분집합 (`hbs_sim`, `hbs_simhost`)

계약 44의 설명 문서다. 1~16절은 순수 부분(`hbs_sim`: 쌍둥이 해석기, DUT 규칙, 가상 시간)이다. 시뮬레이터 호스트 `hbs-sim.exe`(`hbs_simhost`)의 인자, 서빙, 종료는 같은 계약의 호스트 부분이 이 문서에 더한다. 골격은 `crates/hbs_sim/`에 있다. 이 크레이트에는 fixture가 없다: 시험은 계약 16, 17의 fixture를 쓴다.

- 크레이트: `hbs_sim`. 순수 계층의 다섯째 층이다. `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`에 의존하고 허가된 예외는 없다. 시험에서만 `proptest`를 쓴다. `hbs_plan`, `hbs_engine`, 드라이버 크레이트, 기술 파일 해석기에 의존하지 않는다(설계 11 규칙 6, `architecture/quality-rules.md` TS-7).
- 하는 일: 역할마다 타입의 쌍둥이 하나를 짓는다. DUT 시뮬레이션 모델의 시작 상태와 규칙으로 쌍둥이들을 잇는다. 가상 시계 위에서 동작과 읽기의 호출에 답하고, 요청받은 시각까지 규칙을 적용한다.
- 하지 않는 일: 파일을 읽지 않는다. 프로토콜을 모른다(호스트 부분). 벽시계를 읽지 않고 난수를 쓰지 않는다. 한계를 보지 않는다: 한계 밖 호출을 거부하는 것은 엔진의 가드다(계약 21). 이름이나 열거 낱말에서 뜻을 읽지 않는다.
- 상태: 계약을 병합할 때는 골격이다. 2절의 표가 그때 동작하는 것과 "이 단계에 없음"을 돌려주는 것을 가른다. 본문은 구현 꾸러미 S1-10이 채운다. 3~8절은 본문이 채워진 뒤의 동작이다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 쌍둥이는 타입 정의 안에 데이터로 적은 시뮬레이션 모델이다. DUT의 시뮬레이션 모델이 쌍둥이들을 잇는다 | 설계 2장 |
| 쌍둥이도 데이터다. `[twin]`이 상태 변수, 동작의 효과, 읽기의 원천, 기본값을 적는다. `hbs_sim`이 표준 타입과 팩 타입을 같은 해석기로 돌린다 | 설계 3장 |
| 모델은 "조건들이 모두 참이면, 지연 뒤에" 효과를 내는 작은 규칙들이다. 조건은 `.hbt`의 조건 문법이다. 모델이 없으면 쌍둥이는 이어지지 않은 채 돈다("DUT 모델 없음"). 시간은 가상이고 엔진이 소유한다. 시뮬레이션 실행이 검증하는 것은 테스트, 계획, 엔진이다 | 설계 7장 |
| 크레이트의 몫: 쌍둥이 해석기, DUT 규칙, 가상 시간 | 설계 11장 |
| 규칙의 예: 출력이 켜지고 전압이 9 V 이상이면 300 ms 뒤에 250 mA를 소모한다 | 설계 14장 |
| 선언한 대로만 안다. 출처의 상한은 타입 정의가 정한다. 없는 것은 없다고 보인다 | 설계 1장. `quality-rules.md` HB-25 |
| 외부 입력으로 panic하지 않는다. 둘 이상에 맞는 것에서 첫 일치를 고르지 않는다 | `quality-rules.md` ER-5, FB-8 |
| 공개 표면, 쌍둥이의 뜻과 규칙의 활성화(OD-4), 보장, 이 단계에 없는 것 | 꾸러미 S1-C 계획 계약 44 |
| 가상 시간 규약: 시계는 0에서 시작하고 `sim.advance`로만 움직인다, 그 시각까지의 활성화와 제거를 시간 순서로 적용한다, 호출은 시간을 움직이지 않는다, 같은 입력은 같은 답 | 계획 3.12절(계약 18) |
| 타입 파일과 모델의 내용, 시나리오의 시간표 | 계획 1.2절, 1.3절 |
| 조건 문법, 문맥마다 받는 왼쪽 피연산자 | `hbs_script.md` 6절. 계획 2.4절 |
| 쌍둥이 데이터의 모양과 그 복호기가 보지 않는 것(값의 타입) | `hbs_catalog.md` 3절, 4.4절, 6절 |
| 모델 데이터의 모양과 그 복호기가 보지 않는 것(이름, 값의 타입) | `hbs_bench.md` 2절, 5절 |
| 양의 변환, 비교, 덧셈과 결과의 자릿수 | `hbs_schema.md` 4.4절 |
| 수용 기준 ACC-1.10(시뮬레이션 부분) | 설계 12장. `spec/requirements.md` |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 16절에 모았다. 주도 세션의 확인이 필요하다.

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Name`, `Nanos`, `Origin`, `QuantityError`, `UnitTable`, `Value`는 `hbs_schema`의 것이고 `DeviceType`은 `hbs_catalog`의 것, `SimModel`은 `hbs_bench`의 것이다. 이 크레이트는 다시 내보내지 않는다.

```rust
pub struct SimRole<'a> { pub role: &'a Name, pub device_type: &'a DeviceType }        // + Copy
pub enum SimError { UnknownRole(Name), DuplicateRole(Name), UnknownName { role: Name, name: Name },
    Mismatch { role: Name, name: Name }, TimeBackwards { now: Nanos, to: Nanos }, Unsettled { at: Nanos },
    Value(QuantityError), NotInThisStage }                                     // 끝 갈래는 골격에만 있다
pub struct TwinValue { pub name: Name, pub value: Value, pub origin: Origin }
#[non_exhaustive] pub enum TwinReply { Done { values: Vec<TwinValue> }, Unsupported, Rejected { detail: String } }
pub struct World { /* 비공개 */ }
impl World {
    pub fn new(roles: &[SimRole<'_>], model: Option<&SimModel>, units: &UnitTable) -> Result<World, SimError>;
    pub fn now(&self) -> Nanos;
    pub fn advance(&mut self, to: Nanos) -> Result<Nanos, SimError>;
    pub fn invoke(&mut self, role: &Name, member: &Name, args: &[(Name, Value)]) -> Result<TwinReply, SimError>;
}
```

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `SimRole` | 세계의 역할 하나와 그 쌍둥이를 지을 타입 | 빌린 두 값이다. 호스트는 DUT 프로필의 역할 순서로, 역할의 타입 이름을 레지스트리에서 찾은 타입과 함께 넘긴다 |
| `World` | 한 실행의 쌍둥이들, 그것을 잇는 규칙, 가상 시계 | 평범한 데이터다. `World::new`만이 세계를 짓는다. 받은 타입과 모델을 복제해 가지므로 수명 인자가 없다. `Send + Sync`다 |
| `TwinValue` | 읽기의 필드 하나에 대한 값 | `value`는 필드가 단위를 선언하면 그 단위의 양이다(5.4절). `origin`은 그 읽기가 선언한 출처다. 시각은 없다: 호스트가 `[now, now]`와 시계 `virtual`을 붙인다(계획 3.12절 규칙 4) |
| `TwinReply` | 호출 하나에 대한 쌍둥이의 답 | 동작의 `Done`은 값이 없다. `Unsupported`와 `Rejected`는 아무것도 바꾸지 않는다. `#[non_exhaustive]`: 계약 24가 넓힌다 |
| `SimError` | 세계를 지을 수 없거나 호출에 답이 없는 이유 | 8절 |

- 이 계약의 타입에는 `Display` 구현이 없다. 오류 열거(`SimError`)에도 없다: 순수 크레이트는 오류 열거에 `Display`를 주지 않는다(`hbs_schema.md` 2절). 오류를 사람에게 보이는 일은 호스트 부분이 한다.
- `TwinReply::Rejected::detail`은 사람이 읽는 글이고 계약이 아니다.

계약을 병합할 때의 골격:

| 동작한다(시험이 있다) | "이 단계에 없음"을 돌려준다 |
|---|---|
| `SimRole`, `TwinValue`, `TwinReply`, `SimError`(평범한 데이터) | `World::new` → `Err(SimError::NotInThisStage)` |
| `World::now` | `World::advance` → `Err(SimError::NotInThisStage)` |
| | `World::invoke` → `Err(SimError::NotInThisStage)` |

- 골격의 `World::new`는 세계를 주지 않는다. 그래서 골격 위의 호스트는 서빙하기 전에 멈춘다. "규칙 없는 세계"로 읽히지 않는다.
- `World::new` 말고는 세계를 지을 길이 없다(fixture도 없다). 그래서 골격에서 `now`, `advance`, `invoke`에 닿는 호출은 없다.
- `SimError::NotInThisStage`는 S1-10이 세 본문을 채우면서 없앤다. 호출자는 이 갈래를 이름으로 가려 쓰지 않는다.

## 3. 세계

**쌍둥이.** 역할 하나에 쌍둥이 하나다. 쌍둥이는 타입의 `twin`(`hbs_catalog.md` 3절, 6절)이 적은 것만 가진다.

- 상태 변수: `twin.state`의 이름마다 값 하나. 동작이 바꾼다.
- 입력: `twin.input`의 이름마다 바탕값 하나. 바탕값은 타입의 처음 값이고 바뀌지 않는다. 입력의 값은 바탕값에 지금 살아 있는 규칙의 `draw`를 더한 것이다(아래).
- 변수(상태 변수와 입력)의 **종류**는 처음 값에서 온다. `Value::Quantity(q)`면 "차원 `q.unit.dimension`의 양", `Value::Word`면 "낱말"이다. 그 밖의 처음 값은 받지 않는다(4.2절). 종류는 바뀌지 않는다. 낱말 변수에는 선언된 낱말 목록이 없다: 목록은 읽기의 필드가 가진다(5.4절).

**입력의 값.** 바탕값에서 시작해 살아 있는 규칙의 `Draw`(그 역할, 그 입력) 값을 규칙 순서로, 한 규칙 안에서는 효과 순서로 `Quantity::checked_add`로 더한다. 단위는 바탕값의 단위다. 살아 있는 `draw`가 없으면 바탕값 그대로다. 더하기가 실패하면 `Value(그 오류)`다.

- 예: 바탕값 `0 A`에 `250 mA`를 더하면 `0.25 A`(mantissa 25, scale 2)다(`hbs_schema.md` 4.4절의 표).

**규칙.** 모델의 `rules`가 파일 순서대로 규칙이다. 규칙마다 상태 하나: 쉼, 대기(조건이 참이 된 시각 `t0`), 살아 있음. 6절이 바꾼다.

**시계.** `now`는 0에서 시작하고 `advance`로만 움직인다. 동작과 읽기는 시간을 움직이지 않는다.

## 4. 세계 짓기 (`World::new`)

`World::new(roles, model, units)`는 아래 순서로 본다. 첫 실패가 답이고 세계는 없다. 모두 지나면 시작 값을 넣고 시각 0에서 고른다(6.2절).

### 4.1 역할

`roles`를 순서대로 본다. 이름이 앞의 역할과 같으면 `DuplicateRole(그 이름)`이다. 빈 목록도 세계다(쌍둥이가 없다).

### 4.2 타입의 쌍둥이

역할 순서로, 쌍둥이마다 이 순서로 본다. 역할 이름은 `R`로 적는다. "맞지 않음"의 규칙은 아래 표다.

1. `state`, 그다음 `inputs`의 변수마다(목록 순서): 처음 값이 양이나 낱말이 아니면 `Mismatch { role: R, name: 변수 }`.
2. `twin.verbs`의 항목마다(목록 순서):
   - 동작이 타입에 없으면(`DeviceType::verb`) `UnknownName { R, 동작 }`.
   - `set`의 `(왼쪽, 식)`마다(목록 순서): 왼쪽이 상태 변수가 아니면 `UnknownName { R, 왼쪽 }`(입력은 동작이 바꾸지 않는다). 식은 아래 표대로 보고, 맞지 않으면 `Mismatch { R, 왼쪽 }`.
3. `twin.readings`의 항목마다(목록 순서):
   - 읽기가 타입에 없으면(`DeviceType::reading`) `UnknownName { R, 읽기 }`.
   - `when`의 조건마다(목록 순서): 왼쪽의 맨 이름 `v`가 상태 변수나 입력이 아니면 `UnknownName { R, v }`. 조건이 `v`의 종류에 맞지 않으면(7.1절) `Mismatch { R, v }`.
   - `values`의 `(필드, 식)`마다(목록 순서): 필드가 그 읽기의 필드가 아니면 `UnknownName { R, 필드 }`. 식은 아래 표대로 보고, 맞지 않으면 `Mismatch { R, 필드 }`.
   - `otherwise`가 있으면 `values`의 첫 필드에 대한 리터럴로 본다. 맞지 않으면 `Mismatch { R, 그 필드 }`.

**식의 이름**

| 식 | 동작의 `set`에서 | 읽기의 `values`에서 |
|---|---|---|
| `Param(p)` | `p`가 그 동작의 인자가 아니면 `UnknownName { R, p }` | 언제나 `UnknownName { R, p }`. 읽기에는 인자가 없다 |
| `Var(v)` | `v`가 상태 변수나 입력이 아니면 `UnknownName { R, v }` | 같다 |
| `Literal(x)` | 이름을 보지 않는다 | 같다 |

**맞음** (자리마다 받는 값)

| 자리 | 맞는 것 |
|---|---|
| 차원 `d`의 양 변수 | `Param(p)`: `p`의 타입이 `Quantity(d)`. `Var(v)`: `v`가 차원 `d`의 양. `Literal`: 차원 `d`의 양 |
| 낱말 변수 | `Param(p)`: `p`의 타입이 `Enum(..)`. `Var(v)`: `v`가 낱말. `Literal`: 낱말 |
| 필드, 타입 `Quantity(d)`이고 `unit`이 있다 | `Var(v)`: `v`가 차원 `d`의 양. `Literal`: 차원 `d`의 양 |
| 필드, 타입 `Enum(ws)` | `Var(v)`: `v`가 낱말. `Literal(Word(w))`: `w`가 `ws`에 있다 |
| 필드, 그 밖(`unit` 없는 양, `Int`, `Bool`, `Text`) | 없다. 쌍둥이의 변수와 리터럴은 양과 낱말뿐이다 |

- 낱말 변수가 필드의 목록 밖 낱말을 갖게 되는지는 여기서 보지 않는다. 읽을 때 본다(5.4절).
- 쌍둥이가 타입의 모든 동작과 읽기에 항목을 가질 필요는 없다. 항목이 없는 것은 호출에 `Unsupported`로 답한다(5.1절).

### 4.3 모델

`model`이 `Some`일 때만 본다. `None`이면 규칙이 없고 쌍둥이는 이어지지 않은 채 돈다("DUT 모델 없음"은 호스트가 붙인다).

1. `initial`의 항목마다(목록 순서): 역할이 세계에 없으면 `UnknownRole(역할)`. `values`의 `(이름, 값)`마다(목록 순서): 이름이 그 쌍둥이의 상태 변수가 아니면 `UnknownName { 역할, 이름 }`. 입력은 시작 값을 받지 않는다(규칙이 몬다). 값이 변수의 종류(같은 차원의 양, 또는 낱말)가 아니면 `Mismatch { 역할, 이름 }`.
2. `rules`의 규칙마다(목록 순서), `when`의 조건을 먼저(목록 순서), 그다음 `effects`를(목록 순서) 본다.
   - 조건 `역할.읽기[.필드]`: 필드를 쓰지 않았으면 필드 이름은 읽기 이름이다(값 하나짜리 읽기의 필드, `hbs_catalog.md` 3절).
     1. 역할이 세계에 없으면 `UnknownRole(역할)`.
     2. 읽기가 그 타입에 없거나 그 쌍둥이에 그 읽기의 항목이 없으면 `UnknownName { 역할, 읽기 }`.
     3. 필드가 그 읽기의 필드가 아니거나 쌍둥이 항목의 `values`에 없으면 `UnknownName { 역할, 필드 }`. 그래서 필드가 여럿인 읽기를 필드 없이 쓴 `main.setpoint >= 9 V`는 `UnknownName { main, setpoint }`다.
     4. 조건이 그 필드의 타입에 맞지 않으면(7.1절) `Mismatch { 역할, 필드 }`.
   - 효과 `Draw { role, input, value }`: 역할이 없으면 `UnknownRole(role)`. `input`이 그 쌍둥이의 입력이 아니면 `UnknownName { role, input }`(상태 변수도 아니다). 입력이 차원 `d`의 양이 아니거나 `value`의 차원이 `d`가 아니면 `Mismatch { role, input }`.

### 4.4 복호기가 보장하는 꼴

다음은 계약 16, 17의 복호기가 내는 값에서 언제나 성립한다. 손으로 지은 값이 이것을 어기면 `World::new`는 그 자리를 볼 때 오류로 거부한다. 어느 갈래인지는 계약이 아니다.

- 모델 조건의 왼쪽은 `역할.읽기[.필드]`다. 쌍둥이 조건의 왼쪽은 맨 이름이다.
- 쌍둥이 읽기 항목에서 `when`이 비어 있지 않으면 `otherwise`가 있고 `values`는 하나다. `when`이 비어 있으면 `otherwise`가 없다.
- 모델 조건이 가리키는 읽기는 레벨이다(`ReadingClass::Level`).
- `#[non_exhaustive]` 열거(`TwinExpr`, `Operand`, `ConditionTest`, `ValueExpr`, `RuleEffect`, `Value`, `ValueType`)의 값은 이 문서가 다루는 갈래다. 조건의 값에는 `ValueExpr::Unsupported`가 없다(`hbs_script.md` 2절).

같은 이름이 둘인 손 지은 값(동작과 읽기, 쌍둥이 항목, `set`과 `values`의 왼쪽)에서는 `DeviceType::verb`, `DeviceType::reading`과 같이 목록의 처음 것을 쓴다(`hbs_catalog.md` 3절). 복호한 값에는 겹친 이름이 없다. 역할 이름만은 이 크레이트의 입력이라 겹침을 거부한다(4.1절).

### 4.5 시작

- `now`는 0이다.
- 상태 변수는 타입의 처음 값이다. 그다음 모델의 `initial`을 항목 순서, 값 순서로 넣는다(같은 변수가 다시 나오면 뒤의 값이 남는다).
- 입력은 바탕값이고 모든 규칙은 쉼이다.
- 시각 0에서 고른다(6.2절). 고르기가 실패하면 그 오류가 `World::new`의 답이다.

## 5. 호출 (`World::invoke`)

`invoke(role, member, args)`는 지금 시각(`now`)에 역할의 쌍둥이를 부른다. 시간을 움직이지 않는다.

### 5.1 순서

1. `role`이 세계에 없으면 `Err(UnknownRole(role))`.
2. `member`가 그 타입의 동작이면(`DeviceType::verb`) 동작이다. 아니고 읽기면(`DeviceType::reading`) 읽기다. 둘 다 아니면 `Ok(Unsupported)`.
3. 쌍둥이에 그 동작이나 읽기의 항목이 없으면 `Ok(Unsupported)`. 사건 읽기(`ReadingClass::Event`)도 `Ok(Unsupported)`다.
4. 인자가 맞지 않으면 `Ok(Rejected { detail })`(5.2절).
5. 동작은 5.3절, 읽기는 5.4절.

`Ok(Unsupported)`와 `Ok(Rejected { .. })`는 세계를 바꾸지 않는다. `Err`도 바꾸지 않는다(8절).

### 5.2 인자

동작:

- 인자 이름마다 그 동작의 인자(`Verb::params`)여야 한다. 아니면 `Rejected`.
- 같은 이름이 두 번 나오면 `Rejected`.
- `required`인 인자가 모두 있어야 한다. 쌍둥이 `set`이 `{p}`로 쓰는 인자도 있어야 한다. 아니면 `Rejected`. 없는 인자를 기본값으로 채우지 않는다.
- 값이 인자의 타입에 맞아야 한다. 아니면 `Rejected`.

  | 인자 타입 | 맞는 값 |
  |---|---|
  | `Quantity(d)` | `Value::Quantity(q)`이고 `q.unit.dimension`이 `d` |
  | `Enum(ws)` | `Value::Word(w)`이고 `w`가 `ws`에 있다 |
  | `Int`, `Bool`, `Text` | `Value::Int`, `Value::Bool`, `Value::Text` |

읽기: 인자가 하나라도 있으면 `Rejected`. 1단계의 읽기는 인자를 받지 않는다(읽기의 인자는 뒤 계약의 조건 꼴이다, `hbs_script.md` 6절).

- 인자의 값은 받은 그대로 쓴다. 단위를 바꾸거나 자릿수를 고치지 않는다. `12000 mV`는 `12000 mV`로 상태 변수에 들어간다.
- 이 단계의 쌍둥이는 값의 크기를 거부하지 않는다. 정격은 계약 24다. 한계는 가드가 본다.

### 5.3 동작

1. `set`의 식을 모두 동작 앞의 상태로 계산한다. `Param(p)`는 받은 인자 `p`의 값, `Var(v)`는 `v`의 지금 값(입력이면 `draw`를 더한 값), `Literal(x)`는 `x`다.
2. 계산한 값을 왼쪽의 상태 변수에 넣는다. 그래서 `set`의 항목은 서로의 새 값을 보지 않는다.
3. 지금 시각에서 고른다(6.2절).
4. 답은 `Ok(Done { values: [] })`다.

고르기가 실패하면 `Err(그 오류)`이고 세계는 동작 앞 그대로다.

### 5.4 읽기

1. 항목의 `when` 조건이 모두 성립하는지 변수의 지금 값으로 본다(7.2절). 빈 `when`은 성립한다.
2. 성립하면 `values`의 `(필드, 식)`마다 식의 값이다(`Var(v)`는 `v`의 지금 값, `Literal(x)`는 `x`). 성립하지 않으면 `values`의 첫 필드 하나만 있고 그 값은 `otherwise`다.
3. 필드 값을 필드의 타입으로 옮긴다.
   - `Quantity(..)`이고 단위 `u`가 있으면 `Quantity::convert(u)`의 결과다. 자릿수는 `hbs_schema.md` 4.4절의 규칙이다(`12 V`는 `12 V`, `12000 mV`는 `12 V`, 바탕값 `0 A`에 `250 mA`가 더해진 입력은 `0.25 A`). 변환이 실패하면 `Err(Value(그 오류))`다.
   - `Enum(ws)`이면 낱말 그대로다. 낱말이 `ws`에 없으면 `Err(Mismatch { 역할, 필드 })`다. 선언 밖의 낱말을 답하지 않는다.
4. 답은 `Ok(Done { values })`다. `values`는 타입이 필드를 선언한 순서이고, 쌍둥이 항목이 주는 필드만 든다. `origin`은 모두 `Reading::origin`이다.

- 읽기는 세계를 바꾸지 않는다.
- 쌍둥이 항목이 주지 않는 필드는 답에 없다. 0이나 기본값으로 채우지 않는다. 그런 답을 받은 엔진은 필드가 없다고 기록한다(계약 21).
- 출처를 올리거나 내리지 않는다. 쌍둥이는 타입이 선언한 출처를 그대로 붙인다.

## 6. 규칙과 가상 시간

### 6.1 규칙의 상태

규칙은 조건이 모두 성립하는지(7.2절)로 상태를 바꾼다. `after`는 규칙의 지연, `t`는 지금 시각이다.

| 상태 | 조건이 성립 | 다음 상태 |
|---|---|---|
| 쉼 | 아니다 | 쉼 |
| 쉼 | 그렇다 | `after`가 0이면 살아 있음. 아니면 대기(`t0 = t`) |
| 대기(`t0`) | 아니다 | 쉼. 기다리던 활성화는 사라진다 |
| 대기(`t0`) | 그렇다 | `t0 + after <= t`이면 살아 있음. 아니면 대기(`t0`) 그대로 |
| 살아 있음 | 그렇다 | 살아 있음 |
| 살아 있음 | 아니다 | 쉼. 그 `draw`는 이 시각에 빠진다 |

- 살아 있는 규칙의 `draw`만 입력의 값에 든다(3절).
- `t0 + after`가 `u64`를 넘으면 그 활성화 시각에는 닿지 않는다.
- 조건이 성립하는지는 모델의 조건이 가리키는 읽기의 값으로 본다(7.2절). 읽기는 쌍둥이의 `when`과 `otherwise`를 거친 값이다. 그래서 출력이 꺼진 동안 `main.voltage >= 9 V`는 상태 변수 `voltage`가 30 V여도 성립하지 않는다.

### 6.2 고르기

한 시각 `t`에서 세계를 고르는 일이다. 동작 뒤(5.3절), `advance`가 지나는 활성화 시각마다(6.3절), 세계를 지을 때 시각 0에서(4.5절) 한다.

1. 한 차례: 모든 규칙의 조건을 지금 값으로 한꺼번에 평가하고, 6.1절의 표로 모든 규칙의 다음 상태를 한꺼번에 정한다. 한 규칙의 바뀜은 같은 차례의 다른 규칙이 보지 않는다. 그래서 답은 규칙의 순서에 기대지 않는다.
2. 어느 규칙의 상태도 바뀌지 않는 차례가 오면 끝난다.
3. 한 차례가 낸 규칙 상태들의 목록이 같은 시각에서 앞서 나온 목록(첫 차례 앞의 목록 포함)과 같으면 이 시각은 고를 수 없다: `Unsettled { at: t }`. 차례는 결정적이므로 같은 목록이 다시 나오면 끝없이 돈다. 지연이 0인 규칙이 자기나 다른 규칙을 같은 시각에 껐다 켜는 경우다.
4. 평가 중의 오류(`Value`, 읽기의 `Mismatch`)는 그대로 고르기의 오류다.

지연이 0보다 큰 규칙은 같은 시각에 끝없이 돌지 않는다: 다시 성립하면 대기로 들어가 다음 활성화가 뒤의 시각에 놓인다.

### 6.3 시간 움직이기 (`World::advance`)

`advance(to)`:

1. `to < now`면 `Err(TimeBackwards { now, to })`이고 아무것도 바뀌지 않는다.
2. 대기 중인 규칙의 활성화 시각 `t0 + after` 가운데 `to` 이하인 것이 있는 동안: 가장 이른 시각 `t`로 `now`를 옮기고 `t`에서 고른다.
3. `now`를 `to`로 옮긴다.
4. 답은 `Ok(to)`다(전송의 `delivered_through_ns`).

- `to == now`는 받는다. 아무것도 바뀌지 않고 답은 `Ok(now)`다. (호스트는 0만큼의 `sim.advance`를 보내지 않는다, 계획 3.12절 규칙 2.)
- 고르기가 실패하면 `Err(그 오류)`이고 세계는 `advance` 앞 그대로다(`now`도).
- 활성화 시각 사이에는 아무것도 바뀌지 않는다. 조건이 보는 값은 동작과 활성화, 제거로만 바뀌기 때문이다.
- 고르기 뒤에는 대기 중인 모든 규칙의 활성화 시각이 `now`보다 뒤다. 그래서 `to` 자신이 활성화 시각이면 그 활성화는 이 `advance` 안에서 적용된다(계획 3.12절 규칙 3: "`to_ns`까지, 그것을 포함해").

## 7. 조건

### 7.1 맞음 (`World::new`가 본다)

왼쪽의 종류는 모델의 조건이면 필드의 타입(`Quantity(d)`, `Enum(ws)`), 쌍둥이의 조건이면 변수의 종류(차원 `d`의 양, 낱말)다.

| 왼쪽 | 받는 검사 | 받는 값 |
|---|---|---|
| 차원 `d`의 양 | 비교 여섯(`==` `!=` `<` `<=` `>` `>=`), `in 아래 .. 위` | `ValueExpr::Quantity { number, unit }`이고 `units.lookup(unit)`이 차원 `d`의 단위다. 값 둘(범위) 모두 |
| 낱말(모델: `Enum(ws)`) | `==`, `!=` | `ValueExpr::Word(w)`. 모델의 조건이면 `w`가 `ws`에 있다 |

- 맞지 않는 것: 양에 낱말이나 단위 없는 수(`ValueExpr::Number`), 단위 표에 없는 단위(`9 Ms`), 다른 차원(`9 A`). 낱말에 순서 비교(`<`)나 `in`, 양의 값, 목록 밖의 낱말(`main.output == running`).
- 단위는 `World::new`가 받은 `units`로 찾는다. 조건 글의 단위는 해석기가 찾아보지 않은 철자이기 때문이다(`hbs_script.md` 2절).
- 쌍둥이 조건의 낱말은 목록에 대어 보지 않는다. 변수에는 선언된 목록이 없다.

### 7.2 평가

- 왼쪽의 값: 모델의 조건이면 그 역할의 그 읽기를 5.4절대로 읽은 그 필드의 값이다. 쌍둥이의 조건이면 그 변수의 지금 값이다(입력은 `draw`를 더한 값, 단위를 바꾸지 않는다).
- 양: `Quantity::compare(왼쪽, 값)`의 순서로 판단한다. `==`는 수가 같다는 뜻이다(철자의 같음이 아니다: `9 V == 9000 mV`). `in a .. b`는 `a <= 왼쪽`이고 `왼쪽 <= b`다(양 끝 포함, 설계 6장). `a`가 `b`보다 크면 성립하지 않는다. 비교가 실패하면 `Value(그 오류)`다.
- 낱말: `==`는 바이트가 같은 낱말, `!=`는 다른 낱말이다.
- 규칙의 조건은 모두 성립해야 성립한다. 빈 `when`은 언제나 성립한다.

## 8. 오류

| 갈래 | 어디서 | 뒤의 세계 |
|---|---|---|
| `UnknownRole(r)` | `new`: 모델이 세계에 없는 역할 `r`을 쓴다(4.3절). `invoke`: `role`이 세계에 없다 | `new`: 세계가 없다. `invoke`: 그대로 |
| `DuplicateRole(r)` | `new`: `roles`에 이름 `r`이 두 번 있다(4.1절) | 세계가 없다 |
| `UnknownName { role, name }` | `new`: 쌍둥이나 모델이 그 역할에 없는 것을 쓴다. 동작, 읽기, 필드, 상태 변수, 입력, 인자(4.2절, 4.3절) | 세계가 없다 |
| `Mismatch { role, name }` | `new`: 값이 그 자리에 맞지 않는다(4.2절, 4.3절, 7.1절). `invoke`, `advance`: 읽은 낱말이 필드의 목록 밖이다(5.4절). `name`은 그 자리의 변수, 입력, 필드다 | `new`: 세계가 없다. 그 밖: 그대로 |
| `TimeBackwards { now, to }` | `advance`: `to < now` | 그대로 |
| `Unsettled { at }` | `new`, `invoke`(동작), `advance`: 시각 `at`에서 고를 수 없다(6.2절) | `new`: 세계가 없다. 그 밖: 그대로 |
| `Value(e)` | 정확한 수의 계산이 답이 없다: 입력의 덧셈, 필드 단위로의 변환, 비교(`hbs_schema.md` 4.4절) | `new`: 세계가 없다. 그 밖: 그대로 |
| `NotInThisStage` | 골격의 세 본문 | (골격에는 세계가 없다) |

- "그대로"는 호출 앞의 세계와 `==`로 같다는 뜻이다. 실패한 호출은 반쯤 적용된 상태를 남기지 않는다.
- 4.4절의 꼴을 어긴 손 지은 값의 갈래는 계약이 아니다.

## 9. 보장

1. 쌍둥이는 타입과 모델이 적은 것만 한다. 잡음, 전류 제한, 트립, 정격, 결함 모드가 없다. 이름이나 낱말(`unknown`, `tripped`)에서 뜻을 읽지 않는다.
2. 같은 역할, 같은 모델, 같은 단위 표, 같은 호출 순서는 같은 답과 같은 세계(`==`)를 준다. 벽시계, 난수, 주소, 맵의 순서에 기대지 않는다(계획 3.12절 규칙 7).
3. 시계는 `advance`로만 움직인다. 쌍둥이는 기다리지 않는다.
4. `advance`는 나누어도 같다: 호출 없이 `advance(a)` 다음 `advance(b)`를 한 세계는 `advance(b)`만 한 세계와 같다(`a <= b`).
5. 읽기, `Unsupported`, `Rejected`, `Err`는 세계를 바꾸지 않는다.
6. 읽기의 값은 필드의 단위로 정확히 옮긴 값이고 출처는 타입이 선언한 출처다. 반올림하지 않는다. 쌍둥이 항목이 주지 않는 필드는 없다.
7. 어떤 입력에도 panic하지 않는다. 손으로 지은 타입과 모델도 그렇다.
8. 규칙의 `draw`는 조건이 `t0`에 참이 되어 그 뒤 계속 참일 때 정확히 `t0 + after`에 나타나고, 조건이 거짓이 되는 그 시각에 빠진다. 그 전에 거짓이 되면 활성화는 사라진다.

## 10. 호출자가 가정하면 안 되는 것

- 시뮬레이션 통과가 드라이버나 벤치를 검증한다(설계 13장). 쌍둥이는 테스트, 계획, 엔진을 돌릴 뿐이다.
- 쌍둥이가 실제 계측기가 거부할 값을 거부한다. 정격은 계약 24다. 한계 밖의 인자도 받는다: 거부는 가드의 일이고, 가드를 지나지 않은 호출이 쌍둥이에 닿았다면 그것은 호스트나 엔진의 결함이다.
- 이 단계의 쌍둥이에 결함 모드, 트립, 전류 제한이 있다(안전 관문, TS-19).
- 쌍둥이가 타입의 모든 동작과 읽기를 모형으로 가진다. 없으면 `Unsupported`다.
- 읽기의 답에 그 읽기의 모든 필드가 있다.
- 입력의 값이 바탕값의 철자를 지킨다. 더한 결과의 자릿수는 `hbs_schema.md` 4.4절의 규칙이다(`0 A`에 `250 mA`를 더하면 `0.25 A`).
- 4.4절의 꼴을 어긴 손 지은 값에 대한 오류의 갈래. `Rejected::detail`의 글. `Debug` 출력의 모양.
- `advance`가 무엇이 바뀌었는지 알린다. 사건은 묶음 B와 계약 24다.
- `advance`의 비용. 지나는 활성화 시각의 수에 비례할 수 있다.
- 세계가 받은 `roles`의 순서에 뜻이 있다. 이름으로만 찾는다.

## 11. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| `World::new`, `advance`, `invoke`의 본문 | 구현 꾸러미 S1-10(1단계 물결 3). 본문과 함께 `NotInThisStage`가 없어진다 |
| 다른 네 타입의 쌍둥이(`relay`, `debugger`, `console`, `can`), 사건과 `emit`, 콘솔 줄, 메모리 값, 스트림 | 계약 24 |
| 결함 모드, 트립, 전류 제한, 보호, 정격, 잡음 | 계약 24(안전 관문의 쌍둥이 결함 모드, TS-19) |
| 읽기의 인자, 다른 조건 꼴 | 계약 22, 24 |
| 실제 속도로 맞춰 보기 | UI 상태(설계 7장). 이 크레이트에는 없다 |

## 12. 다른 계약과의 경계

- 타입과 쌍둥이 데이터는 계약 17(`hbs_catalog.md`)이다. 복호기는 이름과 꼴을 보고 값의 타입은 보지 않는다. 이 크레이트가 값의 타입을 본다(4.2절, 7.1절).
- 모델 데이터는 계약 16(`hbs_bench.md`)이다. 복호기는 조건의 구문과 피연산자의 꼴을 본다. 역할, 읽기, 필드, 상태 변수, 입력이 있는지와 값의 타입은 이 크레이트가 본다(4.3절).
- 조건은 계약 15의 `Condition`이다. 이 크레이트는 조건 글을 해석하지 않는다.
- 엔진(계약 21)은 이 크레이트에 의존하지 않는다. 엔진의 시나리오 시험만 dev 의존으로 이 세계를 쌍둥이 포트로 쓴다(`tools/policy/layers.json`의 `hbs_engine` 예외). 가드는 쌍둥이 앞에서 거부한다.
- 가상 시간 규약은 계약 18(계획 3.12절)이다. 호스트는 `sim.advance { to_ns }`를 `advance(Nanos(to_ns))`로, `device.invoke`를 `invoke`로, `device.safe`를 저장된 안전 계획의 항목마다 `invoke(역할, target, [])`로 옮긴다. 답을 전송으로 옮기는 일, 시각과 시계를 붙이는 일, 오류를 사람에게 보이는 일은 호스트 부분이다.
- 호스트는 `roles`를 DUT 프로필의 역할로, 타입을 레지스트리에서 찾은 타입으로, `model`을 프로필의 `sim`이 가리키는 모델로, `units`를 레지스트리의 단위 표로 짓는다.

## 13. 기준 표

S1-10이 시험으로 옮기는 기대값이다. 이 문서의 3~7절과 아래 fixture의 사실에서 손으로 셌다. 그 사실(타입의 변수와 처음 값, 동작과 인자, 읽기와 필드와 단위와 출처, 쌍둥이 항목, 두 모델의 규칙과 시작 상태, 단위 표의 철자)은 `crates/hbs_sim/tests/premises/`가 확인한다. fixture가 그 사실 하나를 바꾸면 거기서 실패하고, 이 표는 같은 계약 변경에서 다시 쓴다.

적는 법:

- `S`는 `hbs_catalog::fixtures::supply_v1()`, `A`는 `hbs_bench::fixtures::sim_board_a()`, `F`는 `sim_board_a_foreign()`이다. 단위 표는 `UnitTable::product()`다.
- 세계는 따로 적지 않으면 `World::new(&[SimRole { role: main, device_type: S }], Some(&A), &units)`이다.
- 양은 `수 단위`로 적고 그 철자 그대로다: `12 V`는 mantissa 12, scale 0, 단위 `V`이고, `0.25 A`는 mantissa 25, scale 2, 단위 `A`다. 단위는 단위 표의 그 `Unit`이다.
- 시각은 ns다. `p`는 100 000 000이다.
- 읽기의 답은 `필드 = 값`을 순서대로 적는다. 출처는 `voltage`와 `current`가 `measured`, `setpoint`와 `output`이 `setpoint_readback`이다.
- `set(12 V, 2 A)`는 `invoke(main, set, [(voltage, 12 V), (limit, 2 A)])`이다. 인자 없는 호출은 `invoke(main, 이름, [])`이다.

### 13.1 시작

| 모델 | `now()` | `voltage` | `current` | `setpoint` | `output` |
|---|---|---|---|---|---|
| `Some(&A)` | 0 | `voltage = 0 V` | `current = 0 A` | `voltage = 0 V`, `limit = 0 A` | `output = off` |
| `None` | 0 | `voltage = 0 V` | `current = 0 A` | `voltage = 0 V`, `limit = 0 A` | `output = off` |
| `Some(&F)` | 0 | `voltage = 0 V` | `current = 0 A` | `voltage = 30 V`, `limit = 5 A` | `output = off` |

- `F`의 쌍둥이는 30 V에서 시작하지만 출력이 꺼져 있어 `voltage` 읽기는 `otherwise`의 `0 V`이고, 규칙은 성립하지 않는다.
- `World::new(&[], None, &units)`는 쌍둥이 없는 세계이고 `now()`는 0이다.

### 13.2 `pass`가 쌍둥이에 하는 호출

계획 1.3절 `pass`의 시간표를 쌍둥이의 호출로 옮긴 것이다. 엔진이 보내는 순서이고 호스트가 하는 일(안전 계획 저장, 열기, 닫기)은 뺐다.

| # | 시각 | 호출 | 답 |
|---|---|---|---|
| 1 | 0 | `set(12 V, 2 A)` | `Done { [] }` |
| 2 | 0 | `setpoint` (사전 조건 읽기) | `voltage = 12 V`, `limit = 2 A` |
| 3 | 0 | `on` | `Done { [] }` |
| 4 | 0 | `current`, 그다음 `voltage` | `current = 0 A`; `voltage = 12 V` |
| 5 | | `advance(p)` | `Ok(p)` |
| 6 | p | `current`, `voltage` | `0 A`; `12 V` |
| 7 | | `advance(2p)`, 그다음 `current`, `voltage` | `Ok(2p)`; `0 A`; `12 V` |
| 8 | | `advance(3p)`, 그다음 `current`, `voltage` | `Ok(3p)`; `0.25 A`; `12 V` |
| 9 | | `advance(kp)`, 그다음 `voltage`. k = 4, 5, ..., 10 | `Ok(kp)`; `12 V` |
| 10 | | `advance(11p)` (`wait 100 ms`) | `Ok(1 100 000 000)` |
| 11 | 11p | `output` | `output = on` |
| 12 | 11p | `off` (teardown) | `Done { [] }` |
| 13 | 11p | `off` (안전 계획의 `target`) | `Done { [] }` |
| 14 | 11p | `output` (확인 읽기) | `output = off` |

- 12 뒤의 `current`는 `0 A`, `voltage`는 `0 V`다(출력이 꺼져 `otherwise`).
- `fail_current`는 1~8과 같고, 9에서도 시각마다 `current`(`0.25 A`)와 `voltage`(`12 V`)를 읽는다. 10~11이 없고 10p에서 `off` 둘과 `output`(`off`)이다.
- `foreign_setpoint`(세계 `Some(&F)`)는 시각 0에서 `setpoint`(`voltage = 30 V`, `limit = 5 A`), 엔진이 `on`을 거부하므로 그다음 `output`(`off`), `off`, `off`, `output`(`off`)이다.
- `no_verdict`는 `invoke(main, set, [(voltage, 5 V), (limit, 2 A)])`, `setpoint`(`voltage = 5 V`, `limit = 2 A`), `on`, `advance(p)`, `off`, `off`, `output`(`off`)이다.

### 13.3 규칙의 시간 (ACC-1.10)

세계마다 새로 짓고, 따로 적지 않으면 시각 0에 `set(12 V, 2 A)`와 `on`을 먼저 부른다. "→"의 오른쪽은 그 시각의 `current` 읽기다.

| # | 호출 | 답 |
|---|---|---|
| a | `advance(299 999 999)` → ; `advance(3p)` → | `0 A`; `0.25 A`. `on + 300 ms`에 정확히 나타난다 |
| b | `advance(2p)`, `off`, `advance(250 000 000)`, `on` → ; `advance(3p)` → ; `advance(549 999 999)` → ; `advance(550 000 000)` → | `0 A`; `0 A`; `0 A`; `0.25 A`. 300 ms 전의 `off`가 활성화를 없앴고, 250 ms의 `on`부터 다시 센다 |
| c | `advance(5p)` → ; `off` → ; `on` → ; `advance(799 999 999)` → ; `advance(8p)` → | `0.25 A`; `0 A`; `0 A`; `0 A`; `0.25 A`. `off`의 시각에 빠지고, 같은 시각의 `on`은 처음부터 다시 기다린다 |
| d | `advance(4p)` → ; `invoke(main, set, [(voltage, 5 V), (limit, 2 A)])` → ; `advance(10p)` → ; `set(12 V, 2 A)` → ; `advance(1 299 999 999)` → ; `advance(13p)` → | `0.25 A`; `0 A`; `0 A`; `0 A`; `0 A`; `0.25 A`. 전압이 9 V 아래로 내려간 시각에 빠진다 |
| e | (`no_verdict`) 시각 0에 `set(12 V, 2 A)` 대신 `invoke(main, set, [(voltage, 5 V), (limit, 2 A)])`, `on`. `advance(3p)` → ; `advance(10p)` → | `0 A`; `0 A`. 규칙은 성립하지 않는다 |
| f | `set` 대신 `invoke(main, set, [(voltage, 9000 mV), (limit, 2 A)])`, `on`. `voltage` 읽기; `advance(3p)` → | `voltage = 9 V`; `0.25 A`. `>=`의 경계는 포함하고, 비교는 철자가 아니라 수로 한다 |
| g | `set` 대신 `invoke(main, set, [(voltage, 8999 mV), (limit, 2 A)])`, `on`. `voltage` 읽기; `advance(10p)` → | `voltage = 8.999 V`; `0 A` |
| h | 세계 `Some(&F)`. `set` 없이 시각 0에 `on`. `voltage` 읽기; `advance(3p)` → | `voltage = 30 V`; `0.25 A`. 쌍둥이는 남은 30 V를 거부하지 않는다(거부는 가드의 일) |
| i | (`fail_teardown`) 시각 0의 `current` → ; `off`, `set(12 V, 2 A)`, `on`, `advance(3p)` → | `0 A`; `0.25 A`. 첫 테스트의 `off`가 대기를 없앴고, 둘째 테스트의 `on`부터 300 ms다 |
| j | 세계 X: `advance(p)`, `advance(2p)`, `advance(3p)`. 세계 Y: `advance(3p)` | 두 세계가 `==`로 같다. `current`는 둘 다 `0.25 A` |
| k | 세계 `None`(모델 없음). `advance(10p)` → | `0 A`. 규칙이 없다 |

### 13.4 `Done`이 아닌 답

세계는 13.1절의 `Some(&A)`이고 시각 0이다. 각 행 뒤의 세계는 호출 앞의 세계와 `==`로 같다(9절 5).

| # | 호출 | 답 |
|---|---|---|
| 1 | 역할 `main`의 타입이 `registry_with_destructive().types()[0]`인 세계에서 `invoke(main, erase, [])` | `Ok(Unsupported)`. 타입에 동작이 있고 쌍둥이에 항목이 없다 |
| 2 | `invoke(main, trip, [])` | `Ok(Unsupported)`. 그런 멤버가 없다 |
| 3 | `invoke(main, set, [(voltage, 12 V)])` | `Ok(Rejected { .. })`. `limit`이 없다 |
| 4 | `invoke(main, set, [(voltage, 12 V), (limit, 2 A), (ramp, 1 s)])` | `Ok(Rejected { .. })`. 없는 인자 |
| 5 | `invoke(main, set, [(voltage, 12 V), (voltage, 12 V), (limit, 2 A)])` | `Ok(Rejected { .. })`. 두 번 |
| 6 | `invoke(main, set, [(voltage, 2 A), (limit, 2 A)])` | `Ok(Rejected { .. })`. 차원 |
| 7 | `invoke(main, set, [(voltage, Value::Word(on)), (limit, 2 A)])` | `Ok(Rejected { .. })`. 종류 |
| 8 | `invoke(main, on, [(voltage, 12 V)])` | `Ok(Rejected { .. })`. `on`에는 인자가 없다 |
| 9 | `invoke(main, output, [(output, Value::Word(on))])` | `Ok(Rejected { .. })`. 읽기는 인자를 받지 않는다 |
| 10 | `invoke(aux, output, [])` | `Err(UnknownRole(aux))` |
| 11 | `advance(Nanos(0))` | `Ok(Nanos(0))`. 같은 시각 |
| 12 | `advance(p)` 뒤 `advance(Nanos(99 999 999))` | `Err(TimeBackwards { now: p, to: 99 999 999 })`. `now()`는 `p` 그대로 |

### 13.5 거부와 고를 수 없는 시각

역할은 `[main: S]`이고 모델은 `A`나 `F`를 고친 값이다. 조건은 `hbs_script::fixtures::condition`으로 짓고, 모델 조건 둘(`main.output == on`, `main.voltage >= 9 V`)을 "첫째", "둘째"라 부른다.

| # | 입력 | 답 |
|---|---|---|
| 1 | 역할 `[main: S, main: S]`, 모델 `None` | `Err(DuplicateRole(main))` |
| 2 | 역할 `[]`, 모델 `A` | `Err(UnknownRole(main))`(첫째 조건) |
| 3 | 역할 `[aux: S]`, 모델 `F` | `Err(UnknownRole(main))`(`initial`이 규칙보다 먼저다) |
| 4 | `F`의 시작 값을 `[(current, 1 A)]`로 | `Err(UnknownName { main, current })`. 입력은 시작 값을 받지 않는다 |
| 5 | `F`의 시작 값을 `[(output, 30 V)]`로 | `Err(Mismatch { main, output })` |
| 6 | `F`의 시작 값을 `[(voltage, Value::Word(on))]`로 | `Err(Mismatch { main, voltage })` |
| 7 | `A`의 첫째 조건을 `main.temperature > 1 V`로 | `Err(UnknownName { main, temperature })` |
| 8 | `A`의 첫째 조건을 `main.setpoint >= 9 V`로 | `Err(UnknownName { main, setpoint })` |
| 9 | `A`의 첫째 조건을 `main.setpoint.voltage >= 9 V`로 | `Ok`. 필드를 쓴 조건은 받는다. 시작 설정값 0 V는 9 V 아래라 규칙은 쉼이다 |
| 10 | `A`의 둘째 조건을 `main.voltage >= 9 A`로 | `Err(Mismatch { main, voltage })` |
| 11 | `A`의 둘째 조건을 `main.voltage >= 9 Ms`로 | `Err(Mismatch { main, voltage })`. 단위 표에 없다 |
| 12 | `A`의 둘째 조건을 `main.voltage >= 9`로 | `Err(Mismatch { main, voltage })`. 단위 없는 수 |
| 13 | `A`의 첫째 조건을 `main.output == running`으로 | `Err(Mismatch { main, output })`. 목록 밖의 낱말 |
| 14 | `A`의 첫째 조건을 `main.output < on`으로 | `Err(Mismatch { main, output })` |
| 15 | `A`의 효과를 `Draw { main, voltage, 250 mA }`로 | `Err(UnknownName { main, voltage })`. 상태 변수는 입력이 아니다 |
| 16 | `A`의 효과를 `Draw { main, current, 250 mV }`로 | `Err(Mismatch { main, current })` |
| 17 | `A`의 효과를 `Draw { aux, current, 250 mA }`로 | `Err(UnknownRole(aux))` |
| 18 | `S`의 상태 변수 `output`의 처음 값을 `Value::Int(0)`으로, 모델 `A` | `Err(Mismatch { main, output })`(쌍둥이를 모델보다 먼저 본다) |
| 19 | `S`의 쌍둥이 동작 `on`의 `set`을 `output = Literal(12 V)`로 | `Err(Mismatch { main, output })` |
| 20 | `S`의 쌍둥이 동작 `set`의 `set`을 `voltage = Param(limit)`, `limit = Param(limit)`로 | `Err(Mismatch { main, voltage })` |
| 21 | `S`의 쌍둥이 읽기 `voltage`의 값을 `Var(output)`으로 | `Err(Mismatch { main, voltage })` |
| 22 | 모델: 시작 값 `main`의 `output = on`, 규칙 하나 `when = [main.current < 0.1 A]`, `after` 0, `Draw { main, current, 250 mA }` | `Err(Unsettled { at: Nanos(0) })` |
| 23 | 모델: 22의 규칙 하나만(시작 값 없음). 세계를 지은 뒤 `invoke(main, on, [])`, 그다음 `output` | `World::new`는 `Ok`(출력이 꺼져 `current` 읽기가 언제나 `0 A`라 규칙이 살아 있는 채 멈춘다). `on`은 `Err(Unsettled { at: Nanos(0) })`이고 세계는 그대로다. `output`은 `off` |
| 24 | 모델: 규칙 둘. 첫째 `when = [main.output == on]`, `after` 300 ms, `Draw { main, current, 250 mA }`. 둘째 `when = [main.current >= 0.1 A]`, `after` 0, `Draw { main, current, -250 mA }`. 시각 0에 `on`, 그다음 `advance(3p)`, 그다음 `advance(299 999 999)` | `on`은 `Done`. `advance(3p)`는 `Err(Unsettled { at: Nanos(300 000 000) })`이고 `now()`는 0 그대로. `advance(299 999 999)`는 `Ok` |
| 25 | 모델: 시작 값 `main`의 `output = running`, 규칙 없음. `voltage`, 그다음 `output` | `World::new`는 `Ok`. `voltage = 0 V`(`output == on`이 성립하지 않아 `otherwise`). `output`은 `Err(Mismatch { main, output })` |

- 22: 시각 0의 첫 목록은 [쉼]이다. `current`가 `0 A`(출력이 켜져 입력 그대로)라 [살아 있음], 그러면 `0.25 A`라 [쉼]: 첫 목록이 다시 나온다.
- 24: 시각 300 ms의 차례는 [대기, 쉼] → [살아 있음, 쉼] → [살아 있음, 살아 있음] → [살아 있음, 쉼]이고 마지막 목록이 다시 나온 것이다.

## 14. 구현 꾸러미가 닫는 것

S1-10이 읽는 계약 문서는 이것과 `hbs_catalog.md`, `hbs_bench.md`다(양의 계산은 `hbs_schema.md` 4.4절). S1-2(`Quantity`의 계산)가 병합된 뒤에 시작한다. 복호기와 조건 해석기는 부르지 않는다: 시험의 입력은 fixture다. ACC-1.10의 시뮬레이션 부분을 닫는다.

- 13절의 행마다 시험 하나 이상. 값은 `==`로 견준다: 양의 철자(mantissa, scale, 단위), 출처, 필드 순서까지.
- 규칙의 시간(13.3절): `draw`가 `on + 300 ms`에 정확히 나타난다, 그 전의 `off`가 없앤다, `off`의 시각에 빠진다, `initial`이 타입의 처음 값을 바꾼다, 1.3절 시나리오의 읽기 값.
- 속성 시험(실패 기록 파일이 소스 옆에 생기지 않게 `failure_persistence: None`). 호출은 `set`(몇 가지 전압), `on`, `off`, 네 읽기, `advance`(앞으로 가는 시각)를 섞는다.
  - 결정성: 같은 호출 열을 두 세계에 하면 답과 세계가 같다.
  - `advance`를 나누어도 같다(9절 4).
  - 읽기, `Unsupported`, `Rejected`, `Err`는 세계를 바꾸지 않는다(9절 5).
  - panic이 없다(9절 7).
- 8절의 갈래마다(`NotInThisStage` 빼고) 그것을 내는 사례 하나 이상. 13.5절이 그 사례다.
- 골격의 시험 가운데 `NotInThisStage`를 확인하는 `tests/skeleton/`은 본문을 채울 때 그 동작의 시험으로 바꾼다. `tests/surface/`의 갈래 목록이 그 갈래를 이름으로 쓰므로 갈래를 없앨 때 함께 고친다.
- 엔진의 시나리오 시험(S1-11)과 시뮬레이터 호스트(S1-14)가 이 세계를 쓴다. 그 꾸러미의 기준(기록과 대화록)이 이 문서와 어긋나 보이면 고치지 않고 보고한다.
- 이 문서와 `fixtures/`는 고칠 수 없다. 틀려 보이는 기준은 고치지 않고 보고한다.

## 15. 만든 방법

- 13절의 표는 3~7절의 규칙과 `tests/premises/`가 확인하는 fixture의 사실에서 손으로 셌다. 코드가 계산한 값은 없다(이 가지의 `hbs_schema`는 계산이 골격이라 계산할 수도 없다).
- 양은 `hbs_schema.md` 4.4절의 규칙으로 손으로 옮겼다: `0 A` + `250 mA` = `0.25 A`(scale은 두 scale 가운데 큰 2), `9000 mV`를 `V`로는 `9 V`(9000 × 0.001이 정확한 가장 작은 scale은 0), `8999 mV`를 `V`로는 `8.999 V`(scale 3), `12 V`를 `V`로는 `12 V`.
- 시간표는 계획 1.3절의 `pass`, `fail_current`, `fail_teardown`, `foreign_setpoint`, `no_verdict`에서 쌍둥이에 닿는 호출만 골랐다. 엔진이 표본을 묻는 순서는 계획 2.3절(줄 순서, 시각 `d`, `d + p`, ..., `d + T`)이다.
- 13.5절 22~24의 차례는 6.2절의 표를 손으로 따라가 적었다.

## 16. 계획의 글자보다 더 정한 것

S1-10이 이 문서만 읽고 구현하므로 계약 단위가 정했다. 주도 세션의 확인이 필요하다.

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `SimError`에 갈래 셋을 더했다: `DuplicateRole`(역할 이름이 겹친다, FB-8), `Mismatch`(값이 자리에 맞지 않는다), `Unsettled`(같은 시각에 끝없이 도는 규칙) | 계획의 목록은 `UnknownRole`, `UnknownName`, `TimeBackwards`, `Value`, `NotInThisStage`다. 계약 16, 17은 "역할, 이름, 값의 타입은 `hbs_sim`이 본다"고 넘겼다. `Value(QuantityError)`는 낱말과 양의 어긋남을 담지 못한다 |
| 2 | 변수의 종류는 처음 값에서 온다(양의 차원, 또는 낱말). `World::new`가 쌍둥이 식, 쌍둥이 조건, 모델의 시작 값과 조건과 `draw`를 종류에 대어 본다. 순서와 첫 실패(4절) | 계획: "`World::new` (names)". 계약 17: "복호기는 식의 값이 필드나 변수의 타입에 맞는지 보지 않는다" |
| 3 | 모델의 시작 값은 상태 변수만 받는다. 입력은 규칙이 몬다 | 계획 1.2절: "`[initial.main]` ... state values". 설계 3장 |
| 4 | 입력의 값 = 바탕값 + 살아 있는 `draw`, 규칙 순서와 효과 순서의 `checked_add`, 단위는 바탕값의 단위 | 계획: "each `draw` adds its value to the named input". 계획 1.3절: "`0 A` plus `250 mA` converted to `A`" |
| 5 | 동작의 `set`은 동작 앞의 상태로 모두 계산한 뒤 한꺼번에 넣는다 | 계획: "A verb applies its `set` entries at once" |
| 6 | 타입에 없는 멤버, 쌍둥이 항목이 없는 멤버, 사건 읽기는 `Unsupported`다 | 계획(호스트): "`unsupported` ... for a member the type does not have". 계약 17: "항목이 없는 동작이나 읽기를 시뮬레이터가 어떻게 답하는지는 계약 44의 일" |
| 7 | 인자의 확인(없는 인자, 두 번, 빠진 인자, 타입)은 `Rejected`다. 읽기에 인자가 있으면 `Rejected`다. 인자의 값은 받은 그대로 넣는다 | 계획의 `TwinReply::Rejected { detail }`. 뜻은 정하지 않았다 |
| 8 | 읽기의 답은 쌍둥이 항목이 주는 필드만, 타입의 필드 순서로 든다 | 계획: "A reading returns its fields" |
| 9 | 낱말 필드의 목록 밖 낱말은 읽을 때 `Mismatch`다. 모델 조건의 낱말은 지을 때 필드의 목록에 대어 본다. 쌍둥이 조건의 낱말은 대어 보지 않는다 | 정하지 않았다. 설계 1장: 선언한 대로만 안다 |
| 10 | 규칙의 상태(쉼, 대기, 살아 있음)와 6.1절의 표. 고르기는 모든 규칙을 한꺼번에 평가하는 차례의 반복이고, 같은 목록이 다시 나오면 `Unsettled`다 | 계획: "active from `t0 + after` when all its conditions became true at `t0` and stayed true ... Rule conditions are evaluated on twin readings after every verb and every time step" |
| 11 | `advance`는 활성화 시각을 차례로 지나고 `to`에서 멈춘다. 나누어도 같다. `to == now`는 받는다. `u64`를 넘는 활성화 시각에는 닿지 않는다 | 계획 3.12절 규칙 1~3. 0만큼의 `sim.advance`는 호스트가 보내지 않는다 |
| 12 | 조건: 양의 `==`는 수의 같음, `in`은 양 끝 포함, 낱말은 `==`와 `!=`만, 단위 없는 수는 받지 않는다, 단위는 `units`로 찾는다 | 계획 2.4절은 문법만 준다. 설계 6장: `lo .. hi`는 양 끝을 포함한다. `.hbt`의 `eq-needs-tolerance`는 계획기(계약 43)의 규칙이고 측정값이 아닌 모델 조건에는 두지 않았다 |
| 13 | 모델 조건의 왼쪽 값은 쌍둥이의 읽기(그 `when`과 `otherwise`, 필드 단위로의 변환을 거친 값)다. 필드를 쓰지 않은 조건은 읽기 이름의 필드를 본다 | 계획: "Rule conditions are evaluated on twin readings". 계약 17: 값 하나짜리 읽기의 필드 이름은 읽기 이름이다 |
| 14 | 실패한 호출(`Err`)은 세계를 바꾸지 않는다 | 정하지 않았다 |
| 15 | 복호기가 보장하는 꼴을 어긴 손 지은 값은 오류로 거부하고 그 갈래는 계약이 아니다. 같은 이름이 둘인 손 지은 값은 목록의 처음 것을 쓴다(`DeviceType::verb`와 같다). 역할 이름의 겹침만 거부한다 | 정하지 않았다. 계약 17은 `verb`, `reading`에서 처음 것을 쓴다고 정했다 |
| 16 | 기준 표(13절)의 사례와 이름: 없는 멤버 `trip`, 없는 인자 `ramp`, 없는 역할 `aux`, 없는 읽기 `temperature`, 목록 밖 낱말 `running`, 고를 수 없는 두 모델 | 계획: "a table test of the rule timing ... the reading spellings of section 1.3; determinism" |
