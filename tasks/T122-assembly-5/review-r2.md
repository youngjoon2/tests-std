# T122 r2 리뷰
- task: T122-assembly-5 | round: 2 | reviewed_commit: 660cc58dd19f3a0f1ce284f9d5751acba8d2cbb6
- main_at_review: b1b5778c75a98c2892a19fb742404d3682c62bd1 | merge_tree: 90017043a0112487028503963eeb73f0288a059f
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-3. 리뷰 깊이: 전체(`brief.md`, `fix-r2.md`). r1(88ca392)은 막힘 보고라 리뷰하지 않았다. 이번이 이 작업의 첫 리뷰다. 지시서 초안은 reviewer-hbstudio-1이 썼다.

지시서의 기준은 b39fb30이다. 그 뒤 main에 T120·T119·T121이 병합되었고, 시험 병합은 b1b5778 위에서 했다. 충돌은 없었다. lock에서는 이 작업의 `hbstudio` 의존 한 줄만 바뀐다. 기준은 fix-r2의 결정(시작 응답 대기 중 닫기에서 자동 조회 최대 한 번)을 더한 지시서다.

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 여유 commit 45.5 GiB, 다른 cargo 빌드 없음 |
| 1~2 | main = b1b5778c75a98c2892a19fb742404d3682c62bd1. 보고된 커밋 660cc58의 부모는 r1 중간 커밋 88ca392이고, 그 부모가 지시서의 기준 b39fb30이다(fix-r2: rebase 없이 이어서 커밋). 리뷰 대상은 커밋 해시다. dev-b worktree는 요청 시점에 매니저가 확인했고, 지금은 다음 작업으로 넘어가 있다 |
| 3 | `git merge --no-ff --no-edit 660cc58` 충돌 없음 |
| 4 | merge_tree 90017043a0112487028503963eeb73f0288a059f |
| 5 | main의 gate 사본. `hbstudio env OK`, 통과(349초). 시험 결과 묶음 149개, 통과 1,626, 실패 0. `hbstudio` 단위 75(기존 62와 새 13: 실행 10, 대화 3), `region_focus` 3이 통과했다. PowerShell 도구에서 직접 돌렸다 |
| 6 | `git diff b1b5778...660cc58`를 처음부터 끝까지 읽었다. 바뀐 경로 11개: `Cargo.lock`(`hbstudio` 의존 목록에 `hbs_view_run` 한 줄), `crates/hbstudio/Cargo.toml`(일반 의존 한 줄), `crates/hbstudio/{README.md, src/main.rs, src/assembly.rs, src/assembly_tests.rs, src/close.rs, src/close/conversation.rs(지움), src/close/services.rs(새), src/conversation_tests.rs, src/run_tests.rs(새)}`. 모두 수정 가능 경로와 허용한 보호 경로 안이다. r1의 `tests/run_close_contract.rs`는 r2에서 지워져 diff에 남지 않는다 |
| 7 | 찔러 보기 넷(아래 "찔러 본 것")과 변이 열아홉(아래. 열여덟은 판정, R19는 시험 실행이 끝나지 않아 판정 안 함) |
| 8 | 매니저의 마감 지시(제품 방향 변경, 추가 빌드 없음)를 받고 R19의 멈춘 시험 실행을 끝냈다. review-3을 되돌려 깨끗함, HEAD의 트리는 merge_tree와 같음, main은 b1b5778 그대로임을 확인했다. 재 gate는 하지 않았다 |

- grep(수용 기준 1): `crates/hbstudio/src`와 매니페스트에 `hbs_rpc`·`hbs_hilbench` 글자가 없다. 바뀐 파일에 CR 바이트가 없다.
- 기존 시험(수용 기준 7): `tests.rs`, `assembly_panel_tests.rs`, `close/tests.rs`, `close/slot_tests.rs`, `settings_window/`, `tests/`는 기준 b39fb30과 diff가 비어 있다. `assembly_tests.rs`는 연결 factory에 backend 주입(`with_backends`)만, `conversation_tests.rs`는 도우미(`with_connection`, `manual_with_connection`, `dirty_at`), 필드 순서, 시험 끝의 전역 정리, 새 시험 셋과 `run_tests.rs` 모듈 선언만 더했다. 기존 시험의 단정과 선택자는 바뀌지 않았다.
- 키(수용 기준 4): `assembly.rs`의 키 등록 줄(`hbs_shell` … `hbs_view_conversation::install_keymap`, 그 뒤 `install_text_input_keymap`)은 diff에 없다. `hbs_view_run`에는 키 등록 함수가 없다.
- 프로세스·파일: 새 시험은 공유 fixture `fixtures/run_control.rs`(그 안의 `connection.rs`)의 메모리 Peer와 hbstudio 안의 `Manual` 대화 backend만 쓴다. hilbench·대역·에이전트를 띄우지 않고 sleep이 없다. 시각은 시험 실행기의 가짜 시각이다. 이 작업의 제품 코드에는 파일을 열고 쓰고 지우는 코드가 없다(닫기 처리는 모델 요청만 한다). 그래서 백업 권한 맥락의 재실행은 하지 않았다.

### 구현을 읽기 전에 정한 기대값(지시서, fix-r2, 접점 2 문서 9.3~9.5·21.5·22절, T117 리뷰에서)

| 입력·상태 | 기대 | 근거 |
|---|---|---|
| 경계 | `crates/hbstudio/**`와 lock의 `hbstudio` 의존 한 줄, 매니페스트 한 줄. 조립 소스에 `hbs_rpc`·`hbs_hilbench` 없음 | 결정 1, 기준 1 |
| 시작 차례 | Reload → 지식 → 연결 → 같은 Workspace·연결의 `RunControlService` 하나 → 대화 → 실행 줄 → 창. Studio가 패널과 상관없이 보관 | 결정 2, 22.1절 |
| 시작 비용 | 연결·조회·상태 파일 쓰기 없음(연결 수 0) | 기준 3, 22.1절 |
| 등록 | `run`, "실행", 아래, `hbs_view_run::create`, 검사 다음. 첫 활성은 검사. 새 키·메뉴·상태 항목 없음 | 결정 3, 기준 2·4 |
| 공유 | 패널의 실행이 같은 backend로 시작 한 번. 연결 전 연결 이유로 비활성 | 기준 2 |
| 숨김 | 아래 영역을 숨겨도 서비스·기록 유지, 다시 열면 같은 기록 | 기준 2 |
| 안내 | 상태 표시줄의 대역 표시와 패널의 두 안내가 한 화면 | 결정 4, 기준 5 |
| 닫기 차례 | 문서 결정이 먼저. 취소·저장 실패면 실행 쪽 요청 없음, 다음 조회 예약 유지 | 결정 5 |
| 닫기 결정 뒤 | 로컬 관찰 멈춤. NotWatching 거절은 닫기를 막지 않음. 취소·요약·조회·다시 관찰·끊기를 새로 보내지 않음, 재전송 없음 | 결정 5 |
| 기다림 | operations 없으면 기다리지 않음, 있으면 모두 끝난 뒤. 대화와 함께면 둘 다. 타이머·폴링 없음. RESULT 요청과 연결·끊기 진행은 기다리지 않음 | 결정 5·6 |
| 시작 응답 대기 | 첫 닫기에 창 남음·새 요청 없음. 풀면 job ID 보존, 조회 0 또는 1, 그 조회를 잡아 두면 풀 때까지 창 남음. 그 뒤 가짜 시각에도 조회 안 늚 | fix-r2 |
| 조회 응답 대기 | 첫 닫기에 창 남음·새 요청 없음. 풀면 저절로 닫힘. 조회 안 늚, 취소 0 | 기준 6 |
| 다시 닫기 | 선택 대화 하나(겹치지 않음). 기본 "기다리기". 본문은 남은 조작 description과 고정 경고. 기다리기·응답 소멸은 계속 대기, 떠나기는 요청 없이 닫힘 | 결정 5, 기준 6 |
| T117 F1·F2·관찰 1 | 작업공간만·스냅샷만 NotNeeded가 각각 결과 대화. 결과 대화 응답 소멸은 확인이 아님. 대화 닫기 거절 뒤에도 이유를 보고 닫을 수 있고, 정리 안 된 것을 정리 결과처럼 숨기지 않음 | 지시서 머리의 매니저 메모 |
| 정직성 | 떠난 조작을 성공·미전송으로 쓰지 않음. 관찰 멈춤은 취소가 아님. 끊김은 job 끝이 아님 | 추측 금지, HC-097·222 |

구현과 시험은 대부분 위와 맞는다. 다른 점은 "결함"과 "지시서의 문제"에 적는다.

### 읽은 것

- **시작**(`main.rs`). 연결 서비스를 만든 직후 `cx.new(|cx| RunControlService::new(workspace.clone(), connection.clone(), cx))`, 그다음 대화 서비스와 실행 줄 서비스다. 둘을 `RunAssembly { connection, control }`로 묶어 `initialize_workspace`에 넘긴다. `initialize`의 인자는 바뀌지 않아 기존 시작 시험의 호출부가 그대로다. 실행 조작 전용 주입 자리는 없고 시험은 기존 연결 factory에서 `ConnectionService::with_backend`를 쓴다(결정 2).
- **등록**(`assembly.rs`). `Studio._run_control`이 보관한다. `CloseGuard::new`가 같은 실행 조작과 연결 엔터티를 받는다. 패널 `Panel::new("run", "실행", Region::Bottom, …)`은 `problems` 등록 바로 다음이고 `hbs_view_run::create(workspace, run.control, appearance, window, cx)`를 부른다. 상태 표시줄 연결 항목은 `run.connection`을 쓴다. 키 등록 줄은 그대로다.
- **닫기**(`close.rs`, `close/services.rs`).
  - 창을 닫기로 정하는 두 자리(문서가 없을 때의 `request`, `finish`)가 `close_services`를 지난다. 문서 확인의 취소·저장 실패 길은 여기에 오지 않는다.
  - `close_services`: 대화가 Closed·Unavailable·Ended·OpenFailed면 끝, Closing이면 기다림, Opening·Open·Unusable이면 `close` 한 번. 거절이면 `대화 닫기 요청 실패: <원인>`, 정리 미확인, 알려진 작업공간·스냅샷 경로(없으면 "경로 제공 안 됨") 글을 만든다. 그다음 `ServicesWaiting`으로 가고 `stop_run`을 부른다. 거절이면 바로 선택 대화를 띄우고, 아니면 둘 다 끝났을 때만 동기로 닫는다.
  - `stop_run`: 연결 상태가 Connected일 때만 `stop_observing`을 부른다(연결 전환 중에는 이미 예약이 없고, 끊기 뒤에 정지를 줄 세우지 않는다). 거절(NotWatching·InProgress)이면 다음 게시 알림에서 다시 시도한다. 받아들여지면 호출 직전의 스냅샷 Arc를 `before_stop`에 두고, 다른 Arc가 게시될 때까지 실행을 기다림으로 본다.
  - 기다림의 판정은 `before_stop`이 있거나 `snapshot().operations`가 비어 있지 않음이다. RESULT 조작 목록(`result_snapshot().operations`)과 연결 상태는 보지 않는다.
  - `services_changed`(실행 조작·대화 엔터티의 알림, `observe_in`): 선택·결과 대화가 떠 있어도 `stop_run`을 다시 시도한다. 대화가 Ended면 보고를 판정한다(`needs_report`는 T117과 같은 조건). 대화가 떠 있으면 다음 전이를 그 대화에 맡긴다. 둘 다 끝나면 닫고, 실행이 끝났고 대화 보고가 있으면 결과 대화를 띄운다.
  - `repeat_services_close`: 선택 대화 하나. 제목은 상황별("실행 조작을 기다리고 있습니다", "대화 닫기와 실행 조작을 기다리고 있습니다", "대화 닫기 요청 실패" 등), 본문은 대화 쪽 글 + 남은 조작의 description + (정지 반영 전이면) "관찰 멈춤 반영을 기다리는 중" + 고정 경고. 단추는 `PromptButton::cancel("기다리기")`, `PromptButton::new("기다리지 않고 닫기")`. 답이 1이면 닫고, 그 밖(기다리기, 응답 소멸)이면 대기로 돌아가 다시 판정한다.
  - `report_conversation`: 결과 대화의 응답이 확인이 아니면 `report_snoozed`로 두고 창을 유지한다. 다음 닫기 요청에서 같은 보고를 다시 띄운다(T117 F2).
  - `closed()`가 프로젝트·문서·뷰 참조와 닫기 상태를 놓는다.
  - 타이머·폴링·연결 끊기·취소·실행 큐 직접 조작이 제품 코드에 없다. `RunService::execute`를 직접 쓰는 것은 RESULT 비대기 시험의 가짜 큐 막기뿐이다.
- **README**: 등록 표 한 줄, 시작 차례, 닫기 상태 그림, 선택 대화 문구, fix-r2의 "시작 응답을 기다리는 중에 닫으면 상태 조회가 한 번 더 나갈 수 있다", 10분 점검표(정상·`job-start-silent` 대역, 대역 표시와 두 안내, 진행·terminal·요약·취소, RESULT, 숨김, active job 닫기와 재시작, 무응답 시작 닫기와 결과 불명·해소, 높은 DPI·좁은 하단), 실행 기록의 대역 출처 후속 후보.

### 찔러 본 것(시험 병합 트리의 `run_tests.rs` 끝에 임시 시험을 붙여 돌리고 지웠다)

임시 시험은 저장소의 `RunUi` 도우미와 공유 fixture를 그대로 썼다. RESULT 읽기가 끝나지 않은 상태는 이 작업의 `pending_result_file_request_is_not_a_close_operation`과 같은 방법으로 만들었다: 공개 `RunService::execute`로 실행 큐를 잡아 두는 조작 하나를 넣고, 그 뒤에 `select_result`를 요청한다. 요청 수는 `[연결, 시작, 조회, 취소, 요약, 끊기 준비·끊기]`다.

| # | 상태와 조작 | 관찰 |
|---|---|---|
| P1 | 관찰 중인 job(시작·조회 응답 받음, operations 비어 있음) + RESULT 읽기가 큐에서 끝나지 않음. 창 닫기 | 바로 닫히지 않는다. 다시 닫으면 선택 대화가 뜨고, 기다리기 뒤에도 창이 남는다. 큐를 풀면 저절로 닫힌다. 요청 수는 `[1,1,1,0,0,1]` 그대로. F1 |
| P2 | P1과 같은 상태에서 다시 닫았을 때의 선택 대화 본문 | `실행 큐에서 기다리는 중\n보낸 조작의 응답을 받지 않은 채 닫습니다. 그 조작은 다시 보내지 않으며 다음 실행에서 결과 불명이나 이전 시도로 남을 수 있습니다.` 남은 조작은 닫기 처리가 넣은 로컬 관찰 멈춤 하나다. F1 |
| P3 | 관찰 중인 job + 큐를 잡아 둠. 가짜 시각 2초 → 예약이 조회를 큐에 넣음(Query, Queued). 그 상태에서 창 닫기, 그다음 큐를 풂 | 닫기 때 `[1,1,1,0,0,1]`, 큐를 풀자 `[1,1,2,0,0,1]`(닫기 결정 뒤 조회 하나 나감), 그 뒤 닫힘. 60초를 더 진행해도 `[1,1,2,0,0,1]`. "지시서의 문제" 1 |
| P4 | 수용 기준 6의 시작 응답 장면(`held_start_…`과 같은 차례)에서 실제로 어느 갈래를 지나는지 | 시작 응답을 풀자 `[1,1,1,0,0,1]`(자동 조회 한 번), 그 조회를 풀 때까지 창이 남고 풀자 닫힌다. 60초 뒤에도 그대로. 시험이 "조회 1번" 갈래를 지난다 |

### 변이 (시험 병합 트리에서 하나씩 적용하고 `cargo test --locked -j 2 -p hbstudio --bin hbstudio --no-fail-fast`를 돌린 뒤 되돌렸다)

각 변이 전에 여유 commit이 8 GiB 이상이고 다른 cargo 빌드가 하나 이하인지 확인했다. 시험 이름은 줄였다(`runs::` 아래는 `run_tests.rs`, 나머지는 `conversation_tests.rs`·`close/tests.rs`).

| # | 변이 | 결과 | 잡은 시험 |
|---|---|---|---|
| R1 | 닫기 결정 뒤 `stop_observing`을 부르지 않음(결정 5) | 잡힘 | `runs::held_start_…`, `runs::held_query_…`, `runs::repeated_run_close_…`, `runs::conversation_and_run_wait_together_…`, `runs::run_registration_…`, `runs::run_wait_prompt_defaults_…` |
| R2 | 연결 상태가 Connected가 아니어도 관찰 멈춤을 요청함(결정 6) | 살아남음 | 관찰 1 |
| R3 | 기다림 판정에서 `before_stop`을 뺌 | 살아남음 | 관찰 2 |
| R4 | `services_changed`의 관찰 멈춤 재시도를 뺌(fix-r2) | 잡힘 | `runs::held_start_…`, `runs::held_query_…`, `runs::conversation_and_run_wait_together_…`, `runs::repeated_run_close_…`, `runs::run_registration_…`, `runs::document_cancel_…`, `runs::run_wait_prompt_defaults_…` |
| R5 | 거절된 관찰 멈춤도 요청한 것으로 표시(fix-r2) | 잡힘 | `runs::held_start_…` |
| R6 | "기다리지 않고 닫기"가 닫지 않음(결정 5) | 잡힘 | `rejected_conversation_close_…`, `ended_during_repeat_prompt_…`, `repeated_close_can_keep_waiting_or_leave_…`, `runs::repeated_run_close_…`, `runs::conversation_and_run_wait_together_…` |
| R7 | 결과 대화의 응답 소멸을 확인으로 셈(T117 F2) | 잡힘 | `dropped_cleanup_report_is_not_acknowledgement_…` |
| R8 | 작업공간 NotNeeded를 제거 확인으로 셈(T117 F1) | 잡힘 | `each_unconfirmed_cleanup_path_requires_its_own_report` |
| R9 | 스냅샷 NotNeeded를 제거 확인으로 셈(T117 F1) | 잡힘 | `each_unconfirmed_cleanup_path_requires_its_own_report` |
| R10 | 대화 닫기 거절이면 알리지 않고 닫음(T117 관찰 1) | 잡힘 | `rejected_conversation_close_exposes_cause_…` |
| R11 | 거절 글에서 알려진 작업공간·스냅샷 경로의 머리말을 뺌 | 살아남음 | 관찰 3 |
| R12 | 실행 패널을 오른쪽 영역에 등록(결정 3) | 잡힘 | `runs::` 시험 열 개 전부 |
| R13 | 고정 경고 문장을 뺌(결정 5) | 잡힘 | `runs::repeated_run_close_…` |
| R14 | 남은 조작의 description을 뺌(결정 5) | 잡힘 | `runs::repeated_run_close_…`, `runs::conversation_and_run_wait_together_…` |
| R15 | 실행 조작이 남아 있어도 대화 결과 대화를 띄움 | 살아남음 | 관찰 4 |
| R16 | 선택 대화가 떠 있을 때의 다시 닫기도 새 선택 대화를 부름 | 살아남음 | 관찰 5 |
| R17 | 문서 확인의 취소에서도 `close_services`를 부름(결정 5) | 잡힘 | `documents_cancel_discard_and_save_precede_conversation_close`, `runs::document_cancel_…`, `close::tests::slot::` 셋 |
| R18 | 실행 조작을 기다리지 않음(결정 5) | 잡힘 | `runs::held_start_…`, `runs::held_query_…`, `runs::repeated_run_close_…`, `runs::run_wait_prompt_defaults_…`, `runs::conversation_and_run_wait_together_…` |
| R19 | 패널이 Studio의 것이 아닌 새 `RunControlService`를 받음(결정 2) | 판정 안 함 | 시험 실행이 끝나지 않았다(약 4시간). 매니저의 마감 지시로 그 실행을 멈추고 트리를 되돌렸으며, 어느 시험이 멈췄는지는 보지 않았다 |

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 경계 | 확인됨 | 바뀐 경로 11개, lock 한 줄, 매니페스트 한 줄(위). grep 결과 없음. gate paths 통과 |
| 2 등록과 공유 | 확인됨 | `run_registration_shares_connection_and_control_and_retains_hidden_records`: 첫 활성 `problems`, 아래 영역의 둘째 탭으로 옮겨 `run` 활성, 연결 전 `NotConnected`와 실행 클릭에 요청 0, 상태 표시줄로 연결한 뒤 패널의 실행에 시작 1, 숨겼다 열어도 같은 패널 엔터티와 같은 기록 ID. R12(R19는 판정 안 함) |
| 3 시작 | 확인됨 | 같은 시험 처음에 요청 수 전부 0, 지식 조회 0, `FAKE-local` 없음. 기존 시작 시험 통과 |
| 4 키 | 확인됨 | 키 등록 줄이 diff에 없음(위). 기존 키·IME·영역 이동 시험 통과 |
| 5 대역과 실장비 안내 | 확인됨 | 같은 시험: 다른 영역을 닫고 글꼴 크기를 바꿔 새로 그린 프레임에 `연동 미검증`, `MCP mock 결과(실장비 결과 아님)`, `대역 fake-query-complete`가 함께 있다 |
| 6 창 닫기 | 확인됨(경미 하나, 지시서의 문제 하나) | 조작 없음: `stopped_record_closes_without_a_new_request_or_confirmation`. 관찰 중: 등록 시험 끝(확인 없이 닫힘, 60초 뒤 요청 수 그대로). 조회 대기: `held_query_closes_after_reply_without_another_query_cancel_or_disconnect`. 시작 대기(fix-r2): `held_start_keeps_job_id_allows_at_most_one_query_then_never_queries_again`(조회 ≤1, job ID ` FAKE-job / exact ` 보존, 60초 뒤 그대로. P4). 다시 닫기: `repeated_run_close_keeps_one_prompt_and_wait_or_leave_never_resends`, `run_wait_prompt_defaults_to_wait_and_lost_response_keeps_the_window`(대화 하나, 기본·취소 단추, 응답 소멸은 기다리기). 대화와 함께: `conversation_and_run_wait_together_and_one_leave_choice_abandons_both`(두 순서, 대화 하나, close 1회). 문서 먼저: `document_cancel_and_save_failure_leave_run_observation_untouched`(취소와 바깥 변경 저장 실패, Watching·다음 예약 유지, 그 뒤 정상 조회). 연결 준비·끊기 비대기: `connection_prepare_and_disconnect_are_not_added_to_close_waits`. RESULT 비대기는 관찰 멈춘 기록만 시험한다(F1). 이미 큐에 들어간 조회(P3)는 "지시서의 문제" 1 |
| 7 기존 시험 | 확인됨 | 기존 시험 파일의 바뀐 줄은 주입 인자·도우미·정리뿐(위). gate에서 통과 |
| 8 사용자 확인 점검표 | 확인됨 | README의 10분 점검표가 기준의 항목을 담고 fix-r2의 한 번을 굵게 적었다 |
| 9 보고 | 확인됨 | 시작·소유 순서, 등록 표, 닫기 상태 그림, 선택 대화 문구 표, 후속 후보 둘, 시험 수·시간, gate 시간이 있다 |
| 매니저 메모: T117 F1·F2·관찰 1 | 확인됨 | 아래 "이전 결함의 상태" |

## 결함

차단·주요 없음.

F1 [경미] `crates/hbstudio/src/close/services.rs`의 `stop_run`·`run_waiting`(79~119행), 시험 공백 `crates/hbstudio/src/run_tests.rs`의 `pending_result_file_request_is_not_a_close_operation`(532행). 어긴 요구: 결정 5("RESULT 요청(파일 읽기)은 기다리지 않는다"), 보고서 수용 기준 표의 "결정 5·6의 비대기" 줄과 README의 "RESULT 요청 목록과 연결·끊기 진행은 닫기의 대기 조건에 넣지 않는다", TS-1.
   실패 방식: 관찰 중인 job이 있을 때 RESULT 읽기가 실행 큐에서 끝나지 않았으면, 창 닫기가 그 읽기가 끝날 때까지 기다린다.
   - 재현(P1·P2): 연결 → 실행(시작·조회 응답) → 기록이 Watching이고 operations는 비어 있다. 공개 `RunService::execute`로 큐를 잡아 두고 `select_result(id, <가짜 RESULT 경로>)`를 요청한다(RESULT 조작 Waiting). 창을 닫는다.
   - 기대: RESULT 요청은 기다리지 않으므로, 남은 실행 조작이 없는 이 상태에서 창이 닫힌다.
   - 관찰: 창이 남는다. 다시 닫으면 선택 대화의 본문이 `실행 큐에서 기다리는 중` + `보낸 조작의 응답을 받지 않은 채 닫습니다. …`다. 남은 조작은 닫기 처리가 넣은 로컬 관찰 멈춤 하나이고, 보낸 조작이 아니다. 큐가 풀려 RESULT 읽기가 끝난 뒤에야 저절로 닫힌다. 요청 수는 그대로다.
   - 지금 시험은 관찰을 먼저 멈춘 기록에서만 RESULT 비대기를 본다. 그때는 `stop_observing`이 NotWatching으로 거절되어 큐에 아무것도 넣지 않으므로, 관찰 중인 job의 경우는 시험이 지나지 않는다.
   - 경미로 둔 이유: 원격 요청이 늘지 않고 기록·원문이 바뀌지 않는다. 다시 닫기의 "기다리지 않고 닫기"로 언제든 나갈 수 있다. 기다리는 대상은 로컬 파일 읽기다. 지시서의 결정끼리 이 상태에서 당기는 점도 있다("지시서의 문제" 2).

## 이전 결함의 상태

r1은 리뷰하지 않았다(막힘 보고). 지시서 머리의 매니저 메모로 이 작업에 넘어온 T117 리뷰(reviewer-hbstudio-3)의 결함과 관찰이다.

| 항목 | 상태 | 근거 |
|---|---|---|
| T117 F1(작업공간·스냅샷 제거 미확인을 따로 보는 시험이 없음) | 해결 | `each_unconfirmed_cleanup_path_requires_its_own_report`가 작업공간만 NotNeeded, 스냅샷만 NotNeeded를 따로 만들고 각각 결과 대화의 본문이 `close_summary`와 같고 해당 "제거 확인 안 됨" 줄을 담는지, 확인 뒤에만 닫히는지 본다. R8·R9 |
| T117 F2(결과 대화의 응답 소멸에도 닫는 구현이 통과) | 해결 | `dropped_cleanup_report_is_not_acknowledgement_and_next_close_repeats_it`: 결과 대화를 다른 대화로 바꿔 응답을 없애도 창이 남고, 다음 닫기에서 같은 글이 다시 뜨고, 확인 뒤 닫힌다. R7 |
| T117 관찰 1(대화 닫기 거절 뒤 창을 닫을 길이 없음) | 해결 | 거절이면 원인, "정리 결과를 확인하지 못했습니다(정리 완료 아님)", 제거 미확인 경로(없으면 "경로 제공 안 됨")를 보이고 기다리기/떠나기를 고르게 한다. `rejected_conversation_close_exposes_cause_and_allows_explicit_exit_without_retry`. R10 |

## 지시서의 문제

1. **이미 큐에 들어간 조회는 닫기 결정 뒤에 나간다(P3).** r1을 막은 것과 뿌리가 같다(접점 2 21.5절의 직렬 큐, `stop_observing`은 큐 뒤에 줄을 선다, 예약 해제는 앞으로의 타이머만 푼다). fix-r2는 "시작 응답 적용이 예약한 자동 조회 한 번"만 허용했다. 그런데 관찰 중인 job에서 예약이 이미 조회를 큐에 넣었고 그 조회가 앞의 큐 작업(RESULT 읽기, 시작 조건 확인 등) 때문에 아직 나가지 않았을 때 창을 닫으면, 큐가 풀릴 때 그 조회가 나가고(`[1,1,1,…]` → `[1,1,2,…]`) 그 응답을 적용한 뒤 닫힌다. 그 뒤로는 늘지 않는다. 예약은 조회를 한 번에 하나만 큐에 두므로 이것도 최대 한 번이고, 시작 대기 장면과 겹치지 않는다.
   - 조립부가 지금 표면으로 막을 수 없다(큐에 든 조작을 빼는 공개 표면이 없다. fix-r2는 실행 큐를 직접 다루지 말라고 했다). 그래서 개발자의 결함으로 세지 않는다.
   - 지시서·fix-r2의 "닫기를 정한 뒤 조회가 늘지 않는다"는 이 상태에서 성립하지 않는다. 보고서와 README에는 이 경우가 없다. fix-r2처럼 받아들여 적을지, 보드의 후속 후보(모델의 닫기 수명 계약)에 "이미 큐에 든 조회"를 함께 넣을지는 매니저가 정한다.
2. **결정 5 안의 당김(F1의 배경).** "관찰을 멈춘다(`stop_observing`)", "실행 조작이 남아 있으면 모두 끝난 뒤 닫는다", "RESULT 요청은 기다리지 않는다"가 직렬 큐(21.5절) 위에서는 함께 성립하기 어렵다. 관찰 멈춤도 실행 조작이고 RESULT 읽기 뒤에 줄을 서기 때문이다. 그래서 관찰 중인 job이 있으면 관찰 멈춤의 반영을 기다리는 동안 RESULT 읽기도 함께 기다리게 된다(F1). 지시서는 이 상태를 정하지 않았다.

관찰(결함 아님)
1. **R2가 살아남았다.** 연결 상태 조건(`stop_run`)을 빼도, 끊기 응답을 잡아 둔 시험(`connection_prepare_and_disconnect_are_not_added_to_close_waits`)에서 창이 바로 닫힌다. 그래서 지금 시험으로는 이 조건이 관찰되는 차이를 만들지 않는다. 모델 쪽에서 왜 차이가 없는지(끊기 중 기록의 관찰 상태나 정지 조작의 차례)는 더 돌리지 않아 확인하지 않았다. 결정 6의 비대기는 시험이 직접 확인한다.
2. **R3가 살아남았다.** `before_stop`이 없으면 관찰 중·조작 없음 상태의 닫기가 로컬 관찰 멈춤의 게시 전에 닫힌다. 원격 요청 수는 같고(멈춤이 큐에 있는 동안 예약은 멈춘다), 시험은 "확인 없이 닫힘"과 요청 수만 보므로 차이가 드러나지 않는다. 닫는 시점만 다른 두 번째 보호다.
3. **R11이 살아남았다.** 거절 시험은 경로가 없는 길(`경로 제공 안 됨(제거 확인 안 됨)`)만 본다. 대화가 열린 작업공간을 가진 채 닫기가 거절되는 상태는 제품 backend로 닿는 길을 찾지 못했다(T117 관찰 1과 같은 판단).
4. **R15가 살아남았다.** 실행 조작이 남아 있을 때 대화 결과 대화를 먼저 띄워도, 확인 뒤 `ready`가 실행 쪽을 다시 보므로 닫힘은 실행이 끝난 뒤다. 바뀌는 것은 대화 상자의 순서뿐이고 지시서는 그 순서를 정하지 않았다.
5. **R16이 살아남았다.** `repeat_services_close`가 스스로 선택 대화가 떠 있으면 돌아간다(`close/services.rs` 176행). `request`의 조건은 두 번째 보호다.
6. 수용 기준 6의 시작 응답 대기 시험은 "조회 한 번" 갈래를 지난다(P4). "조회 없음" 갈래는 시험이 지나지 않지만 조회가 덜 나가는 쪽이라 fix-r2의 상한과 부딪히지 않는다.
7. fix-r2의 예외(시작 응답 대기 중 닫기에서 자동 조회 한 번)는 보고서와 README에 적혀 있다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 창: 아래 영역의 탭 전환, 좁은 하단·높은 DPI, 두 안내와 대역 표시의 실제 배치, 키보드 접근 | 시험 플랫폼만 썼다. 실행 파일을 띄우지 않았다. README의 10분 점검표가 사용자 확인 필요로 넘긴다 |
| 실제 OS 창 닫기(X)와 대화 상자, 앱 종료 뒤 실행 서비스의 협조적 정리 | gpui 시험 플랫폼의 `simulate_close`와 가짜 대화 상자 응답으로만 확인했다 |
| 실제 hilbench와 개발 대역: 시작·조회·취소·요약의 실제 응답, 보관 job의 다시 관찰(HC-097·168), 결과 불명·해소의 실제 흐름 | 이 PC에 hilbench가 없다. 대역도 띄우지 않았다. 메모리 Peer의 응답은 연동 검증이 아니다 |
| 실행 기록의 대역 출처 | 범위 밖(후속 후보) |
| R19(패널이 다른 실행 조작 서비스를 받는 변이)를 시험이 잡는지 | 시험 실행이 끝나지 않았고, 마감 지시로 다시 돌리지 않았다. 공유는 등록 시험이 같은 backend의 시작 수 1과 같은 기록 ID로 직접 확인한다 |

## gate 출력

시험 병합 트리(main b1b5778 위)에서 main의 gate 사본을 돌렸다. 로그는 review worktree의 `target\t122-r2-gate.log`다. 머리, 이 작업의 시험, 끝부분이다.

```text
[gate] START inputs
> git merge-base --is-ancestor b39fb308872f65cc5b106450ff63cba813e441ac HEAD
> git merge-base --is-ancestor b1b5778c75a98c2892a19fb742404d3682c62bd1 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T122-assembly-5\brief.md; change-base=b1b5778c75a98c2892a19fb742404d3682c62bd1
...
     Running unittests src\main.rs (target\debug\deps\hbstudio-d78cf0b22ef57047.exe)
running 75 tests
test assembly_tests::conversations::runs::held_start_keeps_job_id_allows_at_most_one_query_then_never_queries_again ... ok
test assembly_tests::conversations::runs::held_query_closes_after_reply_without_another_query_cancel_or_disconnect ... ok
test assembly_tests::conversations::runs::pending_result_file_request_is_not_a_close_operation ... ok
test assembly_tests::conversations::runs::stopped_record_closes_without_a_new_request_or_confirmation ... ok
test assembly_tests::conversations::runs::run_registration_shares_connection_and_control_and_retains_hidden_records ... ok
test assembly_tests::conversations::runs::run_wait_prompt_defaults_to_wait_and_lost_response_keeps_the_window ... ok
test assembly_tests::conversations::runs::connection_prepare_and_disconnect_are_not_added_to_close_waits ... ok
test assembly_tests::conversations::runs::repeated_run_close_keeps_one_prompt_and_wait_or_leave_never_resends ... ok
test assembly_tests::conversations::runs::document_cancel_and_save_failure_leave_run_observation_untouched ... ok
test assembly_tests::conversations::runs::conversation_and_run_wait_together_and_one_leave_choice_abandons_both ... ok
...
test result: ok. 75 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 19.66s
     Running tests\region_focus.rs (target\debug\deps\region_focus-626a8b876d61b9e0.exe)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
...
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 25 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-3\Cargo.toml --metadata-path D:\hbstudio-wt\review-3\target\gate-dependencies-76f32d52d3914fca9d125aa84cf95ea2.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`, `gate exit 0 seconds 349.2`.
