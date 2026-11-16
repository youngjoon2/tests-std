# T001 r1 보고
- Instruction-Rev: 2
- task: T001-workspace-gate | round: 1 | status: done
- branch: task/T001-workspace-gate | commit: 2ead586b308f7e817835ffc2bca3c33e8c28d18b | gate: PASS

## 변경 요약

- 순수 계층 4개와 IO 계층 3개의 빈 라이브러리, 루트 Cargo workspace 및 최초 Cargo.lock을 만들었다. 제품 로직과 외부 크레이트는 없다.
- tools/gate.ps1을 구현했다. 검사 대상 폴더와 지시서를 명시하고, 툴체인 → 형식 → clippy → 테스트 → 의존성 정책 → 변경 경로 순으로 검사한다. 실패한 단계와 원인을 출력하고 종료 코드 1을 반환한다. 성공은 0이다.
- cargo-deny 라이선스·출처 정책, workspace lint, 테스트 내부 unwrap/expect/dbg 허용, LF 형식 설정을 추가했다.
- tools/test-gate.ps1에 T001 수용 기준을 실제 입력 변조로 검증하는 9개 시험을 넣었다. 시험 입력은 커밋하지 않았으며 원본 파일·lock은 바이트 그대로 복구했다.
- 커밋 후 gate 재실행 PASS, git status --porcelain 출력 없음. 지시서 밖의 영구 변경은 없다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 새 PowerShell에서 ops/env.ps1 실행 후 gate -Brief 호출 PASS. 커밋 전·후 모두 확인했다. 아래에 커밋 후 출력을 전부 실었다. |
| 2 | gnu-host: 설치된 실제 GNU rustc bin을 자식 프로세스 PATH 앞에 임시 배치했다. host=x86_64-pc-windows-gnu를 보고 toolchain 단계에서 exit 1, format 단계 진입 없음. PATH는 finally에서 복구했다. |
| 3-a | outside-path: 허용 범위 밖의 새 gate-outside-probe.txt가 paths 단계에서 거부됐다. |
| 3-b | protected-path: ops/env.ps1에 주석을 임시 추가했다. 범위 밖 진단과 별도로 Protected path not authorized by brief 진단을 확인했다. |
| 3-c | pure-external: hbs_doc에 MIT인 독립 path crate를 일반 의존으로 붙였다. workspace 밖 패키지 ID를 근거로 R1에서 거부됐다. registry 여부만 검사하지 않는다. |
| 3-d | forbidden-license: hbs_rpc에 GPL-3.0-only인 독립 path crate를 붙였다. cargo-deny의 error[rejected], 해당 SPDX, licenses FAILED, dependencies 단계 exit 1을 확인했다. |
| 3-e | production-unwrap: 제품 함수의 Option::unwrap에서 실제 error: used `unwrap()` on an `Option` value를 확인하고 clippy 단계가 실패했다. 단순히 명령에 포함된 lint 이름에 매칭하지 않는다. |
| 3-f | crlf-source: lib.rs를 CRLF로 바꾸자 format 단계가 파일 경로와 CR byte 진단을 출력했다. |
| 4 | 위 실패 시험 exit 1, test-unwrap/baseline exit 0. -Brief 누락도 대화형 프롬프트 없이 inputs 단계 exit 1이다. |
| 5 | cargo metadata --format-version 1 --all-features --locked --offline으로 7개 패키지와 아래 5개 내부 의존을 확인했다. 일반 의존의 외부 패키지는 0개다. |
| 6 | 사용법, 실제 단계별 명령, 전체 정상 출력 및 실패 출력 발췌를 이 보고서에 기록했다. |

추가 확인:

- test-unwrap: cfg(test) 안에서 문자열을 parse한 결과를 unwrap하는 테스트 1개가 실제 실행되어 통과했다. 시험 후 제거했다.
- 한글·공백 이름인 crates/hbs_doc/src/한글 소스.rs를 임시 생성하고 CRLF를 넣었다. git -z 출력이 UTF-8로 해석되어 정확한 경로가 format 실패에 출력됐다. 시험 후 삭제했다.
- gate와 deny.toml을 target/신뢰 사본/에 복사했다. gate 파일 해시 동일성을 확인하고, 현재 폴더는 target/, -Tree는 원래 worktree로 지정했다. 별도 위치의 정책 파일을 사용하는 호출과 스테이징된 21개 경로 검사가 모두 통과했다.
- 커밋 후 재실행으로 base..HEAD의 커밋된 21개 경로 검사도 통과했다. rename/삭제 자체를 별도 변조 시험하지는 않았다. 구현은 --no-renames로 양쪽 경로를 검사한다.

확인한 내부 의존:

```text
hbs_agent -> hbs_rpc
hbs_catalog ->
hbs_debug -> hbs_plan
hbs_doc ->
hbs_hilbench -> hbs_rpc
hbs_plan -> hbs_catalog, hbs_doc
hbs_rpc ->
```

## 설계 결정과 이유

### 모듈과 정책

모듈 이름과 나눔은 초안을 유지했다. 매니페스트에는 overview 5장의 화살표 5개만 선언했다. hbs_agent는 hbs_hilbench에 의존하지 않는다. 뼈대에는 아직 호출 API나 임의의 제품 동작을 넣지 않았다.

gate는 Cargo metadata의 workspace_members와 resolved package ID를 사용한다. R1은 일반 의존만 검사하므로 문서가 허용하는 dev 의존을 잘못 거부하지 않는다. 내부 모듈 의존 방향은 dev/build를 포함해 검사한다. 순수 모듈은 순수 계층의 허용 대상만 참조할 수 있으므로 일반 의존을 따라가도 외부 패키지로 나갈 수 없다. all-features를 사용하고 플랫폼 필터를 두지 않아 optional 및 타 플랫폼 조건 의존도 검사한다.

라이선스·출처 검사는 검사 대상의 deny.toml이 아닌 gate 사본과 같은 저장소 루트의 deny.toml을 사용한다. cargo-deny가 자동으로 읽는 deny.exceptions.toml, .deny.exceptions.toml, .cargo/deny.exceptions.toml은 현재 승인된 예외가 없으므로 명시적으로 거부한다. Cargo의 빌드 산출물은 --target-dir <Tree>/target으로 고정한다. RUSTUP_TOOLCHAIN과 CARGO_TARGET_DIR을 설정하지 않는다.

제품 라이선스는 이 작업에서 임의로 결정하지 않았다. unpublished workspace 멤버만 라이선스 검사에서 제외하며, 외부 path 의존은 제외하지 않는다. GPL 시험으로 이 구분을 확인했다. 외부 dev/build 의존도 검사하도록 include-dev/include-build를 모두 켰다.

### gate 사용법

개발자:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T001-workspace-gate\brief.md
```

리뷰어·매니저는 검사할 커밋 또는 시험 병합 결과가 체크아웃된 폴더를 -Tree로 준다. gate는 checkout이나 병합을 수행하지 않는다. main의 gate와 main의 deny.toml을 정책으로 쓰는 형식은 다음과 같다.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File D:\hbstudio\tools\gate.ps1 -Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T001-workspace-gate\brief.md -ChangeBase <시험병합_직전_main의_40자리_SHA>
```

- -Brief: 필수. 승인 내용을 추측하거나 지시서를 자동 탐색하지 않는다. UTF-8 Markdown의 정확한 `### 수정 가능 경로`, `### 이번에 허용하는 보호 경로` 절을 읽는다. 한 줄에 `- 경로 glob` 하나, 선택적인 공백 뒤 `(사유)`를 지원한다. `- 없음`은 빈 허용 목록이다. 절 누락·중복·빈 절·잘못된 항목은 실패한다.
- -Tree: 기본값은 호출 당시 현재 폴더다. 스크립트 폴더가 아니다. 저장소 루트만 허용하며, 그 폴더로 이동한 뒤 rustc를 검사한다.
- -ChangeBase: 생략하면 brief의 `base: main@<40자리 SHA>`다. 시험 병합에서는 최신 main의 전체 SHA를 반드시 명시해야 다른 작업의 변경을 이 작업의 변경으로 오인하지 않는다. brief base와 ChangeBase가 HEAD의 조상인지 검사한다. 움직이는 브랜치 이름은 받지 않는다.
- glob은 `/` 또는 `\` 구분자, `*`, `?`, `**`, `**/`를 지원한다. `**/`는 디렉터리 0개도 포함한다. 현재 지시서 경로 항목은 ASCII이며 공백 없는 저장소 상대 경로 형식이다. 검사 대상 파일 자체의 한글·공백 이름과 -Tree/-Brief의 한글·공백 경로는 별개로 지원한다.
- committed(base..HEAD), staged, unstaged, untracked 경로를 합집합으로 검사한다. 삭제된 경로도 남고 rename은 출발·도착 경로가 모두 남는다. 보호 경로 허용은 일반 수정 가능 경로 허용과 독립적으로 확인한다.
- source 검사 대상 확장자는 rs/ps1/psm1/psd1/toml이다. CR 바이트를 거부하고 PowerShell 스크립트는 ASCII인지도 검사한다. CSV 등 바이트 fixture는 일괄 LF 변환하지 않는다.

T001 실패 주입 시험 재현:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\test-gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T001-workspace-gate\brief.md
```

이 스크립트는 T001의 현재 무의존 매니페스트 구조를 전제로 한 시험이다. 같은 worktree를 동시에 편집하는 동안 실행하지 않는다. 실제 변경은 매 시험과 최종 finally에서 복구한다. 준비 단계에서만 가짜 path 의존용 lock을 --offline으로 만들고 gate 자체는 모두 --locked로 검사한다. 로그는 해당 worktree의 target/gate-tests/에 남는다.

### 단계별 실제 명령

`<Tree>`는 검사 worktree, `<PolicyRoot>`는 실행한 gate 사본의 저장소 루트다.

| 단계 | 실행 명령 또는 검사 |
|---|---|
| toolchain/입력 | rustc -vV; git -C <Tree> rev-parse --show-toplevel; git merge-base --is-ancestor <brief base> HEAD; git merge-base --is-ancestor <ChangeBase> HEAD; UTF-8 brief 파싱 |
| format | git -C <Tree> ls-files -z --cached --others --exclude-standard; 파일 바이트의 CR 및 PowerShell 비ASCII 검사; cargo fmt --all -- --check |
| clippy | cargo clippy --workspace --all-targets --all-features --locked --target-dir <Tree>/target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo |
| tests | cargo test --workspace --all-features --locked --target-dir <Tree>/target |
| dependencies | cargo metadata --format-version 1 --all-features --locked; workspace ID/의존 방향 검사; cargo deny --manifest-path <Tree>/Cargo.toml --workspace --all-features --locked --config <PolicyRoot>/deny.toml check licenses sources |
| paths | git -C <Tree> diff --name-only --no-renames -z <ChangeBase> HEAD --; git -C <Tree> diff --name-only --no-renames -z --cached --; git -C <Tree> diff --name-only --no-renames -z --; git -C <Tree> ls-files --others --exclude-standard -z; 수정 가능/보호 허용 glob과 각각 대조 |

## gate 출력

커밋 2ead586b308f7e817835ffc2bca3c33e8c28d18b에서 실행한 정상 gate의 전체 출력이다. 비어 있는 뼈대이므로 제품 단위 테스트와 doctest의 실제 테스트 수는 0이다. 정책 검증은 아래 실패 주입 시험으로 별도 확인했다.

```text
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\dev-a
> git merge-base --is-ancestor e837931fd927a175d2c7202d7269a06e968946de HEAD
> git merge-base --is-ancestor e837931fd927a175d2c7202d7269a06e968946de HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T001-workspace-gate\brief.md; change-base=e837931fd927a175d2c7202d7269a06e968946de
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\dev-a\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.14s
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\dev-a\target
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.06s
     Running unittests src\lib.rs (target\debug\deps\hbs_agent-ddb213f97c9c8b7c.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_catalog-919cee1b7e64148b.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_debug-15d62dd5c6cc0a47.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_doc-2de3d97a45d799e9.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_hilbench-57c1a61d1fd0f79f.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_plan-a3d801a0373315fe.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_rpc-512f359aa4c9a9db.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_agent

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_catalog

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_debug

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_doc

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_hilbench

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_plan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_rpc

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 21 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (toolchain, format, clippy, tests, dependencies, paths)
```

최종 실패 주입 실행 요약 원문:

```text
[test-gate] PASS gnu-host (exit=1)
[test-gate] PASS outside-path (exit=1)
[test-gate] PASS protected-path (exit=1)
[test-gate] PASS pure-external (exit=1)
[test-gate] PASS forbidden-license (exit=1)
[test-gate] PASS production-unwrap (exit=1)
[test-gate] PASS crlf-source (exit=1)
[test-gate] PASS test-unwrap (exit=0)
[test-gate] PASS baseline (exit=0)
[test-gate] PASS all 9 cases; original source and lock bytes restored
```

GNU 호스트, 범위 밖, 보호 경로, R1, CRLF 실패 출력 발췌:

```text
[gate] FAIL [toolchain]: Wrong toolchain: release=1.98.1, host=x86_64-pc-windows-gnu; required Rust 1.98.1 / x86_64-pc-windows-msvc. No build started.

[gate] FAIL [paths]: Outside allowed paths: gate-outside-probe.txt

[gate] FAIL [paths]: Outside allowed paths: ops/env.ps1
Protected path not authorized by brief: ops/env.ps1

[gate] FAIL [dependencies]: R1: pure module hbs_doc has an external normal dependency: gate_external (path+file:///D:/hbstudio-wt/dev-a/target/gate-tests/external#gate_external@0.0.0)

[gate] FAIL [format]: LF required; CR byte found in source: crates/hbs_doc/src/lib.rs

[gate] FAIL [format]: LF required; CR byte found in source: crates/hbs_doc/src/한글 소스.rs
```

금지 라이선스 실패 출력 발췌:

```text
error[rejected]: failed to satisfy license requirements
  ┌─ D:\hbstudio-wt\dev-a\target\gate-tests\external\Cargo.toml:5:12
  │
5 │ license = "GPL-3.0-only"
  │            ━━━━━━━━━━━━
  │            │
  │            rejected: license is not explicitly allowed
  │
  ├ GPL-3.0-only - GNU General Public License v3.0 only:
  ├   - OSI approved
  ├   - FSF Free/Libre
  ├   - Copyleft
  ├ gate_external v0.0.0
    └── hbs_rpc v0.1.0
        ├── hbs_agent v0.1.0
        └── hbs_hilbench v0.1.0

licenses FAILED, sources ok
[gate] FAIL [dependencies]: cargo failed (exit 4)
```

제품 코드 unwrap 실패 출력 발췌:

```text
error: used `unwrap()` on an `Option` value
 --> crates\hbs_doc\src\lib.rs:4:5
  |
4 |     value.unwrap()
  |     ^^^^^^^^^^^^^^
  |
  = note: if this value is `None`, it will panic
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#unwrap_used
  = note: requested on the command line with `-D clippy::unwrap-used`

error: could not compile `hbs_doc` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_doc` (lib test) due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)
```

별도 위치의 gate 사본으로 staged 상태를 검사한 출력 발췌:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\target\신뢰 사본\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 21 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

제품 접점 제안 없음. 모든 세션이 사용할 gate 호출 형식은 위에 기록했다. 상대 트랙용 제품 fixture는 없으며, 시험용 외부 크레이트는 target 아래에서 생성·삭제하므로 커밋에 없다.

## 지시서와 다른 점, 남은 것

- 모듈 초안과 다른 점 없음. gpui 계층, 제품 로직, hilbench 연동, 보호된 문서/ops/툴체인 파일을 영구 변경하지 않았다.
- 아직 main에 gate가 없으므로 main 경로의 실제 사본은 실행할 수 없었다. 대신 같은 바이트의 gate 및 정책을 다른 위치에 복사해 검사 대상/cwd/스크립트 위치 분리를 검증했다. 실제 시험 병합은 리뷰어가 수행한다.
- 계층 정책은 현재 7개 모듈을 분류한다. 새 모듈은 조용히 통과시키지 않고 Unclassified workspace module 오류로 표시한다. gpui 계층 도입 작업에서 해당 정책도 승인 범위에 포함해야 한다.
- gate는 매니페스트 의존 및 요청된 기계 검사를 담당한다. 순수 계층의 std 파일 IO 호출, 모델의 그리기 여부 같은 코드 의미까지 판정하는 분석기는 아니다.
- 직접 named glob에 한글/공백이 필요한 새 지시서는 파서 형식 확장이 필요하다. 현재 지시서는 그대로 읽을 수 있으므로 형식 변경 요청은 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

외부 크레이트 추가 0개. 최초 Cargo.lock은 내부 7개 패키지만 담는다. Rust 1.98.1 MSVC, 설치된 cargo-deny 0.20.2를 사용했다. 외부 코드 복사 없음.

허용 SPDX는 Apache-2.0, MIT, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-DFS-2016, Unicode-3.0이다. 목록 밖과 라이선스 불명은 cargo-deny가 거부한다. BSD/Unicode의 세부 SPDX 범위는 dependencies.md가 정한 S5 확정 전까지 이 목록으로 좁혔다. Zed git은 승인된 URL만 허용하고 rev 지정이 필요하다. 다른 git·registry는 거부한다. gpui 의존이나 임의의 patch는 넣지 않았다.

도구 설정은 공식 문서를 확인했다: https://embarkstudios.github.io/cargo-deny/checks/licenses/cfg.html, https://embarkstudios.github.io/cargo-deny/checks/sources/cfg.html, https://doc.rust-lang.org/clippy/lint_configuration.html, https://doc.rust-lang.org/cargo/commands/cargo-metadata.html. 사용한 명령 형식은 설치된 cargo deny --help/check --help와 실제 실행으로도 확인했다.

## "연동 미검증"으로 둔 가정

없음. hilbench와 무관한 작업이며 실행 파일이나 장비를 찾거나 실행하지 않았다.

## 매니저에게 요청

병합 뒤 workflow.md 7절의 호출 예시에 필수 -Brief와 다른 worktree의 -Tree, 시험 병합의 -ChangeBase 형식을 반영해 주기 바란다. 이후 gpui 계층을 추가하는 작업에는 gate의 분류 정책 변경도 수정 가능/보호 허용 경로에 포함해야 한다. 새 외부 의존성 승인 요청이나 차단 질문은 없다.

## 사용자 지시

창에서 받은 지시를 그대로 인용한다.

> [dev-a] 세션 시작 확인: 작업 폴더, 현재 브랜치 또는 커밋, rustc 호스트, AGENTS.md의 Instruction-Rev를 READY로 시작하는 한 줄로 답하라. 다른 작업은 하지 않는다.

> [dev-a] T001 r1: D:\hbstudio-wt\coord\tasks\T001-workspace-gate\brief.md를 읽고 수행
