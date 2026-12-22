# 접점 16, 23: DUT 프로필, 시뮬레이션 모델, 벤치, 프로젝트 파일, 팩 매니페스트 (`hbs_bench`)

계약 16과 계약 23의 설명 문서 가운데 `hbs_bench`의 몫이다. 파일을 읽어 트리로 만들고, 다이제스트를 계산하고, 경로와 팩 자리를 다루는 몫은 [`hbs_files.md`](hbs_files.md)에 있다. 코드와 fixture는 `crates/hbs_bench/`에, 1단계 DUT 파일은 `fixtures/s1/project/duts/`에, 2단계 예제 프로젝트의 파일은 `fixtures/s2/example/`에 있다. 시뮬레이션 모델의 2단계 몫(규칙 효과 `emit`, `put`, 예제 모델 `ecu_a.sim.toml`)은 계약 24(행 e1)의 것이고 5.1~5.3절에 있다.

- 크레이트: `hbs_bench`. 순수 계층의 셋째 층이다. `hbs_text`, `hbs_schema`에 의존하고, 허가된 예외로 `hbs_script`에 의존한다(시뮬레이션 모델의 `when`과 프로필의 `[identify]`가 `.hbt`와 같은 조건 문법이다). 시험에서만 `proptest`를 쓴다. `hbs_catalog`에는 의존하지 않는다: 역할의 타입은 여기서 이름일 뿐이고, 레지스트리에 있는지는 계획이 묻는다. 매니페스트의 모델은 이 크레이트에 있고, 레지스트리의 몫(계약 26)으로 옮기는 일은 `hbs_files::load_registry`가 한다(계획 OD-48 (b)).
- 하는 일: `hbs_files`가 만든 트리(`hbs_schema::Tree`)에서 DUT 프로필, 시뮬레이션 모델, 벤치 파일, 프로젝트 파일(`hbstudio.toml`), 팩 매니페스트(`pack.toml`)를 타입 있는 모델로 복호한다. `extends`의 사슬을 프로필 하나로 푼다. 역할이 어느 한계에 묶이는지, `$dut.<경로>`가 무엇을 읽는지 답한다. 배선을 연 장비에 대어 풀고, 한계와 정격의 교집합을 구하고, 안전 지문의 글을 쓴다. 버전과 버전 범위를 읽는다. 3단계에는 장비를 여는 길이 쓰는 순수 규칙(주소의 꼴과 정규형, 장비 신원 상태, 정격 하한의 출처, 이미지 형식의 선언)을 복호기와 따로 부르는 함수로 둔다(31절).
- 하지 않는 일: 파일을 읽지 않고, 다이제스트를 계산하지 않고, 경로를 풀지 않는다. 기술 파일의 모델(계약 35), 장비를 여는 일과 전송별 설정(계약 32c), 신뢰 기록과 허용(계약 51), 장비의 `settings`와 역할의 `target`을 드라이버의 스키마에 대는 검사(계약 25 넓힘)는 여기에 없다(9절, 31.8절).
- 상태: 계약 16의 표면(1단계)은 구현되었다(구현 꾸러미 S1-6, ACC-1.9의 DUT와 모델 부분). 계약 23의 표면과 계약 24의 모델 부분은 구현 꾸러미 S2-N7이 구현했다(28절). 계약 변경 S3-CB가 31절의 규칙을 더하고 구현했다. 단계 골격(`not-in-this-stage`, `NotInThisStage`)과 부분집합의 경계 표시(`not-supported-yet`, `NotSupportedYet`)는 이 크레이트에 없다.
- `decode_dut_profile`은 16~24절의 규칙대로 파일 하나를 복호한다(16.7절). `extends`가 있는 파일은 사슬로 푼다(17절). 계약 23의 행에서 S2-N7까지는 1단계의 답(계약 23의 키에 `not-supported-yet`)을 지켰다(계획 W-1, W-2 (a)).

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
| 계약 23의 표면, 키, 규칙: `extends`, `[limit.*]`, `[role.<r>.limits]`, 배선, 정격의 교집합, 안전 지문, 프로젝트 파일, 매니페스트, 버전 | 꾸러미 S2-C 계획 4절 계약 23, 부록 B(`part-data.md`) D-2. 계획과 부록이 다르면 계획을 따른다 |
| `safe_order`는 `Option`이고 선언한 빈 배열은 거부, `flash_regions`와 정격은 `hbs_schema`의 `AddressRange`, `Rating`, `[var]`의 글은 글이고 양은 드러내어 쓴다 | 계획 4절 계약 23 "Changed against annex B D-2", 3.1절, 2절의 20, OD-68 (b) |
| 매니페스트의 `[[unit]]`은 2단계에 받지 않는다(팩 단위는 타입 파일에) | 계획 2절의 22, OD-41 (a) |
| 결정: OD-10(`[role.<r>.limits]`), OD-11(`procedures`), OD-12(`hbstudio.toml`), OD-13(버전), OD-14(`[image]`), OD-15(`extends`), OD-16(키, 배선, 정격, 지문), OD-17(매니페스트와 id 규칙), OD-68(`[var]`) | 꾸러미 S2-C 결정 1절(권고대로) |
| 예제 프로젝트의 파일, `ecu_a`·`ecu_b`의 `[var]`, 예제 벤치의 `bus` | 설계 14장. S2-C 결정 7절(벤치의 `bus`), 9절 행 b의 5(그때의 `dut-value-missing`. 판단 D-27 뒤로 `ecu_b`가 `alive_id`를 물려받아 그 진단은 없다, 17절) |
| 크레이트의 몫: DUT 프로필, 벤치 파일, 매니페스트의 모델. 역할 해석, 한계, 배선, 정격 교집합, 안전 지문 | 설계 11장 |
| 계약 24: 모델의 효과 `emit`, `put`, 읽기 인자가 있는 모델 조건, 예제 모델의 규칙 | 꾸러미 S2-C 계획 4절 계약 24, 1.2절, 1.3절, 부록 B D-3.6. 설계 14장의 모델 |
| 계약 변경 S3-CB: 주소의 꼴과 정규형, 장비 신원 상태, `min_from`, `[image]`의 형식 선언 | 31.1절의 표 |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 14절(계약 16), 29절(계약 23), 5.4절(계약 24), 31.9절(S3-CB)에 모았다. 구현 꾸러미 S2-N7이 계약 23과 24의 본문을 쓰며 고른 읽기는 30절이다. 14절은 주도 세션이 확인했다(꾸러미 S1-C 결정 18절). 29절은 계약 23의 병합 때 확인한다.

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Name`, `TypeName`, `TypeId`, `Quantity`, `QuantityError`, `Value`, `Nanos`, `Spanned`, `Decoded`, `Tree`, `TreeTable`, `UnitTable`, `Digest`, `Rating`, `AddressRange`, `EffectClass`, `Origin`은 `hbs_schema`의 것이고 `Condition`은 `hbs_script`의 것이다. 이 크레이트는 다시 내보내지 않는다. 이 절은 계약 16의 표면과, 계약 23이 넓힌 두 구조체(`DutProfile`, `Role`)다. 계약 23이 더한 나머지는 15절에 있다.

```rust
pub struct DutProfile { pub name: Name, pub extends: Option<Spanned<Name>>, pub sim: Option<Spanned<String>>,
    pub procedures: Option<Spanned<String>>, pub features: Vec<Name>, pub safe_order: Option<Vec<Name>>,
    pub pause_limit: Option<Quantity>, pub idle_limit: Option<Quantity>, pub allow_unguarded: Vec<UnguardedRef>,
    pub identify: Vec<Condition>, pub rails: Vec<Rail>, pub limits: Vec<Limit>, pub roles: Vec<Role>,
    pub images: Vec<Image>, pub vars: Vec<Var>, pub inherited: Vec<Inherited> }      // 계약 23이 넓혔다(15.2절)
pub struct Rail { pub name: Name, pub nominal: Quantity, pub min: Quantity, pub max: Quantity, pub max_current: Quantity }
pub struct Role { pub name: Name, pub type_name: TypeName, pub needs: Vec<Name>, pub feeds: Option<Name>,
    pub switches: Option<Name>, pub limits: Vec<RoleLimit>, pub safe: Option<Spanned<Name>>,
    pub flash_regions: Vec<AddressRange>, pub target: Option<TreeTable> }              // 계약 23이 넓혔다(15.2절)
pub struct LimitBinding { pub kind: Name, pub min: Option<Quantity>, pub max: Quantity, pub origin: String, pub min_origin: Option<String> }
pub enum LimitLookup { Bound(LimitBinding), Unbound, NoSuchRole }
pub struct SimModel { pub initial: Vec<InitialState>, pub rules: Vec<Rule> }
pub struct InitialState { pub role: Name, pub values: Vec<(Name, Value)> }
pub struct Rule { pub when: Vec<Condition>, pub after: Nanos, pub effects: Vec<RuleEffect> }
#[non_exhaustive] pub enum RuleEffect { Draw { role: Name, input: Name, value: Quantity },
    Emit { role: Name, reading: Name, fields: Vec<(Option<Name>, Spanned<String>)> },    // 계약 24(5.1절)
    Put { role: Name, table: Name, key: Spanned<String>, value: Spanned<String> } }      // 계약 24(5.1절)
pub enum BenchKind { KeyUnknown, KeyMissing, ValueType, SchemaUnknown, NameInvalid, NameMismatch, UnitMissing,
    UnitUnknown, DimensionMismatch, RailUnknown, RailOrder, ConditionInvalid, OperandNotAllowed, EffectMissing,
    SimModelMissing,
    // 계약 23(25절)
    MemberDuplicate, RoleUnknown, SafeOrderEmpty, LimitUnknown, LimitBindingConflict, LimitOrder, ExtendsInvalid,
    ExtendsNeedsChain, ChainEmpty, ValueOutOfRange, DigestInvalid, AddressRangeInvalid, AddressRangeOrder, AddressInvalid,
    WireInvalid, PathForm, FileNotListed, IdNamespace, VersionInvalid, KeyConflict, UnitInManifest, WordUnknown }
                                                                              // + Copy. S2-N7이 NotSupportedYet과 NotInThisStage를 없앴다
impl BenchKind { pub fn as_str(&self) -> &'static str; }

pub fn decode_dut_profile(tree: &Tree, units: &UnitTable, expected_name: Option<&str>) -> Decoded<DutProfile>;
pub fn decode_sim_model(tree: &Tree, units: &UnitTable) -> Decoded<SimModel>;
impl DutProfile { pub fn limit(&self, role: &Name, kind: &Name) -> LimitLookup; }   // 계약 23이 넓혔다(3절)
```

| 타입 | 뜻 | 불변식(복호한 값에서) |
|---|---|---|
| `DutProfile` | DUT 프로필 하나. 계약 23의 키를 쓰지 않은 파일(1단계의 파일)에서는 계약 23의 멤버가 모두 "선언 없음"(`None`, 빈 목록)이다 | `rails`와 `roles`는 파일의 키 순서다. 한 표 안의 이름은 겹치지 않는다(TOML이 같은 키를 거부한다). 계약 23의 멤버와 불변식은 15.2절 |
| `DutProfile::sim` | 시뮬레이션 모델의 경로, 쓴 글 그대로 | 범위는 프로필 파일에서 그 값의 범위(따옴표 포함, `hbs_schema.md` 10절 규칙 2). 경로를 푸는 것은 `hbs_files::resolve_sibling`이다. `None`이면 모델이 없다 |
| `Rail` | 전원 레일 하나 | `nominal`, `min`, `max`는 전압, `max_current`는 전류. `min <= nominal <= max` |
| `Role` | 보드가 필요로 하는 논리 장비 하나 | `type_name`은 판이 없는 이름이다. `needs`는 쓴 순서. `feeds`는 이 프로필의 레일 이름이다. 계약 23의 멤버는 15.2절 |
| `LimitBinding` | 역할 하나가 한계 종류 하나에 대해 가진 한계 | `origin`은 최대값을 정한 프로필 경로(`rail.vbat.max`), `min_origin`은 최소값의 경로(`rail.vbat.min`). `min`은 권고다: 그 아래는 허용하고 적는다 |
| `LimitLookup` | 한계를 찾은 결과 | 3절 |
| `SimModel` | 시뮬레이션 모델 하나 | `initial`과 `rules`는 파일 순서다 |
| `InitialState` | 역할 하나의 쌍둥이가 타입의 기본값 대신 갖고 시작하는 상태 값 | `values`는 파일 순서다 |
| `Rule` | 규칙 하나: 조건이 모두 참이면 `after` 뒤에 효과가 적용된다 | `when`의 범위는 조건 글 자신 안의 위치다. 파일의 위치가 아니다(`hbs_script.md` 6절) |
| `RuleEffect::Draw` | 규칙이 살아 있는 동안 역할 `role`의 쌍둥이 입력 `input`을 `value`로 몬다 | 입력이 쌍둥이에 있는지, 차원이 맞는지는 `hbs_sim`이 본다 |
| `RuleEffect::Emit` | 규칙이 살아 있음이 되는 순간 역할 `role`의 쌍둥이가 사건 읽기 `reading`의 사건 하나를 낸다(계약 24) | `fields`는 쓴 순서다. `None`은 글 하나로 쓴 기본 필드다. 글은 쓴 그대로이고 범위는 따옴표를 포함한 값의 범위다. 읽기와 필드가 있는지, 글의 타입은 `hbs_sim`이 본다 |
| `RuleEffect::Put` | 규칙이 살아 있음이 되는 순간 역할 `role`의 쌍둥이 표 `table`의 `key`에 `value`를 쓴다(계약 24). 규칙이 쉬어도 남는다 | 열쇠와 값은 쓴 그대로의 글과 범위다. 표가 있는지, 글의 타입은 `hbs_sim`이 본다 |
| `BenchKind` | 이 크레이트의 복호기가 내는 지적의 종류 | `as_str()`이 `Diagnostic::kind`에 들어가는 고정 이름이다(6절, 계약 23의 종류는 25절) |

- `LimitLookup`에는 clippy의 `large_enum_variant`를 이유와 함께 받아들인 표시가 있다. 계획이 `Bound(LimitBinding)`을 평범한 데이터로 정했기 때문이다. 그대로 둔다.
- 이 계약의 타입에는 `Display` 구현이 없다. 진단을 `파일:줄:칸`으로 보이는 일은 원문을 가진 쪽이 `range`에서 한다(`hbs_schema.md` 9.2절). 사용자가 보는 글은 계약 21의 `hbs_cli.md`가 가진다.
- 이름의 꼴은 이 문서에서 두 말로만 쓴다(29절의 17).
  - **타입 이름 꼴**: `TypeName::new`가 받는 글. 이름 하나, 또는 이름 여럿을 점 하나씩으로 이은 것이다(`supply`, `std`, `acme.relay8`, `hbs_schema.md` 5절).
  - **점으로 한정한 이름**: 점이 하나 이상 든 타입 이름 꼴이다(`std.can`, `acme.relay8`). 맨 이름(`supply`, `std`)은 타입 이름 꼴이지만 점으로 한정한 이름이 아니다.
  - 판이 붙은 글(`supply@1`)은 둘 다 아니다.

## 3. 한계의 묶음 (`DutProfile::limit`)

역할은 `[role.<r>.limits]`(계약 23)와 `feeds`로 한계에 묶인다(설계 2: "역할이 그 종류를 DUT 프로필의 한계에 묶는다", 설계 14: "전압과 전류 한계를 vbat에 묶는다"). `limit(role, kind)`는 다음 순서로 답한다. 이 함수는 계약 23의 행에서 넓힌 진짜 본문이다. 1단계의 모든 프로필에는 역할의 `limits`가 비어 있으므로 1단계의 답은 그대로다(계획 W-1).

1. `roles`에 이름이 `role`인 역할이 없으면 `NoSuchRole`.
2. 그 역할의 `limits`에 종류가 `kind`인 항목이 있으면 그 항목의 한계 `n`(프로필의 `limits`에서 이름으로 찾은 것)에 묶인다: `Bound { kind, min: n.min, max: n.max, origin: "limit.<n>.max", min_origin: n.min이 있을 때 Some("limit.<n>.min") }`. 그 이름의 한계가 프로필에 없으면 `Unbound`다(복호한 프로필에는 없다: `limit-unknown`).
3. 그 역할에 `feeds`가 없으면 `Unbound`.
4. `feeds`가 이 프로필의 레일 이름이 아니면 `Unbound`. 복호한 프로필에는 이런 역할이 없다(`rail-unknown`). 손으로 만든 프로필에는 있을 수 있다.
5. 레일 `r`(이름 `<r>`)에 대해:

   | `kind` | 결과 |
   |---|---|
   | `voltage` | `Bound { kind, min: Some(r.min), max: r.max, origin: "rail.<r>.max", min_origin: Some("rail.<r>.min") }` |
   | `current` | `Bound { kind, min: None, max: r.max_current, origin: "rail.<r>.max_current", min_origin: None }` |
   | 그 밖 | `Unbound` |

- 한계 종류는 이름으로 정확히 견준다. 대소문자가 다르거나 비슷한 이름(`Voltage`, `voltage_max`)은 `Unbound`다. 기본값으로 채우지 않는다(ADR 0021).
- 복호한 프로필에서는 한 종류를 두 곳(`limits`와 `feeds`)에서 묶는 역할이 없다(`limit-binding-conflict`). 그래서 2번이 3~5번보다 먼저인 차례는 복호한 프로필에서 두 후보 가운데 고르는 일이 되지 않는다. 손으로 만든 값에서는 2번의 답이다.
- `origin`은 풀린 프로필의 TOML 경로다. 그 항목을 어느 조상이 적었는지는 `source_of("limit.<n>")`, `source_of("rail.<r>")`가 답한다(17절).
- `nominal`은 어떤 한계도 아니다.
- 가드와 계획기는 이 답을 그대로 쓴다. 바인딩이 없는 한계 종류는 계획에서 `limit-unbound`, 실행에서 `limit_unbound`다(계약 21, 43).

## 4. DUT 프로필의 복호 (`decode_dut_profile`)

`decode_dut_profile(tree, units, expected_name)`은 `*.dut.toml`의 트리를 복호한다. 양은 `units`로 읽는다(`Quantity::parse`, `hbs_schema.md` 4.3절). 이 절은 1단계 키의 규칙이다. 계약 23의 키는 16절이 정하고, 함수 전체의 답은 16.7절이다(S2-N7부터. 그 전에는 계약 23의 키가 이 표대로 `not-supported-yet`이었다). 이 절과 5절의 "범위"는 트리의 범위(`hbs_schema.md` 10절)다: 키의 범위는 `key_range`, 값의 범위는 `TreeValue::range`, 표의 범위는 그 표의 `range`다.

**뿌리 표**

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `schema` | 정수 | 예 | 남지 않는다 | 1이 아닌 정수면 `schema-unknown`. 정수가 아니면(글 `"1"`, 부동소수) 공통 규칙의 `value-type`이다 |
| `name` | 글 | 예 | `name` | 이름(`hbs_schema.md` 5절)이 아니면 `name-invalid`. `expected_name`이 `Some(e)`이고 이름이 `e`와 정확히 같지 않으면 `name-mismatch` |
| `sim` | 글 | 아니오 | `sim`: 읽은 글과 값의 범위 | 없으면 경고 `sim-model-missing`이고 `sim`은 `None`이다 |
| `rail` | 표 | 아니오 | `rails`: 항목마다 레일 하나, 키 순서 | 아래 |
| `role` | 표 | 아니오 | `roles`: 항목마다 역할 하나, 키 순서 | 아래 |
| `extends`, `procedures`, `features`, `safe_order`, `pause_limit`, `idle_limit`, `allow_unguarded`, `identify`, `image`, `var`, `limit` | | | | 16.1절 |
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
| `type` | 글 | 예 | `type_name` | 타입 이름 꼴(2절: 맨 이름과 점으로 한정한 이름)이 아니면 `name-invalid`. `supply@1`처럼 판이 붙은 글도 그렇다 |
| `feeds` | 글 | 아니오 | `feeds` | 이름이 아니면 `name-invalid`. 이 파일의 `rail` 표에 그 이름의 항목이 없으면 `rail-unknown`. 그 레일 항목에 다른 지적이 있어도 항목이 있으면 `rail-unknown`이 아니다 |
| `needs` | 글의 배열 | 아니오 | `needs`: 쓴 순서, 겹침도 그대로. 없으면 빈 목록 | 원소가 글이 아니면 `value-type`, 이름이 아니면 `name-invalid`(원소의 범위) |
| `switches`, `safe`, `flash_regions`, `limits`, `target` | | | | 16.2절 |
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
| `emit` | 표 | 아니오 | `effects`의 `Emit` | 5.1절 |
| `put` | 표 | 아니오 | `effects`의 `Put` | 5.1절 |
| `on` | 표 | 아니오 | `effects`의 `On`(응답 규칙) | 5.5절(FX-TWIN) |
| 그 밖 | | | | `key-unknown` |

- `draw`, `emit`, `put`이 모두 없으면 `effect-missing`이고 범위는 그 규칙 표의 범위다. 효과의 차례는 키의 파일 순서다(5.1절). `on`이 있는 규칙(응답 규칙)의 효과 키는 `emit`과 `put`이다(5.5절).
- `when`의 원소마다 `hbs_script::parse_condition(글)`을 부른다. 범위는 모두 그 원소(글 값)의 범위다. 조건의 위치를 파일의 위치로 옮기지 않는다: 글 안에 탈출 문자가 있으면 두 위치가 어긋나기 때문이다(`hbs_script.md` 10절).

  | `parse_condition`의 결과 | 복호 |
  |---|---|
  | `Ok`, 5.1절이 받는 꼴 | 그 `Condition`을 담는다. 범위는 글 안의 위치다 |
  | `Ok`, 왼쪽이 `Operand::Reading`이 아니다(맨 이름, `call`, `$`), 또는 원천만 쓴 조건 | `operand-not-allowed`. 모델의 조건은 `역할.읽기[.필드]`(인자 포함)만 받는다(계획 2.4절) |
  | `Ok`, 시험이 `contains`나 `matches`이거나 5.1절이 받지 않는 값(`+-`, `$` 참조)이 든다 | `condition-invalid` |
  | `Err` | `condition-invalid` |

  왼쪽을 먼저 본다. 계약 23의 행에서 S2-N7까지는 1단계의 꼴(왼쪽이 인자 없는 `역할.읽기[.필드]`나 맨 이름, 시험이 비교나 범위, 값이 수·양·낱말) 밖의 조건이 다른 어떤 지적보다 먼저 `not-supported-yet`이었다(꾸러미 S2-C 계획 W-4).

  원소가 글이 아니면 `value-type`이다. 빈 배열은 받는다: 조건이 없는 규칙은 언제나 참이다. 역할과 읽기가 있는지는 `hbs_sim`이 본다.
- `draw`는 키 `role`(글, 이름, 필수)과 입력 키 하나 이상이다. 입력 키마다 효과 하나 `Draw { role, input: 키, value }`이고 파일 순서다.
  - `role`이 없으면 `key-missing`(그 `draw` 표의 범위). 이름이 아니면 `name-invalid`.
  - 입력 키가 이름이 아니면 `name-invalid`(키의 범위). 그래도 `role`이 아닌 키는 입력 키이므로 그 `draw`는 `effect-missing`을 받지 않는다. 값은 양의 글이고 공통 규칙대로 읽는다. 차원은 보지 않는다(입력의 차원은 타입이 안다).
  - 입력 키가 하나도 없으면 `effect-missing`(그 `draw` 표의 범위). 빈 `draw`(`draw = {}`)는 `key-missing`(`role`)과 `effect-missing` 둘을 받는다.

### 5.1 계약 24: 효과 `emit`과 `put` (S2-N7 뒤)

꾸러미 S2-C 계획 4절의 계약 24와 부록 B D-3.6이다. 규칙은 `draw`, `emit`, `put` 가운데 무엇이든 가질 수 있고 셋 다 없으면 `effect-missing`이다(그 규칙 표). 효과의 차례는 키의 파일 순서이고, `draw` 표 안의 입력은 그 자리에서 파일 순서다. 복호기는 역할의 타입을 모른다: 사건 읽기, 필드, 표가 있는지와 글의 타입은 `hbs_sim`이 본다(`hbs_sim.md` 4.6절).

| 키 | TOML 값 | 모델 | 확인 |
|---|---|---|---|
| `emit` | 표 | `Emit` 하나 | 아래 |
| `put` | 표 | `Put` 하나 | 아래 |

- `emit = { role = "<역할>", <사건 읽기> = <값> }`: 키 `role`(글, 이름, 필수)과 그 밖의 키 정확히 하나. 그 키가 사건 읽기의 이름이다. 값이 글이면 그 읽기의 기본 필드의 글이고 `fields = [(None, 글)]`이다(`emit = { role = "uart", line = "BOOT OK" }`). 값이 표이면 필드 이름마다 글이고 `fields = [(Some(필드), 글), ...]`, 파일 순서다(`frame = { id = "0x123", data = 'hex"0102"', dlc = "2" }`).
  - `role`이 없으면 `key-missing`(그 `emit` 표). 사건 읽기의 키가 없으면 `effect-missing`(그 `emit` 표), 둘째 키부터는 `key-conflict`(그 키). 이름이 아닌 `role`, 읽기 키, 필드 키는 `name-invalid`. 글도 표도 아닌 값, 글이 아닌 필드 값은 `value-type`. 빈 필드 표는 `effect-missing`(그 표).
- `put = { role = "<역할>", table = "<표>", key = "<글>", value = "<글>" }`: 네 키가 모두 필수이고(`key-missing`, 그 `put` 표), 그 밖의 키는 `key-unknown`. `role`과 `table`은 이름(`name-invalid`), `key`와 `value`는 글(`value-type`)이다. 같은 표의 같은 열쇠를 여러 규칙이 써도 된다.
- 글은 쓴 그대로 범위와 함께 남는다(`Spanned<String>`). 범위는 따옴표를 포함한 그 값의 범위다(`hbs_schema.md` 10절 규칙 2). 기본 문자열과 리터럴 문자열(`'hex"01"'`)이 같다: 값은 따옴표 안의 글이다.
- 조건은 읽기 인자를 받는다(부록 B D-3.6: `probe.read32 addr=0x20000000 == 1`). 왼쪽은 `역할.읽기[.필드]`에 인자가 붙은 것이고, 인자와 비교의 값은 수, 양, 낱말, `0x`·`0b` 정수, 글, 바이트다. 그 밖의 계약 22 꼴(`call`이나 `$`인 원천, 원천만 쓴 조건, `contains`, `matches`, `+-`, `$` 참조인 값)은 `operand-not-allowed`(왼쪽)이거나 `condition-invalid`(값)다. 사건 읽기가 왼쪽에 오는지는 타입을 알아야 하므로 여기서 보지 않는다(`hbs_sim.md` 4.6절, 16절 33).

### 5.2 S2-N7이 닫은 것

S2-N7 전까지 `decode_sim_model`은 1단계의 본문 그대로였다(계획 W-1, W-2 (a)): `emit`은 `not-supported-yet`, `put`은 `key-unknown`이고 `put`만 있는 규칙은 `effect-missing`도 받았으며, 읽기 인자와 계약 22의 값 꼴이 든 조건은 `not-supported-yet`이었다. 그래서 `ecu_a.sim.toml`은 값을 내지 않았다.

S2-N7 뒤에는 5.1절대로 복호한다.

- `decode_sim_model(<ecu_a.sim.toml의 트리>, &UnitTable::product())`의 값이 `Some(sim_ecu_a())`이고 지적이 없다(`tests/decode_files`). 데모 모델은 `rpm`이 든 단위 표로 `Some(sim_rig_a())`다.
- 5.1절의 지적마다 사례가 있다(`tests/model_effects`).
- 넘김으로 고친 1단계 시험(S2-C 결정 23절): `model_findings`의 `emit` 시험은 `emit_decodes_alone_or_beside_draw_in_the_order_of_its_keys`가 되었고 두 규칙의 모델을 견준다. 같은 모듈의 `contains`, `+-` 사례는 `condition-invalid`(syntax)다. `src/decode_model.rs`의 단위 시험 `every_later_form_of_a_condition_is_no_model_form`은 5.1절의 꼴 표를 보는 시험 셋이 되었다.
- 효과 `Emit`, `Put`을 받은 `hbs_sim::World::new`의 답은 `hbs_sim`의 것이다(`hbs_sim.md` 4.6절, S2-N10).

### 5.3 예제 모델 `ecu_a.sim.toml` (주인: 계약 24)

`fixtures/s2/example/duts/ecu_a.sim.toml`. 프로필 `ecu_a`의 `sim`이 가리키는 파일이고, `ecu_b`가 물려받는다. LF, BOM 없음, 끝 줄바꿈 하나, 탭과 줄 끝 공백 없음. 2123바이트, 50줄. 머리의 주석 두 줄 다음 3번 줄이 판 필드 `schema = 1`이다(`fixtures/README.md`). 주석 줄은 한국어이고 나머지는 ASCII다. 주석 두 줄 뒤(판 필드부터 끝까지)는 설계 14장의 모델 블록 그대로다(바이트까지, `tests/ecu_a_model`이 본다). 첫 규칙은 설계 14장의 첫 테스트의 것이다. 나머지 일곱은 6.11절의 S1~S3과 설계 14장의 테스트가 까닭 있게 지나가게 하려고 더했다(부록 B D-3.6, 계획 1.2절). 설계 14장은 처음에 첫 규칙 하나만 적었고, 단계 끝 문서 손질(꾸러미 S2-D3)이 파일 전체를 실었다(꾸러미 S2-C 결정 23절의 e1 9).

| # | 줄 | `when` | `after` | 효과 | 까닭 |
|---|---|---|---|---|---|
| `M1` | 5 | `main.output == on`, `main.voltage >= 9 V`, `ign.state == closed`, `probe.state == running` | `300 ms` | `emit = { role = "uart", line = "BOOT OK" }`, `draw = { role = "main", current = "250 mA" }` | 설계 14장. `probe.go` 뒤 300 ms에 배너와 전류 |
| `M2` | 12 | `M1`의 앞 셋과 `probe.state == disconnected` | `300 ms` | `M1`과 같다 | S1: 디버거가 붙지 않은 보드도 전원과 점화로 부팅한다 |
| `M3` | 19 | 없음 | `0 s` | `put = { role = "probe", table = "memory", key = "0x1FFF0000", value = "0xEC0A0001" }` | S2: 프로필의 `[identify]`가 읽는 신원 값(`probe.read32 addr=0x1FFF0000 == 0xEC0A0001`, 계획 1.2절) |
| `M4` | 25 | 없음 | `0 s` | `put = { role = "probe", table = "symbol", key = "boot_state", value = "0" }` | 부팅 전의 `boot_state`. `wait until`의 표본이 처음부터 값을 갖는다 |
| `M5` | 31 | `main.output == on`, `main.voltage >= 9 V`, `probe.state == running`, `probe.image == loaded` | `400 ms` | `put = { role = "probe", table = "memory", key = "0x20000000", value = "0xCAFE0001" }` | S2와 설계 14장 둘째 테스트의 RAM 표식 |
| `M6` | 36 | `M5`와 같다 | `500 ms` | `put = { role = "probe", table = "symbol", key = "boot_state", value = "3" }` | 부팅을 마친다. 표식이 먼저이므로 `wait until` 뒤의 `expect`가 이미 참이다 |
| `M7` | 42 | `main.output == on`, `main.voltage >= 9 V` | `0 s` | `emit = { role = "bus", frame = { id = "0x700", data = 'hex"01"', dlc = "1" } }` | S3: 전원이 들어온 순간의 네트워크 관리 프레임. 둘째 반복부터 창의 장벽 앞에 놓이는 프레임이다(계획 1.3절 `s3_cycle`: "a frame before the barrier") |
| `M8` | 47 | `M7`과 같다 | `100 ms` | `emit = { role = "bus", frame = { id = "0x123", data = 'hex"0102"', dlc = "2" } }` | S3: `within 500 ms` 안의 응용 프레임 |

**범위**(값의 범위, 따옴표 포함. `sim_ecu_a()`가 쓰고 `tests/ecu_a_model`이 글과 견준다):

| 규칙 | 글 | 범위 |
|---|---|---|
| `M1` | `"BOOT OK"` | `411..420` |
| `M2` | `"BOOT OK"` | `735..744` |
| `M3` | `"0x1FFF0000"`, `"0xEC0A0001"` | `944..956`, `966..978` |
| `M4` | `"boot_state"`, `"0"` | `1107..1119`, `1129..1132` |
| `M5` | `"0x20000000"`, `"0xCAFE0001"` | `1443..1455`, `1465..1477` |
| `M6` | `"boot_state"`, `"3"` | `1661..1673`, `1683..1686` |
| `M7` | `"0x700"`, `'hex"01"'`, `"1"` | `1920..1927`, `1936..1945`, `1953..1956` |
| `M8` | `"0x123"`, `'hex"0102"'`, `"2"` | `2080..2087`, `2096..2107`, `2115..2118` |

**다이제스트** `fixtures/s2/digests/model.txt`: 첫 줄 `hbs-digests 1`, 그다음 한 줄 `sha256:<16진수>  fixtures/s2/example/duts/ecu_a.sim.toml`, LF, 끝 줄바꿈 있음. `tests.txt`, `example.txt`와 같은 꼴이다. sha256은 `26dd6dc39341bae4f97e129c6359737ee8d4af7d1bc9b4c0295fc55a6041e345`이다. Git Bash의 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 계산했고 같았다. 범위는 파일의 줄 시작에서 셌다.

**코드** (`hbs_bench::fixtures`, 계약 24). 손으로 만든 값이다. 복호기와 해석기를 부르지 않는다.

| 이름 | 돌려주는 것 |
|---|---|
| `TEXT_SIM_ECU_A`, `TEXT_DIGESTS_MODEL` | 두 파일의 글(`include_str!`) |
| `digest_sim_ecu_a()` | 그 파일의 `Digest`. `model.txt`의 값이다 |
| `sim_ecu_a()` | 그 파일을 S2-N7 뒤의 `decode_sim_model`이 `UnitTable::product()`로 낼 모델: `initial` 없음, 규칙 여덟(`M1`~`M8`). 조건은 `hbs_script::fixtures::condition`으로 지었고 범위는 조건 글 안의 위치다. 효과의 글은 위 범위다 |

**계약 행의 시험.** `hbs_bench/tests/ecu_a_model`: 주석 두 줄 뒤가 설계 14장의 모델 블록과 바이트까지 같다(단계 끝 문서 손질 전에는 첫 규칙만), 파일의 바이트 성질, fixture의 규칙마다 조건과 지연과 효과와 범위가 글과 같다, 시나리오가 기대는 사실(`M1`과 `M2`는 디버거의 상태만 다르다. 프로필 `[identify]`가 읽는 주소와 견주는 값을 그 파일의 글과 `dut_ecu_a()`에서 꺼내고, 모델의 규칙 하나만이 조건과 지연 없이 그 역할의 `memory` 표의 그 주소에 그 값을 `put`한다), 프로필이 이 파일을 가리킨다, 다이제스트 파일. `hbs_files/tests/model_file`: 바이트의 SHA-256이 `model.txt`와 fixture의 값이다, `parse_toml`이 읽는다. `hbs_sim/tests/twin_forms`: 이 모델과 std 타입 다섯의 세계가 지어진다(구현 꾸러미 S2-N10 뒤. 계약 행의 판에서는 단계 골격의 답이었다, `hbs_sim.md` 14.1절). `hbs_sim/tests/premises_s2`: 그 기준 표(`hbs_sim.md` 13.7~13.11절)가 기대는 모델의 사실.

### 5.4 계획의 글자보다 더 정한 것 (계약 24)

계약 24의 병합 때 주도 세션이 확인한다.

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `emit`은 `role`과 그 밖의 키 하나이고, 그 키가 사건 읽기다. 값이 글이면 기본 필드, 표이면 필드마다 글이다. 읽기 키가 없으면 `effect-missing`, 둘째부터 `key-conflict` | 부록 B D-3.6: "besides `role`, one key that names an event reading of the role's type; its value is a string (the default field) or a table of fields" |
| 2 | `put`은 `role`, `table`, `key`, `value` 넷이 모두 필수다 | 부록 B D-3.6의 예 하나 |
| 3 | 효과의 글은 쓴 그대로 범위와 함께 두고 타입으로 읽지 않는다 | 부록 B D-3.6: "Field and key texts are typed by `hbs_sim` against the role's type (the decoder knows no type)" |
| 4 | S2-N7까지 `put`은 `key-unknown`이다(1단계의 답). 단계 골격 진단을 주지 않는다 | 부록 B D-C1은 1단계에 `not-supported-yet`이던 키에만 골격을 준다. 계획 W-1: 1단계의 입력은 1단계의 답을 지킨다(`hbs_catalog.md` 16.12절도 새 쌍둥이 키에 1단계의 답을 준다) |
| 5 | 예제 모델에 설계 14장의 규칙 말고 일곱을 더했다(5.3절의 `M2`~`M8`과 그 까닭). 지연(400 ms, 500 ms, 100 ms, 0 s)과 프레임의 값(`0x700`, `hex"01"`, `0x0102`), `boot_state`의 처음 값 0은 지은 값이다 | 계획 1.2절: "the model of design 14 with `emit`, plus the memory, symbol and frame rules the scenarios need, among them the memory value at the address `ecu_a`'s `[identify]` reads". 부록 B D-3.6: "after `probe.go` with the image loaded, `symbol boot_state = 3` and `memory 0x20000000 = 0xCAFE0001` after a delay". 계획 1.3절의 `s3_cycle`: "a frame before the barrier" |
| 6 | S1에서는 디버거가 붙지 않으므로 `probe.state`가 `disconnected`다. 설계 14장의 규칙(`probe.state == running`)만으로는 S1의 배너가 나지 않아 `M2`를 두었다 | 설계 6.11절 S1은 `probe`를 쓰지 않는다. `debugger`의 쌍둥이는 `disconnected`에서 시작한다(`hbs_catalog.md` 17.2절) |
| 7 | S2-N7 뒤의 모델 조건은 읽기 인자와 정수, 글, 바이트 값을 받는다. 그 밖의 계약 22 꼴은 받지 않는다 | 부록 B D-3.6: "Conditions may use reading arguments once contract 22 has them (`probe.read32 addr=0x20000000 == 1`)" |

### 5.5 응답 규칙 `on` (FX-TWIN, 판정 99의 GEN-R-10, GEN-V-11)

GEN-R-10과 GEN-V-11은 std `console`·`can` 쌍둥이와 DUT 모델이 테스트가 보낸 것에 답하지 못한다고 적었다. 그래서 요청과 응답이 있는 보드(셸, AT 명령, 진단 요청)를 시뮬레이션할 수 없었다. 규칙 표의 키 `on`이 그 규칙을 **응답 규칙**으로 만든다. 응답 규칙은 한 역할의 한 동작이 불릴 때마다 한 번 답한다. 같은 글을 두 번 보내면 두 번 답한다. 세계가 하는 일은 `hbs_sim.md` 6.5절이다. 이 절은 꼴과 복호다.

```toml
[[rule]]
on = { role = "uart", send_line = { text = "version?" } }
when = ["main.output == on"]
after = "20 ms"
emit = { role = "uart", line = "version 1.0" }
```

- `on = { role = "<역할>", <동작> = { <인자> = "<글>", ... } }`: 키 `role`(글, 이름, 필수)과 그 밖의 키 정확히 하나다. 그 키가 답할 동작이다. 값은 인자 글의 표이고 파일 순서다. 적은 인자는 호출이 같은 값으로 주어야 하는 인자다. 적지 않은 인자는 보지 않는다. 빈 표 `{}`는 그 동작의 모든 호출에 답한다(`on = { role = "bus", send = { id = "0x7E0" } }`는 `data`를 보지 않는다).
  - `role`이 없으면 `key-missing`(그 `on` 표). 동작 키가 없어도 `key-missing`(그 `on` 표)이다. 둘째 동작 키부터는 `key-conflict`(그 키).
  - 이름이 아닌 `role`, 동작 키, 인자 키는 `name-invalid`다. 표가 아닌 `on`과 동작의 값, 글이 아닌 인자 값은 `value-type`이다.
- 응답 규칙의 효과는 `emit`과 `put`이다. 둘 다 없으면 `effect-missing`(그 규칙 표)이다. `draw`는 받지 않는다: `on`과 `draw` 가운데 뒤에 쓴 키가 `key-conflict`다. 응답은 한 순간의 일이고, `draw`는 규칙이 살아 있는 동안 입력을 몰지만 응답 규칙은 살아 있음이 되지 않는다.
- `when`과 `after`는 다른 규칙처럼 필수이고 꼴이 같다. `after = "0 s"`도 받는다(호출의 순간에 답한다).
- **모델.** `RuleEffect::On { role, verb, args }`가 그 키의 자리(효과의 파일 순서)에 든다. `args`는 `(인자, 글)`의 목록이고, 글은 5.1절의 글처럼 쓴 그대로 범위와 함께 남는다. 복호기는 역할의 타입을 모른다: 동작과 인자가 있는지, 그 동작에 쌍둥이 항목이 있는지, 글이 인자의 타입으로 읽히는지는 `hbs_sim`의 `World::new`가 본다(`hbs_sim.md` 6.5절).
- **효과 목록 안의 자리.** `On`은 효과가 아니다. 그래도 `Rule`의 멤버가 아니라 `RuleEffect`(`#[non_exhaustive]`)의 갈래다: `Rule`과 `SimModel`은 다른 크레이트의 시험(`hbs_plan`, `hbs_engine`)이 구조체 글자로 짓고, 멤버를 더하면 그 크레이트가 깨진다(W-3). FX-TWIN 때는 효과를 차례로 보는 계획의 모델 점검(`hbs_plan.md` 6.2.2절의 `model-name-unknown`, `model-role-unknown`)이 이 갈래를 보지 않아, `on`의 역할, 동작, 인자를 처음 보는 것이 시뮬레이터의 세계였다. FX-STD7부터 계획이 같은 이름을 같은 뜻으로 먼저 본다(`hbs_plan.md` 6.2.2.1절: 역할, 동작과 그 쌍둥이 항목, 인자. 철자는 같은 둘이다). 인자의 글이 그 타입으로 읽히는지, 같은 인자를 두 번 쓴 것, 둘째 `on`과 `draw`는 지금도 세계가 본다(`UnknownRole`, `UnknownName`, `Mismatch`).
- **판.** 모델 파일의 `schema`는 1 그대로다. `on`은 이 절 앞에 `key-unknown`이어서 그런 파일은 값을 내지 않았다. `on`이 없는 파일은 이 절 앞과 같은 값으로 복호된다. 지금 파일은 그대로 읽히므로 판을 올리지 않는다(5.1절의 `emit`, `put`과 같다).
- **시험.** `hbs_bench/tests/model_answers`: 역할, 동작, 인자 글과 범위, 효과 목록 안의 자리(앞의 `emit` 뒤, 뒤의 `emit` 앞), 빈 인자 표. 위의 지적마다 종류와 층과 범위. `draw`와의 충돌(뒤에 쓴 키)과 `effect-missing`. `tests/properties`의 키 목록에 `on`이 들어 임의의 나무에서도 복호기의 성질이 지켜진다.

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
| `rail-unknown` | error | binding | `feeds`나 `switches`의 값 | 4절, 16.2절 |
| `rail-order` | error | structure | 그 레일의 표 | 4절 |
| `condition-invalid` | error | syntax | `when`이나 `check`의 그 원소 | 5절, 16.4절 |
| `operand-not-allowed` | error | structure | `when`이나 `check`의 그 원소 | 5절, 16.4절 |
| `effect-missing` | error | structure | 그 규칙의 표(응답 규칙은 `emit`과 `put`이 없을 때), 입력 키가 없는 `draw` 표, 읽기 키가 없는 `emit` 표, 또는 빈 필드 표 | 5절, 5.1절, 5.5절 |
| `sim-model-missing` | warning | structure | 뿌리 표(문서 전체). 사슬이면 잎의 뿌리 표 | 4절, 17절 |

- 값 하나에 지적은 하나다. 지적을 받은 값에 기대는 확인은 하지 않는다(읽지 못한 레일 값이 있으면 `rail-order`를 보지 않고, 이름이 아닌 `feeds`에는 `rail-unknown`을 내지 않는다).
- "값 하나에 지적 하나"는 값 자신의 종류와 꼴에 대한 지적을 말한다. 표 하나는 지적을 여럿 받을 수 있다: 빠진 필수 키마다 `key-missing` 하나이고, 규칙 표와 `draw` 표는 `key-missing`과 `effect-missing`을 함께 받을 수 있다(4절 공통 규칙, 5절).
- 한 파일의 지적은 모두 낸다. 첫 지적에서 멈추지 않는다.
- `diagnostics`는 범위의 시작 순서다. 시작이 같은 지적끼리의 순서는 계약이 아니다.
- `Decoded::value`는 심각도 `error`인 지적이 하나라도 있으면 `None`이다. 경고(`sim-model-missing`)만 있으면 `Some`이다.
- 1단계의 경계 표시 `not-supported-yet`(계획 C-7)은 부분집합을 넓힌 구현 꾸러미 S2-N7이 없앴다.
- 계약 23이 더한 종류(`member-duplicate`부터 `word-unknown`까지)의 심각도, 층, 범위는 25절이다. 원칙은 이 절과 같다.
- 종류 이름 가운데 `unit-missing`, `unit-unknown`은 설계 6.9절의 철자다. 나머지는 이 계약이 정한다(OD-27). `key-unknown`, `key-missing`, `value-type`, `schema-unknown`, `name-invalid`, `unit-missing`, `unit-unknown`, `dimension-mismatch`, `condition-invalid`, `operand-not-allowed`는 계약 17의 타입 파일 복호기와 같은 철자이고 같은 뜻이다.

## 7. 보장

이 절은 계약 16의 두 복호기의 보장이다. 계약 23의 복호기와 함수의 보장은 26.1절이고 이 절의 일곱을 포함한다.

1. 복호기는 실패하지 않고 panic하지 않는다. 어떤 트리에도 `Decoded`를 돌려준다.
2. 부분집합 밖의 키가 든 파일은 그 부분을 무시하고 복호되지 않는다: 그런 파일의 `value`는 `None`이다.
3. 모든 지적에 그 파일의 키나 값의 범위가 있다. 없는 키의 지적은 그 키가 없는 표의 범위를 가진다.
4. 값을 지어내지 않는다: 없는 선택 키는 `None`이거나 빈 목록이고, 0이나 기본 단위로 채우지 않는다. 양은 쓴 철자 그대로다(`12 V`는 mantissa 12, scale 0, `V`).
5. 같은 트리와 같은 인자는 같은 결과를 준다.
6. `limit`은 역할의 `limits`와 프로필의 한계, `feeds`와 레일에서만 답한다(3절). 이름이 비슷한 한계 종류나 역할로 답하지 않는다.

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
| 기술 파일의 모델과 그 템플릿 언어 | 계약 35(3단계). 계약 23은 매니페스트가 기술 파일을 가리키는 것만 복호한다 |
| 장비의 `settings`와 역할의 `target`을 드라이버의 스키마에 대는 검사, 주소의 전송이 드라이버의 `transports`에 있는지 | `hbs_plan`(계약 25 넓힘, S3-C4 p). 31.8절 |
| USB 식별로 적은 주소와 호스트 이름 주소를 읽는 길 | 4단계(31.2절, 31.8절). 주소의 꼴, 정규형, 장비 신원 상태는 S3-CB가 더했다(31절) |
| 장비를 여는 일, 전송별 설정 값의 검사 | 계약 32c(`hbs_transport`) |
| 신뢰 기록과 허용 | 계약 51(`hbs_machine_store`) |
| 프로필의 AI 허용 목록 | 6단계 |
| 시뮬레이션 모델의 `emit`과 `put`을 돌리는 것 | `hbs_sim`(S2-N10). 복호는 이 크레이트의 것이다(5.1절) |
| 폼 편집을 위한 범위 패치 | 계약 23(`hbs_files.md`) |

## 10. 다른 계약과의 경계

- 트리는 `hbs_files::parse_toml`이 만든다(`hbs_files.md`). 이 크레이트는 트리만 받는다.
- 조건 문법과 `parse_condition`은 계약 15(`hbs_script.md` 6절)다. 문맥이 받는 피연산자의 확인은 여기 5절이다.
- 계획기(계약 43)는 `limit`의 답으로 정적 검사(`limit-exceeded`, `limit-unbound`, 하한 미만 주석)를 하고, 가드(계약 21)는 실행 때 같은 답으로 거부한다. 둘 다 `LimitBinding::origin`과 `min_origin`으로 한계를 부른다.
- 쌍둥이 세계(계약 44)는 `SimModel`과 타입의 쌍둥이를 잇는다. 이름의 확인은 거기서 한다.
- 3단계(31절): `hbs_transport`(계약 32c)는 `TransportAddress`를 받아 연다. 장비 잠금(계약 51)은 `normal_form()`의 글이나 보고된 신원을 키로 쓴다(어느 것을 쓰는지는 51이 정한다). 엔진(계약 32a)은 `identity_state`를 부르고 그 상태가 무장에 무엇인지 정한다. 가드(계약 32a)와 계획(계약 25 넓힘)은 `min_from`과 `rating_min`으로 정격 하한을 다룬다. `hbs_files::image_segments`(S3-CS)는 `Image::format`을 읽는다.
- 계약 23: 프로필 사슬의 파일을 읽고(`read_profile_chain`), 팩을 찾고, 다이제스트를 계산하고, 이미지 구간을 읽는 것은 `hbs_files`(`hbs_files.md`)다. 역할의 타입, 그룹, 안전 낱말이 타입에 있는지, `safe_order`가 빠짐없는지, `$dut.<경로>`의 타입, 이미지 구간과 `flash_regions`의 견줌은 계획(계약 25)이다. 정격과 그룹으로 하는 실행 때의 거부는 엔진의 가드(계약 29d)다. 매니페스트를 레지스트리의 몫으로 옮기는 것은 `hbs_files::load_registry`(계약 26)다.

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

## 15. 계약 23: 넓힌 표면

계약 23(꾸러미 S2-C 계획 4절, 부록 B D-2)이 더한 표면이다. 2절의 파생 규칙이 그대로다. `BoundSource`, `Version`, `VersionReq`는 `Copy`도 있다. `Version`은 `PartialOrd, Ord, Hash`도 있다.

```rust
// ---- DUT 프로필(2절의 DutProfile, Role에 더한 멤버의 타입) ----
pub struct Limit { pub name: Name, pub min: Option<Quantity>, pub max: Quantity }              // [limit.<name>]
pub struct RoleLimit { pub kind: Name, pub limit: Name }                                       // [role.<r>.limits]의 항목
pub struct UnguardedRef { pub role: Name, pub vendor: Option<Name>, pub verb: Name }
pub struct Image { pub name: Name, pub path: Spanned<String>, pub sha256: Option<Digest>, pub base: Option<u64>,
    pub format: Option<ImageFormat> }                                                          // format: S3-CB(31.5)
pub struct Var { pub name: Name, pub value: VarValue }
pub enum VarValue { Quantity(Quantity), Text(String), Int(i128), Bool(bool) }
pub struct Inherited { pub path: String, pub from: Name }
pub enum DutValue { Quantity(Quantity), Text(String), Int(i128), Bool(bool), Image(Name), Missing, NotAValue }
impl DutProfile {
    pub fn value_at(&self, path: &[&str]) -> DutValue;                    // 진짜. 18절
    pub fn values(&self) -> Vec<(String, DutValue)>;                      // 진짜. 18절
    pub fn source_of(&self, path: &str) -> Option<&Name>;                 // 진짜. 17절
}
pub struct DutLayer { /* 비공개 */ }
impl DutLayer { pub fn name(&self) -> &Name; pub fn extends(&self) -> Option<&Spanned<Name>>; }
pub fn decode_dut_layer(tree: &Tree, units: &UnitTable, expected_name: Option<&str>) -> Decoded<DutLayer>;   // S
pub fn resolve_profile(leaf_first: &[DutLayer]) -> Decoded<DutProfile>;                                       // S

// ---- 벤치 ----
pub struct Bench { pub name: Name, pub devices: Vec<Device>, pub wiring: Vec<Wire>, pub dut_wiring: Vec<DutWiring> }
pub struct Device { pub name: Name, pub driver: Spanned<TypeName>, pub address: Spanned<Address>, pub unit: Option<u32>,
    pub expect: Vec<(Name, String)>, pub settings: Option<TreeTable> }
pub struct Address { pub transport: Name, pub rest: String }
pub struct Wire { pub role: Name, pub target: Spanned<WireTarget> }
pub struct WireTarget { pub device: Name, pub rest: Vec<String> }
pub struct DutWiring { pub dut: Name, pub wires: Vec<Wire> }
pub fn decode_bench(tree: &Tree, expected_name: Option<&str>) -> Decoded<Bench>;                              // S
pub fn wires_for(bench: &Bench, dut: &Name) -> Vec<Wire>;                                                     // 진짜. 20절

// ---- 배선과 정격 ----
pub struct EndpointDecl { pub id: Name, pub type_id: TypeId, pub groups: Vec<Name>, pub channels: Vec<String>, pub rating: Vec<Rating> }
pub struct DeviceDecl { pub device: Name, pub endpoints: Vec<EndpointDecl> }
pub struct RoleType { pub role: Name, pub type_id: TypeId }
pub struct ResolvedRole { pub role: Name, pub device: Name, pub endpoint: Name, pub channel: Option<String>,
    pub groups: Vec<Name>, pub rating: Vec<Rating> }
#[non_exhaustive] pub enum WiringProblem { Unwired { role }, Duplicate { role, targets }, DeviceUnknown { role, target },
    NotOpened { role, target }, TypeNotOffered { role, target }, Ambiguous { role, target }, ChannelMissing { role, target },
    EndpointUnknown { role, target }, ChannelUnknown { role, target }, TypeMismatch { role, target, wanted, offered },
    GroupMissing { role, target, group }, ChannelShared { role, target, with } }
pub struct Wiring { pub roles: Vec<ResolvedRole>, pub problems: Vec<WiringProblem> }
pub fn resolve_wiring(bench: &Bench, profile: &DutProfile, types: &[RoleType], opened: &[DeviceDecl]) -> Wiring;   // S
pub struct EffectiveLimit { pub kind: Name, pub min: Option<Quantity>, pub max: Quantity, pub max_from: BoundSource,
    pub origin: String, pub min_origin: Option<String>,
    pub min_from: Option<BoundSource>, pub rating_min: Option<Quantity> }                     // 마지막 둘: S3-CB(31.4)
pub enum BoundSource { Limit, Rating }
pub enum RatingCheck { Covered(EffectiveLimit), Short { nominal: Quantity, rating_max: Quantity } }
pub enum IntersectError { KindMismatch { limit: Name, rating: Name }, Compare(QuantityError) }
pub fn intersect(binding: &LimitBinding, nominal: Option<&Quantity>, rating: &Rating) -> Result<RatingCheck, IntersectError>;   // S

// ---- 안전 지문 ----
pub struct IdentityNote { pub device: Name, pub state: String, pub reported: Option<String> }
pub enum FingerprintError { ControlCharacter { item: String } }
pub fn safety_fingerprint_text(profile: &DutProfile, wiring: &[ResolvedRole], identities: &[IdentityNote])
    -> Result<String, FingerprintError>;                                                                      // S

// ---- 프로젝트 파일과 버전 ----
pub struct Version { pub major: u64, pub minor: u64, pub patch: u64 }
pub enum VersionReq { Exact(Version), Caret { major: u64, minor: Option<u64>, patch: Option<u64> } }
impl Version { pub fn parse(text: &str) -> Option<Version>; }                                                 // 진짜. 23절
impl VersionReq { pub fn parse(text: &str) -> Option<VersionReq>; pub fn matches(&self, version: &Version) -> bool; }   // 진짜
pub struct Project { pub packs: Vec<PackPin>, pub types: Vec<TypePin> }
pub struct PackPin { pub id: TypeName, pub version: Spanned<VersionReq> }
pub struct TypePin { pub name: TypeName, pub major: u32 }
pub fn decode_project(tree: &Tree) -> Decoded<Project>;                                                       // S

// ---- 팩 매니페스트 ----
pub struct PackManifest { pub id: TypeName, pub version: Version, pub host_api: VersionReq, pub license: String,
    pub files: Vec<Spanned<String>>, pub drivers: Vec<DriverDecl>, pub types: Vec<Spanned<String>>, pub commands: Vec<CommandEntry> }
pub struct DriverDecl { pub id: TypeName, pub implements: Vec<TypeId>, pub groups: Vec<Name>, pub transports: Vec<Name>,
    pub settings: Vec<ParamSchema>, pub target: Vec<ParamSchema>, pub open_effects: Vec<Name>, pub identify: Option<String>,
    pub body: DriverBody }
pub enum DriverBody { Descriptor(Spanned<String>), Run(RunSpec) }
pub enum RunSpec { Program { program: String }, Interpreter { interpreter: Name, args: Vec<String> } }
pub enum CommandEntry { Group { id: Spanned<String>, file: Spanned<String> }, Code(CodeCommandDecl) }
pub struct CodeCommandDecl { pub id: Spanned<String>, pub run: RunSpec, pub params: Vec<ParamSchema>, pub outputs: Vec<OutputSchema>,
    pub roles: Vec<(Name, TypeName)>, pub effects: Vec<EffectClass>, pub sim_host_only: bool }
pub struct ParamSchema { pub name: Name, pub type_word: Spanned<String>, pub range: Option<Spanned<String>>, pub default: Option<Spanned<String>> }
pub struct OutputSchema { pub name: Name, pub unit: Option<String>, pub origin: Origin, pub class: Spanned<String> }
pub fn decode_manifest(tree: &Tree, expected_id: Option<&str>) -> Decoded<PackManifest>;                     // S
```

### 15.1 골격 (S2-N7이 채웠다)

`S`로 적은 함수는 계약 23의 병합 때 단계 골격이었다(계획 C-1): 복호기 넷과 `resolve_profile`은 `not-in-this-stage` 진단 하나와 값 `None`, `resolve_wiring`, `intersect`, `safety_fingerprint_text`는 각자의 `NotInThisStage` 갈래를 답했다. 구현 꾸러미 S2-N7이 모두 채웠고 그 갈래들과 종류 `not-in-this-stage`를 없앴다. 이제 모든 함수가 진짜 본문이고 시험이 있다(28절).

### 15.2 넓힌 멤버와 그 불변식 (W-3의 모양 바뀜)

계약 23은 병합된 크레이트가 읽는 두 구조체에 멤버를 더했다(계획 W-3, 이름으로 적는다). 계약 23의 키를 쓰지 않은 파일을 복호한 값과 모든 1단계 fixture의 값에서 새 멤버는 "선언 없음"이다(`None`, 빈 목록). 빌더 `fixtures::dut_profile`, `fixtures::role`이 새 멤버를 "선언 없음"으로 채운다. `BenchKind`에 갈래 23개를 더했고(`#[non_exhaustive]`가 아니다: 이 크레이트 밖에서 빠짐없이 `match`하는 곳은 없다), S2-N7이 단계 표시 둘(`NotSupportedYet`, `NotInThisStage`)을 없앴다. 갈래는 37개다.

| 멤버 | 뜻 | 불변식(복호한 값에서) |
|---|---|---|
| `DutProfile::extends` | 잎 파일에 쓴 `extends`와 그 값의 범위 | 이름이다 |
| `procedures` | DUT 절차 파일의 경로, 쓴 글 그대로(OD-11 (a)) | 경로를 푸는 것은 호출자(`hbs_files::resolve_sibling`)다 |
| `features` | 기능 표지, 파일 순서 | 겹치지 않는다 |
| `safe_order` | 선언한 안전 순서. 없으면 `None` | `Some`이면 비어 있지 않고 겹치지 않으며 모두 프로필의 역할이다 |
| `pause_limit`, `idle_limit` | 무장 중 쉼과 한가함의 한도. 프로필은 엔진의 한도를 줄이기만 한다(엔진이 견준다) | 시간의 양이고 0보다 크다 |
| `allow_unguarded` | 허용한 `unguarded` 동작, 파일 순서. 와일드카드는 없다 | 역할은 프로필의 역할이다 |
| `identify` | `[identify]`의 `check` 조건, 파일 순서. 비면 신원 확인을 선언하지 않은 것이다 | 조건의 범위는 그 조건 글 안의 위치다. 왼쪽은 `역할.읽기`(인자 포함)이고 그 역할은 프로필의 역할이다 |
| `limits` | 이름 붙은 한계, 파일 순서 | `min`과 `max`의 차원이 같고 `min <= max`다 |
| `images`, `vars` | `[image]`, `[var]`, 파일 순서 | 16절 |
| `inherited` | 조상이 적은 최상위 항목, 17절의 순서 | `extends`가 없는 프로필에서는 비어 있다 |
| `Role::switches` | 역할이 여닫는 레일. 한계를 묶지 않는다 | 프로필의 레일이다 |
| `Role::limits` | 한계 종류를 이름 붙은 한계에 묶는다(OD-10 (a)) | 한계는 프로필의 한계다. `feeds`가 묶는 종류(`voltage`, `current`)와 겹치지 않는다 |
| `Role::safe` | 역할의 안전 위치 낱말 | 이름이다. 타입에 있는지는 계획이 본다 |
| `Role::flash_regions` | 디버거 역할이 쓸 수 있는 구간, 양 끝 포함, 파일 순서 | `first <= last`. 겹쳐도 합치지 않는다 |
| `Role::target` | `[role.<r>.target]`의 범위 있는 표, 쓴 그대로 | 여기서 키를 보지 않는다 |

## 16. DUT 프로필의 키 전체 (S2-N7 뒤의 `decode_dut_layer`)

설계 14의 모든 키다. 4절의 1단계 규칙(필수 레일 키, `rail-order`, `rail-unknown`, 판이 붙은 `type`은 `name-invalid`, 값 읽기의 공통 규칙)은 그대로다. 표 안의 "결합"은 값을 그 값 밖의 표에 대는 확인이고, `extends`가 있으면 풀린 프로필에서 한다(17절). 범위의 규칙은 4절과 같다.

### 16.1 뿌리

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `schema`, `name`, `sim` | 4절 | 4절 | 4절 | 4절 |
| `extends` | 글 | 아니오 | `extends` | 이름이 아니면 `name-invalid` |
| `procedures` | 글 | 아니오 | `procedures` | 경로의 꼴은 여기서 보지 않는다 |
| `features` | 글의 배열 | 아니오 | `features` | 원소가 이름이 아니면 `name-invalid`. 같은 이름이 또 나오면 뒤의 원소에 `member-duplicate` |
| `safe_order` | 글의 배열 | 아니오 | `safe_order` | 빈 배열이면 그 값에 `safe-order-empty`. 원소는 이름(`name-invalid`), 겹침은 `member-duplicate`. 결합: 프로필의 역할이 아니면 `role-unknown` |
| `pause_limit`, `idle_limit` | 양의 글 | 아니오 | 같은 이름의 멤버 | 차원은 시간(`dimension-mismatch`). 0 이하면 `value-out-of-range` |
| `allow_unguarded` | 글의 배열 | 아니오 | `allow_unguarded` | 원소는 `<역할>.<동작>` 또는 `<역할>.<벤더>.<동작>`이고 조각마다 이름이다. 아니면 `name-invalid`. 결합: 역할이 프로필에 없으면 `role-unknown` |
| `rail`, `role` | 표 | 아니오 | 4절과 16.2절 | |
| `limit` | 표 | 아니오 | `limits`: 항목마다 한계 하나, 키 순서 | 16.3절 |
| `identify` | 표 | 아니오 | `identify` | 16.4절 |
| `image` | 표 | 아니오 | `images` | 16.5절 |
| `var` | 표 | 아니오 | `vars` | 16.6절 |
| 그 밖 | | | | `key-unknown` |

### 16.2 `[role.<이름>]`

4절의 `type`, `feeds`, `needs`에 더해:

| 키 | TOML 값 | 모델 | 확인 |
|---|---|---|---|
| `switches` | 글 | `switches` | 이름이 아니면 `name-invalid`. 결합: 프로필의 레일이 아니면 `rail-unknown` |
| `safe` | 글 | `safe`(값의 범위) | 이름이 아니면 `name-invalid`. 타입의 안전 위치인지는 계획이 본다(`safe-word-unknown`, 계약 25) |
| `flash_regions` | 글의 배열 | `flash_regions` | 원소는 `0x<16진수> .. 0x<16진수>`(사이는 빈칸 하나, `..`, 빈칸 하나. 16진수는 대소문자 아무것이나, 1~16자리). 꼴이 아니면 `address-range-invalid`, 처음이 끝보다 크면 `address-range-order`. 겹친 구간은 받고 합치지 않는다 |
| `limits` | 표 | `limits`: 항목마다 `RoleLimit`, 키 순서 | 키는 한계 종류(이름, `name-invalid`), 값은 한계 이름의 글(`value-type`, `name-invalid`). 결합: 프로필의 한계가 아니면 `limit-unknown`. 같은 역할에 `feeds`가 있고 키가 `voltage`나 `current`이면 그 항목의 값에 `limit-binding-conflict`(우선이 아니다, FB-8) |
| `target` | 표 | `target`: 범위 있는 표 그대로 | 표가 아니면 `value-type`. 키는 여기서 보지 않는다. 역할이 배선된 드라이버의 `target` 스키마에 대는 검사는 계획(`hbs_plan`, 계약 25 넓힘)의 것이다(31.8절). 시뮬레이션 세션은 읽지 않는다 |

### 16.3 `[limit.<이름>]`

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `max` | 양의 글 | 예 | `max` | 한계의 차원은 `max`의 차원이다 |
| `min` | 양의 글 | 아니오 | `min` | `max`와 차원이 다르면 `dimension-mismatch`(`min`의 값) |
| 그 밖 | | | | `key-unknown` |

- `<이름>`이 이름이 아니면 `name-invalid`(키의 범위). 항목이 표가 아니면 `value-type`.
- 둘을 다 읽었고 `min > max`이면 그 한계의 표에 `limit-order`다. `Quantity::compare`가 `Err`이면 순서가 보이지 않으므로 `limit-order`다(4절의 레일과 같다).

### 16.4 `[identify]`

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `check` | 글의 배열 | 예 | `identify`: 원소마다 조건 하나 | 원소마다 `hbs_script::parse_condition`. `Err`이면 `condition-invalid`. 왼쪽이 `Operand::Reading`(인자 포함)이 아니면 `operand-not-allowed`. 결합: 그 역할이 프로필에 없으면 `role-unknown`. 범위는 그 원소의 값이다 |
| 그 밖 | | | | `key-unknown` |

- 빈 `check`는 받는다: 신원 확인을 선언하지 않은 것과 같다. 그래서 `destructive` 동사는 1단계처럼 거부된다(계약 29d). 선언과 없음이 같은 답을 주므로 따로 된 종류가 없다.

### 16.5 `[image]` (OD-14)

- 항목마다 `<이름> = "<경로>"` 또는 `<이름> = { path = "<경로>", sha256 = "<다이제스트>", base = <정수>, format = "<형식>" }`. `<이름>`은 이름이다(`name-invalid`).
- 표의 꼴: `path`는 필수(`key-missing`)이고 글이다. `sha256`은 다이제스트의 꼴(`sha256:`과 소문자 16진수 64자, `hbs_schema.md` 8.2절)이 아니면 `digest-invalid`. `base`는 정수이고 0 이상 `u64` 안이 아니면 `value-out-of-range`. `format`(S3-CB, 31.5절)은 낱말 `elf`, `ihex`, `binary` 가운데 하나다: 글이 아니면 `value-type`, 다른 낱말이면 `word-unknown`. 없으면 형식을 선언하지 않은 것이고 채우지 않는다. 그 밖의 키는 `key-unknown`.
- 글도 표도 아니면 `value-type`. 경로의 꼴과 파일이 있는지는 여기서 보지 않는다. 이미지의 구간은 `hbs_files::image_segments`가 읽는다.

### 16.6 `[var]` (OD-68 (b))

| TOML 값 | `VarValue` |
|---|---|
| 글 | `Text`. 글의 철자에서 양을 읽지 않는다(`"5 V"`도 글이다) |
| 정수 | `Int` |
| 참거짓 | `Bool` |
| 표 `{ quantity = "<양>" }` | `Quantity`. `quantity`가 없으면 `key-missing`, 다른 키는 `key-unknown`, 양의 글은 4절 공통 규칙 |
| 그 밖(부동소수, 날짜, 배열) | `value-type` |

### 16.7 `decode_dut_profile`이 S2-N7 뒤에 하는 일

`decode_dut_profile(tree, units, expected_name)`은 `extends`가 없는 파일 하나를 층 하나로 복호하고 그 층 하나로 푼 것과 같다(`resolve_profile(&[layer])`). 파일에 `extends`가 있으면 그 키에 `extends-needs-chain`이고 값을 내지 않는다: 사슬은 `hbs_files::read_profile_chain`으로 읽고 `decode_dut_layer`와 `resolve_profile`로 푼다.

- 지적이 있는 파일에서도 한 파일의 지적은 모두 낸다(6절): 층의 지적, 그리고 `extends`가 없으면 풀린 프로필의 결합 확인과 모델 없음 경고다. 결합 확인은 읽은 값만 보고, 지적을 받은 값에 기대는 확인은 하지 않는다(1단계의 `rail-unknown` 규칙이 그대로다: 표가 아닌 `rail` 아래의 `feeds`는 보지 않는다. `limit`, `role` 표도 같다).
- `extends`가 있으면 층의 지적과 `extends-needs-chain`만 낸다. 결합 확인과 모델 없음은 사슬이 있어야 답이 있으므로 하지 않는다.
- 넘김으로 고친 1단계 시험(S2-C 결정 23절): `profile_findings`의 계약 23 키 세 시험은 이 절의 답을 견준다(뿌리 키에 글을 쓰면 `value-type`, `extends`는 `extends-needs-chain`. 역할의 `switches`는 `rail-unknown`, `safe`는 복호, `flash_regions`와 `target`은 `value-type`. 머리 표 `[role.main.target]`은 읽고 `[identify]`의 `"x"`는 `operand-not-allowed`). `skeleton`의 1단계 답 시험은 `the_profile_decoder_needs_the_chain_for_a_file_with_extends`다.

## 17. `extends`와 사슬 풀기 (`resolve_profile`, OD-15 (a))

`extends = "<프로필 이름>"`은 같은 폴더의 `<이름>.dut.toml`을 가리킨다(설계 14의 파일 이름 규칙). 사슬을 읽고, 길이를 제한하고, 순환과 없는 파일을 알리는 것은 `hbs_files::read_profile_chain`이다. `resolve_profile(leaf_first)`는 복호한 층들을 받는다. 잎(사용자가 준 파일)이 먼저이고, 그다음은 앞의 것이 물려받는 프로필이다.

- 뿌리의 스칼라 키(`sim`, `procedures`, `pause_limit`, `idle_limit`)는 그 키를 쓴 가장 가까운 층의 값이다. 뿌리의 배열(`features`, `safe_order`, `allow_unguarded`)은 통째로 바뀌고 이어 붙이지 않는다.
- `procedures`(판단 D-22, 꾸러미 FX-GEN): 풀린 프로필의 `procedures`는 가장 가까운 층의 값이지만, 사슬의 절차는 그룹 이름 단위로 합친다. `procedures`를 쓴 층마다 그 파일이 절차를 주고, 가까운 층의 같은 이름 그룹이 이기며 먼 층의 다른 그룹은 남는다. 각 층의 값은 `DutLayer::procedures()`이고(적재기는 `hbs_files::ProfileLayerFindings::procedures`로 받는다), 합치는 것은 계획이다(`hbs_plan.md` 4.10의 20). 절차 파일은 테스트 파일처럼 `import`를 쓴다.
- `features`(판단 D-27, 꾸러미 FX-GEN): 통째로 바뀌는 것은 그대로다. 층이 쓴 `features`가 그 층이 바꾸는 층(그 키를 쓴 다음 먼 층)의 기능을 빠뜨리면, 빠진 기능과 그것을 쓴 층의 이름을 든 힌트 `features-dropped`(심각도 hint, 층 binding) 하나가 선다. 자리는 잎이 그 `features`를 썼으면 그 값, 조상이 썼으면 잎의 `extends` 값이다. 프로필은 그대로 풀린다.
- `rail`, `limit`, `role`에서 바꾸는 단위는 이름 붙은 항목이다. `[rail.vbat]`를 쓴 층은 물려받은 레일 `vbat` 전체를 바꾸고(네 키가 다시 필수다) 다른 레일은 물려받는다. `[role.<r>]`를 쓴 층은 그 역할을 `limits`, `target`과 함께 바꾼다.
- `image`, `identify`는 쓰면 통째로 바뀐다("적은 표는 통째로 바뀐다(합치지 않는다)", 설계 14).
- `var`(판단 D-27, 꾸러미 FX-GEN2): 키 단위로 합친다. `[var]`의 키 하나가 바꾸는 단위다(`rail`, `limit`, `role`의 이름 붙은 항목과 같다): 가까운 층의 같은 키가 이기고 제자리에 남으며, 먼 층의 다른 키는 남고, 가까운 층의 새 키는 그 층의 차례로 뒤에 온다. 그래서 `ecu_b`(`[var]`에 `boot_banner`만)는 `ecu_a`의 `alive_id`를 물려받는다(`fixtures::dut_ecu_b`). 그 앞에는 `[var]`을 쓴 층이 물려받은 `[var]` 전체를 바꿨다. 이 규칙이 바꾼 기대: 설계 6.9 오류 말뭉치의 `cycle.hbt`에 `dut-value-missing`이 없다(`fixtures/s2/errors/cycle.diag`, `boot.messages`, `fixtures/s7/diagnostics/boot.en.messages`에서 그 줄을 뺐다). 설계 6.9의 `ecu_b` 예시와 14장 207행은 문서 2차(FX-DOC2)가 고쳤다.
- `name`과 `extends`는 잎의 것이다.
- `inherited`: 잎이 쓰지 않아 조상에서 온 뿌리 키(`features`, `sim`, `procedures`, `safe_order`, `pause_limit`, `idle_limit`, `allow_unguarded`, `identify`, `image`)와 이름 붙은 항목(`rail.<r>`, `limit.<n>`, `role.<r>`, 그리고 FX-GEN2부터 `var.<키>`)마다 하나, 그것을 쓴 조상의 이름과 함께다. 차례는 가까운 조상부터, 한 조상 안에서는 그 파일에 쓴 차례다. 빈 배열을 쓴 키(`allow_unguarded = []`)도 쓴 것이다.
- 풀린 프로필의 값의 범위는 그 값을 쓴 층의 파일 안이다. `inherited`가 그 항목의 조상을 말한다. `source_of(path)`는 `inherited`에서 그 경로의 조상을 답하고, 잎이 쓴 항목과 없는 항목에는 `None`이다(진짜 본문).
- 결합 확인(`rail-unknown`, `role-unknown`, `limit-unknown`, `limit-binding-conflict`, 레일과 한계의 순서)은 풀린 프로필에서 한다. 키가 잎에 있는 지적은 그 키나 값의 범위다. 조상의 키만으로 생기는 지적은 잎의 `extends` 값의 범위에 종류 `extends-invalid`다. 조상은 그것을 잎으로 복호할 때 자기 지적을 보인다.
- 층의 지적(층 하나만 보고 아는 것)은 `decode_dut_layer`가 그 층의 파일에서 낸다. `resolve_profile`의 진단은 모두 잎의 파일 범위다.
- 빈 사슬(`&[]`)은 값이 없고 진단 하나다: 종류 `chain-empty`, 심각도 error, 층 structure, 범위 `0..0`(지적을 둘 파일이 없다). 호출자는 언제나 `read_profile_chain`이 준 사슬(비지 않는다)을 넘기므로, 이 진단은 사슬을 거치지 않은 호출자의 잘못을 보인다(29절의 18).
- 예: `ecu_b`는 `[rail.vbat]`, `[image]`, `[var]`를 쓰고 나머지를 `ecu_a`에서 물려받는다(`dut_ecu_b()`, 27절).

## 18. `$dut` 값 (`value_at`, `values`)

`value_at(path)`는 테스트가 `$dut.<경로>`(설계 6.3)로 읽는 값이다. 경로는 점으로 나눈 조각이다. 진짜 본문이다.

| 경로 | 답 |
|---|---|
| `rail.<r>.nominal`, `.min`, `.max`, `.max_current` | 그 레일의 양. 레일이 없으면 `Missing` |
| `limit.<n>.min`, `limit.<n>.max` | 그 한계의 양. 한계가 없거나 `min`이 없으면 `Missing` |
| `var.<v>` | 그 변수의 값(`VarValue`의 갈래가 같은 이름의 `DutValue`가 된다). 없으면 `Missing` |
| `image.<i>` | `Image(<i>)`. 없으면 `Missing`. 파일을 읽을 수 있는지는 말하지 않는다 |
| `role.<r>.rail.nominal`, `.min`, `.max`, `.max_current` | 역할 `<r>`이 대는 레일(`[role.<r>]`의 `feeds`)의 그 필드. 그 레일의 `rail.<레일>.<필드>`와 같은 양이다. 역할에 `feeds`가 없거나 `feeds`가 든 레일이 프로필에 없으면 `Missing`. 프로필에 없는 역할은 아래 「그 밖」의 `NotAValue`다(FX-MEAS 전의 모든 `role` 경로와 같은 규칙) |
| 그 밖 | `NotAValue`. 위 꼴의 앞부분만이거나 더 긴 경로, 다른 필드 이름, 대소문자가 다른 첫 조각 모두다. 역할의 타입이나 배선은 `$dut`로 읽지 않는다 |

`values()`는 `value_at`이 값으로 답하는 모든 경로와 그 값이다(완성용): 레일마다 네 필드, 한계마다 `min`(있을 때)과 `max`, 변수마다, 이미지마다, 그리고 대는 레일이 있는 역할마다 그 레일의 네 필드(`role.<r>.rail.<필드>`), 이 차례이고 각각 프로필의 차례다. `Missing`과 `NotAValue`는 들지 않는다.

### 18.1 역할이 대는 레일 (FX-MEAS, 판정 99의 GEN-V-09)

- **고친 틈.** 레일 이름은 보드마다 다르다(`vbat`, `v5`). `$dut.rail.<이름>`만 있어서 여러 보드에 쓰는 공통 테스트는 레일 값을 프로필 변수로 겹쳐 적어야 했다(`var.rail_floor`). 레일과 변수가 따로라 한쪽만 고치면 어긋났다.
- **경로.** `$dut.role.<역할>.rail.<필드>`는 역할이 `feeds`로 대는 레일을 따라 읽는다. 새 문법(함수, 식)이 아니라 `value_at`과 `values`의 경로 하나다(설계 6.3절의 `$dut.<경로>`). 필드는 레일의 넷이다. `extends` 사슬의 프로필은 풀린 프로필의 역할과 레일로 읽는다: 잎이 `[rail.vbat]`만 바꿨으면 물려받은 `main`은 잎의 `vbat`를 읽는다.
- **계획.** `hbs_plan`은 다른 `$dut.` 값처럼 `value_at`으로 읽는다: `Missing`과 `NotAValue`는 모두 `dut-value-missing`이다(`hbs_plan.md` 4.10의 4). 완성은 `values()`의 차례로 `$dut.role.<역할>.rail.<필드>`도 낸다.
- **시험.** `tests/dut_values`의 `a_role_reads_the_four_fields_of_the_rail_it_feeds`, `a_role_without_feeds_is_missing_and_other_role_paths_are_no_value`, 바꾼 `values_lists_every_readable_path_in_order`. 계획과 실행은 `hbs_plan`의 `tests/scenarios/binding/fx_meas`, `hbs_cli`의 `tests/fx_meas`(회귀 fixture의 다섯 보드).

## 19. 벤치 파일 (S2-N7 뒤의 `decode_bench`)

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `schema` | 정수 | 예 | 남지 않는다 | 4절과 같다 |
| `name` | 글 | 예 | `name` | 이름이 아니면 `name-invalid`. `expected_name`(파일 이름에서 `.bench.toml`을 뺀 것)과 다르면 `name-mismatch` |
| `device` | 표 | 아니오 | `devices`: 항목마다 장비 하나, 키 순서 | 아래 |
| `wiring` | 표 | 아니오 | `wiring`: 항목마다 배선 하나, 키 순서 | 아래 |
| `dut` | 표 | 아니오 | `dut_wiring`: 항목마다 프로필 하나, 키 순서 | `[dut.<프로필>]`은 `wiring` 표 하나만 받는다(그 밖은 `key-unknown`). `<프로필>`은 이름이다 |
| 그 밖 | | | | `key-unknown` |

`[device.<이름>]`:

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `driver` | 글 | 예 | `driver`(값의 범위) | 점으로 한정한 이름(2절)이 아니면 `name-invalid`. 맨 이름(`console`)도 그렇다. 레지스트리에 있는지는 보지 않는다 |
| `address` | 글 | 예 | `address`(값의 범위) | `<전송>:<나머지>`. 첫 `:` 앞이 전송이고 이름이어야 하며 나머지는 비지 않는다. 아니면 `address-invalid`. 나머지의 꼴은 복호기가 읽지 않는다: 전송별 꼴과 정규형은 `TransportAddress::read`가 따로 본다(31.2절) |
| `unit` | 정수 | 아니오 | `unit` | 0 이상 `u32` 안이 아니면 `value-out-of-range` |
| `expect` | 글의 표 | 아니오 | `expect`: 키 순서 | 키는 이름, 값은 글(`value-type`) |
| `settings` | 표 | 아니오 | `settings`: 범위 있는 표 그대로 | 키는 여기서 보지 않는다. 드라이버의 `settings` 스키마에 대는 검사는 계획(`hbs_plan`, 계약 25 넓힘)의 것이다(31.8절) |
| 그 밖 | | | | `key-unknown` |

배선 `<역할> = "<대상>"`(`[wiring]`, `[dut.<p>.wiring]`): `<역할>`은 이름이고, `<대상>`은 `<장비>` 뒤에 점으로 나눈 조각이 0~2개다. 조각은 비지 않고 쓴 그대로다(`ch1`, `2`). 장비는 이름이다. 꼴이 아니면 `wire-invalid`. 장비가 벤치에 있는지, 같은 역할이 두 번 배선되었는지는 `resolve_wiring`이 문제로 알린다(복호기는 보지 않는다).

## 20. 배선 (`wires_for`, `resolve_wiring`, OD-16)

`wires_for(bench, dut)`는 `[wiring]`의 배선, 그다음 `[dut.<dut>.wiring]`의 배선이고 각각 파일 순서다. 같은 프로필의 표가 둘이면(손으로 만든 값) 둘 다 차례대로 든다. 무엇도 덮어쓰지 않고 버리지 않는다: 두 곳에 쓴 역할은 목록에 두 번 든다. 진짜 본문이다.

`resolve_wiring(bench, profile, types, opened)`는 프로필의 모든 역할마다 풀린 역할 하나나 문제를 답한다. 고르지 않는다. `roles`는 프로필의 역할 차례다. `types`는 호출자가 레지스트리로 푼 역할의 타입 id다.

| 경우 | 답 |
|---|---|
| 역할에 배선이 없다 | `Unwired`(O5: 벤치 실행은 모든 역할이 배선되었거나 시작하지 않는다) |
| 역할이 `[wiring]`과 `[dut.<p>.wiring]`에, 또는 한 표에 두 번 배선되었다 | `Duplicate`(덮어쓰기가 없다) |
| 장비가 벤치에 없다 / `opened`에 없다 | `DeviceUnknown` / `NotOpened` |
| 조각이 없다 | 역할의 타입 id인 끝점이 하나면 그것. 없으면 `TypeNotOffered`, 여럿이면 `Ambiguous`. 그 끝점에 채널이 있으면 `ChannelMissing`("첫 채널"은 없다, 설계 1 원칙 2) |
| 조각이 하나다 | 장비의 끝점 id이거나, 역할의 타입인 끝점 하나의 채널이다. 둘 다 되면 `Ambiguous`(FB-8). 둘 다 아니면 `EndpointUnknown` |
| 조각이 둘이다 | 끝점, 그다음 채널. `EndpointUnknown`, `ChannelUnknown` |
| 끝점의 타입 id가 역할의 것과 다르다 | `TypeMismatch`(이름이나 major) |
| 역할의 `needs`의 그룹이 끝점의 그룹에 없다 | 그룹마다 `GroupMissing`(설계 3: 줄인 실행이 없다) |
| 두 역할이 같은 장비, 끝점, 채널로 풀린다 | 뒤의 역할에 `ChannelShared` |
| 역할에 `target`이 있고 드라이버의 `target` 스키마가 거부한다 | 배선의 문제가 아니다. 계획(`hbs_plan`, 계약 25 넓힘)의 키별 상태 투영이 이유와 쓴 값을 지닌다(31.8절, 꾸러미 S3-C 판정 6절의 4) |

문제의 `target`은 대상의 글(`psu1.ch1`)이다. `Duplicate`의 `targets`는 두 대상의 글을 `wires_for`의 차례로 든다.

## 21. 정격의 교집합 (`intersect`, OD-16, 부록 B OD-D-10 (a))

정격은 연 끝점이 한계 종류 하나에 대해 알리는 값이다(`hbs_schema::Rating`, 끝점마다 종류마다 하나). `intersect(binding, nominal, rating)`:

- `binding.kind`와 `rating.kind`가 다르면 `Err(KindMismatch)`.
- 실제 최대는 `binding.max`와 `rating.max` 가운데 작은 것이고 `max_from`이 어느 쪽인지 말한다. 같으면 `Limit`다. 실제 최소는 둘 다 있을 때 큰 것이다. 하나만 있으면 그것이다. `origin`과 `min_origin`은 묶음의 것이다(최소를 정격이 정해도 `min_origin`은 묶음의 것이다).
- 최소를 정한 쪽은 `min_from`이다(S3-CB, 31.4절): 최소가 없으면 없고, 두 최소가 같으면 `Rating`이다. `rating_min`은 어느 쪽이 이겼든 정격 자신의 최소다. 정격 하한 아래 값의 거부는 쓰는 쪽(가드, 계획)이 이 둘로 한다.
- `nominal`(레일의 `nominal`, `feeds`가 있는 역할의 `voltage`)이 주어지고 `rating.max`가 그보다 작으면 `Short`다: "레일의 정격 값에 닿지 못하는 장비는 사전 점검 오류다"(설계 3). `nominal`이 없으면 닿는지 보지 않는다.
- 비교 오류(`Quantity::compare`의 `Err`)는 `Err(Compare)`로 돌려준다. 삼키지 않는다.
- 가드는 인자를 실제 한계와 견준다(엔진의 몫, 계약 29d). 정격 때문의 거부는 경계의 출처로 `rating`을 든다.

## 22. 안전 지문 (`safety_fingerprint_text`, OD-16, 부록 B OD-D-11 (a))

무장한 세션이 묶이는 글이다(설계 7 "무장"). 그 글의 `hbs_files::digest`가 지문이다(RS-8: 순수 크레이트는 다이제스트를 계산하지 않는다).

- 첫 줄은 `hbs-safety 1`이다. 그다음 항목마다 한 줄이고 줄마다 LF로 끝난다. 항목 줄은 바이트 순서로 정렬한다.
- 낱말 사이는 빈칸 하나다. 양은 수와 기호를 붙여 쓴다(`16V`, `250mA`. 수는 쓴 철자의 `Decimal`). 목록은 `,`로 잇고 비면 `-`다. 없는 값은 `-`다. 주소는 `0x`와 대문자 16진수 16자리다.
- 지문에 드는 항목(설계 7):

  | 줄 | 언제 |
  |---|---|
  | `rail <r> nominal=<양> min=<양> max=<양> max_current=<양>` | 역할이 `feeds`나 `switches`로 쓰는 레일마다 |
  | `limit <n> min=<양 또는 -> max=<양>` | 역할이 `limits`로 묶는 한계마다 |
  | `role <r> type=<타입> needs=<목록> feeds=<레일> switches=<레일> safe=<낱말> limits=<종류:한계 목록> flash_regions=<처음..끝 목록>` | 역할마다 |
  | `safe_order <목록>` | 한 줄. 선언하지 않았으면 `safe_order -` |
  | `allow_unguarded <목록>` | 한 줄. 원소는 `<역할>.<동작>` 또는 `<역할>.<벤더>.<동작>` |
  | `pause_limit <양>`, `idle_limit <양>` | 한 줄씩 |
  | `wire <역할> <장비> <끝점> <채널 또는 ->` | 풀린 역할마다 |
  | `identity <장비> state="<상태>" reported="<보고>"` | 신원 메모마다. 보고가 없으면 `reported=-`. 글은 큰따옴표 안에 쓰고 `"`와 `\`는 앞에 `\`를 붙인다. 제어 문자가 있으면 `Err(ControlCharacter { item: <장비 이름> })` |
- 지문에 들지 않는 것: `var`, `image`, `features`, `sim`, `procedures`, `identify`, 역할의 `target`, 장비의 `settings`, 프로필의 `name`과 `extends`. 그래서 변수를 바꾸면 글이 그대로이고, 위 표의 항목 하나를 바꾸면 글이 바뀐다(S2-N7의 표 시험).
- 같은 입력은 같은 글이다. 줄의 순서는 정렬이 정하므로 입력의 차례에 기대지 않는다. 목록 안의 차례는 쓴 차례이고 글에 든다(`safe_order`의 차례는 안전과 상관있다).

## 23. 프로젝트 파일과 버전 (OD-12 (a), OD-13 (a))

`hbstudio.toml`(S2-N7 뒤의 `decode_project`):

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `schema` | 정수 | 예 | 남지 않는다 | 4절과 같다 |
| `pack` | 표 | 아니오 | `packs`: 키 순서 | `<팩 id> = "<버전 범위>"`. 키가 타입 이름 꼴(2절)이 아니면 `name-invalid`. 맨 이름(`demo = "=0.1.0"`)과 점으로 한정한 이름(따옴표로 쓴다: `"acme.relay8"`)을 다 받는다. 값이 글이 아니면 `value-type`, 범위로 읽히지 않으면 `version-invalid` |
| `type` | 표 | 아니오 | `types`: 키 순서 | `<타입 이름> = <major>`. 키가 타입 이름 꼴(2절: `supply = 1`, `"demo.fan" = 1`)이 아니면 `name-invalid`. 값이 정수가 아니면 `value-type`, 0 이상 `u32` 안이 아니면 `value-out-of-range` |
| 그 밖 | | | | `key-unknown` |

이 파일은 고정만 하고 무엇도 허용하지 않는다. 같은 이름이 두 번 나올 수 없다(TOML이 거부한다).

버전 읽기(진짜 본문):

- `Version::parse`: `x.y.z`. 세 수는 부호와 앞의 0이 없는 십진수(0 자체는 수다)이고 `u64` 안이며 점 하나로 잇는다. 앞뒤에 아무것도 없다. 사전 배포와 빌드 꼬리표(`-alpha`, `+build`), `v`, 빈칸, 부분이 더 적거나 많은 것은 `None`이다. 차례는 세 수의 차례다.
- `VersionReq::parse`: `=x.y.z`(`Exact`)와 `^x`, `^x.y`, `^x.y.z`(`Caret`, 수는 위와 같다). 맨 버전(`1.2.3`)은 `None`이다: "정확히"와 "호환"의 뜻 가운데 하나를 고르는 일이기 때문이다(설계 1 원칙 7). `~`, `*`, `>=`, 빈칸, 범위 둘도 `None`이다.
- `VersionReq::matches`: `Exact`는 같음이다. `Caret`는 `major.minor.patch`(쓰지 않은 부분은 0) 이상이고, 쓴 부분 가운데 0이 아닌 가장 왼쪽 부분까지 같은 것이다. `^1.2`는 `1.2.0` 이상 `2.0.0` 미만, `^0.2`는 `0.2.x`, `^0.0.3`은 `0.0.3`만, `^0.0`은 `0.0.x`, `^0`은 `0.x.y`다. 다음 major가 없는 `^<u64 최대>`는 그 major의 모든 버전(하한 이상)이다.

## 24. 팩 매니페스트 (S2-N7 뒤의 `decode_manifest`, OD-17)

뿌리: `id`, `version`, `host_api`, `license`, `files`는 필수다(설계 4). 표 배열 `driver`, `type`, `command`. 매니페스트에는 `schema`가 없다(설계 14). 형식의 판은 `host_api` 범위다.

| 키 | 확인 |
|---|---|
| `id` | 타입 이름 꼴(2절: `std`, `demo`, `acme.relay8`)이 아니면 `name-invalid`. `expected_id`(팩 폴더의 이름)와 다르면 `name-mismatch` |
| `version` | `Version::parse`로 읽히지 않으면 원문과 함께 `version-invalid`(FB-2) |
| `host_api` | `VersionReq::parse`로 읽히지 않으면 `version-invalid` |
| `license` | 글. SPDX의 꼴은 보지 않는다 |
| `files` | 경로 글의 배열. 원소마다 경로 규칙(아래). `pack.toml` 자신이 없으면 `files`의 값에 `file-not-listed` |
| `[[driver]]` | `id`(점으로 한정한 이름(2절)이 아니면 `name-invalid`. 벤치의 `driver`가 이 id를 부른다(19절). 그리고 id 규칙), `implements`(타입 id 글의 배열 `relay@1`, 아니면 `name-invalid`), `groups`, `transports`, `open_effects`(이름의 배열), `identify`(글), `settings`, `target`(`<이름> = { type = "<타입 낱말>", range = "<범위>", default = "<값>" }`의 표: `ParamSchema`, `type`은 필수), 그리고 `descriptor`(경로)나 `run`(아래) 가운데 정확히 하나: 둘 다 없으면 `key-missing`, 둘 다 있으면 뒤의 키에 `key-conflict` |
| `[[type]]` | `file`(경로, 필수) |
| `[[command]]` | 그룹 꼴: `id`(`<팩>.<그룹>@<major>`)와 `file`(경로). 코드 꼴: `id`, `run`, `params`(`ParamSchema`의 표), `outputs`(`<이름> = { unit, origin, class }`: `origin`은 `hbs_schema::Origin`의 철자, 아니면 `word-unknown`), `roles`(`<역할> = "<타입 이름>"`), `effects`(`EffectClass`의 철자의 배열, 아니면 `word-unknown`), `sim`(`"host_only"`만, 아니면 `word-unknown`). `file`과 `run`이 함께 있으면 `key-conflict` |
| `[[unit]]` | 키에 `unit-in-manifest`. 2단계에는 팩 단위를 그 단위를 쓰는 타입 파일에 선언한다(계획 2절의 22, OD-41 (a)). 매니페스트의 단위는 아직 열린 결정이다 |
| 그 밖 | `key-unknown` |

- `run`: `{ program = "<경로>" }` 또는 `{ interpreter = "<이름>", args = ["..", ..] }`. 다른 꼴은 `value-type`이나 `key-unknown`. 설계 4의 `bin\\adapter.exe`처럼 `\`가 든 경로는 `path-form`이다(구분자는 `/`, OD-17).
- 경로 규칙: 매니페스트의 모든 경로는 팩 폴더에서의 상대 경로이고 `/`로 나눈다. `..` 조각, 드라이브, `:`, 앞의 `/`, `\`, 빈 조각이 있으면 `path-form`이다. 그리고 `files`에 나열되어야 한다(`file-not-listed`, 설계 4: "나열되지 않은 파일은 호스트가 읽지 않는다").
- id 규칙(OD-17, 부록 B OD-D-13 (a)): 팩이 선언하는 모든 id(드라이버, 명령, 그룹 명령)는 팩 id의 첫 점 조각으로 시작한다. 아니면 `id-namespace`. 팩 `std`만 예외이고 맨 이름을 선언한다. GEN-R-15(꾸러미 FX-GEN): 예외는 id가 정확히 `std`인 팩이다. `std.extra`는 이름공간 `std`의 팩이라 `std.`로 시작하는 id만 선언한다. 타입 id는 타입 파일에 있어서 `Registry::build`가 같은 규칙으로 본다(`hbs_catalog.md` 23.4절의 6). 드라이버의 `id`는 `std`에서도 점으로 한정한 이름이다(위 `[[driver]]`).
- 코드 명령은 복호하고 나열한다. 계약 39 전에는 아무것도 그것을 돌리지 않는다.
- 이 크레이트는 매니페스트가 가리키는 파일을 읽지 않는다. 타입 파일을 복호하는 것은 `Registry::build`(계약 26), 팩 다이제스트는 `hbs_files::pack_digest`다.

## 25. 진단 (계약 23의 종류)

6절의 원칙(층의 구분, 값 하나에 지적 하나, 지적을 받은 값에 기대는 확인은 하지 않음, 범위의 시작 순서, 오류가 하나라도 있으면 값이 없음)이 그대로다. 6절의 종류는 계약 23의 복호기에서도 같은 뜻이다.

| 종류 | 심각도 | 층 | 범위 | 내는 곳 |
|---|---|---|---|---|
| `member-duplicate` | error | structure | 겹친 원소 | 16.1절 |
| `role-unknown` | error | binding | 역할 이름을 쓴 값 | 16.1절, 16.4절 |
| `safe-order-empty` | error | structure | `safe_order`의 값 | 16.1절 |
| `limit-unknown` | error | binding | `limits` 항목의 값 | 16.2절 |
| `limit-binding-conflict` | error | binding | `limits` 항목의 값 | 16.2절 |
| `limit-order` | error | structure | 그 한계의 표 | 16.3절 |
| `extends-invalid` | error | binding | 잎의 `extends` 값 | 17절 |
| `extends-needs-chain` | error | binding | `extends` 키 | 16.7절 |
| `chain-empty` | error | structure | `0..0`(파일이 없다) | 17절 |
| `value-out-of-range` | error | structure | 그 값 | 16.1, 16.5, 19, 23절 |
| `digest-invalid` | error | syntax | 그 값 | 16.5절 |
| `address-range-invalid` | error | syntax | 그 원소 | 16.2절 |
| `address-range-order` | error | structure | 그 원소 | 16.2절 |
| `address-invalid` | error | syntax | `address`의 값 | 19절 |
| `wire-invalid` | error | syntax | 배선의 값 | 19절 |
| `path-form` | error | syntax | 그 경로의 값 | 24절 |
| `file-not-listed` | error | binding | 그 경로의 값, 또는 `files`의 값(`pack.toml`이 없을 때) | 24절 |
| `id-namespace` | error | binding | 그 id의 값 | 24절 |
| `features-dropped` | hint | binding | 잎의 `features` 값, 조상이 썼으면 잎의 `extends` 값 | 17절(판단 D-27) |
| `version-invalid` | error | syntax | 그 값 | 23, 24절 |
| `key-conflict` | error | structure | 뒤에 쓴 키 | 24절. 모델의 `emit`(5.1절)과 `on`(5.5절: 둘째 동작 키, `on`과 `draw` 가운데 뒤의 키) |
| `unit-in-manifest` | error | structure | `unit` 키 | 24절 |
| `word-unknown` | error | structure | 그 값(배열이면 그 원소) | 24절, 16.5절(`format`, S3-CB) |

- 종류 이름은 이 계약이 정한다(OD-27의 규칙). 계약 22의 오류 말뭉치에 이 이름들을 넘긴다(부록 B F-1).
- 배선의 문제는 진단이 아니라 `WiringProblem`의 값이다(20절). 문서의 범위가 아니라 대상의 글을 가진다.

## 26. 보장과 가정하면 안 되는 것 (계약 23)

### 26.1 보장

1. 7절의 보장이 모든 복호기에 그대로다: panic이 없고, 오류 지적이 있는 파일은 값이 없고, 모든 지적에 그 파일의 범위가 있고, 값을 지어내지 않고, 같은 입력은 같은 결과다. 값이 없는 답에는 언제나 오류 지적이 있다. 파일이 없는 지적(빈 사슬의 `chain-empty`)만 범위가 `0..0`이다.
2. `resolve_profile`은 쓴 표를 물려받은 표와 합치지 않는다. `resolve_wiring`과 `limit`은 두 후보 가운데 고르지 않는다(복호한 값에서).
3. `value_at`은 18절의 표 밖의 경로에 값을 주지 않는다. `values`는 `value_at`과 어긋나지 않는다.
4. `wires_for`는 덮어쓰지 않고 버리지 않는다.
5. 버전 읽기는 표에 없는 꼴을 받지 않는다. 맨 버전을 범위로 읽지 않는다.
6. 빠진 선택 키는 "선언 없음"(`None`, 빈 목록)이고 0, 빈 글, 기본 단위로 채우지 않는다. `safe_order`의 선언과 없음은 서로 다른 값이다.
7. 이 크레이트는 파일을 읽지 않고, 환경 변수나 설정을 읽지 않고, 다이제스트를 계산하지 않는다.

### 26.2 호출자가 가정하면 안 되는 것

- 역할의 타입, 그룹, 안전 낱말이 레지스트리에 있다(계획이 본다). 배선이 장비를 열기 전에 풀린다: 끝점, 채널, 정격은 `DeviceDecl`로만 안다.
- 복호한 `Address::rest`가 꼴을 검사받았다: 복호기는 보지 않는다. 전송별 꼴은 `TransportAddress::read`가 따로 본다(31.2절). `target`과 `settings`가 복호기나 `resolve_wiring`에서 드라이버의 스키마로 검사받았다: 그 검사는 계획의 것이다(31.8절).
- 복호한 매니페스트가 그 팩이 허용되었거나 그 파일이 있다는 뜻이다. `Project`의 고정이 설치된 것으로 채워진다.
- 지문이 22절의 목록 밖의 것을 덮는다.
- `DutValue::Image`가 읽을 수 있는 파일을 준다. `identify`가 비지 않았다.
- 풀린 프로필의 모든 범위가 잎의 파일 안이다(17절: 그 값을 쓴 층의 파일이다).
- 손으로 만든 값이 15.2절의 불변식을 지킨다.

## 27. fixture와 시험 (계약 23)

### 27.1 데이터 (주인: 계약 23)

`fixtures/s2/example/`의 파일 여덟. TOML 파일은 LF, BOM 없음, 끝 줄바꿈 하나이고, 설계 14의 코드 블록과 바이트로 같다. 계약 행(S2-C2 행 d1)은 설계의 블록을 바이트로 옮긴 뒤 아래 줄만 더했고, 단계 끝 문서 손질(꾸러미 S2-D3)이 설계 14를 이 파일들에 맞췄다(꾸러미 S2-C 결정 7절, 9절 행 b의 5, 23절의 d1 1). 주석과 맞춘 빈칸은 설계의 글 그대로다. 주소와 식별자는 `192.0.2.x`, `localhost`, `EXAMPLE000n`, `FFFF:000n`뿐이다.

| 파일 | 바이트 | 줄 | 계약 행이 설계의 블록에 더한 것 |
|---|---|---|---|
| `hbstudio.toml` | 106 | 11 | 설계에 없던 파일이다. `schema = 1`, `[pack]`의 `"acme.relay8" = "=0.1.0"`, `[type]`의 `supply`, `relay`, `debugger`, `console`, `can` = 1 |
| `duts/ecu_a.dut.toml` | 1205 | 51 | `[var]` 끝에 `alive_id = 0x123`(정수). 그때 `fixtures/s2/errors/cycle.hbt`의 `dut-value-missing`의 전제였다(`hbs_script.md` 27.4, S2-C 결정 9절 행 b의 5). 판단 D-27 뒤로 `ecu_b`가 이것을 물려받아 그 진단은 없다(17절) |
| `duts/ecu_b.dut.toml` | 190 | 15 | 끝에 빈 줄과 `[var]`, `boot_banner = "BOOT OK"`. `ecu_b`의 파일은 `alive_id` 없는 자기 `[var]`를 쓰고, 풀린 프로필은 `ecu_a`의 `alive_id`를 물려받는다(D-27, 17절) |
| `benches/desk3.bench.toml` | 924 | 38 | `[device.con1]` 뒤에 빈 줄과 `[device.can1]`(`driver  = "std.can"`, `address = "serial:usb=FFFF:0003:EXAMPLE0003"`), `[wiring]`에 `bus = "can1"`. 이유는 29절의 10 |
| `.hbstudio/packs/acme.relay8/pack.toml` | 261 | 13 | 없다(첫 줄 `# pack.toml`까지 설계의 블록 그대로) |
| `.hbstudio/packs/acme.relay8/relay8.driver.toml` | 958 | 23 | 없다. 내용은 계약 35의 것이고 여기서는 다이제스트가 있는 바이트다 |
| `build/ecu_a/app.elf`, `build/ecu_b/app.elf` | 100씩 | | 설계에 없다. 바이트는 `hbs_files.md` 15절 |

다이제스트 `fixtures/s2/digests/example.txt`: 첫 줄 `hbs-digests 1`, 그다음 위 표의 차례로 여덟 줄 `sha256:<16진수>  <저장소에서의 경로>`. 값은 Git Bash의 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 계산했고 같았다.

| 파일 | sha256 |
|---|---|
| `hbstudio.toml` | `33eccb56c19b8b38153cf42530e8498a3d77efcdb553466466643882f1c1c00e` |
| `ecu_a.dut.toml` | `6d71555454721557bcd40601b4adf44b82ef7bed63d492089eee3d6458e028e7` |
| `ecu_b.dut.toml` | `7ad8d7de75131bb8d98bf8399f973b12750dda93dfacb159f064e861e6550c9c` |
| `desk3.bench.toml` | `a8caccd68a71bf4be8bda9850fef952c410f176f138ae234163607452b792ab6` |
| `pack.toml` | `e851b10fd881c0a3edde23ef993e36b16077de1cf6f2fd350dd2172d036ee31d` |
| `relay8.driver.toml` | `80751903da63037dcf71674330f16525619341103d269bd51a7938f81d6ff09f` |
| `ecu_a/app.elf` | `aa3fc0bce1e1f8411e9e9a187f179e272e38b49d417eef0f13d48bb9c7ea180f` |
| `ecu_b/app.elf` | `0fd0869db1f75d4ca9835c11e71f209bd20a1c59b7400abb9722d2fd672abc43` |

### 27.2 코드 (`hbs_bench::fixtures`, 계약 23)

손으로 만든 값이다. 복호기와 해석기를 부르지 않는다. 범위는 박아 넣은 글에서 손으로 셌고 시험이 글과 견준다. 2단계 파일의 트리 fixture는 쓰지 않는다(부록 B OD-D-16 (a)): S2-N7이 시험에 필요한 트리를 `TreeBuilder`로 선언하고, S2-N8이 `decode(parse_toml(바이트)) == fixture`를 본다.

| 이름 | 돌려주는 것 |
|---|---|
| `TEXT_PROJECT_EXAMPLE`, `TEXT_DUT_ECU_A`, `TEXT_DUT_ECU_B`, `TEXT_BENCH_DESK3`, `TEXT_MANIFEST_RELAY8`, `TEXT_DESCRIPTOR_RELAY8`, `TEXT_DIGESTS_EXAMPLE` | 파일의 글(`include_str!`) |
| `digest_project_example()`, `digest_dut_ecu_a()`, `digest_dut_ecu_b()`, `digest_bench_desk3()`, `digest_manifest_relay8()`, `digest_descriptor_relay8()` | 그 파일의 `Digest`. `example.txt`의 값이다. 두 이미지의 다이제스트는 `hbs_files::fixtures`에 있다 |
| `project_example()` | `hbstudio.toml`의 `Project` |
| `dut_ecu_a()` | `ecu_a.dut.toml`의 프로필: 역할 다섯(`main` feeds `vbat`, `ign` switches `vbat`과 `safe = open`, `probe`의 `safe = leave`와 `flash_regions` `0x08000000 ..= 0x080FFFFF`와 `target` 표, `uart`의 `target` 표, `bus`), `features = [sleep_mode]`, `safe_order = [ign, main]`, `pause_limit` 10 `min`, 빈 `allow_unguarded`, `identify` 조건 하나(`probe.read32 addr=0x1FFF0000 == 0xEC0A0001`), 이미지 `app`, 변수 `boot_banner`(글)와 `alive_id`(정수 `0x123`) |
| `dut_ecu_b()` | `ecu_b.dut.toml`을 `ecu_a.dut.toml`과 푼 프로필: 잎의 `extends`, 레일 `vbat`(24 V, 9~32 V, 2 A), 이미지, 변수 `boot_banner`. 나머지는 `ecu_a`의 값이고 범위도 `ecu_a.dut.toml`의 것이다. `inherited`는 `features`, `sim`, `safe_order`, `pause_limit`, `allow_unguarded`, `role.main`, `role.ign`, `role.probe`, `role.uart`, `role.bus`, `identify`, 모두 `ecu_a`에서 |
| `bench_desk3()` | `desk3.bench.toml`의 벤치: 장비 다섯, 공통 배선 셋(`probe`, `uart`, `bus`), 프로필마다 둘 |
| `manifest_relay8()` | `acme.relay8`의 매니페스트: 기술 파일 드라이버 하나(`relay@1`, 그룹 `readback`, 전송 `serial`), 타입과 명령 없음 |
| `opened_desk3()` | 배선 표의 시험을 위해 손으로 만든 연 장비 다섯: 채널 둘(`ch1`, `ch2`)과 그룹 `protection`, 정격 30 V와 3 A의 `supply@1` 끝점 `out`, 채널 여덟(`1`~`8`)과 `readback`의 `relay@1` 끝점 `relays`, `flash`와 `symbols`의 `debugger@1` 끝점 `debug`, `console@1` 끝점 `serial`, `can@1` 끝점 `can`. 어떤 실제 장비도 이것을 알리지 않았다 |

`DutLayer`의 fixture는 없다: 그 속은 S2-N7이 정한다(29절의 3).

데모 프로젝트(계약 30, 행 g)의 파일 가운데 이 크레이트가 복호하는 넷(`hbstudio.toml`, 팩 `demo`의 매니페스트, 프로필 `rig_a`, 그 모델)의 글, 다이제스트, 값(`project_demo()`, `manifest_demo()`, `dut_rig_a()`, `sim_rig_a()`)은 [`demo-pack.md`](demo-pack.md) 7절에 있고, 시험은 `tests/demo_project`다. 프로필과 모델의 양은 팩 단위 `rpm`(차원 `demo.rotation`)이 든 단위 표로 읽은 값이다.

### 27.3 계약 행의 시험

- `tests/example`: 파일마다 설계 14의 자기 블록과 바이트로 같다(단계 끝 문서 손질 전에는 27.1절의 줄만 더한 것). 다이제스트 파일이 fixture의 값을 그 차례로 든다. fixture의 모든 범위가 글을 가리킨다. `dut_ecu_b()`의 물려받은 항목이 `dut_ecu_a()`의 것이다. `alive_id`가 `ecu_a`에 있고 `ecu_b`는 그것을 물려받는다(판단 D-27 뒤의 `alive_id_is_in_ecu_a_and_inherited_by_ecu_b`. 그 앞에는 `ecu_b`에 없었다).
- `tests/versions`: 23절의 읽기와 맞춤의 표. `tests/dut_values`: 18절과 3절(넓힌 `limit`). `tests/wire_lists`: 20절의 `wires_for`.
- `tests/skeleton`: 계약 행에서는 15.1절의 골격 답과 1단계 답이었다. S2-N7 뒤에는 골격이던 함수들의 동작과 16.7절의 `extends-needs-chain`이다.
- `tests/surface`, `tests/kind`, `tests/builders`: 새 타입의 파생 trait과 공개 필드, 종류의 철자(계약 행에서 39개, S2-N7 뒤 37개), 빌더가 새 멤버를 "선언 없음"으로 채운다.
- 파일 바이트의 다이제스트와 이미지의 바이트는 `hbs_files`의 시험이다(`hbs_files.md` 26절).

## 28. 구현 꾸러미가 닫은 것 (S2-N7)

시험은 통합 시험 대상 하나(`tests/hbs_bench.rs`)의 모듈이다. 2단계 파일의 트리는 `tests/example_trees`가 `TreeBuilder`로 선언한다(부록 B OD-D-16 (a)).

- 예제와 데모의 TOML 파일(`hbstudio.toml` 둘, 프로필 셋, 벤치, 매니페스트 둘, 모델 둘)이 fixture로 복호되고 지적이 없다: `decode_project`, `decode_bench(.., Some("desk3"))`, `decode_manifest(.., Some("acme.relay8"))`, `decode_manifest(.., Some("demo"))`, `decode_dut_layer`, `decode_dut_profile`, `decode_sim_model`. `resolve_profile([ecu_b의 층, ecu_a의 층]) == dut_ecu_b()`, `resolve_profile([ecu_a의 층]) == dut_ecu_a()`(`tests/decode_files`).
- 표마다 행마다 시험: 16절 `tests/profile_keys`, 17절 `tests/chains`, 19절 `tests/bench_files`, 20절 `tests/wiring_table`, 21절 `tests/ratings`, 22절 `tests/fingerprints`, 23절 `tests/project_files`, 24절 `tests/manifest_files`, 5.1절 `tests/model_effects`. 25절의 종류마다 사례 하나 이상이 종류, 심각도, 층, 범위를 견준다. 빈 사슬의 `chain-empty`는 `tests/skeleton`이다.
- `decode_dut_profile`이 16.7절대로 답한다. 1단계의 `not-supported-yet` 사례는 그 답으로 옮겼다(16.7절, 5.2절).
- 12절의 속성(panic 없음, 오류가 있으면 값이 없음, 범위의 시작 순서, 모든 지적의 범위가 그 트리의 키·값·표, 같은 입력의 같은 답)을 새 복호기와 사슬 풀기에도 본다(`tests/properties`: 2단계 스키마의 낱말로 지은 트리, 2단계 파일 열의 트리를 바꾼 것, 바꾼 `ecu_b`와 `ecu_a`의 사슬).
- `safe_order`가 없을 때, 선언했을 때, 빈 배열일 때(계획 7.2절의 S2-N7 수용, `tests/profile_keys`).
- `BenchKind::NotSupportedYet`(경계 표시)과 15.1절의 모든 `NotInThisStage`를 없앴다. `tests/skeleton`은 동작의 시험이다.

## 29. 계획의 글자보다 더 정한 것 (계약 23)

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | 1단계 복호기는 계약 23의 행에서 1단계의 답을 지키고, 새 복호기는 골격이다 | 부록 B D-C1은 새 키에 골격 진단을 주라고 했다. 계획 W-1: 1단계 입력의 답은 그대로다 |
| 2 | `limit`을 계약 행에서 진짜로 넓혔다(역할의 `limits`가 먼저, 그다음 `feeds`) | 부록 B D-2.2의 차례. `LimitLookup`에는 골격 갈래가 없고, 넓히지 않으면 손으로 만든 값의 `limits`를 말없이 무시한다 |
| 3 | `DutLayer`는 필드가 비공개이고 이름과 `extends`만 내보인다. `layer_ecu_b()` fixture는 없다 | 부록 B D-2.1은 속을 적지 않았고 D-2.4는 `layer_ecu_b()`를 적었다. 층은 지적의 범위를 위해 값의 범위를 가져야 하는데 그 모양은 구현의 것이다. fixture는 공개 표면만 쓴다(11.2절) |
| 4 | `wires_for`, `value_at`, `values`, `source_of`는 진짜 본문이다 | 부록 B는 `wires_for`를 골격으로 적었다. `Vec`과 `DutValue`에는 골격 통로가 없다 |
| 5 | `intersect`의 오류는 `IntersectError`(`KindMismatch`, `Compare`, `NotInThisStage`)다. S2-N7이 골격 갈래 `NotInThisStage`를 없앴다 | 부록 B는 `Result<_, QuantityError>`다. `QuantityError::NotInThisStage`는 S2-N1이 없애므로 골격 통로가 될 수 없고, 종류가 다른 두 값의 교집합은 지적되어야 한다 |
| 6 | `safety_fingerprint_text`는 `Result<String, FingerprintError>`다. 줄의 꼴(22절)을 정했다 | 부록 B는 `-> String`이고 줄의 꼴은 "값은 쓴 그대로"뿐이다. 장비가 알린 글에 줄바꿈이 있으면 줄이 위조된다 |
| 7 | `Device::unit`은 `Option<u32>`다 | 부록 B는 `Option<i128>`. 국번에 음수는 없다 |
| 8 | `Var`의 값은 `VarValue`(넷)이고 `DutValue`는 평평하다 | 부록 B는 `Var { value: Value }`. `Value`의 다른 갈래는 복호기가 내지 않는다 |
| 9 | 빈 `[identify] check`는 받고 선언 없음과 같다 | 계획: `[identify]`가 없으면 `destructive`는 1단계처럼 거부된다. 빈 목록도 같은 거부를 준다 |
| 10 | 예제 벤치 `desk3`가 `bus`를 장비 `can1`(드라이버 `std.can`)에 배선한다 | S2-C 결정 7절이 행 d1에 맡겼다. O5와 20절(프로필의 모든 역할)대로면 `bus` 없는 `desk3`에서는 `ecu_a`와 `ecu_b`의 어떤 벤치 실행도 시작하지 않아 설계 14의 "벤치 실행"이 거짓이 된다. 드라이버 id는 설계 14의 `std.console`과 같은 꼴이고 2단계 팩은 어느 것도 선언하지 않는다(정직한 답: 레지스트리에 없는 드라이버) |
| 11 | `ecu_a`의 `[var]`에 `alive_id = 0x123`, `ecu_b`에 `[var] boot_banner = "BOOT OK"` | S2-C 결정 9절 행 b의 5. 설계 14는 단계 끝 문서 손질에서 이 파일을 따른다(결정 7절) |
| 12 | `hbstudio.toml`은 프로젝트 팩을 `=0.1.0`으로, std 타입 다섯을 major 1로 고정하고 std 팩은 고정하지 않는다 | OD-12 (a)의 꼴. std 팩의 버전은 계약 24(행 d2)가 정한다 |
| 13 | 25절의 종류 이름 23개와 그 층 | 부록 B: "D-2.2의 새 지적마다 종류 하나". 철자는 계약 저자가 정한다(OD-27) |
| 14 | `flash_regions`의 꼴: 빈칸 하나, `..`, 빈칸 하나, 1~16자리 16진수 | 부록 B: "`<address> .. <address>`, `0x`가 붙은 16진수" |
| 15 | 매니페스트에 `schema`를 쓰면 `key-unknown`이다 | 부록 B D-2.2: "the manifest has no `schema` key" |
| 16 | 맨 버전(`1.2.3`)은 버전 범위가 아니다 | OD-13 (a)의 꼴 셋 가운데 `x.y.z`는 `Version`의 꼴이다 |
| 17 | 이름의 꼴을 두 말로 나눴다(2절): 타입 이름 꼴(맨 이름 포함)과 점으로 한정한 이름(점이 든 것). 프로필 역할의 `type`, `hbstudio.toml`의 `[pack]`·`[type]` 키, 매니페스트의 `id`는 타입 이름 꼴이다. 벤치의 `driver`와 매니페스트 `[[driver]]`의 `id`는 점으로 한정한 이름이고, std 팩의 드라이버도 그렇다 | 부록 B D-2.2: 벤치의 `driver`는 "a dotted driver id", 프로젝트 파일은 "Quoted keys carry dotted names (`"demo.fan" = 1`)", std는 "declares bare type names"(OD-D-13). 이 꾸러미의 자료 파일이 맨 이름을 쓴다: `supply = 1`, `id = "std"`, `id = "demo"`, `demo = "=0.1.0"`. 이 문서의 앞 판은 같은 말을 두 뜻으로 써서 그것들을 거부하는 글이었다(S2-C2 검토 F7) |
| 18 | 빈 사슬(`resolve_profile(&[])`)은 값이 없고 `chain-empty` 하나(error, structure, 범위 `0..0`)다. 종류 `chain-empty`를 더했다. `resolve_profile` 골격 진단의 범위도 15.1절과 25절이 같게 `0..0`이다 | 부록 B D-2.2(`extends`, OD-D-7)는 빈 사슬을 말하지 않는다: "the chain is given by the caller". AGENTS 2절의 2와 6: 값이 없으면 이유가 보인다. 이 문서의 앞 판은 "값도 진단도 없다"였다(S2-C2 검토 F9) |

## 30. 구현 꾸러미 S2-N7이 정한 읽기

계약과 부록이 고르지 않은 자리에서 S2-N7이 고른 것이다(S2-C 결정 17절). 주도 세션이 확인한다.

| # | 정한 것 | 계약이 말한 것 |
|---|---|---|
| 1 | 레일과 한계의 순서(`rail-order`, `limit-order`)는 층이 아니라 풀린 프로필에서 본다. 그래서 `decode_dut_layer`는 순서가 틀린 레일이 든 파일도 층으로 낸다. `decode_dut_profile`과 `resolve_profile(&[층])`은 같은 지적을 낸다 | 17절: "결합 확인(…, 레일과 한계의 순서)은 풀린 프로필에서 한다". 16.3절은 `limit-order`를 그 한계의 표에 둔다 |
| 2 | 층은 모델 없음을 경고하지 않는다. 사슬의 어느 층도 `sim`을 쓰지 않으면 `resolve_profile`이 잎의 뿌리 표에 경고한다 | 4절은 파일 하나의 경고만 말한다. 조상이 `sim`을 쓸 수 있다 |
| 3 | 풀린 프로필의 이름 붙은 항목(`rails`, `limits`, `roles`)은 가장 먼 조상의 차례이고, 가까운 층이 바꾼 항목은 그 자리에 있으며, 가까운 층이 새로 쓴 항목은 그 층의 차례로 뒤에 붙는다 | 17절은 바꾸는 단위만 말하고 풀린 차례는 말하지 않는다 |
| 4 | 조상의 항목만으로 생긴 지적은 몇 개든 잎의 `extends` 값에 `extends-invalid` 하나이고, 문장이 그 자리와 조상과 종류를 모두 든다 | 17절: "조상의 키만으로 생기는 지적은 잎의 `extends` 값의 범위에 종류 `extends-invalid`다". 6절: 값 하나에 지적 하나 |
| 5 | `resolve_profile`은 사슬의 고리를 본다: 마지막 층이 아닌 층마다 `extends`가 다음 층의 이름이고 마지막 층에는 `extends`가 없다. 아니면 값이 없고 `extends-needs-chain` 하나다. 범위는 잎의 `extends` 키, 잎에 `extends`가 없으면 잎의 뿌리 표다. 그래서 `extends`가 있는 층 하나의 사슬은 16.7절의 `decode_dut_profile`과 같은 답이다 | 17절은 사슬을 호출자가 준다고만 말한다. `read_profile_chain`의 사슬은 언제나 고리가 맞다(`hbs_files.md` 17절). 고리가 끊긴 사슬을 그대로 풀면 물려받을 항목이 말없이 빠진다 |
| 6 | 한 역할의 `limits` 항목에는 지적이 하나다: 없는 한계면 `limit-unknown`, 아니면 `feeds`가 레일을 묶고 종류가 `voltage`나 `current`일 때 `limit-binding-conflict`다. 지적을 받은 `feeds`(이름이 아니거나 `rail-unknown`)는 아무것도 묶지 않으므로 충돌을 보지 않는다 | 16.2절은 두 지적을 따로 말한다 |
| 7 | `safe_order`의 겹친 원소(`member-duplicate`)에는 `role-unknown`을 보지 않는다. `allow_unguarded`는 겹침을 보지 않는다 | 16.1절은 겹침을 `features`와 `safe_order`에만 둔다 |
| 8 | `[image]` 표 꼴의 `sha256`이 글이 아니면 `value-type`, 글이지만 다이제스트의 꼴이 아니면 `digest-invalid`다. `base`가 정수가 아니면 `value-type`이다 | 16.5절은 꼴과 범위만 말한다. 4절 공통 규칙 |
| 9 | 모델 조건(5.1절)에서 원천만 쓴 조건은 `operand-not-allowed`, `contains`와 `matches`는 `condition-invalid`다. 왼쪽을 먼저 본다. 글 값은 `"…"`(`Text`)와 `'…'`(`Raw`) 둘 다다 | 5.1절: 그 밖의 꼴은 "`operand-not-allowed`(왼쪽)이거나 `condition-invalid`(값)". 목록의 앞쪽 셋(`call`이나 `$`인 원천, 원천만 쓴 조건)을 원천의 것으로, 뒤쪽을 시험과 값의 것으로 읽었다. 부록 B D-3.6: 사건은 모델 조건의 왼쪽에 오지 않는다(`operand-not-allowed`). `hbs_script.md` 17.7절이 둘을 "글"이라 부른다 |
| 10 | `emit`의 둘째 읽기 키부터는 그 키에 `key-conflict`이고 값은 보지 않는다 | 5.1절 |
| 11 | `[dut.<p>]`에 `wiring`이 없으면 그 프로필의 배선은 빈 목록이다 | 19절은 `wiring` 하나만 받는다고만 말한다 |
| 12 | 배선 대상의 조각은 비지 않은 글이면 무엇이든 쓴 그대로다(이름이 아니어도 된다: `2`) | 19절 |
| 13 | `resolve_wiring`에서 `types`가 이름 짓지 않은 역할은 `TypeNotOffered`다(찾을 타입이 없다). `types`에 한 역할이 둘 있으면 앞의 것이다 | 20절: `types`는 호출자가 레지스트리로 푼 역할의 타입 id다 |
| 14 | `resolve_wiring`은 역할마다 끝점과 채널을 찾는 문제(배선 없음, 겹침, 장비, 열림, 끝점, 채널, `ChannelMissing`) 가운데 처음 것 하나에서 멈추고, 찾았으면 `TypeMismatch`, 그룹마다 `GroupMissing`, `ChannelShared`를 모두 낸다. `ChannelShared`는 앞의 역할이 다른 문제로 풀리지 않았어도 같은 자리를 찾았으면 낸다. 문제가 하나라도 있는 역할은 `roles`에 없다. `target` 스키마 검사는 `hbs_plan`의 키별 검사다 | 20절의 표 |
| 15 | 한 조각이 끝점 id이고 그 끝점에 채널이 있으면 `ChannelMissing`이다 | 20절: 조각 없는 경우의 "첫 채널은 없다"(설계 1 원칙 2)를 같은 뜻으로 넓혔다 |
| 16 | 정격의 교집합에서 두 최소가 같으면 묶음의 것(철자)이다. `Short`는 최대와 최소를 구하기 전에 본다 | 21절: 같은 최대는 `Limit` |
| 17 | 안전 지문에서 풀린 역할의 채널 글에 제어 문자가 있으면 `Err(ControlCharacter { item: <역할 이름> })`이다. 쓰는 레일과 한계의 줄은 프로필에 그 이름의 레일·한계가 있을 때만 쓴다 | 22절은 신원 메모의 글만 말한다. 채널 이름도 장비가 알린 글이다(`DeviceDecl`): 줄바꿈이 있으면 줄이 위조된다(29절의 6) |
| 18 | 매니페스트 `run`: `program`이 있으면 프로그램 꼴이고 그 밖의 키는 `key-unknown`, `interpreter`가 있으면 인터프리터 꼴이고 `args`는 없어도 된다(빈 목록), 둘 다 없고 키가 있으면 키마다 `key-unknown`, 빈 표는 `value-type`이다. `args`의 글은 경로로 보지 않는다 | 24절: "다른 꼴은 `value-type`이나 `key-unknown`". 경로 규칙은 `program`을 경로로 적는다 |
| 19 | `[[command]]`의 꼴은 `file`과 `run` 가운데 먼저 쓴 것이 정하고, 다른 꼴의 키는 `key-unknown`이다. 둘 다 없으면 그 표에 `key-missing`이다. 명령 id는 두 꼴 모두 `<이름>@<major>`(`TypeId`의 꼴)이고 아니면 `name-invalid`다 | 24절: 그룹 꼴의 `id`는 `<팩>.<그룹>@<major>`. 설계 14의 코드 명령 id `acme.adc_read@1`도 같은 꼴이다 |
| 20 | `[[driver]]`에 `descriptor`도 `run`도 없으면 그 드라이버 표에 `key-missing`이다. `implements`, `groups`, `transports`, `open_effects`, `settings`, `target`, `identify`는 필수가 아니다 | 24절은 `id`와 둘 가운데 하나만 필수로 말한다 |
| 21 | id 규칙: 팩 id의 첫 점 조각을 `ns`라 할 때 선언한 id는 점이 든 이름이고 첫 조각이 `ns`다. 맨 이름의 명령 id(`cmd@1`)도 `id-namespace`다. 팩 `std`는 규칙 전체에서 빠진다 | 24절: "팩 `std`만 예외이고 맨 이름을 선언한다" |
| 22 | `files`가 배열이 아니면 나열(`file-not-listed`)을 보지 않는다. 꼴이 틀린 경로(`path-form`)는 나열을 보지 않는다 | 24절 |
| 23 | `[identify]`의 조건은 왼쪽(`Operand::Reading`, 인자 포함)과 역할만 본다. 시험과 값의 꼴은 해석기가 받은 그대로 받는다 | 16.4절은 왼쪽과 역할만 말한다. 계약 25가 무엇을 더 볼지 정한다 |
| 24 | `[var]`의 키가 이름이 아니면 `name-invalid`(키의 범위)다 | 16.6절은 키를 말하지 않는다. `Var::name`이 `Name`이고, `[image]`(16.5절)와 같은 규칙이다 |

## 31. 계약 변경 S3-CB: 3단계의 순수 규칙

계약 16·23의 계약 변경이다(꾸러미 S3-CB. 3단계 계약 계획 S3-C 4절의 "계약 변경 S3-CB", 2절의 2행과 29행). 장비를 여는 길(통신, 장비 잠금, 무장)이 쓰는 순수 규칙 넷을 더하고 구현했다: 주소의 꼴과 정규형, 장비 신원 상태, 정격 하한의 출처(`min_from`), `[image]`의 형식 선언. 모두 진짜 본문이고 단계 표지(`NotInThisStage`, `NotSupportedYet`)가 없다. 주소와 신원의 규칙은 복호기 밖의 함수다: 같은 규칙을 정적인 쪽(계획, 사전 점검)과 실행 쪽(엔진, 잠금)이 부른다(S3-C 계획 T-7). 그래서 `decode_bench`의 진단과 값은 19절 그대로이고 1·2단계의 기준 바이트가 바뀌지 않는다.

### 31.1 근거와 표면

| 이 절의 내용 | 온 곳 |
|---|---|
| 주소의 꼴 `tcp:<호스트>:<포트>`와 `serial:COMn`. 정규화는 대소문자와 `\\.\` 앞머리, 앞의 0을 같게. USB 식별 꼴은 4단계 | S3-C 계획 3.2절 "주소의 꼴", OD-38 (a). S3-C 부록 1 1.3절 6, 4절 S3-CS 수용 6. 부록 3 1.3절 3 |
| 정규화한 주소는 장비 잠금의 키다 | 설계 7장 "장비 소유와 통전 기록부", DUT-8. S3-C 계획 3.2절 "장비 키", OD-5 (a), OD-88 |
| TCP 주소는 IP 숫자 꼴만 받고 호스트 이름(`localhost` 포함)은 거부한다. 한 장비의 두 철자가 두 키가 되지 않게 한다. 호스트 이름은 4단계의 물음이다 | 꾸러미 S3-C 판정 6절의 4 |
| 신원 상태 넷(일치 / 선언 없음 / 확인할 수 없음 / 불일치), 불일치는 무장을 막는다 | 설계 4장 수명주기 5, TYP-9. S3-C 계획 3.2절 "장비 신원 상태". 부록 1 1.3절 7 |
| 신원 비교는 fail-closed: 선언된 `expect`의 키가 모두 보고에 있고 글이 바이트로 같을 때만 일치, 키가 빠지면 불일치, `expect`가 없으면 확인하지 않음(일치가 아니다), `identify = "none"`이면 확인할 수 없음. 그 상태가 무장을 막는지는 계약 32a | 꾸러미 S3-C 판정 6절의 4 |
| `min_from`, 같은 하한은 정격, 정격 하한은 묶음이 이겨도 호출자가 본다 | OD-35 (a). 부록 1 1.2.4절 "정격", 4절 S3-CS 수용 4. 판정 6절의 4 |
| 원시 이진은 프로필의 `[image]`가 이진을 선언하고 `base`를 줄 때만 읽는다. 그 키의 주인은 S3-CB | 설계 7장 "가드와 한계", ADR 0032의 U, OD-34 (a). 판정 4절의 4 |
| `settings`·`target`을 드라이버의 스키마에 대는 검사는 이 크레이트가 아니라 계획의 것 | 판정 6절의 4 |

```rust
// ---- 주소 (31.2) ----
pub enum TransportAddress { Tcp { ip: [u8; 4], port: u16 }, Serial { com: u16 } }                   // + Copy, Hash
pub enum AddressProblem { TransportUnknown, UsbIdentity, SerialForm, ComNumberRange, TcpForm, HostName,
    Ipv6Host, HostForm, Ipv4Form, PortForm, PortRange }                                             // + Copy
impl TransportAddress {
    pub fn read(address: &Address) -> Result<TransportAddress, AddressProblem>;
    pub fn normal_form(&self) -> String;
}
// ---- 장비 신원 (31.3) ----
pub enum ReportedIdentity { NoQuery, Absent, Unreadable { raw: String }, Fields(Vec<(String, String)>) }
pub enum IdentityState { Matched, NotDeclared, Unverifiable, Mismatched { gaps: Vec<IdentityGap> } }
pub enum IdentityGap { Missing { key: Name, expected: String },
    Repeated { key: Name, expected: String, reported: Vec<String> },
    Differs { key: Name, expected: String, reported: String } }
pub fn identity_state(expect: &[(Name, String)], reported: &ReportedIdentity) -> IdentityState;
// ---- 정격 하한의 출처 (31.4): 15절의 EffectiveLimit에 더한 멤버 ----
pub struct EffectiveLimit { /* 15절의 멤버 */ pub min_from: Option<BoundSource>, pub rating_min: Option<Quantity> }
// ---- 이미지 형식 (31.5): 15절의 Image에 더한 멤버 ----
pub struct Image { /* 15절의 멤버 */ pub format: Option<ImageFormat> }
pub enum ImageFormat { Elf, IntelHex, Binary }                                                       // + Copy
impl ImageFormat { pub fn parse(word: &str) -> Option<ImageFormat>; pub fn as_str(&self) -> &'static str; }
```

- 파생 trait은 2절의 규칙(`Clone, Debug, PartialEq, Eq`)에 위 주석의 것을 더한다. `Display`는 없다(사람이 보는 글은 그것을 보이는 계약의 것이다).
- **모양 바뀜(W-3).** `EffectiveLimit`(멤버 둘)과 `Image`(멤버 하나)다. 두 구조체의 리터럴은 이 크레이트 안에만 있었고(시험 `ratings`, `skeleton`, `chains`, `dut_values`, `profile_keys`와 fixture의 `image_app`), 기대값을 바꾸지 않고 새 멤버만 적었다. `hbs_engine::guard`는 `EffectiveLimit`를, `hbs_cli`의 적재기는 `Image`를 필드로 읽으므로 하류의 고침이 없다.
- 닫힌 낱말을 읽는 도우미(`word-unknown`)는 매니페스트(24절)와 `format`이 함께 쓴다. 매니페스트의 답은 그대로다.

### 31.2 주소의 꼴과 정규형 (`TransportAddress::read`, `normal_form`)

`TransportAddress::read(&address)`는 복호한 벤치 장비의 주소(19절의 `Address`: 첫 `:` 앞의 전송과 쓴 그대로의 나머지)를 읽는다. 복호기와 따로 부르는 규칙이다. 드라이버를 보지 않는다: 전송이 드라이버의 `transports`에 있는지는 계획의 검사다(31.8절).

**받는 꼴**

| 전송 | 나머지 | 값 | 정규형 |
|---|---|---|---|
| `tcp` | `<a>.<b>.<c>.<d>:<포트>`. 네 조각은 0~255의 십진수이고 앞의 0이 없다(`0` 자체는 된다). 포트는 1~65535의 십진수이고 앞의 0은 된다 | `Tcp { ip: [a, b, c, d], port }` | `tcp:<a>.<b>.<c>.<d>:<포트>` |
| `serial` | `COM<n>`. 앞에 `\\.\`가 있어도 된다. `COM`은 대소문자 아무것이나, `n`은 1~4096의 십진수이고 앞의 0은 된다 | `Serial { com: n }` | `serial:COM<n>` |

- 정규형의 수는 모두 앞의 0 없는 십진수이고 `COM`은 대문자다. 전송 낱말이 정규형의 머리이므로 TCP의 키와 시리얼의 키는 만나지 않는다.
- 두 값이 같은 것과 두 정규형이 같은 것은 같다. 정규형을 다시 읽으면 같은 값이다. 정규형은 장비 잠금의 키로 쓰는 글이다(어느 키로 잠그는지는 계약 51).
- TCP 나머지는 마지막 `:`에서 호스트와 포트로 나눈다. 숫자는 ASCII 숫자만이다(다른 문자 체계의 숫자, 부호, `0x`는 숫자가 아니다).

**거부** (`AddressProblem`). 거부는 마지막 답이다: 다른 꼴로 고쳐 읽지 않는다. 둘 이상 틀린 글은 전송, 꼴, 호스트, 포트의 차례로 처음 것을 답한다.

| 갈래 | 언제 | 예 |
|---|---|---|
| `TransportUnknown` | 전송이 `tcp`도 `serial`도 아니다. 대소문자가 다른 것도 그렇다 | `udp:192.0.2.10:5555`, `TCP:192.0.2.10:5555`, `Serial:COM3` |
| `UsbIdentity` | 시리얼 나머지가 `usb=`로 시작한다: USB 식별로 적은 주소다. 그것을 COM 번호로 푸는 장치 열거가 4단계다(OD-38) | `serial:usb=FFFF:0001:EXAMPLE0001` |
| `SerialForm` | 시리얼 나머지가 (`\\.\` 뒤에) `COM`과 ASCII 숫자 하나 이상이 아니다 | `serial:COM`, `serial:COM 3`, `serial:COM3:`, `serial:\\?\COM3`, `serial:LPT1`, `serial:USB=FFFF:0001:EXAMPLE0001` |
| `ComNumberRange` | COM 번호가 0이거나 4096보다 크다 | `serial:COM0`, `serial:COM000`, `serial:COM4097` |
| `TcpForm` | TCP 나머지에 `:`가 없거나, 호스트나 포트가 비었거나, 대괄호 밖의 호스트에 `:`가 또 있다 | `tcp:192.0.2.10`, `tcp::5555`, `tcp:192.0.2.10:`, `tcp:192.0.2.10:5555:1` |
| `HostName` | 호스트가 이름이다: ASCII 글자, 숫자, `-`, `.`로만 되고 숫자와 점만은 아니다. `localhost`도 그렇다 | `tcp:localhost:20000` |
| `Ipv6Host` | 호스트가 대괄호 안이다(포트 앞의 IPv6 주소의 꼴, RFC 3986 3.2.2절) | `tcp:[::1]:5555` |
| `HostForm` | 호스트에 IPv4 글에도 이름에도 없는 문자가 있다 | `tcp:192.0.2.10 :5555`, `tcp://192.0.2.10:5555`, `tcp:192_0_2_10:5555` |
| `Ipv4Form` | 호스트가 숫자와 점만인데 0~255인 네 조각(앞의 0 없음)이 아니다 | `tcp:192.0.2:5555`, `tcp:192.0.2.256:5555`, `tcp:192.0.2.010:5555`, `tcp:3221225994:5555` |
| `PortForm` | 포트가 ASCII 숫자만이 아니다 | `tcp:192.0.2.10:+5555`, `tcp:192.0.2.10:0x15b3`, `tcp:192.0.2.10:http` |
| `PortRange` | 포트가 0이거나 65535보다 크다 | `tcp:192.0.2.10:0`, `tcp:192.0.2.10:65536` |

이 거부들은 단계 골격 표지도 부분집합 표지도 아니다. 거부된 주소의 장비는 3단계에 열리지 않는다.

**같은 장비, 같은 키** (사례 표)

| 글들 | 정규형 |
|---|---|
| `serial:COM3`, `serial:com3`, `serial:cOM3`, `serial:\\.\COM3`, `serial:\\.\com3`, `serial:COM03`, `serial:COM0003` | `serial:COM3` |
| `serial:COM12`, `serial:\\.\COM12`, `serial:com012` | `serial:COM12` |
| `tcp:192.0.2.10:5555`, `tcp:192.0.2.10:05555`, `tcp:192.0.2.10:0005555` | `tcp:192.0.2.10:5555` |

다른 COM 번호(`COM3`, `COM4`, `COM30`, `COM300`), 다른 호스트 글(`192.0.2.10`, `192.0.2.11`, `192.0.2.1`, `127.0.0.1`, `127.0.0.2`), 다른 포트(`5555`, `5556`)는 다른 정규형이다. 이름과 그 이름이 가리킬 수 있는 수 주소를 한 키로 만들지 않는다: 이름은 거부된다.

**예제 벤치 `desk3`의 다섯 주소.** `decode_bench(<desk3의 트리>, Some("desk3"))`는 지금처럼 진단 없이 `bench_desk3()`이다. 다섯 주소에 규칙을 대면:

| 장비 | 주소 | 답 |
|---|---|---|
| `psu1` | `tcp:192.0.2.10:5555` | 읽힌다: `tcp:192.0.2.10:5555` |
| `relay1` | `serial:usb=FFFF:0001:EXAMPLE0001` | `UsbIdentity` |
| `t32` | `tcp:localhost:20000` | `HostName` |
| `con1` | `serial:usb=FFFF:0002:EXAMPLE0002` | `UsbIdentity` |
| `can1` | `serial:usb=FFFF:0003:EXAMPLE0003` | `UsbIdentity` |

설계 14장의 벤치는 4단계의 꼴(USB 식별, 호스트 이름)을 쓰므로 3단계에는 그 장비 넷이 열리지 않는다. 3단계 관문 시나리오의 벤치(`fixtures\s3\gate\**`, S3-C1b h)는 이 절의 받는 꼴로 쓴다.

### 31.3 장비 신원 상태 (`identity_state`)

`identity_state(expect, reported)`: `expect`는 벤치 장비의 `expect`(19절, 키 순서, 쓴 그대로), `reported`는 열기 답이 알린 신원을 호출자가 이 크레이트의 값으로 지은 것이다. 열기 답의 `identity`는 모양을 정하지 않은 JSON이다(`hbs_wire.md` 12절). 그것과 기술 파일의 신원 응답을 `ReportedIdentity`로 짓는 꼴은 계약 32a(S3-C1b e)가 정한다. 엔진이 이 함수를 부른다(T-7).

| `ReportedIdentity` | 뜻 |
|---|---|
| `NoQuery` | 드라이버가 신원 질의가 없다고 선언했다(`identify = "none"`). 아무것도 묻지 않았다 |
| `Absent` | 열기 답에 신원이 없었다 |
| `Unreadable { raw }` | 열기 답의 신원을 키와 글의 쌍으로 읽지 못했다. `raw`는 그 원문이다 |
| `Fields(쌍)` | 보고된 키와 글, 보고된 차례, 받은 그대로 |

규칙(차례대로):

1. `expect`가 비었으면 `NotDeclared`(선언 없음)다. 무엇이 보고되었든, 드라이버가 신원을 물을 수 있든 없든 같다. 일치가 아니다.
2. `reported`가 `NoQuery`이면 `Unverifiable`(확인할 수 없음)이다.
3. 선언된 키마다 보고에서 그 키(바이트로 같은 글)의 항목을 찾는다: 없으면 `Missing`, 둘 이상이면 `Repeated`(둘 가운데 고르지 않는다), 하나이고 글이 한 바이트라도 다르면 `Differs`. `Absent`와 `Unreadable`은 키가 하나도 없는 보고다: 선언된 키가 모두 `Missing`이다.
4. 틈이 없으면 `Matched`(일치), 있으면 `Mismatched { gaps }`(불일치)다. 틈은 `expect`의 차례로, 맞지 않은 선언 키마다 하나다.

- 대소문자, 앞뒤 빈칸, 유니코드의 같은 꼴을 고르지 않는다. 받은 글을 고치지 않는다: 틈은 기대한 글과 받은 글을 그대로 든다.
- 보고에 있지만 `expect`가 선언하지 않은 키는 보지 않는다.
- 상태가 무장에 갖는 뜻은 계약 32a가 정한다(설계 4장: 불일치는 무장을 막는다). 기록의 철자는 계약 53, 화면의 낱말은 `ux.md` 3절의 "장비 신원" 줄이다. 이 크레이트는 철자를 두지 않는다.

**사례 표** (`model = "DP832"`, `serial = "EXAMPLE0001"`)

| # | `expect` | 보고 | 답 |
|---|---|---|---|
| I1 | 없음 | `Fields(model=DP832)`, `Fields()`, `NoQuery`, `Absent`, `Unreadable` | `NotDeclared` |
| I2 | `model`, 또는 `model`과 `serial` | `NoQuery` | `Unverifiable` |
| I3 | `model` | `Fields(model=DP832)` | `Matched` |
| I4 | `model`, `serial` | `Fields(serial=EXAMPLE0001, firmware=1.0, model=DP832)` | `Matched`(차례와 선언하지 않은 키는 상관없다) |
| I5 | `model` | `Fields(model=X)`에서 `X`가 `DP811`, `dp832`, `DP832 `, ` DP832`, 줄바꿈이 붙은 글, 전각 숫자가 든 글 | `Mismatched`: `Differs` |
| I6 | `model`, `serial` | `Fields(model=DP832)` | `Mismatched`: `Missing(serial)` |
| I7 | `model` | `Fields(Model=DP832)` | `Mismatched`: `Missing(model)`(대소문자가 다른 키는 다른 키다) |
| I8 | `model` | `Fields(model=DP832, model=DP832)`, `Fields(model=DP832, model=DP811)` | `Mismatched`: `Repeated` |
| I9 | `model`, `serial` | `Absent`, `Unreadable` | `Mismatched`: `Missing` 둘 |
| I10 | `model` | `Fields()` | `Mismatched`: `Missing(model)` |
| I11 | `serial`, `model`, `firmware` | `Fields(model=X, serial=EXAMPLE0001)` | `Mismatched`: `Differs(model)`, `Missing(firmware)`의 차례 |

예제 벤치 `desk3`의 `psu1`은 `expect = { model = "DP832" }`이고 I3, I5의 꼴로 답한다. `relay1`은 `expect`가 없어 I1이다.

### 31.4 정격 하한의 출처 (`intersect`의 `min_from`, `rating_min`)

21절의 `intersect`가 `Covered`에 두 멤버를 더 단다. 다른 멤버(`min`, `max`, `max_from`, `origin`, `min_origin`), `Short`, 오류는 21절 그대로다.

| 묶음의 최소 | 정격의 최소 | `min` | `min_from` | `rating_min` |
|---|---|---|---|---|
| 6 V | 없음 | 6 V | `Limit` | 없음 |
| 없음 | 1 V | 1 V | `Rating` | 1 V |
| 6 V | 8 V | 8 V | `Rating` | 8 V |
| 6 V | 5 V | 6 V | `Limit` | 5 V |
| 6 V | 6000 mV | 6 V(묶음의 철자, 30절의 16) | `Rating` | 6000 mV |
| 없음 | 없음 | 없음 | 없음 | 없음 |

- `min_from`은 `min`이 없을 때만 없다. 두 최소가 같으면 `Rating`이다: 그 값 아래는 장비가 낼 수 없는 값이다.
- `rating_min`은 어느 쪽이 이겼든 정격 자신의 최소다. 묶음의 최소가 커서 `min_from`이 `Limit`이어도 호출자는 정격 하한을 본다.
- 쓰는 쪽(가드는 계약 32a, 계획은 계약 25 넓힘)이 정격 하한(`rating_min`) 아래 값을 거부하고, 묶음의 최소(레일의 `min`) 아래 값은 허용하고 "정격 하한 미만"을 붙인다(OD-35 (a), 설계 7장). 이 크레이트는 아무것도 거부하지 않는다.

### 31.5 `[image]`의 형식 선언 (`format`)

16.5절의 표 꼴에 키 `format`을 더했다.

닫힌 목록은 아래 세 형식이다. 이 크레이트의 `ImageFormat`은 프로필에 **선언한** 형식이고, `hbs_files::ImageFormat`은 파일에서 **관찰한** 형식과 파일 오류의 값이다. `image_segments`가 선언을 받는 경계에서 `Elf` ↔ `Elf`, `IntelHex` ↔ `IntelHex`, `Binary` ↔ `Binary`를 일대일로 옮긴다. 두 타입의 목록은 함께 넓혀야 하며 선언으로 관찰을 대신하지 않는다(`hbs_files.md` 22절). 공개 타입을 합쳐 호출자의 관찰/선언 구별을 잃게 하지 않는다(S3-CB F1).

| `format` | `ImageFormat` | 파일 |
|---|---|---|
| `"elf"` | `Elf` | ELF(프로그램 머리로 읽는다) |
| `"ihex"` | `IntelHex` | Intel HEX 글 |
| `"binary"` | `Binary` | 원시 이진. 항목의 `base`에 싣는다 |

- 글이 아니면 `value-type`, 이 대소문자의 세 낱말 밖이면 `word-unknown`이다(범위는 그 값). 그 항목에는 값이 없다.
- 쓰지 않으면 `None`(선언 없음)이고 채우지 않는다. 글 꼴(`app = "<경로>"`)은 언제나 `None`이다.
- 복호기는 `format`과 `base`를 견주지 않는다(`binary`에 `base`가 없는 것, `elf`에 `base`가 있는 것도 복호한다). 선언과 내용의 대조, 선언이 없는 파일을 내용으로 알아보는 일, 이유 `format_unknown`은 `hbs_files::image_segments`(S3-CS)의 것이다.
- `extends`: `image`는 통째로 바뀐다(17절). 형식 선언은 항목의 일부라서, 잎이 `[image]`를 쓰면 조상의 선언은 남지 않고, 쓰지 않으면 조상의 항목을 선언과 함께 물려받는다.
- 안전 지문에 `image`는 들지 않는다(22절): 형식을 선언하거나 바꿔도 글이 그대로다. `value_at("image.<i>")`의 답은 18절 그대로다.
- 1·2단계와 데모의 프로필은 `format`을 쓰지 않으므로 같은 값(`format: None`)으로 복호된다. 예제 이미지는 ELF다.

### 31.6 보장

1. 새 규칙(`TransportAddress::read`, `normal_form`, `identity_state`, `intersect`의 두 멤버, `format`의 복호)은 어떤 입력에도 panic하지 않고 같은 입력에 같은 답을 준다(7절의 1, 5).
2. 주소: 받는 글은 31.2절 표의 꼴뿐이다. 받은 값의 정규형을 다시 읽으면 같은 값이고, 두 값이 같은 것과 정규형이 같은 것은 같다. 같은 장비를 다르게 쓴 글(COM의 대소문자, `\\.\`, COM 번호와 포트의 앞의 0)은 같은 정규형이다.
3. 신원: `Matched`는 `Fields` 보고가 선언된 키를 모두 한 번씩, 바이트로 같은 글로 지닐 때뿐이다. 모르는 신원(`Absent`, `Unreadable`, 빠진 키)도, `NoQuery`도, 선언 없음도 `Matched`가 아니다.
4. `min_from`은 `min`이 있을 때만 있고, 정격의 최소는 `rating_min`으로 언제나 보인다.
5. 주소·신원·정격의 새 규칙은 `decode_bench`, `decode_dut_layer`, `decode_dut_profile`, `resolve_profile`, `resolve_wiring`, `safety_fingerprint_text`를 대신 실행하지 않는다. `format`을 쓴 프로필은 그 키를 읽고 물려받으므로 S3-CB 전의 답과 다르다. `format`을 쓰지 않은 파일의 값은 S3-CB 전과 같다(`format: None`).
6. 값을 고치거나 버리거나 채우지 않는다: 받은 신원의 글과 쓴 주소의 글(`Address`)은 그대로이고, 정규형은 따로 지은 글이다.

### 31.7 호출자가 가정하면 안 되는 것

- 키가 다르면 장비가 다르다. 한 장비가 두 키를 가질 수 있다: 두 IP 주소(망 카드 둘, `127.0.0.1`과 `127.0.0.2`), 포트 넘김, 다시 꽂혀 다른 COM 번호를 받은 USB 장치. 이 크레이트는 이름을 풀지 않고 망과 장치를 보지 않는다.
- `unit`(19절)이 키에 든다. 들지 않는다: 같은 주소의 국번이 다른 두 장비는 같은 정규형이다. 잠금의 키를 고르는 것(정규화한 주소인지 보고된 신원인지)은 계약 51이다.
- 읽힌 주소가 열린다. 그 장비나 그 COM 번호가 이 PC에 있다.
- 전송이 그 드라이버의 `transports`에 있다. 장비의 `settings`와 역할의 `target`이 드라이버의 스키마에 맞는다(31.8절의 계획 검사).
- `NotDeclared`나 `Unverifiable`이면 무장해도 된다(계약 32a가 정한다). `Matched`가 장비의 안전이나 검증 수준을 말한다.
- `ReportedIdentity`의 꼴이 열기 답의 JSON 꼴이다.
- `min_from`이 `Limit`이면 정격 하한이 없다. `rating_min`을 본다.
- `Image::format`이 파일의 내용과 맞는다. `Binary`에 `base`가 있다.

### 31.8 이 꾸러미가 하지 않은 것과 남은 물음

| 것 | 어디서 |
|---|---|
| 장비의 `settings`와 역할의 `target`을 드라이버의 스키마(`ParamSchema`)에 대는 검사, 주소의 전송이 드라이버의 `transports`에 있는지 | `hbs_plan`(계약 25 넓힘, S3-C4 p). 규칙: 스키마의 `default`가 빠진 설정을 채우고, `default`가 없는 키는 꼭 있어야 하며, 전송이 `transports`에 없으면 거부한다(판정 6절의 4). `hbs_bench`는 `hbs_catalog`의 타입 낱말 문법에 닿지 못하고 그 문법을 옮겨 쓰면 중복이다. 거부는 `hbs_plan`의 키별 상태로 보인다 |
| USB 식별 주소를 COM 번호로 푸는 일 | 4단계(장치 열거, OD-38) |
| 호스트 이름 주소 | 4단계의 물음(이름 붙은 한계): 이름과 수 주소가 한 장비의 두 키가 되지 않게 하는 규칙이 필요하다 |
| IPv6 주소 | 3단계 계획은 IPv4다. 받으려면 정규형(RFC 5952의 꼴)이 필요하다 |
| 적합성 세션의 터널 주소 | 벤치 파일의 꼴이 아니다(계약 33b·32b, OD-69) |
| `ReportedIdentity`를 짓는 꼴, 신원 상태가 무장에 갖는 뜻 | 계약 32a(S3-C1b e) |
| 잠금의 키를 고르는 규칙, 키의 타입, 잠금의 수명 | 계약 51(S3-C1 g, S3-N3, OD-88) |
| 정격 하한 아래 값의 거부 | 가드(계약 32a, S3-N2), 계획(S3-C4 p) |
| 형식 선언과 내용의 대조, `format_unknown`, 적재기가 형식을 넘기는 일 | `hbs_files::image_segments`, `hbs_cli` 적재기(S3-CS) |

### 31.9 계획의 글자보다 더 정한 것 (S3-CB)

주도 세션이 수락할 때 본다.

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | 이름: `TransportAddress`(`read`, `normal_form`), `AddressProblem`과 갈래 열하나, `ReportedIdentity`, `IdentityState`, `IdentityGap`, `identity_state`, `ImageFormat`(`parse`, `as_str`), `EffectiveLimit::rating_min` | 계획이 정한 이름은 `min_from`뿐이다. 부록 1 1.3절은 주소 타입을 `hbs_bench::TransportAddress`(가칭)로 적었다 |
| 2 | COM 번호는 1~4096이다 | OD-38은 꼴 `COMn`만 말한다. 4096은 Windows SDK 10.0.22621.0 `um/msports.h:101`의 `COMDB_MAX_PORTS_ARBITRATED`다(판정 9절에서 확인). 0번 포트는 없다 |
| 3 | 포트는 1~65535다 | TCP 포트 0은 연결의 대상이 아니다 |
| 4 | 정규형의 철자: `tcp:<a>.<b>.<c>.<d>:<포트>`, `serial:COM<n>`. 수는 앞의 0 없는 십진수, `COM`은 대문자, 앞머리 없음, 전송 낱말이 머리 | 계획: "정규화는 대소문자와 `\\.\` 앞머리를 같게". 수용: "앞의 0이 다른 번호" |
| 5 | 전송 낱말은 `tcp`, `serial`을 이 대소문자로만 받는다 | 계획은 COM 이름의 대소문자만 말한다. 거부 쪽이라 한 장비의 두 키가 생기지 않는다 |
| 6 | IPv4 조각의 앞의 0(`192.0.2.010`)은 거부한다(`Ipv4Form`). 앞의 0은 COM 번호와 포트에서만 같게 읽는다 | 수용 "앞의 0이 다른 번호"를 COM 번호와 포트의 것으로 읽었다. IPv4 조각의 `010`은 8진수로 읽는 구현이 있어 한 글이 두 주소를 뜻한다. 거부는 키를 짓지 않으므로 두 장비가 한 키가 되지 않는다 |
| 7 | 거부의 차례: 전송, 꼴, 호스트, 포트. 처음 것 하나를 답한다 | 계획: "이유와 함께 거부" |
| 8 | 시리얼 나머지가 `usb=`(이 대소문자)로 시작하면 `UsbIdentity`이고, 다른 대소문자(`USB=`)는 `SerialForm`이다 | 설계 14장 `desk3`의 철자. 둘 다 거부다 |
| 9 | 대괄호 안의 호스트는 `Ipv6Host`, 대괄호 밖의 호스트에 `:`가 또 있으면 `TcpForm`, 이름의 문자(ASCII 글자, 숫자, `-`, `.`) 밖이면 `HostForm` | RFC 3986 3.2.2절: 포트 앞의 IPv6 주소는 대괄호 안에 쓴다 |
| 10 | 신원: `expect`가 비면 드라이버가 `NoQuery`여도 `NotDeclared`다(규칙 1이 2보다 먼저) | 판정 6절의 4는 "`expect`가 선언되지 않으면 확인하지 않음"과 "`identify = "none"`이면 확인할 수 없음"을 따로 말한다. 견줄 것이 선언되지 않았으면 확인하지 못한 것도 없다 |
| 11 | 신원: 보고에 한 키가 둘 이상이면 `Repeated`(불일치)다. 두 글이 같아도 그렇다 | 판정 6절의 4: 일치는 키가 모두 있고 바이트로 같을 때만. 둘 가운데 고르지 않는다(FB-8) |
| 12 | 신원: 보고가 없거나(`Absent`) 읽지 못했으면(`Unreadable`) 선언된 키가 모두 `Missing`이고 불일치다. 원문은 `Unreadable::raw`에 남는다 | 판정 6절의 4: "키가 빠지면 불일치". AGENTS 2절의 2 |
| 13 | `ReportedIdentity`의 네 갈래 | S3-C 계획 4절 계약 32a의 "더한 것" 7: 꼴은 32a가 정한다. 이 크레이트는 받는 자리만 둔다 |
| 14 | `EffectiveLimit::rating_min`을 더했다 | 판정 6절의 4: "묶음의 하한이 더 커서 이겨도 정격의 하한은 호출자가 볼 수 있어야 한다". `hbs_engine::guard::limit_of`는 intersect를 부를 때 정격을 가지고 있다. 교집합을 받는 Effective 값에서 정격의 원래 하한을 버리지 않도록 별도로 보존한다. 하한 아래 거부는 S3-N2 몫이다 |
| 15 | 두 최소가 같으면 `min_from`은 `Rating`이고 `min`의 철자는 묶음의 것이다 | 판정 6절의 4. 30절의 16(같은 최소는 묶음의 철자)과 W-1 |
| 16 | 형식 키 `format`과 낱말 `elf`, `ihex`, `binary` | OD-34: "이진을 선언". 낱말은 GNU objcopy의 대상 이름(`ihex`, `binary`)을 따랐다. 넷 다 `tools\policy\wire-fields.txt`와 `wire-keys.txt`에 없다 |
| 17 | 모르는 형식 낱말은 새 종류가 아니라 `word-unknown`이다 | 24절의 닫힌 낱말과 같은 종류다. 종류는 37개 그대로다 |

### 31.10 시험

- `tests/addresses`: 31.2절의 받는 꼴과 거부의 행마다, 거부의 차례, 같은 장비의 글과 다른 장비의 글, `desk3`의 복호와 다섯 주소. 속성: 아무 글에도 panic 없음과 같은 답, 읽힌 값의 정규형을 다시 읽음, 값의 같음과 정규형의 같음, COM 이름의 모든 철자, 포트의 앞의 0. `src/address.rs`의 단위 시험: 십진수 읽기의 포화와 IPv4 조각.
- `tests/identities`: 31.3절 사례 표의 행마다, `desk3`의 `psu1`과 `relay1`. 속성: panic 없음, 같은 답, `Matched`이면 선언된 키가 모두 한 번 바이트로 같고 `Mismatched`의 틈은 선언된 키 수 이하다.
- `tests/ratings`: 31.4절의 표와 `min_from`의 불변식(`min`이 없을 때만 없다, `Limit`은 정격의 최소가 작거나 없을 때만). 21절의 기존 시험은 새 멤버를 적은 것 말고 그대로다.
- `tests/profile_keys`: 31.5절의 세 낱말, 선언 없음, 거부. `tests/chains`: `extends`에서 형식 선언이 `[image]`와 함께 바뀌거나 물려받아진다. `tests/fingerprints`: 형식이 지문에 들지 않는다. `tests/surface`: 새 타입의 trait과 새 멤버가 공개다. `tests/properties`: 생성하는 낱말에 `format`, `elf`, `binary`를 더했다.

## 32. 기술 파일과 템플릿 언어 (계약 35, S3-C3a d)

설계 4장·14장, ADR 0032 O·P, S3-C 판정 4.7·24.9·24.10·29의 읽기다. 모델과 TOML 복호, 템플릿 문법은 이 순수 크레이트에 있다. 파일 읽기는 `hbs_files`, 타입 검사는 `hbs_plan`, 바이트 실행·프레이밍은 `hbs_driver_std`다. `hbs_sim`과 `hbs_simhost`는 아래 두 모듈의 타입·함수·fixture를 부르지 않는다. 적합성 상대가 템플릿을 공유하는 한계는 `conformance.md`가 정한다.

### 32.1 공개 표면과 현재 단계

`hbs_bench::descriptor`는 다음 공개 plain-data 타입을 가진다. 모두 `Clone, Debug, PartialEq, Eq`다. 범위는 `hbs_text::ByteRange`, 이름은 `hbs_schema::Name`, 시간은 `Nanos`다.

| 타입 | 멤버/갈래 |
|---|---|
| `Descriptor` | `range`, `framing`, 선택 `channels`, 선택 `transport`, `settings`, `target`, `open_effects`, `identify`, `verbs`, `readings`, 선택 `safe`, 선택 `kick`, 선택 `health`, `streams`, `vendor`, 선택 `sim` |
| `Framing` | `range`, `kind`, 선택 `terminator`, `reply_timeout`, 선택 `command_interval`, `opc`, 선택 `error_drain`, 선택 `checksum` |
| `FramingKind` | `Ascii`, `Scpi`, `HexFrame`, `ModbusRtu`, `ModbusTcp`(32.5.1) |
| `Checksum` | `Sum8`, `Xor8`, `Crc16Modbus` |
| `Channels` | `first`, `count`: 범위를 가진 u32 |
| `TransportSettings` | 범위를 가진 `kind`, `(Name, SettingAtom)` 값 목록 |
| `SettingAtom` | `Text`, `Integer(i128)`, `Bool` |
| `OpenEffect` | `ControlLines`, `Bytes`, `Reset` |
| `IdentifyDecl` | `None { range }`, `Query(Exchange)` |
| `Exchange` | `query`, `reply`, `map: Vec<WordMap>` |
| `WordMap` | 범위를 가진 `written`, `value`: 글 |
| `VerbTemplate` | 범위를 가진 `name`, `send`, 선택 `reply`, `map` |
| `ReadingTemplate` | 범위를 가진 `name`, `exchange` |
| `SafeTemplate` | `send`: 일치 검사에만 쓰는 템플릿 |
| `HealthTemplate` | `exchange` |
| `StreamTemplate` | 범위를 가진 `name`, `start`, `stop`, `reply`, `map` |
| `VendorVerb` | 범위를 가진 `vendor`, `action: VerbTemplate`, `params: Vec<ParamSchema>` |
| `SimTable` | `per_channel`, 범위를 가진 `state` 이름/값 목록, `rules` |
| `SimRule` | `request`, 범위를 가진 `set` 이름/값 목록, 선택 `reply`, `map` |

`descriptor::decode_descriptor(&Tree, &UnitTable) -> Decoded<Descriptor>`는 S3-N5d에서 구현됐다. 아래 구조·템플릿 규칙을 검사하고 오류가 하나라도 있으면 `value: None`이다. `Descriptor`를 손으로 만든 것이 유효함을 보장하지 않는다.

`hbs_bench::template`의 공개 표면:

```rust
pub struct Template { pub text: String, pub range: ByteRange,
    pub parts: Vec<Spanned<TemplatePart>> }
pub enum TemplatePart { Literal(String), Placeholder { name: Name, format: ValueFormat } }
pub enum ValueFormat { Natural, Decimal { precision: u8, unit: Unit, register: Option<Register> },
    Hex { width: u8 }, Integer { layout: RegisterLayout }, Word }    // Integer: 32.3.1
pub struct Register { pub layout: RegisterLayout, pub step: Decimal } // 32.3.1
pub struct RegisterLayout { pub width: RegisterWidth, pub signed: bool,
    pub byte_order: Option<Order>, pub word_order: Option<Order> }   // consistent(): 32.3.1
pub enum RegisterWidth { Bits8, Bits16, Bits32, Bits64 }              // bytes(): 1, 2, 4, 8
pub enum Order { MostSignificantFirst, LeastSignificantFirst }
pub enum TemplateContext { Send, Reply, SimRequest, SimReply }
pub fn parse_template(text: &str, range: ByteRange, context: TemplateContext, units: &UnitTable)
    -> Decoded<Template>;
```

`parse_template`도 S3-N5d에서 구현됐다. 해석한 글·지역 범위·형식을 보존하며 오류는 받은 원본 `range` 전체에 붙인다. 실행 함수는 이 크레이트에 없다. 두 모듈과 그 하위 모듈의 경로가 ADR 0032 O의 api 금지 대상이다.

### 32.2 키 표

기술 파일은 TOML 1.0이다. 별도의 `schema` 키는 없다. 파일 형식의 판은 계약 35이고, 말뭉치는 주석 `# hbs-descriptor 1`로 판을 이름 짓는다. 설계 14장의 기존 주석도 유효하다. 모르는 키는 모든 표에서 진단이다. 같은 TOML 키가 두 번이면 `hbs_files::TomlError::Syntax`이며 이 복호기를 부르지 않는다. 서로 다른 키의 선언도 임의로 덮어쓰지 않는다.

| 자리 | 받는 키와 뜻 |
|---|---|
| 루트 | 필수 `framing`, `identify`; 선택 `channels`, `transport`, `settings`, `target`, `open_effects`, `verb`, `reading`, `safe`, `kick`, `health`, `stream`, `sim` |
| `framing` | 필수 `kind`, `reply_timeout`; 줄 종류에는 필수 `terminator`; 선택 `command_interval`, `opc`, `error_drain`, `checksum` |
| `channels` | 필수 정수 `first`, `count`; first ≥ 0, count는 1부터 장비당 1,024개(`MAX_CHANNELS`)까지, 끝 제외 경계 `first + count`는 u32 안(`MAX - 1, 1`은 허용하고 `MAX, 1`은 넘침 진단). 수백 채널인 매트릭스와 멀티플렉서를 담으면서 열기 답의 이름 목록을 256 KiB RPC 줄 안에 둔다. 없으면 채널 수를 채우지 않는다 |
| `transport` | 필수 `kind`(`tcp` 또는 `serial`); serial의 명시한 상수 `baud`, `data_bits`, `parity`, `stop_bits`, `flow`, `dtr`, `rts`. tcp에는 상수가 없다 |
| `settings.<키>`, `target.<키>` | `type` 필수, `range`·`default` 선택: 기존 `ParamSchema`와 같은 글 문법. 타입 낱말 해석은 catalog 한 벌을 plan이 부른다 |
| `open_effects` | `control_lines`, `bytes`, `reset`의 중복 없는 배열. 생략은 빈 선언 목록이며 물리적으로 부작용이 없다는 보증이 아니다 |
| `identify` | 글 `"none"` 또는 `query`, `reply`, 선택 `map` 표. 생략은 오류. 질의가 없음을 임의로 채우지 않는다 |
| `verb.<동작>` | 필수 `send`, 선택 `reply`, `map`. `map`은 reply가 있을 때만 허용 |
| `reading.<읽기>` | 필수 `query`, `reply`, 선택 `map` |
| `safe` | `send` 하나만 허용, 선택 표. 동작을 고르는 `target` 키는 없다(32.4) |
| `kick` | `send` 하나. watchdog의 유지 동작만 선언한다. 답을 기다리지 않는다 |
| `health` | `query`, `reply`, 필수 `map`. reply의 `status` 하나를 map이 `healthy` 또는 `unhealthy`로 옮긴다. map은 비지 않고 healthy인 글이 하나 이상이어야 한다. 같은 글의 중복은 진단이며 서로 다른 글이 같은 결과로 가는 것은 허용한다. map에 없는 답·읽지 못한 답·기한 넘김은 `unknown`이다. 모든 결과의 detail에 원문을 남긴다(판정 35) |
| `stream.<이름>` | 필수 `start`, `stop`, `reply`, 선택 `map`. ASCII/SCPI 줄 프레이밍만 허용. 이름은 선언된 스트림 또는 `class = "event"`인 읽기다. 사건 읽기는 그 읽기의 인자·필드·그룹으로 검사한다. 레벨 읽기는 구독으로 바꾸지 않는다 |
| `verb.<벤더>.<동작>` | 일반 verb의 키와 선택 `params.<키>`(`ParamSchema`). 벤더 이름은 선언한 팩 id의 첫 조각과 같아야 한다 |
| `sim` | 선택 `per_channel`(없으면 false), 필수 `state`, 그 밖의 키는 인용한 요청 템플릿 |
| `sim.state` | 이름 → 글/정수/bool 초기 값. 선언하지 않은 변수를 만들지 않는다 |
| `sim."<요청>"` | 선택 `set`, `reply`, `reply_cases`, `map`; set은 선언된 상태 이름 → 같은 종류의 값 또는 명시한 `{ capture = "요청 자리 이름" }`. 최소 set/reply/reply_cases 하나. reply_cases는 reply/map과 함께 쓸 수 없음 |

`transport`가 없는 것은 전송을 선택하지 않았다는 뜻이다. 매니페스트의 `transports`가 허용 집합이고 열린 주소가 실제 전송을 정한다. transport.kind를 썼다면 둘과 맞아야 한다. 전송 상수와 settings 스키마에서 같은 키를 중복 공급하지 않는다. 모든 serial 설정은 상수 또는 명시한 설정/기본값으로 갖춰진 뒤 `hbs_transport`의 표에 검사한다. 숨은 속도·패리티·DTR·RTS 기본값은 없다.

기술 파일 드라이버의 `open_effects`, `identify`, `settings`, `target` 선언 주인은 기술 파일이다. 매니페스트에도 해당 키가 있으면 어느 쪽도 우선하지 않고 `key-conflict`다. 기술 파일에서 스키마를 선언하지 않은 키를 bench가 주면 plan의 `UnknownKey`다. 레지스트리의 요약을 채우는 적재기는 S3-N9d와 같은 물결이다(판정 24.10).

전송 필드 이름인 `ratings`, `endpoints`, `stored`를 기술 파일 키로 쓰지 않는다. 원문은 모델의 범위와 읽은 파일에 남긴다. 묶음과 겹치는 일반 낱말(`kind`, `query`, `reply`, `send`, `map`, `state`, `status`, `channel`, `params`, `target`, `settings`, `identify`, `open_effects`, `name`, `type`, `default`, `range`, `count`, `first`)은 별도 파일 형식의 키이며 wire 코덱을 이곳으로 옮기지 않는다.

### 32.3 템플릿 문법과 위치

고정 글과 `{이름}`이 이어진다. 이름은 `Name` 문법이고 점 경로·표현식·코드는 없다. `{{`와 `}}`는 고정 중괄호 한 개, 홀로 열린/닫힌 괄호는 `template-syntax`다. 정규식 엔진은 없다. 형식 지정은 `{이름:dec(자릿수,단위)}`, `{이름:hex(폭)}`, `{이름:word}`, 바이너리 프레임의 `{이름:reg(...)}`(32.3.1: 배율이 있으면 양, 없으면 정수)다. 자릿수는 0~9, 폭은 짝수 2~16이며 앞의 0 없는 십진수다. 단위는 주어진 `UnitTable`에서 찾는다. 명시한 형식이 없으면 Natural로 남겨 타입 검사에 넘긴다.

- `dec(3,V)`는 선언된 양을 V로 정확히 환산하고 소수 셋으로 적는다. 단위 표의 배율만 쓰며 새로운 배율을 만들지 않는다. 정확히 표현할 수 없으면 보내기 전에 거부한다(반올림·잘라내기 없음). 응답은 그 단위의 양이다.
- `hex(4)`는 부호 없는 값의 16진 숫자 넷이다. 소문자로 보내고 응답의 양쪽 대소문자를 받는다. 폭을 넘는 값은 거부한다. hex 프레임에서는 숫자 둘당 바이트 하나, 높은 바이트부터다.
- Natural은 int의 부호 있는 십진수, bool의 `true`/`false`, enum의 선언 낱말, text의 그대로 글이다. 양은 명시한 단위를 가진 decimal 형식을 요구한다. bytes/address는 고정 폭 hex를 요구한다. 경로·이미지·role·unit 값은 바이트 템플릿 인자가 아니다.
- word의 `map`은 원시 응답 낱말 → 선언 낱말이다. 한 개의 word/enum 자리에서만 허용하고 양쪽 값이 각각 유일해야 한다. health의 map만은 판정 35대로 다른 원시 글이 같은 healthy/unhealthy 결과로 갈 수 있다. 역방향인 sim reply map은 상태 낱말 → 원시 응답 낱말이다. 없는 낱말은 원문을 가진 실패이며 그대로 통과시키지 않는다.
- C3b e의 바이너리 템플릿 보완: reply의 enum은 `hex(폭)`과 명시한 map을 함께 쓸 수 있다. map의 원시 값은 그 폭의 16진 숫자이며 대소문자를 접은 뒤에도 유일해야 한다. map 없이 enum을 정수 순서로 바꾸지 않는다. sim reply의 글 상태도 hex와 역 map으로 명시한 바이트를 낼 수 있다. 이때 map의 출력 값이 같은 폭의 hex여야 한다. 숫자/bytes/address의 기존 hex 규칙은 그대로다.
- Send 자리: 채널 있는 장비의 `channel`, 명시한 target 스키마의 키, 해당 동작/질의의 타입 인자만 받는다. 같은 이름이 두 출처에 있으면 진단이며 우선순위로 선택하지 않는다. 설정은 템플릿으로 끼우지 않고 전송 설정에만 쓴다. identify·health·kick은 장비 단위여서 target만 받으며 channel 자리는 reply 안에 있어도 복호 진단이다(판정 36).
- Reply 자리: 해당 동작의 출력이나 읽기의 필드만 받는다. 한 값인 읽기는 읽기 이름을 필드 이름으로 쓴다(relay의 `{state}`). identify는 선언한 신원 필드 이름을 캡처하고 값은 원문 글이다. health는 위 표의 status다. sim 요청은 채널/target/요청 인자, sim reply는 선언한 상태와 그 요청이 캡처한 값만 받는다.
- 응답은 전체가 맞아야 한다. 앞뒤 고정 글, 필드의 타입과 map을 모두 검사한다. 가변 길이 두 캡처는 사이에 비어 있지 않은 고정 구분자가 있어야 하며, 그 구분자가 캡처 안에 다시 나타나 둘 이상으로 해석되면 실패다. 동일 이름의 반복은 같은 값이어야 한다. 맞지 않은 바이트를 버려 다음 응답을 맞추지 않는다.

`Template::range`는 원본 TOML 값 토큰 전체(따옴표 포함)다. `text`는 TOML 탈출을 해석한 글, parts의 범위는 이 글의 UTF-8 바이트 오프셋이다. 원본에 `\n` 같은 탈출이 있으므로 지역 범위를 원본 범위에 단순 덧셈하지 않는다. 진단은 토큰 전체를 가리키고 지역 위치는 설명에 덧붙일 수 있다. 빠른 수정은 원본 토큰을 다시 읽어야 한다. sim의 요청 키 템플릿은 그 인용 키 전체가 원본 범위다.

상수 `MAX_TEMPLATES = 256`, `MAX_PLACEHOLDERS = 64`, `MAX_TEMPLATE_BYTES = 4096`: 파일의 모든 query/send/reply/start/stop와 sim 요청을 합쳐 세며, safe의 일치 선언도 하나다. 각 템플릿의 해석한 글 바이트와 자리 수를 먼저 제한한다. 과도한 할당/맞춤 경우를 제한하면서 수십 채널의 명령 집합을 담는 코드 상수다. 파일 바이트 한도와 별개이며 `hbs_files.md` 35·40절을 따른다.

#### 32.3.1 레지스터 형식 `reg` (FX-FMT, 판정 99의 GEN-R-13)

바이너리 프레임(`hex`, `modbus_rtu`, `modbus_tcp`)의 자리는 `{이름:reg(형,[바이트 차례,][워드 차례,]배율)}`로 선언된 양을 고정 폭 정수 하나로 싣는다. 선언형 지정의 넓힘이며 식·함수·산술은 없다(설계 13장). 인자는 쉼표로만 나누고 둘레에 공백이 없으며(`dec`와 같다), 차례는 형, 바이트 차례, 워드 차례, 배율로 고정이다. 폭이 요구하는 인자는 모두 쓰고 그 밖의 인자는 쓰지 않는다. 기본값은 없다. 배율을 쓰지 않은 꼴은 양이 아니라 정수다(32.3.1.1, FX-CONF).

| 인자 | 받는 글 | 뜻 |
|---|---|---|
| 형 | `u8`, `s8`, `u16`, `s16`, `u32`, `s32`, `u64`, `s64` | 폭(비트)과 부호. `s`는 2의 보수, `u`는 부호 없음 |
| 바이트 차례 | `msb_first`, `lsb_first` | 16비트 워드 하나의 두 바이트 가운데 높은 쪽 또는 낮은 쪽이 먼저. 16비트 이상에 필수, 8비트에는 없다 |
| 워드 차례 | `msw_first`, `lsw_first` | 32·64비트 값의 16비트 워드 가운데 높은 쪽 또는 낮은 쪽이 먼저. 32·64비트에 필수, 그 밖에는 없다 |
| 배율 | 양의 글(`0.01 V`, `10 mV`) | 한 단위(count)가 그 단위로 얼마인지. `Quantity::parse`로 단위 표의 단위와 정확한 십진수를 읽고, 0보다 커야 한다 |

- 모델은 `ValueFormat::Decimal { precision, unit, register: Some(Register) }`다. `unit`은 배율의 단위, `register.step`은 배율의 수, `register.layout`은 폭·부호·두 차례, `precision`은 배율의 소수 자릿수(받은 값의 자릿수)다. `register: None`은 기존 `dec`다. 그래서 호스트 타입 검사(`hbs_plan`)는 기존 `Decimal` 규칙 그대로 같은 차원의 양 자리에만 맞춘다. 정수·enum·bytes 자리의 `reg`는 binding 층의 template-type(형식이 그 값을 받지 않음)이다(시험: `hbs_plan` `descriptor_contract::registers`, `hbs_cli` `fx_conf`).
- 보내기: 값을 배율의 단위로 정확히 바꾸고(`Quantity::convert`) 배율로 나눈 몫이 정수여야 한다. 그 정수가 형의 범위(`s16`이면 −32768..32767) 밖이어도 거부한다. 둘 다 보내기 전이며 반올림·잘라내기·감싸기는 없다(`dec`와 같다). 정수를 높은 바이트부터 쓴 뒤 `lsw_first`면 16비트 워드의 차례를 뒤집고, `lsb_first`면 각 워드의 두 바이트를 바꾼다. 예: `reg(s32,msb_first,lsw_first,0.1 A)`의 100000.0 A는 정수 1000000 = 0x000F4240이고 바이트는 `42 40 00 0f`다.
- 받기: 같은 배치를 거꾸로 풀어 정수를 얻고(`s`면 2의 보수), 값은 정수 × 배율이다. 배율의 단위로 된 정확한 십진 양이며 소수 자릿수는 배율의 것이다(`0.01 V`의 1234는 `12.34 V`). 폭이 다른 답은 원문과 함께 실패다.
- 자리는 고정 폭이므로 Reply·SimRequest에서 다른 캡처와 구분자 없이 이웃할 수 있다. 양이므로 map을 붙일 수 없다(template-type). 줄 프레이밍(`ascii`, `scpi`, `slcan`)의 `reg`는 template-type이다.
- 진단은 모두 받은 토큰 전체 범위의 error 하나다(32.6의 규칙).

| 선언 | 종류 |
|---|---|
| 배율이 없음 | 순수 층에서는 정수 레지스터(32.3.1.1)다. 양 자리에 쓰면 binding 층의 template-type이다(FX-CONF 전에는 key-missing) |
| 16비트 이상에 바이트 차례가 없음, 32·64비트에 워드 차례가 없음 | key-missing |
| 8·16비트에 워드 차례, 8비트에 바이트 차례(폭과 워드 수가 맞지 않음) | key-conflict |
| 단위 없는 배율(`100`), 배율의 단위 뒤의 글, 인자의 차례나 반복, 빈 인자 | template-syntax |
| 0 이하의 배율 | value-out-of-range |
| 모르는 형·차례 낱말, 단위 표에 없는 단위, 닫히지 않은 괄호 | word-unknown |

손 기준은 `fixtures/s9/register/formats.cases`(받는 꼴과 진단, 이 크레이트의 시험. FX-CONF에서 판 2), `values.cases`(보내기·받기 바이트와 거부, `hbs_driver_std`의 시험)다. 부동소수점(IEEE 754)과 BCD 레지스터는 없다.

##### 32.3.1.1 정수 레지스터 (FX-CONF, FX-FMT의 요청 2)

배율을 쓰지 않은 `{이름:reg(형,[바이트 차례,][워드 차례])}`는 int 값을 고정 폭 정수 하나로 싣는다. 형·차례의 낱말과 차례 규칙, 폭이 요구하는 차례의 필수·금지와 그 진단은 위와 같다(`reg(s16)`은 key-missing, `reg(u8,lsb_first)`는 key-conflict). 정수 자체가 count이고 배율·단위·산술은 없다.

- 모델은 `ValueFormat::Integer { layout: RegisterLayout }`다. `RegisterLayout::consistent()`는 폭이 요구하는 차례만 있는지(16비트부터 바이트 차례, 32비트부터 워드 차례)를 본다. 손으로 지은 값은 있다는 것만으로 유효하지 않다.
- 순수 층은 자리의 타입을 모르므로 배율 유무로 양과 정수를 가를 뿐이다. 어느 자리가 어느 쪽을 받는지는 binding 층(`hbs_plan` 19.3.1)이 본다: 정수 레지스터는 int만 받고 양·enum·bytes·address·bool·text 자리에서는 template-type이다. 배율 있는 레지스터는 같은 차원의 양만 받는다.
- 보내기는 정수를 형의 범위(`s16`이면 −32768..32767, `u64`이면 0..18446744073709551615) 안에서 위의 차례로 쓴다. 범위 밖은 보내기 전에 거부하며 감싸거나 깎지 않는다. 받기는 같은 배치를 풀고 `s`면 2의 보수로 읽는다. 폭이 다른 답은 원문과 함께 실패다. `hex(폭)`은 그대로 부호 없는 높은 바이트부터다.
- 고정 폭이라 Reply·SimRequest에서 구분자 없이 이웃할 수 있다. map은 붙지 않는다(template-type). 줄 프레이밍에서는 template-type이다.
- sim reply에서 정수 레지스터는 int 상태를 그 count로 쓰고, text 상태는 요청이 캡처한 토큰 그대로 쓴다. 배율 있는 레지스터는 text 상태(캡처한 토큰)만 쓴다. 적합성 상대가 그 철자를 독립으로 짓는다(`hbs_link.md` 「적합성 상대의 Modbus TCP와 레지스터」).
- 손 기준은 `fixtures/s9/register/formats.cases`의 `int` 줄과 `integers.cases`(보내기·받기 바이트, 범위 밖 거부, 폭이 다른 답)다. 이 크레이트, `hbs_driver_std`, `hbs_link`의 시험이 같은 손 값을 읽는다.

### 32.4 안전 요청: 타입이 동작을 정한다

S3-C 판정 29의 확정 규칙이다. 위치가 있는 타입은 역할의 안전 위치에 있는 `[safe.position.<낱말>].verb`, 고정 상태 타입은 safe의 verb를 고른다. 그 동작의 **`[verb.<동작>].send`**가 안전 요청의 바이트다. relay@1의 open 위치는 verb.open, closed 위치는 verb.close를 사용한다. `reach: None` 위치에는 요청 바이트가 없다. 기술 파일의 safe 표로 이를 대신하지 않는다.

기술 파일은 역할의 위치 선택을 모르므로 타입이 선언한 **모든 위치의 안전 동작**을 제공해야 한다. 하나라도 없으면 호스트의 복호 파이프라인에서 `safe-verb-missing` 진단으로 거부한다. 순수 descriptor 복호기는 타입을 모르며, 타입을 함께 가진 `hbs_plan::validate_descriptor`가 이 binding 진단을 낸다. 화면의 검사 단계와 진단의 Layer는 별개다.

`[safe]`는 생략할 수 있다. 있으면 send의 TOML 해석 후 UTF-8 바이트가 위 안전 동작 중 하나의 send 글과 정확히 같아야 한다. 공백·탈출 해석 뒤 글을 더 정규화하지 않고 템플릿의 의미상 동치로 넓히지 않는다. 어느 것과도 같지 않으면 `safe-send-mismatch`다. 안전 동작이 없는 타입에 safe를 쓰는 것도 불일치다. 여러 구현 타입을 가진 기술 파일에서는 모든 타입의 안전 동작의 합집합에 대고 검사한다. 빠진 안전 동작이 있는 경우에는 누락 진단을 먼저 내며 그에 따른 불일치를 중복 보고하지 않는다.

설계 14장과 s2 relay8의 safe send는 verb.open의 send와 같다. 따라서 두 안전 위치를 모두 제공하면서 기존 바이트 그대로 진단 없이 읽힌다. target 키나 설계 14장의 안전 관련 수정 후보는 없다. 새 s3 기술 파일에는 safe를 생략할 수 있다.

### 32.5 프레이밍과 sim

`kind`는 `ascii`, `scpi`, `hex`, `modbus_rtu`, `modbus_tcp`(32.5.1)다. HID/SLCAN은 4단계이며 이 판에서는 `word-unknown`이다. `reply_timeout`은 양수 duration, `command_interval`은 0 이상 duration이다. 줄의 terminator는 빈 글이 아닌 ASCII 1~8바이트다. 줄 본문과 끼울 text에 terminator/CR/LF가 있으면 보내기 전에 거부해 명령을 추가할 수 없게 한다. 명령 간격은 선언한 최소 간격이며 호출의 절대 기한을 늘리지 않는다.

ASCII/SCPI는 템플릿 본문 뒤에 terminator를 정확히 한 번 붙인다. 응답에서는 끝 terminator 한 번만 벗긴다. SCPI의 선택 `opc = true`는 동작의 응답 뒤 `*OPC?` 질의와 `1` 답을 요구한다. 없음은 false이며 ASCII에서 opc를 쓰면 key-conflict다. 선택 `error_drain = { query, reply }`는 동작 전 한 번 하는 명시한 오류 확인 질의다. reply는 오류가 없음을 뜻하는 고정 글이어야 하고, 다른 응답이면 원문과 함께 그 호출을 거부한다. 반복해서 비우거나 초기화 명령을 만들지 않는다. 이 두 보조 교환도 같은 절대 기한 안이며 열기 때에는 수행하지 않는다.

hex는 공백으로 나눈 16진 바이트와 고정 폭 hex 자리만 받는다. terminator/opc/error_drain은 허용하지 않는다. checksum은 선택 `sum8`(합의 하위 8비트), `xor8`(모든 바이트 XOR), `crc16_modbus`다. 마지막에 붙이고 응답에서도 검증한다. 앞선 페이로드 전체를 계산하며 checksum 자체는 빼고, 길이는 reply 템플릿으로 결정한다. 틀리거나 짧거나 긴 응답은 원문과 함께 실패다.

modbus_rtu는 벤치 장비의 `unit`, 곧 `device.open.unit`(1~247) 하나를 주소 바이트로, send의 hex 본문을 PDU로 두고 CRC를 붙인다. unit이 없거나 0·예약 주소이면 열기 전에 거부하며 기본값은 없다. target에 unit을 선언하거나 전달하면 두 주소 원천이므로 거부하고 벤치 파일의 그 장비에 unit을 적으라고 알린다(판정 34, target 선언의 진단은 key-conflict). 잠금 키는 unit을 빼고 정규형 포트 주소만 쓴다. CRC 변형은 **MODBUS over Serial Line V1.02, 2.5.1.2 및 6.2.2**다: 초기 FFFF, 오른쪽 이동 다항식 A001, 최종 XOR 없음, 낮은 CRC 바이트 먼저. 요청/응답의 주소·기능·CRC를 검사하며 예외 응답은 장비의 거부다. 다른 checksum/terminator/stream 선언은 key-conflict다. [공개 규격](https://www.modbus.org/file/secure/modbusoverserial.pdf)만 근거로 썼고 드라이버 코드는 가져오지 않았다. RTU의 간격도 같은 규격 2.5.1.1이며 실제 장비의 시간 보장은 아직 미검증이다.

sim은 적합성 바이트 상대의 유일한 상태 선언이다. per_channel이면 선언한 채널마다 초기 상태를 복사하고 다른 채널 상태를 섞지 않는다. 요청 템플릿을 전체로 맞춘 뒤 set을 동시에 반영하고 반영된 상태로 reply를 만든다. 여러 규칙에 맞으면 모호성 실패이며 첫 규칙을 고르지 않는다. 없는 상태나 map 낱말, 맞지 않는 요청은 원문과 함께 실패다. 상태와 동작의 이름에서 뜻을 읽지 않는다. 이것은 DUT 쌍둥이가 아니며 벤더 동작의 시뮬레이션을 가능하다고 만들지 않는다.

C3b e의 작은 계약 보완: SCPI 전원의 `[sim]`이 요청 값을 기억하고 출력 상태에 따른 읽기 값을 낼 수 있도록 다음 두 선언을 더한다. 임의 표현식이나 명령 실행은 없다.

- `set = { v = { capture = "requested_v" } }`: 이 요청에 선언한 캡처를 명시한 상태에 저장한다. `SimRule.captures`가 literal set과 구별하여 보존한다. 글 상태에는 **받은 토큰 그대로**(단위/의미 변환 없음), 정수/bool 상태에는 같은 선언 타입의 값만 저장한다. 없는 캡처/상태, 종류가 다른 대입은 진단이다. `set = { v = "{requested_v}" }`는 이전처럼 중괄호를 포함한 글 리터럴이다. literal set과 capture는 모두 맞춘 뒤 동시에 반영한다.
- `reply_cases = { state = "output_state", values = { on = "{v}", off = "0.000" } }`: `SimReplies`가 선언된 글 상태 이름과 각 글 값의 답 템플릿을 보존한다. set 뒤의 상태와 **정확히 일치하는** 가지 하나를 고른다. 현재 값의 가지가 없으면 상대 실패이며 기본 답을 만들지 않는다. reply/map과 함께 쓰지 못하고 각 가지는 기존 SimReply 문법·자리·한도를 따른다. 모든 가지를 템플릿 256개 상한에 포함한다. 가지 이름의 on/off에서 뜻을 읽지 않는다.

이 보완은 `templates/scpi_supply`, `templates/hex_relay`, `templates/modbus_relay`와 `hbs_cli/tests/conformance_data`가 데이터·진단·타입으로 확인한다. 실제 바이트 실행/독립 상대의 대입·분기는 N5c/N6c이며 기존 S2 기술 파일 바이트는 그대로다.

#### 32.5.1 Modbus TCP (FX-FMT, 판정 99의 GEN-R-13)

`modbus_tcp`는 send의 hex 본문을 PDU로 두고 MBAP 머리를 앞에 붙인다. 근거는 공개 규격 **MODBUS Messaging on TCP/IP Implementation Guide V1.0b 3.1.3**(MBAP 머리)과 **MODBUS Application Protocol V1.1b3 4.1**(PDU 253바이트), **7**(예외 응답)뿐이며 드라이버 코드는 가져오지 않았다.

- 머리는 7바이트이고 모두 big-endian이다: 트랜잭션 번호(2), 프로토콜 번호 0(2), 길이(2: 뒤따르는 유닛 번호와 PDU의 바이트 수), 유닛 번호(1). PDU는 1~253바이트이며 밖이면 보내기 전에 거부한다. checksum은 없다(전송이 무결성을 진다).
- 트랜잭션 번호는 열린 장비의 IO 소유자가 쓰기 직전에 매긴다. 장비에 닿았을 수 있는 쓰기(다 쓴 것, 일부 쓰거나 결과를 모르는 것)만 번호를 쓰고, 한 바이트도 쓰기 전에 끝난 요청(간격을 기다리는 동안의 기한·취소, 철회된 안전 전송, 쓰기 전 거부)은 번호를 쓰지 않는다. 그래서 장비가 받는 번호는 1부터 빈틈없이 하나씩 크고 0xFFFF 다음은 0이다. 쓴 번호는 다시 쓰지 않는다. `device.open` 답의 `sent`는 번호를 매긴 실제 바이트다.
- 유닛 번호는 벤치 장비의 `unit`(`device.open.unit`) 하나이며 0~255다. IP 주소로 부르는 서버는 흔히 255, 게이트웨이 뒤의 직렬 장비는 그 국번이다. 이 판단을 기본값으로 대신하지 않는다: 없거나 범위 밖이면 열기 전에 거부한다. target.unit은 두 원천이므로 RTU처럼 복호의 key-conflict이자 열기 거부다.
- 전송은 `tcp`뿐이다. `transport.kind`를 썼다면 `tcp`여야 하고(아니면 그 값의 key-conflict), 열 때의 주소도 tcp여야 한다. 적합성 터널은 다른 프레이밍과 같다.
- 답의 끝은 reply 템플릿이 아니라 머리의 길이가 정한다. 그래서 9바이트 예외 응답도 그 길이에서 끝난다. 길이가 2~254 밖이면 머리 6바이트를 받은 원문으로 실패하고 응답 대응을 잃은 것으로 남긴다. 트랜잭션·프로토콜·유닛 번호가 요청과 같고 길이가 프레임과 맞아야 한다. 기능 코드가 요청과 같으면 머리 뒤의 PDU를 reply 템플릿에 맞춘다(reply 템플릿은 RTU처럼 기능 코드부터 쓴다). 기능 코드에 0x80을 더한 코드와 예외 코드 하나는 장비의 거부이며 응답 대응은 그대로다.
- 트랜잭션 번호가 다른 답은 원문과 함께 실패(`outcome_unknown`)이고, 이 요청의 답이 뒤에 올 수 있으므로 응답 대응을 잃은 것으로 남긴다: 다음 정상 교환은 거부되고 close가 필요하며 안전 지령은 계속 쓴다(`hbs_driver_std.md` 5절). 맞지 않은 답을 버리고 다음 답을 기다리지 않는다.
- 모든 요청에 답이 온다. 그래서 답을 기다리지 않는 `kick`은 key-conflict, reply가 없는 verb(벤더 verb 포함)는 그 verb 표의 key-missing이다. reply가 잘못 쓰였으면 그 템플릿의 진단만 둔다. terminator·opc·error_drain·checksum과 stream은 key-conflict다.
- 손 기준: `fixtures/s9/register/mbap.cases`(프레임과 거부), `session.lines`, `replies.lines`와 `pack/`(127.0.0.1 루프백 상대와의 실제 교환). 실제 장비, 게이트웨이, 바깥 네트워크와의 동작은 미검증이다.
- 적합성(FX-CONF): `hbs pack test`의 바이트 상대(`hbs_link`)가 MBAP 머리와 트랜잭션 번호, 유닛, `reg` 자리를 독립으로 읽고 쓴다(`hbs_link.md` 「적합성 상대의 Modbus TCP와 레지스터」). `pack/`에는 그 상대의 `[sim]`을 더했고(`pack.digest`를 다시 셌다), 제품 템플릿 `templates/modbus_tcp_supply`가 `템플릿(미검증)`으로 실린다. 적합성 통과는 자기 시뮬레이션과의 일치일 뿐 실장비 검증이 아니다.

### 32.6 진단, 말뭉치와 시험

모든 아래 진단은 error이고 값은 None이다. 오류가 난 토큰을 원본 범위로 남긴다. 다른 키의 독립 오류를 모으고 범위 시작/끝, 종류 순으로 정렬한다. 부모 표가 읽히지 않으면 그 안의 필수 키 오류를 덧붙이지 않는다. 템플릿 한도는 문법보다 먼저 검사한다.

| `DescriptorKind` / 철자 | Layer | 범위 |
|---|---|---|
| KeyUnknown / key-unknown | structure | 모르는 키 |
| KeyMissing / key-missing | structure | 필수 키가 없는 표; 루트이면 파일 전체 |
| ValueType / value-type | structure | 값 |
| WordUnknown / word-unknown | structure | 알 수 없는 낱말/형식/단위의 값 |
| ValueOutOfRange / value-out-of-range | structure | 범위 밖 수/시간 값 |
| KeyConflict / key-conflict | structure | 허용되지 않는 조합의 키; 매니페스트 중복이면 그 키의 원본 파일 |
| TemplateSyntax / template-syntax | syntax | 템플릿 토큰 전체 |
| TemplateLimit / template-limit | structure | 한도를 넘긴 템플릿 토큰; 파일 개수 한도이면 처음 넘긴 토큰 |
| TemplateType / template-type | binding | 맞지 않는 템플릿 토큰 또는 미제공 동작/필드 이름 |
| SafeVerbMissing / safe-verb-missing | binding | 기술 파일 전체; 설명에 빠진 타입/동작 |
| SafeSendMismatch / safe-send-mismatch | binding | safe.send 토큰 전체 |

TOML의 겹친 키는 기존 TomlError::Syntax다. `.diag`에는 `toml-syntax`로 옮기되 parser가 준 범위를 보존한다(이 말뭉치에서는 두 번째 키의 첫 바이트). 템플릿 자체의 원문은 Template.text, 파일의 인용/탈출 원문은 range가 가리킨 입력 바이트다. 타입에 맞지 않는 값도 원문 없이 버리지 않는다.

`fixtures/s3/descriptors/corpus/`의 12쌍은 각 이름의 진단 한 개가 기대값이다. template-type/safe-verb-missing/safe-send-mismatch만 std relay@1, pack/driver acme.relay8, 그룹 없음으로 타입 검사한다. 그 밖은 구조 복호까지만 한다. `hbs-diag 1` 다음 줄은 `행:열 심각도 층 종류 시작..끝`이고 UTF-8 범위, 1부터 행/문자 열이다. 다이제스트는 `fixtures/s3/digests/descriptors.txt`, 판은 `hbs-digests 1`이며 source와 diag 양쪽을 덮는다.

N5d의 시험은 구조 진단을 손 말뭉치의 위치·층·종류에 대조하고, relay8 전체 키/값/범위를 손 모델과 견준다. 고정 씨앗 속성 시험은 템플릿 부품을 독립 문법으로 다시 써 바이트를 비교하며, 탈출·UTF-8·한도·채널 끝·인접한 가변 캡처의 모호성을 본다. S3-N9d는 타입/안전 세 말뭉치와 매니페스트 중복, 벤더 이름공간과 두 팩의 벤더 충돌, 실제 설정/target 적재를 닫는다. S3-N5c는 응답 값의 실제 모호성·프레이밍·호출 바이트를 독립 기준에 대고 검사한다. 구조 복호 통과는 그 실행이나 실장비가 검증되었다는 뜻이 아니다.

### 32.7 기존 예제와 이름 붙은 한계

relay8의 네 철자 `ascii`, 글 identify=none, 생략한 transport, control_lines는 모두 위 표의 정상 입력이다. `descriptor_relay8()`와 `tree_descriptor_relay8()`는 기존 958바이트를 손으로 읽은 값이며 복호기를 부르지 않는다. 신원 none을 열기 답으로 옮기는 규칙과 무장 효과는 엔진 계약의 것이다.

desk3 relay1의 settings `{ baud = 9600, dtr = false, rts = false }`는 relay8이 settings 스키마를 선언하지 않아 실제 장비 사전 점검에서 모르는 키다. 설계 14장 수정 후보는 **relay8에 settings 스키마와 필요한 직렬 설정을 명시하여 desk3의 키를 설명하는 것**이다. 나머지 data_bits/parity/stop_bits/flow의 물리 값은 선언이 없으므로 이 행이 정하지 않는다. 설계와 s2 바이트를 고치지 않았고 리드에게 이 미결정을 보고한다. 이것은 안전 표의 의미와 별개다.

복호 성공은 장비와의 일치, 신뢰 승인, 응답 완전성, 실장비 검증을 뜻하지 않는다. 호스트만 타입을 검사하며 드라이버는 타입 레지스트리를 다시 갖지 않는다(판정 24.9). `[sim]`과 템플릿이 같은 오류를 공유할 수 있다는 적합성의 한계도 남는다.

### 32.8 S3-N5d의 구현과 읽기

- 템플릿 개수는 구조를 먼저 훑고 원본 위치 순으로 세어 257번째 토큰에 TemplateLimit 하나를 낸다. 이 검사는 템플릿 문법 전에 끝난다. 훑기는 앞 257개 범위만 유지한다. 템플릿별 4,096바이트·64자리 제한도 문법 전에 검사하며 이중 중괄호는 자리가 아니다.
- 숫자 형식의 기호·앞 0·빠진 문법은 TemplateSyntax, 수치 범위 초과는 ValueOutOfRange, 모르는 형식/단위는 WordUnknown이다. 정확한 duration 환산은 schema의 Quantity::to_nanos를 공유하고 소수 나노초를 반올림하지 않는다.
- 매칭하는 Reply·SimRequest는 인접한 가변 길이 캡처 둘을 거부한다. Hex는 폭이 고정되어 이 경우에서 제외한다. Send·SimReply는 값을 쓰는 쪽이라 같은 인접 모양을 문법 오류로 만들지 않는다. 응답에서 구분자가 실제 값 안에 나타나 여러 답이 되는 경우는 N5c 실행기가 거부한다.
- map은 하나의 Natural/Word 캡처 이름에만 붙는다. 같은 이름의 반복은 같은 한 값이고 실제 반복값 일치는 실행 때 검사한다. map 양쪽 낱말의 중복(health의 출력 낱말 중복은 제외), reply 선언 없는 map은 KeyConflict다. 잘못된 reply 토큰에는 그 진단만 두고 없는 reply라고 덧붙이지 않는다. 상태 set의 미선언 이름은 KeyUnknown, 종류 변경은 ValueType, sim reply의 없는/두 출처 이름은 TemplateType이다. 신원·건강·동작의 이름에서 상태 동작을 추론하지 않는다.
- hex/RTU/TCP의 템플릿은 두 자리 바이트 고정 글과 고정 폭 hex 또는 `reg`(32.3.1) 자리만 허용하고 어기면 토큰 전체의 TemplateSyntax다. 줄 프레이밍의 error_drain은 명시한 질의/고정 답을 받으며, ASCII에서 배제한 보조 키는 opc다. hex/RTU는 error_drain을 받지 않는다. health reply는 status 자리 하나이며 건강의 뜻은 필수 map만 정한다. 드라이버는 local·remote·tripped 같은 낱말에서 건강을 추론하지 않는다.
- serial 상수의 구조 종류는 baud/data_bits 정수, parity/stop_bits/flow 글, dtr/rts bool이다. 값의 지원 목록과 병합한 완전성은 transport/driver 검사이며 이 복호기가 암묵적인 직렬 설정을 넣지 않는다. 벤더 선언의 구조는 보존하되 팩 신원을 받지 않는 이 함수가 이름공간을 추측하지 않는다. N5d 수용 5의 팩 대조는 pack 인자를 받는 plan 19.2절의 같은 검사로 N9d에서 닫는다.
- 새 손 파일 `fixtures/s3/descriptors/complete.driver.toml`은 모든 구조 가지를 읽는 시험의 입력이다. 실제 장비 설정이나 타입 유효성의 기준이 아니다. 기존 relay8·말뭉치·해시 바이트는 변경하지 않았다. 두 순수 모듈의 단계 오류는 제거됐다.

## 4단계 주소 계약

31.2절의 3단계 표면에 `Usb { transport, selection }`을 더한다. `TransportAddress`는 가변 길이 식별자와 위치를 소유해 Clone과 Hash를 구현한다.

`serial:usb=VID:PID:SERIAL`과 `hid:usb=VID:PID:SERIAL`에서 VID·PID는 각각 16진 네 자리이고 정규형에서 대문자다. 시리얼의 대소문자는 보존한다. `serial:location=위치`와 `hid:location=위치`는 OS가 제공한 위치를 원문 그대로 구별한다. 위치와 시리얼은 1~1,024 UTF-8 바이트이며 제어 문자를 받지 않는다. 둘 이상의 후보가 동일 선택에 해당하면 열기를 거절한다. 명시한 주소로 만든 잠금 키는 unit과 프로필 이름에 영향을 받지 않는다. 서로 다른 주소 형태가 같은 장비에 닿는 한계는 여전히 기록한다.

4단계 시리얼·HID 주소에 이어 SLCAN 프레임 형식, 자료 자리, 수신 전용 구독과 그 손작성 바이트 상대를 추가한다. 기술 파일의 문법과 거절 기준은 [표준 드라이버 계약 7.1절](hbs_driver_std.md#71-slcan의-명시적-표기와-수신-전용-구독)에 있다.

정상 SLCAN 열기와 명시적인 표준·확장 ID는 기술 파일에 선언한다. `open_effects`가 `bytes`와 `bus_on`을 포함할 때 `[open]` 표가 질의와 확인 응답을 정한다. 정상 모드에서 식별이 성공한 다음에만 실행한다. 탐침과 안전 전용 재열기의 효과에는 버스 열기가 없다.

기술 파일 최상위의 선택 `template_status = "unverified"`은 저자가 지정한 템플릿(미검증)이다. 키가 없으면 이 지정이 없으며 다른 철자는 진단이다. 팩 허용과 능력별 검증은 별도다.

## 5단계 계약 34c · 실행 드라이버의 메모리 상대

`DriverDecl::test_peer`의 선택 트리는 실행 드라이버의 메모리 적합성용이다. 원래 매니페스트 위치를 보존한다. CLI가 선택한 레지스트리 단위·타입·그룹으로 계약 35의 해석·검사를 거친 뒤에만 이를 적합성 세션에 전달한다. [적합성 계약](conformance.md) 뒤에 더함(계약 변경 REV-DBG-C): `framing.kind`가 `rsp`인 트리는 계약 35의 기술 파일이 아니라 36절의 RSP 가상 타깃이고 `decode_rsp_peer`로 읽는다.

## DUT 프로필 제안 검사 (6단계, 계약 23)

profile_edit는 같은 원문의 파서 트리와 바이트를 앞뒤 한 쌍씩 받아 두 스냅샷에서 의미 경로를 대조한다. 결과는 바뀐 키마다 경로, 앞뒤 범위(추가는 앞이 없고 삭제는 뒤가 없다), 허용 여부다. 뿌리 features와 var 테이블의 직접 변수 키를 허용한다. 설명 글은 유효한 TOML 주석으로 고칠 수 있다. 현재 DUT 파일의 키 표에는 설명을 저장하는 별도 키가 없다. 임의의 새 키에는 허용을 부여하지 않는다. 역할·한계·영역·안전 정책과 배선 등은 이름 변경과 삭제까지 보호한다. 키 철자를 바꾼 편집도 검사한다. 주석 안의 문자열을 키로 취급하지 않는다. 트리 범위 불일치, 문법 오류와 대상이 모호한 경우는 수락 거절이다.

한 수락에 허용 키와 보호 키가 함께 있으면 편집 전체가 거절된다. 검토 모델은 조각을 뽑은 뒤 실제로 적용할 전체 바이트를 다시 파싱해 이 규칙을 검사한다. 배열과 여러 줄 값은 하나의 값으로 취급한다. 판정 82절의 표와 손 사례는 fixtures/s6/review/profile.cases에 있다.

## 33. 로컬 벤치 층 (계약 변경 P2-C, ADR 0057)

[ADR 0057](../adr/0057-local-bench-layer.md)의 순수 몫이다. 파일을 읽는 것은 `hbs_files`(`hbs_files.md`의 「로컬 벤치 층의 짝 파일」), 엔진 제어의 몸은 `hbs_wire.md`의 「P2-C」, 기록은 `hbs_record.md`의 「기록 판 5」다. 구현은 꾸러미 LB-N이고 안전 별도 검토를 받는다.

**상태(LB-N 뒤).** 이 절의 본문은 모두 진짜다: 판 2의 `decode_bench`, `decode_bench_local`, `layer_bench`. 골격 `S`와 그 답은 없앴다. 종류 `not-in-this-stage`는 34절의 골격이 마지막으로 썼고, SUITE-N1이 그 골격을 채우며 없앴다. 구현이 정한 읽기는 33.8절이다.

### 33.1 공용 층의 판 2 (`decode_bench`)

- `schema`는 1이나 2다. 그 밖의 정수는 `schema-unknown`(4절과 같다).
- 판 1은 19절 그대로다: `address`가 필수다.
- 판 2는 `[device.<이름>]`의 `address`가 선택이다. 그 밖의 키, 확인, 진단은 판 1과 같다.
- 모델: `Device::address`가 `Option<Spanned<Address>>`가 된다(LB-N이 바꿨다). 판 1 파일의 복호한 값에서는 언제나 `Some`이다. `None`은 "공용 층이 주소를 쓰지 않음"이고 기본 주소로 채우지 않는다.

### 33.2 로컬 층 파일 (`decode_bench_local`)

`<이름>.bench.local.toml`의 트리를 복호한다. `expected_name`은 파일 이름에서 `.bench.local.toml`을 뺀 것이다.

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `schema` | 정수 | 예 | 남지 않는다 | 1이 아니면 `schema-unknown`(로컬 층의 판은 공용 층의 판과 따로 센다) |
| `bench` | 글 | 예 | `bench` | 이름이 아니면 `name-invalid`. `expected_name`과 다르면 `name-mismatch` |
| `device` | 표 | 아니오 | `devices`: 항목마다 장비 하나, 키 순서 | 아래 |
| `name`, `wiring`, `dut` | | | | `local-key-not-allowed`(공용 층의 키다) |
| 그 밖 | | | | `key-unknown` |

`[device.<이름>]`(이름은 이름이어야 한다, `name-invalid`):

| 키 | TOML 값 | 모델 | 확인 |
|---|---|---|---|
| `address` | 글 | `address` | 19절과 같다(`address-invalid`) |
| `unit` | 정수 | `unit` | 19절과 같다 |
| `expect` | 글의 표 | `expect` | 19절과 같다. 빈 표 `{}`도 선언이다: 공용 층의 기대를 지운다 |
| `settings` | 표 | `settings` | 19절과 같다 |
| `driver` | | | `local-key-not-allowed` |
| 그 밖 | | | `key-unknown` |

- 넷 모두 선택이다. 쓰지 않은 키는 "이 층이 쓰지 않음"(`None`)이고 공용 층의 값이 남는다.
- 장비 표가 비어도(`[device.psu1]`만) 받는다. 아무것도 바꾸지 않는다.
- 범위: `local-key-not-allowed`와 `key-unknown`은 그 키의 범위(표 머리 `[wiring]`이면 그 안의 `wiring`), `name-mismatch`는 `bench` 값의 범위(따옴표 포함)다.

### 33.3 합침 (`layer_bench`)

`layer_bench(shared, local)`는 공용 층의 복호한 값과 로컬 층의 복호한 값(없으면 `None`)을 합친다. 진짜 본문은 LB-N이 넣었다.

1. `local`이 `None`이면 답은 `shared` 그대로이고 모든 장비의 층은 값이 있는 키마다 `Shared`다.
2. 로컬 층의 `bench`가 공용 층의 `name`과 다르면 `name-mismatch`(로컬 파일의 `bench` 값 범위)이고 값이 없다. 파일 이름의 규칙(33.2)이 같은 것을 보므로, 손으로 지은 값에서만 서는 진단이다.
3. 로컬 층의 장비가 공용 층에 없으면 `local-device-unknown`(error, binding, 로컬 파일의 그 장비 키 `[device.<이름>]`의 이름 범위)이고 값이 없다.
4. 그 밖에는 장비마다, 키(`address`, `unit`, `expect`, `settings`)마다, 로컬 층이 쓴 키는 로컬 층의 값과 층 `Local`, 쓰지 않은 키는 공용 층의 값과 층 `Shared`다. 두 층 모두 값이 없는 키는 값도 층도 없다(`None`). 표 안을 합치지 않는다.
5. 장비, 배선, 프로필별 배선의 차례와 내용은 공용 층의 것이다. 합친 벤치를 다시 복호하지 않는다: 로컬 층의 키는 공용 층의 같은 키와 같은 규칙으로 이미 확인되었다.
6. 같은 입력은 같은 답이다. 진단의 범위는 로컬 파일의 것이다.

```rust
pub mod local {                                    // hbs_bench::local (골격: P2-C, 몸: LB-N)
    pub const LOCAL_SUFFIX: &str = ".bench.local.toml";
    // 층은 hbs_schema::BenchLayer { Shared, Local }(철자 shared local, 기록과 한 표)
    pub struct BenchLocal { pub bench: Spanned<Name>, pub devices: Vec<LocalDevice> }
    pub struct LocalDevice { pub name: Spanned<Name>, pub address: Option<Spanned<Address>>, pub unit: Option<u32>,
        pub expect: Option<Vec<(Name, String)>>, pub settings: Option<TreeTable> }
    pub struct DeviceLayers { pub device: Name, pub address: Option<BenchLayer>, pub unit: Option<BenchLayer>,
        pub expect: Option<BenchLayer>, pub settings: Option<BenchLayer> }
    pub struct LayeredBench { pub bench: Bench, pub layers: Vec<DeviceLayers> }   // layers: bench.devices의 차례
    pub fn decode_bench_local(tree: &Tree, expected_name: Option<&str>) -> Decoded<BenchLocal>;   // S
    pub fn layer_bench(shared: &Bench, local: Option<&BenchLocal>) -> Decoded<LayeredBench>;       // S
}
```

`S`는 계약 변경 P2-C 판의 골격이었다: 진단 `not-in-this-stage`(error, structure, 범위 `0..0`) 하나와 값 `None`을 답했다. LB-N이 진짜 본문으로 바꿨다. 종류 `not-in-this-stage`와 `BenchKind::NotInThisStage`는 34절의 골격이 쓰므로 남았다가 SUITE-N1이 없앴다(12절의 앞 판과 같은 길).

### 33.4 주소가 없는 장비

- 복호와 합침은 주소 없음을 지적하지 않는다: 정적 검사와 시뮬레이션은 벤치의 주소를 보지 않는다.
- 연결, 탐침, 벤치 실행의 사전 점검, 연결 없는 안전화(`hbs safe`, `bench.recover`)는 합친 장비의 `address`가 `None`이면 그 장비를 열지 않고 `쓸 수 없음(주소 없음)`으로 보인다(엔진 제어의 근거 `unavailable` `no_address`, `hbs_wire.md`의 「P2-C」). 벤치 실행은 배선된 장비 하나라도 주소가 없으면 시작하지 않는다(20절의 O5와 같은 뜻: 줄인 실행이 없다). 다른 장비나 기본 주소로 세우지 않는다.

### 33.5 안전 지문과 잠금

22절의 글 규칙은 바뀌지 않는다. 지문을 짓는 쪽(엔진 호스트)이 합친 벤치로 신원 메모(`identity` 줄)와 배선(`wire` 줄)을 짓는다. 그래서 로컬 층의 `expect`가 바뀌면 신원 상태나 그 원문이 바뀌어 글이 바뀌고, `address`, `unit`, `settings`만 바뀌면 글은 그대로다. 장비 잠금의 키는 합친 주소의 정규형이다(31.2절, 설계 7장).

### 33.6 진단 (이 절의 종류)

| 종류 | 심각도 | 층 | 범위 | 내는 곳 |
|---|---|---|---|---|
| `local-key-not-allowed` | error | structure | 그 키 | 33.2절 |
| `local-device-unknown` | error | binding | 로컬 파일의 장비 이름 | 33.3절 |

`BenchKind`의 갈래는 `LocalKeyNotAllowed`, `LocalDeviceUnknown`, `NotInThisStage`였고, 셋을 더해 41개였다(28절의 37개에 FX 꾸러미들이 더한 하나, 이 절의 셋). 골격 표시 `not-in-this-stage`(error, structure, `0..0`)는 SUITE-N1이 34절의 마지막 골격과 함께 없애 40개다.

### 33.7 fixture와 시험

손 기준은 `fixtures/s11/bench_layers/`다(`fixtures/README.md`의 그 절).

- 받는 두 층: `desk3.bench.toml`(판 2)과 `desk3.bench.local.toml`. 합친 값과 층의 기대는 `layered.cases`다(`<장비>|<키>|<층>|<값>`, 층 `none`은 두 층 모두 주소 없음).
- 설계 14장의 로컬 층: `example/desk3.bench.local.toml`은 설계 14장의 블록과 바이트로 같고(`tests/example`의 `the_local_layer_of_design_14_is_its_fixture`), `fixtures/s2/example/benches/desk3.bench.toml`(판 1) 위에 놓인다.
- 거부하는 로컬 층 여섯: `refused/<경우>/desk3.bench.local.toml`과 `expected.diag`(`hbs-diag 1`의 한 줄: 위치, 심각도, 층, 종류, 범위).
- P2-C 판의 시험: `tests/kind`(종류의 철자, SUITE-N1 뒤 40개), `tests/example`의 설계 14장 블록. 골격의 답을 보던 `tests/skeleton`의 시험 `the_suite_decoder_is_a_skeleton`은 SUITE-N1이 동작의 시험(`tests/suites`, 34.3절)으로 바꿨다.
- LB-N의 시험(`tests/local_layers`, 손 파일의 나무는 `TreeBuilder`로 토큰마다 선언): `the_two_hand_layers_make_the_values_and_layers_of_layered_cases`(합침의 표 줄마다), `the_shared_layer_of_schema_2_may_leave_the_address_out`(판 1의 `key-missing`, 판 3의 `schema-unknown`), `each_refused_local_layer_gives_its_hand_diagnostics`(거부 여섯의 `expected.diag`), `a_refused_local_layer_makes_no_bench`, `without_a_local_value_the_bench_is_the_shared_one`, `an_empty_local_expect_clears_the_shared_one`, `the_keys_of_a_local_device_are_checked_as_the_shared_ones`, `design_14s_local_layer_lies_on_the_example_bench`, 속성 시험 `each_key_is_the_local_one_when_written_and_the_shared_one_otherwise`. 실제 TOML 읽기(`hbs_files::parse_toml`)로 같은 손 사례를 맞추는 것은 `hbs_files`의 `tests/bench_layers`다.

### 33.8 LB-N이 정한 읽기

- **판 2와 주소.** 장비가 `address`를 써야 하는지는 `schema`가 정한다: 1이면 필수, 2이면 선택이다. `schema` 자체에 진단이 있으면(없음, 모르는 수, 정수 아님) 이 확인은 하지 않는다(값에 진단이 있으면 그 값에 기대는 확인을 하지 않는다는 7절의 규칙). 판 2 앞에는 모르는 `schema`에도 `address`의 `key-missing`이 함께 섰다. 벤치 파일의 `schema-unknown` 글은 아는 번호 둘(1, 2)을 말한다. 로컬 층의 것은 1을 말한다.
- **비어 있는 공용 `expect`.** 모델(`Device::expect`)은 쓰지 않은 것과 `expect = {}`를 가르지 않는다. 그래서 공용 층의 단서 없는 `expect`는 값이 없고 층도 없다. 로컬 층의 `expect = {}`는 선언이다: 값은 빈 목록이고 층은 `local`이다.
- **범위.** 로컬 층 장비의 이름(`LocalDevice::name`)의 범위는 그 키(`[device.psu1]`의 `psu1`)이고 `local-device-unknown`이 그 범위에 선다. 합친 벤치에서 값의 범위는 그 값을 쓴 층의 파일의 것이다. `layer_bench`의 `name-mismatch` 글은 공용 층의 이름을 든다.
- **모든 진단.** `layer_bench`는 이름이 다른 것과 모르는 장비를 모두 알린다(처음 것에서 멈추지 않는다).

## 34. 실행 묶음 파일 (계약 변경 P2-C, ADR 0058)

[ADR 0058](../adr/0058-run-suites.md)의 복호 몫이다. 묶음을 계획으로 낮추는 것은 `hbs_plan.md`의 「실행 묶음」, 엔진의 중단 정책은 `hbs_engine.md`의 「실행 묶음」이다. 구현은 꾸러미 SUITE-N1이다.

**상태(SUITE-N1 뒤).** `decode_suite`는 진짜 본문이다. 골격의 답(`not-in-this-stage`)과 `BenchKind::NotInThisStage`는 없앴다. 구현이 정한 읽기는 34.3절이다.

### 34.1 키 (`decode_suite`)

`<이름>.suite.toml`의 트리를 복호한다. `expected_name`은 파일 이름에서 `.suite.toml`을 뺀 것이다. 경로는 묶음 파일의 폴더에서의 상대 경로이고 `/`로 나눈다: `\`, 드라이브와 `:`, 앞의 `/`, 빈 조각이 있으면 `path-form`이다. `..` 조각은 받는다(항목은 보통 `../tests/`에 있다). 경로를 푸는 것은 `hbs_files::resolve_sibling`이다.

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `schema` | 정수 | 예 | 남지 않는다 | 4절과 같다 |
| `name` | 글 | 예 | `name` | 이름이 아니면 `name-invalid`, `expected_name`과 다르면 `name-mismatch` |
| `scope` | 글 | 아니오 | `scope`: 경로 글 그대로 | 경로 규칙 |
| `stop_on` | 글의 배열 | 아니오 | `stop_on`, 쓴 차례 | 낱말은 `hbs_schema::StopOn`의 `fail`, `inconclusive`, `error`. 아니면 그 원소에 `word-unknown`. 겹치면 뒤의 원소에 `member-duplicate`. 쓰지 않았거나 `[]`이면 빈 목록이고 둘은 같은 뜻이다(기본은 빈 목록, 소유자 답) |
| `duts` | 글의 배열 | 아니오 | `duts`: 경로 글, 쓴 차례 | 경로 규칙. 겹치면 `member-duplicate`. `[]`는 `duts`를 쓰지 않은 것과 다르다: 프로필이 없는 묶음이라 실행할 수 없고, 복호가 그 값에 `value-out-of-range`를 낸다 |
| `entry` | 표의 배열 | 예 | `entries`, 파일 차례 | 아래. 하나도 없으면(키 없음) `key-missing` |
| 그 밖 | | | | `key-unknown` |

`[[entry]]`:

| 키 | TOML 값 | 필수 | 모델 | 확인 |
|---|---|---|---|---|
| `file` | 글 | 예 | `file` | 경로 규칙. 앞 항목과 같은 글이면 `member-duplicate`(값의 범위) |
| `tags` | 글의 배열 | 아니오 | `tags` | 이름이어야 한다(`name-invalid`). `--tag`와 같은 뜻 |
| `test` | 글의 배열 | 아니오 | `tests` | 글 그대로. `--test`와 같은 뜻(id나 제목) |
| 그 밖 | | | | `key-unknown` |

- 같은 파일의 두 항목을 받지 않는 까닭: 두 번 돌린 같은 줄은 같은 단계 참조를 가져 기록이 그 둘을 가르지 못한다.
- 항목의 선택이 그 파일의 어느 테스트도 고르지 않는 것은 복호가 보지 않는다(파일을 읽지 않는다). 계획이 경고한다(`hbs_plan.md`).

```rust
pub mod suite {                                    // hbs_bench::suite (골격: P2-C, 몸: SUITE-N1)
    pub const SUITE_SUFFIX: &str = ".suite.toml";
    pub struct Suite { pub name: Name, pub scope: Option<Spanned<String>>, pub stop_on: Vec<StopOn>,
        pub duts: Option<Vec<Spanned<String>>>, pub entries: Vec<SuiteEntry> }
    pub struct SuiteEntry { pub file: Spanned<String>, pub tags: Vec<Name>, pub tests: Vec<String> }
    pub fn decode_suite(tree: &Tree, expected_name: Option<&str>) -> Decoded<Suite>;              // SUITE-N1
}
// hbs_schema::StopOn { Fail, Inconclusive, Error }: ALL, as_str, parse, stops(&Verdict) -> bool (진짜)
```

`StopOn::stops`는 진짜 본문이다: `Fail`은 판정 `실패`, `Inconclusive`는 `판정 불가(이유)`(이유가 무엇이든), `Error`는 `오류`에 참이다. 그 밖의 판정(통과, 미평가, 건너뜀, 중단, 판정 없음)에는 어느 낱말도 참이 아니다: 중단과 미평가는 이미 실행을 끊은 끝이고, 건너뜀과 판정 없음은 판정한 것이 없다.

### 34.2 fixture와 시험

손 기준은 `fixtures/s11/suites/`다. 받는 묶음 `project/suites/nightly.suite.toml`과 범위 `common.hbt`, 그 실행의 기대 기록 `nightly.run.jsonl`, 거부하는 묶음 다섯과 `.diag`(`scope_test`의 진단은 계획의 것이고 범위는 `scope_test.hbt`의 것이다).

SUITE-N1의 시험: `tests/suites`(손 파일의 나무는 `TreeBuilder`로 토큰마다 선언): `the_hand_suite_decodes_to_its_parts`(받는 묶음의 값), `the_refused_hand_suites_give_their_findings`(거부 넷의 `.diag`), `each_rule_of_the_suite_keys_has_its_finding`(34.1절의 규칙 가운데 손 파일이 보이지 않는 것). 실제 TOML 읽기로 같은 손 파일을 맞추는 것은 `hbs_files`의 `tests/suites`, `scope_test`의 계획 진단은 `hbs_plan`의 `tests/suites`다.

### 34.3 SUITE-N1이 정한 읽기

- **경로.** 34.1절의 규칙 그대로다: `\`, `:`, 빈 조각(앞의 `/`와 `a//b`)이 `path-form`이고 `..`는 받는다. 푸는 것은 `hbs_files::resolve_sibling`이다.
- **`entry = []`.** 키를 썼지만 항목이 없는 묶음은 돌 수 없다: 그 값에 `value-out-of-range`다(`duts = []`와 같은 길). 키가 없으면 지금처럼 `key-missing`이다.
- **겹침.** `stop_on`과 `duts`의 겹침은 뒤의 원소, 항목의 `file` 겹침은 뒤 항목의 `file` 값에 `member-duplicate`다. 꼴이 틀린 경로는 겹침을 보지 않는다.
- **항목의 키.** `file`이 없는 항목은 그 항목 표에 `key-missing`(자리 `entry[<n>].file`)이다. `tags`의 원소가 이름이 아니면 그 원소에 `name-invalid`(syntax 층)다.
- **값.** 오류가 하나라도 있으면 값이 없다(다른 복호기와 같다). 경고는 없다.

## 35. 넓힌 코드 명령 선언 (계약 변경 P2-C, ADR 0059)

24절의 `[[command]]` 코드 꼴과 뿌리 키를 넓힌다. 앞의 매니페스트는 모두 그대로 유효하고 같은 값으로 복호된다. 선언을 레지스트리에 묶는 규칙은 `hbs_catalog.md`의 「넓힌 코드 명령」이다. 꾸러미 CALC-N1이 구현했다.

- **뿌리의 `command_vectors`.** 선택, 경로 하나. 경로 규칙과 `file-not-listed`는 24절 그대로다. 코드 명령이 하나도 없는 매니페스트에 있으면 `key-unknown`이다. 모델 `PackManifest::command_vectors: Option<Spanned<String>>`.
- **출력.** `outputs.<이름>`의 키는 `unit`(글, 지금 그대로), `type`(글), `like`(글, 이름), `like_unit`(글, 이름), `origin`(필수), `class`(필수)다. `unit`, `type`, `like`, `like_unit` 가운데 둘 이상이면 뒤에 쓴 키에 `key-conflict`다. 하나도 없으면 복호는 지적하지 않는다(지금처럼 레지스트리의 `unit-missing`). `like`와 `like_unit`의 값이 이름이 아니면 `name-invalid`다. 이름이 그 명령의 인자인지, `type`의 낱말이 아는 것인지는 레지스트리가 본다.
- **출처 `computed`.** `origin`의 낱말에 `computed`가 더해진다(`hbs_schema::Origin::Computed`, CALC-N1). 그 밖의 낱말은 지금처럼 `word-unknown`이다. 역할, 효과, 출력의 섞임 규칙은 레지스트리가 본다(`computed-reaches-device`, `computed-mixed`).
- **인자.** `params.<이름>.type`의 낱말은 복호가 읽지 않는다(지금 그대로). 레지스트리가 `quantity`와 `like:<인자>`를 더해 읽는다.
- 모델(CALC-N1): `OutputSchema::kind: Option<OutputKind>`(`Unit(String)`, `Type(Spanned<String>)`, `Like(Spanned<Name>)`, `LikeUnit(Spanned<Name>)`. 넷 다 쓰지 않으면 `None`)가 `unit` 자리를 대신했다. `OutputKind`는 크레이트 뿌리에서 낸다. 손 fixture의 매니페스트 값은 `command_vectors: None`을 더했고 앞의 `unit`은 `Some(OutputKind::Unit(..))`이다. 둘째 종류 키의 `key-conflict`는 그 키의 범위에 서고, 그 출력의 값은 없다(다른 키의 지적과 같은 길).
- 손 기준: `fixtures/s11/calc/pack.toml`(받는 선언 열둘), `refused/two_kinds.pack.toml`(이 절의 `key-conflict`). 나머지 넷은 레지스트리의 진단이다.
- 시험(CALC-N1): `tests/manifest_files/`의 `the_widened_output_keys_and_the_command_vectors_decode`(네 종류와 `computed`, `command_vectors`)와 `the_widened_keys_have_the_findings_of_their_rules`(뒤에 쓴 키마다의 `key-conflict`, `like`의 `name-invalid`, 코드 명령 없는 매니페스트의 `command_vectors` `key-unknown`, 나열되지 않은 벡터 파일). 손 바이트는 `hbs_files`의 `tests/calc_declarations/`가 읽는다(받는 선언 열둘과 `two_kinds.diag`).

## 36. 실행 드라이버의 RSP 적합성 상대 (계약 변경 REV-DBG-C, ADR 0068)

실행 드라이버의 `[driver.test_peer]`(5단계 계약 34c 절)가 `framing = { kind = "rsp" }`이면 그 표는 32절의 기술 파일이 아니라 RSP 가상 타깃의 선언이다([ADR 0068](../adr/0068-debugger-conformance-peer.md)). 그 상대가 무엇에 어떻게 답하고 필수 집합을 어떻게 덮는지는 [conformance.md](conformance.md)의 「RSP 가상 타깃 상대」다. 이 절은 선언의 모델, 키, 진단이다.

### 36.1 표면과 지금 판

모듈 `hbs_bench::descriptor::rsp`다. 이 크레이트의 다른 복호기처럼 파일을 읽지 않고 타입을 모른다. `hbs_bench::descriptor`의 하위 모듈이므로 쌍둥이 쪽은 닿지 않는다(api 규칙 `twins-no-descriptor-parsing`, ADR 0032 O).

| 타입·함수 | 멤버/뜻 |
|---|---|
| `RSP_FRAMING` | `"rsp"`: 이 꼴을 고르는 `framing.kind`의 낱말 |
| `RspPeer` | `range`, `framing`(표의 범위), `identify`(범위), `settings`·`target`(`Vec<ParamSchema>`, 32.2와 같은 스키마), `given: Given`, `order: CallOrder`, `virtual_target: VirtualTarget` |
| `Given` | `range`(`[given]`이 없으면 `test_peer` 표의 범위), `settings`·`target`(`Vec<(Spanned<Name>, Spanned<String>)>`: 키와 값의 글), `inputs: Vec<GivenInput>` |
| `GivenInput` | `range`(키 전체), `member: Name`, `parameter: Name`, `value: Spanned<String>` |
| `CallOrder` | `range`, `declarations: Vec<Spanned<Name>>`, `declarations_range`(배열 `declarations` 자체, 괄호 포함), `prime: Vec<(Spanned<Name>, Vec<Spanned<Name>>)>`(안전 위치 → 동작들, 파일 차례), `prime_range`(표 `prime` 자체). 두 범위는 REV-DBG-N이 더했다: 배열 전체와 빠진 위치의 binding 진단이 서는 자리다(36.3) |
| `VirtualTarget` | `range`, `memory: Vec<MemoryBlock>`, `registers: Vec<VirtualRegister>`, 선택 `breakpoint: VirtualBreakpoint`, 선택 `reset: Spanned<ResetServer>` |
| `MemoryBlock` | `range`, `first: Spanned<u64>`, `bytes: Spanned<Vec<u8>>`, `writable: Spanned<bool>` |
| `VirtualRegister` | `range`, `number: Spanned<u16>`, `bytes: Spanned<u8>`, `value: Spanned<u64>`, `writable: Spanned<bool>`, `expedite: Spanned<bool>` |
| `VirtualBreakpoint` | `range`, `kind: Spanned<BreakpointKind>`(`Software`, `Hardware`), `size: Spanned<u8>` |
| `ResetServer` | `OpenOcd`, `PyOcd`, `JLink`: 드라이버 타깃 배치의 닫힌 목록과 같다(`hbs_driver_gdb.md`) |
| 상수 | `MAX_MEMORY_BLOCKS = 16`, `MAX_BLOCK_BYTES = 4096`, `MAX_REGISTERS = 64`, `MAX_ORDER = 64`(차례 배열 하나의 이름 수), `MAX_GIVEN_INPUTS = 256` |
| `decode_rsp_peer(&Tree, &UnitTable) -> Decoded<RspPeer>` | 아래 키와 구조 진단. 진단은 범위 차례이고 하나라도 있으면 값이 없다 |
| `block_bytes(&str) -> Option<Vec<u8>>` | `memory[n].bytes` 글의 바이트. 꼴이 아니면(빈 글 포함) `None` |

- **지금 판(REV-DBG-N 뒤).** `decode_rsp_peer`는 진짜 본문이다. REV-DBG-C 판의 골격 답(`not-in-this-stage`)과 `DescriptorKind::NotInThisStage`는 없앴다(32.6절의 표에서도 그 행을 지웠다). 설정·target 스키마는 32.2절의 기술 파일과 같은 읽기(`decode::param_schemas`)다.
- **진단의 자리.** `key-unknown`과 `key-conflict`는 그 키에, `key-missing`은 그 표에, `value-type`·`value-out-of-range`·`word-unknown`은 그 값에 선다. 앞 구간과 겹친 메모리 구간의 `key-conflict`는 뒤 구간의 표에, 같은 번호의 레지스터는 그 `number` 값에, 끝 주소가 u64를 넘는 구간의 `value-out-of-range`는 그 `first` 값에 선다.
- **기술 파일과의 경계.** `FramingKind`에 갈래를 더하지 않는다. `decode_descriptor`는 `framing.kind = "rsp"`를 지금처럼 `word-unknown`으로 거부한다(기술 파일 드라이버는 RSP를 실행하지 못한다). 어느 복호기를 부를지는 호스트(`hbs_cli`)가 `test_peer` 표의 `framing.kind` 하나만 보고 고른다: 글 `rsp`이면 `decode_rsp_peer`, 그 밖은 지금처럼 `decode_descriptor`다. 기술 파일 드라이버의 `test_peer`는 지금처럼 `key-conflict`다(24절).

### 36.2 키 표

TOML 1.0이고 `[driver.test_peer]` 아래다. 모르는 키는 `key-unknown`, 32절의 기술 파일 키(템플릿과 바이트 상대의 것)는 `key-conflict`다: RSP 상대에는 템플릿도 `[sim]`도 없다. 같은 TOML 키 두 번은 기존 `TomlError::Syntax`다. 기본값은 없다: 필수 키는 모두 적는다.

| 자리 | 받는 키와 뜻 |
|---|---|
| 루트 | 필수 `framing`, `identify`, `order`, `virtual_target`; 선택 `settings`, `target`, `given`. `channels`, `transport`, `open_effects`, `open`, `verb`, `reading`, `safe`, `kick`, `health`, `stream`, `sim`, `template_status`는 `key-conflict` |
| `framing` | `kind = "rsp"` 하나. 그 밖의 키(`reply_timeout`, `terminator`, `command_interval`, `opc`, `error_drain`, `checksum`)는 `key-conflict` |
| `identify` | 글 `"none"`만. 표(질의)는 `key-conflict`, 다른 글은 `word-unknown` |
| `settings.<키>`, `target.<키>` | 32.2와 같은 `ParamSchema`. 호스트가 드라이버의 `[driver.settings]`·`[driver.target]`과 같은지 본다(지금과 같다) |
| `given` | 선택 `settings`, `target`(표: 키 → 글), `inputs`(표: `"<멤버>.<매개변수>"` → 글). 그 밖은 `key-unknown`. `settings`·`target`의 키는 같은 `test_peer`의 `settings`·`target`에 선언된 키여야 한다(아니면 그 키의 `key-unknown`). `inputs`의 키는 이름 둘을 점 하나로 이은 것이어야 한다(아니면 `key-unknown`). `inputs`는 많아야 256개(`value-out-of-range`) |
| `order` | 필수 `declarations`(이름의 배열, 1~64개), 필수 `prime`(표: 이름 → 이름의 배열 0~64개). 이름이 아닌 글은 `value-type`, 개수는 `value-out-of-range` |
| `virtual_target` | 필수 `memory`(표의 배열, 0~16개), `registers`(표의 배열, 0~64개); 선택 `breakpoint`, `reset`. 그 밖(예: `byte_order`)은 `key-unknown`: 가상 타깃은 낮은 바이트부터이고 바이트 주소다 |
| `memory[n]` | 필수 `first`(0 이상의 정수), `bytes`(글: 두 자리 16진을 공백 하나로 이은 1~4096바이트), `writable`(bool). 끝 주소 `first + 길이 - 1`이 u64 안이어야 한다. 앞 구간과 겹치면 그 구간 표의 `key-conflict` |
| `registers[n]` | 필수 `number`(0~65535), `bytes`(1, 2, 4, 8), `value`(0 이상, `bytes`에 드는 정수), `writable`(bool), `expedite`(bool: 정지 답의 `T` 꼴에 실림). 앞 레지스터와 같은 `number`는 그 `number`의 `key-conflict` |
| `breakpoint` | 필수 `kind`(`software` 또는 `hardware`), `size`(1~8: `Z`/`z` 패킷의 `kind` 칸) |
| `reset` | 글 `openocd`, `pyocd`, `jlink` 하나 |

- 값의 글(`given`): 32.2의 `default`와 같은 글 문법이다(예: 주소 `"0x1000"`, 글 `'"counter"'`, 경로 `"'conformance-target.toml'"`, 낱말 `"little"`). 복호는 글과 범위만 지니고, 선언 타입으로 읽는 것은 호스트의 binding 검사다.
- `memory.bytes`의 꼴은 벡터 자료의 `bytes`(conformance.md 4절)와 같다: 소문자나 대문자 16진 두 자리, 사이에 공백 하나, 앞뒤 공백 없음. 어기면 `value-type`.
- 정수는 TOML 정수다(`0x1000` 꼴 허용). 범위 밖은 `value-out-of-range`, 다른 TOML 종류는 `value-type`, 모르는 낱말은 `word-unknown`.

### 36.3 binding 검사 (호스트)

선택한 타입과 드라이버를 아는 `hbs_plan`이 한다(32.4의 `validate_descriptor`와 같은 자리). 함수는 `hbs_plan::validate_rsp_peer`다(`hbs_plan.md`의 「RSP 가상 타깃의 binding 검사」). 진단은 모두 `template-type`(binding)이고 받은 토큰이나 표의 범위에 선다.

- 드라이버의 `implements`가 정확히 `debugger@1` 하나가 아니면 `framing`에: RSP 가상 타깃은 `debugger@1`의 상태(`state` 낱말, 안전 위치)에만 답한다(conformance.md).
- `given.settings`·`given.target`의 글을 그 스키마의 타입으로 읽지 못하면 그 값에.
- `given.inputs`의 멤버가 선택 타입의 동작·읽기(드라이버가 제공하는 그룹 안)가 아니거나, 매개변수가 그 멤버의 것이 아니면 그 키에. 글을 그 매개변수의 타입으로 읽지 못하면 그 값에.
- `order.declarations`의 이름이 타입의 동작(제공 그룹 안)이 아니면 그 이름에. 그 능력의 동작 가운데 차례에 한 번도 없는 것이 있으면 배열 전체에(설명에 빠진 동작).
- `order.prime`의 열쇠는 타입이 동작과 함께 선언한 안전 위치(`[safe.position.<낱말>].verb`)와 정확히 같아야 한다: 빠진 위치는 표 전체에, 그 밖의 열쇠는 그 열쇠에. 배열의 이름은 위와 같다.

### 36.4 손 기준과 시험

- `fixtures/s14/debugger/pack/pack.toml`: 받는 선언 하나(템플릿 `rsp_debugger`가 가질 꼴, 지은 값). `conformance-target.toml`은 같은 가상 타깃을 드라이버 쪽에서 적은 타깃 배치 1판이다(`hbs_driver_gdb.md`).
- `fixtures/s14/debugger/peer-decode.cases`(첫 줄 `hbs-rsp-peer-decode 1`): 손 팩을 한 자리 바꾼 사례와 기대(종류, 층, 자리). 받는 사례 하나, 구조 사례 열여섯(`key-conflict` 다섯, `key-unknown` 넷, `key-missing` 둘, `value-out-of-range` 셋, `value-type` 하나, `word-unknown` 둘: 한 사례가 둘을 낸다), binding 사례 일곱(`template-type` 여덟: 한 사례가 둘을 낸다)이다.
- 시험: `descriptor::rsp::tests`의 `block_bytes_take_only_spaced_pairs_of_hex_digits`(바이트 글의 꼴)와 `descriptor_keys_conflict_and_missing_tables_are_found_without_a_value`(손으로 지은 나무의 `key-conflict`, `key-unknown`, `key-missing`과 값 없음). `hbs_cli`의 `packs::testing::tests::each_decode_case_has_exactly_its_hand_findings_in_order`가 `peer-decode.cases`의 사례마다 `decode_rsp_peer`와 binding 검사의 진단을 종류, 층, 자리까지 견주고(구조 진단 열일곱, binding 진단 여덟), `the_rsp_peer_pack_decodes_and_binds_to_debugger_and_the_template_carries_it`가 손 팩의 값과 `decode_descriptor`의 `word-unknown`을 본다.

## UXR-L1 · 두 언어의 글 (꾸러미 UXR-L1, ADR 0070)

- **발견의 짝.** 기술 파일 해석(`decode_descriptor`), RSP 가상 타깃 해석(`descriptor::rsp::decode_rsp_peer`), 템플릿 해석(`template::parse_template`)의 발견은 `Diagnostic::paired`로 짓는다(크레이트 안의 `descriptor::diagnostic(kind, range, LocalizedText)`). 영어 글(`message`)은 앞과 같고 한국어 글이 `translation`에 선다. 앞에는 `translation: None`(영어 하나)이었다. 발견의 종류, 층, 자리는 그대로다.
- **한국어 글을 고침.** `BenchKind`의 한국어 글 몇과 벤치 파일·로컬 층의 글이 값 바로 뒤에 받침에 따른 조사를 두지 않게 바뀌었다(`ux.md` 13.3). 예: `` `safe_order` 목록이 비어 있다 ``, `` 한계의 `min` 값이 `max` 값보다 크다 ``, `bench: 이름이 공용 벤치 파일의 이름과 다르다. 공용 벤치 파일의 이름: <이름>`, `schema-unknown`의 `아는 번호: 1, 2`. 영어 글은 그대로다.
- **시험.** `tests/descriptor_words/`: `the_checker_finds_english_prose_and_keeps_spellings_and_names`, `descriptor_findings_are_pairs_that_keep_their_english`, `rsp_peer_findings_are_pairs_that_keep_their_english`, `template_findings_are_pairs_that_keep_their_english`. 손으로 깨뜨린 기술 파일, 가상 타깃, 템플릿으로 실패 길을 돌고, 발견마다 영어가 앞의 글이고 한국어에 영어 문장이 없는지 본다.

## 꾸러미 UXR-L3: 지적의 두 언어

벤치와 DUT 프로필 복호의 지적(`read.rs`의 `Findings::add`, `add_words`)은 `Diagnostic::paired`로 짓는다(`hbs_schema.md`의 「UXR-L3」): `message`가 영어, `translation`이 한국어다. 앞에는 `message`에 한국어, `translation`에 영어를 두었다(UXR-L1 보고의 「`Findings`는 한국어를 `message`에 둔다」). 글은 같다.

## 계약 변경 UXR-C4: 벤치 설정 마법사가 쓰는 두 층 (ADR 0072의 결정 1)

벤치 설정 마법사가 벤치를 공용 층(`schema = 2`)과 로컬 층으로 쓴다([ADR 0072](../adr/0072-ui-review-wave-3.md), [ADR 0057](../adr/0057-local-bench-layer.md)). 이 크레이트의 표면과 복호의 규칙(19절, 33절)은 바뀌지 않는다. 글을 짓는 것은 `hbs_workspace`의 쓰기 함수(`BenchSetup::compose`)이고, 이 절은 그 글이 이 크레이트의 복호에 대해 지킬 성질과 손 기준의 내용을 적는다.

- **상태.** 구현됨(꾸러미 UXR-W3H). 이 크레이트의 표면은 바뀌지 않았다. 손 기준은 `fixtures/s16/bench_wizard/`이고 옛 `fixtures/s9/bench_wizard/`는 판 1 벤치의 입력으로 남았다(`hbs_workspace`의 `tests/bench_wizard`가 거기에 더할 때의 거부와 판을 올리는 편집안을 본다). 시험: 이 크레이트의 `tests/local_layers`의 `the_wizards_hand_layers_keep_this_pcs_values_local`(성질 1~3), 쓰는 쪽은 `hbs_workspace`의 `tests/bench_wizard`와 `hbs_view_bench`의 `tests/setup`.

### 층마다 쓰는 키

| 키 | 공용 층 `<이름>.bench.toml` | 로컬 층 `<이름>.bench.local.toml` |
|---|---|---|
| `schema` | `2` | `1` |
| 이름 | `name = "<이름>"` | `bench = "<이름>"` |
| `[device.<장비>]`의 `driver` | 쓴다 | 쓰지 않는다(33.2절: `local-key-not-allowed`) |
| `[device.<장비>]`의 `address` | 쓰지 않는다 | 쓴다 |
| `[device.<장비>]`의 `expect` | 쓰지 않는다 | 사람이 기대 신원을 적은 장비에만 쓴다. 적지 않았으면 키가 없다(빈 표 `{}`를 쓰지 않는다: 33.2절에서 그것은 공용 층의 기대를 지운다는 선언이다) |
| `[wiring]` | 쓴다 | 쓰지 않는다 |
| `unit`, `settings` | 마법사가 쓰지 않는다(지금과 같다). 사람은 벤치 쪽의 폼과 「이 PC」 구역에서 적는다 | |

### 쓴 글이 지킬 성질

1. 공용 층의 글은 `decode_bench`가 판 2로 진단 없이 읽고, 어느 장비에도 `address`와 `expect`가 없다(`Device::address`가 `None`).
2. 로컬 층의 글은 `decode_bench_local`이 진단 없이 읽고 `bench`가 공용 층의 `name`과 같다. 장비는 공용 층이 선언한 것뿐이다.
3. `layer_bench`로 합친 값에서 마법사가 쓴 주소와 기대 신원의 층이 모두 `Local`이다.
4. 두 글은 화면 언어와 상관없다(ADR 0037의 A.5). 같은 입력은 같은 바이트다.
5. 마법사의 미리 보기가 보인 글과 저장한 바이트가 같다(`ux.md` 2.3절).

### 있는 벤치에 더하기

- 편집안은 건드린 줄만 바꾼다(무손실 편집): 공용 층에 `[device.<새 장비>]`와 그 `driver` 줄, `[wiring]`에 새 역할의 줄. 로컬 층에 `[device.<새 장비>]`와 `address`(그리고 적었으면 `expect`). 로컬 층 파일이 없으면 `schema = 1`과 `bench`로 시작하는 새 파일이다. 있는 장비, 있는 배선, 주석, 줄의 차례는 바이트가 그대로다.
- 공용 층이 판 1이면 편집안에 `schema` 값을 `2`로 바꾸는 한 줄이 든다. 판 1의 있는 장비의 `address`는 공용 층에 그대로 남는다: 판 2에서 그 키는 선택이라 유효하고, 로컬 층이 그 키를 쓰면 로컬 층이 이긴다(33.3절).
- 이미 있는 장비 이름과 이미 배선된 역할은 편집안을 짓기 전에 거부한다(20절: 배선에는 덮어쓰기가 없다). 고친 두 글은 위 성질 1~3 가운데 새 장비에 대한 것을 지킨다.

### 손 기준 (구현 꾸러미가 쓴다)

이 꾸러미는 fixture를 두지 않는다. 구현 꾸러미가 아래 내용을 손으로 쓴다(`fixtures/s16/bench_wizard/`). 값은 지금 손 기준(`fixtures/s9/bench_wizard/`)의 가짜 값이다.

- `new/desk.bench.toml`: `schema = 2`, `name = "desk"`, `[device.fan]`의 `driver = "demo.fan_ascii"`, `[wiring]`의 `cooler = "fan"`. 주소와 기대 신원이 없다.
- `new/desk.bench.local.toml`: `schema = 1`, `bench = "desk"`, `[device.fan]`의 `address = "serial:usb=FFFF:0001:EXAMPLE0001"`과 `expect = { serial = "EXAMPLE_APPROVED" }`.
- `new/board.dut.toml`: 지금 손 기준과 같은 바이트다(DUT 프로필의 글은 바뀌지 않는다).
- `new/no-expect/`: 기대 신원을 적지 않은 같은 입력의 두 글. 로컬 층에 `expect` 키가 없다.
- `add/before/`와 `add/after/`: 판 1의 벤치(주석과 있는 장비 하나)와 그 로컬 층 없음에서, 장비 하나를 더한 뒤의 공용 층(`schema = 2`, 있는 장비의 줄과 주석은 그대로, 새 장비와 배선 줄)과 새 로컬 층. 그리고 판 2와 로컬 층이 있는 벤치에 더한 한 벌.
- `layered.cases`: 위 글들을 합친 값과 층의 기대(`fixtures/s11/bench_layers/layered.cases`와 같은 줄 꼴).
- 시험: 이 크레이트의 `tests/local_layers`가 손 글을 복호해 성질 1~3을 보고, 쓰는 쪽(`hbs_workspace`, `hbs_view_bench`)의 시험이 쓴 바이트를 손 글과 견준다. 옛 손 기준 `fixtures/s9/bench_wizard/desk.bench.toml`은 그 변경에서 없어지거나 판 1 벤치의 입력으로 남는다(구현 꾸러미가 정하고 보고한다).

## 꾸러미 PY1 · 명령어셋과 역할의 별칭 ([ADR 0076](../adr/0076-python-command-sets-and-csv-runs.md))

- `pack.toml`의 `[command_set]`: `interpreter`(인터프리터 이름)와 `file`(나열한 `.py` 하나). 신뢰 기록과 인터프리터의 규칙은 코드 명령과 같다.
- DUT 프로필의 `command_sets = ["<팩 id>@<주 버전>"]`과 역할의 `aliases = ["BUS-A"]`(테스트가 쓰는 다른 철자). 별칭은 다른 역할의 이름이나 별칭과 겹칠 수 없다.
