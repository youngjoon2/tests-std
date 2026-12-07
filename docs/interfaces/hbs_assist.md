# 대화와 검토 모델 (계약 42)

앱은 대화와 검토에 같은 Assist entity를 준다. 화면은 ConversationSnapshot과 ReviewSnapshot의 불변 판을 읽고 모델의 사건을 구독한다. 에이전트 선택, 띄우기 확인과 턴 시작은 별개다. 각 확인창은 그 창에서만 쓸 수 있는 표를 갖고, 취소·다른 선택·이미 사용한 표로 시작할 수 없다. 사용자가 확인한 에이전트와 현재 세션의 판을 함께 기록한다.

입력 줄, 첨부와 권한 사건은 해당 대화의 세션에 묶인다. 진행 중 보이는 도구 diff의 출처는 에이전트 보고다. Studio가 턴의 확정된 끝을 받고 사본을 회수한 뒤에만 검토 가능 목록을 만든다. 취소를 요청한 시점과 취소가 확인된 시점은 구별한다. 사용량 사건이 없으면 알 수 없음이다.

## 조각과 반영

테스트 헤더, setup, teardown, 그룹, step이 스크립트의 검토 단위다. 앞쪽 소유 주석·BOM·줄 끝을 보존한다. TOML은 파서에서 얻은 키와 테이블 경계를 쓰고 여러 줄 값과 배열은 값 전체를 함께 둔다. 원본과 대상의 경로를 모두 검사하고, 선택을 적용할 전체 문서를 한 번 더 파싱한다. 미확정이나 미해석은 고치기 전까지 수락할 수 없다. 계획 비교는 계약 25, DUT 허용 목록은 계약 23, 실제 반영과 되돌리기는 계약 13이다. 위험한 조각은 개별 확인을 거치며 모두 수락에서 제외한다. 시뮬레이션 모델에는 시뮬레이션 실행이 증명하는 것을 바꾼다는 설명이 붙는다.

모델에는 엔진이나 장비로 가는 인터페이스가 없다. 수락은 열려 있는 해당 문서·기준 판에만 적용하고 한 번에 되돌릴 수 있다. 수락한 통전·설정 증가의 문서 및 줄 목록은 앱의 실행 전 확인 입력이 된다.

## 대화에서 실행까지 확인하는 순서

1. **첨부와 권한**. 대화를 열 때 고른 파일의 판을 보관한다. 에이전트가 편집하는 사본과 [조회 전용 지식 스냅샷](hbs_knowledge_mcp.md)의 저장 위치가 다르다. 권한 요청에는 이 턴에서 허용할 선택지만 보인다.
2. **검토**. 턴 종료 뒤 회수한 사본을 기준 판과 비교한다. 일반 조각 수락, 위험 조각 개별 수락, 되돌리기와 다시 하기를 각각 한 문서 편집으로 처리한다. 원문 파일을 저장하는 시점과 실행 시작은 사용자 동작이다.
3. **실행**. 사용자가 고른 시뮬레이션을 시작하면 정적 검사·실행·기록을 구분해 보여 준다. 수락한 통전 또는 설정 증가 줄은 다음 실행 전에 해당 입력의 다이제스트로 확인한다.

창 없는 조립 시험은 [편집 전](../../fixtures/s6/scenario/before.hbt), [일괄 수락 뒤](../../fixtures/s6/scenario/eligible.hbt), [개별 확인 뒤](../../fixtures/s6/scenario/proposed.hbt)의 바이트, 사용자 실행 전 장비·실행 모델 상태, 시뮬레이션 뒤 기록과 사본 정리를 확인한다. 주 창과 설정 창에서의 언어 전환, 첨부·권한·취소의 초점, 대화 입력의 한국어 조합, 구조 폼으로 작성하고 저장·실행하는 흐름은 소유자 화면 확인 항목이다.

### FX-AI · step 범위의 사본, 열지 않은 파일 (판정 96 물결 3, FR-GAP-18)

UC-6.2 흐름 1의 「열린 `.hbt` 파일이나 step 범위」와 연 폴더 안의 열지 않은 파일을 붙인다. 두 경우 모두 에이전트는 작업공간 밖의 사본을 고치고 원본에 쓰지 않는다(1번).

- **step 범위.** `step_attachment::step_at(문서, 줄)`은 그 줄을 담는 가장 안쪽의 `step` 블록이다. test 안의 step만이고, 그 밖의 줄(머리 줄, setup, teardown, step 사이의 줄)은 `None`이다. `StepRange`는 test의 제목, step의 제목(없으면 `None`), `step` 줄의 `LineId`, 첫 줄과 끝 줄(1부터), 바이트 범위다. 범위는 검토 단위와 같은 `hbs_script::review_blocks`의 것이다: 그 step에 붙은 위 주석, 그 줄들, 끝 줄의 줄 끝.
- **사본.** `StepAttachment::new(원본, 범위, 파일 이름)`의 사본은 첫 줄 하나와 그 범위의 바이트 그대로다. 첫 줄은 스크립트 주석이고 에이전트에게 쓰는 글이라 영어다: `# hbstudio: lines <a>-<b> of <파일> (test <T>, step <S>), base <원본의 다이제스트>. The lines below this one take the place of those lines. Keep this line as it is.` 제목 없는 step은 `untitled step`이다. 첫 줄의 줄 끝은 step의 첫 줄을 따른다(CRLF 또는 LF). 사본의 이름은 `step_attachment::copy_name`의 `<줄기>.lines-<a>-<b><.확장자>`다.
- **되돌려 놓기.** `StepAttachment::whole(제안)`은 사본의 제안을 문서 전체의 제안으로 바꾼다: 기준은 원본이고, 대상은 원본의 그 범위 자리에 사본의 첫 줄 아래 바이트를 넣은 것이다(`merge`). 그래서 검토는 지금처럼 문서 전체를 step 단위로 본다(조각과 반영). 범위가 줄 끝으로 끝났는데 사본의 마지막 줄에 줄 끝이 없으면 범위의 줄 끝으로 닫는다. 그래야 범위 다음 줄이 제 줄로 남는다. 첫 줄이 바뀐 사본은 거부한다: `사본의 step 범위 첫 줄이 바뀜` / `The first line of the step range copy changed`. 이 사본이 아닌 바이트의 제안은 `낡음`이다.
- **열지 않은 파일.** `unopened::read_unopened(경로)`는 IO 계층(`hbs_files::read_limited_exact`)으로 `ATTACHMENT_LIMITS` 아래에서 읽는다. 그 한도는 탭이 여는 문서의 한도(`hbs_workspace::DOCUMENT_MAX_BYTES`, `LINE_MAX_BYTES`)와 같은 두 수다. 열린 문서가 아닌 첨부도 같은 한도를 받는다. 잘라서 읽지 않는다. 거부의 글은 셋이다: 한도를 넘으면 `쓸 수 없음(입력 한도): 크기 <n>바이트, 한도 <m>바이트`(줄이면 `<l>행 길이 …`), UTF-8이 아니면 `UTF-8이 아님: <n>바이트째`, 읽지 못하면 `파일을 읽지 못함 · <시스템의 글>`. `<시스템의 글>`은 운영체제의 오류 코드가 있을 때만 그 글이고, 코드가 없으면(표준 라이브러리나 앱이 지은 영어 글) 두 언어의 `시스템의 글 없음` / `No system text`다(판정 J85, J106, 꾸러미 BB3-FIX-TAIL. 앞 판은 코드가 없어도 그 오류의 영어 글을 실었다). 돌려주는 `UnopenedFile`은 글, 바이트의 다이제스트, 그 글로 만든 버퍼의 판이다. 이 판은 그 버퍼 밖에서 뜻이 없다. 조립은 첨부를 판이 아니라 바이트로 문서에 묶는다.
- **판 바꾸기.** `ReviewedDocument::measured_in(판)`은 같은 기준 바이트의 같은 검토를 다른 버퍼의 판으로 잰 것이다. 열지 않은 파일의 검토를, 같은 바이트로 그 파일을 연 탭의 문서에 묶을 때 쓴다. 바이트가 같은지는 부르는 쪽이 본다.
- 시험: `src/step_attachment/tests.rs`의 `the_step_of_a_selected_line_is_its_innermost_step_with_its_test_lines_and_bytes`, `the_copy_is_one_first_line_and_the_step_bytes_and_the_edit_goes_back_in_place`, `a_crlf_step_keeps_its_line_endings`, `the_copy_name_holds_the_lines`. 읽기와 한도, 대역 에이전트에 가는 사본은 `hbstudio`의 `tests/fx_ai`가 본다.

### FX-AI2 · 앞 턴의 사본 위에서 일하는 다음 요청 (소유자의 답 2026-11-26, FR-UXB-6의 남은 몫)

설계 9장의 「턴 사이의 사본」이다. 검토가 사본의 기준이다: 다음 요청의 사본은 검토가 아직 제안하는 것만 담는다. 이 크레이트는 그 사본을 검토에서 읽는 표면을 더한다. 공개 표면을 넓힐 뿐이다.

- **남은 제안.** `ReviewSnapshot::remaining(첨부) -> Option<Remaining>`은 그 첨부의 비교된 파일(`file`)과, 그 파일의 행이 가진 조각 번호(`units`)와, 그 행 가운데 `낡음`이 있는지(`stale`)다. 수락한 조각은 문서에 들어가 검토가 다시 지어졌고, 거절한 조각은 행이 없다. 행이 없거나 파일이 비교되지 않았으면(거부된 파일) `None`이다. 거부된 파일의 바이트는 검토가 보이지 못하므로 다음 사본에 싣지 않는다.
- **이어 쓰는 사본.** `ReviewSnapshot::copy_of(&Remaining)`은 검토의 기준(문서, 또는 가린 사본)에 그 조각들의 바뀜을 더한 문서다(`ReviewedDocument::target_for`). 거절한 바뀜은 그 안에 없다. 문서 크기에 비례하므로 부르는 쪽은 배경에서 부른다.
- **step 범위.** `StepAttachment::continued(문서 전체)`는 같은 step의 사본이다: 같은 첫 줄 아래, 그 문서에서 원본의 step 앞 바이트와 뒤 바이트 사이의 바이트다. 그 사본의 `merge`는 그 문서다. step 밖이 바뀐 문서는 거부한다: `step 범위 밖이 바뀐 사본` / `Copy changed outside the step range`.
- **실패한 요청.** `ReviewSnapshot::keeping(첨부들)`은 그 첨부들의 파일의 행만 남긴 검토다. 요청이 제 검토 없이 끝나면(거부, 보내기 전 취소) 조립이 그 요청이 이어 쓴 사본의 행을 되살린다. 그 사본이 여전히 그 바뀜을 담기 때문이다.
- **턴 번호.** `ConversationSnapshot::turns()`는 이 대화에서 시작한 요청의 수다. 요청이 시작되면 그 요청의 번호(1부터)이고 새 대화는 0부터 다시 센다.
- `begin_prompt`는 지금처럼 검토를 비운다. 그 요청이 이어 쓴 바뀜은 턴이 끝나면 새 검토에 다시 나온다(조립이 회수한 사본을 문서와 견준다, `hbstudio.md`의 FX-AI2 절).
- 시험: `src/proposal/tests.rs`의 `what_a_review_still_proposes_is_the_next_copy_without_the_rejected_changes`, `src/step_attachment/tests.rs`의 `a_step_copy_continues_from_the_document_an_earlier_turn_left`. 대역 에이전트에 가는 바이트는 `hbstudio`의 `tests/fx_ai2`가 본다.

## AI 조작 (계약 59, ADR 0045)

대화의 조작 통로를 이 모델이 지닌다. 통로의 꼴, 동작 표, 승인, 차례는 [`hbs_control_mcp.md`](hbs_control_mcp.md)가 원문이다. 이 모델은 승인과 턴을 판단하고 수행하지 않는다: 허용된 조작은 조립이 사람의 길로 하고(`hbstudio.md`의 「AI 조작의 조립」), 그 결과를 이 모델이 통로에 답한다. 모델에는 엔진이나 장비로 가는 인터페이스가 없다(위 「조각과 반영」 그대로).

```rust
pub mod operate {
    pub use hbs_control_mcp::host::{Channel, ChannelEnd};                    // Channel: 꾸러미 AIC-A(시험의 채널)
    pub use hbs_wire::operate::{Approval, Grade, Operation, Outcome, Refusal, Words};
    pub use hbs_wire::operate::{BenchStart, DebugAction, LookSetting, OPERATIONS, OperationSpec,
        RecordFormat, RunTargetChoice, SettingInput, SimulationStart, spec_named};   // AIC-V 수정 회차 1
    pub use hbs_wire::operate::{performed, Facts, OperateError as FactsError, /* 사실의 입력 타입:
        Arming, Basis, BenchFact, BenchState, BenchesFacts, Choice, DeviceFact,
        DiagnosticFact, DiagnosticScope, DiagnosticsFacts, DocumentState, EndState, Fact,
        Frame, Freshness, Halt, PackFact, PackPlace, PacksFacts, PersonLineKind, PersonQuestion,
        PlanFacts, PreflightProblem, ProfileFact, ProfilesFacts, RecordEntry, RecordFacts,
        RecordTest, RecordsFacts, RunFacts, RunSelection, RunStarted, SafeVia, Severity, StateFacts,
        TestEntry, TestFile, TestFileTests, TestsFacts, Text, TimeLeft, Unreadable, VerdictCount,
        Word */};                                                                  // AIC-P 회차 2, P1
    pub use hbs_wire::control::{AgentApproval, AgentName, StartedBy};               // AIC-P 회차 2, P2
    pub struct OperationCard { pub number: u64, pub turn: u64, pub operation: Arc<Operation>, pub state: CardState }
    pub enum CardState { Checking, AwaitingApproval, Performing(Approval), AwaitingArming(Approval),
        AwaitingBenchRun(Approval), AwaitingPreRun(Approval), AwaitingWizard(Approval), Ended(Arc<Outcome>) }
    pub enum CardAnswer { Allow, AllowInConversation, Refuse }
    pub enum CardWait { Arming, BenchRun, PreRun, Wizard }
    pub struct NewFileProposal { pub card: u64, pub target: String, pub text: Arc<TextDocument>, pub source: String }   // AIC-A 수정 회차 1: bytes → text
    pub enum ChannelState { NotOpened, AwaitingServer, Open { server_version: SharedString }, Ended(ChannelEnd), Unavailable(HostMessage) }
    pub struct OperateSnapshot { pub channel: ChannelState, pub cards: Arc<[OperationCard]>, pub dropped: u64,
        pub without_approval: bool, pub allowed: Arc<[&'static str]> }       // 공개 필드 전부. 꾸러미 A는 더하지 않는다
    impl OperateSnapshot { pub fn closed() -> OperateSnapshot; }
    pub enum OperateEvent { Check { card: u64, operation: Arc<Operation> },
        Perform { card: u64, operation: Arc<Operation>, approval: Approval }, Ended { card: u64 } }
    pub enum OperateError { UnknownCard(u64), NotAwaiting(u64), NotAllowed(String),
        NotProjectPath(String), NotATestFile(String), AlreadyProposed(String) }      // 뒤의 셋: AIC-A 수정 회차 1
    pub struct Link { /* 비공개 */ }                                      // 통로가 모델에 오는 길(꾸러미 AIC-A)
    impl Link { pub fn ready(channel: Channel) -> Link; }                 // 피어 밖에서 만든 채널(시험)
}
impl Peer {
    pub fn start_with_control(ticket, line, root, knowledge_program, knowledge,
        operate_program: PathBuf) -> (Peer, PeerEvents, BoxFuture<'static, ()>, operate::Link);   // 꾸러미 AIC-A
}
pub struct ReviewSnapshot { pub bulk_available: bool, pub files: Arc<[ReviewFile]>, pub rows: Arc<[ReviewRow]>,
    pub new_files: Arc<[NewFileRow]> }                                     // new_files: AIC-A 수정 회차 1
pub struct NewFileRow { pub card: u64, pub target: SharedString, pub source: SharedString,
    pub text: Arc<TextDocument>, pub analysed: bool, pub notes: Arc<[(Caption, [SharedString; 2])]>,
    pub selectable: bool, pub individual: bool, pub stale: bool }            // stale: AIC-STALE
impl NewFileRow { pub fn shows(&self, assessment: &Result<Assessment, ReviewRefusal>) -> bool; }   // AIC-STALE
impl ReviewSnapshot { pub fn entries(&self) -> usize; pub fn new_file_changes(&self, index: usize) -> Option<RowChanges>; }
pub enum AssistEvent { ConversationChanged, ReviewChanged, NewFileProposed { card: u64 } }
pub mod proposal { pub fn assess_new_file(text: &TextDocument,
    analyze: impl FnOnce(&TextDocument) -> Result<Assessment, ReviewRefusal>) -> Result<Assessment, ReviewRefusal>; }
impl EventEmitter<operate::OperateEvent> for Assist {}
impl Assist {
    pub fn operations(&self) -> Arc<operate::OperateSnapshot>;
    pub fn attach_operations(&mut self, ticket: &LaunchTicket, link: operate::Link, cx);   // 꾸러미 AIC-A
    pub fn card_available(&mut self, card: u64, cx) -> Result<(), OperateError>;
    pub fn answer_card(&mut self, card: u64, answer: CardAnswer, cx) -> Result<(), OperateError>;
    pub fn card_waits(&mut self, card: u64, wait: CardWait, cx) -> Result<(), OperateError>;
    pub fn card_resumes(&mut self, card: u64, cx) -> Result<(), OperateError>;
    pub fn finish_operation(&mut self, card: u64, outcome: Outcome, cx) -> Result<(), OperateError>;
    pub fn finish_unavailable(&mut self, card: u64, answer: Words, clause: Words, cx) -> Result<(), OperateError>;
    pub fn set_operations_without_approval(&mut self, on: bool, cx) -> Result<(), OperateError>;
    pub fn revoke_allowed(&mut self, operation: &str, cx) -> Result<(), OperateError>;
    pub fn propose_new_file(&mut self, proposal: NewFileProposal, cx) -> Result<(), OperateError>;
    pub fn assess_new_file(&mut self, card: u64, assessment: Result<Assessment, ReviewRefusal>, cx) -> bool;
    pub fn accepted_new_file(&mut self, card: u64, cx) -> bool;           // 두 메서드: AIC-A 수정 회차 1
    pub fn new_file_stale(&mut self, card: u64, cx) -> bool;              // AIC-STALE
}
// 계약 꾸러미 AIC-C의 골격을 구현 꾸러미 AIC-A가 채웠다. NotInThisStage는 없다.
```

- **사실 짓기와 시작한 쪽의 다시 내보내기(꾸러미 AIC-P 회차 2의 P1·P2, 주도 세션이 허락한 계약 변경).** 조립(`hbstudio`)은 계층상 `hbs_wire`에 닿지 않는데, 수행한 조작의 답(`Outcome::Performed`)의 `facts`를 짓고(`performed`와 `Facts`, 사실의 입력 타입) 조작이 시작하는 실행의 `RunChoices::started_by`를 짓는다(`StartedBy`, `AgentName`, `AgentApproval`). 그래서 `hbs_wire::operate`의 사실 짓기와 `hbs_wire::control`의 시작한 쪽 타입을 그대로 다시 내보낸다(`pub use`뿐, 새 타입과 본문은 없다). 이름이 겹치는 `hbs_wire::operate::OperateError`(사실 짓기의 오류, `LineTooLong` 포함)는 `FactsError`로 내보낸다. 정책(`layers.json`)은 그대로다.
  - 뒤에 바뀜: 사실의 입력 타입 가운데 `CapabilityLevel`과 `Evidence`는 꾸러미 AIC-F가 `hbs_wire::operate`에서 지웠고 이 모듈도 다시 내보내지 않는다(main `45b9cc5`). 위 코드 블록은 지금의 목록이다.
  - 기록 머리의 값 `StartedByRecord`는 `hbs_runs`가 다시 내보낸다(AIC-P 회차 3의 Q2). 조립은 기록을 읽은 실행에는 기록의 값(`RunResults::started_by`)을, 기록이 아직 없는 실행에는 `RunView::started_by`를 `StartedByRecord::Read`로 싣는다.
- **`Peer::start`를 지움(AIC-P).** 대화는 `Peer::start_with_control`로만 연다(조작 서버가 없으면 그 링크가 이유를 말하고 지식 서버만으로 연다). 조작 통로가 없는 열기(`Peer::start`)는 쓰이지 않아 지웠다.
- **다시 내보내는 것(꾸러미 AIC-V 수정 회차 1, 주도 세션이 허락한 계약 변경).** `Operation`의 인자 타입(`SimulationStart`, `BenchStart`, `RecordFormat`, `LookSetting`, `SettingInput`, `RunTargetChoice`, `DebugAction`)과 동작의 표(`OPERATIONS`, 그 행의 타입 `OperationSpec`, 이름으로 찾는 `spec_named`)를 `hbs_wire::operate`에서 그대로 다시 내보낸다(`pub use`뿐, 새 타입과 본문은 없다). 까닭: 대화 패널(`hbs_view_conversation`)은 계층상 `hbs_wire`에 닿지 않는데, 카드의 제목(이름으로 표에서)과 인자의 철자(`as_str()`, `SettingInput`의 갈래)를 그리고, 그 시험이 서른다섯 동작을 짓는다.

- **상태의 낱말.** `CardState`의 갈래마다 `ux.md` 3절 "AI 조작" 축의 낱말 하나다: `Checking` `가용성 확인 중`, `AwaitingApproval` `허용 기다림`, `Performing` `수행 중`, `AwaitingArming` `무장 확인 기다림`, `AwaitingBenchRun` `벤치 실행 확인 기다림`, `AwaitingPreRun` `실행 전 확인 기다림`, `AwaitingWizard` `마법사 기다림`, `Ended`는 결과의 낱말(`수행함`, `수행하지 못함(이유)`, `쓸 수 없음(이유)`, `거부됨(이유)`, `철회됨`). 갈래가 지닌 `Approval`은 둘째 축("AI 조작 승인")이고 `None`이면 낱말이 없다. 손 기준의 `! card <n> <상태>[ · <승인>]` 줄이 이 갈래의 차례를 적는다(계약 59의 4.1절, 9절).

- **통로를 지님.** 조립은 대화를 `Peer::start_with_control`로 연다(조작 서버의 실행 파일은 조립이 준다: 지식 서버 곁, `ConversationPlaces`). 피어의 `serve`가 대화 폴더를 만든 뒤 `hbs_control_mcp::host::Channel::open`으로 파이프와 표를 만들고, `hbs_agent::Conversation::open_with_control`로 표를 `SessionPlaces::ticket`에 쓰며 둘째 서버를 준다. 피어는 에이전트를 띄운 뒤 채널을 돌려받은 `operate::Link`로 넘기고, 조립은 그 링크를 `Assist::attach_operations`에 준다. 실행 파일이 없으면(`ControlFailure::Executable`) 링크는 `조작 서버 없음 {경로}` / `No operation server {path}`, 통로나 표를 만들지 못하면(`Channel::open`의 실패, `ControlFailure::Ticket`) `통로를 만들지 못함: {시스템의 글}` / `Could not make the channel: {system text}`(표를 지우지 못했으면 그 글도)이고 `ChannelState::Unavailable`이다. 그때 대화는 지식 서버만으로 연다(`open`). 대화 자체가 열리지 못하면 링크는 아무것도 주지 않는다(`NotOpened`, 대화가 `Unavailable`이다). 링크를 받기 전은 `NotOpened`, 채널을 받으면 인사 전은 `AwaitingServer`, 인사 뒤는 `Open`, 끝나면 `Ended`다. 다른 세션의 링크와 대화가 끝난 뒤에 온 채널은 닫는다(배경 실행기에서). 대화가 닫히면 통로를 닫는다.
- **통로의 답.** 채널은 모델이 띄운 배경 실행기의 일이 지닌다: 채널의 사건을 받은 차례대로 모델에 주고(전경의 일이 `delivered`로 넣는다), 모델이 넘긴 답을 넘긴 차례대로 쓴다. 그래서 모델은 `reply`를 전경(gpui 주 스레드)에서 부르지 않는다(판정 AIC-M의 검토 계약의 문제 2): 모델은 채널을 지니지 않고 답을 그 일의 줄(`mpsc`)에 넣을 뿐이다. `Channel::reply`는 서버가 파이프를 읽을 때까지 막힐 수 있으므로 실행기의 스레드에서도 부르지 않는다: 채널의 스레드 하나(`hbs_assist operation channel`)가 채널을 지니고, 일이 넘긴 답을 그 차례대로 하나씩 쓰며, 쓰기 사이에 채널의 다음 사건의 future를 일에 준다(꾸러미 AIC-CLOSE). 일은 파이프를 기다리지 않는다: 답을 받는 대로 그 스레드에 넘기므로 넘긴 답은 일의 다음 차례 없이 쓰인다. 답이 기다리는 동안 사건은 읽지 않는다: 사건은 채널(한도 16)과 파이프에서 기다리므로 기다리는 답의 수는 이미 넘긴 사건의 수까지다. 그동안에도 일은 모델의 명령을 받는다. 스레드를 만들지 못하면 채널은 닫히고 통로는 `Ended(Io(그 실패의 철자))`다(시스템의 실패를 `Debug` 꼴로, 앱의 낱말을 두르지 않음). 그 스레드가 패닉으로 멈추면 채널은 그 드롭으로 닫히고 통로는 `Ended(Closed)`다(패닉의 글은 패닉 처리기가 쓴다). 쓰지 못한 답(채널이 끝나지 않았는데 시스템의 글, 또는 코덱이 쓰지 않는 결과 `Unwritable`)은 대화의 기록 행 `AI 조작의 답을 보내지 못함` / `AI operation answer not sent`(본문 `카드 {n} · {글}`)이다. 채널이 끝나서 쓰지 못한 답은 따로 말하지 않는다: 통로의 상태(`Ended`)가 그것이다. 채널의 닫기가 실패하면 `Ended(Io(글))`이다.
  - 뒤에 바뀜(꾸러미 FU-GA, main `2dbda47`): 채널의 스레드가 답을 쓰고 사건을 주는 동안 패닉으로 멈추면 그것이 통로의 끝이고, 그 끝은 앱의 닫기(`Ended(Closed)`)가 아니라 `Ended(Io(패닉의 글))`다. 패닉의 글은 패닉이 준 글(`&str`나 `String`) 그대로이고, 글이 아니면 준 값의 철자(`Debug` 꼴)다. 앱의 낱말을 두르지 않는다(시스템의 글처럼). 대화에는 `AI 조작 · 쓸 수 없음(통로가 닫힘: {패닉의 글})`이 보인다([`hbs_view_conversation.md`](hbs_view_conversation.md)의 「머리 아래 줄」). 스레드는 채널을 닫기 전에 그 끝을 일에 알린다. 그래서 닫기가 사건에 주는 `Ended(Closed)`가 먼저 넘어가지 않고, 그 뒤에는 사건도 답도 넘기지 않는다. 채널은 그다음 드롭으로 닫힌다(그 닫기의 실패는 알릴 곳이 없다: 보인 끝은 패닉이다). 모델의 닫기 뒤의 패닉도 같은 끝으로 알린다(닫기의 실패와 같다). 패닉의 전문(스레드 이름과 자리)은 그대로 패닉 처리기가 쓴다. 위의 「그 스레드가 패닉으로 멈추면 … `Ended(Closed)`다」는 그 전의 동작이다. 시험: `src/operate/link/tests.rs`의 `a_panic_of_the_channels_thread_is_the_channels_end_with_its_text`, `a_panic_is_told_by_its_message_or_by_the_spelling_of_what_it_gave`.
- **닫기는 서버를 기다리지 않는다**(꾸러미 AIC-CLOSE, 계약 59의 5절과 10절, 판정 「AIC-A」의 요청 3의 후속). 모델이 통로를 닫는 것은 줄을 끊는 것이다(대화의 닫기, 새 대화, 다른 링크, 모델이 버려짐). 대화의 닫기에 끝나지 않은 카드가 있으면 그 답(`Refused(ConversationClosed)`)은 통로의 마지막 줄로 닫기와 함께 넘긴다(`Command::Close`. 그 뒤 줄을 끊는다). 일은 그때 넘긴 답 가운데 아직 쓰이지 않은 것이 있으면(쓰는 중이거나 그 뒤에서 기다림) 채널의 `Closer`로 채널을 닫는다: 서버를 기다리던 답은 줄이 온전히 가지 않고 곧 끝나고(`Ended(Closed)`), 그 뒤의 답과 마지막 답은 쓰지 않는다. 넘긴 답이 모두 쓰였으면 마지막 답을 채널의 스레드가 `Channel::reply_without_waiting`으로 쓴다: 파이프가 곧바로 받을 때만 간다. 그다음 그 스레드가 채널을 닫고(`close`가 멈춘 읽는 스레드를 join한다) 끝나며, 일도 함께 끝난다. 모델의 닫기 뒤에는 사건을 넘기지 않는다. 서버가 파이프를 읽든 읽지 않든 그렇고, 에이전트의 프로세스가 끝나기를 기다리지 않는다. 일이 버려져도(실행기가 놓음) 그 닫는 이가 채널을 닫는다. 전경은 닫기에서 줄을 끊을 뿐이라 막히지 않는다. 답이 가지 않은 호출은 서버가 파이프의 끝에서 짓는 `channel_closed`다(계약 59의 6.5절).
  - **시험(꾸러미 FU-GA).** 일이 버려지면 닫는 이가 채널을 닫는 것: `src/operate/link/tests.rs`의 `a_task_the_executor_drops_closes_its_channel`(서버가 읽지 않는 답을 쓰는 중에 일을 버리면 그 답이 끝나고 파이프의 끝이 온다). 넘긴 답이 일의 다음 차례 없이 쓰이는 것을 보는 `answers_taken_are_written_without_the_tasks_next_turn`은 시험 스레드에서 파이프를 읽으므로 `hbs_testkit`의 한도 있는 감독기 안에서 돈다(깨진 판에서는 사례 한도에서 원인과 함께 실패한다).
  - **막힌 답이 있던 카드.** 그 카드는 이미 끝났다: 조립이 `finish_operation`으로 준 결과의 낱말(`수행함` 같은 것)이 그대로 남고, 그 답이 서버에 가지 않은 것은 카드에 없다(통로의 상태 `Ended(Closed)`가 그것이다). 대화의 닫기가 끝내는 열린 카드는 지금처럼 `거부됨(대화 닫힘)`이다. 통로가 끝난 뒤 카드의 끝(판정 「AIC-A」의 요청 4: 수행을 시작하지 않은 카드는 `쓸 수 없음(통로가 닫힘)`, 사람의 창을 기다리거나 수행 중인 카드는 끝까지)은 그대로다.
- **받기.** 통로의 `Request`마다 카드 하나를 다음 번호로 만든다(1부터, 곧바로 거부한 카드도 번호를 받는다). 카드의 `turn`은 그때의 턴 번호(`ConversationSnapshot::turns`)다. 진행 중인 턴(`Prompt` 또는 `Cancelling`의 턴)이 없으면 `Refused(NoTurn)`, 그 턴이 취소되었으면(`Cancelling`) `Refused(TurnCancelled)`, 앞 카드가 끝나지 않았으면 `Refused(Busy)`로 곧바로 끝내고 답한다(이 차례로 본다). 그 밖에는 `Checking`이고 `OperateEvent::Check`를 낸다. 그래서 끝나지 않은 카드는 늘 하나까지다.
- **가용성 먼저.** 조립은 `Check`를 받으면 그 동작의 같은 길의 가용성을 본다. 쓸 수 없으면 `finish_operation(Unavailable { reason })`이다: 승인을 묻지 않는다(계약 59의 4.1절). 쓸 수 있으면 `card_available(card)`이다.
- **승인.** `card_available`(카드가 `Checking`이 아니면 `NotAwaiting`) 뒤에, 등급이 승인을 받지 않으면(조회, 안전 쪽) `Performing(Approval::None)`으로 `OperateEvent::Perform`을 낸다. 설정 11과 늘 허용 목록은 이때(승인을 정할 때) 읽는다. 받으면 설정 11이 켜졌으면 `Performing(WithoutApproval)`, 그 대화에서 그 동작을 늘 허용했으면 `Performing(KindAllowed)`이고 `Perform`을 낸다. 아니면 `AwaitingApproval`이다. `answer_card`: `Allow`는 `Performing(Asked)`, `AllowInConversation`은 그 동작을 `allowed`에 더하고 `Performing(KindAllowed)`이며 둘 다 `Perform`을 낸다. `Refuse`는 `Ended(Refused(Person))`이고 답한다. 기다리지 않는 카드에는 `NotAwaiting`이다. 조립은 `Perform`을 받으면 수행하기 바로 전에 가용성을 다시 본다(그새 쓸 수 없게 되었으면 `Unavailable`로 끝낸다).
- **기다림.** `card_waits(Arming | BenchRun | PreRun | Wizard)`은 수행 중인 카드를 `AwaitingArming`, `AwaitingBenchRun`, `AwaitingPreRun`, `AwaitingWizard`로 둔다(사람의 창이 떴다. 승인은 그대로 지닌다). 사람이 답하면 조립이 `card_resumes(card)`로 `Performing`으로 되돌리고 이어 가거나, `finish_operation`으로 끝낸다(취소는 `CouldNotPerform`). 기다리지 않는 카드에는 `NotAwaiting`이다. AI 벤치 실행은 무장 여부와 상관없이 늘 `Arming` 또는 `BenchRun`을 지난다(계약 59의 4.3절): 설정 11과 `allowed`는 이 기다림을 바꾸지 않는다.
- **끝.** `finish_operation(card, outcome)`은 카드를 `Ended(outcome)`으로 두고 통로에 답한다(위 「통로의 답」). 받는 결과는 카드의 상태에 맞는 것뿐이다: `Checking`에는 `Unavailable`, `Performing`에는 그 승인의 `Performed`·`CouldNotPerform`과 다시 본 가용성의 `Unavailable`, 네 기다림에는 그 승인의 `Performed`·`CouldNotPerform`. 다른 카드의 번호, 다른 승인, `Refused`와 `Withdrawn`(모델의 것), `AwaitingApproval`과 끝난 카드에는 `NotAwaiting`이고 카드는 그대로다. 통로의 `Withdrawn`은 `Checking`이나 `AwaitingApproval`인 카드를 `Ended(Withdrawn)`으로 끝내고 답한다(`Checking`이면 `OperateEvent::Ended`도). 수행 중인 카드와 네 기다림은 그대로 둔다(끝까지 가고 그 결과를 답한다). 이미 답한 요청과 모르는 요청의 철회는 아무것도 하지 않는다: 서버의 두 스레드가 앱이 방금 답한 요청의 철회를 보낼 수 있다(판정 AIC-M의 검토 계약의 문제 1, 계약 59의 6.4절).
- 독립 전송 답과 화면 이유의 표기가 다르면 조립은 같은 판정에서 얻은 둘을 `finish_unavailable`에 넘긴다. 모델은 `Ended(outcome)`과 통로에 원 답을 남기고 `OperationCard.unavailable_clause`에 화면 이유를 둔다. 대화 뷰는 이 값이 있으면 경고 행에 쓰며, 일반 거절은 결과의 이유를 그대로 쓴다.
- **턴 취소와 대화의 끝.** 턴 취소(`request_cancel`, 계약 42)가 받아들여지면 그 턴의 `Checking`, `AwaitingApproval`과 네 기다림의 카드를 `Ended(Refused(TurnCancelled))`로 끝내고 답한다. 그 턴의 끝이 오기 전에 오는 요청도 같다. 대화가 닫히면(`closing`, `unavailable`, `close`) 끝나지 않은 카드를 `Refused(ConversationClosed)`로 답하고 통로를 닫는다(통로가 이미 끝났으면 그 끝의 까닭을 그대로 두고, 아니면 `Ended(Closed)`). 그 답은 통로의 마지막 줄이다(위 「닫기는 서버를 기다리지 않는다」). 카드는 대화가 지워질 때까지(`close`, 새 대화의 `accept_launch`) 남는다.
- **턴의 끝과 통로의 끝**(판정 AIC-A 수정 회차 1의 A3, 계약 59의 5절). 취소 없이 끝난 턴(`finish_turn`, `failed_host_turn`)은 그 턴의 카드 가운데 수행을 시작하지 않은 것(`Checking`, `AwaitingApproval`)을 `Ended(Refused(NoTurn))`로 끝내고 답한다(`Checking`이면 `OperateEvent::Ended`도). 수행 중이거나 사람의 창을 기다리는 카드는 끝까지 간다. 통로가 끝나면(`ChannelEvent::Ended`) 수행을 시작하지 않은 카드를 가용성 축의 `Ended(Unavailable(통로가 닫힘))`로 끝낸다: 답은 보낼 곳이 없어 보내지 않고, 사람은 그 뒤 [허용]할 수 없다(`NotAwaiting`). 수행 중이거나 사람의 창을 기다리는 카드는 끝까지 가고, 그 결과는 받지만 답은 버린다(끝난 통로에는 답을 넘기지 않는다). `OperateEvent::Ended`의 규칙은 같다: 조립이 잡고 있던 카드를 모델이 끝낼 때다. 조립이 잡고 있던 카드(`Checking`, `Performing`, 네 기다림)를 끝내면 `OperateEvent::Ended { card }`를 낸다: 조립은 그 카드만을 위한 창(벤치 실행 확인, 실행 전 확인)을 닫고 더 가지 않는다(계약 59의 4.3절). `allowed`는 대화와 함께 잊는다.
- **늘 허용 목록.** `allowed`는 사람이 `AllowInConversation`을 누른 차례의 동작 이름이다. `revoke_allowed(name)`은 그 이름을 빼고 사건을 낸다. 목록에 없으면 `NotAllowed(name)`이다. 거둔 뒤 그 동작의 다음 카드는 `AwaitingApproval`이다. 이미 `Performing`인 카드는 바뀌지 않는다(계약 59의 4.1절, `kind-allowed.operate`).
- **새 파일의 제안**(계약 59의 4.4절의 (b), 판정 AIC-A 수정 회차 1의 A2. 주도 세션이 허락한 계약 변경: `NewFileProposal::text`, `assess_new_file`, `accepted_new_file`, `AssistEvent::NewFileProposed`, `ReviewSnapshot::new_files`와 `NewFileRow`, `OperateError`의 세 갈래).
  - **제안.** `propose_new_file(NewFileProposal)`: `import_test`의 조립이 변환한 `.hbt`의 글(`text`)을 준다. 카드는 그 `import_test`를 같은 `source`와 `target`으로 수행 중이어야 한다(아니면 `NotAwaiting`, 없는 카드는 `UnknownCard`). 대상이 프로젝트 경로가 아니면(절대 경로, 드라이브, `\`, 빈·`.`·`..` 이름) `NotProjectPath`, 테스트 파일이 아니면 `NotATestFile`, 검토가 같은 대상을 이미 제안하면(대소문자 없이) `AlreadyProposed`다(셋 다 받은 글 그대로). 받으면 모델이 그 제안을 지니고 검토의 `new_files`에 둔다: 행의 차례는 검토의 행들 다음(`rows.len() + j`), 기준은 빈 문서다. 파일은 쓰지 않는다. 모델은 `AssistEvent::NewFileProposed { card }`를 낸다.
  - **분석.** 조립은 그 사건에 지금 검토의 분석이 일어나는 곳(`hbstudio`의 검토 준비)에서 같은 함수로 분석한다: 대상 자리에 무엇이 있으면 `파일이 이미 있음`, 그 밖에는 그 파일을 테스트 뿌리 하나로 더해 빈 기준과 견준 계획의 앞뒤 비교(`proposal::assess_new_file`: 문법 오류와 풀리지 않은 줄은 거부, 그다음 검토의 분석)다. 결과는 `assess_new_file(card, 결과)`로 온다. 그 전에는, 그리고 분석하지 못하면, 행은 분석 없는 검토 행이 보이는 그대로다: 수락할 수 없고 `쓸 수 없음(검사할 수 없음)`의 표시(분석하지 못했으면 그 까닭). 위험 없음으로 보이지 않는다. 위험(전원 넣는 줄, 오른 설정값, 관측 약화 같은 검토의 위험)이 있으면 행은 개별 확인이고 "모두 수락"에서 빠진다(`individual`). 거부(`파일이 이미 있음`, 문법, 미확정)는 행의 표시이고 수락할 수 없다.
  - **수락과 거절.** 파일은 한 덩어리로 수락한다. 수락은 지금 검토의 수락이 가는 조립의 길(`ReviewAction::Accept`의 그 행, `AcceptAll`)이다. 조립은 분석을 다시 하고(전원 넣는 줄은 실행 전 확인의 입력이 된다), 위험이 있는데 사람의 개별 확인이 없으면 거부한다. 그다음 새로 쓴다(덮지 않음: 그새 그 자리에 파일이 생겼으면 수락이 `파일이 이미 있음 {경로}`로 거부되고 그 파일의 바이트는 그대로다). 쓰면 `accepted_new_file(card)`로 제안이 검토에서 빠지고 그 파일이 탭으로 열린다. 거절(`reject_review`의 그 행, 모두 거절)은 제안을 버리고 아무것도 쓰지 않는다. 수락 뒤 그 파일은 사람이 수락한 내용이다.
  - **수명.** 제안은 대화의 것이다: 턴이 바뀌어도(`begin_prompt`, 턴의 검토, `publish_review`) 남고, 어떤 검토가 발행되든 모델의 목록이 보인다. 대화가 지워지면(`close`, 새 대화) 없어진다. `ReviewSnapshot::summary`는 새 파일의 줄을 모두 더한 줄로 센다.
  - **낡음**(꾸러미 AIC-STALE, 주도 세션이 허락한 계약 변경: `NewFileRow::stale`, `NewFileRow::shows`, `Assist::new_file_stale`). 행의 분석이 읽은 것이 바뀌면 조립이 `new_file_stale(card)`를 부르고 그 파일을 다시 분석한다(`hbstudio.md`의 「새 파일 제안의 낡음」). 그때 행은 `stale`이다: 표시(`notes`)는 그 행이 보이던 분석의 것 그대로이고, 수락할 수 없으며(`selectable` 거짓) "모두 수락"에서 빠진다(`individual` 거짓, `bulk_available`이 다시 셈). 낱말은 `ux.md` 3절의 신선도 `낡음` / `Stale`이고 그리는 것은 뷰다(`hbs_view_review.md`). 다음 분석(`assess_new_file`)이 오면 행은 그 분석을 보이고 낡음이 풀린다. 분석이 아직 없는 행(`analysed` 거짓)과 이미 낡은 행, 제안하지 않는 카드에는 아무것도 바꾸지 않고 `false`다. 거부를 보이는 행도 낡는다.
  - **본 분석으로 수락.** `NewFileRow::shows(분석)`은 그 행이 지금(낡지 않고, 분석이 왔고) 그 분석을 보이는지다: 그 분석이 행에 줄 표시, 수락 가능, 개별 확인이 행의 것과 모두 같다. 조립은 수락 때 다시 한 분석이 행이 보인 것과 다르면(사람의 확인이 필요해지거나, 위험이 다르거나, 수락할 수 없게 되면) 쓰지 않고 그 분석을 `assess_new_file`로 행에 보인다.
- **설정 11.** `set_operations_without_approval(on)`: 조립이 작업공간의 설정 값(`hbs_workspace`의 「AI 조작의 승인」)을 줄 때마다 부른다. 잘못된 값과 읽지 못한 파일은 조립이 `false`로 준다. 이미 `AwaitingApproval`인 카드는 바뀌지 않는다(다음 조작부터).
- **스냅샷.** `operations()`는 불변 판이고 카드 수에 비례해 복제하지 않는다(`Arc`). 카드는 대화의 기록 행 한도(행 256개)와 같은 한도로 끝난 것 가운데 오래된 것부터 빠지고 빠진 수를 `dropped`에 센다(`ConversationSnapshot::dropped_rows`와 같은 꼴). 끝나지 않은 카드는 빠지지 않는다. 모델이 바꿀 때마다 새 판을 짓고 `AssistEvent::ConversationChanged`를 낸다. 공개 필드는 이 골격의 다섯이 전부다: 구현 꾸러미 A는 필드를 더하지 않았다(뷰의 시험이 스냅샷을 구조체 식으로 짓는다).
- **카드의 글.** 동작의 제목은 두 언어의 짝이다. 팔레트에 같은 일의 명령이 있으면 그 제목이다. 아래 표는 계약이고, 글을 그리는 것은 뷰(`hbs_view_conversation`, 구현 꾸러미 V)다: 모델은 동작(`Operation`)만 지닌다.

  | 동작 | 제목 (English / 한국어) |
  |---|---|
  | `get_state` | Look at the state / 상태 보기 |
  | `list_tests` | List tests / 테스트 목록 |
  | `get_diagnostics` | Look at diagnostics / 진단 보기 |
  | `get_plan` | Look at the plan / 계획 보기 |
  | `get_run` | Look at the run / 실행 보기 |
  | `list_records` | List run records / 실행 기록 목록 |
  | `get_record` | Look at a run record / 실행 기록 보기 |
  | `list_packs` | List packs / 팩 목록 |
  | `list_profiles` | List DUT profiles / DUT 프로필 목록 |
  | `list_benches` | List bench files / 벤치 파일 목록 |
  | `open_folder` | Project: Open folder / 프로젝트: 폴더 열기 |
  | `new_project` | Project: New project / 프로젝트: 새 프로젝트 |
  | `open_example` | Open the example on the simulation bench / 시뮬레이션 벤치에서 예제 열기 |
  | `open_document` | File: Open file / 파일: 파일 열기 |
  | `new_test` | File: New test / 파일: 새 테스트 |
  | `save_document` | Tab: Save / 탭: 저장 |
  | `import_test` | Import test file / 테스트 파일 가져오기 |
  | `export_test` | Export test file / 테스트 파일 내보내기 |
  | `export_record` | Results: Export record / 결과: 기록 내보내기 |
  | `set_setting` | Settings: Set / 설정: 바꾸기 |
  | `choose_dut` | Workspace: Choose DUT profile / 작업공간: DUT 프로필 고르기 |
  | `choose_bench` | Workspace: Choose bench file / 작업공간: 벤치 파일 고르기 |
  | `choose_target` | Workspace: Choose target / 작업공간: 대상 고르기 |
  | `start_simulation` | Run: Start simulation run / 실행: 시뮬레이션 실행 시작 |
  | `debug_control` | Debug: Continue or step / 디버그: 계속 또는 step |
  | `set_breakpoint` | Debug: Breakpoint / 디버그: 중단점 |
  | `replay_plan` | Debug: Plan replay / 디버그: 계획 재생 |
  | `bench_discover` | Bench: Discover / 벤치: 탐색 |
  | `bench_connect` | Bench: Connect / 벤치: 연결 |
  | `bench_preflight` | Bench: Run preflight / 벤치: 사전 점검 시작 |
  | `start_bench_run` | Run: Start bench run / 실행: 벤치 실행 시작 |
  | `bench_close` | Bench: Close connection / 벤치: 연결 닫기 |
  | `stop_run` | Run: Stop / 실행: 정지 |
  | `pause_run` | Debug: Pause / 디버그: 일시 정지 |
  | `make_safe` | Bench: Make safe / 벤치: 안전 상태로 |

  인자의 줄은 `<인자 이름> <값>`을 ` · `로 잇는다(`file welcome.hbt · test Power on`). 인자 이름은 표의 철자 그대로이고 옮기지 않는다. 닫힌 값(`format`, `key`, `target`, `action`)은 표의 철자(`as_str()`)이고 설정의 `value`는 받은 글이나 정수다. 카드의 결과는 상태 줄이다: 결과의 낱말과 그 이유와 승인(`수행함 · 허용됨`, `쓸 수 없음(<reason의 그 언어>)`, `수행하지 못함(<reason>) · 허용됨`). 사실(`facts`)의 줄은 카드에 없다: 사실은 전송의 글이고 뷰는 전송 필드 이름을 읽지 않는다(설계 11장 규칙 5). 사람은 조작의 결과를 앱의 그 화면(실행 패널, 결과 보기, 탭)에서 본다(판정 AIC-V의 R5). 그 밖의 글은 구현 꾸러미 V가 정해 `hbs_view_conversation.md`에 적었다.
- 시험(수정 회차 1): `src/operate/tests.rs`의 `a_turns_end_and_a_channels_end_end_the_cards_not_begun`, `a_channels_end_ends_a_checked_card_and_lets_a_performing_one_finish`(A3), `a_new_file_proposal_is_a_review_row_that_its_analysis_makes_acceptable`(A2: 행, 분석 전, 분석의 셋, 거부 셋, 턴을 넘어 남음, 거절·수락·지움), `src/operate/new_file.rs`의 `a_project_path_is_slash_separated_names_inside_the_project`. 조립의 분석과 수락은 `hbstudio`의 `tests/aic_a`가 본다.
- 시험(꾸러미 AIC-STALE): `src/operate/tests.rs`의 `a_new_file_row_is_stale_until_its_next_analysis_and_shows_only_its_own`(분석 전에는 낡지 않음, 낡은 행의 표시·수락·모두 수락, 다음 분석이 풀음, 거부를 보이는 행의 낡음, `shows`의 같음과 다름). 조립이 언제 낡게 하고 다시 분석하는지와 수락은 `hbstudio`의 `tests/aic_stale`이 본다.
- 시험(구현 꾸러미 A): `src/operate/tests.rs`가 손 기준 `fixtures/s10/control/*.operate` 열넷의 `p>` 줄을 통로의 사건으로 주고 `!` 줄의 카드 상태·승인 차례와 `p<` 줄의 답(모델이 채널의 일에 넘긴 답을 코덱으로 쓴 바이트)을 견준다(`the_references_give_their_card_states_and_answers`, 조립과 사람의 몫은 시험이 한다). 같은 파일의 `a_cancelled_turn_refuses_its_cards_that_have_not_performed`, `the_conversations_end_refuses_its_open_card_and_closes_the_channel`, `a_withdrawal_ends_only_a_card_that_has_not_performed`, `setting_11_and_the_allowed_list_decide_only_what_they_cover`, `a_call_out_of_the_cards_state_is_refused`, `the_card_bound_keeps_the_open_card`, `a_delivery_of_an_earlier_channel_is_dropped`. `tests/operate.rs`는 실제 `host::Channel`과 시험이 맡은 파이프 손님으로 인사와 그 거부 셋(`ticket-refused`, `protocol-unsupported`, `hello-required`), 조회 하나, `busy`, 파이프 버퍼보다 긴 답과 그 뒤의 닫기를 본다(계약 59의 9절의 「시험(구현 꾸러미 AIC-A)」. 마지막 시험은 꾸러미 AIC-CLOSE가 바꿨다).
- 시험(꾸러미 AIC-CLOSE): `src/operate/link/tests.rs`가 실제 채널과 시험이 맡은 파이프 손님으로 배경의 일을 본다. `a_dropped_link_does_not_wait_for_an_answer_the_server_does_not_read`(서버가 읽지 않는 긴 답을 쓰는 동안 모델이 줄을 끊으면 일이 끝나고, 손님은 온전한 줄 없이 파이프의 끝을 읽음), `answers_taken_are_written_without_the_tasks_next_turn`(한 차례에 넘긴 두 답이 일의 다음 차례 없이 차례대로 감), `the_close_writes_its_last_answer_when_the_pipe_takes_it`(쓰는 답이 없을 때 마지막 답이 `channel-closed.operate`의 줄로 감), `the_last_answer_is_not_written_after_an_answer_the_close_ended`, `a_last_answer_the_pipe_does_not_take_at_once_is_not_waited_for`. `tests/operate.rs`의 `a_long_answer_the_server_does_not_read_ends_with_the_close`: 서버가 읽지 않는 긴 답이 쓰이는 동안 대화의 닫기가 전경에서 곧 돌아오고, 손님이 끝을 닫지도 더 읽지도 않았는데 파이프의 끝이 오며 그 답의 온전한 줄은 없다. `src/operate/tests.rs`의 `the_conversations_end_refuses_its_open_card_and_closes_the_channel`이 닫기의 답이 마지막 줄(`Command::Close`)임을 본다. 시험이 기다리는 손님의 읽기는 다른 스레드에서 하고 시험이 그것을 기다린다: 오지 않으면 gpui 시험 실행기의 한도(멈춘 시험 15초)에서 실패한다. 손님은 대화의 닫기 차례가 끝난 뒤에야(채널의 일이 닫는 이로 닫은 뒤) 끝까지 읽는다.
- 시험(꾸러미 LOAD-11): `tests/operate.rs`의 손님은 어떤 읽기도 시험의 스레드에서 하지 않는다. 그 스레드는 gpui 시험 스케줄러의 하나뿐인 스레드이고, 모델의 답을 채널의 스레드에 넘기는 일도 그 위에서 돈다. 읽기는 저마다의 스레드에서 하고 시험이 기다린다. 시험의 스레드에서 막히는 읽기는, 채널의 스레드가 그 차례에 일을 깨워(다음 사건의 future를 줌) 일을 예정된 상태로 만들어 두고 실행 목록에는 차례가 끝난 뒤에야 넣으면, 시험 자신의 깨움이 흡수되어 넘기지 못한 답을 영원히 기다렸다. `an_answer_whose_wake_comes_after_the_turn_reaches_the_waiting_guest`가 그 차례를 정해 만든다: 답을 모델에 주는 전경의 일을 시험의 다른 스레드가 차례가 끝난 뒤에 깨우고, 손님이 그 답을 기다린다. 손님의 읽기가 스케줄러의 스레드를 막으면 답이 오지 않아 감독기의 사례 한도에서 실패한다. 시험의 스레드를 일부러 막는 `src/operate/link/tests.rs`의 `answers_taken_are_written_without_the_tasks_next_turn`은 실행기 없이 시험이 일을 손수 폴링한다(인사의 사건까지, 두 답 뒤 한 번, 두 줄을 읽기까지 다시 폴링하지 않음): 실행기의 차례로는 그 차례가 답을 받았는지 알 수 없다(수정 회차 1).

## 강제 종료 뒤 남는 대화 사본

정상 종료에서는 상대 프로세스 회수를 확인한 뒤 그 대화의 작업 사본과 지식 스냅샷을 지운다. 앱의 강제 종료 또는 프로세스 회수 미확인 시 Local AppData 아래 hbstudio/conversations/session-*에 붙인 파일과 스냅샷이 남을 수 있다. 다음 시작에서 이 폴더를 자동 정리하지 않는다. 에이전트 로그인의 전용 홈은 대화 폴더와 수명이 다르다.

## FX-UI2b · 권한 카드, 검토의 줄 비교, 가린 필드 (판정 96)

- **권한 카드(FR-UXB-16).** `PermissionCard`는 도구 호출 id(`tool`) 곁에 에이전트가 그 호출에 대해 알린 제목(`title`), 종류(`kind`, ACP 철자 그대로), 위치(`locations`)를 싣는다. 값은 같은 턴의 도구 호출과 갱신을 합친 것(계약 42의 범위 합치기)이다. 알리지 않은 값은 `None`이고 짓지 않는다. 시험: `src/session.rs`의 `a_permission_card_keeps_the_tool_title_kind_and_locations`(손 요청 `fixtures/s6/acp/titled-permission.json`).
- **검토의 줄 비교(FR-UXB-17, FR-ALL-24).** `ReviewSnapshot::changes(row) -> Option<RowChanges>`는 행의 조각이 바꾸는 줄과 제안하는 줄을 변경마다 차례로 준다. `DiffLine`은 쪽(`DiffSide::Removed`, `Added`), 그 쪽 문서의 1부터 센 줄 번호, 글이다. 줄 끝만 바뀐 변경은 글 끝에 그 줄 끝의 표시(`␍␊`, `␊`)를 붙인다(행의 발췌와 같다). `RowChanges::before`와 `after`는 각 쪽의 첫 줄과 끝 줄이고, 줄이 없는 쪽은 `None`이다. 조각이 없는 행(거부된 파일)은 `None`이다. 문서 크기에 비례하는 일이므로 뷰는 그리기 밖에서 부른다.
- **가린 필드(FR-UXB-32).** `profile_attachment::hidden_fields(원본)`은 DUT 프로필 사본이 싣지 않는 뿌리 키(`features`와 `var` 밖의 모든 키)를 파일 차례로 준다. `bench_attachment::hidden_fields(원본, 장비)`는 벤치 사본이 싣지 않는 키를 준다: 뿌리의 `device` 밖의 키, 다른 장비(`device.<이름>`), 고른 장비의 `driver` 밖의 키(`device.<장비>.<키>`). 첨부 칩이 이 이름들을 보인다. 시험: 두 모듈의 `a_profile_copy_names_every_key_it_leaves_out`, `a_bench_copy_names_every_key_it_leaves_out`.

## FX-UI2c · 도구의 자리, 변경 요약, 위치 없음 거절 (판정 96)

- **도구의 자리(ux 8.1, FR-UXB-16의 둘째 몫).** `ConversationRow::tool_call()`은 그 행이 알리는 도구 호출의 `toolCallId`다: 도구 호출과 갱신의 보고 행(머리, 내용, 비교, 터미널, 원문)과 권한 요청 행이 그 id를 갖고, 다른 행은 `None`이다. 대화 패널은 대기 중인 권한 카드를 그 도구의 마지막 행 뒤, 기록 안에 그린다(계약 42의 대화 패널). 시험: `src/session.rs`의 `the_rows_of_a_tool_call_and_its_permission_request_name_that_call`(손 갱신 `fixtures/s6/acp/titled-tool-call.json`).
- **변경 요약(ux 8.1 [출발점], FR-UXB-17의 셋째 몫).** `ReviewSnapshot::summary() -> Option<ReviewSummary>`는 검토가 제안하는 것을 센다: `files`(제안이 있는 파일 수, 행이 아니라 파일), `removed`·`added`(비교한 조각의 지우는 줄과 넣는 줄, `changes`의 줄 수), `uncounted`(비교하지 못한 파일 수. 그 줄은 세지 않는다. 0줄로 치지 않는다). 제안이 없으면 `None`이다. 행마다 `changes`를 읽으므로 뷰는 그리기 밖에서 부른다. 시험: `src/proposal/tests.rs`의 `the_change_summary_counts_files_and_compared_lines_and_keeps_the_uncompared_apart`.
- **위치 없음 거절.** 계약 42(`hbs_agent`)의 `Denial::NoLocation`은 기록 행 `권한 거절(사본 폴더 안의 위치 없음)` / `Permission refused (no location in the copy folder)`이다.

### FX-UI2d · 한 언어 장치의 자리 (판정 96 9절, FX-UI1b 요청 3)

- **호스트 행의 두 언어.** `ConversationRow`는 호스트가 쓴 행의 글을 두 언어의 짝(`HostMessage`)으로 쥔다. `body`는 그 영어다. `body_in(언어)`는 짝에서 그 언어를 읽는다. 사람과 에이전트의 글은 지금처럼 쓴 그대로다. 행의 바이트 한도는 두 언어를 센다(같은 글이면 한 번).
- **통신 고장.** `HostMessage::transport(머리, 고장)`은 에이전트 통신의 고장(`acp::TransportError`, 계약 42의 `hbs_agent`)을 두 언어의 머리 아래 `hbs_rpc`의 `Error::said`로 쓴다: `<머리> · <operation> · <detail>`, 있으면 ` · <경로>`, ` · <남긴 바이트>`(UTF-8이 아니면 바이트마다 빈칸과 16진). 통신의 `Display`는 그 둘레에 영어 낱말(`[excerpt: …]`)을 붙이므로 쓰지 않는다. 꾸러미 FU3-KIT K6 앞에는 `<kind의 철자>`(`Debug` 꼴)가 operation 뒤에 있었고 UTF-8이 아닌 바이트를 U+FFFD로 읽었다.
  - 기록 행 「통신 오류」(Transport error)의 본문은 `엔진 원문: …` / `Engine raw text: …`다(`HostMessage::transport_fault`, 꾸러미 UXR-L3. 전에는 옛 표지 `통신 원문 · …` / `Transport message · …`).
  - 제어 메시지를 보내지 못한 알림은 `제어 메시지를 보내지 못함 · …`이다.
- 시험: `src/lib.rs`의 `a_host_row_and_a_transport_fault_read_in_each_language`.

### 통신의 사건과 고장의 글 (꾸러미 FU3-KIT K6)

대화의 통로 글은 `hbs_rpc`의 `said`(`hbs_rpc.md` 「사람이 읽는 글」)가 짓는다. 엔진의 화면과 콘솔, 적합성 실패가 같은 사실에 쓰는 낱말과 같다. 두 언어다.

| 사건 | 기록 행의 머리 | 본문(영어 / 한국어) |
|---|---|---|
| `Ended(InputClosed)` | 연결 종료 / Connection closed | `Standard input closed` / `표준 입력이 닫힘` |
| `Ended(StdoutClosed)` | 연결 종료 | `Standard output closed` / `표준 출력이 닫힘` |
| `Ended(OwnerDropped)` | 연결 종료 | `Connection owner closed` / `연결 소유자가 닫힘` |
| `Ended(Fault)`, `Fault` | 연결 종료, 통신 오류 / Transport error | `Engine raw text: <Error::said>` / `엔진 원문: <Error::said>`(꾸러미 UXR-L3) |
| `Dropped` | 통신 오류 | `Discarded messages / faults: <m> / <f>[ or more]` / `버린 메시지 / 형식 위반: <m> / <f>[ 이상]` |
| `StderrDropped` | 에이전트 표준 오류 / Agent stderr | `Discarded stderr bytes: <n>[ or more]` / `버린 표준 오류 바이트: <n>[ 이상]` |

- 앞에는 같은 사실을 자기 낱말로 지었다: `Input closed` / `입력 닫힘`, `Agent output closed` / `에이전트 출력 닫힘`, `연결 소유자가 닫음`, 머리 `Omitted messages / errors` / `생략된 메시지 / 오류`와 `Omitted stderr bytes` / `생략된 표준 오류 바이트` 아래의 수(하한은 `+`). 끝 사유와 버린 수는 이제 호스트의 두 언어 글(`HostMessage`)이다.
- 에이전트 요청이 통신에 진 오류(`peer::acp_message`): `Transport`는 `에이전트 통신 실패 · <Error::said>`, `NoResponse`는 `에이전트 응답 없음 · <EndReason::said>`다(영어 `Agent transport failed · …`, `Agent did not respond · …`). 받은 메시지가 있으면 그 원문이 뒤에 붙는다. 앞에는 머리만 보였다.
- 표준 오류의 글(`Stderr`)과 받은 메시지(`Message`)는 그대로다. 글이 아니라 상대가 쓴 바이트다.
- 시험: `src/display.rs`의 `the_transport_s_facts_are_said_in_the_words_of_the_engine_and_the_conformance`(표의 행마다 두 언어의 손 글과 `said`의 글), `an_agent_error_of_the_transport_says_the_fault_or_the_end`.

## 제안의 출처

검토한 턴의 `ReviewSnapshot::origin`에는 확인한 실행의 에이전트 이름과 1부터 시작하는 요청 번호가 있다. 취소된 턴의 이전 제안 복구와 적용 뒤의 재비교는 그 출처를 보존한다. 조작 카드의 새 파일은 카드를 만든 턴을 보존하며 다음 요청에서도 바뀌지 않는다. 확인할 수 없는 출처는 `None`이다.

### 대화의 말머리 (ADR 0054, J38)

사람이 보낸 말과 ACP의 사람 발화는 `You` / `나`로 표시한다. 응답 행의 두 언어 말머리는 그 요청을 승인했을 때의 제공자 이름이다. 요청 밖의 세션 알림은 확인한 같은 세션의 이름을 사용한다. 제공자를 모르는 발화는 `Unknown` / `알 수 없음`을 사용한다. 생각, 도구 보고, 권한 요청, 호스트 메시지는 각각의 말머리를 유지한다. 이후의 제공자 선택은 이미 발행한 행의 말머리를 바꾸지 않는다.

## 꾸러미 BB3-FIX-TAIL: 실패한 파일 걸음의 원인 (판정 J85, J106)

- **원인의 글.** 파일 걸음이 실패한 원인은 운영체제의 오류 코드가 있을 때만 그 시스템의 글이다. 앞뒤 공백을 지우고, 비었으면 `시스템 오류 {code}`다. 두 언어에서 같다.
  - 코드가 없으면 시스템이 준 오류가 아니다(표준 라이브러리나 `hbs_agent`가 지은 영어 글). 원인은 두 언어의 `시스템의 글 없음` / `No system text`다.
  - 비공개 `host_message::io_cause_in`이 짓는다. `hbs_workspace`의 `document_words::io_text_in`과 같은 규칙이다.
  - 앞 판은 코드와 상관없이 `hbs_agent::IoFailure::message`를 그대로 실었다.
- **쓰는 곳.**
  - 열지 않은 파일의 읽기(`unopened::read_unopened`): `파일을 읽지 못함 · {원인}`
  - 대화 작업 폴더의 입출력 오류(`peer::workspace_error`): `작업 폴더 입출력 오류 · {경로} · {원인}`. 사본의 준비, 회수, 정리, 지식 사본, 조작 표의 실패가 이것으로 보인다.
  - 읽지 못한 사본의 검토 거부: 같은 글이다.
- **검토 거부의 갈래 `ReviewRefusal::Workspace(Box<hbs_agent::WorkspaceError>)`.** 상자에 담아 다른 거부의 크기를 늘리지 않는다. 회수한 사본을 읽지 못한 거부(`peer::collected_proposal`의 `DocumentResult::Unreadable`)는 이제 미리 지은 글(`Explained`)이 아니라 그 오류 값이다. 원인이 두 언어의 고정 낱말일 수 있어서다. 그 글(`refusal_message`)은 대화 알림의 `workspace_error`와 같다.
- **시험.**
  - `src/peer.rs`의 `a_workspace_failure_says_the_systems_text_or_no_system_text`: 코드 있음, 표준 라이브러리 오류, 앱의 오류를 두 언어로 본다. 대화 알림과 검토 행이 같은 글인지도 본다.
  - `src/unopened.rs`의 `a_file_not_read_says_the_systems_text_or_no_system_text`: 없는 파일은 운영체제의 글이고, NUL이 든 경로는 `시스템의 글 없음`이다.

## 꾸러미 UXR-FLOW: 이유의 설정

- `HostMessage::setting: Option<u8>`는 그 이유를 고치는 설정의 index(`SettingKey::index`)다. `with_setting(index)`가 붙인다. 조립이 에이전트 경로의 이유(비었음, 파일이 없음, 파일이 아님)에 붙이고, 대화 패널이 [설정 열기]로 보인다. 그 밖의 이유는 `None`이다.

## 꾸러미 UXR-L3: 원문 표지, 크기, 영향의 대상

[ADR 0070](../adr/0070-ui-review-owner-answers-and-language-rule.md)과 [`ux.md`](../spec/ux.md) 13절의 이 크레이트 몫이다. 꾸러미 UXR-L2가 남긴 자리(판정 UXR-W의 「UXR-L2」 4)를 닫았다.

- **통신 고장의 표지.** `hbs_rpc`의 `Error::said`는 이름 붙은 한계(`ux.md` 13.1)의 한 글이다. 그 글은 엔진 쪽 표지 뒤에 선다: `HostMessage::transport(머리, 고장)`은 `<머리> · 엔진 원문: <said>` / `<head> · Engine raw text: <said>`, 머리 없는 `HostMessage::transport_fault(고장)`은 `엔진 원문: <said>` / `Engine raw text: <said>`다. 표지는 선언(`RawSource::Engine`)에서 읽는다. 옛 표지 `통신 원문` / `Transport message`와 그 상수는 없어졌다.
- **운영체제의 글.** 실패한 파일 걸음의 원인(`io_cause_in`, 판정 J85)에서 시스템의 글은 운영체제 표지 뒤에 선다: `운영체제 원문: <글>` / `OS raw text: <text>`. `시스템 오류 {code}`와 `시스템의 글 없음`은 제품의 낱말이라 표지가 없다. 대화 작업 폴더의 오류(`peer::workspace_raw`)와 열지 않은 파일의 읽기(`read_unopened`)가 이것을 쓴다.
- **TOML의 글.** 검토 거절 `ReviewRefusal::Toml`의 해석기 글은 `해석기 원문: <글>` / `Parser raw text: <text>`다.
- **크기.** 바이트 수는 `hbs_schema::byte_size`의 꼴이다(`{n}바이트` / `{n} bytes`, 1이면 `1 byte`). 전에는 홀로 쓴 `{n} B`였다. 대화 작업 폴더의 남은 항목(`peer::extra_messages`: `<경로> · <크기>`), 사본이 UTF-8이 아님과 사본이 한도를 넘음이다. 뒤의 둘은 거절의 새 갈래다: `ReviewRefusal::CopyNotUtf8 { size, excerpt }`(`UTF-8 오류` / `Invalid UTF-8`, `<크기> · <앞 바이트의 16진>`), `ReviewRefusal::CopyTooLarge { size, limit }`(`사본 크기가 한도를 넘음` / `Copy exceeds size limit`, `<크기> · 한도 <크기>` / `<size> · limit <size>`). 전에는 `Explained(머리, "<n> B …")` 한 글이었다. `Explained`의 글은 이제 경로, 이름, 대상처럼 두 언어에서 같은 값뿐이다.
- **영향의 대상.** 검토 행의 위험 메모는 `hbs_plan::Impact.subject`(`LocalizedText`, `hbs_plan.md`의 「UXR-L3」)의 두 언어를 읽는다. 전에는 한 글을 `.into()`로 두 언어에 냈다.
- 시험: `src/display.rs`의 `the_transport_s_facts_are_said_in_the_words_of_the_engine_and_the_conformance`, `src/lib.rs`의 `a_host_row_and_a_transport_fault_read_in_each_language`, `src/peer.rs`의 `a_workspace_failure_says_the_systems_text_or_no_system_text`, `src/unopened.rs`의 `a_file_not_read_says_the_systems_text_or_no_system_text`. 언어 원본 시험(`hbs_cli`의 `tests/language_sources/`)은 이제 이 크레이트도 읽는다: 문법, 영어의 단수, 금지 이형, 다시 친 표지(손 목록의 면제 줄 둘을 지웠다).

## 꾸러미 UXR-FIN: 통로 오류의 글

- **`operate::link::channel_error_in(lang, error)`**(크레이트 안). `ChannelError`를 화면의 언어로 말한다: `Io(글)`은 `운영체제 원문: {글}`, `Ended(끝)`은 대화 패널의 낱말(`통로가 닫힘`, `통로 인증 실패`, `통로 규약 오류 {이름}`, 끝의 `Io`는 `통로가 닫힘: 운영체제 원문: {글}`), `Unwritable(원인)`은 코덱(`hbs_wire`, 엔진 쪽의 이름 붙은 한계)의 영어 글을 `엔진 원문: ` / `Engine raw text: ` 뒤에. 전에는 운영체제의 글과 값의 `{:?}` 철자를 한 글로 두 언어에 실었다.
- **쓰는 곳.** AI 조작의 답을 보내지 못한 알림(`카드 {n} · {원인}`), 통로를 만들지 못한 이유(`통로를 만들지 못함: …`), 통로의 표를 코덱이 쓰지 않은 이유(`엔진 원문: …`).
- **통로의 끝.** 닫기가 실패하면 그 끝은 만난 끝 그대로이고(`Io`는 시스템의 글, `Ended`는 그 끝), 통로 스레드를 만들지 못하면 `ChannelEnd::Io(시스템의 글)`이다(전에는 `Debug` 철자).
- **시험.** `src/operate/link/tests.rs`의 `a_channel_error_is_said_in_each_language_with_its_raw_marker`, `src/operate/tests.rs`의 답을 보내지 못한 알림(두 언어의 표지).

## 꾸러미 UXR-FIN2: 통로 끝의 글

- `operate::channel_end_in(language, &ChannelEnd) -> String`이 공개다: 대화 패널의 머리 아래 줄이 이 글을 쓴다. 깨진 통로(`ChannelEnd::Io`)의 시스템 글은 운영체제 원문 표지 뒤에 선다(`통로가 닫힘: 운영체제 원문: {글}`). 패널이 같은 글을 따로 짓던 자리는 없어졌다(`hbs_view_conversation`의 `operations.rs`).

## 꾸러미 UXR-W3N: 끊긴 세션의 기록, 닫은 대화, 검토의 행 (계약 변경 UXR-C4, ADR 0072의 결정 3)

화면의 규칙은 `ux.md` 8.2절, 뷰는 `hbs_view_review.md`와 `hbs_view_conversation.md`의 「꾸러미 UXR-W3N」이다. 요구는 ACC-7.48, ACC-7.49다.

```rust
pub const CLOSED_CONVERSATIONS_KEPT: usize; // 8 [출발점]
pub struct ClosedConversation {
    pub agent: &'static str, pub started_utc: i64, pub turns: u64,
    pub rows: Arc<VecDeque<ConversationRow>>, pub dropped_rows: u64,
    pub cards: Arc<[ClosedCard]>, pub dropped_cards: u64,
}
impl ClosedConversation { pub fn started_text(&self) -> String; }
pub struct ClosedCard { pub number: u64, pub operation: Arc<Operation>, pub state: ClosedCardState, pub unavailable_clause: Option<Words> }
pub enum ClosedCardState { Performed(Approval), Other(CardState) }
pub struct ClosedConversations { pub conversations: Arc<[Arc<ClosedConversation>]>, pub dropped: u64 }
pub fn utc_text(seconds: i64) -> String; // `YYYY-MM-DD hh:mm:ss`
impl Assist { pub fn closed_conversations(&self) -> ClosedConversations; }
pub enum EntryKey { Row { file: AttachmentId, unit: Option<usize>, place: Option<(usize, usize)> }, NewFile { card: u64 } }
impl ReviewSnapshot {
    pub fn entry_key(&self, index: usize) -> Option<EntryKey>;
    pub fn source_line(&self, index: usize) -> Option<(AttachmentId, u32)>;
    pub fn counts(&self) -> (usize, usize);
}
```

- **끊긴 세션의 기록.** `Assist::close`가 대화의 행, 조작 카드(끝난 상태로), 통로의 끝을 지운다는 앞의 동작을 바꿨다: 열린 카드는 지금처럼 `conversation_closed`로 거부되고, 권한 카드는 답할 수 없어 비고, 세션의 선택지가 비고, 새 파일의 제안이 없어지고 앞 통로가 아직 보내는 것은 버려진다(`forget_proposals`). 행과 카드는 다음 `accept_launch`까지 남는다. `unavailable`은 앞처럼 행을 남긴다.
- **결정의 행.** 사람이 권한 요청에 답하면(`decide`, `reject`) 그 도구 호출의 행 `권한 답함` / `Permission answered`이 더해진다: 고른 선택지의 에이전트 이름, 거절 선택지 없는 거부는 `거부` / `Rejected`(두 언어). 닫은 대화가 요청과 결정을 보이는 행이다.
- **닫은 대화.** `accept_launch`가 새 대화를 열기 전에 앞 대화가 그린 것(행이 있거나, 버린 행이 있거나, 카드가 있을 때)을 `ClosedConversation`으로 지닌다: 그 띄우기의 에이전트 이름과 시각(`SystemTime`, UTC 초), 요청 수, 행(같은 `Arc`), 카드. 수행한 카드는 승인만 지니고 조작의 사실(`facts`)은 지니지 않는다. 첨부의 글, 가리기 전의 값도 지니지 않는다(행은 화면이 그린 글이다). 새것이 앞이고 `CLOSED_CONVERSATIONS_KEPT`를 넘으면 가장 오래된 것을 버리고 센다. 메모리에만 있고 디스크에 쓰지 않는다.
- **검토의 행.** `entry_key`는 목록 항목의 정체(뷰가 선택을 잇는 데 쓴다), `source_line`은 [원문 줄로 가기]의 자리(첫 바꿈이 바꾸는 기준의 첫 줄, 넣기만 하면 넣는 자리의 앞 줄, 처음에 넣으면 1. 단계 범위의 사본은 문서 전체의 제안으로 바뀐 뒤라 문서의 줄이다. 가린 사본의 줄은 가린 사본의 줄 번호다), `counts`는 (조각 행, 새 파일)이다.
- 시험: `closed::tests`(손으로 셈한 UTC 날짜, 아홉째가 첫째를 버림), `operate::tests::a_closed_conversation_keeps_what_was_drawn_and_not_the_facts`, `operate::tests::the_conversations_end_refuses_its_open_card_and_closes_the_channel`(닫은 뒤 카드가 남고 다음 띄우기가 지움), `session::tests::the_answer_to_a_permission_request_stays_in_the_history`.
