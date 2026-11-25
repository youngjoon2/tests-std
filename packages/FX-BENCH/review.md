# FX-BENCH 검토
- reviewed_commit: 273ff7eb218c23c0c0922f3f6b18718e002957c6 | base: 1903d2fba8bb93d8e1382d7dd6d36a6357bb5f67 | verdict: 수정 필요

## 수행한 검증

- `AGENTS.md`(Rev 16), `brief.md`, `scope.txt`, `report.md`, `packages/FR/fix-common.md`를 읽었다. `git diff 1903d2fb...273ff7eb`의 15파일을 끝까지 읽었다.
- 범위: 바뀐 경로는 모두 `scope.txt`의 `path` 줄 안이다. 보호 경로, `Cargo.toml`, `Cargo.lock`은 바뀌지 않았다. 새 `allow`나 `expect`, 시험 밖 `unwrap`은 없다.
- 작업 트리: `D:\hbstudio-wt\n3`의 HEAD는 273ff7eb이고 깨끗하다. 보고의 절차 사고가 닿은 `D:\hbstudio`도 깨끗하다.
- cargo와 gate는 돌리지 않았다(지시). gate PASS는 보고를 따랐다.
- 코드로 따라간 길:
  - 엔진의 입력 분기: `run.rs`의 `handle`(560–676), `time_reached`(1089–1109), `streamed`(1367–1443), `walk::streamed`(5066–5172).
  - 대기를 버리는 곳: `control.rs` 59–129(Stop, Pause, Resume), `ladder.rs`의 `begin_scoped_safety`(154–403)와 `advance_safety`(561–651).
  - 표본 호출: `walk.rs`의 `serve`, `issue_sample`, `read_call`(2409–2576), 그다음 `guard::read`(guard.rs 672–), 그다음 `Run::emit`.
  - 대기의 끝 검사: `walk.rs` 3212–3268(`Waiting`, `Until`, `Windows`), `command.rs` 623–633(`Waiting::Time`).
  - 호스트: `drive.rs`의 구동 고리(191–367), 효과 처리(521, 564–604), 스트림(988–1044). `run_bridge.rs`의 `Signal::apply`(31–52). `execute.rs` 491–556(drive 오류 뒤의 처리).
- D-26 범위 주장을 확인했다.
  - `hbs_wire/src/knowledge/static_input/device.rs` 388행 이하가 `cat::DeviceType`을 구조체 글자로 짓는다. `DeviceType::groups`는 `Vec<Name>`이다.
  - 다이제스트 `7bab472f`, `bf010071`, `3ae433b5`가 범위 밖 파일에 있다: `crates/hbstudio/tests/run/stop.run.jsonl`, `hbs_wire/tests/stage_two_transcripts/data.rs`, `hbs_cli/src/session.rs`, `hbs_record/src/fixtures/stage3.rs`, `docs/interfaces/hbs_wire.md`.
  - 이름으로 고르는 자리는 그대로다: `arming.rs` 164·166, `guard.rs` 754, `session.rs` 634, `execute.rs` 786, `observation.rs` 562·566.
- `command_interval`: `hbs_bench.md` 32.5절과 `hbs_driver_std/src/worker.rs` 280–330(드라이버가 쓰기 사이 간격을 스스로 지킨다)을 보았다.
- 새 시험마다 잡는 변이:
  - `hbs_catalog` `build::a_symbol_declared_twice_with_one_meaning_is_ambiguous_in_true_words`: 옛 글("서로 다른 뜻으로").
  - `hbs_cli` `fx_bench::an_event_that_decides_the_window_ends_it_on_a_bench`: 스트림 뒤의 `TimeReached`를 뺀 호스트. 10분 대기가 감독기 한도 120 s에 끊긴다.
  - `hbs_engine` `stage_three::fx_bench`의 셋:
    - 앞당김 없음(시간표): 25 ms 늦음에서 공백이 된다.
    - 나눗수 변경(예: 3): 간격 100/75와 표본 10/15 단언이 잡는다.
    - 허용 폭(거리 ≤ p + 여유): 30 ms 늦음이 통과한다.
    - 앞당김의 기준을 물은 순간이 아니라 예정 순간으로 둔 것: 표본 수 10이 13이 된다.
  - 시뮬레이션에 앞당김을 쓴 것은 점 시각 기준 기록이 잡는다.

## 수용 기준 대조

- **공통 4절 1.**
  - D-2 (c), 벤치 폴링 간격, 16.7은 고쳤다. 시험과 변이가 있다.
  - D-26은 "범위 밖이라 요청"이다. 공통 규칙 3절이 허용한다. 범위 주장은 위에서 확인했다.
- **공통 4절 2.** 계약 문서를 다루는 절 곁에서 고쳤다(5.3, 5.3.1, 새 5.3.2, 16.3, `hbs_cli.md`의 새 하위 절, `hbs_catalog.md` 16.7). 단 F3이 있다.
- **공통 4절 3, 4.** 장비, 포트, sleep은 쓰지 않았다. TCP는 `127.0.0.1` 루프백 재생 상대만 쓴다. gate PASS는 보고를 따랐다.
- **지시 1·2(D-26).** 미충족이다(F2). 코드가 바뀌지 않았으므로 std `supply`의 무장은 전과 같다. 그러나 그것은 이름 글자로 고른 결과이고, 선언으로 같아진 것이 아니다.
- **지시 3.**
  - (a) 사건이 줄을 정한 순간 창이 끝난다: 충족. `hbs_cli` `fx_bench`이다. 다만 같은 장치가 F1을 낸다.
  - (b) 여유 안의 늦음, (c) 여유를 넘는 늦음: 충족. 단 시험은 `hbs_engine`의 연습 세션(재생하는 엔진 호스트)에 있다. 벤치 호스트(`drive.rs`)의 늦은 답으로 확인하는 시험은 없다. 지시가 정한 자리 `hbs_cli/tests/fx_bench/`에는 (a)만 있다(계약의 문제 4).
- **리드가 짚은 안전 항목.**
  - **앞당긴 표본의 호출.** 길은 `issue_sample`, `read_call`, `guard::read`, `Run::emit`, `Effect::Call { CheckedCall }`이다.
    - 레벨 읽기만 되고 쓰지 않는다(guard.rs 680, 711).
    - 거부되면 그 줄은 오류다.
    - 가드를 지나지 않는 표본 호출은 없다.
    - 늦음이 없으면 읽기가 약 1/3 는다. 한 연결의 쓰기 사이 간격(`command_interval`)은 드라이버가 그대로 지킨다.
  - **가드를 지나지 않는 길.** `drive.rs`의 변경은 엔진 입력 `TimeReached` 하나만 더한다. 장비 호출은 없다. 새 우회는 찾지 못했다.
  - **간격 규칙과 판정의 정직성.**
    - `add`의 `covered &= distance <= period`와 `for D`의 이어짐(`<= period`)은 그대로다. 허용 폭은 없다.
    - 거리는 전처럼 물은 순간으로 잰다.
    - 가상 시계(`cx.simulated()`)에서는 시간표 그대로다.
    - 어휘는 고정 어휘(판정 불가(관측 공백), 판정 불가(가장자리에 걸침))만 쓴다.
  - **이른 `TimeReached`가 대기를 건너뛰는가.** 엔진이 받는 이른 답은 대기를 줄이지 않는다.
    - `Work::Waiting`은 `now >= due`가 아니면 다시 기다린다.
    - `Until`은 판정되어야 끝난다.
    - `Windows`는 모든 줄이 정해지고 `full` 창이 끝을 지나야 끝난다.
    - 코드 명령의 `Waiting::Time`은 `at <= now`를 본다.
    - 세션 타이머(Wake, kick, 기한)는 따로 돈다.
    - 그러나 호스트의 대기 사본이 낡았을 때의 이른 답은 엔진이 거부한다. 그 거부가 실행을 끊고 안전 경로를 건너뛴다(F1).

## 결함

F1 [차단] `crates/hbs_cli/src/bench/drive.rs` 1029–1035행(스트림 메시지를 넘긴 뒤 `self.wait.take()`가 값을 주면 `TimeReached { now }`). 어긴 요구:
   - `hbs_engine.md` 16.3의 V5: 이른 `TimeReached`는 걸린 `WaitUntil`이 있을 때만 받는다.
   - 지시 판단 4: "대기 중" 스트림 메시지 뒤에 준다.
   - AGENTS 2절 7, 3절: 정지 뒤의 정리와 안전화.

   호스트의 `self.wait`는 엔진이 대기를 버려도 지워지지 않는다.
   - 엔진은 사람의 정지(`SessionControl::Stop`, 콘솔 Ctrl+C 포함), 디버그 일시 정지(`Pause`), 재개(`Resume`)에서 걸린 `Pending::Wait`를 `Nothing`으로 바꾼다(control.rs 91·104·120). 호스트에 알리는 효과는 없다.
   - 호스트가 `self.wait`를 지우는 곳은 `Safe`/`EndAdapter` 효과, 연결 실패, 기록 실패, 세션 복귀뿐이다. `Signal::apply` 뒤에는 지우지 않는다.
   - 보고의 "메시지가 올 때 `self.wait`는 엔진의 걸린 대기와 같다"는 이 상태들에서 사실이 아니다.

   실패 방식(정지): 상황은 다음과 같다.
   - 벤치 실행의 테스트에 10분 사건 창(예: `within 10 min` / `expect cooler.alarm.code == 7`)이나 `wait 30 s`가 있다.
   - 살아 있는 구독(그 창의 사건 줄이나 감시)이 있다.
   - 동작이 있는 `teardown`이 있다.
   - 창 동안 Ctrl+C로 정지하고, 정리의 호출이 걸린 동안 장비가 스트림 메시지를 하나 보낸다.

   코드상 관찰은 다음과 같다.
   - 호스트가 `Stream`을 넘긴다. 엔진은 받는다(`Pending::Call`).
   - 호스트가 낡은 `self.wait`를 보고 `TimeReached { now }`를 준다.
   - 엔진의 `time_reached`가 걸린 호출을 `Nothing`으로 바꾸고 `UnexpectedInput("no wait is outstanding")`을 낸다.
   - `drive()`가 그 오류로 끝난다. `execute.rs`가 "벤치 실행 중단"(`IncompleteBench`)으로 끝낸다.
   - 정리 호출의 줄, 엔진의 안전 요청·확인 읽기·끝 상태 줄, 꼬리가 기록되지 않는다.
   - 장비는 드라이버의 EOF 안전 계획(확인 없음)에만 맡겨진다.

   실패 방식(일시 정지): 감시 없이 그런 창에서 디버그 일시 정지를 한다. 일시 정지 중 스트림 자료는 설계상 계속 온다(`hbs_engine.md` 17.8). 그 첫 메시지가 같은 오류로 실행을 끊는다.

   기대: 전처럼 메시지는 기록되고, 엔진이 버린 대기에는 `TimeReached`를 주지 않는다. 정리와 엔진의 안전화가 돌고 끝 상태가 기록된다.

   이 변경 전에는 낡은 대기가 자기 `at`에만 울렸다. 10분 사건 창이면 정리 동안 울리지 않았다. 이 변경 뒤에는 어느 스트림 메시지든 곧 울린다. 정지·일시 정지 중 대기와 스트림 메시지를 함께 다루는 시험은 없다.

F2 [주요] D-26(지시의 수용 기준 1·2). 어긴 요구: 지시 판단 1–3. 보호와 워치독의 뜻이 타입 파일 선언에서 와야 한다.
   실패 방식 1: 팩 타입에 선언 없는 보통 그룹 `protection`이나 `watchdog`이 있다. 무장과 가드는 그것을 여전히 보호와 워치독으로 다룬다(`arming.rs` 164·166, `guard.rs` 754, `session.rs` 634, 벤치 호스트 `execute.rs` 786, `observation.rs` 562·566). 기대는 보통 그룹이다.
   실패 방식 2: 다른 이름의 그룹에 보호를 선언할 길이 없어 보호로 다뤄지지 않는다. `protects` 키도 없다.

   원인은 범위다. 판단대로 하면 범위 밖 `hbs_wire`의 구조체 글자와 범위 밖 다이제스트 파일이 반드시 바뀐다. 위에서 확인했다. 그래서 구현 에이전트가 고치지 않고 요청한 것은 공통 규칙 3절에 맞다. 푸는 것은 리드의 범위 결정이다(계약의 문제 2).

F3 [경미] `docs/interfaces/hbs_engine.md` 16.3절(614행). 계약 문서가 자기와 어긋난다.
   - 원래 문장 "그래서 시뮬레이션 실행에서는 창이 사건의 순간에 끝나고(V3), 벤치에서는 대기가 그 끝까지 간다. 그것은 계약 32의 취소할 수 있는 대기가 푼다"가 남아 있다.
   - 바로 뒤의 괄호 "(FX-BENCH: … 벤치에서도 창이 그 사건의 순간에 끝난다)"가 그 반대를 말한다.

   실패 방식: 16.3절만 읽는 사람은 벤치의 창이 대기 끝까지 간다는 문장과 사건의 순간에 끝난다는 문장을 함께 받는다. 기대는 지금 동작 하나만 적는 것이다.

F4 [경미] `crates/hbs_engine/src/judge.rs` `Line::sample`의 `Cadence::Ahead`와 `hbs_engine.md` 5.3.2절. 바뀐 벤치 동작이 계약과 보고에 없다.
   - 벤치와 연습에서 줄의 다음 순간은 그 줄을 물은 순간 + 0.75p다.
   - 읽기에 시간이 걸리면 한 창의 줄들은 첫 순간(d)과 끝(je) 사이에서 같은 표본 순간을 갖지 않는다.

   실패 방식: 상황은 다음과 같다.
   - 벤치 창에 `always a.x == on`과 `expect a.y == 1`이 있다. 주기가 같고, 읽기는 r > 0이고, `on fail stop`이다.
   - `always`가 셋째 표본에서 실패한다.

   코드상 관찰은 다음과 같다.
   - `stopping`은 그 줄의 순간(instant_A)이다.
   - `expect`의 다음 순간은 instant_A + r이라 `serve`가 같은 순간의 읽기로 찾지 않는다. 곧 `stop_now`이고 `expect`는 미평가(앞의 실패)다.
   - 바뀌기 전 벤치에서는 두 줄이 같은 예정 순간을 가졌다. 5.5절("그 표본 순간의 남은 읽기를 마친 뒤 멈춘다")대로 `expect`도 읽고 판정했다.

   기대: 이 차이를 5.3.2절(또는 5.5절)과 보고가 적는다. 아니면 같은 회차의 읽기를 지킨다. 어느 쪽이든 그것을 박는 시험이 있다.

## 계약의 문제

1. **대기를 거두는 효과가 없다(F1의 뿌리).**
   - 엔진 계약에는 엔진이 낸 `WaitUntil`을 거뒀다고 호스트에 알리는 것이 없다. Stop, Pause, Resume, 안전 사다리의 시작이 말없이 `Pending::Wait`를 버린다. 그래서 호스트의 사본은 정확할 수 없다.
   - 같은 뿌리로, 바뀌기 전 코드에도 짧은 폴링 대기의 `at`이 정지 뒤 정리 호출 동안 지나면 같은 `UnexpectedInput`이 난다(코드 읽기로 본 것, 이 차이 밖).
   - 이 차이 밖의 관찰이 하나 더 있다. 권한 대기(통전 전의 계획 저장, 엔진 `pending`이 `Nothing`) 동안 온 `Stream`은 `streamed`의 `lost_place`(run.rs 1384–1387)로 엔진 오류다.
   - 리드가 따로 볼 일이다.
2. **D-26의 범위.** 판단 1–2(모델 `DeviceType`의 그룹에 값, std 판 올림)는 이 꾸러미의 범위로 할 수 없다. 보고의 "리드에게 요청" 1의 목록은 사실이다. 범위를 넓힌 꾸러미가 필요하다.
3. **"드라이버가 선언한 최소 읽기 간격"(판단 5).**
   - `hbs_bench.md` 32.5절은 기술 파일의 `command_interval`을 "선언한 최소 간격"이라 부른다(한 연결의 명령 사이).
   - 구현은 이것을 읽기 간격이 아니라고 보고 비율만 썼다. 5.3.2절에 "최소 읽기 간격을 선언하는 키는 … 기술 파일에도 없다"고 적었다.
   - 장비 쪽으로는 드라이버가 그 간격을 지키므로 명령이 더 촘촘해지지 않는다. 다만 엔진이 기록하는 물은 순간(`at.start`)은 그보다 촘촘할 수 있다. 드라이버는 교환 구간 안에서 쓰기를 늦춘다.
   - 이것이 판단 5가 말한 선언인지 리드가 정할 일이다.
4. **"재생하는 벤치 호스트"와 시험의 자리.**
   - 늦음 시험(3 (b)(c))은 `hbs_engine`의 연습 세션에 있다. 실제 드라이버와 루프백으로는 늦음을 정할 수 없다는 구현의 이유는 맞다.
   - 지시가 정한 `hbs_cli/tests/fx_bench/`에는 (a)만 있다.
   - 리드가 이 대체를 받는지 정할 일이다.
5. **벤치의 사건 `expect`.**
   - D-2 (c) 시험은 알람이 정한 판정을 판정 불가(가장자리에 걸침)로 박는다. 보고의 "남은 것" 2, `hbs_engine.md` 16.4의 E3다.
   - 리드가 보고의 요청 3을 정하면 이 단언도 바뀌어야 한다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않았다. 시험 결과와 변이 확인은 보고를 따랐다.
- F1과 F4는 코드 읽기로 정한 실패 방식이다. 시험으로 재현하지 않았다.
  - 정지 뒤 감시를 닫는 장벽(`Mark`)이나 구독 교환 동안에도 같은 일이 나는지는 따라가지 않았다.
  - 대화형(엔진 제어) 벤치 세션에서 drive 오류 뒤의 처리는 따라가지 않았다. 구동 고리는 같다.
- 실장비 Windows 타이머의 늦음이 주기의 1/4(std 100 ms 주기에서 25 ms) 안에 드는지는 장비 없이 확인할 수 없다. 4단계 몫이다.

REVIEW FX-BENCH 273ff7eb218c23c0c0922f3f6b18718e002957c6 verdict=수정 필요
