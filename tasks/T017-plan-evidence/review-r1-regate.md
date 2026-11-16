# T017 r1 재게이트
- task: T017-plan-evidence | round: 1 | reviewed_commit: 0d9e7241b5ea286fff246fd7718fc910efdd7bad
- main_at_review: 64c1aa292c34f45aa6549aebec9537121ab0a7fb | merge_tree: 9de241a9a0ceab7cfe6bca9cdd34dcf9eb7f423f
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

결함은 review-r1.md 그대로다(경미 F1 하나).

## 수행한 것

- review worktree가 깨끗한 것을 확인했다.
- `switch --detach 64c1aa2`, `merge --no-ff --no-edit 0d9e724`를 했다. 충돌은 없다.
- 27068b1→64c1aa2 사이에 바뀐 경로(T023):
  - `Cargo.toml`(members 한 줄), `Cargo.lock`(+7), `crates/hbs_hilbench_double/**`
  - T017이 바꾼 경로와 겹치는 것은 없다. 두 diff의 경로 목록을 비교해 확인했다.
- gate는 이 main의 사본으로 돌렸다.
  - 구조 검사는 워크스페이스 모듈 8개를 보고 통과했다(대역 패키지 포함).
  - `hbs_hilbench_double`의 시험(8개)도 함께 통과했다.
- 끝난 뒤 실행 파일 경로가 `D:\hbstudio-wt\review\target\` 아래인 프로세스는 0개였다.
- 종료 코드 줄: 호출한 명령의 따옴표 처리 때문에 `GATE_EXIT=` 줄이 찍히지 않았다(명령 실수). gate 자신의 마지막 줄 `[gate] PASS (...)`로 판정했다.

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T017-plan-evidence\brief.md -ChangeBase 64c1aa292c34f45aa6549aebec9537121ab0a7fb`이고, 시간은 04:49:50~04:51:22다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T017-plan-evidence\brief.md; change-base=64c1aa292c34f45aa6549aebec9537121ab0a7fb
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.42s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.45s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 30.07s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.89s
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.15s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
[gate] START dependencies
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 16 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

(시험이 0개인 크레이트의 줄, 명령 줄, 시험 하나하나의 줄은 뺐다.)
