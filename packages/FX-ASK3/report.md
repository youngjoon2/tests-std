# FX-ASK3 보고
- rev: 16 | package: FX-ASK3 | status: done
- branch: pkg/FX-ASK3 | commit: 978086457e625e80353ef51b2e6317fb409daff0 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**수정 회차 1 (`fix.md`). 커밋 97808645 하나를 보고한 커밋 dfdbf0d3 위에 더했다.**

- **F1 [주요] main과의 충돌: 고쳤다.**
  - 새 base `a5e720f24604a8e3703d52dde634176d75817a19`(main, FX-DOC4)를 가지에 `git merge --no-ff`로 병합했다. fetch, rebase, 보고한 커밋 다시 쓰기는 하지 않았다.
  - 충돌은 `docs/interfaces/hbs_engine.md` 17.8.1 한 곳뿐이었다. 편집 도구로 풀었고 두 쪽의 새 글을 모두 남겼다.
    - 「제어」: 이 꾸러미의 C1 문장(엔진 시계로 그대로, 시뮬레이션은 재개마다 클라이언트가 처음부터 잼).
    - 「명령줄 호스트」: FX-DOC4의 문장(엔진 모드는 `run.person_asked`·`run.person_answer`·`run.person_ended`로 묻는다, `hbs_wire.md` 25.1.2절 링크).
  - main에서 온 나머지 파일(`docs/design/README.md`, `docs/interfaces/hbs_workspace.md`, `docs/manual/README.md`, `docs/spec/ux.md`, `fixtures/README.md`, `fixtures/s4/control/protection.peer` 지움)은 충돌 없이 그대로 들어왔다. 범위 밖 파일을 편집 도구로 고친 것은 없다.
  - 병합한 트리의 확인:
    - 작업공간 전체 짓기 `.\tools\cargo.ps1 check --workspace --all-targets --all-features --locked`가 통과했다(경고 0, 로그 `D:\hbstudio-wt\g1\target\ask3-r1-check.log`).
    - 새 범위 파일(base a5e720f2)로 돌린 핵심 gate가 통과했다(아래). 바뀐 경로 39개가 모두 범위 안이다.
- **요청 1·2의 판단(fix.md):** 받았다. 코드와 문서는 이 회차에서 더 바꾸지 않았다(ux 3절과 설명서는 FX-DOC5의 몫).

**회차 0의 내용 (커밋 dfdbf0d3).** 지적 ID마다 한 일이다. 모두 고쳤다. "돌려서 확인"은 편집 도구로 변이를 넣어 시험이 실패하는 것을 보고 되돌린 것이다.

- **F1 고침.** 엔진이 이미 끝낸 물음에 간 답의 거부는 오류 알림이 아니고, 패널이 그 줄의 끝을 보인다.
  - wire: `run.person_ended`에 선택 멤버 `answer?`(엔진 스스로 그 줄에 준 답, 지금은 `timeout`). 없으면 바이트에 없다: `person.transcript`의 바이트 그대로다. 거부 까닭의 닫힌 표 `control::PersonRefusal`(철자, 오류 종류, `asking_ended`).
  - 엔진: 실행 다리가 연 물음 동안 기록이 그 step의 사람의 줄을 받으면(`RunBridge::recorded`) 그 답을 끝에 싣는다.
  - 클라이언트: `ClientError::person_asking_ended()`(`NotReady`, `invalid_request`의 `no_person_asking`·`person_run_ended`·`person_answer_late`).
  - 모델: 그 거부에 `RunsEvent::ControlError`를 내지 않는다. `RunView::person_end`(`PersonEnd { asked, answer }`)가 사람의 답 없이 끝난 마지막 물음과 그 답을 지닌다. 다음 물음과 실행의 끝이 지운다.
  - 패널: `RunPanel::person_end()`(`PersonEndFrame`)가 `질문 · 운영자 응답 시간 넘김`을 경고 아이콘과 함께 보인다.
  - 시험:
    - `hbs_view_run` `run::fx_ask3::a_bench_line_the_engine_ended_shows_its_end_without_a_notice`
    - `hbs_runs` `runs::fx_ask3::a_bench_asking_the_engine_ended_is_no_error_and_its_end_stands`
    - `hbs_engine_client` `person::a_bench_answer_to_an_ended_asking_is_refused_as_its_end`, `person::the_refusals_that_end_an_asking_are_the_wire_tables`
    - `hbs_cli` `run_bridge::person::tests::the_engines_own_end_of_an_asking_names_its_answer`
    - 실제 엔진 `bench_run::interactive::person::a_bench_run_asks_the_person_and_its_limit_ends_on_the_engines_clock`
  - 돌려서 확인:
    - "물음이 끝남" 갈래를 지우면 `hbs_runs`·`hbs_view_run` 시험이 실패한다.
    - `recorded` 연결을 끊으면 단위 시험과 실제 엔진 시험이 실패한다.
- **F2 고침.** Tab 순위를 상수로 이었다: 자신 `+0..8`, [결과 보기] `+9`, 중단점 목록과 단추 `+10..13`(`breakpoints::TAB_STOPS`), 답 단추 `+14`, `+15`.
  - 시험: `hbs_view_run` `run::fx_ask3::the_answers_of_a_question_take_their_own_places_in_the_tab_order`.
  - 돌려서 확인: 답 단추가 `+11`이면 `[0, 1, 2, 10, 11, 11, 12, 12, 13]`으로 실패한다.
- **F3 고침.** `unwrap_or(received)`를 지웠다.
  - `PersonWait::deadline: Option<Instant>`, `left() -> Option<Duration>`, `person_deadline`.
  - 기한을 지을 수 없으면 타이머와 `timeout`이 없고, `ControlError`가 까닭을 말한다. 패널은 `남은 시간 · 쓸 수 없음(한계를 잴 수 없음)`이다.
  - wire가 `until_ns - at_ns > limit_ms`와 ns로 셀 수 없는 한계를 읽기·쓰기에서 거부한다. 그래서 지금은 닿지 않는 길이고, 시험으로 박았다.
  - 시험: `hbs_runs` `runs::fx_ask3::a_deadline_the_clock_cannot_hold_is_none_and_no_other_instant`, `hbs_view_run` `person::tests::the_time_left_is_whole_seconds_rounded_up_on_the_engine_clock`, `hbs_wire` `control::person::an_asking_whose_wait_is_longer_than_its_limit_is_refused`.
- **F4 고침.**
  - (a) `hbs_runs` `runs::fx_ask3::a_refused_answer_lets_the_question_take_an_answer_again_and_keeps_its_limit`. 돌려서 확인.
  - (b) `runs::fx_ask3::a_limit_reached_while_a_refused_answer_was_on_its_way_sends_timeout`(`! late`와 심장박동). 돌려서 확인.
  - (c) `hbs_cli` `run_bridge::person::tests::an_answer_pending_at_the_runs_end_is_refused_as_the_runs_end`. 돌려서 확인.
  - `hbs_wire.md` 25.1.2의 `person_run_ended` 문장을 코드에 맞췄다.
- **F5 고침.** `run_bridge::debugger_holds` 한 함수를 `session.rs`와 `bench/drive.rs`가 같이 쓴다. `DebugPhase`를 와일드카드 없이 가르므로 새 상태가 생기면 이 한 곳에서 정해야 짓는다.
  - 이 지적만 보는 시험은 없다. 판단의 행동은 기존 시험과 아래 C1 시험이 본다.
- **C1(동작을 받음).** 계약 글을 고쳤다: `hbs_wire.md` 25.1.2, `hbs_engine.md` 17.8.1, `hbs_cli.md`·`hbs_runs.md`의 FX-ASK3.
  - 동작을 박는 실제 엔진 시험: `hbs_cli` `fx_ask2::a_simulated_line_asked_again_after_a_pause_has_its_whole_limit_left`.
- **C2 고침.** 한계 뒤에 온 답은 `invalid_request`/`person_answer_late`로 거부하고, 끝이 `answer` `timeout`을 싣는다.
  - 새 손 대화록 `fixtures/s9/operator/bench-person.transcript`, `hbs_wire.md` 25.1.2.1.
  - 시험: `run_bridge::person::tests::a_late_answer_is_refused_and_its_end_names_the_engines_answer`(돌려서 확인), 앱 쪽 `hbs_view_run` 벤치 시험(한계 뒤 [확인] 클릭).
- **C3 고침.**
  - (a) 남은 시간을 `남은 시간 약 <n>초 · 엔진 시계` / `About <n> s left · Engine clock`으로 썼다.
  - (b) 머리를 정보 아이콘으로 그렸다.
  - 시험: `hbs_view_run` 단위 시험, `run::fx_ask2`, `run::fx_ask3`, `hbstudio` `fx_ask2`의 기대 낱말. 아이콘은 돌려서 확인했다.
- **C4(계약 글).** `hbs_cli.md` FX-ASK3와 `hbs_runs.md`에 적었다: 시뮬레이션의 한계는 클라이언트만 잰다. `timeout`을 보내지 않는 클라이언트면 정지 등이 올 때까지 기다리고, 앱은 늘 잰다.

## 수용 기준별 근거

| 기준 | 시험 | 잡는 변이 |
|---|---|---|
| 회차 1 F1: 병합한 트리 | 충돌 없는 트리(마커 0). 작업공간 짓기 통과. 새 base로 돌린 핵심 gate 통과(시험 1724개, 실패 0) | 두 쪽 중 하나를 버리는 풀이(diff로 확인: 17.8.1의 「제어」에 C1 문장, 「명령줄 호스트」에 FX-DOC4 문장) |
| 공통 4절 | 회차 0의 지적마다(위) | 위 "돌려서 확인" |
| F1·C2: 앱의 벤치 꼴 실행 | `hbs_view_run` `run::fx_ask3::a_bench_line_the_engine_ended_shows_its_end_without_a_notice`(실행 패널, 모델, station, 재생 상대 엔진 `tests/run/bench-person.peer`, 창 없는 클릭) | 거부를 알림으로 냄, 머리 아이콘 |
| F4의 세 갈래 | (a)·(b) `hbs_runs` `runs::fx_ask3`, (c) `hbs_cli` `run_bridge::person::tests` | 셋 다 돌려서 확인 |
| 작업공간 전체 짓기 | 병합한 트리에서 통과(`target\ask3-r1-check.log`) | - |

## 설계 결정과 이유

- **회차 1: 병합 커밋으로 더했다.** 보고한 커밋을 다시 쓰지 않으려는 것이다(fix.md가 허용한 `git merge`).
  - 충돌한 두 줄은 서로 다른 글머리(「제어」, 「명령줄 호스트」)다. 그래서 두 새 글을 그대로 나란히 두었고, 문장은 고치지 않았다.
- **회차 0의 결정:**
  1. 엔진 스스로의 답은 `run.person_ended`의 `answer?`에 싣는다. 클라이언트의 답을 받은 끝에는 싣지 않는다. 그래야 앞 바이트가 그대로다.
  2. 늦은 답은 까닭 있는 거부(`person_answer_late`)다. 기록이 `timeout`이기 때문이다.
  3. "물음이 끝남"은 wire의 `PersonRefusal` 표 하나로 엔진과 클라이언트가 같이 쓴다.
  4. 끝난 물음의 거부 뒤에는 걸린 답을 두고, 단추는 끝이 올 때까지 꺼져 있다.
  5. 모델의 `timeout`을 엔진이 받은 것도 줄의 끝이다. 늦게 온 접수 답은 마지막 물음의 토큰으로 가린다.
  6. 남은 시간의 시계 이름은 `엔진`이다(PC의 단조 카운터. fix.md가 받았다).
  7. F3은 `Option` 기한으로 드러낸다. 지금은 닿지 않는 길이라 wire 검사와 단위 시험으로 박았다.
  8. Tab 순위는 상수로 이었다.
  9. C1은 실제 엔진 시험으로 박았다.

## gate 출력
```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\FX-ASK3\scope.txt base=a5e720f24604a8e3703d52dde634176d75817a19; 39 changed path(s)
[gate] Paths: 39 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2519 file(s) from 71 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 778 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 커밋 97808645(병합)의 트리로 돌렸다. 로그는 `D:\hbstudio-wt\g1\target\ask3-r1-gate.log`다.
- 시험 1724개가 통과했고 실패는 0이다. 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

- 회차 1에는 새로 생긴 것이 없다. 아래는 회차 0의 그대로다.
- **공개 표면에서 넓힘이 아닌 것.** 쓰는 곳은 모두 범위 안이라 고쳤다.
  - `hbs_wire::control::PersonEnded`에 필드 `answer`
  - `hbs_runs::PersonWait::deadline`이 `Option<Instant>`, `left()`가 `Option<Duration>`
  - `hbs_runs::RunView`에 필드 `person_end`
- **넓힌 것.**
  - `hbs_wire::control::PersonRefusal`
  - `ClientError::person_asking_ended`
  - `hbs_runs::{PersonEnd, person_deadline}`
  - `hbs_view_run::PersonEndFrame`, `RunPanel::person_end`
- **새 fixture(손으로 씀, `fixtures/README.md`는 고치지 않음).**
  - `fixtures/s9/operator/bench-person.transcript`(`hbs-transcript 1 control`).
    - 담는 것: 벤치 실행, 엔진 시계, 한계 2 s의 물음 둘. 엔진이 스스로 끝낸 첫 물음(끝 `answer` `timeout`)과, 그 뒤 클라이언트가 보낸 `timeout`의 `no_person_asking`. 둘째 물음에 늦게 온 `confirmed`의 `person_answer_late`(끝 `answer` `timeout`). 그다음 finished, shutdown.
    - 읽는 시험: `hbs_wire` `control::person`, `hbs_engine_client` `person`, `hbs_runs` `runs::fx_ask3`.
  - 시험 폴더의 손 대본: `crates/hbs_runs/tests/runs/refused-answer.peer`, `crates/hbs_runs/tests/runs/late-refusal.peer`, `crates/hbs_view_run/tests/run/bench-person.peer`.
  - 기존 fixture는 바꾸지 않았다.
- **새 화면 라벨(영어 / 한국어).** 새 상태 낱말은 없다.
  - `About {} s left · {} clock` / `남은 시간 약 {}초 · {} 시계`
  - `Time left · Unavailable (limit cannot be measured)` / `남은 시간 · 쓸 수 없음(한계를 잴 수 없음)`
  - 줄의 끝 머리 `{} · {}`(기존 낱말을 이음)
  - 모델의 오류 글 `The limit of the person line cannot be measured on this clock · {nanos} ns left` / `사람의 줄의 한계를 이 시계로 잴 수 없음 · 남은 길이 {nanos} ns`
- **보지 못한 것.** 둘 다 경쟁이라 결정적으로 만들 수 없다.
  - 실제 엔진으로 벤치의 늦은 답(엔진의 `until`과 `TimeReached` 사이)은 보지 않았다.
  - 클라이언트가 이미 끝을 받은 `NotReady` 경쟁을 앱 시험으로 보지 않았다.
- **소유자 확인 필요.**
  - 실제 창에서 줄의 끝 표시(`질문 · 운영자 응답 시간 넘김`, 경고 아이콘)와 정보 아이콘이 붙은 물음 머리.
  - Tab 차례에서 답 단추가 중단점 단추 뒤에 오는 것.

## 의존성과 lock 변경
- 없음. 보호 경로는 고치지 않았다(병합으로 main의 파일이 들어왔을 뿐이다).

## 리드에게 요청
- 없음. 회차 0의 요청 1·2는 fix.md의 판단대로다(FX-DOC5).

REPORT FX-ASK3 978086457e625e80353ef51b2e6317fb409daff0 gate=PASS
