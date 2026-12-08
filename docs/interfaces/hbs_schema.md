# 접점 14: 단위와 값 (`hbs_schema`)

계약 14의 설명 문서다. 2단계에 넓혔다(꾸러미 S2-C1의 행 a1, 계획 3.1절). 코드와 fixture는 `crates/hbs_schema/`에 있다.

- 크레이트: `hbs_schema`. 순수 계층의 둘째 층이다. `hbs_text`에만 의존하고(`ByteRange`), 시험에서만 `proptest`를 쓴다.
- 하는 일: 다른 모든 크레이트가 함께 쓰는 낱말을 가진다. 정확한 십진수, 단위와 차원, 양, 팩의 단위 선언, 허용 오차, 정격, 주소 범위, 이름과 타입 id, 값과 값 타입, 고정 라벨(효과 등급, 출처, 원천, 시계 이름, 판정), 시각, 다이제스트와 단계 참조, 한계 주석과 상세, 진단의 모양, 범위가 붙은 데이터 트리다.
- 상태: 1단계의 표면은 구현되었다(구현 꾸러미 S1-2, ACC-1.2). 넓힌 표면은 계약을 병합할 때 골격이었고 구현 꾸러미 S2-N1이 본문을 채웠다(2.1절). 1단계 입력에 대한 1단계 표면의 답은 바뀌지 않는다(계획 W-1).
- 이 크레이트에는 부동소수 타입이 없다(`f32`, `f64`). 수는 쓴 그대로 보존하고 정확히 계산한다.
- 이 크레이트에는 화면 문구가 없다. 여기의 철자는 파일, 전송, 기록에 쓰는 것이다. 화면과 출력의 낱말(`spec/ux.md` 3절)은 그것을 보이는 크레이트가 이 라벨에서 고른다. 예외는 끝의 두 절이다: 두 언어의 틀(「화면과 명령줄의 언어」)과 팩 거부의 다음 할 일(「꾸러미 PKG-HINT-G」).

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 수는 쓴 그대로 보존하고 정확히 계산한다. 순수 계층에 부동소수가 없다. 양에는 단위가 필수다 | 설계 6.3절. 요구 HBT-2. `architecture/quality-rules.md` RS-7 |
| 단위 철자는 하나하나 나열한다. 접두어를 아무 단위에나 곱하지 않는다. 철자는 ASCII다 | 설계 6.3절 |
| 표준 표기에는 붙인 꼴(인자 값)과 띄운 꼴(그 밖)이 있다. 양의 출력은 띄운 꼴이다 | 설계 6.3절. 꾸러미 S1-C 계획 계약 14 |
| 이름은 `[A-Za-z_][A-Za-z0-9_]*`이고 대소문자를 가린다. 팩의 것은 점으로 한정한다 | 설계 6.2절 |
| 타입은 주 버전이 붙는다(`supply@1`) | 설계 2장, 3장 |
| 효과 등급 일곱, 단계 참조, 증거의 구성 | 설계 2장 |
| 출처 여섯, 원천 둘, 시계 이름 넷. 출처의 상한은 타입이 정하고 어댑터는 낮출 수만 있다 | 설계 1장. `quality-rules.md` HB-25 |
| 판정 여덟과 무게 순서. 판정 없음은 통과가 아니다 | 설계 6.7절. `quality-rules.md` ER-8 |
| 판정 불가의 이유, 약한 근거 | 설계 6.5절, 6.7절 |
| 진단의 모양: 바이트 범위, 고정된 종류 이름, 층 셋, "풀리지 않음"은 별도의 심각도 | 설계 6.9절 |
| 이른 쪽 경계 "알 수 없음". 한계와 그 출처를 이름으로 든다. "정격 하한 미만" | 설계 7장. `quality-rules.md` HB-12 |
| 다이제스트는 IO 계층이 계산해 불투명한 값으로 넘긴다 | 설계 7장. `quality-rules.md` RS-8 |
| 모르는 값은 그대로 보존한다. 없는 것을 0이나 기본값으로 바꾸지 않는다 | 설계 1장. `quality-rules.md` FB-2, FB-5 |
| 크레이트의 몫: 정확한 십진수, 단위와 차원, 값과 인자 타입, 효과 등급, 출처, 판정 | 설계 11장 |
| 수용 기준 ACC-1.2 | 설계 12장. `spec/requirements.md` |
| 표면, 결과 자릿수 규칙, 출처의 순서, 트리의 범위 규칙 여덟 | 꾸러미 S1-C 계획 3.2절과 계약 14 |
| 판정의 무게와 무게 없는 셋(OD-14), 출처의 순서(OD-15), 온도와 자료 단위는 뒤로(OD-20), TOML은 범위가 붙은 트리로 읽고 순수 크레이트가 복호한다(OD-22), 뒤의 것의 주인(OD-42) | 꾸러미 S1-C의 결정 |
| 0으로 나누기는 따로 된 오류 `DivisionByZero`다. 계산은 `i128`의 검사하는 연산이고 중간값이 넘으면 `Overflow`다. 필드 없는 라벨 열거와 `Verdict`는 `Copy`, `Hash`다. 오류 열거에는 `Display`가 없고 사용자가 보는 글은 `hbs_cli.md`가 가진다 | 꾸러미 S1-C의 결정(행 a·b의 요청 17, 19, 23에 대한 답) |
| `factor`가 0인 손으로 만든 `Unit`으로 `convert`하면 `Number(DivisionByZero)`다 | 꾸러미 S1-C의 결정(행 a·b 보완의 요청 25에 대한 답) |
| 온도와 자료의 단위 철자. 팩이 타입 파일에서 단위를 더한다. 허용 오차 `v +- tol`은 같은 차원이면 절대값, `%`이면 v에 대한 비율이다 | 설계 6.3절, 3장 |
| 인자 타입: 차원 있는 양, `duration`, `int`, `bool`, 열거, `text`, `bytes`, `address`, `path`, `image`, 역할. 타입 낱말 `voltage current power resistance frequency duration temperature ratio` | 설계 5장, 6.8절 |
| 벤더 고유 동작은 힌트로 알린다 | 설계 5장 |
| 넓힌 표면: 값 타입과 값, `Tolerance`, 범위 조각, `Severity::Hint`, 프로필 진단 데이터, 차원 넷, 단위 선언과 차원 낱말, `Rating`, `AddressRange` | 꾸러미 S2-C 계획 3.1절, 2절 16·20번. 부록 A 2절, 부록 B D-3.4 |
| `Hint`(OD-21). 범위 조각의 철자(OD-27). 팩 차원은 한정 이름이고 `Dimension`은 `Copy`를 잃는다, 2단계의 팩 단위는 타입 파일에서만(OD-41 (a)(i)). `kB`는 1000배, `degC`와 `K`를 섞으면 타입 있는 오류(OD-42 (a)). 단위 기호의 타입 낱말(OD-45). 한 번의 호출로 모든 팩의 단위, 두 번 선언된 것은 둘 다 거부 | 꾸러미 S2-C의 결정(`decisions.md` 1절)과 계획 3.1절 |

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다.

```rust
// 십진수
pub struct Decimal { /* 비공개: mantissa: i128, scale: u8 */ }             // + Copy, Hash. 순서 없음
pub enum DecimalError { Syntax { at: usize }, TooPrecise, Overflow, Inexact, DivisionByZero }
impl Decimal {
    pub const MAX_SCALE: u8 = 30;
    pub fn from_parts(mantissa: i128, scale: u8) -> Option<Decimal>;
    pub fn mantissa(&self) -> i128;
    pub fn scale(&self) -> u8;
    pub fn parse(text: &str) -> Result<Decimal, DecimalError>;
    pub fn cmp_value(&self, other: &Decimal) -> std::cmp::Ordering;
    pub fn checked_add(&self, other: &Decimal) -> Result<Decimal, DecimalError>;
    pub fn checked_sub(&self, other: &Decimal) -> Result<Decimal, DecimalError>;
    pub fn checked_mul(&self, other: &Decimal) -> Result<Decimal, DecimalError>;
    pub fn checked_div(&self, other: &Decimal) -> Result<Decimal, DecimalError>;
}

// 단위와 양
#[non_exhaustive] pub enum Dimension { Voltage, Current, Power, Resistance, Frequency, Duration, Ratio,
    Temperature, Data, DataRate, Pack(TypeName) }                           // + Hash. Copy가 아니다
pub struct Unit { pub symbol: String, pub dimension: Dimension, pub factor: Decimal }
pub struct UnitTable { /* 비공개 */ }
pub struct UnitDecl { pub symbol: String, pub dimension: String, pub factor: Decimal }
#[non_exhaustive] pub enum UnitProblem {
    SymbolInvalid { pack: TypeName, symbol: String }, FactorNotPositive { pack: TypeName, symbol: String },
    DimensionUnknown { pack: TypeName, symbol: String, dimension: String },
    SymbolTaken { symbol: String, packs: Vec<TypeName> }, DimensionTaken { dimension: TypeName, packs: Vec<TypeName> },
    BaseMissing { pack: TypeName, dimension: TypeName } }
impl UnitTable {
    pub fn product() -> UnitTable;
    pub fn units(&self) -> &[Unit];
    pub fn lookup(&self, symbol: &str) -> Option<&Unit>;
    pub fn with_units(&self, declared: &[(&TypeName, &[UnitDecl])]) -> (UnitTable, Vec<UnitProblem>);
    pub fn dimension_named(&self, word: &str) -> Option<Dimension>;
    pub fn dimension_name(&self, dimension: &Dimension) -> Option<&str>;
}
pub struct Quantity { pub value: Decimal, pub unit: Unit }
pub enum QuantityError { DimensionMismatch { left: Dimension, right: Dimension }, Number(DecimalError),
    TemperatureScales { left: String, right: String }, ToleranceBelowZero, RatioOfTemperature }
pub enum QuantityParseError { Number(DecimalError), UnitMissing, UnitUnknown { symbol: String }, Trailing { at: usize } }
impl Quantity {
    pub fn parse(text: &str, units: &UnitTable) -> Result<Quantity, QuantityParseError>;
    pub fn to_base(&self) -> Result<Decimal, QuantityError>;
    pub fn compare(&self, other: &Quantity) -> Result<std::cmp::Ordering, QuantityError>;
    pub fn convert(&self, to: &Unit) -> Result<Quantity, QuantityError>;
    pub fn checked_add(&self, other: &Quantity) -> Result<Quantity, QuantityError>;
    pub fn checked_sub(&self, other: &Quantity) -> Result<Quantity, QuantityError>;
    pub fn to_nanos(&self) -> Result<Nanos, QuantityError>;
}

// 허용 오차, 정격, 주소 범위
pub struct Tolerance { pub center: Quantity, pub tolerance: Quantity }
impl Tolerance { pub fn bounds(&self) -> Result<(Quantity, Quantity), QuantityError>; }
pub struct Rating { pub kind: Name, pub min: Option<Quantity>, pub max: Quantity }
pub struct AddressRange { pub first: u64, pub last: u64 }                  // + Copy, Hash

// 이름
pub struct Name(String);                                                    // + Hash, PartialOrd, Ord
impl Name { pub fn new(text: &str) -> Option<Name>; pub fn as_str(&self) -> &str; }
pub struct TypeName(String);                                                // + Hash, PartialOrd, Ord
impl TypeName { pub fn new(text: &str) -> Option<TypeName>; pub fn as_str(&self) -> &str; }
pub struct TypeId { pub name: TypeName, pub major: u32 }                    // + Hash, PartialOrd, Ord
impl TypeId { pub fn parse(text: &str) -> Option<TypeId>; }

// 값
#[non_exhaustive] pub enum ValueType { Quantity(Dimension), Int, Bool, Text, Enum(Vec<Name>),
    Bytes, Address, Path, Image, Role(TypeName), Unit,
    AnyQuantity, Like(Name), LikeUnit(Name) }                              // 셋은 CALC-N1(ADR 0059): 코드 명령만
#[non_exhaustive] pub enum Value { Quantity(Quantity), Int(i128), Bool(bool), Text(String), Word(Name),
    Bytes(Vec<u8>), Address(u64), Path(String), Role(Name), Unit(Unit) }

// 라벨
pub enum EffectClass { Observe, Setpoint, Stimulate, Energize, DeEnergize, Destructive, Unguarded }   // + Copy, Hash
pub enum Origin { Commanded, Acknowledged, CommandedUnconfirmed, SetpointReadback, Measured, Unknown, Computed }   // + Copy, Hash. Computed: CALC-N1
pub enum Source { Simulated, Bench }                                        // + Copy, Hash
pub enum ClockName { Engine, Adapter, Device, Virtual }                     // + Copy, Hash
#[non_exhaustive] pub enum InconclusiveReason { PausedInWindow, NoSample, EdgeStraddle, ObservationGap, TooFewSamples, WeakOrigin, NoOperator, OperatorTimeout, SamplesLost }   // + Copy, Hash
#[non_exhaustive] pub enum NotEvaluatedReason { EarlierFailure, EarlierError, Stopped,   // + Copy, Hash. Stopped: FX-ENG2
    SafetyRequested, ControlLost, PortLost, IdleExpired, PauseExpired, SafePlanUnstored, Suspended,
    IdentityMismatch, RunError }                                                            // FX-ENG5: 그 밖의 끝
#[non_exhaustive] pub enum SkipReason { NotApplicable, FeatureMissing }      // + Copy, Hash
pub enum Verdict { Pass, Fail, Inconclusive(InconclusiveReason), NotEvaluated(NotEvaluatedReason), Error, Skipped(SkipReason), Aborted, NoVerdict }   // + Copy, Hash
pub enum VerdictKind { Pass, Fail, Inconclusive, NotEvaluated, Error, Skipped, Aborted, NoVerdict }   // + Copy
// EffectClass, Origin, Source, ClockName, InconclusiveReason, NotEvaluatedReason, SkipReason, VerdictKind 각각:
//     pub fn as_str(&self) -> &'static str;
//     pub fn parse(text: &str) -> Option<Self>;
impl Origin { pub const ALL: [Origin; 7]; pub fn is_weak(&self) -> bool; pub fn rank(&self) -> Option<u8>;
    pub fn at_most(&self, ceiling: &Origin) -> bool; pub fn table_place(&self) -> u8; }   // CALC-N1
impl Verdict {
    pub fn kind(&self) -> VerdictKind;
    pub fn reason(&self) -> Option<&'static str>;
    pub fn from_parts(kind: VerdictKind, reason: Option<&str>) -> Option<Verdict>;
    pub fn weight(&self) -> Option<u8>;
}

// 시각, 다이제스트, 단계 참조
pub struct Nanos(pub u64);                                                  // + Copy, Hash, PartialOrd, Ord
pub struct TimeSpan { pub start: Nanos, pub end: Nanos }                    // + Copy
pub struct TimeInterval { pub earliest: Option<Nanos>, pub latest: Nanos }  // + Copy
pub struct Digest(String);                                                  // + Hash
impl Digest { pub fn new(text: &str) -> Option<Digest>; pub fn as_str(&self) -> &str; pub fn hex(&self) -> &str; }
pub struct StepRef { pub input: Digest, pub line: u32, pub path: Vec<ScopeSeg> }   // + Hash
#[non_exhaustive] pub enum ScopeSeg { File, Test(u32), Setup, Teardown, Step(u32), Call(u32), Iter(u32) }   // + Copy, Hash
impl ScopeSeg { pub fn as_text(&self) -> String; pub fn parse(text: &str) -> Option<ScopeSeg>; }

// 주석과 진단
pub struct LimitNote { pub limit: String, pub limit_kind: Name, pub bound: Quantity, pub got: Quantity, pub from: String }
pub struct Detail { pub kind: String, pub text: Option<String> }
pub enum Severity { Error, Warning, Unresolved, Hint }                      // + Copy. as_str, parse
pub enum Layer { Syntax, Structure, Binding }                               // + Copy. as_str, parse
pub struct DiagnosticKind(pub &'static str);                                // + Copy
#[non_exhaustive] pub enum DiagnosticData { None, Limit(LimitNote), Profile { profile: Name, limit: Option<LimitNote> },
    SafeOrder { profile: Name, role: Name }, File { input: Digest } }       // 뒤의 둘: 꾸러미 S2-C3의 수정 회차(14.3절)
pub struct Diagnostic { pub severity: Severity, pub layer: Layer, pub kind: DiagnosticKind, pub range: ByteRange,
    words: LocalizedText, pub data: DiagnosticData }                         // Clone, Debug. PartialEq와 Eq는 손으로: 글을 견주지 않는다. 글은 비공개(꾸러미 UXR-FIN2)
impl Diagnostic {                                                            // 꾸러미 UXR-L1, UXR-L3, UXR-FIN2(9.2절)
    pub fn paired(severity: Severity, layer: Layer, kind: DiagnosticKind, range: ByteRange,
        text: LocalizedText, data: DiagnosticData) -> Diagnostic;           // 지적을 짓는 하나의 문: 두 언어의 글
    pub fn reword(&mut self, text: LocalizedText);                           // UXR-L3: 두 언어의 글을 함께 바꾼다
    pub fn message_in(&self, language: Language) -> &str;
    pub fn words(&self) -> &LocalizedText;                                   // UXR-FIN2: 두 언어의 글 그대로
}                                                                            // 이 크레이트 밖(시험, fixture 포함)에서는 리터럴로 짓지 못한다(9.2절)

// 원문 표지(꾸러미 UXR-L2, 아래 「UXR-C1」의 「화면 쪽」)
pub enum RawSource { Unnamed, Os, Device, Parser, Pack, Agent, Engine }    // language 모듈. + Copy, Hash
impl RawSource {
    pub const fn word(self) -> StatusWord;                                 // RawText, OsRawText, DeviceRawText, ParserRawText, PackRawText, AgentRawText, EngineRawText
    pub fn marked_in(self, language: Language, text: &str) -> String;      // `{표지}: {글}`
}
impl LocalizedText { pub fn raw_marked(source: RawSource, text: &str) -> LocalizedText; }   // 두 언어의 `{표지}: {글}`
pub struct Decoded<T> { pub value: Option<T>, pub diagnostics: Vec<Diagnostic> }
pub struct Spanned<T> { pub value: T, pub range: ByteRange }

// 트리
pub struct Tree { pub root: TreeTable }
pub struct TreeTable { pub range: ByteRange, pub entries: Vec<TreeEntry> }
pub struct TreeEntry { pub key: String, pub key_range: ByteRange, pub value: TreeValue }
pub struct TreeValue { pub range: ByteRange, pub kind: TreeKind }
pub enum TreeKind { Text(String), Integer(i128), Bool(bool), Other { raw: String }, Array(Vec<TreeValue>), Table(TreeTable) }
impl TreeTable { pub fn get(&self, key: &str) -> Option<&TreeEntry>; }
```

`ByteRange`는 `hbs_text`의 것이다. 이 크레이트는 다시 내보내지 않는다.

`as_str`과 `parse`가 있는 것은 계획 3.2절이 철자를 적은 열거뿐이다. `Dimension`에는 없다. 차원의 타입 낱말은 단위 표가 준다(`dimension_named`, `dimension_name`, 4.5절). 타입 파일의 나머지 인자 타입 낱말(`int`, `bytes`, 열거, 역할의 타입 이름, …)을 `ValueType`으로 옮기는 표는 그 낱말을 읽는 계약 17과 그것을 넓히는 계약 24의 것이다.

- `Display` 구현은 셋이다: `Decimal`(3.2절), `Quantity`(4.3절), `TypeId`(5절). 출력은 그 절에 적힌 글 그대로다.
- 오류 열거(`DecimalError`, `QuantityError`, `QuantityParseError`)와 `UnitProblem`에는 `Display`가 없고, 그래서 `std::error::Error` 구현도 없다. (7단계: 한국어만 내던 `QuantityParseError`의 `Display`가 이 문장과 달리 남아 있었고, 모니터의 수동 폼이 그 글을 영어 화면에도 보였다. S7-LANG4가 그것을 지우고 `QuantityParseError::message_in(Language) -> String`을 두었다: 단위가 없는 양(Quantity has no unit), 알 수 없는 단위 {기호}(Unknown unit {symbol}), 단위 뒤에 남은 글자 · 바이트 {n}(Trailing text after unit · byte {n}), 수 형식 확인 필요 · 바이트 {n}(Invalid number · byte {n}), 소수 자릿수가 한도를 넘음(Too many decimal places), 수 범위를 넘음(Number out of range), 정확한 수로 나타낼 수 없음(Number cannot be represented exactly), 0으로 나눌 수 없음(Cannot divide by zero). DUT 편집기가 쓰던 같은 짝을 옮긴 것이고 두 화면이 이것을 부른다.) 이것은 정해진 것이다: 순수 크레이트는 오류 열거에 `Display`를 주지 않는다. 사용자가 보는 글은 그것을 보이는 층이 가진다: `hbs run`이 알릴 수 있는 읽기, 복호, 사용 오류의 한국어 글은 계약 21의 `hbs_cli.md`가 표로 가지고, CLI가 오류 값을 그 표에 대응시킨다. 그 밖의 어디도 오류 값을 사용자에게 출력하지 않는다.

### 2.1 넓힘의 골격과 모양 바뀜

계약을 병합할 때 넓힌 부분 가운데 `UnitTable::with_units`와 `Tolerance::bounds`는 "이 단계에 없음"(`UnitProblem::NotInThisStage`, `QuantityError::NotInThisStage`)을 돌려주는 골격이었고, `UnitTable::product()`는 1단계의 스물여섯 단위였고, `compare`, `convert`, `checked_add`, `checked_sub`는 온도 규칙을 보지 않았다. 나머지(새 타입과 새 갈래, `ScopeSeg`의 `as_text`와 `parse`, `Severity::Hint`의 철자, `dimension_named`, `dimension_name`, fixture `type_name`, `celsius`)는 그때부터 동작했다.

- 구현 꾸러미 S2-N1이 4.1절의 넓힌 제품 표, 4.4절의 온도 규칙, 4.6절의 `with_units`, 4.7절의 `bounds`를 채우고 `NotInThisStage` 두 갈래를 없앴다. `QuantityError`에는 4.7절의 `ToleranceBelowZero`와 `RatioOfTemperature`를 더했다. 1단계 표를 고정한 시험(`tests/unit/`의 `the_product_table_is_the_stage_1_table_in_its_order`, `lookup_knows_only_the_listed_spellings`의 온도와 자료 줄, 그리고 같은 넘김으로 받아들인 `every_dimension_has_one_unit_with_the_factor_one_except_the_ratio`)은 넓힌 표의 시험으로 바뀌었다(꾸러미 S2-C 결정 14절).
- 계약 행 a1의 병합 때 `QuantityError`를 빠짐없이 가리는 하류의 `match`(`hbs_plan` `src/action.rs`, `hbs_simhost` `src/text.rs`)는 넓힘이 더한 갈래를 와일드카드 한 갈래로 받았다. 그래서 S2-N1이 스텁 갈래를 없애고 `ToleranceBelowZero`와 `RatioOfTemperature`를 더해도 하류를 고칠 일이 없었다. 그 와일드카드는 지금 없다: 꾸러미 S2-C3의 행 h1(`hbs_plan`)과 행 i2(`hbs_simhost`)가 갈래마다 종류나 글을 주었다(꾸러미 S2-C 결정 11절, 14절, 15절). 지금 이 열거를 가리는 하류의 `match`는 `hbs_plan` `src/value.rs`의 `quantity_fault`와 `hbs_simhost` `src/text.rs`의 `quantity` 둘이고, 둘 다 갈래마다 하나다: 갈래가 늘면 컴파일되지 않는다(`hbs_plan.md` 4.3절). 오류를 값으로 지니기만 하는 곳(`hbs_bench`의 `Compare`, `hbs_sim`의 `Value`)은 가리지 않는다.

모양 바뀜(계획 W-3). `#[non_exhaustive]`인 열거(`Dimension`, `ValueType`, `Value`, `ScopeSeg`, `DiagnosticData`)의 새 갈래와 새 타입, 새 함수는 더하기일 뿐이다. 꾸러미 S2-C3의 행 h1이 더한 `Value::Unit`(결정 23절 4)도 그렇다. 그 밖의 바뀜과 이 계약의 행이 고친 하류:

| 바뀜 | 하류에서 고친 곳 |
|---|---|
| `Dimension`이 `Copy`를 잃었다(팩 차원이 이름을 가진다, OD-41 (i)) | `hbs_bench` `src/decode_profile.rs`, `hbs_catalog` `src/members.rs`, `hbs_plan` `src/value.rs`, `hbs_sim` `src/condition.rs`(내부 타입 `Kind`, `Left`도 `Copy`를 잃었다), `src/setup.rs`, `tests/premises/`. 복사를 `clone`이나 빌림으로 바꿨을 뿐이고 동작은 같다 |
| `QuantityError`에 `TemperatureScales`와 `NotInThisStage`(이 열거는 `#[non_exhaustive]`가 아니다) | 그때 `hbs_plan` `src/action.rs`와 `hbs_simhost` `src/text.rs`의 `match`에 와일드카드 한 갈래. 1단계 입력에서는 둘 다 나오지 않는다. 그 와일드카드는 뒤에 없어졌다(위 둘째 항목) |
| `Severity`에 `Hint`(이 열거는 `#[non_exhaustive]`가 아니다) | `hbs_simhost` `src/text.rs`의 `findings`: 경고만 빼던 거르개를 오류(`Error`, `Unresolved`)만 고르는 거르개로 바꿨다. 그대로였다면 힌트를 오류로 적었을 것이다. `hbs_cli`의 진단 줄(`hint[<종류>]`로 쓴다), 오류 셈(`Error`만), 기록에 드는 진단(`Error`, `Unresolved`만), `hbs_plan::Plan::into_runnable`(`Error`, `Unresolved`만 멈춘다)은 고칠 것이 없었다 |

## 3. 십진수 `Decimal`

### 3.1 값과 같음

- 값은 `mantissa / 10^scale`이다. `scale`은 소수점 뒤의 자릿수이고 0 이상 `MAX_SCALE`(30) 이하다. `mantissa`는 `i128`의 모든 값이 될 수 있다.
- 자릿수는 쓴 그대로 남는다. `12`는 (12, 0)이고 `12.0`은 (120, 1)이다.
- `==`와 `Hash`는 철자의 같음이다: mantissa와 scale이 둘 다 같아야 같다. `12 == 12.0`은 거짓이다.
- 수의 순서는 `cmp_value`다. `Ord`와 `PartialOrd`는 없다. 철자의 순서를 수의 순서로 잘못 쓰는 일을 막으려는 것이다.
- 0에는 부호가 없다. mantissa가 0이면 0이다.
- `from_parts(mantissa, scale)`는 `scale`이 30을 넘으면 `None`이다. 그 밖에는 언제나 값이다.

### 3.2 글 표현

`Decimal::parse(text)`가 받는 글:

```
number = [ "+" | "-" ] digits [ "." digits ]
digits = DIGIT { DIGIT }                      # ASCII 0-9
```

- 소수점이 있으면 양쪽에 숫자가 있어야 한다. `.5`와 `5.`는 받지 않는다.
- 정수부는 `0` 하나이거나 0이 아닌 숫자로 시작한다. `012`, `00`, `00.5`, `-01`은 받지 않는다.
- 그 밖의 글자는 받지 않는다: 공백, `_`, `0x`, `0b`, 지수(`1e3`), ASCII가 아닌 숫자.
- 결과의 mantissa는 부호와 모든 숫자를 이은 정수이고, scale은 소수점 뒤 숫자의 수다. `-0`, `+0`, `-0.0`의 mantissa는 0이다.

오류는 이 순서로 본다.

1. 글이 위 문법이 아니면 `Syntax { at }`. `at`은 글의 앞부분 가운데, 받아들이는 수의 앞부분이 될 수 있는 가장 긴 것의 바이트 길이다. 글이 너무 일찍 끝났으면 `at`은 글의 길이다.
2. 소수점 뒤의 숫자가 30개를 넘으면 `TooPrecise`.
3. mantissa가 `i128`에 들어가지 않으면 `Overflow`.

| 글 | 결과 |
|---|---|
| `12` | (12, 0) |
| `12.0` | (120, 1) |
| `0.25` | (25, 2) |
| `-0.005` | (-5, 3) |
| `+5` | (5, 0) |
| `-0.0` | (0, 1) |
| (빈 글), `abc`, `.5` | `Syntax { at: 0 }` |
| `+`, `012`, `1 V`, `1e3`, `--1` | `Syntax { at: 1 }` |
| `1.`, `1..2` | `Syntax { at: 2 }` |
| `1.5x` | `Syntax { at: 3 }` |

`Display`의 출력:

- mantissa가 음수면 `-`가 먼저 온다. `+`는 쓰지 않는다.
- 그다음은 mantissa 절댓값의 십진 숫자다. `scale`이 0이면 그것이 전부다.
- `scale`이 0보다 크면 숫자의 왼쪽에 `0`을 채워 `scale + 1`자리 이상으로 만들고, 끝의 `scale`자리 앞에 `.`을 넣는다. 그래서 소수점 뒤는 정확히 `scale`자리이고 정수부는 한 자리 이상이다.

| 값 | 출력 |
|---|---|
| (12, 0) | `12` |
| (120, 1) | `12.0` |
| (25, 2) | `0.25` |
| (-5, 3) | `-0.005` |
| (0, 0) | `0` |
| (0, 2) | `0.00` |

왕복:

- 모든 값 `d`에 대해 `parse(d의 출력) == Ok(d)`다.
- `parse`가 받은 글 `t`가 표준 철자이면 그 결과의 출력은 `t`다. 표준 철자는 `Display`가 내는 글이다: `+`가 없고, 값이 0일 때 `-`가 없다. 표준이 아닌 글(`+5`, `-0`)은 값으로는 읽히고 출력은 표준 철자다.

### 3.3 비교 `cmp_value`

- 자릿수와 무관한 수의 순서다. `cmp_value(12, 12.0)`은 `Equal`이다.
- 모든 값의 쌍에 답이 있다. 실패하지 않고, 어떤 값에서도 `i128`의 범위를 넘는 계산 때문에 틀리지 않는다.
- `a.cmp_value(&b)`는 `b.cmp_value(&a)`의 반대다.

### 3.4 계산과 결과의 자릿수

계산은 정확하거나 오류다. 반올림하지 않는다. 결과의 자릿수는 규칙으로 정해진다. 손으로 쓴 기준 파일이 결과의 철자를 적기 때문이다.

| 연산 | 결과의 scale | 오류 |
|---|---|---|
| `checked_add`, `checked_sub` | 두 scale 가운데 큰 쪽 | `Overflow` |
| `checked_mul` | 두 scale의 합. 30을 넘으면 결과의 끝자리 0을 30 이하가 될 때까지 뗀다 | 0을 다 떼어도 30을 넘으면 `TooPrecise`. `Overflow` |
| `checked_div` | 나뉘는 수의 scale 이상이면서 몫이 정확한 가장 작은 scale | 나누는 수가 0이면 `DivisionByZero`. 30 이하의 어느 scale에서도 몫이 정확하지 않으면 `Inexact`. `Overflow` |

- 계산은 `i128`의 검사하는 연산(checked)으로 한다. 계산 도중의 값(scale을 맞춘 피연산자, 곱, 몫을 구하는 중간값)이 `i128`을 넘으면, 마지막 결과가 들어가더라도 `Overflow`다. 어느 입력이 중간값에서 넘는지는 구현의 시험이 정한다. 기준 파일은 그 경계에 기대지 않는다.
- `Overflow`는 그 scale에서 결과의 mantissa가, 또는 위의 중간값이 `i128`에 들어가지 않는다는 뜻이다.
- `Inexact`는 30 이하의 scale 안에 정확한 몫이 없다는 뜻이다: 몫이 끝나지 않는 소수이거나 30자리를 넘겨야 정확한 경우다.
- 0으로 나누기는 `Inexact`가 아니고 따로 된 오류 `DivisionByZero`다. 나뉘는 수가 0이어도 그렇다(`0 / 0`).

| 식 | 결과 |
|---|---|
| `0.1 + 0.2` | `0.3` |
| `1 + 0.50` | `1.50` |
| `12 - 0.5` | `11.5` |
| `0.5 * 0.2` | `0.10` |
| `1 / 4` | `0.25` |
| `1.000 / 4` | `0.250` |
| `6 / 3` | `2` |
| `1 / 3` | `Inexact` |
| `1 / 0` | `DivisionByZero` |

## 4. 단위와 양

### 4.1 차원과 단위

- `Dimension`은 단위가 재는 것이다. 제품의 차원은 열이다: 1단계의 일곱과 `Temperature`, `Data`(자료의 양), `DataRate`(시간당 자료). `#[non_exhaustive]`다.
- `Pack(이름)`은 팩이 선언한 차원이다. 이름은 한정 이름 `<팩 id>.<낱말>`이다(`acme.speed`). 표 안의 자리가 아니라 선언된 이름 자체이므로 같은 이름의 팩 차원은 어느 표에서나, 어느 표에도 없어도 같은 값이다. 그래서 두 레지스트리나 두 세대의 값이 뜻으로 견주어진다. 이 이름 때문에 `Dimension`은 `Copy`가 아니다(`Hash`는 그대로다). 팩 차원은 이름의 마지막 낱말이 제품 낱말이어도 제품 차원이 아니다(`acme.voltage`는 `Voltage`가 아니다).
- `Unit`은 철자 하나다. `factor`는 그 단위의 수에 곱하면 그 차원의 기준 단위의 수가 되는 값이다.
- 철자는 ASCII이고 대소문자를 가린다. 하나하나 나열한다. 접두어를 규칙으로 곱하지 않는다: `Ms`, `MV`는 없다.

제품 단위 표. `UnitTable::product()`가 주고, `units()`는 이 순서다.

| 차원 | 철자 (`factor`의 mantissa, scale) | 기준 단위 |
|---|---|---|
| `Voltage` | `uV` (1, 6), `mV` (1, 3), `V` (1, 0), `kV` (1000, 0) | `V` |
| `Current` | `uA` (1, 6), `mA` (1, 3), `A` (1, 0) | `A` |
| `Power` | `mW` (1, 3), `W` (1, 0), `kW` (1000, 0) | `W` |
| `Resistance` | `mohm` (1, 3), `ohm` (1, 0), `kohm` (1000, 0), `Mohm` (1000000, 0) | `ohm` |
| `Frequency` | `Hz` (1, 0), `kHz` (1000, 0), `MHz` (1000000, 0), `GHz` (1000000000, 0) | `Hz` |
| `Duration` | `ns` (1, 9), `us` (1, 6), `ms` (1, 3), `s` (1, 0), `min` (60, 0), `h` (3600, 0) | `s` |
| `Ratio` | `%` (1, 2), `ppm` (1, 6) | 단위 없는 수 |
| `Temperature` | `degC` (1, 0), `K` (1, 0) | 없다. 영점이 달라 배율 하나로 잇지 못한다(4.4절) |
| `Data` | `bit` (1, 0), `byte` (8, 0), `kB` (8000, 0), `MB` (8000000, 0) | `bit` |
| `DataRate` | `bps` (1, 0), `kbps` (1000, 0), `Mbps` (1000000, 0) | `bps`(초당 비트) |

- 넓힌 표는 1단계의 스물여섯 뒤에 이 아홉을 이 순서로 붙인 서른다섯이다. 1단계 단위의 자리와 값은 바뀌지 않는다.
- `kB`와 `MB`는 1000배다(`1 kB` = `1000 byte`). 1024배가 아니다(결정 OD-42 (a)).
- `factor`의 철자도 계약이다. `Unit`의 `==`가 `factor`를 철자로 견주기 때문이다.
- `lookup(symbol)`은 철자가 정확히 같은 단위다. 없으면 `None`이다.
- 표를 만드는 공개 길은 `product()`와 `with_units`(4.6절)다.

### 4.2 양

- `Quantity`는 수와 단위다. 단위 없는 양은 없다. 기본 단위도 없다.
- `==`는 수의 철자와 단위가 모두 같을 때 참이다. `1 V == 1000 mV`는 거짓이고 `12 V == 12.0 V`도 거짓이다. 크기의 비교는 `compare`다.
- 필드는 공개다. 값과 단위를 그대로 짝지을 뿐이고 확인하는 것이 없다.

### 4.3 양의 글 표현

`Quantity::parse(text, units)`는 `12 V`와 `12V`를 둘 다 받는다. 글을 앞에서부터 셋으로 나눈다.

1. 수 부분: 글의 맨 앞에서 `+`, `-`, 숫자, `.`이 이어지는 가장 긴 구간. `Decimal::parse`로 읽는다. 오류는 `Number(그 오류)`다. 수 부분이 글의 맨 앞이므로 `Syntax`의 `at`은 글에서의 위치다.
2. 공백: U+0020이 0개 이상.
3. 단위 부분: 그다음에서 U+0020이 아닌 바이트가 이어지는 가장 긴 구간. 비어 있으면 `UnitMissing`이다. `units`에 그 철자가 없으면 `UnitUnknown { symbol }`이고 `symbol`은 쓴 그대로다.

단위 부분 뒤에 무엇이든 남으면 `Trailing { at }`이다. `at`은 단위 부분 바로 다음 바이트의 위치다. 오류는 위의 순서로 본다: 수, 단위 없음, 모르는 단위, 남은 글.

| 글 | 결과 |
|---|---|
| `12 V`, `12V` | 12 `V` |
| `0.25 A` | 0.25 `A` |
| `100  ms` | 100 `ms` |
| `12`, `12 ` | `UnitMissing` |
| `V`, ` 12 V` | `Number(Syntax { at: 0 })` |
| `1.5.2 V` | `Number(Syntax { at: 3 })` |
| `12 Ms` | `UnitUnknown { symbol: "Ms" }` |
| `1e3 V` | `UnitUnknown { symbol: "e3" }` |
| `12 V x`, `12 V ` | `Trailing { at: 4 }` |

`Display`의 출력은 `<수의 출력> <철자>`다. 사이는 U+0020 하나다(설계 6.3절의 띄운 표준 표기). 표준 철자의 양을 읽어 출력하면 같은 글이다.

### 4.4 양의 계산

`value`를 v, 단위의 `factor`를 f로 적는다. 곱과 몫은 정확한 수로 따진다. 계산 도중의 값은 3.4절과 같이 `i128`의 검사하는 연산으로 구하고, 넘으면 `Number(Overflow)`다.

| 함수 | 결과 | 오류 |
|---|---|---|
| `to_base()` | 기준 단위의 수 v × f. scale은 v의 scale 이상이면서 그 수가 정확한 가장 작은 값 | `Number(Inexact)`, `Number(Overflow)` |
| `convert(to)` | 단위가 `to`이고 수가 v × f ÷ `to.factor`인 양. scale은 v의 scale 이상이면서 그 수가 정확한 가장 작은 값 | 차원이 다르면 `DimensionMismatch`. `to.factor`가 0이면 `Number(DivisionByZero)`. `Number(Inexact)`, `Number(Overflow)` |
| `compare(other)` | 두 양을 기준 단위로 본 수의 순서 | 차원이 다르면 `DimensionMismatch`. `to_base`의 오류 |
| `checked_add(other)`, `checked_sub(other)` | `other`를 `self`의 단위로 `convert`한 뒤 수를 더하거나 뺀 양. 단위는 `self`의 것 | 차원이 다르면 `DimensionMismatch`. `convert`와 수 계산의 오류는 `Number(..)` |
| `to_nanos()` | 시간의 양을 ns로 센 값 | `Duration`이 아니면 `DimensionMismatch`. ns의 정수배가 아니면 `Number(Inexact)`. 0 이상 `u64::MAX` 이하가 아니면 `Number(Overflow)` |

- `DimensionMismatch { left, right }`의 `left`는 `self`의 차원이다. `right`는 상대(`other`나 `to`)의 차원이고, `to_nanos`에서는 `Dimension::Duration`이다.
- 차원이 다른 비교는 오류다. 거짓이나 어떤 순서로 답하지 않는다.
- 정확하지 않은 변환은 오류다. 가까운 값으로 답하지 않는다.
- 제품 단위 표에는 `factor`가 0인 단위가 없다. 그러나 `Unit`의 필드는 공개라 그런 단위를 손으로 만들 수 있다. 그런 단위로(`to`로) `convert`하면 `Number(DivisionByZero)`다. 3.4절의 0으로 나누기와 같은 갈래이고 `Number(Inexact)`가 아니다. `self`의 단위로 `convert`하는 `checked_add`와 `checked_sub`도 `self`의 `factor`가 0이면 그렇다.
- `to_nanos`는 정수배가 아닌 것을 먼저 본다. 음의 시간은 `Number(Overflow)`다.
- 온도: 두 양의 차원이 `Temperature`이고 단위 철자가 다르면 `compare`, `convert`, `checked_add`, `checked_sub`는 `TemperatureScales { left, right }`다. `left`는 `self` 단위의 철자, `right`는 상대(`other`나 `to`)의 철자다. 차원을 먼저 보고(`DimensionMismatch`) 그다음에 이것을 본다. 같은 철자의 두 온도는 다른 차원과 똑같이 계산한다. `degC`와 `K`는 영점이 달라 `factor` 하나로 잇지 못하고, 이 계약은 영점을 옮기는 계산을 하지 않는다(결정 OD-42 (a)). 팩이 `temperature` 차원에 더한 단위도 이 규칙을 따른다.
- 온도의 `to_base`는 수와 `factor`의 곱이다. 단위 철자가 다른 두 온도의 `to_base`는 같은 눈금의 수가 아니다(11절).

| 식 | 결과 |
|---|---|
| `250 mA`를 `A`로 | `0.25 A` |
| `12.0 V`를 `mV`로 | `12000.0 mV` |
| `1500 mV`를 `V`로 | `1.5 V` |
| `0 A` + `250 mA` | `0.25 A` |
| `12 V` - `500 mV` | `11.5 V` |
| `250 mA`의 `to_base` | `0.25` |
| `5 min`의 `to_base` | `300` |
| `50 %`의 `to_base` | `0.5` |
| `1 V`와 `1000 mV`의 `compare` | `Equal` |
| `12 V`와 `2 A`의 `compare` | `DimensionMismatch { left: Voltage, right: Current }` |
| `100 ms`의 `to_nanos` | `Nanos(100000000)` |
| `1.5 ms`의 `to_nanos` | `Nanos(1500000)` |
| `0.5 ns`의 `to_nanos` | `Number(Inexact)` |
| `12 V`의 `to_nanos` | `DimensionMismatch { left: Voltage, right: Duration }` |
| `20 degC`와 `293 K`의 `compare` | `TemperatureScales { left: "degC", right: "K" }` |
| `20 degC`를 `K`로 | `TemperatureScales { left: "degC", right: "K" }` |
| `20 degC` + `5 degC` | `25 degC` |
| `20 degC`와 `12 V`의 `compare` | `DimensionMismatch { left: Temperature, right: Voltage }` |

### 4.5 차원의 낱말

타입 파일과 시험 글이 차원을 부르는 낱말이다(설계 6.8절).

| 낱말 | 차원 |
|---|---|
| `voltage` | `Voltage` |
| `current` | `Current` |
| `power` | `Power` |
| `resistance` | `Resistance` |
| `frequency` | `Frequency` |
| `duration` | `Duration` |
| `temperature` | `Temperature` |
| `ratio` | `Ratio` |
| `pressure` | `Pressure` (판단 D-24, 기준 `Pa`) |
| `force` | `Force` (기준 `N`) |
| `length` | `Length` (기준 `m`) |
| `mass` | `Mass` (기준 `g`) |
| `energy` | `Energy` (기준 `J`) |
| `capacitance` | `Capacitance` (기준 `F`) |
| `inductance` | `Inductance` (기준 `H`) |

- 판단 D-24(꾸러미 FX-GEN): 흔한 SI 차원 일곱을 제품 차원으로 더했다. 제품 표(`UnitTable::product()`, 4.1절의 표 끝)에는 각 차원의 기준 단위 하나만 붙는다(`Pa`, `N`, `m`, `g`, `J`, `F`, `H`, 배율 1). 다른 단위(`kPa`, `mm`, `kg`)는 팩이 그 차원의 낱말로 선언한다.

- `dimension_named(word)`는 위 표의 낱말이면 그 차원이다. 그 밖에는 이 표에 그 차원의 단위가 있는 팩 차원의 한정 이름이면 `Pack(그 이름)`이다. 그 밖의 글은 `None`이다. 대소문자를 가리고 앞뒤의 공백을 받지 않는다.
- `dimension_name(d)`는 그 역이다: 위 표의 낱말, 또는 이 표에 단위가 있는 팩 차원의 한정 이름. `Data`와 `DataRate`는 `None`이다: 설계 6.8절의 타입 낱말에 자료의 차원이 없다. 이 표에 단위가 없는 팩 차원도 `None`이다.
- 왕복: `dimension_name(d)`가 `Some(w)`이면 `dimension_named(w) == Some(d)`다.
- 표에 따라 답이 다른 것은 팩 차원뿐이다. 거부된 팩 단위만 가졌던 팩 차원은 그 표에 없으므로, 그 차원으로 선언한 인자나 필드는 그 낱말을 읽는 쪽에서 모르는 타입이 된다(계약 26: 거부된 단위를 쓰는 타입은 복호된 값 대신 문제를 가진다).

### 4.6 팩의 단위 `with_units`

팩은 단위를 그것을 쓰는 타입 파일에서 선언한다(설계 3장). 2단계에 매니페스트의 `[[unit]]`은 없다(결정 OD-41 (a)). 어느 파일의 어느 선언을 넘기는지는 계약 24와 26이 정한다.

- `UnitDecl`은 선언 하나를 쓴 그대로 담는다: `symbol`, `dimension`(제품 차원의 낱말, 또는 팩 차원의 한정 이름), 그 차원의 기준 단위에 대한 정확한 `factor`.
- `with_units(declared)`는 고른 모든 팩의 선언을 한 번에 받는다. `declared`의 원소는 팩 id와 그 팩의 선언들이다. 결과는 이 표에 받아들인 선언을 붙인 새 표와, 받아들이지 않은 선언의 문제 목록이다. 호출 전체로는 실패하지 않는다. `self`는 바뀌지 않는다.
- 아무것도 이기지 않는다: 두 번 선언된 기호나 팩 차원은 선언한 모든 팩에서 빠지고, 문제가 그 팩을 모두 든다. 한쪽에만 더하지 않는다. 각 팩의 나머지 선언은 그대로 받아들인다.
- 판단 D-24의 "차원과 배율이 같은 같은 기호의 선언은 하나"는 이 판에 없다(꾸러미 FX-GEN 보고의 요청: `hbs_simhost`의 시험이 같은 선언 둘의 거절을 박아 두었다). 한 팩의 단위가 그 팩의 모든 타입 파일에서 보이므로(`hbs_catalog.md` 16.7절) 한 팩 안에서는 단위를 한 파일에만 선언한다. 빠진 기호는 그 기호를 쓰는 자리에서 "모호하다"와 선언한 팩으로 보인다.

보는 차례. 앞 단계에서 빠진 선언은 뒤 단계에 들지 않는다.

1. 선언마다: 기호가 이름(`[A-Za-z_][A-Za-z0-9_]*`)이 아니면 `SymbolInvalid`. `factor`가 0 이하면 `FactorNotPositive`. `dimension`이 4.5절 표의 낱말이면 그 차원이고, `<그 팩 id>.<이름>` 꼴이면 `Pack(그 글)`이고, 그 밖에는 `DimensionUnknown`(글은 쓴 그대로)이다. 선언 하나에 문제는 처음 걸린 하나다.
2. 기호: 이 표에 이미 있는 기호, 또는 남은 선언 둘 이상이 가진 기호(한 팩 안에서 두 번이어도)는 `SymbolTaken { symbol, packs }`이고 그 기호의 선언은 모두 빠진다. `packs`는 그 기호를 선언한 팩을 입력 순서로 한 번씩 든다. 기호마다 문제는 하나다.
3. 팩 차원: 이 표에 이미 단위가 있는 팩 차원, 또는 입력의 두 원소 이상이 남은 선언으로 부르는 팩 차원은 `DimensionTaken { dimension, packs }`이고 그 차원의 선언은 모두 빠진다. 1번의 이름 규칙 때문에 서로 다른 두 팩은 한 팩 차원을 부르지 못한다. 같은 팩 id가 입력에 두 번 오면 여기에 걸린다.
4. 기준 단위: 남은 선언 가운데 새 팩 차원의 단위에 `factor`가 수로 1(`cmp_value`가 `Equal`)인 것이 없으면 `BaseMissing { pack, dimension }`이고 그 차원의 선언은 모두 빠진다.
5. 남은 선언은 입력 순서(원소의 순서, 그 안의 선언 순서)로 표의 끝에 붙는다.

- 문제 목록은 단계의 차례이고, 한 단계 안에서는 그 문제의 첫 선언이 입력에 나온 차례다.
- 제품 차원에 팩이 단위를 더할 수 있다(`dimension`이 `voltage`인 선언). 그 단위는 그 차원의 다른 단위와 똑같이 계산된다. `temperature`에 더한 단위는 4.4절의 온도 규칙을 따른다.
- 단위 기호와 차원 이름은 기록과 전송에 쓰는 이름이다. 기록을 읽을 때의 단위 표(머리 줄의 단위 선언으로 만든다)는 계약 29c가 정한다.

| 입력(팩 id: 선언) | 결과 표에 붙는 것 | 문제 |
|---|---|---|
| `acme`: `rpm` `acme.speed` 1, `krpm` `acme.speed` 1000 | `rpm`, `krpm` | 없음 |
| `acme`: `krpm` `acme.speed` 1000 | 없음 | `BaseMissing { pack: acme, dimension: acme.speed }` |
| `acme`: `V` `voltage` 1 | 없음 | `SymbolTaken { symbol: "V", packs: [acme] }` |
| `a`: `rpm` `a.speed` 1. `b`: `rpm` `b.speed` 1 | 없음 | `SymbolTaken { symbol: "rpm", packs: [a, b] }` |
| `acme`: `rpm` `beta.speed` 1 | 없음 | `DimensionUnknown { pack: acme, symbol: "rpm", dimension: "beta.speed" }` |
| `acme`: `r p m` `acme.speed` 1 | 없음 | `SymbolInvalid { pack: acme, symbol: "r p m" }` |
| `acme`: `rpm` `acme.speed` 0 | 없음 | `FactorNotPositive { pack: acme, symbol: "rpm" }` |

표의 팩 id는 예다. 이 크레이트의 시험(`tests/pack_units/`)은 같은 행을 팩 id `demo`로 쓴다. demo 팩의 차원은 `demo.rotation`이고(계약 30), 제품 소스와 설명 문서의 예는 그 팩을 이름으로 부르지 않는다(꾸러미 S2-C 계획 L-7, 결정 23절 18).

### 4.7 허용 오차 `Tolerance`

`v +- tol`(설계 6.3절)을 쓴 그대로 담는다. 필드를 만들 때 확인하는 것은 없다.

`bounds()`는 아래 끝과 위 끝이다. 둘 다 범위에 든다. 단위는 중심의 단위다. 정확하거나 오류이고 반올림하지 않는다.

1. 허용 오차의 차원이 중심의 차원과 같으면 절대값이다: t는 허용 오차를 중심의 단위로 `convert`한 수다(4.4절).
2. 그렇지 않고 허용 오차의 차원이 `Ratio`이면 중심의 크기에 대한 비율이다. 중심의 차원이 `Temperature`이면 `RatioOfTemperature`다. 그 밖에는 t는 중심의 수와 허용 오차의 `to_base`를 `checked_mul`한 곱이고(3.4절), 중심의 수가 0보다 작으면 그 곱의 부호를 바꾼 것이다.
3. 그 밖에는 `DimensionMismatch { left: 중심의 차원, right: 허용 오차의 차원 }`이다.
4. 허용 오차의 수가 0보다 작거나 t가 0보다 작으면 `ToleranceBelowZero`다. 허용 오차의 절댓값을 취하지 않고 두 끝을 바꾸지 않는다. 그래서 결과의 아래 끝은 위 끝보다 크지 않다. t가 0이면 두 끝은 같다. `product()`와 `with_units`의 단위는 `factor`가 0보다 크므로(4.1절, 4.6절), 허용 오차의 수가 0 이상인데 t가 0보다 작은 것은 `factor`가 0보다 작은 손으로 만든 단위에서만 온다.
5. 끝은 중심의 수에서 t를 `checked_sub`한 값과 `checked_add`한 값이다(3.4절의 자릿수). 그 계산과 1, 2번의 오류는 그대로 돌려준다(`Number(..)`, `TemperatureScales`).

- 오류는 번호의 차례로 본다: t를 구하는 1~3번의 오류가 4번보다 먼저다(`12 V +- -1 A`는 `DimensionMismatch`이고 `20 degC +- -5 %`는 `RatioOfTemperature`다).
- 중심도 비율이면 1번이 먼저다: `50 % +- 1 %`는 `49 %`부터 `51 %`까지다.
- 0보다 작은 중심에 건 비율은 그 중심의 크기에 대한 비율이다: `-12 V +- 5 %`의 t는 `0.60 V`이고 두 끝은 `-12.60 V`와 `-11.40 V`다. 음의 전원 레일을 재는 시험을 쓸 수 있어야 하기 때문이다(꾸러미 S2-C 결정 14절). 허용 오차 자체가 0보다 작으면(`-12 V +- -5 %`) 중심의 부호와 상관없이 4번대로 거절한다.
- 온도에 건 비율: 중심의 차원이 `Temperature`이고 허용 오차의 차원이 `Ratio`이면 허용 오차의 크기와 부호와 상관없이(`0 %`도) `RatioOfTemperature`다. 온도 눈금의 영점은 약속이라 비율이 눈금에 따라 달라지기 때문이다(`20 degC`의 5 %는 `293.15 K`의 5 %가 아니다. 꾸러미 S2-C 결정 14절). 팩이 `temperature` 차원에 더한 단위(4.6절)도 온도다. 온도에 건 절대 허용 오차는 1번대로 계산하고(`20 degC +- 0.5 degC`), 눈금이 다른 허용 오차는 1번의 `convert`가 `TemperatureScales`를 낸다.

| 식 | 결과 |
|---|---|
| `12 V +- 0.5 V` | (`11.5 V`, `12.5 V`) |
| `12 V +- 500 mV` | (`11.5 V`, `12.5 V`) |
| `12 V +- 5 %` | (`11.40 V`, `12.60 V`) |
| `-12 V +- 5 %` | (`-12.60 V`, `-11.40 V`) |
| `1 V +- 1 ppm` | (`0.999999 V`, `1.000001 V`) |
| `50 % +- 1 %` | (`49 %`, `51 %`) |
| `12 V +- 1 A` | `DimensionMismatch { left: Voltage, right: Current }` |
| `20 degC +- 0.5 degC` | (`19.5 degC`, `20.5 degC`) |
| `20 degC +- 1 K` | `TemperatureScales { left: "K", right: "degC" }`(1번의 `convert`가 허용 오차에서 중심의 단위로 간다) |
| `20 degC +- 5 %`, `293 K +- 5 %` | `RatioOfTemperature` |
| `1 min +- 1 s` | `Number(Inexact)` |
| `12 V +- 0 V` | (`12 V`, `12 V`) |
| `12 V +- -0.5 V`, `12 V +- -5 %`, `0 V +- -5 %`, `-12 V +- -5 %` | `ToleranceBelowZero` |
| `-12 V +- 0.5 V` | (`-12.5 V`, `-11.5 V`) |

## 5. 이름과 타입 id

- `Name`은 `[A-Za-z_][A-Za-z0-9_]*`다. ASCII이고 대소문자를 가린다(`KL30`과 `kl30`은 다른 이름이다). `new`는 글이 이 모양이 아니면 `None`이다. 글을 고치지 않는다.
- `TypeName`은 이름 하나, 또는 이름 여럿을 점 하나씩으로 이은 것이다(`supply`, `acme.chamber`). 점 앞은 팩의 이름공간이고 계약 24부터 쓴다. 빈 조각이 있으면 `None`이다.
- `TypeId`의 글 표현은 `<이름>@<major>`다(`supply@1`). `major`는 부호와 앞자리 0이 없는 십진수다(0은 `0`). `u32`에 들어가야 한다.
- `TypeId::parse`는 그 글 표현 하나만 읽는다. `supply`, `supply@`, `supply@01`, `supply@+1`, `supply@1 `는 `None`이다.
- `Display`의 출력은 `<이름>@<major>`다. `parse`가 `Some(id)`를 주는 글은 `id`의 출력과 같은 글뿐이다.
- `Name`과 `TypeName`의 순서(`Ord`)는 글의 바이트 순서다. `TypeId`는 이름을 먼저 보고, 이름이 같으면 `major`를 수로 본다. 순서는 정렬과 맵의 키에 쓰는 것이고 다른 뜻이 없다.

## 6. 값과 값 타입

- `ValueType`은 인자, 읽기의 필드, 쌍둥이 변수에 선언된 타입이다. 시간은 `Quantity(Dimension::Duration)`이다. `Enum`의 낱말은 선언한 순서다.
- `Value`는 값 하나다. 값은 자기 `ValueType`을 갖고 다니지 않는다. 선언을 가진 쪽이 값을 선언에 대어 본다.
- `Value::Word`는 열거 낱말이다. 제품은 낱말에서 뜻을 읽지 않는다(`unknown`이라는 낱말도 그렇다).
- `Value::Quantity`의 같음은 양의 같음이다(4.2절): 철자로 견준다.
- 둘 다 `#[non_exhaustive]`다.

넓힘이 더한 타입과 값(설계 5장의 인자 타입):

| `ValueType` | 뜻 | 그 값 |
|---|---|---|
| `Bytes` | 바이트열(`hex"DE AD"`) | `Value::Bytes(바이트)` |
| `Address` | 메모리 주소 | `Value::Address(u64)` |
| `Path` | 파일 경로. `'원문'`으로 쓰고 그것이 적힌 파일의 폴더가 기준이다(설계 6.3절) | `Value::Path(쓴 그대로의 글)` |
| `Image` | 올릴 이미지를 가리키는 경로 | `Value::Path`. 이미지라는 것은 타입이 말한다 |
| `Role(타입 이름)` | 그 이름의 장비 타입을 쓰는 역할 | `Value::Role(역할 이름)` |
| `Unit` | 단위 기호(엔진이 줄에서 수를 뽑는 읽기의 `unit` 인자, 결정 OD-45) | `Value::Unit(단위)`: 그 값을 읽은 단위 표의 단위 하나(기호, 차원, `factor`). 계약 14를 계약 24가 넓힌 모양이다(꾸러미 S2-C 결정 23절 4. 값의 갈래는 행 d2가 정했다) |
| `AnyQuantity` | 코드 명령의 인자 `quantity`: 어느 차원이든 양 하나(ADR 0059, 꾸러미 CALC-N1). 그 호출에서 받은 값의 차원이 그 인자의 차원이다 | `Value::Quantity`. 호출 없이 이 타입에 대는 값은 없다 |
| `Like(이름)` | 코드 명령의 인자 `like:<이름>`과 출력 `like = "<이름>"`: 그 호출에서 그 인자가 받은 값과 같은 차원의 양 | `Value::Quantity` |
| `LikeUnit(이름)` | 코드 명령의 출력 `like_unit = "<이름>"`: 그 호출에서 그 `unit` 인자가 받은 단위의 양 | `Value::Quantity`(그 단위) |

- `Value::Path`는 쓴 글이다. 기준 폴더에 대어 풀지 않았고 파일이 있는지도 모른다.
- `Value::Unit`은 표에서 찾은 단위다. 기호가 같아도 차원이나 `factor`가 다른 단위와는 다른 값이다. 표에 없는 기호의 글은 이 값이 아니다: 기록이 머리에 선언하지 않은 기호를 읽을 때의 값은 계약 29c가 `hbs_record`에 둔다(꾸러미 S2-C 결정 23절 3).
- 경로, 텍스트, 역할 이름, 낱말은 글자가 같아도 서로 다른 값이다. `Value::Address(1)`과 `Value::Int(1)`도 다르다.
- 이 타입들의 낱말(`bytes`, `address`, `path`, `image`, 단위 기호의 타입 낱말)을 읽는 표는 계약 24의 것이다.
- 따르는 세 타입(`AnyQuantity`, `Like`, `LikeUnit`)은 코드 명령의 선언만 쓴다(`hbs_catalog.md`의 「넓힌 코드 명령」). 타입 파일, 그룹의 `param`, 읽기의 필드, 쌍둥이 변수에는 서지 않는다. 그 차원은 호출이 정한다: 계획은 인자를 묶을 때(`hbs_plan.md`의 「따르는 차원과 계산 출처」), 엔진과 호스트는 받은 값을 볼 때 이 타입을 그 호출의 차원으로 푼다. 이 타입을 모르는 읽는 쪽(갈래가 `#[non_exhaustive]`인 바깥 크레이트의 와일드카드)은 어느 값도 받지 않는다: 지어낸 차원으로 받지 않는다. `declaration()`의 글은 `quantity`, `like:<이름>`, `like_unit:<이름>`이다.

### 6.1 정격과 주소 범위

- `Rating`은 한계 종류 하나(`kind`)에 대해 장비가 받을 수 있는 범위다. 열린 끝점이 알리는 것, 쌍둥이가 선언하는 것, DUT 한계와의 교집합이 받는 것이 모두 이 타입 하나다(계획 2절 20번). `min`이 `None`이면 선언된 아래 정격이 없다는 뜻이다. `None`은 0이 아니다.
- `AddressRange`는 `first`부터 `last`까지의 주소이고 양 끝을 포함한다(`first ..= last`). 이미지의 구간, `flash_regions`, 이미지 사실이 모두 이 타입 하나다(계획 2절 16번). 양 끝을 포함하므로 가장 짧은 범위는 주소 하나다.
- 두 타입 모두 평범한 데이터다. 필드가 공개이고, `first <= last`, `min <= max`, 양이 `kind`의 차원인지는 만드는 쪽이 지킨다. 이 크레이트는 보지 않는다.

## 7. 라벨

철자 표는 닫혀 있다. `parse`는 `as_str`이 주는 글만 안다. 대소문자가 다르거나 앞뒤에 공백이 붙은 글은 `None`이다. 가까운 값으로 바꾸지 않는다. 이 버전이 모르는 철자를 원문과 함께 보존하는 것은 그 글을 받은 쪽의 일이다(`quality-rules.md` FB-2).

| 열거 | 갈래와 철자 |
|---|---|
| `EffectClass` | `Observe` `observe`, `Setpoint` `setpoint`, `Stimulate` `stimulate`, `Energize` `energize`, `DeEnergize` `de_energize`, `Destructive` `destructive`, `Unguarded` `unguarded` |
| `Origin`(출처) | `Commanded` `commanded`, `Acknowledged` `acknowledged`, `CommandedUnconfirmed` `commanded_unconfirmed`, `SetpointReadback` `setpoint_readback`, `Measured` `measured`, `Unknown` `unknown`, `Computed` `computed`(꾸러미 CALC-N1, ADR 0059) |
| `Source`(원천) | `Simulated` `simulated`, `Bench` `bench` |
| `ClockName` | `Engine` `engine`, `Adapter` `adapter`, `Device` `device`, `Virtual` `virtual` |
| `VerdictKind` | `Pass` `pass`, `Fail` `fail`, `Inconclusive` `inconclusive`, `NotEvaluated` `not_evaluated`, `Error` `error`, `Skipped` `skipped`, `Aborted` `aborted`, `NoVerdict` `no_verdict` |
| `InconclusiveReason` | `PausedInWindow` `paused_in_window`, `NoSample` `no_sample`, `EdgeStraddle` `edge_straddle`, `ObservationGap` `observation_gap`, `TooFewSamples` `too_few_samples`, `WeakOrigin` `weak_origin`, `NoOperator` `no_operator`, `OperatorTimeout` `operator_timeout`, `SamplesLost` `samples_lost`(기록 판 7) |
| `NotEvaluatedReason` | `EarlierFailure` `earlier_failure`, `EarlierError` `earlier_error`, `Stopped` `stopped`(FX-ENG2: 사람의 정지가 끊은 판정 줄, 기록 판 2에만 선다. `hbs_record.md`의 기록 판 2 절), `SafetyRequested` `safety_requested`, `ControlLost` `control_lost`, `PortLost` `port_lost`, `IdleExpired` `idle_expired`, `PauseExpired` `pause_expired`, `SafePlanUnstored` `safe_plan_unstored`, `Suspended` `suspended`, `IdentityMismatch` `identity_mismatch`, `RunError` `run_error`(FX-ENG5: 정지 밖의 끝이 끊은 판정 줄, 그 끝의 철자. `hbs_record::NotRunReason`과 같은 철자다. 기록 판 3에만 서고, `port_lost`는 아직 자리가 없다. `hbs_record.md`의 「끝이 끊은 판정 줄과 뒤의 끝」) |
| `SkipReason` | `NotApplicable` `not_applicable`, `FeatureMissing` `feature_missing` |
| `Severity` | `Error` `error`, `Warning` `warning`, `Unresolved` `unresolved`, `Hint` `hint` |
| `Layer` | `Syntax` `syntax`, `Structure` `structure`, `Binding` `binding` |
| `BenchLayer` | `Shared` `shared`, `Local` `local`(계약 변경 P2-C, ADR 0057: 벤치의 값을 쓴 층. 기록 판 5의 `bench.devices[].layer`와 두 층의 합침이 쓴다) |
| `StopOn` | `Fail` `fail`, `Inconclusive` `inconclusive`, `Error` `error`(계약 변경 P2-C, ADR 0058: 실행 묶음의 중단 정책 `stop_on`의 낱말. 묶음 파일, 기록 판 5의 머리 `suite.stop_on`, 엔진이 쓴다) |

- `StopOn::stops(&self, verdict: &Verdict) -> bool`은 그 낱말이 그 판정을 멈추게 하는지다: `Fail`은 `Verdict::Fail`, `Inconclusive`는 이유와 상관없이 `Verdict::Inconclusive(_)`, `Error`는 `Verdict::Error`에서만 참이다. 그 밖의 판정(통과, 미평가, 건너뜀, 중단, 판정 없음)은 어느 낱말도 멈추게 하지 않는다. 시험: `label.rs`의 `stop_on_tests`.
- `Origin`의 갈래 `Computed`(`computed`, 계산 값의 출처, ADR 0059)는 꾸러미 CALC-N1이 더했다. 철자 표의 끝이다. 사다리(`rank`) 밖이다(7.1절). 장비의 출처가 아니다: 타입 파일의 읽기는 그것을 선언하지 않고(`origin-unknown`, `hbs_catalog.md`의 「넓힌 코드 명령」), 장비가 그 출처로 보고한 값은 상한 대조에서 받지 않는다(`at_most`). `Origin::ALL`은 철자 표의 차례이고 `table_place()`는 그 자리다(기록 판 5의 근원 목록이 한 인자 안에서 그 차례를 쓴다).

설계의 낱말과 대응:

| 열거 | 설계의 낱말 (갈래 순서대로) |
|---|---|
| `Origin` | 지령, 응답 확인, 지령(미확인), 설정값 되읽기, 측정, 알 수 없음, 계산 |
| `Source` | 시뮬레이션, 벤치 드라이버 |
| `ClockName` | 엔진, 어댑터, 장비, 가상 |
| `VerdictKind` | 통과, 실패, 판정 불가, 미평가, 오류, 건너뜀, 중단, 판정 없음 |
| `InconclusiveReason` | 창 안에서 일시 정지, 표본 없음, 가장자리에 걸침, 관측 공백, 표본 부족, 약한 근거, 운영자 없음, 운영자 응답 시간 넘김, 표본 잃음 |

### 7.1 출처

- `Source`(원천)는 호스트만 적는다. 팩이 말한 것으로 정하지 않는다.
- 출처의 순서: `unknown` < `commanded_unconfirmed` < `commanded` < `acknowledged` < `setpoint_readback` < `measured`.
- `rank()`는 이 순서의 자리다: `Unknown` 0, `CommandedUnconfirmed` 1, `Commanded` 2, `Acknowledged` 3, `SetpointReadback` 4, `Measured` 5(각각 `Some`). "어댑터는 낮출 수만 있다"를 볼 때 쓴다. 수는 견주는 데만 쓴다. 저장하거나 전송하지 않는다. `Computed`는 사다리 밖이라 `None`이다(ADR 0059, 꾸러미 CALC-N1): 다른 출처와 견주지 않는다.
- `at_most(ceiling)`은 그 출처가 상한 `ceiling` 아래에 설 수 있는지다: 둘 다 사다리 위면 `rank`가 같거나 낮을 때, 하나라도 사다리 밖이면 둘이 같을 때만 참이다. 그래서 계산 출력은 선언의 `computed`와 같음으로 대조되고, 장비가 보고한 `computed`는 어느 상한 아래에도 서지 않는다. 상한 대조는 모두 이것을 쓴다(엔진, 호스트, 연결, 적합성).
- `is_weak()`는 `Unknown`과 `CommandedUnconfirmed`에서 참이다. 약한 출처의 값에 건 조건은 참도 거짓도 아니다. `Computed`는 참이 아니다: 계산 값의 약함은 그 근원(입력의 출처)이 정한다(`hbs_engine.md`의 「계산 코드 명령」).
- 타입의 상한보다 높게 보고된 출처를 이 크레이트는 낮추지 않는다. 그것을 어떻게 다루는지는 계약 21이 정한다.

### 7.2 판정

- `Verdict`는 이유를 품는다. `VerdictKind`는 이유를 뺀 여덟 낱말이다. 기록은 낱말과 이유를 두 멤버로 쓴다.
- `kind()`는 낱말이다. `reason()`은 이유의 철자이고, 이유가 있는 셋(`Inconclusive`, `NotEvaluated`, `Skipped`)에서만 `Some`이다.
- `from_parts(kind, reason)`는 `kind()`와 `reason()`의 역이다.

  | `kind` | `reason` | 결과 |
  |---|---|---|
  | `Pass`, `Fail`, `Error`, `Aborted`, `NoVerdict` | `None` | 그 판정 |
  | 위 다섯 | `Some(..)` | `None`. 이유를 버리고 판정을 만들지 않는다 |
  | `Inconclusive`, `NotEvaluated`, `Skipped` | `Some(그 낱말의 이유 철자)` | 그 판정 |
  | 위 셋 | `None`, 또는 그 낱말의 이유가 아닌 글 | `None`. 이유를 지어내지 않는다 |

- `weight()`는 부모가 자식 가운데 가장 무거운 판정을 따를 때의 무게다: `Pass` 1, `Inconclusive` 2, `Fail` 3, `Error` 4, `Aborted` 5. 이유는 무게를 바꾸지 않는다. 수는 견주는 데만 쓴다.
- `NotEvaluated`, `Skipped`, `NoVerdict`의 무게는 `None`이다. 무게 없는 것은 0이 아니다. 가장 무거운 것을 고를 때 끼지 않는다.
- `NoVerdict`는 끝까지 돌았지만 판정 줄이 없는 테스트의 판정이다. `Pass`가 아니고 `Pass`로 바뀌지 않는다.
- 접기의 규칙(어느 줄이 테스트의 판정에 드는지, 종료 코드)은 이 크레이트에 없다. 계약 19의 것이다.

## 8. 시각, 다이제스트, 단계 참조

### 8.1 시각

- `Nanos`는 이름 붙은 시계의 시각이고 단위는 ns다. 엔진 시계와 가상 시계는 실행의 시작이 0이다.
- 시각은 시계 이름(`ClockName`)과 함께여야 뜻이 있다. 이 타입들은 수만 갖고, 그것을 담는 쪽이 시계 이름을 함께 갖는다.
- `TimeSpan`은 양 끝을 아는 구간이다(창, 호출을 보낸 때부터 응답까지). `start <= end`다. 필드가 공개이므로 만드는 쪽이 지킨다.
- `TimeInterval`은 일이 일어난 때를 경계로 적은 것이다. `earliest`가 `None`이면 "이른 쪽 경계 알 수 없음"이다. `None`은 0이 아니고 `latest`도 아니다. 이른 쪽 경계를 모르는 구간은 어느 창 안에도 들지 않는다.

### 8.2 다이제스트

- 글 표현은 `sha256:` 다음에 소문자 16진수 64자다.
- `new`는 모양만 본다. 모양이 다르면 `None`이다. `hex()`는 64자, `as_str()`은 글 전체다.
- 순수 계층은 다이제스트를 견주고, 담고, 출력한다. 계산하지 않는다. 계산은 `hbs_files`뿐이다.
- `Digest` 값이 있다는 것은 누가 그것을 바이트와 대조했다는 뜻이 아니다.

### 8.3 단계 참조

- `StepRef`는 프로세스 사이와 기록에서 계획 노드 하나를 가리키는 이름이다.
- `input`은 그 줄이 든 파일의 다이제스트, `line`은 1부터 세는 물리 줄 번호, `path`는 바깥에서 안으로 적은 범위들이다.
- `ScopeSeg`의 글 표현은 `file`, `test:<k>`, `setup`, `teardown`, `step:<k>`, `call:<line>`, `iter:<i>`다. 수는 모두 부호와 앞자리 0이 없는 십진수이고 `u32`에 든다(결정 OD-27).

  | 조각 | 수의 뜻 |
  |---|---|
  | `test:<k>` | 그 파일에서 테스트의 순번. 1부터 |
  | `step:<k>` | 그 테스트의 `step` 가운데 파일 순서로 몇째인가. 1부터(설계 14장의 `step:1`) |
  | `call:<line>` | `call` 줄이 든 파일에서 그 줄의 물리 줄 번호. 1부터. 그 호출이 펼친 그룹의 줄은 이 조각 안에 든다. 그래서 한 그룹을 두 번 부르면 단계 참조가 다르다 |
  | `iter:<i>` | 감싸는 `repeat`나 `for each`의 몇째 돌기인가. 1부터 |

- `as_text`와 `parse`는 서로 역이다. `parse(t)`가 `Some(s)`이면 `s.as_text() == t`이고, 모든 조각 `s`에 대해 `parse(s.as_text()) == Some(s)`다.
- `parse`는 모양만 본다. 그 수의 테스트, step, 줄, 돌기가 있는지는 보지 않는다. `test:0`, `step:0`은 읽히지만 아무것도 가리키지 않는다.
- 기록의 경로는 계약 29c가 `hbs_record.md` 4.1절과 함께 넓혔다(꾸러미 S2-C 결정 11절, 12절의 1. 행 d3): `hbs_wire`의 기록 줄 쓰기와 읽기가 모두 `ScopeSeg::parse`의 일곱 조각을 안다. 읽기는 `parse`가 `None`인 글만 `WrongType { field: "path" }`로 거절한다. 1단계 기록의 경로에는 앞의 넷(`file`, `test:<k>`, `setup`, `teardown`)만 있으므로 그 바이트와 읽은 값은 그대로다. 1단계 fold가 받는 경로 마디는 여전히 넷이다(`hbs_record.md` 6.1절).
- 본문의 줄은 `path`에 `setup`이나 `teardown` 조각이 없다. 어느 노드의 경로에 어느 조각을 언제 붙이는지(계획이 붙이는 `step`과 `call`, 엔진이 실행 중에 붙이는 `iter`, 펼친 줄의 `input`은 그 줄이 든 파일의 다이제스트)는 계약 25와 29의 것이다.

## 9. 주석, 진단, 두 운반 타입

### 9.1 `LimitNote`와 `Detail`

- `LimitNote`는 값 하나를 한계 하나에 댄 것이다. 정적 진단(`limit-exceeded`), 실행 중의 거부, "정격 하한 미만" 주석이 이 모양 하나를 쓴다. 그래서 셋이 한계와 값의 출처를 같은 방식으로 부른다.

  | 필드 | 내용 |
  |---|---|
  | `limit` | 한계의 이름: DUT 프로필에서 그 한계를 정한 경로(`rail.vbat.max`) |
  | `limit_kind` | 타입이 선언한 한계 종류(`voltage`) |
  | `bound` | 한계의 값 |
  | `got` | 거기에 댄 값 |
  | `from` | 값이 온 곳: `arg:<인자 이름>`, 또는 `역할.읽기.필드` |

- `Detail`은 상대가 한 말을 그대로 둔 것이다. `kind`는 전송의 철자이거나 호스트의 고정 낱말이고, `text`는 원문 발췌다. 아래쪽 어디서도 둘에서 뜻을 읽지 않는다. `text`가 `None`인 것과 빈 글인 것은 다르다.

### 9.2 진단

- `Diagnostic`은 문서 하나의 바이트 범위 하나에 대한 지적 하나다.
- `kind`는 고정된 이름이다(`unit-missing`). 이름은 그 종류를 내는 크레이트의 계약이 정한다. 이 크레이트는 이름을 하나도 정하지 않는다.
- `severity`: `Error`, `Warning`, `Unresolved`, `Hint`. "풀리지 않음"은 별도의 심각도다. `Hint`(힌트)는 알아 둘 것을 가리킨다(설계 5장: 벤더 고유 동작). 경고처럼 계획을 멈추지 않는다. 계획을 멈추는 것은 `Error`와 `Unresolved`뿐이다(계약 25). `layer`: `Syntax`(구문), `Structure`(구조), `Binding`(결합).
- `data`는 타입 있는 덧붙임이다. `None`, `Limit(LimitNote)`, `Profile { profile, limit }`, `SafeOrder { profile, role }`, `File { input }`이다. `Profile`은 그 진단을 어느 DUT 프로필에 대어 찾았는지(그 실행의 프로필, 또는 `duts` 줄이 든 프로필)를 적고, 한계에 대한 진단이면 그 한계 주석을 함께 든다. `SafeOrder`는 그 프로필의 `safe_order`와 이름 하나다: 차례가 든 이름 가운데 프로필의 역할이 아닌 것, 또는 차례가 빠뜨린 역할. `File`은 같은 입력의 다른 파일을 그 다이제스트로 든다: 그 진단이 선 파일과 다르게 선언했고 그 선언이 서는 파일이다. 메시지는 같음에 들지 않으므로, 진단이 말하는 이름과 파일은 메시지가 아니라 이 데이터로 든다. 어느 종류가 이 데이터를 쓰는지는 그 종류를 내는 계약(25)이 정한다.
- `==`는 `severity`, `layer`, `kind`, `range`, `data`를 견준다. 글은 견주지 않는다. 그래서 시험과 기준 계획이 문구에 기대지 않는다.
- **글의 모양(꾸러미 UXR-FIN2).** 글은 비공개 필드 `words: LocalizedText` 하나다. 짓는 문은 `paired`, 바꾸는 문은 `reword`, 읽는 문은 `message_in(language)`(그 언어의 글)과 `words()`(두 언어 그대로)다. 사실(`severity`, `layer`, `kind`, `range`, `data`)은 공개로 남는다: 읽는 쪽이 견주고 옮긴다(예: 범위를 고친 사본). 비공개 필드가 있으므로 이 크레이트 밖에서는 구조체 리터럴도 `..` 갱신 문법도 컴파일되지 않는다: 한 언어만의 지적과 필드로 지은 손 지적은 시험과 fixture에서도 지을 수 없다. 그것을 컴파일 실패 문서 시험(`Diagnostic`의 `compile_fail,E0451`)이 본다. 시험이 바꾼 지적이 필요하면 사본을 짓고 공개 필드를 고친다. 아래 「글의 두 생성자」, 「원문의 지적은 글의 타입이 든다」, 「모양의 결정」에서 `message`와 `translation`의 필드를 말하는 줄은 그 꾸러미 때의 모양이다.
- `range`는 그것을 낸 문서 스냅샷에서만 뜻이 있다(`hbs_text.md`).
- 파일 이름, 줄, 칸은 여기에 없다. 문서를 가진 쪽이 `range`에서 낸다.
- **글의 두 생성자(꾸러미 UXR-L1, 「UXR-C1」).** 제품이 지은 지적은 `Diagnostic::paired`로 짓는다: 영어 글이 `message`, 한국어 글이 `translation`(`Some((Korean, …))`)이다. 밖에서 온 글(제3자 해석기의 메시지, 팩이 쓴 낱말 그대로)의 지적은 `Diagnostic::raw`로 짓는다: 그 글이 `message`이고 `translation`은 `None`이다. 두 생성자는 지적의 모양을 바꾸지 않는다: 필드는 그대로 공개이고, 화면 쪽 크레이트(`hbs_workspace`, 뷰의 시험)가 아직 필드로 지적을 짓고 읽는다. 그래서 `translation: None`과 원문은 아직 타입으로 갈리지 않는다. 화면 쪽이 생성자로 옮긴 뒤 원문의 표시를 타입에 넣는 일은 「UXR-C1」의 「언제까지」가 적은 꾸러미의 몫이다. 그때까지 제품 크레이트의 `translation: None`은 ACC-7.24의 시험(`hbs_cli`의 `tests/language_sources/`)이 세는 자리다.
- **원문의 지적은 글의 타입이 든다(계약 변경 UXR-L3, 아래 「UXR-L3」).** 지적은 늘 두 언어다. 제품 코드는 지적을 `Diagnostic::paired`로만 짓고 글은 `Diagnostic::reword`로만 바꾼다: `message`가 영어, `translation`이 `Some((Korean, 한국어))`다. 밖에서 온 글(제3자 해석기의 메시지, 팩이 쓴 낱말)은 지적의 글의 타입이 나른다: 표지 없이 값으로 서면 `LocalizedText::raw`, 산문이면 낸 쪽의 표지 뒤에 `LocalizedText::raw_marked(RawSource, 글)`(`해석기 원문: …` / `Parser raw text: …`). 그래서 한 글을 두 언어에 내는 지적(`translation: None`)과 한국어를 `message`에 둔 지적은 제품이 짓지 않는다. `Diagnostic::raw`는 없어졌다(컴파일이 막는다). 필드는 공개로 남는다: 범위 밖 크레이트의 시험(`hbs_view_command`, `hbs_view_source`, `hbs_view_steps`, `hbs_view_problems`, `hbs_files`)이 구조체 리터럴과 필드 대입으로 손 지적을 짓고, `hbs_wire`의 제품 코드 하나가 `message`를 읽는다. 제품 코드가 필드로 지적을 짓거나 `translation`을 이름 부르면 `hbs_cli`의 `tests/language_sources/`의 `product_code_makes_findings_only_in_both_languages`가 실패한다(`hbs_schema/src/diagnostic.rs` 밖의 모든 크레이트). 뒤에 바뀜(꾸러미 UXR-FIN2): 글의 필드가 비공개가 되어 그 시험은 없고 컴파일이 막는다.
- **모양의 결정(꾸러미 UXR-L2).** 화면 쪽 언어 꾸러미도 모양을 바꾸지 않았다. 원문의 지적을 타입으로 드러내는 모양(번역의 열거, 원문 표시 필드, 비공개 필드와 접근자)은 어느 것이나 공개 필드의 구조체 리터럴을 깬다: 범위 밖의 크레이트(`hbs_plan`, `hbs_catalog`, `hbs_bench`, `hbs_script`의 제품 코드와 fixture)가 `message:`, `translation: Some(…)`/`None`으로 지적을 짓는다. 그래서 지금의 규칙은 셋이다: 제품 코드는 지적을 `Diagnostic::paired`와 `Diagnostic::raw`로만 짓는다(화면 쪽의 마지막 구조체 리터럴 셋, `hbs_workspace` `derived.rs` 둘과 `text_layer.rs` 하나를 `paired`로 바꿨다), 제품 코드의 `translation: None`은 ACC-7.24의 시험이 세어 0이다, 원문의 지적은 `raw`라는 이름으로만 드러난다. 타입으로 가르는 일(이 절의 「글의 두 생성자」가 남긴 몫)은 구조체 리터럴을 쓰는 크레이트를 함께 고치는 계약 변경이 한다(「UXR-C1」의 「화면 쪽」).

### 9.3 `Decoded<T>`와 `Spanned<T>`

- `Decoded<T>`는 트리를 타입 있는 모델로 복호한 결과다. `value`가 `None`이면 모델이 없다. 어떤 진단이 `value`를 `None`으로 만드는지는 복호기의 계약이 정한다(계약 16, 17).
- `Spanned<T>`는 값과 그것을 읽은 범위다.

## 10. 트리와 범위 규칙

`Tree`는 TOML 문서 하나를 표, 배열, 스칼라로 옮긴 것이다. 키와 값마다 문서에서의 바이트 범위가 있다. `hbs_files`가 만들고(`parse_toml`) 순수 크레이트가 복호한다. 복호와 진단을 IO 없이 시험하려는 것이고, 2단계의 폼 편집이 이 범위를 패치한다.

- `TreeEntry::key`는 키 자체다(따옴표 없이). `key_range`는 키가 쓰인 글이다.
- `TreeKind`: `Text`는 읽은 글, `Integer`는 정수, `Bool`은 참거짓이다. `Other { raw }`는 그 밖의 스칼라(부동소수, 날짜)이고 `raw`는 쓴 그대로다. 수로 바꾸지 않는다.
- 한 표에 같은 키가 둘 있는 `Tree`는 없다. 그런 문서는 `hbs_files`가 거절한다.
- 표가 값일 때 `TreeValue::range`와 그 안의 `TreeTable::range`는 같다.
- `get(key)`는 그 표에서 키가 정확히 같은 항목이다. 아래의 표를 뒤지지 않는다.

범위 규칙은 TOML 구성마다 하나다.

| # | 구성 | 범위 |
|---|---|---|
| 1 | 키 | 키가 쓰인 글. 따옴표를 포함한다. 점 키와 점 머리는 조각마다 항목 하나이고, 조각의 `key_range`는 그 조각의 글이다 |
| 2 | 스칼라 값 | 토큰 전체. 따옴표를 포함한다 |
| 3 | 인라인 표, 배열 | `{`부터 `}`까지, `[`부터 `]`까지. 안의 것은 1~3을 따른다 |
| 4 | 머리 표 `[a.b]` | 머리의 `[`부터 `]`까지. 그 아래의 줄은 들지 않는다 |
| 5 | 머리나 점 키에서 부모로만 있는 표 | 그 키 조각이 처음 나온 곳의 범위 |
| 6 | 표 배열 `[[rule]]` | 배열의 범위는 첫 머리의 `[[`부터 `]]`까지. 원소는 표이고 범위는 자기 머리다 |
| 7 | 뿌리 표 | 문서 전체. BOM이 있으면 그것도 든다 |
| 8 | 항목의 순서 | 그 키가 파일에 처음 나온 순서 |

규칙을 겹쳐 읽는 곳:

- 같은 키 조각이 여러 번 쓰이면(`[a.x]`와 `[a.y]`의 `a`) 항목은 하나이고, `key_range`는 처음 쓰인 곳이다.
- 부모로만 있던 표가 나중에 자기 머리를 얻으면(`[a.x]` 뒤의 `[a]`) 표의 범위는 규칙 4의 자기 머리다. `key_range`는 처음 쓰인 곳 그대로다.
- 표 배열의 원소 아래에 쓴 머리(`[[r]]` 뒤의 `[r.s]`)는 그 배열의 마지막 원소에 든다.

바이트 수준의 예. 범위는 `시작..끝`이고 끝은 포함하지 않는다. `␊`는 LF다.

**규칙 1, 2, 7.** `name = "board_a"␊` (17바이트)

| 것 | 범위 | 값 |
|---|---|---|
| 뿌리 표 | `0..17` | |
| 키 `name` | `0..4` | |
| 값 | `7..16` | `Text("board_a")`. 범위는 따옴표까지다 |

**규칙 1, 따옴표 키.** `"a b" = true␊` (13바이트): 키는 `a b`, `key_range`는 `0..5`, 값은 `8..12`.

**규칙 1과 5, 점 키.** `a.b = 1␊a.c = 2␊` (16바이트)

| 것 | 범위 |
|---|---|
| 뿌리의 항목 `a` | `key_range` `0..1`. 값은 표이고 범위는 `0..1`(규칙 5) |
| `a`의 항목 `b` | `key_range` `2..3`, 값 `6..7` |
| `a`의 항목 `c` | `key_range` `10..11`, 값 `14..15` |

**규칙 3.** `p = { x = 1, y = [2, 3] }␊` (26바이트)

| 것 | 범위 |
|---|---|
| 키 `p` | `0..1` |
| 인라인 표 | `4..25` |
| 키 `x`, 값 `1` | `6..7`, `10..11` |
| 키 `y`, 배열 | `13..14`, `17..23` |
| 배열의 원소 `2`, `3` | `18..19`, `21..22` |

**규칙 4와 5.** `[rail.vbat]␊max = "16 V"␊` (25바이트)

| 것 | 범위 |
|---|---|
| 뿌리의 항목 `rail` | `key_range` `1..5`. 값은 표이고 범위는 `1..5`(규칙 5) |
| `rail`의 항목 `vbat` | `key_range` `6..10`. 값은 표이고 범위는 `0..11`(규칙 4) |
| `vbat`의 항목 `max` | `key_range` `12..15`, 값 `18..24` |

**규칙 6.** `[[rule]]␊after = "300 ms"␊[[rule]]␊after = "1 s"␊` (49바이트)

| 것 | 범위 |
|---|---|
| 뿌리의 항목 `rule` | `key_range` `2..6`. 값은 배열이고 범위는 `0..8` |
| 첫 원소 | 표, 범위 `0..8`. 항목 `after`: `key_range` `9..14`, 값 `17..25` |
| 둘째 원소 | 표, 범위 `26..34`. 항목 `after`: `key_range` `35..40`, 값 `43..48` |

**규칙 8, 그리고 자기 머리를 얻은 부모.** `[a.x]␊[b]␊[a.y]␊[a]␊k = 1␊` (26바이트)

| 것 | 범위 |
|---|---|
| 뿌리의 항목 순서 | `a`, `b`. `[a.y]`가 `[b]` 뒤에 쓰였어도 `a`가 먼저다 |
| 항목 `a` | `key_range` `1..2`(처음 쓰인 `[a.x]` 안). 값은 표이고 범위는 `16..19`(자기 머리 `[a]`) |
| `a`의 항목 순서 | `x`(표 `0..5`), `y`(표 `10..15`), `k`(값 `24..25`) |
| 항목 `b` | `key_range` `7..8`. 값은 표이고 범위는 `6..9` |

`[a]` 줄이 없는 앞의 세 줄만이면 `a`의 표 범위는 `1..2`다(규칙 5).

## 11. 호출자가 가정하면 안 되는 것

- `Decimal`의 `==`가 수의 같음이다. 수는 `cmp_value`로 견준다.
- `Decimal`이 0의 부호나 `0x`·`_`가 든 철자를 기억한다. 그것은 토큰의 글에 있다.
- `Value`가 자기 타입을 안다.
- `Digest`를 누가 검증했다.
- `StepRef`가 지금 문서에서 풀린다. `ScopeSeg::Test`의 순번에 해당하는 테스트가 있다.
- 열거 낱말(`Value::Word`)에 제품이 아는 뜻이 있다.
- `Origin::rank`와 `Verdict::weight`의 수가 견주기 말고 다른 뜻을 가진다.
- `Quantity`나 `Unit`의 필드가 서로 맞는지 누가 확인했다. `TimeSpan`의 `start <= end`도 그렇다.
- 정확한 결과가 `i128`에 들어가면 계산이 언제나 성공한다. 계산 도중의 값이 넘으면 결과가 들어가더라도 `Overflow`다(3.4절). 어느 입력이 그 경계에 걸리는지는 이 계약이 적지 않는다.
- `Debug` 출력의 모양.
- `UnitTable::lookup`과 `TreeTable::get`의 비용. 이 계약은 정하지 않는다.
- `Diagnostic`의 `message`가 같다. 문구는 사람이 읽는 것이고 바뀔 수 있다.
- `TreeBuilder`가 TOML을 읽는다(13.2절).
- `Dimension`이 `Copy`다. 팩 차원은 이름을 가진다.
- 팩 차원의 이름을 가진 단위가 어느 표에 있다. 같은 이름이면 같은 차원이지만, 그 차원의 단위가 있는지는 표마다 다르다(4.5절).
- `with_units`가 선언을 모두 받아들였다. 문제 목록이 비었는지 본다.
- 단위 철자가 다른 두 온도의 `to_base`가 같은 눈금의 수다(4.4절).
- `Rating`의 `min`과 `max`가 `kind`의 차원이고 `min <= max`다. `AddressRange`의 `first <= last`다(6.1절).
- `Value::Path`가 있는 파일을 가리키거나 풀린 경로다(6절).
- `ScopeSeg`의 새 조각의 수가 무엇을 가리킨다(`step:0`, `call:0`, `iter:0`도 읽힌다).

## 12. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| 영점을 옮기는 온도 계산(`degC`와 `K` 사이의 변환과 비교) | 그것이 필요한 소비자가 생기면 계약 변경으로(결정 OD-42 (a)) |
| 매니페스트의 `[[unit]]` | 아직 열려 있다(결정 OD-41 (a)). 2단계의 팩 단위는 타입 파일에서만 온다 |
| 자료 차원(`Data`, `DataRate`)의 타입 낱말 | 정해진 것이 없다. 설계 6.8절에 없고, 필요해지면 계약 변경으로 더한다 |
| `Dimension`의 `as_str`과 `parse` | 오지 않는다. 차원의 낱말은 단위 표의 `dimension_named`와 `dimension_name`이 준다(4.5절) |
| 오류 열거와 `UnitProblem`의 `Display`와 `std::error::Error` 구현 | 오지 않는다(2절). 사용자가 보는 글은 그것을 보이는 층이 가진다 |

## 13. fixture

cargo 기능 `fixtures` 뒤의 `hbs_schema::fixtures`다. 손으로 만든 값만 돌려준다. 수와 양을 글에서 읽지 않는다.

### 13.1 값 도우미

모두 실패하지 않는다. 만들 수 없는 것을 받으면 도우미 이름과 틀린 것을 적은 `panic!`으로 알린다.

| 도우미 | 돌려주는 것 | `panic!` |
|---|---|---|
| `decimal(mantissa: i128, scale: u8) -> Decimal` | `mantissa / 10^scale`. `decimal(25, 2)`는 `0.25` | `scale`이 30을 넘는다 |
| `unit(symbol: &str) -> Unit` | 제품 표의 그 단위 | 제품 표에 없는 철자 |
| `volts(mantissa, scale) -> Quantity` | `V`의 양. `volts(12, 0)`은 `12 V` | `decimal`과 같다 |
| `amps(mantissa, scale) -> Quantity` | `A`의 양. `amps(25, 2)`는 `0.25 A` | 같다 |
| `millis(mantissa, scale) -> Quantity` | `ms`의 양. `millis(100, 0)`은 `100 ms` | 같다 |
| `seconds(mantissa, scale) -> Quantity` | `s`의 양 | 같다 |
| `celsius(mantissa, scale) -> Quantity` | `degC`의 양. `celsius(25, 0)`은 `25 degC`. 단위는 4.1절의 제품 표가 적는 그대로(`degC`, `Temperature`, `factor` (1, 0)) 손으로 쓴 것이고, 그 표의 `degC`와 같다(`tests/unit/`의 `the_temperature_rows_of_the_conversion_table`이 본다) | `decimal`과 같다 |
| `name(text: &str) -> Name` | 그 이름 | 이름이 아닌 글 |
| `type_name(text: &str) -> TypeName` | 그 타입 이름. 팩 id와 팩 차원의 한정 이름도 이 꼴이다(`acme.speed`) | 타입 이름이 아닌 글 |
| `type_id(text_name: &str, major: u32) -> TypeId` | `<text_name>@<major>` | 타입 이름이 아닌 글 |
| `digest(fill: char) -> Digest` | `sha256:`과 `fill` 64개. 어느 바이트의 것도 아님이 보이는 가짜다 | 소문자 16진수가 아닌 글자 |
| `step(input: &Digest, line: u32, path: &[ScopeSeg]) -> StepRef` | 그 단계 참조 | 없다 |
| `limit_note(limit: &str, limit_kind: &str, bound: Quantity, got: Quantity, from: &str) -> LimitNote` | 그 주석 | 한계 종류가 이름이 아니다 |

다른 단위의 양은 구조체로 쓴다: `Quantity { value: decimal(250, 0), unit: unit("mA") }`. 팩 차원은 `Dimension::Pack(type_name("acme.speed"))`, 정격과 주소 범위와 허용 오차와 단위 선언은 구조체 리터럴로 쓴다.

### 13.2 `TreeBuilder`

원문 글 위에 `Tree`를 손으로 짓는다. 10절의 범위 규칙 여덟을 그대로 적용한다. 계약 16과 17의 트리 fixture, 그리고 `hbs_files`의 시험이 쓴다.

```rust
pub struct TreeBuilder<'a> { /* 비공개 */ }
impl<'a> TreeBuilder<'a> {
    pub fn new(fixture: &'a str, text: &'a str) -> TreeBuilder<'a>;
    pub fn pair(self, key: &str, item: TreeItem) -> TreeBuilder<'a>;            // key = value
    pub fn dotted(self, keys: &[&str], item: TreeItem) -> TreeBuilder<'a>;      // a.b = value
    pub fn header(self, path: &[&str]) -> TreeBuilder<'a>;                      // [a.b]
    pub fn array_header(self, path: &[&str]) -> TreeBuilder<'a>;                // [[a.b]]
    pub fn finish(self) -> Tree;
}
pub struct TreeItem { /* 비공개 */ }                                             // Clone, Debug
impl TreeItem {
    pub fn text(value: &str) -> TreeItem;                       // "value": 탈출 없는 큰따옴표 글
    pub fn text_as(written: &str, value: &str) -> TreeItem;     // 쓴 토큰과 읽은 글을 둘 다 준다
    pub fn integer(value: i128) -> TreeItem;                    // 평범한 십진수
    pub fn integer_as(written: &str, value: i128) -> TreeItem;  // +1, 1_000, 0x10
    pub fn boolean(value: bool) -> TreeItem;
    pub fn other(raw: &str) -> TreeItem;                        // 그 밖의 스칼라: 쓴 그대로
    pub fn array(items: Vec<TreeItem>) -> TreeItem;
    pub fn inline(members: Vec<(&str, TreeItem)>) -> TreeItem;
    pub fn inline_dotted(members: Vec<(&[&str], TreeItem)>) -> TreeItem;
}
```

쓰는 법. 호출의 순서가 파일의 순서다.

```rust
TreeBuilder::new("tree_example", TEXT)
    .pair("schema", TreeItem::integer(1))
    .pair("name", TreeItem::text("board_x"))
    .header(&["rail", "vbat"])
    .pair("nominal", TreeItem::text("12 V"))
    .array_header(&["rule"])
    .pair("when", TreeItem::array(vec![TreeItem::text("main.output == on")]))
    .pair("draw", TreeItem::inline(vec![("role", TreeItem::text("main"))]))
    .finish()
```

- **TOML 해석기가 아니다.** 빌더는 스스로 아무것도 찾지 못한다. fixture를 쓰는 사람이 머리, 키, 값을 파일 순서대로 전부 선언한다. 빌더는 글을 한 번 지나가면서, 선언한 토큰이 그 자리에 있는지 확인하고 그 바이트 범위를 가져온다. 값의 종류와 내용은 선언한 것이다. 글에서 읽지 않는다.
- 빌더가 아는 표기는 토큰 사이의 구두점(`=`, `.`, `,`, 대괄호, 중괄호)과 토큰 사이에 올 수 있는 것(공백, 탭, 줄바꿈, `#` 주석, 문서 맨 앞의 BOM)뿐이다.
- 키는 쓴 그대로 준다: 맨 키, 또는 따옴표까지 든 따옴표 키(`"\"a b\""`). `dotted`와 머리에서는 조각마다 하나씩 준다. 탈출이 든 따옴표 키는 다루지 않는다.
- `pair`와 `dotted`는 지금의 표에 든다. 처음에는 뿌리이고, `header`나 `array_header` 뒤에는 그 표다. `array_header`는 부를 때마다 원소를 하나 더한다.
- 값은 키와 같은 줄에 있어야 한다. 배열 안에서는 줄바꿈과 주석을 건너뛴다. 인라인 표 안에서는 건너뛰지 않는다.
- `finish`는 글에 선언하지 않은 것이 남아 있으면 `panic!`한다. 그래서 여기서 지은 트리는 그 글의 모든 키와 값을 빠짐없이 담는다. 주석과 빈 줄은 남은 것이 아니다.
- 다음은 모두 `panic!`이다. 문구는 `new`에 준 fixture 이름으로 시작하고 토큰과 바이트 위치를 적는다.
  - 선언한 토큰이 그 자리에 없다. 선언한 키나 값이 더 긴 토큰의 앞부분이다(`max_current`의 `max`).
  - 한 표에 같은 키를 두 번 선언했다. 값인 키 아래로 점 키가 들어간다.
  - 자기 머리가 있는 표에 머리를 또 선언했다. 표를 표 배열로, 표 배열을 표로 선언했다.
- 빌더는 TOML이 맞는지 보지 않는다. 글이 올바른 TOML이라는 것은 `hbs_files`가 그 글을 읽어 같은 트리를 내는 시험이 확인한다.

### 13.3 데이터 파일

없다. 바이트가 중요한 사례(BOM, CRLF)는 시험 코드의 바이트 리터럴로 쓴다(`quality-rules.md` TS-8).

## 14. 구현 꾸러미가 닫은 것

구현 꾸러미 S1-2가 ACC-1.2를 닫았다. 시험은 통합 시험 대상 하나(`tests/hbs_schema.rs`)의 모듈이다. 통합 시험은 fixture를 쓰므로 cargo 기능 `fixtures`를 켜고 돈다(켜지 않으면 `compile_error!`로 멈춘다).

- 해석과 출력의 왕복: 3.2절과 4.3절의 두 방향을 속성 시험으로 본다(`tests/decimal/`, `tests/unit/`). `Syntax { at }`의 규칙은 문법을 조각으로 따로 읽은 참조와 견준다.
- 차원의 성질: 차원이 다른 비교, 변환, 덧셈과 뺄셈은 모든 쌍에서 `DimensionMismatch`다. 같은 차원 안에서 `compare`는 `convert`한 뒤의 `cmp_value`와 같은 답이다(`tests/unit/`).
- 결과의 자릿수: 3.4절의 표는 `tests/arithmetic/`가, 4.4절의 표는 `tests/unit/`가 표의 행 그대로 시험한다. 몫이 정확한 때와 가장 작은 scale은 속성 시험으로 본다.
- "부동소수 없음"은 부동소수로 짠 구현이 틀리는 정확성 시험으로 닫았다: 값으로 `0.1 + 0.2`가 `0.3`과 같다, 소수점 뒤 28자리, 2^53을 넘는 mantissa, 4.4절의 변환 사례(`tests/arithmetic/`, `tests/unit/`). 크레이트의 소스에 부동소수 타입이 없다.
- 0으로 나누기는 나뉘는 수가 0이어도 `DivisionByZero`이고(3.4절, `tests/arithmetic/`), `factor`가 0인 손으로 만든 `Unit`으로의 `convert`는 `Number(DivisionByZero)`다(4.4절, `tests/unit/`).
- 라벨의 철자 표와 판정 함수는 `tests/label/`, 이름과 타입 id는 `tests/name/`, 다이제스트와 단계 참조는 `tests/step/`, 진단은 `tests/diagnostic/`, `TreeTable::get`은 `tests/tree/`, `TreeBuilder`의 범위 규칙 여덟과 그것이 거절하는 것은 `tests/tree_builder/`, 값 도우미는 `tests/fixture/`가 본다. 표면의 파생 trait은 `tests/surface/`가 컴파일로 본다.
- `src/fixtures/`는 계약의 것이다. fixture가 부르는 것은 공개 표면뿐이다: `Decimal::from_parts`, `UnitTable::product`와 `lookup`, `Name::new`, `TypeName::new`, `Digest::new`, 그리고 트리 타입과 `Unit`, `Quantity`의 공개 필드.
- 1단계의 `DiagnosticData`에는 clippy의 `large_enum_variant`를 받아들인 표시가 있었다. 넓힘이 `Limit`만큼 큰 `Profile`을 더해 그 lint가 더는 걸리지 않으므로 표시를 뺐다.

### 14.1 넓힘의 시험(계약 행 a1)

- `tests/step/`: 새 조각 셋의 글 표현 표와 왕복 속성, 받지 않는 철자, 같은 수의 네 조각이 서로 다른 값과 글이라는 것. 1단계 시험 `only_the_one_spelling_of_a_scope_segment_is_read`의 목록에서 `step:1`("뒤의 계약의 조각")을 뺐다. 이 계약이 그 조각을 읽기 때문이다. 주도 세션이 이것을 W-4의 넘김으로 받아들였다(꾸러미 S2-C 결정 9절 행 a 1).
- `tests/diagnostic/`: `hint`의 철자, 힌트가 다른 심각도와 다르다는 것, `Profile` 데이터가 같음에 든다는 것.
- `tests/unit/`: 4.5절의 낱말 표와 왕복, 낱말이 아닌 글, 자료 차원에 낱말이 없다는 것, 제품 표가 팩 차원을 모른다는 것. `with_units`와 `bounds`의 단계 스텁을 보던 두 시험은 S2-N1이 없앴다(14.2절).
- `src/unit.rs`의 단위 시험: `dimension_named`와 `dimension_name`의 팩 차원 갈래. `with_units`가 골격이라 팩 단위가 든 표를 짓는 공개 길이 없으므로, 그 모듈 안에서 비공개 목록에 팩 단위를 더한 표로 본다. 팩 차원이 한정 이름으로 읽히고 그 이름을 주는 것, 표에 단위가 없는 팩 차원과 다른 철자는 `None`인 것, 제품 낱말이 그대로인 것. S2-N1이 이 시험을 공개 길(`with_units`)로 표를 짓는 `tests/pack_units/`로 옮겼다(14.2절).
- `hbs_wire`의 `tests/lines`: 계약 행 a1 때의 시험 `a_record_path_takes_only_the_four_segments_of_the_frozen_record_core`는 기록 줄의 경로가 새 조각 셋을 1단계처럼 거절하는 것을 보았다. 계약 29c(꾸러미 S2-C2 행 d3, 결정 11절과 12절의 1)가 기록의 경로를 넓힌 뒤로 그 시험은 없고, 그 자리의 시험은 `a_record_path_takes_every_segment_of_a_step_path`다: 기록 줄 쓰기와 읽기가 `ScopeSeg::parse`의 일곱 조각을 모두 받고, `parse`가 `None`인 글만 거절한다(8.3절).
- `tests/surface/`: 새 타입의 파생 trait(`AddressRange`의 `Copy`, `Hash`), 팩 차원이 이름으로만 같다는 것, 새 값끼리의 같음. `Dimension`의 `Copy`를 보던 줄을 뺐다.
- `tests/fixture/`: `type_name`, `celsius`.
- `tests/surface/`(꾸러미 S2-C3 행 h1): `Value::Unit`은 같은 단위끼리만 같고, 기호가 같아도 차원이나 `factor`가 다른 단위와 다르며, 같은 글의 텍스트나 낱말과 다르다.

### 14.2 넓힘의 본문(구현 꾸러미 S2-N1)

- `tests/unit/`: 넓힌 제품 표의 차례와 값(`the_product_table_is_the_widened_table_in_its_order`), 서른다섯 철자의 `lookup`, 표에 없는 철자, 기준 단위의 목록(`every_dimension_has_one_unit_with_the_factor_one_but_the_ratio_and_the_temperature`), 자료 단위의 변환, 4.4절 표의 온도 행, 철자가 다른 두 온도는 만나지 않고 한 철자 안에서는 계산된다는 것, 속성 시험(철자가 다른 두 온도는 네 연산 모두 `TemperatureScales`). 1단계 표를 고정한 세 시험은 넓힌 표의 시험으로 바뀌었고(2.1절), 같은 차원 안의 두 속성 시험은 만나는 단위의 쌍(차원이 같고, 온도이면 철자도 같은 쌍)만 뽑는다.
- `tests/pack_units/`: 4.6절의 표, 여러 팩을 한 번에 넘기고 두 번 선언된 기호는 선언한 팩 모두에서 거절되는 것, 한 팩 안에서 두 번 선언된 기호, 단계의 차례와 앞 단계에서 빠진 선언, 팩 단위가 이미 든 표, 선언 하나의 모양(기호, 차원, `factor`), 팩 차원의 낱말(`dimension_named`, `dimension_name`. 위의 `src/unit.rs` 시험을 옮긴 것), 제품 차원에 더한 단위의 계산과 온도 규칙. 속성 시험 둘: 모든 선언은 표에 붙거나 문제에 이름이 든다. 팩의 순서는 어느 단위가 붙는지를 정하지 않는다.
- `tests/tolerance/`: 4.7절의 표, 0인 허용 오차와 0보다 작은 허용 오차(`factor`가 0보다 작은 손으로 만든 단위의 t를 포함), 0보다 작은 중심에 건 비율, 온도에 건 비율의 거절과 온도에 건 절대 허용 오차, 섞인 단위, 정확하지 않은 결과(`Inexact`, `TooPrecise`, `Overflow`, `DivisionByZero`). 속성 시험 넷: 두 끝은 중심의 단위이고 아래 끝 ≤ 중심 ≤ 위 끝이며 중심이 가운데에 있고, 0보다 작은 허용 오차와 온도에 건 비율에는 결과가 없다. 절대 허용 오차는 중심에서 두 끝까지의 거리이고 그 부호를 바꾸면 거절된다. 온도가 아닌 중심에 건 비율은 중심의 부호와 상관없이 양쪽 모두 정확히 중심의 크기 × 비율이다. 온도에 건 비율은 크기와 부호와 상관없이 `RatioOfTemperature`다.
- `tests/tolerance/`의 거리(꾸러미 S2-N1f): 절대 허용 오차의 거리는 중심의 단위에서 본다. 두 끝이 범위에 들면 그 거리, 곧 중심의 단위로 `convert`한 허용 오차도 든다. 같은 거리를 허용 오차와 `compare`하는 것은 넘칠 수 있다. 거리를 기준 단위로 본 수(4.4절의 `to_base`)의 scale은 끝의 scale 이상이고, 그 scale에서 mantissa가 `i128`을 넘으면 `Number(Overflow)`다. 시험은 그 넘침을, 허용 오차의 `to_base`를 끝의 scale로 옮긴 것도 넘칠 때만 받는다. 고정 사례는 `0.00000000000 kHz +- 1701411834604692318 GHz`다: 끝의 scale 11에서 기준 단위의 mantissa는 1701411834604692318 × 10^20이고 `i128::MAX`보다 크다.

### 14.3 진단 데이터 둘(꾸러미 S2-C3의 수정 회차)

꾸러미 S2-C 결정 39절의 2(`S2-C3/fix.md`의 C2, C5)다. 계약 25의 진단이 말하는 이름과 파일을 값으로 들게 한다. 메시지는 같음에 들지 않고 계약이 아니므로, 메시지에만 둔 이름은 기록과 시험 어디에도 보이지 않는다(정직성 규칙 2).

- `DiagnosticData::SafeOrder { profile, role }`: `safe-order-unknown`(차례가 든, 프로필의 역할이 아닌 이름)과 `safe-order-incomplete`(차례가 빠뜨린 역할). 이름마다, 역할마다 진단이 하나이므로 두 진단이 데이터로 갈린다(`hbs_plan.md` 4.12절).
- `DiagnosticData::File { input }`: `role-conflict`의 앞 파일, 곧 실행의 역할을 묶은 파일의 다이제스트(`hbs_plan.md` 4.11절).
- 모양 바뀜: 없다. `DiagnosticData`는 `#[non_exhaustive]`이고 갈래가 늘었을 뿐이다. 이 크레이트 밖에서 그 열거를 가리는 `match`는 모두 와일드카드 갈래를 가진다(`hbs_plan` `src/render.rs`, `hbs_cli` `src/run.rs`와 `src/diagnostic.rs`). `hbs_cli`의 둘은 지금의 갈래를 모두 이름으로 가리고, 와일드카드는 뒤 계약이 더할 갈래의 자리다(`hbs_record::RefusedAbout`, `hbs_cli.md` 7.3절). G 차선 크레이트는 이 열거를 가리지 않는다.
- 시험: `tests/diagnostic/`의 `the_role_of_a_safe_order_and_an_earlier_file_are_part_of_the_equality`(역할 이름, 프로필, 다이제스트가 같음에 든다. `SafeOrder`는 `Profile`과 다르다).

## 화면과 명령줄의 언어

`language::Language`는 `en`과 `ko`를 해석하고 기본값은 영어다. `Phrase`는 영어와 한국어의 비지 않은 문구 한 쌍을 담는다. `StatusWord`는 UX 3절 두 표의 낱말을 의미별로 식별하고, 두 언어에서 같은 의미를 표시한다. 이 표시 선택은 문서·계획·전송·기록의 값에 들어가지 않는다.

### 진단의 두 언어 (ADR 0037)

지적을 만든 계층은 기존 `message`와 같은 원인·범위·자료를 쓰는 다른 언어의 문장을 `translation`에 제공할 수 있다. 화면과 CLI는 `message_in(language)`으로 문장을 선택한다. 번역은 지적의 동등성이나 전송·기록 필드에 들어가지 않는다. 외부 원문은 원래 철자를 사용한다. 구문·계획의 기본 문장, 동적 단위·프로필·제안, 벤치 설정 키의 진단은 발생한 곳에서 인자를 보존해 두 문장을 만든다. 영어와 한국어의 손 기준은 `fixtures/s7/diagnostics/boot.en.messages`와 `fixtures/s2/errors/boot.messages`다. 계약 변경 UXR-C1 뒤: 제품이 지은 지적은 다른 언어의 문장을 늘 제공한다. 번역 없는 꼴은 외부 원문의 지적에만 남고 그 구분은 타입이 지닌다(아래 「UXR-C1」).

Language::label(english, korean)은 정적 두 언어 문구를 선택한다. LocalizedText는 english와 korean을 보관하고 text(Language)로 빌린다. render는 양 언어로 만들고 same은 원문 하나를 보존한다. human_format!은 주어진 Language로 치환하고 human_text!은 두 글을 함께 만든다. StatusWord의 phrase와 text(Language), label_with는 상태 낱말 표의 같은 한 쌍을 읽는다. 계약 변경 UXR-C1 뒤: `same`과 두 `From`은 없어지고 원문 전용 문 `raw`가 원문 하나를 나른다(아래 「UXR-C1」).

- **AI 조작의 낱말(꾸러미 AIC-V, 계약 59).** `StatusWord`에 `ux.md` 3의 AI 조작 행의 짝을 두 표의 차례대로 더했다. 첫 표(축): "AI 조작" 축 열하나(`CheckingAvailability`, `AwaitingApproval`, `Performing`, `AwaitingArmingConfirmation`, `AwaitingBenchRunConfirmation`, `AwaitingPreRunConfirmation`, `AwaitingTheWizard`, `Performed`, `CouldNotPerform`, `Refused`, `Withdrawn`)와 "AI 조작 승인" 축 셋(`Allowed`, `AlwaysAllowedInThisConversation`, `ProceededWithoutApproval`). 둘째 표(문구): 인자 이유 다섯(`PathInsideAConversationFolder`, `NotARecentFolder`, `PathOutsideTheProject`, `CouldNotCheckThePath`, `NoSuchFileInTheProject`), `AiOperationsUnavailable`, `AiOperationsProceedingWithoutApproval`, `AiOperationsAlwaysAllowed`, `StartedByAnAiAgent`, 그리고 수정 회차 1의 `ChannelClosed`(`통로가 닫힘`, 판정 AIC-V의 R6). 뒤에 값이 붙는 문구(인자 이유의 경로, 늘 허용의 제목, 시작한 쪽의 이름과 승인, 파이프가 실패한 `통로가 닫힘`의 시스템의 글)는 낱말만이 짝이고 그 꼴은 `ux.md` 3의 "쓰는 곳"에 있다(`ValueUnknownToThisVersion`과 같다): 두 언어의 치환 이름이 다른 꼴(`{경로}` / `{path}`)은 `Phrase`가 받지 않는다. 시험: `tests/language/`의 `each_word_in_both_ux_tables_has_its_declared_translation`(그대로)과 `no_table_of_words_stands_outside_the_two_compared_tables`.
- **CSV 초안의 낱말(꾸러미 CSVD 수정 회차 1, 판정 J114, ADR 0056).** `StatusWord`의 `CannotConvert` 다음에 `ux.md` 3 둘째 표(문구)의 한 행 넷을 그 차례로 더했다: `UnconvertedLine`(`변환 안 된 줄` / `Unconverted line`), `DraftUnconvertedLines`(`초안(변환 안 된 줄 <n>)` / `Draft (<n> unconverted lines)`, `<n>`은 쓰는 쪽이 수로 바꾼다: `hbs_plan::scenario_csv::draft_label`), `AnotherRowOfTheSlot`(`슬롯의 다른 행` / `Another row of the slot`), `HoldingNotReleased`(`놓지 않은 보유` / `Holding not released`). 쓰는 곳은 `hbs_plan::scenario_csv::unconverted_label`, `draft_label`, 진단 `unconverted-line`의 글, `hbs convert --draft`의 요약 줄이다. 시험: `tests/language/`의 `each_word_in_both_ux_tables_has_its_declared_translation`(그대로).
- **디버거 팩 없음(꾸러미 ONB-2, IMP-003).** `StatusWord`의 끝에 `NoDebuggerPack`(`디버거 팩 없음` / `No debugger pack`)을 더했다. `ux.md` 3의 둘째 표의 끝 행과 같은 차례다. 벤치 설정 마법사의 드라이버 단계가 쓴다(`hbs_view_bench.md` 38.2의 「ONB-2」). 시험: `tests/language/`의 `each_word_in_both_ux_tables_has_its_declared_translation`(그대로).
- **2단계 개선의 낱말(계약 변경 P2-C, ADR 0057~0059).** `StatusWord`에 `ux.md` 3의 행을 두 표의 차례대로 다섯 더했다. 첫 표(축): 출처 축의 끝(`OperatorAnswer` 다음)에 `Computed`(`계산` / `Computed`. 근원이 괄호로 붙는 꼴 `계산(측정에서)`은 `ux.md` 3의 「쓰는 곳」), 근거의 출처 축의 `BenchFile` 다음에 `BenchLocalLayer`(`벤치 로컬 층` / `Local bench layer`), 새 축 "실행 묶음"의 `SuiteStopped`(`묶음 중단` / `Suite stopped`)와 `SuiteSetupFailed`(`묶음 준비 실패` / `Suite setup failed`). 둘째 표(문구): 운영자 행 다음에 `NoAddress`(`주소 없음` / `No address`, 가용성의 이유). 시험: `tests/language/`의 `each_word_in_both_ux_tables_has_its_declared_translation`(그대로).
- **출처의 낱말(꾸러미 CALC-G).** `Origin::word(self) -> StatusWord`(`src/language.rs`)는 ux 3 출처 축의 낱말이다: `commanded` 지령, `acknowledged` 응답 확인, `commanded_unconfirmed` 지령(미확인), `setpoint_readback` 설정값 되읽기, `measured` 측정, `unknown` 알 수 없음, `computed` 계산. 화면들(결과 보기, 벤치 패널, 모니터, 명령 패널)이 이 한 표를 읽는다(전에는 크레이트마다 같은 `match`가 있었다). 계산 값의 근원은 이 낱말에 들지 않는다: 근원을 지닌 쪽이 곁에 붙인다(`hbs_runs::origin_text_in`, `hbs_runs.md`의 「P2-C」). 시험: `tests/language/`의 `each_origin_has_the_word_of_its_place_on_the_origin_axis`(ux 3의 출처 행과 `Origin::ALL`의 차례로 견줌, `사람의 답`은 기록의 출처가 아니라 뺀다).
- **기대 다이제스트의 낱말(꾸러미 PKX, ADR 0060).** `StatusWord`의 끝, `NoDebuggerPack` 다음에 `ux.md` 3 둘째 표(문구)의 끝 행 셋을 그 차례로 더했다: `DigestMatches`(`다이제스트 일치` / `Digest matches`), `DigestMismatch`(`다이제스트 불일치` / `Digest mismatch`), `UnavailableNoExpectedDigest`(`쓸 수 없음(기대 다이제스트 없음)` / `Unavailable (no expected digest)`). 팩 관리자, 엔진의 `pack.manage`, 명령줄 `hbs pack digest`·`hbs pack install`이 쓴다(`hbs_cli.md`의 「꾸러미 PKX」, `hbs_view_packs.md`). 시험: `tests/language/`의 `each_word_in_both_ux_tables_has_its_declared_translation`(그대로).

## 꾸러미 PKG-HINT-G: 팩 거부의 다음 할 일 (`next_step`, R-11, 판정 J172)

`pub mod next_step`(`src/next_step.rs`)은 사람이 고칠 수 있는 팩 거부의 다음 할 일의 글이다: `<이유> · Next step: <할 일>` / `<이유> · 다음 할 일: <할 일>`. 명령줄과 엔진의 `pack.manage`(`hbs_cli`, 꾸러미 REV-HINT가 지은 글)와 팩 관리자의 꺼진 단추(`hbs_view_packs`)가 이 한 원천을 쓴다. 글을 이 크레이트로 옮긴 까닭은 계층이다: 뷰는 IO 크레이트(`hbs_cli`, `hbs_files`)에 의존할 수 없고, 두 쪽이 함께 의존하는 가장 낮은 크레이트가 이것이다. 글은 REV-HINT의 것과 바이트까지 같다.

- **경로 없음.** 순수 계층이라 `std::path`를 쓰지 않는다. 폴더는 부르는 쪽이 지은 경로의 글(`String`, `&str`)로 받는다: 팩 폴더, 사용자 팩 자리의 `<id>\<판>`, 알려진 프로젝트의 `<프로젝트>\.hbstudio\packs\<id>`. 빈칸이 든 폴더는 명령의 인자 하나로 큰따옴표로 감싼다. 모르는 프로젝트는 꼴 `<project folder>\.hbstudio\packs\<id>` / `<프로젝트 폴더>\.hbstudio\packs\<id>`로 적고 감싸지 않는다.
- **표면.**
  - `PROJECT_PACKS: [&str; 2]`(`.hbstudio`, `packs`): 프로젝트 폴더 아래 팩 자리의 폴더들. `hbs_files::project_pack_place`가 이것으로 자리를 짓고, 팩 관리자가 같은 자리를 이것으로 짓는다.
  - `INTERPRETER: &str`(`python`): 팩의 실행 선언이 이름할 수 있는 하나의 인터프리터. `hbs_cli`가 그 밖의 이름을 거부하고, 팩 관리자는 검사 답의 `needs_interpreter`에서 이 이름을 읽는다.
  - `then(reason, step)`: 이유 뒤에 다음 할 일.
  - `Verb`(`Enable` = `hbs pack enable`, `Develop` = `hbs pack dev`).
  - `Pack { folder, id, interpreters }`: 팩의 폴더의 글, id, 선언한 인터프리터(이름마다 한 번).
  - `Project`(`Folder(<프로젝트 자리의 팩 폴더의 글>)`, `Unknown`).
  - 거부마다의 글: `outside_places(reason, &Pack, user_folder, &Project, Verb)`(두 자리 밖. `user_folder`는 사용자 자리의 `<id>\<판>`이고 `Develop`에는 쓰지 않는다), `not_permitted(reason, &Pack, in_project)`, `development_needs_project(reason, &Pack, &Project)`, `interpreter(reason, &Pack, Verb)`, `confirmation(reason, id)`, `installed(reason, &Pack, folder)`. 글의 표는 `hbs_cli.md`의 「꾸러미 REV-HINT」다.
- **손 기준.** `src/next_step/cases.txt`: 명령줄과 팩 관리자가 모두 만나는 거부의 사례 아홉과 그 다음 할 일(두 언어)을 손으로 쓴 표다. 사례마다의 상황(팩 id, 판, 사용자 자리, 프로젝트, 폴더)이 머리 주석에 있다. 이 크레이트, `hbs_cli`, `hbs_view_packs`의 시험이 이 한 표를 읽는다.
- **시험.** `src/next_step/tests.rs`의 `each_case_of_the_shared_table_is_the_step_after_the_reason`(표의 사례마다 두 언어, 이유가 앞에 그대로), `the_command_line_s_own_steps_name_the_folder_as_one_argument`(명령줄만의 두 글: 허용 기록 없음과 같은 판 다시 설치, 빈칸 경로의 따옴표).
## P3-C1 · 비밀의 값 타입 (계약 변경 P3-C1, ADR 0062)

[ADR 0062](../adr/0062-secrets-and-masking.md)의 이 크레이트 몫이다. 6절의 값 타입에 갈래 하나를 더한다.

```rust
#[non_exhaustive] pub enum ValueType { /* 6절 그대로 */ Secret }   // P3-C1이 끝에 더했다
impl ValueType { pub fn declaration(&self, units: &UnitTable) -> String; }   // Secret은 "secret"
```

- **뜻.** 비밀로 다루는 값을 받는 인자의 타입이다. 타입 낱말은 `secret`이고(타입 파일의 인자, 그룹의 `param`, 코드 명령의 인자, 드라이버의 `settings` 스키마), 어디에 쓸 수 있는지는 [hbs_catalog.md](hbs_catalog.md)와 [hbs_plan.md](hbs_plan.md)의 「P3-C1」이다.
- **값은 없다.** 이 크레이트의 `Value`에는 비밀의 갈래가 없다: 순수 계층(계획, 엔진, 기록)은 비밀의 값을 갖지 않고 이름만 갖는다(계획의 `SecretSource`). 값은 호스트가 호출 직전에 이 PC의 저장소에서 풀어 전송에만 싣는다(P3-C2, P3-C4). 기록과 전송의 표지(`{"secret":"<이름>"}`)는 P3-C2다.
- **모양 바뀜.** `ValueType`은 `#[non_exhaustive]`라서 이 크레이트 밖의 `match`는 깨지지 않는다(그들은 이미 와일드카드 갈래를 가진다). 이 크레이트 안의 빠짐없는 `match`는 `declaration` 하나이고 함께 고쳤다. P3-C1 뒤 이 갈래를 짓는 곳은 아직 없다(복호기와 결합은 `secret`을 모른다): 와일드카드 갈래가 이 갈래를 받는 자리는 P3-N1이 훑어 정하고 보고한다.
- **시험.** `src/value.rs`의 단위 시험 `a_secret_is_declared_with_its_word`(낱말 `secret`, `Text`와 다른 타입).
- **P3-N1(구현함).** 이 갈래를 짓는 곳: `hbs_catalog`의 복호기(동작, 세션, 스트림의 인자 `type = "secret"`)와 그룹 줄의 `param NAME secret`. 와일드카드 갈래가 이 갈래를 받는 자리를 훑은 결과: `hbs_catalog`의 공개 문법 `read_type_word`는 `secret`을 낱말로 받지 않는다(코드 명령과 드라이버 설정의 비밀은 P3-C2·C4). `hbs_plan`의 값 묶음은 `secret` 자리를 따로 본다(`$secret.` 참조, 민감한 이름, 그룹의 `secret` 인자만 받고 그 밖은 `secret-literal`), 완성은 그 자리에 `$secret.`만 낸다. `hbs_workspace`의 작성 칸, `hbs_view_command`의 값 편집은 다른 글 칸처럼 받는다: 그 줄이 든 계획은 단계 거부로 돌지 않는다.

## UXR-C1 · 두 언어의 글과 원문 전용 문 (계약 변경 UXR-C1, ADR 0070)

[ADR 0070](../adr/0070-ui-review-owner-answers-and-language-rule.md)의 이 크레이트 몫이다. 규칙의 원문은 [`ux.md`](../spec/ux.md) 13.1절이다. 「화면과 명령줄의 언어」가 적은 표면 가운데 한 글을 두 언어에 내는 문을 좁힌다. 문서만 고친 계약 변경이라 코드는 아직 앞 절의 표면이다. 표면을 바꾸는 꾸러미는 아래 「언제까지」에 있다.

- **규칙.** 제품 코드가 지은 사람용 글은 영어 글과 한국어 글을 따로 지어 이 크레이트의 타입에 넣는다(`human_text!`, `human_format!`, `LocalizedText::render`, `Language::label`, `Phrase`, `StatusWord`). 한 글을 받아 두 언어에 그대로 내는 문은 원문 전용 문 하나다.
- **원문 전용 문.**

  ```rust
  impl LocalizedText { pub fn raw(text: String) -> Self; }   // 두 언어의 글이 받은 글 그대로다. 이름은 UXR-C1이 정했다
  ```

  - **받는 것.** 제품 코드가 짓지 않고 밖에서 온 글이다: 운영체제의 글, 장비의 응답, 사용자와 팩이 쓴 글(프로젝트 파일의 이름과 값, 팩의 글, 팩의 프로세스가 낸 글), 제3자 해석기의 글, AI 에이전트가 보낸 글.
  - **받지 않는 것.** 제품 코드의 글 리터럴과 `format!`으로 지은 글, 제품 타입의 `Display`와 `Debug` 글, 짝의 한쪽(영어 글이나 한국어 글 하나), 표준 라이브러리가 지은 글.
  - **한계 동안 받는 것.** 이름 붙은 한계의 글이다: 엔진(`hbs_engine`)과 전송·rpc·링크의 크레이트가 지은, 아직 짝이 아닌 산문(`ux.md` 13.1절). 3단계 엔진 꾸러미 뒤의 언어 꾸러미가 그 글을 짝으로 바꾸면 이 줄은 없어진다. 그동안 그 글을 `raw`로 넘기는 자리는 이 절에 크레이트와 자리로 적는다. 처음 적는 것은 그 자리를 처음 만드는 물결 1의 언어 꾸러미다.
  - **글을 고치지 않는다.** 다듬기(앞뒤 공백, 한 줄로 줄이기, 발췌)는 부르는 쪽이 그 글의 계약대로 먼저 한다.
  - **표지는 보이는 쪽의 몫이다.** `raw`는 글만 나른다. 원문 표지(`원문` / `raw text`)는 그 글을 보이는 크레이트가 붙인다.
- **같은 뜻의 다른 길도 쓰지 않는다.** 같은 글을 `english`와 `korean` 필드에 손으로 넣는 것, 언어를 읽지 않는 닫힘을 `render`에 주는 것, 두 틀에 같은 문장을 적는 것은 한 글 문과 같다. 원문이면 `raw`를 쓰고 제품의 글이면 두 언어로 짓는다. 두 언어에서 본래 같은 글은 이 줄이 막지 않는다: 철자, 수와 단위, 고유 이름, 키워드만으로 된 글(`ux.md` 0절).
- **없어지는 문.** `LocalizedText::same`, `impl From<String> for LocalizedText`, `impl From<&str> for LocalizedText`, 진단의 `translation: None`.
- **진단.** 제품이 지은 지적은 두 언어의 글을 늘 지닌다. 한 글만 지닌 지적은 그 글이 원문일 때뿐이다(제3자 해석기의 메시지를 그대로 실은 지적 같은 것). 그 구분은 타입이 지닌다: `translation`이 없다는 것으로 원문을 뜻하지 않는다. 그대로인 것은 셋이다: `Diagnostic::message_in(language)`이 그 언어의 글을 준다, 같음이 글을 견주지 않는다(9.2절), 번역은 전송과 기록의 필드에 들지 않는다. 글을 담는 필드의 모양은 이 문을 없애는 꾸러미가 정하고 2절과 9.2절에 적는다.
- **다른 크레이트의 글 타입.** 셸의 한 줄 글 같은 다른 크레이트의 타입도 `ux.md` 13.1절의 같은 규칙을 따른다. 그 계약 문서는 물결 1의 화면 쪽 언어 꾸러미가 고친다.
- **언제까지.** 없어지는 문은 그것을 쓰는 마지막 자리가 없어질 때 지운다. 이 계약이 병합된 뒤로 새 자리는 쓰지 않는다.

  | 무엇 | 누가 |
  |---|---|
  | `raw`를 더한다. 화면 밖 N 크레이트에서 없어지는 문을 쓰는 자리를 짝이나 `raw`로 바꾼다: 드라이버 기술 파일과 템플릿의 진단, 팩 설치와 팩 명령, PC 저장소, 이미지와 디버거 배치, 명령줄 | 물결 1의 언어 꾸러미(N 쪽) |
  | 화면 쪽(모델과 뷰)에 남은 자리를 바꾼다 | 물결 1의 언어 꾸러미(화면 쪽) |
  | 3단계 엔진 꾸러미와 범위가 겹치는 크레이트(엔진, 전송, rpc, 링크)에 남은 자리를 바꾸고 문을 지운다. 그 크레이트에 자리가 남지 않았으면 물결 1의 꾸러미가 지운다 | 3단계 엔진 꾸러미 뒤의 언어 꾸러미 |

- **시험(뒤 꾸러미의 몫).** 없어지는 문을 쓰는 자리를 세는 시험을 두고, 그 수가 손으로 적은 목록과 같게 한다(늘면 실패). 수용 항목 ACC-7.24다.
- **물결 1의 N 쪽(꾸러미 UXR-L1, 구현함).**
  - `LocalizedText::raw(text: String)`을 더했다. `same`과 두 `From`은 `raw`를 부르는 남은 문이고, 남은 자리가 없어지면 지운다.
  - 지적의 두 생성자 `Diagnostic::paired`와 `Diagnostic::raw`를 더했다(2절, 9.2절). 지적의 모양(공개 필드)은 그대로다: 화면 쪽 크레이트가 필드로 지적을 짓고 읽어서 모양을 바꾸면 그 크레이트가 깨진다. 원문의 표시를 타입에 넣는 일은 화면 쪽 언어 꾸러미 뒤로 남는다.
  - 범위의 크레이트(`hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_keymap`, `hbs_plan`, `hbs_sim`, `hbs_debug`, `hbs_files`, `hbs_machine_store`, `hbs_transport`, `hbs_engine_client`, `hbs_cli`, `hbs_simhost`, `hbs_driver_std`, `hbs_driver_gdb`, `hbs_driver_t32`, `hbs_cmd_calc`)의 제품 코드에서 없어지는 문을 쓰는 자리는 0이다. `raw`를 쓰는 자리는 밖에서 온 글(사용자·팩이 쓴 이름과 값, 고장 계획의 글)과 이름 붙은 한계의 글(`hbs_cli`가 엔진의 거부 주제를 싣는 자리)이다.
  - 남은 자리(제품 코드, 크레이트와 파일): `hbs_link` `command/process.rs`(`same` 둘), `hbs_runs` `load.rs`(하나)와 `reviewed_input.rs`(셋), `hbs_view_run` `panel.rs`, `person.rs`(하나씩), `hbs_workspace` `example.rs`(`same` 하나와 `String`을 `LocalizedText`로 바꾸는 `?` 하나), `new_project.rs`(하나). 제품 코드의 `translation: None`은 없다(fixture와 시험에만 있다).
  - 시험: `hbs_cli`의 `tests/language_sources/`. `the_one_text_doors_are_the_listed_places`가 모든 크레이트의 제품 코드에서 `::same(`, `LocalizedText::from`, `translation: None`을 세어 손 목록과 견준다. 암묵적인 `.into()`는 글에 타입이 없어 세지 못한다: UXR-L1이 두 `From`과 `same`을 빼고 작업 공간 전체를 컴파일해 찾았다(위 `example.rs`의 `?`).
- **화면 쪽(꾸러미 UXR-L2, 구현함).**
  - **원문 표지의 선언.** `language`에 `RawSource`(`Unnamed`, `Os`, `Device`, `Parser`, `Pack`, `Agent`, `Engine`)를 두었다. `word()`는 고정 어휘의 표지 낱말이다: `StatusWord`의 `RawText`(`원문` / `Raw text`), `OsRawText`(`운영체제 원문` / `OS raw text`), `DeviceRawText`(`장비 원문` / `Device raw text`), `ParserRawText`(`해석기 원문` / `Parser raw text`), `PackRawText`(`팩 원문` / `Pack raw text`), `AgentRawText`(`에이전트 원문` / `Agent raw text`), `EngineRawText`(`엔진 원문` / `Engine raw text`). `ux.md` 3절의 둘째 표에 같은 행이 있고 `tests/language/`의 표 대조가 둘을 견준다. `marked_in(language, text)`는 `{표지}: {글}`이고 `LocalizedText::raw_marked(source, text)`는 그 두 언어다. 글은 받은 그대로다. 화면과 명령줄의 표지는 모두 이 선언에서 읽는다: 글 리터럴에 표지를 다시 치지 않는다(`hbs_cli`의 `tests/language_sources/`의 `no_old_raw_marker_stands_in_product_code`가 화면 쪽과 `hbs_cli`, `hbs_files`, `hbs_engine_client`의 리터럴에서 `원문:`, `raw text:`를 찾고, 모든 크레이트에서 옛 꼴을 찾는다). `hbs_cli`의 `presentation::Raw`는 이 열거의 다른 이름이다.
  - **남은 한 글 문.** 화면 쪽 제품 코드의 자리는 0이다(`hbs_runs` `load.rs`, `reviewed_input.rs`, `hbs_view_run` `panel.rs`, `person.rs`, `hbs_workspace` `example.rs`의 `same`과 `?`, `new_project.rs`). 남은 것은 이름 붙은 한계의 `hbs_link` `command/process.rs`(`same` 둘)과, 이 꾸러미 밖인 `hbs_assist`의 암묵 `.into()`(`From<String>`)다. 그래서 `same`과 두 `From`은 그대로 둔다. 화면 쪽 크레이트를 두 `From` 없이 컴파일해 암묵 자리가 없음을 보았다(`hbs_assist`에 기대는 `hbstudio`, `hbs_view_conversation`, `hbs_view_review`는 그렇게 컴파일할 수 없어 글로만 보았다). 시험의 손 목록 `DOORS`는 `hbs_link`의 한 줄이다.
  - **진단의 모양.** 그대로다(9.2절의 「모양의 결정」).
  - **크기의 글(ADR 0070 B.5, `ux.md` 13.2).** `byte_size(language, n) -> String`(모듈 `size_words`, 크레이트 뿌리에서 공개): 한국어 `{n}바이트`, 영어 `{n} bytes`, 1이면 `1 byte`. 홀로 쓴 `B`나 `KiB`로 줄이지 않는다. 화면 쪽이 보이는 크기(결과 이력의 크기와 고른 기록의 합, 찢긴 마지막 줄, 기록의 끝 LF 없는 줄, 작성 미리보기의 잘린 바이트, 변환 글의 UTF-8 자리)가 이것으로 짓는다. 시험: `src/size_words.rs`의 `a_size_is_its_bytes_in_each_language`.

## UXR-L3 · 원문 지적의 타입, 언어의 남은 것 (계약 변경 UXR-L3, ADR 0070)

[ADR 0070](../adr/0070-ui-review-owner-answers-and-language-rule.md) B.3의 진단 몫이고, 「UXR-C1」의 「진단」이 "글을 담는 필드의 모양은 이 문을 없애는 꾸러미가 정하고 2절과 9.2절에 적는다"고 남긴 것이다.

- **모양의 결정.** 지적의 필드는 그대로이고 문을 좁혔다(2절, 9.2절의 「원문의 지적은 글의 타입이 든다」).
  - `Diagnostic::raw`(한 글을 `message`에, `translation: None`)를 지웠다. 그 자리는 `Diagnostic::paired(…, LocalizedText::raw(글) 또는 LocalizedText::raw_marked(낸 쪽, 글), …)`다. 원문은 지적의 글의 타입(`LocalizedText::raw`, `RawSource`)에서 드러난다: `translation`이 없다는 것으로 원문을 뜻하지 않는다(「UXR-C1」).
  - `Diagnostic::reword(&mut self, LocalizedText)`를 더했다: 이미 지은 지적의 글을 두 언어 함께 바꾼다(`hbs_plan`의 프로필 이름 붙이기와 문장 바꾸기).
  - 고른 까닭: 원문을 필드의 타입으로 나르는 모양(번역의 열거, 원문 표시 필드, 비공개 필드와 접근자)은 공개 필드의 구조체 리터럴을 깬다. 이 꾸러미의 범위 밖 크레이트의 시험 다섯(`hbs_view_command` `tests/form/editing.rs` 둘, `hbs_view_source` `tests/part2/fx_gen_w2.rs`, `hbs_view_steps` `tests/steps/mod.rs` 둘, `hbs_view_problems` `tests/problems/fx_ui1b.rs`의 필드 대입, `hbs_files` `tests/registry_load/mod.rs`)과 `hbs_wire` `src/knowledge/static_input/device.rs`의 `d.message` 읽기가 지금의 필드에 묶여 있다. 그 크레이트를 함께 고치는 꾸러미가 필드를 비공개로 하고 접근자로 바꿀 수 있다(UXR-L3의 보고).
  - 생산자의 정리: 결합(`hbs_plan` `kind.rs`), 구문(`hbs_script` `kind.rs`), 벤치 복호(`hbs_bench` `read.rs`), 카탈로그(`hbs_catalog` `findings.rs`, `group.rs`, `csv.rs`, `code_command.rs`), 기술 파일 검사(`hbs_plan` `descriptor/`)의 지적이 모두 `message` = 영어, `translation` = 한국어다. 전에는 구문·결합·벤치·카탈로그의 지적이 `message`에 한국어, `translation`에 영어를 두었다. `message_in(language)`으로 읽는 쪽은 같은 글을 얻는다.
  - `hbs_simhost`의 지적 목록(`text::findings`)은 `translation`이 없는 지적에 한국어 표지를 따로 붙이던 갈래를 지웠다: 표지는 이제 지적의 글에 있다.
- **시험.** `tests/diagnostic/`의 `a_finding_holds_its_words_in_both_languages`(영어가 `message`, 한국어가 `translation`, `reword`가 둘을 함께 바꿈, 해석기 글의 표지가 언어마다). `hbs_cli`의 `tests/language_sources/`의 `product_code_makes_findings_only_in_both_languages`(제품 코드의 `Diagnostic` 리터럴과 `translation` 필드 이름. 변이: `hbs_plan` `kind.rs`의 `finding`을 리터럴로 되돌리면 실패). 뒤의 시험은 꾸러미 UXR-FIN2가 지웠다: 글의 필드가 비공개라 컴파일이 막는다.
- **한 글 문의 API 규칙.** 제품 코드에서 한 글 문(`LocalizedText::same`, 이름 부른 `From`)을 쓰는 자리는 `hbs_link` `command/process.rs`의 `same` 둘뿐이다. gate 정책 `tools/policy/layers.json`의 API 규칙 `one-text-doors`가 `hbs_schema`(정의)와 `hbs_link`(이름 붙은 한계) 밖에서 그 경로를 막는다(`tools/README.md`, 자체 시험 `api-one-text-doors`). 암묵 `.into()`는 경로가 아니라 규칙이 보지 못한다: `From` 둘은 남은 문이고 3단계 엔진 꾸러미 뒤의 언어 꾸러미가 `hbs_link`와 함께 지운다.

## UXR-TEST · 새 상태 낱말 `기록 없음` (계약 변경 UXR-C2, ADR 0071)

- `StatusWord::NoRecord` = `기록 없음` / `No record`. `ux.md` 3절 둘째 표의 같은 줄과 한 시험이 견준다. 탐색의 테스트 행에서 그 문맥의 기록이 없다는 것이고 판정이 아니다. 가용성의 이유로도 쓴다(`쓸 수 없음(기록 없음)`).

## 꾸러미 UXR-FIN2: 지적의 글 필드를 닫음

- **닫음.** 지적의 글은 비공개 필드 `words: LocalizedText`다(9.2절의 「글의 모양」). `message`와 `translation` 필드는 없다. `words()`를 더했다. 손 목록 `FIELD_BOUND_TESTS`와 시험 `only_the_listed_crates_make_findings_by_their_fields`, `product_code_makes_findings_only_in_both_languages`(그 검사 함수 `findings_by_fields`와 문 글 `translation: None`)는 지웠다: 컴파일이 막는다.
- **옮긴 자리.** `hbs_bench`, `hbs_catalog`, `hbs_plan`(시험, `src/plan.rs`·`src/render.rs`·`src/fixtures/forms.rs`), `hbs_script`(시험, `src/kind.rs`의 시험), `hbs_schema`의 시험의 손 지적은 `paired`로 짓고 `..` 갱신 대신 사본의 공개 필드를 고친다. `.message`를 읽던 시험은 `message_in(Language::English)`를 읽는다. 제품 코드 넷: `hbs_plan` `descriptor/check.rs`(같은 범위·종류의 지적을 합칠 때 이제 두 언어 모두 `; `로 잇는다. 전에는 영어만 이었고 한국어는 첫 이유만 남았다), `hbs_plan` `value.rs`(그룹 파일 `param` 줄의 지적이 받은 지적의 글을 두 언어로 옮긴다. 전에는 영어만 옮겼다), `hbs_workspace` `analysis.rs`와 `analysis/review_delta.rs`(같은 지적인지 견줄 때 두 언어의 글을 견준다).
- **시험.** `Diagnostic`의 문서 시험 `compile_fail,E0451`(밖에서 리터럴로 지으면 컴파일되지 않음. 변이: 글 필드를 `pub`으로 되돌리면 실패). `tests/diagnostic/`의 시험은 사본을 고쳐 같음을 본다(`with`).

## 꾸러미 UXR-FIN: 지적의 글 필드를 닫는 일의 남은 자리

- **바뀐 것.** 지적을 필드로 짓던 범위 안의 시험과 fixture를 `Diagnostic::paired`와 `Diagnostic::reword`로 옮겼다: `hbs_view_command`, `hbs_view_source`, `hbs_view_steps`, `hbs_view_problems`, `hbs_files`, `hbs_workspace`(시험과 `fixtures/analysis.rs`의 한국어만 든 손 지적 둘, 이제 두 언어), `hbstudio`. `hbs_wire`의 제품 코드 한 자리(`knowledge/static_input/device.rs`)는 `message` 대신 `message_in(Language::English)`를 읽는다(같은 글, 바이트는 그대로).
- **필드는 아직 공개다.** 범위 밖 크레이트의 시험(`hbs_bench`, `hbs_catalog`, `hbs_plan`, `hbs_script`. `hbs_plan`은 `src/plan.rs`·`src/render.rs`의 `#[cfg(test)]` 모듈도)이 `message:`와 `translation: None`의 구조체 리터럴로 손 지적을 짓는다. 필드를 비공개로 하면 그 크레이트들이 컴파일되지 않으므로 필드와 9.2절의 모양은 그대로다. 그 크레이트들을 함께 고치는 꾸러미가 필드를 닫고(접근자 `message_in`과 글의 타입 `LocalizedText`만 남김) 이 절과 9.2절을 고친다.
- **시험.** `hbs_cli`의 `tests/language_sources/`의 `only_the_listed_crates_make_findings_by_their_fields`: `hbs_schema` 밖의 모든 크레이트의 모든 `.rs`(시험, fixture, 예제 포함)에서 지적을 필드로 짓거나 `translation`을 이름 부르는 크레이트가 손 목록 `FIELD_BOUND_TESTS`(위의 넷)와 같다. 목록 밖에서 다시 생기면 실패하고, 목록의 크레이트가 옮겨지면 목록을 줄이라고 실패한다.

## UXR-W3M · 새 상태 낱말 `중단점 꺼 둠` (계약 변경 UXR-C4, ADR 0072)

- `StatusWord::BreakpointOff` = `중단점 꺼 둠` / `Breakpoint off`. `ux.md` 3절 첫 표의 중단점 축 끝에 같은 짝으로 옮겼고, 표와 선언을 견주는 시험(`tests/language`의 `each_word_in_both_ux_tables_has_its_declared_translation`)이 본다. 걸려 있고 사람이 꺼 둔 중단점이다: 그 줄에서 멈추지 않고, 지운 것이 아니다. 선언의 자리는 중단점 축의 마지막 낱말(`BlockHasNoExecutableLine`) 바로 뒤다(표의 차례와 같다).

## UXR-W3O · 새 상태 낱말 `실장비 검증 아님` (계약 변경 UXR-C4, ADR 0072)

- `StatusWord::NotVerifiedOnRealEquipment` = `실장비 검증 아님` / `Not verified on real equipment`. `ux.md` 3절 둘째 표의 끝에 같은 짝으로 옮겼고, 표와 선언을 견주는 시험(`tests/language`의 `each_word_in_both_ux_tables_has_its_declared_translation`)이 본다. 앱의 적합성 시험 결과에 늘 붙는다: 통과한 결과에도 붙고, 판정이나 검증 수준의 낱말이 아니다. 선언의 자리는 `NoRecord` 바로 뒤다(표의 차례와 같다).

## 꾸러미 UXR-T3: UTC 날짜 계산 한 곳

```rust
pub struct UtcTime { pub year: i128, pub month: u8, pub day: u8, pub hour: u8, pub minute: u8, pub second: u8 }
impl UtcTime { pub fn from_unix(seconds: impl Into<i128>) -> Self; }
impl Display for UtcTime; // `YYYY-MM-DD hh:mm:ss`
```

- **계산.** 1970-01-01 00:00:00 UTC부터의 초(앞이면 음수)를 그레고리력(proleptic)의 UTC 날짜와 시각으로 바꾼다. 모든 값에 답이 있다. 시계는 읽지 않는다.
- **글.** ` UTC`는 붙이지 않는다. 연도는 네 자리보다 길면 긴 그대로다. 화면의 꼴은 `ux.md` 13.2절이다.
- **쓰는 곳.** `hbs_cli`(`started_utc`, `hbs permit list`), `hbs_view_bench`(허가의 만료), `hbs_assist`(닫은 대화의 시각). 앞에는 저마다 계산했다.
- **시험.** `src/utc.rs`: `the_seconds_since_1970_are_a_civil_date_and_time`, `every_count_of_seconds_has_a_date`.
