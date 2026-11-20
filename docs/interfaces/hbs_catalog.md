# 접점 17: 쌍둥이가 든 `supply@1` 타입 파일과 레지스트리 (`hbs_catalog`, std 팩)

계약 17의 설명 문서다. 코드와 fixture는 `crates/hbs_catalog/`에, 타입 파일은 `packs/std/types/supply.type.toml`에, 그 다이제스트는 `fixtures/s1/digests/types.txt`에 있다.

- 크레이트: `hbs_catalog`. 순수 계층의 셋째 층이다. `hbs_text`, `hbs_schema`에 의존하고, 허가된 의존으로 `hbs_script`를 쓴다(타입 파일의 조건을 같은 조건 문법으로 읽는다). 시험에서만 `proptest`를 쓴다.
- 하는 일: 타입 파일 하나를 읽은 트리를 타입 있는 모델 `DeviceType`으로 복호한다. 타입들을 변하지 않는 레지스트리로 묶고, 맨 타입 이름으로 찾는다.
- 하지 않는 일: 파일을 읽지 않는다(트리는 `hbs_files`가 만든다). 다이제스트를 계산하지 않는다. 이름이나 열거 낱말에서 뜻을 읽지 않는다. 쌍둥이를 돌리지 않는다(`hbs_sim`).
- 상태: 구현되었다(구현 꾸러미 S1-5, ACC-1.9의 타입 부분). 2절의 표면은 모두 3~6절대로 동작한다. "이 단계에 없음"을 돌려주는 갈래는 없다.
- 1단계는 타입 파일의 부분집합만 읽는다. 부분집합 밖의 파일은 모르는 부분을 빼고 읽는 일이 없다: 진단을 내고 타입을 내지 않는다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 타입 정의는 제품에 실린 `std` 팩의 데이터 파일이다. 동작은 명령이 되고 읽기는 조건에 쓴다 | 설계 3장 |
| `supply@1`: `set(voltage, limit)`은 setpoint이고 둘 다 한계 대상, `on`은 energize이고 사전 조건은 설정값 되읽기, `off`는 de_energize. 읽기 `voltage`, `current`(측정), `setpoint`(되읽기), `output`(on / off / tripped / unknown). 안전 상태는 출력 끔이고 엔진이 `output`을 다시 읽어 확인한다 | 설계 3장의 표 |
| 팩이 정의한 타입도 같은 형식이고, 안전 상태와 쌍둥이를 선언해야 한다. 쌍둥이도 데이터다(`[twin]`) | 설계 3장 |
| 효과 등급 일곱, 읽기는 사건이거나 레벨, 한계 종류를 역할이 DUT 프로필의 한계에 묶는다 | 설계 2장 |
| 타입 파일의 발췌(`type`, `per_channel`, `safe`, `limit_kinds`, `[verb.*]`, `[reading.*]`, `[twin]`) | 설계 14장 |
| 인자 타입 낱말 | 설계 6.8절 |
| 단위 철자와 양의 표기 | 설계 6.3절. `hbs_schema.md` 4절 |
| 선언한 대로만 안다. 출처의 상한은 타입 정의가 정하고 어댑터는 낮출 수만 있다 | 설계 1장. `architecture/quality-rules.md` HB-25 |
| 같은 것을 가리키는 것이 둘이면 첫 일치를 고르지 않는다 | `quality-rules.md` FB-8 |
| 모르는 철자는 원문과 함께 보인다 | `quality-rules.md` FB-2, FB-7 |
| 크레이트의 몫: 타입, 동작, 단위의 타입 있는 모델과 검색 | 설계 11장 |
| 제품 팩의 자리 `<설치>\packs\` | 설계 4장 |
| 수용 기준 ACC-1.9(타입 파일이 적재된다) | 설계 12장. `spec/requirements.md` |
| 공개 표면, 타입 파일의 내용, 부분집합, 복호 종류, fixture의 목록 | 꾸러미 S1-C 계획 1.2절, 3.3절, 계약 17, 5장 |
| 동작과 읽기는 이름공간 하나(OD-2), 설계 14장이 보이지 않는 키(OD-3), std 팩의 자리와 고정 목록(OD-7), `output`의 출처는 설정값 되읽기(OD-15), 형식 판 `schema = 1`(OD-21), 두 major의 맨 이름은 모호함(OD-25), 종류 이름은 계약 저자가 정한다(OD-27), `unknown` 낱말에 뜻이 없다(OD-44) | 꾸러미 S1-C의 결정 |
| 조건 문법과 문맥마다 받는 피연산자 | `hbs_script.md` 6절. 계획 2.4절 |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 15절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 18절).

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Name`, `TypeId`, `TypeName`, `EffectClass`, `Origin`, `Nanos`, `Unit`, `UnitTable`, `Value`, `ValueType`, `Tree`, `Decoded`는 `hbs_schema`의 것이고 `Condition`은 `hbs_script`의 것이다. 이 크레이트는 다시 내보내지 않는다.

```rust
// 모델
pub struct DeviceType { pub id: TypeId, pub per_channel: bool, pub safe: SafeState, pub limit_kinds: Vec<Name>,
    pub verbs: Vec<Verb>, pub readings: Vec<Reading>, pub twin: Twin }
pub struct SafeState { pub verb: Name, pub confirm: Condition }
pub struct Verb { pub name: Name, pub effect: EffectClass, pub params: Vec<Param>, pub requires_fresh: Vec<Name> }
pub struct Param { pub name: Name, pub value_type: ValueType, pub limit: Option<Name>, pub required: bool }
pub enum ReadingClass { Level, Event }                                        // + Copy
pub struct Reading { pub name: Name, pub class: ReadingClass, pub origin: Origin, pub fields: Vec<ReadingField>, pub poll_period: Option<Nanos> }
pub struct ReadingField { pub name: Name, pub value_type: ValueType, pub unit: Option<Unit>, pub limit: Option<Name> }
pub struct Twin { pub state: Vec<TwinVar>, pub inputs: Vec<TwinVar>, pub verbs: Vec<TwinVerb>, pub readings: Vec<TwinReading> }
pub struct TwinVar { pub name: Name, pub initial: Value }
pub struct TwinVerb { pub verb: Name, pub set: Vec<(Name, TwinExpr)> }
pub struct TwinReading { pub reading: Name, pub when: Vec<Condition>, pub values: Vec<(Name, TwinExpr)>, pub otherwise: Option<Value> }
#[non_exhaustive] pub enum TwinExpr { Param(Name), Var(Name), Literal(Value) }
impl DeviceType { pub fn verb(&self, name: &Name) -> Option<&Verb>; pub fn reading(&self, name: &Name) -> Option<&Reading>; }

// 복호
pub fn decode_type(tree: &Tree, units: &UnitTable) -> Decoded<DeviceType>;
pub enum CatalogKind { KeyUnknown, KeyMissing, KeyConflict, ValueType, SchemaUnknown, NotSupportedYet,
    DimensionMismatch, OperandNotAllowed, NameInvalid, TypeIdInvalid, ConditionInvalid, EffectUnknown, OriginUnknown,
    UnitMissing, UnitUnknown, MemberDuplicate, MemberUnknown, LimitKindUndeclared, FreshUnknown, TwinNameUnknown }   // + Copy
impl CatalogKind { pub fn as_str(&self) -> &'static str; }

// 레지스트리
pub struct Registry { /* 비공개 */ }
pub enum RegistryError { DuplicateType(TypeId) }
pub enum TypeLookup<'a> { Found(&'a DeviceType), Missing, Ambiguous(Vec<TypeId>) }
impl Registry {
    pub fn new(types: Vec<DeviceType>, units: UnitTable) -> Result<Registry, RegistryError>;
    pub fn types(&self) -> &[DeviceType];
    pub fn units(&self) -> &UnitTable;
    pub fn lookup(&self, name: &TypeName) -> TypeLookup<'_>;
}
```

- 이 계약의 타입에는 `Display` 구현이 없다. 오류 열거(`RegistryError`)에도 없다: 순수 크레이트는 오류 열거에 `Display`를 주지 않고, 사용자가 보는 글은 계약 21의 `hbs_cli.md`가 가진다(`hbs_schema.md` 2절).
- `ReadingClass`와 인자 타입 낱말에는 공개 철자 함수가 없다. 철자는 이 문서의 표(4.3절)이고 복호기 안에 있다.

## 3. 타입 모델

| 타입 | 뜻 | 불변식(`decode_type`이 낸 값에서) |
|---|---|---|
| `DeviceType` | 타입 파일 하나 | 동작과 읽기의 이름은 두 목록을 합쳐 겹치지 않는다(OD-2). 인자와 읽기 필드의 `limit`은 모두 `limit_kinds`에 있다. `requires_fresh`의 항목은 모두 읽기의 이름이다. `safe.verb`는 동작의 이름이다. 목록은 파일의 순서다 |
| `SafeState` | 안전 상태에 닿는 동작과 그것을 확인하는 조건 | `confirm`의 왼쪽은 맨 이름이고, 같은 타입의 값 하나짜리 읽기를 가리킨다. 범위는 조건 글 안의 위치다 |
| `Verb` | 동작 하나 | `requires_fresh`: 이 동작을 부르기 전마다 엔진이 읽고 역할의 한계에 대어 보는 읽기(설계 3장, 7장) |
| `Param` | 이름 붙은 인자 하나 | 1단계에서 `required`는 언제나 `true`다. 부분집합에는 기본값이나 맨 앞 인자를 선언하는 키가 없다 |
| `ReadingClass` | 레벨(언제든 물을 수 있는 값)이거나 사건 | 1단계의 복호기는 `Level`만 낸다(4.3절) |
| `Reading` | 읽기 하나 | `origin`은 출처의 상한이다. 값 하나짜리 읽기는 읽기 자신의 이름을 가진 필드 하나를 가진다. 레벨에는 `poll_period`가 있다 |
| `ReadingField` | 읽기의 값 하나 | `unit`은 읽기가 그 값을 알리는 단위이고, 낱말 값에는 없다. `value_type`은 단위가 있으면 그 단위의 차원의 양, 낱말이면 `Enum` |
| `Twin` | 데이터 쌍둥이 | 쌍둥이 항목이 쓰는 이름은 모두 선언된 것이다(5.3절) |
| `TwinVar` | 상태 변수나 입력, 그리고 처음 값 | 입력은 DUT 모델이 몰 수 있는 값이고, 처음 값은 아무 규칙도 몰지 않을 때의 값이다 |
| `TwinVerb` | 동작이 쌍둥이에 하는 일 | `set`의 왼쪽은 상태 변수다. 동작이 불리면 곧바로 모두 적용된다 |
| `TwinReading` | 쌍둥이에서 읽기의 값이 오는 곳 | `values`의 왼쪽은 그 읽기의 필드다. `otherwise`는 `when`이 비어 있지 않을 때만 있고, 그때 읽기는 값 하나짜리다 |
| `TwinExpr` | 쌍둥이의 식 | `Param`은 그 동작의 인자, `Var`은 상태 변수나 입력, `Literal`은 쓴 그대로의 양이나 낱말이다. `#[non_exhaustive]`: 계약 24가 넓힌다 |

- 필드는 모두 공개이고 확인하는 것이 없다. 위의 불변식은 `decode_type`이 낸 값의 성질이다. 손으로 지은 값은 어길 수 있다.
- `DeviceType::verb(name)`은 `verbs`에서 이름이 정확히 같은 동작, `reading(name)`은 `readings`에서 이름이 정확히 같은 읽기다. 다른 목록은 보지 않는다(`voltage`는 `set`의 인자 이름이자 읽기 이름이지만 동작이 아니다). 없으면 `None`이다. 이름이 겹친 손 지은 값에서는 목록의 처음 것이다.
- 값 하나짜리 읽기의 필드 이름이 읽기 이름이라는 것은 전송의 모양과 맞물린다: 레벨 읽기는 `device.invoke`로 읽히고 응답의 `values`에 필드마다 항목 하나가 온다(계획 3.8절, OD-2).

## 4. 타입 파일 (1단계 부분집합)

### 4.1 파일

- 타입 파일은 TOML 1.0이고 UTF-8이다. `hbs_files::parse_toml`이 범위가 붙은 `Tree`로 읽고(`hbs_schema.md` 10절) `decode_type`이 그 트리를 복호한다. 겹친 키와 TOML의 구문 오류는 `hbs_files`가 거부한다. 복호기가 보는 것은 트리의 키와 값이다.
- 형식 판은 선택 키 `schema`다. 없으면 1이다(OD-21). 1단계의 std 파일에는 없다.
- 부분집합은 계획 1.2절의 파일이 쓰는 키 그대로다. 4.2절의 표가 표마다 받는 키의 전부다.

### 4.2 표와 키

"필수"가 "예"인 키가 없으면 `key-missing`이다. 표에 없는 키는 `key-unknown`이다. 예외는 아래의 `group`뿐이다. 낱말과 값의 꼴은 4.3절, 이름 참조는 5.3절이다.

**뿌리 표**

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `schema` | 정수 | 아니오 | 형식 판. 1이 아니면 `schema-unknown` |
| `type` | 문자열 | 예 | 타입 id `<이름>@<major>`. `TypeId::parse`가 `None`이면 `type-id-invalid` |
| `per_channel` | 참거짓 | 예 | `DeviceType::per_channel`. 참거짓이 아닌 값은 배열과 표를 포함해 무엇이든 `not-supported-yet`(채널을 적는 다른 꼴은 계약 24) |
| `safe` | 표 | 예 | 아래의 안전 표 |
| `limit_kinds` | 문자열 배열 | 아니오 | 한계 종류의 이름들. 없으면 선언한 한계 종류가 없다 |
| `verb` | 표 | 아니오 | 동작 이름마다 동작 표 하나. 없으면 동작이 없다 |
| `reading` | 표 | 아니오 | 읽기 이름마다 읽기 표 하나. 없으면 읽기가 없다 |
| `twin` | 표 | 예 | 쌍둥이 표 |
| `group` | (보지 않는다) | | 능력 그룹의 표. `not-supported-yet`이고 범위는 키다. 그 아래는 읽지 않는다 |

**안전 표** `safe`(인라인 표든 머리 표든)

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `verb` | 문자열 | 예 | 안전 상태에 닿는 동작의 이름 |
| `confirm` | 문자열 | 예 | 확인 조건(4.4절). 왼쪽은 맨 이름이고 이 타입의 값 하나짜리 읽기다 |

**동작 표** `[verb.<동작>]`. `<동작>`은 이름이다.

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `effect` | 문자열 | 예 | 효과 등급의 철자(`EffectClass::parse`). 모르는 철자는 `effect-unknown` |
| `requires_fresh` | 문자열 배열 | 아니오 | 읽기의 이름들. 없으면 빈 목록 |
| `param` | 표 | 아니오 | 인자 이름마다 인자 표 하나. 없으면 인자가 없다 |

**인자 표** `[verb.<동작>.param.<인자>]`. `<인자>`는 이름이다.

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `type` | 문자열 | 예 | 인자 타입 낱말(4.3절) |
| `limit` | 문자열 | 아니오 | 이 인자를 대어 보는 한계 종류의 이름 |

**읽기 표** `[reading.<읽기>]`. `<읽기>`는 이름이다.

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `class` | 문자열 | 예 | `level`. `event`는 `not-supported-yet`이고 그 표의 나머지는 읽지 않는다 |
| `origin` | 문자열 | 예 | 출처의 철자(`Origin::parse`). 모르는 철자는 `origin-unknown` |
| `poll_period` | 문자열 | 예 | 시간(4.3절) |
| `unit` | 문자열 | 셋 가운데 하나 | 값 하나짜리 양의 읽기. 단위 철자 |
| `values` | 문자열 배열 | 셋 가운데 하나 | 값 하나짜리 낱말의 읽기. 열거 낱말들, 하나 이상 |
| `field` | 표 | 셋 가운데 하나 | 필드가 여럿인 읽기. 필드 이름마다 필드 표 하나, 하나 이상 |

- `unit`, `values`, `field` 가운데 정확히 하나가 있다. 하나도 없으면 `key-missing` 하나(범위는 그 표)이고, 둘 이상이면 파일에서 먼저 쓰인 것을 두고 뒤의 것마다 `key-conflict`다.
- 읽기의 꼴(값 하나짜리인지, 어떤 필드를 가졌는지)은 남은 키, 곧 먼저 쓰인 키가 정한다. 그래서 `unit`이 먼저 쓰였으면 뒤의 `field` 표는 충돌이고, 그 읽기는 자기 이름의 필드 하나만 가진다. 읽기의 꼴을 보는 곳(`safe.confirm`, 쌍둥이의 `value`, `fields`의 키)도 남은 키로 본다. 충돌한 키에 기대는 검사를 하지 않는 것이다(5.1절 원칙 3).
- `class = "event"`인 읽기는 그 값의 `not-supported-yet` 하나만 받는다. 그 표의 빠진 키도 모르는 키도 내지 않는다. 다른 곳에서 그 읽기를 가리키는 이름은 표 키로 풀리지만(5.1절 원칙 4) 그 읽기의 꼴은 모르는 것이므로, 그 읽기에 필드 이름을 대어 보지 않는다.
- 읽기 표에는 `limit`이 없다. 값 하나짜리 읽기의 필드는 한계 종류를 갖지 않는다(부분집합의 키 그대로다).

**필드 표** `[reading.<읽기>.field.<필드>]`. `<필드>`는 이름이다.

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `unit` | 문자열 | 예 | 단위 철자 |
| `limit` | 문자열 | 아니오 | 이 값을 대어 보는 한계 종류의 이름 |

**쌍둥이 표** `[twin]`

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `state` | 표 | 아니오 | 상태 변수 이름마다 처음 값의 리터럴(4.4절) |
| `input` | 표 | 아니오 | 입력 이름마다 아무것도 몰지 않을 때의 값의 리터럴 |
| `verb` | 표 | 아니오 | 동작 이름마다 쌍둥이 동작 표 하나 |
| `reading` | 표 | 아니오 | 읽기 이름마다 쌍둥이 읽기 표 하나 |

**쌍둥이 동작 표** `[twin.verb.<동작>]`

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `set` | 표 | 예 | 상태 변수 이름마다 식(4.4절) |

**쌍둥이 읽기 표** `[twin.reading.<읽기>]`

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `when` | 문자열 배열 | `otherwise`와 함께 | 조건들(4.4절), 하나 이상 |
| `value` | 문자열 | 둘 가운데 하나 | 식. 필드 `<읽기>`의 식이다: `fields = { <읽기> = ... }`와 같다 |
| `fields` | 표 | 둘 가운데 하나 | 필드 이름마다 식 |
| `otherwise` | 문자열 | `when`과 함께 | `when`이 성립하지 않을 때의 리터럴 |

- `value`와 `fields` 가운데 정확히 하나가 있다. 없으면 `key-missing` 하나, 둘 다 있으면 뒤에 쓰인 것이 `key-conflict`다.
- `when`과 `otherwise`는 함께 있거나 함께 없다. 하나만 있으면 없는 쪽의 `key-missing`이다(범위는 그 표).
- `when`과 `otherwise`는 `value`와만 쓴다. `fields`가 있는 표의 `when`과 `otherwise`는 저마다 `key-conflict`다(`otherwise`는 값 하나이기 때문이다). 그런 표에서는 바로 위의 짝 규칙을 보지 않는다.

**TOML의 종류.** 표의 "TOML"과 다른 종류의 값(부동소수와 날짜, 곧 `TreeKind::Other`를 포함)은 `value-type`이고 범위는 그 값이다. 배열의 원소도 그렇다. 예외는 표가 따로 적은 `per_channel`(`not-supported-yet`)뿐이다. 표는 인라인 표로 써도 머리 표로 써도 같다(트리가 같다).

**빈 값.** 비어 있으면 `value-type`인 것은 `values`, `field`, `when`뿐이다(하나 이상을 받는다). 쌍둥이의 `fields`, `set`, `state`, `input`, 그리고 `limit_kinds`, `requires_fresh`는 비어도 받는다.

### 4.3 낱말과 값의 꼴

**인자 타입 낱말** (`[verb.<동작>.param.<인자>]`의 `type`, 설계 6.8절)

| 낱말 | `ValueType` |
|---|---|
| `voltage` | `Quantity(Voltage)` |
| `current` | `Quantity(Current)` |
| `power` | `Quantity(Power)` |
| `resistance` | `Quantity(Resistance)` |
| `frequency` | `Quantity(Frequency)` |
| `duration` | `Quantity(Duration)` |
| `ratio` | `Quantity(Ratio)` |
| `int` | `Int` |
| `bool` | `Bool` |
| `text` | `Text` |

- 설계 6.8절의 나머지 낱말 `temperature bytes address path image`와 `(`로 시작하는 글(열거 `(fast|slow)`)은 `not-supported-yet`이다.
- 그 밖의 글은 `value-type`이다. 장비 타입 이름(역할 인자)은 그룹의 인자이지 동작의 인자가 아니다.

**읽기 등급 낱말** (`class`): `level` → `ReadingClass::Level`. `event`는 `not-supported-yet`. 그 밖은 `value-type`.

**효과 등급과 출처**: `hbs_schema.md` 7절의 철자 표다. `de_energize`, `setpoint_readback`처럼 쓴다.

**이름**: `Name::new`가 받는 글(`[A-Za-z_][A-Za-z0-9_]*`). 이름이어야 하는 글이나 키가 이름이 아니면 `name-invalid`다. 이름이어야 하는 것: `verb`, `param`, `reading`, `field`, `twin.state`, `twin.input`, `twin.verb`, `twin.reading`, `set`, `fields`의 키, `limit_kinds`·`requires_fresh`·`values`의 원소, `safe.verb`, `limit`, 식 `{…}`의 안.

**단위 철자** (`unit`): `decode_type`이 받은 `units`에서 철자가 정확히 같은 단위. 없으면 `unit-unknown`.

**시간** (`poll_period`): `Quantity::parse(글, units)`로 읽는다.

| 결과 | 진단 |
|---|---|
| `Err(UnitMissing)` | `unit-missing` |
| `Err(UnitUnknown { .. })` | `unit-unknown` |
| 그 밖의 `Err` | `value-type` |
| 차원이 `Duration`이 아니다 | `dimension-mismatch` |
| `to_nanos()`가 `Err`이다(ns의 정수배가 아니거나 범위 밖) | `value-type` |
| 0 ns | `value-type`. 0인 주기로는 표본의 간격이 정해지지 않는다 |
| 그 밖 | 그 ns |

### 4.4 쌍둥이의 글

**리터럴** (`state`와 `input`의 값, `otherwise`, 식의 셋째 갈래)

1. 글이 이름이면 `Value::Word(그 이름)`이다.
2. 아니면 `Quantity::parse(글, units)`다. `Ok(q)`면 `Value::Quantity(q)`다. 오류는 위 시간 표의 앞 세 줄과 같다.

리터럴은 상태 변수를 가리키지 않는다. `otherwise = "output"`은 낱말 `output`이다.

**식** (`set`의 값, `value`, `fields`의 값). 먼저 맞는 것이다.

1. 글이 `{`로 시작하고 `}`로 끝나며 두 글자 이상이면 인자다. 사이의 글이 이름이 아니면 `name-invalid`다. 쌍둥이 동작 표 `[twin.verb.<동작>]` 안에서, 그 이름이 `[verb.<동작>.param]`의 키이면 `TwinExpr::Param`이다. 아니면 `twin-name-unknown`이다(쌍둥이 읽기 표에는 인자가 없다).
2. 글이 이름이고 `twin.state`나 `twin.input`의 키이면 `TwinExpr::Var`이다.
3. 그 밖에는 리터럴이고 `TwinExpr::Literal`이다.

그래서 `set = { output = "on" }`의 `on`은 낱말이고, `value = "voltage"`의 `voltage`는 상태 변수다. 상태 변수의 이름을 잘못 쓴 글은 낱말로 읽힌다. 복호기는 식의 값이 필드나 변수의 타입에 맞는지 보지 않는다(10절).

- 상태 변수나 입력의 키 집합을 모르면(5.1절 원칙 3의 깨진 자리) 이름인 식은 2번에 들지 않아 리터럴의 낱말이다. 그때는 그 자리에 이미 진단이 있으므로 `value`는 `None`이다.
- 인자 집합을 모르면(가리키는 동작이 없거나 그 표나 `param`이 깨졌다) `{p}`는 대어 보지 않고 `TwinExpr::Param`이다.

**조건** (`safe.confirm`, `when`의 원소). `hbs_script::parse_condition(글)`로 읽는다. 글은 TOML 문자열의 값(따옴표와 탈출을 푼 것)이다.

| 결과 | 진단 |
|---|---|
| `Ok`이고 1단계의 꼴이 아니다(아래) | `not-supported-yet` |
| `Err`이고 종류가 `not-supported-yet` | `not-supported-yet` |
| 그 밖의 `Err` | `condition-invalid` |
| `Ok`이고 왼쪽이 `Operand::Bare`가 아니다(인자 없는 `역할.읽기[.필드]`) | `operand-not-allowed` |
| `safe.confirm`의 맨 이름이 이 타입의 읽기가 아니거나 `field` 표가 있는 읽기다 | `member-unknown` |
| `when`의 맨 이름이 `twin.state`나 `twin.input`의 키가 아니다 | `twin-name-unknown` |
| 그 밖 | 그 `Condition` 그대로. 범위는 조건 글 안의 위치다 |

- 1단계의 꼴: 왼쪽이 맨 이름이나 인자 없는 `역할.읽기[.필드]`이고, 시험이 비교나 범위이며, 값이 수, 양, 낱말인 조건이다. 그 밖의 꼴(계약 22의 읽기 인자, `call`이나 `$`인 원천, 원천만 쓴 조건, `contains`, `matches`, 문자열, `+-`, `0x`·`0b` 수 같은 값)은 다른 어떤 지적보다 먼저 `not-supported-yet`이다(꾸러미 S2-C 계획 W-4). 1단계 해석기는 그런 꼴을 경계 표시의 `Err`로 거절하고, 전체 문법의 해석기(S2-N4a)는 타입으로 읽는다. 어느 쪽이든 이 크레이트의 답은 같다.
- 해석기의 `Err`는 그 진단의 종류의 철자가 이 크레이트의 `not-supported-yet`(`CatalogKind::NotSupportedYet.as_str()`)과 같으면 `not-supported-yet`이고, 그 밖은 모두 `condition-invalid`다. 경계 표시의 철자는 모든 크레이트에 하나다(계획 C-7). 이 크레이트는 `ScriptKind`를 부르지 않는다. 해석기의 문장은 `condition-invalid`의 문장 끝에 덧붙는다(문장은 계약이 아니다).
- 진단의 범위는 언제나 그 문자열 값 전체(따옴표 포함)다. TOML 문자열에는 탈출이 있을 수 있어서 조건 안의 위치를 파일의 위치로 옮기지 않는다(`hbs_script.md` 10절).
- `safe.confirm`의 맨 이름 `r`은 읽기 `r`의 필드 `r`이다. 그래서 필드가 여럿인 읽기는 가리킬 수 없다.
- 조건의 값이 그 읽기나 변수의 타입에 맞는지는 보지 않는다. 안전 확인은 `hbs_plan`이 역할마다 낮추면서(`PlanSafe::confirm`) 값을 바꾸고, 쌍둥이의 조건은 `hbs_sim`이 평가한다.

## 5. 복호 `decode_type`

### 5.1 원칙

1. 트리를 뿌리부터 4.2절의 표대로 읽는다. 모든 표를 끝까지 읽고 찾은 것을 모두 알린다. 예외: `group`의 아래, `class = "event"`인 읽기 표의 나머지. `key-conflict`인 키의 값도 읽고 그 값의 진단을 낸다(키에 하나, 값에 하나). `key-unknown`인 키의 값은 받을 스키마가 없으므로 보지 않는다.
2. 키 하나, 값 하나(배열의 원소 하나)에 진단은 많아야 하나다. 한 키나 값에 여러 규칙이 걸리면 이 문서에 먼저 적힌 규칙이다: TOML의 종류, 이름의 꼴, 낱말과 값의 꼴, 이름 참조, 겹침.
3. 진단이 붙은 값에 기대는 검사는 하지 않는다. 진단이 꼬리를 물지 않는다. 예: 읽기가 아닌 `[twin.reading.x]`의 필드 이름은 보지 않는다.
   - 선언하는 자리 자체에 진단이 있으면 그 자리의 이름 집합은 모르는 것으로 두고, 그것을 가리키는 참조는 보지 않는다. 그런 자리: `limit_kinds`가 배열이 아니거나 문자열이 아닌 원소가 있다, `verb`나 `reading`이 표가 아니다, `twin.state`나 `twin.input`이 표가 아니다, 동작 표나 그 `param`이 표가 아니다.
   - 쌍둥이 키가 아무것도 가리키지 않으면(5.3절의 `twin-name-unknown`, 또는 이름이 아닌 키) 그 키에 기대는 검사를 하지 않는다. `[twin.verb.<x>]`이면 그 표의 `{p}`를 인자에 대어 보지 않고, `[twin.reading.<x>]`이면 `fields`의 키와 `value`를 그 읽기에 대어 보지 않는다. 그 동작이나 읽기에 기대지 않는 검사는 한다: `set`의 키를 상태 변수에 대어 보기, `when`의 이름, 식과 리터럴의 꼴.
4. 이름 참조는 쓴 그대로의 표 키로 푼다. 가리킨 표의 내용에 진단이 있어도 그 이름은 선언된 것이다.
5. 진단은 모두 심각도 `error`이고 `data`는 `DiagnosticData::None`이다. 그래서 진단이 하나라도 있으면 `value`는 `None`이다. 모르는 부분을 빼고 읽은 타입은 없다.
6. 기본값을 채우지 않는다. 선택 키가 없을 때의 결과는 4.2절의 표가 적은 "없음"(빈 목록)뿐이고, 필수 키가 없으면 진단이다.

### 5.2 진단

`Diagnostic::kind`는 `DiagnosticKind(kind.as_str())`이고 `kind`는 `CatalogKind`의 갈래다. `message`는 사람이 읽는 한국어 문장이고 계약이 아니다. 다만 모르는 키와 철자(`key-unknown`, `effect-unknown`, `origin-unknown`, `unit-unknown`, `not-supported-yet`)의 문장에는 쓴 그대로의 글이 든다(FB-2). `key-missing`의 문장에는 빠진 키의 이름이 든다: 한 표에서 빠진 키가 여럿이면 그 진단들은 문장으로만 다르고(`Diagnostic`의 `==`는 문장을 견주지 않는다), 5.4절의 키 순서는 문장으로 보인다.

층은 이웃 계약 16(`hbs_bench.md` 6절)과 같은 원칙으로 가른다. 같은 이름의 종류는 두 복호기에서 층이 같다. `syntax`: 값 하나의 글이 이름, 타입 id, 양, 조건의 꼴이 아니거나 제품의 철자 표(단위 표, `hbs_schema`의 효과 등급과 출처)에 없다. `structure`: 파일의 스키마가 그 자리에 받는 키와 값이 아니다. `binding`: 값이나 키를 그 값 밖의 것(같은 파일의 다른 표나 목록)에 댄다.

| 이름 | 층 | 무엇 | 범위 |
|---|---|---|---|
| `key-unknown` | `structure` | 그 표가 받지 않는 키 | 그 키 |
| `key-missing` | `structure` | 필수 키, 또는 "셋(둘) 가운데 하나"가 없다 | 그 키가 없는 표(`TreeTable::range`) |
| `key-conflict` | `structure` | 서로 배제하는 키가 한 표에 있다(4.2절) | 뒤에 쓰인 키 |
| `value-type` | `structure` | TOML의 종류가 다르다. 글이 그 키가 받는 꼴이 아니다(인자 타입 낱말, 읽기 등급 낱말, 시간, 리터럴). 빈 `values`, `field`, `when` | 그 값 |
| `schema-unknown` | `structure` | `schema`가 1이 아니다 | 그 값 |
| `not-supported-yet` | `structure` | 설계에 있지만 1단계 부분집합 밖의 꼴: `group`, 참거짓이 아닌 `per_channel`, `class = "event"`, 뒤 계약의 인자 타입 낱말, 1단계의 꼴이 아닌 조건(4.4절의 조건. 해석기가 경계 표시로 거절했든 타입으로 읽었든) | `group`은 그 키, 나머지는 그 값 |
| `dimension-mismatch` | `structure` | 시간이 아닌 `poll_period` | 그 값 |
| `operand-not-allowed` | `structure` | 조건의 왼쪽이 맨 이름이 아니다 | 그 문자열 값 |
| `name-invalid` | `syntax` | 이름이어야 하는 키나 글이 이름이 아니다 | 그 키, 또는 그 값 |
| `type-id-invalid` | `syntax` | `type`이 타입 id가 아니다 | 그 값 |
| `condition-invalid` | `syntax` | 조건 문법에 맞지 않는 글 | 그 문자열 값 |
| `effect-unknown` | `syntax` | 제품에 없는 효과 등급 철자 | 그 값 |
| `origin-unknown` | `syntax` | 제품에 없는 출처 철자 | 그 값 |
| `unit-missing` | `syntax` | 단위가 없는 양(시간, 리터럴) | 그 값 |
| `unit-unknown` | `syntax` | 단위 표에 없는 철자 | 그 값 |
| `member-duplicate` | `binding` | 겹친 이름: 동작과 같은 이름의 읽기, `limit_kinds`·`requires_fresh`·`values`에 두 번 나온 이름, `twin.state`와 `twin.input`에 다 있는 이름 | 뒤에 쓰인 키나 원소 |
| `member-unknown` | `binding` | `safe.verb`가 동작이 아니다. `safe.confirm`의 맨 이름이 값 하나짜리 읽기가 아니다 | 그 값 |
| `limit-kind-undeclared` | `binding` | `limit`이 `limit_kinds`에 없다 | 그 값 |
| `fresh-unknown` | `binding` | `requires_fresh`의 원소가 읽기가 아니다 | 그 원소 |
| `twin-name-unknown` | `binding` | 쌍둥이 항목이 선언되지 않은 것을 가리킨다(5.3절) | 그 키, 또는 그 값 |

`not-supported-yet`은 "설계의 꼴이지만 이 단계의 부분집합 밖이다"라는 뜻이다. 1단계가 끝나도 남고, 부분집합을 넓히는 계약(24)이 없앤다.

### 5.3 이름 참조와 겹침

| 쓰인 곳 | 가리켜야 하는 것 | 아니면 |
|---|---|---|
| 인자와 필드의 `limit` | `limit_kinds`의 이름 | `limit-kind-undeclared` |
| `requires_fresh`의 원소 | `reading`의 키 | `fresh-unknown` |
| `safe.verb` | `verb`의 키 | `member-unknown` |
| `safe.confirm`의 맨 이름 | `field` 표가 없는 `reading`의 키 | `member-unknown` |
| `[twin.verb.<동작>]`의 `<동작>` | `verb`의 키 | `twin-name-unknown`(키) |
| `[twin.reading.<읽기>]`의 `<읽기>` | `reading`의 키 | `twin-name-unknown`(키) |
| `set`의 키 | `twin.state`의 키 | `twin-name-unknown`(키). 입력은 동작이 바꾸지 않는다 |
| `fields`의 키 | 그 읽기의 `field` 키. `field`가 없는 읽기면 읽기 자신의 이름 | `twin-name-unknown`(키) |
| `value` | 그 읽기에 `field` 표가 없다 | `twin-name-unknown`(키 `value`). `value`가 남은 키일 때만이다: `value`가 충돌이면 그 키에는 이미 `key-conflict`가 있다 |
| 식 `{p}` | 그 쌍둥이 동작의 `[verb.<동작>.param]` 키 | `twin-name-unknown`(값) |
| `when`의 맨 이름 | `twin.state`나 `twin.input`의 키 | `twin-name-unknown`(값) |

겹침(`member-duplicate`)은 뒤에 쓰인 쪽에 붙는다. "뒤"는 범위의 시작이 큰 쪽이다. 같은 표의 키는 TOML이 이미 겹치지 못하게 한다.

- 이름이 먼저다(5.1절 원칙 2의 차례). `safe.verb`가 이름이 아니면 `name-invalid` 하나이고 `member-unknown`은 내지 않는다. 이름의 꼴 진단이 있는 키나 원소는 겹침을 보는 데 들지 않는다.
- 참조의 진단이 겹침보다 먼저다. 참조의 진단을 받은 원소는 겹침을 보는 데 들지 않는다: `requires_fresh = ["volts", "volts"]`는 `fresh-unknown` 둘이고 `member-duplicate`는 없다.

쌍둥이가 모든 동작과 읽기에 항목을 가질 필요는 없다. 항목이 없는 동작이나 읽기를 시뮬레이터가 어떻게 답하는지는 계약 44의 일이다.

### 5.4 순서

`Decoded::diagnostics`는 다음 순서다: 범위의 시작, 범위의 끝, 5.2절 표에서 종류의 순서, 그리고 같은 표의 `key-missing`끼리는 4.2절 표에서 키의 순서("셋 가운데 하나"와 "둘 가운데 하나"는 그 무리의 첫 키 자리, `when`과 `otherwise`의 짝은 빠진 쪽의 자리).

- 종류의 순서는 `CatalogKind`의 갈래 순서이고 5.2절 표의 순서와 같다. 무리의 첫 키 자리는 읽기 표에서 `unit`의 자리, 쌍둥이 읽기 표에서 `value`의 자리다.

### 5.5 값

진단이 없으면 `value`는 다음이다. 목록은 모두 파일의 순서(`TreeTable::entries`의 순서)다.

- `id`: `TypeId::parse(type)`. `per_channel`: 그 참거짓. `limit_kinds`: 그 이름들.
- `safe`: `SafeState { verb, confirm }`.
- `verbs`: `verb`의 키마다 `Verb { name, effect, params, requires_fresh }`. `params`는 `param`의 키마다 `Param { name, value_type, limit, required: true }`.
- `readings`: `reading`의 키마다 `Reading { name, class: Level, origin, fields, poll_period: Some(..) }`.
  - `unit`이면 필드 하나 `ReadingField { name: 읽기 이름, value_type: Quantity(단위의 차원), unit: Some(단위), limit: None }`.
  - `values`면 필드 하나 `ReadingField { name: 읽기 이름, value_type: Enum(낱말들), unit: None, limit: None }`.
  - `field`면 그 키마다 `ReadingField { name, value_type: Quantity(단위의 차원), unit: Some(단위), limit }`.
  - 단위는 `units`의 그 `Unit`을 복제한 것이다.
- `twin`: `state`와 `input`의 키마다 `TwinVar { name, initial: 리터럴 }`, `twin.verb`의 키마다 `TwinVerb { verb, set }`, `twin.reading`의 키마다 `TwinReading { reading, when, values, otherwise }`. `value`면 `values`는 `[(읽기 이름, 식)]`이다. 없는 선택 표는 빈 목록이다.

## 6. 쌍둥이

이 계약은 쌍둥이를 데이터로 적을 뿐이고 돌리지 않는다. 뜻은 계약 44(`hbs_sim.md`)가 정한다. 이 문서가 적는 것은 그 데이터의 모양이다.

- 상태 변수와 입력은 `twin.state`와 `twin.input`의 이름이고, 처음 값은 리터럴이다. DUT 모델의 `[initial.<역할>]`이 상태 변수의 처음 값을 바꿀 수 있다(계약 16, OD-4). 입력은 DUT 모델의 규칙이 몬다(`draw`).
- 동작의 `set`은 상태 변수에 식의 값을 넣는다. `{p}`는 그 호출의 인자 `p`다.
- 읽기는 `when`의 조건이 모두 성립하면 `values`의 식에서, 아니면 `otherwise`에서 값을 얻는다. 출처는 그 읽기가 선언한 출처다.
- 1단계의 std 쌍둥이는 `tripped`을 내지 않고, 전류 제한, 보호, 정격을 모형으로 갖지 않는다(계획 1.2절). 계약 24가 더한다.

## 7. 레지스트리

- `Registry`는 타입들과 단위 표를 묶은 변하지 않는 값이다. 만든 뒤에 바꾸는 공개 함수가 없다.
- `new(types, units)`: 앞에서부터 보아 앞의 타입과 같은 `TypeId`를 가진 첫 타입이 있으면 `Err(DuplicateType(그 id))`다. 합치거나 하나를 고르지 않는다. 아니면 `types`를 준 순서대로 담는다. 빈 목록도 레지스트리다. `new`는 타입의 불변식(3절)을 다시 보지 않는다: 타입은 `decode_type`에서 온다. 겹침은 순서 있는 집합으로 찾고 해시를 쓰지 않으므로 답이 맵의 순서에 기대지 않는다(9절 6).
- `types()`는 `new`에 준 순서다. `units()`는 준 단위 표다.
- `lookup(name)`은 `id.name`이 `name`과 바이트로 같은 타입들이다.

  | 그런 타입 | 답 |
  |---|---|
  | 없다 | `Missing` |
  | 하나 | `Found(그 타입)` |
  | 둘 이상 | `Ambiguous(그 id들)`. major가 작은 것부터. 타입은 주지 않는다 |

- 맨 이름을 버전 없이 쓰는 것(`uses supply`, DUT 프로필의 `type = "supply"`)은 `hbstudio.toml`이 버전을 고정하기 전까지의 규칙이다(OD-25, 계약 23).
- 이름은 쓴 그대로 견준다. `Supply`, `acme.supply`는 `supply`가 아니다.

## 8. std 팩의 자리

- 저장소의 `packs/std/`이고, 설치되면 `hbs.exe` 옆의 `packs\std\`다(설계 4장의 `<설치>\packs\`, OD-7).
- 1단계에는 `pack.toml`이 없다. 적재하는 타입 파일은 고정 목록 `types\supply.type.toml` 하나다. 그 목록은 파일을 읽는 쪽(계약 21의 `hbs_cli`)의 상수이고, 이 크레이트에는 경로가 없다. 계약 23과 24가 매니페스트를 더하고 목록을 그것으로 바꾼다.
- 시뮬레이터는 호스트가 넘긴 사본을 다이제스트와 함께 읽는다(계약 44, OD-6). 두 프로세스가 같은 크레이트로 같은 바이트를 복호한다.
- 제품에 실린 타입 파일도 사용자 팩의 타입과 같은 형식이고 같은 복호기를 지난다(설계 1장 원칙 3, I14). 내장된 대체 경로는 없다.

## 9. 보장

1. 레지스트리는 변하지 않는다. 같은 `TypeId`의 타입 둘은 거부하고 합치지 않는다.
2. 두 major가 가진 맨 이름은 `Ambiguous`이고 첫 일치를 고르지 않는다(FB-8).
3. 타입은 선언한 대로만 알려진다. 이름에서 뜻을 읽지 않는다. 모르는 효과 등급이나 출처의 철자는 원문이 든 진단이고 기본값으로 바뀌지 않는다.
4. 부분집합 밖의 파일은 모르는 부분을 빼고 복호되지 않는다. 진단이 하나라도 있으면 `value`는 `None`이다.
5. 진단은 모두 그 트리를 읽은 파일의 바이트 범위를 가진다. 없는 키의 진단은 그 키가 없는 표의 범위를 가진다.
6. 같은 트리와 같은 단위 표는 같은 `Decoded`를 준다. 시계, 주소, 맵의 순서에 기대지 않는다.
7. `decode_type`과 `lookup`은 어떤 입력에도 panic하지 않는다.

## 10. 호출자가 가정하면 안 되는 것

- 맨 타입 이름이 언제나 풀린다. 두 major가 등록되면 `Ambiguous`다(OD-25).
- 읽기에 단위가 있다. 낱말 값에는 없다.
- 열거 낱말에 제품이 아는 뜻이 있다. `output`의 `unknown`은 제품에게 뜻이 없는 낱말이다(OD-44).
- 쌍둥이가 파일이 말하지 않은 것을 모형으로 갖는다(트립, 전류 제한, 정격). 쌍둥이가 모든 동작과 읽기에 항목을 가진다.
- 쌍둥이 식의 값, 리터럴, 조건의 값이 선언된 필드나 인자의 타입에 맞는다. 복호기는 이름과 꼴만 본다.
- `safe.verb`의 동작이 인자를 받지 않는다, 또는 그 효과 등급이 `de_energize`다. 복호기는 그 동작이 있는지만 본다.
- 손으로 지은 `DeviceType`이 3절의 불변식을 지킨다. 필드는 공개다.
- `types()`의 순서에 뜻이 있다. 그것은 `new`에 준 순서일 뿐이다.
- 타입 이름이 파일 이름과 같다. 1단계는 보지 않는다.
- `per_channel`이 채널이 무엇인지 말한다. 채널은 호스트가 연 장비에서 안다(계약 21의 `OpenedRole`).
- `lookup`, `verb`, `reading`의 비용. 이 계약은 정하지 않는다.
- `Diagnostic::message`의 글. `Debug` 출력의 모양.

## 11. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| 다른 타입(`relay@1`, `debugger@1`, `console@1`, `can@1`)과 `raw` 끝점 | 계약 24가 계약 17을 넓힌다 |
| 능력 그룹과 그 동작·읽기(`protection`, `watchdog`, `remote_sense`, `ramp`, `telemetry`), 사건(`trip`)과 스트림, 정격, 벤더 동작, 팩이 더하는 단위, 맨 앞 인자를 선언하는 키, 도움말 | 계약 24. 그때 그 키의 철자가 정해지고 `not-supported-yet`과 `key-unknown`의 자리가 타입으로 바뀐다 |
| 명령, 검색, 세대 id, 레지스트리 스냅샷 | 계약 26 |
| 팩 매니페스트(`pack.toml`)와 팩 찾기, `hbstudio.toml`의 버전 고정, 전체 `TypeId`로 찾기 | 계약 23, 24 |
| `ReadingClass`와 인자 타입 낱말의 공개 철자 함수 | 정해진 것이 없다. 쓰는 쪽이 생기면 계약 변경으로 더한다 |

## 12. fixture

### 12.1 데이터 (주인: 계약 17)

`.gitattributes`의 `* -text` 아래에서 바이트 그대로다.

**타입 파일** `packs/std/types/supply.type.toml`. 제품 데이터이고 기준으로도 쓴다.

- 1411바이트, 71줄. UTF-8이고 모두 ASCII다. LF이고 BOM이 없고 끝 줄바꿈이 하나다. 탭, 들여쓰기, 줄 끝 공백, 주석이 없다.
- 내용은 계획 1.2절 그대로다. 줄 순서는 설계 14장의 발췌를 따르고, 그 발췌에 없는 키(`poll_period`, 읽기 `current`·`setpoint`·`output`, 필드 표, `values`, `input`, `[twin.verb.off]`, 쌍둥이 읽기 셋)를 계획이 적은 자리에 넣었다. 머리 표 사이의 빈 줄은 동작 하나, 읽기 하나의 묶음을 가른다.
- `schema` 줄이 없다(형식 1). 그룹, 사건, 정격이 없다.

**다이제스트** `fixtures/s1/digests/types.txt`. 첫 줄 `hbs-digests 1`. 그다음 줄 하나: `sha256:<소문자 16진수 64자>`, U+0020 둘, 저장소 뿌리에서의 경로 `packs/std/types/supply.type.toml`. LF이고 끝 줄바꿈이 있다. 꼴은 `tests.txt`와 같다(`hbs_script.md` 12.1절).

### 12.2 코드 (`hbs_catalog::fixtures`)

cargo 기능 `fixtures` 뒤에 있다. 손으로 만든 값만 돌려준다. `decode_type`, `Registry::new`, TOML 해석기, `parse_condition`, 수와 양의 해석기를 부르지 않는다. 만들 수 없는 것을 받으면 fixture 이름과 틀린 것을 적은 `panic!`으로 알린다.

| 이름 | 돌려주는 것 |
|---|---|
| `TEXT_SUPPLY_V1` | 타입 파일의 글(`include_str!`) |
| `TEXT_DIGESTS_TYPES` | `types.txt`의 글 |
| `tree_supply_v1() -> Tree` | `parse_toml`이 그 파일에서 내야 하는 트리. `hbs_schema::fixtures::TreeBuilder`로 `TEXT_SUPPLY_V1` 위에 짓는다 |
| `supply_v1() -> DeviceType` | `decode_type(&tree_supply_v1(), &UnitTable::product())`의 `value`가 되어야 하는 타입. 구조체 리터럴이다 |
| `digest_supply_v1() -> Digest` | 그 파일의 다이제스트. `types.txt`의 값과 같다 |
| `registry_std() -> Registry` | 타입 `supply_v1()` 하나와 `UnitTable::product()` |
| `registry_two_majors() -> Registry` | 손으로 만든 `supply@2`와 `supply_v1()`, 이 순서. `supply@2`는 `supply_v1()`에서 major만 2다. 높은 major를 먼저 두어, 목록 순서의 답과 major 순서의 답이 다르다 |
| `registry_with_destructive() -> Registry` | 타입 하나: `supply_v1()`의 동작 셋 뒤에 동작 `erase`(효과 등급 `destructive`, 인자 없음, `requires_fresh` 없음)를 더한 `supply@1`. 쌍둥이에는 `erase`의 항목이 없다. 프로세스 없는 사례 `effect_refused`(계획 1.4절)가 쓴다 |

- `supply_v1()`의 조건(`safe.confirm`, 쌍둥이 읽기 `voltage`와 `current`의 `when`)은 `hbs_script::fixtures::condition("output == off", &["output"], compare(CompareOp::Eq, word("off")))`처럼 지은 것이다. 범위는 조건 글 안의 위치다.
- `supply_v1()`의 `poll_period`는 모두 `Some(Nanos(100_000_000))`이고, 리터럴 `"0 V"`와 `"0 A"`는 `volts(0, 0)`, `amps(0, 0)`이다.
- 레지스트리 셋은 `Registry::new`를 거치지 않고 부분에서 짓는다(계획 계약 17). 셋 모두 `new`가 받아들이는 레지스트리다: 같은 id가 없다.
- fixture가 부르는 것: `hbs_schema::fixtures`의 `TreeBuilder`, `TreeItem`, `name`, `unit`, `type_id`, `volts`, `amps`, `hbs_script::fixtures`의 `condition`, `compare`, `word`, 그리고 `Digest::new`, `UnitTable::product`. 크레이트 안쪽의 것은 하나다: `Registry::assemble(types, units) -> Registry`(`pub(crate)`, 기능 `fixtures`일 때만 있다). 받은 부분을 확인 없이 그대로 담는다. 구현을 고치는 꾸러미는 이 시그니처와 뜻을 지킨다. `Registry`의 비공개 필드는 바꿀 수 있다(더한 것은 `assemble` 안에서 만든다).

## 13. 구현 꾸러미가 닫은 것

구현 꾸러미 S1-5가 ACC-1.9의 타입 부분을 닫았다. 시험은 통합 시험 대상 하나(`tests/hbs_catalog.rs`)의 모듈이다. 통합 시험은 fixture를 쓰므로 cargo 기능 `fixtures`를 켜고 돈다.

- 타입 파일이 적재된다: `decode_type(&tree_supply_v1(), &UnitTable::product())`의 `value`가 `Some(supply_v1())`이고 진단이 없다(`tests/decode/`).
- 같은 id의 타입 둘을 `Registry::new`가 `DuplicateType`으로 거부한다. `new`로 지은 레지스트리에서 두 major의 맨 이름이 `Ambiguous`다. fixture 레지스트리 셋도 이 문서와 견준다(`tests/registry/`).
- 진단: 5.2절 표의 종류마다 그것을 내는 사례 하나 이상. 사례는 `supply`의 글을 몇 줄 고친 글이고, 트리는 `TreeBuilder`로 손으로 짓는다(이 크레이트는 `hbs_files`에 의존하지 않는다). 종류, 층, 범위, 순서를 견주고, 진단이 있으면 `value`가 `None`이다(`tests/diagnostics/`). 5.1절의 원칙, 5.3절의 참조, 5.4절의 순서는 `tests/principles/`가, std 파일 가까이의 트리에 대한 속성은 `tests/properties/`가 본다.
- 종류 이름과 층은 5.2절의 표에서 손으로 적은 목록과 견준다(`tests/kind/`). `DeviceType::verb`와 `reading`은 `tests/device_type/`, 타입 파일과 다이제스트 파일은 `tests/type_file/`, 두 fixture 모양은 `tests/forms/`가 본다(14절). 표면의 파생 trait은 `tests/surface/`가 컴파일로 본다.
- `src/fixtures/`, `packs/`, `fixtures/`, 이 문서는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

다른 꾸러미가 이 계약의 fixture로 닫은 것: `hbs_files`(S1-7)는 `parse_toml(파일 바이트) == tree_supply_v1()`과 다이제스트를, `hbs_sim`(S1-10)은 `supply_v1()`로 쌍둥이의 동작을, `hbs_plan`(S1-8)은 `registry_std()`, `registry_two_majors()`(`type-ambiguous`)로 결합을 확인한다.

## 14. 만든 방법

- 타입 파일은 계획 1.2절에서 손으로 썼다. 바이트(LF, BOM 없음, 끝 줄바꿈 하나)는 쓴 뒤에 다시 셌다.
- 다이제스트는 `Get-FileHash -Algorithm SHA256 packs\std\types\supply.type.toml`로 계산했고 `sha256sum packs/std/types/supply.type.toml`의 값과 같았다.
- 트리 fixture는 키와 값을 파일 순서대로 선언하고 `TreeBuilder`가 글과 대조했다. 모델 fixture는 계획 1.2절과 이 문서의 4절에서 구조체 리터럴로 썼다. `tests/forms/`가 두 모양을 손으로 쓴 표와 조각마다 견준다(키의 순서, 효과 등급과 출처의 철자, 단위, 쌍둥이의 식, 조건의 범위).

## 15. 계획의 글자보다 더 정한 것

S1-5가 이 문서만 읽고 구현하므로 계약 단위가 정했다. 주도 세션이 확인했다: 구현 꾸러미 S1-5가 이대로 구현했고 그 시험이 통과한다(꾸러미 S1-C 결정 18절).

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | 종류 `key-conflict`, `member-unknown`, `operand-not-allowed`를 더했다. 이웃 계약과 같은 실패에는 그 이름을 썼다: `name-invalid`, `schema-unknown`, `unit-missing`, `dimension-mismatch`(계약 16), `operand-not-allowed`(계약 43) | 계획 계약 17의 종류 목록에는 이 일곱이 없다. OD-27: 이름은 계약 저자가 정한다 |
| 2 | 층: 종류마다 하나이고(5.2절), 같은 행에서 함께 쓴 계약 16의 원칙과 이름별 층을 따랐다. 계약 17에만 있는 종류는 그 원칙으로 정했다 | 설계 6.9절은 층이 셋이라는 것만 준다 |
| 3 | 능력 그룹의 표를 뿌리 키 `group`으로 알아보고 `not-supported-yet`으로 둔다. 설계가 철자를 주지 않은 나머지(스트림, 정격, 팩 단위, 도움말, 벤더 동작)는 계약 24까지 `key-unknown`이다 | 계획: "group tables, events, `per_channel` forms, anything of design 3 outside the subset"은 `not-supported-yet`. 설계 3장과 14장은 그 키의 철자를 주지 않는다 |
| 4 | 사건은 `class = "event"`로 알아보고, 그 읽기 표의 나머지는 읽지 않는다 | 계획: "events"는 `not-supported-yet`. 설계 2장: 읽기는 사건이거나 레벨 |
| 5 | `per_channel`은 필수이고 참거짓이 아닌 값은 `not-supported-yet`이다 | 계획: "`per_channel` forms"는 `not-supported-yet`. 모델은 `bool`이고 기본값은 없다 |
| 6 | 필수: `type`, `per_channel`, `safe`, `twin`, `effect`, 인자의 `type`, 읽기의 `class`·`origin`·`poll_period`, 필드의 `unit`, 쌍둥이 동작의 `set`. 선택이고 없으면 빈 목록: `limit_kinds`, `verb`, `reading`, `requires_fresh`, `param`, `twin.state`, `twin.input`, `twin.verb`, `twin.reading` | 계획: `safe`, `twin`, 레벨의 `poll_period`가 없으면 `key-missing`. 설계 3장: "한계 종류를 선언하면" |
| 7 | 읽기의 값 타입은 `unit`(양), `values`(열거), `field`(필드 여럿) 가운데 정확히 하나에서 온다. 읽기 표에는 `type`도 `limit`도 없다. 필드 표는 `unit`(필수)과 `limit`만 받는다 | 계획 1.2절의 파일이 쓰는 키. "exactly the keys of section 1.2" |
| 8 | `poll_period`는 0보다 크고 ns의 정수배인 시간이다 | 계획: "`poll_period` is required for levels" |
| 9 | 쌍둥이의 식: `{p}`는 그 동작의 인자, 상태 변수나 입력의 이름은 변수, 그 밖은 리터럴(이름이면 낱말, 아니면 양). `set`의 왼쪽은 상태 변수뿐이다. 리터럴 자리(`state`, `input`, `otherwise`)는 변수를 가리키지 않는다 | 계획 1.2절: "a bare name is a twin state variable or input; anything else is a value literal (quantity or enumeration word)". 파일의 `set = { output = "on" }`이 낱말이어야 한다 |
| 10 | `value`는 필드 `<읽기>`의 식이다(그래서 필드가 여럿인 읽기에는 쓸 수 없다). `when`과 `otherwise`는 `value`와만 함께 쓰고, `when`은 하나 이상이다 | 계획: "either `value` (single-valued reading) or `fields`; `when` and `otherwise` are optional and come together". 모델의 `otherwise`는 값 하나다 |
| 11 | 조건: 1단계의 꼴이 아닌 조건은 해석기가 경계 표시로 거절했든 타입으로 읽었든 `not-supported-yet`, 다른 해석 오류는 `condition-invalid`, 범위는 문자열 전체. 왼쪽은 맨 이름뿐(`operand-not-allowed`). `safe.confirm`은 값 하나짜리 읽기를 가리킨다 | 계획 2.4절: 받지 않는 피연산자는 그 문맥의 진단. `hbs_script.md` 10절: 복호기는 문자열 전체의 범위로 알린다. 꾸러미 S2-C 계획 W-4 |
| 12 | `safe.verb`가 동작을 가리키는지 본다(`member-unknown`). 그 동작의 효과 등급과 인자는 보지 않는다 | 계획 3.3절: `confirm`은 같은 타입의 읽기를 가리킨다. `verb`에 대한 말은 없다 |
| 13 | 복호기는 이름과 꼴만 본다. 식, 리터럴, 조건의 값이 선언된 타입에 맞는지는 보지 않는다 | 계획의 종류 목록에 그런 검사가 없다. 안전 확인은 `hbs_plan`이 낮추고, 쌍둥이는 `hbs_sim`이 평가한다 |
| 14 | 원칙: 키·값 하나에 진단 하나, 진단이 꼬리를 물지 않는다, 이름 참조는 표 키로 푼다, 진단의 순서(5.4절). 시작이 같은 진단의 순서까지 정했다(계약 16은 그 순서를 정하지 않았다) | 계획: 진단에는 범위가 있다 |
| 15 | 선택 키 `schema`(정수 1)를 받는다. 다른 수는 `schema-unknown` | OD-21: `*.sim.toml`과 타입 파일에 선택 `schema = 1` |
| 16 | `type`은 `TypeId::parse`가 받는 글이면 된다. 점이 든 팩 이름공간도 받는다 | `hbs_schema.md` 5절: 점 앞은 팩의 이름공간이고 계약 24부터 쓴다 |
| 17 | 인자 타입 낱말 가운데 `temperature bytes address path image`와 `(…)` 열거는 `not-supported-yet`, 그 밖의 글은 `value-type` | 계획: 1단계 `ValueType`이 되는 낱말 열 |
| 18 | `values`, `field`, `when`이 비어 있으면 `value-type` | 정한 것이 없다 |
| 19 | `Registry::new`의 `DuplicateType`은 앞의 것과 id가 같은 첫 타입의 id다. `types()`는 준 순서다. `Ambiguous`의 id는 major가 작은 것부터다 | 계획: 같은 id는 거부, 두 major는 `Ambiguous` |
| 20 | fixture: `registry_two_majors()`는 `supply@2`를 먼저 둔다. `registry_with_destructive()`의 동작 이름은 `erase`다. `TEXT_DIGESTS_TYPES`를 더했다. 레지스트리는 크레이트 안쪽의 `Registry::assemble`로 짓는다 | 계획: "the std type and a hand-made `supply@2`", "a hand-built type with a `destructive` verb", "registries are built through private fields" |
| 21 | 타입 파일에는 주석이 없다. 줄 순서는 설계 14장의 순서에 계획이 더한 키를 넣은 것이다 | 계획 1.2절은 키와 값만 적었다 |

S1-5가 구현하며 이 표 밖에서 고른 읽기(S1-5 보고의 "설계 결정과 이유" 1~15)도 결정 18절이 구현된 대로 확인했고, 그 동작을 말하는 곳에 적었다(꾸러미 S1-C 결정 21절).

| 읽기 | 적은 곳 |
|---|---|
| 1. 충돌한 키의 값도 읽는다. 모르는 키의 값은 보지 않는다 | 5.1절 원칙 1 |
| 2. 읽기의 꼴은 남은 키(먼저 쓰인 키)가 정한다 | 4.2절 읽기 표의 글머리 |
| 3. 깨진 선언 자리에는 대어 보지 않는다 | 5.1절 원칙 3 |
| 4. 사건 읽기는 그 값의 진단 하나만 받고 꼴을 모른다 | 4.2절 읽기 표의 글머리 |
| 5. 아무것도 가리키지 않는 쌍둥이 키의 표 | 5.1절 원칙 3 |
| 6. 키 `value`의 `twin-name-unknown`은 `value`가 남은 키일 때만 | 5.3절 표의 `value` 행 |
| 7. 비면 `value-type`인 것은 `values`, `field`, `when`뿐이다 | 4.2절 "빈 값" |
| 8. 겹침은 올바른 이름끼리만, 참조의 진단이 먼저다 | 5.3절 겹침의 글머리 |
| 9. 이름이 아닌 `safe.verb`는 `name-invalid` 하나다 | 5.3절 겹침의 글머리 |
| 10. 참거짓이 아닌 `per_channel`은 무엇이든 `not-supported-yet`이다 | 4.2절 뿌리 표 |
| 11. 순서의 열쇠와 종류의 순서 | 5.4절 |
| 12. `key-missing`의 문장에 빠진 키의 이름이 든다 | 5.2절 머리 |
| 13. 모르는 변수 집합과 인자 집합에서의 식 | 4.4절 식의 글머리 |
| 14. 해석기 오류의 갈래 | 4.4절 조건의 글머리 |
| 15. `Registry::new`의 겹침은 맵의 순서에 기대지 않는다 | 7절 |
