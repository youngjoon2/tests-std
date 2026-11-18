# T113 AI 대화 패널 1차 1부(AI-1c-1): 새 대화·입력·보내기·기록·권한 카드 (`hbs_view_conversation`)
- task: T113-conversation-panel | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T113-conversation-panel | base: main@5e28e15a2ade80e43dfced27e94d4e0edb4bd406 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체
- 매니저(19:5x): 기준 main 5e28e15에는 T109와 T110(r1 623ee6f 그대로, 19:58 병합)이 모두 있다. 초안이 대조한 표면과 같다. 수정 가능 경로의 launch.rs 주석은 결정 3에 맞춰 "Display나 설명 함수"로 고쳤다(`launch::Unavailable`은 `hbs_agent`의 제네릭 별칭이라 `hbs_project`에서 Display를 붙일 수 없다).

**나눔.** 조율 폴더 `notes\drafts\ai-panel-brief.md` 2절의 AI-1c가 커서 둘로 나눈다. 이 문서는 첫째(1c-1)다.
- **1c-1(이 작업)**: 새 대화(고르기·띄우기 전 확인·열기·실패·로그인 필요·지식 거절), 보이는 CSV 문서 전체 첨부 칩 하나, 여러 줄 입력, 보내기·대기 글·지금 보내기·정지, 턴별 기록, 권한 카드, 사용량, 대화 닫기
- **1c-2(뒤)**: 공유 선택의 TC·슬롯 범위 첨부와 여러 첨부, 도구 카드의 content·diff(에이전트 보고)·locations·source 펼치기, 원문 사건 보기, 열 때 지식의 상세
- **2차**: 제안 검토·반영, "모른다" 표시(T062), 모델·모드 선택, 알림
- **조립**: 실행 파일 등록과 창 닫기 순서

기준 main에는 T109(AI-1a, main 2b7f74d)와 T110(키트의 여러 줄 입력)이 모두 있어야 한다. **T110이 없으면 시작하지 말고 보고한다.**

이 초안은 main 2b7f74d와 T110 브랜치 r1(623ee6f)로 대조했다(`reviewer.md` 2절). T110은 리뷰 중이라 표면이 바뀔 수 있다. 병합 뒤 매니저가 다시 대조한다.
- **표면**: 기대는 표면을 코드로 확인했다(문제 2).
  - 대화 서비스의 타입은 `hbs_project::conversation`으로 이름 부를 수 있다(17.8절).
  - 사람용 문구가 없는 모델 타입 다섯은 이 작업이 더한다(결정 3).
- **의존**: 새 패키지의 일반 의존은 gpui·`hbs_ui`·`hbs_project`, dev 의존은 gpui `test-support`·`gpui_platform`(견본)·`futures`다. 공유 fixture가 `futures`를 쓴다(승인된 의존성 변경).
- **경로 밖 시험**: 새 패키지와 모델의 Display 더하기뿐이라 경로 밖의 시험이 단정하는 동작을 바꾸지 않는다.
- **겹침**
  - T111(`hbs_project`의 run_control·run, 접점 2 문서 22절), T112(`hbs_view_slot`)와 겹치지 않는다.
  - C2(새 연결 뷰, `hbstudio`, `hbs_view_problems`, `hbs_project`의 connection·inspection)와 코드 파일이 겹치지 않는다.
  - C2도 워크스페이스 `Cargo.toml`의 members와 `Cargo.lock`에 새 패키지를 더한다. 서로 다른 패키지 항목이라 함께 진행한다(사용자 결정 13:2x). 나중에 병합되는 쪽이 그 줄의 차례만 맞춘다.
  - 접점 2 문서는 17절에 한 줄만 단다(C2는 19·21절, T111은 22절).

## 문제

1. **대화 모델은 있지만 화면이 없다**
   - 대화 서비스(T093)·실행 줄(T097)·화면용 표면(T109)이 있다(접점 2 문서 17절, 17.7·17.8절).
   - 키트에 여러 줄 입력(T110)이 생긴다. 사용자가 에이전트와 대화할 화면은 아직 없다.
   - 요구: AI-1·AI-2·AI-5, `ux.md` 8절·8.1절, 참고서 4.1·4.2절, ADR 0009·0012
2. **지금 표면**(main 2b7f74d, T110 623ee6f와 대조했다)
   - **대화 서비스**(`hbs_project::conversation`)
     - 생성: `Workspace::conversation(&supply, &locations, cx)`. 시험은 `conversation_with_backend(…, Arc<dyn ConversationBackend>, cx)`
     - 읽기: `snapshot()`, `launch_notice()`, `opening_knowledge()`, `knowledge_changed()`, `queued()`, `draft(id)`, `last_rejection()`, `is_turn_running()`
     - 동작: `open(launch, Option<acp::LaunchConfirmation>, cx)`, `capture(&OpenedSource, PromptScope, cx)`, `send(Draft)`, `edit_queued`, `delete_queued`, `send_now`, `cancel`, `decide(turn, acp::PermissionToken, acp::Decision, cx)`, `close`
     - 스냅샷: `stage`(Closed/Unavailable/Opening/Open/Unusable/Closing/Ended/OpenFailed), `opened`, `active`(`ActiveTurn`: cancellation, pending_permissions, decisions), `turns`, `close`, `display: ConversationDisplay`
     - `ConversationDisplay`(17.8절)
       - `turns`: TurnId별 `Arc<Transcript>`. 그 밖에 `outside_turn`, `usage`(최근 usage_update 해석. None은 제공 안 됨)
       - `TranscriptContent`
         - User: 보낸 글의 TextPages와 첨부 정보
         - Text: Speaker, message_id, 최대 4096바이트 페이지
         - Content
         - Tool: title·kind·status·content·locations는 `Reported{value, source}`. permissions에 원래 Permission·Resolution·DecisionReceipt
         - Plan, Notice, Raw
         - Result: TurnReport 또는 TurnFailure, 취소 상태, `cancellation_confirmed`
         - Truncated
       - 한도: 턴별 항목 256개·2 MiB
     - 다시 내보냄: `acp`·`agent`·`launch_line`·`rpc` 모듈과 PromptScope·AttachmentId 등(17.8절). 뷰가 `hbs_agent`에 의존하지 않고 이름 부를 수 있다.
     - Display가 있는 것: `Rejection`, `agent::OpenError`, `ContextTurnError`, `TurnStartError`
     - Display가 없는 것: `OpenFailure`, `launch::Unavailable`, `LocationError`, `TurnFailure`, `CloseReport`. `launch::Unavailable`은 `hbs_agent`의 제네릭 `launch_line::Unavailable<InputProblem>`의 별칭이다(`launch.rs`). 그래서 `hbs_project`에서 Display를 붙일 수 없다(Rust의 고아 규칙).
   - **실행 줄**(`conversation::launch`)
     - `LaunchService::new(settings, &locations, cx)`, `statuses()`(Claude/Codex/Copilot 차례의 `AgentStatus { agent, settings_revision, availability: Checking/Ready(LaunchDetails)/Unavailable }`)
     - `prepare(agent, knowledge_executable, cx) -> Task<Result<PreparedLaunch, Unavailable>>`
       - `PreparedLaunch { request, details, settings_revision }`
       - `LaunchRequest::notice()`(이름·격리 옵션, `inheritance()`, `isolation_verification()`)
     - `OpenFailure::login_requirement(&details) -> Option<&LoginContext>`. 인증 필요인 열기 오류만이다.
     - 지식 통로 실행 파일 경로(`knowledge_executable`)는 조립부가 준다(17.1절 2).
   - **대본**(프로세스 없음)
     - `conversation::script::{ScriptBackend, OpeningScript, ScriptControl, ScriptStep::{Event, Finish, Disconnect}}`: 공개, 시험 전용이 아님. 사건은 실제 ACP 해석기를 지난다.
     - 공유 fixture `crates\hbs_project\fixtures\conversation_display.rs`(Scene, UPDATES)와 `conversation.rs`(Harness)
       - 두 파일에 `hbs_agent`·`hbs_rpc` 글자가 없다.
       - `futures`(StreamExt, FutureExt, channel)를 쓴다.
       - `#![cfg(test)]`라 견본에서는 쓸 수 없다. 견본은 공개 `script` 모듈을 직접 쓴다.
   - **여러 줄 입력**(T110 r1, `hbs_ui`)
     - `TextArea::new(appearance, role, tab_index, window, cx)`, `value()`, `composition()`, `set_value`, `set_placeholder`, `set_disabled`, `frame() -> &TextAreaFrame`, `Focusable`
     - `TextAreaEvent::{Changed, Submitted, Cancelled, Rejected(InputError), RenderFailed}`
     - 상수: `TEXT_AREA_MAX_BYTES` 64 KiB, 최소 4줄·최대 12줄
     - 앱 바인딩 뒤에 `install_text_input_keymap`(키트 키 등록 의무)
   - **보이는 문서**: `Workspace::visible() -> Option<&Entity<OpenDocument>>`. 첨부는 `OpenedSource::Csv(entity)`로 `capture`한다.
   - **키**: 앱에 `shift-alt-a`·`shift-alt-x` 바인딩이 없다(main, T110 브랜치).

정해진 것(다시 정하지 않는다)
- 띄우기 전 확인을 받은 이번 요청만 `open`에 넘긴다. 확인을 보관하거나 재사용하지 않는다(ADR 0012, 17.1절 4).
- 실제 에이전트를 띄우는 실행은 이 작업에 없다. 시험과 견본은 대본만 쓴다(`AGENTS.md` 3절, ADR 0012).
- 도구 diff는 "에이전트 보고"이고 변경 제안이 아니다(17.4·17.8절).
- 취소 요청됨과 취소됨은 다르다. `cancellation_confirmed()`가 참일 때만 "취소됨"이다(17.4절).
- 항상 허용·항상 거절은 비활성이고 이유를 보인다. 결정은 allow_once·reject_once만 보낸다(`ux.md` 8.1절, 17.4절 `OptionNotSelectable`).
- Studio는 토큰·API 키를 묻지 않고 로그인하지 않는다(ADR 0006, 결정 기록 49).
- M5에서는 대화 목록·보관·이어 하기가 없다(`ux.md` 8.1절).

## 목표

1. 사용자가 에이전트를 고르고, 띄우기 전 확인을 거쳐 대화를 열고, 보이는 CSV를 붙여 여러 줄 글을 보내고, 답과 도구 진행을 읽고, 권한에 답하고, 멈추고, 닫을 수 있다.
2. 열 수 없을 때와 로그인이 필요할 때 이유를 보인다.
3. 화면은 대화 서비스의 게시값만 그리고, 상태를 추정하거나 값을 지어내지 않는다.

## 매니저 결정

1. **나눔**
   - 이 작업
     - 새 뷰 패키지 `hbs_view_conversation`(이름을 바꾸면 경로 줄도 함께 바꿔 보고)
     - 모델의 Display 더하기(결정 3)
     - 그 시험과 견본, 패키지 README, 접점 2 문서 17절의 한 줄
   - 실행 파일 등록, 1c-2, 2차는 다른 작업이다. 키트·셸·다른 뷰·`hbs_agent`는 바꾸지 않는다.
2. **생성 함수**
   - 조립이 한 줄로 쓸 공개 생성 함수를 둔다. 받는 것은 그 창의 다음이다.
     - Workspace
     - 대화 서비스(`Entity<ConversationService>`)와 실행 줄 서비스(`Entity<LaunchService>`)
     - 지식 통로 실행 파일 경로(조립부가 준다)
     - 모양 객체
   - 뷰가 대화 서비스나 실행 줄 서비스를 만들지 않는다. 생성자·render에서 키를 등록하지 않는다.
   - 공개 키 등록 함수를 둔다(결정 7). 조립이 `install_text_input_keymap`보다 먼저 부른다.
3. **문구의 출처**(C2 결정 3과 같은 원칙, 17.8절)
   - 대화의 갈래 가르기는 다음만 한다.
     - `hbs_project::conversation`이 정의하거나 다시 내보낸 enum: `Stage`, `Rejection`, `Availability`, `TranscriptContent`, `acp::StopReason`, 권한 `acp::OptionKind`, 도구 kind·status 등
     - ACP의 규격 값(정지 사유 다섯, 선택지 kind 넷, 도구 kind·status)은 원문 값과 한국어 설명을 함께 보인다. 설명 표는 이 뷰의 상수이고 근거(ACP 발췌의 절)를 주석에 둔다(ST-3).
   - 오류·보고처럼 안에 IO 계층의 세부를 담은 값은 모델의 사람용 문구로 보인다. 화면이 `{:?}`로 보이거나 그 안의 `rpc`·IO 오류를 가르지 않는다.
   - **모델에 더하기**(이 작업)
     - `OpenFailure`, `LocationError`, `TurnFailure`, `InputProblem`: Display
     - `launch::Unavailable`: `hbs_project`의 설명 함수(외부 제네릭 타입이라 Display를 붙일 수 없다)
     - `CloseReport`: 사람용 요약
     - 원래 오류의 문구(이미 Display가 있는 `OpenError` 등)는 고쳐 쓰지 않고 담는다.
     - 경로: `crates\hbs_project\src\conversation\types.rs`, `launch.rs`(Display·요약 더하기만)
4. **새 대화**
   - **고르기**: `statuses()`의 세 에이전트를 차례대로 보인다. Ready만 고를 수 있다. Checking과 Unavailable은 그 이유를 보인다. Copilot의 미정(HC-244)도 이유로 보인다.
   - **확인**
     - 고르면 `prepare(agent, knowledge_executable)`를 기다린다. 그 동안 "준비 중"이다.
     - 성공하면 띄우기 전 확인 카드를 보인다(`ux.md` 8.1절 "띄우기 전 확인")
       - 에이전트 이름
       - MCP 상속 문장(`notice().inheritance()`)
       - 격리 옵션 목록(없으면 "넘기는 옵션 없음")
       - "연동 미검증"(`isolation_verification()`)
     - "띄우기"를 누를 때만 `open(request, Some(UserConfirmedMcpInheritance))`를 한 번 부른다. "취소"는 아무것도 띄우지 않는다.
     - 확인 카드를 닫았다 다시 열면 새로 `prepare`한다. 앞 요청을 다시 쓰지 않는다.
   - **열기 결과**: `stage`대로 보인다
     - 열기 중
     - 열림: 에이전트 이름과 세션
     - 열기 실패: 원래 문구
     - 지식 거절(`Rejection::Knowledge`): 지식 상태와 원래 실패
   - **로그인 필요**: `login_requirement(&details)`가 Some이면 "사용 불가(벤더 CLI에서 로그인 필요)"다.
     - Codex면 전용 폴더 자리(`LoginContext`)와 "그 폴더의 `CODEX_HOME`·`CODEX_PATH`로 터미널에서 어댑터의 login 하위 명령을 실행"이라는 안내를 보인다(결정 기록 49).
     - 명령 줄을 지어내 보이지 않는다. Studio가 로그인을 대신하지 않는다.
   - **열 때의 지식**: `opening_knowledge()`의 출처·대역 시나리오·연동 미검증을 대화 머리에 보인다. `knowledge_changed()`면 "열 때의 지식(지금 불러온 지식과 다름)"이다.
   - 대화 중 에이전트는 고정이다. 다른 에이전트는 닫고 새 대화다.
5. **첨부·입력·보내기**
   - **첨부**: 보이는 CSV 하나를 "문서 전체"(`PromptScope::WholeDocument`)로 붙이는 동작을 둔다.
     - 칩에 첨부 이름·기준 revision·범위를 보인다.
     - 칩을 떼어 보내지 않을 수 있다.
     - 형식 문서·닫힌 문서·중복은 서비스의 거절 이유(`Rejection`)를 보인다.
   - **입력**
     - T110의 `TextArea`다. 자리표시 글자를 둔다.
     - `Submitted`(조합 아님 Enter)에 `send(Draft { message, attachments })`를 부른다. 보낸 뒤 입력을 비운다. 거절되면 비우지 않고 이유를 보인다.
     - Shift+Enter 줄바꿈과 조합 중 Enter는 T110 그대로다.
   - **진행 중**
     - 진행 중에 보내면 서비스가 대기 글 하나로 받는다. 대기 글은 입력란 위에 보이고 편집(`edit_queued`)·삭제(`delete_queued`)할 수 있다. 둘째는 `QueueFull` 이유다.
     - "지금 보내기"(`send_now`)는 지금 턴을 한 번 취소한 뒤 대기 글을 보낸다는 설명과 함께 둔다.
   - **정지**: `cancel` 한 번이다. "취소 요청됨"은 `CancelState::requested()`, "취소됨"은 완료 턴의 `cancellation_confirmed()`다. 그 밖의 끝은 원래 정지 사유다.
6. **기록**(`display`)
   - 턴마다 차례대로 그린다
     - User(보낸 글과 첨부 이름)
     - Text(에이전트·사용자 보고 글. 페이지 차례대로)
     - Tool(kind·status 표시와 title. title은 "에이전트가 쓴 글"이다)
     - Plan(항목 글과 상태 원문), Notice(심각도와 글)
     - Raw(모르는 갈래·형태 오류의 종류와 짧은 원문 표시. 원문 전체 보기는 1c-2)
     - Result(정지 사유의 원문과 한국어 설명, 실패의 사람 문구, 취소 상태)
     - Truncated(앞부분 잘림과 밀린 양)
   - **긴 기록**
     - 가상 목록이고 보이는 범위만 만든다.
     - 새 항목이 오면 끝을 따라가되, 사용자가 위로 올렸으면 따라가지 않는다(`ux.md` [출발점]. 규칙은 네가 정해 적는다).
     - 페이지를 합쳐 하나의 String을 만들지 않는다(17.8절 비용).
   - **사용량**: 입력란 근처에 `display.usage`의 used/size(와 cost)를 보이거나 "제공 안 됨"을 보인다. 형태 오류는 그 사실이다. 0으로 채우지 않는다.
7. **권한 카드**
   - 지금 결정할 수 있는 것은 `active.pending_permissions`다. 과거 기록의 AwaitingDecision은 당시 사건이다(17.8절).
   - 카드는 기록의 그 도구 카드 자리에 둔다.
     - 선택지의 `name`을 그대로, `kind`를 함께 보인다.
     - "한 번 허용"·"한 번 거절"은 `decide(turn, token, Select(option id))` 또는 `Reject`다.
     - 항상 허용·항상 거절은 비활성이고 이유를 보인다("에이전트 쪽에 기억되어 Studio가 보거나 되돌릴 수 없음").
     - 모르는 kind는 비활성이고 그 원문이다.
   - 기다리는 동안 대화 머리에 "확인 대기"가 보인다.
   - **키**: 한 번 허용 `Shift+Alt+A`, 한 번 거절 `Shift+Alt+X`(`ux.md` 8.1절, 참고서 4.2절). 패널 문맥에 묶고, 기다리는 권한이 여럿이면 어느 것에 답하는지 정해 적는다.
   - 결정의 결과(`decisions`, DecisionReceipt)와 거절(`OptionNotSelectable` 등)을 보인다.
8. **닫기**: "대화 닫기"는 `close`다. Closing·Ended와 `CloseReport`의 사람 요약(회수·작업공간·스냅샷 결과와 남은 경로)을 보인다. 닫은 뒤 새 대화를 열 수 있다.
9. **키와 포커스**
   - 키보드만으로 모든 흐름이 된다: Tab 순환, Enter·Space 단추, 입력란의 Enter 보내기
   - 패널 문맥의 바인딩은 문맥이 있고 예약 키·셸 키·기존 뷰의 키와 겹치지 않는다. 생성자·render에서 등록하지 않는다.
10. **견본**: `examples\` 아래 견본 하나를 둔다(T100·T104의 꼴).
    - 공개 `conversation::script`의 대본과 가짜 지식 backend로 장면을 메뉴로 고른다: 열기 성공, 로그인 필요, 지식 없음, 긴 답, 도구·권한, 정지 사유 다섯, 취소 요청됨/취소됨, 끊김, 닫기
    - 창 제목과 패널 머리에 "가짜 자료"를 보인다.
    - 실제 에이전트·실제 Local AppData·사용자 설정을 쓰지 않는다. 자리는 견본 실행 파일 옆의 새 폴더다(T100·T104 견본과 같은 꼴).
11. **담당과 리뷰.** 담당은 dev-a다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다(확인·권한·취소의 정직성 규칙). 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(실제 에이전트 금지, 창·입력·화면 읽기 금지), 4절 규칙 4, 8절, 9절
- ADR 0006, 0009, 0012, 결정 기록 49(조율 폴더 `notes\manager-decisions-M5-M7.md`)
- `docs\spec\ux.md` 3절(고정 어휘), 8절·8.1절, `docs\spec\zed-reference.md` 4.1·4.2절, `docs\spec\requirements.md` AI-1~5
- `docs\architecture\quality-rules.md` ST-3, PF-1·PF-2, FB-2·FB-5, TS-1·TS-12
- `docs\interfaces\hbs_project.md` 17절 전부(특히 17.1·17.3·17.4·17.7·17.8)
- `docs\interfaces\hbs_ui.md`의 여러 줄 입력 절(T110)과 키 등록 의무(T058)
- 조율 폴더 `notes\acp-spec-excerpts.md` 4·5절, `notes\drafts\ai-panel-brief.md`, `tasks\T109-conversation-display\`·`tasks\T110-multiline-input\`의 마지막 보고서
- `crates\hbs_project\src\conversation\`(mod.rs, types.rs, launch.rs, transcript.rs, script.rs), `fixtures\conversation.rs`, `fixtures\conversation_display.rs`, `tests\conversation_display.rs`
- `crates\hbs_view_problems\`(새 뷰 패키지·견본의 꼴), `crates\hbs_view_command\examples\`

## 제약

### 수정 가능 경로
- crates/hbs_view_conversation/**
- crates/hbs_project/src/conversation/types.rs (Display·사람용 요약 더하기만. 결정 3)
- crates/hbs_project/src/conversation/launch.rs (사람용 문구 더하기만: Display나 설명 함수. 결정 3)
- crates/hbs_project/tests/conversation_display.rs (더한 문구의 시험만)
- Cargo.toml
- Cargo.lock
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- crates/hbs_view_conversation/Cargo.toml (새 패키지의 매니페스트)
- Cargo.toml (워크스페이스 members에 새 패키지 한 줄)
- Cargo.lock (새 패키지 항목만. 새 외부 패키지는 없다)
- docs/interfaces/hbs_project.md (17절에 더한 사람용 문구 한 줄만. 다른 절, 특히 C2의 19·21절과 T111의 22절은 건드리지 않는다)

### 접점
- 쓰는 접점
  - 접점 2: 대화 서비스 17절, 실행 줄 17.7절, 화면용 표면 17.8절, Workspace
  - 위젯 키트(접점 3): TextArea, 단추, 가상 목록, 키 등록 의무
- 제안할 접점: 대화 패널의 생성 함수와 키 등록 함수(패키지 README와 보고서), 모델의 사람용 문구(17절 한 줄). 조립 작업이 쓴다

### 승인된 의존성 변경
- **새 패키지 `hbs_view_conversation`**
  - 일반 의존: gpui, `hbs_ui`, `hbs_project`(경로 의존)
  - dev 의존: gpui `test-support`, `gpui_platform`(견본의 실제 창), `futures`(=0.3.34, 기본 기능 없이 `std`·`async-await`·`executor`)
  - `[[example]]` 하나(`test = true`)
  - 대조한 꼴은 main의 `hbs_view_problems` 매니페스트다(같은 dev 의존과 견본 줄).
  - gate가 뷰에서 순수 계층·`hbs_project`·`hbs_ui`·`hbs_shell`로의 의존을 허용한다. `hbs_agent`·`hbs_rpc`에는 의존하지 않는다.
- 공유 fixture 둘은 `futures`(StreamExt·FutureExt·channel)를 쓴다. `dependencies.md` futures 행이 UI 패키지의 시험·견본 dev 의존을 허용한다(결정 기록 54).
- 새 외부 패키지는 없다. `hbstudio`의 매니페스트는 바꾸지 않는다(조립 작업).

### 범위 밖
- 실행 파일 등록, 창 닫기 순서(조립)
- 1c-2: 범위 첨부·여러 첨부, 도구 카드의 상세, 원문 사건 보기, 열 때 지식의 상세
- 2차: 제안 검토·반영(`apply`, 변경 요약 막대), "모른다" 표시, 모델·모드 선택, OS 알림, 대화 기록 보관
- 실제 에이전트(Claude·Codex·Copilot)를 띄우는 실행, 로그인 동작
- 키트·셸·다른 뷰·`hbs_agent`·대화 모델의 동작 변경(Display 더하기만)

### 그 밖의 제약
- **기존 시험**: `hbs_project`의 대화 시험(`src\conversation\tests.rs`, `tests\conversation.rs`, `tests\conversation_display.rs`, `tests\agent_launch.rs`)과 키트의 TextArea 시험이 뜻을 바꾸지 않고 통과한다.
- **프로세스**: 시험과 견본은 대본(`ScriptBackend`)과 메모리 지식 backend만 쓴다. 에이전트·지식 통로 실행 파일·hilbench를 띄우지 않는다. `tests\agent_launch.rs`의 개발 전용 peer도 이 패키지에서 쓰지 않는다.
- **창과 입력**: gate의 시험은 gpui 시험 플랫폼이다. 시험 플랫폼 안의 가짜 키·클릭·IME 사건은 허용한다. 실제 창, 데스크톱 입력, 화면·창 상태 읽기는 쓰지 않는다. 견본을 띄우지 않는다.
- **사용자 정보**: 시험은 실제 Local AppData를 쓰지 않는다. `target\` 아래 가짜 자리를 쓰고 지운다(TS-12). 기록·fixture에 실제 경로를 넣지 않는다.
- **비용**: render에 IO·정렬·글 합치기가 없다(PF-1). 기록은 가상 목록이다(PF-2). 문구 준비는 render 밖이다.
- **빌드**: gate는 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 부품의 모양과 배치, 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**
   - 변경은 수정 가능 경로뿐이고, 매니페스트·lock은 승인된 변경뿐이다.
   - 새 패키지 소스에 `hbs_agent`·`hbs_rpc` 글자가 없다. IO 오류를 담은 값을 `{:?}`로 보이는 곳이 없다(리뷰어가 grep으로 확인).
2. **새 대화**(결정 4)
   - 세 에이전트의 Checking/Ready/Unavailable(Copilot의 미정 포함)이 이유와 함께 보이고, Ready만 고를 수 있다.
   - 확인 카드에 이름·상속 문장·격리 옵션(또는 없음)·연동 미검증이 있다.
   - "띄우기"에서만 `open`이 확인과 함께 한 번 간다. "취소"는 open 0회다.
   - 다시 열면 새 `prepare`다.
3. **열기 결과**
   - 열기 중·열림·열기 실패·지식 거절이 각각 보인다.
   - 인증 필요 대본에서 "사용 불가(벤더 CLI에서 로그인 필요)"와 Codex 전용 폴더 안내가 보이고, 지어낸 명령 줄이 없다.
   - `knowledge_changed`면 "열 때의 지식(지금 불러온 지식과 다름)"이다.
4. **첨부·입력**(결정 5)
   - 보이는 CSV의 문서 전체 칩이 이름·revision·범위를 보인다. 형식 문서·중복의 거절 이유가 보인다.
   - 조합 아닌 Enter가 `send` 한 번이고 입력이 비워진다. 거절이면 비워지지 않고 이유가 보인다.
   - 조합 중 Enter는 보내지 않는다(시험 플랫폼의 IME 사건).
   - 진행 중 보내기는 대기 글 하나이고, 편집·삭제가 되며, 둘째는 `QueueFull` 이유다.
   - 지금 보내기는 cancel 한 번 뒤 대기 글을 보낸다.
5. **정지**: 정지는 cancel 한 번이다. "취소 요청됨"과 "취소됨"이 대본의 두 장면에서 구분된다. 응답 없이 끊긴 턴을 "취소됨"으로 보이지 않는다.
6. **기록**(결정 6)
   - `conversation_display.rs`의 각 장면에서 항목 종류마다 기대 문구가 나온다: User, Text 여러 페이지, Tool의 kind·status·title, Plan, Notice, Raw, Result(정지 사유 다섯과 모르는 값의 원문·설명), Truncated
   - 1만 줄 길이의 답에서 만드는 행이 보이는 범위에 비례한다.
   - 사용량의 숫자·제공 안 됨·형태 오류가 구분된다.
7. **권한**(결정 7)
   - 기다리는 권한 카드가 도구 자리에 선택지 name·kind와 함께 보인다.
   - `Shift+Alt+A`·단추가 allow_once를, `Shift+Alt+X`가 reject_once를 한 번 보낸다.
   - 항상 선택지와 모르는 kind는 비활성이고 이유가 있다.
   - "확인 대기"가 기다리는 동안만 보인다.
   - 결정 결과와 거절이 보인다.
8. **닫기**(결정 8): 닫기가 `close` 한 번이고 CloseReport의 사람 요약이 보인다. 닫은 뒤 새 대화를 열 수 있다.
9. **문구 더하기**(결정 3): 더한 Display·설명 함수·요약이 각 갈래에서 나온다(`tests\conversation_display.rs`). 원래 오류 문구가 그 안에 그대로 있다.
10. **키·견본**
    - 새 바인딩은 문맥이 있고 `install_text_input_keymap`보다 먼저 등록될 수 있다.
    - 키보드만으로 2~8의 흐름이 된다.
    - 견본이 컴파일·시험된다(`test = true`).
11. **사용자 확인 필요 점검표**(15분, 견본)
    - 장면마다 다음을 본다: 고르기·확인 카드, 로그인 필요 안내, 긴 답 스크롤과 끝 따라가기, 도구·권한 카드와 `Shift+Alt+A/X`, 정지(취소 요청됨/취소됨), 대기 글 편집·삭제·지금 보내기, 사용량 제공 안 됨, 닫기 결과
    - 한글 입력: 조합 중 Enter는 확정만, Shift+Enter 줄바꿈, 붙여넣기
    - 높은 DPI와 좁은 패널
12. **보고**: 보고서에 다음을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.
    - 화면 배치와 키 표, 문구 표(정지 사유·선택지 kind·도구 kind·status의 설명과 근거)
    - 끝 따라가기 규칙, 여러 권한 중 키가 답하는 대상
    - 조립 순서(생성 함수에 무엇을 넘기는지, 키 등록, 창 닫기에 대한 제안)
    - 1c-2로 넘긴 것, 시험의 수와 시간, gate의 시간

## 추측 금지

- 대본의 동작을 실제 에이전트의 동작처럼 쓰지 않는다. 실제 에이전트 연동, 격리 옵션의 효과, MCP 상속 차단은 미검증이다(17.6절, ADR 0012).
- 정지 사유 `end_turn`을 TC 생성 성공이나 편집 완료로 쓰지 않는다. 취소 요청 쓰기를 취소 완료로 쓰지 않는다.
- title·선택지 name을 Studio가 확인한 사실처럼 쓰지 않는다(ACP 발췌 5.1 보안).
- 로그인 명령 줄을 지어내지 않는다.
- 사용량이 없을 때 0으로 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T113-conversation-panel\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T113-conversation-panel\brief.md`
- 창의 마지막 줄: `REPORT T113 r1 <커밋> gate=PASS|FAIL`
