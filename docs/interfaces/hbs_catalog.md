# 접점 17, 24, 26: 타입 파일, 쌍둥이 데이터, std 팩, 레지스트리 (`hbs_catalog`)

계약 17, 24, 26의 설명 문서 가운데 `hbs_catalog`의 몫이다. 계약 27 행 b가 엔진 키워드의 정의를 더했다(25절). 코드와 fixture는 `crates/hbs_catalog/`에 있다. 1단계 타입 파일은 얼린 사본 `fixtures/s1/types/supply.type.toml`에, 그 다이제스트는 `fixtures/s1/digests/types.txt`에 있다. 2단계 std 팩(매니페스트와 타입 파일 여섯)은 제품 자리 `packs/std/`에, 그 다이제스트는 `fixtures/s2/digests/std.txt`에 있다(꾸러미 S2-C 계획 W-5, L-8, 17절). 전환 꾸러미 S2-CX 전까지는 2단계 std 팩이 `fixtures/s2/packs/std/`에 옮겨 두어져 있었고 `packs/std/types/supply.type.toml`이 1단계 바이트였다. 쌍둥이 데이터를 돌리는 뜻은 `hbs_sim.md`(계약 44, 그 2단계 몫은 계약 24의 행 e1), 레지스트리 스냅샷과 명령은 계약 26(23절)이고 팩 적재는 `hbs_files.md` 29절이다.

- 크레이트: `hbs_catalog`. 순수 계층의 셋째 층이다. `hbs_text`, `hbs_schema`에 의존하고, 허가된 의존으로 `hbs_script`를 쓴다(타입 파일의 조건을 같은 조건 문법으로 읽는다). 시험에서만 `proptest`를 쓴다.
- 하는 일: 타입 파일 하나를 읽은 트리를 타입 있는 모델 `DeviceType`으로 복호한다. 타입들을 변하지 않는 레지스트리로 묶고, 맨 타입 이름으로 찾는다. 계약 26: 적재기가 준 조각에서 팩을 고르고 단위를 모아 레지스트리를 짓고, 명령 정의의 모양 하나(`CommandDef`)와 검색, 세대가 붙은 스냅샷을 준다.
- 하지 않는 일: 파일을 읽지 않는다(트리는 `hbs_files`가 만든다). 다이제스트를 계산하지 않는다. 이름이나 열거 낱말에서 뜻을 읽지 않는다. 쌍둥이를 돌리지 않는다(`hbs_sim`).
- 상태: 계약 17의 표면은 구현되었다(구현 꾸러미 S1-5, ACC-1.9의 타입 부분). 계약 24와 26의 `hbs_catalog` 몫은 구현 꾸러미 S2-N6이 채웠다: `decode_type`은 타입 파일 전체를 16절의 규칙대로 복호하고, `Registry::build`(23.4절)와 `group_command`(23.6절)는 진짜 본문이다. 이 크레이트에 골격 함수와 부분집합 표지(`not-supported-yet`)가 없다. 적재기의 골격 답이던 `PlaceProblem::NotInThisStage`는 적재기(`hbs_files::load_registry`)의 본문을 채운 S2-N8이 없앴다(23.1절). 이 크레이트에 `NotInThisStage`가 없다.
- 4절과 5절은 1단계 부분집합의 글이다. 그 가운데 `not-supported-yet`을 적은 문장(4.2, 4.3, 4.4, 5.1, 5.2절)은 S2-N6까지의 답이고, 지금의 답은 16절과 24절이다(24절의 1, 2).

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
| 계약 24: 타입 집합(다섯과 `raw`), 타입 모델과 타입 파일 전체, 쌍둥이 데이터, std 팩의 단계적 자리와 그 전환(S2-CX), 하류의 모양 바뀜 | 꾸러미 S2-C 계획 0절(W-1~W-5), 11절(L-8), 2절, 3절, 4절 계약 24, 7.1절 행 d2. 부록 B(`part-data.md`) D-3. 결정 3절(O1), 9절(행 a의 4, 행 c의 1). 계획 OD-39, OD-40, OD-41, OD-43, OD-45, OD-63, OD-64 |
| 안전 상태가 역할마다(릴레이, 디버거), "없음"의 명시, 그룹, 사건, 시작형, 팩 단위, 쌍둥이도 데이터 | 설계 3장 |
| 명령의 정의: 인자의 기본값과 주 인자, 시간 성질과 전형 지연, (역할, 채널)의 보유와 해제, 제공 안 됨 | 설계 5장 |
| 계약 26: 레지스트리 스냅샷과 세대, 팩의 자리와 상태, 팩 고르기와 고정, 단위를 모으는 차례, 명령의 모양 하나, 검색 | 꾸러미 S2-C 계획 4절 계약 26, 3.2절, 3.5절, 7.1절 행 f. 부록 B D-4. 결정 OD-4 (b), OD-46 (a), OD-48 (b), OD-49 (a), OD-50, OD-62 (a). 설계 4장, 5장. ADR 0028 A, B |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 15절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 18절).

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Name`, `TypeId`, `TypeName`, `EffectClass`, `Origin`, `Nanos`, `Unit`, `UnitDecl`, `UnitTable`, `Rating`, `Value`, `ValueType`, `Tree`, `Decoded`는 `hbs_schema`의 것이고 `Condition`은 `hbs_script`의 것이다. 이 크레이트는 다시 내보내지 않는다. 이 절은 계약 17의 표면과, 계약 24가 넓힌 구조체들이다. 계약 24가 더한 타입과 함수는 16.1절에, 계약 26이 더한 것(레지스트리의 넓힘 포함)은 23.1절에 있다.

```rust
// 모델 (계약 24가 넓혔다: 16.1절의 W-3 표)
pub struct DeviceType { pub id: TypeId, pub title: Option<String>, pub help: Option<String>, pub per_channel: bool,
    pub safe: SafeDecl, pub limit_kinds: Vec<Name>, pub groups: Vec<Name>, pub verbs: Vec<Verb>, pub readings: Vec<Reading>,
    pub streams: Vec<Stream>, pub units: Vec<UnitDecl>, pub twin: Option<Twin> }
pub struct SafeState { pub verb: Name, pub confirm: Condition }
pub struct Verb { pub name: Name, pub group: Option<Name>, pub effect: EffectDecl, pub params: Vec<Param>,
    pub outputs: Vec<ReadingField>, pub requires_fresh: Vec<Name>, pub confirmed_by: Option<Name>, pub pair: Option<Name>,
    pub timing: Option<Timing>, pub typical: Option<Nanos>, pub title: Option<String>, pub help: Option<String> }
pub struct Param { pub name: Name, pub value_type: ValueType, pub limit: Option<Name>, pub required: bool,
    pub default: Option<Value>, pub primary: bool, pub range: Option<(Value, Value)>, pub filter: Option<Name>, pub help: Option<String> }
pub enum ReadingClass { Level, Event }                                        // + Copy
pub struct Reading { pub name: Name, pub group: Option<Name>, pub class: ReadingClass, pub origin: Origin,
    pub fields: Vec<ReadingField>, pub default_field: Option<Name>, pub params: Vec<Param>, pub poll_period: Option<Nanos>,
    pub derived: Option<Derived>, pub title: Option<String>, pub help: Option<String> }
pub struct ReadingField { pub name: Name, pub value_type: ValueType, pub unit: Option<Unit>, pub limit: Option<Name>, pub not_known: Vec<Name> }
pub struct Twin { pub state: Vec<TwinVar>, pub inputs: Vec<TwinVar>, pub tables: Vec<TwinTable>, pub groups: Vec<Name>,
    pub streams: Vec<Name>, pub rating: Vec<Rating>, pub verbs: Vec<TwinVerb>, pub readings: Vec<TwinReading>, pub rules: Vec<TwinRule> }
pub struct TwinVar { pub name: Name, pub initial: Value }
pub struct TwinVerb { pub verb: Name, pub set: Vec<(Name, TwinExpr)>, pub put: Vec<TwinPut>, pub emit: Vec<TwinEmit>, pub later: Vec<TwinLater> }
pub struct TwinReading { pub reading: Name, pub when: Vec<Condition>, pub values: Vec<(Name, TwinExpr)>, pub otherwise: Option<Value> }
#[non_exhaustive] pub enum TwinExpr { Param(Name), Var(Name), Literal(Value),
    Lookup { table: Name, key: Box<TwinExpr> }, Masked { value: Box<TwinExpr>, mask: Box<TwinExpr> } }   // 계약 24: 뒤의 둘
impl DeviceType { pub fn verb(&self, name: &Name) -> Option<&Verb>; pub fn reading(&self, name: &Name) -> Option<&Reading>; }

// 복호
pub fn decode_type(tree: &Tree, units: &UnitTable) -> Decoded<DeviceType>;
pub enum CatalogKind { KeyUnknown, KeyMissing, KeyConflict, ValueType, SchemaUnknown,
    DimensionMismatch, OperandNotAllowed, NameInvalid, TypeIdInvalid, ConditionInvalid, EffectUnknown, OriginUnknown,
    UnitMissing, UnitUnknown, MemberDuplicate, MemberUnknown, LimitKindUndeclared, FreshUnknown, TwinNameUnknown,
    // 계약 24 (16.11절)
    FieldUnknown, ParamUnknown, SafeWordUnknown, WordUnknown, ExtractUnknown, UnitForeign, PrimaryConflict,
    RangeInvalid, RangeOrder, PairIncomplete, EffectSideUnknown, TwinIncomplete }   // + Copy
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
- `ReadingClass`에는 공개 철자 함수가 없다. 철자는 이 문서의 표(4.3절)이고 복호기 안에 있다. 인자 타입 낱말과 선언된 타입으로 읽는 값과 범위의 문법은 3단계에 공개되었다(27절, 계약 25 넓힘의 몫): 복호기가 쓰는 함수 그대로다.

## 3. 타입 모델

| 타입 | 뜻 | 불변식(`decode_type`이 낸 값에서) |
|---|---|---|
| `DeviceType` | 타입 파일 하나 | 동작과 읽기의 이름은 두 목록을 합쳐 겹치지 않는다(OD-2. 계약 24: 스트림과 그룹 멤버도 같은 이름공간이다). 인자와 읽기 필드의 `limit`은 모두 `limit_kinds`에 있다. `requires_fresh`의 항목은 모두 읽기의 이름이다. 안전 동작은 동작의 이름이다. 목록은 파일의 순서다. 계약 24의 멤버는 16.1절 |
| `SafeState` | 안전 상태에 닿는 동작과 그것을 확인하는 조건 | `confirm`의 왼쪽은 맨 이름이고, 같은 타입의 값 하나짜리 읽기를 가리킨다. 범위는 조건 글 안의 위치다. 계약 24부터 `SafeDecl::Fixed`와 안전 위치가 이것을 담는다 |
| `Verb` | 동작 하나 | `requires_fresh`: 이 동작을 부르기 전마다 엔진이 읽고 역할의 한계에 대어 보는 읽기(설계 3장, 7장) |
| `Param` | 이름 붙은 인자 하나 | 1단계에서 `required`는 언제나 `true`다. 부분집합에는 기본값이나 맨 앞 인자를 선언하는 키가 없다 |
| `ReadingClass` | 레벨(언제든 물을 수 있는 값)이거나 사건 | 1단계의 복호기는 `Level`만 낸다(4.3절) |
| `Reading` | 읽기 하나 | `origin`은 출처의 상한이다. 값 하나짜리 읽기는 읽기 자신의 이름을 가진 필드 하나를 가진다. 레벨에는 `poll_period`가 있다 |
| `ReadingField` | 읽기의 값 하나 | `unit`은 읽기가 그 값을 알리는 단위이고, 낱말 값에는 없다. `value_type`은 단위가 있으면 그 단위의 차원의 양, 낱말이면 `Enum` |
| `Twin` | 데이터 쌍둥이 | 쌍둥이 항목이 쓰는 이름은 모두 선언된 것이다(5.3절) |
| `TwinVar` | 상태 변수나 입력, 그리고 처음 값 | 입력은 DUT 모델이 몰 수 있는 값이고, 처음 값은 아무 규칙도 몰지 않을 때의 값이다 |
| `TwinVerb` | 동작이 쌍둥이에 하는 일 | `set`의 왼쪽은 상태 변수다. 동작이 불리면 곧바로 모두 적용된다 |
| `TwinReading` | 쌍둥이에서 읽기의 값이 오는 곳 | `values`의 왼쪽은 그 읽기의 필드다. `otherwise`는 `when`이 비어 있지 않을 때만 있고, 그때 읽기는 값 하나짜리다 |
| `TwinExpr` | 쌍둥이의 식 | `Param`은 그 동작의 인자, `Var`은 상태 변수나 입력, `Literal`은 쓴 그대로의 양이나 낱말이다. `#[non_exhaustive]`. 계약 24가 `Lookup`, `Masked`를 더했다(16.6절) |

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

그래서 `set = { output = "on" }`의 `on`은 낱말이고, `value = "voltage"`의 `voltage`는 상태 변수다. 상태 변수의 이름을 잘못 쓴 글은 낱말로 읽힌다. 복호기는 식의 값이 필드나 변수의 타입에 맞는지 보지 않는다(10절. 쌍둥이 세션의 값만 본다, 「P3-C1」).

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
| `type-id-invalid` | `syntax` | `type`이 타입 id가 아니다. `Registry::build`에서는 그 팩의 이름공간 밖의 id도 이 종류다(GEN-R-15, 23.4절의 6) | 그 값 |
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

`not-supported-yet`은 "설계의 꼴이지만 이 단계의 부분집합 밖이다"라는 뜻이었다. 부분집합을 넓힌 계약 24의 구현 꾸러미 S2-N6이 이 종류를 없앴다(16.11절, 24절의 2).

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
- 계약 26: `new`의 레지스트리는 팩, 고정, 문제가 없고, 타입의 멤버 명령을 가진다(23.2절, 23.5절). `build`는 23.4절이다.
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
- 계약 24의 std 팩(매니페스트와 타입 파일 여섯)은 S2-CX까지 `fixtures/s2/packs/std/`에 있었다(계획 W-5, OD-1 (a)). `packs/std/types/supply.type.toml`은 그때까지 1단계의 바이트를 지켰다. 전환 꾸러미 S2-CX가 파일을 같은 바이트로 `packs/std/`에 옮겼고(다이제스트는 그대로다), 1단계 바이트는 얼린 사본 `fixtures/s1/types/supply.type.toml`로 남았다(12.1절, 계획 L-8). 시험은 제품 자리를 `hbs_files::fixtures::product_place()`로 얻고, 경로를 글로 적지 않는다. 17절.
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
- 쌍둥이 식의 값, 리터럴, 조건의 값이 선언된 필드나 인자의 타입에 맞는다. 복호기는 이름과 꼴만 본다. 예외는 쌍둥이 세션이 주는 값(`set`, `emit`, `fields`)과 집계 원시다: 그 타입은 복호기가 본다(「P3-C1」의 「쌍둥이」).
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
| 다른 타입(`relay@1`, `debugger@1`, `console@1`, `can@1`)과 `raw` 끝점 | 계약 24가 계약 17을 넓혔다: 모델은 16절, 파일과 fixture는 17절. 복호는 S2-N6이 채웠다 |
| 능력 그룹과 그 동작·읽기(`protection`, `watchdog`, `remote_sense`, `ramp`, `telemetry`), 사건(`trip`)과 스트림, 정격, 팩이 더하는 단위, 맨 앞 인자를 선언하는 키, 도움말 | 계약 24가 철자를 정했다(16.5절). `not-supported-yet`과 `key-unknown`의 자리는 S2-N6이 타입으로 바꿨다 |
| 벤더 동작의 선언 | 아직 열린 결정이다(계획 OD-44 (c): 계약 34나 35) |
| 명령, 검색, 세대 id, 레지스트리 스냅샷 | 계약 26이 표면을 더했다(23절). `build`와 `group_command`의 본문은 S2-N6이 채웠다 |
| 팩 매니페스트(`pack.toml`)와 팩 찾기, `hbstudio.toml`의 버전 고정, 전체 `TypeId`로 찾기 | 계약 23, 24 |
| `ReadingClass`와 인자 타입 낱말의 공개 철자 함수 | 정해진 것이 없다. 쓰는 쪽이 생기면 계약 변경으로 더한다 |

## 12. fixture

### 12.1 데이터 (주인: 계약 17)

`.gitattributes`의 `* -text` 아래에서 바이트 그대로다.

**타입 파일** `fixtures/s1/types/supply.type.toml`. 1단계에 제품 데이터 `packs/std/types/supply.type.toml`이던 바이트의 얼린 사본이고 기준으로만 쓴다. 전환 꾸러미 S2-CX가 그 자리에 2단계 파일을 옮기면서 1단계 바이트를 이 사본으로 남겼다(꾸러미 S2-C 계획 L-8, 8절).

- 1411바이트, 71줄. UTF-8이고 모두 ASCII다. LF이고 BOM이 없고 끝 줄바꿈이 하나다. 탭, 들여쓰기, 줄 끝 공백, 주석이 없다.
- 내용은 계획 1.2절 그대로다. 줄 순서는 설계 14장의 발췌를 따르고, 그 발췌에 없는 키(`poll_period`, 읽기 `current`·`setpoint`·`output`, 필드 표, `values`, `input`, `[twin.verb.off]`, 쌍둥이 읽기 셋)를 계획이 적은 자리에 넣었다. 머리 표 사이의 빈 줄은 동작 하나, 읽기 하나의 묶음을 가른다.
- `schema` 줄이 없다(형식 1). 그룹, 사건, 정격이 없다.

**다이제스트** `fixtures/s1/digests/types.txt`. 첫 줄 `hbs-digests 1`. 그다음 줄 하나: `sha256:<소문자 16진수 64자>`, U+0020 둘, 저장소 뿌리에서의 경로 `fixtures/s1/types/supply.type.toml`(S2-CX 전까지 `packs/std/types/supply.type.toml`. 경로 칸만 바뀌었고 값은 그대로다). LF이고 끝 줄바꿈이 있다. 꼴은 `tests.txt`와 같다(`hbs_script.md` 12.1절).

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
- fixture가 부르는 것: `hbs_schema::fixtures`의 `TreeBuilder`, `TreeItem`, `name`, `unit`, `type_id`, `volts`, `amps`, `hbs_script::fixtures`의 `condition`, `compare`, `word`, 그리고 `Digest::new`, `UnitTable::product`. 크레이트 안쪽의 것은 `Registry::assemble(types, units) -> Registry`(`pub(crate)`, 기능 `fixtures`일 때만 있다)다. 받은 부분을 확인 없이 그대로 담는다. 계약 26이 같은 꼴의 `Registry::assemble_with`(팩, 고정, 그룹 명령, 문제까지 받는다)를 더했다(23.10절). 두 레지스트리 모두 멤버 명령은 레지스트리가 타입에서 만든다(23.5절). 구현을 고치는 꾸러미는 이 시그니처와 뜻을 지킨다. `Registry`의 비공개 필드는 바꿀 수 있다(더한 것은 `assemble` 안에서 만든다).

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
- 다이제스트는 `Get-FileHash -Algorithm SHA256 packs\std\types\supply.type.toml`로 계산했고 `sha256sum packs/std/types/supply.type.toml`의 값과 같았다(1단계의 자리). 전환 꾸러미 S2-CX는 얼린 사본 `fixtures/s1/types/supply.type.toml`에서 두 도구로 같은 값을 다시 얻었다.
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

## 16. 계약 24: 타입 파일 전체와 넓힌 모델

계약 24(꾸러미 S2-C 계획 4절, 부록 B D-3)의 `hbs_catalog` 몫이다. 타입 집합은 기본 다섯(`supply`, `relay`, `debugger`, `console`, `can`)과 `raw` 끝점이다(O1, S2-C 결정 3절, ADR 0024). 모델과 키의 철자는 이 계약이 정하고 주도 세션이 확인한다(계획 OD-39, OD-40). 쌍둥이를 돌리는 뜻은 `hbs_sim.md`(행 e1)의 것이고, 여기는 쌍둥이 데이터의 모양과 글을 적는다.

### 16.1 넓힌 표면

```rust
// 안전 상태와 효과
pub enum SafeDecl { Fixed(SafeState), ByRole { positions: Vec<SafePosition>, default: Option<Name> }, None }
pub struct SafePosition { pub word: Name, pub reach: Option<SafeState> }      // None: 아무것도 보내지 않는다
pub enum SafeLookup<'a> { Reach(&'a SafeState), Nothing, NoneDeclared, WordUnknown, WordMissing }
pub enum EffectDecl { Always(EffectClass), BySafeSide { toward_safe: EffectClass, otherwise: EffectClass } }   // + Copy
// 멤버
pub enum Timing { Immediate, Blocks { by: Name }, DeviceTimed { by: Option<Name> }, Uninterruptible }
pub struct Derived { pub from: Name, pub extract: Name }
pub struct Stream { pub name: Name, pub group: Option<Name>, pub records: Option<Name>, pub params: Vec<Param>,
    pub title: Option<String>, pub help: Option<String> }
// 쌍둥이
pub struct TwinTable { pub name: Name, pub key: ValueType, pub value: ValueType }
pub struct TwinPut { pub table: Name, pub key: TwinExpr, pub value: TwinExpr }
pub struct TwinEmit { pub reading: Name, pub fields: Vec<(Name, TwinExpr)> }
pub struct TwinLater { pub after: TwinExpr, pub set: Vec<(Name, TwinExpr)>, pub emit: Vec<TwinEmit> }
pub struct TwinRule { pub when: Vec<Condition>, pub set: Vec<(Name, TwinExpr)>, pub emit: Vec<TwinEmit> }
impl DeviceType {
    pub fn stream(&self, name: &Name) -> Option<&Stream>;                                    // 진짜
    pub fn safe_for(&self, safe_word: Option<&Name>) -> SafeLookup<'_>;                       // 진짜. 16.2절
    pub fn effect_of(&self, verb: &Name, safe_word: Option<&Name>) -> Option<EffectClass>;    // 진짜. 16.2절
}
```

- 골격 표: 없다. 새 함수 셋은 진짜 본문이고 `tests/safe_lookup`이 표로 시험한다. `decode_type`은 S2-N6 뒤에 16절의 규칙대로 복호한다(S2-N6 전의 답은 16.12절).
- 등급 철자, 진단 종류의 문장, `Display`는 2절의 규칙 그대로다.

**W-3의 모양 바뀜(이름으로).** 병합된 크레이트가 읽는 공개 타입 가운데 계약 24가 바꾼 것이다. 1단계 복호기와 1단계 fixture(`supply_v1()`, 레지스트리 셋)의 값에서 새 멤버는 모두 "선언 없음"이다(`None`, 빈 목록, `false`).

| 타입 | 바뀐 것 |
|---|---|
| `DeviceType` | `safe: SafeState` → `safe: SafeDecl`. `twin: Twin` → `twin: Option<Twin>`(`None`은 `twin = "none"`뿐). 새 멤버 `title`, `help`, `groups`, `streams`, `units`. FX-D26이 `protections`를 더했다(16.5.1절) |
| `Verb` | `effect: EffectClass` → `effect: EffectDecl`. 새 멤버 `group`, `outputs`, `confirmed_by`, `pair`, `timing`, `typical`, `title`, `help` |
| `Param` | 새 멤버 `default`, `primary`, `range`, `filter`, `help` |
| `Reading` | 새 멤버 `group`, `default_field`, `params`, `derived`, `title`, `help` |
| `ReadingField` | 새 멤버 `not_known` |
| `Twin` | 새 멤버 `tables`, `groups`, `streams`, `rating`, `rules` |
| `TwinVerb` | 새 멤버 `put`, `emit`, `later` |
| `TwinReading` | 새 멤버 `cases`(꾸러미 FX-TWIN, 16.6.1절). 새 구조체 `TwinCase`. `TwinReading`의 구조체 글자는 이 크레이트와 `hbs_sim`(시험)에만 있어 함께 고쳤다 |
| `TwinExpr` | 새 갈래 `Lookup`, `Masked`(`#[non_exhaustive]`라 더하기만 했다) |
| `CatalogKind` | 새 갈래 열둘(16.11절). `#[non_exhaustive]`가 아니다: 이 크레이트 밖에서 빠짐없이 `match`하는 곳은 없다 |

- 빌더(`fixtures::device_type`, `verb`, …)는 1단계의 인자를 그대로 받는다(S2-C 결정 9절 행 c의 1): `device_type`은 `SafeDecl::Fixed(safe)`와 `Some(twin)`을, `verb`는 `EffectDecl::Always(effect)`를 준다. 새 멤버는 "선언 없음"으로 채운다.
- 하류가 바뀐 모양에서 하는 일은 18절이다.

**불변식(`decode_type`이 낸 값에서, S2-N6 뒤).** 3절의 표에 더해:

| 타입 | 뜻 | 불변식 |
|---|---|---|
| `DeviceType::groups` | 타입이 선언한 능력 그룹(`[group.<g>]`), 파일 순서 | 멤버의 `group`은 모두 여기 있다 |
| `verbs`, `readings`, `streams` | 기본 멤버를 그 표의 파일 순서로, 그다음 그룹 멤버를 그룹의 파일 순서로 | 세 목록의 이름은 합쳐 겹치지 않는다. 기본 멤버와 그룹 멤버도 한 이름공간이다(테스트는 `main.set_ovp`로 쓴다, 설계 5장) |
| `units` | 이 파일이 선언한 단위, 파일 순서 | 16.7절 |
| `SafeDecl::ByRole` | 역할이 `safe = "<낱말>"`로 고르는 안전 위치 | 위치 낱말은 겹치지 않는다. `default`는 위치의 낱말이다 |
| `SafePosition::reach` | 그 위치에서 보내는 동작과 확인 조건. `None`은 아무것도 보내지 않는 위치(디버거 `leave`) | `SafeState`의 불변식 |
| `Verb::effect` | 고정 등급이거나 안전 쪽에 따른 등급(16.2절) | `BySafeSide`는 `safe = "none"`인 타입에 없다 |
| `Verb::outputs` | 동작의 응답이 싣는 값(`raw.query`의 `reply`) | 필드의 꼴(16.5절) |
| `Verb::confirmed_by` | 동작이 한 일을 확인하는 레벨 읽기. `None`은 확인되지 않는 동작(설계 5장의 "확인되지 않는 자극") | 레벨 읽기의 이름 |
| `Verb::pair` | 동작이 속한 상태 쌍(16.3절) | 16.3절의 규칙 |
| `Verb::timing`, `typical` | 시간 성질과 전형 지연. `None`은 제공 안 됨이고 "즉시"로 읽지 않는다 | `Blocks`와 `DeviceTimed`의 `by`는 그 동작의 시간 인자다 |
| `Param::required` | 기본값도 필터도 없는 인자 | `required`는 `default`가 없고 `filter`가 없을 때 정확히 참이다 |
| `Param::primary` | 이름 없이 쓸 수 있는 주 인자 | 멤버마다 많아야 하나이고, 같은 값 타입의 다른 인자가 없다(설계 5장) |
| `Param::range` | 양 끝을 포함하는 범위, 인자의 타입으로 읽은 값 | 아래 끝이 위 끝보다 크지 않다 |
| `Param::filter` | 사건 읽기의 인자가 그 필드를 같음으로 좁힌다 | 파생이 아닌 사건 읽기의 인자에만 있다. 그 읽기의 필드다 |
| `Reading::default_field` | 스크립트의 조건이 사건의 필드를 적지 않을 때 읽는 필드(`hbs_engine.md`의 E4. std 팩에서는 `can`과 `debugger`의 사건). 시뮬레이션 모델의 조건은 이것을 쓰지 않는다: 필드를 적지 않은 모델 조건은 읽기와 같은 이름의 필드를 읽는다(`hbs_sim.md` 4.3절, 16절의 43, 꾸러미 S2-C 결정 33절의 3) | 필드가 여럿인 사건에만 있고, 그 사건의 필드다. 필드가 여럿인 레벨은 조건이 필드를 적는다(1단계 그대로) |
| `Reading::params` | 레벨에서는 질의 인자, 파생이 아닌 사건에서는 필터 인자, 파생 사건에서는 추출기의 입력(16.4절: `console.number`의 `pattern`과 `unit`). 추출기의 입력은 필터가 아니다: 파생 사건에는 좁힐 필드가 없다 | `Param`의 불변식. 추출기의 입력에는 `filter`가 없어서 기본값이 없으면 필수다 |
| `Reading::derived` | 엔진이 사건 읽기에서 계산하는 읽기(`console.number`) | `from`은 사건 읽기이고 `extract`는 16.4절의 낱말이다. 이런 읽기에는 필드가 없다(16.5절) |
| `ReadingField::not_known` | "모름"을 뜻하는 열거 낱말(16.8절) | 그 필드의 열거 낱말이다 |
| `Stream` | 시작형 `start <역할>.<스트림> as <이름>`(설계 3장의 `capture`, `log`, `telemetry`, `trace`) | `records`는 사건 읽기다. 스트림이 기록에 남기는 것은 계약 29의 것이다 |
| `Twin::tables` | 한 타입의 열쇠에서 한 타입의 값으로 가는 표. 비어서 시작한다 | 이름은 겹치지 않는다 |
| `Twin::groups`, `streams` | 시뮬레이션으로 연 장비가 알리는 그룹, 쌍둥이가 내는 스트림. 선언한 그대로이고 항목에서 추측하지 않는다 | 타입의 그룹과 스트림이다 |
| `Twin::rating` | 쌍둥이 자신의 정격(어떤 계측기의 것도 아니다, 부록 B OD-D-21) | 종류는 `limit_kinds`에 있다. 종류마다 하나 |
| `TwinVerb::put`, `emit`, `later` | 표에 쓰기, 사건 내기, 지연 뒤의 일 | 16.6절 |
| `TwinRule` | 한 쌍둥이 안의 반응: 조건이 모두 성립하면 그 순간에 | 조건의 맨 이름은 그 쌍둥이의 상태 변수나 입력이다 |

### 16.2 안전 상태와 효과를 고르기 (`safe_for`, `effect_of`)

`safe_for(낱말)`은 DUT 프로필의 역할이 적은 안전 위치 낱말(`Role::safe`, 계약 23)로 그 역할의 안전 상태를 준다.

| `safe` | 역할의 낱말 | 답 |
|---|---|---|
| `Fixed(s)` | 없음 | `Reach(s)` |
| `Fixed(_)` | 있음 | `WordUnknown`(고정 안전 상태의 타입에는 위치가 없다) |
| `None` | 없음 | `NoneDeclared` |
| `None` | 있음 | `WordUnknown` |
| `ByRole` | 낱말 `w`(없으면 `default`) | 위치 `w`의 `reach`가 `Some(s)`면 `Reach(s)`, `None`이면 `Nothing`. 그런 위치가 없으면 `WordUnknown` |
| `ByRole` | 없음, `default`도 없음 | `WordMissing` |

`effect_of(동작, 낱말)`은 그 역할에서 그 동작의 효과 등급이다(부록 B D-3.2).

| 동작의 `effect` | `safe_for(낱말)` | 답 |
|---|---|---|
| 타입에 그 동작이 없다 | | `None` |
| `Always(c)` | 무엇이든 | `Some(c)` |
| `BySafeSide { toward_safe, otherwise }` | `Reach(s)`이고 `s.verb`가 그 동작 | `Some(toward_safe)` |
| 같음 | `Reach(s)`이고 다른 동작, 또는 `Nothing` | `Some(otherwise)` |
| 같음 | `NoneDeclared`, `WordUnknown`, `WordMissing` | `None`: 쪽을 모른다. 짐작하지 않는다 |

- 릴레이(`safe = "open"`인 역할): `close`는 energize, `open`은 de_energize다. `safe = "closed"`인 역할에서는 반대다(설계 3장: "역할의 `safe` 위치 반대쪽이 energize다"). 동작의 이름에서 아무것도 읽지 않는다.
- 낱말이 틀린 역할(`WordUnknown`), 낱말이 필요한데 없는 역할(`WordMissing`)의 지적은 계획의 것이다(계약 25, 부록 B F-3).
- 아무것도 보내지 않는 위치는 안전 계획에 항목을 주지 않는다. 그런 역할의 끝 상태는 계약 29d(OD-64)다.

### 16.3 상태 쌍 (`pair`)

계획 4절 계약 24와 OD-40 (a)의 "상태 쌍"(부록 C H1: 보유를 만드는 동작과 끝내는 동작)을 동작마다 키 `pair = "<쌍>"` 하나로 적는다.

- 쌍 `p`에 속한 동작 가운데 역할의 안전 동작(`safe_for`의 `Reach(s)`의 `s.verb`)이 아닌 것을 부르면 (역할, 채널)에 보유 `p`가 생긴다. 역할의 안전 동작이 그것을 끝낸다. 범위를 나갈 때 엔진이 남은 보유를 안전 동작으로 놓는 것(H2)과 같은 동작이다.
- `supply`: `on`, `off`, 그리고 그룹 `protection`의 `clear_trip`이 쌍 `output`이다. `on`과 `clear_trip`이 잡고(둘 다 출력을 켠다) 안전 동작 `off`가 놓는다. `relay`: `close`, `open`, 그리고 그룹 `pulse`의 `pulse`가 쌍 `contact`이다. `safe = "open"`인 역할에서는 `close`와 `pulse`가 잡고 `open`이 놓는다. `safe = "closed"`인 역할에서는 `open`과 `pulse`가 잡고 `close`가 놓는다. `pulse`는 너비가 지나면 접점을 `open`에 둔다(17.2절의 쌍둥이). 그래서 `safe = "closed"`인 역할에서는 펄스 뒤에 energize 쪽에 남고, 그 보유를 범위 끝의 `close`가 놓는다.
- 규칙(`pair-incomplete`): 쌍에는 동작이 둘 이상 있고, 보내는 동작이 있는 안전 위치마다 그 동작이 쌍에 있다(고정 안전 상태는 그 동작). 아무것도 보내지 않는 위치가 있는 타입이나 `safe = "none"`인 타입에는 쌍이 없다(놓을 동작이 없다). 그래서 `debugger`에는 쌍이 없다.
- 어느 동작이 잡는지는 선언(쌍의 소속)과 선언된 안전 동작에서만 온다. 효과 등급이나 동작의 이름에서 읽지 않는다.
- std 팩에서 장비의 출력을 켠 채로 둘 수 있는 energize 동작은 모두 쌍에 든다. 예외는 하나, `debugger.power_on`(그룹 `target_power`)이다. 아래가 그 예외의 전부다.
  - **되돌리지 않는 것.** 디버거에는 아무것도 보내지 않는 위치 `leave`가 있어 쌍이 없고(위의 규칙), 어느 안전 위치도 `power_off`를 보내지 않는다. 그래서 `power_on`은 보유를 만들지 않고, 켠 대상 전원은 범위 해제(H2)로도 실행 끝 안전화(역할마다 안전 위치의 동작)로도 내려가지 않는다. 테스트가 `power_off`를 불러야 내려간다.
  - **검사(설계 3장의 "역할의 `feeds` 레일로 검사").** `power_on`의 인자 `voltage`는 한계 종류 `voltage`에 묶인다(타입의 `limit_kinds = ["voltage"]`). 디버거 역할의 `feeds` 레일이 그 종류를 레일의 `min`과 `max`에 묶는다(`hbs_bench.md` 3절의 5). `feeds`가 없는 역할에는 묶음이 없다.
  - **검사의 자리와 때.** 정적 검사: 계획의 결합(계약 25)이 묶음이 없는 역할의 `power_on`에 `limit-unbound`를, 레일의 `max`를 넘는 값에 `limit-exceeded`를 낸다(`hbs_plan.md` 4절). 실행: 가드(계약 29d)가 호출마다 같은 판단을 실행 때의 프로필과 연 끝점의 정격(교집합, `hbs_bench.md` 21절)으로 다시 하고, 넘으면 보내지 않는다. 시뮬레이션: `target_power`에는 쌍둥이 항목이 없어서 그 동작을 쓰는 실행은 사전 점검에서 "시뮬레이션할 수 없음"이다(17.2절).
  - **내려가지 않는 것의 자리.** 실장비의 연결과 무장은 3단계 안전 관문까지 꺼져 있다. 실행 끝에 대상 전원을 내리는 규칙(안전 동작이 아닌 동작으로 놓는 보유)은 이 계약에 없다. 3단계 안전 관문 전에 정할 일로 주도 세션에 요청했다(꾸러미 S2-C2 수정 회차의 보고).
  - **3단계의 답**(계약 변경 S3-CS, 26.2절, ADR 0032 G). 쌍에 들지 않는 `energize` 동작은 같은 그룹의 `de_energize` 동작을 놓는 동작으로 선언해야(`released_by`) 팩 자리에서 받아들여진다. 그 규칙은 레지스트리의 것이고 복호기의 것이 아니다. std의 `power_on`에 `released_by = "power_off"`를 다는 것은 std 개정(같은 꾸러미의 행 CS-b)이고, 그 동작으로 범위 끝과 실행 끝에 놓고 안전 계획에 싣는 엔진은 S3-N2다. 위의 세 항목은 2단계 std의 기록이다.

### 16.4 낱말의 표

**인자와 필드의 타입 낱말**(`type`. 4.3절의 열 낱말에 더해. 설계 6.8절)

| 낱말 | `ValueType` |
|---|---|
| `temperature` | `Quantity(Temperature)` |
| `bytes` | `Bytes` |
| `address` | `Address` |
| `path` | `Path` |
| `image` | `Image`(값은 `Value::Path`) |
| `unit` | `Unit`(단위 기호. 값의 모양은 16.6절의 끝) |
| `(a\|b\|…)` | `Enum([a, b, …])`. 낱말은 이름이고 하나 이상, 겹치지 않는다 |
| 팩 차원의 한정 이름(`acme.speed`) | `Quantity(Pack(그 이름))`. `UnitTable::dimension_named`가 아는 이름이어야 한다 |

- 장비 타입 이름(역할 인자)은 그룹의 인자이고 타입 파일의 인자가 아니다(4.3절 그대로).
- 필드 표의 `type`은 같은 표에서 받고, `unit`(양), `values`(열거)와 셋 가운데 정확히 하나다.

**시간 성질**(`timing`): `immediate`, `blocks`, `device_timed`, `uninterruptible`. `timed_by = "<인자>"`는 `blocks`에 필수이고 `device_timed`에 선택이며 나머지에는 없다. `typical = "<시간>"`은 0보다 큰 시간이다. 둘 다 없으면 제공 안 됨이다.

**추출기**(`extract`): 엔진이 아는 닫힌 목록. 2단계에는 `number` 하나다(줄에서 수 하나를 뽑아 `unit` 인자의 단위를 붙인다, 설계 3장). 패턴의 문법은 엔진의 것이다(계약 29d).

- 추출기는 파생 읽기의 인자를 입력으로 읽는다. `number`의 입력은 둘이다: `pattern`(`text`, 줄에서 수를 찾는 패턴)과 `unit`(`unit`, 뽑은 수에 붙이는 단위 기호). `console.number`가 이 둘을 선언한다(17.2절).
- 추출기의 입력은 필터가 아니다. 파생 읽기에는 필드가 없어서(16.5절) 좁힐 것이 없다. 그래서 `filter`를 쓰면 `field-unknown`이다(16.10절). 기본값이 없으면 필수다(16.1절의 `Param::required`).
- 이 계약에는 파생 읽기의 인자를 추출기의 입력과 견주는 규칙이 없다. `decode_type`은 그 인자를 다른 읽기의 인자처럼 16.5절로만 복호한다. 엔진이 이 이름으로 입력을 읽는다(계약 29d).

#### 16.4.1 추출기 `number`의 규칙 (FX-ENG3, FR 판정 96의 판단 3, FR-ALL-07)

뽑는 규칙은 `hbs_catalog::extract` 하나다. 계획(패턴 검사, `hbs_plan.md` 4.4.2절)과 엔진(값 뽑기, `hbs_engine.md` 3.1절)이 같은 함수를 부른다. 위 문단의 "패턴의 문법은 엔진의 것"을 이 절이 대신한다.

```rust
pub mod extract {
    pub const NUMBER: &str = "number";        // 추출기 목록의 낱말
    pub const PATTERN: &str = "pattern";      // 입력: text
    pub const UNIT: &str = "unit";            // 입력: unit
    pub const PLACEHOLDER: &str = "{}";
    pub enum PatternFault { NoPlaceholder, ManyPlaceholders }
    pub struct NumberPattern { /* {} 앞의 글, 뒤의 글 */ }
    impl NumberPattern {
        pub fn parse(text: &str) -> Result<NumberPattern, PatternFault>;
        pub fn extract(&self, text: &str) -> Extracted;
    }
    pub enum Extracted { Number(Decimal), Unread, Other }
    pub struct NumberSource<'t> { pub from: &'t Reading, pub field: &'t ReadingField }
    pub fn number_source<'t>(kind: &'t DeviceType, reading: &Reading) -> Option<NumberSource<'t>>;
    pub fn number_value(number: Decimal, unit: &Unit) -> Value;   // Value::Quantity
}
```

- **패턴.** `{}`를 정확히 한 번 품은 글이다. 없으면 `NoPlaceholder`, 둘 이상이면 `ManyPlaceholders`다. `{}` 앞의 글과 뒤의 글은 쓴 그대로 맞춘다(와일드카드도 정규식도 아니다). 앞뒤 글은 비어도 된다.
- **수.** `[+|-] 숫자들 [. 숫자들]`(ASCII 숫자)이다. 지수, 16진, 자릿수 묶음은 수가 아니다. 점 뒤에 숫자가 없으면 점은 수에 들지 않는다. 정수부 앞의 0은 읽어 버리고(`007`은 7), 점 뒤의 자릿수는 쓴 그대로 둔다(`3.30`은 `3.30`). `Decimal`이 담지 못하는 수(점 뒤 30자리 초과, 가수 범위 밖)는 읽지 못한 수다.
- **뽑기.** 글의 어느 자리에서 앞 글, 수, 뒤 글이 바로 이어 나오면 그 수가 값이다. 가장 왼쪽 자리가 값을 주고, 그 자리의 수는 가장 긴 수다. 앞 글의 자리는 겹친 자리도 본다(`aa{}`는 `aaa5`에서 5). 값은 그 수에 `unit` 입력의 단위를 붙인 양이다(`number_value`, 바꾸지 않는다).
- **값이 없는 글.** 그런 자리가 없으면 값이 없다. 앞 글이 있고 그 뒤에 뒤 글이 있는데 그 사이에서 수를 읽지 못하면 `Unread`(그 읽기에 대한 글이지만 값을 읽지 못함), 아니면 `Other`(그 읽기에 대한 글이 아님)다. 둘 다 파생 읽기의 항목이 아니다. 엔진이 `Unread`를 어떻게 보이는지는 `hbs_engine.md` 3.1절이다. 0이나 다른 값으로 채우지 않는다.
- **선언(`number_source`).** 추출기가 읽을 수 있는 파생 읽기는 이 꼴뿐이다: 그 타입의 사건 읽기이고 `extract`가 `number`이며 필드가 없고 입력이 정확히 `pattern`(`text`)과 `unit`(`unit`)이다. 그리고 `from`이 그 타입의 사건 읽기이고 파생이 아니며, 그 기본 필드(없으면 하나뿐인 필드)가 `text`다. std의 `console.number`(`from = "line"`, 필드 `text`)가 그렇다. 다른 꼴은 `None`이다: 계획은 그 패턴을 보지 않고, 엔진은 그 읽기를 돌리지 않는다(`Unsupported`의 `DerivedReading`). 복호기는 이 규칙을 보지 않는다(위 문단 그대로, 팩 파일의 바이트를 바꾸지 않는다).
- **시험.** `tests/extract`: 패턴의 문법, 손으로 쓴 표(가장 왼쪽 자리, 가장 긴 수, 앞 0, 점 뒤 자릿수, 부호, 겹친 자리, `Unread`와 `Other`), 쓴 수를 그대로 되읽는 속성, `number_source`가 받는 선언과 받지 않는 선언.

### 16.5 타입 파일의 키 전체 (S2-N6 뒤의 `decode_type`)

4.2절의 규칙(필수 키, 모르는 키, TOML의 종류, 인라인 표와 머리 표가 같다)이 그대로다. 아래 표가 표마다 받는 키의 전부다. 1단계의 키는 뜻이 그대로다.

**뿌리**: `schema`, `type`, `per_channel`, `limit_kinds`, `verb`, `reading`(4.2절)에 더해

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `title`, `help` | 문자열 | 아니오 | 없으면 제공 안 됨 |
| `safe` | 표나 문자열 | 예 | 아래 |
| `group` | 표 | 아니오 | 그룹 이름마다 그룹 표. 1단계의 `not-supported-yet`은 S2-N6이 없앴다 |
| `stream` | 표 | 아니오 | 스트림 이름마다 스트림 표 |
| `unit` | 표 | 아니오 | 단위 기호마다 단위 표(16.7절) |
| `twin` | 표나 문자열 | 예 | 쌍둥이 표, 또는 `"none"` |

- `per_channel`: 참거짓만 받는다. 1단계의 "다른 꼴은 `not-supported-yet`"은 `value-type`이 된다(설계에 다른 꼴이 없다).

**안전** `safe`: 셋 가운데 하나.

- 표 `{ verb, confirm }`: `Fixed`. 4.2절의 안전 표 그대로다.
- 문자열 `"none"`: `None`. 다른 글은 `value-type`.
- 표 `{ position, default }`: `ByRole`. `position`은 필수이고 낱말마다 위치 표 하나, 하나 이상이다. `default`는 선택이고 위치의 낱말이다(`safe-word-unknown`). 위치 표의 키는 `verb`, `confirm`이고 둘 다 있거나(그 위치에서 보내는 것) 둘 다 없다(아무것도 보내지 않는다). 하나만 있으면 없는 쪽의 `key-missing`. `verb`, `confirm`이 `position`과 한 표에 있으면 뒤의 것이 `key-conflict`다.

**그룹** `[group.<g>]`: `title`, `help`, 그리고 뿌리와 같은 꼴의 `verb`, `reading`, `stream`. 멤버가 없는 그룹(능력 표지, `relay`의 `readback`)도 받는다. 그룹 안의 멤버는 그 그룹을 `group`으로 갖는다. 그룹이 지키는 것의 선언 `protects`, `armed`는 16.5.1절이다(FX-D26).

**동작** `[verb.<v>]`, `[group.<g>.verb.<v>]`

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `effect` | 문자열이나 표 | 예 | 등급 철자(`Always`), 또는 `{ toward_safe = "<등급>", otherwise = "<등급>" }`(`BySafeSide`, 둘 다 필수) |
| `requires_fresh` | 문자열 배열 | 아니오 | 4.2절 그대로. 레벨 읽기여야 한다 |
| `confirmed_by` | 문자열 | 아니오 | 레벨 읽기의 이름(`member-unknown`) |
| `pair` | 문자열 | 아니오 | 쌍의 이름(16.3절) |
| `released_by` | 문자열 | 아니오 | 놓는 동작(3단계, 26.2절): 이 타입의 동작(`member-unknown`). 그 동작이 놓을 수 있는지와 이 동작이 그 키를 가질 수 있는지는 레지스트리의 규칙이다 |
| `timing`, `timed_by`, `typical` | 문자열 | 아니오 | 16.4절. `timed_by`는 이 동작의 인자다(`param-unknown`) |
| `param` | 표 | 아니오 | 인자 이름마다 인자 표 |
| `output` | 표 | 아니오 | 출력 이름마다 필드 표 |
| `title`, `help` | 문자열 | 아니오 | 없으면 제공 안 됨 |

**인자** `[…param.<p>]`(동작, 읽기, 스트림의 인자)

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `type` | 문자열 | 예 | 타입 낱말(4.3절, 16.4절) |
| `limit` | 문자열 | 아니오 | 4.2절 그대로 |
| `default` | 문자열 | 아니오 | 그 타입으로 읽은 리터럴(16.6절). 있으면 `required`는 거짓이다 |
| `primary` | 참거짓 | 아니오 | `primary-conflict`(16.1절의 규칙) |
| `range` | 문자열 | 아니오 | `"<아래> .. <위>"`, 그 타입의 리터럴 둘(`range-invalid`, `range-order`) |
| `filter` | 문자열 | 아니오 | 사건 읽기의 인자에서만. 그 읽기의 필드(`field-unknown`). 동작이나 레벨에 쓰면 `key-unknown`. 있으면 `required`는 거짓이다 |
| `span` | 정수 | 아니오 | 쓰기 너비(3단계, 26.3절): 1 이상의 바이트 수(`value-type`). 어느 역할에서든 `destructive`일 수 있는 동작의 `address` 인자에서만, 그 밖에는 `key-unknown`. 값은 `Verb::spans`에 든다 |
| `help` | 문자열 | 아니오 | |

**읽기** `[reading.<r>]`, `[group.<g>.reading.<r>]`

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `class` | 문자열 | 예 | `level`, `event` |
| `origin` | 문자열 | 예 | 4.2절 그대로 |
| `poll_period` | 문자열 | 레벨에 예 | 사건에 쓰면 `key-unknown` |
| `unit`, `values`, `type`, `field` | | 넷 가운데 하나 | 값 하나짜리 양, 열거, 그 밖의 타입, 또는 필드 여럿. 파생 읽기에는 넷 다 없다(있으면 `key-conflict`) |
| `not_known` | 문자열 배열 | 아니오 | `values`가 있을 때만. 그 낱말 가운데의 낱말(`word-unknown`) |
| `default_field` | 문자열 | 필드가 여럿인 사건에 예 | 그 읽기의 필드(`field-unknown`). 레벨에 쓰면 `key-unknown` |
| `param` | 표 | 아니오 | 인자 이름마다 인자 표 |
| `from`, `extract` | 문자열 | 함께 | 파생 읽기: `from`은 사건 읽기(`member-unknown`), `extract`는 추출기(`extract-unknown`) |
| `title`, `help` | 문자열 | 아니오 | |

**필드** `[…field.<f>]`, 그리고 출력 `[…output.<o>]`: `unit`, `values`, `type` 가운데 정확히 하나, `limit`(선택), `not_known`(`values`와만).

**스트림** `[stream.<s>]`, `[group.<g>.stream.<s>]`: `records`(선택, 사건 읽기, `member-unknown`), `param`, `title`, `help`. 키가 없는 스트림 표도 받는다.

**쌍둥이** `twin`: `"none"`이면 쌍둥이가 없다. 표이면 4.2절의 `state`, `input`, `verb`, `reading`에 더해

| 키 | TOML | 내용 |
|---|---|---|
| `table` | 표 | 표 이름마다 `{ key = "<타입 낱말>", value = "<타입 낱말>" }` |
| `groups` | 문자열 배열 | 타입의 그룹(`twin-name-unknown`) |
| `streams` | 문자열 배열 | 타입의 스트림(`twin-name-unknown`) |
| `rating` | 표 | 한계 종류마다 `{ min, max }`, `max`는 필수이고 둘 다 그 종류의 양이다(`limit-kind-undeclared`) |
| `rule` | 표 배열 | `[[twin.rule]]` 하나마다 규칙: `when`(필수, 하나 이상), `set`, `emit`(둘 가운데 하나 이상) |

쌍둥이 동작 표 `[twin.verb.<v>]`: `set`(필수, 비어도 된다), `put`(배열, 원소 `{ table, key, value }`), `emit`(표, 16.6절), `later`(배열, 원소 `{ after, set, emit }`, `after`는 필수). 쌍둥이 읽기 표는 4.2절 그대로이고, 그 읽기의 인자를 `{p}`로 쓸 수 있다. 꾸러미 FX-TWIN이 쌍둥이 읽기 표에 `case`(배열, 원소 `{ when, value }`, `when`은 필수)를 더했다(16.6.1절).

#### 16.5.1 그룹이 지키는 것: `protects`, `armed` (FX-D26, FR 판정 99의 판단 D-26)

엔진과 벤치 호스트는 하드웨어 보호와 계측기 워치독을 그룹 이름 글자로 알아보지 않는다(AGENTS 2절의 1, GEN-R-12). 그룹의 뜻은 그룹 표의 선언에서만 온다.

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `protects` | 문자열 | 아니오 | `"hardware"`: 계측기 자체의 보호(OVP, OCP). `"watchdog"`: 계측기 워치독. 다른 글은 `value-type`(읽기의 `class`와 같은 꼴) |
| `armed` | 표 | 아니오 | `protects = "watchdog"`인 그룹에서만 받는다. `{ reading, field, word }`, 셋 다 필수인 이름이다(`key-missing`, `name-invalid`, 그 밖의 키는 `key-unknown`). 워치독은 레벨 읽기 `reading`의 필드 `field`가 낱말 `word`일 때 무장되어 있다. `protects`가 없거나 `"hardware"`인 그룹에서는 `key-unknown`이다(그 표가 받지 않는 키, 26.3절의 `span`과 같은 꼴). `protects`에 진단이 있으면 보지 않는다(5.1절의 원칙 3) |

- **이름 참조**(16.10절의 표에 더한 행): `armed.reading`은 그 타입의 레벨 읽기다(뿌리와 그룹 어디의 읽기든, `member-unknown`). `armed.field`는 그 읽기의 필드다(`field-unknown`). `armed.word`는 그 필드의 `values` 낱말이고 그 필드의 `not_known` 낱말이 아니다(`word-unknown`: 모름을 뜻하는 낱말은 무장을 뜻할 수 없다. 열거가 아닌 필드도 무장을 뜻하는 낱말이 없어 같은 종류다). 진단 종류는 새로 없다. 참조가 가리키는 자리가 쓴 대로 깨졌거나 그 읽기가 복호되지 않았으면 보지 않는다(원칙 3).
- **선언이 없는 그룹은 보통 그룹이다.** 이름이 `protection`이나 `watchdog`이어도 같다. 다른 이름의 그룹도 선언하면 보호 그룹이다.
- `protects = "watchdog"`이고 `armed`가 없는 그룹은 복호된다(값 `armed: None`). 무장 여부를 모르는 것이고, 무장이 그 이유로 거부한다(`hbs_engine.md` 17.15.1절).

**모델**(진짜 본문, 표지 없음):

```rust
pub struct DeviceType { /* 16.1절과 26절의 멤버 */ pub protections: Vec<GroupProtection> }
pub struct GroupProtection { pub group: Name, pub protects: Protects }
pub enum Protects { Hardware, Watchdog { armed: Option<WatchdogArmed> } }
pub struct WatchdogArmed { pub reading: Name, pub field: Name, pub word: Name }
impl DeviceType { pub fn protects(&self, group: &Name) -> Option<&Protects>; }
```

- 파생 trait은 `Clone, Debug, PartialEq, Eq`다. 불변식(`decode_type`이 낸 값에서): `protections`는 선언한 그룹마다 하나, 그룹의 파일 차례이고, 그 그룹은 `groups`에 있다. `armed`는 위의 참조 규칙을 지킨다. `protects(g)`는 선언한 그룹이면 그 선언, 보통 그룹과 타입에 없는 이름이면 `None`이다.
- **모양 바뀜(W-3).** `DeviceType`에 멤버 하나를 더했다. `groups`의 모양(`Vec<Name>`)은 그대로다: 그것을 읽는 하류(계획, 작업공간, 시뮬레이터, 드라이버, 링크)가 많아서 멤버를 따로 두었다. `DeviceType`의 구조체 글자는 이 크레이트(복호기, fixture, 시험)와 `hbs_wire`의 지식 정적 입력 복원에만 있어 함께 고쳤다(`hbs_wire.md`의 「지식 정적 입력의 보호 선언」). 빌더(`fixtures::device_type`)와 손 fixture는 "선언 없음"(빈 목록)으로 채운다.
- **읽는 곳.** 엔진의 무장(무장할 동작, 하드웨어와 워치독의 구별, 무장 상태의 되읽기), 가드의 무장 입구, 세션의 kick 용량(`hbs_engine.md` 17.15.1절), 벤치 호스트의 보호 되읽기 여부와 "소프트웨어 한계뿐" 근거(`hbs_cli.md`의 「벤치 호스트의 보호 선언」), 지식 정적 입력. 그룹 이름 글자로 고르는 곳은 남지 않았다.
- **fixture.** `fixtures::product_supply_v1()`은 제품이 싣는 std의 `supply@1`이다: 동결 supply(`std_supply_v1()`)에 두 그룹의 선언을 더한 손 값(0.6.0, 17.5절)이고, 0.7.0부터 그 쌍둥이가 전류 제한을 적는다(17.6절). `TEXT_PRODUCT_SUPPLY`(`packs/std/types/supply.type.toml`), `digest_product_supply()`(손 계산), `std_registry_declared()`(동결 std 레지스트리에서 supply만 그 값으로 바꾼 것: 엔진의 무장 시험이 쓴다), `std_registry_with_supply(타입)`(같은 자리에 다른 supply 값, 제품 팩 안). `std_supply_v1()`은 동결 0.3.0 파일의 값이라 `protections`가 비었다.
- **시험.** `tests/protects`: 두 선언의 복호와 `protects`의 답(이름 `protection`, `watchdog`인 보통 그룹 포함), `armed` 없는 워치독, 두 키의 꼴(`value-type`, `key-unknown`, `key-missing`, `name-invalid`), 참조(`member-unknown`: 없는 읽기와 사건 읽기, `field-unknown`, `word-unknown`: 없는 낱말, 모름 낱말, 열거가 아닌 필드 둘), 뿌리 읽기의 `armed`, 실린 supply 파일이 두 선언의 다섯 줄을 그 그룹의 첫 표 바로 앞에 두고 진단 없이 `product_supply_v1()`로 복호된다는 것(파일 전체를 동결 파일과 줄마다 견주는 것은 0.7.0부터 `tests/std_limit`이다, 17.6절), 그 다이제스트가 `fixtures/s7/csv/std.digests`의 줄이라는 것. `tests/properties`: 실린 supply 트리를 편집·제거·다른 타입으로 바꾼 트리에서도 성질이 지켜지고, 값의 불변식에 위의 선언 규칙을 더했다.

### 16.6 쌍둥이의 글 (4.4절을 넓힌다)

**리터럴**(`state`, `input`, `otherwise`, `default`, `range`의 끝, 식의 셋째 갈래)

1. TOML 참거짓은 `Value::Bool`, TOML 정수는 `Value::Int`다.
2. 문자열이 이름이면 `Value::Word`다(4.4절 그대로).
3. 문자열이 `.hbt` 값의 꼴이면 그 값이다(설계 6.8절, `hbs_script.md`): `0x…`·`0b…`는 정수, `"…"`는 글, `hex"…"`는 바이트.
4. 아니면 `Quantity::parse`다(4.4절 그대로).
5. 선언된 타입이 있는 자리(`default`, `range`, 표의 값)에서는 그 타입으로 읽는다: 참거짓 인자의 `"true"`는 `Value::Bool(true)`, 정수 인자의 `"0xFF"`는 `Value::Int(255)`다. 타입과 맞지 않으면 `value-type`이다.

**식**(`set`, `value`, `fields`, `put`의 `key`와 `value`, `emit`의 필드, `after`)

1. `<식> & <식>`(빈칸, `&`, 빈칸 하나씩): `Masked`. 두 쪽은 아래의 2~5다. 정수끼리의 비트 곱이다.
2. `<표>[<식>]`: `Lookup`. `<표>`는 `twin.table`의 이름(`twin-name-unknown`)이다. 표에 없는 열쇠는 값을 주지 않는다(0이 아니다): 그 필드가 없는 답이 된다(`hbs_sim.md`).
3. `{p}`: 4.4절 그대로. 쌍둥이 읽기 표에서는 그 읽기의 인자다.
4. 상태 변수나 입력의 이름: `Var`.
5. 그 밖은 리터럴.

**열거 필드의 낱말**(계약 변경 S2-C4, 22절 26행). 읽기의 필드에 놓이는 식(쌍둥이 읽기의 `value`와 `fields`, `emit`의 필드)에서 그 필드가 열거(`values`)를 선언했으면, 그 열거의 낱말인 글은 4보다 먼저 그 낱말(`Literal(Word)`)이다. 필드의 선언된 타입이 정한다: 리터럴 5와 같은 원칙이다. 그래서 std `supply`의 트립 규칙 `emit = { trip = { cause = "ocp" } }`의 `ocp`는 상태 변수 `ocp`가 있어도 낱말 `ocp`다. 열거의 낱말이 아닌 글은 1~5 그대로다(같은 이름의 변수면 `Var`). 열거를 선언하지 않은 필드와 `set`, `put`, `after`, 규칙의 `when`에는 이 규칙이 없다.

**조건**(쌍둥이의 `when`, 규칙의 `when`): 4.4절 그대로이고, 오른쪽에 `$<이름>`을 쓸 수 있다. 쌍둥이의 조건에서 `$<이름>`은 그 쌍둥이의 상태 변수나 입력이다(`twin-name-unknown`). `current > $ocp`가 "전류가 설정한 OCP보다 크다"이다. `.hbt`의 `$` 원천과 다른 자리이고 같은 꼴이다.

**사건**(`emit`): 표이고 키는 그 타입의 사건 읽기다(`twin-name-unknown`). 값이 문자열이면 그 읽기의 기본 필드(필드가 하나면 그 필드)의 식, 표이면 필드 이름마다 식이다. 적지 않은 필드는 싣지 않는다(지어내지 않는다).

**단위 기호의 값**(S2-C 결정 9절 행 a의 4가 이 행에 맡겼다): `ValueType::Unit`인 인자의 값은 그 실행의 단위 표에서 쓴 기호가 가리키는 `Unit`(기호, 차원, 배율) 그 자체다. 기호의 글이 아니고, 표에 없는 기호는 결합의 지적이다(계약 25). 그 값의 갈래 `Value::Unit(Unit)`는 `hbs_schema`(계약 14)에 아직 없다: 이 행의 범위 밖이라 더하지 않았고, 주도 세션에 요청했다. 기록과 전송의 철자는 계약 29b/29c의 것이다.

#### 16.6.1 읽기의 더한 갈래 `case` (FX-TWIN, 판정 99의 GEN-V-12)

GEN-V-12: std 전원 쌍둥이가 전류 제한을 모델하지 않았다. `main.set limit=100mA` 뒤에 모델이 150 mA를 몰면 `main.current`가 0.15 A로 읽혀서, 벤치에서 걸릴 테스트가 시뮬레이션에서 통과했다. 쌍둥이 읽기의 `when`과 `otherwise`는 갈래가 둘뿐이라 "꺼짐 / 제한 안 / 제한에 걸림"의 셋을 적을 수 없었다. 키 `case`가 그 사이에 갈래를 더한다. 선언형이다: 비교(조건)와 값의 대응이고, 식, 함수, 반복이 없다(설계 13장).

```toml
[twin.reading.current]
when = ["output == on", "current <= $limit"]
value = "current"
case = [{ when = ["output == on"], value = "limit" }]
otherwise = "0 A"
[twin.reading.voltage]
when = ["output == on", "current <= $limit"]
value = "voltage"
case = [{ when = ["output == on"] }]
otherwise = "0 V"
```

- **꼴.** `case`는 쌍둥이 읽기 표의 키이고 표의 배열이다(`case = [{ … }]` 또는 `[[twin.reading.<r>.case]]`). 원소는 하나 이상이다(빈 배열은 `value-type`). 원소마다 키 `when`(필수, 조건 하나 이상, 쌍둥이 읽기의 `when`과 같은 꼴과 이름 규칙)과 `value`(선택, 그 읽기의 한 필드에 놓이는 식, 엔트리의 `value`와 같은 꼴: 열거 필드의 낱말 규칙과 `{p}`가 그대로다)다. 그 밖의 키는 `key-unknown`, 표가 아닌 원소는 `value-type`, `when`이 없으면 그 원소 표의 `key-missing`이다.
- **함께 쓰는 키.** `case`는 `value` 꼴(값 하나짜리 읽기)에서만 받는다. `fields`와 함께면 뒤의 키가 `key-conflict`이고 그 `case`는 더 보지 않는다(`when`, `otherwise`와 같다). `case`는 `when`과 `otherwise`를 함께 요구한다: 없는 쪽마다 그 읽기 표의 `key-missing`이다.
- **뜻.** 엔트리의 `when`이 모두 성립하면 `value`다. 아니면 `case`를 쓴 차례로 보아, 조건이 모두 성립하는 첫 원소가 값을 준다: `value`가 있으면 그 식의 값이고, 없으면 **값이 없다**(그 읽기의 답에 필드가 없다. 쌍둥이가 그 값을 모르는 갈래이고, 0이나 `otherwise`로 채우지 않는다. AGENTS 2절의 2와 6). 성립하는 원소가 없으면 `otherwise`다. 차례는 적은 대로의 우선이다(if, else if, else). 세계가 하는 일과 확인은 `hbs_sim.md` 5.6절이다.
- **모델.** `TwinReading::cases: Vec<TwinCase>`(파일 순서), `pub struct TwinCase { pub when: Vec<Condition>, pub value: Option<TwinExpr> }`(파생 trait은 2절 그대로). 불변식: `cases`가 비지 않으면 `when`이 비지 않고(`otherwise`도 있다), 원소마다 `when`이 비지 않는다. `case`가 없는 파일은 이 절 앞과 같은 값(`cases`가 빈 목록)으로 복호된다. 빌더(`fixtures::twin_reading`)와 손 fixture는 빈 목록으로 채운다.
- **판.** 타입 파일의 판(`type`의 major)은 그대로다. `case`는 이 절 앞에 `key-unknown`이어서 그런 파일은 값을 내지 않았고, 지금 파일은 그대로 읽힌다.
- **std 팩.** FX-TWIN은 std `supply`의 타입 파일을 바꾸지 않았다(std 팩 다이제스트와 판을 고정한 표와 시험이 그 꾸러미의 범위 밖이었다). 그 개정이 std 0.7.0이다(꾸러미 FX-STD7, 17.6절): 제품 std의 `supply`가 이 꼴로 전류 제한을 적는다. 회귀 프로젝트 `fixtures/s9/twin`의 팩 타입 `rig.psu@1`도 같은 꼴을 쓰고, 제한에 걸린 것을 보이는 레벨 `mode`가 더 있다(std에는 없다, 17.6절).
- **시험.** `hbs_catalog/tests/twin_cases`: 그 팩 타입 파일이 갈래를 파일 순서로 낸다(값 없는 갈래, 상태 변수, 열거 낱말), 두 갈래의 차례, 꼴의 지적(`fields`와의 충돌, `when`과 `otherwise`의 `key-missing`, 빈 배열, 표가 아닌 원소, 원소의 `when` 없음, 모르는 키, 빈 `when`). `tests/properties`의 키 목록에 `case`가 들고 값의 불변식에 위의 규칙이 들었다.

### 16.7 단위

- 팩 단위는 그 단위를 쓰는 타입 파일에 `[unit.<기호>]`로 선언한다: `dimension = "<차원 낱말이나 팩 차원의 한정 이름>"`, `factor = "<정확한 십진수>"`(차원의 기준 단위에 대한 배율, 0보다 크다). 규칙과 문제의 차례는 `hbs_schema.md` 4.6절(`with_units`)이다. 매니페스트의 `[[unit]]`은 2단계에 받지 않는다(OD-41 (a), `hbs_bench.md` 24절).
- 타입 파일은 제품 단위와 자기 팩의 단위만 쓴다(판단 D-24, 꾸러미 FX-GEN): 한 팩의 어느 타입 파일이 선언한 단위든 그 팩의 모든 타입 파일에서 보인다. 단위 표에 있어도 다른 팩이 선언한 기호면 `unit-foreign`이다(계획 2절의 22). 이 규칙은 팩을 아는 `Registry::build`의 것이다(23.4절의 6). `decode_type`은 받은 표의 모든 단위를 받는다: 레지스트리가 받은 타입 파일을 실행의 표로 다시 복호하는 쪽(시뮬레이터)의 길이다.
- 두 번 이상 선언된 기호(`hbs_schema.md` 4.6절의 `SymbolTaken`)는 그 기호를 쓰는 자리에서만 진단이다: 그 자리의 `unit-unknown`의 글이 "모호하다", "두 번 이상 선언되어 어느 선언도 받지 않았다"와 선언한 팩을 든다(`Registry::ambiguous_unit`). 선언의 뜻이 달라야 생기는 것이 아니다: 차원과 배율이 같은 선언 둘도, 한 팩 안의 두 선언도 `SymbolTaken`이다(D-24의 "같은 선언은 하나"는 이 판에 없다, `hbs_schema.md` 4.6절). 그래서 글은 "서로 다른 뜻으로"라고 하지 않는다(FX-BENCH, FX-DOC1 보고의 어긋남. 시험 `tests/build`의 `a_symbol_declared_twice_with_one_meaning_is_ambiguous_in_true_words`). 제품 표에 있는 기호를 팩이 선언한 것도 `SymbolTaken`이지만, 쓰는 자리는 제품 단위로 읽으므로 모호하지 않다. 그 기호를 쓰지 않는 타입은 빠지지 않는다. 그 기호를 쓰는 타입 파일은 파일 전체가 복호되지 않는다(5.4절: 한 부분을 뺀 채 복호하지 않는다). 그 기호를 쓰지 않는 멤버만 남기는 것은 이 판에 없다(꾸러미 FX-GEN 보고의 요청).
- 선언을 모든 선택된 팩에서 모아 표 하나를 짓고 그 표로 타입 파일을 복호하는 것은 `Registry::build`(계약 26, 행 f)다. `decode_type`이 받는 `units`는 그 표다.
- std 팩의 타입 파일은 단위를 선언하지 않는다.

### 16.8 "모름" 낱말 (`not_known`, OD-39)

- 필드의 `not_known`에 든 낱말은 "모름"을 뜻한다. 그런 값 위의 조건은 참도 거짓도 아니다. 엔진이 조건을 평가하는 모든 자리(판정, 끝 상태 표, 가드, `wait until`, 감시)가 이 규칙을 따른다(`hbs_engine.md`가 이 절을 가리킨다, 계약 29d의 L5).
- DUT 모델의 `when` 조건에서는: 조건이 성립하지 않는 것으로 친다. 다른 갈래를 고르지도 않는다: 그 순간에 그 규칙이 적용되지 않을 뿐이다. 확인을 기다리는 읽기다(계획 OD-33). 이 규칙은 DUT 모델의 조건에만 걸린다: 쌍둥이의 조건(쌍둥이 읽기와 쌍둥이 규칙의 `when`)은 변수를 읽고, 변수는 "모름" 낱말을 선언하지 않는다(꾸러미 S2-C 결정 23절 e1의 3, `hbs_sim.md` 7.3절).
- 선언하지 않은 낱말은 그냥 낱말이다(1단계의 `unknown`, OD-44).

### 16.9 쌍둥이의 완전성 (`twin-incomplete`)

쌍둥이가 있는 타입은 다음 모두에 쌍둥이 항목을 가진다. 없으면 그 타입 파일은 `twin-incomplete`로 거부된다(범위는 `twin` 키).

- 모든 안전 위치(고정이면 그 하나)의 안전 동작: `[twin.verb.<동작>]`.
- 그 확인 조건이 읽는 읽기: `[twin.reading.<읽기>]`.
- 동작이 `requires_fresh`나 `confirmed_by`로 이름 붙인 모든 읽기.

이 계약 행에서는 std 파일 여섯과(행 g의) demo 타입을 fixture 위에서 이 규칙으로 본다(`tests/std_types`). 그 밖의 멤버에 항목이 없는 것은 허용되고, 그런 멤버를 쓰는 시뮬레이션은 사전 점검에서 "시뮬레이션할 수 없음"이다(계약 25).

### 16.10 이름 참조 (5.3절에 더해)

| 쓰인 곳 | 가리켜야 하는 것 | 아니면 |
|---|---|---|
| 위치의 `verb`, `confirm`의 맨 이름 | 동작, 값 하나짜리 레벨 읽기 | `member-unknown` |
| `safe.default` | 위치의 낱말 | `safe-word-unknown` |
| `confirmed_by`, `requires_fresh` | 레벨 읽기 | `member-unknown`, `fresh-unknown` |
| `from`, `records` | 사건 읽기 | `member-unknown` |
| `default_field`, 인자의 `filter` | 그 읽기의 필드 | `field-unknown` |
| `timed_by` | 그 동작의 시간 인자 | `param-unknown` |
| `not_known`의 원소 | 그 필드의 `values` | `word-unknown` |
| `extract` | 16.4절의 추출기 | `extract-unknown` |
| 쌍둥이의 `groups`, `streams` | 타입의 그룹, 스트림 | `twin-name-unknown` |
| `[twin.rating.<k>]`의 `k` | `limit_kinds` | `limit-kind-undeclared` |
| 식의 `<표>[…]`, `put`의 `table` | `twin.table` | `twin-name-unknown` |
| `emit`의 키와 필드 | 그 타입의 사건 읽기와 그 필드 | `twin-name-unknown` |
| 규칙의 `set`, `when`, 조건의 `$<이름>` | 상태 변수(`set`), 상태 변수나 입력 | `twin-name-unknown` |
| `BySafeSide` | `safe`가 `"none"`이 아니다 | `effect-side-unknown` |
| `pair` | 16.3절의 규칙 | `pair-incomplete` |
| `released_by` | 그 타입의 동작(3단계, 26.2절) | `member-unknown` |
| 양을 쓴 단위 기호 | 제품 단위나 이 팩의 단위(`Registry::build`가 볼 때, D-24) | `unit-foreign` |
| 그룹의 `armed`의 `reading`, `field`, `word` | 그 타입의 레벨 읽기, 그 읽기의 필드, 그 필드의 `values` 가운데 `not_known`이 아닌 낱말(16.5.1절, D-26) | `member-unknown`, `field-unknown`, `word-unknown` |

### 16.11 진단 (계약 24의 종류)

5.1절의 원칙과 5.4절의 순서가 그대로다. 새 종류는 `CatalogKind`의 끝에 이 표의 차례로 붙었고, 그 차례가 한 범위의 진단 순서다. 모두 심각도 `error`다.

| 이름 | 층 | 무엇 | 범위 |
|---|---|---|---|
| `field-unknown` | `binding` | `default_field`나 `filter`가 그 읽기의 필드가 아니다 | 그 값 |
| `param-unknown` | `binding` | `timed_by`가 그 동작의 시간 인자가 아니다 | 그 값 |
| `safe-word-unknown` | `binding` | `safe.default`가 위치가 아니다 | 그 값 |
| `word-unknown` | `binding` | `not_known`의 낱말이 `values`에 없다 | 그 원소 |
| `extract-unknown` | `syntax` | 추출기 목록에 없는 낱말 | 그 값 |
| `unit-foreign` | `binding` | 다른 팩이 선언한 단위 기호(D-24. `Registry::build`가 낸다) | 그 값 |
| `primary-conflict` | `binding` | 주 인자 둘, 또는 같은 값 타입의 다른 인자가 있는 주 인자 | 뒤의 `primary` |
| `range-invalid` | `syntax` | `range`가 `"<아래> .. <위>"`가 아니다 | 그 값 |
| `range-order` | `structure` | 아래 끝이 위 끝보다 크다 | 그 값 |
| `pair-incomplete` | `binding` | 16.3절의 규칙을 어긴 쌍 | 그 쌍의 첫 `pair` 값 |
| `effect-side-unknown` | `binding` | `safe = "none"`인 타입의 `BySafeSide` | 그 `effect` 값 |
| `twin-incomplete` | `binding` | 16.9절 | `twin` 키 |

- 1단계의 종류는 넓힌 자리에서도 같은 뜻이다: 새 키의 TOML 종류는 `value-type`, 모르는 키는 `key-unknown`, 함께 쓸 수 없는 키는 `key-conflict`, 겹친 이름은 `member-duplicate`(그룹 멤버와 스트림 포함, 위치 낱말, 쌍둥이 표의 이름).
- `twin = "none"`은 제품 팩만 쓸 수 있다(부록 B D-3.2). 2단계의 제품 팩은 제품 자리(`PackPlace::Product`)에서 찾은 팩이다(23.3절). 어느 팩의 파일인지는 `decode_type`이 모르므로 이 지적은 레지스트리의 문제 `TwinNoneOutsideProduct`다(23.4절의 6).
- `not-supported-yet`은 S2-N6이 이 크레이트에서 없앴다(계획 C-7). 그 자리의 새 답은 24절의 1과 2다.
- 3단계의 안전 관문이 이 표의 끝에 종류 하나를 더했다: `safe-verb-invalid`(26.1절).

### 16.12 1단계 복호기의 답 (S2-N6 전, 지금은 기록)

S2-N6이 아래의 답을 16절의 복호로 바꿨다. `tests/std_stage_one`은 없어졌고 `tests/std_decode`가 대신한다(20절).


- `decode_type`은 1단계의 본문이다. 계약 24의 키는 1단계의 답을 받는다: `group`, `class = "event"`, 참거짓이 아닌 `per_channel`, 4.3절 밖의 인자 타입 낱말은 `not-supported-yet`이고, 나머지 새 키(`title`, `help`, `stream`, `unit`, `confirmed_by`, `pair`, `timing`, `timed_by`, `typical`, `output`, `default`, `primary`, `range`, `filter`, `not_known`, `default_field`, `from`, `extract`, 위치 꼴의 `safe`, `twin = "none"`, 쌍둥이의 `table`, `groups`, `streams`, `rating`, `rule`, `put`, `emit`, `later`)는 그 자리의 1단계 답(`key-unknown`이나 `value-type`)이다. 새 꼴이 1단계의 필수 키를 대신하는 자리는 그 필수 키의 `key-missing`도 받는다(위치 꼴의 `safe`에 `verb`와 `confirm`, `type`으로 적은 레벨에 `unit`·`values`·`field`). 읽지 않은 멤버(그룹 안의 멤버, 사건)를 가리키는 쌍둥이 항목은 `twin-name-unknown`, 1단계에 없는 식(`<표>[…]`, `… & …`)은 `value-type`이다. 그런 파일은 값을 내지 않는다.
- 1단계 부분집합의 파일이 낸 값: `safe`는 `Fixed`, 모든 동작의 `effect`는 `Always`, `twin`은 `Some`, 계약 24의 새 멤버는 모두 "선언 없음"이다. 그래서 1단계의 모든 시험과 기준이 그대로 참이다.
- std 팩의 2단계 파일 여섯은 S2-N6 전에는 복호되지 않았다. 그 값은 fixture(19절)가 손으로 적는다. 파일마다 이유가 달랐다(그때의 `tests/std_stage_one`이 지적의 종류와 범위를 차례대로 고정했다):

| 파일 | 1단계 복호기가 값을 내지 않는 이유 |
|---|---|
| `supply` | 그룹(`not-supported-yet`). `confirmed_by`, `pair`, `not_known`, 쌍둥이의 `groups`, `rating`, `rule`(`key-unknown`). 그룹 동작의 쌍둥이 항목 여섯(`twin-name-unknown`) |
| `relay` | 위치 꼴의 `safe`(`key-missing` 둘, `key-unknown`). 안전 쪽에 따른 효과(`value-type`). `confirmed_by`, `pair`, `not_known`, 쌍둥이의 `groups`, `later`(`key-unknown`). 그룹(`not-supported-yet`). 쌍둥이 항목 `pulse`(`twin-name-unknown`) |
| `debugger` | 위치 꼴의 `safe`. `confirmed_by`, `timing`, `timed_by`, `not_known`(`key-unknown`). 인자 타입 `(halt\|run)`과 `address`, 사건 `halted`, 그룹(`not-supported-yet`). `type`과 인자로 적은 레벨 다섯(`key-missing`과 `key-unknown`). 쌍둥이의 `groups`, `table`, `emit`(`key-unknown`). 쌍둥이 항목 `load`, `image`, `var`(`twin-name-unknown`). 표를 찾는 식 다섯(`value-type`) |
| `console` | 인자 타입 `bytes`, 사건 `line`과 `number`, 그룹(`not-supported-yet`). `confirmed_by`, `stream`, 쌍둥이의 `streams`(`key-unknown`) |
| `can` | 인자 타입 `bytes`, 사건 `frame`, 그룹(`not-supported-yet`). `confirmed_by`, `stream`, 쌍둥이의 `streams`(`key-unknown`) |
| `raw` | `safe = "none"`과 `twin = "none"`(`value-type`). 인자 타입 `bytes`(`not-supported-yet`). 출력 `output`(`key-unknown`). 그룹은 없다 |

## 17. std 팩 (계약 24, 제품 자리)

### 17.1 자리와 매니페스트

- `packs/std/pack.toml`과 `types/` 아래의 타입 파일 여섯이다. 전환 꾸러미 S2-CX 전까지는 같은 바이트가 옮겨 둔 자리 `fixtures/s2/packs/std/`에 있었다(꾸러미 S2-C 계획 W-5, L-8, 8절). 매니페스트의 꼴은 `hbs_bench.md` 24절이다: `id = "std"`, `version = "0.3.0"`(계약 변경 S3-CS가 0.2.0에서 올렸다, 17.4절), `host_api = "^1"`, `license = "LicenseRef-hbstudio"`, `files`(자신과 타입 파일 여섯, 그 차례), `[[type]]` 여섯(`file`, 같은 차례). 드라이버, 명령, 단위는 없다. std 팩은 맨 이름을 선언한다(id 규칙의 예외).
- 라이선스 `LicenseRef-hbstudio`는 이 계약이 정한 자리표다. 제품의 라이선스는 소유자가 정한다(꾸러미 S2-C2 보고의 요청. ADR 0032 S: 답이 오기 전에는 자리표시 그대로다). 2단계의 버전 `0.2.0`도 자리표였고, 3단계 개정의 판은 `0.3.0`이다(ADR 0032 S). 뒤에 바뀜: 소유자가 답했고(2026-11-29) 제품 std의 `license`는 0.7.1부터 `MIT OR Apache-2.0`이다(17.7절, [ADR 0048](../adr/0048-license-mit-or-apache-2.0.md)). 이 절과 19절의 값은 동결 입력 0.3.0(`fixtures/s4/frozen-product/packs/std/`)의 것이고, 그 사본의 `license`는 자리표시 그대로다.
- 2단계에는 이 팩이 제품 자리에서 검증되지 않은 상태(`ProductUnverified`, OD-46 (a))로 쓰였다. 3단계에는 `hbs_files`의 제품 팩 기대 표(id, 판, 팩 다이제스트)가 확인하고, 같으면 `Product`다(계약 변경 S3-CS, `hbs_files.md` 33절, 23.3절). 상태의 이름은 계약 26의 것이다.

### 17.2 여섯 파일의 내용

부록 B D-3.3의 표에서 썼다. 파일은 주석이 없고, 줄은 뿌리 키, 안전, 기본 동작, 기본 읽기, 기본 스트림, 그룹, 쌍둥이의 차례다. 시험이 파일의 표 구조를 fixture와 견준다(19절).

| 타입 | 기본 멤버 | 그룹 | 안전 | 쌍둥이 |
|---|---|---|---|---|
| `supply@1`(채널별) | 1단계의 `set`, `on`, `off`와 읽기 넷. 더한 것: `set`은 `setpoint`로, `on`·`off`는 `output`으로 확인한다. `on`과 `off`는 쌍 `output`. `output`의 `not_known = ["unknown"]` | `protection`: `set_ovp(voltage)`·`set_ocp(current)` setpoint, 한계 대상. `clear_trip` energize, `requires_fresh = ["setpoint"]`(3단계, 17.4절), `output`으로 확인, 쌍 `output`(16.3절). 사건 `trip{cause}`(`ovp ocp unknown`, `not_known = ["unknown"]`). `watchdog`: `arm(period)` setpoint, `kick` stimulate. `remote_sense`: `sense(mode)`, `mode`는 `(local\|remote)`, setpoint. `ramp`: `ramp(voltage, time)` setpoint, `device_timed`, `timed_by = "time"`. `telemetry`: 스트림 `telemetry` | 고정: `off`, `output == off` | 1단계의 항목에 더해 상태 `ovp`(30 V), `ocp`(5 A), `sense`(`local`), `watchdog`(`disarmed`), `period`(0 s). 그룹 `protection`, `watchdog`, `remote_sense`. 정격 `voltage` 30 V, `current` 5 A. `set_ovp`, `set_ocp`, `clear_trip`(`output = on`), `arm`, `kick`, `sense`의 항목. 규칙 하나: `output == on`이고 `current > $ocp`면 `output = tripped`, 사건 `trip{cause = ocp}`. `ramp`와 `telemetry`에는 항목이 없다 |
| `relay@1`(채널별) | `close`, `open`: `effect = { toward_safe = de_energize, otherwise = energize }`, `state`로 확인, 쌍 `contact`. 레벨 `state`(`closed open unknown`, `not_known = ["unknown"]`), 출처의 상한 `setpoint_readback` | `readback`(멤버 없음). `pulse`: `pulse(width)` energize, 쌍 `contact`(16.3절), `device_timed`, `timed_by = "width"`. `metering`: 레벨 `current`(A, measured) | 역할이 고른다: 위치 `open`(`open`, `state == open`), `closed`(`close`, `state == closed`). 기본 위치 없음 | 상태 `state`(`open`). 그룹 `readback`, `pulse`. `close`, `open`, 그리고 `pulse`: `state = closed`, `{width}` 뒤에 `state = open`. `metering`에는 항목이 없다 |
| `debugger@1` | 한계 종류 `voltage`(`target_power`의 검사, 16.3절). `connect`, `reset(mode)`(`(halt\|run)`), `go`: stimulate, `state`로 확인. `disconnect`, `halt`: `{ toward_safe = de_energize, otherwise = stimulate }`(3단계, 17.4절: 안전 위치로 고른 역할에서 `de_energize`), `state`로 확인. `step` stimulate. `wait_halt(timeout)` stimulate, `blocks`, `timed_by = "timeout"`. `write8`, `write16`, `write32`, `write64`(`addr` address, `value` int. `addr`의 쓰기 너비 `span` 1, 2, 4, 8바이트, 3단계, 17.4절), `write_reg(name, value)`: destructive. `break_set(addr)`, `break_clear(addr)`: stimulate. 레벨 `state`(`running halted disconnected unknown`, `not_known`), `read8..64(addr, mask)`(값 int, `mask`의 기본값은 그 폭의 모든 비트), `reg(name, mask)`. 사건 `halted{reason, pc}`(`reason`은 `request breakpoint step fault unknown`, 기본 필드 `reason`; `pc`는 address) | `flash`: `load(image, verify)` destructive, `uninterruptible`, `verify`의 기본값 `true`; 레벨 `image`(`none loaded unknown`, 출처 `commanded`). `symbols`: 레벨 `var(name)`(int). `script`: `run(text)` unguarded. `trace`: 스트림 `trace`. `target_power`: `power_on(voltage)` energize, `voltage`는 한계 `voltage`(역할의 `feeds` 레일이 묶는다), 쌍 없음, 놓는 동작 `power_off`(`released_by`, 3단계, 17.4절); `power_off` de_energize. 안전 위치가 `power_off`를 보내지 않는다(16.3절) | 역할이 고른다: `leave`(기본, 아무것도 보내지 않는다), `halt`(`halt`, `state == halted`), `disconnect`(`disconnect`, `state == disconnected`) | 상태 `state`(`disconnected`), `image`(`none`), `reset_mode`(`none`). 표 `memory`(address → int), `symbol`(text → int). 그룹 `flash`, `symbols`. `connect`·`halt`는 `state = halted`(`halt`는 사건 `halted{reason = request}`도 낸다), `disconnect`는 `disconnected`, `go`는 `running`, `load`는 `image = loaded`. `reset`은 `reset_mode = {mode}`이고, 규칙 둘이 그 순간에 그 모드를 상태로 옮긴다: `reset_mode == halt`면 `state = halted`, `reset_mode == run`이면 `state = running`, 둘 다 `reset_mode = none`(사건은 내지 않는다, 22절 25행). 읽기 `state`, `image`, `read8..64` = `memory[{addr}] & {mask}`, `var` = `symbol[{name}]`. 표는 DUT 모델이 채운다(행 e1). `step`, `wait_halt`, 쓰기, 레지스터, 중단점, `script`, `trace`, `target_power`에는 항목이 없다 |
| `console@1` | `send(text)`, `send_line(text)`, `send_bytes(data)`: stimulate, 확인 없음. 안전 동작 `close` de_energize, `state`로 확인. 레벨 `state`(`open closed`, 출처 `setpoint_readback`). 사건 `line{text}`. 파생 사건 `number(pattern, unit)`: `from = "line"`, `extract = "number"`. 스트림 `capture`(`records = "line"`) | `control_lines`: `set_dtr(level)`, `set_rts(level)`(bool), `send_break`: stimulate | 고정: `close`, `state == closed` | 상태 `state`(`open`). 스트림 `capture`. 보내기 셋은 아무것도 바꾸지 않는다(`set = {}`). `close`는 `state = closed`. `line` 사건은 DUT 모델의 `emit`이 낸다(행 e1) |
| `can@1` | `send(id, data)` stimulate. 안전 동작 `bus_off` de_energize, `state`로 확인. 레벨 `state`(`on off`). 사건 `frame{id, data, dlc}`(int, bytes, int), 기본 필드 `data`, 필터 인자 `id`(`filter = "id"`). 스트림 `log`(`records = "frame"`) | `fd`(멤버 없음). `error_frames`: 사건 `error_frame{kind}`(text) | 고정: `bus_off`, `state == off` | 상태 `state`(`on`). 스트림 `log`. `send`는 아무것도 바꾸지 않는다. `bus_off`는 `state = off`. `frame`은 DUT 모델의 `emit`이 낸다 |
| `raw@1`(끝점) | `send(data)`, `query(data)`: unguarded. `query`의 출력 `reply`(bytes). 읽기 없음 | 없음 | `safe = "none"` | `twin = "none"` |

- `console`과 `can`의 안전 동작과 `state` 읽기는 OD-63 (a)다. 효과 등급은 설계 3장의 표가 안전 쪽으로만 움직이는 동작에 준 등급(`supply.off`의 `de_energize`)이다.
- 쌍둥이 항목이 없는 멤버는 시뮬레이션에서 `Unsupported`이고, 그런 멤버를 쓰는 실행은 사전 점검에서 "시뮬레이션할 수 없음"이다(계약 25, 부록 B OD-D-29).
- 파일의 값은 지어낸 것이고 어떤 계측기의 것도 아니다. 주소, 시리얼, 포트가 없다.

### 17.3 바이트와 다이제스트

모두 ASCII, LF, BOM 없음, 끝 줄바꿈 하나, 탭과 줄 끝 공백과 주석이 없다. 타입 파일은 들여쓰기도 없다(매니페스트의 `files` 배열만 들여쓴다). 바이트와 줄은 `wc -lc`로 셌다. 다이제스트는 Git Bash의 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 계산했고 같았다.

| 파일 | 바이트 | 줄 | sha256 |
|---|---|---|---|
| `pack.toml` | 530 | 31 | `71b2e2e915c2a3f94692e15c7da0fb5688e50fdd3c9876af87e8d0a49af09e01` |
| `types/supply.type.toml` | 3247 | 144 | `7bab472fe7684813d5b2d46039ce1b77cc6c780e1f5214ad511666eb5528cc37` |
| `types/relay.type.toml` | 1125 | 55 | `eed369b81a8d1b210115a3fb7a1178d867195c8fa9fb177c58d3a37314c8d8be` |
| `types/debugger.type.toml` | 4953 | 248 | `18129ff230e233531de59cc8fb45dcdbbafc013988f218e0008c3185556f4c83` |
| `types/console.type.toml` | 1326 | 72 | `8c4788717b07bcda3b3705a581f2376938a3a637f119635016414e19e64c1931` |
| `types/can.type.toml` | 958 | 55 | `b018203fc994b3510f395db05c1da7060b2c09219e6c3d50e834be0741d95345` |
| `types/raw.type.toml` | 250 | 16 | `7f114c55eb7f3ee2795ff49bff651bdcf4b6f9cd8d08aac7af5c7dd4dfd0d37d` |

- `fixtures/s2/digests/std.txt`: 첫 줄 `hbs-digests 1`, 그다음 이 표의 차례로 일곱 줄 `sha256:<16진수>  packs/std/<경로>`. 꼴은 `tests.txt`, `example.txt`와 같다. S2-CX 전까지 경로 칸은 `fixtures/s2/packs/std/<경로>`였다. S2-CX는 경로 칸과 그것을 견주는 시험 셋(`hbs_catalog`의 `tests/std_files`, `hbs_files`의 `tests/std_pack_files`, `tests/registry_digests`)의 경로만 바꿨고 값은 그대로다(꾸러미 S2-C 결정 24절의 3).
- `supply.type.toml`은 1단계 파일의 모든 줄을 그 차례로 지킨다. 예외는 쌍둥이의 `state` 한 줄이다: 인라인 표는 TOML에서 뒤에 늘릴 수 없어서, 1단계의 줄 끝에 새 변수를 이어 쓴 줄이 되었다(부록 B D-3.3의 "앞부분으로 읽힌다"를 이 한 줄이 어긴다).
- 팩 다이제스트와 레지스트리 내용 다이제스트의 손 계산 표본은 계약 26의 `digests/registry.txt`(행 f)다.
- 표의 값은 17.4절의 개정 뒤의 바이트다(계약 변경 S3-CS가 `pack.toml`, `supply.type.toml`, `debugger.type.toml`의 줄을 제자리에서 고쳤다).

### 17.4 3단계 개정 0.3.0 (계약 변경 S3-CS 행 CS-b)

3단계 안전 관문(설계 12장, 16장 3.6절)이 std에 거는 규칙(26절)과 항목을 std가 지나도록 고친 판이다. 근거: ADR 0032 F, G, S, N 계획 OD-10, OD-11, OD-33 (a), OD-37 (a), 부록 1 0.2절의 F-4~F-6, 관문 I1, I3, I9, I11.

| 파일 | 바뀐 줄 | 관문, 규칙 |
|---|---|---|
| `pack.toml` | `version = "0.3.0"`(2단계 `0.2.0`). `license`는 자리표시 `LicenseRef-hbstudio` 그대로 | ADR 0032 S, OD-37 (a) |
| `types/supply.type.toml` | `[group.protection.verb.clear_trip]`에 `requires_fresh = ["setpoint"]`(`effect` 다음 줄, `on`과 같은 꼴) | I11: 트립을 지우기 전에도 설정값을 읽어 역할의 한계에 댄다 |
| `types/debugger.type.toml` | `[verb.disconnect]`, `[verb.halt]`의 `effect = { toward_safe = "de_energize", otherwise = "stimulate" }`(릴레이의 꼴) | I3, 26.1절의 규칙. 설계 3장의 표 |
| 같은 파일 | `[verb.write8.param.addr]`~`[verb.write64.param.addr]`에 `span = 1`, `2`, `4`, `8`(`type` 다음 줄) | I9, 26.3절. 값은 바이트의 수다 |
| 같은 파일 | `[group.target_power.verb.power_on]`에 `released_by = "power_off"`(`effect` 다음 줄) | I1, 26.2절 |

- `relay`, `console`, `can`, `raw`의 바이트는 그대로다(17.3절의 표, `std.txt`의 그 줄).
- **`clear_trip`의 쌍둥이**(부록 1 1.7절 CS-b의 1). 16.9절의 완전성은 `requires_fresh`가 이름 붙인 읽기에 쌍둥이 항목을 요구한다. `setpoint`의 항목 `[twin.reading.setpoint]`은 `on`의 `requires_fresh` 때문에 이미 있다. 그래서 쌍둥이 쪽에 더할 것이 없다: `[twin.verb.clear_trip]`(`output = on`)도 그대로다. 그 읽기로 실행 때 무엇을 하는지(무효화 사건 뒤의 다시 읽기)는 엔진의 몫이다(S3-N2).
- 여섯 타입은 진단 없이 복호되고 `hbs_catalog::fixtures`의 `std_supply_v1()`, `std_debugger_v1()`(손으로 지은 값, 이 개정을 실었다)과 같다(`tests/std_decode`, `hbs_files`의 `tests/data_files`). 안전 동작의 규칙과 놓는 동작의 규칙에 걸리지 않는다(`tests/std_types`, 레지스트리 시험).
- 바이트와 줄 수는 `wc -lc`, 다이제스트는 Git Bash의 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 셌고 같았다. 팩 다이제스트 `c3af9032…dbe3c`(`registry.txt`의 `pack std 0.3.0`)와 그것을 담은 1·2단계 기준은 같은 꾸러미의 행 CS-c가 제자리에서 다시 냈다(`fixtures/README.md` 2단계 절의 덧붙임 7).

### 17.5 제품 개정 0.6.0: 보호 그룹의 선언 (FX-D26, FR 판정 99의 판단 D-26)

이 개정 때 제품이 싣는 std(`packs/std/`)는 0.6.0이었다(0.4.0은 `can@1`의 그룹 `extended`, 0.5.0은 CSV 대응표). 그 뒤의 판은 0.7.0(17.6절)과 지금의 0.7.1(17.7절)이다. 17.1~17.4절의 표와 19절의 fixture는 동결 입력 0.3.0(`fixtures/s4/frozen-product/packs/std/`)의 것이고 그대로다.

| 파일 | 바뀐 줄 |
|---|---|
| `pack.toml` | `version = "0.6.0"`(0.5.0) |
| `types/supply.type.toml` | `[group.protection.verb.set_ovp]` 바로 앞에 `[group.protection]`, `protects = "hardware"`. `[group.watchdog.verb.arm]` 바로 앞에 `[group.watchdog]`, `protects = "watchdog"`, `armed = { reading = "watchdog_state", field = "state", word = "armed" }` |

- 0.6.0에서 다섯 줄 밖의 줄과 다른 파일의 바이트는 그대로였다. 그래서 무장이 쓰고 되읽는 동작, 읽기, 필드, 출처는 이름으로 고르던 때와 같다(`hbs_engine.md` 17.15.1절의 5). 0.7.0은 쌍둥이의 줄만 더 바꿨다(17.6절). 두 선언의 자리는 시험 `protects::the_shipped_supply_declares_its_two_protecting_groups`가, 실린 파일 전체를 동결 파일과 줄마다 견주는 것은 `std_limit::the_shipped_supply_is_the_frozen_file_with_its_declarations_and_its_current_limit`가 본다(FX-STD7 앞에는 `protects`의 한 시험이 "다섯 줄만 더했다"를 보았다).
- 손 계산(Git Bash `sha256sum`과 `Get-FileHash -Algorithm SHA256`이 같았다. 팩 다이제스트는 `hbs_files.md` 20절의 `file` 줄을 정렬해 해시했고, 같은 방법으로 0.5.0의 `1fd7237f…ddfbc`를 먼저 재현했다): `types/supply.type.toml` 4236바이트 177줄 `f22c9f8f1f5844062b4eabda6d46a987aece7c3cb489bb907b07903190152b08`, `pack.toml` 550바이트 32줄 `75fd5e2ae13128f24de4b185a5aa04e7a4458e7c6200db55ca0d36969b819315`, 팩 다이제스트 `25be8f8819a9fdb28a6353e2c2caf60123dfba9d762d951f2ce087594145e8b9`. 그때의 기대 표(`hbs_files.md` 33절)와 파일별 줄(`fixtures/s7/csv/std.digests`)은 0.7.0이 바꿨다.
- 동결 0.3.0의 `protection`, `watchdog`은 선언이 없어 이 판의 복호기와 엔진에서 보통 그룹이다. 동결 입력은 지금 제품의 확인을 받지 않으므로(`ProductUnverified`) 실장비 무장에 쓰이지 않는다. 그것을 읽는 1~3단계 기준의 바이트는 그대로다.

### 17.6 제품 개정 0.7.0: 전원 쌍둥이의 전류 제한 (FX-STD7, 판정 99의 GEN-V-12)

GEN-V-12의 남은 몫이다. 0.6.0의 `supply` 쌍둥이는 전류 제한을 모델하지 않았다: `main.set limit=100mA` 뒤에 모델이 150 mA를 몰면 `main.current`가 0.15 A로 읽혀서, 벤치에서 걸릴 테스트가 시뮬레이션에서 통과했다. 꾸러미 FX-TWIN이 읽기의 갈래 `case`(16.6.1절)를 더했고, 이 개정이 그 꼴로 std `supply`의 쌍둥이에 전류 제한을 적는다(FX-TWIN 보고의 제안 글 그대로, 판정 「FX-TWIN의 요청에 대한 판정」의 1).

| 파일 | 바뀐 줄 |
|---|---|
| `pack.toml` | `version = "0.7.0"`(0.6.0) |
| `types/supply.type.toml` | `[twin.reading.voltage]`와 `[twin.reading.current]`의 `when = ["output == on"]`이 `when = ["output == on", "current <= $limit"]`. 각 `value` 줄 바로 뒤에 `case = [{ when = ["output == on"] }]`(전압), `case = [{ when = ["output == on"], value = "limit" }]`(전류). `[[twin.rule]]`의 `when = ["output == on", "current > $ocp"]`가 `when = ["output == on", "current > $ocp", "limit > $ocp"]` |

- **뜻.** 출력이 켜진 동안 모델이 모는 전류(입력 `current`)가 설정한 제한(상태 `limit`) 이하면 전류는 그 전류이고 전압은 설정값이다. 제한을 넘으면 전류는 제한이다(필드의 단위로, `100 mA`는 `0.1 A`). 전압은 **값이 없다**: 제한에 걸린 전원의 단자 전압은 부하가 정하고 쌍둥이는 그것을 모른다. 0이나 설정값으로 채우지 않는다(AGENTS 2절의 2와 6). 출력이 꺼졌거나 트립했으면 `otherwise`(`0 V`, `0 A`) 그대로다.
- **트립.** 과전류 보호는 실제로 흐르는 전류, 곧 모는 전류와 제한 가운데 작은 쪽이 OCP를 넘을 때 선다. 작은 쪽이 OCP보다 큰 것은 둘 다 OCP보다 큰 것과 같으므로 조건 둘(`current > $ocp`, `limit > $ocp`)로 적는다. 제한이 OCP 이하인 전원은 부하가 얼마든 트립하지 않는다. 트립의 효과(`output = tripped`, 사건 `trip{cause = ocp}`)는 그대로다.
- **바꾸지 않은 것.** 타입의 다른 선언(동작, 읽기, 그룹, 안전, 정격, 상태와 입력, 다른 쌍둥이 항목)과 다른 파일의 바이트는 그대로다. 제한에 걸린 것을 보이는 새 읽기(`rig.psu@1`의 `mode` 같은 것)는 더하지 않았다: 타입의 읽기를 더하면 드라이버가 그 읽기를 내야 하고 실장비 확인이 없다(판정). 제한에 걸린 것은 전류가 제한으로 읽히는 것과 전압의 결과 모름으로 보인다. 타입의 판(`supply@1`)은 그대로다: 0.6.0과 같은 멤버이고, 쌍둥이의 줄은 이미 받는 꼴이다.
- **값 없는 전압의 하류.** 모델의 조건이 그 전압을 읽으면 성립하지 않는다(`hbs_sim.md` 5.6절, 7.3절). 그래서 `main.voltage >= 9 V`를 조건으로 제한보다 많이 모는 보드의 규칙은 몰기 시작한 그 시각에 다시 쉬고(그 `draw`가 빠진다) 지연을 다시 기다린다: 고르기를 마친 어느 시각에도 보드는 몰지 않으므로 전류는 `0 A`, 전압은 설정값으로 읽힌다. 지연이 0인 그런 규칙은 한 시각에서 껐다 켜기를 되풀이하므로 그 시각을 고를 수 없다(`Unsettled`, `hbs_sim.md` 6.2절의 3): 오류로 드러나고 값을 지어내지 않는다. 제한을 넘는 부하를 시험하는 모델은 `fixtures/s9/twin`의 `std_load.sim.toml`처럼 출력만을 조건으로 몬다. 명령줄 호스트는 필드 없는 답을 결과 모름(`not_understood`, 받은 원문)으로 적고 그 판정 줄은 오류다(`hbs_sim.md` 5.6절).
- **기록.** 1~3단계와 S4 뒤의 손 기준 기록은 동결 입력 0.3.0을 읽으므로 바이트가 그대로다. 제품 std로 도는 실행은 기록 머리의 std 판과 팩 다이제스트가 바뀐다(손 기준에 적힌 곳은 없다). 제한에 걸리지 않는 실행의 줄은 0.6.0과 같다.
- **손 계산.** 바이트와 줄은 `wc -lc`, 다이제스트는 Git Bash `sha256sum`과, 따로 지은 바이트를 `Get-FileHash -Algorithm SHA256`으로 셌고 같았다. 같은 두 방법으로 0.6.0의 팩 다이제스트 `25be8f88…5e8b9`와 레지스트리 내용 다이제스트 `f70005a3…2a26c`를 먼저 재현했다. 해시한 글은 꾸러미 worktree의 `target\` 아래에 두었다.

| 값 | 해시한 것 | sha256 |
|---|---|---|
| `types/supply.type.toml` | 파일(4385바이트, 179줄) | `6cd9b849d8b34877902b516c74f2687b621d0622a2d48587c25efb5ebd2ebc14` |
| `pack.toml` | 파일(550바이트, 32줄) | `22f5390b197bbca943c7f4fca6a257e65237f56e32505ace620c8e24d08d9b5e` |
| 팩 `std 0.7.0` | `hbs_files.md` 20절: 나열된 파일 여덟의 `file` 줄을 정렬한 글 | `0fce93037d0403fa2f7841f364c8eced2e959ab29f053cff26233bd87af5f8e7` |
| 레지스트리 내용 | `hbs_files.md` 29.2절: `pack demo 0.2.0 sha256:af8f0d56…14f9d`, `pack std 0.7.0 sha256:0fce9303…5f8e7`, `pin demo.fan 1` | `d3c1344d83854a29f81da93d5bbe64982b2e1154bdea9a23f0e6e23248c98c31` |

- 다른 여섯 파일(`csv-map.toml`, `relay`, `debugger`, `console`, `can`, `raw`)의 다이제스트는 0.6.0 그대로다. 기대 표는 `hbs_files.md` 33절, 파일별 줄은 `fixtures/s7/csv/std.digests`다(그 `pack.toml`과 팩의 줄은 0.7.1이 바꿨다, 17.7절).
- **fixture.** `fixtures::product_supply_v1()`의 쌍둥이가 이 개정의 손 값이다(동결 쌍둥이에서 두 읽기 항목과 규칙을 손으로 다시 적었다). `digest_product_supply()`는 위 표의 값이다. `std_registry_declared()`가 그 supply를 쓰므로 엔진의 무장 시험이 같은 쌍둥이를 본다.
- **시험.** `hbs_catalog/tests/std_limit`: 실린 파일이 동결 파일에 0.6.0의 다섯 줄과 0.7.0의 다섯 줄만 그 자리에 더하고 바꾼 것이고, 진단 없이 `product_supply_v1()`로 복호되며, 두 읽기의 `when`과 갈래, 규칙의 조건이 위와 같고, 그 밖의 타입과 쌍둥이는 동결의 것과 같다(새 읽기 없음). `tests/protects`가 다이제스트를 `std.digests`와 견준다. `hbs_sim/tests/shipped_supply`(주입한 가상 시계): 그 타입의 세계가 제한 안에서 부하를, 제한 위에서 제한과 필드 없는 전압을 읽고, 실제 전류가 OCP를 넘을 때만 트립한다(제한 100 mA와 OCP 50 mA는 트립, 제한 40 mA와 같은 OCP는 트립하지 않고 `0.04 A`). 같은 경우를 동결 supply는 부하로 읽고 트립한다. 전압을 조건으로 제한보다 많이 모는 보드는 지연 10 ms면 고른 뒤에 몰지 않고(`0 A`, `12 V`, 다음 바뀜 20 ms), 지연이 0이면 `on`이 `Unsettled { at: 0 }`이다. `hbs_cli/tests/fx_std7`: 실제 `hbs.exe run --simulated`로 `fixtures/s9/twin`의 프로필 `std_load`(std `supply` 역할 `main`, 150 mA를 모는 보드)와 `tests/std_limit.hbt`를 돌려, 1 A 제한은 통과하고 100 mA 제한에서 전류의 읽기 줄이 `0.1 A`이고 부하를 기대한 테스트가 실패하며, 그 제한의 전압은 결과 모름이고 오류다(종료 2). 기록 머리의 std는 0.7.0, 위의 팩 다이제스트, `product`다(0.7.1부터 그 판과 17.7절의 팩 다이제스트다). `hbs_files/tests/product_check`가 표와 `std.digests`를 견주고 0.6.0의 판과 지문을 이 판의 제품이 아니라고 본다.

### 17.7 제품 개정 0.7.1: 매니페스트의 라이선스 (꾸러미 LIC, ADR 0048)

소유자의 답(2026-11-29)으로 저장소의 라이선스가 `MIT OR Apache-2.0`이 되었다([ADR 0048](../adr/0048-license-mit-or-apache-2.0.md)). 제품 std의 매니페스트가 자리표시(17.1절) 대신 그 SPDX 식을 적는다. 팩의 라이선스는 팩 대화상자가 사람에게 보이는 값이다(설계 4장).

| 파일 | 바뀐 줄 |
|---|---|
| `pack.toml` | `version = "0.7.1"`(0.7.0), `license = "MIT OR Apache-2.0"`(`LicenseRef-hbstudio`) |

- **판.** 팩 semver(설계 4장)의 패치 자리를 올렸다. 바뀐 것은 매니페스트의 두 줄이고, 타입 파일 여섯과 `csv-map.toml`의 바이트는 0.7.0 그대로다. 그래서 복호한 타입, 레지스트리의 선언, 쌍둥이(17.6절)가 0.7.0과 같다. 이 저장소의 판 요구로 `^0.7`은 0.7.1에도 맞는다(`hbs_bench.md`의 `VersionReq::matches`). 앞의 개정(0.4.0~0.7.0)은 타입이나 쌍둥이를 바꿔 부(minor) 자리를 올렸다. 제품 팩 확인은 판과 팩 다이제스트를 바이트로 견주므로(`hbs_files.md` 33절) 0.7.0을 싣는 설치는 이 판에서 `ProductUnverified`다.
- **손 계산.** 바이트와 줄은 `wc -lc`, 다이제스트는 Git Bash `sha256sum`(해시한 글은 `printf`로 꾸러미 worktree의 `target\` 아래 파일에 썼다)과, PowerShell이 따로 지은 바이트를 `Get-FileHash -InputStream`과 .NET `SHA256`으로 셌고 같았다. 같은 두 방법으로 0.7.0의 팩 다이제스트 `0fce9303…5f8e7`, 레지스트리 내용 다이제스트 셋(`d3c1344d…98c31`, `353b7fff…cf6a3`, `9fc0b878…c3814`), 실행 입력 다이제스트 `176f7bf3…9d3d9`를 먼저 재현했다. 제품 실행 파일과 시험 대상 코드는 부르지 않았다.

| 값 | 해시한 것 | sha256 |
|---|---|---|
| `pack.toml` | 파일(548바이트, 32줄) | `d7204c95cce8f458bf8ff559426578e15a229e3717ca0d7f92c7c86ac419b56b` |
| 팩 `std 0.7.1` | `hbs_files.md` 20절: 나열된 파일 여덟의 `file` 줄을 정렬한 글 | `4d08d5426d064f5d497cb3749b68f7192f614f799fcc9224b451243c317939e9` |
| 레지스트리 내용(데모) | `hbs_files.md` 29.2절: `pack demo 0.2.0 sha256:af8f0d56…14f9d`, `pack std 0.7.1 sha256:4d08d542…939e9`, `pin demo.fan 1` | `48a34e57f5c18dd25587ab8afc59caca03ca5a55f564094af93eab53a972939e` |
| 레지스트리 내용(std만) | `pack std 0.7.1 sha256:4d08d542…939e9`: 프로젝트 파일 없이 제품 자리의 std만 고른 레지스트리 | `712832143bfb964001e48ee403d32acbe766bc9b339bc533adbad33a55333877` |
| 레지스트리 내용(`s8/multi_profile`) | `pack lab 0.1.0 sha256:124e1826…87b26`, `pack std 0.7.1 sha256:4d08d542…939e9`, 그 `hbstudio.toml`의 `[type]` 고정 일곱(`pin can 1` … `pin supply 1`), 정렬 | `a47ebd05b91be7a3ebe405a2213fbb23ec82326cac887fd90e16251cac0c59ce` |
| 실행 입력(`s9/operator`의 `answered`) | `hbs_files.md` 29.3절: `test`(`answered.hbt`), `dut`, `sim`(1단계 `board_a`의 두 파일), `registry`(위의 std만) | `7cb54275297a2fb9447f1f8b5cdb4a269409efdd89b43ab50ea0061ceb5673b8` |

- **기준.** `fixtures/s7/csv/std.digests`의 `pack.toml`과 팩의 줄, 손 기준 기록 셋의 머리(`fixtures/README.md`의 `s7/csv` 절): `s9/operator/answered.run.jsonl`과 `s10/control/agent-started.run.jsonl`은 `registry`, `input_digest`, std 팩 항목(판, 팩 다이제스트)이, `s9/measurements/group_fail.run.jsonl`은 `registry`와 std 팩 항목이 바뀌었다(그 `input_digest`는 가짜 `sha256:000…` 그대로다). 기록 판(`record`)은 오르지 않았다(내용만 바뀌었다). 동결 입력 0.3.0과 그것을 인용하는 1~3단계 기준, `std_pack_entry()` 같은 19절의 fixture는 그대로다. 템플릿 팩의 `license = "MIT"`도 그대로다(ADR 0048).
- **시험.** `hbs_files/tests/product_check`: 표가 0.7.1과 위의 팩 다이제스트이고 `std.digests`와 같으며, 0.7.0과 그 팩 다이제스트, 0.6.0과 그것은 이 판의 제품이 아니고, 적재기가 저장소의 std 매니페스트에서 판 0.7.1과 `license` `MIT OR Apache-2.0`을 읽는다. 실제 `hbs.exe`: `hbs_cli/tests/fx_std7`(기록 머리의 std가 0.7.1, 위의 팩 다이제스트, `product`), `tests/fx_ask2`(그 `started_by` 시험이 실제 기록의 머리를 가린 뒤 `agent-started`, `answered`의 머리와 바이트로 견준다), `tests/bench_run/interactive.rs`·`interactive/safety.rs`(위의 데모 레지스트리 값으로 실행 입력을 짓는다), `interactive/callback_faults.rs`(판 0.7.1). 앱: `hbs_workspace/tests/trust`(std가 `Product`이고 레지스트리 내용 다이제스트가 위의 데모 값), `hbs_view_results/tests/results/started_by.rs`(결과 보기의 팩 줄 `std 0.7.1`).

## 18. 하류에 둔 적응 (계약 24의 W-3)

바뀐 모양을 1단계 소비자가 만나는 자리다. 1단계 입력의 답은 하나도 바뀌지 않는다. 1단계에 지을 수 없던 입력(새 갈래)은 그 크레이트가 아직 구현하지 않은 꼴로 거부되고, 무시하고 나머지를 쓰는 일은 없다(계획 W-2). 구현은 그 크레이트의 물결 꾸러미가 한다.

| 크레이트 | 새 모양 | 지금의 답 | 채우는 꾸러미 |
|---|---|---|---|
| `hbs_plan`(`roles.rs`) | `SafeDecl::ByRole`, `SafeDecl::None`, 안전 동작의 `BySafeSide` | `uses` 줄의 타입 토큰에 층 `binding`의 `not-supported-yet` 하나. 역할은 묶이지 않는다(`tests/safe_forms`) | S2-N9a(`safe_for`, `effect_of`) |
| `hbs_engine`(`fit.rs`, `guard.rs`) | 같은 셋, 그리고 계획이 부르는 동작의 `BySafeSide` | `Engine::new`가 `ContextMismatch { role }`(그 역할이 맞지 않는다). 가드는 그런 동작을 만나지 않는다(`Refusal::Undeclared`, `tests/fitting`) | S2-N14(계약 29d) |
| `hbs_sim`(`setup.rs`, `error.rs`) | `twin: None`, 쌍둥이의 새 꼴(표, 그룹, 스트림, 정격, 규칙, `put`, `emit`, `later`) | 행 e1의 판: `World::new`가 `SimError::NoTwin(역할)`, 단계 골격 `SimError::NotInThisStage`. 새 꼴을 빼고 돌리지 않았다. S2-N10 뒤: 새 꼴로 세계를 짓고 `hbs_sim.md` 4.6절의 확인을 한다. `twin: None`은 그대로 `NoTwin(역할)`이고 골격 갈래는 없다(`tests/twin_forms`, `hbs_sim.md` 14.1절). `hbs_simhost`는 `NoTwin`의 글을 준다 | 행 e1(표면), S2-N10(본문) |
| `hbs_cli` | 없음(시험 모듈의 리터럴에 새 멤버를 "선언 없음"으로 채웠다) | | |

- `hbs_plan`과 `hbs_engine` 행의 "지금의 답"은 계약 24가 병합될 때의 것이다. 채우는 꾸러미가 새 모양의 답으로 바꿨다: S2-N9a는 세 모양을 묶고(`hbs_plan/tests/safe_forms`), S2-N14는 역할이 고르는 안전 상태와 안전 쪽에 따른 효과를 역할의 위치로 맞춘다(`hbs_engine/tests/fitting`).
- `SimError`의 두 갈래는 행 e1이 `hbs_sim.md` 8절의 표와 2.1절, 4.6절에 더했다.
- 1단계 소비자가 계약 24의 다른 새 멤버(읽기의 인자, 기본값이 있는 인자, 그룹 멤버, 사건)를 만나도 이 행은 거부를 더하지 않았다. S2-N6이 그런 값을 복호하기 시작하면 S2-N9a, S2-N10, S2-N14 전까지 소비자가 그것을 모른다(꾸러미 S2-C2 보고의 요청).

## 19. fixture와 시험 (계약 24)

### 19.1 데이터 (주인: 계약 24)

17절의 파일 일곱과 `fixtures/s2/digests/std.txt`. 트리 fixture는 쓰지 않는다(부록 B OD-D-16 (a)): S2-N6이 필요한 트리를 시험에서 `TreeBuilder`로 선언하고, S2-N8이 `decode_type(parse_toml(바이트))`를 fixture와 견준다.

### 19.2 코드 (`hbs_catalog::fixtures`, 계약 24)

손으로 만든 값이다. 복호기와 해석기를 부르지 않는다. 1단계 fixture(12.2절)는 뜻이 그대로이고 새 멤버만 "선언 없음"이다(계획 4절 계약 24).

| 이름 | 돌려주는 것 |
|---|---|
| `TEXT_STD_MANIFEST`, `TEXT_STD_SUPPLY`, `TEXT_STD_RELAY`, `TEXT_STD_DEBUGGER`, `TEXT_STD_CONSOLE`, `TEXT_STD_CAN`, `TEXT_STD_RAW`, `TEXT_DIGESTS_STD` | 파일의 글(`include_str!`) |
| `digest_std_manifest()`, `digest_std_supply()`, `digest_std_relay()`, `digest_std_debugger()`, `digest_std_console()`, `digest_std_can()`, `digest_std_raw()` | 그 파일의 `Digest`. `std.txt`의 값이다 |
| `std_supply_v1()`, `std_relay_v1()`, `std_debugger_v1()`, `std_console_v1()`, `std_can_v1()`, `std_raw_v1()` | 그 파일을 S2-N6 뒤의 `decode_type`이 `UnitTable::product()`로 낼 타입. 17.2절의 내용이다. 조건은 `hbs_script::fixtures::condition`으로 지었고(`current > $ocp`는 `reference`), 범위는 조건 글 안의 위치다. 레벨의 `poll_period`는 모두 100 ms다 |

- 2단계 std 레지스트리 fixture는 이 행에 없다. 행 f(계약 26)가 `std_registry()`, `std_snapshot()`으로 더했다(23.10절). `registry_std()`는 1단계 그대로 `supply_v1()` 하나다.
- 데모 팩의 타입 `demo_fan_v1()`과 그 파일의 글, 다이제스트는 계약 30(행 g)의 fixture이고 [`demo-pack.md`](demo-pack.md) 7절에 있다. 그 값을 지을 때 이 절의 도움 함수(동작, 읽기, 쌍둥이 항목을 짓는 것)를 같이 쓴다.

### 19.3 계약 행의 시험

- `tests/std_files`: 일곱 파일의 바이트 성질과 바이트 수와 줄 수. 매니페스트의 목록. `supply` 파일이 1단계 줄을 지킨다(17.3절의 한 줄 예외). 타입 파일마다 표의 구조(멤버, 그룹, 인자, 필드, 출력, 위치, 쌍둥이 항목, 표, 정격, 규칙의 수)와 낱말로 적힌 키(효과, 등급, 출처, 타입 낱말, 한계, 기본값, 필터, 확인, 쌍, 시간 성질)가 fixture의 값과 같다. 쌍둥이는 값까지 견준다: 상태와 입력의 처음 값, `set`·`put`·`emit`·`later`의 식, 읽기의 `value`·`fields`·`when`·`otherwise`, 정격의 `min`·`max`, 규칙의 조건과 효과. 리터럴과 식은 fixture의 값을 16.6절의 글로 옮겨 글자 그대로 견주고, 조건은 파일의 글을 조건 문법(`hbs_script::parse_condition`)으로 읽어 fixture의 조건과 견준다. `std.txt`가 fixture의 다이제스트를 그 차례로 든다.
- `tests/std_stage_one`(S2-N6 전): 16.12절의 답이었다. S2-N6이 `tests/std_decode`로 바꿨다(20절).
- `tests/std_types`: 타입 집합(O1), 16.1절의 불변식, 16.9절의 완전성, 16.3절의 쌍 규칙과 쌍 밖의 energize 동작(`debugger.power_on` 하나), 16.10절의 참조를 fixture 위에서 본다.
- `tests/safe_lookup`: 16.2절의 두 표와 `stream`. `tests/s2_surface`: 새 타입의 파생 trait과 새 함수의 시그니처. `tests/kind`: 종류의 철자와 층(S2-N6 뒤 31개, `not-supported-yet`이 빠졌다). `tests/builders`: 빌더가 새 멤버를 "선언 없음"으로 채운다.
- 파일 바이트의 SHA-256은 `hbs_files`의 시험이다(`tests/std_pack_files`: `std.txt`의 값, `parse_toml`이 읽는다, `product_place()` 아래 `std`에 같은 바이트가 있다).
- 18절의 적응: `hbs_plan/tests/safe_forms`, `hbs_engine/tests/fitting`의 새 시험 하나, `hbs_sim/tests/twin_forms`.
- 계약 변경 S2-C4: `tests/std_types`의 `the_debugger_twin_turns_each_reset_mode_into_its_state`(17.2절의 `reset` 항목과 모드마다의 쌍둥이 규칙 하나, 사건 없음, `reset_mode`를 읽는 읽기 없음). 파일과 fixture가 같다는 것(쌍둥이의 값 포함)은 `tests/std_files`와 `tests/std_decode`가 그대로 본다. `tests/schema`의 `a_twin_reading_reads_a_word_of_its_enumeration_before_a_variable`(16.6절의 열거 필드의 낱말: 쌍둥이 읽기의 `value`와 `fields`). 이 회차가 `value`에서 그 규칙이 빠져 있던 것을 고쳤다(읽기 이름 대신 키 `value`로 필드를 찾았다).
- 꾸러미 S2-AN(2단계 ACC 확인의 G1): `tests/twin_complete`가 16.9절의 거부를 갈래마다 본다. 손으로 쓴 타입 파일 둘(고정 안전 상태 하나, 프로필이 고르는 위치 셋과 그룹 동작이 있는 것)이 갈래마다 자기 멤버를 지닌다: 안전 동작(고정, 위치마다), 확인 조건이 읽는 읽기(고정, 위치마다), `requires_fresh`의 읽기(둘째 이름, 그룹 동작의 것 포함), `confirmed_by`의 읽기(그룹 동작의 것 포함). 사례는 그 쌍둥이 항목 하나만 지운 파일이고, 진단은 정확히 하나(`twin-incomplete`, `error`, `binding`, 범위는 `twin` 키)이며 타입이 없다. 지우지 않은 두 파일은 진단이 없다. 사례 목록은 손 상수이고, 16.9절의 갈래를 적은 손 상수와 두 파일의 복호한 타입에서 센 항목 목록이 그것을 16.9절에 묶는다: 갈래나 항목이 빠진 목록은 실패한다.
- 행 g(계약 30): `tests/std_types`의 규칙 검사(16.1, 16.3, 16.9, 16.10절)가 std 타입 여섯과 함께 데모 타입 `demo_fan_v1()`에도 돈다. `tests/std_files`의 표 구조 검사는 함수 하나(`check_type_file`)가 되어 데모 팩의 타입 파일에도 쓰이고, 그때 `title`, `help`, `[unit.<기호>]`도 파일과 견준다(std 파일에는 없다). 데모 팩의 나머지 시험은 `tests/demo_pack`이다([`demo-pack.md`](demo-pack.md) 8절).

## 20. 구현 꾸러미가 닫을 것 (S2-N6)

S2-N6이 닫았다. 시험의 자리: 여섯 std 파일과 데모 타입 파일의 복호와 복호한 `relay`, `debugger`의 16.2절 답은 `tests/std_decode`(트리는 `tests/support`의 `tree_of`가 파일의 글에서 줄마다 선언한다), 16.5절의 표와 16.10절, 16.11절의 행과 16.6절의 리터럴과 식은 `tests/schema`, 1단계 사례의 새 답은 `tests/diagnostics`, `tests/principles`, `tests/decode`, 넓힌 속성은 `tests/properties`다. 이 꾸러미가 고친 1단계 시험과 그 근거는 꾸러미 S2-N6의 보고에 있다.

- 여섯 std 파일이 fixture로 복호된다: `decode_type(<그 파일의 트리>, &UnitTable::product()).value == Some(std_<타입>_v1())`, 진단 없음. 1단계 파일은 계속 `supply_v1()`로 복호된다. 이 시험이 `tests/std_stage_one`(16.12절의 1단계 답)을 대신한다.
- 16.5절의 표마다, 16.10절과 16.11절의 행마다 사례 하나 이상(종류, 층, 범위, 순서). `twin-incomplete`, `pair-incomplete`, `unit-foreign`을 포함한다. 4.4절과 16.6절의 리터럴과 식.
- `safe_for`, `effect_of`의 표는 이미 시험이 있다(19.3절). S2-N6은 복호한 `relay`와 `debugger`에서 같은 답을 본다.
- 1단계의 `not-supported-yet` 사례(`tests/diagnostics`, `tests/principles`의 그룹, 사건, `per_channel`, 인자 타입 낱말, 조건)를 그 꼴의 새 답으로 옮기고, `CatalogKind::NotSupportedYet`을 없앤다(계획 C-7). 새 답은 24절의 2다.
- 5.1절의 원칙과 9절의 보장(panic 없음, 같은 입력의 같은 답)을 넓힌 키에도. `tests/properties`의 속성을 std 파일 여섯의 트리에도.
- 데모 타입(계약 30, 행 g)과 두 팩의 단위 문제(계약 26, 행 f의 fixture)는 그 행의 몫이다.

## 21. 보장, 가정하면 안 되는 것, 이 단계에 없는 것 (계약 24)

**보장.** std 타입과 팩 타입은 한 복호기와 한 해석기를 지난다. 제품에만 있는 멤버는 `twin = "none"`뿐이다(I14). 타입은 선언한 대로만 알려진다: 안전 쪽에 따른 효과, 안전 위치, "모름" 낱말, 상태 쌍, 확인 읽기, 시간 성질, 도움말은 데이터이고, 없는 선택 키는 제공 안 됨이다. 쌍둥이는 파일이 말한 것만 답한다. 9절의 보장이 넓힌 모델에도 그대로다.

**호출자가 가정하면 안 되는 것.** std 타입의 모든 멤버에 쌍둥이 항목이 있다(17.2절이 없는 것을 적는다). 쌍둥이가 콘솔이나 버스로 보낸 것에 반응한다. 쌍둥이가 전류 제한, 워치독 만료, 잡음, 고장을 모형으로 갖는다. 시뮬레이션의 정격이 어떤 실제 계측기의 것이다. 타입이 적은 그룹이 장비에 있다(연 장비가 말한다). `effect_of`가 언제나 등급을 준다(쪽을 모르면 `None`). `pair`가 없는 동작은 아무것도 잡지 않는다고 확인되었다(선언하지 않았을 뿐이다). 안전화가 역할의 장비를 모두 내린다: 쌍 밖의 energize 동작 `debugger.power_on`이 켠 대상 전원은 범위 해제로도 실행 끝 안전화로도 내려가지 않는다(16.3절). 안전 동작이 장비가 재는 동작의 남은 시간을 끊는다(쌍둥이에서 `pulse`의 뒤 블록은 다른 동작이 버리지 않는다, `hbs_sim.md` 5.5절). 파생 읽기에 필드가 있다. 파생 읽기의 인자가 필터다(추출기의 입력이다, 16.4절). 파생 읽기가 그 추출기의 입력을 모두 선언했다(복호가 보지 않는다). `halted`가 `pc`를 싣는다(쌍둥이는 `reason`만 싣는다).

**이 단계에 없는 것.** 쌍둥이와 시뮬레이터 호스트의 고장 주입: 3단계 안전 관문. 실행 끝에 대상 전원(`debugger.power_on`)을 내리는 규칙: 3단계 안전 관문 전(16.3절, 주도 세션에 요청). 장비가 시간을 재는 기다림 동작의 시뮬레이션(`wait_halt`): OD-D-27 (a), 항목 없음. 벤더 동작의 선언: OD-44. 매니페스트의 `[[unit]]`: OD-41. 레지스트리 스냅샷, 팩 선택과 고정: 계약 26(23절). 팩 다이제스트: `hbs_files.md` 20절.

## 22. 계획의 글자보다 더 정한 것 (계약 24)

주도 세션의 확인을 기다린다(OD-39, OD-40은 저자가 철자를 정하고 주도 세션이 확인한다).

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | 타입 집합은 다섯과 `raw`다 | O1의 기본(결정 3절) |
| 2 | 상태 쌍은 동작마다 `pair = "<쌍>"` 하나이고, 쌍 안에서 역할의 안전 동작이 놓고 나머지가 잡는다(16.3절) | 계획 4절: `holds`/`releases`, 철자와 "`releases`를 안전 동작에서 읽어도 되는지"는 OD-40. `relay`는 어느 동작이 잡는지가 역할의 위치에 달려서 고정된 `holds`/`releases`로 적을 수 없다. H2가 이미 보유를 안전 동작으로 놓는다 |
| 3 | 전형 지연은 `Verb::typical`이고 `timing`과 따로 제공 안 됨일 수 있다 | 부록 B D-3.1: `Timing` 옆의 `Option<Nanos>`. 계획 4절은 `Timing::typical`이라고 적었다 |
| 4 | `safe_for`, `effect_of`, `stream`은 진짜 본문이다 | 부록 B는 앞의 둘을 골격으로 적었다. `Option<EffectClass>`에는 골격 통로가 없고(`None`은 "그런 동작이 없다"라는 거짓이 된다), 둘 다 선언을 찾는 표일 뿐이다. S2-C1이 `dimension_named`를 같은 이유로 진짜로 했다 |
| 5 | `ValueType::Unit` 인자의 값은 `Unit` 자체다(`Value::Unit(Unit)`, 16.6절) | S2-C 결정 9절 행 a의 4가 이 행에 맡겼다. 갈래는 `hbs_schema`의 것이라 더하지 않았다 |
| 6 | 쌍둥이의 새 꼴의 철자: `[twin.table.<t>]`, `[twin.rating.<k>]`, `[[twin.rule]]`, `put`, `emit`(사건 → 필드 표), `later`, 식 `<표>[<식>]`과 `<식> & <식>`, 쌍둥이 조건의 오른쪽 `$<변수>` | 부록 B D-3.5는 Rust 모델만 적었다(OD-D-26 (a), OD-45). 트립 규칙의 "OCP 값보다 큰 전류"는 오른쪽에 변수가 있어야 쓸 수 있다 |
| 7 | 쌍둥이 리터럴은 TOML 참거짓·정수와 `.hbt` 값의 꼴을 받고, 선언된 타입이 있는 자리는 그 타입으로 읽는다 | 부록 B D-3.5 1: 변수는 정수, 참거짓, 글일 수도 있다(종류는 첫 값에서). 쓰는 꼴은 적지 않았다 |
| 8 | 파생 읽기(`number`)는 사건이고 필드가 없다. 값은 `unit` 인자의 단위를 붙인 양 하나다. 추출기 목록은 `number` 하나다 | 부록 B OD-D-28 (a): `from`, `extract`, 닫힌 목록 |
| 9 | 기본 필드는 필드가 여럿인 사건에만 있다 | 부록 B D-3.2는 사건에 대해서만 적었다 |
| 10 | 필터 인자는 기본값 없이 필수가 아니다 | 부록 B D-3.2: "`required`는 기본값이 있을 때 정확히 거짓". 필터가 없으면 좁히지 않는다는 뜻이라, 그 규칙에 필터를 더했다 |
| 11 | std 파일에 지은 값: 쌍둥이 정격 30 V·5 A, `ocp` 처음 5 A(`set_ocp` 전에는 사실상 트립하지 않는다), `ovp` 30 V. 등급: `arm` setpoint, `kick` stimulate, `sense` setpoint, `ramp` setpoint, `pulse` energize, 중단점과 제어선 stimulate, `target_power` energize/de_energize(`power_on`의 인자 `voltage`는 23행). 낱말: `trip.cause`, `halted.reason`, `console.state`, `can.state`, `debugger.image`. 기본값: `mask`는 그 폭의 모든 비트, `verify`는 `true`. 팩 버전 `0.2.0`, 라이선스 `LicenseRef-hbstudio` | 설계 3장과 부록 B D-3.3은 이름과 등급의 일부만 준다. 값은 어떤 계측기의 것도 아니다 |
| 12 | 더한 멤버: `relay.metering`의 `current`, `debugger.flash`의 `image`(DUT 모델이 "이미지를 올린 뒤"를 조건으로 쓸 수 있게), `debugger.target_power`의 `power_on`/`power_off`, `can.error_frame`의 `kind` | 부록 B D-3.3은 그룹 이름만 적었다(`metering`, `target_power`) 또는 상태 변수 `image`를 적고 그것을 읽을 읽기는 적지 않았다 |
| 13 | 쌍둥이 항목이 없는 것: 메모리 쓰기 넷과 `write_reg`. 보내기(`console`, `can`)는 `set = {}`로 아무것도 바꾸지 않는다. `reset`의 항목은 계약 변경 S2-C4가 더했다(25행) | 부록 B D-3.3은 `reset`과 쓰기를 항목 없는 목록에 적지 않았고, 보내기는 "상태 변수로 센다"였다. 식에는 셈이 없다(부록 B D-3.5) |
| 14 | `supply` 파일은 1단계의 모든 줄을 지키되 쌍둥이 `state` 한 줄을 늘렸다 | 부록 B D-3.3: "1단계 줄을 모두 지키고 새 표를 뒤에 더한다". TOML은 정의한 표를 뒤에서 늘리지 못한다(`[verb.on]`에 키를 더하는 것도 그 표 안에 넣었다) |
| 15 | 종류 열둘의 이름과 층(16.11절). `NotInThisStage`는 없다(골격 함수가 없다) | 부록 B D-3.1: "새 지적 종류, S2-D1까지 `NotInThisStage`". 철자는 저자가 정한다(OD-27) |
| 16 | `twin = "none"`을 제품 팩만 쓸 수 있다는 규칙은 레지스트리의 문제 `TwinNoneOutsideProduct`다(23.4절의 6). 2단계의 제품 팩은 제품 자리에서 찾은 팩이다 | 부록 B D-3.2. `decode_type`은 어느 팩의 파일인지 모른다. 2단계에는 설치 목록이 없어 상태 `Product`가 생기지 않으므로(23.3절) 상태가 아니라 자리로 가른다 |
| 17 | "모름" 낱말 위의 쌍둥이·모델 조건은 성립하지 않는 것으로 치고 다른 갈래를 고르지 않는다 | 계획 4절 계약 24의 제안 그대로. OD-33의 확인 목록 |
| 18 | 단위 선언을 복호 전에 모으는 것은 `Registry::build`(행 f)이고 이 행은 키의 꼴만 정한다 | 계획 3.2절 |
| 19 | 2단계 std 레지스트리 fixture는 행 f에 둔다 | 부록 B D-3.8은 `registry_std()`에 여섯을 담으라고 했다. 계획 7.1절은 `src/fixtures/registry.rs`를 행 f에 주었고, `registry_std()`는 1단계 시험이 쓰는 이름이다(계획 4절 계약 24: 1단계 fixture는 그대로) |
| 20 | 하류의 적응: `hbs_plan`은 `not-supported-yet`, `hbs_engine`은 `ContextMismatch`, `hbs_sim`은 `NoTwin`과 `NotInThisStage`(18절). 계약 24 때의 답이고, 채우는 꾸러미가 새 모양의 답으로 바꿨다. `hbs_sim`의 단계 골격 갈래는 S2-N10이 없앴고 `NoTwin`은 남는다(18절) | 계획 W-3("기계적인 수정")과 W-2. `hbs_sim`의 `NoTwin`은 부록 B D-3.5의 이름이다 |
| 21 | S2-N6 뒤에 참거짓이 아닌 `per_channel`은 `value-type`이다 | 1단계는 "`per_channel`의 다른 꼴"을 `not-supported-yet`으로 두었다(15절의 5). 부록 B D-3.2: "`per_channel` stays a required boolean". 설계에 다른 꼴이 없다 |
| 22 | 파생 사건의 인자는 필터가 아니라 추출기의 입력이다(`console.number`의 `pattern`과 `unit`, 16.1절과 16.4절). `filter`가 없어서 기본값이 없으면 필수다. 입력을 추출기와 견주는 규칙은 두지 않았다 | 부록 B D-3.2: "on an event each parameter has `filter`". 설계 3장의 `number(pattern, unit)`은 필터로 좁힐 필드가 없는 사건이다(OD-D-28 (a)) |
| 23 | 디버거는 한계 종류 `voltage`를 선언하고 `target_power`의 `power_on`이 인자 `voltage`(한계 `voltage`)를 받는다. 그래서 역할의 `feeds` 레일이 그 값을 묶는다. `power_on`은 쌍에 들지 않고 어느 안전 위치도 `power_off`를 보내지 않는다(16.3절의 예외) | 설계 3장: "`target_power`(역할의 `feeds` 레일로 검사)". 부록 B D-3.3은 그룹 이름만 적었다. 디버거에는 아무것도 보내지 않는 위치가 있어 쌍을 둘 수 없다(16.3절). 실행 끝에 대상 전원을 내리는 규칙은 주도 세션에 요청했다(꾸러미 S2-C2 수정 회차의 F2) |
| 24 | `supply.clear_trip`은 쌍 `output`, `relay.pulse`는 쌍 `contact`에 든다 | 설계 3장: `clear_trip`은 energize, `pulse`는 장비가 시간을 잰다. 둘 다 출력을 켜거나 접점을 energize 쪽에 둘 수 있어서, 1~2행의 원칙(쌍 안에서 안전 동작이 아닌 동작이 잡는다)으로 보유를 만든다(꾸러미 S2-C2 수정 회차의 F10) |
| 25 | `debugger.reset`의 쌍둥이 항목(계약 변경 S2-C4): 동작은 모드를 상태 변수 `reset_mode`(처음 `none`)에 두고, 쌍둥이 규칙 둘이 같은 순간의 고르기에서 `halt`를 `state = halted`로, `run`을 `state = running`으로 옮기고 `reset_mode`를 `none`으로 되돌린다. 사건은 내지 않는다. 쌍둥이의 꼴은 넓히지 않았다 | 설계 14장: `boot.hbt`(`probe.reset mode=halt`)의 시뮬레이션 실행은 종료 코드 0으로 끝난다(꾸러미 S2-C 결정 23절의 9). 모드 낱말은 상태 낱말이 아니고, 동작 항목에는 갈래가 없으며(13행), `Lookup`은 `set`에서 받지 않는다(`hbs_sim.md` 16절 26). 동작이 `state = {mode}`를 바로 쓰면 고르기의 첫 차례에 `state` 읽기가 목록 밖 낱말(`halt`)을 내어 `Mismatch`가 된다(`hbs_sim.md` 5.4절). 규칙은 쉼에서 살아 있음이 될 때 한 번 적용되고(`hbs_sim.md` 6.4절) `reset_mode`를 `none`으로 되돌려 쉼이 되므로, 같은 모드의 `reset`을 다시 부르면 다시 적용된다. `reset_mode`를 읽는 읽기는 없다. `halted{reason}`의 낱말에는 리셋이 없어 사건을 지어내지 않았다 |
| 26 | 읽기의 필드에 놓이는 식(쌍둥이 읽기의 `value`·`fields`, `emit`의 필드)에서 필드가 열거를 선언했으면, 그 열거의 낱말인 글은 같은 이름의 변수보다 먼저 그 낱말이다(16.6절의 식, 계약 변경 S2-C4) | S2-N6의 읽기 4(24절)를 규칙으로 받았다(꾸러미 S2-C 결정 28절의 1). std `supply`의 트립 규칙 `cause = "ocp"`는 상태 변수 `ocp`가 아니라 낱말 `ocp`다. 16.6절의 리터럴 5(선언된 타입이 있는 자리는 그 타입으로 읽는다)를 필드의 자리에 넓힌 것이다 |

## 23. 계약 26: 레지스트리 스냅샷 (S2-C2 행 f)

계약 26(꾸러미 S2-C 계획 4절 계약 26, 3.2절, 3.5절, 부록 B D-4)의 `hbs_catalog` 몫이다. 적재기(`hbs_files::load_registry`)와 다이제스트의 줄은 `hbs_files.md` 29절이다. 근거: 설계 4장("위치", "신뢰와 안전", "2단계의 읽기"), 5장(명령의 모양 하나, 불변 스냅샷), 11장. 결정 OD-4 (b), OD-46 (a), OD-48 (b), OD-49 (a), OD-50, OD-62 (a)(S2-C 결정 1절, 2절, ADR 0028 A, B).

### 23.1 넓힌 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Diagnostic`, `Digest`, `Tree`, `UnitProblem`은 `hbs_schema`의 것, `Node`는 `hbs_script`의 것, `TextDocument`는 `hbs_text`의 것이다. 계약 변경 S2-C4가 바꾼 것: `TypeFilePart::text`, `PartProblem`의 바이트 멤버(`text`, `valid_up_to`와 `bytes`), `group_command`의 `document`, `GroupCommandError`의 `Param`과 `NotInDocument`(23.12절 25~27행).

```rust
pub const MAX_CALL_DEPTH: usize = 8;
// 스냅샷
pub struct Generation(pub u64);                                                     // + Copy, Ord, Hash
pub struct RegistrySnapshot { pub generation: Generation, pub content: Digest, pub registry: Arc<Registry> }
// 팩
pub enum PackPlace { Product, User, Project }                                       // + Copy, Ord, Hash
pub enum PackState { Product, ProductUnverified, Enabled, NotEnabled, Changed, Development }   // + Copy, Hash
impl PackPlace { pub fn as_str(&self) -> &'static str; }  impl PackState { pub fn as_str(&self) -> &'static str; }
pub struct PackEntry { pub id: TypeName, pub version: String, pub places: Vec<PackPlace>, pub state: PackState,
    pub digest: Digest, pub license: String, pub selected: bool, pub drivers: Vec<DriverSummary>, pub types: Vec<TypeId> }
pub struct DriverSummary { pub id: TypeName, pub implements: Vec<TypeId>, pub groups: Vec<Name>, pub transports: Vec<Name> }
// 적재기가 주는 조각
pub struct RegistryParts { pub packs: Vec<PackPart>, pub type_pins: Vec<(TypeName, u32)>, pub vendor: Vec<VendorDeclaration>,
    pub unmatched_pins: Vec<(TypeName, String)>, pub not_read: Vec<PackPlace>, pub problems: Vec<PlaceProblem> }
pub struct PackPart { pub place: PackPlace, pub folder: String, pub manifest: Option<ManifestPart>, pub state: PackState,
    pub digest: Option<Digest>, pub pin: PinFit, pub types: Vec<TypeFilePart>, pub groups: Vec<GroupFilePart>,
    pub problems: Vec<PartProblem> }
pub struct ManifestPart { pub id: TypeName, pub version: String, pub license: String, pub has_code: bool,
    pub drivers: Vec<DriverSummary> }
pub enum PinFit { NotPinned, Fits, Unfit { wanted: String } }
pub struct TypeFilePart { pub file: String, pub digest: Digest, pub tree: Tree, pub text: String }
pub struct GroupFilePart { pub id: CommandId, pub file: String, pub digest: Digest, pub text: String }
pub enum PartProblem { Manifest { diagnostics: Vec<Diagnostic>, text: String },
    NotToml { file: String, range: Option<ByteRange>, detail: String, text: String },
    NotText { file: String, valid_up_to: usize, bytes: Vec<u8> }, Missing { file: String }, Unreadable { file: String, detail: String },
    Linked { file: String },                                                        // S3-CS 수정 회차, 23.14절
    Findings { file: String, diagnostics: Vec<Diagnostic>, text: String } }
pub enum PlaceProblem { Unreadable { place: PackPlace, path: String, detail: String }, ManifestMissing { place: PackPlace, folder: String },
    TooMany { place: PackPlace, limit: usize }, TooLarge { place: PackPlace, folder: String, limit: u64 },   // 적재기의 골격 답 갈래는 S2-N8이 없앴다
    Linked { place: PackPlace, folder: String }, NotPinned { place: PackPlace, folder: String },   // 둘: S3-CS CS-b, 23.14절
    NotPinnedTooMany { place: PackPlace, limit: usize },
    PinFitUnknown { place: PackPlace, id: TypeName, folders: Vec<String> } }          // 둘: S3-CS 수정 회차, 23.14절
// 명령
pub struct CommandId { pub name: TypeName, pub major: Option<u32> }                 // + Ord, Hash
impl CommandId { pub fn as_text(&self) -> String; }
#[non_exhaustive] pub enum CommandKind { Member { type_id: TypeId, member: Name, reading: bool }, Group,
    Keyword(hbs_script::Keyword) }                                                  // Keyword는 계약 27 행 b(25절)
pub enum CommandOrigin { Type(TypeId), Pack(TypeName), ProjectFile, DutProcedure }
pub enum Effects { Declared(Vec<EffectClass>), Derived(Vec<EffectClass>), NotDerivable { lines: Vec<u32> } }
pub struct Output { pub name: Name, pub value_type: ValueType, pub unit: Option<Unit>, pub origin: Option<Origin>,
    pub class: Option<ReadingClass> }
pub struct CommandDef { pub id: CommandId, pub kind: CommandKind, pub origin: CommandOrigin, pub title: Option<String>,
    pub help: Option<String>, pub params: Vec<Param>, pub needs_groups: Vec<Name>, pub timing: Option<Timing>,
    pub typical: Option<Nanos>, pub poll_period: Option<Nanos>, pub effects: Effects, pub pair: Option<Name>,
    pub outputs: Vec<Output> }
pub enum CommandLookup<'a> { Found(&'a CommandDef), Missing, Ambiguous(Vec<CommandId>) }
pub enum GroupCommandError { NotAGroup, Param { line: u32, diagnostic: Box<Diagnostic> }, NotInDocument }
pub fn member_commands(kind: &DeviceType) -> Vec<CommandDef>;                                       // 진짜. 23.5절
pub fn group_command(id: CommandId, group: &Node, document: &TextDocument, origin: CommandOrigin,
    registry: &Registry) -> Result<CommandDef, GroupCommandError>;                                 // 진짜. 23.6절
// 검색
pub struct Hit<'a> { pub command: &'a CommandDef, pub matched: HitField }
pub enum HitField { Id, Title, Help }                                               // + Copy, Ord, Hash
// 레지스트리 (7절을 넓힌다)
#[non_exhaustive] pub enum RegistryProblem { PlaceNotRead { place: PackPlace }, Place(PlaceProblem),
    Pack { place: PackPlace, folder: String, problem: PartProblem }, PackHasCode { id: TypeName, place: PackPlace },
    PackConflict { id: TypeName, places: Vec<PackPlace> }, PackPinUnsatisfied { id: TypeName, wanted: String },
    PackPinAmbiguous { id: TypeName, versions: Vec<String> },                       // S3-CS CS-b, 23.14절
    TypePinUnsatisfied { name: TypeName, major: u32 }, Unit(UnitProblem),
    TwinNoneOutsideProduct { id: TypeId, pack: TypeName, file: String },
    ReleaseUnfit { id: TypeId, pack: TypeName, file: String, fault: ReleaseFault },   // S3-CS CS-a, 26.2절
    DuplicateType { id: TypeId, packs: Vec<TypeName> },
    GroupNotDefinedOnce { id: CommandId, pack: TypeName, file: String, lines: Vec<u32> },
    DuplicateCommand { id: CommandId, packs: Vec<TypeName> },
    GroupRecursion { ids: Vec<CommandId> }, CallTooDeep { id: CommandId, limit: usize } }
impl Registry {
    pub fn build(parts: RegistryParts, product_units: UnitTable) -> Registry;           // 진짜. 23.4절
    pub fn packs(&self) -> &[PackEntry];  pub fn pins(&self) -> &[(TypeName, u32)];  pub fn problems(&self) -> &[RegistryProblem];
    pub fn pack_units(&self) -> &[(TypeName, UnitDecl)];                                  // 행 j0(23.13절). 진짜
    pub fn lookup(&self, name: &TypeName) -> TypeLookup<'_>;                             // 넓힘: 고정을 따른다
    pub fn type_by_id(&self, id: &TypeId) -> Option<&DeviceType>;
    pub fn pack_of_type(&self, id: &TypeId) -> Option<&PackEntry>;
    pub fn commands(&self) -> &[CommandDef];
    pub fn command(&self, name: &TypeName) -> CommandLookup<'_>;
    pub fn members_of(&self, id: &TypeId) -> Vec<&CommandDef>;
    pub fn units_of(&self, dimension: &Dimension) -> Vec<&Unit>;
    pub fn search(&self, query: &str, limit: usize) -> Vec<Hit<'_>>;                    // 진짜. 23.7절
}
```

**골격 표.** 없다. 계약 26이 골격으로 둔 `Registry::build`(문제 `RegistryProblem::NotInThisStage` 하나인 레지스트리)와 `group_command`(`Err(GroupCommandError::NotInThisStage)`)는 S2-N6이 진짜 본문으로 채웠고, 두 갈래를 없앴다. 모든 함수가 진짜 본문이고 시험이 있다(23.10절, 23.11절).

`hbs_files::load_registry`의 골격 답이던 것(문제가 `PlaceProblem::NotInThisStage` 하나인 조각)은 S2-N8이 적재기의 본문으로 바꾸고 그 갈래를 없앴다(`hbs_files.md` 29.1절).

**모양 바뀜(W-3).** `Registry`의 필드는 비공개라 하류의 리터럴이 깨지지 않는다. `new`의 시그니처와 답(`types()`의 순서, `units()`, `lookup`, `DuplicateType`)은 그대로다. `new`와 fixture가 지은 레지스트리도 이제 멤버 명령을 가진다(23.5절). 하류 크레이트(`hbs_plan`, `hbs_engine`, `hbs_cli`)에 고칠 자리는 없었다.

### 23.2 레지스트리가 담는 것

- 변하지 않는다. 만든 뒤에 바꾸는 공개 함수가 없다.
- `packs()`: 매니페스트가 복호되었고, 나열된 파일을 모두 읽었고(다이제스트가 있다), 코드가 없는 팩마다 하나(23.4절의 1~3). 고르지 않은 팩(충돌, 맞지 않는 고정)도 `selected: false`로 든다. 매니페스트가 없는 조각, 다이제스트가 없는 조각, 코드가 있는 조각은 `packs()`에 없고 문제로만 보인다(23.4절의 1, 3). id의 바이트, 그다음 판의 차례다. `new`의 레지스트리에는 없다.
- `PackEntry::places`: 같은 바이트로 그 팩이 있던 자리 모두, `PackPlace`의 차례(제품, 사용자, 프로젝트). `types`: 그 팩이 레지스트리에 낸 타입, 타입 id 차례. `drivers`: 기술 파일 드라이버의 요약. 2단계에 `run`을 선언한 팩은 레지스트리에 없으므로 모든 드라이버가 기술 파일 드라이버다.
- `types()`: `new`는 준 차례, `build`는 타입 id의 차례(이름의 바이트, 그다음 major).
- `units()`: `new`는 준 표, `build`는 23.4절 5의 표.
- `pack_units()`(꾸러미 S2-C3 행 j0): `build`가 23.4절 5에서 `with_units`에 넘긴 선언, 팩마다 그 팩 id와 함께(23.13절). `new`의 레지스트리에는 없다.
- `pins()`: 프로젝트 파일의 `[type]` 고정, 파일 차례. `new`의 레지스트리에는 없다.
- `commands()`: 모든 타입의 멤버 명령(23.5절)과 그룹 명령(23.6절). id의 차례다: 이름의 바이트, 그다음 major(`None`이 먼저). id의 글(`as_text`)의 바이트 차례가 아니다(`supply.on`이 `supply.on0`보다, `x@9`가 `x@10`보다 앞이다).
- `problems()`: 23.4절의 차례. `new`의 레지스트리에는 없다.

**찾기.**

| 함수 | 답 |
|---|---|
| `lookup(name)` | 고정된 이름이면 고정한 major의 타입(`Found`), 그런 타입이 없으면 `Missing`. 고정되지 않은 이름은 7절 그대로(`Found`, `Missing`, `Ambiguous`) |
| `type_by_id(id)` | 그 id의 타입. 없으면 `None` |
| `pack_of_type(id)` | `types`에 그 id가 든 팩. `new`의 레지스트리와 없는 id는 `None` |
| `command(name)` | `id.name`이 바이트로 같은 명령. 고정된 타입의 멤버 명령은 고정한 major의 것만 센다. 하나면 `Found`, 없으면 `Missing`, 둘 이상이면 `Ambiguous`(id 차례). 첫 일치를 고르지 않는다 |
| `members_of(id)` | 그 타입의 멤버 명령, `commands()` 차례. 없는 타입은 빈 목록 |
| `units_of(dimension)` | 단위 표에서 그 차원의 단위, 표의 차례 |

### 23.3 자리와 상태

| `PackPlace` | 철자 | 자리 |
|---|---|---|
| `Product` | `product` | `<설치>\packs\` |
| `User` | `user` | `%LOCALAPPDATA%\hbstudio\packs\<id>\<version>\`. 2단계에는 읽지 않았다(OD-62 (a)). 3단계에는 적재기가 그 자리를 받으면 읽고, 프로젝트가 `[pack]`으로 고정한 팩만 조각이 된다(계약 변경 S3-CS, 23.14절). 자리를 받지 않은 적재(S3-GW2 전의 앱)는 `RegistryProblem::PlaceNotRead { place: User }` 하나가 그렇게 말한다 |
| `Project` | `project` | `<프로젝트>\.hbstudio\packs\` |

철자는 기록 머리의 `PackPlace`(`hbs_record.md` 4.3절)와 같다. 두 크레이트는 서로 의존하지 않아서 타입이 둘이다. 머리를 쓰는 쪽(계약 50)이 옮긴다.

| `PackState` | 철자(기록 머리의 팩 항목 `state`) | 뜻 | 2단계에 생기는가 |
|---|---|---|---|
| `Product` | `product` | 확인된 제품 팩: 제품 자리의 팩이 이 판의 제품 팩 기대 표(id, 판, 팩 다이제스트)와 같다(`hbs_files.md` 33절). 허용이 필요 없다 | 아니다: 설치 목록이 없었다(OD-46 (a)). 3단계에는 적재기가 기대 표로 준다(계약 변경 S3-CS, N 계획 OD-36 (a)) |
| `ProductUnverified` | `product_unverified` | 제품 자리에 있지만 기대 표와 같지 않은 팩(그 표에 없는 id, 다른 판, 다른 바이트, 읽지 못한 나열 파일). 허용이 필요 없는 상태가 아니다 | 예: 제품 자리의 모든 팩. 3단계에는 기대 표와 같지 않은 제품 자리의 팩 |
| `Enabled` | `enabled` | 이 PC에서 지금의 다이제스트로 허용됨 | 부르는 쪽이 `states`로 줄 때만(3단계의 신뢰 기록) |
| `NotEnabled` | `not_enabled` | 이 PC에서 허용되지 않음 | 예: 프로젝트 자리의 모든 팩 |
| `Changed` | `changed` | 다른 다이제스트로 허용됨(허용 뒤 바뀜) | 부르는 쪽이 줄 때만 |
| `Development` | `development` | 사람이 "개발 중"으로 둔 프로젝트 팩 | 부르는 쪽이 줄 때만 |

- 상태는 적재기가 정한다: 제품 자리는 기대 표의 답(`Product`나 `ProductUnverified`, `hbs_files.md` 33절)이고 `states`가 무엇을 말하든 그렇다(계약 변경 S3-CS 수정 회차, 꾸러미 S3-C 결정 20절: 허용 기록이 확인을 대신하지 않는다, fail-closed). 사용자 자리와 프로젝트 자리는 `states`가 그 id에 준 상태, 없으면 `NotEnabled`다. `Enabled`를 짐작하지 않는다(`hbs_files.md` 29.1절). 레지스트리는 상태를 싣기만 하고 해석하지 않는다.
- 2단계에 코드 없는 팩은 상태와 상관없이 선언을 낸다(OD-4 (b), ADR 0028 A). 상태는 기록 머리와 그 선언을 보이는 화면에 함께 보인다.
- 화면 낱말: `NotEnabled`는 `ux.md` 3절의 `허용 안 됨`, `Changed`는 `허용 뒤 바뀜`, `Development`는 `개발 중`, `ProductUnverified`는 `제품 자리(미검증)`이다(꾸러미 S2-C 결정 23절의 12. 계약 27 행 b가 `ux.md` 3절과 10절에 적었다). `Product`는 `제품 자리(확인됨)`이다(주도 세션이 `ux.md` 3절에 더했다, N 계획 OD-84 (a). 원문 뷰의 진단 띠와 `pack list`에 보이고 완성 항목에는 붙지 않는다).

### 23.4 `build`의 동작 (S2-N6)

`build(parts, product_units)`는 실패하지 않는다. 문제는 내용이다. 단계마다:

1. **조각.** `manifest`가 `None`인 조각은 id가 없다. 아무것도 내지 않고 `packs()`에 없다. 그 `problems`가 레지스트리 문제가 된다(`Pack { place, folder, problem }`).
2. **같은 id.** 매니페스트가 있는 조각을 모두 id로 묶는다. 코드가 있는 조각과 다이제스트가 없는 조각도 묶는다: 3에서 빠질 쪽이 있어도 같은 id의 다른 쪽이 말없이 이기지 않는다(설계 4장). 사용자 자리의 조각(3단계, 23.14절)은 고정이 판을 고른다: 고정이 맞는(`Fits`) 사용자 조각 하나만 다른 자리의 조각과 함께 아래 규칙에 들고, 맞지 않는 사용자 조각은 `selected: false`인 항목이며 충돌에 들지 않는다. 고정이 맞는 사용자 조각이 둘 이상이면 `PackPinAmbiguous { id, versions }`이고 그 id의 어느 조각도 고르지 않는다(모두 `selected: false`인 항목). 적재기의 `problems`에 그 id의 `PlaceProblem::PinFitUnknown { place, id, folders }`가 있으면(사용자 자리에 판을 읽지 못한 그 id의 폴더가 있다, 계약 변경 S3-CS 수정 회차) 고정이 맞는지 모르므로 그 id의 어느 자리의 어느 조각도 고르지 않는다(모두 `selected: false`인 항목). 그 id에는 `PackPinAmbiguous`도 `PackPinUnsatisfied`(`unmatched_pins`의 것도)도 없다: 그 장소 문제(차례 1의 `Place`)가 한 번 말한다. 판을 읽지 못한 폴더를 후보에서 말없이 빼지 않는다(FB-8). 고정이 맞는 조각이 없고 맞지 않는 사용자 조각만 있으면 `PackPinUnsatisfied { id, wanted }` 하나다. 두 자리의 같은 id는 두 `digest`가 모두 있고 같으면 팩 하나(`places`는 둘, 항목의 나머지는 `PackPlace` 차례로 앞 자리의 것)다. 아니면(다르거나, 한쪽이라도 `None`) `PackConflict { id, places }`이고 어느 쪽도 고르지 않는다. 충돌한 조각 가운데 3에서 빠지지 않는 것은 `selected: false`로 `packs()`에 든다.
3. **내지 않는 조각.** 다음 조각은 아무것도 내지 않고 `packs()`에 없다.
   - 코드: `manifest.has_code`인 조각. 조각마다 `PackHasCode { id, place }`다(OD-4 (b)).
   - 다이제스트 없음: `digest`가 `None`인 조각(나열된 파일 가운데 읽지 못한 것이 있다). 그 바이트를 이름 붙일 다이제스트가 없어서 `PackEntry`도, 내용 다이제스트의 줄(23.8절)도 지을 수 없다. 다이제스트를 지어내지 않는다. 따로 된 문제는 없다: 적재기는 `None`과 함께 읽지 못한 파일의 `Missing`이나 `Unreadable`을 그 조각의 `problems`에 준다(`hbs_files.md` 29.1절의 3).
4. **팩 고정.** 남은 팩 가운데 충돌하지 않은 것에서 `pin`이 `Unfit { wanted }`인 팩은 고르지 않고 `PackPinUnsatisfied { id, wanted }`다. `unmatched_pins`의 항목마다 `PackPinUnsatisfied`다. 나머지는 고른다(`selected: true`).
5. **단위.** 고른 팩마다 타입 파일의 트리에서 꼴이 맞는 `[unit.<기호>]` 선언(16.7절: 키는 `dimension`과 `factor` 둘이고, 둘 다 문자열이며, `factor`가 십진수다)을 읽어 `product_units.with_units`에 한 번에 넘긴다. 차례는 팩 id 차례, 그 안에서 매니페스트의 차례다. 꼴이 틀린 선언은 넘기지 않는다: 그 꼴의 지적(`key-missing`, `key-unknown`, `value-type`)은 6의 복호가 그 파일에 낸다. 넘긴 선언 가운데 받지 않은 것은 `Unit(UnitProblem)`이다(`hbs_schema.md` 4.6절의 차례: 이름이 아닌 기호, 0 이하의 배율, 그 팩의 것이 아닌 차원, 겹친 기호 등). 받은 표가 레지스트리의 단위 표다.
6. **복호.** 고른 팩의 타입 파일마다 5의 표로, 그 팩의 모든 타입 파일이 선언한 기호를 그 팩의 단위로 보고 복호한다(16.7절, D-24). 타입 id는 그 팩의 이름공간이어야 한다(GEN-R-15, 꾸러미 FX-GEN): id의 이름이 팩 id의 첫 마디와 점으로 시작한다. 예외는 id가 정확히 `std`인 팩뿐이다. 밖이면 그 파일의 `type` 값에 `type-id-invalid`인 `Findings`이고 그 타입은 없다: 다른 팩의 같은 id를 `DuplicateType`으로 지우지 않는다. 진단이 있으면 그 타입은 없고 `Pack { place, folder, problem: Findings { file, diagnostics, text } }`다. `text`는 그 조각의 `TypeFilePart::text`이고 진단의 범위는 그 글 안이다(계약 변경 S2-C4, `hbs_files.md` 16.1절의 적재의 문제). 꼴이 맞는 선언 표 `[unit.<기호>]`에는 복호가 지적을 더하지 않는다: `with_units`가 받지 않은 선언의 문제는 5의 `Unit` 하나다. 그 기호를 쓰는 양은 단위 표에 그 기호가 없으므로 `unit-unknown`을 받는다. 복호한 타입의 `twin`이 `None`이고 그 팩의 `places`에 `Product`가 없으면 그 타입은 없고 `TwinNoneOutsideProduct { id, pack, file }`다(16.11절, 부록 B D-3.2). 그다음 놓는 동작의 규칙(3단계, 26.2절): `release_faults(타입)`이 비지 않으면 그 타입은 없고 잘못마다 `ReleaseUnfit { id, pack, file, fault }`다(동작의 차례). 남은 타입 가운데 다른 팩이 같은 타입 id를 내면 둘 다 빠지고 `DuplicateType { id, packs }`다.
7. **명령.** 남은 타입마다 멤버 명령(23.5절). 고른 팩의 그룹(`groups`)마다 글을 `hbs_script::parse`로 읽는다. 진단이 있으면 모두 `Pack { place, folder, problem: Findings { file, diagnostics, text } }` 하나이고(`text`는 `GroupFilePart::text`), 심각도 `error`인 것이 있으면 그 파일에서 명령을 만들지 않는다. 아니면 그 파일의 `group` 줄 가운데 이름이 id의 마지막 조각인 것을 찾는다. 정확히 하나면 그 정의를 23.6절로 만든다(출처 `Pack(팩 id)`). 없거나 둘 이상이면 명령은 없고 `GroupNotDefinedOnce { id, pack, file, lines }`다(`lines`는 그런 줄의 1부터 센 번호, 오름차순, 없으면 빈 목록). 첫 줄을 고르지 않는다. 같은 id의 명령이 둘이면 둘 다 빠지고 `DuplicateCommand`다.
8. **타입 고정.** `type_pins`의 `(이름, major)`마다 그 id의 타입이 없으면 `TypePinUnsatisfied`다. 고정은 `pins()`에 그대로 남는다.
9. **안 읽은 자리.** `not_read`의 자리마다 `PlaceNotRead`(3단계에는 적재기가 사용자 자리를 받지 않았을 때만이다, 23.3절).

`problems()`의 차례:

1. `PlaceNotRead`(9), 그다음 `Place`(`RegistryParts::problems`의 차례).
2. id가 없는 조각(1)마다 그 조각의 `problems`. 적재기가 준 조각의 차례다(자리, 그 안에서 폴더 이름의 바이트).
3. id마다, id의 바이트 차례로. 조각이 없는 `unmatched_pins`의 id도 이 차례에 든다. 한 id 안에서는 `PackConflict`(2), 조각마다(자리 차례) `PackHasCode`(3), `PackPinAmbiguous`(2)나 `PackPinUnsatisfied`(4), 그다음 조각마다(자리 차례) 그 조각의 `problems`.
4. 단위(5): `Unit`, `hbs_schema.md` 4.6절의 차례.
5. 복호(6): 고른 팩의 id 차례, 그 안에서 매니페스트의 차례로 파일마다 `Findings`나 `TwinNoneOutsideProduct`나 `ReleaseUnfit`들. 그다음 `DuplicateType`.
6. 명령(7): 고른 팩의 id 차례, 그 안에서 매니페스트의 차례로 그룹마다 `Findings`와 `GroupNotDefinedOnce`. 그다음 `DuplicateCommand`, `GroupRecursion`, `CallTooDeep`.
7. `TypePinUnsatisfied`(8).

같은 단계 안의 나머지는 그 문제를 만든 입력의 차례다.

### 23.5 멤버 명령 (`member_commands`, 진짜)

타입마다 동작 하나, 읽기 하나에 명령 하나다. 차례는 `verbs`의 차례, 그다음 `readings`의 차례다(`commands()`는 그것을 id 차례로 둔다). 스트림은 명령이 아니다: `start <역할>.<스트림>`은 엔진 키워드 `start`의 줄이다.

| 멤버 명령의 멤버 | 동작 | 읽기 |
|---|---|---|
| `id` | `<타입 이름>.<동작>`, 타입의 major | `<타입 이름>.<읽기>`, 타입의 major |
| `kind` | `Member { type_id, member, reading: false }` | `reading: true` |
| `origin` | `Type(타입 id)` | 같음 |
| `title`, `help`, `params` | 동작의 것 그대로 | 읽기의 것 그대로 |
| `needs_groups` | 동작의 `group`(없으면 빈 목록) | 읽기의 `group` |
| `timing`, `typical`, `pair` | 동작의 것 | `None` |
| `poll_period` | `None` | 읽기의 것 |
| `effects` | `Declared`: `Always(c)`는 `[c]`, `BySafeSide`는 `[toward_safe, otherwise]`(둘이 같으면 하나) | `Declared([observe])` |
| `outputs` | 동작의 `outputs` 필드마다 하나, `origin`과 `class`는 `None`(제공 안 됨) | 필드마다 하나, `origin`은 읽기의 출처, `class`는 읽기의 등급. 파생 읽기(필드가 없다)는 빈 목록 |

`supply@1`(17.2절):

| id | 종류 | 효과 | 그룹 | 인자 | 쌍 | 시간 | 주기 | 출력(이름, 출처, 등급) |
|---|---|---|---|---|---|---|---|---|
| `supply.set@1` | 동작 | setpoint | | voltage, limit | | | | |
| `supply.on@1` | 동작 | energize | | | output | | | |
| `supply.off@1` | 동작 | de_energize | | | output | | | |
| `supply.set_ovp@1` | 동작 | setpoint | protection | voltage | | | | |
| `supply.set_ocp@1` | 동작 | setpoint | protection | current | | | | |
| `supply.clear_trip@1` | 동작 | energize | protection | | output | | | |
| `supply.arm@1` | 동작 | setpoint | watchdog | period | | | | |
| `supply.kick@1` | 동작 | stimulate | watchdog | | | | | |
| `supply.sense@1` | 동작 | setpoint | remote_sense | mode | | | | |
| `supply.ramp@1` | 동작 | setpoint | ramp | voltage, time | | device_timed(time) | | |
| `supply.voltage@1` | 읽기 | observe | | | | | 100 ms | voltage, measured, level |
| `supply.current@1` | 읽기 | observe | | | | | 100 ms | current, measured, level |
| `supply.setpoint@1` | 읽기 | observe | | | | | 100 ms | voltage와 limit, setpoint_readback, level |
| `supply.output@1` | 읽기 | observe | | | | | 100 ms | output, setpoint_readback, level |
| `supply.trip@1` | 읽기 | observe | protection | | | | | cause, measured, event |
| `supply.protection_state@1` | 읽기 | observe | protection | | | | 100 ms | voltage와 current, setpoint_readback, level |
| `supply.watchdog_state@1` | 읽기 | observe | watchdog | | | | 100 ms | state와 period, setpoint_readback, level |

`relay@1`:

| id | 종류 | 효과 | 그룹 | 인자 | 쌍 | 시간 | 주기 | 출력 |
|---|---|---|---|---|---|---|---|---|
| `relay.close@1` | 동작 | de_energize, energize | | | contact | | | |
| `relay.open@1` | 동작 | de_energize, energize | | | contact | | | |
| `relay.pulse@1` | 동작 | energize | pulse | width | contact | device_timed(width) | | |
| `relay.state@1` | 읽기 | observe | | | | | 100 ms | state, setpoint_readback, level |
| `relay.current@1` | 읽기 | observe | metering | | | | 100 ms | current, measured, level |

- 제목과 도움말은 std 파일에 없으므로 모두 `None`(제공 안 됨)이다. 이름에서 글을 짓지 않는다.
- `effects`는 그 타입의 선언이다. 어느 역할에서 어느 쪽인지는 `effect_of`(16.2절)이고, 이 명령은 역할을 모른다.

### 23.6 그룹 명령 (`group_command`, S2-N6, 계약 변경 S2-C4)

`group_command(id, group, document, origin, registry)`는 `group` 줄 마디 하나의 정의다. `document`는 그 마디를 읽은 문서(`hbs_script::parse`에 준 `TextDocument`)이고, 이 절의 줄 번호는 모두 그 문서의 1부터 센 줄 번호다(빈 줄과 주석 줄도 센다). 팩의 그룹은 `build`가 명령 파일의 문서로 부르고(7), 프로젝트 명령 파일과 DUT 절차 파일의 그룹은 작업공간과 계획이 그 파일의 문서로 부른다(부록 B OD-D-37: 그 파일들은 스냅샷에 들지 않는다).

- `group`이 `group` 줄이 아니면 `NotAGroup`이다.
- 그룹의 마디(그룹 줄과 그 아래 모든 줄) 가운데 줄이 `document`의 줄이 아닌 것이 있으면 `NotInDocument`다: 그 마디는 그 문서에서 읽지 않았다. 줄 번호를 지어내지 않는다. 다른 문서가 같은 줄 id를 우연히 가지면 이 확인은 그것을 알아보지 못한다: 마디를 읽은 문서를 주는 것은 부르는 쪽이다.
- `param` 줄의 타입 낱말이 타입이 아니거나 범위나 기본값에 그 타입의 값이 없으면(참조 `$dut.…`, 허용 오차, 단위 없는 양, 레지스트리 표에 없는 단위. 24절의 16. FR-FNA-15부터: 그 타입의 값이 아닌 값 — 다른 차원의 양, 열거에 없는 낱말, `int` 자리의 양, 표에 없는 단위 기호인 `unit` 값 — 은 `value-type`, 아래 끝이 위 끝보다 큰 범위는 그 범위 전체에 `range-order`, 범위 밖의 기본값은 그 값에 `value-type`) 정의가 없고 `Param { line, diagnostic }`이다: `line`은 그 `param` 줄의 번호, `diagnostic`은 이 크레이트의 지적(`unit-unknown`이나 `value-type`, 심각도 `error`, 범위는 문서 안의 그 값)이다. `build`에서는 같은 지적이 그 명령 파일의 `Findings`에 든다(7). 첫 `param` 줄의 실패가 답이다.
- `params`: `param` 줄마다 하나, 차례대로. 이름, 타입 낱말의 값 타입(차원 낱말과 팩 차원은 `registry.units()`의 `dimension_named`, 타입 이름은 `ValueType::Role`), 범위, 기본값. `required`는 기본값이 없을 때 참이다. `limit`, `filter`, `help`는 `None`, `primary`는 거짓이다.
- `help`: `about` 줄의 글. 없으면 `None`. `title`은 `None`이다.
- `kind`는 `Group`, `needs_groups`는 비고, `timing`, `typical`, `poll_period`, `pair`는 `None`, `outputs`는 비었다.
- `effects`: 안쪽 줄의 `<역할>.<동작>`마다 그 역할이 인자이면 인자 타입을 `registry.lookup`으로 찾아 그 동작의 효과를 모은다(`BySafeSide`는 둘 다). `call`은 따라간다: 같은 레지스트리의 명령이면 그 효과, 깊이는 `MAX_CALL_DEPTH`까지다. 풀리지 않는 줄(역할 인자가 아닌 역할, 없는 타입이나 동작, 레지스트리에 없는 그룹)이 하나라도 있으면 `NotDerivable { lines }`(문서의 1부터 센 줄 번호, 오름차순)다. 짐작하지 않고 버리지 않는다. 모두 풀리면 `Derived`이고 차례는 줄에서 처음 나온 차례다.
- 그룹마다 효과는 한 번만 유도한다(명령 id로 기억). 그래서 다이아몬드 꼴의 호출도 그룹마다 한 번 본다. 서로 부르는 그룹은 `build`의 `GroupRecursion { ids }`(호출 차례, 처음 것을 끝에 한 번 더), 깊이를 넘으면 `CallTooDeep { id, limit }`이고, 그 명령의 효과는 `NotDerivable`이다.
- `MAX_CALL_DEPTH`(8)는 계획의 `expansion-limit`(계약 25)도 쓰는 상수다. 기록의 범위 깊이 `hbs_record::MAX_SCOPE_DEPTH`(64)는 이보다 얕지 않다(`hbs_files`의 시험이 컴파일 때 본다, `hbs_record.md` 14절의 29).

### 23.7 검색 (`search`, 진짜)

`search(query, limit)`은 글의 규칙이다(OD-50, 부록 B OD-D-38). 뜻이나 쓰임으로 순위를 매기지 않는다.

1. 견줄 때 ASCII 글자는 대소문자를 가리지 않는다(둘 다 ASCII 소문자로 접는다). 그 밖의 글자는 쓴 그대로 견준다.
2. 필드는 id의 이름(`id.name`, major는 넣지 않는다), 제목, 도움말의 차례다. 없는(`None`) 필드는 맞지 않는다. 명령마다 처음 맞는 필드 하나만 센다.
3. 한 필드 안의 세기: 같다 > 그것으로 시작한다 > `.`이나 `_` 바로 뒤에서 그것이 이어 나온다 > 그 글자들이 차례대로 나온다(띄어서).
4. 순위: 필드(id, 제목, 도움말), 세기, 그다음 id의 차례.
5. 빈 질의는 모든 명령에 맞고(모두 "그것으로 시작한다") 그래서 `commands()`의 차례다. `limit`은 순위를 매긴 뒤 자른다. 0이면 빈 목록이다.

시험 표(`tests/search`): 명령은 `ext.scope.run@1`, `scope.rate@1`, `scope.run@1`(제목 `Start acquisition`), `scope.set_rate@1`(도움말 `샘플 속도를 정한다`), `scope.stop@1`(도움말 `Stops the run`).

| 질의 | 한도 | 답(id, 필드) |
|---|---|---|
| `scope.run` | 10 | `scope.run@1` id, `ext.scope.run@1` id |
| `rate` | 10 | `scope.rate@1` id, `scope.set_rate@1` id |
| `START` | 10 | `scope.run@1` 제목 |
| `stops` | 10 | `scope.stop@1` 도움말 |
| `sr` | 10 | `ext.scope.run@1`, `scope.rate@1`, `scope.run@1`, `scope.set_rate@1` id, `scope.stop@1` 도움말 |
| `속도` | 10 | `scope.set_rate@1` 도움말 |
| (빈 글) | 2 | `ext.scope.run@1` id, `scope.rate@1` id |
| `nothing` | 10 | 없음 |

### 23.8 스냅샷과 세대

- `RegistrySnapshot`이 주고받는 값이다(설계 5장 "세대 id가 붙은 `Arc`"). 복제는 포인터 복사다.
- `generation`은 스냅샷을 짓는 쪽(작업공간 서비스 계약 27, 실행 하나의 `hbs_cli`)이 준다. 바뀐 입력(허용, 해제, 바뀐 팩 파일, 바뀐 프로젝트 파일)으로 새로 지을 때마다 올린다(설계 4장). 한 공급자 안에서만 견준다.
- `content`는 레지스트리 내용 다이제스트다: 고른 팩(`selected`)마다 `(id, version, digest)`와 `pins()`로 `hbs_files::registry_content_digest`가 계산한다(`hbs_files.md` 29.2절). 두 프로세스가 견주는 것이다. 이 크레이트는 다이제스트를 계산하지 않는다.

### 23.9 보장, 가정하면 안 되는 것, 이 단계에 없는 것 (계약 26)

**보장.** 레지스트리는 변하지 않는다. 아무것도 말없이 이기지 않는다: 같은 타입 id, 명령 id, 단위 기호를 고른 두 팩이 내면 어느 쪽도 들지 않고 문제가 두 팩을 든다(FB-8). 같은 팩 id가 두 자리에 다른 내용으로 있으면 한쪽에 코드가 있거나 한쪽의 파일을 읽지 못했어도 충돌이고 어느 쪽도 고르지 않는다. 나머지는 남는다. 고른 팩에는 언제나 팩 다이제스트가 있다(지어낸 다이제스트는 없다). 제품 자리 밖의 팩이 낸 타입에는 쌍둥이가 있다(I14). 문제는 건너뛴 팩이 아니라 값이다. 제공되지 않은 메타데이터는 `None`이고 이름에서 글을 짓지 않는다. 찾기는 첫 일치를 고르지 않는다. `member_commands`, `search`와 찾기는 어떤 입력에도 panic하지 않고 같은 입력에 같은 답이다.

**가정하면 안 되는 것.** 레지스트리에 문제가 없다. `packs()`의 팩이 무언가를 냈다. `packs()`가 찾은 팩을 모두 든다(매니페스트가 복호되지 않은 팩, 나열된 파일을 다 읽지 못한 팩, 코드가 있는 팩은 문제로만 보인다). 그룹 명령 파일의 첫 `group` 줄이 그 명령이다(이름이 맞는 줄이 정확히 하나여야 한다). 목록에 있는 드라이버를 띄워도 된다. 그룹의 `Derived`가 계획이 보낼 것과 같다(계획은 호출마다 인자로 펼친다. 유도한 목록은 줄들의 합이다). 세대가 공급자나 프로세스를 넘어 견줄 수 있다. `search`가 뜻으로 순위를 매긴다. `Member` 명령이 장비에 있다(연 끝점의 그룹이 정한다). `new`의 레지스트리에 팩, 고정, 문제가 있다. `build`, `search`, 찾기의 비용(그리는 길에 두지 않는다: 뷰는 스냅샷을 가진다, PF-1). `PackState`가 2단계에 `Enabled`일 수 있다.

**이 단계에 없는 것.** 엔진 키워드의 정의(`CommandKind`의 키워드 갈래와 한국어 제목·도움말의 상수 표, OD-50)는 계약 27 행 b가 더했다(25절).

| 없는 것 | 어디서 오나 |
|---|---|
| 코드 명령(`CommandKind`의 갈래, `sim = "host_only"`, 역할 인자) | 계약 39. 2단계에 코드가 있는 팩은 아무것도 내지 않는다(OD-4 (b)) |
| 벤더 동작의 표시 | OD-44 (c): 계약 34나 35 |
| 명령의 예(`examples`)와 DUT 기능 표지(`needs_features`) | 타입 파일과 그룹에 그 키가 없다. 쓰는 원천이 생기면 계약 변경으로 더한다 |
| 명령마다의 시뮬레이션 지원 | 사전 점검(계약 25)이 타입의 쌍둥이로 본다 |
| 사용자 자리, 신뢰 기록, 설치 목록 | 3단계(OD-62 (a), OD-46 (a)) |
| 한 id의 두 판(사용자 자리)에서의 고르기 | 사용자 자리와 함께 3단계. 2단계에는 두 자리의 같은 id가 하나이거나 충돌이다 |

### 23.10 fixture와 시험 (계약 26)

데이터: `fixtures/s2/digests/registry.txt`(`hbs_files.md` 29.4절). 코드(`hbs_catalog::fixtures`, 손으로 만든 값):

| 이름 | 돌려주는 것 |
|---|---|
| `registry_pinned()` | `registry_two_majors()`의 타입에 고정 `supply = 1` |
| `std_pack_entry()` | 제품 자리의 std 팩: `std` 0.3.0, `Product`(계약 변경 S3-CS: 기대 표의 바이트), 팩 다이제스트 `digest_std_pack()`, 라이선스 `LicenseRef-hbstudio`, 고름, 드라이버 없음, 여섯 타입 |
| `std_registry()` | 프로젝트 파일과 사용자 자리 없이 제품 자리의 std 팩에서 `build`가 낼 레지스트리(S3-GW2 전의 앱이 짓는 꼴): 그 팩, 여섯 타입(타입 id 차례), 제품 단위, 고정 없음, 문제 `PlaceNotRead { User }` 하나 |
| `std_snapshot()` | `std_registry()`의 세대 1, `content`는 `digest_std_registry()` |
| `digest_std_pack()`, `digest_std_registry()`, `digest_example_registry()` | `registry.txt`의 값 |
| `TEXT_DIGESTS_REGISTRY` | `registry.txt`의 글 |
| `TEXT_ALPHA_FAN`, `TEXT_BETA_PUMP`, `tree_alpha_fan()`, `tree_beta_pump()`, `alpha_fan_v1()`, `beta_pump_v1()` | 손으로 쓴 작은 타입 파일 둘(저장소의 파일이 아니다), 그 트리(`TreeBuilder`), 복호한 타입. 팩 차원 `alpha.speed`와 기준 단위 `rpm`, `beta.rate`와 `bpm`, 그 차원의 인자를 받는 동작, 그 단위의 레벨 |
| `parts_two_dimensions()`, `registry_two_dimensions()` | 프로젝트 자리의 팩 `alpha`와 `beta`(1.0.0, `NotEnabled`, 가짜 다이제스트), 타입 파일 하나씩(계획 계약 26: 파일 없는 손 조각). 기대 레지스트리: 두 팩, 두 타입, 제품 단위에 `rpm`, `bpm`을 붙인 표, 팩 단위 선언 `(alpha, rpm)`, `(beta, bpm)`(23.13절), 문제 없음 |
| `TEXT_ALPHA_FAN_RPM`, `TEXT_BETA_PUMP_RPM`, `tree_alpha_fan_rpm()`, `tree_beta_pump_rpm()`, `parts_unit_conflict()`, `registry_unit_conflict()` | 두 팩이 같은 기호 `rpm`을 각자의 차원으로 선언한다. 기대 레지스트리: 타입 없음, 제품 단위, 문제 셋: `Unit(SymbolTaken { rpm, [alpha, beta] })`, 팩마다 `Findings`(그 읽기의 `unit` 값 `"rpm"`에 `unit-unknown` 하나). 팩 단위 선언은 받지 않은 둘 `(alpha, rpm)`, `(beta, rpm)`이다(23.13절) |
| `demo_pack_entry()`, `registry_demo()`, `demo_snapshot()`, `demo_spin_up()`, `units_demo()`, `digest_demo_pack()`, `digest_demo_registry()` | 계약 30(행 g)의 데모 프로젝트의 레지스트리: std 팩과 프로젝트 자리의 `demo`, 고정 `demo.fan = 1`, 그룹 명령 `demo.spin_up@1`, 팩 단위 선언 `(demo, rpm)`(23.13절). [`demo-pack.md`](demo-pack.md) 7절 |

- 조립한 레지스트리의 멤버 명령은 레지스트리가 타입에서 만든다(`member_commands`). fixture의 값이 아니라 파생 자료다. 그 규칙은 23.5절의 표가 시험한다.
- fixture가 부르는 크레이트 안쪽의 것: 12.2절의 `Registry::assemble`과, 계약 26이 더한 `Registry::assemble_with`(`pub(crate)`, 기능 `fixtures`일 때만. 타입, 단위 표, 팩, 고정, 그룹 명령, 문제를 확인 없이 그대로 담는다).
- `registry_two_dimensions()`와 `units_demo()`(그래서 `registry_demo()`도)의 단위 표는 `UnitTable::product().with_units(..)`가 준다: 팩 단위가 든 표를 짓는 길이 그것 하나다(`hbs_schema`의 필드는 비공개). `with_units`가 선언을 받지 않으면 두 fixture는 그 문제를 든 `panic!`으로 멈춘다: 말없이 제품 표만 갖지 않는다. 시험이 그 표를 손으로 적은 단위와 견준다(`tests/pack_fixtures`, `tests/demo_pack`). 이 견줌은 S2-N1이 `with_units`의 본문을 넣은 트리에서 돈다(꾸러미 S2-C2 수정 회차의 F25).
- 행 f의 시험: `tests/commands`(23.5절의 두 표, 모든 std 타입과 1단계 타입에서의 복사 규칙, 두 쪽이 같은 등급인 `BySafeSide`가 그 등급 하나인 것, id의 글과 차례, `group_command`의 골격 답), `tests/packs`(23.2절의 찾기, 고정, `build`의 골격 답, `new`의 명령, 스냅샷), `tests/search`(23.7절의 표, 그리고 한 필드 안에서 세기가 id보다 먼저인 것: 질의마다 답이 id 차례의 거꾸로라서 세기 하나를 잃거나 차례를 바꾸거나 구분자 하나를 놓치면 답이 바뀐다), `tests/pack_fixtures`(표면, 철자, 깊이, fixture끼리의 일치). 고정한 major의 타입이 없을 때의 `lookup`과 `command`는 크레이트 안의 시험(`src/fixtures/registry.rs`의 `#[cfg(test)]` 모듈. fixture를 부를 수 있는 자리는 `tests/`와 `src/fixtures/`뿐이다)이 본다: 그런 레지스트리를 짓는 공개 길은 S2-N6의 `build`뿐이다. 다이제스트의 값은 `hbs_files`의 `tests/registry_digests`가 본다.
- 계약 변경 S2-C4의 시험: `tests/build`의 `a_problem_about_a_file_carries_the_bytes_of_that_file`(조각의 문제는 바이트와 함께 그대로, `build`가 낸 타입 파일과 명령 파일의 `Findings`는 그 파일의 글과 함께, 진단의 범위는 그 글 안), `tests/commands`의 `group_command` 넷(문서의 줄 번호: 그룹 앞의 주석과 빈 줄, 그룹 안의 빈 줄과 주석도 센다. 값이 없는 `param` 줄은 `Param { line, diagnostic }`이고 그 범위는 그 값. 다른 문서의 마디는 `NotInDocument`. 그룹이 아닌 줄은 `NotAGroup`), `tests/pack_fixtures`의 시그니처. 적재의 문제마다의 발췌는 `hbs_files`의 `tests/registry_load`다.

### 23.11 구현 꾸러미가 닫을 것 (S2-N6)

S2-N6이 닫았다. 시험의 자리: 두 손 조각 fixture의 `build`는 `tests/packs`, std 팩과 데모 프로젝트의 조각에서 `std_registry()`와 `registry_demo()`, 내용 다이제스트가 해시하는 줄(`registry.txt`, `demo.txt`), 아래 단계마다의 사례와 팩의 그룹은 `tests/build`, `group_command`는 `tests/commands`, 검색의 속성은 `tests/search_rules`다.

- `Registry::build(parts_two_dimensions(), UnitTable::product()) == registry_two_dimensions()`, `build(parts_unit_conflict(), ..) == registry_unit_conflict()`. 한 팩의 단위로 쓴 양이 다른 팩의 차원으로 선언된 인자에 묶이지 않는다는 것은 계획의 결합(S2-N9a)이 이 레지스트리로 본다.
- 23.4절의 단계마다 사례: 매니페스트 없음, 코드, 같은 id(같은 다이제스트, 다른 다이제스트, 없는 다이제스트, 한쪽에만 코드), 혼자인 다이제스트 없는 조각, 팩 고정(맞음, 안 맞음, 없는 팩), 꼴이 틀린 단위 선언과 `with_units`가 받지 않은 선언, 제품 자리 밖의 `twin = "none"`과 제품 자리의 것, 타입 고정, 같은 타입 id, 그룹 줄이 없는 명령 파일과 둘인 파일, 오류가 있는 명령 파일, 같은 명령 id, 문제의 차례(id가 없는 조각, 조각이 없는 고정을 포함). 그 조각의 트리는 시험이 `TreeBuilder`로 짓는다(부록 B OD-D-16 (a)).
- std 파일 여섯의 조각에서 `std_registry()`(트리는 시험이 짓는다).
- 23.6절의 그룹: 유도한 효과, 중첩 호출, 재귀, 깊이, 풀리지 않는 줄, 다이아몬드를 그룹마다 한 번. `NotAGroup`.
- 검색의 속성(부록 B D-4.2): 모든 답이 규칙에 맞는다, `limit`이 허락하면 맞는 명령이 빠지지 않는다, 같은 입력에 같은 차례, id와 같은 질의는 그 명령을 맨 앞에 둔다.
- 23.1절의 골격 표의 `NotInThisStage`를 없앤다.

### 23.12 계획의 글자보다 더 정한 것 (계약 26)

주도 세션의 확인을 기다린다.

| # | 정한 것 | 계획과 부록이 말한 것 |
|---|---|---|
| 1 | 조각(`PackPart`)은 매니페스트의 선언(`ManifestPart`), 파싱한 타입 파일(`TypeFilePart`), 읽은 그룹 파일의 글(`GroupFilePart`)을 갖는다. 선택(`selected`)은 `build`가 정한다. 그룹 파일은 `build`가 파싱한다 | 계획 3.2절: 조각은 자리, 매니페스트 자료, 파싱한 타입 파일. 부록 B: `PackPart { entry, selected, types, units, groups: GroupPart, code }`. `hbs_files`는 `.hbt`를 파싱하지 않는다(계획 계약 23) |
| 2 | 팩 고정의 판 견줌(`VersionReq::matches`)은 적재기가 하고 결과만 넘긴다(`PinFit`, `unmatched_pins`) | 계획: `build`가 판과 고정을 고른다. `hbs_catalog`은 `hbs_bench`를 모른다(OD-48 (b)) |
| 3 | 두 판의 모호함(`PackAmbiguous`)은 없다 | 부록 B. 2단계에는 사용자 자리를 읽지 않으므로 한 id의 두 판은 두 자리의 충돌로만 생긴다 |
| 4 | `PackEntry`에 `places`(자리 여럿), `selected`, `types`를 두고 `has_code`는 두지 않았다. `DriverSummary`에 `has_code`가 없다 | 부록 B: `place`, `has_code`. 같은 바이트의 두 자리는 팩 하나다(설계 4). 코드가 있는 팩은 레지스트리에 없다(OD-4 (b)) |
| 5 | 상태 `ProductUnverified`(`product_unverified`)를 더했다. 2단계의 적재기는 `Enabled`를 주지 않는다 | 계획 계약 26 "States": 이름은 저자가 정한다(OD-46). G 계획 B-4 (b): 상태를 주지 않은 팩은 결코 `Enabled`가 아니다 |
| 6 | 인자는 `CommandParam` 대신 계약 24의 `Param`을 그대로 쓴다. `ParamKind`가 없다 | 부록 B: `CommandParam`, `ParamKind::Role`. `ValueType::Role`이 계약 14에 생겨서 같은 것이 둘이 된다(AGENTS 10) |
| 7 | `CommandDef`에 `typical`, `poll_period`, `pair`를 더했고 `examples`, `needs_features`, `sim`을 두지 않았다. `CommandKind`에 `Keyword`(계약 27 행 b가 더했다, 25절), `Code`가 없고 `Member`에 `vendor`가 없다. `CommandOrigin`에 `Product`가 없다 | 부록 B D-4.1. 설계 5장의 "전형 지연과 주기", "보유와 해제". 빠진 것은 원천이 없거나 열린 결정이다(23.9절) |
| 8 | `RegistryProblem`: `Place`, `Pack`, `PackHasCode`, `PackPinUnsatisfied`, `TypePinUnsatisfied`, `Unit(UnitProblem)`, `CallTooDeep`, `PlaceNotRead`를 더했고 `UnitConflict`, `PackAmbiguous`, `PinUnsatisfied`, `PackInvalid`가 없다 | 부록 B의 여덟 갈래. 단위의 문제는 `hbs_schema`의 `UnitProblem` 하나로 적는다. 계획: "depth as its own problem" |
| 9 | 멤버 명령은 `new`의 레지스트리에도 있고, 레지스트리가 만들 때 타입에서 만든다(`member_commands`는 진짜다) | 부록 B: `build` 때 만든다, 골격. 순수한 사상이고 골격 통로가 없으며(`Vec`), 1단계 fixture 레지스트리도 같은 명령을 가져야 계획과 엔진의 시험이 한 모양을 본다 |
| 10 | `search`는 진짜다. id 필드는 이름만 보고 major는 보지 않는다. "마디 시작"은 `.`이나 `_` 바로 뒤에서 질의가 이어 나오는 것이다 | 부록 B: 골격(OD-D-38). 규칙이 다 적혀 있고 `Vec`에는 골격 통로가 없다 |
| 11 | `MAX_CALL_DEPTH`는 8이다 | 계획: 코드 상수. 프로필 사슬의 한도(8)와 같은 크기다 |
| 12 | `command(name)`은 고정된 타입의 멤버 명령에서 고정한 major만 센다 | 부록 B는 `lookup`에만 고정을 적었다 |
| 13 | id의 차례는 이름의 바이트, 그다음 major다 | 부록 B: "sorted by id bytes". 글의 바이트로는 `x@10`이 `x@9`보다 앞선다 |
| 14 | 손 조각 fixture 둘의 기대 레지스트리에서 받지 않은 단위를 쓰는 타입은 `unit-unknown` 하나만 받는다(23.4절 6) | 계획: "a type that uses the refused unit gets a problem instead of a decoded value". 지적의 모양은 적지 않았다 |
| 15 | 2단계 std 레지스트리 fixture의 이름은 `std_registry()`, `std_snapshot()`이다. `parts_std()`, `registry_conflict()`, `parts_pinned()`는 두지 않았다 | 부록 B D-4.5. `registry_std()`는 1단계 시험이 쓰는 이름이다. std 파일 여섯의 트리를 손으로 짓는 것은 S2-N6의 몫이다(OD-D-16 (a)). 한 크레이트 안에서 닫히는 사례는 물결의 몫이다(W-6) |
| 16 | `group_command`은 마디 `&hbs_script::Node`를 받고 `Result<CommandDef, GroupCommandError>`를 준다. 갈래는 `NotAGroup`(준 마디가 `group` 줄이 아니다)과 골격의 `NotInThisStage`다(골격은 S2-N6이 없앴다) | 부록 B: `group_command(id, group: &hbs_script::Group, ..) -> CommandDef`. `hbs_script`에는 `Group` 타입이 없고 `group` 줄은 `Node`다(계약 22). 그러면 `group` 줄이 아닌 마디에 줄 답이 필요하다. 골격 답도 `CommandDef`로는 지을 수 없다(지어낸 정의가 된다) |
| 17 | `units_of`는 차원을 빌려 받는다(`&Dimension`) | 부록 B: `units_of(&self, dimension: Dimension)`. 찾기만 하는 함수라 값을 가져갈 까닭이 없다. 답은 같다 |
| 18 | 같은 id는 코드와 다이제스트로 빼기 전에 묶는다(23.4절의 2). 코드가 있거나 파일을 다 읽지 못한 쪽이 있어도 두 자리의 다른 내용은 충돌이다 | 설계 4장: "두 위치에 같은 id가 다른 내용으로 있으면 충돌로 보고한다". 23.9절: 아무것도 말없이 이기지 않는다(꾸러미 S2-C2 수정 회차의 F21) |
| 19 | 다이제스트가 없는 조각은 고르지 않고 `packs()`에 없다. 따로 된 문제 없이 그 조각의 `Missing`이나 `Unreadable`이 말한다(23.4절의 3) | 계획 계약 26은 그 조각을 말하지 않았다. `PackEntry::digest`와 내용 다이제스트의 줄에는 값이 있어야 하고, 지어내지 않는다(꾸러미 S2-C2 수정 회차의 F3) |
| 20 | `twin = "none"`의 규칙은 `TwinNoneOutsideProduct`이고 그 타입은 레지스트리에 없다. 2단계의 제품 팩은 `places`에 `Product`가 있는 팩이다 | 계약 24가 이 계약에 넘겼다(16.11절, 22절 16행). 부록 B D-3.2: 제품 팩만. 2단계에는 상태 `Product`가 생기지 않는다(23.3절, 꾸러미 S2-C2 수정 회차의 F4) |
| 21 | 그룹 명령 파일: 이름이 id의 마지막 조각인 `group` 줄이 정확히 하나여야 하고, 아니면 `GroupNotDefinedOnce`. 심각도 `error`인 진단이 있는 파일에서는 명령을 만들지 않는다 | 계획: 팩의 `[[command]]`가 그룹 하나를 가리킨다. 없거나 여럿일 때와 진단이 있을 때는 적지 않았다(꾸러미 S2-C2 수정 회차의 F22) |
| 22 | 꼴이 틀린 `[unit.<기호>]`는 복호의 지적이고 `with_units`에 넘기지 않는다. 꼴이 맞고 `with_units`가 받지 않은 선언은 `Unit` 하나이고 복호는 그 표에 지적을 더하지 않는다. 매니페스트가 없는 조각의 문제는 id가 있는 팩들 앞에 조각의 차례로 둔다 | 계획 3.2절은 단위 문제와 복호를 나누지 않았다(꾸러미 S2-C2 수정 회차의 F22) |
| 23 | `PartProblem`에 `NotListed`가 없다 | 행 f는 나열되지 않은 `[[type]]`·`[[command]]` 파일의 갈래를 두었다. 그런 매니페스트는 복호가 `file-not-listed`로 거부해 조각의 `manifest`가 `None`이므로 그 갈래에 닿는 입력이 없다(`hbs_bench.md` 24절, `hbs_files.md` 29.1절, 꾸러미 S2-C2 수정 회차의 F24) |
| 24 | `PlaceProblem`에 `FolderName`이 없다 | 행 f는 발견의 `DiscoveryProblem::FolderName`을 옮기는 갈래를 두었다. 발견에서 그 갈래가 없어졌다: 폴더 이름과 다른 `id`는 매니페스트 복호의 `name-mismatch`이고 그 팩의 `Manifest { diagnostics }`다(`hbs_files.md` 19절, 29.1절의 2, 꾸러미 S2-C2 수정 회차의 F1) |
| 25 | (계약 변경 S2-C4) 파일의 내용에 대한 `PartProblem`은 그 파일의 바이트를 싣는다: `Manifest`, `NotToml`, `Findings`는 `text: String`, `NotText`는 `valid_up_to: usize`와 `bytes: Vec<u8>`. `TypeFilePart`는 `text`를 싣는다. `build`는 `Findings`에 그 타입 파일이나 명령 파일의 글을 싣는다. `NotText`는 명령 파일만이 아니라 매니페스트와 타입 파일의 UTF-8이 아닌 바이트에도 쓴다. 바이트는 `RegistryProblem::Pack`과 함께 레지스트리에 남는다. 발췌는 부르는 쪽이 `hbs_files::excerpt`로 짓는다(`hbs_files.md` 16.1절) | 꾸러미 S2-C 결정 25절의 F1: 길 (a), 조각이 매니페스트와 타입 파일의 바이트를 싣는다. 부록 B D-2.3: "findings stay attached to their file with its bytes". 이 크레이트는 `Excerpt`를 이름 짓지 못한다. 바이트를 조각에만 두면 `build` 뒤의 문제에 없어 레지스트리만 가진 쪽(뷰, 명령줄)이 발췌를 짓지 못한다. 그래서 문제가 바이트를 싣고, 문제가 없는 매니페스트의 바이트는 싣지 않는다(쓰는 곳이 없다) |
| 26 | (계약 변경 S2-C4) `group_command`는 마디를 읽은 문서(`&TextDocument`)를 받고, 줄 번호는 그 문서의 줄 번호다. 마디의 줄이 그 문서의 줄이 아니면 `NotInDocument`다 | 꾸러미 S2-C 결정 28절의 2: 부른 쪽이 23.6절의 1부터 센 줄 번호를 얻는다(문서를 받거나 줄 id를 돌려준다). 문서를 받으면 `Effects`의 모양(`NotDerivable { lines: Vec<u32> }`)이 `build`와 같이 남는다. 줄 id를 돌려주면 `Effects`가 둘로 갈린다 |
| 27 | (계약 변경 S2-C4) `GroupCommandError::Param { line, diagnostic }`: 값이 없는 범위·기본값과 타입이 아닌 타입 낱말의 `param` 줄. `NotAGroup`은 `group` 줄이 아닌 마디만이다. 지적은 `Box<Diagnostic>`이다 | 꾸러미 S2-C 결정 28절의 3. 지적은 `build`가 그 명령 파일의 `Findings`에 넣는 것과 같은 `Diagnostic`(종류, 층, 심각도, 범위, 글)이다. 상자가 없으면 오류가 400바이트를 넘어 clippy `result_large_err`, `large_enum_variant`에 걸린다(`hbs_files.md` 28절의 1과 같은 까닭) |

### 23.13 실행의 팩 단위 선언 (`pack_units`, 꾸러미 S2-C3 행 j0)

꾸러미 S2-C 결정 34절의 6이다(`hbs_sim.md` 27절 Q1의 길 (b), `hbs_cli.md` 20.16절의 3). 기록 머리의 `units`와 시뮬레이터의 `units` 입력이 같은 목록을 쓰도록 레지스트리가 그 목록을 내준다.

- **`pack_units()`(진짜).** 23.4절 5에서 `product_units.with_units`에 넘긴 선언 전부이고, 선언마다 그것을 선언한 팩의 id와 함께다. 차례는 넘긴 차례(팩 id 차례, 그 안에서 매니페스트의 타입 파일 차례, 파일 안의 `[unit.<기호>]` 차례)다. `with_units`가 받지 않은 선언도 든다: 그 문제는 `RegistryProblem::Unit`이 말하고, 같은 목록을 다시 `with_units`에 주면 같은 문제와 같은 표가 나온다. 꼴이 틀려 넘기지 않은 선언(23.4절 5)은 들지 않는다. 고르지 않은 팩의 선언도 들지 않는다. `new`의 레지스트리와 단위를 선언한 고른 팩이 없는 레지스트리는 빈 목록이다.
- **같은 표.** 제품 표에 이 목록을 팩마다 한 항목(목록이 처음 든 차례)으로 `with_units`에 한 번 주면 `units()`와 같은 표다: 23.4절 5가 같은 선언을 같은 차례로 넘겼기 때문이다(한 팩의 선언은 목록에서 이어져 있다). 그것을 짓는 함수는 `hbs_wire::record::pack_unit_table`이고, 기록 머리(`unit_table`)와 시뮬레이터(`hbs_sim.md` 19.1절의 3)가 그것으로 짓는다(`hbs_wire.md` 19.2절).
- **본문.** `build`(S2-N6의 본문)는 23.4절 5에서 `with_units`에 넘긴 팩마다의 선언 목록을 그 차례로 펼쳐 싣는다(꾸러미 S2-C3m, 3b 병합). 선언이 없는 고른 팩은 목록에 아무것도 더하지 않는다. 23.10절의 손으로 지은 레지스트리는 `build`가 같은 조각에서 낼 목록을 싣는다: `registry_two_dimensions()`는 `(alpha, rpm)`, `(beta, bpm)`, `registry_unit_conflict()`는 받지 않은 두 선언 `(alpha, rpm)`, `(beta, rpm)`, `registry_demo()`는 `(demo, rpm)`이다. 그 밖의 fixture 레지스트리(`std_registry()`: std 파일은 단위를 선언하지 않는다, 1단계의 레지스트리)는 빈 목록이다.
- 시험: `src/registry.rs`의 단위 시험(지은 레지스트리가 준 선언을 팩과 함께 그 차례로 준다, `new`의 레지스트리와 조각이 없는 `build`는 빈 목록). `tests/packs/`와 `tests/build/`는 `build`의 레지스트리를 fixture와 `==`로 견주므로 이 목록도 견준다. `tests/packs/`의 `the_pack_units_are_the_declarations_given_to_with_units`: 세 fixture의 목록이 손으로 적은 선언과 같고, 그 목록을 팩마다 한 항목으로 제품 표의 `with_units`에 주면 `units()`와 같은 표와 `RegistryProblem::Unit`과 같은 문제가 나온다. 이 크레이트는 `hbs_wire`를 모르므로 시험이 `pack_unit_table`의 묶음(팩마다 한 항목, 처음 든 차례)을 손으로 한다.

### 23.14 사용자 팩 자리와 링크한 폴더 (계약 변경 S3-CS 행 CS-b)

3단계에 사용자 자리 `%LOCALAPPDATA%\hbstudio\packs\<id>\<version>\`가 레지스트리에 든다(ADR 0032 H, N 계획 OD-12 (a), 설계 4장 "위치"). 자리를 찾고 읽는 것은 적재기다(`hbs_files.md` 19절, 29.1절). 이 절은 조각과 문제와 `build`의 몫이다.

- **조각.** 사용자 자리의 조각은 프로젝트가 `[pack]`으로 고정한 id의 팩뿐이다: 적재기는 그 id의 폴더를 id로 찾는다(`hbs_files.md` 19절, 수정 회차). `folder`는 그 자리 안의 두 폴더 `<id>\<version>`이다. 판은 매니페스트의 `version`이고 판 폴더의 이름에서 읽지 않는다(AGENTS 2의 1). `pin`은 그 고정이 매니페스트의 판에 맞는지다(`Fits`, `Unfit`).
- **고정하지 않은 사용자 팩.** 조각이 아니고 판 폴더마다 `PlaceProblem::NotPinned { place: User, folder: "<id>\<version>" }` 하나다(고정하지 않은 자리의 링크는 `Linked`, 읽지 못한 항목은 `Unreadable`). 레지스트리에도 그 내용 다이제스트에도 들지 않는다: 레지스트리는 이 PC에 놓인 고정하지 않은 사용자 팩에 기대지 않는다. 그 폴더는 들여다보지 않는다: 매니페스트도 나열된 파일도 읽지 않는다. 그런 항목이 적재기의 한도보다 많으면 하나씩 들지 않고 `PlaceProblem::NotPinnedTooMany { place: User, limit }` 하나다(수정 회차, 검토 F3·F4). 고정한 팩은 그것에 상관없이 그대로다.
- **판 고르기**(23.4절 2). 고정이 맞는 판 하나를 고르고, 둘 이상이 맞으면(`^0` 같은 요구) 고르지 않는다: `PackPinAmbiguous { id, versions }`(조각의 차례로 판). 첫 일치도, 가장 높은 판도 고르지 않는다(FB-8). 같은 id가 사용자 자리와 다른 자리에 같은 바이트로 있으면 팩 하나이고 `places`가 둘이다. 다른 바이트면 `PackConflict`이고 어느 쪽도 고르지 않는다.
- **판을 알 수 없는 고정**(수정 회차, 검토 C4, 꾸러미 S3-C 결정 20절, fail-closed). 적재기는 고정한 id마다 사용자 자리에서 판을 읽지 못한 폴더가 있으면 `PlaceProblem::PinFitUnknown { place: User, id, folders }`(그 폴더의 자리 안 이름, 이름 차례) 하나를 `RegistryParts::problems`에 준다(발견의 문제 다음, id 차례). 판을 읽지 못한 폴더는: 매니페스트를 읽지 못하거나 복호하지 못한 판(조각의 `manifest`가 `None`), 매니페스트가 없거나 링크이거나 너무 큰 판 폴더, 링크이거나 읽지 못한 항목, 링크이거나 나열하지 못한 id 폴더(`<id>`), 그리고 자리 자체가 링크이거나 한도를 넘었을 때의 모든 고정한 id(`hbs_files.md` 19절, 29.1절의 5). 그 고정은 그 폴더에 맞는지 모르는 값이다. 그래서 `build`는 그 id의 어느 조각도 고르지 않고 그 id의 다른 고정 문제를 내지 않는다(23.4절 2): 그 장소 문제가 줄 하나로 말한다. 깨진 판을 후보에서 말없이 빼면, 고치기 전에는 어느 판이 쓰일지 사용자가 보지 못한 채 정해진다(예: 고정 `^0`, `demo\0.1.0`은 정상이고 `demo\0.2.0`의 매니페스트가 TOML이 아니면 0.1.0을 고르지 않는다. 고치면 답은 `PackPinAmbiguous`다).
- **링크.** 자리 안의 링크(junction, 심볼릭 링크)는 따라가지 않고 `PlaceProblem::Linked { place, folder }` 하나다(꾸러미 S2-C 결정 55절의 2). `folder`는 그 자리 안의 이름이다(`<id>`, `<id>\pack.toml`, 사용자 자리에서는 `<id>\<version>`과 `<id>\<version>\pack.toml`도. 자리의 폴더 자체가 링크이면 빈 글). 팩 폴더 안에서 나열된 파일의 경로에 놓인 링크는 그 팩의 `PartProblem::Linked { file }`이고 그 파일은 읽지 않는다(그 팩은 다이제스트가 없다, 23.4절 3). 수정 회차(검토 F2)가 자리의 폴더 자체, `pack.toml`, 나열된 파일의 경로를 더했다.
- **안 읽은 자리.** 적재기가 사용자 자리를 받지 않으면(`PackPlaces::user`가 `None`) `not_read`가 `[User]`이고 `PlaceNotRead { User }` 하나다. S3-GW2 전의 앱이 그렇다(꾸러미 S3-C 결정 6절의 3). 명령줄(`hbs.exe`)은 언제나 그 자리를 받는다(`hbs_cli.md` 4절): 그 자리를 알 수 없으면 아무것도 읽기 전에 종료 2로 멈춘다(8.5절). 그래서 1·2단계 기준(사용자 팩이 없는 PC의 답)에는 이 문제와 기록 머리의 `not_read` 항목이 없다.
- **차례.** `NotPinned`, `NotPinnedTooMany`, `PinFitUnknown`은 `Place`의 하나이고 적재기가 준 차례(발견의 차례: 사용자 자리의 고정한 쪽의 문제 다음, 경로 차례. `PinFitUnknown`은 발견의 문제 다음, id 차례)다. `PackPinAmbiguous`는 그 id의 자리에서 `PackPinUnsatisfied`의 자리에 든다(23.4절의 차례 3).

**표면의 바뀜(W-3, 이름으로).** `PlaceProblem`에 `Linked`, `NotPinned`(`#[non_exhaustive]`가 아니다. 이 크레이트 밖에서 빠짐없이 `match`하는 곳은 `hbs_cli`의 `src/load_text.rs` 하나이고 같은 꾸러미가 맞췄다), `RegistryProblem`에 `PackPinAmbiguous`(`#[non_exhaustive]`). 수정 회차: `PlaceProblem::{NotPinnedTooMany, PinFitUnknown}`, `PartProblem::Linked`(`#[non_exhaustive]`가 아닌 열거. 빠짐없이 `match`하는 곳은 `hbs_cli`의 `src/load_text.rs`와 `hbs_files`의 시험 `tests/registry_load`이고 같은 회차가 맞췄다). `RegistryParts`와 `PackPart`의 필드는 바꾸지 않았다: 범위 밖의 `hbs_plan` 시험(`tests/preflight`)이 두 리터럴을 짓는다. 그래서 판을 알 수 없는 고정은 새 필드가 아니라 장소 문제로 `build`에 닿는다. 명령줄의 글은 `hbs_cli.md` 20.9절이다. 앱의 글은 G 행 b1, b2의 것이다(지금은 `hbs_workspace`가 이 문제를 받지 않는다: 앱은 사용자 자리를 읽지 않는다).

**시험.** `tests/build`의 `in_the_user_place_the_pin_chooses_the_version`(고른 판, 고르지 않은 판의 항목, 다른 자리의 같은 바이트, 둘이 맞는 고정), `a_pin_whose_fit_is_not_known_selects_no_part_of_its_id`(수정 회차: `PinFitUnknown`이 이름 지은 id는 맞는 사용자 판도 다른 자리의 같은 바이트도 고르지 않고 그 장소 문제 하나만 보인다, 판을 알 수 없는 폴더만 있는 고정은 `PackPinUnsatisfied`가 아니고 두 판이 맞아도 `PackPinAmbiguous`가 아니다). 적재기와 함께 보는 사례는 `hbs_files`의 `tests/user_place`와 `tests/discovery`다.

**보장.** 고르기는 고정과 바이트로만 한다: 판의 높낮이, 폴더 이름, 자리의 차례로 고르지 않는다. 고정하지 않은 사용자 팩은 레지스트리의 어떤 값(팩, 타입, 명령, 내용 다이제스트)에도 들지 않고 문제로만 보인다. 몇 개가 있든 그렇다. 판을 읽지 못한 고정한 폴더가 있는 id는 아무것도 고르지 않는다.

**호출자가 가정하면 안 되는 것.** 사용자 자리의 팩이 허용되었다(상태는 부르는 쪽이 `states`로 준다. 지금은 `NotEnabled`다). `PlaceNotRead { User }`가 없으면 사용자 팩이 있다. 판 폴더의 이름이 그 판이다.

## 24. 구현 꾸러미 S2-N6이 정한 읽기

계약이 고를 자리를 남긴 곳에서 S2-N6이 구현하며 고른 읽기다(꾸러미 S2-C 결정 17절). 주도 세션의 확인을 기다린다. 4와 15의 두 자리는 계약의 글로는 정할 수 없어 주도 세션에 요청했다(꾸러미 S2-N6 보고).

| # | 읽기 | 계약이 말한 것 |
|---|---|---|
| 1 | 타입 파일의 조건(`safe.confirm`, 쌍둥이 읽기와 쌍둥이 규칙의 `when`): 왼쪽은 맨 이름(아니면 `operand-not-allowed`), 시험은 비교나 범위, 값은 수, 양, 낱말, 접두어 정수, 글, 바이트다. 쌍둥이의 조건은 오른쪽에 필드 없는 `$<이름>`도 받는다. 그 밖의 시험(원천만 쓴 조건, `contains`, `matches`)과 값(원문, 허용 오차, `$dut.…`, `$<이름>.<필드>`, `safe.confirm`의 `$`)은 `value-type`이고 범위는 문자열 전체다 | 4.4절의 "1단계의 꼴이 아닌 조건은 `not-supported-yet`"을 16.11절이 없앴다. 16.6절: 쌍둥이 조건은 4.4절 그대로이고 오른쪽에 `$<이름>`을 쓸 수 있다. 16.6절의 리터럴 3과 `hbs_sim.md` 7.3절은 정수와 글의 값을 받는다 |
| 2 | 1단계의 `not-supported-yet` 자리의 새 답: `group`은 그룹으로 읽는다. 참거짓이 아닌 `per_channel`은 `value-type`(22절 21행). `class = "event"`는 사건으로 읽는다(사건에 쓴 레벨의 키는 `key-unknown`). 4.3절 밖의 인자 타입 낱말은 16.4절의 타입이다. 조건은 1이다 | 20절, 16.11절. 1단계 시험의 기대를 고친 자리와 근거는 꾸러미 S2-N6의 보고에 있다 |
| 3 | 리터럴과 식의 자리(`state`, `input`, `otherwise`, `set`, `value`, `fields`, `put`, `emit`의 필드, `after`)는 TOML 참거짓과 정수를 받는다(`Value::Bool`, `Value::Int`). 4.2절의 TOML 열(문자열)보다 16.6절의 1이 앞선다 | 16.6절의 리터럴 1. 4.2절 표의 "TOML" 열 |
| 4 | 읽기의 필드에 놓이는 식(`emit`의 필드, 쌍둥이 읽기의 `value`와 `fields`)에서, 그 필드가 열거(`values`)를 선언했으면 그 낱말인 글은 같은 이름의 변수보다 먼저 그 낱말이다. 그 밖은 16.6절의 식 그대로다 | 16.6절의 식은 변수(4)가 리터럴(5)보다 먼저다. 그대로 읽으면 std `supply`의 트립 규칙 `cause = "ocp"`가 상태 변수 `ocp`가 되어 fixture(`literal_word("ocp")`)와 다르다. 16.6절의 리터럴 5(선언된 타입이 있는 자리는 그 타입으로 읽는다)를 필드의 자리에 넓혀 읽었다. 계약 변경 S2-C4가 16.6절의 규칙("열거 필드의 낱말")으로 적었다(22절 26행) |
| 5 | 안전 표의 꼴은 `verb`, `confirm`, `position`, `default` 가운데 먼저 쓰인 키가 정한다. 넷 다 없으면 고정 꼴이고 `verb`와 `confirm`이 `key-missing`이다(1단계 답 그대로). 다른 꼴의 키는 저마다 `key-conflict`이고 그 값도 읽는다. 빈 `position`은 `value-type`이다. `position`이 없으면 `default`를 위치에 대어 보지 않는다 | 16.5절: 위치 꼴의 `position`은 하나 이상, `verb`, `confirm`이 `position`과 한 표에 있으면 뒤의 것이 `key-conflict` |
| 6 | `timed_by`: `blocks`에 없으면 `key-missing`, `timing`이 없거나 `immediate`, `uninterruptible`이면 받지 않는 키(`key-unknown`). "시간 인자"는 `type = "duration"`인 인자다. `timing`의 값에 지적이 있으면 대어 보지 않는다 | 16.4절: `blocks`에 필수, `device_timed`에 선택, 나머지에는 없다 |
| 7 | 읽기: `from`, `extract`는 사건의 키다(레벨에 쓰면 `key-unknown`). 파생 읽기의 `unit`, `values`, `type`, `field`는 차례와 상관없이 저마다 `key-conflict`이고 그 값도 읽는다. 필드가 하나인 사건과 레벨의 `default_field`는 받지 않는 키, 파생 사건의 것은 `field-unknown`이다. `not_known`은 남은 값 키가 `values`일 때만 받고, 다른 값 키면 `key-unknown`이다. 읽기와 필드의 `type`은 양과 열거가 아닌 타입이다(양과 열거는 `value-type`) | 16.5절의 읽기 표("그 밖의 타입", "필드가 여럿인 사건에 예", "`values`가 있을 때만", "파생 읽기에는 넷 다 없다") |
| 8 | 인자: `primary-conflict`의 범위는 뒤의 `primary = true`의 값이다. 같은 값 타입은 지적이 없는 타입끼리만 견준다. `range`는 `" .. "`가 정확히 한 번 든 글이고, 순서가 있는 타입(양, 정수, 주소)에만 쓴다(그 밖은 `value-type`). 두 끝이 견주어지지 않으면 `value-type`이다. 타입에 지적이 있으면 `default`와 `range`를 읽지 않는다 | 16.5절, 16.11절 |
| 9 | 선언된 타입으로 읽는 리터럴(`default`, `range`의 끝): 참거짓은 TOML 참거짓이나 `true`·`false`, 정수는 TOML 정수나 접두어 정수나 소수 없는 십진수, 주소는 그 가운데 0부터 `u64::MAX`, 양은 그 차원의 양, 글은 `"…"`, 바이트는 `hex"…"`, 경로와 이미지는 `'…'`(`Value::Path`), 열거는 그 낱말이다. 역할과 단위 기호의 리터럴은 없다(`value-type`) | 16.6절의 리터럴 5. `hbs_schema.md` 6절(경로는 `'원문'`). `Value::Unit`은 아직 없다(16.6절의 끝) |
| 10 | 열거 타입 낱말 `(a\|b)`: 이름이 아닌 낱말은 `name-invalid`, 두 번 나온 낱말은 `member-duplicate`, `()`는 `value-type`이다. 범위는 값 전체 | 16.4절: 낱말은 이름이고 하나 이상, 겹치지 않는다 |
| 11 | 식: `<식> & <식>`은 처음의 `" & "`에서 나눈다. 표 찾기의 열쇠는 16.6절의 3~5(인자, 변수, 리터럴)다: 표 안의 표 찾기는 받지 않아서 식을 읽는 깊이가 글 길이에 기대지 않는다. 식 하나에 지적은 하나이고, 둘이면 5.1절 원칙 2의 차례(이름의 꼴, 값의 꼴, 참조)로 앞의 것이다 | 16.6절의 식 1~5 |
| 12 | `emit`의 키는 파생이 아닌 사건 읽기다(파생 읽기는 쌍둥이 멤버가 아니다, 부록 B D-3.5의 7). 문자열 값의 필드는 그 사건의 필드 하나, 또는 `default_field`다 | 16.6절의 사건 |
| 13 | `twin-incomplete`는 이름이 풀리는 안전 동작, 확인 읽기, `requires_fresh`·`confirmed_by` 읽기만 본다. 빠진 항목을 모두 든 지적 하나다 | 16.9절 |
| 14 | `pair-incomplete`: 동작의 목록이나 `pair` 값 가운데 모르는 것이 있으면 쌍을 보지 않는다. 안전 상태를 모르면 동작의 수만 본다 | 16.3절, 5.1절 원칙 3 |
| 15 | (S2-N6) `group_command`가 받는 마디에는 문서가 없어서, `NotDerivable`의 줄 번호는 그룹 마디를 1로 두고 그 아래 마디 줄을 차례로 센 번호였다. 계약 변경 S2-C4가 `group_command`에 문서를 주어 파일의 줄 번호가 되었다(23.6절, 23.12절 26행) | 23.6절: "1부터 센 줄 번호". 23.1절의 시그니처에는 문서가 없었다 |
| 16 | 그룹의 `param` 줄: 낱말 하나는 4.3절과 16.4절의 타입 낱말, `registry.units()`의 차원 낱말, 그 밖은 타입 이름(`Role`)이다. 점이 든 이름은 팩 차원이면 양, 아니면 타입 이름이다. 범위와 기본값은 그 타입으로 읽는다: 양은 레지스트리 표의 단위, 소수 없는 수는 정수(주소), `true`·`false`는 참거짓, 접두어 정수, 글, `'…'`(경로), 바이트. 값이 없는 꼴(참조, 허용 오차, 단위 없는 양, 표에 없는 단위)은 정의가 없다: `build`에서는 그 명령 파일의 `Findings`에 이 크레이트의 지적(`unit-unknown`, `value-type`) 하나가 들고 명령이 없다. `group_command`는 S2-N6에서 `NotAGroup`이었고, 계약 변경 S2-C4가 그 줄과 지적을 실은 갈래 `Param`을 더했다(23.6절, 23.12절 27행) | 23.6절: "범위, 기본값". 값이 없을 때를 정하지 않았다 |
| 17 | 그룹의 줄: `<역할>.<동작>`은 역할 인자의 타입의 동작이어야 한다(읽기, 벤더 동작은 풀리지 않는 줄). 깨진 줄과 해석하지 않은 줄도 풀리지 않는 줄이다. 그 밖의 줄(창, 판정, `let`, 반복의 머리)은 효과를 더하지 않고 그 아래 줄을 본다. `call`은 레지스트리의 명령(고정을 따른다)이나 같은 `build`의 팩 그룹 하나를 가리켜야 한다. 둘 이상이면 풀리지 않는다 | 23.6절 |
| 18 | 깊이: 그룹의 깊이는 그룹을 부르지 않으면 0, 아니면 1 더하기 부른 그룹의 가장 큰 깊이다. 깊이가 `MAX_CALL_DEPTH`를 넘는 첫 그룹이 `CallTooDeep`이고, 그것을 부르는 그룹은 풀리지 않는 줄로 `NotDerivable`이다(지적을 되풀이하지 않는다). 되부름은 순환마다 한 번, 먼저 유도하는 그룹부터 적는다. `group_command`의 `call`은 레지스트리 명령의 효과를 한 번 쓴다(그 명령의 깊이는 레지스트리가 이미 보았다) | 23.6절 |
| 19 | `build`: 같은 id의 팩 항목은 판을 수로 견준 차례(`major.minor.patch`가 아니면 바이트), 같은 판이면 자리 차례다. `DuplicateType`과 `DuplicateCommand`의 `packs`는 입력 차례이고 겹치지 않는다. 그룹과 id가 같은 멤버 명령도 빠진다. 꼴이 맞는 단위 선언은 키가 정확히 둘인 표다 | 23.2절, 23.4절 |
| 20 | `unit-foreign`의 "제품 단위"는 `UnitTable::product()`의 철자다. 뿌리의 `unit`이 표가 아니면 보지 않는다. 필드의 `unit`과 모든 양(시간, 리터럴, 기본값과 범위, 정격)에서 본다 | 16.7절 |

## 25. 계약 27 행 b: 엔진 키워드의 정의 (꾸러미 S2-CGb3)

계약 27 행 b(꾸러미 S2-CGb3)가 이 크레이트에 더한 것이다. 근거: 꾸러미 S2-C 결정 23절의 14와 37절(글은 계약 행이 설계에서 옮겨 쓰고 주도 세션이 받을 때 본다), 부록 B(`part-data.md`)의 OD-D-39 (a)(이 크레이트의 상수 표, `hbs_script::Keyword`가 열쇠, 제목과 도움말만, 인자는 모형하지 않는다), 설계 5장(키워드도 명령의 한 종류다), 6.2절(키워드와 그 차례), 6.4절, 6.6절, 6.7절, 6.8절(키워드마다의 뜻), 결정 O7(한국어 도움말, 영어 키워드).

```rust
#[non_exhaustive] pub enum CommandKind { Member { .. }, Group, Keyword(hbs_script::Keyword) }   // Keyword를 더했다
pub struct KeywordEntry { pub keyword: Keyword, pub title: &'static str, pub help: &'static str }   // + Copy
pub const KEYWORD_ENTRIES: [KeywordEntry; 31];                                     // 진짜. 아래 표
pub fn keyword_entry(keyword: Keyword) -> &'static KeywordEntry;                   // 진짜
```

- `KEYWORD_ENTRIES`는 줄 머리 키워드 34개(SLOT-N1 전에는 31개, P3-N1 전에는 33개: P3-N1이 `start` 뒤에 `update`를 더했다)마다 한 줄이고, 설계 6.2절의 차례(`hbs_script::Keyword`의 차례)다. `keyword_entry(k)`는 그 키워드의 줄이다. 모든 키워드에 줄이 있다(빠짐없는 `match`). 끝의 둘 `ask`, `operator`는 사람의 줄의 머리 키워드이고 FX-ASK2가 더했다(그 전에는 `hbs_script::PersonKeyword`로 따로 있었고, FX-ASK2가 그것을 지웠다). 영어 글(`words_in`)도 같은 차례로 있다.
- 제목과 도움말은 아래 표의 글 그대로다. 글은 설계의 문장에서 옮겼고 새 뜻을 짓지 않았다. 도움말에 든 다른 키워드의 철자(`call`, `for each`, `on fail stop` 같은 것)는 그 키워드 그대로다(O7).
- 키워드는 레지스트리의 내용이 아니다(OD-D-39 (a)): `Registry::commands()`, `command`, `search`에 키워드는 없고, `build`와 `new`는 `CommandKind::Keyword`인 명령을 짓지 않는다. 2단계에 이 갈래로 짓는 `CommandDef`는 없다: 키워드에는 인자 표가 없고(문법은 계약 22) 효과와 출처를 설계가 적지 않았다. 표를 쓰는 곳은 완성의 키워드 후보다(`hbs_plan.md` 8절: 후보의 도움말).
- 줄 안의 정해진 자리에 오는 낱말(`until`, `timeout`, `each`, `as`, `full`, `fail` 같은 것, 설계 6.2절)은 줄 머리 키워드가 아니고 이 표에 없다.

| 키워드 | 제목 | 도움말 | 설계 |
|---|---|---|---|
| `hbt` | 형식 판 | 파일의 첫 줄에 HBT 형식의 판을 적는다. 없으면 1이다 | 6.2 |
| `uses` | 역할 선언 | 이 파일이 쓰는 역할의 타입과 이름을 적는다 | 6.1, 6.4 |
| `import` | 그룹 들여오기 | 다른 파일의 그룹만 들여온다. 테스트는 들여오지 않는다 | 6.8 |
| `group` | 그룹 | 인자를 받는 줄 묶음을 정의한다. call로 부르면 그 자리에 펼친다 | 6.4, 6.6, 6.8 |
| `param` | 그룹 인자 | 그룹이 받는 인자의 이름과 타입을 적는다 | 6.4, 6.8 |
| `test` | 테스트 | 테스트 하나를 시작한다. 뒤는 줄 끝까지 그대로 제목이다 | 6.2, 6.4 |
| `about` | 설명 | 뒤는 줄 끝까지 그대로 설명이다. 여러 줄로 반복해 쓸 수 있다 | 6.2 |
| `id` | 테스트 id | 제목을 바꿔도 이력을 잇는 테스트의 이름이다 | 6.7 |
| `tags` | 태그 | 실행 선택과 탐색기 거르기에 쓰는 이름들이다 | 6.7 |
| `duts` | 해당 DUT 프로필 | 이 테스트가 해당하는 DUT 프로필의 목록이다. 실행의 프로필이 목록에 없으면 건너뛴다 | 6.7 |
| `needs` | 필요한 기능 | 이 테스트에 필요한 기능 표지다. 없으면 건너뛴다 | 6.7 |
| `on` | 실패 뒤 | on fail stop이나 on fail continue로 실패 뒤에 다음 step을 돌지 정한다 | 6.4, 6.7 |
| `watch` | 감시 | setup 뒤부터 teardown 전까지 배경에서 조건을 본다 | 6.6 |
| `setup` | 준비 | 준비 줄들이다. 여기서 실패하면 오류(준비 실패)다 | 6.1, 6.6 |
| `teardown` | 정리 | 정리 줄들이다. 앞이 실패해도 돈다 | 6.1, 6.7 |
| `step` | 단계 | 본문의 줄을 묶는다. step 안에 step은 쓰지 않는다 | 6.4 |
| `slot` | 슬롯 | step의 첫 줄에 쓴다. 아래 판정 줄은 슬롯 안에서 판정하고 step은 슬롯의 끝까지 간다 | 6.4, 6.5, 6.6 |
| `within` | 창 | 붙은 줄에서 세는 판정 구간을 연다 | 6.5, 6.6 |
| `expect` | 기대 | 조건을 판정한다. 창 안에서는 구간 안에 한 번이라도 참이어야 한다 | 6.6 |
| `then` | 순서 기대 | 창 안 사건 expect 아래에 쓴다. 같은 열쇠의 다음 차례 사건이 조건에 맞아야 한다 | 6.4, 6.5, 6.6 |
| `always` | 늘 참 | 창의 구간 내내 조건이 참이어야 한다 | 6.6 |
| `never` | 한 번도 아님 | 창의 구간에서 조건이 한 번도 참이 아니어야 한다 | 6.6 |
| `wait` | 기다림 | 정한 시간 이상 기다린다. wait until은 조건이 참이 될 때까지 읽는다 | 6.5, 6.6 |
| `let` | 값 이름 | 읽은 값에 이름을 붙이고 기록한다 | 6.4, 6.6 |
| `call` | 부르기 | 그룹을 그 자리에 펼친다. 코드 명령이면 실행한다 | 6.6 |
| `start` | 자원 시작 | 자원을 잡고 as 뒤의 핸들 이름을 붙인다 | 6.4, 6.6, 6.7 |
| `update` | 갱신 | 도는 세션의 선언된 인자를 바꾼다. 멈췄다 다시 시작하지 않는다 | 6.4, 6.5, 6.6 |
| `stop` | 자원 놓기 | start로 잡은 자원을 놓는다 | 6.6, 6.7 |
| `attach` | 산출물 붙이기 | 핸들의 산출물을 결과에 붙인다 | 6.6, 6.7 |
| `repeat` | 반복 | 본문을 정한 횟수만큼 반복한다 | 6.6, 6.8 |
| `for` | 값마다 반복 | for each로 나열한 값마다 본문을 반복한다 | 6.6, 6.8 |
| `in` | 값 줄 | for each의 값을 나눠 쓰는 줄이다 | 6.8 |
| `ask` | 사람에게 묻기 | 사람에게 묻고 답을 기다린다. 예이면 통과, 아니요이면 실패다 | 6.6, 6.7 |
| `operator` | 사람의 단계 | 사람에게 지시를 보이고 확인할 때까지 기다린 뒤 다음 줄로 간다 | 6.6 |

**시험**(`tests/keywords`). 근거 시험: 위 표의 줄을 이 문서에서 `include_str!`로 읽어 상수와 줄마다 견주고(철자, 제목, 도움말, 차례), 키워드의 철자와 차례를 설계 6.2절의 "줄 머리 키워드" 줄과 견준다. 사본 시험: 시험에 손으로 쓴 키워드의 차례와 `keyword_entry`가 그 키워드의 줄을 주는 것. 글의 꼴: 제목과 도움말이 비지 않고 한 줄이며 표의 칸 구분자(`|`)가 없고, 제목이 겹치지 않는다. `CommandKind::Keyword`의 같음. 크레이트 안의 단위 시험은 상수의 자리와 `match`가 맞는지 본다.

**주도 세션이 볼 것.** 위 표의 제목과 도움말 58개(결정 37절). 제목은 설계가 이름을 주지 않은 곳에서 이 행이 지은 짧은 이름이다(`늘 참`, `한 번도 아님`, `값 줄` 같은 것). 고치면 이 표와 상수가 함께 바뀐다.

## 26. 3단계 안전 관문이 타입에 거는 규칙과 키 (계약 변경 S3-CS 행 CS-a)

3단계 안전 관문(설계 12장, 16장 3.6절, req 4장의 관문 I1, I3, I9)의 몫 가운데 타입 파일과 레지스트리가 지는 것이다. 근거: 설계 3장("안전 동작의 규칙", "놓는 동작"), 7장("가드와 한계", 놓는 동작), ADR 0032 F와 G, N 계획 OD-10, OD-11, OD-33 (a), T-7(규칙 하나, 부르는 곳 둘), T-14(작성자가 정하는 철자), 판정 파일 4절의 3(놓는 동작의 규칙은 레지스트리에), 부록 1 0.2절의 F-4~F-6.

- 이 행은 std 팩의 바이트를 바꾸지 않는다. 2단계 std의 `debugger@1`은 안전 동작의 규칙(26.1절)과 놓는 동작의 규칙(26.2절)에 걸린다. 같은 꾸러미의 행 CS-b가 std를 개정했다(17.4절, 0.3.0). 세 행은 한 번에 병합된다.
- 골격은 없다. 새 함수 둘은 진짜 본문이고 `NotInThisStage`가 없다.

```rust
// 동작에 더한 멤버 (26.2절, 26.3절)
pub struct Verb { /* 16.1절의 멤버 */ pub released_by: Option<Name>, pub spans: Vec<WriteSpan> }
pub struct WriteSpan { pub param: Name, pub bytes: u64 }
// 안전 동작의 규칙 (26.1절)
pub struct SafeVerbFault { pub position: Option<Name>, pub verb: Name, pub effect: Option<EffectClass>, pub params: Vec<Name> }
pub fn safe_verb_faults(safe: &SafeDecl, verbs: &[Verb]) -> Vec<SafeVerbFault>;          // 진짜
// 놓는 동작의 규칙 (26.2절)
pub struct ReleaseFault { pub verb: Name, pub cause: ReleaseCause }
pub enum ReleaseCause { Undeclared, NotTaken { release: Name }, Unfit { release: Name } }
pub fn release_faults(kind: &DeviceType) -> Vec<ReleaseFault>;                              // 진짜
// 더한 갈래
pub enum CatalogKind { /* 16.11절의 종류 */ SafeVerbInvalid }                               // "safe-verb-invalid"
#[non_exhaustive] pub enum RegistryProblem { /* 23.1절 */ ReleaseUnfit { id: TypeId, pack: TypeName, file: String, fault: ReleaseFault } }
```

새 타입의 파생 trait은 `Clone, Debug, PartialEq, Eq`다.

**모양 바뀜(W-3, 이름으로).**

| 타입 | 바뀐 것 | 하류 |
|---|---|---|
| `Verb` | 새 멤버 `released_by`(없으면 `None`), `spans`(없으면 빈 목록) | 이 크레이트 밖에 `Verb`의 리터럴이 없다. 빌더 `fixtures::verb`가 두 멤버를 "선언 없음"으로 채운다(12.2절의 규칙) |
| `CatalogKind` | 끝에 `SafeVerbInvalid` | `#[non_exhaustive]`가 아니다. 이 크레이트 밖에서 빠짐없이 `match`하는 곳은 없다 |
| `RegistryProblem` | `ReleaseUnfit` | `#[non_exhaustive]`다. 명령줄의 글은 `hbs_cli.md` 20.9절. 앱의 글은 G 행의 것이다(꾸러미 S3-CS 지시서의 "범위 밖") |

엔진 쪽의 바뀜(`hbs_engine::UnsupportedCause`의 `SafeVerbRule`, `StartArguments`)은 `hbs_engine.md` 3절이 적는다.

### 26.1 안전 동작의 규칙 (관문 I3, ADR 0032 F)

**규칙.** 역할에서 안전 동작의 효과는 `de_energize`이고 매개변수가 없다. 타입의 안전 상태마다(고정 안전 상태 하나, 또는 동작을 보내는 위치마다) 그 상태가 보내는 동작에 대해:

1. 안전 쪽 등급이 `de_energize`다. 안전 쪽 등급은 `Always(c)`의 `c`, `BySafeSide`의 `toward_safe`다: 그 위치를 고른 역할에서 그 동작의 등급이다(16.2절의 `effect_of`). `otherwise`는 보지 않는다.
2. 매개변수를 하나도 선언하지 않는다. 필수든 기본값이 있든 같다: 엔진은 안전 동작을 인자 없이 부르고(범위의 해제 H2, 저장하는 안전 계획) 선언된 기본값을 채우지 않는다(꾸러미 S2-C 결정 49절의 4).

아무것도 보내지 않는 위치와 `safe = "none"`에는 보내는 동작이 없어 잘못이 없다.

**함수 하나.** `safe_verb_faults(safe, verbs)`가 규칙이다. 안전 상태의 차례(고정 상태, 또는 위치의 파일 차례)로 어기는 상태마다 `SafeVerbFault { position, verb, effect, params }` 하나를 준다. `position`은 위치의 낱말(고정 상태는 `None`), `effect`는 `de_energize`가 아닐 때의 안전 쪽 등급, `params`는 선언한 매개변수 모두(선언 차례)다. `verbs`에서 이름으로 찾지 못한 동작의 상태는 보지 않는다.

**부르는 곳 둘**(N 계획 T-7). 두 곳이 같은 함수를 부르고 둘째 구현은 없다.

- 타입 파일의 복호기(`decode_type`): 진단 없이 복호된 동작들(뿌리와 그룹)에 댄다. 동작 표나 안전 표에 진단이 있으면 그 동작이나 상태는 보지 않는다(5.1절의 원칙 3: 진단이 꼬리를 물지 않는다). 잘못마다 아래 종류의 진단 하나이고 값은 없다(원칙 5).
- `hbs_engine::Engine::new`와 `roles_to_open`(`hbs_engine.md` 3절의 "이 판의 엔진이 돌리지 않는 선언" 2): 계획의 역할마다 그 타입에 `safe_verb_faults(&타입.safe, &타입.verbs)`를 부르고, 첫 잘못이 `Unsupported { role, member: <그 동작>, cause: SafeVerbRule }`이다. 역할이 고른 위치만이 아니라 타입의 모든 안전 상태를 본다: 그래서 복호기가 거부하는 타입이면 어느 위치의 역할이든 엔진도 거부한다. 팩 자리에서 온 타입은 복호기가 이미 거부했으므로 이 갈래는 손으로 지은 타입에만 선다.

| 이름 | 층 | 무엇 | 범위 |
|---|---|---|---|
| `safe-verb-invalid` | `binding` | 안전 상태가 보내는 동작이 안전 쪽으로 `de_energize`가 아니거나 매개변수를 선언한다 | 그 안전 상태의 `verb` 값(고정 상태는 `safe`의 `verb`, 위치는 `[safe.position.<낱말>]`의 `verb`) |

- 순서는 5.4절 그대로이고 이 종류는 `CatalogKind`의 끝이다. 문장에는 동작의 이름과, 등급이나 매개변수의 이름이 든다(문장은 계약이 아니다).
- 2단계 std의 `debugger@1`(`halt`, `disconnect`가 `stimulate`, 부록 1 F-4)은 이 규칙에 걸린다. 행 CS-b가 두 동작을 `{ toward_safe = "de_energize", otherwise = "stimulate" }`(릴레이의 꼴)로 개정했다(설계 3장의 표, 17.4절).
- 2단계 엔진의 갈래 `SafeVerbParams`(필수 매개변수만, 역할의 위치만, 결정 47절의 C10)를 이 규칙이 대신한다(N 계획 9절 둘째 표의 4행).

**사례 표.** `fixtures::safe_verb_cases()`가 사례 열셋을 준다(19.2절의 규칙: 손으로 지은 값이고 복호기와 규칙 함수를 부르지 않는다). 사례마다 작은 타입 `t@1`의 타입 파일 글, 그 글과 같은 선언을 손으로 지은 `DeviceType`, 실행의 역할이 고르는 위치 낱말, 규칙이 찾는 잘못이다. 이 크레이트의 시험이 글을 복호하고 `hbs_engine`의 시험이 손으로 지은 타입을 엔진에 준다: 한 표를 두 길이 읽는다.

| 사례 | 잘못 |
|---|---|
| 고정 안전 상태, `de_energize` | 없음 |
| 고정, `stimulate` / `setpoint` | 그 등급 |
| 고정, `de_energize`이고 필수 매개변수 / 기본값이 있는 매개변수 | 매개변수 |
| 고정, `stimulate`이고 매개변수 | 둘 다 |
| 고정, `{ toward_safe = "de_energize", otherwise = "stimulate" }` | 없음 |
| 릴레이의 위치 둘(`{ toward_safe = "de_energize", otherwise = "energize" }`) | 없음 |
| 디버거의 위치(2단계 std의 꼴: `stimulate`) | `halt`, `disconnect` |
| 디버거의 위치(개정의 꼴: 안전 쪽으로 `de_energize`) | 없음 |
| 위치 둘 가운데 하나만 `stimulate`이고 역할은 다른 위치 | 그 하나(엔진도 거부한다) |
| 아무것도 보내지 않는 위치만 | 없음 |
| `safe = "none"` | 없음 |

### 26.2 놓는 동작 (관문 I1, ADR 0032 G)

**키.** 동작 표의 `released_by = "<동작>"`(16.5절). 복호기는 이름의 꼴과 참조만 본다: 그 타입의 동작이 아니면 `member-unknown`(16.10절). 그 동작이 놓을 수 있는지, 이 동작이 그 키를 가질 수 있는지는 아래 규칙이고 복호기의 것이 아니다.

**규칙**(`release_faults(타입)`, 동작의 차례로 어기는 동작마다 `ReleaseFault { verb, cause }` 하나).

- 어느 역할에서든 `energize`인 동작(`Always(Energize)`, 또는 `BySafeSide`의 어느 쪽이든 `Energize`)이 상태 쌍에 들지 않으면(`pair`가 없다) `released_by`로 놓는 동작을 선언한다. 놓는 동작은 같은 그룹의 동작(둘 다 기본 동작이거나 같은 그룹의 동작)이고, 모든 역할에서 `de_energize`이며(`Always(DeEnergize)`, 또는 `BySafeSide`의 두 쪽이 다 `DeEnergize`), 매개변수가 없다.
- 그 밖의 동작은 `released_by`를 선언하지 않는다. 쌍에 든 동작은 역할의 안전 동작이 놓고(16.3절), 어느 역할에서도 `energize`가 아닌 동작은 켜는 것이 없다.

| `ReleaseCause` | 뜻 |
|---|---|
| `Undeclared` | 쌍 밖의 `energize` 동작이 `released_by`를 선언하지 않았다 |
| `NotTaken { release }` | 쌍 밖의 `energize` 동작이 아닌 동작이 `released_by = release`를 선언했다 |
| `Unfit { release }` | 놓는 동작 `release`가 같은 그룹의, 모든 역할에서 `de_energize`인, 매개변수 없는 이 타입의 동작이 아니다 |

**자리.** 규칙은 팩 자리에서 타입을 받아들이는 `Registry::build`의 6단계에 있다(23.4절, 판정 파일 4절의 3). 어기는 타입은 레지스트리에 없고 잘못마다 `RegistryProblem::ReleaseUnfit { id, pack, file, fault }`다. 복호기와 `Registry::new`는 이 규칙을 보지 않는다: 얼린 1단계 기준 `fixtures/s1/types/supply.type.toml`(쌍도 놓는 동작도 없는 `on`)과 레지스트리를 거치지 않는 손 타입은 지금처럼 복호된다(꾸러미 S2-C 결정 52절).

- 선언한 타입은 그 짝을 레지스트리에서 읽는다: `registry.type_by_id(id)`의 `verb(동작)`의 `released_by`.
- 그 동작으로 범위 끝과 실행 끝에 놓고 저장하는 안전 계획에 싣는 것은 엔진이다(설계 7장, S3-N2). 이 행은 선언과 그 규칙까지다.
- 2단계 std의 `debugger.power_on`(그룹 `target_power`, 쌍 없음, 16.3절의 예외)은 이 규칙에 걸린다. 행 CS-b가 `released_by = "power_off"`를 달았다(17.4절).

### 26.3 쓰기 너비 (관문 I9, OD-33 (a))

**키.** 인자 표의 `span = <정수>`(16.5절): 그 인자의 주소부터 한 호출이 쓰는 바이트의 수다. 1 이상의 정수이고, 아니면(0, 음수, 글) `value-type`이다.

- 어느 역할에서든 `destructive`일 수 있는 동작(`Always(Destructive)`, 또는 `BySafeSide`의 어느 쪽이든 `Destructive`)의 `address` 인자에서만 받는다. 다른 타입의 인자, 다른 등급의 동작의 인자, 읽기와 스트림의 인자에서는 그 표가 받지 않는 키다(`key-unknown`, 24절의 6과 같은 꼴).
- 동작의 효과나 인자의 타입에 진단이 있으면 그것에 대어 보지 않고 값의 꼴만 본다(5.1절의 원칙 3).

**모델.** `Verb::spans`: 너비를 선언한 `address` 인자마다 `WriteSpan { param, bytes }` 하나, 인자의 차례. 선언하지 않은 인자에는 항목이 없다: 너비를 기본값으로 채우지 않는다(5.1절의 원칙 6).

- 인자(`Param`)가 아니라 동작에 둔 까닭: `Param`의 구조체 리터럴이 이 크레이트 밖(`hbs_engine`의 `tests/stage_two/forms.rs`)에 있어 멤버를 더하면 그 크레이트가 깨진다(W-3). 인자마다 한 항목을 동작에 두면 같은 사실을 그 리터럴을 깨지 않고 싣는다.
- 레지스트리는 너비가 없는 `destructive` 동작을 거부하지 않는다: 없음으로 읽힐 뿐이다. 그런 호출을 거부하는 것(OD-33 (a)의 fail-closed)과 `[addr, addr + span - 1]`이 영역 하나에 통째로 드는지 보는 것은 가드의 몫이다(S3-N2).
- std의 `write8`~`write64`가 1, 2, 4, 8을 선언하는 것은 행 CS-b다(17.4절). `write_reg`에는 `address` 인자가 없다.

### 26.4 고른 철자와 그 이유 (N 계획 T-14)

| 철자 | 까닭 |
|---|---|
| `released_by` | 설계 3장과 계획의 가칭 그대로다. 동작의 키가 "그것을 놓는 동작"을 이름 짓는다. `tools/policy/wire-fields.txt`와 `wire-keys.txt`에 없다(W-7. `wire-keys.txt`의 `release`는 다른 낱말이고 JSON 키로만 막는다) |
| `span` | 계획의 가칭 그대로다. 값은 바이트의 수다: 가드의 `[addr, addr + span - 1]`(OD-33 (a))과 같은 단위이고, 비트의 수(`write32`의 32)가 아니다. 두 목록에 없다 |
| `safe-verb-invalid` | 16.11절의 이름 꼴(대상-잘못) |
| `SafeVerbFault`, `ReleaseFault`, `ReleaseCause`, `ReleaseUnfit`, `WriteSpan` | Rust의 이름. 기록과 전송에 나가지 않는다 |

두 키가 가칭 그대로이므로 설계 3장의 "가칭 `released_by`"는 철자로 확정할 수 있다(주도 세션의 글).

### 26.5 보장과 가정하면 안 되는 것

**보장.** 두 규칙은 저마다 함수 하나이고 부르는 곳이 그 함수를 부른다. 규칙은 선언된 등급, 쌍, 그룹, 매개변수, 안전 상태에서만 읽고 동작의 이름에서 아무것도 읽지 않는다. 어떤 입력에도 panic하지 않고 같은 입력에 같은 답이다. 너비와 놓는 동작을 기본값으로 채우지 않는다.

**호출자가 가정하면 안 되는 것.** 레지스트리에 든 `destructive` 동작에 너비가 있다(없을 수 있고, 그 호출은 가드가 거부한다). `Registry::new`의 타입이 놓는 동작의 규칙을 지킨다(`new`는 보지 않는다). 손으로 지은 타입이 안전 동작의 규칙을 지킨다(`Engine::new`가 본다). `released_by`가 있으면 엔진이 그 동작으로 놓는다(S3-N2 전에는 놓지 않는다). 놓는 동작이나 안전 동작의 답이 장비가 내려갔다는 뜻이다(확인 읽기가 말한다, HB-17).

### 26.6 시험

- `tests/gate_rules`: 사례 표의 사례마다 손으로 지은 타입이 그 잘못을 주고, 글이 잘못이 없으면 그 타입으로, 있으면 잘못마다 `safe-verb-invalid` 하나(그 `verb` 값의 범위, 차례)와 값 없음으로 복호된다. 표가 규칙의 두 쪽(등급, 매개변수, 둘 다, 고정 상태와 위치, 기본값이 있는 매개변수)을 다 든다. 주지 않은 동작의 상태에는 잘못이 없다. 진단이 있는 안전 동작은 규칙에 대지 않는다. 놓는 동작의 조건마다(같은 그룹, 등급, 매개변수, 없는 동작, 쌍의 동작, `energize`가 아닌 동작, 안전 쪽에 따른 등급)와 잘못의 차례. `released_by`와 `span`의 복호, 참조, 꼴, 자리.
- `tests/build`: 쌍 밖의 `energize` 동작은 놓는 동작과 함께만 레지스트리에 들고 그 짝을 읽을 수 있다. 없으면 `ReleaseUnfit` 하나이고 타입이 없으며, 같은 글이 진단 없이 복호된다. `Registry::new`는 그 규칙을 보지 않는다(1단계의 `supply@1`).
- `tests/kind`: 종류 32개.
- 이 행이 바꾼 이 크레이트의 시험과 근거(규칙이 그 손 타입을 거부하게 되었다): `tests/schema`의 `BASE`(안전 위치 `low`의 동작 `lower`에 기본값이 있는 매개변수가 있었다: 안전 동작을 매개변수 없는 `rest`로 바꾸고 `lower`는 그대로 둔다), `tests/decode`의 `every_type_word_of_stage_one_is_its_value_type`(인자를 안전 동작 `off`가 아니라 `on`에 둔다), `tests/build`의 `FAN`(쌍 없는 `energize` 동작 `spin`을 `stimulate`로).
- `hbs_engine`: `tests/stage_two/declarations.rs`의 `a_safe_verb_with_a_parameter_is_not_run`(필수와 기본값이 있는 매개변수 둘 다 `SafeVerbRule`)과 `the_engine_refuses_each_case_of_the_safe_verb_rule_the_decoder_refuses`(사례 표), `tests/stage_two/streams.rs`의 `a_start_with_arguments_is_not_run_and_one_without_runs`.

### 26.7 계획의 글자보다 더 정한 것

주도 세션의 확인을 기다린다.

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `Engine::new`는 역할이 고른 위치만이 아니라 역할의 타입의 모든 안전 상태를 규칙에 댄다 | 부록 1 1.2.3절의 23: "역할에서 안전 동작의 효과가 … 아니거나 매개변수를 받는 타입은 `Engine::new`가 거부한다". 지시서 수용 1: 사례 표의 타입마다 두 길의 답이 같다. 위치만 보면 위치 둘 가운데 하나가 어기는 타입을 복호기는 거부하고 엔진은 받는다 |
| 2 | 기본값이 있는 매개변수도 규칙을 어긴다 | ADR 0032 F: "매개변수가 없다". 결정 49절의 4(기본값을 채우지 않는다). 2단계의 `SafeVerbParams`는 필수만 보았다 |
| 3 | 복호기는 진단 없이 복호된 동작에만 규칙을 댄다 | 5.1절의 원칙 3 |
| 4 | 놓는 동작은 매개변수가 없어야 한다 | 설계 3장과 ADR 0032 G는 "같은 그룹의 `de_energize` 동작"만 적는다. 엔진은 놓는 동작을 안전 동작처럼 인자 없이 부르고 기본값을 채우지 않으므로, 매개변수가 있으면 놓을 수 없거나 채우지 않을 값이 된다(fail-closed) |
| 5 | `energize`는 어느 쪽이든 `energize`인 등급이고, 놓는 동작의 `de_energize`는 모든 쪽이 `de_energize`인 등급이다 | 설계는 등급이 쪽에 따른 동작을 이 규칙에서 말하지 않는다. 어느 역할에서든 켜는 동작은 놓아야 하고, 놓는 동작은 어느 역할에서든 내려야 한다 |
| 6 | 쌍에 든 동작이나 `energize`가 아닌 동작의 `released_by`는 문제다(`NotTaken`) | 규칙은 "쌍에 들지 않는 energize 동작"의 선언만 적는다. 다른 동작의 선언은 무엇이 놓는지를 둘로 만든다(쌍의 안전 동작과 그 선언) |
| 7 | `span`은 `destructive`일 수 있는 동작의 `address` 인자에서만 받고, 값은 `Verb::spans`에 둔다 | OD-33 (a): "`address` 매개변수의 고정 너비 키". 둔 자리의 까닭은 26.3절 |
| 8 | 너비가 없는 `destructive` 동작을 레지스트리가 거부하지 않는다 | OD-33 (a): "그 동작은 거부된다(fail-closed)"는 가드의 문장이다(부록 1 1.7절 끝, S3-N2). 지시서 수용 3: "선언이 없으면 없음으로 읽힌다" |

## 27. 타입 낱말 문법의 공개 (3단계, 꾸러미 S3-C4p)

계약 25 넓힘(`hbs_plan.md` 18절)의 `settings`·`target` 검사가 드라이버의 매개변수 스키마(`hbs_bench::ParamSchema`: 타입 낱말, 범위, 기본값의 글)를 이 크레이트의 문법으로 읽는다. 그 문법은 복호기 안에만 있었다(2절). `hbs_bench`는 같은 층이라 이 크레이트에 닿지 못하고(S3-C 계획 V-e), 문법을 옮겨 쓰면 같은 규칙의 둘째 구현이다(AGENTS 10절). 그래서 복호기가 매개변수의 `type`, `default`, `range`를 읽는 함수를 공개한다(꾸러미 S3-C 판정 6절의 4, 8절의 1, 15절의 6). 진짜 본문이고 단계 표지가 없다.

### 27.1 근거

| 이 절의 내용 | 온 곳 |
|---|---|
| `settings`·`target` 검사의 타입 낱말, 범위, 값의 글은 `hbs_catalog`의 문법으로 읽는다. 문법을 `hbs_plan`에 다시 쓰지 않는다 | 꾸러미 S3-C 판정 6절의 4, 8절의 1. S3-C4p 지시서 "계약과 접점"의 "규칙 하나(T-7)" |
| 공개한 문법은 본문이고 표지를 남기지 않는다 | 꾸러미 S3-C 판정 15절의 6 |
| 규칙 하나, 부르는 곳 둘 | S3-C 계획 T-7 |
| 문법의 표: 타입 낱말(4.3절, 16.4절), 선언된 타입으로 읽는 리터럴(16.6절의 리터럴 5), 범위(16.1절의 `Param::range`, 16.5절) | 이 문서 |

### 27.2 표면

`TreeKind`, `UnitTable`, `Value`, `ValueType`는 `hbs_schema`의 것이고 `CatalogKind`는 2절의 종류 열거다.

```rust
pub fn read_type_word(text: &str, units: &UnitTable) -> Result<ValueType, CatalogKind>;
pub fn read_typed_value(value: &TreeKind, value_type: &ValueType, units: &UnitTable) -> Result<Value, CatalogKind>;
pub fn read_setting_value(value: &TreeKind, value_type: &ValueType, units: &UnitTable) -> Result<Value, CatalogKind>;
pub fn read_typed_range(text: &str, value_type: &ValueType, units: &UnitTable) -> Result<(Value, Value), CatalogKind>;
```

| 함수 | 읽는 것 | `Err`의 종류 |
|---|---|---|
| `read_type_word(text, units)` | 매개변수 자리의 타입 낱말: 4.3절의 열 낱말, 16.4절의 낱말, 열거 `(a\|b\|…)`, `units`가 아는 차원 이름(`UnitTable::dimension_named`, 팩 차원 포함) | 낱말이 아닌 글과 빈 열거는 `value-type`, 이름이 아닌 열거 낱말은 `name-invalid`, 두 번 쓴 열거 낱말은 `member-duplicate` |
| `read_typed_value(value, value_type, units)` | 선언된 타입으로 읽는 값(16.6절의 리터럴 5): TOML 참거짓은 `bool`, TOML 정수는 `int`나 `address`, 문자열은 그 타입의 꼴(`"true"`, `0xFF`, 그 차원의 양 `12 V`, 글은 `"…"`, 바이트는 `hex"…"`, 경로와 이미지는 `'…'`, 열거의 낱말) | 양의 꼴은 `unit-missing`, `unit-unknown`, `value-type`(4.3절 "시간"의 표). 그 밖에 꼴이나 차원을 타입이 받지 않는 값은 `value-type` |
| `read_typed_range(text, value_type, units)` | `"<아래> .. <위>"`: 순서가 있는 타입(양, `int`, `address`), 두 끝은 그 타입의 값(끝마다 글로 `read_typed_value`), 아래 끝이 위 끝보다 크지 않다. 두 끝은 범위 안이다 | 순서 없는 타입과 견줄 수 없는 두 끝은 `value-type`, 꼴이 다르면 `range-invalid`, 아래가 위보다 크면 `range-order`, 그 밖은 처음 실패한 끝의 종류 |

- 넷 다 순수하고 어떤 입력에도 panic하지 않으며 같은 입력에 같은 답이다. 오류는 종류뿐이고 글이 없다: 사용자가 보는 글은 그 값을 보이는 쪽이 싣는다(2절의 규칙).
- `read_setting_value`는 장비의 `settings`와 역할의 `target` 자리다. `text` 타입의 TOML 문자열은 내용 그대로 `Value::Text`이고, 그 밖의 타입은 `read_typed_value`와 같다. 문자열의 공백·따옴표·개행을 제거하거나 다시 해석하지 않는다. 스키마의 글 기본값에도 같은 규칙이다. 타입 파일의 기본값 문법은 바뀌지 않는다(꾸러미 S3-C 판정 23절의 3, 24절의 15; S3-X/S3-N9p 계약 변경).
- 복호기는 매개변수의 `type`, `default`, `range`를 이 함수들의 본문으로 읽는다(`src/forms.rs`). 복호기에는 이 문법 위에 타입 파일만의 규칙 하나가 더 있다: 양의 단위는 제품 단위이거나 그 파일이 선언한 단위여야 한다(`unit-foreign`, 16.7절). 그것은 타입 파일의 규칙이고 문법의 규칙이 아니라서 공개한 함수에는 없다. 공개한 함수는 `units`의 모든 단위를 받는다.
- 읽기, 필드, 출력의 `type`(양과 열거를 받지 않는 자리, 16.4절)은 복호기만의 좁은 자리다. `read_type_word`는 매개변수 자리(모든 낱말)로 읽는다.
- 1·2단계의 답은 그대로다: 복호기의 진단, 값, 글이 바뀌지 않는다(같은 본문을 옮겨 공개했을 뿐이다).

### 27.3 호출자가 가정하면 안 되는 것

- 두 값 읽기의 글 규칙이 같다. `read_typed_value`는 타입 파일 자리의 `.hbt` 글 꼴(`"…"`)을 읽고, 설정 자리의 `read_setting_value`는 TOML 문자열 내용을 그대로 읽는다. 그 밖의 타입의 문법은 같다.
- 범위를 읽은 것이 기본값이 그 범위 안이라는 뜻이다. 아니다: 복호기도 이 함수들도 기본값을 범위에 대 보지 않는다(16.1절).
- `units`에 없는 단위를 다른 표에서 찾는다. 찾지 않는다: `unit-unknown`이다.

### 27.4 시험

- `setting_text_is_the_exact_toml_contents_and_other_types_keep_the_grammar`: 빈 글, 공백, 따옴표, 개행, 한글과 다른 타입의 값을 손 기대에 견준다. 기존 타입 파일의 글 문법도 함께 보존한다.

- `tests/grammar`: 4.3절과 16.4절의 낱말마다 값 타입, 표가 아는 팩 차원과 모르는 표, 낱말이 아닌 글과 열거의 세 실패, 16.6절의 타입마다 받는 꼴과 받지 않는 꼴, 다른 팩이 선언한 단위도 표의 단위로 받음, 범위의 받는 꼴과 네 실패. 그리고 같은 `type`, `default`, `range`를 쓴 매개변수 하나의 타입 파일을 사례 서른둘로 복호해, 복호기가 공개 함수의 값을 내거나 공개 함수가 거부한 값마다 같은 종류의 지적 하나를 낸다는 것(복호기가 공개한 문법을 쓰지 않게 되거나 공개 함수가 다른 자리로 읽는 변이를 잡는다).

## 28. 벤더 선언의 색인 (계약 35, S3-C3a d)

`VendorDeclaration`은 pack/driver(TypeName), device_type(TypeId), vendor/action(Name), params(Vec<Param>)를 가진다. descriptor의 `[verb.<벤더>.<동작>]`를 호스트 plan 검사로 읽은 선언이다. catalog는 bench 기술 파일을 읽지 않는다. 기본 DeviceType이나 twin에 동작을 몰래 더하지 않는다.

`bind_vendor(&Registry, &[VendorDeclaration]) -> Result<VendorSet, VendorError>`가 선택된 레지스트리와 선언을 함께 받는다. VendorSet은 actions와 conflicts, VendorConflict는 device_type/vendor/action/packs다. actions의 순서는 type/vendor/action/pack/driver, 충돌 키에는 action 승자가 없다. VendorError는 UndeclaredPack, Namespace { pack, vendor }, UndeclaredDriver { pack, driver }, UndeclaredType이다. 마지막 오류는 레지스트리에 없거나 해당 드라이버가 implements하지 않은 타입이다.

선언한 팩은 레지스트리에 selected로 있어야 하고 driver가 그 팩에 있어야 하며 해당 type을 implements해야 한다. vendor는 pack id의 첫 조각이다. 코드 팩의 허가 여부는 기존 팩 상태/적재 규칙을 지키고 이 색인이 승인하지 않는다. 동일 타입/vendor/action을 두 선택 팩이 제공하면 충돌이다. 같은 팩의 여러 드라이버가 같은 동작을 제공할 때도 params 스키마가 다르면 충돌이며, 같으면 각 드라이버의 제공 사실을 보존하고 실제 호출은 벤치가 선택한 드라이버로 한정한다. 같은 driver의 중복 선언은 충돌이다.

S3-N9r에서 선택·충돌·정렬을 구현했다. 기존 Registry::new/build/commands/search의 답은 그대로다. N9d가 기술 파일의 적재·타입 검사 뒤 이 색인을 정적 결합/벤더 고유 칸에 연결한다. 일반 Registry를 빈 vendor 결과로 덮어 성공을 가장하지 않는다. 두 팩 충돌, 미선택 팩, namespace 불일치, 미선언 driver/type, params 불일치, 선언 순서가 달라도 같은 결과를 시험한다.

S3-N9r 작은 계약 보완(판정 24.5): 자유 함수가 돌려준 VendorSet을 폼·완성이 같은 불변 레지스트리에서 읽을 자리가 없었으므로 `Registry::with_vendor(self, &[VendorDeclaration]) -> Result<Self, VendorError>`와 `vendors(&self) -> &VendorSet`을 더했다. with_vendor는 bind_vendor를 통과한 완전한 색인으로 교체하며 기본 타입·twin·명령·단위·팩 선택·허가 상태를 바꾸지 않는다. new의 확장 색인은 비었다. S3-N9d는 RegistryParts.vendor를 추가했으며 build가 이 목록을 같은 bind_vendor로 검사해 보관한다. 실패하면 확장 색인은 비우고 RegistryProblem::Vendor(VendorError)를 남긴다. 호스트가 이미 만든 불변 레지스트리에 목록을 붙일 때는 with_vendor를 쓴다. 직접 만든 빈 목록은 선언 없는 색인이고 파일 읽기 실패를 대신하지 않는다. 손 기준은 `fixtures/s3/catalog/vendor-index.lines`의 판 1과 정렬된 제공자 셋이다.

선언을 type/vendor/action/pack/driver 순으로 검사하므로 잘못된 입력의 첫 오류도 입력 순서에 따라 바뀌지 않는다. params 스키마는 Param의 모든 선언 필드를 통째로 비교한다. 충돌의 packs는 중복 없는 팩 id 순이며 같은 팩 안의 충돌이면 하나다. 충돌 키 밖의 다른 동작은 남는다. 실패한 with_vendor는 일부를 채운 레지스트리를 반환하지 않는다. 선택된 NotEnabled 팩의 정적 선언을 읽은 것이 실행 허가가 되는 것은 아니다.

드라이버 요약의 open_effects/identify/settings/target은 descriptor 드라이버이면 기술 파일의 선언이 원천이다. 매니페스트에도 같은 키가 있으면 key-conflict다. S3-N9d의 hbs_files::load_registry_with_drivers가 LoadedDescriptor에 선언과 검사 결과를 담고, 원본 파일 digest/범위를 보존하여 진단·검사 입력에 제공한다(판정 24.10, hbs_files.md 40절). 이 입구와 RegistryParts.vendor는 작은 계약 보완이며 손 vendor.driver.toml로 검사한다. 이 행의 DriverSummary 기존 네 멤버를 기본값으로 채우거나 모양을 바꾸지 않는다. 불러오지 못한 기술 파일은 원인이 있는 문제로 남고 미검사/미제공을 성공으로 바꾸지 않는다.

시뮬레이터는 이 색인에 실행 능력을 추가하지 않는다. 벤더 동작이 정적으로 결합되어도 `시뮬레이션할 수 없음`이며, 무장 등급은 engine 계약을 따른다. N9r의 시험은 색인의 거부·충돌·제공자 보존과 기존 레지스트리 불변을 확인한다.

## 29. std supply의 보호 되읽기 (S3-N2 작은 계약 변경, 판정 30)

`protection` 그룹의 level 읽기 `protection_state`는 `voltage`(V, voltage 한계)와 `current`(A, current 한계)를 `setpoint_readback`으로 보고한다. `set_ovp`와 `set_ocp`의 `confirmed_by`는 이 읽기다. `watchdog` 그룹의 level 읽기 `watchdog_state`는 `state`(armed/disarmed/unknown, unknown은 미확인)와 `period`(s)를 같은 출처로 보고하며 `arm.confirmed_by`가 가리킨다. 둘 다 poll_period는 100 ms다. 쌍둥이는 기존 ovp/ocp/watchdog/period 상태에서 읽는다. 새로운 물리 의미나 실장비 검증을 만들지 않는다.

판단 D-26(FX-D26) 뒤로, 이 두 그룹이 보호와 워치독이라는 것과 `watchdog_state.state`의 `armed`가 무장이라는 뜻은 그룹 이름이 아니라 0.6.0의 선언(`protects`, `armed`, 16.5.1절과 17.5절)에서 온다.

현재 std 팩 파일과 독립 손 타입, 명령 표, 공급 팩 기대 다이제스트, 연결된 레지스트리/실행 입력 다이제스트와 기준 기록·대화록을 함께 다시 냈다. 바이트 해시는 PowerShell의 SHA-256으로 계산했고 제품 코덱으로 기준을 만들지 않았다. 앞 단계의 실행 사건 기대는 같고 새 입력을 가리키는 해시만 바뀐다. 1·2단계 명령 목록의 마지막 항목과 supply 읽기 수를 고친 이유도 이 두 선언이다(판정 24.13).

`hbt_value`는 입력 전체가 한 값인 경우 스크립트 문법이 읽은 값을 반환한다. 설정 폼과 시뮬레이션 설정에서 이 함수를 함께 사용한다.

## 5단계 계약 39 · 코드 명령

코드 명령은 CommandKind::Code에 형식 역할별 타입과 host_only 선언을 가진다. CommandDef가 값 인자·출력·효과와 팩 출처를 보유한다. 실행할 절대 경로는 레지스트리의 책임 밖이다. [손 기준과 묶음 D](hbs_wire.md#32-계약-39--코드-명령의-묶음-d)

4단계 제품 팩 std 0.4.0은 `can@1`에 선택 그룹 `extended`를 더한다. 기본 동사·읽기·스트림은 11비트, 확장 그룹은 29비트다. 같은 숫자 ID를 두 형식으로 보낼 수 있고, 그룹을 제공하는 끝점에서만 확장 멤버를 호출할 수 있다. [표준 드라이버 계약](hbs_driver_std.md#71-slcan의-명시적-표기와-수신-전용-구독)

## 5단계 계약 40 · 실행 드라이버의 정적 선언

선택·충돌·다이제스트 규칙을 통과한 팩은 실행 드라이버 선언을 포함할 수 있다. 타입·드라이버·명령을 등록할 때 프로세스를 시작하지 않는다. 23절에 적힌 2단계의 코드 팩 제외와 `PackHasCode` 진단은 이 단계에서 끝난다. 선택된 팩의 자리와 현재 허용 상태를 함께 보존한다.

[손 탐침 대화록](../../fixtures/s5/debugger/native-probe.transcript) · [실행 선언](../../fixtures/s5/debugger/native-rsp/pack.toml)

Registry::from_static_declarations는 장비 타입·단위·고정 주판·명령·벤더 선언과 충돌을 받아 정적 레지스트리를 조립한다. 지식 사본에 포함된 선언만 계산에 쓴다.

## 테스트 문서의 CSV 형식

선택한 팩이 선언한 CSV 명령 대응표를 순수 데이터로 제공한다. 별칭, 종류, 역할과 인자는 [CSV 형식 계약](scenario-csv.md)에 따른다.

CsvCommand는 원문 선언의 바이트 range, names, kind, device, member, role, params(키와 그 대상의 목록, 판 2부터 대상이 `CsvTarget`)와 생략이 선언된 CSV 키 집합 omit를 가진다. CsvKind는 Wait, Action, Event, LevelEnd이고 판 2에서 Call(CommandId)이 더해졌다(아래 「대응표 판 2」). CsvRole은 None, Fixed(Name), Parameter(Name)이다(판 3에서 Spelled(Name, CsvRoles)가 더해졌다, 아래 「대응표 판 3과 다른 팩의 타입」). ManifestPart.csv_map은 Option<CsvMapFile>이고 CsvMapFile은 원문 text와 해석 결과 declarations를 가진다. CsvMap은 Result<Vec<CsvCommand>, Box<Diagnostic>>이다. decode_csv_map은 TOML Tree를 읽고 csv_diagnostic은 원문 범위와 두 언어의 오류를 묶는다. Registry::csv_commands가 주는 CsvCommands에서 entries와 errors를 읽고 named로 대소문자를 구분하지 않는 별칭을 찾는다. CsvLookup::Unresolved와 Conflict는 각각 제공자 없음과 복수 대응이다.

### 대응표 판 2 (꾸러미 CSVD, ADR 0056)

`decode_csv_map`은 `version = 1`과 `version = 2`를 읽는다. 판 1은 꾸러미 CSVD 앞과 같이 읽고, 판 2는 `[[command]]`의 키 `const`, `words`, `unit`과 `kind = "call"`을 더 받는다. 규칙과 거부의 원인 낱말은 [CSV 형식 계약](scenario-csv.md)의 「대응표 판 2」다. 표면의 바뀜:

```rust
pub enum CsvKind { Wait, Action, Event, LevelEnd, Call(CommandId) }        // Clone, Debug, PartialEq, Eq (Copy가 아니다)
pub struct CsvCommand { /* range, names, kind, device, member, role, omit 그대로 */ pub params: Vec<(String, CsvTarget)> }
pub struct CsvTarget { pub name: Name, pub source: CsvSource }
pub enum CsvSource { Cell { unit: Option<String>, words: Vec<(String, Name)> }, Constant(String) }
impl CsvTarget { pub fn cell(name: Name) -> CsvTarget; pub fn as_str(&self) -> &str; }
pub struct CsvKey<'a> { pub key: &'a str, pub name: &'a Name, pub unit: Option<&'a str>, pub words: &'a [(String, Name)] }   // + Copy
impl CsvCommand {
    pub fn keys(&self) -> impl Iterator<Item = CsvKey<'_>>;
    pub fn key(&self, key: &str) -> Option<CsvKey<'_>>;
    pub fn key_for(&self, name: &str) -> Option<CsvKey<'_>>;
    pub fn constants(&self) -> impl Iterator<Item = (&Name, &str)>;
}
pub const EXPECTED_MIN: &str = "expected_min";
pub const EXPECTED_MAX: &str = "expected_max";
```

- `CsvCommand`의 필드 집합(range, names, kind, device, member, role, omit, params)과 `CsvMapFile`(declarations, text), `CsvMap`의 꼴, `params`가 키와 대상의 짝의 목록이라는 꼴은 그대로다. 짝의 둘째가 `Name`에서 `CsvTarget`이 되었다: `params`의 CSV 키마다 `(키, CsvTarget { name, source: Cell { unit, words } })`가 쓴 차례로 오고, 그 뒤에 `const`의 인자마다 `(인자 이름, CsvTarget { name, source: Constant(값) })`가 쓴 차례로 온다. 판 1의 키는 모두 `CsvTarget::cell(name)`(단위도 낱말도 없음)이다.
- `CsvKey`는 빌린 보기이고 `keys`, `key`, `key_for`가 준다(상수는 들지 않는다). `constants`는 상수의 이름과 `.hbt` 철자의 값이다.
- `CsvKind::Call(id)`의 `id`는 `member`의 `이름@major`이고, `member`는 그 이름의 마지막 이름이다. `device`는 `None`, `role`은 `CsvRole::None`이다.
- 기대의 `expected_min`과 `expected_max`는 두 판 모두에서 범위의 두 끝이다(판 1의 표가 그 이름을 썼다면 꾸러미 CSVD 앞에도 변환되지 않았다).
- `CsvCommands::from_maps`의 제공자 확인(`device`를 그 팩이 주는가)은 그대로다(뒤에 바뀜, ADR 0066: 레지스트리의 타입이면 된다. 아래 「대응표 판 3과 다른 팩의 타입」). `call`의 명령은 어느 팩의 것이든 되고, 레지스트리에서 찾는 것은 변환의 일이다(`hbs_plan`).
- **손 값.** `fixtures::TEXT_CSV_DRAFT_MAP`(`fixtures/s7/csv/draft/bench-map.toml`), `tree_csv_draft_map()`(그 트리, `TreeBuilder`), `csv_draft_commands()`(그 트리를 읽으면 나와야 하는 명령, 손으로 쓴 값. 각 명령의 range는 그 `[[command]]` 머리다), `bench_v1()`(타입 `example.bench@1`: 상태 쌍 `on`·`off`와 안전 동작 `off`, `set`, `ramp`, `pulse`, `idle`, `reset`, 그룹 `extra`의 `boost`, 사건 `edge`), `bench_cycle()`(역할 없는 그룹 `example.cycle@1`), `registry_csv_draft()`, `registry_csv_draft_with(extra)`(대응표 뒤에 `extra`를 더한 것). 레지스트리는 `Registry::assemble_with`와 fixture 전용 `with_csv`, `CsvCommands::from_entries`로 짓는다(해석기를 부르지 않는다).
- **시험.** `tests/csv_map`: 판 2 손 대응표의 해석이 손 명령과 같음(`call`의 id, 상수, 키의 단위와 낱말), 판 1이 판 2의 키를 받지 않음, 판 2의 규칙마다의 거부(`call / member`, `call / role`, `unit / params`, `words`, `words / params`, `const / params`, `expected / range`), 판 3의 거부. 뒤에 바뀜(ADR 0066): 판 3을 읽으므로 이 줄의 「판 3의 거부」는 판 4의 거부다.

### 대응표 판 3과 다른 팩의 타입 (꾸러미 REV-CSV1, ADR 0066)

`decode_csv_map`은 `version = 3`도 읽는다. 판 3은 판 2의 모든 키에 뿌리 표 `[roles]`(CSV 철자 → 역할 이름)를 더한다. 규칙과 원인 낱말(`roles`, `roles (1:1)`)은 [CSV 형식 계약](scenario-csv.md)의 「외부 CSV의 관례와 대응표 판 3」이다. 판을 읽지 못하는 글은 `Expected version 1, 2 or 3 and known root keys` / `판 1, 2, 3과 선언된 최상위 키가 필요함`이 되었다. `[roles]`의 오류는 `Invalid [roles] · <원인>` / `[roles]의 잘못된 선언 · <원인>`이고 범위는 그 철자나 값이다. 표면의 더함:

```rust
pub enum CsvRole { None, Fixed(Name), Parameter(Name), Spelled(Name, CsvRoles) }   // Spelled: 판 3의 `param:키`, 그 파일에 `[roles]`가 있을 때
impl CsvRole { pub fn parameter(&self) -> Option<&Name>; pub fn spellings(&self) -> Option<&CsvRoles>; }
pub struct CsvRoles(/* Arc: 한 파일의 명령들이 함께 쓴다 */);              // Clone, Debug, Default, PartialEq, Eq
impl CsvRoles {
    pub fn new(entries: Vec<(String, Name)>) -> CsvRoles;
    pub fn entries(&self) -> &[(String, Name)];
    pub fn role(&self, spelling: &str) -> Option<&Name>;      // 대소문자를 가린다
    pub fn spelling(&self, role: &str) -> Option<&str>;
}
pub struct CsvOrigin { pub pack: TypeName, pub version: String, pub place: PackPlace }
impl CsvOrigin { pub fn label(&self) -> String; }               // `<팩> <판>`
pub struct CsvMapSummary { pub origin: CsvOrigin, pub commands: usize, pub outside: Vec<(TypeId, Option<TypeName>)> }
impl CsvCommands {
    pub fn entries_with_origins(&self) -> impl Iterator<Item = (&CsvCommand, &CsvOrigin)>;
    pub fn origins_named(&self, name: &str) -> Vec<&CsvOrigin>;
}
impl Registry { pub fn csv_maps(&self) -> Vec<CsvMapSummary>; }
pub fn csv_unprovided(command: &CsvCommand, id: &TypeId) -> LocalizedText;
```

- `CsvCommand`와 `CsvMapFile`의 필드, `CsvMap`의 꼴은 그대로다. 표는 그 파일의 `param:` 명령마다 `CsvRole::Spelled`로 실린다(같은 `Arc`). 표가 없거나 비면 지금처럼 `Parameter`다. `fixed:`, `none`은 표를 받지 않는다. `params`가 역할 키를 쓰면 안 되는 규칙(`params / role`)과 상수의 규칙은 `parameter()`의 키로 본다.
- **`from_maps`.** 제공자 확인이 바뀌었다: 항목의 `device`는 그 팩이 준 타입이 아니라 레지스트리의 타입(선택된 팩들이 준 타입 전체)에서 찾는다. 없으면 그 팩에 발견 `csv_unprovided`(`csv-map.toml · <첫 이름> · No selected pack gives the type <id>` / `… · 타입을 주는 선택된 팩 없음: <id>`, 범위는 그 `[[command]]`)가 서고, 항목은 색인에 남으며 `errors`에 들지 않는다. 변환이 그 항목의 행만 거부한다(`hbs_plan`). 앞의 `Missing provider or spelling` / `제공자 또는 철자 없음`은 없다(빈 `names`는 해석기가 이미 거부한다).
- **팩.** 색인이 항목마다 그 대응표의 팩(`CsvOrigin`: id, 판, 자리)을 지닌다. `origins_named`는 한 별칭을 선언한 항목들의 팩이다(둘 이상이면 충돌이고 변환의 세부가 든다). `Registry::csv_maps`는 대응표가 있는 선택된 팩마다 명령 수와 바깥 타입(그 팩이 주지 않는 타입, 타입 id 차례)을 그 타입을 주는 선택된 팩과 함께 준다(없으면 `None`). `hbs pack list`가 그것을 쓴다.
- **fixture.** `CsvCommands::from_entries(origin, entries)`는 팩 `example 0.1.0`(프로젝트 자리)의 대응표로 짓는다(`registry_csv_draft`).
- **시험.** `tests/csv_map`의 `version_3_takes_a_roles_table_for_its_param_roles`(판 3의 표, `param:`에만, 판 1·2의 거부, 원인 낱말마다). 다른 팩의 타입과 요약은 `hbs_plan`의 `tests/csv_external`이 손 레지스트리로 본다.

## 넓힌 코드 명령 (계약 변경 P2-C, ADR 0059)

[ADR 0059](../adr/0059-calc-code-commands.md)의 레지스트리 몫이다. 매니페스트의 키는 `hbs_bench.md` 35절, 인자의 결합과 따르는 차원의 정적 검사는 `hbs_plan.md`의 「따르는 차원과 계산 출처」, 실행은 `hbs_engine.md`의 「계산 코드 명령」이다. 꾸러미 CALC-N1이 구현했다. 앞의 선언(고정 단위의 출력, 고정 차원의 인자, 장비의 출처)은 모두 같은 `CommandDef`로 묶인다.

**인자 타입 낱말(코드 명령의 `params.<이름>.type`에서만).**

| 낱말 | 뜻 | 확인 |
|---|---|---|
| `quantity` | 어느 차원이든 양 하나. 받은 값의 차원이 그 호출의 그 인자의 차원이다 | `range`와 `default`를 받지 않는다(차원이 정해지지 않았다): 있으면 `value-type` |
| `like:<인자>` | `<인자>`가 받은 값과 같은 차원의 양 | `<인자>`가 그 명령의 인자가 아니거나, 양(`quantity`, `like:…`, 차원 낱말)의 인자가 아니거나, 자기 자신이거나, `like:`를 따라 고리를 이루면 `like-unknown`. `range`와 `default`를 받지 않는다 |

그 밖의 낱말(차원 낱말, `int`, `bool`, `text`, `bytes`, `address`, `path`, `image`, `unit`, 열거 `(낱말|…)`)은 27절 그대로다. 두 낱말은 타입 파일과 그룹의 `param`에서는 낱말이 아니다(`value-type`): 따르는 차원은 코드 명령의 몫이다.

**출력.**

| 선언 | 출력의 타입 | 확인 |
|---|---|---|
| `unit = "<기호>"` | 그 단위의 차원의 양(지금 그대로) | `unit-unknown` |
| `type`: `"int"`, `"bool"`, `"text"`, 열거 `"(낱말\|…)"` | 단위 없는 그 타입 | 다른 낱말은 `value-type`(범위는 `type`의 값) |
| `like = "<인자>"` | 그 인자가 받은 값의 차원의 양. 단위는 팩이 그 차원 안에서 고른다 | 그 인자가 양의 인자가 아니면 `like-unknown` |
| `like_unit = "<인자>"` | 그 `unit` 인자가 받은 단위의 양 | 그 인자의 타입이 `unit`이 아니면 `like-unknown` |
| 넷 다 없음 | | `unit-missing`(지금 그대로) |

**출처 `computed`.**

- 한 명령의 출력은 모두 `computed`이거나 모두 아니다. 섞이면 `computed-mixed`(범위는 명령의 `id` 값)다.
- `computed` 출력의 명령은 `roles`와 `effects`가 비어야 한다. 아니면 `computed-reaches-device`(범위는 `id` 값)다. 그런 명령은 장비에 닿는 길이 없으므로 효과 등급이 없고, 가드가 볼 호출이 없다.
- `computed`는 출처의 사다리 밖이다(`Origin::rank`가 그것을 다른 출처와 견주지 않는다). 계산 출력의 대조는 같음이다(`hbs_engine.md`).
- `class`는 지금처럼 `level`이나 `event`다. `calc`는 `level`을 쓴다.

**진단(`CatalogKind`에 더하는 셋).**

| 종류 | 심각도 | 층 | 범위 |
|---|---|---|---|
| `like-unknown` | error | binding | 따르는 인자를 쓴 값(`like:<인자>`의 `type` 값, 또는 출력의 `like`·`like_unit` 값) |
| `computed-mixed` | error | binding | 명령의 `id` 값 |
| `computed-reaches-device` | error | binding | 명령의 `id` 값 |

**모델(CALC-N1).** 선언 쪽: `CodeParameter`는 그대로다(`declared`가 `quantity`, `like:<인자>`를 쓴 그대로 지닌다). `CodeOutput::kind: Option<CodeOutputKind>`(`Unit(String)`, `Type(Spanned<String>)`, `Like(Spanned<Name>)`, `LikeUnit(Spanned<Name>)`)가 `unit` 자리를 대신했다(`hbs_files`가 `hbs_bench::OutputKind`를 옮긴다). 정의 쪽: 따르는 차원과 출력의 꼴은 `Param`·`Output`의 새 멤버가 아니라 그 `value_type`의 갈래다(계약이 적었던 `Follow`·`OutputShape`와 다름, 까닭은 아래): 인자 `quantity`는 `ValueType::AnyQuantity`, `like:<a>`는 `ValueType::Like(a)`, 출력 `like = "<a>"`는 `ValueType::Like(a)`(`unit` `None`), `like_unit = "<u>"`는 `ValueType::LikeUnit(u)`(`unit` `None`), `type`은 그 타입(`unit` `None`), `unit`은 지금처럼 `Quantity(차원)`과 `Some(단위)`다(`hbs_schema.md` 6절). `is_computed(def)`는 출력이 있고 모두 `computed`인 정의다. 앞의 선언으로 지은 `CommandDef`의 값은 바뀌지 않는다.

- **까닭.** `Param::value_type`은 필수 멤버라 따르는 인자를 `Follow`로 따로 두면 그 자리에 지어낸 타입을 넣어야 한다. 그러면 따르는 차원을 모르는 읽는 쪽(완성, 양식, 지식 MCP, CSV 변환)이 그 지어낸 차원으로 값을 받는다. 갈래로 두면 그 읽는 쪽은 `#[non_exhaustive]`의 와일드카드로 어느 값도 받지 않고(정직성 7), 아는 쪽(계획, 엔진, 호스트)만 호출의 차원으로 푼다. 바깥 크레이트의 구조체 식도 바뀌지 않는다.
- **타입 파일의 `computed`.** 출처 `computed`는 코드 명령의 것이다. 타입 파일의 읽기가 그것을 쓰면 `origin-unknown`이다(값 범위, 낱말 「장비의 읽기는 선언하지 않는다」). 장비가 잰 값이 계산 값으로 보이지 않게 한다.
- **차례.** 묶기는 역할, 인자(앞에서부터, `like:`의 고리와 대상은 인자를 다 읽은 뒤), 출력(앞에서부터), 그다음 `computed-mixed`, `computed-reaches-device`의 차례로 보고 첫 지적에서 멈춘다(앞의 코드 명령 진단과 같다: 선언 하나에 지적 하나, 층은 `binding`). 따르는 인자의 `range`와 `default`는 그 값에 `value-type`이다. `like:` 뒤가 이름이 아니면 `like-unknown`이다.
- **시험.** `tests/code_commands/`: 인자 낱말의 타입, `like-unknown`의 다섯 경우(없는 인자, 글 인자, 자기 자신, 둘의 고리, 이름 아님)와 범위, 따르는 인자의 `range`·`default`, 출력의 네 꼴(그리고 `float`·`voltage`·`quantity`의 `value-type`, 없음의 `unit-missing`), 출력의 `like-unknown` 넷, `computed-mixed`와 `computed-reaches-device`(역할, 효과), `is_computed`. `tests/kind/`의 표에 세 종류. 손 바이트는 `hbs_files`의 `tests/calc_declarations/`가 읽는다.

**손 기준.** `fixtures/s11/calc/pack.toml`(받는 선언 열둘, 다음 절), `refused/like_unknown.pack.toml`, `refused/computed_roles.pack.toml`, `refused/computed_mixed.pack.toml`, `refused/output_type.pack.toml`(이 절의 진단, `.diag`에 위치와 범위).

## 계산 코드 명령 팩 `calc` (계약 변경 P2-C, ADR 0059)

제품 팩 `calc`(`packs\calc\`, 판 `1.0.0`, `host_api = "^1"`, 라이선스 `MIT OR Apache-2.0`)와 그 프로그램 `hbs_cmd_calc`(`hbs-cmd-calc.exe`)의 계약이다. 매니페스트는 `fixtures/s11/calc/pack.toml`의 바이트 그대로이고 CALC-N2가 `packs/calc/pack.toml`로 실었다(나열한 파일: `pack.toml`, `bin/hbs-cmd-calc.exe`, `vectors/calc.vectors.toml`). 제품 자리의 확인은 아래 「제품 자리의 확인」이다: 실행 파일이 빌드마다 다르므로 std의 표처럼 팩 전체의 고정한 다이제스트로 확인할 수 없다.

### 제품 자리의 확인 (꾸러미 CALC-N2)

std와 같은 제품 팩의 길이다: 제품 자리(`packs\`)에 놓이고, 코드 상수의 표로 확인하고, 확인되면 `제품`(`product`)이라 허용 기록 없이 돈다(`hbs_cli`의 `launch_trust`). 다른 것은 표의 꼴 하나다(`hbs_files.md`의 「제품 팩 확인」).

- **표.** `hbs_files::PRODUCT_PROGRAM_PACKS`(`src/product.rs`)가 빌드가 짓는 프로그램을 나열하는 제품 팩을 적는다: id `calc`, 판 `1.0.0`, 프로그램 `bin/hbs-cmd-calc.exe`, 그리고 선언의 다이제스트 `sha256:8677d0e1586b55377e9a25aab3c4761ca66532a277a80a36712c31175d0ba986`. 선언의 다이제스트는 나열한 파일 가운데 프로그램을 뺀 파일(`pack.toml`, `vectors/calc.vectors.toml`)의 팩 다이제스트(`hbs_files.md` 20절의 식)다. 매니페스트가 그 안에 들므로 나열한 파일, 프로그램의 경로, 명령의 선언이 모두 고정된다. 손 다이제스트는 `fixtures/s11/calc/calc.digests`다(`sha256sum`과 `Get-FileHash`로 따로 셌다).
- **확인.** 제품 자리의 팩마다 `hbs_files::product_digest(id, 나열한 파일)`이 견줄 다이제스트를 짓고(`PRODUCT_PROGRAM_PACKS`의 id면 프로그램을 뺀 파일의 팩 다이제스트, 프로그램이 나열한 파일에 없으면 없음, 그 밖의 id면 모든 파일의 팩 다이제스트) `product_state`가 두 표에 견준다. 나열한 파일을 하나라도 읽지 못하면(프로그램이 없으면) 다이제스트가 없고 `제품(미검증)`이며 그 파일이 팩의 문제(`팩이 나열한 파일이 없다`)로 남는다.
- **보지 않는 것.** 프로그램의 바이트다. 빌드마다 달라 표에 적을 수 없다. 설치 배치에서 프로그램은 `hbs.exe`와 같은 폴더 아래(`packs\calc\bin\`)에 있고, 그 폴더를 바꿀 수 있는 사람은 `hbs.exe`도 바꿀 수 있다(소스 빌드의 앱 폴더가 아직 프로그램을 넣지 않는 것은 `runtime.md` 6.3절). 확인이 말하는 것은 "이 빌드가 기대한 선언과 벡터이고 그 프로그램 파일이 있다"이다. 실행된 프로그램의 바이트는 팩 다이제스트에 들어 레지스트리와 기록 머리(`packs[].digest`)에 남는다. 서명이 아니다.
- **저장소의 자리.** 저장소의 `packs/calc/`에는 프로그램이 없다(빌드가 짓는다). 그래서 저장소의 제품 자리를 그대로 읽으면 calc는 `제품(미검증)`이고 문제 하나가 남는다(`hbs_files`의 `tests/product_check`가 본다). 설치 배치는 프로그램을 `bin\`에 둔다: 시험의 설치는 `hbs_cli`의 시험 지원 `calc_pack`이 넣고, 소스 빌드의 앱 폴더는 `ops\build-app.*`가 지어 넣는다(`runtime.md` 6.3절).
- **팩 시험.** 제품 자리의 팩도 `hbs pack test`로 시험할 수 있다: 확인이 `제품`이면 허용 기록 없이 돌고, 아니면 아무것도 띄우지 않고 `제품 자리의 팩은 확인된 제품 팩으로만 실행한다 · <상태>`로 거부한다(`hbs_cli.md`의 「P2-C · 계산 코드 명령」).

### 프로그램 `hbs-cmd-calc.exe` (꾸러미 CALC-N2)

- **말.** stdin과 stdout의 묶음 D(`hbs_wire.md` 32절과 「P2-C」). 요청을 받은 차례로 하나씩 답하고, 답을 다 쓴 뒤에 다음 요청을 받는다. 자기 요청(콜백)을 보내지 않는다.
- **`initialize`.** 프로토콜 1만 받고 한 번만 받는다. 답의 `adapter`는 `hbs-cmd-calc`와 빌드의 패키지 판이고, `manifest_sha256`은 받은 값을 그대로 돌려준다(프로그램은 자기 팩의 파일을 읽지 않는다). `eof_deadline_ms`와 `latency_bound_ms`는 쓰지 않는다(모른다).
- **`command.run`.** 위 표의 명령 열둘이다. 결과는 `done`과 출력 `value` 하나(출처 `computed`, 시각 없음) 또는 `failed`와 까닭 낱말의 `detail`이다. 인자는 선언대로 읽는다: 빠지거나 선언 밖이거나 두 번이거나 타입이 맞지 않는 인자, `like:a`인데 `a`와 차원이 다른 인자, 역할을 준 호출은 계산하지 않고 오류 답 `rejected`와 까닭 글이다. 선언에 없는 명령과 다른 메서드는 `unsupported`다. `initialize` 전의 `command.run`도 `rejected`다. 이것들은 계산의 실패가 아니므로 닫힌 까닭 표에 들지 않는다(엔진은 그 답을 이유가 보이는 오류로 남긴다).
- **단위.** 제품 단위표(`UnitTable::product()`)의 단위만 안다. 팩이 선언한 단위의 양과 `unit` 인자는 `rejected`다(이 프로그램은 그 단위의 배율을 받지 못한다).
- **끝.** stdin이 끝나면(EOF) 그 앞의 요청에 모두 답한 뒤 출력을 닫고 종료 코드 0으로 스스로 끝난다. 연결이 깨지면(답을 쓰지 못함, 입력의 고장) stderr에 한 줄(`hbs-cmd-calc: …`)을 쓰고 1이다. 그 밖의 끝, 인자, 설정, 환경 변수는 없다. 기다림에 한도가 없다: 호스트가 실제 시간 한도로 그 프로세스 나무를 끝낸다.
- **정규식의 크기.** 컴파일한 패턴은 코드 상수 `PATTERN_SIZE_MAX`(1 MiB) 안이어야 한다. 넘으면 `pattern_invalid`다.
- **캡처한 수의 자릿수.** `capture_number`가 읽은 수도 유효숫자 12자리로 짝수 쪽 반올림한다(DRAFT-2 5.3의 자릿수: 나눗셈과 캡처). 12자리 안의 수는 그대로다. 반올림한 뒤에도 담지 못하면 `overflow`다.
- **손 대화록.** `fixtures/s11/calc/calc.transcript`(계약의 것)와 `fixtures/s11/calc/program.transcript`(CALC-N2가 손으로 썼다: `initialize` 전의 실행, 까닭 넷, 그 뒤의 `done`, 거부하는 요청 넷).

### 명령

모든 명령은 `sim = "host_only"`이고 역할과 효과가 없으며 출력은 `value` 하나, 출처 `computed`, 부류 `level`이다.

| id | 인자 | 출력 | 값 |
|---|---|---|---|
| `calc.diff@1` | `a: quantity`, `b: like:a` | like `a` | `a − b` |
| `calc.sum@1` | `a: quantity`, `b: like:a` | like `a` | `a + b` |
| `calc.abs_diff@1` | `a: quantity`, `b: like:a` | like `a` | `a − b`의 절댓값 |
| `calc.scale@1` | `value: quantity`, `factor: ratio` | like `value` | `value × factor`(비율의 순수한 수: `150 %`는 1.5) |
| `calc.ratio@1` | `a: quantity`, `b: like:a` | `%` | `a ÷ b × 100` |
| `calc.power@1` | `voltage: voltage`, `current: current` | `W` | `voltage × current` |
| `calc.resistance@1` | `voltage: voltage`, `current: current` | `ohm` | `voltage ÷ current` |
| `calc.from_count@1` | `count: int`, `lsb: quantity` | like `lsb` | `count × lsb` |
| `calc.bits@1` | `value: int`, `mask: int`, `shift: int`(범위 `0 .. 127`, 기본 `0`) | `int` | `(value AND mask) >> shift` |
| `calc.matches@1` | `text: text`, `pattern: text` | `bool` | 정규식이 글의 어디든 맞으면 참 |
| `calc.capture_number@1` | `text: text`, `pattern: text`, `unit: unit` | like_unit `unit` | 첫 맞음의 캡처 무리 하나를 십진수로 읽은 그 단위의 양 |
| `calc.capture_int@1` | `text: text`, `pattern: text`, `base: (dec\|hex)`(기본 `dec`) | `int` | 첫 맞음의 캡처 무리 하나를 그 진법으로 읽은 정수 |

### 수와 단위

- 수는 `hbs_schema::Decimal`(가수 `i128`, 자릿수 `Decimal::MAX_SCALE`까지)과 정수 `i128`로 정확히 계산한다. 부동소수를 거치지 않는다. 담지 못하면 실패 `overflow`다.
- **단위.** `diff`, `sum`, `abs_diff`의 결과는 `a`의 단위다: `b`를 `a`의 단위로 정확히 바꾼다(배율의 비가 유한 십진수여야 한다. `1 min`과 `1 s`는 `1 s`가 `1/60 min`이라 실패 `inexact_unit`). `scale`과 `from_count`의 결과는 그 양 인자(`value`, `lsb`)의 단위다. `ratio`, `power`, `resistance`는 기준 단위로 바꿔 계산하고 선언한 단위(`%`, `W`, `ohm`)로 낸다.
- **온도.** 온도의 영점은 배율로 말할 수 없다(`hbs_schema.md` 4절). 단위가 다른 두 온도(`degC`와 `K`)의 `diff`, `sum`, `abs_diff`, 그리고 온도의 `scale`, `ratio`는 실패 `temperature`다. 같은 단위 두 온도의 차와 합은 된다.
- **나눗셈.** `ratio`와 `resistance`는 유효숫자 12자리로 짝수 쪽 반올림이다. 0으로 나누면 실패 `division_by_zero`다.
- **결과의 철자.** 값의 정규형이다: 소수부 끝의 0을 지우고, 소수부가 없으면 소수점이 없고, 0은 `0`이고 `-0`이 없다(`3.00`이 아니라 `3`, `21.50`이 아니라 `21.5`). 계산에는 사람이 쓴 자릿수가 없으므로 같은 계산이 같은 바이트를 낸다.
- **비트.** `value`와 `mask`는 0 이상이어야 하고 `shift`는 0~127이다. 아니면 실패 `out_of_range`다.

### 정규식

- 크레이트는 `regex`다(선형 시간, 역참조와 둘러보기가 없다. 문법은 그 크레이트 판의 문법이다). 패턴은 코드 상수 크기 한도 안에서 컴파일한다. 컴파일하지 못하면 실패 `pattern_invalid`다.
- `matches`는 맞음을 찾는다(양 끝을 고정하지 않는다: 언어의 `matches`와 다르다. 이름이 같은 까닭은 도움말이 적는다).
- `capture_number`와 `capture_int`의 패턴은 캡처 무리가 정확히 하나여야 한다. 아니면 `pattern_invalid`다. 맞음이 없거나 그 무리가 맞음에 들지 않으면 `no_capture`다.
- `capture_number`는 그 무리의 글을 `Decimal::parse`의 문법으로 읽는다(부호, 소수점. 앞자리 0은 받는다: 장비가 쓴 글이다). 아니면 `not_a_number`다.
- `capture_int`는 `dec`이면 선택 부호와 십진 숫자, `hex`이면 선택 `0x`·`0X`와 16진 숫자(대소문자)다. 앞자리 0을 받는다. 아니면 `not_a_number`, `i128`에 담지 못하면 `overflow`다.

### 실패와 그 까닭

실패한 호출은 `outcome` `failed`, 빈 `outputs`, `detail`에 까닭 낱말 하나다(묶음 D의 「P2-C」). 낱말은 닫힌 표다: `overflow`, `division_by_zero`, `inexact_unit`, `temperature`, `out_of_range`, `pattern_invalid`, `no_capture`, `not_a_number`. 0, 빈 글, 거짓으로 바꾸지 않는다. 엔진은 그 줄을 이유가 보이는 오류로 남긴다(`let`이면 그 이름에 값이 없다).

### 손 계산 벡터 (`command_vectors`)

`fixtures/s11/calc/calc.vectors.toml`이 기준이고 CALC-N2가 `packs/calc/vectors/calc.vectors.toml`로 싣는다. 꼴(팩이 `command_vectors`로 나열하는 파일 모두의 꼴):

| 키 | 값 | 뜻 |
|---|---|---|
| `schema` | 1 | 판 |
| `[[case]]` | 표의 배열 | 사례 하나 |
| `case.command` | 글 | 그 팩이 선언한 코드 명령의 id(`<이름>@<major>`) |
| `case.args` | 표 | 인자 이름마다 묶음 D의 값 꼴(`{ value = "12000", unit = "mV" }`, `{ value = "3", as = "int" }`, `{ value = true, as = "bool" }`, `{ value = "…", as = "text" }`, `{ value = "mV", as = "unit" }`, 낱말 `{ value = "dec" }`) |
| `case.outputs` | 표 | 기대한 출력 이름마다 같은 꼴의 값. 출처는 선언의 것(`calc`는 `computed`)이라 적지 않는다 |
| `case.failed` | 글 | 기대한 실패의 까닭 낱말. `outputs`와 정확히 하나만 있다 |

`hbs pack test`는 사례마다 `command.run` 하나를 보내고 답의 `outcome`, 출력의 값(바이트가 아니라 값의 철자: 정규형의 수, 단위 기호, `as`), 출처, 시각 없음, `detail`의 낱말을 견준다(`conformance.md`의 「손 계산 벡터」). 손 계산 벡터는 31개이고 명령마다 하나 이상이며 까닭 여덟 가운데 일곱(`overflow`는 손으로 쓸 수 있는 작은 사례가 없어 CALC-N2의 단위 시험이 본다)을 덮는다.

### 시험(구현 꾸러미)

CALC-N1(구현함): 넓힌 선언의 표마다 행마다(`hbs_catalog`의 `tests/code_commands/`), 받는 선언 열둘의 `CommandDef`와 거부 다섯(`fixtures/s11/calc/refused/`)의 진단(`hbs_files`의 `tests/calc_declarations/`: 매니페스트를 바이트에서 읽고 적재기와 `Registry::build`로 묶는다). CALC-N2(구현함):
- `hbs_cmd_calc`: 단위 시험(`src/calc.rs`, `number.rs`, `pattern.rs`)이 명령마다의 값과 까닭 여덟을 저마다의 낱말로 본다(`overflow` 포함), 유효숫자 12자리의 짝수 쪽 반올림(동점이 그대로인 것, 올라가는 것, 나머지가 동점을 깨는 것, 9의 올림), 정규형 철자, 캡처한 수와 정수의 문법, 패턴 크기 한도, 선언 밖의 인자의 거부. 프로세스 시험 `tests/process`(감독된 일꾼에서 입력을 다 쓰고 닫은 실행): 손 대화록 `calc.transcript`에 바이트 그대로 답함, `program.transcript`(까닭 넷의 `detail`과 거부 넷), stdin이 끝나면 종료 코드 0(아무것도 묻지 않았을 때와 답한 뒤).
- `hbs_files`의 `tests/product_check`: 표의 calc와 손 다이제스트(`calc.digests`), `packs/calc/`의 바이트가 `fixtures/s11/calc/`의 것, 프로그램이 다른 두 사본 모두 `제품`, 프로그램이 없으면·선언이 한 바이트 다르면·판이 다르면 `제품(미검증)`, `product_digest`.
- `hbs_cli`의 `tests/calc/product.rs`: 제품 자리의 calc(저장소의 팩과 실제 `hbs-cmd-calc.exe`)의 `hbs pack test`가 형식 벡터 열둘과 손 계산 벡터 31을 통과함, 손 사례가 답과 다르면 그 사례만 까닭과 함께 실패(종료 1), 선언이 바뀐 제품 calc는 띄우지 않음, `calc.hbt`의 시뮬레이션 실행이 `calc.run.jsonl`과 같음(머리의 calc는 `product`). `src/packs/command_vectors.rs`의 단위 시험: 벡터 파일의 읽기, 꼴이 아닌 파일의 거부, 철자로 견주기. 정규식 크레이트가 이 크레이트에만 있음은 gate의 `regex-only-in-calc`가 본다.

## SLOT-C · 키워드 둘과 대응표 판 4 (계약 변경 SLOT-C, ADR 0067)

[ADR 0067](../adr/0067-slot-time-and-ordered-expectations.md)의 이 크레이트 몫이다.

- **키워드 `slot`, `then`.** 25절의 표에 두 줄(`slot`은 `step` 뒤, `then`은 `expect` 뒤, 설계 6.2절의 차례)을 더했다. `KEYWORD_ENTRIES`(33줄)와 `keyword_entry`의 갈래는 꾸러미 SLOT-N1이 `hbs_script::Keyword::Slot`·`Then`과 `hbs_workspace`의 작성 목록 짝과 함께 한 변경에서 더한다(`Keyword`는 이 크레이트와 `hbs_workspace`가 빠짐없이 짝짓는 열거다, ADR 0056 결정 2). SLOT-C 뒤 SLOT-N1 전까지 `tests/keywords`의 근거 시험 둘(`the_table_is_the_one_of_the_description_document`, `the_keywords_are_those_of_design_6_2_in_its_order`)은 표와 설계 6.2의 목록에서 두 낱말을 빼고 견주었다. SLOT-N1이 두 줄(`slot` 「슬롯」, `then` 「순서 기대」, 25절 표의 글 그대로)과 영어 글을 더하고 그 빼기를 지웠다: 두 시험은 표 전체, 설계 6.2의 33개 전체와 견준다. 낱말 `at end`는 줄 안의 낱말이라 이 표에 없다.
- **대응표 판 4.** `version = 4`는 판 3의 모든 키를 받고 기대의 `observe`에 `"absent"`를 더한다(`scenario-csv.md`의 「대응표 판 4」). 표면은 SLOT-N3이 더한다: `CsvKind::Absent`(철자 `absent`), 선언 오류의 원인 `absent / expected`(`expected`, `expected_min`, `expected_max`를 이음)와 `absent / event`(읽기가 사건이 아님, 레지스트리로 본다), 최상위 오류의 글 `Expected version 1, 2, 3 or 4 and known root keys` / `판 1, 2, 3, 4와 선언된 최상위 키가 필요함`. 판 1~3의 `absent`는 원인 `kind / observe`다. SLOT-C 뒤 SLOT-N3 전의 복호기는 판 4를 모르는 판으로 거부했다. SLOT-N3이 표면을 더했다: `CsvKind::Absent`, 판 4(`version = 4`는 판 3처럼 `[roles]`도 받는다), 원인 `absent / expected`(진단 범위는 `params`의 값), 최상위 글의 넷째 판. `absent / event`는 레지스트리가 있는 변환이 그 항목의 행에 낸다(`hbs_plan::scenario_csv`, 세부 `<첫 별칭> · absent / event`).
- **손 기준.** `fixtures/s13/slot/csv/slot-map.toml`(판 4, 받음), `absent-expected-map.toml`(판 4, `absent / expected`), `absent-v3-map.toml`(판 3의 `absent`, `kind / observe`). 시험은 SLOT-N3의 `tests/csv_map`의 `version_4_takes_an_absence_with_its_filters_only`다(손 나무가 손 명령으로 복호되고, 두 파일이 그 원인으로 거부되며, 판 1~3의 `absent`와 범위를 잇는 `absent`도 거부된다).
- **고정물(SLOT-N3).** `fixtures`에 `TEXT_CSV_SLOT_MAP`, `tree_csv_slot_map`, `csv_slot_commands`, `registry_csv_slot`(std의 여섯 타입과 대응표만 가진 팩 `slots`의 판 4 대응표), `registry_csv_slot_with`(명령을 더함), `TEXT_CSV_ABSENT_EXPECTED_MAP`과 `tree_csv_absent_expected_map`, `TEXT_CSV_ABSENT_V3_MAP`과 `tree_csv_absent_v3_map`을 더했다. 모두 손으로 만든 값이고 TOML 읽기를 부르지 않는다.

## P3-C1 · 세션, 집계 읽기, 아티팩트, 비밀 인자의 선언 (계약 변경 P3-C1, ADR 0061, ADR 0062)

[ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md)과 [ADR 0062](../adr/0062-secrets-and-masking.md)의 이 크레이트 몫이다(설계 3장). 타입 파일이 넷째 멤버 종류 세션, 집계 읽기, 아티팩트, 민감한 읽기, `secret`·`table` 인자, 스트림의 `max_rate`, 쌍둥이의 세션과 집계 원시를 선언한다. 언어의 꼴은 [hbs_script.md](hbs_script.md) 33절, 결합과 정적 검사는 [hbs_plan.md](hbs_plan.md)의 「P3-C1」, 쌍둥이의 뜻은 [hbs_sim.md](hbs_sim.md)의 「P3-C1」이다. 전송(묶음 E), 집계의 근거 `basis`, 아티팩트의 결과와 기록(판 7), 매니페스트의 코드 명령 `artifacts`는 P3-C2다. 구현은 꾸러미 P3-N1이다.

### 표면

이 꾸러미(P3-C1)가 둔 것(`hbs_catalog::session`, 평범한 자료):

```rust
pub const MAX_LIVE_SESSIONS: u32 = 16;            // max_live의 위 끝
pub const MAX_ARTIFACT_BYTES: u64 = 1 << 30;      // max_bytes의 위 끝(1 GiB)
pub const MAX_TABLE_ROWS: u32 = 100_000;          // 표 파일의 행
pub const STATE: &str = "state";                  // 핸들 읽기 h.state의 필드 이름
pub enum SessionState { Running, Finished, Failed, Stopped, Unknown }   // + Copy, Hash. as_str, parse, ALL
pub fn state_field() -> ReadingField;             // 진짜: 필드 state, 열거 다섯, not_known [unknown]
pub enum Resides { Adapter, Device }              // + Copy. as_str
pub enum Ends { UntilStop, ByItself }             // + Copy. as_str
pub struct Session { pub name: Name, pub group: Option<Name>, pub effect: EffectClass, pub resides: Resides,
    pub ends: Ends, pub max_live: u32, pub params: Vec<Param>, pub update: Vec<Name>, pub fields: Vec<SessionField>,
    pub poll_period: Option<Nanos>, pub stopped_by: Option<Name>, pub tables: Vec<TableParam>,
    pub artifacts: Vec<ArtifactDecl>, pub title: Option<String>, pub help: Option<String> }
pub struct SessionField { pub field: ReadingField, pub origin: Origin }
pub struct TableParam { pub param: Name, pub columns: Vec<TableColumn> }
pub struct TableColumn { pub name: Name, pub value_type: ValueType }
pub struct Aggregate { pub of: Name, pub over: Name }
pub struct ArtifactDecl { pub name: Name, pub media: String, pub max_bytes: u64 }
pub struct TwinSession { pub session: Name, pub every: Option<TwinExpr>, pub lasts: Option<TwinExpr>,
    pub set: Vec<(Name, TwinExpr)>, pub emit: Vec<TwinEmit>, pub fields: Vec<(Name, TwinSessionValue)> }
pub enum TwinSessionValue { Expr(TwinExpr), Ticks }
pub enum TwinAggregate { Count, Min { field: Name }, Max { field: Name }, MaxGap }
pub struct ResourceDecls { pub sessions: Vec<Session>, pub aggregates: Vec<(Name, Aggregate)>,
    pub sensitive: Vec<Name>, pub verb_artifacts: Vec<(Name, Vec<ArtifactDecl>)>,
    pub max_rates: Vec<(Name, Quantity)>, pub twin_sessions: Vec<TwinSession>,
    pub twin_aggregates: Vec<(Name, Vec<(Name, TwinAggregate)>)> }      // + Default
impl ResourceDecls { pub fn none() -> Self; pub fn session(&self, &Name) -> Option<&Session>;
    pub fn aggregate(&self, &Name) -> Option<&Aggregate>; pub fn is_sensitive(&self, &Name) -> bool; }   // 진짜
pub enum ResourceError { NotInThisStage }                                // P3-N1이 없앤다
pub fn decode_resources(tree: &Tree, units: &UnitTable) -> Result<ResourceDecls, ResourceError>;   // 골격
```

- 파생 trait은 2절 그대로(`Clone, Debug, PartialEq, Eq`)이고 표시한 것은 더 있다.
- P3-C1 뒤의 복호기는 새 키를 모른다: `session`, `aggregate`, `artifacts`, `sensitive`, `max_rate`, 쌍둥이의 `session`은 `key-unknown`, 낱말 `secret`·`table`과 쌍둥이 읽기의 집계 필드(`{ aggregate = … }`)는 `value-type`, 레벨 읽기의 인자의 `filter`는 `key-unknown`이다. 그런 파일은 값을 내지 않는다(5.4절).

**P3-N1이 더하는 것.** 레지스트리 모델의 멤버 하나 `DeviceType::resources: ResourceDecls`(복호기가 채운다. 새 키가 없는 파일은 `ResourceDecls::none()`). 멤버를 하나로 둔 까닭은 W-3이다: `Reading`, `Verb`, `Param`, `Stream`, `Twin`의 구조체 글자가 여러 크레이트에 있어(16.1절, 26.3절의 `span`과 같은 까닭) 멤버마다 더하면 그 크레이트가 모두 깨진다. `DeviceType`의 글자가 있는 곳(글자 훑기로 본 크레이트: `hbs_cli`, `hbs_engine`, `hbs_knowledge_mcp`, `hbs_plan`, `hbs_sim`, `hbs_view_monitor`, `hbs_wire`)은 같은 변경에서 `ResourceDecls::none()`을 채운다. `CatalogKind`의 끝에 아래 「진단」의 두 종류. `decode_resources`의 본문(그 값이 `DeviceType::resources`다)과 `ResourceError`의 삭제. 빌더(`fixtures::device_type`)는 `none()`을 채운다.

### 타입 파일의 키 (16.5절에 더함)

**세션** `[session.<s>]`, `[group.<g>.session.<s>]`(뿌리와 그룹 표의 새 키 `session`):

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `effect` | 문자열 | 예 | 효과 등급 철자 하나(`Always`). `de_energize`와 표 꼴(`{ toward_safe, otherwise }`)은 `value-type`: 세션은 어느 역할에서도 안전 쪽 동작이 아니다 |
| `resides` | 문자열 | 예 | `adapter`, `device`. 다른 글은 `value-type` |
| `ends` | 문자열 | 예 | `until_stop`, `self`. 다른 글은 `value-type` |
| `max_live` | 정수 | 예 | 1~`MAX_LIVE_SESSIONS`(16). 밖이면 `value-type`. 끝점(채널마다의 타입이면 채널)마다 동시에 사는 이 선언의 세션 수다 |
| `param` | 표 | 아니오 | 인자 이름마다 인자 표(16.5절). 세션의 인자만 `type = "table"`을 받는다(아래) |
| `update` | 문자열 배열 | 아니오 | 도는 중에 바꿀 수 있는 인자: 이 세션의 인자(`param-unknown`), 겹치면 뒤의 것이 `member-duplicate` |
| `field` | 표 | 아니오 | 필드 이름마다 필드 표: 16.5절의 필드 꼴(`unit`, `values`, `type` 가운데 하나, `limit`, `not_known`)에 `origin`(필수, 출처 철자, `origin-unknown`)을 더한다. 이름 `state`는 `member-duplicate`(핸들 읽기 `h.state`의 자리) |
| `poll_period` | 문자열 | 필드가 있으면 예 | 4.3절의 시간. 필드가 없으면 `key-unknown`, 있는데 없으면 세션 표의 `key-missing` |
| `stopped_by` | 문자열 | `resides = "device"`이면 예 | 이 타입의 동작(`member-unknown`). 아래 「멈추는 동작」 |
| `artifacts` | 표 배열 | 아니오 | 아래 「아티팩트」 |
| `title`, `help` | 문자열 | 아니오 | 없으면 제공 안 됨 |

- 세션은 동작, 읽기, 스트림과 한 이름공간이다(16.1절의 불변식에 더함. 겹치면 `member-duplicate`, 범위는 뒤의 세션 표의 키).
- **멈추는 동작**(`session-stop-unfit`). `resides = "device"`인 세션은 `stopped_by`를 가진다: 그 동작은 같은 그룹(둘 다 기본이거나 같은 그룹)이고, 모든 역할에서 `de_energize`(`Always(DeEnergize)`, 또는 `BySafeSide`의 두 쪽이 다 `DeEnergize`)이며, 매개변수가 없다. 없으면 `resides` 값에, 맞지 않으면 `stopped_by` 값에 `session-stop-unfit`이다. `resides = "adapter"`인 세션의 `stopped_by`도 그 값에 `session-stop-unfit`이다(어댑터와 함께 끝나는 세션에는 멈추는 동작이 따로 없다). 그 동작은 엔진이 안전 계획에 싣고 safe-only 재시작 뒤의 `device.safe`가 보낸다(P3-C2). 26.2절의 `released_by` 규칙과 따로다: 세션은 동작이 아니다.

**표 인자** `type = "table"`(세션의 인자만, 그 밖의 인자는 `value-type`): 키 `columns`(필수, 없으면 인자 표의 `key-missing`)와 `help`만 받는다. 그 밖의 인자 키(`default`, `range`, `limit`, `filter`, `primary`)는 `key-conflict`다. `columns`는 하나 이상 열여섯 이하의 `{ name, type }` 표 배열이고, `name`은 이름(`name-invalid`, 겹치면 `member-duplicate`), `type`은 양의 차원 낱말, `duration`, `int`, `bool`, 열거(`(a|b)`)다(그 밖은 `value-type`). `columns`는 `table`이 아닌 인자에서 `key-unknown`이다.

- 표 파일(ADR 0061 결정 7): 값은 `'경로'`(그 경로를 적은 파일의 폴더 기준, 구분자 `/`)이고 프로젝트에 커밋된 UTF-8 CSV다. 첫 행은 열 이름을 선언 차례 그대로 쉼표로 이은 것이고, 나머지 행은 칸마다 그 열 타입의 `.hbt` 값 꼴(따옴표 없는 꼴: 양 `100ms`, 수, `0x`, `true`/`false`, 열거 낱말)이며, 행은 `MAX_TABLE_ROWS`까지다. 파일의 바이트를 실행 입력과 다이제스트에 싣는 것은 P3-C2, 그 꼴을 보는 결합의 검사는 `hbs_plan.md`의 「P3-C1」(`table-file-invalid`)이다.

**비밀 인자** `type = "secret"`(ADR 0062): 동작, 세션, 스트림의 인자에서 받는다. 읽기의 인자, 필드, 출력, 쌍둥이의 표와 상태 변수에서는 `value-type`이다. `default`, `range`, `limit`, `filter`와 함께면 뒤의 키가 `key-conflict`다(타입 파일에 비밀의 글자가 서지 않는다). `primary`는 받는다. 값 타입은 `ValueType::Secret`이다([hbs_schema.md](hbs_schema.md)의 「P3-C1」).

**읽기**(16.5절의 읽기 표에 더함):

| 키 | TOML | 필수 | 내용 |
|---|---|---|---|
| `aggregate` | 표 | 아니오 | `{ of, over }`, 둘 다 필수인 이름(`key-missing`, `name-invalid`, 그 밖의 키는 `key-unknown`). 아래 「집계」 |
| `sensitive` | 참거짓 | 아니오 | 참이면 민감한 읽기(ADR 0062). 다른 꼴은 `value-type`. 없으면 거짓 |

- **집계**(`aggregate-invalid`). 집계 읽기는 레벨이다(`class = "level"`, 아니면 `aggregate` 키에 `aggregate-invalid`이고 그 안을 더 보지 않는다). 파생 읽기의 `from`, `extract`와 함께면 `key-conflict`다. `of`는 이 타입의 읽기(`member-unknown`)이고 사건 읽기이며 파생이 아니다(아니면 `of` 값에 `aggregate-invalid`). `over`는 이 읽기의 인자(`param-unknown`)이고 그 타입이 `duration`이다(아니면 `over` 값에 `aggregate-invalid`). 집계 읽기의 인자에는 `filter`를 쓸 수 있고 그 값은 `of` 읽기의 필드다(`field-unknown`). 그 인자의 타입은 그 사건 필드의 타입이다(열거끼리는 낱말 목록이 달라도 받는다). 다르면 `filter` 값에 `aggregate-invalid`다: 타입이 다른 값은 같을 수 없어 언제나 0개로 센다. 쌍둥이가 없는 타입(`twin = "none"`)도 같다. 필드는 16.5절의 꼴 그대로다(`count`는 `int`, 틈은 시간, 최소와 최대는 사건 필드의 타입이라는 맞춤은 쌍둥이의 원시가 본다).
- 집계 읽기의 답(전송의 `basis`)과 판정 규칙(잃은 표본, 덮지 못한 구간은 판정 불가)은 P3-C2와 엔진(P3-N2)의 것이다.

**스트림**(16.5절의 스트림 표에 더함): `max_rate`(문자열, 선택). 4.3절의 시간과 같은 표로 읽는 양이고 차원은 진동수다(`dimension-mismatch`). 0이면 `value-type`. 계획의 `capture-lines-exceeded`가 쓴다.

**아티팩트** `artifacts = [{ name, media, max_bytes }]`: 동작 표와 세션 표에서 받는다(읽기, 스트림, 그룹, 쌍둥이 표에서는 `key-unknown`). 표 배열이고 원소마다 셋 다 필수다(원소의 `key-missing`, 그 밖의 키는 `key-unknown`, 표가 아닌 원소는 `value-type`).

- `name`: 이름(`name-invalid`). 한 멤버 안에서 겹치면 뒤의 것이 `member-duplicate`다.
- `media`: `<type>/<subtype>` 꼴의 글, 두 조각 모두 `[A-Za-z0-9!#$&^_.+-]`의 글자 하나 이상(RFC 6838의 이름 글자). 아니면 `value-type`. 그 뜻을 읽지 않는다.
- `max_bytes`: 정수 1~`MAX_ARTIFACT_BYTES`. 밖이면 `value-type`.
- 코드 명령의 `artifacts`는 매니페스트(`hbs_bench`)의 키이고 P3-C2가 같은 꼴로 적는다.

### 쌍둥이 (16.6절에 더함)

**세션** `[twin.session.<s>]`(쌍둥이 표의 새 키 `session`): `<s>`는 이 타입의 세션(`twin-name-unknown`).

| 키 | TOML | 내용 |
|---|---|---|
| `every` | 문자열 | 틱의 주기: 식 `{p}`(그 세션의 `duration` 인자, 아니면 `twin-name-unknown`) 또는 0보다 큰 시간 리터럴(아니면 `value-type`). 없으면 틱이 없다 |
| `lasts` | 문자열 | `every`와 같은 꼴. `ends = "self"`인 세션에 필수(없으면 그 표의 `key-missing`), `until_stop`인 세션에서는 `key-unknown` |
| `set` | 표 | 틱마다 상태 변수에 대입(16.6절의 식, `twin-name-unknown`) |
| `emit` | 표 | 틱마다 내는 사건(16.6절의 `emit`) |
| `fields` | 표 | 세션의 필드(`twin-name-unknown`)마다 식(16.6절) 또는 `{ count = "ticks" }`(시작 뒤의 틱 수. 다른 낱말은 `value-type`) |

- **값의 타입**(P3-N2K). `set`, `emit`, `fields`가 주는 값은 그 자리(상태 변수, 사건 필드, 세션 필드)에 맞는다. 맞음은 세계가 보는 것과 같다(`hbs_sim.md` 4.2절과 4.6절의 「식의 맞음」): `set`에는 표(`<표>[<식>]`)를 쓸 수 없고, 틱 수의 필드는 `int`다. 맞지 않으면 그 값에 `value-type`이다. 낱말 변수는 어느 열거 자리에도 맞는다(그 낱말이 목록 안인지는 읽을 때 본다). 지적이 있는 쌍둥이 세션은 보지 않고, 복호되지 않은 세션, 읽기, 변수, 표에 대어 보지 않는다(원칙 3).
- 세션 식의 `{p}`는 그 세션의 인자다. `secret` 인자는 쌍둥이의 식에 쓸 수 없다(`twin-name-unknown`, 동작의 `{p}`도 같다: 시뮬레이션은 비밀의 값을 모른다, ADR 0062 결정 8).
- 쌍둥이 선언이 없는 세션은 시뮬레이션할 수 없다(사전 점검, `hbs_plan.md`의 「P3-C1」).
- **완전성**(16.9절에 더함). 쌍둥이가 `resides = "device"`인 세션을 선언하면 그 `stopped_by` 동작의 `[twin.verb.<동작>]`도 있어야 한다. 없으면 `twin-incomplete`(범위는 `twin` 키).

**집계 원시**: 쌍둥이 읽기 표 `[twin.reading.<r>]`에서 `r`이 집계 읽기이면 `fields`만 받고(`when`, `value`, `case`, `otherwise`는 `key-conflict`) 필드마다 `{ aggregate = "<낱말>" }` 또는 `{ aggregate = "<낱말>", field = "<사건 필드>" }`를 쓴다.

| 낱말 | `field` | 필드의 타입 | 값 |
|---|---|---|---|
| `count` | 없음(`key-unknown`) | `int` | 창 안의 항목 수 |
| `min`, `max` | 필수(`of` 읽기의 필드, `twin-name-unknown`) | 그 사건 필드의 타입이고, 정수나 양 | 그 필드를 가진 창 안 항목의 최소, 최대. 없으면 값이 없다 |
| `max_gap` | 없음 | 시간. 그 단위는 ns의 정수배인 시간을 늘 정확히 나타낸다(`min`, `h`는 아니다) | 창의 시작, 항목들, 창의 끝 사이의 가장 긴 틈 |

- 다른 낱말, 맞지 않는 타입과 단위는 `aggregate` 값에 `value-type`이다. 단위는 배율로 본다(팩의 단위도 같다). 정확하지 않은 단위는 실행 중에 그 집계의 답 전체를 오류로 만든다(`hbs_sim.md`의 「집계 원시의 뜻」). 집계 읽기가 아닌 읽기의 `fields`에 이 꼴을 쓰면 `value-type`이다(지금처럼 식이 아니다).
- 뜻(창, 거르기, 한도 있는 이력, 근거)은 [hbs_sim.md](hbs_sim.md)의 「P3-C1」이다.

### 이름 참조 (16.10절에 더함)

| 쓰인 곳 | 가리켜야 하는 것 | 아니면 |
|---|---|---|
| 세션의 `update` 원소 | 그 세션의 인자 | `param-unknown` |
| 세션의 `stopped_by` | 이 타입의 동작, 그리고 「멈추는 동작」의 규칙 | `member-unknown`, `session-stop-unfit` |
| 읽기의 `aggregate.of` | 이 타입의 파생이 아닌 사건 읽기 | `member-unknown`, `aggregate-invalid` |
| 읽기의 `aggregate.over` | 그 읽기의 `duration` 인자 | `param-unknown`, `aggregate-invalid` |
| 집계 읽기의 인자의 `filter` | `of` 읽기의 필드, 그리고 인자와 같은 타입 | `field-unknown`, `aggregate-invalid` |
| 쌍둥이의 `session` 키 | 이 타입의 세션 | `twin-name-unknown` |
| 쌍둥이 세션의 `{p}`, `fields`의 키 | 그 세션의 `secret`이 아닌 인자, 그 세션의 필드 | `twin-name-unknown` |
| 쌍둥이 집계의 `field` | `of` 읽기의 필드 | `twin-name-unknown` |

### 진단 (16.11절의 표에 P3-N1이 더함)

| 이름 | 층 | 무엇 | 범위 |
|---|---|---|---|
| `session-stop-unfit` | `binding` | 「멈추는 동작」의 규칙을 어긴 세션 | `resides` 값(멈추는 동작이 없는 device 세션) 또는 `stopped_by` 값 |
| `aggregate-invalid` | `binding` | 레벨이 아닌 집계 읽기, 사건이 아니거나 파생인 `of`, `duration`이 아닌 `over`, 인자와 사건 필드의 타입이 다른 `filter` | `aggregate` 키, 또는 `of`·`over`·`filter` 값 |

- 모두 심각도 `error`다. 그 밖의 지적은 1단계와 계약 24의 종류를 같은 뜻으로 쓴다(`key-unknown`, `key-missing`, `key-conflict`, `value-type`, `dimension-mismatch`, `member-duplicate`, `member-unknown`, `param-unknown`, `field-unknown`, `twin-name-unknown`, `twin-incomplete`).
- 5.1절의 원칙 3(깨진 자리에 대어 보지 않는다)이 그대로다. 예: 레벨이 아닌 집계 읽기는 `aggregate` 키의 지적 하나이고 `of`, `over`를 보지 않는다.

### 레지스트리와 키워드 표

- **멤버 명령**(23.5절). 세션은 완성과 카탈로그가 `start <역할>.` 뒤에 내는 멤버다(스트림과 같은 자리). `CommandDef`에 갈래를 더할지, 스트림의 꼴(`CommandKind::Member`)로 낼지는 P3-N1이 정하고 보고한다. 검색(23.7절)은 세션의 이름, 제목, 도움말을 본다.
- **제품이 정의하지 않은 세션.** 팩 타입의 세션은 무장에서 `energize` 이상으로 친다(설계 3장의 벤더 동작과 같은 규칙, 엔진 P3-N2). 레지스트리는 그 표지를 지어내지 않는다: 그 판단은 타입의 팩 자리(`PackPlace`)에서 온다.
- **키워드 표**(25절). P3-N1이 25절의 표에 `update` 줄(`start` 뒤, 설계 6.2절의 차례)을 더한다: 제목 「갱신」, 도움말 「도는 세션의 선언된 인자를 바꾼다. 멈췄다 다시 시작하지 않는다」(영어 글은 P3-N1). P3-C1은 25절의 표를 바꾸지 않았다(`the_table_is_the_one_of_the_description_document`가 표와 상수를 견준다). `KEYWORD_ENTRIES`(34줄)와 `keyword_entry`의 갈래는 P3-N1이 `hbs_script::Keyword::Update`, `hbs_workspace`의 작성 목록 짝과 한 변경에서 더한다(`Keyword`는 이 크레이트와 `hbs_workspace`가 빠짐없이 짝짓는 열거다, 「SLOT-C」의 전례). P3-C1은 `Keyword`에 갈래를 더하지 않는다. 그동안 `tests/keywords`의 `the_keywords_are_those_of_design_6_2_in_its_order`는 설계 6.2의 목록에서 `update`를 빼고 견주고 그 낱말이 목록에 있는지 본다(P3-N1이 그 빼기를 지운다).

### 손 기준과 시험

| 파일 | 판 | 무엇 |
|---|---|---|
| `fixtures/s15/session/pack/pack.toml`, `pack/types/bus.type.toml` | 매니페스트 0.1.0, `type = "rig.bus@1"` | 모든 새 키: 세션 셋(`periodic`: adapter·until_stop·`update`·필드, `burst`: adapter·self, `profile`: device·self·`stopped_by`·표 인자·아티팩트), 집계 읽기 `rate`(`filter`, 필드 셋), 동작 `dump`의 아티팩트, `secret` 인자, 민감한 읽기 `seed`, 스트림의 `max_rate`, 쌍둥이 세션 둘과 집계 원시 셋. 시험의 `tree_of`가 읽는 좁은 꼴이다(19.1절) |
| `fixtures/s15/session/pack/decl.cases` | 첫 줄 `hbs-session-decl 1` | 그 파일을 한 자리 바꾼 사례 쉰다섯(P3-N2K가 아홉을 더했다)과 받는 사례 하나: 종류, 층, 자리(키 경로). 꼴은 파일 머리의 주석이다 |

- P3-C1의 시험(`tests/session_stage`): `the_decoder_of_this_stage_refuses_only_the_new_forms`(지금 복호기는 값을 내지 않고, 지적은 모두 새 꼴의 `key-unknown`·`value-type`이며 새 꼴마다 하나 이상), `the_hand_cases_edit_the_file_once_and_name_written_places`(사례의 바꿈이 한 자리, 종류와 층의 짝, 자리의 끝 키가 바뀐 글에 있음), `the_decoder_of_the_declarations_is_a_skeleton`, `the_words_and_bounds_are_the_contracts`.
- P3-N1의 시험: `decl.cases`의 사례마다 그 지적(종류, 층, 범위가 가리키는 키)이 나오고 받는 사례는 `ResourceDecls`의 손 값과 같다. `tests/properties`의 키 목록과 값의 불변식에 이 절의 규칙이 든다. `tests/session_stage`는 그 시험으로 바뀐다.

### P3-N1 (구현 꾸러미)

P3-C1 뒤의 단계(복호기가 새 키를 모르던 때)는 끝났다. 한 것:

- **모델.** `DeviceType::resources: ResourceDecls`(멤버 하나)와 조회 `DeviceType::session`. 새 키가 없는 파일은 `ResourceDecls::none()`이다. `DeviceType`의 글자가 있는 크레이트(`hbs_cli`, `hbs_engine`, `hbs_knowledge_mcp`, `hbs_plan`, `hbs_sim`, `hbs_view_monitor`, `hbs_wire`)와 이 크레이트의 고정물이 같은 변경에서 `none()`을 채운다. 빌더 `fixtures::device_type`도 그렇다.
- **복호기.** 위 「타입 파일의 키」, 「쌍둥이」, 「이름 참조」의 규칙 전부(모듈 `session_decl`, `members`, `twin`, `decode`). 세부:
  - 세션의 `stopped_by`가 가리키는 동작의 그룹, 효과, 매개변수는 모든 동작을 복호한 뒤에 본다(복호되지 않은 동작은 보지 않는다, 원칙 3).
  - 쌍둥이 집계의 필드 타입(`count`는 `int`, `max_gap`은 시간, `min`·`max`는 사건 필드의 타입)은 모든 읽기를 복호한 뒤에 견주고, 맞지 않으면 `aggregate` 값에 `value-type`이다.
  - 집계 읽기의 `of`가 맞는 읽기(레벨인 읽기의, 파생이 아닌 사건 읽기)가 아니면 그 인자의 `filter`와 쌍둥이 원시의 `field`는 보지 않는다(원칙 3).
  - 표 인자의 `Param::value_type`은 `ValueType::Path`이고 열은 `Session::tables`다. 표 인자는 필수다.
  - 쌍둥이의 집계 읽기 항목은 `Twin::readings`가 아니라 `ResourceDecls::twin_aggregates`에 든다(그 값은 식이 아니다). 쌍둥이 세션은 `ResourceDecls::twin_sessions`다.
  - 동작과 세션의 `{p}`(쌍둥이 식)는 `secret` 인자를 이름으로 받지 않는다(`twin-name-unknown`).
  - `group.rs`: 그룹 줄의 `param NAME secret`은 `ValueType::Secret`이다(그 전에는 역할 인자로 읽혔다).
  - 공개 문법 `read_type_word`는 `secret`과 `table`을 받지 않는다: 코드 명령의 `secret`과 드라이버 설정의 `{ secret = … }`은 P3-C2·C4의 몫이다.
- **`decode_resources`.** `pub fn decode_resources(tree: &Tree, units: &UnitTable) -> Decoded<ResourceDecls>`: `decode_type`의 값의 `resources`와 같은 진단이다. `ResourceError`는 지웠다.
- **진단.** `CatalogKind::SessionStopUnfit`(`session-stop-unfit`), `CatalogKind::AggregateInvalid`(`aggregate-invalid`), 둘 다 `binding`, 종류의 끝에.
- **멤버 명령.** 세션은 `member_commands`의 끝(읽기 뒤)에 `CommandKind::Member { reading: false }`로 선다: 효과는 선언한 등급 하나, `needs_groups`는 세션의 그룹, 출력은 세션의 필드(출처와 레벨). 그래서 검색(23.7절)이 세션의 이름, 제목, 도움말을 본다. 새 갈래를 더하지 않은 까닭: `CommandKind`는 `#[non_exhaustive]`라 다른 크레이트의 와일드카드 갈래가 새 갈래를 말없이 받는다. 같은 `Member` 꼴이면 세션을 동작과 같이 보인다.
- **키워드 표.** 25절의 `update` 줄과 `KEYWORD_ENTRIES`(34줄), `keyword_entry`의 갈래, 영어 글 「Update」 / 「Change the declared arguments of a running session. It is not stopped and started again.」. `hbs_script::Keyword::Update`와 `hbs_workspace`의 작성 목록 짝이 같은 변경이다.
- **고정물.** `fixtures::{TEXT_RIG_BUS, rig_bus_resources, rig_bus_v1, registry_rig_bus}`: 손 타입 파일, 그 선언과 타입의 손 값(구조체 글자), 그 타입 하나와 제품 단위의 레지스트리(`hbs_plan`의 시험이 `uses rig.bus bus`를 묶는다).
- **시험.** `tests/session_decl`(`tests/session_stage`를 바꿈): `every_case_gives_its_findings`(사례마다 종류, 층, 키 경로가 가리키는 자리, 그리고 그 밖의 지적 없음), `the_accepted_file_is_the_hand_type`(받는 사례가 `rig_bus_v1`, `rig_bus_resources`이고 `decode_resources`가 같은 값), `a_session_is_a_member_command`, `the_words_and_bounds_are_the_contracts`. `tests/keywords`는 34개를 설계 6.2의 목록 그대로 견준다(`update` 빼기를 지웠다). `tests/kind`의 표에 두 종류.

### P3-N2K (계약 변경)

세계를 짓는 `hbs_sim`만 거부하던 세션과 집계의 선언을 복호기가 팩의 진단으로 거부한다. 앞에는 그런 팩이 정적 검사를 지나고, 시뮬레이션이 세계를 짓지 못하거나 집계가 오류가 되었다.

- **더한 거부.** 위 「집계」의 `filter`의 타입, 「집계 원시」의 `min`·`max`의 타입과 `max_gap`의 단위, 「쌍둥이」의 세션이 주는 값의 타입. 새 종류는 없다(`aggregate-invalid`, `value-type`).
- **더하지 않은 것.** 세션 밖의 쌍둥이(변수, 표, 정격, 동작, 읽기, 규칙)의 값의 타입은 앞처럼 `hbs_sim`이 본다(10절, 15절 13행).
- **코드.** `session_decl`(`filter_rule`, `aggregate_rule`), `twin_fit`(쌍둥이 세션이 주는 값).
- **시험.** `decl.cases`의 새 사례 아홉. `tests/session_decl`: `what_a_twin_session_gives_has_the_type_of_its_place`(식의 꼴마다 맞음과 어긋남), `a_type_that_did_not_decode_is_not_held_against`, `a_filter_has_the_type_of_the_events_field`, `min_and_max_take_an_integer_or_a_quantity`, `the_unit_of_max_gap_holds_every_nanosecond`(제품 단위와 팩 단위). `tests/properties`의 값의 불변식.

## 꾸러미 UXR-L3: 지적의 두 언어

카탈로그의 지적(`findings.rs`, `group.rs`의 정의 실패, `csv.rs`의 `csv-map`, `code_command.rs`)은 `Diagnostic::paired`로 짓는다(`hbs_schema.md`의 「UXR-L3」): `message`가 영어, `translation`이 한국어다. 앞에는 `findings.rs`와 `group.rs`가 `message`에 한국어를 두었다. 코드 명령 매니페스트의 낱말을 그대로 싣는 지적(`code_command.rs`의 `finding`)은 그 낱말이 팩이 쓴 원문이라 `LocalizedText::raw`다(앞에는 `Diagnostic::raw`). `fixtures::registry_unit_conflict`의 손 지적도 `paired`다.
