# AIC-F 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-F | status: blocked
- branch: pkg/AIC-F | commit: 164a8f6e77672724dfc99575aecee1c64f597c20 | gate: PASS

## 변경 요약

열두 사실 가운데 여섯을 사람의 화면이 지닌 같은 값으로 닫았다. 나머지 여섯은 화면이 그 값을 지니지 않아(판단 1) 짓지 않았다. 판단 5에 따라 그 까닭과 함께 막는다. 판정이 필요한 것은 「리드에게 요청」에 있다.

### 닫은 사실

| 조작 | 같은 값(화면) | 더한 표면 |
|---|---|---|
| `get_state`의 `documents_outside` | 셸의 탭 가운데 프로젝트 밖 파일의 수. 경로는 싣지 않는다 | `StateFacts::documents_outside: u64`(멤버 `documents` 바로 뒤) |
| `get_run`의 판정 철자 | 결과 패널의 판정별 수 `hbs_runs::VerdictCount::kind`의 `VerdictKind` 철자(`pass`, `no_verdict` 같은 것). 이유는 짝의 글에만 있다 | 없음(이미 공개) |
| `get_run`의 `halt` | 실행 패널의 디버그 띠(`debug_controls::frame`): 일시 정지, 중단점, 실패 또는 오류. 엔진이 줄 없이 알린 멈춤은 상태만이다. 모르는 상태는 띠처럼 `이 버전이 모르는 값 {철자}`다 | `Halt::line: Option<NonZeroU32>`(`null`) |
| `list_tests` | 탐색의 테스트 행. 그 원천은 테스트 색인(저장된 바이트, OD-30)이라 `basis`는 늘 `saved`다. 색인 전은 `찾는 중`, 읽지 못함은 탐색의 메모, 태그를 모르면 `태그를 읽지 못함` | `hbs_workspace::ProjectSnapshot::test_line(entry, test)`(색인이 이미 파싱한 `test` 줄의 번호를 지님. 내부 `Indexed`. `TestEntry`, `FileIndex`는 그대로). `TestEntry::tags: Fact<Vec<Text>>`(`{"unknown"}`) |
| `get_diagnostics` | 문제 패널. 파일이 있으면 열린 문서의 지금 판의 분석(패널의 `Input::group`과 같은 차례, 자리, 층 줄). 파일이 없으면 팔레트의 `문제: 프로젝트 검사`처럼 패널을 앞으로 하고 `ProblemsView::check_project`를 돌린 보고. `excerpt`는 그 범위의 원문(계약 41과 같은 글) | 없음 |
| `get_plan` | 열린 문서의 지금 판의 분석이 작업공간의 DUT로 지은 `DocumentAnalysis::plan`(단계 보기와 다이어그램의 원천)을 `hbs_plan::render`로 쓴 글(계약 41의 `plan`) | 없음 |
| `export_record` | 이력의 기록을 결과 보기처럼 읽는다(`Runs::read_record`). 그다음 결과 보기의 `export_reason(Some(&record))`, 그다음 `replace` 없는 `Runs::export_record`. 이력에 없는 id는 승인 전에 `기록 없음 {id}` | `hbs_runs::Runs::read_record`(`open_record`와 같은 읽기. `Opened`를 내지 않아 결과 보기를 바꾸지 않음) |
| `replay_plan` | 디버그 키의 계획 재생(조립의 `open_plan_replay`를 문서 id로 나눈 `open_plan_replay_of`. 사람의 길은 지금처럼 알림). `freshness`는 재생 띠(`RunPanel::replay().stale`)의 것 | 없음(조립 안) |

- 손 기준 `fixtures/s10/control/look.operate`의 `get_state` 답 줄 둘(`p<`, `a<`)에 `"documents_outside":0`을 손으로 더했다. 판단 3의 사실 타입 변경 때문이고, 그 밖의 바이트는 그대로다.
- 화면의 값에 사실이 실을 수 없는 값(빈 이름, 유니코드가 아닌 이름, 줄 0)이 있으면 `사실을 쓰지 못함: {멤버}`로 답한다. 이미 있던 코덱 거부의 글이다(`assembly_operate::unwritable`). 앞에서 `이 판에서 지을 수 없는 사실`을 쓰던 가장자리(턴 0, 이름의 글 없음 같은 것)를 모두 이것으로 바꿨다.

### 찾아 고친 결함 (AIC-P가 시험하지 못한 길)

- **`bench_connect`가 누르자마자 끝났다.**
  - 원인: 사람의 [연결]은 파일 읽기, 세션 열기, 사전 점검을 조립 안(`bench.inspection`)에서 한다. 그런데 카드는 스테이션의 `pending`만 봤다. 그래서 늘 곧바로 `수행하지 못함(연결 안 됨)`이었다.
  - 고침: 그 검사가 도는 동안(`inspection_running`) 카드는 기다린다.
  - 검사가 알림으로 끝나면(파일을 읽지 못함, 저장 안 됨, 세션이 끝남, 사전 점검이 낡음) 카드는 그 알림과 같은 글로 끝난다(`inspection_failed`).
  - 끝은 연결 검토가 열릴 때(`connection_review`)와 `bench_changed`의 끝에서 다시 판정한다. 스테이션 사건을 받는 구독의 차례에 기대지 않는다.
- **`bench_discover`가 세션이 오기 전에 끝났다.**
  - 원인: 세션이 없으면 탐색이 세션을 열고 기다리는데(`bench.discovery`), 카드는 곧바로 `결과 불명`으로 끝났다.
  - 고침: 그동안 기다린다(`discovery_waiting`). 세션이 오지 않으면 알림 `탐색의 엔진 세션이 끝남`과 같은 글로 끝난다(`discovery_failed`).

### 막은 사실 (화면에 그 값이 없음)

이 여섯은 `could_not_perform`의 `이 판에서 지을 수 없는 사실: {멤버}`로 답한다. 0이나 빈 목록으로 채우지 않았다.

| 조작 | 멤버 | 화면에 없는 까닭 |
|---|---|---|
| `get_record` | `tests[].id, tests[].evidence` | 결과 보기는 테스트 id를 보이지 않는다. 기록의 접기에 id가 없고, 입력 사본을 파싱하는 `hbs_record`의 `test_ids`(`pub(crate)`)는 CSV 내보내기만 쓴다. 증거 행은 한 언어의 합친 글(`hbs_view_results`의 비공개 `words::evidence`)이다. 계약이 바라는 `value`·`unit`(언어 없는 글)의 원천이 없다. 사실 타입은 `interval_ns`·`clock`을 반드시 요구하지만 기록에는 없을 수 있다. `ask` 줄의 증거(사람의 답)의 꼴도 정해지지 않았다 |
| `list_profiles` | `profiles[].extends` | 상태 표시줄의 DUT 고르기는 파일 이름뿐이다. 상속은 `hbs_files::read_profile_chain`(엔진과 실행 설정의 읽기)에만 있다 |
| `list_benches` | `benches[].devices` | 벤치 고르기는 파일 이름뿐이다. 벤치 파일의 장비에는 `driver`만 있고 `type` 칸이 없다. 드라이버가 구현하는 타입은 여럿일 수 있다 |
| `list_packs` | `packs[].levels` | 능력별 검증 수준은 레지스트리의 팩마다 있지 않다. 사람이 누른 「폴더 검사」의 엔진 보고(`PacksPanel`의 비공개 `report`)에만, 그 폴더 하나의 것만 있다 |
| `bench_preflight` | `problems` | 사전 점검의 관찰(`BenchObservation`)에도, 벤치 패널과 연결 검토에도 「문제」라는 갈래가 없다. 행은 증거, 장비, 통로뿐이다. `{kind, subject, text}`를 무엇으로 읽을지 계약이 정하지 않았다 |
| `set_breakpoint` | `state` | 낱말이 없는 상태가 셋이다. 제 줄에서 멈추는 중단점(`Here`)은 표식만 있다. 옮겨진 중단점의 `줄 n에서 멈춤`은 목록의 비공개 꼴이다. 지운 중단점에는 낱말이 없다. `중단점 축 낱말`로 쓸 값이 화면에 없다 |

### 그 밖

- 시험 `crates/hbstudio/tests/aic_f`(17개):
  - 손 줄은 `lines.txt`에 있다. 전송 필드 이름이 `.rs`의 문자열에 없다.
  - 손 재생 대본은 `review.script`, `close-refused.script`, `no-session.script`다.
- AIC-P 시험의 도우미:
  - `aic_p::operated_with`가 새 `operated_as(Setup)`를 부른다. 폴더를 열지 않는 앱, 팩 자리가 없는 앱을 위해서다. 그 밖의 동작은 그대로다.
  - `aic_p::bench::{connect, overlay}`, `aic_p::runs::journal`을 `pub(crate)`로 했다.
- 문서: `hbs_control_mcp.md`(상태 줄, 3.1의 `get_state`·`list_tests`·`get_run`·`get_plan`, 3.3의 `replay_plan`, 9절의 AIC-F 시험), `hbstudio.md`(「AI 조작의 조립」), `hbs_workspace.md`(`test_line`), `hbs_runs.md`(`read_record`), `hbs_wire.md`(사실 타입의 넓힘).

## 수용 기준별 근거

| 기준 | 상태 | 근거 |
|---|---|---|
| 1 열두 조작마다 화면과 같은 사실의 앱 시험 | 일부(여섯) | 닫은 여섯은 아래 시험이 같은 상태의 화면 값과 견준다. 막은 여섯은 시험이 없다(짓지 않았다) |
| 2 `documents_outside`, 판정 철자 | 충족 | `facts::the_tabs_outside_the_project_are_counted_not_named`, `facts::a_held_debug_run_gives_its_halt_and_its_verdicts_spelling`. `hbs_wire`의 `an_unknown_value_is_never_written_as_a_value` |
| 3 트리에 `이 판에서 지을 수 없는 사실`이 없음 | 미충족 | 막은 여섯이 쓴다(`assembly_operate_look.rs`의 `not_given`: look 4곳, run 2곳) |
| 4 같은 길의 시험 | 일부 | 아래 「기준 4」 |
| 5 AIC-P 수정 회차가 남긴 시험 | 충족 | `bench::a_connect_whose_files_cannot_be_read_ends_with_the_notices_words`, `a_cancelled_connection_review_ends_the_connect`, `a_refused_close_ends_with_the_stations_words`, `a_discovery_whose_session_does_not_start_ends_with_the_notices_words`, `facts::a_held_debug_run_gives_its_halt_and_its_verdicts_spelling`(`halt`), `same::an_unreadable_record_is_listed_with_its_reason` |
| 6 핵심 gate, 변이 | 충족 | 아래 |

### 기준 4

- **같은 상태의 같은 이유.**
  - 폴더 없음: `list_tests`↔`shell.finder.file`, `list_profiles`↔`pick_dut`, `list_benches`↔`pick_bench`, `get_diagnostics`↔`problems.check_project`.
  - 프로젝트, DUT 탭이 활성: `export_test`↔`test.export`, `debug_control`↔`shell.debug.step_over`, `make_safe`↔`bench.safe`.
  - 팩 자리 없음: `list_packs`↔`panel.packs`, `get_plan`↔`view.steps`.
  - 연결된 벤치: `bench_discover`↔`bench.discover`, `new_project`↔`project.new_project`, `open_example`↔`project.new_project`. 환영 쪽 예제에는 팔레트 명령이 없어, 같은 `welcome_busy` 판단을 쓰는 명령과 견줬다.
- **같은 상태의 같은 이유를 둘 수 없는 넷.** 근거:
  - `new_test`: 벤치가 연결되면 `파일: 새 테스트`는 쓸 수 있는 명령이고 먼저 사람에게 묻는다. 조작은 그 물음의 글로 쓸 수 없음이다. 팔레트가 거부하는 같은 상태가 없다.
  - `import_test`: 가져오기 명령은 폴더 없이도 쓸 수 있다(경로 창). 조작이 쓸 수 없는 것은 4.4의 경로 규칙 때문이다.
  - `set_breakpoint`: 조작의 판단은 분석이 있음이고, F9의 판단은 원문 테스트 탭이다. 판단이 다르다(「리드에게 요청」 3).
  - `replay_plan`: 조작의 판단은 분석이 있음이다. 디버그 키는 테스트 탭에서 쓸 수 있고, 연 뒤에 알림으로 거부한다. 판단이 다르다(같은 요청).
- **화면.** `same::a_saved_document_is_saved_on_the_screen`(`save_document` 뒤 문서가 더럽지 않고, 상태 표시줄의 `저장 안 됨`이 없어지고, 파일에 편집이 있음).
- **[확인하고 실행] 뒤 시작.** AIC-P 수정 회차의 `aic_p::runs::an_accepted_energizing_line_asks_before_the_run_even_without_approval`이 둘째 카드에서 본다(Tab, Enter 뒤 시작). 새로 두지 않았다.
- **수행 흐름.** `facts::a_held_debug_run_gives_its_halt_and_its_verdicts_spelling`(중단점에서 멈춘 실행의 `debug_control` 계속, `requested`, 실행 끝), `facts::a_running_debug_run_is_paused_as_f6_pauses_it`(사람의 답을 기다리는 디버그 실행의 `pause_run`, 승인 없음, `requested`, 그 뒤 첫 정지).
- **줄 한도.** `facts::the_plan_is_the_one_the_steps_view_derives`: 1만 2천 줄 테스트의 `get_plan`이 `수행하지 못함(결과가 줄 한도를 넘음 ({n}바이트))`이다.

### 새 시험과 각 시험이 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| `aic_f::facts::the_tabs_outside_the_project_are_counted_not_named` | 프로젝트 밖 탭을 세지 않고 뺌, 그 절대 경로를 사실로 실음 |
| `aic_f::facts::the_tests_are_the_explorers_rows_with_their_lines` | 0부터 센 줄이나 다른 테스트의 줄, 제목을 id로 줌, 모르는 태그를 빈 목록으로 씀, 고른 파일 밖의 파일이 남음, 프로필을 테스트 파일로 받음 |
| `aic_f::facts::the_diagnostics_are_the_problems_panels_rows` | 0부터 센 자리, 다른 문서나 지금 판이 아닌 분석의 행, 패널과 다른 범위·낡음, 돌리지 않은 프로젝트 검사 |
| `aic_f::facts::the_plan_is_the_one_the_steps_view_derives` | 다른 프로필이나 다른 판의 계획, 표준 계획 글이 아닌 글, 한도를 넘는 결과를 자르거나 답함 |
| `aic_f::facts::an_export_is_the_records_and_never_over_a_file` | 다른 기록이나 꼴의 내보내기, 파일을 덮는 내보내기, 없는 기록을 있는 것으로 받음 |
| `aic_f::facts::a_held_debug_run_gives_its_halt_and_its_verdicts_spelling` | 다른 상태나 줄의 멈춤, 띠가 보이는 멈춤을 `null`로 둠, 실행에 닿지 않는 계속, 철자 없는 판정 낱말 |
| `aic_f::facts::a_running_debug_run_is_paused_as_f6_pauses_it` | 승인을 기다리는 일시 정지, F6이 아닌 일시 정지 |
| `aic_f::facts::a_replay_opens_on_the_panel_with_its_freshness` | 열리지 않는 재생, 재생 띠와 다른 낡음 |
| `aic_f::same::without_a_folder_the_operations_give_their_commands_reasons`, `in_the_project_…`, `without_packs_…` | 명령과 다른 판단(다른 이유, 명령이 꺼졌는데 쓸 수 있음) |
| `aic_f::same::a_saved_document_is_saved_on_the_screen` | 수행했다고 답하고 탭은 저장 안 됨으로 둠 |
| `aic_f::same::an_unreadable_record_is_listed_with_its_reason` | 읽지 못한 기록을 쪽에서 뺌, 모르는 머리 값을 값으로 씀 |
| `aic_f::bench::a_connect_whose_files_cannot_be_read_ends_with_the_notices_words` | 요청하지 않은 연결을 끝없이 기다리는 카드, 읽기가 끝나기 전에 `연결 안 됨`으로 끝남(고치기 전의 동작) |
| `aic_f::bench::a_cancelled_connection_review_ends_the_connect` | 검토가 열리기 전에 끝남, 취소를 `연결 안 됨`으로 말함, 사람 없이 연결함 |
| `aic_f::bench::a_refused_close_ends_with_the_stations_words` | 거부된 닫기를 닫힘으로 답함, 오지 않을 닫기를 기다림, 연결된 벤치의 탐색·새 프로젝트·예제가 명령과 다른 판단 |
| `aic_f::bench::a_discovery_whose_session_does_not_start_ends_with_the_notices_words` | 세션이 여는 동안 `결과 불명`으로 끝남(고치기 전의 동작), 끝없이 기다림 |
| `hbs_wire` `operate::facts`의 세 시험(고침) | `documents_outside`를 빼거나 다른 자리에 씀, 줄 없는 멈춤의 `line`을 뺌, 모르는 태그를 목록으로 씀 |
| `hbs_workspace` `index::files::each_test_of_the_index_has_its_line` | 0부터 센 줄, 다른 테스트의 줄(파스의 줄 차례를 테스트 차례로 씀), 색인에 없는 테스트의 줄 |
| `hbs_workspace` `index::rebuild::a_saved_test_file_is_indexed_again`(고침) | 저장 뒤 다시 읽은 색인에 줄이 없음 |
| `hbs_runs` `results::a_record_read_for_its_caller_is_the_opened_one_and_emits_nothing` | 다르게 접는 읽기, `Opened`도 내는 읽기 |

## 설계 결정과 이유

- **`list_tests`의 `basis`.** 탐색의 테스트 행은 늘 저장된 바이트의 색인이다(OD-30. 편집 중이면 `저장된 내용 기준`). 그래서 `saved`만 쓴다. `document`로 쓰려면 탐색이 보이지 않는 분석의 개요를 따로 지어야 한다.
- **색인의 줄.** `TestEntry`에 필드를 더하면 공개 구조체의 꼴이 바뀐다(판단 2). 그래서 색인 표 안에 줄을 함께 지니고(`Indexed`) 접근자 하나만 더했다. 줄은 색인이 이미 하는 파싱의 `node.line`이고, 새 계산이 없다.
- **`get_diagnostics`의 원천.** 패널의 frame이 아니라 패널이 읽는 모델(문서의 분석, 프로젝트 검사의 보고)에서 패널의 차례와 꼴로 짓는다.
  - frame은 배경에서 늦게 만들어지고, 프로젝트 행에는 원문(`excerpt`)이 없다.
  - 층의 줄은 패널의 `layer_text`와 같은 글이다(`{층}: 쓸 수 없음({이유})`, `{층}: 찾는 중`. 벤치 층은 프로필 이름).
  - 프로젝트 범위의 `not_run`은 파일마다 `{path} · {층 줄}`이고, 읽지 못한 파일과 한도 밖의 파일 수도 패널의 글로 싣는다.
- **`get_plan`의 `profile`.** 다른 프로필의 계획은 화면에 없다. 그래서 작업공간의 것과 다르면 `start_simulation`과 같은 글로 쓸 수 없음이다.
- **`halt`의 모르는 상태.** 띠는 모르는 상태도 `이 버전이 모르는 값 {철자}`로 보인다. 빼거나 `null`로 하지 않고 그 낱말로 싣는다(2절의 2).
- **`export_record`의 읽기.** `open_record`를 쓰면 원하는 기록이 없는 결과 보기가 그 기록을 받는다(사람의 화면이 바뀐다). 그래서 사건 없는 읽기를 더했다.
- **문서 크기에 비례하는 일.** 진단, 계획 글, 프로젝트 보고의 사실은 배경 실행기에서 짓는다(`Wait::Looking`, `Wait::ProjectCheck`).

## gate 출력

```
[gate] Paths: 35 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 841 file(s) outside tests/ and src/fixtures/
[gate] Scans: 3283 files (3271 text, 12 binary and not read, 0 unreadable); 14 banned terms; 197 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Selection: owners of changed files [hbs_runs, hbs_wire, hbs_workspace, hbstudio]; crate entries [hbs_control_mcp, hbs_assist, hbstudio]; readers of changed files [hbs_assist (fixtures/s10/control/look.operate), hbs_control_mcp (fixtures/s10/control/look.operate), hbs_view_conversation (fixtures/s10/control/look.operate), hbs_wire (fixtures/s10/control/look.operate), hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2225 file(s) from 61 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 638 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 164a8f6e의 트리로 돌았다(작업 트리 깨끗함).

## 계약과 다른 점, 남은 것

- **막은 여섯.** 위 표. 수용 기준 1·3이 그만큼 미충족이다.
- **바꾼 사실 타입 셋.** 계약 59의 3.1절과 `hbs_wire.md`에 적었다.
  - `documents_outside`: 판단 3.
  - `Halt::line`의 `null`.
  - `TestEntry::tags`의 `{"unknown"}`. 7절의 「모르는 것」을 따랐다.
  - 뒤의 둘은 판단 3이 명시하지 않은 타입 변경이다. 화면의 값을 거짓 없이 싣는 데 필요했다. 확인을 요청한다.
- **새 낱말은 없다.** `사실을 쓰지 못함: {멤버}`는 AIC-P의 글이다. `테스트 파일이 아님 {path}`는 AIC-A의 글이다.
- **시험을 돌릴 때 알아둘 것.** `hbstudio`의 앱 시험은 `target\debug`의 `hbs.exe`를 복사해 쓴다. 이 worktree에는 AIC-R 앞의 낡은 `hbs.exe`가 있었다. `requested_by`를 모르는 엔진이 AI 시작을 `invalid_body`로 거부해 실제 엔진 시험이 실패했다. `cargo build --workspace --bins` 뒤에는 통과한다. gate는 실행 파일을 다시 짓는다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **막은 여섯의 판정.** 화면에 그 값이 없다. 동작마다 고를 길:
   - `get_record`:
     - (a) 계약에서 `tests[].id`를 빼거나 `{"unknown"}`으로 하고, 증거를 결과 보기의 행 글(두 언어)로 바꾼다.
     - (b) 기록의 입력 사본에서 id를 읽는 `hbs_record`의 `test_ids`를 `hbs_runs`로 공개한다(CSV 내보내기가 이미 쓴다). 증거의 `value`·`unit`·`interval`·`clock`의 꼴과 `null`도 정한다.
   - `list_profiles`: (a) `extends`를 뺀다. (b) 엔진과 실행 설정이 읽는 사슬(`read_profile_chain`)을 `hbs_workspace`가 다시 내보내 짓는 것을 허락한다.
   - `list_benches`: (a) `devices`를 뺀다. (b) 저장된 벤치 파일의 장비 `name`, `driver`를 읽는 `hbs_workspace` 함수를 허락하고 `type`은 뺀다(파일에 없다).
   - `list_packs`: `levels`를 뺀다. 또는 「폴더 검사」를 한 폴더의 보고에만 싣는 것으로 계약을 고친다.
   - `bench_preflight`: `problems`가 무엇인지 정한다. 예: `unavailable`이 있는 증거, 신원이 맞지 않는 장비. 또는 벤치 패널의 행으로 바꾼다.
   - `set_breakpoint`: 제 줄에서 멈춤, 옮겨짐(`줄 n에서 멈춤`), 지움의 `state`를 정한다. `ux.md` 3절의 중단점 축에 낱말을 더하거나 `state`를 `null`로 허락한다.
2. **사실 타입 둘의 확인.** `Halt::line`의 `null`과 `TestEntry::tags`의 `{"unknown"}`을 받을지.
3. **판단이 다른 둘.** `set_breakpoint`(조작은 분석, F9는 원문 테스트 탭)와 `replay_plan`(조작은 분석, 디버그 키는 테스트 탭에서 열고 뒤에 거부)의 가용성이 사람의 명령과 같은 함수가 아니다(AIC-P의 고름). 디버그 키의 판단으로 맞출지 정해 달라. `replay_plan`은 지금도 재생이 열리지 않으면 디버그 키의 알림과 같은 글로 `could_not_perform`이다.

REPORT AIC-F 164a8f6e77672724dfc99575aecee1c64f597c20 gate=FAIL
