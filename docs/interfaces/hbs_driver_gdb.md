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
- 시험: `session::tests::only_e_and_two_hex_digits_is_an_error_reply`, `session::tests::a_cancel_before_the_write_sends_nothing_and_is_unsent`, `native::refused_lost_cancelled_and_disconnected_rsp_exchanges_preserve_their_outcome_and_bytes`.

## 제품의 디버거 팩 템플릿 (꾸러미 ONB-2, IMP-003)

- **템플릿.** `templates/rsp_debugger/`의 `pack.toml`과 `target.toml`이다(`# hbs-template 1 · 템플릿(미검증)`). 팩 id와 드라이버 id는 `example.rsp_debugger`, `implements = ["debugger@1"]`, `transports = ["tcp"]`, `groups = []`, `identify = "none"`, `run = { program = "hbs-driver-gdb.exe" }`이고, `files`는 `pack.toml`, `hbs-driver-gdb.exe`, `target.toml`이다. 설정은 `byte_order`(`(little|big)`, 기본값 없음: 타깃의 사실이라 벤치 파일이 준다)와 `target_layout`(기본값 `'target.toml'`)이다. `target.toml`은 1판이고 아무것도 선언하지 않는다(꼴은 주석): 자료 구간도 레지스터도 중단점도 reset 서버도 없다. 그래서 그대로 열면 쓰기, 레지스터, 중단점, reset은 이 계약의 규칙대로 거부되고 연결, 정지, 계속, 한 단계, 메모리 읽기가 된다.
- **앱 실행 폴더.** `ops\build-app.ps1`과 `ops\build-app.cmd`가 이 bin을 지어 `target\app\templates\rsp_debugger\hbs-driver-gdb.exe`에 둔다. 그 폴더가 그대로 이 드라이버의 팩이다. 사람이 프로젝트 팩 자리(`<프로젝트>\.hbstudio\packs\example.rsp_debugger\`)에 복사해 `target.toml`을 적고 허용한다([설명서 「디버거 팩」](../manual/README.md#디버거-팩)). 제품 팩으로 싣지 않는 까닭은 [runtime.md](../architecture/runtime.md#63-소스-빌드에서-실행-폴더로) 6.3절에 있다(팩 다이제스트가 빌드마다 다른 실행 파일을 덮고, 타깃 배치는 타깃마다 다르다).
- **검증 수준.** 템플릿은 미검증이다. 적합성 시험(`hbs pack test`)은 독립 상대(`test_peer`)가 없는 실행 드라이버를 거부하므로 능력별 수준은 `선언됨`이다. 실장비 검증은 없다.
- 시험: `template::the_template_lists_and_runs_this_driver_for_the_debugger_type`(매니페스트의 꼴, 이 빌드의 bin 이름과 나열·실행 이름), `template::the_template_declares_no_target_and_asks_the_bench_for_the_byte_order`(빈 배치, 기본값 없는 `byte_order`, `target_layout`의 기본값), `template::the_built_driver_starts_only_as_the_file_the_template_lists`(템플릿 폴더에서 나열된 이름의 드라이버는 팩 다이제스트로 악수를 받고, 나열되지 않은 이름의 같은 실행 파일은 거부된다). TCP 상대는 열지 않는다.
