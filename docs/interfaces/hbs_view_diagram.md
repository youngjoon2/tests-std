# 계획 다이어그램 계약 57

## 1. 입력과 공개 표면

테스트 문서의 하위 보기에서 같은 문서의 `DocumentAnalysis.projection`을 그린다. 투영 계약 25와 작업공간 계약 27 4부가 출처다. 조립은 `DiagramServices::new(documents, navigator, analysis)`, 문서 id, `UiAppearance` 엔티티, 포커스 순번, 창과 앱으로 `create_diagram(document, services, appearance, tab_index, window, cx)`를 호출한다. 이 함수는 실패 없이 `Entity<DiagramView>`를 준다. 뷰는 `Render`·`Focusable`이며 `document()`와 `services()`가 받은 문서와 실제 서비스 핸들을 준다.

`set_analysis(analysis, now, window, cx)`는 현재 문서의 입력을 받는다. `set_folded(line, folded, window, cx)`와 `select_line(line, window, cx)`는 원문 줄의 상자를 접고 선택한다. 제 선택은 `Navigator`가 발급한 이 인스턴스의 태그로 한 번 내고 동일 태그의 사건은 무시한다. 같은 문서에 대한 남의 선택이면 그 줄의 상자를 강조한다. 문서가 편집되어도 줄 id로 위치를 찾는다. 원문과 단계 카드는 같은 Navigator를 쓴다.

`set_plan_position(line, words, cx)`는 조립이 주는 계획 재생의 이 문서 안 자리다(꾸러미 FX-REPLAY, 판정 96 물결 3). 그 행은 공유 선택이 강조하는 행이다: 조립이 재생의 줄을 공유 선택으로 내는 것은 실행 중 위치를 드러낼 때와 같다. 뷰는 상태 줄 아래에 `words`를 상태 라벨로 보인다: `계획 · 줄 n`(Info), 낡은 재생은 `line` 없이 `계획 · 낡음`(Refresh, Hint 색조). `DiagramFrame.position`이 그 글을 뷰의 언어로 지닌다. 시험은 `hbstudio`의 `fx_replay`다.

`frame(&App)`는 마지막 화면의 `DiagramFrame`을 준다. 상태, 분석 키, 사슬과 타임라인, 접힘, 강조한 줄과 만든 행 수, 타임라인의 축과 그 글(2.1절)을 기록한다. 원문 위치는 `SourceMap`을 보존한다. 큰 목록은 Arc를 공유하며 render에서 투영을 만들거나 문서 크기에 비례하는 할당·정렬·IO를 하지 않는다. 1 ms를 넘는 준비는 배경 실행기로 보낸다. 첫 분석 전은 `찾는 중`, 입력이 어긋나면 `낡음`, DUT 층만 빠지면 쓸 수 있는 투영과 `DUT 프로필과 벤치: 쓸 수 없음(이유)` 층 줄, 투영이 없으면 단계 카드와 같은 `쓸 수 없음(투영 없음)`이다. 빈 사슬은 실제로 값이 있는 빈 투영의 결과다.

## 2. 계획과 기준점

계획의 곧은 사슬에서 `call`, `repeat`, `for each`는 접는 상자다. 반복 본문은 한 번만 담고 횟수와 원래 값은 보존한다. 횟수가 백만이어도 펴고 접어 만드는 행은 반복 횟수에 비례하지 않는다. 한 줄짜리 창도 창으로 남긴다. 자원 레인은 핸들과 그 stop의 원천, 또는 범위 끝 해제까지를 보존하여 겹치는 레인을 구별한다.

| 종류 | 대상 | 계획 타임라인 |
|---|---|---|
| ActionTick | 동작 | 눈금 |
| WaitGap | 대기 | 간격 |
| WindowBar | 창 | 막대 |
| Delay | 창의 시작 지연 | 같은 창에 시작 지연 표시 |
| AlwaysBand | always | 띠 |
| NeverHatch | never | 빗금 |
| HoldMark | for | 유지 표식 |
| ResourceLane | start부터 stop까지의 자원 | 레인 |
| SlotBar | 슬롯(꾸러미 SLOT-G) | 명목 막대. 격자로 이은 슬롯에는 잇는 표식 |

표지의 길이는 투영의 `Length`다. 미지 길이는 그 이유와 함께 두고 0으로 채우지 않는다. 판정 51에 따라 `PlanInterval`은 모든 계획 구간에 위치 `계획`과 시계 이름 `상대`를 붙인다. `상대`는 주어진 기준점에서 잰 계획 길이이며 실행하면 그 실행의 시계(시뮬레이션은 가상, 벤치는 엔진)로 잰다. 화면에는 `계획 · 상대 · 기준 <기준점> · 길이 <길이>`로 보인다. 두 보기의 공통 단위로 길이를 쓰고 대기의 기준은 앞 줄 끝, 창·창 지연의 기준은 투영의 `WindowAnchor`다. 동작 아래 창은 동작 지령을 기준으로 하되 끝과 지연을 응답에서 잰다(설계 6.5절의 [s, d + T]). call 아래 창은 호출 끝, 블록 창은 창 줄에 도달한 때를 쓴다. 유지 길이는 조건이 성립한 때부터다. 각 표지의 원문 줄이 어떤 단계·창·조건인지 가리킨다.

표지의 글은 `hbs_plan::words`의 낱말이고 그 덩이째 그린다(꾸러미 FU3-PLAN). 창 막대의 `PlanInterval`은 창의 시작 지연(`delay`)과 `full`도 지니고, 그 글은 단계 보기 상세와 같은 `hbs_plan::words::window`다: 동작 아래 창은 `창 · 계획 · 상대 · 기준 동작 지령 · 응답 뒤 3 s까지 · 지령부터 응답까지, 모름(장비 동작)`, 지연이 있으면 `… · 응답 뒤 200 ms부터 1 s까지 · …`, 시작 지연 표지는 `창 시작 지연 · … · 응답 뒤 200 ms까지 · …`다(`ux.md` 3절 「계획 구간의 기준」). 다른 `PlanInterval`의 `delay`는 `None`, `full`은 `false`다. Selected는 표지마다 그 덩이를 두 언어 모두 줄바꿈 단위로 그리고(`3 s`, `모름(장비 동작)`은 한 덩이), 머리 띠는 축의 덩이를 본문 단계로, 빗금의 덩이를 그 뒤에 흐린 보조 단계로 그린다. 뷰는 그린 글을 다시 나누지 않는다. 칸보다 넓은 덩이는 말줄임표로 끝나고, 그 줄의 온전한 글(상태와 이유도 온전히)이 툴팁에 있다: Selected의 표지마다 그 표지의 글, 머리 띠는 축의 글(`axis_caption`)이다(판정 J87, 꾸러미 FU3-FIX-B). 시험: `tests/diagram`의 `selected_marks_and_the_legend_draw_the_plan_s_window_words`, `the_selected_words_and_the_head_keep_their_whole_line_in_a_tooltip`, `src/drawing.rs`의 축의 글.

사람의 줄(`ask`, `operator`, 꾸러미 FX-ASK2)은 사람의 답을 기다리는 대기라 `WaitGap` 표지 하나이고, 기준은 앞 줄 끝, 길이는 `모름(사람의 답)` / `Unknown (person's answer)`이다. 길이를 모르므로 축에 서지 않고 축을 정하지도 않는다. 새 표지 종류는 없다(ux 6절의 표 그대로). 그 앞에는 사슬 행이 `이 버전이 모르는 값 Ask`였다. 시험: `tests/diagram/fx_ask2.rs`.

3단계 다이어그램에는 정적 계획만 있다(ADR 0032 R). 실행 중 위치·측정·기록을 겹치는 그리기와 장벽 이전에 도착한 사건의 `창 이전`은 5단계 기록 걷기의 몫이다. 실행 기록의 시각을 계획 상대 길이로 바꾸지 않는다. 설계 6.10절과 10장, 16장 UC-3.5, EDT-5·EDT-10, UX 2.1·3·6절, 참고서 13.6·19·25절이 근거다.

### 2.1 축의 규칙 (꾸러미 FX-LANE, FR-UXA-14)

- 문서 타임라인의 알려진 길이는 키트의 축 하나에 놓인다(`hbs_ui.md`의 레인 절): 대기의 간격, 창의 막대와 시작 지연, 유지 표식, 창 안 `always`·`never`(그 창의 구간 위). 축의 끝은 그 길이들 가운데 가장 긴 것이다. 그것이 0이 아닌 가장 짧은 길이의 50배 이하면 비례 축, 넘으면 로그 축(`ln(1 + 길이 / 가장 짧은 길이)`)이다. 그래서 1 ms 창과 10 s 창은 트랙의 0.0753과 1이다(비례 축이면 1 ms는 트랙의 0.0001이라 보이지 않는다). 로그 축도 길이의 차례를 지키므로 구간의 겹침은 그대로 보인다.
- 동작이나 `start` 아래의 지연 없는 창은 보낸 때 시작한다(설계 6.5절). 그런 창이 있으면 축에 앞자리(트랙의 0.15, 빗금)가 있고, 그 창의 막대는 앞자리에서 시작한다. 앞자리는 길이를 모르는 동작 시간이라 비례하지 않는다.
- 길이를 모르는 표지(이름이 주는 시간)는 길이를 그리지 않는다. 그 글에 `모름(이유)`가 있다. 동작 눈금, 자원 레인(노드의 차례), 테스트 머리의 `watch`(테스트 전체)는 축의 길이가 아니다.
- 트랙의 너비는 행마다 같다(12rem). 길이 글은 늘 함께 보인다: 각 표지의 글이 `계획 · 상대 · 기준 … · 길이 …`다.
- `DiagramFrame.axis`가 축이고 `axis_caption`이 그 글이다(`계획 · 상대 · 로그 축 · 기준 ━ 10 s`, 앞자리가 있으면 ` · 빗금: 지령부터 응답까지, 모름(장비 동작)`, 영어 ` · Hatched: Command to response, Unknown (device action)`). 글은 타임라인 위에 보인다. `MarkRecord.shape`가 표지의 자리다. 축과 자리는 배경의 배치(`Layout`)에서 만들고 render는 놓기만 한다.
- 새 화면 라벨: `비례 축` / `Proportional axis`, `로그 축` / `Logarithmic axis`, `빗금: 지령부터 응답까지, 모름(장비 동작)` / `Hatched: Command to response, Unknown (device action)`(`hbs_plan::words::hatched`. 꾸러미 FU3-PLAN이 이유를 붙이고 영어의 첫 글자를 창의 글과 맞췄다). 새 상태 낱말은 없다.
- 시험: `tests/diagram/fx_lane.rs`, `src/drawing.rs`의 축의 글, `hbstudio`의 `tests/fx_lane`.

## 3. 구현과 시험

배경에서 투영 순서로 사슬과 표지를 만들고 펼친 상자의 본문을 한 번만 넣는다. 사슬과 타임라인이 함께 있는 고정 높이 가상 목록은 보이는 행을 만든다. 각 레인에 해당 시작과 닫는 줄 또는 해제되는 범위 끝의 사슬 위치를 대응시킨다. 키트 테마 토큰과 실제 캔버스로 표지를 그린다.

- `tests/surface`는 실제 서비스·문서를 보존하는지, 각 표지가 UX 6절의 손 사본과 원문 행에 맞는지, 각 기준점이 `계획`과 `상대`(영어 `Plan`, `Relative`)를 쓰는지 확인한다. V-5는 창 없는 gpui 창에서 캔버스가 양의 가로·세로 영역을 실제로 paint하는지 확인한다.
- `tests/diagram`은 실제 프로젝트에서 연 문서에 작업공간 손 투영을 주고 동작 눈금, 단일 창, 지연이 있는 창, 유지 표식, always·never와 기준점을 대조한다. for each와 call을 차례로 펴면 그룹 본문이 한 번 나타나고 호출 끝이 창의 기준점이 된다. 슬롯 길이는 모름으로 남는다.
- 백만 회 반복과 겹치는 자원 둘은 반복 본문의 행 수와 두 stop 위치를 확인한다. 다른 뷰에서 가리킨 줄은 접힌 상자를 열고 강조한다. 같은 다이어그램에서 선택한 줄에 대해서만 그 뷰 태그의 사건이 한 번 온다.
- [출발점] 상자의 표시, 글의 배치, 간격·색·선 굵기, 강조와 접힘의 모양은 소유자 화면 확인표 2차의 다이어그램에서 본다.

새 배경 준비 중에는 키와 행을 함께 걷고 찾는 중을 보인다. 분석과 원문의 판이 다르면 낡음이다. 노드가 없는 미해결 동작과 DUT 값 참조는 원문 차례에 풀리지 않음과 원래 범위를 가지며 실행 단계 참조나 시간이 없다. 계획에서 빠진 테스트는 `계획 · 건너뜀(해당 없음)`, `계획 · 건너뜀(필요한 기능 없음)`으로 보인다. 사슬의 label·detail·아이콘과 실제 그린 행, 표지의 label과 레인 시작·끝 인덱스는 frame에서 같은 값을 읽는다.

## 4. 화면 언어 (S7-LANG3, ACC-7.5)

- `TIMELINE: [(MarkKind, &str, &str); 9]`은 표지마다 대상의 영어와 한국어다. 한국어는 UX 6절 표의 대상 열이고 영어는 Action, Wait, Window, `always`, `never`, `for`, Resource from start to stop, Slot이다(엔진 키워드는 두 언어에서 같다. `SlotBar`는 꾸러미 SLOT-G가 더했다). 표현 열(눈금, 간격, …)은 그리는 모양의 근거이고 화면 글이 아니라서 시험의 손 사본으로 옮겼다.
- `PlanInterval::position(UiLanguage)`은 선언된 짝 `계획`(Plan), `clock(UiLanguage)`은 `상대`(Relative), `PlanAnchor::text(UiLanguage)`는 기준점의 선언된 짝이다. 그 값은 `hbs_plan::words`의 `POSITION`, `RELATIVE`다(꾸러미 FU3-KIT K1). 이 크레이트가 `hbs_workspace`에서 다시 내보내던 `PLAN_POSITION`, `PLAN_CLOCK`은 지웠다(그 값이 `hbs_workspace`에서 지워졌다). 자원 레인의 머리 `계획 · 상대 · 기준 동작 지령 (start) · 슬롯 n`도 `hbs_plan::words::anchored`로 짓는다.
- 타임라인 행의 글은 키트의 그린 글(`hbs_ui::painted_text`)로 그린다. 언어를 바꾸면 투영을 다시 놓아 그 언어로 그린다. 시험: `hbstudio`의 `lang::panels::the_diagram_timeline_is_drawn_in_the_window_language`.
- `DiagramError`의 한국어 `Display`를 지웠다.

## 사슬과 계획 표지 (UIX-B)

한 가상 행에 사슬과 그 노드의 계획 표지를 함께 그린다. 접기와 스크롤은 같은 행 목록에 적용한다. 축 머리는 목록 위에 두고, 선택한 행의 표지별 기준과 길이는 아래 Selected에 나타낸다. 범례의 말은 기존 표지 종류에서 온다.

조건 대기의 알려진 시간 한계는 같은 상대 축에 점선으로 표시한다. 완료 시각은 계속 미정이다. 축 머리의 빗금은 지령부터 응답까지 제어할 수 없는 구간이고 Selected와 범례에서 각 표식과 근거를 확인한다.

사슬에서 ←는 열린 상자를 접거나 부모로 가고, →는 닫힌 상자를 펴거나 첫 자식으로 간다. Enter·Space 한 번이 접힘을 한 번 바꾼다. 짧은 행에서 길이는 모름(이유)으로 표시하고 전체 근거는 Selected에서 읽는다. 범례에는 일곱 가지 모양을 보인다. 동작, 창, 지령부터 응답까지, 창 안, 조건 유지, 대기 상한, 모르는 길이다(꾸러미 SLOT-G 뒤에는 창 안 다음에 `슬롯 (명목)`이 더해 여덟이다). 빗금의 이름은 창의 글과 같은 `지령부터 응답까지, 모름(장비 동작)` / `Command to response, Unknown (device action)`이다(`hbs_plan::words::command_to_response`, 꾸러미 FU3-PLAN). 창 안 표지는 창 막대의 색을 옅게 쓴다(견본 6판 `.mk.inwin`). 대기 상한은 경고색 점선 네모, 모르는 길이는 흐린 점선 네모다. 범례 그림은 축의 길이 계산에 참여하지 않는다. 선택한 사슬의 `line_label`은 현재 문서에서 해석할 수 있는 물리 줄만 담는다. Selected 머리 오른쪽에 이 번호를 보이고, 다른 파일의 줄은 근거가 있는 파일·바이트 범위를 유지한다.

## 소유자 리뷰 회차의 사슬

해석이 낸 setup과 teardown 줄 아래에 그 구역의 사건을 둔다. 상대 시간 축에는 알려진 범위 안의 초 눈금을 두고, 사슬에는 코드 글꼴과 줄 위치를 쓴다.

사슬은 실제 setup·teardown과 줄 위치를 포함한다. 알려진 시간에는 초 눈금과 격자선을 그리며, 긴 시간축의 눈금 수에는 상한이 있다. 고른 표지의 원문·모름의 이유는 상세에서 확인한다.

조건 대기는 사슬에 원래 줄 번호를 유지한다. 시간 상한이 선언되면 `Wait up to`와 상한을 짧은 이름표에 표시하며 전체 계획 구간은 툴팁에 있다. 접기와 펼치기는 각각 독립된 아이콘 단추다.

사슬은 현재 파일의 분석 토큰에 맞춰 내용 글꼴로 구문을 칠한다. 사슬의 가상 행 높이는 UI 14에서 25 DIP이고 UI 확대 비율을 따른다. 내용 글꼴 크기와 구분선 1 DIP를 합한 값이 더 크면 그 높이를 쓴다. 실제 시작과 끝이 알려진 창 안의 let 및 유지 시간이 없는 expect에는 창 안을 뜻하는 관측 띠를 표시한다. 창 앞 구간과 축의 원점 앞에는 공통 빗금을 그린다. 상대 위치는 영어로 line, 한국어로 25줄처럼 표시한다.

사슬의 고른 행에는 선택 바탕과 1 DIP 테가 있다. 정보 영역의 폭이 좁으면 Selected 다음 줄에 범례를 놓는다. 축 설명의 모름 상태와 괄호 안 이유는 함께 줄바꿈한다.

사슬과 정보 구역에는 각자의 세로 막대가 있다. 좁은 폭에서는 정보 구역을 내려 일곱 번째 범례까지 볼 수 있다. 띠의 축 설명과 빗금의 글은 계획 배치를 만들 때 `hbs_plan::words`의 덩이로 받는다. 글을 쉼표나 ` · `로 나누어 정하지 않는다(꾸러미 FU3-PLAN).

## 꾸러미 BB3-FIX-UI: 계획의 낱말 (BB3-UI F6)

- 머리의 칸 `계획` / `Plan`은 `hbs_plan::words::POSITION`이고, 슬롯이 주는 `repeat`의 횟수는 `반복 횟수 모름(슬롯 n)` / `Repeat count Unknown (slot n)`이다(`hbs_plan::words::slot_unknown`, 고정 낱말 `Unknown`의 대문자). 뷰가 이 낱말을 따로 짓지 않는다. 앞에는 영어에서 `Repeat count unknown (slot n)`이었다. 시험: `tests/diagram/mod.rs`의 `a_slot_count_says_its_unknown_in_the_plan_s_words`.

## SLOT-N1 · 슬롯의 투영을 받는 데까지 (판정 J177, ADR 0067)

`MarkMode`의 새 두 갈래(`Ordered { ordinal }`, `EndRead`)는 창 안의 표식(`MarkKind::InsideWindow`)으로 그린다. 창 밖에 서는 슬롯의 표식과 슬롯의 명목 막대는 그리지 않았다(아래 「SLOT-G」, 뒤에 바뀜).

## SLOT-G · 슬롯의 명목 막대 (ADR 0067, 설계 6.10 「다이어그램」)

- **사슬.** `ProjectedKind::Step`의 `slot`이 있으면 `slot` 줄이 step의 첫 자식 행이다. 그 행의 `step`은 step의 `StepRef`에 `slot` 줄의 번호를 단 것이다(기록의 `slot` 줄이 가리키는 줄). 슬롯 아래 줄들은 그 행의 자식이다.
- **명목 막대.** `slot` 줄의 표지는 `MarkKind::SlotBar` 하나다. `interval`은 기준 `PlanAnchor::SlotStart`(`슬롯 시작`)와 길이 W이고, 길이를 알면 [0, W]가 축 하나에 선다(창, 대기와 같은 축. 축의 규칙은 2.1절 그대로다). 글은 `슬롯 · 명목 · 계획 · 상대 · 기준 슬롯 시작 · 길이 10 ms`이고 격자로 이은 슬롯은 ` · 격자`가 붙는다(영어 `Slot · Nominal · Plan · Relative · Anchor Slot start · Length 10 ms · Grid`). 그림은 테두리만 있는 막대이고 격자면 막대 앞에 잇는 표식(굵은 세로 획)이 있다. 길이를 모르면 막대가 없고 글이 `길이 모름(이유)`다.
- **슬롯 아래 줄.** 판정 줄은 슬롯의 [0, W] 위의 창 안 표식(`InsideWindow`)이다. 순서 기대의 줄은 `MarkRecord::slot`이 `SlotMark::Ordered(k)`이고 글이 `창 안 · k번째 사건`, 행의 짧은 글이 `k번째 사건`이다(창 안 순서 기대도 같다). 끝 읽기는 `SlotMark::EndRead`이고 막대의 끝 W에 선 표식([W, W])이며 글이 `끝 읽기`다. 막대는 `SlotMark::Nominal { grid }`다. 다른 표지의 `slot`은 `None`이다.
- **범례.** 일곱 모양 뒤에 `슬롯 (명목)` / `Slot (Nominal)`의 견본이 더해졌다(여덟).
- **실측과 넘김.** 이 보기는 정적 계획만 그린다(2절, ADR 0032 R). 실측(기록의 `slot` 줄: 도착, 줄이 끝난 순간, 유지가 풀린 순간)과 「슬롯 시간 넘김」은 결과 보기와 실행 패널이 보인다(`hbs_view_results.md`, `hbs_view_run.md`의 「SLOT-G」). 명목은 계산한 값이라 기록 위에 겹치지 않는다.
- 시험: `tests/diagram/slot_g.rs`(격자 슬롯의 막대, 순서 기대와 끝 읽기의 자리, 창과 같은 축, 모르는 길이), `src/drawing.rs`의 `the_slot_marks_words_are_ux_3_s_in_both_languages`, `tests/surface/tables.rs`(ux 6절 표의 `슬롯` 행, 기준 `슬롯 시작`).

## 꾸러미 UXR-VIS: 치수

- 간격과 높이는 키트의 이름 붙은 단계이고(`hbs_ui.md`의 「꾸러미 UXR-VIS」), 크레이트의 단위 시험 `dimension_literals`가 리터럴이 없음을 본다. 남은 치수는 이름 붙은 상수(폭, 목록·대화상자 높이, 표지의 모양)이고 그 시험의 예외 목록에 이유와 함께 있다.
- 사슬 열은 큰 면이라 내용 크기 그대로이고 행은 그 한 줄이 들 만큼 자란다. 정보 구역은 구역 바깥 틈에서 시작해 글이 시작선에 선다. 깊이마다 `tree_indent`.
