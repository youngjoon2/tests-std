# SLOT-G 보고
- rev: 24 | package: SLOT-G | status: done
- branch: pkg/SLOT-G | commit: fa5405d1a00153ee0e1e7f533585343dbdbd5e00 | gate: PASS

## 변경 요약
1. **작성 목록·완성.** `slot`·`then`은 SLOT-N1이 이미 냈다. 작성 목록과 완성 모두 시험이 있다(`hbs_workspace` `tests/derived/slot_n1.rs`, `hbs_plan` `tests/slot_plan`).
   - 끝 읽기는 빠져 있었다. 작성 목록에 레벨 읽기마다 `expect <역할>.<읽기> · at end` 행을 더했다(`hbs_workspace/src/form/author.rs`).
   - 이 행은 `slot` 줄 바로 아래에서만 켜진다(`under_slot`). 키워드가 `expect`라서 삽입 규칙만으로는 창 안에서도 받기 때문이다.
2. **단계 보기**(`hbs_view_steps`).
   - `slot` 줄을 step 카드의 첫 행으로 둔다. SLOT-N1 때는 행이 없었다.
   - 그 행의 계획 낱말: `명목 · 계획 · 상대 · 기준 슬롯 시작 · 길이 10 ms · 첫 슬롯`. 격자로 이은 슬롯은 `격자 · 첫 슬롯 시작 뒤 10 ms`다.
   - 순서 기대 줄은 `then · 2번째 사건`, 끝 읽기는 `expect at end · 끝 읽기`다.
   - 카드와 고른 카드 머리에 길이 칩을 단다: `명목 · 10 ms`, 격자면 `격자 · 명목 · 20 ms`.
   - `CardLanes::slot: Option<SlotLane>`를 더했다. 명목 구간 [0, W]를 창 레인과 같은 축에 그리고, 격자의 잇는 표식과 끝 읽기 표식을 둔다. 길이를 모르면 `명목 · 모름(이유)`다.
3. **다이어그램**(`hbs_view_diagram`).
   - `slot` 줄 행에 명목 막대(`MarkKind::SlotBar`, 기준 `PlanAnchor::SlotStart`)를 그리고, 격자면 잇는 표식을 둔다.
   - `MarkRecord::slot: Option<SlotMark>`를 더했다. 순서 기대는 `창 안 · k번째 사건`, 끝 읽기는 막대 끝의 [W, W] 표식이다.
   - 범례에 `슬롯 (명목)`, `TIMELINE`에 9번째 항목을 더했다. `ux.md` 6절 표에도 `슬롯` 행을 더했다.
4. **결과 보기**(`hbs_view_results`).
   - 넘긴 슬롯이 있는 테스트 행은 판정·아이콘은 그대로 두고 끝에 ` · 슬롯 시간 넘김`을 단다.
   - 그 아래에 넘김마다 경고 행을 둔다: `<제목> · 슬롯 시간 넘김 · 2 ms · 줄이 늦음`. 세부는 `slot` 줄 자리다.
   - 파일 범위의 넘김(`FileResult::slot_overruns`)도 같은 꼴의 행이다.
   - 판정 줄 근거에 `2번째 사건`과 `끝 읽기 · E 뒤 2 ms에 요청`을 보인다.
5. **실행 패널**(`hbs_view_run` `end_facts`).
   - 넘김마다 행을 둔다: `슬롯 시간 넘김 · 2 ms · 줄이 늦음 · <파일> · 4줄 · <제목 | 파일 범위>`. `hbs run`의 줄 2f와 같은 사실이다.
   - 판정의 수는 그대로다. 판정 줄 없는 슬롯의 넘김도 보인다.
6. **공용 낱말**(`hbs_runs::words`): `slot_overrun_text_in`, `event_ordinal_text_in`, `end_read_late_text_in`. 손 fixture `hbs_runs::fixtures::slot_overran_results`를 더했다.
7. **SLOT-N3 기준 6.** SLOT-N2의 `hbs_cli` `tests/slot_run`이 이미 이 기준을 본다(`d_same_slot.hbt`, `gw`에서 `[시뮬레이션 실행] 통과: 1`, `gw_late`에서 BUS_C 줄 fail). 프로세스 시험이고 종료를 기다린다. 기준 6을 닫는다는 문장을 그 시험의 설명에 적었다.
8. **계약 fixture(J188).**
   - `reverse.refusals`의 `within_full.hbt:7`을 `:8`로 고치고 시험의 우회를 없앴다. 표를 적힌 그대로 견준다.
   - `csv_slot`의 낡은 `not-in-this-stage` 허용도 지웠다.
   - `TEXT_CSV_ACTION_EVENT_HBT`는 `restated/action-event.hbt`로 옮겼다. 그 파일을 직접 읽던 세 시험(`scenario_csv`, `csv_draft`, `hbs_view_source` csv_grid)은 이 상수를 쓴다.

## 수용 기준별 근거
1. `hbs_workspace` `tests/derived/slot_g.rs`의 `the_authoring_list_offers_an_end_read_under_a_slot_only`. `slot`·`then`은 SLOT-N1의 시험이 본다.
2. 단계 보기:
   - `tests/steps/slot_g.rs`: 칩, 레인, 축, 격자·끝 읽기 표식, 행 낱말 두 언어.
   - `src/lanes.rs`의 `a_slot_is_its_nominal_span_on_the_cards_axis`.
   다이어그램:
   - `tests/diagram/slot_g.rs`: 막대, 격자, 자리, 끝 읽기, 공유 축, 모르는 길이.
   - `src/drawing.rs`의 `the_slot_marks_words_are_ux_3_s_in_both_languages`.
   - `tests/surface/tables.rs`: ux 6절 행, 기준 `슬롯 시작`.
3. 결과·실행 패널:
   - `hbs_view_results` `tests/results/slot_g.rs`의 테스트 둘.
   - `hbs_view_run` `tests/run/slot_g.rs`.
   - `hbs_runs` `tests/results/words.rs`의 `the_slot_words_are_ux_3_s`: 원인 넷, 단위, 두 언어.
4. `hbs_cli` `tests/slot_run`. gate의 시험 단계에서 돌았다(바로 앞에 `build --workspace --bins`로 실행 파일을 지었다).
5. `hbs_plan` `tests/csv_slot`의 `the_reverse_refusals_are_the_hand_table`.

문서:
- 계약: `hbs_view_steps`·`hbs_view_diagram`·`hbs_view_results`·`hbs_view_run`·`hbs_runs`·`hbs_workspace` 계약 문서의 「SLOT-G」 절, `scenario-csv.md`.
- `ux.md`(3절 요구 문장, 6절 표와 단락), `functional-spec.md` 4.8, `manual/README.md` 슬롯 절, `code-map/app.md`.

## 설계 결정과 이유
- **명목과 실측을 다른 화면에 둔다.**
  - 단계 보기와 다이어그램은 투영만 받는다(ADR 0032 R: 3단계 다이어그램에는 정적 계획만). 그래서 명목 구간만 그리고 `명목`이라 적는다.
  - 실측(기록의 `slot` 줄)과 「슬롯 시간 넘김 · 양 · 늦은 것」은 결과 보기와 실행 패널이 보인다.
  - 계획 보기에 기록을 겹치는 것은 5단계 기록 걷기의 일이라 하지 않았다(정직성 4).
- **동작 눈금의 슬롯 안 자리는 그리지 않는다.** 동작 길이를 계획이 모르므로 자리를 지어내게 된다. 동작은 역할 행과 Rows에 있다.
- **넘김 행은 경고 행이다.** 원인 행이 아니라서 실패만 보기에는 남지 않는다. 다른 테스트 표지(준비 실패 같은 것)와 같다.
- **양의 단위.** 화면은 FR-UXB-26의 꼴(`1.5 ms`)로 쓴다. `hbs run` 줄 2f(`1500 us`)와 같은 값이다.
- **완성.** 완성(`hbs_plan::complete`)은 줄 끝 낱말(`for`, `timeout`)을 내지 않으므로 `at end`도 더하지 않았다. 범위도 `hbs_plan/src` 밖이다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3632 file(s) from 91 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 851 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **brief 2의 넘김 표시.** brief 2는 카드·다이어그램·단계 보기에 「슬롯 시간 넘김」을 붙이라고 했다. 이 표시는 결과 보기와 실행 패널에만 있다(위 결정). 계획 보기에도 원하면 기록을 겹치는 그리기가 필요하다: 리드 판단 필요.
- **영어의 겹침.** 영어 근거 행은 기록 줄 `Event 13`으로 시작한다. 순서 기대의 자리 `Event 2`와 낱말이 같다. 둘 다 고정 낱말이라 그대로 두었다: 소유자 확인 필요.
- **소유자 확인 필요(눈으로 볼 것).**
  - 슬롯 레인의 배치, 막대(테두리), 격자·끝 읽기 표식의 모양.
  - 카드 칩의 자리.
  - 다이어그램 막대와 범례 견본.
  - 결과 행과 실행 패널 행의 꼴.

## 의존성과 lock 변경
없음

## 리드에게 요청
- 위 「brief 2의 넘김 표시」(계획 보기에 기록을 겹칠지)를 판단해 달라.
- 완성에 줄 끝 낱말(`at end`)을 더할지 판단해 달라. 하면 `hbs_plan/src`가 범위에 들어가야 한다.

REPORT SLOT-G fa5405d1a00153ee0e1e7f533585343dbdbd5e00 gate=PASS
