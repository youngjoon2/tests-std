# S1-C 보고
- rev: 14 | package: S1-C | status: done
- branch: pkg/S1-C | commit: 389b78e446c48af9d2885b67e2985bbcd5783096 | gate: PASS

## 변경 요약

### 뼈대

- 커밋: `31247e96edc27776f24b92f84b77793ce6003c55` (base `93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc`, 경로 56개). 작업 트리는 깨끗하다.
- 핵심 gate는 PASS다. 행은 OD-39 때문에 막혔다: `toml_edit`의 판을 정하지 않았다("리드에게 요청" 1).
- 한 일 (계획 7.1절 Step 1과 6장. 순서는 `tools\README.md`의 "Adding a crate"):
  - **`tools/policy/layers.json`**: 6장 표 그대로다.
    - `hbs_catalog.extraDeps = ["hbs_script"]`, `hbs_bench.extraDeps = ["hbs_script"]`, `hbs_engine.extraDeps = ["hbs_record", "hbs_sim"]`
    - `testBins.map = { "hbs_cli": ["hbs_simhost", "hbs_testkit"] }`
    - `knowledge` 규칙의 `paths`에 `hbs_rpc::connect_device`를 더했다.
    - 나머지(`sets`, `pureOrder`, `reach`, `integrationTests`, 다른 `api` 규칙, `devOnly`)는 그대로다.
  - **뿌리 `Cargo.toml`**: 구성원 15개를 더해 18개가 됐다. `[workspace.dependencies]`에는 다음을 넣었다.
    - 새 크레이트 15개의 경로 항목
    - `serde = "=1.0.229"`
    - `serde_json` (`=1.0.154`, `preserve_order`, `raw_value`)
    - `futures` (`=0.3.34`, 기본 기능 없이 `std`, `async-await`)
    - `proptest` (`=1.12.0`, 기본 기능 없이 `std`)
    - `sha2 = "=0.10.9"`
    - `toml_edit`은 없다(막힘).
  - **`Cargo.lock`**: `.\tools\cargo.ps1 metadata --offline --format-version 1`(`--locked` 없이)로 고쳤다. 이미 잠긴 판을 바꾸지 않는 해석이다.
    - 바뀐 것은 새 작업공간 패키지 15개의 항목과, `hbs_rpc`의 의존 목록에 든 `hbs_testkit` 한 줄뿐이다.
    - 173줄 추가, 0줄 삭제. 외부 패키지 항목은 바뀌지 않았다.
    - `cargo update`와 `generate-lockfile`은 쓰지 않았다.
  - **크레이트 15개의 매니페스트**: 6장 표의 일반 의존, dev 의존, `fixtures` 기능과 그 전달, 대상을 그대로 넣었다.
    - 모두 `[lints] workspace = true`다.
    - fixture가 있는 `hbs_` 크레이트에 대한 dev 의존은 `features = ["fixtures"]`를 적었다.
    - `hbs_simhost`는 `futures`에 `executor`를 더했다.
    - 대상은 다음과 같다. 셋 다 `[[bin]] path = "src/main.rs"`다.
      - `hbs_simhost`: 실행 파일 `hbs-sim`만
      - `hbs_cli`: 라이브러리와 `hbs`
      - `hbs_testkit`: 라이브러리와 `hbs-peer`
    - `cargo metadata`로 본 대상과 기능은 표와 같다. 자동 대상이 따로 생기지 않았다.
  - **`crates/hbs_rpc/Cargo.toml`**: dev 의존 `hbs_testkit` 한 줄만 더했다.
  - **`clippy.toml`**:
    - 순수 크레이트 아홉(text, schema, script, catalog, bench, plan, record, sim, engine)에 `tools\policy\clippy-pure.toml`의 사본을 두었다.
    - `crates\hbs_testkit\`에는 뿌리 `clippy.toml`에서 spawn-ban 블록을 뺀 사본을 두었다. `crates\hbs_rpc\clippy.toml`과 바이트가 같다.
  - **`tools/policy/wire-fields.txt`**: 계획 3.9절의 이름 16개와 주석 세 줄을 더했다.
  - **소스**:
    - 라이브러리가 있는 14개 크레이트에 `src/lib.rs`(크레이트 문서 줄)를 두었다.
    - fixture가 있는 8개 크레이트(text, schema, script, catalog, bench, plan, record, engine)에는 `#[cfg(feature = "fixtures")] pub mod fixtures;`를 넣었다. `src/fixtures/mod.rs`에는 문서 줄만 있다.
    - 실행 파일 셋은 빈 `main`이 든 `src/main.rs`다.
    - `NotInThisStage`는 없다.
  - **`fixtures/README.md`**: 한국어로 적었다. 계획 5장의 표와 규칙 1~8, C-2의 Rust fixture 규칙(기능, 전달, 손으로 만든 값, `panic!` 규칙, `--all-features`)이 들어 있다.
- 계획과 달라진 곳과 이유:
  1. **`toml_edit`이 없다.** OD-39의 결정은 "0.22(TOML 1.0) 줄이 Windows 그래프에 있으면 그것, 없으면 고르기 전에 보고"다. 두 판 모두 Windows 그래프에 없어서 고르지 않았다. 그래서 `hbs_files`의 매니페스트에 이 줄이 빠져 있다.
  2. **`hbs_record`의 `fixtures` 기능에 `dep:hbs_script`, `dep:hbs_catalog`, `dep:hbs_bench`를 같이 적었다.** `"hbs_script/fixtures"`만 적으면 cargo가 선택 의존마다 공개 기능(`hbs_script`, `hbs_catalog`, `hbs_bench`)을 만든다(`cargo metadata`로 확인). 그러면 fixture 없이 그 의존만 켜는 기능이 생긴다. `dep:`를 적어 기능을 `fixtures` 하나로 두었다. 켜지는 것은 계획과 같다.
  3. **`layers.json`의 `knowledge` 규칙 설명(`about`)에 `connect_device`를 더했다.** 경로 목록과 맞춘 것뿐이고 정책을 풀지 않는다.
  4. **`[workspace.dependencies]`의 경로 항목은 1단계 크레이트에만 두었다**(새 15개와 원래 있던 `hbs_rpc`). `hbs_ui`, `hbs_shell`은 손대지 않았다. `hbs_rpc`의 외부 의존 선언도 표대로 그대로다.
- 계획이 "Not verified"로 적은 것:
  - **OD-39, `toml_edit`: 계획과 다르다. 두 판 모두 Windows 대상 그래프에 없다.**
    - 0.22.27은 `cbindgen`(빌드 의존) → `gpui_apple`(macOS·iOS 전용) 경로로만 lock에 있다.
    - 0.25.19는 `proc-macro-crate` → `zbus_macros`·`zvariant_derive` → `oo7` → `gpui_linux`(Linux 전용) 경로로만 있다.
    - `.\tools\cargo.ps1 tree --locked --offline --target x86_64-pc-windows-msvc -e all --all-features --workspace -i 'toml_edit@<판>'`는 두 판 모두 "nothing to print"를 냈다(`-e no-dev`로도 같다). `--target all`로 돌리면 위 경로가 나온다.
  - **dev 전용 `hbs_testkit`의 실행 파일 대상은 `layers`를 지난다.** `layers` 단계가 18개 크레이트를 위반 없이 통과했다.
  - **gate의 인자로 `fixtures` 기능과 전달이 빌드된다.**
    - clippy 두 번과 시험이 선택된 16개 크레이트에서 `--all-features --locked`로 통과했다.
    - 전달 항목의 이름이 틀리면 cargo의 해석이 실패하므로, 전달 이름은 맞는 것이 확인됐다.
    - fixture 모듈이 비어 있어서, 하류 fixture가 상류 fixture를 부르는 경우는 행 a~g에서 처음 돈다.
    - 기능을 끈 빌드도 성공했다: `.\tools\cargo.ps1 check --workspace --exclude hbs_ui --exclude hbs_shell --lib --bins --locked`.
  - **덧붙여 확인한 것: 실행 파일 `hbs-sim`의 크레이트 이름은 `hbs_sim`이라 라이브러리 `hbs_sim`과 같다.**
    - `use hbs_sim as _;`를 잠시 넣고 `.\tools\cargo.ps1 check -p hbs_simhost --bins --all-features --locked`가 성공하는 것을 본 뒤 되돌렸다. 커밋에는 없다.
    - 작업공간 전체의 `cargo doc`에서는 문서 폴더 이름이 겹친다는 경고가 날 수 있다. 돌려 보지는 않았다.
- gpui 크레이트를 빌드하는 명령과 전체 gate는 돌리지 않았다.

### 뼈대 보완

- 커밋: `389b78e446c48af9d2885b67e2985bbcd5783096` (부모 `31247e96edc27776f24b92f84b77793ce6003c55`, 경로 3개, 3줄 추가 0줄 삭제). 작업 트리는 깨끗하다. 핵심 gate는 PASS다(아래 "gate 출력").
- 머리의 status는 지금까지 닫은 행(뼈대와 뼈대 보완)의 상태다. OD-39의 막힘은 풀렸다. 꾸러미 전체로는 행 a~g가 남았다.
- 한 일 (decisions.md 5절 그대로):
  - **뿌리 `Cargo.toml`**: `[workspace.dependencies]`의 `sha2` 다음 줄에 `toml_edit = { version = "=0.22.27", default-features = false, features = ["parse"] }`.
  - **`crates/hbs_files/Cargo.toml`**: 일반 의존에 `toml_edit.workspace = true`. 계획 6장 표의 순서대로 `hbs_schema`와 `sha2` 사이에 두었다.
  - **`Cargo.lock`**: 뼈대 행과 같은 방법으로 고쳤다. `.\tools\cargo.ps1 metadata --offline --format-version 1`(`--locked` 없이)이고, 잠긴 판을 바꾸지 않는 해석이다.
    - 바뀐 것은 `hbs_files`의 의존 목록에 든 `"toml_edit 0.22.27"` 한 줄뿐이다(1줄 추가, 0줄 삭제).
    - `toml_edit` 0.22.27, `toml_datetime` 0.6.11, `winnow` 0.7.15의 항목은 이미 lock에 있었고 바뀌지 않았다.
    - `cargo update`와 `generate-lockfile`은 쓰지 않았다.
- 확인한 것:
  1. **`parse` 기능만으로 빌드된다.**
     - Windows 대상 그래프에서 `toml_edit` 0.22.27에 켜진 기능은 `parse` 하나다. `hbs_files`만 켠다.
     - 명령: `.\tools\cargo.ps1 tree --offline --locked --workspace --all-features --target x86_64-pc-windows-msvc -e features -i toml_edit@0.22.27`.
     - gate의 clippy 두 번과 시험이 이 구성으로 `toml_datetime` 0.6.11, `winnow` 0.7.15, `toml_edit` 0.22.27, `hbs_files`를 빌드했고 통과했다.
  2. **Windows 대상 그래프에 새로 드는 패키지는 3개다.**
     - 잰 방법: `.\tools\cargo.ps1 tree --offline --locked --workspace --all-features --target x86_64-pc-windows-msvc -e no-proc-macro --prefix none`의 패키지 집합을 바꾸기 전과 견줬다. 290개가 293개가 됐고 빠진 것은 없다.
     - `toml_edit` 0.22.27: MIT OR Apache-2.0
     - `toml_datetime` 0.6.11: MIT OR Apache-2.0
     - `winnow` 0.7.15: MIT
     - 라이선스는 내려받아 둔 각 크레이트의 `Cargo.toml`의 `license` 필드에서 읽었다.
     - `toml_write`는 들지 않는다. `display` 기능에서만 온다. decisions.md 5절이 "parse만으로도 끌어오면"이라고 단 조건이 거짓이었다.
     - `indexmap` 2.14.2와 그 의존(`hashbrown` 0.17.1, `equivalent` 1.0.3)은 이미 그래프에 있었다.
  3. **cargo-deny 통과.** gate의 `dependencies` 단계가 `licenses ok, sources ok`를 냈다. 대상 거르기 전 외부 패키지 수는 636개로 뼈대 행과 같다. lock에 새 패키지 항목이 없기 때문이다.
  4. **`parse`만으로 범위(span) 정보가 있는 해석기를 쓸 수 있다.** 기능을 넓히지 않았다.
     - 기능 표(`toml_edit` 0.22.27의 `Cargo.toml` `[features]`):
       - `default = ["parse", "display"]`
       - `parse = ["dep:winnow"]`, `display = ["dep:toml_write"]`
       - `serde`, `perf`, `unbounded`, `unstable-debug`
     - 공개 API 문서와 소스의 `cfg` 표시:
       - `ImDocument::parse`만 `parse` 뒤에 있다.
       - 다음은 기능 표시가 없다: `Item`, `Table`, `Value`, `Key`, `Array`, `InlineTable`, `ArrayOfTables`, `Repr`, `RawString`의 `span()`, `Table::get_key_value`, `TomlError::span()`과 `message()`.
       - `display`가 막는 것은 `Display` 구현, `display_repr`, `default_repr`, 내부 인코딩뿐이다.
       - 범위는 `ImDocument`에만 남는다. `DocumentMut`로 바꾸면(`into_mut`) 지워진다.
     - 덧붙여 확인한 것: 버리는 탐침으로 컴파일하고 실행했다.
       - 탐침은 작업공간 밖의 독립 패키지다. 같은 판과 같은 기능을 쓰고, `target\probe-s1c\probe\` 아래에 있으며 커밋하지 않았다.
       - 명령: `.\tools\cargo.ps1 run --offline --manifest-path target\probe-s1c\probe\Cargo.toml --target-dir target\probe-s1c\probe\target`.
       - `hbs_files`의 코드는 쓰지 않았다.
     - 관찰한 것. `hbs_files` 물결 꾸러미가 계약 14의 범위 규칙과 맞출 때 쓸 정보이고, 이 행에서 정한 것은 아니다.
       - 키는 점으로 나뉜 조각마다 자기 글자의 범위를 받는다.
       - 스칼라 값은 따옴표까지 든 토큰 전체를 받는다.
       - 인라인 표는 `{`부터 `}`까지, 배열은 `[`부터 `]`까지다.
       - 머리 표(`[rail.vbat]`)의 `span()`은 머리의 `[`부터 그 표의 마지막 항목 끝까지다. `]`에서 끝나지 않는다.
       - 머리나 점 키에서 부모로만 생긴 표(`rail`, `a.b = 1`의 `a`)는 `span()`이 없다. 그 키 조각의 범위는 있다.
       - 표 배열의 `span()`은 첫 `[[`부터 마지막 원소의 끝까지다.
       - 뿌리 표의 `span()`은 문서 전체가 아니다. 0부터 뿌리의 마지막 항목 끝까지다.
       - 같은 표에서 겹친 키는 `TomlError`로 거부된다. `span()`은 두 번째로 나온 키 글자이고(`"a = 1\nb = 2\na = 3\n"`에서 12..13), 종류는 글(``duplicate key `a` in document root``)로만 있다.
- 계획과 달라진 곳과 이유: 없다.
- gpui 크레이트를 빌드하는 명령은 돌리지 않았다. 빌드한 것은 gate의 선택(16개 크레이트)과 탐침뿐이다.

## 수용 기준별 근거

뼈대 행에 걸린 것만 적는다.

- **1**: 구성원은 18개다. 전체 gate는 돌리지 않았다(지시: gpui 빌드 금지).
- **7**: 위 "한 일"과 달라진 곳 1~4에 적었다. `toml_edit`은 "뼈대 보완"에 적었다.
- **8**: 뼈대 보완으로 `toml_edit`이 들어가서, 6장의 의존(일반, dev, 기능 전달)이 매니페스트에 전부 있다. 행 a~g는 매니페스트를 고칠 일이 없다.
- **9**: `scans` 통과(글 파일 210개).
- **2~6**: 뼈대 행의 일이 아니다.

## 설계 결정과 이유

- 실행 파일 셋은 모두 `src/main.rs`에 두고 `[[bin]]`으로 이름만 준다. 계획 7.1을 따랐다.
- fixture는 디렉터리 모듈(`src/fixtures/mod.rs`)이다(C-2). 구현 꾸러미의 범위에서 빼기 쉽다.
- lock은 `cargo metadata --offline`으로 해석했다. 빌드 자리가 필요 없고, 내려받는 것이 없고, 잠긴 판을 바꾸지 않는다. diff로 확인했다.

## gate 출력

### 뼈대

```
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S1-C\scope.txt base=93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc; 56 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 56 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s)
[gate] START scans
[gate] Scans: 210 files outside legacy/ (210 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names; stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_schema, hbs_script, hbs_sim, hbs_simhost, hbs_testkit, hbs_text, hbs_wire]; crate entries []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 171 file(s) from 39 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

시험 단계에서 `hbs_rpc`의 기존 시험(19 + 2 + 14 + 39개)이 통과했다. 새 크레이트에는 아직 시험이 없다.

### 뼈대 보완

커밋 `389b78e446c48af9d2885b67e2985bbcd5783096`의 내용(커밋 직전 작업 트리)에서 돌렸다. `dependencies` 단계의 cargo-deny는 `licenses ok, sources ok`를 냈다.

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S1-C\scope.txt base=93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc; 56 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 56 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s)
[gate] START scans
[gate] Scans: 210 files outside legacy/ (210 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names; stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_schema, hbs_script, hbs_sim, hbs_simhost, hbs_testkit, hbs_text, hbs_wire]; crate entries []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 171 file(s) from 39 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

경로 수가 뼈대와 같은 56개인 것은, 이 행이 고친 세 파일이 이미 base 이후 바뀐 경로에 들어 있었기 때문이다.

## 계약과 다른 점, 남은 것

- 뼈대 행에서 빠졌던 `toml_edit`은 뼈대 보완 커밋에 들어갔다(decisions.md 5절).
- `tests/<crate>.rs`는 뼈대의 경로가 아니어서 만들지 않았다. 각 단위가 만든다. cargo가 자동으로 찾으므로 매니페스트를 고칠 일은 없다.

## 의존성과 lock 변경

- 새 외부 크레이트는 없다. 외부 항목은 모두 lock에 이미 있는 판이다.
  - `serde` 1.0.229, `serde_json` 1.0.154
  - `futures` 0.3.34: `hbs_cli`는 `executor` 없이, `hbs_simhost`는 `executor`와 함께
  - `proptest` 1.12.0: 순수 크레이트 아홉의 dev 의존
  - `sha2` 0.10.9: `hbs_files`
- lock은 작업공간 항목만 바뀌었다. Windows 그래프의 외부 패키지 집합은 그대로다. cargo-deny(라이선스, 출처)는 통과했다.
- 뼈대 보완:
  - `toml_edit` 0.22.27을 기본 기능 없이 `parse`만 켜서 넣었다. `hbs_files`의 일반 의존이다.
  - lock은 `hbs_files`의 의존 목록 한 줄만 바뀌었다.
  - Windows 그래프에 새로 드는 외부 패키지는 3개다. 셋 다 이미 lock에 있던 판이다.
    - `toml_edit` 0.22.27: MIT OR Apache-2.0
    - `toml_datetime` 0.6.11: MIT OR Apache-2.0
    - `winnow` 0.7.15: MIT
  - cargo-deny는 통과했다.

## 리드에게 요청

1. **(해결됨: decisions.md 5절, 커밋 `389b78e446c48af9d2885b67e2985bbcd5783096`) OD-39를 정해 달라.** 각 판을 이 worktree에서 잠시 넣어 재 본 뒤 되돌렸다.
   - 잰 방법: `toml_edit`을 뿌리와 `hbs_files`에 넣고, `.\tools\cargo.ps1 tree --offline --workspace --all-features --target x86_64-pc-windows-msvc -e no-proc-macro --prefix none`의 패키지 집합을 넣기 전과 견줬다. 기본 기능(`parse`, `display`)으로 쟀다.
   - **(a) `=0.22.27` (TOML 1.0)**
     - Windows 그래프에 새로 드는 패키지는 4개다: `toml_edit` 0.22.27, `toml_datetime` 0.6.11, `toml_write` 0.1.2, `winnow` 0.7.15.
     - 라이선스는 `winnow`가 MIT, 나머지가 MIT OR Apache-2.0이다.
     - lock은 한 줄 바뀐다: `hbs_files`의 의존 목록에 `"toml_edit 0.22.27"`.
     - `toml_write`는 `display` 기능에서 온다. `features = ["parse"]`만 켜면 빠질 것이다. 이것은 크레이트의 기능 표에서 읽은 것이고 재 보지 않았다.
   - **(b) `=0.25.19` (TOML 1.1)**
     - 새로 드는 패키지는 `toml_edit` 0.25.19 하나다.
     - 그 의존은 gpui → `embed-resource`(빌드 의존) → `toml` 1.2.1 경로로 이미 Windows 그래프에 있다: `toml_datetime` 1.1.3, `toml_parser` 1.1.5, `toml_writer` 1.2.0, `winnow` 1.0.5, `indexmap`.
     - lock은 두 줄 바뀐다: `hbs_files`의 의존 목록에 한 줄, lock의 `toml_edit` 0.25.19 항목의 의존에 `"toml_writer"` 한 줄.
   - 어느 쪽이든 고칠 곳은 이 범위 파일에 이미 있는 보호 경로 셋이다: 뿌리 `Cargo.toml`, `crates/hbs_files/Cargo.toml`, `Cargo.lock`. 행 a는 이것을 쓰지 않는다. 늦어도 행 d 앞에 이 행의 수정 회차로 넣으면 된다.
2. `tools\README.md`의 `knowledge` 설명(정책 결정 15와 "Forbidden APIs"의 knowledge 항목)은 아직 `LaunchSpec`, `run`, `connect`만 적는다. `connect_device`를 더해야 하는데, 이 꾸러미의 범위 밖이다.
3. 계획 6장의 "Document follow-ups for the lead"와 의존성 대장(`dependencies.md`)의 후속(`proptest`, `sha2`, `toml_edit`을 "도입됨"으로. `toml_edit`은 `parse`만 켠 0.22.27이고, Windows 그래프에 `toml_datetime` 0.6.11과 `winnow` 0.7.15를 같이 들인다)이 남아 있다.
