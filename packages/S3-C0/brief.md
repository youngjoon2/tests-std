# S3-C0 3단계 비계: 새 크레이트 열다섯과 두 차선의 매니페스트, lock, 계층 줄
- package: S3-C0 | 단계: 3 | 차선: G

## 문제

- 3단계의 계약 행과 물결 꾸러미(N 계획 7.2·7.4절, G 계획 7.1·7.2절)가 쓸 크레이트 열다섯이 작업공간에 없다. 설계 11장의 크레이트 표와 `tools\policy\layers.json`의 `crates`에는 계층과 허용 간선과 함께 이미 있다(N 계획 1.3절, G 계획 부록 `part-views.md` 2.1절).
  - N 일곱: `hbs_machine_store`, `hbs_transport`, `hbs_link`, `hbs_engine_client`, `hbs_adapter`, `hbs_driver_std`, `hbs_debug`
  - G 여덟: `hbs_view_steps`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_diagram`, `hbs_station`, `hbs_runs`, `hbs_view_run`, `hbs_view_results`
- ADR 0032의 A: 이 열다섯을 비계 꾸러미 S3-C0의 한 행이 들인다. 뿌리 `Cargo.toml`, `Cargo.lock`, `tools\policy\layers.json`을 고치는 꾸러미는 단계 첫머리의 이것 하나이고, 뒤의 계약 행과 물결 꾸러미는 그 파일들과 매니페스트를 고치지 않는다(N 계획 T-13, G 계획 G-27). 그래서 뒤의 행이 쓸 간선, 기능 줄, `testBins`, 시험 전용 실행 파일의 `[[bin]]`이 이 한 커밋에 들어야 한다. 1·2단계와 달리 크레이트가 계약 행보다 먼저 빈 골격으로 들어온다(ADR 0032 A의 3, 설계 12장 3단계의 "비계"). N 계획의 "S3-C1 행 0"과 두 걸음 "S3-C0 → S3-C0g"는 이 꾸러미 하나가 되었다(판정 2절의 1).
- `hbs_workspace` → `hbs_machine_store` 간선(G OD-35)은 GUI 프로세스를 PC 단위 저장의 쓰는 표면(허용, 잠금, 통전 기록부, 허가)에 닿게 한다. 계약 51(S3-C1 g)이 앱용 읽기 전용 표면을 내고 주도 세션이 규칙을 좁히기 전까지, `hbs_workspace`는 그 간선으로 아무것도 부르지 못해야 한다. 그 규칙의 첫 걸음은 간선과 같은 커밋에 든다(G OD-41 (a), N OD-42 (a-i), N 계획 L-6, G 계획 11절의 6).

## 목표

- 작업공간 구성원이 38이다(지금 23과 새 열다섯). 새 크레이트는 빈 골격이다.
- 뒤의 3단계 꾸러미가 쓸 간선과 기능(N 계획 6절, G 계획 6.1절의 표, 아래 "계약과 접점")이 매니페스트에 있고 `Cargo.lock`이 그것을 담는다.
- `layers.json`에 두 차선의 `testBins`, `hbs_workspace`의 새 허용 간선, `hbs_workspace`에서 `hbs_machine_store`의 모든 경로를 막는 `api` 규칙이 있다.
- gpui가 빌드되는 worktree에서 핵심 gate와 전체 gate가 통과한다.

## 필독

- `D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 전체. 특히 2절의 1, 3절의 표, 4절의 9와 13. 계획과 다르면 판정이 맞다.
- `D:\hbstudio-wt\coord\packages\S3-C\step0.md` 1.1절의 F-8(차이 1), 1.2절의 V-c·V-l·V-m, 3.1, 3.2, 3.4, 3.5, 3.7절, 4절의 "S3-C0". 판정 4절의 13이 그 차이를 받아들였다.
- N 계획 `D:\hbstudio-wt\coord\packages\S3-C\plan.md`: 0.1절의 V-a~V-e, 0.4절의 T-1, T-2, T-13, 1.3절, 6절 전체, 7.2절의 S3-C0 행과 범위 요지, 7.3절의 잠금, 10절의 OD-2, OD-40, OD-42, OD-44, OD-77, OD-86, 11절의 L-4, L-5, L-6, L-7.
- N 부록의 매니페스트 표: `part-engine.md` 2절, `part-adapter.md` 2절, `part-proto.md` 2절. 계획 6절과 다르면 계획이 맞다.
- G 계획 `D:\hbstudio-wt\coord\packages\S3-CG\plan.md`: 0.2절, 0.3절의 G-25와 G-27, 1.2절의 첫 행, 2절의 D-1과 D-17, 4.1절, 6절 전체(6.5절의 V-7, V-8), 7.1절의 첫 행, 7.3절 (a), 10절의 OD-1, OD-35, OD-41, 11절의 6과 10. 부록 `part-views.md` 2.1절.
- 설계 11장(크레이트 표, 의존 규칙), 12장 3단계의 "비계", 16장 3.4절 표의 "1 비계" 행. ADR 0032의 A, C의 3, D의 6. ADR 0026의 결정 1.
- `tools\README.md`: "Adding a crate", "Layer policy", 금지 API 절의 `api` 규칙 칸과 "What the scan still cannot see", "Fixture paths", 기본 기능 빌드("Executables without fixture code")와 매니페스트의 `fixtures` 경로 검사, core 선택과 `testBins`.
- `docs\architecture\dependencies.md` 1~2장(`windows` 기능 규칙, `futures`의 `block_on` 예외). `tools\policy\layers.json` 전체.

## 계약과 접점

- 이 꾸러미에는 설명 문서도 공개 표면도 없다(G 계획 1.2절의 첫 행). 규범은 N 계획 6절과 G 계획 6.1·6.2절의 표다. 아래 표는 그것을 판정과 Step 0으로 맞춘 것이다. 순서는 `tools\README.md`의 "Adding a crate"다: `layers.json`의 항목 확인(열다섯 모두 이미 있다), 멤버와 lock, 순수 크레이트의 `clippy.toml`, `testBins`, 크레이트마다 통합 시험 대상 하나, 전체 gate.
- **빈 골격.** 새 크레이트마다 매니페스트, 빈 소스(라이브러리는 크레이트 doc 주석만 든 `src\lib.rs`, `hbs_driver_std`는 실행 파일의 소스), 통합 시험 대상 하나(`tests\<크레이트>.rs`)다(N 계획 7.2절 행 0, G 계획 4.1절). 매니페스트는 기존 꼴을 따른다(`[package]`의 작업공간 필드, `[lints] workspace = true`). 표면과 단계 표지(`NotInThisStage`)와 fixture는 그 크레이트의 계약 행이 더한다.
- **새 크레이트의 의존.** 작업공간 크레이트는 뿌리 `[workspace.dependencies]`의 path 항목을 거친다. `windows`는 기존 크레이트(`hbs_rpc`, `hbs_files`)처럼 Windows 대상 의존 `=0.62.2`다.

| 크레이트 | 계층 | 일반 의존 | dev 의존 | 그 밖 |
|---|---|---|---|---|
| `hbs_machine_store` | IO | `hbs_schema`, `hbs_catalog`, `hbs_bench`, `hbs_files`, `serde`, `serde_json`(N OD-40 (a): 저장 파일의 모양은 이 크레이트의 serde 구조체) | `hbs_testkit` | `windows` 없음(N 계획 6절. 잠금이 `std`의 Windows 확장으로 된다는 것은 추론) |
| `hbs_transport` | IO | `hbs_schema`, `hbs_bench`. `windows`의 시리얼 기능 `Win32_Devices_Communication`, `Win32_Storage_FileSystem`, `Win32_Foundation` | `hbs_testkit` | DLL 적재 기능 없음(N OD-77 (a), ADR 0032 D의 6) |
| `hbs_link` | IO | `hbs_schema`, `hbs_bench`, `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_rpc`, `hbs_wire`, `futures`(`std`, 그리고 대장의 `block_on` 예외로 `executor`) | `hbs_testkit` | |
| `hbs_engine_client` | IO | `hbs_schema`, `hbs_rpc`, `hbs_wire`, `futures`(`std`) | `futures`(`executor`), `hbs_testkit` | |
| `hbs_adapter` | IO | `hbs_schema`, `hbs_rpc`, `hbs_wire`, `futures`(`executor`), `windows`의 시스템 공통 단조 카운터 기능 하나 | `hbs_testkit` | 시험 전용 실행 파일(어댑터 런타임의 시험 장치) 하나의 `[[bin]]`과 빈 소스(N OD-44 (a)) |
| `hbs_driver_std` | 실행 파일 | `[[bin]] name = "hbs-driver-std"`. `hbs_adapter`, `hbs_transport`, `hbs_wire`, `hbs_files`, `hbs_bench`, `hbs_catalog`, `hbs_schema`, `futures`(`executor`) | `hbs_testkit` | |
| `hbs_debug` | 순수(다섯째 층) | `hbs_text`, `hbs_schema`, `hbs_plan` | `proptest`, 상류(`hbs_text`, `hbs_schema`, `hbs_plan`)의 `fixtures` | `crates\hbs_debug\clippy.toml` = `tools\policy\clippy-pure.toml`의 사본 |
| `hbs_view_steps` | UI | `gpui`, `hbs_ui`, `hbs_workspace`, `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_plan` | `gpui`(`test-support`), `hbs_workspace`·`hbs_ui`의 `fixtures`, `hbs_testkit` | `[features] fixtures` |
| `hbs_view_command` | UI | `hbs_view_steps`의 것과 `hbs_catalog`, `hbs_bench` | `hbs_view_steps`와 같다 | `[features] fixtures` |
| `hbs_view_problems` | UI | `gpui`, `hbs_ui`, `hbs_workspace`, `hbs_schema`, `hbs_text` | `hbs_view_steps`와 같다 | `[features] fixtures` |
| `hbs_view_diagram` | UI | `gpui`, `hbs_ui`, `hbs_workspace`, `hbs_plan`, `hbs_schema`, `hbs_text` | `hbs_view_steps`와 같다 | `[features] fixtures` |
| `hbs_station` | 모델 | `gpui`, `hbs_engine_client`, `hbs_schema`, `futures` | `gpui`(`test-support`), `hbs_testkit` | `[features] fixtures` |
| `hbs_runs` | 모델 | `gpui`, `hbs_engine_client`, `hbs_run_store`, `hbs_record`, `hbs_wire`, `hbs_schema`, `hbs_text`, `futures` | `hbs_station`과 같고 `hbs_record`의 `fixtures` | `[features] fixtures` |
| `hbs_view_run` | UI | `gpui`, `hbs_ui`, `hbs_station`, `hbs_runs`, `hbs_workspace`, `hbs_schema`, `hbs_text` | `hbs_view_steps`와 같고 `hbs_runs`의 `fixtures` | `[features] fixtures` |
| `hbs_view_results` | UI | `gpui`, `hbs_ui`, `hbs_runs`, `hbs_workspace`, `hbs_record`, `hbs_schema`, `hbs_text` | `hbs_view_run`과 같다 | `[features] fixtures` |

- **바뀌는 기존 파일.**

| 파일 | 바뀜 | 근거 |
|---|---|---|
| 뿌리 `Cargo.toml` | `members`와 `[workspace.dependencies]`(path 항목)에 열다섯 | N 계획 6절, G 계획 6.1절 |
| `Cargo.lock` | 새 패키지 열다섯과 위 간선. 새 외부 패키지는 없다(`futures`, `windows`, `serde`, `serde_json`, `proptest`는 이미 lock에 있다). `hbs_cli`, `hbs_transport`, `hbs_adapter`의 항목에 `"windows 0.62.2"` 줄이 생긴다(lock에 windows 판이 셋이라 판이 붙는다). 기능만 더하는 것은 lock을 바꾸지 않는다. `update` 없이 바꾼다(1단계 방식: `--locked` 없는 `cargo metadata`) | N 계획 6절, G 계획 6.1절, Step 0 3.4절과 4절 S3-C0의 2 |
| `crates\hbs_cli\Cargo.toml` | 일반: + `hbs_link`, `hbs_machine_store`, + `windows`의 `Win32_System_Console`, `Win32_System_Power`(콘솔 제어 처리기, 절전 막기와 알림). dev: + `hbs_link`, `hbs_engine`, `hbs_machine_store`의 `fixtures`(S3-GATE와 S3-N6이 쓴다). `[features]`를 두지 않는다 | N 계획 6절, Step 0 3.5절의 4와 4절 S3-C0의 4 |
| `crates\hbs_simhost\Cargo.toml` | 시험 전용 실행 파일(결함 시뮬레이터, 계획의 가칭 `hbs-sim-faults`) 하나의 `[[bin]]`. 소스는 범위 파일이 연 `crates\hbs_simhost\src\bin\` 아래의 빈 소스다. 의존 줄은 그대로다 | N 계획 6절, N OD-44 (a) |
| `crates\hbstudio\Cargo.toml` | 새 여덟의 일반 간선과 그 `fixtures`의 dev 간선 | G 계획 6.1절 |
| `crates\hbs_workspace\Cargo.toml` | 일반 `hbs_machine_store`와 dev `hbs_machine_store`의 `fixtures` | G 계획 6.1절, G OD-35 |
| `crates\hbs_rpc\Cargo.toml` | 고치지 않는다. 지금 켠 기능으로 된다 | Step 0 3.1절, 4절 S3-C0의 1 |
| `tools\policy\layers.json` `crates` | `hbs_workspace`의 `deps`에 `hbs_machine_store`. 그 밖의 `crates` 항목, `sets`, `pureOrder`, `reach`, 기존 `api` 규칙은 그대로다 | N 계획 V-a~V-e와 6절, G 계획 6.2절 |
| `tools\policy\layers.json` `testBins.map` | `hbs_cli`: 지금 것에 `hbs_driver_std`. `hbs_engine_client`: `hbs_cli`, `hbs_simhost`, `hbs_testkit`. `hbs_link`: `hbs_simhost`, `hbs_testkit`, `hbs_driver_std`. `hbs_machine_store`: `hbs_testkit`. `hbs_driver_std`: `hbs_testkit`. `hbs_adapter`: 자기 패키지(시험 장치). `hbs_station`: `hbs_testkit`. `hbs_runs`: `hbs_testkit`. `hbstudio`: `hbs_cli`, `hbs_simhost`, `hbs_testkit` | N 계획 6절, N OD-44 (a), G 계획 6.2절 |
| `tools\policy\layers.json` `api` | 규칙 하나. Step 0 3.7절의 꼴과 이름: `name` `machine-store-app`, `appliesTo` `["hbs_workspace"]`, `except` `[]`, `moduleImports` `resolve`, `ffi` `allow`, `paths` `["hbs_machine_store"]`(한 마디 경로가 접두 일치로 그 크레이트의 모든 경로를 막는다. `knowledge` 규칙과 같은 꼴), `macros`·`idents` `[]`. 다른 규칙처럼 `about`에 근거를 적는다 | G 계획 6.2절과 11절의 6, G OD-41 (a)의 첫 걸음, N 계획 L-6, Step 0 3.7절과 4절 S3-C0의 5 |

- **작성자가 정하고 보고하는 것**(N 계획 T-14의 꼴). 계획은 아래를 정하지 않았다. 정하고 고른 것, 버린 안, 이유를 보고서의 "설계 결정과 이유"에 적는다. 이름은 옛 어휘(`tools\policy\names.json`)를 쓰지 않는다.
  - 시험 전용 실행 파일 둘의 이름. `hbs-sim-faults`는 계획의 가칭이다. 그 이름을 부르는 계약 행(S3-C1 d, S3-C3a c)이 문서에 옮긴다.
  - `hbs_adapter`의 단조 카운터 기능의 이름(N 계획 6절: 작성자가 매니페스트에 적는다).
  - N 일곱의 `[features]`와 기능 전달. 다른 매니페스트가 이름 부르는 `fixtures`(`hbs_link`, `hbs_machine_store`, 그리고 G 여덟)는 있어야 한다. 연습 세션의 표면은 `hbs_engine`과 `hbs_link`의 `fixtures` 기능 뒤에 온다(ADR 0032 C의 3, Step 0 4절의 S3-C1b·S3-C2b). 뒤의 행은 매니페스트를 고치지 못하므로 그 뜻에 비추어 정한다. `fixtures`는 dev 간선으로만 켠다(기본 기능이나 일반 간선이 그것을 켜면 gate의 매니페스트 검사가 거절한다).
- **gate가 보는 것과 못 보는 것.**
  - 전체 gate는 작업공간의 모든 실행 파일(시험 전용 둘 포함)을 기본 기능으로 다시 짓는다. `required-features`로 빼지 못한다(`tools\README.md`).
  - 쓰지 않는 간선(`hbs_cli` → `hbs_link`, `hbs_machine_store`, `windows` 같은 것)은 gate를 지난다. gate에는 쓰지 않는 의존의 검사가 없다(Step 0 3.2절). 간선을 쓰게 하려고 코드를 더하지 않는다. 단계 끝에 남는 간선은 주도 세션의 단계 끝 점검과 S3-R이 본다(판정 4절의 9).
  - FFI 선언은 `hbs_rpc`, `hbs_testkit`, `hbs_transport`에 허용된다. 장비 API와 `std::net`은 `hbs_transport`와 `hbs_testkit`(루프백)뿐이다(`layers.json`의 `ffi`, `device` 규칙. Step 0 1.1절의 차이 1).
- **장비 안전.** 이 꾸러미는 동작하는 코드를 더하지 않는다. 시험은 장비, 포트, 벤더 DLL, 네트워크를 열지 않고 TCP도 쓰지 않는다(ADR 0030. 이 꾸러미는 N 계획 L-4의 루프백 목록 밖이다). 새 간선과 기능 줄(`hbs_cli`의 `hbs_link`와 콘솔·절전 기능, `hbs_transport`의 시리얼 기능)은 아무 코드도 부르지 않는다. 실장비 연결이나 무장을 켜는 스위치나 길이 생기지 않는다(N 계획 T-1, AGENTS 3절).
- **승인된 의존성 변경.** 위 두 표의 것만. 새 외부 크레이트는 없다. 의존성 대장의 사용처 줄은 주도 세션이 고친다(N 계획 L-7, G 계획 6.4절).
- **곁에 도는 꾸러미.** 같은 걸음에 S3-CB(`hbs_bench`), S3-N8(`hbs_script`)이 다른 worktree에서 돈다. 그 크레이트들은 이 꾸러미의 범위 밖이다. S3-CS는 이 꾸러미가 병합된 뒤에 시작한다(판정 3절).

## 범위 밖

- 어느 크레이트의 공개 표면, 골격, 단계 표지, fixture, 설명 문서. 그 크레이트의 계약 행이다(N 계획 7.2절, G 계획 7.1절).
- `api` 규칙의 좁힘(S3-C1 g 병합 뒤, 행 d1 앞에 주도 세션의 정책 조정, G OD-41). 규칙 6의 `api` 규칙(S3-C3a 행 d 병합 때 주도 세션, ADR 0032 O). 연습 세션 표면을 보는 새 정책은 없다(Step 0 3.5절, 4절의 S3-C1b).
- `docs\`(의존성 대장의 사용처 줄, 등록부 포함), `tools\README.md`, `tools\policy\names.json`, `wire-fields.txt`, `wire-keys.txt`, `fixtures\`, `packs\`. 주도 세션이나 다른 행의 것이다.
- `crates\hbs_rpc\Cargo.toml`(Step 0 3.1절).
- 고칠 것이 보이면 고치지 않고 보고서의 "리드에게 요청"에 적는다.

## 수용 기준

1. 이 가지에서 핵심 gate(이 꾸러미의 범위 파일)와 전체 gate(`-Mode full`)가 통과한다. 전체 gate의 기본 기능 빌드가 새 실행 파일 셋(`hbs-driver-std`와 시험 전용 둘)을 `fixtures` 없이 짓는다.
2. 작업공간 구성원은 38이다. 새 열다섯의 이름과 계층은 설계 11장의 크레이트 표와 `layers.json`의 `crates` 그대로이고, 크레이트마다 통합 시험 대상이 하나다.
3. 새 크레이트는 비어 있다: 공개 항목, `NotInThisStage`, `fixtures` 모듈과 손으로 지은 값이 없다. 시험 대상은 컴파일된다.
4. "계약과 접점"의 두 표가 적은 간선과 기능이 모두 매니페스트에 있고, 그 밖의 간선, 외부 크레이트, `windows` 기능은 없다. 보고서가 더한 간선과 기능마다 그것을 쓸 계약 행이나 물결 꾸러미를 계획에서 댄다.
5. `Cargo.lock`의 바뀜은 새 패키지 열다섯과 4의 간선이 낳는 줄뿐이다. 새 외부 패키지가 없고 판이 바뀐 패키지가 없으며, Windows 그래프의 `windows`는 0.62.2 하나다.
6. `layers.json`의 바뀜은 `crates.hbs_workspace.deps`의 `hbs_machine_store`, 위 표의 `testBins.map` 줄, `api`의 규칙 하나뿐이다.
7. `hbs_workspace`의 소스나 시험이 `hbs_machine_store`의 어떤 경로를 부르면 gate의 `layers` 단계가 새 규칙의 이름과 그 파일·줄로 실패한다(G 계획 V-8의 첫째). 보고서에 그것을 보인 탐침의 명령과 실패 줄이 있다. 탐침은 커밋하지 않는 임시 변경이다: `hbs_workspace`의 파일 하나에 줄 하나를 넣고 `-Mode full` gate의 `layers` 단계 실패를 본 뒤 되돌린다(`-Mode full`에는 경로 단계가 없다). 이 지시는 범위 밖 파일의 이 임시 변경 하나만 허락한다. 되돌린 뒤의 작업 트리에서 수용 1의 gate를 돌린다.
8. 핵심 gate가 `hbs_station`, `hbs_runs`, `hbstudio`의 `testBins` 실행 파일을 짓고 통과한다(G 계획 V-7). 보고서에 그것을 보이는 gate 출력 줄이 있다.
9. 바뀐 경로는 모두 범위 파일 안이다: 기존 크레이트의 `src`와 `tests`(범위 파일이 연 `hbs_simhost`의 `src\bin\` 말고), `docs\`, `fixtures\`, `packs\`, `layers.json` 밖의 `tools\`, `crates\hbs_rpc\Cargo.toml`은 그대로다.

## 추측 금지

- 계획의 간선이나 기능이 gate(`layers`의 deps, reach, gpui 종류, `api`, 매니페스트의 `fixtures` 경로 검사, clippy 설정의 짝)에 막히면 정책이나 간선을 바꿔 넘기지 않는다. 멈추고 보고한다.
- 계획에 없는 간선, 외부 크레이트, `windows` 기능을 더하지 않는다. 부록이 더 적은 간선(예: `part-adapter.md` 2절의 `hbs_adapter` dev 상류 `fixtures`)이나 뒤의 행에 필요해 보이는 간선은 더하지 않고 "리드에게 요청"에 적는다. 뒤의 행은 매니페스트를 고치지 못하므로(T-13, G-27) 주도 세션이 병합 전에 정한다. 특히 `hbs_machine_store`의 `windows`(계획은 없음, 추론에 기댄다)와 `hbs_rpc`의 기능(Step 0 3.1절은 컴파일로 확인하지 않았다)이 그렇다.
- `Cargo.lock`이 이름 댄 것 밖으로 바뀌면(판이 바뀐 패키지, 새 외부 패키지) 손으로 고치거나 `update`하지 않는다. 멈추고 보고한다.
- `testBins`의 `hbs_adapter`: 계획은 자기 패키지를 둔다(N OD-44 (a)). `tools\README.md`는 cargo가 자기 패키지의 실행 파일을 그 시험에 스스로 짓는다고 적는다. 계획 밖의 패키지를 더하지 않고, 자기 패키지를 두는 것이 gate에서 문제를 내면 보고한다.
- `api` 규칙을 계획보다 넓히거나 좁히지 않는다.
- V-7이나 V-8의 첫째가 서지 않으면 우회하지 않고 보고한다. 주도 세션이 G OD-1이나 OD-41을 다시 정한다.

## 검토

- 별도 검토가 하나 있다(판정 2절의 1). 동작은 없지만 ADR 0026 결정 1의 크레이트 다섯(`hbs_transport`, `hbs_link`, `hbs_adapter`, `hbs_driver_std`, `hbs_machine_store`)과 `hbs_cli`, `hbs_simhost`의 매니페스트, `hbs_transport`의 시리얼 Win32 기능, `hbs_cli`의 콘솔·절전 기능, `testBins`, `hbs_workspace`의 새 간선과 `api` 규칙을 든다(N 계획 7.2절 S3-C0 행). 받아들인 결함은 한 번의 수정 회차로 고친다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S3-C0\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- 핵심 gate에 더해 같은 worktree에서 전체 gate를 돌리고 그 요약부도 원문 그대로 붙인다: `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full`
- 보고서에 적을 것: 간선과 기능마다 그것을 쓸 계약 행이나 물결 꾸러미(수용 4). `Cargo.lock`의 바뀜 요약(새 패키지, 새 간선 줄, 새 외부 패키지 0. 수용 5). 정한 이름과 기능, 그 이유("작성자가 정하고 보고하는 것"). V-7과 V-8의 첫째의 답(수용 7, 8). 의존성 대장 1장 표에 주도 세션이 적을 새 사용처(`gpui`, `futures`, `windows`, `serde`, `serde_json`, `proptest`).

## 주도 세션의 결정 (띄우기 전, 앞의 글보다 앞선다)

`D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 6절. 이 꾸러미에 닿는 것:

1. **차례.** S3-C0(`g1`)과 S3-CB(N)와 S3-N8(N)이 곁에 돈다. S3-CS(`g2`)는 S3-C0과 S3-CB가 병합된 뒤에 시작한다(I8의 `[image]` 선언 키를 S3-CS가 읽는다). 걸음 2의 S3-C1 b·d, S3-C2a, S3-C2f, S3-C1b의 base에는 S3-CS가 있다(같은 `hbs_cli`·`hbs_simhost`·`hbs_record`·`hbs_wire`·`hbs_engine` 파일의 다른 자리를 고친다).
2. **S3-C0.**
   - `tools/README.md`(금지 API 절의 `api` 규칙 목록)를 `protected`로, `docs/architecture/dependencies.md`(1장의 사용처 줄)를 `path`로 범위에 더한다. 같은 병합에서 맞춘다.
   - 부록(`part-*.md` 2절)이 든 dev 간선도 넣는다. 이 꾸러미 뒤로 매니페스트를 고칠 행이 없기 때문이다(T-13). 간선마다 쓸 행을 보고서에 적는다.
   - `hbs_machine_store`는 `windows`를 쓰지 않는다(저장은 프로세스와 OS 잠금을 다루지 않는다, V-b. 살아 있음은 호스트가 값으로 준다).
   - 수용 7(V-8의 첫째)을 범위 밖 파일의 임시 변경으로 보이지 않는다(AGENTS 7절). 범위 안에서 보일 수 없으면 "확인 못 함"으로 보고하고, 주도 세션이 규칙을 좁힐 때 직접 본다.
   - `testBins`의 `hbs_adapter` 자기 항목은 OD-44 (a)대로 둔다. 문제가 나면 보고한다.
