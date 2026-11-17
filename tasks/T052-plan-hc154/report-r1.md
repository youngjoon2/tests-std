# T052 r1 보고
- Instruction-Rev: 10
- task: T052-plan-hc154 | round: 1 | status: done
- branch: task/T052-plan-hc154 | commit: 07969be3d4a131df1a62ad63e7b02ebaa721b8ea | gate: PASS

## 변경 요약

- `row.rs::classify`에서 `CatalogClassification`을 적용할 때 계산 가정 HC-154를 싣는다. 이름 판독·조회 전에 추가하므로 분류·조회가 미확정인 경우에도 남는다. 기존 근거 병합을 통해 해당 사실에 한 번씩 전달된다.
- `tests/support/basis.rs`의 T052 한정 허용을 없애고 `assert_basis`로 이름을 바꿨다. 기존 시험의 완전한 기대값을 그대로 검사한다.
- 접점 문서의 3.3절만 삭제했다. 3절·3.1절·3.2절의 약속, 공개 Rust 표면, 계산값·다른 규칙·다른 가정·공급 근거는 바꾸지 않았다.
- `classification_basis.rs`에 문서가 정한 전달·제외 범위의 회귀 시험을 추가했다.

## 수용 기준별 근거

| 기준 | 결과와 근거 |
|---|---|
| 1 | 기존 T045/T044 8개 시험과 새 `classification_basis.rs` 5개 시험이 분류·직접 대기·조건 상한·슬롯·관계·증거 표현/검사 불가/판정·Studio 검사·편집 영향의 HC-154를 확인한다. 새 시험은 사실별 1회 포함을 명시적으로 단정한다. 미제공·Other·catalog 부재·명령 누락·모호 조회도 포함한다. |
| 2 | `independent_facts_exclude_classification_even_when_the_supplier_has_known_values` 및 미확정 시험이 실행 순서·WindowTime·대기 성격·증거 종류 `kind`에 HC-154와 분류 규칙이 모두 0회임을 단정한다. 기존 실행 순서의 정확한 전체 근거 집합도 유지한다. |
| 3 | 문서 3.3절과 `assert_basis_with_t052_gap` 분기·호출·주석을 제거했다. T045/T044의 전체 기대 목록을 수정하지 않고 정확 집합과 중복 금지를 그대로 검사한다. |
| 4 | 아래 누락·혼입 변이 모두 exit 101로 실패했고 제품 파일을 원래 바이트로 복구했다. |
| 5 | 아래에 기존 시험 8개를 모두 열거했다. 기대 목록 변경 없음, 유효 검사 강화는 HC-154 하나뿐임을 기준 커밋과 대조했다. |
| 6 | 제품 소스는 `crates/hbs_plan/src/row.rs` 한 줄만 변경했다. 매니페스트·lock·다른 모듈 변경 없음. 최종 gate 결과는 아래 원문에 기록한다. |

새 시험의 문서 근거와 범위:

| 시험 | 문서에서 정한 기대 |
|---|---|
| `unknown_classification_and_lookup_failures_keep_the_assumption_in_dependent_facts` | §3·3.2·7·10·13·14: 다섯 미확정 상황에서 분류·상한·슬롯·CannotCheck·역할 미확정·세 Studio 검사에 HC-154가 한 번 남고, 독립 사실에는 없다. |
| `conditional_maximum_retains_classification_basis_even_when_the_class_is_unknown` | §3.2·6.1: 분류 미제공·Other·Action·Expect·Wait 모두 상한의 분류 근거를 보존한다. Wait와 Conditional의 불일치 직접 대기에도 남는다. |
| `relation_events_links_groups_and_studio_checks_each_retain_classification_basis` | §3.2·10·14: 이벤트 key/position, 자원·context 연결 key/state, 같은 슬롯 순서 미확정 그룹, 관계 검사로 전달한다. |
| `independent_facts_exclude_classification_even_when_the_supplier_has_known_values` | §3.2·6.1·13: 실행 순서·WindowTime·독립 대기 성격·kind에서는 제외하고, 증거 표현·판정·분류 불일치 CannotCheck에는 포함한다. |
| `every_edit_impact_retains_the_classification_basis_of_its_compared_facts` | §3.2·11: 실제 비교한 다섯 종류 편집 영향과 WaitLocation은 입력 분류 근거를 보존한다. |

추가 시험 첫 실행은 새 시험이 Params 편집에 `Edit::SetCell`을 사용하여 `UnsupportedColumn(Params)`로 실패했다(4 passed, 1 failed). 기존 공개 접점의 `Edit::SetParamValue`로 시험 입력을 만드는 부분만 고쳤다. 기대 단정·제품 코드는 변경하지 않았고, 재실행은 5 passed, 0 failed다.

### 기존 시험의 기대 변경 확인

기대 목록 자체를 바꾼 기존 시험은 없다. T045 r2에서 이미 HC-154를 포함한 목록을 선언했으므로 이번에는 공유 비교 함수의 HC-154 누락 허용만 삭제했다. 아래 8개 시험 모두 **분류 근거의 HC-154를 필수로 검사하는 것 외에는 기대가 동일**하다. 함수 이름과 주석을 제외한 두 시험 파일의 본문을 기준 커밋과 비교하여 일치함을 확인했다. `rules`, 다른 `assumptions`, `catalog_evidence`, 결과값, 행 목록의 단정은 그대로다.

| 파일 | 시험 | 확인 |
|---|---|---|
| `basis_contract.rs` | `classification_assumption_is_independent_of_supplier_evidence` | HC-154 누락 허용만 제거. 이름의 `_with_t052_gap` 접미사 삭제. |
| `basis_contract.rs` | `direct_wait_basis_tracks_only_the_selected_time_source` | HC-154 누락 허용만 제거. |
| `basis_contract.rs` | `execution_and_action_order_have_separate_exact_bases` | Action 순서의 HC-154 누락 허용만 제거. 실행 순서의 제외 기대 유지. |
| `basis_contract.rs` | `evidence_shapes_and_judgment_keep_exact_direct_bases` | 표현·판정의 HC-154 누락 허용만 제거. |
| `basis_contract.rs` | `studio_wait_checks_preserve_exact_basis_for_each_outcome` | HC-154 누락 허용만 제거. |
| `observation_basis.rs` | `direct_wait_without_supplied_behavior_has_exact_observation_basis` | HC-154 누락 허용만 제거. |
| `observation_basis.rs` | `action_expect_without_supplied_behavior_has_exact_observation_basis` | HC-154 누락 허용만 제거. |
| `observation_basis.rs` | `unclassified_without_supplied_behavior_has_exact_observation_basis` | HC-154 누락 허용만 제거. |

### 요구된 변이 시험

각 변이 전에 해당 제품 파일의 바이트 배열을 보관하고, `finally`에서 복구한 뒤 전체 바이트 동일성을 확인했다. 두 번 모두 `RESTORED_BYTES=PASS`다. 변이 실행은 PowerShell에서 아래 명령으로 직렬 수행했다. 스크립트와 기록은 `target/T052/r1/` 아래이며 커밋에 넣지 않았다.

```text
cargo test -j 4 --locked -p hbs_plan --test basis_contract --test observation_basis --no-fail-fast
```

| 변이 | 임시 변경 | 결과와 실패한 시험 |
|---|---|---|
| 누락 | `src/row.rs::classify`의 `basis.assume("HC-154")` 제거 | exit 101, 위 표의 8개 시험 모두 실패. 분류 미제공 관측도 실패한다. |
| 혼입 | `src/calculate.rs`의 `NumericSlotOrder` 직후 `basis.assume("HC-154")` 추가 | exit 101, `basis_contract::execution_and_action_order_have_separate_exact_bases`만 실패. 나머지 7개 통과. |

누락 변이의 대표 실패 원문:

```text
---- classification_assumption_is_independent_of_supplier_evidence stdout ----
assumptions must contain exactly the documented entries (unordered)
actual: ["HC-146", "HC-147"]
expected: ["HC-146", "HC-147", "HC-154"]
```

혼입 변이의 실패 원문:

```text
---- execution_and_action_order_have_separate_exact_bases stdout ----
assumptions must contain exactly the documented entries (unordered)
actual: ["HC-154", "HC-149", "HC-146", "HC-147"]
expected: ["HC-146", "HC-147", "HC-149"]
```

## 설계 결정과 이유

1. 계산 가정은 공급 Evidence에서 복사하지 않고 분류 규칙을 적용하는 한 곳에서 추가한다. 접점 6 §3의 HC-154·HC-190·HC-213 구분과 동일하며 공급자가 Confirmed나 다른 HC를 주는 경우도 포함한다.
2. 분류 판독이 실패해도 규칙을 적용했다는 근거는 필요하므로 실패 가능한 이름·catalog 조회보다 앞에서 추가한다(§3·3.2).
3. 기존 `Basis::merge`·`assume`의 중복 제거를 사용한다. 관계·증거·검사·편집 영향의 전달 경로를 새로 만들거나 전체 사실에 일괄 추가하지 않는다. 간접 참조의 근거를 복제하지 않는다.
4. 제품 변경은 `src/row.rs` 한 줄이다. 근거를 전달하는 코드와 공개 인터페이스의 형태는 유지한다. 문서와 어긋나는 별도 전달 경로는 발견하지 않았다.

## gate 출력

자기 worktree에서 `. .\ops\env.ps1`로 Rust 1.98.1 MSVC를 확인한 뒤 실행했다. cargo는 한 번에 하나만 실행했다.

```text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T052-plan-hc154\brief.md
```

전체 시험 489개 통과, 실패 0, ignored 0. hbs_debug를 포함한 워크스페이스 시험도 통과했다. gate exit 0.

```text
Running tests\basis_contract.rs (target\debug\deps\basis_contract-89920952a19eb75c.exe)

running 5 tests
test classification_assumption_is_independent_of_supplier_evidence ... ok
test execution_and_action_order_have_separate_exact_bases ... ok
test direct_wait_basis_tracks_only_the_selected_time_source ... ok
test studio_wait_checks_preserve_exact_basis_for_each_outcome ... ok
test evidence_shapes_and_judgment_keep_exact_direct_bases ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

Running tests\classification_basis.rs (target\debug\deps\classification_basis-cd57d616a9f490c8.exe)

running 5 tests
test independent_facts_exclude_classification_even_when_the_supplier_has_known_values ... ok
test relation_events_links_groups_and_studio_checks_each_retain_classification_basis ... ok
test conditional_maximum_retains_classification_basis_even_when_the_class_is_unknown ... ok
test unknown_classification_and_lookup_failures_keep_the_assumption_in_dependent_facts ... ok
test every_edit_impact_retains_the_classification_basis_of_its_compared_facts ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Running tests\observation_basis.rs (target\debug\deps\observation_basis-e5b1039b01719742.exe)

running 3 tests
test unclassified_without_supplied_behavior_has_exact_observation_basis ... ok
test action_expect_without_supplied_behavior_has_exact_observation_basis ... ok
test direct_wait_without_supplied_behavior_has_exact_observation_basis ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Running tests\rule_documentation.rs (target\debug\deps\rule_documentation-d43aa2af702e636c.exe)

running 1 test
test rule_table_covers_every_variant_and_exact_reference ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-e20b4e6f30b64fc191b945d1278fe42d.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

실행 계획 접점 6의 기존 §3·3.2 약속에 제품 동작을 맞췄다. Rust 공개 표면과 공유 fixture 변경은 없다. 문서 변경은 아래 3.3절 삭제뿐이다. 기준 커밋에서 이 절만 제거한 문서가 최종 파일과 같은지 확인했다. 다른 절에 3.3절을 가리키는 문장은 없었다.

전 — 삭제한 절의 전체 원문:

```markdown
### 3.3 알려진 어긋남 — T052

현재 제품의 분류 계산은 `CatalogClassification`을 싣지만 HC-154를 `assumptions`에 싣지 않는다. 따라서 행 `classification`과 그 분류 근거를 전달받는 직접 대기, 조건 대기 상한, 슬롯의 Action 순서·관측, 관계, 증거 표현·검사 불가·판정, Studio 검사, 편집 영향의 해당 사실에서도 계산 가정 HC-154가 빠진다. 분류 자체가 미확정인 경우도 포함한다. 분류 근거를 쓰지 않는 실행 순서·WindowTime·증거 종류 `kind` 자체에 HC-154를 추가하라는 뜻은 아니다.

이 어긋남 때문에 `assumptions`의 가정 행으로 계산 근거를 그리는 화면은 그 사실이 HC-154에 기댄다는 것을 보이지 못한다. 공급 분류가 `Evidence::Confirmed`이거나 다른 HC의 `Evidence::Unverified`이면 공급 근거에서도 HC-154를 얻을 수 없고, `CatalogClassification.reference()`의 글자에만 남는다. 공급 근거에 HC-154가 있더라도 계산 가정의 누락을 대신한 것으로 보지 않는다.

이는 위 약속의 예외나 HC-154 부재를 보장하는 동작이 아니다. 제품 코드와 관련 시험의 정정은 후속 작업 T052에서 수행한다. T045의 시험에서 현재 누락을 다루는 자리는 T052의 알려진 어긋남임을 명시하고, HC-154가 추가되는 정정을 정상 계약의 실패로 고정하지 않는다. 다른 사용한 가정의 누락, 사용하지 않은 가정의 혼입, 근거 목록의 중복은 계속 계약 위반이다.
```

후 — 해당 절 전체 삭제. 대체 문장 없음. 앞의 이름·alias 조회 문단 다음에 기존 `## 4. 실행 순서와 소속 미확정`이 이어진다. 3절·3.1절·3.2절의 계약 문장은 그대로다.

## 지시서와 다른 점, 남은 것

없음.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 매니페스트·lock 변경과 외부 코드 도입이 없다.

## "연동 미검증"으로 둔 가정

HC-154는 가정 대장의 기존 상태 그대로다. 계산에 사용한 가정을 표시하는 변경이며 실제 hilbench 연동 검증이 아니다. 새 가정 제안이나 대장 상태 변경은 없다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T052 r1: D:\hbstudio-wt\coord\tasks\T052-plan-hc154\brief.md를 읽고 수행
