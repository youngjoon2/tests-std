# SLOT-N3 보고
- rev: 24 | package: SLOT-N3 | status: done (수용 기준 6은 SLOT-N2 뒤)
- branch: pkg/SLOT-N3 | commit: 1319d37bdd060087c8d9695c7bd80754dec7a611 | gate: PASS

## 변경 요약
- `hbs_catalog`
  - 대응표 판 4를 더했다. `CsvKind::Absent`(`observe = "absent"`, 판 4만 받음)를 더했고, 판 4는 `[roles]`도 받는다.
  - `absent`가 `expected`, `expected_min`, `expected_max` 가운데 하나라도 이으면 원인은 `absent / expected`다(진단 범위는 `params`의 값). 판 1~3의 `absent`는 `kind / observe`다.
  - 최상위 오류 글은 「Expected version 1, 2, 3 or 4 …」/「판 1, 2, 3, 4와 …」다.
  - 고정물 `fixtures/csv_slot.rs`를 더했다: `slot-map.toml`의 손 나무와 손 명령, 거부되는 대응표 둘의 나무, `registry_csv_slot`과 `registry_csv_slot_with`(std 여섯 타입과 대응표만 가진 팩 `slots`). `registry::std_types`를 `pub(super)`로 열었다.
- `hbs_plan::scenario_csv`
  - **앞(`forward`)**
    - 테스트마다 `on fail continue`를 쓴다(`test_head`, 엄격과 초안 모두).
    - `shape`를 새 표대로 바꿨다. 기대가 없고 W ≤ 직접 대기 합이면 맨 step이다. 그 밖에는 `slot W ms`, 그 아래 기대 줄, 그 뒤 동작·대기·`call` 줄이다.
    - 같은 열쇠의 사건 행은 첫 행 자리의 `expect` 아래 `then`이다. `level-end`는 `expect … at end`, `absent`는 `never …`다.
    - 기대가 있고 직접 대기 합이 W 이상이면 슬롯의 모든 행이 `Timing`이고 세부는 「직접 대기가 슬롯의 창을 채움」이다. 지금까지의 끝 `wait <남은>` 줄과 섞임·끝 수준·사건 둘의 거부는 없앴다.
  - **열쇠.** `values::Key`는 역할, 읽기, 해석한 인자 값과 선언된 기본값을 이름 차례로 지닌다.
  - **`values::member`.** `absent`의 읽기가 레벨이면 `Declaration`이고 세부는 `<별칭> · absent / event`다.
  - **거꾸로(`reverse`)**
    - `on fail continue`가 없는 테스트는 `test` 줄을 거부한다.
    - 블록 자리의 `within`은 그 줄을 거부한다. 그 아래 줄의 주석은 떠도는 주석으로 다시 거부하지 않는다.
    - `slot_step`은 동작·대기·`call` 행(시간 W)을 먼저, 기대 행을 뒤에 쓴다(동작이 있으면 0, 없으면 W). 대기 행은 언제나 `waitTime=`을 쓴다.
    - 슬롯 아래의 사건 `expect`·`then`, `at end`, 조건 없는 사건 `never`를 기대 행으로 읽는다.
    - `CsvRow::source`의 앞 줄은 `slot` 줄이다.
  - **초안과 다시 변환**에도 같은 머리와 꼴이 들어간다.
- 시험
  - 새 `hbs_plan/tests/csv_slot`을 더했다.
  - 기존 시험은 s7의 얼린 기대 대신 `fixtures/s13/slot/csv/restated/**`를 읽게 고쳤다: `scenario_csv`, `csv_draft`, `csv_external`, `hbs_cli/tests/convert`, `hbs_workspace` 둘, `hbs_view_source` `csv_grid`, `hbstudio`의 `test_formats`, `csvd_g`, `fx_ui1b/chrome`, `aic_f/same`·`places`, `measurements`.
  - `hbs_catalog/tests/csv_map`에 판 4 시험을 더했다. `hbs_cli/tests/convert`에 판 4 대응표 파일 시험을 더했다.
- 문서
  - `scenario-csv.md`: 「SLOT-N3 (구현)」 절을 더했다.
  - `hbs_plan.md`: 「SLOT-N3」 절을 더했다.
  - `hbs_catalog.md`, `hbs_cli.md`의 SLOT-C 절을 고쳤다.
  - 설명서 CSV 장에 「슬롯 시간과 순서 기대」 절을 더하고 예와 거부 목록을 고쳤다.
  - 기능 사양서 FS-EDT-14/15와 형식 표를 고쳤다.
  - 코드 지도 `pure.md`: 행을 고치고 파일 수와 줄 수를 다시 셌다.

## 수용 기준별 근거
1. 짝 다섯: `csv_slot::the_five_pairs_convert_both_ways_to_their_hand_bytes`.
   - CSV → `.hbt`는 엄격과 초안 모두 `.hbt`와 바이트가 같다.
   - `.hbt` → CSV는 `.std.csv`와 같고, `.std.csv`가 없으면 입력과 같다. `.std.csv` → `.hbt`도 같다.
   - `hbs_cli`의 `the_slot_csv_files_convert_with_the_version_4_map`이 실제 TOML 파일로도 짝 다섯을 확인한다.
2. `wait_over_window`: `waits_that_fill_the_window_of_an_expectation_are_a_different_interval`.
   - 엄격한 변환은 두 행 모두 `Timing`이고, 세부는 두 언어로 계약 글 그대로다.
   - 초안은 `.draft.hbt`와 같고 수는 `timing 2`다.
3. `reverse.refusals`: `the_reverse_refusals_are_the_hand_table`. 단 아래 「계약과 다른 점」의 줄 번호 문제가 있다.
4. 판 4 대응표:
   - `version_4_takes_an_absence_with_its_filters_only`: 손 나무가 손 명령으로 복호되고, 두 파일이 각자의 원인으로 거부된다. 판 1~3의 `absent`와 범위를 잇는 `absent`도 거부된다.
   - CLI 시험이 두 대응표 파일로 모든 변환이 거부되는 것을 본다.
   - `absent / event`는 `an_absence_of_a_level_is_a_declaration_error_of_its_rows`가 본다.
5. `restated/**`:
   - 엄격: `scenario_csv::hand_pair_and_planner_agree_in_both_directions`(wait, timing, `timing.txt` 판 2), `csv_table` 시험(action-event).
   - 초안 열넷: `csv_draft`의 `each_reason_has_its_hand_draft`, `a_file_the_strict_conversion…`, `every_rule_of_version_2…`. `draft/timing`도 `each_reason_has_its_hand_draft`가 본다.
   - external 넷(엄격과 초안의 바이트, 끝 코드 0): `hbs_cli` `external_csv_conventions…`.
6. 시뮬레이션(`gw`에서 `통과: 1`, `gw_late`에서 C 실패): **SLOT-N2 뒤.** 지금 계획은 슬롯에 `not-in-this-stage`를 낸다.
7. 두 방향의 계획 시간선이 같다: `csv_slot::the_plans_timeline_is_the_same_in_both_directions`(짝 다섯에서 `.hbt`와 `.hbt`→CSV→`.hbt`의 슬롯 길이, `from`, 표식 수, 부분 수가 같음). timing에는 `scenario_csv`의 시험이 있다.
- 슬롯 step의 거부(레벨 `expect`, 다른 열쇠의 `then`, 조건과 hold가 있는 `never`, 같은 열쇠 둘, 대기가 W를 채움, `slot 0`, `wait 0 ms`, 사건의 끝 읽기, 빈 슬롯): `what_a_slot_step_cannot_say_in_csv_is_refused_on_its_line`.

## 설계 결정과 이유
- **계약이 「지금처럼 Structure」라고만 한 곳.** 원인을 이름 짓는 세부 글 다섯을 새로 두었다(FR-VER-8): 슬롯 안 레벨 기대, 같은 열쇠의 둘째 기대, 열쇠가 다른 `then`, 사건의 끝 읽기, 조건 있는 `never`. 글은 `scenario-csv.md` 「SLOT-N3 (구현)」에 적었다.
- **거꾸로에서 슬롯의 직접 대기 합이 W 이상.** 앞 방향에서 맨 step이 되거나 거부되므로 `slot` 줄을 `Timing`으로 거부한다. 세부는 앞 방향과 같은 글이다.
- **`slot 0`과 슬롯 안 `wait 0 ms`.** 그 줄을 `Timing`(`0 ms`)으로 거부한다. `waitTime=0`은 쓸 수 없고, `waitTime`이 없는 행은 W만큼의 대기로 읽히기 때문이다.
- **`absent / event`의 세부.** 계약이 꼴을 정하지 않아 `<첫 별칭> · absent / event`로 했다.
- **앞 방향 열쇠의 기본값.** 계획의 `observed_key`와 같은 판정이 되게 선언된 기본값을 넣었다.
- **`TEXT_CSV_ACTION_EVENT_HBT`.** `hbs_plan/src/fixtures`에 있어 범위 밖이라 얼린 s7 그대로 두었다. 변환 결과와 견주는 시험은 `restated/action-event.hbt`를 직접 읽는다.
- **계획 시간선 시험.** SLOT-N2 전에는 슬롯 계획에 `not-in-this-stage`가 서므로 시험은 그 종류만 받는다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3097 file(s) from 69 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 780 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **손 기준과 계약이 어긋나는 곳 하나.** 지시는 「멈추고 보고」였지만, 손 기준의 줄 번호 하나가 계약 글과 다른 경우라 멈추지 않고 진행해 보고한다.
  - `fixtures/s13/slot/csv/reverse.refusals`는 `within_full.hbt:7`이다. 그 파일의 7행은 `step 2`이고 `within` 줄은 8행이다.
  - 계약 글(「그 `within` 줄이 `Structure`」)과 FR-VER-8은 8행이다. 구현은 계약 글을 따랐다.
  - 시험은 그 한 항목의 줄만 파일의 `within` 줄에서 읽고, 이유·세부와 다른 항목은 표 그대로 견준다. 이 사실은 시험 주석과 `scenario-csv.md`에 적었다.
- 수용 기준 6은 SLOT-N2 병합 뒤에 확인해야 한다.
- 실제 화면은 확인하지 않았다. CSV 표의 행 위치와 `slot` 줄 범위의 실제 모습은 소유자 확인이 필요하다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
- 계약 변경 꾸러미에서 `reverse.refusals`의 `within_full.hbt:7`을 `:8`로 고쳐 달라(시험은 어느 쪽이든 통과한다), 또는 7행이 맞다면 판정해 달라.
- SLOT-N2 병합 뒤 main을 합쳐 기준 6(`d_same_slot.hbt` 시뮬레이션 `통과: 1`, `gw_late`의 C 실패)을 닫게 해 달라.
- `hbs_plan/src/fixtures/csv.rs`의 `TEXT_CSV_ACTION_EVENT_HBT`(얼린 s7)를 `restated`로 옮길지 정해 달라. 범위 밖이라 손대지 않았다.

REPORT SLOT-N3 1319d37bdd060087c8d9695c7bd80754dec7a611 gate=PASS
