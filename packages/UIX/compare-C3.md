# 다시 대조 C. 가운데 보기
- 본 그림: 7개 × 4 (uc04-source, uc04-csv-table, uc04-csv-refused, uc05-steps, uc05-diagram, uc11-review, uc12-packs. 영어·한국어 × One Dark·One Light), 확대·축소 4장(uc04-source-en/ko-dark-zoom+4, -zoom-2). 견본은 full-m-source, -csv, -csvno, -steps, -steps-light, -diagram, -review, -packs. 판단에 g1 커밋 `46e83e37`의 코드(`hbs_view_source`, `hbs_view_steps`, `hbs_view_diagram`, `hbs_view_packs`, `hbs_view_review`, `hbs_ui::surface`, `hbs_shell::shell_subview`)를 함께 읽었다.
- 상태별: 고쳐짐 18 · 일부 18 · 그대로 1 · 나빠짐 0. 새 차이 14(주요 2 · 경미 12).

## 앞 표의 줄마다
| 줄 | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| C1 | 고쳐짐 | (`tests › boot.hbt`는 흐리고 지금 항목만 밝다. 두 테마 모두) | |
| C2 | 일부 | 팩(`Pack ID to permit`, `No declared drivers`, 타입 줄), 다이어그램 Selected, 검토의 글은 이제 구역 안쪽에서 시작한다. 남은 것: 다이어그램 머리 띠의 [Plan] 표시가 가운데 테에서 3px에 붙는다(견본 12px). 단계 Timeline의 `relative · 3 s`(ko `상대 · 3 s`)는 테에서 7px로, 같은 열의 다른 글(Timeline, probe, Window, Rows)보다 6px 왼쪽에서 시작한다. 검토의 머리와 조각 글은 테에서 7px다(견본 12px). | uc05-diagram, uc05-steps 네 그림 모두 |
| C5 | 일부 | CSV 표 머리는 굵어졌다. 줄 위치(카드 `Line 21`, 단계 Rows, 다이어그램, CSV `.hbt`)는 모두 보조 크기에 같은 흐린 색이 됐다. 남은 것: 슬롯 카드 제목(`call power_up`, `probe.connect`, `Start the target`)이 굵지 않다. 같은 칸의 블록 머리는 굵다. 코드(`cards.rs` 114행)에는 SEMIBOLD가 있지만 그림에는 나타나지 않는다. | uc05-steps 네 그림 |
| C12 | 고쳐짐 | (`.hbt` 열은 `line 4`, `lines 10–11`. Params 열이 넓어져 다 보인다) | |
| C13 | 일부 | 머리 글이 굵고, 머리 행에 세로 구분선이 생겼다. 남은 것: 본문 행에 세로 구분선이 없다(견본은 머리와 본문 모두에 있다). `#` 머리는 칸 왼쪽(x 279), 수는 칸 오른쪽(x 301~305)이라 여전히 어긋난다. 견본은 머리와 수가 같은 자리다. 거부 표의 머리도 같다. | uc04-csv-table, uc04-csv-refused 네 그림 모두 |
| C14 | 고쳐짐 | (머리 오른쪽 `Slot TC 1 · Sequence 1`. 되풀이 없음) | |
| C18 | 일부 | 한국어는 세부 열이 다 보인다. 영어는 세 행이 여전히 `the test title is not a decimal number above the one before (it is th…`, `the step title is … (it is th…`로 잘린다. 고른 행의 세부 전문은 표 아래 한 줄로 나온다(N5). 다만 이 그림에서 고른 1행은 처음부터 짧아서, 잘린 행의 전문은 그림 어디에도 없다. | uc04-csv-refused en dark·light |
| C19 | 일부 | 슬롯 제목(굵게)과 [Edit structure] ↑ ↓가 생겼다. 남은 것: 종류별 개수가 아이콘이 아니라 낱말(`Action 2 · expect 2 · within 1`)이고, 그 차례가 언어마다 다르다(ko `expect 2 · within 1 · 동작 2`). 카드의 개수(`▷2 Q2 □3 s`)와도 꼴이 다르다. [Plan]이 테 두른 표시가 아니라 맨 글 `Plan`/`계획`이고, 오른쪽 끝이 아니라 개수 바로 뒤에 있다. 한국어에서는 ↓만 둘째 줄로 넘어간다(N3). | uc05-steps 네 그림. 차례와 넘김은 ko dark·light |
| C20 | 고쳐짐 | (setup의 첫 카드 제목이 `call power_up`) | |
| C21 | 일부 | 제목이 UI 글꼴로 바뀌었다. `Line 21`은 흐린 보조 글이고, 종류 아이콘에 종류 색이 있다(▷ 파랑, 돋보기 초록). 미리보기는 테 두른 칸이 됐고, 개수 차례가 두 언어에서 같다. 남은 것: 제목이 굵지 않다(C5). 미리보기 칸 안이 견본과 다르다. `call power_up`, `probe.var`(wait) 카드는 빈 칸이다(견본의 Marker in RAM은 점선 상자). 동작만 있는 카드는 칸 왼쪽 끝에 눈금 하나뿐이다. `Start the target`은 흰 눈금 + 점선 + 가는 파란 선이다(견본은 빗금 + 초록 막대). 개수 차례는 ▷ Q □이다(견본 ▷ □ ⚗). 아이콘과 수 사이에 틈이 없다. | uc05-steps 네 그림 |
| C22 | 일부 | `Slots` 구역 머리가 없어졌고, 고른 카드는 바탕을 그대로 두고 테만 그린다. 남은 것: 카드 사이 간격이 여전히 고르지 않다. 행 높이가 6.8 rem로 고정이고 카드는 그 바닥에 붙는다(`cards.rs` 242행). 그래서 블록 머리가 없는 행은 위가 약 25px 비고, 머리가 있는 행은 0~1px다. setup 카드 셋 사이가 25px, `Start the target`과 다음 머리 사이가 1px다. | uc05-steps 네 그림 |
| C23 | 일부 | 눈금 0 s~3 s는 그대로 맞다. 남은 것: `relative · 3 s`(ko `상대 · 3 s`)가 구역 머리 오른쪽이 아니라 축 줄 왼쪽의 이름 칸에 있다. 크기는 보조인데 흐리지 않다(본문 색 #CFDDD7). 축 앞 빗금 칸이 없다. | uc05-steps 네 그림 |
| C24 | 일부 | window 레인이 Timeline 격자 안에 같은 축으로 들어왔다(C2-N5). 트랙이 열 폭의 약 70%다. 남은 것: 세 역할 레인이 같은 꼴(0 s 앞 흰 눈금 + 0~3 s 가는 파란 선)이라 동작, 관측, for가 갈리지 않는다(견본: probe는 눈금, uart와 main은 초록 막대). 레인 이름표가 선과 겹친다(N1). 창 레인이 막대가 아니라 가는 선이고, 끝에 `Anchor — 3 s` 칩이 선 위에 얹힌다. 창 끝의 점선 세로줄이 없다. | uc05-steps 네 그림 |
| C25 | 일부 | 뿌리 행이 빠져 평평한 5행이 됐다. 종류 아이콘과 요약(`expect uart.line`, `expect main.current`)도 생겼다. 남은 것: 비례 글꼴이다(견본은 고정폭. 같은 역할인 다이어그램 사슬은 내용 글꼴). 줄 위치가 오른쪽 열이 아니라 글 바로 뒤에 붙는다(`probe.reset Line 22`). 줄 구분선이 없다. | uc05-steps 네 그림 |
| C26 | 고쳐짐 | (□ window 표시, 줄 곁의 [Go to line], 흐린 Reading, 들여쓰기 없는 코드 칸, Rows 5. Where에 TC·Sequence가 없는 것은 이 파일에 CSV 대응이 없어서이고 정직하다) | |
| C28 | 일부 | 창 레인 이름이 짧은 `Window`/`창`이 됐다. 남은 것: ko Details의 Plan 값이 여전히 낱말 가운데서 넘어간다(`… (동작 지령부터 응` / `답까지)`). | uc05-steps ko dark·light |
| C29 | 일부 | [Plan]이 테 두른 표시가 됐다. 설명이 `Plan`을 되풀이하지 않고, `CHAIN`은 보조 대문자이며, 접기·펴기가 아이콘 단추 둘이 됐다. 남은 것: [Plan] 표시가 테에서 3px에 붙는다(견본 12px). 두 아이콘이 견본과 다르다. 「Expand all」은 chevron-down, 「Collapse all」은 오른쪽 패널 아이콘이고, 차례도 거꾸로다(N2). 축 앞 빗금은 여전히 머리 높이의 칸이 아니라 가는 빗금 줄이다. | uc05-diagram 네 그림 |
| C30 | 일부 | test 줄에 `test` 낱말이 생겼다. 남은 것: 블록 줄(setup, test, step)의 바탕이 명령 줄과 같다. 앱은 모두 #2F343E이고, 견본은 블록 줄 #2F343E, 명령 줄 #282C33이다. | uc05-diagram 네 그림 |
| C31 | 일부 | 줄 위치가 오른쪽 열의 흐린 보조 글이 되어 강조가 바로잡혔다(사슬 #ACB2BE, 줄 위치 #A7A9B2). 줄 구분선과 wait until 줄의 `Line 30`도 생겼다. 남은 것: 구문 색이 없다. `setup`만 보라색이다(견본은 test·step·call 키워드가 보라, 역할이 파랑, 값이 주황). 줄 높이가 28px다(견본 25). | uc05-diagram 네 그림 |
| C32 | 일부 | 이름표가 짧아지고(`Action`, `Wait up to 5 s`, ko `동작`, `최대 5 s 대기`) 흐려졌다. 남은 것: `Window · 3 s`(ko `창 · 3 s`)가 여전히 막대 끝에 틈 없이 붙는다. | uc05-diagram 네 그림 |
| C33 | 그대로 | 창 앞 구간이 빗금 칸이 아니다. 왼쪽 짧은 세로선과 위아래 두 줄 점선으로, 앞 표의 「1px 점선 테」와 같은 꼴이다. 견본은 줄 높이만 한 대각선 빗금 칸이다. | uc05-diagram 네 그림 |
| C34 | 고쳐짐 | (`Line 24`가 Selected 머리 오른쪽에 있다. 설명은 10px 안쪽에 있다. 범례는 머리 없이 7항목이고 `t:` 찌꺼기가 없다. 모르는 길이는 점선 상자다) | |
| C36 | 고쳐짐 | (조각 머리 오른쪽에 [Reject] [Accept]. 비교가 가운데 전체를 쓰고, 줄 번호는 `- 24` 꼴이다) | |
| C38 | 일부 | 상세 머리 제목(`std 0.7.1 · Product`)이 생겼다. [Allow]와 [Revoke permission]은 같은 줄에 같은 높이다. 남은 것: 툴바의 `Packs`(ko `팩`)가 여전히 오른쪽 테가 있는 밝은 칸, 곧 탭 모양으로 그려진다(견본은 툴바 위의 맨 글). | uc12-packs 네 그림 |
| C39 | 고쳐짐 | (영어도 상태 전체가 보인다. 이름 판이 보이고, 자리는 흐린 보조 글이며, 목록 머리 `Packs`가 없어졌다. 되풀이는 N12) | |
| C40 | 고쳐짐 | (제목, Digest 키, 값 열 맞춤, Permission 키·값, Contents `6 types · 0 drivers · 68 commands · 5 twins`) | |
| C42 | 고쳐짐 | 판정 J42대로 오른쪽이 Conversation이다. | |
| C2-N1 | 고쳐짐 | (두 `›`가 같은 높이) | |
| C2-N2 | 일부 | 그림: 영어 두 장 모두 `⚠ example Product location (unverified)` 전체가 보인다(ko는 `제품 자리(미검증)`). 코드: 팩 이름은 줄어드는 라벨이고 상태 낱말은 줄지 않는 칸이라(`view.rs` 326~343행), 표시 안에서 줄어드는 차례는 J34대로다. 남은 것(코드로 본 것): 도구 줄의 내용 칸 전체가 `overflow_hidden`이고(`shell_subview.rs` 178~184행, `view.rs` 219행), 빵부스러기 칸이 폭의 36%를 지킨다(`view.rs` 261행). 그래서 더 좁아지면 상태 낱말이 줄 오른쪽 끝에서 말줄임표 없이 잘린다. 확대 +4의 영어에서 미검증 팩이면 계산상 20~30px가 모자라 `(unverified)`의 끝이 잘린다. 이 상태의 그림이나 시험은 없다. | uc04-csv-table en dark·light(그림), 코드 |
| C2-N3 | 고쳐짐 | (오류와 경고 수만 늘 보이고, 풀리지 않음은 전용 아이콘이다. 보기 고르기와는 약 8px 떨어졌다. 팩 아이콘의 새 문제는 N4) | |
| C2-N4 | 고쳐짐 | (`Line 30`/`30줄`, ko 이름표 `최대 5 s 대기`. 영어 섞임 없음) | |
| C2-N5 | 고쳐짐 | (창 레인이 같은 축, 같은 격자에 있다) | |
| C2-N6 | 일부 | Digest, Pack location, License, Contents의 값이 x 768에 맞춰졌다. 남은 것: Permission 값(`ⓘ Product location (verified)`)만 x 775에서 시작해 7px 안쪽으로 들어간다. | uc12-packs 네 그림(en·ko 같은 자리) |
| C2-N7 | 고쳐짐 | (같은 줄, 같은 높이. 이유는 아래 전체 폭에 흐린 보조 글로 있다) | |
| C2-N8 | 고쳐짐 | (`Read-only`, `Cannot convert` 안쪽 여백 약 8px) | |
| C2-N9 | 고쳐짐 | (`Type ·` 없음, 목록 머리 `Packs` 없음. 툴바 `Packs`의 모양은 C38) | |
| C2-N10 | 고쳐짐 | (CSV 두 장면 모두 셋째 항목이 있다: `tests › action-event.hbt › 1`, `tests › boot.hbt › Boot banner and current`) | |

## 새 차이
| 번호 | 장면 | 무엇 | 견본 | 앱 | 심각도(주요·경미) |
|---|---|---|---|---|---|
| N1 | uc05-steps 네 그림 | Timeline 역할 레인의 이름표(`reset · go`, `line`, `current`)가 레인 선 위에 그려져, 선이 글자 가운데를 가로지른다. 지운 글처럼 보인다. | 표지 곁이나 위의 이름표. 선과 겹치지 않는다 | 선이 지나가는 이름표 | 주요 |
| N2 | uc05-diagram 네 그림 | 머리 띠의 「Collapse all」 단추 아이콘이 오른쪽 패널을 여닫는 아이콘과 같은 `panel-right.svg`다(`hbs_view_diagram/src/view.rs` 960~964행, `Icon::Right`). 「Expand all」은 chevron-down이고, 두 단추의 차례가 견본과 거꾸로다. 툴팁 없이는 패널 단추로 읽힌다. | Collapse all(`out`), Expand all(`into`)의 화살표 아이콘, 이 차례 | chevron-down, panel-right | 주요 |
| N3 | uc05-steps ko dark·light | 가운데 열 머리가 한 줄에 다 들어가지 않아 ↓ 단추만 둘째 줄로 넘어간다(`… 계획 [구조 편집] ↑` / `↓`). 영어는 제목 줄과 단추 줄로 나뉘어, 두 언어의 머리 짜임이 다르다. | 제목 줄 + 단추 줄 | ↑와 ↓가 다른 줄에 있다 | 경미 |
| N4 | 도구 줄이 있는 장면(uc04-source, uc04-csv-table, uc04-csv-refused, uc05-steps, uc05-diagram) 네 그림 | 팩 상태 아이콘이 진단 수 바로 뒤에 수 사이 간격(4px)으로 붙어, 진단 수의 하나처럼 읽힌다. 확인된 팩의 ⓘ는 정보 진단 수와 같은 아이콘이라(`DiagnosticKind::Hint` → `Icon::Info`, 팩은 `language.rs` 205행) 수가 빠진 진단처럼 보인다. 미검증 팩의 ⚠는 바로 앞의 `⚠ 0`과 같은 아이콘이다(`⚠ 0 ⚠ example …`). | 견본에는 팩 상태가 없다. J14는 진단 수와 팩 상태를 다른 항목으로 둔다 | 수의 무리와 갈리지 않는 팩 아이콘 | 경미 |
| N5 | uc04-csv-refused 네 그림 | 고른 행의 세부 전문이 표 마지막 행 바로 밑에, 이름표도 여백도 없이 본문 크기·본문 색의 한 줄로 붙는다(`this kind of line has no CSV form`). | 견본에 없다. J9: 흐린 보조 글로 짧게, 전체는 툴팁이나 Details | 본문 크기의 맨 줄 | 경미 |
| N6 | uc04-csv-refused en dark·light | 세부 열에서 한 행만 대문자로 시작한다(`No CSV description cell for this comment`. 나머지는 소문자). | J34: 영어 이유 글은 소문자로 시작한다 | 섞임 | 경미 |
| N7 | uc04-csv-table 네 그림 | Details의 `line 4` 코드 칸이 원문 들여쓰기를 그대로 둬 `input.write`가 4칸 오른쪽으로 밀린다(`test_format.rs` 559행 `row.source`). 단계 Details의 같은 문제는 C26에서 고쳐졌다. | 코드 칸 왼쪽에서 시작하고 상대 들여쓰기만 둔다 | 4칸 밀림 | 경미 |
| N8 | uc05-diagram ko dark·light | Selected 설명이 낱말 가운데서 넘어간다(`… (동작 지령부터 응` / `답까지)`). C28과 같은 꼴이다. | 낱말 단위 줄바꿈 | 낱말 가운데서 넘김 | 경미 |
| N9 | uc05-diagram 네 그림 | `expect uart.line contains …` 줄(창 안의 관측)에 표지가 없다. 범례에는 `Inside window`가 있는데 이 꼴을 쓰는 줄이 하나도 없다. | 창 길이의 가는 선 + `inside the window` | 빈 줄 | 경미 |
| N10 | uc05-diagram 네 그림 | 사슬 들여쓰기가 깊이마다 약 7px라(test x 285, step 292, 명령 299, within 305, expect 313) 깊이가 잘 갈리지 않는다. | 깊이마다 약 16px | 약 7px | 경미 |
| N11 | uc11-review 네 그림 | 파일 줄 `tests/boot.hbt · Lines 24 → 24`와 바로 아래 조각 머리 `Lines 24 → 24`(ko `줄 24 → 24`)가 같은 글을 되풀이한다. 한 줄만 바뀌었는데 꼴이 `Lines 24 → 24`다. | 파일 줄은 이름만, 조각 머리는 `line 24` | 되풀이 | 경미 |
| N12 | uc12-packs 네 그림 | 목록 행에서 자리와 상태가 같은 낱말을 나란히 되풀이한다: `Product ⓘ Product location (verified)`(ko `제품 ⓘ 제품 자리(확인됨)`). 행 앞의 팩 아이콘이 없다. | 팩 아이콘 + 이름 판 + 이름 곁의 자리 … 오른쪽 상태 | 자리가 상태 바로 앞에 있다 | 경미 |
| N13 | uc12-packs 네 그림 | 상세 맨 아래 줄 `ⓘ Inspect the folder for capability verification, run lines, interpreter and files`(ko `능력별 검증 수준·실행 줄·인터프리터·파일은 폴더 검사로 봄`)가 본문 크기·본문 색이다. | 견본에 없다. J9: 흐린 보조 한 줄 | 본문 글 | 경미 |
| N14 | uc12-packs 네 그림 | 상세의 키·값 줄(Digest~Contents)에 구역 머리도 구역 테도 없다. 같은 열의 Drivers와 Types에는 머리 띠가 있다. | `Pack` 구역 머리 아래에 Contents, License | 머리 없는 키·값 줄 | 경미 |

## 소유자의 세 지적
- **① 처음 켤 때 왼쪽의 벤치 단추:** 맡은 영역 밖(B)이다. 내 28장은 모두 왼쪽이 Project이고, 벤치 단추 격자는 보이지 않는다.
- **② 같은 역할의 글이 같은 크기인가(가운데 보기 안):**
  - 고쳐진 것: 줄 위치는 카드, 단계 Rows, 다이어그램, CSV `.hbt` 열에서 모두 보조 크기에 같은 흐린 색(#9CA2A8~#A7A9B2)이다. 앞 표의 「보기마다 색이 다름」이 풀렸다. 카드 제목은 코드 글꼴 15가 아니라 UI 본문 크기다. 단계 머리의 개수와 Details의 Reading은 보조 크기에 흐리다. 목록·표 행(거부 표, 팩 목록과 타입, 단계 Rows)은 본문 단계다.
  - 남은 것은 셋이다.
    - 카드 제목이 굵지 않아, 같은 칸의 블록 머리(굵음)와의 위계가 견본과 다르다(C5).
    - 같은 「명령 줄 요약」인데 단계 Rows는 UI 비례 글꼴의 본문이고, 다이어그램 사슬은 내용 글꼴이다. J20의 목록에는 다이어그램 사슬만 있어서, 단계 Rows를 거기에 넣을지 판단이 필요하다(C25).
    - 보조 설명 줄의 색과 크기가 제각각이다: Timeline `relative · 3 s`(보조 크기, 본문 색), 팩 맨 아래의 안내(본문, N13), 거부 표 아래의 전문(본문, N5). 견본에서 같은 역할의 글(머리 힌트, Reading)은 보조 크기에 흐리다.
- **③ Ctrl+= / Ctrl+-(uc04-source 확대·축소 4장):**
  - 함께 커지고 작아지는 것: 문서 탭의 높이와 글. 도구 줄 높이(−2 약 24, 기본 28, +4 약 36px). 빵부스러기와 꺾쇠. 진단 수의 아이콘과 수. 팩 ⓘ. 보기 고르기 칸과 ▷. 거터의 줄번호, 칸 폭, 번호와 글 사이. 거터 표지(중단점 점 약 4 → 5 → 6px, 현재 줄 표지). 편집기의 글과 줄 높이(약 19.5 → 22.5 → 28.7px).
  - 도구 줄은 +4와 −2 모두 한 줄에 들어가고, 겹침이나 넘침이 없다(en·ko). +4에서는 지금 항목이 `Boot banner and cu…`로 말줄임된다. 견본의 crumbs도 넘치면 잘리므로 차이로 세지 않았다. −2에서는 팩 ⓘ와 `.hbt` 칸 사이가 약 4px로 좁다.
  - 고정 px로 남은 것(코드): 맡은 뷰의 고정 px는 1px 선뿐이다. 키·값의 키 칸 130·90·64px는 `section_row_with_label_width` 안에서 `scaled_px`로 비례한다. 다이어그램 띠·범례 여백, 팩 허용 줄 여백, CSV 머리 힌트 자리도 `scaled_px`이고, 카드 행 높이는 rem이다.
  - 확대 장면이 원문뿐이라 CSV, 단계, 다이어그램, 검토, 팩의 확대 모습은 그림으로 보지 못했다. C2-N2의 상태 낱말 잘림은 확대했을 때 생길 수 있다(위 C2-N2, 아래 「정직성·어휘」).

## 정직성·어휘
- **C2-N2:** 기본 크기의 그림에서는 미검증 팩의 상태 낱말이 온전히 보인다. 그러나 도구 줄의 내용 칸이 넘침을 잘라내고, 빵부스러기가 폭의 36%를 지킨다. 그래서 좁은 폭(확대 +4의 영어 등)에서는 `(unverified)`가 오른쪽 끝에서 말줄임표 없이 잘릴 수 있다(J34: 상태 낱말은 잘리지 않는다). 이 상태의 그림과 시험이 없다.
- **N4:** 확인된 팩의 ⓘ가 정보 진단 수와 같은 아이콘이고 수의 무리에 붙어 있어, 「정보 진단이 있다」로 잘못 읽힐 수 있다.
- **CSV 거부 표의 `Unresolved`(판단 요청):** 22행 `probe.reset mode=halt`의 사유가 `Unresolved`(ko `풀리지 않음`)이고 세부는 `reset` 한 낱말이다. 같은 문서의 도구 줄과 상태 표시줄은 `⊗ 0 ⚠ 0`이고, 풀리지 않음 수는 없다. 거부 사유는 CSV 변환기의 대응 축이다(`csv_grid.rs` 152행 `Reason::Unresolved`). 진단 축과 뜻이 다른데 같은 고정 낱말을 쓰고, `reset`만으로는 무엇이 풀리지 않았는지(CSV 명령 대응인지) 말하지 않는다.
- **N6:** 영어 이유 글의 첫 글자가 섞여 있다(J34).
- **확인한 것:**
  - 검토의 [Accept all]/[모두 수락]이 꺼져 있다(견본은 켜진 주 단추). 코드상 이유 `Unavailable (no individually unconfirmed, eligible fragments)`가 툴팁에 있고, 그 원인인 `⚠ Weaker observation`/`관측 약화`가 조각에 보인다. J10대로라 차이로 세지 않았다.
  - 단계 Details의 Where에 TC·Sequence가 없는 것은 이 파일에 CSV 대응이 없어서다(C26). 지어내지 않았다.
- 고정 어휘 밖의 상태 문구는 찾지 못했다. `Cannot convert`/`변환할 수 없음`, `Unresolved`/`풀리지 않음`, `Not permitted`/`허용 안 됨`, `Product location (verified|unverified)`/`제품 자리(확인됨|미검증)`, `Unavailable (…)`/`쓸 수 없음(…)`, `Weaker observation`/`관측 약화`, `Unknown (device action)`/`모름(장비 동작)`, 위치 낱말 `Plan`/`계획`이 맞다.
- 없는 값을 0이나 통과로 보인 곳은 없었다. 팩의 `0 drivers`/`No declared drivers`는 `packs/std/pack.toml`에 드라이버 선언이 없으니 사실이다(앞 표의 「확인하지 못한 것」이 풀렸다).

## 확인하지 못한 것
- 툴팁, 호버, 「더 보기」 메뉴, 팩 설치 대화상자는 장면 그림에 없다. 거부 표 세부의 전문 툴팁(C18), 다이어그램 표지 툴팁의 `모름(이유)` 전체(C32), [Accept all]의 이유, N2 단추의 툴팁이 여기에 든다.
- C2-N2의 좁은 폭 동작은 그림도 시험도 없다. 위의 20~30px는 +4 그림에서 잰 폭과 보조 글 크기로 어림한 값이다.
- 확대·축소 장면이 uc04-source뿐이라, 다른 가운데 보기(CSV, 단계, 다이어그램, 검토, 팩)의 ③은 코드로만 봤다.
- 단계 카드 목록의 teardown 블록과 다이어그램의 teardown 줄 아래쪽은 스크롤 밖이라 보지 못했다.
- 측정용으로 잘라 확대한 그림은 이 보고 파일과 같은 scratchpad의 `recompare\C3crops` 폴더에 있다. 저장소와 worktree는 고치지 않았다.
