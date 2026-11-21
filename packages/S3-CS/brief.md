# S3-CS std 팩 개정과 관문 규칙(계약 변경, 구현 포함. 기준 바이트를 바꾸는 몫)
- package: S3-CS | 단계: 3 | 차선: N(계약 변경. G 파일을 함께 고치므로 gpui worktree에서 돈다)

## 문제

3단계 안전 관문의 항목 가운데 팩 데이터와 데이터 크레이트가 져야 하는 몫이 없다(설계 16장 3.6절, req 4장 ACC-3.18~ACC-3.30, N 계획 9절 관문 표의 1, 3, 4, 8, 9, 11행).

- **I3(safety-1).** "역할에서 안전 동작의 효과가 `de_energize`이고 매개변수가 없다"는 규칙이 없다. std `debugger@1`의 안전 위치 `halt`, `disconnect`는 효과 `stimulate`라서 그 규칙에 걸린다(부록 1 F-4). 엔진은 필수 매개변수가 있는 안전 동작만 `Unsupported { cause: SafeVerbParams }`로 거부한다(`hbs_engine.md` 3절).
- **I1.** 상태 쌍에 들지 않는 `energize` 동작(std `debugger.power_on`)이 켠 것을 놓는 동작의 선언이 없다(F-6, 설계 3장).
- **I9.** `destructive` 동작의 `address` 인자에 쓰기 너비가 없다(`write8`~`write64`, F-6).
- **I8.** 이미지 판독은 ELF도 Intel HEX도 아닌 바이트를 `base`만 있으면 원시 이진으로 읽는다(`hbs_files.md` 22절). 깨진 ELF가 이진으로 읽힐 수 있다.
- **I11.** `supply@1`의 `clear_trip`에 `requires_fresh`가 없다(F-5).
- **I4.** 제품 자리의 std 팩을 확인하는 길이 없어 std는 언제나 `ProductUnverified`다(`hbs_catalog.md` 23.3절).

그리고:

- **묶음 B 한계 7.** `start … arg=v`의 인자는 보내지 않는다. 사용자 팩을 읽기 전에 `Engine::new`가 인자를 단 `start`를 거부해야 한다(`hbs_wire.md` 14.1절의 7, `hbs_engine.md` 16.26절의 3, S2-C 결정 57절의 3).
- **사용자 팩 자리.** 2단계는 그 자리를 읽지 않는다(`PlaceNotRead { User }`, `hbs_files.md` 19, 29.1, 30절). 3단계는 프로젝트가 고정한 팩만 고려해 읽는다(ADR 0032 H, 설계 4장 "위치"). 팩 자리 안의 링크한 폴더는 지금 말없이 넘어간다(S2-C 결정 55절의 2, `hbs_files.md` 19절).

이 바뀜은 std 팩의 바이트, std의 상태, 기록 머리의 사용자 자리 항목을 바꾸므로 그것을 담은 1·2단계 기준(기록, 대화록, 다이제스트)이 거짓이 된다. 그래서 데이터, 코드, 기준을 한 꾸러미에서 함께 바꾸고 기준을 제자리에서 한 번 다시 낸다(N 계획 T-6 (i), ADR 0032 S). 3단계의 모든 손 기준, S3-CX, G 행 a1·b2와 물결 S3-GW1·S3-G5a가 이 꾸러미 뒤의 바이트를 기다린다.

## 목표

N 계획 7.2절의 세 행이 이 가지에 있다. 행마다 커밋 하나이고 차례는 CS-a, CS-b, CS-c다. 세 행은 한 번에 병합된다. CS-a의 규칙은 개정 전 std를 거부하므로 핵심 gate는 마지막 행의 커밋에서 통과한다.

- **CS-a 규칙과 키**(부록 1 1.7절, N 계획 4절의 "계약 변경 S3-CS").
  1. 안전 동작의 규칙(OD-10, ADR 0032 F): `hbs_catalog`의 함수 하나이고 복호기와 `Engine::new`가 같은 것을 부른다(T-7). 2단계의 `SafeVerbParams` 거부를 이 규칙이 대신한다(N 계획 9절 둘째 표의 4행). 파생 읽기의 `DerivedReading`은 그대로다(OD-27).
  2. 놓는 동작(OD-11, ADR 0032 G): 상태 쌍에 들지 않는 `energize` 동작은 같은 그룹의 `de_energize` 동작을 놓는 동작으로 선언해야 받는다. 규칙은 팩 자리에서 타입을 받아들이는 레지스트리의 검사에 있고 복호기에 있지 않다(판정 4절의 3).
  3. 쓰기 너비(OD-33 (a)): `address` 인자를 쓰는 `destructive` 동작의 고정 너비 선언 키.
  4. 이미지 형식(OD-34 (a), 설계 7장 "가드와 한계"): 원시 이진은 프로필의 `[image]`가 이진을 선언하고 `base`를 줄 때만 읽는다. 선언이 없으면 ELF와 Intel HEX를 내용으로 알아보고, 둘 다 아니면 거부한다(이유 `format_unknown`). 선언과 내용이 어긋나면 거부한다. 이 꾸러미의 몫은 `hbs_files`의 규칙과 `hbs_cli` 적재(`hbs_cli.md` 20.4절의 A9)의 채택이다. `[image]`의 선언 키는 S3-CB의 것이다(판정 4절의 4).
  5. 인자를 단 `start`의 거부(N 계획 2절 11행): `Engine::new`의 거부 하나, `UnsupportedCause`의 새 갈래, 그 글.
- **CS-b std 개정, std 확인, 사용자 팩 자리**(부록 1 1.7절 CS-b).
  1. std 팩 개정(N 계획 5.1절의 `packs\std\**` 행): 판 `0.3.0`, `clear_trip`의 `requires_fresh = ["setpoint"]`, 디버거 `halt`·`disconnect`의 `{ toward_safe = "de_energize", otherwise = "stimulate" }`, `power_on`의 놓는 동작 `power_off`, `write8`~`write64`의 너비. 라이선스는 자리표시 `LicenseRef-hbstudio` 그대로다(판정 2절의 4, ADR 0032 S).
  2. std 확인(OD-36 (a)): `hbs_files`의 코드 상수인 제품 팩 기대 표(id, 판, 다이제스트)와 그것으로 상태를 정하는 함수 하나. 명령줄과 앱이 같은 것을 부른다(HB-20, views R-8). 같으면 `Product`, 아니면 `ProductUnverified`다.
  3. 사용자 팩 자리(OD-12 (a), ADR 0032 H): `hbs_files`의 앱 자리가 `<로컬>\hbstudio\packs\`를 주고, 발견이 `<id>\<version>\` 두 층을 읽고, 프로젝트가 `[pack]`으로 고정한 팩만 레지스트리에 든다. 고정하지 않은 사용자 팩과 링크한 팩 폴더는 레지스트리 문제로 보인다. `PlaceNotRead { User }`가 없어진다. `hbs_cli`의 적재가 그 자리를 읽는다. 신뢰 상태는 지금처럼 부르는 쪽이 `states`로 준다(`hbs_files.md` 29.1절).
  4. G 쪽 맞춤(OD-84의 (i)과 (iii), 판정 4절의 5): Step 0이 적은 G 파일만 이름으로 맞춘다.
- **CS-c 재발행과 README**(T-6 (i), T-11): Step 0 2.1절의 1·2단계 기준 37개를 제자리에서 다시 내고, 같은 값을 담은 N 코드와 문서를 맞추고, `fixtures/README.md`에 2단계 절의 재발행 주와 3단계 절의 머리, 모든 소절의 머리를 쓴다.

## 필독

- `D:\hbstudio-wt\coord\packages\S3-C\plan.md`: 0.2절(W-1, W-3, W-7), 0.4절의 T-2, T-5, T-6, T-7, T-9, T-11, T-12, T-14, 2절의 6, 11, 19, 26, 29, 31행, 3.1절의 "사용자 팩 자리", "신뢰 상태", "제품 팩 확인" 행, 3.2절의 "안전 동작의 규칙", "놓는 동작" 행, 4절의 "계약 변경 S3-CS", 5.1절(`packs\std\**`, 재발행 대상, `fixtures\README.md`의 3단계 절), 5.3절 끝의 "남는 기계 의존", 7.2절의 S3-CS 행과 범위 요지, 9절의 S3-CS 행, 10절의 OD-10, 11, 12, 27, 33, 34, 36, 37, 84, 11절의 L-4.
- 부록 1 `D:\hbstudio-wt\coord\packages\S3-C\part-engine.md`: 0.2절의 F-4~F-7과 F-12, 0.3절의 X-5와 X-6, 1.2.3절의 22·23, 1.7절, 3.3절, 4절의 S3-CS(그 4와 6은 S3-CB로 갔다). 부록 3 `part-adapter.md` 1.7절의 "링크한 팩 폴더"와 X-6.
- `D:\hbstudio-wt\coord\packages\S3-C\step0.md`: 1.1절의 F-12와 차이 2, 1.2절의 V-h·V-i와 차이 4, 1.3절의 C4와 C5, 2.1, 2.2, 2.6, 2.7, 2.8절, 3.6절, 4절의 S3-CS. 계획과 Step 0이 다르면 Step 0이 맞다.
- `D:\hbstudio-wt\coord\packages\S3-C\decisions.md`: 1절, 2절의 4, 4절의 1, 3, 4, 5, 6, 12, 13.
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md`: 55절의 2(링크한 팩 폴더), 57절의 3(인자를 단 `start`).
- `docs/adr/0032-stage-3-contract-decisions.md`의 F, G, H, S, U(N OD-34 행)와 "결과". ADR 0028 B, ADR 0030 결정 3.
- 설계 3장(`debugger@1` 행, 안전 동작의 규칙, 놓는 동작), 4장 "위치", 7장 "가드와 한계"의 이미지 문장과 놓는 동작.
- 계약 문서: `hbs_catalog.md` 16, 17, 23절, `hbs_files.md` 19, 20, 22, 29, 30절, `hbs_engine.md` 3절(`Unsupported`)과 16.26절, `hbs_cli.md` 4절, 8.4절, 20.4절의 A9, 20.9절, 20.15절, `hbs_record.md` 16.5~16.6절, `hbs_wire.md` 14.1절과 20절, `demo-pack.md`, `fixtures/README.md` 전체. G: `hbs_workspace.md`의 레지스트리 층과 팩의 표시, `hbs_view_source.md`의 `pack_note_text` 줄. `docs/spec/ux.md` 3절.
- `docs/architecture/quality-rules.md`의 FB-2, FB-8, TS-1, TS-5, TS-16, FX-2, FX-3, HB-13, HB-15, HB-20. `tools/README.md`의 fixture 경로 규칙.

## 계약과 접점

- **성격.** 병합된 계약 23, 24, 26(`hbs_files`, `hbs_catalog`, std 팩)을 바꾸고 계약 29d(`Engine::new`의 거부 한 자리)와 계약 50(`hbs_cli`의 적재와 글)을 맞추며, 구현과 기준 재발행까지 하는 계약 변경 꾸러미다(S2-CX 전례). 문서도 이 꾸러미가 쓴다. 이 꾸러미가 더한 표면에는 `NotInThisStage`가 없다(구현 포함).
- **base에 있어야 하는 것.** S3-C0(비계), S3-D0과 ADR 0032의 승인, S3-CB(`[image]`의 형식 선언 키), 그리고 주도 세션이 `docs/spec/ux.md` 3절에 더한 확인된 제품 팩(`Product`)의 고정 문구(OD-84 (a)). 하나라도 없으면 그것에 기대는 몫(I8의 채택, G의 낱말 맞춤)을 하지 않고 멈추고 보고한다.
- **기대는 그대로(T-6 (i), N 계획 L-4).** 1·2단계 시험의 기대값은 다이제스트, std 팩의 판·다이제스트·상태, 사용자 자리 항목과 그 줄 밖에서 바뀌지 않는다. 바뀌어야 하면 고치지 않고 발견으로 보고한다. 예외는 이 꾸러미가 바꾸는 규칙 자체를 고정한 시험(2단계의 `SafeVerbParams` 거부, 원시 이진의 옛 규칙, std 타입의 손 fixture)이고 시험마다 근거를 보고서에 적는다. 판 줄(기록의 `record`, `hbs-transcript 1 bundle B`, `hbs-digests 1` 등)은 오르지 않는다. 묶음 A·B의 메시지와 기록 줄의 꼴은 그대로이고 값만 바뀐다(T-9).
- **손으로 쓴다.** 다시 낸 기준과 다이제스트는 시험 대상 코드가 낸 것을 옮기지 않는다. 다이제스트는 두 독립 도구(`sha256sum`, `Get-FileHash -Algorithm SHA256`)로 따로 계산한다(TS-5, `fixtures/README.md` 규칙 2). 기대 표의 std 팩 다이제스트도 그렇다. Rust fixture는 손으로 지은 값이다.
- **철자.** 새 타입 키(놓는 동작, 쓰기 너비)의 철자는 계약 작성자가 정하고 이유를 `hbs_catalog.md`에 적는다(T-14, ADR 0032 F·G. 계획의 가칭은 `released_by`, `span`). 그 키는 `tools/policy/wire-fields.txt`와 겹치지 않는다(W-7).
- **규칙 하나(T-7).** 안전 동작의 규칙과 제품 팩 확인은 함수 하나씩이고 두 길이 같은 것을 부른다. 두 번째 구현을 두지 않는다.
- **바깥 팩 증명(T-12).** 제품 소스와 `packs/`는 `demo` 팩의 이름을 적지 않는다.
- **장비와 자리.** 시험은 COM, HID, 벤더 DLL, 네트워크를 열지 않는다. 이 꾸러미는 TCP를 쓰지 않는다(N 계획 L-4의 허용 목록 밖). 시험은 이 PC의 `%LOCALAPPDATA%\hbstudio\` 아래에 쓰지 않는다. 자리를 다루는 라이브러리 수준 시험은 자리를 값으로 받고, 스크래치 자리는 이 worktree의 `target\` 아래(이름에 한글과 공백)다. 사용자 자리를 고르는 선택, 환경 변수 읽기, 설정, 대체 자리는 없다(T-5, ADR 0028 B, `hbs_files.md` 30절).
- **남는 기계 의존**(N 계획 5.3절 끝의 (2), ADR 0032 H). 실제 `hbs.exe`를 띄우는 프로세스 시험은 이 PC의 사용자 팩 자리를 읽는다. gate를 도는 PC에는 `%LOCALAPPDATA%\hbstudio\`가 없다(Step 0 3.6절). 그 자리에 팩이 있는 PC에서 그 시험은 숨기거나 거르지 않고 실패하고, 실패 글이 원인 자리(`%LOCALAPPDATA%\hbstudio\packs`)를 이름으로 든다. 이 PC의 실제 경로를 시험 글이나 단언에 넣지 않는다.
- **곁의 꾸러미.** 같은 때 S3-CB가 `crates/hbs_bench/**`와 `hbs_bench.md`를 가진다. 이 꾸러미는 `hbs_bench`를 고치지 않고 시험만 돌린다.
- **뒤의 꾸러미가 고칠 파일.** `crates/hbs_cli/src/text.rs`(S3-C2a r1, S3-C1b e), `src/link.rs`(S3-C1 b), `src/session.rs`(S3-C1b e), `crates/hbs_simhost/tests/support/mod.rs`(S3-C1 b), `crates/hbs_record`와 `crates/hbs_wire`(S3-C2a, S3-C2f), `crates/hbs_engine`(S3-C1b e, S3-N2). 이 파일들에서는 아래 목록이 적은 자리만 고친다.
- **모양 바뀜(W-3)의 사실**(Step 0과 이 지시가 읽은 것. 줄 번호는 `220a49f` 기준):
  - `UnsupportedCause`(`crates/hbs_engine/src/engine.rs:45-59`)와 `EngineError`는 `#[non_exhaustive]`가 아니다. 빠짐없는 `match`는 `crates/hbs_cli/src/text.rs:265-293`의 `engine()`(그 안 `:276-281`, 시험 `:803`, `:811`)이다. 엔진의 거부 두 자리는 `crates/hbs_engine/src/fit.rs:170-190`이고 시험은 `tests/stage_two/declarations.rs:254`, `tests/stage_two/streams.rs:1405`다.
  - `RegistryProblem`은 `#[non_exhaustive]`다. `PlaceProblem`과 `DiscoveryProblem`은 아니다(`crates/hbs_cli/src/load_text.rs`가 `PlaceProblem`을 가른다).
  - `PackPlaces`(`crates/hbs_files/src/discover.rs:23`)와 `AppPlaces`(`crates/hbs_files/src/places.rs:51`)는 `#[non_exhaustive]`가 아니다. 그 밖의 크레이트의 리터럴은 `crates/hbs_cli/src/loader.rs:463`, `crates/hbs_workspace/src/registry.rs:442-446`, `crates/hbs_workspace/src/folders.rs:97-102`(시험 모듈)다.
  - `image_segments`를 부르는 곳은 `crates/hbs_cli/src/loader.rs:1242`, 그 거절의 글은 `crates/hbs_cli/src/load_text.rs:220-234`다.
- **고칠 파일**(정확한 경로는 `scope.txt`. 목록 밖을 고쳐야 하면 멈추고 보고한다):
  - 규칙과 데이터 크레이트: `crates/hbs_catalog`, `crates/hbs_files`의 `src`(그 `src/fixtures/` 포함)와 `tests`.
  - std: `packs/std/**`. 바뀔 것으로 본 파일은 `pack.toml`, `types/supply.type.toml`, `types/debugger.type.toml`이다. `relay`, `console`, `can`, `raw` 타입 파일은 바이트 그대로여야 한다(Step 0 4절 S3-CS의 10).
  - 엔진: `crates/hbs_engine/src/fit.rs`, `src/engine.rs`(`UnsupportedCause`의 정의 자리), `tests/stage_two/declarations.rs`, `tests/stage_two/streams.rs`.
  - `hbs_cli`:
    - 엔진 오류의 글: `src/text.rs`(`engine()`의 이 꾸러미 갈래만).
    - 사용자 자리를 읽는 적재와 이미지 채택: `src/loader.rs`, 실행 파일 옆 자리를 짓는 `src/install.rs`, `src/main.rs`.
    - 사용자 자리 줄이 없어질 때 맞출 열넷(Step 0 2.1절): `src/load_text.rs`(282~283, 920~923, 1202~1205행), `src/loader_cases.rs`(191행 외 5곳), `src/run_inputs.rs`(266~292행), `tests/check/acceptance.rs`, `tests/check/calls.rs`, `tests/check/mod.rs`, `tests/load/mod.rs`, `tests/scenarios/peer.rs`, `tests/scenarios/real.rs`, `tests/streams/`의 `aborted.rs`, `example.rs`, `lost.rs`, `messages.rs`, `mod.rs`, `watermark.rs`.
    - 레지스트리를 거치는 손 타입(Step 0 2.7절, 판정 4절의 3): `src/reply.rs:548-558`, `src/session.rs:1249-1258`, `src/loader_cases.rs`(224, 828, 980, 1142, 1366, 1616행), `tests/check/calls.rs:345`.
    - 타입 집합 다이제스트 상수(Step 0 2.1절): `src/link.rs:1078`, `:1292`, `src/session.rs:1240`, `:1243`, `:1719`, `tests/scenarios/peer.rs:85`.
    - 시험 틀과 설치 자리를 짓는 시험: `tests/support/mod.rs`(위 기계 의존의 실패 글), `tests/install/mod.rs`, `tests/headers/mod.rs`.
  - `hbs_simhost`의 손 타입(Step 0 2.7절): `tests/support/mod.rs:213-217`, `tests/session/mod.rs:601`, `tests/reissues/mod.rs:20`.
  - 같은 기준을 담은 N 코드(Step 0 2.1절, 차이 4): `crates/hbs_record/src/fixtures/records_b.rs`(101~157, 254~257, 301~304행), `src/fixtures/stage2.rs`(59~65, 144~152행), `tests/stage_two_records/mod.rs`(185~206행), `crates/hbs_wire/tests/reissues/mod.rs`(15, 289~290, 844, 875~880행), `tests/stage_two_transcripts/data.rs`(40~75행), `tests/widened/mod.rs`(175, 183행. 다시 낸 기준을 읽을 때만 고친다).
  - **다시 낼 기준 37개**(Step 0 2.1절, 제자리에서):
    - `fixtures/s2/runs/`의 기록 15: `a_fail_current`, `a_fail_teardown`, `a_foreign_setpoint`, `a_limit_static`, `a_no_verdict`, `a_nothing`, `a_pass`, `a_peer_faults`, `a_sim_lost`, `pair`, `s1_boot`, `s2_flash`, `s3_cycle`, `stream_faults`, `suite`(`.run.jsonl`). 머리의 `registry`, `input_digest`, 타입 입력의 `in`, std 항목의 판·다이제스트·상태, 사용자 자리 항목이 바뀐다.
    - `fixtures/s2/demo/runs/demo_fan.run.jsonl`, `demo_fan_limit.run.jsonl`.
    - `fixtures/s2/transcripts/`의 대화록 15: `a_fail_current`, `a_fail_teardown`, `a_foreign_setpoint`, `a_no_verdict`, `a_pass`, `a_peer_faults`, `a_sim_faults`, `a_sim_lost`, `pair`, `s1_boot`, `s2_flash`, `s3_cycle`, `sim_streams`, `stream_faults`, `suite`(`.transcript`). `initialize`의 `manifest_sha256`만 바뀐다.
    - `fixtures/s2/demo/transcripts/demo_fan.transcript`.
    - `fixtures/s2/digests/registry.txt`(`pack std` 블록, `registry std`, `registry example`. `acme.relay8` 블록과 `run sample`은 그대로), `std.txt`(바뀐 파일의 줄), `runs.txt`(모든 `run` 블록과 `types ecu_a`, `rig_a`, `board_a`), `demo.txt`(`registry demo` 블록).
  - **그대로인 기준**(Step 0 2.1절): `fixtures/s1/**` 전부(1단계 기록 머리에는 `packs`가 없고 얼린 1단계 기준이다, `fixtures/README.md` 덧붙임 1과 5), `fixtures/s2/plans/*.plan`, `fixtures/s2/checks/**`, `errors/**`, `script/**`, `example/**`, `digests/example.txt`, `model.txt`, `scenarios.txt`, `tests.txt`, `runs/s3_cycle.trace.jsonl`, `runs/stream_faults_raw.lines`, 두 `variants.lines`.
  - **G 파일**(Step 0 2.2절, OD-84의 (i)과 (iii), 판정 4절의 5와 12):
    - (가) 실제 std를 읽는 시험. 고친다: `crates/hbs_workspace/tests/registry/places.rs`(106, 41, 126, 198행), `tests/derived/packs.rs`(13~16, 30~33, 38, 48행), `tests/analysis/complete.rs`(157~160, 177~180, 193행), `crates/hbs_view_source/tests/part2/completion.rs`(251~273행).
    - (다) `Product`의 낱말이 앱에 들 때만 고친다: `crates/hbs_view_source/src/strip.rs`(202~213행), `tests/surface/part2.rs`(164, 171행), `crates/hbs_workspace/src/derived.rs`(586행). base의 `ux.md` 3절 줄이 앱의 그 자리를 말할 때만이다.
    - (라) 같은 변경 때문에 고칠 수 있는 것(조건부): `crates/hbs_workspace/tests/registry/project_file.rs`(39, 126행), `tests/registry/rebuild.rs`(181행), `src/registry.rs`(33~36행의 주석, 442~446행의 `PackPlaces` 리터럴), `src/folders.rs`(97~102행의 시험 모듈. `AppPlaces`에 필드가 더해질 때).
    - (나) 손 값. 고치지 않는다(OD-84 (iii)): `crates/hbs_workspace/src/fixtures/analysis.rs`, `tests/fixture/contract27b.rs`, `tests/surface/contract27b/mod.rs`, `crates/hbs_view_source/tests/part2/strip.rs`, 그리고 `tests/surface/part2.rs`의 172, 181~185, 343행.
    - (마) 고치지 않고 녹색이어야 한다: `crates/hbs_workspace/tests/derived/toml.rs`(107~157행. 실제 std의 `supply.type.toml`, `pack.toml`과 `desk3.bench.toml`에 발견이 없다).
  - **문서**(판정 4절의 6, N 계획 7.2절): `hbs_catalog.md`, `hbs_files.md`(697~700행의 값 포함), `hbs_engine.md`(3절의 `Unsupported`와 44, 46, 144~145행, 16.26절의 3, 한계 7을 적은 표의 줄. 이 꾸러미의 문장만이고 뒤에 S3-C1b e가 쓴다), `hbs_cli.md`(455, 550, 991, 1045, 1130행, A9, 20.9절의 글 표), `hbs_record.md`(776~819, 871, 885행), `hbs_wire.md`(675~676, 793행), `demo-pack.md`(112, 114, 124, 127, 167, 192행), `hbs_workspace.md`와 `hbs_view_source.md`(G 맞춤이 바꾸는 문장만: 적재기의 `PackPlaces`, 팩 표시의 `Product`), `fixtures/README.md`.
  - **`fixtures/README.md`**(T-11): 2단계 절의 재발행 주(78~80행, 덧붙임 6 포함), 그리고 3단계(`fixtures/s3/`) 절의 머리와 소절 머리 아홉. 소절마다 "이 소절은 <행>이 쓴다"는 자리 줄 하나다: control과 transcripts(S3-C2f a4), runs(S3-C2f r2), gate(S3-C1b h), descriptors(S3-C3a d), conformance와 templates(S3-C3b e), demo와 user(S3-C3b f). 제품 데이터 자리 `templates\`, `conformance\`의 규칙 1 덧붙임은 S3-C3b e의 것이다.

## 범위 밖

- `hbs_bench`의 몫(주소의 꼴과 정규화, 장비 신원 상태, `settings`·`target` 검사, `intersect`의 `min_from`, `[image]`의 선언 키): S3-CB.
- 엔진이 이 선언을 쓰는 것(너비의 영역 점검, 놓는 동작으로 놓기와 안전 계획, 검사한 이미지 구간을 믿기, `clear_trip`의 무효화 뒤 시험, `ProductUnverified`의 무장 전 거부): S3-N2. 프로세스 시작 전 거부: S3-N4l.
- 신뢰 상태를 PC 단위 저장에서 읽어 `states`로 주는 일(S3-N6, G의 S3-GW2), `hbs pack list`와 그 글(S3-N6, S3-C2b b2).
- `hbs_workspace`가 사용자 자리를 읽는 것과 신뢰 상태(S3-GW2), 새 레지스트리 문제를 보이는 앱의 글(G 행 b1, b2).
- 데모 팩의 사용자 자리 fixture(`fixtures/s3/user/**`)와 고정하지 않은 사용자 팩의 데모 사례(S3-C3b f). `fixtures/README.md` 3단계 소절의 본문(그 행들).
- 엔진 실행 파일 자리, 기록 폴더 자리, `RunInputs`를 짓는 함수(S3-CX CX-d).
- 한계 4·8을 닫는 바이트(T-6 (ii), S3-C2f r2). 파생 읽기(OD-27).
- std 라이선스의 실제 값(소유자. 답이 오기 전에는 자리표시 그대로). 설계, ADR, `ux.md`의 글(주도 세션).

## 수용 기준

1. **안전 동작의 규칙(I3).** 역할에서 안전 동작의 효과가 `de_energize`가 아니거나 그 동작이 매개변수를 받는 타입 파일은 진단과 함께 레지스트리에 들지 않고, 손으로 지은 같은 타입을 받은 `Engine::new`도 거부한다. 사례 표의 타입마다 두 길의 답이 같다(한쪽이 거부하면 다른 쪽도 거부한다). 개정한 std 타입 여섯은 진단 없이 든다.
2. **놓는 동작(I1).** 상태 쌍에 들지 않는 `energize` 동작이 같은 그룹의 `de_energize` 동작을 놓는 동작으로 선언하지 않은 타입은 팩 자리에서 받아들일 때 진단과 함께 레지스트리에 들지 않는다. 선언한 타입은 그 짝을 레지스트리에서 읽을 수 있다. 복호기는 이 규칙으로 거부하지 않는다: 얼린 1단계 타입 `fixtures/s1/types/supply.type.toml`과 레지스트리를 거치지 않는 손 타입은 지금처럼 복호된다.
3. **쓰기 너비(I9).** `address` 인자를 쓰는 `destructive` 동작마다 그 타입이 선언한 쓰기 너비를 레지스트리에서 읽을 수 있고, 선언이 없으면 없음으로 읽힌다(기본값으로 채우지 않는다). std `write8`~`write64`는 너비를 선언한다.
4. **이미지 형식(I8).** 프로필의 `[image]`가 원시 이진을 선언하고 `base`를 준 이미지만 원시 이진으로 읽힌다. 선언이 없으면 ELF와 Intel HEX를 내용으로 알아보고, 둘 다 아니면 구간 없이 이유 `format_unknown`으로 거부한다. 선언한 형식과 내용이 어긋나면 거부한다. `hbs check`와 사전 점검이 그 거부를 이미지의 글로 보인다. 예제 이미지 `app.elf` 둘의 구간과 `s2_flash`의 기준은 그대로다.
5. **인자를 단 `start`.** 매개변수가 있는 스트림을 인자와 함께 `start`하는 계획을 받은 `Engine::new`는 엔진을 짓지 않고 `UnsupportedCause`의 새 갈래로 거부하고, `hbs_cli`가 그것을 `hbs_cli.md` 8.4절 꼴(`쓸 수 없음(<역할>.<멤버>: <까닭>)`)의 글로 보인다. 인자 없는 `start`와 2단계의 모든 스트림 시험은 그대로 통과한다.
6. **std 개정.** `packs/std/pack.toml`의 판이 `0.3.0`이고 `license`가 `LicenseRef-hbstudio` 그대로다. `clear_trip`이 `requires_fresh = ["setpoint"]`를 선언하고(I11), 디버거 `halt`·`disconnect`가 `{ toward_safe = "de_energize", otherwise = "stimulate" }`이고, `power_on`이 `power_off`를 놓는 동작으로 선언하고, `write8`~`write64`가 너비를 선언한다. 여섯 타입이 진단 없이 복호되고 그 값이 `hbs_catalog::fixtures`의 std 값(손으로 지은 값)과 같다. `relay`, `console`, `can`, `raw`의 바이트와 `std.txt`의 그 줄이 그대로다.
7. **std 확인(I4).** 제품 자리의 std 팩이 `hbs_files`의 기대 표(id, 판, 다이제스트)와 같으면 레지스트리가 그 팩에 `Product`(기록 철자 `product`)를 주고, 나열된 파일 하나의 바이트라도 다르거나 id나 판이 다르면 `ProductUnverified`다(스크래치에 둔 사본으로 시험한다). 표의 자기 시험이 표의 다이제스트를 손으로 계산한 `registry.txt`의 `pack std 0.3.0` 값과 견준다. `hbs_cli`의 기록 머리와 `hbs_workspace`의 레지스트리가 같은 std에 같은 상태를 보인다.
8. **사용자 팩 자리.** `app_places`가 사용자 팩 자리 `<로컬>\hbstudio\packs`를 준다(꼴만 시험하고 이 PC의 값을 단언하지 않는다). 값으로 준 사용자 자리에서 발견이 `<id>\<version>\` 두 층을 읽는다. 프로젝트가 `[pack]`으로 고정한 팩만 레지스트리에 든다: 고정 `=0.1.0`은 판 둘 가운데 그 판을 고르고, 고정하지 않은 사용자 팩은 레지스트리에 들지 않고 문제 하나로 보이며, 레지스트리 다이제스트는 고정하지 않은 사용자 팩이 있든 없든 같다. 같은 id가 다른 자리에 같은 바이트로 있으면 충돌이 아니고, 다른 바이트면 충돌이고 어느 쪽도 고르지 않는다(FB-8).
9. **링크한 팩 폴더.** 팩 자리 안의 링크한 폴더는 따라가지 않고 그 자리와 폴더 이름을 든 레지스트리 문제 하나로 보인다. 링크를 만들지 못한 시험이 말없이 통과하는 길이 없다(TS-1).
10. **`PlaceNotRead { User }`가 없다.** 2단계의 사용자 자리 줄(`hbs: 팩 자리 user: 쓸 수 없음(이 단계에서 읽지 않음)`)과 머리 항목 `{"place":"user","state":"not_read"}`이 1·2단계 기준과 시험에서 없어진다. 사용자 자리를 읽지 못한 경우의 답은 문서에 적힌 대로이고 말없이 빠지지 않는다(추측 금지의 4).
11. **재발행.** 위 목록의 37개 파일이 제자리에서 다시 나 있고, 보고서가 다이제스트를 계산한 명령을 적는다. 판 줄은 그대로다. `fixtures/s1/**`와 "그대로인 기준"의 파일은 한 바이트도 바뀌지 않는다.
12. **기대는 그대로.** 다시 낸 기준을 읽는 시험을 포함한 1·2단계의 모든 시험이 통과한다. 바뀐 기대는 다이제스트, std 팩의 판·다이제스트·상태(그리고 그 상태가 std 알림의 있고 없음을 바꾸는 G 시험), 사용자 자리 항목과 그 줄뿐이다. 그 밖은 "계약과 접점"의 예외이고 시험마다 근거가 보고서에 있다.
13. **G 쪽.** Step 0 2.2절 (가)의 시험이 실제 std를 `Product`로 읽고 통과한다. (나)의 손 fixture는 `ProductUnverified` 그대로다. (마)는 고치지 않고 통과한다. `Product`의 낱말은 base의 `ux.md` 3절 줄이 말하는 자리에만 보인다.
14. **문서.** 범위의 계약 문서가 바꾼 표면, 규칙, 고른 철자와 그 이유, 보장, 호출자가 가정하면 안 되는 것, 출처를 적고, 위 목록의 값을 다시 낸 값으로 맞춘다. `fixtures/README.md`에 2단계 절의 재발행 주와 3단계 절의 머리, 소절 머리 아홉이 있다.
15. **gate.** 핵심 gate가 통과한다(범위 파일의 `crate` 크레이트 포함). 주도 세션의 전체 gate가 gpui worktree에서 통과한다.

## 추측 금지

설계와 계약이 정하지 않은 것을 만나면 지어내지 않고 보고한다. 이 꾸러미에서 만날 것:

1. **키의 철자**(놓는 동작, 쓰기 너비). 작성자가 정하고 이유를 적는다. 계획의 가칭(`released_by`, `span`)과 다른 철자를 고르면 설계 3장의 가칭 문장을 고칠 글을 보고서에 적는다(설계는 주도 세션이 고친다).
2. **너비 선언이 없는 `destructive` 동작.** OD-33 (a)는 "그 동작은 거부된다(fail-closed)"이고 가드는 S3-N2의 것이다(부록 1 1.7절 끝). 레지스트리 쪽에서 무엇을 하는지 읽기가 둘로 갈리면 정하지 않고 보고한다.
3. **`clear_trip`의 "그 쌍둥이"**(부록 1 1.7절 CS-b의 1). 쌍둥이 쪽에 더할 것이 계약 글(`hbs_catalog.md` 16.9절 쌍둥이의 완전성 포함)로 정해지지 않으면 보고한다.
4. **사용자 자리 폴더가 없을 때와 자리를 얻지 못할 때**(known-folder 실패 같은 것). 무엇이 보이는지, `NotRead { User }`를 남기는지는 작성자가 정해 문서에 적는다(Step 0 4절 S3-CS의 9). 남긴 값이 기록 머리에 들면 그렇게 적는다(Step 0 2.6절). 다시 낸 기준은 이 PC처럼 폴더가 없는 PC의 답이다. 계획은 `PlaceNotRead { User }`가 없어진다고 적었다(부록 1 1.7절 CS-b의 3). 그것과 맞지 않는 답이 필요하면 보고한다.
5. **링크를 시험이 만드는 수단과 권한 조건**(개발자 모드, 관리자 권한). 확인하지 않았다(N 계획 L-10). `.cmd`·`.bat`과 셸 명령(`mklink` 같은 것)은 쓰지 않는다(AGENTS 4절). 만들지 못한 시험이 말없이 통과하는 길을 두지 않는다. 쓸 수 있는 수단이 없으면 보고한다.
6. **고정이 한 id의 판 둘 이상에 맞을 때**(`^0` 같은 요구). ADR 0032 H와 FB-8로 읽고 첫 일치나 가장 높은 판을 고르지 않는다. 그 밖의 고르기 규칙이 필요하면 보고한다.
7. **새 글**(링크한 폴더, 고정하지 않은 사용자 팩, `format_unknown`, 새 `UnsupportedCause`의 까닭). `hbs_cli.md`의 글 표에 고정 꼴(`쓸 수 없음(이유)`, 7.3절의 줄 꼴)로 설계의 낱말에서 새 뜻 없이 쓴다. `ux.md` 3절에 없는 상태 문구가 필요하면 짓지 않고 보고한다(T-14). 주도 세션이 수락할 때 글을 본다.
8. **S3-GW2 전의 앱.** 이 꾸러미 뒤 `hbs_workspace`가 사용자 자리를 읽기 전까지 앱이 그 사실을 무엇으로 보이는지(지금은 `PlaceNotRead { User }`가 말한다)는 계약에 없다. 지어내지 않고 보고한다.
9. **`Product`의 낱말.** base의 `ux.md` 3절에 그 줄이 없거나, 그 줄이 앱의 어느 자리에 보이는지 말하지 않으면 (다)의 G 파일을 고치지 않고 보고한다.
10. **범위 밖의 깨짐.** std 개정이나 규칙 때문에 목록에 없는 시험이나 fixture(다른 크레이트의 손 타입, `hbs_plan`, `hbs_sim`, `hbs_engine`의 다른 시험, G의 다른 시험)가 깨지면 고치지 않고 보고한다. `relay`, `console`, `can`, `raw`의 바이트가 바뀌어야 해도 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S3-CS\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- 보고서에 더 적을 것: 행마다의 커밋, 고친 파일을 크레이트마다, 기대를 바꾼 시험마다 근거(수용 12의 어느 칸이거나 어느 예외인지), 다이제스트를 계산한 명령(두 도구), 고른 철자와 그 이유, 링크 시험의 수단, 추측 금지에서 정하거나 남긴 것.
- 이 꾸러미에는 별도 검토가 하나 있다(`hbs_engine`, `hbs_cli`, `hbs_simhost`에 닿는 계약 변경, ADR 0026). 검토가 볼 초점: 안전 동작의 규칙과 제품 팩 확인이 함수 하나씩이고 두 길이 그것을 부른다. 너비, 형식, 고르기가 fail-closed이고 기본값이나 첫 일치가 없다. 다시 낸 기준과 다이제스트가 손 계산이고 기대가 수용 12 밖에서 바뀌지 않았다. 링크 시험이 말없이 통과하지 않는다. (나)의 G 손 fixture가 그대로다. 시험이 이 PC의 앱 데이터 자리에 쓰지 않는다.
- 핵심 gate 밖에 더 돌릴 검사는 없다. 전체 gate는 주도 세션이 돌린다.

## 주도 세션의 결정 (띄우기 전, 앞의 글보다 앞선다)

`D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 6절. 이 꾸러미에 닿는 것:

1. **차례.** S3-C0(`g1`)과 S3-CB(N)와 S3-N8(N)이 곁에 돈다. S3-CS(`g2`)는 S3-C0과 S3-CB가 병합된 뒤에 시작한다(I8의 `[image]` 선언 키를 S3-CS가 읽는다). 걸음 2의 S3-C1 b·d, S3-C2a, S3-C2f, S3-C1b의 base에는 S3-CS가 있다(같은 `hbs_cli`·`hbs_simhost`·`hbs_record`·`hbs_wire`·`hbs_engine` 파일의 다른 자리를 고친다).
3. **S3-CS.**
   - `Product`의 화면 낱말은 `제품 자리(확인됨)`이다(main `b1900cc`의 `ux.md` 3절). `pack list`와 원문 뷰의 진단 띠(`제품 자리(미검증)`이 보이던 자리)에 같은 꼴로 보이고 완성 항목에는 붙지 않는다. 그래서 Step 0 2.2절 (다)의 G 파일이 범위에 든다.
   - S3-CB가 더한 `[image]`의 형식 선언을 `hbs_files::image_segments`의 읽기 규칙(I8, OD-34 (a))과 `hbs_cli` 적재기(지금 `image.base`만 넘기는 자리, A9)에 잇는 것은 S3-CS의 몫이다.
   - 링크한 팩 폴더의 시험은 junction으로 만든다(관리자 권한이 필요 없다). 시험 코드가 worktree의 `target\` 아래에 Win32로 만든다. 만들 수 없으면 그 시험은 실패하고 보고한다(말없이 통과하지 않는다). 심볼릭 링크 사례는 만들 수 있을 때만이 아니라 아예 두지 않는다.
   - S3-GW2 전까지 앱은 사용자 팩 자리를 읽지 않는다. 앱이 그 사실을 보이는 길(지금의 `PlaceNotRead { User }`)은 앱의 길로 남긴다. 명령줄(`hbs_cli`)만 사용자 자리를 읽는다. 둘이 같은 갈래를 나눠 쓸 수 없으면 멈추고 보고한다.
   - I3 규칙이 다른 크레이트의 손 타입을 깨면 멈추고 보고한다(초안대로).
   - 더한 범위(`engine.rs`, `hbs_cli` 파일, `widened/mod.rs`, G 문서 둘, `crate hbstudio`)를 받는다.
