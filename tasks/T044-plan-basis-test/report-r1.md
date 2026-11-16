# T044 r1 보고
- Instruction-Rev: 9
- task: T044-plan-basis-test | round: 1 | status: done
- branch: task/T044-plan-basis-test | commit: 9440376284208acbb8aec28d0cbe9272c2de715b | gate: PASS

## 변경 요약

- `crates/hbs_plan/tests/observation_basis.rs`: 대기 성격 미제공인 단일 직접 Wait, Action+Expect, 분류 미제공 슬롯의 관측 근거를 검증하는 시험 3개를 추가했다. `rules`, `assumptions`, `catalog_evidence` 각각의 길이와 기대 항목별 정확히 1회 존재를 함께 비교하므로 추가·누락·중복 항목을 모두 거부한다.
- `crates/hbs_plan/tests/conditional_wait.rs`: 미확정 상한을 확인하던 10개 호출 지점을 단일 `Issue { row: Some(row.id), reason }` 전체 비교로 강화했다. 값/키 실패 표의 기존 정확 비교는 유지했다.
- 제품 소스, fixture, 매니페스트, lock과 보호 경로 변경은 없다. 기존 기대값 변경이나 단정 약화도 없다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | `direct_wait_without_supplied_behavior_has_exact_observation_basis`, `action_expect_without_supplied_behavior_has_exact_observation_basis`, `unclassified_without_supplied_behavior_has_exact_observation_basis`. 세 목록의 전체 구성과 중복을 검증한다. 값도 각각 계획 100ms, 300ms, 분류 미제공에 의한 미확정으로 확인한다. |
| 2 | W13을 적용하면 위 3개가 전부 실패한다. 아래에 실패 이름·메시지와 복원 직후 status를 기록했다. 임시 제품 변경은 원래 바이트로 복원했고 제품 diff는 없다. |
| 3 | `assert_maximum_reason`으로 상한의 모든 기존 포함 검사 10곳을 정확 비교로 바꿨다. `maximum_value_and_key_failures_are_distinct_without_window_fallback`의 22개 실패 입력은 기존부터 단일 Issue 정확 비교이며 그대로다. 문서상 이 상한 사례들의 복수 이유 예외는 없다. |
| 4 | 지정 base와의 최종 변경은 시험 파일 2개뿐이다. 전체 gate PASS, 제품 소스/매니페스트/lock 변경 없음, 커밋 후 worktree clean. |

W13 재현은 `crates/hbs_plan/src/window.rs`의 슬롯별 행 순회에서 `basis.merge(&row.window.basis);` 바로 뒤에 `basis.merge(&row.wait_behavior.basis);`를 무조건 수행하도록 한 줄 추가했다. 기존 Conditional 분기는 그대로 둬 모든 행의 대기 성격 근거가 들어가는 변이를 만들었다. 한 번에 cargo 하나만 PowerShell에서 직접 실행했다.

실행 명령: `cargo test --locked -p hbs_plan --test observation_basis -j 4`. 종료 코드 101. 최종 시험 구현에서의 실패 출력 중 시험 이름과 assertion 메시지 원문:

```text
---- action_expect_without_supplied_behavior_has_exact_observation_basis stdout ----
observation basis must contain exactly the documented entries once each
actual: Basis { rules: [FileRowOrder, CatalogClassification, WindowTimeInput, CatalogWaitBehavior, ActionMaximum], assumptions: ["HC-149", "HC-146", "HC-147", "HC-187", "HC-213", "HC-151"], catalog_evidence: [Unverified(UnverifiedBasis { first: ContractId("HC-188"), additional: [] }), Unverified(UnverifiedBasis { first: ContractId("HC-159"), additional: [] }), Unverified(UnverifiedBasis { first: ContractId("HC-154"), additional: [] })] }
expected: Basis { rules: [FileRowOrder, CatalogClassification, WindowTimeInput, ActionMaximum], assumptions: ["HC-149", "HC-146", "HC-147", "HC-187", "HC-151"], catalog_evidence: [Unverified(UnverifiedBasis { first: ContractId("HC-188"), additional: [] }), Unverified(UnverifiedBasis { first: ContractId("HC-159"), additional: [] }), Unverified(UnverifiedBasis { first: ContractId("HC-154"), additional: [] })] }
---- unclassified_without_supplied_behavior_has_exact_observation_basis stdout ----
observation basis must contain exactly the documented entries once each
actual: Basis { rules: [FileRowOrder, CatalogClassification, WindowTimeInput, CatalogWaitBehavior], assumptions: ["HC-149", "HC-146", "HC-147", "HC-187", "HC-213"], catalog_evidence: [Unverified(UnverifiedBasis { first: ContractId("HC-188"), additional: [] }), Unverified(UnverifiedBasis { first: ContractId("HC-159"), additional: [] })] }
expected: Basis { rules: [FileRowOrder, CatalogClassification, WindowTimeInput], assumptions: ["HC-149", "HC-146", "HC-147", "HC-187"], catalog_evidence: [Unverified(UnverifiedBasis { first: ContractId("HC-188"), additional: [] }), Unverified(UnverifiedBasis { first: ContractId("HC-159"), additional: [] })] }
---- direct_wait_without_supplied_behavior_has_exact_observation_basis stdout ----
observation basis must contain exactly the documented entries once each
actual: Basis { rules: [FileRowOrder, CatalogClassification, WindowTimeInput, CatalogWaitBehavior, ExplicitDirectWait, SingleWaitCycle, ActionMaximum], assumptions: ["HC-149", "HC-146", "HC-147", "HC-153", "HC-187", "HC-213", "HC-150", "HC-189", "HC-151"], catalog_evidence: [Unverified(UnverifiedBasis { first: ContractId("HC-188"), additional: [] }), Unverified(UnverifiedBasis { first: ContractId("HC-159"), additional: [] }), Unverified(UnverifiedBasis { first: ContractId("HC-154"), additional: [] })] }
expected: Basis { rules: [FileRowOrder, CatalogClassification, WindowTimeInput, ExplicitDirectWait, SingleWaitCycle, ActionMaximum], assumptions: ["HC-149", "HC-146", "HC-147", "HC-153", "HC-187", "HC-150", "HC-189", "HC-151"], catalog_evidence: [Unverified(UnverifiedBasis { first: ContractId("HC-188"), additional: [] }), Unverified(UnverifiedBasis { first: ContractId("HC-159"), additional: [] }), Unverified(UnverifiedBasis { first: ContractId("HC-154"), additional: [] })] }
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`finally`에서 미리 읽은 원본 바이트 배열을 그대로 다시 기록하고, 복원한 파일 바이트와 원본 배열을 비교해 일치함을 확인했다. `git diff --exit-code -- crates/hbs_plan/src`는 0이었다. 복원 직후 `git status --short` 출력:

```text
 M crates/hbs_plan/tests/conditional_wait.rs
?? crates/hbs_plan/tests/observation_basis.rs
```

그 뒤 제품 소스가 복원된 상태의 전체 gate가 신규 3개 및 조건 대기 9개를 포함하여 통과했다.

## 설계 결정과 이유

1. 기대 항목은 `docs/interfaces/hbs_plan.md` §3·4·5·6·6.1·8과 가정 대장으로 정했다. 계산 결과에서 기대 basis를 복사하거나 행의 실제 basis들을 합쳐 기대값을 만드는 방식은 쓰지 않았다. 명령 공급은 4개 가짜 이름과 명시적인 `NotProvided`이며 시험 문서는 각각 1·3·1행이다.
2. 공통 근거는 슬롯 소속/파일 순서(HC-149), CSV·헤더 판독(HC-146/147), 분류 조회, WindowTime 판독(HC-187)이다. 직접 Wait에는 Params/정수 판독(HC-150/189), 제한된 단일 Wait cycle(HC-153), Action 유효 시간(HC-151)을 더한다. Action+Expect에는 HC-151을 더하며 분류 미제공에는 관측 최댓값 규칙을 더하지 않는다. 값 기대는 문서 03 §3 L43~L45와 §1 L14·L19~L20에 따른다.
3. 공급 근거는 계산 가정과 별도다(접점 §3, 가정 대장 §17). 조회 HC-188, 가짜 이름 공급 HC-159와 분류 공급 HC-154를 `Evidence::Unverified`로 그대로 비교한다. 분류가 미제공인 행에는 HC-154 공급 근거가 없다. 대기 성격이 미제공이므로 HC-213, 조건 상한·cycle 근거를 관측에 추가하지 않는다(접점 §5·6.1).
4. 문서만으로 정할 수 없는 부분은 basis 항목의 구체적인 상대 순서다. 접점 §3은 처음 사용 순서를 보존한다고 하지만, 계산에서 분류 전체를 먼저 순회할지 등의 내부 순회 절차는 정하지 않는다. 따라서 이번 신규 시험은 세 목록의 정확한 전체 구성과 중복 제거를 검증하고, 예를 들어 HC-153과 HC-187 중 무엇을 먼저 쓰는지까지 고정하지 않는다. 필요한 근거 항목 자체에 문서로 정할 수 없는 항목은 없다.
5. 행의 상한에는 이 사례별로 원인 하나만 기대하지만 슬롯에는 복수 이유가 정당하다. 분류 미제공+Conditional은 `ClassificationNotProvided`와 `ConditionalWaitCycleUnspecified`가 함께 남는다. Wait+Conditional은 불일치·cycle 미정·기존 Wait 합성 미정이 함께 생길 수 있다(접점 §5·6·6.1·7). 기존 슬롯용 `assert_reason`은 유지하고 상한에만 단일 이유 helper를 적용했다.

## gate 출력

지정 명령을 자기 worktree의 PowerShell에서 직접 실행했다. 종료 코드 0. 아래는 마지막 dependencies/paths 요약부 원문이며 gate 실패 부분은 없다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-51fcc35acb4441bfaa1220494540de25.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

## 접점

없음. 공개 표면이나 공유 fixture 변경 없음.

## 지시서와 다른 점, 남은 것

없음. 문서상 구체적인 basis 순서의 한계는 설계 결정 4에 적었다. W13 이외 제품 변경은 하지 않았고 해당 임시 변경도 원복했다. 커밋 후 `git status --porcelain=v1` 출력은 비어 있다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 외부 코드 도입 없음.

## "연동 미검증"으로 둔 가정

새 가정이나 추가 제안 없음. HC-213·HC-214의 실제 공급 통로·단위·표기·범위는 기존대로 연동 미검증이며, 이번 시험 통과를 실제 hilbench 검증으로 주장하지 않는다. 시험의 HC-159·HC-154와 조회 HC-188도 `Evidence::Unverified`로 비교한다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T044 r1: D:\hbstudio-wt\coord\tasks\T044-plan-basis-test\brief.md를 읽고 수행
