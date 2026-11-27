# AIC-P 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-P | status: blocked
- branch: pkg/AIC-P | commit: 0bfa3cdae2f1c8e3b905022d69e63e0cf342e7b5 | gate: FAIL

## 변경 요약

없음. 지시와 필독 문서를 읽은 뒤, 구현 전에 표면을 훑다가 범위 밖을 고쳐야 하는 막힘 둘(B1, B2)을 찾아 멈췄다. 근거는 AGENTS 7절의 "범위 밖을 고쳐야 하면 멈추고 보고한다"이다. 작업 트리는 base(`0bfa3cda`) 그대로이고 커밋은 없다.

### B1. 조립이 `performed`의 답을 지을 수 없다

- 수행한 조작의 답은 `Outcome::Performed { card, approval, facts: hbs_wire::RawJson }`이다. `facts`는 `hbs_wire::operate`의 사실 짓기(`Facts`, `performed`, 입력 타입들)로만 지을 수 있다(계약 59의 10절, AIC-W).
- 정책상 `hbstudio`가 의존할 수 있는 것은 `@pure_data, @model, @ui`뿐이다. 이 규칙은 dev를 포함한 모든 의존 종류에 걸린다(`tools/policy/layers.json`의 `crates.hbstudio`와 `about`). `hbs_wire`는 io 계층이라 조립도 그 시험도 닿지 못한다.
- `hbs_assist::operate`가 다시 내보내는 것은 다음뿐이다: `Approval, Grade, Operation, Outcome, Refusal, Words`, 인자 타입, 표(`OPERATIONS`, `OperationSpec`, `spec_named`). `Facts`, `performed`, 사실의 입력 타입, `RawJson`은 없다.
- 그래서 `performed` 답을 하나도 지을 수 없다. 조회, 바꿈, 실행, 벤치, 안전 쪽이 모두 그렇다. 수용 기준 1~8이 모두 그 답의 바이트를 본다(`get_state`, `save_document`, `start_simulation`, `start_bench_run`의 `arming`, `new_project`, `import_test`, `stop_run`).
- 고치려면 `crates/hbs_assist/src/operate.rs`에 `pub use`를 더해야 한다. 그것은 `hbs_assist.md` 「AI 조작」 표면을 바꾸는 계약 변경이다. 그 파일은 범위 밖이다: 범위에 든 `hbs_assist` 파일은 `src/peer.rs`뿐이다. 다시 내보내기를 `peer.rs` 같은 다른 파일에 두지도 않았다. 같은 계약 변경을 다른 자리에서 하는 것이기 때문이다.

### B2. 조립이 `RunChoices::started_by`의 값을 지을 수 없다

- 조작이 시작하는 실행은 `RunChoices { started_by: Some(StartedBy::Agent { agent, approval }), .. }`로 준다(판단 5의 AIC-R). 이 값의 타입 `StartedBy`, `AgentName`, `AgentApproval`은 `hbs_record::started_by`에 있다.
- 조립과 범위의 뷰 크레이트는 `hbs_record`에 의존하지 않는다(`hbstudio`, `hbs_view_run`, `hbs_view_bench`, `hbs_view_dut`).
- 다른 길도 없다. `hbs_runs`와 `hbs_assist`는 그 타입을 다시 내보내지 않고, 그 값을 돌려주는 생성 함수도 없다. `Approval::of_record()`는 `AgentApproval`만 준다.
- 정책은 `hbstudio`가 `hbs_record`에 의존하는 것을 허용한다(`@pure_data`). 그러나 걸리는 것이 둘이다.
  - 필요한 것은 보통 의존이다. 범위는 `protected crates/hbstudio/Cargo.toml`을 "시험의 dev 의존이 필요할 때만" 준다.
  - `Cargo.lock`의 `hbstudio` 항목(`dependencies` 목록)이 바뀐다. `Cargo.lock`은 범위에 없다.

## 수용 기준별 근거

없음. 구현하지 않았다.

## 설계 결정과 이유

없음.

## gate 출력

돌리지 않았다. 바뀐 파일이 없다.

## 계약과 다른 점, 남은 것

- 수용 기준 1~13은 모두 남았다. 판단 5가 넘긴 일(AIC-S, AIC-W, AIC-V, AIC-R, AIC-M2, AIC-A의 것)도 남았다.
- 읽으며 본 것이다. 이어 할 때 쓰며, 막힘은 아니다.
  - `ConversationPlaces`는 공개 구조체이고 `crates/hbstudio/src/inputs.rs`의 소스 안 시험이 그것을 구조체 식으로 짓는다. 필드를 더하는 것은 범위 안이다.
  - 시험은 실제 `hbs_control_mcp.exe`를 쓸 수 있다. `layers.json`의 `testBins`에서 `hbstudio` 항목이 `hbs_control_mcp`를 짓는다. 모델은 `Link::ready`로 시험의 채널을 받을 수 있다(AIC-A의 `crates/hbstudio/tests/aic_a/mod.rs`).
  - 사람 쪽 표면은 모두 조립이 닿는 크레이트에 있다:
    - 최근 폴더: `Assembly::recent_folders`
    - 예제: `create_welcome_example`
    - 시작 판단: `Station::can_attempt_launch`
    - 안전 상태로: `BenchSnapshot::make_safe_unavailable`
    - 디버그: `RunView::debug_action`
    - 실행과 기록: `Runs::{read_history, open_record, export_record, start_with}`
    - 판정별 수: `verdict_counts_in`
    - 사람의 줄: `PersonWait::left`
    - 계획 글: `hbs_plan::render`

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **B1.** 다음 가운데 하나를 정해 달라.
   - (a) 계약 변경을 허락한다: `hbs_assist::operate`가 `hbs_wire::operate`의 사실 짓기를 그대로 다시 내보낸다. `pub use`뿐이고, AIC-V 판정 R2와 같은 꼴이다.
     - 내보낼 이름: `performed`, `Facts`, 입력 타입 마흔여섯(`Arming, Basis, BenchFact, BenchState, BenchesFacts, CapabilityLevel, Choice, DeviceFact, DiagnosticFact, DiagnosticScope, DiagnosticsFacts, DocumentState, EndState, Evidence, Fact, Frame, Freshness, Halt, PackFact, PackPlace, PacksFacts, PersonLineKind, PersonQuestion, PlanFacts, PreflightProblem, ProfileFact, ProfilesFacts, RecordEntry, RecordFacts, RecordTest, RecordsFacts, RunFacts, RunSelection, RunStarted, SafeVia, Severity, StateFacts, TestEntry, TestFile, TestFileTests, TestsFacts, Text, TimeLeft, Unreadable, VerdictCount, Word`).
     - `performed`의 오류 `hbs_wire::operate::OperateError`는 `hbs_assist::operate::OperateError`와 이름이 겹친다. 조립은 `LineTooLong`을 가려야 하므로 다른 이름으로 내보내야 한다(예: `FactsError`).
     - 범위에 `path crates/hbs_assist/src/operate.rs`를 더한다.
   - (b) 정책을 바꿔 `hbstudio`가 `hbs_wire`에 의존하게 한다(`tools/policy/layers.json`, `Cargo.lock`). 조립은 타입만 쓰고 전송 필드 이름은 쓰지 않으므로 규칙 5는 그대로다. 다만 앞 판정과 같은 꼴은 (a)다.
2. **B2.** 다음 가운데 하나를 정해 달라.
   - (a) B1의 (a)와 함께 `hbs_assist::operate`가 `hbs_record::started_by::{StartedBy, AgentName, AgentApproval}`도 다시 내보낸다.
   - (b) `hbstudio`의 보통 의존에 `hbs_record`를 더한다. 그러려면 범위에 그 뜻의 `protected crates/hbstudio/Cargo.toml`과 `protected Cargo.lock`이 든다.
3. **질문 Q1: 수용 기준 6의 "대화 폴더로 가는 연결점(시험이 scratch 폴더 안에 만든다)".**
   - 연결점은 Win32 `DeviceIoControl(FSCTL_SET_REPARSE_POINT)`로만 만든다(`crates/hbs_agent/src/filesystem/ownership_tests.rs`가 그렇게 만든다). std의 `junction_point`는 이 툴체인에서 안정되지 않았다(`crates/hbs_workspace/tests/surface/contract27/probes.rs`의 주석).
   - `hbstudio`에는 `windows` 의존이 없고, dev 의존으로 더해도 `Cargo.lock`이 바뀐다.
   - 다음 가운데 하나를 정해 달라.
     - (a) 디렉터리 심볼릭 링크(`std::os::windows::fs::symlink_dir`)로 대신한다.
       - 이 PC에서 된다. `hbs_files` `tests/install`과 `hbs_run_store` `tests/cleanup`이 그것을 unwrap으로 쓰고 gate가 통과한다.
       - 최종 경로 견줌(`std::fs::canonicalize`, 곧 `GetFinalPathNameByHandleW`)은 링크와 연결점을 같은 길로 푼다.
     - (b) `windows` dev 의존(기능 Win32_Foundation, Win32_System_IO)과 `protected Cargo.lock`을 범위에 더한다.
4. **질문 Q2: `performed`가 `LineTooLong`일 때의 답.**
   - 줄일 목록이 없는 사실이 두 줄의 한도를 넘는 경우다. 예: 큰 파일의 `get_plan`(`plan` 글), `list_packs`, `list_profiles`, `list_benches`.
   - 계약 59의 7절 「크기」는 "그 결과를 쓰지 않는다"고만 적는다. 그래도 카드는 끝나야 하고 답도 있어야 한다.
   - `could_not_perform`과 그 이유 글(두 언어. `ux.md` 3절에 없는 글)을 쓸지, 다른 결과를 쓸지 정해 달라.
5. **이어 하기.** 계약 59, ADR 0045, 손 기준 열여덟, 앞 꾸러미 보고와 판정을 이미 읽었다. 이 에이전트를 SendMessage로 이어 쓰면 다시 읽지 않고 곧바로 구현에 들어간다.
   - 이 꾸러미는 크다. 동작 서른다섯의 같은 길, 사람의 창 넷, 뷰 크레이트 셋, 경로 규칙, 실제 서버를 쓰는 앱 시험이 모두 든다.
   - 범위를 넓힐 때 나눌지는 리드가 정한다.

REPORT AIC-P 0bfa3cdae2f1c8e3b905022d69e63e0cf342e7b5 gate=FAIL
