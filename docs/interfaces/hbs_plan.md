# 실행 계획 접점 제안 — hbs_plan

- 상태: T013 r1의 첫 제안. 리뷰·병합 전에는 확정 접점이 아니다.
- 범위: 실행 순서, 행 분류, 공유 관측 창, 직접 Wait. 일반 의존성은 `hbs_doc`, `hbs_catalog`뿐이며 파일·프로세스·네트워크·화면 API가 없다.
- 근거: 문서 03 §1 L8~L20, §3 L42~L51; 문서 02 §1 L20, §3 L52~L58; HC-040~HC-059, HC-147~HC-154, HC-187~HC-189.

## 1. 보장과 이번 범위

`interfaces.md` 4.6의 각 보장과 대응한다.

| 보장 | 이번 제안 |
|---|---|
| 실패하지 않고 결정적인 계산 | 메모리의 `Document`와 선택적 `Catalog`에서 항상 `Plan`을 반환한다. 깨진 행·미확정 구역·빈 문서·미제공 지식도 결과다. 같은 입력 객체와 내용으로 계산하면 같은 결과다. |
| 파생 사실의 규칙과 근거 행 | `Fact`의 `basis`와 `rows`, 관측 구간의 `Observation::determined_by`를 제공한다. `Rule::reference()`는 문서 절·줄과 HC ID를 반환한다. |
| 모든 분류의 미확정과 전파 | `Outcome::Undetermined(Vec<Issue>)`에 typed 이유를 담는다. 분류·시간·소속이 미확정이면 영향을 받는 슬롯을 확정값으로 표시하지 않는다. 상세 범위는 4·5절. |
| 모든 시간은 계획값 | `Plan::source == TimeSource::StudioPlan`, `PlannedMillis`를 사용한다. 실측 시간, live 위치, 전체 실행 시간의 합계는 없다. |
| start/stop은 확정 불가 시 후보 | 다음 작업. 이번에는 자원 연결이나 후보 API가 없다. |
| 빈 WindowTime을 실행 모델에서 해석 | 원래 `Reading<u64>`를 보존한 채 별도의 `window` 사실을 만든다. 빈 셀과 `-`의 0 해석 근거를 구분한다. |
| 편집 영향 안내 | 다음 작업. 편집·이동의 의미 차이나 변경 영향 API가 없다. |

조건 대기 timeout, 증거 종류·판정 시점, 지속 자원, context 흐름, Studio 검사, 디버그 재생, 실제 실행 관찰도 이번 범위 밖이다. 잘못된 waitTime의 미확정 이유는 제공하지만 이를 hilbench build 검사 결과로 표현하지 않는다(문서 03 §3 L48, HC-056).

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
| `ExecutionOrder` | 정렬된 `known_slots`, 파일 순서의 `gaps`, 정렬·해석 근거. |
| `SlotKey { tc, sequence }` | 읽힌 숫자 쌍. TC 다음 Sequence로 비교한다. `RowId`와 무관하다. |
| `PlannedSlot::rows` | 그 키로 묶인 행의 파일 순서. 떨어져 있던 행도 포함한다. |
| `PlannedSlot::action_order` | Action과 Wait의 파일 순서 또는 미확정. Expect는 이 목록에 넣지 않고 슬롯 rows에 보존한다. |
| `PlannedSlot::observation` | 계획 공유 관측 구간 또는 미확정. |
| `Fact<T> { outcome, rows, basis }` | 결과와 계산에 사용한 행 전체, 계산 근거. `value()`는 Determined의 참조만 주므로 None이면 outcome의 이유도 표시해야 한다. |
| `Observation { duration, rule, determined_by }` | 계획 공유 관측 ms, 네 관측 규칙 중 적용한 하나, 값을 결정한 행들. 최댓값 동률이면 모두 반환한다. |
| `DirectWait { duration, source }` | 계획 직접 대기 ms와 `ExplicitParam` / `WindowTime` 선택 근거. 공유 창과 더하지 않는다. |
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

`Basis`는 다음 세 항목을 분리한다. 각 목록은 처음 쓰인 순서이며 같은 항목의 중복을 제거한다.

| 항목 | 의미 |
|---|---|
| `rules: Vec<Rule>` | 계산에서 사용한 규칙. `Rule::reference()`가 문서 절·줄 및 HC ID를 준다. |
| `assumptions: Vec<&'static str>` | 문서 읽기와 Studio 계산에 사용한 HC ID. HC-020처럼 문서 명시 해석도 포함한다. 목록의 존재는 실제 연동 확인을 뜻하지 않는다. |
| `catalog_evidence: Vec<Evidence>` | 조회 비교 정책, 일치한 이름·alias, 공급 분류의 근거. 미검증 근거의 HC ID를 보존한다. |

`Outcome::Determined`는 계산 가능한 값이라는 뜻이며 **hilbench에서 확인됨**이 아니다. 모든 시간은 "계획(Studio 계산)"으로 표시하고, `catalog_evidence`에 `Evidence::Unverified`가 있으면 공급값의 "연동 미검증"도 표시한다. 계산 가정과 공급값 검증을 분리하는 것은 가정 대장 §17의 규칙이다. `Evidence::Confirmed`는 공급자의 주장이지 이 모듈의 설치본 검증 결과가 아니다.

행의 분류 근거는 `Catalog::lookup`이 정한다. `CommandKind::Other`의 원문을 버리지 않으며 이름·alias·접두사·lifecycle·effect·KB 본문으로 분류를 메우지 않는다. 하나의 명령에 이름과 alias가 함께 일치해도 catalog가 Unique로 반환하면 그 명령을 쓰고, 서로 다른 명령에 일치하면 후보 인덱스를 모두 남긴다. 인덱스는 `inputs.catalog.commands`의 해당 스냅샷 위치다.

## 4. 실행 순서와 소속 미확정

양쪽 번호가 읽힌 행만 `SlotKey`로 묶고 TC# 오름차순, 그 안에서 Sequence 오름차순으로 정렬한다(문서 03 §1 L8, HC-040·HC-149). 같은 키의 행은 인접 여부와 무관하게 하나의 슬롯이며 행 순서는 파일 순서다(L9, HC-041). Action 순서에는 Wait도 들어가며 이 경우 HC-153을 남긴다.

번호를 읽지 못한 행은 `Plan::rows`와 `order.gaps`에 남는다. 빈 셀, dash, 읽지 못한 숫자 표기, 깨진 행, 열린 인용 뒤 미확정 구역을 모두 포함한다. `OrderGap::issues`에는 어느 컬럼과 입력 상태 때문에 소속을 정하지 못했는지 남는다.

| 읽힌 번호 | 미확정 범위와 전파 |
|---|---|
| TC는 읽힘, Sequence는 미확정 | `OrderScope::TestCase(tc)`. 그 TC의 알려진 슬롯들에 행이 더 속할 가능성을 배제할 수 없으므로 해당 TC의 action_order와 observation이 모두 미확정이다. 다른 TC는 계산할 수 있다. |
| TC가 미확정 | `OrderScope::AllTestCases`. Sequence를 읽었더라도 전체 TC 범위의 소속·순서를 보수적으로 미확정으로 둔다. 모든 알려진 슬롯의 action_order와 observation이 미확정이다. |

`known_slots`는 알려진 키 사이의 정렬 결과다. gaps가 있으면 이를 완전한 실행 순서로 표시하거나 재생하면 안 된다. 위치가 불명인 행을 파일 위치의 앞뒤 슬롯에 임의로 끼우지 않으며 가상의 TC/Sequence를 발급하지 않는다.

전파된 `Reason::UnplacedRows(scope)`는 원인 행의 **간접 참조**다. 같은 scope의 `order.gaps`에서 원인 행과 입력 상태를 얻고, 해당 RowId의 `PlannedRow`에서 원문 Span을 찾는다. AllTestCases와 특정 TC의 gap이 함께 있으면 전역 scope의 gap만으로도 모든 슬롯이 미확정임을 설명하며 원래 TC별 gap도 `order.gaps`에 보존한다. 슬롯마다 모든 미배치 행을 복사하지 않아 행 수×슬롯 수에 비례하는 원인 목록을 만들지 않는다.

## 5. 공유 관측 구간과 WindowTime

관측 구간을 결정하기 전에 슬롯 행 전체의 분류·WindowTime 및 직접 Wait의 미확정 이유를 모은다. 어느 하나라도 미확정이면 그 행을 제외한 나머지의 최댓값을 내지 않는다. 이 보수적 정책은 Action이 있는 슬롯의 Expect WindowTime 미확정에도 적용한다. 소속 미확정은 4절 범위로 전파한다. legacy Timeout 헤더에서는 모든 슬롯 관측 구간이 미확정이다(HC-147).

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

`CommandKind::Wait`는 공급자가 **문서 03 §3 L42~L48의 직접 대기 의미**로 분류한 경우에만 넘긴다. 조건 대기나 이 의미를 확인할 수 없는 명령은 `Other` 또는 분류 미제공으로 전달해야 한다. 이 모듈은 명령 이름을 검사해 분류를 수정하지 않는다. 조건 대기 timeout을 일반 Wait로 분류한 잘못된 입력을 이름으로 보정할 수 없다(HC-059·HC-154, Q-26).

직접 대기는 `row.params.lookup("waitTime")` 결과로 정한다.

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

Wait의 파일상 순서는 유지하지만 직접 대기의 시작 시각, "남은 창"의 기준 시점, residual 대기, overrun, 슬롯 실제 완료 시점은 계산하지 않는다. 이번 결과에는 실행 전체 시간의 합계나 조건 대기 timeout 값도 없다.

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

이유를 문자열로 비교하지 않는다. 같은 슬롯에서 여러 원인이 생길 수 있으므로 목록 전체를 확인한다. `Issue::row`가 있으면 `Plan::rows`의 ID를 통해 원문을 찾으며, 미확정 행을 제거하거나 임의 값으로 고쳐 쓰지 않는다.

## 8. 기대는 가정과 호출자의 금지 추론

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

호출자는 Determined를 실행 가능·검사 성공·HW PASS로 해석하면 안 된다. 계획 ms를 실측·정확한 명령 시작 시각·전체 실행 시간으로 표시하면 안 된다. 같은 버전 문자열을 호환성 증명으로 쓰거나 분류 미제공을 이름으로 메우면 안 된다. 빈 Catalog 대신 fixture나 내장 목록을 사용하는 fallback도 없다.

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

검증 진입점은 T013 지시서를 전달한 gate다. 1만 행의 가짜 자료를 이용한 release 계획 계산과 편집 후 재계산 측정은 작업 보고서에 조건·방법·결과를 남긴다. 계산 시험과 성능 측정은 실제 hilbench 연동 완료의 근거가 아니다.
