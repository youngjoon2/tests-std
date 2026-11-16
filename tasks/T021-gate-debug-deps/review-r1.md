# T021 r1 리뷰
- task: T021-gate-debug-deps | round: 1 | reviewed_commit: 081602abfc1598e081c67e2a7448c39c8acdada0
- main_at_review: e22c30300a2275032da09b28b9f61931de6aa76c | merge_tree: 0db0f0bc89ede5902985c9b97205b5bd2d94dbbd | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`. 지시서는 매니저가 썼다. 처음 요청은 reviewer-hbstudio-1이었고 매니저가 옮겼다)

## 수행한 검증

1. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `e22c30300a2275032da09b28b9f61931de6aa76c`(매니저가 알린 값과 같다).
   - 기준 확인: `merge-base --is-ancestor e22c303 081602a` → 참.
   - 2~4단계: `switch --detach e22c303` → `merge --no-ff --no-edit 081602a` 충돌 없음. 시험 병합 커밋은 `1acc15100238a3e63484e858c82cee66271d9d52`, `HEAD^{tree}`는 `0db0f0bc89ede5902985c9b97205b5bd2d94dbbd`이다.
   - 5단계: 여유 commit 13.7 GiB를 확인했다. 같은 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 실행하고, 이어서 main의 `tools\gate.ps1 -Tree $wt -Brief …\T021-gate-debug-deps\brief.md -ChangeBase e22c303…`를 돌렸다 → PASS. 통과한 시험은 131개다.
   - 6단계: `git diff --stat e22c303...081602a` → `tools/gate.ps1`(1줄 바꿈)과 `docs/architecture/overview.md`(3줄 더함, 1줄 바꿈) 두 파일이다. gate의 Paths도 "2 changed paths authorized"다. 둘 다 지시서의 "이번에 허용하는 보호 경로"에 있다.
2. **diff 읽기**
   - `tools/gate.ps1:123`: `hbs_debug = @('hbs_plan')` → `@('hbs_plan', 'hbs_doc', 'hbs_catalog')`. 같은 해시표의 다른 항목은 바뀌지 않았다. 바뀌지 않은 항목은 다음과 같다.
     - `hbs_doc`, `hbs_catalog`, `hbs_plan`
     - `hbs_rpc = $pure`
     - `hbs_hilbench`, `hbs_agent`
     - `$pure` 목록
   - R1 판정(`$normal -and $pure -contains … -and -not $internal`), 방향 판정(일반과 dev를 가리지 않는다), R2(gpui) 판정은 diff에 없다.
   - 병합 트리의 `tools/gate.ps1`은 ASCII이고 CR이 0개다(`file`, `grep -c $'\r'`).
3. **구조 검사 재현.** 개발자의 확인을 리뷰어가 다시 했다.
   - 방법
     - 리뷰어의 임시 스크립트(작업 폴더 밖 scratchpad)가 두 gate 파일에서 `Check-Architecture` 함수 본문을 그대로 읽는다. 대상은 병합 트리의 것과 main(`D:\hbstudio\tools\gate.ps1`)의 것이다.
     - 시험 병합 트리의 매니페스트를 경우마다 임시로 바꾸고 `cargo metadata --format-version 1 --all-features --offline` 출력에 그 함수를 돌렸다.
     - 매니페스트 두 개와 `Cargo.lock`은 끝날 때마다 원래 바이트로 되돌렸고, 바이트가 같은지 확인했다.
     - 끝난 뒤 `git status --porcelain`은 비어 있다.
   - 결과

   | 경우 | 임시 변경 | metadata의 의존 | 병합 트리의 gate | main의 gate |
   |---|---|---|---|---|
   | baseline | 없음 | hbs_debug: `hbs_plan[normal]` | PASS | PASS |
   | normal | `hbs_debug`의 `[dependencies]`에 `hbs_doc`, `hbs_catalog` | `hbs_catalog[normal] hbs_doc[normal] hbs_plan[normal]` | PASS | REJECT `hbs_debug -> hbs_catalog` |
   | dev | `hbs_debug`에 `[dev-dependencies]`로 같은 둘 | `hbs_catalog[dev] hbs_doc[dev] hbs_plan[normal]` | PASS | REJECT `hbs_debug -> hbs_catalog` |
   | forbidden | `hbs_debug`의 `[dependencies]`에 `hbs_rpc` | `hbs_plan[normal] hbs_rpc[normal]` | REJECT `hbs_debug -> hbs_rpc is not allowed (overview section 5).` | 같음 |
   | reverse_dev | `hbs_plan`에 `[dev-dependencies] hbs_debug = { path = "../hbs_debug" }`(cargo가 받아들이는 dev 순환) | hbs_plan: `hbs_catalog[normal] hbs_debug[dev] hbs_doc[normal]` | REJECT `hbs_plan -> hbs_debug is not allowed` | 같음 |

   - 보고서의 세 경우(normal, dev, forbidden)와 결과가 같다.
   - 역방향(reverse_dev)은 리뷰어가 더한 경우다. overview 5장의 "역방향 의존은 허용하지 않는다"가 dev 의존에도 gate로 지켜진다.
4. **overview 5장.**
   - 그림 두 줄: `순수    hbs_debug ─▶ hbs_plan, hbs_doc, hbs_catalog`, `        hbs_plan  ─▶ hbs_doc, hbs_catalog`
   - 보충 문장: "`hbs_debug`는 일반 의존과 dev 의존 모두 `hbs_plan`, `hbs_doc`, `hbs_catalog`를 직접 참조할 수 있다. 이 세 모듈에서 `hbs_debug`로 향하는 역방향 의존은 허용하지 않는다."
   - gate 표와 같은 뜻이다. 다른 순수 모듈의 화살표(`hbs_plan ─▶ hbs_doc, hbs_catalog`)도 그대로 남았다.
   - 같은 장의 "의존은 아래 줄로 … 위 줄을 향하는 의존은 없다"와도 어긋나지 않는다. `hbs_plan` 줄이 `hbs_debug` 줄 아래에 있다.
   - 저장소의 다른 문서에서 `hbs_debug`의 의존을 따로 적은 곳을 찾았다. `overview.md` 4장 표, `interfaces.md` 3장 표, `AGENTS.md` 4절 표에 의존 서술은 없다. 그래서 어긋나는 곳이 없다.

## 수용 기준 대조

| # | 결과 | 근거 |
|---|---|---|
| 1 | 확인됨 | 수행한 검증 3의 normal, dev. 병합 트리의 gate가 받아들인다(main의 gate는 거절한다) |
| 2 | 확인됨 | forbidden(`hbs_debug -> hbs_rpc`. 순환이 아니다). 리뷰어는 reverse_dev도 확인했다 |
| 3 | 확인됨 | 수행한 검증 2. diff 한 줄이고, R1과 다른 허용 목록은 그대로다 |
| 4 | 확인됨 | 보고서에 명령, 임시 변경 표, gate 출력의 해당 줄, 복원 뒤 `git status`가 있다 |
| 5 | 확인됨 | 수행한 검증 4 |
| 6 | 확인됨 | 커밋은 두 파일뿐이다. main의 gate와, 브랜치에서 개발자가 돌린 최종 gate가 모두 PASS다 |

## 결함

없음.

## 이전 결함의 상태

없음(첫 회차).

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 병합 트리의 gate 전체를 임시 변경 트리에 돌린 결과 | 리뷰어는 구조 검사 함수만 떼어 돌렸다(수행한 검증 3). 전체 실행은 paths 단계가 임시 매니페스트를 거절해 어차피 실패한다(보고서). 함수 본문은 gate 파일의 것을 그대로 읽었다 |

## gate 출력

main e22c303의 `tools\gate.ps1`을 review-2의 시험 병합 트리(1acc151)에 돌린 출력이다. 리뷰어가 호출한 결과는 `target\t021-gate.log`에 저장했다. 아래는 그 원문에서 `[gate]` 줄과 명령 줄을 고른 것이다. 시험 줄은 뺐다. 시험은 131개가 모두 `ok`이고 실패와 ignore는 없다. 시작 전 여유 commit은 13.7 GiB였고 exit 0이다.

```text
[gate] START inputs
> git merge-base --is-ancestor e22c30300a2275032da09b28b9f61931de6aa76c HEAD
> git merge-base --is-ancestor e22c30300a2275032da09b28b9f61931de6aa76c HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T021-gate-debug-deps\brief.md; change-base=e22c30300a2275032da09b28b9f61931de6aa76c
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
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-81c1615d103b4b6c8a8e519bd2657bf2.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
