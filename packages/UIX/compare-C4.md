# 다시 대조 C. 가운데 보기
- 본 그림: 7개 × 4 (uc04-source, uc04-csv-table, uc04-csv-refused, uc05-steps, uc05-diagram, uc11-review, uc12-packs. 영어·한국어 × One Dark·One Light). 진단 띠(J45)를 보려고 uc04-problems en-dark·ko-light 2장을 더 봤다. 확대·축소 8장: uc04-source-en/ko-dark-zoom+4·zoom-2, uc04-csv-table·uc05-steps·uc05-diagram·uc12-packs-en-dark-zoom+4. 견본은 full-m-source, -source-light, -csv, -csvno, -steps, -steps-light, -diagram, -review, -packs.
- 코드: g1 커밋 `2b559804`(`hbs_view_source`, `hbs_view_steps`, `hbs_view_diagram`, `hbs_view_packs`, `hbs_view_review`, `hbs_ui::surface`, `hbs_ui::editor::strip`, `hbs_shell::shell_subview`). 세 번째 대조의 커밋 `46e83e37`과 비교해 읽었다.
- 상태별: 고쳐짐 26 · 일부 7 · 그대로 0 · 나빠짐 0. 새 차이 15(주요 5 · 경미 10).

## 앞 표의 줄마다
| 줄 | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| C2 | 고쳐짐 | (다이어그램 [Plan]은 테에서 12px, 검토의 머리·파일 줄·조각 머리는 x 283~284로 12px. Timeline의 `relative · 3 s`는 구역 머리 오른쪽에 있다) | |
| C5 | 고쳐짐 | (카드 제목 `call power_up`, `probe.connect`, `Start the target`이 굵다. 줄 위치는 보조 크기의 흐린 글이다) | |
| C13 | 고쳐짐 | (본문 행에도 세로 구분선이 있다. `#` 머리와 수가 둘 다 x 305에서 끝난다. 거부 표의 `Line`도 같다) | |
| C18 | 고쳐짐 | (영어 세부 열의 긴 이유 셋이 다 보인다. 대신 Original 열이 좁아졌다(N5)) | |
| C19 | 일부 | 아이콘 + 수, 두 언어에서 같은 차례 ▷ □ Q, 오른쪽 끝의 테 두른 [Plan], 둘째 줄의 [Edit structure] ↑ ↓가 생겼다. 남은 것: 머리의 창 개수가 `□ 1`이다. 같은 슬롯의 카드와 견본은 `□ 3 s`(길이)다. 머리 아이콘은 흐린 단색이고(카드와 견본은 종류 색: ▷·□ 파랑, expect 초록), expect 아이콘이 돋보기다(견본은 플라스크 `test`). | uc05-steps 네 그림 |
| C21 | 일부 | 굵은 제목, 오른쪽의 흐린 `line 21`, 종류 색 아이콘, 아이콘과 수 사이의 틈, 견본과 같은 차례(▷ 2 □ 3 s Q 2)가 생겼다. 남은 것: 미리보기 칸 안이 견본과 다르다. 대기 카드(`probe.var`, wait)가 흐린 점선 한 줄이다(견본 Marker in RAM은 노란 점선 상자). `Start the target`은 흰 눈금 + 빗금 + 2px 초록·파랑 선 둘이다(견본은 빗금 + 밝은 표지 + 칸 높이의 초록·파랑 막대). expect 아이콘이 돋보기다(견본 플라스크). | uc05-steps 네 그림 |
| C22 | 일부 | 카드 사이가 모두 3px로 고르다(블록 머리 유무와 상관없다). 남은 것: 견본은 8px다. 카드가 레일 왼쪽 테(x 271)에 붙어 왼쪽 여백이 0px, 오른쪽이 3px이다(견본은 양쪽 9px). 레일 바탕이 카드 바탕과 같아(One Dark #282C33, One Light #FAFAFA) 카드가 테로만 갈린다. 견본은 레일이 panel 바탕이고 그 위에 editor 바탕의 카드가 놓인다. | uc05-steps 네 그림 |
| C23 | 고쳐짐 | (`relative · 3 s`/`상대 · 3 s`가 구역 머리 오른쪽에 있고 흐리다(#9EADAF). 축 앞에 머리 높이의 빗금 칸이 있다) | |
| C24 | 일부 | 이름표(`reset · go`, `line`, `current`)가 선 위의 자리로 옮겨져 선과 겹치지 않는다. uart는 0~3 s 초록 막대, main은 초록 막대 + 짧은 유지 막대, 창은 빗금 + 파란 선으로 갈린다. 남은 것: probe의 동작 눈금이 1px × 약 5px 머리카락 선이고, 0 s가 아니라 빗금 칸 왼쪽 끝(x 605)에 있어 거의 보이지 않는다(견본: 0 s 곁의 4px 눈금 둘). 창 레인이 5px 선이다(견본은 약 14px 테 두른 막대). `Anchor — 3 s` 칩이 여전히 막대 끝 위에 얹힌다. 창 끝 점선 세로줄이 그림에 없다. 코드(`hbs_view_steps/src/view.rs` 1683~1695행)에는 있으나 x 852~862 화소에 점선이 없다. 레인 사이 가로 구분선과 이름 열 세로 구분선이 없다. 장비 타입(debugger, console, supply)과 이름표가 본문 색이다(#D2D2D8. 견본은 흐림). main 이름표가 `current`다(견본 `200 ms`). | uc05-steps 네 그림 |
| C25 | 고쳐짐 | (J48대로다. 요약은 내용 글꼴과 구문 색이고, 줄 위치는 오른쪽 열의 흐린 보조 글 `line 22`/`22줄`이다. 행 사이에 #363C46(One Light #DFDFE0) 구분선이 있다. 견본과 다른 나머지는 N14) | |
| C28 | 고쳐짐 | (한국어 Plan 값이 낱말 경계에서 넘어간다: `… 기준 동작 지령` / `· 길이 3 s (동작 지령부터` / `응답까지)`. Reading의 새 문제는 N10) | |
| C29 | 일부 | [Plan]이 테에서 12px이다. 접기·펴기가 견본과 같은 `out`·`into` 화살표이고 같은 차례(Collapse all, Expand all)다. 축 앞 빗금이 머리 높이의 칸이다. 남은 것: 띠의 설명이 한 덩이 본문 글이다(#D9D8D9). 견본은 `Plan · relative · linear axis · base — 5 s`가 본문이고 `· hatched: …`가 흐린 작은 글이다. 띠와 표 머리 사이에 구분선이 없다. `CHAIN`이 눈금 글자보다 약 6px 위에 있다(앱 잉크 y 117~124, `0 s` 124~132. 견본은 같은 줄). | uc05-diagram 네 그림 |
| C30 | 고쳐짐 | (블록 줄(setup, test, step, teardown)은 #2F343E, 명령 줄은 #282C33다. One Light는 #EBEBEC, #FAFAFA다) | |
| C31 | 고쳐짐 | (구문 색이 있다. 줄 경계는 y 165, 190, 215, 240, 265…로 25px다. 두 언어·두 테마가 같다. +4에서는 32px로 함께 커진다) | |
| C32 | 고쳐짐 | (`Window · 3 s`가 막대 끝(x 938)에서 7px 떨어져 있다. ko `창 · 3 s`도 같다) | |
| C33 | 고쳐짐 | (창 앞 구간이 줄 높이의 대각선 빗금 칸이다(x 625~697)) | |
| C38 | 일부 | 툴바의 `Packs`가 탭 모양이 아니라 맨 글이 됐다. 남은 것: 글이 패널 왼쪽 테에서 1px(x 272)에 붙는다. 견본은 툴바 안쪽 여백(약 11px) 뒤에서 시작한다. 글은 SEMIBOLD다(`manager.rs` 795~798행. 견본은 보통 굵기의 span). | uc12-packs 네 그림, +4 |
| C2-N2 | 고쳐짐 | (영어 +4 CSV 도구 줄에서 `Product location (unverified)`가 닫는 괄호까지 보인다. 빵부스러기와 팩 이름이 먼저 줄어든다. 줄어든 모양의 새 문제는 N9) | |
| C2-N6 | 고쳐짐 | (Permission 값 ⓘ가 x 768에서 시작해 Digest 값과 같은 열이다) | |
| C3-N1 | 고쳐짐 | (레인 선이 이름표를 지나가지 않는다) | |
| C3-N2 | 고쳐짐 | (견본의 `out`·`into`와 같은 화살표, 같은 차례. 패널 아이콘과 겹치지 않는다) | |
| C3-N3 | 고쳐짐 | (두 언어 모두 제목 줄 + [Edit structure] ↑ ↓ 한 줄) | |
| C3-N4 | 고쳐짐 | (팩 상태는 전용 팩(cube) 아이콘이다. 확인됨은 파랑, 미검증은 노랑이다. 진단 수와의 사이가 11px로, 수 사이(5px)보다 넓다. 코드는 `status_group_gap`을 쓴다(`view.rs` 315행, 364행)) | |
| C3-N5 | 고쳐짐 | (고른 행의 전문이 보조 크기의 흐린 글이고, 표와 사이가 있다) | |
| C3-N6 | 고쳐짐 | (`no CSV description cell for this comment`. 세부 열 전부가 소문자로 시작한다. 구현 방식은 「정직성·어휘」) | |
| C3-N7 | 고쳐짐 | (`input.write`가 코드 칸 왼쪽에서 시작한다) | |
| C3-N8 | 고쳐짐 | (ko Selected가 `… (동작 지령부터` / `응답까지)`로 낱말 경계에서 넘어간다) | |
| C3-N9 | 일부 | `expect uart.line` 줄에 창 길이의 표지와 `inside the window`가 생겼다. 남은 것: 표지가 6px 초록 막대라 바로 아래 줄 for(유지)의 초록과 같은 색이다. 범례의 `Inside window`도 초록 네모다. 견본은 가는 파랑 계열 선(범례도 선)이고, 초록은 for(hold)에만 쓴다. | uc05-diagram 네 그림 |
| C3-N10 | 고쳐짐 | (test x 286, step 299, 명령 313, within 327, expect 341. 깊이마다 14px) | |
| C3-N11 | 고쳐짐 | (파일 줄은 `tests/boot.hbt`뿐이고, 조각 머리는 `line 24`/`24줄`이다. 조각 머리의 크기는 N13) | |
| C3-N12 | 고쳐짐 | (팩 아이콘 + `std 0.7.1` + 흐린 `Product` … 오른쪽 `ⓘ Product location (verified)`) | |
| C3-N13 | 고쳐짐 | (코드로만 확인했다. `lib.rs` 274~292행은 Info 줄을 보조 크기 흐린 글로 그린다. Pack 머리가 더해져 이 줄은 기본 크기에서도 Types 아래 스크롤 밖이다. 그래서 그림에는 없다) | |
| C3-N14 | 고쳐짐 | (`Pack`/`팩` 구역 머리 아래에 Digest~Contents가 있다) | |

## 새 차이
| 번호 | 장면 | 무엇 | 견본 | 앱 | 심각도(주요·경미) |
|---|---|---|---|---|---|
| N1 | uc04-csv-table-en-dark-zoom+4 | 확대 +4에서 Params 열이 약 16px로 눌린다. 머리 `Params`와 값(`waitTime=3`, `text=;count=0;flag=false`, `text=pulse`)이 보이지 않는다. `.hbt` 열은 오른쪽 끝 밖으로 밀려 보이지 않고, 가로 스크롤 막대도 없다. 고정 rem 열의 합이 42.5 rem(UI 18에서 765px)이고 가운데 폭은 677px라, Flex인 Params가 0이 된다(`csv_grid.rs` 52~61행). | 표가 가로로 스크롤되고(`.csvgrid{overflow:auto}`, 칸 `nowrap`) 열마다 내용 폭을 지킨다 | 값 열 하나가 사라지고 마지막 열이 화면 밖 | 주요 |
| N2 | uc05-diagram-en-dark-zoom+4 | 확대 +4에서 Selected 구역이 폭 0으로 눌린다. 왼쪽 1px 테(x 361)만 남고, 고른 줄의 코드 칸과 계획 글이 보이지 않는다. 범례가 아래 줄 전체를 차지한다(`view.rs` 1077~1147행. Selected는 `flex_1`, 범례는 내용 폭). | Selected와 범례가 나란히 보인다 | Selected 없음 | 주요 |
| N3 | uc12-packs-en-dark-zoom+4 | 상세 Permission 값의 고정 어휘 상태 낱말이 `ⓘ Product location (ve…`로 잘린다(J34). 기본 크기에서는 온전하다. | 상태 낱말은 잘리지 않고 이름·경로가 먼저 줄어든다(J34) | 상태 낱말이 말줄임 | 주요 |
| N4 | uc12-packs-en-dark-zoom+4 | 목록 행의 팩 아이콘과 상태 ⓘ 아이콘이 flex에 눌려 점처럼 작아진다. 고른 행의 `std 0.7.1`은 `s… …`가 된다. `Pack ID to permit` 입력 칸이 약 14px로 눌려 입력할 자리가 보이지 않는다. 아이콘에 `flex_none`이 없다(`lib.rs` 177~181행). | 아이콘은 제 크기, 입력 칸은 남은 폭 | 점 아이콘, 사라진 이름, 14px 입력 칸 | 주요 |
| N5 | uc04-csv-refused 네 그림 | Original 열이 8.5 rem(약 119px)로 좁아져(`csv_grid.rs` 49행, C18을 고치며 16 rem에서 줄임), 보이는 13행 가운데 11행의 원문이 잘린다: `import '../c…`, `setup…`, `test Boot ba…`, `probe.re…`, `wait until…`. 원문 들여쓰기가 그대로 남아 깊은 줄은 더 오른쪽에서 시작하고 더 많이 잘린다. | Original이 가장 넓은 열이다. 원문 전체가 같은 왼쪽 선에서 시작한다 | 거의 모든 원문이 말줄임 | 주요 |
| N6 | uc05-diagram 네 그림 | 고른 사슬 줄(`within 3 s`)의 sel-row 바탕이 없어지고 1px 포커스 테만 남았다. 바탕은 #282C33(One Light #FAFAFA)로, 다른 명령 줄과 같다. 세 번째 그림에서는 #2C3A52였다. 블록·명령 줄 바탕을 나누며(C30) 생긴 나빠짐이다(J27). | sel-row 바탕 + 1px 테 | 테만 | 경미 |
| N7 | uc05-steps-en-dark-zoom+4 | 확대 +4에서 Details 열의 값 칸이 약 75px다(키 칸이 행의 45%를 차지한다). Plan 값이 열 줄로 넘어가고, `Length 3` / `s`처럼 수와 단위가 다른 줄로 갈린다. | 수와 단위를 가운데서 끊지 않는다(J36의 원칙) | 수와 단위가 갈림 | 경미 |
| N8 | uc05-steps-en-dark-zoom+4 | 레일의 블록 머리가 `Boot banner and curre`에서 말줄임표 없이 잘리고 ` · line 17`이 사라진다. | 말줄임 + 툴팁, 줄 위치 유지 | 글자 가운데에서 잘림 | 경미 |
| N9 | uc04-csv-table-en-dark-zoom+4 | 빵부스러기가 `. › … › 1`이 된다. 첫 항목 `tests`가 점 하나(말줄임표의 첫 점)로, 둘째 `action-event.hbt`가 `…`로 줄어 폴더도 파일도 읽을 수 없다. 상태 낱말은 온전하다. | 줄어도 각 항목의 앞 글자 + `…` | 점 하나 | 경미 |
| N10 | uc05-steps ko-dark·ko-light | Details Reading 값의 고정 어휘 `모름(장비 동작)`이 `모름` / `(장비 동작)`으로 두 줄에 갈린다. | 상태 낱말은 한 덩이 | 낱말과 이유가 갈림 | 경미 |
| N11 | uc04-csv-refused 네 그림 | 안내 `A CSV file is made only when every line converts`(ko `모든 줄을 변환할 수 있을 때만 CSV 파일을 만듭니다`)가 줄 수 문장 바로 뒤에 붙는다. | 띠 오른쪽 끝(사이에 `flex:1`) | 문장 바로 뒤 | 경미 |
| N12 | uc12-packs 네 그림 | Drivers의 `No declared drivers`와 Types의 행(`can@1` …)이 x 618에서 시작한다. 바로 위 Pack 구역의 키 열(x 628)보다 10px 왼쪽이라, 구역 머리 띠의 왼쪽 테와 같은 선이다. | Drivers 행의 글이 Pack 행의 키와 같은 열 | 10px 왼쪽 | 경미 |
| N13 | uc11-review 네 그림 | 조각 머리 `line 24`/`24줄`이 본문 크기·본문 색이고(잉크 폭 36px. 다른 보기의 `line 2x`는 모두 보조 크기 32px), 파일 줄과 같은 x 284에 있다. 비교 줄의 코드 글이 빨강·초록 글자색이다. 비교 덩이가 가운데 폭의 양옆 12px 안쪽에 있다. 머리 줄 아래 구분선이 없다. | `line 24`는 보조 크기 흐림이고 파일 아래로 들여쓴다. 비교 줄은 본문 색 글에 줄 바탕색이고 가운데 폭 끝까지다. 머리 아래 구분선 | 본문 크기 조각 머리, 색 글자, 안쪽 덩이 | 경미 |
| N14 | uc05-steps 네 그림 | Rows 행 높이가 22px다(구분선 y 339, 361, 383, 405). 종류 아이콘이 본문 색(#D8DCE1)이고 글에 5px로 붙는다. within 아래 expect 두 행이 들여쓰이지 않는다. 다섯째 행 요약이 `expect main.current`다. | 약 26.5px 행, 아이콘 칸의 종류 색 아이콘, expect 한 단계 들여쓰기, `main.current · 200 ms` | 22px, 흰 아이콘, 평평 | 경미 |
| N15 | uc05-diagram-en-dark-zoom+4 | 머리 띠 설명이 `…, Un…`에서 잘려 고정 어휘 `Unknown (device action)`이 보이지 않는다. 툴팁에 전문이 있는지는 그림으로 확인할 수 없다. | 상태 낱말은 잘리지 않는다(J34). 띠 끝의 흐린 덧붙임 | `Un…` | 경미 |

## 소유자의 세 지적
- **① 처음 켤 때 왼쪽의 벤치 단추:** 맡은 영역 밖(B)이다. 내 38장은 모두 왼쪽이 Project이고, 벤치 단추 격자는 보이지 않는다.
- **② 같은 역할의 글이 같은 크기인가(가운데 보기 안):**
  - 같은 것: 줄 위치의 잉크 폭과 색이 보기마다 같다. `line 2x`는 카드, Rows, 단계 Details, 다이어그램 사슬, Command 머리에서 모두 32~33px이고 흐리다. CSV `.hbt` 열의 `line 4`도 같은 보조 크기다. 카드 제목은 블록 머리와 같은 굵은 UI 본문이다(C5). Rows와 다이어그램 사슬은 둘 다 내용 글꼴·구문 색이다(J48). 이유와 안내 줄(거부 표 아래의 전문, Timeline의 `relative · 3 s`, 팩 상세의 검사 안내(코드))은 보조 크기의 흐린 글이 됐다.
  - 남은 것은 셋이다.
    - 검토의 조각 머리 `line 24`만 본문 크기다(N13).
    - Timeline 레인의 장비 타입과 이름표가 본문 색이다(C24).
    - 다이어그램 띠의 덧붙임(`Hatched: …`)이 본문 글과 같은 단계다(C29).
- **③ Ctrl+= / Ctrl+-(확대·축소 8장):**
  - 함께 바뀌는 것: 문서 탭과 도구 줄의 높이(−2 약 24, 기본 28, +4 약 36px), 빵부스러기, 진단 수, 팩 아이콘, 보기 고르기, ▷가 함께 커지고 작아진다. 원문은 거터 번호·칸, 글, 줄 높이가 함께 바뀐다(줄 간격 19.5 → 22.5 → 28.7px). CSV 행 높이는 28 → 36px, 다이어그램 사슬은 25 → 32px다. 카드, Timeline 레인, Rows, Details 키 칸, 팩 목록 행도 함께 커진다.
  - 도구 줄은 다섯 장면의 +4와 원문의 −2에서 모두 한 줄에 들어맞는다. 겹침도 넘침도 없다. CSV +4에서 미검증 팩의 상태 낱말이 온전하다(C2-N2). 다만 빵부스러기가 `. › … › 1`로 줄어 읽을 수 없다(N9).
  - 깨지는 것은 넷이다. 모두 +4에서 생긴다.
    - CSV 표의 Params 열이 사라지고 `.hbt` 열이 화면 밖으로 나간다(N1).
    - 다이어그램 Selected가 사라진다(N2).
    - 팩 상세의 상태 낱말이 잘리고, 목록 아이콘과 입력 칸이 눌린다(N3, N4).
    - 단계 Details에서 수와 단위가 갈리고(N7), 블록 머리가 잘리며(N8), 다이어그램 띠의 `Unknown (device action)`이 잘린다(N15).
  - 원인은 고정 px가 아니라 배치다. 고정 rem 열에 가로 스크롤이 없고, 줄지 않아야 할 아이콘·입력 칸에 `flex_none`이 없고, Selected `flex_1`이 내용 폭의 범례에 밀린다.
  - 고정 px(코드): 맡은 뷰에서 비례하지 않는 값은 1px 선(`cards.rs` 220~307행, `drawing.rs` 185~257행)뿐이다. `px(64.)`(단계 Details)와 `px(90.)`(CSV Details)은 `section_row_with_label_width`에 넘기는 키 폭이다. 그 함수가 안에서 `scaled_px`로 비례시킨다(`surface.rs` 386행).

## 정직성·어휘
- **J45(진단 띠):** 그림과 코드 모두 J45대로다.
  - 편집기 띠는 Problems 행과 같은 꼴로, 심각도 아이콘 다음에 계획이 낸 진단 글이 원문 그대로 온다: en `Unresolved. The registry or type does not declare this name. Execution is unavailable.`, ko `풀리지 않음: 레지스트리나 타입에 이 이름이 없다. …`. `Unresolved Unresolved.`는 없어졌다. 심각도 낱말은 아이콘 툴팁에 있다(`strip.rs` 78~91행). `tables.rs`는 Unresolved를 따로 된 `MarkStyle::Unresolved`로 보낸다.
  - 아이콘은 띠, 도구 줄 `? 1`, 상태 표시줄, Command `? Unresolved`, Problems 행이 모두 같은 물음표 원이다.
  - 참고(D 영역): Problems 행의 아이콘은 본문 색(#D8DCE1)이고, 다른 넷은 오류 색(#B9686E)이다. 모양은 같다.
- **J47:** 거부 표 22행의 `Unresolved`/`풀리지 않음` + `reset`은 그대로다(범위 밖 후속이라 세지 않았다).
- **J49:** 거부 표의 세부 열이 모두 소문자로 시작한다. 다만 뷰가 변환기의 글 하나를 영어 접두 일치(`starts_with("No CSV description cell")`)로 골라 첫 글자만 바꿔 쓴다(`csv_grid.rs` 191~196행). 변환기 문구가 바뀌면 이 처리가 말없이 빠진다. 뜻은 바꾸지 않지만, 근원은 J47과 같은 `hbs_plan`의 사유 글이다.
- **J50:** 맡은 보기의 줄 위치는 모두 `line 25`/`lines 10–11`, 한국어 `25줄`/`10–11줄`이다. 카드, 블록 머리(`setup · line 7`), Rows, 단계 Details, CSV `.hbt` 열과 Details 키, 다이어그램 사슬과 Selected, 검토 조각 머리, Command 머리를 봤다. 대문자는 열 머리 `Line`과 단추 `Go to line`뿐이다.
- **J34(상태 낱말 잘림):** 기본 크기에서는 잘린 상태 낱말이 없다. 확대 +4에서 두 곳이 잘린다: 팩 상세의 `Product location (ve…`(N3)와 다이어그램 띠의 `Un…`(N15). 한국어 `모름(장비 동작)`은 줄바꿈으로 두 줄에 갈린다(N10).
- **J55:** 팩 상태가 전용 아이콘이고, 진단 수 무리와 항목 간격으로 떨어져 있다(C3-N4).
- 고정 어휘 밖의 상태 문구는 찾지 못했다. 확인한 것: `Cannot convert`/`변환할 수 없음`, `Unresolved`/`풀리지 않음`, `Not permitted`/`허용 안 됨`, `Product location (verified|unverified)`/`제품 자리(확인됨|미검증)`, `Unavailable (inspect the selected folder first)`/`쓸 수 없음(선택한 폴더의 검사 결과 필요)`(괄호 안 소문자, J49), `Weaker observation`/`관측 약화`, `Unknown (device action)`/`모름(장비 동작)`, 위치 낱말 `Plan`/`계획`.
- 없는 값을 0이나 통과로 보인 곳은 없었다. `0 drivers`/`No declared drivers`는 앞 대조대로 사실이다.

## 확인하지 못한 것
- 툴팁과 호버는 장면 그림에 없다. 진단 띠 아이콘의 심각도 낱말, 거부 표 원문의 전문(N5), 다이어그램 띠의 전문(N15), 잘린 팩 상태(N3)의 툴팁이 여기에 든다.
- 팩 상세의 검사 안내 줄(C3-N13)은 기본 크기와 +4 모두 스크롤 밖이라 코드로만 봤다.
- Timeline 창 끝 점선은 코드에 있지만 그림에 보이지 않는다. 축 끝(3 s)과 겹쳐 그려지지 않는 것인지는 화소로 가릴 수 없었다(C24).
- CSV, 단계, 다이어그램, 팩의 확대 장면은 영어 One Dark +4뿐이다. 그래서 한국어 +4와 −2는 보지 못했다. 검토(uc11-review)에는 확대 장면이 없다.
- 카드 목록의 teardown 블록과 다이어그램의 teardown 아래쪽은 스크롤 밖이다.
- 측정용으로 잘라 확대한 그림은 이 보고 파일과 같은 폴더의 `C4crops`에 있다. 저장소와 worktree는 고치지 않았다.
