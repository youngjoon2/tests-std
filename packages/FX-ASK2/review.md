# FX-ASK2 검토
- reviewed_commit: e6acd0f0f67f54aab2c49bdf7bb2edb9faf67278 | base: 7414fa580a646c7bba7bacac1a7568ab533d7443 | verdict: PASS

## 수행한 검증

- 읽은 것: worktree의 `AGENTS.md`(main의 것과 같음), `brief.md`, `fix.md`, `scope.txt`, `report.md`, `report-r1.md`, `packages/FX-ASK1/brief.md`·`fix.md`, `packages/FR/fix-common.md`, `docs/interfaces/hbs_engine.md` 17.8.1·17.8.2, `docs/spec/ux.md` 3절의 관련 줄.
- `git diff 7414fa58...e6acd0f0`(102개 파일, 4426줄 더함)를 끝까지 읽었다. 작업 트리는 깨끗하고 HEAD가 보고된 커밋이다.
- 범위: 바뀐 경로 102개를 `scope.txt`의 `path` glob과 `protected` 줄에 하나씩 맞춰 보았다. 밖의 경로는 없다. 보호 경로는 `docs/design/06-script-format.md`, `tools/policy/wire-fields.txt` 둘이고 둘 다 `protected` 줄이 연다. `fixtures/README.md`는 그대로다. 기존 fixture는 바뀌지 않았고 새 파일은 `fixtures/s9/operator/` 아래 넷이다. private 값은 없다(실행 id `00000001`, 자리 표시 다이제스트, 루프백 재생 상대).
- diff 밖에서 읽고 확인한 것:
  - `Engine::handle`은 입력을 사본에서 받고, 오류이면 엔진이 그대로다(`engine.rs` 566~). 그래서 엔진이 거부한 답(`UnexpectedInput`)은 엔진에 상태를 남기지 않는다.
  - `Engine::waiting_until`은 `Pending::Wait`와, 시계가 실제인 실행의 `Pending::Person`만 준다. 벤치 `person_watch`의 `waiting_until() != Some(until)` 판단이 kick 같은 다른 기다림에 흔들리지 않는다.
  - `RunBridge::poll_output`의 차례: 디버그 다음이 사람의 줄(답, 물음, 끝)이고 `run.finished`는 마지막이다. `RunBridge::finished`가 열린 물음을 끝내고 걸린 답에 답한다. `run.finished`를 내는 길은 `engine_control.rs`의 `worker.finished` 하나다.
  - 사람에게 묻는 다리: `with_person_channel`은 `engine_control.rs`의 시작 갈래 한 곳(시작과 디버그 시작이 같은 갈래)에만 있다. `run.rs`(명령줄 `hbs run`), `stage_three.rs`, `bench/interactive.rs`의 다리는 `RunBridge::default()`라 통로가 아니고 `none`이다. 무인 허가 실행(`--arm <id>`)은 명령줄의 것이다.
  - 물은 실행의 신원(`RunBridge::started`)은 실행 일꾼이 엔진을 돌리기 전(기록 폴더를 만든 자리)에 선다. 그래서 `RunBridge::ask`의 신원 없음 갈래에는 닿지 않는다.
  - 답하는 길: `Runs::answer_person`을 부르는 것은 `hbs_view_run`의 단추(`RunPanel::answer_person`)뿐이다. `hbs_assist`, `hbs_agent`, `hbs_knowledge_mcp`는 `hbs_runs`에 의존하지 않는다. 모델 스스로는 한계의 `timeout`만 보낸다.
  - station은 모든 `ClientEvent`를 `StationEvent::Control`로 그대로 넘긴다. 코드는 바뀌지 않았다.
  - 벤치 구동의 `now`(`Drive::now`)는 효과를 처리하는 때의 실제 시각이다. 그래서 `until_ns - at_ns`는 한계 이하이고, 모델의 기한(`received + (until - at)`)은 엔진의 `until`보다 앞서지 않는다.
  - 실행 패널의 포커스 순위(`panel.rs`, `breakpoints.rs`, `hbs_ui` `focus.rs`). F2를 보라.
- 제어 통로:
  - `Method` 표는 끝에 셋을 더했다(29에서 32). 앞 메서드의 철자, 방향, 종류, 칸, 멤버는 그대로다.
  - 가림은 세 메서드의 `run`이다.
  - 사람의 물음 토큰은 디버그 토큰과 따로 센다. 클라이언트의 `run.debug_changed` 토큰 규칙도 그대로다.
  - 클라이언트의 물음 상태는 시작 답과 `run.finished`에서 지운다.
  - `run.finished`의 검사에 더한 것은 열린 물음이 있을 때뿐이다.
- 기록: 손 기록 `answered.run.jsonl`을 FX-ASK1의 판 4 규칙과 줄마다 대조했다. 맞는다.
  - `yes`는 `pass`, `no`는 `fail`이고, 본문의 실패이므로 `stopped_on_fail`로 나간다.
  - 본문의 `timeout`은 그 줄만 `inconclusive(operator_timeout)`이고 테스트는 `ran_to_end`다.
  - `operator`의 `confirmed`에는 판정 줄이 없다.
  - `ask` 줄의 `t`는 `[물은 순간, 물은 순간]`이고 가상 시계다. 가상 시간이 서 있다.
  - 머리의 `record`는 4다.
  - 엔진 쪽과 앱 쪽 시험이 실제 기록의 머리 뒤 줄을 이 파일과 바이트로 견준다.
- render와 비용:
  - 남은 시간은 `show`가 짓고, 다시 짓는 것은 `refresh_person`의 1초 타이머다.
  - 타이머는 물음이 있고 남은 시간이 있을 때만 서고, 0이 되면 멈춘다. render(`person_area`)는 지어진 틀을 그리기만 한다. 유휴 폴링은 없다.
  - `RunView::person`은 `Option<Arc<_>>`라 복제가 싸다.
- 새 시험마다 잡을 변이를 하나씩 댈 수 있다(돌려 보지는 않았다).
  - `hbs_wire` `control::person` 셋: `write`의 멤버 차례 바꿈, 가림 목록에서 `PersonAnswer`를 뺌, 읽기의 `until < at` 검사를 지움.
  - `hbs_cli` `run_bridge::person` 단위 시험 셋:
    - 보내기 전에 끝난 물음을 꺼내지 않음(`asked 2`가 나감).
    - `fits`가 `ask`에 `confirmed`를 받음.
    - `UnexpectedInput` 갈래가 물음을 닫음.
  - `hbs_cli` `fx_ask2` 둘:
    - `with_person_channel`을 뺌(물음이 없고 `none`).
    - `perform`이 교환·끝에서 물음을 닫지 않음(`run.finished`가 끝보다 먼저 옴).
  - 벤치 `interactive::person`:
    - 벤치 구동이 `none`으로 답함.
    - `person_watch`를 지움(끝이 오지 않음).
    - 프로필의 한계를 무시함(`limit_ms` 60000).
  - `hbs_engine_client` `person` 둘: `Finished` 검사에서 열린 물음 조건을 뺌(`person-finished`가 받아들여짐), 열린 물음이 아닌 토큰의 답을 보냄(대화록에 없는 줄).
  - `hbs_runs` `runs::person`: 타이머를 `left - 1 ms`로 잼, 또는 타이머가 없음.
  - `hbs_runs` `results::words`: `NoOperator`가 `unknown`으로 떨어짐.
  - `hbs_view_run` `fx_ask2` 둘과 `remaining` 단위 시험:
    - 1초 다시 짓기를 지움(`30초`가 아님).
    - 내림(`59초`).
    - 개수 줄의 이유가 모르는 값.
  - `hbs_view_results` `fx_ask2`: `evidence`가 `answer`를 무시함(출처 `알 수 없음`).
  - `hbs_workspace` `derived::fx_ask2` 둘: `ask` 칸이 `Raw`(따옴표 없는 줄), 길이 낱말이 `모름(장비 동작)`.
  - `hbs_plan`:
    - 완성 시험: `ITEMS`에서 `Ask`를 뺌.
    - `keyword_form`: `instruction` 칸을 `title`로 지음, 속성 경우.
    - `binding::fx_ask2`: 투영 길이를 `Until`로 함.
  - `hbs_debug` 색인 단위 시험: `Place` 갈래에서 `Ask`를 뺌(`UnknownNode`).
  - `hbs_view_steps`·`hbs_view_diagram` `fx_ask2`: 사람의 줄이 모르는 갈래로 떨어짐.
  - `hbs_knowledge_mcp`: `person`을 `action`으로 씀.
  - `hbstudio` `fx_ask2`·`value_form`: 물음을 그리지 않음(클릭이 닿지 않음), 칸 이름 `question`의 줄을 지움.
- cargo와 gate는 돌리지 않았다(지시).

## 수용 기준 대조

| 기준 | 확인 | 판단 |
|---|---|---|
| 공통 4절 | 지시의 목표마다 했다(요청 2~4는 `fix.md`의 판단대로). 보고에 gate의 `[gate] PASS (core: …)`가 있다(돌려 보지 않음) | 충족(보고 기준) |
| 1. 실제 `hbs.exe`·`hbs-sim.exe`를 거치는 창 없는 시험: [예]·[아니오]로 통과·실패, [확인]으로 다음 줄, 답하지 않으면 손 시계의 한계에서 `timeout`, 기록이 판 4 손 기준과 같음 | `hbstudio` `fx_ask2::a_person_answers_each_line_in_the_app_and_the_record_holds_the_answers`가 클릭으로 답하고, 한계 1 ms 전과 한계에서 보고, 기록 몸을 바이트로, 머리를 가린 칸 밖에서 견준다. 엔진 쪽은 `hbs_cli` `fx_ask2`, 벤치 `interactive::person` | 충족 |
| 2. 새 메시지를 엔진과 클라이언트 양쪽에서 손 대화록과 견줌 | 엔진: `hbs_cli` `fx_ask2`(알림 바이트를 가림 뒤 견줌, 답의 답). 클라이언트: `hbs_engine_client` `person`(재생 상대와 보낸 줄의 일지). 모델: `hbs_runs` `runs::person`(일지). 코덱: `hbs_wire` `control::person` | 충족 |
| 3. 완성과 삽입 메뉴의 두 키워드, 계획 재생이 사람의 줄에 섬 | `hbs_plan` `completion_table`의 새 시험과 손 표의 `setup` 경우, `hbs_workspace` `derived::fx_ask2`(작성 목록), `hbs_debug` 색인 시험, `hbstudio` `fx_ask2`의 F10 재생(줄 6~10) | 충족 |
| 4. 결과 보기와 실행 패널의 새 낱말이 두 언어로, 새 상태 낱말 없음 | `hbs_view_results` `fx_ask2`, `hbs_view_run` `fx_ask2`, `hbs_runs` 낱말 시험. 판정 이유와 출처는 ux 3절의 고정 문구다. `사람의 답을 기다림`은 `fix.md`가 화면 라벨로 받았다(계약의 문제 C3) | 충족 |
| 지시 목표 4·5(작성, 투영 길이, 키워드 값 폼, 재생) | `fix.md` 1~4가 모두 들어 있다. `PersonKeyword`, `Keyword::person()`, `Head::Person`이 남지 않았다(grep) | 충족 |

## 결함

F1 [경미] `crates/hbs_runs/src/control.rs`의 `person_timed_out`과 `send_person_answer`(벤치 실행). 정상 동작에 오류 알림을 보이고, 이 길을 보는 시험이 없다.
   실패 방식:
   - 상황은 앱의 벤치 실행에서 아무도 답하지 않는 줄이다.
   - 모델의 기한은 `received + (until_ns - at_ns)`라 엔진의 `until`보다 전달 지연만큼 늦다. 엔진은 `until`에 스스로 그 줄을 `timeout`으로 끝내고 `run.person_ended`를 보낸다.
   - 그 끝이 모델에 닿기 전에 모델의 타이머가 서면 모델이 `timeout`을 보낸다. 엔진 쪽 구동이 `TimeReached`를 늦게 넣으면 그렇다. Windows의 기다림 깨어남이 늦거나, 기록 쓰기와 전송이 시간을 쓰는 경우다.
   - 그 `timeout`은 거부된다. 다리가 물음을 이미 닫았으면 `invalid_request`/`no_person_asking`이다. 클라이언트가 끝을 먼저 읽었으면 `ClientError::NotReady`다.
   - 모델은 그 거부를 `RunsEvent::ControlError`로 내고, 실행 패널이 제어 오류 알림을 보인다(`panel.rs` 96행).
   - 정지의 답을 기다리는 동안(`stopping`)도 같다. `run.person_ended`는 `waiting`에 묶이는데 타이머는 `timeout`을 보낸다.
   - 기대: 엔진이 한계에서 끝낸 정상의 시간 넘김에는 오류 알림이 없다. 물음이 사라지고 기록이 시간 넘김을 말하면 된다.
   - 앱 쪽 시험(`hbs_runs` `runs::person`, `hbstudio` `fx_ask2`)은 시뮬레이션뿐이라 이 경쟁을 보지 않는다.

F2 [경미] `crates/hbs_view_run/src/panel.rs` 162행 `person_focus`(`tab_index + 11`, `+ 12`). 포커스 순위가 겹친다.
   실패 방식:
   - 같은 패널의 `BreakpointList::new(…, tab_index + 10, …)`는 목록을 `tab_index + 10`에 둔다. 단추 셋은 `tab_index + 11`~`+ 13`이다(`breakpoints.rs` 224행).
   - 물음의 [예]·[아니오]가 중단점 단추 둘과 같은 순위를 가진다.
   - Tab 차례는 보이는 핸들의 `tab_index`다(`hbs_ui/src/focus.rs`). 그래서 물음이 선 동안 Tab은 패널 맨 위의 답 단추를 패널 맨 아래 중단점 목록 다음에, 그 단추들과 같은 순위로 섞어 지난다.
   - 기대: 답 단추의 순위가 패널의 다른 핸들과 겹치지 않는다.

F3 [경미] `crates/hbs_runs/src/control.rs` `ClientEvent::Person` 갈래의 `received.checked_add(left).unwrap_or(received)`. 기본값 채우기다(AGENTS 4절, 9절).
   실패 방식:
   - 상황은 `until_ns - at_ns`가 `Instant`에 더할 수 없을 만큼 큰 `run.person_asked`다. 코덱은 `until_ns >= at_ns`만 보고 `limit_ms`와 견주지 않는다.
   - 그러면 `deadline`이 받은 때로 지어진다. 패널은 곧바로 `남은 시간 약 0초 · 실제 시간`을 보이지만 타이머는 `left` 전체를 기다린다.
   - 거부된 답 뒤에는 `late`가 참이 되어 곧 `timeout`을 보낸다.
   - 기대: 잴 수 없는 한계는 원인이 보이는 오류이고, 지은 기한이 아니다.
   - 지금 엔진은 상수 한계만 보내므로 실제로는 닿지 않는다.

F4 [경미] 거부 갈래 셋에 시험이 없다. 엔진 쪽에는 있는 "거부가 상태를 남기지 않음"이 모델 쪽에는 시험으로 서 있지 않다.
   대상:
   - (a) `crates/hbs_runs/src/control.rs` `send_person_answer`의 답 거부 처리: `answering`을 `None`으로 되돌림.
   - (b) 같은 곳의 `late`: 거부된 답이 오는 동안 한계가 지났으면 `timeout`을 보냄.
   - (c) `crates/hbs_cli/src/run_bridge/person.rs` `State::ended`의 `person_run_ended` 답.
   실패 방식:
   - (a)를 지우면 엔진이 거부한 답 뒤에 `answering`이 남는다. 단추는 `쓸 수 없음(엔진 응답 대기)`에 머문다. `person_timed_out`이 `answering.is_none()`에서 막혀 시뮬레이션 실행이 사람의 답을 끝없이 기다린다. 숨은 상태다.
   - (b)를 지우거나 (c)의 답을 지우거나 `Ok`로 바꿔도 실패하는 시험이 없다.
   - `hbs_runs` `runs::person`과 `hbstudio` `fx_ask2`는 `ControlError`에서 panic하는 길만 가고, `hbs_view_run` 시험은 손 스냅숏이다.
   - 기대: 시험이 볼 것은 둘이다. 엔진이 거부한 답 뒤에 물음이 다시 답을 받고 한계가 지켜지는 것, 실행이 끝날 때 걸린 답이 `person_run_ended`로 답받는 것이다.
   - 덧붙여 `hbs_wire.md` 25.1.2의 "실행이 끝남 `invalid_request`/`person_run_ended`"는 코드와 다르게 읽힌다. 실행이 끝난 뒤 온 답은 실제로는 `no_person_asking`이다(`request_person`의 `completed` 검사). 끝날 때 걸려 있던 답만 `person_run_ended`다. `hbs_cli.md`의 문장은 코드와 맞다.

F5 [경미] `crates/hbs_cli/src/bench/drive.rs`의 `person_watch`. 멈춤 판단이 중복이다(AGENTS 10절).
   실패 방식:
   - 디버거가 실행을 쥐었는지의 판단(`DebugPhase::AtBreakpoint | Paused | AtFailure`)이 두 곳에 따로 있다. 하나는 이 꾸러미가 `session.rs`에서 뽑은 `suspended`이고, 다른 하나는 `drive.rs` 안의 같은 식이다.
   - 멈춤 상태가 하나 더 생기면 한쪽만 고쳐질 수 있다. 그러면 시뮬레이션 세션과 벤치 구동이 같은 멈춤에서 물음의 끝을 다르게 판단한다.
   - 기대: 한 판단이다.

## 계약의 문제

C1 시뮬레이션에서 일시 정지 뒤 다시 묻는 줄의 한계.
   - `hbs_engine.md` 17.8.1은 재개 뒤 "처음 물은 순간과 한계는 그대로"라고 한다. `hbs_wire.md` 25.1.2는 "`until_ns`는 처음 물은 것의 그대로"라고 한다.
   - 시뮬레이션에서는 묻는 동안과 멈춘 동안 가상 시계가 선다. 그래서 다시 온 물음의 `until_ns - at_ns`는 다시 한계 전체이고, 모델은 받은 때부터 그 전체를 다시 잰다.
   - 결과: 시뮬레이션에서는 멈추고 재개할 때마다 실제 시간의 한계가 처음부터다. 벤치에서는 남은 길이만 잰다.
   - 의도인지 주도 세션이 판단해야 한다.

C2 벤치의 늦은 답.
   - 상황: 엔진 시계의 `until`이 지난 뒤, 구동이 `TimeReached`를 넣기 전에 사람의 답(예: [예])이 온다.
   - 엔진은 FX-ASK1 F1대로 그 줄을 `timeout`으로 끝내고 `Ok`를 준다. 다리는 접수 답 `{"status":"requested"}`를 낸다.
   - 앱은 답이 간 것처럼 보이고 물음이 사라진다. 기록과 결과 보기는 시간 넘김이다.
   - `hbs_wire.md`의 계약("접수는 일꾼이 엔진에 준 뒤")은 지켜진다. 하지만 `hbs_engine_client.md`의 "접수 답은 엔진이 답을 받았다는 것"과는 다르게 읽힌다.
   - 늦은 답을 거부로 볼지 접수로 볼지 판단해야 한다.

C3 낱말.
   - (a) `남은 시간 약 N초 · 실제 시간`의 `실제 시간`은 ux 3절의 시계 이름(엔진, 어댑터, 장비, 가상, 상대, UTC)에 없다. 지시가 "시각 축은 실제 시간이다"라고 했으므로 결함으로 보지 않았다. ux 3절에 이 이름(앱의 시계)을 둘지 판단해야 한다.
   - (b) `fix.md`는 `사람의 답을 기다림`을 화면 라벨로 받았다. 그런데 `person.rs`의 `person_area`는 그 머리를 `Icon::Warning`과 함께 그리고, 주석은 "Awaiting a person is a state of the run: icon and words (ux.md 3)"이다. 라벨인지 상태 표시인지 문서와 코드가 다르게 말한다.

C4 시뮬레이션의 한계는 클라이언트만 잰다(지시의 판단 그대로).
   - `timeout`을 보내지 않는 클라이언트가 붙으면 엔진 모드의 시뮬레이션 실행은 정지가 올 때까지 기다린다.
   - `busy`로 거부된 `timeout`도 같다. 모델은 그것을 다시 보내지 않는다.
   - 엔진 쪽 상한이 없다는 것을 계약에 적을지 판단해야 한다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않았다. 보고의 gate 출력과 시험 수(3287)는 확인하지 않았다.
- 묻는 동안의 조작 넷에는 시험이 없다: [안전 상태로], 일시 정지와 재개, 앱 닫힘(EOF), 엔진 세션의 끝. 엔진 모드에서 시험한 것은 정지뿐이다. 코드로 본 것은 아래와 같다.
  - 시뮬레이션 세션의 `next_effect`는 디버그 멈춤과 같은 쉼 고리에서 제어 신호와 포트 상실을 받는다.
  - `perform`은 멈춤, 끝, 교환에서 물음을 닫는다.
  - 벤치 구동은 `waiting_until`의 기다림 고리에서 신호를 받고, `person_watch`가 물음을 닫는다.
  - 모델은 엔진 끝(`Ended`)에서 `read_end`로 물음을 거둔다.
- 앱 쪽(모델, 패널)의 벤치 실행은 시험이 없다. 시험은 시뮬레이션뿐이다(F1).
- 벤치 시험은 루프백 재생 상대의 정해진 바이트로, 묻는 동안 장비에 아무것도 가지 않음을 본다. 워치독이 있는 타입에서 묻는 동안 kick이 도는 것은 보지 않았다. 실장비는 보지 않았다.
- 실제 창의 그림은 소유자 확인이 필요하다.
  - 실행 패널 맨 위의 물음과 남은 시간 줄.
  - 단계 카드와 다이어그램의 사람의 줄 행.

REVIEW FX-ASK2 e6acd0f0f67f54aab2c49bdf7bb2edb9faf67278 verdict=PASS
