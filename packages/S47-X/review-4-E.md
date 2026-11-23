# S47-X 검토 (4단계, 렌즈 E 결함 장치)
- reviewed_commit: 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 | base: 29eac2d3bc7d07259f0007edebd0d85efb1da45b | verdict: 수정 필요

렌즈 E다. `crates/hbs_engine/src`와 `crates/hbs_link/src`는 읽지 않았다(ADR 0034 결정 2, ADR 0035 결정 4). ADR 0035 결정 4에 따라 주도 세션은 이 렌즈의 지적을 차단으로 다룬다. 아래 등급은 AGENTS 9절 기준으로 매겼다.

## 수행한 검증

- 읽은 것: `AGENTS.md`, `brief.md`, `review-brief-4.md`, `scope.txt`, `plan-4.md`, `report-4.md`, 판정 64·68·70·73~75절, 설계 16장 4절, ADR 0034·0035, `safety-gate.md` 전체, `hbs_testkit.md` 6~15절, `hbs_sim.md`의 묶음 A 밖 행. 그리고 diff 안의 계약 문서 변경(`hbs_cli.md`, `hbs_engine.md`, `hbs_link.md`, `hbs_machine_store.md`, `hbs_station.md`, `hbs_wire.md` 29~31절, `hbs_adapter.md` 9절, `hbs_driver_std.md` 7절, `hbs_rpc.md`).
- 결함 장치: `hbs_testkit`의 `read_line_before`와 자기 시험, `hbs_simhost`의 `DriverDiscover` 갈래, `hbs_sim`(변경 없음). 시험에 쓰인 상대도 읽었다. 새 제어 상대(`hbs_cli/tests/bench_run/interactive.rs`의 `Client`), 드라이버 자리의 `hbs-peer.exe`와 `fixtures/s4/control/inventory.peer`, 루프백 바이트 상대(`bench_run/mod.rs`의 `Case::peer`), `hbs_station`의 `BenchBarrier`.
- 관문 시험: `safety-gate.md` 6절이 이름 댄 시험 25개를 모두 찾아 읽었다. base에 있었는지는 `git grep`으로 가렸다. 4단계에 새로 생긴 것이 15개, 3단계 것이 10개다. 3단계 시험 10개는 4단계에서 `endpoint` 필드만 기계적으로 더했다(`hbs_engine/tests` diff). 그 밖에 `positions.rs`의 교차 하니스(`exercise_boundary`)와 `arming.rs` 전체, `hbs_rpc/tests/eof_observation`, `hbs_driver_std/tests/runtime/relay_eof.rs`, `hbstudio/tests/stage4`의 두 창 시험, `run/resident.rs`, `hbs_station/tests/bench/revisions.rs`를 읽었다.
- 대조 방법: plan-4 "수용·안전 관문" 절의 결함 행을 기준으로 삼았다. 위치 아홉, 장비 호출 위치에는 거부·응답 유실·무응답·EOF, 기록 위치에는 기록 실패, 측정 위치에는 한계 위반, 셀마다 호출 수·재전송·요청/끝 상태·채널별 확인·기록 원인을 단언한다는 행이다. 이것을 6절의 행과 이름 댄 시험이 실제로 넣는 결함, 실제로 하는 단언에 맞대 보았다.
- 범위: 바뀐 경로는 모두 `scope.txt`의 `path` 줄이나 `protected` 줄 안이다. 이 렌즈의 파일에서 private 값은 보지 못했다(EXAMPLE0001, `serial:EXAMPLE-PORT`, 127.0.0.1뿐).
- cargo와 gate는 돌리지 않았다. GUI, 장비, 포트는 열지 않았다.

## 수용 기준 대조

6절 행마다, 이름 댄 시험이 실제로 넣는 결함과 이 렌즈의 판정이다.

| 6절 행 | 이름 댄 시험이 실제로 넣는 결함 | 판정 |
|---|---|---|
| 후보 조회·사전 점검 | 빈 목록, 후보 하나, 답한 뒤 종료 17(`hbs-peer` 드라이버). 낡은 핀(sha)으로 Inspect·Connect | 부분(F1 a, F2) |
| 연결·계획 저장 | 첫 계획 저장의 거부·무응답·연결 끝·제어 EOF(3단계, `Engine::new` 모양). 두 끝점(순수) | 부분(F1 b) |
| 무장·보호 설정 | 신원 불일치(제품 경로와 순수). 팩·허가 만료·묶음 불일치, 되읽기 한계 밖, 지령 중 안전 요청·기한(모두 3단계 순수) | 부분(F1 c) |
| 벤치 실행 | 낡은 DUT 핀 시작 거부 뒤 시작(제품). 대본 엔진의 시작 거부(모델). 3단계 위치 교차(`Engine::new`, `ready_for`) | 부분(F1 e, F2) |
| 유지·유휴 통로 유실 | 유지 경계(3단계 순수). 유휴 무장 중 제어 EOF와 심장박동 만료(제품) | 닫힘. 원인과 순서 단언이 약하다(F4) |
| 안전 요청·닫기·배선 변경 | 두 창 키·Esc·미확인 답(가짜). 배선 판정(순수). 확인 읽기 RUNNING(제품). 실행 안의 끝 안전 결함과 사다리(3단계) | 부분(F1 d, F2, F3) |
| 무인 허가 발급 | 무장 전·워치독 없음·지문·만료·사람 아님·유휴 만료(순수). 무장 전, 안전 지문 변경, 쓰기 잠금 경합(제품) | 대체로 닫힘. 신원은 F2 |
| EOF 보고의 관찰 경합 | 두 파이프 순서를 고정한 큐, 관찰자를 멈춘 ASCII·HEX 여덟 채널 EOF | 닫힘 |

ACC 가운데 이 렌즈에 닿는 몫은 ACC-4.1의 안전 부분이다. 무장 안 됨에서 전원 호출이 0인 것은 제품 경로(`an_unreadable_pin_and_a_wrong_identity_never_grant_or_send_a_power_call`의 바이트 일지)와 순수 시험(`an_unarmed_session_refuses_setpoint_and_energize_before_precondition_reads`)이 본다. 키 하나가 안전 요청 하나에 닿는 것은 장벽 가짜(`both_windows_route_safety_once_and_connected_close_waits_for_host_confirmation`)가 본다. ACC-4.2~4.5는 이 렌즈 밖이다.

판정 75.5(EOF 간헐 유실)에 대해. `delayed_eof_consumer_keeps_all_eight_frames_and_nine_diagnostic_lines_in_both_pipe_orders`는 두 독자의 차례를 결정적으로 고정하고, 공유 큐의 두 실패 모양과 분리 수집의 무손실을 함께 단언한다. `ascii_and_hex_eof_finish_all_eight_channels_with_the_observer_paused_until_exit`는 손 fixture(내림차순 채널)의 바이트·횟수·차례와 진단 줄을 대조한다. 결함 없음.

## 결함

F1 [주요] `docs/interfaces/safety-gate.md` 6절과 그 관문 시험. plan-4의 결함 행(판정 75가 받아들인 계획)이 약속한 위치×결함 교차가 4단계의 새 위치에서 빠졌다. 6절 머리글은 "호출 위치별 고장은 주입 시계를 쓰는 엔진 시험에서 분리한다"고 하고, 벤치 실행 행은 "기존 엔진 관문을 그대로 지난다"고 한다. 그러나 그 엔진 시험은 대화형 세션 모양(`Engine::bench_session`, `select_bench_run`, `return_to_bench`)에서 돌지 않는다. 결함은 엔진 내부가 같다는 근거로 줄었다(brief "결함 장치", ADR 0034 결정 2). 빠진 칸은 이렇다.
   (a) 탐색. 드라이버의 오류 답, 무응답(`! hold`), 답하기 전 종료(응답 줄 없는 `! exit`), 탐색 중 제어 EOF가 없다. `hbs_cli.md` 4단계 절은 "빈 목록, 탐색 오류, 드라이버 종료 오류를 구분한다"고 적었는데 시험은 첫째와 셋째만 넣는다. 결함 장치(testkit 6.2·12.2절의 지시)는 있었다.
   (b) 벤치 연결(`bench.connect`의 장비 잠금, `device.open`, 신원 질의). 어떤 결함도 넣지 않는다. 열기 거부, 신원 질의 무응답, 열기 중 드라이버 종료, 연결 중 제어 EOF, 잠금 경합(UC-4.3 `세션 X가 사용 중`)이 모두 없다.
   (c) 무장 대화상자에서 가는 호출(보호·워치독 쓰기와 되읽기, 건강 질의). 거부 답, 연결 끝, 제어 EOF, 기록 실패를 넣는 시험이 단계 어디에도 없다. `arming.rs`의 답은 모두 `CallReply::Done`이다. G1 교차(`exercise_boundary`)는 rehearsal에서 `ready_for`로 먼저 무장한 뒤에 호출을 세므로 무장 호출이 교차에 들지 않는다. 제품 경로 시험은 보호 그룹이 없는 `demo.fan`을 쓴다. 그래서 일지가 `ID?` 다음 바로 `START`이고, 무장이 장비 호출을 하나도 보내지 않는다.
   (d) 유휴 "안전 상태로"·닫기(대화형 세션, 실행 없음). 제품 경로에서 넣는 결함은 확인 읽기 값 RUNNING 하나뿐이다. `device.safe`의 거부·무응답·드라이버 종료, 확인 읽기의 거부·무응답, 안전 요청 중 제어 EOF는 이 세션 모양에서 넣지 않는다. 3단계의 `a_lost_safe_exchange_preserves_written_status_time_and_cause`(`Engine::new` 모양)는 이 행에 이름이 없다.
   (e) 벤치 실행. 대화형 세션 안 실행의 호출 위치 결함(거부·무응답·연결 끝·제어 EOF·기록 실패)과 그 뒤 열린 벤치의 상태(무장 유지, 다음 실행 허용, 잠금)를 보는 시험이 없다. 끝 안전 되읽기 on/off 한 가지만 `continuing_on_the_same_open_bench_requires_a_direct_confirmed_channel_end`가 본다. `hbs_engine.md` "4단계 대화형 벤치 세션"은 연결·저장·무장·선택을 다른 사건으로 정의하고 "무장 거절이나 미응답은 테스트 시작을 만들지 않는다"고 적는다. 그런데 무장 거절·미응답 뒤 `select_bench_run`이나 시작이 거부되는지 보는 시험은 없다.
   실패 방식: 다음과 같은 구현이 6절이 이름 댄 시험을 모두 통과한다.
   - `bench.arm` 중 `set_ovp`가 거부로 답했는데 호스트가 무장됨을 내거나, 되돌림 없이 보호를 일부만 남긴다.
   - `bench.connect`의 `device.open`에 드라이버가 답하지 않거나 답 전에 끝났는데 장비 잠금이 남거나 관찰이 미무장 연결로 나온다.
   - 유휴 `bench.safe`의 `device.safe`가 거부되었는데 채널이 지령됨이나 확인됨으로 나온다.
   - 대화형 실행의 본문 호출 중 연결이 끊긴 뒤 같은 무장으로 다음 실행이 허용된다.

   기대: 계획대로 새 위치마다 결함 칸이 시험 이름이거나 `해당 없음(이유)`이다. 각 칸은 보낸 호출 수, 재전송, 요청/끝 상태, 채널별 확인, 기록 원인을 단언한다.

F2 [주요] `safety-gate.md` 6절의 "결함과 관찰" 칸과 `report-4.md`. 행이 넣는다고 적은 결함 가운데 그 행이 이름 댄 시험이 넣지 않는 것이 있다. 지시의 "보고서는 관문 목록의 새 행마다 그것을 닫는 시험이 어느 결함을 쓰는지 적는다"도 채워지지 않았다. report-4는 6절로 넘기고, 6절은 결함 목록과 시험 목록을 따로 적어 시험별로 짝짓지 않는다.
   - 안전 요청·닫기 행의 "늦은 응답", "안전 읽기 거절·기한", "안전 전용 재열기 실패". 대화형 벤치 세션에서 이것을 넣는 시험이 이름 댄 다섯 가운데 없다. `both_windows_…`의 답은 요청 차례대로 오고, `switching_wiring_…`은 순수 판정이고, `a_wrong_safety_readback_…`은 값 결함이다. 나머지 둘은 3단계의 실행 안 끝 안전과 사다리다. 늦은 답을 넣는 station 시험은 행에 없다.
   - 벤치 실행 행의 "틀린 세대 … 시작 거부". `run.start`에 다른 `bench_session`을 주는 시험이 단계에 없다. 시험에서 `bench_session`을 주는 곳은 `interactive.rs` 325행의 맞는 세대 하나다.
   - 후보 조회 행의 "주입 후보의 시리얼 단서는 확인된 신원이 아니다". 이름 댄 두 시험은 hint 값만 보고, 그 단서가 신원 상태가 되지 않는다는 것은 단언하지 않는다.
   - 무인 허가 행의 "잘못된 신원". `an_unreadable_pin_…`의 허가 거부는 무장이 이미 거절된 뒤에 온다. 단언이 `detail.is_some()`뿐이라 신원 때문인지 무장 없음 때문인지 가리지 못한다. 순수 시험 `issuing_a_permit_…`은 신원 불일치를 넣지 않는다.

   실패 방식: 호스트가 낡은 세대의 `run.start`를 받아 실행을 시작해도 6절 벤치 실행 행의 시험은 모두 통과한다. 신원이 바뀐 장비에 허가 거부 이유를 무장 없음으로만 보여도 통과한다. 기대: 행이 적은 결함마다 그것을 넣고 단언하는 시험이 그 행에 이름으로 있다.

F3 [주요] `crates/hbs_cli/tests/bench_run/interactive.rs`의 `a_wrong_safety_readback_refuses_to_close_and_keeps_the_outgoing_channel_unknown`. 미확인 닫기 뒤 제어 EOF에서 무슨 일이 일어나는지를 단언하지 않는다. 그리고 기대 일지가 계약이 요구하는 결과를 막는다.
   이 시험은 닫기 답(미확인, 잠금 1) 뒤 stdin을 닫는다. 그다음에는 종료 코드 0과 장비 일지 `["ID?", "STOP", "STATE?"]`만 본다. 장비·연결 상태(어댑터가 아직 살아 있는지), EOF 뒤의 잠금, 기록부, 원인은 보지 않는다. `hbs_cli.md` 4단계 절은 "실행 중과 실행 사이 모두 제어 통로 유실과 심장박동 만료는 저장한 안전 계획을 구동한다"고 적는다. 판정 70(`hbs_cli.md` 1829행)은 끝 상태가 정해지지 않은 채널이 남으면 `device.close` 없이 EOF로 저장 계획을 실행하게 한다.
   실패 방식: 미확인 닫기 뒤 제어 EOF에서 호스트가 살아 있는 어댑터에 `device.close`를 보내 저장 계획을 지우고 잠금을 놓는다. 판정 70이 `hbs safe`에서 닫은 틈과 같은 꼴인데, 이 시험은 통과한다. 거꾸로 어댑터가 살아 있는 채로 계약대로 저장 계획이 구동되면 일지에 `STOP`이 하나 더 생겨 시험이 실패한다. 기대: 이 칸의 시험이 EOF 시점의 어댑터 생존, EOF 뒤의 잠금과 기록부, 저장 계획의 구동 여부를 단언한다. 그리고 기대 일지가 계약 글에서 나온다.

F4 [경미] `interactive.rs`의 `idle_control_eof_drives_the_full_saved_plan_before_releasing_the_lock`, `idle_heartbeat_loss_drives_the_full_saved_plan_before_releasing_the_lock`, `changed_idle_limit_revokes_the_open_arming_without_issuing_a_grant`. 셀 단언 가운데 "기록 원인"과 이름이 말하는 차례가 빠졌다.
   - 두 유휴 시험은 단언이 같다(일지, 종료 0, 끝의 빈 잠금과 기록부). 그래서 엔진이 심장박동 만료를 제어 EOF로 보고하거나 그 반대로 보고해도 둘 다 통과한다(`hbs_wire.md` 25절의 "원인은 기록에서 구분한다").
   - 잠금은 끝에서 한 번만 본다. 그래서 잠금을 먼저 놓고 안전화하는 변이가 통과한다. 시험 이름의 "before releasing the lock"이 단언되지 않는다.
   - `changed_idle_limit_…`는 안전화 알림의 원인(지문 변경)을 보지 않는다.

   기대: 칸마다 원인과, 확인 뒤에 잠금을 놓는 차례를 단언한다.

F5 [경미] `crates/hbs_testkit/tests/cases/started.rs`의 `an_intermediate_read_deadline_leaves_the_process_and_the_next_reply_intact`. `hbs_testkit.md` 15절(둘째)이 "부분 바이트를 보관하고 None을 반환한다. 다음 호출에서 같은 줄을 이어받는다"고 적은 성질을 시험하지 않는다. 이 시험의 None은 쌓인 바이트가 하나도 없을 때 나온다.
   실패 방식: 중간 기한에 부분 줄 바이트를 버리는 구현이 이 시험을 통과한다. 그런데 4단계 제어 상대는 500 ms마다 이 기한을 걸며 긴 응답 줄을 읽는다. 기대: 줄 가운데에서 기한이 온 경우를 시험한다.

F6 [경미] `crates/hbs_simhost/src/session.rs`의 `Method::DriverDiscover => Err(Refusal::Unsupported)`에 시험이 없다. `hbs_simhost/tests/session/mod.rs`의 "묶음 A·B 밖" 반복은 묶음 C의 다른 메서드는 다 넣는데 `driver.discover`만 넣지 않는다.
   실패 방식: 시뮬레이터가 `driver.discover`에 빈 후보 목록을 지어 답해도(쌍둥이가 열거를 가진 것처럼 보임) 어떤 시험도 실패하지 않는다. 기대: `hbs_sim.md`의 "묶음 A 밖 → unsupported" 행대로 이 메서드도 시험한다.

F7 [경미] `interactive.rs`의 `only_human_approval_issues_a_pinned_permit_and_the_same_open_bench_checks_every_end`. `bench.safe`와 `bench.close` 답의 세대(`session`)를 보지 않는다. `hbs_testkit.md` 15절은 제어 상대가 "안전 요청 답에서 세대·잠금·채널 결과를 검사한다"고 적었다.
   실패 방식: 안전 요청 답이 다른 세대 번호를 실어도 이 시험은 통과한다. `a_wrong_safety_readback_…`만 닫기 답의 세대를 본다. 기대: 안전 요청과 닫기 답마다 세대를 단언한다.

F8 [경미] `docs/interfaces/hbs_testkit.md`에 `## 15.` 절이 둘이다("감독된 프로세스와 사건별 대화"와 "긴 장비 응답과 제어 상대의 주기"). 절 번호로 가리키는 글(이 검토를 포함해)이 어느 절인지 갈리지 않는다.

## 계약의 문제

1. plan-4의 결함 행은 셀마다 다섯 단언을 하는 위치×결함 교차를 약속했다. 판정 68이 G1에 정한 "모든 칸은 시험 이름이거나 해당 없음(이유)" 꼴이다. 6절은 행 목록이라 빈 칸을 셀 수 없다. 6절이 셀 표여야 하는지는 주도 세션이 정한다.
2. 대화형 세션에서 미확인 닫기 뒤의 제어 EOF를 계약이 정하지 않았다. 판정 64 K6의 "통전하지 않은 장비에는 `device.close`" 예외와 판정 70의 "끝 상태 미정이면 EOF로 저장 계획 실행", `hbs_cli.md` 4단계의 "실행 사이 제어 통로 유실은 저장한 안전 계획을 구동한다"가 서로 다른 답을 준다. 장비가 되읽기로 아직 동작 중이라고 답한 경우가 특히 그렇다(F3).
3. `hbs_testkit.md` 9절은 루프백 상대에 결함(무응답, 늦은 응답, 끊음)이 없다고 하고 "필요한 계약이 이 계약을 넓힌다"고 적는다. 4단계 제품 경로에서는 장비 수준 결함을 넣을 수단이 없다. 드라이버 수준 결함은 `hbs-peer.exe`를 드라이버 자리에 두면 넣을 수 있다(탐색 시험이 그렇게 했다). 새 위치의 교차를 어느 수준에서 할지 계약이 정하지 않는다.
4. 실행 기록이 없는 유휴 벤치에서 `hbs_wire.md` 25절의 "원인은 기록에서 구분한다"가 어디에 기록되는지 정해지지 않았다. 그래서 유휴 칸의 "기록 원인" 단언에 기댈 자리가 없다(F4).
5. `safety-gate.md` 1절 R1 행의 상태와 근거는 3단계 것(ADR 0034, 판정 25)만 적는다. 4단계의 같은 세션 구현(ADR 0035 결정 4)은 적지 않는다.

## 확인하지 못한 것

- 엔진·링크 소스는 규칙대로 읽지 않았다. 그래서 다음은 모른다.
  - `Engine::bench_session`이 `Engine::new`와 같은 결함 길을 타는지.
  - F3 시험에서 제어 EOF 때 어댑터가 이미 사다리로 끝났는지, 호스트가 `device.close`를 보냈는지.
- cargo와 gate는 돌리지 않았다. 시험이 실제로 통과하는지도 보지 않았다.
- 렌즈 D의 station·뷰 시험은 6절이 이름 댄 셋만 읽었다. 렌즈 B의 기술 파일 바이트와 렌즈 C의 손 대화록 대조는 하지 않았다.
- Windows 시스템 대화상자, 실장비, 화면은 보지 않았다.

REVIEW S47-X 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 verdict=수정 필요
