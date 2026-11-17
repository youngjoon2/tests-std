# T063 r1 재게이트
- task: T063-rpc-termination-notify | round: 1 | reviewed_commit: bf6ea0251b0c4be7c4edfa5cf6aafbff1a30f36d
- main_at_review: 2f99783b34ee493757af0188f9503936be36df9c | merge_tree: 6ba6f8b2c6fe94226bab2d0bc520466b1cc5cee4
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)

결함과 관찰은 review-r1.md 그대로다(결함 없음).

## 수행한 것

- review worktree가 깨끗한 것을 확인했다. 시작 전 여유 commit은 13.2 GiB였다.
- `switch --detach 2f99783`, `merge --no-ff --no-edit bf6ea02`를 했다. 충돌은 없다. 시험 병합 커밋은 `80ac2a9381346cef32e94898055f6ac95fd08ed5`다. main 위에 더해진 것은 T063의 19개 경로(+891 −38)뿐이다.
- 5915b73 → 2f99783 사이에 바뀐 것은 T058의 병합이다(`hbs_ui`, `hbs_shell`의 keymap, `hbstudio`, 접점 3·4 문서). T063이 바꾼 `hbs_rpc`, `hbs_hilbench`, `hbs_project`와 매니페스트·lock에는 겹치는 경로가 없다.
- gate는 이 main의 사본으로 돌렸다.
  - 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`을 먼저 돌렸고 `hbstudio env OK`(1.98.1, msvc)가 나왔다.
  - 지시서는 `brief.md`, `-ChangeBase`는 2f99783이다. 실행 맥락은 PowerShell 직접 실행이다.
  - clippy와 시험의 명령 줄에 `-j 4`가 있다.
  - 결과: PASS, exit 0. Paths 19개 승인, 통과한 시험 731개(5915b73 위 710개에 T058의 시험이 더해짐)다. 시간은 16:00:49~16:03:07(139초)이고, 그동안 여유 commit의 최솟값은 7.1 GiB였다.
- 끝난 뒤 실행 파일이 이 worktree 아래인 프로세스는 0개였다. 0xC0000409는 없었다.

## gate 출력의 요약 줄

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review-2 -Brief D:\hbstudio-wt\coord\tasks\T063-rpc-termination-notify\brief.md -ChangeBase 2f99783b34ee493757af0188f9503936be36df9c`다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2
> cargo clippy --workspace --all-targets --all-features --locked -j 4 --target-dir D:\hbstudio-wt\review-2\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
> cargo test --workspace --all-features --locked -j 4 --target-dir D:\hbstudio-wt\review-2\target
[gate] Architecture: 13 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Paths: 19 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
