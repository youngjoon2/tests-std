# 대화 백엔드 (계약 42)

회화 하나는 한 에이전트의 ACP v1 세션 하나를 소유한다. Studio는 시작 직전에 사용자에게 프로그램·인수·격리 옵션과 MCP 상속의 확인 상태를 보여 준다. 확인은 이 시작에만 유효하다. Claude에는 설정한 어댑터, Copilot에는 설정한 네이티브 CLI와 `--acp`, Codex에는 설정한 node.exe와 어댑터 JS 경로 및 CLI 경로가 필요하다. 설정과 인증 상태는 별개의 정보다. Codex의 인증 필요 응답은 전용 CODEX_HOME에 대한 벤더 로그인을 안내한다. 실제 제품별 시작과 상속 차단은 소유자 확인 필요다.

## 수명과 보관

앱은 Local AppData의 대화 폴더 안에 편집 사본 디렉터리와 가린 지식 디렉터리를 별도로 준비한다. 편집 디렉터리가 ACP cwd다. 지식 서버 절대 경로는 제품 디렉터리에서 정한다. 초기화 후 session/new에는 계약 41 stdio 서버 하나와 해당 대화의 절대 스냅샷 경로를 보낸다. 프로세스 트리는 계약 10 OwnedTree가 소유한다. 시작 실패, 닫기, 취소와 EOF는 각 단계의 결과를 보존한다. 프로세스 회수를 확인한 뒤에만 소유 표시한 편집 디렉터리와 생성한 스냅샷을 지운다. 삭제가 실패하면 사용자에게 남은 경로와 원인을 표시한다. 로그인이 저장된 Codex 전용 폴더는 대화 수명과 독립적이다.

## 턴과 권한

동시에 처리하는 프롬프트는 하나다. 턴 시작에서 사람이 선택한 첨부의 기준 문서 판과 정확한 바이트를 고정한다. 복사 준비 결과를 확인한 다음 ACP에 전달한다. 대상은 테스트, 프로젝트 명령, DUT 절차, 시뮬레이션 모델, DUT 프로필, 팩의 기술 파일·매니페스트와 명시적으로 선택한 벤치 장비 항목이다. 프로그램 파일·배선·신원·주소의 원본은 첨부하지 않는다. 제안의 작성 여부는 턴 종료 뒤 편집 사본과 기준 문서를 대조해 결정한다. 도구가 보낸 diff는 에이전트 보고다. 새 파일, 사라진 파일, UTF-8 오류, 바이트 상한 초과, 알 수 없는 상태에는 각각 근거가 남는다.

**FX-AI2 · 앞 턴의 사본.** 같은 대화의 다음 턴에 호스트가 주는 바이트는 앞 턴이 남긴 사본일 수 있다(설계 9장의 「턴 사이의 사본」, 계약 42의 `hbs_assist` FX-AI2 절). 이 크레이트는 그대로다: 턴 시작에 받은 바이트를 사본에 쓰고(`Workspace::resync`, 같은 이름은 지우고 새로 만든다), 턴 끝에 그 바이트와 회수한 바이트를 견준다. 그래서 `Proposal.base`는 보낸 사본이고, 바뀌지 않은 사본은 `Unchanged`다. 문서와의 비교는 조립이 한다.

권한 요청은 현재 세션과 진행 중 턴에 묶는다. `execute`와 작업 디렉터리 바깥의 경로는 거부한다. 한 번 허용·거절만 선택할 수 있고, 거절 선택지가 없으면 그 턴을 취소한다. 취소 뒤 도착한 권한과 늦은 응답도 그 세션의 사건으로 남긴다. ACP 권한 질의는 OS의 격리 보증과 다르다. 이 크레이트에는 AI를 위한 연결·무장·실행 호출 표면이 없다. AI가 시키는 앱의 조작은 계약 59의 조작 통로로 앱(`hbs_assist`와 조립)이 받고, 이 크레이트는 그 서버를 `session/new`에 줄 뿐이다(아래 「AI 조작」).

**FX-UI2d · 통신 고장의 타입.** `acp::TransportError`와 `acp::TransportErrorKind`는 `hbs_rpc`의 `Error`와 `ErrorKind`를 다시 내보낸 것이다. `TransportEvent::Fault`의 고장과 쓰기 영수증(`written`, `notification`)의 고장이 그 타입이다. 대화 모델이 그 고장을 두 언어의 머리 아래 원문으로 쓸 때 이름을 댄다(계약 42의 `hbs_assist` FX-UI2d 절). 공개 표면을 넓힐 뿐이다.

## 검토로 넘기는 값

제안은 첨부 식별자, 기준 판, 기준 문서와 편집 문서의 불변 스냅샷을 갖는다. 스튜디오 문서의 실제 반영은 검토 모델과 문서 모델에서만 수행한다. 개별 조각의 수락, 미확정 거절, 계획 비교의 표시는 계약 42의 검토 모델에 있다. 다음 실행을 별도로 확인하는 일은 계약 36·49에 있다.

기준 대화록은 [ACP 요청과 응답](../../fixtures/s6/acp/turn-v1.jsonl), 취소한 턴의 응답은 [취소 기준](../../fixtures/s6/acp/cancelled.json)에 있다.

권한 판정은 현재 턴의 같은 `toolCallId`에 대해 먼저 받은 도구 호출과 갱신, 권한 요청의 순서로 필드를 합친다. 빠진 필드는 직전 값을 유지하고 명시한 위치 목록은 이전 목록을 대체한다. 합친 종류가 없거나 이 판이 모르면 이유를 보이고 자동 거절한다. `other`는 알려진 종류다. 실행이나 사본 폴더 밖의 위치도 자동 거절한다. 턴마다 호출 범위를 새로 보관한다. 128개 한도 또는 잘못된 범위 갱신으로 더 이상 확인할 수 없는 턴은 남은 권한을 자동 거절한다.

DUT 프로필 첨부 칩에는 가림 표시가 붙는다. 사본은 고정된 가림 줄과 루트 features, var의 값만 담는다. 나머지 표와 주석은 사본에 싣지 않는다. 원본의 주소·신원·이미지·쌍둥이·대상 설정은 원래 바이트 그대로 보존한다. 사용자가 수락하면 원본에서 허용한 키를 찾아 그 편집만 적용한다. 가림 줄 변경이나 보호된 경로 추가는 이유를 붙여 거부한다.

## AI 조작: 둘째 MCP 서버와 표 (계약 59, ADR 0045)

- **표면.** `OPERATE_SERVER_NAME = "hbstudio-operate"`. `conversation::OpenControl { executable, ticket_path, ticket }`, `Conversation::open_with_control(Open, OpenControl) -> Result<Opening, OpenError>`, `OpenFailure::Control(ControlFailure)`, `ControlFailure { Executable(WorkspaceError), Ticket(WorkspaceError) }`, `SessionPlaces::ticket`(대화 폴더의 `control\ticket.json`), `CloseReport::ticket_path`(`Option<PathBuf>`)와 `CloseReport::ticket`(`Step<(), WorkspaceError>`). 지금의 `open`과 `Open`은 그대로다(`Open`을 구조체 식으로 짓는 시험이 있다). 계약 꾸러미 AIC-C가 표면을 넣었고 구현 꾸러미 AIC-A가 본문을 썼다.
- **띄우기.** `open_with_control`은 `open`과 같은 차례로 열되, 지식 서버 다음에 둘째 서버 `{"name":"hbstudio-operate","command":<executable>,"args":["--ticket",<ticket_path>],"env":[]}`를 준다(`hbs_wire::operate::TICKET_ARG`). 실행 파일은 지식 서버와 같은 검사(절대 경로, `.exe`, 있는 파일)를 받고, 실패는 `ControlFailure::Executable`이다. 검사의 차례: 띄우기 확인, 지식 서버, 스냅샷의 자리, 조작 서버, 표의 자리, 스냅샷의 기록, 표 쓰기, 사본 준비, 스냅샷 쓰기, 에이전트 띄우기. `ControlFailure`는 둘 다 에이전트를 띄우기 전이고 사본과 스냅샷을 만들기 전이다: 부르는 쪽(`hbs_assist`)은 그때 같은 대화를 `open`으로 연다(지식 서버만, 계약 59의 6.1절).
- **표.** `ticket_path`는 대화 폴더(`SessionPlaces`의 부모) 아래 `control\ticket.json`이다: 편집 사본(`edits`)과 지식(`knowledge`)의 형제 폴더. `SessionPlaces::allocate`가 `control` 폴더를 다른 둘과 함께 만들고 그 자리를 `SessionPlaces::ticket`으로 준다(지식 서버만으로 여는 대화에는 빈 폴더이고 `cleanup`이 지운다). 표의 자리는 대화 폴더 바로 아래의 제 폴더여야 한다: 사본 폴더나 스냅샷의 폴더이거나 대화 폴더 밖이면 `ControlFailure::Ticket(InvalidRoot)`이다. 이 크레이트가 스냅샷과 같은 핸들 기준으로 쓰고(새 파일, 덮지 않음: 그 자리에 파일이 있으면 그 파일을 그대로 두고 `ControlFailure::Ticket`), 닫을 때 에이전트 프로세스의 회수를 확인한 뒤에만 지운다(스냅샷과 같다: `CloseReport::ticket`이 `Finished`, 회수하지 못했으면 `ProcessNotReaped`이고 표가 남는다). 열기가 표를 쓴 뒤에 실패하면(사본, 스냅샷, 에이전트) 표도 지우고 그 결과를 `CloseReport::ticket`에 적는다. 쓰지 못하면 `ControlFailure::Ticket`이고 에이전트를 띄우지 않는다. 바이트는 호출자가 준다(`hbs_wire::operate::Ticket::encode`). 이 크레이트는 파이프를 만들지 않는다(`hbs_control_mcp::host`, `hbs_assist`).
- 시험: `tests/session/control.rs`의 `the_operation_server_follows_the_knowledge_server_and_its_ticket_goes_with_the_close`(재생 상대의 일지: 손 대본 `tests/data/operate-session.script`의 `session/new`에 서버 둘, 표의 바이트가 `fixtures/s10/control/ticket.json`, 회수한 닫기 뒤 표·사본·스냅샷이 없음), `a_missing_server_or_an_unwritable_ticket_starts_no_agent`(없는 파일, `.exe`가 아닌 파일, 상대 경로의 `Executable`, 없는 폴더·사본 폴더·스냅샷 폴더·대화 폴더 밖·이미 있는 파일의 `Ticket`, 어느 것도 에이전트를 띄우거나 사본·스냅샷을 만들지 않음, 있던 파일의 바이트가 그대로), `src/conversation.rs`의 `a_ticket_is_removed_only_after_the_agent_was_reaped`.
- **그대로인 것.** `execute`의 거부, 사본 밖 위치의 거부, 권한 질의의 규칙, 띄우기 확인(ADR 0022의 5)은 그대로다. 조작 서버의 도구 호출 전에 에이전트가 권한 요청을 보내면(미검증) 그것은 위 권한 규칙대로 다뤄진다(종류가 `other`면 고를 수 있다). 그 권한 카드와 앱의 조작 카드는 따로다(계약 59의 12절).
- 강제 종료 뒤 남는 대화 폴더(아래 절)에 표 파일이 남을 수 있다. 그 비밀로 열 파이프는 앱이 끝나며 함께 닫혔다(파이프는 앱 프로세스의 것이다).
- **대화 폴더는 조작의 입력이 아니다.** 에이전트가 쓰는 편집 사본(`edits`)과 가린 지식(`knowledge`), 표(`control`)는 대화 폴더들의 뿌리 아래에 있다. AI 조작은 그 뿌리 안의 경로를 받지 않는다(계약 59의 4.4절의 (a)): 에이전트가 사본에 쓴 내용은 변경 검토의 수락을 지나야만 문서가 된다. 이 크레이트의 표면은 바뀌지 않는다. 조립이 그 뿌리(`ConversationPlaces::conversations`)를 안다.

## 강제 종료 뒤 남는 대화 사본

정상 종료에서는 상대 프로세스 회수를 확인한 뒤 그 대화의 작업 사본과 지식 스냅샷을 지운다. 앱의 강제 종료 또는 프로세스 회수 미확인 시 Local AppData 아래 hbstudio/conversations/session-*에 붙인 파일과 스냅샷이 남을 수 있다. 다음 시작에서 이 폴더를 자동 정리하지 않는다. 에이전트 로그인의 전용 홈은 대화 폴더와 수명이 다르다.

Codex의 설정된 CLI 파일은 확장자가 .exe여야 한다. ACP v1 초기화 응답의 agentCapabilities가 생략되면 빈 객체다. 명시했지만 객체가 아닌 값은 거부한다.

## FX-UI2c · 위치 없는 파일 변경 권한 (판정 96, FR-FNB-29)

합친 종류가 `edit`, `delete`, `move`인데 위치가 없거나(`locations` 없음) 빈 목록이면 사본 폴더 안임을 보일 수 없으므로 자동 거절한다: `Denial::NoLocation`. 위치가 모두 사본 폴더 안이면 지금처럼 고를 수 있고, 하나라도 밖이면 지금처럼 `OutsideWorkspace`다. 파일을 바꾸지 않는 종류(`read`, `search`, `think`, `fetch`, `switch_mode`, `other`)는 위치가 없어도 거절하지 않는다. 판정 차례는 실행·모르는 종류, 사본 밖 위치, 위치 없음이다. 턴의 합친 범위(`current_denial`)에도 같다: 나중 갱신이 사본 안 위치를 대면 고를 수 있다.

손 대화록(`fixtures/s6/acp/supervised-turn.script`, `permission-lifecycle.script`, `fixtures/s6/scenario/review.script`)의 편집 권한 요청은 사본 안 위치를 싣는다. 사본 폴더는 실행 때 정해지므로 대본은 재생 상대의 머리 지시 `! capture @EDIT_DIR@ "cwd":" "`로 `session/new`의 `cwd`를 받아 응답 줄의 `@EDIT_DIR@` 자리에 바이트 그대로 넣는다(계약 47의 17절). 복호기만 쓰는 손 요청(`permission-model.json`, `no-reject-model.json`, `two-cards.jsonl`)은 문서용 경로 `C:\EXAMPLE\copies\…`를 싣는다. 시험: `src/acp/tests.rs`의 `a_file_change_without_a_location_in_the_copy_is_refused`, `tests/session`(사본 안 위치의 편집 권한이 선택을 기다린다).
