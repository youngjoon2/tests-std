# hbstudio 기능 사양서

기능 조사의 기준은 main `20eff48`이며, 화면과 설정은 ADR 0053 적용 뒤의 구현을 반영했다. 두 번째 블랙박스 검토의 고침(BB2-FIX)과 남은 후속의 정리(FU3)가 바꾼 자리는 꾸러미 FU3-DOC이 main `7edf2ef`의 코드로 맞췄다. 세 번째 블랙박스 검토의 고침(BB3-FIX-OP, -UI, -FN, -TOOL, -REST)이 바꾼 자리는 꾸러미 BB3-FIX-DOC가 main `6756685e`의 코드로 맞췄다. 외부 패키지의 소스를 저장소에 담은 꾸러미 VENDOR가 바꾼 자리(FS-QLT-1, FS-QLT-2)는 꾸러미 VENDOR-DOC가 main `6288a539`로 맞췄다. UI/UX 리뷰(UXR)의 물결 1~3이 바꾸거나 더한 기능은 꾸러미 UXR-DOC2가 main `95315202`의 코드로, 물결 3의 끝(UXR-T2, UXR-T3)은 꾸러미 UXR-DOC3이 main `14f634db`의 코드로 맞췄다. 이 문서는 지금 트리에 구현된 기능을 기능마다 한 자리에 모은 지도다. 규범이 아니다. 규범은 [요구](requirements.md), [설계](../design/README.md), [화면 기준](ux.md), 계약 문서(`docs/interfaces/`)이고, 이 문서와 그것들이 다르면 규범이 맞다.

## 0. 읽는 법

- **무엇이 들었나.** 1절은 구현된 기능을 영역마다 모았다. 2절은 요구, 설명서, 코드가 서로 다른 곳이다. 3절은 명령줄, 파일 형식, 설정, 화면의 참조 표다. 4절은 없는 것과 한계, 그리고 장비나 실제 AI 에이전트로 확인하지 않은 것이다. 5절은 수용 항목에서 기능으로 가는 색인이다.
- **구현된 것만 적었다.** 기능마다 구현 크레이트를 코드에서 확인했다. 요구에 있으나 구현되지 않은 것은 1절에 없고 2절이나 4절에 있다.
- **영역.** [요구 1장](requirements.md#1-요구사항)의 열다섯 영역을 그대로 쓴다. 명령줄의 공통 몫(도움말, 사용법 오류, `--lang`)은 ENG, 화면 언어는 UI, CSV 형식과 명령을 치지 않고 쓰기는 EDT, AI 조작은 AST에 넣었다. 새 영역은 없다.
- **ID.** `FS-<영역>-<번호>`는 이 문서가 붙였다. 한 번 붙인 번호는 바꾸거나 다시 쓰지 않는다. 기능을 더하면 그 영역의 다음 번호를 쓴다. 기능이 없어지면 번호를 남기고 "없앰"과 그 커밋을 적는다.
- **코드 지도.** 크레이트 이름은 크레이트 안의 파일 지도로 간다: 순수 계층은 [`pure.md`](../architecture/code-map/pure.md), IO 계층과 창 없는 실행 파일과 시험 도구는 [`io.md`](../architecture/code-map/io.md), 모델·UI·조립은 [`app.md`](../architecture/code-map/app.md), 색인은 [`README.md`](../architecture/code-map/README.md)다. 색인의 「기능에서 코드로」가 이 문서의 영역과 `FS-…` ID로 주된 파일을 가리킨다.

기능마다 아래 칸이 있다.

| 칸 | 뜻 |
|---|---|
| 제목 줄 | 기능 한 줄 |
| 입구 | 사용자가 하는 일과 그 자리: 화면, 메뉴, 단추, 키(`hbs_shell`의 키 표 철자), 팔레트 명령 id, `hbs` 하위 명령 |
| 규칙과 한계 | 한두 문장으로 줄인 규칙, 상한, 거부하는 경우, 쓸 수 없을 때의 이유. 자세한 것은 근거의 규범 절에 있다 |
| 검증 | [수용 체크리스트](requirements.md#4-수용-체크리스트)의 항목 ID와 그 상태 그대로. 항목이 없으면 "수용 항목 없음"과 그 기능을 보는 시험 파일 |
| 근거 | 요구 ID, 설계의 장, `ux.md`의 절, 계약 문서, 설명서의 장 |
| 크레이트 | 그 기능을 구현하는 크레이트. 주된 것이 먼저다 |

검증 칸의 상태는 [요구 4장](requirements.md#4-수용-체크리스트)의 상태 값(자동 시험으로 확인, 소유자 확인 필요, 실장비 미검증, 미확인)이거나 4장이 그 항목에 적은 글 그대로(동결 같은 것)다. 단서(괄호 안의 날짜와 범위)는 줄였다. 시뮬레이션과 가짜 상대로 닫은 항목은 드라이버와 실장비를 증명하지 않는다. 상태 낱말(화면의 고정 어휘)은 [ux.md 3절](ux.md#3-상태-낱말)에 있고 이 문서는 옮겨 적지 않는다.

## 1. 기능 목록

### 1.1 제품 (PRD)

요구: [1.1절](requirements.md#11-제품-prd).

#### FS-PRD-1

테스트를 제품이 직접 실행한다. 경로는 하나다.

- **입구.** 앱의 실행(실행·디버그 패널, `f4`, `shell.run.start`), 명령줄 `hbs run`.
- **규칙과 한계.** `.hbt` → 레지스트리 → 계획 → 창 없는 엔진 `hbs.exe` → 드라이버 프로세스(시뮬레이션에서는 시뮬레이터 호스트 `hbs-sim.exe`) → 장비. 앱은 열린 엔진 세션이 없으면 `hbs.exe engine`을 띄우고(`Station::start_session`), 있으면 그 세션으로 이 경로를 쓴다. 제품 밖의 도구가 테스트를 해석하지 않는다.
- **검증.** ACC-1.6, ACC-3.10 자동 시험으로 확인. 벤치 경로의 실물은 ACC-4.4 소유자 확인 필요(장비 없음).
- **근거.** PRD-1. 설계 [0장](../design/00-conclusion-and-decisions.md), [7장](../design/07-engine.md). [overview.md](../architecture/overview.md).
- **크레이트.** [`hbs_cli`], [`hbs_plan`], [`hbs_engine`], [`hbs_link`], [`hbs_simhost`], [`hbs_station`], [`hbs_runs`].

#### FS-PRD-2

옛 실행 도구의 이름과 옛 어휘가 트리에 없다.

- **입구.** gate의 `scans` 단계. 정책은 `tools/policy/names.json`이다.
- **규칙과 한계.** 추적되는 모든 텍스트 파일과 그 경로를 훑는다. 예외는 정책 파일 자신과 폴더 하나 `vendor\`다. `legacy\`는 지웠다. `vendor\`는 외부 패키지의 소스를 저자의 글 그대로 담으므로 훑지 않고, gate의 `vendor` 단계가 따로 본다(꾸러미 VENDOR, 판정 J98, [ADR 0055](../adr/0055-vendored-dependencies.md), [FS-QLT-1](#fs-qlt-1)). 작업공간 크레이트는 그 폴더의 파일을 자기 소스로 쓸 수 없다: 크레이트 밖을 가리키는 `#[path]`·`include!`는 `layers` 단계가, 훑기가 보지 않는 파일의 컴파일은 `clippy` 단계의 컴파일된 파일 검사가 실패시킨다([`tools/README.md`](../../tools/README.md#gate-stages)의 Gate stages).
- **검증.** ACC-0.2, ACC-7.1 자동 시험으로 확인.
- **근거.** PRD-2, PRD-3, D1. 설계 [12장](../design/12-migration.md). [`tools/README.md`](../../tools/README.md)의 Scans.
- **크레이트.** 없음(`tools/gate.ps1`).

### 1.2 장비 타입과 드라이버 (TYP)

요구: [1.2절](requirements.md#12-장비-타입과-드라이버-typ).

#### FS-TYP-1

장비 타입을 데이터로 정의한다. 제품은 `std` 팩으로 다섯 타입과 `raw`를 싣는다.

- **입구.** 제품 팩 `packs/std/`의 타입 파일(`packs/std/types/supply.type.toml` 등). 팩 작성자는 자기 팩의 `*.type.toml`을 쓴다. 앱의 완성, 명령 패널, `hbs check`가 읽는다.
- **규칙과 한계.** `supply@1`, `relay@1`, `debugger@1`, `console@1`, `can@1`, `raw@1`. 타입은 동작(단위 붙은 인자, 효과 등급, 한계 대상 인자, 사전 조건), 읽기(사건 또는 레벨), 이름 붙은 그룹, 안전 상태(또는 `none`), 쌍둥이를 선언한다. 필요한 그룹이 없으면 오류이고 낮춰서 돌지 않는다. 팩 타입도 같은 형식이고 팩 id의 이름공간 안에 있어야 한다. std 팩은 기대 다이제스트로 확인되기 전에는 `제품 자리(미검증)`이고, 그 상태로는 프로세스 시작과 무장을 허용하지 않는다.
- **검증.** ACC-1.9, ACC-2.2, ACC-3.21 자동 시험으로 확인.
- **근거.** TYP-1~TYP-4. 설계 [3장](../design/03-device-types.md). [`hbs_catalog.md`](../interfaces/hbs_catalog.md). 설명서 [타입 파일과 쌍둥이](../manual/README.md#타입-파일과-쌍둥이).
- **크레이트.** [`hbs_catalog`], [`hbs_files`], [`hbs_schema`].

#### FS-TYP-2

기술 파일(코드 없는 드라이버)을 제품의 실행기 `hbs-driver-std.exe`가 돌린다.

- **입구.** 팩의 `[[driver]]`가 `descriptor`로 가리키는 `*.driver.toml`. 벤치 실행, 벤치 연결, `hbs pack test`, `hbs probe`가 띄운다.
- **규칙과 한계.** 꼴은 SCPI(TCP, 시리얼), ASCII와 16진 프레임(체크섬), Modbus RTU, Modbus TCP와 레지스터 형식 `reg`, HID 보고서, SLCAN이다. 템플릿 언어는 정규식 엔진을 쓰지 않는다. 열기는 선언한 신원 질의만 보낸다. 실행기는 제품 어댑터 런타임 위에서 돈다(FS-ENG-14).
- **검증.** ACC-3.9 자동 시험으로 확인. ACC-4.3 실장비 미검증(자동 몫은 루프백과 메모리 안 상대로 확인).
- **근거.** TYP-5, TYP-6. 설계 [4장](../design/04-packs.md). [`hbs_driver_std.md`](../interfaces/hbs_driver_std.md), [`hbs_bench.md`](../interfaces/hbs_bench.md)(기술 파일 모델).
- **크레이트.** [`hbs_driver_std`], [`hbs_bench`], [`hbs_adapter`], [`hbs_transport`].

#### FS-TYP-3

기술 파일 템플릿을 싣는다. 모두 템플릿(미검증)이다.

- **입구.** `templates/`의 여덟 폴더: `ascii_relay`, `hex_relay`, `hid_relay`, `modbus_relay`, `modbus_tcp_supply`, `scpi_serial_supply`, `scpi_supply`, `slcan_can`. 팩 작성자가 복사해 자기 장비에 맞춘다.
- **규칙과 한계.** 아무도 실장비로 만져 보지 않았다. 근거는 공개 설명서뿐이다. 다이제스트는 `fixtures/s4/transport/templates.digests`가 고정한다. 소유자 장비의 기술 파일은 장비 목록이 없어 쓰지 않았다(4.3절).
- **검증.** ACC-3.9 자동 시험으로 확인. ACC-4.3 실장비 미검증.
- **근거.** TYP-10. 설계 [4장](../design/04-packs.md), [16장](../design/16-stages-3-to-7.md) 4.2절.
- **크레이트.** [`hbs_driver_std`], [`hbs_files`].

#### FS-TYP-4

장비와의 바이트 통신은 한 크레이트에만 있다.

- **입구.** 없음(드라이버 실행 파일이 링크한다).
- **규칙과 한계.** TCP, Win32 시리얼, HID 보고서, 메모리 쌍, 사용자 DLL 적재. 드라이버 실행 파일만 링크한다(gate의 계층 규칙). 시험은 실제 포트를 열지 않고 TCP는 루프백만 쓴다.
- **검증.** ACC-4.3 실장비 미검증(자동 몫은 루프백과 메모리 안 상대로 확인).
- **근거.** TYP-6. 설계 [11장](../design/11-modules.md) 규칙 3. [`hbs_transport.md`](../interfaces/hbs_transport.md).
- **크레이트.** [`hbs_transport`].

#### FS-TYP-5

GDB RSP 디버거 드라이버 `hbs-driver-gdb.exe`가 `debugger@1`을 구현한다.

- **입구.** 벤치 파일의 장비 `driver`. GDB 서버(J-Link GDB Server, OpenOCD, pyOCD)를 TCP로 잇는다. 드라이버는 앱 폴더의 디버거 팩 템플릿 `templates\rsp_debugger\`에 실린다([FS-TYP-13](#fs-typ-13)).
- **규칙과 한계.** 쓰기와 레지스터 쓰기는 destructive이고 영역 한계를 지난다. flash는 지원하지 않는다.
- **검증.** ACC-5.2: 자동 몫은 루프백 RSP 상대로 확인. 템플릿 팩은 `hbs pack test`의 RSP 가상 타깃으로 Base와 SafetyEof가 `자기 시뮬레이션과 일치`다([FS-PCK-5](#fs-pck-5), 꾸러미 REV-DBG-N). 실제 GDB 서버는 실장비 미검증.
- **근거.** TYP-7. 설계 [3장](../design/03-device-types.md). [`hbs_driver_gdb.md`](../interfaces/hbs_driver_gdb.md).
- **크레이트.** [`hbs_driver_gdb`], [`hbs_adapter`], [`hbs_transport`].

#### FS-TYP-6

TRACE32 디버거 드라이버 `hbs-driver-t32.exe`가 사용자의 원격 API DLL을 적재해 `debugger@1`을 구현한다.

- **입구.** 벤치 파일의 장비 `driver`와 DLL 경로. 드라이버는 앱 폴더의 디버거 팩 템플릿 `templates\t32_debugger\`에 실린다([FS-TYP-13](#fs-typ-13)).
- **규칙과 한계.** 제품은 DLL을 싣지 않는다. flash는 지원하지 않는다.
- **검증.** ACC-5.2: 자동 몫은 시험용 DLL로 확인. 벤더 DLL은 실장비 미검증.
- **근거.** TYP-7. [`hbs_driver_t32.md`](../interfaces/hbs_driver_t32.md).
- **크레이트.** [`hbs_driver_t32`], [`hbs_adapter`], [`hbs_transport`].

#### FS-TYP-7

장비를 열지 않고 후보 주소와 신원 단서를 찾는다.

- **입구.** 벤치 패널과 벤치 쪽의 [탐색], 팔레트 `hbstudio.bench.discover`, 벤치 설정 마법사의 주소 단계.
- **규칙과 한계.** 탐색은 장비를 열지 않는다. USB 장비는 COM 번호가 아니라 제조사·제품·시리얼이나 포트 위치로 적는다. 벤치가 연결된 동안에는 쓸 수 없다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_view_bench/tests/setup/mod.rs`, `crates/hbs_station/tests/bench/mod.rs`.
- **근거.** TYP-8. 설계 [4장](../design/04-packs.md). 설명서 [벤치 패널](../manual/README.md#벤치-패널).
- **크레이트.** [`hbs_cli`], [`hbs_station`], [`hbs_view_bench`], [`hbs_wire`].

#### FS-TYP-8

열기는 선언한 신원 질의만 보내고, 열기만으로 생기는 일(열기 효과)을 처음 연결하기 전에 보인다.

- **입구.** 벤치 연결(`hbstudio.bench.connect`), 벤치 실행, `hbs probe`.
- **규칙과 한계.** 신원 상태는 일치 / 선언 없음 / 확인할 수 없음 / 불일치이고 불일치는 무장을 막는다. 명령줄 벤치 실행은 장비를 열기 전에 장비마다 선언된 열기 효과를 보인다.
- **검증.** ACC-3.22 자동 시험으로 확인(쌍둥이와 결함 장치 위의 증명, 실장비 검증으로 세지 않음).
- **근거.** TYP-9. 설계 [4장](../design/04-packs.md). [`hbs_bench.md`](../interfaces/hbs_bench.md) 31.3절, [`hbs_wire.md`](../interfaces/hbs_wire.md).
- **크레이트.** [`hbs_bench`], [`hbs_engine`], [`hbs_cli`], [`hbs_view_bench`].

#### FS-TYP-9

드라이버의 검증 수준을 능력별로 드러낸다.

- **입구.** 팩 관리자의 상세, 무장 대화상자, 기록 머리, 결과.
- **규칙과 한계.** 이 판이 이름으로 보이는 수준은 `선언됨`과 `자기 시뮬레이션과 일치`(적합성 통과)뿐이다. 그 밖의 값은 「이 버전이 모르는 값 {값}」이다. 가상 상대의 통과를 실장비 검증으로 보이지 않는다. 그래서 `--require verified`는 늘 사전 점검에서 거절된다.
- **검증.** ACC-3.9 자동 시험으로 확인.
- **근거.** TYP-10, SIM-6. 설계 [1장](../design/01-product-and-principles.md), [4장](../design/04-packs.md). [ux.md 3절](ux.md#3-상태-낱말).
- **크레이트.** [`hbs_link`], [`hbs_machine_store`], [`hbs_record`], [`hbs_view_packs`], [`hbs_view_bench`].

#### FS-TYP-10

벤더 동작은 `역할.벤더.동작`으로 쓰고 「벤더 고유」로 보인다. unguarded 동작은 DUT 프로필의 허용 목록에 있어야 실행된다.

- **입구.** 테스트 줄, 무장 대화상자의 허용한 unguarded 동작 목록.
- **규칙과 한계.** 제품이 정의하지 않은 동작은 energize 이상으로 친다. 허용 목록에 없는 unguarded 동작은 실행되지 않는다.
- **검증.** ACC-2.4 자동 시험으로 확인(벤더 고유 동작의 검사는 3단계에 들어왔다).
- **근거.** TYP-11. 설계 [3장](../design/03-device-types.md). [`hbs_catalog.md`](../interfaces/hbs_catalog.md), [`hbs_plan.md`](../interfaces/hbs_plan.md).
- **크레이트.** [`hbs_catalog`], [`hbs_plan`], [`hbs_engine`].

#### FS-TYP-11

장비의 정격과 DUT 한계의 교집합을 낸다.

- **입구.** 사전 점검과 무장. 무장 대화상자가 그 결과를 보인다.
- **규칙과 한계.** 레일의 정격 값에 닿지 못하는 장비는 사전 점검 오류다. 정격 하한의 출처(`min_from`)가 있고 그 아래 값은 거부한다.
- **검증.** ACC-2.2, ACC-3.27 자동 시험으로 확인.
- **근거.** TYP-12. [`hbs_bench.md`](../interfaces/hbs_bench.md) 21절, 31.4절.
- **크레이트.** [`hbs_bench`], [`hbs_engine`].

#### FS-TYP-12

읽기 전용 탐침 `hbs probe`가 벤치의 장비를 열고 보낸 바이트, 받은 원문, 신원을 보인다.

- **입구.** `hbs probe --bench <file> [--redacted]`.
- **규칙과 한계.** 실제 장비를 연다. 검증 수준을 올리거나 저장하지 않는다. `--redacted`는 주소, 시리얼, 신원 원문, 경로를 뺀 공유용 보고다. 장비 잠금을 받는다.
- **검증.** ACC-3.15 소유자 확인 필요(장비 없음).
- **근거.** TYP-10. [`hbs_cli.md`](../interfaces/hbs_cli.md) 22.6절. 설명서 [벤치를 여는 명령](../manual/README.md#벤치를-여는-명령).
- **크레이트.** [`hbs_cli`], [`hbs_link`].

#### FS-TYP-13

디버거 팩 템플릿 둘을 드라이버와 함께 앱 폴더에 싣고, 팩이 없으면 벤치 설정 마법사가 그 사실과 설치 길을 보인다(꾸러미 ONB-2, IMP-003).

- **입구.** 앱 폴더의 `templates\rsp_debugger\`(`pack.toml`, `target.toml`, `conformance-target.toml`, `hbs-driver-gdb.exe`)와 `templates\t32_debugger\`(`pack.toml`, `target.toml`, `hbs-driver-t32.exe`). `ops\build-app.ps1`·`ops\build-app.cmd`가 드라이버를 지어 그 폴더에 넣는다. 사람이 폴더를 프로젝트의 `.hbstudio\packs\<팩 id>\`로 복사해 `target.toml`(TRACE32면 `pack.toml`의 `api_sha256`)을 적고 팩 관리자에서 허용한 뒤, 장비를 벤치 파일에 적는다. 벤치 설정 마법사의 드라이버 단계는 고른 타입이 `debugger@1`이고 어느 팩도 그 타입의 드라이버를 선언하지 않으면 「디버거 팩 없음」과 설치 길을 보인다.
- **규칙과 한계.** 제품 팩이 아니라 템플릿이다: 팩 다이제스트가 빌드마다 다른 드라이버 실행 파일을 덮어 제품 팩 표에 적을 수 없고, 타깃 배치는 타깃마다 다르다. 템플릿의 `target.toml`은 아무것도 선언하지 않고(쓰기, 레지스터 없음), `byte_order`와 TRACE32의 `api_library`는 기본값이 없어 벤치 파일이 준다. TRACE32의 `api_sha256`은 다이제스트가 아닌 자리 표시라 적기 전에는 DLL을 적재하지 않는다. GDB 서버 템플릿은 적합성 상대 `[driver.test_peer]`(RSP 가상 타깃, 지은 시험 값)와 그 시험용 배치 `conformance-target.toml`을 싣는다. TRACE32 템플릿에는 상대가 없다([FS-PCK-5](#fs-pck-5)). 마법사의 드라이버 목록은 기술 파일 드라이버만 담으므로 디버거 장비는 마법사가 고르지 않는다. 안내는 그 타입의 드라이버를 선언한 팩이 하나라도 있으면(허용 전이라도) 보이지 않는다. 두 드라이버가 링크하는 외부 패키지는 `notices\third-party\`가 덮는다.
- **검증.** 수용 항목 없음. `hbs_driver_gdb`·`hbs_driver_t32`의 `tests/template`(매니페스트, 빈 배치, 기본값 없는 설정, 나열된 이름으로만 시작, T32는 시험용 DLL로 열기), `hbs_view_bench`의 `tests/setup`(`the_driver_step_says_no_debugger_pack_and_how_to_install_one`, `a_copied_debugger_template_ends_the_missing_pack_guidance`, `the_guidance_names_the_shipped_debugger_templates`), 자체 시험 `build-app-debugger-*`. 실장비 미검증.
- **근거.** TYP-7. [`hbs_driver_gdb.md`](../interfaces/hbs_driver_gdb.md), [`hbs_driver_t32.md`](../interfaces/hbs_driver_t32.md), [`hbs_view_bench.md`](../interfaces/hbs_view_bench.md) 38.2절, [ux.md 3절](ux.md#3-상태-낱말), [실행 구조](../architecture/runtime.md#63-소스-빌드에서-실행-폴더로) 6.3절. 설명서 [디버거 팩](../manual/README.md#디버거-팩).
- **크레이트.** [`hbs_view_bench`], [`hbs_driver_gdb`], [`hbs_driver_t32`], [`hbs_schema`] 상태 낱말 하나, `ops\build-app.*`.

### 1.3 팩과 플러그인 (PCK)

요구: [1.3절](requirements.md#13-팩과-플러그인-pck).

#### FS-PCK-1

팩 매니페스트 `pack.toml`이 팩이 내는 모든 것을 정적으로 선언하고, 레지스트리가 프로세스를 띄우지 않고 그것을 읽는다.

- **입구.** 팩 폴더의 `pack.toml`(예: `packs/std/pack.toml`). 원문 편집기로 열면 그 파일의 진단이 보인다.
- **규칙과 한계.** 키는 `id`, `version`, `host_api`, `license`, `files`와 `[[type]]`, `[[command]]`, `[[driver]]`다. 팩 id의 이름공간 밖 id는 오류다. 다이제스트는 `files`의 파일을 덮는다.
- **검증.** ACC-2.6 자동 시험으로 확인.
- **근거.** PCK-1, PCK-3. 설계 [4장](../design/04-packs.md). [`hbs_bench.md`](../interfaces/hbs_bench.md) 24절. 설명서 [프로젝트 팩](../manual/README.md#프로젝트-팩).
- **크레이트.** [`hbs_bench`], [`hbs_catalog`], [`hbs_files`].

#### FS-PCK-2

팩의 자리는 셋이다. 프로젝트 파일이 팩과 타입의 버전을 고정한다.

- **입구.** 제품 `<설치>\packs\<id>\`, 사용자 `%LOCALAPPDATA%\hbstudio\packs\<id>\<판>\`, 프로젝트 `{프로젝트}\.hbstudio\packs\<id>\`. 프로젝트 파일 `hbstudio.toml`의 `[pack]`과 `[type]`.
- **규칙과 한계.** 같은 id가 다른 내용으로 두 자리에 있으면 충돌이고 어느 쪽도 쓰지 않는다. 사용자 자리의 팩은 프로젝트가 고정한 것만 쓴다. 고정한 판이 맞지 않으면 그 팩을 쓰지 않는다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_files/tests/discovery/mod.rs`, `crates/hbs_files/tests/user_place/mod.rs`.
- **근거.** PCK-4, PCK-7. [`hbs_files.md`](../interfaces/hbs_files.md), [`hbs_bench.md`](../interfaces/hbs_bench.md) 23절.
- **크레이트.** [`hbs_files`], [`hbs_bench`], [`hbs_catalog`].

#### FS-PCK-3

팩은 사람이 이 PC에서 허용해야 돈다(신뢰 기록).

- **입구.** 명령줄 `hbs pack enable <folder> [--interpreter <absolute path>]`, `hbs pack dev <project pack folder> [--interpreter <absolute path>]`, `hbs pack disable <pack id>`(꾸러미 PKX), 팩 관리자의 [허용]과 [개발 중으로 지정].
- **규칙과 한계.** 허용은 사용자와 PC마다이고 나열한 파일의 내용 해시에 묶인다. 파일이 바뀌면 `허용 뒤 바뀜`이 되어 다시 꺼진다. `개발 중`인 프로젝트 팩은 고쳐도 허용이 풀리지 않고, 무인 허가에는 쓸 수 없다. 이 지정은 앱과 명령줄 `hbs pack dev`에 있다(팩 id를 입력받고, 프로젝트 자리 밖은 거부한다). `hbs pack disable <id>`는 이 PC의 그 팩의 허용과 개발 중을 모두 거두고 거둔 항목마다 한 줄을 쓴다(없으면 1, 쓰기 없음). 허용 안 된 팩의 타입과 그룹은 검사와 시뮬레이션에 쓰이지만 드라이버와 코드 명령은 거절된다(`driver-not-enabled`, `code-host-unavailable`). 화면은 샌드박스가 있다고 말하지 않는다. 허용할 때 나열한 파일마다의 다이제스트도 적어, 뒤에 바뀐 파일을 댈 수 있다(파일 1024개를 넘는 팩과 그 전의 허용 기록은 지니지 않는다. 꾸러미 UXR-W3O, [FS-PCK-11](#fs-pck-11)). 사람이 고칠 수 있는 허용·설치의 거부(두 자리 밖의 폴더, 사용자 자리의 팩에 개발 중, 선언과 맞지 않는 인터프리터 경로, 확인 id, 같은 판 다시 설치)는 까닭 뒤에 `· 다음 할 일: …`을 붙여 이 PC가 실제로 쓰는 팩 자리와 있는 명령을 말한다. 프로젝트를 모르면 그 자리를 꼴(`<프로젝트 폴더>\.hbstudio\packs\<id>`)로 적는다. 엔진의 `pack.manage`도 같은 글이라 팩 관리자의 「팩 작업 실패」에 보인다(꾸러미 REV-HINT, [`hbs_cli.md`](../interfaces/hbs_cli.md)의 「꾸러미 REV-HINT」). 팩 관리자가 엔진에 보내기 전에 끄는 [허용]·[개발 중으로 지정]의 이유 가운데 같은 거부(두 자리 밖, 사용자 자리의 팩에 개발 중, 인터프리터, 확인 id)도 이유 뒤에 같은 다음 할 일을 두 언어로 붙인다. 글의 원천은 순수 크레이트의 `hbs_schema::next_step` 하나이고, 관리자의 사용자 자리는 조립이 넘긴 이 PC의 사용자 팩 자리, 프로젝트 자리는 열린 프로젝트의 것(없으면 꼴)이다. [허용 해제], zip, 제품 팩, 검사 답이 없는 이유에는 붙지 않는다(꾸러미 PKG-HINT-G, [`hbs_view_packs.md`](../interfaces/hbs_view_packs.md)의 「꾸러미 PKG-HINT-G」).
- **검증.** ACC-3.21 자동 시험으로 확인(제품 자리 확인 몫). 신뢰 기록 자체는 수용 항목 없음. 시험: `crates/hbs_cli/tests/pack_commands/`(다음 할 일은 `hint.rs`), `crates/hbs_cli/src/packs/management/tests.rs`, `crates/hbs_machine_store/tests/storage/mod.rs`. 명령줄과 팩 관리자의 다음 할 일이 같음은 손으로 쓴 표 `crates/hbs_schema/src/next_step/cases.txt`를 함께 읽는 `crates/hbs_cli/src/packs/next_step/tests.rs`와 `crates/hbs_view_packs/src/manager/tests.rs`가 본다. 이유 줄의 길이와 잘림은 소유자 확인 필요.
- **근거.** PCK-5. 설계 [4장](../design/04-packs.md). [`hbs_machine_store.md`](../interfaces/hbs_machine_store.md). 설명서 [허용](../manual/README.md#허용).
- **크레이트.** [`hbs_machine_store`], [`hbs_cli`], [`hbs_view_packs`], [`hbs_workspace`], [`hbs_schema`].

#### FS-PCK-4

팩 관리자와 팩 확인 창으로 팩을 설치하고, 상태를 보고, 허용한다.

- **입구.** 가운데 영역의 **팩 관리자** 탭(`hbstudio.panel.packs`). [팩 설치…]를 열어 폴더나 zip과 인터프리터를 입력하거나 [찾아보기…]·[zip 찾아보기…]·인터프리터의 [찾아보기…]로 고르고, 기대 다이제스트를 적고, [폴더 검사], [이 판 설치]를 실행한다(꾸러미 PKX). 명령줄은 `hbs pack digest <folder or zip>`과 `hbs pack install <folder or zip> --expect <digest>`다. 고른 팩의 상세 머리에서 [폴더 검사], [허용]·[허용 해제]와 꺼진 이유를 본다. 상세의 동작은 목록에서 고른 팩의 것이고, 설치 대화상자에 남은 폴더와 섞이지 않는다(꾸러미 UXR-W3O). 목록 행의 오른쪽 단추나 `Shift+F10`이 같은 동작의 메뉴를 연다(꾸러미 UXR-TEST). 꺼진 단추마다 자기 이유를 툴팁에 지니고 곁의 줄에도 보이며, 허용과 허용 해제의 이유가 같으면 그 줄은 하나다(꾸러미 FU3-UI). 사람이 고칠 수 있는 이유에는 명령줄과 같은 다음 할 일이 붙는다(FS-PCK-3, 꾸러미 PKG-HINT-G). [개발 중으로 지정]과 [새로 고침]은 더 보기에서 연다.
- **규칙과 한계.** 마켓과 갱신이 없다. 폴더나 zip에서 설치한다(ADR 0060). zip은 stored와 deflate만 받고 아카이브 SHA-256 기대값이 필수다(없으면 `쓸 수 없음(기대 다이제스트 없음)`). 다이제스트를 먼저 견주고, 엄격히 읽고(암호, 다른 압축 방식, ZIP64, 여러 권, 겹치거나 빈틈 있는 레코드, 링크, 설치할 수 없는 이름, 나열되지 않은 파일, 선언 크기 64 MiB·합계 256 MiB의 상한과 실제와의 차를 거부. 이름의 `\`는 `/`로 읽는다), 준비 폴더에 풀어 폴더 설치의 검사를 지나 게시하고, 준비 폴더를 지운다. 폴더의 기대 다이제스트는 선택이고 팩 다이제스트다. 다르면 `다이제스트 불일치`와 두 값이고 아무것도 쓰지 않는다. 같으면 `다이제스트 일치`와 「서명이 아니다」를 상세와 확인 창에 보인다. 명령줄의 설치는 `--expect`가 늘 필수이고 불일치는 1이다. 입력 칸은 절대 경로만 받고 `..`, `.` 성분을 거부한다. 매니페스트가 나열한 파일은 폴더 안의 상대 경로여야 하고, 재분석 지점(링크)을 거부한다. 고르기 창은 폴더 열기와 같은 시스템 경로 창이다. 팩을 고르면 상세의 Pack, Drivers, Types 구역에서 선언과 개수를 본다. 두 구역이 나란히 들어가지 않으면 목록 아래에 상세를 둔다. 이때에도 상태 아이콘, 설치 상태 낱말과 입력 칸의 너비를 유지한다. 드라이버의 능력별 검증 수준과 Files 목록은 [폴더 검사]의 답에서 읽는다. 선언에 검증 자료가 없으면 폴더 검사를 안내한다. 확인 창은 실행 줄, 인터프리터, 통신 수단, 라이선스, 해시, 해시가 덮지 못하는 것, 「샌드박스 없음」을 보인다. 팩 설치와 허용은 사람만 한다(AI 도구 없음).
- **검증.** 수용 항목 없음. 화면은 ACC-5.6 소유자 확인 필요. 시험: `crates/hbs_view_packs/src/manager/tests.rs`, `crates/hbstudio/tests/run/stage_five.rs`.
- **근거.** UI-6, PCK-4, PCK-10. 설계 [10장](../design/10-ui.md). [`hbs_view_packs.md`](../interfaces/hbs_view_packs.md). 설명서 [팩 관리자](../manual/README.md#팩-관리자).
- **크레이트.** [`hbs_view_packs`], [`hbs_station`], [`hbs_cli`], [`hbstudio`].

#### FS-PCK-5

`hbs pack test`가 장비 없이 팩을 시험한다(적합성).

- **입구.** `hbs pack test <folder>`.
- **규칙과 한계.** 매니페스트 검증, 핸드셰이크, 타입별 적합성 벡터(`conformance/*.vectors`), 오류·기한·취소, 안전 계획 저장, `device.safe`, EOF 세 경우. 상대는 기술 파일의 `[sim]` 표로 만든 메모리 안의 바이트 상대이고 드라이버의 요청 인코더와 응답 파서를 부르지 않는다. 템플릿 문법 해석기는 드라이버와 공유한다(이름 붙은 한계 L-CONF-PARSER, [`conformance.md`](../interfaces/conformance.md) 3절). 통과한 능력은 `자기 시뮬레이션과 일치`다. 드라이버도 코드 명령도 없는 팩은 거절한다. 실행 드라이버와 코드 명령의 적합성에는 팩이 사용자나 프로젝트 팩 자리에 있고 허용 기록이 있어야 한다. 그 두 거부는 다음 할 일을 말한다: 두 자리 밖이면 사용자 자리의 `<id>\<판>`(설치: `hbs pack digest`, `hbs pack install … --expect`)과 프로젝트 자리, 각각의 `hbs pack enable`, 허용이 없으면 `hbs pack enable`(인터프리터를 선언하면 `--interpreter`) 뒤 다시 `hbs pack test`, 프로젝트 팩이면 `hbs pack dev`(꾸러미 REV-HINT). 실패 글과 상대의 글은 명령줄의 언어(`--lang`, 기본 영어)이고 드라이버와 시뮬레이터가 보낸 원문은 그대로다(꾸러미 FU-ENG). 코드 명령의 메모리 적합성 이유도 명령줄의 언어이고(꾸러미 FU3-ENG), 다른 크레이트의 값은 `Debug` 꼴이 아니라 그 크레이트가 짓는 글이다(전송은 `hbs_rpc`의 `said`, 복호 오류는 `WireError::message_in`). 교환마다의 기한(장비 열기와 안전 호출 5 s, 호출 4 s, 코드 명령 5 s)은 제품 상수다(4.2절). **RSP 디버거 팩(꾸러미 REV-DBG-N, ADR 0068).** 실행 드라이버의 `[driver.test_peer]`가 `framing = { kind = "rsp" }`이면 상대는 GDB RSP의 가상 타깃이다: 드라이버를 적합성 터널로만 열고(포트와 주소 없음), 선언한 메모리·레지스터·중단점·reset 서버와 실행 상태로 닫힌 패킷 목록에 답하며, 드라이버의 코덱을 부르지 않는다. 차례(`[order]`)와 적합성 입력(`[given]`)은 팩이 선언한다. 오류 사례에 `bad_checksum`과 `no_stop_reply`가 더해진다. 이름 붙은 한계는 L-CONF-RSP-PEER(같은 규격 문서의 같은 읽기), L-CONF-RSP-RESET(선언한 서버 하나의 고정 reset 명령), L-CONF-RSP-RUN(가상 타깃은 코드를 실행하지 않음)이다. 통과는 `자기 시뮬레이션과 일치`이고 실장비 검증이 아니다. 상대 없는 실행 드라이버(TRACE32 템플릿 포함)는 아무것도 띄우지 않고 거부되며, 글이 그 결과를 말한다: 능력 수준은 `선언됨`이고 벤치에서 무장하려면 장비마다 확인하지 않은 안전을 사람이 승인해야 하며 무인 허가로는 무장되지 않는다(HB-27).
- **검증.** ACC-3.9 자동 시험으로 확인. 제품 드라이버로 적합성을 돌리는 시험(`hbs_cli`의 열하나, `hbs_link`의 `tests/conformance_process` 열하나. REV-DBG-N이 각각 셋과 넷을 더했다)은 같은 시험 실행 파일의 다른 감독된 시험이 돌지 않는 동안 돈다(`hbs_testkit::supervise_alone`, 꾸러미 FU3-CONF, 판정 J83).
- **근거.** PCK-8, PCK-2, SIM-7. [`conformance.md`](../interfaces/conformance.md)(「RSP 가상 타깃 상대」 포함), [`hbs_link.md`](../interfaces/hbs_link.md), [ADR 0068](../adr/0068-debugger-conformance-peer.md).
- **크레이트.** [`hbs_link`], [`hbs_cli`], [`hbs_driver_std`]. RSP 디버거 팩은 [`hbs_bench`](상대 선언의 복호), [`hbs_plan`](binding 검사), [`hbs_driver_gdb`](터널 통로)도.

#### FS-PCK-6

장비 프로토콜은 버전 있는 줄 단위 JSON-RPC 2.0(stdio)이고 묶음 A~D가 동결됐다.

- **입구.** 없음(엔진과 어댑터 사이의 통로).
- **규칙과 한계.** 모든 호출에 기한이 있다. 안전 계획, credit 안의 스트림, 장벽과 워터마크, 우선순위 있는 칸이 있다. 원격 측정이 안전 연결의 받는 큐를 넘치게 하지 못한다. 전송 필드 이름은 `hbs_wire`에만 있다(gate). 공개 안정 선언은 아직이다(4.3절).
- **검증.** ACC-1.3, ACC-1.8, ACC-2.8, ACC-3.13, ACC-3.19, ACC-3.30 자동 시험으로 확인. ACC-5.5 동결.
- **근거.** PCK-6. 설계 [4장](../design/04-packs.md). [`hbs_wire.md`](../interfaces/hbs_wire.md), [`hbs_rpc.md`](../interfaces/hbs_rpc.md). [접점 등록부](../architecture/interfaces.md) 5절.
- **크레이트.** [`hbs_wire`], [`hbs_rpc`], [`hbs_link`], [`hbs_adapter`].

#### FS-PCK-7

팩 프로그램은 argv로만 띄운다.

- **입구.** 없음(어댑터, 코드 명령 호스트, 에이전트를 띄울 때의 규칙).
- **규칙과 한계.** PATH 검색, `.cmd`, `.bat`가 없다(셋 모두). 어댑터와 코드 명령 호스트에는 호스트가 명시한 환경 변수만 넘기고(`ExplicitOnly`) 작업 폴더는 팩 폴더다. 에이전트는 물려받은 환경에 앱이 정한 값을 더하고(`InheritAndOverride`) 작업 폴더는 대화의 `edits\`다([runtime.md](../architecture/runtime.md#12-실행-파일과-띄우는-자리) 1.2절). Python 인터프리터는 고정 인자(`-X utf8 -u -B`)로 띄우고 경로는 신뢰 기록에 적는다. 프로세스를 띄우는 코드는 `hbs_rpc`에만 있다(gate).
- **검증.** 수용 항목 없음. 시험: `crates/hbs_rpc/tests/contract/`(시험 대상 `crates/hbs_rpc/tests/hbs_rpc.rs`의 모듈 `contract`. 꾸러미 FU-TOOL이 `tests/contract.rs`에서 옮겼다, main `e7fef78`), `crates/hbs_cli/tests/pack_commands/`.
- **근거.** PCK-10, QLT-9. [`hbs_rpc.md`](../interfaces/hbs_rpc.md). [quality-rules.md](../architecture/quality-rules.md) ST-7.
- **크레이트.** [`hbs_rpc`], [`hbs_link`], [`hbs_cli`].

#### FS-PCK-8

가장 작은 코드 드라이버는 매니페스트와 Python 참조 어댑터 한 파일이다.

- **입구.** `templates/python_relay/`(`pack.toml`, `adapter.py`). 사용자 팩 자리에 설치하거나(`hbs pack digest`, `hbs pack install … --expect`) 프로젝트 팩 자리(`<프로젝트>\.hbstudio\packs\example.python_relay`)에 복사하고, `hbs pack enable … --interpreter <절대 경로>`로 허용한 뒤 `hbs pack test`를 돌린다. 빈 폴더의 사본이나 허용 없는 사본의 `hbs pack test`는 거부되고 그 글이 이 차례를 말한다(꾸러미 REV-HINT).
- **규칙과 한계.** 참조 어댑터는 의존성이 없다. 인터프리터 경로는 `hbs pack enable --interpreter`나 팩 관리자의 허용이 신뢰 기록에 적는다.
- **검증.** ACC-5.4: 구성·줄 수·적합성 벡터는 자동 시험으로 확인. 실제 Python 실행은 소유자 확인 필요.
- **근거.** PCK-9. 설계 [4장](../design/04-packs.md). [`hbs_wire.md`](../interfaces/hbs_wire.md) 32·33절.
- **크레이트.** 없음(`templates/python_relay/`). 시험은 [`hbs_link`], [`hbs_cli`].

#### FS-PCK-9

제품이 모르는 바깥 팩이 창 없이 적재, 검사, 실행, 기록까지 통과한다.

- **입구.** 시험 fixture(`fixtures/s2/demo/`)와 계약 [`demo-pack.md`](../interfaces/demo-pack.md).
- **규칙과 한계.** 제품 소스와 std 팩은 그 팩의 이름을 쓰지 않는다(gate의 `proofPack` 규칙). 그 팩의 타입, 그룹, 기술 파일 드라이버, 코드 명령이 든다.
- **검증.** ACC-2.6, ACC-3.9, ACC-5.3 자동 시험으로 확인.
- **근거.** PCK-11, PCK-2. 설계 [12장](../design/12-migration.md).
- **크레이트.** 없음(팩 파일 폴더). 시험은 [`hbs_cli`], [`hbs_catalog`], [`hbs_link`].

#### FS-PCK-10

`hbs pack list`가 팩의 자리와 상태를 보인다.

- **입구.** `hbs pack list [<project folder>]`.
- **규칙과 한계.** 읽기만 한다. 종료 코드는 보임 0, 오류 2다. 준 경로가 폴더가 아니면(없는 경로, 파일) 위의 프로젝트를 찾기 전에 「쓸 수 없음(폴더 없음)」 / `Unavailable (No such folder)`로 아무것도 쓰지 않고 2다(검토 BB3-FN의 F8, 꾸러미 BB3-FIX-FN. 앞에는 프로젝트 안의 없는 폴더가 부모 프로젝트의 팩을 0으로 보였고, 파일은 제품 줄을 쓰고 2였다).
- **검증.** 수용 항목 없음. 시험: `crates/hbs_cli/tests/pack_commands/`(없는 폴더는 `list_of_a_folder_that_is_not_there_is_refused_and_lists_nothing`).
- **근거.** ENG-1. [`hbs_cli.md`](../interfaces/hbs_cli.md) 22.6절.
- **크레이트.** [`hbs_cli`], [`hbs_files`], [`hbs_machine_store`].

#### FS-PCK-11

팩 관리자에서 검사가 허용에 이어지고, 허용 뒤 바뀐 파일을 보고, 적합성 시험을 돌린다.

- **입구.** 팩 관리자에서 고른 팩의 상세: [폴더 검사], [허용], 「허용 뒤 바뀐 것」 구역의 [다시 허용…], 「드라이버」 구역 머리와 더 보기와 행의 메뉴의 [적합성 시험]. 팔레트 `hbstudio.packs.test`(`팩: 고른 팩의 적합성 시험`, 기본 키 없음).
- **규칙과 한계.** 검사하지 않은 팩의 [허용]·[개발 중으로 지정]·[적합성 시험]은 검사를 먼저 보낸다. 허용은 검사 결과가 보인 뒤 팩 id 칸에서 멈추고, 사람이 id를 치고 확인 창에서 확인해야 엔진에 간다(두 확인 그대로). `허용 뒤 바뀜`인 팩은 두 팩 다이제스트와 파일마다 바뀜·더해짐·없어짐을 보이고, 허용 기록이 파일별 다이제스트를 지니지 않으면 `알 수 없음(이유)`이다: 바뀐 파일이 없다고 하지 않는다. 적합성 시험은 `hbs pack test`(FS-PCK-5)와 같은 함수, 벡터, 기한으로 돌고 같은 PC 저장소 기록을 쓴다. 결과에는 통과여도 `실장비 검증 아님`이 붙고, 실패는 벡터, 단계, 원인, 보낸 바이트와 받은 바이트를 보인다. 실행 중, 응답 대기, zip, 읽지 못한 팩, 인터프리터 경로 없음에서는 이유와 함께 꺼진다. 멈추는 단추가 없다. 엔진 세션이 끝나면 엔진은 시험을 기다리지 않고 끝나고 그 시험은 `결과 불명`이다. AI 조작 도구가 없다.
- **검증.** ACC-7.50 자동 시험으로 확인(재생 상대와 독립 시뮬레이터). 실물 화면은 ACC-7.51 소유자 확인 필요. 통과는 실장비 검증이 아니다.
- **근거.** PCK-13. [ADR 0072](../adr/0072-ui-review-wave-3.md)의 결정 4. [ux.md 2.4절](ux.md#24-팩-관리-검사에서-허용까지-허용-뒤-바뀐-것-적합성-시험-요구-계약-변경-uxr-c4). [`hbs_view_packs.md`](../interfaces/hbs_view_packs.md), [`hbs_machine_store.md`](../interfaces/hbs_machine_store.md), [`hbs_link.md`](../interfaces/hbs_link.md). 설명서 [팩 관리자](../manual/README.md#팩-관리자).
- **크레이트.** [`hbs_view_packs`], [`hbs_cli`], [`hbs_link`], [`hbs_machine_store`], [`hbs_wire`], [`hbstudio`].

### 1.4 명령 (CMD)

요구: [1.4절](requirements.md#14-명령-cmd).

#### FS-CMD-1

불변 레지스트리 스냅샷 하나가 완성, 도움말, 폼, 검색, AI 스냅샷, 정적 검사를 만든다.

- **입구.** 없음(앱의 분석과 `hbs check`가 짓는다). 사용자는 완성(FS-EDT-2), 명령 패널(FS-EDT-7), 구조 편집의 목록(FS-EDT-13)으로 본다.
- **규칙과 한계.** 테스트 줄의 명령은 넷이다: 묶인 역할의 동작과 읽기, 엔진 키워드, 그룹, 코드 명령. 명령 정의는 주 버전 붙은 id, 타입 있는 인자, 필요한 역할·그룹·기능 표지, 시간 성질, 효과, 내놓는 값, 시뮬레이션 선언을 가진다. 접속 종류의 인자(포트, 주소)는 어떤 스키마에도 둘 수 없다. 팩이 적지 않은 선택 메타데이터는 「제공 안 됨」으로 남는다. 레지스트리에는 세대 id가 있다.
- **검증.** ACC-2.2 자동 시험으로 확인(검색 속성).
- **근거.** CMD-1~CMD-4, CMD-7. 설계 [5장](../design/05-command-model.md). [`hbs_catalog.md`](../interfaces/hbs_catalog.md).
- **크레이트.** [`hbs_catalog`], [`hbs_plan`], [`hbs_workspace`].

#### FS-CMD-2

그룹은 스크립트 언어로 쓴 인자 있는 줄 묶음이다.

- **입구.** `.hbt`의 `group`과 `call`. 팩 그룹은 매니페스트 `[[command]]`의 `<팩>.<그룹>@<주 버전>`이다. DUT 절차는 `call dut.이름`이다.
- **규칙과 한계.** 계획을 만들 때 원본 대응표와 함께 펼친다. 한계 검사, 재생, Step In이 안쪽 줄을 본다. 재귀는 오류다. 팩 그룹 파일은 실행에 사본이 없다(내보내기의 한계, 4.2절).
- **검증.** ACC-2.4 자동 시험으로 확인.
- **근거.** CMD-5. 설계 [6장](../design/06-script-format.md) 6.8절. [`hbs_plan.md`](../interfaces/hbs_plan.md).
- **크레이트.** [`hbs_script`], [`hbs_plan`], [`hbs_catalog`].

#### FS-CMD-3

코드 명령은 팩 프로세스가 구현하고 엔진이 효과를 강제한다.

- **입구.** 매니페스트의 `[[command]]`(`run`, `params`, `outputs`, `roles`, `effects`, `sim`). 테스트 줄에서 명령으로 부른다.
- **규칙과 한계.** 엔진이 `command.run`을 보내고 결과와 출력을 받는다. 팩은 `command.run` 안에서만 호스트 콜백을 부르고, 모든 콜백이 가드를 지나며 선언 밖의 콜백은 거부된다. 코드 명령은 장비 핸들을 갖지 않는다. 코드 명령 팩마다 호스트 프로세스가 하나다. 시뮬레이션에서는 `sim = "host_only"`일 때만 돈다(FS-SIM-5). 넓힌 계약(꾸러미 CALC-N1, ADR 0059): 출력은 `unit`, `type`(`int`·`bool`·`text`·열거), `like`(인자의 차원), `like_unit`(`unit` 인자의 단위) 가운데 하나를 쓰고, 인자는 `quantity`와 `like:<인자>`로 차원을 따를 수 있다. 계획이 따르는 차원을 정적으로 본다(다르면 `dimension-mismatch`). 출처 `computed`의 명령은 역할과 효과가 없고(`computed-reaches-device`, `computed-mixed`), 그 콜백은 모두 `computed_command`로 거부되며 장비에 닿지 않는다. 계산 값은 시각 없이 오고, 기록은 출처 `computed`와 입력의 출처(근원, `from`·`computed_from`)를 적으며(기록 판 5), 근원에 약한 출처나 필드가 선언한 「모름」 낱말(L5, 기록의 `"weak":"not_known"`)이 있으면 그 값의 조건은 판정 불가(약한 근거)다. 실패는 팩의 까닭(`detail`)을 원인 글로 둔 줄의 오류다. 내보내기(판 2)는 출처 `computed`만 싣고 근원은 싣지 않는다(판정 J132 1).
- **검증.** ACC-5.3 자동 시험으로 확인(실제 보드 실행은 소유자 확인 필요).
- **근거.** CMD-6. 설계 [5장](../design/05-command-model.md). [`hbs_wire.md`](../interfaces/hbs_wire.md) 32·33절. [ADR 0041](../adr/0041-host-only-code-commands-in-simulation.md).
- **크레이트.** [`hbs_link`], [`hbs_engine`], [`hbs_wire`], [`hbs_cli`].

#### FS-CMD-4

제품 팩 `calc`의 계산 코드 명령 열둘이 읽은 값의 차와 합, 배율, 비, 전력, 저항, 개수의 물리량, 비트 필드, 정규식의 맞춤과 캡처를 낸다(꾸러미 CALC-N2, ADR 0059).

- **입구.** 테스트 줄의 `call calc.<명령> …`과 `let x = call …`(예: `let dv = call calc.abs_diff a=$v b=11900mV`). 명령줄 `hbs pack test <calc 팩 폴더>`(앱 폴더에서는 `packs\calc`)가 형식 벡터와 손 계산 벡터 31을 돌린다.
- **규칙과 한계.** 프로그램은 제품 팩의 `bin\hbs-cmd-calc.exe`(크레이트 `hbs_cmd_calc`)이고 묶음 D를 stdio로 말한다. 인자만으로 값을 내고 장비에 닿지 않는다(역할·효과 없음, `sim = "host_only"`, 출처 `computed`). 수는 `Decimal`과 `i128`로 정확히 계산하고 결과는 정규형 철자(`3.00`이 아니라 `3`)다. 나눗셈(`ratio`, `resistance`)과 캡처한 수는 유효숫자 12자리, 짝수 쪽 반올림이다. 넘침, 0 나눗셈, 정확히 바꿀 수 없는 단위, 온도, 범위 밖의 비트 인자, 잘못된 정규식, 캡처 없음, 수가 아닌 캡처는 실패이고 그 까닭 낱말(`overflow`, `division_by_zero`, `inexact_unit`, `temperature`, `out_of_range`, `pattern_invalid`, `no_capture`, `not_a_number`)이 줄의 오류 원인이 된다. 0이나 빈 글로 바꾸지 않는다. 제품 단위표의 단위만 안다(팩이 선언한 단위의 인자는 거부된다). 정규식은 크레이트 `regex`(선형 시간, 역참조·둘러보기 없음, `\p{…}` 없음)이고 컴파일한 패턴은 1 MiB 안이어야 한다. 제품 자리의 calc는 프로그램을 뺀 선언의 다이제스트로 확인되어 허용 기록 없이 돈다(프로그램의 바이트는 빌드마다 달라 확인하지 않는다). stdin이 끝나면 프로그램은 0으로 스스로 끝난다. 앱 실행 폴더(`ops\build-app.*`)는 프로그램을 지어 `packs\calc\bin\`에 넣는다(판정 J138).
- **검증.** 자동 시험으로 확인: 손 계산 벡터 31과 형식 벡터 열둘의 통과, 까닭 여덟, `calc.hbt`의 시뮬레이션 기록이 손 기록 `calc.run.jsonl`과 같음, 손 대화록에 바이트 그대로 답함, EOF 종료(`hbs_cmd_calc`, `hbs_cli`의 `tests/calc/product.rs`, `hbs_files`의 `tests/product_check`). 시뮬레이션의 통과는 계산 코드의 확인이고 장비 능력의 검증 수준을 올리지 않는다.
- **근거.** [ADR 0059](../adr/0059-calc-code-commands.md). [`hbs_catalog.md`](../interfaces/hbs_catalog.md)의 「계산 코드 명령 팩 `calc`」. [`conformance.md`](../interfaces/conformance.md)의 「손 계산 벡터」. [`hbs_files.md`](../interfaces/hbs_files.md) 33.1절.
- **화면(꾸러미 CALC-G).** 결과 보기의 판정 증거 행과 `let` 행, 기록 걷기의 위치 줄은 계산 값의 출처를 근원과 함께 보인다: `출처 계산(측정에서)`, `출처 계산(설정값 되읽기 · 측정에서)`(근원의 출처마다 한 번, 출처 축의 차례), 계획 값만의 계산은 `출처 계산`. 근원에 「모름」 낱말이 있으면 ` · 근원 값 알 수 없음`이 붙는다. 행의 툴팁과 상세의 `근원` 줄은 인자마다 `<인자> · <출처 낱말>`이다(`a · 지령(미확인)`, `state · 설정값 되읽기 · 값 알 수 없음`). 약한 근원의 판정은 지금처럼 `판정 불가(약한 근거)`다. 명령 패널의 도움말 카드는 인자의 따르는 차원(`a · quantity`, `b · like:a`), 출력의 타입과 출처(`value · like:a · 계산`), 효과 없음(`선언 · 없음`)을 보이고, 값이 계산 명령의 출력인 `let` 줄도 그 `call`의 폼을 받는다. 따르는 칸은 단위 표의 양 하나를 받고 차원은 분석이 본다. 편집기의 완성은 `call` 뒤에 코드 명령을(그룹 다음), 창 밖의 `let`·`expect`의 `call` 뒤에 출력이 하나인 코드 명령을, 그 뒤에 인자와 그 값을 낸다: `like:a`는 `a`에 쓴 값의 차원의 단위, `quantity`는 모든 단위, `unit`은 단위 표. 코드 명령의 `let`은 그 출력의 타입으로 `$이름` 후보가 된다. 조건의 원천인 `call`(`expect call …`)은 키워드 폼이라 명령 패널에 그 명령의 도움말이 없다. 화면 배치와 툴팁의 줄바꿈은 소유자 확인 필요. 근거: [`hbs_runs.md`](../interfaces/hbs_runs.md)·[`hbs_view_results.md`](../interfaces/hbs_view_results.md)의 「P2-C」, [`hbs_plan.md`](../interfaces/hbs_plan.md)·[`hbs_view_command.md`](../interfaces/hbs_view_command.md)·[`hbs_workspace.md`](../interfaces/hbs_workspace.md)의 「CALC-G」. 크레이트: [`hbs_runs`], [`hbs_view_results`], [`hbs_plan`], [`hbs_workspace`], [`hbs_view_command`], [`hbs_schema`].
- **크레이트.** [`hbs_cmd_calc`], [`hbs_cli`], [`hbs_files`].

### 1.5 DUT 프로필과 벤치 (DUT)

요구: [1.5절](requirements.md#15-dut-프로필과-벤치-dut).

#### FS-DUT-1

보드 종류 하나를 DUT 프로필 하나(`*.dut.toml`)로 적고 `extends`로 물려받는다.

- **입구.** 프로젝트의 `*.dut.toml`(예: `templates/welcome/board.dut.toml`). 원문 편집기나 DUT 프로필 쪽(FS-DUT-7)에서 고친다.
- **규칙과 한계.** 한계와 레일, 역할, 기능 표지, 단위 붙은 변수 `[var]`, 이미지 `[image]`, 디버거 영역, 안전 순서, 일시 정지 한계, 허용한 unguarded 동작, 신원 확인 `[identify]`, 시뮬레이션 모델을 적는다. 한계는 이름 붙은 범위이고 역할이 한계 종류를 그 범위에 묶는다. 실행 한 번에는 프로필이 정확히 하나다.
- **검증.** ACC-1.9, ACC-2.2 자동 시험으로 확인.
- **근거.** DUT-1, DUT-4. 설계 [2장](../design/02-domain-model.md), [14장](../design/14-example.md). [`hbs_bench.md`](../interfaces/hbs_bench.md) 16·17절. 설명서 [DUT 프로필과 상속](../manual/README.md#dut-프로필과-상속).
- **크레이트.** [`hbs_bench`], [`hbs_files`].

#### FS-DUT-2

테스트는 역할만 부르고, 벤치 파일(`*.bench.toml`)이 접속점, 장비, 프로필별 배선을 적는다.

- **입구.** 프로젝트의 `*.bench.toml`(예: `fixtures/s2/example/benches/desk3.bench.toml`). 벤치 쪽(FS-DUT-8)이나 벤치 설정 마법사(FS-DUT-6)로 쓴다.
- **규칙과 한계.** 배선은 명시적이고 "그 타입의 첫 장비"에 묶는 일은 없다. 시뮬레이션 세션에는 벤치 파일이 필요 없다. 접속점은 코드 상수 `ENDPOINTS_MAX`(16)까지다. 벤치 파일은 프로젝트와 함께 커밋한다.
- **검증.** ACC-2.2 자동 시험으로 확인.
- **근거.** DUT-2, QLT-4. [`hbs_bench.md`](../interfaces/hbs_bench.md) 19·20절.
- **크레이트.** [`hbs_bench`], [`hbs_files`], [`hbs_link`].

#### FS-DUT-3

프로젝트는 `hbstudio.toml`이 든 폴더다.

- **입구.** 「프로젝트: 폴더 열기」(`hbstudio.project.open_folder`), 최근 폴더(`hbstudio.project.open_recent`), 새로 고침(`hbstudio.project.rescan`). 명령줄은 `find_project`로 테스트 파일의 폴더에서 뿌리 쪽으로 `hbstudio.toml`이 든 첫 폴더를 찾는다.
- **규칙과 한계.** 테스트, DUT 프로필, 벤치, 명령, 프로젝트 팩이 든다. `hbstudio.toml`이 팩 판과 타입 주 버전을 고정한다(FS-PCK-2). 앱의 실행 기록은 `{프로젝트}\.hbstudio\runs`에 둔다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_files/tests/project_root/mod.rs`, `crates/hbs_workspace/tests/project/`.
- **근거.** DUT-5. [`hbs_bench.md`](../interfaces/hbs_bench.md) 23절, [`hbs_workspace.md`](../interfaces/hbs_workspace.md).
- **크레이트.** [`hbs_files`], [`hbs_bench`], [`hbs_workspace`], [`hbstudio`].

#### FS-DUT-4

지금의 DUT 프로필, 벤치, 대상은 상태 표시줄에 보이는 작업공간 상태다.

- **입구.** 상태 표시줄의 DUT, 벤치, 대상 단추와 팔레트 `hbstudio.workspace.pick_dut`, `hbstudio.workspace.pick_bench`, `hbstudio.workspace.pick_target`.
- **규칙과 한계.** 하나를 바꾸면 계획, 검사, AI 스냅샷이 「낡음」이 된다. 실행 중에는 꺼진다. 벤치나 DUT 프로필을 바꾸려면 나가는 배선의 채널이 모두 안전하거나 사람이 「켜진 채 둠」을 받아들여야 한다.
- **검증.** ACC-3.11 자동 시험으로 확인(DUT 전환의 「낡음」).
- **근거.** DUT-6, DUT-9. 설계 [2장](../design/02-domain-model.md), [10장](../design/10-ui.md). 설명서 [DUT 벤치 대상 단추](../manual/README.md#dut-벤치-대상-단추).
- **크레이트.** [`hbstudio`], [`hbs_workspace`], [`hbs_station`].

#### FS-DUT-5

프로필 축의 실행과 검사: 시뮬레이션 실행과 `hbs check`는 프로필 여럿을 받아 프로필마다 따로 돈다.

- **입구.** `hbs run … --simulated`과 `hbs check`의 `--dut` 여러 번. 실행 설정 화면의 「DUT 프로필 · {경로}」 행 여럿.
- **규칙과 한계.** 프로필마다 따로 실행하고 기록 폴더를 따로 둔다(`--out` 아래 `{프로필 이름}`). 끝에 가장 나쁜 종료 코드를 낸다. 벤치 실행, 디버그 실행, `hbs plan`은 프로필 하나다. 사람이 한 실행을 정지하면 뒤의 프로필은 돌지 않는다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_cli/tests/fx_prof/`, `crates/hbs_view_run/tests/run/fx_start.rs`.
- **근거.** DUT-3. [ADR 0040](../adr/0040-multi-profile-genericity.md). [`hbs_cli.md`](../interfaces/hbs_cli.md) 20.3.1·20.5.3·20.7.1절. 설명서 [멀티 프로필로 보드 계열 짜기](../manual/README.md#멀티-프로필로-보드-계열-짜기).
- **크레이트.** [`hbs_cli`], [`hbs_view_run`], [`hbs_runs`].

#### FS-DUT-6

벤치 설정 마법사가 한 단계씩 DUT 프로필, 벤치, 배선을 평범한 텍스트로 쓴다.

- **입구.** 환영 탭의 「내 벤치 설정」, 메뉴 **벤치**와 벤치 패널의 [벤치 설정], 팔레트 `hbstudio.bench.setup`. 있는 벤치에 장비 더하기는 메뉴 **벤치**의 `장비 더하기…`, 벤치 패널의 더 보기, 벤치 쪽의 [장비 더하기…], 팔레트 `hbstudio.bench.add_device`.
- **규칙과 한계.** 차례는 장비 타입 → 드라이버 → 역할과 한계 → 이 PC 값(주소, 기대 신원) → 쓸 파일이다(꾸러미 UXR-W3H). 장비 타입은 레지스트리의 타입 선언에서 고르고, 드라이버는 그 타입을 지원하는 선언에서 고른다. 그런 드라이버가 없으면 이유와, 매니페스트가 그 타입을 선언한 실린 템플릿의 목록을 보이고, 그 걸음에서 템플릿을 프로젝트의 `.hbstudio\packs\`에 두고([프로젝트에 두기], 덮지 않음) 팩 관리자의 두 확인을 거쳐 허용한다([허용…]). 새 벤치는 DUT 프로필, 공용 층 `<이름>.bench.toml`(`schema = 2`)과 이 PC의 로컬 층 `<이름>.bench.local.toml`이고, 주소와 기대 신원은 로컬 층에만 쓴다(FS-DUT-11). 마지막 걸음이 쓸 파일의 경로와 글(고치는 파일은 줄 비교)을 보이고 [저장]이 그 글 그대로 쓴다. `.gitignore`에 `*.bench.local.toml` 줄이 없으면 경고만 한다. 끝 화면의 [벤치로 고르기], [사전 점검 시작](저장한 벤치를 고른 뒤에만), `팩 관리자에서 적합성 시험`은 사람이 누른다. 장비 더하기는 고른 벤치와 DUT 프로필에 장비 하나를 더하며 건드린 줄만 바꾸고, 판 1 벤치는 `schema`를 2로 올린다고 따로 말하며, 있는 장비 이름과 배선된 역할은 거부한다. 버릴 것이 있는 닫기는 한 번 묻는다. TCP는 주소를 열거하지 않으므로 사용자가 IPv4 주소와 포트(1~65535)를 직접 적는다. 다른 전송은 그 드라이버와 전송으로 탐색한 주소 가운데 고르며 목록 밖의 값은 이유와 함께 거부된다. 장비 신원은 기대값을 적는 데까지이고 실제 대조는 사전 점검과 연결 때 한다. 끝점을 넣은 배선(`ep1.3` 같은 것)은 거부한다. 실행 드라이버의 장비는 이 마법사가 고르지 않는다. 벤치가 연결된 동안에는 쓸 수 없다. 벤치 쪽(문서 탭)의 [장비 더하기…]는 그 파일이 상태 표시줄이 고른 벤치일 때만 켜지고, 다른 벤치의 쪽에서는 고른 벤치를 이름으로 말하며 꺼진다. 고르지 않아 꺼졌으면 다음 동작([벤치 파일 고르기…], [DUT 프로필 고르기…])이 그 고르기 창을 열 뿐 고르지 않는다(꾸러미 UXR-T2).
- **검증.** ACC-7.40, ACC-7.41, ACC-7.42 자동 시험으로 확인. 실물 화면은 ACC-7.51 소유자 확인 필요. 그 밖의 시험: `crates/hbs_view_bench/tests/setup/mod.rs`, `crates/hbstudio/tests/fx_wiz/`, `crates/hbstudio/tests/uxr_t2/`(벤치 쪽의 단추와 다음 동작).
- **근거.** DUT-7, DUT-11, TYP-8. 설계 [10장](../design/10-ui.md). [ADR 0072](../adr/0072-ui-review-wave-3.md)의 결정 1. [ux.md 2.3절](ux.md#23-첫-벤치의-흐름과-허가-요구-계약-변경-uxr-c4). [`hbs_view_bench.md`](../interfaces/hbs_view_bench.md), [`hbs_bench.md`](../interfaces/hbs_bench.md). 설명서 [벤치 설정 마법사](../manual/README.md#벤치-설정-마법사).
- **크레이트.** [`hbs_view_bench`], [`hbs_workspace`](글과 편집안, 쓰기), [`hbs_station`], [`hbs_view_packs`](템플릿 두기와 허용의 입구), [`hbs_cli`]와 [`hbs_files`](템플릿 두기), [`hbstudio`].

#### FS-DUT-7

DUT 프로필 쪽: DUT 프로필을 항목 목록으로 보고 고친다.

- **입구.** `.dut.toml` 탭의 설정 항목 보기. [파일 열기], [되돌리기], [다시 하기], [저장].
- **규칙과 한계.** 항목 머리는 현재 프로필을 한 번 밝힌다. 상속한 값에는 원래 프로필을 표시하며 저장본과 편집값의 출처·값 차이는 행마다 보인다. 자동 저장하지 않는다. 한계 칸은 단위를 안다. 벤치가 무장됐거나, 응답을 기다리거나, 벤치 상태가 낡았으면 안전 항목이 모든 보기에서 읽기 전용이다(「쓸 수 없음(안전 항목 읽기 전용)」). 레지스트리가 없으면 「쓸 수 없음(레지스트리 준비 중)」이다.
- **검증.** 수용 항목 없음. 화면은 ACC-4.5 소유자 확인 필요. 시험: `crates/hbs_view_dut/tests/fields/limits.rs`.
- **근거.** UI-5. 설계 [10장](../design/10-ui.md). [`hbs_view_dut.md`](../interfaces/hbs_view_dut.md). 설명서 [설정 항목 보기](../manual/README.md#설정-항목-보기).
- **크레이트.** [`hbs_view_dut`], [`hbs_workspace`].

#### FS-DUT-8

벤치 쪽: 벤치 파일을 항목 목록으로 보고 고치고, 그 벤치로 탐색, 신원 확인, 연결을 한다.

- **입구.** `.bench.toml` 탭의 설정 항목 보기. 위의 단추 넷과 벤치 패널과 같은 길의 단추 셋.
- **규칙과 한계.** 컨트롤은 드라이버의 설정 스키마에서 생성한다. 자동 저장하지 않는다. 무장 중의 읽기 전용은 FS-DUT-7과 같다.
- **검증.** 수용 항목 없음. 화면은 ACC-4.5 소유자 확인 필요. 시험: `crates/hbs_view_bench/tests/panel/mod.rs`.
- **근거.** UI-5. [`hbs_view_bench.md`](../interfaces/hbs_view_bench.md). 설명서 [벤치 파일](../manual/README.md#벤치-파일).
- **크레이트.** [`hbs_view_bench`], [`hbs_workspace`].

#### FS-DUT-9

장비 잠금과 통전 기록부는 PC 단위다.

- **입구.** 없음(엔진이 쓴다). 벤치 패널의 통전 기록부 줄과 [통전 기록부 다시 읽기], 앱을 띄울 때의 「통전 가능성 남음」 알림.
- **규칙과 한계.** 자리는 로컬 앱 데이터의 `hbstudio\station` 아래다. 두 번째 엔진은 잠금에 막힌다. 통전 기록부는 전원을 넣기 전에 의도를 적는다. 비정상 종료 뒤에는 장비를 잠그는 다음 길(벤치 연결, 탐침, 연결 없는 안전화, 명령줄 벤치 실행)이 잠그기 전에 살아 있을 수 있는 채널을 이름으로 알리고, 통전 가능성이 남았으면 `hbs safe --bench <파일>`을 제안하고, 기록된 고아 어댑터를 끝낸다. 엔진 프로세스가 뜰 때는 하지 않는다([ADR 0047](../adr/0047-containment-and-orphan-check-at-bench-binding.md)).
- **검증.** ACC-3.7, ACC-3.17 자동 시험으로 확인.
- **근거.** DUT-8. 설계 [7장](../design/07-engine.md) 장비 소유. [`hbs_machine_store.md`](../interfaces/hbs_machine_store.md). 설명서 [통전 기록부](../manual/README.md#통전-기록부).
- **크레이트.** [`hbs_machine_store`], [`hbs_cli`], [`hbs_station`], [`hbs_view_bench`].

#### FS-DUT-10

벤치 패널: 벤치를 연결하고 장비 상태와 통전 기록부를 본다.

- **입구.** 왼쪽 영역의 **벤치** 패널(`hbstudio.panel.bench`). 패널 본문에 [탐색], [연결], [무장]이 있고 [안전 상태로]는 별도 단추로 둔다. 머리의 더 보기(…)에서 벤치 설정, 벤치 파일 고르기, 벤치 쪽, 사전 점검, 연결 닫기, 장비 더하기, 무장 유지, 무인 실행 허가, 무인 실행 허가 목록(FS-DUT-12), 통전 기록부 다시 읽기를 고른다.
- **규칙과 한계.** 연결하면 `hbs.exe engine`이 뜨고 그 세션이 수동 조작, 모니터, 실행을 맡는다. 행은 접속점, 장비, 채널이고 원천, 출처, 나이가 붙는다. 이 판은 값의 나이가 늘 「나이 알 수 없음」이다. 장비 행은 근거를 표시하며 조작 단추를 두지 않는다.
- **검증.** 수용 항목 없음. 화면은 ACC-4.5 소유자 확인 필요. 시험: `crates/hbs_view_bench/tests/panel/mod.rs`, `crates/hbs_station/tests/bench/mod.rs`.
- **근거.** UI-5. 설계 [10장](../design/10-ui.md). [`hbs_view_bench.md`](../interfaces/hbs_view_bench.md), [`hbs_station.md`](../interfaces/hbs_station.md). 설명서 [벤치 패널](../manual/README.md#벤치-패널).
- **크레이트.** [`hbs_view_bench`], [`hbs_station`], [`hbs_engine_client`], [`hbstudio`].

#### FS-DUT-11

벤치의 로컬 층: 팀이 커밋하는 공용 층 `<이름>.bench.toml` 곁의 `<이름>.bench.local.toml`이 이 PC의 장비 주소, unit, 기대 신원, 설정을 키 단위로 바꾼다.

- **입구.** 벤치 파일 곁의 `<이름>.bench.local.toml`(손으로 쓰거나, 앱의 벤치 쪽 「이 PC」 구역에서 쓴다). `hbs run --bench`, `hbs check --bench`, `hbs probe`, `hbs safe`와 엔진 모드의 벤치 사전 점검, 연결, 벤치 실행, 연결 없는 안전화가 읽는다. 앱은 벤치 패널의 사전 점검과 연결에서 읽어 보내고, 벤치 패널의 장비 행과 툴팁, 무장 대화상자, 탐색의 벤치 행 아래 `이 PC` 행에서 보인다. 새 프로젝트와 예제의 `.gitignore`가 `*.bench.local.toml`을 뺀다.
- **규칙과 한계.** 자리는 공용 층 곁 하나뿐이고 옵션, 설정, 환경 변수로 바꾸지 않는다. 로컬 층은 공용 층에 있는 장비의 `address`, `unit`, `expect`, `settings`만 쓴다(그 밖은 `local-key-not-allowed`, `local-device-unknown`, `key-unknown`). 공용 층 `schema = 2`는 `address`를 비울 수 있고 `schema = 1`은 그대로 필수다. 두 층 모두 주소가 없는 장비는 `쓸 수 없음(주소 없음)`이다: 벤치 실행의 사전 점검이 거부하고(종료 2), 탐침은 묻지 않고, 연결 없는 안전화는 기록부 항목을 맞추지 않고, 엔진의 연결은 아무것도 열지 않고 거부한다. 로컬 층이 「없음」은 그 폴더에 그 이름의 항목이 없을 때뿐이다(판정 J131). 이름이 있는데 읽지 못하거나(대상이 없는 링크 포함), 폴더에 닿지 못하거나, 진단이 있으면 그 벤치를 쓰는 일이 원인과 함께 거부되고 공용 층만으로 진행하지 않는다. 세션의 실행과 수동 요청은 연결이 고정한 두 층과 다른 바이트면 거부되고, 그 기록은 머리의 장비 층과 같은 두 층의 바이트를 입력 사본에 담는다. 명령은 두 층을 읽은 뒤 첫 줄에 `hbs: 벤치 로컬 층: <경로>` 또는 `…: 없음`을 쓴다. 안전 지문은 합친 벤치로 짓고(로컬 `expect`가 지문을 바꾼다), 장비 잠금은 합친 주소로 건다. 벤치 실행의 기록(판 5)은 두 층의 바이트를 입력 사본에 담고 장비마다 값의 층을 적는다. 엔진은 앱이 보낸 `bench_local`을 자기가 읽은 것과 견주고 다르면 `bench_local_mismatch`로 거부한다. 앱(LB-G)은 사전 점검과 연결을 누를 때 두 층을 읽어 로컬 층의 경로와 다이제스트를 보낸다. 있는데 읽지 못한 로컬 층은 그 누름을 원인(`벤치 로컬 층 · …`)과 함께 끝내고 엔진에 아무것도 보내지 않는다. 벤치 패널의 장비 툴팁은 주소, 기대 신원, unit, 설정마다 `· 벤치 파일` / `· 벤치 로컬 층`을 붙이고(관찰이 있으면 엔진 근거의 출처), 두 층 모두 주소가 없는 장비 행은 `쓸 수 없음(주소 없음)`과 `Warning`이다. 벤치 설정 마법사도 새 벤치를 두 층으로 쓴다(FS-DUT-6). 「이 PC」 구역의 주소 칸은 사람이 부른 마지막 탐색의 답을 후보로 낸다(꾸러미 UXR-W3H). 벤치 쪽 「이 PC」 구역(`이 PC만의 값 · 커밋하지 않음(*.bench.local.toml)`)은 키 넷만 고치고, 확정한 값을 곧 로컬 층 파일에 쓴다(없으면 만든다. 범위 패치라 다른 바이트는 그대로, 엔진처럼 복호·합침을 거친 값만, 읽은 바이트가 그대로일 때만). 무장 동안(안전 항목 읽기 전용)과 로컬 층 문서에 저장 안 된 편집이 있을 때는 쓰지 않는다. 깨진 로컬 층은 원인과 함께 보이고 그대로 둔다. 무장 동안에는 원문 탭에서도 로컬 층을 고칠 수 없다(벤치 파일과 같은 안전 잠금).
- **검증.** 수용 항목 없음. 시험: `crates/hbs_bench/tests/local_layers/`, `crates/hbs_files/tests/bench_layers/`, `crates/hbs_wire/tests/control/bench_layers.rs`, `crates/hbs_wire/tests/bench_layer_header/`, `crates/hbs_record/tests/fold/mod.rs`, `crates/hbs_cli/src/bench/layers/tests.rs`, `crates/hbs_cli/tests/lb_n/`, `crates/hbs_cli/tests/fx_prof/bench.rs`, `crates/hbs_cli/tests/bench_run/interactive/bench_layers.rs`(엔진 제어의 사전 점검과 연결, 포트를 열지 않음). 앱(LB-G): `crates/hbs_workspace/tests/bench_local/`, `crates/hbs_station/tests/bench/mod.rs`의 `the_files_sent_carry_the_local_layer_the_model_read`, `crates/hbs_view_bench/tests/panel/lb_g.rs`, `crates/hbs_view_bench/tests/approval/mod.rs`의 `the_arming_dialogs_address_and_identity_rows_say_their_layer`, `crates/hbs_view_explorer/tests/explorer/rows.rs`의 `a_local_layer_is_its_benchs_child_and_alone_it_warns`, `crates/hbstudio/tests/aic_f/bench.rs`의 두 시험(재생 엔진이 받은 몸). 화면의 실물은 창 없는 시험만 보았다(소유자 확인 필요). 장비를 여는 길은 시험하지 않았다(실장비 미검증).
- **근거.** [ADR 0057](../adr/0057-local-bench-layer.md). [`hbs_bench.md`](../interfaces/hbs_bench.md) 33절, [`hbs_files.md`](../interfaces/hbs_files.md) 41절, [`hbs_cli.md`](../interfaces/hbs_cli.md)·[`hbs_wire.md`](../interfaces/hbs_wire.md)의 「P2-C」, [`hbs_record.md`](../interfaces/hbs_record.md)의 「기록 판 5」. 설명서 [벤치의 로컬 층](../manual/README.md#벤치의-로컬-층).
- **크레이트.** [`hbs_bench`], [`hbs_files`], [`hbs_cli`], [`hbs_wire`], [`hbs_record`], [`hbs_machine_store`], 앱의 [`hbs_workspace`], [`hbs_station`], [`hbs_view_bench`], [`hbs_view_explorer`], [`hbstudio`].

#### FS-DUT-12

이 PC에 저장된 무인 실행 허가를 앱에서 보고 사람이 하나씩 거둔다.

- **입구.** 메뉴 **벤치**, 벤치 패널의 더 보기, 팔레트 `hbstudio.bench.permits`(`벤치: 무인 실행 허가 목록`, 기본 키 없음). 행의 [거두기], 머리의 [새로 고침].
- **규칙과 한계.** 엔진이 그때 읽은 목록이고 머리가 그 시각을 말한다. 스스로 다시 읽지 않는다. 행의 낱말은 `hbs permit list`와 같고 만료된 허가도 보인다. 시각을 읽지 못하면 만료 여부는 `알 수 없음`이다. [거두기]는 처음 포커스가 [취소]인 확인 창을 거치고, 확인해야 엔진에 간다. 엔진의 답이 온 뒤에만 목록이 바뀐다. 거두기는 허가 하나만 지우고 무장을 풀거나 실행을 멈추지 않으며, 거둔 id로 시작하는 무인 실행은 `permit-missing`으로 거절된다. 벤치가 무장된 동안에도 거둘 수 있다. 거두기에는 명령, 키, AI 도구, 명령줄 명령이 없다. 엔진 세션이 닫히는 중이거나 제어 통로가 끝났거나 준비되기 전에 끝나 읽지 못했으면 그 까닭이 목록 안의 `쓸 수 없음({이유})` 줄이다(꾸러미 UXR-T2). 닫히는 중인 세션을 기다리거나 대신 열지 않는다: 끝난 뒤의 [새로 고침]이 새 세션을 연다.
- **검증.** ACC-7.43 자동 시험으로 확인(읽지 못한 까닭은 `crates/hbstudio/tests/uxr_t2/`). 실물 화면은 ACC-7.51 소유자 확인 필요.
- **근거.** DUT-12. [ADR 0072](../adr/0072-ui-review-wave-3.md)의 결정 1. [ux.md 2.3절](ux.md#23-첫-벤치의-흐름과-허가-요구-계약-변경-uxr-c4). [`hbs_view_bench.md`](../interfaces/hbs_view_bench.md), [`hbs_machine_store.md`](../interfaces/hbs_machine_store.md), [`hbs_wire.md`](../interfaces/hbs_wire.md). 설명서 [무인 실행 허가](../manual/README.md#무인-실행-허가).
- **크레이트.** [`hbs_view_bench`], [`hbs_station`], [`hbs_cli`], [`hbs_machine_store`], [`hbs_wire`], [`hbs_engine_client`], [`hbstudio`].

### 1.6 스크립트 형식 (HBT)

요구: [1.6절](requirements.md#16-스크립트-형식-hbt).

#### FS-HBT-1

테스트는 들여쓰기 DSL `.hbt`로 쓰고, 명령 지식 없이 구조와 토큰을 해석한다.

- **입구.** `.hbt` 파일(예: `templates/welcome/welcome.hbt`). 원문 편집기, `hbs check`, `hbs run`.
- **규칙과 한계.** 한 줄에 하나, 위에서 아래로 실행한다. 장비에 시키는 줄은 `역할.명령 이름=값`이다. 그룹, `repeat`, `for each`, `import`, 값 이어 쓰기가 있고 반복은 계획의 노드이고 메모리에 펼치지 않는다. 6.6절의 의미 표가 규범이고 표에 없는 조합은 오류다. 테스트에 장비 모델, 포트, 주소를 쓸 자리가 없다. 깊이 상한은 코드 상수 `MAX_DEPTH`이고 닿은 줄은 `depth-limit` 진단과 함께 깨진 줄로 남는다.
- **검증.** ACC-1.4, ACC-2.1 자동 시험으로 확인.
- **근거.** HBT-1, HBT-5, HBT-8, HBT-11. 설계 [6장](../design/06-script-format.md). [`hbs_script.md`](../interfaces/hbs_script.md).
- **크레이트.** [`hbs_script`], [`hbs_plan`].

#### FS-HBT-2

양에는 단위가 필수이고 수는 쓴 그대로 정확히 계산한다.

- **입구.** 테스트 줄의 값(`5 V`, `100 ms` 같은 것), 타입 파일의 단위.
- **규칙과 한계.** 기본 단위는 없다. 정확한 십진수이고 순수 계층에 부동소수가 없다. 팩은 타입 파일로 단위를 더하고 매니페스트에는 적지 않는다.
- **검증.** ACC-1.2 자동 시험으로 확인.
- **근거.** HBT-2. 설계 [6장](../design/06-script-format.md) 6.3절. [`hbs_schema.md`](../interfaces/hbs_schema.md).
- **크레이트.** [`hbs_schema`].

#### FS-HBT-3

판정 줄(`expect`, `always`, `never`, `watch`)과 관측 창(`within`)이 엔진 시계로 판정한다.

- **입구.** 테스트 줄.
- **규칙과 한계.** 창은 자기가 붙은 줄에서 세고 안의 줄이 모두 결정되면 끝난다. 조건 하나는 비교 하나이고 언어의 것이다. 부재는 워터마크가 창 끝을 지났을 때만 판정한다. 장벽 이전의 밀린 사건은 기대를 만족시키지 못한다. 출처가 「알 수 없음」이나 「지령(미확인)」이면 판정 불가이고, 확인되지 않는 자극 뒤의 부재 판정에는 「자극 미확인」이 붙는다.
- **검증.** ACC-2.5, ACC-3.6 자동 시험으로 확인.
- **근거.** HBT-3, HBT-4, HBT-13, ENG-8. 설계 [6장](../design/06-script-format.md) 6.4~6.6절. 설명서 [판정 읽는 법](../manual/README.md#판정-읽는-법).
- **크레이트.** [`hbs_engine`], [`hbs_plan`], [`hbs_script`].

#### FS-HBT-4

`setup`과 `teardown`은 테스트 범위와 파일 범위에 있고, 정리는 앞이 실패해도 돈다.

- **입구.** 테스트 줄 `setup`, `teardown`, `on fail continue`.
- **규칙과 한계.** 기대가 실패하면 기본으로 그 테스트를 멈추고 정리로 간다. `on fail continue`로 바꾼다. 정리의 실패는 「정리 실패」이고 판정은 그대로다.
- **검증.** ACC-1.5, ACC-2.5 자동 시험으로 확인.
- **근거.** HBT-6. 설계 [6장](../design/06-script-format.md) 6.7절.
- **크레이트.** [`hbs_engine`], [`hbs_plan`], [`hbs_record`].

#### FS-HBT-5

판정은 여덟이고 「판정 없음」은 어디서도 통과로 보이지 않는다.

- **입구.** 결과 줄, 결과 패널, 내보낸 문서.
- **규칙과 한계.** 통과 / 실패 / 판정 불가(이유) / 미평가(이유) / 오류 / 건너뜀(이유) / 중단 / 판정 없음. 판정 줄이 하나도 없는 테스트는 「판정 없음」이다.
- **검증.** ACC-1.10, ACC-2.5 자동 시험으로 확인.
- **근거.** HBT-7. 설계 [6장](../design/06-script-format.md) 6.7절, [7장](../design/07-engine.md). [`hbs_record.md`](../interfaces/hbs_record.md) 6절.
- **크레이트.** [`hbs_record`], [`hbs_schema`], [`hbs_view_results`].

#### FS-HBT-6

형식은 무손실이다: UTF-8, BOM과 줄바꿈 종류 보존, `직렬화(해석(바이트)) == 바이트`.

- **입구.** 모든 프로젝트 텍스트(`.hbt`, TOML)의 열기, 편집, 저장.
- **규칙과 한계.** 편집은 건드린 바이트만 바꾼다. 줄마다 `LineId`가 있고 되돌리기 이력은 코드 상수(`HISTORY_LIMIT`, `HISTORY_BYTES`)로 묶인다.
- **검증.** ACC-1.1, ACC-1.4 자동 시험으로 확인.
- **근거.** HBT-9, EDT-2. 설계 [6장](../design/06-script-format.md) 6.2·6.10절. [`hbs_text.md`](../interfaces/hbs_text.md).
- **크레이트.** [`hbs_text`], [`hbs_script`], [`hbs_files`].

#### FS-HBT-7

진단마다 파일:줄:칸, 바이트 범위, 고정된 종류 이름이 붙는다.

- **입구.** 원문 편집기의 진단 띠, 문제 패널, `hbs check`의 표준 오류.
- **규칙과 한계.** 깨진 줄 하나에 진단 하나를 내고 다음 줄에서 해석을 잇는다. 「풀리지 않음」(`unresolved`)은 별도의 심각도다. 명령줄의 진단 줄 꼴은 `{경로}:{줄}:{칸} {심각도}[{종류}] {메시지}`다.
- **검증.** ACC-1.4, ACC-2.1 자동 시험으로 확인.
- **근거.** HBT-10. 설계 [6장](../design/06-script-format.md) 6.9절. [`hbs_cli.md`](../interfaces/hbs_cli.md) 7.3절.
- **크레이트.** [`hbs_script`], [`hbs_plan`], [`hbs_schema`], [`hbs_cli`].

#### FS-HBT-8

`hbs fmt`와 편집기의 「문서 정리」가 요청했을 때만 표준 표기로 정리한다.

- **입구.** `hbs fmt <file.hbt>... [--check]`, 팔레트 `hbstudio.editor.format_document`.
- **규칙과 한계.** 사용자가 친 글자를 저절로 고치지 않는다. 편집기의 정리는 되돌릴 수 있는 편집 한 걸음이다. `--check`는 쓰지 않고 바뀔 파일을 알리며 종료 1이다. 읽지 못함, UTF-8 아님, 정리 거절, 디스크에서 바뀜, 저장 실패는 2다.
- **검증.** ACC-2.1 자동 시험으로 확인.
- **근거.** HBT-12. [`hbs_cli.md`](../interfaces/hbs_cli.md) 19절.
- **크레이트.** [`hbs_cli`], [`hbs_script`], [`hbstudio`].

#### FS-HBT-9

사람에게 묻는 줄: `ask "<질문>"`(판정 줄)과 `operator "<지시>"`(판정하지 않는 사람의 단계).

- **입구.** 테스트 줄. 앱의 실행에서는 실행·디버그 패널 맨 위의 물음에 답한다.
- **규칙과 한계.** 사람이 예라고 하면 통과, 아니오면 실패다. 답은 사람만 한다(AI 도구 없음). `within` 창 안과 `watch`가 무장된 동안에는 쓰지 않는다(정적 검사 오류). 기다림의 한계는 일시 정지 한계와 같은 엔진 상수(`PAUSE_LIMIT_MS`)이고 프로필은 줄이기만 한다. 명령줄 `hbs run`과 무인 허가 실행은 판정 불가(운영자 없음)이고 `operator`는 그 테스트를 끊는다. 한계가 지난 줄은 판정 불가(운영자 응답 시간 넘김)이다. 시뮬레이션에서는 기다리는 동안 가상 시간이 흐르지 않는다. 답과 시각은 기록 판 4에 남고 답한 사람의 신원은 적지 않는다. CSV 형식으로 옮기지 않는다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_cli/tests/fx_ask1/`, `crates/hbs_view_run/tests/run/fx_ask2.rs`, `crates/hbs_runs/tests/runs/fx_ask3.rs`.
- **근거.** HBT-15. [ADR 0043](../adr/0043-operator-lines-and-ai-turns.md). [`hbs_record.md`](../interfaces/hbs_record.md) 「기록 판 4: 사람의 줄」. 설명서 [사람에게 묻는 줄](../manual/README.md#사람에게-묻는-줄).
- **크레이트.** [`hbs_script`], [`hbs_plan`], [`hbs_engine`], [`hbs_record`], [`hbs_cli`], [`hbs_runs`], [`hbs_view_run`].

### 1.7 엔진과 안전 (ENG)

요구: [1.7절](requirements.md#17-엔진과-안전-eng).

#### FS-ENG-1

`hbs.exe`는 창 없는 엔진이자 CI 실행기다. 명령 열하나, 도움말, 사용법 오류, 출력 언어를 공통으로 가진다.

- **입구.** `hbs help`, `hbs --help`, `hbs [--lang en|ko] <command>`.
- **규칙과 한계.** 명령은 `run`, `fmt`, `check`, `plan`, `export`, `engine`, `pack`, `probe`, `safe`, `permit`, `help`다(3.1절). 사용법 오류는 아무것도 읽거나 쓰지 않고 종료 2다. `hbs help`와 `hbs --help`는 인자를 받지 않는다: `hbs help extra`는 `hbs: unknown argument: extra`와 run 사용법 줄, 2다(검토 BB3-FN의 F6, 꾸러미 BB3-FIX-FN. 앞에는 `help` 자신을 모르는 인자로 말했다). `--lang`은 명령 앞에 한 번이고 기본은 영어다. 환경 변수와 앱 설정을 읽지 않는다. `fmt`, `export`, `help` 밖의 명령은 `hbs.exe` 곁의 설치 배치와 사용자 팩 자리를 찾지 못하면 아무것도 읽지 않고 2로 끝난다. gpui를 쓰지 않는다.
- **검증.** ACC-1.6, ACC-7.5 자동 시험으로 확인.
- **근거.** ENG-1, UI-14. 설계 [7장](../design/07-engine.md) 명령줄. [`hbs_cli.md`](../interfaces/hbs_cli.md) 3·4·8절과 「FR 수정 FX-CLI」. 설명서 [명령줄과 종료 코드](../manual/README.md#명령줄과-종료-코드).
- **크레이트.** [`hbs_cli`], [`hbs_files`], [`hbs_schema`].

#### FS-ENG-2

실행 핵은 IO가 없는 순수 상태 기계이고 시계와 장비를 주입받는다.

- **입구.** 없음(엔진 호스트가 몬다).
- **규칙과 한계.** 기한, 사다리, 판정의 모든 시간 논리가 여기에 있다. 비동기 런타임이 없다. 시험은 주입한 가상 시계로 하고 sleep을 쓰지 않는다.
- **검증.** ACC-1.5 자동 시험으로 확인.
- **근거.** ENG-2, QLT-5. 설계 [7장](../design/07-engine.md). [`hbs_engine.md`](../interfaces/hbs_engine.md).
- **크레이트.** [`hbs_engine`].

#### FS-ENG-3

모든 호출이 가드를 지나고, 한계를 넘는 호출은 거부한다. 깎아서 보내지 않는다.

- **입구.** 없음(테스트, 그룹, 코드 명령 콜백, 수동 조작, 디버그의 모든 장비 호출).
- **규칙과 한계.** 가드만 `CheckedCall`을 만들고 장비 링크는 그것만 받는다. 효과 등급을 무장 상태와 견준다. 최대 초과와 음수는 거부하고 레일 하한 아래는 「정격 하한 미만」이다. 위반은 `limit_refused`다. 같은 한계를 계획에서 정적으로도 본다.
- **검증.** ACC-1.5, ACC-3.2, ACC-3.22, ACC-3.27 자동 시험으로 확인(ACC-3.22는 쌍둥이와 결함 장치 위의 증명).
- **근거.** ENG-3, CHK-7. 설계 [7장](../design/07-engine.md) 가드와 한계. [`hbs_engine.md`](../interfaces/hbs_engine.md), [`safety-gate.md`](../interfaces/safety-gate.md). [quality-rules.md](../architecture/quality-rules.md) 7장.
- **크레이트.** [`hbs_engine`], [`hbs_plan`], [`hbs_link`].

#### FS-ENG-4

사전 조건은 타입이 선언하고 엔진이 본다.

- **입구.** 없음(`supply.on`, `supply.clear_trip` 같은 동작).
- **규칙과 한계.** `supply.on`은 마지막 무효화 사건 뒤에 설정값을 되읽었고 그 값이 한계 안일 때만 나간다. 남의 설정값으로는 나가지 않는다. 되읽지 못하는 드라이버는 「설정값을 확인할 수 없음」이다. `clear_trip`에는 `requires_fresh`가 있다.
- **검증.** ACC-1.5, ACC-3.2, ACC-3.28 자동 시험으로 확인.
- **근거.** ENG-5. 설계 [3장](../design/03-device-types.md), [7장](../design/07-engine.md).
- **크레이트.** [`hbs_engine`], [`hbs_catalog`].

#### FS-ENG-5

전원을 넣으려면 사람이 무장한다. 무장 대화상자가 무장에 묶이는 것을 모두 보인다.

- **입구.** 벤치 패널의 [무장]과 `hbstudio.bench.arm`, 무장 대화상자(셸 대화상자 `hbstudio.bench.approval`)의 장비별 승인, [무장 유지]와 `hbstudio.bench.keep`. 명령줄은 허가로 무장한다(FS-ENG-11).
- **규칙과 한계.** 무장은 벤치 세션에 한 번이다. 토큰은 엔진 메모리에만 있고 안전 지문(한계, 역할, 안전 위치와 순서, 영역, 허용 목록, 한계 시간, 배선, 장비 신원)에 묶여 그것이 바뀌면 풀린다. 안전 상태로, 연결 끊김, 어댑터 재시작, 유휴 한계 만료(`IDLE_LIMIT_MS`), 절전에도 풀린다. 무장할 때 OVP, OCP, 계측기 워치독을 넣고 받아들인 값을 되읽는다. 일부만 들어가면 무장을 거부한다. 대화상자의 기본 단추는 취소이고, 소프트웨어가 비상 정지가 아니라고 말한다. 무장 안 됨에서는 전원 컨트롤이 꺼져 있다. 전원을 내리는 일은 언제나 된다. 무장 확인의 응답은 사람만 한다.
- **검증.** ACC-3.6, ACC-4.1 자동 시험으로 확인. 첫 실장비 무장은 ACC-4.4 소유자 확인 필요(장비 없음).
- **근거.** ENG-4, ENG-7, UI-4. 설계 [7장](../design/07-engine.md) 무장. [`hbs_view_bench.md`](../interfaces/hbs_view_bench.md). 설명서 [무장](../manual/README.md#무장).
- **크레이트.** [`hbs_engine`], [`hbs_view_bench`], [`hbs_station`], [`hbs_cli`].

#### FS-ENG-6

모든 종료 경로가 안전 계획을 실행하고, 실행마다 채널별 끝 상태표를 남긴다.

- **입구.** 없음(정상 종료, 정지, 안전 상태로, 오류, 어댑터 멈춤·죽음, 제어 쪽 EOF, 심장박동 끊김, 한계 만료, 콘솔 신호, 로그오프, 절전, 엔진 충돌).
- **규칙과 한계.** `device.safe`와 stdin EOF가 같은 계획을 실행한다. 순서는 `safe_order`이고 없으면 energize 역순이다. 사다리는 고정이고 최악 안전화 시간을 장비별로 계산한다. 장비 하나의 실패가 나머지를 막지 않는다. 안전 동작이 아닌 동작이 켠 것도 범위 끝과 실행 끝에 내린다. 끝 상태는 확인됨 / 지령됨(확인 불가) / 실패 / 알 수 없음이다. 소프트웨어는 비상 정지가 아니다: 트리 강제 종료에는 계측기 워치독과 OVP/OCP만 남는다. 사다리가 종료·재시작 걸음의 기한으로 채널을 `알 수 없음`으로 닫은 뒤에 온 그 걸음의 결과(늦은 결과)는 실행이 기다려 기록(`connection` 줄의 `restarted_late`, `restart_failed_late`, `ended_late`, `end_failed_late`)과 화면(벤치의 까닭)에 보이고, 끝 상태를 바꾸지 않는다. 늦게 열린 어댑터는 아무것도 받지 않고 곧 닫힌다. 사다리가 어댑터를 끝내고 다시 열지 못한 접속점은 그 벤치 세션에서 무장·수동 조작이 거부되고, 뒤의 안전화는 보냄 없이 그 채널을 `알 수 없음`(어댑터 없음)으로 닫는다(꾸러미 ENG-LATE, [hbs_engine.md](../interfaces/hbs_engine.md) 17.9.1절).
- **검증.** ACC-3.1, ACC-3.3, ACC-3.4, ACC-3.5, ACC-3.16, ACC-3.18, ACC-3.20, ACC-3.29, ACC-5.1 자동 시험으로 확인.
- **근거.** ENG-6, ENG-7, EXE-5. 설계 [7장](../design/07-engine.md) 안전 계획과 사다리, 종료 경로. [`safety-gate.md`](../interfaces/safety-gate.md).
- **크레이트.** [`hbs_engine`], [`hbs_adapter`], [`hbs_rpc`], [`hbs_link`], [`hbs_cli`], [`hbs_record`].

#### FS-ENG-7

「안전 상태로」는 뿌리 수준의 동작이고 어떤 글자 칸이나 모달도 삼키지 못하는 전용 키가 있다.

- **입구.** `ctrl-shift-f12`, 상태 표시줄 첫 자리의 [안전 상태로], 벤치 패널의 단추(`hbstudio.bench.safe`).
- **규칙과 한계.** 키는 `DEDICATED_KEYS`에 있어 한글 조합 중에도 듣고 설정 창에서도 동작한다. 지금 호출을 취소하고 정리를 건너뛰되 안전 순서는 건너뛰지 않는다. 무장이 풀린다. 상태 표시줄의 단추는 벤치가 연결된 동안과, 연결이 없어도 통전 기록부에 채널이 남았거나 기록부를 읽지 못한 동안에 보인다. 벤치 패널의 전폭 [안전 상태로]는 탐색·연결·무장 동작 아래에 있고, 꺼진 이유는 바로 아래 한 줄에 표시한다. 실장비가 연결된 창을 닫으면 「안전 상태로 만들고 닫기 / 취소」를 묻는다.
- **검증.** ACC-4.1 자동 시험으로 확인.
- **근거.** UI-3. 설계 [10장](../design/10-ui.md). [ux.md 7.1절](ux.md#71-키-요구). [`hbs_shell.md`](../interfaces/hbs_shell.md). 설명서 [안전 상태로 단추](../manual/README.md#안전-상태로-단추).
- **크레이트.** [`hbs_shell`], [`hbstudio`], [`hbs_station`], [`hbs_engine`].

#### FS-ENG-8

연결 없이 안전 상태로와 `hbs safe`: 통전 기록부에 남은 채널에 안전 동작을 보내고 되읽는다.

- **입구.** 벤치 패널의 연결 없는 [안전 상태로], 명령줄 `hbs safe --bench <file>`.
- **규칙과 한계.** DUT 프로필 없이, 그 벤치 파일의 장비 주소와 unit에 맞는 기록부 항목만 다룬다. 맞지 않는 항목은 지령하지 않고 남기며 「안전 미확인」 줄을 쓴다. 모두 확인됨이고 맞지 않은 항목이 없을 때만 종료 0, 확인되지 않은 채널이 있으면 4다. 앱과 명령줄이 같은 함수를 쓴다.
- **검증.** 수용 항목 없음. 실장비 미검증(설명서 「지금 판의 한계」). 시험: `crates/hbs_station/tests/bench/recovery.rs`, `crates/hbstudio/tests/fx_safe/`.
- **근거.** DUT-8, ENG-6. [`hbs_cli.md`](../interfaces/hbs_cli.md) 「벤치 실행과 단독 명령」. 설명서 [연결 없이 안전 상태로](../manual/README.md#연결-없이-안전-상태로).
- **크레이트.** [`hbs_cli`], [`hbs_station`], [`hbs_view_bench`], [`hbs_machine_store`].

#### FS-ENG-9

시간을 정직하게 다룬다: 동작과 증거는 구간과 시계 이름으로 기록하고 판정은 엔진 시계로 한다.

- **입구.** 없음. 결과의 증거 행이 시계 이름과 구간을 보인다.
- **규칙과 한계.** 시뮬레이션은 가상 시계(`virtual`), 벤치는 엔진 시계(`engine`)다. 어댑터 시계로 하는 판정 산술은 없다(제외).
- **검증.** ACC-2.5, ACC-3.6, ACC-3.23 자동 시험으로 확인.
- **근거.** ENG-8. 설계 [6장](../design/06-script-format.md) 6.5절, [7장](../design/07-engine.md) 시간. 설명서 [시뮬레이션과 벤치의 시각](../manual/README.md#시뮬레이션과-벤치의-시각).
- **크레이트.** [`hbs_engine`], [`hbs_wire`], [`hbs_record`], [`hbs_sim`].

#### FS-ENG-10

실행은 저장된 파일로만 하고, 앱과 엔진이 같은 바이트로 각자 계획을 지어 입력 다이제스트를 견준다.

- **입구.** 실행 설정 화면의 [저장하고 실행].
- **규칙과 한계.** 저장하지 않은 편집이 있으면 먼저 저장한다. 다이제스트가 다르면 오류다. 기록은 입력의 정확한 바이트를 내용 주소로 `inputs`에 저장한다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_cli/tests/run_digests/`, `crates/hbs_workspace/tests/run_inputs/`.
- **근거.** ENG-9. 설계 [7장](../design/07-engine.md). [`hbs_cli.md`](../interfaces/hbs_cli.md) 6.5절.
- **크레이트.** [`hbs_cli`], [`hbs_files`], [`hbs_workspace`], [`hbs_runs`], [`hbs_run_store`].

#### FS-ENG-11

무인 명령줄 실행은 사람이 발급한 만료형 허가로만 실장비를 무장한다.

- **입구.** 벤치 패널의 [무인 실행 허가]와 `hbstudio.bench.permit`, 명령줄 `hbs run … --bench <file> --arm <permit id>`, 목록 `hbs permit list [--format csv]`.
- **규칙과 한계.** 허가는 사용자와 PC마다 프로젝트 밖에 저장하고 만료가 있다. 벤치, DUT 프로필, 장비 신원(선택으로 테스트 묶음)에 묶인다. 전원을 대는 모든 역할에 계측기 워치독이 있어야 하고 없으면 기록에 남는 명시 플래그가 필요하다. 허가가 없으면 장비를 열기 전에 `permit-missing`으로 거절한다. 이 PC에 저장된 허가는 앱의 허가 목록(FS-DUT-12)과 `hbs permit list`로 보고, 거두는 것은 앱의 목록에서 한다. 벤치 패널은 이 앱 실행에서 발급한 허가를 줄마다 보이고, 거둔 것에는 `거둠`을 붙인다. 허가 발급은 사람만 한다.
- **검증.** 수용 항목 없음. 실장비 무장은 소유자 확인 필요(ACC-4.4). 시험: `crates/hbs_cli/tests/fx_cli2/permits.rs`, `crates/hbs_machine_store/tests/storage/mod.rs`.
- **근거.** ENG-10, O3. 설계 [7장](../design/07-engine.md) 무장, [15장](../design/15-owner-decisions.md). 설명서 [무인 실행 허가](../manual/README.md#무인-실행-허가), [hbs permit list](../manual/README.md#hbs-permit-list).
- **크레이트.** [`hbs_machine_store`], [`hbs_cli`], [`hbs_view_bench`], [`hbs_station`].

#### FS-ENG-12

디버거의 쓰기와 굽기를 영역 한계로 검사하고, 이미지 구간은 제품의 판독기로 읽어 대조한다.

- **입구.** DUT 프로필의 디버거 영역과 `[image]`, `hbs run --image <name>=<path>`, 실행 설정 화면의 이미지 바꿔치기.
- **규칙과 한계.** 읽지 못하는 형식은 거부한다. 알 수 없는 형식을 원시 이진으로 읽는 것은 프로필의 `format` 선언이 있을 때만이다. 쓰기 너비(`write16/32/64`)도 영역 검사를 받는다. `destructive` 동작은 보드 신원 확인 뒤에만 나간다.
- **검증.** ACC-2.3, ACC-3.25, ACC-3.26 자동 시험으로 확인.
- **근거.** ENG-11. 설계 [7장](../design/07-engine.md). [`hbs_files.md`](../interfaces/hbs_files.md), [`hbs_bench.md`](../interfaces/hbs_bench.md) 31.5절.
- **크레이트.** [`hbs_files`], [`hbs_engine`], [`hbs_bench`], [`hbs_cli`].

#### FS-ENG-13

앱은 `hbs.exe engine`과 부모의 stdio로만 이야기한다(제어 통로).

- **입구.** `hbs engine`(사람이 칠 명령이 아니다). 앱은 엔진 세션이 없을 때 띄운다. 시뮬레이션 실행이 연 세션은 그 실행이 끝나면 닫고, 벤치 연결은 연결 동안 쥔다.
- **규칙과 한계.** 소켓이 없다. 제어 쪽은 심장박동을 보낸다. 엔진은 제어 쪽에 쓰다가 막히지 않고, 출력 큐가 넘치면 제어 쪽을 잃은 것으로 친다. 받을 수 없는 줄을 받으면 제어를 잃는다(`protocol_fault`). 엔진의 끝 코드는 세션의 끝을 말하고 한 판단(`engine_control.rs`의 `Ending`)을 지난다: 제어 쪽이 닫은 끝(한가할 때의 `engine.shutdown`, 쥔 실행이나 열린 벤치 연결이 없을 때의 `eof`)은 0, 받을 수 없는 줄·출력 실패·쥔 것이 있을 때의 `eof`·심장박동 만료(`heartbeat_expired`, 실행이 없어도)·실행을 쥐지 않은 동안의 엔진 안의 실패는 2, 제어 상실이 끊은 실행의 끝 상태가 확인되지 않았으면(그 실행의 4) 4(`Unconfirmed`)이고 4가 먼저다(꾸러미 FU3-ENG, 판정 J73·J75·J76). 엔진 안의 실패가 실행을 쥔 차례에 일어나도 4다: 엔진은 그 실행의 끝을 읽지 않고 끝난다(`Ending::turn`, 꾸러미 FU3-FIX-C, 리뷰 A-F6, 판정 J90). 꾸러미 BB3-FIX-FN이 더한 사실: 입력의 끝이 먼저 와 마지막 답을 쓰지 못한 것도 출력 실패라 stderr 한 줄과 2다(검토 BB3-FN의 F2. 앞에는 버려 0이었다). 실행 폴더 전에 거부된 시작은 아무것도 쥐지 않아, 그 뒤의 입력의 끝은 0이다(판정 J96의 2. 답하지 않은 시작 동안의 상실은 그 답이 정하고, 답이 오지 않으면 쥔 것으로 친다). 쥔 것 없이 줄 가운데서 끝난 입력(잘린 마지막 줄)은 0이고 stderr에 `hbs: Engine control: Unavailable (Transport message: stdin · EOF before LF · <잘린 줄>)` 한 줄을 쓴다(판정 J96의 1). 쥔 것 없이 읽기 고장으로 끝난 입력도 같은 꼴의 한 줄과 0이다. 그 고장이 입력의 끝만으로 와도 같다(검토 BB3-FN의 F13, 판정 J103의 N1). 심장박동은 실행(걸린 시작 포함)이나 열린 벤치 연결이 있을 때만 잰다(판정 J96의 4). UTF-8이 아닌 제어 줄의 발췌는 ` · ` 뒤의 16진이다(`… · ff fe 41`, 검토 BB3-FN의 F9). 출력 실패의 stderr 줄은 쓰지 못한 프레임을 발췌로 실어 끝의 LF가 들고, 그래서 `)`가 다음 줄에 선다(열린 한계, 판정 J103의 N2). 실행 중이던 실행은 제어 상실로 중단되고 성공으로 끝나지 않는다. 모델 계층은 `hbs_engine_client`로만 엔진에 닿고 장비나 통신 코드를 링크하지 않는다.
- **검증.** ACC-3.3, ACC-3.8, ACC-3.24 자동 시험으로 확인. 꾸러미 BB3-FIX-FN의 실제 `hbs.exe engine` 시험은 `crates/hbs_cli/tests/bb3_fn/mod.rs`(`the_last_answer_the_engine_cannot_write_ends_it_with_2`, `a_start_refused_before_its_folder_holds_nothing_at_the_end_of_the_input`, `a_last_line_cut_by_the_end_of_the_input_is_said_and_ends_with_0`, `a_control_line_that_is_not_utf8_is_said_in_hex_after_its_separator`), 입력의 끝만으로 온 고장의 줄은 단위 시험 `engine_control::ending_tests::the_end_of_the_input_by_a_fault_is_said_and_its_close_is_not`뿐이다(그 사건을 프로세스로 홀로 만들 수 없다).
- **근거.** ENG-12. 설계 [7장](../design/07-engine.md) 프로세스 모델. [`hbs_engine_client.md`](../interfaces/hbs_engine_client.md), [`hbs_wire.md`](../interfaces/hbs_wire.md), [`hbs_cli.md`](../interfaces/hbs_cli.md) 22.5절. 설명서 [hbs engine](../manual/README.md#hbs-engine).
- **크레이트.** [`hbs_cli`], [`hbs_engine_client`], [`hbs_wire`], [`hbs_station`], [`hbs_runs`].

#### FS-ENG-14

엔진이 접속점마다 어댑터 프로세스 하나를 띄워 호스팅하고, 제품 어댑터 런타임이 EOF에 안전 계획을 실행한다.

- **입구.** 없음.
- **규칙과 한계.** 어댑터는 "닫혀도 죽이지 않는 job"으로 띄운다(`SafeOnEof`). 접속점은 `ENDPOINTS_MAX`(16)까지다. 런타임은 장비 IO와 독립인 스레드로 EOF를 보고, 읽은 순간을 단조 카운터로 찍고, credit을 지킨다. 엔진이 죽으면 살아 있는 어댑터가 저장된 안전 계획을 실행하고 끝난다. 멈춘 어댑터는 혼자 죽고 안전을 위해 한 번 재시작된다. credit 거절은 "연결이 끝남"과 "차선이 참"을 가른다.
- **검증.** ACC-3.4, ACC-3.5, ACC-3.16, ACC-3.19, ACC-3.24, ACC-3.30 자동 시험으로 확인.
- **근거.** TYP-5, ENG-6. [`hbs_link.md`](../interfaces/hbs_link.md), [`hbs_adapter.md`](../interfaces/hbs_adapter.md), [`hbs_rpc.md`](../interfaces/hbs_rpc.md).
- **크레이트.** [`hbs_link`], [`hbs_adapter`], [`hbs_rpc`].

#### FS-ENG-15

테스트를 실제 벤치에서 실행한다(벤치 대상).

- **입구.** 실행 설정 화면의 「대상 · 벤치 실행」(연결된 벤치가 있을 때), 명령줄 `hbs run … --bench <file> --arm <permit id>`.
- **규칙과 한계.** 안전 관문을 통과한 커밋이 켰다. 사전 점검은 모든 역할의 배선을 요구한다. 결과에 원천 「벤치 드라이버」(검증 수준과 함께)와 끝 상태표가 붙는다. 프로필은 하나다. 실제 시간으로 돈다. 명령줄 벤치 실행에는 앱의 확인 창이 없고 무장은 미리 발급한 허가로 한다.
- **검증.** ACC-3.13 자동 시험으로 확인(관문을 통과한 커밋이 켬). 실물은 ACC-4.4 소유자 확인 필요(장비 없음).
- **근거.** ENG-13, PRD-1. 설계 [12장](../design/12-migration.md) 안전 관문. [`hbs_cli.md`](../interfaces/hbs_cli.md) 「벤치 실행과 단독 명령」.
- **크레이트.** [`hbs_cli`], [`hbs_engine`], [`hbs_link`], [`hbs_runs`], [`hbs_station`].

### 1.8 시뮬레이션 (SIM)

요구: [1.8절](requirements.md#18-시뮬레이션-sim).

#### FS-SIM-1

타입마다 데이터로 된 시뮬레이션 쌍둥이가 있고, 표준 타입과 팩 타입을 같은 해석기가 돌린다.

- **입구.** 타입 파일의 쌍둥이 선언.
- **규칙과 한계.** 쌍둥이는 기술 파일을 해석하지 않는다(gate의 `api` 규칙). 읽기의 갈래 `case`가 있다.
- **검증.** ACC-1.10, ACC-2.5 자동 시험으로 확인.
- **근거.** SIM-1, SIM-7. 설계 [3장](../design/03-device-types.md), [7장](../design/07-engine.md) 시뮬레이션. [`hbs_sim.md`](../interfaces/hbs_sim.md).
- **크레이트.** [`hbs_sim`], [`hbs_catalog`].

#### FS-SIM-2

시뮬레이터 호스트 `hbs-sim.exe`가 한 실행의 모든 역할을 쌍둥이로 내놓는다.

- **입구.** `hbs run … --simulated`, 앱의 「대상 · 시뮬레이션 실행」. 엔진이 띄운다.
- **규칙과 한계.** 벤치 파일이 필요 없고 장비 드라이버 프로세스를 띄우지 않는다. 예외는 `host_only` 코드 명령의 팩 프로세스다. 실행 폴더 경로가 258자를 넘으면 폴더를 만들기 전에 거부한다. 시험 전용 결함 호스트 `hbs-sim-faults.exe`가 같은 크레이트에 있다.
- **검증.** ACC-1.6 자동 시험으로 확인.
- **근거.** SIM-2. [`hbs_sim.md`](../interfaces/hbs_sim.md) 17~27절.
- **크레이트.** [`hbs_simhost`], [`hbs_sim`].

#### FS-SIM-3

DUT의 시뮬레이션 모델이 쌍둥이들을 잇는다.

- **입구.** 프로필이 가리키는 모델 파일(예: `templates/welcome/board.sim.toml`).
- **규칙과 한계.** 모델은 작은 규칙들이고 조건은 `.hbt`의 조건 문법 그대로다. 효과 `emit`, `put`과 응답 규칙 `on`이 있다. 모델이 없으면 세션에 「DUT 모델 없음」이 붙는다. 프로필에 없는 역할이나 쌍둥이에 없는 이름은 사전 점검의 `model-role-unknown`, `model-name-unknown`이다.
- **검증.** ACC-2.5 자동 시험으로 확인.
- **근거.** SIM-3. 설계 [7장](../design/07-engine.md), [14장](../design/14-example.md). [`hbs_bench.md`](../interfaces/hbs_bench.md) 5절. 설명서 [시뮬레이션 모델](../manual/README.md#시뮬레이션-모델).
- **크레이트.** [`hbs_bench`], [`hbs_sim`], [`hbs_script`].

#### FS-SIM-4

시뮬레이션의 시간은 가상이고 엔진이 소유한다. 실제 속도로 맞춰 보는 것은 실행의 선택이다.

- **입구.** 실행 설정 화면의 「실제 속도」.
- **규칙과 한계.** 실제 속도에서도 시뮬레이터, 엔진, 기록이 주고받는 것은 같고 기록은 바뀌지 않는다. 벤치 실행에서는 「쓸 수 없음(벤치 실행은 실제 시간)」이다. 시뮬레이션에서 도는 코드 명령을 부르는 실행은 실제 속도로 시작하지 않는다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_cli/tests/fx_start/mod.rs`, `crates/hbs_view_run/tests/run/fx_start.rs`.
- **근거.** SIM-4. 설계 [7장](../design/07-engine.md). 설명서 [실제 속도](../manual/README.md#실제-속도).
- **크레이트.** [`hbs_cli`], [`hbs_view_run`], [`hbs_runs`], [`hbs_sim`].

#### FS-SIM-5

쌍둥이가 없는 역할과 `host_only`를 선언하지 않은 코드 명령은 사전 점검에서 「시뮬레이션할 수 없음」으로 거부한다.

- **입구.** 사전 점검(`hbs run --simulated`, 앱의 실행).
- **규칙과 한계.** 일부만 시뮬레이션되는 실행은 없다. `sim = "host_only"`인 코드 명령은 시뮬레이션 세션에서 돌고 그 장비 호출은 가드를 지나 쌍둥이가 받는다. 허용 안 된 팩의 `host_only` 명령은 `code-host-unavailable`이다.
- **검증.** ACC-2.4 자동 시험으로 확인(사전 점검). `host_only` 몫은 수용 항목 없음. 시험: `crates/hbs_plan/tests/preflight/fx_eng3.rs`, `crates/hbs_cli/tests/fx_simcmd/`.
- **근거.** SIM-5, SIM-2. [ADR 0041](../adr/0041-host-only-code-commands-in-simulation.md).
- **크레이트.** [`hbs_plan`], [`hbs_cli`], [`hbs_link`].

#### FS-SIM-6

시뮬레이션 라벨은 모든 보기, 내보내기, 종료 코드에서 유지된다.

- **입구.** 결과 줄의 `[Simulation run]`, 결과 패널, JUnit의 묶음 이름 `[simulated]`, 기록 머리.
- **규칙과 한계.** 시뮬레이션 실행이 검증하는 것은 테스트, 계획, 엔진이고 드라이버가 아니다. 기록 머리가 그렇게 적는다. 종료 코드 0은 벤치 검증이 아니다.
- **검증.** ACC-3.10, ACC-4.2 자동 시험으로 확인.
- **근거.** SIM-6. 설계 [7장](../design/07-engine.md), [13장](../design/13-risks-and-exclusions.md).
- **크레이트.** [`hbs_record`], [`hbs_runs`], [`hbs_view_results`], [`hbs_cli`].

### 1.9 편집과 보기 (EDT)

요구: [1.9절](requirements.md#19-편집과-보기-edt).

#### FS-EDT-1

`.hbt`와 TOML 전용의 여러 줄 원문 편집기.

- **입구.** 문서 탭의 원문 보기. 문맥 메뉴, 줄 번호와 gutter.
- **규칙과 한계.** 최소 기능은 [ux.md 4절](ux.md#4-테스트-편집기)의 목록이다. 범용 코드 에디터가 아니다(멀티 커서, LSP, vim 모드 없음). 메뉴·팔레트·문맥 메뉴의 「붙여넣기」 가용성은 키트가 아는 클립보드로 정한다: 앱의 복사·잘라내기와 붙여넣기가 그 앎을 바로 고치고, 앱 창이 다시 활성이 되면 잊었다가 다음에 물을 때 한 번 읽는다. 그래서 다른 프로그램에서 복사한 글은 앱 창으로 돌아온 뒤 반영된다. 창이 활성인 채 활성이 되지 않은 프로그램이 클립보드를 쓰면 다음 활성이나 붙여넣기까지 모른다. 붙여넣기 키와 명령 자체는 늘 그때 클립보드를 읽는다(검토 BB3-UI의 F11, 꾸러미 BB3-FIX-UI, 시험 `crates/hbs_ui/src/clipboard.rs`의 `the_kit_reads_the_clipboard_once_until_it_forgets`, `crates/hbstudio/tests/fx_auth/context_menu.rs`의 `clipboard_availability_matches_in_edit_menu_and_palette`). 편집은 무손실이고 원문 편집과 폼 편집은 같은 문서와 같은 이력을 쓴다. 여는 한도는 `DOCUMENT_MAX_BYTES`, `LINE_MAX_BYTES`이고 넘으면 열지 않는다. TOML 파일도 범위 패치로 건드린 바이트만 바꾼다.
- **검증.** ACC-1.1, ACC-1.7, ACC-2.3, ACC-2.7, ACC-2.10 자동 시험으로 확인.
- **근거.** EDT-1, EDT-2. 설계 [10장](../design/10-ui.md). [`hbs_ui.md`](../interfaces/hbs_ui.md), [`hbs_view_source.md`](../interfaces/hbs_view_source.md). 설명서 [원문 편집기](../manual/README.md#원문-편집기).
- **크레이트.** [`hbs_ui`], [`hbs_view_source`], [`hbs_workspace`], [`hbs_text`].

#### FS-EDT-2

완성, 도움말, 진단 띠, 빠른 수정이 레지스트리 스냅샷에서 나온다.

- **입구.** 팔레트 `hbstudio.editor.show_completions`, `hbstudio.editor.quick_fix`, `hbstudio.editor.next_diagnostic`, `hbstudio.editor.previous_diagnostic`. 편집기 도구 줄은 경로와 캐럿의 범위, 보기 고르기, 실행이다. 진단 수, 검사 상태, 팩 상태, 중단점 알림, 계획 재생·기록 걷기의 자리는 상태 표시줄의 문서 묶음에 있다(FS-UI-3).
- **규칙과 한계.** 조건 안에서는 그 역할의 읽기만 완성된다. 풀리지 않은 이름의 빠른 수정 「선언된 이름에서 고르기…」는 그 종류의 선언된 이름을 선언의 차례로 들고, 사람이 고른 이름으로 그 이름만 바꾼다(앱이 닮은 이름을 고르지 않는다, 꾸러미 UXR-FIN). 원문에는 들여쓰기 안내선이 있다. 진단은 분석의 층마다 보이고 돌지 않은 층은 「쓸 수 없음(이유)」이다.
- **검증.** ACC-2.7 자동 시험으로 확인.
- **근거.** EDT-6. 설계 [5장](../design/05-command-model.md), [6장](../design/06-script-format.md) 6.10절. [ux.md 4.8절](ux.md#48-완성-진단-outline-2단계).
- **크레이트.** [`hbs_view_source`], [`hbs_workspace`], [`hbs_plan`], [`hbs_ui`].

#### FS-EDT-3

원문 편집기의 찾기와 바꾸기.

- **입구.** 팔레트 `hbstudio.editor.find`, `hbstudio.editor.replace`. 찾기 막대.
- **규칙과 한계.** 글자 그대로 찾고 [대소문자 구분]을 켜고 끈다. [바꾸기]와 [모두 바꾸기]는 편집 한 걸음이다. 일치가 확인되기 전에는 둘 다 꺼진다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_ui/tests/editor/find.rs`, `crates/hbs_view_source/tests/part1/find.rs`.
- **근거.** [ux.md 4.4절](ux.md#44-찾기와-바꾸기). 설명서 [찾기와 바꾸기](../manual/README.md#찾기와-바꾸기).
- **크레이트.** [`hbs_ui`], [`hbs_view_source`].

#### FS-EDT-4

개요 패널이 활성 문서의 짜임을 보이고 그 줄로 간다.

- **입구.** 왼쪽 영역의 **개요**(`hbstudio.panel.outline`, 팔레트 `hbstudio.show.outline`).
- **규칙과 한계.** 분석을 따른다. 팩 자리를 받지 못해 분석이 없으면 패널이 없다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_view_source/tests/part2/outline.rs`.
- **근거.** [ux.md 4.8절](ux.md#48-완성-진단-outline-2단계). [`hbs_view_source.md`](../interfaces/hbs_view_source.md). 설명서 [개요](../manual/README.md#개요).
- **크레이트.** [`hbs_view_source`], [`hbs_workspace`].

#### FS-EDT-5

문서 탭: 하위 보기, 저장 안 된 표시, 닫기 확인, 디스크의 변경.

- **입구.** 가운데 영역의 문서 탭. `ctrl-s`, `ctrl-w`, `ctrl-f4`, `ctrl-pagedown`, `ctrl-pageup`, `ctrl-tab`·`ctrl-shift-tab`(탭 전환기), `ctrl-shift-t`(닫은 탭 다시 열기), `ctrl-shift-alt-t`(다른 탭 닫기). 팔레트 `hbstudio.file.reload`(디스크에서 다시 읽기), `hbstudio.editor.view_source`, `hbstudio.editor.view_steps`, `hbstudio.editor.view_diagram`, `hbstudio.file.new_document`, `hbstudio.file.new_test`.
- **규칙과 한계.** `.hbt` 탭에는 원문 / 읽기 전용 CSV / 단계 / 다이어그램 하위 보기가 있고 원문은 언제나 한 걸음 거리다. `.bench.toml`과 `.dut.toml` 탭에는 설정 항목 보기가 있다. **보기 → 원문**(메뉴 이름 「원문」 / `Source`, 팔레트 `보기: 원문`과 같은 이름. 앞에는 「원문 (.hbt)」)은 활성 탭의 원문을 고른다: `.hbt` 탭은 `.hbt` 원문, TOML 탭(DUT 프로필·벤치 파일)은 폼에서 그 TOML 원문으로 돌아간다. `.csv` 탭에서는 「쓸 수 없음(이 탭에 해당 보기가 없음)」이고 그 탭의 CSV 원문은 **보기 → CSV**가 고른다(판정 J96의 8, J102, 꾸러미 BB3-FIX-UI, BB3-FIX-REST). 문서 탭이 없으면 **보기 → CSV**, 「테스트 형식 전환」, 「테스트 파일 내보내기」도 원문·단계·다이어그램과 같이 「쓸 수 없음(열린 문서 탭 없음)」이다(검토 BB3-UI의 F7). 저장 안 된 탭을 닫으면 확인을 묻는다. 탭 전환기는 최근에 활성이던 차례이고 `Ctrl`을 떼면 고른 것으로 간다. 닫은 탭은 이번 앱 실행의 32개까지 디스크의 글로 다시 열고, 버린 저장 안 된 글은 되살리지 않는다. 다른 탭 닫기는 저장 안 된 것이 있으면 한 번 묻고 [모두 저장]은 쓰인 탭만 닫는다. 주 창이 활성이 될 때 한 번 열린 문서를 디스크와 견주어, 다르면 `디스크의 파일이 바뀜`을 알리기만 한다(저절로 다시 읽지 않고, 파일 감시가 없다). 탭 띠의 「저장 안 됨」은 표시만 늘 보이고 낱말은 툴팁과 상태 표시줄 항목에 있다(UI-2의 예외). 단계와 다이어그램으로 가는 단축키는 없다.
- **검증.** ACC-1.7, ACC-2.12, ACC-7.37 자동 시험으로 확인(실제 키보드의 `Ctrl` 떼기는 ACC-7.39 소유자 확인 필요). 보기 명령의 이유와 메뉴 이름은 `crates/hbstudio/tests/fx_ui1b/views.rs`의 `the_view_items_say_why_without_a_tab_and_on_a_csv_tab`, `the_view_menu_s_source_has_the_palette_s_name_and_picks_the_tab_s_source`.
- **근거.** EDT-8, UI-7, UI-13. [ux.md 2.1절](ux.md#21-대응표-요구). [`hbs_shell.md`](../interfaces/hbs_shell.md), [`hbs_workspace.md`](../interfaces/hbs_workspace.md). 설명서 [문서 탭과 보기](../manual/README.md#문서-탭과-보기).
- **크레이트.** [`hbs_shell`], [`hbs_workspace`], [`hbstudio`].

#### FS-EDT-6

단계 카드: `step` 블록 하나 또는 step 밖의 줄 하나가 카드 하나다.

- **입구.** 문서 탭의 「단계」 하위 보기.
- **규칙과 한계.** 순서 있는 동작과 동작마다 창의 레인(시작 표식, 실제 구간, 길이 칩)을 그린다. 왼쪽 슬롯 카드는 줄 번호·종류별 수와 미리보기를 보이고 건너뛴 테스트의 사유를 남긴다. 가운데 Timeline은 원문에 나타난 역할 순서대로 동작·시간 창과 창 끝을 한 상대 축에 그린다. Rows에서 짧은 원문을 고르면 Details에서 해당 줄·원문·계획 근거와 시간을 읽는다. 시간 창이 없는 카드는 순서로 표시한다. 상세에서 근거가 된 원문 줄을 연다. 계획의 글(길이, 기준, 창)은 `hbs_plan::words`가 줄바꿈할 덩이로 짓고 뷰는 그것을 그대로 그린다(꾸러미 FU3-PLAN, FU3-KIT). Timeline 머리의 상대 길이(`Relative · 3 s` / `상대 · 3 s`), 고른 카드 머리와 Details의 `계획`, `repeat`의 슬롯 횟수와 슬롯 값의 모름(`Unknown (slot n)` / `모름(슬롯 n)`)도 그 낱말이다(검토 BB3-UI의 F6, 꾸러미 BB3-FIX-UI. 앞에는 영어가 소문자 `relative`, `unknown`이었다). 동작 아래의 창은 끝을 응답에서 잰 글과 지령부터 응답까지의 모름을 함께 쓴다: `계획 · 상대 · 기준 동작 지령 · 응답 뒤 3 s까지 · 지령부터 응답까지, 모름(장비 동작)`(판정 J74). Rows의 행 높이는 1.9 rem(`TreeRowHeight::Slot`), Timeline의 역할 행은 2.4 rem이고 역할 이름과 장치 낱말을 쌓은 두 줄(1.25 em의 줄 상자)로 보인다(꾸러미 FU3-KIT). 역할 이름은 코드 글꼴의 본문 크기(견본의 `--lbl`, 키트 `TruncatedLabel::code_label`)다(판정 J80의 2, 꾸러미 FU3-FIX-B). 칸보다 넓어 말줄임한 계획의 덩이는 그 줄의 온전한 글을 툴팁에 지닌다: Details의 계획 줄과 읽기 줄(판정 J87, 꾸러미 FU3-FIX-B). 풀리지 않은 명령의 카드는 원문 토큰으로 보인다. 소속이 바뀐 줄은 `reparented`이고 들여쓰기 변경은 「들여쓰기만 바뀜」으로 보인다. 카드 옮기기는 구조 편집기의 패치로 한다.
- **검증.** ACC-3.11 자동 시험으로 확인.
- **근거.** EDT-3, EDT-9. 설계 [6장](../design/06-script-format.md) 6.10절. [ux.md 5절](ux.md#5-단계-카드와-인자-폼). [`hbs_view_steps.md`](../interfaces/hbs_view_steps.md).
- **크레이트.** [`hbs_view_steps`], [`hbs_workspace`], [`hbs_plan`], [`hbs_script`].

#### FS-EDT-7

인자 폼과 명령 도움말을 레지스트리 스키마에서 생성한다.

- **입구.** 오른쪽 영역의 **명령** 패널(`hbstudio.panel.command`, 팔레트 `hbstudio.show.command`). 고른 줄의 명령을 보인다.
- **규칙과 한계.** 손으로 쓴 명령별 폼이 없다. 폼 편집은 토큰 하나를 바꾸고 써 넣을 글을 먼저 보인다. 범위는 DUT 프로필 한계로 좁혀진다. 양의 칸은 단위를 알고 단위 없는 값은 받지 않는다. 틀린 값은 진단과 함께 칸에 남는다. 안 적은 선택 인자는 「설정 안 함」이다. 키워드 줄에도 값 폼이 있다.
- **검증.** ACC-3.11 자동 시험으로 확인.
- **근거.** EDT-4. 설계 [10장](../design/10-ui.md). [ux.md 5절](ux.md#5-단계-카드와-인자-폼). [`hbs_view_command.md`](../interfaces/hbs_view_command.md). 설명서 [명령 패널](../manual/README.md#명령-패널).
- **크레이트.** [`hbs_view_command`], [`hbs_workspace`], [`hbs_plan`].

#### FS-EDT-8

다이어그램과 타임라인이 계획의 구조와 시간을 그린다.

- **입구.** 문서 탭의 「다이어그램」 하위 보기.
- **규칙과 한계.** 곧은 사슬과 접는 상자(`call`, `repeat`, `for each`). 타임라인에 동작 눈금, 대기 간격, 창 막대, always 띠, never 빗금, 자원 레인이 있다. 계획만 그리고 기록을 겹치지 않는다. 반복은 메모리에 펼치지 않는다. 계획 값은 측정이 아니다. 실행 중 회차는 그리지 않는다. 사슬과 표지는 같은 가상 행에서 접기와 스크롤을 공유한다. 행을 고르면 선택 바탕과 1 DIP 테가 생기고 Selected에 기준과 길이가 보인다. 정보 영역이 좁으면 범례가 Selected 아래로 이동한다. 지령부터 응답까지 길이를 모르는 구간은 빗금이다. 창의 표지와 Selected의 글은 단계 보기와 같은 `hbs_plan::words`의 글이고, 범례의 빗금 견본 곁 글은 `지령부터 응답까지, 모름(장비 동작)`이다(꾸러미 FU3-PLAN). 머리의 `계획`과 사슬의 슬롯 횟수(`Repeat count Unknown (slot n)` / `반복 횟수 모름(슬롯 n)`)도 그 낱말이다(검토 BB3-UI의 F6, 꾸러미 BB3-FIX-UI). 조건 대기의 시간 한계는 상대 원점부터 그린 점선이고 글은 `최대 5 s 대기`처럼 한 덩이다. 축 설명의 `Unknown (device action)`과 `모름(장비 동작)`은 상태와 이유가 함께 줄바꿈한다. 칸보다 넓어 말줄임한 덩이는 그 줄의 온전한 글을 툴팁에 지닌다: Selected의 표지마다와 머리 띠(축 설명)다. 툴팁은 잘렸을 때만이 아니라 늘 붙는다(render 안에서 재지 않는다. 판정 J87, 꾸러미 FU3-FIX-B).
- **검증.** 수용 항목 없음. 시험: `crates/hbs_view_diagram/tests/diagram/mod.rs`, `crates/hbs_view_diagram/tests/diagram/fx_lane.rs`.
- **근거.** EDT-5. 설계 [6장](../design/06-script-format.md) 6.10절. [ux.md 6절](ux.md#6-다이어그램과-타임라인). [`hbs_view_diagram.md`](../interfaces/hbs_view_diagram.md).
- **크레이트.** [`hbs_view_diagram`], [`hbs_plan`], [`hbs_workspace`].

#### FS-EDT-9

파생 보기는 만들어진 판을 알고 「현재 / 낡음」으로 보이며, 같은 위치가 함께 강조된다.

- **입구.** 단계, 다이어그램, 원문, 문제 패널.
- **규칙과 한계.** DUT 프로필을 바꾸면 진단과 계획이 「낡음」이 된다. 다이어그램, 단계 카드, 원문에서 같은 위치가 함께 강조된다.
- **검증.** ACC-3.11 자동 시험으로 확인.
- **근거.** EDT-10, DUT-6. 설계 [2장](../design/02-domain-model.md), [10장](../design/10-ui.md).
- **크레이트.** [`hbs_workspace`], [`hbs_view_steps`], [`hbs_view_diagram`], [`hbs_view_source`].

#### FS-EDT-10

프로젝트 패널에서 선언된 테스트·명령·DUT 프로필 또는 폴더의 파일을 찾는다.

- **입구.** **보기 → 프로젝트**, 상태 표시줄의 프로젝트 아이콘, 팔레트 `hbstudio.show.explorer`.
- **규칙과 한계.** 기본 **테스트** 보기는 테스트 스크립트·최상위 `group`·DUT 프로필 세 구역을 모두 펼친다. 구역마다 현재 필터에 해당하는 개수와 정보 아이콘의 설명이 있다. 스크립트 파일에는 색인한 테스트 수가 붙는다. 읽지 못한 하위 경로와 링크는 이유가 남고, 그룹을 열면 저장한 선언 줄로 간다. 편집 중인 파일의 그룹 행은 저장본임을 알린다. 고른 DUT에는 선택 표시가 있고 해석을 거부한 프로필은 접힌 채로도 이유를 보인다. 프로필을 펼치면 역할·타입과 시뮬레이션 모델을 보며, 부모 프로필을 저장하면 상속한 역할도 다시 읽는다. 테스트 행은 지금의 DUT 프로필과 대상에서의 마지막 판정을 보이고 [실행]·[디버그] 단추와 문맥 메뉴를 지닌다(FS-EXE-12). 펼친 자리는 앱을 다시 띄워도 남는다. **폴더** 보기에서는 경로 트리와 기존 태그 필터로 벤치 파일과 기타 파일까지 찾는다.
- **검증.** ACC-2.7 자동 시험으로 확인.
- **근거.** EDT-7. [ux.md 2.1.3절](ux.md#213-탐색-2단계). [`hbs_view_explorer.md`](../interfaces/hbs_view_explorer.md). 설명서 [탐색 패널](../manual/README.md#탐색-패널).
- **크레이트.** [`hbs_view_explorer`], [`hbs_workspace`].

#### FS-EDT-11

파일 찾기가 폴더의 파일을 연다.

- **입구.** `ctrl-p`, 팔레트 `shell.finder.file`.
- **규칙과 한계.** 겹침 층에 뜬다. 여는 키를 한 번 더 누르면 닫힌다.
- **검증.** ACC-2.11 자동 시험으로 확인.
- **근거.** EDT-7, UI-7. [`hbs_shell.md`](../interfaces/hbs_shell.md). 설명서 [파일 찾기](../manual/README.md#파일-찾기).
- **크레이트.** [`hbs_shell`], [`hbstudio`], [`hbs_workspace`].

#### FS-EDT-12

명령 팔레트.

- **입구.** `ctrl-shift-p`, `f1`.
- **규칙과 한계.** 목록에는 실제로 동작하는 명령만 넣는다. 지금 할 수 없는 명령은 꺼진 모양과 「쓸 수 없음(이유)」로 보인다. 키가 있는 명령은 키를 보인다. 검색어는 두 언어의 제목 어느 쪽에도 맞고(다른 언어로 맞은 줄은 그 제목을 곁에 보인다), 머리에 맞은 줄이 앞에 온다. 꺼진 명령의 키를 누르면 이유를 알린다(꾸러미 UXR-RUN, UXR-TEST).
- **검증.** ACC-1.7, ACC-7.28, ACC-7.38 자동 시험으로 확인.
- **근거.** UI-7, EDT-7. [ux.md 2.1.2절](ux.md#212-명령-팔레트-1단계). 설명서 [명령 팔레트](../manual/README.md#명령-팔레트).
- **크레이트.** [`hbs_shell`], [`hbstudio`].

#### FS-EDT-13

명령 글을 치지 않고 시나리오를 쓴다(구조 편집 대화 상자).

- **입구.** 팔레트 `hbstudio.scenario.author`, 원문 문맥 메뉴의 「구조 편집」, 단계 카드. 빈 파일에 테스트와 step을 더하는 길.
- **규칙과 한계.** 블록(테스트, setup, teardown, step, 그룹)을 더하고, 레지스트리에서 고른 명령을 고른 자리에 넣고, 인자를 스키마 폼으로 채우고, 줄과 카드를 지우고 복제하고 옮긴다. 모든 조작은 되돌릴 수 있는 최소 원문 편집이고 키보드만으로도 된다. `.hbt` 파일에서만 되고 CSV 보기가 떠 있는 동안에는 열리지 않는다. 허용 안 된 팩의 코드 명령은 「쓸 수 없음({상태} · {팩})」이다.
- **검증.** ACC-7.6 자동 시험으로 확인. 실물 두 언어 작성은 소유자 확인 필요.
- **근거.** UI-15. [ADR 0037](../adr/0037-ui-language-and-typing-free-authoring.md). [ux.md 5.1절](ux.md#51-명령을-입력하지-않고-작성하기-adr-0037-b). 설명서 [명령을 치지 않고 쓰기](../manual/README.md#명령을-치지-않고-쓰기).
- **크레이트.** [`hbs_view_command`], [`hbs_script`], [`hbs_workspace`], [`hbstudio`].

#### FS-EDT-14

테스트 파일을 `.hbt`와 옛 CSV 형식의 두 보기로 토글하고, 가져오고, 변환하고, 내보낸다.

- **입구.** `ctrl-alt-v`(「테스트 형식 전환」), 팔레트 `hbstudio.test.import`(「테스트 파일 가져오기」), `hbstudio.test.export`(「테스트 파일 내보내기」). 문서의 나뉜 보기 단추, **보기 → CSV**, **파일 → 테스트 파일 가져오기…/내보내기…**에서도 연다. 변환에 성공한 표의 [CSV로 내보내기…]는 파일 메뉴와 같은 내보내기 명령이다.
- **규칙과 한계.** 편집, 저장, 검사, 실행은 `.hbt`다. 변환한 보기와 `.csv` 탭은 읽기 전용이다. 변환은 같은 뜻일 때만 하고, 옮길 수 없는 것은 줄마다 「변환할 수 없음(이유)」이며 그때는 그 방향의 결과를 보이지도 쓰지도 않는다. 옛 명령은 팩이 선언한 대응표(`csv-map.toml`)로만 풀린다. CSV를 읽을 때 어느 팩도 선언하지 않은 명령 이름은 원문과 「풀리지 않음」이고, `.hbt`를 CSV로 바꿀 때 팩이 CSV 명령이나 키를 선언하지 않은 동작·읽기·대기·인자는 「대응 없음」(`Reason::Unmapped`, 세부 `역할.동작`, `역할.동작 · 인자`, `역할.동작 · expected`)이다(꾸러미 FU3-PLAN, 판정 J47). `.hbt`를 CSV로 바꿀 때 역할의 타입이 선언하지 않은 동작이나 인자는 대응표를 보기 전에 「풀리지 않음」(세부 `역할.동작`, `역할.동작 · 인자`)이다. 대응이 있든 없든 같고, 「대응 없음」은 선언된 줄에만 남는다(검토 BB3-FN의 F1, 꾸러미 BB3-FIX-FN). std 팩은 대기만 대응한다. 가져오기와 내보내기는 덮어쓰지 않는다. 화면 표의 첫 `#`는 헤더를 포함해 센 실제 CSV 줄 번호이고 마지막 `.hbt`는 대응하는 원문 줄 위치다. 가운데 여섯 열은 TC#, Sequence, Command, Params, WindowTime (ms), Description이다. 내보내는 CSV에는 형식이 선언한 여섯 열이 들어간다. TC#/Sequence가 바뀌면 행 전체의 띠가 교대하며, 포인터와 선택 색은 그 위에 그린다. 상세에서 CSV 행 번호, 슬롯, 대응하는 `.hbt` 줄 범위, 원래 레코드와 원문을 읽는다. `slot` step의 행은 `slot` 줄부터 그 행의 줄까지가 함께 나온다. 대응할 수 없는 줄은 알 수 없음으로 표시한다. 화면 표와 거부 표는 변환기의 값(`Format::csv_table`의 `CsvRow`: 줄, 레코드, 셀 여섯, 원문 줄, 그리고 거부의 이유와 세부)을 그대로 그리고 CSV 글을 다시 나누지 않는다(꾸러미 FU3-PLAN). 거부 표의 이유는 변환기의 사유이고, 문서 검사에서 센 진단과는 별도로 읽는다. 변환 표는 최소 55.5rem으로 Params를 포함한 여덟 열을 유지한다. 거부 표는 최소 55rem이며 Original이 가장 넓다. 표 안에서는 원문 앞의 공백·탭을 덜고, 원문 툴팁과 선택한 행 아래에는 들여쓰기를 보존한다. Detail은 변환기에서 받은 문구 그대로이며, 긴 사유 전문도 툴팁과 선택 행 아래에서 읽는다. 가로 막대로 보이지 않던 열을 볼 수 있다. 행을 한 번 눌러 고른 뒤 Enter나 두 번 누르기로 해당 줄을 연다. 외부 CSV의 관례(꾸러미 REV-CSV1, ADR 0066): 머리 `Timeout`은 `WindowTime`과 같은 열이고(둘을 함께 쓰면 머리 줄의 형식 오류, `hbs convert`는 별칭으로 읽었다고 한 줄을 낸다), `TC#`·`Sequence`는 0과 `0x` 16진 표기를 받는다(`.hbt`는 10진 제목 `test 0`, `step 0`. 음수, 부호, `0X`, 10진 앞자리 0은 거부). 대응표는 선택된 어느 팩의 타입이든 가리키고, 그 타입을 주는 선택된 팩이 없는 항목은 그 행만 「팩 선언 오류」다. 같은 별칭을 두 팩이 선언하면 「대응 충돌」이고 세부가 두 팩을 든다. 대응표 판 3의 `[roles]`가 이름 규칙 밖의 채널 철자(`BUS-A`)를 역할에 잇는다(한 변환에서 한 역할은 한 철자, 거꾸로는 표의 철자). `hbs pack list`가 대응표의 명령 수와 바깥 타입의 공급 팩을 보인다. 슬롯 시간과 순서 기대(꾸러미 SLOT-N3, ADR 0067): CSV의 TC는 머리에 `on fail continue`가 든 테스트이고(거꾸로 그 줄이 없는 테스트는 `test` 줄이 「표현할 수 없는 구조」), 슬롯의 공유 창 W는 `slot W ms` step이다. 기대가 없고 W가 직접 대기 합 이하이면 지금처럼 맨 step이고, 그 밖이면 `slot W ms` 아래에 기대 줄, 그 뒤에 동작·대기·`call` 줄이다. 기대가 있는데 직접 대기 합이 W 이상이면 그 슬롯의 모든 행이 「관측 시각 불일치」(「직접 대기가 슬롯의 창을 채움」)다. 같은 열쇠(역할, 읽기, 해석한 필터 값)의 사건 기대 행은 순서 기대(`expect` 아래 `then`), `level-end`는 끝 읽기(`expect … at end`), 대응표 판 4의 `absent`는 슬롯 안의 조건 없는 `never`다. 블록 자리의 `within … full`은 CSV 슬롯이 아니다(「블록 자리의 창은 CSV 슬롯이 아님: slot으로 씀」). 거꾸로의 표준 꼴은 동작 행 뒤에 기대 행, 동작이 있으면 기대 행의 시간 칸 0, 대기 행은 언제나 `waitTime=`이다.
- **검증.** ACC-7.7 자동 시험으로 확인. 슬롯 규칙은 `crates/hbs_plan/tests/csv_slot`(손 짝 다섯의 두 방향 바이트, 대기가 창을 채우는 슬롯, 거꾸로의 거부 표, `absent / event`, 슬롯 step의 거부, 두 방향의 계획 시간선)과 `crates/hbs_catalog/tests/csv_map`의 `version_4_takes_an_absence_with_its_filters_only`, `crates/hbs_cli/tests/convert`의 `the_slot_csv_files_convert_with_the_version_4_map`(손 기준 `fixtures/s13/slot/csv/`, s7의 기대는 `restated/`). 시뮬레이션에서 `d_same_slot.hbt`가 `통과: 1`인지는 엔진이 슬롯을 돌린 뒤(꾸러미 SLOT-N2) 확인한다. 선언 없는 동작·인자의 「풀리지 않음」은 `crates/hbs_plan/tests/scenario_csv/mod.rs`의 `an_undeclared_member_or_argument_is_unresolved_whatever_the_map`. 외부 관례는 `crates/hbs_plan/tests/csv_external`, `crates/hbs_catalog/tests/csv_map`의 `version_3_takes_a_roles_table_for_its_param_roles`, `crates/hbs_cli/tests/convert`의 `external_csv_conventions_and_a_map_of_another_pack_s_type_convert`(사실 자료의 손 CSV, `fixtures/s7/csv/external/`). 실물 화면(형식 띠, 경로 창, 긴 줄)은 소유자 확인 필요.
- **근거.** UI-16, HBT-1. [ADR 0038](../adr/0038-csv-format-view-convert-import-export.md). [ADR 0066](../adr/0066-external-csv-conventions.md). [ADR 0067](../adr/0067-slot-time-and-ordered-expectations.md). [`scenario-csv.md`](../interfaces/scenario-csv.md), [scenario-and-export.md](scenario-and-export.md). 설명서 [CSV 형식으로 보기와 변환](../manual/README.md#csv-형식으로-보기와-변환).
- **크레이트.** [`hbs_plan`], [`hbs_workspace`], [`hbs_view_source`], [`hbs_catalog`], [`hbstudio`].

#### FS-EDT-15

옛 CSV 테스트 파일을 초안 `.hbt`로 가져온다. 바뀌지 않은 행은 원문을 지닌 「변환 안 된 줄」로 남고, 그런 줄이 남은 동안 그 파일은 돌지 않는다(꾸러미 CSVD, ADR 0056).

- **입구.** 명령줄 `hbs convert <test.csv> <new.hbt> --draft`(`--draft` 없이는 엄격한 변환). 앱의 「테스트 파일 가져오기」(`hbstudio.test.import`)에서 CSV를 고르면 확인 창의 [초안으로 가져오기]. 다시 변환은 자리 줄의 빠른 수정 「이 줄 다시 변환」(`hbstudio.editor.quick_fix`, Ctrl+.)과 팔레트 `hbstudio.editor.convert_line_again`(「편집기: 이 줄 다시 변환」)이다(꾸러미 CSVD-G).
- **규칙과 한계.** 슬롯(TC#, Sequence)은 통째로 바뀐다: 모든 행이 바뀌고 슬롯의 시간이 `.hbt` 꼴을 가질 때만 엄격한 변환의 줄이고, 아니면 그 슬롯의 모든 행이 `unconverted <이유> '<원문>'` 줄이다. 이유는 `unresolved`, `param`, `conflict`, `structure`, `timing`, `declaration`, `slot`(같은 슬롯의 다른 행이 바뀌지 않음), `hold`(테스트가 잡은 보유를 놓지 않고 끝남, 원문 대신 해제 명령)다. 원문은 CSV 행과 바이트가 같다. 엄격한 변환이 되는 파일의 초안은 그 결과와 바이트가 같다. 형식 오류가 있는 CSV, 한도를 넘는 CSV, 팩의 대응표를 읽지 못하는 경우에는 초안이 없다. 그런 줄마다 정적 검사가 `unconverted-line`(풀리지 않음)을 내어 정적 검사, 사전 점검, 시뮬레이션, 벤치가 모두 거부된다(건너뛰거나 고르지 않은 테스트의 줄도). 다시 변환은 그 줄의 슬롯을 지금 대응표로 다시 보고 그 줄들만 바꾼다(필요한 `uses`와 `hold` 줄을 더할 뿐, `hold` 줄은 사람이 지운다). 초안은 CSV로 다시 내보내지 않는다(`변환할 수 없음`). 팩 대응표 판 2는 `kind = "call"`(역할 없는 그룹·코드 명령), `const`, `words`, `unit`, 기대의 범위(`expected_min`, `expected_max`)를 더하고 판 1은 그대로 읽는다. 판 3(ADR 0066)은 뿌리 표 `[roles]`를 더한다. 판 4(ADR 0067)는 기대의 `observe = "absent"`를 더한다. std 팩의 대응표는 판 1 그대로다. 초안의 테스트도 머리에 `on fail continue`가 들고, `timing`은 기대가 있는데 직접 대기 합이 슬롯의 창 이상인 슬롯이다. `hbs convert`는 새 파일이 있으면 쓰지 않고, 끝 코드는 0(모두 바뀜), 1(변환 안 된 줄이 든 초안), 2(만들지 않음)다. AI의 가져오기는 초안을 쓰지 않는다. 앱(꾸러미 CSVD-G): 가져오기는 CSV를 고르면 엄격한 [가져오기]와 [초안으로 가져오기]를 묻고(`.hbt`는 묻지 않는다) 새 파일로만 쓴 뒤 `초안(변환 안 된 줄 <m>) · <새 파일> · 바뀐 행 <n> · <이유> <수>, …`를 알린다. 자리가 든 문서의 탭은 제목 뒤에 `초안(변환 안 된 줄 <n>)`을 보이고 자리가 없어지면 사라진다. 원문의 진단, 문제 패널의 행(메시지 끝에 원문), 단계 보기의 행(원문과 `변환 안 된 줄(<이유>)`)이 자리 줄을 원문과 이유와 함께 보인다. 실행 설정은 `쓸 수 없음(<경로> · 초안(변환 안 된 줄 <n>))`이다(실행, 사전 점검, 계획 재생도 같은 이유로 거부). 다시 변환은 그 순간의 대응표로 배경에서 돌고, 풀리면 되돌리기 한 걸음, 못 풀면 글을 그대로 두고 `이 줄 다시 변환: <줄> · 변환할 수 없음(<이유>: <세부>) · <원문>`을 알린다. `hold` 줄에는 빠른 수정이 없다. 팩 관리자는 대응표를 가진 팩의 상세에 `대응표: 명령 <n>개 · 바깥 타입 <타입>(<공급 팩>)` 줄을 보인다.
- **검증.** 자동 시험으로 확인: `crates/hbs_plan/tests/csv_draft`(초안의 바이트, 이유마다의 손 짝, 원문의 속성 시험, 계획의 거부, 슬롯, 다시 변환의 국소성 속성 시험, 판 2 규칙의 두 방향), `crates/hbs_script/tests/unconverted`(꼴, 자리, 원문의 속성 시험), `crates/hbs_catalog/tests/csv_map`(판 2의 해석과 거부), `crates/hbs_cli/tests/convert`(명령줄). 화면(꾸러미 CSVD-G): `crates/hbstudio/tests/csvd_g`(가져오기의 물음과 엄격 바이트, 알림의 수, 탭 표시의 수와 사라짐, 문제 패널과 단계 보기의 원문과 이유, 실행 설정의 쓸 수 없음, 대응표를 고치기 전의 거부와 고친 뒤 그 슬롯만 바뀌는 다시 변환), `crates/hbs_workspace/tests/csv_draft`, `crates/hbs_view_packs/src/manager/tests.rs`의 `a_chosen_packs_csv_map_is_said_in_its_detail`. 탭 표시와 확인 창의 실제 모습은 소유자 확인 필요.
- **근거.** [ADR 0056](../adr/0056-csv-draft-import.md), [ADR 0038](../adr/0038-csv-format-view-convert-import-export.md). [`scenario-csv.md`](../interfaces/scenario-csv.md) 「대응표 판 2」, 「초안 가져오기」. 설명서 [CSV 초안으로 가져오기](../manual/README.md#csv-초안으로-가져오기).
- **크레이트.** [`hbs_script`], [`hbs_catalog`], [`hbs_plan`], [`hbs_cli`].

#### FS-EDT-16

글과 파일 사이를 찾아 간다: 선언으로 가기, 쓰는 곳 찾기, 프로젝트에서 찾기, 줄로 가기, 테스트로 가기, 위치 이력.

- **입구.** `f12`(선언으로 가기), `shift-alt-f12`(쓰는 곳 찾기), `ctrl-shift-f`(프로젝트에서 찾기), `ctrl-g`나 상태 표시줄의 줄·열(줄로 가기), `ctrl-t`(테스트로 가기), `alt-left`·`alt-right`(뒤로·앞으로), 파일 찾기의 `이름:줄`. 결과는 아래 영역의 **찾기** 패널(`hbstudio.show.search`)에 보인다.
- **규칙과 한계.** 선언은 결합이 아는 것만 따른다: `call`의 그룹, 역할, `$dut.`의 값, `import`의 파일. 풀리지 않은 이름에서는 아무 데로도 가지 않고 선언된 이름의 목록을 선언의 차례로 보인다. 역할과 `$dut.`은 DUT 프로필을 골라야 한다. 쓰는 곳은 결합이 이은 줄만이고 글자가 같은 다른 이름은 들지 않는다. 프로젝트에서 찾기는 글자 그대로이고 옵션은 대소문자 하나다(정규식, 바꾸기 없음). 줄 2000개와 파일 500개까지이고 넘으면 `더 있음`이다. 읽지 못한 파일과 결합하지 못한 파일은 "일치 없음"으로 세지 않고 수를 말한다. 찾기는 사람이 부를 때만 돌고, 그 뒤 입력이 바뀌면 `낡음`이며 몰래 다시 돌지 않는다. 글에 없는 줄로는 가지 않는다. 위치 이력은 100자리까지이고 저장하지 않으며 폴더를 바꾸면 빈다. 포인터(`Ctrl+누르기`)로 가는 길은 없다.
- **검증.** ACC-7.35 자동 시험으로 확인. 실물 화면은 ACC-7.39 소유자 확인 필요.
- **근거.** UI-24. [ADR 0071](../adr/0071-ui-review-wave-2.md)의 결정 3. [ux.md 4.9절](ux.md#49-탐색-계약-변경-uxr-c2). [`hbs_view_explorer.md`](../interfaces/hbs_view_explorer.md), [`hbs_workspace.md`](../interfaces/hbs_workspace.md). 설명서 [선언과 쓰는 곳 찾기](../manual/README.md#선언과-쓰는-곳-찾기).
- **크레이트.** [`hbs_plan`](이름과 선언), [`hbs_workspace`](찾기와 결합), [`hbs_view_explorer`](「찾기」 패널), [`hbs_shell`](줄로 가기와 고르기 목록), [`hbstudio`].

### 1.10 검사 (CHK)

요구: [1.10절](requirements.md#110-검사-chk).

#### FS-CHK-1

정적 검사는 필요한 것에 따라 세 층이다: 텍스트만 / 레지스트리 / DUT 프로필과 벤치.

- **입구.** 앱의 분석(문서를 열고 고칠 때), `hbs check`, `hbs plan`.
- **규칙과 한계.** 설계 5장의 검사 목록을 본다. 검사마다 통과 fixture와 실패 fixture가 있다. 같은 한계를 계획에서 정적으로도 본다(정적 한계 오류). 진단 수는 그 층이 돌았을 때만 0을 보인다.
- **검증.** ACC-1.10, ACC-2.4 자동 시험으로 확인.
- **근거.** CHK-1, CHK-2, CHK-7. 설계 [5장](../design/05-command-model.md), [6장](../design/06-script-format.md) 6.10절. [`hbs_plan.md`](../interfaces/hbs_plan.md).
- **크레이트.** [`hbs_plan`], [`hbs_workspace`], [`hbs_script`].

#### FS-CHK-2

사전 점검이 역할, 단위, 한계, 이미지, 그룹을 풀고 통신은 열지 않는다.

- **입구.** 실행 시작 전(앱과 `hbs run`), 벤치 사전 점검(`hbstudio.bench.preflight`).
- **규칙과 한계.** 풀리지 않은 줄이 든 계획은 거부하고 건너뛰지 않는다. 거절마다 종류 철자(`cannot-simulate`, `dut-model-missing`, `driver-not-enabled`, `code-host-unavailable`, `permit-missing`, `image-missing` 등)와 대상이 남는다.
- **검증.** ACC-2.4 자동 시험으로 확인.
- **근거.** CHK-3. 설계 [1장](../design/01-product-and-principles.md), [7장](../design/07-engine.md). [`hbs_plan.md`](../interfaces/hbs_plan.md). 설명서 [표준 오류의 줄](../manual/README.md#표준-오류의-줄).
- **크레이트.** [`hbs_plan`], [`hbs_cli`], [`hbs_station`].

#### FS-CHK-3

`hbs check`와 `hbs plan`이 창 없이 앱과 같은 진단과 계획을 낸다.

- **입구.** `hbs check <test.hbt>... (--dut <file.dut.toml>)... [--test …]... [--tag …]...`, `hbs plan <test.hbt> --dut <file.dut.toml> [--test …]... [--tag …]...`.
- **규칙과 한계.** `hbs run`과 같은 적재기로 읽고 시뮬레이터를 띄우지 않으며 파일을 쓰지 않는다. `plan`은 테스트 파일 하나와 프로필 하나이고 계획 글(`hbs-plan 1`)을 표준 출력에 쓴다. 세는 문제는 심각도 `error`와 `unresolved`의 진단, 사전 점검 거절, `[pack]`이 고정한 팩의 문제다.
- **검증.** ACC-2.6 자동 시험으로 확인(바깥 팩의 검사).
- **근거.** CHK-5. [`hbs_cli.md`](../interfaces/hbs_cli.md) 20.5·20.6절. 설명서 [hbs check와 hbs plan](../manual/README.md#hbs-check와-hbs-plan).
- **크레이트.** [`hbs_cli`], [`hbs_plan`], [`hbs_files`].

#### FS-CHK-4

`hbs check --bench`가 벤치 파일 하나를 장비 없이 검사한다.

- **입구.** `hbs check --bench <file>`.
- **규칙과 한계.** 파일 이름, 키와 값, 드라이버 선언, 배선의 장비, 프로필마다의 역할 배선, 타입과 그룹, 하드웨어 보호 그룹(없으면 「소프트웨어 한계뿐」), 지운 프로필의 이름을 본다. 끝점, 채널, 정격, 이 PC의 팩 허용, 주소의 꼴은 보지 않는다. 깨끗해도 실제 장비와 맞는지는 모른다(실장비 미검증).
- **검증.** 수용 항목 없음. 시험: `crates/hbs_cli/tests/fx_prof/bench.rs`.
- **근거.** DUT-2. [`hbs_cli.md`](../interfaces/hbs_cli.md) 20.5.2절.
- **크레이트.** [`hbs_cli`], [`hbs_bench`].

#### FS-CHK-5

문제 패널이 진단을 보이고 그 위치로 간다. 범위는 열린 문서와 프로젝트 둘이다.

- **입구.** 아래 영역의 **문제**(`ctrl-shift-m`, 팔레트 `shell.problems.show`), 프로젝트 검사(`hbstudio.problems.check_project`).
- **규칙과 한계.** 진단의 층과 종류를 보인다. 각 층에는 그 층에 있는 가장 무거운 심각도의 아이콘을 붙인다. 풀리지 않음은 Problems·Command·편집기 진단 띠·도구 줄·상태 표시줄에서 같은 색의 물음표 원이다. 캐럿 아래 띠의 아이콘 툴팁에 심각도를 두고 아이콘 뒤에 계획의 진단 원문을 보인다. 열린 문서·프로젝트 범위에서 아이콘이 없는 층도 아이콘 너비를 남겨 같은 깊이의 이름을 정렬한다. 빈 층에 통과 표시는 없다. 신선도는 낡음·찾는 중·쓸 수 없음일 때 아이콘과 낱말로 보인다. 열린 문서 범위의 현재 층과 그 발견은 신선도 낱말과 아이콘을 생략하고(툴팁의 전문에만 `현재`), 낡은 층과 발견은 ` · 낡음`, 발견이 없는 낡은 층은 새로 고침 아이콘이다(시험 `crates/hbs_view_problems/tests/problems/fu3.rs`, 꾸러미 FU3-UI). 프로젝트 범위의 층 요약 행은 `{층}: 문제 n, 경고 n, 풀리지 않음 n, 힌트 n`이고, 보고가 낡았으면 ` · 낡음`이 붙고 현재 보고에는 `현재`가 붙지 않는다(열린 문서 범위와 같은 규칙, 판정 J81의 1, `crates/hbs_view_problems/src/rows.rs`의 `layer_row_text`, 꾸러미 FU3-FIX-B). DUT 프로필을 바꾸면 「낡음」이 된다. 프로젝트 검사는 사람이 부를 때만 돌고 `hbs check`와 같은 검사다. 늘 도는 배경 분석은 없다. 패널은 범위 단추로 한 번에 한 범위를 보인다.
- **검증.** ACC-3.11 자동 시험으로 확인.
- **근거.** CHK-4. [ADR 0042](../adr/0042-project-scope-of-the-problems-panel.md). [`hbs_view_problems.md`](../interfaces/hbs_view_problems.md). 설명서 [문제 패널](../manual/README.md#문제-패널).
- **크레이트.** [`hbs_view_problems`], [`hbs_workspace`], [`hbstudio`].

#### FS-CHK-6

`$dut.` 값과 프로필의 절차, 역할을 테스트의 `duts` 목록의 모든 프로필에 대해 검사한다.

- **입구.** 테스트의 `duts` 줄. 앱의 분석과 `hbs check`.
- **규칙과 한계.** 진단에 그 프로필의 이름이 붙는다. 읽지 못한 목록 프로필은 그 이름의 경고이고 다른 테스트를 막지 않는다. 벤치 파일에 남은 지운 프로필의 이름은 경고 `dut-profile-unknown`이다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_plan/tests/profile_column/mod.rs`, `crates/hbs_workspace/tests/derived/multi_profile.rs`.
- **근거.** CHK-6. [ADR 0040](../adr/0040-multi-profile-genericity.md). 설명서 [검사가 프로필마다 보는 것](../manual/README.md#검사가-프로필마다-보는-것).
- **크레이트.** [`hbs_plan`], [`hbs_workspace`], [`hbs_cli`].

### 1.11 실행과 결과 (EXE)

벤치 패널은 연결 전에도 선택한 벤치 파일의 장치와 배선을 보인다. 장치 뒤의 흐린 `→ main (supply)`에서 `supply`는 선택한 DUT 프로필의 역할 `main`이 선언한 타입이다. 배선된 역할의 타입을 모르면 괄호 안에 `알 수 없음`을 두며 배선이 없으면 타입을 붙이지 않는다. 목록 출처는 구역 머리의 보조 글과 정보 툴팁에, 장치 드라이버와 역할 타입의 출처는 행의 툴팁에 둔다. 드라이버의 검증 수준은 별도의 값이다. 연결 뒤 관측한 장치와 채널 정보에는 상태·출처·나이가 붙는다. 슬롯·다이어그램은 계획의 상대 시각을 보이고, 단계 상세의 Rows와 다이어그램 사슬의 명령 요약은 내용 글꼴과 구문 색을 쓴다. 줄 위치는 오른쪽 보조 열이다. 단계 상세 열은 따로 스크롤하고 확대해도 선택한 원문 줄을 열 수 있다. 레일의 긴 블록 제목을 말줄임할 때 줄 위치는 남고 툴팁으로 제목 전문을 읽는다. 상세의 수와 단위는 같은 줄에 둔다. 모니터는 관측의 출처·원천·시계를 표시한다. 결과의 시각은 기록 자체에서 읽는다. 미완료이거나 판정을 확인할 수 없는 기록은 이유가 있는 상태를 보인다.

요구: [1.11절](requirements.md#111-실행과-결과-exe).

#### FS-EXE-1

`hbs run`이 테스트와 대상을 골라 실행하고 결과 줄과 종료 코드를 낸다.

- **입구.** `hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <file> --arm <permit id>) --out <folder> [--test …]... [--tag …]... [--image <name>=<path>]... [--require verified]`.
- **규칙과 한계.** 종료 코드는 0~4이고 다시 읽은 기록에서 나온다(3.1절). 「판정 없음」인 테스트는 통과가 아니지만 코드를 0 아닌 값으로 만들지 않는다. 결과 줄은 사람이 읽는 글이라 `--lang`에 따라 달라진다. 실행 폴더는 `--out` 아래 `{시작 UTC}-{번호}`이고 입력 사본은 `inputs`다. `--out` 아래에 실행 폴더를 만들지 못하면(기록이 없음) 4로 끝난다(판정 J96의 4). 물을 사람이 없어 사람의 줄은 「운영자 없음」이다. 프로젝트 파일이 고정한 판과 맞지 않는 팩은 `check`·`plan`처럼 `run`도 쓰지 않는다: `run`은 그 문제 줄을 쓰고 계획대로 돌며, 그 팩의 명령을 쓰는 테스트는 정적 검사가 거부한다(판정 J96의 3. `check`·`plan`은 그 문제를 1로 센다).
- **검증.** ACC-1.6 자동 시험으로 확인.
- **근거.** EXE-1. 설계 [7장](../design/07-engine.md). [`hbs_cli.md`](../interfaces/hbs_cli.md) 6·7·20.7절. 설명서 [hbs run](../manual/README.md#hbs-run).
- **크레이트.** [`hbs_cli`], [`hbs_record`], [`hbs_run_store`].

#### FS-EXE-2

기록은 `run.jsonl`이고 엔진이 덧붙이기만 한다.

- **입구.** 실행 폴더의 `run.jsonl`. 앱의 실행은 `{프로젝트}\.hbstudio\runs`에 둔다.
- **규칙과 한계.** 머리, 번호 붙은 사건, 꼬리로 이뤄진다. 꼬리가 없으면 미완이다. 입력은 정확한 바이트를 내용 주소로 저장한다. 기록 판은 `RECORD_VERSION`(4)이고 판 1~4를 읽는다. 기록 줄 상한은 `MAX_RECORD_LINES`, `MAX_RECORD_LINE_BYTES`다. 기록은 자동으로 지우지 않는다.
- **검증.** ACC-1.6 자동 시험으로 확인.
- **근거.** EXE-2, EXE-7. 설계 [7장](../design/07-engine.md) 기록. [`hbs_record.md`](../interfaces/hbs_record.md) 4절, [`hbs_run_store.md`](../interfaces/hbs_run_store.md), [`hbs_wire.md`](../interfaces/hbs_wire.md).
- **크레이트.** [`hbs_record`], [`hbs_run_store`], [`hbs_wire`], [`hbs_cli`].

#### FS-EXE-3

결과는 기록의 투영이다. 따로 저장하지 않고 다시 읽으면 같은 판정이 나온다.

- **입구.** 결과 패널, 결과 줄, 내보내기.
- **규칙과 한계.** 증거는 값, 단위, 출처, 원천, 구간, 시계를 가진다. 결과 트리의 근거 행은 흐린 앞말 뒤에 실제 값을 본문색으로 보인다. 오른쪽 보조 열에는 기록의 시계와 관측 구간이 나오며, 둘 중 하나라도 없으면 「시각 알 수 없음」이다. 상세에서 전체 근거를 읽는다. 판정마다 표본 수와 가장 긴 간격을 기록한다. 실행마다 채널별 끝 상태표가 남는다.
- **검증.** ACC-1.10 자동 시험으로 확인.
- **근거.** EXE-3, EXE-4, EXE-5. 설계 [2장](../design/02-domain-model.md), [7장](../design/07-engine.md). [`hbs_record.md`](../interfaces/hbs_record.md) 6절.
- **크레이트.** [`hbs_record`], [`hbs_runs`], [`hbs_view_results`].

#### FS-EXE-4

기록을 JUnit XML, CSV, 줄 단위 CSV로 내보낸다. 명령줄과 결과 화면이 같은 바이트를 쓴다.

- **입구.** `hbs export <run-folder>... --format junit|csv|csv-lines`(폴더 여럿은 [FS-EXE-10](#fs-exe-10)의 보고서 하나). 결과 패널의 [내보내기] 메뉴에서 [JUnit XML로 내보내기], [CSV로 내보내기], [줄 단위 CSV로 내보내기]와 팔레트 `hbstudio.results.export_junit`, `hbstudio.results.export_csv`, `hbstudio.results.export_lines`.
- **규칙과 한계.** 묶음 이름에 대상이 들고, 판정 불가는 이유가 붙은 error, 미평가와 건너뜀은 skipped, 「판정 없음」은 `no_verdict_line`과 `checks=0`이 붙은 skipped다. 판정과 이유는 기록 철자이고 바이트는 화면 언어와 상관없다. JUnit과 CSV는 판 2, 줄 단위 CSV는 판 1이다. 줄 단위 CSV는 판정 줄과 `let` 줄마다 한 행이고 다시 계산하지 않는다(허용 오차의 끝은 비운다). 필요한 것은 `run.jsonl`과 위 폴더의 `inputs`뿐이다. 찢긴 기록과 꼬리 없는 기록도 미완으로 내보내고 표준 오류에 알린다. 읽지 못한 끝의 글은 명령에 준 철자의 경로를 쓴다: 기록은 `{폴더}\run.jsonl`, 입력 사본은 `{폴더의 부모}\inputs\{hex}`다(폴더의 마지막 부분이 `.`나 `..`이면 부모는 `{폴더}\..`. 검토 BB3-FN의 F7, 꾸러미 BB3-FIX-FN. 앞에는 절대 경로였다. 시험 `crates/hbs_cli/tests/bb3_fn/mod.rs`의 `an_export_that_cannot_read_names_its_paths_as_given`). 명령줄은 표준 출력에만 쓴다. 결과 화면의 내보내기는 OS 저장 창으로 파일에 쓴다.
- **검증.** ACC-7.2 자동 시험으로 확인.
- **근거.** EXE-6. [`hbs_record.md`](../interfaces/hbs_record.md) 「내보내기 판 2」, 「줄 단위 내보내기 판 1」. [`hbs_cli.md`](../interfaces/hbs_cli.md) 「기록 내보내기 (계약 50)」. 설명서 [hbs export](../manual/README.md#hbs-export), [실행 기록 내보내기](../manual/README.md#실행-기록-내보내기).
- **크레이트.** [`hbs_record`], [`hbs_cli`], [`hbs_runs`], [`hbs_view_results`], [`hbs_run_store`].

#### FS-EXE-5

기록 삭제: 기록은 자동으로 지우지 않고 사람이 고른 기록만 지운다.

- **입구.** 결과 패널의 [기록 삭제], 팔레트 `hbstudio.results.remove`. 이력 트리에서 여러 기록을 표시할 수 있다.
- **규칙과 한계.** 확인 창은 하나이고 지우기 직전에 한 번 더 살핀다. 기록 삭제는 사람만 한다(AI 도구 없음).
- **검증.** 수용 항목 없음(4장 머리: 12장의 5단계 수용 줄에 문장이 없다). 시험: `crates/hbs_run_store/tests/cleanup/mod.rs`, `crates/hbs_view_results/tests/results/fx_clean.rs`.
- **근거.** EXE-7. [`hbs_run_store.md`](../interfaces/hbs_run_store.md) 「5단계 · 기록 정리」. 설명서 [기록 삭제](../manual/README.md#기록-삭제).
- **크레이트.** [`hbs_run_store`], [`hbs_runs`], [`hbs_view_results`].

#### FS-EXE-6

실행·디버그 패널과 실행 설정 화면이 무엇을, 어떤 프로필과 이미지로, 어디서, 어떤 속도와 디버그로 돌릴지 고른다.

- **입구.** 아래 영역의 **실행·디버그**(`hbstudio.panel.run`). `f4`(실행 설정), `shift-f5`(정지), `ctrl-shift-f5`(마지막 실행 다시). 실행 설정을 거치지 않는 시작은 [FS-EXE-11](#fs-exe-11)이다. 실행 설정 화면(`hbstudio.dialog.run_settings`). **실행** 메뉴에서 일반·시뮬레이션·벤치 시작을 고르면 같은 실행 설정을 연다. 대상을 지정한 메뉴는 해당 대상을 미리 선택한다.
- **규칙과 한계.** 실행 설정의 구역은 테스트, 대상과 프로필, 옵션 순서다. 단일 선택인 범위는 파일 / 테스트 하나 / 태그 / 커서 위치의 테스트이고, 테스트 파일 여럿, DUT 프로필 여럿(시뮬레이션), 이미지 바꿔치기, 실제 속도, 디버그 실행, 실패 시 멈춤을 고른다. 저장하지 않은 편집이 있으면 [저장하고 실행]이다. 디버그 실행은 테스트 파일 하나와 프로필 하나다. 실행 설정 화면에는 [마지막 실행 다시]가 없다. 시작을 요청하고 답을 기다리는 실행은 멈출 수 없다(「정지 · 쓸 수 없음(시작 중)」). 주 창이 활성이 아닐 때 실행이 끝나거나 사람의 답을 기다리면 작업 표시줄이 깜박인다(FS-UI-12). 깨끗하지 않게 끝난 까닭은 왼쪽 요약에 어느 탭에서나 보인다. 출력 탭은 그 실행의 모니터가 보관한 콘솔 줄(배치 128개까지)을 모두 보이고, 밀려난 줄이 있으면 첫 행이 그 수를 말한다. 끝을 보고 있으면 새 줄을 따라가고, Ctrl+C는 고른 줄을 받은 그대로 복사한다(꾸러미 UXR-W3L). Tests의 시험 제목은 파일명과 같은 글 크기이며 흐리게 보인다. 파일·프로필·옵션의 선택은 체크로 표시한다. 일반 행을 한 번 누르면 행을 고르고, Enter나 두 번 누르면 적용한다. 대상은 한 행의 시뮬레이션·벤치 단추에서 고른다. 목록에서 Tab을 누르면 오른쪽 아래의 취소, 실행 순으로 이동한다. 실행·디버그 패널은 왼쪽에 Run과 DUT 프로필을 두고 오른쪽에서 Inspect·Breakpoints·Output 탭을 전환한다. 실행·모니터의 머리 상태 칩은 패널 바탕 위에 상태 아이콘과 같은 색의 테두리를 쓴다. 실행 종류·대상과 기록 값은 맨 글로 보인다. Run과 Running의 값 시작점은 같다. Running의 `test`, `step`, `group`은 두 언어 모두 스크립트의 철자를 쓴다. DUT 프로필을 여럿 실행하면 구역 머리 오른쪽에 완료 수와 전체 수를 보인다. 일반 키·값 행의 왼쪽에는 프로필 이름, 오른쪽에는 그 프로필의 실제 상태를 보인다. 실행 전에도 같은 프로필 이름이나 선택 없음 한 줄이 보인다. 프로필 파일 이름은 행 툴팁에 있다. 멈춤 들여다보기의 읽기 표는 값·출처·원천·시계를 구분한다. 읽지 못한 대상의 값·출처·시계는 흐린 `Unknown`이며, 원천은 호스트가 아는 이 실행의 원천이다. 이유는 툴팁에서 확인한다. Inspect와 Monitor의 문자열 표기는 같다. Run과 Inspect에 넘친 내용은 각 열의 세로 막대로, 넓은 Inspect 표는 가로 막대로 읽는다. Inspect 아래의 잡은 자원과 준비된 관측자까지 스크롤할 수 있다.
- **검증.** ACC-3.10, ACC-7.46(출력 탭의 몫) 자동 시험으로 확인.
- **근거.** EXE-8. 설계 [7장](../design/07-engine.md), [10장](../design/10-ui.md). [ux.md 7절](ux.md#7-실행디버그와-키). [`hbs_view_run.md`](../interfaces/hbs_view_run.md), [`hbs_runs.md`](../interfaces/hbs_runs.md). 설명서 [실행하기](../manual/README.md#실행하기).
- **크레이트.** [`hbs_view_run`], [`hbs_runs`], [`hbs_station`], [`hbs_engine_client`], [`hbstudio`].

#### FS-EXE-7

정지와 두 번째 정지.

- **입구.** `shift-f5`, 실행 툴바의 [정지]. 정리 중의 두 번째 [정지].
- **규칙과 한계.** 첫 정지는 언제나 정리를 거치고 요청됨과 끝남을 구분한다. 두 번째 정지는 정리를 건너뛰되 안전 순서는 건너뛰지 않는다. 정지가 끊은 테스트는 「중단(정지)」, 돌지 않은 테스트는 「미평가(정지)」다. 두 번째 정지는 사람만 한다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_runs/tests/runs/second_stop.rs`, `crates/hbs_view_run/tests/run/second_stop.rs`.
- **근거.** ENG-6. [`hbs_record.md`](../interfaces/hbs_record.md) 「기록 판 2: 사람의 정지」. 설명서 [정지와 두 번째 정지](../manual/README.md#정지와-두-번째-정지).
- **크레이트.** [`hbs_runs`], [`hbs_view_run`], [`hbs_engine`], [`hbs_record`].

#### FS-EXE-8

결과 패널과 실행 이력에서 판정과 증거를 보고 줄로 간다.

- **입구.** 아래 영역의 **결과**(`hbstudio.panel.results`). 판정 행에서 원문으로(`hbstudio.results.source_line`), [실패만 보기]와 `hbstudio.results.failures_only`, [이전 실패]·[다음 실패]와 `shift-alt-f8`·`alt-f8`(포커스가 어디에 있든 돈다). 이력 행의 오른쪽 단추나 `Shift+F10` 메뉴.
- **규칙과 한계.** 이력 행은 `{날짜} {시:분} UTC · {시험 파일} · {원천} · {DUT}`다. 지켜본 실행이 깨끗하지 않게 끝나면 결과 패널이 앞으로 오고 포커스는 그대로다. 다음·이전 실패는 그 행을 고르고 원문의 그 줄로 가며, 줄이 사라졌으면 가지 않고 알린다. 판정 행의 상세는 판정 낱말의 한 줄 뜻과 `기대`(그 줄의 원문 식)·`관측`(값과 단위)을 나란히 보인다. 이력 열의 폭은 끌어 바꾼다. 기본 폭에서 판정 칩이 서면 끝의 DUT 이름이 가려진다(툴팁과 상세에 있다). 오른쪽 칩은 저장된 판정 수(`1 failed`, `2 passed`) 또는 수락된 정지(`Stopped`, `정지 완료`)를 표시한다. 툴팁에서 전체 UTC와 판정별 수, 폴더·종료 코드·크기를 확인한다. 패널의 위치 낱말 `기록`은 상세와 이력 툴팁에 있고 각 시각에는 시계 이름이 붙는다. 상세는 원천·DUT·시험 파일·선택·플래그·드라이버 검증 수준과 폴더를 각각 키·값으로 표시한다. 선택한 기록에는 테스트별 접이식 판정과 근거, 구간·시계·원천·표본 수, 끝 상태표와 원인 행이 있다. 기록의 줄은 지금 문서의 줄에 「같음 / 옮겨짐 / 사라짐」으로 이어진다. 끝까지 쓰이지 않은 기록은 「기록 미완」이다. 읽지 못한 기록은 「기록 · 쓸 수 없음(…)」 행이다. 그 행이 기록 폴더의 자리를 말할 때 폴더 아래 파일은 폴더에서의 이름, 폴더 자신은 화면 언어의 `기록` / `record`다(검토 BB3-FN의 F14, 꾸러미 BB3-FIX-OP. 앞에는 한국어 화면에도 `record`였다). AI가 시작한 실행은 상세에 「시작 · AI 에이전트 · …」 한 줄이 붙는다(FS-AST-13). 그 줄은 키 칸 없이 줄을 가로지르는 한 줄이고 기록이 지은 글을 자르지 않는다(모르는 철자의 줄도 같음. 검토 BB3-UI의 F9, 꾸러미 BB3-FIX-UI. 앞에는 키 칸 `시작`과 값으로 나눠 그렸다).
- **검증.** ACC-3.10, ACC-7.36 자동 시험으로 확인. 실물 화면은 ACC-7.39 소유자 확인 필요. 시작한 쪽 줄은 `crates/hbs_view_results/tests/results/started_by.rs`의 `each_agent_and_approval_and_a_member_this_version_does_not_read_have_their_words`, 기록 폴더의 자리 낱말은 `crates/hbs_runs/src/load.rs`의 `history_failure::a_record_folders_reason_names_it_in_the_words_language`.
- **근거.** EXE-9, EXE-3. 설계 [6장](../design/06-script-format.md) 6.10절, [10장](../design/10-ui.md). [`hbs_view_results.md`](../interfaces/hbs_view_results.md). 설명서 [결과 보기](../manual/README.md#결과-보기).
- **크레이트.** [`hbs_view_results`], [`hbs_runs`], [`hbs_text`], [`hbs_record`].

#### FS-EXE-9

실시간 모니터와 수동 조작.

- **입구.** 아래 영역의 **모니터**(`hbstudio.panel.monitor`). 관측 목록, 손으로 값 하나 읽기, 수동 조작 폼.
- **규칙과 한계.** 관측 행은 역할.읽기.필드, 값, 출처, 원천, 시계·구간, 나이와 띠의 일곱 열이다. 표의 최소 폭은 44rem이고 가로 막대로 머리와 행을 함께 움직인다. 원천이 벤치 드라이버이면 해당 능력의 검증 수준을 같은 칸에 표시한다. 레벨로 선언된 수치만 띠로 그린다. 선택한 행의 전체 근거는 상세에서 읽는다. 목록이 갱신되어 같은 인덱스에 다른 측정 계열이 오면 선택을 해제한다. 수동 줄에는 역할과 동작 콤보, 인자, 보내기가 차례대로 있다. 역할·멤버 콤보의 값과 자리 글은 UI 글 크기를 쓰고, 툴팁에서 칸 이름을 읽는다. 상태를 바꾸는 조작은 가드를 지나고 무장이 필요하며 기록된다. 실행 중에는 이유와 함께 꺼진다. 배선하지 않은 장비의 직접 선택 폼은 모니터 패널 머리의 더 보기 → 수동 세션 한계 입력에서 연다. 여기에 사람이 적은 한계를 사용한다. 시뮬레이션 값을 보이며 연결된 벤치가 없으면 보내기가 꺼지고 「쓸 수 없음(시뮬레이션 세션에는 수동 조작이 없음)」이 보인다. 벤치에서는 읽기 요청과 상태를 바꾸는 동사를 구분해 고른다. 수동 동사는 사람만 한다. 그 연결의 수동 결과를 16개까지 새것이 위로 보이고, 읽기의 결과에는 엔진이 기록에 쓴 값이 출처·원천·시계와 함께 남는다. 거부·실패·결과 불명의 줄에는 값이 없다. 연결이 바뀌면 목록이 빈다(꾸러미 UXR-W3L). 실행 id와 벤치 연결 번호는 되풀이되므로(실행 폴더마다 `00000001`부터, 연결은 엔진 세션마다 1부터) 모니터는 누구의 값인지를 엔진 세션, 세션 이름, station의 실행 모니터 번호로 가른다. 그 셋이 바뀌면 머리가 바뀌는 갱신에서 행을 비우므로, 다음 실행이나 다음 연결의 머리 아래에 앞의 값이 보이지 않는다. 한 엔진 세션에서 끝난 실행의 id로 온 배치는 다음 실행의 새 모니터를 연다(MON-FIX). 실행은 시작을 청할 때의 station 실행 모니터 번호를 가지고, 모니터 머리와 실행 패널의 들여다보기·출력은 그 번호 이상의 모니터만 그 실행의 것으로 본다. 그래서 같은 id의 다음 실행이 첫 배치를 보내기 전에는 모니터 머리가 끝난 실행의 끝 낱말과 띠를 그 값 위에 그대로 두고, 다음 실행의 들여다보기는 「쓸 수 없음(이 실행의 모니터 값 없음)」이다(MON-FIX2).
- **검증.** ACC-7.46 자동 시험으로 확인(수동 결과의 값은 127.0.0.1의 대본 상대). 실장비 조작은 소유자 확인 필요(설계 16장 UC-5.7). 시험: `crates/hbs_view_monitor/tests/session/mod.rs`, `crates/hbs_station/tests/monitor/runs.rs`, `crates/hbs_view_run/tests/run/fx_live.rs`, `crates/hbstudio/tests/fx_mon/`, `crates/hbstudio/tests/fx_simmon/`, `crates/hbstudio/tests/uix/mod.rs`.
- **근거.** EXE-10. 설계 [8장](../design/08-debugging.md), [10장](../design/10-ui.md). [`hbs_view_monitor.md`](../interfaces/hbs_view_monitor.md). 설명서 [모니터와 수동 조작](../manual/README.md#모니터와-수동-조작).
- **크레이트.** [`hbs_view_monitor`], [`hbs_station`], [`hbs_cli`], [`hbs_engine`].

#### FS-EXE-10

실행 묶음: 묶음 파일 `<이름>.suite.toml` 하나가 테스트 파일 여럿의 실행, 공통 준비와 정리, 중단 정책을 선언한다. 한 프로필의 묶음 실행은 기록 하나다.

- **입구.** 명령줄 `hbs run --suite <묶음 파일> [--dut <파일>…] (--simulated | --bench <파일> --arm <허가 id>) --out <폴더>`, `hbs check --suite <묶음 파일> [--dut <파일>…]`, `hbs plan --suite <묶음 파일> [--dut <파일>]`(꾸러미 SUITE-N2). 엔진 제어의 `run.start`에 `suite`(묶음 파일의 경로와 다이제스트)를 싣는다: `tests`는 항목의 파일을 항목 차례로, 선택은 비고, 실행 입력 다이제스트는 `input_sha256` 하나다. `hbs export`는 실행 폴더를 여럿 받아 보고서 하나로 낸다. 앱(꾸러미 SUITE-G): 탐색의 테스트 보기의 `실행 묶음` 구역(행은 이름과 `항목 <n>`, 읽지 못한 묶음은 경고와 첫 진단), 열린 묶음 파일의 진단, 실행 설정(F4)의 `실행 묶음` 구역(`RunSettingsView::select_suite`), 결과 보기의 항목별 묶음, 실행 패널의 `실행 묶음 · <이름>`.
- **규칙과 한계.** 묶음 파일의 키는 `schema = 1`, `name`(파일 이름과 같다), 선택 `scope`(범위 파일 `.hbt`), 선택 `stop_on`(`fail`, `inconclusive`, `error`; 기본은 빈 목록), 선택 `duts`, `[[entry]]`(`file`, 선택 `tags`, `test`)다. 경로는 묶음 파일의 폴더에서 `/`로 나눈 상대 경로이고 같은 파일의 두 항목은 거부한다. 범위 파일은 `uses`, `import`, 그룹, 파일 범위 `setup`/`teardown`만 지니고 `test`가 있으면 `suite-scope-test`(계획 오류)다. 범위의 준비는 첫 파일 앞에 한 번 돌고, 정리는 준비에 들어갔으면 실패 뒤에도 마지막 파일 뒤에 돈다. 준비가 실패하면 정지 같은 끝이 겹쳐도 모든 선택 테스트가 오류(묶음 준비 실패)이고 중단 정책은 보지 않는다. 범위가 잡은 보유는 파일 사이에 유지되고, 묶음 정리 뒤에 남은 것은 엔진이 놓는다(엔진이 해제). 판정이 정해진 테스트(돈 테스트, 파일 준비 실패로 오류가 된 테스트, 건너뛴 테스트)의 판정이 `stop_on`에 들면 그 `leave` 뒤에 기록에 `suite_stop`이 서고 그 뒤의 선택 테스트는 모두 미평가(묶음 중단)이며(그 뒤에 들어가는 테스트는 없다), 그때도 파일 정리와 묶음 정리, 끝 안전화가 돈다. 묶음 중단은 실행의 끝이 아니라 종료 코드 2를 주지 않는다(판정대로 1 등). 항목의 선택이 그 파일의 테스트를 고르지 않으면 `suite-entry-empty` 경고다. 엔진 제어의 시작은 선택(`suite_selection`), 항목과 다른 `tests`(`suite_entries`), 묶음이 선언하지 않은 프로필(`suite_duts`), 복호되지 않는 묶음(`suite_invalid`)을 실행 폴더 전에 `usage`로 거부한다. 정지·제어 상실 같은 끝이 먼저 오면 그 끝의 규칙이 이긴다. 명령줄의 `--suite`는 테스트 파일, `--test`, `--tag`와 함께 쓰면 사용법 오류(`함께 쓸 수 없는 인자`)다. 묶음이 `duts`를 선언했으면 `--dut`를 주지 않고(주면 `묶음 … DUT 프로필을 선언했다`, 2), 둘 이상이면 시뮬레이션 실행과 검사는 프로필마다 따로 돌며(폴더 `<out>\<이름>`, 요약 행) 계획과 벤치 실행은 거부한다(`이 명령은 프로필 하나를 받는다`, 2). 선언하지 않았으면 `--dut`가 필요하다. 묶음 파일은 한 번 읽어 그 다이제스트로 적재가 다시 읽는다(사이에 바뀌면 다이제스트 불일치). 결과 줄의 끝에 `[시뮬레이션 실행] 묶음 <이름> · 테스트 <n>, <판정> <k>… · 묶음 중단: <위치>` 줄이 선다. 앱의 실행 설정에서 묶음을 고르면 항목이 실행의 파일(각 파일 전체)이고 항목의 선택은 읽기 전용으로 보이며, 파일·범위 고르기는 `쓸 수 없음(묶음이 정함)`이다. 묶음이 `duts`를 선언했으면 DUT 프로필은 그 목록(묶음의 차례, 프로필마다 실행 하나)이고 다른 프로필은 고를 수 없다. 묶음 실행에는 디버그 실행이 없다. 시작은 묶음 파일과 범위 파일을 저장된 바이트로 다시 읽고(저장 안 된 열린 문서는 먼저 저장), 고른 뒤 항목이 바뀌었으면 시작하지 않으며, 엔진과 같은 줄로 묶음의 실행 입력 다이제스트를 짓는다. 결과 보기는 묶음 범위의 준비, 항목마다 그 파일의 머리 행과 테스트, 묶음 범위의 정리 차례로 보이고, 묶음을 멈춘 테스트 뒤에 `묶음 중단 · <판정>`(경고), 묶음 준비 실패의 테스트는 `오류(묶음 준비 실패)`다. 실행 패널의 끝 사실은 묶음 중단이 남긴 테스트 수 `미평가(묶음 중단) · <n>`이다. 계획 글은 묶음 블록(`suite … stop_on … scope …`, 준비, 항목, 정리)을 지닌다. 여러 폴더의 JUnit은 `<testsuites>` 하나, CSV는 머리 행 하나이고, 한 폴더라도 실패하면 아무것도 쓰지 않는다.
- **검증.** 수용 항목 없음. 시뮬레이션에서만 확인했다(벤치 실행의 묶음은 같은 길이지만 실장비 미검증). 시험: `crates/hbs_bench/tests/suites/`, `crates/hbs_files/tests/suites/`, `crates/hbs_plan/tests/suites/`, `crates/hbs_engine/tests/stage_three/suites.rs`, `crates/hbs_record/tests/suites/`, `crates/hbs_wire/tests/suite_lines/`, `crates/hbs_wire/tests/control/suites.rs`, `crates/hbs_cli/tests/suites/`(실제 `hbs.exe engine`·`hbs.exe run --suite`와 시뮬레이터, 손 기록 `fixtures/s11/suites/nightly.run.jsonl`, 손 계획 글 `fixtures/s11/suites/nightly.plan`, 여러 폴더의 손 내보내기 `fixtures/s11/suites/export/`). 앱(SUITE-G): `crates/hbs_workspace/tests/suites/`(스캔, 열린 문서의 진단, `start.lines`의 다이제스트), `crates/hbs_runs/src/control.rs`(시작의 손 몸), `crates/hbs_view_explorer/tests/explorer/rows.rs`, `crates/hbs_view_run/tests/run/suite_g.rs`, `crates/hbs_view_results/tests/results/suite_g.rs`(손 기록 `nightly.opened.run.jsonl`, `setup_failed.run.jsonl`), `crates/hbstudio/tests/suite_g/`(실행 설정에서 고른 묶음이 실제 엔진에서 `hbs run --suite`와 같은 기록). 화면의 배치는 소유자 확인 필요.
- **근거.** [ADR 0058](../adr/0058-run-suites.md). [`hbs_bench.md`](../interfaces/hbs_bench.md) 34절, [`hbs_plan.md`](../interfaces/hbs_plan.md)·[`hbs_engine.md`](../interfaces/hbs_engine.md)·[`hbs_cli.md`](../interfaces/hbs_cli.md)·[`hbs_wire.md`](../interfaces/hbs_wire.md)의 「P2-C」, [`hbs_record.md`](../interfaces/hbs_record.md)의 「기록 판 5」, [`hbs_files.md`](../interfaces/hbs_files.md) 41절. 설명서 [실행 묶음](../manual/README.md#실행-묶음).
- **크레이트.** [`hbs_bench`], [`hbs_plan`], [`hbs_engine`], [`hbs_record`], [`hbs_wire`], [`hbs_files`], [`hbs_cli`], [`hbs_workspace`], [`hbs_runs`], [`hbs_view_explorer`], [`hbs_view_run`], [`hbs_view_results`].

#### FS-EXE-11

직행 시작: 실행 설정 창을 거치지 않고 시뮬레이션 실행을 시작한다.

- **입구.** `f5`(걸을 것이 없으면 디버그 시작, 있으면 계속), `ctrl-f5`(디버그 없이 실행), 실행·디버그 패널 머리의 [디버그]·[실행]과 더 보기, 메뉴 **실행**·**디버그**. 테스트 하나는 탐색의 행, 원문 `test` 줄의 표지, 커서의 테스트 명령이다(FS-EXE-12).
- **규칙과 한계.** 범위는 탐색의 트리에 포커스가 있으면 고른 행, 그 밖에는 활성 탭의 `.hbt` 파일이다. DUT 프로필과 대상은 상태 표시줄의 것이고 고르지 않았으면 `쓸 수 없음(이유)`와 고르는 창으로 가는 다음 동작을 보인다(하나뿐이어도 저절로 고르지 않는다). 대상이 벤치이거나 저장 안 된 입력이 있으면 그 선택을 채운 실행 설정 창을 열 뿐이고, 사람의 [시작]·[저장하고 실행]과 무장을 그대로 거친다. 직행 시작은 어떤 경우에도 벤치 실행 요청이 되지 않는다: 준비하는 동안 대상, 벤치 연결, DUT 프로필, 실행 입력이 바뀌면 시작 요청 없이 끝나고 까닭을 알린다. 실행 설정의 [시작]과 같은 판단과 같은 실행 전 확인을 지난다. 준비 중의 다른 시작은 `쓸 수 없음(실행 시작을 준비하는 중)`이다. 실제 속도, 이미지 바꾸기, 프로필 여럿은 실행 설정 창에서 고른다.
- **검증.** ACC-7.30, ACC-7.31 자동 시험으로 확인(안전 렌즈의 별도 검토). 실물 화면은 ACC-7.39 소유자 확인 필요.
- **근거.** UI-22. [ADR 0071](../adr/0071-ui-review-wave-2.md)의 결정 1, [ADR 0065](../adr/0065-keys-and-bench-safety.md). [ux.md 7절](ux.md#7-실행디버그와-키). [`hbs_view_run.md`](../interfaces/hbs_view_run.md), [`hbstudio.md`](../interfaces/hbstudio.md). 설명서 [시뮬레이션으로 테스트 하나 돌리기](../manual/README.md#시뮬레이션으로-테스트-하나-돌리기).
- **크레이트.** [`hbstudio`], [`hbs_view_run`], [`hbs_shell`].

#### FS-EXE-12

테스트 중심의 실행: 테스트마다의 마지막 판정, 행과 줄에서 실행, 실패한 것만 다시 실행.

- **입구.** 탐색의 테스트 행([실행], [디버그], 문맥 메뉴의 결과로 가기), 원문 `test` 줄 gutter의 `▷`, 팔레트 `hbstudio.run.test_at_cursor`·`hbstudio.debug.test_at_cursor`·`hbstudio.run.rerun_failed`, 결과 패널의 더 보기.
- **규칙과 한계.** 행의 판정은 상태 표시줄의 지금 DUT 프로필과 대상으로 돈 마지막 기록의 것이고 단계 낱말이 붙는다(`통과 · 시뮬레이션 실행`). 그런 기록이 없으면 `기록 없음`, 기록 뒤에 저장된 파일이 바뀌었으면 `낡음`, 견주지 못하면 `쓸 수 없음(이유)`, 끝나지 않은 새 기록은 `기록 미완`이고 앞 기록의 판정으로 채우지 않는다. 머리를 읽지 못한 기록은 마지막 기록에서 빠진다. 시작은 모두 직행 시작(FS-EXE-11)이다. 실패한 것만 다시 실행은 마지막 실행에서 실패·판정 불가·오류인 테스트만 같은 DUT 프로필과 대상으로 돌고, 들지 않은 것의 수와 지금 파일에 없는 테스트의 수를 말한다. 벤치는 다시 실행 확인 창이 그 이름들을 보이고 사람을 기다린다. DUT 프로필 여럿의 시뮬레이션은 프로필마다 돈다. 실행 묶음의 마지막 실행과, 이름이 다른 테스트도 고르는 경우는 이유와 함께 꺼진다.
- **검증.** ACC-7.33, ACC-7.34 자동 시험으로 확인. 실물 화면은 ACC-7.39 소유자 확인 필요.
- **근거.** UI-23. [ADR 0071](../adr/0071-ui-review-wave-2.md)의 결정 2. [ux.md 2.1.3절](ux.md#213-탐색-2단계), [7절](ux.md#7-실행디버그와-키). [`hbs_runs.md`](../interfaces/hbs_runs.md), [`hbs_view_explorer.md`](../interfaces/hbs_view_explorer.md). 설명서 [탐색 패널](../manual/README.md#탐색-패널).
- **크레이트.** [`hbs_runs`], [`hbs_view_explorer`], [`hbs_view_source`], [`hbs_view_run`], [`hbstudio`].

### 1.12 디버깅 (DEB)

요구: [1.12절](requirements.md#112-디버깅-deb).

#### FS-DEB-1

중단점은 어느 줄에나 걸리고 그 동작을 보내기 전에 멈춘다.

- **입구.** `f9`(`shell.debug.breakpoint`), gutter, 중단점 목록(`hbstudio.breakpoints.show`, `hbstudio.breakpoints.go_to`, `hbstudio.breakpoints.remove`, `hbstudio.breakpoints.remove_all`). 켜고 끄기는 목록의 `Space`와 [켜기]·[끄기], gutter 표식의 오른쪽 단추 메뉴, 캐럿의 줄에서 `Shift+F10`, 팔레트 `hbstudio.breakpoints.toggle`.
- **규칙과 한계.** 관측 줄의 중단점은 그 창이 붙은 줄로 옮겨지고 옮겨졌다고 보인다. 옮긴 중단점의 툴팁은 한국어에서 `25줄에서 멈춤`처럼 표시한다. 파일을 다시 읽은 뒤에는 줄 비교로 다시 붙이고 못 붙인 것은 「위치 잃음」이다. 중단점은 프로젝트마다 남는다: 문서를 닫아도, 앱을 다시 띄워도 있다(앱 종료 너머로는 폴더 넷, 폴더마다 128개, 줄의 글 256바이트까지). 저장한 줄 번호의 글이 그대로일 때만 다시 붙고 닮은 줄로 옮기지 않는다. 열지 않은 입력 파일의 켜진 중단점에서도 멈춘다. 꺼 둔 중단점(`중단점 꺼 둠`)은 남아 있고 멈추지 않는다. 표식은 켜진 것 `●`, 꺼 둔 것 `○`, 위치를 잃은 것 `?`다. 디버그 실행과 계획 재생의 시작은 위치를 잃은 중단점의 수를 알린다. 열린 폴더 밖의 파일의 중단점은 그 문서가 열려 있는 동안만 있다. 조건, 횟수, 로그는 없다.
- **검증.** ACC-3.12, ACC-5.1, ACC-7.47 자동 시험으로 확인. 표식의 실물은 ACC-7.51 소유자 확인 필요.
- **근거.** DEB-1, DEB-10. 설계 [8장](../design/08-debugging.md). [`hbs_debug.md`](../interfaces/hbs_debug.md). 설명서 [중단점 목록](../manual/README.md#중단점-목록).
- **크레이트.** [`hbs_debug`], [`hbs_view_run`], [`hbs_view_source`], [`hbs_workspace`](프로젝트마다의 보관), [`hbs_ui`](표식과 메뉴), [`hbs_runs`].

#### FS-DEB-2

단계 실행: Step Over, Step In, Step Out, Continue, Pause, Stop.

- **입구.** `f10`, `f11`, `shift-f11`, `f5`, `f6`, `shift-f5`. 디버그 툴바.
- **규칙과 한계.** Step 셋은 정지 중에만 동작한다. 요청은 가드 토큰을 실어 보내므로 낡은 요청이 동작하지 못한다. 키는 진행 중인 실행, 열린 기록 걷기, 열린 계획 재생의 차례로 걷는다. 걸을 것이 없으면 `f5`는 디버그 시작이고(FS-EXE-11) 나머지 키는 이유를 알린다. 디버그 키는 새 재생을 열지 않는다. 프레임은 테스트 → 그룹 → step이고 REPL은 없다.
- **검증.** ACC-3.12, ACC-5.1, ACC-7.32 자동 시험으로 확인(실제 키보드와 화면은 ACC-5.6).
- **근거.** DEB-2. 설계 [8장](../design/08-debugging.md). [ux.md 7.1절](ux.md#71-키-요구). 설명서 [키가 무엇을 걷는지](../manual/README.md#키가-무엇을-걷는지).
- **크레이트.** [`hbs_debug`], [`hbs_engine`], [`hbs_view_run`], [`hbs_shell`].

#### FS-DEB-3

일시 정지는 명령 사이에서 걸리고 한계가 있다.

- **입구.** `f6`, 정지 중의 [정지 유지].
- **규칙과 한계.** 정지에 걸친 창은 판정 불가(창 안에서 일시 정지)다. 시뮬레이션에서도 같다. 한계는 엔진 상수 `PAUSE_LIMIT_MS`이고 DUT 프로필은 줄이기만 한다. 만료되면 안전 순서다. 카운트다운은 기한이 있는 벤치 일시 정지에만 있다. 정지 유지는 사람만 한다.
- **검증.** ACC-5.1 자동 시험으로 확인.
- **근거.** DEB-3. 설계 [8장](../design/08-debugging.md). 설명서 [일시 정지의 한계](../manual/README.md#일시-정지의-한계).
- **크레이트.** [`hbs_engine`], [`hbs_view_run`], [`hbs_runs`].

#### FS-DEB-4

「실패나 오류가 나면 정리 전에 멈춤」을 켤 수 있다.

- **입구.** 실행 설정 화면의 「실패나 오류가 나면 정리 전에 멈춤」.
- **규칙과 한계.** 켜면 디버그 실행도 켜진다.
- **검증.** ACC-5.1 자동 시험으로 확인.
- **근거.** DEB-4. 설계 [8장](../design/08-debugging.md).
- **크레이트.** [`hbs_engine`], [`hbs_view_run`], [`hbs_runs`].

#### FS-DEB-5

멈춘 자리 들여다보기: 멈춘 까닭, 이름의 값, 역할의 읽기(출처, 원천, 나이), 잡은 자원, 타깃 상태, 준비된 관측자.

- **입구.** 디버그 실행이 멈췄을 때의 실행·디버그 패널의 Inspect 탭. 맨 위의 `멈춘 까닭`과 `이름`(FS-DEB-9).
- **규칙과 한계.** 멈춤에서만 보인다. 벤치 값의 검증 수준은 「검증 수준 알 수 없음」으로 적는다. 종류마다 8줄까지 보이고 나머지는 센다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_view_run/tests/run/fx_live.rs`, `crates/hbstudio/tests/fx_live/`.
- **근거.** DEB-5. 설계 [8장](../design/08-debugging.md). 설명서 [멈춘 자리 들여다보기](../manual/README.md#멈춘-자리-들여다보기).
- **크레이트.** [`hbs_view_run`], [`hbs_runs`], [`hbs_cli`].

#### FS-DEB-6

계획 재생: 장비 없이 계획을 같은 조작으로 걷는다.

- **입구.** 테스트 파일 탭에서 메뉴 **디버그**나 팔레트의 `디버그: 계획 재생`(`hbstudio.debug.plan_replay`). 열린 재생은 디버그 키로 걷고 `shift-f5`로 끝낸다.
- **규칙과 한계.** 위치 모델은 하나이고 원천은 넷(계획 재생, 시뮬레이션 실행, 벤치 실행, 끝난 기록)이다. 재생 띠는 파일과 줄만 보이고 프레임 목록과 반복 회차는 없다.
- **검증.** ACC-3.12, ACC-7.32 자동 시험으로 확인.
- **근거.** DEB-6. 설계 [8장](../design/08-debugging.md). 설명서 [계획 재생](../manual/README.md#계획-재생).
- **크레이트.** [`hbs_debug`], [`hbs_view_run`], [`hbs_plan`].

#### FS-DEB-7

끝난 기록을 실행 중과 같은 조작으로 걷는다(기록 걷기).

- **입구.** 결과 패널의 기록 걷기 단추와 팔레트 `hbstudio.results.continue`, `hbstudio.results.step_over`, `hbstudio.results.step_in`, `hbstudio.results.step_out`, `hbstudio.results.step_back`, `hbstudio.results.start`, `hbstudio.results.end`. 판정 행의 메뉴와 팔레트의 `결과: 여기서 기록 걷기`(`hbstudio.results.walk_from_here`). 결과 패널에 포커스가 있을 때의 디버그 키.
- **규칙과 한계.** 걷기는 열리고 닫힌다. 열린 동안 디버그 키는 포커스와 상관없이 그 기록을 걷고, 걸음마다 결과의 행이 골라지고 원문이 그 줄을 보이며 상태 표시줄이 `기록 · {n}줄`을 말한다. 줄이 사라졌거나 견주지 못하면 원문은 움직이지 않는다. `shift-f5`, 다른 기록 고르기, 기록 삭제, 실행의 시작, 계획 재생이 닫는다. 걷기와 재생은 함께 열려 있지 않다. 기록의 줄을 지금 문서의 줄에 이어 「같음 / 옮겨짐 / 사라짐」으로 보인다. 꼬리가 없는 기록은 미완이다.
- **검증.** ACC-7.45 자동 시험으로 확인(실물 화면은 ACC-7.51 소유자 확인 필요). 그 밖의 시험: `crates/hbstudio/tests/fx_replay/`, `crates/hbs_view_results/tests/results/fx_res.rs`.
- **근거.** DEB-6, DEB-9, EXE-9. 설계 [8장](../design/08-debugging.md). 설명서 [기록 걷기](../manual/README.md#기록-걷기).
- **크레이트.** [`hbs_view_results`], [`hbs_runs`], [`hbs_debug`].

#### FS-DEB-8

디버그 플래그와 「수동 개입」 플래그가 기록에 남는다.

- **입구.** 없음. 결과의 플래그 줄과 이력 행의 보조 글.
- **규칙과 한계.** 디버그 플래그가 붙은 실행은 `--require` 조건을 만족하지 못한다. 디버그 중에 상태를 바꾸는 수동 조작은 「수동 개입」을 붙이고, 그 플래그만으로 `--require`가 실패하지는 않는다. 수동 개입은 모니터와 실행·디버그 패널에 보이지 않는다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_record/tests/stage_three/mod.rs`, `crates/hbs_cli/tests/bench_run/interactive/manual.rs`.
- **근거.** DEB-7. 설계 [8장](../design/08-debugging.md). [`hbs_record.md`](../interfaces/hbs_record.md) 20절.
- **크레이트.** [`hbs_record`], [`hbs_engine`], [`hbs_cli`], [`hbs_view_results`].

#### FS-DEB-9

멈춘 자리에서 이름의 값과 멈춘 까닭을 읽는다.

- **입구.** 디버그 실행이 멈췄을 때 Inspect 탭 맨 위의 두 표. 방향 키로 행을 고르고, Enter나 두 번 누르기로 그 줄에 가고, Ctrl+C로 복사한다.
- **규칙과 한계.** `이름`은 멈춘 자리의 테스트와 파일 범위가 이름 붙인 `let`과 `for each` 변수이고 칸은 이름, 값, 출처, 원천, 줄이다. 엔진이 쥔 것만 보이고 식을 계산하거나 장비를 읽지 않는다. 값이 없으면 `쓸 수 없음(아직 닿지 않음)`처럼 까닭을 말하고, 반복 안에서는 이번 회차의 값만 값이다. 계획이 적은 값의 출처는 `없음(계획이 적은 값)`이다. 이름의 값에는 시각이 없다. 64개까지다. `멈춘 까닭`은 실패나 오류에서 멈췄을 때만이고, 멈추게 한 줄과 그 판정의 낱말·`기대`(그 실행이 읽은 글의 줄)·`관측`·출처·원천·시계와 구간을 보인다. 엔진이 주지 않은 것은 `알 수 없음`이다. 진행 중인 실행에는 두 표가 없다. 순서 기대가 멈추게 하면 그 기대의 머리 줄이 멈춘 줄로 적힌다. 민감한 읽기의 값은 싣지 않는다.
- **검증.** ACC-7.44 자동 시험으로 확인(시뮬레이션의 실제 엔진). 실물 화면은 ACC-7.51 소유자 확인 필요. 실장비 벤치의 멈춤은 확인하지 않았다.
- **근거.** DEB-8. [ADR 0072](../adr/0072-ui-review-wave-3.md)의 결정 2. [ux.md 7.2절](ux.md#72-디버그-깊이-요구-계약-변경-uxr-c4). [`hbs_engine.md`](../interfaces/hbs_engine.md), [`hbs_wire.md`](../interfaces/hbs_wire.md), [`hbs_view_run.md`](../interfaces/hbs_view_run.md). 설명서 [멈춘 자리 들여다보기](../manual/README.md#멈춘-자리-들여다보기).
- **크레이트.** [`hbs_engine`], [`hbs_view_run`], [`hbs_wire`], [`hbs_cli`], [`hbs_engine_client`], [`hbs_runs`], [`hbs_workspace`](실행이 읽은 글).

### 1.13 AI (AST)

요구: [1.13절](requirements.md#113-ai-ast).

#### FS-AST-1

조회 전용 지식 통로가 레지스트리에서 만든 스냅샷을 쪽 단위로 주고, 계산만 하는 `check`, `plan` 도구를 준다.

- **입구.** 에이전트가 받는 stdio MCP 서버 `hbs_knowledge_mcp.exe`(대화마다 앱이 넘긴다).
- **규칙과 한계.** 스냅샷은 명령 스키마와 도움말, 장비 타입과 그룹, 지금 DUT 프로필의 역할, 한계, 기능 표지, 변수, 역할이 묶였는지를 담는다. 주소, 시리얼, 신원, 호스트 이름은 구조상 들어가지 않는다. 서버에는 프로세스 띄우기, 네트워크, 쓰기가 없고(gate) 엔진에 닿는 길이 없다.
- **검증.** ACC-6.2, ACC-6.3 자동 시험으로 확인.
- **근거.** AST-1, AST-2, AST-7. 설계 [9장](../design/09-ai.md). [`hbs_knowledge_mcp.md`](../interfaces/hbs_knowledge_mcp.md).
- **크레이트.** [`hbs_knowledge_mcp`], [`hbs_wire`], [`hbs_catalog`].

#### FS-AST-2

에이전트 경로를 설정에 적고, 띄울 때마다 확인을 받는다.

- **입구.** 설정 창의 에이전트 경로(설정 2~5, 9. 글 칸이나 [찾아보기…]가 여는 시스템 경로 창). 대화 패널의 에이전트 고르기.
- **규칙과 한계.** Claude, Codex, Copilot을 모두 ACP로 붙인다. 비었거나 파일이 없으면 「쓸 수 없음(이유)」이고 PATH를 찾지 않는다. Codex는 세 경로가 다 있어야 띄운다. 로그인은 벤더 CLI가 하고 앱은 토큰을 다루지 않는다. 띄우기 전 확인은 매번 받고 기억하지 않는다. 「격리됨」, 「차단됨」을 표시하지 않는다. 셸 실행 요청과 `.cmd`·`.bat` 실행은 거부한다. 에이전트 경로의 바꿈은 사람만 한다.
- **검증.** ACC-6.1 자동 시험으로 확인(각본대로 답하는 상대). 실제 에이전트의 로그인과 MCP 상속은 소유자 확인 필요.
- **근거.** AST-3. [ADR 0022](../adr/0022-carried-over-decisions.md)의 5~7. [quality-rules.md](../architecture/quality-rules.md) 2장. [`hbs_agent.md`](../interfaces/hbs_agent.md). 설명서 [AI 도우미 준비](../manual/README.md#ai-도우미-준비).
- **크레이트.** [`hbs_agent`], [`hbs_view_conversation`], [`hbs_view_settings`], [`hbs_rpc`].

#### FS-AST-3

대화 패널에서 에이전트와 대화하고 턴을 멈춘다.

- **입구.** **보기 → 대화**, 기본 오른쪽 영역의 **대화**(`hbstudio.panel.conversation`). 팔레트 `hbstudio.conversation.attach`, `hbstudio.conversation.close`.
- **규칙과 한계.** 새 대화에서 에이전트를 고르고 대화 중에는 고정이다. 입력란은 `enter` 보내기, `shift-enter` 줄바꿈이고 한글 조합 중 `enter`는 확정만 한다. 정지는 취소를 한 번 보내고 「취소 요청됨」과 「취소됨」을 구분한다. 권한 요청마다 기록에 카드 한 개를 놓는다. 한 테두리 안에 굵은 본문 제목, 흐린 대상 경로 한 줄, 제공자가 선언한 선택지를 둔다. 경로 툴팁에는 경로 전문과 도구 종류·호출 ID가 있다. 첫 선택지가 주 단추다. 「항상」은 이유와 함께 꺼 둔다. 통신의 사실(끝 사유, 고장, 버린 수)은 엔진과 적합성과 같은 `hbs_rpc`의 `said` 낱말로 기록에 보인다: 「연결 종료」 아래 `표준 입력이 닫힘` 같은 끝 사유, 「통신 오류」 아래 `엔진 원문: <동작> · <세부>`나 `버린 메시지 / 형식 위반: m / f`. 세션이 끊긴 이유도 `에이전트 통신 실패 · <원문>`, `에이전트 응답 없음 · <끝 사유>`로 까닭을 싣는다(꾸러미 FU3-KIT). 세션이 닫히거나 끊겨도 그 대화의 행과 카드가 남고 입력과 답 단추만 꺼진다. 닫은 대화는 이번 앱 실행에서 읽기 전용으로 다시 연다(FS-AST-15). 대화의 디스크 보관과 이어 하기는 없다. 다음 요청은 앞 턴의 사본 위에서 일한다.
- **검증.** ACC-6.1 자동 시험으로 확인. 실제 에이전트 왕복은 소유자 확인 필요.
- **근거.** AST-3. 설계 [9장](../design/09-ai.md). [ux.md 8절](ux.md#8-ai-대화와-검토). [`hbs_view_conversation.md`](../interfaces/hbs_view_conversation.md). 설명서 [AI와 대화하기](../manual/README.md#ai와-대화하기).
- **크레이트.** [`hbs_view_conversation`], [`hbs_assist`], [`hbs_agent`].

#### FS-AST-4

문서를 붙이면 에이전트는 사본을 고친다. 벤치 파일은 사람이 명시적으로 붙일 때만 들어가고 주소와 시리얼은 가린다.

- **입구.** 대화의 첨부 고르기(`hbstudio.conversation.attach`). 열린 탭, 열지 않은 파일, step 하나, DUT 프로필, 벤치 파일.
- **규칙과 한계.** 대상은 테스트, 프로젝트 명령, DUT 절차, 시뮬레이션 모델, DUT 프로필, 팩의 기술 파일과 매니페스트(프로그램 파일 아님), 벤치 파일의 장비 항목이다. 사용자 파일에 쓰지 않는다. 사본 폴더는 한 층이라 원래 폴더 구조와 상대 `import`가 보이지 않는다. 대화 이력 위의 첨부 칩에 파일·복사한 턴·기준 판·가린 범위를 표시한다.
- **검증.** ACC-6.1, ACC-6.2 자동 시험으로 확인.
- **근거.** AST-3, AST-8. 설계 [9장](../design/09-ai.md). [`hbs_assist.md`](../interfaces/hbs_assist.md). 설명서 [문서 붙이기](../manual/README.md#문서-붙이기).
- **크레이트.** [`hbs_assist`], [`hbs_agent`], [`hbs_workspace`].

#### FS-AST-5

변경 검토: step 단위로 자르고 조각별로 수락한다. 표시는 계획의 앞뒤 비교에서 낸다.

- **입구.** 가운데 영역의 **검토**(`ctrl-shift-r`, `hbstudio.panel.review`).
- **규칙과 한계.** 열면 첫 조각이, 조각에 답하면 다음 조각이 골라져 있다. 목록 줄은 파일과 줄 범위와 첫 표시를 보인다. [원문 줄로 가기]가 그 파일의 바뀌는 첫 줄로 간다. [모두 거절]과 그 키는 버릴 조각과 새 파일의 수를 든 물음을 거치고, 새 대화의 띄우기 전 확인도 버릴 제안의 수를 말한다(꾸러미 UXR-W3N). `검토: 변경 열기`와 대화 패널의 [변경 검토 열기]는 목록에 포커스를 두어 검토의 키가 곧바로 듣는다. 여는 것은 답하지 않는다(꾸러미 UXR-T2). 검토 머리는 변경 수와 제안 당시의 에이전트·턴을 보이며, 출처를 모르면 `모름(제안 출처 없음)`이다. 관측 약화는 조각 머리에 한 번 표시하고 툴팁에 원문 근거를 모은다. 바뀐 step 하나가 수락 단위 하나이고 step 밖에서는 테스트 머리, setup, teardown, 그룹이 각각 한 단위다. 표시(전원 넣는 동작 증가, 설정값 상승, 관측자 소실·약화, 놓지 않는 자원, unguarded·벤더 동작)는 「모두 수락」에서 빠진다. 시뮬레이션 모델 조각에는 「시뮬레이션 실행이 증명하는 것을 바꾼다」가 붙는다. 풀리지 않은 줄이나 미확정 표식이 든 조각은 고치기 전에는 수락할 수 없다. 기준 판 뒤에 문서가 바뀌면 제안은 「낡음」이다. 거절한 조각은 되돌릴 수 없다. 팩 파일이 바뀌면 다시 허용해야 한다. 수락은 사람만 한다.
- **검증.** ACC-6.1, ACC-6.5, ACC-7.48 자동 시험으로 확인. 실물 화면은 ACC-7.51 소유자 확인 필요.
- **근거.** AST-5, AST-6. 설계 [9장](../design/09-ai.md). [`hbs_view_review.md`](../interfaces/hbs_view_review.md), [`hbs_assist.md`](../interfaces/hbs_assist.md). 설명서 [변경 검토](../manual/README.md#변경-검토).
- **크레이트.** [`hbs_view_review`], [`hbs_assist`], [`hbs_text`], [`hbs_plan`].

#### FS-AST-6

DUT 프로필 제안은 허용 목록 안의 조각만 수락된다.

- **입구.** 변경 검토의 DUT 프로필 조각.
- **규칙과 한계.** 바꿀 수 있는 것은 `[var]`, `features`, 설명 글뿐이다. 한계, 역할과 타입, `feeds`, `switches`, `needs`, 안전 위치와 순서, 영역, 이미지, 허용 목록, 한계 시간을 건드린 조각은 수락되지 않는다. 벤치의 배선 표는 사람이 입력한다.
- **검증.** ACC-6.4 자동 시험으로 확인.
- **근거.** AST-4. 설계 [9장](../design/09-ai.md). [`hbs_bench.md`](../interfaces/hbs_bench.md) 9절.
- **크레이트.** [`hbs_assist`], [`hbs_bench`].

#### FS-AST-7

AI 제안으로 전원 넣는 줄이 늘거나 설정값이 오르면 다음 실행 전에 그 줄들을 한 번 나열해 확인받는다.

- **입구.** 실행 설정 화면의 실행 전 확인 단계.
- **규칙과 한계.** 아직 확인하지 않은 줄은 수락 기록 `reviewed-run-inputs.txt`(로컬 앱 데이터 `hbstudio\`)에 남아 앱을 다시 띄워도 확인을 받는다. 읽지 못한 기록은 빈 것으로 치지 않는다. 설정 11이 켜져도 사람에게 뜬다.
- **검증.** ACC-6.1 자동 시험으로 확인.
- **근거.** AST-9. 설계 [7장](../design/07-engine.md). [quality-rules.md](../architecture/quality-rules.md) 2장 PC 단위 상태. [`hbs_runs.md`](../interfaces/hbs_runs.md). 설명서 [다음 실행 전 확인](../manual/README.md#다음-실행-전-확인).
- **크레이트.** [`hbs_runs`], [`hbs_view_run`], [`hbs_assist`].

#### FS-AST-8

AI 조작 통로: 에이전트가 받는 stdio MCP 서버 `hbs_control_mcp.exe`와 대화마다 앱이 여는 이름 있는 파이프.

- **입구.** 에이전트의 도구 호출. 사람은 대화의 조작 카드로 본다.
- **규칙과 한계.** 파이프는 이 사용자만 열고, 원격을 거부하고, 그 대화의 표(비밀)로 인사하고, 대화가 끝나면 닫힌다. 인사 전의 요청과 모르는 판은 거부한다. 서버는 프로세스를 띄우지 않고 네트워크를 쓰지 않으며 엔진, 장비, 모델, UI에 닿지 않는다(gate의 `reach`와 `api` 규칙). 판단은 앱이 한다. 서버의 고정 글은 영어다. 인자가 `--ticket <절대 경로>` 한 쌍이 아니면 표를 읽거나 파이프에 붙기 전에 stderr에 `Error: <사람이 읽는 까닭>`과 사용법 줄 `Usage: hbs_control_mcp --ticket <absolute path>`를 쓰고 1로 끝난다(검토 BB3-FN의 F10, 꾸러미 BB3-FIX-FN, 판정 J100: 앞에는 `Error: Missing` 같은 Rust `Debug` 꼴이었다. 1은 `control-mcp` 규칙이 `std::process`를 막아 표준 라이브러리가 정한 코드다).
- **검증.** ACC-7.8, ACC-7.9 자동 시험으로 확인. 인자 오류의 글은 `crates/hbs_control_mcp/tests/server/mod.rs`의 `the_server_refuses_other_arguments_in_words`.
- **근거.** AST-16, AST-17. [ADR 0045](../adr/0045-ai-agent-operates-the-app.md). [`hbs_control_mcp.md`](../interfaces/hbs_control_mcp.md) 6·9절.
- **크레이트.** [`hbs_control_mcp`], [`hbs_wire`], [`hbs_assist`].

#### FS-AST-9

사람이 손으로 하는 주요 동작 서른다섯을 AI 에이전트에게 시킬 수 있다. 사람의 명령과 같은 길을 지난다.

- **입구.** 조작 도구. 조회: `get_state`, `list_tests`, `get_diagnostics`, `get_plan`, `get_run`, `list_records`, `get_record`, `list_packs`, `list_profiles`, `list_benches`. 바꿈: `open_folder`, `new_project`, `open_example`, `open_document`, `new_test`, `save_document`, `import_test`, `export_test`, `export_record`, `set_setting`, `choose_dut`, `choose_bench`, `choose_target`. 실행: `start_simulation`, `debug_control`, `set_breakpoint`, `replay_plan`. 벤치: `bench_discover`, `bench_connect`, `bench_preflight`, `start_bench_run`, `bench_close`. 안전 쪽: `stop_run`, `pause_run`, `make_safe`.
- **규칙과 한계.** 조작은 그 명령과 같은 가용성 검사, 같은 가드를 지나고 화면도 똑같이 바뀐다. 쓸 수 없으면 사람에게 보이는 「쓸 수 없음(이유)」를 그대로 돌려준다. 돌려주는 사실은 화면이 보이는 사실이고 벤치 파일의 주소, 시리얼, 신원, 배선은 싣지 않는다(벤치 탐색은 찾은 수만). 프로젝트 상대 경로는 연 핸들의 최종 위치가 프로젝트 안이어야 한다. 문서는 그 핸들에서 읽는다. 연결 이름으로 연 탭의 저장·진단·내보내기는 같은 파일의 현재 편집 내용을 쓴다. 새 문서는 확인한 부모에 연결한다. 실행은 확인한 일반 파일의 최종 이름과 다이제스트를 별도 엔진에 전달하고, 엔진이 읽은 바이트가 일치할 때 시작한다. 실행 요청의 파일은 검사가 준 작업공간의 이름이라 `get_run`의 `file`은 시뮬레이션이든 벤치든 프로젝트 경로이고, 핸들의 최종 이름은 엔진에 넘길 때만 쓴다(`RunChoices::selected_file`, 리뷰 A-F3). AI가 시작한 실행은 사람 대신 저장하지 않는다: 실행이 읽는 입력 문서 어느 것(가져온 파일, 절차 파일 포함)에 저장 안 된 편집이 있으면 `쓸 수 없음(저장 안 된 편집 {자리})`이고, 사람의 시작은 지금처럼 먼저 저장한다(판정 J89의 N1). **글의 자리(판정 J84, J91).** 앱이 지은 글(성공 사실, `unavailable`·`could_not_perform`의 이유, 사실 안의 읽지 못한 항목과 이유, 실행 상태 낱말)은 열린 프로젝트(앱이 연 폴더) 아래의 자리를 그 뿌리에서의 상대 경로로, 그 밖의 자리를 역할 이름 열(`실행 기록`, `임시 파일`, `실행 입력`, `프로젝트 파일`, `프로필 입력`, `DUT 프로필`, `벤치 입력`, `엔진 프로그램`, `엔진 폴더`, `PC 저장소`)으로, 인자로 고른 파일을 받은 인자 그대로 말한다. `export_test`·`export_record`의 성공 사실도 대상을 받은 인자 그대로 싣는다(검토 BB3-FN의 F3 = BB3-UI의 F2, 꾸러미 BB3-FIX-OP: 앞에는 상대 경로로 바뀌지 않는 대상(프로젝트 밖, 또는 대소문자나 `\\?\` 꼴이 뿌리와 다른 안의 경로)을 영어 글 `export destination`으로 채웠다). `엔진 폴더`는 엔진을 띄우는 폴더(작업 폴더) 자신뿐이고, 설치의 다른 파일은 그 글의 다른 역할 이름이다(실행 쪽 `실행 입력`, 벤치 요청 `벤치 입력`. 판정 J96의 7). `open_example`의 실패 글은 받은 폴더 아래에 앱이 만든 자리를 그 폴더에서의 상대 꼴로 말한다(판정 J96의 6). 연 폴더 위에서 찾은 `hbstudio.toml`과 그 곁의 기록은 프로젝트 밖이다. 엔진 `hbs.exe`가 지은 거부와 진단의 글도 앱의 글이다(판정 J91, 꾸러미 FU3-FIX-E): 시작 거부의 글과 세부, 오류 답의 글, 엔진이 보낸 줄이 조작의 글에 실리면 그 안의 절대 경로(그대로 쓴 꼴, `Debug`·JSON의 겹친 역슬래시 꼴, 최종 이름 `\\?\…`)를 찾아 자리로 말한다. 그 실행의 기록 폴더는 `실행 기록`, 이 PC의 저장소는 `PC 저장소`, 설치의 엔진은 `엔진 프로그램`·`엔진 폴더`, 그 밖은 `실행 입력`(벤치 요청의 고장과 사전 점검의 문제 행은 `벤치 입력`)이다. 다이제스트 불일치의 파일도 두 언어 모두 프로젝트 경로로 말한다. 경로의 끝을 가를 수 없으면 뒤 낱말까지 자리 하나로 말한다(경로의 조각을 남기지 않는다). 그래서 프로젝트 밖의 경로 뒤에 쌍점 없이 이어진 실패 낱말은 역할 이름에 묻힐 수 있고, 찾지 않는 꼴(지금 엔진이 짓지 않는 꼴)도 있다(판정 J94, 계약 59 7절). 사람의 화면(실행 패널, 알림, 벤치 패널)은 엔진의 글을 쓴 그대로 보이고, 전송과 기록의 바이트도 그대로다. 그대로 가는 것은 운영체제의 글뿐이고, 제목과 원문 줄과 사용자가 쓴 값 등 프로젝트 내용도 경로처럼 생겼어도 원문 그대로 보낸다(가림은 앱이 지은 글에만, 판정 J68). 팩 자리의 문제는 화면과 달리 자리의 역할과 시스템 원인으로 간다. **경로 거부(판정 J85).** 경계는 연 핸들이 가리키는 최종 위치로 판정하고, 조상 폴더의 재분석 지점 속성만으로는 거부하지 않는다. 최종 위치가 밖이면 `프로젝트 밖의 경로 {path}`, 그 밖의 거부는 `경로를 확인하지 못함 {path}: {까닭}`이고 까닭은 `확인하는 동안 이름이 바뀜`, `경로에 상위 폴더가 없음`(뿌리를 가리킨 경로, 그리고 아직 없는 파일의 폴더가 없는 경로), `경로에 파일 이름이 없음`, `경로의 한 부분이 폴더가 아님`, `경로에 NUL 글자가 있음`(시스템에 묻기 전에 거부)(두 언어) 또는 운영체제의 글이다. Rust `ErrorKind`의 글과 표준 라이브러리·앱이 지은 영어 글은 싣지 않는다: 시스템이 준 오류가 아니면(운영체제의 오류 코드가 없음) 까닭은 `시스템의 글 없음` / `No system text`다(검토 BB3-FN의 F5·F11, 꾸러미 BB3-FIX-OP). 확인한 경로를 쥔 조상 폴더의 핸들은 그 폴더의 이름 바꾸기를 막지 않는다: 지키는 성질은 「확인한 자리에 쓰거나, 아니면 거부한다」이고, 핸들을 쥔 뒤와 승인 뒤 수행 바로 전에 최종 이름을 다시 물어(`확인하는 동안 이름이 바뀜`) 지킨다(판정 J101). **인자 자체의 이유는 승인 전.** 인자 자체로 쓸 수 없는 조작은 승인을 묻지 않고 확인 때(그리고 수행 직전 다시 보기에서) `unavailable`이다: 폴더가 없는 새 파일 경로, 없는 파일의 `open_document`, 없는 원본의 `export_test`(그 문서가 열려 있지 않으면)와 `import_test`(프로젝트 경로는 `프로젝트에 없는 파일`, 절대 경로는 그 읽기의 운영체제 "없음" 글), 이름으로 테스트 파일이 아닌 `import_test` 원본, 이름으로 CSV가 아닌 `export_test` 대상(`.CSV`도), 이미 있는 가져오기 대상(`파일이 이미 있음`), 확인 때 이미 있는 내보내기 대상(`대상이 이미 있음`), NUL 경로. 경로를 확인하는 동안 열린 프로젝트가 바뀌면 `열린 프로젝트가 바뀜`이다(검토 BB3-FN의 F5 = BB3-UI의 F3, 꾸러미 BB3-FIX-OP, 판정 J101). 기록 쪽의 첫 항목이 답의 한도를 넘으면 그 하나를 줄여 표시하고 다음 항목부터 이어 간다. `new_project`는 마법사의 세 칸만 채워 1단계로 열고 사람이 만든다. 표 밖의 이름은 `unknown_tool`이다. 사람만 하는 동작(무장, 수락, 팩 설치와 허용, 허가, 수동 동사, 두 번째 정지 등)에는 도구가 없다.
- **검증.** ACC-7.9, ACC-7.10, ACC-7.16 자동 시험으로 확인. 글의 자리와 저장하지 않는 시작은 `crates/hbstudio/tests/aic_f/places.rs`의 `the_records_above_the_open_folder_are_named_by_their_role`, `the_files_an_operation_names_are_named_by_their_arguments`, `an_operations_run_saves_no_unsaved_input_of_the_person`, 엔진이 쓴 글의 자리는 같은 파일의 `an_engines_load_refusal_names_its_host_locations_by_their_places`(이 PC의 신뢰 기록이 깨져 있어도 시작이 엔진에 가고, 엔진의 적재 거부가 기록 폴더를 `실행 기록`으로 말함), `an_engines_digest_refusal_names_the_file_by_its_project_path`, `crates/hbstudio/tests/aic_f/bench.rs`의 `a_refused_close_names_the_engines_host_locations_by_their_places`, `crates/hbs_engine_client/tests/protocol/places.rs`(찾는 꼴의 단위 시험), 경로 거부의 까닭은 `crates/hbs_files/src/held_path.rs`의 시험과 `crates/hbstudio/src/assembly_operate_paths.rs`의 `a_refused_path_says_why_in_both_languages`, `a_failure_names_the_argument_and_the_systems_text`(`시스템의 글 없음`, NUL). 꾸러미 BB3-FIX-OP의 시험: 성공 사실의 인자 `places.rs`의 `an_exports_target_is_named_by_the_argument_it_was_given`과 `facts.rs`의 `an_export_is_the_records_and_never_over_a_file`, 승인 전의 이유 `places.rs`의 `an_arguments_own_reason_is_said_before_any_approval`, `the_files_an_operation_names_are_named_by_their_arguments`, `assembly_operate_paths.rs`의 `a_path_whose_folder_is_not_there_is_refused_by_the_check`, `paths_checked_in_another_project_are_refused`, `assembly_operate_act.rs`의 `an_imports_and_an_exports_arguments_are_judged_before_the_approval`, `open_example`의 글 `an_examples_failure_names_what_it_made_from_the_given_folder`, `엔진 폴더`의 폭 `crates/hbs_view_run/src/lib.rs`의 `an_engines_locations_are_named_by_their_places_in_an_operations_words`와 `a_location_of_the_engines_words_is_named_by_its_place`, 실행 시작 실패의 자리 `crates/hbs_view_run/tests/run/op_failure.rs`(검토 BB3-UI의 F4). 이유 글이 `ux.md` 3절의 낱말인지는 `crates/hbstudio/tests/fixture/mod.rs`의 `the_operations_reasons_are_ux_3s_words`가 본다. 재분석 지점의 실물(클라우드 자리 표시자, 마운트 지점)로는 확인하지 않았다(속성 값으로만). `확인하는 동안 이름이 바뀜`은 이름 묻는 함수를 바꿔 끼운 단위 시험(`held_path.rs`의 `a_name_that_changes_while_it_is_checked_is_said_so`)으로만 보았고, 실제 폴더 이름 바꾸기나 수행 직전 다시 보기에서 그 거부를 보는 시험은 없다.
- **근거.** AST-10, AST-11, AST-17. [`hbs_control_mcp.md`](../interfaces/hbs_control_mcp.md) 3절, 4.4절, 7절의 「글의 자리」. 설명서 [AI에게 앱 조작 시키기](../manual/README.md#ai에게-앱-조작-시키기)와 [에이전트에게 가는 글](../manual/README.md#에이전트에게-가는-글).
- **크레이트.** [`hbstudio`], [`hbs_wire`], [`hbs_assist`], [`hbs_view_conversation`]. 글의 자리와 경로 검사의 몫은 [`hbs_files`]의 `HeldPath`와 `relative_in`, [`hbs_view_run`]의 조작의 시작, [`hbs_station`]의 엔진 없음의 글과 벤치 고장의 글, 엔진이 쓴 글의 자리는 [`hbs_engine_client`]의 `Places`·`engine_words_with_paths`와 [`hbs_runs`]의 실행 끝의 글이다.

#### FS-AST-10

바꿈·실행·벤치 조작은 대화의 조작 카드에서 사람의 [허용]으로 수행한다. 늘 허용과 설정 11이 있다.

- **입구.** 대화의 조작 카드([허용], [거부]), 늘 허용 목록과 [거두기], 설정 11 「AI 조작을 승인 없이 진행」.
- **규칙과 한계.** 조회와 안전 쪽은 승인 없이 수행한다. 「이 대화에서 늘 허용」은 그 동작 하나를 그 대화 동안 허용하고 목록은 대화에 보이며 사람이 하나씩 거둔다. 설정 11(기본 꺼짐)을 켜면 카드가 기다리지 않고 「승인 없이 진행」으로 남고 기록 머리가 `without_approval`을 적는다. 잘못된 값은 꺼짐이다. 설정 11과 늘 허용은 무장 확인, AI 벤치 실행마다의 확인, 수락과 실행 전 확인, 사람만의 동작을 바꾸지 않는다. 설정 11의 바꿈은 사람만 한다.
- **검증.** ACC-7.10, ACC-7.12 자동 시험으로 확인.
- **근거.** AST-11, AST-13. [`hbs_control_mcp.md`](../interfaces/hbs_control_mcp.md) 4절. 설명서 [조작 카드](../manual/README.md#조작-카드).
- **크레이트.** [`hbs_assist`], [`hbs_view_conversation`], [`hbstudio`], [`hbs_workspace`].

#### FS-AST-11

AI가 시작한 벤치 실행은 실행마다 사람이 확인한다.

- **입구.** `start_bench_run`. 사람은 무장 대화상자나 벤치 실행 확인 창에 답한다.
- **규칙과 한계.** 무장되지 않은 벤치는 무장 대화상자(취소하면 「수행하지 못함(무장 확인 취소)」), 사람이 무장한 세션은 벤치 실행 확인(취소하면 「수행하지 못함(벤치 실행 확인 취소)」)이다. 설정 11이 켜져도 같다. 사람의 확인 전에는 엔진에 시작이 가지 않는다.
- **검증.** ACC-7.11 자동 시험으로 확인(엔진은 재생 상대, 실장비 없음). 실물 창은 소유자 확인 필요.
- **근거.** AST-12. [`hbs_control_mcp.md`](../interfaces/hbs_control_mcp.md) 4.3절. 설명서 [AI가 시작하는 벤치 실행](../manual/README.md#ai가-시작하는-벤치-실행).
- **크레이트.** [`hbstudio`], [`hbs_view_bench`], [`hbs_assist`], [`hbs_runs`].

#### FS-AST-12

한 대화의 조작은 한 번에 하나이고 진행 중인 턴의 것만 받는다.

- **입구.** 대화의 턴 멈추기.
- **규칙과 한계.** 턴을 취소하면 그 턴의 수행하지 않은 조작은 거부된다. 턴 밖의 조작은 「진행 중인 턴 없음」, 앞 조작이 끝나기 전의 둘째 요청은 「거부됨(앞 조작이 끝나지 않음)」이다. 이미 시작한 실행은 사람도 AI도 정지할 수 있다.
- **검증.** ACC-7.13 자동 시험으로 확인.
- **근거.** AST-14. [`hbs_control_mcp.md`](../interfaces/hbs_control_mcp.md) 5절. 설명서 [턴과 차례](../manual/README.md#턴과-차례).
- **크레이트.** [`hbs_assist`], [`hbs_control_mcp`], [`hbstudio`].

#### FS-AST-13

AI가 시작한 실행은 기록 머리의 시작한 쪽(`started_by`)으로 구별된다.

- **입구.** 결과 패널의 「시작 · AI 에이전트 · {이름} · {승인}」 줄, `hbs export`의 표준 오류 줄.
- **규칙과 한계.** 시작한 쪽이 없는 기록을 사람이나 명령줄로 짓지 않는다. 엔진 제어의 `run.start`에 `requested_by`가 실린다. 실행 중에 AI가 시킨 정지와 디버그 조작, 벤치 실행 확인의 답은 기록에 없다. 명령줄 `hbs run`의 결과 줄과 내보낸 문서에는 시작한 쪽이 없다.
- **검증.** ACC-7.14 자동 시험으로 확인. 실제 에이전트와의 왕복은 소유자 확인 필요.
- **근거.** AST-15. [`hbs_record.md`](../interfaces/hbs_record.md) 「시작한 쪽」. [`hbs_control_mcp.md`](../interfaces/hbs_control_mcp.md) 8절. 설명서 [기록에 남는 시작한 쪽](../manual/README.md#기록에-남는-시작한-쪽).
- **크레이트.** [`hbs_record`], [`hbs_wire`], [`hbs_cli`], [`hbs_runs`], [`hbs_view_results`].

#### FS-AST-14

AI가 시작하는 실행은 사람이 수락했거나 쓴 내용의 파일로만 돈다.

- **입구.** 경로를 받는 조작(`open_folder`, `import_test`, `export_test`, `export_record`, `start_simulation` 등).
- **규칙과 한계.** 대화 폴더(편집 사본, 가린 지식, 조작 표의 자리) 안의 경로를 받지 않는다. AI의 가져오기는 파일을 쓰지 않고 검토의 새 파일 제안이고, 수락 전의 그 경로 실행은 「프로젝트에 없는 파일」이다. 폴더 열기는 최근 폴더만 받는다. 프로젝트 경로는 프로젝트 밖으로 나가지 않는다(절대, `..`, 링크). AI의 내보내기는 덮어쓰지 않는다: 대상이 확인 때 이미 있으면 승인을 묻지 않고 「쓸 수 없음(대상이 이미 있음 {경로})」이고, 확인 뒤 생긴 대상은 쓰기가 덮지 않고 「수행하지 못함(대상이 이미 있음 {경로})」이다(판정 J101, 꾸러미 BB3-FIX-OP. 앞에는 확인 때 있어도 승인 뒤 「수행하지 못함」이었다). 가져오기의 대상은 확인 때부터 앱이 쥐고, 카드가 어떻게 끝나든(거부, 철회, 턴의 끝, 수행 실패) 그 제안의 행이 검토에 없으면 놓는다(검토 BB3-FN의 F4). 팩 설치에 도구가 없다.
- **검증.** ACC-7.15 자동 시험으로 확인(연결점은 디렉터리 링크로 대신해 시험). 가져오기 대상을 놓는 것은 `crates/hbstudio/tests/aic_f/places.rs`의 `an_import_lets_go_of_its_target_however_its_card_ends`가 기능 `fixtures`의 `Assembly::held_import_targets`로 본다(쥔 핸들이 폴더 이름 바꾸기를 막지 않아 바깥에서는 보이지 않는다). 에이전트가 ACP 권한 밖에 쓰지 않는다는 것은 미검증이다.
- **근거.** AST-18. [`hbs_control_mcp.md`](../interfaces/hbs_control_mcp.md) 4.4절. 설명서 [사람이 수락했거나 쓴 내용으로만](../manual/README.md#사람이-수락했거나-쓴-내용으로만).
- **크레이트.** [`hbstudio`], [`hbs_assist`], [`hbs_workspace`].

#### FS-AST-15

기다리는 카드로 가고, 이번 앱 실행에서 닫은 대화를 읽는다.

- **입구.** 팔레트 `hbstudio.conversation.go_to_waiting_card`(`대화: 기다리는 카드로 가기`)와 상태 표시줄의 신호, 팔레트 `hbstudio.conversation.open_closed`(`대화: 닫은 대화 열기`)와 대화의 더 보기. 기본 키는 없다.
- **규칙과 한계.** 기다리는 카드로 가기는 대화 패널을 보이고 가장 오래 기다린 카드의 거부 쪽 단추에 포커스를 둘 뿐 답하지 않는다. 닫은 대화는 화면이 그렸던 글의 사본이라 가린 값은 가린 채이고, 입력, 답 단추, 이어 하기가 없다. 메모리에 여덟까지이고 넘치면 오래된 것을 버리고 그 수를 말한다. 디스크에 쓰지 않고 다시 띄운 앱에는 없다. AI 조작의 승인 단위는 그대로다.
- **검증.** ACC-7.49 자동 시험으로 확인(가짜 에이전트). 실물 화면은 ACC-7.51 소유자 확인 필요. 실제 에이전트로는 확인하지 않았다.
- **근거.** AST-20. [ADR 0072](../adr/0072-ui-review-wave-3.md)의 결정 3. [ux.md 8.2절](ux.md#82-검토와-대화의-흐름-요구-계약-변경-uxr-c4). [`hbs_view_conversation.md`](../interfaces/hbs_view_conversation.md). 설명서 [닫은 대화 읽기](../manual/README.md#닫은-대화-읽기).
- **크레이트.** [`hbs_view_conversation`], [`hbs_assist`], [`hbstudio`].

### 1.14 UI와 Zed 준수 (UI)

요구: [1.14절](requirements.md#114-ui와-zed-준수-ui).

#### FS-UI-1

주 창은 제목 표시줄, 영역 다섯(왼쪽, 가운데, 오른쪽, 아래, 보조), 상태 표시줄이다. 배치를 저장하고 되살린다.

- **입구.** **보기** 메뉴의 패널 이름과 팔레트의 영역 열고 닫기, 상태 표시줄의 패널 아이콘, `ctrl-alt-right`·`ctrl-alt-left`(영역 사이 포커스), `ctrl-b`·`ctrl-j`·`ctrl-alt-b`(왼쪽·아래·오른쪽 영역). 패널 옮기기와 최대화는 [FS-UI-11](#fs-ui-11)이다.
- **규칙과 한계.** 가운데에는 문서·고정 화면의 탭을 두고, 다른 영역은 패널 종류·대상 이름·도구를 한 줄에 두고 더 보기에서 패널을 닫는다(3.4절). 저장한 배치가 없으면 왼쪽(프로젝트)만 열려 있다. 오른쪽을 열면 명령, 아래를 열면 실행·디버그다. 사라진 저장 패널은 그 영역의 첫 등록 패널로 복원한다. 아이콘을 다시 누르면 해당 영역이 접힌다. 대화의 기본 자리는 오른쪽이고 보조는 기본으로 닫혀 있다. 되살리지 못하면 기본 배치로 그리고 「배치 복원 오류: {원인} · 기본 배치」를 보인다. 창이 배치에 비해 너무 작으면 「창이 너무 작음」이다. 앞 판이 저장한 배치에서 대화나 검토를 옛 자리에 두었으면 그 자리에서 열고 말없이 옮기지 않는다. 사용자 지정 pane 분할은 없다. 폴더를 열지 않은 채 닫으면 선택을 기억하지 않는다.
- **검증.** ACC-2.7 자동 시험으로 확인.
- **근거.** UI-1, UI-7. [ux.md 1절](ux.md#1-화면-배치). [`hbs_shell.md`](../interfaces/hbs_shell.md), [`hbstudio.md`](../interfaces/hbstudio.md). 설명서 [화면 둘러보기](../manual/README.md#화면-둘러보기).
- **크레이트.** [`hbs_shell`], [`hbstudio`], [`hbs_workspace`].

#### FS-UI-2

제목 표시줄과 앱 메뉴, 창 닫기의 확인.

- **입구.** hb 표식 옆의 **파일 · 편집 · 보기 · 실행 · 디버그 · 벤치 · 도움말**, `ctrl-alt-m`(메뉴 열고 닫기), 「창: 닫기」(`hbstudio.window.close`).
- **규칙과 한계.** 창의 닫기 단추, 메뉴의 「종료」, 「창: 닫기」가 같은 차례를 밟는다: 벤치가 연결되어 있으면 [안전 상태로 만들고 닫기]를 묻고, 저장 안 된 탭이 있으면 [모두 저장] / [저장 안 함] / [취소]를 묻는다. 확인 창의 첫 포커스는 취소다. 닫을 때 열린 AI 대화를 닫고 화면 상태를 저장한다. 각 항목의 오른쪽에 실행 가능한 명령의 키 또는 꺼진 이유를 표시한다. 최근 폴더와 기록 내보내기에는 하위 메뉴가 있다. 도움말의 「설명서」는 앱 폴더의 `manual\README.md`를 열고, 없으면 이유를 말한다. 도움말의 키 목록은 등록된 단축키를, 정보 창은 앱 정보를 표시한다.
- **검증.** ACC-4.1 자동 시험으로 확인(닫기 확인). 메뉴 그룹·명령 연결과 단축키는 `crates/hbstudio/tests/fixture/mod.rs`와 `crates/hbs_ui/src/menu.rs`의 시험에서 확인한다.
- **근거.** UI-3. [`hbs_shell.md`](../interfaces/hbs_shell.md). 설명서 [제목 표시줄과 메뉴](../manual/README.md#제목-표시줄과-메뉴).
- **크레이트.** [`hbs_shell`], [`hbstudio`].

#### FS-UI-3

상태 표시줄에 안전 상태로, 패널 아이콘, 심각도별 진단 수, 활성 문서의 저장 상태·줄과 열, 설정·메시지, 벤치 상태, DUT·벤치·대상을 표시한다.

- **입구.** 상태 표시줄의 항목(`hbstudio.status.document`, `hbstudio.status.settings`, `hbstudio.status.message`)과 단추.
- **규칙과 한계.** 활성 문서 항목은 글자를 치면 「저장 안 됨」, 저장하는 동안 「저장 중」, 저장이 끝나면 비고, 실패한 저장은 「저장 안 됨」과 원인으로 남는다. 문서 탭이 활성이 아니면 비어 있다. 「안전 상태로」는 보일 때 첫 자리다(FS-ENG-7). 진단과 문서 위치는 값이 있을 때만 표시한다. 활성 문서의 검사 사실은 한 묶음이다(문서 묶음): 진단 수, 검사 상태, 팩 상태, 중단점 알림, 계획 재생이나 기록 걷기의 자리. 줄과 열을 누르면 줄로 가기가 열린다. 문제·경고는 0도, 풀리지 않음·힌트는 하나 이상일 때 표시한다. 상태 표시줄의 상태는 바탕 없는 보조 크기의 글이다. 좁은 창에서 줄을 가로로 움직여도 안전 단추는 제자리에 남는다.
- **검증.** ACC-2.12 자동 시험으로 확인(아이콘이 실제로 그려지는 것은 ACC-2.9 소유자 확인 필요).
- **근거.** UI-13, UI-2, DUT-6. [ADR 0025](../adr/0025-stage-1-screen-decisions.md). [`hbstudio.md`](../interfaces/hbstudio.md). 설명서 [상태 표시줄](../manual/README.md#상태-표시줄).
- **크레이트.** [`hbstudio`], [`hbs_shell`], [`hbs_workspace`].

#### FS-UI-4

상태 낱말은 고정 어휘이고 아이콘과 글자로 보인다.

- **입구.** 모든 화면의 라벨.
- **규칙과 한계.** 낱말은 [ux.md 3절](ux.md#3-상태-낱말)의 두 언어 표뿐이다. 모르는 철자는 「이 버전이 모르는 값 {값}」으로 원문과 함께 보인다. 기록 철자는 번역하지 않는다. 탭 띠의 「저장 안 됨」은 이름 붙은 예외다.
- **검증.** ACC-2.12, ACC-7.5 자동 시험으로 확인.
- **근거.** UI-2, PRD-5. 설계 [10장](../design/10-ui.md). [glossary.md](glossary.md). 설명서 [상태 낱말](../manual/README.md#상태-낱말).
- **크레이트.** [`hbs_schema`], [`hbs_ui`], 모든 뷰 크레이트.

#### FS-UI-5

환영 탭은 제품 이름과 설명, 「시작」의 예제 열기·새 프로젝트·내 벤치 설정·폴더 열기, 최근 폴더의 이름과 경로를 표시한다.

- **입구.** 가운데 영역의 **환영**(`hbstudio.panel.welcome`). 닫을 수 없다.
- **규칙과 한계.** 예제는 고른 폴더 아래 새 폴더에 제품의 예제 바이트(`templates/welcome/`)를 쓰고 연다. 있는 폴더에는 쓰지 않는다. 예제는 장비도 벤치 파일도 없이 돌고 끝까지 시뮬레이션으로 표시된다. 제목 아래에서 화면 언어를 고른다. 예제를 열면 「다음 단계」 안내(실행, 결과 보기, 디버그)가 선다. 지금 쓸 수 없으면 예제, 벤치 설정, 새 프로젝트 단추가 이유와 함께 꺼진다.
- **검증.** ACC-4.2 자동 시험으로 확인.
- **근거.** UI-9. 설계 [10장](../design/10-ui.md). [`hbs_view_welcome.md`](../interfaces/hbs_view_welcome.md). 설명서 [환영 탭](../manual/README.md#환영-탭).
- **크레이트.** [`hbs_view_welcome`], [`hbs_workspace`], [`hbstudio`].

#### FS-UI-6

새 프로젝트 마법사가 장비 없이 시뮬레이션으로 시작하는 프로젝트를 짓는다.

- **입구.** 환영 탭의 「새 프로젝트」, 팔레트 `hbstudio.project.new_project`.
- **규칙과 한계.** 차례는 폴더와 프로젝트 이름 → DUT 프로필 이름 → 역할 → 한계 → 확인과 쓰기다. 벤치가 연결되었거나 끝나지 않은 실행이 있으면 「쓸 수 없음(벤치 연결 또는 실행 중)」이다. AI는 앞의 세 칸만 채워 연다(FS-AST-9).
- **검증.** ACC-7.16 자동 시험으로 확인(AI 몫). 사람의 흐름은 수용 항목 없음. 시험: `crates/hbstudio/tests/fx_newprj/`, `crates/hbs_workspace/tests/new_project/`.
- **근거.** DUT-5, AST-11. [`hbs_view_dut.md`](../interfaces/hbs_view_dut.md). 설명서 [새 프로젝트](../manual/README.md#새-프로젝트).
- **크레이트.** [`hbs_view_dut`], [`hbs_workspace`], [`hbstudio`].

#### FS-UI-7

설정 창은 앱과 에이전트 경로와 AI 조작의 승인만 다룬다.

- **입구.** `ctrl-,`, 팔레트 `shell.settings.open`, 설정 파일을 문서로 열기(`hbstudio.settings.open_file`).
- **규칙과 한계.** 설정은 3.3절의 열한 개다. 모양 범주의 테마와 단추 입체감은 나뉜 고르기다. 장비, 팩, DUT는 설정이 아니라 프로젝트 문서다. 바꾸면 바로 반영되고 바로 저장된다. 깨진 파일, 잘못된 값, 모르는 키는 원문과 이유를 보이고 고치기 전에는 파일을 덮어쓰지 않는다. 모르는 뿌리 키는 지우지 않고 「이 버전이 모르는 설정」으로 보인다. 설정 창은 둘째 창이다.
- **검증.** 수용 항목 없음. 시험: `crates/hbs_view_settings/tests/settings/mod.rs`, `crates/hbs_workspace/tests/settings/`.
- **근거.** UI-8. [quality-rules.md](../architecture/quality-rules.md) 2장. [ux.md 11절](ux.md#11-설정-화면). [`hbs_view_settings.md`](../interfaces/hbs_view_settings.md). 설명서 [설정 창](../manual/README.md#설정-창).
- **크레이트.** [`hbs_view_settings`], [`hbs_workspace`], [`hbstudio`].

#### FS-UI-8

화면과 `hbs.exe`가 사람에게 보이는 글은 영어와 한국어 두 벌이고 기본은 영어다.

- **입구.** 설정 창 「모양」의 `language`(`en`/`ko`). 명령줄 `--lang en|ko`.
- **규칙과 한계.** 화면은 바로 바뀐다(두 창과 겹침 층 포함). 상태 낱말은 두 언어 모두 고정 어휘다. 기록, 전송, 파일, 내보낸 바이트의 철자는 언어와 상관없다. 제품 코드가 지은 글은 어느 크레이트의 것이든 두 언어의 짝이다. 운영체제, 장비, 해석기, 팩, 에이전트가 보낸 산문은 받은 그대로이고 앞에 `운영체제 원문:` 같은 원문 표지가 붙는다. 이름 붙은 한계: 엔진·전송·rpc·링크가 지은 산문은 아직 영어 한 벌이고 `엔진 원문:` 뒤에 보인다(ACC-7.29).
- **검증.** ACC-7.5, ACC-7.23~ACC-7.28 자동 시험으로 확인. ACC-7.29 미확인. 실물 화면은 소유자 확인 필요.
- **근거.** UI-14, PRD-9. [ADR 0037](../adr/0037-ui-language-and-typing-free-authoring.md). 설명서 [처음 띄우기와 화면 언어](../manual/README.md#처음-띄우기와-화면-언어), [명령줄의 언어](../manual/README.md#명령줄의-언어).
- **크레이트.** [`hbs_schema`], [`hbs_ui`], [`hbs_cli`], [`hbs_workspace`], 모든 뷰 크레이트.

#### FS-UI-9

모든 컨트롤을 키보드로 조작하고 포커스가 보이며 한글 IME가 모든 입력에서 동작한다.

- **입구.** 목록과 트리의 키, 확인 창의 `tab`·`escape`, 겹침 층.
- **규칙과 한계.** 겹침 층이 떠 있는 동안 셸의 키는 동작하지 않는다. 예외는 앱이 받는 `ctrl-shift-f12`, 그리고 떠 있는 자기 층을 닫는 팔레트 키(`ctrl-shift-p`, `f1`)와 `ctrl-p`다. 확인 창의 첫 포커스는 취소다.
- **검증.** ACC-1.7 자동 시험으로 확인(IME 사례). 실제 IME는 소유자 확인 필요(ACC-7.2의 단서).
- **근거.** UI-10. [ux.md 4.5절](ux.md#45-ime-출발점), [7.1절](ux.md#71-키-요구). 설명서 [단축키](../manual/README.md#단축키).
- **크레이트.** [`hbs_ui`], [`hbs_shell`].

#### FS-UI-10

앱은 제목 표시줄, 패널, 편집기, 떠 있는 면에 공용 테마와 키트를 쓴다. 프로젝트의 Tests는 현재 문서·캐럿의 테스트를 고르고, Outline의 접힌 블록에서도 원래 선언으로 이동한다. 편집기 한 줄에 빵부스러기·진단 수·팩 상태·보기 고르기·실행을 배치한다. 좁은 폭에서는 팩 이름부터 줄인다. 경로 마디는 앞 글자와 말줄임표, 현재 범위는 표시 공간을 남긴다. 최소 너비의 경로·범위(범위가 있으면 5.1 rem, 경로만이면 3.6 rem)와 진단 수가 팩 항목 옆 한 줄에 들지 않으면 진단 수가 경로 아래 줄 오른쪽으로 내려간다. 범위가 있든 없든 같고, 진단 수의 아이콘과 숫자는 잘리지 않고 팩 항목과 겹치지 않는다(판정 J86, 꾸러미 FU3-FIX-B). 도구 줄이 최소 경로·범위와 팩 항목의 최소 너비의 합보다 좁으면(+4 영어에서 404 DIP) 줄의 앞부터 가려진다: 경로가 먼저, 더 좁으면 진단 수의 왼쪽도 가려진다. 팩 상태는 온전히 보이며 아이콘 툴팁에서 팩의 전체 이름을 읽는다. 최신 분석에 별도의 Current 띠를 더하지 않는다. UI 글꼴은 IBM Plex Sans KR, 목록·트리·표의 일반 행은 UI 본문 단계, 메모·개수·키·줄 위치는 보조 단계다. 편집기·코드 칸·비교 줄·CSV 원문과 값 등 코드·값 표시는 내용 글꼴 D2Coding을 쓴다. 키트 라벨의 줄 상자는 1.4 em이고(쌓은 두 줄은 1.25 em) 글리프의 먹이 상자 안에 든다(꾸러미 FU3-KIT). 트리의 펼침표와 행 아이콘은 0.85 rem이고 1 rem 칸 가운데에 놓인다. 흐린 색(`icon.muted`)은 펼침표뿐이고, 행 아이콘의 색은 원천이 행마다 주는 색(`TreeSource::row_icon_color`, 주지 않으면 `icon`)이다. 펼칠 행이 없는 평평한 목록(결과 이력)은 펼침 칸을 두지 않는다(꾸러미 FU3-UI). 창과 컨트롤은 각진 모서리를 쓰며 토글 스위치의 바탕과 손잡이는 둥글다.

- **입구.** 모든 화면. 개발 전용 견본 창 `crates/hbs_ui/examples/gallery/`. 개발용 조립 장면 창은 `crates/hbstudio/examples/uix/`에 있다.
- **규칙과 한계.** 기계 검사(테마 토큰, 라벨의 아이콘과 글자, 키)와 gpui 단계마다의 소유자 화면 확인표로 확인한다. 모서리는 [ADR 0046](../adr/0046-square-corners.md)이 정한다. 예외는 토글의 스위치(바탕과 손잡이)이고 모서리가 조금 둥글다: 바탕 0.25 rem, 손잡이 0.125 rem이고 UI 글꼴 크기를 따른다([ADR 0050](../adr/0050-rounded-toggle-switch.md)). 두 반경은 키트에서 스위치를 그리는 한 자리(`hbs_ui`의 `toggle.rs`)의 비공개 상수이고, 토글과 트리 행의 스위치가 그것을 쓴다. 창의 바깥 모서리도 각지다(main `076b1d2`, [ADR 0049](../adr/0049-square-window-corners.md)): 그 모서리는 Windows 11의 창 관리자(DWM)가 그리므로, 앱이 여는 모든 창(주 창, 설정 창)이 창을 여는 한 곳 `app_window::open`(`hbstudio`)에서 DWM 속성 "둥글게 하지 않음"을 받는다. 바꾸는 것은 모서리뿐이고, 그 호출이 거절되거나 속성을 모르는 OS(Windows 10)에서도 창은 그대로 열린다. 내용이 넘치는 영역은 넘친 방향에 키트의 공용 스크롤 막대를 보인다([ux.md 4절](ux.md#4-테스트-편집기), 판정 J57). 검토 BB3-UI의 F1로 막대를 더한 곳(꾸러미 BB3-FIX-UI, BB3-FIX-REST): 변경 검토의 바뀐 줄 목록(세로와 가로)과 상세, 벤치 패널과 벤치 설정의 본문, 모니터의 상세와 관측 목록, CSV 상세, 환영 쪽, 새 프로젝트 마법사의 단계, 상태 표시줄(가로), 팔레트·고르기 목록, 콤보 상자의 후보, 편집기의 완성 메뉴, 단계 보기의 레인 칸과 역할 목록, 설정의 모르는 키 목록, 실행 패널의 출력 탭과 실행 전 확인의 줄 목록. 다이어그램 범례는 높이 제한 없는 줄 바꿈 행이라 넘치지 않고 둘레의 정보 영역이 막대와 함께 넘긴다.
- **검증.** 넘치는 영역의 막대는 창 없는 시험이 치수로 본다(예: `crates/hbs_view_review/src/tests.rs`의 `overflowing_fragment_lines_and_a_low_detail_show_the_kit_bars`, `crates/hbs_view_run/tests/run/uxr_w3l.rs`의 `every_kept_line_is_in_the_list_and_only_those_in_view_are_drawn`, `crates/hbs_view_run/tests/run/fx_ui2.rs`의 `accepted_lines_taller_than_their_box_show_the_kit_bar`. 목록은 [코드 지도](../architecture/code-map/app.md)의 각 크레이트 절). 실제 막대의 모양은 소유자 확인 필요. 소유자 확인표: ACC-2.9, ACC-3.14, ACC-4.5, ACC-5.6, ACC-6.6 소유자 확인 필요. 모서리는 수용 항목 없음. 시험: `crates/hbs_ui/tests/corners/mod.rs`, `crates/hbstudio/tests/ui_corner/`. 토글 스위치의 반경은 `crates/hbs_ui/tests/toggle/mod.rs`(네 상태, UI 글꼴 셋)와 `crates/hbs_ui/tests/tree/switches.rs`가 보고, 실물의 모양은 소유자 확인 필요. 창의 바깥 모서리도 수용 항목 없음. 시험: `crates/hbstudio/tests/win_corner/mod.rs`(창을 여는 자리가 하나), `crates/hbstudio/src/app_window.rs`의 단위 시험(준 속성과 값). 창 없는 시험에는 Win32 창이 없어 실물 창의 모서리는 소유자 확인 필요(J16, [이어받기 안내](../process/handover.md#31-소유자-확인화면-실제-프로그램) 3.1절).
- **근거.** UI-1, UI-11, UI-12, D5. [ux.md 2절](ux.md#2-화면과-zed-본보기), [9절](ux.md#9-스타일-기준), [12절](ux.md#12-기계-검사와-소유자-확인). [zed-reference.md](zed-reference.md). [`hbstudio.md`](../interfaces/hbstudio.md#창의-바깥-모서리-꾸러미-win-corner-adr-0049)의 「창의 바깥 모서리」.
- **크레이트.** [`hbs_ui`], [`hbs_shell`], [`hbstudio`].

#### FS-UI-11

작업대: 패널을 옮기고 영역을 최대화하고, 자리와 폭과 캐럿을 되살린다.

- **입구.** 패널 머리 더 보기의 「왼쪽/오른쪽/아래로 옮기기」, 팔레트 `hbstudio.panel.move_left`·`move_right`·`move_bottom`, `shift-escape`(영역 최대화 켜고 끄기). 결과의 이력 열과 실행·디버그 요약 열의 경계 끌기.
- **규칙과 한계.** 왼쪽·오른쪽·아래의 패널만 옮긴다. 「안전 상태로」와 상태 표시줄은 옮기지 않고 최대화에서도 남는다. 최대화는 저장하지 않는다. 패널의 자리, 열 폭, 열린 문서마다의 캐럿과 스크롤, 탐색의 펼침, 중단점은 UI 상태 파일(판 3)에 남고 다시 띄울 때 되살린다. 자리가 글에 없으면 문서의 처음이다. 저장 안 된 글은 되살리지 않는다. 앞 판의 UI 상태 파일은 읽지 않고 `ui-state.rejected-<n>.json`으로 옮긴 뒤 알린다. 끌어 놓기와 pane 분할은 없다.
- **검증.** ACC-7.37 자동 시험으로 확인. 실물 화면은 ACC-7.39 소유자 확인 필요.
- **근거.** UI-3, UI-26. [ADR 0071](../adr/0071-ui-review-wave-2.md)의 결정 5. [ux.md 1절](ux.md#1-화면-배치). [`hbs_shell.md`](../interfaces/hbs_shell.md), [`hbs_workspace.md`](../interfaces/hbs_workspace.md). 설명서 [패널 옮기기와 최대화](../manual/README.md#패널-옮기기와-최대화).
- **크레이트.** [`hbs_shell`], [`hbs_workspace`], [`hbs_ui`], [`hbstudio`].

#### FS-UI-12

꺼진 이유에서 다음 동작으로, 알림 목록, 기다림의 신호와 작업 표시줄 깜박임.

- **입구.** 이유가 보이는 자리의 다음 동작 단추, 상태 표시줄의 메시지 항목과 팔레트 `hbstudio.view.notices`(알림 목록), 상태 표시줄의 신호 항목.
- **규칙과 한계.** 다음 동작은 고르는 창이나 패널을 열 뿐 대신 고르지 않는다. 알림 목록은 지닌 알림을 전문으로 읽고 복사한다. 신호는 무장 유휴 한계, 벤치 일시 정지의 한계, 사람의 답을 기다림을 어느 패널에서나 보이고 누르면 그 패널로 간다. 답하지 않는다. 주 창이 활성이 아닐 때 실행이 끝나거나 사람의 답을 기다리기 시작하면 작업 표시줄이 깜박이고 창이 활성이 되면 멈춘다. 소리, 토스트, 설정은 없다. 꺼진 명령의 키를 누르면 이유 한 줄을 알린다.
- **검증.** 수용 항목 없음(꺼진 명령의 키는 ACC-7.38). 시험: `crates/hbstudio/tests/flow/`. 실제 깜박임은 ACC-7.39 소유자 확인 필요.
- **근거.** [ADR 0070](../adr/0070-ui-review-owner-answers-and-language-rule.md)의 A.3. [ux.md 1절](ux.md#1-화면-배치), [8.1절](ux.md#81-화면-요소). [`hbstudio.md`](../interfaces/hbstudio.md)의 「꾸러미 UXR-FLOW」. 설명서 [문서 설정 메시지 항목](../manual/README.md#문서-설정-메시지-항목).
- **크레이트.** [`hbstudio`], [`hbs_shell`].

### 1.15 비기능 (QLT)

요구: [1.15절](requirements.md#115-비기능-qlt).

#### FS-QLT-1

gate가 형식, 계층, 이름과 전송 필드의 훑기, 의존성, clippy, 시험을 기계로 검사한다.

- **입구.** `tools/gate.ps1 -Mode core|full`, 자체 시험 `tools/test-gate.ps1`.
- **규칙과 한계.** 계층과 의존 규칙 DR-1~DR-8은 `tools/policy/layers.json`으로 본다. 의존성은 대장의 것뿐이고 tokio는 없다. private 값의 꼴(사용자 경로)도 훑는다. `links` 단계가 Markdown 링크와 앵커를 본다(꾸러미 FU-TOOL). `layers` 단계는 앱 실행 폴더의 배치가 코드가 찾는 자리와 같은지, 두 스크립트의 고지문 목록이 정책 `appFolder.notices`와 같고 제품 소스가 컴파일 때 읽는 파일마다 고지문이 있는지(꾸러미 FU3-TOOL), 트리의 `third-party/`가 실행 파일이 링크하는 외부 패키지와 그 라이선스 본문과 같은지(꾸러미 FU3-LIC)도 본다. 단계 `vendor`(`links` 다음, `layers` 앞, 모든 모드)는 외부 패키지의 소스 `vendor/`와 `.cargo/config.toml`을 `Cargo.lock`과 견준다: 패키지 폴더의 집합, 폴더마다 `.cargo-checksum.json`의 꼴과 lock의 체크섬, 파일마다의 SHA-256과 목록 밖 파일, 설정의 글, 그리고 `cargo metadata --offline`과 `cargo tree`로 빌드가 컴파일하는 패키지는 소스를, 나머지는 매니페스트와 빈 대역 파일만 담았는지(꾸러미 VENDOR, 판정 J98, [ADR 0055](../adr/0055-vendored-dependencies.md)). 줄 `[gate] Vendored sources: …`가 그 수를 말한다. 다른 트리 검사(형식, 링크, `layers`의 파일 검사, 훑기, 컴파일된 파일 검사)는 `vendor/`를 건너뛴다. 이 단계가 못 보는 것: 파일과 `.cargo-checksum.json`의 그 줄을 함께 바꾸면 통과한다(오프라인으로는 crates.io의 압축본이나 git 커밋과 견줄 수 없다). 범위 파일에서 `vendor/`는 폴더 단위로 보호되어 `path vendor/**` 그 자체로만 허락된다. 마지막 줄은 `[gate] PASS (...)`나 `[gate] FAIL [<단계>]: <이유>`다.
- **검증.** ACC-0.1, ACC-0.3 자동 시험으로 확인. `vendor` 단계는 수용 항목 없음. 자체 시험(`tools/test-gate.ps1`)의 `vendor-*`, `vendor-shape-*`, `vendor-stage-*`(예: `vendor-stage-one-byte-changed`, `vendor-stage-package-missing`), `paths-vendor-needs-its-own-entry`.
- **근거.** QLT-2, QLT-3, QLT-7. [overview.md](../architecture/overview.md), [dependencies.md](../architecture/dependencies.md). [`tools/README.md`](../../tools/README.md).
- **크레이트.** 없음(`tools/`).

#### FS-QLT-2

빌드는 토큰 스크립트로만 돌리고 디스크 예산을 지킨다.

- **입구.** `tools/cargo.ps1`(PowerShell), `tools/cargo.cmd`(cmd.exe).
- **규칙과 한계.** 모든 worktree에 빌드 자리가 둘, 작업 수는 4다. 드라이브 여유가 30 GB 아래면 거부한다. 산출물은 worktree의 `target\` 아래다. 앱 실행 폴더는 `ops\build-app.ps1`·`ops\build-app.cmd`가 같은 입구로 release를 지어 `target\app\`에 꾸린다(인자 `dev`면 dev 프로필로 짓고 `DEV-BUILD.txt`를 더한다, 꾸러미 ONB-2): 제품 실행 파일 여섯, `packs\`(제품 팩 calc의 폴더에 그 프로그램 `bin\hbs-cmd-calc.exe`, [FS-CMD-4](#fs-cmd-4)), `templates\`(디버거 팩 템플릿 둘의 폴더에 그 드라이버, [FS-TYP-13](#fs-typ-13)), 그리고 라이선스와 고지문 `notices\`(저장소의 라이선스, 실은 글꼴·아이콘·색·GPUI 코드의 고지문, 링크되는 외부 패키지의 목록과 라이선스 본문 `notices\third-party\`). 그 외부 패키지 목록은 `tools\third-party.ps1`이 `Cargo.lock`에서 오프라인으로 다시 쓴다([실행 구조](../architecture/runtime.md#63-소스-빌드에서-실행-폴더로) 6.3절). `third-party\`에 쓸 이름과 대소문자만 다른 파일이나 폴더(폴더 자신 포함)가 있으면 그 스크립트는 아무것도 바꾸지 않고 두 이름을 말하며 1로 끝난다(Windows는 두 이름을 하나로 연다. 검토 BB3-FN의 F17, 꾸러미 BB3-FIX-TOOL). `build-app`의 두 입구는 인자를 받지 않거나 소문자 `dev` 하나만 받고, 다른 인자와 빈 인자(`""`)는 2로 거부한다(검토 BB3-FN의 F19, 꾸러미 ONB-2). 외부 패키지의 소스는 저장소의 `vendor\`에 있고, `.cargo\config.toml`이 crates.io와 `Cargo.lock`의 git 출처를 모두 그곳으로 바꿔 쥐고 `[net] offline = true`로 돈다. 그래서 두 입구, gate, 앱 실행 폴더의 빌드와 시험에 네트워크가 필요 없고, `vendor\`에 없는 패키지는 cargo의 오류로 실패하며 내려받지 않는다(판정 J98, [ADR 0055](../adr/0055-vendored-dependencies.md)). 툴체인, MSVC와 Windows SDK는 담지 않는다(네트워크 없는 PC의 길은 [setup.md](../process/setup.md#12-네트워크-없는-pc) 12절. Rust의 단독 설치본은 받아들이지 않는다, 판정 J108의 5). 스크립트(`third-party.ps1`)도 cargo를 `--offline`으로만 돌리고, gate의 `cargo metadata --format-version 1 --all-features --locked --offline`(단계 `vendor`가 짓고 `layers`가 쓴다)도 그렇다(검토 BB3-FN의 F18: 판정 J99로 문서를 먼저 사실대로 고쳤고, 꾸러미 VENDOR가 `--offline`을 붙였다). `Cargo.lock`을 바꾸는 꾸러미는 새 패키지를 받는 동안만 네트워크를 쓰고, 그 뒤 `tools\vendor.ps1`, `tools\third-party.ps1`, gate 순서로 돌린다([tools/README.md 「Vendored sources」](../../tools/README.md#vendored-sources-toolsvendorps1-vendor-cargoconfigtoml)).
- **검증.** ACC-0.3 자동 시험으로 확인. 꾸러미 BB3-FIX-TOOL의 자체 시험(`tools/test-gate.ps1`): `third-party-writer-refuses-a-file-in-another-letter-case`, `…-a-folder-…`, `…-a-top-folder-…`, `third-party-script-refuses-another-letter-case`, `third-party-network-as-the-readme-says`, `build-app-cmd-takes-no-empty-argument`, `build-app-ps1-takes-no-empty-argument`. 네트워크 없는 빌드는 수용 항목 없음: 꾸러미 VENDOR가 빈 cargo 홈으로 빌드, 시험, 전체 gate, `ops\build-app.ps1`을 확인했다(그 보고). 자체 시험 `vendor-script-runs-cargo-offline`, `vendor-config-is-the-text`. 네트워크 없는 실제 PC에서는 해 보지 않았다(setup.md 12절).
- **근거.** QLT-8. [`tools/README.md`](../../tools/README.md). [ADR 0044](../adr/0044-build-from-cmd.md), [ADR 0055](../adr/0055-vendored-dependencies.md).
- **크레이트.** 없음(`tools/`).

#### FS-QLT-3

반응성 목표 R1~R5를 개발 전용 측정 예제로 잰다.

- **입구.** `crates/hbstudio/examples/studio_measure/`(release 빌드, 1만 줄 파일).
- **규칙과 한계.** 자기 프로세스 안의 CPU 측 시간을 잰다. 제품에 측정 스위치가 없다. R6(끊김 없음)과 실제 창·GPU·IME는 소유자의 눈이다.
- **검증.** ACC-7.2 자동 시험으로 확인(release 측정 R1~R5 모두 목표 안). 실제 창·GPU·IME는 소유자 확인 필요.
- **근거.** QLT-1. [quality-rules.md](../architecture/quality-rules.md) 1장.
- **크레이트.** [`hbstudio`].

#### FS-QLT-4

프로세스 시험은 한도 있는 감독기 아래에서 사건으로 촉발하고, 가짜 상대로 장비 없이 돈다.

- **입구.** 개발 전용 dev 의존 `hbs_testkit`.
- **규칙과 한계.** 감독기, 원문 fixture로 답하는 상대 `hbs-peer.exe`, 스크래치 폴더(`target\testkit\`)가 있다. 제품 크레이트에 의존하지 않는다. 시험은 실제 장비나 포트를 열지 않는다.
- **검증.** ACC-1.3 자동 시험으로 확인.
- **근거.** QLT-5. [`hbs_testkit.md`](../interfaces/hbs_testkit.md).
- **크레이트.** [`hbs_testkit`].

#### FS-QLT-5

앱 실행 폴더의 release 빌드를 다른 PC에 가져갈 포터블 ZIP 하나와 그 SHA-256으로 묶고, 묶은 것을 풀어 확인한다(꾸러미 ONB-2, IMP-013, 소유자 결정 C의 J112).

- **입구.** `ops\package-app.ps1`(PowerShell), `ops\package-app.cmd`(cmd.exe). 인자는 없다.
- **규칙과 한계.** 설명서 `manual\`(`docs\manual\`의 사본)도 든다(꾸러미 UXR-MAN). 먼저 같은 셸의 `build-app`을 인자 없이 돌려 release로 `target\app\`을 새로 꾸린다(그래서 dev 빌드는 묶이지 않는다). 판은 뿌리 `Cargo.toml`의 `[workspace.package]` `version`(실행 파일의 판과 같다)이고 git에 묻지 않는다. 글자는 영문자, 숫자, `.`, `+`, `-`만 받는다. `target\dist\hbstudio-<판>.zip`(맨 위 폴더 없이 `/` 경로)과 `.zip.sha256`(소문자 16진 64자리, 빈칸 둘, 이름, 줄 끝 없음)을 쓰고, 빈 폴더 `target\dist\check\`에 풀어 파일과 바이트가 같은지, 어느 `.exe`·`.dll`도 VC++ 런타임이나 UCRT의 DLL(이름이 `vcruntime`, `msvcp1`, `msvcr1`, `concrt1`, `vccorlib1`, `ucrtbase`, `api-ms-win-crt-`로 시작하는 것, 대소문자 무관)을 가져오지 않는지, 그 폴더의 `hbs.exe help`가 0으로 끝나는지 본다(꾸러미 REV-CRT). 실행 파일은 C 런타임을 정적으로 링크하므로(`.cargo\config.toml`의 `+crt-static`) 받는 PC에 VC++ 재배포 패키지가 없어도 된다. PowerShell 판은 PE 가져오기 표와 지연 로드 가져오기 표를 읽고 읽지 못하는 파일도 실패로 본다. cmd.exe 판은 그 이름을 파일 바이트 어디서든 찾는다(`findstr.exe`). 설치 프로그램과 서명은 없다. 배포 경로는 사내에서 정한다. cmd.exe 판은 Windows의 `tar.exe`, `certutil.exe`, `fc.exe`, `findstr.exe`를 쓰고 `hbs.exe help`를 기다리는 한도가 없다.
- **검증.** 수용 항목 없음. 자체 시험(`tools/test-gate.ps1`)의 `package-app-*`(두 셸이 같은 파일을 묶음, dev 빌드 뒤에도 release를 묶음, `.sha256`, 풀린 사본과 `hbs.exe help`의 시작, 판의 이름, 판의 거부, 빌드 실패, `hbs.exe help` 실패, 런타임 DLL을 가져오는 실행 파일(가져오기 표와 지연 로드 표), PE가 아닌 실행 파일(PowerShell 판), 인자 거부)와 `runtime-imports-*`, `runtime-dll-names`(손으로 만든 PE32+·PE32 이미지). 실제 release 빌드로 묶는 것은 이 PC에서 사람이 한다. 정적 C 런타임의 release 빌드는 꾸러미 REV-CRT가 이 PC에서 확인했다.
- **근거.** QLT-8. [`tools/README.md`](../../tools/README.md)의 Portable ZIP. [실행 구조](../architecture/runtime.md#63-소스-빌드에서-실행-폴더로) 6.3절. 설명서 [다른 PC에 가져갈 ZIP](../manual/README.md#다른-pc에-가져갈-zip).
- **크레이트.** 없음(`ops/`).

## 2. 요구와 다른 점

요구, 설명서, 코드가 서로 다른 곳이다. 어느 쪽도 고치지 않았다. 고치는 것은 주도 세션의 몫이다. 뒤에 맞춘 항목은 「코드의 사실」 칸 끝에 「맞춤」과 그 main 커밋을 적는다.

| # | 자리 | 규범이나 설명서의 글 | 코드의 사실 |
|---|---|---|---|
| D1 | [요구 ENG-1](requirements.md#17-엔진과-안전-eng) | "명령줄은 `run`, `check`, `plan`, `fmt`, `pack test`·`enable`·`list`, `probe`, `safe`다" | `hbs.exe`의 명령은 열하나다. `export`, `engine`, `permit`, `help`가 더 있다(`crates/hbs_cli/src/main.rs`의 `help`, `crates/hbs_cli/src/command.rs`의 `parse_args`). `export`는 EXE-6이 이름 짓고, 나머지 셋은 요구에 이름이 없다. 맞춤(main `7e4c32e`): 요구 ENG-1이 이제 열하나를 모두 적는다 |
| D2 | [ux.md 3절](ux.md#3-상태-낱말)의 드라이버(능력별) 행 | 낱말 넷: 선언됨 / 자기 시뮬레이션과 일치 / 이 장비에서 읽기 검증 / 이 장비에서 동작·안전 검증 | `hbs_schema::language`의 `StatusWord`에 넷이 다 있으나 뒤의 둘(`ReadVerifiedOnThisDevice`, `OperationAndSafetyVerifiedOnThisDevice`)은 그 파일 밖의 소스에서 부르지 않는다. 앞의 둘(`Declared`, `MatchesOwnSimulation`)은 `hbs_link`, `hbs_view_packs`, `hbs_view_results` 등이 부른다. 화면은 앞의 둘만 이름으로 보이고 그 밖은 「이 버전이 모르는 값 {값}」이다(설명서 「지금 판의 한계」와 같다). 검증 수준을 올리는 길(F7.8)이 없어서다. 근거: 계약 [hbs_record.md](../interfaces/hbs_record.md#202-새-줄과-철자) 20.2절의 「이름 붙은 한계 · 실장비 검증 수준(판정 83.1)」이 지금 생산하는 수준을 두 철자(`declared`, `self_simulated`)로 정하고, 뒤의 두 수준의 계약 철자·실제 기록·화면 대응은 그것을 기록하는 생산자가 생기는 단계에 같은 커밋으로 더한다고 정한다. 화면의 두 철자의 낱말은 `hbs_station::monitor::verification_level_in` 한 곳이 짓고 모니터, 실행 패널, 벤치 패널이 쓴다(꾸러미 FU-RUN2, main `9b3e1bb`) |
| D3 | [요구 DUT-7](requirements.md#15-dut-프로필과-벤치-dut) | 벤치 설정 흐름에 "신원 확인" 단계가 있다 | 마법사의 걸음 「이 PC 값」은 기대 신원을 고르는 데까지이고 실제 대조는 연결 뒤 벤치 패널과 사전 점검이 한다(`crates/hbs_view_bench/src/setup.rs`, 설계 16장 4.2절, 설명서 「지금 판의 한계」) |
| D4 | [요구 UI-9](requirements.md#114-ui와-zed-준수-ui) | 환영 쪽의 항목은 셋 | `WelcomeAction::ALL`은 넷이다: 「새 프로젝트」가 더 있다(`crates/hbs_view_welcome/src/lib.rs`, 설계 16장 4.2절). 최근 폴더 목록도 있다. 맞춤(main `7e4c32e`): 요구 UI-9가 이제 「새 프로젝트」와 최근 폴더 목록을 적는다 |
| D5 | [ACC-0.2](requirements.md#4-수용-체크리스트) | "링크 검사가 통과한다"(자동 시험으로 확인) | 지금 `tools/gate.ps1`의 단계(`inputs`, `toolchain`, `paths`, `format`, `layers`, `scans`, `dependencies`, `clippy`, `tests`)에 Markdown 링크 검사가 없다. `format` 단계의 "no links"는 파일 시스템 링크다(`tools/README.md`). 문서 링크를 기계로 보는 단계가 트리에 없다. 맞춤(main `e7fef78`, 꾸러미 FU-TOOL): gate에 단계 `links`(`format` 뒤, `layers` 앞, `tools/lib/links.ps1`)가 생겼다. GitHub이 링크로 그리는 상대 링크와 앵커를 트리의 파일과 머리에 대소문자 그대로 견준다. 전체 gate는 모든 Markdown 파일을, 핵심 gate는 바뀐 Markdown 파일과 바뀐 경로로 가는 링크를 본다. ACC-0.2의 상태 칸은 주도 세션이 고친다 |

## 3. 참조 표

### 3.1 명령줄

`hbs.exe`의 하위 명령 전부다. 인자 해석은 `crates/hbs_cli/src/command.rs`(`parse_args`)와 `crates/hbs_cli/src/command/stage_args.rs`, 도움말과 사용법 줄은 `crates/hbs_cli/src/main.rs`에 있다. "구현 파일" 칸은 `crates/hbs_cli/src/`에서 본 경로다. 메시지의 전문은 설명서 [명령줄과 종료 코드](../manual/README.md#명령줄과-종료-코드)에 있다.

| 명령 | 인자 | 하는 일 | 종료 코드 | 규범 | 구현 파일 | 기능 |
|---|---|---|---|---|---|---|
| `run` | `<test.hbt>... (--dut <file.dut.toml>)... (--simulated \| --bench <file> --arm <permit id>) --out <folder> [--test <id or title>]... [--tag <tag>]... [--image <name>=<path>]... [--require verified]`, 또는 `--suite <suite file> [--dut <file.dut.toml>]... (--simulated \| --bench <file> --arm <permit id>) --out <folder> [--image <name>=<path>]... [--require verified]`(FS-EXE-10) | 시뮬레이션이나 벤치로 실행하고 기록을 남긴다 | 0 깨끗함, 1 실패·판정 불가, 2 오류·중단·거부, 3 돈 테스트 없음, 4 기록 미완·벤치의 미확인 끝 상태·`--out`에 실행 폴더를 만들지 못함. `--dut` 여럿은 4, 2, 1, 0, 3의 차례로 가장 나쁜 것 | [`hbs_cli.md`](../interfaces/hbs_cli.md) 6, 7, 20.7, 20.7.1절, 「벤치 실행과 단독 명령」 | 입구 `stage_three.rs`(`run_console`), `run.rs`, `run_bridge.rs`, `run_inputs.rs`, `profiles.rs`, `pace.rs`, `bench/` | FS-EXE-1, FS-ENG-15, FS-DUT-5 |
| `fmt` | `<file.hbt>... [--check]` | 표준 표기로 정리한다 | 0 바꿀 것 없음·씀, 1 `--check`가 바뀔 파일을 찾음, 2 읽기·UTF-8·정리 거절·디스크 변경·저장 실패. 여럿이면 가장 큰 것 | 19절 | `fmt.rs` | FS-HBT-8 |
| `check` | `<test.hbt>... (--dut <file.dut.toml>)... [--test <id or title>]... [--tag <tag>]...`, 또는 `--suite <suite file> [--dut <file.dut.toml>]...`(FS-EXE-10) | 정적 검사와 사전 점검의 진단을 보인다 | 0 세는 문제 없음, 1 있음, 2 적재 오류. `--dut` 여럿은 2, 1, 0의 차례 | 20.5, 20.5.1, 20.5.3절 | `check.rs`, `loader.rs` | FS-CHK-3, FS-CHK-6 |
| `check --bench` | `--bench <file>` | 벤치 파일 하나를 장비 없이 검사한다 | `check`와 같다 | 20.5.2절 | `bench_check.rs` | FS-CHK-4 |
| `plan` | `<test.hbt> --dut <file.dut.toml> [--test <id or title>]... [--tag <tag>]...`, 또는 `--suite <suite file> [--dut <file.dut.toml>]`(FS-EXE-10) | 계획 글(`hbs-plan 1`)을 쓴다 | `check`와 같다 | 20.6절 | `check.rs` | FS-CHK-3 |
| `export` | `<run-folder>... --format junit\|csv\|csv-lines` | 기록을 표준 출력에 내보낸다. 폴더 여럿은 보고서 하나다(FS-EXE-10) | 0 내보냄(미완 포함), 2 인자·읽기·기록·출력의 오류 | 「기록 내보내기 (계약 50)」, 「FX-MEAS」 | `export.rs` | FS-EXE-4 |
| `engine` | 없음 | 앱의 엔진 모드(제어 통로) | 0 제어 쪽이 닫음(한가할 때의 `engine.shutdown`, 쥔 것이 없을 때의 `eof`. 실행 폴더 전에 거부된 시작 뒤의 `eof`와 잘린 마지막 줄도), 2 제어 오류·호스트 오류·마지막 답을 쓰지 못함·쥔 실행이나 열린 벤치 연결을 끊은 `eof`·심장박동 만료, 4 제어 상실이 끊은 실행의 끝 상태가 확인되지 않음, 내부 실패가 끊은 실행(끝을 읽지 않음, 리뷰 A-F6)(먼저) | 22.4, 22.5절 | 입구 `stage_three.rs`(`engine_stdio`, `engine_at`), `engine_control.rs`, `engine_output.rs`, `session.rs` | FS-ENG-13 |
| `pack test` | `<folder>` | 적합성 시험 | 0 모든 벡터 통과, 1 벡터 실패, 2 오류 | 22.6절 | 입구 `stage_three.rs`(`pack_test`), `packs/testing.rs`, `packs/command_test.rs` | FS-PCK-5 |
| `pack enable` | `<folder> [--interpreter <absolute path>]` | 이 PC에서 팩 허용(팩 id를 입력받는다) | 0 허용함, 1 읽은 줄이 팩 id가 아니거나 입력이 끝남, 2 오류 | 22.6절 | 입구 `stage_three.rs`(`pack_enable`), `packs/trust.rs` | FS-PCK-3 |
| `pack list` | `[<project folder>]` | 팩 자리와 상태 | 0 보임, 2 오류(폴더가 아닌 경로 포함) | 22.6절 | 입구 `stage_three.rs`(`pack_list`), `packs/trust.rs` | FS-PCK-10 |
| `pack dev` | `<project pack folder> [--interpreter <absolute path>]` | 프로젝트 팩을 개발 중으로 허용(팩 id를 입력받는다) | 0 기록함, 1 읽은 줄이 팩 id가 아니거나 입력이 끝남, 2 오류(프로젝트 자리 밖 포함) | 「꾸러미 PKX」 | 입구 `stage_three.rs`(`pack_develop`), `packs/trust.rs` | FS-PCK-3 |
| `pack disable` | `<pack id>` | 이 PC의 그 팩의 허용과 개발 중을 모두 거둠 | 0 거둠, 1 허용 기록 없음, 2 오류 | 「꾸러미 PKX」 | 입구 `stage_three.rs`(`pack_disable`), `packs/trust.rs` | FS-PCK-3 |
| `pack digest` | `<folder or zip>` | 기대 다이제스트로 줄 값(폴더의 팩 다이제스트, zip의 SHA-256) | 0 출력, 2 오류 | 「꾸러미 PKX」 | 입구 `stage_three.rs`(`pack_digest`), `packs/install.rs` | FS-PCK-4 |
| `pack install` | `<folder or zip> --expect <digest>` | 사용자 자리에 설치(허용이 아니다) | 0 설치함, 1 다이제스트 불일치(쓰기 없음), 2 오류 | 「꾸러미 PKX」 | 입구 `stage_three.rs`(`pack_install`), `packs/install.rs`, `packs/management.rs` | FS-PCK-4 |
| `probe` | `--bench <file> [--redacted]` | 읽기 전용 탐침(실제 장비를 연다) | 0 모든 질의에 답함, 1 답하지 않은 질의, 2 오류 | 22.6절, 「5단계 · 가린 탐침 보고」 | 입구 `stage_three.rs`(`probe`), `bench/mod.rs`, `probe_report.rs` | FS-TYP-12 |
| `safe` | `--bench <file>` | 통전 기록부의 채널을 안전으로(실제 장비를 연다) | 0 모두 확인됨이나 항목 없음, 2 명령 오류, 4 미확인·지령 못 함·맞지 않은 항목 | 「벤치 실행과 단독 명령」 | 입구 `stage_three.rs`(`safe`), `bench/recovery.rs` | FS-ENG-8 |
| `permit list` | `[--format csv]` | 이 PC의 무인 실행 허가(거두기는 앱에만 있다, FS-DUT-12) | 0 보임, 2 오류 | 「FR 수정 FX-CLI2」 | `permits.rs` | FS-ENG-11 |
| `help`, `--help` | 없음 | 도움말 12줄 | 0. 인자를 주면 사용법 오류 2(`hbs help extra`는 그 인자를 모르는 인자로 말한다) | 「FR 수정 FX-CLI」 | `main.rs` | FS-ENG-1 |

- 공통: `--lang en|ko`는 명령 앞에 한 번이다. 사용법 오류는 어느 명령이든 2이고 실행 폴더가 생기지 않는다.
- 확인: 위 열넷의 행은 `main.rs`의 `help`가 쓰는 12줄(머리 두 줄과 `usage_line`이 주는 명령별 사용법 줄 열)과 `parse_args`의 첫 낱말 갈래(`engine`, `export`, `fmt`, `pack`, `permit`, `probe`, `safe`, `check`와 `check --bench`, `plan`, `run`)와 견줬다. `pack`의 셋은 `crates/hbs_cli/src/command/stage_args.rs`의 `pack`이 가른다.

### 3.2 파일 형식

규범 절과 저장소의 예 파일이다. 문법이나 필드를 여기에 옮기지 않는다.

| 형식 | 이름 꼴 | 규범 | 예 파일 | 읽고 쓰는 크레이트 |
|---|---|---|---|---|
| 테스트 | `*.hbt` | 설계 [6장](../design/06-script-format.md), [`hbs_script.md`](../interfaces/hbs_script.md) | `templates/welcome/welcome.hbt` | [`hbs_script`], [`hbs_plan`] |
| DUT 프로필 | `*.dut.toml` | [`hbs_bench.md`](../interfaces/hbs_bench.md) 4, 16~18절, 설계 [14장](../design/14-example.md) | `templates/welcome/board.dut.toml` | [`hbs_bench`], [`hbs_files`] |
| 시뮬레이션 모델 | `*.sim.toml` | [`hbs_bench.md`](../interfaces/hbs_bench.md) 5절, [`hbs_sim.md`](../interfaces/hbs_sim.md) | `templates/welcome/board.sim.toml` | [`hbs_bench`], [`hbs_sim`] |
| 벤치 파일 | `*.bench.toml` | [`hbs_bench.md`](../interfaces/hbs_bench.md) 19~22절 | `fixtures/s2/example/benches/desk3.bench.toml` | [`hbs_bench`], [`hbs_files`] |
| 프로젝트 파일 | `hbstudio.toml` | [`hbs_bench.md`](../interfaces/hbs_bench.md) 23절 | `templates/welcome/hbstudio.toml` | [`hbs_bench`], [`hbs_files`] |
| 팩 매니페스트 | `pack.toml` | [`hbs_bench.md`](../interfaces/hbs_bench.md) 24절, 설계 [4장](../design/04-packs.md), [`demo-pack.md`](../interfaces/demo-pack.md) 3.2절 | `packs/std/pack.toml` | [`hbs_bench`], [`hbs_catalog`] |
| 장비 타입 | `*.type.toml` | 설계 [3장](../design/03-device-types.md), [`hbs_catalog.md`](../interfaces/hbs_catalog.md) | `packs/std/types/supply.type.toml` | [`hbs_catalog`] |
| 기술 파일 | `*.driver.toml` | [`hbs_driver_std.md`](../interfaces/hbs_driver_std.md) | `templates/scpi_supply/supply.driver.toml` | [`hbs_bench`], [`hbs_driver_std`] |
| 적합성 벡터 | `*.vectors` | [`conformance.md`](../interfaces/conformance.md) | `conformance/supply@1.vectors` | [`hbs_link`] |
| 옛 명령 대응표 | `csv-map.toml` | [`scenario-csv.md`](../interfaces/scenario-csv.md) | `packs/std/csv-map.toml` | [`hbs_catalog`], [`hbs_files`] |
| 테스트의 CSV 형식 | `*.csv` | [`scenario-csv.md`](../interfaces/scenario-csv.md), [scenario-and-export.md](scenario-and-export.md) | `fixtures/s7/csv/wait.csv`(짝 `fixtures/s13/slot/csv/restated/wait.hbt`), 슬롯의 짝 `fixtures/s13/slot/csv/` | [`hbs_plan`], [`hbs_workspace`] |
| 기록 | `run.jsonl` | [`hbs_record.md`](../interfaces/hbs_record.md) 4절, [`hbs_wire.md`](../interfaces/hbs_wire.md), 설계 [7장](../design/07-engine.md) | `fixtures/s9/measurements/rails.run.jsonl`(가릴 머리 필드를 `*`로 가린 기준 기록) | [`hbs_record`], [`hbs_run_store`], [`hbs_wire`] |
| 계획 글 | `hbs-plan 1` | [`hbs_plan.md`](../interfaces/hbs_plan.md) | `fixtures/s2/plans/pair.plan` | [`hbs_plan`] |
| JUnit XML 내보내기 | 표준 출력이나 고른 파일 | [`hbs_record.md`](../interfaces/hbs_record.md) 「내보내기 판 2」 | `fixtures/s7/export/bench.xml` | [`hbs_record`] |
| CSV 내보내기 | 표준 출력이나 고른 파일 | [`hbs_record.md`](../interfaces/hbs_record.md) 「내보내기 판 2」 | `fixtures/s7/export/bench.csv` | [`hbs_record`] |
| 줄 단위 CSV 내보내기 | 표준 출력이나 고른 파일 | [`hbs_record.md`](../interfaces/hbs_record.md) 「줄 단위 내보내기 판 1」 | `crates/hbs_record/src/fixtures/lines.rs`(입력 `fixtures/s9/measurements/rails.run.jsonl`) | [`hbs_record`] |
| 허가 목록 CSV | `hbs permit list --format csv`의 출력 | [`hbs_cli.md`](../interfaces/hbs_cli.md) 「FR 수정 FX-CLI2」 | `crates/hbs_cli/tests/fx_cli2/permits.rs` | [`hbs_cli`] |
| 설정 파일 | `settings.toml`(Roaming AppData 아래 `hbstudio\`) | [quality-rules.md](../architecture/quality-rules.md) 2장, [`hbs_workspace.md`](../interfaces/hbs_workspace.md) | `crates/hbs_workspace/src/fixtures/settings.rs` | [`hbs_workspace`] |
| 조작 대화록 | `*.operate` | [`hbs_control_mcp.md`](../interfaces/hbs_control_mcp.md) 9절 | `fixtures/s10/control/look.operate` | 시험 전용 |

- PC 단위 저장(신뢰 기록, 허가, 장비 잠금, 통전 기록부)은 [`hbs_machine_store.md`](../interfaces/hbs_machine_store.md)가 정한다. 사람이 고치는 파일이 아니다.
- fixture 폴더의 규칙은 [`fixtures/README.md`](../../fixtures/README.md)에 있다.

### 3.3 설정

[quality-rules.md 2장](../architecture/quality-rules.md#2-설정-st)의 설정 중 현재 파일에 쓸 수 있는 키는 열한 개다. 번호 1은 폐기된 자리다. 설정 창에서 `language`의 이름은 「언어」(Language), `theme_mode`의 이름은 「테마」(Theme)다. 기본값은 `hbs_workspace`의 설정 모델과 ADR 0053에 따른다.

| # | 파일의 키 | 뜻 | 값 | 비었을 때(기본) | 적용 |
|---|---|---|---|---|---|
| 1 | (없앰) | 옛 실행 도구의 실행 파일 경로였다 | | | |
| 2 | `claude_path` | Claude의 실행 파일 경로 | 파일 경로 | 「쓸 수 없음(이유)」. PATH를 탐색하지 않는다 | 다음에 띄우는 에이전트부터 |
| 3 | `codex_node_path` | Codex의 `node.exe` 경로 | 파일 경로 | 3·4·9 가운데 하나라도 비었거나 없으면 Codex는 「쓸 수 없음(이유)」 | 2와 같다 |
| 4 | `codex_entry_path` | Codex의 진입 파일(`.js`) 경로 | 파일 경로 | 3과 같다 | 2와 같다 |
| 5 | `copilot_path` | Copilot의 실행 파일 경로 | 파일 경로 | 2와 같다 | 2와 같다 |
| 6 | `theme_mode` | 테마 모드 | `system` / `light` / `dark` | `dark`(One Dark) | 즉시 |
| 7 | `ui_font_size` | UI 글꼴 크기 | 정수 px(12~24) | 14 | 즉시. 보기 메뉴의 확대·축소는 8번과 함께 반영 |
| 8 | `content_font_size` | 내용 글꼴 크기 | 정수 px(12~24) | 15 | 즉시. 원래 크기는 7·8번 키를 함께 지운다 |
| 9 | `codex_cli_path` | Codex의 CLI 실행 파일 경로 | 파일 경로(네이티브 exe) | 3과 같다 | 2와 같다 |
| 10 | `language` | 화면 언어 | `en` / `ko` | `en` | 즉시 |
| 11 | `agent_operations_without_approval` | AI 조작을 승인 없이 진행 | `true` / `false`(TOML 참·거짓) | `false`. 잘못된 값과 읽지 못한 파일도 꺼짐 | 즉시(다음 조작부터). 바꿈은 사람만 |
| 12 | `button_depth` | 단추 입체감 | `flat` / `bevel` / `soft_shadow` / `gradient` | `soft_shadow` | 즉시 |

- 규범: [quality-rules.md 2장](../architecture/quality-rules.md#2-설정-st)(ST-1~ST-8), [ux.md 11절](ux.md#11-설정-화면), [`hbs_workspace.md`](../interfaces/hbs_workspace.md) 27.7절.
- 글꼴 범위 12~24는 `crates/hbs_workspace/src/settings.rs`의 `FONT_PX_MIN`, `FONT_PX_MAX`다(키트의 `FontSize::MIN`, `FontSize::MAX`와 같은 값).
- 표 밖의 설정, 환경 변수 읽기, 새 설정 키를 만드는 변경은 결함이다(ST-8). 창 위치, 패널, 최근 폴더, 마지막 에이전트는 설정이 아니라 UI 상태다(ST-1). 실행 입력(대상, 프로필, 벤치, 선택, 이미지, 무장)은 설정이 아니다(ST-2).

### 3.4 화면

패널은 `crates/hbstudio/src/assembly_register.rs`가 등록한다. 영역과 패널의 이름은 설명서 [화면 글 대조표](../manual/README.md#영역과-패널)에 있다.

| 자리 | 화면 | 한 줄 | 크레이트 | 기능 |
|---|---|---|---|---|
| 위 | 제목 표시줄과 앱 메뉴 | 창 제목, 메뉴, 창 닫기 | [`hbs_shell`], [`hbstudio`] | FS-UI-2 |
| 아래 끝 | 상태 표시줄 | 안전 상태로, 패널 아이콘, 문서 묶음(진단 수, 검사·팩 상태, 중단점 알림, 재생·걷기의 자리), 문서·설정·메시지·신호 항목, 줄·열, 벤치 상태, DUT·벤치·대상 | [`hbstudio`], [`hbs_shell`] | FS-UI-3, FS-UI-12, FS-DUT-4, FS-ENG-7 |
| 왼쪽 | **프로젝트** | 테스트·명령·DUT 프로필, 폴더 트리와 태그 거르기, 테스트마다의 마지막 판정과 실행 | [`hbs_view_explorer`] | FS-EDT-10, FS-EXE-12 |
| 왼쪽 | **개요** | 활성 문서의 짜임 | [`hbs_view_source`] | FS-EDT-4 |
| 왼쪽 | **벤치** | 벤치 구성과 연결·무장, 안전 상태로 단추와 꺼진 이유, 장비 트리와 통전 기록부 | [`hbs_view_bench`] | FS-DUT-10, FS-DUT-9, FS-ENG-5, FS-ENG-8, FS-ENG-11, FS-TYP-7 |
| 가운데 | **환영** | 시작 작업 네 행과 최근 폴더의 이름·경로 | [`hbs_view_welcome`] | FS-UI-5 |
| 가운데 | **검토** | AI 제안의 step 단위 검토, 원본과 제안 줄·분석 상태 | [`hbs_view_review`] | FS-AST-5, FS-AST-6 |
| 가운데 | **팩 관리자** | 팩 목록과 선택한 팩의 상세, 설치와 허용. 폭이 좁으면 상세가 목록 아래에 놓인다 | [`hbs_view_packs`] | FS-PCK-4, FS-PCK-3, FS-PCK-11, FS-TYP-9 |
| 가운데 | 문서 탭: 원문 | `.hbt`와 TOML 원문 편집기 | [`hbs_view_source`], [`hbs_ui`] | FS-EDT-1, FS-EDT-2, FS-EDT-3, FS-EDT-16, FS-DEB-1, FS-EXE-12 |
| 가운데 | 문서 탭: 단계 | 슬롯 카드·역할별 계획 축·하위 행·원문 상세 | [`hbs_view_steps`] | FS-EDT-6, FS-EDT-9 |
| 가운데 | 문서 탭: 다이어그램 | 사슬과 시간 표지의 같은 행, 선택한 줄의 기준과 길이 | [`hbs_view_diagram`] | FS-EDT-8, FS-EDT-9 |
| 가운데 | 문서 탭: CSV 형식 보기 | CSV 여섯 필드에 실제 CSV 줄·대응 원문 줄을 더한 여덟 열, 거부 표와 선택 행 상세 | [`hbs_view_source`] | FS-EDT-14 |
| 가운데 | 문서 탭: 벤치 파일 설정 항목 | 벤치 쪽 | [`hbs_view_bench`] | FS-DUT-8 |
| 가운데 | 문서 탭: DUT 프로필 설정 항목 | DUT 프로필 쪽 | [`hbs_view_dut`] | FS-DUT-7 |
| 오른쪽 | **명령** | 분석 때의 원문, 도움말, 선언한 매개변수와 인자 폼 | [`hbs_view_command`] | FS-EDT-7 |
| 아래 | **문제** | 열린 문서·프로젝트 선택, 검사와 최신 여부 | [`hbs_view_problems`] | FS-CHK-5 |
| 아래 | **실행·디버그** | 머리의 실행 제어, Run과 DUT, 검사·중단점·출력 탭, 사람의 물음, 멈춤 들여다보기와 결과 열기 | [`hbs_view_run`] | FS-EXE-6, FS-EXE-7, FS-EXE-11, FS-DEB-1~FS-DEB-6, FS-DEB-9, FS-HBT-9 |
| 아래 | **결과** | 날짜·시각·시험 파일의 이력과 판정 요약, 접이식 테스트별 판정과 근거, 원문 위치·기록 걷기, 삭제, 내보내기 메뉴(JUnit XML·CSV·줄 단위 CSV) | [`hbs_view_results`] | FS-EXE-8, FS-EXE-4, FS-EXE-5, FS-DEB-7, FS-AST-13 |
| 아래 | **모니터** | 역할·읽기·값·출처·원천·시계·구간·나이·띠 열, 선택 행의 상세, 수동 조작 | [`hbs_view_monitor`] | FS-EXE-9 |
| 아래 | **찾기** | 쓰는 곳 찾기나 프로젝트에서 찾기의 결과 하나 | [`hbs_view_explorer`] | FS-EDT-16 |
| 오른쪽(저장된 보조 배치 복원 가능) | **대화** | AI 대화, 첨부, 권한 카드, 조작 카드 | [`hbs_view_conversation`] | FS-AST-3, FS-AST-4, FS-AST-10, FS-AST-12, FS-AST-15 |
| 겹침 층 | 명령 팔레트 | 명령 검색과 실행 | [`hbs_shell`] | FS-EDT-12 |
| 겹침 층 | 파일 찾기 | 파일 열기 | [`hbs_shell`] | FS-EDT-11 |
| 겹침 층 | 줄로 가기, 테스트로 가기, 후보 목록, 탭 전환기 | 고르거나 적어 가기 | [`hbs_shell`], [`hbstudio`] | FS-EDT-16, FS-EDT-5 |
| 겹침 층 | 알림 목록 | 지닌 알림의 전문 | [`hbstudio`] | FS-UI-12 |
| 겹침 층 | 무인 실행 허가 목록 | 이 PC의 허가와 거두기 | [`hbs_view_bench`] | FS-DUT-12 |
| 겹침 층 | 실행 설정 화면 | 실행할 항목 선택, 대상, 실행 옵션과 확인 | [`hbs_view_run`] | FS-EXE-6, FS-AST-7, FS-SIM-4, FS-DUT-5 |
| 겹침 층 | 무장 대화상자 | 무장에 묶이는 것과 장비별 승인 | [`hbs_view_bench`] | FS-ENG-5 |
| 겹침 층 | 벤치 실행 확인 | AI가 시작한 벤치 실행의 사람 확인 | [`hbs_view_bench`] | FS-AST-11 |
| 겹침 층 | 벤치 설정 마법사 | DUT 프로필, 벤치의 두 층, 배선 쓰기와 장비 더하기 | [`hbs_view_bench`] | FS-DUT-6 |
| 겹침 층 | 새 프로젝트 마법사 | 장비 없는 프로젝트 짓기 | [`hbs_view_dut`] | FS-UI-6 |
| 겹침 층 | 구조 편집 대화 상자 | 명령을 치지 않고 쓰기 | [`hbs_view_command`] | FS-EDT-13 |
| 겹침 층 | 확인 창 | 닫기, 삭제, 저장 안 됨 같은 물음 | [`hbs_shell`] | FS-UI-2, FS-EXE-5 |
| 둘째 창 | 설정 창 | 설정 열한 개 | [`hbs_view_settings`] | FS-UI-7, FS-UI-8 |

### 3.5 상태 낱말

상태 낱말은 [ux.md 3절](ux.md#3-상태-낱말)의 고정 어휘이고 두 언어 표가 있다. 설명서의 [상태 낱말](../manual/README.md#상태-낱말) 장이 사용자에게 그 뜻을 푼다. 코드의 자리는 `hbs_schema::language`(`StatusWord`)다. 이 문서는 낱말을 옮겨 적지 않는다.

## 4. 없는 것과 한계

### 4.1 첫 릴리스에서 일부러 뺀 것

[요구 3장](requirements.md#3-첫-릴리스에서-일부러-뺀-것)과 설계 [13장](../design/13-risks-and-exclusions.md)이 규범이다. 한 줄씩:

- **장비와 통신.** DMM, 전자 부하, 스코프, 챔버 같은 타입(TYP-13). VISA, USB-TMC, HiSLIP. 벤더 DLL이 필요한 CAN 인터페이스.
- **실행.** 멀티 사이트와 병렬 DUT(DUT-10). 시뮬레이션과 실장비를 섞은 실행(SIM-8). 원격 벤치. 통신 기록·재생.
- **AI 조작.** 화면만 바꾸는 명령, 파일 내용을 바로 바꾸는 조작, 사람만으로 정한 동작([`hbs_control_mcp.md`](../interfaces/hbs_control_mcp.md) 3.6·3.7절).
- **언어.** 조건문, 산술, 글자 합성, 자료 표, 순서 있는 사건 기대 `then`, `for each`의 값 묶음(HBT-14).
- **안전 부가 기능.** 자동 한계 감시, 어댑터 시계로 하는 판정 산술, 레일 사이 위험의 모델(ENG-14).
- **생태계.** 마켓, 서명, 내려받기, 자동 갱신, SDK와 뼈대 생성 명령, 플러그인이 내는 패널(PCK-12).
- **화면.** 표에서 단계 편집, 사용자 지정 pane 분할을 제외한다(EDT-11). CSV 변환 결과의 읽기 전용 표는 [FS-EDT-14](#fs-edt-14)에 있다.
- **그 밖.** 옛 CSV 형식을 편집·저장·실행의 형식으로 쓰는 것. JUnit과 CSV를 넘는 보고서(EXE-11). Windows 밖의 플랫폼(QLT-11).
- **제품이 하지 않는 것.** 범용 코드 에디터, 팩의 샌드박스, 한계 밖 값을 깎아 보내기, 낮은 능력으로 낮춰 돌기, 풀리지 않은 줄 건너뛰기, 장비 링크나 무장 토큰에 닿는 도구, tokio와 Zed의 GPL 크레이트.

### 4.2 지금 판의 알려진 한계

설명서 [「지금 판의 한계」](../manual/README.md#지금-판의-한계)가 전문이다. 아래는 그 장을 기능으로 묶어 줄인 것이고, 코드에서 확인한 것은 그 자리를 적었다.

| 기능 | 한계 | 확인한 자리 |
|---|---|---|
| FS-UI-8 | 기록 철자(`cannot-simulate`, `teardown_expired` 같은 것)는 번역하지 않는다. 운영체제의 글은 그 언어다. 운영체제가 준 오류가 아니면(운영체제의 오류 코드가 없음) 그 자리는 두 언어의 `시스템의 글 없음` / `No system text`이고, 표준 라이브러리나 앱의 영어 글을 싣지 않는다(판정 J85·J105, `hbs_workspace::document_words::system_text_in`). 엔진·전송·rpc·링크의 산문은 `엔진 원문` 표지 뒤의 영어다 | 요구 ACC-7.5, ACC-7.29 |
| FS-DUT-5 | 벤치 실행, 디버그 실행, `hbs plan`은 프로필 하나다 | `main.rs`의 `plan` 사용법 줄 |
| FS-EXE-6 | 디버그 실행은 파일 하나와 프로필 하나. 이미지 바꿔치기는 첫째 프로필의 이미지만, 시스템 파일 창으로만. [마지막 실행 다시]는 실행 패널에만. 시작 중인 실행은 정지할 수 없다. OS 알림은 작업 표시줄의 깜박임뿐이다(FS-UI-12) | 설명서 |
| FS-SIM-4 | 코드 명령을 부르는 시뮬레이션은 실제 속도로 시작하지 않는다. 구독이 살아 있는 기다림 안의 값은 그 기다림의 벽시간 뒤에 화면에 닿는다 | 설명서. 실제 속도의 동작은 `crates/hbs_cli/src/pace.rs` |
| FS-PCK-4 | zip은 stored와 deflate만이고 ZIP64·여러 권·암호를 받지 않는다(그런 zip을 만드는 도구의 출력은 거부된다). 거부 글의 항목 이름은 제어 문자와 보이지 않는 서식 문자를 `⟨U+001B⟩` 꼴로 쓰고 1024바이트에서 자른다(원래 길이를 함께). 끝난 프로세스가 남긴 준비 폴더는 다음 zip 설치가 지운다. NTFS가 받지 않는 255자 넘는 이름은 쓰기에서 거부된다. 앱에는 [적합성 시험]이 없다(`hbs pack test`). 시스템 경로 창의 실물은 소유자 확인 필요 | ADR 0060, `crates/hbs_files/src/executable_pack/archive.rs` |
| FS-DUT-10 | 값의 나이가 늘 「나이 알 수 없음」. 장비 행에 동작이 없다. 통전 기록부는 정해진 때에만 읽는다. 벤치 패널의 허가 줄은 이 앱 실행에서 발급한 것뿐이다(저장된 것은 FS-DUT-12) | `crates/hbs_view_bench/src/rows.rs` |
| FS-ENG-8 | 연결 없이 안전 상태로는 실장비 미검증이다 | 설명서 |
| FS-DUT-6 | 장비 신원은 기대값까지. 끝점 이름을 고를 수 없고 끝점을 넣은 배선을 거부한다. 실행 드라이버의 장비를 고르지 않는다. 장비 더하기는 한 번에 하나이고 벤치 쪽에 그 단추가 없다 | `crates/hbs_view_bench/src/setup.rs` |
| FS-EXE-9 | 시뮬레이션 세션에는 수동 조작이 없다. std 팩이 `제품 자리(미검증)`인 동안 std 타입의 전력 밖 동사에도 「가드 energize」가 붙는다 | 설명서 |
| FS-EXE-10 | 앱의 묶음 실행에는 디버그 실행이 없다(SUITE-G). AI 조작과 앱의 무인 허가에는 묶음의 몫이 없다(계약에 없다). 디버그 색인은 묶음 범위의 줄을 모르고, 들여다보기는 묶음 범위의 보유를 `File`로 보인다. 벤치 실행의 묶음은 실장비 미검증 | `hbs_engine.md`의 「실행 묶음」 |
| FS-DEB-5 | 벤치 값은 「검증 수준 알 수 없음」. 종류마다 8줄까지. 실장비 벤치의 멈춤은 확인하지 않았다 | 설명서 |
| FS-PCK-11 | 적합성 시험을 멈추는 길이 없다. 세션이 끝나도 표준 입력의 끝을 무시하는 팩 프로그램은 남고, 끊긴 시험의 작업 폴더가 PC 저장소 아래에 남을 수 있다. 실패 원인 가운데 `hbs_link`의 준비·벡터·판정 거부는 한 언어다 | `hbs_link.md`의 「꾸러미 UXR-W3O」 |
| FS-DEB-9 | 순서 기대의 멈춤은 그 기대의 머리 줄로 적힌다 | `hbs_engine.md`의 「꾸러미 UXR-W3J」 |
| FS-DUT-9 | 드라이버 프로세스는 끝났으나 그 Job의 구성원이 남은 때, 남긴 장비 잠금이 같은 엔진의 다음 연결을 막지 못한다(코드로만 봄, 실장비 전에 정한다) | [이어받기 안내](../process/handover.md) 3.2절, `hbs_machine_store.md`의 「같은 엔진의 잠금」 |
| FS-HBT-9 | 물음은 실행·디버그 패널 맨 위에만 선다. 시뮬레이션에서 일시 정지 뒤 다시 물은 줄은 한계를 처음부터 잰다. 실장비 벤치에서 묻는 동안의 모습은 확인하지 않았다 | 설명서 |
| FS-DEB-3 | 시뮬레이션의 멈춤에 걸친 창도 판정 불가(창 안에서 일시 정지)다. 카운트다운은 기한 있는 벤치 일시 정지에만 있다 | 설명서 |
| FS-EXE-7 | watch를 닫는 동안 온 끝은 정리 실패로 세지 않는다 | 설명서 |
| FS-EXE-5 | 여러 기록 지우기의 확인 창은 하나다 | 설명서 |
| FS-EXE-8 | 기록 판 2 이전의 기록은 상대 경로의 뿌리 표시가 없어 결과 행이 다른 파일과 이어지거나 「문서가 열려 있지 않음」으로 남을 수 있다 | 설명서. 판 1~4를 읽는 것은 `RECORD_VERSIONS_READ` |
| FS-EDT-5 | 저장 중에 끝난 프로세스가 남긴 `.hbs-save-….tmp`, `.hbs-save-….old`를 찾거나 지우지 않는다. 단계와 다이어그램으로 가는 단축키가 없다 | 설명서 |
| FS-DEB-1 | 줄 전체의 배경 강조는 확인하지 않았다. 조건, 횟수, 로그의 속성이 없다 | 설명서 |
| FS-DEB-6 | 재생 띠는 파일과 줄만, 프레임 목록과 반복 회차가 없다 | 설명서 |
| FS-EDT-6, FS-EDT-8 | 창 레인은 고른 카드의 칸에만. 실행 중 회차가 없다. 「창 이전」은 쓰지 않는다 | 설명서 |
| FS-DEB-8 | 수동 개입은 결과의 기록에만 보인다 | 설명서 |
| FS-TYP-9 | 이름으로 보이는 검증 수준은 둘뿐이다(2절 D2) | `crates/hbs_schema/src/language.rs` |
| FS-UI-4 | 「창 이전」은 나오지 않는다. 「세션 {이름}가 사용 중」이 보이는지는 확인하지 않았다 | 설명서 |
| FS-EDT-13 | `.hbt`에서만. CSV 보기가 떠 있으면 열리지 않는다 | 설명서 |
| FS-AST-5 | 거절한 조각은 되돌릴 수 없다. step 범위를 수락하면 그 칩이 낡고 다시 붙인 범위는 앞 턴의 사본을 이어 쓰지 않는다. 열지 않은 파일의 제안은 그 파일을 탭으로 같은 글로 열어야 수락한다. 앱 밖의 파일 변경은 새 파일 제안 행을 낡게 하지 않는다 | 설명서 |
| FS-AST-4 | 사본 폴더는 한 층이다 | 설명서 |
| FS-AST-10 | 조작 카드는 대화 기록의 끝에 놓이고 도구 행 곁에 놓이지 않는다. 카드에는 상태 줄만 있다. 대화를 닫으면 카드는 닫은 대화에서만 읽는다(FS-AST-15) | 설명서 |
| FS-AST-13 | 실행 중의 AI 정지·디버그 조작과 벤치 실행 확인의 답은 기록에 없다. `hbs run`의 결과 줄과 내보낸 문서에 시작한 쪽이 없다 | 설명서 |
| FS-EDT-14 | `.csv` 파일은 보기만. std 팩은 대기만 대응하고 장비 동작과 기대 행은 CSV를 읽으면 `풀리지 않음`, `.hbt`에서 바꾸면 `대응 없음`이다. setup, teardown, 그룹, 반복, `always`, `never`, import, 태그, 사람의 줄은 옮기지 못한다. 엄격한 변환에 부분 변환은 없다(CSV에서 `.hbt`로는 초안이 있다, FS-EDT-15) | `packs/std/csv-map.toml` |
| FS-EDT-15 | 슬롯 하나가 한 행 때문에 통째로 변환 안 된 줄이 된다. 다시 변환은 그 슬롯의 자리만 보므로, 슬롯의 일부를 손으로 고쳐 쓴 뒤에는 결과를 보장하지 않는다. `hold` 줄은 해제가 나중에 바뀐 뒤에도 사람이 지운다. 읽히지 않는 행(형식 오류, `Params` 칸의 문법)이 하나라도 있으면 초안이 없다. 화면의 갈래는 꾸러미 CSVD-G가 넣었다(FS-EDT-15의 입구) | [ADR 0056](../adr/0056-csv-draft-import.md)의 결과 |
| FS-EXE-4 | 명령줄은 표준 출력에만 쓴다. 팩 그룹 파일의 줄은 줄 단위 CSV에서 글과 경계가 비고 JUnit·CSV에서 `expected`가 빈다. 판정 줄의 경계를 기록에 적지 않는다 | `crates/hbs_cli/src/command.rs`의 `export_args` |
| FS-PCK-5 | `modbus_rtu`에서 답 없는 `kick`을 막는 규칙이 없다(보류). 제품 드라이버로 돌리는 적합성의 기한(열기와 안전 호출 5 s, 호출 4 s, 코드 명령의 띄우기·교환·끝 각 5 s)은 제품 상수라, PC의 부하가 크면 사용자의 `hbs pack test`도 그 기한으로 실패할 수 있다(판정 J78). 저장소의 그 시험들은 같은 시험 실행 파일 안에서 혼자 돌아(`hbs_testkit::supervise_alone`) 서로의 부하로는 뒤집히지 않지만, 다른 프로세스의 부하는 막지 않는다(판정 J83, [`hbs_cli.md`](../interfaces/hbs_cli.md)의 「꾸러미 FU3-CONF」) | 설명서 [프로젝트 팩](../manual/README.md#프로젝트-팩)의 「지금의 한계」. 기한은 `crates/hbs_link/src/conformance/connection.rs`의 `LIMIT`, `crates/hbs_link/src/conformance/runner/calls.rs`의 `deadline_ms`, `crates/hbs_cli/src/packs/command_test.rs`의 `LIMIT` |
| FS-PCK-3 | `hbs pack disable <id>`는 그 팩의 모든 판·자리·폴더의 허용을 한꺼번에 거둔다(하나씩은 팩 관리자의 [허용 해제]). 고정하지 않은 프로젝트 팩의 문제는 `hbs check`의 종료 코드에 세지 않는다 | 설명서 |
| FS-ENG-13 | 유휴 상태로 연 벤치 연결이 제어 상실로 끊겨 끝 상태를 확인하지 못해도 엔진의 끝 코드는 4가 아니라 2다. 그 상태는 통전 기록부가 지닌다(판정 J75. 앞의 「종료 코드가 정해지지 않음」은 꾸러미 FU3-ENG가 닫았다). 제어 출력을 쓰지 못한 끝의 stderr 줄은 쓰지 못한 프레임을 발췌로 실어 끝의 LF가 들고 `)`가 다음 줄에 선다(판정 J103의 N2, 열림) | [`hbs_cli.md`](../interfaces/hbs_cli.md) 22.5절, 설명서 [hbs engine](../manual/README.md#hbs-engine) |
| FS-AST-9 | 엔진이 쓴 글 속에서 프로젝트 밖 경로의 끝을 가를 수 없으면 뒤 낱말까지 역할 이름 하나로 말한다: 쌍점 없이 이어진 실패 낱말(판정 J94의 E-F2)과 경로 둘 사이의 낱말(`hbs: <경로 A> and <경로 B> are in different projects`, 검토 BB3-FN의 F12)이 묻힐 수 있다. 경로의 조각은 남지 않는다. 확인한 경로를 쥔 조상 폴더의 핸들은 그 폴더의 이름 바꾸기를 막지 않는다(판정 J101: 확인한 자리에 쓰거나 거부한다) | 계약 59 7절의 「묻히는 낱말」, [`hbs_files.md`](../interfaces/hbs_files.md)의 「고른 파일」 |
| FS-EDT-1 | 붙여넣기의 가용성은 앱 창이 활성인 채 활성이 되지 않은 프로그램이 쓴 클립보드를 다음 활성이나 붙여넣기까지 모른다 | `crates/hbs_ui/src/clipboard.rs` |

### 4.3 실장비와 실제 AI 에이전트로 확인하지 않은 것

장비와 소유자의 장비 목록 없이 4~7단계를 닫았다(요구 [0장](requirements.md#0-읽는-법)의 O1). 아래는 완료로 세지 않는다.

| 무엇 | 수용 항목과 상태 | 기능 |
|---|---|---|
| 소유자의 읽기 전용 탐침(COM 포트 열기와 제어선, 신원 질의) | ACC-3.15 소유자 확인 필요(장비 없음) | FS-TYP-12 |
| Win32 시리얼 전체와 HID 통신 | ACC-4.3 실장비 미검증 | FS-TYP-4, FS-TYP-2 |
| DUT를 뗀 동작 탐침과 첫 무장 실행 | ACC-4.4 소유자 확인 필요(장비 없음) | FS-ENG-5, FS-ENG-15 |
| 실제 GDB 서버와 TRACE32 벤더 DLL | ACC-5.2의 실장비 몫, 실장비 미검증 | FS-TYP-5, FS-TYP-6 |
| 실제 Python으로 돈 참조 어댑터 | ACC-5.4의 소유자 몫 | FS-PCK-8 |
| 실제 보드에서 코드 명령 실행 | ACC-5.3의 단서, 소유자 확인 필요 | FS-CMD-3 |
| 소유자의 실장비 확인표 | ACC-7.3 소유자 확인 필요(실장비 없음) | 전 벤치 기능 |
| 프로토콜의 공개 안정 선언 | ACC-7.4 소유자 확인 필요(탐침 보고와 실장비 확인 뒤) | FS-PCK-6 |
| 무장 때 OVP, OCP, 워치독의 받아들인 값 되읽기 | 실물 몫은 ACC-4.4와 ACC-7.3에 든다 | FS-ENG-5 |
| 연결 없이 안전 상태로의 안전 도달 | 수용 항목 없음. 루프백 시험 상대로만 확인 | FS-ENG-8 |
| 템플릿 여덟과 Modbus TCP 장비·게이트웨이 | 템플릿(미검증) | FS-TYP-3 |
| 소유자 장비의 기술 파일, VISA 대비책 | 하지 않았다(장비 목록 없음, [ADR 0035](../adr/0035-stages-4-to-7-in-one-codex-session.md)의 결정 7) | 없음 |
| 실제 Claude·Codex·Copilot의 로그인, MCP 상속, 왕복 | ACC-6.1, ACC-7.14의 소유자 몫 | FS-AST-2, FS-AST-3, FS-AST-13 |
| 실제 에이전트가 조작 통로를 띄우는지, 권한 카드와 조작 카드가 둘 다 뜨는지, 도구 호출의 시간 한도, 사본 폴더 밖에 쓰지 않는지 | 미검증([`hbs_control_mcp.md`](../interfaces/hbs_control_mcp.md) 12절, AST-18) | FS-AST-8, FS-AST-9, FS-AST-14 |

### 4.4 소유자가 눈으로 확인할 것

자동 시험으로 닫을 수 없는 항목이다. 병합을 막지 않는다.

| 무엇 | 수용 항목과 상태 |
|---|---|
| 화면 확인표 1~6차(2~6단계의 새 화면) | ACC-2.9, ACC-3.14, ACC-4.5, ACC-5.6, ACC-6.6 소유자 확인 필요 |
| 실제 창, GPU, IME, R6(끊김 없음) | ACC-7.2의 단서 |
| 두 언어의 실물 화면 | ACC-7.5의 단서 |
| 명령을 치지 않고 쓰는 실물 두 언어 작성 | ACC-7.6의 단서 |
| CSV 형식의 형식 띠, 경로 창, 긴 줄 | ACC-7.7의 단서 |
| 무장 대화상자와 벤치 실행 확인의 실물 창 | ACC-7.11의 단서 |
| 개선 계획의 화면과 실물 | ACC-7.22 소유자 확인 필요 |
| UI/UX 리뷰 물결 1·2의 화면 | ACC-7.39 소유자 확인 필요 |
| UI/UX 리뷰 물결 3의 화면 | ACC-7.51 소유자 확인 필요 |

### 4.5 기능이 아닌 수용 항목

저장소와 과정의 항목이라 1절의 기능에 들지 않는다.

| 항목 | 내용 | 상태 |
|---|---|---|
| ACC-0.4 | O8의 답과 O1의 기본값·기한이 문서에 적혔다 | 소유자 확인(2026-11-19) |
| ACC-0.5 | `pre-pivot` 태그가 있다 | 자동 시험으로 확인(2026-11-19) |

### 4.6 계약은 있고 구현은 아직인 것 (2단계 개선, 계약 변경 P2-C)

계약, 손 기준, 골격만 병합된 기능이다. 1절의 기능이 아니다: 동작은 물결 2의 구현 꾸러미가 넣고, 그때 1절에 `FS-…` ID를 붙인다. 골격 함수는 「이 단계에 없음」(`NotInThisStage`)을 답한다.

| 기능 | 계약 | 구현 꾸러미 | 지금 판에서 |
|---|---|---|---|
| 로컬 벤치 층: 공용 층 `<이름>.bench.toml`과 이 PC의 `<이름>.bench.local.toml`, 값마다의 층, 주소 없음 | [ADR 0057](../adr/0057-local-bench-layer.md), `hbs_bench.md` 33절, `hbs_files.md` 41절, `hbs_wire.md`·`hbs_cli.md`의 「P2-C」 | LB-N(안전 별도 검토), LB-G | 엔진과 명령줄의 몫은 LB-N이, 앱의 읽기와 보내기, 값마다의 층 표시, 「이 PC」 구역, 탐색의 `이 PC` 행은 LB-G가 넣었다([FS-DUT-11](#fs-dut-11)) |
| 실행 묶음: `*.suite.toml`, 묶음 범위, `stop_on`, `hbs run`·`check`·`plan`의 `--suite`, 여러 기록의 내보내기 | [ADR 0058](../adr/0058-run-suites.md), `hbs_bench.md` 34절, `hbs_plan.md`·`hbs_engine.md`·`hbs_cli.md`의 「P2-C」 | SUITE-N1(별도 검토, 구현함), SUITE-N2(구현함), SUITE-G(구현함) | 복호, 계획, 엔진, 기록(판 5의 묶음 멤버), 엔진 제어의 묶음 시작은 SUITE-N1이 넣었다([FS-EXE-10](#fs-exe-10)). 명령줄의 `--suite`, `FileKind::Suite`, 계획 글의 묶음 블록, 결과 줄의 묶음 줄, 여러 기록의 내보내기는 SUITE-N2가 넣었다. 앱의 탐색기, 실행 설정, 결과의 항목 묶음, 실행 패널의 머리와 끝 사실은 SUITE-G가 넣었다 |
| 계산 코드 명령: 제품 팩 `calc`(열둘), 출력 타입·따르는 차원·출처 `계산`, 손 계산 벡터 | [ADR 0059](../adr/0059-calc-code-commands.md), `hbs_bench.md` 35절, `hbs_catalog.md`의 「넓힌 코드 명령」·「계산 코드 명령 팩 `calc`」, `conformance.md`의 「손 계산 벡터」 | CALC-N1(별도 검토, 구현함), CALC-N2(구현함), CALC-G | 코드 명령 계약의 넓힘(출력 타입, 따르는 차원, 출처 `계산`과 근원, 묶음 D의 계산 출력과 `detail`, 콜백 거부)은 CALC-N1이 넣었다(FS-CMD-3). `packs\calc\`와 `hbs-cmd-calc.exe`, `hbs pack test`의 손 계산 벡터, 제품 자리의 확인, 앱 실행 폴더(`ops\build-app.*`)의 `packs\calc\bin\`은 CALC-N2가 넣었다(FS-CMD-4). 화면(결과 보기와 기록 걷기의 출처 칸과 근원, 명령 패널의 도움말 카드, 편집기의 완성)은 CALC-G가 넣었다(FS-CMD-4의 「화면」) |
| 기록 판 5 | `hbs_record.md`의 「기록 판 5」 | 위의 첫 구현 꾸러미가 판을 올린다 | 쓰는 판은 5다. 판은 한 번 올랐고 두 꾸러미의 멤버가 함께 판 5다: 계산 출처와 근원(CALC-N1), 벤치 층의 입력 `bench`·`bench_local`과 장비의 `layer`(LB-N), 묶음의 머리 `suite`, 입력 `suite`·`suite_scope`, 줄 `suite_stop`, 범위 `suite_setup`·`suite_teardown`, 흐름 `suite_setup_failed`, 돌지 않은 이유 `suite_stopped`(SUITE-N1) |

### 4.7 계약은 있고 구현은 아직인 것 (키보드 단축키, 계약 변경 KEY-C)

4.6절과 같은 꼴이다. 순수 크레이트 `hbs_keymap`은 KEY-N1이 구현했다(키 글자, 카탈로그, 파일의 행, 행의 판정, 유효 표와 충돌, 녹화 후보, 대기, 보이는 키). KEY-G1이 그것을 앱에 이었다: 작업공간의 `Keymap`(키 파일 읽기), 셸의 등록과 보이는 키와 대기 표시, 키트의 보호 다시 만들기, 조립의 카탈로그와 적용 함수, 기본 chord, 벤치 다시 실행 확인. KEY-G2가 키 편집기(설정 창의 범주 「키보드」와 녹화 창, 키 파일의 쓰기)를 구현했다. KEY-G3이 편집기·찾기 막대·완성의 키를 유효 표로 옮겼다. 앱의 동작은 아래 「지금 판에서」 그대로다. 요구는 UI-17~UI-20, 수용은 ACC-7.17~ACC-7.21이다.

| 기능 | 계약 | 구현 꾸러미 | 지금 판에서 |
|---|---|---|---|
| 사용자 키 파일과 유효 표: 로밍 앱 폴더의 `keymap.toml`(`[[bind]]`·`[[unbind]]`), 행의 판정, 기본 − unbind + bind와 잠긴 묶음, 충돌, 키를 보이는 모든 자리가 유효 표를 읽음 | [ADR 0064](../adr/0064-user-keymap-and-key-editor.md), `hbs_keymap.md`, `hbs_files.md` 42절, `hbs_workspace.md`·`hbs_shell.md`·`hbs_ui.md`·`hbstudio.md`의 KEY-C 절 | KEY-N1(별도 검토, 구현함), KEY-N2, KEY-G1(별도 검토, 구현함) | 시작에 기본 표와 잠긴 묶음을 등록하고, `keymap.toml`을 배경에서 읽어 그 유효 표를 적용 함수로 등록한다(`키: 키 파일 다시 읽기`, 문서로 저장한 뒤에도). 메뉴, 팔레트, 패널 아이콘, Help의 키 목록(출처와 함께)이 등록된 표를 읽는다. 쓸 수 없는 파일과 거절된 표는 알림으로 보인다. 편집기·찾기 막대·완성의 키도 기본 묶음이고 키 파일로 바꾼다(KEY-G3) |
| 여러 키 차례와 대기 표시: 기본 chord `Ctrl+K Ctrl+S`, `Ctrl+K Ctrl+O`, `Ctrl+K Ctrl+C` | `hbs_keymap.md` 9.4·12.4절, `ux.md` 7.1절 | KEY-G1(구현함), KEY-G3(구현함) | 세 chord가 기본 표에 있다(`Ctrl+K Ctrl+C`는 편집기의 동작으로 돈다). 상태 표시줄이 `다음 키 대기`와 `묶인 동작 없음`을 보이고 툴팁이 이어질 묶음을 든다 |
| 키 편집기: 설정 창의 범주 「키보드」, 찾기 둘, 충돌 거르기, 녹화(설정 창의 대화 상자 층, 잠긴 키는 녹화하지 않고 돈다), 기본값으로. 등록된 표만 키로 보인다 | `ux.md` 11절의 「키보드 범주」, `hbs_view_settings.md`의 KEY-C 절과 「꾸러미 KEY-G2」, `hbs_workspace.md`의 「KEY-G2가 정한 이름과 읽기」 | KEY-G2(별도 검토, 구현함) | 설정 창의 셋째 범주 「키보드」가 등록된 표의 행(출처, 충돌, 적용하지 않은 파일 행의 원문과 이유)을 보인다. 제목·id 찾기, 키로 찾기, [충돌만]과 `Alt+C`. 고른 행의 [키 바꾸기](행의 `Enter`), [키 더하기], [키 없애기], [기본값으로], 머리의 [모두 기본값으로](물음, 기본 답 취소)와 [키 파일 열기]. 녹화 창은 쓰기 전에 판정과 가려질 행을 보이고, 녹화 중 `Ctrl+Shift+F12`는 녹화되지 않고 안전 동작을 한 번 돌린다. 쓰기는 그 행의 바이트만 바꾸고, 디스크에서 바뀐 파일과 쓸 수 없는 파일에는 쓰지 않는다. 행의 문맥은 바꾸지 않는다. 실행 패널의 [정지]·[마지막 실행 다시]의 키 글자도 등록된 표에서 온다(J153). 실제 키보드의 녹화와 한글 입력기는 소유자 확인 필요 |
| 편집기·찾기 막대·완성의 키를 유효 표로 | `hbs_ui.md`의 KEY-C 절 3, `hbstudio.md`의 KEY-C 절, `hbs_keymap.md` 4·9.1·16절 | KEY-G3(구현함) | 편집기의 키는 등록된 묶음의 동작(`RunEditorAction`)이다: 글이 `Editor`·`EditorMenu`의, 찾기 막대가 세 찾기 문맥의 묶음을 받고 위젯은 상수 표를 훑지 않는다. 키 파일의 `bind`·`unbind`가 다른 동작처럼 적용되고(KEY-G1의 「편집기 키의 거절」은 없어졌다), 키 편집기의 편집기 행은 `기본`이며 녹화·없애기·기본값으로가 된다. 메뉴가 보이면 그 키가 글의 키보다 먼저다(파일의 행 차례와 상관없이). 문맥 메뉴의 클립보드 항목도 등록된 키를 보인다. 부품의 키는 고정이고 행이 없다. 조합 중에는 편집기의 키가 돌지 않는다 |
| 키와 장비 안전: 잠긴 `Ctrl+Shift+F12`(어느 문맥이든), 동작마다의 키 정책, 적용 뒤의 사후 확인(키트의 보호 포함)과 적용 실패의 끝내기 | [ADR 0065](../adr/0065-keys-and-bench-safety.md), `hbs_keymap.md` 5·6·12절, `hbstudio.md`의 KEY-C 절 2 | KEY-N1(구현함), KEY-G1(별도 검토, 구현함) | 안전 키는 잠긴 묶음이다. 적용 함수가 등록 뒤 키트의 보호까지 읽어 그 키를 다른 묶음이 쓰지 않는지 확인하고, 아니면 앞의 표로 돌아간다(그것도 실패하면 앱이 끝난다). 지금 시작할 대상이 벤치인 마지막 실행 다시는 키, 단추, 팔레트 어느 길이든 벤치 다시 실행 확인을 열고 [시작] 전에는 시작 요청을 보내지 않는다. 준비 중에 대상이 벤치로 바뀌어도 같다(J149). 잠긴 키는 편집기의 글, 찾기 막대의 두 칸, 보이는 메뉴에서도 안전 동작에 닿고, 그 키를 편집기 동작에 주는 행은 `잠긴 키`로 적용되지 않는다(KEY-G3) |

### 4.8 슬롯 시간 (계약 변경 SLOT-C, 구현함)

4.6절과 같은 꼴이다. step의 머리 줄 `slot W`, 순서 기대 `then`, 끝 읽기 `expect … at end`([ADR 0067](../adr/0067-slot-time-and-ordered-expectations.md))는 계약과 손 기준이 병합되었고 구현은 꾸러미 넷으로 나뉜다. 문법, 계획, 실행(엔진, 기록 판 6), CSV 변환, 화면이 구현되었다(SLOT-N1, SLOT-N2, SLOT-N3, SLOT-G).

| 기능 | 계약 | 구현 꾸러미 | 지금 판에서 |
|---|---|---|---|
| 문법: `slot W`, `then C`, `expect C at end`, 키워드 33개 | `hbs_script.md` 32절, `hbs_catalog.md`의 「SLOT-C」 | SLOT-N1 | 해석기가 세 꼴을 읽고 자리를 본다(`slot-not-first`, `then-needs-expect`, `at-end-needs-slot`). 표준 표기, 토큰, 삽입 규칙이 새 줄을 안다. 키워드 항목, 작성 목록, 완성이 `slot`과 `then`을 제자리에서 낸다. 작성 목록은 `slot` 줄 바로 아래에서 레벨 읽기의 끝 읽기 `expect … · at end`도 낸다(SLOT-G). 완성은 줄 끝 낱말(`at end`)을 내지 않는다 |
| 계획: 슬롯, 기준점(격자), 순서 기대의 열쇠, 끝 읽기, 결합 진단 일곱 | `hbs_plan.md`의 「SLOT-C」 | SLOT-N1 | `PlanStep::slot`, 창의 순서 기대(`WindowEntry::Ordered`), 일곱 진단(`slot-length`, `slot-overrun`, `then-other-source`, `then-needs-event`, `at-end-needs-level`, `ask-in-slot`, `operator-in-slot`), 계획 글의 `step_slot` 줄, 투영의 슬롯(길이, 기준점, 사슬 안의 시작, 표식)이 선다. SLOT-N1 때의 단계 거부 `not-in-this-stage`(판정 J177)는 SLOT-N2가 없앴다. 화면은 아래 행이다 |
| 실행: 기준점과 격자, E까지의 유지, 넘김의 경고, 자리 대기, 끝 읽기, 기록 판 6, 내보내기 판 3 | `hbs_engine.md`·`hbs_record.md`·`hbs_wire.md`의 「SLOT-C」 | SLOT-N2(별도 검토, 구현함) | 엔진이 슬롯을 돌린다: 기준점(`start`, `grid`, 넘김·끝 읽기·일시 정지 뒤), 격자의 다음 슬롯 준비(유지 앞), E까지의 유지, 넘김의 경고(판정과 종료 코드를 바꾸지 않음, 판정 J164), 순서 기대의 자리 대기(`within` 아래 포함), 끝 읽기, 슬롯 끝의 판정 줄과 `slot` 줄, 슬롯 안 일시 정지의 `paused_in_window`. 슬롯 줄의 판정 실패는 슬롯 끝에서 멈추고, 오류는 슬롯을 곧 끊어 정리로 간다(판정 J192). 테스트 밖(파일·묶음의 setup·teardown이 부른 그룹)의 넘김은 실행의 경고다. 기록 판 6(판 1~6을 읽음), 내보내기 판 3(열 `warnings`, JUnit 속성 `warning`), 줄 단위 내보내기 판 2(열 `notes`, `slot` 행), `hbs run`의 줄 `슬롯 시간 넘김`. 시뮬레이션은 가상 시계로 돈다(`hbs_cli`의 `tests/slot_run`). 벤치 실행은 다른 실행처럼 3단계 안전 관문 뒤다. 손 기준 `engine/cases.timeline`의 열두 사례를 그대로 견준다(일곱 사례는 회차 2에서 결정 7대로 고침, 판정 J189) |
| CSV 변환의 슬롯 꼴, 대응표 판 4 | `scenario-csv.md`의 「슬롯 시간과 순서 기대, 대응표 판 4」 | SLOT-N3(구현함) | `scenario-csv.md`의 「SLOT-N3 (구현)」. CSV의 슬롯은 `slot W` step과 순서 기대·끝 읽기로 바뀌고, 바꾼 테스트마다 `on fail continue`가 붙는다. 대응표 판 4 |
| 화면: 슬롯의 명목 구간과 실측, 넘김 표시 | 설계 6.10, `hbs_view_steps.md`·`hbs_view_diagram.md`·`hbs_view_results.md`·`hbs_view_run.md`의 「SLOT-G」 | SLOT-G(구현함) | 단계 보기: 슬롯 카드의 길이 칩(`명목 · 10 ms`, `격자 · …`), 고른 카드의 슬롯 레인(step 전체의 명목 구간, 창 레인과 같은 축, 격자의 잇는 표식, 끝 읽기의 표식), `slot` 줄 행과 그 계획 낱말, 순서 기대의 `k번째 사건`, `끝 읽기`. 다이어그램: `slot` 줄 행의 명목 막대(`SlotBar`, 기준 `슬롯 시작`, 격자), 구간 안의 순서 기대 줄과 막대 끝의 끝 읽기, 범례 `슬롯 (명목)`. 계획 보기는 명목만 그린다(측정이 아님). 실측과 넘김은 기록에서: 결과 보기의 테스트 행(판정 그대로, 곁에 `슬롯 시간 넘김`)과 넘긴 슬롯마다의 경고 행(`슬롯 시간 넘김 · 2 ms · 줄이 늦음`, 자리), 파일 범위의 넘김, 판정 줄 근거의 `k번째 사건`과 `끝 읽기 · E 뒤 2 ms에 요청`. 실행 패널의 끝 사실 행(`hbs run`의 줄 2f와 같은 사실). 판정 줄 없는 슬롯의 넘김도 보인다. 배치·레인·칩의 모양은 소유자 확인 필요 |

### 4.9 계약은 있고 구현은 아직인 것 (3단계 세션·집계·아티팩트·비밀, 계약 변경 P3-C1)

4.6절과 같은 꼴이다. 세션 자원, 집계 읽기, 아티팩트, 비밀과 가림([ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md), [ADR 0062](../adr/0062-secrets-and-masking.md))은 계약과 손 기준(`fixtures/s15/session/`)이 병합되었다. 선언과 언어는 P3-N1이 구현했다. 실행(엔진, 쌍둥이, 전송, 기록, 호스트)은 아직이다: 그 줄이 든 계획은 결합의 단계 거부 `not-in-this-stage`(`쓸 수 없음(이 단계에 없음)`)로 어느 대상에서도 시작하지 않고, 엔진도 그 계획을 받지 않는다(이중 방어).

| 기능 | 계약 | 구현 꾸러미 | 지금 판에서 |
|---|---|---|---|
| 타입 파일의 선언: 세션(`[session.<s>]`, `resides`, `ends`, `max_live`, `update`, 필드, `stopped_by`, 표 인자 `columns`), 집계 읽기 `aggregate = { of, over }`, 민감한 읽기 `sensitive`, `secret` 인자, 스트림의 `max_rate`, 동작과 세션의 `artifacts`, 쌍둥이의 세션과 집계 원시 | `hbs_catalog.md`·`hbs_schema.md`의 「P3-C1」 | P3-N1(구현함) | 복호기가 모든 키를 읽고 사례 마흔일곱의 지적(`session-stop-unfit`, `aggregate-invalid` 포함)을 낸다. 값은 `DeviceType::resources`다. 세션은 멤버 명령으로 카탈로그와 검색에 선다. 그룹의 `param NAME secret`은 비밀 인자다. 코드 명령과 드라이버 설정의 `secret`은 P3-C2·C4 |
| 언어: `update HANDLE ARGS`, 핸들 읽기 `h.state`·`h.<필드>`, `$secret.<이름>`, 키워드 34개 | `hbs_script.md` 33절, `hbs_plan.md`의 「P3-C1」 | P3-N1(구현함) | 해석기, 표준 꼴, 토큰, 삽입 규칙, 키워드 항목, 작성 목록(`update`와 세션의 `start` 행), 완성(세션, 핸들, `update` 인자, `state`와 필드, `$secret.`)이 새 꼴을 안다. 결합이 세션의 `start`·`update`·핸들 읽기·비밀을 묶고 진단 열하나(`handle-is-role`, `handle-not-session`, `update-not-allowed`, `session-never-finishes`, `session-max-live`, `attach-no-artifact`, `capture-lines-exceeded`, `secret-literal`, `secret-flow`, `table-file-missing`, `table-file-invalid`)를 낸다. 표 파일의 꼴 검사는 함수로 있고, 결합이 파일을 읽는 입력은 P3-C2다. 그 줄과 집계 읽기·민감한 읽기의 줄은 단계 거부다 |
| 실행: 세션의 시작·갱신·읽기·정지, 안전 계획, 집계의 근거와 판정 불가, 비밀의 저장소와 가림, 아티팩트, 기록 판 7 | ADR 0061·0062, P3-C2·C3·C4의 계약 | P3-N2, P3-N4, P3-N6 | 없음: 단계 거부 |

## 5. 수용 항목에서 기능으로

[수용 체크리스트](requirements.md#4-수용-체크리스트)의 항목마다 그것이 나오는 기능과 4절의 자리다. 1절의 검증 칸에서 모았다.

| 항목 | 기능과 자리 |
|---|---|
| ACC-0.1 | [FS-QLT-1](#fs-qlt-1) |
| ACC-0.2 | [FS-PRD-2](#fs-prd-2) |
| ACC-0.3 | [FS-QLT-1](#fs-qlt-1), [FS-QLT-2](#fs-qlt-2) |
| ACC-0.4 | 4.5절 |
| ACC-0.5 | 4.5절 |
| ACC-1.1 | [FS-HBT-6](#fs-hbt-6), [FS-EDT-1](#fs-edt-1) |
| ACC-1.2 | [FS-HBT-2](#fs-hbt-2) |
| ACC-1.3 | [FS-PCK-6](#fs-pck-6), [FS-QLT-4](#fs-qlt-4) |
| ACC-1.4 | [FS-HBT-1](#fs-hbt-1), [FS-HBT-6](#fs-hbt-6), [FS-HBT-7](#fs-hbt-7) |
| ACC-1.5 | [FS-HBT-4](#fs-hbt-4), [FS-ENG-2](#fs-eng-2), [FS-ENG-3](#fs-eng-3), [FS-ENG-4](#fs-eng-4) |
| ACC-1.6 | [FS-PRD-1](#fs-prd-1), [FS-ENG-1](#fs-eng-1), [FS-SIM-2](#fs-sim-2), [FS-EXE-1](#fs-exe-1), [FS-EXE-2](#fs-exe-2) |
| ACC-1.7 | [FS-EDT-1](#fs-edt-1), [FS-EDT-5](#fs-edt-5), [FS-EDT-12](#fs-edt-12), [FS-UI-9](#fs-ui-9) |
| ACC-1.8 | [FS-PCK-6](#fs-pck-6) |
| ACC-1.9 | [FS-TYP-1](#fs-typ-1), [FS-DUT-1](#fs-dut-1) |
| ACC-1.10 | [FS-HBT-5](#fs-hbt-5), [FS-SIM-1](#fs-sim-1), [FS-CHK-1](#fs-chk-1), [FS-EXE-3](#fs-exe-3) |
| ACC-2.1 | [FS-HBT-1](#fs-hbt-1), [FS-HBT-7](#fs-hbt-7), [FS-HBT-8](#fs-hbt-8) |
| ACC-2.2 | [FS-TYP-1](#fs-typ-1), [FS-TYP-11](#fs-typ-11), [FS-CMD-1](#fs-cmd-1), [FS-DUT-1](#fs-dut-1), [FS-DUT-2](#fs-dut-2) |
| ACC-2.3 | [FS-ENG-12](#fs-eng-12), [FS-EDT-1](#fs-edt-1) |
| ACC-2.4 | [FS-TYP-10](#fs-typ-10), [FS-CMD-2](#fs-cmd-2), [FS-SIM-5](#fs-sim-5), [FS-CHK-1](#fs-chk-1), [FS-CHK-2](#fs-chk-2) |
| ACC-2.5 | [FS-HBT-3](#fs-hbt-3), [FS-HBT-4](#fs-hbt-4), [FS-HBT-5](#fs-hbt-5), [FS-ENG-9](#fs-eng-9), [FS-SIM-1](#fs-sim-1), [FS-SIM-3](#fs-sim-3) |
| ACC-2.6 | [FS-PCK-1](#fs-pck-1), [FS-PCK-9](#fs-pck-9), [FS-CHK-3](#fs-chk-3) |
| ACC-2.7 | [FS-EDT-1](#fs-edt-1), [FS-EDT-2](#fs-edt-2), [FS-EDT-10](#fs-edt-10), [FS-UI-1](#fs-ui-1) |
| ACC-2.8 | [FS-PCK-6](#fs-pck-6) |
| ACC-2.9 | [FS-UI-3](#fs-ui-3), [FS-UI-10](#fs-ui-10), 4.4절 |
| ACC-2.10 | [FS-EDT-1](#fs-edt-1) |
| ACC-2.11 | [FS-EDT-11](#fs-edt-11) |
| ACC-2.12 | [FS-EDT-5](#fs-edt-5), [FS-UI-3](#fs-ui-3), [FS-UI-4](#fs-ui-4) |
| ACC-3.1 | [FS-ENG-6](#fs-eng-6) |
| ACC-3.2 | [FS-ENG-3](#fs-eng-3), [FS-ENG-4](#fs-eng-4) |
| ACC-3.3 | [FS-ENG-6](#fs-eng-6), [FS-ENG-13](#fs-eng-13) |
| ACC-3.4 | [FS-ENG-6](#fs-eng-6), [FS-ENG-14](#fs-eng-14) |
| ACC-3.5 | [FS-ENG-6](#fs-eng-6), [FS-ENG-14](#fs-eng-14) |
| ACC-3.6 | [FS-HBT-3](#fs-hbt-3), [FS-ENG-5](#fs-eng-5), [FS-ENG-9](#fs-eng-9) |
| ACC-3.7 | [FS-DUT-9](#fs-dut-9) |
| ACC-3.8 | [FS-ENG-13](#fs-eng-13) |
| ACC-3.9 | [FS-TYP-2](#fs-typ-2), [FS-TYP-3](#fs-typ-3), [FS-TYP-9](#fs-typ-9), [FS-PCK-5](#fs-pck-5), [FS-PCK-9](#fs-pck-9) |
| ACC-3.10 | [FS-PRD-1](#fs-prd-1), [FS-SIM-6](#fs-sim-6), [FS-EXE-6](#fs-exe-6), [FS-EXE-8](#fs-exe-8) |
| ACC-3.11 | [FS-DUT-4](#fs-dut-4), [FS-EDT-6](#fs-edt-6), [FS-EDT-7](#fs-edt-7), [FS-EDT-9](#fs-edt-9), [FS-CHK-5](#fs-chk-5) |
| ACC-3.12 | [FS-DEB-1](#fs-deb-1), [FS-DEB-2](#fs-deb-2), [FS-DEB-6](#fs-deb-6) |
| ACC-3.13 | [FS-PCK-6](#fs-pck-6), [FS-ENG-15](#fs-eng-15) |
| ACC-3.14 | [FS-UI-10](#fs-ui-10), 4.4절 |
| ACC-3.15 | [FS-TYP-12](#fs-typ-12), 4.3절 |
| ACC-3.16 | [FS-ENG-6](#fs-eng-6), [FS-ENG-14](#fs-eng-14) |
| ACC-3.17 | [FS-DUT-9](#fs-dut-9) |
| ACC-3.18 | [FS-ENG-6](#fs-eng-6) |
| ACC-3.19 | [FS-PCK-6](#fs-pck-6), [FS-ENG-14](#fs-eng-14) |
| ACC-3.20 | [FS-ENG-6](#fs-eng-6) |
| ACC-3.21 | [FS-TYP-1](#fs-typ-1), [FS-PCK-3](#fs-pck-3) |
| ACC-3.22 | [FS-TYP-8](#fs-typ-8), [FS-ENG-3](#fs-eng-3) |
| ACC-3.23 | [FS-ENG-9](#fs-eng-9) |
| ACC-3.24 | [FS-ENG-13](#fs-eng-13), [FS-ENG-14](#fs-eng-14) |
| ACC-3.25 | [FS-ENG-12](#fs-eng-12) |
| ACC-3.26 | [FS-ENG-12](#fs-eng-12) |
| ACC-3.27 | [FS-TYP-11](#fs-typ-11), [FS-ENG-3](#fs-eng-3) |
| ACC-3.28 | [FS-ENG-4](#fs-eng-4) |
| ACC-3.29 | [FS-ENG-6](#fs-eng-6) |
| ACC-3.30 | [FS-PCK-6](#fs-pck-6), [FS-ENG-14](#fs-eng-14) |
| ACC-4.1 | [FS-ENG-5](#fs-eng-5), [FS-ENG-7](#fs-eng-7), [FS-UI-2](#fs-ui-2) |
| ACC-4.2 | [FS-SIM-6](#fs-sim-6), [FS-UI-5](#fs-ui-5) |
| ACC-4.3 | [FS-TYP-2](#fs-typ-2), [FS-TYP-3](#fs-typ-3), [FS-TYP-4](#fs-typ-4), 4.3절 |
| ACC-4.4 | [FS-PRD-1](#fs-prd-1), [FS-ENG-5](#fs-eng-5), [FS-ENG-11](#fs-eng-11), [FS-ENG-15](#fs-eng-15), 4.3절 |
| ACC-4.5 | [FS-DUT-7](#fs-dut-7), [FS-DUT-8](#fs-dut-8), [FS-DUT-10](#fs-dut-10), [FS-UI-10](#fs-ui-10), 4.4절 |
| ACC-5.1 | [FS-ENG-6](#fs-eng-6), [FS-DEB-1](#fs-deb-1), [FS-DEB-2](#fs-deb-2), [FS-DEB-3](#fs-deb-3), [FS-DEB-4](#fs-deb-4) |
| ACC-5.2 | [FS-TYP-5](#fs-typ-5), [FS-TYP-6](#fs-typ-6), 4.3절 |
| ACC-5.3 | [FS-PCK-9](#fs-pck-9), [FS-CMD-3](#fs-cmd-3), 4.3절 |
| ACC-5.4 | [FS-PCK-8](#fs-pck-8), 4.3절 |
| ACC-5.5 | [FS-PCK-6](#fs-pck-6) |
| ACC-5.6 | [FS-PCK-4](#fs-pck-4), [FS-DEB-2](#fs-deb-2), [FS-UI-10](#fs-ui-10), 4.4절 |
| ACC-6.1 | [FS-AST-2](#fs-ast-2), [FS-AST-3](#fs-ast-3), [FS-AST-4](#fs-ast-4), [FS-AST-5](#fs-ast-5), [FS-AST-7](#fs-ast-7), 4.3절 |
| ACC-6.2 | [FS-AST-1](#fs-ast-1), [FS-AST-4](#fs-ast-4) |
| ACC-6.3 | [FS-AST-1](#fs-ast-1) |
| ACC-6.4 | [FS-AST-6](#fs-ast-6) |
| ACC-6.5 | [FS-AST-5](#fs-ast-5) |
| ACC-6.6 | [FS-UI-10](#fs-ui-10), 4.4절 |
| ACC-7.1 | [FS-PRD-2](#fs-prd-2) |
| ACC-7.2 | [FS-EXE-4](#fs-exe-4), [FS-UI-9](#fs-ui-9), [FS-QLT-3](#fs-qlt-3), 4.4절 |
| ACC-7.3 | 4.3절 |
| ACC-7.4 | 4.3절 |
| ACC-7.5 | [FS-ENG-1](#fs-eng-1), [FS-UI-4](#fs-ui-4), [FS-UI-8](#fs-ui-8), 4.2절, 4.4절 |
| ACC-7.6 | [FS-EDT-13](#fs-edt-13), 4.4절 |
| ACC-7.7 | [FS-EDT-14](#fs-edt-14), 4.4절 |
| ACC-7.8 | [FS-AST-8](#fs-ast-8) |
| ACC-7.9 | [FS-AST-8](#fs-ast-8), [FS-AST-9](#fs-ast-9) |
| ACC-7.10 | [FS-AST-9](#fs-ast-9), [FS-AST-10](#fs-ast-10) |
| ACC-7.11 | [FS-AST-11](#fs-ast-11), 4.4절 |
| ACC-7.12 | [FS-AST-10](#fs-ast-10) |
| ACC-7.13 | [FS-AST-12](#fs-ast-12) |
| ACC-7.14 | [FS-AST-13](#fs-ast-13), 4.3절 |
| ACC-7.15 | [FS-AST-14](#fs-ast-14) |
| ACC-7.16 | [FS-AST-9](#fs-ast-9), [FS-UI-6](#fs-ui-6) |
| ACC-7.17~7.21 | 4.7절 |
| ACC-7.22 | 4.4절 |
| ACC-7.23 | [FS-UI-8](#fs-ui-8) |
| ACC-7.24 | [FS-UI-8](#fs-ui-8) |
| ACC-7.25 | [FS-UI-8](#fs-ui-8) |
| ACC-7.26 | [FS-UI-4](#fs-ui-4), [FS-UI-8](#fs-ui-8) |
| ACC-7.27 | [FS-UI-8](#fs-ui-8) |
| ACC-7.28 | [FS-UI-8](#fs-ui-8), [FS-EDT-12](#fs-edt-12) |
| ACC-7.29 | [FS-UI-8](#fs-ui-8), 4.2절 |
| ACC-7.30 | [FS-EXE-11](#fs-exe-11) |
| ACC-7.31 | [FS-EXE-11](#fs-exe-11) |
| ACC-7.32 | [FS-DEB-2](#fs-deb-2), [FS-DEB-6](#fs-deb-6) |
| ACC-7.33 | [FS-EXE-12](#fs-exe-12) |
| ACC-7.34 | [FS-EXE-12](#fs-exe-12) |
| ACC-7.35 | [FS-EDT-16](#fs-edt-16) |
| ACC-7.36 | [FS-EXE-8](#fs-exe-8) |
| ACC-7.37 | [FS-UI-11](#fs-ui-11), [FS-EDT-5](#fs-edt-5) |
| ACC-7.38 | [FS-EDT-12](#fs-edt-12), [FS-UI-12](#fs-ui-12) |
| ACC-7.39 | 4.4절 |
| ACC-7.40 | [FS-DUT-6](#fs-dut-6) |
| ACC-7.41 | [FS-DUT-6](#fs-dut-6) |
| ACC-7.42 | [FS-DUT-6](#fs-dut-6) |
| ACC-7.43 | [FS-DUT-12](#fs-dut-12) |
| ACC-7.44 | [FS-DEB-9](#fs-deb-9) |
| ACC-7.45 | [FS-DEB-7](#fs-deb-7) |
| ACC-7.46 | [FS-EXE-6](#fs-exe-6), [FS-EXE-9](#fs-exe-9) |
| ACC-7.47 | [FS-DEB-1](#fs-deb-1) |
| ACC-7.48 | [FS-AST-5](#fs-ast-5) |
| ACC-7.49 | [FS-AST-15](#fs-ast-15) |
| ACC-7.50 | [FS-PCK-11](#fs-pck-11) |
| ACC-7.51 | 4.4절 |

[`hbs_adapter`]: ../architecture/code-map/io.md#hbs_adapter
[`hbs_agent`]: ../architecture/code-map/io.md#hbs_agent
[`hbs_assist`]: ../architecture/code-map/app.md#hbs_assist
[`hbs_bench`]: ../architecture/code-map/pure.md#hbs_bench
[`hbs_catalog`]: ../architecture/code-map/pure.md#hbs_catalog
[`hbs_cli`]: ../architecture/code-map/io.md#hbs_cli
[`hbs_cmd_calc`]: ../architecture/code-map/io.md#hbs_cmd_calc
[`hbs_control_mcp`]: ../architecture/code-map/io.md#hbs_control_mcp
[`hbs_debug`]: ../architecture/code-map/pure.md#hbs_debug
[`hbs_driver_gdb`]: ../architecture/code-map/io.md#hbs_driver_gdb
[`hbs_driver_std`]: ../architecture/code-map/io.md#hbs_driver_std
[`hbs_driver_t32`]: ../architecture/code-map/io.md#hbs_driver_t32
[`hbs_engine`]: ../architecture/code-map/pure.md#hbs_engine
[`hbs_engine_client`]: ../architecture/code-map/io.md#hbs_engine_client
[`hbs_files`]: ../architecture/code-map/io.md#hbs_files
[`hbs_knowledge_mcp`]: ../architecture/code-map/io.md#hbs_knowledge_mcp
[`hbs_link`]: ../architecture/code-map/io.md#hbs_link
[`hbs_machine_store`]: ../architecture/code-map/io.md#hbs_machine_store
[`hbs_plan`]: ../architecture/code-map/pure.md#hbs_plan
[`hbs_record`]: ../architecture/code-map/pure.md#hbs_record
[`hbs_rpc`]: ../architecture/code-map/io.md#hbs_rpc
[`hbs_run_store`]: ../architecture/code-map/io.md#hbs_run_store
[`hbs_runs`]: ../architecture/code-map/app.md#hbs_runs
[`hbs_schema`]: ../architecture/code-map/pure.md#hbs_schema
[`hbs_script`]: ../architecture/code-map/pure.md#hbs_script
[`hbs_shell`]: ../architecture/code-map/app.md#hbs_shell
[`hbs_sim`]: ../architecture/code-map/pure.md#hbs_sim
[`hbs_simhost`]: ../architecture/code-map/io.md#hbs_simhost
[`hbs_station`]: ../architecture/code-map/app.md#hbs_station
[`hbs_testkit`]: ../architecture/code-map/io.md#hbs_testkit
[`hbs_text`]: ../architecture/code-map/pure.md#hbs_text
[`hbs_transport`]: ../architecture/code-map/io.md#hbs_transport
[`hbs_ui`]: ../architecture/code-map/app.md#hbs_ui
[`hbs_view_bench`]: ../architecture/code-map/app.md#hbs_view_bench
[`hbs_view_command`]: ../architecture/code-map/app.md#hbs_view_command
[`hbs_view_conversation`]: ../architecture/code-map/app.md#hbs_view_conversation
[`hbs_view_diagram`]: ../architecture/code-map/app.md#hbs_view_diagram
[`hbs_view_dut`]: ../architecture/code-map/app.md#hbs_view_dut
[`hbs_view_explorer`]: ../architecture/code-map/app.md#hbs_view_explorer
[`hbs_view_monitor`]: ../architecture/code-map/app.md#hbs_view_monitor
[`hbs_view_packs`]: ../architecture/code-map/app.md#hbs_view_packs
[`hbs_view_problems`]: ../architecture/code-map/app.md#hbs_view_problems
[`hbs_view_results`]: ../architecture/code-map/app.md#hbs_view_results
[`hbs_view_review`]: ../architecture/code-map/app.md#hbs_view_review
[`hbs_view_run`]: ../architecture/code-map/app.md#hbs_view_run
[`hbs_view_settings`]: ../architecture/code-map/app.md#hbs_view_settings
[`hbs_view_source`]: ../architecture/code-map/app.md#hbs_view_source
[`hbs_view_steps`]: ../architecture/code-map/app.md#hbs_view_steps
[`hbs_view_welcome`]: ../architecture/code-map/app.md#hbs_view_welcome
[`hbs_wire`]: ../architecture/code-map/io.md#hbs_wire
[`hbs_workspace`]: ../architecture/code-map/app.md#hbs_workspace
[`hbstudio`]: ../architecture/code-map/app.md#hbstudio
