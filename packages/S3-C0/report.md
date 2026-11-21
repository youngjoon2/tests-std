# S3-C0 보고
- rev: 15 | package: S3-C0 | status: done
- branch: pkg/S3-C0 | commit: c0d17f201fb10d5f1bc59859ffabfbe4e629c10e | gate: PASS

## 변경 요약

### 둘째 행(판정 8절의 3)

- 커밋: `c0d17f201fb10d5f1bc59859ffabfbe4e629c10e`. 앞 행의 커밋 `21108c1` 위에 하나를 더했다. 보고한 커밋은 다시 쓰지 않았다.
- 바뀐 파일은 넷이다: `crates/hbs_files/Cargo.toml`, `crates/hbs_workspace/Cargo.toml`, `tools/policy/layers.json`, `Cargo.lock`. 모두 범위 파일 안이다(`protected crates/hbs_files/Cargo.toml`은 주도 세션이 더했다). 작업 트리는 깨끗하다.
- 같은 worktree에서 전체 gate(`-Mode full`)와 핵심 gate가 PASS했다. 핵심 gate는 커밋 앞과 뒤에 한 번씩 돌렸다(아래 "gate 출력").
- fix.md의 더할 것마다 한 일
  1. **고침. `hbs_files` → `hbs_plan`의 일반 간선.**
     - `crates/hbs_files/Cargo.toml`의 `[dependencies]`에 `hbs_plan.workspace = true`를 더했다. 근거 주석도 달았다: S3-CX의 import 매핑이 `hbs_plan::ImportSource`를 부르고, `layers.json`이 `@pure_data`로 그 간선을 허용한다.
     - `layers.json`의 `hbs_files` 항목은 이미 `@pure_data`라서 바꾸지 않았다.
     - `hbs_files`의 `fixtures` 기능은 그대로 두었다. `hbs_plan/fixtures`를 전달하지 않았다(아래 "설계 결정과 이유"의 8).
     - 순환은 없다. `hbs_plan`은 `hbs_files`에 의존하지 않는다.
  2. **고침. `hbs_workspace`의 `fixtures`가 `hbs_plan/fixtures`를 켠다.** `hbs_workspace`는 이미 `hbs_plan`에 일반으로 의존한다(계약 27 행 b). 그래서 기능 줄만 더했고 간선은 더하지 않았다.
  3. **고침. `hbs_workspace`의 `fixtures`가 `hbs_machine_store/fixtures`를 켠다.**
     - 일반 간선 `hbs_machine_store`는 앞 행에 있다. 여기서는 기능 줄만 더했다.
     - `machine-store-app` 규칙은 그대로다.
     - 기능 목록은 한 줄 배열에서 여러 줄 배열로 바꾸었다(`hbs_files`, `hbs_plan`, `hbs_machine_store`의 꼴). 두 줄의 근거 주석도 더했다.
  4. **고침. `testBins.map`에 `"hbs_simhost": ["hbs_testkit"]`.** `hbs_cli` 줄 바로 다음에 한 줄을 더했다. `testBins.about`과 다른 줄은 그대로다.
- `Cargo.lock`의 바뀜
  - 토큰 스크립트로 `--locked` 없이 `cargo metadata --format-version 1 --offline`을 돌려 다시 썼다. `update`는 쓰지 않았다.
  - 한 줄이 늘었고 지운 줄은 없다: `hbs_files` 항목의 `dependencies`에 `"hbs_plan"`이 생겼다.
  - 새 패키지, 새 외부 패키지, 판이 바뀐 패키지는 없다.
  - 기능 줄(2, 3)과 `layers.json`(4)은 lock을 바꾸지 않는다.
- 위 넷 밖의 매니페스트, 정책, 문서는 고치지 않았다. 의존성 대장(`docs/architecture/dependencies.md`) 1장은 외부 크레이트의 사용처만 적는다. 그래서 이 행에서 바뀔 줄이 없다.
- 첫 전체 gate가 지난 뒤 `hbs_workspace`의 새 주석 한 줄을 고쳤다. 처음에는 `tools/README.md`의 "Fixture paths"를 근거로 적었다. 그 규칙은 실제로는 "The `fixtures` feature in the manifests" 항목에 있어서 그 이름으로 바꿨다. 고친 뒤 전체 gate와 핵심 gate를 다시 돌렸다. 아래 출력은 고친 뒤의 것이다.

### 본문(앞 행)

- 커밋: `21108c1b7b57c6c993c7d1353822a123cc79541c`. base는 `b1900cc`이고, 이 행의 커밋은 그것 하나였다. 바뀐 경로는 57이었다(둘째 행까지 58). 핵심 gate(이 꾸러미의 범위 파일)와 전체 gate(`-Mode full`)가 같은 worktree에서 PASS했다. 핵심 gate는 커밋 뒤에 한 번 더 돌려 PASS를 다시 확인했다.
- 한 일
  - 뿌리 `Cargo.toml`: `members`에 열다섯을 더했다(N 일곱 다음에 G 여덟). `[workspace.dependencies]`에 path 항목 열다섯을 더했다. 구성원은 38이다.
  - 새 크레이트 열다섯은 각각 셋을 가진다.
    - 매니페스트: `[package]`의 작업공간 필드와 `[lints] workspace = true`.
    - 크레이트 doc 주석만 든 `src\lib.rs`. `hbs_driver_std`는 `src\main.rs`의 `fn main() {}`이다.
    - doc 주석만 든 통합 시험 대상 `tests\<크레이트>.rs` 하나.
    - 공개 항목, `NotInThisStage`, `fixtures` 모듈, 손으로 지은 값은 없다.
  - `crates\hbs_debug\clippy.toml`은 `tools\policy\clippy-pure.toml`의 바이트 사본이다.
  - 시험 전용 실행 파일 둘. 둘 다 doc 주석과 `fn main() {}`뿐이다.
    - `hbs_simhost`의 `[[bin]] hbs-sim-faults`(`src\bin\hbs-sim-faults\main.rs`).
    - `hbs_adapter`의 `[[bin]] hbs-adapter-rig`(`src\bin\hbs-adapter-rig\main.rs`).
  - 기존 매니페스트 넷
    - `hbs_cli`: 일반으로 `hbs_link`, `hbs_machine_store`, 그리고 Windows 대상 `windows`의 `Win32_System_Console`·`Win32_System_Power`. dev로 `hbs_link`·`hbs_engine`·`hbs_machine_store`의 `fixtures`. `[features]`는 두지 않았다.
    - `hbs_simhost`: `[[bin]]` 하나만 더했다. 의존 줄은 그대로다.
    - `hbs_workspace`: 일반 `hbs_machine_store`, dev로 그 `fixtures`.
    - `hbstudio`: 일반으로 새 여덟, dev로 새 여덟의 `fixtures`.
  - `Cargo.lock`: `update` 없이, `--locked` 없는 `cargo metadata --offline`으로 다시 썼다(아래 "의존성과 lock 변경").
  - `tools\policy\layers.json`
    - `crates.hbs_workspace.deps`에 `hbs_machine_store`.
    - `testBins.map`에 지시 표 그대로 아홉 줄.
    - `api`에 규칙 `machine-store-app` 하나.
    - 그 밖의 `crates`, `sets`, `pureOrder`, `reach`, 기존 `api` 규칙, `testBins.about`은 그대로다.
  - 판정 6절 2의 첫 항("같은 병합에서 맞춘다")에 따라 문서 둘을 고쳤다.
    - `tools\README.md` 금지 API 절의 규칙 목록에 `machine-store-app` 글머리 하나.
    - `docs\architecture\dependencies.md` 1장 표의 사용처 줄 여섯(`gpui`, `serde`, `serde_json`, `futures`, `windows`, `proptest`). `serde_json`의 용도 칸에 "PC 단위 저장 파일"을 더했다.
- 계획과 달라진 곳과 이유
  - 수용 7(V-8의 첫째)은 worktree의 `hbs_workspace` 파일로 보이지 않았다. 판정 6절 2가 범위 밖 파일의 임시 변경을 막았기 때문이다.
    - 대신 이 worktree의 `target\` 아래에 커밋의 사본(따로 된 저장소)을 만들고, 이 worktree의 gate를 `-Tree`로 그 사본에 돌렸다.
    - worktree의 범위 밖 파일은 고치지 않았다.
    - 자세한 것과 사본이 원본과 다른 곳은 "수용 기준별 근거"의 7에 있다.
  - 판정 6절 2의 둘째 항(부록의 dev 간선)으로 지시 표에 없던 것 둘을 넣었다.
    - `hbs_machine_store`의 dev `proptest`: `part-engine.md` 2절의 "필요하면".
    - `hbs_adapter`의 dev `hbs_schema` `fixtures`: `part-adapter.md` 2절의 "위 크레이트의 `fixtures`". 위 크레이트 `hbs_rpc`, `hbs_wire`, `hbs_schema` 가운데 `fixtures` 기능이 있는 것은 `hbs_schema` 하나다.
  - **사고 하나(AGENTS 6절 위반, 확인 필요).**
    - V-8 탐침의 첫 시도에서 사본에 든 `rust-toolchain.toml`이 worktree의 rustup override보다 가까웠다. 그래서 rustup이 기계 기본 host로 `1.98.1-x86_64-pc-windows-gnu`를 자동으로 설치했다.
    - gate는 toolchain 단계에서 "Wrong toolchain ... host=x86_64-pc-windows-gnu"로 멈췄다. 빌드는 없었다.
    - toolchain은 설치하지도 지우지도 않는다는 규칙이라 그것을 지우지 않았다.
    - 그때의 `rustup toolchain list`: `stable-x86_64-pc-windows-gnu (default)`, `1.98.1-x86_64-pc-windows-gnu`(이번에 생김), `1.98.1-x86_64-pc-windows-msvc (active)`. override 목록은 바뀌지 않았다.
    - 두 번째 시도부터 세 가지를 바꿨고, 그 뒤로 설치는 없었다.
      - 사본의 `rust-toolchain.toml`을 지웠다.
      - 그 프로세스에 `RUSTUP_AUTO_INSTALL=0`을 두었다.
      - gate를 돌리기 전에 사본의 활성 toolchain이 `1.98.1-x86_64-pc-windows-msvc (directory override for 'D:\hbstudio-wt\g1')`인지 확인했다.
    - 둘째 행은 `target\` 아래 사본을 쓰지 않았다(fix.md "하지 않을 것").
- 주도 세션에 넘길 요청은 맨 끝 "리드에게 요청"에 있다.

## 수용 기준별 근거

1. 핵심 gate와 전체 gate가 PASS다(아래 "gate 출력").
   - 전체 gate의 기본 기능 빌드 줄: `Executables built with default features: ... hbs-sim-faults (hbs_simhost), ... hbs-adapter-rig (hbs_adapter), hbs-driver-std (hbs_driver_std); 37 workspace crate(s) built, none with fixtures on`.
   - 새 실행 파일 셋이 `fixtures` 없이 지어졌다.
   - 둘째 행의 기능 줄(`hbs_workspace`의 `fixtures`)은 dev 간선으로만 켜진다. 그래서 이 줄과 매니페스트의 `fixtures` 경로 검사(`layers`)가 그대로 지났다.
2. `[gate] Layers: 38 workspace crate(s) checked against the policy`.
   - 새 열다섯의 이름과 계층은 `layers.json` `crates`의 항목(바꾸지 않음)과 설계 11장 표 그대로다.
     - N: IO 다섯, 실행 파일 `hbs_driver_std`, 순수 `hbs_debug`.
     - G: UI 여섯, 모델 `hbs_station`, `hbs_runs`.
   - 크레이트마다 `tests\<크레이트>.rs`가 하나다. gate 시험 단계에서 `Running tests\hbs_<크레이트>.rs`로 돌았고, `integrationTests.max` = 1을 지난다.
3. 새 소스는 `//!` doc 주석뿐이고, 실행 파일이면 거기에 `fn main() {}`이 더해진다.
   - `[gate] Scans: ... stage-stub marker NotInThisStage found 0 time(s)`.
   - `src\fixtures\`는 없다.
   - 시험 대상은 컴파일되고, 시험 0개로 지난다.
4. 간선과 기능, 그리고 그것을 쓸 행(계획에서):

   | 크레이트 | 더한 간선·기능 | 쓸 행 |
   |---|---|---|
   | `hbs_machine_store` | 일반 `hbs_schema`, `hbs_catalog`, `hbs_bench`, `hbs_files`, `serde`(`derive`), `serde_json` | 계약 51 S3-C1 g, 본문 S3-N3(N OD-40 (a)) |
   | | dev `hbs_testkit`, `proptest` | S3-C1 g, S3-N3(고아와 둘째 엔진의 프로세스 시험, 저장 파일의 속성 시험) |
   | | 기능 `fixtures` | S3-C1 g(시험 자리에 신뢰 기록을 쓰는 함수, N OD-42). 쓰는 곳: `hbs_cli` dev(S3-N6, S3-GATE), `hbs_workspace` dev(S3-GW2), `hbs_workspace`의 `fixtures`(둘째 행, S3-GW2) |
   | `hbs_transport` | 일반 `hbs_schema`, `hbs_bench`(S3-CB의 주소 타입). Windows `Win32_Devices_Communication`, `Win32_Storage_FileSystem`, `Win32_Foundation` | 계약 32c S3-C3a b, 본문 S3-N5a(시리얼 열기) |
   | | dev `hbs_testkit` | S3-N5a(루프백 TCP 상대, L-4) |
   | `hbs_link` | 일반 `hbs_schema`, `hbs_bench`, `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_rpc`, `hbs_wire`, `futures`(`executor`) | 계약 32b·34c S3-C2b b1, 본문 S3-N4l, S3-N6c |
   | | dev `hbs_testkit` | S3-N4l, S3-GATE |
   | | 기능 `fixtures`(연습 세션 호스팅, ADR 0032 C 3) | S3-C2b b1, S3-N4l. 쓰는 곳: `hbs_cli` dev(S3-GATE) |
   | `hbs_engine_client` | 일반 `hbs_schema`, `hbs_rpc`, `hbs_wire`, `futures`. dev `futures`(`executor`), `hbs_testkit` | 계약 33d S3-C2a a3, 본문 S3-N4c, S3-N4e(`crates/hbs_engine_client/tests/**`) |
   | `hbs_adapter` | 일반 `hbs_schema`, `hbs_rpc`, `hbs_wire`, `futures`(`executor`). Windows `Win32_System_Performance` | 계약 34r S3-C3a c, 본문 S3-N5b(`Stamp`, 시계 `adapter`) |
   | | dev `hbs_testkit`, `hbs_schema`(`fixtures`). `[[bin]] hbs-adapter-rig` | S3-C3a c, S3-N5b(N OD-44 (a)) |
   | `hbs_driver_std` | `[[bin]] hbs-driver-std`. 일반 `hbs_adapter`, `hbs_transport`, `hbs_wire`, `hbs_files`, `hbs_bench`, `hbs_catalog`, `hbs_schema`, `futures`(`executor`). dev `hbs_testkit` | 계약 35 S3-C3a d, 본문 S3-N5c(루프백 상대) |
   | `hbs_debug` | 일반 `hbs_text`, `hbs_schema`, `hbs_plan`. dev `proptest`와 그 셋의 `fixtures`. `clippy.toml` | 계약 54 S3-C4 d, 본문 S3-N7 |
   | `hbs_cli` | 일반 `hbs_link` | S3-N4l(호스트 고리 옮김), S3-N4e |
   | | 일반 `hbs_machine_store` | S3-N6(허가와 적합성 결과 읽기, 잠금) |
   | | Windows `Win32_System_Console`, `Win32_System_Power` | S3-N4e(콘솔 제어 처리기, 절전 막기와 알림) |
   | | dev `hbs_link`·`hbs_engine`·`hbs_machine_store`의 `fixtures` | S3-GATE, S3-N6(Step 0 3.5, 4절 S3-C0의 4) |
   | `hbs_simhost` | `[[bin]] hbs-sim-faults` | S3-C1 d(골격), 결함 모드 본문 S3-F1 |
   | | `testBins` `hbs_testkit`(둘째 행) | S3-C1 d, S3-F1의 `hbs_simhost` 시험이 `hbs-peer.exe`를 띄운다(`part-engine.md` 2절, 판정 8절의 3이 받은 앞 보고의 요청 4) |
   | `hbs_files` | 일반 `hbs_plan`(둘째 행) | S3-CX(import 매핑이 `hbs_plan::ImportSource`를 부른다, S3-CX 지시 수용 6, 판정 8절의 3) |
   | `hbs_workspace` | 일반 `hbs_machine_store`, dev 그 `fixtures` | G 행 d1, S3-GW2(G OD-35) |
   | | 기능 `fixtures`에 `hbs_plan/fixtures`(둘째 행) | S3-CGa1(S3-C4p의 손 값 `hbs_plan::fixtures`, 판정 8절의 2와 3) |
   | | 기능 `fixtures`에 `hbs_machine_store/fixtures`(둘째 행) | S3-GW2(`hbs_workspace`의 `src/fixtures/`가 저장의 fixture를 부른다, 앞 보고의 요청 5) |
   | `hbs_view_steps`, `hbs_view_command` | G 계획 6.1절의 일반·dev 간선, 기능 `fixtures` | 계약 56 S3-CGa a1, 본문 S3-G1, S3-GW1 |
   | `hbs_view_problems`, `hbs_view_diagram` | 같다 | 계약 57 S3-CGb b1, 본문 S3-G2 |
   | `hbs_station`, `hbs_runs` | 같다(`futures`는 일반, `hbs_runs`는 dev `hbs_record` `fixtures`) | 계약 36 S3-CGc c1, 본문 S3-G3 |
   | `hbs_view_run`, `hbs_view_results` | 같다(dev `hbs_runs` `fixtures`) | 계약 58 S3-CGc c2, 본문 S3-G4 |
   | `hbstudio` | 일반 새 여덟, dev 새 여덟의 `fixtures` | G 행 b2, d2, S3-G5a, S3-G5b |

   이 밖의 간선, 외부 크레이트, `windows` 기능은 없다. 기능 전달(`fixtures = [...]`)은 "설계 결정과 이유"의 2와 8에 있다.
5. `Cargo.lock`은 base보다 209줄이 늘고 지운 줄은 0이다. 앞 행이 208줄, 둘째 행이 1줄이다.
   - 새 `[[package]]`는 열다섯이고 모두 `hbs_*`다(`version = "0.1.0"`, source와 checksum 없음). 패키지 수는 659에서 674가 되었다.
   - 기존 항목은 의존 줄만 바뀌었다.
     - `hbs_cli`: +`hbs_link`, +`hbs_machine_store`, +`"windows 0.62.2"`.
     - `hbs_workspace`: +`hbs_machine_store`.
     - `hbstudio`: +새 여덟.
     - `hbs_files`: +`hbs_plan`(둘째 행).
     - 새 `hbs_transport`, `hbs_adapter` 항목에는 `"windows 0.62.2"`가 있다.
   - 새 외부 패키지는 0이고 판이 바뀐 패키지도 0이다.
   - Windows 그래프는 앞 행에서 확인했고, 둘째 행은 외부 의존을 바꾸지 않았다.
     - `cargo tree --workspace --all-features --target x86_64-pc-windows-msvc -i windows@0.57.0`과 `-i windows@0.61.3`은 "nothing to print"다.
     - `-i windows@0.62.2 --depth 1`은 `accesskit_windows`, `gpui`, `gpui_windows`, `hbs_adapter`, `hbs_cli`, `hbs_files`, `hbs_rpc`, `hbs_transport`를 보인다.
     - Windows 그래프의 `windows`는 0.62.2 하나다.
6. `git diff b1900cc -- tools/policy/layers.json`의 바뀜은 아래뿐이다.
   - `hbs_workspace` 줄 하나.
   - `api` 배열 끝의 규칙 하나.
   - `testBins.map`. 한 줄 맵이 열 줄 맵이 되었다: 지시 표의 아홉 줄과 둘째 행의 `hbs_simhost` 한 줄(fix.md 더할 것 4).
7. V-8의 첫째: **섰다. 다만 worktree 밖의 사본에서 보였다.**
   - 판정 6절 2대로 worktree의 범위 밖 파일은 고치지 않았다. 탐침 스크립트는 이 worktree의 `target\s3c0\probe-v8.ps1`이다.
   - 탐침이 한 일
     1. `git archive 21108c1b... -- . ':(exclude)legacy'`로 사본을 `target\s3c0\probe-v8\`에 풀고, 따로 `git init`했다.
     2. `crates\hbs_workspace\src\lib.rs` 끝에 `pub type ProbeStore = hbs_machine_store::ProbeItem;`를 넣었다.
     3. `crates\hbs_workspace\tests\hbs_workspace.rs` 끝에 `fn probe_store_path() { let _ = hbs_machine_store::ProbeItem; }`를 rustfmt 꼴로 넣었다.
     4. 사본에서 커밋하고, 이 worktree의 gate로 사본을 검사했다.
   - 명령: `powershell -NoProfile -ExecutionPolicy Bypass -File D:\hbstudio-wt\g1\tools\gate.ps1 -Mode full -Tree D:\hbstudio-wt\g1\target\s3c0\probe-v8`
   - 실패 줄(원문):
     ```
     [gate] START layers
     > cargo metadata --format-version 1 --all-features --locked
     [gate]   hbs_workspace: crates/hbs_workspace/src/lib.rs:116: [machine-store-app] uses hbs_machine_store::ProbeItem (forbidden: hbs_machine_store)
     [gate]   hbs_workspace: crates/hbs_workspace/tests/hbs_workspace.rs:68: [machine-store-app] uses hbs_machine_store::ProbeItem (forbidden: hbs_machine_store)
     [gate] FAIL [layers]: 2 layer violation(s) (listed above)
     ```
   - 사본이 커밋과 다른 곳
     - `legacy\`가 없다. Windows tar가 그 안의 파일 이름 하나를 쓰지 못한다. `legacy\`는 작업공간과 모든 훑기 밖이고, full 모드에는 paths 단계가 없다.
     - `rust-toolchain.toml`이 없다. 위 사고 때문이고, 사본이 worktree의 override 아래에 들게 하려는 것이다.
     - 탐침 두 줄이 있다.
     - 빌드를 막는 `probe-backstop.txt`(UTF-8이 아닌 바이트)가 있다. layers가 지나더라도 scans에서 멈춰 사본을 빌드하지 않게 하려는 것이다.
   - layers의 위반은 이 두 줄뿐이었다.
   - worktree 자체의 `hbs_workspace` 파일로는 확인하지 않았다. 주도 세션이 규칙을 좁힐 때 직접 볼 수 있다(판정 6절 2).
   - 둘째 행은 이 규칙을 바꾸지 않았다. `hbs_workspace`의 `fixtures`가 `hbs_machine_store/fixtures`를 켜도 규칙은 `src/fixtures/`와 `tests/`에서 그 크레이트의 모든 경로를 막는다. 둘째 행은 이것을 다시 탐침하지 않았다(fix.md "하지 않을 것").
8. V-7: 섰다.
   - 핵심 gate의 시험 단계가 `> cargo build -j 2 -p hbs_adapter -p hbs_simhost -p hbs_testkit -p hbs_driver_std -p hbs_cli --bins --all-features --locked`로 실행 파일을 지었다. 그 뒤 `cargo test`가 지났다.
   - 여기에 드는 것
     - `hbs_station`과 `hbs_runs`의 `hbs_testkit`.
     - `hbstudio`의 `hbs_cli`·`hbs_simhost`·`hbs_testkit`.
     - `hbs_adapter`의 자기 패키지와 `hbs_cli`·`hbs_link`의 `hbs_driver_std`.
     - 둘째 행의 `hbs_simhost` → `hbs_testkit`도 같은 줄의 `-p hbs_testkit`에 든다.
   - 빈 G 여덟은 `hbs_engine_client`, `hbs_machine_store`로의 간선을 지닌 채 `layers`(deps, reach, gpui 종류), `api`, clippy, 통합 시험 대상 규칙을 지났다.
9. 핵심 gate는 `[gate] Paths: 58 changed path(s) authorized`를 냈다. 앞 행의 57에 둘째 행의 `crates/hbs_files/Cargo.toml`이 더해졌다. 바뀐 경로는 범위 파일의 `path`와 `protected`뿐이다. 아래는 모두 그대로다.
   - 기존 크레이트의 `src`와 `tests`. 범위가 연 `crates/hbs_simhost/src/bin/`만 바뀌었다.
   - `fixtures\`, `packs\`.
   - `layers.json` 밖의 `tools\`. 범위가 연 `tools/README.md`만 바뀌었다.
   - `docs\`. 범위가 연 `docs/architecture/dependencies.md`만 바뀌었다.
   - `crates\hbs_rpc\Cargo.toml`.

## 설계 결정과 이유

1. **시험 전용 실행 파일 둘의 이름과 자리.**
   - `hbs-sim-faults`(`hbs_simhost`): 계획의 가칭을 그대로 썼다. 제품 이름 `hbs-sim`과 짝이 보이고, 계획과 부록이 이미 이 이름을 쓰므로 S3-C1 d가 문서에 옮길 것이 없다. 버린 안은 `hbs-sim-fault`(단수)와 `hbs-fault-sim`(제품 접두에서 벗어남)이다.
   - `hbs-adapter-rig`(`hbs_adapter`): "시험 장치"를 rig로 옮겼다. `names.json`의 낱말이 아니다. 버린 안:
     - `hbs-adapter-probe`: `hbs probe`의 탐침과 헷갈린다.
     - `hbs-adapter-mock`: 가짜를 뜻하는 낱말은 옛 어휘 쪽이다.
     - `hbs-adapter-test`: cargo의 시험 실행 파일과 헷갈린다.
   - 소스 자리는 `src\bin\<이름>\main.rs`이고 `[[bin]]`에 경로를 적었다.
     - 뒤의 행이 그 실행 파일에 모듈을 더할 때 `src\bin\<이름>\` 아래에 둘 수 있다.
     - `src\bin\` 바로 아래의 `.rs`가 cargo의 자동 발견으로 다른 실행 파일이 되는 일도 피한다.
   - `hbs_simhost`에는 라이브러리 대상이 없다. `src\lib.rs`를 더하면 cargo가 매니페스트를 바꾸지 않고도 찾는다. 그 경로는 S3-C1 d의 범위 `crates/hbs_simhost/src/**` 안이다.
2. **N 일곱의 `[features]`와 기능 전달.**
   - `fixtures`는 다른 크레이트의 매니페스트가 이름으로 부르는 크레이트에만 두었다(W-6의 뜻: 손 기준은 크레이트를 넘는 것만). N에서는 `hbs_machine_store`, `hbs_link`이고, 여기에 G 여덟이 더해진다.
   - `hbs_transport`, `hbs_engine_client`, `hbs_adapter`, `hbs_driver_std`, `hbs_debug`에는 기능이 없다. 계획 어디에도 그 `fixtures`를 dev로 켜는 소비자가 없다.
   - 둔 `fixtures`는 그 크레이트의 일반 작업공간 의존 가운데 `fixtures`가 있는 것을 모두 켠다. fixture 코드는 일반 의존만 이름으로 부를 수 있고, 뒤의 행은 매니페스트를 고치지 못한다(T-13, G-27, `hbs_view_source`의 전례 주석).
   - 특히 `hbs_link/fixtures`는 `hbs_engine/fixtures`를 켠다. 연습 세션의 엔진 쪽 갈래가 `hbs_engine`의 `fixtures` 뒤에 있기 때문이다(ADR 0032 C 3).
   - 이 기능은 dev 간선으로만 켜진다. gate의 매니페스트 경로 검사와 기본 기능 빌드가 지났다.
   - 버린 안: G 여덟을 기존 `hbs_ui`, `hbs_shell`처럼 `fixtures = []`로 두는 것. 그러면 `hbstudio`의 시험 빌드에서 `hbs_runs`의 fixture가 `hbs_record::fixtures`의 손 기록을 쓸 길이 없다.
3. **`hbs_adapter`의 단조 카운터 기능은 `Win32_System_Performance`다.**
   - `QueryPerformanceCounter`와 `QueryPerformanceFrequency`가 그 모듈에 cfg 없이 있다(windows-0.62.2 소스 `Win32/System/Performance/mod.rs:866`, `:871`).
   - QPC는 시스템 공통이다. 그래서 다른 프로세스(엔진 호스트)의 같은 카운터와 견줄 수 있다. 설계 7장의 "시스템 공통 단조 카운터"다.
   - 버린 안
     - `GetTickCount64`(`Win32_System_SystemInformation`): 해상도가 밀리초다.
     - `QueryUnbiasedInterruptTime`(`Win32_System_WindowsProgramming`): 잠든 시간을 빼는, 뜻이 다른 카운터다.
4. **`hbs_machine_store`의 `serde` `derive`.**
   - N OD-40 (a)가 저장 파일의 모양을 이 크레이트의 serde 구조체로 정했다.
   - 뒤의 행은 기능을 더할 수 없으므로 지금 `derive`를 켰다(`hbs_workspace`, `hbs_shell`의 전례).
   - serde_derive는 이미 lock에 있어 lock은 바뀌지 않았다.
5. **`testBins.map`의 `hbs_adapter: ["hbs_adapter"]`.** N OD-44 (a)대로 두었다. 핵심 gate가 `-p hbs_adapter --bins`를 지었고 문제는 없었다.
6. **`api` 규칙.** Step 0 3.7절의 꼴 그대로이고 `about`에 근거를 적었다. 넓히거나 좁히지 않았다.
7. **매니페스트 주석.** 간선마다 계획의 근거와 그것을 쓸 행을 짧은 영어 주석으로 적었다. 기존 매니페스트의 꼴이다.
8. **둘째 행: `hbs_files`의 `fixtures`는 `hbs_plan/fixtures`를 전달하지 않는다.**
   - 이 결정은 위 2의 규칙(일반 작업공간 의존의 `fixtures`를 모두 켠다)에서 벗어난다. 이유는 셋이다.
     - fix.md가 든 것은 일반 간선 하나이고, 그 밖의 매니페스트 변경을 막는다("하지 않을 것").
     - S3-CX의 import 매핑은 `hbs_plan::ImportSource` 타입을 부를 뿐이다. 계획과 S3-CX 지시 어디에도 `hbs_files::fixtures`가 `hbs_plan::fixtures`를 부르는 곳이 없다.
     - `hbs_files`를 부르는 dev 간선(`hbs_workspace`, `hbs_cli`)은 `hbs_plan`의 `fixtures`를 따로 켠다.
   - 버린 안: 전달 줄을 더하는 것. 위 2의 꼴과는 맞지만 fix.md 밖이다.
   - 뒤의 행이 필요로 하면 주도 세션이 병합 전에 정한다("리드에게 요청"의 8).
9. **둘째 행: 자리와 꼴.**
   - `testBins.map`의 `hbs_simhost` 줄은 `hbs_cli` 줄 다음에 두었다. 같은 실행 파일 묶음(`hbs_simhost`, `hbs_testkit`)을 쓰는 N 엔진 쪽 줄끼리 모은 것이고, 맵의 순서는 gate에 뜻이 없다.
   - `hbs_workspace`의 `fixtures`는 다섯 항목이 되어 여러 줄 배열로 바꾸었다(`hbs_files`, `hbs_plan`, `hbs_machine_store`의 꼴).

## gate 출력

핵심 gate는 커밋 `c0d17f201fb10d5f1bc59859ffabfbe4e629c10e` 위에서 깨끗한 작업 트리로 돌렸다. 명령은 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\S3-C0\scope.txt`이다. 커밋 앞의 같은 내용에서도 PASS했다(`gate-core-row2.log`). 요약부 원문:

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S3-C0\scope.txt base=b1900ccaa95510b8e3559306bef7637da701c7f5; 58 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 58 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 353 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 607 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1566 files outside legacy/ (1564 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 345 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 12 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_adapter, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_runs, hbs_simhost, hbs_station, hbs_transport, hbs_view_command, hbs_view_diagram, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_steps, hbs_workspace, hbstudio]; crate entries [hbs_machine_store, hbs_transport, hbs_link, hbs_engine_client, hbs_adapter, hbs_driver_std, hbs_debug, hbs_view_steps, hbs_view_command, hbs_view_problems, hbs_view_diagram, hbs_station, hbs_runs, hbs_view_run, hbs_view_results, hbs_cli, hbs_simhost, hbs_workspace, hbstudio]; readers of changed files []; unresolved readers []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1355 file(s) from 86 dep-info file(s); none under legacy/, every .rs file scanned; 433 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
> cargo build -j 2 -p hbs_adapter -p hbs_simhost -p hbs_testkit -p hbs_driver_std -p hbs_cli --bins --all-features --locked
> cargo test -j 2 -p hbs_adapter -p hbs_cli -p hbs_debug -p hbs_driver_std -p hbs_engine_client -p hbs_files -p hbs_link -p hbs_machine_store -p hbs_runs -p hbs_simhost -p hbs_station -p hbs_transport -p hbs_view_command -p hbs_view_diagram -p hbs_view_problems -p hbs_view_results -p hbs_view_run -p hbs_view_steps -p hbs_workspace -p hbstudio --all-features --locked
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

전체 gate는 같은 worktree에서 돌렸다. 작업 트리의 내용은 커밋 `c0d17f2`와 같았다(그 뒤로 고친 것 없이 그대로 커밋했다). 명령은 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full`이다. 요약부 원문:

```
[gate] mode=full tree=D:\hbstudio-wt\g1
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START format
[gate] START layers
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 353 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 607 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1566 files outside legacy/ (1564 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 345 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 12 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: whole workspace
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2583 file(s) from 130 dep-info file(s); none under legacy/, every .rs file scanned; 503 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
> cargo build -j 2 --workspace --bins --all-features --locked
[gate] Executables to build with default features (no --all-features): hbs-peer (hbs_testkit), hbstudio (hbstudio), hbs-sim (hbs_simhost), hbs-sim-faults (hbs_simhost), hbs (hbs_cli), hbs-adapter-rig (hbs_adapter), hbs-driver-std (hbs_driver_std)
> cargo build -j 2 --workspace --bins --locked --message-format=json
[gate] Executables built with default features: hbs-peer (hbs_testkit), hbstudio (hbstudio), hbs-sim (hbs_simhost), hbs-sim-faults (hbs_simhost), hbs (hbs_cli), hbs-adapter-rig (hbs_adapter), hbs-driver-std (hbs_driver_std); 37 workspace crate(s) built, none with fixtures on; that build took 3.8 s, a wait for a build slot included
> cargo test -j 2 --workspace --all-features --locked
[gate] PASS (full: inputs, toolchain, format, layers, scans, dependencies, clippy, tests)
```

로그는 `D:\hbstudio-wt\g1\target\s3c0\` 아래에 있다.
- 둘째 행
  - `gate-full-row2.log`: 주석을 고치기 전의 전체 gate, PASS.
  - `gate-full-row2b.log`: 위 전체 gate.
  - `gate-core-row2.log`: 커밋 전 핵심 gate.
  - `gate-core-row2b.log`: 위 커밋 뒤 핵심 gate.
- 앞 행: `gate-core-1.log`, `gate-core-2.log`, `gate-full-1.log`, `probe-v8.log`.

## 계약과 다른 점, 남은 것

- 수용 7은 worktree 밖 사본에서 보였다(위 7). worktree의 `hbs_workspace` 파일로는 보이지 않았다(판정 6절 2).
- 쓰지 않는 간선: 새 간선과 기능은 지금 어느 코드도 쓰지 않는다. 크레이트가 비어 있고, 둘째 행의 `hbs_files` → `hbs_plan`과 두 기능 줄도 같다. gate는 이것을 보지 않는다(Step 0 3.2절). 단계 끝 점검과 S3-R이 볼 일이다(판정 4절의 9).
- 장비 안전: 동작하는 코드는 없다. 실행 파일 셋은 `fn main() {}`이다. 시험은 장비, 포트, DLL, 네트워크를 열지 않는다. 시리얼, 콘솔, 절전 기능 줄은 아무것도 부르지 않는다. 둘째 행은 코드를 더하지 않았다.
- toolchain 사고(위 "본문(앞 행)"): `1.98.1-x86_64-pc-windows-gnu`가 설치된 채 남아 있다. 둘째 행은 toolchain을 설치하거나 지우지 않았다.

## 의존성과 lock 변경

- 새 외부 크레이트도 판 변경도 없다. 들인 것은 셋뿐이다.
  - 지시의 두 표에 있는 것.
  - 부록 dev 간선 둘(`hbs_machine_store`의 dev `proptest`, `hbs_adapter`의 dev `hbs_schema` `fixtures`, 판정 6절 2).
  - 둘째 행의 작업공간 간선 하나(`hbs_files` → `hbs_plan`)와 기능 줄 둘.
- `Cargo.lock`의 바뀜은 위 수용 5에 있다. 둘째 행은 `hbs_files` 항목의 `"hbs_plan"` 한 줄이다.
- 의존성 대장(`docs\architecture\dependencies.md` 1장)에 적은 새 사용처. 판정 6절 2에 따라 앞 행의 커밋에서 맞췄다. 둘째 행은 외부 크레이트의 사용처를 바꾸지 않는다.
  - `gpui`: `hbs_view_steps`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_diagram`, `hbs_station`, `hbs_runs`, `hbs_view_run`, `hbs_view_results`의 일반 의존. 시험에서는 `test-support`를 켠 dev 의존이다.
  - `futures`
    - 일반 의존: `hbs_engine_client`, `hbs_station`, `hbs_runs`.
    - `executor`를 더한 일반 의존(`block_on` 예외): `hbs_link`, `hbs_adapter`, `hbs_driver_std`.
    - dev `executor`: `hbs_engine_client`.
  - `windows`(모두 Windows 대상 =0.62.2)
    - `hbs_transport`: `Win32_Devices_Communication`, `Win32_Storage_FileSystem`, `Win32_Foundation`.
    - `hbs_adapter`: `Win32_System_Performance`.
    - `hbs_cli`: `Win32_System_Console`, `Win32_System_Power`.
  - `serde`(`derive`)와 `serde_json`: `hbs_machine_store`. `serde_json`의 용도 칸에 "PC 단위 저장 파일"을 더했다.
  - `proptest`: `hbs_debug`와 `hbs_machine_store`의 dev 의존.

## 리드에게 요청

1. **toolchain 사고.**
   - V-8 탐침의 첫 시도에서 rustup이 `1.98.1-x86_64-pc-windows-gnu`를 자동으로 설치했다(AGENTS 6절 위반). 지우지 않았다.
   - 지울지는 주도 세션과 소유자가 정한다.
   - 같은 방식의 탐침(`target\` 아래 사본을 `-Tree`로 검사)을 다시 쓸 때는 사본의 `rust-toolchain.toml`을 빼거나 그 자리에 override를 두어야 한다.
2. **V-8의 첫째를 어디서 확인할지.** 사본에서는 섰다(수용 7). worktree에서 직접 볼지는 규칙을 좁힐 때 정한다.
3. **`testBins.about`의 글.**
   - 글은 "Crates whose integration tests need executables of other workspace crates"인데, `hbs_adapter`는 자기 패키지를 적었다(N OD-44 (a)). gate는 문제없이 지었다.
   - 글을 고칠지는 주도 세션의 정책 조정이다. 수용 6 때문에 고치지 않았다.
4. **부록에만 있던 `testBins` 줄: 둘째 행에서 처리했다.** `hbs_simhost: [hbs_testkit]`을 넣었다(fix.md 더할 것 4).
5. **`hbs_workspace`와 `hbstudio`의 `fixtures` 전달.**
   - `hbs_workspace`: 둘째 행에서 처리했다. `fixtures`가 `hbs_plan/fixtures`와 `hbs_machine_store/fixtures`를 켠다(fix.md 더할 것 2, 3).
   - 그래도 `machine-store-app` 규칙은 지금 `hbs_workspace`의 `src/fixtures/`와 시험에서 그 크레이트의 모든 경로를 막는다. S3-GW2가 그 fixture를 부르려면 규칙을 좁힐 때 그 길을 열어야 한다.
   - `hbstudio`의 `fixtures = []`는 그대로다. fix.md에 없다.
6. **작성자가 정한 것의 확인**(T-14의 꼴).
   - 실행 파일 이름 `hbs-sim-faults`와 `hbs-adapter-rig`.
   - 기능 `Win32_System_Performance`.
   - `fixtures` 전달의 규칙(설계 결정 2)과 둘째 행의 예외(설계 결정 8).
   - `hbs_machine_store`의 `serde` `derive`와 dev `proptest`.
7. **같은 병합에서 맞춘 문서**(판정 6절 2의 첫 항). `tools\README.md`의 `machine-store-app` 글머리와 `dependencies.md` 1장의 여섯 줄을 앞 행의 커밋에서 썼다. 낱말을 확인해 주기 바란다.
8. **`hbs_files`의 `fixtures`와 `hbs_plan/fixtures`(둘째 행, 설계 결정 8).** 전달 줄을 넣지 않았다. S3-CX나 다른 뒤의 행에서 `hbs_files`의 `src/fixtures/`가 `hbs_plan::fixtures`를 불러야 한다면 그 줄은 병합 전에 들어가야 한다(T-13).
9. **`hbs_machine_store` 매니페스트 주석의 근거 이름(앞 행의 글, 경미).**
   - `[features]` 주석이 "Never a default and never asked for by a normal dependency"의 근거로 `tools/README.md`의 "Fixture paths"를 든다. 그 규칙은 실제로는 같은 파일의 "The `fixtures` feature in the manifests" 항목에 있다.
   - 둘째 행은 `hbs_workspace`의 새 주석만 바른 이름으로 썼다. fix.md의 넷 밖이라 `hbs_machine_store`의 주석은 고치지 않았다.
   - 고칠지는 주도 세션이 정한다. 이 꾸러미 뒤로 그 매니페스트를 고칠 행이 없다.
