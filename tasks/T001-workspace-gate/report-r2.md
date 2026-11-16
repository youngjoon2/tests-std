# T001 r2 보고
- Instruction-Rev: 2
- task: T001-workspace-gate | round: 2 | status: done
- branch: task/T001-workspace-gate | commit: 714efd9f7965ec14740fd167f029c46e16849690 | gate: PASS

## 변경 요약

- F1 해결: Cargo가 알려 준 정확한 workspace package ID를 기준으로 외부 의존을 구분한다. cargo-deny에 전달하는 metadata 사본에서 외부 패키지의 `publish` 제한만 해제하여 `publish = false`인 외부 의존도 라이선스를 검사한다. 제품 workspace의 라이선스를 임의로 정하거나 외부 의존을 이름으로 예외 처리하지 않는다.
- F2 해결: Brief 해석, Tree 확인, 비교 기준 커밋 검증을 `inputs` 단계로 분리했다. 정상 툴체인을 입력 오류로 잘못 보고하지 않는다.
- 변경 파일은 `deny.toml`, `tools/gate.ps1`, `tools/test-gate.ps1` 세 개다. 기존 9개에 회귀 시험 7개를 추가했고 16개 모두 통과했다.
- r1 커밋 `2ead586b308f7e817835ffc2bca3c33e8c28d18b`을 그대로 부모로 두는 새 커밋이다. rebase나 기존 커밋 수정은 하지 않았다.

**r1 보고 정정:** "외부 path 의존은 제외하지 않는다. GPL 시험으로 이 구분을 확인했다"는 서술은 잘못됐다. r1 fixture에는 `publish` 필드가 없어 비공개 외부 패키지를 검증하지 못했다. cargo-deny 0.20.2의 `licenses.private.ignore`는 workspace 소속을 검사하지 않고 외부 `publish = false` 패키지도 제외한다. 이번에는 해당 조건을 명시한 GPL/무라이선스/MIT/전이 의존 fixture로 거부와 허용을 확인했다. r1 보고 파일은 변경하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1. 정상 환경에서 gate 통과 | Windows PowerShell 5.1에서 `ops/env.ps1`로 Rust 1.98.1 MSVC를 확인. `baseline` exit 0. 별도 위치의 동일 gate·정책 사본으로 `-Tree`를 지정한 실행도 exit 0. |
| 2. GNU 호스트 차단 | `gnu-host`가 빌드 전 `FAIL [toolchain]`, exit 1. format 단계 진입도 없음을 시험에서 확인. |
| 3. 금지 변경 차단 | 기존 `outside-path`, `protected-path`, `pure-external`, `forbidden-license`, `production-unwrap`, `crlf-source`가 해당 단계에서 exit 1. |
| 3 / F1. 비공개 외부 라이선스 검사 | `private-forbidden-license`에서 리뷰의 `probe_ext` GPL + `publish=false`를 dependencies 단계에서 거부. `private-unlicensed`, `private-transitive-license`도 거부하고 `private-allowed-license`의 MIT는 통과. |
| 4 / F2. 정확한 단계·종료 코드 | Brief 누락, 보호 경로 절 비움, 잘못된 Tree가 모두 `FAIL [inputs]`, exit 1. toolchain 단계에 진입하지 않음을 확인. 정상 입력과 GNU 오류도 따로 검증. |
| 5. 모듈 방향 | 기존 7개 모듈과 매니페스트 변경 없음. metadata 구조 검사에서 `R1 and dependency directions PASS`. |
| 6. 사용법·명령·출력 | 아래 단계 표와 실제 출력. 전체 로그는 worktree의 `target/gate-tests/`에 있다. |

16개는 gate 자체에 금지 변경을 주입하는 회귀 시험 수다. 제품 모듈은 기존 빈 뼈대이며 baseline의 Rust 단위·문서 테스트 수는 여전히 0이다. 시험 뒤 원래 매니페스트, Cargo.lock, 소스, ops 파일의 바이트가 복구되었고 `git diff --exit-code -- Cargo.toml Cargo.lock crates ops`와 `git diff --check`도 통과했다. 임시 `gate-dependencies-*.json`은 성공·실패 후 남지 않았다.

사용법은 r1과 같은 인자를 유지한다. 이 회차에서 실행한 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\test-gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T001-workspace-gate\brief.md
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T001-workspace-gate\brief.md
```

다른 위치의 스크립트로 검사할 때는 `-Tree D:\hbstudio-wt\dev-a`를 전달한다. 이번에는 현재 gate와 deny.toml을 `target/r2-trusted-policy/`에 복사하여 SHA-256 동일성을 확인하고, 작업 디렉터리도 `target/`로 바꾸어 실행했다. `-Tree`의 Cargo.toml·target을 사용하면서 정책은 스크립트 사본 쪽 deny.toml을 사용하는 것을 로그에서 확인했다. 다른 worktree를 생성하거나 main 파일을 쓰지는 않았다.

| 단계 | 실제 명령 / 검사 |
|---|---|
| inputs | Brief·Tree 경로 확인, `git -C <Tree> rev-parse --show-toplevel`, Brief의 두 허용 경로 절 해석, `git merge-base --is-ancestor <ChangeBase> HEAD` |
| toolchain | `rustc -vV`; release 1.98.1 및 host x86_64-pc-windows-msvc 확인 |
| format | `git ls-files -z --cached --others --exclude-standard`로 소스 LF와 PowerShell ASCII 검사; `cargo fmt --all -- --check` |
| clippy | `cargo clippy --workspace --all-targets --all-features --locked --target-dir <Tree>/target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo` |
| tests | `cargo test --workspace --all-features --locked --target-dir <Tree>/target` |
| dependencies | `cargo metadata --format-version 1 --all-features --locked`; 구조·예외 파일 검사; 외부 publish 제한을 해제한 metadata로 `cargo deny --manifest-path <Tree>/Cargo.toml --metadata-path <임시 파일> --workspace --all-features --locked --config <스크립트 루트>/deny.toml check licenses sources` |
| paths | 기준 커밋 이후 커밋·index·작업 트리 diff 및 untracked 경로를 Brief 허용 목록과 대조 |

## 설계 결정과 이유

`ignore = false`만으로 바꾸면 외부 GPL뿐 아니라 라이선스가 아직 정해지지 않은 제품 모듈 7개도 unlicensed로 실패한다. 제품 라이선스를 이 작업에서 지정할 근거는 없으므로, 실제 unpublished workspace만 기존 예외로 남기고 외부 의존은 모두 검사한다.

Cargo metadata의 `workspace_members`에 package ID가 정확히 포함되는지 대소문자를 구분하여 비교한다. 이름, 디렉터리, 출처 종류, direct/transitive 여부로 예외를 추정하지 않는다. 모든 외부 package의 `publish`를 검사 입력에서만 null로 만들고 SPDX 값, 출처, 의존 그래프는 그대로 전달한다. 실제 manifest·lock은 바꾸지 않으며 게시 작업도 하지 않는다. 따라서 외부 package를 그래프에서 제외하여 전이 의존까지 빠뜨리는 방식도 사용하지 않는다.

metadata 임시 파일은 검사 대상의 target 안에 고유 이름으로 만들고 finally에서 해당 파일만 제거한다. 별도 설정 변수나 환경 변수, fallback은 추가하지 않았다. PowerShell 파일은 ASCII/LF다.

`deny.toml`의 `ignore = true`는 이 gate의 metadata 처리와 함께 쓰는 정책이다. **deny.toml만 넘기는 독립적인 `cargo deny` 실행에는 workspace 한정 보장이 없다.** 이 사용 경계를 정책 주석에도 명시했다. 프로젝트의 공식 검증 진입점은 gate 하나이며, 이번 회귀 시험은 그 진입점을 검증한다.

F2는 입력을 모두 검증한 뒤 toolchain 단계를 시작하도록 순서를 바꿨다. Cargo 빌드·검사는 여전히 툴체인 검증 뒤에만 시작한다.

T003 로컬 자료는 브랜치 전환 전에 같은 worktree 안의 `target/T003-local-artifacts/`로 옮겼다. `downloads/`, `runs/`, `local-*.json`을 보존했고 `.gitignore`나 gate에 T003 전용 예외를 추가하지 않았다. 이동 전 각 절대 경로가 worktree 안인지 검사하고 PowerShell의 LiteralPath 이동을 사용했다. 재귀 삭제는 하지 않았다.

Codex junction은 `target/T003-local-artifacts/downloads/codex/package/node_modules/@openai/codex`에 그대로 있으며 대상도 기존 사용자 설치와 같다. 이동 전후 대상 설치 전체의 상대 파일 경로, 길이, 수정 시각 ticks, SHA-256을 수집하여 비교했다. **11개 파일, 합계 482,139,541바이트의 모든 항목이 일치**했다. 비교 기록은 같은 보관 디렉터리의 `codex-install-before.json`, `codex-install-after.json`이다. 사용자 설치는 변경하지 않았다. T003 브랜치도 `924e9fd59606e5262ce4828a45af9b21dc45dc2f` 그대로다.

## gate 출력

baseline 마지막 부분, gate exit 0:

```text
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 0 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-009166b0b7d64e60b7feef6211e63616.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 21 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

F1 재현: 리뷰와 같은 package 이름·버전·edition·GPL·publish=false·빈 workspace 및 경로/루트 exclude/직접 의존 구성을 사용했다. Rust 항목은 없으며 src/lib.rs에는 rustfmt 검사를 통과하는 주석 한 줄만 있다. 처음 0바이트 소스를 사용했을 때는 format 단계에서 먼저 실패하여 이 fixture만 조정하고 전체 시험을 다시 실행했다. 최종 `private-forbidden-license.log`, gate exit 1:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 1 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-6ec610a75787459997cbcac746fd1642.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
error[rejected]: failed to satisfy license requirements
  ┌─ D:\hbstudio-wt\dev-a\target\review-probe\ext\Cargo.toml:5:12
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
  ├ probe_ext v0.0.0
    └── hbs_rpc v0.1.0
        ├── hbs_agent v0.1.0
        └── hbs_hilbench v0.1.0

licenses FAILED, sources ok
[gate] FAIL [dependencies]: cargo failed (exit 4)
```

무라이선스 비공개 의존의 실패 부분:

```text
error[unlicensed]: probe_ext = 0.0.0 is unlicensed
 ├ probe_ext v0.0.0 (*)

licenses FAILED, sources ok
[gate] FAIL [dependencies]: cargo failed (exit 4)
```

F2, 각각 gate exit 1:

```text
[gate] START inputs
[gate] FAIL [inputs]: Brief section '이번에 허용하는 보호 경로' has no entries; use an explicit none entry.
```

```text
[gate] START inputs
[gate] FAIL [inputs]: -Tree must be the repository root of the checked-out tree.
```

기존 회귀 시험 실패 메시지 발췌(각 로그에서 해당 줄만 발췌; 모두 gate exit 1):

```text
[gate] FAIL [toolchain]: Wrong toolchain: release=1.98.1, host=x86_64-pc-windows-gnu; required Rust 1.98.1 / x86_64-pc-windows-msvc. No build started.
[gate] FAIL [paths]: Outside allowed paths: gate-outside-probe.txt
[gate] FAIL [paths]: Outside allowed paths: ops/env.ps1
Protected path not authorized by brief: ops/env.ps1
[gate] FAIL [dependencies]: R1: pure module hbs_doc has an external normal dependency: probe_ext (path+file:///D:/hbstudio-wt/dev-a/target/review-probe/ext#probe_ext@0.0.0)
error: used `unwrap()` on an `Option` value
[gate] FAIL [clippy]: cargo failed (exit 101)
[gate] FAIL [format]: LF required; CR byte found in source: crates/hbs_doc/src/lib.rs
```

별도 gate·정책 사본 실행의 마지막 부분, exit 0:

```text
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-f6dd98b253b047abb44f69fbd933e566.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\target\r2-trusted-policy\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 21 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

회귀 시험 전체 최종 요약, 스크립트 exit 0:

```text
[test-gate] PASS missing-brief (exit=1)
[test-gate] PASS invalid-tree (exit=1)
[test-gate] PASS empty-protected-section (exit=1)
[test-gate] PASS gnu-host (exit=1)
[test-gate] PASS outside-path (exit=1)
[test-gate] PASS protected-path (exit=1)
[test-gate] PASS pure-external (exit=1)
[test-gate] PASS forbidden-license (exit=1)
[test-gate] PASS private-forbidden-license (exit=1)
[test-gate] PASS private-unlicensed (exit=1)
[test-gate] PASS private-allowed-license (exit=0)
[test-gate] PASS private-transitive-license (exit=1)
[test-gate] PASS production-unwrap (exit=1)
[test-gate] PASS crlf-source (exit=1)
[test-gate] PASS test-unwrap (exit=0)
[test-gate] PASS baseline (exit=0)
[test-gate] PASS all 16 cases; original source and lock bytes restored
```

## 접점

없음. gate 호출 인자는 그대로다. 상대 트랙용 접점이나 fixture는 추가하지 않았다.

## 지시서와 다른 점, 남은 것

F1/F2 모두 해결했다. 제품 범위 변경은 없다. F1 fixture의 Rust 항목 없는 파일을 주석 한 줄로 표현한 차이는 위에 적었다.

수정 전달에서 보류한 allow lint, clippy.toml/rustfmt.toml 보호 경로, gpui revision 일치 검사, 실제 git 출처 패키지 시험은 수행하지 않았다. 외부 출처 종류에 따른 추가 예외는 만들지 않았으나 실제 git 출처에 대한 회귀 검증을 했다고 주장하지 않는다. 그 확인은 지정된 후속 범위다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

외부 크레이트 추가와 Cargo.lock의 영구 변경 없음. 외부 코드 복사 없음. fixture는 직접 작성한 가짜 package이며 테스트 때만 생성·제거한다.

설계 참고: cargo-deny의 [license 설정 문서](https://embarkstudios.github.io/cargo-deny/checks/licenses/cfg.html), [metadata 입력 CLI 문서](https://embarkstudios.github.io/cargo-deny/cli/common.html), 설치된 cargo-deny 0.20.2의 `src/licenses.rs` 구현을 확인했다. 문서상의 workspace 표현만으로 예외 범위를 단정하지 않고 설치 버전의 구현 및 실행 결과로 확인했다. 라이브러리의 소스를 제품 코드에 옮기지 않았다.

## "연동 미검증"으로 둔 가정

없음. hilbench와 무관하며 실행 파일·장비 탐색 및 실행을 하지 않았다.

## 매니저에게 요청

없음. F1/F2에 대한 이견 없음. T003 로컬 자료를 다시 사용할 경우 보관 위치는 `D:\hbstudio-wt\dev-a\target\T003-local-artifacts`다.

## 사용자 지시

> [dev-a] T001 r2: D:\hbstudio-wt\coord\tasks\T001-workspace-gate\fix-r2.md를 읽고 수행
