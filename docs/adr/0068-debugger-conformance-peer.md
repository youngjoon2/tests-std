# ADR 0068: 디버거 팩의 장비 없는 적합성 상대

GDB Remote Serial Protocol(RSP) 디버거 팩이 장비 없이 `hbs pack test`로 Base와 SafetyEof를 `자기 시뮬레이션과 일치`까지 올리는 길(가상 타깃 적합성 상대)과, TRACE32 팩은 상대 없이 관찰만으로 두는 까닭을 확인할 때 읽는다.

| 상태 | 날짜 | 결정자 | 출처 |
|---|---|---|---|
| 승인. 계약은 꾸러미 REV-DBG-C, 구현은 REV-DBG-N(별도 검토: 안전·프로토콜 크레이트) | 2026-12-03 | 소유자(J161의 Q4), 주도 세션 | 설계 초안 `coord\packages\DRAFT\DRAFT-REV.md` 7절, 리뷰 요청 R-10(`coord\packages\REV\plan.md`), 판정 J161 |

관련: [ADR 0021](0021-engine-protects-the-dut.md)(엔진이 DUT를 지킨다), [ADR 0032](0032-stage-3-contract-decisions.md)의 O(쌍둥이는 기술 파일을 해석하지 않는다), [conformance.md](../interfaces/conformance.md)의 「RSP 가상 타깃 상대」, [hbs_bench.md](../interfaces/hbs_bench.md) 36절, [hbs_link.md](../interfaces/hbs_link.md)의 「적합성 상대의 RSP 가상 타깃」, [hbs_driver_gdb.md](../interfaces/hbs_driver_gdb.md)와 [hbs_driver_t32.md](../interfaces/hbs_driver_t32.md)의 「REV-DBG-C」, [hbs_cli.md](../interfaces/hbs_cli.md)의 「REV-DBG-C」, 품질 규칙 HB-27, LC-2.

## 맥락

- `hbs pack test`는 독립 적합성 상대(`test_peer`)를 선언하지 않은 실행 드라이버를 아무것도 띄우지 않고 거부한다(`hbs_cli`의 `src/packs/testing.rs`). 제품의 두 디버거 템플릿(`templates/rsp_debugger`, `templates/t32_debugger`)에는 상대가 없다. 그래서 두 팩의 능력별 수준은 늘 `선언됨`이다.
- 기존 상대(`[sim]`의 바이트 상대)는 줄·바이너리 템플릿에 맞춰 답한다. RSP(`$본문#합계`, 확인 응답, 탈출, 인터럽트 바이트, 실행 상태)는 템플릿 프레이밍이 아니고, 메모리 읽기처럼 주소에서 계산하는 답을 지을 수 없다.
- gdb 드라이버는 터널을 거부한다(`RSP adapter uses a declared TCP channel`). 자기 시험은 127.0.0.1의 한도 있는 상대로 한다. `pack test`의 세션은 주소를 받지 않는다(HB-11, `conformance.md` 1절).
- TRACE32 드라이버는 벤더 DLL의 함수를 부른다. 터널에 바이트가 나오지 않으므로 바이트 상대가 설 자리가 없다. 시험의 대역 DLL은 testkit이 짓고 제품에는 실리지 않는다.
- 계약 꾸러미가 확인한 사실(초안의 「추정」):
  1. **엔진이 HB-27을 강제하는 자리.** 무장 검사 `Session::check_arm`(`hbs_engine`의 `session.rs`)은 SafetyEof가 `SelfSimulated`가 아닌 장비를 무장 요청이 그 장비를 `approve_unverified_safety`에 이름으로 적었을 때만 받는다(아니면 `device_approval_missing`: `<장비>: safety/EOF verification unavailable`). 무인 허가의 검사 `check_unattended`(`arming.rs`)는 그 예외를 받지 않는다(`unattended arming cannot accept a per-device exception`). 그래서 초안의 「관찰만 된다」는 정확히는 「사람이 장비마다 확인하지 않은 안전을 승인해야 무장되고, 무인 허가로는 무장되지 않는다」다. 무장 없이 되는 것은 관찰(`observe`)이다.
  2. **디버거 타입의 상태.** `debugger@1`의 쌍둥이(`packs/std/types/debugger.type.toml`)는 `disconnected`로 시작하고 `connect`·`halt`로 `halted`, `go`로 `running`, `reset`의 규칙으로 `halted`나 `running`, `disconnect`로 `disconnected`가 된다. 메모리는 주소마다 정수 하나인 표 `memory`이고 읽기는 `memory[addr] & mask`다. 쓰기 동작과 `reg` 읽기에는 쌍둥이 항목이 없다. 표는 비어서 시작한다: 쌍둥이가 메모리 값을 내려면 누가 그 표를 채워야 한다.
  3. **차례에 기대는 타입.** 공통 `declarations`는 타입의 선언 차례(`connect`, `disconnect`, `reset`, `halt`, `go`, `step`, …)로 부르고 안전 벡터의 준비는 안전 동작 밖의 모든 동작을 부른다(`runner/calls.rs`, `runner/safety.rs`). all-stop 디버거는 실행 중의 `step`과 읽기를 장비에 닿기 전에 거부한다. 그래서 선언 차례로는 올바른 드라이버도 통과하지 못한다.
  4. **막힌 EOF의 줄.** 공통 막힘 벡터는 「쓰기를 낸 읽기」를 붙잡는다. 실행 중인 타깃의 `state` 읽기는 아무것도 쓰지 않는다. 그리고 응답 대응을 잃은 세션의 gdb 드라이버는 `disconnect` 안전 항목을 쓰지 않는다(`session.rs`의 `raw_write`).
  5. **기존 손 데이터의 묶임.** `conformance/debugger@1.vectors`는 `hbs_driver_t32`, `hbs_simhost`, `hbs_driver_gdb`의 시험이 파일 전체를 벡터 하나(`debugger_state`)로 읽는다. 그 파일에 줄을 더하면 세 시험이 깨진다.

## 결정

1. **RSP 팩은 가상 타깃 상대로 시험한다.** 실행 드라이버의 `[driver.test_peer]`가 `framing = { kind = "rsp" }`이면 그 표는 바이트 기술 파일이 아니라 RSP 가상 타깃의 선언이다(`hbs_bench.md` 36절). 표는 넷이다: 드라이버와 같은 `settings`·`target` 스키마, 세션이 드라이버에 주는 값 `[given]`, 상태 있는 타깃이 요구하는 호출 차례 `[order]`, 가상 타깃의 시작 상태 `[virtual_target]`. 템플릿과 `[sim]`은 없다. 이 프레이밍은 `debugger@1` 하나를 구현하는 실행 드라이버에서만 받는다. `hbs_bench::descriptor::FramingKind`에 갈래를 더하지 않는다: 기술 파일 드라이버가 RSP를 실행할 수 있는 것처럼 보이게 되고, 기술 파일의 모든 소비자(표준 드라이버, 계획의 타입 검사)가 쓸 수 없는 갈래를 다뤄야 한다.
2. **상대.** `hbs_link`의 적합성 상대에 RSP 가상 타깃을 더한다(`hbs_link.md`). 프레임, 합계, 확인 응답, 탈출, 인터럽트는 드라이버의 코덱을 부르지 않고 공개 규격 문서(GDB 설명서의 부록 「Remote Protocol」)로 따로 계산한다. 받는 패킷은 닫힌 목록이다: `?`, `c`, `s`, 인터럽트 바이트 0x03, `m`, `M`, `p`, `P`, `Z0`/`Z1`, `z0`/`z1`, `D`, `qSupported`, 선언한 reset 서버의 `qRcmd` 고정 명령. 목록 밖은 규격의 빈 답(지원 안 함)과 단계 노트 하나다. 상대는 코드를 실행하지 않는다: `s`는 곧바로 멈추고 `c`는 인터럽트가 올 때까지 돈다. 상한은 코드 상수다.
3. **독립성.** 가상 타깃의 시작 상태 하나를 상대와 독립 쌍둥이 양쪽에 주고 계산은 따로 한다(기존 원칙). 쌍둥이의 `memory` 표는 호스트가 가상 타깃의 메모리 구간에서 지은 값으로 채운다(`conformance.md`). 이름 붙은 한계 셋을 더한다: **L-CONF-RSP-PEER**(상대와 드라이버가 같은 규격 문서의 같은 읽기에서 나왔다. 실제 서버의 방언, 확장 패킷, 확인 응답 없는 방식은 보지 못한다), **L-CONF-RSP-RESET**(선언한 서버 하나의 고정 reset 명령만 본다. 그 명령의 뜻도 같은 공개 문서의 같은 읽기다), **L-CONF-RSP-RUN**(가상 타깃은 코드를 실행하지 않는다. 중단점에 닿은 정지, 단계의 PC 이동, 프로그램이 바꾸는 메모리는 보지 못한다). 뒤에 더함(REV-DBG-N 수정 회차 1, 검토의 「계약의 문제」): **L-CONF-RSP-WRITE**(쓰기, 중단점, `step`, `wait_halt`, `reg`는 쌍둥이 항목이 없어 독립 견줌이 없고 「형식만 본다」 노트를 남긴다. 쓰기의 바이트를 잡는 손 바이트 벡터는 템플릿 드라이버 id에만 붙는다), **L-CONF-RSP-SAFEWAIT**(터널 세션의 안전 항목은 가상 타깃의 답을 많아야 2 s 기다려 적합성이 TCP 길과 다른 기한으로 돈다. EOF 뒤에는 어느 길에서도 답을 확인할 수 없고 명시 안전화의 답은 곧바로 오므로 판정은 바뀌지 않는다). 둘 다 통과를 `자기 시뮬레이션과 일치`보다 올리지 않는다(`conformance.md`).
4. **차례는 팩이 선언한다.** 상태 있는 타깃에서 `declarations`는 `[order].declarations`의 차례로 동작을 부르고(타입의 모든 동작이 한 번 이상), 안전 벡터의 준비는 위치마다 `[order].prime.<위치>`다. 이름에서 차례를 짓지 않는다. 선언 차례가 타입의 동작을 덮지 않거나 모르는 이름이면 binding 진단이다.
5. **RSP의 안전·EOF.** 위치마다의 기대(쓰는 바이트, 가상 타깃의 끝 상태, 쌍둥이의 낱말)는 `conformance.md`의 표와 손 기준 `fixtures/s14/debugger/rsp-safety.cases`다. 막힌 호출은 타입이 `timing = "blocks"`로 선언한 첫 제공 동작(`wait_halt`)이다. gdb 드라이버는 질의의 답을 잃어 응답 대응이 없는 세션에서도, 그 질의 전에 확인한 상태가 정지였으면 `disconnect` 안전 항목의 `$D#44`를 쓴다(`hbs_driver_gdb.md`). 그 질의는 타깃 상태를 바꾸지 않고, 스텁은 패킷을 차례로 처리한다. 이것이 없으면 `disconnect` 위치의 막힌 EOF를 올바른 드라이버도 입증하지 못한다.
6. **드라이버의 길.** gdb 드라이버는 적합성 세션의 터널 주소(`tunnel:conformance`)를 받으면 TCP 대신 어댑터의 터널 바이트 통로로 RSP 세션을 연다. 제품 실행 경로(TCP, `transports = ["tcp"]`)는 바뀌지 않는다. 터널 주소는 적합성 러너만 짓는다(공개 생성자 없음, `hbs_link.md` 1절).
7. **TRACE32는 상대 없이 관찰만(소유자 답 Q4).** T32 템플릿에는 `test_peer`가 없고 그대로다. 대역 DLL을 제품에 싣지 않는다(`hbs_driver_t32.md`: 바이너리를 배포하지 않는다). HB-27의 다른 문도 열지 않는다. `hbs pack test`는 상대 없는 실행 드라이버를 지금처럼 아무것도 띄우지 않고 거부하고, 글이 그 결과를 말한다: 능력 수준은 `선언됨`이고 벤치에서 무장하려면 사람이 장비마다 확인하지 않은 안전을 승인해야 하며 무인 허가로는 무장되지 않는다(`hbs_cli.md`). 글은 드라이버 이름에서 까닭을 짓지 않는다. T32 템플릿의 머리 주석과 `hbs_driver_t32.md`가 까닭(벤더 DLL, 터널에 바이트 없음, 소유자 답)을 적는다.
8. **손 기준.** `fixtures/s14/debugger/`: RSP 팩의 손 매니페스트(`pack/`: 템플릿이 가질 꼴, 시험용 배치 `conformance-target.toml`), 가상 타깃의 교환과 거부(`rsp-peer.cases`), 템플릿 드라이버의 손 바이트 벡터(계약 꾸러미의 `rsp-bytes.vectors`. REV-DBG-N이 `conformance/debugger@1.vectors`의 둘째 벡터 `rsp_hand_bytes`로 옮겼다), 안전 기대(`rsp-safety.cases`), 틀린 드라이버를 잡는 재생 대화록(합계가 틀린 패킷, 정지 답 없이 정지 확인, EOF에서 정지 지령 빠짐, 잘린 답 뒤 재전송)과 규칙을 지키는 짝. 모두 지은 값이고 그렇게 표시한다.
9. **검증 수준.** 통과는 `자기 시뮬레이션과 일치`다. 실장비 검증 수준을 올리지 않는다. 템플릿은 여전히 `템플릿(미검증)`이다. 루프백 TCP를 `pack test`에 열지 않는다.

## 다른 길

- **기록된 대화를 상대로.** 손으로 쓴 `>`/`<` 바이트 줄을 차례로 답한다. 작지만 러너의 차례가 바뀔 때마다 깨지고, 붙잡은 답이 필요한 오류·EOF 사례를 다루지 못하며, 쌍둥이 비교가 적어 둔 답과의 비교가 되어 상태를 보지 못한다(`wrong_sim` 같은 결함을 못 잡는다). 손 바이트는 기대 줄로만 둔다(결정 8).
- **`FramingKind::Rsp`.** 초안의 꼴이다. 기술 파일 모델의 갈래가 되면 `hbs_driver_std`와 계획의 타입 검사가 쓸 수 없는 갈래를 받고, 기술 파일 드라이버가 RSP를 선언할 수 있게 된다. 별도 모델(결정 1)이 그 오용을 타입으로 막는다.
- **`[driver.test_peer.target]`에 시작 상태.** 초안의 꼴이다. 그 키는 이미 target 스키마이고 호스트가 드라이버의 것과 같은지 본다. 이름을 `virtual_target`으로 가른다. 초안의 `settings = { … }` 값도 같은 까닭으로 `[given].settings`다.
- **타입 이름에 분기한 차례.** 러너가 `debugger@1`을 알아보고 차례를 짓는다. 이름에서 뜻을 짓는 것이고(정직성 1) 다른 상태 있는 타입에 쓸 수 없다.
- **루프백 TCP 상대.** 세션이 주소를 받게 된다(HB-11). 하지 않는다.
- **TRACE32의 (나) 대역 DLL, (다) HB-27의 다른 문.** 소유자가 (가)를 골랐다(J161 Q4). (나)는 제품이 벤더 API를 흉내 내는 DLL을 배포하게 되고 통과의 뜻이 「우리가 읽은 API 문서와의 일치」에 그친다. (다)는 안전 규칙을 바꾸는 일이다.

## 결과

- 꾸러미 REV-DBG-N이 구현한다: `hbs_bench`의 RSP 상대 복호(`decode_rsp_peer`의 골격을 채우고 `not-in-this-stage`를 거둔다), `hbs_plan`의 binding 검사, `hbs_link`의 가상 타깃과 러너의 RSP 몫, `hbs_driver_gdb`의 터널 통로와 잃은 대응 뒤 `disconnect`, `hbs_cli`의 투영과 글, 템플릿 `rsp_debugger`의 `test_peer`와 시험용 배치, 손 바이트 벡터를 `conformance/debugger@1.vectors`로 옮기는 일(그 파일을 통째로 읽는 세 크레이트의 시험 포함), 템플릿 다이제스트 기준의 해시. 뒤에 더함: REV-DBG-N이 구현했다. 손 바이트 벡터는 이제 `conformance/debugger@1.vectors`의 둘째 벡터 `rsp_hand_bytes`이고 세 크레이트의 시험은 첫 벡터 `debugger_state`만 읽는다. 안전·프로토콜 크레이트이므로 별도 검토다(ADR 0026).
- 이 꾸러미는 계약, 골격, 손 기준만 둔다. 지금 `hbs pack test`의 동작은 바뀌지 않는다.
- 벤치에서 RSP 디버거의 `connect`·`halt`·`go`·`step`이 사람의 장비별 승인 없이 무장되려면 그 팩의 현재 다이제스트로 SafetyEof가 `자기 시뮬레이션과 일치`여야 한다. 실장비 검증은 여전히 소유자 확인 몫이다.
- TRACE32 팩은 벤치에서 사람의 장비별 승인 없이는 관찰을 넘지 못한다. 무인 허가로는 무장되지 않는다.
