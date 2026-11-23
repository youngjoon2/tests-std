# S3-X-A2 검토 (렌즈 A2: 링크·어댑터·드라이버·전송과 명령줄의 벤치 길)
- reviewed_commit: 049ca48246511d3a2173a1f2e31beed73af690a7 | base: b0ba87854ef6f0a20b41498067fd3f1070df40d3 | verdict: 수정 필요

## 수행한 검증
- AGENTS.md(main과 같음), 판정 24~50절, 설계 4장과 7장 전체, 16장 3.2절 표(드라이버·팩·프로토콜 행). 보고의 S3-C3a b·c·d, N5a, N5d, N5b, N4l, C3b e, N5c, N6c, N6, 인계, S3-ON, 단계 마감 소절.
- 파일 단위로 끝까지 읽음: `hbs_transport`(lib, platform, tcp, windows_serial, serial), `hbs_driver_std`(main, io, worker, frame, action, driver, config, load, template, format), `hbs_link`(lib, hosting, worker, host 대부분, restart, reply의 열기, conformance의 peer_frame·judgment·calls 선언), `hbs_cli`(bench/{mod, target, connection, execute, drive, recovery}, stage_three, machine, packs/testing, main의 diff), `hbs_adapter`(safety, device, workers의 close, plans.closed, control_queue, ending 앞부분), `hbs_bench`(descriptor/decode/encoding, template/parser), templates 네 팩 전부, conformance 벡터 세 파일, 계약 hbs_link.md, hbs_driver_std.md, conformance.md, hbs_cli.md 22절.
- 시험: bench_run 다섯과 gate/rehearsal.rs의 구동 고리, transport의 contract·tcp 시험이 여는 것.
- grep: `SafetyGate` 제거 커밋이 a62bc3c5(S3-ON)뿐인지, 범위 안 `env::var`·`Command::new` 없음, `end_recorded`·`OrphanRecovery`·`open_effects`·`ClearCommError`·`survivors()`의 사용처, 시험의 바인드·연결 주소가 127.0.0.1뿐인지.
- cargo와 gate는 돌리지 않았다.

## 수용 기준 대조
- 장비 IO 기한·한도: TCP 연결·읽기·쓰기에 절대 기한. 시리얼 읽기는 COMMTIMEOUTS로 유한. 드라이버 응답은 10 ms 조각과 절대 기한, 응답 64 KiB 상한, 재송신 없음. 시리얼 CreateFile·SetCommState의 무기한은 이름 붙은 한계. 시리얼 오류 처리는 F8.
- 프레이밍: ASCII·SCPI 종결자, hex sum8·xor8, Modbus CRC(FFFF/A001/LE) 맞음. 벡터의 손 CRC `8c3a`·`cdca`·`fdca`는 공개 예와 같다. RTU 예외 길이와 국번·기능 코드도 검사.
- 받은 바이트(판정 44): 성공한 열기의 `received`는 맞다. 장비가 거부한 신원 질의에서는 원문을 잃는다(F10).
- 관문 전 거부: P-1 거부는 S3-ON 커밋만 거두었다. 켜는 환경 변수·설정·우회로 없음. fixtures 기능은 dev 의존에서만.
- 시험의 포트: 실제 COM·HID·DLL을 여는 시험 없음, TCP는 127.0.0.1뿐(위험 하나 F14).
- 프로세스: hbs_rpc만 띄움, argv와 절대 경로, 빈 환경(SystemRoot는 rpc가 더함), 셸·PATH 탐색 없음.
- 링크: `invoke(CheckedCall)`가 유일한 입구, ControlRequest에 invoke 없음. 링크 자체는 접속점마다 독립. 제품 벤치 고리는 한 접속점의 거부를 실행 전체의 오류로 만든다(F1, F2). kick 칸은 장비마다 접속점 하나라 넘치지 않는다.
- 적합성: 상대는 프레이밍과 CRC를 따로 구현, 템플릿 해석만 공유(L-CONF-PARSER로 이름 붙은 한계). 수준을 올리는 길은 `pack test`의 현재 digest 키 하나뿐이고 `session_evidence`는 정확한 키로만 SelfSimulated.
- `hbs safe`와 `probe`: 대체로 판정 43·46대로. 오류 길의 종료 코드는 F7. 탐침은 검증 수준을 바꾸지 않는다.
- private 값: EXAMPLE0001, 127.0.0.1, 192.0.2.x, COM99만.

## 결함
F1 [차단] `crates/hbs_cli/src/bench/execute.rs:178-212`(`drive::run`이 무엇을 돌려주든 201-210에서 모든 장비에 `device.close`), `crates/hbs_adapter/src/workers.rs:169-172`와 `plans.rs:104-109`(close가 안전화 없이 장치를 닫고 저장한 안전 계획을 지움). AGENTS 3절, 설계 7장 종료 경로("엔진 충돌 → 어댑터가 EOF를 보고 저장된 안전 계획을 실행", "기록을 쓸 수 없음 → 안전 순서").
   실패 방식: 통전 중인 벤치 실행에서 `drive()`가 `Err`로 끝나면(엔진 `handle`의 `unexpected` 오류, `safety_at`·`control`의 LinkError(F2), 요청 없는 응답 등) 엔진 사다리는 돌지 않는다. 이어서 execute가 열린 모든 장비에 `device.close`를 보내고, 어댑터는 그 장치를 안전 지령 없이 닫고 계획을 지운다. 그 뒤 `finish`의 EOF에는 실행할 계획이 없다. 채널은 통전된 채 남고 꼬리 없는 기록이 남는다. 기대: 사다리를 끝까지 돌거나, 장치를 닫지 않아 EOF가 저장 계획을 실행한다.

F2 [주요] `crates/hbs_cli/src/bench/drive.rs:332-335`(`safety_at(...).map_err(CliError::Link)?`), `134-149`(credit), `374-379`·`398-403`·`409-421`(subscribe·mark의 control), `405`, `491-493`. `hbs_link.md` 3절("살아 있는 Flow 칸의 QueueFull은 그 접속점 멈춤으로 사다리를 타며, Closed는 … 포트 상실로 보고한다. 두 경우 모두 안전화를 건너뛰지 않는다"), 설계 7장("장비 하나의 실패가 나머지를 막지 않는다").
   실패 방식: 한 어댑터의 송신 칸이 차거나 RPC 쓰기가 닫힌 상태에서 엔진이 그 접속점에 효과(kick, cancel, health, safe, store_plan, credit, subscribe)를 내면, 링크의 `refused()`는 `LinkEvent::Lost`를 큐에 넣은 뒤 `Err`를 돌려주고(host.rs `control`·`start_with_limit`), 벤치 고리는 그 `Err`를 실행 전체의 오류로 올리고 끝낸다. 다른 장비는 안전화·확인 읽기·끝 상태표를 받지 못하고 F1로 이어진다. 같은 파일 284-290의 invoke 실패는 `failed()`로 사다리에 넘기는데 이 자리들은 그렇지 않다. 기대: Lost가 엔진에 들어가 그 접속점만 사다리를 탄다.

F3 [주요] `crates/hbs_cli/tests/bench_run/mod.rs`(시험 다섯), `crates/hbs_cli/tests/gate/rehearsal.rs`. AGENTS 12절, ACC-3.13·G3~G5.
   실패 방식: S3-ON의 제품 벤치 고리(`bench/drive.rs`, `execute.rs`)를 거치는 시험은 장비 하나의 정상 실행 하나(`scratch_permit_runs_real_guard_and_reports_unconfirmed_readback`)뿐이다. G5 `a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles`, G4 crash, G3 control은 시험 안에 손으로 쓴 별도 고리(`host.safety_at(now, effect).unwrap()` 등)로 돈다. 그래서 F1·F2 같은 제품 고리의 변이를 어느 시험도 잡지 못한다. 관문 행이 증명한 성질이 실제 구동 고리에는 확인되지 않았다.

F4 [주요] `crates/hbs_driver_std/src/driver.rs:374-404`(`safe_item`), `worker.rs:396-402`, `345-370`, `463-467`. `hbs_wire.md` 160행("`device.safe`의 응답은 채널마다 그 계획의 동작을 보냈는지(`commanded`)만 말한다"), 정직성 2·5.
   실패 방식: 안전 동작의 바이트를 다 쓴 뒤 응답 대응을 잃음(tainted), 응답 기한 넘김, 응답 불일치, `*OPC?`가 1이 아님 가운데 하나가 생기면 `SafeItemOutcome::NotCommanded(io)`, 곧 commanded=false가 된다. 보낸 지령이 "보내지 않음"으로 기록되고 상세 글에만 "safe bytes sent"가 남는다. `hbs safe`는 이 채널을 확인 읽기가 맞아도 정산하지 않는다(recovery.rs 140행이 commanded를 요구). 기대: commanded=true, 확인 여부는 엔진이 읽기로 가린다.

F5 [주요] `crates/hbs_cli/src/machine.rs:247-345`(`OrphanRecovery`). 제품 코드에서 쓰는 곳이 없다(시험 두 곳만). `hbs_cli.md` 22.9("… ON이 벤치 세션 조립에서 사용한다"), 설계 7장 장비 소유.
   실패 방식: 앞 실행의 엔진이 죽고 어댑터가 살아 잠금을 쥐고 있으면 `hbs run --bench`와 `hbs safe`는 `MachineLocks::acquire`에서 "세션 X가 사용 중"으로만 끝난다. 기한이 지난 고아는 제품의 어느 길로도 끝나지 않는다. 벤치 실행의 시작이 `survivors()`를 읽지 않아 살아 있을 수 있는 채널과 끊긴 굽기의 "이미지 상태 알 수 없음"을 알리지 않는다(`hbs_machine_store.md` 100행. 그 문장이 4단계 앱만 뜻할 수도 있어 확신 중간).

F6 [주요] `crates/hbs_cli/src/bench/mod.rs:104-152`(probe), `execute.rs:129-151`(벤치 열기), `recovery.rs:343-370`. `crates/hbs_cli/src` 전체에 `open_effects` 참조가 없다. 설계 16장 3.2절 묶음 C 행("`open_effects`를 실장비 첫 연결 전에 보인다"), 설계 4장 수명주기 5.
   실패 방식: `open_effects = ["control_lines"]`인 modbus_relay나 `["bytes"]`인 scpi_supply 장비에서 `hbs probe`, `hbs run --bench`, `hbs safe`가 실제 포트를 열고 DTR/RTS를 바꾸거나 질의를 보내는데 그 전에 선언된 효과를 보이지 않는다. `hbs_cli.md`가 이 요구를 싣지 않았다(계약의 문제 3).

F7 [경미] `crates/hbs_cli/src/bench/recovery.rs:217-227`(`equipment_registry(...)?`). 판정 43.4·43.5, 설계 7장 27행.
   실패 방식: 벤치 주소에 맞는 통전 기록부 항목이 있는데 레지스트리 적재가 실패하면 종료 2이고 지령하지 못한 장비·채널 이름도 출력하지 않는다. 기대: 남은 채널 이름과 까닭, 종료 4.

F8 [경미] `crates/hbs_transport/src/serial.rs:134`(`abort_on_error: true`), `platform/windows_serial.rs:144`. ClearCommError를 부르는 곳이 없다. 설계 7장 안전 계획, 계약 32c.
   실패 방식: Win32의 fAbortOnError 정의대로라면 패리티·프레이밍 오류가 한 번 나면 그 핸들의 모든 ReadFile·WriteFile이 오류로 끝나 다시 열 때까지 EOF 안전 지령의 쓰기도 실패한다(실장비 미검증, 확신 중간).

F9 [경미] `crates/hbs_driver_std/src/driver.rs:287-291`, `crates/hbs_bench/src/descriptor/decode/basic.rs:190-199`. AGENTS 11절(상한은 코드 상수), 9절.
   실패 방식: 복호는 `channels.count`의 상한 없이 `first+count-1 ≤ u32::MAX`만 보고, 드라이버는 열 때마다 count개의 문자열을 할당하며 `first + count`를 넘침 검사 없이 더한다. count=10⁹이면 열기에서 메모리 고갈, first=4294967295·count=1이면 debug panic, release는 빈 채널.

F10 [경미] `crates/hbs_driver_std/src/driver.rs:259-261`. 정직성 2, 판정 44.
   실패 방식: 신원 질의의 답이 장비 거부(RTU 예외, `Outcome::Rejected`)이면 `received`=None인 오류를 만들어 실제로 읽은 바이트가 열기 결과와 탐침 출력에서 사라진다.

F11 [경미] `crates/hbs_driver_std/src/worker.rs:193-223`. `hbs_driver_std.md` 5절("안전 지령은 계속 시도").
   실패 방식: 제어 칸의 health 교환이 응답을 기다리는 동안 IO 작업자가 낸 안전 교환(EOF 안전화나 `device.safe`)이 같은 장치 작업자의 큐에 들어오면 바로 `rejected("another exchange is awaiting its reply")`가 되어 그 항목이 지령되지 않는다(health는 무장 전에만 부르므로 드묾).

F12 [경미] `templates/modbus_relay/relay.driver.toml:5`. 판정 34("기본값 없음"), `conformance.md` 6절.
   실패 방식: 실리는 템플릿 주석이 "slave/unit default 1"이라고 적어 없는 기본 국번을 말한다.

F13 [경미, 확신 낮음] `crates/hbs_driver_std/src/worker.rs:352-358`(동작 뒤 `*OPC?`를 따로 씀), `crates/hbs_transport/src/platform/tcp.rs`(TCP_NODELAY 없음).
   실패 방식: 실제 SCPI 장비에서 `:OUTP 0\n` 뒤의 `*OPC?\n`가 Nagle과 지연 ACK(약 200 ms) 때문에 늦게 나가 reply_timeout(250 ms) 안에 OPC 답이 못 와 안전 동작이 outcome_unknown이 될 수 있다. 루프백으로는 관찰되지 않는다.

F14 [경미] `crates/hbs_transport/tests/contract/mod.rs:214`, `238-258`. AGENTS 3절.
   실패 방식: 유효한 `serial:COM99`와 `tcp:192.0.2.1:1234`를 실제 `open`에 넘기고 거부는 검사 차례에만 기댄다. 기한 검사를 OS 열기 뒤로 옮기는 변이가 생기면 시험이 실제 COM99 열기와 바깥 주소 연결을 시도한다(지금은 열지 않는다).

## 계약의 문제
1. `conformance.md` 7절의 L-CONF-EOF-REPLY는 reply·OPC가 있는 안전 계획에서 어댑터 종료 71("안전 항목 미지령")을 SafetyEof 통과로 받는다. 이 규칙은 F4의 동작을 전제하고 `hbs_wire.md` 160행과 어긋난다. 묶음 C 동결 전에 정해야 한다.
2. `hbs_link.md` 3절은 QueueFull과 Closed에서 "사다리를 탄다"고 적는데 API(`control`·`safety_at`·`start`)는 Lost를 큐에 넣은 뒤 `Err`도 돌려준다. 호출자가 그 `Err`를 어떻게 다뤄야 하는지 계약이 말하지 않는다(F2의 원인).
3. 설계 16장 3.2절의 "`open_effects`를 실장비 첫 연결 전에 보인다"가 `hbs_cli.md`로 옮겨지지 않았다(F6).
4. `hbs_transport.md` 72행은 fAbortOnError=1을 고정하면서 ClearCommError의 길을 정하지 않았다(F8).
5. 링크는 safe_only 재시작 뒤 `SafeConfirm` 읽기 invoke를 허용하는데(`host.rs` invoke, `hbs_link.md` 2절) `hbs_adapter.md` 116행은 SafeOnly에서 invoke를 Rejected로 정해, 재시작한 장비의 확인 읽기는 늘 실패하고 "확인 불가"로 남는다.
6. 설계 4장은 "한 COM 포트는 한 프로세스만 연다 … 한 어댑터가 그 인스턴스들을 모두 맡는다"인데 CLI는 벤치 장비마다 어댑터를 띄운다(`bench/connection.rs:182-206`). 같은 포트에 국번이 다른 RTU 장비 둘이면 둘째 어댑터의 COM 열기가 실패해 실행이 거부된다(fail-closed). 장비를 접속점으로 묶는 규칙이 3단계 계약에 없다.

## 확인하지 못한 것
- cargo, gate, 시험을 실행하지 않았다.
- 엔진 내부(ladder.rs, session_run.rs)는 F2 촉발 조건에 필요한 만큼만. 같은 접속점에 ConnectionFailed가 두 번(Answer::Lost 뒤 LinkEvent::Lost) 들어올 때, 링크가 추적하는 안전 요청 중의 Outstanding 불일치가 엔진 `unexpected` 오류가 되는지, 무장 거부 뒤의 `refused && !emergency` 중단(`drive.rs:151`)이 롤백 중인 호출을 남기는지.
- 대충만 읽은 곳: `hbs_adapter`의 ending.rs 뒷부분, dispatch.rs, streams.rs, clock.rs, service.rs 본문, `hbs_bench`의 descriptor decode(basic, exchanges, simulation, limits), `hbs_link`의 conformance/runner의 opening·safety·streams와 peer.rs, peer_text.rs, `hbs_cli` packs의 trust, projection.
- 실장비에서만 드러나는 동작(시리얼 오류 상태, DTR/RTS 파형, Nagle, OPC·ACK 시간).
- F6이 3단계 CLI에 요구되는지, 4단계 벤치 설정 화면의 몫인지(16장 4.3의 795행)는 리드의 해석.

REVIEW S3-X-A2 049ca48 verdict=수정 필요
