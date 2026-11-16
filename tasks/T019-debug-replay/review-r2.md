# T019 r2 리뷰
- task: T019-debug-replay | round: 2 | reviewed_commit: 8c6c6a1914db6dae712984813ae49be7cb62d510
- main_at_review: 2183a738e891f64c906979dcc411ba8d605cc870 | merge_tree: b56398f0313d7cdacce3cfec454be8df9e20b337 | conflict: 없음
- gate_on_merge: PASS(`missing process identifier` 없음) | verdict: PASS (결함 없음)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`. 수정 전달 `fix-r2.md`)

## 수행한 검증

1. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `2183a738e891f64c906979dcc411ba8d605cc870`(매니저가 알린 값과 같다).
   - rebase 확인
     - `merge-base --is-ancestor 162c13d 8c6c6a1` → 참이다. 커밋은 둘이다: c9fac3e(r1 rebase 뒤), 8c6c6a1(r2).
     - `git range-diff 162c13d 521027c c9fac3e` → `1: 521027c = 1: c9fac3e`. rebase는 r1의 패치를 바꾸지 않았다.
   - 2~4단계: `switch --detach 2183a73` → `merge --no-ff --no-edit 8c6c6a1` 충돌 없음. 시험 병합 커밋은 `368673660a55cd3944e84463214aec6581fa2859`, `HEAD^{tree}`는 `b56398f0313d7cdacce3cfec454be8df9e20b337`다.
   - 5단계: 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 돌린 뒤 main의 `tools\gate.ps1 -Tree $wt -Brief …\T019-debug-replay\brief.md -ChangeBase 2183a73…`를 돌렸다. 시작 전 여유 commit은 13.3 GiB였다.
     - 결과: PASS, exit 0. 통과한 시험은 241개이고, hbs_debug는 contract 20, properties 2다.
     - gate의 inputs 단계는 지시서 base 줄의 d644b25와 change-base 2183a73이 모두 HEAD의 조상인지 확인했고 통과했다.
     - T020으로 고친 `query owned tree: missing process identifier`는 나오지 않았다.
   - 6단계: `git diff --stat 2183a73...8c6c6a1` → 11개 파일이다(r1과 같은 목록). r2 커밋만은 6개 파일(`src/index.rs`, `src/model.rs`, `src/session.rs`, `tests/contract.rs`, `tests/properties.rs`, `docs/interfaces/hbs_debug.md`)이다. gate도 "11 changed paths authorized"다.
2. **문서에서 미리 계산한 기대값** (수정 전달의 결정 1·2에서. 구현을 읽기 전)

   | 입력(헤더 뒤) | 기대 |
   |---|---|
   | `1,1,A` / `2,1,A` / `bad,5,A` | gap scope는 AllTestCases다. 슬롯 내부는 확정이다. B·C·E(1,1), B·C·E(2,1), PlanEnd 일곱 위치가 모두 "순서가 불완전함"이다. 슬롯 안으로 들어갈 수 있고, 건넌 미확정 슬롯은 없다(결정 1) |
   | `2,1,A` / `1,bad,A` | TC 1에는 위치가 없다. 바로 뒤의 첫 위치 B(2,1)만 true이고, C(2,1)·E(2,1)은 false, PlanEnd는 true다(결정 2) |
   | 알려진 TC가 2와 6(슬롯 (6,1), (6,2))이고 빈 TC가 7 | 뒤에 위치가 없으므로 PlanEnd만 true다 |
   | 분류만 미확정이고 gap이 없는 슬롯 | false다. 진입 불가는 action_order로 드러난다 |
   | gap이 없는 문서 | 모든 위치가 false다 |

3. **코드 읽기** (`c9fac3e..8c6c6a1`)
   - `index.rs`
     - gap마다 scope를 읽는다. `AllTestCases`이면 `all_incomplete`를, `TestCase(tc)`면 그 TC를 집합에 넣는다. 행의 번호를 다시 해석하지 않는다.
     - 슬롯을 색인할 때 경계·명령·끝 노드에 `order_incomplete = all_incomplete || 그 TC가 집합에 있음`을 넣는다. 슬롯 action_order의 미확정 이유는 더 쓰지 않는다.
     - TC마다 첫 경계를 `BTreeMap`에 적어 둔다. 알려진 슬롯이 없는 TC는 `range(tc..)`의 첫 경계 하나에만 true를 넣고, 없으면 PlanEnd에 넣는다.
     - PlanEnd는 `!plan.order.gaps.is_empty()`다.
   - `session.rs`: `position()`은 노드의 값을 그대로 낸다.
   - `model.rs`: 필드 주석만 바뀌었다. 공개 타입과 함수 시그니처는 그대로다.
   - 비용: gap과 슬롯을 한 번씩 훑고, 빈 TC마다 `BTreeMap` 조회를 한 번 한다. 행 수×gap 수의 탐색은 없다.
   - `tests/properties.rs`: action_order의 이유로 표시를 다시 계산하던 기대값을 지웠다. 이제는 "gap이 없으면 어느 위치도 false"만 단정한다. 구현의 규칙을 다시 쓰지 않는다. 표시가 true인 경우는 손으로 적은 기준 시험이 맡는다.
   - `tests/contract.rs`
     - `global_order_gap_marks_every_position_even_with_determined_action_orders`: 리뷰의 입력과, TC가 빈 셀인 변형이다. 일곱 위치를 손으로 적은 기대값과 견준다. 두 슬롯의 action_order가 Determined인지와 건넌 미확정 슬롯이 없는지도 본다.
     - `unplaced_tc_without_slots_marks_the_initial_boundary_only`: 결정 2의 예 그대로다.
     - `empty_tc_scopes_mark_only_the_next_first_position_or_plan_end`
       - 빈 TC가 앞(1), 사이(3과 5, 같은 다음 경계), 뒤(7)에 있는 경우와 gap이 없는 경우다.
       - 열 위치마다 기대값을 손으로 적었다. TC 6의 두 번째 경계로 표시가 번지지 않는지도 본다.
       - 파일 순서는 실행 순서와 다르게 적었다.
     - F2: `unplaced_rows_and_plan_supplied_impact_are_exposed`의 Continue 결과에서 PlanEnd가 true인지 본다. `empty_header_only_and_entirely_unplaced_plans_have_no_invented_steps`는 빈 문서와 헤더만 있는 문서에서 false, 모든 행이 미배치인 두 경우에서 true인지 본다. 모든 조작의 앞뒤에서 확인한다.
     - F3: 미확정 슬롯의 세 breakpoint(Action, 분류 미확정, Expect)를 `assert_eq!`로 `CoarseReason::SlotOrderUndetermined`와 견준다. 확정 슬롯의 Expect는 기존 시험이 `Observation`으로 견준다.
     - 문서에서 미리 계산한 값과 시험의 기대값이 모두 같다.
   - `docs/interfaces/hbs_debug.md`
     - §3: 표시의 규칙(scope를 그대로 적용한다, 빈 TC는 바로 뒤의 첫 경계, PlanEnd)과 뜻("이 위치가 속한 범위에, 또는 이 위치에 오기 직전의 자리에 …")을 적었다. 슬롯 내부의 action_order와는 별개라는 것도 적었다. 수정 전달의 결정 1·2와 같다.
     - §7: 계획과 revision의 짝이 호출자의 계약이라는 줄을 더했다(결정 3).
4. **변이 시험** (한 번에 하나씩. 매번 `crates/hbs_debug/src`를 되돌리고 `cargo test -j 4 -p hbs_debug --test contract --test properties`. 스크립트는 scratchpad의 `t019r2_mutate.py`, `t019r2_mutate.ps1`)

   | 변이 | 내용 | 결과 |
   |---|---|---|
   | all_scope_ignored | AllTestCases gap이 위치에 표시되지 않음 | 잡힘(2) |
   | tc_scope_ignored | TestCase gap이 그 TC의 위치에 표시되지 않음 | 잡힘(1) |
   | only_blocked_boundaries | r1의 규칙(action_order가 미확정인 슬롯만) | 잡힘(1) |
   | empty_tc_unmarked | 빈 TC가 어디에도 표시되지 않음 | 잡힘(2) |
   | empty_tc_to_end | 빈 TC를 늘 PlanEnd에 표시 | 잡힘(2) |
   | last_tc_boundary | TC의 첫 경계 대신 마지막 경계를 기록 | 잡힘(1) |
   | empty_tc_backwards | 빈 TC를 앞 TC의 경계에 표시 | 잡힘(2) |
   | planend_false | PlanEnd가 늘 false(r1 F2의 변이) | 잡힘(5) |
   | planend_true | PlanEnd가 늘 true | 잡힘(2) |
   | coarse_reason_fixed | 거친 해소의 이유가 늘 Observation(r1 F3의 변이) | 잡힘(1) |
   | coarse_reason_unknown | 거친 해소의 이유가 늘 SlotOrderUndetermined | 잡힘(1) |

   - 11개가 모두 잡혔다. 괄호는 실패한 시험 수다. 끝난 뒤 `git status --porcelain`은 비어 있다.
   - r2가 고치지 않은 코드(조작, breakpoint 범위, 낡음)에 대한 r1의 변이는 다시 돌리지 않았다.

## 수용 기준 대조

r2에서 바뀐 것과 관련된 기준만 적는다. 나머지는 review-r1.md의 대조 그대로이고, 이번 gate에서 그 시험이 모두 다시 통과했다.

| 기준 | 판정 | 근거 |
|---|---|---|
| 7 | 확인됨 | 속성 시험 `assert_row_coverage`는 그대로다 |
| 9 | 확인됨 | 수정 전달의 결정 1·2를 포함한다. 수행한 검증 2·3·4 |
| 14 | 확인됨 | 속성 시험 두 개(80사례, 고정 seed)가 그대로 통과한다. "gap이 없으면 false"를 단정한다 |
| 16 | 확인됨 | 거친 해소의 두 이유가 모두 시험으로 고정됐다(F3) |
| 24 | 확인됨 | 설명 문서 §3과 §7의 갱신(결정 2의 뜻, 결정 3) |
| 27 | 확인됨 | gate의 Architecture PASS |

## 결함

없음.

## 이전 결함의 상태

| 결함 | 상태 | 근거 |
|---|---|---|
| F1 [주요] TC를 읽지 못한 미배치 행에서 순서 불완전 표시가 빠짐 | 해결 | 표시는 이제 gap의 scope에서 나온다. 리뷰의 입력에서 위치 일곱이 모두 true다(시험이 손으로 적은 기대값과 견준다). 속성 시험의 기대값은 구현 규칙을 되풀이하지 않는다. 변이 all_scope_ignored, only_blocked_boundaries가 잡힌다 |
| F2 [경미] PlanEnd 표시를 고정하는 시험이 없음 | 해결 | 변이 planend_false가 다섯 시험에서, planend_true가 두 시험에서 잡힌다 |
| F3 [경미] 거친 해소의 이유를 고정하는 시험이 없음 | 해결 | 변이 coarse_reason_fixed, coarse_reason_unknown이 잡힌다 |
| r1 "지시서의 문제" 둘째(위치가 없는 TC 범위) | 결정 2로 반영 | 수행한 검증 2·4 |

## 지시서의 문제

없음.
- 지시서의 base 줄은 rebase 전 값(d644b25)이다. 개발자는 수정 전달의 새 기준(162c13d)을 `-ChangeBase`로 주었고, 보고서 "지시서와 다른 점"에 이유를 적었다. 리뷰의 gate는 3절대로 지금의 main을 `-ChangeBase`로 주었다. 둘 다 통과했다.

## 확인하지 못한 것과 이유

- 실제 창에서의 표시(현재 위치, "순서가 불완전함"의 모양): 이번 범위에 화면이 없다. UI의 M3 작업에서 사람이 확인한다.
- 실제 hilbench가 필요한 것: 계획 재생은 hilbench의 실제 명령 순서를 확인하지 않는다(문서 03 §6 L85). 분류는 가짜 명령 지식이 준다.
- 측정: r2는 시작할 때 한 번 하는 색인만 더했다. 보고서도 r1 측정을 다시 하지 않았고, 리뷰어도 측정하지 않았다.
- 결정 2의 "바로 뒤의 첫 위치"는 숫자로 다음인 알려진 TC의 첫 경계로 구현됐다. 그 경계의 슬롯이 미확정이어도 경계 노드는 있으므로 표시는 붙는다(코드 읽기로 확인. 따로 시험하지 않았다).

## gate 출력

시험 병합 트리. main 사본(`D:\hbstudio\tools\gate.ps1`)으로 돌렸다. 전체 로그는 `D:\hbstudio-wt\review-2\target\t019r2-gate.log`다.

```text
[gate] START inputs
> git merge-base --is-ancestor d644b255c1317141d0d5c7ef44dd04be1ed92ee3 HEAD
> git merge-base --is-ancestor 2183a738e891f64c906979dcc411ba8d605cc870 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T019-debug-replay\brief.md; change-base=2183a738e891f64c906979dcc411ba8d605cc870
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
[gate] START clippy
[gate] START tests
...
     Running tests\contract.rs (… hbs_debug …)
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (… hbs_debug …)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
...
(전체 241개 통과, 실패 0)
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
