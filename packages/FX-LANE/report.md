# FX-LANE 보고
- rev: 16 | package: FX-LANE | status: done
- branch: pkg/FX-LANE | commit: 719c0931559305fd837643d7b5e8ed259facbe14 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일:

- **FR-UXA-14(카드 몫), FR-ALL-15, FR-GAP-20의 (1): 고침.** 원인이 같아서(카드에 창 레인이 없음) 한 번에 고쳤다.
  - 시험(`hbs_view_steps`): `steps::fx_lane::the_chosen_card_draws_its_windows_as_lanes_on_one_axis`, `steps::fx_lane::a_length_the_plan_does_not_know_builds_no_lane_and_loops_are_named`, `steps::fx_lane::the_lane_pane_builds_only_its_visible_rows`, `lanes::tests::the_lane_words_are_in_both_languages`.
  - 시험(`hbstudio`, 실제 계획): `fx_lane::a_written_step_with_two_windows_draws_two_lanes_on_one_axis`.
  - 시험(`hbs_ui`): `lane::tests`의 넷. 축의 규칙의 손 값, 그린 부분의 자리, 축척 이름을 본다.
  - 고치기 전 코드의 실패(변이): 카드에는 창마다 글 한 줄(`계획 · 상대 · … | D ━ T`)만 있었다. 그래서 `StepsFrame.lanes`가 없고, `lane-bar:steps-0`, `lane-lead:steps-0`, 칩 `text:200 ms ━ 1 s`가 그려지지 않는다. 레인마다 다른 축을 쓰면 둘째 레인의 시작(2067)과 끝(4333)이 어긋난다. 모르는 길이를 0으로 그리면 `LaneDrawn::Unknown` 대조가 실패한다.
- **FR-UXA-14(다이어그램 몫): 고침.**
  - 시험(`hbs_view_diagram`): `diagram::fx_lane::a_millisecond_window_and_a_ten_second_window_differ_by_the_axis_rule`, `diagram::fx_lane::every_known_length_of_a_document_stands_on_its_one_axis`, `drawing::tests::the_axis_words_name_the_scale_the_span_and_the_lead_in_both_languages`. 위 `hbstudio` 시험도 실제 계획의 다이어그램 자리를 본다.
  - 변이: 고치기 전에는 모든 표지가 고정 너비(`space * 16`)였다. 그래서 1 ms 창과 10 s 창의 자리(753과 10000)가 같아지고, `DiagramFrame.axis`가 없다.
- **FR-GAP-20의 (2): 고침.**
  - 시험: `steps::fx_lane::the_report_of_a_move_goes_to_each_line_whose_owner_changed`, `hbstudio`의 `fx_lane::the_report_of_a_move_takes_the_source_to_the_line`.
  - 기존 `steps::moves::leaving_a_loop_reports_reparented_comment_and_reindented_old_lines`는 가운데 대조를 바꿨다(설계 결정의 "알림의 수명").
  - 변이: 고치기 전에는 알림에서 그 줄로 가는 길(`text:4줄로 가기`)이 없었다. 또 옮긴 판의 분석이 오면 `finish`가 언제나 알림을 지웠다. 실제 앱에서는 분석이 곧 오므로 줄 번호조차 거의 보이지 않았다. 두 시험은 옮긴 판의 분석 뒤에도 알림과 단추가 남는지를 본다.
- **지시 목표 1의 「창 이전」: 이의(부분).** 계획 레인에는 「창 이전」을 쓰지 않았다.
  - 근거: `ux.md` 3절의 「창 이전」 행("실제 시간 창의 근거(장벽과 사건의 시각)가 있는 자리에만 쓴다(판정 83절의 3)"), 6절 표의 같은 제한, ADR 0032 R, `hbs_view_diagram.md` 2절. 지시의 판단 2(레인은 계획 위치이고 실행 중 위치나 측정과 섞지 않는다)와도 같은 방향이다.
  - 대신 계획에서 그 자리를 그린다. 시작 표식 앞의 세지 않는 부분은 점선이다. 동작을 보낸 때부터 응답까지(길이 모름)는 빗금 앞자리다.
  - 그 낱말을 계획 레인에 쓰려면 ux 3절의 제한을 바꾸는 계약 판단이 필요하다(리드에게 요청 1).
- **판단 1의 「알 수 없음」: `모름(이유)`로 보인다.** `ux.md` 3절의 고정 문구 `모름`이 정확히 "계획 투영이 길이나 반복 횟수를 알 수 없는 항목. 원인도 함께 보이며 0을 대신 쓰지 않는다"다. 같은 뜻에 다른 낱말을 쓰지 않는 규칙대로 창의 원문과 함께 `모름(슬롯 0)`을 보인다. 기존 행의 글(`plan_length_text_in`)과도 같다.
- **반복 회차.** 계획 레인은 둘러싼 반복을 계획의 글로 보인다(`반복 3 · 각 회차`, `반복 값 2개 · 각 회차`). 실행 중 회차(`37/1000`)는 실행 패널에 이미 있다(FX-UI2b, FR-GAP-20의 (3)).

## 수용 기준별 근거

1. **한 축의 두 레인.**
   - 예제는 둘이다: `hbs_view_steps` 시험의 `LANES`(손 투영)와 `hbstudio` 시험의 `tests/lanes.hbt`(실제 계획). 둘 다 `step Power`의 `main.on` 아래에 `within 3 s`와 `within 200 ms .. 1 s`가 있다.
   - 스냅샷 값: 축은 비례 축(끝 3 s, 가장 짧은 길이 200 ms)이고 앞자리가 있다. 첫 레인은 `LaneShape { origin: 1500, start: 0, end: 10000, lead: true }`, 둘째는 `{ 1500, 2067, 4333, false }`다.
   - 글: 칩 `기준 ━ 3 s`, `200 ms ━ 1 s`와 축의 글을 `text:` 선택자로 본다.
   - 그린 자리: 첫 레인의 앞자리 왼끝부터 막대 오른끝까지로 트랙을 잰다. 둘째 레인의 점선, 시작 표식, 막대가 같은 트랙의 0.15, 0.2067, 0.4333에 서는지 본다(±1.5 px).
2. **다이어그램의 1 ms와 10 s.** 비율이 10000으로 50을 넘어 로그 축이다. 1 ms 막대의 끝은 753(= ln 2 / ln 10001), 10 s는 10000이다. 축의 글 `계획 · 상대 · 로그 축 · 기준 ━ 10 s`가 그려진다. 표지의 글에 `길이 1 ms`, `길이 10 s`가 남는다. 비례 축의 경우(앞자리, 지연, 유지, `always`, 대기)도 손 값으로 본다.
3. **계획이 모르는 시간.**
   - `within $t`(for each의 이름)는 레인을 짓지 않는다: `LaneDrawn::Unknown { words: "기준 ━ 모름(슬롯 0)" }`.
   - 그 행에는 창의 원문(`main.off · within $t`)과 반복(`반복 값 2개 · 각 회차`)이 있고, `lane-bar`, `lane-start`, `lane-lead`, `lane-before`가 없다.
   - 다이어그램에서도 그 표지는 `shape: None`이고 글에 `모름(슬롯 1)`이 있다.
4. **「소속 바뀜」에서 그 줄로.**
   - 옮긴 판의 분석 뒤에도 `소속 바뀜: 4줄`과 [4줄로 가기]가 있다. 누르면 공유 선택이 옮긴 글의 4줄(주석)이 된다.
   - `hbstudio` 시험에서는 `보기: 원문` 뒤에 원문 뷰의 `followed_line`과 캐럿이 그 줄이다.
   - 되돌리면 알림과 단추가 끝난다.
5. **두 언어, 새 상태 낱말 없음.** 새 화면 라벨은 아래 표에 있다. 영어 글은 `lanes::tests`, `drawing::tests`, `lane::tests`가 본다. 상태 낱말은 기존 것(`계획`, `상대`, `모름`, `소속 바뀜`)만 쓴다.

공통 규칙 4절의 2: 계약 문서를 같은 커밋에서 고쳤다(아래). 4절의 4: 핵심 gate PASS.

새 화면 라벨(영어 / 한국어):

| 영어 | 한국어 | 자리 |
|---|---|---|
| Window lanes | 창 레인 | 단계 보기 레인 칸의 축의 글 머리 |
| Proportional axis / Logarithmic axis | 비례 축 / 로그 축 | 축의 글(단계, 다이어그램). 키트의 `Scale::label` |
| Anchor ━ {끝} | 기준 ━ {끝} | 축의 글 |
| Hatched: command to response, {Unknown (device action)} | 빗금: 지령부터 응답까지, {모름(장비 동작)} | 앞자리가 있는 축의 글 |
| {반복} · each round | {반복} · 각 회차 | 반복 안 레인의 반복 글 |
| Repeat {n} values | 반복 값 {n}개 | for each 안의 레인 |
| Go to line {n} | {n}줄로 가기 | 「소속 바뀜」 곁의 단추 |
| No window | 창 없음 | 레인 칸 목록의 빈 글. 칸은 레인이 있을 때만 보여서 실제로는 보이지 않는다 |

## 설계 결정과 이유

- **키트의 레인(`hbs_ui::lane`, 새 모듈).**
  - 축의 규칙은 `Axis`, 레인의 모양은 `LaneShape`, 그리기는 `lane_track`과 `length_chip`이다.
  - 자리는 `TRACK`(10000) 단위의 정수다. 스냅샷을 `Eq`로 견주고, 시험이 손 값으로 대조하게 하려고다.
  - render는 몫(자리 / `TRACK`)을 놓기만 한다.
  - 키트는 단위와 낱말을 모른다. 키트의 글은 축척 이름 둘뿐이다.
- **축의 규칙.**
  - 견주는 길이들의 가장 긴 것이 축의 끝이다.
  - 끝이 0이 아닌 가장 짧은 길이의 50배 이하면 비례 축이고, 넘으면 `ln(1 + 길이 / 가장 짧은 길이)`의 로그 축이다.
  - 로그 축은 0을 원점에 두고 길이의 차례를 지킨다. 그래서 구간의 겹침이 트랙에서도 같고, "두 창이 언제 겹치는가"를 읽는 목적에 맞다.
  - 50배는 비례 축에서 가장 짧은 구간이 트랙의 2% 이상이 되는 경계다.
  - 0이 아닌 길이가 없으면 끝도 0이다. 길이를 지어내지 않는다.
- **앞자리.**
  - 동작이나 `start` 아래의 지연 없는 창은 보낸 때 시작한다(설계 6.5: [보냄, 완료 + T]). 보낸 때부터 응답까지는 계획이 모른다.
  - 그래서 축에 비례하지 않는 앞자리(트랙의 0.15, 빗금)를 두고, 그런 레인은 거기서 시작한다. 0으로 접거나 기본 길이를 주지 않는다.
  - 빗금의 뜻은 축의 글이 말한다.
- **카드의 축.** 0은 각 레인의 기준이 끝난 때다. 같은 줄 아래의 창들은 기준이 같아서 자리를 그대로 견준다. 다른 줄 아래의 창들은 축척만 같다. 두 기준 사이의 시간은 계획이 모르기 때문이다. 이것을 계약에 적었다.
- **레인의 자리(고른 카드의 칸).**
  - 키트 트리의 행은 글만 그린다(`hbs_ui/src/tree.rs`는 범위 밖). 그래서 레인은 고른 카드(`StepsFrame.card`)의 레인 칸에 그린다. 칸은 트리 아래에 있는 가상 목록이고, 한 번에 다섯 행까지 보인다.
  - 레인은 카드와 같은 배경 준비(`Built::new`)에서 카드마다 한 번 만든다(`HashMap<카드 줄, Arc<CardLanes>>`).
  - 강조가 바뀔 때 찾기 하나로 칸에 준다(`sync_lanes`). render 안에서 하지 않는다.
  - 칩의 열은 너비가 고정(9rem)이다. 그래서 행마다 트랙이 같다.
  - 칸의 행을 고르면 그 창의 줄이 공유 선택이 된다.
- **다이어그램.**
  - 문서 타임라인의 알려진 길이를 모두 한 축에 놓는다: 대기, 창의 막대와 지연, 유지, 창 안의 `always`·`never`.
  - 창만이 아니라 대기와 유지도 놓은 까닭: 한 타임라인에서 일부만 비례하면 고정 너비의 표지가 길이처럼 읽힌다.
  - 길이를 모르는 표지는 길이를 그리지 않는다. 전에는 모르는 길이도 고정 너비의 막대였다.
  - 동작 눈금, 자원 레인(노드의 차례), 테스트 머리의 `watch`는 길이가 아니어서 그대로다.
  - 트랙은 12rem이고, 축의 글은 타임라인 위에 둔다. 축은 배경의 `Layout::build`에서, 날것 행을 넣기 전에 놓는다.
- **알림의 수명.**
  - 「소속 바뀜」 알림은 옮긴 판에 속한다(계약 7절의 문장). 옮긴 판의 분석이 와도 남기고, 다른 편집, 되돌리기, 다른 판의 분석, 문서 닫기로 끝낸다.
  - 전에는 옮긴 판의 분석이 바로 지워서 그 줄로 갈 틈이 없었다. `moves.rs`의 기존 시험이 그 옛 동작을 박아 두어서 그 대조를 바꿨다.
- **줄로 가기.** 단추는 `select_line`을 부른다. 이 뷰의 태그로 공유 선택을 내고, 원문 뷰가 그것을 따라 그 줄로 간다. 하위 보기를 원문으로 바꾸는 것은 조립(`hbstudio/src`, 범위 밖)의 몫이다(리드에게 요청 3).
- **공개 표면(더하기만).**
  - `hbs_view_steps`: `CardLanes`, `WindowLane`, `LaneDrawn`, 그리고 `StepsFrame`의 `lanes`, `lane_rows_built`, `reparented_at`.
  - `hbs_view_diagram`: `MarkRecord.shape`, 그리고 `DiagramFrame`의 `axis`, `axis_caption`.
  - 이 구조체들을 크레이트 밖에서 글자로 짓는 곳은 없다(찾아봤다).
- **같은 글은 한 함수에서.** `repeat` 횟수의 글은 행의 글과 레인의 반복 글이 같은 함수(`repeat_words`)를 쓴다. 창의 구간 글은 행의 글과 칩이 같은 함수(`window_span`)를 쓴다.
- **`mod fx_lane;`의 자리.** 지시대로 `mod stage6;` 바로 뒤에 두었다. 그러나 `cargo fmt`(rustfmt의 모듈 정렬)가 같은 덩어리 안에서 그 줄을 `mod fx_auth;` 뒤로 옮긴다. fmt 검사를 지나는 자리가 그곳이라 그대로 두었다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_ui, hbs_view_diagram, hbs_view_steps, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_workspace (docs/interfaces/hbs_ui.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 3 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1738 file(s) from 57 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 381 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 계약 문서를 고쳤다. 파일 끝에 절을 붙이지 않았다.
  - `docs/interfaces/hbs_view_steps.md`: 2절(새 프레임 필드와 공개 값), 3절의 3(반복 안의 레인), 새 3.1절(창 레인), 새 5.1절(소속 바뀐 줄로 가기), 6절 표의 C12와 C13, 7절(창 그림의 자리, 알림이 끝나는 때).
  - `docs/interfaces/hbs_view_diagram.md`: 1절(프레임의 축), 새 2.1절(축의 규칙).
  - `docs/interfaces/hbs_ui.md`: 표면 표의 `lane` 행, 새 "레인" 절("목록과 크기의 계약" 뒤).
- 바꾼 동작: 「소속 바뀜」과 「들여쓰기만 바뀜」 알림이 옮긴 판의 분석으로 끝나지 않는다(설계 결정의 "알림의 수명"). 계약 7절의 문장과 `moves.rs`의 대조를 함께 바꿨다.
- 남은 것: 「창 이전」(이의), 카드 행 안의 레인(트리가 범위 밖), 줄로 가기의 하위 보기 전환(조립이 범위 밖). 리드에게 요청 1~3이다.
- 설명서 `docs/manual/README.md`의 「지금 판의 한계」(5272행 근처: 카드마다의 시간 레인 그림과 반복 회차가 없다)는 범위 밖이라 고치지 않았다(요청 4).
- 소유자 확인 필요(눈으로 봐야 하는 것):
  - 단계 보기: 레인 칸의 배치(트리 아래, 다섯 행 높이), 빗금 앞자리와 점선, 막대의 굵기, 시작 표식, 칩 열(9rem)에서 `200 ms ━ 1 s · full` 같은 긴 칩의 잘림, 레인 글 열(45%)의 잘림.
  - 다이어그램: 타임라인의 트랙(12rem)과 그 위 축의 글, 표지 글과의 간격, 로그 축이 읽히는지.
  - 「소속 바뀜」 곁 [n줄로 가기] 단추의 자리와 줄바꿈.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **계획 레인의 「창 이전」.** `ux.md` 3절과 6절이 「창 이전」을 실제 시간 창의 근거가 있는 자리로 제한한다(판정 83절의 3, ADR 0032 R). 지시 목표의 "「창 이전」이 보인다"를 계획 레인에서 지키려면 그 제한을 바꾸는 계약 판단이 필요하다. 지금은 계획의 그 자리를 점선(세지 않는 부분)과 빗금(보낸 때부터 응답까지)으로만 보인다.
2. **카드 행 안의 레인.** 레인을 카드 행 안에 그리려면 키트 트리(`crates/hbs_ui/src/tree.rs`, 범위 밖)가 행마다 주인의 요소를 받는 길이 필요하다. 지금은 고른 카드의 레인 칸이다.
3. **줄로 가기의 하위 보기.** [n줄로 가기]는 공유 선택을 옮기고, 원문 뷰가 그것을 따른다. 단계 하위 보기에서 원문 하위 보기로 바로 바꾸려면 두 가지가 필요하다: 단계 뷰의 새 사건(줄로 가기 요청), 그리고 조립(`crates/hbstudio/src/assembly_tabs.rs`)이 그 사건을 받아 `try_show_document(id, NavTarget::Line(..), true)`를 부르는 것. 범위 밖이라 하지 않았다.
4. **문서 2차.** 설명서의 「지금 판의 한계」와 단계 보기·다이어그램의 흐름에 레인 칸, 축의 규칙, [n줄로 가기]를 적는다.

REPORT FX-LANE 719c0931559305fd837643d7b5e8ed259facbe14 gate=PASS
