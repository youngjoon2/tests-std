# T071 r1 재게이트
- task: T071-kit-scrollbar | round: 1 | reviewed_commit: 8a31c4e46ea9bd5e7532ac79e3b595430a051fe8
- main_at_regate: 67a830f8c3f8b9f473db87839af9bb9d672182ce | merge_tree: 449e6fe38a5a284c4a0fdcf33d10a0245ab9ea53
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

리뷰(`review-r1.md`, main 39434a0, 트리 8929d1ac)를 하는 동안 18:39에 T067이 병합되어 main이 67a830f로 움직였다. 매니저의 요청으로 3절의 0~5단계만 다시 했다. diff 검토와 변이는 다시 하지 않았다. 리뷰의 판정과 F1(경미)은 그대로다.

## 수행한 것

- 0단계: review worktree가 깨끗했다. 시작 전 여유 commit은 14.0 GiB, gate 직전은 14.2 GiB였다.
- 1~4단계: main 67a830f에 detached로 서서 8a31c4e를 `--no-ff`로 시험 병합했다. 충돌은 없었고, 병합 트리는 449e6fe38a5a284c4a0fdcf33d10a0245ab9ea53다. 바뀐 경로는 리뷰 때와 같은 7개다.
- 5단계: main의 gate 사본을 `-ChangeBase 67a830f8c3f8b9f473db87839af9bb9d672182ce`로 돌렸다(PowerShell 도구 직접, 18:41:21~18:44:09). PASS다. 시험 결과 줄 826개가 모두 ok이고 FAILED는 0이다. 모듈 수는 T067의 `hbs_view_settings`가 더해져 16이다. 판정 직전에도 main은 그대로였다.

## gate 출력

시험 줄은 줄였다(826개 모두 ok):

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T071-kit-scrollbar\brief.md; change-base=67a830f8c3f8b9f473db87839af9bb9d672182ce
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
[gate] START dependencies
[gate] Architecture: 16 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
