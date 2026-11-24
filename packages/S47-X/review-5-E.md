# S47-X 검토 (5단계, 렌즈 E 결함 장치)
- reviewed_commit: 33a9282beae0c903487d70138ee6edab1db4b9d5 | base: 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 | verdict: 수정 필요

렌즈 E다. `crates/hbs_engine/src`와 `crates/hbs_link/src`는 읽지 않았다(ADR 0034 결정 2, ADR 0035 결정 4). 아래 등급은 AGENTS 9절 기준이다. ADR 0035 결정 4에 따라 주도 세션은 이 렌즈의 지적을 차단으로 다룬다.

## 수행한 검증

- 읽은 문서: `AGENTS.md`, `brief.md`, `review-brief-5.md`, `scope.txt`, `plan-5.md`, `report-5.md`, `report.md`의 진행 표, `report-4.md`의 둘째 수정 회차 절, `fix-4b.md`, `verify-4.md`, `review-4-E.md`, 판정 64·68·73~79절, ADR 0034·0035, 설계 12장의 안전 관문(G1~G7)과 5단계 행, 16장 5.4~5.6절, `safety-gate.md` 전체, `hbs_testkit.md`의 9·12·15·16절과 "실시간 stderr 증거", `hbs_sim.md` 28절. 5단계 계약 글: `hbs_engine.md`·`hbs_link.md`·`hbs_cli.md`·`hbs_rpc.md`의 5단계 절, `hbs_record.md`의 "수동 조작 기록", `hbs_station.md` 5단계, `hbs_wire.md`의 "실행 디버그 제어"와 "수동 호출과 모니터".
- 결함 장치: `git diff base...commit -- crates/hbs_testkit crates/hbs_sim crates/hbs_simhost`를 끝까지 읽었다. 읽은 것은 `loopback.rs`의 `hold_reply`·`hold_exchange`·`release_reply`·`wait_received`·`loopback_lines`, `replay_script.rs`와 `main.rs`의 `! fragment`, `started.rs`, `stderr.rs`, `t32_standin.rs`다. `hbs_sim`은 이 범위에서 바뀌지 않았다. `hbs_simhost`는 시험만 바뀌었다.
- 관문 시험: 5단계 위치의 시험을 찾아 모두 읽었다.
  - 엔진: `hbs_engine/tests/debug/mod.rs`, `stage_three/arming.rs`의 디버그·허가 추가분, `arming/manual.rs`, `arming/end_request.rs`, `arming/interactive_faults.rs`, `positions.rs`의 변경분.
  - CLI: `hbs_cli/tests/bench_run/commands.rs`, `interactive/manual.rs`, `protection_faults.rs`, `protection.rs`의 바이트 결함, `opening.rs`의 `assert_first_failure`, `safety.rs`의 N3 시험, `pack_commands/external.rs`.
  - 그 밖: `hbs_rpc/tests/transport/served.rs`와 `support/peer.rs`, `hbs_engine_client/tests/real/mod.rs`의 디버그 둘, `hbs_driver_gdb/tests` 둘과 `src/session.rs`의 단위 시험, `hbs_driver_t32/tests` 둘, `hbs_simhost/tests/twins`의 디버거 벡터, `hbs_station/tests/bench`의 늦은 확인.
  - 손 fixture: `fixtures/s5/control/bench-command.transcript`, `pack-test.transcript`, `fixtures/s5/debugger` 전부, `conformance/debugger@1.vectors`, `fixtures/s4/control/protection.peer`.
- 대조 기준:
  - plan-5 51행: "관문에 콜백의 수명·지연·선언 밖 호출, 수동·디버그 변경과 제어 유실, 장비 RSP·대역 DLL의 오류·기한·EOF, 기록 실패를 추가한다 … 재전송 횟수, 기존 본문 및 채널별 끝 상태를 독립적으로 대조한다".
  - 설계 12장 G1(모든 동작 위치에 무응답·늦은 응답·종료·거부·한계 위반·제어 EOF)과 G4.
  - 판정 68·77.9·78.2의 칸 꼴.
  - 위 계약 글이 정한 결함 동작.
- 이 렌즈가 읽지 않는 소스 안의 시험: `git grep`으로 시험 함수의 선언 줄만 보았고 본문은 읽지 않았다. `crates/hbs_engine/src/fixtures/command_callbacks.rs`의 세 시험과 `crates/hbs_link/src/command.rs`의 `retired_parents_cannot_act_or_consume_a_new_callback_id`다.
- 드라이버 소스는 결함 상대와 대조할 곳만 읽었다. `hbs_driver_t32/src/operations.rs`의 쓰기 검사, `backend.rs`의 DLL 열기, `target.rs`의 다이제스트, `hbs_transport/src/t32.rs`의 내보내기 목록, `hbs_files/src/executable_pack.rs`의 `VendorLibrary`다.
- 범위와 private 값:
  - 이 렌즈의 바뀐 경로는 모두 `scope.txt`의 path·protected 줄 안이다. `hbs_testkit/Cargo.toml`의 `crate-type`도 protected 줄에 있다.
  - private 값은 보지 못했다. fixture에는 EXAMPLE0001, EXAMPLE_REFUSAL, 127.0.0.1 루프백뿐이다.
  - 시험은 실제 GDB·TRACE32·포트를 열지 않는다. RSP는 127.0.0.1의 루프백 상대이고, T32는 hbs_testkit의 cdylib 복사본을 scratch에서 연다. T32 설정의 주소는 대역이 열지 않는다.
- cargo와 gate는 돌리지 않았다. GUI, 장비, 포트, 벤더 DLL, Python은 열지 않았다.

## 수용 기준 대조

### 5단계 동작 위치와 시험이 넣는 결함

| 위치 | 계약 글 | 읽을 수 있는 시험이 넣는 결함 | 넣지 않는 결함 | 판정 |
|---|---|---|---|---|
| 코드 명령 콜백(host.invoke·wait·record, command.run) | `hbs_engine.md`·`hbs_link.md`·`hbs_cli.md` 5단계 | 제품: 정상 경로, 미관찰 값의 승격, 무장 전 워치독 거부. 팩 적합성: 호스트가 팩에 응답 유실을 줌. rpc: 같은 ID의 역방향 요청, 역순 답, EOF | 콜백이 부른 장비 호출의 거부·무응답·기한·어댑터 종료·제어 EOF, 명령 자식의 종료, 늦은 콜백, 기록 실패 | F2 |
| 수동 조작 | `hbs_record.md` 수동 조작 기록, `hbs_station.md` 5단계, `hbs_wire.md` 수동 | 엔진: 가드 거부 넷, 응답 유실, 쓰기 전·후의 연결 닫힘, 제어 EOF. 제품: 가드 거부만 | 장비·어댑터 거부, 기록 실패, 통전 의도 쓰기 실패, 실행 중·안전화 중의 수동 변경, 제품 경로의 교환 결함 | F3 |
| 디버그 제어 | `hbs_wire.md` 실행 디버그 제어 | 낡은 토큰과 교체된 토큰, 실패 정지 중 제어 EOF(시뮬레이션 핵), 중단점 정지 중 EOF(실제 hbs.exe·hbs-sim.exe), 벤치 핵에서 기한 시각에 온 StepIn | 타이머로 오는 정지 만료, 정지 중 연결 상실·심장박동 만료·기록 실패, 재개한 호출의 결함, 결함 시뮬레이터, 제품 벤치 경로 | F4 |
| GDB RSP | 설계 16장 S5-N6 수용, plan-5 계약 40 | EOF 세 위치(유휴, ACK만 받은 wait_halt, 체크섬이 틀린 답 뒤), 체크섬 오류, 부분 응답 뒤 끊김, ACK 구분 | RSP 오류 답, 기한 만료, 취소, 늦은 정지 답, 끊긴 상대에서의 EOF 정지 | F5 |
| TRACE32 대역 DLL | `hbs_testkit.md` 16절 | EOF 세 위치(유휴, wait_halt 중, 거부 뒤), 상태 표 | 고른 호출의 오류 반환, 돌아오지 않는 호출, 적재 오류, 해시 불일치 | F6 |
| 관문 목록 | `safety-gate.md` | 5단계 행이 없다 | 전부 | F1 |

### 4단계 둘째 수정 회차의 이 렌즈 몫(`fix-4b.md`)

| 항목 | 상태 | 근거 |
|---|---|---|
| N1(판정 78.2) | 해결 | verify-4가 짚은 칸들이 이제 그 위치와 대화형 모양에서 돈다. 끝 안전 중 사용자 요청은 `a_request_during_end_readback_rejects_old_confirmation_and_checks_reopen_and_restored_plan`이 본다: 끝 확인 읽기 중 요청, 재열기 거부·계획 거부·교체, 옛 확인 거부, 해제 1·재열기·복원·확인 호출 수, 채널별 끝 상태, 다음 선택 거부. 무장 결정·유지 기한·계획 판 칸의 시험은 `interactive_wait()` 위로 옮겨 선택과 유휴 기한을 단언한다. 남은 점은 F11 |
| N5 | 해결 | 무장 중 안전 요청, 두 창의 키, 같은 채널 번호의 다른 끝점 행이 다시 있다. 이름 댄 시험은 모두 있다 |
| N2(77.10) | 부분 | 잘린 프레임·추가 필드·범위 밖 정상 프레임을 보호·워치독 위치에 루프백으로 넣는다. 재전송은 단언하지 않는다(F10) |
| N3 | 해결 | `heartbeat_loss_after_an_unconfirmed_energized_run_preserves_the_surviving_channel`은 통전 기록이 남은 유휴 벤치에서 `idle_control_loss=heartbeat_expired`, 생존 목록 보존, 잠금 해제, 장비 바이트를 본다 |
| N4 | 해결 | `assert_first_failure`가 rejected·deadline·stdout_closed와 원문을 가른다. 재시작 실패가 원래 원인을 덮지 못한다 |

### ACC 가운데 이 렌즈에 닿는 몫

- **ACC-5.1, 정지 중 제어 상실.** 닫혔다. `real_debug_eof_while_held_records_loss_and_end_state_before_process_exit`는 실제 hbs.exe와 hbs-sim.exe로 중단점 정지 중 제어를 닫는다. 그리고 `until` 없는 Pause, ControlLost(eof, virtual), 채널 둘의 확인된 끝 상태를 단언한다. 벤치 정지의 만료는 F4다.
- **ACC-5.2, EOF 세 위치.** 두 드라이버 모두 세 위치에서 저장한 정지가 한 번임을 단언한다. 오류·기한·취소는 F5·F6이다.
- **ACC-5.3, 응답 유실 후 재전송 0건.** 팩 쪽만 닫혔다(`hbs pack test`의 응답 유실 벡터). 호스트 쪽은 F2다.

## 결함

F1 [주요] `docs/interfaces/safety-gate.md`와 `report-5.md` 43행. 5단계 동작 위치가 관문 목록에 없다.
   - 이 범위의 5단계 커밋은 이 파일을 고치지 않았다. 바뀐 것은 S4-RF와 S4-RF2가 고친 1절 R1 행과 6절뿐이다.
   - 1절 Q3(HB-11: 코드 명령 콜백, 수동 조작, 디버그도 가드를 지난다)의 확인 칸은 3단계 시험 둘 그대로다.
   - 어긴 요구:
     - plan-5 51행.
     - brief의 "결함 장치": "보고서는 관문 목록의 새 행마다 그것을 닫는 시험이 어느 결함을 쓰는지 적는다".
     - 설계 12장 G1: "모든 동작 위치(관문 목록 `safety-gate.md`가 열거한다)".
     - 판정 68·77.9의 칸 꼴.
   - report-5는 결함 종류를 한 문장으로 나열하고 "4단계 보고의 관문표"를 가리킨다. 그 표에는 5단계 위치가 없다.
   실패 방식: 콜백, 수동 조작, 디버그 정지와 재개, 디버거 드라이버 교환의 칸이 표에 없다. 그래서 빈 칸을 셀 수 없고, F2~F6의 빈 칸이 관문 목록에서 보이지 않는다. 지금 목록은 이 위치들을 빼고 "어느 위치의 결함도 깨끗한 통과로 끝나지 않는다"를 말한다. 기대:
   - 5단계 위치마다 결함 열의 칸이 시험 이름이거나 `해당 없음(이유)`다. 결함 열은 거부, 무응답·기한, 늦은 응답, 어댑터·자식 종료, 제어 EOF, 기록 실패, 한계 위반이다.
   - 보고가 행마다 그 시험이 쓰는 결함을 적는다.

F2 [주요] 코드 명령 콜백 위치. 제품 경로의 시험이 콜백 위치에 결함을 넣지 않는다. 계약 글이 정한 거부를 보는 시험은 이 렌즈가 읽지 않는 소스 안에만 있다.
   - 어긴 요구:
     - `hbs_engine.md` 5단계: "host.invoke는 실제 역할의 동사나 읽기에 기존 가드·무장·한계·기록 순서를 적용한다. 부모 명령 밖, 다른 역할, 선언 밖 효과, 지나간 기한의 콜백으로 장비 호출이 생기지 않는다".
     - `hbs_cli.md` 코드 명령: "장비 응답이 유실되면 콜백은 outcome_unknown을 받는다".
     - `hbs_link.md` 5단계: "결과가 오거나 연결이 끝나면 해당 ID의 콜백 수명을 닫는다".
     - plan-5 51행. ADR 0034 결정 2.
   - 읽을 수 있는 시험이 하는 것:
     - `bench_run/commands.rs`의 셋은 `bench-command.transcript`를 쓴다. 이 대본에서는 콜백 셋이 모두 성공하고 루프백 상대가 `SPEED?`에 늘 답한다. 그래서 정상 경로, 미관찰 값, 무장 전 워치독 거부만 본다.
     - `pack_commands/external.rs`는 호스트가 팩에 응답 유실을 주는 팩 적합성이다. 호스트의 관문이 아니다.
     - `served.rs`는 rpc 층의 ID와 EOF다.
   - report-5의 S5-N5 행이 근거로 든 네 시험(역할·효과·기다림·출력·끝난 부모)은 `crates/hbs_engine/src/fixtures/command_callbacks.rs`와 `crates/hbs_link/src/command.rs` 안의 단위 시험이다. 그래서 이 렌즈는 그것을 계약 글과 대조할 수 없다.
   실패 방식:
   - 벤치 실행에서 host.invoke가 부른 `SPEED?`의 답이 기한 안에 오지 않는다. 호스트가 기한 뒤 `SPEED?`를 다시 보내거나 콜백에 done을 지어 보내도 어느 시험도 실패하지 않는다. 기대: 콜백 답은 outcome_unknown이고, 장비 바이트에 `SPEED?`가 한 번이다.
   - host.invoke의 장비 호출 중에 제어 EOF나 어댑터 종료가 온다. 또는 명령 자식이 command.run 결과 전에 끝난다. 이때 호스트가 그 테스트를 통과로 접어도 실패하는 시험이 없다. 그 ID의 콜백 수명을 열어 둔 채 다음 콜백을 장비로 보내도 마찬가지다. 기대: 호출 취소, 저장한 안전 계획, 원인이 남은 기록, 그 ID의 콜백 수명 끝.
   - host.record나 command_value 줄을 쓸 수 없다. HB-24의 정지와 안전 순서를 보는 시험이 없다.
   - command.run 결과 뒤에 같은 부모로 host.invoke가 온다. 그것이 장비 호출을 만들어도 제품 경로에서 실패하는 시험이 없다.

F3 [주요] 수동 조작 위치. 대상 파일은 `crates/hbs_engine/tests/stage_three/arming/manual.rs`와 `crates/hbs_cli/tests/bench_run/interactive/manual.rs`다. 계약 글이 정한 수동 결함 동작 가운데 넣지 않은 것이 있다.
   - 어긴 요구:
     - `hbs_record.md` 수동 조작 기록: "수동 동사의 지령 이전에 기록을 받아야 한다 … 쓰기 실패는 장비 호출을 막고 안전 순서를 거친다".
     - `hbs_station.md` 5단계: "실행 중인 본문과 안전화 중에는 수동 변경을 보낼 수 없다".
     - `hbs_wire.md`의 수동 결과 device_rejected, adapter_rejected, failed.
     - plan-5 51행의 "쓰기 이전 통전 의도".
   - 넣은 결함:
     - 엔진: 가드 거부(낡은 토큰, 무장 전, 한계 초과, 유휴 만료), `on`의 응답 유실, 쓰기 전·후의 연결 닫힘, 호출 중 제어 EOF.
     - 제품: 가드 거부(낡은 판, 무장 전 `start`, 901, 역할·끝점 불일치)뿐이고 장비 상대는 늘 답한다.
   실패 방식:
   - 수동 `set`의 `requested` 기록을 쓸 수 없다(`SafetyInput::RecordFailed`). 엔진이 그래도 `set`을 보내도 어느 시험도 실패하지 않는다. 기대: 장비 호출이 없고 안전 순서로 간다.
   - 수동 `on`의 통전 의도 기록 쓰기가 실패한다. `manual_power_waits_for_live_readback_and_journal_and_never_replays_a_lost_write`는 `JournalResult`를 늘 `Ok(())`로 답한다. 그래서 실패한 의도 뒤에 `on`을 보내는 엔진도 통과한다.
   - 장비나 어댑터가 수동 `set`을 거부한다. 결과를 done으로 적거나 수동 대기를 풀지 않아도 실패하는 시험이 없다.
   - 선택한 실행의 본문이나 안전화 중에 수동 변경 요청이 온다. 엔진이 그것을 장비로 보내도 실패하는 시험이 없다.
   - 제품 경로에서 수동 호출의 교환 결함(무응답, 어댑터 종료, 제어 EOF)을 넣는 시험이 없다. 엔진 핵에서 본 결말이 실제 호스트의 답, 기록 폴더, 잠금에 그대로 이르는지 보지 않는다.

F4 [주요] 디버그 제어 위치. 대상 시험은 `crates/hbs_engine/tests/debug/mod.rs`, `stage_three/arming.rs`의 `interactive_debug_keep_replaces_the_deadline_and_a_step_at_expiry_only_starts_safety`, `hbs_engine_client/tests/real/mod.rs`다. 디버그 정지 위치에 넣는 결함이 제어 EOF와 낡은 토큰뿐이다.
   - 어긴 요구: `hbs_wire.md` 실행 디버그 제어의 "일반 정지와 연결 상실의 안전 경로는 디버그 세션에서도 열려 있다"와 "정리·안전화는 디버그 조작을 기다리지 않는다". plan-5 51행. 설계 12장 G1.
   - 시뮬레이션 핵 시험의 쌍둥이는 모든 호출에 답한다.
   - 결함 시뮬레이터(`hbs-sim-faults.exe`)를 쓰는 디버그 시험이 없다.
   - `hbs_cli`에는 벤치 디버그 시험이 하나도 없다.
   실패 방식:
   - 벤치 중단점 정지의 `until`이 지나는데 사람이 아무것도 누르지 않는다. 엔진이 디버그 명령이 올 때만 기한을 본다면 무장과 통전이 정지 기한 뒤에도 남는다. 그래도 유일한 벤치 시험은 통과한다. 그 시험은 기한 시각에 StepIn을 보내 만료를 일으키고, 정지 때의 깨우기 요청도 단언하지 않는다. 기대: `Wake`만으로 pause_expired 해제가 한 번 일어나고 안전 요청이 나간다.
   - 벤치 정지 중에 어댑터가 끝나거나(`ConnectionFailed`), 심장박동이 만료되거나, 기록을 쓸 수 없게 된다. 엔진이 정지와 무장을 그대로 두어도 실패하는 시험이 없다.
   - 정지에서 StepIn, StepOver, Continue로 보낸 다음 장비 호출이 거부, 무응답, 늦은 답, 종료를 만난다. 이것을 넣는 시험이 없다. positions.rs의 위치 교차는 디버그를 켜지 않는다.
   - 장비 호출이 나가 있는 동안 디버그 `pause`를 보내는 시험이 엔진에 없다.

F5 [주요] GDB RSP 상대의 결함. 대상 시험은 `crates/hbs_driver_gdb/tests/native/mod.rs`와 `src/session.rs`의 단위 시험이다. 오류, 기한, 취소를 넣지 않는다.
   - 어긴 요구: 설계 16장 5.4의 S5-N6 수용("오류, 기한, 취소, 안전 계획, EOF 세 경우"). plan-5 51행("장비 RSP·대역 DLL의 오류·기한·EOF … 재전송 횟수").
   - 넣은 결함: EOF 세 위치, 체크섬 오류, 부분 정지 답 뒤의 끊김.
   실패 방식:
   - 질의(`$m1000,1#8b`나 `$?#3f`)에 답이 오지 않고 기한이 지난다. 드라이버가 같은 패킷을 다시 쓰거나 `-`를 보내고 둘째 답을 측정으로 내도 실패하는 시험이 없다. 모든 시험에서 기한 전에 답이나 EOF가 온다.
   - 상대가 `$E01#a6`(RSP 오류 답)을 보낸다. 드라이버가 이것을 done이나 읽은 값으로 바꿔도 실패하는 시험이 없다.
   - 대기 중인 wait_halt에 `device.cancel`이 오고, 그 뒤에 늦은 정지 답이 온다. 이 둘을 넣는 시험이 없다.
   - 상대가 연결을 닫은 뒤에 제어 EOF가 온다. 이때는 정지 바이트를 쓸 수 없다. 어댑터가 "halt commanded"를 적어도 실패하는 시험이 없다.
   - `hand_packets_distinguish_acknowledgment_from_a_stop_and_never_replay_a_lost_exchange`의 대본은 모든 답을 미리 써 둔다. 그래서 잃은 교환이 없다. report-5가 이 시험에 단 변이 "응답 유실 뒤 재전송"을 이 시험은 잡지 못한다.

F6 [주요] TRACE32 대역 DLL. 대상은 `crates/hbs_testkit/src/t32_standin.rs`와 `crates/hbs_driver_t32/tests/native/mod.rs`다. 대역의 일지와 반환으로는 시험이 단언하려는 것을 가를 수 없다.
   - 어긴 요구: `hbs_testkit.md` 16절("ABI의 반환과 타깃 상태를 독립적으로 바꾼다"). plan-5 51행("대역 DLL의 오류·기한·EOF").
   실패 방식:
   - `T32_ResetCPU`는 `halt()`를 불러 일지에 `halt`를 적는다. EOF 시험은 `halt` 줄 수와 일지의 `halt\nexit\n` 끝만 본다. 그래서 저장한 EOF 안전 동작이나 `halt` 동사가 `T32_Break` 대신 `T32_ResetCPU`를 불러도 두 DLL 시험이 모두 지난다. 기대: 일지가 두 내보내기를 가른다.
   - 대역에는 시험이 고를 결함이 없다. 각 내보내기의 반환은 내부 상태의 고정 함수다. 그래서 `T32_Break`, `T32_GetState`, `T32_Attach`, `T32_ReadMemory`가 정한 호출에서 오류를 돌려주거나 돌아오지 않는 경우를 만들 수 없다. EOF의 정지가 실패해도 "halt commanded"를 적는 드라이버가 통과한다.
   - `T32_ReadMemory`, `T32_WriteMemory`, `T32_ReadRegisterByName`, `T32_WriteRegisterByName`, `T32_Step`, `T32_Attach`는 일지를 쓰지 않는다.
     - "refused" 사례는 0x1003의 write16, 쓰기 불가 레지스터 `position`, 2^32 주소다. 시험은 `has_error`만 본다.
     - 대역은 같은 입력에 스스로 오류를 돌려준다.
     - 그래서 드라이버가 영역 밖 쓰기나 쓰기 불가 레지스터 쓰기를 DLL에 보내고 그 오류를 넘겨도 통과한다. 기대: 그 사례에서 DLL 호출이 0임을 단언한다.
   - DLL 적재의 결함을 넣는 시험이 없다. 매니페스트의 `api_sha256`과 다른 바이트, 내보내기가 빠진 파일, 적재할 수 없는 파일이 그것이다. `VendorLibrary::pin`의 해시 비교를 지워도 모든 시험이 지난다.

F7 [경미] `docs/interfaces/hbs_testkit.md`. 현재 시제로 거짓인 문장이 있다(판정 64 K36).
   - 9절 표는 "가짜 GDB 상대, 대역 디버거 DLL"을 없는 것으로 적는다. "루프백 상대의 결함(무응답, 늦은 응답, 끊음) … 없다"고도 적는다. 그런데 16절과, 12.4절 끝 문단의 `hold_reply`·`hold_exchange`가 이미 있다.
   - 12.4절 4번과 12.7절은 루프백 상대가 받은 바이트를 견주지 않는다고 적는다. 15.1절의 `loopback_lines`는 완전한 줄마다 대본과 견주고, 다르면 오류로 끝내며, aside 줄은 내용으로 가린다.
   - 12.4절 6번의 "이 상대가 먼저 닫는 일은 없다"도 거짓이다. 보류한 답이 기한을 넘기거나 줄이 맞지 않으면 상대가 먼저 연결을 닫는다.
   - 12.2절의 문법과 대본 오류 목록에 `! fragment`가 없다. 한 요청에 `! late`와 `! fragment`가 함께 와도 파서는 받는다. 그때의 동작은 계약에 없다.
   실패 방식: 계약 글만으로 결함 장치를 대조하는 쪽은 9절과 12.7절대로 루프백 상대에 결함도 비교도 없다고 읽는다. 그래서 실제 상대의 보류, 비교, 먼저 닫음을 놓친다. 기대: 계약이 지금의 결함 장치를 적는다.

F8 [경미] 새 결함 표면에 자기 시험이 없다.
   - 이 범위에서 `crates/hbs_testkit/tests`는 `cases/started.rs`의 한 사례만 바뀌었다.
   - 다음에는 12.9절 꼴의 시험이 없다: `hold_reply`, `hold_exchange`, `release_reply`, `wait_received`, `loopback_lines`(aside, 불일치, 64 KiB), `! fragment`의 문법 오류, `finish_with_input_open`.
   실패 방식: `Barrier::Received(at)`는 `at`이 교환 경계의 누적 합과 같을 때만 답을 보류한다. 경계가 아닌 값을 주면(예: 경계 16에 `hold_reply(15)`) 답은 보류되지 않는다. 보류가 한 번도 걸리지 않았어도 `release_reply()`는 성공한다. 그러면 그 관문 시험의 "보류 중" 단계가 소리 없이 사라진다. 이 의미를 바꾸는 testkit 변경을 잡는 시험도 없다.

F9 [경미] `crates/hbs_simhost/tests/twins/mod.rs`의 `debugger_state_vector_checks_both_readings_and_closes_the_twin`.
   - report-5는 세 벡터 시험이 모두 "정상 닫기 뒤 EOF에서 정지를 다시 실행"하는 변이를 잡는다고 적는다.
   - RSP와 DLL 쪽은 일지로 그것을 본다. 쌍둥이 쪽은 종료 코드와 `unexpected()`만 보는데, `unexpected()`는 stderr를 뺀다.
   실패 방식: hbs-sim.exe가 device.close 뒤 stdin EOF에서 디버거 정지를 실행하고 stderr에 eof-safe 줄을 써도 이 시험은 지난다.

F10 [주요] 4단계 무장 열 위치의 칸이 재전송을 단언하지 않는다(판정 78.2, 77.10). 대상은 `crates/hbs_cli/tests/bench_run/interactive/protection_faults.rs`의 `exercise`, `crates/hbs_engine/tests/stage_three/arming/interactive_faults.rs`의 `every_arming_health_protection_and_watchdog_position_refuses_authority_after_faults`, `crates/hbs_cli/tests/bench_run/interactive/protection.rs`의 `device_read_fault`다.
   - 제품 시험:
     - "재전송 0"은 `(rpc id, member)` 쌍이 일지에 한 번뿐이라는 단언이다. 호스트가 다시 내는 요청은 새 id를 가지므로 이 단언에 걸리지 않는다.
     - Silent(`! hold`)에서는 결함 위치 뒤의 요청을 전혀 보지 않는다.
     - Refused의 쓰기 위치(2, 5, 8)에서는 결함 뒤 첫 요청의 멤버(`set_ovp`·`set_ocp`·`arm`)만 보고 인자는 보지 않는다. 그래서 같은 값의 재전송과 이전 값으로의 복원을 가르지 못한다.
   - 엔진 시험: 위치 1~9의 거부·기한 칸은 "무장 호출이 하나라도 있다, 또는 거부 줄이 있다"로 단언한다. 결함 호출을 다시 보내도 앞 조건이 채워진다.
   - 바이트 결함: `restoration=false`인 잘린 프레임과 추가 필드 사례는 `data.starts_with(expected)`로 본다. 결함 프레임 뒤에 같은 질의를 다시 보내도 지난다.
   실패 방식: 무장 중 `set_ovp`가 기한을 넘기자 호스트가 같은 값의 `set_ovp`를 새 id로 다시 보낸다. 또는 잘린 `PROT?` 답 뒤에 `PROT?`를 다시 보낸다. 두 경우 모두 위 칸의 시험이 지난다. verify-4의 "결함 호출의 재전송 0"은 이 단언에 기댔다. 기대: 칸마다 결함 뒤 장비에 간 요청과 그 인자를 손으로 쓴 기대와 견준다.

F11 [경미] `docs/interfaces/safety-gate.md` 6절.
   - 머리 문단은 순수 엔진 시험이 대화형 벤치를 열고, 무장하고, 실행을 고르고, 같은 벤치로 돌아가 다음 실행 권한을 검사한다고 적는다. `two_endpoints_may_reuse_a_channel_but_never_a_physical_address_or_another_roles_evidence`(`arming.rs`)에는 이 문장이 거짓이다. 그 시험은 `Engine::new`의 1회용 세션이고 같은 벤치로 돌아가지 않는다.
   - "닫기·배선 변경 × 기한이나 늦은 관찰" 칸의 `a_late_safe_confirmation_after_host_replacement_cannot_close_the_new_connection`(station 가짜)에는 닫기도 배선 변경도 없다. 유휴 MakeSafe 뒤의 재연결을 다룬다.
   실패 방식:
   - 대화형 세션에서 같은 채널 번호를 쓰는 다른 끝점의 근거로 같은 벤치의 다음 실행을 허용해도, 그 칸의 시험은 그 상황을 만들지 않는다.
   - 배선을 바꾼 뒤 이전 배선의 늦은 확인이 새 배선의 채널을 확인으로 만들어도 그 칸의 시험은 지난다.

## 계약의 문제

1. `hbs_testkit.md` 16절은 디버거 상대에 시험이 넣을 결함을 정하지 않는다.
   - RSP: 무응답, 늦은 답, 잘림, 오류 답, 먼저 끊음.
   - DLL: 내보내기별 오류 반환, 돌아오지 않는 호출, 적재 실패, 호출별 일지.
   - 그래서 brief와 ADR 0035 결정 4의 "계약 글대로만 짓는다"에 기준이 없다. F5·F6은 이 틈에서 나온다.
2. `safety-gate.md`의 제목과 머리는 "3단계 계약 목록"이고 6절은 4단계다. 5단계 위치를 어느 절에, 어떤 결함 열로 둘지 정해진 것이 없다. 늦은 응답과 기록 실패를 열로 둘지도 정해지지 않았다. 판정 68은 G1에, 77.9는 6절에만 꼴을 정했다.
3. 돌아오지 않는 DLL 호출은 동기 C 호출이라 드라이버가 끊을 수 없다. 이 호출 중의 EOF 기한과 저장한 정지를 `hbs_adapter`의 SafeOnEof와 `hbs_driver_t32` 계약이 적지 않는다. 그래서 이 칸이 시험인지 `해당 없음(이유)`인지 정할 수 없다. T32 드라이버는 initialize 답에 `eof_deadline_ms`를 싣지 않고, 시험은 그 부재를 단언한다.
4. `hbs_record.md`는 "쓰기 실패는 장비 호출을 막고 안전 순서를 거친다"고 적는다. 실행이 없는 유휴 벤치의 수동 조작에서는 두 가지가 정해지지 않았다. 그 안전 순서가 무장 해제와 벤치 안전화인지, 그 결과가 어디에 남는지다(판정 77.3의 유휴 기록 한계와의 관계). F3의 기록 실패 칸이 기댈 자리가 필요하다.
5. 시뮬레이션 디버그 위치에 결함을 교차하려면 결함 시뮬레이터의 `occurrence`(`hbs_sim.md` 28.7)가 정지 전후의 호출을 어떻게 세는지 알아야 한다. 계약이 디버그 재개와의 관계를 적지 않는다.

## 확인하지 못한 것

- 엔진과 링크 소스 안에 있는 콜백 시험 네 개의 본문(이 렌즈의 규칙). 그 시험들이 F2의 일부 칸(부모 밖, 다른 역할, 선언 밖 효과, 기한)을 실제로 단언하는지 모른다.
- 엔진이 디버그 정지 때 정지 기한의 깨우기를 요청하는지(F4). 단언하는 시험이 없고 소스는 읽지 않았다.
- 시험이 실제로 통과하는지. cargo와 gate를 돌리지 않았고 report-5의 gate 줄에 기댄다.
- 다른 렌즈의 영역: 디버거 바이트의 공개 근거(B), 묶음 D 바이트(C), 화면(D), 팩·기록 파일(F).
- Windows에서 다른 아키텍처의 DLL을 적재할 때의 오류. 실제 GDB 서버, TRACE32, 실장비의 동작(실장비 미검증, 소유자 확인 필요).

REVIEW S47-X 33a9282beae0c903487d70138ee6edab1db4b9d5 verdict=수정 필요
