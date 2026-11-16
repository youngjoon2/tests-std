# 디버그 백엔드 접점 제안 — hbs_debug

- 상태: T019 r2의 수정 제안. 리뷰·병합 전에는 확정 접점이 아니다.
- 범위: 메모리의 실행 계획을 걷는 계획 재생. `hbs_plan` T013의 확정 표면과 `hbs_doc`의 RowId·Revision을 쓴다. 파일·프로세스·네트워크·시계·화면 호출은 없다.
- 근거: `interfaces.md` 4.8 L119~L125, `ux.md` 7 L202~L211, DBG-1·DBG-3·DIAG-6, T019 매니저 결정 1~12 및 r2 결정 1~3.

## 1. 보장과 범위

| 4.8의 보장 | 이번 구현 |
|---|---|
| L119 하나의 세션, 방식별 조작 가능 여부 | `Session`, `Mode::PlanReplay`, `availability`. pause는 `NoPauseTarget`이다. |
| L120 모든 위치의 출처 | `Position`, `OperationResult`, `ResolvedBreakpoint`, `ReplayRow`는 `Source::Plan`이다. |
| L121 백엔드보다 세밀한 위치를 만들지 않음 | 실행 계획이 준 Action 순서만 걷는다. 미확정 슬롯의 내부는 만들지 않는다. 관찰은 다음 작업이다. |
| L122 revision 또는 실행 복사본에 묶임 | 하나의 문서 revision과 정확한 catalog 입력에 묶이고, 변경 알림을 받으면 낡음이다. 실행 복사본은 다음 작업이다. |
| L123 breakpoint 해소·미해소 보고 | 시작 및 세션 중 변경 즉시 해소한다(T019 결정 6). 미해소 ID도 유지한다. |
| L124 방식별 진행 단위 | `ProgressUnit::Command`. 행 걸음은 Action·Wait이고 Expect는 슬롯의 관측이다(T019 결정 2). |
| L125 live capabilities·제안 계약 | 이번에 구현하지 않는다. 없는 방식의 enum 값이나 빈 백엔드 분기도 없다. |

계획 재생은 실행기·판정기가 아니다. 지속 자원·context(T015), 증거 종류·판정 시점(T017), 관찰(M6), live 제어(M7), 키 배치·세션 시작 키·gutter·색은 범위 밖이다. breakpoint 저장과 다시 연 파일에 대한 대응, 계획 재계산, 여러 세션 조율은 모델 계층 책임이다.

## 2. 공개 표면과 사용

| 표면 | 의미 |
|---|---|
| `Session::start(Arc<Plan>, Revision, &Breakpoints)` | `Result<Session, InvalidPlan>`. 처음 알려진 슬롯 경계에 멈춘다. 슬롯이 없으면 PlanEnd다. |
| `mode`, `progress_unit`, `revision`, `freshness`, `state` | 방식, 진행 단위, 시작 revision, 현재/낡음, Paused/Stopped를 구분한다. |
| `plan()` | 세션이 붙잡은 불변 계획. 입력 원문·catalog와 원래 사실·근거를 읽는다. |
| `position()` | 현재 위치와 근거의 대여. 슬롯의 Action 순서·관측 사실, 명령 행의 분류·직접 대기 사실을 원래대로 조회한다. |
| `availability(Operation)` | 상태를 바꾸지 않는 `Result<(), Unavailable>`. |
| `execute(Operation)` | 출처, 결과, 도착 위치, hit breakpoint 목록, 건너뛴 미확정 슬롯을 반환한다. |
| `gaps()` | 시작부터 이용 가능한 모든 `OrderGap`과 원인. 위치를 정하지 못한 행을 숨기지 않는다. |
| `rows()`, `row(RowId)` | 모든 계획 행의 걸음/비걸음 상태와 원문 위치. ID 조회는 색인을 쓴다. |
| `Breakpoints::new`, `set`, `rows` | 세션과 별도로 호출자가 소유하는 행 ID 집합. 중복 제거, 삽입 순서 유지. |
| `breakpoints`, `breakpoint_resolutions` | 세션에 적용된 집합과 각 행의 해소 결과. |
| `set_breakpoint(&mut Breakpoints, RowId, bool)` | 호출자의 집합을 갱신하고 세션에 즉시 적용한다. 끈 행도 해소 결과를 반환하지만 더 이상 정지 대상은 아니다. |
| `replace_breakpoints(&Breakpoints)` | 호출자의 전체 집합을 즉시 적용한다. 미해소 항목을 제거하지 않는다. |
| `observe_inputs(Revision, Option<&CatalogInput>)` | 현재 입력을 알린다. 시작 입력과 다르면 낡음이 되고 이후 되돌아와도 복구하지 않는다. |

```rust
use std::sync::Arc;
use hbs_debug::{Breakpoints, InvalidPlan, Operation, Session};
use hbs_doc::Revision;
use hbs_plan::Plan;

fn replay(plan: Arc<Plan>, revision: Revision) -> Result<Session, InvalidPlan> {
    let breakpoints = Breakpoints::default();
    let mut session = Session::start(plan, revision, &breakpoints)?;
    // 시작부터 gaps(), rows(), breakpoint_resolutions()를 UI에 연결한다.
    if session.availability(Operation::StepIn).is_ok() {
        let result = session.execute(Operation::StepIn);
        // result.position.source와 freshness를 위치와 함께 표시한다.
        // result.skipped_slots의 미확정 이유도 표시한다.
        let _ = result;
    }
    Ok(session)
}
```

`RowId`와 `Revision`은 하나의 문서/Editor 계보 안에서만 비교할 수 있다(`hbs_doc.md` 2·6.3·6.4). start의 revision이 그 계획을 만든 revision이라는 연결은 호출자가 보장한다. `Plan` 자체에는 revision이 없다. 서로 다른 문서가 같은 숫자의 RowId를 발급했는지 여기서 식별할 수 없다. 다른 문서의 breakpoint나 새로 파싱한 문서의 ID를 가져오면 안 된다. 없는 ID는 `RowAbsent`로 드러나지만, 값이 우연히 같은 다른 문서의 ID를 감지한다는 약속은 하지 않는다.

불변 계획은 Arc로 소유한다. 입력 구조를 고치거나 다시 정렬·분류하지 않는다. 공개 Plan DTO의 중복 행·슬롯, 빠진 참조, 중복 배치, 어떤 슬롯/gap에도 없는 행, Action 순서의 비명령·중복·다른 슬롯 행, 원인 없는 미확정은 `InvalidPlan`으로 거절한다. 이는 구조 검증이며 hilbench 검사나 Plan 재계산이 아니다. 정상적인 미확정 계획은 세션 시작 실패가 아니다.

## 3. 위치와 모든 행의 설명

| `Location` | 뜻 |
|---|---|
| `SlotBoundary(SlotKey)` | 슬롯에 들어가기 전. 미확정 슬롯도 이 자리는 있다. |
| `Command { slot, row }` | 확정된 Action 순서의 한 행. Action 또는 Wait다. |
| `SlotEnd(SlotKey)` | 마지막 명령 뒤, 다음 슬롯 경계 앞. Expect-only 슬롯에도 있다. 미확정 슬롯에는 없다. |
| `PlanEnd` | 알려진 경로의 끝. 미배치/미확정이 있으면 완전한 실행 경로를 확인했다는 뜻이 아니다. |

`Position`에는 출처·시작 revision·낡음·위치, 실행 순서 `order_basis`, 슬롯 사실 참조, 명령 행 참조, 슬롯의 관측 행 ID 목록이 있다. 관측 행 목록은 파일 순서이며 Expect 사이의 실행 순서가 아니다(문서 03 §4 L55~L62, HC-060~HC-066). 슬롯 경계·명령·슬롯 끝에서 같은 관측 목록을 읽는다. PlanEnd에는 현재 슬롯/명령이 없다.

`order_incomplete`는 실행 계획의 `order.gaps`가 준 scope를 그대로 적용한다(`hbs_plan.md` 4절, T019 r2 결정 1·2). `OrderScope::AllTestCases`이면 모든 알려진 슬롯의 경계·명령·끝에서 true다. `OrderScope::TestCase(tc)`이면 그 TC에 속한 모든 위치에서 true다. 재생이 행의 번호를 다시 해석하거나 범위를 계산하지 않는다. 원인 행과 입력 상태는 `gaps()`에서 읽는다.

`TestCase(tc)` 범위 안에 알려진 슬롯이 하나도 없으면, 실행 순서에서 그 TC가 놓일 자리 바로 뒤의 첫 위치인 슬롯 경계에만 true를 붙인다. 그 슬롯의 명령·끝이나 뒤의 슬롯까지 전파하지 않는다. 뒤에 알려진 슬롯이 없으면 PlanEnd에 붙는다. 예를 들어 알려진 슬롯이 (2,1)이고 TC 1의 Sequence 미확정 행이 있으면, (2,1)의 경계는 true지만 명령과 슬롯 끝은 false다. 다른 gap이 같은 위치에 영향을 주면 그 범위의 표시는 함께 적용된다. PlanEnd에서는 알려진 슬롯의 유무와 관계없이 gap이 하나라도 있으면 true이고, gap이 없으면 false다.

따라서 이 표시는 "이 위치가 속한 범위에, 또는 이 위치에 오기 직전의 자리에, 자리를 정하지 못한 행이 있을 수 있다"는 뜻이다. 슬롯 내부의 `action_order` 미확정과는 별개다. TC를 읽지 못하고 Sequence만 읽은 행은 모든 TC의 실행 순서를 불완전하게 만들지만, Sequence가 다른 슬롯의 Action 순서는 확정일 수 있다. 반대로 분류만 미확정이고 gap이 없는 슬롯은 `order_incomplete`가 false이며, 진입 불가와 그 원인은 원래 `action_order`로 드러난다. 슬롯 사실의 `Reason::UnplacedRows(scope)`와 그 간접 원인 참조는 실행 계획 접점 4절의 계약을 그대로 유지한다.

`rows()`는 계획의 파일 순서로 모든 행을 반환한다. 각 행은 정확히 하나의 `RowDisposition`이다.

| 상태 | 뜻 |
|---|---|
| Command | 걸음이 서는 행과 위치. |
| Observation | Expect. 걸음은 없고 해당 슬롯의 관측이다. |
| ClassificationUndetermined | 분류를 모르는 행, 원래 classification의 issues와 슬롯. |
| SlotOrderUndetermined | 분류는 Action/Wait지만 슬롯 내부 순서가 미확정. 원래 action_order의 issues와 슬롯. |
| Unplaced | 실행 순서에서 자리를 정하지 못한 행, 원래 gap 전체. |

미배치가 가장 우선한다. 나머지는 분류가 확정된 Expect면 Observation, 분류 미확정이면 ClassificationUndetermined, Action/Wait면 순서 확정 여부에 따른다. 슬롯 내부가 미확정이라고 그 안의 알려진 Action만 걷지 않는다. 원문은 계획의 `inputs.document_source`와 행의 Span으로 읽는다. 잘못된 원문을 지우거나 고치지 않는다.

## 4. 조작 표

`ux.md` 7 L202~L208과 T019 결정 3·7·10의 계획 재생 규칙이다. 모든 이동은 **현재 위치 제외, 목적 위치 포함** 범위에서 가장 먼저 만나는 해소된 breakpoint에 멈춘다. 현재 breakpoint에서 출발할 수 있다. 같은 위치에 여러 행의 breakpoint가 있으면 전부 `hit_breakpoints`로 반환한다.

| 현재 위치 | continue | step over | step in | step out | pause | stop |
|---|---|---|---|---|---|---|
| 확정 슬롯 경계 | 다음 breakpoint 또는 PlanEnd | 다음 슬롯 경계, 없으면 PlanEnd | 첫 명령; 명령 없으면 SlotEnd | 다음 TC의 첫 슬롯 경계, 없으면 PlanEnd | 불가: NoPauseTarget | 세션 끝냄 |
| 미확정 슬롯 경계 | 다음 breakpoint 또는 PlanEnd | 다음 슬롯 경계, 없으면 PlanEnd | 불가: SlotOrderUndetermined | 다음 TC의 첫 슬롯 경계, 없으면 PlanEnd | 불가: NoPauseTarget | 세션 끝냄 |
| 명령 | 다음 breakpoint 또는 PlanEnd | 다음 명령; 마지막이면 SlotEnd | 다음 명령; 마지막이면 SlotEnd | SlotEnd | 불가: NoPauseTarget | 세션 끝냄 |
| SlotEnd | 다음 breakpoint 또는 PlanEnd | 다음 슬롯 경계, 없으면 PlanEnd | 다음 슬롯 경계, 없으면 PlanEnd | 다음 슬롯 경계, 없으면 PlanEnd | 불가: NoPauseTarget | 세션 끝냄 |
| PlanEnd | 불가 | 불가 | 불가 | 불가 | 불가: NoPauseTarget | 세션 끝냄 |

여러 위치를 건너는 continue·경계의 step over·step out도 중간 breakpoint를 지킨다. 미확정 슬롯 내부를 건너뛰면 `OperationResult::skipped_slots`에 그 슬롯과 원래 issues를 반환한다. 범위는 출발 경계 포함, 도착 경계 제외다. 미확정 경계에 막 도착한 것은 아직 내부를 건너뛴 것이 아니다. 이 목록과 `gaps`, `rows`를 UI에 표시해 완전한 경로를 걷는 것처럼 보이지 않게 한다.

SlotEnd에서 세 step 조작은 다음 경계로 간다는 것이 이번 접점의 명시적 선택이다. SlotEnd는 내부 실행이 끝났다는 뜻이 아니라 구분을 위한 자리다. 알려진 경로의 끝에 도착해도 자동으로 stop하지 않는다. `state`는 Paused이며 stop으로 Stopped가 된다.

## 5. 불가능 이유와 낡음

| `Unavailable` | 뜻 |
|---|---|
| NoPauseTarget | 진행이 즉시 끝나 멈출 대상이 없다. 계획 재생의 pause는 항상 이 이유다(ux L203). |
| Stopped | 이미 끝낸 세션. 다시 진행하거나 stop하지 않는다. |
| Stale | 문서 revision 또는 catalog 입력이 달라졌다. 진행 금지, stop 가능. |
| NothingToWalk { gaps } | 알려진 슬롯이 없다. 빈/헤더-only 계획은 gaps도 비고, 모든 행이 미배치이면 그 원인 전체가 있다. |
| PlanEnd | 알려진 슬롯이 있는 경로의 끝에 도착했다. |
| SlotOrderUndetermined { slot, issues } | 내부 진입 불가. 실행 계획의 원래 원인과 원인 행을 대여한다. |

우선순위는 pause → Stopped → stop 허용 → Stale → NothingToWalk → PlanEnd → 내부 진입 미확정이다. 따라서 pause는 낡거나 끝난 세션에서도 같은 이유다. 가능 여부 조회는 순수하며, 불가능한 execute는 동일한 이유를 반환하고 위치·상태를 바꾸지 않는다. stop은 문서·breakpoint·위치를 바꾸지 않는다.

`observe_inputs`는 revision과 `PlanInputs::catalog` 전체를 비교한다. 버전이 같고 명령 레코드가 다르거나 `None`과 빈 스냅샷이 바뀐 것도 낡음이다. undo로 내용이 같아져도 다른 revision이면 낡음이다. 한 번 낡아지면 옛 입력을 다시 알려도 그대로다. 세션은 자동 재시작하거나 새 계획에 옮겨가지 않는다. 새 세션을 만드는 것은 호출자다. 입력 변경 시 호출자가 이 알림을 빠짐없이 전달해야 한다(I3, interfaces L122).

## 6. breakpoint 해소

| 행의 현재 세션 계획상 상태 | 해소 결과 |
|---|---|
| 확정된 Action·Wait | Command 위치 |
| 확정 순서 슬롯의 Expect | SlotBoundary, `CoarseReason::Observation` |
| Action 순서 미확정인 슬롯의 모든 행 | SlotBoundary, `CoarseReason::SlotOrderUndetermined` |
| 미배치 행 | Unresolved(Unplaced), gap과 원인 |
| 계획에 없는 행 | Unresolved(RowAbsent) |

거친 해소는 행보다 넓은 슬롯 경계라는 사실을 UI에 보인다(T019 결정 5). 미해소 breakpoint는 집합에서 버리지 않는다. 삭제·주석/빈 행으로 바뀐 뒤 새 세션에서는 RowAbsent이고, undo로 행 ID가 복구되면 새 세션에서 다시 해소된다(`hbs_doc.md` 6.4). 낡은/끝난 세션에서도 breakpoint 집합 변경을 반영할 수 있지만, 이 세션의 고정된 과거 계획에 대해서만 해소한다. 이것은 진행 조작이 아니다.

## 7. 근거와 금지 추론

- 순서는 계획의 `known_slots`와 슬롯의 `action_order`를 그대로 따른다. HC-040·HC-041·HC-149, 문서 03 §1 L8~L10.
- Wait의 Action 순서 배치는 HC-153 가정이다. 위치가 참조하는 `action_order.basis`에 그대로 남는다(문서 03 §3 L42). 명령 분류는 계획의 공급 근거(HC-154 등)를 그대로 보이며 `Evidence::Unverified`는 연동 미검증이다.
- 관측 창과 직접 대기 사실은 원래 Plan 참조로만 읽는다. 시간을 더하거나 시간축 위치로 바꾸지 않는다(HC-042, 문서 03 §2 L35).
- 걸음은 순서일 뿐 시간·명령 시작/완료·증거 확보·판정이 아니다. Position에는 시각·경과·누적 계획 시간·PASS/FAIL이 없다(HC-063).
- 계획 재생은 hilbench의 실제 명령 순서를 확인하지 않는다. 진행 JSON은 슬롯 위치다(HC-101, 문서 03 §6 L85~L86).
- SlotEnd는 관측 창의 끝이나 실제 슬롯 완료가 아니다. Action은 창보다 오래 걸릴 수 있다(HC-073, 문서 03 §5 L70~L73).
- 낡은 세션의 RowId·Span·위치를 현재 문서에 그대로 적용하지 않는다. 과거 계획과 시작 revision에 연결한다.
- 계획과 시작 revision의 짝은 호출자의 계약이다. `Plan`에는 revision이 없으므로 `Session::start`가 그 계획을 만든 revision인지 검증한다고 가정하면 안 된다(T019 r2 결정 3).
- 미확정은 정상 데이터다. 해소 성공·계획 끝을 실행 가능, 검사 성공, HW 결과로 해석하지 않는다.

## 8. 다음 방식이 들어오는 자리

관찰과 live 제어는 같은 Session의 방식·가능 여부·출처·입력 묶임·breakpoint 해소 계약을 확장하는 별도 작업이다. 이번 코드에는 그 방식의 값이나 미사용 인터페이스가 없다.

| 다음 변경 | 유지할 것 / 바뀔 것 |
|---|---|
| live 출처 | 출처가 항상 있다는 보장은 유지. Source에 live 값 추가는 exhaustive match 호출부에 영향을 주는 공개 표면 변경이다(L120). |
| 관찰은 슬롯 위치까지 | 위치로 명령을 만들어내지 않는 보장 유지. Mode와 Location, 입력 전달 API 확장이 필요하다(L121). |
| live 정지는 슬롯 경계 | 조작 가능 여부와 이유 보장은 유지. ProgressUnit·OperationOutcome·상태/제어 API가 바뀐다(L124). |
| live 행 breakpoint | 행 요청을 슬롯 단위로만 해소한다. 현재의 거친 해소 표현을 확장하고 해소 이유/결과를 다시 검토한다(ux L211). |
| 실행 복사본·capabilities·정지 요청과 순번 | revision 묶임에 대응하는 실행 복사본과 요청 상태가 필요하다. 생성자·세션 상태·조작 표면의 변경이며 HC-178 제안의 승인·대역 검증은 그 작업의 몫이다. |

이 변경들은 일부 공개 enum과 생성자/결과의 호환성을 깨는 접점 변경이다. 지금 미래 값을 예약하지 않고 별도 접점 제안·리뷰·병합으로 확정한다. 공통 보장을 유지한다는 말이 현재 Rust 타입의 영구 호환성을 뜻하지 않는다.

## 9. fixture, 비용과 검증

`crates/hbs_debug/fixtures/replay.rs`는 `cfg(test)`인 가짜 자료이며 제품 라이브러리에 링크되지 않는다. `DOCUMENT`, `snapshot() -> Catalog`, `scenario() -> Scenario`가 있다. Scenario는 메모리 Plan·revision·breakpoint·조작과 손으로 정한 기대 위치를 함께 준다. UI 트랙은 integration test에서 다음처럼 포함할 수 있다. 시험에 `hbs_doc`, `hbs_catalog`, `hbs_plan`, `hbs_debug` 의존이 필요하다.

```rust
#[path = "../../hbs_debug/fixtures/replay.rs"]
mod replay_fixture;

#[test]
fn ui_debug_actions() {
    let fixture = replay_fixture::scenario();
    let mut session = hbs_debug::Session::start(
        fixture.plan, fixture.revision, &fixture.breakpoints,
    ).unwrap();
    for (action, expected) in fixture.steps {
        assert_eq!(session.execute(action).position.location, expected);
    }
}
```

시작 시 행 ID와 위치 색인, 슬롯 경계·끝·다음 TC, 관측 목록을 한 번 만든다. 행/명령 색인은 HashMap, 슬롯 키 매핑과 breakpoint 위치 색인은 BTreeMap이다. 행·슬롯 수를 n, breakpoint 수를 b라 하면 시작 비용은 평균 O(n log n + b log b), 추가 메모리는 O(n+b)다. 행 수×breakpoint 수 또는 행 수 제곱의 탐색을 하지 않는다. 위치는 원래 사실의 참조를 대여하므로 같은 슬롯의 근거·행 목록을 매 명령마다 복제하지 않는다.

조작 가능 여부와 위치 조회는 O(1)이다. 이동은 breakpoint 탐색 O(log b), 건너뛴 미확정 슬롯 조회 O(log n + k)다(k는 이번에 건너뛴 미확정 슬롯 수). breakpoint 집합 전체 교체는 O(b log b), 한 행 토글도 호출자 집합을 적용하므로 같은 상한이다. 원문·catalog의 비교는 `observe_inputs`에서만 하고 매 걸음에 하지 않는다. 준비와 대규모 입력 비교는 render 안에서 호출하지 않고 모델 계층이 PF-1·PF-3에 따라 조율한다.

기준 시험은 4종 위치×6조작, 문서 03·02 예시, 미확정/미배치, breakpoint, 삭제/undo, 낡음을 검증한다. r2 회귀 시험은 TC를 읽지 못하고 Sequence만 읽은 행의 전체 위치 표시, 알려진 슬롯이 없는 TC 범위의 바로 다음 첫 경계 표시, gap 유무에 따른 PlanEnd 표시, 거친 breakpoint 해소 이유를 손으로 정한 기대값으로 확인한다. 작은 임의 문서·명령 지식·조작 열의 속성 시험은 결정성, 모든 행의 설명, 불가능 조작의 위치 불변을 검증한다. `examples/measure_replay.rs`는 가짜 1만/2만 행의 release 측정 전용이며 제품에 링크되지 않는다. 측정값과 gate 결과는 T019 보고서에 남긴다.
