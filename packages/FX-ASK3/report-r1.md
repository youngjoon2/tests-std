# FX-ASK3 보고
- rev: 16 | package: FX-ASK3 | status: done
- branch: pkg/FX-ASK3 | commit: dfdbf0d3a7b7ece22a0c7a39b1c082e4122dc4aa | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적 ID마다 한 일(모두 고침). "돌려서 확인"은 편집 도구로 변이를 넣어 그 시험이 실패하는 것을 보고 되돌린 것이다.

- **F1 고침.** 엔진이 이미 끝낸 물음에 간 답의 거부는 오류 알림이 아니고, 패널이 그 줄의 끝을 보인다.
  - wire: `run.person_ended`에 선택 멤버 `answer?`(엔진 스스로 그 줄에 준 답, 지금은 `timeout`). 없으면 바이트에 없다: `person.transcript`의 바이트 그대로. 거부 까닭의 닫힌 표 `control::PersonRefusal`(철자, 오류 종류, `asking_ended`).
  - 엔진(`hbs_cli`): 실행 다리가 연 물음의 step을 지니고, 물음이 열린 동안 기록이 그 step의 사람의 줄을 받으면(`RunBridge::recorded`) 그 답을 끝에 싣는다.
  - 클라이언트: `ClientError::person_asking_ended()`(`NotReady`, 엔진의 `invalid_request` + `no_person_asking`·`person_run_ended`·`person_answer_late`).
  - 모델: 그 거부에 `RunsEvent::ControlError`를 내지 않는다. `RunView::person_end: Option<Arc<PersonEnd>>`(사람의 답 없이 끝난 마지막 물음과 그 답: 끝이 실은 엔진의 답, 또는 엔진이 받은 모델의 `timeout`). 다음 물음과 실행의 끝이 지운다. 실행이 끝나는 중(`finishing`/`starting`)에는 한계의 `timeout`을 보내지 않는다.
  - 패널: 물음이 없을 때 `RunPanel::person_end()`(`PersonEndFrame`)가 `질문 · 운영자 응답 시간 넘김`, 글, 자리를 경고 아이콘과 함께 보인다.
  - 시험: `hbs_view_run` `run::fx_ask3::a_bench_line_the_engine_ended_shows_its_end_without_a_notice`(station과 재생 상대 엔진, 벤치), `hbs_runs` `runs::fx_ask3::a_bench_asking_the_engine_ended_is_no_error_and_its_end_stands`, `hbs_engine_client` `person::a_bench_answer_to_an_ended_asking_is_refused_as_its_end`·`person::the_refusals_that_end_an_asking_are_the_wire_tables`, `hbs_cli` `run_bridge::person::tests::the_engines_own_end_of_an_asking_names_its_answer`, 실제 엔진 `bench_run::interactive::person::a_bench_run_asks_the_person_and_its_limit_ends_on_the_engines_clock`(끝의 `answer`를 더 본다).
  - 변이(돌려서 확인): 모델의 "물음이 끝남" 갈래를 지우면 `hbs_runs` 시험(제어 오류 둘)과 `hbs_view_run` 시험(`notice before the second asking`, `코드 106 · … · no_person_asking`)이 실패한다. `RunBridge::recorded`가 사람의 줄을 넘기지 않으면 단위 시험(`ended 1` ≠ `ended 1 timeout`)과 실제 엔진 시험(`(2, None)` ≠ `(2, Some(Timeout))`)이 실패한다.
- **F2 고침.** 패널의 Tab 순위를 상수로 두었다: 자신 `+0..8`, [결과 보기] `+9`, 중단점 목록 `+10`과 단추 셋(`breakpoints::TAB_STOPS` = 4), 답 단추 `+14`, `+15`. 시험 `hbs_view_run` `run::fx_ask3::the_answers_of_a_question_take_their_own_places_in_the_tab_order`(손 스냅숏에서 `window.focus_next`로 한 바퀴 돈 핸들의 `tab_index`가 모두 다르고, 물음이 서면 새 자리 둘이 더해짐). 변이(돌려서 확인): 답 단추를 `+11`부터 두면 `[0, 1, 2, 10, 11, 11, 12, 12, 13]`로 실패한다.
- **F3 고침.** `received.checked_add(left).unwrap_or(received)`를 지웠다.
  - `PersonWait::deadline: Option<Instant>`, `left(now) -> Option<Duration>`, `hbs_runs::person_deadline`. 시계가 그 순간을 담지 못하면 기한이 없고, 타이머와 `timeout`이 없으며, 모델이 `ControlError`로 까닭을 말한다(`사람의 줄의 한계를 이 시계로 잴 수 없음 · 남은 길이 <n> ns`). 패널은 `남은 시간 · 쓸 수 없음(한계를 잴 수 없음)`이다.
  - 지금 엔진으로 닿지 않는 길이라 시험으로 박았다. wire가 `until_ns - at_ns > limit_ms`(ns)와 ns로 셀 수 없는 `limit_ms`를 읽기·쓰기에서 거부한다.
  - 시험: `hbs_runs` `runs::fx_ask3::a_deadline_the_clock_cannot_hold_is_none_and_no_other_instant`, `hbs_view_run` `person::tests::the_time_left_is_whole_seconds_rounded_up_on_the_engine_clock`(`None`의 줄), `hbs_wire` `control::person::an_asking_whose_wait_is_longer_than_its_limit_is_refused`.
  - 잡는 변이(돌리지 않음): 받은 때를 기한으로 돌려주는 `person_deadline`, wire의 한계 검사 삭제.
- **F4 고침.**
  - (a) `hbs_runs` `runs::fx_ask3::a_refused_answer_lets_the_question_take_an_answer_again_and_keeps_its_limit`(손 대본 `refused-answer.peer`). 거부 뒤 걸린 답이 없고, 다음 답이 가며, 둘째 물음의 거부 뒤 한계에서 `timeout`이 간다. 변이(돌려서 확인): `answering`을 되돌리지 않으면 `Some((1, Some(Yes)))` ≠ `Some((1, None))`로 실패한다.
  - (b) `hbs_runs` `runs::fx_ask3::a_limit_reached_while_a_refused_answer_was_on_its_way_sends_timeout`(손 대본 `late-refusal.peer`의 `! late`. 거부는 시험이 보낸 심장박동 뒤에 나온다). 변이(돌려서 확인): `late` 갈래를 끄면 `no timeout after the late refusal: []`로 실패한다.
  - (c) `hbs_cli` `run_bridge::person::tests::an_answer_pending_at_the_runs_end_is_refused_as_the_runs_end`. 변이(돌려서 확인): 끝의 답을 `Ok`로 바꾸면 실패한다.
  - `hbs_wire.md` 25.1.2의 문장을 코드에 맞췄다. 실행이 끝날 때 걸려 있던 답만 `person_run_ended`이고, 실행이 끝난 뒤 온 답은 `no_person_asking`이다.
- **F5 고침.** `hbs_cli::run_bridge::debugger_holds` 한 함수를 `session.rs`(쉼 고리, 물음의 끝)와 `bench/drive.rs`(`person_watch`)가 부른다. 갈래를 와일드카드 없이 하나하나 이름으로 갈라서, 새 `DebugPhase`가 생기면 이 한 곳에서 정해야 짓는다.
  - 이 지적에만 쓴 시험은 없다. 판단의 행동은 기존 시험과 새 시험 `hbs_cli` `fx_ask2::a_simulated_line_asked_again_after_a_pause_has_its_whole_limit_left`가 본다(일시 정지에서 물음이 끝남).
  - 잡는 변이(돌리지 않음): `Paused`를 쥐지 않은 것으로 보면 그 시험의 물음이 끝나지 않는다.
- **C1(동작을 받음, 계약 글).** `hbs_wire.md` 25.1.2, `hbs_engine.md` 17.8.1(제어), `hbs_cli.md`(FX-ASK3), `hbs_runs.md`(FX-ASK3)에 적었다: 시뮬레이션에서는 재개 뒤 다시 물은 `at_ns`도 처음 물은 순간이라, 클라이언트가 한계를 처음부터 잰다. 동작을 박는 실제 엔진 시험 `hbs_cli` `fx_ask2::a_simulated_line_asked_again_after_a_pause_has_its_whole_limit_left`를 더했다: 묻는 동안의 디버그 일시 정지가 물음을 끝내고(`answer` 없음), 재개 뒤 새 토큰의 같은 줄이 `at`·`until`이 같고 남은 길이가 한계 전체다.
- **C2 고침.** 다리가 엔진이 준 효과의 사람의 줄 답이 준 답과 다르면(한계 뒤의 답이 `timeout`으로 적힘) `invalid_request`/`person_answer_late`로 답하고, 끝이 `answer` `timeout`을 싣는다. 접수 답은 그 줄이 그 답으로 적혔다는 것이 된다. 새 손 대화록 `fixtures/s9/operator/bench-person.transcript`, `hbs_wire.md` 25.1.2.1.
  - 시험: `hbs_cli` `run_bridge::person::tests::a_late_answer_is_refused_and_its_end_names_the_engines_answer`. 변이(돌려서 확인): 늦은 답 판단을 끄면 `["reply Ok(())", "ended 1"]`로 실패한다.
  - 앱 쪽: `hbs_view_run` 벤치 시험이 한계 뒤 [확인]을 클릭한다. 알림이 없고 `지시 · 운영자 응답 시간 넘김`이 두 언어로 보이며, 모델의 줄의 끝이 `확인`이 아니라 `timeout`이다.
- **C3 고침.**
  - (a) 남은 시간 `남은 시간 약 <n>초 · 엔진 시계` / `About <n> s left · Engine clock`(시계 낱말은 `clock_text`의 `엔진`).
  - (b) 머리 `사람의 답을 기다림 · …`를 정보 아이콘으로 그리고 주석을 고쳤다.
  - 시험: `hbs_view_run` 단위 시험, `run::fx_ask2`(기대 낱말 바꿈), `run::fx_ask3`의 벤치 시험(`남은 시간 약 2초 · 엔진 시계`, `status:info.svg:사람의 답을 기다림 · 질문`이 그려지고 경고 아이콘은 없음). `hbstudio` `fx_ask2`의 기대 낱말도 바꿨다.
  - 변이(돌려서 확인): 머리를 경고 아이콘으로 돌리면 벤치 시험이 실패한다.
- **C4(계약 글).** `hbs_cli.md` FX-ASK3에 적었다: 시뮬레이션의 한계는 클라이언트만 잰다. `timeout`을 보내지 않는 클라이언트면 사람의 답이나 정지, 제어 상실, 세션의 끝까지 기다리고, 엔진 쪽 상한은 없다. 앱의 모델은 늘 잰다. `hbs_runs.md`에도 적었다.

## 수용 기준별 근거

| 기준 | 시험 | 잡는 변이 |
|---|---|---|
| 1. 공통 4절 | 위 "변경 요약"의 지적마다 | 위 "변이" |
| 2. F1·C2: 앱의 벤치 꼴 실행(창 없는 gpui) | `hbs_view_run` `run::fx_ask3::a_bench_line_the_engine_ended_shows_its_end_without_a_notice`: 실행 패널, 실행 모델, station, 재생 상대 엔진(`tests/run/bench-person.peer`, 심장박동은 aside), `RunTarget::Bench { session: 7 }`. 아무도 답하지 않은 첫 물음은 모델의 한계에서 알림 없이 끝이 `timeout`이다. 클릭한 [확인]의 늦은 답은 알림 없이 `지시 · 운영자 응답 시간 넘김`이다. 보낸 줄이 대본의 줄이다 | 거부를 알림으로 냄(돌려서 확인), 머리 아이콘(돌려서 확인) |
| 3. F4의 세 갈래 | (a) `runs::fx_ask3::a_refused_answer_lets_the_question_take_an_answer_again_and_keeps_its_limit`, (b) `runs::fx_ask3::a_limit_reached_while_a_refused_answer_was_on_its_way_sends_timeout`, (c) `run_bridge::person::tests::an_answer_pending_at_the_runs_end_is_refused_as_the_runs_end` | 셋 다 돌려서 확인 |
| 4. 작업공간 전체 짓기 | `.\tools\cargo.ps1 check --workspace --all-targets --all-features --locked`가 커밋 뒤에 통과(경고 0, 로그 `D:\hbstudio-wt\g1\target\ask3-check.log`) | - |

- 사람, 장비, 스크린샷, sleep, 합성 입력은 쓰지 않았다. 클릭과 Tab(`focus_next`)은 창 없는 gpui 시험의 것이다. 시간은 손 시계(`advance_clock`)와 사건(재생 상대의 `! late`, 심장박동)으로 몰았다.
- 시험은 임시 폴더(`target\testkit`)만 썼다. TCP는 기존 벤치 시험의 127.0.0.1 루프백 재생 상대뿐이다.

## 설계 결정과 이유

1. **엔진 스스로의 답은 끝에 싣는다(`run.person_ended`의 `answer?`).**
   - 패널이 그 줄의 끝을 말하려면 엔진의 말이 필요하다. 모델이 "제 타이머가 섰고 물음이 사라졌다"에서 짐작하면 정지·일시 정지와 가를 수 없다(정직성 1).
   - 엔진의 답일 때만 싣는다. 클라이언트의 답을 받은 끝에 실으면 `person.transcript`의 바이트가 바뀐다.
   - 엔진 쪽은 실행 다리가 기록이 받은 사람의 줄로 안다. 받은 답은 그 줄을 적기 전에 물음을 닫으므로, 열린 물음 동안 적힌 그 step의 줄은 엔진 스스로의 끝이다.
2. **늦은 답은 거부(`person_answer_late`)다.** 사람의 답은 받히지 않았다(기록은 `timeout`). 그래서 접수 답이 아니라 까닭 있는 거부가 정직하다. 다리는 엔진에 넣은 답과 그 효과의 사람의 줄을 견주어 안다(`now >= until`을 다리가 따로 셈하지 않는다).
3. **"물음이 끝남"은 표 하나다.** wire의 `PersonRefusal`(철자, 종류, `asking_ended`)을 엔진(다리, 제어 소유자)과 클라이언트(`person_asking_ended`)가 같이 쓴다. 모델은 wire 철자를 모른다.
4. **끝난 물음의 거부 뒤 걸린 답은 그대로 둔다.** 끝(사건이나 실행의 끝)이 곧 오고, 그동안 답 단추는 꺼져 있다. 다시 켜면 또 거부될 누름만 생긴다.
5. **모델의 `timeout` 접수도 줄의 끝이다.** 시뮬레이션과, 한계 뒤 모델의 `timeout`을 엔진이 받은 벤치에서도 패널이 같은 끝(`운영자 응답 시간 넘김`)을 보인다. 접수 답이 그 뒤의 물음보다 늦게 오는 경우는 마지막 물음의 토큰(`Active::person_last`)으로 가린다.
6. **남은 시간의 시계 이름은 `엔진`이다.**
   - 모델의 시계(`Instant`)는 이 PC의 단조 카운터다. 계약에서 `engine`은 그 카운터이고(`hbs_engine.md` 17.1, 연습·벤치), 벤치의 엔진 시계와 같은 카운터다.
   - 같은 패널의 일시 정지 한계도 `엔진 시계 기준`이다.
   - 시뮬레이션의 가상 시계는 묻는 동안 서므로 쓸 수 없다. ux 3절에 새 이름을 더하지 않았다(판정).
7. **F3은 `Option` 기한으로 드러낸다.** 받은 때를 기한으로 쓰지 않는다. 지금은 닿지 않는 길이라 wire의 한계 검사와 단위 시험으로 박았다.
8. **F2는 순위를 상수로 이었다.** 중단점 목록이 차지하는 자리 수(`TAB_STOPS`)를 목록이 정하고, 패널이 그 뒤에 답 단추를 둔다.
9. **C1의 시험은 실제 엔진으로 박았다.** 검토가 시험이 없다고 적은 "묻는 동안의 일시 정지와 재개"를 함께 본다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2519 file(s) from 71 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 778 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 첫 실행(`D:\hbstudio-wt\g1\target\ask3-gate1.log`)은 format에서 실패했다(새 시험 파일 하나의 fmt). fmt 뒤 다시 돌려 통과했다(`D:\hbstudio-wt\g1\target\ask3-gate2.log`).
- 선택된 크레이트(`hbs_cli`, `hbs_engine_client`, `hbs_runs`, `hbs_view_run`, `hbs_wire`, `hbstudio`, `hbs_simhost`, `hbs_bench`)의 시험 1724개가 통과했고 실패는 0이다.
- 통과한 작업 트리 그대로 커밋했다(dfdbf0d3). 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

- **공개 표면에서 넓힘이 아닌 것.** 쓰는 곳은 모두 범위 안이고 고쳤다. 작업공간 짓기가 통과한다.
  - `hbs_wire::control::PersonEnded`에 필드 `answer`(구조체 리터럴에 필요).
  - `hbs_runs::PersonWait::deadline`이 `Option<Instant>`, `left()`가 `Option<Duration>`.
  - `hbs_runs::RunView`에 필드 `person_end`.
- **넓힌 것.**
  - `hbs_wire::control::PersonRefusal`
  - `hbs_engine_client::ClientError::person_asking_ended`
  - `hbs_runs::{PersonEnd, person_deadline}`
  - `hbs_view_run::PersonEndFrame`, `RunPanel::person_end`
- **새 fixture(손으로 씀, `fixtures/README.md`는 고치지 않음).**
  - `fixtures/s9/operator/bench-person.transcript`(`hbs-transcript 1 control`).
    - 내용: 벤치 실행의 물음 둘(엔진 시계, 한계 2 s). 엔진이 스스로 끝낸 첫 물음(끝 `answer` `timeout`)과 그 뒤 클라이언트 `timeout`의 `no_person_asking`, 둘째 물음의 늦은 `confirmed`와 `person_answer_late`, 끝 `answer` `timeout`, finished, shutdown.
    - 읽는 시험: `hbs_wire` `control::person`, `hbs_engine_client` `person`, `hbs_runs` `runs::fx_ask3`.
  - 기존 fixture는 바꾸지 않았다.
  - 시험 폴더 안의 손 대본 셋: `crates/hbs_runs/tests/runs/refused-answer.peer`, `crates/hbs_runs/tests/runs/late-refusal.peer`, `crates/hbs_view_run/tests/run/bench-person.peer`.
- **새 화면 라벨(영어 / 한국어).** 새 상태 낱말은 없다.
  - `About {} s left · {} clock` / `남은 시간 약 {}초 · {} 시계`(앞 판 `· Real time` / `· 실제 시간`을 대신함, 시계 낱말은 `엔진` / `Engine`)
  - `Time left · Unavailable (limit cannot be measured)` / `남은 시간 · 쓸 수 없음(한계를 잴 수 없음)`
  - 줄의 끝 머리 `{} · {}`(기존 낱말 `질문`/`지시`와 `운영자 응답 시간 넘김`)
  - 모델의 오류 글 `The limit of the person line cannot be measured on this clock · {nanos} ns left` / `사람의 줄의 한계를 이 시계로 잴 수 없음 · 남은 길이 {nanos} ns`
- **계약 문서.** 다룬 절만 고쳤다.
  - `hbs_wire.md`: 25.1.2의 문장들, 하위 절 25.1.2.1
  - `hbs_cli.md`: 「엔진 제어의 사람의 줄」의 하위 절 FX-ASK3
  - `hbs_engine.md`: 17.8.1 「제어」의 한 문장
  - `hbs_runs.md`, `hbs_engine_client.md`, `hbs_view_run.md`: 각 FX-ASK2 절 곁의 FX-ASK3
  - `hbstudio.md`: 남은 시간 낱말
  - `hbs_station.md`: 바꿀 것이 없었다.
- **보지 못한 것.**
  - 실제 엔진으로 벤치의 늦은 답(엔진의 `until`과 그 `TimeReached` 사이에 온 답)은 시험하지 않았다. 경쟁이라 결정적으로 만들 수 없다. 다리의 판단은 단위 시험이 보고, 앱 쪽은 재생 상대가 본다.
  - 클라이언트가 이미 끝을 받은 `NotReady` 경쟁도 앱 시험으로는 결정적으로 만들 수 없다. 분류는 손 값 시험과 클라이언트 시험이 본다.
- **소유자 확인 필요.**
  - 실제 창에서 실행 패널 맨 위의 줄의 끝(`질문 · 운영자 응답 시간 넘김`, 경고 아이콘)과 정보 아이콘이 붙은 물음 머리가 어떻게 보이는지.
  - Tab이 답 단추를 중단점 단추 뒤에 지나는 차례가 받아들일 만한지.

## 의존성과 lock 변경
- 없음. 보호 경로도 고치지 않았다. `answer`는 이미 `wire-keys.txt`에 있다.

## 리드에게 요청

1. **C3의 시계 이름 판단.** 시뮬레이션 실행의 남은 시간에도 `엔진 시계`를 쓴다(설계 결정 6). 다만 `hbs_engine.md` 17.1의 표는 시뮬레이터 세션의 "엔진 시계"를 `virtual`로 적는다. 그래서 시뮬레이션에서 `엔진`이 "그 실행의 시계"로 읽힐 수 있다. 이 낱말로 받을지, ux 3절이나 그 표에 한 문장(앱이 재는 실제 시간은 PC의 단조 카운터 `engine`)을 둘지 판단을 청한다. ux.md는 범위 밖이라 고치지 않았다.
2. **설명서(FX-DOC4 몫).** 설명서에 앞 판의 `남은 시간 … · 실제 시간`이나 물음 머리의 경고 아이콘을 적은 곳이 있으면 이 판(`엔진 시계`, 정보 아이콘, 줄의 끝 표시)으로 맞춰야 한다. `docs/` 안에서 grep으로 찾은 곳은 계약 문서뿐이었고 모두 고쳤다.

REPORT FX-ASK3 dfdbf0d3a7b7ece22a0c7a39b1c082e4122dc4aa gate=PASS
