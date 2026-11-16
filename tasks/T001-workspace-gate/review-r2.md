# T001 r2 리뷰
- task: T001-workspace-gate | round: 2 | reviewed_commit: 714efd9f7965ec14740fd167f029c46e16849690
- main_at_review: d020b95df45601a55b54e936be6dc38a6ee49aab | merge_tree: cd14c3e4cc9061a06bdbcc4a43d31edc93829dda
- gate_on_merge: PASS | verdict: PASS

## 수행한 검증

### 0~4단계: 시험 병합

- review worktree `git status --porcelain` 출력 없음.
- `git -C D:\hbstudio rev-parse main` = d020b95(매니저 메시지와 같다). 3ba94e2 뒤의 main 변경은 문서 세 개(AGENTS.md Instruction-Rev 3, dependencies.md, herdr.md)다. 리뷰 전에 그 diff를 읽었다.
- 커밋 714efd9의 부모는 r1 커밋 2ead586이다(r1 커밋을 다시 쓰지 않음). `task/T001-workspace-gate` = 714efd9. 메시지 `T001: check unpublished external licenses and classify input errors`.
- r1→r2 변경: `deny.toml`(주석 4줄), `tools/gate.ps1`, `tools/test-gate.ps1` 셋. 수정 전달의 범위(F1, F2)와 지시서의 수정 가능 경로 안이다.
- `git switch --detach d020b95` 뒤 `git merge --no-ff --no-edit 714efd9`: 충돌 없음, 훅에 막히지 않음. 병합 커밋 09f5fc1(버리는 커밋), `HEAD^{tree}` = cd14c3e4cc9061a06bdbcc4a43d31edc93829dda. main...714efd9의 변경은 r1과 같은 21개 경로다.

### 5단계: gate

main에 gate가 아직 없다. 그래서 r1과 같이 후보 커밋의 `tools\gate.ps1`·`deny.toml`(시험 병합 트리의 사본)을 읽은 뒤 실행했다. r1→r2 diff는 처음부터 끝까지 읽었다. 호출:

```
Set-Location D:\hbstudio-wt\review; D:\hbstudio\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File D:\hbstudio-wt\review\tools\gate.ps1 -Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T001-workspace-gate\brief.md -ChangeBase d020b95df45601a55b54e936be6dc38a6ee49aab
```

종료 코드 0. 실행 뒤 `target\gate-dependencies-*.json`이 남지 않았다. 출력은 맨 아래에 있다.

### 바뀐 부분의 설계 확인 (diff 읽기)

- F1: `Check-DependencyPolicy`(gate.ps1:158-184)가 동작을 바꾼다. `cargo metadata` 결과에서 `workspace_members`에 ID가 **정확히**(`-cnotcontains`, 대소문자 구분) 들어 있지 않은 패키지의 `publish`만 `$null`로 바꾼다. 그 결과를 `ConvertTo-Json -Depth 100 -Compress`, BOM 없는 UTF-8로 `<Tree>\target\gate-dependencies-<guid>.json`에 쓴다. 그 파일을 `cargo deny --metadata-path`로 넘기고, `finally`에서 그 파일 하나만 지운다. 매니페스트와 lock은 건드리지 않는다. `deny.toml`의 `ignore = true`는 그대로 두고, "gate를 통해서만 이 정책이 맞다"는 경계를 주석(deny.toml:23-27)과 보고서에 적었다.
- F2: `Start-Stage 'inputs'`가 Brief 확인보다 앞으로 왔다. Tree 확인, Brief 해석, base·ChangeBase 조상 확인이 모두 inputs 안에서 끝난 뒤 toolchain이 시작된다. 빌드(format 이후)는 여전히 toolchain 확인 뒤에만 시작한다.

### 7단계: 찔러 보기 (시험 병합 트리, 임시 변경, 경우마다 HEAD로 되돌림)

r1의 시험 스크립트를 다시 만들어 r1의 모든 경우(회귀)와 F1·F2를 겨냥한 경우를 함께 돌렸다. 외부 크레이트 fixture는 r1과 같다: `target/review-probe/ext`(`probe_ext`), 루트 `[workspace]`에 `exclude = ["target/review-probe"]`, `cargo generate-lockfile --offline`. 모든 경우 뒤 `git status --porcelain` 출력 없음, `target\gate-dependencies-*.json` 0개.

F1 겨냥:

| 경우 | 입력 | 결과 | 기대와 |
|---|---|---|---|
| r1 재현 그대로 | hbs_rpc 일반 의존 `probe_ext`, `GPL-3.0-only`, `publish = false` | exit 1, `[gate] Licenses: 1 external packages checked …`, `error[rejected]`(probe_ext GPL-3.0-only), `FAIL [dependencies]` | 맞음(r1에서는 PASS였다) |
| 비공개 GPL dev 의존 | 같은 크레이트를 `[dev-dependencies]`로 | exit 1, `error[rejected]` | 맞음 |
| 비공개 GPL build 의존 | `[build-dependencies]`로 | exit 1, `error[rejected]` | 맞음 |
| 비공개 전이 의존 | hbs_rpc → `probe_ext`(MIT, publish=false) → `probe_ext2`(`MPL-2.0`, publish=false) | exit 1, `Licenses: 2 external …`, `error[rejected]` probe_ext2 MPL-2.0 | 맞음 |
| 사설 레지스트리 표기 | `publish = ["some-private-registry"]`, GPL-3.0-only | exit 1, `error[rejected]` | 맞음 |
| 비공개 OR 허용 | `MIT OR GPL-3.0-only`, publish=false | exit 0 PASS | 맞음(OR 규칙) |
| 순수 모듈의 비공개 dev 의존 | hbs_doc `[dev-dependencies]` probe_ext(MIT, publish=false) | exit 0 PASS | 맞음(R1은 일반 의존 기준) |
| 정책 사본·다른 cwd | gate와 deny.toml을 `target\review-probe\정책 사본\`(한글·공백)에 복사, cwd `C:\`, 비공개 GPL 의존 | exit 1, `error[rejected]`, 임시 metadata는 -Tree 쪽 `target`에 생기고 지워짐 | 맞음 |

F2 겨냥:

| 경우 | 결과 | 기대와 |
|---|---|---|
| -Brief 없음 | `START inputs` 뒤 `FAIL [inputs]: Supply -Brief …`, toolchain 미진입 | 맞음 |
| "이번에 허용하는 보호 경로" 절을 비운 지시서 사본(한글·공백 경로) | `FAIL [inputs]: Brief section '이번에 허용하는 보호 경로' has no entries; …` | 맞음(r1에서는 `[toolchain]`) |
| -Tree가 저장소 루트가 아님(`crates`) | `FAIL [inputs]: -Tree must be the repository root …` | 맞음 |
| -ChangeBase가 HEAD의 조상이 아님(37f71b7) | `> git merge-base --is-ancestor 37f71b7… HEAD` 다음 줄에 `FAIL [inputs]: git failed (exit 1)` | 단계는 맞음. 메시지는 바로 위 명령 줄로 원인을 알 수 있다 |
| -ChangeBase에 브랜치 이름(`main`) | `FAIL [inputs]: -ChangeBase must be a full commit SHA …` | 맞음 |
| GNU 호스트(`RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu`) | `START inputs, toolchain` 뒤 `FAIL [toolchain]: Wrong toolchain … No build started.`, format 미진입 | 맞음(수용 기준 2 유지) |

r1 회귀(모두 r1과 같은 결과):

| 경우 | 결과 |
|---|---|
| unwrap / expect / dbg! / todo! / 쓰지 않는 변수 | 각각 `FAIL [clippy]`와 해당 lint |
| rustfmt 위반 | `FAIL [format]` |
| CRLF toml | `FAIL [format]: LF required … crates/hbs_doc/Cargo.toml` |
| 비ASCII ps1 | `FAIL [format]: PowerShell 5.1 scripts must be ASCII …` |
| 범위 밖 untracked / 보호 경로 삭제 / staged 보호 경로 | 각각 `FAIL [paths]`와 해당 경로 |
| 보호 허용 "없음" 지시서 사본 | Cargo.lock, Cargo.toml 8개, deny.toml, tools 2개에 `Protected path not authorized` |
| -ChangeBase 생략 | main 쪽 문서·ops 변경 5개가 범위 밖·보호 경로로 거부(fail closed) |
| 예외 파일 | `FAIL [dependencies]: Unapproved cargo-deny license exception file` |
| 순수 target 의존 / 순수 optional 의존 | `R1: pure module hbs_doc has an external normal dependency` |
| 순수→IO / agent→hilbench | `Dependency direction: … is not allowed` |
| lock 낡음 | `FAIL [clippy]`, `cannot update the lock file … --locked` |
| 공개 GPL / MPL / 라이선스 없음 | `error[rejected]` / `error[rejected]` / `error[unlicensed]` |
| 공개 OR(`MIT OR GPL-3.0-only`) | PASS |
| 변경 없음 | PASS |

### gpui 그래프로 본 F1 수정 (T002 커밋 37f71b7의 `spikes\gpui`, review worktree의 `target\` 아래 사본)

gate의 F1 처리는 PowerShell 5.1의 `ConvertFrom-Json`/`ConvertTo-Json` 왕복에 기댄다. 그래서 gpui를 들일 때 실제로 마주칠 그래프로 따로 확인했다. gate와 같은 호출(`cargo metadata --format-version 1 --all-features --locked`, 줄을 이어 `ConvertFrom-Json`)과 gate와 같은 변환을 같은 코드 줄로 재현했다.

- 크기와 시간: metadata 3,017,426자, 패키지 589개. `ConvertFrom-Json` 0.29초, `ConvertTo-Json -Depth 100` 0.25초.
- 충실도: 원본 metadata에서 비멤버의 `publish`만 null로 바꾼 기대값과 gate식 출력을 Python으로 깊이 비교했다. 차이 0건. `publish` 제한이 풀린 패키지는 19개이고, 모두 publish=false인 Zed 크레이트다.
- 판정 비교: 정책은 r2 `deny.toml`, 모든 대상이다. gate식 metadata와 원본 metadata 모두 `error[rejected]` 3건(MPL-2.0)과 `error[source-not-allowed]` 16건으로 같다. S5의 결과와도 같다.
- **주입 시험:** 두 metadata에서 `gpui_windows`(Zed git 출처, `publish = []`)의 license를 `GPL-3.0-only`로 바꿨다.
  - gate식 metadata: `error[rejected]` 4건이고, `gpui_windows`의 GPL-3.0-only가 포함된다.
  - 원본 metadata(= r1 방식): 3건이고, `gpui_windows`는 검사되지 않는다.
  - 즉 r1 F1의 "영향"에 적은 git 크레이트 경우가 r2에서 실제로 막힌다.

## 수용 기준 대조

1. 확인됨. 시험 병합 트리(main d020b95 위)에서 env.ps1 뒤 gate PASS, exit 0.
2. 확인됨. GNU 호스트에서 toolchain 단계 exit 1, format 미진입. 입력 단계가 앞에 생겼어도 빌드 전에 실패한다.
3. 확인됨. 여섯 항목 모두 실패하고 출력으로 원인을 알 수 있다. 라이선스 항목은 r1의 미충족(F1)이 해결됐다. 공개·비공개, 일반·dev·build, 직접·전이 의존 모두에서 거부된다.
4. 확인됨. 통과 0, 실패 1. 입력 오류는 `[inputs]`, 툴체인 오류는 `[toolchain]`으로 나온다(F2 해결).
5. 확인됨. 매니페스트와 lock은 r1과 같다. `R1 and dependency directions PASS`.
6. 확인됨. 보고서에 사용법, 단계별 명령(새 inputs 단계와 `--metadata-path` 포함), 시험 출력 발췌가 있다. r1 보고의 잘못된 서술을 r2 보고서에서 바로잡았다(수정 전달의 요구).

## 결함

없음.

## 이전 결함의 상태

- F1 [주요] 해결. r1 재현 입력 그대로에서 `FAIL [dependencies]`, `error[rejected]` GPL-3.0-only. dev·build·전이·사설 레지스트리 표기 변형과 gpui 그래프의 git 크레이트 주입에서도 거부된다(위 표). 보고서의 r1 서술 정정도 확인했다.
- F2 [경미] 해결. 지시서·Tree·ChangeBase 오류가 모두 `[inputs]`로 나오고 toolchain 단계에 들어가지 않는다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- r2의 라이선스 처리는 **gate를 거칠 때만** 성립한다. 같은 `deny.toml`로 `cargo deny`를 직접 돌리면 r1의 제외(외부 `publish = false` 패키지가 빠짐)가 그대로 일어난다. 보고서와 deny.toml 주석이 이 경계를 밝혔다. 공식 검증 경로는 gate 하나이므로 결함으로 세지 않았다.
- 출처 검사의 실제 동작: 루트 워크스페이스에는 아직 외부 의존이 없다. 출처 검사는 gpui 사본(위)에서 r2 정책으로 `source-not-allowed` 16건이 나오는 것만 봤다. 그 16건은 Windows 그래프 밖 git 출처다. 검사 범위(Windows 한정 여부)는 dependencies.md 5장이 적은 대로 사용자 결정 대기다.
- r1 리뷰에서 관찰로 적은 것은 이번 회차 범위 밖이다(수정 전달의 보류 항목): 이유 없는 `#[allow]`, `clippy.toml`·`rustfmt.toml`의 보호 경로 여부, gpui 계열 같은 커밋 검사.
- 개발자의 `tools\test-gate.ps1`(16건)은 review worktree에서 실행하지 않았다. 같은 성질은 위 경우들로 따로 확인했다.
- main 경로의 gate 사본으로 실행하는 형식은 병합 전이라 그대로 해 보지 못했다. 다른 위치(한글·공백 폴더)의 사본과 다른 cwd로 확인했다.
- dev-a worktree의 상태(T001 커밋 밖, 참고): 수정 전달의 요구대로 보고서는 T003 로컬 자료를 dev-a의 `target\T003-local-artifacts\`로 옮겼다고 적었다. 사용자 Codex 설치의 확인 결과는 다음과 같다(읽기만 함).
  - 그 폴더의 `codex-install-after.json` 11개 항목과 현재 설치 파일을 대조했다. 11개 모두 길이, SHA-256, 수정 시각이 일치한다.
  - 다만 보고서가 "그대로 있다"고 한 junction(`…\downloads\codex\package\node_modules\@openai\codex`)은 이 리뷰 시점(22:3x)에 없었다. `@openai` 폴더가 비어 있다. 보고 뒤에 누군가 치운 것으로 보이며, 누가 언제 치웠는지는 확인하지 않았다.

## gate 출력

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
> git merge-base --is-ancestor e837931fd927a175d2c7202d7269a06e968946de HEAD
> git merge-base --is-ancestor d020b95df45601a55b54e936be6dc38a6ee49aab HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T001-workspace-gate\brief.md; change-base=d020b95df45601a55b54e936be6dc38a6ee49aab
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Checking hbs_catalog v0.1.0 (D:\hbstudio-wt\review\crates\hbs_catalog)
    Checking hbs_rpc v0.1.0 (D:\hbstudio-wt\review\crates\hbs_rpc)
    Checking hbs_doc v0.1.0 (D:\hbstudio-wt\review\crates\hbs_doc)
    Checking hbs_agent v0.1.0 (D:\hbstudio-wt\review\crates\hbs_agent)
    Checking hbs_hilbench v0.1.0 (D:\hbstudio-wt\review\crates\hbs_hilbench)
    Checking hbs_plan v0.1.0 (D:\hbstudio-wt\review\crates\hbs_plan)
    Checking hbs_debug v0.1.0 (D:\hbstudio-wt\review\crates\hbs_debug)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.05s
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review\target
   Compiling hbs_rpc v0.1.0 (D:\hbstudio-wt\review\crates\hbs_rpc)
   Compiling hbs_catalog v0.1.0 (D:\hbstudio-wt\review\crates\hbs_catalog)
   Compiling hbs_doc v0.1.0 (D:\hbstudio-wt\review\crates\hbs_doc)
   Compiling hbs_hilbench v0.1.0 (D:\hbstudio-wt\review\crates\hbs_hilbench)
   Compiling hbs_agent v0.1.0 (D:\hbstudio-wt\review\crates\hbs_agent)
   Compiling hbs_plan v0.1.0 (D:\hbstudio-wt\review\crates\hbs_plan)
   Compiling hbs_debug v0.1.0 (D:\hbstudio-wt\review\crates\hbs_debug)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.85s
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
[gate] Licenses: 0 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review\Cargo.toml --metadata-path D:\hbstudio-wt\review\target\gate-dependencies-945d3e446be74207bcbd4562dbe1d564.json --workspace --all-features --locked --config D:\hbstudio-wt\review\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 21 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```
