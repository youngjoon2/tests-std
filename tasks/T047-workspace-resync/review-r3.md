# T047 r3 리뷰
- task: T047-workspace-resync | round: 3 | reviewed_commit: d2bcb98ac07bfe5ac0fa3a42b4415e48c2692894
- main_at_review: 24a91c933a45c0d0bda9f70a9f7bd192c13d132e | merge_tree: 18f6134239036af0151b30de23aaf196394f64da
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

기준은 수정 전달 `fix-r3.md`(F1, 매니저 결정 1, 수용 기준 21·22)다. r2 리뷰가 확인한 나머지(질문 1~7, 두 실행 맥락, 변이 V1~V10의 다른 것)는 r2에서 r3로 바뀐 것이 없어 다시 하지 않았다(매니저 요청).

## 수행한 검증

### 시험 병합과 gate

- main 24a91c9에 detached로 서서 d2bcb98을 `--no-ff`로 시험 병합했다. 충돌은 없고 트리는 18f6134239036af0151b30de23aaf196394f64da다.
- main의 gate 사본으로 PowerShell 도구에서 직접 돌렸다(11:40:04~11:41:44, PASS).
  - 시험 결과 줄 68개 모두 ok, FAILED 0, 합계 501 passed.
  - `workspace_resync`는 2개다(새 시험 포함).
- 판정 직전에 main이 24a91c9 그대로인 것을 확인했다.

### r2에서 r3로 바뀐 것

`git diff d738b9c d2bcb98`은 세 파일이다. 제품 코드(`resync.rs`, `workspace.rs`, `windows.rs`)는 바뀌지 않았다.
- `tests/workspace_resync.rs`: 새 시험 `occupied_agent_file_is_not_retired_on_the_next_turn`(공개 표면만 씀).
- `src/filesystem/resync_tests.rs`: `symlink_file` 다섯 곳을 `file_symlink_fixture` 하나로 모았다. 실패하면 권한 전제, 링크와 대상 경로, OS 오류를 담아 panic한다. 건너뛰는 길이 없다.
- `docs/interfaces/hbs_agent.md` 9절 끝: symlink 시험의 실행 전제 한 문단.

### 새 시험의 뜻(수용 기준 21, 결정 10)

순서: 빈 `prepare` → `agent.csv`에 에이전트 바이트(`fake agent content\r\n# preserved`) → 그 이름의 문서로 `resync`. 이것이 r2 리뷰가 적은 재현과 같다.
- 첫 `resync`
  - 문서 결과가 하나이고 `Occupied`다.
  - 파일 바이트가 그대로다.
- 다음 턴 `resync(vec![])`
  - `documents`와 `retired`가 모두 비어 있다.
  - 파일 바이트가 그대로다.
- 그 뒤 `cleanup`이 루트를 지운다.

결정 10의 "그 파일을 지우거나 바꾸지 않는다"를 두 턴에 걸쳐 단정한다. 소유 이력의 내부 모양이 아니라 공개 결과(`retired`가 빔)와 디스크 바이트를 보므로, 이력 구현이 바뀌어도 이 계약을 지킨다. 수용 기준 21의 문장과 같다.

### 변이

r2의 변이 스크립트로 하나씩 걸고 `cargo test --locked -j 4 --no-fail-fast -p hbs_agent`를 돌렸다. PowerShell 직접 실행이고, 끝마다 원래 바이트로 되돌렸다. 변이가 남긴 `target\t047-*` 시험 폴더는 링크를 따라가지 않고 지웠다. 끝난 뒤 `git status --porcelain`은 비어 있다.

| # | 변이 | 결과 |
|---|---|---|
| V8 | Occupied로 거절한 이름도 소유 이력에 넣음(`if replace \|\| created` → `if true`) | **잡힘**: `occupied_agent_file_is_not_retired_on_the_next_turn` 하나가 실패. r2에서는 살아남았다 |
| V11 | 시험의 symlink 만들기를 OS 오류 1314(권한 없음)로 바꿈 | 잡힘(5개): symlink를 쓰는 시험 다섯이 모두 준비 단계에서 실패. 건너뛴 시험 없음 |

V11의 실패 메시지(한 시험의 것. 경로는 review worktree의 시험 폴더):

```text
file symlink fixture setup failed: Windows symlink creation requires permission (Developer Mode, SeCreateSymbolicLinkPrivilege, or administrator context); \\?\D:\hbstudio-wt\review\target\t047-18180-10\a\b\작업 공간 😀\link -> \\?\D:\hbstudio-wt\review\target\t047-18180-10\other\sentinel; OS error: Os { code: 1314, kind: Uncategorized, message: "클라이언트가 필요한 권한을 가지고 있지 않습니다." }
```

원인(권한이 필요하다는 것), 어느 링크인지, OS 오류의 번호와 원문이 보인다. 수용 기준 22의 "시험의 실패 메시지가 그 원인을 보인다"와 같다.
- V11은 오류를 넣은 변이이고, 실제로 권한이 없는 토큰에서 symlink를 만들어 본 것은 아니다(개발자도 같다고 적었다).

### 설명 문서(수용 기준 22, 결정 1)

9절 끝 문단이 다음을 적는다.
- 파일 symlink를 실제로 만든다는 것, 그리고 그 근거(결정 9, 수용 기준 7·10)
- Rust `symlink_file`의 권한 제약(공식 문서 링크)과 필요한 맥락(개발자 모드, `SeCreateSymbolicLinkPrivilege`, 관리자 실행)
- 만들 수 없으면 건너뛰지 않고 준비 단계에서 실패한다는 것과 메시지의 내용
- 시험이 권한이나 시스템 설정을 바꾸지 않는다는 것

보고서도 같은 전제를 적었다. 결정 1의 "설명 문서의 시험 절과 보고서"와 같다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 21 V8에서 실패하는 두 턴 시험 | 확인됨 | 위 V8. 다음 턴의 `retired`가 빔과 파일 바이트를 단정 |
| 22 symlink의 전제와 실패 메시지 | 확인됨 | 위 V11, 9절 끝 문단, 보고서 |
| 1~20 | 확인됨(r2) | r2에서 r3로 제품 코드와 기존 시험의 기대값이 바뀌지 않았다. r2 리뷰의 대조 그대로다 |

## 결함

없음.

## 이전 결함의 상태

| 결함 | 상태 | 근거 |
|---|---|---|
| r2 F1 [주요] Occupied 이름의 다음 턴 보존을 지키는 시험이 없음 | 해결 | 새 시험이 V8에서 실패한다 |

r2의 관찰 1(V5가 살아남는다)은 `fix-r3.md`가 이번에 요구하지 않았다. 그대로다(새 시험은 V5와 무관하다). 관찰 2는 결정 1로 정해졌고 위와 같이 반영됐다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- 실제로 symlink 권한이 없는 토큰에서의 시험: 이 PC의 세션은 모두 관리자이고, 제한 토큰 프로세스를 창 없이 띄우는 길을 쓰지 않았다. V11의 오류 주입으로 메시지 경로만 보였다.
- 두 실행 맥락: r3는 시험만 바꾸었으므로 r2 리뷰의 확인(두 맥락에서 같은 결과)을 다시 하지 않았다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`), PowerShell 도구에서 직접, 11:40:04~11:41:44, 시험 병합 트리 18f61342. 시험 줄은 줄였다(시험 결과 줄 68개 모두 ok, 합계 501 passed, FAILED 0).

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
> git merge-base --is-ancestor e03d6a80b7154cdd617806c5e2c11f97115391e5 HEAD
> git merge-base --is-ancestor 24a91c933a45c0d0bda9f70a9f7bd192c13d132e HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T047-workspace-resync\brief.md; change-base=24a91c933a45c0d0bda9f70a9f7bd192c13d132e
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
     Running tests\workspace_resync.rs (target\debug\deps\workspace_resync-965c3d49b4218145.exe)

running 2 tests
test occupied_agent_file_is_not_retired_on_the_next_turn ... ok
test coordinator_fixture_keeps_one_root_and_collects_only_successful_current_baselines ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review\Cargo.toml --metadata-path D:\hbstudio-wt\review\target\gate-dependencies-50ef875c972a4b50a52c90c40ce357eb.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
