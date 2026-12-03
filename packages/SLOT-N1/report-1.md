# SLOT-N1 보고
- rev: 24 | package: SLOT-N1 | status: blocked
- branch: pkg/SLOT-N1 | commit: fe1554be99a8a271aa445a10e03dc18ac534ff2f | gate: PASS (core)

**막힌 까닭 둘 (자세한 것은 「리드에게 요청」).** (1) 계약이 정한 타입 셋(`WindowEntry::Ordered`, `MarkMode`의 두 갈래, `ProjectedKind::Step`의 슬롯)을 더하면 범위 밖 크레이트가 컴파일되지 않습니다. 그 가운데 hbs_wire와 hbs_debug는 범위 안의 hbs_workspace가 의존하므로 범위 안 크레이트도 깨집니다. 그래서 셋 다 넣지 않았습니다. (2) 엔진이 아직 슬롯을 돌리지 못하는 동안 슬롯이 든 계획을 실행하면 무엇이 보이는지를 계약이 정하지 않았습니다(지시대로 멈추고 보고합니다). 핵심 gate는 PASS이고 작업 트리는 깨끗합니다. AGENTS 8절이 막힌 꾸러미의 끝 줄을 `gate=FAIL`로 정하므로 끝 줄은 그렇게 냈습니다. 실제 gate 결과는 아래 원문과 같이 PASS입니다.

## 변경 요약
- **hbs_script**
  - `Keyword::Slot`(`Step` 뒤)과 `Keyword::Then`(`Expect` 뒤)을 더해 키워드는 33개입니다.
  - 노드 `NodeKind::Slot(slot::Slot)`, `NodeKind::Then(Judge)`과 필드 `Judge::at_end`를 더했습니다.
  - `ScriptKind`·`PlainKind`에 `slot-not-first`, `then-needs-expect`, `at-end-needs-slot`을 더했습니다(층 structure, 20절 표의 끝).
  - 꼴은 `form.rs`(`slot`, `then_line`, `judge`의 `at end` 떼기)가, 자리는 `parse.rs`가 봅니다. `slot` 줄 아래는 창처럼 다룹니다.
  - 표준 표기(`slot 10 ms`, `at end`), 토큰, `AddArgument`(then 줄), `InsertionRules`(slot과 then의 자리)를 고쳤습니다.
- **hbs_catalog**: `KEYWORD_ENTRIES` 33줄(25절 표의 글 그대로)과 영어 글을 넣었습니다. `tests/keywords`의 빼기를 지웠습니다.
- **hbs_workspace**: 작성 목록에 `slot`(Duration 칸 하나)을 넣었습니다. `then` 행은 사건 읽기마다 비교 행과 `· occurs` 행이고, 선언이 없으면 꺼진 키워드 행 하나입니다.
- **hbs_plan**
  - `PlanStep::slot: Option<StepSlot>`. 슬롯 아래 줄은 창과 같은 `observe.rs`의 `entries`(닻 없음)로 묶습니다. 갈래는 Observer, Ordered, EndRead, Let입니다.
  - 기준점은 `Binder::listed_line`이 정합니다(같은 목록의 바로 앞 계획 노드가 슬롯 step이면 Grid). 테스트 본문, step, 그룹 본문, 반복 본문에 모두 적용됩니다.
  - `PlanKind` 일곱: `slot-length`, `slot-overrun`, `then-other-source`, `then-needs-event`, `at-end-needs-level`, `ask-in-slot`, `operator-in-slot`. 사람의 줄 둘은 `person_refused`가 내고, 감시가 무장된 경우가 먼저입니다.
  - `observed_key`의 본문을 넣었습니다.
  - 계획 글에 `step_slot <값> start|grid`와 그 아래 줄을 씁니다.
  - 완성은 `slot`을 step의 첫 줄 자리에서, `then`을 창·슬롯 아래 사건 `expect` 아래에서 냅니다. 슬롯 안 조건은 사건도 냅니다.
  - 키워드 폼에 `slot`과 `then`을 넣었고, 사전 점검이 슬롯 줄이 읽는 멤버도 셉니다.
- **문서**
  - `hbs_script.md`: 20절 표에 세 행, 32.1·32.6·32.7, 키워드 수.
  - `hbs_plan.md`: 4.12절 표에 일곱 행, 「SLOT-N1」 절(한 것과 못 한 것).
  - `hbs_catalog.md`, `hbs_workspace.md`.
  - `functional-spec.md` 4.8 「계약은 있고 구현은 아직인 것(슬롯 시간)」.
  - 코드 지도 `pure.md`: 행, 시험 무리, fixture 폴더, `src` 수를 다시 셌습니다.

## 수용 기준별 근거
1. **충족.** `hbs_script/tests/slot_forms`의 `the_slot_file_reads_back_without_a_finding_and_is_in_the_standard_form`(바이트 보존, 줄마다 노드, `format` 패치 없음)과 `the_nodes_of_the_slot_file_are_the_contracts`(줄마다 종류·부모, 길이·조건·`at end` 범위).
2. **충족.** `the_refused_places_give_the_hand_findings`: `refused.diag`와 바이트로 같습니다.
3. **충족.** `hbs_plan/tests/slot_plan`의 `the_binding_findings_of_the_slot_forms_are_the_hand_table`: gw의 역할(BUS_A·B·C, can)을 손으로 쓴 프로필과 std 레지스트리로 묶은 결과가 `plan-refused.diag`와 바이트로 같습니다. `the_slot_of_the_hand_file_holds_its_lines`가 `id=256`과 `0x100`이 한 열쇠임을 봅니다(then-other-source 없음).
4. **부분.** `the_slots_of_the_plan_are_the_hand_timeline`은 계획의 슬롯(테스트 줄, slot 줄, W, 기준점)이 `slot.timeline`과 같은지, 구간이 계획의 길이로 이어지는지 봅니다. 계약의 「시간선(투영)」인 `ProjectedKind::Step`의 슬롯은 막혀서 넣지 못했습니다.
5. **충족.**
   - Keyword 33개: hbs_script의 `tests/surface`·`s2_surface`, hbs_catalog의 `tests/keywords`(빼기 지움, 33개 단언).
   - 완성: `the_completion_offers_slot_and_then_at_their_places`.
   - 작성 목록: `hbs_workspace` `derived/slot_n1.rs`.
6. **충족.** `the_at_before_the_end_read_is_a_unit`.
7. **충족(범위 안).** `slot_stage`는 `slot_forms`로, `slot_skeleton`(`the_key_rule_is_a_skeleton`)은 `slot_plan`의 열쇠 사례로 바꿨습니다. `step_slot`의 `NotInThisStage`(`StepSlotError`)는 없앴습니다.
8. **충족.** `hbs_script/tests/properties/trees.rs`의 생성기가 slot 줄, 순서 기대(within과 slot 아래), 끝 읽기를 씁니다. 왕복, 표준 표기, 편집 국소성 속성이 새 줄을 포함합니다. 임의 글 속성에 `slot`, `then`, `at`, `end`를 더했고, hbs_plan 결합 속성에 `every_slot_form_keeps_the_properties_alone_and_in_a_slot_step`을 더했습니다.
9. **충족.** 기존 시험이 통과하고 문서를 고쳤으며 핵심 gate는 PASS입니다.

## 설계 결정과 이유
- **`at end`를 먼저 뗍니다.** 줄의 마지막 두 토큰이 정확히 `at`·`end`(각각 조각 하나)이면 조건을 그 둘을 뗀 조각에서 읽습니다. 그래서 `== 1 at at end`의 앞 `at`은 단위가 되고, `id=0x100 at end`는 unit-on-radix가 되지 않습니다.
  - always, never, watch, wait until 줄의 `at end`는 명시적으로 line-invalid입니다(32.2절).
  - then 줄은 일반 규칙을 따릅니다.
- **자리를 보는 차례.**
  - slot 머리는 부모를 보기 전에 slot-not-first를 봅니다.
  - then은 부모가 then이면 child-not-allowed이고, 그 밖의 맞지 않는 자리는 then-needs-expect입니다.
  - 끝 읽기는 꼴을 다 읽은 뒤 부모를 봅니다.
- **`s2_diag`의 「종류마다 사례」 시험은 슬롯 세 종류를 건너뜁니다.** fixtures/s2는 범위 밖이므로, 세 종류는 `refused.diag`(slot_forms)가 봅니다.
- **슬롯 길이가 묶이지 않거나 slot-length이면 그 step에는 계획 노드가 없습니다.** 지적이 까닭을 말합니다.
- **then-needs-event는 머리나 then 줄 어느 쪽이든 레벨이면 then 줄의 원천에 섭니다.** 머리가 묶이지 않으면 then 줄에는 말하지 않습니다.
- **`slot-overrun`은 step 맨 위의 Wait 계획 노드만 셉니다.** 하나라도 실행이 채우는 값(Slot)이면 말하지 않습니다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1944 file(s) from 30 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 400 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **`observed_key` 시그니처.** 계약 줄 `pub enum StepSlotError { NotInThisStage } // SLOT-N1이 없앤다`를 열거째 없앴습니다. 그래서 `observed_key(&ObservedReading) -> ObservedKey`(Result 아님)입니다.
- **열쇠의 인자.** 계약은 「타입이 filter로 선언한 인자, 읽기의 선언 차례」인데, 구현은 `ObservedReading::args` 전부를 이름 차례로 줄 세웁니다. ObservedReading은 선언 차례와 filter 여부를 모르고, 계약이 그 시그니처를 고정했기 때문입니다. 차이: 파생 읽기(console.number)의 pattern·unit도 열쇠에 듭니다. 값은 Literal·Default·Dut을 값으로 견주고, Slot은 그 이름끼리만 같습니다.
- **계획 글의 `step_slot` 줄에는 「자리」가 없습니다.** StepSlot이 StepRef를 지니지 않기 때문입니다.
- **넣지 못한 것 (막힘 1)**
  - `WindowEntry::Ordered`: within 아래 순서 기대는 묶이고 지적도 내지만, 계획에 항목이 없어 조용히 빠집니다.
  - 투영의 슬롯과 `MarkMode` 두 갈래.
- **실행에 대한 위험 (막힘 2).** 이 커밋의 계획은 슬롯이 든 테스트를 실행 가능으로 내지만, 엔진(walk.rs)은 `PlanStep { nodes, .. }`만 봅니다. 그래서 슬롯의 판정 줄·끝 읽기·시간이 조용히 빠진 채 돕니다. SLOT-N2 전에 main에 병합하면 정직성 위반입니다.
- record_lines의 하한은 슬롯 줄을 세지 않습니다(하한이라 틀리지는 않습니다).
- 설명서(`docs/manual`)는 기능이 아직 돌지 않으므로 고치지 않았습니다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. **범위 넓힘 (막힘 1).** 계약 타입을 넣으려면 다음을 고쳐야 합니다.
   - `WindowEntry::Ordered`: hbs_debug/src/index.rs:240, hbs_engine/src/fit.rs의 480·543·743, hbs_engine/src/walk.rs의 2619·4313·5301의 빠짐없는 match.
   - `MarkMode`의 두 갈래: hbs_wire/src/knowledge/calculation.rs:23, hbs_view_steps/src/rows.rs:892, hbs_view_diagram/src/layout.rs:622.
   - `ProjectedKind::Step`의 필드: hbs_wire calculation.rs:53과 hbs_view_steps rows.rs:675의 `Step{title,parts}` 패턴(`..` 없음).
   - hbs_wire의 투영 JSON에 새 필드 이름을 넣으려면 `tools/policy/wire-fields.txt`도 필요합니다.
   - hbs_workspace가 hbs_wire와 hbs_debug에 의존하므로 SLOT-N1 범위만으로는 넣을 수 없습니다. 이 꾸러미 범위에 위 파일을 넣을지, SLOT-N2나 SLOT-G로 옮길지 정해 주십시오.
2. **엔진이 슬롯을 돌리기 전의 동작 (막힘 2).** 계약이 정하지 않았습니다. 고를 길:
   - (a) SLOT-N1과 SLOT-N2를 함께 병합합니다.
   - (b) 계약에 「슬롯이 든 계획은 SLOT-N2 전까지 실행 거부」를 정합니다(새 이름이 필요합니다).
   - (c) 엔진의 맞춤(fit.rs)이 거부하게 합니다(범위 밖).
3. **계약 확인.** `observed_key`의 시그니처와 열쇠 규칙(인자 전부, 이름 차례), 그리고 `step_slot` 줄의 자리 없음을 받아들일지, StepSlot에 StepRef나 선언 정보를 줄 계약 변경을 낼지 정해 주십시오.

REPORT SLOT-N1 fe1554be99a8a271aa445a10e03dc18ac534ff2f gate=FAIL
