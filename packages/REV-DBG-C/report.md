# REV-DBG-C 보고
- rev: 24 | package: REV-DBG-C | status: done
- branch: pkg/REV-DBG-C | commit: fda6c839d49b0d11c4ae51b55bb7d59f4d2b177c | gate: PASS

## 변경 요약
- **ADR 0068** `docs/adr/0068-debugger-conformance-peer.md`와 `docs/adr/README.md` 색인 줄. 내용:
  - RSP 팩의 적합성 상대는 가상 타깃이다.
  - TRACE32는 상대 없이 관찰만 한다(J161 Q4).
  - 이름 붙은 한계 셋: L-CONF-RSP-PEER, L-CONF-RSP-RESET, L-CONF-RSP-RUN.
  - 사실 확인 다섯과 다른 길을 적었다.
- **계약 문서.**
  - `conformance.md`: 끝 절 「RSP 가상 타깃 상대」를 더했다. 근거 문서, 실행 상태 셋, 받는 패킷의 닫힌 표, 정지 답 꼴, 거부 낱말과 두 언어 글, 목록 밖 패킷의 빈 답과 노트, 상한, 쌍둥이와의 견줌, 필수 집합을 덮는 법, SafetyEof 기대 표, 한계, TRACE32를 적었다. 34c 문단에 지시를 더했다.
    - 쌍둥이와의 견줌: 메모리는 Sim 입력으로 투영하고, `reg`는 형식만 보며, 상태 낱말의 대응을 적었다.
    - 필수 집합: `[given]`과 `[order]`, 오류 사례 `bad_checksum`과 `no_stop_reply`를 더했다.
  - `hbs_bench.md`: 36절(표면, 키 표, binding 검사, 손 기준)을 더했다. 32.6 진단 표에 `not-in-this-stage` 행, 34c 절에 지시를 더했다.
  - `hbs_link.md`: 요청을 둘 중 하나인 상대 선언으로 바꾸는 것, 상대의 자리, 붙잡기, 모델 관찰, 출처 철자 `pack conformance input`, 시험 초안을 적었다.
  - `hbs_driver_gdb.md`: 적합성 터널 바이트 통로와 「잃은 대응 뒤의 disconnect」 규칙을 적었다. 제품 TCP 경로는 그대로다.
  - `hbs_driver_t32.md`: 관찰만 유지하는 것과 HB-27이 실제로 어떻게 걸리는지를 적었다.
  - `hbs_cli.md`: 상대 복호를 고르는 법, 투영, 바뀐 거부 글(앞 글이 머리에 그대로 남아 기존 시험이 통과한다), REV-DBG-N 수용 기준을 적었다.
  - `docs/architecture/interfaces.md`: 3.11 표를 더했다.
- **골격.**
  - `hbs_bench::descriptor::rsp`에 타입을 두었다: `RspPeer`, `Given`, `GivenInput`, `CallOrder`, `VirtualTarget`, `MemoryBlock`, `VirtualRegister`, `VirtualBreakpoint`, `BreakpointKind`, `ResetServer`, 상수들.
  - `decode_rsp_peer`는 골격이다. 표 범위에 `not-in-this-stage` 하나를 내고 값이 없다.
  - `DescriptorKind::NotInThisStage`를 더했다.
  - 골격 시험은 `the_rsp_peer_decoder_is_a_skeleton`이다.
- **손 기준** `fixtures/s14/debugger/`. 모두 지은 값이고 그렇게 표시했다.
  - `pack/`: 손 매니페스트, `conformance-target.toml`, 빈 `target.toml`.
  - `peer-decode.cases`: 사례 24개.
  - `rsp-peer.cases`: 교환 72, 노트 2(탈출이 든 X 패킷 포함), 거부 7, 모델 관찰 3.
  - `rsp-bytes.vectors`: 템플릿 드라이버의 손 바이트 벡터. 바이트 줄 12개.
  - `rsp-safety.cases`: 벡터 4개 × 위치 2개.
  - 재생 대화록: 틀린 드라이버 넷(합계 틀림, 정지 답 없이 정지 확인, EOF에서 halt 빠짐, 잘린 답 뒤 재전송)과 규칙을 지키는 드라이버 둘.
  - `fixtures/README.md`에 s14 절을 더했다.
- **시험** `hbs_cli/src/packs/testing/tests.rs`(6개). 지금의 복호기로 손 데이터가 읽히는지 본다. 모든 RSP 프레임의 합계는 제품 코덱이 아니라 시험이 따로 계산해 견준다. 사례마다 바꿀 글이 정확히 한 번 있는지와 기대 진단 종류의 층도 본다.
- **T32 템플릿.** 머리 주석에 상대가 없는 까닭과 그 결과를 더했다(첫 줄은 그대로).

## 수용 기준별 근거
1. **계약 예가 판 필드 있는 손 fixture로 있다.** `hbs-rsp-peer-decode 1`, `hbs-rsp-peer-cases 1`, `hbs-rsp-safety-cases 1`, `hbs-vectors 1`, `hbs-transcript 1`, `# hbs-rsp-peer 1`, 배치 `version = 1`. `hbs_cli`의 `packs::testing::tests` 6개가 꼴과 합계를 본다.
2. **골격이 컴파일되고 기존 시험이 통과한다.** RSP 상대는 아직 `not-in-this-stage`로 거부되고, `hbs pack test`는 지금 그 표를 `word-unknown`으로 거부한다. 이 사실은 `conformance.md`, `hbs_bench.md` 36.1, `hbs_cli.md`에 적었다. 전체 시험은 gate의 tests 단계를 통과했다.
3. **핵심 gate PASS** (아래).

## 설계 결정과 이유
- **사실 확인: HB-27을 엔진이 강제하는 자리.**
  - `Session::check_arm`(`hbs_engine/src/session.rs`)은 SafetyEof가 SelfSimulated가 아닌 장비를, 무장 요청의 `approve_unverified_safety`에 그 장비가 있을 때만 받는다.
  - `check_unattended`(`arming.rs`)는 그 예외를 받지 않는다.
  - 그래서 초안의 「관찰만 된다」는 정확히는 「사람이 장비마다 승인해야 무장되고 무인 허가로는 무장되지 않는다」이다. ADR과 문서는 이 뜻으로 적었다.
- **초안과 다른 점 1: `FramingKind::Rsp` 대신 별도 모델 `descriptor::rsp`.**
  - `hbs_driver_std`의 `frame.rs` `wrap`이 `FramingKind`를 빠짐없이 match한다. 범위 밖이라 갈래를 더하면 컴파일이 깨진다.
  - 설계로도 낫다. 기술 파일 드라이버가 RSP를 선언할 수 없게 타입이 막는다.
  - 호스트는 `framing.kind` 하나만 먼저 보고 복호기를 고른다.
- **초안과 다른 점 2: 키 이름.**
  - `[driver.test_peer.target]`은 이미 target 스키마이고, CLI가 드라이버의 것과 같은지 본다. 그래서 시작 상태는 `virtual_target`으로 갈랐다.
  - 초안의 `settings = {값}`도 같은 까닭으로 `[given].settings`로 옮겼다.
- **추가 1: `[given].inputs`.** `debugger@1`의 `reg.name`, `write_reg.name`(text)과 주소는 선택 규칙이나 수치 1로 지을 근거가 없다. 그래서 팩이 명시한 적합성 입력이 필요하다.
- **추가 2: `[order]`(declarations 차례, 위치별 prime).**
  - 공통 러너는 선언 차례(go 다음 step)로 부르고, 준비 단계에서는 안전 동작 밖의 모든 동작을 부른다.
  - all-stop 드라이버는 실행 중의 step과 읽기를 거부한다. 그래서 선언 차례로는 올바른 드라이버도 통과하지 못한다.
  - 이름에서 차례를 짓지 않으려고 팩이 선언하게 했다.
- **추가 3: 오류 사례 `bad_checksum`과 `no_stop_reply`.** 브리프의 「ACK만으로 정지 확인」을 잡는 사례다. 막힌 호출은 타입이 `timing = "blocks"`로 선언한 첫 동작이다. 실행 중 타깃의 `state`는 아무것도 쓰지 않기 때문이다.
- **추가 4: 잃은 대응 뒤의 disconnect (gdb 드라이버의 제품 동작이 바뀌는 계약 변경).**
  - 질의의 답을 잃어 응답 대응이 없는 세션에서도, 그 전에 마지막으로 확인한 상태가 halted면 `disconnect` 안전 항목은 `$D#44`를 쓴다.
  - 이것이 없으면 disconnect 위치의 `safe_eof_blocked`를 올바른 드라이버도 입증하지 못한다. 그러면 SafetyEof가 늘 `선언됨`에 머문다.
  - **별도 검토의 핵심 점검 대상이다.**
- **쌍둥이 메모리.**
  - `debugger@1` 쌍둥이의 메모리는 주소마다 정수 하나(`memory[addr] & mask`)이고 비어서 시작한다.
  - CLI가 Sim 입력의 `put` 모델로 채우게 했다. 값은 주소에서 시작하는 많아야 8바이트를 낮은 바이트부터 이은 정수다.
  - 그래서 가상 타깃은 낮은 바이트부터로 고정했다(`byte_order` 키 없음).
  - 쓰기와 `reg`는 쌍둥이 항목이 없어 견주지 않는다. 쓰기는 상대의 답과 손 바이트로 보고, `reg`는 형식만 본다.
- **추가 5: 이름 붙은 한계 셋째 L-CONF-RSP-RUN.** 가상 타깃은 코드를 실행하지 않는다.
- **추가 6: 손 바이트 벡터를 `conformance/debugger@1.vectors`가 아니라 fixtures에 둠 (브리프와 다른 점).** `hbs_driver_t32`, `hbs_simhost`, `hbs_driver_gdb`의 시험이 그 파일 전체를 벡터 하나로 strip_prefix/strip_suffix 한다. 그 가운데 둘(t32, simhost)은 범위 밖이다. 그래서 이 파일은 고치지 않았고 `templates.digests`도 바뀌지 않았다.
- **템플릿 `rsp_debugger`는 그대로다.** 지금 `test_peer`를 실으면 pack test가 `word-unknown`으로 다르게 실패하고 템플릿 시험에도 영향이 간다. 템플릿에 실을 꼴은 손 팩에 두었다.
- **합계 계산.** 프레임 합계는 scratch PowerShell 도구(바이트를 256으로 나눈 나머지 합)로 셌다. 기존 `rsp.lines`의 세 프레임과 일치하는 것을 손으로 대조했다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1853 file(s) from 38 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 625 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 브리프와 다른 점:
  - 손 바이트 벡터의 자리가 fixtures다(위 추가 6).
  - 프레이밍은 `FramingKind`의 갈래가 아니라 별도 모델이다.
  - 키 이름은 `virtual_target`, `given`, `order`다.
- 범위 밖이라 고치지 않은 문서:
  - `docs/architecture/code-map/pure.md`: `hbs_bench`의 `descriptor/rsp.rs`.
  - `code-map/app.md` 또는 해당 지도: `hbs_cli`의 `packs/testing/tests.rs`.
  - 설명서 「디버거 팩」, `functional-spec.md`. 동작이 아직 바뀌지 않았으므로 REV-DBG-N에서 하는 것이 맞다.
- 대화록의 요청 줄(`device.open`의 settings 철자 같은 것)은 문서다. FX-CONF와 같다.
- 쌍둥이 재생 대화록과 쌍둥이 메모리 투영의 손 기준은 러너 요청에 기대므로 REV-DBG-N 몫으로 두었다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
- **REV-DBG-N 범위.** 위의 경로들에 더해 다음이 필요하다.
  - `crates/hbs_plan/**`: binding 검사.
  - `crates/hbs_driver_t32/tests/native/**`, `crates/hbs_simhost/tests/twins/**`, `crates/hbs_driver_gdb/tests/**`: `debugger@1.vectors`를 통째로 읽는 시험.
  - `conformance/debugger@1.vectors`, `fixtures/s4/transport/templates.digests`: 해시. 판은 그대로 둔다. 앞에도 해시만 바꾼 선례가 있다.
  - `fixtures/s14/debugger/**`: 쌍둥이 재생 대화록과 투영 기준. `fixtures/README.md` 규칙 3 때문에 명시가 필요하다.
  - `templates/rsp_debugger/**`, `crates/hbs_cli/src/packs/**`, `crates/hbs_link/**`, `crates/hbs_driver_gdb/**`, 문서 `code-map`과 설명서 「디버거 팩」.
- **REV-DBG-N 수용 기준 초안.** 초안 7절에 맞췄다.
  1. `decode_rsp_peer`와 binding 검사가 `peer-decode.cases` 24개를 종류·층·자리까지 그대로 낸다. `DescriptorKind::NotInThisStage`를 거둔다.
  2. 상대가 `rsp-peer.cases`를 줄마다 그대로 낸다(교환, 노트, 거부 낱말과 글, 모델 관찰).
  3. 템플릿 `rsp_debugger`(앱 폴더 꼴로 지은 `hbs-driver-gdb.exe`)에 대고 `hbs pack test`가 Base와 SafetyEof를 `자기 시뮬레이션과 일치`로 낸다. 손 바이트 벡터 `rsp_hand_bytes`도 포함한다. 실제 포트와 루프백은 열지 않는다.
  4. 재생 대화록의 틀린 드라이버 넷(합계 틀림, 정지 답 없이 정지, EOF에서 halt 빠짐, 잘린 답 뒤 재전송)이 각자의 글로 실패한다. 지키는 둘은 노트와 함께 통과한다.
  5. 상대의 상태(메모리)를 틀리게 선언한 사본이 쌍둥이 견줌에서 실패한다(`wrong_sim` 꼴).
  6. `rsp-safety.cases` 8줄의 바이트와 끝 상태가 맞는다. 잃은 대응 뒤의 disconnect `$D#44`가 있고, 정지를 확인하지 못한 세션에서는 D를 쓰지 않는다.
  7. `test_peer` 없는 실행 드라이버와 T32 템플릿은 새 거부 글로 거부된다. 종료 2, 기록 없음, 수준 `선언됨`.
  8. 제품 TCP 경로의 기존 gdb 시험이 그대로 통과한다.
- **별도 검토가 볼 곳.**
  1. `hbs_driver_gdb`의 잃은 대응 뒤 `disconnect`(안전 동작 변경), 그리고 터널 주소가 제품 경로에서 지어질 수 없음.
  2. `hbs_link` 가상 타깃의 독립성: 드라이버 코덱과 `hbs_files::debugger_layout`을 부르지 않는지.
  3. 붙잡은 답에서만 잘못된 답을 짓는지, 재송신 판정.
  4. EOF 뒤 모델 관찰이 일지 밖인지, 바이트 기대를 상대가 RSP 규칙으로 짓는지.
  5. `[given]` 값이 선택 규칙보다 먼저인데 장비 기본값으로 새지 않는지.
  6. 쌍둥이 메모리 투영이 가상 타깃 선언과 같은 값을 독립적으로 넣는지.
  7. 거부 글이 이름에서 까닭을 짓지 않는지.

REPORT REV-DBG-C fda6c839d49b0d11c4ae51b55bb7d59f4d2b177c gate=PASS
