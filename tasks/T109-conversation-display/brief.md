# T109 AI 대화 화면이 쓸 모델 표면(AI-1a): 타입 다시 내보내기, 사건 내용의 해석, 턴별 대화 기록, 뷰가 쓸 대본 (`hbs_agent`, `hbs_project`)
- task: T109-conversation-display | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T109-conversation-display | base: main@5562b1b8c19177fc0a29dc1a58292e905a034089 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준은 main 5562b1b다. 나눔과 그 까닭은 같은 폴더의 `ai-panel-brief.md`에 있다. 이 작업은 대화 패널 1차(AI-1c, 뷰)가 기댈 모델 표면이다. 화면은 이 작업에 없다.

이 초안은 main 5562b1b의 코드로 대조했다(`reviewer.md` 2절).
- **표면**: 기대는 표면과 빈 곳을 코드로 확인했다(문제 1~3).
- **의존**: 매니페스트와 lock은 그대로다.
  - `hbs_agent`의 일반 의존(`hbs_doc`, `hbs_rpc`, `hbs_knowledge_mcp`, `serde_json`, `futures`)과 dev 의존(`futures` `executor`)으로 충분하다.
  - `hbs_project`의 dev 의존(gpui `test-support`, `futures` `executor`)으로 충분하다.
  - 견본은 두지 않는다.
- **경로 밖 시험**: 기존 표면은 더하기만 한다. 뷰와 실행 파일은 대화 서비스를 아직 쓰지 않는다. 경로 안의 기존 시험(`hbs_agent`의 시험, `hbs_project`의 `tests\conversation.rs`·`tests\agent_launch.rs`와 그 fixture)은 그 밖의 제약에 적었다.
- **겹침**
  - T107(`hbs_project`의 연결 모델, 리뷰 중)과 같은 파일은 `docs\interfaces\hbs_project.md` 하나다. 이 작업은 17절, T107은 21절이다.
  - 코드는 이 작업이 `src\conversation\**`와 `hbs_agent`, T107이 새 모듈이다. `src\lib.rs`는 이 작업이 고치지 않는다.
  - T108(`hbstudio`)과는 겹치지 않는다.

## 문제

1. **뷰가 대화 서비스의 타입을 부를 수 없다**
   - 뷰는 IO 계층(`hbs_agent`)에 의존하지 않는다(`AGENTS.md` 4절 규칙 4, gate의 뷰 의존 규칙). 그런데 대화 서비스의 공개 표면이 `hbs_agent`의 타입을 그대로 쓰고, `hbs_project`는 그 타입을 다시 내보내지 않는다.
   - `conversation/types.rs`의 `use hbs_agent::{acp, conversation as agent}`는 비공개 가져오기라 `pub use types::*`에 들지 않는다.
   - 그래서 뷰는 다음을 만들거나 이름 부를 수 없다.
     - `open`의 `acp::LaunchConfirmation::UserConfirmedMcpInheritance`
     - `capture`의 `hbs_agent::PromptScope`·`ScopeItem`
     - `decide`의 `acp::PermissionToken`·`acp::Decision`
     - 스냅샷의 `acp::Event`·`acp::Permission`·`PermissionOption`·`OptionKind`·`StopReason`·`Resolution`·`Cancellation`, `TurnReport`, `CloseReport`, `OpenError`
   - 검사·결과는 `hbs_project`가 `pub use hbs_hilbench::…`, `pub use hbs_rpc::…`로 다시 내보낸다(`inspection.rs`, `results.rs`, `run/mod.rs`). 대화의 `launch.rs`도 `Agent`·`LaunchDetails`·`LoginContext`만 다시 내보낸다.
   - 지금 계약 시험(`tests\conversation.rs`)과 fixture(`fixtures\conversation.rs`)는 `hbs_project`의 일반 의존인 `hbs_agent`를 직접 써서(`hbs_agent::PromptScope`, `hbs_agent::acp::LaunchConfirmation`) 이 빈틈을 잡지 못한다. 뷰 crate는 그 fixture를 `#[path]`로 넣어도 컴파일하지 못한다.
2. **사건의 내용을 읽을 해석이 없다**
   - `acp::Event::Update { kind: UpdateKind, message }`는 갈래 이름과 원래 JSON-RPC 메시지만 준다. `hbs_agent` wire는 열네 갈래의 이름만 가른다(ACP 발췌 4.1).
   - 화면에 필요한 것(`ux.md` 8.1절, 참고서 4.2절, ACP 발췌 4.1·4.2·5)
     - 에이전트 글·사용자 글·생각의 조각
     - 도구 호출(`toolCallId`, `title`, `kind`, `status`, `content`의 content/diff/terminal, `locations`)과 그 갱신
     - plan 항목, `usage_update`의 `used`·`size`(필수)와 `cost`(선택), `notice`의 심각도와 글
   - 이 내용을 읽으려면 ACP JSON을 해석해야 한다. ACP의 필드 이름은 지금 `hbs_agent`의 wire 모듈에 있다. 뷰가 JSON을 파는 것은 계층을 어긴다.
   - 이미 해석된 것: `Permission`(tool_call_id, kind, title, locations, options), `StopReason`, 권한의 `Resolution`과 결정 결과
3. **조각을 메시지로 합치지 않고, 원문 사건은 128개만 남는다**
   - ST-3 한도는 접점 2 문서 17.4절에 있다. 긴 답의 앞 조각은 사건 기록에서 밀려나므로, 사건 목록에서 글을 다시 만들면 앞이 빈다.
   - ACP는 같은 `messageId`의 조각이 한 메시지라고 적는다(발췌 4.1). `messageId`는 선택이다.
   - 도구 호출은 `tool_call`과 여러 `tool_call_update`(바뀐 필드만)로 온다(발췌 5).
4. **지금 표면**(main 5562b1b와 대조했다)
   - `Workspace::conversation(&supply, &locations, cx)`, `conversation_with_backend(…, Arc<dyn ConversationBackend>, cx)`: 소비자 시험용, 프로세스 없음
   - `ConversationService`의 공개 메서드
     - 읽기: `snapshot`, `launch_notice`, `opening_knowledge`, `knowledge_changed`, `queued`, `draft`, `last_rejection`, `last_apply`, `is_turn_running`
     - 동작: `open`, `capture`, `send`, `edit_queued`, `delete_queued`, `send_now`, `cancel`, `decide`, `close`, `forget_turn`, `proposal_availability`, `apply`
   - `ConversationSnapshot`: `stage`, `opened`, `active`(`ActiveTurn`: cancellation, pending_permissions, decisions), `events: VecDeque<RecordedEvent>`, `dropped_events`, `turns`(`CompletedTurn`), `usage: Option<Arc<acp::Event>>`, `close`, `closed_turn`
   - `conversation::launch::LaunchService`: `new(settings, &SettingsLocations, cx)`, `statuses()`, `prepare(agent, knowledge_executable, cx)`, `refresh`
     - 다시 내보냄: `Agent`, `LaunchDetails`, `LoginContext`
     - `OpenFailure::login_requirement(&LaunchDetails)`
   - 공유 fixture `crates\hbs_project\fixtures\conversation.rs`(`Harness`, `Manual` backend). 계약 시험 `tests\conversation.rs`, `tests\agent_launch.rs`

정해진 것(다시 정하지 않는다)
- 원문 사건(`snapshot().events`)과 그 한도·밀린 수, 권한·취소·닫기의 기존 뜻은 그대로다(접점 2 문서 17절). 이 작업은 더하기만 한다.
- 도구 호출의 diff는 "에이전트 보고"이고 Studio의 변경 제안(`Proposal`)이 아니다(17.4절, `ux.md` 8.1절).
- 모르는 갈래·모르는 값은 버리지 않고 원문으로 보인다(FB-2, 접점 9 등록부 "모르는 종류의 알림은 원문으로 전달").
- 없는 값은 없다고 보인다. 0이나 빈 글로 채우지 않는다(FB-5, `AGENTS.md` 2절 5).

## 목표

1. 뷰가 `hbs_project`의 이름만으로 대화 서비스의 모든 공개 동작을 부르고 모든 공개 값을 읽는다.
2. 화면에 보일 사건 내용이 해석된 타입으로 있고, 원문이 함께 남는다.
3. 턴마다 합친 대화 기록이 백그라운드에서 준비되어 게시된다. 원문 사건의 한도와 따로 정한 한도와 잘림 표시가 있다.
4. 뷰의 시험이 프로세스 없이, `hbs_project`의 이름만으로 대화의 각 장면을 대본으로 만든다.

## 매니저 결정

1. **나눔**
   - 이 작업: `hbs_agent`의 해석, `hbs_project`의 다시 내보내기·대화 기록·대본, 두 접점 문서
   - AI-1b(키트의 여러 줄 입력), AI-1c(대화 패널 뷰), 조립은 다른 작업이다.
   - 이 작업은 뷰, 키트, 셸, 실행 파일, 다른 모델 모듈을 바꾸지 않는다.
2. **다시 내보내기**
   - `hbs_project::conversation`에서 다음 타입을 이름 부를 수 있게 한다: 대화 서비스·`LaunchService`·스냅샷의 공개 시그니처와 공개 필드에 나오는 모든 `hbs_agent`·`hbs_rpc` 타입과, 그 enum 갈래를 가르는 데 필요한 타입
   - 꼴은 `inspection.rs`의 `pub use`를 따르기를 권한다. 모듈째(`pub use hbs_agent::acp`) 내보낼지 이름을 하나씩 내보낼지는 네가 정해 이유를 적는다.
   - 새 타입을 만들어 감싸지 않는다(중복 구현 금지, `AGENTS.md` 8절).
3. **사건 내용의 해석(`hbs_agent`)**
   - ACP의 필드 이름은 `hbs_agent`의 wire 모듈에만 둔다(지금 꼴). `hbs_project`와 뷰는 해석된 타입만 쓴다.
   - 알려진 갈래마다 화면에 필요한 내용을 읽기 전용 타입으로 준다. 원래 `Message`는 그대로 함께 남는다.
     - `user_message_chunk`·`agent_message_chunk`·`agent_thought_chunk`: 콘텐츠 블록. 글 블록은 글로 준다. 다른 종류(그림, 자원 등)는 종류 이름과 원문으로 준다. `messageId`는 있으면 준다.
     - `tool_call`·`tool_call_update`
       - `toolCallId`(필수), `title`, `kind`, `status`, `content` 목록, `locations`
       - `kind`와 `status`는 발췌 5의 알려진 값과 `Unknown(원문)`이다.
       - `content`는 content·diff(`path`, `oldText`, `newText`. `oldText`의 null은 "새 파일"이다)·terminal(`terminalId`)과 모르는 종류(원문)다.
       - 갱신에서 빠진 필드는 "없음"이다. 이전 값으로 채우는 것은 결정 4의 합치기에서만 한다.
     - `plan`: 항목의 `content`·`priority`·`status`를 원문 글로 준다.
     - `usage_update`: `used`·`size`(필수), `cost`(선택). 없으면 없음이다.
     - `notice`: 심각도(`info`/`warning`/`error`/모르는 값)와 글
     - 그 밖의 알려진 갈래(`available_commands_update`, `current_mode_update`, `config_option_update`, `session_info_update`, `compaction_update`, `compaction_summary_chunk`): 해석할지는 네가 정한다. 하지 않으면 원문 갈래로 남긴다.
   - 필수 필드가 없거나 타입이 틀린 알려진 갈래는 "형태 오류"와 경로·원문으로 준다. 사건을 버리지 않는다. 겹친 키는 지금 wire의 규칙을 따른다.
   - 해석은 사건을 받는 백그라운드 길에서 한다. 포그라운드와 render가 JSON을 읽지 않는다(PF-1·PF-3).
4. **턴별 대화 기록(`hbs_project`)**
   - 원문 사건과 따로, 턴마다 화면이 그대로 그릴 수 있는 차례 있는 항목 목록을 게시한다. 스냅샷에 둘지 따로 읽는 표면으로 둘지는 네가 정한다.
     - 그 턴의 사용자 글(보낸 `Draft`의 글과 첨부 정보)
     - 에이전트 글과 생각: 연속된 조각을 받은 순서대로 합친다. `messageId`가 바뀌면 새 메시지다.
     - 도구 호출 카드: `toolCallId`로 처음과 갱신을 합친다. 갱신에 온 필드만 바꾼다.
     - 권한: 그 도구 카드 자리. 그 권한의 결정·해결 결과를 함께 둔다.
     - plan(마지막 값), notice, 턴 결과(정지 사유 또는 `TurnFailure`, 취소 상태와 `cancellation_confirmed`)
     - 모르는 갈래와 형태 오류는 원문 항목이다.
   - 턴 밖의 사건(세션 열기 뒤의 알림 등)은 턴 밖 항목으로 둔다.
   - **한도(ST-3)**: 원문 사건 128개와 따로 정한다.
     - 숫자는 네가 제안해 보고서와 접점 문서에 적는다. 예: 턴마다 합친 글의 바이트 상한, 턴의 항목 수 상한
     - 넘으면 "앞부분 잘림"과 밀린 양을 항목으로 드러낸다. 조용히 자르지 않는다.
     - 완료 턴의 기록은 기존 완료 턴 한도(최근 8개)와 같은 수명이다.
   - 준비는 백그라운드다. 포그라운드는 준비된 값의 교체와 알림만 한다(기존 sampler 꼴, PF-3). 갱신마다 전체를 다시 만들지 않는다. 비용이 사건 수에 비례하게 쌓는다.
   - 사용량은 최근 `usage_update`의 해석값이거나 "제공 안 됨"이다.
5. **뷰가 쓸 대본(프로세스 없음)**
   - `hbs_project`의 이름만으로 다음 장면을 만드는 공개 길과 공유 fixture를 둔다.
     - 열기 성공과 인증 필요의 열기 실패
     - 알려진 갈래 각각과 모르는 갈래, 형태 오류
     - 선택지(allow_once/reject_once/allow_always/reject_always/모르는 값)가 있는 권한 요청과 결정
     - 정지 사유 각각, 취소 요청됨과 취소됨, 연결 끊김, 닫기 결과
   - **대본의 사건은 ACP JSON 글로 주고 제품의 해석 길을 지나게 한다.** 시험이 해석된 값을 손으로 지어내지 않게 하기 위해서다. 길의 꼴(기존 `ConversationBackend`를 넓힐지, 새 대본 backend를 둘지)은 네가 정한다.
   - 공유 fixture는 `crates\hbs_project\fixtures\` 아래 파일이다. 그 파일 안에 `hbs_agent`·`hbs_rpc` 경로를 쓰지 않는다. 뷰 crate가 `#[path]`로 넣어 컴파일할 수 있어야 한다.
   - 기존 `fixtures\conversation.rs`를 이 꼴로 바꿀지 새 파일을 둘지는 네가 정한다. 바꾸면 그것을 쓰는 두 시험(`tests\conversation.rs`, `tests\agent_launch.rs`)이 뜻을 바꾸지 않고 통과해야 한다.
6. **접점 문서**
   - `docs\interfaces\hbs_agent.md`에 새 절을 둔다: 사건 내용의 해석, 갈래별 필드와 없음·모르는 값·형태 오류, 근거(ACP 발췌의 절)
   - `docs\interfaces\hbs_project.md` 17절에 소절 하나를 더한다(예: 17.8)
     - 다시 내보낸 이름
     - 턴별 대화 기록의 항목·합치기·한도·잘림
     - 대본과 fixture의 자리, 뷰가 가정하면 안 되는 것
   - 기존 소절은 고치지 않는다. 바뀐 사실이 있으면 한 줄 참조만 단다.
7. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(실제 에이전트 금지), 4절 규칙 3·4, 8절, 9절
- `docs\spec\ux.md` 8절·8.1절, `docs\spec\zed-reference.md` 4.1·4.2절, ADR 0009·0012
- `docs\architecture\quality-rules.md` ST-3, PF-1·PF-3, FB-2·FB-5, TS-1·TS-12
- `docs\interfaces\hbs_agent.md` 11절(T046), 12절(T062), "메시지와 규격 근거", "오류와 원문 보존"
- `docs\interfaces\hbs_project.md` 17절 전부
- 조율 폴더 `notes\acp-spec-excerpts.md` 4·5절, `notes\drafts\ai-panel-brief.md`
- `crates\hbs_agent\src\acp\types.rs`, `acp\wire.rs`, `crates\hbs_project\src\conversation\`(mod.rs, types.rs, backend.rs, launch.rs), `inspection.rs`(다시 내보내기의 꼴), `fixtures\conversation.rs`, `tests\conversation.rs`

## 제약

### 수정 가능 경로
- crates/hbs_agent/**
- crates/hbs_project/src/conversation/**
- crates/hbs_project/fixtures/** (대화의 공유 fixture만. 다른 fixture는 그대로)
- crates/hbs_project/tests/** (대화의 계약·소비자 시험만. 다른 시험은 그대로)
- docs/interfaces/hbs_agent.md
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_agent.md (사건 내용 해석의 새 절. 기존 절은 한 줄 참조만)
- docs/interfaces/hbs_project.md (17절에 소절 하나와 한 줄 참조. 다른 절, 특히 T107의 21절은 건드리지 않는다)

### 접점
- 쓰는 접점: 접점 9(`hbs_agent`의 ACP 클라이언트·대화·프롬프트), 접점 2(대화 서비스 17절)
- 제안할 접점: 접점 9의 사건 내용 해석, 접점 2 17절의 다시 내보내기·대화 기록·대본. AI-1c가 쓴다

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.
- 대조한 것(main)
  - `hbs_agent`: 일반 `hbs_doc`·`hbs_rpc`·`hbs_knowledge_mcp`·`serde_json`·`futures`, dev `futures` `executor`
  - `hbs_project`: 일반에 `hbs_agent`·`hbs_rpc`·`futures`가 있다. dev는 gpui `test-support`·`futures` `executor`
  - 지금 대화 시험이 이 의존으로 돈다.
- 견본 실행 파일은 두지 않는다.

### 범위 밖
- 뷰(대화 패널), 키트의 여러 줄 입력, 셸, 실행 파일 등록
- 변경 제안의 검토·반영 화면, "모른다"고 밝힌 값의 화면(T062), 모델·모드 선택, OS 알림
- 원문 사건 한도·권한·취소·닫기·첨부의 기존 뜻 바꾸기
- 실제 에이전트(Claude·Codex·Copilot)를 띄우는 실행
- 연결 모델(T107)의 파일과 접점 2 문서 21절

### 그 밖의 제약
- **기존 표면의 뜻을 바꾸지 않는다.** `hbs_agent`의 기존 공개 타입·시험과 `hbs_project` 대화의 기존 공개 표면·시험(`src\conversation\tests.rs`, `tests\conversation.rs`, `tests\agent_launch.rs`)이 뜻을 바꾸지 않고 통과한다. 공유 fixture를 바꿔서 두 시험을 맞추는 것은 컴파일과 이름 맞추기뿐이다.
- **프로세스**
  - 새 시험은 프로세스를 띄우지 않는다. 대본은 메모리에서 지나간다.
  - `tests\agent_launch.rs`의 개발 전용 peer(`examples\agent_launch_peer.rs`)와 T040·T056 감독은 지금 그대로 쓴다.
  - 실제 에이전트, 실제 Local AppData, 사용자 설정, 로그인 파일을 쓰지 않는다(TS-12). 대화 자리는 `target\` 아래 주입한 폴더다.
- **원문**: 해석이 실패해도 원래 `Message`를 지우거나 고쳐 쓰지 않는다(`AGENTS.md` 2절 6).
- **빌드**: gate는 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 타입의 꼴, 대화 기록의 자료 구조, 대본의 길, 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**: 변경은 수정 가능 경로뿐이다. 매니페스트·lock이 그대로다. T107의 파일과 21절이 그대로다.
2. **이름만으로 쓰기**(결정 2)
   - `crates\hbs_project\tests\` 아래 새 소비자 시험과 결정 5의 공유 fixture 파일에 `hbs_agent`·`hbs_rpc` 글자가 없다(리뷰어가 grep으로 확인).
   - 그 시험이 `hbs_project`의 이름만으로 다음을 한다.
     - `LaunchService::statuses`·`prepare`(주입한 자리)
     - 확인을 넘긴 `open`과 확인 없는 `open`의 거절
     - `capture`(`WholeDocument`, `Selected(Slot)`)
     - `send`·대기 글의 편집·삭제·`send_now`·`cancel`
     - 권한의 `decide`(allow_once 선택, reject_once)
     - `close`
     - 스냅샷의 모든 공개 값 읽기와 enum 갈래 가르기
3. **해석**(결정 3)
   - 알려진 갈래마다 ACP 발췌의 꼴을 따른 가짜 JSON에서 해석값이 기대와 같고, 원문이 남는다.
   - `tool_call_update`의 빠진 필드는 없음이다.
   - `oldText` null은 새 파일이다.
   - `usage_update`에 `cost`가 없으면 없음이다. `used`·`size`가 없으면 형태 오류다.
   - 모르는 kind·status·notice 심각도는 원문이다.
   - 모르는 갈래와 필수 필드가 빠진 알려진 갈래가 서로 다르게 구분되고 둘 다 원문이 남는다.
4. **대화 기록**(결정 4)
   - 조각 세 개가 차례대로 한 메시지다. `messageId`가 바뀌면 새 메시지다.
   - `tool_call` 뒤 갱신 둘이 한 카드로 합쳐지고, 갱신에 없던 필드는 앞 값을 지킨다.
   - 권한이 그 도구 카드 자리에 결정 결과와 함께 있다.
   - 정지 사유 다섯과 모르는 값, 취소 요청됨/취소됨이 턴 결과로 구분된다.
   - **원문 사건이 128개를 넘어 밀린 뒤에도 합친 글의 앞부분이 남는다.** 정한 한도를 넘으면 잘림 항목과 밀린 양이 보인다.
   - 준비가 포그라운드 밖이다(시험 또는 코드로 보인다).
5. **대본**(결정 5)
   - 결정 5의 장면 목록이 모두 fixture로 만들어진다. 대본의 사건이 제품의 해석 길을 지난다(해석값을 손으로 만들지 않음).
   - 프로세스·실제 위치를 쓰지 않는다.
6. **기존**: `hbs_agent`의 기존 시험, `hbs_project`의 `src\conversation\tests.rs`·`tests\conversation.rs`·`tests\agent_launch.rs`가 뜻을 바꾸지 않고 통과한다. 원문 사건의 한도와 밀린 수가 그대로다.
7. **문서와 보고**
   - 두 접점 문서가 결정 6을 담는다.
   - 보고서에 적을 것
     - 설계 결정과 이유
     - 다시 내보낸 이름의 목록
     - 해석 타입의 표, 대화 기록의 한도 숫자와 근거
     - AI-1c가 쓸 순서: 무엇을 관찰하고 무엇을 부르는지
     - 시험의 수와 시간, gate의 시간
   - gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 대본의 동작을 실제 에이전트(Claude·Codex·Copilot)의 동작처럼 쓰지 않는다. 실제 에이전트와의 연동은 미검증이다.
- 도구 호출의 diff를 반영할 변경 제안처럼 쓰지 않는다.
- `title`·선택지 `name`을 Studio가 확인한 사실처럼 쓰지 않는다. 에이전트가 쓴 글이다(발췌 5.1 보안).
- `usage`가 없을 때 0으로 쓰지 않는다. 정지 사유 `end_turn`을 TC 성공이나 편집 완료로 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T109-conversation-display\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T109-conversation-display\brief.md`
- 창의 마지막 줄: `REPORT T109 r1 <커밋> gate=PASS|FAIL`
