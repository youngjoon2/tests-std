# S3-X-B 검토 (렌즈 B: 결함 장치와 관문 시험을 계약 글하고만 대조, ADR 0034)
- reviewed_commit: 049ca48246511d3a2173a1f2e31beed73af690a7 | base: b0ba87854ef6f0a20b41498067fd3f1070df40d3 | verdict: 수정 필요

## 수행한 검증
- 읽은 글: worktree의 `AGENTS.md`(main과 같다). 판정 24~27·33·38~42·58·61절. S3-X 보고의 S3-F1 소절, "S3-GATE 재개 검증"의 행별 결함 표, 관문 마감 표와 ACC 대표 시험 표. S3-F1 brief. plan.md의 관문 행·OD-44~46과 7.4절 S3-GATE 행. part-engine.md 1.5·1.6·1.9절과 4절의 S3-F1·S3-GATE. 설계 12장 안전 관문(머리와 G1~G7), 16장 3.6절. 계약 `hbs_testkit.md` 12~15절, `hbs_sim.md` 28~31절(base와의 diff 포함). `safety-gate.md` 전체(행 h 커밋 663de489과의 diff 포함). `fixtures/README.md`의 gate 소절. `hbs_engine.md`·`hbs_link.md`에서는 계약 문장만(17.1 세션 표, late answer 문장, Flow QueueFull 문장).
- 읽은 코드: `hbs_testkit/src`(replay_script, main, loopback, started), `hbs_sim/src`(world.rs의 diff와 world/faults.rs), `hbs_simhost/src`(lib, faults, faults/decode, safety, session의 diff, session/eof, serve의 diff). 결함 장치 시험: testkit `cases/directives`, simhost `tests/faults/mod.rs`와 `execution.rs` 전부, `safety.rs`와 hbs_sim `tests/faults`는 목록과 일부. 관문 시험: `hbs_cli/tests/gate`의 다섯 파일 전부와 `hbs_link/tests/gate`. 관문 칸의 시험 52개를 이름으로 모두 찾았다(전부 허용된 경로). 결함 장치나 상대를 쓰는 것은 본문을 읽었다: control `lost_control`, link `restart`, hosting 두 시험, rpc `termination_flood`·`flow_lanes`, cli `session.rs`의 abort 시험, engine `fault_positions`·`safing` 표·`properties` 일부. fixture와 rig: `fixtures/s3/gate` 전부, `cancel_safe_sim.script`, hbs_adapter rig의 owner-exit 장벽 부분과 `hbs_adapter.md`의 해당 줄.
- 읽지 않은 것: `crates/hbs_engine/src/**`와 `crates/hbs_link/src/**`는 diff도 grep도 하지 않았다. 예외 하나: 한 grep의 glob이 hbs_link/src를 빼지 못해 `crates/hbs_link/src/conformance/runner/safety.rs:423`의 한 줄(적합성 실행기의 note 문자열 "L-CONF-EOF-REPLY: exit 71 …")이 떴다. 결함 장치와 무관하고 판단에 쓰지 않았다.
- cargo와 gate는 돌리지 않았다. 아무 파일도 고치지 않았다.

## 수용 기준 대조
**결함 장치 자체(계약 글 대조). 엄격하게 대조한 결과 어긋난 곳이 없다.**
- 결함 계획 파일(28.6): 키 검사는 닫혀 있다(`schema = 1`, kind별 허용 키, occurrence 1..u32, code 0..255). 모르는 키와 빠진 키는 시작 실패이고 기본값으로 채우지 않는다. 9a·9b 다음에 serve_stdio, 그다음 10a(일지 `create_new`). 파일이 없거나 깨졌으면 서빙하지 않고 일지도 만들지 않는다.
- 세계(28.7): 계획의 차례로 검사하고 첫 실패를 돌려준다. 값 검사 뒤에 DuplicateFault. 호출 수: UnknownRole은 세지 않고 Err는 센다. u32를 넘겨도 포화되지 않는다. Reject는 인자를 보기 전에 답하고, 모델에 없는 항목은 Unsupported가 우선. OutOfLimit은 사건이 아닌 읽기에만, 선언한 자리·단위·출처로 바꿔 넣는다. `fault_ahead`는 세계를 바꾸지 않는다.
- 호스트(28.8): NoReply·LateReply·Exit 모두 쌍둥이에는 결함이 없을 때와 같은 일. 붙잡는 늦은 답은 많아야 하나, 알림(credit, cancel)은 그것을 풀지 않는다. 다음 요청을 받으면 늦은 답을 먼저 쓴다. Exit는 그 요청의 메시지와 답을 버리고, device.safe에서는 뒤 항목을 부르지 않으며, 29절의 줄도 쓰지 않는다. 판정 33의 Exit > NoReply > LateReply는 `HostFault::add`가 지키고 이긴 결함의 일지 줄이 계약의 꼴이다.
- 29절: EOF와 전송 실패가 같은 `eof_safe`를 지난다. 차례는 delay, 연 차례, 항목 차례. no plan·empty plan 줄과 confirmed_by 확인 읽기가 있다. EOF 안전화에서 호스트 결함은 무시하고 쌍둥이 결함은 적용한다. 마지막에 `end` 줄. 일지는 create_new, 첫 쓰기나 flush 실패 뒤에는 더 쓰지 않는다(fail-closed).
- 켜는 길: 결함은 `fault_host`의 current_exe 옆 `.faults`로만 켜진다. 제품 `host`는 계획도 일지도 없다. 제품 코드 어디에도 `hbs-sim-faults`를 부르는 곳이 없다.
- testkit(12.2~12.5): 대본 전체를 검사한 뒤에 자원을 쥔다. late, cut, aside, stall, linger, grip file/port가 계약 그대로. loopback은 127.0.0.1에서만 듣고 누적 바이트 수로 답하며 둘째 연결을 거절한다. `start_bounded`는 뿌리만 99로 끝낸다.
- TS-7, 장비, sleep: 재생 상대와 loopback 상대는 원문으로만 답한다(시뮬레이터의 제품 코덱 사용은 계약이 허용). 결함 장치 시험의 기대는 손으로 쓴 줄과 값이다. 관문 시험의 기대는 fold의 성질이나 손 줄이고 엔진 출력을 베낀 값은 찾지 못했다. TCP는 127.0.0.1뿐, COM·HID·DLL 없음, sleep 없음.

**관문 행.**

| 행 | 시험(위치) | 쓰는 결함 | 행을 닫는가 |
|---|---|---|---|
| G1 | gate::positions `every_generated_call_position…`, `cleanup_continues…`; gate::runs `real_engine_fault_simulator…` | 순수 입력(시뮬레이터 세션 모양만): Reject→DeviceRejected, NoReply·LateReply→둘 다 Unknown{Deadline}, Exit→PortLost, ControlEof→ControlLost, OutOfLimit 20 V(setpoint·voltage). 실제 프로세스: hbs-sim-faults의 여섯 계획(on#1, voltage#1, off#1) | 부분적. F1·F2·F3·F5·F10 |
| G2 | gate::runs `real_simulator_confirms…`, engine scenarios `foreign_setpoint…` | empty 계획(상대가 시작되지 않음), foreign_setpoint의 OutOfLimit setpoint#1 | 대체로 닫는다. F7 |
| G3 | control `eof_during…`, `a_missing_heartbeat…`(실제 hbs.exe와 재생 상대 `cancel_safe_sim.script`), engine arming(주입한 시계) | 제어 EOF, 심장박동 중단. 결함 시뮬레이터와 쌍둥이 없음 | 대체로 닫는다. F11 |
| G4 | gate::crash rig(idle/blocked/grace, start_bounded·end_root_after), crash의 실제 엔진(no_reply.faults.toml) | 뿌리만 종료, 막힌 invoke, grace 50 ms, 무응답 | 닫는다. F8은 경미 |
| G5 | gate::rehearsal(relay_left `! stall` at device.safe와 제어 EOF, relay_right 확인), link gate(정지·정상·safe_failure `! linger`), engine durability(순수) | stall, commanded false, EndAdapter | 대체로 닫는다. 실제 프로세스 재시작이 칸에 없다(F10) |
| G6 | engine arming, rpc reserve flood, engine streams | 결함 장치를 쓰지 않음(순수, rpc 상대) | 칸대로. 깊이 보지 않았다 |
| G7 | gate::orphans(`! grip file` / `! grip port` + `! linger`, owner `! hold`, 스크래치 저장) | 고아의 파일·포트 점유와 EOF 무시 | file 갈래는 닫는다. port 갈래가 약하다(F6) |
| I1~I12 | 순수·라이브러리 시험(catalog, files, bench, engine) | 결함 장치를 쓰지 않음 | 위치만 확인 |
| I13 | rpc `queue_full…`(받는 큐 홍수), hosting `a_credit_on_closed…`(Closed), cli `a_credit_refused_on_the_abort_path…`(`! exit 0` → Closed) | 홍수, 상대 끝남 | 닫지 못한다(F4) |
| Q1 | engine durability, pack_commands | 어댑터 종료, 잘못된 기술 파일 | 칸대로 |
| Q2 | hosting `a_silent_endpoint…`, rehearsal의 일지=대본 | 무응답 상대와 수신 일지 | 닫는다 |
| Q3·Q4·Q6 | engine 순수와 rehearsal | 결함 장치를 쓰지 않음 | 위치만 확인 |
| Q5 | engine interruption, rehearsal(right는 상태 읽기로 Confirmed, left는 Unknown) | stall | 닫는다 |
| Q7 | engine durability·images, rehearsal(첫 호출 앞에 새로 연 저장으로 의도 확인) | 기록 실패, 의도 | 닫는다 |
| R1~R4 | "별도 대조 필요", "소유자 확인 필요"로 남아 있다 | | "확인"으로 바꾼 칸이 없다. 정직하다 |

- `safety-gate.md`의 행 h 이후 변경은 확인 결과·시험 이름 칸, G1의 확인 방법(판정 38.5), S3-ON의 소절뿐이다.
- ADR 0034 결정 2의 셋째 보완(행마다 쓰는 결함)은 보고서에 표가 있다. 다만 I13의 기술이 시험과 다르고(F4), G1의 기술은 순수 LateReply가 Deadline과 같다는 것과 safe_exit가 본문에서 일어난다는 것을 적지 않는다.

## 결함
F1 [주요] crates/hbs_cli/tests/gate/positions.rs:80(`SessionShape::SIMULATOR`), crates/hbs_engine/tests/stage_three/fault_positions.rs:10-14. 설계 12장 안전 관문 머리("관문 시험은 벤치 모양의 기계를 … 연습 세션으로 몬다"), `hbs_engine.md` 17.1(연습 세션은 벤치와 같은 규칙), G1.
   실패 방식: G1의 위치×결함 교차는 시뮬레이터 세션 모양에서만 돈다(무장 없음, 끝 안전은 `Effect::Safe` 한 갈래). 실제 프로세스 쪽 runs.rs도 `hbs run --simulated`. 벤치 모양의 연습 세션(`rehearsal_config`: 무장, 기록부 의도, 접속점별 SafetyEffect 사다리)에서 위치마다 결함을 넣는 시험은 fault_positions 하나이고, 그 결함은 제어 상실 세 갈래와 기록 실패뿐이며 장비 답은 언제나 Done이다. 그래서 연습·벤치 길의 준비, 본문, 정리, 끝 안전에서 호출 하나가 거부, 결과 불명, 포트 상실, 한계 밖 값을 받았을 때 엔진이 통과로 접거나, 남은 정리나 사다리를 건너뛰거나, 채널 이름을 잃어도 G1의 세 시험과 fault_positions는 모두 통과한다. 기대: G1의 결함 종류가 관문이 모는 연습 세션의 동작 위치마다 들어가고 판정 38의 위치별 결과가 단언된다.

F2 [주요] positions.rs:146-163(`Effect::StoreSafePlan`과 `Effect::Safe`는 언제나 Done, commanded true), :243·:393(OutOfLimit은 setpoint와 voltage에만). G1, 판정 38.3.
   실패 방식: 교차는 `Effect::Call`의 차례에만 결함을 넣는다. 끝 안전의 `device.safe` 요청 자체와 안전 계획 저장에는 거부, 무응답, 늦은 응답, 종료, 제어 EOF가 한 번도 들어가지 않는다. 끝 안전 위치에서 결함을 받는 것은 확인 읽기(`output`)뿐이고 그 읽기에도 한계 위반(안전이 아닌 값, 예: `output=on`)은 넣지 않는다. 그래서 끝 안전 요청이 무응답·종료·거부로 끝났는데 엔진이 채널을 확인됨으로 적거나 4가 아닌 코드를 내도, 확인 읽기가 `on`인데 확인됨으로 적어도 G1 칸의 시험이 실패하지 않는다. 일부 칸은 G1에 이름 없는 시험이 본다(2단계 `safing::every_cell_of_the_end_state_table`, `peer_faults`, rehearsal의 stall). 빠진 칸은 판정 38.3과 2단계 끝 상태 표가 서로 다른 답을 내는 칸이다(계약의 문제 1). positions.rs의 이력(4dff90f0 → 8421b605)에 이 칸이 있다가 빠진 흔적은 없다. 엔진에 맞춰 줄였는지는 기록으로 판정할 수 없다.

F3 [주요] fixtures/s3/gate/safe_exit.faults.toml(off의 첫 호출, exit 71), crates/hbs_cli/tests/gate/runs.rs:95·140. fixtures/README.md gate 표("안전 `off` 첫 호출의 종료 코드 71"), `safety-gate.md` 4절의 G1·G5 입력, 판정 38.3.
   실패 방식: runs.rs는 safe_exit를 power.hbt로 돌리는데 power.hbt 8번 줄의 본문 `main.off`가 `off`의 첫 호출이다(`hbs_sim.md` 28.7의 4: device.invoke와 device.safe 항목은 한 차례로 센다). 그래서 이 결함은 끝 안전이 아니라 본문에서 일어나고, 실제 결함 시뮬레이터로 끝 안전 위치에 결함을 넣는 실행은 하나도 없다. runs.rs는 여섯 계획 모두에 "모든 테스트가 Pass가 아님"을 단언하는데, 결함이 이름대로 끝 안전에서 일어나면 판정 38.3대로 판정이 Pass로 남고 코드가 4여야 하므로 이 단언과 어긋난다. 일지의 결함 줄에서 메서드를 보지 않아 시험은 결함이 어느 위치에서 일어났는지 모른다. 4절이 G5 입력으로 적은 parallel.hbt와 safe_exit의 조합을 쓰는 시험도 없다.

F4 [주요] safety-gate.md의 I13 칸: crates/hbs_rpc/tests/transport/termination.rs:60, crates/hbs_link/tests/hosting/mod.rs:339, crates/hbs_cli/src/session.rs:1898. I13("credit 거절이 '연결이 끝남'과 '차선이 참'을 가른다. testkit 수단도"), 2절 I13의 실제 프로세스 몫("차선 포화"), `hbs_testkit.md` 12.2의 `! stall`, `hbs_link.md`의 Flow QueueFull 문장.
   실패 방식: 대표 시험 `queue_full_notifies_without_consuming_events_and_preserves_the_terminal_fault`는 상대가 알림을 넘치게 보내 받는 큐가 차는 경우(`termination_flood`)이지 보내는 차선이나 credit 거절이 아니다. 나머지 둘은 상대가 끝난 뒤의 Closed 갈래다. 살아 있는 연결에서 Flow 칸이 차서 credit이 QueueFull로 거절되는 갈래는 어느 I13 시험에도 없다. `! stall` 상대는 testkit 자기 시험과 G5의 안전 요청 정지에만 쓰였다. 그래서 링크나 호출자가 찬 차선의 credit 거절을 포트 상실로 다루거나 그 반대로 다뤄도 I13의 세 시험은 통과한다. 보고서의 행별 표와 마감 표가 시험이 보이는 것과 다르다.

F5 [경미] positions.rs:236. G1의 "늦은 응답".
   실패 방식: 교차의 LateReply는 NoReply와 같은 `CallReply::Unknown { cause: Deadline }`이라 LateReply 열은 NoReply 열의 되풀이다. 늦은 답이 실제로 도착하는 경우는 runs.rs의 late_reply 하나(본문 `on` 한 자리, 늦은 답은 끝 안전 요청 때 풀림)이고 판정이 Pass가 아님과 끝 상태 하나만 본다. 준비, 정리, 끝 안전의 교환에서 늦게 온 답이 다음 저장이나 안전 요청을 시작하거나 다른 교환의 답으로 읽혀도 관문 시험은 실패하지 않는다.

F6 [경미] crates/hbs_cli/tests/gate/orphans.rs:200(port 갈래). G7.
   실패 방식: file 갈래는 공유 위반으로 열리지 않음과 거둔 뒤 열림을 단언하지만 port 갈래는 일지에 `# port ` 줄이 있다는 것만 본다. 고아가 포트를 실제로 쥐지 않았거나, 다른 주소를 쥐었거나, 거둔 뒤에도 놓지 않아도 통과한다.

F7 [경미] runs.rs의 foreign_setpoint 갈래. 2절 G2의 실제 프로세스 몫("수신 기록으로 한계 밖 호출이 상대에 도달하지 않음").
   실패 방식: 남의 설정값 뒤의 `on`이 상대에 닿지 않았다는 근거는 엔진 자신의 기록뿐이다. 결함 시뮬레이터의 일지에는 받은 요청이 남지 않는다. 엔진이 `on`을 보내고도 보내지 않은 것으로 적으면 통과한다.

F8 [경미] crates/hbs_cli/tests/gate/crash.rs:151·187·244. G4("호출이 막힌 중의 EOF").
   실패 방식: (가) 실제 엔진과 결함 시뮬레이터의 시험은 진행 프레임 뒤에 뿌리를 끝내는데 그 순간 `on`이 무응답으로 붙잡혀 있었는지 단언하지 않는다(일지의 `fault … no_reply` 줄을 보지 않음). 엔진이 `on`을 보내기 전에 끝나도 통과한다. (나) rig 시험의 idle 기대가 8421b605에서 `end 0`에서 `end 74`로 바뀌었고 S3-ON(a62bc3c5)이 `--after-owner-exit` 장벽을 더해 첫 안전 항목이 부모 종료 확인 뒤에만 돈다. 그래서 어댑터가 먼저 EOF를 보는 차례(`end 0`)는 G4에서 더 돌지 않고 `hbs_adapter.md` 3.2의 "부모가 어느 순간 죽었는지에 따라 안전 동작이 달라지지 않는다"는 한 차례에서만 보인다.

F9 [경미] crates/hbs_simhost/src/session.rs:200·234·642, session/eof.rs:10·63. AGENTS 10절, 판정 32.
   실패 방식: `safe_round`는 쓰기만 하고 읽는 곳이 없다. 회차를 닫는 규칙도 `device.`로 시작하는 모든 요청에서 닫아 `device.kick` 하나로도 닫힌다(판정 32와 다르다). 지금은 동작을 바꾸지 않는다.

F10 [경미] safety-gate.md 1절의 G1·G5 칸과 4절의 입력 표. 2절의 확인 몫, 4절의 입력 대응.
   실패 방식: (가) 2절이 G1의 실제 프로세스 몫으로 적은 "제어 EOF"와 "수신 기록"을 G1 칸의 시험이 보지 않는다. 실제 엔진의 제어 EOF는 G3의 lost_control과 hbstudio의 `run/close.rs`에 있지만 G1 칸에 없고, lost_control은 판정이 Pass가 아님을 단언하지 않는다. (나) G5 칸의 실제 프로세스 시험은 모두 시뮬레이터 역할이라(30.1절: 시뮬레이터는 안전 전용 재시작을 하지 않음) "한 번 재시작"의 근거가 칸에 없다. `link::restart::one_safe_only_restart_reopens_the_same_device_and_uses_its_new_remote_id`가 있지만 이름이 칸에 없다. (다) 4절이 입력으로 적은 parallel.hbt, stalled.script, safe_exit(G5용)는 어느 프로세스 관문 시험도 쓰지 않는다.

F11 [경미] crates/hbs_cli/tests/control/mod.rs:43-160(`lost_control`, G3 칸의 두 시험). G3("쌍둥이가 안전해진다"), 2절 G3의 실제 프로세스 몫.
   실패 방식: 시뮬레이터 자리는 재생 상대(`cancel_safe_sim.script`)이고 쌍둥이가 없다. 시험은 기록에 EndState 사건이 있다는 것만 보고 그 값(Confirmed)은 단언하지 않는다. 엔진이 EOF 뒤 확인 읽기의 답을 무시해 Unknown이나 Commanded로 적어도 통과한다.

## 계약의 문제
1. 판정 38.3과 2단계 끝 상태 표(HB-17, `safing::every_cell_of_the_end_state_table`)가 다른 답을 낸다. 끝 상태 표는 쓸 수 있는 확인 읽기가 어댑터의 말과 상관없이 확인됨이나 실패를 정한다. 시뮬레이터에서 끝 안전 요청의 NoReply·LateReply는 세계 효과를 남기므로(28.4) 확인 읽기는 off이고, 표로는 Confirmed·코드 0, 판정 38.3으로는 미확인·코드 4다. F2와 F3의 빠진 칸이 바로 이 칸이다. 주도 세션이 정할 일이다.
2. 정리와 끝 안전 도중 제어 EOF의 종료 코드가 정해지지 않았다. 판정 38.4("제어 EOF는 실행의 중단, 코드 2, 미확인이면 4")와 38.2·40.2("정리 결함은 판정과 코드를 바꾸지 않는다")가 겹친다. 시험은 정리 쪽에서 Clean을 단언하고(positions.rs:506) 끝 안전 쪽에서는 코드를 단언하지 않는다(:324).
3. "모든 동작 위치"가 `safety-gate.md`에 열거되어 있지 않다. 교차가 덮는 위치: 파일·테스트의 준비와 정리, 직선·repeat-step·그룹 호출의 본문, 끝 안전의 확인 읽기. 위치인지 정해지지 않은 것: `for each`, `watch`, `wait until`, `within`, 스트림 `start`·`stop`·`attach`, 안전 계획 저장, 연습 세션의 사다리 걸음(cancel, 재시작 뒤의 열기·저장).
4. 엔진 입력에는 늦은 답이 없다(호출 하나에 Reply 하나, 기한은 Unknown). 2절은 "모든 위치 × 결함 종류"를 순수 쪽에 두었다. 늦은 응답의 고유 동작을 실제 프로세스 쪽이 위치마다 맡는지 정해야 한다(F5).
5. `hbs_adapter.md` 143줄은 rig 인자가 `--case`와 `--journal`뿐이고 숨은 옵션이 없다고 적고, 197줄은 `--after-owner-exit`를 더한다(F8 (나)).

## 확인하지 못한 것
- 엔진과 링크의 소스를 읽지 않았으므로: 늦은 답과 Flow QueueFull 갈래를 다루는 단위 시험이 `hbs_engine/src`나 `hbs_link/src` 안에 있는지(있더라도 관문 칸에 이름이 없다), 연습 세션과 시뮬레이터 세션이 위치를 같은 코드로 다루는지(F1의 실제 위험의 크기).
- 시험을 돌리지 않았다(crash.rs idle 갈래가 결정적인지 포함).
- I1~I12, Q1, Q3, Q4, Q6, G6의 순수 시험은 위치만, hbstudio의 `tests/run/close.rs`는 단언 목록만, hbs_sim의 `tests/faults`와 hbs_simhost의 `tests/faults/safety.rs`는 목록과 일부만.

REVIEW S3-X-B 049ca48 verdict=수정 필요
