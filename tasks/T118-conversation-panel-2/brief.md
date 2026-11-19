# T118 AI 대화 패널 1차 2부(AI-1c-2): 범위 첨부와 여러 첨부, 도구 카드 상세, 원문 사건 보기, 열 때 지식 상세, 대화 오류의 사람 문구 (`hbs_view_conversation`, `hbs_project` conversation의 문구)
- task: T118-conversation-panel-2 | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T118-conversation-panel-2 | base: main@7d7214abfbf7567f4ec5c3df61f9b4e0704f0c4c | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-1 | 리뷰 깊이: 전체
- 매니저(09:1x): main 7d7214a의 `hbs_view_conversation` 생성 함수와 키 등록 함수의 꼴(이름, 인자, 돌려주는 것)을 바꾸지 않는다. 같은 때 조립 4차(T117, dev-b)가 그 꼴로 실행 파일에 등록한다. 리뷰 중인 T116도 `docs/interfaces/hbs_project.md`를 고쳤다(20·22절). 이 작업은 17.8절만 고친다.

T113(AI-1c-1, main e9792f5)의 뒤쪽이다. 나눔은 조율 폴더 `notes\drafts\ai-panel-brief.md` 2절과 T113 지시서 머리의 "1c-2"를 따른다. 담당 dev-a의 차례는 T116 다음이다.

이 초안은 main 7d7214a의 코드와 접점 문서로 대조했다(`reviewer.md` 2절의 다섯 점검).
- **표면**: 기대는 표면이 공개되어 있고 그 뜻대로 쓸 수 있는지 코드로 확인했다(문제 3).
  - 범위 첨부, 공유 선택, 도구 카드의 각 필드와 출처 사건, 열 때의 지식은 지금 공개 표면으로 읽고 만들 수 있다.
  - 사람용 문구가 없는 모델 갈래가 있어 이 작업이 더한다(결정 5).
- **의존**: 제품 코드에는 새 의존이 없다. 뷰는 공유 선택의 슬롯 키 값을 받아 그대로 범위 항목에 넣고 `tc`·`sequence` 필드만 읽으므로 그 타입을 이름 부를 필요가 없다. 시험이 슬롯 선택을 만들려면 `hbs_doc::SlotKey`를 이름 불러야 한다. `hbs_project`는 그것을 다시 내보내지 않고(`selection.rs`가 `hbs_doc`에서 직접 쓴다), 지금 패키지의 의존(gpui·`hbs_ui`·`hbs_project`)으로는 닿지 않는다. 그래서 dev 의존 `hbs_doc`(순수 계층, `hbs_view_slot`과 같은 `hbs_doc.workspace = true` 꼴)을 승인한다.
- **경로 밖 시험**: 없다. 바뀌는 단정은 모두 수정 가능 경로 안이다(문제 4).
- **겹침**
  - T116(dev-a, 앞 차례): `hbs_project`의 results·run_control과 접점 2 문서 20·22절. 이 작업은 conversation의 `types.rs`와 17.8절이다. 같은 파일은 접점 2 문서뿐이고 절이 다르다.
  - T115(dev-b): 새 `hbs_view_run`, 워크스페이스 members와 lock. 이 작업은 워크스페이스 `Cargo.toml`을 바꾸지 않고, lock은 `hbs_view_conversation` 항목의 의존 목록 한 줄만 바꾼다(T115의 새 항목과 다른 자리). 나중에 병합하는 쪽이 lock을 rebase로 맞춘다.

## 문제

1. **T113이 넘긴 1c-2가 남았다**(ux.md 8절·8.1절, AI-1·AI-2·AI-5)
   - 첨부는 보이는 CSV의 문서 전체 하나뿐이다. 공유 선택의 TC·슬롯을 범위로 붙일 수 없고, 여러 문서를 함께 붙일 수 없다(뷰가 "하나만 지원"으로 막는다).
   - 도구 카드는 kind·status·title만 보인다. content(글·diff·터미널·모르는 갈래), locations, 각 필드가 어느 사건에서 왔는지(source)를 볼 수 없다.
   - 원문 사건은 갈래와 160 scalar 미리 보기뿐이다. 원문 전체를 볼 수 없다.
   - 열 때의 지식은 출처·대역·연동 미검증 한 줄뿐이다.
   - 기록과 칩의 범위 표시가 늘 "문서 전체"이고, 첨부 이름(`document-N.csv`)만 보여 어느 사용자 문서인지 알기 어렵다.
2. **대화의 오류가 Rust Debug 꼴로 보인다**(T065 리뷰 F3, T079, T114와 같은 종류)
   - `Rejection`의 Display는 FormatUndecided·DocumentClosed·OptionNotSelectable 밖의 갈래에서 `대화 요청 거절: {self:?}`다. Knowledge 갈래는 `{state:?}, {failure:?}`다. 그래서 대기 글이 찼을 때 "대화 요청 거절: QueueFull", 같은 문서를 두 번 붙이면 "대화 요청 거절: DuplicateDocument"가 화면에 보인다(T113 시험이 그 글자를 단정한다).
   - 턴 결과 행의 오류도 같다. T113의 `TurnFailure` Display는 원래 오류의 Display를 그대로 담는데, 그 원래 문구가 Debug다.
     - `PromptError`: `prompt context rejected: {self:?}`
     - `TurnStartError`: `conversation turn: {self:?}`
     - `WorkspaceError`·`ResyncError`: `workspace|resync <경로>: {kind:?}`
     - `acp::Error`: `ACP: {kind:?}`
   - 지금은 문서 전체 첨부 하나라 덜 보이지만, 범위 첨부와 여러 첨부가 생기면 `UnknownTestCase`·`UnknownSlot`·`EmptySelection`·`DuplicateItem`·`OverlappingItems`·`ContextTooLarge`, 문서별 준비 결과, `AttachmentLimit`·`DuplicateDocument`가 늘 보이는 거절이 된다.
3. **지금 표면**(main 7d7214a와 대조했다)
   - **범위**(`hbs_project::conversation`에서 다시 내보냄, 17.8절)
     - `PromptScope::{WholeDocument, Selected(Vec<ScopeItem>)}`, `ScopeItem::{TestCase(u64), Slot(SlotKey)}`
     - `capture(&OpenedSource, PromptScope, cx) -> Result<AttachedDocument, Rejection>`: 그때의 문서 스냅샷을 얼려 칩·바이트·revision을 함께 묶는다. 범위 항목이 문서에 있는지는 보지 않는다.
     - `send`의 검사: 첨부는 `ATTACHMENT_LIMIT`(8)개까지, 같은 문서는 둘이 될 수 없다(`DuplicateDocument`), 닫힌 문서·다른 대화의 첨부는 거절이다.
     - 범위 항목은 턴을 시작할 때 `PromptError`로 검사된다: `EmptySelection`, `UnknownTestCase{tc}`, `UnknownSlot{slot}`, `DuplicateItem{item}`, `OverlappingItems{slot}`, `MissingRow`, `ContextTooLarge{size, limit}`(64 KiB) 등. 실패는 그 턴의 결과(`TurnFailure::Context`)로 기록된다.
     - `AttachmentInfo { id, name: "document-N.csv", stamp, scope }`. 사용자 문서의 경로는 담지 않는다.
   - **공유 선택**(`hbs_project::selection`): 프로젝트의 `SelectionModel::selection() -> Option<SelectionSnapshot { stamp, target: Row|Slot|TestCase, presence }>`. `SelectionTarget::Slot`의 키는 `ScopeItem::Slot`과 같은 `hbs_doc::SlotKey`다.
   - **도구 카드**(`ToolCard`, 17.8절)
     - `title`, `kind`, `status`, `content: Option<Reported<Vec<acp::ToolContent>>>`, `locations: Option<Reported<Vec<acp::ToolLocation>>>`
     - `Reported { value, source: Arc<DisplayEvent> }`. source는 그 필드를 마지막으로 보고한 사건이고 원문 메시지를 가진다.
     - `ToolContent::{Content(ContentBlock::{Text, Other{kind, raw}}), Diff{path, old_text: OldText::{NewFile, Text}, new_text}, Terminal{id}, Unknown{kind, raw}}`
     - `ToolLocation { path, line: Option<u64> }`
   - **원문 사건**: `DisplayEvent { event: Arc<acp::Event>, content }`. Update·InvalidMessage 등은 `message.raw()`로 받은 원문 전체를 읽는다. 전송 사건은 원문 메시지가 없다.
   - **열 때의 지식**: `opening_knowledge() -> Option<&Arc<LoadedKnowledge>>`(source: executable·root·default_location·profile, catalog, surrogate, contracts). 지식 상태 항목(`hbs_view_knowledge`)이 같은 값으로 자세히를 만든다.
   - **T113 뷰**(`hbs_view_conversation`): `create(workspace, conversation, launch, knowledge_executable, appearance, window, cx)`, `install_keymap`(Shift+Alt+A·X). 기록 준비는 백그라운드, 가상 목록. 첨부는 문서 전체 하나만이다.
4. **바뀌는 기존 단정**(모두 수정 가능 경로 안)
   - `crates\hbs_view_conversation\src\tests.rs`
     - 290줄 `notice().contains("QueueFull")`, 468줄 `contains("DuplicateDocument")`, 476줄: Debug 글자를 단정한다. 결정 5의 사람 문구로 바뀐다.
     - 475줄 `contains("하나만 지원")`: 여러 첨부(결정 2)로 뜻이 바뀐다.
   - `crates\hbs_project\tests\conversation_display.rs` 505~513줄은 `TurnFailure`의 Display가 원래 오류의 Display와 같음을 단정한다. **이 단정은 그대로 둔다**(결정 5는 Display를 바꾸지 않고 설명 함수를 더한다).
   - `hbs_project`의 다른 시험과 `hbs_agent`의 시험은 `Rejection`·`PromptError` 등의 글자를 단정하지 않는다(main에서 찾았다).

## 목표

1. 공유 선택의 TC·슬롯을 범위로 붙이고, 여러 문서를 함께 붙여 보낼 수 있다. 칩과 기록이 사용자 문서와 실제 범위를 보인다.
2. 도구 카드에서 content·diff·locations와 각 필드의 출처 사건을 펼쳐 읽는다. diff는 에이전트 보고이고 변경 제안이 아님이 보인다.
3. 기록의 항목에서 받은 원문 사건 전체를 읽는다.
4. 열 때의 지식을 자세히 읽는다.
5. 대화의 거절과 턴 결과 오류가 사람 문구로 보인다.

## 매니저 결정

1. **나눔**
   - 이 작업: `hbs_view_conversation`의 범위 첨부·여러 첨부·도구 상세·원문 보기·지식 상세, `hbs_project` conversation의 사람용 문구(결정 5), T113 리뷰의 경미 결함 둘(결정 7), 그 시험·견본·README, 접점 2 문서 17.8절의 문구 줄
   - 실행 파일 등록과 창 닫기 순서는 조립 4차다.
   - 2차(제안 검토·반영, "모른다" 표시, 모델·모드 선택, 알림)는 범위 밖이다.
   - 키트·셸·다른 뷰·`hbs_agent`와 대화 모델의 동작은 바꾸지 않는다. 모자라면 멈추고 보고한다.
2. **범위 첨부와 여러 첨부**
   - **범위로 붙이기**
     - 지금 프로젝트의 공유 선택이 TC나 슬롯이고, 그 선택의 문서가 지금 프로젝트의 열린 CSV이며, 선택의 stamp가 그 문서의 지금 stamp이고 presence가 Present일 때만 붙인다.
     - 그 밖(행 선택, 확인 중, 없음, 다른 revision, 형식 문서)은 붙이지 않고 그 이유를 보인다. 행 선택을 그 행의 슬롯으로 바꾸지 않는다.
     - 범위는 `PromptScope::Selected`로 `capture`한다. 선택의 TC 번호와 슬롯 키를 그대로 쓴다.
   - **한 문서의 여러 범위**: 같은 문서는 첨부가 하나여야 한다(`DuplicateDocument`). 같은 문서에 범위를 더하거나 빼면 그 문서의 첨부를 새 항목 목록으로 다시 `capture`해 바꾼다. 다시 캡처하면 그때의 revision이 칩에 보인다. 서로 다른 revision의 항목을 한 칩에 섞어 보이지 않는다.
   - 같은 항목을 두 번 넣지 않는다. TC와 그 안의 슬롯을 함께 넣는 것(`OverlappingItems`)은 칩에서 막아 이유를 보이거나, 모델의 거절을 결정 5의 문구로 보인다. 어느 쪽이든 조용히 빼지 않는다.
   - **여러 문서**: 서로 다른 문서를 `ATTACHMENT_LIMIT`까지 붙인다. 넘으면 그 거절이다. 문서 전체 첨부(T113)도 그대로 있다.
   - **칩**: 사용자 문서의 파일 이름과 경로(툴팁), 에이전트가 보는 첨부 이름, 기준 revision, 범위(문서 전체 또는 "TC n", "TC n / Sequence m"의 목록)를 보인다. 칩마다 뗄 수 있다.
   - **기록**: 보낸 글(User)의 첨부도 같은 꼴로 실제 범위를 보인다. 지금의 고정 "문서 전체"를 쓰지 않는다.
3. **도구 카드 상세**(17.8절)
   - 카드마다 상세를 펼친다(꼴은 네가 정한다). 상세는 고정 높이 가상 목록 안의 행이다.
   - **content**: 갈래마다
     - 글: 그 글. 페이지처럼 줄과 길이로 나눈 고정 높이 조각이며 합치지 않는다.
     - Other: 종류와 원문
     - Diff: 경로, 이전 글(또는 "새 파일"), 새 글을 각각 줄 목록으로 보인다. 머리에 "에이전트 보고 · 변경 제안 아님 · Studio가 적용하지 않음"을 둔다. Studio가 두 글의 차이를 계산해 보이지 않는다(변경 검토는 2차의 일이다).
     - Terminal: id와 "터미널 출력 제공 안 됨"
     - 모르는 갈래: 종류와 원문, "이 버전이 모르는 값"
   - **locations**: 경로와 줄(없으면 "줄 제공 안 됨"). Studio 문서의 행으로 잇지 않는다.
   - **source**: title·kind·status·content·locations마다 "출처 사건"을 보이고, 거기서 그 사건의 원문 보기(결정 4)로 간다.
   - 없는 필드는 "제공 안 됨"이다. 지어내지 않는다. 모든 값은 "에이전트 보고"다.
4. **원문 사건 보기**
   - Text·Content·Tool 필드·Plan·Notice·Raw 항목에서 그 항목의 사건(Text는 최근 조각의 사건) 원문 전체를 연다.
   - 원문은 받은 글자 그대로이고, 고정 높이 행으로 나눠 가상 목록에 보인다. 들여쓰기나 정렬로 다시 쓰지 않는다. 원문이 없는 사건(전송 사건)은 그 사실이다.
   - 나누기는 render 밖에서 한다.
5. **대화 오류의 사람 문구**(C2 결정 3과 같은 원칙)
   - `Rejection`의 Display를 모든 갈래에서 사람 문구로 바꾼다. `{self:?}` 갈래를 없앤다. Knowledge 갈래는 지식 상태의 사람 문구와 실패의 `description`을 쓴다. 갈래의 뜻은 그대로다.
   - 턴 결과 행에 나오는 `hbs_agent` 유래 오류에는 `hbs_project`에 설명 함수를 더한다(외부 타입이라 Display를 붙일 수 없다).
     - `TurnFailure`: Context의 `PromptError` 갈래 전부, Start의 `TurnStartError` 갈래 전부
     - 준비 실패(`WorkspaceError`)와 문서별 준비 결과(`ResyncError`), 수집 실패(`WorkspaceError`)의 종류
     - 턴 응답 오류(`acp::Error`)의 종류
   - **원래 Display는 바꾸지 않는다**(`TurnFailure`의 Display 포함. 문제 4의 T113 단정). 원래 타입의 값은 스냅샷에 그대로 남는다. 사람 문구에 Debug 글자를 넣지 않는다.
   - 뷰는 이 문구를 쓴다. 뷰에서 그 오류 타입을 `{:?}`로 보이거나 그 안의 `rpc` 오류를 가르지 않는다.
   - 경로: `crates\hbs_project\src\conversation\types.rs`. 문구가 길어 모듈을 나누면 `conversation\` 아래 새 파일 하나와 `mod.rs`의 모듈 선언 한 줄이다.
6. **열 때의 지식 상세**: 대화 머리의 "열 때의 지식"을 펼치면 실행 파일, 프로젝트 root, 기본 설치 위치 여부, 프로필(`description()`), 명령 수, 대역 시나리오 또는 "제공 안 됨", 근거 계약 ID, "연동 미검증"이 보인다. `knowledge_changed`면 그 사실을 함께 둔다. 판 정보처럼 해석하지 않는 값은 지식 상태 항목과 같이 "제공 안 됨"이다. IO 계층의 스냅샷 타입을 가르지 않는다.
7. **T113 리뷰의 경미 결함**(조율 폴더 `tasks\T113-conversation-panel\review-r2.md`)
   - F1: "항상 허용"·"항상 거절" 선택지가 고를 수 있는 단추로 그려져도 시험이 통과한다. 그 선택지가 비활성임을 시험이 잡게 한다.
   - F2: 이미 답한 권한 카드가 "권한 · 확인 대기"로 그려져도 시험이 통과한다. 카드의 "확인 대기"/"과거 기록" 구분을 시험이 잡게 한다.
   - 제품 코드는 지금 맞다. 시험만 더한다.
8. **키와 비용**
   - 새 앱 키를 두지 않는다. 펼침·원문 열기는 단추와 Enter·Space이고 Tab으로 닿는다.
   - render 안에 IO, 원문 나누기, diff 줄 나누기, 문구 준비가 없다. 큰 글(diff, 원문)은 백그라운드에서 행으로 준비하고 보이는 범위만 만든다(PF-1·PF-2).
9. **견본**: `examples\conversation.rs`에 장면을 더한다: 범위 첨부(TC·슬롯)와 여러 문서, 겹침·없는 TC의 거절, 도구 상세(글·diff·터미널·모르는 갈래·locations), 원문 보기, 지식 상세. 지금처럼 대본과 가짜 지식만 쓴다.
10. **담당과 리뷰.** 담당은 dev-a다. 리뷰는 reviewer-hbstudio-1이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-3은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(실제 에이전트 금지, 창·입력·화면 읽기 금지), 4절 규칙 4, 8절, 9절
- ADR 0012, `docs\spec\ux.md` 3절(고정 어휘)·8절·8.1절, `docs\spec\requirements.md` AI-1·AI-2·AI-5
- `docs\architecture\quality-rules.md` ST-3, PF-1·PF-2, FB-2, TS-1·TS-12
- `docs\interfaces\hbs_project.md` 17절(특히 17.4·17.8), 9절(공유 선택)
- 조율 폴더 `notes\acp-spec-excerpts.md` 5절(도구 호출의 content·locations), `notes\drafts\ai-panel-brief.md` 2절, `tasks\T113-conversation-panel\`의 보고서 r1·r2와 `review-r2.md`
- `crates\hbs_project\src\conversation\`(mod.rs, types.rs, transcript.rs), `crates\hbs_agent\src\prompt.rs`(`PromptError`), `crates\hbs_view_conversation\` 전부
- `crates\hbs_view_knowledge\src\presentation.rs`(지식 자세히의 꼴)

## 제약

### 수정 가능 경로
- crates/hbs_view_conversation/**
- crates/hbs_project/src/conversation/types.rs (사람용 문구: Rejection의 Display 바꾸기와 설명 함수 더하기. 결정 5)
- crates/hbs_project/src/conversation/mod.rs (문구 모듈을 나눌 때 선언 한 줄만)
- crates/hbs_project/src/conversation/text.rs (문구 모듈을 나눌 때만. 새 파일)
- crates/hbs_project/tests/conversation_display.rs (더한 문구의 시험만. 505~513줄의 단정은 그대로)
- Cargo.lock
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- crates/hbs_view_conversation/Cargo.toml (dev 의존에 hbs_doc 한 줄만. 시험이 쓸 때)
- Cargo.lock (hbs_view_conversation 항목의 의존 목록 한 줄만. 새 패키지와 새 외부 패키지는 없다)
- docs/interfaces/hbs_project.md (17.8절의 사람용 문구 줄만. 다른 절, 특히 T116의 20·22절은 건드리지 않는다)

### 접점
- 쓰는 접점: 접점 2(대화 서비스 17절, 화면용 표면 17.8절, 공유 선택 9절, 명령 지식), 위젯 키트(접점 3: 가상 목록, 단추, 툴팁)
- 제안할 접점: 접점 2 17.8절에 더한 사람용 문구(Rejection의 Display, 설명 함수). 뷰의 생성 함수와 키 등록 함수는 그대로다

### 승인된 의존성 변경
- `hbs_view_conversation`의 dev 의존에 `hbs_doc`(순수 계층, `hbs_doc.workspace = true`). 시험이 슬롯 키를 이름 불러 공유 선택을 만들 때만이다. 쓰지 않으면 더하지 않는다. 보고서에 무엇을 왜 더했는지 적는다.
- 대조한 것(main)
  - `hbs_view_conversation`의 일반 의존 gpui·`hbs_ui`·`hbs_project`, dev 의존 gpui `test-support`·`gpui_platform`·`futures`. 제품 코드는 이것으로 충분하다. 범위 항목의 슬롯 키는 공유 선택에서 받은 값을 그대로 쓴다.
  - `hbs_view_slot`의 매니페스트가 같은 꼴의 `hbs_doc.workspace = true`를 쓴다. gate가 뷰에서 순수 계층으로의 의존을 허용한다.
- 바꾸지 않는 것: 워크스페이스 `Cargo.toml`, 다른 패키지의 매니페스트. 새 외부 패키지는 없다.

### 범위 밖
- 실행 파일 등록, 창 닫기 순서(조립 4차)
- 2차: 제안 검토·반영(`apply`, 변경 요약 막대), Studio가 계산하는 diff, "모른다" 표시, 모델·모드 선택, OS 알림, 대화 기록 보관
- 도구 locations를 Studio 문서의 행으로 잇기, 터미널 출력 받기
- 행 선택을 범위로 바꾸기(TC·슬롯만)
- `hbs_agent`·대화 모델의 동작 변경(문구 더하기와 `Rejection`의 Display만)
- 키트·셸·다른 뷰·실제 에이전트를 띄우는 실행

### 그 밖의 제약
- **기존 시험**: `hbs_project`의 대화 시험(`src\conversation\tests.rs`, `tests\conversation.rs`, `tests\conversation_display.rs`, `tests\agent_launch.rs`)과 `hbs_agent`의 시험이 뜻을 바꾸지 않고 통과한다. T113 뷰 시험은 문제 4의 넷 밖의 단정을 바꾸지 않는다.
- **프로세스**: 시험과 견본은 대본(`ScriptBackend`, `Scene::update`)과 메모리 지식 backend만 쓴다. 에이전트·지식 통로·hilbench를 띄우지 않는다.
- **창과 입력**: gate의 시험은 gpui 시험 플랫폼이다. 시험 플랫폼 안의 가짜 키·클릭·IME 사건은 허용한다. 실제 창, 데스크톱 입력, 화면·창 상태 읽기는 쓰지 않는다. 견본을 띄우지 않는다.
- **사용자 정보**: `target\` 아래 가짜 자리만 쓰고 지운다(TS-12). fixture에 실제 경로를 넣지 않는다.
- **빌드**: gate는 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 부품의 모양과 배치, 문구 함수의 꼴, 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**: 변경은 수정 가능 경로뿐이다. 매니페스트·lock의 변경은 승인된 dev 의존 한 줄과 그 lock 줄뿐이다. 새 뷰 소스에 `hbs_agent`·`hbs_rpc` 글자가 없고, 오류·IO 값을 `{:?}`로 보이는 곳이 없다(리뷰어가 grep으로 확인).
2. **범위 첨부**(결정 2)
   - 공유 선택이 TC나 슬롯이고 조건이 맞으면 그 범위의 칩이 생기고, 보낸 글의 기록에 그 범위가 보인다.
   - 행 선택, 확인 중, 다른 revision, 형식 문서는 칩이 생기지 않고 이유가 보인다.
   - 같은 문서에 범위를 더하면 칩이 하나이고 항목이 늘며, 기준 revision이 다시 캡처한 것이다. 같은 항목은 두 번 들어가지 않는다. TC와 그 안의 슬롯의 겹침이 이유와 함께 드러난다.
   - 대본 문서에 없는 TC 번호로 보낸 턴은 그 이유가 사람 문구로 보인다.
3. **여러 첨부**: 서로 다른 두 문서를 붙여 보내면 칩 둘과 기록의 첨부 둘이 보인다. 한도를 넘거나 같은 문서를 다시 붙이면 사람 문구의 거절이다. 칩마다 사용자 문서 이름이 보인다.
4. **도구 상세**(결정 3): 대본의 도구 사건에서 글·diff(새 파일 포함)·터미널·모르는 갈래·locations(줄 있음/없음)가 각각 기대 문구로 보인다. diff에 "변경 제안 아님"이 있다. 필드마다 출처 사건이 보이고, 없는 필드는 "제공 안 됨"이다.
5. **원문 보기**(결정 4): 각 항목에서 연 원문이 받은 글자 그대로다(행을 이으면 원문과 같다). 전송 사건은 원문 없음이다. 1만 줄 원문에서 만드는 행이 보이는 범위에 비례한다.
6. **사람 문구**(결정 5)
   - `Rejection`의 모든 갈래, `PromptError`·`TurnStartError`의 모든 갈래, 준비·수집 오류, 턴 응답 오류의 문구가 각 갈래에서 나오고 Debug 글자가 없다(`tests\conversation_display.rs`).
   - `TurnFailure`의 Display는 그대로다(T113 단정 통과).
   - 뷰의 거절 알림과 턴 결과 행에 Debug 글자가 없다.
7. **지식 상세**(결정 6): 대본의 열기에서 상세의 항목이 기대 문구로 보이고, 지식이 바뀌면 그 사실이 함께 있다.
8. **T113 경미**(결정 7): 항상 선택지가 켜지거나 과거 카드가 "확인 대기"로 바뀌는 변이에서 실패하는 시험이 있다.
9. **키·비용**: 새 앱 키가 없다. 키보드만으로 2~7의 흐름이 된다. 큰 diff·원문이 render 밖에서 준비되고 가상 목록이다.
10. **견본**: 결정 9의 장면이 컴파일·시험된다(`test = true`).
11. **사용자 확인 필요 점검표**(15분, 견본): 범위 첨부와 여러 문서 칩, 겹침 거절, 도구 상세와 diff 표시, 원문 보기 스크롤, 지식 상세, 좁은 패널·높은 DPI
12. **보고**: 보고서에 다음을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.
    - 범위 첨부의 조건과 칩·기록의 꼴, 같은 문서의 다시 캡처 규칙
    - 상세·원문 보기의 배치와 키, 문구 표(근거: 17.8절, ACP 발췌 5절, `ux.md` 3절)
    - 더한 모델 문구의 표, 바뀐 기존 단정 넷과 이유
    - 시험의 수와 시간, gate의 시간

## 추측 금지

- 대본의 동작을 실제 에이전트의 동작처럼 쓰지 않는다. 실제 연동은 미검증이다(17.6절, ADR 0012).
- 도구 diff·locations·title을 Studio가 확인한 사실이나 변경 제안처럼 쓰지 않는다(ACP 발췌 5절).
- 범위 첨부를 "에이전트가 그 범위만 본다"로 쓰지 않는다. 파일 전체가 붙고 범위는 안내다(`prompt.rs`의 SCOPE_GUIDANCE).
- 행 선택에서 슬롯·TC를 추론하지 않는다.
- 로그인 명령 줄을 지어내지 않는다. 사용량이 없을 때 0으로 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T118-conversation-panel-2\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T118-conversation-panel-2\brief.md`
- 창의 마지막 줄: `REPORT T118 r1 <커밋> gate=PASS|FAIL`
