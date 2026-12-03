# SLOT-N1 보고 (회차 2)
- rev: 24 | package: SLOT-N1 | status: done
- branch: pkg/SLOT-N1 | commit: 58763e0eca89715646cc73a9565b349d86925ce0 | gate: PASS (core)

회차 1의 커밋 fe1554be 위에 커밋 하나(58763e0e)를 더했습니다. fe1554be는 다시 쓰지 않았습니다. 이번 gate는 hbstudio까지 포함해 돌았고 통과했습니다.

## 변경 요약

**판정마다 한 일 (J177)**
1. **막힘 1 (범위를 넓혀 계약 타입 셋을 넣음): 고침.**
   - **`WindowEntry::Ordered(OrderedExpect)`.** `within` 아래의 순서 기대가 이제 창의 항목으로 섭니다(회차 1에서는 조용히 빠졌습니다). 계획 글은 창 아래에 머리 줄, 그 아래에 `then` 줄을 씁니다. 사전 점검도 이 줄들을 셉니다.
   - **`ProjectedKind::Step { title, slot: Option<ProjectedSlot>, parts }`.** `ProjectedSlot`은 `source`, `length`, `anchor`, `from`, `marks`를 가집니다.
     - `from`은 사슬의 첫 슬롯의 시작에서 이 슬롯의 시작까지입니다. `Start`는 0이고, `Grid`는 바로 앞 슬롯의 `from`과 길이의 합입니다. 둘 중 모르는 것이 있으면 처음 모르는 쪽의 까닭으로 `Unknown`입니다.
   - **`MarkMode::Ordered { ordinal }`(머리 줄이 1)과 `MarkMode::EndRead`.** 창 안의 순서 기대도 이 갈래로 표시합니다.
   - **소비자는 새 갈래를 받는 데까지만 고쳤습니다.**
     - `hbs_debug`: 중단점 자리에 순서 기대의 각 줄을 넣습니다.
     - `hbs_engine`: 걷기의 `match`가 새 갈래를 받지만 돌리지는 않습니다.
     - `hbs_wire`: JSON의 step item에 `slot`(`length`, `anchor`, `from`, `marks`)을 싣고, 표식에 `{"kind":"ordered","ordinal":k}`와 `{"kind":"end_read"}`를 더했습니다. 새 키는 흔한 낱말 `from` 하나라 `wire-fields.txt`는 고치지 않았습니다.
     - `hbs_view_steps`: 행의 세부를 키워드 낱말 `expect`, `then`, `expect at end`로 씁니다.
     - `hbs_view_diagram`: 새 갈래를 창 안 표식으로 그립니다. 슬롯 그림은 SLOT-G 몫으로 남겼습니다.
   - 시험 파일들의 빠짐없는 `match`와 구조체 식도 맞췄습니다.
2. **막힘 2 (SLOT-N2 전 실행 거부): 고침.**
   - **계획기.** 결합이 묶은 `slot` 줄마다, 그리고 `within` 순서 기대의 머리 `expect` 줄마다 오류 `not-in-this-stage`(`PlanKind::NotInThisStage`, 층 binding)를 냅니다. 끝 읽기는 늘 슬롯 아래에 있으므로 그 슬롯의 지적이 덮습니다.
     - 글: 「쓸 수 없음(이 단계에 없음): 엔진이 슬롯 시간, 순서 기대, 끝 읽기를 아직 돌리지 않는다. 이 계획은 어느 대상에서도 시작하지 않는다」. 고정 낱말 「쓸 수 없음(이유)」에 단계 표지의 이유를 넣었습니다.
     - 오류이므로 `into_runnable`이 거부합니다. 시뮬레이션, 벤치, 디버그, 사전 점검이 모두 시작하지 않고, `hbs run`은 기존 길대로 refused 줄에 이 진단을 씁니다.
     - 이름은 단계 표지 `NotInThisStage`(names.json의 `stageStubMarker`)라서 단계 끝의 전체 gate가 남은 것을 잡습니다.
   - **엔진(이중 방어).** 그래도 슬롯이나 창의 순서 기대가 든 `RunnablePlan`이 들어오면 `Engine::new`의 맞춤(`fit`)이 다른 무엇보다 먼저 `EngineError::UnexpectedInput`으로 거부합니다. `detail`은 「not in this stage: slot time, ordered expectations and end reads (package SLOT-N2)」입니다. `EngineError`에 새 갈래를 더하지 않았으므로 hbs_cli는 고칠 필요가 없었습니다.
   - **계약.** `hbs_plan.md` 「SLOT-C」의 「SLOT-N1 회차 2」와 `hbs_engine.md` 「SLOT-N1 뒤, SLOT-N2 전」에 적었고, 두 곳 모두 「SLOT-N2가 이 거부를 없앤다」고 썼습니다.
   - **시험.**
     - `hbs_plan` `slot_plan::a_plan_with_a_slot_or_an_ordered_expectation_is_not_in_this_stage`: 손 파일의 줄 11·19·25·36·42에 거부가 서고, 다른 오류는 없으며, `into_runnable`이 거부합니다.
     - `hbs_engine` `fitting::a_plan_with_a_slot_is_not_in_this_stage`: 계획기가 거부하고, 새 fixture `hbs_plan::fixtures::runnable_despite_findings`로 만든 실행 가능 계획을 엔진이 그 이유로 거부합니다.
   - **구조 편집 예외.** `hbs_workspace`의 삽입 검사는 `not-in-this-stage`를 넣은 줄의 오류로 세지 않습니다. 슬롯 줄을 쓸 수는 있고, 실행 거부는 문제 목록에 보입니다.
3. **계약 확인: 고침.** `hbs_plan.md`의 열쇠 규칙을 「읽기의 인자 전부, 이름 차례」로 고치고 까닭을 적었습니다. 까닭은 `ObservedReading`이 선언 차례도, 인자가 거르는 것인지도 모른다는 것이고, 파생 읽기의 pattern·unit이 열쇠에 드는 것도 함께 적었습니다. 시그니처와 「`step_slot` 줄에 자리 없음」은 그대로 둡니다.

**그 밖**
- 수용 기준 4를 투영으로도 채웠습니다. `the_projection_of_the_slots_is_the_hand_timeline`이 `slot.timeline`의 다섯 칸(테스트 줄, slot 줄, W, 기준점, from..to) 전부와 표식 갈래를 봅니다. `the_plan_text_shows_the_ordered_expectation_of_a_window`도 더했습니다.
- `plan-refused.diag` 대조 시험은 이 종류를 빼고 견줍니다. 그 손 기준은 SLOT-C 것이라 이 종류가 없기 때문입니다.
- 사전 점검 슬롯 시험은 이제 `runnable_despite_findings`로 계획을 만듭니다.
- 문서: `hbs_plan.md`, `hbs_engine.md`, `hbs_wire.md`, `hbs_view_steps.md`, `hbs_view_diagram.md`, `hbs_debug.md`, `functional-spec.md` 4.8, 코드 지도 `pure.md`(행과 src 수: plan, engine, debug, 합계).

## 수용 기준별 근거
- 1·2·3·5·6·7·8: 회차 1과 같습니다. 3번은 이 종류를 빼고 `plan-refused.diag`와 바이트로 같습니다.
- 4: 이제 충족합니다. 투영 시험이 `slot.timeline` 전체와 같습니다.
- 9: 다음 크레이트의 시험이 모두 통과했습니다: hbs_plan, hbs_engine, hbs_wire, hbs_debug, hbs_view_steps, hbs_view_diagram, hbs_workspace(그리고 회차 1의 hbs_script, hbs_catalog, hbs_view_source). 핵심 gate PASS입니다.

## 설계 결정과 이유
- **거부를 계획기에 둔 까닭.** 모든 대상이 `into_runnable`을 지납니다. 반면 엔진 오류에 갈래를 더하면 hbs_cli의 빠짐없는 `match`가 깨집니다. 엔진 쪽은 기존 갈래 `UnexpectedInput`으로만 막습니다.
- **`MarkMode` 이름.** `Ordered { ordinal: u32 }`과 `EndRead`로 지었습니다. 계약은 갈래를 더한다고만 했고 이름은 정하지 않았습니다.
- **`ProjectedSlot::from`의 범위.** 같은 목록에서 바로 앞 부분이 슬롯 step일 때만 사슬을 잇습니다. 계획의 `Grid` 규칙과 같습니다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3157 file(s) from 75 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 654 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- `observed_key` 시그니처, 열쇠 규칙, `step_slot` 줄의 자리 없음은 J177로 받아들여졌고 문서에 반영했습니다.
- `not-in-this-stage`와 엔진의 `NOT_IN_THIS_STAGE` 거부는 SLOT-N2가 없애야 합니다. 이름이 단계 표지라서 `-StageEnd` gate가 그때까지 실패합니다.
- 범위 밖이라 돌리지 않은 시험: hbs_knowledge_mcp의 계산 시험(step item에 `"slot":null`이 더해짐), hbs_cli. 그 코드는 바꾸지 않았고 둘 다 핵심 gate의 선택에 들지 않았습니다. 전체 gate에서 확인이 필요합니다.
- 화면 그림(SLOT-G)과 엔진 실행(SLOT-N2)은 하지 않았습니다.
- `docs/manual`은 기능이 아직 돌지 않으므로 고치지 않았습니다.

## 의존성과 lock 변경
없음. `tools/policy/wire-fields.txt`도 고치지 않았습니다.

## 리드에게 요청
- 전체 gate(`-Mode full`)로 hbs_knowledge_mcp와 hbs_cli를 확인해 주십시오.

REPORT SLOT-N1 58763e0eca89715646cc73a9565b349d86925ce0 gate=PASS
