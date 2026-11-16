# T015 r2 리뷰
- task: T015-plan-resources-impact | round: 2 | reviewed_commit: 5c58006c35edd82b5c2003ddb19006123e418179
- main_at_review: d644b255c1317141d0d5c7ef44dd04be1ed92ee3 | merge_tree: 56c1003f64aacf118e17cca936c67bb0198c4bb0 | conflict: 없음
- gate_on_merge: PASS(두 번째 실행. 첫 실행은 hbs_rpc의 알려진 간헐 실패 1회. 아래 "gate 출력") | verdict: PASS (경미 1)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`. 수정 전달 `fix-r2.md`)

## 수행한 검증

1. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `d644b255c1317141d0d5c7ef44dd04be1ed92ee3`(매니저가 알린 값과 같다).
   - 기준 확인: `merge-base --is-ancestor cdda5d5 5c58006` → 참. r1 커밋 위의 새 커밋 하나다. 77acb80부터 main까지 `crates/hbs_plan`과 `docs/interfaces/hbs_plan.md`를 고친 커밋은 없다.
   - 2~4단계: `switch --detach d644b25` → `merge --no-ff --no-edit 5c58006` 충돌 없음. 시험 병합 커밋은 `566e5d0e8a49b0713aa54e1ac90f36cd0c3f3422`, `HEAD^{tree}`는 `56c1003f64aacf118e17cca936c67bb0198c4bb0`이다.
   - 5단계: main의 `tools\gate.ps1 -Tree $wt -Brief …\T015-plan-resources-impact\brief.md -ChangeBase d644b25…`를 같은 호출 안의 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`) 뒤에 돌렸다.
     - 첫 실행(여유 commit 13.4 GiB): tests 단계에서 hbs_rpc의 `malformed_input_is_visible_and_connection_continues` 하나만 실패했다(아래 "gate 출력"). 매니저의 규칙(2026-11-17 03:27 메시지)이 정한 경우다.
     - 같은 트리에서 `cargo test --locked -p hbs_rpc --test transport`를 세 번 돌렸고 셋 다 21개 통과였다.
     - 두 번째 gate 실행(여유 commit 13.3 GiB) → PASS, exit 0. 통과한 시험은 207개이고, hbs_plan은 69개(contract 25, impact 12, impact_scope 6, key_assumptions 2, preview 4, properties 2, relation_order 8, relations 10)다.
   - 6단계: `git diff --stat d644b25...5c58006` → 15개 파일(r1과 r2 합계)이다. r2 커밋만은 11개 파일이다. 모두 `crates/hbs_plan/**`와 `docs/interfaces/hbs_plan.md`다. gate의 Paths도 "15 changed paths authorized"다.
2. **코드 읽기** (r2 diff 전체: `calculate.rs`, `relations.rs`, `impact.rs`, `model.rs`, 고친 시험 두 파일, 설명 문서)
   - **F1(슬롯 안 순서). `relations.rs:add_slot`**
     - 슬롯마다 사건을 (영역, 키)로 묶는다. 파일 순서로 처리하는 것은 다음 경우뿐이다.
       - 묶음의 사건이 모두 서로 다른 Action·Wait 행에서 나온 경우. 분류는 T013의 것이고, 근거에 HC-041을 단다. Wait면 HC-153도 단다.
       - 참조만 있는 경우. 참조는 context를 바꾸지 않는다.
       - 사건이 하나뿐인 경우
     - 그 밖의 묶음은 `unordered_groups`에 한 번 남기고, 그 묶음에서 나온 연결의 상태에 `RelationSlotOrderUnspecified(slot)`를 단다.
     - context(`add_context_group`)
       - 가능한 정함이 하나뿐일 때만 끝점을 남긴다. 앞 슬롯의 정함과 같은 슬롯의 정함이 함께 가능하면 `definition: None`이다.
       - 다음 슬롯으로는 다음 중 하나를 넘긴다. 슬롯의 정함이 하나이거나 정함끼리 Action 순서가 알려졌으면 마지막 정함을 넘긴다. 아니면 "순서 미확정"을 넘겨 뒤 참조에 잇는다.
     - 자원(`add_resource_group`)
       - 같은 슬롯의 시작과 종료를 짝짓지 않는다. 각각 미확정 상태로 남긴다.
       - 앞 슬롯의 시작은 같은 슬롯 종료가 하나일 때만 그 끝점을 남긴다.
       - 중첩 선행자로 순서 미확정인 시작을 고르지 않는다(`add_event`).
   - **결정 3과 확정된 T013 계산의 변경(`calculate.rs`)**
     - 지금까지는 TC를 읽지 못한 행이 있으면 모든 슬롯의 `action_order`와 `observation`이 미확정이었다.
     - 이제 그 행의 Sequence가 읽혔으면, 그 Sequence가 같은 슬롯에만 미확정을 전파한다. 둘 다 읽지 못했으면 지금처럼 모든 슬롯이다.
     - 실행 순서의 빈자리(`OrderGap`, `OrderScope::AllTestCases`)는 그대로다.
     - 좁힌 범위는 맞다. 슬롯을 묶는 데 쓰는 것과 같은 HC-149 읽기에서, 읽힌 Sequence가 s인 행은 Sequence가 다른 슬롯에 들 수 없다. TC를 읽고 Sequence를 못 읽은 행은 T013에서 이미 그 TC로 좁혀져 있었다. 그것과 대칭이다.
     - 열 수가 다른 행과 열린 인용 뒤의 행은 hbs_doc이 두 번호를 모두 미확정으로 둔다(`read_row`). 그래서 지금처럼 모든 슬롯에 전파된다.
     - T013의 시험(`contract.rs`, `properties.rs`)은 r2 diff에 없다. 기대값 그대로 통과한다.
   - **결정 3(`impact.rs:EditScope`)**
     - 바뀐 행이 범위가 된다. 바뀜은 원문 바이트, 슬롯 소속, 슬롯 안 위치로 본다. 그 행들의 전후 소속과 그 소속에 들 수 있는 미배치 행이 미확정을 전파한다.
     - 원문이 같고 바뀐 행이 없으면 범위를 문서 전체로 둔다. 그래서 "같은 미확정끼리 비교해도 NoChange가 아니다"(r1 기준 13)가 유지된다.
     - 같은 (행, 이유)는 한 번만 넣는다.
     - 관계 영향은 지금처럼 문서 전체의 미확정을 본다. 수정 전달의 결정 3과 같다.
   - **F2와 결정 2**
     - `EditSession::apply_diff`가 생겼다.
     - 설명 문서 11절에 쓰는 법이 있다. "편집 전 미리보기는 현재 문서의 복사본에서 계산한다", `EditSession::new(editor.document().clone())`
     - 한계 문장도 있다. "미리보기에서 새로 발급한 ID는 본 Editor의 과거 삭제·undo 이력에 따른 다음 ID와 다를" 수 있고, 수락하면 본 Editor에서 다시 계산한다.
   - **결정 1.** 상수 값이 `HC-194`, `HC-195`다. 설명 문서 10.1절의 문장이 수정 전달의 HC-194·HC-195 문장과 같은 뜻이다.
3. **r1 재현의 재확인.** 시험 병합 트리에 임시 시험 파일(`tests/zz_review_probe.rs`)을 만들어 한 번 돌리고 지웠다. 명령 지식은 T015 fixture다.

   | 입력 | r1 관측 | r2 관측 |
   |---|---|---|
   | 같은 슬롯에 `ExpectContextValue`(참조)가 위, `SetContextValue`(정함)가 아래 | 참조가 `Determined(ReferenceWithoutDefinition)` | 참조가 `definition: Some(정함)`이고 상태가 `Undetermined([RelationSlotOrderUnspecified(1/1)])` |
   | 같은 슬롯에 Expect의 자원 종료가 위, Action의 자원 시작이 아래 | (r1은 시작 없는 끝으로 확정했을 입력) | 종료는 `StopWithoutStart`, 시작은 `OpenAtDocumentEnd`이지만 둘 다 `Undetermined([RelationSlotOrderUnspecified(1/1)])`. 순서 미확정 묶음 1개 |

4. **변이 시험.** 시험 병합 트리에서 하나씩 바꿨다. 매번 `cargo test --locked -p hbs_plan --no-fail-fast`를 돌리고 `git checkout`으로 되돌렸다. 변이마다 여유 commit을 확인했고 13.4~13.7 GiB였다. 이 크레이트만 빌드했다.

   | 변이 | 바꾼 것 | 결과 |
   |---|---|---|
   | calc_unnarrow | TC 미확정 행이 다시 모든 슬롯에 전파 | 잡힘: `unplaced_rows_only_block_slots_matching_…` |
   | calc_overnarrow | Sequence만 읽힌 행이 어느 슬롯에도 전파하지 않음 | 잡힘: T013 `unknown_tc_and_unresolved_csv_regions_…`, impact_scope 1개 |
   | expect_ordered | Expect 행도 파일 순서로 처리(r1 결함) | 잡힘: impact 2개, impact_scope 1개 |
   | all_groups_ordered | 모든 묶음이 파일 순서 | 잡힘: 같은 셋 |
   | keep_incoming_definition | 같은 슬롯에 정함이 있어도 앞 슬롯 정함을 끝점으로 | 잡힘: `same_slot_redefinition_…` |
   | scope_everything | 편집 범위가 모든 슬롯 | 잡힘: impact_scope 2개 |
   | scope_nothing | 편집 범위의 슬롯 판정이 늘 false | 잡힘: impact 6개 |
   | no_dedup | 같은 원인 반복 제거를 끔 | 잡힘: impact_scope 2개 |
   | unchanged_not_all | 원문이 같을 때 전체 범위로 두지 않음 | 잡힘: impact 1개, impact_scope 1개 |
   | **first_of_many_stops** | 앞 슬롯 시작에 대해 같은 슬롯 종료가 여럿이면 첫 종료를 끝점으로 고름 | **살아남음**(결함 F1) |

   - `scope_nothing`의 첫 판은 `&&` 우선순위 때문에 `slot()`에서 `self.all` 항만 빠진 꼴이었고 살아남았다. 이것은 결과가 같은 변이로 보았다. 편집이 없을 때의 전체 범위는 행 쪽 판정(`EditScope::row`의 `self.all`)이 이미 잡는다. 표의 결과는 괄호를 넣어 다시 만든 판이다.
   - 끝난 뒤 `git status --porcelain`은 비어 있다.

## 수용 기준 대조

수정 전달의 항목과, r1에서 부분이던 원 기준을 대조했다. r1에서 확인된 나머지 기준은 r2의 시험이 모두 통과하는 것으로 유지됨을 확인했다(gate의 hbs_plan 69개).

| 항목 | 결과 | 근거 |
|---|---|---|
| F1(r1 결함) | 해결 | 수행한 검증 2·3. 변이 expect_ordered, all_groups_ordered, keep_incoming_definition |
| F1의 자원 쪽("확인하지 못한 것"의 줄) | 해결 | 수행한 검증 3의 둘째 줄. `expect_resource_roles_never_create_ordered_same_slot_pairs_or_orphans`. 같은 슬롯에 종료가 여럿인 경우는 결함 F1 |
| F2(r1 결함)와 결정 2 | 해결 | `preview.rs` 세 시험이 원문 치환, 폼 편집, 행 비교 적용 각각에서 본 Editor의 원문, revision, 행 ID, undo, redo가 그대로임을 확인한다. ID 한계는 `inserted_preview_ids_are_local_to_…`와 설명 문서 11절 |
| 결정 1 | 반영 | `key_assumptions.rs`. 설명 문서 10.1절 |
| 결정 3 | 반영 | `impact_scope.rs` 6개. 변이 scope_everything, scope_nothing, no_dedup, calc_unnarrow |
| 원 기준 6 | 확인됨 | 슬롯 안에서는 알려진 Action·Wait 순서만 쓴다. TC 경계를 넘는다(r1 시험 유지) |
| 원 기준 8 | 확인됨 | 정의 전 참조는 순서를 확인할 수 있을 때만 확정 상태다. 그 밖에는 미확정과 묶음이다 |
| 원 기준 18 | 확인됨 | T013의 `contract.rs`·`properties.rs`는 바뀌지 않았다. r1에서 T015가 더한 시험 셋(impact 2, relations 1)의 기대값을 F1에 맞게 고쳤다(보고서 99행). 셋 다 같은 슬롯 Expect 순서를 확정하던 기대였다 |

## 매니저가 물은 것

1. **F1의 방식.**
   - 슬롯 안에서는 서로 다른 Action·Wait 행 사이의 순서만 쓰고, 나머지는 순서 미확정 묶음으로 남긴다.
   - 자원 쪽도 같다. 같은 슬롯의 시작과 종료는 짝도 "시작 없는 끝"도 확정하지 않는다(수행한 검증 3).
   - 남은 빈틈은 "같은 슬롯 종료가 여럿일 때 첫 종료를 고르지 않는다"를 고정하는 시험이 없다는 것 하나다(결함 F1).
2. **`calculate.rs`(확정된 접점 6의 동작 변경).**
   - 좁힌 범위는 맞다(수행한 검증 2).
   - T013 시험의 기대값은 그대로이고, 설명 문서 4절 표가 새 규칙을 두 줄로 적었다. 두 줄은 "TC가 미확정, Sequence는 읽힘"과 "둘 다 미확정"이다.
   - `interfaces.md` 5장의 접점 6 확정 기록에 "T013의 미배치 전파 범위를 T015 r2가 좁혔다"는 줄이 필요할 것이다. 매니저가 고치는 문서다.
3. **세 편집 수단의 미리보기.** 이력을 바꾸지 않는다. ID 한계 문장은 설명 문서 11절에 있다.
4. **r1 시험의 기대값 변경.** 원 기준 18 줄과 같다. 고친 것은 T015가 r1에서 더한 시험뿐이다.

## 결함

### F1 [경미] "여러 종료 중 첫 행을 고르지 않는다"를 고정하는 시험이 없다

- 위치: `crates/hbs_plan/src/relations.rs:add_resource_group`의 `if let [stop] = stops.as_slice()`, `docs/interfaces/hbs_plan.md` 10.2절
- 설명 문서는 이렇게 약속한다. "이전 슬롯 시작에 대해 같은 슬롯 종료가 유일하면 후보 끝점은 유지할 수 있지만 상태는 미확정이다. 여러 종료 중 첫 행을 고르지 않는다."
- 실패 방식: 변이 first_of_many_stops는 종료가 여럿일 때 첫 종료를 앞 슬롯 시작의 끝점(`stop`)으로 넣는다. 이 변이에서 hbs_plan 시험 69개가 모두 통과한다. 그래서 이 약속이 깨져도 시험이 알리지 않는다.
- [경미]로 본 이유
  - 지금 코드의 동작은 문서와 맞다.
  - 그 연결의 상태는 어느 쪽이든 미확정이라, 확정 사실이 틀리지는 않는다. 끝점 하나가 근거 없이 채워질 뿐이다.

## 이전 결함의 상태

| 결함 | 상태 | 근거 |
|---|---|---|
| r1 F1 [주요] 같은 슬롯 안 파일 순서로 확정 상태를 냄 | 해결 | 수행한 검증 2·3, 변이 셋 |
| r1 F2 [경미] 미리보기 쓰는 법, 세션의 변경 표면 | 해결 | `apply_diff` 추가, 설명 문서 11절, `preview.rs` |
| r1 "매니저가 물은 것" 6(무관한 미확정이 모든 영향을 미확정으로 만듦) | 해결(결정 3) | `impact_scope.rs`. 관계 쪽은 결정대로 바꾸지 않았다 |

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 1만 행 측정의 재현 | 리뷰어는 다시 재지 않았다. r2 수치(관계 92.8ms, 편집 후 snapshot 76.1ms, 비교 22.2ms)는 보고서에 출력 원문이 있다 |
| hbs_rpc 간헐 실패의 원인 | 이 작업과 무관하다. 매니저가 T020의 추가 지시로 넘겼다 |

## gate 출력

main d644b25의 `tools\gate.ps1`을 review-2의 시험 병합 트리(566e5d0)에 두 번 돌렸다. 로그는 `target\t015r2-gate.log`(첫 실행)와 `target\t015r2-gate2.log`(두 번째)다.

**첫 실행(exit 1). 매니저 규칙의 경우: hbs_rpc 간헐 실패, 만난 횟수 1회.** 실패 부분 원문이다.

```text
test malformed_input_is_visible_and_connection_continues ... FAILED
test result: FAILED. 20 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.86s
---- malformed_input_is_visible_and_connection_continues stdout ----

thread 'malformed_input_is_visible_and_connection_continues' (30204) panicked at crates\hbs_rpc\tests\transport.rs:290:34:
called `Result::unwrap()` on an `Err` value: Error { kind: OperatingSystem, operation: "query owned tree", detail: "missing process identifier", path: None, excerpt: [] }
error: test failed, to rerun pass `-p hbs_rpc --test transport`
[gate] FAIL [tests]: cargo failed (exit 101)
```

이 실행에서 hbs_plan의 시험 69개는 모두 통과했다.

**두 번째 실행(exit 0). 판정에 쓴 결과다.** 입력 단계, hbs_plan 시험의 결과 줄, 의존·경로 단계를 옮겼다. 시험 207개가 모두 `ok`이고 실패와 ignore는 없다.

```text
[gate] START inputs
> git merge-base --is-ancestor 77acb80be25aaa302ddd885c5b931784333098f2 HEAD
> git merge-base --is-ancestor d644b255c1317141d0d5c7ef44dd04be1ed92ee3 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T015-plan-resources-impact\brief.md; change-base=d644b255c1317141d0d5c7ef44dd04be1ed92ee3
…
     Running tests\contract.rs (target\debug\deps\contract-b8d99e64a934fbd2.exe)
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\impact.rs (target\debug\deps\impact-499db532a0c27185.exe)
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests\impact_scope.rs (target\debug\deps\impact_scope-bfd69590c4cf64a8.exe)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests\key_assumptions.rs (target\debug\deps\key_assumptions-442c8f2787f2c11d.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\preview.rs (target\debug\deps\preview-e71bdd7442d2777d.exe)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-b781335e81b63078.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
     Running tests\relation_order.rs (target\debug\deps\relation_order-73a18cfa12f596cc.exe)
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
     Running tests\relations.rs (target\debug\deps\relations-cc8b10d71fef4fd6.exe)
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
…
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-7d8b8bf415984d15823ea5cd58651ab8.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
