# S47-X 4단계 수정 회차 확인 (68246e70..f0f2c3d7, 읽기만)

요약: 차단 넷의 실패 방식은 모두 코드에서 닫혔고, 원래 결함을 다시 넣으면 실패하는 시험이 있다. 다만 판정 77.9의 칸 표는 일부 칸이 그 칸을 단언하지 않거나 1회용 엔진 모양이라 부분이다. 나머지 항목에는 부분과 미해결이 있고(77.1·77.5·77.7·77.11과 C-F3, D-F1·F2·F6·F14·F16), 새로 생긴 주요 문제가 여덟이다.

- 범위: `S47-X: S4-RF ...` 커밋 18개를 읽었다(4bf4d892 ~ f0f2c3d7). 5단계 커밋은 수정 커밋보다 앞에 있어서 수정을 되돌리지 않았다. 판단은 모두 `git show f0f2c3d7:<경로>`로 했다. 줄 번호는 f0f2c3d7 기준이다.
- 읽기만 했다. cargo, gate, 시험은 돌리지 않았다. "시험이 잡는다"는 시험 본문의 단언을 읽고 내린 판단이다. 장비, 포트, GUI는 열지 않았다.
- 렌즈 A·E와 차단 넷, 판정 77.2·77.3·77.4·77.9·77.10·77.14는 직접 읽었다. B·C·D 항목은 읽기 전용 에이전트 셋에 나눠 맡겼다. 그 보고 가운데 다음을 다시 대조했다: C 새 문제 2·3, D 새 문제 1, B 새 문제 1.

## 차단 넷

### A-F1: 해결
- **코드.** 4bf4d892. `crates/hbs_cli/src/bench/drive/live.rs:84-104`의 `Command::Safe | Command::Close` 갈래에서 `if !already` 가드가 없어졌다. 이제 끝 안전 중에도 `SessionControl::Safety`가 엔진에 간다.
  - 엔진 쪽 동작. `control.rs:46-48`이 `emergency`를 세우고, `ladder.rs:158-171`의 `begin_scoped_safety`가 이미 돌고 있는 사다리에 `abnormal`을 세운 뒤 `revoke(SafetyRequested)`를 부른다. 추가 `device.safe`는 없다.
  - 같은 요청의 반복은 `live.urgent`가 막는다. 두 번째 요청은 `Busy`로 답한다.
- **시험.** `crates/hbs_cli/tests/bench_run/interactive/safety.rs:31-183`. 위치 셋은 `explicit_safety_during_end_readback_revokes_once`, `..._during_run_...`, `..._while_idle_...`다.
  - 끝 안전 위치는 루프백 상대가 `hold_reply(27)`로 끝 안전 확인 읽기 `STATE?`의 답을 보류한다. 그 사이에 `bench.safe`를 넣는다.
  - 단언하는 것: 답의 `detail == "safety_requested"`, 채널 Confirmed, `idle_time` 없음, 기록의 `Disarmed(safety_requested)` 정확히 1건. 그 뒤 유지·허가는 거부되고 실행은 `NotStarted`이며, 새 무장은 성공한다. 바이트 일지에는 추가 지령이 없다.
- **변이.** `if !already`를 되살리면 끝 안전 위치에서 detail이 없고, 유지가 받아들여지고(`refused` panic), Disarmed가 0건이 되어 실패한다.
  - 실행 중·유휴 위치는 옛 코드에서도 지나간다(그때는 `emergency`가 거짓이다). 이 둘은 위치를 덮는 시험이지 F1을 잡는 시험은 아니다.

### E-F1: 실패 방식은 해결, 판정 77.9는 부분(새 문제 N1), 77.10은 부분(N2)
- **코드와 시험.** 25b6f6b7. `safety-gate.md` 6절이 표 둘로 바뀌었다. 이름 댄 49개는 모두 있다. 그중 10개는 `arming_case!` 매크로로 만든다.
- **검토가 적은 실패 방식 넷이 닫혔다.**
  1. 무장 중 `set_ovp` 거부. `protection_faults.rs`의 `ovp_write_faults_never_arm`이 잡는다.
     - 보호 그룹이 있는 `fixtures/s4/protected_supply`에서 무장 호출이 실제로 나간다.
     - 드라이버 자리의 `hbs-peer.exe`가 열 위치마다 거부·보류·`exit 19`·제어 EOF를 낸다.
     - 단언하는 것: 무장되지 않음, 같은 세대, 결함 호출의 재전송 0, `on` 0, kick 0, 첫 복원 호출이 마지막으로 건드린 설정(`set_ovp`·`set_ocp`·`arm`), 잠금과 기록부 비움.
  2. 연결 중 `device.open` 무응답·종료. `opening.rs`의 `connect_refusal_silence_exit_and_control_eof_never_install_a_plan_or_arm`가 잡는다. 오류 답, 잠금 비움, 일지에 initialize와 device.open만 있음을 단언한다.
  3. 유휴 `device.safe` 거부. `exchange_faults.rs`의 `idle_safe_refused_...`가 잡는다. 채널 Unknown, 잠금 유지, 유지와 실행 거부, `device.close` 0을 단언한다.
  4. 본문 중 연결 끊김 뒤 다음 실행. 둘이 잡는다.
     - 제품: `running_read_..._disarms`. 시작이 `NotStarted`다.
     - 엔진: `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming`. `Engine::bench_session` → `select_verified_bench_run` → `return_to_bench` 모양이고, Exit·ControlEof면 `!retained`다(`positions.rs` `exercise_session`).
- **엔진의 무장 기록 실패 칸.** `arming/interactive_faults.rs:106`이 `interactive_wait()`(bench_session) 위에서 열 위치 × 다섯 결함을 넣는다. 결함 뒤에는 `select_bench_run`과 Started가 거부된다.
- **A-F3의 코드 고침.** `session_run.rs:216-221`이 정리 중 제어 상실에서도 무장을 푼다. 이것은 엔진 하니스의 `!retained` 단언이 잡는다.
- **77.9 대조.** 모든 칸이 시험 이름이거나 `해당 없음(이유)`다. R1 행에 ADR 0035 결정 4가 있다. 그러나 일부 칸은 그 칸을 단언하지 않는다(새 문제 N1).
- **77.10 대조.**
  - 프로세스 결함은 드라이버 자리에서 넣는다. `hbs-peer.exe`의 `! hold`, `! exit 19`, `! late`를 쓴다.
  - 바이트 결함은 신원 무응답·틀린 프레임(`a_silent_or_malformed_identity_reply_...`, 루프백)과 되읽기 값(RUNNING)에만 있다. 보호·워치독 위치의 잘린 프레임·틀린 길이는 루프백으로 넣지 않는다(N2).

### E-F2: 해결
| 결함 | 시험 | 원래 실패를 넣으면 |
|---|---|---|
| 늦은 응답 | `a_body_reply_delivered_after_cancel_cannot_confirm_safety_or_rearm_the_session`(`fixtures/s4/control/late-body.peer`의 `! late`) | 취소 뒤 온 speed=10 답을 쓰면 판정 Pass가 되어 `assert_ne!(verdict, Pass)`가 실패한다. 끝 상태는 별도 되읽기(rpc:6)로 Confirmed다. |
| 안전 읽기 거절·기한 | `idle_confirmation_refused_silent_exited_or_interrupted_preserves_the_open_owner` | 채널이 Unknown이 아니면 실패한다. |
| 재열기 실패 | 위 둘과 `idle_safe_...`의 `restart_failed` 단언 | 채널 detail에 restart_failed가 없으면 실패한다. |
| 다른 세대의 `run.start` | `only_human_approval_...`(`interactive.rs:391-399`, `bench_session = id.session + 1`) | 시작되면 `NotStarted` 패턴이 panic이고, 출력 폴더가 비어 있음도 단언한다. |
| 후보 신원 | `inventory_returns_only_...`(`interactive.rs:684-697`) | 후보 단서가 Matched가 되면 실패한다. Unverifiable·Disconnected·지문 없음을 단언한다. |
| 허가의 잘못된 신원 | `an_unreadable_pin_and_a_wrong_identity_...`(`interactive.rs:800-807`) | 거부가 무장 전에 오고 `identity_mismatch`와 장비 이름을 단언한다. `engine.rs` `permit_binding`의 `check_identities()`를 무장 검사 앞에 둔 결과다. |

- 보고서에는 행마다 시험이 있다(report-4.md 61-72행, 첫 표는 6절에 있다고 적음).
- 약점(N4): 유휴 안전·닫기 결함은 거부·무응답·종료를 모두 `restart_failed` 하나로만 단언한다. 원래 원인을 가리지 못한다.

### E-F3: 해결(판정 77.2와 맞음)
- **코드.** 744e32be. `crates/hbs_cli/src/bench/drive.rs:280-288`은 유휴이고 무장이 없고 마지막 상태가 `SafeCommanded`·`SafeUnconfirmed`이면 `Mail::Lost`에서 사다리를 다시 돌리지 않고 끝낸다.
  - 그 뒤 `interactive.rs:200-210`의 `close_bound`는 역할 채널이 모두 Confirmed인 장비만 닫는다. `execute.rs:432-465`는 `possibly_live` 장비를 건너뛴다.
  - 그래서 미확인 장비에는 `device.close`가 가지 않는다. `equipment.finish`가 어댑터 표준입력을 닫고, 저장 계획이 한 번 돈다.
  - 계약 글: `hbs_cli.md`의 "유휴 벤치의 미확인 닫기와 제어 통로 종료"와 safety-gate 6절 끝 문단.
- **시험.** `safety.rs:186-288`의 `unconfirmed_close_keeps_the_adapter_plan_and_lock_until_its_eof_stop_finishes`.
  - 되읽기 그룹을 빼서 닫기가 `SafeCommanded`로 거부되게 한다. EOF 계획의 STOP 답을 `hold_reply(14)`로 보류한다.
  - 보류 중에 단언하는 것: 어댑터 Alive, 잠금이 같음.
  - 답 뒤에 단언하는 것: 일지에 더해진 것이 정확히 `STOP\n`, 어댑터 Gone, 잠금과 기록부 비움.
- **변이.** 셋 모두 실패한다.
  - 살아 있는 어댑터에 `device.close`를 보내면 EOF STOP이 없어 `wait_received(14)`나 일지 대조가 실패한다.
  - 옛 코드처럼 사다리가 한 번 더 돌면 일지가 `STOP\nSTOP\n`이 된다.
  - 잠금을 먼저 놓으면 잠금 단언이 실패한다.
- **`a_wrong_safety_readback_...`의 재정의.** 이 시험은 이제 "재열기 실패로 원래 어댑터가 이미 Gone"인 경우로 다시 정의되었다. EndAdapter는 `worker.end()`라서 종료이고, 그래서 EOF STOP이 없는 일지가 맞다.
- **약점(N3).** 장비가 통전하지 않아 기록부 단언은 비어 있는 경우만 본다. 이 길에서는 `Lost`의 원인(EOF·심장박동)이 버려진다.

## 나머지 항목

| 항목 | 상태 | 근거 | 시험이 잡는 변이와 남은 것 |
|---|---|---|---|
| A-F2 | 해결 | 7218e6e2. `drive.rs`의 retired 갈래(구독 사건은 credit과 계수만, 엔진에 안 감), `interactive.rs`의 `stream_reconnect_required` 거부, `hbs_cli.md` "이전 실행의 장비 구독" | `streams.rs`의 `retired_alarm_messages_...`. 유휴 ALARM을 엔진에 넣으면 세션이 내려가 유지가 실패한다. 다음 스트림 선택의 거부 철자, 수준 실행 기록에 Stream 없음, 계수 2를 단언한다 |
| A-F3 | 해결 | 25b6f6b7. `session_run.rs:216-221` | E-F1 절 참조 |
| A-F4 / 77.4 | 해결 | ba03b386. `arming.rs:349-410`의 `check_issuance`·`check_unattended`를 발급과 사용에 같이 쓴다. 장비별 예외가 있으면 `device_approval_missing`, 같은 장비에 확인된 워치독이 없으면 `permit_watchdog_missing` | `an_interactively_accepted_device_exception_cannot_be_stored_...`, `a_confirmed_watchdog_only_covers_the_supply_on_its_own_device`(다른 장비의 워치독을 빌리는 변이), `a_supply_role_requires_its_device_watchdog_...` |
| A-F5 | 해결 | ba03b386. `interactive.rs:693` `closed = true`, 오류면 SafeUnconfirmed와 detail | `an_unwritable_live_record_...`가 closed·상태·detail·알림을 단언한다 |
| A-F6 | 해결 | `incomplete_or_unresolvable_wiring_refuses_connect_before_launch_or_lock`(`interactive.rs:1027`) | 배선 없음·없는 장비·중복마다 이유를 단언한다. 감시용 `hbs-peer` 일지가 없고 잠금이 없음도 본다 |
| B-F1 | 해결(Win32 미검증) | 701d0e5f. `windows_hid.rs:162, 198-211` | `a_pending_zero_length_wait_is_not_a_hid_io_fault`는 도우미만 잡는다. 호출 자리와 Win32 경로는 시험 밖이다 |
| B-F2 | 코드 해결, 시험 일부 | 701d0e5f. `inventory/windows.rs:229-345`, `inventory.rs:33-46, 131-145` | collect·select 변이는 잡는다. Windows 열거 안의 `?` 되돌림은 시험 밖이다. 모호성 셈 문제는 새 문제 B-N6 |
| B-F3 | 해결 | 3d7bf5f6. `worker.rs:460-471, 614-624, 746-754` | `bel_is_a_framed_rejection_...`. 미완성 BEL 갈래만 지우면 기한 만료가 같은 결과를 내서 지나간다 |
| B-F4 | 해결 | 74e1b767. `asymmetric_hid/relay.driver.toml`(입력 4·3, 출력 1·8) | 방향을 맞바꾸면 실패한다 |
| B-F5 | 해결 | `slcan_and_transport_constraints_refuse_each_independently_invalid_declaration` | 선언 규칙을 하나씩 어겨 거부와 종류를 단언한다 |
| B-F6 | 해결 | 수동 출력선 표면 삭제 | 남은 쓰임 없음 |
| B-F7 | 해결 | `windows_hid.rs:178-207` | 도우미 수준에서 잡는다. 호출 자리는 시험 밖 |
| B-F8 | 해결(이름 붙은 한계) | `hbs_transport.md:138` "실장비 미검증", `setup.rs:306-311`. 공개 근거는 없음 | 문구 낱말은 B-N5 |
| B-F9 | SLCAN 해결 | 3d7bf5f6. `worker.rs:658-708` | `interleaved_can_frames_...`. 줄 프레이밍의 유휴 다중 일치에는 아직 원문이 없다 |
| B-F10, F12 | 해결 | 문서 | - |
| B-F11 / 77.13 | 해결 | report-4.md 249-259의 기능 일곱이 코드와 맞는다 | 참고: `Win32_System_LibraryLoader`는 S5-C2가 더했고 이 표에 없다 |
| B-F13 | 해결 | `hid.rs:101-107` | `an_id_only_report_stays_available_...` |
| 77.11 명령 답과 버스 프레임 | 해결 | 3d7bf5f6. `worker.rs:485-487, 658-681, 790-806` | 안전 답이나 되읽기로 버스 프레임을 읽는 변이를 잡는다 |
| 77.11 열기 차례·open_effects·쌍둥이 처음 상태 | 부분 | bb42a0c6. `can.driver.toml`, `driver.rs:290-307, 368-390`, `decode.rs:123-151` | 정상 열기 누락과 safe_only의 O 송신은 잡는다. 새 거부 규칙 둘(B-N2), 탐침의 SafeOnly 전환(B-N3), 쌍둥이 처음 상태는 시험이 없다 |
| 77.11 표준·확장 | 해결(판 규칙은 B-N1) | `can.type.toml` `extended` 그룹 | 형식 접두 검사와 작은 확장 ID 축약 변이를 잡는다 |
| 77.11 HID 스트림 한계, 후보 주소 검사 | 해결 | `hbs_driver_std.md:110`, `discovery.rs:82-95, 112-126` | 주소 검사를 빼면 `inventory_returns_only_...`가 실패한다. 진단의 글은 C-N3 |
| C-F1 | 해결 | 4e5477fe. `hbs_wire.md:1141-1181` | 문서 |
| C-F2 / 77.6 | 해결 | 128eebee. `engine_control.rs:499-527`은 `bench_control == Some(true)`일 때만 bench 대상을 낸다. `control_lines` 삭제. `fixtures/s1~s3`는 base와 바이트가 같다(`git diff 29eac2d3 f0f2c3d7 -- fixtures/s1 fixtures/s2 fixtures/s3` 비어 있음) | `handshake_alone_matches_the_hand_transcript`가 c_handshake 답을 실제 엔진으로 견준다. 거꾸로 가는 갈래(bench를 안 물었는데 bench가 옴, `false`)는 시험이 없다(C-N4) |
| C-F3 | 부분 | 4e5477fe. 요청 쪽은 실제 클라이언트·상주 앱과 대조한다 | bench.transcript의 답 바이트는 어느 실제 엔진에도 대어 있지 않다. 그 안의 `"보호 확인 없음"`, `"응답 없음"`은 제품이 만들 수 없는 글이다 |
| C-F4 | 해결 | `hbs_wire/tests/control/bench.rs:197, 220, 245`, `control/mod.rs:73` | 키 맞바꿈, 철자, 4096·4097 경계, 세대 누락을 잡는다 |
| C-F5 | 해결 | engine_client `tests/bench/mod.rs:117, 56, 19` | 일반 레인으로 보내는 변이를 잡는다 |
| C-F6 | 해결 | 31.1절의 여섯 이유, `record_answers/mod.rs:696` | 제품 경로에서는 `stream_reconnect_required` 하나만 단언된다 |
| C-F7 | 해결 | 메서드 리터럴이 wire 밖에 없음(grep) | - |
| C-F8~F11 | 해결 | 4e5477fe | 각 시험이 표·머리·가림 변이를 잡는다 |
| C-F12 | 해결 | c7e88c50. `hbs_rpc/src/process.rs:445` | 8 MiB 경계와 부분 읽기 오류 |
| C `apply_recorded_state` 이동 | 해결 | `hbs_cli/src/bench/observation.rs:809` | 이 함수만 보는 시험은 없다 |
| D-F1 | 부분 | b91fdc8a. `hbs_view_bench/src/evidence.rs:109-149` | 불리언 사실(안전 계획 저장, 되읽기, 소프트웨어 한계, 제어선)이 `true`·`false` 원문으로 보인다(:150-151). `live.rs:252`가 이것을 굳힌다. 이유 자리에 `쓸 수 없음(device_rejected)` 같은 기계 철자가 보인다(:137) |
| D-F2 | 부분 | 엔진 `software_only` 철자 | 화면 라벨(`evidence.rs:62`)을 바꿔도 실패하는 시험이 없다. 값은 `관찰 true`다 |
| D-F3 | 해결 | `live.rs:176-271`의 제품 엔진 근거 25종 | 문장은 debug_selector로만 찾는다 |
| D-F4 | 해결 | ce953bec. `launch.rs:35-63` | `a_refused_bench_run_...` 여섯 경우 |
| D-F5 | 해결 | `rows.rs:55-57` | channel-rows 손 기준 |
| D-F6 | 부분 | `evidence.rs:90-99, 261-262` | EvidenceSource 일곱 낱말(`evidence.rs:79-89`)이 고정 어휘에 없고 리드 요청에도 없다. 시계 변이는 단언이 없다 |
| D-F7 / 77.12 템플릿 | 해결 | c926a2e0. `template_status="unverified"` 선언만 읽는다 | `wizard_saves_only_...`, `selecting_a_driver_requires_...` |
| D-F8 | 해결 | `assembly_bench.rs:434-475` | `paths.rs:107` |
| D-F9 | 해결(77.1은 아래) | 625ff9ed | `a_lost_engine_can_only_be_closed_...` |
| D-F10, F12, F15, F17, F18 | 해결 | ce953bec, f0f2c3d7 | F15는 대화상자 조립 배선에 시험이 없다(D-N8). F18 시험은 `e.apply`를 직접 부른다 |
| D-F11 | 해결 | `assembly_quit.rs:41` | 채널 줄의 축 낱말은 D-N4 |
| D-F13 | 표시는 해결, 낱말은 미결 | `lib.rs:171-177, 259-262` | 제안 낱말 `요청됨`·`엔진 응답 대기`는 코드에 없다. 대신 문장을 이미 화면과 시험에 굳혔다. 닫기 대기 문장은 리드 요청에 없다 |
| D-F14 | 부분 | `lib.rs:212-215` `엔진 시각 표본과 화면 경과 시간` | 고정 시계 이름이 아니고 리드 요청도 없다 |
| D-F16 | 부분 | `words.rs:11` `이 버전이 모르는 값 {raw}` | Debug 출력이 남았다: `bench_setup.rs:212, 219, 224, 227`, `hbs_view_dut/src/lib.rs:208`. `값 없음`(`editor.rs:50`, 고정 문구는 `설정 안 함`)도 남았다. 남은 곳에는 시험이 없다 |
| E-F4 | 해결 | c7e88c50. `idle_loss`가 `hold_reply(16)`로 확인 읽기를 보류하고 잠금이 같음을 단언한다. stderr의 `idle_control_loss=eof`와 `heartbeat_expired`를 가른다. 지문 변경은 `fingerprint_changed`를 단언한다 | 잠금 먼저, 원인 맞바꿈, 원인 누락 |
| E-F5 | 해결 | 각본 `! fragment`, `wait_for_stdout` | 줄 중간 기한에 부분 바이트를 버리면 `partial reply\n`이 실패한다 |
| E-F6, F7, F8 | 해결 | c7e88c50 | `driver.discover` unsupported, 안전·닫기 답의 세대, `15.1` 번호 |
| 77.1 닫기의 둘째 확인 | 부분 | 모든 닫기 진입점이 `request_close_window`를 지난다. 미확인이거나 엔진이 없으면 둘째 물음을 보이고, 채널마다 끝 상태를 보이며, 기본 단추는 취소다 | 닫힌 미확인 관찰이 새 엔진 세션이나 새 연결로 지워지면 조용히 닫힌다(D-N1) |
| 77.2 | 해결 | E-F3 절 | - |
| 77.3 | 해결 | `hbs_cli.md`, safety-gate 6절 끝 문단 | - |
| 77.5 | 부분 | `safety.rs:12` `MAX_PERMIT_LIFETIME_SECONDS`, `hbs_engine.md:1387`, `hbs_wire.md:1157, 1250`. 경계 시험은 86,500 허용, 86,501·`i64::MAX` 거부 | 멤버 이름 `expires_utc`에 단위가 없다. 제어 통로의 거부는 106과 자유 글이라 `permit_lifetime_exceeded`가 닫힌 철자로 오지 않는다 |
| 77.7 | 부분 | kind·source·state는 철자이고 모르는 철자는 원문으로 보존한다 | 관찰·채널·증거의 `detail`과 오류 `data.detail`에 호스트가 지은 한국어 글이 실리고, 손 기준에 동결되었다(bench.transcript 9·11·12·14). 무장·허가 거부 원인에 닫힌 철자가 없다. C-N2, C-N3, D-F1·F13·F14, D-N5도 같은 갈래다 |
| 77.8 | 해결 | 1191행 | `bench_updates_allow_revision_gaps_...` |
| 77.9 | 부분 | E-F1 절 | N1 |
| 77.10 | 부분 | E-F1 절 | N2 |
| 77.12 세대 0, 허가 화면 | 해결 | `hbs_wire.md:1144, 1163`, `hbs_ui.md` 46.19 | - |
| 77.14 | 해결 | e73c6dd4. 시뮬레이터와 어댑터의 전체 바이트 단언은 `connect_device_capturing_stderr`로 EOF까지 따로 모으고 `stderr_loss == 0`을 단언한다. 사건 동기화가 필요한 곳은 `StreamedStderr`가 누락 위치를 센다 | 남은 사건 소비자를 살폈다. `hbs_cli/tests/control`과 `gate/orphans`, `hbs_rpc/tests/support`와 `served.rs`는 표지 기다림이나 진단 출력뿐이고 `StderrDropped`면 panic한다. 바이트 대조는 아니다 |

## 새로 생긴 문제

### 주요

**N1 [주요] 판정 77.9: 6절 칸 일부가 그 칸을 단언하지 않는다.**
- 위치: `docs/interfaces/safety-gate.md` 6절.
- 머리글은 "순수 엔진 시험은 대화형 벤치를 열고 … 같은 벤치로 돌아가 다음 실행 권한을 검사한다"고 적는다. 그러나 다음 칸은 그렇지 않다.
  - "끝 안전 중 사용자 요청 × 저장·채널 확인"의 `cancel_reopen_and_restoring_the_plan_fail_on_the_affected_connection_only`는 3단계의 `Engine::new` 연습 세션이다(`interruption.rs` `pending_for`). 결함도 실행 직후의 사용자 요청 뒤에 넣는다. 끝 안전 중이 아니다.
  - "끝 안전 중 사용자 요청 × 늦은 관찰"의 `a_late_safe_confirmation_after_host_replacement_...`는 station 가짜 상대다. 유휴 무장 중 MakeSafe를 다룬다.
  - 다음 칸들도 `Engine::new` 1회용 세션이다(`arming.rs` `engine()`, `engine_for`, `delayed_arming`). "무장 결정"의 세 칸(`identity_pack_and_permit_failures_...`, `first_test_start_observes_...`, `unreadable_protection_and_unverified_safety_...`), "무장 유지 × 기한"의 `keep_armed_extends_...`, "첫 안전 계획 저장 × 읽은 값"의 `a_wrong_plan_revision_...`.
- 실패 방식: 대화형 세션에서 끝 안전 확인 중의 사용자 요청에 재열기나 계획 복원이 실패해도, 그 칸이 이름 댄 시험은 그 상황을 만들지 않는다. 칸이 비어 있는 것과 같다.
- 기대: 판정 77.9 "시험은 그 칸을 실제로 단언한다", fix-4 E-F1 "대화형 세션 모양".

**C-N1 [주요] 동결 표면에 새로 든 철자 표를 손 바이트로 고정하는 시험이 없다.**
- 위치: `hbs_wire/src/control.rs:92, 153`(b91fdc8a).
- 새 표는 `EvidenceKind` 59개와 `EvidenceSource` 7개다. 손 바이트에 나오는 것은 `rating_max`와 `bench_driver` 둘뿐이다.
- 실패 방식: 철자를 바꾸거나 두 철자를 맞바꿔도 모든 시험이 지난다.

**C-N2 [주요] 계약 밖 기계 철자 `file_missing`을 자유 글 멤버에 넣는다.**
- 위치: `observation.rs:200`. 증거 `detail`에 `file_missing`을 넣고, `hbs_view_bench/src/evidence.rs:221`이 문자열 비교로 뜻을 읽는다. 다시 대조해 확인했다. 29절에 이 값이 없다.
- 실패 방식: 이미지 Unreadable의 원문이 이 문자열과 같으면 "쓸 수 없음(파일 없음)"으로 잘못 보인다.

**C-N3 / B-N5 [주요] 탐색 `issues`에 호스트가 지은 한국어 글과 Rust Debug 표현이 실린다.**
- 위치: `hbs_cli/src/bench/discovery.rs:85-88, 112-126`(701d0e5f). 예: `"{주소} · 요청한 전송 …와 다름"`, `format!("{why:?}")`. 다시 대조해 확인했다.
- 이 글이 `bench.discover` 답의 멤버로 가고, 화면 상태줄에 그대로 붙는다(`setup.rs:397-404`).
- 실패 방식: 틀린 주소 후보 하나로 표시 글과 Debug 문자열이 전송 바이트가 된다. 오류 타입의 이름만 바꿔도 바이트가 바뀐다. 판정 77.7에 어긋난다.

**D-N1 [주요, 판정 77.1 직접 위반. 차단 여부는 주도 세션이 판정] 닫힌 미확인 관찰이 지워져 창이 소리 없이 닫힌다.**
- 위치: `hbs_station/src/session.rs:39`. `start_session`이 `snapshot.bench = BenchSnapshot::default()`로 덮는다. 다시 대조해 확인했다. 창 닫기는 `bench.rs:141-148`의 `window_close_session` 관찰에만 기댄다.
- 실패 방식: 연결 닫기 답이 closed이고 채널이 commanded다. 엔진이 끝난 뒤 사용자가 시뮬레이션 실행, 사전 점검, 연결, 탐색 가운데 하나를 하면 새 세션이 관찰을 지운다. 그러면 창 닫기가 둘째 물음 없이 CloseConfirmed가 된다.
- 엔진이 살아 있어도 다른 벤치를 새로 연결하면 같다.
- 이 길에는 시험이 없다.

**D-N2 [주요] 고정 문구 `설정값을 확인할 수 없음`을 다른 뜻으로 쓴다.**
- 위치: `evidence.rs:131`.
- 실패 방식: 되읽기를 선언한 보호 전원의 무장 전 행이 `관찰 설정값을 확인할 수 없음`으로 보인다. ux 3절에서 이 문구는 "되읽지 못하는 드라이버, 장비별 승인 필요"라는 뜻이다. 이 장비는 아직 읽지 않았을 뿐이다.

**B-N1 [주요, 판정 필요] can@1 기본 멤버의 뜻이 같은 타입 주 판 안에서 좁아졌다.**
- 위치: bb42a0c6, `hbs_driver_std.md:100`. 다시 대조해 확인했다.
  - 68246e70: "0x800~0x1FFFFFFF는 확장으로 내보낸다".
  - f0f2c3d7: "std 0.4.0의 `can@1` 기본 `send`·`frame`·`log`는 표준 형식".
  - `can.type.toml`의 `send.id`는 폭을 선언하지 않는다. 설계 3장 can@1 행에도 `extended`가 없다.
- 실패 방식: `send(id=0x18FF0001)`를 쓴 테스트가 정적 검사와 시뮬레이션은 통과하고, 벤치의 slcan_can에서 "outside declared width"로 거부된다.
- 판정 77.11이 "타입 계약 변경, 판 규칙은 설계 4장대로"라고 했으므로 주 판을 올릴지는 주도 세션이 정한다. 68246e70의 29비트 문장은 main에 들어간 적이 없는 초안이었다는 점도 고려할 것.

### 경미

| 번호 | 위치 | 실패 방식 |
|---|---|---|
| N2 | 판정 77.10. 보호·워치독 열 위치 | 잘린 프레임과 틀린 길이를 장비 수준 루프백으로 넣지 않는다. 한계 위반은 엔진 순수 시험의 값 결함으로만 본다. 드라이버가 깨진 되읽기를 값으로 바꾸는 변이를 6절 칸이 잡지 못한다 |
| N3 | `drive.rs:280-288` | 미확인 닫기 뒤 `Mail::Lost(reason)`의 원인이 버려진다. 이 길에는 `idle_control_loss=` 진단이 없다. 그리고 E-F3 시험은 통전하지 않은 장비라 기록부를 비어 있는 경우만 본다 |
| N4 | `exchange_faults.rs`, `protection_faults.rs` | 유휴 안전·닫기 결함 셋이 모두 `restart_failed`로만 단언된다. 보호 결함은 Refused 밖에서 `detail.is_some()`과 `!= Armed`만 본다. 무응답을 거부로 보고하는 변이가 지나가고, 채널별 끝 상태도 단언하지 않는다 |
| N5 | safety-gate 6절 | 수정 전 행에 있던 세 시험의 이름이 사라졌다: `safety_during_arming_cancels_the_pending_call_before_sending_safe`, `both_windows_route_safety_once_and_connected_close_waits_for_host_confirmation`, `two_endpoints_may_reuse_a_channel_...`. 그래서 "무장 진행 중 사용자 안전 요청"과 "두 창 안전 키" 위치에 칸이 없다. 제품 호스트에서 무장 중 `bench.safe`를 보내는 시험도 없다 |
| C-N4 | `requests.rs:110-113`, `engine_control.rs:499` | bench를 묻지 않았는데 bench 대상이 온 경우, 그리고 `bench_control:false`인 경우에 시험이 없다 |
| C-N5 | `resident-start.transcript:9` | 동결 기준의 `input_sha256`이 배포 팩 바이트에 묶여 bb42a0c6에서 바뀌었다 |
| C-N6 | `invalid-change.line`, `client-bench.peer` | 계약에 없는 fixture 꼴이다. 머리는 `hbs-control-fault 1`이고, 봉투 차례와 101이 계약과 다르다 |
| C-N7 | `hbs_wire.md` | `issues`와 수명 상한이 32절(묶음 D) 아래에 있어 29~31절만 읽으면 놓친다 |
| D-N3 | `evidence.rs:130-132, 215-219` | 없는 요청을 `요청 알 수 없음`으로 그린다 |
| D-N4 | `bench.rs:173-181` | 둘째 물음의 채널 줄이 벤치 축 낱말을 쓴다. 엔진을 잃은 뒤의 `확인됨`에 `낡음`이 없다 |
| D-N5 | 여러 곳 | 리드 요청 없이 지은 낱말: `사람의 승인 필요`, `드라이버에 없는 설정`, 닫기 대기 문장, `0개` 등 |
| D-N6 | `shell_window.rs:153-157` | 둘째 물음 글이 `hbs_shell.md`에 없다 |
| D-N7 | `BenchPanel::render`(`lib.rs:259-264`) | render 안에서 `format!`을 쓴다 |
| D-N8 | `assembly_bench.rs:373-404` | 무장·허가 대화상자의 조립 배선에 시험이 없다. `ApprovalClosed` 구독을 지워도 지난다 |
| D-N9 | `lib.rs:73` | 엔진을 잃은 뒤에도 `안전 상태로`가 켜져 있다. 이전부터 있던 문제다 |
| B-N2 | `decode.rs:126-151` | 새 거부 규칙 둘에 시험이 없다 |
| B-N3 | `hbs_cli/src/bench/mod.rs:223-225` | 탐침의 SafeOnly 전환에 시험이 없다. report-4.md 100행은 이것을 잡는다고 넘쳐 적었다 |
| B-N4 | `driver.rs:368-390`, 판정 필요 | 정상 열기의 O 뒤 답이 실패하면 버스가 켜진 채 남을 수 있다. 끝 상태와 기록부 항목이 없다 |
| B-N6 | `inventory/windows.rs:290-307` | 시리얼 속성이 틀린 행이 모호성 셈에서 빠진다 |

없음을 확인한 것: 수정 커밋들의 생산 코드에 새 `unwrap`, `expect`, `let _ =`, `#[ignore]`가 없다. 실제 COM·HID 포트, 바깥 네트워크, private 값도 없다.
- 시험의 TCP는 127.0.0.1 루프백뿐이고, fixture는 `EXAMPLE`만 쓴다.
- `Command::Permit(_) => true`(`interactive.rs:350`)는 호스트의 무장 확인을 엔진의 `permit_binding`에 넘긴 것이다. 엔진이 `session.armed()`를 검사하므로 fail-open은 아니다.

## 확인하지 못한 것
- 시험을 실행하지 않았다. 통과 여부는 report-4.md의 gate 줄에 기댄다. 보고서가 적은 "기존 코드로 재현했다"(A-F1, E-F3)도 실행으로 확인하지 않았다.
- 유휴 미확인 상태에서 통전 기록부 항목이 남은 장비의 EOF 경로(`possibly_live` 건너뛰기 뒤 기록부 정산)는 시험이 없어 코드로만 읽었다.
- D-N1에서 새 엔진 세션이 통전 기록부의 생존 채널을 다시 보이는지 확인하지 못했다. 다시 보인다면 심각도가 낮아진다.
- 77.7에서 근거 `detail`의 오류 원인 글(`bench_error`)이 "동결 멤버의 한국어 표시 글"인지, 허용되는 원문 원인인지는 주도 세션이 판정할 일이다.
- Win32 HID, SetupAPI, 시리얼의 실제 동작과 실장비 안전 도달은 소유자 확인이 필요하다.
- B·C·D 항목은 에이전트 보고를 쓰되, 위에 적은 넷만 다시 대조했다.

VERIFY S47-X f0f2c3d7 result=미해결 있음
