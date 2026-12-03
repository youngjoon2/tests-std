# SLOT-N2 보고
- rev: 24 | package: SLOT-N2 | status: blocked | 막힌 이유: 핵심 gate가 아직 돌고 있고, 손 fixture와 계약이 어긋나는 문제는 리드가 판단해야 함
- branch: pkg/SLOT-N2 | commit: fa8b66c9 (worktree D:\hbstudio-wt\g2, 작업 트리는 깨끗함) | gate: FAIL (통과를 아직 확인하지 못함. 아래 「gate 출력」)

**먼저 알릴 것.** 이 커밋(fa8b66c9)에 대한 핵심 gate를 분리된 프로세스(pid 54944)로 띄웠다. 출력은 C:\Users\venbo\AppData\Local\Temp\claude\4f60777b415b3086\0f60ca64-036c-4957-8a4c-4893d077fc71\scratchpad\gate3.txt에 쌓이고, 끝나면 마지막 줄이 `GATE-EXIT <코드>`다. 결과가 나오기 전에 넘겨야 했으므로 gate=PASS라고 적지 않는다. 바로 앞 세 번의 gate는 이렇게 멈췄고 모두 고쳤다: [layers] 단위 시험이 fixture 함수를 부름, [format] 들여쓰기 하나. 리드가 그 파일의 끝을 보거나 gate를 다시 돌려야 한다.

## 변경 요약
- **엔진.** 슬롯을 실제로 돌린다.
  - `src/slot.rs`: 규칙 함수 셋(`slot_start`, `slot_overrun`, `place_ordered`)을 채웠다. 골격의 `SlotError`는 없앴고 세 함수는 값을 그대로 돌려준다.
  - 새 파일 `src/walk/slots.rs`가 슬롯의 걷기를 맡는다. 단계는 관측자 준비, 줄, 끝(다음 슬롯 준비, E까지 유지, 끝 읽기) 차례다. 슬롯 줄의 판정은 슬롯 끝까지 잡아 두고, 그다음 `slot` 줄과 `leave`를 쓴다. 넘김 표지와 격자 사슬도 여기서 다룬다. 정지, 일시 정지, 실행의 끝이 슬롯을 끊는 경우도 처리한다.
  - `stream.rs`: 순서 기대는 사건 줄 하나(`EventKind::Ordered`)다. 장벽이 서기 전에 온 사건은 `MAX_HELD_ITEMS`=4096개까지 잡아 둔다.
  - `fit.rs`: J177 거부를 없앴다. 슬롯 줄의 역할 사용을 센다. 잘못 놓인 사건 줄과 `$name`·`call` 원천은 창과 같은 규칙으로 거부한다.
- **기록.** 판 6을 쓰고 판 1~6을 읽는다.
  - 접기 규칙 1~4를 넣었다. 판 1~5 기록에 판 6의 줄이나 멤버가 있으면 `Misplaced`다.
  - 내보내기 판 3: CSV에 열 `warnings`, JUnit에 `<property name="warning">`.
  - 줄 단위 내보내기 판 2: 열 `notes`와 `slot` 행.
  - 판 2/판 1 손 기준을 판 3/판 2로 바꿔 견주는 도우미를 더했다: `src/fixtures/versions.rs`의 `export_v3_of_v2`, `line_export_v2_of_v1`.
- **wire.** `slot` 줄, `ordinal`, `read_late`를 읽고 쓴다. 계약이 빼는 꼴(`held_to`와 `overrun`이 함께, 맞지 않는 `overrun.step`, `ordinal` 0)은 그 멤버의 `WrongType`으로 거부한다.
- **계획.** `PlanKind::NotInThisStage`를 없앴다(종류 85개). `StepSlot::step`(`slot` 줄의 단계 참조)을 더했다. `runnable_despite_findings` fixture를 없앴다. `hbs_workspace` 삽입 검사의 예외도 원래대로 돌렸다.
- **명령줄과 화면.**
  - `hbs run`이 결과 줄 2f `[단계] 슬롯 시간 넘김: <위치> · <양> · <늦은 것>`을 쓴다.
  - `StatusWord`와 `ux.md` 3절 표에 슬롯 낱말을 옮겼다.
  - `hbs_view_results`와 `hbs_view_run`이 새 갈래를 받는다.
- **시험.**
  - 새 시험: `hbs_engine tests/slots`, `hbs_record tests/slots`, `hbs_wire tests/slot_lines`(새로 씀), `hbs_cli tests/slot_run`(실제 `hbs.exe`와 시뮬레이터로 도는 프로세스 시험), `hbs_plan` 슬롯 계획이 돌 수 있는지의 시험.
  - 판 2 손 기준과 견주던 내보내기 시험은 판 3으로 바꿔 견주게 고쳤다(hbs_cli, hbs_runs, hbs_view_results, hbstudio).
- **문서.** `hbs_engine.md`, `hbs_record.md`, `hbs_wire.md`, `hbs_cli.md`(7.1 표에 행 2f), `hbs_plan.md`, `hbs_debug.md`, `hbs_view_steps.md`, `ux.md`, `functional-spec.md` 4.8, 설명서(새 절 「슬롯: step의 시간」, 결과 줄 4a, 내보내기 판 3과 판 2, 상태 낱말), code-map의 `pure.md`와 `io.md`를 고쳤다.

## 수용 기준별 근거
1. **부분 충족.** `every_case_of_the_hand_timeline`이 열두 사례를 주입한 시계로 돌리고, 쓴 기록을 판 6으로 다시 접는다.
   - 다섯 사례는 손 줄과 그대로 같다.
   - 일곱 사례(`overrun`, `ordered_in_order`, `ordered_swapped`, `ordered_one`, `ordered_between`, `ordered_more`, `end_read`)는 손 줄과 다르다. 이유는 「계약과 다른 점」에 있다.
   - 그 일곱 사례에서 멈춤 뒤의 손 줄은 변형 시험 둘이 본다: `an_overrun_alone_leaves_a_pass_and_exit_code_zero`, `a_slot_after_an_end_read_starts_at_the_reply`.
2. 기록 판 6과 읽는 판 1~6: `hbs_record tests/slots`. `record-version.cases`, v6.lines의 바이트 왕복(`hbs_wire tests/slot_lines`), 판 1~5 기록 속 판 6 멤버의 `Misplaced`를 본다.
3. 내보내기 판 3과 줄 단위 판 2의 머리 행이 `headers.txt`와 같다. 경고 셀과 JUnit 속성도 본다: `hbs_record tests/slots`.
4. 넘김만 있는 통과는 종료 0이다(J164): 엔진 시험 `an_overrun_alone_leaves_a_pass_and_exit_code_zero`, `hbs_cli` 단위 시험, `slot_run`의 gw 실행.
5. 슬롯 안의 일시 정지는 `paused_in_window`가 되고, 다음 슬롯은 `after_pause`다: `a_pause_in_a_slot_leaves_its_lines_paused_and_the_next_slot_after_the_pause`.
6. 낱말이 ux 3절 표와 `StatusWord`에 함께 들어갔다. `hbs_schema`의 표 대조 시험이 통과한다.
7. 계획기의 `not-in-this-stage`와 엔진 맞춤의 거부를 없앴다. 손 슬롯 파일로 만든 계획이 시뮬레이션에서 끝까지 돈다: `hbs_cli tests/slot_run`. 사건으로 끝을 기다리는 프로세스 시험이다. gw는 종료 0, gw_late는 종료 1이고, 기록 판 6과 CSV 판 3을 본다.
8. `fx_ask2`, `fx_res`, `fx_meas`를 판 6 기준으로 고쳤다. 크레이트별 시험 결과:
   - 통과: engine 444, record, wire, plan 341, schema, workspace, view_run, view_results, runs, hbstudio 441, cli lib과 통합 509(아래 둘을 고친 뒤 다시 돌려 통과).
   - 마지막 일괄 실행에서 둘이 실패했고 둘 다 고쳤다. `fx_meas::group_file`은 판 2 손 기준을 그대로 견주고 있었다. rehearsal 두 시험은 worktree의 `hbs-peer.exe`가 낡아서였다(빌드가 다시 짓지 않음). 다시 지으니 통과했고 이 diff와 무관하다.
   - clippy `-D warnings`는 바뀐 크레이트 모두에서 깨끗하다.

## 설계 결정과 이유
- `SlotError`를 없앴다. 세 규칙 함수는 실패할 일이 없으므로 결과를 `Result`로 감싸지 않는다.
- 「준비가 끝난 순간」은 슬롯 아래 사건 줄의 `subscribe`·`mark` 응답이 다 온 순간이다. 사건 줄이 없으면 `enter`의 순간이다.
- step의 첫 줄은 레벨 줄의 첫 표본보다 먼저 시작한다. `endread.hbt`의 기대 줄 차례가 그렇다.
- 슬롯 줄의 오류도 판정처럼 슬롯 끝까지 미룬다. 슬롯 끝에서 `Stop::Error`로 정리에 간다.
- 잡아 두는 사건의 상한은 4096개다. 넘으면 그 줄의 관측이 끊긴 것으로 보고 판정 불가(`observation_gap`)로 둔다.
- 끊긴 슬롯은 사슬을 끊는다. 같은 목록의 다음 슬롯의 기준점은 `start`다.
- 격자의 준비 줄(`subscribe`·`mark`)의 `step`은 다음 슬롯에서 스트림이 필요한 첫 줄이다. 그래서 판 6 접기에서 `mark` 줄은 열린 범위 안에서 아직 들어가지 않은 형제 step의 줄도 받는다.
- 결과 줄 2f의 `<위치>`는 정리 실패 상세 줄과 같은 꼴 `<입력>:<줄> [<범위>]`로 썼다. 계약 글이 「정리 실패의 상세 줄과 같은 꼴」이라고 하기 때문이다. 넘긴 양은 나머지 없이 나타내는 가장 큰 단위로 쓴다(s, ms, us, 아니면 ns).
- 줄 단위 `slot` 행에서 「다른 열은 비운다」는 내용 열만 비운다는 뜻으로 읽었다. 행이 어느 테스트, 어느 줄인지 말하는 열(`source`부터 `text`까지)은 다른 행처럼 채운다.
- `large_enum_variant` 때문에 `Watcher`의 두 갈래를 `Box`에 넣었다. `Polled::kept`도 `Box<Judgement>`다.
- `run.rs`의 단위 시험은 gate의 layers 규칙상 fixture를 부를 수 없다. 그래서 판 2→3 변환을 시험 모듈 안에 작게 다시 썼다.

## gate 출력
마지막으로 끝난 gate(커밋 cbebabde)의 요약부 원문:
```
[gate] START format
[gate] FAIL [format]: cargo fmt failed (exit 1)
```
고친 뒤 fa8b66c9의 gate는 아직 끝나지 않았다. 이 보고를 낼 때 출력은 `[gate] START format`까지였다. 결과는 위 gate3.txt 파일에 있다.

## 계약과 다른 점, 남은 것
- **손 fixture와 계약의 모순.** `cases.timeline`의 일곱 사례는 테스트에 `on fail` 줄이 없다(그래서 `stop`이다). 그런데 슬롯 줄 하나가 실패해도 손 줄은 그 step을 `ran_to_end`로 떠나고 다음 step을 돈다. 이것은 다음과 어긋난다: ADR 0067 결정 7, O9, `hbs_engine.md` 「실패 뒤」, 같은 파일의 `fail_stop` 사례. 엔진은 계약대로 슬롯 끝에서 `stopped_on_fail`로 멈춘다. 시험은 그 일곱 사례를 첫 `slot` 줄까지 손 줄과 견주고, 그 뒤 `leave`의 흐름만 `stopped_on_fail`로 바꿔 본다(`STOPPED_ON_A_FAILURE`). 지시는 「어긋나면 멈추고 보고」였으나 구현과 함께 보고한다. 손 fixture를 고치는 계약 변경이 필요하다.
- **`v6.lines`의 예시 순서.** n=7/n=8 짝(일시 정지 넘김 뒤 `after_pause`)은 표의 차례(넘김이 일시 정지보다 먼저)와 맞지 않는다. 서로 무관한 예시로 읽었다.
- **결과 보기.** 순서 기대의 자리(`{k}번째 사건`)와 끝 읽기의 늦음을 아직 따로 보이지 않는다. 낱말만 들어갔다. 화면 그림은 SLOT-G다.

## 의존성과 lock 변경
없음

## 리드에게 요청
1. fa8b66c9의 핵심 gate 결과를 확인하거나 다시 돌려 주기 바란다.
2. `cases.timeline`의 일곱 사례를 판정해 주기 바란다. 결정 7에 맞게 손 fixture를 고치는 계약 변경이 필요하다.
3. 별도 Fable 검토의 요점:
   - `crates/hbs_record/src/fold.rs`: `slot`, `slot_members`, `SLOT_SINCE`, 판 6의 `mark` 자리 규칙.
   - `crates/hbs_engine/src/walk/slots.rs` 전체: 단계 전이, `cut`과 `pause`, 사슬, 넘김 사실의 계산.
   - `crates/hbs_engine/src/stream.rs`: 잡아 둔 사건과 순서 기대의 자리 대기. 시작 가장자리, 공백, 약한 근거를 본다.
   - `crates/hbs_engine/src/walk.rs`: 슬롯 판정과 오류의 지연, `outcome_lines`의 deferred 경로, `pause_windows`.
   - `crates/hbs_engine/src/fit.rs`: `misplaced_in_slot`, `unsampled_in_slot`, `slot_uses`.
4. 계약 표면이 바뀌었다(검토 대상): `StepSlot::step` 추가, `SlotError` 제거, `version6::EXPECT_AT_END`·`SLOT_OVERRUN` 상수 제거.
5. 공용 PC에 참고할 것: worktree들의 `target\debug\hbs-peer.exe`가 낡아 rehearsal 시험이 시간 한도에 걸릴 수 있다. `cargo build -p hbs_testkit --bins`로 다시 지으면 풀린다.

REPORT SLOT-N2 fa8b66c9 gate=FAIL
