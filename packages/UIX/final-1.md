# 마지막 고침의 확인 가운데 보기와 대화
- 본 그림: 53장
  - 앱 44장: 장면 8개 × 4장(uc04-csv-table, uc04-csv-refused, uc05-steps, uc05-diagram, uc11-conversation, uc11-review, uc12-packs, uc04-source)에 확대·축소 12장을 더했다. 확대·축소는 앞 일곱 장면의 영어 One Dark +4 7장, uc04-source의 영어·한국어 +4·−2 4장, F19 확인용 uc04-problems +4 1장이다.
  - 견본 9장: full-m-csv, -csvno, -steps, -steps-light, -diagram, -conversation, -review, -packs, -source.
- 코드: g1 `474e40c9`를 fix-5 앞 `2b559804`와 견줘 읽었다(`hbs_view_source`, `hbs_view_steps`, `hbs_view_diagram`, `hbs_view_packs`, `hbs_view_conversation`, `hbs_ui::label_text`·`tooltip`·`metrics`).
- 앞 상태는 `compare-C4.md`의 글과 앞 회차에 잘라 둔 `C4crops\`로 봤다. 이번에 잘라 낸 그림은 `F1crops\`에 있다.
- 상태별: 고쳐짐 7 · 일부 2 · 그대로 0 · 나빠짐 0. 새 주요 3(그 가운데 하나는 fix-5 전부터 있던 것이다).

## F 번호마다
| F | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| F1 | 일부 | 고쳐진 것: `Params` 머리와 값(`waitTime=3`, `text=pulse`)이 보이고, 표 아래(y 362)에 가로 막대가 있다. `.hbt` 열은 첫 화면에서 오른쪽 밖에 있고 스크롤로 닿는다(그림 없음, 시험). 남은 것: Params 열이 최소 폭에 묶여 값이 `text=;count=0;flag=fa…`로 말줄임된다. 기본 크기에서는 온전하다. 코드는 `test_format.rs`의 `with_min_width_rem(55.5)`이고, 고정 열 합이 42.5 rem이라 Params는 13 rem(234 px)이다. 견본은 칸이 `nowrap`이고 표가 스크롤되어 열이 내용 폭을 지킨다(J56 「열은 견본의 폭 규칙」) | uc04-csv-table-en-dark-zoom+4 |
| F3 | 일부 | 고쳐진 것: +4에서 `Selected · line 24`, `within 3 s`와 계획 글이 전폭으로 범례 위에 먼저 온다. 남은 것: 범례 일곱 항목 가운데 넷(Action, Window, Command to reply (unknown), Inside window)만 보인다. `for (hold)`, `Wait until (up to)`, `Unknown length` 셋은 정보 구역 밖으로 밀려 보이지 않고 막대도 없다. 정보 구역은 높이 46%로 묶이고 막대 없이 `overflow_y_scroll`이다(`view.rs` 1103~1106행). 앞 회차 +4에서는 일곱이 다 보였다(`C4crops\diag-zp4.png`). 판정: 「한쪽이 사라지지 않는다」(J56), 넘치면 막대를 보인다(J57) | uc05-diagram-en-dark-zoom+4 |
| F4 | 고쳐짐 | (+4에서 상세는 목록 아래로 쌓인다. Permission 값 `ⓘ Product location (verified)`가 닫는 괄호까지 보이고, 목록 행의 상태도 온전하다) | uc12-packs-en-dark-zoom+4 |
| F5 | 고쳐짐 | (+4 큐브 아이콘 16 px(기본 12 px). 상태 아이콘이 제 꼴이다. `std 0.7.1`, `acme.relay8 0.1.0`가 다 보인다. `Pack ID to permit` 입력 칸은 약 286 px이고 [Allow]·[Revoke permission]과 한 줄이다) | uc12-packs-en-dark-zoom+4 |
| F7 | 고쳐짐 | (Original이 364 px로 가장 넓은 열이다. Detail은 250 px다. 원문이 같은 왼쪽 선에서 시작한다. 보이는 12행 가운데 잘린 원문은 셋이다: 7줄 두 행(줄 끝의 긴 주석)과 18줄 `about …`. 고른 행 아래에 세부와 원문 코드 상자가 있다. 코드에서 `starts_with`/`replacen` 처리가 없어졌고 세부 칸은 `detail.clone()`이다(`csv_grid.rs` 189~196행). 영어 `No CSV description cell for this comment`는 대문자로 시작하는데, J58대로 J49의 후속을 기다린다. +4에서는 Original 최소 22 rem, 가로·세로 막대) | uc04-csv-refused 네 그림, +4 |
| F8 | 고쳐짐 | (테 하나(y 211~287)가 제목, 흐린 경로 한 줄, Allow once·Deny를 감싼다. `Permission` 잉크 62 px로 견본 62 px와 같다. 경로 줄 70 px는 견본 70 px와 같다. 툴팁에 종류와 도구 호출 id가 있다(코드와 시험). 단추 줄과의 틈은 경미에 적었다) | uc11-conversation 네 그림, +4, uc11-review 네 그림 |
| F15 | 고쳐짐 | (고른 `within 3 s` 줄은 채움 #2C3A52, 테 #47679E다. One Light는 #DFE3FA, #7D82E8다. 블록 줄 #2F343E와 명령 줄 #282C33의 구분은 그대로이고, +4도 같다) | uc05-diagram 네 그림, +4 |
| F18 | 고쳐짐 | (+4 단계 Details는 키 아래로 값이 내려가고 `Length 3 s`가 한 덩이다. 블록 머리는 `Boot banner a…` + `line 17`이다. CSV +4 빵부스러기는 `t… › a… › 1`이다. `Unknown (device action)`(단계 Reading, 다이어그램 +4 띠)과 `모름(장비 동작)`(ko 단계)은 줄을 바꿀 때 덩이째 바꾼다. 다만 블록 머리를 고치며 굵기가 빠졌다: 새 주요 N1) | uc05-steps +4·ko-dark·ko-light, uc04-csv-table +4, uc05-diagram +4 |
| F19 | 고쳐짐 | (uc04-csv-refused, uc11-review, uc04-problems의 영어 One Dark +4가 있다. 확대·축소는 23장이다) | 세 +4 그림 |

## 새 주요
| 번호 | 장면 | 무엇 | 견본 또는 판정 | 앱 |
|---|---|---|---|---|
| N1 | uc05-steps 네 그림, +4 | 레일의 블록 머리(`setup`, `Boot banner and current`, `Marker in RAM`)가 보통 굵기가 됐다. 그 아래 카드 제목(`call power_up`, `Start the target`)은 굵어서 위계가 뒤집힌다. 앞 회차는 `setup · line 7`이 굵은 글이었다(`C4crops\steps-cards-en-dark.png`). 원인(코드): fix-5의 `cards.rs` 블록 머리는 부모 div에 SEMIBOLD를 주지만, `TruncatedLabel`은 Body 역할에서 자기 글꼴의 보통 굵기로 모양을 낸다(`label_text.rs` 130~137행). 그래서 부모의 굵기가 그림에 오지 않는다 | 견본은 `setup`, `Marker in RAM`, `teardown` 제목이 굵다(full-m-steps, -steps-light). C5는 블록 머리와 카드 제목이 같은 굵은 UI 본문이었다(앞 회차 고쳐짐) | 보통 굵기의 블록 머리 |
| N2 | 문서 도구 줄이 있는 모든 장면(uc04-source, uc04-csv-table, uc04-csv-refused, uc05-steps, uc05-diagram의 네 그림과 확대) | 진단 수의 아이콘과 수가 붙는다. 기본 크기에서 아이콘→수 1 px, 수→다음 아이콘 2 px로 `⊗0⚠0`처럼 보인다(+4에서 3 px). CSV 장면은 팩 아이콘과 팩 이름도 약 1 px로 붙는다(`⬡example`). 앞 회차는 3·4 px였다(`C4crops\src-tb-en-dark.png`). 같은 그림의 상태 표시줄은 6·19 px다. 원인: fix-5가 도구 줄 간격과 표시 안 간격을 `scaled_px(1.5)`로 줄였다(`hbs_view_source/src/view.rs` `compact_gap`, F13을 고치며 생겼다) | 상태 표시줄의 `⊗ 0  ⚠ 0`과 같은 꼴이다(소유자 지적 ②, 같은 역할은 같은 모양) | 아이콘에 붙은 수 |
| N3 | uc04-csv-table, uc04-csv-refused 네 그림과 +4 (fix-5가 만든 것은 아니다. 앞 대조에서 놓쳤다) | 코드 글꼴 칸이 글자의 아랫부분을 자른다. 거부 표의 `duts ecu_a ecu_b`가 `duts ecu a ecu b`로, 변환 표의 `flag=false`가 `flaq=false`로 보인다. `setup`, `step`, `target`은 p와 g의 꼬리가 없다. 칸의 `truncate()`가 내용 글꼴(15)을 UI 줄 높이로 자르는 것으로 보인다(`test_format.rs` 칸). 앞 회차 그림에도 같았다(`C4crops\refused-table-en-dark.png`의 `duts ecu a…`) | 원문은 그대로 보인다(정직성 2). Inspect의 `"BOOT ecu_a"`는 같은 그림에서 밑줄까지 보인다 | 밑줄이 빠진 원문 |

## 새 경미(묶어서)
- CSV 거부와 권한 카드. Detail이 18 rem 고정이 되어 긴 세부가 다시 말줄임된다: `the test title is not a decimal number abo…`, ko `테스트 제목이 앞의 것보다 큰 10진 번호가 아…`. C18이 돌아온 것이고 J58의 대가다. 전문은 아래 줄과 툴팁에 있다. 권한 카드의 경로 줄과 단추 줄 사이는 3.5 DIP다. 잉크 사이는 3 px이고 견본은 gap 8 px(잉크 약 11 px)다. 안쪽 여백도 7 px로 견본(8·10 px)보다 좁다.
- +4 도구 줄. CSV의 팩 이름 `example`은 `…`도 없이 사라진다. 앞 회차에는 `…`였다. 시험 `the_zoomed_csv_toolbar_keeps_the_unverified_pack_status_in_view`는 이름의 중심만 보므로, 폭 0인 이름도 통과한다. 원문 +4 경로는 앞 회차의 `tests › boot.hbt`에서 `te… › boot.h…`로 줄었다. `te…` 뒤의 틈은 17 px이고 다른 마디는 8 px다. CSV 거부 +4의 띠 안내는 두 줄로 넘어간다.
- 넘치는데 막대가 없는 곳. J57의 일반 규칙이고 J57의 목록 밖이며, 앞 판부터 그렇다: 단계 레일과 Details, +4 다이어그램 사슬(4행만 보인다), +4 팩 상세(Permission 아래가 가려지고 목록 아래 약 70 px가 빈다). 코드: 단계 Details(`detail_phrase`)와 다이어그램 띠는 계획 글을 render 안에서 `rsplit_once(", ")`와 단위 낱말 목록으로 잘라 덩이를 정한다. 글 자체는 그대로지만, 덩이를 글 모양으로 추측한다.

## 확인하지 못한 것
- 툴팁은 그림에 없어 시험 이름과 코드로만 봤다: Params 전문, 거부 표 원문 칸의 들여쓰기, 권한 카드 정보 줄의 종류·도구 호출 id, 블록 머리 전문, 다이어그램 띠 전문.
- 스크롤한 상태도 그림에 없다: CSV +4의 `.hbt` 열 끝, CSV 거부 +4에서 Original 열 전체, 다이어그램 +4 정보 구역에 숨은 범례 줄이 휠로 닿는지.
- 한국어와 One Light의 +4: CSV, 거부, 단계, 다이어그램, 대화, 검토, 팩은 영어 One Dark +4뿐이다.
- N3의 원인은 그림과 코드에서 짐작했다. 줄 높이 값을 재지는 않았다.
