# S3-C0 검토
- reviewed_commit: c0d17f201fb10d5f1bc59859ffabfbe4e629c10e | base: b1900ccaa95510b8e3559306bef7637da701c7f5 | verdict: PASS

차단과 주요는 없고 경미가 다섯이다. 다만 K1(`hbs_cli`의 절전 알림 기능)은 병합 전에 주도 세션이 정해야 한다. T-13·G-27 때문에 이 꾸러미 뒤로는 매니페스트를 고칠 행이 없다.

이 검토는 세 렌즈(계약, 정직성·안전, 계층)의 검토를 묶은 것이다. 렌즈끼리 어긋난 곳은 diff와 원본을 다시 읽어 정했다: 수용 7·8의 판정, 보고서 수용 7의 글을 결함으로 둘지 계약의 문제로 둘지.

## 수행한 검증
- 읽은 문서
  - 꾸러미: `brief.md`(끝의 "주도 세션의 결정" 포함), `scope.txt`, `fix.md`, `report.md`.
  - 판정과 Step 0: `S3-C\decisions.md`(2·4·6·8절), `step0.md` 1.1·1.2절, 3.1~3.7절, 4절의 S3-C0.
  - N 계획: 0.1절(V-a~V-m), 0.4절(T-1, T-13), 1.3절, 6절, 7.2~7.4절, OD-2·40·42·44·77·86.
  - G 계획: 0.2·0.3절, 4.1절, 6.1·6.2·6.5절(V-7, V-8), OD-35·41.
  - 부록: `part-engine.md`, `part-adapter.md`, `part-proto.md`의 2절, `part-views.md` 2.1·2.2절.
  - 설계와 지침: 설계 11장(크레이트 표, 규칙 1~7), worktree의 AGENTS.md 5절(Rev 15, 규칙 6의 새 글).
  - 도구와 대장: `tools\README.md`(Executables, Layer policy, 금지 API, Fixture paths, "The `fixtures` feature in the manifests", Adding a crate, 기본 기능 빌드), `dependencies.md` 1~2장.
- `git diff b1900cc...c0d17f2`를 끝까지 읽었다. 경로는 58개이고 커밋은 21108c1과 c0d17f2 둘이다. 커밋 메시지도 읽었다.
- 매니페스트 대조
  - 대상: 새 열다섯과 바뀐 기존 다섯(`hbs_cli`, `hbs_simhost`, `hbs_workspace`, `hbstudio`, `hbs_files`). `hbs_rpc` 매니페스트도 전부 읽었다.
  - 맞춰 본 것: 지시서 두 표, 계획, 부록, `layers.json`의 `crates`·`reach`, 설계 11장 표, AGENTS 5절 규칙 2·3·4·6.
  - `fixtures` 전달: "일반 작업공간 의존 가운데 `fixtures`가 있는 것을 모두 켠다"는 주석이 맞는지, 그 기능을 가진 크레이트 목록으로 확인했다.
- `Cargo.lock`
  - 209줄이 늘고 지운 줄은 0이다.
  - 새 `[[package]]` 열다섯에는 source와 checksum이 없다. 의존 줄은 매니페스트와 같다.
  - `"windows 0.62.2"`는 `hbs_cli`, `hbs_transport`, `hbs_adapter`에만 새로 생겼다.
- 의존성 대장: 1장의 `gpui`, `serde`, `serde_json`, `futures`, `windows`, `proptest` 줄을 모든 매니페스트의 선언(`git grep`)과 맞췄다.
- 규칙이 실제로 막는지 코드로 보았다.
  - `RustScan.cs:286`, `:597-612`: 한 마디 경로 `hbs_machine_store`가 그 경로와 그 아래 경로를 접두 일치로 모두 잡는다.
  - `gate.ps1:1738-1748`: 핵심 모드의 `testBins`는 선택된 크레이트들의 목록을 합치고 겹침을 없앤다.
- `crates/hbs_debug/clippy.toml`은 `tools/policy/clippy-pure.toml`과 바이트가 같다(SHA-256, blob 해시).
- 기능의 cfg를 원본에서 읽었다(컴파일은 하지 않음).
  - cargo 레지스트리의 windows-0.62.2 소스: `System/Power`, `System/Console`, `System/Performance`, `Storage/FileSystem`, `Devices/Communication`, `System/JobObjects`, `System/Threading`, 그리고 그 크레이트 `Cargo.toml`의 기능 의존.
  - 고정 커밋 Zed(e8bc16a)의 뿌리 `Cargo.toml`: `[workspace.dependencies.windows]`(1017-1034행).
- gate 로그(`target\s3c0\`)
  - `gate-core-row2b.log`: 커밋(06:17:09) 뒤인 06:18:39에 PASS.
  - `gate-full-row2b.log`: PASS. 기본 기능 빌드 줄에 새 실행 파일 셋이 있고 "none with fixtures on"이다.
  - `probe-v8.log`: 실패 줄 둘. `probe-v8.ps1`의 내용도 읽었다.
  - 요약 줄은 보고서 원문과 같다(PASS, 실패, 빌드 줄을 맞춰 봄).
- 흔적
  - g1의 `git status --short --ignored`에는 `target/`만 나온다.
  - 보호 뿌리 파일(`rust-toolchain.toml`, `.cargo/`, `ops/`, `rustfmt.toml`, `clippy.toml`, `deny.toml`, `.gitattributes`, `.gitignore`)은 diff에 없고 git config도 그대로다.
  - coord에서 바뀐 것은 `packages/S3-C0/report.md`뿐이고, main은 깨끗하다.
- private 값: diff와 보고서를 훑었다. 드라이브 경로, 사용자 이름, 메일, COM 번호, 사설 주소가 없다.
- 시험의 질
  - 새 시험 함수는 없다. 새 통합 시험 대상 열다섯은 doc 주석뿐인 비계이고, 수용 2·3이 그것을 요구한다. 그러니 변이를 이름 붙일 시험이 없고, 이것은 결함이 아니다.
  - 수용 기준은 gate 단계(layers, scans, 기본 기능 빌드, 테스트 빌드)와 보고서의 탐침으로 확인한다(아래 대조).
- 묶으면서 다시 본 것
  - 판정 6절 2의 넷째 항(`brief.md:129`)과 보고서 수용 7·8(`report.md:146-177`).
  - `gate.ps1`의 `testBins` 코드, `layers.json`의 diff(열쇠 열 개의 철자).
  - `tools/README.md:320-325`를 Step 0 3.7절과 맞춰 봄.
  - windows 소스의 cfg 줄: `Power/mod.rs:294-296·347-349·472-474·479-481·507`, `FileSystem/mod.rs:359-361·2112-2114·2870-2872`, `Communication/mod.rs:116·176-178`, 그 크레이트 `Cargo.toml:702`.
  - 모든 매니페스트의 `windows` 선언(`git grep`), "Fixture paths" 인용(`git grep`, 커밋과 base).
- cargo와 gate는 돌리지 않았다(지시).

## 수용 기준 대조
1. 충족(로그로 확인, 다시 돌리지 않음).
   - 핵심 gate와 전체 gate가 PASS다.
   - 전체 gate의 기본 기능 빌드 줄이 `hbs-sim-faults`, `hbs-adapter-rig`, `hbs-driver-std`를 들고 "none with fixtures on"이다.
   - 지어진 크레이트가 37인 것은 맞다. 의존받지 않는 라이브러리 `hbs_debug`는 실행 파일 빌드에 들지 않는다.
2. 충족.
   - 구성원은 38이다(`Layers: 38`).
   - 새 열다섯의 이름과 계층이 설계 11장 표와 `layers.json` `crates`와 같다: IO 다섯, 실행 파일 `hbs_driver_std`(bin만), 순수 `hbs_debug`, 모델 둘, UI 여섯.
   - 크레이트마다 `tests\<크레이트>.rs`가 하나다.
3. 충족.
   - 새 소스는 `//!`뿐이고, 실행 파일 셋에는 `fn main() {}`이 더 있다.
   - `pub` 항목, `NotInThisStage`, `src\fixtures\`, `allow`가 없다.
4. 충족. 두 표의 간선과 기능이 모두 있다.
   - 표 밖의 것은 셋뿐이고 모두 근거가 있다.
     - 판정 6절 2가 허락한 부록 dev 간선 둘: `hbs_machine_store` dev `proptest`, `hbs_adapter` dev `hbs_schema` `fixtures`.
     - fix.md의 넷.
     - `hbs_machine_store`의 `serde` `derive`. 기능이고, 설계 결정 4에 이유가 있으며 lock을 바꾸지 않는다.
   - `windows`가 있는 곳은 셋이다.
     - `hbs_transport`(시리얼). 장비 API 기능 `Win32_Devices_*`는 여기에만 있다.
     - `hbs_adapter`(`Win32_System_Performance`).
     - `hbs_cli`(`Win32_System_Console`, `Win32_System_Power`).
   - `hbs_machine_store`, `hbs_link`, `hbs_engine_client`에는 `windows`가 없다. `hbs_machine_store`는 판정 6절 2대로다.
   - 보고서 4의 표가 간선과 기능마다 쓸 행을 댄다. 견주어 본 행은 모두 계획에 있다. 다만 `hbs_cli` Windows 행의 "알림"은 F1 참조.
5. lock 쪽은 충족이다. 새 외부 패키지와 판이 바뀐 패키지가 없다. Windows 그래프의 `windows`가 0.62.2 하나라는 것은 보고서의 `cargo tree` 출력에 기댄다.
6. 충족. 바뀐 것은 셋뿐이고, 그 밖은 그대로다.
   - `crates.hbs_workspace.deps`의 `hbs_machine_store`.
   - `testBins.map` 열 줄: 지시 표의 아홉과 fix.md 4의 `hbs_simhost`.
   - `api` 규칙 `machine-store-app` 하나. 꼴은 Step 0 3.7절 첫 걸음 그대로다.
7. 이 커밋의 worktree에서는 확인 못 함이다. 판정 6절 2가 범위 밖 파일의 임시 변경을 막았다.
   - 사본 탐침의 결과는 있다. 커밋 21108c1의 사본(`target\s3c0\probe-v8`)에서 layers 단계가 `machine-store-app`의 이름과 `src/lib.rs:116`, `tests/hbs_workspace.rs:68`로 실패했다(`probe-v8.log`).
   - 보고서는 이것을 "섰다"로 적었다(F3). 탐침 방식을 받을지는 K5다.
8. 충족.
   - 핵심 gate가 `cargo build -j 2 -p hbs_adapter -p hbs_simhost -p hbs_testkit -p hbs_driver_std -p hbs_cli --bins`로 `hbs_station`, `hbs_runs`, `hbstudio`의 `testBins` 실행 파일을 지은 뒤 `cargo test`를 지났다.
   - 선택 줄에 세 크레이트가 있다. 맵 열쇠의 철자는 이 검토가 읽어서 확인했다.
   - 다만 그 빌드 줄 하나로는 세 항목이 작동하는지 가를 수 없다(F4).
9. 충족.
   - `Paths: 58 changed path(s) authorized`이고, diff의 58 경로와 같다.
   - 기존 크레이트의 src와 tests(`hbs_simhost/src/bin/` 말고), `fixtures/`, `packs/`, `hbs_rpc/Cargo.toml`은 그대로다.
   - `tools/`에서는 `layers.json`과 README만, `docs/`에서는 `dependencies.md`만 바뀌었다.

계층과 안전 쪽에서 본 것
- **규칙 3.** lock에서 `hbs_transport`에 의존하는 것은 `hbs_driver_std` 하나다. `device`, `ffi` 규칙은 그대로다.
- **규칙 4.**
  - `hbs_link`에 의존하는 것은 `hbs_cli` 하나다.
  - `hbs_station`과 `hbs_runs`는 `hbs_engine_client`로만 엔진에 닿고, `hbs_engine_client`에는 `hbs_engine`이 없다.
  - 새 길 `hbs_workspace → hbs_machine_store → hbs_files → hbs_plan`은 `hbs_engine`에 닿지 않는다.
- **규칙 6.** `hbs_simhost`와 `hbs_sim`의 의존 줄은 그대로이고, 드라이버나 기술 파일 파서로 가는 간선이 없다. `hbs_simhost`의 `testBins`는 `hbs_testkit`뿐이다.
- **뷰.** `hbs_ui`, 모델, 순수 크레이트에만 의존하고 `hbs_testkit`은 dev로만 쓴다(기존 뷰의 전례).
- **`machine-store-app`.**
  - `appliesTo` `["hbs_workspace"]`, `paths` `["hbs_machine_store"]`, `moduleImports` `resolve`이고 시험에도 걸린다.
  - 다시 내보내는 길도 막혀 있다. `hbs_workspace`의 deps(`@pure_data`, `hbs_wire`, `hbs_files`) 가운데 `hbs_machine_store`에 닿는 크레이트가 없다.
  - GUI 프로세스의 다른 크레이트(뷰, `hbstudio`, `hbs_station`, `hbs_runs`)는 deps로 `hbs_machine_store`를 직접 부를 수 없다.
- **시험 전용 실행 파일.**
  - 둘 다 제품 패키지 안의 별도 `[[bin]]`이고, 이름이 제품 이름과 다르다.
  - 시험은 실행 파일을 정확한 이름으로 골라 배치에 복사한다(`hbs_cli` `tests/support/mod.rs`. `hbs.exe`는 `hbs-sim.exe`를 정확한 이름으로 찾는다, OD-7). 그래서 제품 자리에 섞이지 않는다.
  - 실행 파일을 모아 옮기는 스크립트는 `ops/`와 `tools/`에 없다.
  - 기본 기능 빌드에서 `fixtures` 없이 지어진다.
- **장비 안전.** 동작하는 코드가 없다. 시리얼·콘솔·절전 기능 줄은 아무것도 부르지 않는다. 실장비 연결이나 무장을 켜는 길이 생기지 않았다.

## 결함
F1 [경미] 기능 줄의 근거 주석과 대장의 용도 칸이, 선언한 기능이 열지 않는 API를 연다고 적는다.
   - 위치
     - `crates/hbs_cli/Cargo.toml:31-32`: "power notifications (Win32_System_Power)".
     - `crates/hbs_transport/Cargo.toml:15-16`: "CreateFileW (Win32_Storage_FileSystem)".
     - `docs/architecture/dependencies.md:18`, `windows` 행의 `hbs_cli`: "절전 막기·알림: Win32_System_Console, Win32_System_Power".
     - 보고서 수용 4 표의 `hbs_cli` Windows 행(`report.md:114`).
   - 어긴 요구
     - 대장 1장 `windows` 기능 규칙("그 목록은 그 크레이트의 매니페스트가 원천").
     - AGENTS 2절 1(선언한 대로만 안다).
     - 지시서 "추측 금지"(뒤의 행에 필요해 보이는 것은 더하지 않고 "리드에게 요청"에 적는다).
   - 실패 방식
     - windows-0.62.2에서 절전 알림을 등록하는 함수는 모두 `#[cfg(feature = "Win32_UI_WindowsAndMessaging")]` 아래에 있다.
       - `Power/mod.rs:294-296` `PowerRegisterSuspendResumeNotification`, `:347-349` `PowerSettingRegisterNotification`, `:472-474` `RegisterPowerSettingNotification`, `:479-481` `RegisterSuspendResumeNotification`.
       - 깃발 타입 `REGISTER_NOTIFICATION_FLAGS`가 `UI/WindowsAndMessaging`에 있기 때문이다.
       - 선언한 두 기능으로 되는 것은 절전 막기 `SetThreadExecutionState`(`:507`)뿐이다.
     - `CreateFileW`(`Storage/FileSystem/mod.rs:359-361`)는 `Win32_Security` 아래에 있다. `ReadFile`·`WriteFile`(`:2112-2114`, `:2870-2872`)과 `WaitCommEvent`(`Devices/Communication/mod.rs:176-178`)는 `Win32_System_IO` 아래에 있다. 둘 다 `hbs_transport` 매니페스트에 없다.
     - 그래서 주석과 대장을 믿고 쓰면 빌드 선택에 따라 실패한다.
       - S3-N4e가 `PowerRegisterSuspendResumeNotification`을 쓰면 `cargo build -p hbs_cli`가 이름을 찾지 못한다. `hbs_cli` 그래프에서 `windows`의 기능은 `hbs_rpc`, `hbs_files`, `hbs_cli`의 것뿐이다.
       - S3-N5a가 주석대로 `CreateFileW`를 쓰면 `-p hbs_transport` 홀로인 선택에서 실패한다. `hbs_rpc`의 `Win32_Security`가 없기 때문이다.
     - `--workspace` 빌드(전체 gate)에서는 Zed의 `windows` 기능 통일로 같은 코드가 컴파일된다(K3).
     - 관찰: 매니페스트, 대장, 보고서가 "알림"과 `CreateFileW`를 선언한 기능의 몫으로 적고, "리드에게 요청"에는 이 틈이 없다.
     - 기대: 주석과 대장은 선언한 기능이 실제로 여는 API만 적는다. 틈은 "리드에게 요청"에 적는다.
     - 계약 쪽 영향은 K1·K2에 있다.

F2 [경미] `tools/README.md:323-325`: "the lead narrows the rule … so that it blocks every path outside that surface and the `fixtures` writer".
   - 어긴 요구: Step 0 3.7절. 허용 목록의 꼴은 없다. 좁힘은 쓰는 표면을 열거하는 금지 목록뿐이고, 뒤에 더한 쓰기 항목은 목록에 더할 때까지 지나간다(한계 (i)).
   - 실패 방식
     - 상태: 좁힌 뒤 `hbs_machine_store`에 새 쓰기 항목이 더해진다.
     - 관찰: README를 읽은 에이전트는 그 항목이 막힌다고 믿는다. 규칙은 그 항목을 열거하기 전까지 지나보낸다.
     - 기대: 문서가 좁힘의 실제 꼴(열거한 경로만 막음)을 적는다.

F3 [경미] `report.md:146-169`, 수용 7의 머리 "섰다. 다만 worktree 밖의 사본에서 보였다". 같은 글이 `report.md:302`와 요청 2(`:333`)에도 있다.
   - 어긴 요구: 지시서 "주도 세션의 결정" 2의 넷째 항(`brief.md:129`). 범위 밖 파일의 임시 변경으로 보이지 않고, 범위 안에서 보일 수 없으면 "확인 못 함"으로 보고한다.
   - 실패 방식
     - 관찰: 범위 밖 파일 둘(`hbs_workspace`의 `src/lib.rs`, `tests/hbs_workspace.rs`)의 사본을 고친 트리에서 얻은 결과를 수용 7의 "섰다"로 적었다.
     - 그 트리는 커밋과 다르다. `legacy\`와 `rust-toolchain.toml`이 없고, 막이 파일 `probe-backstop.txt`가 더 있다.
     - 주도 세션이 머리만 읽으면 V-8의 첫째가 이 커밋에서 섰다고 받아 OD-41 (a)를 굳힌다.
     - 기대: "확인 못 함"이라 적고, 사본의 결과는 참고로 딸린다(판정대로).

F4 [경미] `report.md:170-177`, 수용 8의 근거 줄 `cargo build -j 2 -p hbs_adapter -p hbs_simhost -p hbs_testkit -p hbs_driver_std -p hbs_cli --bins`.
   - 어긴 요구: 수용 8("hbs_station, hbs_runs, hbstudio의 testBins 실행 파일을 짓는다 … 보고서에 그것을 보이는 gate 출력 줄이 있다"), G 계획 V-7.
   - 실패 방식
     - `gate.ps1`의 핵심 모드는 선택된 크레이트들의 목록을 합친다. 같은 선택의 `hbs_engine_client`가 이미 `hbs_cli`, `hbs_simhost`, `hbs_testkit`을 부른다.
     - 그래서 `testBins.map`에서 `hbs_station`, `hbs_runs`, `hbstudio` 세 줄을 지워도 같은 빌드 줄이 나온다.
     - 관찰: 보고서가 댄 줄은 세 항목이 작동하는지 가르지 못한다. 이 검토는 열쇠 철자와 gate 코드를 읽어서 충족으로 보았다.
     - 기대: G 크레이트만 선택된 실행에서 그 실행 파일이 지어짐을 보이는 줄, 또는 그 줄이 가르지 못한다는 기록.

F5 [경미] `report.md:349-352`, 리드에게 요청 9.
   - 어긴 요구: 지시서 "범위 밖"의 끝 문장(고칠 것은 "리드에게 요청"에 적는다), 보고의 정확성.
   - 실패 방식
     - 관찰: 요청은 근거 이름이 어긋난 인용 "Fixture paths"를 `hbs_machine_store` 매니페스트 하나의 문제로 적는다.
     - 같은 인용이 이 꾸러미의 새 매니페스트 열 곳에 있다: `hbs_link:11`, `hbs_machine_store:12`, `hbs_station:11`, `hbs_runs:11`, `hbs_view_steps`·`_command`·`_problems`·`_diagram`·`_run`·`_results`의 11행.
     - 기존 넷(`hbs_ui`, `hbs_shell`, `hbs_view_source`, `hbstudio`)이 base에서 이미 같은 인용을 쓴다. 이미 있던 관례다.
     - 주도 세션이 요청 9만 보고 정하면 한 파일만 고치거나 판단한다. 나머지 아홉은 뒤의 행이 고칠 수 없다(T-13, G-27).
     - 기대: 요청이 그 인용을 지닌 새 매니페스트를 모두 이름 부르고, 기존 전례도 적는다.

(그 밖의 결함은 없다. 이유 없는 `allow`, 삼킨 오류, 범위 밖 변경, 쓰지 않는 코드나 중복 구현(골격 말고), private 값도 없다.)

## 계약의 문제
K1 (병합 전에 정할 것) `hbs_cli`의 기능 목록으로는 S3-N4e의 "절전 알림"을 지을 수 없다.
   - N 계획 6절과 지시서 표는 `hbs_cli`에 `Win32_System_Console`·`Win32_System_Power`만 준다. 그런데 S3-N4e(N 계획 7.4절)는 절전 알림을 엔진 입력으로 옮기는 호스트 함수를 쓴다(OD-31, OD-90, part-proto 1.2절 3).
   - windows-0.62.2에서 그 등록 함수는 모두 `Win32_UI_WindowsAndMessaging` 아래에 있다(F1). 표준 라이브러리에는 대신할 길이 없다.
   - N 작업공간 크레이트 가운데 그 기능을 켜는 것은 없다. `hbs_files`의 `Win32_UI_Shell`은 `Win32_UI`만 켠다(windows `Cargo.toml:702`).
   - 그래서 N worktree(gpui 없음)의 S3-N4e는 그 부름을 컴파일하지 못한다. `hbs_cli`는 `ffi` 규칙 아래라 직접 선언할 수도 없다.
   - 반대로 g1의 전체 gate에서는 Zed 뿌리 `[workspace.dependencies.windows]`(1017-1034행)가 그 기능을 켜서, 기능 통일로 지나간다. 주도 세션의 병합 gate가 이 틈을 보지 못한다.
   - 절전 막기(`SetThreadExecutionState`, `PowerSetRequest`)는 지금 기능으로 된다. `PowerCreateRequest`의 `Win32_System_Threading`은 `hbs_rpc`의 일반 의존에서 통일되어 들어온다.
   - T-13 때문에 뒤의 행은 매니페스트를 고칠 수 없다. 기능을 더할지 S3-N4e의 범위를 바꿀지를 병합 전에 정해야 한다.

K2 `hbs_transport`의 계획 기능(`Win32_Devices_Communication`, `Win32_Storage_FileSystem`, `Win32_Foundation`)이 1부의 "시리얼 열기"에 족한지는 쓰는 길에 달려 있다.
   - 족한 길
     - `std::fs::OpenOptions`(`share_mode(0)`)로 `\\.\COMn`을 열고, `AsRawHandle`로 `SetCommState`·`SetCommTimeouts`를 부르고, std로 읽고 쓴다.
     - 또는 cfg 없이 열린 `OpenCommPort`(`Devices/Communication/mod.rs:116`)를 쓴다.
   - 모자란 길: windows 크레이트의 `CreateFileW`, `ReadFile`, `WriteFile`, `WaitCommEvent`. 이 길은 `Win32_Security`·`Win32_System_IO`가 든다.
   - 그 둘은 각각 `hbs_rpc`(N)와 gpui(G)의 통일로만 켜진다. 그래서 같은 코드가 선택이나 차선에 따라 컴파일되기도 하고 안 되기도 한다.
   - 어느 길로 갈지는 계약 32c(S3-C3a b)가 정하는데, T-13 아래에서는 그 행이 기능을 더할 수 없다. 막는 문제는 아니지만 병합 전에 알아야 한다.

K3 기능 통일 때문에, 기능을 빼 두는 것만으로는 매니페스트의 약속이 지켜지지 않고 gate는 이것을 보지 못한다. 이 꾸러미가 만든 문제는 아니다. S3-N5a·S3-N4e·S3-G3의 검토와 S3-R의 렌즈에 둘 일이다.
   - gpui_windows는 windows 0.62에 `Win32_System_LibraryLoader`, `Win32_Security`, `Win32_System_IO`, `Win32_UI_WindowsAndMessaging`을 켠다(Zed `Cargo.toml:1017-1034`).
     - 그래서 `--workspace` 빌드에서는 `hbs_transport` 안의 `LoadLibraryW`도 컴파일된다.
     - `device` 규칙은 `hbs_transport`를 예외로 둔다.
     - "No DLL loading in part 1"(OD-77 (a))을 지켜 주는 것은 격리 빌드와 검토뿐이다.
   - gpui는 `futures`를 기본 기능(`executor` 포함)으로 의존한다(Zed `Cargo.toml:638`, gpui `Cargo.toml:74`).
     - 그래서 `hbs_station`과 `hbs_runs`에서는 어느 빌드에서나 `futures::executor::block_on`이 컴파일된다.
     - 대장의 "gpui가 있는 프로세스에서는 gpui 실행기만"을 막는 것이 없다.

K4 `dependencies.md:26`(이 꾸러미가 고치지 않은 `windows` 기능 규칙 문단)과 판정 6절 2가 어긋난다.
   - 그 문단은 `hbs_machine_store`를 "파일과 known folder와 잠금"의 예상 용도에 둔다.
   - 판정 6절 2와 매니페스트 주석은 `hbs_machine_store`가 `windows`를 쓰지 않는다고 한다.
   - 같은 문단은 `hbs_cli`의 예상 용도로 "절전 알림"도 적는다(K1과 이어진다).
   - 이 꾸러미의 범위는 1장 표의 사용처 줄뿐이었다.

K5 판정 6절 2와 수용 7의 탐침 방식은 주도 세션이 판정한다.
   - 보고서는 범위 밖 파일을 worktree에서 고치지 않는 대신, `target\` 아래의 사본에서 그 파일들의 사본을 고쳐 탐침했다.
   - 사본과 커밋의 차이(`legacy/` 없음, `rust-toolchain.toml` 없음, 막이 파일)는 layers 단계와 무관하다.
   - 그 방식의 첫 시도에서 rustup이 `1.98.1-x86_64-pc-windows-gnu`를 자동으로 설치했다. AGENTS 6절 위반이고, 보고서가 사고와 요청 1로 적었다.
   - 저장소에는 흔적이 없다.
     - 사본(자기 `.git`), `probe-v8.tar`, 탐침 스크립트, 로그는 모두 worktree의 `target\s3c0\` 아래, 즉 생성물 자리에 있다.
     - `target`은 어느 깊이든 gate 훑기 밖이다(Step 0 3.3절).
   - fix.md가 같은 탐침을 다시 쓰지 않게 했다. 설치된 GNU toolchain은 남아 있다.
   - 정할 것: 이 방식을 받을지, toolchain을 지울지(소유자). 수용 7을 볼 자리는 판정대로 주도 세션의 좁힘 때다.

K6 `testBins.about`의 글 "executables of other workspace crates"와 `hbs_adapter: ["hbs_adapter"]`(N OD-44 (a))가 어긋난다. 보고서 요청 3과 같다.

## 확인하지 못한 것
- cargo와 gate를 다시 돌리지 않았다. 수용 1·8의 통과는 `target\s3c0\`의 로그와 보고서 원문에 기댄다. 로그와 요약부 원문은 PASS, 실패, 빌드 줄만 맞춰 보았다.
- Windows 그래프의 `windows`가 0.62.2 하나라는 것(`cargo tree`)은 보고서의 출력에 기댄다.
- V-8의 첫째를 c0d17f2 트리에서 재현하지 않았다.
  - 본 것은 사본(21108c1)의 로그와 규칙의 접두 일치 코드뿐이다.
  - 둘째 행은 규칙을 바꾸지 않았다.
  - 탐침의 꼴이 아닌 별칭(`use hbs_machine_store as x;`, `extern crate … as`)은 넣어 보지 않았다. README와 `RustScan.cs`의 설명으로만 판단했다.
- K1·K2의 컴파일 실패와 `windows` 기능의 의존 닫힘(예: `Win32_Devices_Communication`이 끌어오는 모듈)은 cfg를 읽어 얻은 결론이다. 컴파일로 확인하지 않았다.
- toolchain 사고가 저장소 밖(rustup home의 설치, override 목록)에 남긴 것은 지시대로 보지 않았다.

REVIEW S3-C0 c0d17f201fb10d5f1bc59859ffabfbe4e629c10e verdict=PASS
