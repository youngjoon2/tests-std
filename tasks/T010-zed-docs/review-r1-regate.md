# T010 r1 재게이트
- task: T010-zed-docs | round: 1 | reviewed_commit: 4f40e14aca9e971310b705ec6cb6951853fd00cd
- main_at_review: 3510bbb203cbd99c64d84c92c802c3c3f2665168 | merge_tree: 87c40f8ff9e747c60528cfc07ba91c2b19c78010
- gate_on_merge: PASS | verdict: PASS

결함은 `review-r1.md` 그대로다.

절차(`reviewer.md` 3절 0~5단계):
- 시작 전 여유 commit 메모리는 14.0 GiB였다.
- review worktree의 상태가 깨끗한 것을 확인한 뒤 `switch --detach 3510bbb`, `merge --no-ff --no-edit 4f40e14`를 했다. 충돌은 없다.
- 변경은 r1과 같은 6개 파일이다(332줄 추가, 36줄 삭제).
- main 사본의 gate를 00:58:26~00:58:45에 돌렸다.

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T010-zed-docs\brief.md -ChangeBase 3510bbb203cbd99c64d84c92c802c3c3f2665168`.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
> git merge-base --is-ancestor 2c5d32eb4a8becd8111332e6464b71b891648bd6 HEAD
> git merge-base --is-ancestor 3510bbb203cbd99c64d84c92c802c3c3f2665168 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T010-zed-docs\brief.md; change-base=3510bbb203cbd99c64d84c92c802c3c3f2665168
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review\target
   Compiling hbs_catalog v0.1.0 (D:\hbstudio-wt\review\crates\hbs_catalog)
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.86s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.56s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.57s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review\Cargo.toml --metadata-path D:\hbstudio-wt\review\target\gate-dependencies-d20046d672614adb98c63a4836f0254c.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

(시험 단계에서 시험이 0개인 크레이트의 줄은 뺐다.)
