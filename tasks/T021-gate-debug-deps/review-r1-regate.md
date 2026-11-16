# T021 r1 재게이트
- task: T021-gate-debug-deps | round: 1 | reviewed_commit: 081602abfc1598e081c67e2a7448c39c8acdada0
- main_at_review: 8a0a23ae3f22c13288a1ca6ac44a98d02231d8a9 | merge_tree: 634e2c193246d5876a33012ebbd5e6e486ebbdd0 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)

결함은 `review-r1.md` 그대로다(없음). 3절의 0~5단계만 다시 했고, diff 검토는 하지 않았다.

- 0단계: `status --porcelain` → 비어 있음.
- 1단계: main = `8a0a23ae3f22c13288a1ca6ac44a98d02231d8a9`(매니저가 알린 값과 같다).
  - e22c303 이후 main에 들어온 커밋은 둘이다. e061c71(T014 병합)과 8a0a23a(문서)다.
  - `git diff --name-only e22c303 8a0a23a -- tools docs/architecture/overview.md`는 비어 있다. 이 작업의 두 파일은 건드리지 않았다.
- 기준 확인: `merge-base --is-ancestor e22c303 081602a` → 참.
- 2~4단계: `switch --detach 8a0a23a` → `merge --no-ff --no-edit 081602a` 충돌 없음. 시험 병합 커밋은 `cf11a1524313b88d8abe748046806c0c081a705d`, `HEAD^{tree}`는 `634e2c193246d5876a33012ebbd5e6e486ebbdd0`이다. `diff --stat 8a0a23a...081602a`는 2개 파일이다.
- 5단계: 여유 commit 13.6 GiB를 확인했다. 같은 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 실행하고, 이어서 main의 `tools\gate.ps1 -Tree $wt -Brief …\T021-gate-debug-deps\brief.md -ChangeBase 8a0a23a…`를 돌렸다 → PASS, exit 0.
  - 통과한 시험은 158개다. 앞 판정의 131개에 T014의 `hbs_rpc` 시험(5, 1, 21)이 더해졌다.
  - 외부 패키지의 라이선스 검사는 16개에서 50개가 되었다. T014가 lock에 들인 의존 때문이다.

## gate 출력

리뷰어가 호출한 결과는 `target\t021-regate.log`에 저장했다. 아래는 그 원문에서 `[gate]` 줄과 명령 줄을 고른 것이다. 시험 줄은 뺐다. 시험은 모두 `ok`이고 실패와 ignore는 없다.

```text
[gate] START inputs
> git merge-base --is-ancestor e22c30300a2275032da09b28b9f61931de6aa76c HEAD
> git merge-base --is-ancestor 8a0a23ae3f22c13288a1ca6ac44a98d02231d8a9 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T021-gate-debug-deps\brief.md; change-base=8a0a23ae3f22c13288a1ca6ac44a98d02231d8a9
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review-2\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review-2\target
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-fb2da67853124c6e92b724c979e17c60.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
