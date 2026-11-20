# 접점 16: DUT 프로필과 시뮬레이션 모델의 부분집합 (`hbs_bench`)

계약 16의 설명 문서 가운데 `hbs_bench`의 몫이다. 파일을 읽어 트리로 만들고 다이제스트를 계산하는 몫은 [`hbs_files.md`](hbs_files.md)에 있다. 코드와 fixture는 `crates/hbs_bench/`에, DUT 파일은 `fixtures/s1/project/duts/`에 있다.

- 크레이트: `hbs_bench`. 순수 계층의 셋째 층이다. `hbs_text`, `hbs_schema`에 의존하고, 허가된 예외로 `hbs_script`에 의존한다(시뮬레이션 모델의 `when`이 `.hbt`와 같은 조건 문법이다). 시험에서만 `proptest`를 쓴다. `hbs_catalog`에는 의존하지 않는다: 역할의 타입은 여기서 이름일 뿐이고, 레지스트리에 있는지는 계획이 묻는다.
- 하는 일: `hbs_files`가 만든 트리(`hbs_schema::Tree`)에서 DUT 프로필과 시뮬레이션 모델을 타입 있는 모델로 복호한다. 역할이 어느 한계에 묶이는지 답한다.
- 하지 않는 일: 파일을 읽지 않고, 다이제스트를 계산하지 않고, 경로를 풀지 않는다. 벤치, 배선, 팩, 이미지, `extends`는 1단계에 없다(9절).
- 상태: 구현되었다(구현 꾸러미 S1-6, ACC-1.9의 DUT와 모델 부분). 2절의 표면은 모두 3~6절의 규칙대로 동작한다. "이 단계에 없음"을 돌려주는 갈래는 없다.
- 1단계는 설계 14의 DUT 프로필과 시뮬레이션 모델 가운데 부분집합만 복호한다. 그 밖의 설계 키는 `not-supported-yet` 진단 하나를 받고, 그런 파일은 값을 내지 않는다. 모르는 부분을 무시하고 나머지를 복호하지 않는다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| DUT 프로필의 키(`schema`, `name`, `sim`, `[rail.*]`, `[role.*]`와 그 밖의 키), "이름은 파일 이름과 같아야 한다", `feeds`가 전압과 전류 한계를 레일에 묶는다 | 설계 14장 |
| 시뮬레이션 모델: `[[rule]]`의 `when`, `after`, `draw`, `emit`. 조건은 `.hbt`의 조건 문법이고 전부 참이어야 한다 | 설계 7장, 14장 |
| 한계는 DUT 프로필의 이름 붙은 범위이고 레일은 전압과 전류 한계를 묶은 편의 형태다. 역할이 한계 종류를 DUT 프로필의 한계에 묶는다 | 설계 2장 |
| 레일의 `min` 아래는 허용하고 "정격 하한 미만"을 붙인다. 한계와 그 출처를 이름으로 든다 | 설계 2장, 7장. `architecture/quality-rules.md` HB-12 |
| 한계에는 기본값이 없다 | ADR 0021 |
| 모델이 없으면 "DUT 모델 없음"이고 사전 점검이 경고한다 | 설계 7장 |
| 크레이트의 몫: DUT 프로필, 시뮬레이션 모델의 모델. 역할 해석, 한계 | 설계 11장 |
| 형식이 틀린 입력과 범위 밖의 입력은 원문 위치와 함께 보이고 건너뛰지 않는다 | 설계 1장. `quality-rules.md` FB-2, FB-7 |
| 표면, 부분집합의 키, `feeds`의 한계 규칙, 복호 종류의 목록, 이름 규칙을 확인하는 쪽, fixture의 목록 | 꾸러미 S1-C 계획 3.4절, 1.2절, 계약 16 |
| 시뮬레이션 모델의 판 키(OD-21), 쌍둥이의 시작 상태(OD-4), TOML은 범위 있는 트리로 읽고 순수 크레이트가 복호한다(OD-22), 새 종류 이름은 계약 저자가 정한다(OD-27), 부분집합 경계의 이름 하나(C-7) | 꾸러미 S1-C의 결정 |
| 수용 기준 ACC-1.9(DUT와 모델 부분) | 설계 12장. `spec/requirements.md` |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 14절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 18절).

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Name`, `TypeName`, `Quantity`, `Value`, `Nanos`, `Spanned`, `Decoded`, `Tree`, `UnitTable`은 `hbs_schema`의 것이고 `Condition`은 `hbs_script`의 것이다. 이 크레이트는 다시 내보내지 않는다.

```rust
pub struct DutProfile { pub name: Name, pub sim: Option<Spanned<String>>, pub rails: Vec<Rail>, pub roles: Vec<Role> }
pub struct Rail { pub name: Name, pub nominal: Quantity, pub min: Quantity, pub max: Quantity, pub max_current: Quantity }
pub struct Role { pub name: Name, pub type_name: TypeName, pub needs: Vec<Name>, pub feeds: Option<Name> }
pub struct LimitBinding { pub kind: Name, pub min: Option<Quantity>, pub max: Quantity, pub origin: String, pub min_origin: Option<String> }
pub enum LimitLookup { Bound(LimitBinding), Unbound, NoSuchRole }
pub struct SimModel { pub initial: Vec<InitialState>, pub rules: Vec<Rule> }
pub struct InitialState { pub role: Name, pub values: Vec<(Name, Value)> }
pub struct Rule { pub when: Vec<Condition>, pub after: Nanos, pub effects: Vec<RuleEffect> }
#[non_exhaustive] pub enum RuleEffect { Draw { role: Name, input: Name, value: Quantity } }
pub enum BenchKind { KeyUnknown, KeyMissing, ValueType, SchemaUnknown, NameInvalid, NameMismatch, UnitMissing,
    UnitUnknown, DimensionMismatch, RailUnknown, RailOrder, ConditionInvalid, OperandNotAllowed, EffectMissing,
    SimModelMissing, NotSupportedYet }                                        // + Copy
impl BenchKind { pub fn as_str(&self) -> &'static str; }

pub fn decode_dut_profile(tree: &Tree, units: &UnitTable, expected_name: Option<&str>) -> Decoded<DutProfile>;
pub fn decode_sim_model(tree: &Tree, units: &UnitTable) -> Decoded<SimModel>;
impl DutProfile { pub fn limit(&self, role: &Name, kind: &Name) -> LimitLookup; }
```

| 타입 | 뜻 | 불변식(복호한 값에서) |
|---|---|---|
| `DutProfile` | DUT 프로필 하나의 1단계 부분집합 | `rails`와 `roles`는 파일의 키 순서다. 한 표 안의 이름은 겹치지 않는다(TOML이 같은 키를 거부한다) |
| `DutProfile::sim` | 시뮬레이션 모델의 경로, 쓴 글 그대로 | 범위는 프로필 파일에서 그 값의 범위(따옴표 포함, `hbs_schema.md` 10절 규칙 2). 경로를 푸는 것은 `hbs_files::resolve_sibling`이다. `None`이면 모델이 없다 |
| `Rail` | 전원 레일 하나 | `nominal`, `min`, `max`는 전압, `max_current`는 전류. `min <= nominal <= max` |
| `Role` | 보드가 필요로 하는 논리 장비 하나 | `type_name`은 판이 없는 이름이다. `needs`는 쓴 순서. `feeds`는 이 프로필의 레일 이름이다 |
| `LimitBinding` | 역할 하나가 한계 종류 하나에 대해 가진 한계 | `origin`은 최대값을 정한 프로필 경로(`rail.vbat.max`), `min_origin`은 최소값의 경로(`rail.vbat.min`). `min`은 권고다: 그 아래는 허용하고 적는다 |
| `LimitLookup` | 한계를 찾은 결과 | 3절 |
| `SimModel` | 시뮬레이션 모델 하나의 1단계 부분집합 | `initial`과 `rules`는 파일 순서다 |
| `InitialState` | 역할 하나의 쌍둥이가 타입의 기본값 대신 갖고 시작하는 상태 값 | `values`는 파일 순서다 |
| `Rule` | 규칙 하나: 조건이 모두 참이면 `after` 뒤에 효과가 적용된다 | `when`의 범위는 조건 글 자신 안의 위치다. 파일의 위치가 아니다(`hbs_script.md` 6절) |
| `RuleEffect::Draw` | 규칙이 살아 있는 동안 역할 `role`의 쌍둥이 입력 `input`을 `value`로 몬다 | 입력이 쌍둥이에 있는지, 차원이 맞는지는 `hbs_sim`이 본다 |
| `BenchKind` | 두 복호기가 내는 지적의 종류 | `as_str()`이 `Diagnostic::kind`에 들어가는 고정 이름이다(6절) |

- `LimitLookup`에는 clippy의 `large_enum_variant`를 이유와 함께 받아들인 표시가 있다. 계획이 `Bound(LimitBinding)`을 평범한 데이터로 정했기 때문이다. 그대로 둔다.
- 이 계약의 타입에는 `Display` 구현이 없다. 진단을 `파일:줄:칸`으로 보이는 일은 원문을 가진 쪽이 `range`에서 한다(`hbs_schema.md` 9.2절). 사용자가 보는 글은 계약 21의 `hbs_cli.md`가 가진다.

## 3. 한계의 묶음 (`DutProfile::limit`)

역할은 `feeds`로만 한계에 묶인다(설계 14: "전압과 전류 한계를 vbat에 묶는다"). `limit(role, kind)`는 다음 순서로 답한다.

1. `roles`에 이름이 `role`인 역할이 없으면 `NoSuchRole`.
2. 그 역할에 `feeds`가 없으면 `Unbound`.
3. `feeds`가 이 프로필의 레일 이름이 아니면 `Unbound`. 복호한 프로필에는 이런 역할이 없다(`rail-unknown`). 손으로 만든 프로필에는 있을 수 있다.
4. 레일 `r`(이름 `<r>`)에 대해:

   | `kind` | 결과 |
   |---|---|
   | `voltage` | `Bound { kind, min: Some(r.min), max: r.max, origin: "rail.<r>.max", min_origin: Some("rail.<r>.min") }` |
   | `current` | `Bound { kind, min: None, max: r.max_current, origin: "rail.<r>.max_current", min_origin: None }` |
   | 그 밖 | `Unbound` |

- 한계 종류는 이름으로 정확히 견준다. 대소문자가 다르거나 비슷한 이름(`Voltage`, `voltage_max`)은 `Unbound`다. 기본값으로 채우지 않는다(ADR 0021).
- `nominal`은 어떤 한계도 아니다.
- 가드와 계획기는 이 답을 그대로 쓴다. 바인딩이 없는 한계 종류는 계획에서 `limit-unbound`, 실행에서 `limit_unbound`다(계약 21, 43).

## 4. DUT 프로필의 복호 (`decode_dut_profile`)

`decode_dut_profile(tree, units, expected_name)`은 `*.dut.toml`의 트리를 복호한다. 양은 `units`로 읽는다(`Quantity::parse`, `hbs_schema.md` 4.3절). 이 절과 5절의 "범위"는 트리의 범위(`hbs_schema.md` 10절)다: 키의 범위는 `key_range`, 값의 범위는 `TreeValue::range`, 표의 범위는 그 표의 `range`다.

**뿌리 표**

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `schema` | 정수 | 예 | 남지 않는다 | 1이 아닌 정수면 `schema-unknown`. 정수가 아니면(글 `"1"`, 부동소수) 공통 규칙의 `value-type`이다 |
| `name` | 글 | 예 | `name` | 이름(`hbs_schema.md` 5절)이 아니면 `name-invalid`. `expected_name`이 `Some(e)`이고 이름이 `e`와 정확히 같지 않으면 `name-mismatch` |
| `sim` | 글 | 아니오 | `sim`: 읽은 글과 값의 범위 | 없으면 경고 `sim-model-missing`이고 `sim`은 `None`이다 |
| `rail` | 표 | 아니오 | `rails`: 항목마다 레일 하나, 키 순서 | 아래 |
| `role` | 표 | 아니오 | `roles`: 항목마다 역할 하나, 키 순서 | 아래 |
| `extends`, `features`, `safe_order`, `pause_limit`, `allow_unguarded`, `identify`, `image`, `var`, `limit` | | | | `not-supported-yet`. 값은 보지 않는다. 머리 표로 써도(`[identify]`) 지적은 그 키에 하나이고 표 안은 보지 않는다 |
| 그 밖 | | | | `key-unknown` |

- 이름 규칙(설계 14: "파일 이름과 같아야 한다")은 사용자가 준 경로를 받은 프로세스가 본다. `hbs_cli`는 `Some(profile_name_of(경로))`를 준다(`hbs_files.md`). 다이제스트로 이름 붙은 저장본을 읽는 프로세스(`hbs-sim.exe`)는 `None`을 준다. 그 바이트는 다이제스트로 호스트가 확인한 바이트에 묶여 있다.
- `name`이 이름이 아니면 `name-mismatch`는 보지 않는다.
- `sim`의 글이 경로의 꼴인지는 여기서 보지 않는다. 그것을 푸는 쪽(`resolve_sibling`)이 본다.

**`[rail.<이름>]`** (`rail` 표의 항목마다)

| 키 | TOML 값 | 필수 | 모델 | 차원 |
|---|---|---|---|---|
| `nominal`, `min`, `max` | 양의 글 | 예 | 같은 이름의 필드 | 전압 |
| `max_current` | 양의 글 | 예 | `max_current` | 전류 |
| 그 밖 | | | | `key-unknown` |

- `<이름>`이 이름이 아니면 `name-invalid`(키의 범위). 항목의 값이 표가 아니면 `value-type`.
- 네 값을 모두 읽었으면 `Quantity::compare`로 `min <= nominal <= max`를 본다. 아니면 `rail-order`다. 하나라도 읽지 못했으면 보지 않는다.
- 네 값을 다 읽었는데 `Quantity::compare`가 `Err`이면(기준 단위로 바꾸는 수의 계산에 답이 없다. `Number(Overflow)` 같은 것) 순서가 보이지 않으므로 `rail-order`다.

**`[role.<이름>]`** (`role` 표의 항목마다)

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `type` | 글 | 예 | `type_name` | 타입 이름(점으로 한정한 이름 포함, `hbs_schema.md` 5절)이 아니면 `name-invalid`. `supply@1`처럼 판이 붙은 글도 그렇다 |
| `feeds` | 글 | 아니오 | `feeds` | 이름이 아니면 `name-invalid`. 이 파일의 `rail` 표에 그 이름의 항목이 없으면 `rail-unknown`. 그 레일 항목에 다른 지적이 있어도 항목이 있으면 `rail-unknown`이 아니다 |
| `needs` | 글의 배열 | 아니오 | `needs`: 쓴 순서, 겹침도 그대로. 없으면 빈 목록 | 원소가 글이 아니면 `value-type`, 이름이 아니면 `name-invalid`(원소의 범위) |
| `switches`, `safe`, `flash_regions`, `target` | | | | `not-supported-yet`. 값은 보지 않는다. 머리 표로 써도(`[role.main.target]`) 지적은 그 키에 하나이고 표 안은 보지 않는다 |
| 그 밖 | | | | `key-unknown` |

- `<이름>`이 이름이 아니면 `name-invalid`(키의 범위). 항목의 값이 표가 아니면 `value-type`.
- `rail-unknown`은 `rail` 표의 키와 견준다. 파일에서 `[role.*]`이 `[rail.*]`보다 앞에 있어도 같다. 뿌리의 `rail`이 아예 없으면 레일 이름이 하나도 없으므로 `feeds`는 `rail-unknown`이다. `rail`이 있지만 표가 아니면 그 값의 `value-type`만 내고 `feeds`의 `rail-unknown`은 보지 않는다(6절: 지적을 받은 값에 기대는 확인은 하지 않는다).
- `needs`가 없다는 것은 그 역할이 그룹을 요구하지 않는다는 뜻이다. 1단계의 계획은 DUT 프로필 역할의 `needs`를 읽지 않는다: 없는 그룹의 동작은 이미 `unresolved`로 실패한다. 그룹이 타입에 있는지 보는 검사와 그 범위는 계약 25가 정한다(꾸러미 S1-C 결정 12절, `hbs_plan.md` 13절의 24).

**값 읽기의 공통 규칙** (4절과 5절)

- TOML 값의 종류가 표의 것과 다르면 `value-type`이다(값의 범위). 정수 자리의 글, 글 자리의 정수, 표 자리의 글 모두 그렇다.
- 양의 글은 `Quantity::parse`로 읽는다. `UnitMissing`이면 `unit-missing`, `UnitUnknown`이면 `unit-unknown`, 그 밖의 오류(`Number(..)`, `Trailing`)이면 `value-type`이다. 읽은 양의 차원이 표의 것과 다르면 `dimension-mismatch`다. 모두 값의 범위다.
- 필수 키가 없으면 `key-missing`이고 범위는 그 키가 없는 표의 범위다(뿌리면 문서 전체). 빠진 필수 키마다 하나다: 프로필의 뿌리에 `schema`와 `name`이 둘 다 없으면 문서 전체의 `key-missing`이 둘이다.

## 5. 시뮬레이션 모델의 복호 (`decode_sim_model`)

**뿌리 표**

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `schema` | 정수 | 아니오 | 남지 않는다 | 1이 아니면 `schema-unknown`. 없으면 1이다(OD-21) |
| `initial` | 표 | 아니오 | `initial`: 항목마다 역할 하나, 키 순서 | 아래 |
| `rule` | 표의 배열 | 아니오 | `rules`: 원소마다 규칙 하나, 순서대로 | 아래. 배열이 아니거나 원소가 표가 아니면 `value-type` |
| 그 밖 | | | | `key-unknown` |

- `schema`가 1이 아닌 정수면 `schema-unknown`, 정수가 아니면(글 `"1"`, 부동소수) 4절 공통 규칙의 `value-type`이다.
- 인라인 표의 배열(`rule = [{ ... }]`)도 `[[rule]]`과 같은 값(표의 배열)이므로 규칙의 배열로 받는다. 그 규칙 표의 범위는 `{`부터 `}`까지다(`hbs_schema.md` 10절 규칙 3).

**`[initial.<역할>]`** (OD-4: 역할 `<역할>`의 쌍둥이가 이 상태 값으로 시작한다)

- `<역할>`이 이름이 아니면 `name-invalid`(키의 범위). 항목의 값이 표가 아니면 `value-type`.
- 항목마다 `(이름, 값)` 하나, 파일 순서. 키가 이름이 아니면 `name-invalid`(키의 범위).
- 값은 글이다. 글이 이름이면 `Value::Word`, 아니면 `Quantity::parse`로 읽어 `Value::Quantity`다. 양으로 읽지 못하면 4절의 공통 규칙대로 `unit-missing`, `unit-unknown`, `value-type`이다. 글이 아니면 `value-type`이다. (이름은 글자나 `_`로, 양은 부호나 숫자나 `.`으로 시작하므로 둘이 겹치는 글은 없다.)
- 쌍둥이에 그 상태 이름이 있는지, 값의 타입이 맞는지, 그 역할이 프로필에 있는지는 보지 않는다. `hbs_sim`의 `World::new`가 본다(계약 44).

**`[[rule]]`** (원소마다)

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `when` | 글의 배열 | 예 | `when`: 원소마다 조건 하나, 순서대로 | 아래 |
| `after` | 양의 글 | 예 | `after`: ns | 차원은 시간. `Quantity::to_nanos`가 실패하면(ns의 정수배가 아님, 음수, `u64` 초과) `value-type` |
| `draw` | 표 | 아니오 | `effects`의 `Draw` | 아래 |
| `emit` | | | | `not-supported-yet` |
| 그 밖 | | | | `key-unknown` |

- `draw`도 `emit`도 없으면 `effect-missing`이고 범위는 그 규칙 표의 범위다.
- `when`의 원소마다 `hbs_script::parse_condition(글)`을 부른다. 범위는 모두 그 원소(글 값)의 범위다. 조건의 위치를 파일의 위치로 옮기지 않는다: 글 안에 탈출 문자가 있으면 두 위치가 어긋나기 때문이다(`hbs_script.md` 10절).

  | `parse_condition`의 결과 | 복호 |
  |---|---|
  | `Ok`, 1단계의 꼴이 아니다(아래) | `not-supported-yet` |
  | `Ok`, 왼쪽이 `Operand::Reading` | 그 `Condition`을 담는다. 범위는 글 안의 위치다 |
  | `Ok`, 왼쪽이 맨 이름(`Operand::Bare`) | `operand-not-allowed`. 모델의 조건은 `역할.읽기[.필드]`만 받는다(계획 2.4절) |
  | `Err`, 종류 `not-supported-yet` | `not-supported-yet` |
  | `Err`, 그 밖의 종류 | `condition-invalid` |

  1단계의 꼴은 왼쪽이 인자 없는 `역할.읽기[.필드]`나 맨 이름이고, 시험이 비교나 범위이며, 값이 수, 양, 낱말인 조건이다. 그 밖의 꼴(계약 22의 읽기 인자, `call`이나 `$`인 원천과 `Operand`에 뒤 계약이 더할 갈래, 원천만 쓴 조건, `contains`, `matches`, 문자열, `+-`, `0x`·`0b` 수 같은 값)은 다른 어떤 지적보다 먼저 `not-supported-yet`이다(꾸러미 S2-C 계획 W-4). 1단계 해석기는 그런 꼴을 경계 표시의 `Err`로 거절하고, 전체 문법의 해석기(S2-N4a)는 타입으로 읽는다. 어느 쪽이든 이 크레이트의 답은 같다. `Err`의 종류는 이 크레이트의 `BenchKind::NotSupportedYet`의 철자와 견준다. 경계 표시의 철자는 모든 크레이트에 하나다(계획 C-7). 이 크레이트는 `ScriptKind`를 부르지 않는다.

  원소가 글이 아니면 `value-type`이다. 빈 배열은 받는다: 조건이 없는 규칙은 언제나 참이다. 역할과 읽기가 있는지는 `hbs_sim`이 본다.
- `draw`는 키 `role`(글, 이름, 필수)과 입력 키 하나 이상이다. 입력 키마다 효과 하나 `Draw { role, input: 키, value }`이고 파일 순서다.
  - `role`이 없으면 `key-missing`(그 `draw` 표의 범위). 이름이 아니면 `name-invalid`.
  - 입력 키가 이름이 아니면 `name-invalid`(키의 범위). 그래도 `role`이 아닌 키는 입력 키이므로 그 `draw`는 `effect-missing`을 받지 않는다. 값은 양의 글이고 공통 규칙대로 읽는다. 차원은 보지 않는다(입력의 차원은 타입이 안다).
  - 입력 키가 하나도 없으면 `effect-missing`(그 `draw` 표의 범위). 빈 `draw`(`draw = {}`)는 `key-missing`(`role`)과 `effect-missing` 둘을 받는다.

## 6. 진단

`Diagnostic::kind`는 `DiagnosticKind(kind.as_str())`이고 `kind`는 `BenchKind`의 갈래다. `data`는 언제나 `DiagnosticData::None`이다. `message`는 사람이 읽는 한국어 문장이고 계약이 아니다.

층은 이렇게 가른다. `syntax`: 값 하나의 글이 이름, 양, 조건의 꼴이 아니다. `structure`: 파일의 스키마가 그 자리에 받는 키와 값이 아니다. `binding`: 값을 그 값 밖의 것(다른 표, 파일 이름)에 댄다.

| 종류 | 심각도 | 층 | 범위 | 내는 곳 |
|---|---|---|---|---|
| `key-unknown` | error | structure | 그 키 | 4, 5절 |
| `key-missing` | error | structure | 그 키가 없는 표 | 4, 5절 |
| `value-type` | error | structure | 그 값 | 4, 5절 |
| `schema-unknown` | error | structure | `schema`의 값 | 4, 5절 |
| `name-invalid` | error | syntax | 이름이어야 하는 키나 값 | 4, 5절 |
| `name-mismatch` | error | binding | `name`의 값 | 4절 |
| `unit-missing` | error | syntax | 그 값 | 4, 5절 |
| `unit-unknown` | error | syntax | 그 값 | 4, 5절 |
| `dimension-mismatch` | error | structure | 그 값 | 4, 5절 |
| `rail-unknown` | error | binding | `feeds`의 값 | 4절 |
| `rail-order` | error | structure | 그 레일의 표 | 4절 |
| `condition-invalid` | error | syntax | `when`의 그 원소 | 5절 |
| `operand-not-allowed` | error | structure | `when`의 그 원소 | 5절 |
| `effect-missing` | error | structure | 그 규칙의 표, 또는 입력 키가 없는 `draw` 표 | 5절 |
| `sim-model-missing` | warning | structure | 뿌리 표(문서 전체) | 4절 |
| `not-supported-yet` | error | structure | 부분집합 밖의 그 키, 또는 1단계의 꼴이 아닌 `when` 원소(해석기가 경계 표시로 거절했든 타입으로 읽었든) | 4, 5절 |

- 값 하나에 지적은 하나다. 지적을 받은 값에 기대는 확인은 하지 않는다(읽지 못한 레일 값이 있으면 `rail-order`를 보지 않고, 이름이 아닌 `feeds`에는 `rail-unknown`을 내지 않는다).
- "값 하나에 지적 하나"는 값 자신의 종류와 꼴에 대한 지적을 말한다. 표 하나는 지적을 여럿 받을 수 있다: 빠진 필수 키마다 `key-missing` 하나이고, 규칙 표와 `draw` 표는 `key-missing`과 `effect-missing`을 함께 받을 수 있다(4절 공통 규칙, 5절).
- 한 파일의 지적은 모두 낸다. 첫 지적에서 멈추지 않는다.
- `diagnostics`는 범위의 시작 순서다. 시작이 같은 지적끼리의 순서는 계약이 아니다.
- `Decoded::value`는 심각도 `error`인 지적이 하나라도 있으면 `None`이다. 경고(`sim-model-missing`)만 있으면 `Some`이다.
- `not-supported-yet`은 이 단계의 경계 표시다(계획 C-7). 부분집합을 넓히는 계약(23, 24)이 없앤다.
- 종류 이름 가운데 `unit-missing`, `unit-unknown`은 설계 6.9절의 철자다. 나머지는 이 계약이 정한다(OD-27). `key-unknown`, `key-missing`, `value-type`, `schema-unknown`, `name-invalid`, `unit-missing`, `unit-unknown`, `dimension-mismatch`, `condition-invalid`, `operand-not-allowed`는 계약 17의 타입 파일 복호기와 같은 철자이고 같은 뜻이다.

## 7. 보장

1. 복호기는 실패하지 않고 panic하지 않는다. 어떤 트리에도 `Decoded`를 돌려준다.
2. 부분집합 밖의 키가 든 파일은 그 부분을 무시하고 복호되지 않는다: 그런 파일의 `value`는 `None`이다.
3. 모든 지적에 그 파일의 키나 값의 범위가 있다. 없는 키의 지적은 그 키가 없는 표의 범위를 가진다.
4. 값을 지어내지 않는다: 없는 선택 키는 `None`이거나 빈 목록이고, 0이나 기본 단위로 채우지 않는다. 양은 쓴 철자 그대로다(`12 V`는 mantissa 12, scale 0, `V`).
5. 같은 트리와 같은 인자는 같은 결과를 준다.
6. `limit`은 `feeds`와 레일에서만 답한다. 이름이 비슷한 한계 종류나 역할로 답하지 않는다.

## 8. 호출자가 가정하면 안 되는 것

- 역할의 타입이 레지스트리에 있다(계획이 본다). 판이 하나로 풀린다(OD-25).
- `sim`의 경로가 있다. 그 글이 경로의 꼴이다(CLI가 `resolve_sibling`으로 푼다).
- 모델의 역할, 상태 이름, 입력 이름, 읽기가 프로필이나 타입에 있다. 시작 값의 타입이 맞다(`hbs_sim`이 본다).
- `when`의 조건 범위가 파일의 위치다. 조건 글 안의 위치다.
- `decode_dut_profile`에 `None`을 주면 이름 규칙을 본 것이다. 보지 않는다.
- `LimitBinding::min`이 거부의 경계다. 권고다: 그 아래 값은 허용하고 적는다.
- 복호한 프로필이 아닌 값(손으로 만든 값)이 2절의 불변식을 지킨다.
- `diagnostics`에서 시작이 같은 지적의 순서, `message`의 글, `Debug` 출력의 모양.

## 9. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| DUT 프로필의 나머지 키: `extends`, `features`, `safe_order`, `pause_limit`, `allow_unguarded`, `identify`, `image`, `var`, `[limit.*]`, 역할의 `switches`, `safe`, `flash_regions`, `target` | 계약 23 |
| 벤치 파일, 배선, 정격의 교집합, 안전 지문, 매니페스트와 기술 파일의 모델 | 계약 23 이후 |
| 시뮬레이션 모델의 `emit`과 콘솔·메모리 효과 | 계약 24 |
| 폼 편집을 위한 범위 패치 | 계약 23(`hbs_files`) |

## 10. 다른 계약과의 경계

- 트리는 `hbs_files::parse_toml`이 만든다(`hbs_files.md`). 이 크레이트는 트리만 받는다.
- 조건 문법과 `parse_condition`은 계약 15(`hbs_script.md` 6절)다. 문맥이 받는 피연산자의 확인은 여기 5절이다.
- 계획기(계약 43)는 `limit`의 답으로 정적 검사(`limit-exceeded`, `limit-unbound`, 하한 미만 주석)를 하고, 가드(계약 21)는 실행 때 같은 답으로 거부한다. 둘 다 `LimitBinding::origin`과 `min_origin`으로 한계를 부른다.
- 쌍둥이 세계(계약 44)는 `SimModel`과 타입의 쌍둥이를 잇는다. 이름의 확인은 거기서 한다.

## 11. fixture

### 11.1 데이터 (주인: 계약 16)

`fixtures/s1/project/duts/`의 TOML 파일 넷. 모두 LF, BOM 없음, 탭과 들여쓰기와 주석과 줄 끝 공백 없음, 끝 줄바꿈 하나다. 내용은 계획 1.2절 그대로다.

| 파일 | 바이트 | 줄 | 내용 |
|---|---|---|---|
| `board_a.dut.toml` | 172 | 13 | `schema = 1`, `name = "board_a"`, `sim = "board_a.sim.toml"`, `[rail.vbat]`(`nominal = "12 V"`, `min = "6 V"`, `max = "16 V"`, `max_current = "3 A"`), `[role.main]`(`type = "supply"`, `feeds = "vbat"`). 표 사이에 빈 줄 하나 |
| `board_a.sim.toml` | 123 | 4 | `[[rule]]` 하나: `when = ["main.output == on", "main.voltage >= 9 V"]`, `after = "300 ms"`, `draw = { role = "main", current = "250 mA" }` |
| `board_a_foreign.dut.toml` | 188 | 13 | `board_a.dut.toml`에서 2번 줄 `name = "board_a_foreign"`과 3번 줄 `sim = "board_a_foreign.sim.toml"`만 다르다 |
| `board_a_foreign.sim.toml` | 170 | 8 | `[initial.main]`(`voltage = "30 V"`, `limit = "5 A"`), 빈 줄, 그다음 `board_a.sim.toml`의 네 줄 그대로 |

뒤 행의 fixture가 인용할 범위(트리 fixture와 같다):

| 파일 | 것 | 범위 |
|---|---|---|
| `board_a.dut.toml` | 줄의 시작 | 0, 11, 28, 53, 54, 66, 83, 95, 108, 128, 129, 141, 157 |
| | `sim`의 값 `"board_a.sim.toml"` | `34..52` |
| | `[rail.vbat]`, 키 `vbat`, 키 `rail` | `54..65`, `60..64`, `55..59` |
| | `max`의 값 `"16 V"`, `max_current`의 값 `"3 A"`, `min`의 값 `"6 V"` | `101..107`, `122..127`, `89..94` |
| | `[role.main]`, `feeds`의 값 `"vbat"` | `129..140`, `165..171` |
| `board_a_foreign.dut.toml` | `name`의 값, `sim`의 값 | `18..35`, `42..68`. `board_a`보다 3번 줄은 8바이트, 4번 줄부터는 16바이트 뒤에서 시작한다 |
| `board_a.sim.toml` | `[[rule]]`, `when`의 두 원소, `after`의 값, `draw`의 표 | `0..8`, `17..36`과 `38..59`, `69..77`, `85..122` |
| `board_a_foreign.sim.toml` | `[initial.main]`, `voltage`의 값, `limit`의 값 | `0..14`, `25..31`, `40..45` |
| | 규칙 | `board_a.sim.toml`의 범위에 47을 더한 것 |

**다이제스트** `fixtures/s1/digests/duts.txt`. 첫 줄 `hbs-digests 1`. 그다음 줄마다 `sha256:<소문자 16진수 64자>`, U+0020 둘, 저장소 뿌리에서의 경로(`/` 구분). 위 표의 순서로 네 줄이다. LF이고 끝 줄바꿈이 있다. `tests.txt`(계약 15)와 같은 꼴이다.

| 파일 | sha256 |
|---|---|
| `board_a.dut.toml` | `3173ba07b5c71a3332a68573292abb667b8eb144b1f5fbf1171d7dfe9e4aff6c` |
| `board_a.sim.toml` | `1446f334f5d7cd2dcb114e1ac3f5becc9f222967b345d1b337f2b92b2b0cf7a8` |
| `board_a_foreign.dut.toml` | `58ab00eae3c4d37d43fb53123292d42c41e8ebccdf719878ab884ef14adc43a8` |
| `board_a_foreign.sim.toml` | `83db6165d195a276f392ef19dc34407d53927244b3f014f7245bdb862d5b1368` |

CRLF, BOM, 겹친 키가 든 TOML 입력은 파일이 아니라 `hbs_files` 시험의 바이트 리터럴이다(계획 5장 규칙 5).

### 11.2 코드 (`hbs_bench::fixtures`)

cargo 기능 `fixtures` 뒤에 있다. 손으로 만든 값만 돌려준다. 복호기, 해석기, `parse_toml`, `Quantity::parse`를 부르지 않는다. 만들 수 없는 것을 받으면 fixture 이름과 틀린 것을 적은 `panic!`으로 알린다.

| 이름 | 돌려주는 것 |
|---|---|
| `TEXT_DUT_BOARD_A`, `TEXT_SIM_BOARD_A`, `TEXT_DUT_BOARD_A_FOREIGN`, `TEXT_SIM_BOARD_A_FOREIGN` | 네 파일의 글(`include_str!`) |
| `TEXT_DIGESTS_DUTS` | `duts.txt`의 글 |
| `tree_dut_board_a()`, `tree_sim_board_a()`, `tree_dut_board_a_foreign()`, `tree_sim_board_a_foreign()` | `parse_toml(파일 바이트)`가 내야 하는 트리. `hbs_schema::fixtures::TreeBuilder`로 파일 순서대로 지었다(`hbs_schema.md` 13.2절) |
| `dut_board_a()`, `dut_board_a_foreign()` | 그 트리를 복호하면 나와야 하는 프로필. `sim`의 범위는 위 표의 값 범위다 |
| `sim_board_a()`, `sim_board_a_foreign()` | 그 트리를 복호하면 나와야 하는 모델. 조건은 `hbs_script::fixtures::condition`으로 지었다. `after`는 `Nanos(300000000)`, 효과는 `Draw { role: main, input: current, value: 250 mA }`(mantissa 250, scale 0, `mA`). 외부 모델의 시작 상태는 `main`의 `voltage` 30 `V`, `limit` 5 `A`이고 둘 다 `Value::Quantity`다 |
| `digest_dut_board_a()`, `digest_sim_board_a()`, `digest_dut_board_a_foreign()`, `digest_sim_board_a_foreign()` | 네 파일의 `Digest`. `duts.txt`의 값과 같다 |
| `dut_no_feeds()` | 처리 없는 사례 `unbound_runtime`(계획 1.4절)의 프로필: 이름 `board_no_feeds`, 모델 없음, `board_a`의 레일 `vbat`, `feeds`가 없는 `supply` 역할 `main`. 파일이 없고 이 값만 있다 |
| `dut_two_roles()` | 처리 없는 사례 `two_roles`의 프로필: 이름 `board_two_roles`, 모델 없음, 레일 `vbat`(`board_a`와 같다)와 `vaux`(`nominal` 5 V, `min` 4.5 V, `max` 5.5 V, `max_current` 1 A), 이 순서의 `supply` 역할 `main`(`feeds = vbat`)과 `aux`(`feeds = vaux`). 파일이 없고 이 값만 있다 |

- 모델 fixture의 역할은 모두 `needs`가 빈 목록이다(파일에 `needs`가 없다).
- fixture가 부르는 것은 공개 표면뿐이다: 이 크레이트의 공개 타입, `hbs_schema::fixtures`의 `TreeBuilder`, `TreeItem`, `name`, `volts`, `amps`, `decimal`, `unit`, `TypeName::new`, `Digest::new`, `hbs_script::fixtures`의 `condition`, `compare`, `word`, `quantity`. 구현 꾸러미가 지켜야 할 크레이트 안쪽 시그니처는 없다.

## 12. 구현 꾸러미가 닫은 것

구현 꾸러미 S1-6이 ACC-1.9의 DUT와 모델 부분을 닫았다. 시험은 통합 시험 대상 하나(`tests/hbs_bench.rs`)의 모듈이다. 통합 시험은 fixture를 쓰므로 cargo 기능 `fixtures`를 켜고 돈다.

- 같음 시험: `decode_dut_profile(&tree_dut_board_a(), &UnitTable::product(), Some("board_a"))`의 값이 `Some(dut_board_a())`이고 지적이 없다. `None`을 주어도 같다. 외부 프로필도 같다(`Some("board_a_foreign")`). `decode_sim_model`의 값이 `Some(sim_board_a())`, `Some(sim_board_a_foreign())`이고 지적이 없다(`tests/decoded/`).
- 이름 규칙: `tree_dut_board_a()`에 `Some("board_b")`를 주면 `name-mismatch` 하나이고 범위는 `18..27`, 값은 `None`이다(`tests/decoded/`).
- 6절의 종류마다 하나 이상의 사례가 있다. 시험 코드에 TOML 글을 쓰고 `TreeBuilder`로 트리를 짓고, 종류, 심각도, 층, 범위를 견준다. 경고만 있는 경우(`sim` 없는 프로필)의 값은 `Some`이다(`tests/profile_findings/`, `tests/model_findings/`).
- 7절 1번, 3번, 5번과 6절의 순서 규칙은 임의의 트리에 대한 속성 시험이 본다(`tests/properties/`). 실패 기록 파일이 소스 옆에 생기지 않게 `failure_persistence: None`으로 돈다.
- `DutProfile::limit`은 `tests/limit/`, 종류 이름은 `tests/kind/`가 본다. 트리 fixture와 모델 fixture, DUT 파일과 다이제스트 파일은 `tests/trees/`, `tests/models/`, `tests/files/`가 본다(13절). 표면의 파생 trait은 `tests/surface/`가 컴파일로 본다.
- `src/fixtures/`, `fixtures/`, 이 문서는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

## 13. 만든 방법

- 네 TOML 파일은 계획 1.2절의 내용을 바이트를 명시해 썼다(`printf`, LF).
- 다이제스트는 `Get-FileHash -Algorithm SHA256 -LiteralPath fixtures/s1/project/duts/<파일>`과 Git Bash의 `sha256sum`으로 계산했고 두 값이 같았다. `duts.txt`는 `sha256sum -c`로 다시 확인했다.
- 범위는 각 파일의 줄 시작 표(`awk`로 센 것)에서 손으로 셌다. 시험(`tests/trees/`)이 같은 범위를 손으로 적은 표와 트리 fixture를 견주고, 그 범위가 덮는 글을 원문과 견준다. 모델 fixture는 트리 fixture와 견준다(`tests/models/`: 양의 철자, 이름, 조건의 범위가 조건 글 안의 그 글을 가리키는지).
- 시험 밖에서 버리는 탐침(`toml_edit` 0.22.27, 기능 `parse`만, 저장소에 넣지 않음)으로 네 파일을 읽어 `hbs_schema.md` 10절의 규칙대로 트리를 만들었고 네 트리 fixture와 같았다. 탐침은 `hbs_files`의 코드가 아니다.

## 14. 계획의 글자보다 더 정한 것

S1-6이 이 문서만 읽고 구현하므로 계약 단위가 정했다. 주도 세션이 확인했다: 구현 꾸러미 S1-6이 이대로 구현했고 그 시험이 통과한다(꾸러미 S1-C 결정 18절).

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `BenchKind::as_str`를 두었다 | 계획의 블록에는 `BenchKind`의 갈래만 있다. 진단의 `kind`가 철자를 가져야 하고, 계약 15의 `ScriptKind`와 같은 모양이다 |
| 2 | 종류 `operand-not-allowed`를 더했다: 모델의 `when`에서 왼쪽이 맨 이름인 조건 | 계획 2.4절: "문맥이 받지 않는 피연산자는 그 문맥의 진단이다". `.hbt`(계약 43)와 타입 파일(계약 17)이 같은 철자를 쓴다 |
| 3 | 종류마다 심각도, 층, 범위(6절의 표) | 계획: "모든 진단은 키나 값의 범위를 가진다", "없는 키는 그 표의 범위". 층은 정하지 않았다 |
| 4 | 진단의 순서는 범위의 시작 순서이고 시작이 같은 것끼리는 정하지 않는다. 한 값에 지적 하나, 기대는 확인은 하지 않는다 | 정하지 않았다 |
| 5 | 뿌리의 `rail`, `role`은 선택이다. `needs`가 없으면 빈 목록이다 | 계획 1.2절의 파일에는 둘 다 있고 `needs`는 없다 |
| 6 | 레일의 네 키는 모두 필수다 | 계획 3.4절의 `Rail`은 네 필드가 모두 `Option`이 아니다 |
| 7 | `rail-order`는 `min <= nominal <= max`이고 범위는 그 레일의 표다. `max_current`는 순서를 보지 않는다 | 계획 3.4절: "`min <= nominal <= max`" |
| 8 | 역할의 `type`에 판이 붙은 글(`supply@1`)은 `name-invalid`다 | 계획 3.4절의 `Role::type_name`이 `TypeName`이다. 설계 14의 예는 판 없이 쓴다 |
| 9 | `feeds`가 가리키는 레일 항목에 다른 지적이 있어도 `rail-unknown`이 아니다 | 계획: "`feeds` names a rail of the profile" |
| 10 | 양의 글이 양으로 읽히지 않으면(`UnitMissing`, `UnitUnknown` 밖) `value-type`이다. `after`의 `to_nanos` 실패도 `value-type`이다 | 계획의 종류 목록에 "양이 아닌 글"과 "ns가 아닌 시간"의 종류가 없다 |
| 11 | 시작 상태의 값: 이름이면 낱말, 아니면 양. 그 밖은 지적이다. 상태 이름과 타입의 확인은 `hbs_sim`이다 | 계획 1.2절: `[initial.main]` `voltage = "30 V"`, `limit = "5 A"`. 쌍둥이의 글 꼴은 "값 리터럴(양이나 열거 낱말)"이다 |
| 12 | `when`, `after`는 필수이고 `when`의 빈 배열은 받는다(언제나 참) | 설계 14: "조건은 전부 참이어야 한다". 계획은 필수 여부를 말하지 않는다 |
| 13 | `draw`는 `role`과 입력 키 하나 이상이고 입력 키마다 효과 하나다. 입력 키가 없으면 `effect-missing`(그 `draw` 표), 규칙에 `draw`와 `emit`이 둘 다 없으면 `effect-missing`(그 규칙 표) | 계획: `Draw { role, input, value }`, 종류 `effect-missing`. 설계 14의 예는 입력 하나다 |
| 14 | `when`의 원소에 대한 지적의 범위는 그 원소 글 값 전체다. 뒤 계약의 조건 꼴은 해석기가 그것을 경계 표시로 거절하든 타입으로 읽든 `not-supported-yet`이다(5절) | 계획 계약 15: "호출자는 글 전체의 범위를 보고한다". C-7. 꾸러미 S2-C 계획 W-4 |
| 15 | `limit`에서 `feeds`가 프로필에 없는 레일을 가리키면 `Unbound`다 | 계획: `LimitLookup { Bound, Unbound, NoSuchRole }`. 이 경우는 말하지 않는다 |
| 16 | 처리 없는 사례의 프로필 이름(`board_no_feeds`, `board_two_roles`)과 `vaux` 레일의 값, 두 역할의 이름(`main`, `aux`)과 순서 | 계획 1.4절: "`feeds`가 없는 역할의 손으로 만든 프로필", "supply 역할 둘" |
| 17 | `board_a_foreign.sim.toml`에서 `[initial.main]`이 규칙 앞에 있다 | 계획 1.2절: "같은 규칙에 더해 외부 시작 상태" |

S1-6이 구현하며 이 표 밖에서 고른 읽기(S1-6 보고의 a~h)도 결정 18절이 구현된 대로 확인했고, 그 동작을 말하는 곳에 적었다(꾸러미 S1-C 결정 21절).

| 읽기 | 적은 곳 |
|---|---|
| a. 표가 아닌 `rail` 아래의 `feeds`는 `rail-unknown`을 보지 않고, `rail`이 없으면 `rail-unknown`이다 | 4절 `[role.<이름>]`의 글머리 |
| b. 비교할 수 없는 레일 값(`Quantity::compare`의 오류)은 `rail-order`다 | 4절 `[rail.<이름>]`의 글머리 |
| c. 빠진 필수 키마다 `key-missing` 하나이고 한 표가 지적을 여럿 받을 수 있다 | 4절 공통 규칙, 5절 `draw`, 6절 |
| d. 인라인 표의 배열도 규칙의 배열이고 그 표의 범위는 `{`부터 `}`까지다 | 5절 뿌리 표의 글머리 |
| e. 이름이 아닌 `draw` 입력 키도 입력 키다(`effect-missing` 없음) | 5절 `draw` |
| f. `Operand`의 다른 갈래도 `operand-not-allowed`다 | 5절 `parse_condition`의 표 |
| g. 1이 아닌 정수의 `schema`는 `schema-unknown`, 정수가 아니면 `value-type`이다 | 4절 뿌리 표, 5절 뿌리 표의 글머리 |
| h. 부분집합 밖의 키를 머리 표로 써도 지적은 그 키에 하나다 | 4절 뿌리 표와 `[role.<이름>]` 표 |
