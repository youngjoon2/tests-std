# SLOT-C 보고
- rev: 24 | package: SLOT-C | status: done
- branch: pkg/SLOT-C | commit: ee7d636eab243cccd22338d79c05396788a48f7f | gate: PASS

## 변경 요약
- ADR 0067(`docs/adr/0067-slot-time-and-ordered-expectations.md`)과 색인. 0019·0038·0056의 색인 상태 칸에 고친 곳을 적었다.
- 설계 문서
  - 6장: 6.1의 규칙 8. 6.2의 키워드 33개와 낱말 `at end`. 6.4의 문법(`slot`, `judge … { then }`). 6.5의 슬롯 표, 격자, 넘김 경고, 유지만 하는 슬롯, 순서 기대, 끝 읽기, 「아직 없는 것」. 6.6의 표 세 행과 `ask`·빈 step 문장. 6.7의 슬롯 안의 실패. 6.10의 카드와 다이어그램.
  - 7장: 슬롯의 명목·실측과 넘김 경고.
  - 13장: 시간 위험에 짧은 슬롯과 시각 없는 어댑터를 더했다. `then` 제외를 좁혔다.
  - README 결정 줄, 0장 한 줄, 10장 슬롯 행.
- 계약 문서
  - `hbs_script.md` 32절. `hbs_plan.md`, `hbs_engine.md`, `hbs_wire.md`, `hbs_catalog.md`, `hbs_cli.md`에 「SLOT-C」 절.
  - `hbs_record.md`에 「기록 판 6」: 내보내기 판 3, 줄 단위 판 2.
  - `scenario-csv.md`: 새 절(W와 실패 뒤, 4.1·4.2 표, 대응표 판 4, 가정 A1~A8, 손 기준). 앞 절의 고쳐지는 문장에는 「뒤에 바뀜」 표지를 달았다.
  - `ux.md` 3절에 「슬롯 시간의 낱말」 항목. `glossary.md`에 용어 일곱. `architecture/interfaces.md`에 3.10절. 코드 지도 `pure.md`에 행 다섯.
  - `tools/policy/wire-fields.txt`에 `lines_done`, `held_to`, `overrun`, `ordinal`, `read_late`. `fixtures/README.md`에 s13 절.
- 골격
  - `hbs_script::slot`: 낱말 셋과 `Slot`.
  - `hbs_plan::step_slot`: `StepSlot`, `PlannedAnchor`, `SlotEntry`, `OrderedExpect`, `EndRead`, `ObservedKey`. `observed_key`는 `NotInThisStage`를 돌려준다.
  - `hbs_engine::slot`: `slot_start`, `slot_overrun`, `place_ordered`. 셋 다 `NotInThisStage`를 돌려준다.
  - `hbs_record::version6`: `SlotEvent`, `SlotAnchor`, `Overrun`, `OverrunCause`와 철자, `EXPECT_AT_END`, `SLOT_OVERRUN`.
  - `RECORD_VERSION`은 5 그대로다. `Keyword`, `NodeKind`, `EventBody`, `Mode`, `VerdictNote`에는 갈래를 더하지 않았다.
- 손 fixture는 모두 `fixtures/s13/slot/` 아래이고 판 필드가 있다.
  - `syntax/`: `slot.hbt`, `refused.hbt`/`.diag`, `plan-refused.hbt`/`.diag`.
  - `plan/slot.timeline`.
  - `engine/cases.timeline`(사례 열둘)과 `.hbt` 여덟.
  - `record6/v6.lines`(줄 열아홉), `record6/record-version.cases`.
  - `export/headers.txt`.
  - `project/duts/`: gw와 gw_late의 DUT·모델.
  - `csv/`: 판 4 대응표와 선언 오류 둘. 짝 다섯(`d_same_slot`, `g_action_window`, `same_key`, `level_end`, `absent`)에 `.std.csv`. `wait_over_window`. 거꾸로의 거부 둘과 `reverse.refusals`. `draft/timing`. `restated/**`: s7의 기대 `.hbt` 스물둘과 `timing.txt`를 새 규칙으로 다시 썼다.

## 수용 기준별 근거
1. 계약 문서의 예가 모두 손 fixture로 있고 판 필드가 있다.
   - 설계 6.5의 예 블록은 `csv/d_same_slot.hbt`의 4행부터 끝까지와 바이트로 같다(diff로 확인). 순서 기대 블록은 `syntax/slot.hbt` 25~28행이다.
   - 진단 표는 `refused.diag`와 `plan-refused.diag`, 기록 줄은 `v6.lines`, 내보내기 머리는 `headers.txt`에 있다.
   - 판 필드: `hbt 1`, `hbs-diag 1`, `hbs-slot-plan 1`, `hbs-slot-timeline 1`, `hbs-lines 1 record`(머리의 `"record":6`), `hbs-export-headers 1`, `hbs-csv-refusals 1`, `hbs-csv-timeline 2`, 대응표 `version = 4`.
2. 골격이 컴파일되고 기존 시험이 통과한다. 새 문법이 아직 거부된다는 사실은 `hbs_script.md` 32.6절과 `hbs_plan.md`에 적었다.
   - `tests/slot_stage`(hbs_script): 지금 해석기는 `slot`과 `then` 줄마다 `unknown-keyword` 하나만 낸다.
   - `tests/slot_lines`(hbs_wire): 지금 코덱은 판 6의 `slot` 줄을 `k`로, 끝 읽기를 `mode`로, 표지 `slot_overrun`을 `notes`로 거부한다.
   - 골격 시험: `the_key_rule_is_a_skeleton`, `the_slot_rules_are_skeletons`.
3. 판 1~5의 기준 기록이 그대로 읽힌다. 기록 코드와 판은 바꾸지 않았고, 기존 기록 시험이 gate에서 통과했다.
4. 핵심 gate PASS(아래 출력).

## 설계 결정과 이유
- **먼저 확인할 사실 넷**
  - (1) 전송은 기록 줄의 멤버를 이름 짓는다. `hbs_wire`의 `line_write`·`line_read`가 쓰고, 이름은 `wire-fields.txt`가 지킨다. 그래서 `hbs_wire.md` 절과 이름 다섯을 더했다.
  - (2) 판정 불가와 경고는 step을 끊지 않는다. `walk.rs`의 `stop_of`는 실패와 오류만 멈추게 한다.
  - (3) `pause_windows`는 `Work::Windows` 틀만 돈다. SLOT-N2가 슬롯의 관측자도 그 길에 넣어야 한다. 판정 규칙 `paused_in_window`는 그대로 쓴다.
  - (4) 지금 내보내기(JUnit, CSV, 줄 단위)는 경고도 판정 줄의 표지도 싣지 않는다. J164가 「내보내기에 남는다」를 요구하므로 내보내기 판 3(CSV 열 `warnings`, JUnit `testcase`의 `<property name="warning">`)과 줄 단위 판 2(열 `notes`, `slot` 행)를 정했다.
- **넘김은 경고다(J164).** 그 슬롯의 판정 줄은 슬롯의 끝에 줄 차례로 쓴다. 기록은 덧붙이기만 하므로, 넘김을 알기 전에 결정된 줄에도 표지를 붙이려면 이 길이 필요했다. 슬롯 안의 실패도 그 step을 끊지 않으므로 흐름은 같다.
  - 넘긴 슬롯의 끝 읽기는 줄이 끝난 뒤 곧 읽고 표지를 붙인다. 초안의 「읽지 않고 판정 불가」는 J164와 맞지 않아 버렸다.
- **늦은 것과 기준점.** `paused` 원인과 `after_pause` 기준점을 정했다. 늦은 것의 차례는 도착 → 일시 정지 → 줄 → 준비, 기준점의 차례는 넘김 → 일시 정지 → 끝 읽기다.
- **`ask-in-slot`, `operator-in-slot`은 `hbs_plan`의 종류다.** 초안은 `hbs_script`로 두었지만, 부른 그룹을 펼쳐야 알므로 `ask-while-watching`과 같은 자리에 두었다.
- **새 결합 종류 `slot-length`.** W가 0인 슬롯을 거부한다.
- **이름.** 계획의 모듈은 `step_slot`이다. 계획 글의 줄은 `step_slot`이다. 기존의 `SlotId`와 계획 글의 `slot` 줄이 이미 이름 붙은 값을 뜻하기 때문이다.
- **해석기는 고치지 않았다.** 새 줄은 지금처럼 `unknown-keyword`다. 동작을 바꾸지 않으려는 것이다. `NotInThisStage`는 순수 규칙의 골격 함수(계획과 엔진)에만 두었다.
- **설계 6.2의 목록은 지금 33개로 고쳤다.** `hbs_catalog.md` 25절 표에도 `slot`, `then` 행을 더했다. 대신 `hbs_catalog`의 근거 시험 둘이 그 두 낱말을 빼고 견주게 고쳤다. 구현 꾸러미는 `docs/`를 고칠 수 없으므로, SLOT-N1은 그 빼기만 지우면 된다.
- **ux 낱말은 3절 표 밖의 규칙 항목으로 두었다.** `hbs_schema`의 시험이 표와 `StatusWord`를 바로 견주는데 `hbs_schema`는 범위 밖이다. SLOT-N2가 표와 `StatusWord`로 옮긴다.
- **CSV 거꾸로의 표준 꼴(시간 칸).** 슬롯에 동작이 있으면 동작 행이 W이고 기대 행은 0이다. 기대만 있으면 기대 행이 W다. 대기 행은 언제나 `waitTime`을 쓴다. 판 4 대응표의 선언 오류 원인으로 `absent / expected`와 `absent / event`를 더했다.
- **s7의 기준은 얼린 기준으로 남긴다.** 구현 꾸러미가 `fixtures/`를 고칠 수 없으므로 새 규칙의 기대는 `s13/slot/csv/restated/`에 따로 썼다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3605 file(s) from 87 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 687 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **사고 하나.** 처음 시험 한 번을 셸의 현재 폴더를 확인하지 않고 돌려서 `D:\hbstudio`에서 `cargo test -p …`가 돌았다. 그 빌드 산출물이 `D:\hbstudio\target`에 쓰였다. 소스와 git 상태는 바꾸지 않았다. 그 뒤로는 모두 n4에서 돌렸다.
- **코드 지도의 수.** `pure.md` 첫머리의 파일 수와 줄 수는 다시 세지 않았다. 새 파일 넷만큼 낡았다.
- **`functional-spec.md`는 고치지 않았다.** 구현된 기능이 없다.
- **ux 3절 낱말의 표 옮기기와 `StatusWord`는 SLOT-N2의 몫이다.**

## 의존성과 lock 변경
없음.

## 리드에게 요청
- **차선 문제 넷**
  - SLOT-N3의 변환 출력 변경(모든 테스트에 `on fail continue`, 슬롯 꼴)은 G 차선 시험을 깬다. s7 기준을 읽는 시험은 `hbstudio/tests/test_formats`(`wait.hbt` 왕복), `fx_ui1/files.rs`, `fx_ui1b/chrome.rs`·`views.rs`, `hbs_view_source/tests/part2/csv_grid.rs`(`action-event` 행)다. N3을 G 차선으로 하거나 이 파일들을 범위에 넣어야 한다.
  - SLOT-N2가 판을 6으로 올리면 `hbstudio/tests/fx_ask2`(`s11/record5/record-version.cases`를 읽음)를 확인해야 한다.
  - SLOT-N2는 `StatusWord`에 갈래를 더한다. 이를 빠짐없이 짝짓는 G 크레이트가 깨질 수 있다.
  - SLOT-N2의 범위에는 `hbs_wire`, `hbs_cli`, `hbs_schema`, `docs/spec/ux.md`가 들어야 한다.
- **SLOT-N1 수용 기준 초안**(G 차선: `hbs_script`, `hbs_plan` 결합·투영·글·완성, `hbs_catalog` 키워드, `hbs_workspace` 짝)
  1. `syntax/slot.hbt`가 무손실로 왕복하고 `format`의 바이트가 같다. 노드는 `Slot`, `Then`, `Judge::at_end`이고 범위가 있다.
  2. `refused.hbt`의 `parse` 진단이 `refused.diag`와 정확히 같다.
  3. `plan-refused.hbt`의 결합 진단이 `plan-refused.diag`와 정확히 같다. `gw.dut.toml`과 std 레지스트리로 묶는다. `slot.hbt`의 `id=256`은 `then-other-source`가 아니다.
  4. 계획의 시간선이 `plan/slot.timeline`과 같다.
  5. `Keyword::Slot`·`Then`이 33개로 선다. `KEYWORD_ENTRIES`가 25절 표와 같고, `hbs_catalog` 키워드 시험의 빼기를 지운다. 완성이 step의 첫 줄 자리에서 `slot`을, 창의 사건 `expect` 아래에서 `then`을 낸다.
  6. `== 1 at at end`의 앞 `at`은 단위로 읽힌다.
  7. `slot_stage`와 `the_key_rule_is_a_skeleton`을 바꾸고 `step_slot`의 `NotInThisStage`를 없앤다.
- **SLOT-N2 수용 기준 초안**(`hbs_engine`, `hbs_record`, `hbs_wire`, `hbs_cli` 실행 글, `hbs_schema`, `ux.md`. 별도 검토)
  1. `engine/cases.timeline`의 사례 열둘이 주입한 시계로 기대 줄과 같다.
  2. 판이 6이 되고 `RECORD_VERSIONS_READ`는 1~6이다. 판 1~5 기준 기록이 그대로 읽힌다. `s13/.../record-version.cases`를 쓴다.
  3. `v6.lines`의 모든 줄이 바이트로 왕복한다. 판 1~5 기록의 판 6 멤버는 `Misplaced`다. 접기 규칙 1~4를 본다.
  4. 내보내기 판 3과 줄 단위 판 2의 머리가 `headers.txt`와 같다. 넘긴 슬롯의 경고 칸과 속성이 선다.
  5. 결과 줄 2f가 선다. 넘김만 있는 통과는 종료 0이다.
  6. 슬롯 안의 일시 정지는 `paused_in_window`와 `after_pause`가 된다.
  7. ux 낱말이 표와 `StatusWord`로 옮겨진다. `slot_lines` 시험을 바꾼다. 엔진의 `NotInThisStage`를 없앤다.
- **SLOT-N3 수용 기준 초안**(`scenario_csv`, 대응표 판 4, `hbs convert` 글)
  1. 짝 다섯은 CSV → `.hbt`의 바이트가 `.hbt`와 같다. `.hbt` → CSV는 `.std.csv`(없으면 입력)와 같다.
  2. `wait_over_window`: 엄격은 `Timing`으로 거부하고 세부가 계약대로다. 초안은 `.draft.hbt`와 같다.
  3. `reverse.refusals`의 두 거부가 그 줄·이유·세부로 난다.
  4. 판 4 대응표를 읽는다. 선언 오류 둘(`absent / expected`, 판 3의 `kind / observe`)이 난다.
  5. `restated/**`가 s7 CSV 입력의 새 출력(엄격과 초안)과 같다. `timing.txt`는 판 2다.
  6. 시뮬레이션: `d_same_slot.hbt`를 `gw`로 돌리면 `통과: 1`이다. `gw_late`에서는 C의 줄이 실패다.
  7. 두 방향의 결과에서 계획의 시간선이 같다.
- **SLOT-G 수용 기준 초안**
  1. 작성 목록과 완성이 `slot`과 `then`을 제자리에서 낸다.
  2. 카드, 다이어그램, 단계 보기의 스냅샷이 명목 구간과 실측을 따로 그린다. 넘긴 슬롯에 「슬롯 시간 넘김 · 양 · 늦은 것」이 붙는다. 순서 기대는 번호 붙은 줄이고, 끝 읽기는 레인 끝의 표식이다.
  3. 결과 화면의 테스트 행이 경고를 보이고 판정은 그대로다.
  4. 눈으로 볼 것은 소유자 확인으로 넘긴다.

REPORT SLOT-C ee7d636eab243cccd22338d79c05396788a48f7f gate=PASS

## main 합침 (주도 세션 기록)
- main d29a2b4e를 합침(49948f8c, 충돌은 hbs_cli.md 끝의 두 절, 둘 다 남김), pure.md 수 다시 셈(9a921904). 범위 파일 base를 d29a2b4e로 옮김. 자기 gate PASS.
- REPORT SLOT-C 9a92190453617cf479526a6c93f9b0b7977fa468 gate=PASS
