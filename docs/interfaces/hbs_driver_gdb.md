# hbs_driver_gdb · 계약 40

hbs-driver-gdb는 사용자가 선택한 디버거 역할을 GDB Remote Serial Protocol 상대에 연결하는 창 없는 어댑터다. 프로세스 통로·안전 계획·EOF는 hbs_adapter, 장비 TCP는 hbs_transport가 소유한다. 한 번에 하나의 응답을 기다린다. 한계를 벗어난 호출과 불완전하거나 모르는 응답에는 장비나 타깃 상태의 성공값을 만들지 않는다.

## 전송과 상태

정상 패킷은 달러 기호, 전송 페이로드, #과 16진수 두 자리 합계로 이루어진다. 합계에는 탈출 바이트가 포함된다. ack와 상태 응답은 독립 사건이다. ACK를 받은 것만으로 정지·연결 해제·쓰기를 확인하지 않는다. 쓰기 뒤 무응답·체크섬 거부는 전달 결과 미확인으로 남긴다. 같은 작업을 자동 재전송하지 않는다. RLE 응답은 UnsupportedRunLength 한계에 해당한다. 원문 패킷을 전달 결과 미확인으로 남기고 해당 연결의 다음 질의를 거부한다. 단위가 1바이트인 타깃과 설정이 명시된 메모리 형식만 처리한다. 원격 셸 및 사용자 문자열을 그대로 실행하는 통로는 제공하지 않는다. [RSP 공식 규격](https://sourceware.org/gdb/current/onlinedocs/gdb.html/Remote-Protocol.html)

엔진의 기본 debugger@1 선언을 따른다. 타깃별 reset과 레지스터 번호·쓰기 폭·엔디언·브레이크포인트 종류는 설정·공개 선언이 있을 때만 사용한다. halted 구독에서 qSupported로 swbreak·hwbreak를 협상하고 상대가 알린 종류의 정지 이유만 breakpoint로 표시한다. ELF 심벌은 명시된 입력의 정적 심벌/문자열 테이블에서 얻는다. 임의 코드를 장비에 보내 심벌을 찾지 않는다. flash 그룹을 선언한 팩은 초기화에서 거부한다. [RSP 패킷](https://sourceware.org/gdb/current/onlinedocs/gdb.html/Packets.html)

## 적합성

[손 바이트](../../fixtures/s5/debugger/rsp.lines)는 상태 문의·정지 답과 4바이트 메모리 읽기, ack를 각각 구분한다. GDB·서버 소스는 사용하지 않는다. 한도 있는 testkit 상대의 EOF, 잘린 응답, 오류·기한·안전 전용 재열기를 확인한다. 정보가 부족한 타깃은 사전에 거부한다. 루프백 확인의 능력 수준은 자기 시뮬레이션과 일치까지다.

고정 주소 ELF 실행 파일에서 선언된 객체 심벌의 주소·크기·바이트 순서와 기계를 읽는다. 재배치 기준이 필요한 파일, 중복 정의, 범위를 벗어난 섹션과 심벌은 진단한다. [ELF gABI 심벌 표](https://gabi.xinuos.com/elf/05-symtab.html)

타깃 표현은 벤치에서 명시한 바이트 순서와 팩 목록의 target_layout 파일에서 온다. 1판은 레지스터 이름·번호·바이트 폭·쓰기 허용·PC 여부, 스칼라 자료 구간, 중단점 방식·크기, 단일 타깃의 reset 서버를 선언한다. 엔진의 DUT 식별·주소 구간 검사 뒤에도 드라이버가 스칼라 전체 구간과 자료 레지스터 쓰기 권한을 확인한다. PC의 직접 쓰기를 거부한다. T 응답에 실제 번호의 레지스터가 있을 때만 정지 사건에 PC를 적는다. [손 타깃 선언](../../fixtures/s5/debugger/target-layout.toml)

reset은 전용 타깃으로 선언된 서버에 맞는 고정 동작을 선택한다. 확인이 필요한 정지는 별도 정지 응답을 읽는다. [OpenOCD](https://openocd.org/doc/html/General-Commands.html) · [pyOCD](https://pyocd.io/docs/command_reference.html) · [SEGGER](https://kb.segger.com/J-Link_GDB_Server)

멈췄다고 확인한 타깃의 halt는 정지 이유를 새로 문의한다. 멈춘 타깃에 인터럽트를 쌓지 않는다. 저장 계획에서도 이미 멈췄으면 안전 지령을 쓰지 않았다는 결과를 내고 호스트가 도달 상태를 독립적으로 읽는다. 계속 실행을 보낸 뒤에는 유효한 정지 패킷이 올 때까지 상태가 지령 출처의 running이다. 실행 중의 콘솔 출력 패킷은 ACK하고 정지 대기를 계속한다. 인터럽트 뒤 정지를 확인한 다음에만 detach를 보낸다.

## FR 수정 FX-CLI (판정 96)

- **스텁의 거절(FR-FNB-17).** 요청을 쓴 뒤 스텁이 `-`(NAK)나 오류 답 `E NN`으로 거절하면 호출의 결과는 오류가 아니라 `outcome: rejected`(장비가 거절로 답함)이고, 받은 바이트는 `RSP refusal of <verb>: received_hex=<16진>` 로그에 남는다. 오류 `rejected`는 장비에 닿기 전의 거부(상태, 끊긴 상대)에만 쓴다. 요청의 첫 바이트를 쓰기 전에 취소된 호출은 `not_sent`다(쓴 뒤의 취소는 지금처럼 `outcome_unknown`).
- **값 답(FR-FNB-18).** 오류 답은 `E`와 16진 숫자 둘의 세 글자뿐이다(`session::is_error_reply`). `m`·`p`의 대문자 16진 값 답이 `E`로 시작해도(`E5A0B1C2`) 값이다.
- 시험: `session::tests::only_e_and_two_hex_digits_is_an_error_reply`, `session::tests::a_cancel_before_the_write_sends_nothing_and_is_unsent`, `native::a_refused_rsp_read_preserves_its_outcome_and_bytes`, `native::a_lost_rsp_read_preserves_its_outcome_and_bytes`, `native::a_cancelled_rsp_wait_preserves_its_outcome_and_bytes`, `native::a_disconnected_rsp_read_preserves_its_outcome_and_bytes`(넷은 꾸러미 LOAD-9가 한 시험을 결함마다 나눈 것이다, [hbs_driver_std.md](hbs_driver_std.md)의 「꾸러미 LOAD-9」).

## 제품의 디버거 팩 템플릿 (꾸러미 ONB-2, IMP-003)

- **템플릿.** `templates/rsp_debugger/`의 `pack.toml`과 `target.toml`이다(`# hbs-template 1 · 템플릿(미검증)`). 팩 id와 드라이버 id는 `example.rsp_debugger`, `implements = ["debugger@1"]`, `transports = ["tcp"]`, `groups = []`, `identify = "none"`, `run = { program = "hbs-driver-gdb.exe" }`이고, `files`는 `pack.toml`, `hbs-driver-gdb.exe`, `target.toml`이다. 설정은 `byte_order`(`(little|big)`, 기본값 없음: 타깃의 사실이라 벤치 파일이 준다)와 `target_layout`(기본값 `'target.toml'`)이다. `target.toml`은 1판이고 아무것도 선언하지 않는다(꼴은 주석): 자료 구간도 레지스터도 중단점도 reset 서버도 없다. 그래서 그대로 열면 쓰기, 레지스터, 중단점, reset은 이 계약의 규칙대로 거부되고 연결, 정지, 계속, 한 단계, 메모리 읽기가 된다.
- **앱 실행 폴더.** `ops\build-app.ps1`과 `ops\build-app.cmd`가 이 bin을 지어 `target\app\templates\rsp_debugger\hbs-driver-gdb.exe`에 둔다. 그 폴더가 그대로 이 드라이버의 팩이다. 사람이 프로젝트 팩 자리(`<프로젝트>\.hbstudio\packs\example.rsp_debugger\`)에 복사해 `target.toml`을 적고 허용한다([설명서 「디버거 팩」](../manual/README.md#디버거-팩)). 제품 팩으로 싣지 않는 까닭은 [runtime.md](../architecture/runtime.md#63-소스-빌드에서-실행-폴더로) 6.3절에 있다(팩 다이제스트가 빌드마다 다른 실행 파일을 덮고, 타깃 배치는 타깃마다 다르다).
- **검증 수준.** 템플릿은 미검증이다. REV-DBG-N 뒤에는 템플릿의 `[driver.test_peer]`(RSP 가상 타깃)로 `hbs pack test`가 Base와 SafetyEof를 `자기 시뮬레이션과 일치`까지 올린다(아래 절). 실장비 검증은 없다. (REV-DBG-N 전에는 상대가 없어 능력별 수준이 `선언됨`이었다.)
- 시험: `template::the_template_lists_and_runs_this_driver_for_the_debugger_type`(매니페스트의 꼴, 이 빌드의 bin 이름과 나열·실행 이름), `template::the_template_declares_no_target_and_asks_the_bench_for_the_byte_order`(빈 배치, 기본값 없는 `byte_order`, `target_layout`의 기본값), `template::the_built_driver_starts_only_as_the_file_the_template_lists`(템플릿 폴더에서 나열된 이름의 드라이버는 팩 다이제스트로 악수를 받고, 나열되지 않은 이름의 같은 실행 파일은 거부된다). TCP 상대는 열지 않는다.

## 적합성 세션의 터널과 잃은 대응 뒤의 disconnect (계약 변경 REV-DBG-C, ADR 0068)

이 절은 계약이고 꾸러미 REV-DBG-N이 구현했다(별도 검토: 안전·프로토콜 크레이트). 그 전에는 위 「적합성」대로 터널을 거부하고 `hbs pack test`는 이 드라이버를 띄우지 않았다. 구현이 정한 것은 절 끝의 「REV-DBG-N」이다.

- **터널 통로.** `device.open`의 주소가 적합성 터널(`hbs_wire::device::TunnelAddress`, `hbs pack test`의 러너가 짓는 `tunnel:conformance`)이면 드라이버는 TCP를 열지 않고 어댑터의 터널 바이트 통로 위에 RSP 세션을 연다: 쓰는 바이트는 `tunnel.write` 알림, 받는 바이트는 `tunnel.read`(`DeviceControl::tunnel_read`)로 그 열린 장비의 세션에 들어간다. 모르는 터널의 `tunnel.read`는 지금처럼 거부한다. 세션의 규칙(한 번에 답 하나, 재전송 없음, ACK는 전달의 증거, 기한)은 TCP와 같다. 시간은 호출의 기한이고 기술 파일의 `reply_timeout`은 없다.
- **제품 경로는 그대로다.** `transports = ["tcp"]`, 벤치 주소 `tcp:`, 잠금 키는 바뀌지 않는다. 터널은 전송이 아니라 적합성의 길이다(`hbs_driver_std`와 같다). 터널 주소는 적합성 러너만 짓는다: 벤치 파일과 엔진은 그 주소를 지을 수 없다(`hbs_link.md` 1절, HB-11). 그래서 이 길로 실제 장비에 닿지 않는다.
- **열기 값.** 적합성 세션은 팩의 `[driver.test_peer.given]` 값으로 연다(예: `byte_order = "little"`, `target_layout = "'conformance-target.toml'"`). 드라이버는 지금처럼 매니페스트의 설정 스키마로 읽고, 팩 목록의 배치 파일만 쓴다. 가상 타깃의 선언(`[driver.test_peer.virtual_target]`)은 드라이버가 읽지 않는다: 둘은 팩 저자가 따로 쓴다(`conformance.md`의 독립성).
- **잃은 대응 뒤의 `disconnect` 안전 항목.** 질의(`?`, `m`, `p`, `qSupported`)의 답을 잃어(기한, 취소, 잘림, 합계 거부, EOF) 응답 대응이 없는 세션에서도, 그 질의를 쓰기 전에 마지막으로 확인한 상태가 정지(`halted`)였으면 `disconnect` 안전 항목은 `$D#44`를 쓴다. 답(`+`, `OK`)을 기다리지 않거나 기다려도 확인하지 못하므로 결과는 이유 있는 명령함이다(`SafeItemOutcome::CommandedWithReason`). 까닭: 잃은 것은 타깃 상태를 바꾸지 않는 질의이고, 스텁은 패킷을 받은 차례로 처리하므로 `D`는 그 질의 뒤에 처리된다. 확인한 상태가 정지가 아니었으면(돎, 모름, 잃은 것이 `c`·`s`·`M`·`P`·`Z`·`qRcmd`) 지금처럼 `D`를 쓰지 않는다: 정지를 확인한 뒤에만 detach한다. `halt` 안전 항목은 지금처럼 잃은 대응에서도 인터럽트 바이트를 쓴다.
- **적합성의 기대.** 손 바이트 벡터 `rsp_hand_bytes`(`conformance/debugger@1.vectors`의 둘째 벡터. REV-DBG-N이 `fixtures/s14/debugger/rsp-bytes.vectors`에서 옮겼다)가 이 드라이버의 연결, 상태 질의, 메모리·레지스터 읽기, 쓰기, 중단점, 계속, 인터럽트, 한 단계, detach의 전체 바이트를 공개 규격의 쪽과 함께 고정한다. 안전 벡터의 기대는 `fixtures/s14/debugger/rsp-safety.cases`다. 시험용 타깃 배치는 `fixtures/s14/debugger/pack/conformance-target.toml`의 꼴이다.
- **검증 수준.** 통과는 `자기 시뮬레이션과 일치`다. 실제 GDB 서버(OpenOCD, pyOCD, J-Link)와 타깃에서는 미검증이다(L-CONF-RSP-PEER, L-CONF-RSP-RESET, L-CONF-RSP-RUN, `conformance.md`).
- **템플릿.** REV-DBG-N이 `templates/rsp_debugger`에 `[driver.test_peer]`(손 팩 `fixtures/s14/debugger/pack/pack.toml`의 꼴)와 `conformance-target.toml`을 싣고 `files`에 더한다. 템플릿은 여전히 `템플릿(미검증)`이다. 위 「제품의 디버거 팩 템플릿」의 「검증 수준」 줄(상대가 없어 `선언됨`)은 그때 바뀐다.
- **REV-DBG-N.** 구현이 정한 것이다.
  - 길: `target::open`이 `Route::Tcp(TransportAddress)`와 `Route::Tunnel(TunnelAddress)` 가운데 하나를 낸다. 터널 주소(`TunnelAddress::parse`)면 TCP를 열지 않는다.
  - 터널 통로: `backend.rs`의 `TunnelChannel`이 세션의 채널이다. 쓰기 하나가 `tunnel.write` 알림 하나이고, `tunnel.read`의 바이트는 `Control::tunnel_read`가 메모리 짝의 다른 끝에 넣는다. 모르는 터널의 `tunnel.read`는 `rejected`(`unknown tunnel`)이고, 열린 터널을 다시 열면 `rejected`(`tunnel is already open`)다. 장비를 닫으면 그 터널을 지운다.
  - 잃은 대응 뒤의 `disconnect`: `Session::safe_detach`다. 표지 `lost_query_while_halted`는 질의(`?`, `m`, `p`, `qSupported`)가 응답 대응을 잃는 그 순간에만, 그 질의를 쓸 때 확인한 상태가 정지였는지로 정해진다. 그 표지가 있으면 `$D#44`를 쓰고 답을 기다리지 않으며 결과는 `Unknown`(이유 있는 명령함)이다. 없으면 아무것도 쓰지 않는다. 대응이 살아 있으면 동사 `disconnect`와 같은 `detach`다. 동사 `disconnect`는 바뀌지 않았다.
  - 코드 상수 둘, 터널에서만: `TUNNEL_SAFE_REPLY`(2 s)는 터널 세션의 안전 항목이 가상 타깃의 답을 기다리는 상한이다. 터널의 입력은 호스트의 stdin뿐이라 EOF 뒤에는 답이 올 수 없고, 항목은 EOF인지 명시 안전화인지 모른다. `ANSWER_MARGIN`(100 ms)은 호출이 교환을 호출의 기한보다 이만큼 먼저 끝내는 것이다. 그래야 받은 바이트(`received_hex`)를 지닌 드라이버의 답이 어댑터가 기한에 내는 답(`device callback has not completed before its deadline`, 원문 없음)보다 먼저 간다(오류 사례 `malformed`). 수정 회차 1(검토 F1)부터 이 상수는 터널과 벤치의 TCP 길 모두에 걸린다: 적합성이 통과시키는 성질(잘린 답의 원문 보존)이 벤치에도 있게 하려는 것이다. 그래서 TCP 길에서 호출의 교환 기한은 호출 기한보다 100 ms 이르다. 시험 `native::a_cut_reply_on_tcp_ends_unknown_with_its_bytes_before_the_deadline`(루프백 상대가 잘린 답을 주면 `outcome_unknown`과 `received_hex=2430312336`). 뒤에 바뀜(꾸러미 LOAD-10): 이 성질은 이제 두 시험이 나눠 본다. 아래 「꾸러미 LOAD-10」. `TUNNEL_SAFE_REPLY`는 터널에서만이고 이름 붙은 한계 L-CONF-RSP-SAFEWAIT다(`conformance.md`).
  - 템플릿: `templates/rsp_debugger`가 손 팩의 `[driver.test_peer]`를 그대로 싣고 `conformance-target.toml`을 `files`에 더했다(파일 넷).
  - 시험: `session::tests::the_safe_detach_after_a_lost_query_runs_only_from_a_confirmed_halt`(정지에서 잃은 질의 뒤에만 `$D#44`, 잃은 쓰기와 확인하지 못한 상태에서는 쓰지 않음), `template::*`(파일 넷과 다이제스트), `native::*`(그대로 통과. `debugger_state` 시험은 `conformance/debugger@1.vectors`의 첫 벡터만 읽는다). 템플릿에 대고 도는 적합성은 `hbs_cli`의 `tests/pack_commands/rsp.rs`다.

## 꾸러미 LOAD-10: 잘린 답의 기한 여유를 실시간 경주 없이 (판정 J196)

REV-DBG-N의 시험 `native::a_cut_reply_on_tcp_ends_unknown_with_its_bytes_before_the_deadline`은 부하 아래에서 회차의 20~30 %에서 떨어졌다(`device callback returned after its deadline`). 제품의 결함이 아니라 시험이 실시간 경주를 판정으로 삼은 것이다.

- **원인.** 그 시험은 루프백 상대가 잘린 답(`+$01#6`) 뒤에 말이 없게 하고 호출 기한을 400 ms로 주었다. 드라이버는 교환을 300 ms(기한보다 `ANSWER_MARGIN` 100 ms 이르게)에 끝내고 원문과 함께 답한다. 어댑터는 콜백이 기한(400 ms) 뒤에 돌아오면 그 답을 버리고 원문 없는 `outcome_unknown`을 낸다(`hbs_adapter`의 `workers::invoke`). 그래서 판정은 드라이버 스레드가 300 ms에 깨어 100 ms 안에 답을 내는지에 달렸다. Idle 우선순위의 시험 프로세스 트리는 부하 아래에서 그 100 ms를 자주 넘겼다. 호출 기한을 늘려도 두 답의 차이는 100 ms 그대로다.
- **제품은 그대로다.** `ANSWER_MARGIN`(100 ms)과 호출 기한, 어댑터의 기한 처리는 바꾸지 않았다. 100 ms는 드라이버의 답이 어댑터의 답보다 먼저 가게 하는 여유이고, 그 여유를 넘는 멈춤은 실장비에서도 원문 없는 `outcome_unknown`이 된다(정직한 결과다). 바꿀 까닭을 찾지 못했다.
- **고침.** 성질을 둘로 나눠 본다.
  - 기한의 여유: `src/backend.rs`의 단위 시험 `backend::tests::a_cut_reply_ends_the_exchange_100_ms_before_the_call_deadline_with_its_bytes`. `Backend::invoke`를 이 프로세스 안에서 가짜 RSP 채널(시계 없음: 장비의 바이트를 처음부터 쥐고, 다 읽히면 어떤 기한의 읽기에도 곧 시간 초과로 답한다) 위에서 부른다. 호출 기한 `end`를 지금보다 100 ms 뒤로 주므로 교환의 끝(`end - 100 ms`)은 이미 지났고, 세션은 기다림 없이 끝난다. 본다: 결과가 `outcome_unknown`이고 받은 바이트가 `$S05#b`(잘린 정지 답)다, 쓴 것은 `$?#3f` 한 번이고 그 쓰기의 기한이 정확히 `end - 100 ms`다, 모든 읽기의 기한이 그보다 늦지 않다. 100 ms는 이 설명서의 손 값이다(상수를 읽지 않는다). 잡는 변이: 교환이 호출 기한까지 감(여유 없음이나 다른 여유. 쓰기의 기한이 다르다), 잘린 답의 바이트를 잃거나 다른 결과로 냄, 요청을 다시 씀.
  - TCP 길의 원문: `tests/native`의 `native::a_cut_reply_on_tcp_ends_unknown_with_its_bytes`(이름에서 `_before_the_deadline`을 뺐다). 루프백 상대가 잘린 답 뒤에 연결을 닫는다(`loopback_disconnect`). 드라이버의 답은 그 끝과 함께 오고 기한과 경주하지 않는다. 호출 기한은 손 요청의 5000 ms다. 본다: 답이 `outcome_unknown`과 `received_hex=2430312336`, 상대의 일지가 `$?#3f+$m1000,1#8b`(읽기를 다시 쓰지 않고, 상대가 닫혀 EOF의 안전 항목은 쓰지 못한다). 잡는 변이: TCP 길에서 받은 바이트를 잃음, 읽기를 다시 씀.
- **근거.** 부하 아래(부하 스크립트, burner 8개, 시험 프로세스 트리를 모두 Idle로, 한 번 7~8분) 옛 실행 파일과 새 실행 파일을 같은 때 함께 돌렸다. 옛 시험은 6/109회, 36/145회 떨어졌고(모두 `device callback returned after its deadline`), 새 프로세스 시험은 0/120회, 0/132회였다. 단위 시험은 기다림이 없다(0.01 s). 교환의 끝을 여유 없이 바꾼 변이에서 단위 시험은 쓰기의 기한이 100 ms 어긋났다고 떨어진다.

## UXR-L1 · 두 언어의 글 (꾸러미 UXR-L1, ADR 0070)

- **안의 짝(`src/fault.rs`).** `Fault`는 `Driver { kind, text: LocalizedText, received }`(이 드라이버가 짓는 실패)와 `Passed(DeviceError)`(다른 크레이트가 짓고 말한 실패: 디버거 공통 검사와 `hbs_adapter`의 출력 송신. 그 글은 그 크레이트의 몫이다)다. `failure`, `unsupported`, `described()`(전체 글. 영어는 늘 쓰던 그 전송 오류의 `Debug` 꼴, 한국어는 낱말), `kept_debug(english, korean)`(영어가 `Debug` 꼴인 글을 짓는 한 자리), `session_korean`, `transport_korean`, `stopped_korean`, `image_korean`, `clock_korean`.
- **경계 둘.** `Fault::wire()`가 `DeviceError`의 `detail`에, `fault::wire_text`가 글 하나만 싣는 자리(일지 줄, 안전의 이유, 거부된 `initialize`)에 영어 글을 쓴다. 바이트는 짝 앞과 같다(기록과 다른 크레이트의 시험이 견준다).
- **한국어 글은 아직 나가지 않는다.** 전송(`hbs_wire`)과 어댑터(`hbs_adapter`)는 이름 붙은 한계의 크레이트이고 글 하나를 싣는다(`ux.md` 13.1). 두 글을 싣게 되면 바뀌는 것은 위 두 경계뿐이다.
- **원문 표지.** 한국어 글에서 넘겨받은 `DeviceError`의 세부는 `엔진 원문: ` 뒤에, 전송 오류의 세부는 `원문: ` 뒤에 선다(TCP 길의 시스템 글과 터널의 어댑터 글을 가르지 않는다).
- **팩 파일.** 팩과 타깃 배치, 설정은 `hbs_files`의 `Files::member_paired`, `Layout::read_paired`, `debugger_layout::settings_paired`로 읽는다.
- **시험.** `src/backend.rs`: `the_backend_failures_are_paired_and_send_their_english_unchanged`, `a_safety_reason_keeps_its_english_and_is_worded_in_korean`.

## 꾸러미 UXR-L3: 표지를 선언에서 읽는다

한국어 반쪽의 원문 표지(`엔진 원문`, `운영체제 원문`, 이름 없는 `원문`)는 `fault.rs`의 `korean_raw`가 선언(`hbs_schema::language::RawSource`)에서 읽는다. 앞에는 글 리터럴에 쳤다. 글의 바이트는 같다. `hbs_cli`의 언어 원본 시험(`tests/language_sources/`의 `no_old_raw_marker_stands_in_product_code`)이 이 크레이트의 리터럴에서 다시 친 표지를 찾는다.
