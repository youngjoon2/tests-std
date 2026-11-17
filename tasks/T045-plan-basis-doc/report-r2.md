# T045 r2 보고
- Instruction-Rev: 10
- task: T045-plan-basis-doc | round: 2 | status: done
- branch: task/T045-plan-basis-doc | commit: dcbca1039d62ef83ad1552acf332fef8f3037de4 | gate: PASS

## 변경 요약

- F1을 수용했다. r1은 공급 근거와 계산 가정을 배타적으로 해석해 HC-154 누락을 계약과 시험에 굳혔다. `CatalogClassification`이 기대는 HC-154를 `assumptions`에 반드시 보존하는 것으로 문서와 모든 해당 기대값을 바로잡았다.
- 문서 3.3절의 **알려진 어긋남 — T052**에 현재 제품의 누락 범위, 근거 화면의 누락, 후속 제품 정정 작업을 분리해 기록했다. 제품 코드는 변경하지 않았다.
- 시험의 기대값은 HC-154를 포함한 완전한 계약이다. `assert_basis_with_t052_gap` 한 곳에서 분류 사실의 현재 HC-154 누락만 임시 허용한다. 존재·부재 어느 쪽도 실패 조건으로 고정하지 않는다. T052 완료 후 이 분기를 지우면 완전한 계약을 그대로 검사한다.
- 공급 분류의 Evidence가 `Confirmed` 또는 다른 HC-190일 때도 계산 가정 HC-154의 기대는 같고 공급 근거는 그대로 별도 보존한다는 시험을 추가했다.

## 수용 기준별 근거

| 기준 | 결과와 근거 |
|---|---|
| 1·7 | 문서 3절은 공급 Evidence와 계산 가정이 독립적임을 HC-154·190·213에 일관되게 적용한다. 3.1절 분류 규칙과 3.2절의 분류 사용 예 네 행에 HC-154를 명시했다. 분류를 쓰지 않는 실행 순서와 증거 종류 kind는 추가 대상이 아니다. 3.3절의 알려진 어긋남은 계약과 구분되어 있다. |
| 2·5 | T044 관측 세 시험과 `basis_contract.rs`의 직접 대기·Action 순서·증거 표현/판정·검사 기대에 HC-154를 명시했다. 순서 미보장과 전체 중복 금지, 다른 가정의 정확 집합, rules/catalog_evidence의 정확 집합은 유지한다. |
| 3·9 | V1(쓰지 않은 HC-213 추가)은 관측 시험 둘, V2(HC-153을 어느 곳에서도 싣지 않기)는 시험 다섯에서 실패했다. 아래 변이 결과에 정확한 이름을 적었다. r1의 규칙 교체 검증과 규칙 집합 비교는 바꾸지 않았다. |
| 4 | `rule_documentation.rs::rule_table_covers_every_variant_and_exact_reference` 통과. Rule 표의 34개 갈래와 참조 문자열을 유지했다. |
| 6 | gate PASS, 전체 시험 453개 성공. 제품 소스·매니페스트·lock diff 없음. r2 변경은 허용된 문서와 tests 아래 세 파일뿐이다. |
| 8 | N1(분류 사실에 HC-154 추가)에서 `cargo test -j 4 --locked --no-fail-fast -p hbs_plan` 전체 111개가 통과했다. 실패한 시험은 없으며 제품 정정을 계약 위반으로 고정하지 않는다. 원본 바이트로 복구했다. |

### 변이 결과

세 변이 모두 자기 worktree에서 한 번에 하나씩 적용했고 같은 명령을 직접 실행했다.

```text
cargo test -j 4 --locked --no-fail-fast -p hbs_plan
```

| 변이 | 임시 변경 | 결과 |
|---|---|---|
| N1 | `src/row.rs::classify`의 `CatalogClassification` 규칙 직후 `basis.assume("HC-154")`를 추가 | exit 0. 111 passed, 0 failed. 새 공급 근거 독립성 시험과 기존 T045/T044 시험도 모두 통과. |
| V1 | `src/window.rs::observation`의 `has_action` 분기에서 HC-151 다음에 HC-213 추가 | exit 101. 109 passed, 2 failed. `action_expect_without_supplied_behavior_has_exact_observation_basis`, `direct_wait_without_supplied_behavior_has_exact_observation_basis`가 불필요 HC-213 때문에 실패. 분류 미제공 관측은 Action 분기에 들어가지 않아서 통과한다. |
| V2 | `src/window.rs` 두 곳, `src/relations.rs` 한 곳, `src/impact.rs` 한 곳의 `basis.assume("HC-153")`를 모두 제거 | exit 101. 106 passed, 5 failed. 아래 다섯 시험이 HC-153 누락을 검출. |

V2 실패 시험:

- `basis_contract::execution_and_action_order_have_separate_exact_bases`
- `observation_basis::direct_wait_without_supplied_behavior_has_exact_observation_basis`
- `contract::single_wait_cycle_is_independent_of_explicit_wait_magnitude_and_has_order_basis`
- `contract::wait_examples_keep_direct_wait_and_shared_cycle_separate`
- `relation_order::known_action_and_wait_order_survives_unordered_references`

변이마다 원본 바이트 배열을 보관하고 `finally`에서 복구한 뒤 바이트 동일성을 검사했다. 스크립트·로그는 `target/T045/r2/` 아래에 있다. 최종 gate는 제품 소스 복구 후 실행했다. 변이는 커밋에 없다.

## 설계 결정과 이유

1. HC-154의 계산 가정은 공급 Evidence의 내용이나 검증 상태에서 파생하지 않는다. HC-190·213과 마찬가지로 적용한 규칙 자체가 기대는 가정이다. 따라서 기대 목록에 HC-154를 명시하는 것이 기준이고, 현재 제품이 빠뜨린 사실을 별도로 드러냈다. r1 보고서의 “문서로 정할 수 없는 추가 기대 항목은 없다”는 결론은 이 결함을 놓쳤다.
2. 알려진 결함을 다루는 곳은 `tests/support/basis.rs::assert_basis_with_t052_gap` 한 함수다. rules를 먼저 정확 비교하고, 실제/기대 assumptions의 중복과 대장 상태를 검사한다. 기대 rules에 `CatalogClassification`이 있는 경우 기대 assumptions에 HC-154가 반드시 있어야 한다. 실제에서 누락된 경우에만 그 기대 항목 하나를 임시로 제외한다. 비분류 사실에서 불필요한 HC-154가 나타나거나 HC-154가 중복되면 계속 실패한다.
3. T052 정정 위치는 함수 이름과 주석, 문서 3.3절로 이어져 있다. 후속 작업은 이 함수의 `if expected.rules.contains(&Rule::CatalogClassification)` 분기를 삭제하고 이름을 `assert_basis`로 바꾸면 된다. 호출부의 기대 목록은 이미 HC-154를 포함하므로 다시 고를 필요가 없다. 다른 가정의 허용 예외는 추가하지 않았다.
4. 새 `classification_assumption_is_independent_of_supplier_evidence_with_t052_gap` 시험은 F1의 구체적 실패 조건 두 가지를 사용한다. 가짜 공급자의 Confirmed 주장 또는 HC-190은 catalog_evidence에 그대로 두며 계산 가정 HC-154와 섞지 않는다. 아직 제품 누락을 잡는 회귀 시험으로 완결되었다고 주장하지 않으며 T052 한정 허용을 이름으로 드러낸다.
5. Rule 표의 뜻·실리는 사실 칸의 의미는 기계로 검증할 독립 원천이 없으므로 계속 리뷰 대상으로 둔다(관찰 3). 표의 갈래·참조 대조 시험은 유지했다.

## gate 출력

`. .\ops\env.ps1` 뒤 다음 명령을 PowerShell에서 직접 실행했다. cargo는 한 번에 하나만 실행했다.

```text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T045-plan-basis-doc\brief.md
```

전체 `test result`의 통과 수 합계는 453개(실패 0, ignored 0)다. 이번 시험들의 통과 수가 나오는 부분과 마지막 gate 요약을 원문으로 붙인다.

```text
     Running tests\basis_contract.rs (target\debug\deps\basis_contract-89920952a19eb75c.exe)

running 5 tests
test classification_assumption_is_independent_of_supplier_evidence_with_t052_gap ... ok
test execution_and_action_order_have_separate_exact_bases ... ok
test direct_wait_basis_tracks_only_the_selected_time_source ... ok
test studio_wait_checks_preserve_exact_basis_for_each_outcome ... ok
test evidence_shapes_and_judgment_keep_exact_direct_bases ... ok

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
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-6e42ce28592747c790ceea1e1575dc2d.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

## 접점

실행 계획 접점 6의 문서만 바꿨다. 공개 Rust 표면과 fixture에는 변경이 없다. 아래 “전”은 r1 시작 전 기준 cda7561의 원문, “후”는 r2 최종 원문이다. 3절 전체를 그대로 붙여 r1에서 추가한 미확정 사실에 대한 두 약속과 새 하위 절도 빠지지 않게 했다. r2의 HC-154 변경도 이 후문에 모두 포함된다.

### 3절 전 — r1 시작 전

```markdown
## 3. 계산 근거와 표시

`Basis`는 다음 세 항목을 분리한다. 각 목록은 처음 쓰인 순서이며 같은 항목의 중복을 제거한다.

| 항목 | 의미 |
|---|---|
| `rules: Vec<Rule>` | 계산에서 사용한 규칙. `Rule::reference()`가 문서 절·줄 및 HC ID를 준다. |
| `assumptions: Vec<&'static str>` | 문서 읽기와 Studio 계산에 사용한 HC ID. HC-020처럼 문서 명시 해석도 포함한다. 목록의 존재는 실제 연동 확인을 뜻하지 않는다. |
| `catalog_evidence: Vec<Evidence>` | 조회 비교 정책, 일치한 이름·alias, 공급 분류·대기 성격 등의 근거. 미검증 근거의 HC ID를 보존한다. |

`Outcome::Determined`는 계산 가능한 값이라는 뜻이며 **hilbench에서 확인됨**이 아니다. 모든 시간은 "계획(Studio 계산)"으로 표시하고, `catalog_evidence`에 `Evidence::Unverified`가 있으면 공급값의 "연동 미검증"도 표시한다. 계산 가정과 공급값 검증을 분리하는 것은 가정 대장 §17의 규칙이다. `Evidence::Confirmed`는 공급자의 주장이지 이 모듈의 설치본 검증 결과가 아니다.

행의 분류 근거는 `Catalog::lookup`이 정한다. `CommandKind::Other`의 원문을 버리지 않으며 이름·alias·접두사·lifecycle·effect·KB 본문으로 분류를 메우지 않는다. 하나의 명령에 이름과 alias가 함께 일치해도 catalog가 Unique로 반환하면 그 명령을 쓰고, 서로 다른 명령에 일치하면 후보 인덱스를 모두 남긴다. 인덱스는 `inputs.catalog.commands`의 해당 스냅샷 위치다.
```

### 3절 후 — r2 최종

```markdown
## 3. 계산 근거와 표시

`Basis`는 다음 세 항목을 분리한다. 세 목록 모두 같은 항목의 중복이 없다. 목록의 순서는 약속하지 않으며, 화면은 자기 기준으로 정렬한다. 아래의 포함·제외 규칙은 계산된 값뿐 아니라 미확정 사실에도 적용한다. 미확정에 이르기까지 적용한 판독·조회·계산 규칙과 근거도 사용한 근거다.

| 항목 | 포함하는 것 | 포함하지 않는 것 / 보장하지 않는 것 |
|---|---|---|
| `rules: Vec<Rule>` | 그 사실을 도출하는 데 적용한 아래 표의 규칙 전부. `Rule::reference()`가 문서 절·줄, HC ID와 Studio 결정의 출처를 준다. | 다른 사실에만 적용한 규칙, 입력 상태 때문에 적용하지 않은 분기, 이름에서 추측한 규칙을 더하지 않는다. |
| `assumptions: Vec<&'static str>` | 문서 판독·Studio 계산에서 그 사실이 기댄 HC ID 가운데 가정 대장의 상태가 **가정**인 행 전부. 그 사실에 쓰지 않은 가정 행은 넣지 않는다. | **문서 명시** 행은 `Rule::reference()`로 드러낸다. 그 ID가 이 목록에도 있는지 없는지는 약속하지 않는다. 공급값의 `Evidence`에 있다는 이유만으로 HC ID를 자동 복사하지 않으며, 규칙의 참조에 적힌 HC 전체를 복사하는 목록도 아니다. 공급 근거와 같은 ID라도 계산 자체가 기댄 가정이면 이 목록에도 남긴다. |
| `catalog_evidence: Vec<Evidence>` | 실제 사용한 이름·alias 조회의 비교 정책과 일치 근거, 사용한 공급 분류·역할·증거 종류·대기 성격·키 정보의 근거 전부. `Evidence` 값과 그 안의 미검증 HC ID 목록을 보존한다. | 사용하지 않은 공급 필드나 다른 명령의 근거는 넣지 않는다. 미제공 값의 근거를 만들어 넣거나, 미검증을 확인됨으로 바꾸거나, 문서 판독·Studio 계산의 가정을 공급 근거로 바꾸지 않는다. |

가정 대장 §0의 상태 표를 그대로 사용하며 이 접점이 상태를 재분류하지 않는다. 특히 `assumptions`의 완전성과 정확성은 **가정** 상태 행에 대한 약속이다. 문서 명시 행의 포함 여부가 달라도 그 약속 위반은 아니지만, 포함된 ID를 중복시키면 중복 금지 위반이다. 목록의 존재나 부재는 실제 연동 확인을 뜻하지 않는다.

사실의 근거는 그 사실이 직접 수행한 단계와 이 문서에서 함께 전달하도록 정한 입력 사실의 근거다. 다른 사실에 간접 참조만 두는 경우에는 그 참조를 따라 근거를 읽으며 목록을 전부 복제하지 않는다. 예를 들어 13절의 증거 표현은 공유 관측 근거를 `slot`으로 참조한다. 공급 근거의 HC가 **가정** 상태여도 `catalog_evidence`와 계산 가정의 `assumptions`는 별개 목록이다.

공급된 의미를 기계적으로 읽을 수 있다는 계산 가정은 공급자가 붙인 `Evidence`와 독립적이다. `CatalogClassification`을 적용한 사실은 HC-154에, `CatalogRoles`·`CatalogEvidence`를 적용한 사실은 HC-190에, `CatalogWaitBehavior`를 적용한 사실은 HC-213에 기대므로 해당 ID를 `assumptions`에 싣는다. 값이 미제공이거나 분류·조회가 미확정이어도 적용한 규칙의 가정은 남는다. 공급 근거가 `Evidence::Confirmed`이거나 다른 HC ID를 가진 `Evidence::Unverified`여도 이 계산 가정은 빠지지 않는다. 같은 ID가 공급 근거에도 있으면 두 목록에서 각각의 의미로 보존하며, 한쪽의 존재가 다른 쪽을 대신하지 않는다.

### 3.1 규칙 목록

다음 표는 `Rule`의 모든 갈래다. “실리는 사실”은 규칙을 적용하는 사실을 가리키며, 그 사실의 근거를 함께 전달하는 결과에도 같은 규칙이 남는다. 근거를 합칠 때도 중복은 제거한다. 관측의 네 결정 규칙은 5절의 조건이 충족되어 관측값을 계산할 때 선택한 하나만 실린다.

<!-- rule-reference-table:start -->
| 이름 | 뜻과 이 문서의 단계 | `reference()` | 실리는 사실 |
|---|---|---|---|
| `NumericSlotOrder` | 읽힌 TC#·Sequence의 숫자 순서로 슬롯을 정렬한다(4절). | `문서 03 §1 L8; HC-040, HC-149` | `ExecutionOrder::basis`. 10절의 역할·연결에서 쓰는 숫자 슬롯 순서 근거에도 전달한다. |
| `FileRowOrder` | 슬롯의 행을 파일 순서로 두되 실행 순서는 Action/Wait에만 적용한다(4·10.2절). | `문서 03 §1 L9; HC-041, HC-149` | `ExecutionOrder::basis`, 슬롯 `action_order`와 `observation`. 관계에서 Action/Wait 순서를 사용하는 이벤트의 `position`과 순서 미확정 그룹의 `order`. |
| `CatalogClassification` | HC-154에 기대어 이름 조회에서 공급된 분류만 읽고 미제공·모르는 분류를 유지한다(3·7절). | `interfaces.md 4.6; HC-059, HC-154` | 행 `classification`과 그 분류를 쓰는 직접 대기·상한·슬롯·관계·증거·검사 사실. 이 규칙을 적용하거나 그 근거를 전달받은 사실은 HC-154를 `assumptions`에 보존한다. |
| `WindowTimeInput` | 문서가 판독한 WindowTime 입력을 별도 계획 시간 사실로 읽는다(5절). | `문서 02 §1 L20; HC-187` | 행 `window`. 이를 쓰는 슬롯 `observation`과 WindowTime 출처의 `direct_wait`. |
| `EmptyWindowTimeIsZero` | 빈 WindowTime 또는 빈 값으로 읽힌 dash를 0ms로 해석한다(5절). | `문서 02 §1 L20; HC-020` | 해당 입력의 `window`와 이를 사용하는 시간 사실. 숫자 0 입력에는 적용하지 않는다. |
| `ActionMaximum` | Action이 있고 최대 WindowTime이 양수이면 그 최댓값을 공유 관측으로 삼는다(5절). | `문서 03 §1 L14, L19~L20; HC-043, HC-047, HC-151` | 해당 슬롯 `observation`. 6절의 제한된 단일 Wait 양수 cycle에도 적용한다. |
| `ExpectMaximum` | Expect만 있는 슬롯의 최대 WindowTime을 공유 관측으로 삼는다(5절). | `문서 03 §1 L15; HC-044` | 해당 슬롯 `observation`. |
| `ActionExpectZeroMinimum` | Action 최대값이 0이고 Expect도 있으면 계획 공유 관측을 5ms로 둔다(5절). | `문서 03 §1 L16; HC-045, HC-152` | 해당 슬롯 `observation`. |
| `ActionOnlyZero` | Action 최대값이 0이고 Expect가 없으면 추가 공유 대기를 0ms로 둔다(5절). | `문서 03 §1 L17; HC-046, HC-152` | 해당 슬롯 `observation`. 6절의 제한된 단일 Wait 0 cycle에도 적용한다. |
| `ExplicitDirectWait` | 유일한 명시 waitTime을 직접 대기 값으로 읽는다. 값이 잘못되면 미확정이다(6절). | `문서 03 §3 L42~L48; HC-051, HC-052, HC-056, HC-189` | 해당 Wait 행 `direct_wait`와 이를 쓰는 슬롯 관측·명시 waitTime 검사. |
| `WindowTimeDirectWait` | waitTime 키가 없다고 확인되면 WindowTime을 직접 대기의 출처로 쓴다(6절). | `문서 03 §3 L43; HC-052` | 해당 Wait 행 `direct_wait`와 이를 쓰는 슬롯 관측. |
| `SingleWaitCycle` | 한 행뿐인 Wait 슬롯에 유효한 명시 waitTime이 있을 때 CSV cycle 기여를 제한적으로 사용한다(6절). | `문서 03 §3 L44~L47; HC-053, HC-054, HC-055, HC-153` | 해당 슬롯 `observation`. 직접 대기 자체의 시간 근거는 아니다. |
| `CatalogRoles` | 공급한 자원·context 역할만 읽고 역할 미제공·빈 목록·Other를 구별한다(10절). | `문서 03 §5 L66~L68; HC-068, HC-069, HC-190` | 관계 이벤트의 `key`·`position`, `unknown_roles`와 이를 쓰는 연결·순서 그룹·검사. |
| `ResourceCandidates` | 공급한 시작·종료와 키·순서로 지속 자원 연결 후보 상태를 계산한다(10.2절). | `문서 03 §2 L37~L38, §5 L67~L69; HC-069, HC-070` | `ResourceConnection::state`와 그 상태를 쓰는 검사·편집 영향. |
| `ContextCandidates` | 공급한 정의·참조와 키·순서로 context 연결 후보 상태를 계산한다(10.2절). | `문서 02 §3 L52~L53, L59~L60; HC-071, HC-109` | `ContextConnection::state`와 그 상태를 쓰는 검사·편집 영향. |
| `EditAction` | Action 소속·순서·시간의 편집 영향을 비교한다(11절). | `문서 03 §6 L79; §1 L9, L14, L19~L20` | `ActionOrderOrTime` 영향의 `change`. |
| `EditExpectTime` | Expect 시간 편집 전후의 공유 관측을 비교한다(11절). | `문서 03 §6 L80; §1 L15, L19; HC-047` | `ExpectTime` 영향의 `change`. |
| `EditExpectPlacement` | Expect의 슬롯 소속·파일 위치 변경 영향을 비교한다(11절). | `문서 03 §6 L81; 문서 02 §1 L25; HC-061` | `ExpectPlacement` 영향의 `change`. |
| `EditWait` | Wait의 소속·Action 순서 위치·직접 대기값의 편집 영향을 비교한다(11절). | `문서 03 §6 L82; §3 L42~L43; HC-051, HC-153` | `WaitPlacement` 영향의 `change`. |
| `EditRelations` | 지속 자원·context 후보 연결의 편집 영향을 비교한다(11절). | `문서 03 §6 L83; §5 L67~L69; HC-069` | `PersistentRelations` 영향의 `change`. |
| `ExpectConsumption` | Expect 이동·재정렬에 관측·소비가 달라질 수 있다는 안내와 미확정을 남긴다(11절). | `문서 03 §4 L61~L62; HC-066` | Expect 이동·재정렬이 있는 `ExpectPlacement` 영향의 `change`. |
| `CatalogEvidence` | 공급한 증거 종류를 읽고 미제공·Other를 보존한다(13절). | `문서 03 §4 L55~L60; interfaces.md 4.6; HC-190` | `RowEvidence::kind`와 이를 쓰는 `representation` 또는 `CannotCheck`. |
| `EvidenceEligibility` | Expect에만 증거 표현을 만들고 분류 미확정·종류와 분류 불일치를 구별한다(13절). | `interfaces.md 4.6; T017 결정 3 (Expect only)` | 증거 `representation` 또는 `CannotCheck`. 별도 `judgment`에는 이 표현 자격 규칙을 옮기지 않는다. |
| `ReceptionEvidence` | 수신 증거를 해당 슬롯의 계획 관측 구간으로 표현한다(13절). | `문서 03 §2 L27~L36, §4 L55~L56; HC-060, HC-061, HC-205` | ReceptionWindow로 공급된 Expect의 `representation`. 소속·관측 미확정인 표현에도 남는다. |
| `StateEvidence` | 상태 증거를 계획 관측 끝 부근으로 표현하고 정확한 확보 시점은 정하지 않는다(13절). | `문서 03 §2 L30~L36, §4 L57; HC-062, HC-206` | StateCapture로 공급된 Expect의 `representation`. 소속·관측 미확정인 표현에도 남는다. |
| `StoredEvidence` | 저장 결과를 시간 구간 없는 데이터 연결로 표현한다(13절). | `문서 03 §2 L36, §4 L59; HC-064` | StoredResult로 공급된 Expect의 `representation`. |
| `JudgmentTiming` | 증거 확보와 별개인 판정 완료 시점을 미확정으로 둔다(13절). | `문서 03 §4 L58, §7 L93; HC-063; Q-52` | Expect의 `judgment`. |
| `ExplicitWaitTimeCondition` | 명시 waitTime의 빈 값·0 조건을 Studio에서 검사한다(14절). | `문서 03 §3 L48; HC-056, HC-189; Q-43; T017 결정 2` | `ExplicitWaitTime` 검사의 `fact`. 검사 불가인 대상에도 남는다. |
| `ActiveResourceCondition` | 시작 없는 종료 또는 끝나기 전 재시작의 후보 조건을 Studio에서 검사한다(14절). | `문서 03 §5 L69; HC-072; Q-27; Studio 계산` | `ActiveResource` 검사의 `fact`. 역할 미확정으로 검사 불가인 대상에도 남는다. |
| `ReferenceCondition` | 공급된 context 후보에서 정의 전 참조 조건을 Studio에서 검사한다(14절). | `문서 02 §3 L60, §6 L96; HC-109; Studio 계산` | `ReferenceBeforeDefinition` 검사의 `fact`. 역할 미확정으로 검사 불가인 대상에도 남는다. |
| `CatalogWaitBehavior` | 분류와 독립된 공급 대기 성격·최대 대기 키를 읽는다(6.1절). | `문서 03 §3 L49~L51; HC-059, HC-213; Q-54` | 행 `wait_behavior`, 이를 쓰는 `conditional_wait_maximum`, 공급 성격을 실제로 사용하는 직접 대기·관측. |
| `WaitClassificationCompatibility` | 공급 분류와 대기 성격의 조합을 6.1절의 경계로 해석한다. | `T035 결정 2; hbs_plan.md 6.1; HC-213` | 모든 행의 `conditional_wait_maximum`. 공급 성격 때문에 직접 Wait가 불일치·Other로 미확정이면 그 `direct_wait`에도 남고 관련 관측으로 전달된다. |
| `ConditionalWaitMaximum` | 불일치 없는 Conditional의 공급 키로 최대 대기값을 읽는다(6.1절). | `문서 03 §3 L49, §7 L92; HC-057, HC-214; T035 결정 5` | 해당 행의 `conditional_wait_maximum`. 키·값 판독이 미확정이어도 남는다. |
| `ConditionalWaitCycle` | 조건 대기 공급 행의 cycle 기여를 미확정으로 둔다(6.1절). | `문서 03 §3 L50; HC-058, HC-213; T035 결정 3; Q-54` | Conditional 행이 있는 슬롯의 `observation`. 상한값을 공유 관측값으로 쓰지 않는다. |
<!-- rule-reference-table:end -->

### 3.2 사실 사이의 근거 전달

- 분류 사실은 `CatalogClassification`과 HC-154를 함께 전달한다. 아래에서 분류 근거를 쓴다고 한 사실은 공급 분류의 `Evidence`뿐 아니라 이 계산 가정도 받는다. 분류 자체가 미확정이어도 같다.
- 실행 순서의 근거는 숫자 슬롯 순서, 같은 슬롯 행의 파일 순서 유지와 TC#·Sequence 판독이다(4·8절). 분류·WindowTime·Params를 실행 순서의 근거로 끌어오지 않는다.
- 슬롯 `action_order`는 파일 순서·번호 해석과 슬롯 행의 분류 근거를 쓴다. Wait가 있으면 HC-153이 남는다. `observation`은 여기에 슬롯 행의 WindowTime과 직접 Wait 사실의 근거, 실제 적용한 관측 규칙과 가정을 더한다(5·6절). 대기 성격 미제공만으로 HC-213이나 조건 대기의 규칙·공급 근거를 더하지 않는다. Conditional 공급 또는 명시적 분류 불일치의 근거 전달은 6.1절을 따른다.
- 직접 대기는 Wait 분류·Params 조회의 근거를 사용한다. 유일한 명시값은 `ExplicitDirectWait`와 HC-189, 키 부재는 `WindowTimeDirectWait`와 WindowTime 사실의 근거를 쓴다(6절). 명시값을 쓰면서 사용하지 않은 WindowTime 근거를 더하지 않는다. 공급 성격이 Direct이면 그 공급 근거를 보존하고, 불일치·Other는 6.1절의 근거와 미확정을 남긴다.
- 관계는 사용한 숫자 슬롯 순서·분류·역할·키·이벤트 순서와 연결 후보의 근거를 잇는다(10절). 편집 영향은 비교한 전후 사실의 근거와 해당 편집 규칙을 잇는다(11절).
- 증거 종류 `kind`는 이름 조회·공급 종류의 근거다. 표현·`CannotCheck`는 여기에 분류와 표현 자격의 근거를 잇고, 적용한 표현 규칙의 근거를 더한다. 판정 `judgment`는 분류와 별도 판정 시점 규칙의 근거다. 표현의 공유 관측 근거는 복제하지 않고 같은 슬롯을 참조한다(13절).
- Studio 검사는 검사 대상인 직접 대기·분류 또는 관계 상태·역할 미확정 사실의 근거에 해당 검사 규칙의 근거를 더한다. 분류 미확정인 명시 waitTime 대상도 키를 판단한 Params 판독 근거를 보존한다(14절).

다음은 위 전달 규칙을 세 목록으로 펼친 예다. 현재 CSV 헤더, 읽히는 ASCII 번호와 명령, 숫자 시간·Params를 사용하고 dash·공백·판독 오류는 없다고 둔다. 이름은 유일하게 조회되며 대기 성격은 미제공이다. “조회 근거”는 catalog 비교 정책과 일치한 이름·alias의 공급 `Evidence`이고, “분류/종류 근거”는 해당 필드의 공급 `Evidence`다. 같은 Evidence가 겹치면 한 번만 싣는다. `assumptions` 칸은 **가정** 상태 행만 열거하며 문서 명시 행의 선택적 포함은 세지 않는다.

| 사실 / 입력 | `rules`의 집합 | `assumptions` 중 가정 행의 집합 | `catalog_evidence`의 집합 |
|---|---|---|---|
| 실행 순서 | `NumericSlotOrder`, `FileRowOrder` | HC-146, HC-147, HC-149 | 없음 |
| 직접 Wait / 유일한 명시 양수 waitTime | `CatalogClassification`, `ExplicitDirectWait` | HC-146, HC-147, HC-150, HC-154, HC-189 | 조회 근거, 분류 근거 |
| 증거 종류 `kind` / 공급 종류 있음 | `CatalogEvidence` | HC-146, HC-147, HC-190 | 조회 근거, 종류 근거 |
| 수신 증거 `representation` / Expect + ReceptionWindow | `CatalogEvidence`, `CatalogClassification`, `EvidenceEligibility`, `ReceptionEvidence` | HC-146, HC-147, HC-154, HC-190, HC-205 | 조회 근거, 분류 근거, 종류 근거 |
| 상태 증거 `representation` / Expect + StateCapture | `CatalogEvidence`, `CatalogClassification`, `EvidenceEligibility`, `StateEvidence` | HC-146, HC-147, HC-154, HC-190, HC-206 | 조회 근거, 분류 근거, 종류 근거 |
| 명시 waitTime Studio 검사 / Wait의 유일한 명시 양수 값 | `CatalogClassification`, `ExplicitDirectWait`, `ExplicitWaitTimeCondition` | HC-146, HC-147, HC-150, HC-154, HC-189 | 조회 근거, 분류 근거 |

HC-146·HC-147은 CSV·헤더 판독, HC-149는 번호 판독, HC-150은 Params 판독에서 온다(8절). HC-154는 분류를 기계적으로 공급받는다는 계산 가정이므로 `CatalogClassification`을 적용한 위 사실의 `assumptions`에 남는다. 공급 분류의 미검증 근거에도 HC-154가 있으면 위 표의 “분류 근거” 안에서 별도로 보존한다. 수신·상태 표현에는 관측 계산의 HC-151·HC-152 등을 복제하지 않으며 같은 슬롯의 관측 사실에서 읽는다.

`Rule` 표의 참조 문자열을 포함한 공개 표면 대조와 사실별 근거 집합의 검증은 `crates/hbs_plan/tests/`에 둔다. 전자는 표와 열거형의 누락·추가·참조 차이를, 후자는 적용하지 않은 규칙·가정·공급 근거의 혼입과 적용한 근거의 누락·중복을 검출한다.

`Outcome::Determined`는 계산 가능한 값이라는 뜻이며 **hilbench에서 확인됨**이 아니다. 모든 시간은 "계획(Studio 계산)"으로 표시하고, `catalog_evidence`에 `Evidence::Unverified`가 있으면 공급값의 "연동 미검증"도 표시한다. 계산 가정과 공급값 검증을 분리하는 것은 가정 대장 §17의 규칙이다. `Evidence::Confirmed`는 공급자의 주장이지 이 모듈의 설치본 검증 결과가 아니다.

행 분류에 쓰는 이름·alias의 일치와 그 공급 근거는 `Catalog::lookup`이 정한다. `CommandKind::Other`의 원문을 버리지 않으며 이름·alias·접두사·lifecycle·effect·KB 본문으로 분류를 메우지 않는다. 하나의 명령에 이름과 alias가 함께 일치해도 catalog가 Unique로 반환하면 그 명령을 쓰고, 서로 다른 명령에 일치하면 후보 인덱스를 모두 남긴다. 인덱스는 `inputs.catalog.commands`의 해당 스냅샷 위치다.

### 3.3 알려진 어긋남 — T052

현재 제품의 분류 계산은 `CatalogClassification`을 싣지만 HC-154를 `assumptions`에 싣지 않는다. 따라서 행 `classification`과 그 분류 근거를 전달받는 직접 대기, 조건 대기 상한, 슬롯의 Action 순서·관측, 관계, 증거 표현·검사 불가·판정, Studio 검사, 편집 영향의 해당 사실에서도 계산 가정 HC-154가 빠진다. 분류 자체가 미확정인 경우도 포함한다. 분류 근거를 쓰지 않는 실행 순서·WindowTime·증거 종류 `kind` 자체에 HC-154를 추가하라는 뜻은 아니다.

이 어긋남 때문에 `assumptions`의 가정 행으로 계산 근거를 그리는 화면은 그 사실이 HC-154에 기댄다는 것을 보이지 못한다. 공급 분류가 `Evidence::Confirmed`이거나 다른 HC의 `Evidence::Unverified`이면 공급 근거에서도 HC-154를 얻을 수 없고, `CatalogClassification.reference()`의 글자에만 남는다. 공급 근거에 HC-154가 있더라도 계산 가정의 누락을 대신한 것으로 보지 않는다.

이는 위 약속의 예외나 HC-154 부재를 보장하는 동작이 아니다. 제품 코드와 관련 시험의 정정은 후속 작업 T052에서 수행한다. T045의 시험에서 현재 누락을 다루는 자리는 T052의 알려진 어긋남임을 명시하고, HC-154가 추가되는 정정을 정상 계약의 실패로 고정하지 않는다. 다른 사용한 가정의 누락, 사용하지 않은 가정의 혼입, 근거 목록의 중복은 계속 계약 위반이다.
```

### r2에서 바로잡은 r1 문장 — 전후 원문

위 기준 전후와 별도로 r1 커밋에서 r2로 바뀐 문장을 diff 원문으로 붙인다. 삭제 줄은 r1의 문장, 추가 줄은 r2의 문장이다. 변경은 모두 3절 안에 있으며 13절은 r1에서 바꾼 뒤 r2에서는 그대로다.

```diff
diff --git a/docs/interfaces/hbs_plan.md b/docs/interfaces/hbs_plan.md
index d90ffda..4343e63 100644
--- a/docs/interfaces/hbs_plan.md
+++ b/docs/interfaces/hbs_plan.md
@@ -89 +89 @@ fn prepare(document: &Document, catalog: Option<&Catalog>) -> Plan {
-| `assumptions: Vec<&'static str>` | 문서 판독·Studio 계산에서 그 사실이 기댄 HC ID 가운데 가정 대장의 상태가 **가정**인 행 전부. 그 사실에 쓰지 않은 가정 행은 넣지 않는다. | **문서 명시** 행은 `Rule::reference()`로 드러낸다. 그 ID가 이 목록에도 있는지 없는지는 약속하지 않는다. 공급값의 `Evidence` 안에 있는 HC ID를 이 목록으로 옮겨 세지 않으며, 규칙의 참조에 적힌 HC 전체를 복사하는 목록도 아니다. |
+| `assumptions: Vec<&'static str>` | 문서 판독·Studio 계산에서 그 사실이 기댄 HC ID 가운데 가정 대장의 상태가 **가정**인 행 전부. 그 사실에 쓰지 않은 가정 행은 넣지 않는다. | **문서 명시** 행은 `Rule::reference()`로 드러낸다. 그 ID가 이 목록에도 있는지 없는지는 약속하지 않는다. 공급값의 `Evidence`에 있다는 이유만으로 HC ID를 자동 복사하지 않으며, 규칙의 참조에 적힌 HC 전체를 복사하는 목록도 아니다. 공급 근거와 같은 ID라도 계산 자체가 기댄 가정이면 이 목록에도 남긴다. |
@@ -95,0 +96,2 @@ fn prepare(document: &Document, catalog: Option<&Catalog>) -> Plan {
+공급된 의미를 기계적으로 읽을 수 있다는 계산 가정은 공급자가 붙인 `Evidence`와 독립적이다. `CatalogClassification`을 적용한 사실은 HC-154에, `CatalogRoles`·`CatalogEvidence`를 적용한 사실은 HC-190에, `CatalogWaitBehavior`를 적용한 사실은 HC-213에 기대므로 해당 ID를 `assumptions`에 싣는다. 값이 미제공이거나 분류·조회가 미확정이어도 적용한 규칙의 가정은 남는다. 공급 근거가 `Evidence::Confirmed`이거나 다른 HC ID를 가진 `Evidence::Unverified`여도 이 계산 가정은 빠지지 않는다. 같은 ID가 공급 근거에도 있으면 두 목록에서 각각의 의미로 보존하며, 한쪽의 존재가 다른 쪽을 대신하지 않는다.
+
@@ -105 +107 @@ fn prepare(document: &Document, catalog: Option<&Catalog>) -> Plan {
-| `CatalogClassification` | 이름 조회에서 공급된 분류만 읽고 미제공·모르는 분류를 유지한다(3·7절). | `interfaces.md 4.6; HC-059, HC-154` | 행 `classification`과 그 분류를 쓰는 직접 대기·상한·슬롯·관계·증거·검사 사실. |
+| `CatalogClassification` | HC-154에 기대어 이름 조회에서 공급된 분류만 읽고 미제공·모르는 분류를 유지한다(3·7절). | `interfaces.md 4.6; HC-059, HC-154` | 행 `classification`과 그 분류를 쓰는 직접 대기·상한·슬롯·관계·증거·검사 사실. 이 규칙을 적용하거나 그 근거를 전달받은 사실은 HC-154를 `assumptions`에 보존한다. |
@@ -140,0 +143 @@ fn prepare(document: &Document, catalog: Option<&Catalog>) -> Plan {
+- 분류 사실은 `CatalogClassification`과 HC-154를 함께 전달한다. 아래에서 분류 근거를 쓴다고 한 사실은 공급 분류의 `Evidence`뿐 아니라 이 계산 가정도 받는다. 분류 자체가 미확정이어도 같다.
@@ -153 +156 @@ fn prepare(document: &Document, catalog: Option<&Catalog>) -> Plan {
-| 직접 Wait / 유일한 명시 양수 waitTime | `CatalogClassification`, `ExplicitDirectWait` | HC-146, HC-147, HC-150, HC-189 | 조회 근거, 분류 근거 |
+| 직접 Wait / 유일한 명시 양수 waitTime | `CatalogClassification`, `ExplicitDirectWait` | HC-146, HC-147, HC-150, HC-154, HC-189 | 조회 근거, 분류 근거 |
@@ -155,3 +158,3 @@ fn prepare(document: &Document, catalog: Option<&Catalog>) -> Plan {
-| 수신 증거 `representation` / Expect + ReceptionWindow | `CatalogEvidence`, `CatalogClassification`, `EvidenceEligibility`, `ReceptionEvidence` | HC-146, HC-147, HC-190, HC-205 | 조회 근거, 분류 근거, 종류 근거 |
-| 상태 증거 `representation` / Expect + StateCapture | `CatalogEvidence`, `CatalogClassification`, `EvidenceEligibility`, `StateEvidence` | HC-146, HC-147, HC-190, HC-206 | 조회 근거, 분류 근거, 종류 근거 |
-| 명시 waitTime Studio 검사 / Wait의 유일한 명시 양수 값 | `CatalogClassification`, `ExplicitDirectWait`, `ExplicitWaitTimeCondition` | HC-146, HC-147, HC-150, HC-189 | 조회 근거, 분류 근거 |
+| 수신 증거 `representation` / Expect + ReceptionWindow | `CatalogEvidence`, `CatalogClassification`, `EvidenceEligibility`, `ReceptionEvidence` | HC-146, HC-147, HC-154, HC-190, HC-205 | 조회 근거, 분류 근거, 종류 근거 |
+| 상태 증거 `representation` / Expect + StateCapture | `CatalogEvidence`, `CatalogClassification`, `EvidenceEligibility`, `StateEvidence` | HC-146, HC-147, HC-154, HC-190, HC-206 | 조회 근거, 분류 근거, 종류 근거 |
+| 명시 waitTime Studio 검사 / Wait의 유일한 명시 양수 값 | `CatalogClassification`, `ExplicitDirectWait`, `ExplicitWaitTimeCondition` | HC-146, HC-147, HC-150, HC-154, HC-189 | 조회 근거, 분류 근거 |
@@ -159 +162 @@ fn prepare(document: &Document, catalog: Option<&Catalog>) -> Plan {
-HC-146·HC-147은 CSV·헤더 판독, HC-149는 번호 판독, HC-150은 Params 판독에서 온다(8절). 예를 들어 공급 분류의 미검증 근거가 HC-154라면 위 표의 “분류 근거” 안에 유지하며 `assumptions` 집합에 더하지 않는다. 수신·상태 표현에는 관측 계산의 HC-151·HC-152 등을 복제하지 않으며 같은 슬롯의 관측 사실에서 읽는다.
+HC-146·HC-147은 CSV·헤더 판독, HC-149는 번호 판독, HC-150은 Params 판독에서 온다(8절). HC-154는 분류를 기계적으로 공급받는다는 계산 가정이므로 `CatalogClassification`을 적용한 위 사실의 `assumptions`에 남는다. 공급 분류의 미검증 근거에도 HC-154가 있으면 위 표의 “분류 근거” 안에서 별도로 보존한다. 수신·상태 표현에는 관측 계산의 HC-151·HC-152 등을 복제하지 않으며 같은 슬롯의 관측 사실에서 읽는다.
@@ -165 +168,9 @@ HC-146·HC-147은 CSV·헤더 판독, HC-149는 번호 판독, HC-150은 Params
-행의 분류 근거는 `Catalog::lookup`이 정한다. `CommandKind::Other`의 원문을 버리지 않으며 이름·alias·접두사·lifecycle·effect·KB 본문으로 분류를 메우지 않는다. 하나의 명령에 이름과 alias가 함께 일치해도 catalog가 Unique로 반환하면 그 명령을 쓰고, 서로 다른 명령에 일치하면 후보 인덱스를 모두 남긴다. 인덱스는 `inputs.catalog.commands`의 해당 스냅샷 위치다.
+행 분류에 쓰는 이름·alias의 일치와 그 공급 근거는 `Catalog::lookup`이 정한다. `CommandKind::Other`의 원문을 버리지 않으며 이름·alias·접두사·lifecycle·effect·KB 본문으로 분류를 메우지 않는다. 하나의 명령에 이름과 alias가 함께 일치해도 catalog가 Unique로 반환하면 그 명령을 쓰고, 서로 다른 명령에 일치하면 후보 인덱스를 모두 남긴다. 인덱스는 `inputs.catalog.commands`의 해당 스냅샷 위치다.
+
+### 3.3 알려진 어긋남 — T052
+
+현재 제품의 분류 계산은 `CatalogClassification`을 싣지만 HC-154를 `assumptions`에 싣지 않는다. 따라서 행 `classification`과 그 분류 근거를 전달받는 직접 대기, 조건 대기 상한, 슬롯의 Action 순서·관측, 관계, 증거 표현·검사 불가·판정, Studio 검사, 편집 영향의 해당 사실에서도 계산 가정 HC-154가 빠진다. 분류 자체가 미확정인 경우도 포함한다. 분류 근거를 쓰지 않는 실행 순서·WindowTime·증거 종류 `kind` 자체에 HC-154를 추가하라는 뜻은 아니다.
+
+이 어긋남 때문에 `assumptions`의 가정 행으로 계산 근거를 그리는 화면은 그 사실이 HC-154에 기댄다는 것을 보이지 못한다. 공급 분류가 `Evidence::Confirmed`이거나 다른 HC의 `Evidence::Unverified`이면 공급 근거에서도 HC-154를 얻을 수 없고, `CatalogClassification.reference()`의 글자에만 남는다. 공급 근거에 HC-154가 있더라도 계산 가정의 누락을 대신한 것으로 보지 않는다.
+
+이는 위 약속의 예외나 HC-154 부재를 보장하는 동작이 아니다. 제품 코드와 관련 시험의 정정은 후속 작업 T052에서 수행한다. T045의 시험에서 현재 누락을 다루는 자리는 T052의 알려진 어긋남임을 명시하고, HC-154가 추가되는 정정을 정상 계약의 실패로 고정하지 않는다. 다른 사용한 가정의 누락, 사용하지 않은 가정의 혼입, 근거 목록의 중복은 계속 계약 위반이다.
```

### 13절 변경 문단 전 — r1 시작 전

```markdown
공유 관측의 모든 원인 행·catalog 근거를 Expect마다 복제하지 않는다. `RowEvidence.slot`과 위 간접 사유가 공유 사실로 연결한다. `kind.basis`와 `representation.basis`에는 이름 조회·분류·증거 종류의 공급 근거, 해당 증거 규칙과 HC-205/206 등이 남는다. `Evidence::Unverified`는 표현이 계산되어도 유지되므로 **연동 미검증** 표시가 필요하다. 같은 슬롯의 파일 순서는 Expect 평가·프레임 소비 순서가 아니며, channel/id 판별과 기존 편집 영향의 `EvidenceRangeNotModeled` 계약은 이번에 변경하지 않는다.
```

### 13절 변경 문단 후 — r2 최종

```markdown
공유 관측의 모든 원인 행·catalog 근거를 Expect마다 복제하지 않는다. `RowEvidence.slot`과 위 간접 사유가 공유 사실로 연결한다. `kind.basis`에는 이름 조회·증거 종류의 공급 근거와 `CatalogEvidence`, 그 조회·판독의 가정이 남는다. `representation.basis`에는 이 근거와 분류·`EvidenceEligibility`의 근거, 해당 증거 규칙과 가정 HC-205/206 등이 남는다(3절). 분류 근거를 `kind`로 옮기거나 공유 관측의 계산 가정을 표현에 복제하지 않는다. `Evidence::Unverified`는 표현이 계산되어도 유지되므로 **연동 미검증** 표시가 필요하다. 같은 슬롯의 파일 순서는 Expect 평가·프레임 소비 순서가 아니며, channel/id 판별과 기존 편집 영향의 `EvidenceRangeNotModeled` 계약은 이번에 변경하지 않는다.
```

13절은 “명확히 함”만이 아니라 약속의 범위를 좁힌 변경이다. 전 문장은 kind에도 분류·표현 규칙 근거가 있다고 읽혔고, 후 문장은 kind를 이름 조회·증거 종류 근거로 한정한다. 분류와 표현 규칙은 representation에서 합쳐진다. 제품은 전부터 이 방식이었으며 이번 작업에서 동작을 바꾸지 않았다.

## 지시서와 다른 점, 남은 것

지시서와 다른 점 없음. rebase 없이 r1 커밋에 이어서 커밋했다. F1의 제품 결함은 매니저 결정대로 T052에 남아 있다. 현재 분류 사실 및 그 근거를 전달받는 사실은 HC-154를 assumptions에 싣지 못하고, 계산 가정만 그리는 화면은 이를 빠뜨린다. 문서와 시험은 이 동작을 올바른 계약이라고 보장하지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 외부 코드와 의존성을 가져오지 않았고 매니페스트·lock은 바꾸지 않았다.

## "연동 미검증"으로 둔 가정

새 가정 제안이나 대장 상태 변경 없음. HC-154는 기존의 가정 상태 그대로이며 공급자가 Confirmed라고 주장해도 계산 가정 자체의 검증 상태를 바꾸지 않는다. 실제 hilbench·장비·화면 확인은 수행하지 않았다.

## 매니저에게 요청

추가 요청 없음. 이미 정해진 T052에서 제품의 HC-154 누락을 고친 뒤 위 임시 허용을 제거해야 한다.

## 사용자 지시

> [dev-b] T045 r2: D:\hbstudio-wt\coord\tasks\T045-plan-basis-doc\fix-r2.md를 읽고 수행
