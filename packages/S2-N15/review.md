# S2-N15 검토
- reviewed_commit: 7de53a886accdff5fceb95db07e1232981547c9d | base: d33de665e9858870a2514ce55361417ed0960f99 | verdict: PASS

검토 에이전트 둘이 행으로 나눠 보았고(행 r1 `d33de66..4d4fb79` 묶음 B의 서빙, 행 r2 `4d4fb79..7de53a8` 계약 24의 쌍둥이와 마무리), 이 문서는 두 결과를 묶은 것이다. 묶으면서 결함마다 그 자리를 `7de53a8`에서 다시 읽었다.

## 수행한 검증
- 읽은 것
  - `AGENTS.md`(Rev 14), `brief.md`, `scope.txt`, `report.md`(행 r1과 행 r2 소절).
  - `S2-C\decisions.md`의 17, 24, 33, 34, 39, 40, 43, 46절. `S2-C\part-proto.md` 3.5.2절. `S2-C\plan.md`의 S2-N15 행.
- 두 행이 읽은 것(각 행의 결과에서)
  - 행 r1: `git diff d33de66 4d4fb79` 전부(`src/main.rs`, `serve.rs`, `session.rs`, `stream.rs`와 그 단위 시험 넷, `tests/bundle_b`, `streams`, `support`, `session`, `ends`, `transcripts`, `hbs_simhost.rs`, `hbs_sim.md`).
    - 계약과 견줌: base `hbs_sim.md` 2.1, 5.5, 6.3, 6.4, 20~27절, `hbs_wire.md` 6, 6.1, 17.1, 17.2, 20.1~20.11절, `hbs_rpc`의 `Server::notify`와 `respond`.
  - 행 r2: `git diff 4d4fb79 7de53a8` 전부(`src/args.rs`, `main.rs`, `start.rs`, 새 `tests/twins`, 옮긴 시험들, `hbs_sim.md`).
    - 지금 트리의 `session.rs` 전체, `hbs_bench`의 `decode_dut_layer`와 `resolve_profile`, `hbs_wire`의 `decode_units`, `pack_unit_table`, `encode_units`, `hbs_testkit`의 `supervise`.
    - 대화록 열여섯(`fixtures\s2\transcripts\`, `fixtures\s2\demo\transcripts\`)이 어느 시험에 드는지 대조했다.
- 묶은 이가 직접 본 것
  - worktree: HEAD = `7de53a8`, 작업 트리 깨끗. 커밋 둘(`4d4fb79`, `7de53a8`).
  - 범위: 바뀐 경로 18개가 모두 `scope.txt`의 `path` 줄 안이다(`crates/hbs_simhost/src/*.rs`, `tests/**`, `docs/interfaces/hbs_sim.md`). `fixtures\`, `hbs_cli`, `Cargo.*`는 바뀌지 않았다.
  - `git grep NotInThisStage 7de53a8 -- crates/hbs_simhost`: 0건.
  - 더한 줄에서 private 값(드라이브 경로, 사용자 이름, COM 포트, 사설 주소)을 grep했다. 0건.
  - 크레이트의 `sleep`, `std::net`, `Instant`, `env::var`: 없다. 실제 시간 한도 `SIM_REPLY`(10 s)는 세 곳이 쓴다(`session` 728행, `streams` 685행, `twins` 400·418행). 모두 답으로 촉발하는 실패 상한이고 26절의 S1-R 판정 그대로의 한도라 결함으로 보지 않았다.
  - `serve.rs`의 `classify`: 알림 `device.credit`만 `Normal`이다.
- 결함마다 다시 읽은 자리
  - 행 r1 F1: `session.rs` 572-592행(`advance`), 597-605행(`advance_in_steps`), 555행(`safe`의 답). base의 `advance`(`git show d33de66`, 464-480행)는 답을 세계를 움직이기 전에 지었다.
  - 행 r1 F2: `tests/support/sessions.rs`의 `answer`(363행), `message`(386행), `no_message_waits`(402행), `replay`(480행~). `sim_streams.transcript` 35-39행의 블록. `streams`의 stdout 비교 두 시험(94행, 138행).
  - 행 r1 F3: `session.rs` 548행.
    - 대화록마다 `device.event` 줄 위의 호스트 메서드를 awk로 셌다. `device.invoke` 아래가 `s3_cycle`의 다섯과 `stream_faults`의 둘이고, `device.safe` 아래는 어디에도 없다.
    - `twins` 174-260행의 `device.safe` 사례는 사건을 내지 않는 `close`다.
  - 행 r2 F1: `tests/start/mod.rs` 592-650행, `layer`(94-99행, `name`과 `extends`만 쓴다), `fixtures/s2/example/duts/ecu_b.dut.toml`(`[rail.vbat]`, `[image]`, `[var]`만 쓴다), `src/start.rs` 97-110행.
  - 행 r2 F2: `hbs_sim.md` 941행(base와 같은 글), 1314행(base 1299행과 같은 줄).
  - 행 r2 F3: `hbs_sim.md` 1271행. 22절 계약 29e 표의 "`device.open`에서 `opened`나 `ratings_to_wire`의 `Err`". `session.rs` 316-329행. `tests/` 아래에서 그 `Err`에 닿는 사례를 grep했다. 0건이다. 1298행과 1307행의 "시험으로 닫지 못한 길"에도 없다.
- 뺀 결함: 없다. 두 행의 결함 여섯이 모두 사실이었다.
- 합친 것: 계약의 문제에서 H42(행 r1의 2, 행 r2의 1)와 H46(행 r1의 4, 행 r2의 2).
- 등급: 여섯 모두 경미로 두었다.
  - 수용 기준 1~5는 모두 시험이 있다.
  - 시험이 놓친 동작 가운데 F2의 둘(credit 밖으로 보냄, 답을 메시지 앞에 씀)은 다른 시험(`streams`의 stdout 비교)이 잡는다.
  - F5는 지금의 본문으로 닿지 않는 길이다.
  - 나머지는 문서가 실제 검증보다 넓게 말하는 것이다.
- cargo, gate, 변이 시험은 돌리지 않았다(지시).

## 수용 기준 대조
1. **실제 시뮬레이터 대화록.** 충족.
   - `bundle_b`가 일곱(`sim_streams`, `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `pair`, `demo_fan`)을 줄마다 보내고 가린 뒤 바이트로 견준다. `demo_fan`은 `rig_a`의 입력과 단위 입력으로 띄운다.
   - `transcripts`가 `a_<id>` 여섯을 본다.
   - `sim_streams`의 `rejected` 두 줄은 `assert_line`이 `code`, `message`, `data.kind`, 비지 않은 `detail`로 견준다(`hbs_wire.md` 20.6절).
   - `stream_faults`, `a_peer_faults`, `a_sim_lost`는 재생 상대가 답하는 대화록이라 해당하지 않는다.
   - 한계: F2(재생이 메시지와 답의 차례, `< ` 줄이 없는 블록 뒤를 보지 못함).
2. **1단계 대화록(R-6).** 충족.
   - R-6의 답 `a_<id>`대로 `transcripts`, `premises`, `reissues`가 재발행본을 본다.
   - `fixtures/s1/transcripts/`는 그대로이고, 이 크레이트에 그것을 읽는 시험은 없다.
   - C19는 `fixture.no_such_method`가, C20은 `a_sim_faults`의 `undeclared`가 고정한다.
3. **기다림, 결정성, credit 밖으로 보내지 않음.** 충족.
   - `streams::the_end_of_stdin_while_a_message_waits_for_credit_ends_with_code_0_and_nothing_beyond_credit`: 코드 0이고, stdout이 `rpc:16`까지의 줄 그대로다. credit 0의 구독도 본다.
   - 기다리는 동안 온 요청: `requests_that_come_...`, `sixteen_..._seventeenth_...`.
   - 결정성: `bundle_b::a_session_writes_the_same_lines_twice_and_whenever_its_credit_comes`(`demo_fan` 포함).
   - credit 밖으로 보내지 않음: 위 `streams` 시험의 stdout 비교가 실제로 잡는다.
   - 한계: F2(결정성 시험의 "같은 차례"는 대화록의 차례를 되풀이한다).
4. **계약 24의 쌍둥이.** 충족.
   - `twins`의 넷이 보인다.
     - 열기 답: `ecu_a`의 다섯, `demo.fan@1`과 `rpm` 정격, 1단계 `supply@1`.
     - 채널이 없는 장치의 `twin`: 안전 계획, 호출, 구독, 안전 답. 다른 채널은 거부다.
     - 사건 읽기의 호출은 `unsupported`다.
     - 시각 0의 사건(결정 33절의 5).
     - 사건 줄의 상한: 구독 없는 `sim.advance` 여덟이 모두 답을 받는다. 전제는 `hbs_sim`으로 먼저 보였다. 혼자 넘치는 호출은 `rejected`이고 시각과 세계가 그대로다.
   - 정격의 거부는 `streams`가 본다.
   - `std_supply_v1()`과 `demo_fan_v1()`의 `twin.rating`이 비지 않아 정격을 비운 답은 잡힌다.
5. **`NotInThisStage`, 하류, gate.**
   - 크레이트에 `NotInThisStage`가 없다(0건).
   - `hbs_cli`의 시험과 핵심 gate PASS는 보고서의 gate 출력(`Selection: ... crate entries [hbs_cli]`, `[gate] PASS (core: ...)`)에 기댄다.

18.1절과 19.1절(행 r2의 본문)은 계약대로다.
- 인자의 차례와 `PROFILE_CHAIN_MAX`.
- 단위 표는 `decode_units`와 `pack_unit_table`로만 짓는다.
- 층마다 `decode_dut_layer(.., None)`를 부르고, 그다음 `resolve_profile`을 부른다.
- 실패의 줄은 층의 경로나 잎의 경로를 적는다.
- `with_units`의 문제는 버린다(H38, 19.1절의 3).

## 결함
F1 [경미] `crates/hbs_simhost/src/session.rs:548`(`safe`의 `self.take_events()?`)과 `tests/`. 어긴 요구: `hbs_sim.md` 26.1절 "21.2절의 줄과 22절의 계약 29e 줄마다 사례 하나 이상", 21.2절 `device.safe` "항목마다의 `World::invoke` 뒤에 사건을 꺼내고, 답 앞에 보낸다(V2)", AGENTS 9절(시험의 질). (행 r1 F3)
   실패 방식:
   - 548행을 뺀 호스트를 생각한다. 안전 항목이 낸 사건은 세계의 줄에 남는다. 그 사건은 다음 세계 호출의 답 앞으로, 곧 다른 교환 아래로 간다.
   - 그래도 모든 시험이 통과한다.
     - 기준 대화록 어디에도 `device.safe` 아래 `device.event`가 없다.
     - 구독이 있는 유일한 `device.safe` 사례(`twins::a_device_without_channels_is_called_on_the_channel_its_endpoint_names`)는 사건을 내지 않는 `close`를 부른다.
   - 기대: 구독한 사건 읽기의 사건을 내는 안전 항목이면, 그 메시지가 `device.safe`의 답 앞에 서는 것이 시험으로 보인다.
   - 538-546행의 되돌리기(H43)에도 사례가 없다. 이것은 26.1절이 닫지 못한 길로 밝혔다.

F2 [경미] `crates/hbs_simhost/tests/bundle_b/mod.rs:13-20`(모듈 문서의 "The slips these catch"), `tests/support/sessions.rs:363`(`answer`), `:386`(`message`), `:480`~(`replay`), `docs/interfaces/hbs_sim.md:1295`("나온 줄의 열이 셋 다 같다"). 어긴 요구: AGENTS 9절(시험의 질: 이름 붙인 변이를 그 시험이 잡는다), 12절. (행 r1 F2)
   실패 방식:
   - (a) credit을 기다리지 않는 호스트.
     - `sim_streams`의 `rpc:17`에서 `hbs-sim.exe`가 credit 없이 600 ms 메시지와 `rpc:17`의 답을 곧바로 쓴다고 하자(B6 위반).
     - `replay`는 `< ` 줄이 없는 블록(`rpc:17`, `u9`의 credit) 뒤에 아무것도 보지 않는다.
     - `u1`의 credit 블록에서 `Live::message`가 이미 와 있던 메시지를 꺼내고, `Live::answer`가 이미 준비된 답을 꺼낸다.
     - 그래서 `bundle_b::sim_streams`와 결정성 시험이 통과한다.
   - (b) 요청의 답을 그 요청이 낳은 메시지보다 먼저 쓰는 호스트. 이것도 통과한다.
     - 메시지는 `Events`에서, 답은 `PendingResponse`에서 따로 꺼낸다.
     - `received`는 시험이 부른 차례로 쌓인다. 그래서 결정성 시험의 "같은 차례"는 대화록의 차례를 되풀이할 뿐이다.
   - 모듈 문서는 "a message sent outside credit or out of its order"와 "an answer before the messages its request produced"를 잡는다고 적는다.
     - 실제로 그 둘을 잡는 것은 `streams`의 stdout 비교 두 시험(`the_end_of_stdin_...`, `requests_that_come_...`)뿐이다. 그것도 `sim_streams`의 `sim.advance`(`rpc:13`)에서만이다.
     - `device.invoke` 아래의 메시지(`s3_cycle`의 다섯)에는 메시지와 답의 차례를 보는 시험이 없다.
   - 기대: 이 모듈이 이름 붙인 변이에서 이 모듈의 시험이 실패하거나, 이름 붙인 변이가 잡는 것과 맞는다.

F3 [경미] `crates/hbs_simhost/tests/start/mod.rs:592-650` `a_profile_chain_up_to_its_bound_is_resolved_leaf_first`. 어긴 요구: AGENTS 9절, 12절("시험은 동작이 깨지면 실패해야 한다"). 이 시험이 이름 붙인 변이 "a host that takes one file only"를 다 잡지 못한다. (행 r2 F1)
   실패 방식:
   - 사슬의 고리는 맞는지 본 뒤, 프로필은 사슬의 마지막 파일(뿌리) 하나로 짓는 호스트를 생각한다.
     - 8 파일 사슬의 `c1`~`c7`은 `name`과 `extends`만 쓴다(`layer`, 94-99행). 그래서 `board_a` 하나로도 `a_pass`의 두 답이 같다.
     - `ecu_b`는 `[rail.vbat]`, `[image]`, `[var]`만 바꾼다. 그리고 이 사례는 `initialize` 하나만 견준다.
     - "two duts"와 거꾸로 된 사슬은 고리에서 걸려 기대대로 코드 2다.
   - 그래서 `tests/start`가 모두 통과한다. 잎만 읽는 변이는 잡힌다(보고서의 변이 시험).
   - 가까운 층이 쓴 값이 뿌리의 값을 이겨 세션에 닿는지 보는 사례가 크레이트의 어느 시험에도 없다.
   - 기대: 이름 붙인 변이에서 시험이 실패한다.

F4 [경미] `docs/interfaces/hbs_sim.md:1271`(26절 "22절의 거부마다 사례 하나 이상"), `:1298`과 `:1307`(26.1절 "시험으로 닫지 못한 길"). 어긴 요구: 결정 24절의 요청 6(26절의 시험 목록을 맞춘다), AGENTS 2절의 8(검증 수준을 드러낸다). (행 r2 F3)
   실패 방식:
   - 이 꾸러미가 다시 쓴 26절의 줄은 22절의 거부마다 사례가 하나 이상 있다고 적는다.
   - 그런데 22절 계약 29e 표의 "`device.open`에서 `opened`나 `ratings_to_wire`의 `Err`"(H33, `src/session.rs:316-329`)에 닿는 사례가 `crates/hbs_simhost/tests/`에 없다.
   - 26.1절의 두 "시험으로 닫지 못한 길"(행 r1의 목록과 "그대로"라는 행 r2의 줄)에도 이 길이 없다.
   - 기대: 사례가 없는 22절의 갈래가 모두 닫지 못한 길로 이름이 적힌다.

F5 [경미] `crates/hbs_simhost/src/session.rs:572-592`(`advance`), `:597-605`(`advance_in_steps`), 그리고 같은 꼴로 `:555`(`safe`의 `encode(&SafeDone ..)`). 어긴 요구: `hbs_sim.md` 22절 "오류 답은 아무것도 바꾸지 않는다", 25절 보장 5. (행 r1 F1)
   실패 방식:
   - base는 `SimAdvanced`의 답을 세계를 움직이기 전에 지었다(`d33de66`의 464-480행). 이 꾸러미는 세계를 움직인 뒤에 짓는다.
   - 되돌리기는 `steps()`의 `Err`(걸음의 길)와 `EventOverflow`(`safe`)에만 붙어 있다.
   - `encode`가 `Err`를 내면 무엇이 관찰되나.
     - 구독 없는 길: `World::advance(to)`와 사건 버리기가 이미 끝났다. 그 뒤에 오류 `rejected`가 나가고, 시각은 `to`에 남는다.
     - 걸음의 길에서 걸린 항목이 없을 때: 결과가 같다.
     - `safe`: 쥐고 있던 `before`로 되돌리지 않은 채 오류 `rejected`가 나간다.
   - 기대: 거부한 `sim.advance`와 `device.safe` 뒤에 시각과 세계가 그 요청 앞 그대로다.
   - 지금의 본문으로는 닿지 않는 길이다(답의 꼴이 `u64` 하나와 채널 목록이다).

F6 [경미] `docs/interfaces/hbs_sim.md:941`(17절 "상태"의 "18~25절의 1단계 글대로 동작한다"), `:1314`(27절 "없는 것" 표의 "다른 네 타입의 쌍둥이와 정격" 줄). 어긴 요구: 결정 17절(꾸러미가 끝낸 단계 상태를 적은 글은 참으로 고친다). (행 r2 F2)
   실패 방식:
   - 두 줄은 base 그대로 남았다.
   - 17절의 상태 줄은 호스트가 18~25절의 1단계 글대로 동작한다고 적는다. 지금은 아니다.
     - 둘째 `dut`은 사용 오류가 아니다.
     - 열기 답이 모든 타입에 `["1"]`을 싣지 않는다.
     - 알림 `device.credit`은 `Lossy`가 아니다.
     - 같은 절의 넷째 항목(944행)과 21.3절이 이 줄과 맞지 않는다.
   - 27절의 표는 그 네 타입의 쌍둥이와 정격을 여전히 "이 단계에 없는 것"으로 적는다. 21.3절과 26.1절은 S2-N15가 그것을 서빙한다고 적는다.
   - 기대: 호스트 절이 지금의 상태 하나만 적는다.

## 계약의 문제
1. **사건을 꺼내는 자리.** 지시와 결정 33절의 5는 21.2절의 `sim.advance` 2단계와 어긋난다.
   - 지시와 결정 33절의 5: "모든 호출과 바뀌는 순간마다 사건을 꺼내 사건 큐가 65 536 아래에 머문다".
   - 21.2절의 `sim.advance` 2단계: 살아 있는 구독이 없으면 `World::advance(to)` 하나이고, 사건은 그 끝에서 꺼낸다. 구현은 이 글대로다.
   - 결과: 바뀜 시각마다 사건을 6.5개 넘게 내는 모델에서, 구독 없는 긴 `sim.advance`(바뀜 시각이 10 000 가까이)는 `EventOverflow`이고 `rejected`다. 같은 진행이 살아 있는 구독이 하나라도 있으면 걸음으로 가서 통과한다.
   - 그러면 구독이 있느냐가 시간이 갈 수 있느냐를 가른다. 다음 글과 맞지 않는다.
     - B5와 21.2절의 "쌍둥이는 듣는 이와 상관없이 사건을 낸다".
     - 25절과 부록 C 3.5.2절의 "구독하지 않은 스트림 때문에 `sim.advance`가 멈춘다"(가정하면 안 되는 것).
   - `twins::the_host_takes_the_events_of_every_call_so_the_event_queue_stays_under_its_bound`의 "seven" 사례가 지금의 답을 고정한다.
   - 주도 세션이 정할 일이다.
2. **H42와 21.1절의 3.**
   - 1087행의 동작 규칙 "`m`이 읽기면 인자가 하나라도 있으면 거부다"는 1단계의 글이다. 이 글은 5.5절의 1, 그리고 기준 `s2_flash`의 `probe.read32 addr=...`, `probe.var name=...`과 맞지 않는다.
   - 구현은 대화록을 따랐다. 두 행 모두 그것에 동의한다.
   - 이 꾸러미는 1099행에 "위 3의 읽기 줄은 인자가 없는 읽기의 것이다"를 더했다. 이것은 계약이 적은 동작을 읽기로 좁힌 것이다. 결정 17절은 "Behaviour the contract states is not changed there"라고 했다.
   - 21.1절의 글을 계약 변경으로 맞춰야 한다.
3. **H43.** `device.safe`의 `EventOverflow`를 요청 전체의 `rejected`로 하고, 앞 항목까지 되돌린다.
   - 22절의 "어느 요청이든 세계의 `EventOverflow` → `rejected`"와 "오류 답은 아무것도 바꾸지 않는다"를 함께 세우는 읽기다.
   - 21.2절 "세계의 사건"의 "세계는 그 호출 앞 그대로다"와 21절 표의 "`Ok(Done)`이 아니면 `commanded` 거짓"을 따르면, 그 항목만 `commanded` 거짓으로 읽을 여지도 있다.
   - 안전 경로에서 이미 지령한 항목을 되돌리고 요청 전체를 거부하는 것이 맞는지는 계약이 정하지 않았다.
   - 행 r1은 확인이 필요하다고 보았다. 행 r2는 계약의 글과 맞는 읽기로 보았다.
   - 보고서의 요청 1이다. 주도 세션의 확인이 필요하다.
4. **H46.** 호스트는 파생 사건 읽기(`console.number`)의 구독을 받는다. 쌍둥이는 그 사건을 내지 않으므로(5.5절의 5) 그 구독은 끝까지 항목을 받지 않는다.
   - 결정 34절의 8 뒤 절("a subscription to an event reading follows annex C")과 21.2절의 "`class`가 `Event`"에는 맞는다.
   - 결정 34절의 8 앞 절은 쌍둥이가 내지 않는 스트림을 "it cannot be simulated"라는 까닭으로 `unsupported`라 했다. 이 까닭, 그리고 AGENTS 2절의 6과 7과는 맞지 않는다.
   - 받을지 거부할지는 주도 세션이 정할 일이다.
5. **H36~H41의 확인 상태.** 결정 40절이 H36~H41을 확인했다. 그런데 17절(966행)과 27절의 머리 글(1324행)은 아직 "확인을 기다린다"로 적는다. 이 꾸러미가 정한 읽기가 아니어서 보고서가 요청 2로 넘겼다. 단계 끝 문서 손질의 몫이다.

H44, H45, H47, H48은 계약의 글과 맞는 읽기로 보았다.

## 확인하지 못한 것
- cargo, 핵심 gate, `hbs_cli`의 하류 시험을 돌리지 않았다. 통과는 보고서의 gate 출력에 기댄다. 보고서의 변이 시험(행 r1의 열, 행 r2의 일곱)도 다시 돌리지 않았다.
- 시험 하네스가 기대는 `hbs_rpc`의 "받는 차례" 보장(답의 future가 준비되면 그 앞의 메시지는 이미 사건에 있다)은 문서로만 봤다. 구현은 읽지 않았다.
- 코드로만 확인했고 시험이 없는 길이 있다.
  - 알림 `device.credit`의 `Normal` 분류(받는 큐가 찬 때에만 `Lossy`와 다르다).
  - H32(`data_to_wire`의 실패 → 코드 1).
  - H45(걸린 항목이 남은 오류 답 → 코드 1).
  - `device.safe`와 걸음 가운데의 `EventOverflow`와 그 되돌리기.
  - H33.
- `device.safe`와 걸음으로 가는 `sim.advance`마다 하는 `World::clone()`의 비용(세계의 크기에 비례)은 재지 않았다.
- `SIM_REPLY`(10 s)가 느린 기계에서도 넉넉한지는 보지 않았다(실패를 끊는 상한이고, 시험은 답으로 촉발한다).
- 묶은 이는 두 행의 diff를 처음부터 다시 읽지 않았다. 결함의 자리와 위 "수행한 검증"에 적은 곳만 다시 읽었다.
