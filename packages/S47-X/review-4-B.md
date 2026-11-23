# S47-X 4단계 검토 (렌즈 B: 장비에 가는 바이트)
- reviewed_commit: 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 | base: 29eac2d3bc7d07259f0007edebd0d85efb1da45b | verdict: 수정 필요

## 수행한 검증

- 읽은 것: `brief.md`, `scope.txt`, `plan-4.md`, `report-4.md`, `review-brief-4.md`, 판정 `S3-C/decisions.md` 64·73~76절, 설계 16장 4절 전부, `requirements.md`의 ACC-4.x, `safety-gate.md` 6절, 계약 `hbs_transport.md` 7절, `hbs_driver_std.md` 7·7.1절, `hbs_bench.md` 4단계 주소 절, `hbs_link.md`·`hbs_adapter.md`·`hbs_rpc.md`의 4단계 추가 절, `conformance.md` 6절, `dependencies.md` 1·2장.
- `git diff 29eac2d3...68246e70`에서 렌즈 파일을 끝까지 읽었다: `crates/hbs_transport`(lib, serial, hid, hid/memory, inventory, inventory/windows, platform, windows_serial, windows_hid, 시험), `crates/hbs_driver_std`(config, driver, io, worker, frame, format, slcan, template, 시험), `crates/hbs_bench`(address, descriptor 복호, template, 시험), `crates/hbs_link/src/conformance`(peer, peer_frame, peer_text, reports, runner의 safety·streams·calls·opening, connection, observations, vectors), `crates/hbs_files/tests/descriptors`, `templates/`(새 셋과 welcome), `conformance/`의 새 벡터 셋, `fixtures/s4/transport/*`.
- 시험이 실제 장비를 여는지 훑었다: `hbs_transport::open`, `inventory::discover`, `hid:`/`serial:usb=`/`serial:location=`/`serial:COM` 주소를 쓰는 시험, `Method::Discover`·`DriverDiscover`를 쓰는 시험.
- 벤더와 OS의 공개 문서를 대조했다: ACCES CAN232+FD 프로토콜 1.1(템플릿이 인용한 쪽), Ontrak `nodll.htm`과 `linux/internal.htm`, Microsoft Learn의 `GetOverlappedResultEx`. Ontrak `adu100a.pdf`는 이 환경에서 글을 꺼내지 못했다.
- cargo와 gate는 돌리지 않았다(검토 초점의 지시). 장비, 포트, GUI는 열지 않았고 이 PC의 장치를 열거하지 않았다.

## 수용 기준 대조

| 항목 | 판정 | 근거 |
|---|---|---|
| ACC-4.3 자동 몫: 시리얼 설정 | 충족 | baud 0 거부와 양의 DWORD 통과를 `each_setting_maps_to_the_documented_dcb_values_without_opening_a_port`가 본다. 제어선 쓰기(`set_line`)는 F6 |
| ACC-4.3 자동 몫: HID 보고서(ID, 길이, 방향, 부분 IO, 오류) | 전송 층은 충족, 드라이버 층의 방향은 덮이지 않음 | `hand_reports_keep_ids_and_nuls_and_refuse_short_long_or_wrong_id_reports`, `one_failed_packet_is_never_split_or_resent_and_invalid_input_keeps_original_bytes`, `byte_reads_share_one_validated_report_and_id_only_progress_is_visible`, `tunnel_preserves_each_malformed_packet_and_both_directional_layouts`. 드라이버 쪽 방향은 F4 |
| ACC-4.3 자동 몫: 장비를 열지 않는 탐색 | 충족(자동 몫) | `inventory/windows.rs`는 SetupAPI 정보 집합과 속성만 읽고 CreateFile이 없다. 시험은 각본 드라이버(`inventory_returns_only_supplied_candidates_and_exposes_a_failed_driver_exit`)와 rig(`driver_discovery_crosses_the_process_without_opening_a_device_or_registering_safety`)를 쓰고 실제 열거에 닿지 않는다. Win32 열거의 결함은 F2, F8 |
| ACC-4.3: Win32 층은 "미검증" | 대체로 충족 | report-4와 `hbs_transport.md` HID 문단, 5절이 실장비 미검증이라 적는다. 빈 자리는 F10, 보고 문장은 F12. Win32 HID에는 공개 문서로 드러나는 결함이 있다(F1, F7) |
| 끝 조건 3: 실린 기술 파일이 모두 메모리 바이트 상대로 녹색, 수준은 많아야 "자기 시뮬레이션과 일치" | 충족 | `shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`가 일곱 템플릿과 데모를 제품 드라이버와 독립 상대로 돌린다. 코드에 "이 장비에서 …" 수준을 내는 곳이 없다. SLCAN의 BEL 갈래는 이 실행이 지나지 않는다(F3) |
| 손 벡터가 시험 대상의 출력이 아님 | 충족 | `fixtures/s4/transport/*.cases`, `conformance/{can,relay-hid,supply-serial}@1.vectors`는 손으로 쓴 16진 바이트이고, 시험은 제품 출력을 이것과 견준다. relay-eof의 sum8, SLCAN의 t/T 꼴, ADU100의 ID 1·7바이트 본문을 손으로 확인했다 |
| 시험이 실제 포트, HID, DLL을 열지 않음 | 충족 | Win32 HID, 열거, `EscapeCommFunction` 경로에는 시험이 없다. 전송 시험은 메모리 쌍, 127.0.0.1, 지난 기한만 쓴다. `serial:COM99` 시험은 열기 전 거부(3단계 몫) |
| 벤더 근거 | 일부 | ACCES `f` 상태의 필드 차례(상태 O/E/L/C, 명목 속도 숫자, 데이터 속도 `-`, 시각 표시 `-`, 자동 시작 0/1), t/T 성공의 CR, 실패의 BEL이 문서와 맞다. Ontrak의 ID 1과 데이터 7바이트, 8바이트 전송이 문서와 맞다. Microsoft 문서와 어긋나는 것은 F1, 근거가 없는 것은 F8 |
| private 값 | 위반 없음 | 새 값은 `EXAMPLE*`, `FFFF:000n`, 주소 해석 시험의 `1abc:00fF`뿐이다 |
| 범위 | 범위 안 | 렌즈 파일은 모두 `path` 줄 안이다. 보호 경로 `crates/hbs_transport/Cargo.toml`은 범위에 있으나 절차 문제가 있다(F11) |

## 결함

F1 [주요] `crates/hbs_transport/src/platform/windows_hid.rs` 146–186행. `available` 모드는 `GetOverlappedResultEx`를 0 ms로 부르고, 시간 초과는 `WAIT_TIMEOUT`(258)일 때만 본다(160행). Microsoft 문서: "If dwMilliseconds is zero and the operation is still in progress, the function returns immediately and the GetLastError function returns ERROR_IO_INCOMPLETE." 공개 근거와 어긋나므로 지시의 열린 결정 규칙 4를 어긴다.
   실패 방식: 실제 HID 컬렉션에 대기 중인 입력 보고서가 없을 때 `read_report(_, true)`와 `read_available`이 `Ok(None)`/`Ok(0)`이 아니라 `Io { code: 996 }`("wait HID transfer")를 낸다. `Worker::pending_bytes`의 HID 갈래(worker.rs 760–780행)는 구독이 없으면 안전이 아닌 모든 교환 앞에서 이것을 부른다. 그래서 물리 HID 장비(예: `example.hid_relay`의 close, open, state)의 첫 일반 호출이 NotSent로 실패하고 `tainted`가 선다. 그 뒤의 일반 교환은 "response association was lost"로 거부되고, 안전 확인 읽기도 tainted 검사(worker.rs `one()`) 때문에 확인값을 얻지 못한다. 막힌 조각(10 ms)에서 남은 시간이 0 ms로 내려가면 같은 이유로 `Timeout` 대신 `Io`가 나와 교환이 오염된다. 기대: 대기 보고서가 없으면 `Ok(None)`을 내고 교환이 이어진다.

F2 [주요] `crates/hbs_transport/src/inventory/windows.rs` 249–276행(`present`). 인터페이스마다 `details`, `texts`, `interface_id`, `reported_selection`의 `?`가 전체 열거를 끝낸다.
   실패 방식: 같은 클래스의 인터페이스 하나가 (VID, PID, 시리얼)과 LocationPaths를 모두 갖지 않거나 속성 형식·길이가 예상과 다르면 `discover` 전체가 AddressUnavailable("interface has no representable identity or location")이나 Io로 실패한다. 예: 다른 HID 컬렉션이나 가상 COM 포트. `inventory::resolve`도 같은 목록을 쓰므로 모든 `hid:`, `serial:usb=`, `serial:location=` 주소의 열기가 실패하고, 정확히 하나와 맞는 장치도 열지 못한다. 기대(`hbs_transport.md` 7절 "일치하는 인스턴스가 하나일 때만 그 인스턴스를 연다"): 하나와 맞으면 그것을 열고, 관계없는 행은 결과를 정하지 않는다. `select`와 `reported_selection`의 단위 시험은 형식이 맞는 행만 받아서 이 동작을 볼 수 없다.

F3 [주요] SLCAN BEL의 worker 동작에 그것을 잡는 시험이 없다. 대상은 `crates/hbs_driver_std/src/worker.rs` 604–614행(독립 BEL은 `Ok([7])`, 그다음 `Outcome::Rejected`, 미완성 프레임 중간의 BEL은 OutcomeUnknown과 원문 보존, tainted)과 708–716행(유휴 스트림의 BEL)이다. `tests/codecs/mod.rs` 366행의 `reject|partial` 행은 `frame::decode(b"t1\x07")`이 Err인지만 보는데, 이 Err는 CR이 없어서 나오므로 BEL 논리와 상관없이 지난다. `reject|standalone` 행은 `frame::decode`만 본다. 어떤 벡터도 쌍둥이가 BEL로 답하는 `off` 상태에서 `send`를 보내지 않는다.
   실패 방식: worker.rs 604–614행을 지우면, `send`에 대한 독립 BEL 답이 읽기를 끝내지 못한다. 교환은 reply_timeout까지 기다렸다가 `Outcome::Rejected`가 아니라 OutcomeUnknown("absolute exchange deadline")으로 끝난다. `t1␇`도 기한까지 기다린다. 그래도 모든 시험이 지난다. 기대(`hbs_driver_std.md` 7.1 "기한 전에 독립 BEL이 오면 거절 응답이다. 미완성 프레임 중간의 BEL은 원문을 보존하는 통신 오류다"): 시험 하나가 실패한다. 보고서가 이 시험에 단 "잡는 변이"는 이 갈래를 덮지 않는다.

F4 [경미] 제품 드라이버의 HID 방향이 시험되지 않고, 보고서가 단 변이가 틀렸다. 제품 드라이버로 도는 HID 기술 파일은 `templates/hid_relay` 하나이고, 입출력이 대칭이다(ID 1, 8바이트).
   실패 방식: `hbs_driver_std/src/config.rs`의 `hid()`에서 input과 output을 바꾸거나, `hbs_link/src/conformance/reports.rs`의 `Layouts::read`에서 바꾸거나, worker.rs `one()`의 길이 검사에 출력 배치를 써도 모든 시험이 지난다. report-4는 "입력·출력 보고서 레이아웃을 교환함"을 `hid_declarations_pin_both_layouts_before_any_report_is_opened`(복호 진단만 본다)와 `hand_reports_keep_ids_and_nuls_and_refuse_short_long_or_wrong_id_reports`(경우마다 배치 하나)에 단다. 둘 다 교환을 볼 수 없다. 전송 층의 교환은 `tunnel_preserves_each_malformed_packet_and_both_directional_layouts`가 잡는다. 기대: 비대칭 배치로 제품 드라이버와 독립 상대를 지나는 시험이 교환을 잡는다.

F5 [경미] 4단계가 더한 기술 파일 거부 규칙 가운데 시험이 없는 것: `slcan`의 줄 끝은 CR 하나(`descriptor/decode/basic.rs`), `slcan`에서 opc·checksum·error_drain 금지, SLCAN 값 형식을 다른 프레이밍에서 거부(`encoding.rs`), `passive = true`와 start/stop을 함께 쓰는 것의 거부(`exchanges.rs`, 계약 7.1 "이 선언에 start/stop을 함께 쓸 수 없다"), serial의 HID 키와 hid의 시리얼 키 거부(`basic.rs`).
   실패 방식: 이 검사 가운데 아무것이나 지워도 시험이 실패하지 않는다. `hbs_files`의 HID 시험은 키 누락, 범위, hex가 아닌 프레이밍, 두 원천만 본다. 기대: 규칙마다 그것을 지우면 실패하는 시험이 있다.

F6 [경미] `Channel::set_line`(lib.rs 133행)과 `Serial::set_line`(windows_serial.rs 99행)을 부르는 제품 코드가 없다. 시험은 지난 기한과 닫힌 채널만 본다(AGENTS 10절 "쓰지 않는 코드"). 계약 7절의 "자동 handshake와 같은 선의 수동 제어는 동시에 허용하지 않는다"는 거부 검사로 있지 않다. 지금은 `FlowControl`에 RTS·DTR handshake가 없어서 문장이 공허하다.
   실패 방식: SETDTR/CLRDTR, SETRTS/CLRRTS, SETBREAK/CLRBREAK 갈래의 둘을 바꿔도 모든 시험이 지난다. 기대: 쓰는 곳이 없으면 표면이 없거나, 있으면 대응표가 순수 시험으로 고정되고 계약 문장이 있는 검사를 가리킨다.

F7 [경미] `windows_hid.rs` 171–186행. 막는 모드에서 `WAIT_TIMEOUT` 뒤 취소하고 `GetOverlappedResult(wait)`가 성공하면, 보고서가 취소와 겨루다 완료된 경우인데도 `Err(Timeout).after(n)`을 낸다.
   실패 방식: `Reports::packet`이 이것을 `InterruptedReport { cause: Timeout, bytes }`로 바꾸고, worker의 HID `receive`가 tainted를 세워 교환을 OutcomeUnknown으로 끝낸다. 온전한 보고서가 왔는데도 그렇다. 조각이 10 ms(`io::SLICE`)라서 이 창은 조각마다 열린다. 기대: available 갈래처럼 완료된 전송은 `Ok(Some(n))`이다.

F8 [경미] `inventory/windows.rs` 256–262행. 장치 노드의 시리얼을 Function Discovery 키 `PKEY_Hardware_SerialNumber`로 읽는다. 계약과 코드가 드는 근거는 인터페이스 열거 문서뿐이고, 이 키가 PnP 장치 노드에 채워진다는 공개 근거가 없다(지시의 열린 결정 규칙 4).
   실패 방식: 그 키가 채워지지 않는 장치라면 `serial:usb=VID:PID:SERIAL`과 `hid:usb=…` 꼴(설계 14장 desk3의 꼴)은 Windows에서 결코 맞지 않는다. 장치가 꽂혀 있어도 "no present interface has the selected identity or location"이다. 이것이 이름 붙은 한계로 적혀 있지 않다. 기대: 근거 문서를 대거나, 신원 꼴을 근거 없는 미검증 선택으로 계약과 화면 단서에 적는다.

F9 [경미] 실린 `templates/slcan_can/can.driver.toml` 25–31행. `[stream.frame]`과 `[stream.log]`가 둘 다 passive이고 답 템플릿이 같다.
   실패 방식: 둘을 함께 구독하면 받은 프레임마다 두 구독에 맞는다. worker `stream()`은 그것을 "stream line matches multiple subscriptions"로 거부한다. 유휴 경로(worker.rs 741행)에서는 그 오류에 `received`가 없어서 프레임 원문이 남지 않는다(AGENTS 2절의 2). 기대: 두 구독에 전달하거나, 구독할 때 둘째를 거부하거나, 적어도 원문을 남긴다.

F10 [경미] 계약 문서의 거짓이 된 문장과 빈 표시.
   실패 방식: `docs/interfaces/conformance.md` 6절(62행)은 여전히 "네 팩"과 `fixtures/s3/digests/conformance.txt`만 적고, 표에 slcan_can, hid_relay, scpi_serial_supply의 표준인 몫과 지은 몫이 없다. 새 머리 둘(hid_relay, slcan_can)은 그 절이 요구하는 "표준과 지은 값"을 가르지 않는다. 지은 값의 예는 slcan의 115200 8N1과 250 ms, 쌍둥이 시작 상태 `mode = "on"`, hid_relay의 250 ms와 쌍둥이 모델이다. `hbs_transport.md` 7절의 시리얼 제어선 쓰기와 SetupAPI 열거 문단에는 "실장비 미검증"이 없고, 5절 102행은 "시리얼 열기와 제어선 읽기"만 덮는다. 기대: 문서가 실린 일곱 팩과 두 digest 파일을 적고, Win32 2부의 모든 몫에 미검증이 붙는다.

F11 [경미] `crates/hbs_transport/Cargo.toml`의 windows 기능 일곱을 구현 커밋 12ddebf6(S4-N1)에서 더했다: Win32_Devices_DeviceAndDriverInstallation, _Properties, _FunctionDiscovery, _SerialCommunication, _HumanInterfaceDevice, Win32_System_Ioctl, Win32_System_Threading.
   실패 방식: `dependencies.md`의 hbs_transport 칸은 1부 기능만 적고 있는데, 매니페스트에는 그 밖의 기능이 들어 있다. 보고서는 "의존성과 lock 변경"에서만 알리고 "리드에게 요청"에는 적지 않았다. 기대: `dependencies.md` 2장 1~3(요청 → 주도 세션 결정 → 매니페스트)과 지시의 "보호 경로는 크레이트를 들이는 계약 커밋"을 따른다.

F12 [경미] report-4.md "변경 요약"의 "Win32 시리얼·HID와 후보 조회, SLCAN, 기술 파일 7종 및 데모를 메모리·각본·루프백 상대로 검증했다".
   실패 방식: `windows_hid.rs`, `inventory/windows.rs`, `Serial::set_line`에 닿는 자동 시험은 없다. 메모리, 각본, 루프백 상대는 그 위 층만 확인한다. AGENTS 2절의 8에 따르면 Win32 층은 실장비 미검증으로 따로 적어야 한다(보고서의 ACC-4.3 행처럼).

F13 [경미] `crates/hbs_transport/src/hid.rs`의 `Reports::receive`. 입력 배치 길이가 1이면(ID만 있는 보고서, `hid.cases`의 `1 1 01 ok -`) 막는 `read`가 `Ok(0)`을 낸다.
   실패 방식: `Channel` trait 문서("Wait for at least one byte. EOF is Closed, never an empty successful read")와 어긋난다. 지금은 HID에서 막는 `read`를 부르는 제품 코드가 없어 잠재적이다. 기대: 빈 성공 읽기가 없다.

## 계약의 문제

1. **can@1의 프레임 형식.** `send`에 IDE 인자가 없고(계약 7.1이 송신 쪽만 적는다), 수신에서는 `T00000123`과 `t123`이 모두 `id = 0x123` 정수가 된다. `reading.frame`의 `filter = "id"`는 버스에서 서로 다른 두 식별자를 하나로 본다. `packs/std` can@1에 형식 필드가 없다.
2. **살아 있는 버스의 SLCAN 안전 경로.** 안전 경로는 `pending_bytes`를 건너뛴다. 구독이 없으면 `C` 전에 버퍼에 쌓인 버스 프레임을 `C`와 `f`의 답으로 읽게 되고, bus_off는 안전 지령됨(확인 불가)이나 안전 미확인으로 끝난다. 일반 교환은 요청하지 않은 프레임 하나에도 오염된다. fail-closed이지만 7.1이나 템플릿 머리에 이름 붙은 한계로 없다.
3. **can@1에는 버스를 여는 동사가 없고 쌍둥이는 `on`으로 시작한다.** ACCES 템플릿은 자동 시작이 꺼졌다고 가정한다(전원을 넣으면 닫힘). 그런데 `O`를 보내지 않으므로, 적힌 장치에서는 제품 밖에서 채널을 열기 전까지 모든 `send`가 BEL을 받는다. 자기 시뮬레이션 일치는 그 장치가 만들지 않는 차례로 녹색이다. 타입 설계의 판단이 필요하다.
4. **HID 스트림.** 구독이 있으면 `idle_stream`은 HID 본문을 한 바이트씩 읽으며 줄 끝을 찾는다. hex 프레이밍에는 줄 끝이 없으므로 HID 기술 파일의 스트림은 표본을 내지 못한다("stream line exceeds byte bound"). hex와 RTU에도 있던 일인데 HID로 새로 닿는다. 복호기는 이진 프레이밍의 스트림을 막지 않는다.
5. **탐색 후보의 주소.** 드라이버가 낸 후보 주소를 `TransportAddress`로 검사하지 않는다(각본 시험이 `serial:EXAMPLE-PORT`를 그대로 통과시킨다). 렌즈 C·D와 함께 볼 자리다.
6. `dependencies.md` 1장의 hbs_transport 기능 목록 갱신은 주도 세션 몫이다(F11).

## 확인하지 못한 것

- cargo와 gate는 돌리지 않았다.
- Ontrak `adu100a.pdf` 6b절은 이 환경에서 글을 꺼내지 못했다. 그래서 SK0, RK0, RPK0의 뜻, SK0·RK0에 답이 없다는 것, RPK0 답의 바이트와 NUL 채움은 대조하지 못했다. `nodll.htm`과 `linux/internal.htm`으로는 ID 1과 데이터 7바이트, 8바이트 전송, 답 앞의 0x01, NUL 채움(예시)까지 확인했다.
- ACCES 문서는 `C`의 답을 따로 적지 않는다(일반 ACK인 CR로 추론). `C`의 "Close channel and restore default"가 명목 속도를 기본값으로 되돌리는지는 문서에 없다. 되돌린다면 머리의 "never … changes bitrate"와 어긋난다.
- LAWICEL의 z/Z 응답은 다시 대조하지 않았다. 실린 바이트가 거기에 기대지 않는다.
- Windows에서 HID 컬렉션과 가상·Bluetooth COM 포트에 LocationPaths가 있는지(F2가 얼마나 자주 일어나는지), `PKEY_Hardware_SerialNumber`가 채워지는지(F8), ADU100의 HidP caps 길이와 share mode 0 열기는 실장비가 있어야 안다. 이 PC는 열거하지 않았다.
- `templates.digests`의 SHA를 무엇으로 만들었는지(독립 도구인지 제품 해시인지)는 보고서와 문서에 없다.
- 렌즈 A, C, D, E의 몫(엔진·링크의 세션 수명, 묶음 C 바이트, 화면, 관문 결함표)은 보지 않았다.

REVIEW S47-X 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 verdict=수정 필요
