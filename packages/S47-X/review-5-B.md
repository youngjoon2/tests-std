# S47-X 검토 (5단계, 렌즈 B 장비에 가는 바이트)
- reviewed_commit: 33a9282beae0c903487d70138ee6edab1db4b9d5 | base: 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 | verdict: 수정 필요

## 수행한 검증
- 읽은 것: `brief.md`, `scope.txt`, `review-brief-5.md`, `plan-5.md`, `report-5.md`, `report.md`의 진행 표, `report-4.md`의 둘째 수정 회차 절, `fix-4b.md`, `verify-4.md`의 B 행, 판정 64·73~79절, 계약 `hbs_driver_gdb.md`, `hbs_driver_t32.md`, `hbs_transport.md`·`hbs_driver_std.md`·`conformance.md`·`hbs_testkit.md`의 차이, `requirements.md`의 ACC-5.x, std 팩의 `debugger.type.toml`과 `can.type.toml`.
- 기준에서 보고 커밋까지 렌즈 B의 차이를 끝까지 읽었다: `crates/hbs_driver_gdb`, `crates/hbs_driver_t32`, `crates/hbs_transport`(t32, inventory, HID), `crates/hbs_driver_std`(src, tests), `crates/hbs_link/src/conformance`, `conformance/`, `packs/`, `templates/`, `fixtures/s5/debugger`, `hbs_testkit/src/t32_standin.rs`, `hbs_adapter/src/debugger.rs`와 안전 타이밍 변경, `hbs_files`의 `debugger_layout.rs`·`image/symbols.rs`·`VendorLibrary`, ELF·Python 시험(`hbs_cli/tests/pack_commands/external.rs`), simhost의 debugger 벡터 시험. `crates/hbs_sim`에는 이 범위의 변경이 없다.
- 손 RSP 바이트의 체크섬을 손으로 다시 셈했다(`$?#3f`, `$S05#b8`, `$m1000,4#8e`, `$01020304#8a`, `$S02#b5`, `$m2000,2#8d`, `$m1000,1#8b`, `$D#44`, `$O4f4b#7f`). 모두 맞다. ELF32·ELF64의 머리·섹션·심벌 오프셋을 gABI 배치와 대조했고 맞다. 손 ELF 예제의 바이트도 대조했다.
- 공개 규격: GDB 문서의 Interrupts, Overview, Stop Reply Packets 쪽을 읽어 아래 F1, F2, F7, F8의 근거 문장을 확인했다. TRACE32 공개 PDF는 열지 않았다. ABI 서명은 계약 문서가 적은 함수 이름과 대조했다.
- cargo와 gate는 돌리지 않았다. 아무 파일도 고치지 않았다. 실제 장비, 포트, DLL, Python, GUI는 열지 않았다.

## 수용 기준 대조
| 항목 | 판정 | 근거 |
|---|---|---|
| ACC-5.2 GDB RSP(틀, 체크섬, ACK, 부분 응답, 재전송 없음) | 부분 | 틀·체크섬·ACK 구분·부분 응답 보존·체크섬 오류 뒤 새 질의 없음은 시험이 있다(`session.rs` 시험, `framing.rs`). 유휴 EOF와 debugger@1 벡터는 규격이 약속하지 않는 상대 동작에 기댄다(F1). 실행 중의 `O` 패킷(F2), RLE(F7)는 다루지 못한다. 쓰기 무응답 뒤 재전송 없음에는 시험이 없다(F12) |
| ACC-5.2 메모리·레지스터의 폭과 바이트 순서, 중단점, 리셋 | 대체로 충족 | `declared_data_registers_and_breakpoint_...`이 M·P의 바이트 순서와 Z1/z1을, `a_reset_console_packet_...`이 qRcmd 바이트와 O 패킷을 손 바이트로 고정한다. 드라이버 쪽 거부의 프로세스 수준 시험은 없다(F4) |
| ACC-5.2 EOF 세 위치의 저장한 정지 | 부분 | GDB·T32 모두 유휴·대기 중·직전 실패에서 halt 한 번을 단언한다. GDB의 유휴 사례가 F1에 기댄다 |
| ACC-5.2 ELF 심벌 | 부분 | ELF32 리틀 엔디언 손 파일로 중복·범위·지역·미정의를 시험한다. ELF64와 빅 엔디언 경로, 두 드라이버의 `var`는 시험이 없다(F9) |
| ACC-5.2 TRACE32 C ABI, 적재 오류, 시험 DLL | 부분 | 상태 정수·반환 코드 분리, Break 뒤 별도 GetState, 메모리 클래스·크기·바이트 순서·중단점 마스크는 시험 DLL로 잡는다. 적재 실패·심벌 부재·DLL 해시 고정·상대 경로는 시험이 없다(F5). 드라이버 쪽 거부 셋은 시험 DLL의 자체 거부에 가려진다(F4) |
| flash 미지원의 표시 | 충족(문서 경미) | 두 드라이버가 `symbols` 밖의 그룹을 선언한 팩을 초기화에서 이유와 함께 거부한다. 계약 글이 어긋난다(F13) |
| 검증 수준이 "자기 시뮬레이션과 일치"를 넘지 않음 | 충족 | 두 시험 팩은 적합성 결과를 발급하지 않고, Python 시험은 출력에 `실장비 검증`이 없음을 단언한다 |
| 시험이 실제 포트·DLL을 열지 않음 | 충족 | RSP는 127.0.0.1 루프백, T32는 hbs_testkit의 cdylib 복사본만 적재한다. T32의 `tcp:127.0.0.1:32123`은 시험 DLL의 `T32_Config`로만 간다 |
| ACC-5.4 Python 참조 어댑터 | 미충족 | 템플릿이 첫 실행 문장에서 실패한다(F3). 자동 시험은 adapter.py를 실행하지 않는다 |
| 판정 78.5 can@1의 선택 멤버 | 부분 | 송신의 기본 대응(0~7FF 표준, 800 이상 확장)과 선택 그룹 `extended`, 작은 식별자의 확장 송신 한계의 문서는 맞다. 수신의 기본 멤버가 좁아졌다(F6) |
| fix-4b B-N2, B-N3, B-N4(드라이버 몫), B-N6, 77.11의 RTR | 충족 | `slcan_open_requires_a_nonempty_request_framing_and_both_declared_effects`, `descriptor_probe_selects_safe_only_and_writes_no_bus_on_bytes`, `safe_only_skips_bus_on_and_open_refusal_preserves_the_controller_byte`(버스 상태 미확인과 원문), `an_unreadable_serial_can_block_identity_but_known_mismatches_and_absent_serials_cannot`, `interleaved_can_frames_...`의 RTR 건수 |
| HID 완료 관찰, 행별 탐색 진단 | 충족 | `finish_wait`·`wait_expired`의 단위 시험, `unrelated_unaddressable_and_malformed_interfaces_...` |

## 결함
F1 [주요] `crates/hbs_driver_gdb/src/session.rs:316-330`(`halt`), `backend.rs:405-407`(halt 동사), `backend.rs:258-262`(저장한 안전 항목). 시험 `tests/native/mod.rs:147`(유휴 EOF 사례), `:206-207`(debugger@1 벡터). 계약 40의 "벤더 공개 규격이 입증하는 동작만"(plan-5 계약 표), 지시의 열린 결정 규칙 4.
   `halt`는 세션이 이미 `Halted`로 아는 때에도 0x03을 쓰고 정지 응답을 기다린다. 인용한 RSP 규격은 "If the stub successfully interrupts the running program, it should send one of the stop reply packets"라고 하고 "Interrupts received while the program is stopped are queued, and the program will be interrupted when it is resumed next time"라고 한다. 두 시험의 손 상대는 `?`에 `S05`로 멈춤을 알린 뒤 받은 0x03에 `$S02#b5`로 답한다. 규격에 없는 동작이다.
   실패 방식: 규격대로 멈춘 동안의 인터럽트를 쌓아 두기만 하는 상대에 connect(`?`→`S05`) 뒤 halt를 보내면, 드라이버는 호출 기한까지 기다린 뒤 outcome_unknown을 내고 세션을 비동기화로 표시한다. 그 뒤의 모든 호출이 Unknown으로 끝나고, 닫고 다시 열어야 한다. 쌓인 인터럽트 때문에 다음 `go`는 곧바로 다시 멈춘다. 같은 상대에서 debugger@1 기본 벡터(connect → state → halt → state)는 통과할 수 없다. 유휴 EOF는 기한을 다 쓴 뒤 `halt commanded (io)`를 남긴다. 시험은 지금 `halt commanded`와 벡터 통과를 단언한다. 기대: 손 상대가 공개 규격의 동작을 따르고, 드라이버의 halt가 규격이 약속하지 않는 응답에 기대지 않는다.

F2 [주요] `session.rs:221-233`(`observe_stop`), `:279-285`(`wait_for_stop`), `:294-315`(`poll_stop`). 계약 40 "모르는 응답에는 장비나 타깃 상태의 성공값을 만들지 않는다", RSP Stop Reply Packets.
   규격은 콘솔 출력 `O` 응답을 두고 "This can happen at any time while the program is running and the debugger should continue to wait for 'W', 'T', etc."라고 한다. 드라이버는 실행 중에 받은 `$O…`를 정지 응답이 아닌 것으로 보고 상태를 `Unknown`으로 바꾼다. 이때 비동기화 표시는 하지 않는다.
   실패 방식: `go` 뒤 상대가 `$O48656c6c6f#xx`를 보내면 `state`나 `wait_halt`가 outcome_unknown으로 끝난다. 드라이버는 자기가 재개한 타깃이라는 사실(`RunningUnconfirmed`)을 잃는다. 다음 `state`·`wait_halt`는 정지 응답을 받은 적 없는 타깃에 `?`를 보내고, `disconnect`는 `D`를 보낸다. 그 뒤에 오는 정지 응답은 무엇이든 measured `halted`로 기록된다. 기대: 실행 중의 `O`를 받은 뒤에도 정지 응답을 계속 기다리고, 실행 중이라는 앎을 유지한다. 이 경로에는 시험이 없다.

F3 [주요] `templates/python_relay/adapter.py:385`와 `:108`. 가져오기는 2~11행이다. ACC-5.4, 판정 76.2.
   두 줄이 `os._exit(...)`를 부르지만 `os`를 가져오지 않는다. Python은 호출식의 `os._exit`를 인자 `Relay().run()`보다 먼저 평가한다.
   실패 방식: 승인한 실제 인터프리터로 `adapter.py`를 띄우면 첫 줄을 읽기도 전에 `NameError: name 'os' is not defined`로 종료 코드 1을 내고 stderr에 traceback을 남긴다. `initialize`에 답하지 않으므로 `hbs pack test`는 어느 벡터도 통과하지 못한다. 2초 강제 종료(108행)도 같은 이름 오류로 동작하지 않는다. 자동 시험 `the_two_file_python_template_binds_only_the_approved_interpreter_and_reports_a_failed_vector`는 `hbs-peer.exe`를 인터프리터로 쓰고 각본으로 답하므로 adapter.py의 내용이 실행되지 않는다. 줄 수(385)와 파일 구성만 본다. 그래서 report-5의 ACC-5.4 근거는 이 결함을 잡지 못한다. 기대: 템플릿이 실제 Python에서 시작해 초기화에 답한다. 실제 실행은 소유자 몫이어도, 파일 자체가 시작조차 못 하는 것은 그 몫이 아니다.

F4 [주요] T32 `crates/hbs_driver_t32/src/operations.rs:15-28`(32비트 주소), `:284-294`(자료 구간), `:342-347`(쓰기 가능·PC 아님). 시험 `tests/native/mod.rs:186-197`("refused" 사례). 시험 DLL `hbs_testkit/src/t32_standin.rs:116-127, 166-181, 207-218`. GDB `backend.rs:425-471`. 계약 40 "PC 쓰기는 거부한다", "드라이버가 스칼라 전체 구간과 자료 레지스터 쓰기 권한을 확인한다", "문서화된 주소 폭 … 을 검사한다".
   T32의 거부 입력 셋(주소 4294967296, 4099에 2바이트 쓰기, `position`에 쓰기)은 `has_error`만 확인한다. 시험 DLL은 그 입력들을 따로 거부하고(주소가 0x1000이 아님, 이름이 `counter`가 아님), ReadMemory·WriteMemory·WriteRegisterByName을 일지에 적지 않는다.
   실패 방식: 드라이버의 구간 검사를 지우거나, PC·쓰기 가능 검사를 지우거나, 주소를 `as u32`로 자르면 호출이 DLL까지 간다. 시험 DLL이 0이 아닌 값을 돌려주니 답은 여전히 오류이고, 시험은 통과한다. 장비에 가는 쓰기를 막는 드라이버 쪽 경계를 어떤 시험도 단언하지 않는다. GDB 드라이버도 같은 배선(`data_word`·`register_word`·바이트 순서 설정)을 프로세스 수준에서 시험하지 않는다. 배치 단위 시험만 있다. 기대: 거부 입력에서 벤더 호출이나 RSP 바이트가 하나도 없음을 시험이 단언한다.

F5 [주요] `crates/hbs_driver_t32/src/target.rs:63-75, 145-146`(팩이 선언한 DLL 해시로 고정), `crates/hbs_transport/src/t32.rs:69-91`(절대 경로, 적재 실패, 내보낸 이름 없음). 계약 `hbs_driver_t32.md` "로드 실패와 선택한 심벌 부재는 이유를 보인다", plan-5 5.8의 5·6 "DLL의 아키텍처가 다르면 로드 오류를 보고한다".
   실패 방식: 해시가 다른 DLL, 상대 경로, `T32_*`를 하나 빠뜨린 DLL, 다른 아키텍처의 DLL 가운데 어느 경우에도 시험이 없다. `VendorLibrary::pin`의 해시 검사를 지우거나, `api_sha256`을 벤치 설정 값과 대조하게 바꾸면, 팩이 허용하지 않은 라이브러리가 이 프로세스에 적재되는데도 모든 시험이 지나간다. 사용자가 고른 벤더 코드를 프로세스에 들이는 신뢰 경계다. 기대: 그 거부마다 이유를 단언하고 적재가 일어나지 않았음을 확인하는 시험이 있다.

F6 [주요, 판정 필요] `crates/hbs_driver_std/src/format.rs:184-190`(`SlcanAutoId` 수신), `templates/slcan_can/can.driver.toml:54`(sim 표본), `tests/codecs/mod.rs:197-202`, `docs/interfaces/hbs_driver_std.md:100`. 판정 78.5 "같은 주 판 안에서 기존 멤버의 뜻을 좁히지 않는다 … 그 멤버가 없을 때는 4단계 이전과 같은 대응을 지킨다".
   송신은 복원됐다. 수신에서는 기본 `frame`·`log`가 식별자 0x7FF 이하인 확장 프레임(`T00000123…`)을 거부하고, 그 프레임은 `extended_frame`·`extended_log`로만 간다. S4-END(68246e70)의 템플릿은 기본 `log`의 표본이 바로 `T00000123200FF`였는데, 이 범위에서 `t123200FF`로 바뀌었다. can@1의 `frame.id`는 3단계부터 형식 구분이 없는 정수다.
   실패 방식: 기본 `log`(또는 `frame`, id 필터 0x123)만 구독한 팩이나 테스트가 버스에서 `T00000123200FF`를 받으면, S4-END에서는 id 0x123 프레임으로 받았다. 지금은 `unclaimed CAN frame N received_hex=…` 기록만 남고 구독에는 오지 않는다. 같은 판 std(0.4.0)의 기본 멤버가 받는 프레임의 집합이 줄었다. 기대: 선택 멤버를 쓰지 않는 소비자가 받는 프레임이 줄지 않는다. 또는 이 좁힘이 판정 78.5의 수신 쪽 몫으로 허용된다는 판정을 받는다(아래 "계약의 문제" 1).

F7 [경미] `crates/hbs_driver_gdb/src/lib.rs:70-77`(`*`이면 `UnsupportedRunLength`), `session.rs:179`. RSP Overview "Response data can be run-length encoded to save space." 계약 40은 이 한계를 적지 않는다.
   실패 방식: 상대가 메모리 읽기 답 `0000`을 `0* `로 줄여 보내면, 읽기는 원문과 함께 outcome_unknown으로 끝난다. 세션은 비동기화되어 그 뒤의 호출이 모두 Unknown이다. 계약 글만 읽으면 규격이 허용하는 응답 꼴은 다 받는 것처럼 보인다. 기대: 그 한계가 계약에 이름 붙은 한계로 있거나, 그 꼴을 받는다.

F8 [경미] `session.rs:256-266`(`stopped_at_breakpoint`), `backend.rs:334-338`, 시험 `session.rs:628-634`. 계약 40 "확인되지 않은 장비에서 qSupported에 없는 확장 기능을 있다고 표시하지 않는다".
   드라이버는 qSupported를 보내지 않는다. 규격은 `swbreak`·`hwbreak` 정지 이유를 두고 "This packet should not be sent by default"라고 하고, 상대도 qSupported로 지원을 알려야 한다고 한다. 시험의 손 상대는 협상 없이 `T05hwbreak:;…`를 보낸다.
   실패 방식: 규격대로 하는 상대에서는 `halted` 사건의 `reason`이 늘 `unknown`이다. `breakpoint` 갈래는 협상하지 않은 확장을 보내는 상대에게서만 나온다. 시험은 협상 없이 나올 수 없는 응답으로 그 갈래를 단언한다.

F9 [경미] `crates/hbs_files/src/image/symbols.rs:41-54`(ELF64 배치), `:91-95`(빅 엔디언), 시험 `:217-293`. GDB `backend.rs:616-649`, T32 `operations.rs:353-383`의 `var`, 두 드라이버의 `halted` 사건(`backend.rs:323-361`, `operations.rs:79-113`).
   실패 방식: ELF64 표의 오프셋 하나(예: `sym_info` 4를 12로)를 바꾸거나 빅 엔디언 판독을 뒤집어도 시험이 모두 지나간다. 손 ELF는 ELF32 리틀 엔디언 하나뿐이다. `var` 동사(ELF 기계·엔디언 대조 뒤 읽기 폭)와 정지 사건의 PC(T 응답의 번호 레지스터, T32의 레지스터 읽기)도 어느 시험도 지나지 않는다. 오프셋 자체는 gABI와 맞음을 읽어서 확인했다.

F10 [경미] T32 `backend.rs:102-107`(`T32_Config("NODE=", …)`, `("PORT=", …)`), 시험 DLL `t32_standin.rs:84-91`.
   실패 방식: 시험 DLL의 `T32_Config`는 키와 값을 보지 않는다. NODE와 PORT를 맞바꾸거나 포트를 틀린 글로 넘겨도 시험이 지나간다. 벤치 TCP 주소가 벤더 연결 설정으로 가는 유일한 바이트인데 고정되지 않았다.

F11 [경미] GDB `backend.rs:263-266`, `session.rs:336-339`. 판정 64 K8(`commanded`의 뜻).
   실패 방식: 저장한 안전 항목이 `disconnect`이고 타깃이 `RunningUnconfirmed`이면, `detach`가 먼저 0x03을 쓴다. 정지 응답이 기한 안에 오지 않으면 `D`를 보내지 않고 끝나고, 결과는 `NotCommanded`다. 타깃의 실행 상태를 바꿀 수 있는 바이트가 장비에 갔는데, 끝 상태 기록에는 아무 바이트도 보내지 않은 항목으로 남는다. 기대: 장비에 간 바이트가 결과에서 드러난다.

F12 [경미] `session.rs:568-586`. 계약 40 "쓰기 뒤 무응답·체크섬 거부는 전달 결과 미확인으로 남긴다. 같은 작업을 자동 재전송하지 않는다."
   시험 `hand_packets_distinguish_acknowledgment_from_a_stop_and_never_replay_a_lost_exchange`에는 응답을 잃는 교환이 없다. report-5는 이 시험이 "응답 유실 뒤 재전송"을 잡는다고 적었다.
   실패 방식: `M`·`P`·`Z` 쓰기에서 ACK 뒤 응답이 기한까지 오지 않을 때 같은 패킷을 한 번 더 보내도록 바꿔도 어느 시험도 실패하지 않는다. 체크섬 오류 뒤의 질의만 `invalid_checksum_preserves_raw_evidence_and_no_new_query_is_written`가 본다. 기대: 쓰기 무응답 뒤 상대 일지에 그 쓰기가 한 번만 있음을 시험이 단언한다.

F13 [경미] `docs/interfaces/hbs_driver_gdb.md` 둘째 절("flash는 … 만족할 때만 가능하다"), `docs/interfaces/hbs_driver_t32.md` 적합성 절("검증되지 않은 symbols·flash 기능은 이유와 함께 거부한다")과 셋째 절("심벌 그룹은 … 맞을 때만 제공한다"). 판정 64 K36(현재 시제로 거짓인 문장).
   실패 방식: GDB 코드는 `symbols` 밖의 그룹을 선언한 팩을 초기화에서 거부한다. 그래서 flash는 어떤 조건에서도 가능하지 않은데, 계약은 조건부로 가능하다고 읽힌다. T32 계약은 같은 문서 안에서 symbols를 거부한다고도 하고 제공한다고도 한다.

## 계약의 문제
1. 판정 78.5의 수신 쪽(F6). 판정은 송신의 남는 모호함만 계약에 적으라고 했다. 기본 수신 멤버가 작은 식별자의 확장 프레임을 받는지는 정하지 않았다. 지금 구현은 받지 않는 쪽을 골랐다. 그 프레임을 id만으로 받으면 표준 0x123과 구별되지 않는 모호함이 생기고, 거르면 기본 멤버의 집합이 준다. 주도 세션의 판정이 필요하다.
2. debugger@1 기본 벡터(`conformance/debugger@1.vectors`)는 connect 바로 뒤에 halt를 둔다. 쌍둥이에서는 halt가 언제나 `halted`와 사건 `request`를 낸다. RSP 상대에서는 이미 멈춘 타깃의 halt에 응답이 오지 않는 것이 규격의 동작이다(F1). 벡터가 "이미 멈춘 타깃에 halt"를 무엇으로 판정하는지가 타입 계약에 적혀 있지 않다.
3. debugger@1의 `state` 값 `running`은 GDB 드라이버에서 나올 수 없다. 재개 뒤 정지 응답이 오기 전에는 `unknown`이다. 정직한 선택이지만, 쌍둥이(`go` 뒤 `running`)와 같은 벡터에 `go`가 들어가면 RSP 드라이버는 그 벡터를 통과할 수 없다. 타입 계약의 몫이다.

## 확인하지 못한 것
- 실제 GDB 서버(OpenOCD, pyOCD, J-Link)가 멈춘 동안 받은 0x03, 실행 중에 받은 `?`·`D`, qRcmd의 최종 hex 답에 실제로 어떻게 하는지. 공개 규격만 대조했다.
- TRACE32 공개 PDF의 함수 서명과 상수(`T32_DEV_ICD`=1, 메모리 클래스 0·1, 중단점 해제 비트 0x100), T32_Break·T32_Step·T32_ResetCPU가 끝날 때 타깃이 이미 정지 상태인지. 계약 글과 코드의 일치만 보았다.
- Python 실행. F3은 소스를 읽어서 낸 판단이고 실행해서 본 것이 아니다.
- cargo·gate 결과. 보고서의 PASS를 그대로 두었다.
- 버스 트래픽이 많을 때 구독 없는 SLCAN 프레임마다 Log 한 줄을 내는 경로가 `DRIVER_OUTPUT_SLOTS`를 넘는지. 넘으면 세션이 오염되지만 실제 속도는 재지 않았다.
- 엔진·링크가 디버거 출력(`state`의 `unknown`, 사건의 `reason`)과 EOF 결과(`commanded (io)`)를 어떻게 접는지. 렌즈 A의 몫이다.

REVIEW S47-X 33a9282beae0c903487d70138ee6edab1db4b9d5 verdict=수정 필요
