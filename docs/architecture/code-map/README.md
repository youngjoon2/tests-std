# 코드 지도: 색인

main `72ad54d`(`72ad54dc359b943dd1f20426fa46497c5d8f423b`) 기준이다(뒤의 병합이 바꾼 자리는 그 자리에 꾸러미와 main 커밋을 적었다. 후속 정리 꾸러미 FU의 몫은 main `2461e1b`까지, 남은 후속의 정리 FU3의 몫은 꾸러미 FU3-DOC이 main `7edf2ef`까지, 세 번째 블랙박스 검토 뒤의 고침 BB3-FIX의 몫은 꾸러미 BB3-FIX-DOC가 main `6756685e`까지, 외부 패키지의 소스를 저장소에 담은 VENDOR의 몫은 꾸러미 VENDOR-DOC가 main `6288a539`까지, UI/UX 리뷰(UXR) 물결 2와 3의 몫은 꾸러미 UXR-DOC2가 main `9531520`까지 맞췄다). 저장소의 뿌리 폴더, 크레이트 54개(53째 `hbs_cmd_calc`는 꾸러미 CALC-N2, 54째 도구 `hbs_gate`는 계약 꾸러미 E-C), 기능에서 코드로 가는 길, 자주 하는 변경을 고치는 법을 한 자리에 적는다. 규범이 아니라 지도다. 규범(설계, 계약, [ux.md](../../spec/ux.md), [requirements.md](../../spec/requirements.md))과 다르면 규범이 맞다.

| 지도 | 다루는 것 |
|---|---|
| README.md(이 파일) | 뿌리 폴더, 크레이트 54개의 표, 기능에서 코드로, 고치는 법 |
| [pure.md](pure.md) | 순수 계층 열: 파일마다의 모듈, 입구, 주의, 시험 |
| [io.md](io.md) | IO 계층, 창 없는 실행 파일, 시험 도구 `hbs_testkit`, 데이터 폴더 넷 |
| [app.md](app.md) | 모델 넷, UI 열여덟(키트, 셸, 뷰 열여섯), 조립 `hbstudio` |
| [../runtime.md](../runtime.md) | 실행 구조: 프로세스, 통로, 스레드, 흐름, 디스크 위의 상태, 설치 배치, 시계 |
| [기능 사양서](../../spec/functional-spec.md) | 구현된 기능마다 입구, 규칙과 한계, 검증 수준, 크레이트 |

세 지도의 크레이트 절은 `## <크레이트 이름>`이다. 그래서 `io.md#hbs_cli`처럼 크레이트 이름으로 링크한다. 세 지도와 실행 구조, 기능 사양서는 main `20eff48`의 트리로 썼다. 그 뒤의 코드 변경은 각 문서의 머리에 적은 꾸러미들이 그 자리에서 맞췄다.

## 1. 뿌리 폴더와 파일

"고치는 이"의 보호 경로는 [AGENTS.md](../../../AGENTS.md) 7절의 목록이다. 꾸러미는 범위 파일의 `protected` 줄이 정확히 적었을 때만 보호 경로를 고친다([workflow.md](../../process/workflow.md) 4절).

| 경로 | 든 것 | 고치는 이 | 자세한 곳 |
|---|---|---|---|
| `crates/` | 크레이트 54개(`hbs_*`와 `hbstudio`. 53째 `hbs_cmd_calc`는 꾸러미 CALC-N2, 54째 도구 `hbs_gate`는 계약 꾸러미 E-C). 크레이트마다 `src/`, `tests/`, 그리고 `Cargo.toml`. 순수 크레이트와 프로세스를 띄우는 크레이트는 자기 `clippy.toml`도 있다 | 꾸러미(범위 파일의 `path`). 모든 `Cargo.toml`과 `clippy.toml`은 보호 경로 | 2절, [pure.md](pure.md), [io.md](io.md), [app.md](app.md) |
| `packs/` | 제품 팩 둘: `std`(`packs/std/`: 매니페스트, 타입 여섯, CSV 대응표)와 `calc`(`packs/calc/`: 매니페스트와 손 계산 벡터. 그 프로그램 `bin/hbs-cmd-calc.exe`는 빌드가 짓는다, 꾸러미 CALC-N2) | 계약 변경 꾸러미. 한 바이트가 바뀌어도 팩 다이제스트(calc는 선언의 다이제스트)와 기준 파일이 함께 바뀐다 | [io.md](io.md#packsstd), [io.md](io.md#packscalc) |
| `templates/` | 기술 파일 템플릿 여덟, Python 참조 어댑터, 디버거 팩 템플릿 둘(`rsp_debugger`, `t32_debugger`: 앱 실행 폴더에서 그 드라이버가 함께 든다, 꾸러미 ONB-2), 환영 쪽 예제 프로젝트 | 계약 변경 꾸러미(손 다이제스트 `fixtures/s4/transport/templates.digests`) | [io.md](io.md#templates) |
| `conformance/` | 적합성 벡터 판 1(파일 일곱) | 계약 변경 꾸러미 | [io.md](io.md#conformance), [conformance.md](../../interfaces/conformance.md) |
| `fixtures/` | 손으로 만든 시험 데이터(`s1`~`s10`)와 그 규칙·주인의 표 `fixtures/README.md` | 계약 변경 꾸러미. 구현 꾸러미에게는 읽기 전용 | [fixtures/README.md](../../../fixtures/README.md), [io.md](io.md#fixtures) |
| `docs/` | 설계, 결정 기록, 계약, 규칙, 요구, 화면 기준, 절차, 사용 설명서, 이 지도 | `docs/design/`, `docs/adr/`, `docs/process/`는 보호 경로(주도 세션). `docs/interfaces/`는 계약 변경 꾸러미. 그 밖은 문서 꾸러미. 상태 칸(등록부, 수용 체크리스트, 결정 색인)은 주도 세션의 직접 커밋 | [docs/README.ko.md](../../README.ko.md) |
| `third-party/` | 제품 실행 파일이 링크하는 외부 패키지의 목록 `README.md`(이름, 판, 출처, 라이선스 식, 라이선스 파일)와 각 본문 `texts/<SHA-256 앞 16자리>.txt`. 앱 실행 폴더의 `notices\third-party\`로 옮겨진다 | 생성물: 손으로 고치지 않고 `tools/third-party.ps1`이 `vendor/`의 소스에서 쓴다. `Cargo.lock`이 링크되는 패키지나 판을 바꾸는 계약 꾸러미가 같은 커밋에서 `tools/vendor.ps1` 다음에 다시 쓴다(범위 파일의 `path third-party/**`, 판정 J79). gate의 `layers`가 목록과 본문을 본다 | [tools/README.md](../../../tools/README.md#third-party-licenses-toolsthird-partyps1-third-party), [runtime.md](../runtime.md#63-소스-빌드에서-실행-폴더로) 6.3절 |
| `vendor/` | `Cargo.lock`의 외부 패키지마다 폴더 `<이름>-<판>/` 하나(지을 때 636개: crates.io에서 598개, git 출처 여섯에서 38개)와 `.gitignore`(`!*`: 저장소의 무시 규칙이 닿지 않게). 작업공간을 `x86_64-pc-windows-msvc`로 빌드할 때 컴파일되는 패키지(309개)는 `cargo vendor`가 복사한 소스 그대로이고, 나머지(327개)는 `Cargo.toml`과 타깃마다 빈 대역 파일만 있다. 폴더마다 파일의 SHA-256을 적은 `.cargo-checksum.json`이 있다. cargo는 오프라인으로 이 폴더만 읽는다(`.cargo/config.toml`) | 생성물이고 보호 경로다. 손으로 고치지 않고 `tools/vendor.ps1`이 `Cargo.lock`과 cargo의 캐시에서 짓는다. 보호는 폴더 단위라 범위 파일의 `path vendor/**` 그 자체로만 고친다. `Cargo.lock`을 바꾸는 꾸러미가 같은 꾸러미에서 다시 짓는다(판정 J98). gate의 `vendor` 단계가 보고, 다른 트리 검사(형식, 링크, 훑기, 컴파일된 파일)는 이 폴더를 건너뛴다 | [tools/README.md](../../../tools/README.md#vendored-sources-toolsvendorps1-vendor-cargoconfigtoml), [ADR 0055](../../adr/0055-vendored-dependencies.md), [setup.md](../../process/setup.md) 6절과 12절 |
| `tools/` | gate(`tools/gate.ps1`, cmd.exe 진입점 `tools/gate.cmd`: 네이티브 gate `hbs-gate.exe`를 지어 돌린다, [ADR 0069](../../adr/0069-native-gate-for-allsigned-pcs.md)), 자체 시험, 빌드 토큰 스크립트(`tools/cargo.ps1`, `tools/cargo.cmd`), `vendor/`와 `.cargo/config.toml`을 짓는 `tools/vendor.ps1`, 외부 패키지 라이선스 목록을 다시 쓰는 `tools/third-party.ps1`, 정책(`tools/policy/`) | 보호 경로. 크레이트를 들이지 않는 정책 조정은 주도 세션의 직접 커밋 | [tools/README.md](../../../tools/README.md) |
| `ops/` | 셸 확인(`ops/env.ps1`, `ops/env.cmd`), 처음 준비(`ops/setup.cmd`), 꾸러미 worktree(`ops/worktree.ps1`), 앱 실행 폴더(`ops/build-app.ps1`, `ops/build-app.cmd`, 인자 `dev`는 개발 빌드. 디버거 드라이버는 그 템플릿 폴더에, 제품 팩의 프로그램은 그 팩 폴더에 넣는다), 배포 ZIP(`ops/package-app.ps1`, `ops/package-app.cmd`, 꾸러미 ONB-2), 커밋 hook의 원본(`ops/hooks/pre-commit`) | 보호 경로 | [setup.md](../../process/setup.md) |
| `Cargo.toml` | 작업공간: `members` 54개, 의존의 판, 산출물 정책 | 보호 경로. 크레이트를 들이는 계약 꾸러미 | [tools/README.md](../../../tools/README.md)의 "Adding a crate", "Artifact policy" |
| `Cargo.lock` | 잠근 의존 | 보호 경로 | [dependencies.md](../dependencies.md) |
| `rust-toolchain.toml` | 툴체인 판 `1.98.1`과 `rustfmt`, `clippy`. 호스트(msvc)는 정하지 못해 폴더별 override가 고른다 | 보호 경로 | [setup.md](../../process/setup.md) 4절 |
| `rustfmt.toml` | `edition = "2024"`, `newline_style = "Unix"` | 보호 경로 | |
| `clippy.toml` | 작업공간의 clippy 설정과 프로세스 띄우기 금지 목록 | 보호 경로 | [tools/README.md](../../../tools/README.md)의 "Forbidden APIs, process spawning and device communication" |
| `deny.toml` | cargo-deny의 라이선스와 출처 정책 | 보호 경로 | [dependencies.md](../dependencies.md) |
| `.cargo/config.toml` | `[net] offline = true`, MSVC 대상의 정적 C 런타임(`[target.'cfg(target_env = "msvc")']`의 `rustflags = ["-C", "target-feature=+crt-static"]`, 꾸러미 REV-CRT, main `a56b2e7`: 실행 파일이 VC++ 런타임과 UCRT의 DLL을 가져오지 않는다), crates.io와 `Cargo.lock`의 git 출처 여섯을 디렉터리 소스 `vendor/`로 바꿔 쥐는 `[source…]`. 빌드 작업 수는 여기에 없다: 여러 worktree 배치의 `-j 4`는 gate와 `tools\cargo.ps1`·`tools\cargo.cmd`가 넘긴다(꾸러미 ONB-1) | 보호 경로. `tools/vendor.ps1`이 `Cargo.lock`에서 짓고 손으로 고치지 않는다. gate의 `vendor` 단계가 그 글을 본다 | [setup.md](../../process/setup.md) 6절, [tools/README.md](../../../tools/README.md#vendored-sources-toolsvendorps1-vendor-cargoconfigtoml)의 "Vendored sources" |
| `.gitattributes` | `* -text`: git은 어떤 파일의 줄바꿈도 바꾸지 않는다 | 보호 경로 | [setup.md](../../process/setup.md) 3절 |
| `.gitignore` | `target/` | | |
| `AGENTS.md` | 구현·검토 에이전트의 규칙(역할 문서) | 주도 세션(보호 경로) | |
| `CLAUDE.md` | 주도 세션이 처음 읽는 것 | 주도 세션(보호 경로) | [lead.md](../../process/lead.md) |
| `README.md`, `README.ko.md` | 저장소 첫 화면(영어, 한국어) | 문서 꾸러미 | |
| `LICENSE-MIT`, `LICENSE-APACHE` | 저장소의 라이선스 `MIT OR Apache-2.0`의 두 본문. 제3자 출처의 파일은 그 `NOTICE.md`의 라이선스다 | 소유자의 결정([ADR 0048](../../adr/0048-license-mit-or-apache-2.0.md)) | 뿌리 [README](../../../README.md#license)의 「License」 |
| `target/`(커밋하지 않음) | 빌드 산출물과 모든 생성물: `target\debug\`, `target\release\`, 앱 실행 폴더 `target\app\`(`ops\build-app.*`), 배포 ZIP과 그 확인 사본 `target\dist\`(`ops\package-app.*`), 시험 폴더 `target\testkit\`, gate 자체 시험 `target\gate-selftest\`, `cargo.cmd`의 도우미 `target\hbs-tools\`, `setup.cmd`의 검사 파일 `target\hbs-setup\`, `tools\vendor.ps1`의 작업 폴더 `target\vendor-work\` | 아무도 커밋하지 않는다(git이 무시). 지우는 것은 `.\tools\cargo.ps1 clean` | [AGENTS.md](../../../AGENTS.md) 6절 |

조율 가지 `coord`(보드, 꾸러미 폴더)는 제품 저장소의 트리 밖이다. 이 PC에서는 `D:\hbstudio-wt\coord`에 있다([setup.md](../../process/setup.md) 2절, [workflow.md](../../process/workflow.md) 2절).

## 2. 크레이트 54개

뿌리 `Cargo.toml`의 `members` 전부다(52번째 `hbs_keymap`은 계약 변경 KEY-C가, 53번째 `hbs_cmd_calc`는 꾸러미 CALC-N2가, 54번째 도구 `hbs_gate`는 계약 꾸러미 E-C가 들였다). 계층은 `tools/policy/layers.json`의 `layer`이고 gate가 검사한다. 의존 규칙은 [overview.md](../overview.md) 3절(DR-1~DR-8), 책임의 규범은 [설계 11장](../../design/11-modules.md)이다. 실행 파일 칸의 "(시험)"은 시험만 쓰는 실행 파일이고, 견본은 `examples/`의 예제다.

| 크레이트 | 계층 | 책임 | 실행 파일 | 지도 | 계약 |
|---|---|---|---|---|---|
| `hbs_text` | 순수 | 무손실 핵: 원문, 물리 줄, 패치와 재해석, `LineId`, 상한 있는 이력, 판, 줄 비교 | | [pure.md](pure.md#hbs_text) | [hbs_text.md](../../interfaces/hbs_text.md) |
| `hbs_schema` | 순수 | 정확한 십진수, 단위와 차원, 값과 인자 타입, 효과 등급, 출처, 판정, 상태 낱말의 두 언어 짝 | | [pure.md](pure.md#hbs_schema) | [hbs_schema.md](../../interfaces/hbs_schema.md) |
| `hbs_script` | 순수 | `.hbt` 구문을 명령 지식 없이 해석, 조건 문법, 구조 편집 | | [pure.md](pure.md#hbs_script) | [hbs_script.md](../../interfaces/hbs_script.md) |
| `hbs_catalog` | 순수 | 레지스트리: 타입, 동작, 명령, 팩, 단위의 타입 있는 모델과 검색, 세대 id | | [pure.md](pure.md#hbs_catalog) | [hbs_catalog.md](../../interfaces/hbs_catalog.md) |
| `hbs_bench` | 순수 | 벤치, DUT 프로필(`extends`), 시뮬레이션 모델, 매니페스트, 기술 파일, 복호기, 템플릿 파서, 역할 해석, 한계, 안전 지문 | | [pure.md](pure.md#hbs_bench) | [hbs_bench.md](../../interfaces/hbs_bench.md) |
| `hbs_keymap` | 순수 | 키 글자, 닫힌 문맥, 동작의 키 정책과 카탈로그, 잠긴 묶음, 사용자 키 파일의 행, 유효 표와 충돌(KEY-N1이 구현. 부르는 쪽은 `hbs_workspace`, `hbs_shell`, `hbs_view_settings`, `hbstudio`: KEY-G1~G3) | | [pure.md](pure.md#hbs_keymap) | [hbs_keymap.md](../../interfaces/hbs_keymap.md) |
| `hbs_plan` | 순수 | 결합과 계획: 스키마에 인자 묶기, 바이트 범위 진단, 계획 IR, 정적 검사, 자원 관계, 편집 영향 | | [pure.md](pure.md#hbs_plan) | [hbs_plan.md](../../interfaces/hbs_plan.md) |
| `hbs_engine` | 순수 | IO 없는 실행 핵: 가드, 관측자, 판정 규칙, 자원, 안전 계획과 사다리, 디버그 제어 | | [pure.md](pure.md#hbs_engine) | [hbs_engine.md](../../interfaces/hbs_engine.md), [safety-gate.md](../../interfaces/safety-gate.md) |
| `hbs_record` | 순수 | 사건 모델, 판정 접기, 내보내기 | | [pure.md](pure.md#hbs_record) | [hbs_record.md](../../interfaces/hbs_record.md) |
| `hbs_sim` | 순수 | 쌍둥이 해석기, DUT 규칙, 가상 시간 | | [pure.md](pure.md#hbs_sim) | [hbs_sim.md](../../interfaces/hbs_sim.md) |
| `hbs_debug` | 순수 | 중단점, 조작, 재생 표, 실행 중 위치의 거울 | | [pure.md](pure.md#hbs_debug) | [hbs_debug.md](../../interfaces/hbs_debug.md) |
| `hbs_rpc` | IO | 자식 프로세스 규칙, 줄 단위 JSON-RPC, MCP 연결, 서버 루프, 기한 있는 대기, `SafeOnEof` | | [io.md](io.md#hbs_rpc) | [hbs_rpc.md](../../interfaces/hbs_rpc.md) |
| `hbs_wire` | IO | 장비 프로토콜, 제어 프로토콜, 기록 줄, 지식 스냅샷, AI 조작의 타입 있는 모양. 전송 필드 이름은 여기에만 있다 | | [io.md](io.md#hbs_wire) | [hbs_wire.md](../../interfaces/hbs_wire.md) |
| `hbs_files` | IO | TOML 코덱(범위 포함), 팩 발견과 적재, 다이제스트, 이미지 구간 판독기 | | [io.md](io.md#hbs_files) | [hbs_files.md](../../interfaces/hbs_files.md) |
| `hbs_run_store` | IO | 프로젝트의 기록 폴더 | | [io.md](io.md#hbs_run_store) | [hbs_run_store.md](../../interfaces/hbs_run_store.md) |
| `hbs_machine_store` | IO | PC 단위 저장: 신뢰 기록, 허가, 장비 잠금, 통전 기록부 | | [io.md](io.md#hbs_machine_store) | [hbs_machine_store.md](../../interfaces/hbs_machine_store.md) |
| `hbs_link` | IO | 어댑터 호스팅(`CheckedCall`만 받는다), 적합성 세션과 판정, 코드 명령 연결 | | [io.md](io.md#hbs_link) | [hbs_link.md](../../interfaces/hbs_link.md), [conformance.md](../../interfaces/conformance.md) |
| `hbs_engine_client` | IO | 모델 계층이 엔진에 닿는 유일한 길 | | [io.md](io.md#hbs_engine_client) | [hbs_engine_client.md](../../interfaces/hbs_engine_client.md) |
| `hbs_adapter` | IO | 제품 어댑터 런타임(EOF 감시, 시각 찍기, credit) | `hbs-adapter-rig.exe`(시험) | [io.md](io.md#hbs_adapter) | [hbs_adapter.md](../../interfaces/hbs_adapter.md) |
| `hbs_transport` | IO | TCP, 시리얼, HID, DLL 적재. 얇은 통신 trait | | [io.md](io.md#hbs_transport) | [hbs_transport.md](../../interfaces/hbs_transport.md) |
| `hbs_agent` | IO | ACP 클라이언트와 변경 제안 | | [io.md](io.md#hbs_agent) | [hbs_agent.md](../../interfaces/hbs_agent.md) |
| `hbs_knowledge_mcp` | IO | 조회 전용 지식 통로(에이전트가 띄우는 MCP 서버) | `hbs_knowledge_mcp.exe` | [io.md](io.md#hbs_knowledge_mcp) | [hbs_knowledge_mcp.md](../../interfaces/hbs_knowledge_mcp.md) |
| `hbs_control_mcp` | IO | AI 조작 통로: 에이전트가 띄우는 stdio MCP 서버와 대화마다의 이름 있는 파이프의 앱 쪽 끝. 판단은 앱이 한다 | `hbs_control_mcp.exe` | [io.md](io.md#hbs_control_mcp) | [hbs_control_mcp.md](../../interfaces/hbs_control_mcp.md) |
| `hbs_cli` | 실행 파일 | 엔진과 명령줄. 앱이 부리는 엔진(`hbs.exe engine`)과 CI 실행기가 같은 실행 파일이다 | `hbs.exe`(예제 `approval_session`) | [io.md](io.md#hbs_cli) | [hbs_cli.md](../../interfaces/hbs_cli.md) |
| `hbs_simhost` | 실행 파일 | 시뮬레이터 호스트 | `hbs-sim.exe`, `hbs-sim-faults.exe`(시험) | [io.md](io.md#hbs_simhost) | [hbs_sim.md](../../interfaces/hbs_sim.md) 17~31절 |
| `hbs_driver_std` | 실행 파일 | 기술 파일 실행기 | `hbs-driver-std.exe` | [io.md](io.md#hbs_driver_std) | [hbs_driver_std.md](../../interfaces/hbs_driver_std.md) |
| `hbs_cmd_calc` | 실행 파일 | 제품 팩 `calc`의 계산 코드 명령 프로그램(꾸러미 CALC-N2) | `hbs-cmd-calc.exe` | [io.md](io.md#hbs_cmd_calc) | [hbs_catalog.md](../../interfaces/hbs_catalog.md#계산-코드-명령-팩-calc-계약-변경-p2-c-adr-0059) 「계산 코드 명령 팩 `calc`」 |
| `hbs_driver_gdb` | 실행 파일 | GDB RSP 드라이버 | `hbs-driver-gdb.exe` | [io.md](io.md#hbs_driver_gdb) | [hbs_driver_gdb.md](../../interfaces/hbs_driver_gdb.md) |
| `hbs_driver_t32` | 실행 파일 | TRACE32 드라이버 | `hbs-driver-t32.exe` | [io.md](io.md#hbs_driver_t32) | [hbs_driver_t32.md](../../interfaces/hbs_driver_t32.md) |
| `hbstudio` | 실행 파일(gpui를 씀) | 조립만: 모델과 뷰를 묶고, 명령과 키를 등록하고, 창을 띄운다(창을 여는 한 곳 `app_window::open`이 바깥 모서리를 각지게 묻는다, [ADR 0049](../../adr/0049-square-window-corners.md)) | `hbstudio.exe`(견본 `studio_measure`, 장면 창 `uix_scenes`) | [app.md](app.md#hbstudio) | [hbstudio.md](../../interfaces/hbstudio.md) |
| `hbs_workspace` | 모델 | 문서, 판, 선택, 파일 IO, 파생 계획, 레지스트리 공급, 설정 | | [app.md](app.md#hbs_workspace) | [hbs_workspace.md](../../interfaces/hbs_workspace.md) |
| `hbs_station` | 모델 | 엔진 세션, 장비, 무장, 모니터, 수동 조작 | | [app.md](app.md#hbs_station) | [hbs_station.md](../../interfaces/hbs_station.md) |
| `hbs_runs` | 모델 | 실행 제어, 결과, 디버그 연결 | | [app.md](app.md#hbs_runs) | [hbs_runs.md](../../interfaces/hbs_runs.md) |
| `hbs_assist` | 모델 | 대화, 제안 검토, AI 조작의 카드와 통로 | | [app.md](app.md#hbs_assist) | [hbs_assist.md](../../interfaces/hbs_assist.md) |
| `hbs_ui` | UI | 위젯 키트와 테마: 실은 글꼴·입체감·구역, 편집기 위젯, 목록·표·트리, 나뉜 고르기, 토글, 모달, 메뉴, 띠 그래프 같은 [부품](app.md#키트의-부품) | (견본 `gallery`) | [app.md](app.md#hbs_ui) | [hbs_ui.md](../../interfaces/hbs_ui.md) |
| `hbs_shell` | UI | 창, dock, 패널 등록, 키맵, 문서 탭, 명령 팔레트, 배치 저장 | | [app.md](app.md#hbs_shell) | [hbs_shell.md](../../interfaces/hbs_shell.md) |
| `hbs_view_source` | UI | 원문 보기, 패널 `개요`, 읽기 전용 변환 보기 | (견본 `measure`) | [app.md](app.md#hbs_view_source) | [hbs_view_source.md](../../interfaces/hbs_view_source.md) |
| `hbs_view_steps` | UI | 단계 카드 보기 | | [app.md](app.md#hbs_view_steps) | [hbs_view_steps.md](../../interfaces/hbs_view_steps.md) |
| `hbs_view_diagram` | UI | 한 테스트 문서의 정적 계획 다이어그램 | | [app.md](app.md#hbs_view_diagram) | [hbs_view_diagram.md](../../interfaces/hbs_view_diagram.md) |
| `hbs_view_explorer` | UI | 프로젝트 패널의 테스트·명령·DUT 프로필 트리와 폴더 보기 | | [app.md](app.md#hbs_view_explorer) | [hbs_view_explorer.md](../../interfaces/hbs_view_explorer.md) |
| `hbs_view_command` | UI | 오른쪽 `명령` 패널과 구조 편집 대화 상자 | | [app.md](app.md#hbs_view_command) | [hbs_view_command.md](../../interfaces/hbs_view_command.md) |
| `hbs_view_problems` | UI | 아래 `문제` 패널 | | [app.md](app.md#hbs_view_problems) | [hbs_view_problems.md](../../interfaces/hbs_view_problems.md) |
| `hbs_view_settings` | UI | 설정 창(둘째 창)의 내용 | | [app.md](app.md#hbs_view_settings) | [hbs_view_settings.md](../../interfaces/hbs_view_settings.md) |
| `hbs_view_bench` | UI | 벤치 패널과 벤치 쪽, 벤치 설정 마법사, 무장·허가 대화상자, AI 벤치 실행 확인 | | [app.md](app.md#hbs_view_bench) | [hbs_view_bench.md](../../interfaces/hbs_view_bench.md) |
| `hbs_view_dut` | UI | DUT 프로필 쪽과 새 프로젝트 마법사 | | [app.md](app.md#hbs_view_dut) | [hbs_view_dut.md](../../interfaces/hbs_view_dut.md) |
| `hbs_view_packs` | UI | 팩 관리자와 팩 확인 창의 글 | | [app.md](app.md#hbs_view_packs) | [hbs_view_packs.md](../../interfaces/hbs_view_packs.md) |
| `hbs_view_monitor` | UI | 관측 표의 값·출처·원천·시계와 구간·나이 열, 레벨 띠, 선택 상세와 수동 조작 | | [app.md](app.md#hbs_view_monitor) | [hbs_view_monitor.md](../../interfaces/hbs_view_monitor.md) |
| `hbs_view_run` | UI | 실행·디버그 패널과 실행 설정 대화상자 | | [app.md](app.md#hbs_view_run) | [hbs_view_run.md](../../interfaces/hbs_view_run.md) |
| `hbs_view_results` | UI | 실행 이력, 선택한 기록·증거, JUnit XML·CSV·줄 CSV 내보내기 메뉴 | | [app.md](app.md#hbs_view_results) | [hbs_view_results.md](../../interfaces/hbs_view_results.md) |
| `hbs_view_conversation` | UI | 대화 이력·입력과 AI 조작 카드 | | [app.md](app.md#hbs_view_conversation) | [hbs_view_conversation.md](../../interfaces/hbs_view_conversation.md) |
| `hbs_view_review` | UI | 변경 조각별 원본·제안 줄 비교와 확인 | | [app.md](app.md#hbs_view_review) | [hbs_view_review.md](../../interfaces/hbs_view_review.md) |
| `hbs_view_welcome` | UI | 가운데의 `환영` 쪽 | | [app.md](app.md#hbs_view_welcome) | [hbs_view_welcome.md](../../interfaces/hbs_view_welcome.md) |
| `hbs_testkit` | 개발 전용(dev 의존으로만) | 한도 있는 감독기, 원문 fixture로 답하는 결함 상대, 가짜 GDB 상대, 대역 디버거 DLL | `hbs-peer.exe`(시험), `hbs_testkit.dll`(시험) | [io.md](io.md#hbs_testkit) | [hbs_testkit.md](../../interfaces/hbs_testkit.md) |
| `hbs_gate` | 도구(제품 아님) | 네이티브 gate: `tools\gate.ps1`의 단계가 하나씩 옮겨 온다(꾸러미 E-1 뒤 `inputs`, `toolchain`, `paths`, `format`). 옮기지 않은 단계가 남으면 `[gate] INCOMPLETE`로 끝난다. `tools\gate.cmd`가 지어 돌리고, `tools\gate.ps1`도 지어 앞 단계를 맡긴다 | `hbs-gate.exe` | [io.md](io.md#hbs_gate) | [ADR 0069](../../adr/0069-native-gate-for-allsigned-pcs.md), [tools/README.md](../../../tools/README.md)의 "Gate stages" |

- 실행 파일은 모두 서로를 PATH가 아니라 자리로 찾는다. 설치 배치와 찾는 규칙은 [runtime.md](../runtime.md#62-설치-배치와-찾는-규칙) 6.2절이다.
- 계약 번호와 그 상태(골격 병합, 동결)는 [접점 등록부](../interfaces.md)에 있다. 지도의 크레이트 절 머리에도 계약 번호가 있다.

## 3. 기능에서 코드로

[기능 사양서](../../spec/functional-spec.md) 1절의 영역 열다섯마다, 기능(`FS-<영역>-<번호>`)을 묶어 주된 크레이트와 그 일을 하는 파일을 적는다. 147개 기능이 모두 한 행에 한 번씩 든다. 파일은 셋까지만 적었다. 나머지 파일과 시험은 지도 칸의 절에 있고, 기능의 입구·한계·검증 수준은 기능 사양서의 그 ID에 있다. 사람의 동작 하나가 프로세스를 넘어 가는 길은 [runtime.md](../runtime.md#4-주요-흐름) 4절이다.

### 3.1 제품 (PRD)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| 테스트를 직접 실행하는 한 경로 (FS-PRD-1) | `hbs_cli`, `hbs_plan` | `crates/hbs_cli/src/run.rs`, `crates/hbs_cli/src/session.rs`, `crates/hbs_plan/src/build.rs` | [io.md](io.md#hbs_cli), [pure.md](pure.md#hbs_plan) |
| 옛 이름과 옛 어휘의 훑기 (FS-PRD-2) | 없음(gate) | `tools/gate.ps1`, `tools/policy/names.json` | [tools/README.md](../../../tools/README.md) |

### 3.2 장비 타입과 드라이버 (TYP)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| 장비 타입 정의와 벤더 동작 (FS-TYP-1, FS-TYP-10) | `hbs_catalog` | `crates/hbs_catalog/src/decode.rs`, `crates/hbs_catalog/src/vendor.rs`, `crates/hbs_engine/src/guard.rs` | [pure.md](pure.md#hbs_catalog), [pure.md](pure.md#hbs_engine) |
| 기술 파일 드라이버와 템플릿 (FS-TYP-2, FS-TYP-3) | `hbs_driver_std`, `hbs_bench` | `crates/hbs_driver_std/src/driver.rs`, `crates/hbs_bench/src/descriptor.rs`, `templates/scpi_supply/supply.driver.toml` | [io.md](io.md#hbs_driver_std), [pure.md](pure.md#hbs_bench), [io.md](io.md#templates) |
| 바이트 통신과 디버거 드라이버 (FS-TYP-4~6) | `hbs_transport`, `hbs_driver_gdb`, `hbs_driver_t32` | `crates/hbs_transport/src/lib.rs`, `crates/hbs_driver_gdb/src/session.rs`, `crates/hbs_driver_t32/src/operations.rs` | [io.md](io.md#hbs_transport), [io.md](io.md#hbs_driver_gdb), [io.md](io.md#hbs_driver_t32) |
| 탐색과 탐침 (FS-TYP-7, FS-TYP-12) | `hbs_cli` | `crates/hbs_cli/src/bench/discovery.rs`, `crates/hbs_cli/src/bench/mod.rs`, `crates/hbs_cli/src/probe_report.rs` | [io.md](io.md#hbs_cli) |
| 열기 신원과 정격 교집합 (FS-TYP-8, FS-TYP-11) | `hbs_bench` | `crates/hbs_bench/src/identity.rs`, `crates/hbs_bench/src/wiring.rs` | [pure.md](pure.md#hbs_bench) |
| 능력별 검증 수준 (FS-TYP-9) | `hbs_link`, `hbs_machine_store` | `crates/hbs_link/src/conformance/judgment.rs`, `crates/hbs_machine_store/src/write.rs`, `crates/hbs_view_packs/src/manager.rs` | [io.md](io.md#hbs_link), [io.md](io.md#hbs_machine_store), [app.md](app.md#hbs_view_packs) |

### 3.3 팩과 플러그인 (PCK)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| 팩 매니페스트와 팩의 자리 (FS-PCK-1, FS-PCK-2) | `hbs_bench`, `hbs_files` | `crates/hbs_bench/src/manifest.rs`, `crates/hbs_files/src/discover.rs`, `crates/hbs_bench/src/project.rs` | [pure.md](pure.md#hbs_bench), [io.md](io.md#hbs_files) |
| 신뢰 기록, 팩 관리자, `hbs pack enable`·`dev`·`disable`·`list`·`digest`·`install` (FS-PCK-3, FS-PCK-4, FS-PCK-10) | `hbs_machine_store`, `hbs_view_packs`, `hbs_cli` | `crates/hbs_machine_store/src/write.rs`, `crates/hbs_view_packs/src/manager.rs`, `crates/hbs_cli/src/packs/trust.rs`, `crates/hbs_cli/src/packs/install.rs` | [io.md](io.md#hbs_machine_store), [app.md](app.md#hbs_view_packs), [io.md](io.md#hbs_cli) |
| 팩 zip 설치와 기대 다이제스트 ([ADR 0060](../../adr/0060-pack-install-ux-and-zip.md)) | `hbs_files`, `hbs_cli`, `hbs_wire` | `crates/hbs_files/src/executable_pack/archive.rs`, `crates/hbs_cli/src/packs/management.rs`, `crates/hbs_wire/src/bodies/packs.rs` | [io.md](io.md#hbs_files), [io.md](io.md#hbs_cli), [io.md](io.md#hbs_wire) |
| 적합성 시험과 참조 팩 (FS-PCK-5, FS-PCK-8, FS-PCK-9) | `hbs_link`, `hbs_cli` | `crates/hbs_link/src/conformance/runner.rs`, `crates/hbs_cli/src/packs/testing.rs`, `templates/python_relay/adapter.py`. RSP 디버거 팩의 가상 타깃: `crates/hbs_link/src/conformance/peer_rsp.rs`, `crates/hbs_link/src/conformance/runner/rsp.rs`, `crates/hbs_bench/src/descriptor/rsp.rs`, `crates/hbs_plan/src/descriptor/rsp.rs` | [io.md](io.md#hbs_link), [io.md](io.md#hbs_cli), [io.md](io.md#templates) |
| 앱에서 이어지는 팩의 검사·허용, 허용 뒤 바뀐 파일, 적합성 시험 (FS-PCK-11) | `hbs_view_packs`, `hbs_cli` | `crates/hbs_view_packs/src/conformance.rs`, `crates/hbs_cli/src/packs/management.rs`, `crates/hbs_cli/src/bench/interactive.rs`(시험의 스레드 `hbs-pack-test`) | [app.md](app.md#hbs_view_packs), [io.md](io.md#hbs_cli) |
| 장비 프로토콜과 argv 띄우기 (FS-PCK-6, FS-PCK-7) | `hbs_wire`, `hbs_rpc` | `crates/hbs_wire/src/device.rs`, `crates/hbs_rpc/src/device.rs`, `crates/hbs_rpc/src/process.rs` | [io.md](io.md#hbs_wire), [io.md](io.md#hbs_rpc) |

### 3.4 명령 (CMD)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| 레지스트리 스냅샷, 명령 정의, 그룹 (FS-CMD-1, FS-CMD-2) | `hbs_catalog`, `hbs_script` | `crates/hbs_catalog/src/registry.rs`, `crates/hbs_catalog/src/group.rs`, `crates/hbs_plan/src/expand.rs` | [pure.md](pure.md#hbs_catalog), [pure.md](pure.md#hbs_plan) |
| 코드 명령 (FS-CMD-3) | `hbs_link`, `hbs_engine` | `crates/hbs_link/src/command.rs`, `crates/hbs_engine/src/command.rs`, `crates/hbs_cli/src/packs/command/host.rs` | [io.md](io.md#hbs_link), [pure.md](pure.md#hbs_engine), [io.md](io.md#hbs_cli) |
| 계산 코드 명령 팩 `calc`와 손 계산 벡터 (꾸러미 CALC-N2) | `hbs_cmd_calc`, `hbs_cli`, `hbs_files` | `crates/hbs_cmd_calc/src/calc.rs`, `crates/hbs_cmd_calc/src/serve.rs`, `crates/hbs_cli/src/packs/command_vectors.rs`, `crates/hbs_files/src/product.rs`, `packs/calc/pack.toml` | [io.md](io.md#hbs_cmd_calc), [io.md](io.md#packscalc), [io.md](io.md#hbs_cli) |

### 3.5 DUT 프로필과 벤치 (DUT)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| DUT 프로필, 벤치 파일, 프로젝트 (FS-DUT-1~3) | `hbs_bench`, `hbs_files` | `crates/hbs_bench/src/dut_file.rs`, `crates/hbs_bench/src/bench.rs`, `crates/hbs_files/src/project.rs` | [pure.md](pure.md#hbs_bench), [io.md](io.md#hbs_files) |
| DUT·벤치·대상 고르기와 프로필 여럿 (FS-DUT-4, FS-DUT-5) | `hbstudio`, `hbs_cli` | `crates/hbstudio/src/assembly_selection.rs`, `crates/hbs_workspace/src/context.rs`, `crates/hbs_cli/src/profiles.rs` | [app.md](app.md#hbstudio), [app.md](app.md#hbs_workspace), [io.md](io.md#hbs_cli) |
| 벤치 설정 마법사와 설정 항목 보기 (FS-DUT-6~8) | `hbs_view_bench`, `hbs_view_dut` | `crates/hbs_view_bench/src/setup.rs`, `crates/hbs_view_bench/src/editor.rs`, `crates/hbs_view_dut/src/lib.rs` | [app.md](app.md#hbs_view_bench), [app.md](app.md#hbs_view_dut) |
| 무인 실행 허가의 목록과 거두기 (FS-DUT-12) | `hbs_view_bench`, `hbs_station`, `hbs_cli` | `crates/hbs_view_bench/src/permit_list.rs`, `crates/hbs_station/src/permits.rs`, `crates/hbs_cli/src/permits.rs`(`manage`) | [app.md](app.md#hbs_view_bench), [app.md](app.md#hbs_station), [io.md](io.md#hbs_cli) |
| 장비 잠금, 통전 기록부, 벤치 패널 (FS-DUT-9, FS-DUT-10) | `hbs_machine_store`, `hbs_view_bench` | `crates/hbs_machine_store/src/write.rs`, `crates/hbs_cli/src/machine.rs`, `crates/hbs_view_bench/src/lib.rs` | [io.md](io.md#hbs_machine_store), [io.md](io.md#hbs_cli), [app.md](app.md#hbs_view_bench) |
| 벤치의 로컬 층 (FS-DUT-11) | `hbs_bench`, `hbs_files`, `hbs_cli`, 앱의 `hbs_workspace`, `hbs_view_bench`, `hbs_view_explorer` | `crates/hbs_bench/src/local.rs`, `crates/hbs_files/src/bench_layers.rs`, `crates/hbs_cli/src/bench/layers.rs`, `crates/hbs_workspace/src/bench_pins.rs`, `crates/hbs_workspace/src/bench_local.rs`, `crates/hbs_view_bench/src/editor.rs`, `crates/hbs_view_bench/src/rows.rs` | [pure.md](pure.md#hbs_bench), [io.md](io.md#hbs_files), [io.md](io.md#hbs_cli), [app.md](app.md#hbs_workspace), [app.md](app.md#hbs_view_bench) |

### 3.6 스크립트 형식 (HBT)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| 해석, 단위, 진단 (FS-HBT-1, FS-HBT-2, FS-HBT-7) | `hbs_script`, `hbs_schema` | `crates/hbs_script/src/parse.rs`, `crates/hbs_script/src/kind.rs`, `crates/hbs_schema/src/unit.rs` | [pure.md](pure.md#hbs_script), [pure.md](pure.md#hbs_schema) |
| 판정 줄과 창, setup과 teardown, 판정 여덟 (FS-HBT-3~5) | `hbs_engine`, `hbs_record` | `crates/hbs_plan/src/observe.rs`, `crates/hbs_engine/src/judge.rs`, `crates/hbs_record/src/fold.rs` | [pure.md](pure.md#hbs_plan), [pure.md](pure.md#hbs_engine), [pure.md](pure.md#hbs_record) |
| 무손실 형식과 표준 표기 (FS-HBT-6, FS-HBT-8) | `hbs_text`, `hbs_cli` | `crates/hbs_text/src/buffer.rs`, `crates/hbs_script/src/standard.rs`, `crates/hbs_cli/src/fmt.rs` | [pure.md](pure.md#hbs_text), [pure.md](pure.md#hbs_script), [io.md](io.md#hbs_cli) |
| 사람에게 묻는 줄 (FS-HBT-9) | `hbs_script`, `hbs_plan` | `crates/hbs_script/src/node.rs`, `crates/hbs_engine/src/walk.rs`, `crates/hbs_cli/src/run_bridge/person.rs` | [pure.md](pure.md#hbs_script), [pure.md](pure.md#hbs_engine), [io.md](io.md#hbs_cli) |

### 3.7 엔진과 안전 (ENG)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| 명령줄의 공통 몫 (FS-ENG-1) | `hbs_cli` | `crates/hbs_cli/src/main.rs`, `crates/hbs_cli/src/command.rs`, `crates/hbs_cli/src/install.rs` | [io.md](io.md#hbs_cli) |
| 실행 핵, 가드, 사전 조건, 시계, 디버거 영역과 이미지 (FS-ENG-2~4, FS-ENG-9, FS-ENG-12) | `hbs_engine`, `hbs_files` | `crates/hbs_engine/src/engine.rs`, `crates/hbs_engine/src/guard.rs`, `crates/hbs_files/src/image.rs` | [pure.md](pure.md#hbs_engine), [io.md](io.md#hbs_files) |
| 무장과 무인 실행 허가 (FS-ENG-5, FS-ENG-11) | `hbs_engine`, `hbs_machine_store` | `crates/hbs_engine/src/arming.rs`, `crates/hbs_view_bench/src/approval.rs`, `crates/hbs_machine_store/src/write.rs` | [pure.md](pure.md#hbs_engine), [app.md](app.md#hbs_view_bench), [io.md](io.md#hbs_machine_store) |
| 종료 경로의 안전 계획과 어댑터 호스팅 (FS-ENG-6, FS-ENG-14) | `hbs_engine`, `hbs_link` | `crates/hbs_engine/src/ladder.rs`, `crates/hbs_link/src/host.rs`, `crates/hbs_adapter/src/service/ending.rs` | [pure.md](pure.md#hbs_engine), [io.md](io.md#hbs_link), [io.md](io.md#hbs_adapter) |
| 안전 상태로와 연결 없는 안전화 (FS-ENG-7, FS-ENG-8) | `hbs_shell`, `hbs_cli` | `crates/hbs_shell/src/keymap.rs`, `crates/hbs_station/src/recovery.rs`, `crates/hbs_cli/src/bench/recovery.rs` | [app.md](app.md#hbs_shell), [app.md](app.md#hbs_station), [io.md](io.md#hbs_cli) |
| 제어 통로와 실행 입력 다이제스트 (FS-ENG-10, FS-ENG-13) | `hbs_cli`, `hbs_engine_client` | `crates/hbs_cli/src/engine_control.rs`(엔진의 끝 코드는 `Ending`과 `holds`의 한 판단, 꾸러미 FU3-ENG. 세션의 차례마다 실행을 쥐었는지를 `Ending::turn`이 적고, 실행을 쥔 차례의 내부 실패는 4다, 꾸러미 FU3-FIX-C, main `c9fed135`), `crates/hbs_engine_client/src/lib.rs`, `crates/hbs_cli/src/run_inputs.rs`. 전송의 사람 글은 `crates/hbs_rpc/src/said.rs` | [io.md](io.md#hbs_cli), [io.md](io.md#hbs_engine_client), [io.md](io.md#hbs_rpc) |
| 벤치 실행 (FS-ENG-15) | `hbs_cli`, `hbs_engine` | `crates/hbs_cli/src/bench/drive.rs`, `crates/hbs_cli/src/bench/execute.rs`, `crates/hbs_engine/src/engine.rs` | [io.md](io.md#hbs_cli), [pure.md](pure.md#hbs_engine) |

### 3.8 시뮬레이션 (SIM)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| 쌍둥이와 DUT 시뮬레이션 모델 (FS-SIM-1, FS-SIM-3) | `hbs_sim`, `hbs_bench` | `crates/hbs_sim/src/world.rs`, `crates/hbs_sim/src/run.rs`, `crates/hbs_bench/src/decode_model.rs` | [pure.md](pure.md#hbs_sim), [pure.md](pure.md#hbs_bench) |
| 시뮬레이터 호스트와 실제 속도 (FS-SIM-2, FS-SIM-4) | `hbs_simhost`, `hbs_cli` | `crates/hbs_simhost/src/serve.rs`, `crates/hbs_cli/src/session.rs`, `crates/hbs_cli/src/pace.rs` | [io.md](io.md#hbs_simhost), [io.md](io.md#hbs_cli) |
| 시뮬레이션할 수 없음과 시뮬레이션 라벨 (FS-SIM-5, FS-SIM-6) | `hbs_plan`, `hbs_record` | `crates/hbs_plan/src/preflight.rs`, `crates/hbs_cli/src/output.rs`, `crates/hbs_record/src/export.rs` | [pure.md](pure.md#hbs_plan), [io.md](io.md#hbs_cli), [pure.md](pure.md#hbs_record) |

### 3.9 편집과 보기 (EDT)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| 원문 편집기, 찾기와 바꾸기, 완성과 진단 띠, 개요, 파생 보기의 신선도 (FS-EDT-1~4, FS-EDT-9) | `hbs_ui`, `hbs_view_source`, `hbs_workspace` | `crates/hbs_ui/src/editor/mod.rs`, `crates/hbs_view_source/src/view.rs`, `crates/hbs_workspace/src/analysis.rs` | [app.md](app.md#hbs_ui), [app.md](app.md#hbs_view_source), [app.md](app.md#hbs_workspace) |
| 선언과 쓰는 곳, 프로젝트에서 찾기, 줄과 테스트로 가기, 위치 이력 (FS-EDT-16) | `hbs_plan`, `hbs_workspace`, `hbs_view_explorer`, `hbstudio` | `crates/hbs_plan/src/declare.rs`, `crates/hbs_workspace/src/search.rs`, `crates/hbs_view_explorer/src/search.rs`, `crates/hbstudio/src/assembly_nav.rs` | [pure.md](pure.md#hbs_plan), [app.md](app.md#hbs_workspace), [app.md](app.md#hbstudio) |
| CSV 초안 가져오기, 변환 안 된 줄, 대응표 판 2, `hbs convert` (FS-EDT-15, 꾸러미 CSVD) | `hbs_script`, `hbs_catalog`, `hbs_plan`, `hbs_cli` | `crates/hbs_script/src/form.rs`·`parse.rs`(줄 `unconverted`), `crates/hbs_catalog/src/csv.rs`(판 2), `crates/hbs_plan/src/scenario_csv/draft.rs`(`draft`, `reconvert`), `crates/hbs_plan/src/scenario_csv/forward.rs`(슬롯), `crates/hbs_plan/src/build.rs`(`unconverted-line`), `crates/hbs_cli/src/convert.rs`. 화면(꾸러미 CSVD-G): `crates/hbs_workspace/src/draft.rs`(분석의 자리 줄, 다시 변환의 답과 글), `crates/hbs_workspace/src/scenario_file.rs`(`read_draft`, `draft_summary`), `crates/hbs_workspace/src/analysis.rs`(`Analysis::reconvert`, 실행 입력의 `Draft`), `crates/hbs_workspace/src/derived.rs`(`FixState::ConvertAgain`), `crates/hbs_view_source/src/view.rs`(빠른 수정과 `convert_line_again`), `crates/hbstudio/src/assembly_test_file.rs`(가져오기의 물음), `crates/hbstudio/src/assembly_tabs.rs`(탭 표시 `mark_draft`), `crates/hbs_view_packs/src/lib.rs`(`csv_map_text`) | [pure.md](pure.md#hbs_script), [pure.md](pure.md#hbs_catalog), [pure.md](pure.md#hbs_plan), [io.md](io.md#hbs_cli), [app.md](app.md#hbs_workspace), [app.md](app.md#hbs_view_source), [app.md](app.md#hbstudio) |
| 문서 탭, 탐색 패널, 파일 찾기, 명령 팔레트 (FS-EDT-5, FS-EDT-10~12) | `hbs_shell`, `hbs_view_explorer` | `crates/hbs_shell/src/shell_tabs.rs`, `crates/hbs_shell/src/shell_palette.rs`, `crates/hbs_view_explorer/src/rows.rs` | [app.md](app.md#hbs_shell), [app.md](app.md#hbs_view_explorer) |
| 단계 카드와 다이어그램 (FS-EDT-6, FS-EDT-8) | `hbs_view_steps`, `hbs_view_diagram` | `crates/hbs_plan/src/projection.rs`, `crates/hbs_view_steps/src/rows.rs`, `crates/hbs_view_diagram/src/layout.rs`(두 보기의 계획 글은 `crates/hbs_plan/src/words.rs` 한 곳, 꾸러미 FU3-KIT) | [pure.md](pure.md#hbs_plan), [app.md](app.md#hbs_view_steps), [app.md](app.md#hbs_view_diagram) |
| 인자 폼과 구조 편집 (FS-EDT-7, FS-EDT-13) | `hbs_view_command` | `crates/hbs_view_command/src/editing.rs`, `crates/hbs_view_command/src/author.rs`, `crates/hbs_script/src/edit.rs` | [app.md](app.md#hbs_view_command), [pure.md](pure.md#hbs_script) |
| 외부 CSV의 관례(머리 `Timeout`, 번호 0·`0x`), 대응표 판 3의 `[roles]`, 다른 팩의 타입 (FS-EDT-14, 꾸러미 REV-CSV1, ADR 0066) | `hbs_catalog`, `hbs_plan`, `hbs_cli` | `crates/hbs_catalog/src/csv.rs`(판 3, `CsvOrigin`, `from_maps`), `crates/hbs_plan/src/scenario_csv/cells.rs`(머리, 번호), `forward.rs`(`spelled_role`, `lookup_problem`), `values.rs`(없는 타입), `crates/hbs_cli/src/convert.rs`(별칭 줄), `crates/hbs_cli/src/packs/trust.rs`(대응표 줄) | [pure.md](pure.md#hbs_catalog), [pure.md](pure.md#hbs_plan), [io.md](io.md#hbs_cli) |
| CSV 형식 보기, 변환, 가져오기와 내보내기 (FS-EDT-14) | `hbs_plan`, `hbs_workspace` | `crates/hbs_plan/src/scenario_csv/mod.rs`(`Format::csv_table`, 거부 이유의 표 `Reason::label`), `crates/hbs_workspace/src/scenario_file.rs`, `crates/hbstudio/src/assembly_test_file.rs`. 화면의 표는 `crates/hbs_view_source/src/csv_grid.rs`가 변환기의 행을 그대로 그린다(꾸러미 FU3-PLAN) | [pure.md](pure.md#hbs_plan), [app.md](app.md#hbs_workspace), [app.md](app.md#hbstudio), [app.md](app.md#hbs_view_source) |

### 3.10 검사 (CHK)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| 정적 검사 세 층, 사전 점검, 프로필마다의 검사 (FS-CHK-1, FS-CHK-2, FS-CHK-6) | `hbs_plan`, `hbs_workspace` | `crates/hbs_plan/src/build.rs`, `crates/hbs_plan/src/preflight.rs`, `crates/hbs_workspace/src/analysis.rs` | [pure.md](pure.md#hbs_plan), [app.md](app.md#hbs_workspace) |
| `hbs check`, `hbs plan`, `hbs check --bench` (FS-CHK-3, FS-CHK-4) | `hbs_cli` | `crates/hbs_cli/src/check.rs`, `crates/hbs_cli/src/loader.rs`, `crates/hbs_cli/src/bench_check.rs` | [io.md](io.md#hbs_cli) |
| 문제 패널과 프로젝트 검사 (FS-CHK-5) | `hbs_view_problems`, `hbs_workspace` | `crates/hbs_view_problems/src/view.rs`, `crates/hbs_workspace/src/project_check.rs`, `crates/hbstudio/src/assembly_problems.rs` | [app.md](app.md#hbs_view_problems), [app.md](app.md#hbs_workspace), [app.md](app.md#hbstudio) |

### 3.11 실행과 결과 (EXE)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| `hbs run`과 실행 기록 (FS-EXE-1, FS-EXE-2) | `hbs_cli`, `hbs_record` | `crates/hbs_cli/src/run.rs`, `crates/hbs_run_store/src/store.rs`, `crates/hbs_record/src/event.rs` | [io.md](io.md#hbs_cli), [io.md](io.md#hbs_run_store), [pure.md](pure.md#hbs_record) |
| 결과 투영과 결과 패널 (FS-EXE-3, FS-EXE-8) | `hbs_record`, `hbs_view_results` | `crates/hbs_record/src/fold.rs`, `crates/hbs_runs/src/load.rs`, `crates/hbs_view_results/src/record.rs` | [pure.md](pure.md#hbs_record), [app.md](app.md#hbs_runs), [app.md](app.md#hbs_view_results) |
| 기록 내보내기와 기록 삭제 (FS-EXE-4, FS-EXE-5) | `hbs_record`, `hbs_run_store` | `crates/hbs_record/src/export.rs`, `crates/hbs_runs/src/export.rs`, `crates/hbs_run_store/src/cleanup.rs` | [pure.md](pure.md#hbs_record), [app.md](app.md#hbs_runs), [io.md](io.md#hbs_run_store) |
| 실행·디버그 패널, 실행 설정, 정지 (FS-EXE-6, FS-EXE-7) | `hbs_view_run`, `hbs_runs` | `crates/hbs_view_run/src/settings.rs`, `crates/hbs_view_run/src/launch.rs`, `crates/hbs_runs/src/control.rs` | [app.md](app.md#hbs_view_run), [app.md](app.md#hbs_runs) |
| 실행 묶음 (FS-EXE-10) | `hbs_bench`, `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_cli`, 앱의 `hbs_workspace`, `hbs_runs`, `hbs_view_explorer`, `hbs_view_run`, `hbs_view_results` | `crates/hbs_bench/src/suite.rs`, `crates/hbs_plan/src/build.rs`, `crates/hbs_engine/src/walk.rs`, `crates/hbs_record/src/fold.rs`, `crates/hbs_cli/src/loader.rs`, `crates/hbs_workspace/src/suite.rs`, `crates/hbs_runs/src/control.rs`, `crates/hbs_view_explorer/src/rows.rs`, `crates/hbs_view_run/src/settings.rs`, `crates/hbs_view_run/src/launch.rs`, `crates/hbs_view_results/src/record.rs` | [pure.md](pure.md#hbs_bench), [pure.md](pure.md#hbs_plan), [pure.md](pure.md#hbs_engine), [pure.md](pure.md#hbs_record), [io.md](io.md#hbs_cli), [app.md](app.md#hbs_workspace), [app.md](app.md#hbs_runs), [app.md](app.md#hbs_view_explorer), [app.md](app.md#hbs_view_run), [app.md](app.md#hbs_view_results) |
| 직행 시작, 테스트 중심의 실행 (FS-EXE-11, FS-EXE-12) | `hbstudio`, `hbs_runs`, `hbs_view_explorer`, `hbs_view_source` | `crates/hbstudio/src/assembly_direct.rs`, `crates/hbstudio/src/assembly_marks.rs`, `crates/hbstudio/src/assembly_rerun_failed.rs`, `crates/hbs_runs/src/recorded.rs`, `crates/hbs_view_source/src/marker.rs` | [app.md](app.md#hbstudio), [app.md](app.md#hbs_runs) |
| 모니터와 수동 조작 (FS-EXE-9) | `hbs_view_monitor`, `hbs_station` | `crates/hbs_view_monitor/src/series.rs`, `crates/hbs_view_monitor/src/form.rs`, `crates/hbs_station/src/monitor.rs` | [app.md](app.md#hbs_view_monitor), [app.md](app.md#hbs_station) |

### 3.12 디버깅 (DEB)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| 중단점, 단계 실행, 일시 정지, 멈춘 자리 들여다보기 (FS-DEB-1~5) | `hbs_debug`, `hbs_engine`, `hbs_view_run` | `crates/hbs_debug/src/breakpoint.rs`, `crates/hbs_engine/src/debug.rs`, `crates/hbs_view_run/src/inspection.rs` | [pure.md](pure.md#hbs_debug), [pure.md](pure.md#hbs_engine), [app.md](app.md#hbs_view_run) |
| 계획 재생과 기록 걷기 (FS-DEB-6, FS-DEB-7) | `hbs_debug`, `hbs_view_results` | `crates/hbs_debug/src/replay.rs`, `crates/hbs_view_run/src/replay.rs`, `crates/hbs_view_results/src/view/playback.rs` | [pure.md](pure.md#hbs_debug), [app.md](app.md#hbs_view_run), [app.md](app.md#hbs_view_results) |
| 멈춘 자리의 이름과 멈춘 까닭 (FS-DEB-9) | `hbs_engine`, `hbs_view_run` | `crates/hbs_engine/src/inspect.rs`, `crates/hbs_view_run/src/inspect_rows.rs`, `crates/hbs_workspace/src/run_texts.rs` | [pure.md](pure.md#hbs_engine), [app.md](app.md#hbs_view_run) |
| 디버그 플래그와 수동 개입 플래그 (FS-DEB-8) | `hbs_record` | `crates/hbs_record/src/stage_three.rs`, `crates/hbs_cli/src/run_bridge/debug.rs`, `crates/hbs_cli/src/bench/manual.rs` | [pure.md](pure.md#hbs_record), [io.md](io.md#hbs_cli) |

### 3.13 AI (AST)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| 지식 통로와 조작 통로 (FS-AST-1, FS-AST-8) | `hbs_knowledge_mcp`, `hbs_control_mcp` | `crates/hbs_knowledge_mcp/src/server.rs`, `crates/hbs_control_mcp/src/server.rs`, `crates/hbs_control_mcp/src/host.rs` | [io.md](io.md#hbs_knowledge_mcp), [io.md](io.md#hbs_control_mcp) |
| 에이전트 띄우기와 대화 (FS-AST-2, FS-AST-3) | `hbs_agent`, `hbs_view_conversation` | `crates/hbs_agent/src/launch_line.rs`, `crates/hbs_agent/src/conversation.rs`, `crates/hbs_view_conversation/src/lib.rs` | [io.md](io.md#hbs_agent), [app.md](app.md#hbs_view_conversation) |
| 첨부, 변경 검토, DUT 프로필 제안, 실행 전 확인 (FS-AST-4~7) | `hbs_assist`, `hbs_view_review`, `hbs_runs` | `crates/hbs_assist/src/proposal.rs`, `crates/hbs_view_review/src/lib.rs`, `crates/hbs_runs/src/reviewed_input.rs` | [app.md](app.md#hbs_assist), [app.md](app.md#hbs_view_review), [app.md](app.md#hbs_runs) |
| 조작 서른다섯, 승인 카드, 차례, 경로 규칙 (FS-AST-9~12, FS-AST-14) | `hbstudio`, `hbs_assist` | `crates/hbstudio/src/assembly_operate.rs`, `crates/hbs_assist/src/operate/cards.rs`, `crates/hbstudio/src/assembly_operate_paths.rs` | [app.md](app.md#hbstudio), [app.md](app.md#hbs_assist) |
| 기다리는 카드로 가기와 닫은 대화 (FS-AST-15) | `hbs_assist`, `hbs_view_conversation` | `crates/hbs_assist/src/closed.rs`, `crates/hbs_view_conversation/src/closed.rs`, `crates/hbstudio/src/assembly_w3n.rs` | [app.md](app.md#hbs_assist), [app.md](app.md#hbs_view_conversation) |
| 시작한 쪽 (FS-AST-13) | `hbs_record`, `hbs_wire` | `crates/hbs_record/src/started_by.rs`, `crates/hbs_wire/src/line_write/started_by.rs` | [pure.md](pure.md#hbs_record), [io.md](io.md#hbs_wire) |

### 3.14 UI와 Zed 준수 (UI)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| 창 배치, 제목 표시줄과 메뉴, 창 닫기, 상태 표시줄 (FS-UI-1~3) | `hbs_shell`, `hbstudio` | `crates/hbs_shell/src/layout.rs`, `crates/hbs_shell/src/shell_status.rs`, `crates/hbs_shell/src/shell_window.rs`, `crates/hbstudio/src/status.rs` | [app.md](app.md#hbs_shell), [app.md](app.md#hbstudio) |
| 상태 낱말, 두 언어, 설정 창 (FS-UI-4, FS-UI-7, FS-UI-8) | `hbs_schema`, `hbs_view_settings` | `crates/hbs_schema/src/language.rs`, `crates/hbs_view_settings/src/view.rs`, `crates/hbs_workspace/src/settings.rs` | [pure.md](pure.md#hbs_schema), [app.md](app.md#hbs_view_settings), [app.md](app.md#hbs_workspace) |
| 작업대, 다음 동작과 알림 목록과 신호 (FS-UI-11, FS-UI-12) | `hbs_shell`, `hbstudio` | `crates/hbs_shell/src/shell_work.rs`, `crates/hbstudio/src/assembly_work.rs`, `crates/hbstudio/src/assembly_flow.rs`, `crates/hbstudio/src/notice_list.rs` | [app.md](app.md#hbs_shell), [app.md](app.md#hbstudio) |
| 환영 탭과 새 프로젝트 마법사 (FS-UI-5, FS-UI-6) | `hbs_view_welcome`, `hbs_view_dut` | `crates/hbs_view_welcome/src/lib.rs`, `crates/hbs_view_dut/src/new_project.rs`, `crates/hbs_workspace/src/new_project.rs` | [app.md](app.md#hbs_view_welcome), [app.md](app.md#hbs_view_dut), [app.md](app.md#hbs_workspace) |
| 키보드와 IME, Zed 모양과 각진 모서리 (FS-UI-9, FS-UI-10) | `hbs_ui`, `hbstudio`(창의 바깥 모서리) | `crates/hbs_ui/src/focus.rs`, `crates/hbs_ui/src/input_buffer.rs`, `crates/hbs_ui/src/metrics.rs`, `crates/hbs_ui/src/toggle.rs`(토글 스위치의 조금 둥근 모서리, [ADR 0050](../../adr/0050-rounded-toggle-switch.md)), `crates/hbstudio/src/app_window.rs`(창을 여는 한 곳 `app_window::open`, [ADR 0049](../../adr/0049-square-window-corners.md)) | [app.md](app.md#hbs_ui), [app.md](app.md#hbstudio) |
| 사용자 키 파일, 유효 표, 키 편집기, 잠긴 안전 키 (`functional-spec.md` 4.7절. 순수 판정 KEY-N1, 앱 KEY-G1~G3) | `hbs_keymap`, `hbs_workspace`, `hbs_shell`, `hbs_ui`, `hbs_view_settings`, `hbstudio` | `crates/hbs_keymap/src/table.rs`(행의 판정, 유효 표, 충돌), `crates/hbs_keymap/src/keys.rs`(키 글자), `crates/hbs_keymap/src/catalog.rs`, `crates/hbs_keymap/src/file.rs`, `crates/hbs_workspace/src/keymap.rs`(키 파일의 읽기와 쓰기), `crates/hbstudio/src/assembly_keys.rs`(카탈로그, 적용 함수, 등록의 차례), `crates/hbs_view_settings/src/view/keyboard.rs`(키 편집기), `crates/hbs_ui/src/editor/key_actions.rs`(편집기 동작의 키) | [pure.md](pure.md#hbs_keymap), [app.md](app.md#hbstudio), [app.md](app.md#hbs_view_settings) |

### 3.15 비기능 (QLT)

| 기능 | 주된 크레이트 | 주된 파일 | 지도 |
|---|---|---|---|
| gate와 빌드 토큰 (FS-QLT-1, FS-QLT-2) | 없음(`tools/`) | `tools/gate.ps1`, `tools/policy/layers.json`, `tools/cargo.ps1`. 앱 실행 폴더는 `ops/build-app.ps1`, 그 고지문의 외부 패키지 목록은 `tools/third-party.ps1`(꾸러미 FU3-TOOL, FU3-LIC). 외부 패키지의 소스 `vendor/`와 `.cargo/config.toml`은 `tools/vendor.ps1`이 짓고 gate의 `vendor` 단계가 본다(꾸러미 VENDOR) | [tools/README.md](../../../tools/README.md) |
| 반응성 측정과 프로세스 시험 도구 (FS-QLT-3, FS-QLT-4) | `hbstudio`, `hbs_testkit` | `crates/hbstudio/examples/studio_measure/main.rs`, `crates/hbs_testkit/src/supervisor.rs`(`supervise`, 그리고 같은 시험 프로세스의 다른 감독된 사례 없이 혼자 도는 `supervise_alone`), `crates/hbs_testkit/src/turns.rs`(그 차례, 꾸러미 FU3-CONF, main `baf777ae`), `crates/hbs_testkit/src/main.rs` | [app.md](app.md#hbstudio), [io.md](io.md#hbs_testkit) |

## 4. 고치는 법

자주 하는 변경마다 손댈 자리, 지킬 규칙, 꾸러미의 종류, 돌릴 시험, 그 일을 한 main 병합의 예를 적는다. 예 커밋은 모두 `git log --first-parent`에 있고, `git diff --stat <해시>^1 <해시>`로 그 꾸러미가 건드린 파일을 본다.

모든 변경에 공통이다.

- **꾸러미의 종류.** 병합된 계약(설명 문서 `docs/interfaces/`, 골격, fixture `fixtures/`와 크레이트의 `src/fixtures/`, 기준 파일)과 `docs/design/`은 고정이다. 그것을 바꾸는 것은 주도 세션이 낸 계약 변경 꾸러미뿐이다([AGENTS.md](../../../AGENTS.md) 10절, [lead.md](../../process/lead.md) 4절). 크레이트를 들이는 것도 계약 커밋이다. 보호 경로는 범위 파일의 `protected` 줄이 있어야 고친다. 그 밖은 기능 꾸러미다.
- **시험.** `.\tools\cargo.ps1 test -p <크레이트> --all-features`다(열일곱 크레이트의 시험이 기능 `fixtures` 없이는 `compile_error!`로 멈춘다, [tools/README.md](../../../tools/README.md)의 Commands). 다른 꾸러미의 실행 파일을 쓰는 시험(`tools/policy/layers.json`의 `testBins.map`)은 그것을 먼저 짓는다. 예: `hbstudio`의 시험 앞에 `.\tools\cargo.ps1 build -p hbs_cli -p hbs_simhost -p hbs_testkit -p hbs_knowledge_mcp -p hbs_control_mcp --bins --all-features`([app.md](app.md#hbstudio)의 그 절).
- **하류.** 핵심 gate는 바뀐 파일의 주인 크레이트와 그 파일을 컴파일 때 읽는 크레이트만 고른다. 의존하는 크레이트가 바뀌었다고 하류를 고르지 않는다([tools/README.md](../../../tools/README.md#gate-stages)의 Selection). 하류는 범위 파일의 `crate` 줄로 넣거나 손으로 돌린다. 화면 크레이트를 고치는 꾸러미의 범위 파일에는 `crate hbs_cli`(언어 원본 시험, [ADR 0073](../../adr/0073-faster-package-checks.md))와 `crate hbstudio`(조립의 창 없는 앱 시험)를 넣는다. 마지막은 핵심 gate다(수정 회차는 바꾼 크레이트의 시험과 clippy, [AGENTS.md](../../../AGENTS.md) 8절).
- **장비 안전과 프로토콜.** `hbs_engine`, `hbs_rpc`, `hbs_wire`, `hbs_cli`, `hbs_simhost`, `hbs_link`, `hbs_adapter`, `hbs_transport`, `hbs_driver_*`, `hbs_machine_store`를 고치는 꾸러미에는 별도 검토가 붙는다([workflow.md](../../process/workflow.md) 1절).

### 4.1 새 패널(뷰 크레이트)

- **손댈 자리.** 크레이트를 들이는 몫: 뿌리 `Cargo.toml`과 `Cargo.lock`, `tools/policy/layers.json`의 `crates` 행(`layer: ui`, `deps`는 `hbs_ui`, `@model`, `@pure_data`)과 `sets.views`, `crates/hbs_view_<이름>/Cargo.toml`(기능 `fixtures`), `crates/hbstudio/Cargo.toml`의 의존, 통합 시험 대상 `tests/<이름>.rs` 하나, 계약 문서 `docs/interfaces/hbs_view_<이름>.md`와 [접점 등록부](../interfaces.md)의 행. 본문과 등록의 몫: 뷰 본문, `crates/hbstudio/src/assembly_register.rs`의 `registry` 안 `Registry::add_panel`에 `Panel::localized`(id, 영어 제목, 한국어 제목, `Region`, 뷰를 짓는 함수)를 넘기는 한 줄, 같은 파일의 `WindowParts`, 사건을 받는 `crates/hbstudio/src/assembly_window.rs`, 한 언어 글을 찾는 장치 `crates/hbstudio/tests/surface/one_language.rs`의 `SCANNED`. 지도: [app.md](app.md#이-계층이-지키는-것)의 「이 계층이 지키는 것」.
- **지킬 규칙.** DR-2(뷰는 다른 뷰와 IO를 모른다), [overview.md](../overview.md) 3절 보충(새 패널은 뷰 크레이트 하나와 등록 한 줄), PF-1~3, RS-1, RS-2, RS-4, 두 언어([ADR 0037](../../adr/0037-ui-language-and-typing-free-authoring.md)). 화면은 [ux.md](../../spec/ux.md) 1절의 배치와 2절의 본보기를 먼저 본다.
- **꾸러미.** 크레이트를 들이는 계약 변경 꾸러미(한 번에 하나), 그 뒤에 본문과 등록의 기능 꾸러미.
- **시험.** `.\tools\cargo.ps1 test -p hbs_view_<이름> --all-features`, 실행 파일을 지은 뒤 `.\tools\cargo.ps1 test -p hbstudio --all-features`. 크레이트를 들인 꾸러미는 전체 gate도 돌린다([tools/README.md](../../../tools/README.md#adding-a-crate) "Adding a crate" 6).
- **예.** `25df6b5` S3-C0(3단계 비계: `hbs_view_steps` 등 뷰 크레이트를 매니페스트, lock, `layers.json`과 함께 들임). 패널을 등록한 병합은 `c56bf87` S2-G10(개요 패널, `assembly_register.rs`와 `assembly_window.rs`)이다.

### 4.2 셸 명령과 키

- **손댈 자리.** 키: `crates/hbs_shell/src/keymap.rs`의 `ShellAction`, `KEYMAP`(18줄, 기본 표의 선언), `default_decls`, `key_binding`. 등록은 조립의 적용 함수가 유효 표로 한다(`crates/hbstudio/src/assembly_keys.rs`, 꾸러미 KEY-G1). 조합 중에도 앱에 닿는 키는 `DEDICATED_KEYS`, 디버거 키는 `RESERVED_KEYS`와 `DEBUG_COMMANDS`다. 셸이 정하는 명령 id는 `crates/hbs_shell/src/command.rs`, 처리는 `crates/hbs_shell/src/shell.rs`다. 손 사본은 `crates/hbs_shell/src/fixtures/`의 `expected_keymap`, `expected_keymap_stage3`, `expected_keymap_stage4`다. 팔레트 명령: 조립의 명령 표(`crates/hbstudio/src/commands*.rs`, `COMMANDS_*`), 등록 차례 `crates/hbstudio/src/assembly_commands.rs`의 `command_titles`, 처리 `Assembly::run_command_id`, 가용성 `crates/hbstudio/src/assembly_register.rs`의 `availability`. AI 조작이 그 명령을 쓰면 `Assembly::operation_available`도 본다. 셸은 조립의 명령 id를 모른다. 셸의 키 둘(`ctrl-shift-r`, `TEST_FORMAT_KEY`)이 돌리는 명령은 조립이 `default_decls`에 그 명령 id를 넘겨 정한다(앞의 `Command::bound_to`, `CommandKey`, `RegistrationError::DuplicateKey`는 꾸러미 KEY-G1이 없앴다). 팔레트 줄의 키는 등록된 표에서 온다. 지도: [app.md](app.md#hbs_shell), [동작 색인](app.md#동작-색인).
- **지킬 규칙.** 돌 수 없는 명령은 지우지 않고 `쓸 수 없음(이유)`로 꺼서 보인다(I6, FB-3). 키는 [ux.md](../../spec/ux.md#71-키-요구) 7.1절, 팔레트는 2절.
- **계약 변경 KEY-C 뒤(ADR 0064, 0065).** 위의 상수 표는 기본 표의 선언이 되고, 등록되는 것은 사용자 키 파일과 합친 유효 표다([hbs_keymap.md](../../interfaces/hbs_keymap.md) 9절). `CommandKey`, `Command::bound_to`, `RegistrationError::DuplicateKey`는 KEY-G1이 없앴다(main `ac3e79c`, [hbs_shell.md](../../interfaces/hbs_shell.md)의 KEY-C 절). 새 명령을 등록하는 꾸러미는 키 정책 표([hbs_keymap.md](../../interfaces/hbs_keymap.md) 12.2절)에 줄과 근거를 더한다(계약 변경).
- **꾸러미.** 키는 셸 계약(계약 46, 48, 55)의 표면이고 손 사본이 `src/fixtures/`에 있어 계약 변경이다. 조립의 새 표에 팔레트 명령을 더하는 것은 기능 꾸러미다.
- **시험.** `.\tools\cargo.ps1 test -p hbs_shell --all-features`, 실행 파일을 지은 뒤 `.\tools\cargo.ps1 test -p hbstudio --all-features`.
- **예.** `877cc8d` S3-CGa(계약 55 셸 3단계: `keymap.rs`의 고정 키 넷, `command.rs`, 손 사본, `hbs_shell.md`, `ux.md`). 조립 쪽 팔레트 명령의 예는 `7f231b8` FX-NEWPRJ(`COMMANDS_NEWPRJ`)다.

### 4.3 화면 문구(영어 기본과 한국어)

- **손댈 자리.** 뷰와 조립: 한 번 쓰는 글은 `UiLanguage::label`(영어, 한국어), 값이 끼는 글은 `ui_format!`. 키트의 고정 문구는 `UiPhrase` 상수(`crates/hbs_ui/src/appearance.rs`). 모델과 순수 쪽은 `hbs_schema`의 `human_text!`, `human_format!`, `LocalizedText`이고 뷰는 `model_language`로 언어를 넘긴다. 명령줄은 `crates/hbs_cli/src/presentation.rs`의 `label`과 `console_format!`이다. 손 사본: `crates/hbs_ui/src/fixtures/rows.rs`의 `expected_kit_strings`, `crates/hbs_shell/src/fixtures/strings.rs`의 `expected_strings`, `crates/hbstudio/src/fixtures/english.rs`의 `expected_english_titles`. 한 언어 글을 찾는 장치는 `crates/hbstudio/tests/surface/one_language.rs`(`SCANNED`, `SYSTEM_TEXT`)다. 지도: [app.md](app.md#테마-치수-아이콘-글꼴-화면-문구)의 「화면 문구」.
- **지킬 규칙.** [ADR 0037](../../adr/0037-ui-language-and-typing-free-authoring.md) A(전송, 기록, 파일 키, 사용자의 글은 옮기지 않는다), UI-14, ACC-7.5. 상태 문구는 [ux.md](../../spec/ux.md#3-상태-낱말) 3절의 고정 어휘만 쓴다(NM-3, [AGENTS.md](../../../AGENTS.md) 2절).
- **꾸러미.** 뷰와 조립의 글은 기능 꾸러미다. 손 사본이 `src/fixtures/`에 있는 고정 문구(키트의 `UiPhrase`, 셸의 문구, 조립의 제목)와 명령줄의 바이트 계약 글(`hbs_cli`의 `text.rs`, `output.rs`)은 계약 변경이다.
- **시험.** 고친 크레이트에 `--all-features`, 실행 파일을 지은 뒤 `.\tools\cargo.ps1 test -p hbstudio --all-features`(`tests/surface/one_language.rs`, `tests/lang/`).
- **예.** `eb0c404` S7-LANG2(한국어로만 보이던 글을 두 언어로, `appearance.rs`, 손 사본 셋, 한 언어 글을 찾는 장치).

### 4.4 키트 부품(`hbs_ui`)

- **손댈 자리.** `crates/hbs_ui/src/<부품>.rs`와 `crates/hbs_ui/src/lib.rs`의 다시 내보내기, 시험 폴더 하나를 `crates/hbs_ui/tests/hbs_ui.rs`에 모듈로, 계약 [hbs_ui.md](../../interfaces/hbs_ui.md)의 부품 표와 절. 색은 `theme.rs`의 토큰, 치수는 `metrics.rs`의 `UiMetrics`에서만 짓는다(모서리 반경은 없다. 토글 스위치의 두 반경은 치수가 아니라 `toggle.rs`의 비공개 상수다). 고정 문구는 `UiPhrase` 상수와 `expected_kit_strings`의 사본. gpui 예제에서 온 코드는 `crates/hbs_ui/NOTICE.md`와 파일 머리에 출처를 적는다. 지도: [키트의 부품](app.md#키트의-부품).
- **지킬 규칙.** DR-2(`hbs_ui`는 다른 `hbs_*`를 모른다. `layers.json`의 `deps`가 비었다), PF-1, PF-2, RS-4(가상화), RS-5(상한은 코드 상수), [ux.md](../../spec/ux.md#9-스타일-기준) 9절과 [ADR 0046](../../adr/0046-square-corners.md)(각진 모서리)과 [ADR 0050](../../adr/0050-rounded-toggle-switch.md)(토글 스위치만 조금 둥긂), 상태는 색만이 아니라 아이콘과 글로 보인다(ux 3절), LC-3, LC-4.
- **꾸러미.** 계약 변경(`hbs_ui.md`의 토글 절이 "키트의 계약 변경이다"라고 적는다).
- **시험.** `.\tools\cargo.ps1 test -p hbs_ui --all-features`. 하류는 `hbs_shell`, 그 부품을 쓰는 뷰([키트의 부품](app.md#키트의-부품)의 "쓰는 곳"), `hbstudio`(`tests/ui_corner/`, `tests/lang/`, `tests/surface/`)이고 범위 파일의 `crate` 줄로 넣는다.
- **예.** `f2c5b15` AIC-TGL(키트의 `Toggle`: `toggle.rs`, `lib.rs`, `tests/toggle/`, `hbs_ui.md`, 쓰는 쪽 `hbs_view_settings`). 견본 창 `examples/gallery`의 쪽 `토글`(`toggle.rs`)은 뒤에 `2dbda47` FU-GA가 더했다(`main.rs`의 `ENTRIES`, `crates/hbs_ui/NOTICE.md`의 출처 줄, `hbs_ui.md`의 견본 절).

### 4.5 `hbs` 하위 명령

- **손댈 자리.** 문법 `crates/hbs_cli/src/command.rs`(`Command`, `parse_args`)와 `crates/hbs_cli/src/command/stage_args.rs`, 갈래 `crates/hbs_cli/src/main.rs`(match, `help`, 사용법 줄), 일을 하는 함수는 새 파일에 두고 `lib.rs`가 다시 내보낸다. 글은 `text.rs`(바이트 계약)와 `presentation.rs`의 두 언어. 계약 [hbs_cli.md](../../interfaces/hbs_cli.md)(명령줄 절, 사용법 오류는 종료 2). 지도: [io.md](io.md#hbs_cli)의 하위 명령 표, 사용자 쪽은 [기능 사양서](../../spec/functional-spec.md#31-명령줄) 3.1절.
- **지킬 규칙.** ST-4(`--lang`만 쓰고 환경 변수를 읽지 않는다), ER(원인이 보이는 오류와 종료 코드), DR-3, DR-4, I12(장비 호출은 `hbs_link`와 가드의 `CheckedCall`로만), [AGENTS.md](../../../AGENTS.md) 3절.
- **꾸러미.** 계약 변경(병합된 `hbs_cli.md`의 명령줄과 글이 바뀐다). `hbs_cli`는 별도 검토 대상이다.
- **시험.** 먼저 `testBins.map`의 실행 파일(`.\tools\cargo.ps1 build -p hbs_simhost -p hbs_testkit -p hbs_driver_std -p hbs_driver_t32 -p hbs_adapter --bins --all-features`), 그다음 `.\tools\cargo.ps1 test -p hbs_cli --all-features`. 하류 `hbs_engine_client`, `hbstudio`.
- **예.** `e569cb8` FX-CLI2(`hbs permit list`: `command.rs`, `command/stage_args.rs`, `main.rs`, `lib.rs`, 새 `permits.rs`, `text.rs`, 시험, `hbs_cli.md`).

### 4.6 장비 타입과 동작(팩)

- **손댈 자리.** 매니페스트 `packs/std/pack.toml`(`version`, `files`, `[[type]]`), 타입 파일 `packs/std/types/<타입>.type.toml`(동작, 읽기, 그룹, 안전 상태, 쌍둥이). 바이트가 바뀌면 함께 바뀌는 것: `crates/hbs_files/src/product.rs`의 `PRODUCT_PACK_TABLE`, 손 다이제스트 `fixtures/s7/csv/std.digests`, `crates/hbs_catalog/src/fixtures/std_pack.rs`, 그 다이제스트를 인용하는 기록과 대화록. 기술 파일은 `templates/*/*.driver.toml`과 `fixtures/s4/transport/templates.digests`, 적합성 벡터는 `conformance/<타입>@1.vectors`. 계약 [hbs_catalog.md](../../interfaces/hbs_catalog.md) 17절(개정의 선례 17.4~17.7. 매니페스트만 바꾼 개정은 17.7절의 0.7.1). 지도: [io.md](io.md#packsstd)의 데이터 폴더, [pure.md](pure.md#hbs_catalog).
- **지킬 규칙.** I4, I11, I14, I15, DR-6(`api` 규칙 `twins-no-descriptor-parsing`), [fixtures/README.md](../../../fixtures/README.md)의 규칙(손으로 만들고 다이제스트는 독립 도구로 센다), FX-2, TS-7, 안전 규칙 `safe_verb_faults`·`release_faults`(`crates/hbs_catalog/src/rules.rs`). 제품 팩에 타입을 더하면 O1(타입 집합, [lead.md](../../process/lead.md) 13절)에 닿는다.
- **꾸러미.** 계약 변경(데이터 폴더는 구현 꾸러미에게 읽기 전용이다). 드라이버나 `hbs_simhost`를 고치면 별도 검토.
- **시험.** `hbs_catalog`, `hbs_files`, `hbs_sim`, `hbs_plan`에 `--all-features`. 쌍둥이면 `hbs_simhost`, 기술 파일이면 `hbs_bench`, `hbs_driver_std`, `hbs_link`, 그리고 `hbs_cli`, `hbs_workspace`. 핵심 gate는 바뀐 데이터 파일을 컴파일 때 읽는 크레이트를 스스로 고른다.
- **예.** `034b6ed` FX-STD7(std 0.7.0: `pack.toml`, `supply.type.toml`, `product.rs`, `fixtures/s7/csv/std.digests`, `std_pack.rs`, 쌍둥이 시험, `hbs_catalog.md`).

### 4.7 전송 필드

- **손댈 자리.** `crates/hbs_wire/src/`의 몸(`control/`, `device/`, `bodies/`, `record.rs`, `line_read.rs`, `line_write.rs`, `operate/`), 가려 적는 멤버면 `mask.rs`. 이름 목록 `tools/policy/wire-fields.txt`와 `tools/policy/wire-keys.txt`(출처 주석과 함께). 손 대화록과 기록 `fixtures/s<n>/…`. 계약 [hbs_wire.md](../../interfaces/hbs_wire.md). 지도: [io.md](io.md#전송-필드-이름의-자리-dr-5)의 「전송 필드 이름의 자리」, [io.md](io.md#hbs_wire).
- **지킬 규칙.** DR-5, FX-3, TS-15(판 필드), TS-16, FB-1, FB-2(모르는 멤버는 지닌다). 동결한 묶음은 「자라는 규칙」으로만 넓힌다([접점 등록부](../interfaces.md#5-프로토콜-묶음과-동결-시점) 5장).
- **꾸러미.** 계약 변경. 전송 필드 이름을 정하는 계약 꾸러미가 `wire-fields.txt`를 채운다([lead.md](../../process/lead.md) 4절. `tools/`는 보호 경로다). 주도 세션이 병합 몫으로 목록을 조정한 커밋도 있다(예: `e85ff8f`). `hbs_wire`는 별도 검토 대상이다.
- **시험.** `.\tools\cargo.ps1 test -p hbs_wire --all-features`와 바꾼 묶음의 쓰는 쪽(장비 묶음이면 `hbs_link`, `hbs_adapter`, `hbs_simhost`, 드라이버, `hbs_cli`. 제어면 `hbs_engine_client`, `hbs_cli`. 기록이면 `hbs_run_store`, `hbs_cli`. 조작이면 `hbs_control_mcp`, `hbs_agent`). gate의 `scans`가 트리 전체에서 목록의 이름을 본다.
- **예.** `1767816` FX-SAFE(묶음 C의 `bench.recover`: `hbs_wire`의 `control/bench.rs`, `bodies/bench_control.rs`, `mask.rs`, 두 목록, 손 대화록 `fixtures/s9/safe/recover.transcript`, `hbs_wire.md`).

### 4.8 상태 낱말

- **손댈 자리.** [ux.md](../../spec/ux.md#3-상태-낱말) 3절의 표(축 표, 고정해 쓰는 문구 표, 라벨의 아이콘 표), 코드 `crates/hbs_schema/src/language.rs`의 `vocabulary!` 표(`StatusWord`), 뜻은 [glossary.md](../../spec/glossary.md), 계약 [hbs_schema.md](../../interfaces/hbs_schema.md). 시험 `crates/hbs_schema/tests/language/mod.rs`가 `ux.md`의 표를 읽어 코드와 견준다. 지도: [pure.md](pure.md#hbs_schema).
- **지킬 규칙.** [AGENTS.md](../../../AGENTS.md) 2절, NM-3, FB-5(모름을 0이나 통과로 쓰지 않는다), I3, I5. 한 뜻에 한 낱말, 아이콘과 문구를 함께 쓴다(ux 3절).
- **꾸러미.** 계약 변경. `ux.md` 3절의 표는 [요구]이고 바꾸려면 주도 세션의 결정이 든다([ux.md](../../spec/ux.md#0-표기와-zed-기준) 0절).
- **시험.** `.\tools\cargo.ps1 test -p hbs_schema --all-features`, 그 낱말을 쓰는 뷰와 `hbs_cli`, `hbstudio`. `ux.md`를 컴파일 때 읽는 크레이트는 핵심 gate가 스스로 고른다.
- **예.** `70a41fb` AIC-V(`StatusWord`의 상태 축·승인 축·문구, ux 3의 표: `language.rs`, 그 시험, `ux.md`, `hbs_schema.md`).

### 4.9 AI 조작 동작(계약 59)

- **손댈 자리.** 동작 표 `crates/hbs_wire/src/operate.rs`의 `OPERATIONS`, `TOOL_COUNT`(35), `Operation`. 인자 `operate/arguments.rs`, 결과의 사실 `operate/facts.rs`. 손 기준 `fixtures/s10/control/`(도구 목록은 `look.operate`). 동작 이름은 `tools/policy/wire-fields.txt`에. 조립 `crates/hbstudio/src/assembly_operate.rs`의 `operation_available`과 `perform`, 갈래 `perform_look`, `perform_check`, `perform_run`, `perform_change`(`assembly_operate_*.rs`). 카드는 `hbs_assist`의 `operate`. 문서: 계약 [hbs_control_mcp.md](../../interfaces/hbs_control_mcp.md), [hbstudio.md](../../interfaces/hbstudio.md)의 AI 조작 절, `ux.md` 3절의 AI 조작 이유 글, 설명서의 「AI에게 앱 조작 시키기」. 지도: [AI 조작의 길](app.md#ai-조작의-길).
- **지킬 규칙.** DR-8, HB-19, [ADR 0045](../../adr/0045-ai-agent-operates-the-app.md). 조작은 사람의 명령과 같은 가용성 함수와 같은 일을 지난다. 무장 확인, AI 벤치 실행의 확인, 변경 검토의 수락처럼 사람만 하는 일에는 도구가 없다. I6, I9, FX-7.
- **꾸러미.** 계약 변경(동작 표, 손 기준, 전송 이름이 바뀐다). 그 본문은 기능 꾸러미가 채운다. `hbs_wire`는 별도 검토 대상이다.
- **시험.** `hbs_wire`, `hbs_control_mcp`, `hbs_assist`, 카드가 바뀌면 `hbs_view_conversation`에 `--all-features`. 실행 파일을 지은 뒤 `hbstudio`(`tests/aic_p/`, `tests/aic_f/`).
- **예.** `45b9cc5` AIC-F(동작 결과의 사실 열둘: `operate/facts.rs`, 그 시험, `fixtures/s10/control/look.operate`, `assembly_operate_look.rs`, `hbs_control_mcp.md`). 동작을 표에 더한 것은 계약 `e50fbff` AIC-C뿐이다.

### 4.10 새 크레이트

- **손댈 자리.** [tools/README.md](../../../tools/README.md#adding-a-crate)의 "Adding a crate" 차례대로: `tools/policy/layers.json`(`crates`의 행, `sets`, 순수 크레이트면 `pureOrder`, 필요하면 `reach`와 `api` 규칙, `testBins.map`), 뿌리 `Cargo.toml`과 `Cargo.lock`, `crates/<이름>/Cargo.toml`과 쓰는 쪽의 `Cargo.toml`, 프로세스를 띄우는 크레이트와 순수 크레이트는 자기 `clippy.toml`, 통합 시험 대상 하나. 문서: [AGENTS.md](../../../AGENTS.md) 5절의 표, [overview.md](../overview.md) 2·3절, [설계 11장](../../design/11-modules.md), [접점 등록부](../interfaces.md), 외부 의존이 있으면 [dependencies.md](../dependencies.md), 그리고 이 색인의 2절과 그 계층의 지도.
- **지킬 규칙.** DR-1~DR-8, LC-1, RS-3(tokio 없음), RS-6, AR-5. 분류되지 않은 크레이트는 gate가 거부한다.
- **꾸러미.** 계약 변경. 한 번에 하나만 돈다([lead.md](../../process/lead.md) 4절).
- **시험.** 새 크레이트와 쓰는 크레이트에 `--all-features`. 핵심 gate는 매니페스트와 lock의 바뀜에 알림만 찍으므로 전체 gate(`-Mode full`)를 돌린다.
- **외부 의존이 바뀌면.** cargo는 오프라인으로 `vendor/`만 읽으므로 새 패키지를 찾지 못한다. `Cargo.lock`을 바꾸는 꾸러미는 새 패키지를 받는 동안만 `.cargo/config.toml`의 `[net]`과 `[source…]`를 빼고 네트워크를 쓴다. 그다음 같은 꾸러미에서 `.\tools\vendor.ps1`(`vendor/`를 다시 짓고 설정을 되돌려 쓴다), `.\tools\third-party.ps1`(`third-party/`를 다시 쓴다), gate 순서로 돌린다. 범위 파일에 `path vendor/**`, `protected .cargo/config.toml`, `path third-party/**`를 둔다. 빠뜨리면 gate의 `vendor` 단계나 `layers` 단계가 어긋남으로 실패한다(판정 J79, J98, [lead.md](../../process/lead.md) 4절, [tools/README.md](../../../tools/README.md#vendored-sources-toolsvendorps1-vendor-cargoconfigtoml)의 "Vendored sources"). `third-party\`에 쓸 이름과 대소문자만 다른 파일이나 폴더(폴더 자신 포함)가 있으면 스크립트는 아무것도 바꾸지 않고 두 이름을 말하며 1로 끝난다. 그 이름을 사람이 고치거나 지운 뒤 다시 돌린다(검토 BB3-FN의 F17, 꾸러미 BB3-FIX-TOOL).
- **예.** `e50fbff` AIC-C(새 크레이트 `hbs_control_mcp`의 골격: `Cargo.toml`, `Cargo.lock`, 크레이트의 `Cargo.toml`과 시험 대상, `layers.json`의 `sets.io`·`crates`·`reach`·`api` `control-mcp`·`testBins.map`, `AGENTS.md`, `tools/README.md`).

### 4.11 설정

- **손댈 자리.** 규범 [quality-rules.md](../quality-rules.md#2-설정-st) 2장의 설정 표와 파일 키 표. 코드 `crates/hbs_workspace/src/settings.rs`의 `SettingKey`, `SETTING_KEYS`(11), `SettingsSnapshot`. 화면 `crates/hbs_view_settings/src/items.rs`의 `SETTINGS_ITEMS`와 [ux.md](../../spec/ux.md#11-설정-화면) 11절. 조립 `crates/hbstudio/src/assembly_register.rs`의 `Look::of`(모양 설정), `Assembly::settings_event`, `crates/hbstudio/src/status.rs`의 `settings_status_in`. 계약 [hbs_workspace.md](../../interfaces/hbs_workspace.md), [hbs_view_settings.md](../../interfaces/hbs_view_settings.md). 사용자 쪽은 [기능 사양서](../../spec/functional-spec.md#33-설정) 3.3절.
- **지킬 규칙.** 2장의 표 밖의 설정, 환경 변수 읽기, fallback 경로는 금지다([AGENTS.md](../../../AGENTS.md) 4절, ST-8). UI 상태(ST-1), 실행 입력과 PC 단위 상태(ST-2), 한도(ST-3, RS-5), 자식 프로세스의 고정 인자(ST-7)는 설정이 아니다. 환경 변수를 읽지 않는다(ST-4). 바로 반영하고 바로 저장하며 모르는 키는 보존한다(ST-6).
- **꾸러미.** 새 설정은 설계의 결정(결정 기록)에서 오고, 표의 행과 키는 계약 변경 꾸러미가 적는다. 그 뒤 기능 꾸러미가 코드와 화면을 짓는다(설정 11: 계약 `e50fbff` AIC-C, 구현 아래 예).
- **시험.** `hbs_workspace`(`tests/surface/contract27/settings.rs`가 `quality-rules.md`를 컴파일 때 읽는다), `hbs_view_settings`, 실행 파일을 지은 뒤 `hbstudio`.
- **예.** `66d90f1` AIC-S(설정 11: `settings.rs`의 `SETTING_KEYS` 9 → 10, `items.rs`의 `SETTINGS_ITEMS`, 계약 27의 표 시험, `quality-rules.md`, `hbs_workspace.md`, `ux.md`).
