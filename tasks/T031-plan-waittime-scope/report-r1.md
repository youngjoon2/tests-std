# T031 r1 보고
- Instruction-Rev: 9
- task: T031-plan-waittime-scope | round: 1 | status: done
- branch: task/T031-plan-waittime-scope | commit: 73939c06e4bf768db5c52659c7c546511af2c833 | gate: PASS

## 변경 요약

- waitTime 키가 없다고 확정되면 명령 분류와 관계없이 `ExplicitWaitTime` 검사 대상에서 제외한다.
- 분류 미확정 행에 명시 키가 있으면 기존 분류 사유를 유지한다. 키 유무를 정할 수 없으면 `DocumentInput`의 판독 사유를 남긴다.
- 회귀 시험 4개를 추가하고 접점 문서 14절의 대상 범위를 맞췄다. 변경은 허용된 3개 파일뿐이며 작업 트리는 깨끗하다.

## 수용 기준별 근거

1. `tests/checks.rs::unknown_command_without_wait_time_is_not_a_check_target`: 리뷰의 두 행과 `fixtures/relations.rs::snapshot()`으로 waitTime 항목 없음, 집계 `{applies: 0, does_not_apply: 0, cannot_check: 0}`을 직접 단정한다. 빈 Params, `-`, 다른 키, 값에만 waitTime 문자열이 있는 경우와 catalog 미제공도 확인한다.
2. `unknown_command_with_explicit_wait_time_keeps_classification_reason`: `FakeUnknown`의 `waitTime=0`, 양수, 빈 값, 미정 값, 중복 키, 다른 깨진 항목과의 공존에서 `Undetermined(CommandMissing)`와 검사 불가 1개를 단정한다. 값으로 Wait 분류를 추측하지 않는다.
3. `unknown_wait_time_presence_preserves_document_reading_reason`: 실제 `Document::from_text`와 `Params::lookup`을 거친 뒤 다음 기대값을 손으로 지정했다. 판독 불가와 명시 키의 분류 불가 사유가 구분되고 행 ID·Studio 출처·Params 가정 근거가 보존된다.
   - `broken`: `InvalidParamPair`.
   - `WaitTime=0` 및 `waitTime=0;WaitTime=1`: `ParamKeyCase`.
   - 컬럼이 부족한 `1,1,FakeUnknown`: `MalformedRow`.
   - 위 경우 모두 실제 판독에서 `ParamLookup::Unresolved`가 나왔다. 반면 `waitTime=-`나 `waitTime=0;broken`은 값 또는 다른 항목이 불명이어도 키 자체는 읽히므로 기존 분류 사유를 유지한다. 동일 철자 중복도 키 존재는 확인되므로 분류 사유를 유지한다. 키 표기 규칙을 새로 정하지 않았다.
4. 기존 `explicit_wait_conditions_distinguish_match_nonmatch_unknown_and_absent`를 변경 없이 통과했다. Wait의 해당함·해당하지 않음·검사 불가·대상 아님이 유지된다. `known_action_and_expect_are_not_wait_time_check_targets`는 알려진 Action·Expect에서 키 없음·0·양수·대소문자 후보·깨진 Params 모두 대상이 아님을 확인한다.
5. 기존 기대값은 한 곳만 바꿨다. 상세 전후와 이유는 아래 접점 절에 있다. 그 밖의 기존 시험 기대값은 그대로이며 전체 gate가 통과했다.
6. 1~3의 시험은 구현 수정 전에 추가했다. 수정 전 gate에서 1의 집계가 0/0/1로 나와 기대 0/0/0과 달라 실패했다. 3도 `CommandMissing`과 기대 `DocumentInput(InvalidParamPair)`가 달라 실패했다. 아래 원문 출력에 남겼다. 수정 후 9개 checks 시험이 모두 통과했다.
7. `docs/interfaces/hbs_plan.md` 14절에 분류와 무관한 키 없음 제외, 명시 키의 분류 사유, 키 유무 불명의 문서 판독 사유, 같은 판독기 사용과 알려진 Action·Expect 제외를 명시했다.
8. 최종 gate exit 0, PASS. 형식·clippy·워크스페이스 전체 시험·의존성/라이선스·변경 경로 검사 통과. Cargo.toml/Cargo.lock과 공개 타입·시그니처 변경 없음.

## 설계 결정과 이유

- `checks_for_plan`의 기존 Wait 전용 키 조회를 분류 분기 앞의 공통 조회로 옮겼다. 직접 대기가 쓰는 `Params::lookup("waitTime")`을 그대로 사용하므로 별도 키 판독 구현이 없다.
- `Missing`만 제외한다. `Unique`와 `Ambiguous`는 명시 키가 존재하므로 분류 미확정 사유를 유지하고, `Unresolved`는 키 유무부터 확정할 수 없어 문서 판독 사유를 보존한다. 이는 문서 03 §3 L48의 명시한 waitTime 범위와 T031의 세 가지 상태에 따른 것이다.
- 분류 미확정 결과에도 Params 판독의 기존 가정 근거를 이어 붙인다. 원래 분류와 이유는 `plan.rows[].classification`에 그대로 있으며 자원·context·증거·계획 계산에는 손대지 않았다.

## gate 출력

두 번 모두 `.\ops\env.ps1` 환경 확인 뒤 지시된 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T031-plan-waittime-scope\brief.md`를 실행했다. cargo는 한 번에 하나만 실행했다.

수정 전: 회귀 시험만 추가한 상태. 예상한 회귀 실패로 gate exit 1. 해당 시험 묶음과 실패 부분 원문:

```text
     Running tests\checks.rs (target\debug\deps\checks-562b1f3d53f3208c.exe)

running 9 tests
test unknown_command_without_wait_time_is_not_a_check_target ... FAILED
test relation_order_keys_and_unplaced_reasons_are_forwarded_exactly ... ok
test unknown_wait_time_presence_preserves_document_reading_reason ... FAILED
test unknown_roles_block_graph_claims_and_remain_visible_without_any_links ... ok
test document_02_same_slot_reference_is_uncheckable_not_missing_definition ... ok
test supplied_graph_conditions_preserve_candidate_certainty_and_source ... ok
test unknown_command_with_explicit_wait_time_keeps_classification_reason ... ok
test known_action_and_expect_are_not_wait_time_check_targets ... ok
test explicit_wait_conditions_distinguish_match_nonmatch_unknown_and_absent ... ok

failures:

---- unknown_command_without_wait_time_is_not_a_check_target stdout ----

thread 'unknown_command_without_wait_time_is_not_a_check_target' (43764) panicked at crates\hbs_plan\tests\checks.rs:129:5:
assertion `left == right` failed
  left: CheckSummary { applies: 0, does_not_apply: 0, cannot_check: 1 }
 right: CheckSummary { applies: 0, does_not_apply: 0, cannot_check: 0 }

---- unknown_wait_time_presence_preserves_document_reading_reason stdout ----

thread 'unknown_wait_time_presence_preserves_document_reading_reason' (65232) panicked at crates\hbs_plan\tests\checks.rs:242:9:
assertion `left == right` failed: 1,1,FakeUnknown,broken,0,fake

  left: Undetermined([Issue { row: Some(RowId(1)), reason: CommandMissing }])
 right: Undetermined([Issue { row: Some(RowId(1)), reason: DocumentInput(InvalidParamPair) }])
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    unknown_command_without_wait_time_is_not_a_check_target
    unknown_wait_time_presence_preserves_document_reading_reason

test result: FAILED. 7 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `-p hbs_plan --test checks`
[gate] FAIL [tests]: cargo failed (exit 101)
```

수정 후: checks 시험 출력 원문:

```text
     Running tests\checks.rs (target\debug\deps\checks-562b1f3d53f3208c.exe)

running 9 tests
test document_02_same_slot_reference_is_uncheckable_not_missing_definition ... ok
test supplied_graph_conditions_preserve_candidate_certainty_and_source ... ok
test relation_order_keys_and_unplaced_reasons_are_forwarded_exactly ... ok
test unknown_roles_block_graph_claims_and_remain_visible_without_any_links ... ok
test unknown_command_with_explicit_wait_time_keeps_classification_reason ... ok
test unknown_wait_time_presence_preserves_document_reading_reason ... ok
test unknown_command_without_wait_time_is_not_a_check_target ... ok
test known_action_and_expect_are_not_wait_time_check_targets ... ok
test explicit_wait_conditions_distinguish_match_nonmatch_unknown_and_absent ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

최종 gate 마지막 부분 원문(exit 0):

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-267d92fd2b9b4ed7af750b474db9557f.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 3 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 접점 6의 `ExplicitWaitTime` 대상과 분류 미확정 행의 사유만 변경했다. 공개 표면의 모양은 같다. 기존 `fixtures/relations.rs::snapshot()`을 그대로 사용한다.
- 기존 시험 변경 한 곳: `unknown_roles_block_graph_claims_and_remain_visible_without_any_links`의 `1,1,FakeUnknown,,0,fake` 입력.
  - 전: ExplicitWaitTime, ActiveResource, ReferenceBeforeDefinition 각각 검사 불가 1개.
  - 후: ExplicitWaitTime 집계 0/0/0, 나머지 둘은 검사 불가 1개 그대로.
  - 이유: waitTime 키가 없는 행을 분류 이유만으로 검사 불가 대상으로 세는 것이 이번 F1이다. 따라서 그 결함을 기대하던 단정만 바로잡았다. `has_unchecked()`는 자원·참조 때문에 여전히 참이다.

## 지시서와 다른 점, 남은 것

없음. 기준 커밋 `52910a1c889b02a5fb1bb5ac34527df0fbf68daf`에서 지정 브랜치를 만들었다. 기준 커밋의 AGENTS.md는 Instruction-Rev 9이며 이를 읽고 수행했다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 의존성·lock 변경과 외부에서 가져온 코드가 없다.

## "연동 미검증"으로 둔 가정

새 가정과 가정 대장 추가 제안은 없음. 기존 HC-056·HC-189, Params 판독 및 catalog 공급 근거를 유지한다. Q-43의 대소문자·중복·표기 규칙은 미정 그대로다. 실제 hilbench의 분류 불명 행 처리를 가정하지 않았으며 결과의 출처는 Studio다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T031 r1: D:\hbstudio-wt\coord\tasks\T031-plan-waittime-scope\brief.md를 읽고 수행
