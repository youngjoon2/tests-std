# 접점 44: 쌍둥이 모델과 시뮬레이터 호스트의 부분집합 (`hbs_sim`, `hbs_simhost`)

계약 44의 설명 문서다. 1~16절은 순수 부분(`hbs_sim`: 쌍둥이 해석기, DUT 규칙, 가상 시간)이다. 17~27절은 호스트 부분(`hbs_simhost`: 시뮬레이터 호스트 `hbs-sim.exe`의 인자, 시작, 서빙, 끝남)이다. 순수 부분의 코드는 `crates/hbs_sim/`에, 호스트 부분은 `crates/hbs_simhost/`에 있다(호스트 부분의 상태는 17절). 두 크레이트에는 fixture가 없다: 시험은 계약 16, 17의 fixture와 계약 18의 기준 대화록을 쓴다.

- 크레이트: `hbs_sim`. 순수 계층의 다섯째 층이다. `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`에 의존하고 허가된 예외는 없다. 시험에서만 `proptest`를 쓴다. `hbs_plan`, `hbs_engine`, 드라이버 크레이트, 기술 파일 해석기에 의존하지 않는다(설계 11 규칙 6, `architecture/quality-rules.md` TS-7).
- 하는 일: 역할마다 타입의 쌍둥이 하나를 짓는다. DUT 시뮬레이션 모델의 시작 상태와 규칙으로 쌍둥이들을 잇는다. 가상 시계 위에서 동작과 읽기의 호출에 답하고, 요청받은 시각까지 규칙을 적용한다.
- 하지 않는 일: 파일을 읽지 않는다. 프로토콜을 모른다(호스트 부분). 벽시계를 읽지 않고 난수를 쓰지 않는다. 한계를 보지 않는다: 한계 밖 호출을 거부하는 것은 엔진의 가드다(계약 21). 이름이나 열거 낱말에서 뜻을 읽지 않는다.
- 상태: 순수 부분은 구현되었다(구현 꾸러미 S1-10, ACC-1.10의 시뮬레이션 부분). 2절의 표면은 모두 3~8절대로 동작한다. "이 단계에 없음"을 돌려주는 갈래는 없다. 6.2절의 정착 차례 상한은 후속 꾸러미 S1-10b가, 6.3절의 활성화 상한은 단계 전체 검토의 수정 꾸러미 S1-F3이 넣었다. 호스트 부분의 상태는 17절에 있다.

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

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 16절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 9절 53, 12절).

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Name`, `Nanos`, `Origin`, `QuantityError`, `UnitTable`, `Value`는 `hbs_schema`의 것이고 `DeviceType`은 `hbs_catalog`의 것, `SimModel`은 `hbs_bench`의 것이다. 이 크레이트는 다시 내보내지 않는다.

```rust
pub struct SimRole<'a> { pub role: &'a Name, pub device_type: &'a DeviceType }        // + Copy
pub enum SimError { UnknownRole(Name), DuplicateRole(Name), UnknownName { role: Name, name: Name },
    Mismatch { role: Name, name: Name }, TimeBackwards { now: Nanos, to: Nanos }, Unsettled { at: Nanos },
    TooManyActivations { at: Nanos }, Value(QuantityError) }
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
- 모델 조건의 뒤 계약 피연산자 꼴과 뒤 계약의 효과 꼴은 이 세계가 읽는 이름을 대지 않으므로, 그런 규칙으로는 시작 시각을 고를 수 없다: `World::new`가 `Unsettled { at: Nanos(0) }`으로 거부한다. 1단계에서는 그런 값을 지을 수 없다(꾸러미 S1-C 결정 12절, S1-10의 4).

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
4. 한 시각에서 상태를 바꾸는 차례의 수에는 크레이트의 코드 상수 상한이 있다(`AGENTS.md` 11절, `src/run.rs`의 `MAX_CHANGING_ROUNDS`). 규칙이 n개면 3번의 되풀이가 오기 전에 목록이 4^n개까지 나올 수 있어서(계수기의 자리처럼 서로를 켜고 끄는 규칙들), 되풀이만으로는 차례가 사실상 끝나지 않을 수 있기 때문이다. 상한만큼 상태를 바꾼 뒤의 차례가 또 상태를 바꾸면 그 차례는 받지 않고 이 시각은 고를 수 없다: `Unsettled { at: t }`. 3번의 되풀이와 같은 답이고 새 갈래는 없다. 같은 시각에 기억하는 목록의 수도 이 상한으로 묶인다. 상한의 값은 계약이 아니다(10절). 그 값과 이유는 그 상수의 주석에 있다(꾸러미 S1-C 결정 12절, S1-10의 2. 결정 15절, S1-10b의 1).
5. 평가 중의 오류(`Value`, 읽기의 `Mismatch`)는 그대로 고르기의 오류다.

지연이 0보다 큰 규칙은 같은 시각에 끝없이 돌지 않는다: 다시 성립하면 대기로 들어가 다음 활성화가 뒤의 시각에 놓인다.

### 6.3 시간 움직이기 (`World::advance`)

`advance(to)`:

1. `to < now`면 `Err(TimeBackwards { now, to })`이고 아무것도 바뀌지 않는다.
2. 대기 중인 규칙의 활성화 시각 `t0 + after` 가운데 `to` 이하인 것이 있는 동안: 가장 이른 시각 `t`로 `now`를 옮기고 `t`에서 고른다.
   - 한 `advance`가 지나는 활성화 시각의 수에는 크레이트의 코드 상수 상한이 있다(`AGENTS.md` 11절, `src/world.rs`의 `MAX_ACTIVATIONS`). 지나는 수는 요청한 시각만이 아니라 모델이 정한다: 자기 `draw`가 자기 조건을 거짓으로 만드는 규칙은 활성화한 그 시각부터 다시 기다리므로, 지연이 1 ns면 1 ns마다 오고 10 s의 `advance` 하나가 100억 시각을 고른다. 한 시각의 고르기는 6.2절 4번이 이미 묶으므로 이 상한으로 `advance` 하나의 일도 묶인다.
   - 상한만큼 지난 뒤 `to` 이하에 활성화 시각이 또 있으면 `Err(TooManyActivations { at: 그 시각 })`이고 세계는 `advance` 앞 그대로다(`now`도). `at`은 상한 뒤의 첫 활성화 시각이다. 그 앞의 시각은 모두 고를 수 있었으므로 `at`보다 앞 시각까지의 `advance`는 받아들여진다.
   - 셈은 `advance`마다 새로 시작한다. 상한 검사는 (상한 + 1)번째 시각을 고르기 전에 한다. 그래서 그 앞의 시각에서 고르기가 실패하면 그 오류(`Unsettled` 같은 것)가 먼저 나온다.
   - 상한의 값과 이유는 그 상수의 주석에 있다(꾸러미 S1-R 판정, S1-F3의 arch-1).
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
- 단락 평가가 없다. 규칙의 `when`, 쌍둥이 읽기의 `when`, `in`의 양 끝은 앞의 것이 거짓이어도 모두 평가한다. 그래서 평가 오류(`Value`, `Mismatch`)가 다른 조건의 값이나 조건의 순서에 가려지지 않는다(꾸러미 S1-C 결정 12절, S1-10의 1).

## 8. 오류

| 갈래 | 어디서 | 뒤의 세계 |
|---|---|---|
| `UnknownRole(r)` | `new`: 모델이 세계에 없는 역할 `r`을 쓴다(4.3절). `invoke`: `role`이 세계에 없다 | `new`: 세계가 없다. `invoke`: 그대로 |
| `DuplicateRole(r)` | `new`: `roles`에 이름 `r`이 두 번 있다(4.1절) | 세계가 없다 |
| `UnknownName { role, name }` | `new`: 쌍둥이나 모델이 그 역할에 없는 것을 쓴다. 동작, 읽기, 필드, 상태 변수, 입력, 인자(4.2절, 4.3절) | 세계가 없다 |
| `Mismatch { role, name }` | `new`: 값이 그 자리에 맞지 않는다(4.2절, 4.3절, 7.1절). `invoke`, `advance`: 읽은 낱말이 필드의 목록 밖이다(5.4절). `name`은 그 자리의 변수, 입력, 필드다 | `new`: 세계가 없다. 그 밖: 그대로 |
| `TimeBackwards { now, to }` | `advance`: `to < now` | 그대로 |
| `Unsettled { at }` | `new`, `invoke`(동작), `advance`: 시각 `at`에서 고를 수 없다(6.2절: 3번의 목록의 되풀이, 또는 4번의 차례의 상한). `new`: 뒤 계약의 꼴이 든 모델(4.4절) | `new`: 세계가 없다. 그 밖: 그대로 |
| `TooManyActivations { at }` | `advance`: `to`까지의 활성화 시각이 6.3절의 상한보다 많다. `at`은 상한 뒤의 첫 활성화 시각이다 | 그대로 |
| `Value(e)` | 정확한 수의 계산이 답이 없다: 입력의 덧셈, 필드 단위로의 변환, 비교(`hbs_schema.md` 4.4절) | `new`: 세계가 없다. 그 밖: 그대로 |

- "그대로"는 호출 앞의 세계와 `==`로 같다는 뜻이다. 실패한 호출은 반쯤 적용된 상태를 남기지 않는다.
- 4.4절의 꼴을 어긴 손 지은 값의 갈래는 계약이 아니다.

## 9. 보장

1. 쌍둥이는 타입과 모델이 적은 것만 한다. 잡음, 전류 제한, 트립, 정격, 결함 모드가 없다. 이름이나 낱말(`unknown`, `tripped`)에서 뜻을 읽지 않는다.
2. 같은 역할, 같은 모델, 같은 단위 표, 같은 호출 순서는 같은 답과 같은 세계(`==`)를 준다. 벽시계, 난수, 주소, 맵의 순서에 기대지 않는다(계획 3.12절 규칙 7).
3. 시계는 `advance`로만 움직인다. 쌍둥이는 기다리지 않는다.
4. `advance`는 나누어도 같다: 호출 없이 `advance(b)`가 받아들여지면, `advance(a)` 다음 `advance(b)`도 받아들여지고 `advance(b)`만 한 세계와 같은 세계다(`a <= b`). 거꾸로는 아니다: 6.3절의 활성화 상한 때문에, 나누면 받아들여지는 것이 한 번에는 `TooManyActivations`로 거부될 수 있다.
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
- `advance`의 비용. 지나는 활성화 시각의 수에 비례할 수 있다. 그 수는 6.3절의 상한(크레이트의 상수 `MAX_ACTIVATIONS`, 지금 10 000)까지이고, 넘으면 일을 하기 전이 아니라 상한만큼 고른 뒤에 `TooManyActivations`로 답한다.
- 6.2절 4번의 차례 상한의 값. 지금은 1024이고 크레이트의 상수(`MAX_CHANGING_ROUNDS`)다. 계약이 아니므로 그 값에 기대는 모델이나 시험을 짓지 않는다(꾸러미 S1-C 결정 15절, S1-10b의 1).
- 세계가 받은 `roles`의 순서에 뜻이 있다. 이름으로만 찾는다.

## 11. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| 다른 네 타입의 쌍둥이(`relay`, `debugger`, `console`, `can`), 사건과 `emit`, 콘솔 줄, 메모리 값, 스트림 | 계약 24 |
| 결함 모드, 트립, 전류 제한, 보호, 정격, 잡음 | 계약 24(안전 관문의 쌍둥이 결함 모드, TS-19) |
| 읽기의 인자, 다른 조건 꼴 | 계약 22, 24 |
| 실제 속도로 맞춰 보기 | UI 상태(설계 7장). 이 크레이트에는 없다 |

## 12. 다른 계약과의 경계

- 타입과 쌍둥이 데이터는 계약 17(`hbs_catalog.md`)이다. 복호기는 이름과 꼴을 보고 값의 타입은 보지 않는다. 이 크레이트가 값의 타입을 본다(4.2절, 7.1절).
- 모델 데이터는 계약 16(`hbs_bench.md`)이다. 복호기는 조건의 구문과 피연산자의 꼴을 본다. 역할, 읽기, 필드, 상태 변수, 입력이 있는지와 값의 타입은 이 크레이트가 본다(4.3절).
- 조건은 계약 15의 `Condition`이다. 이 크레이트는 조건 글을 해석하지 않는다.
- 엔진(계약 21)은 이 크레이트에 의존하지 않는다. 엔진의 시나리오 시험만 dev 의존으로 이 세계를 쌍둥이 포트로 쓴다(`tools/policy/layers.json`의 `hbs_engine` 예외). 가드는 쌍둥이 앞에서 거부한다.
- 가상 시간 규약은 계약 18(계획 3.12절)이다. 호스트는 `sim.advance { to_ns }`를 `advance(Nanos(to_ns))`로, `device.invoke`를 `invoke`로, `device.safe`를 저장된 안전 계획의 항목마다 `invoke(역할, target, [])`로 옮긴다. 답을 전송으로 옮기는 일, 시각과 시계를 붙이는 일, 오류를 알리는 일은 호스트 부분이다(21~24절).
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

## 14. 구현 꾸러미가 닫은 것

구현 꾸러미 S1-10이 ACC-1.10의 시뮬레이션 부분을 닫았다. 복호기와 조건 해석기는 부르지 않는다: 시험의 입력은 fixture다. 시험은 통합 시험 대상 하나(`tests/hbs_sim.rs`)의 모듈이다.

- 13절의 행마다 시험 하나 이상. 값은 `==`로 견준다: 양의 철자(mantissa, scale, 단위), 출처, 필드 순서까지. 13.1절은 `tests/start/`, 13.2절은 `tests/scenarios/`, 13.3절은 `tests/timing/`, 13.4절은 `tests/answers/`, 13.5절은 `tests/refusals/`다. 표가 기대는 fixture의 사실은 `tests/premises/`가 본다.
- 규칙의 시간(13.3절): `draw`가 `on + 300 ms`에 정확히 나타난다, 그 전의 `off`가 없앤다, `off`의 시각에 빠진다, `initial`이 타입의 처음 값을 바꾼다, 1.3절 시나리오의 읽기 값.
- 속성 시험(`tests/properties/`, `failure_persistence: None`). 호출은 `set`(몇 가지 전압), `on`, `off`, 네 읽기, `advance`(앞으로 가는 시각)를 섞는다.
  - 결정성: 같은 호출 열을 두 세계에 하면 답과 세계가 같다.
  - `advance`를 나누어도 같다(9절 4).
  - 읽기, `Unsupported`, `Rejected`, `Err`는 세계를 바꾸지 않는다(9절 5).
  - panic이 없다(9절 7).
- 8절의 갈래마다 그것을 내는 사례 하나 이상. 13.5절의 행, 13.4절 12행의 `TimeBackwards`, 그리고 표에 없는 `Value`의 사례(`tests/refusals/`)다.
- 기준 표가 보이지 않는 동작(5.1절의 `Unsupported`, 5.4절의 필드와 그 순서 같은 것)은 손으로 지은 타입과 모델로 본다(`tests/hand_built/`). 표면의 파생 trait과 공개 필드, 오류 갈래의 목록은 `tests/surface/`가 컴파일로 본다.
- 6.2절 4번의 정착 차례 상한과 그 경계의 시험은 후속 꾸러미 S1-10b가 넣었다(`tests/settling/`, 꾸러미 S1-C 결정 15절의 S1-10b 2). 세계 짓기, 동작, `advance` 각각에서 상한만큼 상태를 바꾸는 시각은 고르고, 한 차례 더 바꾸는 시각은 `Unsettled`다(동작과 `advance`는 세계를 바꾸지 않는다).
- 6.3절의 활성화 상한과 그 시험은 단계 전체 검토의 수정 꾸러미 S1-F3이 넣었다(`tests/activations/`, 꾸러미 S1-R 판정의 arch-1). 1 ns마다 다시 걸리는 규칙 하나의 세계에서, 상한만큼의 활성화 시각을 지나는 `advance`는 받아들여지고, 하나 더 지나는 `advance`(그리고 10 s의 `advance`)는 `TooManyActivations { at }`이고 세계와 시계가 그대로이며, 셈은 `advance`마다 새로 시작한다. 시험은 상한을 손으로 적어 하나 높거나 낮은 상한을 잡는다. `tests/surface/`의 갈래 목록에도 새 갈래가 있다.
- 엔진의 시나리오 시험(S1-11)과 시뮬레이터 호스트(S1-14)가 이 세계를 쓴다. 그 꾸러미의 기준(기록과 대화록)이 이 문서와 어긋나 보이면 고치지 않고 보고한다.
- 이 문서와 `fixtures/`는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

## 15. 만든 방법

- 13절의 표는 3~7절의 규칙과 `tests/premises/`가 확인하는 fixture의 사실에서 손으로 셌다. 코드가 계산한 값은 없다(계약을 쓸 때의 가지에서는 `hbs_schema`의 계산이 아직 없어 계산할 수도 없었다).
- 양은 `hbs_schema.md` 4.4절의 규칙으로 손으로 옮겼다: `0 A` + `250 mA` = `0.25 A`(scale은 두 scale 가운데 큰 2), `9000 mV`를 `V`로는 `9 V`(9000 × 0.001이 정확한 가장 작은 scale은 0), `8999 mV`를 `V`로는 `8.999 V`(scale 3), `12 V`를 `V`로는 `12 V`.
- 시간표는 계획 1.3절의 `pass`, `fail_current`, `fail_teardown`, `foreign_setpoint`, `no_verdict`에서 쌍둥이에 닿는 호출만 골랐다. 엔진이 표본을 묻는 순서는 계획 2.3절(줄 순서, 시각 `d`, `d + p`, ..., `d + T`)이다.
- 13.5절 22~24의 차례는 6.2절의 표를 손으로 따라가 적었다.

## 16. 계획의 글자보다 더 정한 것

S1-10이 이 문서만 읽고 구현하므로 계약 단위가 1~16을 정했다(주도 세션이 확인했다, 꾸러미 S1-C 결정 9절 53). 17부터는 S1-10과 S1-10b의 구현 보고와 그 뒤의 결정이다(결정 12절, 15절). 20은 단계 전체 검토의 수정 꾸러미 S1-F3의 것이다(꾸러미 S1-R 판정).

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `SimError`에 갈래 셋을 더했다: `DuplicateRole`(역할 이름이 겹친다, FB-8), `Mismatch`(값이 자리에 맞지 않는다), `Unsettled`(같은 시각에 끝없이 도는 규칙) | 계획의 목록은 `UnknownRole`, `UnknownName`, `TimeBackwards`, `Value`와 "이 단계에 없음" 갈래다. 계약 16, 17은 "역할, 이름, 값의 타입은 `hbs_sim`이 본다"고 넘겼다. `Value(QuantityError)`는 낱말과 양의 어긋남을 담지 못한다 |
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
| 17 | 조건은 단락 없이 모두 평가한다(7.2절) | 계약은 단락 평가를 정하지 않았다. S1-10 보고의 설계 결정 5 |
| 18 | 한 시각의 정착 차례에 코드 상수 상한이 있고, 넘으면 `Unsettled { at }`이다. 새 갈래는 없다(6.2절 4번). 값(1024)은 크레이트의 상수이고 계약이 아니다(10절). 후속 꾸러미 S1-10b가 넣었다 | `AGENTS.md` 11절: 상한은 코드 상수다. S1-10 보고의 설계 결정 6, 결정 15절의 S1-10b 1 |
| 19 | 모델의 뒤 계약 피연산자 꼴과 효과 꼴은 `World::new`가 `Unsettled { at: Nanos(0) }`으로 거부한다(4.4절). 1단계에서는 그런 값을 지을 수 없다 | 4.4절: 갈래는 계약이 아니다. S1-10 보고의 설계 결정 3 |
| 20 | 한 `advance`가 지나는 활성화 시각의 수에 코드 상수 상한이 있다. 넘으면 새 갈래 `TooManyActivations { at }`이고(`at`은 상한 뒤의 첫 활성화 시각) 세계는 그대로다. 셈은 `advance`마다 새로 시작하고, 그 앞 시각의 `Unsettled`가 먼저다. `Unsettled`를 쓰지 않은 까닭: 그 시각마다 고를 수 있으므로 "고를 수 없다"는 원인과 반대되는 말이다. 그래서 9절 보장 4는 한 방향만 남는다(6.3절, 8절, 9절, 10절) | 계획과 이 문서는 `advance`가 지나는 수를 묶지 않았다. 단계 전체 검토의 arch-1, 꾸러미 S1-R 판정, S1-F3 보고의 "계획과 달라진 곳" 1~3 |

## 17. 호스트 부분 (`hbs_simhost`, `hbs-sim.exe`)

여기부터 27절까지가 계약 44의 호스트 부분이다. 코드는 `crates/hbs_simhost/`에 있다.

- 크레이트: `hbs_simhost`. 실행 파일 계층이고 대상은 실행 파일 `hbs-sim`(`hbs-sim.exe`) 하나다. 라이브러리가 없다. `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_sim`, `hbs_rpc`, `hbs_wire`, `hbs_files`에 의존하고, 외부 크레이트는 `futures`(기능 `executor`: 기한 없는 대기의 `block_on`, 결정 OD-38) 하나다. `hbs_engine`, 드라이버 크레이트, 기술 파일 해석기에 의존하지 않는다(정책 결정 12, 설계 11 규칙 6). 시험에서만 `hbs_testkit`과 계약 16, 17의 fixture를 쓴다.
- 하는 일: 한 실행의 입력 파일을 argv로 받아 바이트를 직접 읽고, 다이제스트를 대 보고, `hbs.exe`와 같은 크레이트로 복호한다. DUT 프로필의 역할마다 쌍둥이 하나를 둔 세계(`World`) 하나를 짓고, 자기 stdin과 stdout에서 묶음 A를 서빙한다. `shutdown`이나 stdin의 끝에서 끝난다.
- 하지 않는 일: 장비, 포트, 네트워크를 열지 않는다. 파일을 쓰지 않는다. 환경 변수와 설정을 읽지 않는다. 프로세스를 띄우지 않는다. 실제 시간으로 기다리지 않는다. 한계를 보지 않는다: 가드는 `hbs.exe`의 엔진에 있다(계약 21). 요청과 알림을 보내지 않는다: 묶음 A에는 어댑터가 보내는 메시지가 없다.
- 상태: 구현되었다(구현 꾸러미 S1-14, ACC-1.6의 시뮬레이터 호스트 부분. 후속 꾸러미 S1-14b가 stderr의 한 줄과 `detail`의 상한을 더했다). 18~25절대로 동작한다. "이 단계에 없음"으로 끝나는 길은 없다.

| 이 절들의 내용 | 온 곳 |
|---|---|
| 엔진이 시뮬레이터 호스트를 띄워 stdio로 말한다. 어댑터와 같은 프로토콜이고 `sim.advance`는 시뮬레이터 호스트만 받는다. 시간은 가상이고 엔진이 소유한다 | 설계 4장 "프로토콜 v1 스케치", 7장 |
| 입력은 경로와 다이제스트로 주고, 쓰는 프로세스가 바이트를 직접 읽고, 다이제스트가 다르면 오류다 | 설계 7장. `quality-rules.md` HB-20. 계획 계약 21의 입력 전달 규칙 |
| argv의 꼴(OD-6), 서빙, `unsupported`와 `out_of_range`를 주는 곳, `device.safe`, EOF, 1단계에 검증하지 않는 것, 보장, 수용 | 꾸러미 S1-C 계획 계약 44 |
| 종료 정책은 `Cooperative`(OD-18). 시뮬레이터 호스트에는 지킬 장비가 없고, 끝나지 않는 호스트를 끝낼지는 계약 31이 정한다 | 계획 OD-18. 꾸러미 S1-C 결정 2절 2번 |
| 세션의 모양, 고정 글, 오류 객체, 값의 철자, 가상 시간 규약 | `hbs_wire.md` 3, 4, 6, 7절(계약 18) |
| 받는 쪽 연결, EOF를 보는 스레드, 받는 쪽 분류, 기한 없는 대기의 자리 | `hbs_rpc.md` "장비용 추가 (계약 20)" |
| 저장된 사본의 프로필은 이름 규칙 없이 복호한다 | `hbs_bench.md`(계약 16). 계획 비평 Down-B1 |
| 입력 저장소의 파일 이름은 다이제스트의 16진 64자다 | `hbs_run_store.md`(계약 19) |
| 맨 타입 이름은 주 버전이 하나뿐일 때만 풀린다 | 계획 OD-25. `hbs_catalog.md` |
| 수용 기준 ACC-1.6의 시뮬레이터 호스트 부분 | 계획 계약 44. 설계 12장 |

계획과 설계의 글자가 정하지 않아 호스트 부분이 정한 것은 27절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 9절 53, 15절, 17절).

## 18. 인자

```
hbs-sim.exe --input type <digest> <path> [--input type <digest> <path> ...]
            --input dut <digest> <path>
            [--input sim <digest> <path>]
```

- argv는 넷씩 묶인 입력들이다: 낱말 `--input`, 종류, 다이제스트, 경로. 종류는 `type`, `dut`, `sim`이다.
- 순서는 위와 같다: `type`이 하나 이상, 그다음 `dut`이 정확히 하나, 그다음 `sim`이 없거나 하나. 그 밖의 argv는 모두 사용 오류다: 빈 argv, 다른 낱말이나 종류, 빠진 자리, 남는 인자, 다른 순서, `type`이 없음, 두 번째 `dut`이나 `sim`.
- 다이제스트는 `sha256:`과 소문자 16진 64자다(`Digest::new`). 아니면 사용 오류다.
- 경로는 받은 그대로 쓴다. 상대 경로는 작업 폴더가 기준이다. 실행에서는 입력 저장소의 파일(`<out>\inputs\<16진 64자>`)을 가리킨다. 경로의 꼴(폴더, 파일 이름, 확장자)을 보지 않는다. 경로는 OS의 글 그대로이고 UTF-8이 아니어도 된다. `--input`, 종류, 다이제스트 자리가 UTF-8이 아니면 사용 오류다.
- 옵션은 없다. 설정, 환경 변수, 기본 경로, 찾아보기도 없다. 타입 파일의 목록은 `hbs.exe`가 argv로 준다. 시뮬레이터는 `packs\std\`를 스스로 찾지 않는다.

## 19. 시작

아래 순서로 한다. 처음 실패한 곳에서 멈추고 서빙하지 않는다(24절의 코드 2). 반쯤 지은 세계로 서빙하지 않는다.

1. argv를 18절대로 읽는다.
2. 입력마다 argv의 순서로 `hbs_files::read_input(경로, Some(다이제스트))`. 읽지 못함과 다이제스트 불일치는 실패다(HB-20). 바이트는 그대로다.
3. 타입 파일마다 `parse_toml`, 그다음 `decode_type(트리, &UnitTable::product())`. 값이 없으면 실패다.
4. `Registry::new(타입들, UnitTable::product())`. 타입은 argv의 순서다. `DuplicateType`은 실패다.
5. DUT 프로필: `parse_toml`, 그다음 `decode_dut_profile(트리, registry.units(), None)`. 이름 규칙은 보지 않는다: 저장된 사본의 파일 이름은 다이제스트이고, 그 바이트는 `hbs.exe`가 사용자의 경로로 이름 규칙을 본 바이트와 다이제스트로 묶여 있다(계약 16). 값이 없으면 실패다. 경고는 멈추지 않고 쓰지도 않는다.
6. 모델: 프로필에 `sim`이 있으면 `--input sim`이 있어야 하고, 없으면 없어야 한다. 어긋나면 실패다. 있으면 `parse_toml`, 그다음 `decode_sim_model(트리, registry.units())`. 값이 없으면 실패다. 프로필의 `sim` 글(상대 경로)은 풀지 않는다: 모델의 바이트는 argv가 준 파일이다.
7. 프로필의 역할마다 프로필 순서로 `registry.lookup(역할의 타입 이름)`. `Found`만 받는다. `Missing`과 `Ambiguous`는 실패다(OD-25).
8. `World::new(역할들, 모델, registry.units())`. 역할은 프로필 순서의 `SimRole`이다. `Err`는 실패다.
9. 레지스트리 다이제스트: `hbs_files::registry_digest`에 타입마다 (타입 id, 그 파일의 다이제스트)를 준다. 그 16진 64자가 이 세션의 `manifest_sha256`이다(계획 3.11절, `hbs_wire.md` 7절).
10. `hbs_rpc::serve_stdio(정책)`(20절). 실패하면 실패다.

- 1단계에는 쌍둥이가 없는 타입의 역할이 없다: 타입 복호기가 `[twin]`을 요구한다(계약 17).
- 모델이 없는 세션은 이어지지 않은 쌍둥이로 돈다. "DUT 모델 없음"은 `hbs.exe`가 붙인다.

## 20. 서빙

- **연결.** `serve_stdio(DevicePolicy { classify })`. 분류: 요청은 메서드가 `device.safe`면 `Intake::Urgent`, 그 밖의 모든 요청은 `Intake::Normal`이다. 묶음 A 밖의 메서드도 `Normal`이다: 그 요청에도 답해야 한다. 알림은 `Intake::Lossy`다. 상대가 보낸 응답도 `Normal`이다: 이 쪽은 요청을 보내지 않으므로 그 응답은 짝이 없고, `hbs_rpc`가 그것을 `Fault`(짝 없는 응답) 사건으로 넘긴다(아래 표, `hbs_rpc.md` "받는 쪽 분류", 계획 3.8절의 칸).
- **차례.** 사건을 받은 순서로 하나씩 처리한다. 요청 하나에 답 하나를 쓰고, 그 답의 쓰기가 끝난 뒤(`Receipt`) 다음 사건을 받는다. 그래서 답은 요청이 온 순서이고, stdin의 끝을 볼 때는 그 앞에 받은 요청에 모두 답한 뒤다.
- **받는 큐의 한도.** 받는 쪽은 답보다 앞서 쓴 요청을 많아야 `hbs_rpc`의 `EVENT_CAPACITY`(16)개 받는다. 답을 기다리지 않고 그보다 많이 앞서 쓰면 받는 큐가 넘치고(`QueueFull`) 세션은 23절의 전송 실패(코드 1)로 끝난다. `hbs.exe`는 요청 하나를 쓰고 그 답을 기다린 뒤 다음을 쓰므로 이 한도에 닿지 않는다(`hbs_cli.md` 5절. 꾸러미 S1-C 결정 15절, S1-14의 2).
- **기다림.** 사건과 `Receipt`는 `futures::executor::block_on`으로 기한 없이 기다린다(OD-38, `architecture/dependencies.md`의 `block_on` 예외). 쌍둥이는 기다리지 않는다. 호출을 실제 시간으로 묶는 것은 `hbs.exe`의 한도 `sim_reply`다(계획 3.12절 규칙 6).
- **요청 읽기.** `params`를 그 메서드의 구조체로 `hbs_wire::device::Body::decode`한다. 복호의 실패, 모르는 멤버(`Received::unknown_fields`가 비지 않음), 모르는 철자(`Known::Unrecognized`)는 22절의 거부다. 묶음 A 밖의 메서드는 `params`를 읽지 않는다.
- **답 쓰기.** 정상 답은 그 메서드의 `result` 구조체를, 오류 답은 `ErrorObject`를 `Body::encode`로 쓰고 `Server::respond`로 보낸다. envelope와 그 키 순서는 `hbs_rpc`의 것이고 `id`는 요청의 것 그대로다.
- **사건마다.**

| 사건 | 하는 일 |
|---|---|
| `Message`, 요청 | 21절과 22절대로 답한다 |
| `Message`, 알림 | 답하지 않는다(JSON-RPC는 알림에 답하지 않는다). stderr에 한 줄. 계속 서빙한다 |
| `Fault(..)`(형식 위반 줄, 짝 없는 응답 따위) | 답할 `id`가 없다. stderr에 한 줄. 계속 서빙한다 |
| `Dropped(..)` | stderr에 한 줄. 계속 서빙한다 |
| `Ended(InputClosed)` | 23절의 stdin의 끝 |
| 그 밖의 `Ended`, `Ended` 없이 끝난 사건 스트림 | 23절의 전송 실패 |

- **결정성.** 답은 입력 파일의 바이트와 요청의 순서로만 정해진다. 벽시계, 난수, 주소, 맵의 순서에 기대지 않는다(계획 3.12절 규칙 7). 빌드마다 다른 바이트는 `adapter.version`뿐이고 견줄 때 가린다(`hbs_wire.md` 9.3절).

## 21. 메서드

세션의 상태: 세계(지금 시각 포함), 열린 장치의 표(장치 id → 역할), 장치마다 저장된 안전 계획(판과 항목), 다음 장치 번호 `k`(1부터).

| 메서드 | 받는 것. 어기면 22절 | 하는 일과 답 |
|---|---|---|
| `initialize` | `protocol`이 1이고 `manifest_sha256`이 19절 9의 값이다. `host`는 보지 않는다 | `protocol` 1, `adapter` {`name`: `hbs-sim`, `version`: 이 빌드의 패키지 판(`CARGO_PKG_VERSION`)}, `manifest_sha256`: 19절 9의 값. 상태를 바꾸지 않는다 |
| `device.open` | `instance`가 프로필의 역할이고 이 세션에서 연 적이 없다(닫은 뒤 다시 열어도 거부다, 27절 H13). `driver` = `sim`, `address` = `sim:<instance>`, `settings` = `{}`, `mode` = `normal`, `unit`과 `target`이 없다. `deadline_ms`는 보지 않는다 | 그 역할에 장치 id `d<k>`를 주고 `k`를 하나 올린다. 답: `device` = `d<k>`, `identity` = `null`, `endpoints` = [{`id`: `twin`, `type`: 역할의 타입 id(`supply@1`), `groups`: [], `channels`: [`1`], `ratings`: `{}`}], `sent` = [] |
| `device.safe_plan` | `device`가 열린 장치다. 항목마다 `endpoint` = `twin`, `channel` = `1`, `target`이 그 타입의 동작(`DeviceType::verb`), `delay_ms`와 `grace_ms`가 0. 저장된 계획이 있으면 `revision`이 그 판보다 크다(아니면 `out_of_range`) | 그 장치의 계획을 이것으로 바꾼다. 빈 계획도 받는다. 저장된 계획이 없으면 어느 판이든 받는다. 답: `stored` = `revision` |
| `device.invoke` | `device`가 열린 장치, `endpoint` = `twin`, `channel` = `1`(없으면 거부), `verb`가 이름이다. `call`과 `deadline_ms`는 보지 않는다 | 21.1 |
| `device.safe` | `device`가 열린 장치이고 저장된 계획이 있다. `deadline_ms`는 보지 않는다 | 계획의 항목마다 순서대로 `World::invoke(역할, target, [])`. 답: `channels` = 항목마다 {`endpoint`: `twin`, `channel`: `1`, `commanded`: 그 호출이 `Ok(Done)`이면 참, 아니면 거짓}. 계획은 저장된 채로 남는다 |
| `device.close` | `device`가 열린 장치다 | 그 장치 id와 계획을 잊는다. 그 id는 다시 주지 않는다. 쌍둥이는 세계에 남고 규칙도 돈다. 답 `{}` |
| `shutdown` | `params`가 `{}` | 답 `{}`을 쓴 뒤 끝낸다(23절) |
| `sim.advance` | `to_ns`가 지금 시각보다 작지 않다(아니면 `out_of_range`) | `World::advance(Nanos(to_ns))`. 답: `delivered_through_ns` = `to_ns`. 지금과 같은 시각도 받는다(6.3절) |
| 묶음 A 밖 | | 오류 `unsupported`. `params`를 읽지 않는다 |

- 요청이 `initialize`로 시작해야 한다는 차례는 보지 않는다. 장치를 부르는 메서드는 그 장치가 열려 있어야 할 뿐이다.
- `device.safe`의 `commanded`는 보냈다는 것뿐이다. 도달은 `hbs.exe`가 확인 읽기로 본다(설계 4장).

### 21.1 `device.invoke`

1. 장치의 역할을 `R`, 그 타입을 `T`, `verb`의 이름을 `m`이라 한다.
2. `m`이 `T`의 동작도 읽기도 아니면 오류 `unsupported`다. 인자는 보지 않는다.
3. 인자를 값으로 읽는다. 받은 순서다.
   - `m`이 동작이면 인자마다 이름이 그 동작의 인자(`Verb::params`)여야 하고, 값은 `hbs_wire::device::arg_from_wire(인자, 그 인자의 타입, registry.units())`로 읽는다(`hbs_wire.md` 4절 "받은 인자": 양은 십진 문자열과 단위 표의 같은 차원 기호, 열거는 목록 안의 낱말, 정수는 십진 문자열, 글은 그대로, 참거짓 인자는 이 판에 전송 철자가 없다). 이름이 인자가 아니거나 `arg_from_wire`가 `Err`이면 거부다. 값의 규칙을 이 크레이트에서 다시 쓰지 않는다.
   - `m`이 읽기면 인자가 하나라도 있으면 거부다.
   - 단위와 자릿수를 바꾸지 않는다. `12000 mV`는 `12000 mV`로 세계에 간다(5.2절).
4. `World::invoke(R, m, 인자들)`.
5. 세계의 답을 전송의 답으로 옮긴다.

| 세계의 답 | 전송의 답 |
|---|---|
| `Ok(Done { values })` | `result`: `outcome` = `done`, `values` = 세계가 준 순서로 값마다 {필드 이름: `hbs_wire::device::value_out_to_wire(값, TwinValue::origin, [지금, 지금], virtual)`}(`hbs_wire.md` 4절 "답할 값": `value`와 `unit`은 "보낼 때"의 철자, `unit`은 양에만. `t`와 `clock`은 계획 3.12절 규칙 4). `value_out_to_wire`가 `Err`이면 오류 `rejected`이고 `detail`이 그것을 적는다. 동작의 답은 `values` = `{}` |
| `Ok(Unsupported)` | 오류 `unsupported` |
| `Ok(Rejected { detail })` | 오류 `rejected`. `detail`이 쌍둥이의 글을 적는다(그 글과 `detail`의 모양은 계약이 아니다, 22절) |
| `Err(e)` | 오류 `rejected`. `detail`이 `e`를 적는다. 세계는 그대로다(8절) |

- 응답 `outcome`의 `rejected`와 `failed`는 이 시뮬레이터가 내지 않는다. 쌍둥이는 장비의 거절과 실패를 모형으로 갖지 않는다(계약 24). 쌍둥이가 인자를 받지 않는 것은 장비에 닿기 전의 거절이므로 오류 `rejected`다(`hbs_wire.md` 3절의 두 `rejected`).

## 22. 오류 답

| 종류 | 언제 | `detail` |
|---|---|---|
| `unsupported` | 묶음 A 밖의 메서드. `device.invoke`의 멤버가 타입에 없음, 쌍둥이에 항목이 없음, 사건 읽기(`Ok(Unsupported)`) | 없다 |
| `out_of_range` | `sim.advance`의 `to_ns`가 지금 시각보다 작다. `device.safe_plan`의 `revision`이 저장된 판보다 크지 않다 | 없다 |
| `rejected` | 그 밖에 21절이 받지 않는 모든 요청: `params`가 없거나 복호되지 않음, 모르는 멤버나 철자, 21절의 "받는 것"을 어긴 값(1단계 시뮬레이션 세션의 모양 밖), 열리지 않은 장치, 이미 열린 역할, 계획 없는 `device.safe`, 읽지 못한 인자(`arg_from_wire`의 `Err`), 쌍둥이의 `Rejected`, 세계의 `Err`, 답할 값을 지을 수 없음(`value_out_to_wire`의 `Err`. 값이 있는 답은 읽기의 답이고 읽기는 세계를 바꾸지 않는다) | 있다. 무엇을 받지 않았는지 적은 글이고 계약이 아니다(쌍둥이의 `Rejected`와 세계의 `Err`를 적는 글도 그렇다). 길이에 상한이 있다(크레이트 상수, 1024바이트). 요청의 글을 되풀이해 그보다 길어지면 앞과 뒤를 남기고 가운데를 뺀 바이트 수의 표기로 바꾼다. 줄였다는 것이 글에 보인다 |
| `not_sent`, `outcome_unknown`, `io` | 내지 않는다. 시뮬레이터에는 장비로 가는 길이 없어 보내지 못하거나 결과를 모르는 일이 없다 | |

- 보는 차례: 요청의 꼴과 장치(거부)를 먼저 보고, 그다음 `unsupported`와 `out_of_range`의 조건을, 그다음 `device.invoke`의 인자(거부)를, 마지막에 세계를 본다. 묶음 A 밖의 메서드만은 `params`를 보지 않고 `unsupported`다.
- 오류 답은 아무것도 바꾸지 않는다: 세계와 시각, 열린 장치, 저장된 계획, 다음 장치 번호.
- `code`와 `message`는 종류의 것이다(`hbs_wire.md` 3절, OD-16). 기준 대화록 `sim_faults`가 `unsupported` 둘과 `out_of_range` 둘을 바이트로 고정한다.

## 23. 끝남

- **`shutdown`.** 답 `{}`의 쓰기가 끝나면 출력을 닫고(`Server::close_output`) 종료 코드 0으로 끝난다. 그 뒤에 온 줄은 읽지 않는다. 열린 장치가 있어도 같다.
- **stdin의 끝**(`Ended(InputClosed)`). 그 앞에 받은 요청은 20절의 차례로 이미 모두 답했다. 출력을 닫고 종료 코드 0으로 끝난다.
- **전송 실패.** 답을 쓰지 못함(`respond`나 `Receipt`의 오류), stdin 읽기의 실패, 받는 큐의 넘침, `Ended` 없이 끝난 사건 스트림: stderr에 한 줄을 쓰고 종료 코드 1로 끝난다.
- **끝날 때의 안전 계획.** 설계 4장은 어댑터가 stdin이 닫히면 저장해 둔 안전 계획을 실행한다고 말한다. 시뮬레이터 호스트는 지킬 장비가 없고, 프로세스가 끝난 뒤의 쌍둥이를 관측할 수 있는 것이 없다. 그래서 1단계는 `hbs-sim.exe`가 그것을 한다고 주장하지도 시험하지도 않는다. 3단계 관문("제어 통로를 닫으면 쌍둥이가 안전해진다")에 필요한 관측 수단은 계약 24나 31이 정한다.
- **종료 정책(OD-18).** `hbs.exe`는 이 프로세스를 `Cooperative`로 띄운다. 시뮬레이터 호스트에는 지킬 장비가 없다. 끝나지 않는 호스트를 실제 시간 한도 뒤에 끝낼지는 계약 31(`SafeOnEof`, 3단계)이 정한다. 1단계에서는 아무것도 그것을 끝내지 않는다: 한도 안에 끝나지 않으면 `hbs.exe`가 기록에 `sim_not_exited`를 적을 뿐이다(계약 21).

## 24. 종료 코드와 stderr

| 코드 | 뜻 |
|---|---|
| 0 | 세션이 깨끗이 끝났다: `shutdown`에 답했거나, stdin이 끝났고 그 앞의 요청에 모두 답했다 |
| 1 | 서빙하던 중에 전송이 끊겼다(23절) |
| 2 | 서빙하지 않았다: 사용 오류, 읽기, 다이제스트, 복호, 레지스트리, 역할의 타입, 모델의 있고 없음, 세계, 연결 만들기(18, 19절). stdout에 아무것도 쓰지 않았다 |

- `hbs.exe`는 이 코드를 읽지 않는다(`hbs_wire.md` 9.1절의 `sim_lost`와 같다). 시험과 사람이 본다.
- stdout에는 프로토콜 줄(답)만 쓴다. stderr에는 20절의 줄과 끝날 때의 한 줄만 쓴다. 줄마다 한 줄이다: 글 안의 CR과 LF는 그 글자의 제어 문자 그림(U+240D, U+240A)으로 쓴다. 끝날 때의 한 줄은 실패로 끝날 때(코드 1, 2)의 줄이다. 깨끗이 끝나면(코드 0) stderr에 아무것도 쓰지 않는다. 서빙하지 않고 끝날 때의 줄은 무엇이 어디서 틀렸는지 적는다: argv의 자리, 파일의 경로, 진단의 종류와 자리(ER-2). stderr의 글은 계약이 아니다. 사용자에게 보이는 글은 `hbs.exe`의 몫이다(계약 21의 표).

## 25. 보장과 호출자가 가정하면 안 되는 것 (호스트 부분)

보장:

1. 같은 입력 파일, 같은 argv, 같은 요청 순서는 바이트로 같은 답을 준다(`adapter.version`을 가린 뒤).
2. 요청마다 답이 하나이고 요청이 온 순서다. stdin이 끝나기 전에 받은 요청에는 모두 답한다.
3. stdout에는 답만 있다. 서빙하지 않고 끝나면 stdout은 비어 있다.
4. 서빙하기 전의 모든 실패는 코드 2이고 답이 하나도 없다. 반쯤 지은 세계로 서빙하지 않는다.
5. 오류 답은 아무것도 바꾸지 않는다.
6. 파일을 쓰지 않고, 환경 변수와 설정을 읽지 않고, 프로세스를 띄우지 않고, 장비와 포트와 네트워크를 열지 않는다.
7. 읽기 답의 출처는 타입이 선언한 출처이고, 값은 필드의 단위로 옮긴 값이며, 시각은 [지금, 지금]과 시계 `virtual`이다.

가정하면 안 되는 것:

- 시뮬레이터가 한계, 호출 번호(`call`), `deadline_ms`를 본다. 한계는 가드의 일이다.
- 시뮬레이터가 끝날 때 안전 계획을 실행한다(23절).
- 종료 코드가 기록에 들어간다. `detail`과 stderr의 글.
- `adapter.version`의 값.
- 닫은 장치의 쌍둥이가 멈춘다. 규칙은 계속 돈다.
- `commanded` 참이 안전 상태에 이르렀다는 뜻이다.
- 쌍둥이가 드라이버를 검증한다(설계 13장). 이 단계의 쌍둥이에 결함 모드가 있다(안전 관문, TS-19).
- 시뮬레이터가 1단계 시뮬레이션 세션의 모양 밖의 열기(`safe_only`, `settings`, 다른 끝점과 채널)나 지연 있는 안전 계획을 받는다.
- 어떤 요청이든 답을 받는다. 요청의 `id`가 한 줄의 거의 전부라(약 6 KiB의 자리도 남기지 않아) 어떤 답도 줄 한도에 들지 않으면, 그 요청은 답을 받지 못하고 세션은 23절의 전송 실패(코드 1)로 끝난다. 답은 요청의 `id`를 그대로 되돌려야 하므로 이 크레이트가 줄일 수 없다. `hbs.exe`의 `id`(`rpc:<n>`)는 여기에 닿지 않는다.
- 답보다 앞서 쓴 요청을 몇 개든 받는다. 많아야 `EVENT_CAPACITY`개다(20절).

## 26. 구현 꾸러미가 닫은 것 (S1-14, S1-14b, S1-F3)

구현 꾸러미 S1-14가 ACC-1.6의 시뮬레이터 호스트 부분을 닫았고, 후속 꾸러미 S1-14b가 검토의 경미한 것 둘(여러 줄이 되는 stderr, 줄 한도를 넘는 거부의 답)을 고쳤다(꾸러미 S1-C 결정 15절, 17절). 단계 전체 검토의 수정 꾸러미 S1-F3이 활성화 상한의 프로세스 시험 하나를 더했다(꾸러미 S1-R 판정). 시험은 통합 시험 대상 하나(`tests/hbs_simhost.rs`)의 모듈이다. 프로세스 시험은 모두 `hbs_testkit::supervise` 아래에서 돌고, 사건(EOF, 종료, 거부)으로 촉발하며 걸린 시간으로 단언하지 않는다(TS-11, TS-14).

- 대화록 다섯(`pass`, `fail_current`, `fail_teardown`, `foreign_setpoint`, `no_verdict`)과 `sim_faults`마다(`tests/transcripts/`): 입력 파일을 다이제스트 이름의 입력 저장소에 두고, `hbs-sim.exe`를 `hbs_rpc::connect_device`(`Cooperative`)로 띄운다. `> ` 줄마다 그 메서드와 `params`로 요청 하나를 보내 답을 기다리고, 받은 원문을 `mask_transcript_line`으로 가려 `< ` 줄과 바이트로 견준다. 프로필과 모델은 `foreign_setpoint`가 `board_a_foreign`, 나머지가 `board_a`다. 깨끗한 세션의 stderr는 비어 있다.
- stdin을 닫으면 코드 0으로 끝난다. `shutdown` 뒤에도 0이고 그 뒤의 줄은 읽지 않는다. 한도를 넘는 줄 같은 깨진 입력은 그 앞의 답 뒤에 코드 1이다. 알림, 상대의 응답, 형식 위반 줄은 답이 없고 아무것도 바꾸지 않는다(`tests/ends/`).
- 다이제스트가 틀린 입력 하나면 답 없이 코드 2로 끝난다(stdout이 비어 있다). 프로필이 자기 `name`이 아닌 파일 이름(다이제스트)으로 저장되어 있어도 서빙한다. 모든 시험이 입력 저장소의 파일을 준다(`tests/start/`, `tests/support/`).
- 18절의 사용 오류, 19절의 실패, 22절의 거부마다 사례 하나 이상(`tests/start/`, `tests/session/`). 거부는 종류와 `detail`이 있다는 것까지만 단언한다. 19절 10(`serve_stdio`의 실패)은 시험으로 일으킬 수 없다: 시험이 프로세스를 띄우는 길(`hbs_testkit::run_bounded`, `hbs_rpc::connect_device`)은 언제나 stdin과 stdout 파이프를 준다. 그 길은 코드를 읽어서만 확인했다(꾸러미 S1-C 결정 15절, S1-14 검토의 계약 문제 1).
- 22절의 `detail` 상한과 24절의 한 줄(S1-14b): `session::a_refusal_that_repeats_a_request_text_as_long_as_a_line_is_one_answer_inside_the_limit`, `start::a_start_failure_whose_text_holds_line_breaks_ends_with_one_stderr_line`, `ends::a_received_text_with_line_breaks_stays_on_the_one_stderr_line_of_its_event`.
- 6.3절의 활성화 상한을 넘는 `sim.advance`(단계 전체 검토의 수정 꾸러미 S1-F3): `session::an_advance_past_the_activation_bound_is_refused_in_time_and_the_host_ends_at_the_end_of_stdin`. 1 ns마다 다시 걸리는 규칙의 모델로 10 s의 `sim.advance`를 보내면 `rejected`(`detail` 있음, 세계의 `Err`)가 오고, 그 뒤 읽기의 시각이 0이며(시계가 움직이지 않았다), 다음 `sim.advance`를 받고, stdin의 끝에서 코드 0이다. 답을 기다리는 한도는 `hbs.exe`의 `sim_reply`(10 s, `hbs_cli.md` 5절)를 손으로 옮긴 것이고 고장 난 경우를 끊는 실패 상한일 뿐이다. 시험은 답으로 촉발한다(TS-14의 실제 시간 한도 하나, 꾸러미 S1-R 판정).
- 시험으로 닫지 못한 길: `value_out_to_wire`의 `Err`(쌍둥이가 내는 값으로는 닿지 않는다), 사건 읽기의 `unsupported`(1단계 타입 파일은 사건 읽기를 받지 않는다), `Dropped`의 stderr 줄과 `device.safe`의 `Urgent` 분류(시점에 따라 달라 결정적으로 일으킬 수 없다), stdout 쓰기 실패의 코드 1.
- `tests/premises/`는 호스트 부분이 기대는 사실(레지스트리 다이제스트, 오류 답이 22절의 요청에만 있음)을 기준 대화록과 fixture 사이에서 본다. S1-14가 `hbs_wire`의 코덱(`Body::decode`)으로 대화록을 읽는 시험을 더했다: 시뮬레이터가 답하는 대화록 여섯에서 읽기 답의 필드 집합과 순서, 단위, 낱말, 출처가 `supply_v1()`의 선언과 같고(`value_from_wire`가 선언에 대 받는다), 오류 답의 종류가 22절의 표와 같고 `detail`이 없다(꾸러미 S1-C 결정 11절, B-F6). 대화록에서만 볼 수 있는 사실(값의 `t`가 [지금, 지금]이고 시계가 `virtual`, `sim_faults`의 네 오류의 꼴)은 `hbs_wire`의 시험이 본다. 이 크레이트의 시험은 묶음 A의 멤버 이름을 글자로 쓰지 않는다(설계 11장 규칙 5).
- 계약 때의 `tests/skeleton/`은 이 시험들로 바뀌었다. 이 문서, 기준 대화록, `fixtures/`는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

## 27. 이 단계에 없는 것과 계획의 글자보다 더 정한 것 (호스트 부분)

| 없는 것 | 어디서 오나 |
|---|---|
| 묶음 B(`device.subscribe`, `device.mark`, `device.credit`, `device.event`, `through_ns`), 스트림 | 계약 29 |
| stdin이 닫힐 때의 안전 계획 실행, 그 관측 수단, `SafeOnEof` | 계약 24, 31 |
| 다른 네 타입의 쌍둥이, 결함 모드, 정격 | 계약 24 |
| 지연과 유예가 있는 안전 계획, `mode: safe_only`, `settings`·`target`·`unit`의 내용 | 계약 24, 31, 32 |
| 팩 매니페스트로 정하는 타입 목록 | 계약 23 |
| 실제 속도로 맞춰 보기 | UI 상태(설계 7장) |

호스트 부분이 정한 것. S1-14가 이 문서만 읽고 구현하므로 계약 단위가 H1~H12를 정했다(주도 세션이 확인했다, 꾸러미 S1-C 결정 9절 53). H13부터는 S1-14와 S1-14b가 구현하며 고른 읽기와 검토가 낸 계약의 문제이고 주도 세션이 받아들였다(결정 15절, 17절).

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| H1 | argv의 순서를 그대로 받는다: `type` 하나 이상, `dut` 하나, `sim` 없거나 하나. 그 밖은 사용 오류(18절) | 계획 OD-6의 꼴. 순서와 개수의 규칙은 정하지 않았다 |
| H2 | `--input sim`은 프로필에 `sim`이 있을 때만, 그때는 반드시 있다. 프로필의 `sim` 글은 풀지 않는다(19절 6) | 계획: `[--input sim <digest> <path>]`는 선택이다. 어긋날 때를 정하지 않았다 |
| H3 | 시작의 차례(19절). 단위 표는 `UnitTable::product()`다. 경고는 멈추지 않고 쓰지 않는다 | 계획: "reads each file, compares its digest, decodes with the same crates as the host, builds one twin per DUT role" |
| H4 | `initialize`는 `protocol` 1과 같은 `manifest_sha256`만 받고, 아니면 거부한다. `initialize`가 먼저라는 차례는 보지 않는다 | 계획: 호스트가 `protocol`과 `manifest_sha256`을 대 본다(계약 21). 시뮬레이터 쪽은 정하지 않았다. 설계 4장: "`initialize`로 매니페스트 해시를 맞춘다" |
| H5 | `device.open`은 1단계 시뮬레이션 세션의 값만 받는다. 역할마다 한 번 연다. 장치 id는 다시 주지 않는다. 닫아도 쌍둥이는 돈다 | 계획 OD-5: 세션의 모양. 다른 값과 다시 열기를 정하지 않았다 |
| H6 | 안전 계획의 항목은 `twin`, `1`, 타입의 동작, 지연과 유예 0만 받는다. 빈 계획을 받는다. 저장된 계획이 없으면 어느 판이든 받는다. `device.safe`의 `commanded`는 쌍둥이 호출이 `Done`일 때 참이고 계획은 남는다 | 계획: "invokes each entry's `target` on the twin and reports `commanded` true; without a stored plan it answers error `rejected`", "a revision not above the stored one is error `out_of_range`" |
| H7 | `unsupported`는 묶음 A 밖의 메서드, 타입에 없는 멤버의 `device.invoke`, 세계의 `Ok(Unsupported)`(쌍둥이에 항목이 없음, 사건 읽기)에 쓴다(21.1절의 규칙). `out_of_range`는 계획이 적은 둘(뒤로 가는 `sim.advance`, 낡은 판의 안전 계획)에 쓴다. 둘 다 `detail`이 없다. 그 밖의 모든 거부는 `rejected`이고 `detail`이 있다. 쌍둥이의 `Rejected`와 세계의 `Err`도 `rejected`다. `outcome`의 `rejected`와 `failed`, 오류 `not_sent`·`outcome_unknown`·`io`는 내지 않는다(21.1절, 22절) | 계획: `unsupported`와 `out_of_range`를 주는 네 곳. `TwinReply`를 전송으로 옮기는 규칙은 정하지 않았다. `hbs_wire.md` 16절 5: `sim_faults`의 네 오류에는 `detail`이 없다. 세계의 `Ok(Unsupported)`를 `unsupported`로 옮기는 것은 패키지 검토 B-F8의 결정이다. supply@1만 있는 1단계에서는 닿지 않는다 |
| H8 | 보는 차례: 꼴과 장치, 그다음 `unsupported`·`out_of_range`, 그다음 인자, 마지막에 세계(22절) | 정하지 않았다 |
| H9 | 인자는 동작의 인자 타입으로 `hbs_wire`의 `arg_from_wire`가 읽고, 답의 값은 `value_out_to_wire`가 짓는다(`hbs_wire.md` 4절). 인자 이름이 아닌 것과 읽기의 인자는 세계에 가기 전에 거부한다 | 계획 3.8절: "A value is decoded against the declared `ValueType`". 두 함수는 결정 9절 68로 계약 18에 더해졌다 |
| H10 | 사건을 하나씩 처리하고 답의 쓰기가 끝난 뒤 다음을 받는다. 알림, `Fault`, `Dropped`는 답 없이 stderr에 한 줄. 분류는 `device.safe`가 `Urgent`, 다른 요청은 `Normal`(묶음 A 밖 포함), 알림은 `Lossy`(20절) | 계획: "answers requests strictly in arrival order". 3.8절: `device.safe`는 긴급 칸 |
| H11 | 끝남: `shutdown`은 답을 쓴 뒤 0이고 그 뒤의 줄은 읽지 않는다. stdin의 끝은 0. 전송 실패는 1. 서빙하지 않음은 2(23, 24절) | 계획: "exits 0 after `shutdown`", "End of stdin ... then it exits 0", 서빙 전 실패는 2. 전송 실패의 코드는 정하지 않았다 |
| H12 | `adapter.version`은 빌드의 패키지 판이다 | 계획 OD-40은 `adapter.name`만 정했다. 견줄 때 가린다 |
| H13 | 역할은 한 세션에 많아야 한 번 연다. `device.close` 뒤에 다시 열면 `rejected`다(21절의 `device.open`, H5) | 21절의 "아직 열리지 않았다". S1-14 보고의 요청 1, 결정 15절의 S1-14 1 |
| H14 | 받는 쪽은 답보다 앞서 쓴 요청을 많아야 `EVENT_CAPACITY`개 받는다(20절) | 정하지 않았다. S1-14 보고의 요청 2, 결정 15절의 S1-14 2 |
| H15 | 깨끗한 끝(코드 0)에는 stderr에 아무것도 쓰지 않는다. "끝날 때의 한 줄"은 실패로 끝날 때의 줄이다(24절) | 24절: "stderr에는 20절의 줄과 끝날 때의 한 줄만 쓴다". 결정 15절의 S1-14 4 |
| H16 | 상대가 보낸 응답은 `Normal`로 분류한다(20절) | 20절의 분류 표에 응답의 칸이 없었다. S1-14 검토의 계약 문제 3 |
| H17 | 쌍둥이의 `Rejected`를 적는 `detail`의 글은 계약이 아니다(21.1절, 22절) | 21.1절은 "쌍둥이의 글", 22절은 "계약이 아니다"라고 적었다. S1-14 검토의 계약 문제 2 |
| H18 | 19절 10(`serve_stdio`의 실패)은 시험으로 일으킬 수 없다(26절) | 26절: "19절의 실패마다 사례 하나 이상". S1-14 검토의 계약 문제 1 |
| H19 | stderr의 글 안의 CR과 LF는 U+240D와 U+240A로 쓴다. 거부의 `detail`은 1024바이트에서 줄이고 뺀 바이트 수를 보인다. `id`만으로 답의 자리가 남지 않는 요청은 23절의 전송 실패로 끝난다(22, 24, 25절) | 24절: 끝날 때의 "한 줄". 검토 F1, F2. S1-14b 보고, 결정 17절 |

주도 세션이 정한 것(꾸러미 S1-C 결정 9절):

- **받는 쪽의 값 변환(68).** 계약 18이 시뮬레이터 쪽의 두 함수로 넓어졌다: 인자(`ArgValue`와 선언된 타입)에서 `Value`를 읽는 `arg_from_wire`, `Value`와 출처, 시각, 시계에서 응답의 `ValueOut`을 짓는 `value_out_to_wire`(`hbs_wire.md` 4절, 16절 13). 21.1절은 그 둘을 부른다. 값의 규칙은 `hbs_wire` 한 곳에 있고 이 크레이트에는 없다.
- **골격의 자리(70).** 계약을 병합할 때 `crates/hbs_simhost/src/main.rs`에는 서빙 전에 끝나는 받아들인 골격 자리가 하나 있었다. S1-14가 본문을 채우면서 그 자리를 없앴다.
