# T042 r1 리뷰
- task: T042-gate-knowledge-row | round: 1 | reviewed_commit: 558395eb2c395e33b7d34904407a3bee406f3b91
- main_at_review: bc48658bf44c19930ee828526119e9523f7b4e7f | merge_tree: aaba96ebf543e6ab427fefe9ea1f447c21a75e18
- gate_on_merge: PASS(main 사본과 후보 사본 모두) | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

gate와 회귀 스크립트를 고치는 작업이라 gate 변경의 절차로 봤다. main의 사본으로 검사하고, 후보 커밋의 사본을 읽은 뒤 그것으로도 돌렸다(`reviewer.md` 3절).

## 수행한 검증

### 시험 병합과 gate

- 시험 병합은 매니저가 알린 main 위에서 했다. 처음에는 e03d6a8 위에서 했다(트리 cc0c76df). 그 사이 main이 bc48658(T041 병합)로 움직여 그 위에서 다시 했다. 판정은 bc48658 위의 것이다.
- bc48658에 detached로 서서 558395e를 `--no-ff`로 병합했다. 충돌은 없고 트리는 aaba96ebf543e6ab427fefe9ea1f447c21a75e18이다. 바뀐 경로는 `tools/gate.ps1`(+5 −2)과 `tools/test-gate.ps1`(+48 −13) 둘이다.
- 기준 960a456 이후 main은 `tools/`와 `deny.toml`을 바꾸지 않았다. 그래서 main 사본은 지시서 기준의 gate와 같다.
- gate는 PowerShell 도구에서 직접 돌렸다. 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T042-gate-knowledge-row\brief.md -ChangeBase bc48658bf44c19930ee828526119e9523f7b4e7f`다.

| 사본 | 시간 | 결과 |
|---|---|---|
| main(`D:\hbstudio\tools\gate.ps1`, 정책 `D:\hbstudio\deny.toml`) | 10:12:47~10:14:29 | PASS. 시험 결과 줄 65개 모두 ok. 구조 검사 9개 모듈, 바뀐 경로 2개 |
| 후보(`D:\hbstudio-wt\review\tools\gate.ps1`, 정책은 같은 트리의 `deny.toml`) | 10:14:29~10:15:58 | PASS. 위와 같다 |

- e03d6a8 위의 첫 gate(main 사본, 10:07:25~10:08:17)는 tests 단계에서 실패했다. T042와 무관한 `hbs_hilbench`의 시험 하나에서 작업자 프로세스가 0xC0000409로 끝났다. 같은 트리로 다시 돌린 것(10:08:54~10:10:34)과 후보 사본(10:10:58~10:12:19)은 PASS였다(관찰 1).

### 문서에서 먼저 센 기대(구조 검사)

overview 5장의 그림, 보충, 개발 전용 규칙과 지시서 결정 1에서, 구현을 읽기 전에 사례별 기대를 적었다.
- 지식 통로는 IO 계층이고 순수 넷과 `hbs_rpc`에만 의존한다.
- `hbs_agent`와 `hbs_project`는 지식 통로에 의존할 수 있다.
- 같은 IO 줄의 `hbs_rpc`와 `hbs_hilbench`, 그리고 순수 계층은 지식 통로를 향할 수 없다.
- 의존 방향 검사는 의존 종류(일반, dev, build)를 가리지 않는다. gate의 지금 코드가 그렇다.
- R2와 개발 전용 규칙은 그대로다.

### 구조 검사 탐침 20개(질문 2)

- 개발자의 12개 사례를 포함하고 여덟을 더했다: 순수 셋, dev·build 의존, gpui 이름, 바뀌지 않은 두 줄.
- 방법: 후보 사본 `tools\gate.ps1`의 `Check-Architecture`를 PowerShell AST로 그대로 뽑아, 시험 병합 트리의 실제 `cargo metadata --offline`에 넣었다.
- 임시 패키지는 `target\zz-t042\knowledge`(lib와 bin, 이름 `hbs_knowledge_mcp`)와 `target\zz-t042\gpui_zz`(워크스페이스 밖의 path 크레이트. 이름이 `^gpui`에 걸린다)다.
- 사례마다 루트 `Cargo.toml`, `Cargo.lock`, 크레이트 매니페스트 아홉을 원래 바이트로 되돌렸다. 끝에 11개 입력이 모두 같음을 확인했고 임시 폴더를 지웠다.
- 실제 `hbs_project`(T038 병합분)를 썼다.

| 사례 | 기대 | 결과 |
|---|---|---|
| A1 지식 통로 → 순수 넷 + `hbs_rpc` | 통과 | 통과(10개 모듈) |
| A2 A1 + 외부 `serde_json =1.0.154` | 통과 | 통과 |
| A3 `hbs_agent` → 지식 통로 | 통과 | 통과 |
| A4 `hbs_project` → 지식 통로 | 통과 | 통과 |
| R1~R3 지식 통로 → `hbs_hilbench` / `hbs_agent` / `hbs_project` | 의존 방향 | 각각 "Dependency direction: hbs_knowledge_mcp -> … is not allowed" |
| R4~R7 `hbs_doc` / `hbs_catalog` / `hbs_plan` / `hbs_debug` → 지식 통로 | 의존 방향 | 각각 의존 방향 |
| R8 `hbs_rpc` → 지식 통로, R9 `hbs_hilbench` → 지식 통로 | 의존 방향 | 각각 의존 방향 |
| R10 지식 통로 → 대역 | 개발 전용 규칙 3 | "Dev-only rule 3: … forbidden for every dependency kind" |
| R11 대역의 dev 의존 → 지식 통로 | 개발 전용 규칙 2 | "Dev-only rule 2: … not an allowed workspace dev dependency" |
| R12 지식 통로의 dev 의존 → `hbs_hilbench` | 의존 방향 | 의존 방향 |
| R13 지식 통로의 build 의존 → `hbs_agent` | 의존 방향 | 의존 방향 |
| R14 지식 통로 → `gpui_zz` | R2 | "R2: hbs_knowledge_mcp cannot depend on gpui_zz" |
| U1 `hbs_agent` → `hbs_hilbench`(바뀌지 않은 줄) | 의존 방향 | 의존 방향 |
| U2 `hbs_project` → `gpui_zz`(바뀌지 않은 R2) | R2 | R2 |

- 20개 모두 기대와 같다. 개발자의 12개 결과와도 같다.
- main 사본의 `Check-Architecture`에 A1을 넣으면 "Unclassified workspace module 'hbs_knowledge_mcp'"다. 이 행이 T043보다 먼저 main에 있어야 한다는 지시서의 전제가 그대로 보인다.

**gate 전체로 돌린 셋**(후보 사본, 같은 임시 변경. `--locked`가 통하도록 lock은 `cargo metadata --offline`으로 먼저 맞췄다)

| 사례 | 결과 |
|---|---|
| R1 지식 통로 → `hbs_hilbench` | `[gate] FAIL [dependencies]: Dependency direction: hbs_knowledge_mcp -> hbs_hilbench is not allowed (overview section 5).` 함수만 돌린 것과 단계·이유가 같다 |
| R11 대역의 dev 의존 → 지식 통로 | `[gate] FAIL [dependencies]: Dev-only rule 2: hbs_hilbench_double -> hbs_knowledge_mcp is not an allowed workspace dev dependency.` 같다 |
| A3 `hbs_agent` → 지식 통로 | 첫 실행은 tests 단계에서 실패했다(관찰 1). 다시 돌리면 시험이 모두 통과하고 `[gate] Architecture: 10 workspace modules; R1 and dependency directions PASS`가 나온다. 그 뒤 임시 변경 셋(`Cargo.toml`, `Cargo.lock`, `crates/hbs_agent/Cargo.toml`) 때문에 paths 단계에서 실패한다. 기대대로다 |

### 회귀 스크립트(`tools\test-gate.ps1`. 질문 1·3)

- 이 스크립트는 gate를 `-ChangeBase` 없이 불러 지시서의 기준(960a456)으로 경로를 센다. 그래서 시험 병합 트리에서는 끝까지 돌 수 없다(관찰 2). 그래서 T042 커밋 트리(detached 558395e)에서 그대로 돌렸다(PowerShell 직접, 09:48:50~10:05:49).
  - 16개 사례가 모두 기대한 결과다. 출력은 개발자 보고서의 목록과 줄마다 같다: 실패 기대 13개는 exit 1, 성공 기대 3개는 exit 0. 마지막 줄은 "PASS all 16 cases; original source and lock bytes restored"다.
  - 스크립트가 바꾸는 입력 여섯(루트 `Cargo.toml`, `Cargo.lock`, `hbs_doc`·`hbs_rpc`의 매니페스트, `hbs_doc/src/lib.rs`, `ops/env.ps1`)의 SHA-256이 실행 전과 같다. `git status --porcelain`은 비어 있다.
- **사례별 단계**(기록 파일에서 확인)
  - `pure-external`은 R1에서, `forbidden-license`·`private-forbidden-license`·`private-unlicensed`·`private-transitive-license`는 dependencies 단계의 cargo-deny에서 실패했다.
  - `production-unwrap`은 clippy, `crlf-source`는 format, `gnu-host`는 toolchain 단계다.
  - `outside-path`는 "Outside allowed paths: gate-outside-probe.txt"로 실패했다. `protected-path`는 "Outside allowed paths: ops/env.ps1"와 "Protected path not authorized by brief: ops/env.ps1" 두 줄로 실패했다.
  - 고치기 전에는 여덟째 사례의 준비에서 멈추던 것이 끝까지 돈다.
- **질문 1: 성공 사례의 임시 지시서가 paths 단계를 약하게 하지 않는다.**
  - 스크립트가 만든 임시 지시서를 원본과 diff했다. 두 경로 절에 그 사례가 바꾸는 경로만 더해져 있다.
    - `private-allowed-license`: `Cargo.toml`, `Cargo.lock`, `crates/hbs_rpc/Cargo.toml`
    - `test-unwrap`: `crates/hbs_doc/src/lib.rs`
  - 그 실행의 gate가 센 경로는 각각 5개와 3개다. 커밋된 tools 둘에 정확히 그 경로들을 더한 수다. 그 밖의 경로가 섞이면 여전히 paths에서 걸린다.
  - 임시 지시서는 성공 기대 사례만 만들 수 있다(`Only positive probes may authorize fixture paths.`로 막는다).
  - `outside-path`, `protected-path`, `baseline`은 원본 지시서(`D:\hbstudio-wt\coord\tasks\T042-gate-knowledge-row\brief.md`)를 썼다. 기록의 `Brief=` 줄로 확인했다.
  - gate의 경로 검사 코드는 바뀌지 않았다.
- **질문 3: 중간에 실패해도 원본 바이트가 돌아온다.**
  - 스크립트의 사본(조율 폴더나 worktree에 두지 않음)에 한 줄을 넣었다. `pure-external` 사례에서 루트 `Cargo.toml`과 `crates/hbs_doc/Cargo.toml`을 바꾼 직후 `throw`한다.
  - 그 사본을 시험 병합 트리에서 돌렸다(185초). 여섯 사례가 통과한 뒤 `[test-gate] FAIL: ZZ injected mid-case failure`로 끝났다(exit 1).
  - 여섯 입력의 SHA-256이 모두 실행 전과 같았다. `git status --porcelain`은 비어 있었다. `gate-outside-probe.txt`는 없었고, `target\review-probe` 아래 파일은 0개였다.
  - 사례마다 `finally`에서, 그리고 전체 `finally`에서 되돌리는 구조가 실제로 작동한다.
  - 프로세스가 강제로 끝나면 `finally`가 돌지 않는다. 이것은 스크립트의 한계로, 바뀐 것이 아니다.
- 스크립트가 남긴 빈 폴더(`target\review-probe`와 그 아래 `src` 넷)와 기록(`target\gate-tests`)은 지웠다. 스크립트는 설계대로 파일만 지운다.

### 질문 4: gate의 나머지가 그대로인가

그대로다. `git diff 960a456 558395e -- tools/gate.ps1`은 `Check-Architecture`의 표 안 한 군데뿐이다.
- `hbs_agent`의 허용 목록에 이름 하나를 더했다.
- 지식 통로의 행과 그 주석 두 줄을 넣었다.
- `hbs_project`의 허용 목록에 이름 하나를 더했다.

`$pure`, 다른 행, R1·R2 검사, 개발 전용 규칙 1~4, 다른 단계(inputs, toolchain, format, clippy, tests, 라이선스, paths)의 줄은 바뀌지 않았다. 탐침 U1·U2와 R10·R11·R14가 그것을 실행으로도 보인다.

### 그 밖

- 두 스크립트는 ASCII이고 LF다. gate의 format 단계가 통과했다.
- `test-gate.ps1`의 새 함수 둘을 읽었다.
  - `Add-ExternalDependency`: 정확히 `[dependencies]`인 표 머리 바로 뒤에 넣는다. 그 표가 둘이면 오류, 없으면 끝에 표를 만든다.
  - `New-FixtureBrief`: 두 경로 절을 각각 하나만 찾고, "없음" 줄을 지운 뒤 경로를 붙인다.
- `hbs_rpc` 매니페스트의 `[target.'cfg(windows)'.dependencies]`나 `[dev-dependencies]`는 `[dependencies]` 패턴에 걸리지 않는다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 지식 통로 통과 | 확인됨 | A1(lib·bin 패키지, 순수 넷과 `hbs_rpc`), A2(lock에 있는 `serde_json`) |
| 2 거절 일곱 | 확인됨 | R1~R3, R5(catalog), R8·R9, R10, R11. 더해 R4·R6·R7, R12·R13. 메시지가 어긴 규칙을 가리킨다. R1·R11은 gate 전체에서도 같다 |
| 3 쓰는 쪽 통과 | 확인됨 | A3, A4(실제 `hbs_project`) |
| 4 나머지 그대로 | 확인됨 | diff, U1·U2, 두 사본의 gate PASS |
| 5 회귀 스크립트 | 확인됨 | 16/16, 입력의 해시가 같음, status 비어 있음, 중간 실패에서도 복원됨. 고치기 전 멈춤은 T039 r1 리뷰에서 내가 기록했고 보고서에 한 줄로 있다 |
| 6 임시 변경과 dep_kinds | 확인됨 | 보고서에 매니페스트, 명령, 사례별 `dep_kinds`, 구조 검사 출력이 있다. 내 탐침도 같은 결과다 |
| 7 커밋된 파일 둘 | 확인됨 | `git diff --stat`이 두 파일 |
| 8 overview 5장과 같은 뜻 | 확인됨 | 그림의 `hbs_agent ─▶ hbs_knowledge_mcp, hbs_rpc`와 `hbs_knowledge_mcp ─▶ hbs_rpc`, 보충의 모델 계층 허용 목록과 지식 통로 문단(순수와 `hbs_rpc`에만, `hbs_hilbench`·`hbs_agent`·`hbs_project`에 의존하지 않음), `AGENTS.md` 4절 규칙 7과 gate의 표가 같다 |

## 결함

없음.

## 이전 결함의 상태

없음(1회차).

## 지시서의 문제

없음.

## 관찰(결함 아님)

1. **드문 시험 실패 둘(T042와 무관).**
   - (a) e03d6a8 위 첫 gate의 10:08:14: `hbs_hilbench`의 `inspect_tests::call_failures_preserve_original_mcp_results_and_never_resend`. T040 감독의 작업자 프로세스가 4.15초 만에 종료 코드 3221226505(0xC0000409)로 끝났다. Windows의 응용 프로그램 오류 기록에 같은 시각의 c0000409(오류 모듈 ucrtbase.dll, 오프셋 0xa527e)가 있다.
   - (b) A3 첫 gate 전체 실행의 10:17쯤: tests 단계에서 실패했다. 그 시각의 응용 프로그램 오류 기록은 없다. 실패한 시험의 이름은 그 실행의 기록을 걸러 버려서 남지 않았다.
   - 두 경우 모두 다시 돌리면 통과했다. 시험 지원 코드가 남긴 실패 사례 폴더 둘을 지우지 않고 두었다(review worktree 기준):
     - `target\inspect-tests\case-42252-2-1794877692538777700`(10:08:14)
     - `target\inspect-tests\case-38536-6-1794878232500248800`(10:17:12. 안에 `worker-entered`와 `peer-…\received.jsonl`)
   - 같은 폴더에 숫자 이름의 폴더 1500개쯤이 07:00~09:59에 남아 있다. 이 review worktree의 이전 리뷰와 이번 회귀 실행(T040 이전 코드인 960a456 기준 트리)에서 생긴 것으로 보인다. 지우지 않았다.
   - 조사는 매니저가 reviewer-hbstudio-2에게 맡겼다.
2. **회귀 스크립트는 시험 병합 트리에서 끝까지 돌 수 없다.** gate를 `-ChangeBase` 없이 부르므로 지시서의 기준 뒤에 main이 움직이면, 성공 기대 사례와 `baseline`이 paths 단계에서 실패한다. 리뷰어는 작업 커밋의 트리에서 돌려야 한다. 이번에도 그렇게 했다. T042 전부터 그랬고 지시서가 요구한 것도 아니다.
3. **dev-b의 `target\T042`.** 개발자의 검증 스크립트와 기록, 그리고 빈 `knowledge\src`, `project\src` 폴더가 남아 있다. 보고서대로 임시 패키지의 매니페스트와 소스는 없다. 커밋하지 않는 생성물의 자리(`AGENTS.md` 5절)라 규칙 위반은 아니다.

## 확인하지 못한 것과 이유

- 관찰 1의 두 실패의 원인. 이 리뷰의 범위가 아니다. 조사는 reviewer-hbstudio-2가 맡는다.
- 관찰 1(b)에서 실패한 시험의 이름.
- 오프라인으로 만들 수 없는 경우: 실제 gpui 패키지로 R2를 보는 것. 이름이 `^gpui`에 걸리는 path 크레이트로 대신했다. gpui를 넣는 작업에서 R2가 바뀐다.
- 백업 권한이 켜진 맥락의 실행: 이 작업은 파일 IO 코드를 바꾸지 않으므로 하지 않았다.
- 실제 hilbench가 필요한 것: 없음.

## gate 출력

시험 병합 트리 aaba96eb에서 PowerShell 도구로 직접 돌렸다. 시험 줄은 줄였다(두 실행 모두 시험 결과 줄 65개 모두 ok, FAILED 0).

main 사본(10:12:47~10:14:29):

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
> git merge-base --is-ancestor 960a4566dfd43ad7cdc6278a8d52fc1c4edeaccd HEAD
> git merge-base --is-ancestor bc48658bf44c19930ee828526119e9523f7b4e7f HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T042-gate-knowledge-row\brief.md; change-base=bc48658bf44c19930ee828526119e9523f7b4e7f
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review\target
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review\Cargo.toml --metadata-path D:\hbstudio-wt\review\target\gate-dependencies-a27f92c020334cffbd5ec16c1e33e2f3.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

후보 사본(10:14:29~10:15:58). 위와 다른 줄만 적는다:

```text
> cargo deny --manifest-path D:\hbstudio-wt\review\Cargo.toml --metadata-path D:\hbstudio-wt\review\target\gate-dependencies-2068e4b8e7c84d349d81dd65e12b5011.json --workspace --all-features --locked --config D:\hbstudio-wt\review\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
