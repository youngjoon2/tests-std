# 다시 대조 D. 아래 패널과 실행 설정
- 본 그림: 5개 × 4 (uc07-debug, uc08-results, uc10-monitor, uc04-problems, uc06-run-settings). 그 밖에 아래 영역만 본 장면 7개: uc01-welcome, uc03-project, uc04-source, uc04-csv-table, uc09-bench, uc09-dut-form은 영어·One Dark로 보고 uc09-dut-form은 한국어·One Light로도 봤다. 나머지 장면은 아래 영역의 화소를 uc07-debug와 견줬고, 차이가 0~2%여서 같은 Run and debug 패널로 봤다.
- 견본: full-m-source(Run and debug), full-m-results, full-m-monitor, full-m-problems, full-m-run과 `ui-mock.html` 931-1042행.
- 글자 크기는 같은 낱말의 잉크 폭을 화소로 재서 견줬다(예: `Simulation`은 견본 58 px, 앱 이력 행 58 px). 확대 조각과 잰 값은 스크래치패드의 `recompare\D2crops\`에 있다. 읽기에만 쓴 것이다.
- 코드는 `D:\hbstudio-wt\g1`(f3ccf398)를 읽기만 했다.

## 앞 표의 줄마다
| 줄 | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| D1 | 고쳐짐 | 대문자, 흐린 보조 단계(`RUN AND DEBUG` 폭이 견본과 같음). 한국어는 `실행·디버그`, `결과`, `모니터`, `문제` | uc04/06/07/08/10 전부 |
| D2 | 고쳐짐 | 도구가 머리 오른쪽에 있다. Problems는 [Open documents\|Project][Check project] | 같음 |
| D3 | 고쳐짐 | ×가 없고 `…`가 있다. `Delete selected record`는 더 보기 메뉴로 갔다(코드 `assembly_headers.rs`) | 같음 |
| D4 | 고쳐짐 | 실행 도구와 기록 걷기 도구는 아이콘 단추다. 글 단추는 견본에도 있는 Failures only와 Export뿐이다 | uc07, uc08 |
| D5 | 일부 | 아직 패널이나 칸 가장자리(왼쪽 여백 0)에 붙은 맨 글: 결과의 위치 줄 `Record · Simulation · event 2 · …`, Run의 DUT profiles 행 `ecu_a.dut.toml`(`No DUT profile selected`), Inspect 탭 안의 `No halt inspection`과 읽기 표, 모니터의 `Manual` 이름표와 `Unavailable (No manual operation…)` 줄, 실행 설정의 `Target` 행. 견본은 모든 글이 10px 들어가 있다 | uc08, uc07, uc01, uc06, uc10 ×4 |
| D6 | 일부 | 머리의 칩은 보조 크기다(견본과 같은 폭). 남은 것 둘. ① Inspect 탭 안에 전체 폭 색 띠가 다섯 줄 있다(`Running · Test …`, `Running · step …`, `No held resources`, `Target state …`, `Armed observer …`). ② Run 구역의 Kind·State 값이 바탕을 깐 보조 크기 칩이라 키(본문)보다 작다. 견본은 값이 본문 크기의 맨 글이다 | uc07 ×4 |
| D7 | 고쳐짐 | 트리 행이 본문 12.25다. 이력 행 `Simulation` 58 px = 결과 나무 57 = 견본 58. 한국어 `시뮬레이션`은 이력 53 = 나무 53 | uc08 ×4, uc04-problems |
| D8 | 고쳐짐 | 왼쪽 270, 오른쪽 290, 아래 250(견본과 같음) | uc07/08/10 |
| D9 | 고쳐짐 | `00:00 UTC · Simulation · board_a` + 결과 칩(J12대로). 앞의 기록 상태 아이콘은 ux.md 496의 요구다. 시각이 견본처럼 흐리지 않은 것만 다르다 | uc08 ×4 |
| D10 | 고쳐짐 | `⊗ 1 failed`, `✓ 2 passed`, `⚠ stopped`(한국어 `실패 1`, `통과 2`, `정지 완료`). 보조 크기이고 아이콘과 낱말이 있다 | uc08 ×4 |
| D11 | 고쳐짐 | ⌄로 접히는 나무이고 evidence가 들여져 있다 | uc08 ×4 |
| D12 | 일부 | Details 구역은 생겼다(키 `Record`, `Evidence`). 그 아래는 옛 머리 줄이 이어 붙인 한 줄로 남았다(`ⓘ Simulation run · 00000001 · Record · 20260101T000000Z UTC · Simulation · D:…`, 폴더 절대 경로가 보임). 원천·DUT·시험 파일·고름·플래그·드라이버 검증 수준의 키·값 줄이 아니다(J12). Details가 열 높이의 38%를 차지해서 나무가 4.5행만 보인다 | uc08 ×4 |
| D13 | 일부 | `ⓘ Evidence · on` 바로 뒤에 흐린 `Virtual · 0..0 ns`가 붙는다. 시각이 오른쪽 열에 있지 않다(J12). 견본은 흐린 `evidence` + 확인 글 + 오른쪽 끝의 시각이다 | uc08 ×4 |
| D14 | 일부 | 덧붙임은 보조 크기로 흐리다(크기는 고쳐짐). 내용은 `rails.hbt · Line 4 · Document is not open`이고 `Document is no…`로 잘린다. 견본은 `line 28`뿐이다 | uc08 ×4 |
| D15 | 고쳐짐 | 실패는 빨간 ⊗, 통과는 초록 ✓이다. 견본의 통과 아이콘은 플라스크다(경미) | uc08 ×4 |
| D16 | 고쳐짐 | 구역 머리가 없어지고 330px 열과 구분선만 남았다 | uc08 ×4 |
| D17 | 고쳐짐 | 끝이 `· No recorded frame`이고 매달린 `·`는 없다. 줄 자체는 여백 0이다(D5) | uc08 ×4 |
| D18 | 고쳐짐 | 한 줄이다: [Failures only] ↑ ↓ [Export] + 기록 걷기 7개 + `…`. 영어판도 넘치지 않는다. 구분선은 N4에 적었다 | uc08 ×4 |
| D19 | 그대로 | `☰ Export`. 아이콘이 앞이고, 폭이 약 223px로 펼친 목록 폭이고, ⌄가 없다. 견본은 글에 맞춘 `Export ⌄`다 | uc08 ×4 |
| D20 | 고쳐짐 | 머리의 아이콘: ▷ ‖(꺼짐) ↷ ↓ ↑ □ ↻(꺼짐) + 칩 + `…`. Start, Extend pause, Show results는 도구 줄에서 빠졌다(Extend pause는 정해진 시간의 정지가 없을 때 더 보기에 꺼진 채 있다. 코드). 구분선은 N4에 적었다 | uc07 ×4 |
| D21 | 고쳐짐 | 이름표에 이유가 붙지 않는다. 이유는 `disabled_reason`의 툴팁이다(코드. 툴팁은 그림으로 못 봄) | uc07 |
| D22 | 일부 | 노란 칩이 머리로 왔다. 글은 `Paused · Breakpoint · Execution position · boot.hbt · Line 25`로 길다. J13은 `Paused · Breakpoint` + 줄이다 | uc07 ×4 |
| D23 | 일부 | Run 구역이 키·값 줄이다. 남은 차이 셋. Kind가 `ⓘ Simulation run` 칩이고 DUT(`· ecu_a`)가 없다. State가 칩이다. 셋째 줄 값 `Observation time · 840 ms · Virtual clock`이 키를 되풀이하고 두 줄로 넘어간다(N1). 견본은 `Simulation run · ecu_a` / `Paused (breakpoint)` / `0.84 s`다 | uc07 ×4 |
| D24 | 일부 | DUT profiles 구역은 생겼다. 행은 `ecu_a.dut.toml` 하나가 구역 왼쪽 가장자리에 붙어 있고 프로필마다의 상태와 `1 / 2`가 없다. 견본은 `ecu_a Running` / `ecu_b Not run yet`과 `1 / 2`다 | uc07 ×4, uc01, uc06 |
| D25 | 일부 | [Inspect \| Breakpoints 2 \| Output] 탭이 생겼고 따로 된 Output 패널이 없어졌다(상태 표시줄 아이콘이 견본처럼 6개). 모양이 다르다: 탭이 테두리 있는 나뉜 고르기 단추이고 띠 전체에 바탕을 깔았다. One Light에서는 탭 오른쪽이 짙은 회색 덩어리로 보인다. 견본은 바탕 없는 글 탭과 강조색 밑줄이다 | uc07 ×4, uc06 en-light |
| D26 | 일부 | 열 다섯(Reading, Value, Origin, Source, Clock)의 표가 생겼다. 남은 것. 머리가 본문 크기의 본문 색이고 밑줄이 없다(`Reading` 44 px, 견본 40 px 흐림). 칸 안쪽 여백이 없어 표가 탭 가장자리에 붙는다. 행 높이가 약 16px로 견본(약 27px)보다 빽빽하다. 열이 똑같은 폭이라 영어판 Clock이 `Virtual · 800 ms..8…`로 잘린다. 표 위아래에 띠 다섯 줄이 남았다(D6). 견본은 표만 있고 모르는 값은 칸 안의 흐린 `unknown`이다 | uc07 ×4 |
| D27 | 그대로 | `Running · Test · Boot banner and current · boot.hbt · Line 17`과 `Running · step · …`가 Inspect 탭 맨 위에 info 띠로 있다 | uc07 ×4 |
| D28 | 일부 | 칩 `ⓘ Simulation run example · Running`이 머리로 왔고 보조 크기다. 칩이 바탕을 깐 info 모양이다(견본은 테두리 칩). 견본의 흐린 `Effect class: read`가 없다 | uc10 ×4 |
| D29 | 고쳐짐 | 머리가 보조 크기로 흐리고(`Role.read.field` 70 px, 견본 72) 아래에 선이 있다 | uc10 ×4 |
| D30 | 고쳐짐 | 행마다 아래 선, 행 높이 28px | uc10 ×4 |
| D31 | 고쳐짐 | 값이 코드 글꼴이고 글에 따옴표가 있다(`"closed"`). 잘림은 N10에 적었다 | uc10 ×4 |
| D32 | 고쳐짐 | `Virtual · 800 ms..840 ms`, 나이 `820 ms`. 사람이 읽는 단위와 시계 이름이 있다 | uc10 ×4 |
| D33 | 고쳐짐 | main.current와 main.voltage 행에 띠 그래프가 있다 | uc10 ×4 |
| D34 | 일부 | `Disconnected` 띠는 없어졌다. 남은 것: `Manual`이 맨 왼쪽(여백 0)에 있고, 이름표 `Role`/`Member`가 위에 붙은 빈 콤보 둘이 있고, 꺼진 글 단추 넷 [Read][Verb][Manual request][Enter manual session limit]이 있고, 이유 `Unavailable (No manual operation in a simulation session)`가 본문 크기의 맨 줄로 바닥에 있다(J9는 흐린 보조 한 줄). 견본은 한 줄 `Manual [main ⌄][set ⌄][voltage 12 V][limit 2 A][Send]`다 | uc10 ×4 |
| D35 | 고쳐짐 | `⌄ 🗋 tests/diagnostic.hbt`는 상대 경로이고 오른쪽에 개수 `1`이 있다 | uc04-problems ×4 |
| D36 | 일부 | 요약 행이 `Text · 0`, `Registry · 1`, `DUT profile and bench · ecu_a.dut.toml · 0`으로 짧아졌다(전체는 툴팁, 영어판 잘림 없음). 견본에 없는 행 셋이 남았고 아이콘 문제가 있다(N5) | uc04-problems ×4 |
| D37 | 일부 | 심각도·층·kind가 행에서 빠졌다(툴팁). 강조가 견본과 거꾸로다: 위치 `5:8`이 본문 크기의 본문 색이고 메시지가 보조 크기로 흐리다. 견본은 흐린 `26:57`(52px 칸) + 본문 크기의 메시지다. 같은 메시지가 바로 위 편집기 띠에서는 본문 크기다 | uc04-problems ×4 |
| D38 | 고쳐짐 | 약 673px, 위에서 60px. 머리 줄(굵은 본문 제목, 아래 선, 닫기)과 안쪽 여백이 있고 뒤를 어둡게 하는 막이 있다. 남은 작은 차이는 N8, N9에 적었다 | uc06 ×4 |
| D39 | 고쳐짐 | info 띠와 절대 경로 행이 없어졌다. 나뉜 고르기 [Simulation\|Bench] 옆에 Warning 라벨 `⚠ Unavailable (no connected bench)`가 있다(J24) | uc06 ×4 |
| D40 | 일부 | Tests 구역에 `1 of 8 files chosen`, 파일 체크, 시험 제목, 범위 고르기가 있고 스크롤 막대가 보인다(J24). 남은 것: 시험 제목이 오른쪽 끝에 붙고 본문 색이다(견본은 이름 곁의 흐린 글). Target이 Tests보다 위에 있는 차례는 N6에 적었다 | uc06 ×4 |
| D41 | 일부 | 켜짐과 꺼짐이 모두 네모라 모양은 맞다. 켜진 네모가 테두리 + 작은 ✓이고 채워지지 않았다. 견본은 주 색으로 채운 네모와 흰 ✓다 | uc06 ×4 |
| D42 | 고쳐짐(코드로만) | 키트 Toggle과 흐린 한 줄 설명이 있다(`settings.rs` 1645-1710). 그림에서는 접힌 아래라 보이지 않는다 | uc06(그림 밖) |
| D43 | 일부(코드로만) | Image 행에 [Browse…]가 생겼다. DUT profiles는 여전히 프로필마다 체크 행 하나다(`Row::Profile`). 견본은 한 줄의 체크 둘과 `One run per profile`이다 | uc06(그림 밖) |
| D44 | 고쳐짐 | 왼쪽 흐린 `No documents to save`, 오른쪽 [Cancel][Run]. 안쪽 여백이 있다 | uc06 ×4 |
| D45 | 고쳐짐 | 실행 패널은 `ecu_a.dut.toml`, 실행 설정은 `tests/boot.hbt`로 보인다(`/`) | uc06, uc07 |
| D46 | 일부 | 트리·목록 행이 본문이고(키트가 `body_size`), 패널 제목·표 머리(모니터)·칩이 보조, `Run setup` 제목이 굵은 본문이다. 남은 것: Inspect 표 머리가 본문(모니터 표 머리는 보조), Run 구역의 값 칩이 보조(키는 본문), Problems의 메시지가 보조(편집기 띠는 본문), 모니터의 이유 줄이 본문 맨 글. 값 칸의 내용 글꼴 15는 J20대로다 | uc07, uc10, uc04-problems |
| D47 | 일부 | 앞의 언어별 문제(영어판 결과 도구 두 줄, Problems 셋째 행 잘림)와 상태 표시줄의 `· Unavailable (Running)`은 없어졌다. 새로 생긴 것: 영어판에서만 Kind 칩이 두 줄로 넘어간다(N2). 한국어판에서만 `관찰 시각 · 840 ms · 가`/`상 시계`처럼 낱말 가운데서 줄이 바뀐다(N1). 영어판에서만 Inspect의 Clock 열이 잘린다. 테마에서만 생기는 것은 N8과 D25(One Light의 탭 띠)다 | 각 줄의 그림 |

## 새 차이
| 번호 | 장면 | 무엇 | 견본 | 앱 | 심각도(주요·경미) |
|---|---|---|---|---|---|
| N1 | uc07 ×4 | Run 구역 셋째 줄의 값 | `Engine clock` / `0.84 s` | 키 `Observation time`의 값이 `Observation time · 840 ms · Virtual clock`이라 키를 되풀이하고 두 줄로 넘어간다. 한국어는 `가`/`상 시계`로 낱말 가운데서 끊긴다 | 경미 |
| N2 | uc06, uc04-csv-table, uc04-csv-refused, uc09-bench, uc09-dut-form(영어 둘) | 실행이 없을 때의 Kind 칩 | 한 줄 값 | `ⓘ Target · Simulation` / `run`. 칩 안에서 두 줄로 넘어가 행이 높아진다. 한국어는 한 줄이다 | 경미 |
| N3 | uc08 ×4(그리고 uc07) | 같은 모양의 화살표 두 쌍 | 이전·다음 실패와 Step In·Out이 서로 다른 아이콘이다(막대 붙은 화살표) | 결과 머리에 ↑ ↓(이전·다음 실패)와 ↓ ↑(Step In·Step Out)가 같은 줄에 있어 툴팁으로만 구분된다. 실행 머리의 Step In·Out도 맨 ↓ ↑다 | 경미 |
| N4 | uc07, uc08 ×4 | 도구 무리 사이의 구분선 | 실행: Step Out \| Stop, Rerun \| 칩 사이에 세로선이 있다. 결과: Export 앞에 세로선이 있다 | 실행 머리에는 구분선이 없다. 결과의 기록 걷기 묶음 앞 선(`border_l_1`)은 Export 단추의 오른쪽 테두리에 붙어 따로 보이지 않는다(J12의 「구분선 다음에」) | 경미 |
| N5 | uc04-problems ×4 | 층 요약 행의 아이콘 | 요약 행 없음 | 세 행 모두 ✓(`Icon::Success`, 신선도 `현재`의 아이콘)이고 낱말 `Current`는 생략했다. 그래서 풀리지 않은 진단이 하나 있는 `Registry · 1`에도 ✓가 붙어 통과처럼 읽힌다. 아이콘에 낱말이 없다(ux.md 409). 아래 「정직성·어휘」 1 | 주요 |
| N6 | uc06 ×4 | 실행 설정의 Target 구역 | 구역 `Target and profiles` 안에 Target 행, DUT profiles, Image가 있고 차례는 Tests → Target and profiles → Options다 | 구역 머리 `Target` 아래의 행 `Target [Simulation\|Bench]`이 구역 테두리 밖에 있다. 여백이 0이고 낱말 `Target`이 두 번 나온다. 차례는 Target → Tests → Options → DUT profiles → Image다 | 경미 |
| N7 | uc06 ×4 | 범위 고르기의 모양 | (견본에 없음) | 하나만 고를 수 있는 범위(File / Test / Tag / Test at cursor)가 체크 네모로 그려진다. 고른 행에 ✓와 `Selected`가 함께 있다 | 경미 |
| N8 | uc06 en-light, ko-light | 대화상자 뒤의 막 | One Light는 `rgba(20,22,30,.18)`이라 바탕 235가 약 196이 된다 | 170까지 어두워진다(One Dark는 47→34로 견본과 같다) | 경미 |
| N9 | uc06 ×4 | 머리의 닫기 | 아이콘 ×만 있고 Esc는 툴팁(`Close  Esc`)이다 | `✕ Esc` 글이 보인다 | 경미 |
| N10 | uc10 ×4 | 모니터의 좁은 열 | `"BOOT ecu_a"`, `commanded`가 온전히 보인다 | Value 열의 `"BOOT ecu…"`, Origin 열의 `Setpoint readb…`가 잘린다. Strip 열은 비어 있고 넓다 | 경미 |

## 소유자의 세 지적
1. **처음 켤 때 왼쪽의 벤치 단추.** 왼쪽 패널은 내 영역이 아니다(B). 아래 영역만 보면 uc01-welcome에서 처음 켠 배치가 J26대로다: 왼쪽 Project, 오른쪽 Command, 아래 Run and debug. 아래 Run and debug에는 단추 격자가 없다.
2. **Run history의 글만 큰 것.** 고쳐졌다. 네 그림 모두 이력 행의 글이 다른 패널의 행 글과 같은 크기다.
   - 같은 낱말의 잉크 폭: 이력 행 `Simulation` 58 px, 결과 나무 57, 위치 줄 57, 견본 이력 행 58. 프로젝트 트리 `tests/pair_a.hbt` 88 px, 견본 87.
   - 한국어 `시뮬레이션`: 이력 53, 결과 나무 53, 위치 줄 52.
   - 키트의 Tree와 VirtualList가 이제 본문 크기(`body_size`)를 쓴다.

   다만 같은 역할인데 화면마다 크기가 다른 글이 아래 영역에 아직 넷 있다.
   - ① 표 머리: 모니터는 보조 크기로 흐리고, 실행·디버그 Inspect는 본문 크기의 본문 색이다.
   - ② 진단 메시지: 편집기 띠에서는 본문, Problems 행에서는 보조다.
   - ③ 키·값의 값: Details와 실행 설정에서는 본문, Run 구역에서는 보조 크기 칩이다.
   - ④ 「쓸 수 없음」 이유 줄: 실행 설정과 팩 쪽 판정(J10)은 흐린 보조이고, 모니터는 본문 맨 글이다.
3. **Ctrl+= / Ctrl+-.** 확대한 장면이 없어서 그림으로는 확인하지 못했다. 코드로 본 것은 둘이다.
   - 아래 패널 뷰들은 글자 크기를 직접 정하지 않는다. 키트 단계를 쓰고, 모니터의 표 머리만 `metrics.secondary_size()`다. 그래서 확대를 따라갈 것으로 본다.
   - 고정 px 폭이 있다. 결과의 이력 열 330px(견본도 330)와 모니터 수동 콤보의 100~240px다. 확대하면 이 폭은 그대로라 이력 행과 칩이 더 일찍 잘릴 수 있다(추측).

## 정직성·어휘
1. **N5, Problems 층 행의 ✓.**
   - ux.md 545는 신선도 `현재`의 아이콘이 `Success`(중립 색조)라고 한다. 507([출발점])은 낱말 `현재`의 생략을 허락한다.
   - 둘을 함께 쓰면 낱말 없는 ✓만 남는다. 409는 「모든 상태 라벨은 아이콘 + 문구」라고 한다.
   - 그 ✓가 진단이 있는 층(`Registry · 1`)에도 붙어 통과처럼 보인다. 504의 「없는 값은 통과로 그리지 않는다」와 같은 취지에 걸린다.
   - 앞 판에서는 글에 심각도별 수와 `· Current`가 있어서 이 문제가 드러나지 않았다.
2. **실행 머리 칩의 `Execution position`.** 영어 `Execution position`은 위치 축의 고정 어휘(`Running`)가 아니다. 같은 패널의 Inspect 띠는 같은 뜻을 `Running · …`으로 쓴다. 한국어 `실행 중 위치`는 `실행 중`을 품고 있다. 경미.
3. **결과 evidence 행의 시각.** `Virtual · 0..0 ns`에 시계 이름은 있지만 위치 낱말이 없다(ux.md 503). 위치 줄에는 `Record`가 있고, 툴팁이나 Details에 있는지는 확인하지 못했다. 경미, 확인 필요.
4. **이력 행의 UTC(참고, 차이로 세지 않음).** J12의 꼴은 `17:40 UTC · Simulation · ecu_a`다. ux.md 503은 이력의 UTC 시작 시각을 위치 `기록`과 함께 쓰라고 한다. 앱은 `기록 · … UTC`를 툴팁(전체 이름)에 둔다. ux.md의 글을 J12에 맞출지는 주도 세션이 정할 일이다.
5. **실행 설정 영어판의 이유 대소문자.** 이유 글의 첫 글자가 섞여 있다: `Unavailable (no connected bench)`와 `Unavailable (No tags to select)`. 경미.
6. **고정 어휘대로인 것.** 0이나 통과로 채운 빈 값은 보이지 않았다. 아래가 고정 어휘대로였다.
   - `Paused · Breakpoint`, `No active run`, `Target not selected`
   - `Passed`, `Failed`, 칩의 `정지 완료`
   - `Unknown`, `Target state · probe · Unknown · not read in this run`
   - 모니터 머리 `Simulation run <id> · Running`(ux.md 553)

## 확인하지 못한 것
- **툴팁.** 꺼진 단추의 이유, 이력 행의 전체 이름, evidence의 출처·원천·표본, Problems 행의 전체 글.
- **「…」 메뉴의 내용.** Show results, Extend pause, Delete selected record, Source line, Close panel은 코드로만 봤다.
- **장면에 없는 탭과 구역.** Breakpoints 탭과 Output 탭의 내용. 실행 설정의 접힌 아래(Options, DUT profiles, Image)는 코드로만 봤다(D42, D43).
- **장면에 없는 상태.**
  - 여러 프로필 실행의 DUT profiles 구역(`1 / 2`와 프로필마다의 상태).
  - 정해진 시간의 벤치 정지(칩 곁의 Extend pause와 카운트다운).
  - Failures only를 켠 결과와 펼친 Export 목록.
  - 벤치 연결의 모니터(수동 폼이 켜진 모양과 효과 등급 줄).
  - Problems의 Project 범위와 경고 행.
- **확대 키(③).** 확대·축소한 그림이 없다.
- **견본 짝이 없는 장면.** uc07-debug는 견본 그림 full-m-source의 아래 패널과 `ui-mock.html` 938-950행에 견줬다.
