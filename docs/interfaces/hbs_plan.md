# 접점 43과 25: 계획 IR (`hbs_plan`)

계약 43과 그것을 넓힌 계약 25의 설명 문서다. 코드와 fixture는 `crates/hbs_plan/`에, 계획 글의 기준 파일은 `fixtures/s2/plans/`에 있다. 계획이 가리키는 시험 파일과 그 다이제스트는 계약 15와 22(`hbs_script.md` 12절, 27절)의 것이다.

- 크레이트: `hbs_plan`. 순수 계층의 넷째 층이다. `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`에 의존한다. 허가된 예외는 없다. 시험에서만 `proptest`를 쓴다.
- 하는 일: 해석된 `.hbt`(`Script`)를 레지스트리의 타입과 명령, DUT 프로필의 역할과 한계와 값에 묶어, 엔진이 돌릴 결정적인 계획(`Plan`)과 그 진단을 낸다. 실행 전 점검(`into_runnable`)으로 돌릴 수 있는 계획만 `RunnablePlan`이 된다. 계획을 글(`hbs-plan 1`, `render`)로 쓰고, `import`의 닫힘을 짓고(`close_imports`), 자동 완성의 후보를 내고(`complete`), 대상에 대한 사전 점검을 한다(`preflight`).
- 하지 않는 일: 파일을 읽지 않고(읽기는 호출자가 넘긴다), 글을 해석하지 않고(`hbs_script`), 다이제스트를 계산하지 않는다(`hbs_files`). 장비를 부르지 않는다. 계획은 허가가 아니다: 엔진의 가드가 부를 때마다 선언(레지스트리와 DUT 프로필)을 읽어 정한다(계약 21, 29d).
- 상태: 계약 43의 결합은 구현되었다(구현 꾸러미 S1-8). 계약 25는 골격이 병합되었다(꾸러미 S2-C3의 행 h1, 3a). 넓힌 IR, 계획 글 `render`, `listed_profiles`, `RunnablePlan::with_images`, 진단 종류의 표는 실제 본문이다. 계약 25의 결합(`build`, `build_run`), 닫힘(`close_imports`), 완성(`complete`)은 구현 꾸러미 S2-N9a가 채웠다(4.10절, 7절, 8절, 13.4절). 정적 검사(4.13절)와 사전 점검(`preflight`, 6.2절)은 구현 꾸러미 S2-N9b가 채웠다(13.5절). 후속 꾸러미 S2-N9c가 사건 읽기에 건 `always`(창 안, `watch always`)를 거부하는 등급 규칙 `always-on-event`를 더했고, 완성은 그 두 조건에 레벨 읽기만 낸다(13.6절). 2단계의 단계 골격은 이 크레이트에 남지 않았다(11절). 3단계의 계약 25 넓힘(18절: 폼 값, 투영, 닿는 팩 그룹 파일, `settings`·`target` 검사)은 골격이 병합되었고(꾸러미 S3-C4p) 그 함수 다섯이 단계 표지를 답한다. 본문은 S3-N9p다(18.7절).

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 테스트는 역할만 부르고 DUT 프로필이 묶는다. 결합 층은 타입과 프로필을 보고 인자를 묶는다 | 설계 2장, 6.9절의 세 층 |
| 줄마다의 의미와 문맥(본문, `setup`, `teardown`) | 설계 6.6절 |
| 창의 구간, 창이 붙는 세 자리, `always`가 보내는 순간부터 판정한다는 것 | 설계 6.5절 |
| 판정, 실패 뒤, 파일 범위, 자원, 감시, 적용 범위(`duts`, `needs`), 약한 근거 | 설계 6.7절 |
| 그룹, 반복, `import`의 이름 공간 | 설계 6.8절 |
| 정적 검사의 목록과 자동 완성의 차례 | 설계 5장, 6.10절 |
| 사전 점검: 여는 것 없이, 이미지와 시뮬레이션 가능 여부 | 설계 7장 |
| 한계는 거부하고 깎지 않는다. 정격 하한 미만은 허용하고 적는다 | 설계 7장. `architecture/quality-rules.md` HB-12 |
| 결정적인 계획, 단계 참조, 원천 위치 | 설계 2장("단계 참조"), 6.10절. 불변식 I3 |
| 크레이트의 몫: 결합, 바이트 범위의 진단, 계획 IR | 설계 11장 |
| 선언한 대로만 안다. 없는 것은 기본값으로 채우지 않는다 | 설계 1장. ADR 0021 |
| 계약 43의 표면, 부분집합, 진단 종류, fixture | 꾸러미 S1-C 계획 2.2절, 3.5절, 계약 43, 5장 |
| 계약 25의 표면, 동작, fixture, 골격 | 꾸러미 S2-C 계획의 계약 25, 0절(W-1~W-5), 2절, 3절. 부록 A(`part-lang.md`) 4절 |
| 결정: 닫힘의 자리(OD-26, 2절 15번), 이미지 사실(2절 16번), 여러 테스트 파일의 실행(OD-66), 프로필 없는 결합(OD-70), 목록의 프로필(OD-69), 실효 폴 주기(OD-32), 심각도(OD-31), 완성(OD-34), 계획 글(OD-38), 아무것도 고르지 않은 실행(2절 19번) | 꾸러미 S2-C 결정 1절 |
| 넘어온 것: 두 크레이트의 같은 철자, 사례 이름, 와일드카드, 온도 규칙의 이름, 타입의 기본값, 모델 조건의 사건, `import`의 두 읽기 결과, `safe-word-unknown` | 꾸러미 S2-C 결정 9절(행 b의 9), 11절, 14절, 16절, 23절의 7·8·10, 24절의 7 |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 15절에 모았다.

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Name`, `TypeName`, `TypeId`, `EffectClass`, `Nanos`, `Value`, `ValueType`, `LimitNote`, `StepRef`, `ScopeSeg`, `Digest`, `Diagnostic`, `SkipReason`, `AddressRange`는 `hbs_schema`의 것, `LineId`, `ByteRange`, `TextDocument`, `Patch`는 `hbs_text`의 것, `Script`, `CompareOp`, `OnFail`은 `hbs_script`의 것, `Registry`, `CommandId`, `ReadingClass`는 `hbs_catalog`의 것, `DutProfile`, `SimModel`, `Bench`는 `hbs_bench`의 것, `LocalizedText`는 `hbs_schema::language`의 것이다. 이 크레이트는 다시 내보내지 않는다(꾸러미 FX-MEAS가 FX-CLEAN의 `hbs_plan::LocalizedText` 다시 내보내기를 지웠다: 입력을 손으로 짓는 `hbs_knowledge_mcp`가 `hbs_schema`에 의존해 그 타입을 부른다. 판정 「FX-CLEAN의 요청에 대한 판정」 1).

```rust
// 입력 (input.rs)
pub struct SourceFile<'a> { pub document: &'a TextDocument, pub script: &'a Script, pub digest: &'a Digest,
    pub imports: Vec<(LineId, ImportTarget)> }                                   // Clone, Debug
impl<'a> SourceFile<'a> { pub fn new(document, script, digest) -> Self; }        // import 없는 파일
pub enum ImportTarget { File(usize), Missing, CaseMismatch { on_disk: String }, NotText,
    PathForm { text: String }, Unreadable { detail: String } }
pub struct DutInput<'a> { pub profile: &'a DutProfile, pub procedures: Option<usize> }   // Clone, Copy, Debug
pub enum Listed<'a> { Profile(DutInput<'a>), NotLoaded { name: Name, reason: LocalizedText } }  // Clone, Debug. FX-CLEAN: 이유가 두 언어
pub struct PlanInput<'a> { pub files: &'a [SourceFile<'a>], pub pack_groups: &'a [(CommandId, usize)],
    pub registry: &'a Registry, pub dut: Option<DutInput<'a>>, pub listed: &'a [Listed<'a>] }   // Clone, Copy, Debug
pub fn build(input: &PlanInput<'_>) -> Plan;                                     // 실제(R)
pub fn build_run(inputs: &[PlanInput<'_>]) -> Plan;                              // 실제(R)
// 판단 D-22(꾸러미 FX-GEN이 더함): 사슬의 먼 층의 절차 파일. build/build_run은 기본값(없음)이다
pub struct ProcedureLayers<'a> { pub run: &'a [usize], pub listed: &'a [&'a [usize]] }  // Clone, Copy, Debug, Default
pub fn build_with(input: &PlanInput<'_>, layers: ProcedureLayers<'_>) -> Plan;
pub fn build_run_with(inputs: &[PlanInput<'_>], layers: &[ProcedureLayers<'_>]) -> Plan;
// 판단 D-20의 선택 몫(꾸러미 FX-GEN2): 실행의 선택이 뺀 테스트는 적용되지 않는다(4.10의 25). 입력 조립은 4.10.1절
pub fn build_selected(input: &PlanInput<'_>, layers: ProcedureLayers<'_>, selection: &Selection) -> Plan;
pub fn build_run_selected(inputs: &[PlanInput<'_>], layers: &[ProcedureLayers<'_>], selection: &Selection) -> Plan;
// GEN-R-19(꾸러미 FX-GEN이 더함): 기록 줄 상한을 넘을 테스트에 경고. 상한은 호출자가 준다
pub fn warn_record_lines(plan: &mut Plan, limit: u64);

// 계획 (plan.rs)
pub struct SourceMap { pub file: u32, pub line: LineId, pub range: ByteRange }   // + Copy
pub struct Plan { /* 비공개 */ }
impl Plan {
    pub fn files(&self) -> &[Digest];
    pub fn profile(&self) -> Option<&Name>;
    pub fn roles(&self) -> &[PlanRole];
    pub fn scopes(&self) -> &[FileScope];
    pub fn tests(&self) -> &[PlanTest];
    pub fn slots(&self) -> &[PlanSlot];
    pub fn diagnostics(&self) -> &[Diagnostic];                      // 첫 시험 파일의 것
    pub fn foreign_diagnostics(&self) -> &[(u32, Diagnostic)];       // 다른 파일의 것, 파일 번호와
    pub fn into_runnable(self) -> Result<RunnablePlan, Plan>;
}
pub struct FileScope { pub file: u32, pub setup: Vec<PlanNode>, pub teardown: Vec<PlanNode>, pub tests: Range<usize> }
pub struct RunnablePlan { /* 비공개 */ }
impl RunnablePlan { pub fn plan(&self) -> &Plan; pub fn images(&self) -> &[ImageFact];
    pub fn with_images(self, images: Vec<ImageFact>) -> RunnablePlan;
    pub fn selected(&self) -> &[usize];                                          // 행 j0. 진짜(6.1절)
    pub fn with_selected(self, selected: Vec<usize>) -> Result<RunnablePlan, RunnablePlan>; }   // 행 j0. 진짜
pub struct PlanRole { pub role: Name, pub type_id: TypeId, pub position: Option<Name>, pub safe: RoleSafe }
impl PlanRole { pub fn reach(&self) -> Option<&PlanSafe>; }
pub enum RoleSafe { Reach(PlanSafe), Nothing, NoneDeclared, NotKnown }               // NotKnown: S2-N9b(4.10절의 18)
pub struct PlanSafe { pub verb: Name, pub effect: EffectClass, pub confirm: Observation }
pub struct PlanTest { pub step: StepRef, pub source: SourceMap, pub title: String, pub id: Option<Name>,
    pub tags: Vec<Name>, pub duts: Vec<Name>, pub needs: Vec<Name>, pub on_fail: OnFail,
    pub watches: Vec<Observer>, pub skip: Option<SkipReason>,
    pub setup: Vec<PlanNode>, pub body: Vec<PlanNode>, pub teardown: Vec<PlanNode> }

// 노드 (node.rs)
pub struct PlanNode { pub step: StepRef, pub source: SourceMap, pub kind: PlanNodeKind }
#[non_exhaustive] pub enum PlanNodeKind { Invoke(Invoke), Wait { duration: PlanValue }, Check(Observation),
    Step(PlanStep), Call(PlanCall), WaitUntil { observation: Observation, timeout: PlanValue },
    Let { slot: SlotId, reading: ObservedSource }, Window(PlanWindow), Start(PlanStart),
    Stop { slot: SlotId }, Attach { slot: SlotId }, Repeat { count: PlanValue, nodes: Vec<PlanNode> },
    ForEach { slot: SlotId, values: Vec<PlanValue>, nodes: Vec<PlanNode> },
    Ask { text: PlanValue }, Operator { text: PlanValue } }   // 사람의 줄(꾸러미 FX-ASK1, 4.12절)
pub struct PlanStep { pub title: Option<String>, pub nodes: Vec<PlanNode> }
pub struct PlanCall { pub name: TypeName, pub origin: CallOrigin, pub args: Vec<(Name, PlanValue)>,
    pub roles: Vec<(Name, Name)>, pub nodes: Vec<PlanNode>, pub windows: Vec<PlanWindow> }
pub enum CallOrigin { File { file: u32 }, Pack { id: CommandId }, Procedure { file: u32 } }
pub struct PlanStart { pub role: Name, pub stream: Name, pub args: Vec<(Name, PlanValue)>, pub slot: SlotId,
    pub windows: Vec<PlanWindow> }
pub struct Invoke { pub role: Name, pub vendor: Option<Name>, pub verb: Name, pub args: Vec<(Name, PlanValue)>,
    pub below_min: Vec<LimitNote>, pub windows: Vec<PlanWindow> }
pub struct PlanWindow { pub step: StepRef, pub source: SourceMap, pub anchor: WindowAnchor,
    pub delay: Option<PlanValue>, pub length: PlanValue, pub full: bool, pub entries: Vec<WindowEntry> }
pub enum WindowAnchor { Action, Call, Block }                                    // + Copy
pub enum WindowEntry { Observer(Observer), Let(PlanLet) }
pub struct PlanLet { pub step: StepRef, pub source: SourceMap, pub slot: SlotId, pub reading: ObservedSource }
pub enum ObserveMode { Expect, Always, Never }                                   // + Copy
pub struct Observer { pub step: StepRef, pub source: SourceMap, pub mode: ObserveMode,
    pub observation: Observation, pub hold: Option<PlanValue>, pub stimulus_unconfirmed: bool }
pub struct Observation { pub source: ObservedSource, pub test: PlanTestExpr }
#[non_exhaustive] pub enum ObservedSource { Reading(ObservedReading), Slot(SlotId) }
pub struct ObservedReading { pub role: Name, pub reading: Name, pub field: Name, pub args: Vec<(Name, PlanValue)>,
    pub class: ReadingClass, pub poll_period: Option<Nanos>, pub effective_period: Option<Nanos> }
#[non_exhaustive] pub enum PlanTestExpr { Compare { op: CompareOp, value: PlanValue },
    InRange { low: PlanValue, high: PlanValue }, Near { op: CompareOp, center: PlanValue, tolerance: PlanValue },
    Contains(PlanValue), Matches(PlanValue), Occurs }
#[non_exhaustive] pub enum PlanValue { Literal(Value), Dut { path: String, value: Value }, Slot(SlotId), Default(Value) }
pub struct SlotId(pub u32);                                                      // + Copy, Hash, PartialOrd, Ord
pub struct PlanSlot { pub id: SlotId, pub name: Name, pub kind: SlotKind, pub value_type: Option<ValueType>,
    pub step: StepRef, pub source: SourceMap }
pub enum SlotKind { Let, LoopVariable, Handle }                                  // + Copy

// 상한 (limits.rs)
pub const MAX_REPEAT: u32 = 1_000_000;  pub const MAX_LOOP_DEPTH: usize = 8;
pub const MAX_EACH_VALUES: usize = 1024; pub const MAX_PLAN_NODES: usize = 65_536;

// 계획 글 (render.rs)
pub fn render(plan: &Plan) -> String;                                            // 실제(R)

// 닫힘 (closure.rs)
pub const MAX_CLOSURE_FILES: usize = 64;
pub enum ImportSource { File { path: String, bytes: Vec<u8>, digest: Digest }, Missing,
    CaseMismatch { on_disk: String }, NotText, PathForm { text: String }, Unreadable { detail: String } }
pub struct RootFile<'a> { pub path: &'a str, pub document: &'a TextDocument, pub script: &'a Script,
    pub digest: &'a Digest }                                                     // Clone, Copy, Debug
pub struct Closure<'a> { /* 비공개 */ }                                           // Clone, Debug
impl<'a> Closure<'a> { pub fn files(&self) -> Vec<SourceFile<'_>>; pub fn paths(&self) -> Vec<&str>;
    pub fn limit(&self) -> Option<ClosureLimit>; }
pub struct ClosureLimit { pub limit: usize, pub file: usize, pub line: LineId }  // + Copy
pub fn close_imports<'a>(root: RootFile<'a>, read: &mut dyn FnMut(&str, &str) -> ImportSource) -> Closure<'a>;   // 실제(R)
pub fn listed_profiles(script: &Script) -> Vec<Name>;                           // 실제(R)

// 완성 (complete.rs)
pub const COMPLETION_ITEMS_MAX: usize = 200;
pub struct CompletionInput<'a> { pub files: &'a [SourceFile<'a>], pub file: usize, pub offset: usize,
    pub pack_groups: &'a [(CommandId, usize)], pub registry: &'a Registry, pub dut: Option<DutInput<'a>>,
    pub layers: ProcedureLayers<'a> }   // Clone, Copy, Debug. `layers`는 꾸러미 FX-GEN-W2(8절의 FX-GEN-W2 하위 절)
#[non_exhaustive] pub enum CandidateKind { Keyword, Role, Member, Argument, Unit, Word, DutValue, Group, Type,
    Reference, Command }                                                         // + Copy. Command: CALC-G
pub struct Candidate { pub label: String, pub kind: CandidateKind, pub patches: Vec<Patch>, pub help: Option<String> }
pub struct Completion { pub candidates: Vec<Candidate>, pub omitted: usize }
pub fn complete(input: &CompletionInput<'_>) -> Completion;                     // 실제(R)

// 사전 점검 (preflight.rs)
#[non_exhaustive] pub enum PreflightTarget<'a> { Simulated { model: Option<&'a SimModel> }, Bench(&'a Bench) }   // + Copy, Debug
// FX-ENG3(D-8)가 더했다. BenchCommands는 계약 39가 더했다(6.2.1절)
//   SimulatedCommands { model: Option<&'a SimModel>, admitted: &'a [CommandId] }
pub struct PreflightInput<'a> { pub target: PreflightTarget<'a>, pub registry: &'a Registry, pub dut: &'a DutProfile,
    pub images: &'a [ImageFact], pub selection: &'a Selection }                  // Clone, Copy, Debug
pub struct ImageFact { pub name: Name, pub state: ImageState }
pub enum ImageState { Present { digest: Digest, segments: Vec<AddressRange> }, Missing, Unreadable { detail: String } }
pub struct Selection { pub tests: Vec<String>, pub tags: Vec<Name> }             // + Default
pub struct Preflight { pub refusals: Vec<Refusal>, pub notes: Vec<Refusal>, pub selected: Vec<usize> }
pub struct Refusal { pub kind: PreflightKind, pub source: Option<SourceMap>, pub subject: String }
#[non_exhaustive] pub enum PreflightKind { CannotSimulate, DutModelMissing, ImageMissing, ImageUnreadable,
    ImageDigestMismatch, ImageOutsideRegions, ImageNoSegments, IdentifyUnbound, RoleNotWired,
    DriverTypeMismatch, GroupNotOffered, DriverNotEnabled, VerificationUnavailable, CodeHostUnavailable,
    TestNameAmbiguous, ModelRoleUnknown, ModelNameUnknown }                       // + Copy. 행 r1이 둘을 더했다. NotSupportedYet은 뒤에 없어짐(S47-X, S5-N4)
impl PreflightKind { pub fn as_str(&self) -> &'static str; }                    // 행 j0. 진짜(6.3절)
pub fn preflight(plan: &RunnablePlan, input: &PreflightInput<'_>) -> Preflight; // 실제(R), S2-N9b
pub fn identity_refusals(plan: &Plan, registry: &Registry, dut: &DutProfile, selection: &Selection) -> Vec<Refusal>;   // S2-RF-N 행 r1, 6.4절. FX-GEN2: 선택
pub fn model_name_refusals(dut: &DutProfile, registry: &Registry, model: &SimModel) -> Vec<Refusal>;   // FX-ENG3, 6.2.2절. PreflightKind::ModelNameUnknown

// [identify]의 묶음 (identity.rs, 꾸러미 S2-RF-N 행 r1, 6.4절)
pub struct IdentityCheck { pub role: Name, pub reading: Name, pub field: Name, pub args: Vec<(Name, Value)>,
    pub test: PlanTestExpr, pub origin: Origin, pub not_known: Vec<Name> }
pub fn needs_identity(plan: &Plan, registry: &Registry, invoke: &Invoke) -> bool;
pub fn identity_check(condition: &Condition, plan: &Plan, registry: &Registry) -> Option<IdentityCheck>;

// 진단 종류 (kind.rs)
pub enum PlanKind { /* 4.12절의 표 */ }                                          // + Copy
impl PlanKind { pub const ALL: &[PlanKind]; pub fn as_str(&self) -> &'static str; pub fn severity(self) -> Severity; }   // ALL: BB3-FIX-PROP
```

- `Plan`과 `RunnablePlan`의 필드는 비공개다. 계획을 부분에서 짓거나 고치는 공개 함수는 없다. 계획을 짓는 것은 `build`, `build_run`과 `fixtures`뿐이다. `RunnablePlan::with_images`는 이미지 사실만, `with_selected`는 고른 테스트만 바꾼다(행 j0).
- 이 계약의 타입에는 `Display` 구현이 없다. 진단의 `message`는 그 진단을 낸 크레이트의 것이다: 결합의 진단은 이 크레이트가, 그대로 옮겨 오는 스크립트의 진단은 `hbs_script`가 쓴다. 그 글은 계약이 아니다(4.9절). 사람이 읽는 계획의 글은 `render`(5절)다.
- `PlanKind::NotSupportedYet`(`not-supported-yet`)은 뒤에 없어짐(S47-X, S5-N4). 그 전에는 코드 명령(설계 5장, 계약 39)에만 썼다(계획 C-7, 부록 A 4.6절의 9): 조건과 `let`의 원천 `call …`이다. S2-N9a 앞에는 결합이 아직 계획하지 않던 꼴에도 썼다(4.2절). 철자는 `hbs_script`의 같은 갈래와 같았다(그 갈래도 없어졌다, `hbs_script.md` 16.3절). S5-N4가 결합에 코드 명령을 넣으면서(「5단계 계약 39 · 코드 명령」 절) 같은 자리의 종류는 `PlanKind::CallOutputUnavailable`(`call-output-unavailable`)이 되었다. 조건이나 `let`의 원천 `call NAME`에서 읽을 출력 하나가 정해지지 않으면 그 줄에 선다(4.12절).
- `PlanKind::ALL`은 이 크레이트의 모든 종류를 선언의 차례로 한 번씩 든다(꾸러미 BB3-FIX-PROP, 판정 J108). `kind.rs`는 종류를 한 자리에서 철자와 함께 선언하고, 그 선언에서 `ALL`과 `as_str`이 함께 생긴다. 그래서 `ALL`은 종류를 빠뜨리지 못한다. 종류를 제 손 목록으로 아는 시험은 그 목록을 `ALL`에 대어 본다(`tests/scenarios/binding/properties`의 `the_list_of_kinds_holds_every_kind_of_the_crate`). 종류가 더해졌는데 손 목록이 그것을 빠뜨리면 무작위 입력이 그 종류에 닿기를 기다리지 않고 그 시험이 실패한다. 손 목록이 `source-not-sampled`를 빠뜨려 VENDOR의 gate가 실패한 가장 작은 생성 파일은 같은 모듈의 고정 사례다(`the_smallest_file_the_vendor_gate_failed_on_keeps_the_properties`).

### 2.1 넓힘의 골격과 모양 바뀜

계약 25의 행(꾸러미 S2-C3 행 h1)이 넓힌 것과, 병합된 크레이트가 읽는 공개 타입의 모양이 바뀐 곳(계획 W-3)이다. 하류의 적응은 모두 기계적이고 1단계 입력의 동작과 시험의 기대를 바꾸지 않았다.

| 바뀜 | 하류에서 고친 곳 |
|---|---|
| `PlanInput`이 파일 하나(`document`, `script`, `file`)와 프로필(`&DutProfile`) 대신 파일들(`files`), 팩 그룹의 명령 파일(`pack_groups`), `Option<DutInput>`, 목록의 프로필(`listed`)을 받는다 | `hbs_cli` `src/load.rs`(`SourceFile::new`로 파일 하나, 프로필은 `Some`), `hbs_engine` `tests/lines/`, 이 크레이트의 `tests/support/`, `tests/scenarios/`, `tests/properties/`, `tests/handover/` |
| `Plan`이 파일들, 프로필, 파일 범위, 슬롯, 다른 파일의 진단을 가진다. `tests()`는 모든 파일 범위의 테스트를 차례로 준다 | 없음(접근자만 늘었다) |
| `PlanRole`에 `position`, `safe`가 `RoleSafe`(`Reach`, `Nothing`, `NoneDeclared`). `reach()`가 보내는 안전 동작을 준다 | `hbs_engine` `tests/steps/`. `hbs_engine`의 `src/fit.rs`(아래) |
| `PlanTest`에 `id`, `tags`, `duts`, `needs`, `on_fail`, `watches`, `skip` | 이 크레이트의 fixture(1단계 계획은 `on fail stop`과 빈 값) |
| `Invoke`의 `window: Option<_>`이 `windows: Vec<_>`, `vendor`, `args`의 값이 `PlanValue` | `hbs_engine` `tests/steps/`, 이 크레이트의 시험 |
| `Wait`의 `duration`과 창의 `length`가 ns 대신 쓴 그대로의 시간(`PlanValue::Literal`) | 같은 곳. 엔진은 `to_nanos`로 ns를 얻는다 |
| `PlanWindow`에 `anchor`, `delay`, `full`, `observers` 대신 `entries` | 같은 곳 |
| `Observer`에 `hold`, `stimulus_unconfirmed`. `ObserveMode`에 `Never` | 같은 곳 |
| `Observation`이 `role`, `reading`, `field`, `poll_period` 대신 `source: ObservedSource` | 같은 곳 |
| `PlanTestExpr`에 갈래 넷과 `#[non_exhaustive]`, 값이 `PlanValue` | 같은 곳 |
| `SourceMap`에 `file` | 이 크레이트의 fixture와 시험 |
| `PlanKind`에 계약 25의 종류(4.12절). `severity()`가 공개 | 없음(`PlanKind`를 빠짐없이 가리는 하류의 `match`는 없다) |

- `hbs_engine`은 계약 21의 꼴만 돌린다. `src/fit.rs`가 계획을 엔진 자신의 1단계 모양(`Role`, `Invoke`, `Window`, `Observer`, `Observation`, `TestExpr`)으로 낮추고, 그 밖의 꼴(파일 범위의 `setup`·`teardown`, 둘째 창, 지연, `full`, `never`, `hold`, `let`, 쓴 그대로가 아닌 값, 레벨이 아닌 읽기, 위치나 안전 상태가 없는 역할, 머리의 감시·건너뜀·`on fail continue`)이 든 계획은 "이 단계에 없음"(`EngineError::NotInThisStage`, 행 i1, `hbs_engine.md` 16.2절)이다. 1단계의 꼴 가운데 선언과 맞지 않는 계획만 1단계처럼 `ContextMismatch`(계획의 첫 역할이나 프로필 이름)다. `src/run.rs`와 `src/judge.rs`는 그 모양을 쓴다. 그 꼴의 실행은 계약 29d(행 i1)와 S2-N14다.
- 넓힘이 바꾼 1단계 시험은 이름 하나뿐이다: `tests/cases/`의 사례 `later_forms_have_the_script_findings_only`가 `later_forms_are_not_supported_yet_by_the_binding`이 되었다. S2-N4a 뒤로 그 꼴에는 스크립트의 진단이 없고 결합의 `not-supported-yet`만 있다(꾸러미 S2-C 결정 16절). 기대는 그대로다. (결합의 `not-supported-yet`은 뒤에 없어짐(S47-X, S5-N4). 4.12절.)

## 3. 계획 IR

| 타입 | 뜻 | 불변식(`build`가 낸 값에서) |
|---|---|---|
| `SourceMap` | 부분이 온 줄: 그 파일(`Plan::files`의 번호)의 문서 스냅샷에서 줄 id와 범위 | 범위는 그 줄의 스크립트 노드 범위(`Node::range`: 들여쓰기와 뒤 주석을 뺀 줄 내용)다. 그 스냅샷에서만 뜻이 있다(I3). 단계 참조의 `input`은 같은 파일의 다이제스트이고 `line`은 같은 줄이다 |
| `Plan` | 한 실행의 시험 파일들을 결정적으로 낮춘 것 | 파일은 입력의 차례(실행이면 입력마다 그 파일들, 한 파일은 한 번), 역할은 `uses` 줄의 차례, 파일 범위는 인자의 차례, 테스트는 파일 범위마다 파일의 차례, 진단은 범위 시작의 차례(4.9절). 순서가 정해지지 않은 맵이 없다 |
| `FileScope` | 시험 파일 하나의 파일 `setup`·`teardown`과 테스트들 | `tests`는 `Plan::tests`에서 이 파일의 테스트가 든 범위다. 범위들은 빈틈없이 차례로 잇는다 |
| `RunnablePlan` | 사전 점검을 지난 계획 | 진단 가운데 심각도가 `error`나 `unresolved`인 것이 어느 파일에도 없고, 프로필이 있다. `images`는 호출자가 준 이미지 사실이다(계획 2절 16번) |
| `PlanRole` | `uses` 줄 하나를 레지스트리의 타입과 DUT 프로필의 역할에 묶은 것 | `type_id`는 레지스트리에서 찾은 타입의 id다. `position`은 프로필의 역할이 쓴 `safe` 낱말이다 |
| `RoleSafe` | 그 역할의 안전 상태 | `Reach`: 타입의 `safe`(또는 역할의 위치)가 보내는 동작과 확인. `Nothing`: 역할의 위치가 아무것도 보내지 않는다(디버거의 `leave`). `NoneDeclared`: 타입이 `safe = "none"`이다. `NotKnown`: 프로필 없는 계획에서 위치를 프로필이 골라야 하고 기본값이 없는 타입의 역할(4.10절의 18). `position`도 없다 |
| `PlanSafe` | 안전 상태를 이 역할에 낮춘 것 | `verb`, 그 역할에 대한 효과 등급(`DeviceType::effect_of`), 확인 조건을 이 역할의 관측으로 낮춘 것. 엔진은 안전 동작이나 확인 읽기를 이름에서 짐작하지 않는다 |
| `PlanTest` | 테스트 하나 | `step`과 `source`는 `test` 줄의 것이다. `title`은 쓴 그대로 줄 끝까지다. 머리의 값은 쓴 차례다. `on_fail`은 줄이 없으면 `Stop`이다(설계 6.7절의 기본). 건너뛴 테스트에는 노드가 없다 |
| `PlanNode` | 실행되는 줄 하나 | `step`과 `source`는 그 줄의 것이다 |
| `Invoke` | 동작 하나, 쓴 대로 묶은 것 | `args`는 줄에 쓴 순서이고 값은 쓴 그대로다(`12V`는 `12 V`, 단위를 바꾸지 않는다). 그 뒤에 줄이 쓰지 않은 매개변수의 선언된 기본값이 선언 순서로 `PlanValue::Default`로 온다(3.4절). `below_min`은 정적 점검이 본 하한 미만이다(표시용. 가드는 따로 계산한다). `windows`는 그 줄 아래의 `within`들, 줄 순서 |
| `PlanWindow` | `within` 줄이 연 창 | `step`과 `source`는 `within` 줄의 것, `anchor`는 창이 붙은 자리(설계 6.5절의 표), `delay`는 `D .. T`의 `D`, `length`는 `T`(완료 순간 `d`에서 창 끝까지), `entries`는 판정 줄과 `let` 줄을 줄 순서로 |
| `Observer` | 판정 줄 하나: 창 안의 줄이나 테스트 머리의 `watch` | `hold`는 `for D`. `stimulus_unconfirmed`는 3.6절. 사건 읽기의 관측자는 창의 머무름 없는 `expect`와 `never`, 그리고 `watch never`뿐이다: `always`와 `for D`는 등급 규칙이 거부한다(4.4절) |
| `Observation` | 무엇을 읽고 어떻게 판정하나 | `ObservedReading::field`는 읽는 필드다: 쓴 필드, 아니면 읽기의 기본 필드, 아니면 그 하나뿐인 필드. 값 하나짜리 읽기는 읽기 자신의 이름을 필드로 가진다. `poll_period`는 레벨의 선언된 주기이고 사건에는 없다. `effective_period`는 3.5절 |
| `PlanTestExpr` | 판정의 꼴 | 피연산자는 쓴 그대로의 값이다. 단위를 바꾸지 않는다. `Occurs`는 원천만 쓴 조건(사건이 일어남)이다 |
| `PlanValue` | 계획의 값 | `Literal`은 줄에 쓴 그대로, `Dut`은 `$dut.<path>`를 실행의 프로필에서 읽은 값(3.4절), `Slot`은 실행이 채우는 이름, `Default`는 줄이 쓰지 않은 매개변수의 선언된 기본값 |
| `PlanSlot` | `let` 이름, 반복 변수, 핸들 | `id`는 `Plan::slots`에서의 번호다. `value_type`은 `let`이면 원천 필드의 타입, 반복 변수면 나열한 값의 타입, 핸들이면 없다. `step`과 `source`는 그 이름을 짓는 줄의 것이다 |

### 3.1 파일과 범위

- `Plan::files`의 0번은 첫 시험 파일이다. 그 뒤는 그 파일이 `import`한 명령 파일, 프로필의 절차 파일, 팩 그룹의 명령 파일이 입력의 차례로 온다. 실행(여러 시험 파일, 4.11절)이면 입력마다 그 파일들이 인자의 차례로 이어지고 한 다이제스트는 한 번 든다.
- 파일 범위의 `setup`·`teardown`의 줄은 경로가 `file`, `setup`과 `file`, `teardown`이다(꾸러미 S2-C 계획 2절 17번). 새 `ScopeSeg`는 없다.

### 3.2 단계 참조

`StepRef`의 `input`은 그 줄이 든 파일의 다이제스트, `line`은 그 파일에서 1부터 센 물리 줄, `path`는 바깥에서 안으로 적은 범위들이다(`hbs_schema.md` 8.3절의 철자).

| 줄 | 경로 |
|---|---|
| `test` 줄과 테스트 본문의 줄 | `file`, `test:<k>`(그 파일의 k번째 테스트) |
| 테스트의 `setup`·`teardown`의 줄 | 그 뒤에 `setup`이나 `teardown` |
| 파일 `setup`·`teardown`의 줄 | `file`, `setup` / `file`, `teardown` |
| `step` 줄과 그 아래의 줄 | `step` 줄이 선 경로 뒤에 `step:<k>`(그 테스트의 `step` 가운데 파일 순서로 k번째. 그룹 안의 `step`은 그 그룹 파일의 순서) |
| `call` 줄 | 그 줄이 선 경로 뒤에 `call:<그 줄의 번호>` |
| `call`이 펼친 그룹의 줄 | `call` 줄의 경로. `input`과 `line`은 그룹 파일의 것이다. 그래서 한 그룹을 두 번 부르면 단계 참조가 다르다 |
| `call` 줄 아래의 창과 그 판정 줄 | `call` 줄이 선 경로(`call:` 조각 없이): 호출이 끝난 뒤 부르는 쪽에서 판정한다 |
| 동작 줄 아래의 창과 그 판정 줄, `let` 줄 | 그 동작 줄의 경로 |
| `repeat`·`for each` 줄과 그 아래의 줄 | 그 줄이 선 경로. 엔진이 실행 중에 그 줄의 경로 바로 뒤에 `iter:<i>`를 넣는다. 계획 자신의 참조에는 `iter:`가 없다 |
| 테스트 머리의 `watch` 줄 | `file`, `test:<k>` |

- 범위를 여는 노드(`test`, `step`, `call`)의 단계 참조는 그것이 여는 범위의 경로를 가진다. 기록의 `enter`와 `leave`는 그 노드의 단계 참조를 쓰고, 그 안의 줄은 그 경로를 앞부분으로 가진다(`hbs_record.md` 6.5절의 규칙 7).
- 기록의 줄은 계획의 단계 참조를 그대로 쓴다(`hbs_record.md` 4절).

### 3.3 값

- 쓴 값은 쓴 그대로다(1단계 규칙). 시간도 ns로 바꾸지 않는다: `wait 100 ms`의 값은 양 `100 ms`다. 결합은 그 시간이 ns의 정수배인지 본다(4.6절).
- `$dut.<path>`는 실행의 프로필에서 읽은 값(`DutProfile::value_at`)이다: 양, 글, 정수, 참거짓. 이미지(`image.<이름>`)는 그 항목이 쓴 경로(`Value::Path`, 프로필 폴더가 기준)다. 이미지가 읽히는지는 이미지 사실(6절)이 말한다.
  - **역할이 대는 레일(FX-MEAS, 판정 99의 GEN-V-09).** `$dut.role.<역할>.rail.<필드>`(필드는 `nominal`, `min`, `max`, `max_current`)는 그 역할이 `feeds`로 대는 레일의 그 필드다(`hbs_bench.md` 18.1절). 다른 `$dut.` 값과 같은 길이고 새 문법이 아니다: 값은 `PlanValue::Dut { path: "role.main.rail.min", value }`이고, 역할에 `feeds`가 없거나 프로필에 그 역할이 없으면 `dut-value-missing`(4.10절의 4)이다. 목록의 프로필은 각자의 역할과 레일로 본다. 완성은 `values()`의 차례로 그 경로를 낸다(8절). 시험: `tests/scenarios/binding/fx_meas`.
- `$<이름>`은 `param`이면 부르는 쪽의 값으로(`Literal`이나 그 값 그대로) 갈아 끼우고, 반복 변수나 `let`이면 그 슬롯(`Slot`)이다.

### 3.4 선언된 기본값

타입이 매개변수에 선언한 기본값(예: `probe.read32`의 `mask`, `probe.load`의 `verify`)은 계획의 결합이 채우고 출처를 지닌다: `PlanValue::Default(값)`이 줄에 쓴 인자 뒤에 선언 순서로 온다. 가드와 기록은 보낸 값을 그대로 본다. 세계(`hbs_sim`)는 채우지 않는다(꾸러미 S2-C 결정 23절 7). 그룹의 `param … = 값`은 그룹 파일에 쓴 값이므로 `Literal`이다. S2-N9a의 결합부터 채운다. 1단계의 타입(`supply_v1()`)에는 기본값이 없으므로 1단계 입력의 답은 그대로다.

### 3.5 실효 폴 주기

`effective_period`는 엔진이 그 레벨을 표본으로 뽑을 것으로 계획이 보는 주기다: 선언된 주기 × 같은 역할에서 함께 열려 있을 수 있는 폴링 관측자의 수(꾸러미 S2-C OD-32 (a)). 함께 열려 있는 관측자는 한 줄 아래의 창들의 관측자와 그 테스트의 `watch` 관측자다. 창의 관측자, `watch`, `wait until`이 이 값을 가진다. 사건과 한 번 읽기(창 밖의 `expect`, 창 밖의 `let`, 안전 확인)에는 없고, 창 안의 `let`은 관측자가 아니므로 값을 갖지도 세어지지도 않는다. S2-N9b부터 결합이 이 값을 낸다: `wait until`은 그 하나와 그 테스트의 `watch`(같은 역할의 폴링 레벨)를, `watch`는 그 테스트의 `watch`와 그 테스트의 한 줄이 가장 많이 여는 같은 역할의 관측자(한 줄 아래의 창들, `wait until`은 하나)를 센다(15절의 85). 그래서 1단계 입력의 계획은 짝(4.13.4절)이고 1단계 계획 fixture(실효 주기 없음)는 `build`의 답이 아니다(12.2절, OD-20 (b)).

### 3.6 확인되지 않은 자극

`stimulus_unconfirmed`는 창의 `never` 관측자에만 선다. 창이 붙은 줄을 자극으로 본다(설계 6.5절: "창은 자기가 붙은 줄에서 센다").

- 동작 줄 아래의 창: 그 동작이 `confirmed_by`를 선언하지 않았거나, 확인 읽기의 출처가 기댈 수 있는 능력 그룹 가운데 DUT 역할의 `needs`가 들지 않는 것이 하나라도 있으면 선다(꾸러미 S2-C 결정 39절의 1, `fix.md`의 C1). 기댈 수 있는 그룹은 둘이다: 확인 읽기가 든 그룹, 그리고 타입이 선언한 멤버 없는 그룹(능력 표지, `relay`의 `readback`) 모두. 멤버 없는 그룹은 멤버를 선언하지 않으므로 타입은 그 표지가 어느 읽기의 출처를 올리는지 적지 않는다. 그래서 계획은 그 확인이 표지 없이도 서는지 모르고, 모르는 확인은 확인이 아니다(정직성 규칙 1, 2). 타입의 상한(`Reading::origin`)만으로는 모자란다: 그룹은 열린 장비마다 알린다(설계 3장: 되읽기 없는 릴레이는 지령(미확인), 설계 6.7절: "되읽기 없는 릴레이의 `close`처럼 확인되지 않는 자극", 꾸러미 S2-C 계획 계약 25: "the type's ceiling is not enough"). 예: `ecu_a`의 `ign`(`needs` 없음)에서 `ign.close`는 확인되지 않는 자극이고 `needs = ["readback"]`인 역할에서는 확인되는 자극이다. `supply@1`의 `on`(확인 읽기 `output`은 뿌리의 것이고 타입에 멤버 없는 그룹이 없다)은 어느 프로필에서나 확인되는 자극이다.
- 프로필이 없으면(OD-70 (a)) 어느 그룹도 보장되지 않는다: 위의 그룹이 하나라도 있는 확인은 확인이 아니고 깃발이 선다. 그룹에 기대지 않는 확인(`supply@1`의 `on`)은 프로필 없이도 확인이다. 위치를 프로필이 골라야 하는 역할(`relay`)도 그 줄들은 타입에 묶이므로(4.10절의 18) 깃발과 경고가 그대로 선다. 이 검사는 프로필 없는 결합에서도 돈다(4.13.1절의 "프로필" 칸).
- `call` 줄 아래의 창: 그 호출이 펼친 동작 가운데 하나라도 위의 뜻에서 확인되지 않으면 선다. 코드 명령의 `call`은 확인 읽기를 선언하지 않으므로 그 아래의 창에는 언제나 선다. 코드 명령을 부르는 그룹의 `call` 아래의 창도 그렇다(FR-FNA-17, 설계 6.7절의 약한 근거).
- 블록 자리의 창, `start` 아래의 창, `watch`: 그 줄에 자극이 없으므로 서지 않는다.

깃발이 선 관측자의 줄은 경고 `stimulus-unconfirmed`(키워드 `never`)도 받는다(설계 5장 13번). 엔진은 이 깃발을 판정의 주석으로 옮기고, 자극의 확인이 관측한 출처로 확인이 아니었을 때도 주석을 붙인다. 지우지 않는다(꾸러미 S2-C 계획 계약 25).

## 4. 결합 `build`

4.1~4.9절은 계약 43의 결합이고, 4.10절이 S2-N9a가 그 위에 더한 계약 25의 결합이다. 정적 검사(4.13절)는 S2-N9b가 구현했다.

- 입력 `files[0]`이 시험 파일이다. `dut`가 없으면 프로필 없는 결합이다(4.10절의 10). `files`가 비면 아무것도 없는 계획이다: 파일, 파일 범위, 역할, 테스트, 진단이 없고(범위를 둘 문서가 없다) `profile`은 받은 프로필이다. `build(input)`은 `build_run(&[input])`이다.
- 다른 파일에는 `import` 줄, 실행의 프로필의 절차 파일(`DutInput::procedures`), `pack_groups`로 닿는다(4.10절의 1). `Plan::files`는 입력의 파일 모두이고, 그룹을 펼친 파일만 그 스크립트의 진단이 계획에 온다(4.10절의 9).

### 4.1 역할

- `uses TYPE ROLE [needs G..]` 줄마다 역할 하나를 묶는다. DUT 프로필에 그 역할이 없으면 `role-undeclared`다. 다만 그 역할을 이 실행이 건너뛰는 테스트(`duts`, `needs`)만 쓰면 오류가 아니다(판단 D-20): 그 테스트는 건너뜀과 이유로 보이고 역할은 묶지 않는다. 실행이 묶는 줄(파일 `setup`·`teardown`, 적용되는 테스트, 그 줄이 부르는 그룹)이 그 역할을 부르거나 어느 테스트도 그 역할을 쓰지 않으면(설계 6.9절의 말뭉치) 지금처럼 오류다. 여러 파일의 실행에서도 그 판단은 파일마다다. 그리고 프로필이 준 타입 이름이 `uses`의 타입 이름과 다르면 `role-type-mismatch`, 레지스트리가 그 이름을 모르면 `unresolved`, 그 이름의 major가 둘 이상이면 `type-ambiguous`(OD-25), `needs`의 그룹은 그룹마다 `group-missing`이다(1단계의 결합은 그룹을 묶지 않는다). 같은 역할의 둘째 `uses` 줄은 `role-duplicate`이다.
- 묶이지 않은 역할에는 `PlanRole`이 없다. 그 역할을 부르는 줄은 노드가 되지 않고 따로 진단을 받지 않는다: `uses` 줄의 진단 하나가 그 줄들을 대신한다.
- `PlanSafe`: 타입의 `safe.verb`가 `verb`, 그 동작의 효과 등급이 `effect`다. `safe.confirm`(왼쪽이 맨 이름인 조건)은 4.4절과 같은 방법으로 이 역할의 `Observation`이 된다. S2-N9a부터 역할의 안전 상태는 `DeviceType::safe_for`, 그 효과는 `DeviceType::effect_of`(그 역할에서의 등급)로 묶는다(4.10절의 8). 1단계의 타입은 고정된 안전 상태라서 1단계 입력의 답은 그대로다.

### 4.2 테스트와 구획

- `test` 줄마다 `PlanTest` 하나. 테스트 범위의 `setup`, 본문, `teardown`의 줄이 각 목록이 된다. 머리 줄(`id`, `tags`, `duts`, `needs`, `on fail`, `watch`)은 4.10절의 7과 14다. 머리 줄이 없으면 값은 비고 `on_fail`은 `Stop`이다.
- 파일 범위의 `setup`, `teardown`은 그 파일 범위(`FileScope`)의 목록이다(3.1절).
- `about`과 `hbt` 줄은 노드가 되지 않는다. 스크립트가 `Broken`, `Uninterpreted`로 둔 줄은 노드가 되지 않고 진단을 새로 받지 않는다: 스크립트의 진단이 그대로 계획에 온다.
- **뒤 계약의 꼴(꾸러미 S2-C 계획 W-2, W-4).** S2-N9a 앞에 결합이 줄, 조건, 값의 `not-supported-yet`으로 답하던 꼴(계약 22의 새 줄 종류, 벤더 동작, 머무름 `for D`, 읽기의 인자, `$`인 원천, 원천만 쓴 조건, `contains`, `matches`, 문자열, 허용 오차, `0x`·`0b` 수, 바이트, `$` 참조, 맨 앞 값)은 S2-N9a가 묶는다(4.10절). 남은 것은 코드 명령의 `not-supported-yet` 하나였다(2절). 그것도 뒤에 없어짐(S47-X, S5-N4): 결합이 코드 명령을 묶고, 출력 하나가 정해지지 않는 원천 `call …`은 `call-output-unavailable`이다(4.12절). 그 꼴을 박아 둔 시험(`tests/cases`, `tests/handover`, `tests/safe_forms`, `tests/properties`)은 S2-N9a가 새 답으로 옮겼다(13.4절).
- 테스트가 하나도 없는 파일은 테스트가 없는 계획이다. 진단이 없으면 돌 수 있다.

### 4.3 동작 줄

- 역할이 이 파일의 `uses`에 없으면 `role-unknown`(범위: 역할 토큰).
- 동작이 그 역할의 타입에 없으면 `unresolved`(범위: 동작 이름 토큰. 심각도 `unresolved`).
- 이름 없는 맨 앞 값이 있는데 동작이 맨 앞 인자를 선언하지 않으면 `primary-undeclared`(범위: 그 값).
- 인자는 이름으로 묶는다. 선언에 없는 이름은 `arg-unknown`(범위: 인자 이름), 같은 이름 두 번은 둘째의 `arg-duplicate`(범위: 둘째 인자 이름), 필수 인자가 없으면 빠진 인자마다 `arg-missing`(범위: `ROLE.VERB` 토큰, 곧 역할의 시작부터 동작 이름의 끝까지). 선언된 기본값이 있는 매개변수는 필수가 아니고, 줄이 쓰지 않으면 `PlanValue::Default`로 채운다(3.4절).
- 값과 타입: 양을 선언한 인자에 단위 없는 수는 `unit-missing`, 단위 표에 없는 단위 낱말은 `unit-unknown`(범위: 단위 낱말), 다른 차원의 양은 `dimension-mismatch`, 그 밖에 맞지 않는 값(양 자리의 낱말, 열거에 없는 낱말 등)은 `value-type`(범위: 값 토큰).
- 한계: `limit`이 붙은 인자의 값을 역할의 묶음(`DutProfile::limit(역할, 종류)`)에 댄다. 최대를 넘으면 `limit-exceeded`(범위: 값 토큰, 데이터: `LimitNote { limit: <묶음의 origin>, limit_kind, bound: <최대>, got: <쓴 값>, from: "arg:<인자 이름>" }`). 0보다 작으면 `limit-negative`(범위: 값 토큰, 데이터 없음). 최소 아래는 허용하고 `Invoke::below_min`에 `LimitNote { limit: <min_origin>, bound: <최소>, .. }`를 적는다. 역할에 그 한계 종류의 묶음이 없으면 `limit-unbound`(범위: `ROLE.VERB` 토큰)다(ADR 0021). 비교는 `Quantity::compare`로 한다. 한 값의 한계 판단은 가드의 규칙(`hbs_engine.md` 6.1절)과 같은 차례로 하나만 낸다: 견줄 수 없음, 0보다 작음, 최대 초과, 최소 아래. 거부되는 값(음수, 초과)에는 `below_min`을 붙이지 않는다.
- 견줄 수 없는 값: 묶인 값이 묶음과 견줄 수 없으면 그 값에 진단을 내고(범위: 값 토큰) 그 줄은 노드가 없다(15절의 17). `Quantity::compare`의 오류마다 종류가 하나다: 다른 차원은 `dimension-mismatch`, 기준 단위로 바꾸면 `Inexact`나 `Overflow`인 수는 `value-type`, 눈금이 다른 두 온도(`degC`와 `K`)는 `temperature-scales`, 허용 오차의 두 오류(`ToleranceBelowZero`, `RatioOfTemperature`)는 `tolerance-below-zero`, `ratio-of-temperature`다. 와일드카드로 받는 오류는 없다: `QuantityError`에 갈래가 늘면 결합이 컴파일되지 않는다(꾸러미 S2-C 결정 11절, 14절, 15절). 양이 아닌 값에 붙은 한계는 `value-type`이다.
- `requires_fresh`: 동작이 사전 조건으로 읽는 읽기의 필드 가운데 `limit`이 붙은 필드마다, 역할에 그 한계 종류의 묶음이 없으면 `limit-unbound`(범위: `ROLE.VERB` 토큰). `requires_fresh`가 타입에 없는 읽기를 가리키면(손으로 지은 타입) `unresolved`(범위: `ROLE.VERB` 토큰)이고 노드가 없다(15절의 17). 되읽은 값과 한계의 비교는 실행 때 가드가 한다. 그래서 `on`의 `below_min`은 계획에서 언제나 비어 있다.
- 줄이 다 묶였을 때만 `Invoke` 노드가 생긴다(4.7절).

### 4.4 창과 판정 줄

- 동작, `start`, `call` 줄 아래의 `within`마다, 그리고 블록 자리의 `within`마다 창 하나다(4.10절의 5). 지연(`D .. T`의 D), 길이(T), `full`은 쓴 그대로다. 길이나 지연이 묶이지 않은 `within`은 창이 없고, 그 아래 판정 줄은 여전히 묶어 진단을 낸다(15절의 19).
- 창 안의 `expect C [for D]`, `always C`, `never C`는 `Observer`다. 왼쪽은 `role.reading[.field]`(인자와 함께)다. 맨 이름은 `operand-not-allowed`(범위: 그 이름). 슬롯(`$name`)과 `call`은 `source-not-sampled`(범위: 원천 토큰, 노드 없음)다. 창 안의 `let`, `wait until`, 테스트 머리의 `watch`도 같다(4.4.1절). 역할이 없으면 `role-unknown`, 읽기가 타입에 없으면 `unresolved`(범위: 읽기 이름. 심각도 `unresolved`), 필드가 그 읽기에 없으면 `field-unknown`(범위: 필드 이름). 필드를 쓰지 않으면 읽기의 기본 필드, 그것도 없으면 그 하나뿐인 필드이고, 필드가 여럿인 읽기를 필드 없이 쓰면 `field-unknown`(범위: 읽기 이름)이다.
- 사건 읽기에는 `always`와 머무름을 걸지 않는다(설계 6.5, 6.6절: `always C`는 구간 내내, `expect C for D`는 D 동안 참인지를 보는데 사건은 순간이다. 꾸러미 S2-C 결정 49절의 1). 창 안의 `always`가 사건을 읽으면 `always-on-event`(범위: 원천 토큰)이고, 그 줄은 조건의 시험을 묶지 않으며(창 밖 `expect`의 `needs-window`처럼 등급 규칙이 먼저다) 노드가 없다. 창 안의 `expect … for D`가 사건을 읽으면 `hold-on-event`(범위: 그 시간 값)이고 노드가 없다. 테스트 머리의 `watch always`가 사건을 읽어도 `always-on-event`이고 관측자가 없다(4.10절의 6). 사건은 창 안의 머무름 없는 `expect`, `never`, `let`과 `watch never`로 읽는다.
- 조건의 값은 그 필드의 타입으로 묶는다(4.3절의 값 진단과 같다). 양에 허용 오차 없는 `==`나 `!=`는 `eq-needs-tolerance`(범위: 연산자).
- 동작 줄에 지연 없이 붙은 창의 `always`와 `never`마다 경고 `window-from-send`(범위: 키워드)를 하나 낸다: 보내는 순간부터 판정한다(설계 6.5절). 경고는 계획을 멈추지 않는다. `call` 아래와 블록 자리의 창은 받지 않는다(4.13절).
- 창 밖의 `always`와 `never`, 창 밖의 `expect … for D`, `always`·`never`의 `for D`, 아래에 줄이 없는 `within`은 스크립트의 진단(`structure`, `hbs_script.md` 19.3절)이 대신한다: 결합은 진단을 더하지 않고, 앞의 셋은 노드가 없으며 빈 창은 관측자 없이 남는다(4.12절, 꾸러미 S2-C 결정 29절의 4).
- `Observation`은 `ObservedSource::Reading { role, reading, field, args(쓴 인자, 그다음 선언된 기본값), class(타입이 선언한 등급), poll_period(레벨의 선언된 주기, 사건은 없음), effective_period(3.5절) }`이나 `ObservedSource::Slot`과, `Compare`, `InRange`, `Near`, `Contains`, `Matches`, `Occurs` 가운데 하나(값은 쓴 그대로)다.

#### 4.4.1 시간에 걸쳐 읽는 줄의 원천 (FX-ENG2, FR 판정 96의 D-4, FR-FNA-9)

창 안의 판정 줄과 `let`, `wait until`, 테스트 머리의 `watch`는 원천을 시간에 걸쳐 읽는다: 표본 순간마다 읽거나(레벨), 스트림의 항목을 받는다(사건). 그런 줄의 원천은 역할의 읽기여야 한다.

- `$name`은 실행에서 값 하나를 지닌다(`let`이 한 번 채우고 바꾸지 않는다, 반복 변수는 계획이 쓴 값이다). 그 값은 창이나 대기 동안 바뀌지 않는다.
- `call`(코드 명령의 출력)은 표본 순간이 없다. 선언에 폴 주기가 없고 스트림도 아니다(`hbs_catalog.md`의 코드 명령 선언).
- 설계 6.4~6.6절은 그런 줄에 뜻을 정하지 않았다. 그래서 계획이 `source-not-sampled`(error, 범위: 원천 토큰, 데이터 없음)로 거부하고 그 줄은 노드가 없다. 엔진은 그런 줄을 만나지 않는다(엔진이 받으면 `Engine::new`가 `UnexpectedInput`으로 거부한다, `hbs_engine.md` 3절).
- 창 밖의 `expect`와 `let`은 그 자리에서 한 번 읽는다. 원천이 `$name`이나 `call`이어도 지금처럼 받는다(4.5절).
- 원천을 묶은 뒤, 등급 규칙(`wait-until-event`, `always-on-event`)과 시험보다 먼저 본다.

#### 4.4.2 파생 읽기의 패턴 (FX-ENG3, FR 판정 96의 판단 3, FR-ALL-07)

추출기가 읽는 파생 읽기(`hbs_catalog.md` 16.4.1절의 `number_source`, std의 `console.number`)의 입력 `pattern`은 엔진이 그 읽기의 항목을 뽑는 패턴이다. 계획은 엔진과 같은 함수(`hbs_catalog::extract::NumberPattern::parse`)로 본다.

- `pattern` 인자의 값은 계획을 지을 때 알려진 값이어야 하고(쓴 값, `$dut.` 값, `for each`가 나열한 값마다) 그 값이 패턴이어야 한다(`{}` 정확히 한 번). 아니면 `pattern-invalid`(error, 범위: 그 인자의 값, 데이터 없음)다. `$name`(실행이 채우는 값)은 계획 때 알 수 없으므로 `pattern-invalid`다.
- 묶이지 않은 인자(타입이 틀린 값 등)는 그 진단만 선다. 추출기가 읽지 못하는 선언의 파생 읽기는 이 검사를 받지 않는다(엔진이 돌리지 않는다, `hbs_engine.md` 3절).
- 읽기의 값 타입은 지금처럼 `unit` 인자가 준 단위의 차원이다.
- 시험: `tests/scenarios/binding/fx_eng3`의 `a_pattern_holds_one_placeholder_and_is_known_when_the_plan_is_made`.

### 4.5 창 밖의 `expect`

창 밖의 `expect C`는 `Check(Observation)` 노드다(설계 6.6절: 그 자리에서 한 번 읽어 판정한다, 레벨만. 사건은 `needs-window`). 왼쪽과 값의 규칙은 4.4절과 같다. 왼쪽은 슬롯(`$name`, `let`이나 반복 변수)이나 `call`(코드 명령의 하나뿐인 출력)일 수도 있다(설계 6.4절).

### 4.6 `wait`

`wait D`는 `Wait { duration: Literal(D) }` 노드다. D는 시간 차원의 양이어야 하고(`unit-missing`, `unit-unknown`, `dimension-mismatch`), ns의 정수배가 아니면 `duration-not-whole-ns`(범위: 값 토큰). 0보다 작거나 `u64` ns를 넘는 시간은 `value-type`이다. `within`의 길이와 지연, `timeout`도 같은 규칙이다. D는 `$dut.` 값이나 시간 타입의 `$name`일 수 있고, 반복 변수면 나열한 값마다 본다(4.10절의 3). `wait until C timeout D`는 `WaitUntil` 노드다(레벨만, 사건은 `wait-until-event`).

### 4.7 노드가 생기는 때

- 줄의 모든 부분(역할, 동작이나 읽기, 인자와 값)이 묶였을 때만 노드가 생긴다. 묶이지 않은 부분이 있는 줄은 노드가 없고, 그 줄의 진단이 계획을 돌지 못하게 한다. 없는 인자나 묶음을 기본값으로 채운 노드는 없다(3.4절의 선언된 기본값은 채우는 것이 아니라 선언을 옮기는 것이다).
- 한계의 진단(`limit-exceeded`, `limit-negative`, `limit-unbound`)과 경고는 다 묶인 값에 대한 판단이다. 그 줄의 노드는 남는다. 그래서 돌지 않는 계획에도 그 줄이 무엇을 하려 했는지가 보인다(`limit_static`의 `set`, `demo_fan_limit`의 `set_speed`).
- 노드가 없는 동작 줄 아래의 `within`과 판정 줄도 노드가 없고 따로 진단을 받지 않는다.

### 4.8 단계 참조와 원천 위치

3.2절의 규칙이다. `SourceMap::line`은 그 줄의 `LineId`, `SourceMap::range`는 그 줄의 스크립트 노드 범위, `SourceMap::file`은 그 파일의 번호다. 같은 입력은 같은 id와 범위를 준다.

### 4.9 진단

- 스크립트의 진단은 모두 바뀌지 않고 계획에 온다.
- 계획의 진단은 층 `binding`이다. 심각도는 4.12절의 표다.
- 파일마다 진단 목록은 범위 시작의 순서다. 시작이 같으면 스크립트의 진단이 먼저 그 순서대로, 그다음 결합의 진단이 생긴 순서대로다. 첫 시험 파일의 것은 `diagnostics()`, 다른 파일의 것은 파일 번호와 함께 `foreign_diagnostics()`에 든다(범위는 그 문서 없이는 뜻이 없다).
- 진단의 같음은 `message`를 보지 않는다(`hbs_schema.md` 9.2절). 시험은 종류, 범위, 심각도, 층, 데이터를 견준다.

### 4.10 계약 25의 결합 (S2-N9a)

부록 A 4.2절의 1~13번이 이 절의 글이다. 줄이면:

1. **파일과 이름(설계 6.8절).** `import`는 들여온 파일의 그룹만 들여온다(테스트와 그 파일의 `import`는 아니다). 그룹은 자기를 정의한 파일의 이름 공간에서 펼친다. 서로 들여오는 파일은 순환의 `import` 줄마다 `import-cycle`, 보이는 같은 이름의 그룹 둘은 `import` 줄의 `group-duplicate`다. `ImportTarget`의 `Missing`과 `NotText`는 `import-missing`, `CaseMismatch`는 `import-case`, `PathForm`은 `import-path`, `Unreadable`은 `import-unreadable`이다. S3-CX a의 작은 계약 변경으로 이 진단의 메시지는 기존 문장 뒤에 `: <쓴 import 경로>: <detail>`을 붙인다. 꾸러미 UXR-L1 뒤 두 언어가 모두 붙이고 `detail` 앞에 원문 표지가 선다: `…: <경로>: raw text: <detail>` / `…: <경로>: 원문: <detail>`(전에는 한국어 문장에만 붙었다). 읽기 실패의 원인과 입력 한도를 버리지 않는다(범위: `import` 줄의 경로 토큰. 꾸러미 S2-C 결정 23절 10: 두 읽기 결과는 버리지 않는다). `call dut.<이름>`은 프로필의 절차 파일에서, `call <팩>.<이름>`은 레지스트리의 그룹 명령과 `pack_groups`가 가리키는 그 명령 파일에서 푼다.
2. **펼침과 그 대응표(설계 5장, ACC-2.4).** 그룹의 `call`은 호출 자리와 펼친 줄을 자식으로 가진 `Call` 노드다. 단계 참조는 3.2절. 매개변수는 펼칠 때 갈아 끼운다: 값 매개변수는 부르는 쪽의 `PlanValue`나 선언된 기본값(`Literal`), 역할 매개변수는 부르는 쪽의 역할. 정적 검사는 펼친 노드에서 돈다. 펼친 줄의 진단은 그룹 파일의 진단(`foreign_diagnostics`)이고, 테스트 파일의 `call` 줄은 계획을 돌지 못하게 하는 `call-has-errors` 하나를 받는다. 되부름은 `group-recursion`, 깊이는 `hbs_catalog::MAX_CALL_DEPTH`, 크기는 `MAX_PLAN_NODES`로 묶는다(`expansion-limit`).
3. **반복(설계 6.8절).** `Repeat`과 `ForEach`는 몸을 한 번 가진 노드다. 펼치지 않는다. 반복 변수를 읽는 몸의 정적 검사는 나열한 값마다 돈다. 상한은 `MAX_REPEAT`, `MAX_LOOP_DEPTH`, `MAX_EACH_VALUES`(`repeat-limit`).
4. **값.** 3.3절. `$dut.<path>`가 실행의 프로필이나 목록의 프로필에 없으면 `dut-value-missing`(데이터: `Profile { profile }`). `$name`이 없으면 `ref-unknown`, 타입이 자리에 맞지 않으면 `ref-type`. `let`은 한 범위에서 한 번(`let-duplicate`). 허용 오차 `v +- t`는 `PlanTestExpr::Near`이고 `hbs_schema::Tolerance`로 본다.
5. **창(설계 6.5절).** 동작, `start`, `call` 아래와 블록 자리의 `within`마다 `PlanWindow` 하나와 그 `anchor`. 한 줄 아래의 창들은 줄 순서. 지연, 길이, `full`은 쓴 그대로. 판정 구간은 엔진이 계산한다.
6. **레벨과 사건(설계 6.6절).** `ObservedReading::class`는 타입이 선언한 등급이다. 4.12절의 종류(`needs-window`, `occurs-needs-event`, `wait-until-event`, `hold-on-event`, `always-on-event`, `needs-hold`, `order-on-word`)가 1.2절의 등급 규칙이다. `always-on-event`(S2-N9c)는 창 안의 `always`와 테스트 머리의 `watch always`가 사건을 읽을 때다(범위: 원천 토큰, 4.4절). 그 `watch` 줄은 관측자가 없다.
7. **`duts`와 `needs`(설계 6.7절).** 테스트에 `duts` 줄이 있고 실행의 프로필이 거기 없으면 `skip: NotApplicable`, `needs`의 기능이 실행의 프로필에 없으면 `FeatureMissing`이다. 건너뛴 테스트는 노드가 없고 실행의 프로필에 대한 결합 진단도 없다. `$dut` 검사와 `call dut.<그룹>` 검사는 목록의 모든 프로필에 대해 돈다(OD-28 (a)). `$dut` 검사는 값이 있는지만이 아니다(FR-FNA-13, CHK-6): 목록의 프로필이 그 자리의 타입과 다른 값을 지니면 그 값의 진단(`dimension-mismatch`, `value-type`), 그 값이 선언된 범위 밖이면 `range-exceeded`, 한계에 묶인 인자의 값이 그 프로필의 그 역할 묶음의 최대를 넘으면 `limit-exceeded`(주석과 함께), 0보다 작으면 `limit-negative`다. 모두 데이터 `Profile { profile, limit }`이고(4.12절) 줄의 노드는 실행의 프로필이 묶는다. 목록의 프로필에 그 한계 종류의 묶음이 없으면 여기서는 말하지 않는다. 파일 `setup`·`teardown`은 실행의 프로필과 그 파일의 어느 테스트든 나열한 모든 프로필에 대해 본다. 역할도 목록의 프로필마다 본다(판단 D-23): 테스트(그리고 파일 `setup`·`teardown`)가 쓰는 역할(동작과 `start`의 역할, 읽기의 역할, `call`의 낱말 인자)마다, 그 테스트가 적용되는(`needs`의 기능을 모두 선언한) 목록 프로필에 그 역할이 없으면 `role-undeclared`, 타입이 다르면 `role-type-mismatch`, `uses … needs`의 그룹이 그 역할의 `needs`에 없으면 `group-missing`이다. 자리는 `uses` 줄의 토큰이고 데이터는 `Profile { profile, limit: None }`, 글은 그 프로필의 이름을 든다. 프로필과 토큰마다 한 번이다. `listed`의 `NotLoaded`는 그 이름을 쓴 `duts` 줄의 이름 토큰에 `dut-profile-unreadable`이고, 호출자가 아무것도 주지 않은 이름은 `dut-profile-unknown`이다(OD-69 (a)). 판단 D-21: 둘 다 경고이고 글은 프로필의 이름과 원인(없음, 읽지 못함과 적재기의 이유)을 든다. 그 테스트와 같은 파일의 다른 테스트는 실행의 프로필로 그대로 돈다.
8. **역할의 안전 상태.** `DeviceType::safe_for`로 역할의 위치를 묶는다: `Reach`(위치가 있으면 `position`도), `Nothing`, `NoneDeclared`. 타입에 없는 위치는 `safe-word-unknown`, 기본값이 없는데 위치를 쓰지 않으면 `safe-word-missing`이다(범위: `uses` 줄의 역할 토큰).
9. **진단.** 4.9절. 돌 수 있다는 것은 펼친 노드가 온 어느 파일에도 오류와 풀리지 않음이 없고 프로필이 있다는 것이다. 힌트와 경고는 계획을 멈추지 않는다.
10. **프로필 없는 결합(OD-70 (a)).** `dut`가 없으면 역할은 `uses` 줄이 쓴 타입에 묶고, 프로필이 있어야 하는 검사는 하지 않는다. 계획의 `profile()`이 없음이 그것을 값으로 말하고, `into_runnable`은 그 계획을 돌려준다.
11. **이 단계의 골격에 대한 답.** 13번의 `source-mismatch`(스크립트의 줄 id가 그 문서의 것이 아님, 그 파일의 범위 `0..0`)로 1단계의 15절 23번이 닫힌다. 그런 파일은 아무것도 묶지 않는다: 시험 파일이면 역할도 테스트도 없고, 들여온 파일이면 그 그룹이 보이지 않는다.

S2-N9a가 위의 글을 구현하며 정한 읽기다(15절의 44~67에 근거와 함께 있다).

12. **반복의 깊이.** `MAX_LOOP_DEPTH`는 펼친 계획의 깊이를 센다: 호출 너머까지, 시험 파일의 반복과 그것이 부른 그룹의 반복을 합친다(꾸러미 S2-C 결정 31절의 9). 그래서 가장 깊은 계획은 18겹(파일, 테스트, `step`, 호출 8, 반복 8)이고 기록의 `MAX_SCOPE_DEPTH`(64) 안에 든다. 아홉째 반복 줄은 `repeat-limit`(범위: 그 줄의 노드 범위)이고 노드가 없다.
13. **호출의 깊이와 크기.** `MAX_CALL_DEPTH`(8)겹까지 부른다: 여덟째 그룹 안의 `call` 줄이 `expansion-limit`이다. 묶은 줄(펼친 줄 포함)이 `MAX_PLAN_NODES`를 넘은 뒤의 `call` 줄도 `expansion-limit`이고 펼치지 않는다. 한 그룹을 여러 번 펼쳐도 그 그룹 파일의 같은 진단은 한 번이다(여럿의 집합으로: 한 번의 펼침이 낸 같은 진단 둘은 둘이다). `call-has-errors`의 줄은 노드가 남는다: 펼친 것 가운데 묶인 것을 보이려고다.
14. **머리와 프로필.** `id`와 `on fail`은 테스트의 처음 것이다. 테스트 제목이 파일의 다른 테스트의 첫 `id`이거나 테스트의 첫 `id`가 다른 테스트의 제목이면 둘 가운데 뒤의 것(제목이나 `id`의 이름)에 `test-name-ambiguous`다(판단 D-16, FR-ALL-01): `--test`의 이름 하나가 테스트 하나를 가리킨다. 같은 제목 둘, 같은 `id` 둘은 스크립트의 진단이 대신하고, 제목과 `id`가 같은 테스트 하나는 테스트 하나다. `duts`의 이름 가운데 실행의 프로필도 목록의 프로필(`Listed::Profile`)도 아닌 것은 `dut-profile-unknown`, `Listed::NotLoaded`인 것은 `dut-profile-unreadable`(메시지에 적재기의 이유)이다. `feature-missing`은 `duts` 줄이 있고 그 모든 이름의 프로필이 주어진 테스트에서만 선다(모르는 프로필은 기능이 없는 프로필이 아니다). 건너뛴 테스트도 그 `duts`의 목록의 프로필에 대해 `$dut.` 값과 `call dut.` 줄을 본다. 그 값은 `watch` 줄의 것과, 테스트가 부르는 그룹(파일의 이름 공간과 팩의 그룹, 그 그룹이 부르는 그룹, `MAX_CALL_DEPTH`까지, 그룹마다 한 번)의 것도 든다(FR-FNA-19). 그룹의 값의 진단은 그룹 파일의 것이고, 그런 진단이 선 그룹을 부른 테스트 파일의 `call` 줄은 `call-has-errors`다. 프로필이 없으면 이 셋은 보지 않는다.
15. **이름.** `$name`은 둘러싼 그룹의 `param`(부르는 쪽의 값), 둘러싼 `for each`의 변수, 같은 범위에서 앞선 `let`(범위: 테스트, 파일 범위, 그룹의 펼침)이다. 파일 `setup`의 `let`과 핸들은 파일 `teardown`과 그 파일의 테스트에서도 보인다(파일 `teardown`의 것은 그 안에서만). 그룹 안에서는 그 그룹의 이름만 보인다. `$name.field`는 이 판의 값이 아니다(`ref-type`): 슬롯은 필드 하나를 지닌다. `stop h`와 `attach h`는 그 자리에서 보이는 `start … as h`의 슬롯이고, 없으면 `stop-without-start`(범위: 핸들 이름)다. 멈춘 핸들을 다시 멈추는 것, `start-duplicate`, 범위 끝에 남은 것은 차례가 있는 검사(4.13절, S2-N9b)다.
16. **반복의 값.** `for each`의 값은 쓴 꼴로 타입을 가진다(소수점 없는 수와 `0x`·`0b` 수는 `int`, 양은 그 단위의 차원, `true`·`false`는 `bool`, 그 밖의 낱말은 그 낱말들의 열거, `"…"`는 `text`, `'…'`는 `path`, `hex"…"`는 `bytes`). 한 줄의 값은 한 타입이고(열거는 낱말을 합친다) 다른 타입의 값은 `value-type`이다. 반복 변수가 닿는 자리의 한계, 범위, 시간은 나열한 값마다 그 값의 자리에서 본다.
17. **값의 꼴.** `0x`·`0b` 수는 `int`과 `address`에, 소수점 없는 수는 `address`에도 받는다. `'…'`는 `text`에도 받는다. `unit` 타입에는 단위 표의 기호인 낱말이고(없으면 `unit-unknown`, 범위: 그 값), 파생 읽기(`console.number`)의 값은 그 `unit` 인자의 차원의 양이다. 허용 오차는 `==`, `!=`의 값으로만 받는다(다른 자리는 `value-type`, 범위: 그 값). 허용 오차의 차원은 중심과 같거나 비율이어야 하고(`dimension-mismatch`, 범위: 허용 오차), 두 값이 알려지면 `hbs_schema::Tolerance::bounds`의 오류를 허용 오차에 낸다.
18. **역할의 안전 상태와 프로필.** 프로필이 없으면 `safe_for(None)`이다. 위치를 프로필이 골라야 하고 기본값이 없는 타입(`relay`)의 역할은 그 줄들을 타입에 묶고, 계획에 그 타입과 `RoleSafe::NotKnown`(위치 없음)의 `PlanRole`로 남는다: 빠지지 않고 "모름"으로 보인다(꾸러미 S2-C 결정 35절의 3, 계약 변경, S2-N9b). 계획 글은 ` safe unknown`이다(5절). 그 계획은 프로필이 없어 돌지 않는다.
19. **들여오기.** 입력이 답을 주지 않은 `import` 줄(그 파일의 `SourceFile::imports`에 줄 id가 없다)은 `import-missing`이다. 한 파일이 같은 이름의 그룹을 둘 정의하면 둘째 `group` 줄의 이름에 `group-duplicate`이다. 같은 이름이 둘 보이는 그룹의 `call` 줄은 노드도 진단도 없다: 그 줄의 진단이 그것을 대신한다. 시험 파일과 그 `import`가 닿는 모든 파일의 `import` 줄을 본다.
20. **이름의 풀이.** `call` 줄의 이름 하나는 그 줄이 든 파일의 이름 공간이다. `dut.<이름>`은 실행의 프로필의 절차 파일의 그룹이고, 프로필이 없으면 노드도 진단도 없다(판단 D-7, FR-FNA-14). 판단 D-22: 절차 파일의 이름 공간은 테스트 파일처럼 자기 그룹과 그 `import`가 들여온 그룹이고, 프로필의 절차 파일이 여럿이면(`DutInput::procedures` 다음에 `ProcedureLayers`의 먼 층의 것, 가까운 층부터) 그 이름을 가진 첫 층의 그룹이다: 가까운 층의 같은 이름 그룹이 이기고 먼 층의 다른 그룹은 남는다. 한 층 안에 그 이름이 둘이면 그 층의 `group-duplicate`가 대신한다. 목록의 다른 프로필은 같은 규칙으로 자기 절차 파일들에 그 그룹이 있는지만 본다(판단 D-19, 없으면 그 프로필과 함께 `unresolved`). 그 글은 그룹이 없는 프로필의 이름과 "그 절차 파일에 이 그룹이 없음"(절차 파일이 없으면 그 사실)을 말한다. 실행의 프로필에 없을 때도 같은 글이다(GEN-V-07). 실행의 프로필의 절차 줄은 그 프로필의 값으로만 검사한다: 목록의 다른 프로필의 값으로 남의 절차 줄을 검사하지 않는다. 그 프로필의 절차는 그 프로필로 도는 실행이 검사한다. 점이 든 다른 이름은 레지스트리의 그룹 명령이고, 멤버 명령이나 `pack_groups`가 그 명령 파일을 주지 않은 그룹 명령은 `unresolved`다. 벤더 동작은 19절의 색인에 선언된 경우 결합하고, 선언이 없거나 충돌하면 `unresolved`(범위: `VENDOR.VERB`)다. 그룹의 정의(매개변수)는 `hbs_catalog::group_command`의 것이고, 그것이 거절한 `param` 줄은 그룹 파일의 `unit-unknown`이나 `value-type`이며 그 `call` 줄은 `call-has-errors`다.
21. **역할 인자.** 역할 매개변수의 인자는 부르는 쪽의 역할 이름(낱말)이고, 그 역할의 타입 이름이 매개변수의 타입이어야 한다(아니면 `value-type`, 범위: 그 값). 그룹이 역할 매개변수가 아닌 역할을 쓰면 `role-unknown`이다(설계 6.8절).
22. **프로필 없는 `$dut.`.** 실행의 프로필이 없으면 `$dut.` 값은 알려지지 않아 그 줄은 노드가 없고 진단도 없다: 계획의 `profile()`이 없음이 그것을 말한다.
23. **한 실행의 파일들.** `role-conflict`는 두 파일의 `PlanRole`이 타입 id나 위치에서 다를 때이고, 앞 파일의 것이 실행의 역할이다. 그 진단의 데이터는 그 역할을 처음 묶은 시험 파일이다(`File { input: <그 파일의 다이제스트> }`, 꾸러미 S2-C 결정 39절의 2, `fix.md`의 C2): 바로 앞 입력이 아니라 실행의 역할이 온 파일이다. 두 입력이 한 파일을 함께 가지면 그 파일의 같은 진단은 한 번이다.
24. **정적 검사로 넘긴 것.** 1단계 시험과 하류의 시험이 박아 둔 답을 바꾸는 판단(`needs-hold`, `order-on-word`, `effective_period`)과 그 밖의 정적 검사(4.13절)는 S2-N9b가 냈다(13.5절). 바뀐 하류의 시험은 13.5절에 있다. `stimulus_unconfirmed` 깃발(3.6절)은 노드의 일부라서 S2-N9a가 세우고, 그 경고는 S2-N9b가 낸다.
25. **선택(판단 D-20의 선택 몫, 꾸러미 FX-GEN2).** `build_run_selected(입력들, 층들, 선택)`과 `build_selected`는 실행의 선택(`Selection`, `--test`·`--tag`)을 받는다. 선택이 고르는 규칙은 `selected_tests`의 것 하나다(제목이나 `id`, 태그). 선택이 뺀 테스트는 이 실행에 적용되지 않는다: 그 테스트의 줄이 부르는 역할은 실행이 묶은 것으로 세지 않아, 실행의 프로필이 선언하지 않은 역할을 그런 테스트만 쓰면 `uses` 줄의 `role-undeclared`가 서지 않는다(건너뛴 테스트와 같다). 그 테스트는 계획에 그대로 있고(차례와 번호가 같다, 사전 점검의 `selected`가 그 번호를 쓴다) 자기 진단을 위해 묶이며, `skip`은 없다: 고른 것이 아니라서 건너뜀으로도 보이지 않는다. 적용되는 테스트(고른 것 가운데 건너뛰지 않은 것)나 파일 `setup`·`teardown`이 그 역할을 쓰면, 그리고 어느 테스트도 쓰지 않는 역할은 지금처럼 오류다. 빈 선택은 모든 테스트를 고르고 `build_run_with`의 계획과 같다. 시험: `tests/scenarios/binding/fx_gen2`의 `a_role_only_tests_the_selection_leaves_out_use_is_no_error`.
26. **목록 프로필의 값의 글(FX-DOC1 요청 6b, 꾸러미 FX-GEN2).** 목록 프로필의 값에 대한 진단(`DiagnosticData::Profile`을 지니고 종류의 글을 쓰는 것: `limit-exceeded`, `range-exceeded`, `limit-negative`, `value-type`, `dimension-mismatch` 같은 것)의 글은 그 프로필을 종류의 글 앞에 든다: `DUT profile <이름>: <종류의 글>` / ``DUT 프로필 `<이름>`: <종류의 글>``. 데이터는 그대로다. `dut-value-missing`과 역할의 진단(판단 D-23)은 전부터 자기 글이 프로필을 든다. 시험: `fx_gen2`의 `a_finding_about_a_listed_profiles_value_names_the_profile`.
27. **목록 프로필의 이유의 두 언어(FX-GEN-W 요청 2, 꾸러미 FX-GEN2).** `assemble`(4.10.1)이 지은 입력에서 읽지 못한 목록 프로필의 `dut-profile-unreadable` 글은 각 언어의 문장에 그 언어의 이유를 든다(`ListedSource::Unreadable`의 두 언어 글). 시험: `fx_gen2`의 `the_reason_of_an_unreadable_listed_profile_is_said_in_each_language`.
    - **이유는 `NotLoaded`의 두 언어 글이다(꾸러미 FX-CLEAN, 판정 96의 FX-CLI5 요청 2).** `Listed::NotLoaded { name, reason }`의 `reason`은 `LocalizedText`다. 누가 입력을 지었든(`assemble`, 손으로 지은 `PlanInput`) 계획은 각 언어의 문장에 `reason`의 그 언어 글을 든다. 그 앞에는 `reason`이 영어 이유 하나(`String`)였고, 두 언어의 이유는 `assemble`이 따로 쥐어 `build_assembled`만 계획에 건넸다(`Assembly`의 이름별 목록, 결합기의 `listed_words`, `build_run_worded`). 그 따로 쥔 길을 지웠다: `build_assembled`는 `build_run_selected`를 부른다. 손으로 입력을 짓는 곳도 두 언어를 준다: 작업공간의 폼(`hbs_workspace`의 `form.rs`, 벤치 층이 준 이유를 그대로 옮긴다)과 지식 서버(`hbs_knowledge_mcp`의 `calculate.rs`, 스냅샷 밖의 프로필: `the snapshot holds only the selected profile` / `스냅샷에는 고른 프로필만 있다`). 시험: `tests/scenarios/binding/fx_clean`의 `a_hand_input_says_the_reason_of_an_unreadable_listed_profile_in_each_language`(손으로 지은 입력의 두 문장, 같은 입력을 `assemble`이 지은 계획의 문장과 같음).

#### 4.10.1 입력 조립 `assemble` (꾸러미 FX-GEN2, FX-GEN-W 요청 1)

명령줄 적재기(`hbs_cli.md` 20.4의 A6·A8·A10)와 작업공간의 벤치 층이 같은 입력 조립 규칙을 따로 적던 것을 함수 하나로 둔다. 순수하다: 파일을 읽는 것은 호출자이고, 읽은 것(`SourceFile`)을 인자로 받는다.

```rust
pub struct ProfileProcedures<'s, 'a> { pub profile: &'a DutProfile, pub layers: &'s [Vec<SourceFile<'a>>] }   // Clone, Copy, Debug
pub enum ListedSource<'s, 'a> { Profile(ProfileProcedures<'s, 'a>), Unreadable(&'s LocalizedText), Missing }   // Clone, Copy, Debug
pub enum FileOrigin { Closure(usize), Run { layer: usize, file: usize },
    Listed { entry: usize, layer: usize, file: usize }, Group(usize) }                 // Clone, Copy, Debug, Eq
pub struct Assembly<'a> { /* 비공개 */ }                                                // Clone, Debug
pub fn assemble<'s, 'a>(closure: &[SourceFile<'a>], run: Option<ProfileProcedures<'s, 'a>>,
    listed: impl Fn(&Name) -> ListedSource<'s, 'a>, registry: &'a Registry, offered: &[OfferedGroup<'a>],
    group_file: impl Fn(usize) -> SourceFile<'a>) -> Result<Assembly<'a>, ReachError>;
impl<'a> Assembly<'a> {
    pub fn files(&self) -> &[SourceFile<'a>];
    pub fn origins(&self) -> &[FileOrigin];
    pub fn listed(&self) -> &[Listed<'a>];
    pub fn reaching(&self) -> usize;
    pub fn with_input<T>(&self, use_input: impl FnOnce(&PlanInput<'_>, ProcedureLayers<'_>) -> T) -> T;
}
pub fn build_assembled(assemblies: &[Assembly<'_>], selection: &Selection) -> Plan;
impl Listed<'_> { pub fn name(&self) -> &Name; }
```

- `files`의 차례: 닫힘(`closure`, 테스트 파일이 0), 실행 프로필의 층마다(가까운 층부터) 그 절차 파일과 그 닫힘, `listed_profiles(테스트 파일)`의 이름마다(실행 프로필의 이름은 빼고, 그 차례로) `listed`가 준 프로필의 같은 꼴의 파일들, 그다음 팩 그룹의 도달(`reached_pack_groups`)이 고른 명령 파일(`group_file(제공 번호)`). 층의 파일의 `import`는 그 층이 놓인 자리부터 다시 센다. 팩 그룹의 도달은 닫힘과 실행 프로필의 절차 파일에서만 찾는다(목록 프로필의 절차 파일은 검사만 한다).
- 가장 가까운 층의 절차 파일이 `DutInput::procedures`, 먼 층의 것이 `ProcedureLayers::run`이다. 목록 프로필도 같다(`Listed::Profile`과 `ProcedureLayers::listed`). `Unreadable`은 파일 없는 `Listed::NotLoaded`이고 그 `reason`이 두 언어의 이유다(4.10의 27). `Missing`은 항목이 없다(계획이 `dut-profile-unknown`).
- `origins`는 `files`의 파일마다 어디서 왔는지를 말한다: 호출자가 경로와 바이트를 다시 놓지 않고 이름 짓게 하려는 것이다(진단의 파일, 기록의 입력).
- `run`이 없으면 프로필이 없다: 절차 파일도 목록 항목도 없다(OD-70 (a)).
- 명령줄이 이것을 부른다(`hbs_cli` 적재기). 작업공간도 부른다(꾸러미 FX-GEN-W2, `hbs_workspace.md` 27.40.2): 벤치 층과 레지스트리 층(`run` 없이), 완성, 구조 편집의 넣기 검사, 저장한 실행 입력이 같은 읽기로 지은 입력을 이 함수로 놓는다. 두 쪽에 따로 적은 조립은 없다.
- 시험: `tests/scenarios/binding/fx_gen2`의 `assemble_places_the_files_of_an_input_as_the_loader_does`(손으로 놓은 입력의 계획과 같다).

### 4.11 여러 테스트 파일의 실행 (`build_run`, OD-66 (a))

- 입력마다 시험 파일 하나와 그 닫힘이다. 입력의 차례가 인자의 차례이고 파일 범위의 차례다. 모든 입력은 같은 레지스트리와 같은 실행의 프로필을 받는다.
- 역할은 합집합이다. 한 역할 이름을 두 파일이 다른 타입이나 다른 안전 위치로 묶으면 둘째 파일의 `uses` 줄 역할 토큰에 `role-conflict`이고, 그 진단은 두 파일을 든다: 진단이 선 파일과, 데이터 `File { input }`의 앞 파일(그 역할을 처음 묶은 파일, 4.10절의 23). 메시지는 계약이 아니므로 앞 파일을 메시지에만 두지 않는다. 엔진은 `Engine::new`의 시그니처 그대로 한 계획을 받고, 한 번 열고 한 번 안전하게 한다.
- 선택(`--test`, `--tag`)은 계획의 일이 아니다: 계획은 두 파일의 모든 테스트를 가지고, 사전 점검이 고른다(6절). 고르지 않은 테스트가 기록에 어떻게 보이는지는 계약 29와 50(행 j1, i3)이 정한다.
- 골격: 역할과 테스트가 없고, `files`는 모든 입력의 파일(한 번씩), `profile`은 첫 입력의 것, 진단은 첫 시험 파일의 범위 `0..0`에 `not-in-this-stage` 하나다.

### 4.12 진단 종류

층은 모두 `binding`이다. 데이터(`hbs_schema::DiagnosticData`)는 아래가 전부이고 나머지 종류는 `None`이다. 표의 범위 칸이 데이터를 적은 곳도 이 규칙이다(꾸러미 S2-C 결정 39절의 2, `fix.md`의 C5).

- `Limit(LimitNote)`: 실행의 프로필의 한계를 넘은 `limit-exceeded`. `limit-negative`에는 데이터가 없다(15절의 6).
- `Profile { profile, limit }`: 목록의 프로필(`duts` 줄이 든 프로필)에 대어 찾은 진단, 그리고 실행의 프로필이든 목록의 프로필이든 `dut-value-missing`과 목록의 프로필의 절차 파일에 없는 `call dut.`의 `unresolved`. `limit`은 `limit-exceeded`이면 그 한계 주석(`Some(note)`)이고 그 밖의 종류(`range-exceeded`, `limit-negative`를 포함해)는 `None`이다.
- `SafeOrder { profile, role }`: `safe-order-unknown`(실행의 프로필의 `safe_order`가 든, 그 프로필의 역할이 아닌 이름)과 `safe-order-incomplete`(차례가 빠뜨린 역할). 이름마다, 역할마다 하나이므로 두 진단은 데이터로 갈린다.
- `File { input }`: `role-conflict`의 앞 파일(4.10절의 23).

1단계의 종류(계약 43):

| 종류 | 심각도 | 언제 | 범위 |
|---|---|---|---|
| `role-undeclared` | error | `uses`의 역할이 DUT 프로필에 없다 | `uses`의 역할 토큰 |
| `role-type-mismatch` | error | 프로필의 역할 타입이 `uses`의 타입과 다르다 | `uses`의 타입 토큰 |
| `role-duplicate` | error | 같은 역할의 둘째 `uses` | 둘째 줄의 역할 토큰 |
| `role-unknown` | error | 동작이나 조건의 역할을 이 파일의 `uses`가 선언하지 않았다 | 그 역할 토큰 |
| `unresolved` | unresolved | 레지스트리에 없는 타입, 타입에 없는 동작이나 읽기, 그룹, 코드 명령 | 그 이름 토큰 |
| `type-ambiguous` | unresolved | 맨 타입 이름의 major가 둘 이상 | `uses`의 타입 토큰 |
| `group-missing` | error | `needs`의 그룹이 타입에 없다. 계약 25: DUT 역할에 그룹이 없거나 그 그룹의 멤버를 그런 역할에 쓴다(OD-30 (a)) | 그 그룹 토큰, 멤버면 `ROLE.VERB` |
| `primary-undeclared` | error | 맨 앞 인자를 선언하지 않은 동작에 이름 없는 값 | 그 값 |
| `arg-unknown` | error | 선언에 없는 인자 이름 | 인자 이름 |
| `arg-missing` | error | 필수 인자가 없다(빠진 인자마다) | `ROLE.VERB` |
| `arg-duplicate` | error | 같은 인자를 두 번 | 둘째 인자 이름 |
| `unit-missing` | error | 양 자리에 단위 없는 수 | 값 |
| `unit-unknown` | error | 단위 표에 없는 단위 낱말 | 단위 낱말 |
| `dimension-mismatch` | error | 다른 차원의 양 | 값 |
| `value-type` | error | 선언한 값 타입에 맞지 않는 값 | 값 |
| `limit-exceeded` | error | 한계에 묶인 값이 묶음의 최대를 넘는다 | 값 |
| `limit-negative` | error | 한계에 묶인 값이 0보다 작다. 그 묶음의 `min`이 0보다 작게 쓰였으면 받는다(판단 D-25) | 값 |
| `limit-unbound` | error | 인자나 `requires_fresh` 필드의 한계 종류에 역할의 묶음이 없다 | `ROLE.VERB` |
| `field-unknown` | error | 읽기에 없는 필드, 필드가 여럿인 읽기를 필드 없이 | 필드 이름, 또는 읽기 이름 |
| `operand-not-allowed` | error | `.hbt` 조건의 왼쪽이 맨 이름. 계약 25: 시뮬레이션 모델의 `when` 조건이 사건을 읽는다(부록 B D-3.6, 꾸러미 S2-C 결정 23절 8. 그 검사의 사례는 행 h2다. 세계는 `UnknownName`을 그대로 둔다) | 그 이름 |
| `eq-needs-tolerance` | error | 양에 허용 오차 없는 `==`, `!=` | 연산자 |
| `window-from-send` | warning | 지연 없이 동작 줄에 붙은 창의 `always`. 계약 25: `never`도 | 키워드 |
| `duration-not-whole-ns` | error | ns의 정수배가 아닌 시간 | 값 |
| `call-output-unavailable` | error | 조건이나 `let`의 원천 `call NAME`에서 읽을 출력 하나가 정해지지 않는다: 레지스트리가 그 이름의 명령을 찾지 못하거나 둘 이상 찾았거나, 찾은 명령이 코드 명령이 아니거나 출력을 정확히 하나 선언하지 않았다(계약 39, S47-X의 S5-N4, `src/observe.rs`). 이 자리의 `not-supported-yet`(코드 명령. S2-N9a 앞에는 1단계의 결합이 계획하지 않던 꼴, 4.2절)은 뒤에 없어짐(S47-X, S5-N4) | 그 줄의 노드 범위 |

계약 25가 더한 종류(정확한 규칙은 정적 검사의 절이 적는다. 4.13절):

| 종류 | 심각도 | 언제 | 범위 |
|---|---|---|---|
| `needs-window` | error | 창 밖에서 사건을 `expect`하거나 `let`으로 읽는다 | 원천 토큰 |
| `occurs-needs-event` | error | 레벨에 원천만 쓴 조건 | 원천 토큰 |
| `wait-until-event` | error | 사건에 `wait until` | 원천 토큰 |
| `source-not-sampled` | error | 시간에 걸쳐 읽는 줄(창 안의 판정 줄과 `let`, `wait until`, `watch`)의 원천이 `$name`이나 `call`이다(4.4.1절, FX-ENG2) | 원천 토큰 |
| `pattern-invalid` | error | 추출기가 읽는 파생 읽기의 `pattern`이 `{}`를 정확히 한 번 품은 글이 아니거나 계획 때 알 수 없는 값이다(4.4.2절, FX-ENG3) | 그 인자의 값 |
| `hold-on-event` | error | 사건에 `for D` | 그 시간 값 |
| `always-on-event` | error | 창 안의 `always`나 `watch always`가 사건을 읽는다(S2-N9c, 4.4절) | 원천 토큰 |
| `needs-hold` | warning | 창 안에서 레벨을 범위나 순서로 `for` 없이 견준다(설계 6.9절) | 그 줄의 노드 범위 |
| `order-on-word` | error | 양, 정수, 주소가 아닌 값(낱말, 글, 참거짓, 바이트, 경로, 역할, 단위)에 순서 비교나 범위. FX-ENG2(판단 D-5)가 바이트와 그 밖을 더했다: 엔진은 양, 정수, 주소의 차례만 판정한다(`hbs_engine.md` 5.3절) | 연산자, 범위면 `in` |
| `let-duplicate` | error | 한 범위의 같은 이름 둘째 `let` | 이름 |
| `ref-unknown` | error | 없는 `$name` | `$` 토큰 |
| `ref-type` | error | 자리에 맞지 않는 타입의 `$name` | `$` 토큰 |
| `range-exceeded` | error | 선언된 범위 밖의 값(글자, `$dut`, `for each`의 값) | 값 |
| `path-needs-raw` | error | 경로 자리의 `"…"` 글(설계 6.9절. 계약 24의 `debugger@1`이 `load`의 `image`를 이미지 타입으로 선언하므로 결합의 종류다) | 값 |
| `dut-value-missing` | error | 실행이나 목록의 프로필에 없는 `$dut.<path>`. 데이터 `Profile { profile }` | `$dut` 토큰 |
| `dut-profile-unknown` | warning | 호출자가 프로필을 주지 않은 `duts`의 이름: 그 이름의 프로필이 없다(판단 D-21, 메시지에 프로필 이름과 없음) | 그 이름 |
| `dut-profile-unreadable` | warning | 적재기가 읽지 못한 목록의 프로필(`Listed::NotLoaded`, 판단 D-21, 메시지에 프로필 이름과 적재기의 이유) | 그 이름 |
| `feature-missing` | error | `needs`의 기능을 그 테스트의 어느 프로필도 선언하지 않았다(OD-29 (b)) | 그 기능 |
| `import-missing` | error | 들여올 파일이 없거나 글이 아니다 | 경로 토큰 |
| `import-case` | error | 경로의 대소문자가 디스크의 이름과 다르다 | 경로 토큰 |
| `import-path` | error | 경로가 `/`로 나눈 상대 경로가 아니다 | 경로 토큰 |
| `import-unreadable` | error | 파일을 읽지 못했다 | 경로 토큰 |
| `import-cycle` | error | 서로 들여오는 파일 | 순환의 `import` 줄마다 경로 토큰 |
| `group-duplicate` | error | 보이는 같은 이름의 그룹 둘 | `import` 줄의 경로 토큰 |
| `group-recursion` | error | 자기를 부르는 그룹 | `call`의 이름 |
| `expansion-limit` | error | `MAX_CALL_DEPTH`보다 깊은 호출이나 `MAX_PLAN_NODES`보다 큰 계획 | `call` 줄의 노드 범위 |
| `call-has-errors` | error | 펼친 줄에 오류나 풀리지 않음 | `call` 줄의 노드 범위 |
| `step-in-step` | error | `step`이 든 그룹을 `step` 안에서 부른다 | `call` 줄의 노드 범위 |
| `repeat-limit` | error | `MAX_REPEAT`, `MAX_LOOP_DEPTH`, `MAX_EACH_VALUES`를 넘는다 | 횟수나 그 줄의 노드 범위 |
| `role-conflict` | error | 한 실행의 두 파일이 한 역할을 다르게 묶는다 | 둘째 파일의 `uses` 역할 토큰, 데이터 `File { input: <앞 파일> }` |
| `energize-unset` | warning | 설정 없이 전원을 넣는다(OD-43) | `ROLE.VERB` |
| `window-too-short` | warning | 선언된 지연이나 실효 폴 주기보다 짧은 창(OD-31, OD-32) | `within` 줄의 노드 범위 |
| `left-held` | warning | 범위 끝에 남은 상태 쌍의 잡음이나 핸들. 엔진이 놓고 "엔진이 해제"로 기록한다 | 잡은 줄의 `ROLE.VERB`, `start`면 핸들 이름 |
| `stop-without-start` | error | 잡은 `start`가 없는 핸들의 `stop`·`attach` | 핸들 이름 |
| `start-duplicate` | error | 이미 잡힌 핸들의 `start` | 핸들 이름 |
| `unguarded-not-allowed` | error | 프로필의 `allow_unguarded`에 없는 `unguarded` 동작 | `ROLE.VERB` |
| `vendor-action` | hint | 선언된 벤더 동작(19절) | `VENDOR.VERB` |
| `stimulus-unconfirmed` | warning | 확인되지 않는 자극 뒤의 `never`(3.6절) | 키워드 `never` |
| `safe-word-unknown` | error | 역할의 `safe` 낱말이 타입의 위치가 아니다 | `uses`의 역할 토큰 |
| `safe-word-missing` | error | 위치가 있고 기본값이 없는 타입의 역할이 `safe`를 쓰지 않았다 | `uses`의 역할 토큰 |
| `safe-order-unknown` | error | `safe_order`가 프로필에 없는 역할을 든다 | 시험 파일의 `0..0`, 데이터 `SafeOrder { profile, role: <그 이름> }` |
| `safe-order-incomplete` | warning | `safe_order`가 실행의 역할을 빠뜨렸다(OD-65 (a): 전원을 넣는 동작이 있는 타입의 역할만) | 시험 파일의 `0..0`, 데이터 `SafeOrder { profile, role: <빠진 역할> }` |
| `source-mismatch` | error | 스크립트의 줄 id가 그 문서의 것이 아니다 | 그 파일의 `0..0` |
| `temperature-scales` | error | 눈금이 다른 두 온도가 만난다(값과 한계) | 값 |
| `ratio-of-temperature` | error | 온도에 건 비율 허용 오차 | 허용 오차 |
| `tolerance-below-zero` | error | 0보다 작은 허용 오차 | 허용 오차 |
| `test-name-ambiguous` | error | 테스트 제목이 파일의 다른 테스트의 `id`다, 또는 그 거꾸로(판단 D-16, 4.10절의 14) | 뒤의 제목이나 `id` 이름 |
| `window-reversed` | error | `within D .. T`의 D가 T보다 늦다(나열한 값의 어느 짝이든, FR-FNA-18). 판정 구간 `[d + D, d + T]`가 시작보다 먼저 끝난다 | `within` 줄의 노드 범위 |
| `record-lines-exceeded` | warning | GEN-R-19: 파일 `setup`·`teardown`과 테스트의 줄이 쓰는 기록 줄이 `warn_record_lines`의 상한(호출자가 주는 `hbs_record::MAX_RECORD_LINES`)보다 많다. 아래쪽 어림이다: 동작, 대기, 판정하는 줄, `let`, 자원 줄, `operator`, 창의 판정 줄마다 한 줄, 글을 계획이 가진 `ask`(따옴표 글, `$dut.` 값)는 `ask` 줄과 판정 줄의 두 줄(FX-ASK1 검토의 판정 C3, 글을 실행이 채우는 `ask`는 값이 없으면 판정 줄만 쓰므로 한 줄), 계획이 아는 `repeat`의 횟수와 `for each`의 값 수를 곱한다. 횟수를 실행이 채우는 반복은 한 회차도 세지 않는다. 건너뛴 테스트는 세지 않는다. 계획을 거절하지 않는다 | 테스트 제목 줄의 노드 범위 |
| `ask-while-watching` | error | 꾸러미 FX-ASK1: `watch`가 무장된 동안의 `ask`. `watch` 줄이 있는 테스트의 본문(step, 반복 안 포함)의 줄, 또는 그 본문에서 부른 그룹이 줄 차례로 처음 가진 사람의 줄이 `ask`인 `call` 줄이다(설계 6.6절: 감시는 setup 뒤부터 teardown 전까지 돈다). 그 줄에는 노드가 없고 그 그룹은 펼치지 않는다. 준비와 정리, `watch`가 없는 테스트, 파일 `setup`·`teardown`의 사람의 줄은 받는다. 그룹이 부르는 그룹은 펼칠 때 그 `call` 줄에서 본다 | 그 줄의 노드 범위 |
| `operator-while-watching` | error | 같은 규칙의 `operator` | 그 줄의 노드 범위 |
| `unconverted-line` | unresolved | 꾸러미 CSVD(ADR 0056): CSV 초안의 `unconverted` 줄. 테스트 파일의 모든 그런 줄이다: 실행이 건너뛰거나(`duts`, `needs`) 고르지 않은 테스트, 파일 `setup`·`teardown`의 줄도 든다(`build`가 파일의 나무 전체를 본다). 그 줄에는 노드가 없다. 글은 그 줄의 이유 낱말을 든다(`scenario_csv::unconverted_label`) | 그 줄의 노드 범위 |
| `suite-scope-test` | error | 꾸러미 SUITE-N1(ADR 0058): 실행 묶음의 범위 파일에 있는 `test` 줄. 이 종류만 층이 `structure`다(`PlanKind::layer`). 계획의 테스트가 되지 않는다 | 그 줄의 머리 키워드 `test` |
| `suite-entry-empty` | warning | 꾸러미 SUITE-N1(ADR 0058): 실행 묶음의 항목이 그 파일의 어느 테스트도 고르지 않는다. 그 파일의 준비와 정리는 돌지 않는다. 묶음 파일의 진단이라 `SuiteScope::diagnostics`에 든다 | 묶음 파일의 그 항목의 `file` 값 |
| `slot-length` | error | 꾸러미 SLOT-N1(ADR 0067): `slot`의 알려진 길이가 0이다(「SLOT-C」) | 길이 값의 범위(수와 단위) |
| `slot-overrun` | error | 꾸러미 SLOT-N1: step 맨 위(반복과 `call` 밖) `wait D` 줄들의 알려진 D 합이 알려진 W 이상이다. 실행이 채우는 값이 하나라도 있으면 보지 않는다 | `slot` 줄의 길이 값의 범위 |
| `then-other-source` | error | 꾸러미 SLOT-N1: `then` 줄의 열쇠가 머리 줄의 열쇠와 다르다(`step_slot::observed_key`) | `then` 줄의 원천(`역할.읽기`와 인자들) |
| `then-needs-event` | error | 꾸러미 SLOT-N1: 순서 기대의 읽기가 레벨이다(머리 줄이나 그 `then` 줄의 읽기) | `then` 줄의 원천 |
| `at-end-needs-level` | error | 꾸러미 SLOT-N1: 끝 읽기의 읽기가 사건이다 | `expect` 줄의 원천 |
| `ask-in-slot` | error | 꾸러미 SLOT-N1: `slot`이 있는 step의 `ask` 줄(반복 안 포함), 또는 그 step에서 부른 그룹이 줄 차례로 처음 가진 사람의 줄이 `ask`인 `call` 줄(`ask-while-watching`과 같은 규칙, 그것이 먼저다) | 그 줄의 노드 범위 |
| `operator-in-slot` | error | 꾸러미 SLOT-N1: `ask-in-slot`과 같고 사람의 줄이 `operator`다 | 그 줄의 노드 범위 |

**두 크레이트의 같은 철자.** 장소 규칙 가운데 글만 보면 되는 것은 `hbs_script`의 것이다(OD-18 (a), 층 `structure`): `always-needs-window`, `never-needs-window`, `hold-needs-window`, `hold-not-allowed`, `empty-window`, `step-in-step`(글로 겹친 `step`), `window-not-attached`. 이 크레이트의 같은 철자는 층으로 가린다.

- `always-needs-window`와 `empty-window`는 이 크레이트의 종류가 아니다. 1단계의 결합이 둘을 `binding`으로 냈고(계획 W-2 (a)) S2-N9a가 없앴다(꾸러미 S2-C 결정 9절 행 b의 9, 16절): 창 밖의 `always`는 스크립트의 진단 하나가 대신하고 노드가 없으며, 줄이 깨졌거나 묶이지 않은 판정 줄만 있는 창은 그 줄들의 진단이 대신하고 관측자 없이 남는다(`tests/cases/`의 `always_needs_window`, `empty_window`). 그래서 두 철자는 `structure` 층에만 선다.
- `step-in-step`(`binding`)은 그룹을 펼쳐야 아는 경우, 곧 `step`이 든 그룹을 `step` 안에서 부른 `call` 줄이다. 글로 겹친 `step`은 스크립트의 것이다.
- 사람의 줄(꾸러미 FX-ASK1): `within` 창 안의 `ask`, `operator`는 글만 보면 되므로 스크립트의 `ask-in-window`, `operator-in-window`다(`hbs_script.md` 19.1절). `watch`가 무장된 동안은 그룹을 펼쳐야 알므로 이 크레이트의 `ask-while-watching`, `operator-while-watching`이다.
- 사람의 줄의 글은 글 인자와 같은 규칙으로 묶는다: `ValueType::Text`로 `"..."`, `'...'`, 글을 주는 `$dut.` 값(`PlanValue::Dut`), 실행이 채우는 `$이름`(`PlanValue::Slot`)을 받고, 그 밖은 `value-type`이나 `ref-type`이다. 계획의 글 꼴은 `ask <값>`, `operator <값>`이다(5절의 값 꼴). 계획 투영은 `ProjectedKind::Ask { length }`, `ProjectedKind::Operator { length }`이고 길이는 늘 `Length::Unknown(LengthUnknown::Person)`이다(꾸러미 FX-ASK2): 사람이 답하는 시간은 계획이 알지 못한다. 0이나 장비 동작, 조건 대기의 모름으로 쓰지 않는다. 화면의 낱말은 `모름(사람의 답)` / `Unknown (person's answer)`(`hbs_plan::words::length`, 꾸러미 FU3-KIT 앞에는 `hbs_workspace::plan_length_text_in`)이고 지식 계산의 철자는 `{"unknown":"person"}`이다(`hbs_wire.md` 지식 절).
- `safe-word-unknown`은 `hbs_catalog`도 쓴다(`hbs_catalog.md` 16.11절, 타입 파일의 `safe.default`가 위치가 아님, 범위는 타입 파일의 바이트). 이 크레이트의 것은 시험 파일의 `uses` 줄에 서고 DUT 프로필의 역할이 쓴 낱말을 말한다. 둘은 진단이 든 문서와 그것을 낸 크레이트로 가린다(꾸러미 S2-C 결정 24절 7).

### 4.13 정적 검사

설계 5장의 검사 목록(부록 A 1.3절의 행)과 계획이 넘긴 안전 검사(꾸러미 S2-C 계획의 계약 25)마다 언제 서는지, 범위, 데이터, 노드가 남는지, 그리고 그 사례 파일이다. 종류의 이름과 심각도는 4.12절의 표다. 이 절은 계약 25의 행 h2가 썼고, 행 h1의 계획 fixture가 보인 판단(`left-held`, `stimulus-unconfirmed`, `window-from-send`, 꾸러미 S2-C 결정 29절의 3)을 그대로 담는다. 본문은 S2-N9b가 채웠다(13.5절).

- 검사는 결합의 일이다(층 `binding`). 그룹을 부른 줄은 펼친 노드에서 보고, 그 진단은 그룹 파일의 진단이다(4.10절의 2).
- "노드" 칸: "남음"은 줄이 다 묶였고 그 판단이 진단일 뿐이라는 뜻이다(4.7절. 돌지 않는 계획에도 그 줄이 무엇을 하려 했는지 보인다). "없음"은 그 줄이 노드가 되지 않는다는 뜻이다.
- "프로필" 칸의 검사는 프로필 없는 결합(OD-70 (a))에서 돌지 않는다. 그 계획의 `profile()`이 없음이 그것을 말한다. 칸이 비었지만 프로필이 고르는 것을 읽는 두 검사의 답은 이렇다(`fix.md`의 F18, 15절의 68, 69):
  - `stimulus-unconfirmed`: 돈다. 프로필이 없으면 어느 그룹도 보장되지 않으므로 그룹에 기댄 확인은 확인이 아니다(3.6절).
  - `left-held`: `start` 핸들과, 안전 동작을 타입이 정하는 역할(고정된 안전 상태, 또는 기본 위치가 있는 위치 꼴)의 상태 쌍은 본다. 위치를 프로필이 골라야 하고 기본 위치가 없는 타입(`relay`)의 역할은 프로필이 없으면 안전 동작을 모르므로(4.10절의 18, 꾸러미 S2-C 결정 35절의 3) 그 쌍의 어느 동작이 잡고 어느 동작이 놓는지 모른다: 그 역할의 상태 쌍은 보지 않고 경고를 내지 않는다. 그 판단은 "프로필" 칸의 검사처럼 프로필이 있는 결합의 몫이고, 계획의 `profile()`이 없음과 그 역할의 `RoleSafe::NotKnown`(4.10절의 18)이 그것을 말한다. 예: 프로필 없는 편집기의 `uses relay ign` / `ign.close`에는 `left-held`가 없다.
- 차례가 있는 검사(`energize-unset`, `left-held`, `stop-without-start`, `start-duplicate`)는 범위의 줄을 줄의 차례로 한 번 지나며 본다. 실패 뒤의 갈래는 보지 않는다. 테스트의 차례는 파일 `setup`, 테스트의 `setup`, 본문, `teardown`이다. 테스트마다 파일 `setup`이 남긴 상태에서 시작하고, 파일 `teardown`도 그 상태(테스트가 한 일 없이)에서 본다: 파일 범위의 줄은 파일 `setup`과 `teardown`이고, 한 테스트가 한 일은 다른 테스트의 것도 파일의 것도 아니다(15절의 94).
- 부록 A 1.2절의 등급 규칙(`needs-window`, `occurs-needs-event`, `wait-until-event`, `hold-on-event`, `needs-hold`, `let-duplicate`)과 4.10절의 나머지 종류, S2-N9c의 `always-on-event`는 사례 파일이 없다: 계약 안에서 닫히므로 시험으로 쓴다(계획 W-6. S2-N9a의 `binding::classes`, `binding::values`, S2-N9b의 `binding::checks`, S2-N9c의 `binding::classes`). 말뭉치(4.13.3)와 짝(4.13.4)이 `needs-window`와 `needs-hold`를 보인다.

#### 4.13.1 검사마다의 규칙

| 설계 5장 | 종류 | 언제 | 범위 | 데이터 | 노드 | 프로필 |
|---|---|---|---|---|---|---|
| 풀리지 않은 명령 | `unresolved` | 레지스트리에 없는 타입(`uses`), 타입에 없는 동작·읽기·스트림, 시험 파일·들여온 파일·절차 파일·팩 어디에도 없는 그룹(`call`)(4.1, 4.3, 4.4절, 4.10절의 1) | 그 이름 토큰 | 없음 | 없음 | |
| 모르는 인자 | `arg-unknown` | 동작, `call`, `start`, 읽기의 인자 이름을 선언(타입의 매개변수, 그룹의 `param`)이 모른다 | 인자 이름 | 없음 | 없음 | |
| 중복된 인자 | `arg-duplicate` | 같은 이름의 둘째 인자 | 둘째 인자 이름 | 없음 | 없음 | |
| 빠진 인자 | `arg-missing` | 기본값이 없는 매개변수를 줄이 주지 않았다. 빠진 매개변수마다 하나, 선언의 차례. 선언된 기본값이 있으면 빠진 것이 아니다(3.4절) | 동작은 `ROLE.VERB`, `call`은 그룹 이름, `start`는 `ROLE.STREAM`, 읽기는 원천 토큰 | 없음 | 없음 | |
| 모르는 인자 | `primary-undeclared` | 맨 앞 매개변수를 선언하지 않은 곳의 이름 없는 값 | 그 값 | 없음 | 없음 | |
| 타입 | `value-type` | 선언한 값 타입에 맞지 않는 값(양 자리의 낱말, 열거에 없는 낱말, 정수 자리의 양 같은 것)(4.3절) | 값 | 없음 | 없음 | |
| 단위 | `unit-missing` | 양 자리의 단위 없는 수 | 값 | 없음 | 없음 | |
| 단위 | `unit-unknown` | 레지스트리의 단위 표에 없는 단위 낱말 | 단위 낱말 | 없음 | 없음 | |
| 차원 | `dimension-mismatch` | 선언과 다른 차원의 양. 값의 차원도 비율도 아닌 허용 오차 | 값 | 없음 | 없음 | |
| 타입 | `path-needs-raw` | 선언된 타입이 `path`나 `image`인 자리의 `"…"` 글. `'…'`(원문)와 `$dut.image.<이름>`은 받는다(설계 6.3절: `"…"` 안의 `\`는 탈출로 읽힌다) | 값 | 없음 | 없음 | |
| 타입 | `ref-unknown` | `$이름`이 둘러싼 그룹의 `param`, 둘러싼 `for each`의 변수, 같은 범위에서 앞선 `let`의 어느 것도 아니다 | `$` 토큰(`$이름`) | 없음 | 없음 | |
| 타입 | `ref-type` | `$이름`의 값 타입(`let`은 원천 필드의 타입, 반복 변수는 나열한 값의 타입, `param`은 선언 타입)이 자리의 타입에 맞지 않는다. 맞음의 규칙은 쓴 값의 것과 같다 | `$` 토큰 | 없음 | 없음 | |
| 타입 | `order-on-word` | 왼쪽의 타입이 양, 정수, 주소가 아닌(열거, 글, 참거짓, 바이트, 경로, 역할, 단위) 조건에 `<`, `<=`, `>`, `>=`나 `in a .. b` | 연산자, 범위면 `in` | 없음 | 없음 | |
| 범위 | `range-exceeded` | 매개변수의 선언된 범위(그룹의 `param … in lo .. hi`, 타입이 선언한 범위) 밖의 값. 쓴 값, `$dut` 값, 그 매개변수에 닿는 `for each`의 값마다 본다. 두 끝은 안이다. 슬롯의 값은 실행 때의 일이다 | 값(`for each`면 그 값) | 목록의 프로필에서 읽은 `$dut` 값이면 `Profile { profile }` | 남음 | |
| 한계 | `limit-exceeded`, `limit-negative` | 4.3절. 계약 25가 더한 것: `$dut` 값(`from`은 `arg:<인자>`), 한계에 묶인 인자에 닿는 `for each`의 값마다, 그룹에 넘긴 값(펼친 줄에서), 줄이 쓰지 않아 선언된 기본값으로 보내는 인자(범위는 `ROLE.VERB`, FR-FNA-20: 설계 7장, 같은 한계를 계획에서도 본다). 슬롯의 값에는 정적 한계 검사가 없다(부록 A 4.8절) | 값(`$dut` 토큰, 그 값) | `limit-exceeded`: `Limit(note)`, 목록의 프로필이면 `Profile { profile, limit: Some(note) }`. `limit-negative`: 없음(15절의 6), 목록의 프로필이면 `Profile { profile, limit: None }`(4.12절) | 남음 | 예 |
| 한계 | `limit-unbound` | 4.3절: 한계에 묶인 인자마다(쓴 차례, 그다음 선언된 기본값으로 보내는 인자의 선언 차례, FR-FNA-20), 그다음 `requires_fresh` 필드마다 | `ROLE.VERB` | 없음 | 남음 | 예 |
| 설정 없이 전원 | `energize-unset` | 그 역할에 대한 효과가 `energize`이고 `requires_fresh`의 읽기에 한계에 묶인 필드가 있는 동작 줄 앞에, 같은 역할에 효과가 `setpoint`인 동작 줄이 차례로 없다(OD-43 (a)). 동작이 풀린 줄은 노드가 없어도 앞선 설정으로 센다(4.13.7절의 2) | `ROLE.VERB` | 없음 | 남음 | |
| 역할 | `role-undeclared`, `role-type-mismatch`, `role-duplicate`, `role-unknown` | 4.1절, 4.3절 | 4.12절 | 없음 | 없음: 앞의 셋은 그 `uses` 줄이 역할을 묶지 않고, `role-unknown`의 줄은 노드가 없다 | `role-undeclared`, `role-type-mismatch`는 예 |
| 그룹 | `group-missing` | (a) 타입에 없는 `needs` 그룹, (b) `uses` 줄이 들었는데 DUT 역할의 `needs`에 없는 그룹, (c) 그룹 G의 동작·읽기·스트림을 DUT 역할의 `needs`가 G를 들지 않는 역할에 쓴다(OD-30 (a)) | (a)(b) 그룹 토큰. (c) `ROLE.VERB`, 읽기면 원천 토큰, `start`면 `ROLE.STREAM` | 없음 | (a)(b) 역할이 묶이지 않는다. (c) 없음 | (b)(c)는 예 |
| 기능 표지 | `feature-missing` | `duts` 줄이 있는 테스트의 `needs` 기능을 그 목록의 어느 프로필도 선언하지 않았다(OD-29 (b)). 목록의 프로필이 하나라도 적재되지 않았으면(`NotLoaded`, 받지 못한 이름) 서지 않는다: 모르는 것은 없는 것이 아니다. 실행의 프로필 때문에 건너뛴 테스트에도 선다 | 그 기능 토큰 | 없음 | 테스트는 4.10절의 7대로 건너뛴다 | 예 |
| 허용 오차 | `eq-needs-tolerance` | 양(쓴 값, `$dut` 값, 양 타입의 슬롯)을 `==`, `!=`로 견주고 `+-`가 없다(4.4절). `+-`가 있으면 `Near`다 | 연산자 | 없음 | 없음 | |
| 거꾸로 쓴 창 | `window-reversed` | 창의 지연 D가 길이 T보다 늦다(쓴 값, `$dut` 값, 나열한 값의 짝마다). 같으면 받는다 | `within` 줄의 노드 범위 | 없음 | 남음 | |
| 테스트 이름 | `test-name-ambiguous` | 4.10절의 14 | 뒤의 제목이나 `id` 이름 | 없음 | 남음 | |
| 짧은 창 | `window-too-short`(경고) | 창의 길이(`within T`의 T, `within D .. T`의 T − D)가 창이 붙은 동작의 전형 지연(`Verb::typical`)보다, 또는 그 창의 폴링 레벨 관측자의 실효 폴 주기(3.5절)보다 짧다. 같으면 받는다. 창마다 하나. 선언이 없는 것(전형 지연이 제공 안 됨, 사건만 보는 창)은 견주지 않는다(OD-31, OD-32) | `within` 줄의 노드 범위 | 없음 | 남음 | |
| 자원 | `stop-without-start` | `stop h`: 그 자리에서 h를 잡은 `start`가 없다(시작하지 않았거나 이미 멈췄다). `attach h`: 그 앞에 h를 지은 `start`가 없다(멈춘 핸들은 붙인다) | 핸들 이름 | 없음 | 없음 | |
| 자원 | `start-duplicate` | `start … as h` 때 h가 이미 잡혀 있다 | 그 줄의 핸들 이름 | 없음 | 없음 | |
| 자원 | `left-held`(경고) | 아래 목록 | 잡은 줄의 `ROLE.VERB`, `start`면 핸들 이름 | 없음 | 남음 | 위치를 프로필이 고르고 기본 위치가 없는 타입의 상태 쌍만 예(4.13절의 머리) |
| 허용 없는 unguarded | `unguarded-not-allowed` | 그 역할에 대한 효과가 `unguarded`인 동작이 프로필의 `allow_unguarded`에 `<역할>.<동작>`으로 없다 | `ROLE.VERB` | 없음 | 남음 | 예 |
| 벤더 동작 | `vendor-action`(힌트) | 19절의 선언된 벤더 동작 줄 | `VENDOR.VERB` | 없음 | 남음 | |
| 확인되지 않는 자극 | `stimulus-unconfirmed`(경고) | 3.6절: 확인 읽기가 없거나, 그 출처가 기댈 수 있는 그룹(확인 읽기의 그룹, 타입의 멤버 없는 그룹)을 DUT 역할의 `needs`가 다 들지 않는다 | 키워드 `never` | 없음 | 남음 | 아니오: 프로필이 없으면 어느 그룹도 보장되지 않는다(3.6절) |
| 안전 위치 | `safe-word-unknown`, `safe-word-missing` | 4.10절의 8. `uses` 줄이 묶는 역할만 본다 | `uses`의 역할 토큰 | 없음 | 역할이 묶이지 않는다: 엔진이 안전하게 할 수 없는 역할이다 | 예 |
| 안전 차례 | `safe-order-unknown` | 실행의 프로필의 `safe_order`가 프로필에 없는 역할을 든다. 이름마다 하나, `safe_order`에 쓴 차례 | 시험 파일의 `0..0` | `SafeOrder { profile, role: <그 이름> }` | 계획은 돌지 않는다 | 예 |
| 안전 차례 | `safe-order-incomplete`(경고) | 실행의 프로필이 `safe_order`를 선언했고, 계획이 묶은 역할이 거기 없으며, 그 역할이 쓸 수 있는 동작(기본 동작과 DUT 역할의 `needs`가 든 그룹의 동작) 가운데 그 역할에 대한 효과(`DeviceType::effect_of`)가 `energize`인 것이 있다. 역할마다 하나, `uses`의 차례. 그 역할은 든 역할들 뒤에 1단계의 차례로 안전하게 한다(OD-65 (a)) | 시험 파일의 `0..0` | `SafeOrder { profile, role: <빠진 역할> }` | 남음 | 예 |

행 h1의 판단(꾸러미 S2-C 결정 29절의 3):

- `left-held`: 테스트 범위(그 `setup`, 본문, `teardown`)와 파일 범위(파일 `setup`과 `teardown`)를 나갈 때, 그 범위의 줄이 잡고 놓지 않은 것마다 하나. 잡는 것은 상태 쌍(`Verb::pair`)의 동작 가운데 역할의 안전 동작이 아닌 것과 `start`이고, 놓는 것은 그 쌍의 안전 동작과 `stop`이다(`hbs_catalog.md`의 `pair`). 줄의 차례로 보고, 실패 뒤의 갈래는 보지 않는다. 그룹은 자기가 `start`한 핸들을 놓아야 하지만 상태 쌍은 부르는 범위의 것이다(설계 6.7절: `power_up`은 전원을 넣는 그룹이다). `suite`의 첫 테스트가 닫은 `ign.close`(17행)가 이 경고를 받는다.
- `stimulus-unconfirmed`: 3.6절. `stream_faults` 38행(`uart.send_line`은 확인 읽기가 없다)과 `demo_fan` 16행(호출이 펼친 `fan.set_speed`는 확인 읽기가 없다)이 받는다. 수정 회차(꾸러미 S2-C 결정 39절의 1)부터 `suite` 23행도 받는다: `ign.close`의 확인 읽기 `state`의 출처는 멤버 없는 그룹 `readback`에 기댈 수 있는데 `ecu_a`의 `ign`은 그 그룹을 들지 않는다(행 h1의 읽기는 그 판정을 확인되는 자극으로 보았다).
- `window-from-send`는 동작 줄에 지연 없이 붙은 창의 `always`와 `never`에만 선다. `call` 아래의 창은 호출이 끝난 뒤부터, 블록 자리의 창은 그 줄에 온 때부터 세므로 받지 않는다. `within 0 s .. 500 ms`는 지연이 있는 창이다.

#### 4.13.2 사례 파일 (`fixtures/s2/checks/`)

검사마다 세 파일이다: `<줄기>_pass.hbt`, `<줄기>_fail.hbt`, `<줄기>_fail.diag`. 줄기는 종류의 이름에서 `-`를 `_`로 바꾼 것이다. 설계 5장의 항목 하나가 종류 여럿이면 종류마다 한 사례다: 실패 파일은 실패하는 자리 하나만 담는다(부록 A 4.4절).

- `.hbt`는 LF이고 BOM이 없다. 첫 줄은 ``# 정적 검사 `<종류>`의 통과 파일``이나 `실패 파일`이다. 두 파일 모두 스크립트 층의 진단이 없다.
- 입력: std 팩의 레지스트리(`hbs_catalog::fixtures::std_registry()`, 제품 자리만)와 사례의 프로필. 프로필은 `ecu_a`(`fixtures/s2/example/duts/ecu_a.dut.toml`)이고, 프로필이 잘못을 지닌 사례는 이 폴더의 두 프로필을 쓴다. `duts` 줄이 실행의 프로필 말고 든 이름은 목록의 프로필로 준다(`feature_missing`의 `ecu_b`). 명령줄로는 `hbs check <파일> --dut <프로필 파일>`이다. 저장소 안에서 이 폴더 위에는 `hbstudio.toml`이 없으므로 프로젝트 자리가 없다.
- 통과 파일은 진단이 하나도 없고 돌 수 있다. 실패 파일의 진단은 `.diag`의 줄과 정확히 같고(`hbs-diag 1`, `hbs_script.md` 12.1절의 꼴), 모두 그 사례의 종류이며 한 범위에 선다.

| 프로필 파일 | 이름 | 든 것 |
|---|---|---|
| `duts/check_roles.dut.toml` | `check_roles` | `[rail.vbat]`(`ecu_a`의 것), `main`(supply, `feeds = "vbat"`), `aux`(supply, 레일 없음), `ign`·`horn`(relay, `safe = "open"`), `k1`(relay, `safe = "ajar"`), `k2`(relay, 위치 없음), `link`(raw). `safe_order = ["main", "aux", "ign", "k1", "k2"]`, `allow_unguarded = ["link.send"]`. 전원을 넣는 동작이 있으면서 차례에서 빠진 역할은 `horn` 하나다 |
| `duts/check_order.dut.toml` | `check_order` | `[rail.vbat]`, `main`(supply, `feeds = "vbat"`), `safe_order = ["main", "fan"]` |

| 줄기 | 프로필(통과 / 실패) | 실패 파일의 실패하는 줄 | 진단 |
|---|---|---|---|
| `unresolved` | `ecu_a` | `main.boost voltage=12V limit=2A` | `boost` |
| `arg_unknown` | `ecu_a` | `main.set voltage=12V limit=2A slew=1V` | `slew` |
| `arg_duplicate` | `ecu_a` | `main.set voltage=12V limit=2A limit=1A` | 둘째 `limit` |
| `arg_missing` | `ecu_a` | `main.set voltage=12V` | `main.set` |
| `primary_undeclared` | `ecu_a` | `main.off 12V` | `12V` |
| `value_type` | `ecu_a` | `main.set voltage=high limit=2A` | `high` |
| `unit_missing` | `ecu_a` | `main.set voltage=12V limit=2` | `2` |
| `unit_unknown` | `ecu_a` | `main.set voltage=12Volt limit=2A` | `Volt` |
| `dimension_mismatch` | `ecu_a` | `main.set voltage=12V limit=2V` | `2V` |
| `path_needs_raw` | `ecu_a` | `probe.load image="build/app.elf"` | `"build/app.elf"` |
| `ref_unknown` | `ecu_a` | `main.set voltage=$volts limit=2A`(`let` 없이) | `$volts` |
| `ref_type` | `ecu_a` | `let state = main.output` 뒤의 `main.set voltage=$state limit=2A` | `$state` |
| `order_on_word` | `ecu_a` | `expect main.output > off` | `>` |
| `range_exceeded` | `ecu_a` | 파일의 그룹 `limit_set`(`param limit current in 0.1 A .. 1 A`)을 부르는 `call limit_set psu=main limit=2A` | `2A` |
| `limit_exceeded` | `ecu_a` | `main.set voltage=20V limit=2A` | `20V`, `Limit(rail.vbat.max, voltage, 16 V, 20 V, arg:voltage)` |
| `limit_negative` | `ecu_a` | `main.set voltage=-1V limit=2A` | `-1V` |
| `limit_unbound` | `check_roles` | `aux.set voltage=12V limit=2A` | `aux.set` 둘(`voltage`, `limit`) |
| `energize_unset` | `ecu_a` | 앞선 `main.set`이 없는 `main.on`(정리에서 `main.off`) | `main.on` |
| `role_undeclared` | `ecu_a` | `uses supply aux` | `aux` |
| `role_type_mismatch` | `ecu_a` | `uses relay main` | `relay` |
| `role_duplicate` | `ecu_a` | 둘째 `uses supply main` | 둘째 줄의 `main` |
| `role_unknown` | `ecu_a` | `pump.off` | `pump` |
| `group_missing` | `ecu_a` | `main.arm period=1s`(`watchdog`의 동작. `ecu_a`의 `main`은 `protection`만 든다) | `main.arm` |
| `feature_missing` | `ecu_a`, 목록 `ecu_b` | `duts ecu_a ecu_b` 아래의 `needs deep_sleep` | `deep_sleep` |
| `eq_needs_tolerance` | `ecu_a` | `expect main.voltage == 12 V` | `==` |
| `window_too_short` | `ecu_a` | `main.on` 아래의 `within 50 ms`와 `expect main.output == on`(실효 주기 100 ms) | `within 50 ms` |
| `stop_without_start` | `ecu_a` | `stop log` | `log` |
| `start_duplicate` | `ecu_a` | 둘째 `start uart.capture as log` | 그 줄의 `log` |
| `left_held` | `ecu_a` | 놓지 않은 `ign.close` | `ign.close` |
| `unguarded_not_allowed` | `check_roles` | `link.query data=hex"01"` | `link.query` |
| `stimulus_unconfirmed` | `ecu_a` | `uart.send_line text="ping"` 아래 `within 0 s .. 1 s`의 `never` | `never` |
| `safe_word_unknown` | `check_roles` | `uses relay k1` | `k1` |
| `safe_word_missing` | `check_roles` | `uses relay k2` | `k2` |
| `safe_order_unknown` | `ecu_a` / `check_order` | 프로필 | `0..0`, `SafeOrder { check_order, fan }` |
| `safe_order_incomplete` | `check_roles` | `uses relay horn` | `0..0`, `SafeOrder { check_roles, horn }` |

통과 파일은 같은 자리를 받는 꼴로 쓴다: 선언된 인자와 단위, `'…'` 경로, `let`으로 지은 `$volts`, `==`, 범위 안의 `limit=0.5A`, `main.set` 뒤의 `main.on`, `needs`가 든 그룹의 `main.set_ovp`, `needs sleep_mode`, `+-`, `within 500 ms`, `start`와 `stop`, `ign.open`으로 놓은 `ign.close`, 허용된 `link.send`, 확인 읽기가 그룹에 기대지 않는 `main.on`(`main.set` 뒤, 정리에서 `main.off`) 아래의 `never`(수정 회차 앞에는 `ign.close`였다: 3.6절의 규칙으로 그 자극은 `ecu_a`에서 확인되지 않는다), 위치가 있는 `ign`, 차례가 든 `ign`, 차례가 프로필의 역할만 드는 `ecu_a`. `ecu_a`로 짓는 파일의 `probe`와 `uart`는 `ecu_a`의 `safe_order`가 빼지만 경고를 받지 않는다: 그 역할이 쓸 수 있는 동작에는 전원을 넣는 것이 없다(4.13.7절의 3). 전원을 넣거나 잡는 사례는 같은 테스트에서 놓는다(`teardown`의 `main.off`, `ign.open`, `stop`): 통과 파일과 실패 파일에 다른 검사의 진단이 서지 않게 하려는 것이다.

#### 4.13.3 오류 말뭉치의 결합 줄과 `boot.messages`

`fixtures/s2/errors/boot.diag`와 `cycle.diag`는 말뭉치의 파일(계약 22, `hbs_script.md` 27.4절)이 내는 진단의 전부다: 스크립트 층의 줄(`ERRORS_BOOT_SCRIPT_DIAG`, `ERRORS_CYCLE_SCRIPT_DIAG`) 그대로와 결합 층의 줄. 둘 다 `ecu_a`와 std 팩으로 짓고, `cycle.hbt`는 `duts` 줄의 `ecu_b`를 목록의 프로필로 받는다(꾸러미 S2-C 결정 9절 행 b의 6).

| 파일 | 결합 층의 줄 |
|---|---|
| `boot.hbt` | 6행 `acme.chamber` `unresolved`(풀리지 않음), 6행 `box` `role-undeclared`, 10행 `2` `unit-missing`, 11행 `main.on` `left-held`(경고), 12행 `uart.line` `needs-window`, 13행 `Ms` `unit-unknown`, 15행 `ign.close` `left-held`(경고), 17행 `needs-hold`(경고, 노드 범위), 21행 `"scripts\reset.cmm"` `path-needs-raw` |
| `cycle.hbt` | 8행 `main.on` `left-held`(경고). 판단 D-27(FX-GEN2) 앞에는 10행 `$dut.var.alive_id` `dut-value-missing`(데이터 `Profile { ecu_b }`)도 있었다. 이제 `ecu_b`가 `[var]`을 키 단위로 합쳐 `ecu_a`의 `alive_id`를 물려받으므로(`hbs_bench.md` 17절) 그 줄은 없다 |

- 설계 6.9절에 없는 줄이 넷이다. `box`의 `role-undeclared`: `ecu_a`에 역할 `box`가 없다(4.1절의 규칙은 타입이 풀리지 않아도 역할을 따로 본다. 1단계의 결합도 그렇다). `left-held` 셋: 말뭉치의 `main.on`과 `ign.close`를 놓는 줄이 없다(위 규칙). 10행의 `main.set`은 단위가 없어 노드가 없지만 앞선 설정으로 센다(4.13.7절의 2): 11행에 `energize-unset`은 없다.
- 14행의 줄(탭)은 스크립트의 `tab-in-line`만 받는다. 결합할 것이 남으면 `main.set voltage=12V limit=2A`이고 진단이 없다.
- `boot.messages`는 설계 6.9절의 아홉 줄을 `hbs check`가 쓰는 꼴(`hbs_cli.md` 7.3절)로 담는다. 모두 `boot.hbt`의 줄이다(D-27 앞에는 `cycle.hbt`의 `dut-value-missing`을 더해 열 줄이었다). 첫 줄 `hbs-messages 2`(계약 변경 UXR-L3가 1에서 올렸다. 아래 「UXR-L3」), 그다음 줄마다 `<파일 이름>:<줄>:<칸> <심각도>[<종류>] <메시지>`(풀리지 않음은 `unresolved`만), 사이는 공백 하나, LF. 차례는 파일 안 위치의 차례다. 위치는 말뭉치 파일의 것이다(OD-25 (a)). 메시지는 6.9절의 글이고, 두 줄로 쓴 것은 공백 하나로 잇는다. `(빠른 수정)`도 글의 일부다.
- 위치와 글이 6.9절의 목록 그대로다. 6.9절의 목록이 처음에는 다른 위치를 적었고, 단계 끝 문서 손질(꾸러미 S2-D3)이 그것을 말뭉치에 맞췄다(OD-25 (a)).
- 아홉 줄 가운데 셋(`tab-in-line`, `window-not-attached`, `orphan-indent`)은 `hbs_script`의 진단이다. 그 메시지도 이 파일이 고정한다(`hbs_script.md` 20절). `window-not-attached`의 글은 윗줄의 머리(`ign.close`)를 넣는다(15절의 95).

#### 4.13.4 1단계 계획 fixture의 2단계 짝 (OD-20 (b))

계약 25의 검사가 1단계 시나리오 파일의 계획을 바꾸는 곳만 짝이 있다. 입력은 1단계 fixture와 같다: `registry_std()`와 `board_a`(`foreign_setpoint`는 `board_a_foreign`).

| 짝 | 1단계 fixture와 다른 것 |
|---|---|
| `plan_pass_s2()`, `plan_sim_lost_s2()` | 8행 창의 두 관측자(`main.current`, `main.voltage`)의 `effective_period`가 200 ms(폴링 레벨 관측자 둘 × 100 ms). 9행 `needs-hold`(노드 범위) |
| `plan_fail_current_s2()` | 같다(9행의 범위는 `0.4 A .. 0.5 A`) |
| `plan_fail_teardown_s2()` | 첫 테스트 8행 `always`의 `effective_period` 100 ms(관측자 하나. `always`라서 `needs-hold`가 없다). 둘째 테스트 18, 19행 200 ms와 18행 `needs-hold` |
| `plan_foreign_setpoint_s2()` | 4행 `main.on`에 `energize-unset`(앞선 `main.set`이 없다) |

- 짝마다 `runnable_<id>_s2()`가 있다. 경고만 더하므로 돌 수 있다.
- `limit_static`, `nothing`, `no_verdict`, `peer_faults`의 1단계 fixture는 2단계에도 참이다: 창도, 앞선 설정 없는 전원도, 놓지 않은 것도 없다. `peer_faults`의 첫 테스트는 `main.on`(6행)을 놓지 않지만 `registry_std()`의 `supply@1`은 `pair`를 선언하지 않으므로 그 입력에서는 `left-held`가 없다. 2단계 std 팩(`std_registry()`, `on`과 `off`가 쌍 `output`)으로 지으면 6행에 `left-held`가 선다: 2단계 적재기로 다시 낸 `a_peer_faults`(행 j3)의 stderr가 그 경고를 쓴다.
- S2-N9b의 결합으로 다섯 시나리오의 1단계 fixture(`plan_pass()` 등)는 `build`의 답이 아니다: 1단계 시나리오 시험(`tests/scenarios`)이 짝과 견준다. 옛 다섯과 그 `runnable_…`은 1단계 결합(계약 43)의 답으로 남고, 엔진의 1단계 시험이 그것을 입력으로 쓴다(꾸러미 S2-C 결정 42절의 4). 물러나게 하는 것은 어느 시험도 그것을 읽지 않게 된 뒤 단계 끝의 정리였다(12.2절, 15절의 84). 2단계 끝에도 엔진의 1단계 시험이 읽으므로, 옛 다섯과 그 `runnable_…`은 얼린 1단계 기준으로 남는다(꾸러미 S2-C 결정 52절, `fixtures/README.md`의 덧붙임 5).
- 1단계 시나리오를 도는 `hbs run`의 stderr에도 짝의 경고가 선다(`hbs_cli.md` 10절. S2-N9b가 그 기대를 고쳤다, 13.5절).

#### 4.13.5 사례가 없는 검사

- `vendor-action`: 19절의 선택 팩 벤더 선언을 결합한 줄에 힌트 하나를 낸다. 선언 없는 줄은 unresolved이며 기본 동작을 대신 고르지 않는다.
- 꾸러미 FX-ENG2(FR 판정 96의 D-4, D-5)가 더하고 넓힌 검사도 사례 파일 없이 시험으로 쓴다: `source-not-sampled`의 자리 여섯(`watch`, `wait until`의 `$name`과 `call`, 창 안의 `never`·`expect`·`let`)과 창 밖에서 받는 둘, 바이트의 순서와 범위의 `order-on-word`, 바이트의 `contains`와 주소의 순서·범위를 받는 것(`tests/scenarios/binding/fx_eng2`). 판단 D-4 앞에 코드 명령 아래의 `never call …`을 읽던 FX-PLAN의 `stimulus-unconfirmed` 시험은 레벨 `fan.speed`를 읽는다(그 시험의 깃발은 자극에서 온다).
- 꾸러미 FX-PLAN(FR 판정 96)이 더하고 넓힌 검사는 사례 파일 없이 시험으로 쓴다: `test-name-ambiguous`와 사전 점검의 `TestNameAmbiguous`(`tests/preflight`), `window-reversed`, 목록의 프로필의 `$dut` 값의 한계·범위·타입, 절차 줄과 목록의 프로필(판단 D-7), 건너뛴 테스트의 `watch`와 그룹, 기본값의 한계, 코드 명령 아래의 `stimulus-unconfirmed`(`tests/scenarios/binding/fx_plan`), 시뮬레이션의 `GroupNotOffered`, 해제 동작의 쌍둥이 항목과 `ModelRoleUnknown`(`tests/preflight`).
- 모델 조건의 사건(꾸러미 S2-C 결정 23절의 8): 결정 31절의 1이 사전 점검의 거절로 정했다. `build`의 입력에는 모델이 없다. 사례는 `tests/preflight`의 `a_model_condition_that_reads_an_event_cannot_simulate`이고, 답은 `CannotSimulate`(`subject`는 `역할.읽기`, 6.2절)다. 결정이 말한 "모델 파일의 범위"는 싣지 못한다: `SimModel`의 조건은 범위가 그 조건 글 안의 것이고 파일의 자리를 지니지 않으며, `Refusal::source`는 계획 파일의 자리다. 2단계에는 이 꼴(`source: None`, `CannotSimulate`, `subject`는 `역할.읽기`)로 둔다(꾸러미 S2-C 결정 42절의 3). 이것은 한계다(10절): 모델 규칙의 파일 범위는 나중 계약의 후보다(15절의 82).

#### 4.13.6 fixture와 시험

| 이름(`hbs_plan::fixtures`) | 돌려주는 것 |
|---|---|
| `check_cases() -> Vec<CheckCase>` | 4.13.2절의 표의 차례로 사례마다 종류, 줄기, 세 파일(박아 넣은 글), 두 프로필(`CheckProfile`), 목록의 프로필, 실패 파일의 진단을 손으로 적은 표(`Expected`: 줄과 그 줄의 글, 또는 `0..0`, 심각도, 층, 종류, 데이터) |
| `error_corpus() -> Vec<CorpusFile>` | `boot.hbt`, `cycle.hbt`마다 글, `.diag`, 프로필, 목록의 프로필, 모든 진단의 표 |
| `TEXT_ERRORS_BOOT_DIAG`, `TEXT_ERRORS_CYCLE_DIAG`, `TEXT_ERRORS_BOOT_MESSAGES`, `TEXT_DUT_CHECK_ROLES`, `TEXT_DUT_CHECK_ORDER` | 그 파일 |
| `dut_check_roles()`, `dut_check_order()` | 두 프로필 파일의 값. `safe`의 범위는 따옴표를 포함한 그 낱말의 바이트다 |
| `plan_<id>_s2()`, `runnable_<id>_s2()` | 4.13.4절의 짝. 1단계 fixture에 줄 번호로 적은 주기와 진단을 더해 짓는다 |

시험(`tests/checks/`): 사례가 검사마다 하나이고 표의 차례다. 파일의 바이트(LF, BOM 없음, 첫 줄). 어느 파일도 스크립트 층의 진단이 없다. `.diag`가 손의 표를 바이트로 센 것이다. 실패 파일의 진단은 그 종류와 4.12절의 심각도로 한 범위에 선다. 지금의 결합(계약 43)이 이미 그 답을 내는 파일 서른여섯 개는 `build`가 표와 같다(나머지는 계약 25의 꼴이나 검사다). 말뭉치의 스크립트 줄이 계약 22의 것이고 해석기가 그것만 낸다. `boot.messages`가 6.9절의 글이고 그 위치와 종류가 말뭉치의 진단이다. 두 프로필이 그 파일의 키와 범위이고 역할마다 그 사례의 잘못을 지닌다. 짝이 1단계 fixture에 주기와 진단만 더한 것이고, 그 주기와 `needs-hold`, `energize-unset`의 자리를 시험이 규칙에서 다시 센다.

S2-N9b가 닫았다(13.5절): 사례마다 `build`(실패 파일은 `.diag`, 통과 파일은 진단 없음과 돌 수 있음), 말뭉치의 `.diag`와 진단의 글(`boot.messages`), 1단계 시나리오 시험을 짝으로 옮겼다. `hbs check`가 쓰는 `boot.messages`의 줄(그때 열 줄, D-27 뒤로 아홉 줄, 4.13.3절)은 S2-N16a다.

꾸러미 S2-AN(2단계 ACC 확인의 G2)이 `tests/profile_column/`을 더했다.

- `a_check_of_the_profile_column_stands_with_the_profile_only`: 4.13.2절의 실패 파일마다 프로필로 지으면 `.diag`이고, 프로필 없이 지으면(OD-70 (a)) 그 종류의 진단이 하나도 없거나 `.diag`의 것 그대로다. 진단이 없어지는 검사의 목록이 4.13.1절 "프로필" 칸의 손 상수(표의 차례로 열셋)와 같다. 잡는 변이: 칸의 검사가 프로필 없이 도는 것, 칸 밖의 검사(`stimulus-unconfirmed` 같은)가 프로필 없이 서지 않는 것.
- `the_rows_marked_for_a_part_stand_without_a_profile_for_the_other_part`: 칸이 일부만 `예`인 두 행의 나머지가 프로필 없이 선다. 타입에 없는 `needs` 그룹(`group-missing` (a)), 타입이 안전 동작을 정하는 쌍(`supply@1`의 `on`)과 `start` 핸들의 `left-held`.
- `an_undeclared_vendor_action_line_is_unresolved_and_the_plan_does_not_run`: 선언 없는 레지스트리의 기존 거부를 보존한다. `descriptor_contract::binding`은 선언된 벤더의 결합·힌트·폼·완성과 시뮬레이션 거부, 정확한 벤치 제공자, 인자 오류를 확인한다.

#### 4.13.7 정한 것

행 h2가 계획과 설계의 글자보다 더 정한 열하나는 15절의 표 74~84번(행 h2의 1~11의 차례)으로 옮겼다(꾸러미 S2-C 결정 31절의 4). S2-N9b가 구현하며 정한 것은 15절의 85번부터다.

## 5. 계획 글 `hbs-plan 1`

`render(plan)`이 쓴다. 읽어 들이는 것은 없다(OD-38). 줄은 LF로 끝나고, 들여쓰기는 깊이마다 공백 둘이다. 같은 계획은 같은 바이트다.

```text
plan        = "hbs-plan 1" NL { file } profile { role } { slot } [ suite ] { scope } { diagnostic } { suite_diagnostic }
file        = "file " 번호 " " 다이제스트 NL
profile     = "profile " (프로필 이름 | "none") NL
role        = "role " 역할 " " 타입id [" position " 낱말] (" safe " 동작 " " 효과 " confirm " 관측
                                                       | " sends nothing" | " safe none" | " safe unknown") NL
slot        = "slot " 번호 " " ("let" | "loop" | "handle") " " 이름 [" " 값타입] 자리 NL
suite       = "suite " 이름 " stop_on " (낱말 {" " 낱말} | "none") " scope " (파일번호 | "none") NL
              [ ↳"setup" [자리] NL ↳↳노드.. ] { ↳"entry " (파일번호 | "?") { " test " 따옴표글 } { " tag " 이름 } NL }
              [ ↳"teardown" [자리] NL ↳↳노드.. ]
scope       = "scope " 파일번호 NL [ ↳"setup" NL ↳↳노드.. ] ( { ↳테스트 } | ↳"tests ? " 시작 ".." 끝 NL ) [ ↳"teardown" NL ↳↳노드.. ]
test        = "test " 따옴표글 자리 NL ↳["id " 이름] ↳["tags " 이름..] ↳["duts " 이름..] ↳["needs " 이름..]
              ↳"on fail " ("stop" | "continue") ↳["skip " 이유] { ↳"watch " 판정 }
              [↳"setup" ↳↳노드..] [↳"body" ↳↳노드..] [↳"teardown" ↳↳노드..]
node        = "invoke " 역할 "." [벤더 "."] 동작 { " " 인자 } 자리 { ↳"below_min " 한계주석 } { ↳창 }
            | "wait " 값 자리 | "check " 관측 자리
            | "step" [" " 따옴표글] 자리 { ↳노드 }
            | "call " 이름 " from " ("file " 번호 | "pack " 명령id | "procedure " 번호)
                { " " 매개변수 "=role(" 역할 ")" } { " " 인자 } 자리 { ↳노드 } { ↳창 }
            | "wait until " 관측 " timeout " 값 자리 | "let " 슬롯 " = " 원천 자리
            | 창 | "start " 역할 "." 스트림 { " " 인자 } " as " 슬롯 자리 { ↳창 }
            | "stop " 슬롯 자리 | "attach " 슬롯 자리 | "repeat " 값 자리 { ↳노드 }
            | "for each " 슬롯 " in " 값 {", " 값} 자리 { ↳노드 }
window      = "within " ("action" | "call" | "block") " " [값 " .. "] 값 [" full"] 자리 { ↳(판정 | "let " 슬롯 " = " 원천 자리) }
판정        = ("expect" | "always" | "never") " " 관측 [" for " 값] [" stimulus_unconfirmed"] 자리
관측        = 원천 " " 시험
원천        = 역할 "." 읽기 ":" 필드 { " " 인자 } " " ("level" | "event") [" poll " 주기] [" effective " 주기] | 슬롯
시험        = 연산자 " " 값 | "in " 값 " .. " 값 | 연산자 " " 값 " +- " 값 | "contains " 값 | "matches " 값 | "occurs"
인자        = 이름 "=" 값
값          = 값글 | "$dut." 경로 "(" 값글 ")" | 슬롯 | "default(" 값글 ")"
슬롯        = "$" 이름 "#" 번호
자리        = " at " 파일번호 ":" 줄 " " 조각 {"/" 조각}
diagnostic  = "diagnostic " 파일번호 " " 시작 ".." 끝 " " 심각도 " " 층 " " 종류
              [" limit " 한계주석 | " profile " 이름 [" limit " 한계주석] | " profile " 이름 " safe_order " 이름
               | " file " 파일번호 | " ?"] NL
한계주석    = 한계 " " 한계종류 " bound " 양 " got " 양 " from " 출처
suite_diagnostic = "diagnostic suite " 시작 ".." 끝 " " 심각도 " " 층 " " 종류 NL
```

(`↳`는 한 단계 더 깊은 줄이다.)

- 값의 글: 양은 표준 글(`12 V`, `hbs_schema.md` 4.3절), 정수는 십진, 참거짓은 `true`·`false`, 글은 큰따옴표(`\\`, `\"`, `\n`, `\r`, `\t`, 그 밖의 제어 문자는 `\u{16진}`), 낱말은 그대로, 바이트는 `hex"0A FF"`(대문자 두 자리, 공백으로), 주소는 `0x`와 대문자 16진, 경로는 작은따옴표(`'`는 `''`), 역할은 `role(이름)`, 단위는 `unit(기호)`. 이 판이 모르는 `Value`의 갈래는 `?`다.
- 주기(`poll`, `effective`)는 `s`, `ms`, `us`, `ns` 가운데 정수가 되는 가장 큰 단위로 쓴다(`100 ms`, `1500 ns`).
- 값 타입: 양은 차원의 낱말(설계 6.8절의 낱말, 그 낱말이 없는 자료 차원은 `data`, `data_rate`, 팩 차원은 한정 이름), 나머지는 `int`, `bool`, `text`, `(a|b)`, `bytes`, `address`, `path`, `image`, 역할 타입의 이름, `unit`. 이 판이 모르는 갈래는 `?`다.
- 자리의 파일 번호는 `Plan::files`에서 그 단계 참조의 `input`이 선 번호다. 계획에 없는 다이제스트면 다이제스트 글을 그대로 쓴다. 원천 위치(`SourceMap`)는 쓰지 않는다: 그 스냅샷에서만 뜻이 있다(I3).
- 진단은 첫 시험 파일의 것, 그다음 다른 파일의 것이 그 번호와 함께 온다. 메시지는 쓰지 않는다. 데이터는 4.12절의 갈래마다 하나다: `limit`, `profile`(그리고 `limit`), `profile … safe_order <역할>`, `file <파일 번호>`(`Plan::files`에 없는 다이제스트면 다이제스트 글). 이 판이 모르는 데이터 갈래는 `?`다.
- 파일 범위의 `tests`가 `Plan::tests` 밖을 가리키면(크레이트 안의 불변식이 깨진 계획, fixture의 `assemble`처럼 확인 없이 지은 것) 그 범위를 `tests ? <시작>..<끝>` 한 줄로 쓴다. 테스트 없는 범위로 쓰지 않는다(9절의 7, 정직성 규칙 6. `fix.md`의 F15).
- 한계 아래 인자는 실행 때 가드가 본다: 값이 슬롯(`$name#n`)인 인자에는 정적 한계 검사가 없다는 것이 그 글로 보인다(부록 A 4.8절).
- **실행 묶음의 블록(꾸러미 SUITE-N2, ADR 0058).** 묶음의 계획(`Plan::suite`)만 `suite` 블록을 지닌다. 자리는 슬롯 뒤, 파일 범위 앞이다(묶음 범위가 맨 바깥 범위다). 머리 줄은 묶음의 이름, 중단 낱말(쓴 차례, 없으면 `none`: 끝까지 돈다), 범위 파일의 번호(없으면 `none`)다. 그 아래는 실행의 차례다: 준비(`setup`, 노드가 있을 때만. 키워드 줄의 단계가 있으면 그 자리를 붙인다. 기록의 `enter`·`leave`가 싣는 단계다), 항목마다 한 줄(`entry` 뒤에 그 항목의 파일 범위의 파일 번호: `scope` 줄의 번호와 같다. 그 범위가 없으면 `?`. 그다음 항목의 선택 `test`의 글마다 ` test "…"`, `tags`마다 ` tag …`), 정리(`teardown`, 준비와 같은 규칙). 묶음 파일의 진단(`suite-entry-empty`)은 범위가 묶음 파일의 것이라 계획의 파일이 아니므로 마지막에 파일 자리를 `suite`로 쓴다. 판은 `hbs-plan 1` 그대로다: 묶음이 아닌 계획의 바이트는 바뀌지 않는다. 손 기준: `fixtures/s11/suites/nightly.plan`(`hbs plan --suite suites/nightly.suite.toml --dut duts/board_a.dut.toml`). 시험: `tests/suites`의 `the_plan_text_shows_the_suite_block_in_run_order`, `the_plan_text_names_what_the_suite_does_not_have`, `hbs_cli`의 `tests/suites/command_line.rs`.

## 6. 사전 점검

### 6.1 `into_runnable`

- 어느 파일의 진단이든 심각도가 `error`나 `unresolved`인 것이 하나라도 있거나 프로필이 없으면 `Err(plan)`으로 계획을 그대로 돌려준다. 진단을 빼거나 고치지 않는다. 호출자(계약 21의 `hbs run`)는 그 진단으로 `refused` 줄을 쓴다.
- 경고와 힌트만 있거나 진단이 없으면 `Ok(RunnablePlan)`이다. 테스트가 없는 계획도 돌 수 있다(`hbs run`은 그때 시뮬레이터를 띄우지 않는다).
- `RunnablePlan::images`는 처음에 비어 있다. 호출자가 사전 점검에 준 이미지 사실을 `with_images`로 실어 엔진에 넘긴다(가드의 영역 검사, 계약 29d).
- **고른 테스트**(꾸러미 S2-C3 행 j0, 꾸러미 S2-C 결정 34절의 5). `RunnablePlan::selected`는 실행의 선택이 고른 테스트의 `Plan::tests` 안 번호이고, 계획의 차례, 각각 한 번, 건너뛴 테스트도 든다. `into_runnable`은 계획의 모든 테스트를 준다: 선택을 받지 않은 실행은 모두를 고른다(OD-66 (a), 기록 머리에 `selection`이 없는 실행). 사전 점검을 한 호출자는 `Preflight::selected`를 `with_selected`로 실어 엔진에 넘긴다(`hbs_engine.md` 16.9절). `with_selected`는 앞의 것을 바꾼다. 계획의 차례가 아니거나, 같은 번호가 둘이거나, 테스트가 아닌 번호가 든 목록은 `Err`이고 계획이 바뀌지 않은 채 돌아온다: 고치거나 거르거나 정렬하지 않는다. 빈 목록은 아무 테스트도 돌지 않는 실행이다(오류가 아니다). `with_images`는 고른 테스트를, `with_selected`는 이미지 사실을 그대로 둔다.

### 6.2 `preflight` (S2-N9b)

`preflight`는 아무것도 열지 않고 파일을 읽지 않는다(설계 7장, CHK-3). 부록 A 4.2절 10번과 꾸러미 S2-C 계획의 계약 25를 따른다. 구현 꾸러미 S2-N9b가 채웠다. 모르는 것(주지 않은 이미지 사실, 어느 팩도 선언하지 않은 드라이버)은 통과가 아니라 거절이다. 거절은 같은 종류와 `subject`마다 한 번, 역할의 차례 그다음 줄의 차례(파일 범위의 `setup`, 테스트들, 파일 `teardown`)다.

- 시뮬레이션 대상: 쌍둥이가 없는 타입의 역할(`subject`는 역할, 원천 없음), 그리고 테스트가 쓰거나 엔진이 그 역할에 스스로 부르는 멤버 가운데 쌍둥이 항목이 없는 것은 `CannotSimulate`(`subject`는 `역할.멤버`)이다. 엔진이 스스로 부르는 멤버는 정확히 이것이다(`hbs_engine.md` 16.10절, 16.11절, 16.12절과 한 규칙, 단계 전체 검토의 e2e-4): 안전 위치의 동작과 확인 읽기(끝 안전화), 줄이 쓰는 동작의 `requires_fresh` 읽기, 줄이 쌍의 보유를 잡는 역할의 안전 동작의 `requires_fresh` 읽기(범위 끝의 해제가 그 앞에 읽는다), 그리고 줄에 신원을 읽는 호출이 있을 때(6.4절의 `needs_identity`) 묶이는 `[identify]` 조건의 읽기. 동작의 `confirmed_by` 읽기는 들지 않는다: 그것은 계획기의 `stimulus-unconfirmed`이고 엔진은 부르지 않는다(`hbs_engine.md` 16.29절의 "그 밖" 행). 줄이 쓰는 멤버(동작, 레벨 읽기, `start`의 스트림이 `twin.streams`에 없음)는 그 첫 줄을 원천으로, 엔진이 스스로 부르는 멤버는 원천 없이 선다. 사건 읽기는 항목이 필요 없고(항목은 쌍둥이와 모델의 `emit`이 낸다), 파생 읽기는 엔진의 것이다. 시뮬레이션 모델의 규칙 조건이 계획의 역할의 사건 읽기를 읽으면 `CannotSimulate`(`subject`는 `역할.읽기`, 원천 없음. 꾸러미 S2-C 결정 31절의 1, 15절의 82)다. 부분만 시뮬레이션하는 실행은 없다. 시뮬레이션 모델이 없는 프로필은 주석 `DutModelMissing`(`subject`는 프로필 이름)이다.
- 두 대상 모두, 신원: 줄에 신원을 읽는 호출이 있으면(6.4절의 `needs_identity`) 프로필 `[identify]`의 조건마다 엔진의 규칙으로 묶이는지 본다(6.4절의 `identity_check`, `hbs_engine.md` 16.11절의 "조건의 묶음"). 묶이지 않는 조건(그 읽기가 선언하지 않은 매개변수, 묶이지 않는 값, 사건 읽기, 계획이 묶지 않은 역할, 같은 매개변수 두 번)마다 `IdentifyUnbound`(`subject`는 조건의 자리 `identify.check[<n>]`, 1부터, 원천 없음: 프로필에 대한 것이다)이고 프로필의 차례다(단계 전체 검토의 e2e-1). 그런 호출이 없는 계획은 엔진이 조건을 묶지 않으므로 거절하지 않는다. 이 거절은 대상의 거절 뒤, 이미지의 거절 앞에 선다.
- 두 대상 모두, 이미지: 줄이 `$dut.image.<이름>`으로 올리는 이미지는 그 사실이 `Present`여야 하고(`ImageMissing`, `ImageUnreadable`, 사실을 주지 않았으면 `ImageUnreadable`), 프로필이 고정한 `sha256`이 다르면 `ImageDigestMismatch`, 구간이 하나도 없으면 `ImageNoSegments`(영역 점검을 참으로 지나지 않는다: fail-closed, 단계 전체 검토의 safety-1, `hbs_engine.md` 16.11절의 5), 구간이 그 줄의 역할의 `flash_regions`에 다 들지 않으면 `ImageOutsideRegions`다(`subject`는 이미지 이름, 원천 없음: 프로필의 이미지에 대한 것이다). 경로로 쓴 이미지(`'…'`)는 프로필의 이미지가 아니어서 사실이 없다: 그 줄을 원천으로 `ImageUnreadable`(`subject`는 쓴 경로)이다(15절의 86).
- 벤치(OD-36 (a), 명령줄 길 없음): 계획의 역할마다 그 프로필의 연결(`hbs_bench::wires_for`)이 벤치의 장비에 닿고(`RoleNotWired`, `subject`는 역할), 그 장비의 드라이버를 선택된 팩이 선언하고 그 드라이버가 역할의 타입을 구현하고(`DriverTypeMismatch`, `subject`는 역할. 어느 팩도 선언하지 않은 드라이버도 이것이다), 드라이버가 선언한 그룹이 역할의 `needs`를 덮고(`GroupNotOffered`, `subject`는 `역할.그룹`), 드라이버의 팩이 켜져 있다(`DriverNotEnabled`, `subject`는 드라이버 id. 켜져 있음은 `PackState`의 `Product`와 `Enabled`다). 정격, 정체, 열 때 알리는 것은 사전 점검이 아니다(15절의 87).
- `selected`는 선택이 고른 테스트이고 건너뛴 테스트도 든다(행 j0: 엔진이 건너뛴 테스트를 건너뜀의 범위로 쓰려면 그것이 골라졌는지 알아야 한다, `hbs_engine.md` 16.9절의 S4). 고르는 것은 제목이나 `id`가 `tests`의 하나인(`tests`가 비면 모두) 테스트 가운데 `tags`의 하나를 지닌(`tags`가 비면 모두) 것이다(15절의 88). 건너뛰지 않은 테스트가 하나도 들지 않아도(빈 목록 포함) 거절이 아니다: 실행은 건너뛴 범위를 쓰고 종료 코드 3으로 끝난다(꾸러미 S2-C 계획 2절 19번. 그래서 `NothingSelected`는 없다).
- 두 대상 모두, 선택(판단 D-16, FR-ALL-01): `tests`의 이름 가운데 계획의 한 테스트의 제목이면서 다른 테스트의 `id`인 것은 `TestNameAmbiguous`(`subject`는 쓴 이름, 원천 없음)이고 다른 거절 뒤에 선다(`ambiguous_names`). 첫 일치를 고르지 않고 둘 다 돌리지도 않는다. 한 파일 안의 그런 이름은 이미 결합의 `test-name-ambiguous`이므로 이 거절은 여러 파일의 실행에서 선다.
- 시뮬레이션 대상, 프로필의 그룹(FR-FNA-21, 설계 3장: 그룹이 없으면 오류): 계획의 역할마다 프로필 역할의 `needs`에 그 타입이 선언하지 않은 그룹이 있으면 `GroupNotOffered`(`subject`는 `역할.그룹`, 원천 없음)다. 벤치에서는 그런 그룹을 어느 드라이버도 선언하지 않으므로 같은 거절이다. 그런 오타는 결합이 보지 않는다(프로필의 `needs`는 실행의 대상이 정하는 장비에 대한 것이다).
- 시뮬레이션 대상, 해제 동작(FR-FNA-22, `hbs_engine.md` 17.14): 줄이 쓰는 동작이 `released_by`를 선언하면 범위 끝이 그 동작을 스스로 부르므로, 그 동작과 그것의 `requires_fresh` 읽기에도 쌍둥이 항목이 있어야 한다(없으면 원천 없는 `CannotSimulate`).
- 시뮬레이션 대상, 모델(FR-VER-4): 시뮬레이션 모델이 프로필에 없는 역할을 쓰면(시작 상태, 규칙의 조건, 규칙의 효과. 응답 규칙의 `on`도 효과의 자리에서, 꾸러미 FX-STD7) `ModelRoleUnknown`(`subject`는 그 역할, 원천 없음, 역할마다 한 번)이고 시뮬레이터를 띄우기 전에 거절한다. `model_refusals(dut, model)`이 계획 없이 같은 거절을 준다: 모델을 읽는 검사가 부를 수 있다.
- 코드 명령은 6.2.1절이다(계약 39가 결합을 넣었다. 이 문장이 적던 `NotSupportedYet`은 없어졌다).
- **줄 검사의 적용 범위(FX-ENG3 요청 5, 꾸러미 FX-GEN2).** 줄을 보는 점검(시뮬레이션 대상의 멤버와 스트림, 코드 명령, 신원, 이미지, 벤치의 그룹)은 실행이 적용하는 부분의 줄만 본다: 파일 범위마다 선택이 고른 테스트 가운데 건너뛰지 않은 것이 있으면 그 파일의 `setup`, 그 테스트들, 그 파일의 `teardown`이다. 엔진의 맞춤과 같은 범위다(`hbs_engine.md` 3절, FR 판정 96의 판단 2). 선택이 뺀 테스트, 건너뛴 테스트, 적용되는 테스트가 없는 파일의 `setup`·`teardown`의 줄은 거절을 낳지 않는다. 역할마다의 점검(타입의 쌍둥이, 프로필의 그룹, 안전 동작)과 모델의 점검은 지금처럼 계획의 모든 역할을 본다. 시험: `tests/preflight/fx_eng3.rs`의 `a_line_of_a_test_the_selection_left_out_refuses_nothing`.
- 시뮬레이션 대상, 모델의 쌍둥이 이름은 6.2.2절이다.

#### 6.2.1 코드 명령과 대상 (FX-ENG3, FR 판정 96의 D-8, FR-FNA-16)

설계 5장: 코드 명령은 `sim = "host_only"`일 때만 시뮬레이션 세션에서 돈다. 판단 D-8이 설계 16장 5.8의 S5-OD-3을 닫는다. 줄의 코드 명령마다(`required_commands`의 차례, 원천은 그 첫 줄):

| 대상 | `host_only` 선언 | 호스트가 허락함(`admitted`) | 답 |
|---|---|---|---|
| `Simulated { model }` | 아니오 | (없음) | `CannotSimulate` |
| `Simulated { model }` | 예 | (없음: 이 대상의 호스트는 코드 명령을 돌리지 않는다) | `CodeHostUnavailable` |
| `SimulatedCommands { model, admitted }` | 아니오 | 상관없음 | `CannotSimulate` |
| `SimulatedCommands { model, admitted }` | 예 | 예 / 아니오 | 거절 없음 / `CodeHostUnavailable` |
| `Bench(bench)` | 상관없음 | (없음) | `CodeHostUnavailable` |
| `BenchCommands { bench, admitted }` | 상관없음 | 예 / 아니오 | 거절 없음 / `CodeHostUnavailable` |

- `SimulatedCommands`는 `Simulated`의 모든 점검(쌍둥이, 모델)을 그대로 하고, 호스트가 이 세션에서 돌릴 코드 명령(다이제스트, 자리, 인터프리터의 증거를 세운 것)을 더 받는다. 벤치의 `BenchCommands`와 같은 꼴이다.
- 명령의 콜백이 부르는 역할은 쌍둥이가 받고 가드를 지난다(`hbs_engine.md`의 "시뮬레이션 세션의 `host_only` 코드 명령").
- `hbs run --simulated`가 어느 대상으로 부르고 시뮬레이션에서 `host_only` 코드 명령의 호스트를 어떻게 세우는지는 `hbs_cli.md`의 「시뮬레이션 실행의 `host_only` 코드 명령」 절이다(꾸러미 FX-SIMCMD. FX-GEN2가 이 문장을 그 절을 가리키게 고쳤다: FX-ENG3 때의 글 "지금 `Simulated { model }`로 부른다 … `code-host-unavailable`이다"는 그 꾸러미가 낡게 했다).
- 시험: `tests/preflight/fx_eng3.rs`의 `a_host_only_code_command_runs_on_a_simulated_target_the_host_admitted_it_to`. `tests/preflight`의 `an_external_callback_command_keeps_a_target_refusal_at_the_bound_line`은 `host_only` 명령에 `cannot-simulate`를 박아 두었으므로 이 표대로 `code-host-unavailable`로 바꿨다.

#### 6.2.2 모델의 쌍둥이 이름 (FX-ENG3, FX-MRG 요청 2, FR 판정 96의 9절)

시뮬레이션 대상의 모델(`model`이 있을 때), `ModelRoleUnknown` 다음, `CannotSimulate`(모델 조건의 사건 읽기) 앞에 선다. `model_name_refusals(dut, registry, model)`이 계획 없이 같은 거절을 준다. `hbs check`와 `hbs plan`이 그것을 쓰고 센다(`hbs_cli.md` 20.5절의 2, 모델 파일을 자세한 것에 싣는다).

- 대어 보는 이름은 세계를 지을 때 쌍둥이가 찾는 이름이다(`hbs_sim.md` 4.6절의 `UnknownName`): 시작 상태의 값마다 그 역할 쌍둥이의 상태 변수(`[twin] state`. 입력은 아니다), 규칙 조건의 읽기(쌍둥이가 값을 주는 읽기 항목)와 그 필드(쓰지 않으면 읽기 자신의 이름. 그 읽기의 필드이고 쌍둥이 항목이 값을 주는 것), `draw`의 입력(`[twin] input`), `put`의 표.
- 없는 이름마다 `ModelNameUnknown`(`model-name-unknown`, `subject`는 `역할.이름`, 원천 없음: 모델의 이름에는 자리가 없다)이고, 같은 것은 한 번, 모델의 차례(시작 상태, 그다음 규칙마다 조건과 효과)다.
- 타입이 사건으로 선언한 읽기를 읽는 조건은 여기서 보지 않는다(그것은 `CannotSimulate`). 프로필에 없는 역할은 `ModelRoleUnknown`이고, 타입이 레지스트리에 없거나 쌍둥이가 없는 역할은 여기서 볼 것이 없다. 값의 종류, 차원, 단위는 세계가 본다(이 거절은 이름만이다).
- 시험: `tests/preflight/fx_eng3.rs`의 `a_model_name_the_twin_does_not_have_is_refused_with_role_and_name`, `hbs_cli`의 `fx_eng3::a_model_name_the_twin_lacks_is_refused_before_the_simulator_starts`.

##### 6.2.2.1 응답 규칙 `on`의 이름 (FX-STD7, FX-TWIN의 요청 2, 판정 99)

응답 규칙의 `on`(`hbs_bench.md` 5.5절, `RuleEffect::On { role, verb, args }`)은 FX-TWIN 때 이 점검이 건너뛰었다: 틀린 이름은 시뮬레이터가 세계를 지을 때에야 거부되었다(`hbs-sim: … the world cannot be built: role uart has no reboot where it is used`, 실행 종료 2). 이제 계획이 같은 이름을 같은 뜻으로 먼저 본다(`hbs_sim.md` 6.5절의 확인 1).

- **역할.** `on`의 `role`은 그 규칙의 효과의 자리(효과의 파일 차례)에서 `model_refusals`가 다른 효과의 역할처럼 본다: 프로필에 없으면 `ModelRoleUnknown`(`subject`는 그 역할)이다. 그런 역할의 동작과 인자는 볼 쌍둥이가 없어 보지 않는다.
- **동작.** `model_name_refusals`가 효과의 자리에서 본다. `verb`가 그 역할 타입의 동작이 아니거나(`DeviceType::verb`, 그룹의 동작 포함) 쌍둥이에 그 동작의 항목(`[twin.verb.<동작>]`)이 없으면 `ModelNameUnknown`이고 `subject`는 `역할.동작`이다. 항목이 없는 동작은 쌍둥이가 수행하지 않으므로(`Unsupported`) 답할 호출이 없다: 세계와 같은 뜻이다.
- **인자.** 그다음 `args`의 인자마다(모델의 차례) 그 동작이 선언한 인자가 아니면 `ModelNameUnknown`이고 `subject`는 `역할.인자`다(다른 이름과 같은 꼴: 그 동작의 이름은 붙이지 않는다). 타입이 그 동작을 선언하지 않으면 인자는 보지 않는다(견줄 인자 목록이 없다). 타입이 선언했으나 쌍둥이 항목이 없는 동작의 인자는 본다.
- 같은 `subject`는 한 번이고 차례는 위의 모델의 차례다. 인자의 글이 그 타입으로 읽히는지, 같은 인자를 두 번 쓴 것, 둘째 `on`과 `draw`는 이름이 아니므로 세계가 본다(`Mismatch`).
- 모든 거절의 철자는 이 절 앞의 둘(`model-role-unknown`, `model-name-unknown`)이고 새 종류는 없다. `hbs check`의 줄과 사전 점검의 `refused` 줄도 그대로다(`hbs_cli.md` 20.5절의 2).
- 시험: `tests/preflight/fx_std7.rs`의 `an_answer_rule_s_role_verb_and_arguments_are_held_against_the_profile_and_the_twin`(없는 역할, 타입에 없는 동작과 그 인자, 쌍둥이 항목이 없는 그룹 동작과 그 인자, 없는 인자, 같은 거절 한 번, 맞는 `on`은 거절 없음, `preflight`가 같은 답). `hbs_cli`의 `fx_std7::hbs_check_says_each_name_an_answer_rule_gives_that_the_profile_or_the_twin_lacks`(실제 `hbs check`가 역할, 동작, 항목 없는 동작, 인자를 따로 말하고 종료 1, 바꾸지 않은 프로젝트는 깨끗하다), `fx_std7::a_run_with_an_answer_rule_of_a_verb_the_type_lacks_is_refused_before_the_simulator_starts`(사전 점검의 `refused` 줄, 종료 2, 시뮬레이터를 띄우지 않음).

### 6.3 거절의 철자와 기록 (꾸러미 S2-C3 행 j0)

꾸러미 S2-C 결정 34절의 9이고, 결정 39절의 8(`S2-C3/fix.md`의 C16)이 그 꼴을 행 j0의 것(층 없는 목록 `refusals`)으로 고쳤다. 사전 점검이 거절한 실행은 기록에 머리, `refused`, 꼬리를 쓰고 종료 2다(OD-8). 그 `refused` 줄의 꼴은 계약 29c(`hbs_record.md` 18.1절의 `refusals`)이고, 이 계약은 철자와 자리를 준다.

| `PreflightKind` | `as_str` |
|---|---|
| `CannotSimulate` | `cannot-simulate` |
| `DutModelMissing` | `dut-model-missing` |
| `ImageMissing` | `image-missing` |
| `ImageUnreadable` | `image-unreadable` |
| `ImageDigestMismatch` | `image-digest-mismatch` |
| `ImageOutsideRegions` | `image-outside-regions` |
| `ImageNoSegments` | `image-no-segments` |
| `IdentifyUnbound` | `identify-unbound` |
| `RoleNotWired` | `role-not-wired` |
| `DriverTypeMismatch` | `driver-type-mismatch` |
| `GroupNotOffered` | `group-not-offered` |
| `DriverNotEnabled` | `driver-not-enabled` |
| `VerificationUnavailable` | `verification-unavailable` |
| `CodeHostUnavailable` | `code-host-unavailable` |
| `TestNameAmbiguous` | `test-name-ambiguous` |
| `ModelRoleUnknown` | `model-role-unknown` |
| `ModelNameUnknown` | `model-name-unknown` |

- 철자는 진단 종류(4.12절)처럼 소문자와 `-`다. `test-name-ambiguous`는 결합의 종류와 철자가 같고 둘을 가르는 것은 단계다: 결합의 진단은 `refused`의 `diagnostics`에 층과 함께, 사전 점검의 거절은 `refusals`에 층 없이 선다.
- 이 표의 `NotSupportedYet`(`not-supported-yet`, 코드 명령)은 뒤에 없어짐(S47-X, S5-N4). 그 자리에 `CodeHostUnavailable`이 섰다(6.2.1절). `VerificationUnavailable`은 「N6의 실장비 검증 요구」 절이다.
- **층.** 사전 점검의 거절에는 층(`hbs_schema::Layer`)이 없다. `Layer`의 셋(`syntax`, `structure`, `binding`)은 계획을 짓는 검사의 층이고 사전 점검은 그 뒤의 단계다(설계 1장의 규칙 3, 7장). 기록에서는 `refusals`라는 목록이 그 단계다.
- **원천이 없는 거절.** `Refusal::source`가 `None`인 거절(프로필의 이미지, 역할의 타입에 쌍둥이가 없음처럼 테스트 파일의 줄이 아니라 프로필이나 대상에 대한 것)은 기록에 자리 없이 선다: 입력, 위치, 범위를 적지 않고 `subject`만 그것을 이름 짓는다. 자리를 지어내지 않는다. 원천이 있는 거절은 그 파일(`Plan::files`의 다이제스트)과 범위의 시작 위치와 범위를 싣는다.
- 주석(`notes`)은 거절이 아니고 `refused` 줄에 들지 않는다.
- `hbs run`은 계획이 돌 수 있으면 사전 점검을 부른다. 거절이 하나라도 있으면 테스트를 돌리지 않고 이 꼴의 `refused` 줄을 쓰고 종료 2다(`hbs_cli.md` 20.7절의 8. 구현 꾸러미 S2-N16b가 1단계 적재 길을 없애고 채웠다). S2-N9b가 골격의 거절 `not-in-this-stage`를 없앴다.

### 6.4 `[identify]`의 묶음 (꾸러미 S2-RF-N 행 r1)

사전 점검과 엔진의 맞춤이 같이 쓰는 규칙이다(단계 전체 검토의 e2e-1, safety-2). 두 구현을 두지 않는다: 엔진은 이 함수를 부르고(`hbs_engine.md` 16.11절의 "조건의 묶음"), 사전 점검이 지난 조건만 엔진이 읽는다.

```rust
pub struct IdentityCheck {
    pub role: Name, pub reading: Name, pub field: Name,
    pub args: Vec<(Name, Value)>,   // 조건이 쓴 인자, 그다음 쓰지 않은 매개변수의 선언된 기본값(선언 차례)
    pub test: PlanTestExpr,         // 값은 모두 PlanValue::Literal
    pub origin: Origin, pub not_known: Vec<Name>,
}
pub fn needs_identity(plan: &Plan, registry: &Registry, invoke: &Invoke) -> bool;
pub fn identity_check(condition: &Condition, plan: &Plan, registry: &Registry) -> Option<IdentityCheck>;
pub fn identity_refusals(plan: &Plan, registry: &Registry, dut: &DutProfile, selection: &Selection) -> Vec<Refusal>;
```

- `needs_identity`: 가드가 그 호출 앞이나, 그 호출이 잡은 보유를 놓는 해제 앞에 신원을 읽는지. 그 동작이 역할에 `destructive`이거나(`DeviceType::effect_of`, 역할의 위치로), 역할의 안전 동작이 아닌 쌍의 동작이고 그 역할의 안전 동작이 `destructive`다(범위 끝의 해제가 가드를 지난다, `hbs_engine.md` 16.10절의 H2). 계획이 묶지 않은 역할이나 레지스트리에 없는 타입의 호출은 읽지 않는다.
- `identity_check`: 조건의 왼쪽이 계획의 역할(레지스트리에 그 타입이 있는)의 레벨 읽기이고, 필드는 쓴 것, 아니면 읽기의 기본 필드, 아니면 읽기의 하나뿐인 필드이고, 쓴 인자마다 그 읽기의 매개변수이며(같은 것 두 번은 아니다) 그 타입에 묶이고, 쓰지 않은 필수 매개변수는 기본값을 선언하고, 시험이 레벨의 것("일어난다"가 아니다)이고 그 값이 필드의 타입에 묶이면 묶인 조건이다. 아니면 `None`. 값은 줄의 글자 값처럼 묶인다(3.3절의 `value::literal`). `OP 가운데 +- 허용`의 허용은 표의 양이고, `contains`와 `matches`는 글을 받는다.
- `identity_refusals`: 6.2절의 `IdentifyUnbound`를 계획 하나에 준다(사전 점검의 것과 같은 거절, 같은 차례, 같은 적용 범위: 선택을 받는다, FX-GEN2). `preflight`가 같은 거절을 낸다. `hbs check`와 `hbs plan`은 지은 계획(돌 수 없는 계획이어도)에 이것을 물어 그 줄을 쓰고 센다(`hbs_cli.md` 20.5절, 20.6절): 그 실행은 아무것도 열기 전에 거절될 것이므로 검사가 깨끗하게 보이지 않는다.
- 시험(`tests/preflight`): `every_identify_condition_binds_when_a_call_needs_the_identity`(e2e-1: 매개변수, 사건 읽기, 계획 밖의 역할, 묶이지 않는 값, 그런 호출이 없는 계획), `preflight_needs_the_entries_of_what_the_engine_calls_and_no_other`(e2e-4: `confirmed_by`, 신원 읽기, 해제의 `requires_fresh`), `an_image_without_a_segment_does_not_pass_the_region_check`(safety-1). 엔진과 같은 규칙인지는 `hbs_engine`의 `the_engine_binds_the_identity_by_the_rule_preflight_holds`가 본다.

## 7. 닫힘

- `close_imports(root, read)`(S2-N9a)는 `root`의 `import` 줄이 닿는 파일을 `read(들여오는 파일의 경로, 쓴 경로)`로 읽어 해석하고, 읽은 파일의 `import`도 따라가 파일마다 한 번씩, `MAX_CLOSURE_FILES`까지 모은다. 순수하다: 스스로 읽지 않는다. 편집기는 열린 문서를 버퍼에서, 명령줄은 디스크(`hbs_files::read_import`)에서 답한다. 같은 저장된 파일은 같은 닫힘을 준다(CHK-5).
- `Closure::files()`는 계획 입력의 파일들이다: 0번이 `root`, 그 뒤가 읽은 차례. 모든 파일의 모든 `import` 줄이 `ImportTarget`으로 풀려 있다. 상한에 걸리면 `limit()`이 걸린 `import` 줄을 말한다. 잘라 낸 것을 숨기지 않는다.
- 이름은 이어지지 않는다(설계 6.8절): 닫힘이 들여온 파일의 `import`를 따라가는 것은 순환을 알리기 위해서이고, 그 파일의 그룹이 시험 파일에 보이게 하지 않는다(4.10절의 1).
- 파일은 읽은 차례이고, 각 파일의 `import` 줄은 줄 차례로 `read`에 묻는다. 읽는 쪽이 이미 닫힘에 든 경로를 답하면 그 파일이다(그래서 순환은 서로 가리키는 파일들이다). UTF-8이 아닌 바이트는 `NotText`다. 닫힘이 `MAX_CLOSURE_FILES`개를 가진 뒤 다른 파일을 가리키는 첫 `import` 줄이 자른 자리(`limit()`)이고, 그 줄과 그 뒤의 모든 줄은 읽지 않으며 상한을 적은 `ImportTarget::Unreadable`이다(15절의 61).
- `listed_profiles(script)`(실제 본문)는 모든 `duts` 줄의 이름을 파일 순서로 한 번씩 준다. 두 적재기(`hbs_cli`, `hbs_workspace`)가 이것을 부르고 꼭 그 집합을 적재한다(OD-69 (a)).

## 8. 완성

- `complete(input)`(S2-N9a)는 순수하다. 시계도 파일도 읽지 않는다. 후보의 차례는 설계 5장의 범주 차례(역할, 명령, 빠진 필수 인자, 그 차원의 단위, 열거 낱말, 타입이 맞는 `$dut.` 값)이고, 설계 5장이 적지 않은 둘은 설계 6.10절이 놓은 자리다: 줄 머리의 키워드는 역할 앞, `$name`은 `$` 참조로서 `$dut.` 값 뒤(계약 27 행 b, 아래). 그리고 자리마다 설계 6.10절이 내는 것만 낸다: 줄 머리에서는 그 깊이에 쓸 수 있는 키워드와 역할, `역할.` 뒤에서는 그 타입의 동작(조건 안에서는 읽기만, 창 밖의 조건과 `always`와 `watch always`의 조건에서는 레벨만, `start` 뒤에서는 스트림만), 그다음 빠진 인자, `=` 뒤에서는 열거 낱말, 단위, `$` 참조.
- **조건의 읽기**(설계 6.6절). 사건 읽기는 그 줄이 사건을 읽을 수 있을 때만 낸다: 창 안의 `expect`, `never`, `let`, 그리고 `watch never`. `always`(창 안)와 `watch always`는 구간 내내 참인지를 보고 사건은 순간이라, 그 조건의 사건 읽기는 언제나 `always-on-event`다(4.4절, S2-N9c). 그래서 그 둘은 창 밖의 조건(`expect`, `wait until`, `let`)처럼 레벨만 낸다. 자리의 나머지는 15절의 102다.
- **범주 안의 차례**(OD-33): 선언의 차례 그대로이고 다시 정렬하지 않는다. 타입 파일의 차례(기본 멤버 먼저, 그다음 그룹 멤버, `DeviceType`의 목록 차례), 단위 표의 차례(`UnitTable::units`), DUT 프로필의 차례(역할, `DutProfile::values`), 테스트의 차례(`uses` 줄, 이름을 짓는 줄).
- 프로필이 있으면 그룹 멤버는 DUT 역할의 `needs`가 그 그룹을 들 때만 낸다(OD-30 (a)). 프로필이 없으면 `uses` 줄의 역할만 낸다.
- 이미 친 글이 있으면 라벨이 그것으로 시작하는 후보만 내고, 패치는 친 글을 라벨로 바꾼다. 빠진 인자의 패치는 `이름=`을 넣는다.
- `uses` 줄이 없는 역할을 고르는 후보는 `hbs_script`의 `InsertUses`가 내는 패치(마지막 `uses`나 `import` 줄 뒤에 `uses 타입 역할`)를 함께 가진다. 패치는 범위의 차례다.
- `help`가 없으면 "제공 안 됨"이다. 이름으로 글을 짓지 않는다.
- 후보가 `COMPLETION_ITEMS_MAX`를 넘으면 앞의 것만 두고 나머지 수를 `omitted`에 적는다. 표식 원소는 없다.
- 자리는 캐럿 줄의 캐럿 앞 글로 읽는다. 그 밖의 자리(`call` 뒤의 그룹, `uses` 뒤의 타입, `start` 뒤의 스트림, 그룹 안의 역할 매개변수)와 차례는 15절의 62~65다.
- **줄 머리의 키워드**(계약 27 행 b, 꾸러미 S2-CGb3. 꾸러미 S2-C 결정 29절의 7, 35절의 4). 줄 머리(캐럿 앞에 낱말 하나, 점 없음)에서는 먼저 키워드, 그다음 역할이다(설계 6.10절: "그 깊이에 쓸 수 있는 키워드와 역할").
  - 자리: 캐럿 줄이 들여쓰기로 놓일 부모다(`hbs_script.md` 4.2절의 사슬). 캐럿 줄보다 앞의 줄들로 사슬을 짓고, 캐럿 줄의 들여쓰기 칸 수를 파일의 단위(`Script::indent_unit`. 없으면 이 줄이 정할 단위)로 나눈 깊이의 바로 위 줄이 부모다. 들여쓰기에 탭이 있거나, 단위의 배수가 아니거나, 그 깊이의 부모가 없으면 아무 후보도 없다. 캐럿 줄이 빈 줄(노드가 없다)이어도 같다.
  - 키워드: 부모가 받는 줄(`hbs_script.md` 19.1절의 표) 가운데, 그 자리만으로 19.3절이 거절하는 것을 뺀 키워드다: 창(`within`) 밖의 `always`와 `never`(`always-needs-window`, `never-needs-window`), `step`이 품은 자리의 `step`(`step-in-step`). 구획 순서(19.2절)와 그 줄의 나머지(`expect … for`의 창)는 보지 않는다. 차례는 설계 6.2절의 키워드 차례이고, 후보마다 도움말은 `hbs_catalog::keyword_entry`의 글이다(`hbs_catalog.md` 25절). 사람의 줄 `ask`, `operator`는 항목 줄이라(19.1절) 본문, `step`, 반복, 그룹, 파일과 테스트의 `setup`·`teardown`에서 낸다(차례의 끝, 꾸러미 FX-ASK2). 창 안에서는 내지 않는다: 창은 항목 줄을 받지 않는다(19.3절의 `ask-in-window`, `operator-in-window`).
  - 역할: 부모가 명령 줄(항목 줄)을 받을 때만이다: 그룹, 테스트, `step`, `repeat`, `for each`, 파일과 테스트의 `setup`과 `teardown`. 파일 깊이, `param`, 명령 줄 아래(인자 줄과 `within`), 창 안, 깨진 줄 아래에서는 역할을 내지 않는다(그 자리의 명령 줄은 `child-not-allowed`다). 역할의 규칙은 15절의 62 그대로다.
- **`$name`**(계약 27 행 b). 값 자리에서 친 글이 `$`로 시작하면 `$dut.` 값 뒤에 캐럿 줄이 읽을 수 있는 `$name` 가운데 타입이 맞는 것을 선언한 줄의 차례로 낸다(`CandidateKind::Reference`, 도움말 없음). 이름의 범위는 4.10절의 15다: 그룹 안이면 그 그룹의 값 매개변수(타입은 `hbs_catalog::group_command`가 정의한 것. 역할 매개변수는 값이 아니다), 캐럿 줄을 품은 `for each`의 변수, 그 그룹 안에서 캐럿 줄 위의 `let`. 테스트 안이면 파일 `setup`의 `let`, 그다음 캐럿 줄을 품은 `for each`의 변수와 테스트 안에서 캐럿 줄 위의 `let`. 파일 `setup`이면 그 안의 앞선 `let`, 파일 `teardown`이면 파일 `setup`의 `let`과 그 안의 앞선 `let`. `repeat`나 `for each` 안에서 선언한 이름은 그 안에서만 보인다(결합이 그 몸을 나가며 이름을 버린다).
  - 타입: `let`은 원천 읽기의 필드(쓴 필드, 아니면 기본 필드, 아니면 하나뿐인 필드)나 앞선 `$name`의 타입, 반복 변수는 나열한 값들의 타입을 결합처럼 합친 것(`value::listed`와 `unify`), 매개변수는 선언 타입이다. 맞음은 결합의 `ref-type`과 같은 규칙(`value::fits`)이다. 타입을 여기서 알 수 없는 이름(`call`의 출력을 읽는 `let`, 글로 쓴 값이 아닌 것을 나열한 반복)은 내지 않는다: 결합에서도 어느 타입에도 맞지 않는다(`ref-type`). 조건의 왼쪽의 `$name`은 이 판이 내지 않는다(15절의 100).
- `call` 뒤의 그룹에서 파일의 그룹과 절차의 `help`는 없다(`None`). 그룹의 `about`을 그 후보의 도움말로 볼지는 정해지지 않았다: 레지스트리의 그룹 명령은 `hbs_catalog::group_command`가 `about`을 `help`로 옮기지만 파일의 그룹에는 그런 선언이 없다. 표의 경우는 `about` 없는 그룹이다(주도 세션에 요청).
- 기준 표는 `fixtures::completion_cases()`다(12절). 계약 27 행 b가 여섯을 더했다: 테스트의 빈 줄(키워드 스물과 역할), 친 글 `s`(그것으로 시작하는 키워드), 파일 깊이의 `te`(키워드 둘, 역할 없음), 창 안의 빈 줄(키워드 넷), 그룹의 값 자리(`$dut.` 값 셋과 값 매개변수), 테스트의 반복 안의 값 자리(`let`과 반복 변수, 타입이 안 맞는 `let`은 빠짐). 자름의 경우는 역할 이름을 `q…`로 바꿨다(`r`로 시작하는 키워드 `repeat`이 끼지 않게). 수정 회차(`fix.md`의 F14)가 셋을 더했다: `call` 뒤의 그룹(파일, 들여온 파일, 프로필의 절차, 레지스트리의 그룹 명령의 차례. 15절의 65), `uses` 뒤의 타입(레지스트리의 차례, 한 번씩, 타입의 `help`), `COMPLETION_ITEMS_MAX`를 넘는 후보(앞의 200개와 `omitted` 5). 그 경우들의 레지스트리는 `registry_demo()`이거나 `std_registry()`다. 병합된 `complete`(S2-N9a)가 세 경우 모두 표와 같은 답을 낸다(`binding::completion`). 후속 꾸러미 S2-N9c가 하나를 더했다: 창 안 `always`의 조건(`levels_in_an_always_of_a_window`: 프로필 `ecu_a`로 레벨 다섯(S3-N2 판정 30의 `protection_state` 포함, `needs`에 없는 watchdog 읽기는 제외). `main`의 `needs`가 그 그룹을 들어 같은 창의 `expect`가 내는 사건 `trip`은 빠진다). 꾸러미 FX-MEAS가 `dut_values_of_the_type`과 `references_in_a_group`(그룹의 값 자리)의 기대에 `ecu_a`의 `main`이 대는 레일의 전압 셋(`$dut.role.main.rail.nominal`, `.min`, `.max`)을 프로필의 다른 값 뒤, `$name` 앞에 더했다(3.3절의 역할이 대는 레일). 그래서 그룹의 값 자리는 `$dut.` 값 여섯과 값 매개변수다. 꾸러미 FX-ASK2가 테스트의 빈 줄의 키워드에 `ask`, `operator`를 끝에 더하고(키워드 스물둘), 하나를 더했다: 테스트의 `setup` 안의 빈 줄(`keywords_and_roles_in_a_setup`: 반복과 `step`이 없는 항목 줄 키워드 열, 끝의 둘이 `ask`, `operator`, 그다음 역할). 창 안의 빈 줄은 그대로 키워드 넷이다. G 차선은 이 표를 다시 쓰지 않는다.
- **계산 명령과 그 인자**(꾸러미 CALC-G). 이 절의 자리에 `call`의 코드 명령과 인자가 더해졌다. 규칙은 아래 「CALC-G · 계산 명령의 완성과 폼」이다.
- **먼 층의 `dut.` 후보**(꾸러미 FX-GEN-W2, FX-GEN-W 요청 3, 판단 D-22). `CompletionInput::layers`는 `dut`의 프로필의 먼 층 절차 파일이다(`ProcedureLayers::run`, 가까운 층부터. `listed`는 읽지 않는다: 후보는 `dut`이 이름 짓는 한 프로필의 것이다). `call` 뒤의 `dut.<이름>` 후보는 결합이 찾는 그룹이다(4.10의 20): 층마다(`DutInput::procedures`, 그다음 `layers.run`) 그 절차 파일의 그룹과 그 `import`가 들여온 그룹, 이름마다 한 번(가까운 층의 같은 이름이 먼 층의 것을 대신한다). 그 앞에는 가장 가까운 층의 절차 파일 자기 그룹만 냈다. 기본값(먼 층 없음)은 그 앞의 입력이다. 작업공간은 이 입력을 `assemble`(4.10.1)의 `Assembly::with_input`으로 짓는다. 시험: `tests/scenarios/binding/fx_gen_w2`의 `the_dut_candidates_are_those_of_every_layer_nearest_first`.

## 9. 보장

1. `build`는 실패하지 않고 panic하지 않는다. 결합하지 못한 것은 모두 진단이다.
2. `build`는 입력만의 함수다. 같은 입력은 `==`인 계획을 준다. 시계, 주소, 맵의 순서에 기대지 않는다. `render`도 계획만의 함수다.
3. 스크립트의 진단은 모두 바뀌지 않고 계획에 온다.
4. 모든 노드, 창, 판정 줄, `let` 줄, 테스트, 슬롯에 그 줄의 `StepRef`와 `SourceMap`이 있고, 둘은 같은 파일의 같은 줄을 가리킨다.
5. 오류나 풀리지 않음 진단이 있거나 프로필이 없는 계획은 `RunnablePlan`이 될 수 없다.
6. 한계 진단은 `LimitNote`를 가진다. 한계의 이름과 값의 출처를 메시지 글로만 알리지 않는다(HB-12).
7. 기본값으로 채운 것이 없다. 없는 단위, 인자, 묶음은 진단이다. 선언된 기본값은 `Default`라는 출처와 함께만 든다.
8. 계획은 이 크레이트 밖에서 지을 수도 고칠 수도 없다.
9. 사전 점검이 모르는 것(주지 않은 이미지 사실, 어느 팩도 선언하지 않은 드라이버)은 거절로 보인다. 빈 목록이나 통과로 보이지 않는다(6.2절).

## 10. 호출자가 가정하면 안 되는 것

- `SourceMap`이 나중 판의 문서에서도 맞다. 그 스냅샷에서만 맞다(I3).
- 계획이 DUT 프로필, 레지스트리, 문서를 가진다. 갖지 않는다. 엔진은 따로 받는다.
- 돌 수 있는 계획이 장비를 불러도 된다는 허가다. 가드가 선언에서 정한다(계약 21, 29d).
- 돌 수 있는 계획을 벤치에서 돌려도 안전하다. 무장과 관문은 3단계다.
- `below_min`이 가드가 볼 하한 미만의 전부다. 계획은 쓴 값만 보고, 되읽은 값과 슬롯의 값은 실행 때 가드가 본다.
- 정적으로 통과하면 실행 때의 검사도 통과한다. 슬롯의 값, 다시 읽은 설정, 장비의 정격, 장비가 알리는 그룹은 가드와 열기가 본다.
- `PlanValue::Dut`의 값이 다른 프로필에도 맞다. 실행의 프로필의 값이다. 계획은 실행의 프로필마다 짓는다.
- `effective_period`가 엔진이 이룰 주기다. 선언에서 본 추정이다(설계 5장). 기록이 실제로 뽑은 것을 가진다.
- `stimulus_unconfirmed`가 선 자극은 실제로 확인되지 않는다. 선언으로 보장되지 않는다는 뜻이다: 타입의 멤버 없는 그룹은 어느 읽기를 올리는지 적지 않으므로(3.6절) 확인 읽기와 상관없는 표지(`can@1`의 `fd`)도 그 역할의 `needs`에 없으면 깃발을 세운다. 깃발이 서지 않은 자극도 실행에서 확인되는 것은 아니다: 엔진이 관측한 출처로 다시 본다(3.6절의 끝).
- 건너뛴 테스트를 실행의 프로필에 대어 보았다. 보지 않았다.
- `preflight`에 거절이 없으면 벤치가 열리거나 시뮬레이터가 뜬다.
- 사건을 읽는 모델 조건의 거절이 모델 파일의 자리를 가리킨다. 가리키지 않는다: 원천이 없고(`source: None`) `subject`(`역할.읽기`)만 그 조건을 이름 짓는다. 모델 규칙의 파일 범위는 나중 계약의 후보다(4.13.5절, 꾸러미 S2-C 결정 42절의 3).
- `render`의 글을 되읽을 수 있다. 판이 바뀌어도 같다(첫 줄이 판을 말한다).
- 경고가 없으면 문제가 없다. 정적 검사는 선언에서 본 판단이다: 슬롯의 값, 실행 때의 주기, 실패 뒤의 갈래는 보지 않는다(4.13절).
- `complete`의 후보가 실행 때에도 맞다. 레지스트리와 프로필의 그 세대에서만 맞다.
- `Diagnostic::message`의 글. 진단의 같음은 그것을 보지 않는다. `Debug` 출력의 모양.

## 11. 이 단계에 없는 것

2단계의 단계 골격(계획 C-1)이 `NotInThisStage`를 값으로 돌려주는 자리는 이 크레이트에 남지 않았다(부록 A 4.6절의 9). 3단계 계약 25 넓힘의 함수 다섯도 S3-N9p가 구현하여 단계 갈래가 없다(18.7절). S2-N9a가 `build`(프로필이나 파일이 없는 입력), `build_run`, `close_imports`, `complete`의 골격과 `PlanKind::NotInThisStage`, `ImportTarget::NotInThisStage`, `CandidateKind::NotInThisStage`를, S2-N9b가 `preflight`의 골격과 `PreflightKind::NotInThisStage`를 없앴다. 그 표식이 없다는 것은 단계 끝 gate(`-Mode full -StageEnd`)가 `legacy/` 밖의 모든 `.rs` 파일에서 본다(`tools/README.md`). S2-N9b 뒤 `tests/skeleton/`의 시험 하나가 `src/`의 모든 파일(`fixtures/checks.rs` 포함)을 손으로 나열해 같은 것을 보았고, 단계 끝 손질 S2-D3이 그 시험을 지웠다: 표식의 낱말을 글로 적은 그 시험이 단계 끝 gate에 걸리고, gate가 하는 일의 좁은 사본이었다.

정적 검사(4.12절, 4.13절)도 S2-N9b가 채웠다. 아직 열린 것: 편집 영향(OD-37). 코드 명령은 5단계(계약 39)였고, S47-X(S5-N4)가 결합과 사전 점검에 넣었다.

| 없는 것 | 어디서 오나 |
|---|---|
| 편집 영향 | 아직 열려 있다(OD-37) |
| 코드 명령의 실행 | 5단계(계약 39). 이 행이 적던 결합의 `not-supported-yet`과 사전 점검의 `NotSupportedYet`은 뒤에 없어짐(S47-X, S5-N4): 결합은 「5단계 계약 39 · 코드 명령」 절과 4.12절의 `call-output-unavailable`, 사전 점검은 6.2.1절이다 |
| 폼·투영의 앱 소비, 닿는 그룹·설정 검사의 CLI 소비 | 본문은 S3-N9p 완료, 소비는 S3-GW1·S3-GW2·S3-N6·S3-ON |
| 폼 값의 `벤더 고유` 칸을 채우기, 기술 파일을 타입에 대는 검사, 벤더 동작의 결합 | 3단계의 계약 35(S3-C3a d)와 S3-N9d(18.3절의 규칙 7) |

## 12. fixture

### 12.1 데이터 파일

`fixtures/s2/plans/<id>.plan`: 계획 글(5절)을 손으로 쓴 기준이다. 시나리오마다 하나: `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `ex_boot_ecu_a`, `ex_boot_ecu_b`, `demo_fan`, `demo_fan_limit`. `render(plan_<id>())`가 그 파일과 바이트로 같다(`fixtures/README.md` 규칙 8: 두 손의 모양을 일찍 견준다). S2-N9b부터 `render(build(입력))`도 그 파일과 바이트로 같다(13.5절). 정적 검사의 자료 파일(사례, 말뭉치의 `.diag`와 `boot.messages`, 검사 프로필)은 4.13.6절이다.

### 12.2 코드 (`hbs_plan::fixtures`)

cargo 기능 `fixtures` 뒤에 있다. 손으로 만든 값만 돌려준다. `build`, `build_run`, `into_runnable`, `render`, `complete`, 해석기, 복호기를 부르지 않는다. 줄 id와 범위는 `hbs_script::fixtures::line_id`와 `token`으로 시험 파일에서 줄 번호와 글로 찾는다. 선언한 글이 그 줄의 들여쓰기 뒤 내용(뒤 주석은 빼고)이 아니면 fixture 이름을 적은 `panic!`으로 멈춘다.

| 이름 | 돌려주는 것 |
|---|---|
| 1단계 `plan_<id>()`, `runnable_<id>()` | `pass`, `fail_current`, `fail_teardown`, `limit_static`, `foreign_setpoint`, `nothing`, `no_verdict`, `peer_faults`, `sim_lost`의 계획(계약 43의 내용을 넓힌 IR로 쓴 것). `registry_std()`와 `board_a`(`foreign_setpoint`는 `board_a_foreign`). 1단계의 결합이 내는 값이므로 머리는 비고, 값은 `Literal`, `effective_period`는 없다. `runnable_limit_static()`은 없다 |
| 2단계 `plan_<id>()`, `runnable_<id>()` | 위 12.1절의 시나리오마다 계약 25의 결합이 내야 하는 계획. 예제 시나리오는 `hbs_catalog::fixtures::std_registry()`와 `hbs_bench::fixtures::dut_ecu_a()`(`ex_boot_ecu_b`는 `dut_ecu_b()`), demo 시나리오는 `registry_demo()`와 `dut_rig_a()`. `pair`는 `pair_a.hbt`와 `pair_b.hbt`의 실행 하나다(4.11절). `runnable_demo_fan_limit()`은 없다 |
| `TEXT_PLAN_<ID>` | 12.1절의 파일, 박아 넣은 것 |
| `completion_cases() -> Vec<CompletionCase>` | 완성의 기준 표(8절). 경우마다 이름, 시험 파일 글 전체(`String`), 그 파일의 `import`가 가리키는 파일들의 글(줄 차례), 프로필의 절차 파일의 글(있으면), 레지스트리(`CaseRegistry::Std`는 `std_registry()`, `Demo`는 `registry_demo()`), 커서(글의 끝), 프로필(`CaseProfile::None`이나 `EcuA`), 기대하는 `Completion`. 입력의 파일은 시험 파일, 들여온 파일들, 절차 파일의 차례다 |
| `plan_every_form()` | 계획 글의 모든 꼴을 가진 계획. `render`의 시험용이고 원천 위치는 자리표다 |
| 3단계 `form_<사례>()`, `projection_suite()`, `projection_s3_cycle()`, `plan_many_cycles()`와 그 글 | 계약 25 넓힘의 손 값(18.8절): 명령 줄의 폼 값 열, 시험 파일 둘의 투영, 백만 번 도는 반복의 계획 |

- 2단계 계획의 진단: `suite`의 `left-held`(17행 `ign.close`)와 `stimulus-unconfirmed`(23행 `never`, 3.6절. 그 관측자의 깃발도 선다), `stream_faults`의 `stimulus-unconfirmed`(38행 `never`), `demo_fan`의 `stimulus-unconfirmed`(16행 `never`), `demo_fan_limit`의 `limit-exceeded`(5행 `3500rpm`, `limit.fan_speed.max`, `speed`, 3000 rpm, 3500 rpm, `arg:speed`). 나머지는 진단이 없다. 스크립트의 진단은 없다.
- 크레이트 안쪽의 생성자는 `Plan::assemble(PlanParts)`와 `RunnablePlan::assemble(plan)`이다(`pub(crate)`, 기능 `fixtures`일 때만). 받은 부분을 확인 없이 그대로 담는다.
- 계획 1.4절의 프로세스 없는 사례의 계획은 이 계약에 없다(가벼운 절차). 엔진의 구현 꾸러미가 자기 시험으로 짓는다.
- OD-20 (b): 1단계 계획 fixture의 2단계 짝(`needs-hold`, `energize-unset`, 실효 주기)과 정적 검사의 fixture(`check_cases()`, `error_corpus()`, 검사 프로필)는 4.13.6절이다. S2-N9b의 결합에서 옛 다섯은 `build`의 답이 아니고(4.13.4절), 엔진의 1단계 시험이 입력으로 쓰는 1단계 결합의 답으로 남는다(꾸러미 S2-C 결정 42절의 4). 물러남은 그것을 읽는 시험이 없어진 뒤 단계 끝의 정리였고(15절의 84), 2단계 끝에도 그 시험이 읽어 얼린 1단계 기준으로 남는다(꾸러미 S2-C 결정 52절, 4.13.4절).

## 13. 구현 꾸러미와 계약 행이 닫은 것

### 13.1 계약 43 (구현 꾸러미 S1-8)

시험은 통합 시험 대상 하나(`tests/hbs_plan.rs`)의 모듈과 `src/`의 단위 시험이다. 통합 시험은 fixture를 쓰므로 cargo 기능 `fixtures`를 켜고 돈다.

- 시나리오마다 `build(시험 파일의 문서와 스크립트, digest_<id>(), registry_std(), DUT 프로필) == plan_<id>()`. 스크립트는 `hbs_script::parse`로 얻은 것과 손으로 지은 `script_<id>()` 둘 다로 본다(`tests/scenarios/`).
- 결정성: 한 입력으로 두 번 지은 계획이 같고, 같은 바이트를 다시 읽고 선언을 다시 지어 지은 계획도 같다(`tests/scenarios/`, `tests/properties/`).
- `limit_static`이 `20V`의 범위에 노트가 든 `limit-exceeded`를 내고, `set` 노드가 남고, 돌지 않는다. 한계가 넓은 손 지은 프로필로 지으면 진단 없이 돌 수 있다.
- `registry_two_majors()`로 지으면 `uses` 줄이 `type-ambiguous`다. `dut_no_feeds()`로 지으면 `set`의 한계와 `on`의 사전 조건이 `limit-unbound`다(`tests/scenarios/`).
- 4.12절의 1단계 종류마다 그것을 내는 사례가 하나 이상 있다(`tests/cases/`, `tests/kind/`).
- 속성 시험은 1단계 부분집합과 그 둘레의 줄로 지은 파일에서 9절의 보장을 본다(`tests/properties/`, `failure_persistence: None`). `into_runnable`은 `tests/runnable/`, fixture와 다른 손의 모양의 견줌은 `tests/nodes/`, 계약 25의 꼴의 넘김은 `tests/handover/`, 안전 선언의 넘김은 `tests/safe_forms/`가 본다.

### 13.2 계약 25의 골격 (꾸러미 S2-C3 행 h1)

- `tests/plan_texts/`: 2단계 계획 fixture마다 `render`가 `.plan` 파일과 바이트로 같다. 파일의 꼴(첫 줄, LF, 들여쓰기). `plan_every_form()`이 손으로 쓴 글과 같다(노드 종류, 창의 자리, 판정, 값과 값 타입, 역할의 안전, 진단 데이터의 모든 꼴).
- `tests/stage2_fixtures/`: `runnable_<id>()`가 `into_runnable`의 답이다. 모든 부분의 단계 참조와 원천이 같은 파일의 같은 줄이다. 모든 슬롯이 번호대로이고 어느 부분이 부른다. 파일 범위가 테스트를 차례로 덮는다. 역할이 프로필의 역할이고 레지스트리의 타입이며 위치가 프로필의 낱말이다. `step`과 `call`의 경로(3.2절).
- `tests/skeleton/`: 단계 골격의 다섯 자리와 그 답, 소스에서 골격 표식이 선 파일, `listed_profiles`, `with_images`, 계약 25의 종류의 철자와 심각도. 표식이 선 파일을 보던 시험은 단계 끝 손질 S2-D3이 지웠다(11절).
- `tests/completion_table/`: 표의 커서와 패치가 글 안에 있고, 후보가 std 팩의 타입 파일과 `ecu_a`가 선언한 것을 선언 차례로 든다.
- `src/plan.rs`, `src/render.rs`의 단위 시험: 프로필 없는 계획과 다른 파일의 진단의 거절, 주기와 따옴표 글의 글.

### 13.3 S2-N9a와 S2-N9b가 닫은 것

- S2-N9a: 닫았다(13.4절). 시나리오 계획의 진단 가운데 정적 검사의 것(`left-held`, `stimulus-unconfirmed`)과 관측자의 `effective_period`는 S2-N9b가 그 검사와 함께 닫았다: S2-N9a는 노드, 역할, 슬롯, 결합 진단을 견주었다.
- S2-N9b: 닫았다(13.5절). 정적 검사(부록 A 4.6절, `fixtures/s2/checks/`, 그 자료는 4.13.6절), 4.10절의 24가 넘긴 판단(`needs-hold`, `order-on-word`, `effective_period`), 말뭉치의 결합 줄과 `boot.messages`, 넘겨받은 검사, 사전 점검. 골격이 없어졌다. `PlanKind::NotSupportedYet`은 코드 명령에만 남고 시험이 그것을 묶는다. (`PlanKind::NotSupportedYet`은 뒤에 없어짐(S47-X, S5-N4). 그 자리는 `PlanKind::CallOutputUnavailable`이다, 4.12절.)

### 13.4 S2-N9a가 닫은 것

새 시험은 `tests/scenarios/binding/`의 모듈이다(크레이트의 통합 시험 대상은 `tests/hbs_plan.rs` 하나다).

- `binding::scenarios`: 2단계 시나리오 열 개마다 `build`(`pair`는 `build_run`)가 `plan_<id>()`와 같고(해석한 스크립트와 손으로 지은 스크립트 둘 다로) `render`가 `.plan` 글과 같다. 둘 다 정적 검사의 것(실효 주기, `left-held`, `stimulus-unconfirmed`)을 뺀다. 뺀 것이 그 셋뿐이라는 것도 본다.
- `binding::expansion`: `boot`와 `s3_cycle`의 펼친 줄마다 그룹 파일의 줄과 호출 자리의 경로, 한 테스트에서 한 그룹을 두 번 부른 두 단계 참조, `group-recursion`, `import-cycle`, `group-duplicate`, `import`의 답마다의 종류, `MAX_CALL_DEPTH`와 호출 너머의 `MAX_LOOP_DEPTH`(4.10절의 12), `step-in-step`, 그룹 파일의 진단과 `call-has-errors`, 절차와 목록의 프로필, 팩 그룹과 그 범위.
- `binding::values`: `dut-value-missing`(실행의 프로필. 말뭉치 `cycle.hbt`의 `ecu_b`는 D-27 뒤로 `[var]`을 키 단위로 합쳐 `alive_id`를 물려받아 그 진단이 없다는 것), `ref-unknown`, `ref-type`, `let-duplicate`, 선언된 기본값, `path-needs-raw`, 반복 값마다의 한계와 시간, 반복 값의 타입, 반복의 상한 셋, 허용 오차와 그 오류, `unit` 인자와 파생 읽기.
- `binding::classes`: 등급 규칙 `needs-window`, `occurs-needs-event`, `wait-until-event`, `hold-on-event` 마다 사례 하나, 그리고 사건이 창과 `watch`에서, 레벨이 어디서나 묶인다는 것.
- `binding::duts`: `NotApplicable`로 건너뛴 테스트에 노드가 없고 실행의 프로필에 대한 진단이 없다, 건너뛴 테스트의 목록의 프로필 검사, `FeatureMissing`과 `feature-missing`, `dut-profile-unknown`과 `-unreadable`, `boot`가 `ecu_a`와 `ecu_b`에서 오류 없이 돈다, 그룹 멤버의 `group-missing`.
- `binding::runs`: `role-conflict`, 둘째 시험 파일의 진단, `source-mismatch`.
- `binding::closure`: 각본 읽기로 순환(한 번씩 읽기, 서로 가리킴), 읽는 쪽의 답마다의 대상과 그 계획의 진단, `MAX_CLOSURE_FILES`와 자른 자리.
- `binding::completion`: `completion_cases()`의 경우마다 `complete`의 답, 표 밖의 자리, `COMPLETION_ITEMS_MAX`의 자름.
- `binding::properties`: 전체 문법의 줄과 블록으로 지은 파일에서 9절의 보장(panic 없음, 같은 입력과 다시 읽은 바이트의 같은 계획, 스크립트 진단을 그대로 옮김, 범위 차례, 종류마다의 심각도, 돌 수 있음, 모든 부분이 그 줄에, 묶이지 않은 부분이 있는 줄에 부분 없음).
- 넘김으로 고친 시험: `tests/kind`의 `KINDS`(두 종류를 뺌), `tests/cases`의 `always_needs_window`, `empty_window`(결정 29절의 4), 그리고 뒤 계약의 꼴을 박아 둔 사례(`not_supported_yet`, `later_forms_…`, `value_types`의 문자열), `tests/handover`, `tests/safe_forms`, `tests/properties`(새 노드 종류), `tests/skeleton`(골격이 본문이 된 자리), `tests/completion_table`(없앤 갈래). 근거는 S2-N9a의 보고서에 있다.

### 13.5 S2-N9b가 닫은 것

새 시험은 `tests/scenarios/binding/checks/`(정적 검사)와 `tests/preflight/`(사전 점검)이다.

- `tests/checks`: 사례 서른다섯마다 통과 파일은 진단이 없고 돌며, 실패 파일은 `.diag`의 진단(종류, 범위, 심각도, 층, 데이터)을 낸다. 말뭉치 두 파일이 `.diag`를 내고, 줄의 글(D-27 뒤로 아홉 줄, 4.13.3절)이 `boot.messages`의 글이다. 검사 파일, 말뭉치, 코드 명령에서 `not-supported-yet`은 코드 명령에만 선다. (`not-supported-yet`은 뒤에 없어짐(S47-X, S5-N4). 그 시험 `not_supported_yet_is_a_code_command_s_alone`은 지금 `call-output-unavailable`을 본다.)
- `binding::scenarios`: 2단계 시나리오 열 개의 `build`가 `plan_<id>()`와 통째로 같고 `render`가 `.plan` 글과 바이트로 같다. 시나리오마다 정적 검사의 경고가 그 fixture의 것뿐이다.
- `binding::checks`: 실효 주기(창, `watch`, `wait until`, 사건과 창 밖 읽기와 창 안 `let`은 없음), `needs-hold`의 꼴과 그 글의 머무름, `order-on-word`의 자리(확인, 창, 낱말의 슬롯, `in`), `window-too-short`(전형 지연, `T - D`, 같으면 받음, 반복 값), 차례의 검사(파일 범위와 테스트들의 상태, 멈춘 핸들의 `stop`, `attach`, 그룹의 핸들과 상태 쌍, 펼침이 둘이어도 한 번), `energize-unset`의 차례, 실행의 안전 차례, 프로필 없는 `RoleSafe::NotKnown`, `unguarded-not-allowed`.
- `tests/preflight`: `PreflightKind`마다 사례(`CannotSimulate`은 쌍둥이 없는 타입, 항목 없는 멤버, 엔진이 스스로 읽는 확인 읽기, 사건을 읽는 모델 조건), 이미지 다섯 갈래와 경로로 쓴 이미지, 벤치 넷, 풀리지 않은 줄과 코드 명령은 사전 점검에 닿지 않음, 선택.
- 넘김으로 고친 시험(근거는 S2-N9b의 보고서): 1단계 시나리오 시험이 짝(`plan_<id>_s2()`)과 견준다(`tests/scenarios`, `tests/support`의 `built`). 앞선 설정 없는 `main.on`이 `energize-unset`을 받는 사례에 그 경고를 더했다(`tests/cases`, `tests/handover`). 두 속성 시험이 계약 25의 경고를 받는다(`tests/properties`, `binding::properties`). 채움 줄 `main.on`이 `energize-unset`과 `left-held`를 더 받던 S2-N9a의 시험은 그 줄을 안전 동작 `main.off`로 바꿨다(`binding::closure`, `duts`, `expansion`, `runs`, `values`). `binding::classes`의 낱말 순서와 창 안의 범위는 이제 진단이다. `tests/skeleton`(골격 없음, 모든 소스 파일), `tests/selection`(철자 표). `hbs_engine`의 `tests/compare`는 진리값의 순서와 범위를 돌리지 않는다: 계획이 `order-on-word`로 거부한다(그 사례가 따로 있다).
- 범위를 넓혀 고친 것(꾸러미 S2-C 결정 42절의 1, 2):
  - `hbs_script`의 `window-not-attached`의 글이 윗줄의 머리를 넣는다(`src/parse.rs`가 짓는다). 머리는 그 줄의 첫 토큰부터 보내는 것의 이름 끝까지의 글이다: 동작은 `ROLE.VERB`(`ign.close`), `call`은 `call 이름`, `start`는 `start ROLE.STREAM`. 인자, 핸들, 주석은 넣지 않는다(15절의 95). 시험은 `hbs_script`의 `tests/rules`와 이 크레이트의 `tests/checks`(`boot.messages`의 줄과 바이트로 같다)다.
  - `hbs_cli`의 1단계 시나리오 시험의 stderr 기대에 짝의 경고(`needs-hold`, `energize-unset`)를 넣었다(`hbs_cli.md` 10절).
  - `hbs_engine`의 `tests/guard`의 `effect_refused_names_the_effect_class`는 `unguarded` 동작의 계획을 `allow_unguarded`가 그 동작을 든 `board_a`로 짓는다. 엔진에 주는 프로필은 그대로 `board_a`다.

### 13.6 S2-N9c가 닫은 것

꾸러미 S2-C 결정 49절의 1이다: 계획기가 사건 읽기에 건 `always`(창 안 `always uart.line …`, `watch always uart.line …`)를 받고 엔진이 그 계획에 E9의 `ContextMismatch`로 답해(`hbs_engine.md` 3절의 4번, 16.33절의 요청 1) 명령줄이 사실이 아닌 "내부 결함"을 보이던 것을, 계약 25의 정적 검사가 그 줄에서 거부한다. 편집기와 `hbs check`가 그 줄에 진단을 보인다.

- **표면.** `PlanKind::AlwaysOnEvent`(`always-on-event`, error, 층 `binding`, 데이터 없음, 범위는 원천 토큰). 4.12절의 표, 4.4절, 4.10절의 6. `PlanKind`는 `#[non_exhaustive]`가 아니다: 이 크레이트 밖에서 `PlanKind`를 가리는 `match`는 없다(하류는 진단의 `kind` 글을 읽는다).
- **본문.** `src/observe.rs`: 창의 판정 줄(`observer`)과 `watch`(`observation`의 자리 `WatchAlways`)가 원천을 묶은 뒤, 시험을 묶기 전에 등급을 본다. `watch`는 스크립트의 `WatchMode`를 받아 자리를 정한다(`src/head.rs`). 글은 `src/message.rs`의 `always_on_event`이고 `src/bind.rs`의 `report`가 원천의 쓴 글로 짓는다.
- **`for D`.** 사건 읽기의 `expect … for D`는 이미 `hold-on-event`(S2-N9a)다. 바뀐 것이 없고 그 사례에 레벨의 짝이 있다(`binding::classes`의 `a_hold_on_an_event_is_hold_on_event`). `always … for`와 `never … for`는 스크립트의 `hold-not-allowed`다.
- **사례 파일.** 없다: 등급 규칙은 계약 안에서 닫히므로 시험으로 쓴다(4.13절의 머리). 기준 파일(검사 파일, `.plan`, `.diag`, `boot.messages`)은 바뀌지 않았다: 어느 기준 파일의 `always`도 레벨을 읽는다.
- **시험.** `binding::classes`: 창의 세 자리(블록, 동작 아래, `start` 아래)에서 사건의 `always`는 `always-on-event`이고 관측자가 없으며 같은 자리의 레벨 `always`와 사건의 `never`는 묶인다. `watch always`의 사건은 `always-on-event`이고 레벨의 `watch always`와 사건의 `watch never`는 묶인다. 그룹의 줄은 그 줄에 진단을, `call` 줄은 `call-has-errors`를 받고, 글은 아래 표다. `binding::properties`가 이 줄들을 생성한 파일에 넣고 종류의 표에 새 종류를 둔다. `tests/skeleton`의 종류 표.
- **글**(꾸러미 S2-C 결정 37절과 같은 꼴: 설계의 낱말에서 옮겼다. 주도 세션이 받아들였다, 결정 49절 뒤의 S2-N9c 문단). 근거 시험은 `binding::classes`의 `always_on_an_event_names_the_source_and_stands_in_a_group_too`다.

| 종류 | 글 | 낱말이 온 곳 |
|---|---|---|
| `always-on-event` | ``` `<원천>` 읽기는 사건이다. `always`는 레벨에만 쓴다. 사건은 순간이라 구간 내내 참인지 판정할 수 없다. ``` (`<원천>`은 쓴 그대로, 예: `uart.line`. 줄의 글을 얻지 못하는 자리에서는 앞 문장 없이 끝의 마침표도 없는 종류의 글) | 앞 문장은 `needs-window`의 꼴(설계 6.9절 "`uart.line` 읽기는 사건이다", 계약 변경 UXR-L3). "레벨에만 쓴다"는 설계 6.5절의 `wait until`("레벨 조건에만 쓴다")과 이 크레이트의 `wait-until-event`의 글. "구간 내내 참"은 설계 6.6절의 `always C`. "사건은 순간이라 … 판정할 수 없다"는 결정 49절의 1이 이 꾸러미에 준 까닭 |

- **이 크레이트 밖**(본문 2. 꾸러미 S2-C 결정 49절 뒤의 S2-N9c 문단이 범위를 넓혔다). `hbs_engine`의 시험 `tests/stage_two/streams.rs`의 `a_derived_reading_is_not_run_and_always_on_an_event_is_refused_by_the_planner`(옛 이름 `…_does_not_fit`)는 창 안 `always uart.line contains "OK"`에 계획기의 거부를 기대한다: `uart.line`의 범위에 선 `always-on-event` 하나이고 계획은 실행할 수 없다. 같은 시험의 파생 읽기 넷은 그대로다. 엔진의 맞춤(E9의 `ContextMismatch`, `hbs_engine.md` 3절의 4번)은 그대로 엔진의 방어로 남는다: `build`를 거친 계획은 그 꼴을 들지 않는다. `hbs_engine.md`의 16.27절의 16, 16.28절의 요청 2, 16.33절의 3과 그 시험 줄과 요청 1을 이 거부에 맞췄다.
- **완성**(본문 2). 창 안 `always`와 `watch always`의 조건에서 `complete`는 레벨 읽기만 낸다(8절의 "조건의 읽기", 15절의 102). 표에 `levels_in_an_always_of_a_window`를 더했다. `completion_table`의 `an_always_in_a_window_offers_the_levels_only`가 그 경우를 선언과 대 보고, `binding::completion`의 `a_condition_offers_the_readings_its_line_may_read`가 조건의 줄마다(창 안의 `expect`, `never`, `let`, `always`, 테스트의 `watch never`, `watch always`, `expect`, `wait until`) 낸 읽기를 본다.

### 13.7 S3-N9p가 닫은 것

계약 25 넓힘의 다섯 함수 본문을 구현했다. 기존 결합·한계 규칙과 타입 문법을 공유하고, 손 폼 9개와 손 투영 2개에 공개 함수의 답을 견준다. 설정 자리 글 문법은 판정 23절의 3을 따른다. 단계 갈래를 제거했으며 본문과 남은 소비자는 18.7절, 시험은 18.11절, 작은 계약 보강은 18.12절에 적었다.

## 14. 만든 방법

- 계획 fixture는 계획 1.3절의 시나리오 표, 시험 파일의 줄, std 팩의 타입 파일, 예제와 demo의 프로필에서 구조체 리터럴로 썼다. `build`나 해석기를 부르지 않았다. `.plan` 파일은 5절의 문법에서 손으로 썼고, 진단의 바이트 범위는 시험 파일의 바이트에서 셌다.
- 크레이트의 시험 `tests/nodes/`가 1단계 fixture를 다른 손의 모양에 견준다: 계약 15의 `script_<id>()`, 계약 17의 `supply_v1()`, 계약 16의 `DutProfile::limit`. 2단계 fixture는 `tests/stage2_fixtures/`가 계약 22의 문서, 계약 23의 프로필, 계약 24·26의 레지스트리에 견준다.

## 15. 계획의 글자보다 더 정한 것

1~25는 계약 43의 것이다(S1-8의 계약 단위와 구현이 정했고 주도 세션이 확인했다, 꾸러미 S1-C 결정 9절 53, 12절). 26~43은 계약 25의 행 h1이, 44~67은 구현 꾸러미 S2-N9a가, 68~73은 꾸러미 S2-C3의 수정 회차가(17절), 74~84는 행 h2가(4.13.7절에서 옮겼다), 85부터는 구현 꾸러미 S2-N9b가 정했다. 74~94는 주도 세션이 받아들였다(꾸러미 S2-C 결정 42절의 5). 101과 102는 후속 꾸러미 S2-N9c가 정했다(주도 세션이 확인한다).

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `SourceMap::range`는 그 줄의 스크립트 노드 범위(`Node::range`)다 | 계획 3.5절: "back-reference of a node into the document snapshot" |
| 2 | 노드는 줄이 다 묶였을 때만 생긴다. 한계 진단과 경고는 노드를 지우지 않는다. 묶이지 않은 역할의 줄과 노드 없는 동작 아래 줄은 진단을 따로 받지 않는다 | 계획 2.2절: 깨진 줄에는 노드가 없다 |
| 3 | 종류 `role-duplicate`, `role-unknown`을 더했다 | 계획 2.2절의 목록에 없다. OD-27 |
| 4 | 심각도: `unresolved`와 `type-ambiguous`는 `unresolved`, `window-from-send`는 `warning`, 나머지는 `error`. 층은 모두 `binding` | 계획: `unresolved`는 풀리지 않음, `window-from-send`는 경고 |
| 5 | 4.12절 표의 범위. `limit-unbound`와 `arg-missing`은 `ROLE.VERB` 토큰, `window-from-send`는 키워드, 줄 단위 진단은 노드 범위 | 계획: `limit-exceeded`는 `20V` 토큰 등 |
| 6 | `limit-negative`에는 데이터가 없다 | 계획은 데이터를 말하지 않았다 |
| 7 | 진단의 순서: 범위 시작, 같으면 스크립트 먼저 | 계획: 스크립트 진단은 그대로 온다 |
| 8 | `args`는 줄에 쓴 순서, 값은 쓴 그대로. `field`는 쓰지 않았으면 읽기 이름 | 계획 3.5절: "operands already converted to `Value`" |
| 9 | `PlanRole`은 `uses` 순서. 필드가 여럿인 읽기를 필드 없이 쓰면 `field-unknown` | 정한 것이 없다 |
| 10 | 동작 아래가 아닌 `within`, 판정 줄이 없는 `within`(`empty-window`)의 범위와 갈래 | 계획 2.2절의 표 |
| 11 | `Plan`과 `RunnablePlan`은 `Clone`이다. `Plan::into_runnable`의 `Err`는 계획을 그대로 돌려준다 | 계획의 기본 파생 |
| 12 | 계획을 짓는 크레이트 안쪽의 생성자는 `Plan::new`다 | 계획 C-1 |
| 13 | `plan_sim_lost()`와 `runnable_sim_lost()`를 더했다(`pass`와 같다) | 시나리오마다 네 fixture를 두라는 지시 |
| 14 | `runnable_limit_runtime()`이 없다. 엔진 꾸러미는 한계가 넓은 손 지은 DUT 프로필로 `build`한 계획을 쓴다(`hbs_engine.md` 11절) | 계획 1.4절, `decisions.md` 8절, 9절 52와 58 |
| 15 | 사건 fixture의 단계 참조가 계획 fixture의 노드를 가리킨다는 시험은 두 fixture를 함께 보는 `hbs_engine`의 시험(`tests/steps/`)에 둔다 | 계획 5장 규칙 8 |
| 16 | 한 동작 줄의 결합 진단이 생기는 차례: 맨 앞 값, 인자마다 쓴 순서로 `arg-unknown`·`arg-duplicate`·값 진단, 선언 순서로 `arg-missing`, 묶인 인자의 한계 판단, `requires_fresh` 필드의 `limit-unbound` | 4.9절. S1-8 보고의 설계 결정 3, 4 |
| 17 | 견줄 수 없는 한계 값은 그 값의 진단이고 노드가 없다(4.3절). 안전 상태를 낮추지 못하는 타입의 진단은 `uses` 줄의 타입 토큰에 둔다. 타입에 없는 `requires_fresh` 읽기는 `ROLE.VERB`의 `unresolved`이고 노드가 없다 | S1-8 보고의 "계약과 다른 점" 첫 셋 |
| 18 | 시간(`wait`, `within`의 길이): 낱말은 `value-type`, 0 아래이거나 `u64` ns를 넘는 시간은 `value-type`, 0 ns는 받는다 | 4.6절. S1-8 보고의 설계 결정 7 |
| 19 | 동작 아래의 첫 `within`이 지연도 `full`도 없으면 그것이 창이다. 그 밖의 `within`은 `not-supported-yet`이고 그 아래 줄은 묶지 않는다. 길이가 묶이지 않은 `within`은 창이 없다: 동작 노드는 남고 `windows`는 비며, 그 아래 판정 줄은 여전히 묶어 진단을 낸다 | 4.4절. S1-8 보고의 설계 결정 8 |
| 20 | `empty-window`는 `within` 아래에 머무름(`for D`) 없는 타입 있는 `expect`나 `always`가 하나도 없을 때다. 창은 관측 없이 남는다. `window-from-send`는 다 묶인 `always`에만 낸다 | S1-8 보고의 설계 결정 9, 10. S2-N9a가 `empty-window`를 이 크레이트에서 없앴다(4.4절, 4.12절) |
| 21 | 사건 읽기나 폴 주기가 없는 읽기를 조건에 쓰면 1단계의 결합은 그 줄의 `not-supported-yet`이다 | S1-8 보고의 설계 결정 11 |
| 22 | 파일 범위 `setup`·`teardown`과 지원하지 않는 `within` 아래의 줄은 묶지 않고 진단도 내지 않는다 | S1-8 보고의 설계 결정 13 |
| 23 | 줄 번호는 문서에서 그 노드의 `LineId`를 찾아 정한다. 문서에 없는 id의 줄은 부분이 없다. 계약 25는 `source-mismatch`로 이 어긋남을 알린다(4.10절의 11) | S1-8 보고의 설계 결정 15 |
| 24 | 1단계의 결합은 DUT 프로필 역할의 `needs`를 읽지 않고, 낱말 필드의 순서 비교와 범위를 정적으로 막지 않는다. 계약 25의 `group-missing`(OD-30 (a))과 `order-on-word`가 정한다 | 결정 12절 2, 3 |
| 25 | 점이 든 타입 이름의 `uses` 줄은 S2-N4a 뒤로 타입 있는 줄이고, 결합은 그 이름을 레지스트리에서 찾는다(`demo.fan`) | 결정 12절 4. 꾸러미 S2-C 계획 W-4 |
| 26 | 여러 테스트 파일의 실행은 `build_run(&[PlanInput])`이고, 계획은 파일 범위(`FileScope`)를 인자 차례로 가진다. `tests()`는 그 모든 테스트를 차례로 준다. 다른 시험 파일의 진단은 `foreign_diagnostics`에 든다 | 꾸러미 S2-C 계획의 계약 25 "Several test files", OD-66 (a): "The surface is written by row h1" |
| 27 | 팩 그룹을 펼칠 줄은 레지스트리에 없다(`CommandDef`만 있다). 그래서 입력이 그 명령 파일을 `pack_groups`(명령 id → 파일 번호)로 함께 받는다 | 부록 A 4.2절 1번: "`call <pack>.<name>` in the registry snapshot". 계약 26의 레지스트리는 그룹의 줄을 갖지 않는다. 리드에게 요청 |
| 28 | `Listed`는 적재기가 읽지 못한 목록의 프로필을 이름과 이유로 지닌다(`NotLoaded`). 종류 `dut-profile-unreadable` | OD-69 (a): "a listed profile that cannot be read is a diagnostic at the `duts` line with the reason" |
| 29 | `ImportTarget`에 `PathForm`, `Unreadable`, 종류 `import-path`, `import-unreadable` | 결정 23절 10 |
| 30 | 역할의 안전은 `position`과 `RoleSafe`(`Reach`, `Nothing`, `NoneDeclared`)다 | 계획은 위치 있는 타입의 계획 모양을 말하지 않았다(OD-64 (a)는 엔진의 끝 상태표) |
| 31 | `let`은 관측이 아니라 원천(`ObservedSource`)을 가진다. 원천만 쓴 조건은 `PlanTestExpr::Occurs`다 | 부록 A의 `Let { slot, observation }` |
| 32 | 창의 `length`는 `D .. T`의 `T`이고 시간은 쓴 그대로다. 엔진이 ns로 바꾼다 | 부록 A: `length: PlanValue`. 1단계 IR은 ns였다 |
| 33 | 선언된 기본값은 `PlanValue::Default`다. 쓴 인자 뒤에 선언 순서로 온다 | 결정 23절 7: "with their origin" |
| 34 | `$dut.image.<이름>`의 값은 그 항목이 쓴 경로(`Value::Path`)다 | 설계 6.3절, `DutValue::Image`는 이름만 준다 |
| 35 | `stimulus_unconfirmed`의 규칙(3.6절): 창이 붙은 줄이 자극이고, `call`은 펼친 동작 하나라도 확인되지 않으면, 블록·`start`·`watch`는 서지 않는다 | 계획: "unless the DUT role's `needs` guarantee the group that holds the confirming reading" |
| 36 | `left-held`의 범위와 그룹의 상태 쌍(4.13절) | 설계 6.7절: "그룹이 시작한 자원은 그 그룹이 놓아야 한다" |
| 37 | 실효 폴 주기의 "함께 열려 있는 관측자"는 한 줄 아래의 창들과 그 테스트의 `watch`이고, 한 번 읽기에는 없다(3.5절) | OD-32 (a) |
| 38 | 1단계의 결합은 `effective_period`를 내지 않고(`None`), 1단계 fixture도 그렇다 | 계획: 1단계 fixture는 같은 내용으로 다시 쓴다(OD-20 (b)) |
| 39 | `CandidateKind`에 `Reference`(`$name`)를 더했다. 골격의 `NotInThisStage` 후보는 S2-N9a가 없앴다 | 계획의 표면은 `-> Completion`이다. `hbs_script::tokens`의 선례 |
| 40 | 계획 글의 문법(5절), 원천 위치를 쓰지 않는 것, 슬롯을 `$이름#번호`로 쓰는 것 | 부록 A 4.2절 11번: "step references in the record spelling". 원천 위치는 스냅샷에서만 뜻이 있다 |
| 41 | 상한의 값과 이유(`limits.rs`, `MAX_CLOSURE_FILES` 64, `COMPLETION_ITEMS_MAX` 200) | OD-33: 저자가 이유와 함께 정한다 |
| 42 | `PreflightKind`에 `ImageUnreadable`, `DriverNotEnabled`를 더하고 `PlanHasErrors`를 뺐다(`preflight`는 `RunnablePlan`만 받는다) | 부록 A 4.1절의 목록. 계획: 켜지지 않은 팩의 드라이버는 거절 |
| 43 | 맨 앞 매개변수를 선언한 동작(계약 24)의 맨 앞 값은 1단계 결합에서 `not-supported-yet`이다 | 1단계 타입에는 맨 앞 매개변수가 없었다 |
| 44 | `effective_period`, `needs-hold`, `order-on-word`는 S2-N9a가 내지 않는다(4.10절의 24) | 3.5절의 "(S2-N9a 전)"과 부록 A 4.2절의 6. 1단계 fixture와 `tests/cases`, `hbs_engine`의 `tests/compare`가 박아 둔 답(계획 W-1), 12.2절의 "옛 것은 S2-N9b가 물러나게 한다" |
| 45 | 결합을 S2-N9a와 S2-N9b로 나눈 줄: 노드, 역할, 슬롯, 결합 진단과 `stimulus_unconfirmed` 깃발은 S2-N9a, 차례가 있거나 계획 전체를 보는 판단(4.10절의 24)은 S2-N9b | 꾸러미 S2-C 결정 29절의 5 |
| 46 | `MAX_LOOP_DEPTH`는 펼친 계획의 깊이다(4.10절의 12) | 꾸러미 S2-C 결정 31절의 9 |
| 47 | `MAX_CALL_DEPTH`의 셈과 `MAX_PLAN_NODES`의 셈(묶은 줄), 한 그룹의 진단을 한 번만 내는 것, `call-has-errors`의 줄의 노드(4.10절의 13) | 부록 A 4.2절의 2. 진단이 펼침마다 되풀이되면 한 줄의 잘못이 호출 수만큼 보인다 |
| 48 | `id`, `on fail`의 처음 것, `dut-profile-*`와 `feature-missing`의 조건, 건너뛴 테스트의 목록의 검사(4.10절의 14) | 꾸러미 S2-C 행 h2의 4.13.7절 4, OD-28 (a), OD-29 (b) |
| 49 | 이름의 범위와 핸들(4.10절의 15) | 설계 6.4절, 6.7절("파일 setup이 잡은 자원은 파일 범위가 소유한다"), 6.8절 |
| 50 | 반복 값의 타입과 나열한 값마다의 검사(4.10절의 16) | 부록 A 1.2절("every in value has one type"), 4.2절의 3 |
| 51 | 값의 꼴(4.10절의 17) | 설계 6.3절, 6.4절. `hbs_catalog` 16.4절의 `unit`, 파생 읽기 |
| 52 | 프로필 없는 결합에서 위치를 모르는 역할은 `PlanRole`이 없다(4.10절의 18). S2-N9b가 92로 바꿨다 | OD-70 (a). `RoleSafe`에 "모름"이 없다: 주도 세션에 요청. 결정 35절의 3이 "모름" 갈래를 더했다 |
| 53 | 들여오기의 읽기(4.10절의 19) | 설계 6.8절. 결정 23절 10 |
| 54 | 이름의 풀이와 벤더 동작의 `unresolved`(4.10절의 20) | 부록 A 4.2절의 1, 4.9절. 꾸러미 S2-C3 행 h2의 4.13.5절(OD-44 (c)) |
| 55 | 역할 인자의 타입 검사(4.10절의 21) | 설계 6.8절("그룹이 건드리는 역할은 전부 역할 인자다") |
| 56 | 프로필 없는 `$dut.`의 줄(4.10절의 22) | OD-70 (a): 프로필이 있어야 하는 검사는 하지 않는다 |
| 57 | `role-conflict`의 같음과 공유 파일의 진단(4.10절의 23) | OD-66 (a) |
| 58 | `files`가 빈 입력은 아무것도 없는 계획이다(4절) | 범위를 둘 문서가 없다 |
| 59 | `source-mismatch`인 파일은 아무것도 묶지 않는다(4.10절의 11) | 1단계의 15절 23 |
| 60 | 코드 명령(`not-supported-yet`)은 조건과 `let`의 원천 `call …`이다. `call` 줄의 이름이 레지스트리의 멤버 명령이면 `unresolved`다. (`not-supported-yet`은 뒤에 없어짐(S47-X, S5-N4). 원천 `call …`의 출력 하나가 정해지지 않으면 `call-output-unavailable`이다, 4.12절.) | 부록 A 4.9절. 계약 26의 `CommandKind`에 코드 명령이 없다 |
| 61 | 닫힘이 자른 줄과 그 뒤의 줄은 `ImportTarget::Unreadable`(상한을 적은 글)이다(7절) | `ImportTarget`에 "자름"이 없다. `limit()`이 자리를 말한다 |
| 62 | 완성의 줄 머리의 역할: 프로필이 있으면 프로필의 역할(프로필 차례), 없으면 `uses` 줄의 역할, 그룹 안에서는 역할 매개변수. 키워드와 역할이 서는 자리는 15절의 96~98이다(계약 27 행 b) | 8절, 결정 29절의 7 |
| 63 | 완성의 빠진 인자: 필수 인자만, 선언 차례 | 설계 5장의 "빠진 필수 인자" |
| 64 | 완성의 값: 수 뒤면 그 차원의 단위(단위 표 차례), 아니면 열거 낱말(`bool`은 `true`, `false`), `$`로 시작하면 타입이 맞는 `$dut.` 값(프로필 차례)과 그 뒤의 `$name`(15절의 99) | 8절, `completion_cases()` |
| 65 | 완성의 `call` 뒤: 그 파일과 그 `import`의 그룹, 프로필의 절차(`dut.`), 레지스트리의 그룹 명령. `uses` 뒤: 레지스트리의 타입 이름(한 번씩) | 설계 6.10절은 이 자리를 적지 않는다 |
| 66 | `uses` 줄을 넣을 수 없는(`InsertUses`가 거절한) 역할은 후보가 아니다 | 8절: 그 후보는 `InsertUses`의 패치를 지닌다 |
| 67 | `$name`의 완성(`CandidateKind::Reference`)은 15절의 99다(계약 27 행 b가 67의 "아직 내지 않는다"를 대신했다) | 8절 |
| 68 | 확인 읽기의 출처가 기댈 수 있는 그룹은 확인 읽기의 그룹과 타입의 멤버 없는 그룹 모두다. 그 가운데 DUT 역할의 `needs`가 들지 않는 것이 있으면 자극은 확인되지 않는다. 프로필이 없으면 어느 그룹도 보장되지 않는다(3.6절) | 꾸러미 S2-C 결정 39절의 1(`fix.md`의 C1): "a confirm reading whose origin rests on a capability group (the memberless `readback` included) confirms only when the role's `needs` lists that group". 타입 파일은 출처가 어느 그룹에 기대는지 선언하지 않는다(계약 24에 그 키가 없다. 부록 A의 X-6이 바란 선언). 그래서 멤버 없는 그룹은 모두 기댈 수 있는 그룹이다: 이름에서 짐작하지 않는다 |
| 69 | 프로필 없는 결합에서 `stimulus-unconfirmed`는 돌고 `left-held`는 위치를 프로필이 고르고 기본 위치가 없는 타입의 상태 쌍을 보지 않는다(4.13절의 머리) | `fix.md`의 F18. 결정 35절의 3(그런 역할의 안전 위치는 "모름"). 놓는 동작을 모르면 잡는 동작도 모른다 |
| 70 | `role-conflict`의 데이터는 그 역할을 처음 묶은 시험 파일의 다이제스트(`DiagnosticData::File`)다(4.10절의 23, 4.11절) | 결정 39절의 2(`fix.md`의 C2): "`role-conflict` carries the earlier file". 계획 계약 25: "a plan error that names both files". 계획 글은 그 파일의 번호를 쓴다(5절) |
| 71 | `safe-order-unknown`과 `safe-order-incomplete`의 데이터는 `SafeOrder { profile, role }`이다. 4.12절의 머리 문장이 데이터의 규칙 전부다 | 결정 39절의 2(`fix.md`의 C5, 검토 F17): 이름마다, 역할마다 하나인 진단이 `==`로 같지 않고 모르는 이름이 값으로 보인다(정직성 규칙 2) |
| 72 | 파일 범위의 테스트 범위가 계획의 테스트 밖이면 계획 글은 `tests ? <시작>..<끝>`이다. 닫힘의 파일은 저마다 자기 `import` 줄의 답을 지닌다 | `fix.md`의 F15. 정직성 규칙 6: 깨진 불변식을 빈 값으로 보이지 않는다 |
| 73 | 완성 표에 `call` 뒤의 그룹, `uses` 뒤의 타입, `COMPLETION_ITEMS_MAX`의 자름이 있다. `CompletionCase`는 들여온 파일, 절차 파일, 레지스트리를 지니고 글은 `String`이다. 파일의 그룹과 절차의 `help`(그 `about`)는 정해지지 않았다(8절) | `fix.md`의 F14. 15절의 65. 결정 29절의 7과 35절의 4가 넘긴 줄 머리 키워드와 `$name`의 차례는 넣지 않았다 |
| 74 | 설계 5장의 항목 하나가 종류 여럿이면 종류마다 사례 하나다 | 부록 A 4.4절의 "행마다 셋"과 "실패하는 줄 하나만"을 함께 지키려고(행 h2의 1) |
| 75 | `energize-unset`은 동작이 풀린 설정 줄을 노드가 없어도 앞선 설정으로 센다: 그 줄이 설정하려 했다는 것이 보이고, 그 줄의 오류가 이미 계획을 멈춘다. 말뭉치 `boot.hbt` 11행에 이 경고가 없는 까닭이다 | 행 h2의 2. OD-43 (a) |
| 76 | `safe-order-incomplete`의 "전원을 넣는 동작이 있는 타입의 역할"은 그 역할이 쓸 수 있는 동작(기본 동작과 DUT 역할의 `needs`가 든 그룹의 것) 가운데 그 역할에 대한 효과가 `energize`인 것이 있는 역할이다. 그래서 `ecu_a`의 `probe`는 경고를 받지 않는다 | 행 h2의 3. OD-65 (a). 행 h1의 `s2_flash`와 `ex_boot` 계획에 진단이 없는 것과 맞다 |
| 77 | `feature-missing`은 목록의 프로필이 다 적재되었을 때만 서고, 실행의 프로필 때문에 건너뛴 테스트에도 선다 | 행 h2의 4. OD-29 (b) |
| 78 | `attach h`는 멈춘 핸들도 받는다. `stop`과 `attach`의 잘못, `start-duplicate`의 줄은 노드가 없다 | 행 h2의 5 |
| 79 | `window-too-short`는 `within D .. T`의 길이를 T − D로 보고, 같으면 받고, 창마다 하나다 | 행 h2의 6. OD-31, OD-32 |
| 80 | `range-exceeded`, `unguarded-not-allowed`는 노드가 남는다. `group-missing` (c), `ref-*`, `order-on-word`, `path-needs-raw`의 줄은 노드가 없다. `safe-word-*`의 역할은 묶이지 않는다 | 행 h2의 7. 4.7절: 다 묶인 값의 판단은 노드를 지우지 않는다 |
| 81 | 빠진 인자, 그룹 멤버의 범위: `call`은 그룹 이름, `start`는 `ROLE.STREAM`, 읽기는 원천 토큰(4.12절의 `ROLE.VERB`를 그 줄들로 넓힌 것) | 행 h2의 8 |
| 82 | `boot.messages`의 꼴(`hbs_cli.md` 7.3절의 줄, 파일 이름, 두 줄 메시지는 공백 하나로)과 `(6행)`. S2-N9b: 모델 조건이 사건을 읽으면 `CannotSimulate`(`subject`는 `역할.읽기`)이고 원천이 없다 | 행 h2의 9. 결정 31절의 1은 "모델 파일의 범위"를 말했지만 `SimModel`의 조건에는 파일의 범위가 없고 `Refusal::source`는 계획 파일의 자리다. 결정 42절의 3: 2단계에는 이 꼴로 두고, 모델 규칙의 파일 범위는 나중 계약의 후보다(10절의 한계). 종류는 `PreflightKind`에 따로 없어 "시뮬레이션할 수 없음"이다: 세계가 그 모델을 거부한다(`hbs_sim.md` 4.6절, 사건 읽기의 조건은 `UnknownName`) |
| 83 | 말뭉치 `boot.diag`의 6.9절 밖 줄 넷(4.13.3절) | 행 h2의 10. 결정 31절의 2 |
| 84 | 짝은 1단계 fixture의 입력(`registry_std()`)으로 짓고, 바뀌는 다섯만 둔다. S2-N9b: 옛 다섯은 지우지 않았다(엔진의 시험이 입력으로 쓴다. `src/fixtures/`는 이 꾸러미의 범위 밖이다) | 행 h2의 11. 결정 42절의 4: 옛 다섯과 그 `runnable_…`은 엔진의 1단계 시험이 입력으로 쓰는 1단계 결합의 답으로 남는다. 12.2절의 "물러난다"는 그것을 읽는 시험이 없어진 뒤 단계 끝의 정리다 |
| 85 | 실효 주기: 창의 관측자는 한 줄 아래의 창들과 그 테스트의 `watch`의 같은 역할 폴링 레벨 관측자를, `wait until`은 자기와 그 `watch`를, `watch`는 그 테스트의 `watch`와 한 줄이 가장 많이 여는 같은 역할의 관측자를 센다. 창 안의 `let`은 관측자가 아니다 | 3.5절, OD-32 (a): "that can be active together (same window set, plus watches)". `watch`가 무엇과 함께 열리는지는 계획이 적지 않았다: 어느 줄의 창과도 함께 열릴 수 있으므로 가장 많은 줄이다 |
| 86 | 경로로 쓴 이미지와 사실을 주지 않은 이미지는 `ImageUnreadable`이다. 이미지의 거절은 두 대상 모두에 선다 | 6.2절은 이미지를 시뮬레이션 대상의 항목에 적었다. 가드는 사실이 `Present`가 아닌 `load`를 거부한다(`hbs_engine.md` 16.15절의 `region_unreadable`): 같은 판단을 열기 전에 한다. 모르는 것은 통과가 아니다(정직성 규칙 2, 6) |
| 87 | 벤치: 연결이 벤치에 없는 장비를 가리키면 `RoleNotWired`, 어느 선택된 팩도 선언하지 않은 드라이버는 `DriverTypeMismatch`, 켜진 팩은 `PackState::Product`와 `Enabled`. 두 번 연결된 역할은 사전 점검이 아니라 `resolve_wiring`의 문제다 | 6.2절은 이 셋을 말하지 않는다. 선언한 대로만 안다: 선언되지 않은 드라이버는 그 타입을 구현하지 않는다(정직성 규칙 1). 2단계에는 신뢰 기록이 없어 `ProductUnverified`와 `NotEnabled`는 켜진 것이 아니다(`hbs_catalog.md` 23.3절) |
| 88 | 선택: 제목이나 `id`가 `tests`의 하나이고(비면 모두) `tags`의 하나를 지닌(비면 모두) 테스트. 아무 테스트도 이름 짓지 않는 `--test`도 거절이 아니다 | `Selection`의 "빈 목록은 모두를 고른다"와 `hbs_cli.md` 20.3절("무엇을 고르는지는 사전 점검이 정한다"). 둘을 함께 쓴 선택을 합칠지 겹칠지는 계획이 적지 않았다. 결정 42절의 5: `--test`와 `--tag`를 함께 쓰면 둘 다 맞는 테스트를 고른다 |
| 89 | 사전 점검의 멤버 검사는 계획의 모든 줄(모든 파일 범위와 모든 테스트)을 본다: 고르지 않은 테스트의 줄도 | 부분만 시뮬레이션하는 실행은 없다(설계 7장). 결정 42절의 5가 이 읽기를 받아들였다: 고르지 않은 테스트의 줄도 본다 |
| 90 | `needs-hold`의 글이 권하는 머무름은 그 관측자의 실효 주기의 두 배다(`boot.hbt` 17행의 100 ms에서 `for 200 ms`) | 설계 6.9절의 글이 `200 ms`를 쓴다. 두 표본을 보는 가장 짧은 머무름이다. 글은 계약이 아니고(4.9절) `boot.messages`의 줄만 기준이다 |
| 91 | 결합의 글 일곱(`boot.messages`): 종류마다 한 꼴에 줄의 이름과 값을 넣는다. 차원은 설계 6.3절의 표의 낱말, 단위 이름은 제품 단위의 이름(대소문자만 다른 단위가 하나일 때만), 단위 없는 수에 붙이는 단위는 그 차원의 기준 단위(계수 1), 경로 글의 탈출은 `\r`, `\n`(줄바꿈), `\t`(탭), `dut-value-missing`은 그 값을 지닌 검사의 프로필과 `duts` 줄의 이름 수와 줄 번호 | 결정 31절의 3: `boot.messages`가 기준이다. 그 밖의 경우의 글은 계약이 아니다 |
| 92 | 프로필 없는 계획에서 위치를 모르는 역할은 `RoleSafe::NotKnown`(위치 없음)이고 계획 글은 ` safe unknown`이다 | 결정 35절의 3(계약 변경). 15절의 52를 대신한다 |
| 93 | `safe-order-unknown`은 실행의 것이라 첫 시험 파일에 한 번, `safe-order-incomplete`는 그 역할을 처음 묶은 시험 파일에 선다 | 4.11절: 앞 파일의 묶음이 실행의 역할이다. 같은 프로필의 같은 이름을 파일마다 되풀이하지 않는다 |
| 94 | 차례가 있는 검사의 상태: 테스트마다 파일 `setup`이 남긴 상태에서 시작하고, 파일 `teardown`도 그 상태에서 본다. 상태 쌍은 그것을 잡은 범위(테스트나 파일)의 것이고, 그룹이 잡은 쌍은 부르는 범위의 것, 그룹이 `start`한 핸들은 그 펼침의 것이다. 한 쌍을 두 번 잡으면 처음 잡은 줄의 것이다. 안전 동작이 없는 역할(`Nothing`, `NoneDeclared`)의 쌍 동작은 모두 잡는다 | 4.13.1절의 "줄의 차례로, 실패 뒤의 갈래는 보지 않는다"와 행 h1의 판단(파일 범위는 파일 `setup`과 `teardown`). 테스트는 골라서 돌 수 있으므로(6.2절) 앞 테스트가 한 일에 기대지 않는다 |
| 95 | `hbs_script`의 `window-not-attached`의 글이 이름 짓는 윗줄(창의 바로 앞 형제)은 그 줄의 머리다: 첫 토큰부터 보내는 것의 이름 끝까지의 글 그대로. 동작은 `ROLE.VERB`(벤더 동작은 `ROLE.VENDOR.VERB`), `call`은 `call 이름`, `start`는 `start ROLE.STREAM`이고, 인자, 핸들, 줄 끝 주석은 넣지 않는다. 그 밖의 글은 6.9절의 것이다 | 설계 6.9절과 `boot.messages`의 줄은 `ign.close` 하나만 보인다(결정 31절의 3, 42절의 2). 인자를 넣으면 글이 줄 길이만큼 길어지고, `call`과 `start`는 키워드가 있어야 그 줄로 읽힌다. 글은 그 한 줄 밖에서 계약이 아니다(`hbs_script.md` 20절). S2-N9b 본문 2가 정했다 |
| 96 | (계약 27 행 b) 줄 머리의 키워드는 역할 앞이다 | 설계 5장의 범주 차례에 키워드가 없다. 설계 6.10절이 "줄 머리에서는 그 깊이에 쓸 수 있는 키워드와 역할"이라 쓴 차례를 따랐다. 꾸러미 S2-C 결정 29절의 7과 35절의 4가 이 차례를 이 행에 넘겼다 |
| 97 | (계약 27 행 b) "그 깊이에 쓸 수 있는 키워드"는 부모가 받는 줄(`hbs_script.md` 19.1절)에서 그 자리만으로 19.3절이 거절하는 셋(창 밖의 `always`·`never`, `step` 안의 `step`)을 뺀 것이다. 구획 순서(19.2절)는 보지 않는다: 순서가 틀린 줄은 타입을 지키고 `section-order` 하나를 받을 뿐이고, 사용자가 아직 쓰지 않은 아래 줄에 따라 답이 바뀌면 안 된다 | 설계 6.10절. 19.1절은 받지 않는 줄을 `child-not-allowed`로, 19.3절은 늘 오류인 자리를 지적한다. 늘 오류가 될 줄을 권하지 않으려고 둘을 함께 본다 |
| 98 | (계약 27 행 b) 줄 머리의 역할은 부모가 명령 줄을 받는 자리에서만 낸다. 이 행 앞에는 어느 줄 머리에서나 냈다(파일 깊이, 창 안 포함). 1단계 계약의 시험 하나(`tests/skeleton`의 `complete_answers_with_candidates_not_a_stub`: 파일 첫 줄의 머리)가 그 답을 적었고, 이 행이 파일 깊이의 키워드 일곱으로 고쳤다 | 설계 6.10절의 "그 깊이에 쓸 수 있는 … 역할". 그 자리의 명령 줄은 `child-not-allowed`다(19.1절) |
| 99 | (계약 27 행 b) `$name`은 `$dut.` 값 뒤, 선언한 줄의 차례다. 매개변수의 타입은 `group_command`의 정의, `let`의 타입은 원천 읽기의 필드, 반복 변수의 타입은 나열한 글의 값이다. 그 밖(`call`을 읽는 `let`, 참조를 나열한 반복)은 내지 않는다 | 설계 6.10절은 `=` 뒤의 `$` 참조를 한 범주로 적었고, 설계 5장의 차례는 `$dut.` 값으로 끝난다. 그래서 설계 5장이 적은 범주의 차례를 그대로 두고 `$name`을 그 뒤에 두었다. 범위는 4.10절의 15, 맞음은 `ref-type`의 규칙이다. 결합의 `listed_value`는 나열한 `$dut.` 값의 타입도 알지만, 완성은 프로필 없이도 돌아야 해서 글로 쓴 값만 본다 |
| 100 | (계약 27 행 b) 이 판의 완성이 `$name`을 내는 자리는 값 자리(인자의 `=` 뒤, 조건의 비교 뒤)뿐이다. 조건의 왼쪽(`expect $v …`), 시간과 횟수의 자리(`wait`, `within`, `repeat`)의 참조는 내지 않는다 | 지시가 이 행에 준 것은 `$name`의 차례다. 그 자리들은 이 판의 완성이 다른 후보도 내지 않는 자리다(8절) |
| 101 | (S2-N9c) 사건 읽기의 `always`(창 안, `watch always`)는 새 종류 `always-on-event`(error, 데이터 없음)다. 범위는 원천 토큰이고, 원천을 묶은 뒤 시험을 묶기 전에 등급을 본다: 그 줄의 진단은 하나이고 노드가 없다. 사례 파일 없이 시험으로 쓴다(13.6절) | 꾸러미 S2-C 결정 49절의 1: "a static check of contract 25 refuses it in the plan". 이름은 같은 꼴의 `hold-on-event`(사건에 건 `for D`)를 따랐다. 범위와 차례는 같은 등급 규칙 `needs-window`, `wait-until-event`(원천 토큰, 시험 앞)의 꼴이다. `hold-on-event`가 시간 값에 서는 것은 그 줄에서 틀린 것이 `for D`라서다. 심각도는 `hold-on-event`와 같은 error: 결정이 "거부한다"고 했고 `hbs_engine.md` 16절의 E9가 그 꼴을 계획의 오류라 적었다 |
| 102 | (S2-N9c 본문 2) 완성의 조건이 사건 읽기도 내는 자리는 창 안의 `expect`, `never`, `let`과 `watch never`다. `always`, `watch always`, 창 밖의 `expect`와 `let`, `wait until`은 레벨만 낸다. `always`는 자리와 상관없이 레벨만이다: 창 밖의 `always`는 자리만으로 `always-needs-window`이고, 창 안에서도 그 사건은 `always-on-event`다. 창 밖의 `never`(자리만으로 `never-needs-window`)는 바뀌지 않았다: 창의 줄로 보아 사건도 낸다. `watch` 뒤의 낱말이 `always`가 아니면(`never`, 깨진 낱말) 바뀌지 않았다: 사건도 낸다 | 꾸러미 S2-C 결정 49절 뒤의 S2-N9c 문단: "in a window `always` or a `watch always` condition completion offers level readings only (an event candidate would always be refused)". 창 밖의 `always`는 결정이 적지 않았다. 이 행 앞에는 창 밖의 `always`와 `never`도 창의 줄로 보아 사건을 냈다. `always`를 그 읽기에 그대로 두면 창 밖의 `always`만 사건을 내게 되는데, 그 줄을 창 안에 옮기면 그 사건은 언제나 거부된다. 그래서 `always`의 읽기는 자리가 아니라 줄의 키워드로 정했다 |

## 16. 꾸러미 S2-C3 행 j0이 더한 것

꾸러미 S2-C 결정 34절의 5와 9다. 이 크레이트의 결합 본문(S2-N9a)은 고치지 않았다.

- **표면.** `RunnablePlan::selected`, `RunnablePlan::with_selected`(6.1절), `PreflightKind::as_str`(6.3절). `Preflight::selected`의 뜻이 넓어졌다: 건너뛴 테스트도 든다(6.2절).
- **모양 바뀜.** 없다. `RunnablePlan`에 비공개 필드 하나가 더해졌고, `into_runnable`과 fixture의 `RunnablePlan::assemble`이 모든 테스트를 고른다. 그래서 모든 `runnable_<id>()`가 `into_runnable`의 답과 그대로 같다.
- **시험.** `tests/selection/`: 문을 지난 계획은 모든 테스트를 고르고 fixture도 같다, 계획의 차례의 선택이 앞의 것을 바꾸고 빈 선택도 받으며 이미지 사실과 서로를 건드리지 않는다, 차례가 아니거나 둘이거나 계획 밖인 선택은 계획을 그대로 돌려준다, 사전 점검의 종류마다 제 철자다.
- **정한 것**(주도 세션이 확인한다).

| # | 정한 것 | 결정이 말한 것 |
|---|---|---|
| 1 | 고른 테스트는 `RunnablePlan`의 번호 목록이고 `with_selected`가 싣는다. `into_runnable`은 모두를 고른다. 차례가 아닌 목록은 `Err`다 | 결정 34절의 5: "contract 25 gives `RunnablePlan` the selected tests". 행 i1의 요청 5: "`with_images`와 같은 꼴" |
| 2 | `Preflight::selected`에 건너뛴 테스트도 든다. 아무 테스트도 돌지 않는 조건은 "건너뛰지 않은 번호가 없다"이다 | 건너뛰지 않은 것만 들면 엔진이 어느 건너뛴 테스트를 골랐는지 몰라 건너뜀의 범위(S4)를 쓸 수 없다. 6.2절의 앞 글은 건너뛰지 않은 것만 들었다 |
| 3 | 사전 점검의 종류의 철자(6.3절의 표). 거절에는 층이 없고 원천이 없으면 자리가 없다 | 결정 34절의 9: "contracts 25 and 29c give the refused line's diagnostic a layer and kind spelling for preflight and say what stands when a `Refusal` has no source". 결정 39절의 8이 이 꼴(층 없는 거절)을 받아들여 그 항목을 고쳤다. `hbs_schema::Layer`는 닫힌 셋(`syntax`, `structure`, `binding`)이고, 사전 점검의 층을 그 셋의 하나로 쓰면 단계가 섞인다 |

## 17. 꾸러미 S2-C3의 수정 회차가 고친 것

꾸러미 S2-C 결정 39절과 `S2-C3/fix.md`다. 이 계약 쪽의 결함 F11~F18, F30과 계약의 문제 C1(계획 쪽), C2, C5를 닫는다. 정한 것은 15절의 68~73이다.

- **표면.** `hbs_schema::DiagnosticData`에 `SafeOrder { profile, role }`과 `File { input }`(`hbs_schema.md` 14.3절). `fixtures::CaseRegistry`, `CompletionCase`의 `imports`, `procedures`, `registry`와 `text: String`. 모양이 바뀐 공개 타입은 `CompletionCase` 하나이고 그것을 읽는 크레이트는 이 크레이트의 시험뿐이다.
- **본문.** S2-N9a의 결합 셋을 이 회차가 고쳤다: `role-conflict`에 앞 파일(`src/build.rs`), 확인되지 않은 자극의 규칙(`src/action.rs`의 `unconfirmed`, `call`의 창은 `src/expand.rs`가 같은 규칙을 부른다), 닫힘의 구조(`src/closure.rs`: 파일마다 자기 답을 지닌다. 답은 그대로다). 계획 글(`src/render.rs`)은 새 데이터 둘과 `tests ?`를 쓴다.
- **기준 파일.** `fixtures/s2/checks/stimulus_unconfirmed_pass.hbt`(확인되는 자극 `main.on`), `fixtures/s2/plans/suite.plan`(23행 `never`의 깃발과 경고), 계획 fixture `plan_suite()`, `plan_every_form()`(새 데이터의 두 꼴), 검사 사례의 `safe_order_*` 데이터, 완성 표의 세 경우. `.diag` 파일은 데이터를 적지 않으므로 바뀌지 않았다.
- **시험.**
  - `binding::stimulus`: 되읽기 없는 `ign.close`, `needs = ["readback"]`인 역할의 `ign.close`, 그룹에 기대지 않는 `main.on`, 확인 읽기 없는 `uart.send_line`을 프로필과 함께, 프로필 없이 본다(멤버 없는 그룹을 빼는 변이, 역할의 `needs`를 보지 않는 변이를 잡는다).
  - `binding::values`의 `a_temperature_held_against_a_limit_of_another_scale_is_temperature_scales`: 한계가 `K`인 프로필에 `degC` 값을 쓴 줄이 그 값에 `temperature-scales`를 받고 노드가 없다(`TemperatureScales`를 `value-type`으로 내는 변이를 잡는다, F11).
  - `binding::runs`: `role-conflict`의 데이터가 앞 파일이고, 파일 셋이면 바로 앞 파일이 아니라 그 역할을 처음 묶은 파일이다.
  - `binding::completion`과 `tests/completion_table`: 표의 새 세 경우를 `complete`의 답과, 그리고 선언(파일의 `group` 줄, `registry_demo()`의 타입과 그룹 명령)과 견준다(F14).
  - `tests/checks`: 통과 파일의 자극은 확인되고 실패 파일의 것은 아니다. `safe_order_*`의 데이터가 두 프로필이 주는 이름과 같다.
  - `src/render.rs`의 단위 시험: 계획 밖의 테스트 범위는 `tests ?`이고, 계획에 없는 앞 파일은 다이제스트로 쓴다.
- **넘김.**
  - S2-N9b: `safe-order-unknown`과 `safe-order-incomplete`를 낼 때 데이터 `SafeOrder`(4.12절, 검사 사례), `suite` 23행의 `stimulus-unconfirmed`(12.2절), 프로필 없는 `left-held`의 답(4.13절의 머리). 닫았다(13.5절).
  - 기록(계약 29c)과 `hbs check`(계약 50)의 글은 이 크레이트 밖이다: 기록의 `refused`(`fix.md`의 C3)와 `hbs check`의 줄이 새 데이터를 싣는 철자는 그 계약들이 정한다.

## 18. 계약 25 넓힘(3단계): 폼 값, 투영, 닿는 팩 그룹 파일, `settings`·`target` 검사 (꾸러미 S3-C4p)

3단계의 화면(G의 단계 카드, 인자 폼, 다이어그램, 타임라인, 앱의 계획 입력)과 벤치 길의 사전 점검이 계획과 그 입력에서 짓는 값의 계약이다(S3-C 계획 1.2절 표의 "25 넓힘" 행, 4절의 "계약 25 넓힘", views R-4. ADR 0032 B). 같은 규칙을 정적인 쪽과 화면이 함께 읽으므로 규칙은 이 크레이트의 함수 하나이고 부르는 곳이 그것을 부른다(S3-C 계획 T-7). 이 절은 표면, 뜻, 사례 표, 손 값을 정하고 본문은 물결 꾸러미가 쓴다(18.7절). 2절의 표면과 그 파생 trait은 그대로다.

### 18.1 근거

| 이 절의 내용 | 온 곳 |
|---|---|
| 폼은 레지스트리 스키마에서 생성하고, 범위는 DUT 프로필 한계로 좁힌다. 안 적은 선택 인자는 `설정 안 함`이다. 틀린 값은 진단과 함께 칸에 남는다. 팩이 없는 명령에도 폼이 동작한다 | `spec/ux.md` 5절. 설계 10장 표의 "타입 있는 인자 폼" 행 |
| 폼 값의 칸: 매개변수마다 이름, 타입, 단위, 열거 낱말, DUT 프로필 한계로 좁힌 범위와 그 출처, 지금 인자 토큰의 범위와 글, 설정 여부, 벤더 고유 칸 | S3-C 계획 4절 계약 25 넓힘의 (1). views 1.2절 동작 3, 6. G 계획 2절 D-28, OD-42 (a), 8.1절 B-14 |
| 폼의 범위는 정적 한계 검사와 같은 규칙이고, 정격이 들면 `min_from`을 포함한 `hbs_bench::intersect`를 쓴다 | S3-C 계획 T-7, OD-35 (a). `hbs_bench.md` 31.4절. 설계 7장 "가드와 한계"(같은 한계를 계획에서 정적으로도 본다) |
| 선언된 기본값은 쓴 값과 구별되는 출처로 든다. 없는 값을 0이나 기본값으로 채우지 않는다 | 이 문서 3.4절. `quality-rules.md` FB-5. AGENTS 2절의 6 |
| 벤더 동작은 `역할.벤더.동작`으로 쓰고 `벤더 고유`로 표시된다. 그 선언은 기술 파일의 `[verb.<벤더>.<동작>]`이고 적재기가 레지스트리로 옮긴다. 그 전에는 벤더 동작 줄이 풀리지 않는다 | `spec/requirements.md` TYP-11. 설계 3장, 4장. S3-C 계획 OD-76, 8절 B-14. 이 문서 4.10절의 20 |
| 카드와 타임라인: 동작 순서, 대기, 창의 지연·길이·닻, `always`·`never`·`for`, 자원 레인, 접는 상자(`call`, `repeat`, `for each`), 반복 값과 회차, 길이를 계획이 모르는 동작의 모름. 반복은 펼치지 않는다. 계획 값은 측정이 아니다 | `spec/ux.md` 6절. views 1.2절 동작 1, 2. 설계 6.5절, 6.8절. `quality-rules.md` RS-9 |
| 계획 입력에 닿는 팩 그룹 파일: 명령줄과 앱이 같은 함수를 부른다. 규칙은 명령줄의 2단계 적재기의 것이다 | 꾸러미 S2-CG 결정 32절의 2. `hbs_cli.md` 20.4절 A10 행, 20.17절의 3. S3-C Step 0 1.5절 |
| 벤치 장비의 `settings`와 역할의 `target`을 드라이버의 매개변수 스키마에 댄다. 스키마의 `default`가 빠진 설정을 채우고, `default`가 없는 키는 꼭 있어야 하며, 주소의 전송이 `transports`에 없으면 거부한다. 문법은 `hbs_catalog`의 것이다 | 꾸러미 S3-C 판정 6절의 4, 8절의 1, 15절의 6. `hbs_bench.md` 9절, 16.2절, 19절, 20절, 31.8절. 설계 4장 `[[driver]]` |
| 스키마는 코드 드라이버면 매니페스트, 기술 파일 드라이버면 기술 파일에 있다. 검사는 어디서 왔든 같은 값(`ParamSchema`)으로 받는다 | ADR 0032 U(N OD-75 (b)). 설계 4장 |
| 화면과 명령줄의 새 상태 문구를 짓지 않는다. 쓰는 낱말은 `ux.md` 3절의 `설정 안 함`, `제공 안 됨`, `벤더 고유`, `풀리지 않음`, `쓸 수 없음(이유)`다 | AGENTS 2절 끝. S3-C 계획 T-14 |
| 이름, 내부 구조, 오류 갈래, 단계 표지를 둘 오류 열거는 작성자가 정하고 18.9절에 적는다 | S3-C4p 지시서 "계약과 접점"의 "이름", "작은 읽기(T-14)" |

### 18.2 표면

`Name`, `TypeName`, `TypeId`, `Nanos`, `Unit`, `Value`, `ValueType`, `Spanned`, `StepRef`, `SkipReason`, `TreeValue`, `UnitTable`은 `hbs_schema`의 것, `LineId`, `ByteRange`는 `hbs_text`의 것, `Script`는 `hbs_script`의 것, `Registry`, `CommandId`, `CatalogKind`는 `hbs_catalog`의 것, `EffectiveLimit`, `Device`, `Role`, `ParamSchema`는 `hbs_bench`의 것이다. 파생 trait은 2절의 규칙(`Clone, Debug, PartialEq, Eq`)이고, 입력 구조체 둘(`OfferedGroup`, `DriverSchema`)은 `Clone, Copy, Debug`, 오류 열거 둘(`FormError`, `ProjectionError`)과 `Length`, `LengthUnknown`, `Count`, `SchemaPart`는 `Copy`도 있다. `Display`는 없다.

```rust
// 폼 값 (form.rs, 18.3)
pub fn form(input: &PlanInput<'_>, layers: ProcedureLayers<'_>, file: usize, line: LineId)
    -> Result<FormAnswer, FormError>;   // 본문. `layers`는 꾸러미 FX-GEN-W2(18.3)
pub enum FormAnswer { NotACommand, Unresolved { line: LineId, arguments: Vec<WrittenArgument> }, Resolved(Form) }
pub struct Form { pub line: LineId, pub command: FormCommand, pub vendor_specific: bool, pub vendor_sources: Vec<(TypeName, TypeName)>,
    pub fields: Vec<FormField>, pub extra: Vec<WrittenArgument> }
pub enum FormCommand { Action { role: Name, type_id: TypeId, verb: Name, vendor: Option<Name> },
    Call { name: TypeName, origin: CallOrigin }, Start { role: Name, type_id: TypeId, stream: Name } }
pub struct FormField { pub name: Name, pub value_type: ValueType, pub units: Vec<Unit>, pub required: bool,
    pub primary: bool, pub default: Option<Value>, pub range: Option<(Value, Value)>, pub limit: Option<FieldLimit>,
    pub written: Option<WrittenArgument> }
pub enum FieldLimit { Bound(Box<EffectiveLimit>), Unbound { kind: Name }, NoProfile { kind: Name }, AtCall { kind: Name } }
pub struct WrittenArgument { pub name: Option<Spanned<Name>>, pub value: Spanned<String> }
pub enum FormError { FileUnknown { file: usize }, LineUnknown { line: LineId }, SourceMismatch { line: LineId } }

// 투영 (projection.rs, 18.4)
pub fn project(plan: &Plan, file: u32) -> Result<Projection, ProjectionError>;                     // 본문
pub struct Projection { pub file: u32, pub setup: Vec<Projected>, pub teardown: Vec<Projected>, pub tests: Vec<TestProjection> }
pub struct TestProjection { pub test: usize, pub step: StepRef, pub source: SourceMap, pub title: String,
    pub skip: Option<SkipReason>, pub watches: Vec<ProjectedMark>,
    pub setup: Vec<Projected>, pub body: Vec<Projected>, pub teardown: Vec<Projected> }
pub struct Projected { pub step: StepRef, pub source: SourceMap, pub kind: ProjectedKind }
#[non_exhaustive] pub enum ProjectedKind { Action(ProjectedAction), Wait { length: Length },
    WaitUntil { length: Length, timeout: Length }, Check,
    Ask { length: Length }, Operator { length: Length },   // 사람의 줄(FX-ASK1, 길이는 FX-ASK2)
    Let { slot: SlotId }, Start(ProjectedStart),
    Stop { slot: SlotId }, Attach { slot: SlotId }, Window(ProjectedWindow),
    Step { title: Option<String>, parts: Vec<Projected> }, Call(ProjectedCall),
    Repeat { count: Count, parts: Vec<Projected> }, ForEach { slot: SlotId, values: Vec<PlanValue>, parts: Vec<Projected> } }
pub struct ProjectedAction { pub role: Name, pub vendor: Option<Name>, pub verb: Name, pub length: Length, pub windows: Vec<ProjectedWindow> }
pub struct ProjectedStart { pub role: Name, pub stream: Name, pub slot: SlotId, pub lane: Lane, pub windows: Vec<ProjectedWindow> }
pub enum Lane { Stopped(SourceMap), Held }
pub struct ProjectedCall { pub name: TypeName, pub origin: CallOrigin, pub parts: Vec<Projected>, pub windows: Vec<ProjectedWindow> }
pub struct ProjectedWindow { pub step: StepRef, pub source: SourceMap, pub anchor: WindowAnchor, pub delay: Option<Length>,
    pub length: Length, pub full: bool, pub marks: Vec<ProjectedMark> }
pub struct ProjectedMark { pub step: StepRef, pub source: SourceMap, pub mode: MarkMode }
pub enum MarkMode { Expect { hold: Option<Length> }, Always, Never, Let { slot: SlotId } }
pub enum Length { Known(Nanos), Unknown(LengthUnknown) }
pub enum LengthUnknown { Action, Until, Slot(SlotId), Person }   // Person: 꾸러미 FX-ASK2
pub enum Count { Known(u32), Slot(SlotId) }
pub enum ProjectionError { FileUnknown { file: u32 }, InvalidValue { source: SourceMap } }

// 닿는 팩 그룹 파일 (reach.rs, 18.5)
pub fn reached_pack_groups(scripts: &[&Script], registry: &Registry, offered: &[OfferedGroup<'_>])
    -> Result<ReachedGroups, ReachError>;                                                          // 본문
pub struct OfferedGroup<'a> { pub script: &'a Script, pub ids: &'a [CommandId] }
pub struct ReachedGroups { pub files: Vec<usize>, pub groups: Vec<(CommandId, usize)> }
pub enum ReachError { OfferedTwice { id: CommandId } }

// settings·target 검사 (settings.rs, 18.6)
pub fn check_device(device: &Device, schema: Option<&DriverSchema<'_>>, units: &UnitTable) -> Result<DeviceCheck, SettingsError>;   // 본문
pub fn check_target(role: &Role, schema: Option<&DriverSchema<'_>>, units: &UnitTable) -> Result<TableCheck, SettingsError>;        // 본문
pub struct DriverSchema<'a> { pub transports: &'a [Name], pub settings: &'a [ParamSchema], pub target: &'a [ParamSchema] }
pub struct DeviceCheck { pub transport: TransportCheck, pub settings: TableCheck }
pub enum TransportCheck { Offered, NotOffered { transport: Name, offered: Vec<Name> }, NotChecked }
pub enum TableCheck { SchemaNotGiven, Checked { keys: Vec<KeyCheck>, unknown: Vec<UnknownKey> } }
pub struct KeyCheck { pub name: Name, pub state: KeyState }
pub enum KeyState { Written { value: Value, range: ByteRange }, Filled { value: Value },
    Refused { written: TreeValue, refusal: ValueRefusal }, Missing, SchemaFault { part: SchemaPart, kind: CatalogKind } }
pub enum ValueRefusal { Type(CatalogKind), OutOfRange { range: Box<(Value, Value)> }, Incomparable }
pub enum SchemaPart { Type, Range, Default }
pub struct UnknownKey { pub key: String, pub key_range: ByteRange }
pub enum SettingsError { NameTwice { name: Name } }
```

- 네 몫은 저마다 순수 함수 하나(검사는 둘)이고 파일을 읽지 않는다. 입력은 모두 값이다: 문서 스냅샷, 스크립트, 레지스트리, 프로필, 계획, 벤치 장비, 스키마. 시계, 주소, 맵의 차례에 기대지 않는다.
- 하류의 모양은 바뀌지 않는다(W-3 없음): 새 모듈 넷의 타입과 함수를 더했을 뿐이다. 6절의 `Refusal`(사전 점검의 거절)과 이름이 겹치지 않게 값의 거부는 `ValueRefusal`이다.
- `FieldLimit::Bound`와 `ValueRefusal::OutOfRange`는 큰 값을 `Box`에 담는다: 다른 갈래는 이름이나 종류 하나라서 열거의 크기가 가장 큰 갈래를 따르지 않게 한다(clippy `large_enum_variant`).

### 18.3 폼 값 (`form`)

**입력.** 계획 입력 `input`(`build`가 받는 것 그대로), 그 입력의 먼 층 절차 파일 `layers`(`ProcedureLayers`, `build_with`가 받는 것 그대로. 꾸러미 FX-GEN-W2, FX-GEN-W 요청 3: `call dut.<이름>`의 그룹이 먼 층에만 있으면 결합처럼 그 그룹으로 푼다. 그 앞에는 `layers`가 없어 그런 줄이 `Unresolved`였다. 시험: `tests/scenarios/binding/fx_gen_w2`의 `the_form_of_a_call_of_a_farther_layers_group_is_that_group`), 그 파일 번호 `file`(`input.files`의 번호), 그 파일의 문서 스냅샷의 줄 `line`. **답.** 줄 하나의 `FormAnswer`.

**규칙.**

1. **명령 줄.** 동작 줄(`ROLE.VERB`, `ROLE.VENDOR.VERB`), `call` 줄, `start` 줄이 명령 줄이다. 값이 `call`의 출력인 `let` 줄(`let dv = call calc.abs_diff a=$v b=11900mV`)은 그 `call`의 줄이다(꾸러미 CALC-G, 아래 「CALC-G · 계산 명령의 완성과 폼」). 값을 쓴 키워드 줄은 18.3.1의 키워드 폼이다(꾸러미 FX-AUTH). 그 밖의 줄(값이 없는 키워드 줄, 머리 줄, 명령 줄 아래의 인자 줄과 `in` 줄, 빈 줄, 주석 줄)은 `NotACommand`다. 줄은 그 파일의 스냅샷의 `LineId`로 가리킨다: 그 문서의 줄이 아니면 `FormError::LineUnknown`, `file`이 입력의 파일이 아니면 `FormError::FileUnknown`이다.
2. **풀림.** 줄은 그 파일 안에서 결합이 푸는 대로 푼다(4.1절, 4.3절, 4.10절의 1, 20, 21). 결합이 그 명령의 선언(타입의 동작, 타입의 스트림, 그룹의 정의)을 찾으면 `Resolved`이고, 찾지 못하면 `Unresolved`다: 이 파일의 `uses`에 없는 역할(`role-unknown`), `uses` 줄이 묶지 못한 역할(`role-undeclared`, `type-ambiguous` 같은 그 줄의 진단), 타입에 없는 동작이나 스트림(`unresolved`), 어디에도 없는 그룹, 정의가 없는 그룹(`group_command`가 거절한 그룹, 4.10절의 20), 그리고 선언이 없거나 충돌한 벤더 동작 줄(규칙 7). `Unresolved`는 그 줄의 인자 토큰을 줄 차례로 원문 그대로 싣는다(이름 없는 맨 앞 값은 `name`이 없다). 타입, 단위, 범위, 칸을 짓지 않는다. 그래서 "팩이 없는 명령에도 폼이 동작한다(원문 토큰의 글 칸)"(views 1.2절 동작 2)와 "폼 값은 풀린 명령 줄에만 있다"(G OD-42 (a))가 함께 선다.
3. **칸.** 선언된 매개변수마다 칸 하나, 선언 차례다: 동작은 타입의 `Verb::params`, `start`는 `Stream::params`, `call`은 그룹 정의의 `params`(`hbs_catalog::group_command`. 역할 매개변수의 타입은 `ValueType::Role`). 이름, 타입, `required`, `primary`, `default`, `range`는 선언 그대로다. 열거의 낱말은 `ValueType::Enum`의 낱말이고 따로 두지 않는다. `units`는 그 타입이 양이면 레지스트리의 표에서 그 차원의 단위(`Registry::units_of`, 표의 차례)이고, 양이 아니면 비었다.
4. **한계(T-7).** 매개변수가 한계 종류를 선언하면(`Param::limit`) 칸에 `FieldLimit`이 있다. 선언하지 않으면 `None`이다. 묶음은 정적 한계 검사(4.3절, 4.13.1절)와 같은 `DutProfile::limit(역할, 종류)`다.
   - `LimitLookup::Bound(b)`이면 `Bound(EffectiveLimit { kind: b.kind, min: b.min, max: b.max, max_from: Limit, origin: b.origin, min_origin: b.min_origin, min_from: b.min이 있으면 Some(Limit), rating_min: None })`. 정격이 들 자리가 정해지면(18.10절의 1) 그 값은 `hbs_bench::intersect(묶음, nominal, 정격)`의 `Covered` 그대로이고 `max_from`, `min_from`, `rating_min`이 정격을 이름 짓는다(`hbs_bench.md` 31.4절). 3단계의 폼 입력에는 정격이 없다.
   - `Unbound`이나 `NoSuchRole`이면 `Unbound { kind }`(정적 검사의 `limit-unbound`). 실행의 프로필이 없으면(OD-70 (a)) `NoProfile { kind }`: 묶음을 보지 않았다.
   - 그룹 정의 안의 줄에서 역할이 역할 매개변수이면 `AtCall { kind }`: 역할은 부르는 쪽의 것이고 한계는 펼친 줄에서 부르는 자리마다 묶인다(4.10절의 2). 그 칸에 한 묶음을 짓지 않는다.
   - 뜻은 정적 검사의 것이다: 최대 위는 `limit-exceeded`로 거부, 0 아래는 `limit-negative`로 거부, 최소 아래는 허용하고 적는다(`Invoke::below_min`, 화면의 `정격 하한 미만`). 정격이 들면 정격의 최소(`rating_min`) 아래는 거부다(OD-35 (a)). 폼 값은 0을 경계로 짓지 않는다. 뷰는 한계를 다시 견주지 않고 출처(`max_from`, `min_from`, `origin`, `min_origin`, `rating_min`)를 그대로 보인다(G 4.3절의 2).
5. **범위 둘.** 선언된 범위(`range`, 4.13.1절 `range-exceeded`의 규칙)와 한계(`limit`)는 합쳐 한 범위로 만들지 않는다: 둘의 거부와 허용이 다르다(한계의 최소는 권고다).
6. **지금 인자와 설정 여부.** `written`은 그 매개변수에 묶인 인자다: 이름 있는 인자는 그 이름의 첫 인자, 이름 없는 맨 앞 값은 `primary`인 매개변수. 이름 토큰과 값 토큰의 범위와 원문을 싣는다(폼 편집은 그 값 토큰 하나를 바꾼다, `hbs_script::edit`). 쓴 값의 해석(단위, 차원, 범위, 한계)은 계획의 진단이 하고(4.3절, 4.13절) 폼 값은 쓴 글을 고치거나 해석을 싣지 않는다. 쓰지 않았으면 `None`이다: 화면의 `설정 안 함`. 그때 `default`가 있으면 그것이 계획이 보낼 값이고 그 출처는 선언이다(3.4절의 `PlanValue::Default`): 쓴 값과 갈린다. 어느 칸도 채우지 않는 인자(선언에 없는 이름, 같은 이름의 둘째 인자, 맨 앞 매개변수가 없는 곳의 이름 없는 값)는 `extra`에 줄 차례로 남는다. 버리지 않는다.
7. **벤더 고유.** 선택된 레지스트리의 vendor 색인이 그 타입/vendor/action을 선언하고 충돌이 없으면 vendor_specific은 참이며 vendor_sources에 호환 제공자의 팩·드라이버를 모두 담는다(19절). 선언 없음과 충돌은 Unresolved다. 이름이 세 조각이라는 이유만으로 선언을 만들지 않는다. call과 start의 vendor_specific은 거짓이고 출처 목록은 비었다.

**보장.** 어떤 입력에도 panic하지 않고 같은 입력에 같은 답이다. 입력을 바꾸지 않는다. 줄이 쓴 인자는 답에 정확히 한 번씩 든다(칸의 `written`, `extra`, `Unresolved`의 `arguments` 가운데 하나). 칸은 선언 차례이고 선언에 없는 칸이 없다. 단위, 기본값, 범위, 한계를 짓지 않는다: 모두 레지스트리, 그룹의 정의, 프로필에서 온다.

**호출자가 가정하면 안 되는 것.**

- 폼 값이 값을 고친다. 고치지 않는다: 써 넣을 글은 부르는 쪽(G)이 짓고 패치는 `hbs_script::edit`의 것이다.
- 칸의 범위 안의 값은 받아들여진다. 그 판단은 계획의 진단이다: 한계의 최소 아래는 허용되고, 범위 밖과 최대 위는 쓰되 진단을 받는다(views 1.2절 동작 5).
- `written`의 글이 그 타입의 값이다.
- `Bound`의 값이 정격을 품는다. 3단계 입력에는 정격이 없다(규칙 4).
- `vendor_specific`이 3단계에 참일 수 있다(규칙 7).
- 인자 줄을 가리키면 그 명령 줄의 폼이 온다. `NotACommand`다(규칙 1).
- 폼 값이 다음 판의 문서에도 맞다. 그 스냅샷과 그 레지스트리, 프로필의 세대에서만 맞다(I3).

**사례 표.** "손 값"은 18.8절의 `hbs_plan::fixtures` 함수다. 레지스트리는 `std_registry()`(std 팩 0.3.0, 데모 사례만 `registry_demo()`)다. 손 값이 없는 행은 S3-N9p가 시험으로 쓴다.

| # | 줄(파일, 번호) | 프로필 | 답 | 손 값 |
|---|---|---|---|---|
| F1 | `suite.hbt` 7 `main.set voltage=$dut.rail.vbat.nominal limit=2A` | `ecu_a` | `Resolved`, `Action { main, supply@1, set }`. 칸 `voltage`(전압, 단위 `uV mV V kV`, 필수, 한계 `Bound`: 6 V `rail.vbat.min` ~ 16 V `rail.vbat.max`, 둘 다 `Limit`), `limit`(전류, `uA mA A`, 필수, `Bound`: 최대 3 A `rail.vbat.max_current`, 최소 없음). 둘 다 쓴 인자 | `form_suite_set` |
| F2 | F1과 같은 줄 | 없음 | F1과 같고 두 한계가 `NoProfile` | `form_suite_set_without_profile` |
| F3 | `checks/limit_unbound_fail.hbt` 5 `aux.set voltage=12V limit=2A` | `check_roles` | F1의 꼴, 역할 `aux`, 두 한계가 `Unbound` | `form_unbound_set` |
| F4 | `checks/arg_unknown_fail.hbt` 5 `main.set voltage=12V limit=2A slew=1V` | `ecu_a` | F1의 칸(쓴 값 `12V`, `2A`)과 `extra` 하나 `slew=1V` | `form_unknown_argument` |
| F5 | `s2_flash.hbt` 14 `probe.load image=$dut.image.app` | `ecu_a` | `Action { probe, debugger@1, load }`(그룹 `flash`). 칸 `image`(이미지, 필수, 씀), `verify`(참거짓, 선택, 기본값 `true`, 쓰지 않음: `설정 안 함`이고 계획이 보낼 값은 기본값) | `form_flash_load` |
| F6 | `boot.hbt` 22 `probe.reset mode=halt` | `ecu_a` | 칸 `mode`(열거 `halt run`, 필수, 씀) | `form_boot_reset` |
| F7 | `s3_cycle.hbt` 24 `call power_cycle psu=main off_time=$off_time` | `ecu_a` | `Call { power_cycle, File { 0 } }`. 칸 `psu`(`Role(supply)`, 필수), `off_time`(시간, 단위 `ns us ms s min h`, 범위 10 ms ~ 60 s, 필수, 씀 `$off_time`). 한계 없음 | `form_cycle_call` |
| F8 | `s3_cycle.hbt` 20 `start bus.log as trace` | `ecu_a` | `Start { bus, can@1, log }`, 칸 없음 | `form_cycle_start` |
| F9 | `checks/unresolved_fail.hbt` 5 `main.boost voltage=12V limit=2A` | `ecu_a` | `Unresolved`, 인자 `voltage=12V`, `limit=2A` | `form_unresolved_verb` |
| F10 | 18.8절의 글 4번 줄 ign.acme.blink | 선언된 경우 | Resolved, vendor_specific 참, vendor_sources=[(acme.relay8, acme.relay8)], 빈 params 선언이면 칸 없음. 선언 없는 std 레지스트리는 F21대로 Unresolved | form_vendor_action |
| F11 | `suite.hbt` 12 빈 줄, 1 `uses supply main` | `ecu_a` | `NotACommand`. 43 `wait 1 s`는 FX-AUTH부터 키워드 폼이다(18.3.1) | |
| F12 | `file`이 입력에 없음 / 다른 스냅샷의 `LineId` | | `FileUnknown` / `LineUnknown` | |
| F13 | `suite.hbt` 17 `ign.close` | `ecu_a` | `Resolved`, 칸 없음, `extra` 없음 | |
| F14 | `demo/tests/fan.hbt` 13 `call demo.spin_up fan=cooler speed=1200rpm` | `rig_a` | `Call { demo.spin_up, Pack { demo.spin_up@1 } }`. 칸 `fan`(`Role(demo.fan)`, 필수, 씀), `speed`(팩 차원 `demo.rotation`, 범위 0 rpm ~ 5000 rpm, 기본값 1000 rpm, 씀 `1200rpm`) | |
| F15 | `checks/arg_duplicate_fail.hbt` 5 `main.set voltage=12V limit=2A limit=1A` | `ecu_a` | 칸 `limit`의 쓴 인자는 `limit=2A`, `extra`는 `limit=1A` | |
| F16 | `checks/role_undeclared_fail.hbt` 5 `aux.off` | `ecu_a` | `Unresolved`, 인자 없음(`uses` 줄이 역할을 묶지 못했다: `role-undeclared`) | |
| F17 | `commands/power.hbt` 6 `psu.set voltage=$dut.rail.vbat.nominal limit=$limit`(그룹 안) | `ecu_a` | `Resolved`, 두 칸의 한계가 `AtCall` | |
| F18 | `boot.hbt` 8 `call power_up psu=main sw=ign limit=2A` | `ecu_a` | 칸 `psu`, `sw`(역할), `limit`(전류, 기본값 2 A, 씀 `2A`) | |
| F19 | `checks/primary_undeclared_fail.hbt` 5 `main.off 12V` | `ecu_a` | `Resolved`, 칸 없음, `extra` 하나(`name` 없음, `12V`) | |
| F20 | `demo/tests/fan_limit.hbt` 5 `cooler.set_speed speed=3500rpm` | `rig_a` | 칸 `speed`(팩 차원, 단위 `rpm`), 한계 `Bound` 최대 3000 rpm(`limit.fan_speed.max`). 쓴 `3500rpm`은 칸에 남는다(진단은 계획의 `limit-exceeded`) | |
| F21 | F10과 같은 글의 4번 줄, 3단계 | `ecu_a` | `Unresolved`, 인자 없음(결합의 `unresolved`, 범위 `acme.blink`) | |

**근거.** 위 18.1절의 표. 규칙 2와 7의 읽기는 18.9절의 3, 9에 있다.

#### 18.3.1 키워드 줄의 폼 (꾸러미 FX-AUTH, 판정 97, FR-UXA-54)

명령 패널이 키워드 줄의 값을 치지 않고 고치게 하는 폼이다. 같은 `form`이 답하고(공개 표면은 넓히기만 했다), 답은 `Resolved(Form { command: FormCommand::Keyword { keyword }, .. })`다. `keyword`는 `hbs_script::Keyword`이고(`wait until`은 `Wait`, `watch always`·`watch never`는 `Watch`, 사람의 줄은 `Ask`·`Operator`: 꾸러미 FX-ASK2), `vendor_specific`은 거짓, `vendor_sources`는 비었다. 선언이 없으므로 도움말이 없다(작업공간의 `FormAnswer::help`와 `help_error`는 `None`).

1. **칸.** 칸 하나는 줄이 쓴 값 하나다. 칸의 `written`은 그 값의 범위와 원문이고(`name`은 `None`: 키워드 줄에는 이름 토큰이 없다), 폼 편집은 그 범위만 바꾼다(`ReplaceToken`, 18.3의 규칙 6과 같다). 줄이 쓰지 않은 값은 칸이 없다: 키워드 줄에는 더할 인자가 없다. 모든 칸은 `required` 참, `primary` 거짓, `default`·`limit` 없음이다.
2. **줄마다의 칸.** 이름은 폼의 것이다(화면의 이름은 뷰의 표, `hbs_view_command.md` 4.1).

   | 줄 | 칸(차례) | 타입 |
   |---|---|---|
   | `within [D ..] T` | `delay`(D를 쓴 때), `length` | 엔진의 시간 |
   | `wait D` | `duration` | 엔진의 시간 |
   | `wait until C timeout D` | C의 비교 값, `timeout` | 비교 값은 규칙 3, `timeout`은 엔진의 시간 |
   | `expect`·`always`·`never C [for D]` | C의 비교 값, `hold`(D를 쓴 때) | 같다 |
   | `watch always`·`watch never C` | C의 비교 값 | 규칙 3 |
   | `repeat N` | `count` | `Int`, 범위 `0 ..= MAX_REPEAT`(4.10의 3, `repeat-limit`의 상한) |
   | `test TITLE`, `step TITLE` | `title` | `Text`. 줄 끝까지 쓴 제목 그대로(`#`도 제목이다). 제목이 없는 `step`은 칸이 없다 |
   | `ask TEXT`, `operator TEXT` | `question`(`ask`), `instruction`(`operator`) | `Text`. 줄의 값 토큰 하나 그대로(따옴표 글이면 따옴표까지, `$` 이름이면 그 이름), 범위 없음. 꾸러미 FX-ASK2 |

   엔진의 시간은 `Quantity(Duration)`이고 `units`는 레지스트리의 시간 단위다. 계획이 그 값을 읽는 규칙(`Quantity::to_nanos`: ns의 정수배이고 0 아래가 아니다)은 뷰가 같은 함수로 본다.
3. **비교 값.** `OP value`는 `value`, `in low .. high`는 `low`와 `high`, `contains`는 `value`, `matches`는 `pattern`이다. 원천이 `ROLE.READING[.FIELD]`이고 역할의 타입이 그 읽기와 칸(쓴 칸, 없으면 기본 칸, 없으면 하나뿐인 칸)을 선언하면 `OP`와 `in`의 값은 그 칸의 타입으로 짓는다(양이면 `units`도). 그 밖에는 타입을 짓지 않고 `extra`에 원문 그대로 남는다: `call`·`$` 원천, 선언에 없는 읽기나 칸, 파생 읽기, 허용 오차를 쓴 값(`5 V +- 0.1 V`), `contains`와 `matches`의 값. 그때 `WrittenArgument::name`은 폼의 이름이고 그 범위는 값의 범위다(줄에 이름 토큰이 없다).
4. **보장.** 18.3의 보장과 같다. 칸의 범위 밖 바이트는 그 칸의 편집이 바꾸지 않는다(속성 시험 `keyword_form::replacing_a_value_of_the_form_changes_only_its_bytes`).

### 18.4 투영 (`project`)

**입력.** `build`나 `build_run`이 낸 계획과 시험 파일의 번호 `file`(`FileScope::file`). **답.** 그 파일 범위의 `Projection`.

**규칙.**

1. **범위.** `file`이 계획의 파일 범위의 번호가 아니면(들여온 파일, 절차 파일, 팩 그룹 파일, 없는 번호) `ProjectionError::FileUnknown`이다. 답은 그 파일의 파일 `setup`과 `teardown`, 그리고 그 범위의 테스트를 계획의 차례로 든다(`test`는 `Plan::tests`의 번호).
2. **테스트.** `step`, `source`, `title`, `skip`은 `PlanTest`의 것이다. 건너뛴 테스트에는 부분이 없고(계획에 노드가 없다, 4.10절의 7) `skip`이 이유를 말한다: 빈 카드로 보이지 않는다. `watches`는 머리의 `watch` 줄마다 표식 하나(`Always`나 `Never`)다.
3. **부분.** 노드마다 부분 하나, 노드의 `step`과 `source` 그대로, 노드의 차례다.

   | 노드 | 부분 |
   |---|---|
   | `Invoke` | `Action`: 역할, 벤더 이름, 동작, 창들. 길이는 언제나 `Unknown(Action)` |
   | `Wait { duration }` | `Wait { length }` |
   | `WaitUntil { timeout }` | `WaitUntil { length: Unknown(Until), timeout }` |
   | `Check` | `Check` |
   | `Let { slot }` | `Let { slot }` |
   | `Start` | `Start`: 역할, 스트림, 핸들, 레인(규칙 6), 창들 |
   | `Stop`, `Attach` | 같은 핸들 |
   | `Window`(블록 자리) | `Window` |
   | `Step` | `Step`: 제목, 안의 부분 |
   | `Call` | `Call`: 이름, 원천, 펼친 줄의 부분, 호출 줄 아래의 창들 |
   | `Repeat { count }` | `Repeat`: 회차, 몸의 부분 한 번 |
   | `ForEach { slot, values }` | `ForEach`: 변수, 값들(쓴 차례, 계획의 값 그대로), 몸의 부분 한 번 |

4. **길이와 회차.** 시간 값(`PlanValue::Literal`이나 `Dut`의 양)은 `Known(ns)`(`Quantity::to_nanos`. `build`가 ns의 정수배인지 본다, 4.6절)이고, 슬롯이면 `Unknown(Slot)`이다: 실행이 준다. 동작의 길이는 계획이 모른다(장비가 걸리는 시간): 언제나 `Unknown(Action)`이고 0이 아니다(FB-5). 타입이 선언한 `timing`과 `typical`(`hbs_catalog.md` 16.4절)은 선언이지 계획의 길이가 아니라서 길이로 바꾸지 않고 투영에 싣지도 않는다(18.10절의 2). `wait until`은 조건이 서면 끝나므로 자기 길이가 `Unknown(Until)`이고 `timeout`이 그 위 끝이다. 사람의 줄(`ask`, `operator`)은 사람이 답하면 끝나므로 길이가 `Unknown(Person)`이다(꾸러미 FX-ASK2): 엔진의 답 시간 한계는 실행의 것이라 투영에 싣지 않는다. `repeat`의 회차는 정수 값이면 `Known`(0 ~ `MAX_REPEAT`, 4.10절의 3), 슬롯이면 `Slot`이다. 상자(`step`, `call`, `repeat`, `for each`)와 테스트에는 합친 길이가 없다: 안에 길이를 모르는 동작이 있으면 합이 그것을 숨긴다.
5. **창과 표식.** `PlanWindow`마다 `ProjectedWindow` 하나: 닻, 지연(`D .. T`의 D), 길이(T), `full`은 계획의 것이다. 표식은 창의 줄 차례다: `expect`는 `Expect { hold }`(`for D`의 D), `always`는 `Always`, `never`는 `Never`, 창 안의 `let`은 `Let { slot }`. 판정 구간을 셈하지 않는다(엔진이 한다, 4.10절의 5).
6. **레인.** `start … as h`의 레인은 그 범위의 차례(4.13절의 차례가 있는 검사의 차례: 파일 범위는 파일 `setup` 다음 파일 `teardown`, 테스트는 그 `setup`, 본문, `teardown`)에서 그 `start` 뒤에 `h`를 닫는 첫 `stop h` 줄에서 끝난다(`Stopped(그 줄의 원천)`). 그런 줄이 없으면 `Held`: 범위 끝까지이고 엔진이 놓는다(`엔진이 해제`). 실패 뒤의 갈래는 보지 않는다. 반복의 몸은 한 번 지난다.
7. **펼치지 않음.** 반복은 노드 하나이고 몸이 한 번이다. 답의 크기는 계획의 노드 수(`MAX_PLAN_NODES` 아래)에 비례하고 회차에 비례하지 않는다(RS-9). 반복 값과 회차의 실행 중 위치(`37/1000`)는 실행의 것이다(진행 사건, 계약 33c).
8. **계획 값.** 투영은 계획의 위치이고 측정이 아니다(`ux.md` 6절). 시계 이름도 실행 시각도 없다.

**보장.** panic하지 않고 같은 계획에 같은 답이다. 그 파일 범위의 모든 노드, 창, 판정 줄, 창 안의 `let`, `watch`가 정확히 한 번 부분이나 표식이 되고, 그 단계 참조와 원천은 노드의 것이다. 0인 길이를 지어내지 않는다.

**호출자가 가정하면 안 되는 것.** 카드의 길이가 측정이다. 투영이 지금 판의 문서의 것이다(그 계획이 지어진 스냅샷의 것이다, I3). `Known`이 아닌 동작의 길이를 0이나 `typical`로 그려도 된다. 부분의 차례가 실행의 차례 전부다(실패 뒤의 갈래, `on fail continue`, 반복의 회차는 실행의 것이다). 레인의 끝이 실행에서도 그 줄이다.

**사례 표.**

| # | 계획 | 파일 | 답 | 손 값 |
|---|---|---|---|---|
| P1 | `plan_suite()`(`suite.hbt`, `ecu_a`) | 0 | 파일 `setup`(`main.set`, `main.on`), `teardown`(`main.off`). 첫 테스트: `let`, `ign.close`와 창 둘(동작 닻 `3 s`의 `expect`·`let`, 지연 `200 ms` 길이 `1 s` `full`의 `expect … for 200 ms`·`never`), `wait until`(timeout 2 s), 블록 자리 창(`500 ms`, `always`), `expect`, `repeat 3`(몸 둘). 둘째 테스트: `watch never`, `step` 카드 둘(`wait until`, `ign.close`·`wait 1 s`·`expect`), `teardown`의 `ign.open`. 셋째 테스트: `skip: NotApplicable`, 부분 없음 | `projection_suite` |
| P2 | `plan_s3_cycle()`(`s3_cycle.hbt`, `ecu_a`) | 0 | `setup`의 `start bus.log as trace`의 레인이 `teardown`의 `stop trace`(29행)에서 끝남. `for each`(값 `100 ms`, `1 s`, `5 s`) 안의 `step` 카드 안의 `call power_cycle`(펼친 줄 `psu.off`, `wait $off_time`의 `Unknown(Slot(1))`, `psu.on`, 역할은 `main`), 호출 닻 창 `500 ms`의 `expect` | `projection_s3_cycle` |
| P3 | `plan_ex_boot_ecu_a()` | 1(`power.hbt`) | `FileUnknown { file: 1 }` | |
| P4 | `plan_pair()`(시험 파일 둘) | 0, 1 | 파일마다 그 파일의 테스트만 | |
| P5 | `stop`이 없는 `start` | | `Lane::Held` | |
| P6 | `plan_many_cycles()` | 0 | `main.set`, `Repeat { Known(1000000) }`의 몸 셋 한 번 | |
| P7 | `plan_s2_flash()` | 0 | `step`의 `probe.load`, `probe.go`(길이 `Unknown(Action)`), `wait until`(`Unknown(Until)`, 5 s) | |

### 18.5 닿는 팩 그룹 파일 (`reached_pack_groups`)

**입력.** `scripts`: 한 시험 파일의 계획 입력에서 팩 그룹 파일이 아닌 파일의 스크립트를 이 차례로(시험 파일, 그 닫힘의 파일들, 실행의 프로필의 절차 파일). `registry`. `offered`: 부르는 쪽이 줄 수 있는 팩 그룹 명령 파일마다 그 스크립트와 그 파일에 줄이 있는 그룹 명령의 id들(명령줄은 레지스트리 조각의 `GroupFilePart`에서, 앱은 그 스냅샷에서 짓는다). **답.** 닿은 파일과 그룹 명령. 부르는 쪽은 `files`의 파일을 계획 입력의 `files`에 넣고 `groups`의 번호를 그 자리로 바꿔 `pack_groups`에 준다.

**규칙**(`hbs_cli.md` 20.17절의 3, S3-C Step 0 1.5절의 `reach`·`called`와 같다).

1. 파일마다 `call` 줄의 이름을 줄 차례로(마디의 앞 차례, 아래 줄 포함) 본다. 파일은 `scripts`의 차례, 그다음 닿은 명령 파일을 닿은 차례로 본다.
2. 한 조각 이름(`power_up`: 그 파일의 이름 공간)과 `dut.<이름>`(절차 파일)은 건너뛴다.
3. 이름이 레지스트리의 명령 하나로 풀리고(`Registry::command`의 `Found`) 그 종류가 `Group`이면 그 명령이다. 아니면(없음, 둘 이상, 멤버 명령) 아무것에도 닿지 않는다(계획이 `unresolved`를 말한다, 4.10절의 20).
4. 그 명령의 id를 주는 파일이 `offered`에 없으면 닿지 않는다(계획이 `unresolved`를 말한다).
5. 그룹 명령은 한 번씩, 처음 이름 지은 차례로 `groups`에 든다. 파일은 한 번씩, 처음 닿은 차례로 `files`에 들고, 닿은 파일의 `call` 줄도 따라간다(규칙 1). 서로 부르는 그룹은 한 번씩 닿고 끝난다.
6. `offered`의 두 파일이 같은 id를 주면 `ReachError::OfferedTwice { id }`다(파일의 차례, id의 차례에서 처음 것). 어느 파일이 그 그룹을 가졌는지 고르지 않는다(FB-8). 명령줄의 적재기는 id마다 파일 하나를 지으므로 그 입력의 답은 2단계와 같다.

**보장.** panic하지 않고 같은 입력에 같은 답이다. 입력을 바꾸지 않는다. `files`의 파일은 모두 어느 `groups` 항목의 파일이고, `groups`의 id는 저마다 그 파일이 준 id다. 닿지 않은 파일은 답에 없다.

**호출자가 가정하면 안 되는 것.** 닿은 그룹이 오류 없이 펼쳐진다(결합이 본다). 레지스트리의 모든 그룹 파일이 계획 입력에 든다(2단계 앱의 한계였다, `hbs_workspace.md` 27.40절). 답의 차례가 `offered`의 차례다.

**사례 표.** R2의 답이 `hbs_cli`의 시험 `a_plan_input_holds_the_command_files_its_calls_reach_and_no_other`(`crates/hbs_cli/src/loader_cases.rs`)의 기대와 같다: S3-N6이 `hbs_cli`의 고르기를 이 함수로 바꾸어도 그 기대는 그대로다.

| # | 입력 | 답 |
|---|---|---|
| R1 | 시험 파일에 `call` 줄 없음, `offered`에 팩 `chain`의 세 파일(`outer`가 `call chain.inner`, `inner`, `other`) | `files` 없음, `groups` 없음 |
| R2 | 시험 파일에 `call chain.outer` 두 줄, R1의 `offered` | `files` = `[outer, inner]`, `groups` = `[(chain.outer@1, outer), (chain.inner@1, inner)]`. `other`는 닿지 않고 `outer`는 한 번 |
| R3 | `call power_up`(한 조각), `call dut.reset` | 닿지 않음 |
| R4 | 레지스트리에 없는 `call acme.nothing` | 닿지 않음 |
| R5 | 멤버 명령의 이름을 `call`로 | 닿지 않음 |
| R6 | 레지스트리에 있는 그룹, 그 id를 주는 파일이 `offered`에 없음 | 닿지 않음 |
| R7 | 한 파일이 그룹 명령 둘의 id를 주고 시험 파일이 둘을 부름 | 파일 하나, `groups` 둘(이름 지은 차례) |
| R8 | 서로 부르는 그룹 둘 | 둘 다 한 번씩, 처음 이름 지은 차례 |
| R9 | 닫힘의 파일과 절차 파일이 부름 | 시험 파일의 것, 닫힘의 것, 절차 파일의 것의 차례 |
| R10 | 두 파일이 같은 id를 줌 | `OfferedTwice { id }` |

### 18.6 `settings`·`target` 검사 (`check_device`, `check_target`)

**입력.** 벤치 장비 `Device`(주소, `settings`) 또는 DUT 프로필의 역할 `Role`(`target`), 그 드라이버(벤치의 `driver`가 이름 지은 드라이버. 역할이면 그 역할이 배선된 장비의 드라이버)의 스키마 `DriverSchema`나 `None`(부르는 쪽이 그 스키마를 받지 못함), 값을 읽을 단위 표(레지스트리의 표). **답.** `DeviceCheck`나 `TableCheck`. 무엇을 거부할지는 부르는 쪽(벤치 길의 사전 점검, S3-N6과 S3-ON, 꾸러미 S3-C 판정 8절의 1)이 이 값으로 정한다.

**규칙**(꾸러미 S3-C 판정 6절의 4).

1. **스키마를 받지 못함.** `schema`가 `None`이면 전송은 `NotChecked`, 표는 `SchemaNotGiven`이다. 통과가 아니다(AGENTS 2절의 6): 부르는 쪽은 거부한다.
2. **전송.** 장비 주소의 전송 낱말(`Device::address`의 `Address::transport`)이 `schema.transports`에 있으면(이름이 같으면) `Offered`, 없으면 `NotOffered { transport, offered }`(드라이버가 선언한 목록 그대로)다. 장비에 주소가 없으면(벤치의 두 층 모두 쓰지 않음, ADR 0057, 꾸러미 LB-N) 볼 전송이 없어 `NotChecked`다: 통과가 아니고, 부르는 쪽(`hbs_cli`)은 그런 장비를 열기 전에 `쓸 수 없음(주소 없음)`으로 거부한다. `transports`가 비었으면 모든 주소가 `NotOffered`다(판정의 글자대로, 18.10절의 4). 주소의 꼴과 정규형은 `hbs_bench::TransportAddress::read`(`hbs_bench.md` 31.2절)가 따로 본다.
3. **스키마 목록.** 한 목록(`settings`나 `target`)에 같은 이름이 둘이면 `SettingsError::NameTwice { name }`이다(고르지 않는다, FB-8). 목록의 항목마다 키 하나를 목록의 차례로 본다(`KeyCheck`).
4. **스키마의 글.** 항목의 `type`, `range`, `default`는 `hbs_catalog`의 문법으로 읽는다(`hbs_catalog.md` 27절): `read_type_word(type, 단위 표)`, `read_typed_range(range, 타입, 단위 표)`, `read_setting_value(글로 쓴 default, 타입, 단위 표)`. 이 차례로 처음 읽히지 않는 것이 그 키의 `SchemaFault { part, kind }`이고 그 키는 보지 않는다. 같은 문법을 이 크레이트에 다시 쓰지 않는다(AGENTS 10절).
5. **값.** 표에 그 키가 있으면 그 값을 `read_setting_value(값, 타입, 단위 표)`로 읽는다. 읽히지 않으면 `Refused { written: 쓴 값 그대로, refusal: Type(kind) }`다. 읽혔고 범위가 있는데 그 밖이면(두 끝은 안. 견주는 규칙은 4.13.1절 `range-exceeded`의 것이고, 두 끝과 모두 견줄 수 있어야 범위 안팎을 판정한다) `Refused { …, OutOfRange { low, high } }`다. 어느 끝과든 견줄 수 없으면 `Refused { …, Incomparable }`다. 범위 안이거나 범위가 없으면 `Written { value, range: 쓴 값의 범위 }`다. (`OutOfRange`의 `range`는 스키마의 범위 `(아래, 위)`다.) 값을 고치거나 깎거나 버리지 않는다(HB-12, `ux.md` 5절).
6. **빠진 키.** 표에 그 키가 없으면(표가 없는 것도 같다) `default`가 있으면 `Filled { value }`(채운 값, 쓴 값이 아니다), 없으면 `Missing`(그 키는 꼭 있어야 한다). 범위가 있고 기본값이 그 밖이면(4.13.1절 `range-exceeded`의 견줌) 그 키는 `SchemaFault { part: Default, kind: value-type }`이고 채우지 않는다(FR-FNA-23, 19.3절: 범위 밖 기본값은 거부한다. 기술 파일의 매개변수와 같다). 이 판단은 표에 키가 있든 없든 스키마의 판단이다.
7. **모르는 키.** 표의 키 가운데 스키마에 없는 것은 `UnknownKey`(표의 차례, 키와 그 범위)다.
8. **통과.** 이 검사는 통과의 깃발을 따로 짓지 않는다. 받아들일 수 있는 것은 전송이 `Offered`이고 모든 키가 `Written`이나 `Filled`이며 모르는 키가 없을 때뿐이다. 그 밖은 모두 이유를 지닌 값이다.
9. **배선과 스키마 검사의 경계.** 키마다 이유와 쓴 값을 지닌 이 검사의 답이 스키마의 거부이고, `resolve_wiring`은 스키마를 보지 않는다(`hbs_bench.md` 20절). 같은 거부를 두 곳에서 내지 않는다. 쓰이지 않던 배선 오류 갈래는 S3-C3a d가 없앴다(꾸러미 S3-C 판정 9절의 R5, 10절의 K4, 15절의 6).

**보장.** panic하지 않고 같은 입력에 같은 답이다. 입력을 바꾸지 않는다. 스키마의 모든 키와 표의 모든 키가 답에 정확히 한 번 든다(`keys`나 `unknown`). 거부된 값은 쓴 그대로 남는다. 채운 값과 쓴 값은 다른 갈래다.

**호출자가 가정하면 안 되는 것.** `Checked`가 통과다(규칙 8). 설정 문법이 타입 파일의 글 꼴을 요구한다: 설정 자리의 `text`는 TOML 문자열 내용 그대로다(`hbs_catalog.md` 27절, 판정 23절의 3). 검사를 지나면 장비가 열린다(전송별 설정 값과 여는 일은 계약 32c다). 시뮬레이션 세션이 `target`을 읽는다(읽지 않는다, `hbs_bench.md` 16.2절).

**사례 표.** 스키마는 `이름 = { type, range, default }`로 적는다.

| # | 스키마 | 쓴 표 | 답 |
|---|---|---|---|
| S1 | `baud = { type = "int", range = "1 .. 115200" }` | `baud = 9600` | `Written { Int(9600) }` |
| S2 | `dtr = { type = "bool", default = "false" }` | (없음) | `Filled { Bool(false) }`. 쓴 값이 아니다 |
| S3 | `baud = { type = "int" }` | (없음) | `Missing` |
| S4 | `baud = { type = "int" }` | `baud = 9600`, `parity = "none"` | `baud`는 `Written`, `UnknownKey { parity }` |
| S5 | `baud = { type = "int" }` | `baud = "fast"` | `Refused { written: "fast", Type(value-type) }` |
| S6 | S1의 스키마 | `baud = 0` | `Refused { written: 0, OutOfRange { range: (1, 115200) } }` |
| S7 | `speed = { type = "frequency" }`(target) | `speed = "4 MHz"` | `Written { 4 MHz }` |
| S8 | S7의 스키마 | `speed = "4"` | `Refused { Type(unit-missing) }` |
| S9 | `transports = ["serial"]` | 주소 `tcp:192.0.2.10:5555` | `NotOffered { tcp, [serial] }` |
| S10 | `transports = []` | 주소 `serial:usb=FFFF:0001:EXAMPLE0001`(설계 14장의 예) | `NotOffered { serial, [] }`. 전송 낱말만 견준다: 나머지의 꼴은 `TransportAddress::read`의 것이다 |
| S11 | 스키마 없음 | 무엇이든 | `NotChecked`, `SchemaNotGiven`. 통과가 아니다 |
| S12 | `level = { type = "volts" }` | `level = "3 V"` | `SchemaFault { Type, value-type }` |
| S13 | `baud = { type = "int", default = "fast" }` | (없음) | `SchemaFault { Default, value-type }` |
| S14 | `baud`가 둘인 목록(손으로 지은 값) | | `Err(NameTwice { baud })` |
| S15 | `cpu = { type = "text" }`(target) | `cpu = '"EXAMPLE-MCU"'` / `cpu = "EXAMPLE-MCU"` | `Written { Text("\"EXAMPLE-MCU\"") }` / `Written { Text("EXAMPLE-MCU") }`(판정 23절의 3: 내용 그대로) |
| S16 | `dtr`, `rts`가 기본값 있는 스키마 | 표 자체가 없음 | 둘 다 `Filled` |
| S17 | 설계 14장 `desk3`의 `relay1`(`settings = { baud = 9600, dtr = false, rts = false }`)과 `acme.relay8` | | 이 표는 맞다 틀리다로 단언하지 않는다: `relay8`의 기술 파일이 `settings` 스키마를 선언하는지는 S3-C3a d가 정한다(꾸러미 S3-C 판정 4절의 7, Step 0 2.9절) |

### 18.7 본문과 남은 소비자

| 자리 | 지금의 답 | 본문, 표지를 없애는 꾸러미 |
|---|---|---|
| `form` | 본문 | S3-N9p·S3-N9d 완료. 선언된 벤더 동작과 제공자 출처도 채운다 |
| `project` | 본문 | S3-N9p 완료 |
| `reached_pack_groups` | 본문 | S3-N9p 완료. CLI의 채택은 S3-N6, 앱의 채택은 S3-CGd d1과 S3-GW2 |
| `check_device`, `check_target` | 본문 | S3-N9p 완료. 부르는 쪽은 벤치 길의 사전 점검(S3-N6, S3-ON) |

- S3-N9p가 네 오류 열거의 단계 갈래와 `tests/stage3/skeleton.rs`를 없앴다. 순수 값 검사와 기존 결합기의 이름 해석을 쓰며 IO는 없다.
- 계약 35의 행(S3-C3a d)이 이 문서에 기술 파일을 타입에 대는 검사와 벤더 동작의 결합의 절을 더한다(S3-C 계획 7.2절 표 아래 첫 글머리). 그 본문은 S3-N9d이고 `hbs_plan`의 마지막 꾸러미다.

### 18.8 손 값 (`hbs_plan::fixtures`)

12.2절의 규칙대로 손으로 지은 값이다: `build`, `build_run`, `into_runnable`, `render`, `complete`, `form`, `project`, 해석기, 복호기를 부르지 않는다. 줄 id와 범위는 `hbs_script::fixtures::line_id`와 `token`으로 시험 파일의 줄 번호와 글에서 찾고, 단계 참조는 `hbs_script::fixtures`의 다이제스트를 쓴다. G 행 a1이 이 값과 위의 사례 표에서 `hbs_workspace`의 손 값을 손으로 옮긴다(G 4.3절의 1, C-2): 이 넓힘에서 크레이트를 넘는 유일한 손 기준이다.

| 이름 | 행 | 입력 |
|---|---|---|
| `form_suite_set()` | F1 | `fixtures/s2/example/tests/suite.hbt` 7행, `std_registry()`, `dut_ecu_a()` |
| `form_suite_set_without_profile()` | F2 | 같은 줄, 프로필 없음 |
| `form_unbound_set()` | F3 | `fixtures/s2/checks/limit_unbound_fail.hbt` 5행, `dut_check_roles()` |
| `form_unknown_argument()` | F4 | `fixtures/s2/checks/arg_unknown_fail.hbt` 5행, `dut_ecu_a()` |
| `form_flash_load()` | F5 | `s2_flash.hbt` 14행 |
| `form_boot_reset()` | F6 | `boot.hbt` 22행 |
| `form_cycle_call()` | F7 | `s3_cycle.hbt` 24행 |
| `form_cycle_start()` | F8 | `s3_cycle.hbt` 20행 |
| `form_unresolved_verb()` | F9 | `fixtures/s2/checks/unresolved_fail.hbt` 5행 |
| `form_vendor_action()`, `TEXT_FORM_VENDOR`, `document_form_vendor()` | F10 | 손 벤더 선언의 출처를 포함한 화면 기준. 선언 없는 레지스트리의 같은 줄은 Unresolved다 |
| `projection_suite()` | P1 | `plan_suite()`의 파일 0 |
| `projection_s3_cycle()` | P2 | `plan_s3_cycle()`의 파일 0 |
| `plan_many_cycles()`, `runnable_many_cycles()`, `TEXT_MANY_CYCLES`, `document_many_cycles()`, `digest_many_cycles()` | C1 | 이 모듈이 적은 글(`repeat 1000000`, 몸 셋), `std_registry()`, `dut_ecu_a()`. 다이제스트는 그 글의 SHA-256을 제품 밖에서 손으로 셈한 값이다(이 크레이트는 다이제스트를 셈하지 않는다). S3-N7이 디버그 모델의 비용이 회차에 비례하지 않음을 본다(RS-9, 꾸러미 S3-C 판정 15절의 5) |

- 값들이 폼 값의 모든 칸(이름, 타입과 열거, 단위, 필수와 선택, 맨 앞, 기본값, 범위, 한계의 `Bound`·`Unbound`·`NoProfile`과 없음, 쓴 인자와 쓰지 않은 인자, `extra`, 벤더 고유의 참과 거짓, 동작·`call`·`start`, `Unresolved`)과 투영의 모든 부분(열세 갈래), 표식(넷과 `for`), 닻 셋, 지연과 `full`, 모름의 이유 셋, 알려진 길이, 레인, 회차를 한 번 이상 지닌다. `AtCall`, `Lane::Held`, `Count::Slot`, `NotACommand`의 손 값은 없다: 사례 표의 F17, P5, F11이 그 답을 정하고 S3-N9p가 시험으로 쓴다.
- 손 값의 std 타입의 선언(`set`, `load`, `reset`, 스트림 `log`의 매개변수)은 std 팩 0.3.0(`std_registry()`)과 같다. `tests/stage3/forms.rs`가 칸마다 견준다.

### 18.9 계획의 글자보다 더 정한 것

주도 세션이 수락할 때 본다(S3-C 계획 T-14).

| # | 정한 것 | 계획과 판정이 말한 것 |
|---|---|---|
| 1 | 이름: 18.2절의 함수 다섯과 타입 전부. 투영의 값은 `Projection`(G 계획 부록 1.2절의 가칭) | 계획이 정한 이름은 `min_from`뿐이다. `Projection`은 가칭이었다 |
| 2 | 단계 표지는 함수마다 제 오류 열거의 `NotInThisStage`이고, 열거마다 본문 뒤에도 남는 진짜 갈래가 있다 | 지시서: "어느 오류 열거에 둘지는 작성자". `hbs_text`의 `CompareError` 전례 |
| 3 | 폼의 답은 셋(`NotACommand`, `Unresolved`, `Resolved`)이고, 풀리지 않은 줄은 원문 인자만 싣는다 | 추측 금지 4: ux 5절·views 동작 2와 G OD-42 (a)를 함께 지킨다 |
| 4 | 인자 줄, `in` 줄, 창, 판정 줄은 `NotACommand`다. 부르는 쪽이 명령 줄을 가리킨다 | 계획은 "한 명령 줄"이라고만 한다 |
| 5 | 정격이 없을 때 칸의 한계는 묶음을 `EffectiveLimit`으로 옮긴 값(`max_from`과 `min_from`이 `Limit`, `rating_min` 없음)이고, 한계의 다른 꼴은 `Unbound`, `NoProfile`, `AtCall`이다 | 계획: "DUT 프로필 한계로 좁힌 범위와 그 출처(정격이 들면 `intersect`의 출처)". 정격이 들어도 값의 꼴이 바뀌지 않게 `intersect`의 답의 꼴을 골랐다 |
| 6 | 선언된 범위와 한계를 한 범위로 합치지 않는다 | 둘의 거부·허용 규칙이 다르다(4.3절, 4.13.1절) |
| 7 | 열거 낱말은 `ValueType::Enum`에, 단위는 `Registry::units_of`의 목록으로 싣는다 | 계획의 칸 목록 |
| 8 | 칸을 채우지 않는 쓴 인자는 `extra`에 남는다 | 정직성 규칙 2(지우지 않는다) |
| 9 | `vendor_specific`과 `FormCommand::Action::vendor`를 함께 둔다. 앞은 레지스트리의 선언, 뒤는 줄의 이름이다 | G OD-42 (a): "그 명령을 레지스트리가 벤더 동작으로 선언했는가"의 칸 |
| 10 | 투영은 시험 파일 하나(파일 범위)의 값이고 파일 `setup`·`teardown`과 그 테스트들을 든다 | 계획: "테스트마다". views 1.2절: `DocumentAnalysis`의 `projection` 하나 |
| 11 | 동작의 길이는 언제나 `Unknown(Action)`이고 `timing`·`typical`을 싣지 않는다 | 추측 금지 7(18.10절의 2) |
| 12 | `wait until`은 자기 길이 `Unknown(Until)`과 `timeout`을 함께 지닌다 | 모르는 길이를 빠진 칸으로 두지 않는다(FB-5) |
| 13 | 상자와 테스트에는 합친 길이가 없다 | 합이 모르는 길이를 숨긴다 |
| 14 | 레인의 끝: 범위의 차례에서 그 `start` 뒤 그 핸들을 닫는 첫 `stop` 줄, 없으면 `Held` | 4.13절의 차례가 있는 검사와 같은 차례 |
| 15 | 닿는 그룹의 입력은 스크립트들과 제공된 파일(스크립트와 id들)이고, 두 파일이 한 id를 주면 `OfferedTwice`다 | FB-8. 명령줄의 입력에서는 생기지 않는다 |
| 16 | 검사의 답은 키마다의 상태다(`Written`, `Filled`, `Refused`, `Missing`, `SchemaFault`). 스키마의 글은 `type`, `range`, `default`의 차례로 읽고 처음 실패가 그 키의 답이다. 채운 기본값은 범위에 대 보지 않는다. 끝과 견줄 수 없는 값은 `Incomparable`이다. 통과의 깃발이 없다 | 판정 6절의 4의 규칙 셋과 스키마에 없는 키/받지 않는 값의 보존 |
| 17 | 배선 오류에 스키마 오류를 중복하지 않는다. 쓰이지 않던 갈래는 S3-C3a d에서 제거했다 | 판정 9절의 R5, 15절의 6 |
| 18 | 손 값의 입력: 2단계 예제와 검사 사례의 줄, 그리고 이 모듈이 적은 글 둘(벤더 동작, 큰 반복). 큰 반복의 회차는 `MAX_REPEAT`다 | 지시서 "손 값": 입력은 작성자가 고른다. 판정 15절의 5 |
| 19 | 벤더 고유가 참인 손 값(F10)을 둔다. 매개변수가 없다 | 판정 8절의 1(추측 금지 6에 앞선다) |

### 18.10 판정과 남은 것

1. **폼의 정격**(추측 금지 5). 편집기의 폼에 어느 정격이 드는지 정해지지 않았다: (a) 정격 없음(지금의 읽기: 정적 한계 검사와 같다), (b) 시뮬레이션 대상이면 쌍둥이의 정격(`Twin::rating`), (c) 벤치 대상이면 끝점의 정격(장비를 연 뒤에만 안다: 정적이 아니다). (b)나 (c)면 `form`의 입력에 정격이 더해지고(모양 바뀜) `Bound`의 값이 `intersect`의 답이 된다. 답의 꼴은 그대로다.
2. **투영의 `timing`·`typical`**(추측 금지 7). 지금은 싣지 않는다. 화면이 전형 지연을 보이려면 (a) 동작 부분에 선언 그대로(`Option<Timing>`, `Option<Nanos>`)를 더하거나(모양 바뀜) (b) 도움말 패널처럼 레지스트리에서 읽는다. 어느 쪽도 길이로 바꾸지 않는다. `blocks`의 시간 인자(`timed_by`)를 길이의 위 끝으로 읽을지도 정해지지 않았다.
3. **설정 값의 글 꼴.** `hbs_catalog`의 문법으로 읽으면 `text` 타입의 값은 `"…"`(TOML에서는 `'"…"'`)이다. 설계 14장의 `ecu_a`가 쓴 `cpu = "EXAMPLE-MCU"`는 그 드라이버의 `target` 스키마가 `cpu`를 `text`로 선언하면 `Refused`다. 길: (a) 그대로 두고 설계 14장의 예를 고친다, (b) 이 검사의 자리에서는 TOML 문자열을 글로 읽는 규칙을 문법에 더한다(`hbs_catalog`의 계약 변경. 타입 파일의 `default`와 갈린다). 판정 23절의 3이 (b)를 정했고 S3-N9p가 `hbs_catalog::read_setting_value`로 구현했다. 앞의 Refused 설명은 변경 전 계약의 문제이며 현재 답은 S15다.
4. **비어 있는 `transports`**(추측 금지 3). 판정의 글자대로 `transports`를 선언하지 않은 드라이버의 모든 주소를 거부한다(`transports`는 필수 키가 아니다, `hbs_bench.md` 24절). 다른 읽기(선언 없음은 검사하지 않음)는 짓지 않았다.
5. **`desk3`의 `relay1`**: S17. S3-C3a d가 정한다.
6. **그룹 안 줄의 폼**: `AtCall`(18.3절 규칙 4)로 적었다. 부르는 자리를 아는 화면(호출 줄에서 펼친 줄로 가기)이 그 자리의 묶음을 보이려면 입력이 더 든다.
7. **F10의 원천.** 벤더 동작의 선언 꼴이 없는 지금 F10의 입력은 이 모듈이 적은 글이고, 그 값의 원천을 G의 시험이 단언하지 않는다(G 4.3절의 3, G-16).

### 18.11 시험

- `tests/stage3/behavior.rs`, `settings.rs`, `reach.rs`: F1~F21(F10은 미래 화면 손 값, 실제 답은 F21), P1~P7, R1~R10, S1~S16의 공개 함수 답. S17은 기술 파일의 스키마가 아직 없으므로 단언하지 않는다. 다섯 함수의 결정성, 반복 수와 무관한 투영 크기, 닿는 파일·id의 유일성과 닿음, 원문 보존은 속성 시험도 본다.
- `tests/stage3/forms.rs`: 손 값마다 줄 id가 그 줄의 것이고 모든 토큰이 그 줄 안에서 이름과 값을 덮는다. 칸이 std 팩 0.3.0의 선언(`std_registry()`의 동작과 스트림)과 시험 파일의 그룹 정의(`hbs_catalog::group_command`)와 같다(이름, 타입, 필수, 맨 앞, 기본값, 범위, 한계 종류, 단위). 한계가 프로필의 묶음(`DutProfile::limit`)과 같다. 값들이 폼의 모든 칸을 지닌다. 지금의 결합이 F10의 줄을 `unresolved`(범위 `acme.blink`)로 두고 노드를 짓지 않는다(F21). 적은 글이 LF 글이다(TS-8).
- `tests/stage3/projections.rs`: 부분마다 그 줄을 가리킨다. 두 투영이 같은 파일의 손 계획(`plan_suite()`, `plan_s3_cycle()`)과 줄마다 차례와 값(종류, 길이, 회차, 값, 닻, 지연, `full`, 표식)이 같다. 레인이 `stop` 줄에서 끝난다. 건너뛴 테스트에 부분이 없다. 값들이 모든 부분, 표식, 닻, 모름의 이유를 지닌다.
- `tests/stage3/cycles.rs`: `plan_many_cycles()`가 그 글을 `std_registry()`와 `ecu_a`로 `build`한 계획과 같고 진단이 없으며 돌 수 있다. 반복이 노드 하나이고 회차가 `MAX_REPEAT`다. 글이 LF 글이다.
- `hbs_catalog`의 `tests/grammar`(`hbs_catalog.md` 27.4절): 검사가 쓰는 문법이 복호기의 것과 같다.

### 18.12 S3-N9p의 구현과 작은 계약 보강

- 폼은 결합기의 `uses` 결합과 그룹 이름 공간·정의를 재사용한다. 조회한 파일의 역할 범위를 쓰고, 그룹 안에서는 선언한 역할 매개변수만 쓴다. 인자 값의 잘못은 폼에서 고치지 않는다. 동작의 선언을 찾았다면 인자·멤버 능력의 진단과 별개로 그 선언의 폼이다.
- 설정 `text`의 별도 읽기는 판정 23절의 3, 24절의 15에 따른다. 다른 타입과 범위 문법을 복제하지 않았다. S15의 손 기대를 새 규칙에 맞췄고 기존 타입 파일 기본값 기대는 유지했다.
- S3-X 판정 24절의 5에 따른 작은 오류 계약: 폼 토큰 범위가 문서에서 읽히지 않으면 `SourceMismatch { line }`이다(F22). 투영의 시간·횟수가 내부 계획 불변식을 어기면 `InvalidValue { source }`다(P8). 둘 다 원천을 보존하고 빈 글·0으로 바꾸지 않는다. 정상 계획의 답은 바뀌지 않는다. F22는 공개 함수 시험, P8은 내부 값 변환의 손 입력 시험이다.
- 선언된 기본값 `Default`의 시간·정수도 주어진 값 그대로 Known으로 투영한다. 슬롯은 슬롯으로 남는다. 파일 범위와 테스트마다 정적 노드를 역순으로 한 번 걸어 start 뒤의 첫 stop을 찾으며 반복을 펼치지 않는다.
- `tests/stage3/forms.rs`와 `projections.rs`는 기존 손 기준에 함수 답을 통째로 견준다. `projection::tests`는 먼저 나온 stop을 사용하거나 뒤의 두 stop 중 마지막 것을 고르는 변이, 잘못된 시간·회차를 0으로 채우는 변이를 잡는다.

## 19. 기술 파일 타입 검사와 벤더 동작 (계약 35, S3-C3a d)

호스트에서 타입과 기술 파일을 함께 보는 순수 경계다. `hbs_bench::descriptor`는 타입을 모르므로 복호 다음에 이 검사를 부른다. 모든 호출자는 같은 함수에 선택된 타입과 그룹을 주며, 검증 실패를 빈 기술 파일로 바꾸지 않는다. driver_std에는 plan 의존을 더하지 않는다(S3-C 판정 24.9).

### 19.1 표면

`validate_descriptor(descriptor: &Descriptor, types: &[DeviceType], groups: &[Name], pack: &TypeName, driver: &TypeName, units: &UnitTable) -> Decoded<DescriptorValidation>`.

`DescriptorValidation`은 `placeholders: Vec<TypedPlaceholder>`, `safety: Vec<(TypeId, Name)>`, `vendor: Vec<VendorDeclaration>`을 가진다. TypedPlaceholder는 template_range(원본 값 전체), local_range(해석한 템플릿 안), context, name, value_type이다. 검사를 마친 safety 목록은 모든 구현 타입의 모든 안전 동작이고 타입·동작 순, 중복 없음이다. 이 값은 무장 허가가 아니다.

`bind_vendor_call(&VendorSet, &TypeId, vendor: &Name, action: &Name, arguments: &[(Name, Value)]) -> Result<BoundVendor, VendorBindingError>`다. BoundVendor는 `declarations: Vec<VendorDeclaration>`(호환되는 제공자 전부, 팩·드라이버 순)와 `arguments`(쓴 인자 순, 그 뒤 빠진 기본값의 선언 순)를 가진다. 오류는 Missing, Conflict, Arguments { key, detail }이다(꾸러미 UXR-L1 뒤 `detail`은 영어·한국어 짝 `LocalizedText`다). raw script는 기존 문서에 그대로 있고 결합 실패를 사라진 줄로 만들지 않는다.

S3-N9d의 작은 계약 보완(판정 24.5): 기존 입력만으로는 선택된 팩의 단위 문법을 해석할 수 없어 units를 명시적으로 받는다. 단일 declaration은 호환 제공자 둘 중 하나를 고르게 하므로 목록으로 바꿨다. 폼에는 `vendor_sources: Vec<(TypeName, TypeName)>`(팩, 드라이버)를 더했다. 일반 명령은 빈 목록이다. 독립 손 기준 `fixtures/s3/descriptors/vendor.driver.toml`과 plan/workspace의 F10 값에 출처를 적었다. 기본 타입·쌍둥이의 멤버는 바꾸지 않는다.

### 19.2 검사 규칙

1. 구현하는 타입 전부와 매니페스트가 선언한 제공 그룹에 대어 템플릿이 부르는 동작·읽기·스트림을 찾는다. 없는 멤버, 제공하지 않은 그룹, 한 이름에 호환되지 않는 여러 스키마는 template-type이다. 제공한다고 선언한 멤버의 필수 매개변수를 템플릿이 쓰지 않아도 된다고 추정하지 않는다. 필수 인자는 send/query에서 참조되어야 하고 출력/읽기 필드는 reply에서 받아야 한다. 타입 파일의 선택 기본값은 기존 인자 결합 규칙을 따른다.
2. channel은 채널 선언이 있는 곳에서만, target은 그 스키마에서만, 그 밖의 인자/출력은 해당 타입에서만 온다. 같은 이름의 출처가 겹치면 진단이다. 단위 차원과 decimal/hex/word 형식을 견준다. 템플릿 인자의 단위·폭·값 제약을 장비 정격이나 DUT 한계의 대신으로 쓰지 않는다.
3. 벤더 이름은 팩 id 첫 조각이다. `[verb.<벤더>.<동작>]`의 params를 catalog의 공통 타입/범위/기본값 문법으로 읽고 VendorDeclaration을 만든다. 벤더 동작은 기본 타입에 추가하지 않고 vendor 색인에 넣는다. 이름/매개변수 검사를 통과해도 DUT 쌍둥이가 생기지 않는다. 무장의 energize 이상 취급은 engine 계약의 몫이다.
4. 타입의 고정 safe verb와 **모든 위치의 safe verb**가 기술 파일 verbs에 있는지 검사한다. reach=None은 요청할 동작이 없다. 누락은 safe-verb-missing(파일 전체 범위)이다. `[safe]`가 있으면 send의 해석한 UTF-8 바이트가 위 동작 중 하나의 send와 같아야 한다. 아니면 safe-send-mismatch(safe.send 전체 토큰)다. 누락이 먼저면 그 때문에 생긴 불일치는 중복하지 않는다. safety 동작 선택에 `[safe]`를 사용하지 않는다(판정 29, bench 32.4).
5. settings/target의 실제 값 검사는 기존 check_device/check_target이다. descriptor/manifest 양쪽 선언은 key-conflict이며 한 쪽이 우선하지 않는다. 적재기가 원본 파일/범위를 붙여 진단을 보존한다. 기술 파일을 얻지 못했으면 미검사 이유를 드러내며 빈 스키마를 성공으로 사용하지 않는다.
6. vendor 색인에서 정확히 타입/vendor/action을 찾는다. 충돌은 호출을 거부한다. params의 필수/기본값/중복/알 수 없는 키/값 타입을 기존 인자 결합과 같이 검사한다. 유효한 vendor 호출은 `벤더 고유` 칸에 선언한 팩·드라이버를 출처로 담는다. 해당 벤치 드라이버에서 제공되는지 별도로 확인한다. 다른 드라이버의 같은 이름을 대신 실행하지 않는다.

### 19.3 단계와 사례

S3-N9d가 두 함수를 구현했다. 기술 파일 검사는 독립 오류를 원본 범위·종류 순으로 모으며 한 토큰의 같은 종류는 이유를 합친 진단 하나다. 오류가 있으면 value=None이다. 원본 범위와 템플릿 지역 범위는 별개로 보존한다. 필수 인자와 출력, 그룹, 스키마 호환, 단위/형식, map의 선언 낱말, 모든 안전 위치를 검사한다. 스트림 start와 stop은 같은 선언 인자를 참조할 수 있다. 필수 인자의 송신은 start에서 검사하며 stop은 그 일부만 사용할 수 있다. 실행기는 해당 스트림 시작의 결합 인자를 stop까지 보관한다. settings/target의 기본값은 설정 문법이고 vendor params의 기본값은 타입 파일 문법이며 범위 밖 기본값은 거부한다.

벤더 스크립트는 같은 색인을 읽고 기존 인자 결합을 거쳐 Invoke.vendor를 보존하며 VENDOR.VERB에 vendor-action 힌트 하나를 낸다. 선언 없음이나 충돌은 unresolved이고 원문이 남는다. 폼과 완성도 같은 색인만 읽는다. 완성의 일반 동작 다음에 중복 없는 vendor.action을 색인 순으로 보이며 조건의 읽기·스트림 목록에 섞지 않는다. 시뮬레이션 사전 점검은 같은 이름의 기본 동작이나 쌍둥이가 있어도 cannot-simulate다. 벤치의 선택 드라이버가 그 팩·드라이버 제공자에 없으면 driver-type-mismatch이며 subject는 role.vendor.action이다. 기본 동작의 효과·상태 쌍·출력·길이를 이름으로 물려받지 않는다.

sim 요청의 캡처 타입은 같은 고정 글/자리 모양의 선언된 send/query/start/stop에서 온다. 자리 이름이 다른 것은 허용하되 대응하는 타입이 다른 후보가 여럿이면 template-type이다. 출처가 없는 캡처에 타입을 짓지 않는다. sim reply는 명시한 상태 종류와 그 요청의 캡처만 쓰며 두 출처의 이름 충돌을 거부한다. 적합성 상대의 상태 text를 DUT 열거로 추론하지 않는다. 이 검사는 바이트 상대를 DUT 쌍둥이로 만들지 않는다.

| 사례 | 기대 |
|---|---|
| 기존 relay8 + std relay@1 | 모든 verb/reading/channel/map의 타입이 맞음, open과 close 모두 safety 목록, safe 일치 |
| 없는 동작/인자, 전압을 relay.open에 참조 | template-type, 원본 토큰 유지 |
| decimal의 차원이 다름, word와 int의 충돌, 출력 누락 | template-type |
| 위치 한 개의 안전 동작이 빠짐 | safe-verb-missing, 역할의 현재 선택과 관계없이 거부 |
| safe.send가 어떤 안전 verb와도 다름 | safe-send-mismatch |
| 같은 문자열을 다른 중괄호/공백으로 쓴 safe | 의미가 같아 보여도 바이트가 다르면 불일치 |
| reach=None/타입 safe=none | 바이트를 지어내지 않음, 선언된 safe.send가 유효할 안전 동작도 없으면 불일치 |
| 선택 두 팩의 같은 type/vendor/action | 충돌, 승자 없음 |
| vendor 동작에 선언되지 않은/빠진 인자 | 원문과 키별 이유, runnable 아님 |
| 미제공 벤더 동작/시뮬레이션 | 미제공/시뮬레이션할 수 없음, 대신 실행 없음 |
| descriptor와 manifest 양쪽 설정 선언 | key-conflict, 각 파일 범위 |
| desk3의 미선언 settings | UnknownKey, bench 32.7의 설계 후보 |
| 배율 있는 `reg`를 int·enum 자리에, 배율 없는 `reg`를 양·enum·bytes 자리에 씀 | template-type(binding), 19.3.1 |

S3-N9d의 시험은 위 표와 말뭉치 세 binding 사례를 실제 함수에 대고 적재→검사→색인→폼/계획의 연결을 확인한다. 진단은 bench 32.6의 같은 종류를 쓰며 사람용 문장을 기대값으로 고정하지 않는다. 실리는 제품 템플릿과 데모 2부의 파일은 C3b f/N6의 몫이다.

#### 19.3.1 레지스터 형식의 타입 검사 (FX-CONF, FX-FMT의 요청 2·3)

`reg`(bench 32.3.1)의 두 꼴을 형식·타입 표가 이렇게 맞춘다. 순수 층은 배율 유무로 양(`Decimal { register: Some }`)과 정수(`Integer { layout }`)를 가를 뿐이고, 자리의 타입에 맞는지는 이 검사가 본다.

| 형식 | 받는 자리 | 나머지 |
|---|---|---|
| 배율 있는 `reg` | 배율 단위와 같은 차원의 양(기존 `Decimal` 규칙), sim reply의 text 상태(캡처한 토큰) | int·enum·bytes·address·bool·text 자리, sim reply의 int 상태: template-type |
| 배율 없는 `reg` | int(모든 문맥), sim reply의 text 상태(캡처한 토큰) | 양(배율이 없다)·enum(바이너리 낱말은 `hex`와 map)·bytes·address·bool·text 자리: template-type |

sim 요청 캡처의 타입은 기존 규칙대로 같은 모양의 send/query에서 온다: 양 자리의 `reg` 캡처는 text 상태에만, 정수 레지스터 캡처는 int 또는 text 상태에 담긴다. 진단 글은 사람용이며 기대값이 아니다(배율 없는 레지스터의 양, 배율 있는 레지스터의 다른 값을 따로 말한다). 시험은 `tests/descriptor_contract/registers.rs`(손으로 지은 기술 파일)와 `hbs_cli`의 `tests/fx_conf`(실제 파일의 해석부터)다.

### N6의 실장비 검증 요구

PreflightKind::VerificationUnavailable의 철자는 verification-unavailable이다. 3단계에는 실장비 검증 수준을 만드는 증거가 없으므로 CLI의 --require verified가 이 거부를 기록한다. 시뮬레이션 일치나 팩 허용을 실장비 검증으로 읽지 않는다. 이미지 교체는 프로필의 해시 고정을 지우지 않고 교체 파일의 ImageFact를 기존 사전 점검에 준다. CLI의 그룹 파일 도달은 reached_pack_groups 한 함수를 쓰며 별도 탐색 구현을 남기지 않는다.

## 5단계 계약 39 · 코드 명령

코드 명령 결합은 그룹의 내부 줄을 전개하지 않는다. 선언한 값 인자와 역할 인자를 구분해 검증하고, 관찰의 출력 타입·단위·출처 및 완전한 역할 배선을 검사한다. 동일한 이름의 명령 둘을 순서로 고르지 않는다. [손 기준과 묶음 D](hbs_wire.md#32-계약-39--코드-명령의-묶음-d)

선택한 벤치 실행의 `selection_uses_streams(&RunnablePlan)`는 실제로 고른 테스트와 그 실행의 준비·정리·감시에서 구독을 쓰는지 돌려준다. 호스트는 앞 실행의 구독이 같은 장비 연결에 남아 있을 때 이 판정으로 다음 선택을 검사한다.

선택이 사전 점검을 지난 뒤 열린 벤치 세션이 내린 거절은 `hbs_wire.md` 31.1절과 `hbs_record::BenchRefusal`을 따른다.

## 제안에서 달라진 계획 (6단계, 계약 25)

비교의 입력은 각각의 원문에서 독립적으로 검사·전개된 Plan, 그 판에 대응하는 Registry와 선택한 DutProfile이다. 비교 결과는 변화 종류와 원인이 있는 쪽의 파일·줄(앞, 뒤 또는 양쪽)을 보존한다. 알려지지 않은 값이나 미해석 줄은 비교 불가의 위치와 원인을 남긴다. 선택된 조각을 적용한 결과를 새 계획으로 만들기 때문에 그룹 내부와 DUT 변수를 바꾼 영향도 같은 비교를 거친다. 에이전트가 제시한 위험 문장은 비교의 입력이 아니다.

| 변화 | 판단 근거 |
|---|---|
| 통전 동작 증가 | 역할과 명령의 선언 효과가 energize인 호출의 증감. 조건부 효과는 해당 역할의 안전 위치로 해석한다 |
| 한계별 최고 설정값 증가 | 전개된 지령의 선언 매개변수·한계 종류와 결합된 원천. 단위를 맞춘 값끼리 비교하고 새 설정값에는 앞 값이 없음을 표시한다 |
| 관측 약화 | 바인딩된 관측·watch 제거, 관측 창·허용 오차 확대, 방전 대기 단축·제거. 방전 대기는 전개한 계획에서 역할을 끈 호출부터 같은 역할에 다음 호출이 가거나 테스트가 끝날 때까지의 대기 시간 합이다. step과 그룹의 경계를 지나며, 조건 대기처럼 길이를 알 수 없는 구간은 모름인 위험으로 보인다. |
| 놓지 않는 자원 | 가드가 끝에 정리하게 되는 자원과 계획의 left-held 진단이 새로 생긴 위치 |
| unguarded·벤더 동작 | 선언 효과와 벤더 호출 위치에서 새로 생긴 호출 |

검토 모델은 표시된 조각을 모두 수락에서 제외한다. 통전·최고 설정 증가의 뒤쪽 줄은 사람이 해당 조각을 수락한 뒤 다음 실행 확인으로 간다. 다섯 갈래의 손 사례는 fixtures/s6/review/impact.cases다.

## 테스트 문서의 CSV 형식

두 테스트 형식 간 변환은 [CSV 형식 계약](scenario-csv.md)에 따른다. 변환기는 원본, 대응표와 진단을 사용하며 파일을 열지 않는다.

### 테스트 CSV 변환의 Rust 표면

scenario_csv::convert(document, from, registry)는 Format::Csv 또는 Format::Hbt에서 반대 형식의 String, 혹은 Vec<Refusal>을 준다. `.hbt`에서 CSV로 바꿀 때 거절은 원인이 된 줄 하나에 서고 detail은 그 원인을 이름 짓는다(원문을 되풀이하지 않는다, FR-VER-8): 숫자가 아닌 테스트나 step 제목은 그 줄만 거절하고 그 아래 줄은 따로 본다, 팩이 대응을 선언하지 않은 읽기의 기대는 `Unmapped`(꼴을 보기 전에 대응을 본다), 어느 줄도 쓰지 않는 역할의 `uses` 줄만 거절한다(다른 줄이 읽는 역할의 `uses` 줄은 원인이 아니다), 사람의 줄 `ask`, `operator`는 step 안에서 `Structure`이고 detail이 "사람이 답하는 줄에는 CSV 꼴이 없음"이다(꾸러미 FX-ASK1, ADR 0038의 결정 4). Refusal의 line은 1부터인 원문 줄이고 original은 원문이다. reason은 Reason의 Syntax, Params, Unresolved, Unmapped, Conflict, Structure, Timing, Limit, Declaration 중 하나다. label(Language)는 detail과 해당 언어의 translated가 있으면 그 번역을 써서 줄·이유·원문을 낸다. HEADER, MAX_BYTES, MAX_ROWS는 형식 계약의 표준 머리와 8 MiB·100,000행 상한이다.

꾸러미 FU3-PLAN의 넓힘(J47, J67, UIX review-2 F10):

- **`Reason::Unmapped`.** 줄은 풀리지만 팩이 CSV 꼴을 선언하지 않았다: `.hbt`에서 CSV로 바꿀 때 동작·읽기·대기에 맞는 CSV 명령이 없으면(detail `역할.동작`, 역할이 없는 대기는 `wait`), 그 명령의 대응에 인자의 키가 없으면(`역할.동작 · 인자`), 읽기의 기대 값을 받을 `expected` 키가 없으면(`역할.동작 · expected`) 이 이유다. `Unresolved`는 레지스트리나 타입이 이름을 선언하지 않았다는 진단 축의 뜻으로만 쓴다(형식이 모르는 타입, 역할, 읽기, 동작. CSV에서 읽은 명령 이름을 어느 팩도 선언하지 않은 것도 그대로 `Unresolved`다). 뒤에 고침(꾸러미 BB3-FIX-FN, 검토 BB3-FN의 F1): 줄이 풀리는지를 대응보다 먼저 본다. 역할의 타입이 선언하지 않은 동작은 `Unresolved`이고 세부는 `역할.동작`, 그 동작이나 읽기가 선언하지 않은 인자는 `Unresolved`이고 세부는 `역할.동작 · 인자`다(`scenario_csv::values::declared`). 팩이 그 동작을 대응했든 아니든 같다. FU3-PLAN 뒤로 이 둘이 `Unmapped`로 나왔다(대응표를 타입의 선언보다 먼저 찾았다). 시험: `tests/scenario_csv`의 `an_undeclared_member_or_argument_is_unresolved_whatever_the_map`(선언 없는 동작, 선언 없는 인자, 선언은 있으나 대응이 없는 동작, 읽기의 선언 없는 인자, 세부 `역할.동작 · expected`와 `wait`).
- **이유의 낱말.** `Reason::label(Language) -> &'static str`이 이유 낱말의 한 표다: 형식 오류 / Invalid syntax, 매개변수 오류 / Invalid parameters, 풀리지 않음 / Unresolved(`StatusWord::Unresolved`), 대응 없음 / No mapping, 대응 충돌 / Conflicting mappings, 표현할 수 없는 구조 / Unrepresentable structure, 관측 시각 불일치 / Different observation interval, 문서 한도 / Document limit, 팩 선언 오류 / Invalid pack declaration. `Refusal::detail_in(Language) -> &str`은 그 언어의 세부다(translated가 그 언어면 그 글, 아니면 detail). `Refusal::label`과 화면의 거부 표가 이 둘을 쓴다. 영어 세부는 소문자로 시작한다(J49).
- **CSV 표.** `Format::csv_table(hbt: &TextDocument, registry: &Registry) -> Result<CsvTable, Vec<Refusal>>`은 `convert(hbt, Format::Hbt, registry)`와 같은 변환을 행으로 준다(같은 거절, 같은 한도). `CsvTable { rows: Vec<CsvRow> }`, `CsvTable::text()`는 머리와 행마다의 레코드에 LF를 붙인 글이고 `convert`가 주는 바이트와 같다. `CsvRow { line, record, cells, source }`: `line`은 CSV 글의 1부터인 줄(머리가 1), `record`는 줄 끝 없는 레코드, `cells: [String; 6]`은 인용 전의 TC#·Sequence·Command·Params·WindowTime·Description, `source: (usize, usize)`는 1부터인 `.hbt` 줄로 그 행의 슬롯 줄(그 행이 선 `within`, 아니면 그 행의 줄)과 그 행의 줄이다. `Format`의 함수인 까닭: `hbs_workspace::scenario_file`이 `Format`과 `convert`를 넘겨 주므로, `hbs_plan`에 직접 닿지 않는 뷰도 이것에 닿는다. `convert`의 바이트는 FU3-PLAN 앞과 같다. 시험: `tests/scenario_csv`의 `the_csv_table_gives_each_row_its_cells_and_its_source_lines`, `a_line_without_a_csv_form_has_no_mapping_with_its_role_and_member`.
- **손 값.** `fixtures::csv_action_event_registry()`, `csv_wait_map()`, `csv_map(entries)`, `TEXT_CSV_ACTION_EVENT_HBT`, `TEXT_CSV_ACTION_EVENT_CSV`: `fixtures/s7/csv/`의 동작·사건 짝과 그것을 대응하는 레지스트리(팩 `example`, 타입 `example.pulse@1`, `Wait`·`Send`·`Receive`). 변환기 시험과 원문 뷰의 CSV 표 시험이 같은 값을 쓴다.

### CSV 초안 (꾸러미 CSVD, ADR 0056)

[CSV 형식 계약](scenario-csv.md)의 「대응표 판 2」와 「초안 가져오기」의 Rust 표면이다. 모두 `scenario_csv`의 것이고 파일을 열지 않는다. 화면(꾸러미 CSVD-G)과 명령줄(`hbs convert`, [hbs_cli.md](hbs_cli.md) 23절)이 이 표면을 쓴다.

```rust
pub struct Draft { pub text: String, pub converted: usize, pub unconverted: Vec<(UnconvertedReason, usize)> }
impl Draft { pub fn unconverted_lines(&self) -> usize; }
pub fn draft(csv: &TextDocument, registry: &Registry) -> Result<Draft, Vec<Refusal>>;
pub struct Reconverted { pub patches: Vec<Patch>, pub rows: usize, pub uses: usize, pub holds: usize }
pub enum ReconvertRefusal { NotUnconverted, Hold, Refused(Vec<Refusal>) }
pub fn reconvert(document: &TextDocument, line: LineId, registry: &Registry) -> Result<Reconverted, ReconvertRefusal>;
pub fn unconverted_lines(script: &Script) -> Vec<(LineId, UnconvertedReason)>;
pub fn unconverted_line(reason: UnconvertedReason, original: &str) -> String;
pub fn unconverted_reason(reason: &Reason) -> Option<UnconvertedReason>;
pub fn unconverted_label(reason: UnconvertedReason, language: Language) -> &'static str;
pub fn draft_label(count: usize, language: Language) -> String;
```

- **`draft`.** CSV의 초안이다. `text`는 LF로 끝나는 줄들이고, `converted`는 `.hbt` 줄이 된 CSV 행의 수, `unconverted`는 자리가 있는 이유마다의 수를 `UnconvertedReason::ALL`의 차례로 준다(`hold`는 해제 명령마다 하나). `unconverted_lines()`는 그 합이다. 거절은 초안이 없는 CSV의 것이고 엄격한 변환과 같은 `Refusal`이다: 입력의 한도, 대응표 선언 오류(`admit`), 읽히지 않는 행(`cells::read`의 `Syntax`와 `Params`), 슬롯의 대기 넘침(`Limit`), 출력의 한도. 엄격한 변환이 성공하는 CSV의 `text`는 `convert`의 바이트다.
- **슬롯.** `forward`의 한 함수(`operations`, `shape`)가 엄격한 변환과 초안이 함께 쓰는 슬롯이다. 엄격한 변환의 거절과 그 차례는 꾸러미 CSVD 앞과 같다. 보유(`state::Holdings`)는 엄격한 변환에서는 행마다, 초안에서는 바뀐 슬롯의 행만 센다(`state::Effect`).
- **`unconverted_reason`.** 거부 이유를 자리의 낱말로 바꾼다: `Unresolved`→`Unresolved`, `Params`→`Param`, `Conflict`→`Conflict`, `Structure`→`Structure`, `Timing`→`Timing`, `Declaration`→`Declaration`. `Syntax`, `Limit`, `Unmapped`은 `None`이다(초안이 없다). `Slot`과 `Hold`는 거부 이유가 아니라 초안이 정한다.
- **`unconverted_label`.** 이유의 화면 낱말이다. 거부 이유가 있는 낱말은 `Reason::label`과 같고, 둘은 따로다: `Slot`은 `Another row of the slot` / `슬롯의 다른 행`, `Hold`는 `Holding not released` / `놓지 않은 보유`(`ux.md` 3절). 그 둘과 문서의 낱말은 고정 어휘다(수정 회차 1, 판정 J114): `StatusWord::AnotherRowOfTheSlot`, `StatusWord::HoldingNotReleased`, 줄의 이름 `StatusWord::UnconvertedLine`(`변환 안 된 줄` / `Unconverted line`, `unconverted-line`의 글이 든다), 문서의 낱말 `StatusWord::DraftUnconvertedLines`(`초안(변환 안 된 줄 <n>)` / `Draft (<n> unconverted lines)`). `draft_label(count: usize, language: Language) -> String`이 그 낱말에 수를 넣는다(탭 표시, `hbs convert --draft`의 요약 줄 머리).
- **`unconverted_line`.** 들여쓰기 없는 자리 줄 `unconverted <낱말> '<원문>'`(`'`는 `''`)이다.
- **`unconverted_lines`.** 문서의 `unconverted` 줄을 줄 차례로 준다. 탭 표시의 수(`초안(변환 안 된 줄 <n>)`)와 문제로 가는 길이 이것이다.
- **`reconvert`.** 자리 줄 `line`을 지금 대응표로 다시 본다(같은 부모 아래, 원문의 TC#와 Sequence가 같은 자리를 함께). 풀리면 `Reconverted`: `patches`는 그 스냅샷의 패치이고 문서 차례이며 겹치지 않는다(첫 자리 줄의 내용 자리에 슬롯의 줄, 다른 자리 줄은 줄째 지움, 선언되지 않은 역할의 `uses` 줄, 테스트가 놓지 않게 된 보유의 `hold` 줄). `rows`는 바뀐 행, `uses`와 `holds`는 더한 줄의 수다. `NotUnconverted`: 그 줄이 자리 줄이 아니거나 이 스냅샷의 줄이 아니다. `Hold`: `hold` 줄이다. `Refused`: 슬롯이 아직 바뀌지 않는다. 거절마다 그 행의 줄(`.hbt`의 줄 번호)과 원문(CSV 행)을 지니고, 문서는 그대로다. 결과를 적용한 문서는 같은 CSV를 그 대응표로 처음부터 초안으로 만든 것과 같다(시험이 본다).
- **거꾸로.** `.hbt`를 CSV로 바꿀 때 `unconverted` 줄은 `Structure`이고 세부가 그 줄이 원인이라고 말한다(`reverse::cause::unconverted`).
- **판 2의 두 방향.** `values::from_key`(낱말, 단위), `values::constant`, `values::key_cell`(거꾸로의 칸, 말할 수 없으면 `None`→`Unmapped`), `values::same_value`(상수의 값 비교: 양은 `Quantity::compare`로 같은 양), `reverse::constants_fit`(상수가 항목을 고른다), 범위의 `Expected::Range`, `call` 줄의 `call_row`(대응표가 그 이름의 `call` 항목을 지닐 때만, `mapped_call`). 앞으로: `call` 항목의 명령이 레지스트리에 없으면 `Unresolved`(세부 `이름@major`), 다른 major이거나 둘 이상이면 `Conflict`, 역할을 받는 명령이면 `Declaration`. 거꾸로: 명령이 없으면 `Unresolved`, 둘 이상이면 `Conflict`, 그 id의 항목이 없으면 `Unmapped`. 어느 대응표도 그 이름을 잇지 않는 `call` 줄은 꾸러미 CSVD 앞처럼 `Structure`(CSV 꼴이 없는 줄)다.
- **진단.** `unconverted-line`(4.12절)은 `build`의 `unconverted_lines`가 테스트 파일의 나무 전체에서 낸다. 결합(`bind`)은 그 줄에 노드를 주지 않는다.
- **시험.** `tests/csv_draft`: `a_file_the_strict_conversion_converts_is_its_own_draft`와 `the_draft_of_a_file_that_converts_is_the_strict_conversion`(수용 1, 둘째는 속성: 엄격한 변환이 되면 같은 바이트, 아니면 자리가 있고 모든 행이 바뀌었거나 자리다), `each_reason_has_its_hand_draft`, `a_csv_that_does_not_read_has_no_draft`, `the_reasons_have_their_words`, `the_original_of_an_unconverted_line_is_its_row`(수용 2, 속성), `a_plan_with_an_unconverted_line_does_not_run`(수용 3), `a_slot_reason_leaves_every_row_of_the_slot`(수용 4), `converting_again_changes_only_the_lines_of_its_slot`, `converting_again_adds_the_hold_and_uses_lines_it_needs`, `converting_again_is_local`(수용 5, 속성), `an_unconverted_line_has_no_csv_form`, `every_rule_of_version_2_converts_both_ways`(수용 6), `what_version_2_cannot_say_is_refused_with_its_cause`. 엄격한 변환의 시험(`tests/scenario_csv`)은 그대로 통과한다.
- **손 값.** `fixtures/s7/csv/draft/`(판 2 대응표 `bench-map.toml`, 이유마다의 짝 `strict`, `unresolved`, `param`, `conflict`, `structure`, `timing`, `declaration`, `slot`, `hold`, 판 2 규칙마다의 짝 `v2-words`, `v2-unit`, `v2-const`, `v2-range`, `v2-call`)와 그 레지스트리 `hbs_catalog::fixtures::registry_csv_draft()`, `registry_csv_draft_with(extra)`([hbs_catalog.md](hbs_catalog.md) 「테스트 문서의 CSV 형식」). `fixtures::csv_key(key, hbt)`는 단위와 낱말이 없는 키 하나의 짝 `(String, CsvTarget)`이다.

### 외부 CSV의 관례와 대응표 판 3 (꾸러미 REV-CSV1, ADR 0066)

[CSV 형식 계약](scenario-csv.md)의 「외부 CSV의 관례와 대응표 판 3」의 Rust 표면이다.

```rust
pub enum TimeHeader { WindowTime, Timeout }            // Clone, Copy, Debug, PartialEq, Eq
impl TimeHeader { pub fn as_str(self) -> &'static str; }
pub fn time_header(csv: &TextDocument) -> Option<TimeHeader>;
```

- **머리.** `cells::read`가 머리 줄로 `HEADER`와, 그 `WindowTime` 자리에 `Timeout`을 쓴 줄을 받는다. 두 시간 머리가 함께 있으면 머리 줄의 `Syntax`이고 세부는 `WindowTime and Timeout together` / `WindowTime과 Timeout을 함께 씀`이다(열이 일곱이라 레코드가 읽히지 않아도 그 글이다). `time_header`는 BOM, 빈 줄, 주석 뒤 첫 레코드가 읽는 머리일 때 그 이름을 주고, 아니면 `None`이다. `HEADER`는 그대로이고 `.hbt`에서 CSV로 바꿀 때 쓰는 머리다.
- **번호.** `cells::number`: `0`, 앞자리 0 없는 10진 수, `0x`와 16진 숫자(`u32` 안). 그 밖은 지금처럼 `Syntax`이고 세부는 `TC#`나 `Sequence`다. `.hbt`의 제목은 값의 10진 철자다. 거꾸로 `reverse::ascending`이 제목 `0`을 받는다(앞에는 0을 거절했다).
- **`[roles]`.** `forward::operation`이 `CsvRole::Spelled`의 칸을 표로 읽는다(`spelled_role`). 표에도 없고 이름도 아닌 칸은 `Params`이고 세부는 `<키>=<철자> · not a role name and not in [roles]` / `… · 역할 이름이 아니고 [roles]에 없음`이다(`Parameter`도 같다). `forward::Spellings`(역할 → 처음 철자)가 한 변환의 철자를 지니고, 한 역할이 다른 철자로 다시 오면 `Conflict`이고 세부는 `<역할> · <앞> / <뒤>`다. `operations`가 그것을 받는다(엄격한 변환과 초안은 파일 하나에 하나, `reconvert`는 그 슬롯에 하나). 거꾸로 `reverse::params_of`가 표의 철자를 쓴다.
- **다른 팩의 타입.** `values::member`가 항목의 타입을 `Registry::type_by_id`로 찾는다. 없으면 `Declaration`이고 세부는 `hbs_catalog::csv_unprovided`의 글이다(앞에는 없는 이름이 `Unresolved`, 다른 major가 `Conflict`였다. 그런 항목은 색인에 들지 않아 손 레지스트리에서만 닿았다). 그 행만 거절되고 초안에서는 `declaration` 자리다.
- **충돌의 세부.** `forward::lookup_problem`: 별칭을 둘 이상이 선언하면 `Conflict`이고 세부는 `<별칭> · <팩 판>, …`(`CsvCommands::origins_named`의 차례). `values::reverse_map`: 한 (타입, 멤버)에 맞는 항목이 둘 이상이면 `<멤버> · <팩 판>, …`. 앞에는 별칭이나 멤버만이었다.
- **시험.** `tests/csv_external`: `the_header_timeout_reads_as_the_time_column`, `zero_and_hexadecimal_numbers_are_plain_numbers`(계획이 `test 0`을 진단 없이 짓는다), `the_roles_table_reads_spellings_both_ways`, `a_map_entry_names_a_type_of_any_selected_pack`, `an_alias_of_two_packs_is_a_conflict_that_names_both`. `cells`의 단위 시험 `only_the_documented_headers_and_unambiguous_spellings_convert`.

### 계획의 낱말 (꾸러미 FU3-PLAN)

`hbs_plan::words`는 화면이 그리는 계획의 낱말을 줄을 바꿀 덩이째 준다(J67: 덩이는 계획이 구조로 준다). 단계 보기와 다이어그램은 이 덩이를 그대로 그리고 글을 쉼표나 단위 낱말로 다시 나누지 않는다. 계획 구간의 글을 짓는 곳은 이 모듈 하나다(꾸러미 FU3-KIT K1): 실행 보기와 조립도 위치 낱말과 시계 이름을 여기서 받는다. `hbs_plan`에 닿지 않는 크레이트(실행 보기)는 `hbs_workspace::plan_words`(이 모듈을 다시 내보낸 것)로 닿는다.

- `Words`: 덩이의 차례. `new()`, `word(덩이)`(줄을 바꾸지 않는 한 조각: 길이, 이유가 붙은 상태, 이름), `phrase(&'static str)`(빈칸마다 줄을 바꿀 수 있는 글자 그대로의 말. 수와 단위, 상태와 이유를 담지 않는다), `mark(표)`(마지막 덩이 끝에 붙는 `,` `:` 같은 표), `then()`(마지막 덩이 끝의 ` ·`), `and(words)`(` ·`와 다른 말), `chunks()`, `is_empty()`, `text()`(덩이 사이에 빈칸 하나). 구분자와 표는 앞 덩이에 붙으므로 줄이 ` ·`로 시작하지 않는다.
- `length(Length, Language) -> String`: 알려진 길이는 나누어떨어지는 가장 큰 단위(`3 s`, `200 ms`, `1500 us`, `7 ns`, 0은 `0 ms`), 모르는 길이는 `모름(장비 동작)` / `Unknown (device action)`, `모름(조건 대기)`, `모름(슬롯 n)`, `모름(사람의 답)`이다. 0으로 바꾸지 않는다.
- `POSITION: StatusWord`(= `StatusWord::Plan`, `계획` / `Plan`)와 `RELATIVE: Phrase`(`상대` / `Relative`): 모든 계획 구간의 위치 낱말과 시계 이름(`ux.md` 3절, 판정 51). 꾸러미 FU3-KIT 앞에는 `hbs_workspace`에 같은 값(`PLAN_POSITION`, `PLAN_CLOCK`)이 따로 있었다.
- `slot_unknown(SlotId, Language) -> String`: `모름(슬롯 n)` / `Unknown (slot n)`. 슬롯이 실행 때 주는 값이라 계획이 모르는 길이, 횟수, 값의 낱말이다. `length`의 슬롯 길이가 이 글이고, 단계 보기의 `repeat` 횟수(`반복 모름(슬롯 3)` / `Repeat Unknown (slot 3)`)와 슬롯 값, 다이어그램의 `반복 횟수 모름(슬롯 3)` / `Repeat count Unknown (slot 3)`도 이 글을 쓴다. 고정 낱말 `Unknown`의 대문자다(꾸러미 BB3-FIX-UI, BB3-UI F6. 앞에는 뷰가 `Repeat unknown (slot 3)`을 따로 지었다).
- `relative_length(Length, Language) -> Words`: `상대 · 3 s` / `Relative · 3 s`. 시계 이름 `RELATIVE`와 길이, 두 덩이다. 단계 보기의 Timeline 머리가 축의 길이를 이 낱말로 보인다(BB3-UI F6. 앞에는 영어에서 `relative · 3 s`였다). 단계 보기와 다이어그램의 머리 칸 `계획` / `Plan`은 `POSITION`이다.
- `anchored(StatusWord, Language) -> Words`: `계획 · 상대 · 기준 <기준>`. 모든 계획 구간의 머리이고, 뷰가 그 뒤를 잇는다(다이어그램의 자원 레인 `… · 기준 동작 지령 (start) · 슬롯 n`).
- `interval(StatusWord, Length, Language) -> Words`: `계획 · 상대 · 기준 <기준> · 길이 <값>`. 기준은 `ux.md` 3절의 기준 낱말(`ActionCommand`, `EndOfPreviousLine`, `EndOfCall`, `ConditionMet`, `WindowStart`)이다. `window_anchor(WindowAnchor) -> StatusWord`가 창의 기준 낱말이다.
- `window(WindowAnchor, delay, end, full, Language) -> Words`: 창의 글(설계 6.5절, `ux.md` 3절 「계획 구간의 기준」). 동작 아래 창은 끝과 지연을 응답에서 재고 지령부터 응답까지가 계획이 모르는 구간임을 말한다: `계획 · 상대 · 기준 동작 지령 · 응답 뒤 3 s까지 · 지령부터 응답까지, 모름(장비 동작)`, 지연이 있으면 `… · 응답 뒤 200 ms부터 1 s까지 · …` / `Plan · Relative · Anchor Action command · Until 3 s after the response · Command to response, Unknown (device action)`, `From 200 ms to 1 s after the response`. call 아래와 블록 자리의 창은 `계획 · 상대 · 기준 call 끝 · 길이 1 s · 시작 200 ms`다. `full`이면 끝에 ` · full`.
- `command_to_response(Language)`(`지령부터 응답까지, 모름(장비 동작)` / `Command to response, Unknown (device action)`)와 `hatched(Language)`(`빗금: …`): 빗금의 글. 상수 `RELATIVE`, `COMMAND_TO_RESPONSE`, `HATCHED`가 그 말이다.
- 한 곳(꾸러미 FU3-KIT K1): `hbs_workspace`의 `plan_length_text_in`, `plan_interval_text_in`, `PlanAnchor`, `PLAN_POSITION`, `PLAN_CLOCK`을 지웠다. 그 둘을 견주던 지킴 시험(단계 보기의 `the_plan_s_words_are_the_workspace_s_words`)도 거뒀다. 실행 보기(계획 재생의 머리 `계획 재생 · 계획`과 `계획 시간 · 상대 시계`), 조립(원문 보기의 `계획 · n줄`), 단계 보기, 다이어그램이 이 모듈의 `POSITION`, `RELATIVE`, `anchored`, `interval`, `window`를 쓴다. 시험: `src/words.rs`의 `the_head_of_a_plan_interval_is_its_position_clock_and_anchor`(두 언어), `a_person_line_s_interval_is_the_unknown_of_the_person_s_answer`(`hbs_workspace`의 `tests/derived/fx_ask2.rs`에서 옮김).

## P2-C · 실행 묶음의 계획 (계약 변경 P2-C, ADR 0058)

[ADR 0058](../adr/0058-run-suites.md)의 계획 몫이다. 묶음 파일의 복호는 `hbs_bench.md` 34절, 엔진의 정책은 `hbs_engine.md`의 「실행 묶음」이다. 구현은 꾸러미 SUITE-N1이다.

- **입력.** 복호한 묶음, 해석한 범위 파일(있으면), 항목의 파일을 항목 차례로, 레지스트리, 실행 프로필 하나. 프로필 축(`duts`나 여러 `--dut`)은 프로필마다 따로 계획한다(지금의 규칙).
- **범위 노드.** 묶음 범위는 계획의 맨 바깥 범위 노드다. 범위 파일의 파일 범위 `setup`은 그 노드의 준비, `teardown`은 정리다. 그 줄의 단계 참조는 범위 파일의 입력 다이제스트와 줄, 경로 `["suite","setup"]`·`["suite","teardown"]`(그 아래 `call:<줄>`, `iter:<i>`)다(`hbs_schema`의 경로 마디 `suite`, SUITE-N1). 항목 파일의 노드와 단계 참조는 묶음 밖에서 계획한 같은 파일의 것과 같다: 경로가 `file`로 시작한다.
- **차례.** 묶음 준비, 그다음 항목마다(항목 차례) 그 파일의 계획(파일 준비, 고른 테스트, 파일 정리), 그다음 묶음 정리. 항목의 `tags`와 `tests`는 그 파일에만 거는 선택이고 뜻은 `Selection`(계약 25) 그대로다. 묶음 실행의 `Selection` 전체는 비어 있다.
- **범위 파일의 규칙.** 범위 파일이 지닐 수 있는 것은 `uses`, `import`, 그룹, 파일 범위의 `setup`/`teardown`이다. `test`가 있으면 그 줄마다 `suite-scope-test`다(error, structure, 범위는 그 줄의 머리 키워드 `test`). 범위 파일의 `uses`와 그 준비·정리의 줄은 늘 적용되는 줄이다: 그 역할은 실행 프로필에 있어야 하고(4.10절의 역할 규칙), 결합의 모든 검사(한계, 단위, 자원, 안전 순서의 경고)를 받는다.
- **이름.** 범위 파일의 `let`과 그룹은 그 파일 안에서만 보인다. 항목 파일의 `$이름`이 범위 파일의 `let`을 가리키지 않는다(가리키면 지금처럼 `ref-unknown`). 범위의 보유는 묶음 정리까지 유지된다(16.10절의 범위 규칙을 바깥 노드에 그대로).
- **빈 항목.** 항목의 선택이 그 파일의 어느 테스트도 고르지 않으면 경고 `suite-entry-empty`다(warning, binding, 범위는 묶음 파일의 그 항목의 `file` 값). 그 항목의 파일 준비와 정리는 돌지 않는다(고른 테스트가 없는 파일과 같다).
- **입력과 다이제스트.** 계획이 읽은 입력은 `hbs_files.md` 41.2·41.3절의 차례다. 계획은 다이제스트를 계산하지 않는다(지금처럼 IO 계층이 준다).
- **진단 종류.** `PlanKind`에 `SuiteScopeTest`(`suite-scope-test`)와 `SuiteEntryEmpty`(`suite-entry-empty`)를 더한다. `PlanKind::ALL`의 선언 하나에 든다(꾸러미 BB3-FIX-PROP의 속성 시험이 그것으로 모든 종류를 안다).
- **손 기준.** `fixtures/s11/suites/refused/scope_test.suite.toml`과 `scope_test.hbt`, `scope_test.diag`(`suite-scope-test`의 위치와 범위). 받는 묶음은 `fixtures/s11/suites/project/suites/`이고 그 기대 기록이 `nightly.run.jsonl`, 계획 글이 `nightly.plan`이다(꾸러미 SUITE-N2).
- **계획 글(SUITE-N2).** `render`는 묶음의 계획에 5절의 `suite` 블록을 쓴다. SUITE-N1까지는 그 블록이 없어 묶음 범위의 준비·정리와 항목의 선택이 계획 글에 보이지 않았다.
- **구현(SUITE-N1).**
  - 표면: `build_suite(suite: &hbs_bench::suite::Suite, scope: Option<(&PlanInput, ProcedureLayers)>, entries: &[PlanInput], layers: &[ProcedureLayers]) -> Plan`과 같은 일을 `Assembly`로 하는 `build_suite_assembled(suite, scope: Option<&Assembly>, entries: &[Assembly])`. `Plan::suite() -> Option<&SuiteScope>`(묶음의 계획이 아니면 `None`), `Plan::suite_runs(selected) -> Option<&SuiteScope>`(선택 테스트 가운데 건너뛰지 않는 것이 있을 때만 묶음 범위가 돈다), `PlanKind::layer()`(`suite-scope-test`만 structure, 나머지는 binding).
  - `SuiteScope { name, stop_on, file: Option<u32>, setup, teardown, setup_step, teardown_step, selections, diagnostics }`: `file`은 범위 파일의 `Plan::files` 번호(범위가 없으면 `None`이고 준비·정리가 빈다), `setup_step`·`teardown_step`은 그 부분의 키워드 줄(`setup`, `teardown`)의 단계(경로 `suite`, `setup`·`teardown`)다. 엔진은 묶음 범위의 `enter`·`leave`와 그 범위의 해제 줄에 이 단계를 싣는다(`hbs_engine.md`의 「실행 묶음」의 단계: 첫 노드의 줄이 아니라 키워드 줄이다), `selections`는 항목마다의 선택(`Plan::scopes`의 차례), `diagnostics`는 묶음 파일 자체의 진단(`suite-entry-empty`, 범위는 묶음 파일의 것이라 `Plan::files`의 파일이 아니다). `into_runnable`은 이 진단도 본다(지금은 경고뿐이다).
  - 파일 차례: `Plan::files`는 항목의 파일과 그 닫힘이 먼저, 그다음 범위 파일의 것(항목에 없는 것)이다. 그래서 0번은 언제나 첫 테스트 파일이다. 결합은 범위 파일이 먼저다: 그 역할이 먼저 서고, 같은 역할을 다르게 묶은 항목 파일이 `role-conflict`다. 범위 파일은 선택 없이(모든 줄 적용) 묶고, 그 파일 범위의 경로 첫 마디를 `suite`로 짓는다(`Binder::file_root`). 범위 파일의 `test`는 계획의 테스트가 아니다: 결합은 하되(그 줄의 진단은 그대로) 버리고, 그 줄마다 머리 키워드에 `suite-scope-test`다.
  - 선택: `selected_tests`는 지금의 `Selection`과 그 테스트 파일 항목의 선택을 함께 본다(묶음 실행의 `Selection` 전체는 비어 있다). `ambiguous_names`는 항목마다 그 파일의 테스트 안에서 이름을 본다.
  - 적용되는 줄: 사전 점검(`Lines::applied`, `Lines::of`, `selection_uses_streams`)과 엔진의 맞춤(`hbs_engine` `fit`)은 묶음 범위가 돌 때 그 준비를 맨 앞, 정리를 맨 뒤에 넣는다.
  - 읽기: 묶음 범위는 선택 테스트 가운데 건너뛰지 않는 것이 하나라도 있을 때만 돈다(16.9절 S4의 파일 범위 규칙을 바깥 노드에 그대로). 빈 항목의 판단은 `selected_tests`와 같다: 건너뛰는 테스트도 고른 것이다.
  - 시험: `tests/suites`의 `a_test_in_the_scope_file_is_the_hand_finding`(`scope_test.diag`), `the_scope_file_is_the_suites_outermost_scope`(경로 `suite`, 파일 차례, 묶음 밖의 같은 파일과 같은 테스트와 파일 범위), `each_entry_selects_its_own_files_tests`(항목의 `tags`와 `test`, `suite-entry-empty`), `the_scope_files_roles_are_the_profiles`(범위 파일의 줄은 늘 적용).

## P2-C · 따르는 차원과 계산 출처 (계약 변경 P2-C, ADR 0059)

[ADR 0059](../adr/0059-calc-code-commands.md)의 결합 몫이다. 선언의 모델은 `hbs_catalog.md`의 「넓힌 코드 명령」, 실행은 `hbs_engine.md`의 「계산 코드 명령」이다. 꾸러미 CALC-N1이 구현했다.

- **`quantity` 인자.** 양인 값(리터럴, 양의 `$이름`, 양의 `$dut.` 값)을 받는다. 양이 아닌 값은 `value-type`이다. 그 호출에서 그 인자의 차원은 받은 값의 차원이다.
- **`like:<a>` 인자.** 받은 값의 차원이 그 호출에서 `<a>`가 받은 값의 차원과 같아야 한다. 다르면 그 인자의 값에 `dimension-mismatch`다. `<a>`의 값이 지적을 받았으면 따르는 인자는 보지 않는다(지적을 받은 값에 기대는 확인은 하지 않는다).
- **출력의 타입.** `like = "<a>"`의 출력은 `<a>`가 받은 값의 차원의 양이다. `like_unit = "<u>"`의 출력은 `<u>`가 받은 단위의 차원의 양이고, `<u>`의 값은 계획 때 아는 단위여야 한다(리터럴 단위나 단위인 `$dut.` 값). 실행 때의 `$이름`이면 `value-type`이다. `type`의 출력은 그 타입이다. 그래서 `let dv = call calc.abs_diff a=$v b=11900mV` 뒤의 `expect $dv <= 200 mV`는 전압끼리의 비교로 검사된다.
- **허용 오차 없는 `==`.** 출력이 `int`, `bool`, `text`, 열거인 코드 명령은 `==`를 허용 오차 없이 쓴다(`eq-needs-tolerance`는 양에만). `expect call calc.bits value=$reg mask=0xF0 shift=4 == 3`은 지적이 없다.
- **창.** 창 안의 `call`은 지금처럼 `source-not-sampled`다. 계산은 창 밖의 줄이다.
- **시뮬레이션.** `calc`의 명령은 `host_only`이므로 시뮬레이션의 사전 점검이 허락을 세운다(6.2.1절, D-8): 제품 자리의 `calc`가 이 PC에서 허락된 상태여야 한다. 허락하지 못하면 지금처럼 `code-host-unavailable`이다.
- **진단.** 이 절은 새 종류를 더하지 않는다(`dimension-mismatch`, `value-type`, 그리고 선언의 진단 `like-unknown`, `computed-mixed`, `computed-reaches-device`는 레지스트리의 것).
- **손 기준.** `fixtures/s11/calc/calc.hbt`(지적 없이 묶이고 돈다). 따르는 차원의 거부 사례는 CALC-N1이 결합 시험에 쓴다(`a=1V b=1A`의 `dimension-mismatch`, `like_unit`의 실행 때 단위).
- **구현(CALC-N1).** `call_arguments`(`expand.rs`)가 묶는다. `quantity` 인자는 `for each`의 값처럼 쓴 꼴로 타입을 얻어(`listed_value`) 양만 받는다. `like:<a>` 인자는 다른 인자를 다 묶은 뒤, `a`가 얻은 차원(`a`가 고정 차원이면 그 차원)의 양으로 묶는다: 쓴 양과 `$dut.` 값은 지금의 차원 대조, `$이름`은 그 이름의 양이 다른 차원이면 `dimension-mismatch`(지금의 `ref-type` 대신, 이 절의 규칙). `a`의 값이 지적을 받았거나 `a`가 쓰이지 않았으면 따르는 인자는 보지 않는다. 따르는 인자가 얻은 타입은 그 호출의 이름 표(`Named::Value`)에 실리고, 출력의 타입은 `output_type`이 그 표에서 푼다(`like`는 그 인자의 차원, `like_unit`은 그 `unit` 인자의 값인 단위의 차원). `like_unit` 인자가 실행 때의 이름(`PlanValue::Slot`)이면 그 값에 `value-type`이다. 이 판의 언어에서 `unit` 타입의 이름을 실행 때 채우는 길은 없다(읽기와 계산의 출력에 `unit` 타입이 없다): 이 규칙은 그 길이 생길 때를 위한 것이고 시험할 수 있는 입력이 없다.
- **시험(CALC-N1).** `tests/scenarios/binding/calc/`: 계산 출력의 타입(`$dv <= 200 mV`, 정수 출력의 `==`, `like_unit`의 차원, 계산 값을 받은 계산), 지적 일곱(`like:`의 다른 차원 셋: 쓴 값, 계산한 전류 `$i`, 그리고 `a`의 지적 뒤에 보지 않음, `quantity`의 수, 계산한 전압과 전류의 비교 둘, 양 출력의 허용 오차 없는 `==`). `calc.hbt`가 지적 없이 묶이고 도는 것은 `hbs_cli`의 `tests/calc/`가 본다.

## CALC-G · 계산 명령의 완성과 폼 (꾸러미 CALC-G, ADR 0059)

계산 코드 명령과 그 인자가 편집기의 완성 목록에 들고(8절), 값이 계산 명령의 출력인 `let` 줄이 명령 패널의 폼을 받는다(18.3절). 계약의 넓힘이 아니라 지금 계약의 자리에 코드 명령을 넣었다: 설계 5장의 범주(명령, 빠진 필수 인자, 그 차원의 단위, 열거 낱말, 타입이 맞는 값)와 그 차례 그대로다. 결합의 규칙은 위 「P2-C · 따르는 차원과 계산 출처」이고 완성은 그것을 다시 판정하지 않는다: 결합이 거부할 자리에는 후보를 내지 않을 뿐이다.

**완성(8절).**

- **`call` 줄.** `call` 뒤의 후보는 지금의 그룹(파일, 들여온 파일, 프로필의 절차, 레지스트리의 그룹 명령) 다음에 레지스트리의 코드 명령이다: 레지스트리의 차례, 이름마다 한 번, 후보 종류 `CandidateKind::Command`(새 갈래, `#[non_exhaustive]`라 더하기만이다), 도움말은 그 선언의 `help`. 코드 명령의 줄도 `call` 줄이다(4.10절).
- **값의 `call`.** `let NAME = call `과 창 밖의 `expect call ` 뒤에는 출력이 하나이고 그 이름의 명령이 하나인 코드 명령만 낸다(결합의 `call-output-unavailable`과 같은 규칙, 위 「observe.rs」의 `Operand::Call`). 창 안의 `let`과 `expect`, `always`, `never`, `wait until`, `watch`에는 `call`의 후보가 없다: 계산 출력은 표본의 순간이 없어 결합이 `source-not-sampled`로 거부한다.
- **인자.** `call NAME` 뒤(줄의 `call`이든 값의 `call`이든)는 레지스트리가 그 이름에 주는 명령 하나(코드 명령이나 팩의 그룹)의 인자다: 동작의 인자와 같은 규칙(줄이 쓰지 않은 필수 인자와 `NAME=` 패치, `NAME=` 뒤의 값). 파일의 그룹과 절차는 지금처럼 인자를 내지 않는다.
- **따르는 차원의 값.** `quantity` 자리는 숫자 뒤에 단위 표의 모든 단위(표의 차례), `$` 뒤에 양인 `$dut.` 값과 양인 `$이름`이다. `like:<a>` 자리는 그 줄이 `a`에 쓴 값의 차원으로 그 차원의 자리처럼 낸다: 쓴 양(`12V`), 프로필의 양인 `$dut.` 값, 위의 양인 `$이름`. `a`가 고정 차원이면 그 차원이다. `a`를 쓰지 않았거나 그 차원을 여기서 알 수 없으면 아무 후보도 없다(차원을 짓지 않는다). `unit` 자리는 단위 표의 단위다.
- **비교 값.** 창 밖 `expect call NAME … OP ` 뒤는 그 명령의 출력 하나의 타입의 값이다: 고정 단위는 그 차원, `like = "a"`는 `a`에 쓴 값의 차원, `like_unit = "u"`는 `u`에 쓴 단위의 차원(`unit=mA`면 전류).
- **`let`의 타입.** 코드 명령의 `call`을 읽는 `let`은 그 출력의 타입이다(위 4.10절의 15의 `$이름` 후보): 정한 타입, `like`는 따르는 인자에 쓴 양이나 위의 양인 `$이름`의 차원, `like_unit`은 쓴 단위의 차원. 그래서 `let i = call calc.diff a=1A b=2A` 뒤의 전류 자리에 `$i`가 나온다. 그 밖(그룹의 `call`, `$dut.` 값을 따르는 출력)은 지금처럼 내지 않는다.
- **팩의 표시.** 작업공간은 `Command` 후보에 그 명령의 팩을, 팩 명령(코드 명령, 그룹)의 인자와 열거 낱말에 그 명령의 팩을 단다(`hbs_workspace.md`의 「CALC-G」).

**폼(18.3절).** 규칙 1을 넓혔다: 값이 `call`의 출력인 `let` 줄의 폼은 그 `call`의 폼이다(`FormCommand::Call`, 칸은 그 명령의 `params`, 쓴 값은 그 `call`의 인자). 그 앞에는 `NotACommand`였다. 조건의 원천이 `call`인 줄(`expect call …`)은 지금처럼 18.3.1의 키워드 폼이다(비교 값의 칸): 한 줄에 두 폼을 짓지 않는다. 그런 줄의 명령 도움말은 「남은 것」이다.

- **구현.** `complete.rs`의 `commands`(코드 명령 후보), `call_arguments`, `call_source`(값의 `call`의 인자와 비교 값), `arguments_of`·`followed`·`written_type`(따르는 차원), `call_type`(`let`의 타입), `place_fits`(`quantity` 자리의 맞음). `form.rs`의 `called`(`call` 줄과 `let`의 `call`).
- **시험.** `tests/scenarios/binding/calc_g/`(손 계산 선언 `lab.diff`·`lab.bits`·`lab.capture`, 출력이 둘인 `lab.split`: `calc/`의 레지스트리): `a_call_names_the_code_commands_and_a_value_those_of_one_output`, `a_calls_arguments_and_their_units_follow_the_declaration`, `the_value_an_expect_compares_a_call_with_has_its_outputs_type`, `a_let_of_a_call_has_its_outputs_type`, `the_form_of_a_let_of_a_call_is_the_calls`. 기준 표 `fixtures::completion_cases()`는 그대로다(데모와 std 레지스트리에는 코드 명령이 없어 그 표의 답이 바뀌지 않는다).

## SLOT-C · 슬롯, 순서 기대, 끝 읽기의 계획 (계약 변경 SLOT-C, ADR 0067)

[ADR 0067](../adr/0067-slot-time-and-ordered-expectations.md)의 계획 몫이다(설계 6.5·6.6절). 꼴은 [hbs_script.md](hbs_script.md) 32절, 시간의 규칙은 [hbs_engine.md](hbs_engine.md)의 「SLOT-C」, CSV는 [scenario-csv.md](scenario-csv.md)의 「슬롯 시간과 순서 기대, 대응표 판 4」다. 결합과 투영은 꾸러미 SLOT-N1, `scenario_csv`는 SLOT-N3이 구현한다.

### 표면

SLOT-C가 둔 것(`hbs_plan::step_slot`, 계약 25의 평범한 자료. 아래 「SLOT-N1」이 고친 곳이 있다):

```rust
pub struct StepSlot { pub step: StepRef /* SLOT-N2 */, pub source: SourceMap, pub length: PlanValue, pub anchor: PlannedAnchor, pub entries: Vec<SlotEntry> }
pub enum PlannedAnchor { Start, Grid }                                      // + Copy
pub enum SlotEntry { Observer(Observer), Ordered(OrderedExpect), EndRead(EndRead), Let(PlanLet) }
pub struct OrderedExpect { pub key: ObservedKey, pub lines: Vec<Observer> }  // 머리 줄이 먼저, 그다음 then 줄
pub struct EndRead { pub step: StepRef, pub source: SourceMap, pub observation: Observation }
pub struct ObservedKey { pub role: Name, pub reading: Name, pub filters: Vec<(Name, PlanValue)> }
pub enum StepSlotError { NotInThisStage }                                   // SLOT-N1이 없앤다
pub fn observed_key(reading: &ObservedReading) -> Result<ObservedKey, StepSlotError>;   // 골격
```

SLOT-N1이 더한 것(SLOT-C 때 더하면 이 크레이트 밖의 구조체 식과 빠짐없는 `match`가 깨졌다): `PlanStep::slot: Option<StepSlot>`, `WindowEntry::Ordered(OrderedExpect)`(`within` 아래의 순서 기대), `PlanKind`의 일곱 갈래(아래)와 단계 거부 `not-in-this-stage`(아래 「SLOT-N1」), 투영의 슬롯(아래), `observed_key`의 본문. 짝짓는 소비자(`hbs_debug`, `hbs_engine`, `hbs_wire`, `hbs_view_steps`, `hbs_view_diagram`)는 판정 J177로 범위에 들었고, 새 갈래를 받는 데까지만 고쳤다.

### 결합

- **`slot` 줄.** `W`는 시간 값이다(값 자리의 시간과 같은 규칙: 리터럴, `$dut.` 값, 실행이 채우는 이름). 알려진 값이 0이면 `slot-length`다. 시간이 아니면 지금의 값 진단이다.
- **기준점(`PlannedAnchor`).** 같은 노드 목록(테스트 본문, 그룹 본문, 반복의 본문)에서 바로 앞 노드가 `slot`이 있는 `step`이면 `Grid`, 아니면 `Start`다. 테스트의 첫 step, 반복의 본문의 첫 step(회차마다 다시 시작, 가정 A6)은 `Start`다. 실제 기준점(넘김 뒤, 끝 읽기 뒤, 일시 정지 뒤)은 엔진이 정한다.
- **아래 줄.** 판정 줄과 `let`은 창의 줄과 같은 규칙으로 묶는다(`Observer`, `PlanLet`). `then` 줄들과 그 머리 줄은 `OrderedExpect` 하나가 되고 `key`는 머리 줄의 열쇠다. 끝 읽기는 `EndRead`이고 관측은 레벨이다.
- **열쇠(`observed_key`).** 사건 읽기의 (역할, 읽기, 읽기의 인자 전부의 값)이고 인자는 이름의 차례다. 값은 해석한 값으로 견준다: `0x100`과 `256`은 같고, `$dut.` 값과 선언된 기본값은 그 값으로 견주며, 실행이 채우는 이름은 같은 이름끼리만 같다. 뒤에 바뀜(판정 J177, 꾸러미 SLOT-N1): SLOT-C는 「타입이 `filter`로 선언한 인자, 읽기의 선언 차례」라 썼다. 고정된 시그니처 `observed_key(reading: &ObservedReading) -> ObservedKey`가 받는 `ObservedReading`은 쓴 인자와 선언된 기본값을 쓴 차례로 지닐 뿐 선언의 차례도 인자가 거르는 것인지도 모르므로, 인자 전부를 이름 차례로 견준다. 그래서 쓴 차례가 달라도 같은 열쇠이고, 파생 읽기(`console.number`)의 `pattern`·`unit`도 열쇠에 든다(다른 패턴은 다른 스트림이다).
- **시간선(투영).** `ProjectedKind::Step`이 슬롯을 지닌다: 길이(`Length`), `PlannedAnchor`, 판정 표지(`ProjectedMark`: 순서 기대의 자리 k와 끝 읽기를 가르는 갈래를 `MarkMode`에 더함). 잇닿은 슬롯의 사슬에서 k번째 슬롯은 사슬의 첫 슬롯의 시작에서 앞 슬롯들의 W 합만큼 뒤다. 슬롯 step의 동작 눈금은 그 레인 안에 선다. 길이를 모르면(`$`의 값) `Length::Unknown(LengthUnknown::Slot(...))`이다.
- **계획 글(5절).** `step` 노드 아래 첫 줄로 `step_slot ` 값 ` ` (`start` | `grid`) 자리, 그 아래 슬롯의 줄: 판정(5절의 꼴), 순서 기대는 머리 판정 줄 아래 `then ` 관측 자리, 끝 읽기는 `expect ` 관측 ` at end` 자리, `let`. `within` 아래의 순서 기대도 같은 `then` 줄이다. 판은 `hbs-plan 1` 그대로다(슬롯이 없는 계획의 바이트는 바뀌지 않는다).

### 진단 (4.12절의 표에 SLOT-N1이 더함)

| 종류 | 심각도 | 언제 | 범위 |
|---|---|---|---|
| `slot-length` | error | `slot`의 알려진 길이가 0이다 | 길이 값의 범위(수와 단위) |
| `slot-overrun` | error | step 맨 위(반복과 `call` 밖) `wait D` 줄들의 알려진 D 합이 알려진 W 이상이다. 실제 시계에서 반드시 넘긴다. 실행이 채우는 값이 하나라도 있으면 보지 않는다 | `slot` 줄의 길이 값의 범위 |
| `then-other-source` | error | `then` 줄의 열쇠가 머리 줄의 열쇠와 다르다 | `then` 줄의 원천(`역할.읽기`와 인자들) |
| `then-needs-event` | error | 순서 기대의 읽기가 레벨이다 | `then` 줄의 원천 |
| `at-end-needs-level` | error | 끝 읽기의 읽기가 사건이다 | `expect` 줄의 원천 |
| `ask-in-slot` | error | `slot`이 있는 step의 줄(반복 안 포함), 또는 그 step에서 부른 그룹이 줄 차례로 처음 가진 사람의 줄이 `ask`인 `call` 줄(`ask-while-watching`과 같은 규칙) | 그 줄의 노드 범위 |
| `operator-in-slot` | error | `ask-in-slot`과 같고 사람의 줄이 `operator`다 | 그 줄의 노드 범위 |

모두 결합 층(`binding`)이다. 그 줄에는 노드가 없다.

### SLOT-N1 (구현 꾸러미)

SLOT-C 뒤의 단계(해석기가 새 줄을 읽지 않던 때)는 끝났다. 한 것:

- **결합.** `PlanStep::slot`이 선다(`step_block`). 슬롯 아래 줄은 창의 줄과 같은 함수(`observe.rs`의 `entries`, 창이면 닻이 있고 슬롯이면 없다)로 묶는다. 그래서 `window-from-send`, `stimulus-unconfirmed`는 슬롯 아래에 서지 않고 `needs-hold`는 선다. 길이가 묶이지 않거나 `slot-length`이면 그 step에는 노드가 없다(줄의 지적이 까닭을 말한다). 일곱 종류가 위 표와 4.12절의 표대로 선다.
- **기준점.** 목록(테스트 본문, step, 그룹 본문, 반복 본문)의 줄을 묶을 때 바로 앞의 계획 노드가 슬롯이 있는 step이면 `Grid`다(`Binder::listed_line`). 계획 노드가 없는 줄(묶이지 않은 줄)은 세지 않는다.
- **`observed_key`.** 골격의 `StepSlotError`(갈래 `NotInThisStage` 하나)를 지웠고 `observed_key(reading: &ObservedReading) -> ObservedKey`다. 열쇠의 인자는 `ObservedReading::args` 전부(사건의 거르는 인자, 파생 읽기는 그 입력)이고, 값은 해석한 값(`PlanValue::Literal`; `$dut.` 값과 선언된 기본값도 그 값)이며, 차례는 이름의 차례다. `ObservedReading`은 쓴 차례와 기본값을 지닐 뿐 선언의 차례를 모르므로, 쓴 차례가 달라도 같은 열쇠가 되게 한 차례로 줄 세운다.
- **계획 글.** `step` 노드 아래 첫 줄 `step_slot <값> (start | grid)`, 그 아래 슬롯의 줄(판정 줄, 순서 기대의 머리 줄과 그 아래 `then <관측> <자리>`, `expect <관측> at end <자리>`, `let`). `step_slot` 줄에는 자리가 없다: `StepSlot`은 그 줄의 원천 위치만 지니고 단계 참조를 지니지 않았다(SLOT-N2가 `step`을 더했고 계획 글은 그대로다).
- **사전 점검.** 슬롯 아래 줄이 읽는 것(판정 줄, 순서 기대의 줄, 끝 읽기, `let`)도 줄이 쓰는 멤버다(6.2절의 쌍둥이 항목 점검). 시험: `tests/preflight`의 `a_reading_under_a_slot_without_an_entry_cannot_simulate`.
- **완성.** `slot`은 step의 첫 줄 자리에서만, `then`은 창이나 슬롯 아래의 `for`·`at end` 없는 사건 `expect` 아래에서만 낸다(사건인지는 역할 타입의 읽기 선언으로 본다). 슬롯 아래 조건은 창 안의 조건처럼 사건도 낸다. 키워드 폼(`form/keyword.rs`)은 `slot`(길이)과 `then`(조건)의 폼을 준다.

회차 2(판정 J177):

- **`WindowEntry::Ordered`.** `within` 아래의 순서 기대가 창의 항목이다. 계획 글은 창 아래에 머리 줄, 그 아래 `then` 줄이다. 사전 점검은 그 줄들이 읽는 것도 센다.
- **투영의 슬롯.** `ProjectedKind::Step { title, slot: Option<ProjectedSlot>, parts }`이다. `ProjectedSlot { source, length: Length, anchor: PlannedAnchor, from: Length, marks: Vec<ProjectedMark> }`의 `from`은 사슬의 첫 슬롯의 시작에서 이 슬롯의 시작까지다: `Start`는 0, `Grid`는 같은 목록의 바로 앞 부분(슬롯 step)의 `from`과 길이의 합이고, 둘 가운데 모르는 것이 있으면 그 처음의 까닭으로 `Unknown`이다. `marks`는 슬롯 아래 줄 차례이고, 순서 기대는 줄마다 표식 하나다. `MarkMode`의 두 갈래: `Ordered { ordinal: u32 }`(순서 기대의 k번째 줄, 머리 줄이 1. 창의 순서 기대도 이 갈래다), `EndRead`(끝 읽기). 시험: `tests/slot_plan`의 `the_projection_of_the_slots_is_the_hand_timeline`(`slot.timeline`의 다섯 칸 모두).
- **단계 거부 `not-in-this-stage`(이 단계에 없음). SLOT-N2가 없앴다(아래 「SLOT-N2」).** SLOT-N2가 병합되기 전까지 엔진은 슬롯, 순서 기대, 끝 읽기를 돌리지 않는다. 그래서 결합이 묶인 `slot` 줄마다(그 노드 범위), 그리고 `within` 아래 순서 기대의 머리 `expect` 줄마다(그 노드 범위) 오류 `not-in-this-stage`(`PlanKind::NotInThisStage`, 층 `binding`)를 낸다. 끝 읽기는 슬롯 아래에만 서므로 그 슬롯의 지적이 덮는다. 글은 `쓸 수 없음(이 단계에 없음): 엔진이 슬롯 시간, 순서 기대, 끝 읽기를 아직 돌리지 않는다. 이 계획은 어느 대상에서도 시작하지 않는다`(고정 낱말 `쓸 수 없음(이유)`, 이유는 단계 표지의 낱말). 오류이므로 `into_runnable`이 거부하고, 돌 수 있는 계획을 받는 모든 길(시뮬레이션, 벤치, 디버그, 사전 점검)이 시작하지 않으며 `hbs run`은 그 진단으로 `refused` 줄을 쓴다(6.1절). 이름은 단계 골격의 표지 `NotInThisStage`(`tools/policy/names.json`의 `stageStubMarker`)이므로 단계 끝의 전체 gate가 그것이 남지 않았는지 본다. 엔진도 그런 계획을 받으면 시작하지 않는다(`hbs_engine.md`의 「SLOT-C」). **SLOT-N2가 슬롯을 돌리면서 이 종류와 그 거부를 없앤다.** 구조 편집(`hbs_workspace`의 삽입 검사)은 이 종류를 넣은 줄의 오류로 세지 않는다: 쓰는 것은 되고 문제 목록이 거부를 보인다. 시험: `tests/slot_plan`의 `a_plan_with_a_slot_or_an_ordered_expectation_is_not_in_this_stage`, `hbs_engine`의 `tests/fitting`의 `a_plan_with_a_slot_is_not_in_this_stage`. `plan-refused.diag`(SLOT-C의 손 기준)는 이 종류를 들지 않으므로 그 시험은 이 종류를 빼고 견준다.

### SLOT-N2 (엔진이 슬롯을 돌림)

- **단계 거부를 없앰.** `PlanKind::NotInThisStage`(철자 `not-in-this-stage`)와 그 글을 없앴다. 슬롯, 순서 기대, 끝 읽기가 든 계획은 다른 지적이 없으면 돌 수 있다(`into_runnable`). 종류는 85개다. 구조 편집의 삽입 검사가 이 종류를 빼던 예외도 없앴다(`hbs_workspace`의 `form/author.rs`).
- **`StepSlot::step`.** `slot` 줄 자체의 단계 참조(`StepRef`: 그 step의 경로와 `slot` 줄의 줄 번호)다. 엔진이 기록의 `slot` 줄과 넘김 `prepare`의 `overrun.step`에 그 값을 쓴다. 결합이 줄의 자리를 정하는 함수(`place`)가 원천 위치와 함께 준다.
- **시험의 픽스처.** `fixtures::runnable_despite_findings`(지적이 있어도 돌 수 있는 계획을 만들던 도움, 엔진의 단계 거부 시험만 썼다)를 없앴다.
- 시험: `tests/slot_plan`의 `a_plan_with_a_slot_or_an_ordered_expectation_is_runnable`(손 파일 `syntax/slot.hbt`가 `uses`의 타입으로 묶여 오류도 풀리지 않은 것도 없음. 손 파일 `csv/d_same_slot.hbt`가 프로필 `gw`로 지적 없이 묶여 돌 수 있음).
### 손 기준과 시험

| 파일 | 판 | 무엇 |
|---|---|---|
| `fixtures/s13/slot/syntax/plan-refused.hbt`, `plan-refused.diag` | `hbt 1`, `hbs-diag 1` | 일곱 종류의 사례(역할은 `can` 둘). `plan-refused.diag`는 그 파일의 결합 진단 전부다 |
| `fixtures/s13/slot/plan/slot.timeline` | `hbs-slot-plan 1` | `syntax/slot.hbt`의 슬롯 step마다: 테스트 줄, `slot` 줄, W, 기준점, 사슬 안의 구간 |
| `fixtures/s13/slot/project/duts/gw.dut.toml` | `schema = 1` | 사실 자료 A.4의 DUT(역할 `BUS_A`·`BUS_B`·`BUS_C`, 타입 std `can`) |

- SLOT-C의 시험 `tests/slot_skeleton`은 SLOT-N1이 `tests/slot_plan`으로 바꾸었다: `the_key_is_the_role_the_reading_and_the_values_of_the_arguments`(열쇠의 사례), `the_binding_findings_of_the_slot_forms_are_the_hand_table`(`gw`의 역할을 손으로 쓴 프로필과 std 레지스트리로 묶은 결합 진단이 `plan-refused.diag`와 바이트로 같음), `the_slots_of_the_plan_are_the_hand_timeline`(계획의 슬롯이 `slot.timeline`의 줄마다 테스트 줄, `slot` 줄, W, 기준점이고, 구간이 계획의 길이로 이어짐), `the_slot_of_the_hand_file_holds_its_lines`, `a_slot_after_a_slot_step_of_the_same_list_is_on_the_grid`, `an_overrun_is_said_only_of_known_waits_at_the_top`, `the_completion_offers_slot_and_then_at_their_places`, `the_plan_text_shows_the_slot_and_its_lines`. 결합의 속성 시험(`tests/scenarios/binding/properties`)의 `every_slot_form_keeps_the_properties_alone_and_in_a_slot_step`이 슬롯의 꼴을 홀로, 슬롯 step 안에서 견준다.

## RSP 가상 타깃의 binding 검사 (꾸러미 REV-DBG-N, ADR 0068)

[hbs_bench.md](hbs_bench.md) 36.3절의 구현이다. 모듈은 `src/descriptor/rsp.rs`이고 크레이트 뿌리에서 낸다.

```rust
pub fn validate_rsp_peer(
    peer: &hbs_bench::descriptor::rsp::RspPeer,
    types: &[DeviceType],
    groups: &[Name],
    units: &UnitTable,
) -> Decoded<RspBinding>;

pub struct RspBinding {
    pub settings: Vec<(Name, Value)>, // given.settings, 파일 차례
    pub target: Vec<(Name, Value)>,   // given.target, 파일 차례
    pub inputs: Vec<GivenValue>,      // given.inputs, 파일 차례
}
pub struct GivenValue { pub member: Name, pub parameter: Name, pub value: Value }
```

- `types`가 정확히 `debugger@1` 하나가 아니면 `framing`에 진단 하나만 내고 다른 것은 보지 않는다. RSP 가상 타깃은 `debugger@1`에만 답한다.
- `given.settings`·`given.target`의 글은 상대의 그 키 스키마의 타입으로 `hbs_catalog::read_setting_value`로 읽는다(스키마의 `default`와 같은 읽기). `given.inputs`의 글은 그 매개변수의 타입으로 `hbs_catalog::read_typed_value`로 읽는다. 그래서 글 타입의 값은 `'"counter"'`처럼 따옴표 안의 글이다.
- 멤버는 드라이버가 제공하는 그룹 안의 동작이나 읽기여야 하고, 매개변수는 그 멤버의 것이어야 한다(아니면 그 키에). 읽지 못한 값은 그 값에.
- `order.declarations`와 `order.prime`의 이름은 제공 동작이어야 한다(아니면 그 이름에). 제공 동작 가운데 `declarations`에 없는 것이 있으면 `declarations_range`에, 동작 있는 안전 위치가 `prime`에 빠지면 `prime_range`에, 그 밖의 위치는 그 열쇠에.
- 진단은 모두 `template-type`(binding)이고 범위 차례다. 하나라도 있으면 값이 없다.
- 시험은 `hbs_cli`의 `packs::testing::tests`다: 손 팩의 값(`the_rsp_peer_pack_decodes_and_binds_to_debugger_and_the_template_carries_it`)과 `fixtures/s14/debugger/peer-decode.cases`의 binding 사례 일곱(`each_decode_case_has_exactly_its_hand_findings_in_order`).

## SLOT-N3 · 슬롯의 CSV 변환 (꾸러미 SLOT-N3, ADR 0067)

`scenario_csv`가 [scenario-csv.md](scenario-csv.md)의 「슬롯 시간과 순서 기대, 대응표 판 4」를 구현한다. 공개 표면(`convert`, `draft`, `reconvert`, `Format::csv_table`, `Reason`, `Refusal`, `CsvRow`, `Draft`)은 그대로다.

- **앞(`forward`).** 테스트마다 `test N` 다음 줄이 `  on fail continue`다(엄격, 초안 모두). 슬롯의 꼴은 `shape`가 정한다: 기대가 없고 W가 직접 대기 합 이하이면 맨 step, 그 밖이면 `slot W ms`(깊이 0) 아래 기대 줄(깊이 1, 같은 열쇠의 뒤 행은 `then`으로 깊이 2), 이어서 동작·대기·`call` 줄(깊이 0)이다. 기대가 있는데 직접 대기 합이 W 이상이면 슬롯의 모든 행이 `Timing`(「직접 대기가 슬롯의 창을 채움」)이다. 지금까지의 끝의 `wait <남은>` 줄과 「동작과 기대가 섞임」, 「끝의 수준 읽기」, 「사건 둘」의 거부는 없다. `Operation`이 사건 기대의 열쇠(`values::Key`: 역할, 읽기, 쓴 인자와 선언된 기본값의 해석한 값, 이름 차례)를 지닌다.
- **거꾸로(`reverse`).** 머리에 `on fail continue`가 없는 테스트는 `test` 줄이 `Structure`다(그 머리 줄 자체는 행이 아니다). 맨 step의 줄은 지금처럼 행이고 시간 칸은 0이다. 블록 자리의 `within`은 그 줄이 `Structure`이고 아래 줄은 보지 않는다(그 줄들의 주석도 떠도는 주석으로 거부하지 않는다). `slot` step은 동작·대기·`call` 행(시간 칸 W)을 줄 차례로, 이어서 슬롯 아래 기대 행(동작 행이 있으면 0, 없으면 W)을 줄 차례로 쓴다. 기대 행은 사건 `expect`·`then`(`observe = "event"`), `expect … at end`(`level-end`), 조건 없는 사건 `never`(`absent`)다. 그 밖의 거부와 세부는 [scenario-csv.md](scenario-csv.md)의 「SLOT-N3 (구현)」이다. `CsvRow::source`의 앞 줄은 `slot` step의 행이면 `slot` 줄이다.
- **초안과 다시 변환.** 초안의 테스트 머리도 `on fail continue`다. `timing` 자리는 기대가 있는데 직접 대기 합이 W 이상인 슬롯의 행이다. 다시 변환이 쓰는 슬롯의 줄에 `slot` 머리 줄이 든다(자리 줄의 들여쓰기, 슬롯 아래는 파일의 한 단위 더).
- **계획 시간선.** 앞 방향의 결과를 `build`와 `project`로 묶은 시간선이 손 기준 `restated/timing.txt`(`hbs-csv-timeline 2`, 열 `slot=`)와 같고, `.hbt` → CSV → `.hbt`에서 같다(`tests/scenario_csv`의 `hand_pair_and_planner_agree_in_both_directions`, `tests/csv_slot`의 `the_plans_timeline_is_the_same_in_both_directions`). 슬롯 step의 끝은 시작에 W와 직접 대기 합 가운데 긴 것을 더한 것이다. SLOT-N2 전에는 그 계획에 `not-in-this-stage`가 서고 시험은 그 종류만 받는다.
- **시험.** `tests/csv_slot`(새), `tests/scenario_csv`, `tests/csv_draft`, `tests/csv_external`. s7의 기대는 `fixtures/s13/slot/csv/restated/`를 읽는다. `hbs_plan::fixtures::TEXT_CSV_ACTION_EVENT_HBT`(`src/fixtures`, 이 꾸러미의 범위 밖)는 얼린 s7 파일 그대로이고, 변환 결과와 견주는 시험은 `restated/action-event.hbt`를 직접 읽는다.

## P3-C1 · 세션, 핸들 읽기, 집계, 비밀의 계획 (계약 변경 P3-C1, ADR 0061, ADR 0062)

[ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md)과 [ADR 0062](../adr/0062-secrets-and-masking.md)의 계획 몫이다(설계 5장의 정적 검사, 6.3·6.4·6.6·6.7절). 꼴은 [hbs_script.md](hbs_script.md) 33절, 선언은 [hbs_catalog.md](hbs_catalog.md)의 「P3-C1」, 쌍둥이는 [hbs_sim.md](hbs_sim.md)의 「P3-C1」이다. 결합, 정적 검사, 계획 글, 투영, 완성은 꾸러미 P3-N1이 구현한다.

### 표면

P3-C1이 둔 것(`hbs_plan::session`, 계약 25의 평범한 자료):

```rust
pub struct PlanSessionStart { pub role: Name, pub session: Name, pub args: Vec<(Name, PlanValue)>, pub slot: SlotId, pub windows: Vec<PlanWindow> }
pub struct PlanUpdate { pub slot: SlotId, pub args: Vec<(Name, PlanValue)>, pub windows: Vec<PlanWindow> }
pub struct HandleRead { pub slot: SlotId, pub role: Name, pub session: Name, pub field: HandleField, pub poll_period: Option<Nanos> }
pub enum HandleField { State, Field(Name) }
pub enum SecretSource { Stored(Name), Sensitive(SlotId) }
pub enum SessionPlanError { NotInThisStage }                                    // P3-N1이 없앤다
pub fn capture_items(max_rate: &Quantity, held: Nanos) -> Result<u64, SessionPlanError>;   // 골격
```

P3-N1이 더할 것(P3-C1 때 더하면 이 크레이트 안의 빠짐없는 `match`가 뜻 없는 갈래를 받는다): `PlanNodeKind::StartSession(PlanSessionStart)`, `PlanNodeKind::Update(PlanUpdate)`, `ObservedSource::Handle(HandleRead)`, `PlanValue::Secret(SecretSource)`(셋 다 `#[non_exhaustive]`라 이 크레이트 밖의 `match`는 깨지지 않는다. 그 와일드카드 갈래가 새 갈래를 받는 자리는 P3-N1이 훑어 보고한다), 민감한 `let`의 표지(`PlanSlot`에 멤버를 더할지 슬롯 목록을 따로 둘지는 P3-N1이 정한다), 아래의 결합 진단, `capture_items`의 본문, 단계 거부.

### 결합

- **원천의 첫 이름.** 조건과 `let`의 원천 `X.Y[.Z]`에서 `X`가 그 줄에서 보이는 핸들(4.10절의 15: 같은 범위의 `start … as X`)이면 핸들 읽기다. 아니면 지금처럼 역할이다. 핸들 이름은 역할 이름과 같을 수 없으므로(`handle-is-role`) 두 읽기가 겹치지 않는다.
- **핸들 읽기.** `X`가 스트림 핸들이면 `handle-not-session`(범위: 원천의 첫 이름)이다. 세션 핸들이면 `h.state`는 `HandleField::State`(필드 타입은 `hbs_catalog::session::state_field()`, 레벨, 폴 주기 없음)이고 `h.<f>`는 세션의 필드 `f`(없으면 읽기의 필드와 같은 `field-unknown`, 레벨, 폴 주기는 세션의 `poll_period`)다. 읽기의 인자(`h.sent id=1`)는 `arg-unknown`이다: 핸들 읽기에는 인자가 없다. 핸들 읽기는 레벨의 모든 규칙(창의 표본, `needs-hold`, `order-on-word`, 약한 근거)을 따른다. 순서 기대의 줄이면 `then-needs-event`(그 줄의 원천)다. 끝 읽기와 `watch`는 받는다.
- **세션의 `start`.** `start ROLE.NAME … as h`의 `NAME`은 역할 타입의 스트림이나 세션이다(없으면 지금의 `member-unknown`의 자리). 세션이면 `PlanSessionStart`이고 인자는 동작 줄의 인자처럼 묶는다(타입, 단위, 범위, 기본값, 주 인자, 한계 대상 인자의 `limit-exceeded`·`limit-unbound`). 그 아래 창의 닻은 `WindowAnchor::Action`이다.
- **`update h`.** `h`는 보이는 핸들이다(아니면 차례의 검사가 `stop-without-start`). 스트림 핸들이면 `handle-not-session`(범위: 핸들 이름)이고, 보이지 않거나 스트림인 핸들의 줄은 인자를 보지 않는다. 인자마다: 세션의 인자가 아니면 `arg-unknown`, 인자이지만 세션의 `update`에 없으면 `update-not-allowed`(범위: 인자 이름). 인자가 하나도 없으면 `update-not-allowed`(범위: 핸들 이름). 값은 세션의 그 인자처럼 묶는다(한계 포함). 창의 닻은 `Action`이다.
- **표 인자.** `table` 인자의 값은 `'경로'`다(`path-needs-raw`, 6.3절). 표 파일의 바이트는 실행 입력의 일부이고 그 길(`PlanInput`의 멤버, 입력 다이제스트의 줄)은 P3-C2가 적는다. 입력에 그 파일이 없으면 `table-file-missing`, 머리 행이 선언한 열과 다르거나 칸이 그 열의 타입으로 읽히지 않거나 행이 `MAX_TABLE_ROWS`를 넘으면 `table-file-invalid`(범위: 경로 값)다.
- **집계 읽기.** 레벨 읽기처럼 묶는다. `over` 인자는 기본값이 없으면 필수다(`arg-missing`). 새 지적은 없다.
- **비밀.** `$secret.<이름>`은 `PlanValue::Secret(SecretSource::Stored(이름))`이다. `secret` 인자의 값은 비밀 참조, 민감한 이름(`let`이 민감한 읽기를 받은 이름: `SecretSource::Sensitive`), 그룹 안의 `secret` 인자(`param key secret`의 `$key`)뿐이다. 그 밖(글자 그대로의 값, `$dut.` 값, 다른 이름)은 `secret-literal`(범위: 그 값)이다. 비밀 참조, 민감한 이름, 그룹의 `secret` 인자가 `secret`이 아닌 자리(다른 인자, 조건의 양쪽, `let`의 원천, `ask`·`operator`의 글, `for each`의 값, 횟수와 시간)에 서면 `secret-flow`(범위: 그 값)다. 민감한 읽기를 판정 줄이 바로 읽는 것은 받는다(판정은 남고 값은 기록에서 표지다).
- **`handle-is-role`.** `start … as h`의 `h`가 그 파일의 `uses` 역할 이름이거나, 그룹 안에서 그 그룹의 역할 인자 이름이면 오류다(범위: 핸들 이름). 그 줄에는 노드가 없고 핸들을 잡지 않는다.

### 차례가 있는 검사 (4.13절을 넓힘)

4.13.1절의 차례(줄의 차례, 실패 뒤의 갈래는 보지 않음, 테스트마다 파일 `setup`이 남긴 상태)에 더한다.

- **잡힘.** 세션의 `start`는 핸들을 잡는다(스트림과 같다). 같은 역할에서 같은 세션 선언의 잡힌 핸들이 그 `max_live`보다 많아지는 `start`는 `session-max-live`(범위: 그 `start`의 핸들 이름)이고, 그 줄에는 노드가 없으며 그 핸들은 잡히지 않는다.
- **잡힌 핸들만.** `update h`와 `h.<필드>`는 그 자리에서 `h`가 잡혀 있어야 한다(아니면 `stop-without-start`, 범위: 핸들 이름). `h.state`는 그 앞에 `h`를 지은 `start`가 있으면 된다(멈춘 뒤에도: 엔진의 마지막 앎을 읽는다, `attach`와 같다). `watch`의 핸들 읽기는 `watch`가 무장되는 자리(테스트 `setup` 뒤)의 상태로 본다.
- **켜 둔 채 끝남.** `left-held`는 세션 핸들도 센다(스스로 끝나는 세션도: 그 끝을 계획은 모른다).
- **스스로 끝나지 않는 세션.** `ends = "until_stop"`인 세션의 `h.state == finished`(비교 `==`, 낱말 `finished`)는 `session-never-finishes`(범위: 낱말 `finished`)다. 그 조건은 참이 될 수 없다.
- **아티팩트 없는 `attach`.** 아티팩트를 선언하지 않은 세션의 `attach h`는 경고 `attach-no-artifact`(범위: 핸들 이름)다. 붙일 것이 없다.
- **잡기의 어림(`capture-lines-exceeded`).** `max_rate` R을 선언한 스트림의 `start`마다, 그 줄부터 그 핸들을 닫는 첫 `stop`(없으면 범위의 끝)까지 차례의 길에서 확실한 시간 T를 더한다: 알려진 `wait D`, `slot W`, `within … full`의 길이(반복은 알려진 횟수만큼 곱한다. `wait until`의 기한, 실행이 채우는 값, 동작의 시간은 세지 않는다). `capture_items(R, T)`(R × T를 내린 수)가 호출자가 주는 첨부 파일의 줄 상한(`hbs_record::MAX_RECORD_LINES`, `record-lines-exceeded`와 같은 길: P3-N1이 `warn_record_lines`를 넓힌다)보다 크면 경고다(범위: 그 `start`의 핸들 이름). 아래쪽 어림이고 계획을 거절하지 않는다.

### 진단 (4.12절의 표에 P3-N1이 더함)

| 종류 | 심각도 | 언제 | 범위 |
|---|---|---|---|
| `handle-is-role` | error | 핸들 이름이 역할 이름(그룹 안에서는 역할 인자의 이름)이다 | 핸들 이름 |
| `handle-not-session` | error | 스트림 핸들의 `update`나 읽기 | 핸들 이름 |
| `update-not-allowed` | error | 세션의 `update`에 없는 인자, 또는 인자 없는 갱신 | 인자 이름, 없으면 핸들 이름 |
| `session-never-finishes` | error | `until_stop` 세션의 `h.state == finished` | 낱말 `finished` |
| `session-max-live` | error | 같은 역할에서 한 세션 선언의 잡힌 핸들이 `max_live`를 넘는다 | 그 `start`의 핸들 이름 |
| `attach-no-artifact` | warning | 아티팩트를 선언하지 않은 세션의 `attach` | 핸들 이름 |
| `capture-lines-exceeded` | warning | 잡기의 어림이 첨부의 줄 상한을 넘는다 | 그 `start`의 핸들 이름 |
| `secret-literal` | error | 비밀 인자의 값이 비밀이 아니다 | 그 값 |
| `secret-flow` | error | 비밀이나 민감한 값이 비밀 인자 밖에 선다 | 그 값 |
| `table-file-missing` | error | 표 인자의 파일이 실행 입력에 없다 | 경로 값 |
| `table-file-invalid` | error | 표 파일의 머리 행, 칸, 행 수가 선언과 맞지 않는다 | 경로 값 |

- 모두 결합 층(`binding`)이다. 오류인 줄에는 노드가 없다. 넓힌 종류: `stop-without-start`(`update`와 필드 읽기), `left-held`(세션 핸들), `then-needs-event`(핸들 읽기), `limit-exceeded`·`limit-unbound`(세션의 시작과 갱신의 인자), `arg-unknown`(갱신의 인자, 핸들 읽기의 인자).
- **단계 거부 `not-in-this-stage`.** 엔진(P3-N2)과 호스트(P3-N4, P3-N6)가 돌리기 전까지 P3-N1의 결합은 묶인 세션의 `start`, `update`, 핸들 읽기, 집계 읽기, 비밀 참조, 표 인자의 줄마다(그 노드 범위) 오류 `not-in-this-stage`를 낸다(「SLOT-C」의 SLOT-N1 회차 2와 같은 꼴과 글, 이유만 「엔진이 세션, 집계, 비밀을 아직 돌리지 않는다」). 그것을 없애는 것은 그 몫을 돌리는 꾸러미다. 집계 읽기의 거부는 꾸러미 P3-AGG가 없앴다.

### 계획 글, 투영, 사전 점검, 완성

- **계획 글(5절).** 세션의 `start`는 스트림의 `start` 줄 꼴에 낱말 `session`을 넣은 줄, `update`는 `update ` 슬롯 인자 자리, 핸들 읽기는 관측의 원천 자리에 `handle ` 슬롯 ` state` 또는 ` field ` 이름이다. 판은 `hbs-plan 1` 그대로다(세션이 없는 계획의 바이트는 바뀌지 않는다). 바이트는 P3-N1이 이 꼴 안에서 정하고 보고한다.
- **투영(18.4절).** 세션의 `start`는 스트림처럼 레인을 갖고(끝은 그 핸들을 닫는 첫 `stop`, 없으면 `Held`), `update`는 그 레인 위의 동작 눈금이다.
- **사전 점검(6.2절).** 시뮬레이션: 쌍둥이 선언이 없는 세션과 쌍둥이 집계가 없는 집계 읽기를 줄이 쓰면 그 멤버의 "시뮬레이션할 수 없음"이다(지금의 쌍둥이 항목 점검). 벤치: 계획이 부르는 비밀 가운데 이 PC의 저장소에 없는 것은 그 이름을 든 거부 `secret-not-set`이다(입력은 이름 목록, P3-N6).
- **완성(8절).** `start <역할>.` 뒤에 세션, `update ` 뒤에 그 자리에서 잡힌 세션 핸들, `update h ` 뒤에 그 세션의 `update` 인자, 원천 자리의 `h.` 뒤에 `state`와 세션의 필드, `secret` 인자의 `=` 뒤에 `$secret.`을 낸다. `$secret.` 뒤의 이름은 내지 않는다(저장소는 이 크레이트 밖이다, P3-C4).

### 손 기준과 시험

| 파일 | 판 | 무엇 |
|---|---|---|
| `fixtures/s15/session/syntax/plan-refused.hbt`, `plan-refused.diag` | `hbt 1`, `hbs-diag 1` | 결합의 진단 열다섯(종류 열하나): `handle-is-role`, `handle-not-session` 둘(갱신, 읽기), `update-not-allowed` 둘(선언 밖, 인자 없음), `stop-without-start` 둘(시작 없는 갱신, 멈춘 뒤의 필드), `session-never-finishes`, `session-max-live`, `secret-literal`, `secret-flow` 둘(비밀이 아닌 인자, 조건의 민감한 이름), `attach-no-artifact`, `then-needs-event`(핸들 읽기의 순서 기대), `capture-lines-exceeded`(1 kHz × 20 min). 역할은 팩 타입 `rig.bus` 하나이고 프로필 없는 결합이다. 단계 거부 `not-in-this-stage`는 들지 않는다 |
| `fixtures/s15/session/syntax/session.hbt` | `hbt 1` | 결합 진단이 없는 꼴 전부(단계 거부만 선다) |
| `fixtures/s15/session/syntax/profiles/ramp.csv`, `bad-header.csv`, `bad-cell.csv` | CSV 머리 행 | 표 인자의 받는 파일과 `table-file-invalid` 둘(머리 행의 열 이름, `int` 칸의 `ten`) |

- P3-C1의 시험(`tests/session_skeleton`): `the_capture_estimate_is_a_skeleton`, `the_hand_table_of_the_binding_findings_is_placed_on_its_file`(`plan-refused.diag`의 줄:칸과 바이트 범위가 같은 자리, 종류와 심각도가 이 절의 표).
- P3-N1의 시험: `pack/types/bus.type.toml`의 레지스트리로 묶은 `plan-refused.hbt`의 결합 진단(단계 거부를 빼고)이 `plan-refused.diag`와 바이트로 같음, `session.hbt`에 결합 진단이 없음(단계 거부만), 표 파일 셋의 받음과 거부, 원천의 첫 이름(역할과 핸들), 차례의 검사(멈춘 뒤의 `h.state`는 받음), `capture_items`의 수(내림), 결합의 속성 시험에 세션의 꼴. `tests/session_skeleton`은 그 시험으로 바뀐다.

### P3-N1 (구현 꾸러미)

P3-C1 뒤의 단계(결합이 세션의 꼴을 묶지 않던 때)는 끝났다. 한 것:

- **갈래.** `PlanNodeKind::StartSession(PlanSessionStart)`, `PlanNodeKind::Update(PlanUpdate)`, `ObservedSource::Handle(HandleRead)`, `PlanValue::Secret(SecretSource)`. 셋 다 `#[non_exhaustive]`라 이 크레이트 밖의 `match`는 컴파일된다. 와일드카드 갈래가 새 갈래를 받는 자리: `hbs_engine`의 `fit`는 새 갈래를 `Use::NotInThisStage`로 받아 계획을 시작하지 않는다(아래 「이중 방어」). `hbs_record`의 `lines.rs`는 조건 값의 `$secret.<이름>`을 이름으로 쓴다(값 없음). 그 밖의 자리(`hbs_debug`, `hbs_wire`의 투영, 뷰)는 단계 거부 때문에 그 계획을 받지 않는다.
- **민감한 `let`의 표지.** `PlanSlot::sensitive: bool`(멤버 하나). 민감한 읽기를 받은 `let`의 이름이 참이다. `PlanSlot`의 글자는 이 크레이트 안에만 있다.
- **결합.** 위 「결합」, 「차례가 있는 검사」의 규칙 전부(모듈 `session_bind`, `action`, `observe`, `value`, `sequence`). 세부:
  - `handle-is-role`은 스트림의 `start`에도 선다(그 줄은 노드가 없고 핸들을 잡지 않는다).
  - `session-max-live`는 같은 역할에서 같은 세션 선언의 잡힌 핸들을 센다(`LineWalk::live`).
  - `update`의 인자 묶음은 세션의 `update` 인자만 받고 어느 것도 필수가 아니다. 선언된 인자이지만 `update`에 없는 것은 그 이름에 `update-not-allowed`, 선언되지 않은 이름은 `arg-unknown`이다.
  - 핸들 읽기의 원천 범위는 `h.<읽기>`, 필드 읽기의 폴 주기는 세션의 `poll_period`이고 `needs-hold`는 필드 읽기에 선다(상태는 폴하지 않는다).
  - `session-never-finishes`는 `until_stop` 세션의 `h.state == finished`(비교 `==`, 낱말 `finished`)에 선다.
  - 비밀: `$secret.<이름>`은 `secret` 인자에서만 값이고 그 밖은 `secret-flow`다. `secret` 인자의 글자 값, `$dut.` 값, 비밀이 아닌 이름은 `secret-literal`이다. 민감한 `let`의 이름과 그룹의 `secret` 인자는 `secret` 인자에서만 받고, 조건의 원천, 다른 인자, `for each`의 값에서는 `secret-flow`다.
- **단계 거부 `not-in-this-stage`.** 줄마다 한 번(그 줄의 노드 범위): 세션의 `start`, `update`, 핸들 읽기가 묶인 줄, 비밀 값(`$secret.`, 민감한 이름, 그룹의 `secret` 인자)이 묶인 줄, 그리고 민감한 읽기를 읽는 줄. 민감한 읽기를 넣은 까닭: 엔진이 그 값을 기록에 표지로 쓰는 길(P3-C2, P3-N4)이 아직 없어서 돌리면 값이 기록에 남는다. 표 인자는 세션의 `start`에만 있으므로 그 거부가 덮는다. 글은 `쓸 수 없음(이 단계에 없음): 엔진이 세션과 비밀을 아직 돌리지 않는다. 이 계획은 어느 대상에서도 시작하지 않는다`. 종류는 97개다. (집계 읽기의 줄은 꾸러미 P3-AGG부터, 세션의 줄은 꾸러미 P3-SES부터 시뮬레이션에서 돈다. 남은 거부는 비밀 값, 민감한 읽기, 표 인자나 아티팩트를 선언한 세션의 `start`다. 벤치의 사전 점검은 세션의 `start`마다 `PreflightKind::NotInThisStage`(`not-in-this-stage`, `역할.세션`)로 거절하고, 시뮬레이션의 것은 장비에 사는 세션의 `stopped_by` 동작에 쌍둥이 항목이 있는지도 본다.) 구조 편집의 삽입 검사(`hbs_workspace`의 `form/author.rs`)는 이 종류를 넣은 줄의 오류로 세지 않는다(SLOT-N1의 전례).
- **이중 방어.** `hbs_engine`의 `fit`: 세션의 `start`, `update`, 핸들 읽기, 비밀 값이 든 계획과, 역할 타입의 민감한 읽기를 읽는 계획은 `UnexpectedInput`(`not in this stage: …`)로 시작하지 않는다.
- **표 파일.** `session::table_rows(columns, bytes, units) -> Result<u32, TableFileFault>`(`NotText`, `Header`, `Cell { row, column }`, `TooManyRows`)가 위 「표 인자」의 꼴을 본다. 결합이 그 파일의 바이트를 읽는 길(`PlanInput`의 멤버)은 P3-C2의 것이므로 결합은 아직 `table-file-missing`·`table-file-invalid`를 내지 않는다. 표 인자의 줄은 세션의 `start`라서 단계 거부가 선다. P3-C2가 입력을 더하면 결합이 이 함수로 두 종류를 낸다.
- **잡기의 어림.** `capture_items(max_rate, held) -> u64`(헤르츠 × 초를 내림, 넘치면 `u64::MAX`, 기준 값을 못 셈이면 0). `SessionPlanError`는 지웠다. `warn_record_lines(plan, limit)`이 같은 상한으로 `capture-lines-exceeded`도 낸다: 계획이 `max_rate`를 선언한 스트림의 `start`마다 핸들 이름의 자리를 지니고(`Plan`의 비공개 멤버), 테스트마다 파일 `setup`, 테스트의 `setup`, 본문, `teardown`, 파일 `teardown`의 차례로 걸으며 그 `start`부터 그 핸들의 첫 `stop`(없으면 끝)까지 확실한 시간을 더한다: 알려진 `wait`, 슬롯 step의 알려진 W(그 step의 줄이 덜 걸리면 나머지), `within … full`의 알려진 길이, 핸들을 잡거나 놓지 않는 반복의 본문 × 알려진 횟수(잡거나 놓는 본문은 한 번).
- **계획 글.** `start session <역할>.<세션><인자> as <슬롯> at …`, `update <슬롯><인자> at …`(그 아래 창), 관측의 원천 `handle <슬롯> state level` 또는 `handle <슬롯> field <이름> level poll <주기>`, 값 `secret(<이름>)`과 `sensitive(<슬롯>)`.
- **투영.** 세션의 `start`는 `ProjectedKind::Start`(그 `stream` 칸이 세션의 이름)로 레인을 갖는다. `update`는 새 갈래 `ProjectedKind::Update { slot, windows }`다(`#[non_exhaustive]`: 뷰는 아직 와일드카드로 받는다).
- **사전 점검.** 시뮬레이션: 쌍둥이 세션이 없는 세션의 `start`, 쌍둥이 집계가 없는 집계 읽기는 그 멤버의 `CannotSimulate`다. 벤치의 `secret-not-set`(입력은 이름 목록)은 P3-N6이다.
- **완성.** `start <역할>.` 뒤에 스트림 다음 세션, 줄 머리 키워드에 `update`(항목 자리), `update ` 뒤에 위 줄들이 잡고 놓지 않은 세션 핸들, `update h ` 뒤에 그 세션의 `update` 인자, 원천 자리의 `h.` 뒤에 `state`와 세션의 필드, `secret` 인자의 `=` 뒤에 `$secret.`(그 뒤의 이름은 내지 않는다).
- **시험.** `tests/session_plan`(`tests/session_skeleton`을 바꿈): `the_binding_findings_of_the_session_forms_are_the_hand_table`, `the_session_file_has_the_stage_refusal_only`, `the_first_name_of_a_source_is_a_handle_or_a_role`, `the_plan_text_shows_the_session_forms`, `the_capture_estimate_is_the_rate_times_the_time_rounded_down`, `the_table_files_are_held_against_their_columns`, `the_completion_offers_the_session_forms`. 결합의 속성 시험(`tests/scenarios/binding/properties`)의 종류 목록이 97개이고 생성 줄에 `update`와 `$secret.`가 있다.
- **손 기준과 어긋남(주도 세션에 보고).** 이 절의 규칙대로 묶으면 손 기준과 다른 곳이 셋이고, 시험은 규칙의 답을 적고 그 까닭을 쓴다:
  - `plan-refused.hbt`의 5번 줄 `start bus.log as log`는 36번 줄 `stop log`까지 34번 줄의 `wait 20 min`을 지나므로 `capture-lines-exceeded`가 하나 더 선다(`5:20`). `plan-refused.diag`에는 `big`의 것만 있다.
  - `session.hbt`의 그룹 `unlock_with`는 역할 인자 없이 `bus`를 부른다. 설계 6.8(그룹이 건드리는 역할은 전부 역할 인자다)대로 `role-unknown`(7번 줄)과 그 `call`의 `call-has-errors`(53번 줄)가 선다.
  - `session.hbt`의 `update hb` 아래 `within 1 s full`의 `always`는 지연이 없는 창(닻 `Action`)이라 `window-from-send` 경고(23번 줄)가 선다.

## UXR-L3 · 값 뒤의 조사, 지적의 두 언어, 영향의 대상 (계약 변경 UXR-L3, ADR 0070)

[ADR 0070](../adr/0070-ui-review-owner-answers-and-language-rule.md) B.3과 B.8, [`ux.md`](../spec/ux.md) 13.1절과 13.3절의 이 크레이트 몫이다.

- **기준 파일의 글(4.13.3절).** `fixtures/s2/errors/boot.messages`의 판이 2다. 값(쓴 이름, 수) 바로 뒤의 받침에 따라 바뀌는 조사를 뺐다: 값 뒤에 낱말을 두거나(`` `acme.chamber` 타입을 ``, `` `limit` 인자는 ``, `` `uart.line` 읽기는 ``, `` `main.current` 읽기는 ``, `` `Ms` 단위는 ``, `` `ms` 기호를 ``), 받침과 무관한 꼴로 썼다(`` `2A`처럼 써라 ``, `` `expect … for 200 ms` 또는 `always`를 ``). 설계 6.9절이 같은 글이다. 같은 틀을 쓰는 이 크레이트의 글도 같이 바뀌었다: `always-on-event`(`` `<원천>` 읽기는 사건이다 ``), `unit-unknown`의 다른 경우(`` `{단위}` 단위는 없다. ``, 한 단위만 맞으면 `` {이름} 단위라면 `{기호}` 기호를 써라. ``, 전에는 이름 뒤의 조사를 받침으로 골랐다), `unit-missing`의 기본 단위(`` `5s`처럼 써라 ``), `dut-profile-unreadable`(``DUT 프로필 `<프로필>` 파일을 읽지 못했다: <이유>. 이 테스트는 이 줄의 다른 프로필로 돈다.``). 영어 글은 그대로다(`fixtures/s7/diagnostics/boot.en.messages`).
- **지적은 두 언어다(`hbs_schema.md`의 「UXR-L3」).** 결합의 지적은 `Diagnostic::paired`로만 짓고 글을 바꿀 때는 `Diagnostic::reword`를 쓴다. `message`가 영어, `translation`이 한국어다. 전에는 `kind.rs`의 `finding`, `report_with`, `report_message`, `reword`와 기술 파일 검사(`descriptor/check.rs`, `descriptor/rsp.rs`)가 필드를 직접 썼고, 결합의 지적은 `message`에 한국어, `translation`에 영어를 두었다. 같음은 글을 견주지 않으므로 기준 계획은 그대로다. `fixtures`의 손 지적(`fixtures/parts.rs`, `checks.rs`)도 `paired`로 짓는다.
- **들여올 파일을 읽지 못함.** `import-unreadable` 등의 읽기 세부는 선언의 표지 뒤에 선다(`RawSource::Unnamed`: `원문: <세부>` / `Raw text: <detail>`). 시스템의 글인지 닫힘의 한도 글인지 이 크레이트가 가리지 못해 이름 없는 표지다.
- **자리표시.** 기술 파일 템플릿의 선언되지 않은 자리표시의 글은 `선언되지 않은 자리표시 {}`다(용어집 7.2절. 전에는 `자리표시자`).
- **영향의 대상.** `Impact.subject`는 `LocalizedText`다(전에는 `String`). 열쇠와 범위의 이름은 스크립트가 쓴 그대로라 `LocalizedText::raw`이고, 길이를 모르는 기다림은 `{열쇠} (unknown duration)` / `{열쇠}(시간 모름)`이다. 검토의 위험 메모(`hbs_assist`)가 두 언어를 읽는다.
- 시험: `tests/checks/`의 `the_corpus_findings_say_the_words_of_boot_messages`와 `boot_messages_are_the_ten_lines_of_design_6_9_at_the_findings_of_the_corpus`(판 2), `src/message.rs`의 단위 시험, `tests/impact/`(두 언어의 대상), `tests/scenarios/binding/` 의 글 시험. 값 뒤 조사의 원천 시험은 `hbs_cli`의 `tests/language_sources/`이고 그 손 목록 `PINNED`를 지웠다.
## UXR-NAV · 이름과 선언 (꾸러미 UXR-NAV, 계약 변경 UXR-C2, ADR 0071의 결정 3, `ux.md` 4.9)

선언으로 가기와 쓰는 곳 찾기가 묻는 결합의 답이다(`src/declare.rs`). 순수하고, 계획을 짓지 않으며, 결합기(`Binder`)의 이름 공간·절차 파일·팩 그룹 찾기를 그대로 쓴다.

- `name_uses(input: &PlanInput, layers: ProcedureLayers, file: usize) -> Vec<NameUse>`: 파일 `file`의 이름 가운데 가는 선언이 있는 것을 바이트 차례로 든다. 종류(`NameKind`)는 넷이다: `call`이 부르는 그룹과 `group` 줄의 이름(`Group`; `call` 줄, `let`의 원천, `expect`·`always`·`never`·`watch`·`wait until`의 조건), 역할(`Role`; `uses` 줄, 동작, 원천, `start` 줄의 역할. `hbs_script::tokens`의 `Role` 토큰), `$dut.` 값(`DutValue`; 이름은 `$dut.` 뒤의 경로이고 범위도 그 경로다), `import` 줄의 경로(`Import`). 타입, 동사, 읽기, 단위, 키워드, 핸들, 코드 명령은 들지 않는다.
- `NameUse.declared: Declared`:
  - `Line { file, line, name }`: 입력 파일의 줄. 그룹은 결합기가 푼 `group` 줄(`dut.` 이름은 가까운 층부터의 절차 파일, `<팩>.<이름>`은 레지스트리의 그룹 명령과 `pack_groups`의 파일), 그룹 안의 역할은 그 그룹의 역할 매개변수의 `param` 줄(이름 `<그룹>.<매개변수>`). 역할 매개변수는 타입 낱말이 레지스트리의 장비 타입인 `param`이다.
  - `Profile(ProfilePlace { item, keys })`: DUT 프로필의 항목과 그 파일의 뿌리에서의 키. 역할 `main`은 `role.main`의 `["role","main"]`, `$dut.rail.vbat.max`는 `rail.vbat`의 `["rail","vbat","max"]`, `$dut.role.main.rail.max`는 그 역할이 먹이는 레일의 같은 키, `$dut.var.x`는 `var.x`, `$dut.limit.n.min`은 `limit.n`, `$dut.image.app`은 `image`의 `["image","app"]`이다. 어느 층의 파일이 썼는지는 호출자가 `DutProfile::source_of(item)`으로 찾는다.
  - `File { file }`: `import` 줄이 닿는 파일.
  - `NeedsProfile`: 파일 수준의 역할, `$dut.` 값, `dut.` 그룹이고 입력에 DUT 프로필이 없다.
  - `Unknown`: 결합이 풀지 못한다(선언이 없음, 같은 이름의 선언이 둘, 닿지 않는 `import`). 닮은 이름의 선언으로 대신하지 않는다. 파일 수준의 역할은 프로필이 선언했을 때만 풀린다.
- `NameUse.declaration`: 그 줄이 이름을 선언한다(`group` 줄). 쓰는 곳이 아니다.
- `declared_names(input, layers, file, use) -> Vec<DeclaredName>`: 그 자리에서 그 종류로 선언된 이름 전부, 선언의 차례. 그룹은 그 파일의 그룹, `import` 줄 차례의 들여온 파일의 그룹, 가까운 층부터의 `dut.` 절차(층의 들여온 파일 포함, 이름마다 한 번), 레지스트리의 팩 그룹. 그룹 안의 역할은 그 그룹의 역할 매개변수, 파일 수준의 역할은 프로필의 역할, `$dut.`은 프로필의 값(`DutProfile::values`)이다. 닮은 정도로 줄을 세우거나 고르지 않는다. `import`에는 후보가 없다.
- 시험: `tests/declare/mod.rs`(손 파일과 `std` 레지스트리, 프로필 `ecu_a`).

## 꾸러미 UXR-FIN2: 지적의 글을 두 언어로

- 기술 파일 검사가 같은 범위·종류의 지적을 하나로 합칠 때(`descriptor/check.rs`) 이유들을 두 언어 모두 `; `로 잇는다(전에는 영어만 이었고 한국어는 첫 이유만 남았다). 그룹 파일 `param` 줄의 지적은 받은 지적의 글을 두 언어로 옮긴다(`value.rs`, 전에는 영어만). 지적의 글은 `Diagnostic::reword`와 `Diagnostic::words`로만 다룬다(`hbs_schema.md`의 「꾸러미 UXR-FIN2」).
- 시험과 fixture의 손 지적은 `Diagnostic::paired`로 짓는다(`src/plan.rs`, `src/render.rs`, `src/fixtures/forms.rs`, `tests/`).

## 꾸러미 PY1 · 명령어셋의 서명, CSV 행, 살아 있는 계획 ([ADR 0076](../adr/0076-python-command-sets-and-csv-runs.md))

`hbs_plan::program`이다. `hbs_script`의 해석기를 쓰지 않는다.

- **`signature::read_commands(source)`.** 명령어셋의 파이썬 글에서 최상위 함수의 이름, 인자, 타입, 기본값, docstring, `@expectation`을 읽는다. 코드는 돌지 않는다. 읽지 못한 함수는 `Command::unusable`에 이유를 지닌다.
- **`calls::read_csv(text, table)`.** 칸과 Params는 [scenario-csv.md](scenario-csv.md)의 규칙 그대로(`scenario_csv`의 같은 코드)이고 대응표가 없다. 슬롯의 창도 그 문서의 규칙이며, 동작과 기대는 `@expectation`이 가른다. 풀리지 않는 행은 `Finding`(행, 원문, 이유)이다.
- **`calls::check_outline(source, outline, table)`.** 파이썬의 호출을 같은 표에 맞춘다: 명령 이름, 인자의 이름과 수, 글자로 적은 값의 타입까지다.
- **`live::live_plan(…)`.** 테스트마다 몸이 빈 계획이다. 지적이 있으면 `unresolved` 진단(`이유: 원문`)이 되어 실행을 막는다. `RunnablePlan::bind_live`가 도는 테스트가 청한 줄 하나를 역할, 타입, 단위에 묶고, `append_live`가 몸의 끝에 넣는다.
