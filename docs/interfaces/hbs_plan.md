# 실행 계획 접점 제안 — hbs_plan

- 상태: T013·T015·T017·T031의 접점에 T035 r1의 조건 대기 계획 최대 시간을 더하는 제안. T035 추가 부분은 리뷰·병합 전에는 확정 접점이 아니다. 기존 공개 표면을 유지하면서 `PlannedRow`에 공급 대기 성격과 계획 최대 대기 사실을 더하고 `Rule`, `Reason`에 갈래를 더한다. 새 공급값과 분류의 조합은 6.1절을 따른다.
- 범위: 실행 순서, 행 분류, 공유 관측 창, 직접 Wait, 조건 대기의 계획 최대 대기, 지속 자원·context 후보, 편집 영향, 증거 표현과 Studio 검사 사실. 일반 의존성은 `hbs_doc`, `hbs_catalog`뿐이며 파일·프로세스·네트워크·화면 API가 없다.
- 근거: 문서 03 §1 L8~L20, §3 L42~L51, §7 L92; 문서 02 §1 L20, §3 L52~L58; HC-040~HC-059, HC-147~HC-154, HC-187~HC-189, HC-213·HC-214.

## 1. 보장과 이번 범위

`interfaces.md` 4.6의 각 보장과 대응한다.

| 보장 | 이번 제안 |
|---|---|
| 실패하지 않고 결정적인 계산 | 메모리의 `Document`와 선택적 `Catalog`에서 항상 `Plan`을 반환한다. 깨진 행·미확정 구역·빈 문서·미제공 지식도 결과다. 같은 입력 객체와 내용으로 계산하면 같은 결과다. |
| 파생 사실의 규칙과 근거 행 | `Fact`의 `basis`와 `rows`, 관측 구간의 `Observation::determined_by`를 제공한다. `Rule::reference()`는 문서 절·줄과 HC ID를 반환한다. |
| 모든 분류의 미확정과 전파 | `Outcome::Undetermined(Vec<Issue>)`에 typed 이유를 담는다. 분류·시간·소속이 미확정이면 영향을 받는 슬롯을 확정값으로 표시하지 않는다. 상세 범위는 4·5절. |
| 모든 시간은 계획값 | `Plan::source == TimeSource::StudioPlan`, `PlannedMillis`를 사용한다. 실측 시간, live 위치, 전체 실행 시간의 합계는 없다. |
| start/stop은 확정 불가 시 후보 | `calculate_relations`의 모든 연결은 Candidate다. 키·역할·순서 미확정은 이유와 함께 남긴다. 10절. |
| 빈 WindowTime을 실행 모델에서 해석 | 원래 `Reading<u64>`를 보존한 채 별도의 `window` 사실을 만든다. 빈 셀과 `-`의 0 해석 근거를 구분한다. |
| 편집 영향 안내 | `EditSession`의 두 스냅샷을 `compare_edits`로 비교한다. 다섯 경우의 전후 사실·근거, NoChange와 미확정을 구별한다. 11절. |
| 공급 종류에 따른 증거와 별도 판정 시점 | T017 시험으로 확인. `calculate_analysis`의 증거는 Expect에만 표현하며 분류 미확정·불일치도 보존한다. 판정 시점은 항상 미확정이다. 13절. |
| Studio 검사 사실의 세 결과와 출처 | T017 시험으로 확인. `StudioCheck`는 해당함·해당하지 않음·검사할 수 없음을 구분하고 항상 `Studio` 출처를 가진다. 14절. |
| 조건 대기의 계획 최대 대기 | T035는 공급된 대기 성격과 Params 키로 행별 상한을 계산한다. 실제 조건 충족 시 더 짧을 수 있음을 타입으로 표현하고 공유 관측 창과 합산하지 않는다. 6.1절. |

조건 대기의 실제 대기 시간·조건 충족 시점·timeout 도달 동작·cycle 기여, 디버그 재생, 실제 실행 관찰은 이 모듈의 이번 범위 밖이다. timeout 필수 여부의 Studio 검사도 추가하지 않는다. 잘못된 waitTime, 시작 없는 종료, 정의 전 참조의 Studio 계산 사실은 hilbench build 검사 결과나 lint 경고가 아니다(문서 03 §3 L48, 문서 02 §3 L60, HC-056·HC-109). 실제 연동은 검증하지 않았다.

## 2. 공개 표면과 사용

진입점은 `calculate(document: &Document, catalog: Option<&Catalog>) -> Plan`이다. 입력을 변경하지 않는다. `None`은 명령 지식이 아직 없다는 뜻이다. `Some`인 빈 Catalog는 도착한 스냅샷에 조회 대상 명령이 없다는 뜻이며 두 상태를 합치지 않는다.

| 표면 | 의미 |
|---|---|
| `Plan { source, inputs, rows, order, slots }` | 계산 출처, 정확한 입력, 모든 후보 행, 실행 순서와 슬롯 결과. |
| `PlanInputs::document_source` | 입력 문서의 정확한 UTF-8 원문. 해시나 재직렬화한 CSV가 아니다. |
| `PlanInputs::catalog` | `None` 또는 `CatalogInput { versions, commands }`. 세 버전과 명령 레코드 전체를 원래 순서·중복·제공 여부·근거와 함께 소유한다. |
| `PlannedRow` | 입력 문서의 ID·물리 행 번호·원문 Span·TC/Sequence Reading·명령 입력·WindowTime Reading과 파생 사실. `command: Option<Input<String>>`의 None은 의미 컬럼을 연결하지 못한 상태이며, Some 안에서는 빈 셀·읽힌 값·미확정을 구분한다. |
| `PlannedRow::classification` | `Fact<RowKind>`; Action / Expect / Wait 또는 미확정. |
| `PlannedRow::window` | WindowTime 셀을 해석한 계획 ms. 슬롯의 공유 관측 구간과 다르다. |
| `PlannedRow::direct_wait` | Wait로 분류된 행에만 `Some(Fact<DirectWait>)`. 계산 불가 Wait도 Some이며 그 안의 outcome이 미확정이다. |
| `PlannedRow::wait_behavior` | `Fact<WaitBehavior>`; 분류와 독립된 공급 대기 성격·원문·근거 또는 조회/미제공 이유. 6.1절. |
| `PlannedRow::conditional_wait_maximum` | 모든 후보 행에 있는 `Fact<ConditionalWaitMaximum>`. 계산 가능한 조건 대기 상한 또는 미확정 이유. 직접 대기·공유 관측과 별개다. |
| `ExecutionOrder` | 정렬된 `known_slots`, 파일 순서의 `gaps`, 정렬·해석 근거. |
| `SlotKey { tc, sequence }` | 읽힌 숫자 쌍. TC 다음 Sequence로 비교한다. `RowId`와 무관하다. |
| `PlannedSlot::rows` | 그 키로 묶인 행의 파일 순서. 떨어져 있던 행도 포함한다. |
| `PlannedSlot::action_order` | Action과 Wait의 파일 순서 또는 미확정. Expect는 이 목록에 넣지 않고 슬롯 rows에 보존한다. |
| `PlannedSlot::observation` | 계획 공유 관측 구간 또는 미확정. |
| `Fact<T> { outcome, rows, basis }` | 결과와 계산에 사용한 행 전체, 계산 근거. `value()`는 Determined의 참조만 주므로 None이면 outcome의 이유도 표시해야 한다. |
| `Observation { duration, rule, determined_by }` | 계획 공유 관측 ms, 네 관측 규칙 중 적용한 하나, 값을 결정한 행들. 최댓값 동률이면 모두 반환한다. |
| `DirectWait { duration, source }` | 계획 직접 대기 ms와 `ExplicitParam` / `WindowTime` 선택 근거. 공유 창과 더하지 않는다. |
| `ConditionalWaitMaximum { upper_bound, source, semantics }` | 계획 최대 대기 ms, `StudioPlan` 출처, 조건 충족 시 실제 대기가 더 짧을 수 있다는 상한 의미. 6.1절. |
| `Issue { row, reason }` | 원인 행과 `Reason`. 슬롯 전체 원인 및 간접 참조인 UnplacedRows에는 row가 None일 수 있다. |

최소 호출 예는 이미 해석된 메모리 스냅샷을 받는다.

```rust
use hbs_catalog::Catalog;
use hbs_doc::Document;
use hbs_plan::{calculate, Outcome, Plan};

fn prepare(document: &Document, catalog: Option<&Catalog>) -> Plan {
    let plan = calculate(document, catalog);
    for slot in &plan.slots {
        match &slot.observation.outcome {
            Outcome::Determined(observation) => {
                // duration.0을 "계획 공유 관측" ms로 표시한다.
                // rule.reference(), determined_by, slot.observation.basis도 함께 사용한다.
                let _ = (observation.duration.0, observation.rule.reference());
            }
            Outcome::Undetermined(issues) => {
                // 이유와 원인 행을 표시한다. 0ms로 바꾸지 않는다.
                let _ = issues;
            }
        }
    }
    plan
}
```

`Plan`은 결과와 원문을 소유하므로 입력 Document/Catalog의 대여가 끝나도 읽을 수 있다. 원문 발췌는 `PlannedRow::span`을 `inputs.document_source`에 적용한다. Span은 UTF-8 바이트 위치이며 행 번호는 1부터다. `RowId`는 계산에 넣은 Document의 문서 내 ID다. 다른 문서나 새로 파싱한 문서의 ID와 비교하지 않는다.

이번 입력 식별은 revision 대신 **정확한 내용**을 보관한다. Catalog 버전만 같고 레코드가 다른 입력도 구분할 수 있다. 버전 미제공은 `Knowledge::NotProvided`로 그대로 남으며 문자열 일치로 버전 호환성을 판정하지 않는다(HC-049, HC-158). 모델 계층은 계산 요청의 문서·catalog 스냅샷과 revision을 연결하고, 입력이 바뀐 뒤 도착한 결과를 현재 상태에 적용하지 않아야 한다(`overview.md` 7장 5번). 같은 내용으로 되돌아왔더라도 문서 ID 대응까지 같다고 가정하면 안 된다.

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

## 4. 실행 순서와 소속 미확정

양쪽 번호가 읽힌 행만 `SlotKey`로 묶고 TC# 오름차순, 그 안에서 Sequence 오름차순으로 정렬한다(문서 03 §1 L8, HC-040·HC-149). 같은 키의 행은 인접 여부와 무관하게 하나의 슬롯이며 `rows`는 표시용 파일 순서다. 문서가 실행 순서를 정한 것은 Action뿐이다(L9, HC-041). Action 순서에는 Wait도 들어가며 이 경우 HC-153을 남긴다. Expect와 분류 미확정 행의 평가 순서를 파일 위치로 정하지 않는다.

번호를 읽지 못한 행은 `Plan::rows`와 `order.gaps`에 남는다. 빈 셀, dash, 읽지 못한 숫자 표기, 깨진 행, 열린 인용 뒤 미확정 구역을 모두 포함한다. `OrderGap::issues`에는 어느 컬럼과 입력 상태 때문에 소속을 정하지 못했는지 남는다.

| 읽힌 번호 | 미확정 범위와 전파 |
|---|---|
| TC는 읽힘, Sequence는 미확정 | `OrderScope::TestCase(tc)`. 그 TC의 알려진 슬롯들에 행이 더 속할 가능성을 배제할 수 없으므로 해당 TC의 action_order와 observation이 모두 미확정이다. 다른 TC는 계산할 수 있다. |
| TC가 미확정, Sequence는 읽힘 | `OrderScope::AllTestCases`로 전체 TC 범위의 실행 순서 미확정을 보존한다. 슬롯 내부의 action_order와 observation에는 읽힌 Sequence가 같은 슬롯에만 전파한다. 다른 Sequence에는 들어갈 수 없으므로 그 슬롯 사실은 계산할 수 있다. |
| TC와 Sequence 모두 미확정 | `OrderScope::AllTestCases`. 어느 슬롯에든 들어갈 수 있으므로 모든 알려진 슬롯의 action_order와 observation이 미확정이다. |

`known_slots`는 알려진 키 사이의 정렬 결과다. gaps가 있으면 이를 완전한 실행 순서로 표시하거나 재생하면 안 된다. 위치가 불명인 행을 파일 위치의 앞뒤 슬롯에 임의로 끼우지 않으며 가상의 TC/Sequence를 발급하지 않는다.

전파된 `Reason::UnplacedRows(scope)`는 원인 행의 **간접 참조**다. 같은 scope의 `order.gaps`에서 원인 행과 입력 상태를 얻고, 해당 RowId의 `PlannedRow`에서 원문 Span과 읽힌 번호를 찾는다. 읽힌 TC 또는 Sequence 하나라도 대상 슬롯과 다르면 그 행은 그 슬롯의 원인이 아니다. AllTestCases와 특정 TC의 gap이 함께 있으면 해당 슬롯에 들어갈 수 있는 전역 gap의 scope를 대표 사유로 쓰며 원래 TC별 gap도 `order.gaps`에 보존한다. 슬롯마다 모든 미배치 행을 복사하지 않아 행 수×슬롯 수에 비례하는 원인 목록을 만들지 않는다. 문서 전체를 넘는 자원/context 연결의 미확정은 모든 gap을 계속 고려한다.

## 5. 공유 관측 구간과 WindowTime

관측 구간을 결정하기 전에 슬롯 행 전체의 분류·WindowTime 및 직접 Wait의 미확정 이유를 모은다. 어느 하나라도 미확정이면 그 행을 제외한 나머지의 최댓값을 내지 않는다. 이 보수적 정책은 Action이 있는 슬롯의 Expect WindowTime 미확정에도 적용한다. 소속 미확정은 4절 범위로 전파한다. legacy Timeout 헤더에서는 모든 슬롯 관측 구간이 미확정이다(HC-147).

T035부터 조건 대기로 공급된 행이 하나라도 있으면 `ConditionalWaitCycleUnspecified`를 그 행의 이유로 더한다. 상한을 읽을 수 있거나 분류가 Wait와 충돌하는 경우도 같다. 대기 성격·분류의 명시적 불일치도 관측 구간을 미확정으로 만든다. 대기 성격 미제공 자체는 기존 관측 계산을 바꾸지 않는다. 상세 조합과 근거는 6.1절이다.

계산 가능한 슬롯에는 다음 규칙을 적용한다.

| 구성 | `Observation::rule`와 값 | 결정 행 |
|---|---|---|
| Action이 있고 그 최대 WindowTime이 양수 | `ActionMaximum`, Action의 최댓값 | 최대값인 모든 Action 행 |
| Expect만 있음 | `ExpectMaximum`, Expect의 최댓값 | 최대값인 모든 Expect 행 |
| Action이 있고 최대값이 0, Expect도 있음 | `ActionExpectZeroMinimum`, 5ms | 0-cycle 및 Action+Expect 조건에 쓰인 슬롯 행 전체 |
| Action만 있고 최대값이 0 | `ActionOnlyZero`, 추가 공유 대기 0ms | 모든 Action 행 |

첫 두 규칙은 문서 03 §1 L14~L15, 뒤 두 규칙은 L16~L17을 따른다. Action 100/300 + Expect 1000은 300ms이며 결정 행은 300인 Action이다(L19~L20). HC-151은 유효 Action 시간을 CSV WindowTime으로 읽는 가정이다. HC-152에 따라 Action 최대값이 0이면 Expect WindowTime이 5ms보다 길어도 5ms로 계산한다. 이 5ms는 계획 관측 구간이며 실제로 더 길어지는 조건·실측 시간을 예측하지 않는다. 문서 02 §3 L52~L57의 두 명령을 fixture가 각각 Action/Expect로 제공했을 때도 5ms다.

단일 Wait의 제한된 합성은 6절을 따른다. `Fact::rows`는 계산에 사용한 모든 슬롯 행이고, `Observation::determined_by`는 최댓값 또는 조건을 결정한 행이므로 둘을 혼동하지 않는다.

| 원래 WindowTime 입력 | 별도 `window` 사실 |
|---|---|
| `Input::Value(ms)` | 읽힌 값. 숫자 표기는 hbs_doc의 HC-187을 이어받는다. |
| `Input::Empty` | 0ms와 `EmptyWindowTimeIsZero`, HC-020. 원래 Reading은 Empty다. |
| `Input::DashAsEmpty` | 0ms와 HC-148·HC-020. 원래 Reading은 DashAsEmpty이고 원문은 `-`다. |
| `Input::Unresolved(reason)` | 미확정과 문서의 원래 Uncertainty. legacy는 별도의 `LegacyTimeoutMeaning` 이유다. |

HC-187의 숫자 표기는 ASCII 0~9만 있는 10진 정수이며 앞자리 0을 허용한다. 부호·소수·공백·단위·다른 숫자 문자는 미확정이다. u64는 Studio 표현 한도일 뿐 hilbench 허용 범위를 뜻하지 않는다.

## 6. 직접 Wait와 공유 cycle의 경계

`CommandKind::Wait`는 공급자가 **문서 03 §3 L42~L48의 직접 대기 의미**로 분류한 경우에만 넘긴다. 이 의미를 확인할 수 없는 분류는 `Other` 또는 분류 미제공으로 전달해야 한다. 이 모듈은 명령 이름을 검사해 분류를 수정하지 않는다. T035의 조건 대기 성격과 Wait 분류가 함께 오면 둘의 불일치를 6.1절대로 표시하며 어느 쪽도 이름으로 보정하지 않는다(HC-059·HC-154, Q-26).

분류가 Wait이고 대기 성격이 직접 대기이거나 미제공이면, 기존대로 `row.params.lookup("waitTime")` 결과로 직접 대기를 정한다. 대기 성격이 조건 대기 또는 모르는 원문으로 공급되면 6.1절의 미확정 정책을 먼저 적용한다.

| Params 조회 | 직접 대기 |
|---|---|
| 유일한 명시값 | HC-189에 따라 ASCII 숫자의 10진 정수로 읽는다. 양수일 때 `ExplicitParam`, 아니면 typed 미확정이다. |
| Missing | CSV WindowTime의 해석 결과를 `WindowTime` 출처로 사용한다(문서 03 §3 L43, HC-052). |
| Ambiguous / Unresolved | 미확정. 키 부재로 바꾸거나 WindowTime으로 대신하지 않는다. |

명시값의 빈 문자열, `0`과 `00`, 비숫자, 음수, u64 범위 초과는 미확정이다. HC-189는 부호를 허용하지 않으므로 음수는 숫자 표기 미확정이며 임의 수치 변환을 하지 않는다. `WaitTime=100`처럼 대소문자 후보가 있는 경우는 hbs_doc 조회의 `ParamKeyCase` 미확정을 유지한다. WindowTime fallback의 0은 명시 waitTime=0과 다르다. 문서 L48의 오류 조건은 **명시한** 값에 적용하므로 빈 WindowTime의 직접 대기 해석은 0ms로 남는다. 전체 소요가 0이라는 뜻은 아니다.

공유 cycle 합성은 다음 경계로 제한한다(문서 03 §3 L44~L47, HC-053·HC-153, Q-25).

- 슬롯에 Wait 한 행만 있고 명시한 waitTime이 유효한 양수이면, CSV WindowTime을 공유 cycle로 계산한다. 양수 cycle은 `ActionMaximum`, 0 cycle은 `ActionOnlyZero`다. `SingleWaitCycle` 규칙과 HC-153도 근거에 남는다. 이 구조는 예시 숫자에만 제한하지 않는다. 숫자 사이의 차이나 시간축 위치를 도출하지 않고 HC-153의 CSV cycle 기여만 적용한다.
- 따라서 `waitTime=50, WindowTime=100`은 직접 대기 50ms·계획 공유 관측 100ms이고, `waitTime=100, WindowTime=0`은 직접 대기 100ms·추가 공유 대기 0ms다. 둘을 더하거나 후자를 총소요 0ms로 표시하지 않는다.
- 다른 Action, Expect 또는 Wait와 함께 있거나 waitTime이 생략된 슬롯은 `WaitCompositionUnspecified`다. 직접 대기는 행별로 계산할 수 있어도 공유 cycle은 확정하지 않는다. 명시 waitTime 자체가 미확정인 경우도 합성이 미확정이다.
- legacy Timeout에서도 명시한 waitTime의 직접 대기는 계산할 수 있지만 공유 관측은 미확정이다. WindowTime fallback은 legacy 의미 미확정을 그대로 따른다.

Wait의 파일상 순서는 유지하지만 직접 대기의 시작 시각, "남은 창"의 기준 시점, residual 대기, overrun, 슬롯 실제 완료 시점은 계산하지 않는다. 실행 전체 시간의 합계도 없다. 조건 대기의 계획 최대 대기는 다음 절의 독립된 사실이다.

### 6.1 조건 대기의 계획 최대 대기 (T035)

`calculate`는 각 `PlannedRow`에 `wait_behavior`와 `conditional_wait_maximum`을 함께 낸다. 전자는 공급 사실, 후자는 그 사실을 이용한 계획 상한이다. `wait_behavior`의 `Determined(WaitBehavior::Other(raw))`는 원문이 공급됐다는 뜻이며 대기의 의미를 해석했다는 뜻이 아니다. 분류와 충돌해도 공급값 자체를 지우거나 고치지 않는다. 원래 catalog의 `Knowledge` 상태와 근거는 `plan.inputs.catalog.commands`에도 그대로 남는다.

| 표면 | 의미 |
|---|---|
| `wait_behavior: Fact<WaitBehavior>` | 공급된 `Direct`, `Conditional { timeout_param }`, `Other(raw)` 또는 미제공·명령 조회 실패 이유. |
| `conditional_wait_maximum: Fact<ConditionalWaitMaximum>` | 조건 대기 상한 또는 이유 있는 미확정. 값이 없다고 대기가 없거나 0ms라는 뜻이 아니다. |
| `ConditionalWaitMaximum::upper_bound` | `PlannedMillis`인 양의 정수 ms. 직접 대기·공유 관측·다른 행의 상한과 합산하지 않는다. 시간축의 끝 위치도 아니다. |
| `ConditionalWaitMaximum::source` | 항상 `TimeSource::StudioPlan`; "계획(Studio 계산)"으로 표시한다. |
| `ConditionalWaitMaximum::semantics` | `ConditionalWaitSemantics::UpperBoundMayCompleteEarlier`; 상한이며 실제 대기는 조건이 먼저 충족되면 더 짧을 수 있다(문서 03 §3 L49, HC-057). |

대기 성격은 `Command::wait_behavior`에서만 받는다(HC-213). 이름·alias·Params 키 이름·허용 키 목록·분류·lifecycle·effect·KB 본문으로 만들거나 보정하지 않는다. 이름과 alias의 조회는 기존 `Row::command_name()`과 `Catalog::lookup()`을 그대로 쓴다. 예를 들어 이름이 `WaitForCanSleep`처럼 보이고 `timeout` 키가 있어도 공급이 없으면 `WaitBehaviorNotProvided`다(HC-059).

**분류와의 조합.** 분류와 대기 성격은 서로를 채우거나 바꾸지 않는다(T035 결정 2). 아래의 미확정은 두 시간 해석의 결과이며, 원래 `classification`과 `wait_behavior` 공급 사실은 유지한다. `direct_wait`는 기존 계약대로 분류가 Wait일 때만 Some이다.

| 공급 분류 | 공급 대기 성격 | 직접 대기 | 계획 최대 대기 | 공유 관측에 더하는 원인 |
|---|---|---|---|---|
| Wait | 미제공 | 6절의 기존 계산 | `WaitBehaviorNotProvided` | 없음. 기존 분류·시간·Wait 합성 규칙을 따름 |
| Wait | Direct | 6절의 기존 계산, 공급 근거도 보존 | `DirectWaitHasNoConditionalMaximum` | 없음. 기존 Wait 합성 규칙을 따름 |
| Wait | Conditional | `ClassificationWaitMismatch` | `ClassificationWaitMismatch` | 불일치와 `ConditionalWaitCycleUnspecified` |
| Action / Expect | Conditional | None | 공급 키로 상한 계산 | `ConditionalWaitCycleUnspecified` |
| Other / 미제공 | Conditional | None | 공급 키로 상한 계산 | 기존 분류 미확정과 `ConditionalWaitCycleUnspecified` |
| Action / Expect | Direct | None. Wait로 재분류하지 않음 | `ClassificationWaitMismatch` | `ClassificationWaitMismatch` |
| Other / 미제공 | Direct | None. 분류를 보완하지 않음 | `DirectWaitHasNoConditionalMaximum` | 기존 분류 미확정 |
| Wait | Other(raw) | `OtherWaitBehavior(raw)` | `OtherWaitBehavior(raw)` | 직접 대기 미확정 |
| Action / Expect / Other / 미제공 | Other(raw) | None | `OtherWaitBehavior(raw)` | 새 원인 없음. 기존 분류 규칙을 따름 |
| Action / Expect / Other / 미제공 | 미제공 | None | `WaitBehaviorNotProvided` | 새 원인 없음. 기존 분류 규칙을 따름 |

Wait는 직접 대기의 뜻으로 확정된 분류여서 Conditional과 어긋난다. Action·Expect와 Conditional에는 배타적이라는 근거가 없으므로 상한을 읽는다. 반면 Direct를 Action·Expect와 함께 받으면 기존 직접 Wait 분류와 맞지 않는 공급으로 보아 시간 해석을 확정하지 않는다. Other 분류는 세부 뜻을 모르므로 Direct나 Conditional과의 충돌을 단정하지 않는다. 이 조합 정책은 실제 hilbench 분류 체계를 확인했다는 뜻이 아니라 T035 결정 2에 따른 Studio의 해석 경계다.

**공급 키와 값의 읽기.** Conditional의 `timeout_param` 문자열을 받은 글자 그대로 `row.params.lookup(timeout_param)`에 넘긴다. trim, 대소문자 변환, Unicode 정규화, 다른 키로 대체를 하지 않는다. `allowed_params`에 있는지로 거절하거나 고치지 않는다. 키의 빈 문자열·공백·한글·BMP 밖 문자도 자체 규칙으로 보정하지 않고 Params 조회를 따른다.

| 조회/값 상태 | 계획 최대 대기 |
|---|---|
| Missing | `MissingConditionalWaitParam(공급 키)`. WindowTime이나 waitTime으로 대신하지 않는다. |
| Ambiguous | `AmbiguousConditionalWaitParam(공급 키)`. 임의의 한 쌍을 고르지 않는다. |
| Unresolved 또는 쌍 값의 Unresolved | `DocumentInput(원래 Uncertainty)`. 둘레 공백, 빈 쌍, 대소문자 후보 등의 이유를 보존한다. |
| 유일한 빈 값 | `EmptyConditionalWaitMaximum` |
| ASCII 0~9만 있는 유일한 값, 1 이상 u64 범위 | HC-214에 따라 10진 정수 ms로 읽는다. 앞자리 0은 허용한다. |
| `0`, `00` 등 숫자로 읽은 0 | `NonPositiveConditionalWaitMaximum` |
| 부호·소수·단위 접미사·다른 숫자 문자 등 | `ConditionalWaitMaximumNotation`. 문서 판독이 먼저 미확정이면 그 `DocumentInput`을 유지한다. |
| ASCII 숫자이지만 u64 범위 초과 | `ConditionalWaitMaximumOverflow`. u64는 Studio 표현 한도이며 hilbench 허용 범위가 아니다. |

표기와 이유 구분은 직접 waitTime의 HC-189 해석과 같다. 다만 조건 상한의 단위·양수 조건은 별도 가정 HC-214에 기대며, 문서가 그 값을 규정했다고 주장하지 않는다. 인용값도 hbs_doc이 해석한 상태를 그대로 사용한다. 값의 둘레 공백은 trim하지 않고 `DocumentInput(SurroundingWhitespace)`로 남는다.

T034 fixture의 공급 키는 `" 최대Timeout🧪 "`다. 행에 ` 최대Timeout🧪 =25`라고 쓰면 `Params::lookup`은 같은 글자의 쌍을 `Unique`로 반환하지만 그 쌍의 값은 `Input::Unresolved(SurroundingWhitespace)`다. 따라서 최대 대기는 `DocumentInput(SurroundingWhitespace)`로 미확정이다. 행에 둘레 공백 없이 `최대Timeout🧪=25`라고 쓰면 공급 키와 다른 글자이므로 조회는 Missing이고 `MissingConditionalWaitParam(" 최대Timeout🧪 ")`가 된다. 공급 키를 잘라 맞추지 않는다.

**슬롯·근거·미확정.** Conditional이 공급된 모든 행은 상한의 유효성, 분류의 제공 여부 또는 불일치 여부와 관계없이 그 슬롯의 관측 사실에 `ConditionalWaitCycleUnspecified`를 남긴다(T035 결정 3, 문서 03 §3 L50). 이것은 "조건 대기의 cycle 기여 미정"이며 분류 미제공·WindowTime 미확정·기존 Wait 합성 미정 등과 구분되는 별도 이유다. 그 슬롯에서 Action·Expect가 다른 값을 제공해도 확정 관측 창을 내지 않는다. 상한은 슬롯이 미확정이어도 별도로 계산된다. Action 순서와 분류의 처리는 4절 그대로이며 상한으로 조건 대기의 시작·종료 위치를 만들지 않는다.

`wait_behavior.basis`는 `Rule::CatalogWaitBehavior`, 가정 HC-213, 이름·alias 조회와 공급 성격의 근거를 보존한다. 상한 사실에는 이 근거와 `Rule::WaitClassificationCompatibility`, 분류 근거가 남고, Conditional의 값을 읽는 경우에는 `Rule::ConditionalWaitMaximum`, 가정 HC-214, Params의 문서 해석 근거도 남는다. 문서 명시 HC-057은 이 규칙의 참조로 드러난다. 관측의 cycle 미정은 공급 성격의 근거와 `Rule::ConditionalWaitCycle`, 가정 HC-213을 남기며 문서 명시 HC-058은 규칙의 참조로 드러난다. 문서 명시 ID를 `assumptions`에도 싣는지는 3절대로 약속하지 않는다. 사용한 행은 해당 Fact의 `rows`와 Issue의 `row`로 찾는다. `Evidence::Unverified`의 HC ID 목록을 줄이거나 `Confirmed`로 올리지 않는다.

대기 성격 자체의 미제공은 `WaitBehaviorNotProvided`, 모르는 갈래는 `OtherWaitBehavior(raw)`다. 지식 스냅샷 부재, 명령 없음, 여러 명령 일치, 명령 셀 판독 실패는 7절의 기존 이유를 그대로 사용한다. 분류가 미제공이라는 이유만으로 상한을 막거나 `ClassificationWaitMismatch`로 바꾸지 않는다. 미확정 상한은 timeout 필수 검사, 대기 없음 판정 또는 0ms로 바꾸지 않는다.

## 7. 미확정 이유 목록

| `Reason` | 의미와 원문 연결 |
|---|---|
| `CatalogUnavailable` | 지식 스냅샷 자체가 아직 없음. |
| `CommandMissing` | 제공된 스냅샷의 이름·alias에 일치 없음. 설치본에서 지원하지 않는다는 단정이 아님. |
| `AmbiguousCommand { candidates }` | 여러 명령 레코드 일치. 스냅샷 내 인덱스를 모두 유지. |
| `ClassificationNotProvided` | 일치 명령은 있으나 분류가 제공되지 않음. |
| `OtherClassification(String)` | 공급된 모르는 분류. 원문 값을 보존. |
| `CommandCellUnavailable` / `CommandCellEmpty` | 명령 컬럼을 연결하지 못함 / 명령 셀이 비어 있음. |
| `DocumentInput(Uncertainty)` | 문서·Params 조회의 원래 미확정. 숫자 표기·인용·대소문자 후보 등의 세부 이유를 유지. |
| `IdentityUnavailable { column, input }` | TC 또는 Sequence를 읽지 못함. 컬럼과 Empty/Dash/Unresolved 등의 입력 상태를 유지. |
| `UnplacedRows(OrderScope)` | 소속 미확정 행의 슬롯 영향. 원인 행은 4절대로 order.gaps에서 찾음. |
| `LegacyTimeoutMeaning` | Timeout 시간 의미 미정(HC-147). |
| `AmbiguousWaitTime` | 유일하지 않은 waitTime 키. |
| `EmptyWaitTime` | 명시한 waitTime 값이 비어 있음. |
| `WaitTimeNotation` | HC-189로 읽을 수 없는 숫자 표기. |
| `WaitTimeOverflow` | ASCII 숫자이지만 Studio u64 표현 범위 초과. |
| `NonPositiveWaitTime` | 숫자로 읽은 명시 waitTime이 0. |
| `WaitCompositionUnspecified` | 지원 범위 밖 Wait 공유 cycle 조합. |
| `WaitBehaviorNotProvided` | 명령은 찾았으나 대기 성격이 제공되지 않음. 대기하지 않는다는 뜻이 아님. |
| `OtherWaitBehavior(String)` | 뜻을 해석할 수 없는 공급 대기 성격. 원문 글자를 보존. |
| `ClassificationWaitMismatch` | 알려진 분류와 공급 대기 성격의 불일치. 원 공급값은 유지하고 시간 해석을 미확정으로 둠(6.1절). |
| `DirectWaitHasNoConditionalMaximum` | 공급 성격이 Direct여서 조건 대기 상한을 계산할 수 없음. 직접 대기 시간은 별도 사실. |
| `MissingConditionalWaitParam(String)` | 공급한 Params 키가 행에 없음. 키 이름을 보존하며 다른 값으로 대신하지 않음. |
| `AmbiguousConditionalWaitParam(String)` | 공급 키의 조회가 Ambiguous. 키 이름과 원문은 보존하고 한 값을 고르지 않음. |
| `EmptyConditionalWaitMaximum` | 유일한 최대 대기 값이 비어 있음. |
| `ConditionalWaitMaximumNotation` | HC-214로 읽을 수 없는 최대 대기 숫자 표기. |
| `ConditionalWaitMaximumOverflow` | ASCII 숫자이지만 Studio u64 표현 범위를 넘는 최대 대기 값. |
| `NonPositiveConditionalWaitMaximum` | 숫자로 읽은 최대 대기 값이 0. |
| `ConditionalWaitCycleUnspecified` | 조건 대기의 cycle 기여 미정. 행의 상한을 읽을 수 있어도 슬롯 공유 관측을 확정하지 않음. |

이유를 문자열로 비교하지 않는다. 같은 슬롯에서 여러 원인이 생길 수 있으므로 목록 전체를 확인한다. `Issue::row`가 있으면 `Plan::rows`의 ID를 통해 원문을 찾으며, 미확정 행을 제거하거나 임의 값으로 고쳐 쓰지 않는다.

T017부터 분류·역할·증거 종류 조회는 모두 `Row::command_name()`으로 이름을 읽는다. CSV 인용 해제 뒤 둘레 공백이 있으면 `CommandMissing` 대신 `DocumentInput(SurroundingWhitespace)`와 HC-191을 남긴다. ASCII 공백·탭·U+00A0·U+3000 등 범위는 hbs_doc과 동일하다. 공백을 제거한 이름으로 다시 조회하지 않는다. 빈 셀의 `CommandCellEmpty`, `-`의 `DocumentInput(DashIdentity)`, 의미 컬럼이 없는 행의 `CommandCellUnavailable`, 셀 해석의 원래 `DocumentInput`은 유지한다. 이 변경으로 고친 기존 시험 기대값은 `contract.rs::catalog_lookup_controls_alias_and_ascii_case_without_normalization`의 ` FakeAlias` 한 항목뿐이다.

## 8. 기대는 가정과 호출자의 금지 추론

아래는 계산·조회가 기대는 HC 근거의 적용 위치다. 가정과 문서 명시 행을 함께 설명하므로 이 표 전체를 `assumptions`에 복사하지 않는다. 각 상태와 세 목록의 구분은 3절을 따른다.

| 근거 | 적용 위치 / 남는 미정 |
|---|---|
| HC-146·HC-147·HC-148·HC-149·HC-150·HC-187 | hbs_doc의 CSV·헤더·dash·번호·Params·시간 Reading을 그대로 사용한다. 해당 Reading과 조회의 미확정 정책을 이 모듈에서 넓히지 않는다. |
| HC-020 | 빈 WindowTime을 0으로 해석한다. 빈 번호·빈 분류·없는 실측에는 적용하지 않는다. |
| HC-151 | Action의 유효 시간을 CSV WindowTime으로 읽는다. "유효"의 추가 제외·보정은 미정이다. |
| HC-152 | Action 최대값 0의 판정과 5ms/추가 공유 대기 0 규칙. 실제 최소 이상으로 늘어나는 조건은 미정이다. |
| HC-153 | Wait의 Action 순서 배치와 제한된 단일 Wait cycle 기여. 혼합 슬롯·waitTime 부재의 합성·기준 시점은 미정이다. |
| HC-154 | 공급자가 분류한 내부 값만 사용한다. wire 필드·catalog/KB 추출 방법은 이 접점이 정하지 않는다. |
| HC-188 | 이름·alias 조회의 ASCII 비교 정책은 catalog에 맡기고 그 evidence를 전달한다. |
| HC-189 | 명시 waitTime의 ASCII 10진 숫자 표기. 범위·단위·부호·소수 수용 여부는 미정이다. |
| HC-191 | 명령 셀의 둘레 공백을 이름 판독 불가로 남긴다. 공백을 지우거나 다른 이름이라고 단정하지 않는다. |
| HC-190 | 공급자가 해석한 증거 종류와 역할만 사용한다. 실제 조회 필드·역할 목록 완전성·명령 카드 예외는 미정이다. |
| HC-205 | 수신 증거의 윈도우를 해당 슬롯의 계획 공유 관측 창으로 본다. 문서 03 §2 그림을 연결한 가정이며 실제 수신 종료·overrun의 의미는 미정이다. |
| HC-206 | 상태 확보의 자리를 그 계획 공유 관측 창의 끝 부근으로 표현한다. 끝에서 얼마나 앞인지·0ms 창·실제 확보 시점은 정하지 않는다. |
| HC-057 | 조건 대기의 최대 timeout과 실제 조건 충족 시점을 구분한다. 문서 명시 근거이며 최대값을 실제 소요 시간으로 바꾸지 않는다. |
| HC-213 | 명령별 대기 성격과 최대 대기 Params 키를 공급받을 수 있다는 연동 미검증 가정. 분류와 독립적으로 읽으며 공급 형식·필수 범위·cycle 기여·timeout 도달 동작은 미정이다(Q-54). |
| HC-214 | 공급 키의 값을 ASCII 0~9만 있는 양의 정수 ms로 읽는 연동 미검증 가정. 다른 표기·0은 미확정이며 실제 단위·표기·범위는 확인되지 않았다(Q-54). |

호출자는 Determined를 실행 가능·검사 성공·HW PASS로 해석하면 안 된다. 계획 ms를 실측·정확한 명령 시작 시각·전체 실행 시간으로 표시하면 안 된다. 같은 버전 문자열을 호환성 증명으로 쓰거나 분류 미제공을 이름으로 메우면 안 된다. 빈 Catalog 대신 fixture나 내장 목록을 사용하는 fallback도 없다.

조건 대기에서는 다음도 가정하면 안 된다.

- 계획 최대 대기가 실제 기다린 시간이라는 것. 조건이 먼저 충족되면 실제 대기는 더 짧을 수 있다.
- 최대값만큼 슬롯이 길어진다는 것. 공유 관측·직접 대기·다른 행의 값과 합산하거나 시간축 끝 위치로 바꾸지 않는다(HC-042·HC-074).
- 최대값이 미확정이면 그 행이 기다리지 않는다는 것, 또는 0ms라는 것.
- 대기 성격 미제공이면 그 명령이 대기하지 않는다는 것.
- 키 이름이 공급됐으면 해당 키가 필수이거나 값이 존재·유일·유효하다는 것. timeout 필수 여부의 Studio 검사는 이 표면에 없다.
- 실제 hilbench 연결에서 조건 대기 상한을 얻을 수 있다는 것. 현재 조회 응답 HC-196~HC-204에는 대기 성격 통로가 없어 항상 미제공이며, 값은 가짜 명령 지식에서만 나온다(Q-54). 제안 P2의 행별 최대 timeout이 이미 공급된다고 보지 않는다.

모든 입력과 결과는 메모리 DTO다. 전체 문서와 catalog 내용을 복사하므로 계산을 render 안에서 호출하지 않는다. 모델 계층은 변경 시점에 백그라운드 계산을 조율하고 낡은 결과를 걸러야 한다(PF-1·PF-3). 미배치 행의 전파 원인은 scope로 공유하여 슬롯마다 원인 행 전체를 복제하지 않는다.

## 9. 다른 트랙의 fixture와 검증

위치: `crates/hbs_plan/fixtures/plan.rs`. 문서와 명령 지식이 한 쌍인 **가짜 시험 자료**다. 문서 예시의 분류도 실제 설치본 조회 결과가 아니라 fixture가 공급하는 값이며, 모든 공급값에 미검증 근거를 붙인다. 공개 시험 표면은 다음과 같다.

| fixture 표면 | 내용 |
|---|---|
| `DOCUMENT: &str` | Action 100/300 + Expect 1000의 300ms 사례와 Wait 50/100, 100/0 사례. |
| `CONTEXT_DOCUMENT: &str` | 문서 02 §3의 원문 사례. Action+Expect 5ms와 직접 대기 100ms. |
| `snapshot() -> Catalog` | 두 문서를 계산할 가짜 명령 지식 스냅샷. |

다른 트랙의 integration test는 다음처럼 포함한다. 필요한 일반 의존은 해당 시험 crate의 `hbs_doc`, `hbs_catalog`, `hbs_plan`이다.

```rust
#[path = "../../hbs_plan/fixtures/plan.rs"]
mod plan_fixture;

#[test]
fn receive_planned_slots() {
    let document = hbs_doc::Document::from_text(plan_fixture::DOCUMENT);
    let catalog = plan_fixture::snapshot();
    let plan = hbs_plan::calculate(&document, Some(&catalog));
    assert_eq!(plan.source, hbs_plan::TimeSource::StudioPlan);
    assert!(plan.order.gaps.is_empty());
}
```

fixture에는 `cfg(test)`가 걸려 있다. 제품의 명령 지식이나 hilbench 실패 시 대체 값으로 사용하지 않는다. fixture의 함수·상수는 제품 라이브러리의 공개 모듈이 아니다. 소비자는 `calculate` 결과의 규칙·결정 행·미확정 이유·출처를 함께 확인해야 한다.

기준 시험은 문서 03 §1의 네 규칙, 100/300+1000의 300ms, 문서 02 §3의 5ms와 직접 대기 100ms, 문서 03 §3의 50/100 및 100/0을 고정한다. 입력 상태·분류 미확정·소속 미확정·혼합 Wait·legacy·근거 전파·작은 임의 문서와 지식의 결정성을 함께 검증한다. 기대값의 근거는 각 시험 옆의 문서 절·줄과 HC ID다.

검증 진입점은 작업 지시서를 전달한 gate다. 1만 행의 가짜 자료를 이용한 release 측정은 작업 보고서에 조건·방법·결과를 남긴다. 계산 시험과 성능 측정은 실제 hilbench 연동 완료의 근거가 아니다.

## 10. 지속 자원과 context 후보

`calculate_relations(&Document, Option<&Catalog>) -> Relations`는 T013의 `calculate`로 얻은 숫자 슬롯 순서와 미배치 행을 사용한다. 원문을 수정하지 않고 결과를 소유한다. `Relations::source`는 `StudioPlan`이다. 실제 자원의 활성 상태나 lint 결과가 아니다.

| 표면 | 의미 |
|---|---|
| `events: Vec<RelationEvent>` | 공급된 알려진 역할마다 하나. 파일 순서 → 공급 목록 순서로 보존한다. `EventId`는 이 배열의 인덱스이며 다른 결과에 재사용하지 않는다. |
| `RelationEvent { row, role_index, role, key, position }` | 행 ID, 공급 역할의 목록 인덱스, 내부 역할, 자원/context 식별 문자열 사실, 알려진 슬롯 및 그 슬롯의 알려진 행 중 파일 위치. position은 실제 명령 실행 시각이 아니다. |
| `unknown_roles: Vec<Fact<()>>` | 명령/역할 미제공, 이름 조회 실패·모호, 빈 역할 목록, Other 원문을 원인 행·공급 근거와 보존한다. |
| `gaps` | T013의 미배치 행과 scope. 자원과 context는 TC를 넘으므로 순서 미확정은 모든 연결의 완전한 짝 판정에 보수적으로 전파한다. |
| `unordered_groups: Vec<RelationOrderGroup>` | 같은 슬롯·영역·키에서 순서를 정할 수 없는 이벤트 집합을 한 번씩 보관한다. `slot`, `domain: RelationDomain::{Resource, Context}`, `key`, `events`, `order: Fact<()>`가 있다. 그룹의 이벤트 배열도 표시용 파일 순서이며 실행 순서가 아니다. |
| `ResourceConnection` | `start`/`stop` 이벤트(각각 없을 수 있음), `key`, `state`, `overlaps_previous`, `certainty`. |
| `ContextConnection` | `definition`/`reference` 이벤트(각각 없을 수 있음), `key`, `state`, `certainty`. 정의도 독립 사실로 남긴다. |
| `ConnectionCertainty::Candidate` | 이 공급 표면은 명령별 역할만 주고 명시적인 행 짝을 주지 않는다. 따라서 확정 연결을 반환하는 경로가 없다(HC-069). |

역할은 `Command.roles`의 `ResourceStart`, `ResourceStop`, `ContextDefinition`, `ContextReference`에서만 받는다. 문자열 `lifecycle.role`, `family`, 명령 이름·접두사·Params 키·KB 본문에서 역할을 추출하지 않는다. 공급 목록의 근거는 각 이벤트와 이를 사용한 연결·편집 영향까지 전달한다. `Evidence::Unverified`는 `Determined`가 되어도 연동 확인으로 승격하지 않는다.

목록 미제공은 `RolesNotProvided`, 알려진 빈 목록은 `EmptyRolesNotExhaustive`, 모르는 역할은 `OtherRole(원문)`이다. HC-190은 목록의 완전성을 보장하지 않으므로 알려진 빈 목록을 "관여하지 않음"으로 해석하지 않는다. 여러 역할은 각각 이벤트로 남긴다. 한 행에 자원 역할이 둘 이상이거나 context 역할이 둘 이상이면 해당 연결에 `SameRowRoleOrder`를 낸다. 공급 목록의 순서·중복으로 한 명령 안의 실행 순서를 정하지 않는다. 서로 다른 영역의 역할(자원 시작 + context 참조 등)은 독립적으로 다룬다.

### 10.1 키 읽기와 가정

| 가정 | 계산 규칙 / 미정 / 틀렸을 때 영향 |
|---|---|
| `HC-194` (`CONTEXT_PARAM_KEY_ASSUMPTION`) | 공급한 `lifecycle.context_param` 문자열을 그 행의 Params 키 이름으로 사용한다. 그 키의 값 하나가 그 행의 지속 자원과 context를 함께 가른다. `family`는 구분에 쓰지 않으므로 서로 다른 자원 종류도 같은 값이면 한 후보로 묶인다. 문서 03 §5 L66은 "활용한다"고만 하므로 실제 의미, 경로·간접 참조, 두 영역이 같은 키를 쓰는지와 종류 구분은 연동 미검증이다. 이 해석이 다르면 키와 연결이 달라진다. |
| `HC-195` (`EXACT_RESOURCE_VALUE_ASSUMPTION`) | HC-150으로 푼 Params 값의 글자를 대소문자 구분·Unicode 정규화 없음·수치 변환 없음으로 견준다. 명령 이름의 HC-188과 다르며 `0`, `false`도 글자로 견준다. 인용값은 HC-150대로 푼 값을 사용한다. 둘레 공백이 있는 값은 HC-150에서 미확정이므로 비교하지 않고 키 미확정으로 남긴다. hilbench의 실제 대소문자·공백·정규화·타입 규칙은 미정이며, 다르면 분리/겹침 후보가 달라진다. |

두 번호는 T015 r2 매니저 결정으로 확정되었다. 대장 행은 매니저의 후속 문서 커밋 대상이며 결과의 `Basis::assumptions`에는 이 HC ID를 남긴다. 항상 "연동 미검증"으로 표시한다. 문서·Params의 HC-146/150 등과 공급자의 HC-159/190 근거도 별도로 남는다.

`context_param` 미제공·빈 이름, Params 키 부재·중복·대소문자 후보·읽기 미확정, 빈 값은 typed 이유를 가진 미확정이다. 다른 키로 대체하지 않는다. Params 조회는 `hbs_doc`의 정책을 그대로 쓰므로 공백 표기가 미확정이면 trim하지 않고 그 이유를 유지한다. 읽을 수 있는 문자열만 정확히 비교한다. `family`를 구분자로 사용하지 않으므로 다른 자원 종류라도 같은 값이면 하나의 후보 그룹이 될 수 있다. 자원 영역과 context 영역의 그룹은 서로 분리한다. 명령별 실제 key/의존성의 완전성도 보장하지 않는다(HC-069).

### 10.2 후보 표현과 미확정 전파

알려진 숫자 슬롯을 순회하되 슬롯 안에서는 **Action/Wait로 확인된 서로 다른 행 사이의 순서**만 사용한다(문서 03 §1 L9, HC-041·HC-153). Expect나 분류 미확정 행의 위치와 공급 역할 목록 순서를 평가 순서로 쓰지 않는다. 같은 키·같은 영역의 순서가 연결에 영향을 주면 `unordered_groups`에 후보 사건들을 남기고 `RelationSlotOrderUnspecified(slot)`로 미확정을 표시한다. 연결의 영역·키와 이 슬롯으로 해당 그룹을 찾는다. 키가 다른 사건과 자원/context 두 영역은 독립적으로 계산한다.

- 순서가 알려진 자원 시작은 다음 같은 키의 공급된 종료까지 후보를 유지한다. 그 사이의 재시작도 각각 독립 연결이다. 다음 종료는 그동안 열린 모든 시작의 종료 후보가 된다. 어떤 시작을 실제로 닫는지는 확정하지 않는다.
- `overlaps_previous`는 바로 이전의 열린 시작 이벤트를 가리킨다. 중첩 시작 전체를 매번 복제하지 않고 이 연결을 따라가면 활성 시작들의 사슬을 얻는다. 끝나기 전 재시작의 **후보 사실**이며 경고가 아니다.
- 같은 슬롯의 순서를 모르는 자원 사건은 파일상 앞뒤로 짝이나 중첩 선행자를 고르지 않는다. 시작과 종료를 각각 보존하고 그룹을 통해 함께 표시한다. 이전 슬롯 시작에 대해 같은 슬롯 종료가 유일하면 후보 끝점은 유지할 수 있지만 상태는 미확정이다. 여러 종료 중 첫 행을 고르지 않는다. 모호 슬롯의 시작을 뒤 슬롯의 종료와 이어도 그 사이에 이미 끝났을 가능성을 지우지 않고 미확정을 유지한다.
- 순서를 확인할 수 있는 범위에서 이전 공급 시작이 없는 종료는 `StopWithoutStart`, 공급 종료 없이 EOF에 닿은 시작은 `OpenAtDocumentEnd`다. TC가 바뀌어도 열린 후보를 지우지 않는다. 양 끝의 position에서 TC 경계 통과를 알 수 있으며 모든 중간 TC를 링크마다 복사하지 않는다.
- context 정의는 TC 경계에서 초기화하지 않는다(문서 02 §3 L59). 순서가 알려지면 최신 선행 정의를 후보로 연결하고, 선행 공급 정의가 없는 참조는 `ReferenceWithoutDefinition`이다. build 검사 결과가 아니다(HC-109). 같은 슬롯의 정의·참조 평가 순서가 미정이면 부재나 최신 정의를 단정하지 않는다. 가능한 정의가 하나뿐이면 후보 끝점을 유지하되 state는 미확정이다. 앞 슬롯 정의와 같은 슬롯의 새 정의가 함께 가능하면 `definition: None`과 그룹을 제공한다. 여기서 None은 정의가 없다는 뜻이 아니다.
- 모호 슬롯을 지난 뒤에도 마지막 정의가 여럿 가능하면 뒤 참조에 미확정을 잇는다. 그 슬롯의 정의가 하나이거나 정의끼리의 Action 순서가 알려져 있으면 다음 슬롯에서는 마지막 정의 후보를 다시 계산할 수 있다. 뒤 슬롯의 새 정의도 그 이후 참조의 후보를 정할 수 있다. 같은 슬롯 참조의 평가 순서 자체를 확정하는 것은 아니다.
- 역할 불명 또는 키 불명인 행은 가려진 시작·종료·정의일 수 있다. 모든 연결의 `state`는 `RelationParticipationIncomplete`로 미확정이 되지만 계산 가능한 키·후보 끝점은 보존한다. 원인은 같은 `Relations`의 `unknown_roles`와 key가 미확정인 `events`를 따라간다.
- 미배치 행이 하나라도 있으면 연결의 `state`에 `RelationOrderIncomplete`가 남는다. 원인은 `gaps`에 한 번만 저장한다. 미배치 이벤트 자체는 `position`도 미확정이다. 알려진 끝점의 슬롯과 키를 함께 버리지 않는다.

`DefinedCandidate`, `ClosedCandidate`, `StopWithoutStart` 등의 Determined는 **공급된 역할 그래프에서 계산된 후보 사실**이다. 역할 목록 밖의 의미나 실제 실행 순서·결과가 확인됐다는 뜻이 아니다. No stop/definition은 순서를 확인할 수 있는 현재 공급 후보 검색에서 없다는 의미로만 표시한다. 모호한 연결은 state와 공유 그룹을 함께 표시하며, 끝점의 None을 부재 경고로 바꾸지 않는다. 여러 모호 슬롯이 이어지면 연결에는 대표 원인 슬롯 하나만 두고 전체 원인은 공유 그룹에서 확인한다. 새로운 슬롯 내 실행 순서 가정은 추가하지 않았다.

## 11. 편집 영향

서로 독립적으로 파싱한 `Document`의 RowId는 충돌할 수 있고 문서 자체에 세션 식별자가 없다. 따라서 두 임의 문서와 호출자가 붙인 토큰을 믿는 API 대신 `EditSession`이 실제 `hbs_doc::Editor`를 소유한다. `new(Document)` 또는 `from_editor(Editor)`로 시작한다. `editor()`는 읽기 전용이며 `apply`, `apply_diff`, `undo`, `redo`는 원래 Editor의 동작·오류를 전달한다. 원문 치환과 폼 편집은 `apply`, 행 비교의 선택 적용은 `apply_diff(&DocumentDiff, &[usize]) -> Result<EditOutcome, DiffApplyError>`를 쓰고, 어느 경로든 같은 세션의 전후 snapshot을 비교한다. 임의 문서로 Editor를 교체하는 수정 참조는 노출하지 않는다.

**편집 전 미리보기는 현재 문서의 복사본에서 계산한다.** 본 문서의 Editor가 있으면 `EditSession::new(editor.document().clone())`으로 별도 미리보기 세션을 만들고 그 안에서 전후 snapshot을 얻는다. 이 복사는 현재 행 ID를 보존한다. 원문을 다시 파싱해 본 문서와 ID를 대응시키거나, 본 Editor에 임시 편집 후 undo하는 방식은 쓰지 않는다. 본 Editor를 이미 EditSession으로 소유하고 있다면 `session.editor().document().clone()`을 같은 방식으로 사용한다.

```rust
use hbs_doc::{Column, Edit, Editor};
use hbs_plan::{EditSession, compare_edits};

fn preview(editor: &Editor, catalog: &hbs_catalog::Catalog)
    -> Result<hbs_plan::EditImpacts, hbs_doc::EditError>
{
    let mut session = EditSession::new(editor.document().clone());
    let before = session.snapshot(Some(catalog));
    if let Some(row) = session.editor().document().rows().first() {
        session.apply(&[Edit::SetCell {
            row: row.id, column: Column::WindowTime, value: "400".into(),
        }])?;
    }
    Ok(compare_edits(&before, &session.snapshot(Some(catalog))))
}
```

이 함수는 본 Editor의 원문·revision·undo·redo를 바꾸지 않는다. 미리보기 전후 두 snapshot끼리만 비교하며 본 세션의 snapshot과 새 미리보기 세션의 snapshot을 섞으면 `DifferentEditSessions`다. 모델 계층은 본 Editor의 revision과 catalog를 보관해 미리보기가 현재 입력에 맞는지 확인하고, 수락하면 본 Editor에 실제 편집을 적용한 뒤 다시 계산한다. 복사한 현재 행의 ID는 대응하지만 미리보기에서 새로 발급한 ID는 본 Editor의 과거 삭제·undo 이력에 따른 다음 ID와 다를 수 있다. 새 ID를 본 문서의 확정 ID로 재사용하지 않는다. 이 정책에는 hbs_doc 접점 변경이 필요 없다.

`snapshot`은 그 시점의 T013 Plan·Relations·Wait 위치를 소유한 불변 `EditSnapshot`을 만든다. 수정 후 원래 값을 되돌린 스냅샷도 같은 세션이다. 행 삽입·삭제는 hbs_doc의 ID 정책을 따르므로 공통 행이 0개여도 같은 세션에서는 삽입/삭제로 처리한다. 새 Editor나 원문 재파싱에서 만든 세션은 내용이 같아도 다르다. Undo/redo는 ID를 복원하므로 비교할 수 있다.

`compare_edits(&before, &after) -> EditImpacts`는 항상 결과를 반환한다. 서로 다른 세션은 `DifferentEditSessions`, catalog의 버전·명령 전체·근거·제공 여부가 다르면 `DifferentCatalogs`다. 이때 `correspondence`가 미확정이며 `impacts`는 비어 있다. 행별 영향이나 대응을 지어내지 않는다. 동일한 내용을 가진 별도 Catalog 객체는 같고, `None`과 빈 Catalog는 다르다. 세션 확인은 원문 해시나 RowId 값으로 대신하지 않는다.

호환 입력에는 정확히 다섯 `EditImpact`가 나온다. 각 항목의 `change`는 Changed / NoChange / Undetermined(이유)다. 계산 가능한 관련 사실에 변경이 없을 때만 NoChange다. 동일한 미확정 사실끼리 비교해도 NoChange로 바꾸지 않는다. 미확정 영향을 표시할 때도 `notices`와 계산 가능한 전후 사실은 함께 보인다.

| kind | 비교와 반환 사실 |
|---|---|
| ActionOrderOrTime | Action 소속·Action/Wait 순서·WindowTime의 변경. 양쪽 슬롯의 action_order 및 공유 observation(규칙·결정 행 포함). 삽입/삭제·분류 변경도 다룬다. |
| ExpectTime | Expect WindowTime 변경. 두 공유 구간과 규칙. Action이 양쪽에 있고 공유 사실이 같으면 `ExpectTimeDoesNotExtendActionWindow`와 HC-047. Expect-only는 바뀐 최댓값. |
| ExpectPlacement | TC/Sequence 변경 또는 슬롯 안 파일 위치 변경. 전후 슬롯 사실, `EvidenceScopeChanges`(슬롯 이동), `ObservationAndConsumptionChange`(이동·재정렬), HC-061/066. 수신 범위의 실제 값은 `EvidenceRangeNotModeled`, 같은 슬롯 재정렬의 channel/id 판별은 `ChannelIdentityNotProvided`로 미확정이다. |
| WaitPlacement | 소속 또는 Action/Wait 순서 위치 변경. `WaitLocation { slot, action_index, direct_wait }`의 전후를 제공한다. 직접 대기값 변경도 이 항목에 담는다. 공유 cycle 미확정과 직접 위치 미확정을 혼합하지 않는다. |
| PersistentRelations | 양쪽 후보 링크의 키·끝점·중첩 시작·상태·끝점 슬롯의 차이. 새 중첩 시작, context 참조의 정의 후보 변화 등이 남는다. 복제 명령 사용 여부를 추정하지 않는다. |

관련 행·슬롯은 `rows`, `slots`, 근거는 `change.basis`다. `before`/`after`는 각각 `EditImpacts`가 공유 소유한 `SnapshotFacts`의 행·슬롯·Wait·자원 연결·context 연결·이벤트·역할 미확정·순서 미확정 그룹 표를 가리키는 `ImpactFactRef`다. `RelationOrderGroup(index)`는 `facts.relations.unordered_groups[index]`다. 없어진 슬롯은 before에만, 새 슬롯은 after에만 있다. 부재 슬롯을 0ms로 만들지 않는다. 같은 큰 슬롯을 바뀐 행마다 복사하지 않는다. 전후 시간 출처도 `StudioPlan`이다.

슬롯 내부의 네 영향은 편집된 행이 속한 전후 슬롯과 그 슬롯에 들어갈 수 있는 미배치 행에 한정해 미확정을 전파한다. 무관한 슬롯의 명령을 찾지 못했다는 이유로 편집한 슬롯의 Action 순서·공유 관측 구간·Wait 위치를 미확정으로 바꾸지 않는다. 같은 슬롯의 분류 미확정은 어느 종류인지 모르므로 네 항목에 보수적으로 영향을 준다. 슬롯 관측 미확정은 세 시간/Expect 항목에, Action 순서 미확정은 Wait 위치에도 전파한다. 같은 원인(`Issue`)은 한 영향 안에서 전후 사실에 반복되어도 한 번만 남긴다.

PersistentRelations는 문서 전체의 역할·키·순서 미확정을 계속 고려한다. 빈 역할 목록을 자원 영향 없음의 증명으로 쓰지 않는다. Wait 위치에서 큰 슬롯의 원인 목록을 복사하지 않고 `SlotActionOrderIncomplete(key)`로 해당 스냅샷의 `PlannedSlot::action_order`를 참조한다. 원문과 행 대응이 모두 같은 두 snapshot은 편집 범위를 정할 변화가 없으므로 기존처럼 전체 사실의 미확정을 확인한다. 주석·빈 줄만 바뀌고 데이터 행의 내용·ID·슬롯 안 위치가 그대로이면 지역 영향 범위는 비어 NoChange다. 같은 원문이어도 행 삭제·삽입으로 ID가 달라졌으면 해당 행의 전후 슬롯을 편집 범위로 삼는다.

## 12. T015 fixture·검증·비용

- `crates/hbs_plan/fixtures/relations.rs`: 문서 02 §3의 두 context 행, 가짜 역할·분류·context_param 공급자, 자원 시작/종료 fixture. 테스트에서만 포함하며 제품 fallback이 아니다.
- `tests/relations.rs`: TC 경계, 중첩 시작, orphan stop/reference, 미제공·빈 목록·Other, 모호한 키, exact 값, 복수 역할과 공급 목록 순서, 선형 관계 수, 작은 생성 입력의 결정성.
- `tests/relation_order.rs`: 정의 앞뒤의 Expect, 앞 슬롯과 같은 슬롯의 정의 후보 충돌, 분류 미확정, Action/Wait 순서, 다음 슬롯의 미확정 전파·해소, Expect 자원 역할, 모호한 마지막 시작 비선택, 연속 모호 슬롯의 선형 근거 크기.
- `tests/key_assumptions.rs`: HC-194/195 번호가 결과까지 남고, 인용값은 해석 후 비교하며 Unicode 정규화·둘레 공백 제거를 하지 않는지 확인한다.
- `tests/impact.rs`: 문서 03 §1 L19~L20의 Expect 1000→2000은 300 유지, Action 300→400은 400, Expect 슬롯 이동, 같은 슬롯 재정렬, 문서 02 §3 L54 Wait 이동, 겹침·context 변화, 미확정·세션 불일치·catalog 불일치.
- `tests/preview.rs`: 원문 치환·폼 편집·행 비교 적용으로 300→500 영향을 미리 보면서 본 Editor의 원문·revision·행 ID·undo·redo 보존. 새 미리보기 ID는 실제 적용 ID와 다를 수 있는 한계도 확인한다.
- `tests/impact_scope.rs`: 무관 슬롯·관련 슬롯의 명령 없음, 전후 슬롯의 미확정 범위, 미배치 행의 읽힌 번호에 따른 제외와 원인 중복 제거.
- `tests/contract.rs`의 F1 회귀는 waitTime/WindowTime 200/100·17/3·8/8·7/91에서 두 값을 독립 검증하고, `action_order`와 `observation` 양쪽의 HC-153을 각각 확인한다. T013 기존 기대값은 유지한다.

행 수 N, 공급된 역할 이벤트 수 R에 대해 이벤트·연결·순서 미확정 그룹의 전체 참조 수는 O(N+R)다. 같은 키의 모든 시작×종료 조합이나 시작×TC 조합을 만들지 않는다. context는 정의별 사실과 참조별 단일 후보 또는 공유 모호 그룹을 제공한다. 중첩 시작은 순서가 알려진 인접 연결 하나씩만 남긴다. Fact 원인 행은 각 연결 최대 3개이며 불명 역할·순서는 공유 표로 참조한다. 그룹의 이벤트·원인 행은 그룹 크기만큼 한 번 저장하며 각 링크에 복제하지 않는다. 역할 목록과 공급 문자열 자체의 크기는 입력 크기에 포함한다. 임의로 긴 공급 근거를 입력 크기와 무관한 상수로 보지는 않는다.

편집 결과는 다섯 항목으로 집계하고 양쪽 사실을 Arc로 한 번씩 공유한다. 결과 배열의 인덱스 차이는 행 변화가 아니므로 관계 비교는 `(RowId, role_index)`로 대응한다. 원문/line/span만 바뀐 설명 편집을 관계 변화로 세지 않는다. 순회 결과는 파일·숫자 슬롯 순서로 내며 HashMap 순회 순서에 의존하지 않는다. 백그라운드에서 계산하고 최신 입력 여부를 확인하는 책임은 모델 계층에 있다(PF-1·PF-3).

## 13. 증거 표현과 별도 판정 시점 (T017)

`calculate_analysis(&Document, Option<&Catalog>) -> Analysis`가 한 입력 쌍에서 계획·관계·증거·검사 사실을 함께 계산한다. 기존 `calculate`, `calculate_relations`, 편집 영향 API는 그대로다. 별도로 만든 Plan/Relations를 조합하는 입력 API는 없으므로 서로 다른 문서나 지식의 결과를 섞지 않는다.

| 표면 | 계약 |
|---|---|
| `Analysis { plan, relations, evidence, checks }` | 원래 Plan과 Relations 및 새 결과를 소유한다. 정확한 원문·catalog 버전·명령·근거는 `plan.inputs`에 한 번 보관한다. 모든 ID와 배열 인덱스는 이 Analysis 안에서만 유효하다. |
| `RowEvidence { row, slot, kind, status }` | 파일 순서의 행별 결과. `kind: Fact<EvidenceKind>`는 공급값·근거 또는 미제공·조회 실패 이유다. `Other` 원문도 보존한다. `slot`은 알려진 슬롯 또는 없음이다. |
| `EvidenceStatus::Expect { representation, judgment }` | 분류가 Expect인 모든 행에만 나온다. 표현의 세 알려진 갈래 또는 미확정과 별도 판정 사실이다. |
| `EvidenceStatus::CannotCheck(Fact<()>)` | 분류 미확정 또는 알려진 Action/Wait에 증거 종류가 공급된 경우. 증거 표현을 만들지 않으며 원인을 표시한다. |
| `representation: Fact<EvidenceShape>` | 수신 구간·끝 부근 지점·저장 데이터 연결 또는 `Undetermined(이유)`. 직접 근거 행은 현재 행이며 공유 관측의 근거는 `slot`으로 참조한다. |
| `judgment: Fact<()>` | 언제나 `Undetermined(JudgmentTimeUnspecified)`다. `Rule::JudgmentTiming`, HC-063, Q-52가 근거다. 숫자·증거 구간을 담을 수 없는 타입이다. |

알려진 Action/Wait에 증거 종류가 미제공이면 증거 결과의 대상이 아니다. 공급된 종류가 있으면 `Other`도 포함하여 `ClassificationEvidenceMismatch`로 남긴다(T017 결정 3). 분류 미확정 행은 모두 `CannotCheck`로 남기며 분류 이유와 `kind` 조회 결과를 각각 읽는다. 예를 들어 분류 미제공과 증거 종류 미제공이 동시에 있어도 둘이 합쳐지지 않는다.

| 공급 종류 | 계산·미정·근거 |
|---|---|
| `ReceptionWindow` | `ReceptionWindow { slot, start: 0, end: 관측 duration }`. 슬롯에 상대적인 계획 구간이다. 다음 슬롯으로 누적하거나 연결하지 않는다. 문서 03 §4 L55~L56, HC-060·HC-061·HC-205. |
| `StateCapture` | `NearObservationEnd { slot, observation_end }`. 숫자는 창의 경계이며 실제 확보 ms가 아니다. 예: “계획 300ms 창의 끝 부근”. 부근의 폭·정확한 지점은 없다. 문서 03 §4 L57, HC-062·HC-206. |
| `StoredResult` | `StoredResult { producer: Unspecified }`. 구간이나 시각이 없다. 데이터 연결의 다른 끝은 공급 통로에 없어 정할 수 없다. 문서 03 §2 L36·§4 L59, HC-064. |
| `Other(raw)` | `OtherEvidenceKind(raw)`로 미확정. 원문은 kind와 이유에 그대로 보존한다. 카드 예외를 이름·Params·lifecycle·effect·KB 글자로 해석하지 않는다(HC-065·HC-190). |
| 종류 미제공 | `EvidenceKindNotProvided`. 명령이 없다는 뜻이 아니다. |
| 명령/지식/분류 미확정 | `CommandMissing`, `CatalogUnavailable`, `AmbiguousCommand`, `ClassificationNotProvided`, `OtherClassification`, 이름 판독 실패를 각각 구별한다. 분류 미확정에는 표현 대신 `CannotCheck`를 준다. |

수신·상태의 관측 창이 미확정이면 표현은 `SlotObservationIncomplete(slot)`이다. 호출자는 `plan.slots`의 같은 키에서 `observation.outcome`, `rows`, `basis`, 결정 행을 함께 표시한다. 소속 자체가 없으면 `EvidenceRowUnplaced`이며 해당 행의 `plan.order.gaps`가 원래 번호 사유를 보관한다. 저장 결과 검사는 관측 창에 의존하지 않는다. 증거 종류가 미제공인 경우 먼저 그 사유를 내며 다른 슬롯 미확정도 원래 Plan에서 볼 수 있다.

공유 관측의 모든 원인 행·catalog 근거를 Expect마다 복제하지 않는다. `RowEvidence.slot`과 위 간접 사유가 공유 사실로 연결한다. `kind.basis`에는 이름 조회·증거 종류의 공급 근거와 `CatalogEvidence`, 그 조회·판독의 가정이 남는다. `representation.basis`에는 이 근거와 분류·`EvidenceEligibility`의 근거, 해당 증거 규칙과 가정 HC-205/206 등이 남는다(3절). 분류 근거를 `kind`로 옮기거나 공유 관측의 계산 가정을 표현에 복제하지 않는다. `Evidence::Unverified`는 표현이 계산되어도 유지되므로 **연동 미검증** 표시가 필요하다. 같은 슬롯의 파일 순서는 Expect 평가·프레임 소비 순서가 아니며, channel/id 판별과 기존 편집 영향의 `EvidenceRangeNotModeled` 계약은 이번에 변경하지 않는다.

문서 03 §1 L19~L20의 Action 100/300 + Expect 1000은 수신이면 0~300ms, 상태면 300ms 창의 끝 부근, 저장이면 구간 없는 연결이다. 판정 완료는 세 경우 모두 정할 수 없다(§4 L58, §7 L93). T035의 조건 대기 상한은 6.1절의 별도 사실이며 증거 구간이나 판정 시점이 아니다. 조건 대기 때문에 슬롯 공유 관측이 미확정이면 수신·상태 표현에도 기존 `SlotObservationIncomplete`가 적용된다.

## 14. Studio 검사 사실 (T017)

`Analysis.checks`는 `StudioCheck { source, kind, target, fact }` 목록이다. `source`는 항상 `CheckSource::Studio`다. `target`은 행 ID 또는 같은 Analysis의 `relations.resources`, `contexts`, `unknown_roles` 인덱스다. `fact.rows`와 `basis`는 검사 대상 사실의 근거 행·규칙·가정·공급 근거와 해당 검사 규칙을 3절대로 보존한다. 문서 명시 HC는 규칙의 참조로 읽으며 `assumptions`에도 있는지는 약속하지 않는다. 입력 식별은 `analysis.plan.inputs`이며 호출자는 계산 당시 revision을 따로 연결한다.

| `fact.outcome` | 표시 의미 |
|---|---|
| `Determined(CheckMatch::Applies)` | Studio가 확인한 이 조건에 해당함. hilbench 오류·경고 판정이 아니다. |
| `Determined(CheckMatch::DoesNotApply)` | 검사 가능한 이 대상에서 이 조건에 해당하지 않음. |
| `Undetermined(issues)` | 검사할 수 없음. 원인 행과 이유를 표시한다. 0개 문제나 통과로 바꾸지 않는다. |

| `CheckKind` | 대상과 규칙 |
|---|---|
| `ExplicitWaitTime` | Wait로 분류된 행의 명시 waitTime. 빈 값 또는 ASCII 숫자로 읽은 0만 해당함이다. 읽힌 양수는 해당하지 않는다(문서 03 §3 L48, HC-056·HC-189, T017 결정 2). |
| `ActiveResource` | T015 자원 연결 하나. 상태가 계산된 경우에만 `StopWithoutStart` 또는 `overlaps_previous`가 있는 재시작을 해당함으로 낸다. 그 외 계산된 연결은 해당하지 않음이다(문서 03 §5 L69, HC-072). |
| `ReferenceBeforeDefinition` | T015 context 연결 중 참조가 있는 것. 계산된 `ReferenceWithoutDefinition`만 해당함이다. 정의 자체는 이 검사의 대상이 아니다(문서 02 §3 L60, HC-109). |

waitTime 부호·소수·단위·둘레 공백·대소문자 후보·중복·문법 불명은 검사 불가다. 기존 `WaitTimeNotation`, `DocumentInput`, `AmbiguousWaitTime` 등을 보존하며 규칙은 Q-43을 가리킨다. ASCII 숫자의 u64 범위 초과도 `WaitTimeOverflow`이며 값을 만들지 않는다. waitTime 키가 없다고 확정되는 행은 **분류와 관계없이 대상 목록에 넣지 않는다**. WindowTime이 빈 값이나 미확정이어도 명시 waitTime 검사로 바뀌지 않는다. 분류를 모르는 행에 명시 waitTime 키가 있으면 Wait 여부를 검사할 수 없어 분류 사유를 가진 검사 불가 항목을 낸다. 키가 있는지 정할 수 없으면(Params 판독 불가, 대소문자 후보 등) 대상에서 빼지 않고 `DocumentInput`의 판독 사유를 가진 검사 불가 항목을 낸다. 키 유무는 Wait의 직접 대기와 같은 `Params::lookup("waitTime")`으로 읽으며 표기 규칙을 추가하지 않는다(Q-43). 알려진 Action·Expect는 기존처럼 이 검사의 대상이 아니다.

T035의 조건 최대 대기 값을 이 검사에 넣지 않는다. 공급 키 누락·빈 최대값·0은 조건 상한의 미확정 이유일 뿐 timeout 필수 위반이나 build 오류 판정이 아니다. Wait 분류와 대기 성격이 충돌한 행의 명시 waitTime은 직접 대기의 불일치 이유 때문에 검사 불가로 남는다.

자원·context는 연결 상태가 미확정이면 그 이유 목록을 그대로 잇는다. `RelationParticipationIncomplete`는 `unknown_roles` 및 키 불명 이벤트, `RelationOrderIncomplete`는 `gaps`, `RelationSlotOrderUnspecified`는 영역·키·슬롯의 `unordered_groups`를 따라간다. 끝점이 없다는 것만으로 시작/정의 부재를 단정하지 않는다. 모든 연결의 `ConnectionCertainty::Candidate`도 유지한다(HC-069). 역할 미제공·빈 목록·Other 때문에 아예 연결이 없는 행도 빠지지 않도록 각 `unknown_roles` 항목에서 자원·참조 검사 불가를 각각 낸다(HC-190).

`analysis.check_summary(kind)`는 `applies / does_not_apply / cannot_check` 개수를 함께 반환한다. `analysis.has_unchecked()`는 세 검사 중 하나라도 검사 불가인지 알려 준다. 대상이 없는 검사는 세 수가 0이며 검사 수행·성공을 뜻하지 않는다. 이 집계는 세 Studio 조건의 집계로, 별도의 `evidence.status` 분류 불일치까지 합친 것이 아니다. UI는 증거의 `CannotCheck`도 해당 행에 표시해야 한다.

```rust
use hbs_catalog::Catalog;
use hbs_doc::Document;
use hbs_plan::{calculate_analysis, Analysis, CheckKind, EvidenceStatus, Outcome};

fn prepare_analysis(document: &Document, catalog: Option<&Catalog>) -> Analysis {
    let analysis = calculate_analysis(document, catalog);
    for row in &analysis.evidence {
        match &row.status {
            EvidenceStatus::Expect { representation, judgment } => {
                // representation과 판정 완료의 judgment를 따로 표시한다.
                // row.slot의 observation 근거도 같은 analysis.plan에서 읽는다.
                let _ = (&representation.outcome, &judgment.outcome);
            }
            EvidenceStatus::CannotCheck(fact) => {
                if let Outcome::Undetermined(issues) = &fact.outcome {
                    let _ = issues; // 행의 검사 불가 사유
                }
            }
        }
    }
    let counts = analysis.check_summary(CheckKind::ActiveResource);
    let _ = (counts.applies, counts.does_not_apply, counts.cannot_check);
    analysis
}
```

호출자가 가정하면 안 되는 것:

- 계획 증거 구간이 실제 프레임 수신 시각이라는 것, 상태 확보의 숫자 경계가 정확한 확보 시각이라는 것.
- 판정 시점이 증거 확보와 같다는 것, 알 수 없는 판정을 PASS/FAIL로 대신하는 것.
- “해당함”이 0개이면 문제가 없다는 것. 검사 불가 수와 대상 범위를 함께 표시해야 한다.
- Studio 계산을 hilbench 정적 검사·build 검사·lint 결과로 표시하는 것. Q-17·Q-27의 출력 통로는 미정이다.

## 15. T017 fixture·검증·비용

- `fixtures/evidence.rs`: 문서 03의 100/300+1000 숫자 예제와 가짜 증거 종류 공급 함수. 다른 트랙은 기존 fixture처럼 `#[path]`로 시험에 포함한다. 가짜 미검증 근거와 종류 미제공을 직접 선택할 수 있다.
- `tests/evidence.rs`: 세 표현·미제공·Other 원문·분류 불일치, 비인접 슬롯, 미확정 전파, 판정 분리, 공급 근거, 이름으로 의미를 메우지 않음을 확인한다.
- `tests/checks.rs`: 문서 02의 waitTime=100과 빈 값/0/미정 표기, 세 상태·출처·입력, 후보 관계의 확정된 상태와 미확정 사유, 링크 없는 불완전 역할 목록을 검증한다.
- `tests/command_reading.rs`: 인용/비인용 앞뒤 공백·탭·Unicode 공백에서 분류와 역할의 판독 일치, 원문 보존, 기존 다른 사유의 보존을 검증한다.
- `tests/relation_order.rs::earlier_start_does_not_choose_first_of_multiple_unordered_stops`: T015 r2 F1의 여러 종료 후보에서 첫 종료를 선택하는 변이를 잡는다.
- `tests/analysis_properties.rs`: 고정 seed 384개 작은 임의 입력의 결정성·총체성·원문·참조·명시적 미확정, 96개 숫자 예제의 독립 문서 규칙, 한 슬롯의 원인 목록을 Expect마다 복제하지 않는 구조를 검증한다.

새 출력은 행 N, 공급 역할 이벤트 R에 대해 O(N+R)개다. 증거는 행당 최대 하나이며 직접 근거 행은 하나, 공유 관측 원인은 슬롯 표에 한 번 둔다. 검사는 명시 Wait/분류 미확정 행, 자원 연결, context 참조 연결, 역할 미확정 항목당 상수 개다. 모든 시작×종료 또는 원인 행×Expect 조합을 저장하지 않는다. 공급 원문·근거 자체의 크기는 입력 크기에 포함하며, 기존 Plan/Relations 비용은 그대로다. 결과의 계획과 관계는 한 번씩만 계산한다.

측정 명령은 `cargo run --release --locked -p hbs_plan --example measure_analysis`다. 1만 가짜 행, 증거 세 종류·Other·미제공, 자원·context와 명시 waitTime=0을 포함한다. 워밍업 1회 뒤 7회이며 `calculate_analysis` 전체(계획·관계·증거·검사·입력 복사)를 잰다. 파싱과 결과 해제는 제외한다. 증거와 검사의 합산 계산 경로 측정이며 각 단계만의 순수 시간으로 해석하지 않는다. 표본 간 결과를 누적하지 않고 시간 통과 기준도 없다. 실제 수치는 작업 보고서에 남긴다.

## 16. T035 fixture·검증

- `fixtures/conditional_wait.rs`: 읽을 수 있는 가짜 Params 키와 조건 대기 성격을 공급하는 테스트 전용 fixture. 분류 미제공인 기본 경우를 포함한다. 다른 트랙도 기존 fixture처럼 `#[path]`로 포함해 사용할 수 있다. 제품 fallback이 아니다.
- `tests/conditional_wait.rs`: T034의 `hbs_catalog/fixtures/waits.rs`를 수정 없이 포함한다. 다섯 공급 상태, 별도 가짜 공급자의 유효 상한·alias·근거, 분류 조합, 키 글자 보존·판독 불가·값 표기, 슬롯 cycle 미정, 직접 대기와의 분리, 이름/키에서 추론하지 않음을 검증한다.
- `tests/conditional_wait_properties.rs`: 작은 임의 문서와 Direct·Conditional·Other·미제공을 섞은 명령 지식에서 계산의 결정성·총체성과 미확정 이유 보존을 확인한다. 입력을 작게 제한하고 결과 이력을 누적하지 않는다.
- `tests/checks.rs`: T031 r1 F1의 `waitTime` 존재 판독을 보강한다. `ParamKeyCase`, `SurroundingWhitespace`, `InvalidParamPair`, `EmptyParamPair`, `MalformedRow`를 분류 미확정 명령과 원문 Wait 행에서 확인한다. 잘못된 CSV 때문에 분류 자체가 불가능한 경우도 원문과 문서 판독 이유를 유지한다. 공백·빈 쌍만 키 부재로 건너뛰는 M9·M10 변이의 실패 확인은 T035 보고서에 남긴다.

T013·T015·T017·T031의 기존 기대값은 바꾸지 않는다. 새로운 시간 사실은 행마다 상수 개이며 모든 상한의 합계나 행 사이 시간축을 만들지 않는다. 공급 문자열·근거 크기는 입력 크기에 포함한다. 검증 진입점은 T035 지시서를 전달한 gate이며 실제 hilbench 연동 확인을 대신하지 않는다.
