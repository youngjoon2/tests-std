# T051 r1 재게이트
- task: T051-project-files-followup | round: 1 | reviewed_commit: 027f2a91aa2170b149fddd2b9ceee7581c2041e5
- main_at_review: 0984fe2317a6c797ef30d590010f949f68964d5b | merge_tree: 49ad9a7d4e103ab3f8c183cb6882d54870a87eeb
- gate_on_merge: PASS | verdict: PASS (경미 1, review-r1.md 그대로)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
  - 리뷰는 reviewer-hbstudio-1이 했다(`review-r1.md`, main d9a1114 위 PASS, merge_tree 3f5f6a1e). 이 파일은 재게이트만이다.
  - 매니저 안내대로 gate 안에서 도는 시험만 돌렸다. 리뷰 때 따로 돌린 다른 권한 맥락의 시험은 다시 하지 않았다.

결함과 관찰은 review-r1.md 그대로다.

## 수행한 것

- review worktree가 깨끗한 것을 확인했다. 시작 전 여유 commit은 13.1 GiB였다.
- `switch --detach 0984fe2`, `merge --no-ff --no-edit 027f2a9`를 했다. 충돌은 없다. 시험 병합 커밋은 `9d38ff87be844f6967d5f247ff61c194114a339a`이다.
  - main 위에 더해진 것은 T051의 5개 경로(+401 −27)뿐이다.
    - `crates/hbs_project/src/windows.rs`
    - `crates/hbs_project/src/windows/tests.rs`
    - `crates/hbs_project/src/windows/tests/followup.rs`
    - `crates/hbs_project/tests/delete-acl.ps1`
    - `docs/interfaces/hbs_project.md`
- 리뷰 때의 main d9a1114 → 0984fe2 사이에 바뀐 경로(T056, T049, T060, T052, 문서 커밋들)는 T051의 5개 경로와 겹치지 않는다(경로 목록의 교집합 0).
- gate는 이 main의 사본으로 돌렸다.
  - 그 사본은 T049의 gate다(blob a06ad12가 main 커밋의 것과 같다).
  - 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`을 먼저 돌렸고 `hbstudio env OK`(1.98.1, msvc)가 나왔다.
  - 지시서는 `tasks\T051-project-files-followup\brief.md`, `-ChangeBase`는 0984fe2다.
  - 실행 맥락은 PowerShell 직접 실행이다(Git Bash를 거치지 않음).
  - clippy와 시험의 명령 줄에 `-j 4`가 있다.
  - 결과: PASS, exit 0. 통과한 시험은 520개다. 시간은 13:12:52~13:14:27(95초)이고, 그동안 여유 commit의 최솟값은 12.9 GiB였다.
- 끝난 뒤 실행 파일이 이 worktree 아래인 프로세스는 0개였고, `git status --porcelain`이 비었다. 0xC0000409는 없었다.

## gate 출력의 요약 줄

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review-2 -Brief D:\hbstudio-wt\coord\tasks\T051-project-files-followup\brief.md -ChangeBase 0984fe2317a6c797ef30d590010f949f68964d5b`다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2
> cargo clippy --workspace --all-targets --all-features --locked -j 4 --target-dir D:\hbstudio-wt\review-2\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
> cargo test --workspace --all-features --locked -j 4 --target-dir D:\hbstudio-wt\review-2\target
[gate] Architecture: 10 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
