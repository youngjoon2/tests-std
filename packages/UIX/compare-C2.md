# 다시 대조 C. 가운데 보기
- 본 그림: 7개 × 4 (uc04-source, uc04-csv-table, uc04-csv-refused, uc05-steps, uc05-diagram, uc11-review, uc12-packs. 영어·한국어 × One Dark·One Light). 견본은 full-m-source, -csv, -csvno, -steps, -steps-light, -diagram, -review, -packs. 판단에 g1 커밋 `f3ccf398`의 코드(`hbs_view_source`, `hbs_view_steps`, `hbs_view_diagram`, `hbs_view_packs`, `hbs_ui::surface`)를 함께 읽었다.
- 상태별: 고쳐짐 15 · 일부 26 · 그대로 0 · 나빠짐 1. 새 차이 10(주요 2 · 경미 8).

## 앞 표의 줄마다
| 줄 | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| C1 | 일부 | 한 줄(빵부스러기, 진단 수, 팩 상태, 보기 고르기, ▷)로 고쳐졌고 보기마다 쌓이던 둘째 줄도 없다. 남은 것: 빵부스러기 셋이 같은 밝기다(견본은 앞의 `tests`, `boot.hbt`는 흐리고 지금 항목만 밝다). | uc04-source, uc05-steps, uc05-diagram 네 그림 모두 |
| C2 | 일부 | CSV·단계·팩의 Details는 키·값 줄과 구분선이 됐다. 남은 것: 다이어그램 Selected의 `Line 24`와 본문, 검토 Details의 `⚠ Weaker observation`·`Lines 24 → 24`, 단계 Timeline의 `Plan · Relative`, 다이어그램 머리 띠의 `Plan`, 팩의 `Pack ID to permit`·`No declared drivers`·`Type · …` 줄이 구역 왼쪽 테에 붙는다(여백 0). 견본은 10px 안쪽 여백이다. | uc05-diagram, uc11-review, uc05-steps, uc12-packs 모두 |
| C3 | 고쳐짐 | | |
| C4 | 고쳐짐 | | |
| C5 | 일부 | 축 눈금, 카드 개수, CSV `.hbt` 열, 다이어그램 줄 위치·표지 이름표는 보조 크기가 됐고 사슬·비교 줄은 코드 글꼴이다. 남은 것: CSV 머리와 카드 제목이 굵지 않다. 카드의 `Line 21`, 다이어그램의 `Line 22`와 표지 이름표가 보조 크기지만 흐리지 않다(본문 색). 단계 Rows의 `Line 22`는 흐려서 같은 역할의 색이 보기마다 다르다. | uc04-csv-table, uc05-steps, uc05-diagram 모두 |
| C6 | 고쳐짐 | (진단 수는 도구 줄 안의 아이콘 + 수. 새 차이 N3 참고) | |
| C7 | 고쳐짐 | 판정(내용 글꼴 15) | |
| C8 | 고쳐짐 | | |
| C9 | 고쳐짐 | 판정(구문 색은 언어 층) | |
| C10 | 고쳐짐 | (띠 표시 안쪽 여백은 N8) | |
| C11 | 고쳐짐 | | |
| C12 | 일부 | 고정폭, 수 오른쪽 맞춤과 수 색, Command 키워드 색, 빈 Params는 빈칸(J19)으로 고쳐졌다. 남은 것: `.hbt` 열이 `.hbt line 4`처럼 열 머리 `.hbt`를 되풀이하고, 그래서 영어에서 `.hbt lines 10…`로 잘린다(견본 `line 4`, `lines 10-11`). Params 열이 좁아 `text=;count=0;flag=f…`로 잘리는데 Description 열은 넓고 비어 있다. | uc04-csv-table en dark·light(잘림), 네 그림 모두(되풀이) |
| C13 | 일부 | Command 열은 좁아졌다. 남은 것: 머리 글이 굵지 않고, 세로 구분선이 없고, `#` 머리는 왼쪽 맞춤인데 값은 오른쪽 맞춤이다. 거부 표의 머리도 같다. | uc04-csv-table, uc04-csv-refused 모두 |
| C14 | 일부 | 키·값 줄(CSV row, .hbt line 4, 코드 칸)이 됐다. 남은 것: 견본의 머리 오른쪽 힌트 `Slot TC 1 · Sequence 4` 대신 첫 줄 `Slot → Slot · TC 1 · Sequence 1`이고 `Slot`이 두 번 나온다. | uc04-csv-table 모두 |
| C15 | 고쳐짐 | (안내 글이 오른쪽 맞춤이 아니라 문장 바로 뒤에 붙는 것은 사소) | |
| C16 | 고쳐짐 | (머리의 굵기·구분선은 C13) | |
| C17 | 고쳐짐 | | |
| C18 | 나빠짐 | 영어는 여전히 Detail 열이 `the test title is not a decimal number abov…`, `a line of a test outside a titled step has no…`로 잘린다. 이번에는 한국어도 `테스트 제목이 앞의 것보다 큰 10진 번호가 아님…`, `제목 있는 step 밖의 테스트 줄에는 CSV 슬롯이…`로 잘린다(앞 표: ko는 다 보임). 전체 글은 칸 툴팁에만 있다. 경미. | uc04-csv-refused 네 그림 모두 |
| C19 | 일부 | `Current` 줄이 없어졌고 [Edit structure]와 ↑ ↓ 아이콘 단추가 됐다. 남은 것: 가운데 열 머리의 슬롯 제목(굵게) + 종류별 개수 + [Plan] 표시가 없다. 대신 `Card: Start the target` 글이 단추 줄에 붙는다. | uc05-steps 모두 |
| C20 | 일부 | J15대로 블록 머리(`setup · line 7`, `Boot banner and current · line 17`, `Marker in RAM · line 28`) 아래 카드, 역할을 붙인 제목(`probe.connect`, `probe.load`, `probe.var`)이 됐다. 남은 것: setup의 첫 카드 제목은 원문 줄 전체 `call power_up psu=main…`(잘림)이라 다른 카드의 짧은 꼴과 다르다. | uc05-steps 모두 |
| C21 | 일부 | 둘째 줄이 아이콘 + 수(보조, 흐림)이고 창은 길이 `3 s`가 됐다. 남은 것: 제목이 굵은 본문이 아니라 코드 글꼴·내용 크기 15다(`Start the target` 같은 step 제목도. J20의 내용 글꼴 목록 밖). `Line 21`이 흐리지 않다. 미리보기는 테 두른 16px 칸이 아니라 가는 선 하나이고 창이 있는 카드에만 있다(견본: setup 동작 눈금 5개, teardown 3개, Marker in RAM 점선 상자). 종류 아이콘이 종류 색이 아니다. 개수의 차례가 언어마다 바뀐다(en `▷2 Q2 □3 s`, ko `Q2 □3 s ▷2`). | uc05-steps 모두, 차례는 ko dark·light |
| C22 | 일부 | 모서리가 각지고 카드 사이가 벌어졌다. 남은 것: `Slots` 구역 머리가 여전히 있다. 카드 사이 간격이 고르지 않고(setup 카드들 사이 약 26px), 미리보기가 없는 카드는 가운데가 빈다. 고른 카드는 푸른 바탕 + 테다(견본: 바탕 그대로 + 테. C4대로면 사소). | uc05-steps 모두 |
| C23 | 일부 | 눈금이 0 s·1 s·2 s·3 s(보조, 흐림)가 됐다. 남은 것: 구역 머리 오른쪽 힌트 `relative · 3 s`가 없고 축 줄 왼쪽에 본문 크기 `Plan · Relative`가 있다. 축 앞 빗금 칸이 없다. | uc05-steps 모두 |
| C24 | 일부 | 역할 이름이 고정폭 fn 색 + 장비 타입(debugger, console, supply)이 됐다. 남은 것: Timeline 안에 window 레인이 없다(창은 그 아래 따로 된 「Window lanes」 띠로 간다. N5). 세 레인이 같은 꼴(빗금 점선 + 파란 선)이라 동작·감시·for가 구분되지 않는다. 이름표가 레인 밖 오른쪽에 `reset · go`, `line`, `current`로 붙는다. 창 끝 점선 세로줄이 없다. 트랙이 열 너비의 약 41%다. | uc05-steps 모두 |
| C25 | 일부 | 종류 아이콘(▷, □, 돋보기), `within 3 s`의 길이, 본문 크기가 됐다. 남은 것: 여전히 꺾쇠 트리이고 뿌리 `step Start the target` 행이 있어 6행이다(견본 5행). 비례 글꼴이다(견본 고정폭). expect 줄이 요약이 아니라 원문 전체를 잘라 보인다(`expect uart.line contains $dut.v…`, 견본 `expect uart.line`, `main.current · 200 ms`). 줄 위치가 오른쪽 열이 아니라 글 바로 뒤에 붙는다. 줄 구분선이 없다. | uc05-steps 모두 |
| C26 | 일부 | 키·값 줄(Line, Plan), 따로 된 Slot 구역이 됐고 Details 안의 작은 레인 그림은 빠졌다. 남은 것: 머리 오른쪽 종류 표시(□ window)가 없다. [Go to line]이 줄 곁 작은 단추가 아니라 폭 전체 줄이다. Reading 줄(보조, 흐림)이 없고 빗금 뜻은 가운데 열의 본문 크기 설명으로 갔다. Where가 `Boot banner and current · line 17`뿐이다(견본: 테스트 · step 1 · CSV TC 1, Sequence 1). Rows가 6이다(step 줄을 센다. 견본 5). 코드 칸 `within 3 s`가 원문 들여쓰기를 그대로 둬 오른쪽으로 밀린다. | uc05-steps 모두 |
| C27 | 고쳐짐 | 두 보기가 ux.md 447행 꼴(`Plan · Relative · Anchor Action command · Length 3 s (from command to response)`)로 같다. | |
| C28 | 일부 | Details의 잘린 레인 그림은 없어졌다. 남은 것: 가운데 열로 간 창 레인의 이름 `probe.go · wi…`가 두 언어 모두 잘린다. ko Details의 Plan 값이 낱말 가운데서 넘어간다(`응` / `답까지`). | uc05-steps 모두, 넘김은 ko dark·light |
| C29 | 일부 | 눈금 0~5 s 여섯 개(보조)와 1 s 격자선, 접기·펴기 단추가 생겼다. 남은 것: [Plan]이 테 두른 표시가 아니라 맨 글 `Plan`이고 왼쪽 여백이 없으며 바로 뒤 설명이 `Plan · Relative …`로 다시 시작한다. 접기·펴기가 아이콘 단추 둘이 아니라 글 단추 하나(`Expand all`/`Collapse all`)다. 표 머리 `Chain`이 보조 대문자가 아니다. 축 앞 빗금이 머리 높이 칸이 아니라 가는 빗금 줄이다. 띠에 위아래 여백이 없어 [Expand all] 아래 테가 축 선에 닿는다. | uc05-diagram 모두 |
| C30 | 일부 | setup·teardown 줄이 생겼다(접힌 채). 남은 것: test 줄에 `test` 낱말이 없다(`Boot banner and current`, `Marker in RAM`). 블록 줄(setup, test, step, call)의 바탕 구분이 없다. | uc05-diagram 모두 |
| C31 | 일부 | 사슬 줄이 코드 글꼴이고 줄 위치 열이 생겼다. 남은 것: 구문 색이 없다(setup·teardown 낱말만 보라). 사슬 글은 흐린 회색인데 곁의 `Line 22`가 더 밝아 견본과 강조가 거꾸로다. 줄 구분선이 없고 높이 28px다(견본 25). wait until 줄은 줄 위치 대신 다른 글이다(N4). | uc05-diagram 모두 |
| C32 | 일부 | 이름표가 표지 바로 오른쪽, 줄 세로 가운데로 고쳐졌다. 남은 것: 이름표가 짧지 않다. `Action · Unknown (device action)`, `Wait · Unknown (condition wait)`(견본 `Action`, `Wait up to 5 s`. J16은 짧은 이름표 + 툴팁에 `모름(이유)` 전체). 이름표가 흐리지 않다. `Window · 3 s`가 막대 끝에 틈 없이 붙는다. | uc05-diagram 모두 |
| C33 | 일부 | 동작 눈금(약 3px, 줄 높이 60%), 창 막대(약 10px, accent), for 초록 막대, wait 점선, 1 s 격자선이 고쳐졌다. 남은 것: 창 앞 빗금이 11px 빗금 칸이 아니라 1px 점선 테다. | uc05-diagram 모두 |
| C34 | 일부 | 줄 위치 `Line 24`가 생겼다. 남은 것: 머리 오른쪽 힌트가 아니라 본문 줄이고, Selected의 글이 왼쪽 테에 붙는다(C2). 범례가 여전히 `Legend` 머리를 단 폭 50% 구역, 본문 크기, 10항목이다. Hatched 견본 앞에 `t:` 찌꺼기가 남았다. Unknown length가 그림이 아니라 (i) 아이콘이다. | uc05-diagram 모두 |
| C35 | 고쳐짐 | | |
| C36 | 일부 | 비교 줄이 코드 글꼴에 줄 바탕색이 됐고 파일 줄이 생겼다. 남은 것: 조각 머리(`line 24` + 오른쪽 [Reject] [Accept])가 없고, [Accept] [Reject]가 파일 줄 아래 왼쪽에 차례가 바뀐 채 있다. 비교가 가운데 전체가 아니라 `Details` 구역 안에 든다. 줄 번호 꼴이 `- 24:`(견본 `- 24`). | uc11-review 모두 |
| C37 | 고쳐짐 | 목록 줄이 한 줄이 됐고 관측 약화 메모는 한 번만 보인다. | |
| C38 | 일부 | 위쪽 조작부는 [Install from folder…] + `…`가 됐다. 남은 것: 상세 머리에 팩 제목(`std 0.7.1 product place`)이 없다. 대신 `Pack ID to permit` 입력 칸이 있다(설명서상 허용 전에 사람이 id를 다시 적는 확인 칸이라 기능은 정당하다. 다만 그 라벨이 왼쪽 테에 붙는다). [Allow]와 [Revoke permission]의 높이가 어긋난다(N7). 툴바의 `Packs`가 고른 탭 모양 상자로 그려진다. | uc12-packs 모두 |
| C39 | 일부 | 이름 판 + 자리 + 오른쪽 상태(아이콘 + 고정 어휘)가 됐고 라이선스·다이제스트는 상세로 갔다. 남은 것: 영어에서 상태가 `Product location (veri…`로 잘린다. 이름이 `acme.relay8 …`로 잘려 판이 안 보인다. 자리(`Project`, `Product`)가 흐린 보조 글이 아니라 본문이다. 목록 위에 `Packs` 구역 머리가 또 있어 툴바의 `Packs`와 겹친다. | uc12-packs 모두, 상태 잘림은 en dark·light |
| C40 | 일부 | 키·값 줄과 Contents(`6 types · 0 drivers`)가 생겼다. 남은 것: 상세 머리 제목이 없다. 첫 줄이 키 `std 0.7.1` → 다이제스트라 키가 이름표 구실을 못 한다. 값 열이 줄마다 다른 x에서 시작한다(N6). 허용 상태 `ⓘ Product location (verified)`가 키·값 꼴 밖의 따로 된 줄이다. Contents에 명령·쌍둥이 개수가 없다(견본 `5 types · 2 drivers · 24 commands · 5 twins`). | uc12-packs 모두 |
| C41 | 고쳐짐 | Drivers 구역(`No declared drivers`)과 따로 된 Types 구역. (`Type ·` 되풀이는 N9) | |
| C42 | 일부 | CSV, 단계, 다이어그램, 팩, 원문 장면은 왼쪽 Project, 오른쪽 Command, 아래 Run and debug다. 남은 것: 검토 장면의 오른쪽이 Conversation이다(견본 m-review는 Command). 참고. | uc11-review 모두 |

## 새 차이
| 번호 | 장면 | 무엇 | 견본 | 앱 | 심각도(주요·경미) |
|---|---|---|---|---|---|
| N1 | uc04-source, uc05-steps, uc05-diagram(네 그림 모두) | 빵부스러기의 둘째 구분자(파일 › 지금 항목)가 글줄 아래로 내려가 쉼표처럼 보인다: `boot.hbt , Start the target`. 코드상 이 `›`만 경로 뷰 밖에서 맨 글로 붙는다(`hbs_view_source/src/view.rs` 256행). | 두 `›`가 같은 높이 | 첫 `›`는 가운데, 둘째는 바닥 | 경미 |
| N2 | uc04-csv-table en dark·light | 도구 줄의 팩 상태가 `example: Product location…`로 잘려 상태 낱말 `(unverified)`가 보이지 않는다. ⚠ 아이콘만 남고, 보이는 글은 제품 자리라는 좋은 상태로 읽힌다. ko는 `example: 제품 자리(미검증)` 전체가 보인다. J14: 확인됨이 아닐 때는 낱말이 보인다. | 아이콘 + 짧은 상태 낱말 | 상태 부분이 잘린 글 | 주요 |
| N3 | uc04-source 외 도구 줄이 있는 장면 모두 | 진단 수가 넷(⊗0 ⚠0 ⊗0 ⓘ0)인데 Problem과 Unresolved가 같은 ⊗ 아이콘이라 툴팁 없이는 둘을 가를 수 없다. 상태 표시줄은 둘(⊗ ⚠)이라 J14의 「상태 표시줄과 같은 모양」과 다르다. 확인된 팩의 ⓘ가 보기 고르기에 틈 없이 붙는다. | 상태 표시줄과 같은 꼴 | 같은 아이콘 둘, 틈 없음 | 경미 |
| N4 | uc05-diagram 네 그림 모두 | wait until 줄의 줄 위치 칸에 `Line 30` 대신 `timeout · Plan · …`(잘림)이 있어 그 줄의 위치가 없다. ko에서는 `timeout · 계획 · …`로 영어 낱말이 섞인다(`layout.rs` 453행의 형식 글이 번역되지 않음). | 모든 사슬 줄에 줄 위치(J16) | 한 줄은 위치 없음, ko에 영어 | 주요 |
| N5 | uc05-steps 네 그림 모두 | Timeline 아래로 옮긴 창 레인 띠(`Window lanes · …` 설명 두 줄 + `probe.go · wi…` 레인 + `Anchor — 3 s` 칩)의 축이 바로 위 Timeline 축과 맞지 않는다(약 18px 오른쪽에서 시작). 같은 3 s 창이 두 축에 따로 그려진다. | Timeline 격자 안의 window 레인 하나 | 축이 다른 따로 된 띠 | 경미 |
| N6 | uc12-packs 네 그림 모두 | 상세의 키·값 줄에서 값 열의 시작 x가 줄마다 다르다(다이제스트·Product·MIT·6 types가 서로 다른 곳에서 시작). `No declared drivers`와 `Type · …` 줄은 키·값 안쪽 여백 없이 구역 테에 붙는다. | 같은 열에 맞춘 값 | 들쭉날쭉한 값 열 | 경미 |
| N7 | uc12-packs en dark·light | 꺼진 [Allow] 곁 이유가 `Unavailable (Inspect the selected …`로 잘린다(ko는 전체). [Revoke permission]은 [Allow]+이유 묶음에 세로 가운데 맞춤이라 두 단추의 높이가 어긋난다. 전체 이유는 단추 툴팁에 있다. | 곁의 흐린 한 줄 이유(J10, FR-UXB-23) | 잘린 이유, 어긋난 단추 | 경미 |
| N8 | uc04-csv-table, uc04-csv-refused 네 그림 모두 | `Read-only`, `Cannot convert` 표시의 글이 테에 붙는다(안쪽 여백 0~1px). | 테 안쪽 여백 | 여백 없음 | 경미 |
| N9 | uc12-packs 네 그림 모두 | 같은 낱말 되풀이: `Types` 구역 아래 줄마다 `Type · can@1`, 툴바 `Packs` 바로 밑 목록 머리 `Packs`. (CSV `.hbt line 4`, `Slot → Slot · …`, 다이어그램 `Plan  Plan · …`는 C12, C14, C29에 적었다.) | 머리가 말한 것은 줄에서 빼기 | 되풀이 | 경미 |
| N10 | uc04-csv-table, uc04-csv-refused 네 그림 모두 | CSV 보기의 빵부스러기에 셋째 항목(지금 테스트)이 없다(`tests › boot.hbt`). 견본 m-csvno는 `tests › boot.hbt › Boot banner and current`. | 셋째 항목 | 둘뿐 | 경미 |

## 소유자의 세 지적
- **① 처음 켤 때 왼쪽의 벤치 단추:** 맡은 영역 밖(B)이다. 참고로 내 일곱 장면은 모두 왼쪽이 Project이고 벤치 단추 격자는 보이지 않는다.
- **② 같은 역할의 글이 같은 크기인가(가운데 보기 안):** 목록·트리·표의 행 글(단계 Rows, 검토 목록, 팩 목록·상세, 거부 표의 이유·세부)은 본문 단계로 맞춰졌다. 앞 표 C3의 15px 행은 없어졌다. 남은 어긋남은 셋이다.
  - 슬롯 카드 제목은 코드 글꼴·내용 크기(15)여서 곁의 본문 행보다 크다. step 제목처럼 코드가 아닌 글도 그렇다(J20 밖).
  - 줄 위치는 어디서나 보조 크기지만 색이 다르다. 다이어그램과 카드에서는 밝고, 단계 Rows와 CSV에서는 흐리다.
  - 단계 Timeline의 `Plan · Relative`와 창 레인 설명 두 줄은 본문 크기다. 견본에서 같은 역할(머리 힌트, Reading)은 보조 크기에 흐리다.
- **③ Ctrl+= / Ctrl+-:** 장면 그림에 확대한 상태가 없어서 그림으로는 확인하지 못했다. 코드에서 내 영역의 뷰는 글 크기를 키트의 단계(`metrics`)에서 받고 직접 정하지 않는다. 다만 키·값 줄의 키 칸 폭은 고정 px다: 키트 `section_row` 130px, CSV Details 90px, 단계 Details 64px. 줄 사이 간격과 안쪽 여백(10px, 4px)도 고정 px다(`hbs_ui/src/surface.rs` 288~318행). 그래서 확대해도 이 폭과 여백은 따라 커지지 않는다. ADR 0054 결정 5는 「간격도 따라 바뀐다」고 한다. 큰 크기에서 키 글이 칸보다 커져 넘거나 잘릴 수 있다(그림으로 확인 못 함. 키트 몫이라 A 영역과 겹친다).

## 정직성·어휘
- N2: 팩 상태 낱말 `(unverified)`가 잘려 확인되지 않은 팩이 「Product location」으로만 읽힌다(정직성 1·6, ux.md 522행 「허용되지 않은 팩을 허용된 팩처럼 보이지 않는다」). 아이콘은 ⚠다.
- C39: 팩 목록의 상태 낱말도 영어에서 `Product location (veri…`로 잘린다. 아이콘(ⓘ/⚠)으로는 구별되지만 고정 어휘가 온전히 보이지 않는다.
- N4: ko 화면에 번역되지 않은 `timeout`이 섞인다. 그 줄의 줄 위치도 없다.
- C32: 다이어그램 이름표에 `모름(이유)`가 온전히 보이는 것 자체는 정직하다. 다만 J16은 짧은 이름표 + 툴팁의 전체 `모름(이유)`를 정했다. 툴팁에 그 글이 있는지는 그림으로 확인하지 못했다.
- 고정 어휘 밖의 상태 문구는 찾지 못했다. `Cannot convert`/`변환할 수 없음`, `Unresolved`/`풀리지 않음`, `Not permitted`/`허용 안 됨`, `Product location (verified)`/`제품 자리(확인됨)`, `Unavailable (…)`/`쓸 수 없음(…)`, `Weaker observation`/`관측 약화`가 맞다. 없는 값을 0이나 통과로 보인 곳도 없었다(팩의 `0 drivers`는 아래 「확인하지 못한 것」).

## 확인하지 못한 것
- 툴팁, 호버, 「더 보기」 메뉴 내용, 팩의 설치 대화상자는 장면 그림에 없어서 보지 못했다(N2, N7, C18, C32의 툴팁에 전체 글이 있는지 포함). 코드로는 CSV 칸과 꺼진 단추에 툴팁이 있다.
- std 팩이 정말 드라이버 0개인지(`6 types · 0 drivers`, `No declared drivers`)는 확인하지 못했다. 견본은 드라이버 둘을 그렸다.
- 확대·축소 상태의 장면이 없어서 ③은 코드로만 봤다.
- 단계 카드 목록의 teardown 블록과 다이어그램의 teardown 줄 아래쪽은 스크롤 밖이라 보지 못했다.
- 크기와 색을 보려고 잘라 확대한 그림은 이 보고 파일과 같은 scratchpad의 `recompare\cropsC` 폴더에 있다(저장소와 worktree는 고치지 않았다).
