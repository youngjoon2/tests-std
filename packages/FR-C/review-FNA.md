# FR-FNA 검토
- tree: 39564011ee8202f2904c0059cf4ccd29016b61b4 | lens: FNA | reviewer: claude

## 수행한 검증
- 읽은 문서: `AGENTS.md`, 설계 README와 0·1·2·3·5·6·7·8장, `docs/spec/requirements.md`(1~3장), `docs/spec/glossary.md`와 `ux.md`의 판정 낱말, 설명서의 정지·실행 상태 절(`docs/manual/README.md` 1237~1351행). 계약은 `hbs_engine.md`(5, 6, 16.11~16.12, 17.2~17.14), `hbs_record.md`(6.3, 20~21, 사건 표), `hbs_plan.md`(3.6, 4.10, 4.12, 4.13.1, 계약 39), `hbs_script.md`(4.1~4.5), `hbs_catalog.md` 23.6이다.
- 읽은 코드: `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_sim`, `hbs_simhost`, `hbs_debug`의 src. fixture를 뺀 약 7만 줄이다.
  - 읽기는 다섯 갈래로 나눴다: 스크립트, 계획, 엔진 판정, 가드와 사다리, 기록·시뮬레이션·디버그. 각 갈래는 읽기 전용 보조 검토가 먼저 훑었다.
  - 아래 지적은 모두 내가 해당 코드 줄을 직접 다시 읽고 확인한 것이다. 확인하지 못한 후보는 지적에서 빼고 마지막 절에 두었다.
  - 도달 여부를 보려고 호스트 쪽 일부를 함께 읽었다: `crates/hbs_cli/src/bench/drive.rs`, `crates/hbs_cli/src/session.rs`, `crates/hbs_cli/src/run.rs`, `crates/hbs_cli/src/run_bridge.rs`.
- 돌린 것: git과 grep 같은 읽기 명령만 썼다. cargo, gate, exe, GUI는 돌리지 않았다. 파일은 하나도 고치지 않았다.

## 지적

FR-FNA-1 [차단] [결함] 정리 중 일시 정지한 채 제어를 잃으면 엔진이 멈춰 서고 안전 순서가 돌지 않는다
   위치: `crates/hbs_engine/src/session_run.rs:196-226`(ControlLost의 정리 갈래), `crates/hbs_engine/src/session.rs:711-713`(revoke가 `pause_at`을 지움), `crates/hbs_engine/src/walk.rs:1106-1112`, `crates/hbs_engine/src/run.rs:853-855`
   실패 방식:
   - 상황: 무장한 벤치 실행이 테스트의 `teardown`이나 범위 해제에 있다. 사용자가 일시 정지를 걸었다(`control.rs`의 Pause는 단계를 가리지 않는다). 그 뒤 GUI가 죽거나 심장박동이 끊겨 `ControlLost`가 온다.
   - 관찰: 엔진은 ControlLost 줄을 쓰고 토큰을 거두며 `stops`만 1로 둔다. `paused`는 그대로이고 emergency도 서지 않는다.
   - revoke가 `pause_at`을 지우므로 일시 정지 한계도 다시 오지 않는다. 일시 정지 중의 걷기는 watch가 있을 때만 대기를 내는데, teardown에는 watch가 없다.
   - 그래서 WaitUntil, WakeAt, Safe, Finished가 하나도 나오지 않고 kick도 멈춘다. 벤치 구동 루프에도 이것을 끝낼 별도 기한이 없다.
   - 결과: 전원이 들어간 채 남는다. 시뮬레이션에서도 같은 자리에서 실행이 끝나지 않는다.
   - 기대: 제어 쪽 EOF는 "중단, 안전 순서, 기록 꼬리, 종료"이고, 남은 정리는 절대 기한 안에서 마치고 안전화한다.
   근거: 설계 7장 종료 경로 표(제어 쪽 EOF, 심장박동), 설계 8장(일시 정지 한계 만료는 안전 순서), `hbs_engine.md` 17.3 표의 `ControlLost` 행
   확인: 코드를 읽음(엔진, 그리고 `crates/hbs_cli/src/bench/drive.rs:220-345`의 대기 루프). 실행해 보지 않았다.

FR-FNA-2 [주요] [결함] 사람의 정지가 기록에 남지 않아, 정지한 실행이 통과·종료 코드 0으로 접히고 돌지 않은 테스트가 사라진다
   위치: `crates/hbs_engine/src/walk.rs:1053-1065`, `walk.rs:2579-2583`(이유가 `earlier_error`), `crates/hbs_engine/src/control.rs:161-165`(시뮬레이션의 두 번째 정지는 `leave_all`만 씀), `crates/hbs_record/src/fold.rs:247-301`, `fold.rs:1291-1322`
   실패 방식:
   - 입력: `hbs run`이나 화면 실행으로 테스트 다섯을 돌린다. 첫 테스트에서 `expect` 하나가 통과한 뒤 `wait` 중에 정지한다(정지 단추, Shift+F5, 또는 Ctrl+C. Ctrl+C는 설계 7장에서 Stop이다).
   - 첫 테스트: 남은 판정 줄이 `not_evaluated(earlier_error)`로 기록된다. 오류는 없었다. 범위는 `stopped_on_error`로 떠난다.
   - 남은 테스트 넷: 줄이 하나도 쓰이지 않는다(`tests.next = tests.chosen.len()`).
   - 기록에는 사람이 정지했다는 줄이 없다. 꼬리에도 없고 머리의 선택은 fold가 보지 않는다.
   - 접힌 결과: 첫 테스트는 통과다(미평가에는 무게가 없다). 종료 코드는 0(Clean)이다. JUnit에는 통과한 testcase 하나만 있고 `[run]` 행이 없다. 판정 줄 전에 정지했으면 미평가와 종료 코드 0이다.
   - 시뮬레이션의 두 번째 정지는 판정 줄 없이 범위만 떠나므로 같은 결과다.
   - 실행 중 화면은 `정지 완료`를 보이지만, 결과·이력·내보내기는 기록에서 접으므로 정지가 보이지 않는다.
   - 기대: 정지한 테스트는 `중단`이나 이유가 보이는 상태다. 돌지 않은 선택 테스트는 없는 것이 아니라 돌지 않았다고 보인다. 종료 코드 0이 아니다.
   근거: 설계 7장("0은 돈 테스트에 … 중단이 없고"), 설계 6.7절과 용어집의 `중단`(aborted), `hbs_engine.md` 17.12(Interrupted를 Completed로 바꾸지 않는다), AGENTS 2절 6·7. 계약은 사람의 정지를 기록에 남기는 줄을 정하지 않았다. 어느 쪽이 표지를 가질지는 주도 세션이 정할 일이다.
   확인: 코드를 읽음

FR-FNA-3 [주요] [결함] 첫 정지 뒤 아직 들어가지 않은 step이나 그룹 호출에 판정 줄이 있으면, 꼬리까지 있는 완전한 기록을 fold가 거부한다
   위치: `crates/hbs_engine/src/walk.rs:2624-2639`(계획 경로를 단 미평가 줄, `unrun` 없음), `walk.rs:2653-2670`(setup에서 정지), `crates/hbs_record/src/fold.rs:909-919`
   실패 방식:
   - 입력: `step A`(동작, `wait 1 s`, `expect …`)와 `step B`(`expect …`)가 든 테스트. A의 `wait` 중에 정지한다.
   - 기록: A의 미평가, `leave step:1 stopped_on_error`, 그다음 `[…,step:2]` 경로의 미평가 줄이 이어진다.
   - fold는 이 줄을 "앞에 실패나 오류가 있을 때"만 받는다. 앞서 실패가 없으므로 `Misplaced`로 거부한다.
   - 준비 단계에서 정지하면 `place.context != Body`이므로 늘 거부한다.
   - 결과: `hbs run`은 fold 오류로 종료 코드 4다. 화면 실행은 미완(complete=false)으로 끝난다. 결과 보기와 내보내기가 그 기록을 읽지 못한다.
   - 기대: 정지가 남긴 완전한 기록이 읽히고 결과가 접힌다.
   근거: `hbs_engine.md` 17.12("`Flow::StoppedOnError`는 중단으로 남은 본문이 실행되지 않은 범위에도 사용한다"), 설계 7장("결과는 기록의 투영이다"). `hbs_record.md` 6.5 규칙 8은 본문 실패와 watch 위반만 다루고 정지는 다루지 않는다(계약의 빈틈). 시험 `crates/hbs_record/tests/part_b/mod.rs:1543`이 "실패 뒤에만"을 박아 두었고, 엔진의 정지 시험(`crates/hbs_engine/tests/stage_three/control.rs:83`)에는 판정 줄이 없다.
   확인: 코드를 읽음

FR-FNA-4 [주요] [결함] 판정 줄이 없는 노드의 오류(`wait`, `repeat`, `for each`)가 기록에 아무 줄도 남기지 않아 테스트가 통과로 접힌다
   위치: `crates/hbs_engine/src/walk.rs:3301-3333`(`unfilled`), 호출 자리 `walk.rs:3494-3498`(wait), `walk.rs:3784-3806`(repeat, for each). `NodePhase`는 Teardown과 Command에서만 쓰인다(`walk.rs:1085`, `walk.rs:5096`).
   실패 방식:
   - 입력: `expect main.output == off`(통과), 그다음 `let n = probe.var name="cycles"`(답 2000000 또는 -1), 그다음 안에 판정 줄이 없는 `repeat $n`.
   - `rounds()`가 None이라 노드는 오류다. 판정 줄이 없으므로 아무것도 쓰지 않고 `stopped_on_error`로 떠난다.
   - 결과: 테스트는 통과, 종료 코드는 0이다. 반복은 한 번도 돌지 않았다.
   - 음수 시간 `let d`를 받은 `wait $d`도 같다. 테스트는 미평가와 종료 코드 0이다.
   - 기대: 노드 오류가 NodeError 줄로 남고 테스트는 오류다.
   근거: `hbs_record.md` 사건 표의 `NodeError` 행("판정 줄 없는 wait/repeat/for_each의 오류"), 설계 6.6절(뜻대로 안 되면 오류), AGENTS 2절 6
   확인: 코드를 읽음

FR-FNA-5 [주요] [결함] 벤치·연습 실행의 창 판정이 시뮬레이션의 점 구간만 가정해, 실제 시각에서는 부재 통과와 실패가 나오지 않고 경주한 사건을 버린다
   위치: `crates/hbs_engine/src/judge.rs:603`, `judge.rs:656`(`asked_at_end |= at.start == self.span.end`), `judge.rs:487-488`, `crates/hbs_engine/src/stream.rs:356-360`, `stream.rs:423-451`, `crates/hbs_cli/src/bench/drive.rs:240-243`, `drive.rs:511-517`, `drive.rs:874-877`
   실패 방식:
   - 엔진은 덮임이 온전하려면 창 끝 d+T에 "정확히" 물은 표본을 요구한다.
   - 벤치 호스트는 `WaitUntil(d+T)`가 지난 뒤 자기 시계의 `now`로 TimeReached를 주고, 그 표본의 보낸 순간도 자기 시계로 찍는다. 그래서 물은 순간은 d+T보다 늦고 같아지지 않는다.
   - (a) 폴링 레벨의 판정이 결론을 못 낸다:
     - 창 안 `always`와 `never`, `watch`는 위반이 없으면 언제나 `판정 불가(관측 공백)`다.
     - `expect`와 `expect … for`는 실패하지 못한다.
     - `wait until … timeout`의 시간 초과는 실패가 아니라 판정 불가다. 판정 불가는 본문을 멈추지 않으므로 다음 줄이 조건이 선 것처럼 돈다.
   - (b) 응답과 경주한 사건을 버린다. 예: `uart.send_line …` 아래 `within 1 s` / `expect uart.line contains "v1.2"`. 답 줄이 150 ms에 도착하고 동작의 답이 [105 ms, 200 ms]이면, `early.at != span.start`라서 그 줄은 버려진다.
   - (c) 사건만 있는 창은 300 ms에 판정되어도 3 s 끝까지 기다린다.
   - 기대: 부재 통과는 워터마크가 창 끝을 지나고 표본 간격이 주기 안일 때다. 경주하는 사건도 센다. 창은 줄이 모두 결정되면 끝난다. `wait until`의 시간 초과는 실패다.
   근거: 설계 6.5절(판정 규칙, "응답과 경주하는 사건도 세고", "3초를 다 기다리지 않는다"), 6.6절(`wait until` 시간 초과는 실패). 계약 5.3과 15절 12번("물은 순간이 정확히 d + T")이 이 엄격함을 만들었다. 벤치 시각의 규칙이 계약에 없다(계약의 문제).
   확인: 코드를 읽음(엔진과 벤치 호스트). 엔진 시험은 정확한 시각만 쓴다. 실장비나 연습 세션으로 돌려 보지 않았다.

FR-FNA-6 [주요] [결함] 벤치·연습의 끝 안전화가 확인 읽기의 `실패`와 `지령됨`을 지우고 `알 수 없음`으로 바꾸며, 같은 접속점의 다른 장비까지 막는다
   위치: `crates/hbs_engine/src/ladder.rs:1102-1132`(확인되지 않으면 `out.truncate(before)` 뒤 사다리를 올림), `ladder.rs:462-495`(`unknown_lane`), `ladder.rs:1044-1050`, `crates/hbs_engine/src/judge.rs:743-757`
   실패 방식:
   - (a) 확인 읽기가 `output == on`(선언한 출처, 조건 틀림)이면 `judge::end_state`는 `failed`를 낸다. 사다리가 그 줄을 지운다. 어댑터 종료와 재시작 뒤 T2에서 `unknown`으로 남는다. 세션 경로에서는 `failed`가 끝내 쓰이지 않는다.
   - (b) 되읽기 그룹 없는 릴레이: `state`는 타입의 뿌리 읽기라서 읽기는 나간다. 출처가 약해 `commanded`가 되는데, 그 줄도 지워진다.
     - 그래서 그런 릴레이가 있는 벤치는 실행이 끝날 때마다 그 접속점의 어댑터를 죽이고 다시 띄운다.
     - 끝 상태는 `unknown`이고 종료 코드는 4다.
     - 통전 기록부의 Settle(지령됨)도 쓰이지 않아 의도가 남는다.
   - (c) 재시작한 회차에서 한 장비의 확인이 안 되면, 같은 접속점의 뒤 장비는 확인 읽기 없이 `unknown`이다. 한 장비의 Safe가 실패하면 뒤 장비는 device.safe를 받지 못한다.
   - 기대: 끝 상태는 확인됨 / 지령됨(확인 불가) / 실패 / 알 수 없음 넷을 엔진이 읽은 대로 남긴다. 확인 못 하는 장비는 지령됨에서 의도를 지운다. 한 장비의 실패가 나머지를 막지 않는다.
   근거: 설계 7장(안전 계획과 사다리: "장비 하나의 실패가 나머지를 막지 않는다", 끝 상태표), 설계 3장과 6.7절(되읽기 없는 릴레이는 지령(미확인)), `hbs_engine.md` 5.7과 16.12의 표, 17.10(확인 능력 없는 장비는 지령됨에서 Settle), AGENTS 2절 2·6
   확인: 코드를 읽음. 시험 `crates/hbs_engine/tests/stage_three/positions.rs:647-653`은 `!= Confirmed`만 본다.

FR-FNA-7 [주요] [결함] 안전 위치가 있는 역할에서 `released_by`로 놓는 전원은 읽지 않고 `확인됨`으로 끝나고, 통전 의도도 지워진다
   위치: `crates/hbs_engine/src/run.rs:1171-1186`(`ended_holding`: 안전 위치가 `Reach`가 아닐 때만 "지령만 확인"을 남김), `crates/hbs_engine/src/ladder.rs:643-704`, `ladder.rs:1103-1113`, `ladder.rs:437-459`
   실패 방식:
   - 입력: std `debugger@1` 역할(프로필 `safe = "halt"`)이 `probe.power_on voltage=3.3V`를 쓴다. `power_on`은 `released_by = "power_off"`이고 `power_off`에는 `confirmed_by`가 없다.
   - 끝 안전화의 계획은 [halt, power_off]다. 확인 읽기는 `state == halted` 하나뿐이다.
   - 그 결과로 채널이 `확인됨`이 되고, Settle(Confirmed)가 `power_on`의 통전 의도를 지운다. 목표 전원이 꺼졌는지는 아무도 읽지 않았다.
   - 기대: 놓는 동작이 성공한 몫은 지령됨이고, 확인됨으로 바꾸지 않는다.
   근거: `hbs_engine.md` 17.14("해제가 성공해 … 지령됨으로 끝나며 확인됨으로 바꾸지 않는다"), 설계 7장("확인은 엔진이 직접 읽어서 한다"), AGENTS 2절 5
   확인: 코드를 읽음. `releases.rs` 시험은 안전 위치가 없는 역할만 쓴다.

FR-FNA-8 [주요] [결함] 정리 중에 제어를 잃은 뒤, 이미 받아들인 동작의 사전 읽기 답이 오면 엔진이 정상 답을 오류로 돌려준다
   위치: `crates/hbs_engine/src/session_run.rs:216-222`, `crates/hbs_engine/src/guard.rs:806-810`(`Admitted::next`가 무장을 다시 봄), `crates/hbs_engine/src/walk.rs:4226-4229`(`.map_err(|_| mismatch(..))`)
   실패 방식:
   - 상황: teardown의 줄이 보내기 전에 읽기가 필요하다. 예: 설정값 사전 읽기가 붙은 `main.on`, 또는 신원 읽기가 걸린 destructive 동작. 그 읽기가 걸려 있는 동안 `ControlLost`가 온다.
   - 정리 갈래는 토큰을 거두고 걷기를 잇는다.
   - 읽기 답이 오면 `Admitted::next`가 `effect_refused`를 낸다. 이것이 `ContextMismatch` 엔진 오류로 바뀌어 `handle`이 Err를 돌려준다.
   - 호스트는 엔진 오류로 실행을 끊는다. 엔진의 사다리, 확인 읽기, 끝 상태표가 쓰이지 않는다.
   - 또 토큰을 거둔 뒤 남은 teardown의 setpoint·stimulate·energize 줄은 모두 거부된다. "남은 정리를 마치고"가 이뤄지지 않는다.
   - 기대: 거부는 거부된 동작 줄(5.6절)로 남고 실행은 안전 순서로 간다.
   근거: `hbs_engine.md` 5.6, 17.3 `ControlLost` 행, 8절 10("handle은 … 오류는 엔진을 바꾸지 않는다")
   확인: 코드를 읽음. 호스트가 그 뒤에 무엇을 하는지는 끝까지 따라가지 않았다.

FR-FNA-9 [주요] [결함] 계획이 받아들인 `$이름`·`call` 원천을 엔진이 `wait until`, `watch`, 창에서 처리하지 못한다
   위치: 엔진 `crates/hbs_engine/src/walk.rs:3627-3629`(`wait until`), `walk.rs:1542-1544`과 `walk.rs:1608-1610`(watch), `walk.rs:4133-4137`(창 줄). 계획 `crates/hbs_plan/src/observe.rs:86-113`, `observe.rs:121-147`, `crates/hbs_plan/src/bind.rs:519-531`(사건만 거부)
   실패 방식:
   - `wait until $x == 1 timeout 1 s`나 `watch never $x == 1`: 정적 검사와 계획을 지난다. 실행에서 엔진이 `UnexpectedInput("the run has no step that waits for this input")`를 돌려준다. 실행이 엔진 오류로 끊기고 teardown과 꼬리가 없다.
   - 벤치에서 `wait until call acme.flash_done == true timeout 30 s`도 같다.
   - 창 안의 `expect $v == 3300 mV +- 100 mV`: 원인 없는 `error` 판정 줄을 쓰고, `decided`에 넣지 않아 본문이 멈추지 않는다.
   - 기대: 계획이 그 꼴을 진단으로 거부하거나, 엔진이 그 줄을 돌린다. 오류 판정은 본문을 멈춘다.
   근거: 설계 6.4절(조건의 원천은 읽기, `call`, `$이름`), 6.6절, `hbs_engine.md` 5.5와 8절 10
   확인: 코드를 읽음

FR-FNA-10 [주요] [결함] 약한 출처나 "모름" 낱말의 표본 하나가 창 안 `expect`와 `wait until`을 그 자리에서 끝내고, `wait until`은 조건이 선 것처럼 넘어간다
   위치: `crates/hbs_engine/src/judge.rs:506-517`, `crates/hbs_engine/src/walk.rs:2449-2485`, `walk.rs:3008-3011`
   실패 방식:
   - 입력: `probe.go` 다음에 `wait until probe.state == halted timeout 2 s`. 전이 중 첫 읽기가 선언된 모름 낱말 `unknown`을 돌려준다.
   - 대기가 즉시 판정 불가로 끝난다. 판정 불가는 본문을 멈추지 않으므로 다음 줄(예: `probe.load`)이 곧바로 나간다.
   - `main.on` / `within 3 s` / `expect main.output == on`도 같다. 첫 표본 하나가 `unknown`이면 판정 불가로 끝난다. 뒤 표본이 통과했을 것이다.
   - 기대: `wait until`은 C가 참이 될 때까지 읽고 시간 초과는 실패다. 창 안 `expect`는 구간 안에서 한 번이라도 참이면 통과다. 약한 표본은 그 표본에서만 참도 거짓도 아니다. 사건 줄은 이미 이렇게 한다.
   근거: 설계 6.5~6.7절. 계약 5.3의 규칙 2와 16.25의 5가 즉시 판정을 정했다(계약과 설계가 다름).
   확인: 코드를 읽음

FR-FNA-11 [주요] [결함] 계획은 바이트와 주소 필드의 `contains`, 차례, 범위를 받아들이는데 엔진은 언제나 견줄 수 없음(오류)으로 판정한다
   위치: `crates/hbs_engine/src/judge.rs:134-137`(`contains`는 Text 대 Text만), `judge.rs:175-190`, `crates/hbs_plan/src/observe.rs:353-359`(Bytes의 `contains`를 받음), `observe.rs:305-309`
   실패 방식:
   - 입력: `bus.send …` / `within 500 ms` / `expect bus.frame contains hex"01 02"`(std `can.frame`의 기본 필드 `data`는 bytes).
   - 정적 검사와 계획을 지난다. 실행에서는 맞는 프레임마다 `Incomparable`이라 오류 판정이고 본문이 멈춘다.
   - 주소 필드의 `<`와 `in`도 같다.
   - 기대: 계획이 받은 조건은 통과나 실패로 판정된다. 아니면 계획이 거부한다.
   근거: 설계 6.4절(`contains`), CHK-2·CHK-5(정적 검사와 계획이 같은 뜻), `hbs_engine.md` 5.3 비교 규칙
   확인: 코드를 읽음

FR-FNA-12 [주요] [결함] 머리 줄을 주석으로 바꾸면 그 아래 줄이 앞 형제 블록에 조용히 붙는다
   위치: `crates/hbs_script/src/parse.rs:254-266`, `parse.rs:302-310`
   실패 방식:
   - 입력 A(두 번째 창을 주석으로):
     ```
     test T
       probe.go
         within 1 s
           expect uart.line contains "A"
         # within 2 s
           expect uart.line contains "B"
     ```
     관찰: 마지막 줄이 진단 없이 `within 1 s`의 자식이 된다. 2 s 창의 판정이 1 s 창에서 판정된다.
   - 입력 B: `test T` / `step A` / `main.on` / `  # step B` / `main.off`. 관찰: `main.off`가 step A 안에서 돈다.
   - 탭으로 들여 쓴 깨진 머리 줄 아래의 줄도 같은 길로 앞 블록에 붙는다.
   - 기대: 부모를 잃은 줄은 오류이고 어느 블록에도 붙지 않는다.
   근거: 설계 6.2절("윗줄이 주석이 되거나 깨져서 부모를 잃은 줄"은 오류이고 붙이지 않는다), 6.9절 `orphan-indent`("다른 블록에 붙이지 않았다"). `hbs_script.md` 4.2의 4번과 4.3이 사슬에 부모가 없는 줄로만 좁혔다(계약과 설계가 다름). 시험이 없다.
   확인: 코드를 읽음

FR-FNA-13 [주요] [결함] `duts`에 적은 다른 프로필의 `$dut` 값은 있는지만 보고, 한계·범위·타입은 보지 않는다
   위치: `crates/hbs_plan/src/value.rs:445-525`(`dut`, `dut_missing`: 목록의 프로필은 `holds`만), `crates/hbs_plan/src/action.rs:442-470`(실행 프로필의 묶음과 값만 판정)
   실패 방식:
   - 입력: `duts ecu_a ecu_b`와 `main.set voltage=$dut.var.v limit=1A`. ecu_a는 `v = 12 V`이고 최대 16 V, ecu_b는 `v = 40 V`이고 최대 32 V다.
   - ecu_a로 검사하면 진단이 없다. ecu_b에서 돌리면 가드가 실행 중에 거부한다. 차원이 다르거나 param 범위 밖인 값도 같다.
   - `DiagnosticData::Profile { limit: Some(..) }`를 짓는 코드가 없다.
   - 기대: 목록의 모든 프로필에 대해 `limit-exceeded`, `limit-negative`, `range-exceeded`가 그 프로필 이름과 함께 선다.
   근거: 설계 6.7절("`$dut.` 값의 정적 검사는 목록의 모든 프로필에 대해 돈다"), CHK-6, `hbs_plan.md` 4.12의 `Profile` 데이터와 4.13.1의 `limit-exceeded`·`range-exceeded` 행
   확인: 코드를 읽음

FR-FNA-14 [주요] [결함] 실행 프로필의 절차 파일 안쪽 줄을 다른 목록 프로필의 값으로 검사해 정당한 실행을 막는다
   위치: `crates/hbs_plan/src/expand.rs:516-529`(절차 호출의 안쪽 문맥도 `check: ctx.check.clone()`), `crates/hbs_plan/src/value.rs:497-500`
   실패 방식:
   - 입력: ecu_a의 절차 파일에 `group boot` / `param psu supply` / `psu.set voltage=$dut.var.boot_v limit=1A`가 있다. ecu_b는 자기 절차 파일에 `boot`가 있고 `var.boot_v`는 없다. 테스트는 `duts ecu_a ecu_b`와 `call dut.boot psu=main`이다.
   - ecu_a로 지으면 ecu_a 절차 줄에 `dut-value-missing`(ecu_b)이 서고 호출 줄에 `call-has-errors`가 서서 계획이 거부된다.
   - ecu_a의 절차는 ecu_b와 함께 돌 일이 없다.
   - 기대: `call dut.이름`은 실행 프로필의 절차 파일로 풀리고, 목록의 프로필은 그 그룹이 있는지만 본다.
   근거: 설계 6.8절, `hbs_plan.md` 4.10의 20. 계약의 "목록의 모든 프로필"은 이 경우에 모호하다(주도 세션 판단 필요).
   확인: 코드를 읽음

FR-FNA-15 [주요] [결함] 그룹 `param`의 기본값과 범위를 선언한 타입에 대어 보지 않는다
   위치: `crates/hbs_catalog/src/group.rs:241-251`, `group.rs:292-343`(`value_of`), `crates/hbs_plan/src/expand.rs:778-783`
   실패 방식:
   - 관찰된 것:
     - 양은 차원과 상관없이 받는다.
     - 낱말은 열거 목록에 있는지 보지 않는다.
     - 글자와 원문은 어느 타입에도 받는다.
     - 범위의 low ≤ high도, 기본값이 범위 안인지도 보지 않는다.
     - 기본값은 펼칠 때 범위 검사 없이 쓰인다.
   - 입력과 결과:
     - `param how (halt|run) = warm`과 `p.reset mode=$how`는 진단 없이 계획에 `mode=warm`이 실린다.
     - `param n int = 5 V`와 `repeat $n`은 정적 진단이 없고 실행에서 노드 오류다. 이 오류는 FR-FNA-4대로 기록에 남지 않는다.
     - `param t duration in 60 s .. 10 ms`는 모든 값이 `range-exceeded`다.
   - 기대: 그 타입의 값이 없는 기본값이나 범위는 정의가 없고, `Param { line, diagnostic }`(`value-type`)이다.
   근거: `hbs_catalog.md` 23.6, 설계 6.8절
   확인: 코드를 읽음

FR-FNA-16 [주요] [부족] `sim = "host_only"` 코드 명령도 시뮬레이션에서 전부 거부된다
   위치: `crates/hbs_plan/src/preflight.rs:218-227`(시뮬레이션이면 코드 명령은 무조건 `CannotSimulate`). `host_only`는 `hbs_catalog`에서 읽기만 하고 계획에서는 쓰이지 않는다.
   실패 방식: 설계 14장의 `acme.adc_read`(`sim = "host_only"`)를 `--simulated`로 돌리면 사전 점검이 `cannot-simulate`로 거부한다. 기대: `host_only`를 선언한 코드 명령은 시뮬레이션 세션에서 돈다.
   근거: 설계 5장("`sim = "host_only"`일 때만 시뮬레이션 세션에서 돈다"), 설계 7장, SIM-5. 설계 16장 5.8의 S5-OD-3이 열린 결정으로 남아 있고, 닫은 ADR을 찾지 못했다.
   확인: 코드를 읽음

FR-FNA-17 [경미] [결함] 코드 명령 `call` 아래 창의 `never`는 `자극 미확인`을 받지 않는다
   위치: `crates/hbs_plan/src/expand.rs:475`(`windows_under(…, false, …)`), `expand.rs:660-662`(코드 호출은 펼친 노드가 없어 확인되지 않은 것이 없다고 봄)
   실패 방식:
   - 입력: `effects = ["stimulate"]`이고 확인 읽기가 없는 `call acme.adc_read ch=1` 아래 `within 0 s .. 1 s` / `never uart.line contains "ERR"`.
   - 깃발도 경고 `stimulus-unconfirmed`도 서지 않는다. 그런 코드 명령을 부르는 그룹도 같다.
   - 기대: 확인이 선언되지 않은 자극 뒤의 부재 통과에는 `자극 미확인`이 붙는다.
   근거: 설계 6.7절(약한 근거), `hbs_plan.md` 3.6(`call` 줄 아래의 창). 계약은 코드 명령을 다루지 않는다.
   확인: 코드를 읽음

FR-FNA-18 [경미] [결함] 거꾸로 쓴 창 `within 2 s .. 1 s`에 진단이 없다
   위치: `crates/hbs_plan/src/observe.rs:559-566`(`checked_sub`의 None을 "짧지 않음"으로 침), `crates/hbs_engine/src/walk.rs:4061-4064`(시작이 끝보다 늦은 구간을 지음)
   실패 방식: `main.on` / `within 2 s .. 1 s` / `expect main.output == on`이 진단 없이 계획되고, 엔진은 [d+2 s, d+1 s] 구간으로 판정한다. 기대: `window-too-short`나 그에 맞는 오류가 선다.
   근거: `hbs_plan.md` 4.13.1 `window-too-short`, 설계 6.5절(`within D .. T`)
   확인: 코드를 읽음. 엔진이 그 구간을 어떻게 판정하는지는 따라가지 않았다.

FR-FNA-19 [경미] [결함] 건너뛴 테스트의 목록 프로필 검사가 `watch`와 그룹 안쪽의 `$dut` 값을 빠뜨린다
   위치: `crates/hbs_plan/src/head.rs:43-91`(`dut_values`에 `Watch` 갈래가 없고 호출을 따라가지 않음)
   실패 방식: 실행 프로필이 ecu_c이고 테스트가 `duts ecu_a ecu_b`이며, `watch always main.voltage in $dut.rail.aux.min .. $dut.rail.aux.max`나 그런 값을 읽는 그룹 호출이 있다. ecu_b에 `rail.aux`가 없어도 진단이 없다. ecu_a로 지으면 선다. 기대: 실행 프로필과 상관없이 같은 진단이 선다.
   근거: `hbs_plan.md` 4.10의 14("건너뛴 테스트도 그 `duts`의 목록의 프로필에 대해 `$dut.` 값과 `call dut.` 줄을 본다")
   확인: 코드를 읽음

FR-FNA-20 [경미] [결함] 선언된 기본값으로 채운, 한계에 묶인 인자는 정적으로 판정하지 않는다
   위치: `crates/hbs_plan/src/action.rs:163-167`(쓴 인자만 판정)
   실패 방식: 팩 타입 인자 `power = { type = "power", limit = "power", default = "50 W" }`와 DUT 한계 최대 20 W. `heater.heat`에 정적 진단이 없고 실행 때 가드가 거부한다. 기대: 같은 한계를 계획에서도 본다.
   근거: 설계 7장("같은 한계를 계획에서 정적으로도 본다"), CHK-7. 4.13.1의 "쓴 차례"는 모호하다.
   확인: 코드를 읽음. std 타입에는 해당하는 인자가 없다.

FR-FNA-21 [경미] [결함] DUT 역할의 `needs`가 타입에 없는 그룹을 적어도 시뮬레이션에서는 아무 진단이 없다
   위치: `crates/hbs_plan/src/roles.rs:129-137`(`uses … needs`만 봄), 시뮬레이션 사전 점검(`crates/hbs_plan/src/preflight.rs`)
   실패 방식: 프로필의 `[role.main] needs = ["protecton"]`(오타)가 정적 검사와 시뮬레이션 사전 점검을 지난다. 벤치 쪽(`crates/hbs_plan/src/identity.rs:215`)만 걸러 낸다. 기대: 없는 그룹은 정적 오류나 사전 점검 오류다.
   근거: 설계 3장(그룹이 없으면 오류), TYP-2
   확인: 코드를 읽음

FR-FNA-22 [경미] [결함] 시뮬레이션 사전 점검이 `released_by` 동작의 쌍둥이 항목을 보지 않는다
   위치: `crates/hbs_plan/src/preflight.rs:437-478`
   실패 방식: 팩 타입의 쌍둥이에 `power_on`은 있고 `power_off`(`released_by`)는 없다. 사전 점검을 지난다. 엔진이 범위 끝에서 `power_off`를 부를 때 실행 중에 실패한다. 기대: 엔진이 스스로 부르는 동작도 사전 점검에서 "시뮬레이션할 수 없음"이다.
   근거: 설계 7장(일부만 시뮬레이션되는 실행은 없다), SIM-5, `hbs_engine.md` 17.14
   확인: 코드를 읽음

FR-FNA-23 [경미] [결함] 매니페스트 설정의 기본값이 자기 범위 밖이어도 `Filled`로 받는다
   위치: `crates/hbs_plan/src/settings.rs:227-245`
   실패 방식: 범위가 `1 .. 10`이고 기본값 `20`인 설정에 값을 쓰지 않으면, 기본값 20이 채워진 값으로 쓰인다. 기대: 범위 밖 기본값은 거부한다(기술 파일 쪽 `descriptor/parameters.rs:63`은 이미 거부한다).
   근거: `hbs_plan.md` 19.3("범위 밖 기본값은 거부한다")
   확인: 코드를 읽음

FR-FNA-24 [경미] [결함] 일시 정지 중에도 `wait until`이 장비를 읽고, 그 결과로 정지가 풀릴 수 있다
   위치: `crates/hbs_engine/src/walk.rs:1099-1112`(일시 정지 갈래 앞에서 `serve`가 돌음), `walk.rs:2164-2167`
   실패 방식: `wait until` 도중 디버그 일시 정지에서 watch의 대기가 시계를 옮기면 `wait until`의 표본이 읽힌다. 시간 초과로 본문이 멈추면 `paused`가 풀리고 정리로 간다. 기대: 일시 정지는 명령 사이에서 걸리고 그동안 줄이 진행하지 않는다.
   근거: 설계 8장(일시 정지)
   확인: 코드를 읽음

FR-FNA-25 [경미] [결함] 코드 명령의 `let x = call …`과 `let y = $x`는 `let` 줄을 남기지 않는다
   위치: `crates/hbs_engine/src/walk.rs:5136-5153`, `walk.rs:3695-3699`
   실패 방식: 값은 슬롯에 들어가지만 기록에 `let` 줄이 없다. 코드 명령에는 출력 이름의 `CommandValue`만 있고 `$x` 복사는 아무것도 없다. 결과 보기에서 그 이름의 측정값이 보이지 않는다. 기대: `let`은 측정값으로 기록된다.
   근거: 설계 6.4절("측정값으로 기록된다")
   확인: 코드를 읽음

FR-FNA-26 [경미] [결함] 어댑터가 선언한 EOF 종료 한도나 지연 한도가 0이어도 받는다
   위치: `crates/hbs_engine/src/session.rs:104-128`(요청 기한 0만 거부)
   실패 방식: `eof_finish_ms: Some(0)`, `latency_bound_ms: Some(0)`이 최악 안전화 예산에 0으로 더해진다. 그만큼 뒤 장비의 시작 지연이 짧아진다. 기대: 기한은 유효한 양수다.
   근거: `hbs_engine.md` 17.2 `SessionConnection` 행("기한은 유효한 양수, 빠진 선언을 0으로 채우지 않는다")
   확인: 코드를 읽음

FR-FNA-27 [경미] [결함] 한 장비의 역할 사이에 다른 접속점의 역할을 둔 `safe_order`는 적힌 차례대로 돌지 않는다
   위치: `crates/hbs_engine/src/session.rs:431-491`(`arrange_plans`: 장비가 처음 나온 자리에서 그 장비 전체의 지연을 정함), `crates/hbs_engine/src/safe_order.rs:63-91`
   실패 방식: `safe_order = ["psu_a", "relay", "psu_b"]`이고 psu_a와 psu_b는 접속점 c1의 장비 P, relay는 c2의 장비 R이다. 검사는 지난다(접속점이 다르다). P 전체가 지연 0, R이 P의 예산 뒤라서 psu_b가 relay보다 먼저 안전화된다. 진단도 없다. 기대: 프로필의 차례를 따르거나 거부와 이유를 보인다.
   근거: 설계 7장("안전 순서는 DUT 프로필의 safe_order를 따른다"). `hbs_engine.md` 17.9의 "한 장비의 역할들은 같은 시작 지연"과 "다른 접속점 사이의 교차는 허용하고 항목별 지연을 보존한다"가 이 경우에 서로 맞지 않는다(계약의 문제).
   확인: 코드를 읽음

FR-FNA-28 [경미] [UX] 사람이 보는 엔진·시뮬레이션·계획의 일부 글이 한국어 한 벌뿐이다
   위치:
   - `crates/hbs_sim/src/arguments.rs:27-49`, `arguments.rs:85-89`, `crates/hbs_sim/src/run.rs:642-645`: 쌍둥이 거부의 자세한 글. `crates/hbs_simhost/src/session.rs:603`이 영어 글 안에 싸서 기록의 detail에 넣는다.
   - `crates/hbs_engine/src/safe_order.rs:74`, `safe_order.rs:113`(`safe_order_interleaved`, `safe_order_incomplete`의 글), `crates/hbs_engine/src/arming.rs:379`
   - `crates/hbs_plan/src/closure.rs:197`(import를 읽지 않은 이유)
   - `crates/hbs_simhost/src/lib.rs:163-171`(stderr)
   실패 방식: 영어 화면에서 이 거부와 진단의 이유가 한국어로, 또는 영어 글에 한국어가 섞여 보인다. 같은 크레이트의 다른 글은 두 벌(`human_text!`, `wording!`)이다. 기대: 화면과 `hbs.exe`가 사람에게 보이는 글은 두 언어다.
   근거: UI-14, ACC-7.5
   확인: 코드를 읽음. 화면에 실제로 어떻게 보이는지는 소유자 확인 필요.

FR-FNA-29 [경미] [결함] 편집 연산 셋이 값의 CR을 받아 줄바꿈 종류가 바뀐다
   위치: `crates/hbs_script/src/edit.rs:551`(replace_token), `edit.rs:580`(add_argument), `edit.rs:731`(insert_child). 셋은 `\n`만 보고, `edit.rs:615`(insert_root)는 `\r`과 `\n`을 둘 다 본다.
   실패 방식: 문서 `test t\n  main.on\n`에 `AddArgument { value: "1\r" }`를 하면 그 줄이 `  main.on x=1\r\n`(CRLF)이 되는데도 편집이 받아들여진다. 값 가운데의 CR은 보이지 않는 단위 글자가 된다. 기대: 줄바꿈 종류를 보존하고, 새 줄은 이웃의 줄바꿈을 따른다.
   근거: 설계 6.2절, HBT-9, `hbs_script.md` 23절
   확인: 코드를 읽음. 화면의 어느 입력이 CR을 넘길 수 있는지는 확인하지 못했다.

FR-FNA-30 [경미] [결함] 빠른 수정 두 가지가 흔한 입력을 고치지 못한다
   위치: `crates/hbs_script/src/fix.rs:100-135`(둥근 따옴표), `fix.rs:148-155`(단위 글자)
   실패 방식:
   - (a) `uart.send_line text=“BOOT # OK”`: 줄을 주석 규칙으로 읽어 여는 `“`만 바꾼다. `text="BOOT # OK”`가 되어 다시 깨진다.
   - (b) `°C`(U+00B0)와 한글 IME가 넣는 호환 단위 글자(㎃, ㎷, ㎳, ㎑ 등)는 진단만 있고 `NoFix`다. 다섯 글자(µ, μ, Ω, Ω, ℃)만 고친다.
   - 기대: 짝 따옴표는 함께 바뀐다. `µ Ω ℃ 같은 글자`에 수정이 붙는다.
   근거: 설계 6.2·6.3절, `hbs_script.md` 24절(계약이 다섯 글자로 좁힘)
   확인: 코드를 읽음

FR-FNA-31 [경미] [결함] 이름이 `test`, `about`, `step`인 인자를 `=` 양옆에 공백을 두고 쓰면 제목 줄로 읽힌다
   위치: `crates/hbs_script/src/parse.rs:105-128`(제목 낱말 검사가 꼴 읽기보다 먼저 옴)
   실패 방식: 동작 아래 인자 줄 `    step = 0.1V`가 `step` 제목 줄이 되어 `child-not-allowed`를 받는다. `step=0.1V`는 된다. 기대: `=` 양옆의 공백을 받아들인다.
   근거: 설계 6.4절("`=` 양옆의 공백은 받아들인다")
   확인: 코드를 읽음. std 타입에는 그런 이름의 인자가 없고 팩 타입에서 생긴다.

FR-FNA-32 [경미] [결함] 깨진 머리 줄 아래에 탭 줄이 끼면 그 뒤 줄이 따로 진단을 받는다
   위치: `crates/hbs_script/src/parse.rs:218-227`(묶는 머리를 탭 줄이 가져감), `parse.rs:662`
   실패 방식: `test t\n  tset 3\n\tmain.on\n    main.off\n`에서 4행이 `tset 3`의 묶음에 들지 않고 자기 `child-not-allowed`를 받는다. 기대: 깨진 머리 줄 아래의 줄들은 그 머리 줄의 진단 하나로 묶인다.
   근거: 설계 6.2절. `hbs_script.md` 4.4와 `crates/hbs_script/tests/rules/mod.rs:705-720`가 지금 동작을 박아 두었다(계약과 설계가 다름).
   확인: 코드를 읽음

FR-FNA-33 [경미] [UX] `import "lib/x.hbt"`(큰따옴표)는 원인을 말하지 않는 일반 진단을 받는다
   위치: `crates/hbs_script/src/form.rs:313-317`
   실패 방식: 메시지가 "The line does not match the syntax of its keyword"다. 경로는 작은따옴표로 쓴다는 안내가 없다. 같은 실수의 인자 값은 `path-needs-raw`로 안내받는다. 기대: 경로를 원문 따옴표로 쓰라는 진단.
   근거: 설계 6.3절(경로는 `'원문'`으로만), 6.9절 `path-needs-raw`
   확인: 코드를 읽음

## 잘 되어 있는 것
- 수와 단위: `Decimal`은 쓴 자릿수를 보존하고 정확히 계산한다. 앞자리 0, `.5`, `5.`, 부호 붙은 `0x`, 넘침을 거부한다. 단위 철자는 하나씩 나열되고 대소문자를 가린다(`Ms`, `MV` 없음). 허용 오차의 절대값과 비율, 음의 중심, 온도의 경계가 계약 표대로다. 다바이트 글자에서 자르다 panic하는 곳을 찾지 못했다.
- 무손실 핵: BOM과 섞인 줄바꿈을 왕복한다. 칸은 유니코드 스칼라로 센다. 문맥 키워드(`probe.wait_halt timeout=5s`)가 된다. 병합 충돌 표식과 구획 순서 진단이 있다.
- 가드:
  - `CheckedCall`은 `guard.rs` 안에서만 지어진다. 테스트, 그룹, 코드 명령 콜백, 수동, 해제, 사전 조건, 신원, 확인 읽기가 모두 가드를 지난다.
  - 한계는 견줄 수 없음 → 음수 → 최대 초과 → 정격 하한 → DUT 하한(허용과 표시) 차례로 정확히 비교하고 깎지 않는다.
  - `on` 앞에서는 언제나 설정값을 다시 읽는다. destructive 동작에는 `[identify]`가 필요하고, 약한 근거는 신원 확인으로 치지 않는다.
  - 일시 정지 한계와 유휴 한계는 프로필이 줄이기만 한다.
- 정적 한계 검사는 단위를 바꿔 견주고(2000 mA 대 2 A), 양 끝을 포함한다. 그룹 재귀와 펼침 상한, `step-in-step`, 반복을 펼치지 않음, `safe-order-incomplete`가 계약대로다.
- 창 판정(시뮬레이션): 구간 [s, d+T]와 [d+D, d+T], 장벽, 가장자리 걸침, 표본 둘 이상 규칙, 표본 수와 간격 기록이 맞다. 미평가와 판정 없음은 통과가 되지 않는다.
- fold: 꼬리가 있어야 완료다. 떠나지 않은 범위는 오류다. 무게 차례와 종료 코드 차례(4 > 2 > 1 > 3 > 0)가 설계대로다. JUnit의 판정 없음은 `no_verdict_line`, `checks=0`인 skipped다.
- 시뮬레이터: `sim.advance`가 구독 항목에서 일찍 멈추고 그 순간의 사건을 모두 넘긴 뒤 답한다. 거부하면 세계를 되돌린다. 빠진 필드와 모름 낱말은 조건 불성립이고 기본값을 채우지 않는다.
- 디버그 위치: 다시 붙이지 못한 중단점은 `위치 잃음`으로 남고 지어내지 않는다.

## 확인하지 못한 것
- FR-FNA-1, FR-FNA-8: GUI 호스트(`hbs_cli/src/engine_control.rs`)에 따로 기한이 있는지 끝까지 따라가지 않았다. 실제로 돌려 보지 않았다.
- FR-FNA-5: 벤치 시각의 효과를 실장비나 연습 세션으로 확인하지 못했다(실장비는 범위 밖, VER 몫). 공통 카운터가 없는 벤치에서 사건 근거의 이른 경계가 늘 장벽 끝이라, 사건 `expect`가 가장자리 걸침이 되는지도 확인하지 못했다(계약 16.4의 이름 붙은 예외).
- 설계 7장의 "레일 단위로 판단한다"(전원이 꺼진 것이 확인되면 릴레이를 몰라도 레일은 확인됨)를 구현한 곳을 grep으로 찾지 못했다. 다른 층에 있는지 확인하지 못했다.
- 최악 안전화 예산(17.9의 공식)에 사다리 자신의 재시작·복구 대기가 들지 않는다. 사다리를 올리는 동안 다른 접속점의 뒤 장비가 먼저 시작 지연에 닿을 수 있는지 시각을 따라가지 않았다.
- 찢긴 마지막 줄: `hbs_record.md` 20.3은 미완이라 하고, `crates/hbs_run_store/src/read.rs:142`는 `MissingLf` 오류로 읽기를 거부하는 것으로 보였다. FNB 렌즈의 크레이트라 끝까지 보지 않았다.
- 파일 setup 중 정지가 모든 테스트를 `file_setup_failed`(오류)로 만드는지 따라가지 않았다(FR-FNA-2, FR-FNA-3과 같은 계열일 수 있다).
- 그룹 기본값의 열거 낱말이 목록 밖일 때(FR-FNA-15) 벤치 가드나 드라이버가 실행 중에 거부하는지 확인하지 못했다.
- `repeat 0` 안의 중단점은 걸리기만 하고 닿을 수 없다. 설계가 말하지 않는다.
- 시뮬레이션 모델 조건의 정수가 `5.0`을 정수로 보지 않는다(`crates/hbs_sim/src/condition.rs:297-302`). 계약 문구가 모호해 지적으로 두지 않았다.
- 약한 출처의 `let`으로 받은 `repeat` 횟수에 판정 불가 표시가 붙지 않는다. 규칙이 조건에만 있어 지적으로 두지 않았다.

REVIEW FR-FNA 39564011 findings=33
