# AI 대화 패널 1차: 나눔과 범위 (M5 화면)

reviewer-hbstudio-1, 2026-11-18. main 5562b1b의 코드와 문서로 대조했다. 이 파일은 지시서가 아니라 나눔의 제안이다. 바로 보낼 수 있는 첫 지시서는 같은 폴더의 `ai-panel-model-brief.md`(AI-1a)다.

## 0. 요약

**대화 패널을 지금 한 작업으로 보낼 수 없다.** 뷰가 기댈 표면 셋이 없다.

1. **뷰가 대화 서비스의 타입을 부를 수 없다.**
   - `ConversationService`의 공개 메서드와 스냅샷이 `hbs_agent`의 타입을 그대로 쓴다.
     - `open(launch, Option<acp::LaunchConfirmation>)`
     - `capture(&OpenedSource, hbs_agent::PromptScope)`
     - `decide(turn, acp::PermissionToken, acp::Decision)`
     - `RecordedEvent.event: Arc<acp::Event>`, `ActiveTurn.pending_permissions: Vec<Arc<acp::Permission>>`, `TurnReport`, `CloseReport` 등
   - `hbs_project`는 이 타입을 다시 내보내지 않는다(`conversation/types.rs`의 `use hbs_agent::{acp, conversation as agent}`는 비공개 가져오기다). 검사·결과는 `pub use hbs_hilbench::…`로 다시 내보내는데, 대화는 그러지 않는다.
   - 뷰는 IO 계층(`hbs_agent`)에 의존할 수 없다(`AGENTS.md` 4절 규칙 4, gate의 뷰 의존 규칙).
   - 그래서 뷰는 확인을 넘기거나, 범위를 붙이거나, 권한에 답할 수 없다.
   - 지금의 계약 시험(`crates\hbs_project\tests\conversation.rs`)은 `hbs_project`의 일반 의존인 `hbs_agent`를 직접 쓰므로 이 빈틈을 잡지 못한다.
2. **사건의 내용을 읽을 해석이 없다.**
   - `acp::Event::Update`는 갈래 이름(`UpdateKind::Known("agent_message_chunk")` 등)과 원래 JSON-RPC 메시지만 준다.
   - 에이전트의 글, 생각, 도구 호출의 제목·종류·상태·diff, plan, usage의 수, notice의 심각도를 읽으려면 ACP JSON을 해석해야 한다.
   - ACP의 필드 이름은 `hbs_agent`의 wire 모듈에 있다. 뷰가 JSON을 파는 것은 계층을 어긴다.
   - 권한(`Permission`: tool_call_id, kind, title, locations, options)과 정지 사유(`StopReason`)는 이미 해석돼 있다.
   - 조각(`*_chunk`)을 메시지로 합치는 일도 없다. 원문 사건은 최근 128개만 남는다(ST-3, 접점 2 문서 17.4절). 긴 답의 앞 조각은 사건 기록에서 밀려난다.
3. **키트에 여러 줄 입력이 없다.**
   - `hbs_ui`의 입력은 `TextInput` 하나다. CR·LF가 든 값·조합·붙여넣기를 `Multiline`으로 거절한다(접점 3 문서 "T058 추가: 한 줄 입력창").
   - `ux.md` 8절은 "대화용 여러 줄 입력은 M5에서 처음 만든다(계획 10장)"고 적었다. 요구는 다음과 같다.
     - Enter로 보내고 Shift+Enter로 줄을 바꾼다.
     - 최소 4줄이다.
     - 한글 조합 중의 Enter는 조합 확정뿐이다(WU-6).
   - 한글 IME와 여러 줄 커서·스크롤·붙여넣기를 함께 다루는 일이라 비용이 크다.

그 밖의 표면은 있다.
- 실행 줄과 사용 가능 판정: `LaunchService::statuses/prepare`, `Agent`·`LaunchDetails`·`LoginContext`는 다시 내보냄
- 띄우기 전 확인 자료: `LaunchRequest::notice/inheritance/isolation_verification`
- 첨부·보내기·대기열·지금 보내기·취소·닫기와 그 거절: `Rejection`
- 열기 실패와 로그인 필요: `OpenFailure::login_requirement`
- 지식의 열 때 값과 바뀜: `opening_knowledge`, `knowledge_changed`

## 1. 나눔과 차례

| 작업 | 담당 | 경로 | 시작 |
|---|---|---|---|
| **AI-1a 대화 화면이 쓸 모델 표면** | dev-a(코어·연동) | `hbs_agent`, `hbs_project`의 conversation, 두 접점 문서 | 지금. 지시서 초안 `ai-panel-model-brief.md` |
| **AI-1b 키트의 여러 줄 입력** | UI 트랙 | `hbs_ui` | T108 뒤 dev-b(또는 매니저가 정함). 지시서는 따로 쓴다 |
| **AI-1c 대화 패널 1차(뷰)** | 매니저가 정함 | 새 뷰 패키지(이름 예: `hbs_view_conversation`), 워크스페이스 매니페스트 한 줄, lock | AI-1a와 AI-1b가 병합된 뒤. 그 표면으로 대조해 쓴다 |
| 조립(실행 파일 등록, 창 닫기 순서) | UI 트랙 | `hbstudio` | AI-1c 뒤의 조립 작업 |

- AI-1a와 AI-1b는 함께 갈 수 있다(경로가 다르다).
- **AI-1c를 지금 쓰지 않는 까닭**: 기대는 표면(`reviewer.md` 2절)을 코드로 확인할 수 없다. 1a의 타입과 1b의 입력이 생긴 뒤에 쓴다.
- **겹침**
  - AI-1a는 T107(`hbs_project`의 연결 모델, 리뷰 중)과 같은 파일이 `docs\interfaces\hbs_project.md` 하나뿐이다(17절과 21절, 다른 절). 코드 파일은 겹치지 않는다(`src\conversation\**`와 T107의 새 모듈).
  - T108(`hbstudio`)과는 겹치지 않는다.

## 2. 대화 패널 1차(AI-1c)의 범위 제안

근거: `ux.md` 8절·8.1절, `zed-reference.md` 4.1~4.2절, ADR 0009·0012, AI-1~5

**넣는 것**
- **새 대화**
  - 에이전트 고르기: `LaunchService::statuses()`의 Claude/Codex/Copilot. 사용 불가와 그 이유, Copilot의 미정(HC-244)
  - `prepare` 뒤 **띄우기 전 확인**: 에이전트 이름, MCP 상속 문장, 격리 옵션과 "연동 미검증"(ADR 0012). 확인한 이번 요청만 `open`에 넘긴다.
  - 열기 실패의 원인. 인증 필요면 "사용 불가(벤더 CLI에서 로그인 필요)"(`login_requirement`)
  - 지식 거절의 이유
  - 열 때의 지식과 "지금 불러온 지식과 다름"
- **붙인 범위**: 보이는 CSV의 문서 전체, 또는 공유 선택의 TC·슬롯을 칩으로 붙인다. 칩에는 첨부 이름·기준 revision·범위가 보인다. 형식 문서는 거절 이유다(F5).
- **입력**
  - AI-1b의 여러 줄 입력. Enter 보내기, Shift+Enter 줄바꿈, 조합 중 Enter는 확정만
  - 대기 글 하나(편집·삭제), "지금 보내기", 정지(취소 한 번)
  - "취소 요청됨"과 "취소됨"을 구분한다.
- **대화 기록**: 턴마다 사용자 글, 에이전트 글, 생각(접힘), 도구 호출 카드, plan, notice, 정지 사유와 한국어 설명, 사용량이나 "제공 안 됨". 모르는 갈래와 형태 오류는 원문으로 보인다. 밀려난 수도 보인다.
  - 도구 카드: kind·status·title. diff는 "에이전트 보고"라고 적고 변경 제안과 구분한다.
- **권한 카드**
  - 대화 안의 그 도구 자리에 둔다.
  - 선택지는 `name`과 `kind`를 그대로 보인다.
  - 한 번 허용 `Shift+Alt+A`, 한 번 거절 `Shift+Alt+X`
  - "항상" 선택지는 이유와 함께 비활성이다.
  - 대화 머리에 "확인 대기"
- **대화 닫기**와 그 결과(CloseReport, 남은 경로)

**2차 이후로**
- 변경 제안의 검토·슬롯 단위 수락·반영(변경 검토 패널, AI-4, `apply`)
- "모른다"고 밝힌 값의 표시(T062)
- 변경 요약 막대
- 모델·모드 선택(`configOptions`)
- OS 알림
- 대화 기록 보관(M5는 없음)
- 실행 파일 등록과 창 닫기 순서(조립)

AI-1c가 커 보이면 "열기·기록·권한"과 "입력·첨부·대기열" 둘로 나눌 수 있다. 1a·1b가 들어온 뒤 크기를 다시 본다.

## 3. 매니저가 정할 것

1. **이 나눔 자체.** 1a(dev-a) → 1b(UI 트랙) → 1c다. 1b를 dev-a에게 맡길지(키트는 UI 트랙)도 함께 정한다.
2. **1a의 대화 기록 한도**
   - 원문 사건 128개와 따로, 합친 글의 상한이 필요하다. 예: 턴마다 합친 글의 바이트 상한과 "앞부분 잘림" 표시.
   - 숫자는 ST-3의 Studio 정책이다. 1a 개발자가 제안하고 보고서·접점 문서에 적게 했다.
3. 1c의 뷰 패키지 이름과 등록 자리(`ux.md`의 "(보조) AI 대화" 자리)는 1c 지시서에서 정한다.
