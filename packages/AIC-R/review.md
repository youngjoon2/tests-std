# AIC-R 검토
- reviewed_commit: b8f2ddd2a3731801c31d02c56aefcbc4e7f42db5 | base: 70a41fb5218fba697767c7bdb4e6f12b9eee364e | verdict: PASS

## 수행한 검증

- `brief.md`, `scope.txt`, `report.md`, worktree의 `AGENTS.md`(Rev 18)를 읽었다. 필독 가운데 `plan.md`의 머리·「앞 물결이 기대는 표면」·「겹침의 차례」·「가용성 판단의 자리」·「AIC-R」, `hbs_control_mcp.md` 8·9·10절, `hbs_view_results.md`의 「AI 조작」, `ux.md` 3절의 AI 조작 낱말 행, ADR 0045의 18, 손 기준 `agent-start.transcript`, `agent-started.run.jsonl`, `answered.run.jsonl`의 머리, `readable.cases`를 읽었다.
- `D:\hbstudio-wt\g1`에서 `git diff 70a41fb5...b8f2ddd2`(52파일, +1673 −25)를 끝까지 읽었다. 커밋은 하나, 가지는 `pkg/AIC-R`, 작업 트리는 깨끗하다. 메시지는 `AIC-R: …`이고 귀속 줄이 있다.
- 범위: 바뀐 파일은 모두 `scope.txt`의 `path`에 든다. 보호 경로, `Cargo.toml`, `Cargo.lock`, `fixtures/`는 바뀌지 않았다.
- fixture 모듈의 예외(판단 2): `crates/hbs_record/src/fixtures/`의 diff는 일곱 자리 모두 `bench: None,` 다음 줄에 `started_by: None,` 하나를 더한 것이다(지운 줄 0). 보고의 표와 같다. `crates/hbs_runs/src/fixtures/`는 바뀌지 않았다.
- 구조체 식: 작업 공간 전체에서 `Header`, `control::Start`, `RunChoices`를 구조체 식으로 짓는 자리를 찾았다(`real_time:`, `bench: None,`, `RunChoices {`, `registry:`+`input_digest`). 고치지 않은 자리는 없다. gate가 고르지 않은 크레이트(`hbs_engine_client`, `hbs_control_mcp`, `hbs_files`, `hbs_run_store`, `hbs_engine`)에도 그 식이 없다. `hbs_control_mcp`의 `the_agent_started_record_and_start_carry_one_started_by`는 `serde_json`으로 읽으므로 wire의 새 읽기와 상관없다.
- 길을 따라 읽었다.
  - 엔진: `engine_control.rs`의 시작과 디버그 시작이 같은 다리 짓기를 지나 `with_started_by`를 부른다. `run.rs`의 `run_target`에서 `mark_debug` 바로 뒤에 `mark_started_by`가 있다. 시뮬레이션, 엔진의 벤치 세션 실행(`prepare_session_run`), 정적 검사 거부의 기록이 모두 이 머리를 쓴다. 벤치의 `execute.rs`는 `bench`·`arming`만 고쳐 쓴다. 명령줄 `run`, `run_bench`, `run_bench_console`, 수동 세션은 멤버가 없다.
  - 모델: `message`가 `choices.started_by.map(Known::Known)`를 싣는다. `start_debug`는 기본 선택이고, 디버그 시작에 멤버를 싣는 길은 `start_with(…, Some(debug))`다. `last_choices`는 멤버를 뺀다. 실행 패널의 다시(`launch.rs`의 `rerun`)는 `make_request`로 선택을 새로 짓는다(`started_by: None`).
  - 이력: `fold_run_to_torn`은 `RecordFold::new`가 머리를 받은 뒤에 관찰자를 부른다. 그래서 판 1~3의 머리에 멤버가 있는(`Misplaced`) 기록은 이력 세부에 시작한 쪽을 보이지 않는다.
  - 보기: `run_context`와 `run_summary`는 레코드 빌더와 배경 작업에서 불린다. render 안이 아니다.
- 낱말: `StatusWord`의 `StartedByAnAiAgent`(`시작 · AI 에이전트` / `Started · AI agent`), `Allowed`, `AlwaysAllowedInThisConversation`, `ProceededWithoutApproval`, `ValueUnknownToThisVersion`의 두 언어 글을 `hbs_schema/src/language.rs`에서 확인했다. 새 낱말은 없다.
- 시험 밖에서 `unwrap`·`expect`·`dbg!`·`todo!`, 새 `allow`, `#[ignore]`, sleep을 찾았다. 없다.
- cargo와 gate는 돌리지 않았다(9절 3: 주도 세션의 지시가 없음).

## 수용 기준 대조

1. 엔진이 쓴 머리: 충족. `hbs_cli` `tests/fx_ask2/started_by.rs`가 실제 `hbs.exe engine`과 쌍둥이로 손 대화록의 시작(멤버와 `monitor`)을 `answered.hbt`에 고정해 돌린다. 머리는 `mask_header` 뒤 `agent-started.run.jsonl`의 첫 줄과, 나머지 줄은 바이트로 같다. 같은 엔진에서 멤버를 뺀 시작의 기록은 `answered.run.jsonl`과 같다.
2. 접기: 충족. `hbs_wire` `tests/started_by/`의 세 시험이 본다. 같은 접기와 종료 코드, 판 1~3의 `Misplaced { n: 0 }`, `Unrecognized` 원문과 그 접기다. `hbs_record` `tests/fold`도 타입 값으로 본다.
3. 모델의 시작 줄: 충족. `Some(Agent)`이면 `hbs_runs` `tests/runs/started_by.rs`의 가린 일지가 대화록의 `>` 줄과 같다. `None`이면 기존 손 대화록 시험이 그대로이고, 몸의 바이트는 `hbs_wire` `control::requested_by`가 본다.
4. 명령줄 `hbs run`: 충족. 머리를 짓는 곳이 `None`이고, 쓰는 쪽은 `None`이면 쓰지 않는다(`a_header_without_the_member_keeps_its_bytes`). 기준 기록과 바이트로 견주는 기존 시험이 그것을 지킨다.
5. 결과 보기와 이력: 충족. `hbs_view_results` `tests/results/started_by.rs`가 두 언어의 행, 팩 행 바로 뒤의 자리, Info, 원천 기록에 행이 없음, 이력 세부의 끝을 본다. 아홉 조합의 낱말과 Warning도 본다. 내보내기 세 형식의 바이트가 같음은 `hbs_runs` `tests/results/started_by.rs`가 본다.
6. 나눈 판단: 판단 4의 뜻으로 충족. `export_reason(Option<&RunResults>)`을 `action_reason`의 세 갈래가 부르고, 고른 기록과 상관없이 준 기록의 이유를 준다. 기준의 "기록 미완"은 단추가 지금 주는 이유가 아니다. 그 어긋남은 아래 「계약의 문제」 C1이다.
7. 핵심 gate PASS: 보고의 출력뿐이다. 확인하지 않았다.
8. 새 시험의 변이: 보고에 시험마다 있다. 아래는 검토자가 확인한 것이다. 시험마다, 그 시험이 잡는 변이 하나다.
   - `hbs_record` `fold::only_a_header_of_version_4_says_who_started_the_run`: `RecordFold::new`의 `STARTED_BY_SINCE` 검사를 지우면 판 1~3이 접힌다.
   - `hbs_wire` `control::requested_by::the_start_of_an_ai_operation_says_who_started_it_as_the_hand_bytes`: `Start` 쓰기에서 `requested_by`를 빼면 대화록의 바이트와 다르다.
   - `control::requested_by::a_debug_start_says_who_started_it_inside_its_start`: 안쪽 `start`에 멤버를 쓰지 않으면 바이트가 다르다.
   - `control::requested_by::a_requested_by_this_version_does_not_read_is_kept_and_a_wrong_one_refused`: `line_write::started_by`의 다시 읽기 검사를 지우면 원문으로 지닌 아는 값이 쓰여 `is_err` 단언이 깨진다.
   - `started_by::the_agent_started_record_says_who_started_it_and_folds_as_its_source`: 머리 멤버를 `bench` 앞에 쓰면 손 줄과 다르다.
   - `started_by::only_a_header_of_version_4_says_who_started_the_run`: 접기 검사를 지우면 `Misplaced`가 나오지 않는다.
   - `started_by::a_started_by_this_version_does_not_read_is_its_text_and_a_wrong_one_is_refused`: 머리 읽기를 `fields.opt`로 바꾸면 `{}`가 `WrongType { started_by }`가 아니라 `Missing { by }`다.
   - `started_by::a_header_without_the_member_keeps_its_bytes`: `None`에 `"started_by":null`을 쓰면 바이트가 다르다.
   - `hbs_cli` `run_bridge::started_by_tests::the_header_says_who_started_the_run_as_the_start_said_it`: `mark_started_by`가 아무것도 하지 않으면 머리가 다르다.
   - `fx_ask2::started_by::the_engine_writes_who_the_start_says_started_the_run_into_its_header`: `engine_control`이 `with_started_by`를 부르지 않으면 머리에 멤버가 없다.
   - `hbs_runs` `runs::started_by::the_start_of_an_ai_operation_is_the_hand_transcripts_and_says_who_started_it`: `last_choices = choices.clone()`이면 기본 선택 단언이 깨진다.
   - `results::started_by::the_results_and_the_history_say_who_started_a_run_from_its_header`: `RunEntry::started_by`가 읽지 못한 머리에 `Some(None)`을 주면 찢긴 항목에서 깨진다.
   - `hbs_view_results` `results::started_by::the_record_of_a_run_an_ai_operation_started_says_so_and_its_source_says_nothing`: `run_summary`의 push를 지우면 이력 세부의 끝이 다르다.
   - `results::started_by::each_agent_and_approval_and_a_member_this_version_does_not_read_have_their_words`: `WithoutApproval`의 아이콘을 Info로 하면 깨진다.
   - `results::started_by::the_export_judgment_given_a_record_says_what_the_buttons_say`: `export_reason`이 인자 대신 `self.record`를 보면, 고르지 않은 보기에 준 기록이 `고른 기록 없음`이 된다.
9. fixture 모듈: 충족. 위 「수행한 검증」의 diff 대조다.

## 결함

F1 [경미] `crates/hbs_wire/tests/generated/mod.rs`의 `header` 생성기(바뀌지 않음). AGENTS 12의 "무손실 왕복은 속성 시험으로".
   실패 방식: 생성기가 만드는 머리에는 `started_by`가 없다. 그래서 기록 줄의 고정 시드 왕복 시험(`every_generated_record_line_is_read_back_as_written`, `stage_three.rs`)이 새 멤버를 지나지 않는다. 원문으로 지닌 값의 손 사례(`gemini`, `maybe`, `{"by":"robot","serial":7}`, `{"by":"person"}` 따위)에는 이스케이프도 ASCII 밖의 글자도 없다. 그래서 `Unrecognized` 글을 다시 직렬화해 바이트를 바꾸는 쓰기(예: `{"by":"r\u00f6bot"}`을 `{"by":"röbot"}`으로 씀)도 모든 시험을 지난다. 기대: 생성된 머리(원문으로 지닌 값 포함)도 `쓰기(읽기(바이트)) == 바이트`로 확인된다. 보고가 든 까닭("새 뽑기를 넣으면 뒤 줄들의 값이 바뀐다")은 막는 이유가 아니다. 그 모듈은 실행 사이에 저장하는 것이 없고(모듈 설명), 생성된 값과 견주는 기준도 없다. `stage_three.rs`는 뽑은 줄을 고쳐 새 멤버를 지나게 한다.

F2 [경미] `crates/hbs_view_results/tests/results/started_by.rs`의 `each_agent_and_approval_and_a_member_this_version_does_not_read_have_their_words`. 이 꾸러미가 계약 문서에 적은 "모르는 철자의 행 아이콘은 Info".
   실패 방식: 모르는 철자의 행은 글(`has`)만 확인하고 아이콘은 보지 않는다. `StartedByRecord::Unrecognized`의 아이콘을 Warning으로 바꿔도 모든 시험을 지난다. 기대: 그 행의 아이콘이 Info인지 시험이 본다.

## 계약의 문제

- **C1 (보고의 R1).** `plan.md` AIC-R 수용 기준 6과 `hbs_view_results.md` 「내보내기 판단의 나눔」은 이유로 "기록 미완"을 든다. 그러나 base의 단추(`action_reason`)는 그 이유를 준 적이 없다. 끝나지 않은 기록은 내보내고 알림에 ` · 기록 미완`을 붙인다(같은 문서 78·96행, BB-FG). 구현은 판단 4("단추와 같은 이유")를 따랐다. 그래서 지금 그 문서의 「AI 조작」 절에는 서로 다른 두 문장이 있다: 계약 줄의 "기록 미완"과 구현 줄의 "이유가 아니다". AIC-P가 짓기 전에 계약 쪽 문장을 정해야 한다.
- **C2 (보고의 R4).** `ux.md` 3절의 `시작 · AI 에이전트` 행은 "결과 보기, 이력, 실행 패널"에 쓰인다. 계획의 R은 결과 보기와 이력뿐이고, 실행 패널의 행을 맡은 꾸러미가 없다.
- **C3 (보고의 3).** `hbs_view_results.md`는 그 행을 이력에서도 "Info 아이콘으로, 승인 없이 진행이면 Warning"으로 보인다고 한다. 이력 행의 아이콘은 하나(기록의 상태)다. 그래서 이력에서는 승인 없이 진행이 글로만 보이고 Warning이 없다. 계약이 이력 행의 꼴(세부 끝의 글)을 정해야 한다.
- **C4 (보고의 R2).** `hbs_control_mcp.md` 10절의 `hbs_record::started_by` 항목이 아직 "머리의 멤버는 구현 꾸러미 R이 더한다: 지금 더하면 … 깨진다"라고 적는다. 이 꾸러미의 범위 밖이다.
- **참고.** 계획의 표면 표는 `RunView`·`RunEntry`·`RunResults`의 `started_by`를 R이 정한다고 한다. 구현은 메서드 셋이고, `RunEntry::started_by()`는 `Option<Option<&StartedByRecord>>`다(바깥 `None`은 머리를 읽지 못함). `hbs_runs.md`에 적혀 있고, AIC-P의 brief가 이 꼴을 들어야 한다(보고의 R3).

## 확인하지 못한 것

- cargo와 gate를 돌리지 않았다. gate PASS와 "기존 손 대화록·기준 기록 시험이 그대로 통과"는 보고의 말이다.
- 엔진 벤치 세션 실행의 머리에 멤버가 적히는지는 코드를 읽어서만 확인했다(같은 `run_target`). 그 길을 도는 시험은 없다. 계획도 요구하지 않았다.
- 모델의 디버그 시작(`start_with(…, Some(debug))`)이 멤버를 싣는지는 코드 읽기와 wire 몸의 시험으로만 확인했다. 모델 수준의 재생 시험은 일반 시작뿐이다.
- 결과 보기와 이력에서 그 행이 화면에 어떻게 보이는지(자리, 아이콘, 줄임): 소유자 확인 필요.

REVIEW AIC-R b8f2ddd2a3731801c31d02c56aefcbc4e7f42db5 verdict=PASS
