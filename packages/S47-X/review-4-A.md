# S47-X 검토 (4단계, 렌즈 A 엔진·안전)
- reviewed_commit: 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 | base: 29eac2d3bc7d07259f0007edebd0d85efb1da45b | verdict: 수정 필요

## 수행한 검증

- 읽은 것: `AGENTS.md`, `brief.md`, `scope.txt`, `review-brief-4.md`, `plan-4.md`, `report-4.md`, 판정 `S3-C/decisions.md` 45~48, 64~75절, 설계 16장 4절 전부, `docs/spec/requirements.md`의 ACC-4.x, `docs/interfaces/safety-gate.md` 전부, 이 범위에서 바뀐 `hbs_engine.md`, `hbs_cli.md`, `hbs_link.md`, `hbs_adapter.md`, `hbs_engine_client.md`, `hbs_machine_store.md`, `hbs_wire.md` 29~31절.
- `git diff 29eac2d3...68246e70`에서 렌즈 A의 크레이트 전부를 끝까지 읽었다: `hbs_engine/src`(engine, arming, session, session_run, ladder, journal, walk, run, safety, fit, control), `hbs_cli/src/bench/*`(interactive, service, selection, observation, discovery, drive, drive/live, execute, connection, recovery), `engine_control.rs`, `run.rs`, `main.rs`, `hbs_link/src`(host, reply, restart, hosting, 적합성의 연결·안전 부분), `hbs_adapter/src`, `hbs_machine_store/src/write.rs`, `hbs_engine_client/src`. 시험: `hbs_engine/tests/stage_three/arming.rs` 추가분, `hbs_cli/tests/bench_run/interactive.rs` 전부, `link/replies.rs`, `control/mod.rs`, `machine_store` 동시성, `hbs_adapter/tests/serving` 추가분.
- 변경 밖이지만 판단에 필요해 읽은 것: `ladder.rs`의 `begin_scoped_safety`·`escalate_lane`·확인 읽기 처리, `control.rs`, `run.rs`의 `start`·`advance`·`streamed`, `hbs_link/src/intake.rs`의 `Subscriptions`, `hbs_adapter/src/service/ending.rs`, `hbs_testkit/src/loopback.rs`, `hbs_bench/src/fingerprint.rs`.
- safety-gate 6절이 이름 댄 시험이 모두 있는지 이름으로 확인했다(있음). 그 가운데 엔진 시험이 어떤 엔진 생성자를 쓰는지 확인했다.
- cargo와 gate는 돌리지 않았다(지시). 장비·포트·GUI는 열지 않았다.

## 수용 기준 대조

| 항목 | 확인 |
|---|---|
| ACC-4.1 무장(엔진·호스트 몫) | 사람의 승인 지문 대조, 장비별 예외 목록, 미리보기가 승인을 남기지 않음, 틀린 지문·신원 불일치에서 무장 없음과 전원 바이트 0건: `arm_preview_uses_…`, `only_human_approval_…`, `an_unreadable_pin_and_a_wrong_identity_…`가 단언한다. 충족 |
| ACC-4.1 "안전 상태로" → 정리 건너뜀, 안전 순서 유지, 무장 풀림 | 엔진은 명시 요청(`SessionControl::Safety`)을 받으면 `begin_scoped_safety(Some(..))`로 철회한다. 그러나 호스트가 정상 끝 안전 중의 요청을 엔진에 넘기지 않는다(F1). 호스트 시험 어디에도 안전 요청 뒤 무장이 풀렸는지 단언이 없다. 미충족 |
| ACC-4.1 닫기 | 확인 뒤에만 장비를 닫고 잠금을 돌려줌, 확인 실패 시 세션 유지: `only_human_approval_…`, `a_wrong_safety_readback_…`. 충족(계약의 문제 1 참고) |
| K6(통전 가능 장비에 `device.close` 금지) | 대화형 경로의 `close_bound`는 `possibly_live`와 "역할 채널 전부 확인됨"을 함께 요구하고 나머지는 EOF로 끝낸다. 코드로 확인. 충족 |
| 판정 75.4 허가 발급 | 엔진만 발급 값을 짓고(`permit_binding`), 무장된 유휴·유휴 기한 안·미래 만료·지문·신원 묶음·워치독(명시 예외)·선택 묶음 다이제스트를 검사하고, 저장은 덮어쓰지 않는다: 엔진 `issuing_a_permit_…`, `continuing_on_the_same_open_bench_…`, 호스트 `only_human_approval_…`, `changed_idle_limit_…`, `a_busy_permit_transaction_…`, 저장소 `competing_issuers_…`. 충족(F4 경미) |
| 역할별 끝점·채널(판정 45의 가) | 계획 항목·안전 답·확인 읽기·정산·복구·재열기가 (끝점, 채널) 쌍을 쓴다. 같은 쌍의 두 역할은 세션 거부: `two_endpoints_may_reuse_a_channel_…`, `multiple_reported_endpoints_…`, `safety_replies_with_equal_local_channels_…`. 충족 |
| 유휴 기한·유지 | 실행 중에는 멈추고(`start`에서 `idle_at = None`), 복귀 때 다시 세우며, 유지는 장비 값을 쓰지 않음, 유휴 제어 EOF·박동 만료가 저장 계획을 구동: `idle_bench_binds_…`, `idle_control_eof_…`, `idle_heartbeat_loss_…`. 충족 |
| 사전 점검이 모든 역할의 배선을 요구 | 대화형 연결은 `Selection::validate`가 열기 전에 검사하고 실행은 `hbs_plan` 사전 점검이 검사한다. 연결 쪽 검사에는 시험이 없다(F6 경미) |
| `supply.on` 전 설정값 되읽기 | 가드의 호출별 `requires_fresh` 읽기가 그대로이고 `return_to_bench`가 신선함 세대를 올린다. 코드로 확인 |
| 끝 상태와 종료 코드 | 대화형 실행의 종료 코드는 기록을 접은 결과다(`engine_control::finish_run`). 기록 실패 뒤에는 세션을 내린다. 충족. 오류로 끝난 세션의 마지막 관찰은 F5 |
| safety-gate 6절의 "벤치 실행" 행 | 이름 댄 위치·결함 시험은 1회용 `Engine::new` 세션이다. 대화형 수명(선택→실행→`return_to_bench`→다음 실행)과 결함의 교차가 없다(F3) |

## 결함

F1 [차단] `crates/hbs_cli/src/bench/drive/live.rs` `Drive::mail`의 `Command::Safe | Command::Close` 갈래(`let already = self.emergency;` 뒤 `if !already`일 때만 `SessionControl::Safety`를 넣음)와 `drive.rs` `effect()`가 모든 `SafetyEffect::Safe`에서 `self.emergency = true`로 두는 것. 어긴 요구: 설계 16장 4.2 "안전 상태로 … 무장이 풀린다", UC-4.6 흐름 4, ACC-4.1, 숨은 상태 금지.
   실패 방식: 대화형 벤치에서 무장하고 테스트를 실행한다. 본문이 끝나 엔진이 정상 끝 안전(`begin_safety(cx, None, ..)`, 무장 철회 없음)으로 `device.safe`를 보낸 뒤 그 확인이 끝나기 전에 `bench.safe`를 보낸다(Stop 한 번 뒤 정리를 마친 끝 안전 중도 같다). 호스트는 `already == true`라 엔진에 안전 요청을 넣지 않는다. 채널이 모두 확인되면 `return_to_bench`가 토큰을 유지하고 유휴 기한을 다시 세운다. `Disarmed` 기록이 없어 `live.armed`는 참으로 남는다. `finish_round`는 urgent가 있어 상태를 `안전(확인됨)`으로 두고 `publish`가 `idle_time`을 지운다. 관찰: 응답과 알림은 `안전(확인됨)`이고 무장 사실이 보이지 않는데 엔진은 무장 상태다. 호스트는 그 뒤의 `run.start`(벤치 세대)·`bench.permit`·`bench.keep`을 받고, `bench.arm`은 "현재 벤치 상태에서 요청할 수 없음"으로 거부한다. 유휴 기한(기본 300 s)이 지나면 사람의 요청 없이 안전 사다리가 다시 돈다. 실행 기록에도 사용자의 안전 요청이 남지 않는다. 기대: 명시한 안전 요청은 이미 돌고 있는 안전 사다리의 종류와 상관없이 무장을 풀고(`safety_requested` 철회가 기록됨), 그 뒤의 실행·허가·유지는 새 무장 없이 거부된다. 이 경로를 실행하는 시험이 없다. `only_human_approval_…`은 실행이 끝난 유휴 상태에서 `bench.safe`를 보낸 뒤 바로 닫고, 안전 요청 뒤 무장이 풀렸는지 단언하는 호스트 시험은 없다.

F2 [주요] `crates/hbs_engine/src/engine.rs` `return_to_bench`(`Run::new(0)`으로 실행을 바꿈), `crates/hbs_cli/src/bench/drive/live.rs` `finish_round`(호스트의 `streams`·`credit`만 비움), `crates/hbs_link/src/intake.rs` `Subscriptions`(행 추가만 있고 제거가 없으며 `of`는 첫 행을 돌림). 어긴 요구: 한 열린 벤치에서 실행을 잇는 세션 수명(`hbs_engine.md` "4단계 대화형 벤치 세션", `hbs_cli.md` 엔진 제어의 벤치 세션), 정직성 2절 4·5(값의 위치와 출처), 관문 G6(장벽 이전 사건은 증거가 아님).
   실패 방식: 같은 연결에서 앞 실행이 장비 구독(capture, 스트림 읽기, SLCAN 수동 스트림 같은 것)을 열고 끝난다. 장비 프로토콜에 구독 해제가 없고 장비는 닫지 않으므로 어댑터의 구독과 남은 credit 1, 링크의 구독 행이 그대로 남는다. 엔진은 다음 실행의 `StreamRef`를 1부터 다시 매긴다. 관찰: (가) 유휴 중에 옛 구독의 `device.event` 하나가 오면 호스트가 `Input::Stream`을 시작 전 실행에 넣고 "the first input of a run is Started" 오류로 `drive`가 끝나 벤치 세션 전체가 내려간다. (나) 다음 실행이 다시 구독하면 `Subscriptions::of(StreamRef(1))`가 앞 실행의 구독 id를 돌려 `device.mark`가 옛 구독으로 가고, 옛 구독의 사건은 새 실행의 `StreamRef(1)`로 넘어가 새 실행의 측정과 장벽 판정에 섞인다. (다) 한 연결의 구독 합계가 세션 동안 8(`STREAM_BUDGET`)을 넘으면 지금 실행에 열린 구독이 없어도 새 구독이 `stream_budget`으로 거부된다. 기대: 끝난 실행의 구독은 다음 실행의 스트림 번호·장벽·예산과 유휴 세션에 닿지 않는다. 또는 그 한계가 계약에 이름 붙어 있고 대화형 실행이 그 경우를 거부한다. 스트림을 쓰는 대화형 실행 시험은 없다(대화형 시험의 테스트는 `wait`와 `cooler.start`뿐이다). 이 결함은 코드를 읽어 얻었고 실행으로 재현하지 않았다.

F3 [주요] `docs/interfaces/safety-gate.md` 6절 "벤치 실행" 행("호출마다 거부·응답 유실·EOF, 기록 실패와 한계 거부는 기존 엔진 관문을 그대로 지난다")과 "무장·보호 설정" 행. 어긴 요구: 관문 목록의 새 행은 그 위치를 실제로 지나는 시험으로 닫는다(판정 64 K4·K5, 지시 "결함 장치" 절).
   실패 방식: 이름 댄 `every_generated_call_position_crosses_reply_faults_loss_and_control_eof`, `control_and_record_failures_at_every_generated_exchange_finish_safety`, `rejected_protection_readback_is_tightened_and_confirmed_before_refusal` 등은 `Engine::new`로 만든 1회용 연습 세션이다. `Engine::bench_session` 위에서 `select_verified_bench_profile`로 붙인 실행 안에 결함을 넣고 `return_to_bench`·호스트 `finish_round`(urgent, shutdown, 기록 실패, 토큰 유지 판단)를 지나는 시험은 엔진에도 호스트에도 없다. 대화형 무장의 보호 되읽기 거절도 계획 없는 문맥(`fit::bench`)에서 돌린 시험이 없다. 관찰: F1과 F2가 모든 시험을 지난다. 기대: 행이 주장하는 결함×위치가 대화형 세션 모양에서도 단언되거나, 행이 1회용 세션만 덮는다고 적는다.

F4 [경미] `crates/hbs_engine/src/engine.rs` `permit_binding`, `crates/hbs_cli/src/bench/interactive.rs` `Live::permit`. 어긴 요구: 발급한 허가는 묶인 벤치에서 무인 무장에 쓸 수 있어야 한다(UC-4.10, 판정 75.4).
   실패 방식: 장비 하나가 안전·EOF 검증이 없거나 보호 되읽기가 없어 사람이 무장 때 장비별 예외(`unverified_safety`, `unreadable_protection`)를 승인한 벤치에서 `bench.permit`이 성공하고 허가가 저장된다. 그 허가로 `hbs run … --bench … --arm <id>`를 돌리면 무인 무장 요청의 두 예외 목록이 비어 있어(`drive.rs`의 `ArmRequest`) `device_approval_missing`으로 언제나 거부된다. 기대: 그 벤치에 쓸 수 없는 허가는 발급 때 까닭과 함께 거부되거나, 허가가 그 예외를 담는다는 계약이 있다. `only_human_approval_…`은 `fan`을 안전 미검증으로 승인한 세션에서 발급 성공을 단언한다.

F5 [경미] `crates/hbs_cli/src/bench/interactive.rs` `Live::teardown`의 `self.report.closed = result.is_ok()`. 어긴 요구: `hbs_wire.md` 29절 "관찰은 … 실제 닫힘 …", 정직성 2절 6.
   실패 방식: 세션이 오류로 끝나면(F2의 가, 기록 실패, 링크 오류) 호스트는 장비를 닫거나 EOF로 끝내고 잠금을 돌려주고 `connected(false)`로 세션을 내린 다음, 마지막 `bench.changed`로 `closed: false`와 `안전 미확인`을 보낸다. 그 세대로 보낸 `bench.safe`는 "열린 벤치가 없음"으로 거부된다. 기대: 마지막 관찰이 세션이 끝났음을 보이고, 끝 상태를 확인하지 못했다는 사실은 상태 낱말과 원인으로 따로 보인다.

F6 [경미] `crates/hbs_cli/src/bench/selection.rs` `Selection::validate`의 역할별 배선 검사(배선 없음, 중복 배선, 배선의 장비 없음). 어긴 요구: 사전 점검이 모든 역할의 배선을 요구함(O5)을 시험으로 닫는다(AGENTS 12절).
   실패 방식: 이 검사를 지워도 모든 시험이 지난다. 그때 배선 없는 역할이 있는 DUT로 `bench.connect`를 보내면 어댑터를 띄우고 장비를 열어 신원 질의 바이트를 보낸 뒤 `bind`의 `resolve_wiring`에서야 거부된다. 기대: 열기 전 거부(잠금·어댑터·열기 바이트 없음)를 단언하는 대화형 시험이 있다.

## 계약의 문제

1. 닫기 요청은 역할 채널이 모두 `안전(확인됨)`일 때만 세션을 닫는다(`finish_round`의 `closing && SafeConfirmed`). 판정 64 K6은 끝 상태가 `지령됨`인 장비에도 `device.close`를 허용하고, UC-4.7은 "첫째를 고르면 안전 순서를 실행한 뒤 창이 닫힌다"고 한다. 확인 읽기로 끝날 수 없는 장비(끝이 언제나 `안전 지령됨(확인 불가)`)가 연결되면 닫기 물음으로는 닫을 수 없고 제어 통로를 끊는 것만 남는다. 어느 쪽이 맞는지 `hbs_cli.md`와 `hbs_shell.md`가 정하지 않는다.
2. 실행이 없는 유휴 벤치의 안전 사다리(유휴 제어 EOF, 박동 만료, 유휴 중 안전 요청, 유휴 만료)는 통전 기록부 정산 말고 남는 기록이 없다(`Live::record`는 실행 밖에서 안전 계획과 무장 사건만 다음 실행에 넘긴다). UC-4.7의 "중단, 안전 순서, 기록 꼬리, 종료"는 실행 기록을 전제한다. 유휴 세션의 안전 결과를 어디에 남기는지 계약이 없다.
3. 허가 발급의 워치독 검사(`permit_binding`: 전원을 댈 수 있는 역할 자신의 그룹에 `watchdog`)와 허가 사용의 검사(`check_arm`: 그 장비의 어느 역할에든 `watchdog`)가 다르다. 발급이 더 엄격해 fail-closed이지만, 같은 장비의 다른 역할이 워치독을 맡는 벤치에서는 사용할 수 있는 허가를 발급하지 못한다. `hbs_engine.md` "4단계 벤치의 무인 허가"가 어느 규칙인지 적지 않는다.

## 확인하지 못한 것

- cargo, gate, 시험을 돌리지 않았다. F2는 실행으로 재현하지 않았고, (가)의 시각은 어댑터가 실행 뒤에 사건을 더 내는지(장비의 스트림 주기)에 달렸다.
- F1이 화면에서 어떻게 보이는지(렌즈 D). 뷰는 관찰 상태가 `무장됨`일 때만 벤치 실행과 허가를 연다(`hbs_view_run/src/launch.rs`, `hbs_view_bench`)로 보여 화면에서 바로 실행을 시작할 수는 없을 것으로 읽었으나 창 시험을 확인하지 않았다.
- Win32 시리얼·HID 층, 탐색의 실제 열거, 기술 파일 바이트(렌즈 B), 묶음 C 바이트(렌즈 C), 결함 장치의 계약 대조(렌즈 E). 판정 75.5의 원인 분석은 적합성 실행기 연결 부분만 읽었다(제품 벤치 링크는 `RECEIVE_RESERVE`를 쓰고 적합성만 `reserve: 0`이었다).
- 실장비의 안전 도달, 보호 되읽기, 최악 안전화 시간(소유자 확인 필요).

REVIEW S47-X 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 verdict=수정 필요
