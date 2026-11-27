# AIC-P 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-P | status: blocked
- branch: pkg/AIC-P | commit: 7198dcbbe9aea9f3a2c408058cc56d3b1a9a488d | gate: PASS

## 변경 요약

### 판정 번호마다 한 일

- **P1 (사실 짓기의 다시 내보내기). 고침.**
  - `crates/hbs_assist/src/operate.rs`에 `pub use`만 더했다. `hbs_wire::operate`의 `performed`, `Facts`, 사실의 입력 타입 전부이고, `OperateError`는 `FactsError`라는 이름으로 내보낸다.
  - 새 타입, 새 본문, `layers.json` 변경은 없다.
  - `docs/interfaces/hbs_assist.md`의 「다시 내보내는 것」과 계약 59의 10절에 같은 말로 적었다.
- **P2 (시작한 쪽의 타입). 고침.**
  - 같은 파일이 `hbs_wire::control`의 `StartedBy`, `AgentName`, `AgentApproval`을 다시 내보낸다.
  - `Cargo.toml`과 `Cargo.lock`은 바뀌지 않았다.
  - 조작이 시작하는 실행은 `RunChoices { started_by: Some(StartedBy::Agent { .. }) }`로 `start_with`에 간다.
- **P3 (연결점의 시험). 고침.**
  - `aic_p::paths`가 `std::os::windows::fs::symlink_dir`로 프로젝트 안의 `linked`에서 대화 폴더로 가는 링크를 만든다.
  - 링크를 만들지 못하면 원인(심볼릭 링크 권한이나 개발자 모드)과 OS 오류를 담아 `panic!`한다. 건너뛰지 않는다.
  - 연결점(junction) 자체는 시험하지 않았다(아래 「남은 것」).
- **P4 (줄 한도). 고침.**
  - `finish_facts`가 `FactsError::LineTooLong { bytes }`를 받으면 카드를 `CouldNotPerform`으로 끝낸다. 이유는 `결과가 줄 한도를 넘음 ({n}바이트)` / `The result exceeds the line bound ({n} bytes)`다.
  - 계약 59의 7절 「크기」에 적었다.
  - 근거: 바꿈·실행·벤치·안전 쪽의 사실은 받은 인자, 닫힌 철자, 낱말, 수 몇 개다. 크기는 인자로 정해지고, 인자는 `MCP_LINE_BYTES`(256 KiB) 안의 줄로 왔다.
  - 따라서 이 갈래에 닿는 것은 인자 자체가 한도에 가까울 때뿐이다. 예를 들어 답의 글 안에서 두 번 이스케이프되는 역슬래시가 많은 긴 절대 경로다. 그때도 같은 `could_not_perform`이다.
  - 처음 쓴 "닿지 않는다"는 이 경우를 놓쳐서 계약 문장을 바로잡았다.
  - `ux.md`의 자리는 문서 꾸러미의 몫이다. 이 갈래를 일으키는 조립 시험은 없다.
- **P5 (나눔).**
  - 지시 전체를 이 회차에서 구현하려 했다.
  - 표면이 없어 지을 수 없는 사실이 남았다(아래 표). 그 조작은 `수행하지 못함(이 판에서 지을 수 없는 사실: {멤버})`로 끝난다.
  - 시험하지 못한 기준도 남았다.
  - 그래서 status는 `blocked`이고, 하던 것은 모두 커밋했다.

### 지시의 구현

- **대화와 통로.**
  - `ConversationPlaces`에 `operate_executable`(엔진 곁의 `hbs_control_mcp.exe`)을 더했다.
  - `open_chat`은 `Peer::start_with_control`과 `attach_operations`를 쓴다.
  - 쓰이지 않게 된 `Peer::start`와 `begin`은 지웠다.
- **사건 받기**(`assembly_operate.rs`의 `operate_events`).
  - 받는 사건: 모델의 `Check`/`Perform`/`Ended`, 문서, 실행, 스테이션, 실행 패널의 사건.
  - 설정 스냅샷마다 설정 11을 모델에 준다.
  - `Check`의 차례:
    1. 배경에서 4.4의 경로 검사를 한다(`assembly_operate_paths.rs`, 가장 가까운 있는 조상을 canonicalize한 최종 경로를 견준다).
    2. 동작 서른다섯마다 `operation_available`이 사람의 명령의 판단 함수를 부른다.
    3. 인자 상태를 본다(`argument_state`).
    4. `card_available`, 또는 `finish_operation(Unavailable)`이다.
- **판단의 나눔.** 사람의 명령도 아래 함수를 부른다.
  - `assembly_register::folder_availability`: `FILE_FINDER`, `PICK_DUT`, `PICK_BENCH` 갈래가 쓴다.
  - `example_reason`, `new_test_reason`, `choose_target`, `open_document_request`, `discover_for_operation`, `operate_bench_action`.
  - `hbs_view_run`의 `RunPanel::start_reason`/`stop_reason`: `show`와 버튼이 쓴다.
- **조회**(`assembly_operate_look.rs`).
  - `get_state`, `get_run`, `list_records`는 화면의 스냅샷으로 짓는다.
  - `get_run`의 `position`은 실행 패널의 프레임 전부다. 지을 수 없는 프레임이나 기록 행이 있으면 목록에서 빼지 않고 지을 수 없는 사실로 끝난다.
- **바꿈**(`assembly_operate_act.rs`).
  - 다루는 동작: `open_folder`, `new_project`, `open_example`, `open_document`, `new_test`, `save_document`, `import_test`, `export_test`, `export_record`, `set_setting`, `choose_dut`, `choose_bench`, `choose_target`.
  - `new_project`: 마법사를 1단계 칸 셋으로 열고 `card_waits(Wizard)`로 둔다.
  - `import_test`: 사람의 가져오기와 같이 변환한 뒤 `propose_new_file`을 부르고 파일을 쓰지 않는다.
  - `export_test`: 대상이 있으면 `대상이 이미 있음`이다.
  - `set_setting`: AIC-S의 차례대로다.
- **실행·벤치**(`assembly_operate_run.rs`).
  - 다루는 동작: `start_simulation`, `start_bench_run`, `stop_run`, `pause_run`, `debug_control`, `make_safe`, `bench_connect`, `bench_close`, `bench_discover`.
  - 시작은 `RunPanel::start_for_operation` → `Launch::start_operation`으로 간다. 사람의 [시작]과 같은 길이다.
  - `start_bench_run`은 무장되지 않았으면 무장 대화상자, 무장되었으면 벤치 실행 확인이다(`card_waits`, `card_resumes`).
  - `stop_run`은 패널의 첫 정지다.
  - `pause_run`과 `debug_control`은 사람의 디버그 키 처리(`stage5_command`)를 이 갱신 뒤(`cx.defer`)에 부른다.
- **사람의 창과 화면.**
  - `hbs_view_bench::BenchRunConfirmation`: 행 다섯, 첫 초점과 Escape는 [취소], 무장되지 않으면 [시작]이 꺼진다.
  - 벤치, 프로필, 에이전트 가운데 모르는 것이 있으면 창을 띄우지 않고 수행하지 못함으로 끝난다.
  - `hbs_view_dut::NewProjectWizard::fill_names`.
  - 실행 전 확인은 `Launch`의 검토를 패널에 띄운다(`OperationStep`).
  - 실행 패널에 `시작 · AI 에이전트 · {에이전트} · {승인}` 행을 더했다.
  - `hbs_view_run`의 `File not in the project`를 `StatusWord::NoSuchFileInTheProject`로 바꿨다.
- **이유 글.** 모두 짝 형식(`phrase`, `render(|lang| ui_format!(..))`, `spoken`)으로 짓는다. 한쪽 언어만 있는 글이나 한국어를 기본으로 고르는 곳이 없다(`surface::one_language`가 본다).
- **문서.** `hbstudio.md`, `hbs_view_run.md`, `hbs_view_bench.md`, `hbs_view_dut.md`의 「AI 조작」 절, `hbs_assist.md`, 계약 59(상태 줄, 7절, 9절의 AIC-M2와 AIC-P 시험 목록, 10절).
- **시험의 손 데이터.** 시험이 스스로 쓰는 줄과 재생 대본은 `.rs` 밖에 둔다(`tests/aic_p/lines.txt`, `allowed.script`, `held-run.script`, `without-approval.script`). 전송 필드 이름이 hbs_wire 밖의 문자열에 없다.

## 수용 기준별 근거

시험 환경은 창 없는 앱이다. 에이전트 몫은 시험이 맡고, 조작 서버는 시험이 띄운 실제 `hbs_control_mcp.exe`, 엔진은 설치본이나 `hbs-peer.exe` 재생 상대다.

| 기준 | 상태 | 근거 |
|---|---|---|
| 1 ACC-7.9 | 충족 | `look::the_state_is_what_the_screen_shows`(악수, 도구 목록, `get_state`의 손 바이트). `paths`의 `다른 실행이 진행 중임`이 `unavailable.operate`의 답과 번호 밖에서 같다. 쓸 수 없는 카드는 승인을 묻지 않는다. |
| 2 ACC-7.10 | 일부 | 충족: `runs::an_allowed_run_starts_on_the_panels_path_and_says_who_started_it`(허용 전에 엔진에 아무것도 가지 않음, 시작 줄이 `agent-start.transcript`의 것). `cards::the_persons_answers_and_revoke_reach_the_model`(refused는 바이트와 수정 시각 그대로, kind-allowed와 패널의 [거두기]). `cards::a_withdrawn_call_ends_its_waiting_card`. `cards::closing_the_conversation_refuses_its_card_and_closes_the_channel`. 남음: withdrawn의 둘째 카드(수행 중 철회). |
| 3 ACC-7.11 | 일부 | 표를 훑는 `operate::tests::no_operation_is_a_persons_answer`. `hbs_view_bench`의 `the_confirmation_shows_the_run_and_gives_only_the_persons_presses`. 앱의 bench-arming과 bench-armed 흐름은 시험하지 않았다. |
| 4 ACC-7.12 | 일부 | `runs::without_approval_the_run_proceeds_and_the_stop_is_the_first`(기다리지 않음, 시작 줄의 `without_approval`, 첫 정지). 전원 넣는 줄이 있을 때의 실행 전 확인은 시험하지 않았다. |
| 5 ACC-7.13 | 일부 | `cards::a_cancelled_turn_refuses_its_operations`. 사람의 동시 시작과 벤치 실행 확인 중의 턴 취소는 시험하지 않았다. |
| 6 ACC-7.15 | 충족(연결점 자체는 아님) | `paths::unavailable_operations_say_the_reason_of_their_command_and_of_their_paths`: 대화 폴더 안의 절대 경로, 링크를 거친 경로, 최근 폴더가 아닌 폴더, `..`, 있는 대상 위의 내보내기(바이트 그대로), import-proposal(제안, 파일 없음, 그 경로의 실행은 `프로젝트에 없는 파일`). 수락 뒤의 새 쓰기는 `aic_a`가 본다. |
| 7 ACC-7.16 | 일부 | `wizard::the_wizard_opens_with_its_first_fields_and_its_close_does_not_perform`(1단계, 칸 셋, 닫으면 `마법사를 닫음`, 아무것도 만들지 않음). 만든 뒤의 `수행함`과 `bench_discover`의 수는 시험하지 않았다. |
| 8 같은 판단 | 일부 | `hbs_view_run`의 `the_start_and_stop_judgments_are_the_buttons`. `paths`가 패널의 이유를 본다. `every_path_argument_is_checked_with_its_kind`. 동작마다 한 사례와, `open_folder`, `open_document`, `choose_dut`, `list_records`, `get_run`의 화면 확인은 하지 않았다. |
| 9 gate | 핵심 PASS | 아래. 전체 gate는 주도 세션 몫이다. |
| 10 판단 5 | 일부 | 한 것: AIC-V의 답과 거두기 가름(cards), 영어 글, AIC-R의 행(runs), AIC-A의 `start_with_control`과 `Peer::start` 지움, `aic_a`의 새 흐름. 남음: AIC-S의 상태 표시줄 시험, AIC-V의 그려진 `수행함` 카드 앱 시험. |
| 11 변이 | 충족 | 아래 표. |
| 12 | 충족 | 실제 에이전트, 장비, GUI 없음. `%LOCALAPPDATA%`에 쓰지 않음. |
| 13 | 충족 | scans에서 `NotInThisStage found 0 time(s)`. |

새 시험과 각 시험이 잡는 변이:

- **`aic_p::look::the_state_is_what_the_screen_shows`**: 화면과 다른 상태에서 지은 사실(빠진 탭, 이중 확장자 이름), 승인을 기다리는 조회 카드.
- **`aic_p::paths::unavailable_operations_say_the_reason_of_their_command_and_of_their_paths`**:
  - 최종 경로 대신 쓴 그대로 견준 경로, 빠진 최근 폴더 검사, 프로젝트로 받아들인 `..`
  - 덮는 내보내기, 쓰는 가져오기, 패널과 다른 시작 판단
- **`aic_p::runs::an_allowed_run_starts_on_the_panels_path_and_says_who_started_it`**: 허용 전의 시작, 답이 거두기로 감, 시작한 쪽이 없는 시작, 패널에 행 없음.
- **`aic_p::runs::without_approval_the_run_proceeds_and_the_stop_is_the_first`**: 모델에 가지 않은 설정 11, 다른 승인을 실은 시작, 첫 정지가 아닌 정지.
- **`aic_p::cards::the_persons_answers_and_revoke_reach_the_model`**: 거부했는데 저장함, 쓰이지 않거나 거둔 뒤에도 남은 늘 허용, 답과 거두기가 바뀜.
- **`aic_p::cards::a_cancelled_turn_refuses_its_operations`**: 취소 뒤에도 기다리는 카드, 취소한 턴의 조회가 수행됨, 턴 밖의 조작.
- **`aic_p::cards::a_withdrawn_call_ends_its_waiting_card`**: 철회 뒤에도 기다리는 카드, 철회 뒤의 시작, 철회한 호출에 쓴 답.
- **`aic_p::cards::closing_the_conversation_refuses_its_card_and_closes_the_channel`**: 닫은 뒤에도 기다리는 카드, 열린 채 남은 파이프, 거부가 아닌 답.
- **`aic_p::wizard::the_wizard_opens_with_its_first_fields_and_its_close_does_not_perform`**: 다른 단계나 다른 값으로 연 마법사, 기다리지 않는 카드, 닫기를 만듦으로 받음.
- **`aic_p::a_mask_stands_for_one_string`, `a_digest_is_a_run_of_64_hex_digits`, `the_renumbered_lines_are_the_references`**: 숫자나 줄 끝을 삼키는 가림, 64자리가 아닌 hex를 가림, 기준과 어긋난 손 줄.
- **`hbs_view_bench`의 `the_confirmation_shows_the_run_and_gives_only_the_persons_presses`**: 빠진 행이나 다른 언어의 행, 무장되지 않은 벤치에서 받은 시작, [시작]에 간 첫 초점.
- **`hbs_view_run`의 `the_start_and_stop_judgments_are_the_buttons`**: 버튼과 다른 시작·정지 판단.
- **조립 소스 안의 시험**(`no_operation_is_a_persons_answer`, `every_path_argument_is_checked_with_its_kind`, `operate::paths::tests`, `operate::look::tests`): 사람만인 동작의 도구, 검사에서 빠진 경로 인자나 다른 종류로 검사한 경로 인자, 최종 경로와 프로젝트 경로 규칙의 오류, 사실의 이름 짓기.

## 설계 결정과 이유

- **경로 검사.** 최종 경로를 위해 디스크를 읽으므로 배경에서 한다. 그 뒤의 판단은 전경에서 같은 스냅샷으로 한다. 그 사이의 변화는 수행에서 다시 본다(시작은 패널의 `start_reason`).
- **디버그 키.** `pause_run`과 `debug_control`은 창과 조립을 같이 빌려야 하므로 `cx.defer` 뒤에 사람의 키 처리를 부른다.
- **시험의 손 줄.** 번호를 바꾼 기준 줄과 scratch 경로를 넣는 줄은 `lines.txt`에 있다. `the_renumbered_lines_are_the_references`가 그것이 기준과 숫자 밖에서 같음을 본다.
- **엔진이 받은 시작 줄.** 64자리 hex는 양쪽 모두 `*`로 가려 견준다. scratch 파일의 다이제스트는 손 기준의 것이 아니기 때문이다.
- **시험의 악수.** MCP의 차례(`initialize`, 그 답, 그다음 `notifications/initialized`)를 지킨다. 서버는 인사의 답 전에 온 `initialize`의 답을 미루고, 그 사이에 온 `initialized` 알림은 버린다(AIC-M의 서버 동작). 그래서 둘을 한꺼번에 보내면 부하가 있을 때 `initialize_incomplete`가 난다. MCP를 따르는 에이전트에는 해당이 없다.
- **시험의 끝.** 서버의 입력을 닫고 그 트리가 끝나기를 기다린다(`Started::finish`). 엔진 사본이 돈 시험은 scratch 폴더를 감독기의 회수에 남긴다(`leave`).

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1737 file(s) from 55 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 484 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

### 지을 수 없는 사실 (막힘)

아래 조작은 판단과 인자 검사를 지난 뒤 `수행하지 못함(이 판에서 지을 수 없는 사실: {멤버})` / `Facts this version cannot give: {member}`로 끝난다. 조립이 닿는 표면(`@pure_data, @model, @ui`와 범위의 뷰)에 그 값이 없다. 0이나 빈 목록으로 채우지 않았다.

| 조작 | 없는 멤버 | 필요한 표면 |
|---|---|---|
| `list_tests` | `files[].tests[].line` | 테스트 줄(`hbs_workspace`) |
| `list_profiles` | `profiles[].extends` | 프로필 상속 |
| `list_benches` | `benches[].devices` | 벤치의 장비 목록(가림 안의 것) |
| `list_packs` | `packs[].levels` | 능력별 검증 수준 |
| `get_diagnostics` | `diagnostics` | 진단의 사실 |
| `get_plan` | `plan` | 계획 글과 선택 |
| `get_record` | `record` | 기록 하나의 결과(비동기 `open_record`)를 카드에 잇는 것 |
| `export_record` | `record results` | 위와 같음. 대상 검사(`대상이 이미 있음`)까지만 한다. 기록 값이 없어 가용성도 `ResultsView::export_reason(Some(&record))`를 쓰지 못한다. |
| `bench_preflight` | `problems` | 사전 점검 문제 목록 |
| `set_breakpoint` | `state` | 인자(파일, 줄)로 중단점을 두는 것 |
| `replay_plan` | `freshness` | 재생의 신선도 |
| `get_run`(기록 없는 AI 실행) | `run.started_by` | `StartedByRecord`의 다시 내보내기 |

계약 질문:
- `get_state`의 `documents`는 프로젝트 밖 경로의 탭을 뺀다. 3절의 "프로젝트 밖의 절대 경로를 싣지 않는다"를 그렇게 읽었다.
- `get_run`의 `verdicts[].verdict`는 `spelling: None`이다. 판정의 철자를 주는 표면이 없다.

### 시험하지 못한 것

- **기준 3.** 앱의 `bench-arming`과 `bench-armed` 흐름이다. 코드는 있다. 시험하려면 벤치 세션의 재생 대본이 필요하다.
- **기준 4·5·7.** 4의 실행 전 확인, 5의 사람의 동시 시작과 벤치 실행 확인 중의 턴 취소, 7의 만든 뒤 `수행함`과 `bench_discover`의 수.
- **기준 8.** 동작마다 한 사례와 다섯 화면 확인.
- **withdrawn의 둘째 카드.** 앱이 저장을 먼저 끝내므로 앱에서는 차례를 정할 수 없다. 모델의 `operate::tests`가 본다.
- **판단 5.** AIC-S의 상태 표시줄 시험, AIC-V의 그려진 `수행함` 카드.
- **P3과 P4.** P3의 연결점 자체, P4의 `LineTooLong` 조립 시험.
- **그 밖의 앱 흐름.** `pause_run`/`debug_control`. 카드가 끝날 때 진행 중이던 시작, `choose_dut`의 배선 떠남 창, 사람의 연결 검토를 기다리는 `bench_connect`.

### 문서 꾸러미에 넘길 새 낱말(이유 자리)

- 경로와 대상: `대상이 이미 있음 {target}`, `파일이 이미 있음 {path}`, `폴더 없음 {path}`, `저장 안 된 편집 {path}`, `태그 이름이 아님 {tag}`, `프로젝트에 없는 DUT 프로필 {name}`, `프로젝트에 없는 벤치 파일 {name}`, `레지스트리에 없는 전송 {driver} · {transport}`
- 사실과 크기: `이 판에서 지을 수 없는 사실: {member}`, `결과가 줄 한도를 넘음 ({n}바이트)`, `머리를 읽지 못함`, `기다림을 재지 않음`, `이름 알 수 없음`
- 사람의 창: `마법사를 닫음`, `마법사를 열지 못함`, `무장 확인 취소`, `무장 대화상자를 열지 못함`, `벤치 실행 확인 취소`, `실행 전 확인 취소`
- 고름: `대상을 고르지 않음`, `DUT 프로필을 고르지 않음`, `고른 DUT 프로필이 작업공간의 것이 아님`, `시뮬레이션 전에 벤치 연결을 닫아야 함`, `실행의 벤치, DUT 프로필 또는 에이전트를 모름`
- 그 밖: `창 없음`, `명령 없음`, `변환한 글이 UTF-8이 아님 ({n}바이트까지 유효)`
- 벤치 실행 확인의 행: `벤치 · {bench} · {state}`, `DUT 프로필 · {p}`, `테스트 파일 · {file} · {selection|모든 테스트}`, `디버그 · 켬|끔`, `에이전트 · {agent} · 조작 {card}`

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **지을 수 없는 사실의 표면.** 범위 밖 크레이트(`hbs_workspace`, `hbs_runs`, `hbs_station`, `hbs_plan`)에 공개 표면을 더하는 계약 변경으로 할지, 이 판에서 무엇으로 답할지 판정해 달라.
2. **`StartedByRecord`.** `hbs_runs`나 `hbs_assist`가 다시 내보낼지 정해 달라.
3. **벤치 세션 재생 대본.** 기준 3과 5의 앱 시험에 쓸 대본을 어느 꾸러미가 만들지 정해 달라.
4. **프로젝트 밖 탭.** `get_state`에서 그 탭을 다루는 방식을 판정해 달라.
5. **참고: 조작 서버의 버림.** 서버가 `initialize`의 답 전에 온 `notifications/initialized`를 버린다. 결함인지 판정이 필요하면 AIC-M 쪽이다.

REPORT AIC-P 7198dcbbe9aea9f3a2c408058cc56d3b1a9a488d gate=FAIL
