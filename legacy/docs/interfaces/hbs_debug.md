# 디버그 백엔드 접점 제안 — hbs_debug

- 상태: T019 r2 계획 재생에 T088 r1 live 방식을 더하는 접점 변경 제안. T088 추가 부분은 리뷰·병합 전에는 확정 접점이 아니다.
- 범위: 메모리의 실행 계획을 걷는 계획 재생과, 실행 복사본·job에 묶인 live 제어 세션. `hbs_plan`과 `hbs_doc`만 일반 의존으로 쓴다. `hbs_hilbench` 의존, 파일·프로세스·네트워크·시계·화면 호출은 없다.
- 근거: `interfaces.md` 4.8 L119~L125, `ux.md` 7 L202~L211, DBG-1·DBG-3·DIAG-6, T019 매니저 결정 1~12 및 r2 결정 1~3.

## 1. 보장과 범위

| 4.8의 보장 | 이번 구현 |
|---|---|
| L119 하나의 세션, 방식별 조작 가능 여부 | `Session<B = Replay>`의 `Replay`·`Live` 방식. 두 방식 모두 mode·state·position·availability·execute를 제공한다. |
| L120 모든 위치의 출처 | 계획 위치·행 해소는 `Source::Plan`, live 위치·슬롯 해소·요청 결과는 `Source::Live`다. |
| L121 백엔드보다 세밀한 위치를 만들지 않음 | 재생은 계획 Action 순서만 걷는다. live는 받은 슬롯 경계/슬롯 위치만 표시하고 명령 위치를 만들지 않는다. |
| L122 revision 또는 실행 복사본에 묶임 | 재생은 revision·catalog 변경에 낡음. live는 실행 CSV의 불변 계획과 job에 묶이며 편집기 변경 알림을 받지 않는다. |
| L123 breakpoint 해소·미해소 보고 | 재생은 행 ID, live는 슬롯 키 집합이다. 미해소도 보존하고 live 요청에 포함한다. |
| L124 방식별 진행 단위 | 재생은 `Command`, live는 `SlotBoundary`. |
| L125 live capabilities·제안 계약 | capability 판정/시작/IO는 호출자(D6·접점 7). live 위치는 항상 `LIVE_CONTRACT_NOTICE`로 제안·연동 미검증을 표시한다. |

계획 재생은 실행기·판정기가 아니다. 지속 자원·context(T015), 증거 종류·판정 시점(T017), 관찰 방식(M6), live의 IO·모델 조율·화면, 키 배치·gutter·색은 범위 밖이다. breakpoint 저장과 다시 연 파일에 대한 대응, 계획 재계산, 여러 세션 조율은 모델 계층 책임이다. 2~7절과 9절은 계획 재생의 기존 계약이며, live 계약은 10절이다.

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

## 8. T088의 방식 확장과 공개 표면 변경

`Session<B = Replay>` 하나에 계획 소유권과 방식별 상태를 둔다. 생성자는 `Session::start`와 `Session::start_live`로 나눈다. 전자는 기존 `Session`(즉 `Session<Replay>`), 후자는 `Session<Live>`다. 한 세션의 방식은 수명 중 바뀌지 않는다. 타입으로 구분하므로 live에 편집기 revision이나 행 ID breakpoint를 넣는 호출은 컴파일되지 않는다. live를 가짜 revision에 묶거나 잘못된 방식의 입력을 무시하는 분기가 없다.

두 방식은 `plan`, `gaps`, `mode`, `progress_unit`, `state`, `position`, `availability(Operation)`, `execute(Operation)`, `breakpoints`, `breakpoint_resolutions`, `replace_breakpoints`라는 공통 계약을 사용한다. 각 방식에 맞는 입력·위치·breakpoint 타입을 쓴다. 재생의 `observe_inputs`, `revision`, `freshness`, `rows`, `row`, `set_breakpoint`는 재생에만 있다. live의 관측 API와 job 식별은 live에만 있다.

`Source::Live`, `Mode::Live`, `ProgressUnit::SlotBoundary`, `SessionState::{Running, Unknown}`, `Location`의 live 갈래와 `Unavailable::Live`를 추가했다. `OperationOutcome::Requested(ControlRequest)`는 소유한 요청을 반환하므로 outcome은 더 이상 Copy가 아니다. `OperationResult<'a, P = Position<'a>>`는 위치 타입을 매개변수로 받으며 기존 재생 호출의 타입과 동작은 유지한다. 기존 계획 재생 시험 파일은 바꾸지 않았다. enum의 exhaustive match에는 새 갈래 처리가 필요하다.

관찰 방식은 이번에 구현하거나 빈 갈래로 예약하지 않는다. 해당 방식은 별도 접점 변경 작업이다. 공통 보장을 유지한다는 말이 Rust enum의 영구 호환성을 뜻하지 않는다.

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

## 10. live 방식 (T088, P1 제안·연동 미검증)

### 10.1 생성과 실행 복사본

`Session::start_live(Arc<Plan>, String, &SlotBreakpoints) -> Result<Session<Live>, LiveError>`가 실행 CSV의 불변 계획, job ID, 시작 요청에 실제로 보낸 breakpoint 집합을 받는다. 빈 job ID와 구조적으로 잘못된 계획은 오류다. 계획의 명령 분류/Action 순서 미확정과 `order.gaps`는 정상 데이터다. 알려진 슬롯만 해소하며 `plan()`·`gaps()`로 원문과 gap을 그대로 읽는다. 실행 복사본에 없는 관측 슬롯도 세션 실패가 아니다.

호출자는 같은 실행 대상의 capability와 도구 목록을 확인하고 디버그 시작이 성공한 뒤 생성한다(접점 7 13절, HC-231~233). 이 생성자는 capability를 확인하거나 job을 시작하지 않는다. 시작 응답의 상태는 생성 직후 `observe_snapshot`으로 전달한다. 관측 전에는 `Unknown`·`LiveUnknown`·`AwaitingSnapshot`이며 0번 슬롯이나 정지를 만들어 두지 않는다.

실행 복사본의 CSV 바이트로 만든 계획이라는 연결은 호출자가 보장한다. 새로 읽은 실행 복사본의 RowId와 편집기 RowId를 비교하지 않는다(접점 1 6.4절). live에는 revision·freshness·observe_inputs가 없다. 편집기의 변경이나 undo로 실행 세션을 낡게 하지 않는다. 현재 문서와 실행 복사본이 다르다는 표시는 D6 책임이다.

### 10.2 입력과 반환 타입

모두 `hbs_debug` 소유 타입이다. 호출자가 접점 7에서 검증한 값을 옮긴다. 원문 String은 해석·재직렬화하지 않는다. JSON 필드 이름·도구 이름을 찾거나 IO 클라이언트를 참조하지 않는다.

| 입력/API | 계약 |
|---|---|
| `Number::new(u64)`, `Number::from_token(&str)`, `as_str` | 0 또는 선행 0 없는 양의 십진 토큰. 음수·소수·지수·공백은 오류. 기계 정수 상한 없이 원문을 보존한다. 정지 순번은 비교·복사만 한다. 이벤트 순번만 정확한 십진 후속 값을 계산한다. |
| `ObservedSlot { tc, sequence }` | Number 두 개. 둘 다 u64이며 실행 계획에 알려진 키일 때만 계획 슬롯에 대응한다. |
| `LiveSnapshot` | schema, 선택 state, pause_seq, 선택 reason/next_slot/paused_ms/max_pause_ms/pending_stop/breakpoints/last_event_seq, raw. 필드 미제공은 None이며 지난 값으로 채우지 않는다. |
| `LiveState`, `PauseReason`, `PendingStop` | 알려진 의미의 enum과 `Other(String)`. state가 Other/None이면 실행·정지로 읽지 않는다. reason의 Other는 reason 원문이며 state를 대신하지 않는다. |
| `LiveEvent` | seq, t_ms, EventKind, 선택 slot, fields(Vec<EventField>), 선택 source_line 원문, raw. 모르는 kind는 Other(String). fields는 이름과 값의 원문 목록이다. |
| `TerminalObservation` | 받은 terminal status와 data 원문. 한도 초과의 특별 status나 결과를 추정하지 않는다. |
| `observe_snapshot(job_id, snapshot)` | 전체 상태 관측 적용. 같은 job이어야 하며 정지 순번이 이전 관측보다 작으면 `PauseSequenceRegressed`. terminal 뒤 새 상태는 `AlreadyTerminal`. 오류는 상태 불변. |
| `observe_events(job_id, Vec<LiveEvent>)` | 이벤트 이음을 검증한 뒤 원자적으로 추가한다(10.6절). terminal 뒤 남은 이벤트도 받을 수 있다. |
| `observe_terminal(job_id, terminal)` | 끝의 원문을 고정한다. 이후 상태·이벤트·제어 결과가 세션을 다시 실행 중으로 바꾸지 않는다. |
| `observe_control(job_id, RequestId, ControlOutcome)` | 마지막 발급 요청의 응답을 한 번 적용한다. 다른/지난 요청은 UnmatchedControlResult, 같은 응답을 또 넣으면 DuplicateControlResult. 새 요청 상태를 덮지 않는다. |
| `ControlOutcome` | Accepted { raw }, Rejected(ControlRejection), Unknown { raw }. 거절은 kind·code·message·raw를 별도로 보존하며 알려지지 않은 kind는 Other(String). |
| `snapshot`, `terminal`, `last_control` | 현재 상태 원문, terminal 원문, 마지막 요청·결과·조회로 확인됐는지를 읽는다. 원문 누락을 성공/실패로 바꾸지 않는다. |

T087의 이벤트 부가 fields는 원문 JSON이다. 호출자는 슬롯 두 필드가 유효한 정수 토큰임을 확인했을 때만 `LiveEvent.slot`을 공급한다. 미제공·판독 불가이면 slot은 None으로 두고 fields/raw를 보존한다. 이 계층은 필드 이름이나 명령 이름에서 위치를 추론하지 않는다. 상태 조회·제어 응답·이벤트 응답의 관측 순서를 조율하는 것은 호출자다. 제어 수락에 함께 온 debug 상태도 별도 `observe_snapshot`으로 전달한다.

### 10.3 위치와 근거

`position() -> LivePosition`은 source=Live, job_id, Location, `LiveEvidence`, `LIVE_CONTRACT_NOTICE`를 함께 준다. Position의 계획 시각이나 명령 행을 live 위치에 섞지 않는다. 근거는 원래 snapshot/event/terminal의 대여이며, 이벤트가 버퍼에서 지워져도 현재 위치의 근거는 유지한다.

| 관측 | Location | 근거 |
|---|---|---|
| 관측 전 | LiveUnknown | AwaitingSnapshot |
| paused, 실행 계획에 있는 next_slot | SlotBoundary(key) | Snapshot 전체: pause_seq·reason·next_slot·raw |
| paused, u64 밖이거나 계획에 없는 next_slot | SlotOutsidePlan { Paused } | Snapshot에 원래 토큰. 표시: 실행 계획에 없는 슬롯 |
| paused, next_slot 없음 | LiveUnknown | Snapshot의 부재 그대로 |
| running, 마지막 SlotStarted에 알려진 슬롯 | RunningSlot(key) | SlotStarted: 상태 snapshot과 해당 event의 seq·t_ms·slot·raw |
| running, 마지막 SlotStarted의 슬롯이 계획에 없음 | SlotOutsidePlan { Running } | SlotStarted에 원래 토큰 |
| running, 마지막 시작 슬롯과 같은 슬롯의 SlotFinished | BetweenSlots | SlotFinished: 상태 snapshot, 시작 event, 끝 event |
| running, 이벤트 없음/시작 슬롯 없음/시작 없이 끝만 관측 | LiveUnknown | Snapshot 또는 UnlocatedEvent. 표시: 실행 중, 위치 모름 |
| state 미제공/Other | LiveUnknown | Snapshot의 미제공/모르는 값 |
| job terminal | JobEnd | Terminal 전체 원문 |

다른 슬롯의 끝 이벤트는 마지막 시작 슬롯이 끝났다는 근거가 아니다. command·paused·resumed·모르는 kind의 이벤트는 로그에 남지만 상태 조회를 대신하지 않는다. paused이면 이벤트 기록보다 snapshot의 next_slot을 표시한다. live는 `Command`, `SlotEnd`, `PlanEnd` 위치를 생성하지 않는다. 요청 발급/수락만으로 위치를 옮기지 않는다.

### 10.4 조작 표와 한 번만 보내기

| 조작 | 계획 재생 | live |
|---|---|---|
| continue | 4절의 다음 breakpoint/PlanEnd | paused에서 Continue { pause_seq } |
| step over | 4절의 다음 명령/슬롯 경계 | paused에서 Step { pause_seq, Slot } |
| step out | 4절의 슬롯 끝/다음 TC 경계 | paused에서 Step { pause_seq, Tc } |
| step in | 4절의 내부 진입/다음 명령 | 항상 불가: SlotBoundaryOnly — live 정지는 슬롯 경계뿐 |
| pause | 항상 NoPauseTarget | running이며 예약 없음이 관측된 때 Pause 요청 |
| breakpoint 교체 | 행 집합을 즉시 해소 | running/paused에서 SetBreakpoints(전체 슬롯 키 집합) |
| stop | 재생 세션을 끝냄 | 항상 불가: CancelThroughModel — 취소는 D6의 기존 취소 요청 |

`execute`는 `OperationResult<LivePosition>`을 반환한다. 성공은 `OperationOutcome::Requested(ControlRequest { id, job_id, control })`이며 이동 성공이 아니다. skipped_slots는 비어 있다. `replace_breakpoints`는 `Result<ControlRequest, Unavailable>`이고 별도의 `breakpoint_availability`로 사전 조회한다. 불가능한 execute는 조회와 같은 이유, 같은 위치·상태다.

RequestId는 로컬 응답 대응용이며 hilbench로 보내는 인자가 아니다. 반환한 요청은 호출자가 **한 번만** 보낸다. last_control에 남아 있는 요청을 송신 큐나 재시도 자료로 쓰면 안 된다. 호출자가 요청을 버려도 세션은 전송 여부를 알 수 없으므로 사용한 정지 순번을 다시 열지 않는다.

- 진행 요청 발급 때 정지 순번을 소비한다. 수락, 거절, 같은 순번의 새 관측을 받아도 그 순번 이하의 continue/step을 다시 내지 않는다. 수락은 다음 조작 대기를 풀지만 같은 정지 재진행을 허용하지 않는다.
- 요청 결과를 기다리는 동안 다른 요청도 ControlPending으로 막는다. 응답이 Accepted이면 결과 대기가 풀린다. 진행 요청 이후 조회에서 running이거나 더 큰 pause_seq가 관측되어도 풀린다. 더 큰 정지는 진행 조작을 열고, running은 pause·breakpoint 조작을 연다.
- Unknown은 OutcomeUnknown으로 막고 **“결과 불명: 상태 조회로 확인”**으로 표시한다. stale_pause는 StalePause로 막는다. 이벤트 추가나 같은 정지의 재조회로 진행을 열지 않는다. 새 상태 조회의 running/더 큰 순번으로 해소한다(P1 10절, HC-233).
- 먼저 상태 조회로 해소된 뒤 도착한 Unknown/거절은 해소를 되돌리지 않는다. 다른 요청을 발급한 뒤 도착한 옛 요청 결과는 명시적인 오류다. 호출자는 오래된 결과를 새 요청에 붙이지 않는다.
- Pause는 수락 뒤에도 다음 관측 전까지 PauseRequested다. 다른 breakpoint 요청을 발급해도 이 예약은 유지한다. 새 조회의 paused 또는 running+pending_stop 제공으로 예약 상태를 확인한다. 예약된 Slot/Tc/Other는 PendingStop으로 막고, pending_stop 부재는 PendingStopAbsent로 드러낸다. 부재를 예약 없음으로 바꾸지 않는다.
- breakpoint 요청의 불명/대기는 다음 활성 상태 조회에 breakpoint 목록이 제공되면 풀리지만, 보낸 목록과 받은 목록의 차이는 그대로 표시한다. 자동 재송신은 없다.

`Unavailable::Live` 안에는 위 사유 외에 AwaitingSnapshot, StateAbsent, UnknownState(raw), Terminal, NotPaused, NotRunning, PauseAlreadyUsed(token), RequestIdsExhausted가 있다. StepIn/Stop의 이유는 상태보다 우선한다. 다른 조작은 terminal/상태 → 요청 대기 → 조작별 조건 순으로 검사한다. 조회는 상태를 바꾸지 않는다.

### 10.5 슬롯 breakpoint의 해소와 받은 목록

`SlotBreakpoints::new`는 TC/Sequence 숫자 순서로 정렬하고 중복을 제거한다. `keys()`는 그 순서다. live는 RowId를 받지 않는다. 편집기의 행을 슬롯으로 옮기는 일은 D6가 편집기 계획으로 하고, 번호를 모르는 행을 임의의 슬롯에 붙이지 않는다.

`breakpoint_resolutions()`는 각 키에 source=Live, `LiveBreakpointReason::SlotBoundaryOnly`와 target을 준다. 알려진 실행 슬롯이면 SlotBoundary(key), 아니면 AbsentFromExecutionCopy(“실행 복사본에 없는 슬롯”)다. 이때 Action 순서 미확정·gap은 슬롯 키 해소를 명령 위치로 좁히지 않는다. 미해소 키도 SetBreakpoints에 포함한다.

`breakpoints()`는 가장 최근에 발급한 전체 목록(생성 직후에는 시작 때 보낸 목록)이다. `received_breakpoints()`는 최신 snapshot의 선택 목록을 그대로 돌려준다. `verified:false`는 **hilbench가 실행 스크립트에서 그 슬롯을 찾지 못함**이며 Studio 계획에서의 해소 결과를 덮어쓰지 않는다. 목록이 제공되지 않았으면 None, 제공된 빈 목록이면 Some([])이다.

`breakpoint_difference()`는 목록 미제공이면 None이다. 제공되면 missing(보낸 것 중 받지 못한 키), unexpected(보내지 않은 원래 토큰 슬롯), duplicates(받은 목록의 중복)를 준다. 서버 순서는 집합 비교에 영향을 주지 않으며 verified는 이 차이와 별도로 읽는다. `matches()`는 세 차이 목록이 모두 비었는지다. 따라서 verified=false여도 목록 자체는 같을 수 있다.

### 10.6 이벤트와 시간

새 세션의 `after_seq()`는 프로토콜의 시작 커서 0이다. 다음 응답의 첫 이벤트는 현재 커서+1이어야 한다. 응답 안의 이음은 클라이언트가 이미 검사하지만 직접 만든 관측도 안전하게 받기 위해 여기서 함께 검사한다. 중복·역순·건너뛰기는 `EventSequence { expected, received }`이며 **응답 전체를 거절**한다. 커서·로그·위치 근거·버린 수가 모두 그대로다. 빈 응답은 아무것도 바꾸지 않는다.

`after_seq`는 마지막으로 받아들인 이벤트 순번이다. 다음 조회에 그대로 전달하며 1을 더해서 보내지 않는다. snapshot의 last_event_seq나 서버의 전체 기록 마지막 순번을 소비한 커서로 쓰지 않는다. 세션 재생성은 처음부터 읽으며 이 접점에는 중간 커서 주입/재연결 재개 생성자가 없다. 같은 세션을 보존해 조회를 이어 가는 조율은 D6 책임이다.

`events()`는 최근 `LIVE_EVENT_LIMIT=1024`개를 순서대로 대여하고 `dropped_events()`는 앞에서 버린 누계다. 장시간 job에서도 이벤트 개수가 계속 늘지 않게 하는 Studio 상수다(ST-3). 현재 위치의 근거 event는 Arc로 별도 보유하므로 버퍼에서 사라져도 원문과 순번을 조회할 수 있다. 한 이벤트의 원문 바이트 크기는 이 계층에서 자르지 않는다. 따라서 개수 상한이며 절대 바이트 상한을 약속하지 않는다. 카운터 overflow는 오류로 드러낸다.

`paused_ms`·`max_pause_ms`·이벤트 `t_ms`는 받은 Number 그대로다. 한도보다 큰 경과도 자동 종료나 오류로 바꾸지 않는다. 시계를 읽거나 경과를 늘리거나 남은 시간을 계산하지 않는다. 이벤트의 시각은 TIMING과 같은 시계라고 보지 않는다(P1 13절 7). source_line은 원문이며 RowId/물리 행으로 연결하지 않는다(HC-181).

### 10.7 사용 예, 검증과 비용

```rust
use std::sync::Arc;
use hbs_debug::{Live, LiveError, LiveSnapshot, Session, SlotBreakpoints};
use hbs_plan::Plan;

fn attach_started_job(
    execution_copy_plan: Arc<Plan>, job_id: String,
    sent: &SlotBreakpoints, snapshot: LiveSnapshot,
) -> Result<Session<Live>, LiveError> {
    let mut session = Session::start_live(execution_copy_plan, job_id.clone(), sent)?;
    session.observe_snapshot(&job_id, snapshot)?;
    Ok(session)
}
```

공용 가짜 fixture는 `crates/hbs_debug/fixtures/live.rs`다. `scenario()`는 실행 계획, 시작 breakpoint, 진입/다음 breakpoint 상태, 순번 1·2의 슬롯 시작/끝 이벤트를 준다. integration test에서 `#[path = "../fixtures/live.rs"]`처럼 포함한다. 제품 의존으로 추가하지 않는다. `tests/live_contract.rs`는 P1/HC에서 손으로 정한 위치·요청·실패 기대값을 검사하며 기존 재생의 contract/properties 시험은 그대로 유지한다. Number의 내부 단위 시험은 u64를 넘는 이벤트 커서의 십진 carry를 확인한다.

생성 때 기존 계획 구조 검증과 슬롯 집합을 만든다. 슬롯 조회/해소는 O(log s), 이벤트 추가는 받은 토큰/원문 크기에 선형이며 기존 로그 전체를 복사하지 않는다. 현재 위치는 원문을 대여한다. breakpoint 차이 계산은 O(b log b)이고 호출 시 수행한다. 저장은 실행 계획 외에 최근 N개 이벤트, 현재 위치 근거 최대 두 이벤트, 최신 snapshot/terminal/제어 기록, 보낸 breakpoint 집합이다. 자동 기록 파일·IO·설정은 없다.

호출자가 가정하면 안 되는 것:

- capability 확인이나 mock 실행 시작을 이 세션이 수행한다.
- 요청 반환·수락이 슬롯 완료, 실제 위치 이동 또는 판정 성공을 뜻한다.
- 경계 정지가 DUT나 판정에 영향이 없다(P1 13절 1).
- 이벤트의 순서가 실제 실행기의 명령 순서로 검증됐다. 받은 순번 계약은 HC-235의 제안이다.
- 명령 이벤트의 source_line이 원문 행 번호이며 편집기와 실행 복사본 RowId가 같다.
- 계획에 없는 관측 슬롯을 가까운 알려진 슬롯으로 바꾸거나 0으로 채워도 된다.
- 대역/순수 시험 통과가 실제 hilbench·HW 연동 확인이다. 모든 live 위치의 계약 표시는 연동 미검증이다.
