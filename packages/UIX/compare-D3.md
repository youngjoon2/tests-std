# 다시 대조 D. 아래 패널과 실행 설정
- 본 그림: 11개 × 4, 확대·축소 8장
  - 전부 본 장면: uc07-debug, uc08-results, uc10-monitor, uc04-problems, uc06-run-settings.
  - 아래 영역만 본 장면: uc01-welcome, uc03-project, uc04-source, uc04-csv-table, uc09-bench, uc09-dut-form. 네 그림의 아래 영역을 잘라 나란히 놓고 봤다.
  - 확대·축소: uc04-source와 uc09-bench의 +4, −2(영어·한국어 One Dark). 아래 패널만 봤다.
- 견본: full-m-source(Run and debug), full-m-results, full-m-monitor, full-m-problems, full-m-run, `ui-mock.html` 1042행(실행 설정 바닥 줄).
- 글자 크기는 같은 낱말의 잉크 폭을 화소로 재서 견줬다. 잘라 낸 그림은 `recompare\D3crops\`에 있다.
- 코드: `D:\hbstudio-wt\g1`(46e83e37)를 읽기만 했다.

## 앞 표의 줄마다
| 줄 | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| D5 | 일부 | 여백 0은 없어졌고 글이 8~9 px 들어갔다. 다만 이웃 글과 열이 맞지 않는다. Run 구역의 DUT 행 `ecu_a.dut.toml`(x 279)은 머리 `DUT profiles`(283)보다 왼쪽이고, 모니터 `Manual`(279)은 표 글(286)보다 왼쪽이다. 견본은 모든 글이 같은 10 px 열에 있다 | uc06, uc01, uc10 ×4 |
| D6 | 고쳐짐 | Inspect의 색 띠 다섯 줄이 없어졌다. Kind·State 값은 본문 크기의 맨 글이다(Kind 앞의 ⓘ는 N4) | uc07 ×4 |
| D12 | 고쳐짐 | Details가 키·값 목록이다(Record, Kind, Source, Folder, DUT profile, Test file, 고름, 플래그, 역할별 드라이버와 검증 수준. `view.rs` 99-135, `record.rs` 474-540). 높이는 열의 32%이고 따로 스크롤한다. 나무는 6행이 보인다. 그림에서는 첫 줄 `Record`만 보인다 | uc08 ×4 |
| D13 | 일부 | 시각이 오른쪽 열의 흐린 `Virtual · 0..0 ns`로 갔다. 남은 것: 앞 낱말이 ⓘ + 본문 색 `Evidence`다(밝기 220, 본문 213, 흐린 글 160). 견본은 흐린 `evidence` 뒤에 확인 글이 온다 | uc08 ×4 |
| D14 | 고쳐짐 | 덧붙임이 흐린 `line 4`, `line 11`이다 | uc08 ×4 |
| D19 | 고쳐짐 | 글 폭에 맞춘 `Export ⌄`(한국어 `내보내기 ⌄`)다. ≡ 아이콘이 없다 | uc08 ×4 |
| D22 | 고쳐짐 | 칩이 `⚠ Paused · Breakpoint · line 25`(한국어 `일시 정지 · 중단점 · 25줄`)다. 칩의 바탕은 N5에 적었다 | uc07 ×4 |
| D23 | 고쳐짐 | `Simulation run · ecu_a` / `⚠ Paused · Breakpoint` / `840 ms · Virtual clock`(시계 이름은 흐림)이다. Kind 앞의 ⓘ는 N4에 적었다 | uc07 ×4 |
| D24 | 일부 | 아직 키·값 행이 아니다. 실행 중에는 `ecu_a · Paused · Breakpoint` 한 덩어리이고, 패널 아래 끝에 걸려 위쪽 반만 보인다(N1 때문, −2에서는 아예 안 보인다). 실행 전에는 상태 없이 파일 이름 `ecu_a.dut.toml`이나 `No DUT profile selected`만 있다. 이 행은 위아래 여백이 없어 높이가 약 13 px이고 아래 글자가 구역 테두리에 닿는다. 견본은 `ecu_a  Running` / `ecu_b  Not run yet`과 `1 / 2`이고 행 높이가 다른 행과 같다. 여러 프로필 실행은 장면이 없어 코드로만 봤다 | uc07, uc03-project, uc04-source, uc01, uc06, uc04-csv-table, uc09 ×4 |
| D25 | 고쳐짐 | 바탕 없는 글 탭이고 고른 탭 아래에 강조색 밑줄이 있다. One Light에서도 짙은 덩어리가 없다 | uc07, uc06 ×4 |
| D26 | 일부 | 표 머리가 보조 크기로 흐리고 아래 선이 있다(`Origin` 30 px, 모니터와 같음). 행 높이 28 px, 칸 안쪽 여백 9 px, 영어판 Clock도 잘리지 않는다. 남은 것: 읽지 못한 대상 `probe.state` 행에서 Value만 흐린 `Unknown`이고 Origin·Source·Clock 칸은 비어 있다(코드 `inspect_table.rs` 129-146은 두 칸만 그린다). 견본은 `unknown` / `simulation` / `span unknown`으로 칸을 채운다. 표 아래 두 줄의 잘림은 N2에 적었다 | uc07 ×4 |
| D27 | 고쳐짐 | Inspect 위의 띠가 없어졌다. 실행 중 위치는 Run 구역의 `Running` 행 둘로 갔다. 그 행들의 정렬 문제는 N1에 적었다 | uc07 ×4 |
| D28 | 일부 | 칩 `ⓘ Simulation run example · Running`의 테두리는 생겼다. 다만 안에 파란 색조 바탕을 깔았다: One Dark는 바탕 54,64,79(패널 47,52,62), One Light는 226,226,250(패널 235). 견본 칩은 회색 테두리만 있고 안은 패널 색이다. 효과 등급은 수동 폼이 정한 뒤에만 보인다(`form.rs` 204, 시뮬레이션에는 없음). 이 판정은 받아들일 만하다 | uc10 ×4 |
| D34 | 일부 | 이유 줄은 흐린 보조 한 줄이 됐다(`Unavailable` 56 px, 실행 설정 이유와 같음). 남은 것 셋. ① 콤보 위에 이름표 `Role`, `Member`가 붙어 행이 두 줄 높이다. ② 콤보 둘이 비어 있고, 나뉜 고르기 [Read\|Verb]와 [Send], `…`가 있다. ③ `Manual`이 표 글보다 7 px 왼쪽이다. 견본은 이름표 없는 한 줄 `Manual [main ⌄][set ⌄][voltage 12 V][limit 2 A][Send]`다 | uc10 ×4 |
| D36 | 고쳐짐 | J32대로 층 행 셋이 남았다: `Text · 0`, `(?) Registry · 1`, `DUT profile and bench · ecu_a.dut.toml · 0`. ✓는 없고, 진단이 있는 층에만 심각도 아이콘(풀리지 않음 ?)이 있다. 정렬 문제는 N6에 적었다 | uc04-problems ×4 |
| D37 | 고쳐짐 | 흐린 위치 `5:8`이 55 px 칸에 있고 메시지는 본문 크기다(`Unresolved.` 64 px = 편집기 띠 64 px) | uc04-problems ×4 |
| D40 | 고쳐짐 | 시험 제목이 파일 이름 곁의 흐린 보조 글이다 | uc06 ×4 |
| D41 | 고쳐짐 | 켜진 체크는 주 색으로 채운 네모에 흰 ✓다 | uc06 ×4 |
| D43 | 고쳐짐(코드로만) | `Row::Profiles`가 한 줄에 체크 둘을 놓고, 시뮬레이션이면 흐린 `One run per profile`을 붙인다. Image 행에 `Browse…`가 있다(`settings.rs` 1599-1655, 1784-1806). 그림에서는 접힌 아래라 보이지 않는다 | uc06(그림 밖) |
| D46 | 고쳐짐 | 같은 역할의 글은 같은 크기다(아래 「소유자의 세 지적」 ②). 표 머리는 Inspect와 모니터 모두 보조, 값은 본문, Problems 메시지는 본문, 「쓸 수 없음」 이유 줄은 모니터와 실행 설정 모두 보조다 | uc07, uc10, uc04-problems, uc06 |
| D47 | 고쳐짐 | 앞의 언어별 문제가 모두 없어졌다: 영어 Kind 줄바꿈, 한국어 `가`/`상 시계` 끊김, 영어 Clock 열 잘림. 테마별 문제(N8, D25)도 없어졌다. 네 그림 사이에 새로 생긴 언어·테마만의 깨짐은 보지 못했다 | 각 줄의 그림 |
| D2-N1 | 고쳐짐 | 키는 `Clock`, 값은 `840 ms · Virtual clock`이다. 한국어 `840 ms · 가상 시계`도 한 줄이다 | uc07 ×4 |
| D2-N2 | 고쳐짐 | `ⓘ Target · Simulation run` 한 줄이다. 영어 uc06, uc04-csv-table, uc04-csv-refused, uc09-bench, uc09-dut-form에서 모두 그렇다 | 같음 |
| D2-N3 | 고쳐짐 | 이전·다음 실패는 맨 ↑ ↓이고, Step In·Out은 막대 붙은 화살표다. 실행 머리와 결과 머리가 같다 | uc07, uc08 ×4 |
| D2-N4 | 고쳐짐 | 실행 머리에는 Step Out \| Stop과 Rerun \| 칩 사이에 세로선이 있다. 결과 머리에는 ↓ \| Export와 Export \| 기록 걷기 사이에 따로 보이는 선이 있다 | uc07, uc08 ×4 |
| D2-N5 | 고쳐짐 | 그림: 어느 층에도 ✓가 없고, `Registry · 1`에는 풀리지 않음 아이콘이 있다. 코드: `rows.rs` 207-223의 `layer_icon`은 심각도 Error → Unresolved → Warning → Info 차례로 첫 양수의 아이콘을 쓴다. 진단이 0이면 낡음일 때만 Refresh를 쓰고, 현재이면 `None`이다. 낡음 낱말은 행 글에 `· Stale`로 붙는다(258, 432) | uc04-problems ×4 |
| D2-N6 | 고쳐짐 | 그림에서 Tests 다음에 `Target and profiles` 머리가 온다. 코드(`settings.rs` 67-100) 차례는 Tests → Target and profiles(Target, DUT profiles, Image) → Options다 | uc06 ×4 |
| D2-N7 | 고쳐짐 | 범위가 라디오(○ / ●)이고 `Selected`가 없다 | uc06 ×4 |
| D2-N8 | 고쳐짐 | One Light 235→196(견본 196), One Dark 47→34 | uc06 ×4 |
| D2-N9 | 고쳐짐 | 머리 오른쪽은 ×뿐이다 | uc06 ×4 |
| D2-N10 | 고쳐짐 | `"BOOT ecu_a"`, `Setpoint readback`이 잘리지 않는다. Strip 열에 그래프가 있다 | uc10 ×4 |
| D2-정직성2 | 고쳐짐 | `Execution position`이 없어졌다(코드에도 없음). 칩은 `Paused · Breakpoint · line 25`, 위치 행의 키는 `Running` / `실행 중`이다 | uc07 ×4 |
| D2-정직성3 | 고쳐짐(판정 J37대로) | 행의 시각은 시계 이름을 단다(`Virtual · …`). `Record`는 위치 줄과 Details 키에 있다. 툴팁은 그림으로 보지 못했다 | uc08 ×4 |
| D2-정직성4 | 고쳐짐(판정 J37대로) | 이력 행은 `00:00 UTC · Simulation · board_a` 그대로다 | uc08 ×4 |
| D2-정직성5 | 고쳐짐 | 이유 글이 모두 소문자로 시작한다: `Unavailable (no tags to select)`, `(cursor outside a test)`, 모니터 `(no manual operation in a simulation session)`. 바닥 줄의 지나친 소문자는 N7에 적었다 | uc06, uc10 영어 |

## 새 차이
| 번호 | 장면 | 무엇 | 견본 | 앱 | 심각도(주요·경미) |
|---|---|---|---|---|---|
| N1 | uc07, uc03-project, uc04-source ×4, uc04-source 확대·축소 4장 | Run 구역의 실행 중 위치 행 | 없음. J36은 Run 구역의 키·값 줄로 보이라고 했다. 값 열은 한 줄로 맞는다(`Kind`, `State`, `Engine clock`이 같은 x) | 키 `Running`(`실행 중`)인 행이 둘이다. 이 행만 `section_row`(키 칸 130)를 쓰고 다른 행은 키 칸 45를 쓴다(`panel.rs` 1084, 1153). 그래서 값이 x 407에서 시작해 다른 값(337)보다 70 px 오른쪽이다. 값은 `Test · Boot banner an…`, `step · Start the target …`로 잘려 파일과 줄이 보이지 않는다. 대소문자도 `Test`와 `step`으로 다르다. 두 행 때문에 DUT profiles 행이 패널 아래로 밀린다(D24) | 경미 |
| N2 | uc07, uc03-project, uc04-source ×4, 확대 +4 | Inspect 표 아래의 두 줄 | 표만 있고 아래에 빈자리가 남는다 | 흐린 `No held resources`와 `Armed observer · expect · uart.line · boot.hbt · Line 25 · judged from 800 ms · Virtual clock`이 붙어 있다. 둘째 줄은 패널 아래 끝에서 위쪽 반만 보인다. +4에서는 가로 스크롤 막대가 첫 줄 바로 위에 붙는다. `Line 25`는 같은 패널 칩의 `line 25`와 대소문자가 다르다 | 경미 |
| N3 | uc07 ×4, uc10 ×4 | 글 값의 따옴표 | Inspect·모니터 모두 `"BOOT ecu_a"` | 모니터는 `"closed"`, `"BOOT ecu_a"`인데 Inspect는 같은 읽기를 `closed`, `BOOT ecu_a`로 따옴표 없이 보인다 | 경미 |
| N4 | uc07, uc06, uc01, uc04-csv-table, uc09 ×4, uc08 ×4 | 상태가 아닌 값 앞의 ⓘ | 값은 맨 글이다. J35는 상태일 때만 아이콘을 허락한다 | Run Kind(`ⓘ Simulation run · ecu_a`, `ⓘ Target · Simulation run`, `ⓘ Target not selected`)와 결과 Details의 값마다(`ⓘ 00000001 · 20260101T000000Z UTC`) ⓘ가 붙는다 | 경미 |
| N5 | uc07, uc06, uc01 외 Run and debug가 보이는 장면 ×4 | 실행·디버그 머리 칩의 바탕 | 노란 테두리만 있고 안은 패널 색이다(47,52,62) | `Paused · Breakpoint · line 25`의 안이 65,66,69다. `No active run`은 파란 색조 바탕이다(One Light 226,226,250). 키트 `StatusLabel::chip`이 색조 바탕을 깐다(`button.rs` 565-571). 모니터 칩은 D28에 적었다 | 경미 |
| N6 | uc04-problems ×4 | 층 행 글의 열 | 같은 깊이의 글은 한 열이다 | 아이콘 없는 `Text · 0`, `DUT profile and bench · …`의 글은 x 310(아이콘 자리)에서 시작한다. 아이콘이 있는 `Registry · 1`의 글은 x 327에서 시작한다. 진단 행도 아이콘이 310이다 | 경미 |
| N7 | uc06 영어 둘 | 실행 설정 바닥 줄의 글 | `No documents to save`(`ui-mock.html` 1042) | `no documents to save`. 46e83e37에서 바뀌었다(`settings.rs` 2200). 앞 대조(D44)에서는 맞았다. 한국어 `저장할 문서 없음`은 그대로다 | 경미 |

## 소유자의 세 지적
1. **처음 켤 때 왼쪽의 벤치 단추.** 왼쪽은 내 영역이 아니다. 아래 영역만 보면 uc01-welcome 네 그림 모두 아래가 Run and debug이고 단추 격자가 없다(J26).
2. **Run history의 글만 큰 것.** 고쳐졌다. 네 그림 모두 이력 행의 글이 트리 행, 결과 나무와 같은 크기다. 앞 대조에서 남았던 같은 역할 다른 크기 넷(D2 ①~④)도 이제 같다. 잰 값(잉크 폭):
   - 이력 행 `Simulation` 58 px, 결과 나무 57, 위치 줄 57, 견본 이력 행 58. 한국어 `시뮬레이션`은 이력 53, 나무 53, 위치 줄 52. One Light도 같다(58, 53).
   - 트리와 목록 행: 왼쪽 트리 `ecu_a.dut.toml` 83 = Run 구역 DUT 행 83. 왼쪽 트리 `tests/diagnostic.hbt` 110 = Problems 파일 행 110.
   - ① 표 머리: Inspect `Origin` 30 = 모니터 `Origin` 30. Inspect `Reading`은 41(견본 40).
   - ② 진단 메시지: Problems `Unresolved.` 64 = 편집기 띠 64.
   - ③ 키·값: 키 `Kind` 23(견본 23), `State` 29(견본 29). 값 `Simulation` 57(견본 58). 표 값 `Measurement`는 Inspect 75 = 모니터 75.
   - ④ 「쓸 수 없음」 이유 줄: 모니터 `Unavailable` 56 = 실행 설정 56.
3. **Ctrl+= / Ctrl+-.** 아래 패널은 따라간다(uc04-source, uc09-bench의 +4, −2, 영어·한국어).
   - 글: `Simulation` 57 → 74(+4, 예상 73) / `Measurement` 75 → 97 / 64(예상 96 / 64), 표 머리 `Reading` 41 → 52 / 36.
   - 행과 높이: Inspect 행 28 → 36 / 24. 패널 높이 250 → 321 / 214. Run 열 최소 폭 237 → 305. 키 칸, 안쪽 여백, 아이콘, 머리 칩도 함께 커지고 작아진다.
   - 고정 px: 네 뷰 크레이트(`hbs_view_run`, `_results`, `_monitor`, `_problems`)의 크기 호출에 숫자 px가 없다. `key_width = px(45.)`는 키트가 배율을 곱한다(`surface.rs` 352-376). 결과 이력 열 330도 `scaled_px`다.
   - 잘림과 겹침:
     - +4: Inspect 표가 가로 스크롤이 된다(Source, Clock이 밖, 막대가 보인다). 설계대로다(보고서 D26).
     - +4: `Running` 값이 더 짧게 잘린다(`Test · Boot banne…`).
     - −2: DUT profiles 행이 완전히 밀려 나간다(N1).
     - 둘 다: 표 아래 둘째 줄이 잘린다(N2).
     - 한국어 +4: `BOOT ecu_a`와 `측정` 사이가 약 12 px로 좁지만 겹치지 않는다.
   - 결과, 모니터, Problems, 실행 설정은 확대 장면이 없어 그림으로 보지 못했다.

## 정직성·어휘
1. **D26의 빈 칸(경미).** 읽지 못한 대상 `probe.state`의 행이 Origin·Source·Clock을 빈칸으로 둔다. 규칙 6(없는 것은 없다고 보인다)과 `ux.md` 514는 빈자리를 `알 수 없음`처럼 그 자리의 문구로 보이라고 한다. 견본도 `unknown`과 `span unknown`을 쓴다. Value의 `Unknown`은 고정 어휘대로다(한국어 `알 수 없음`).
2. **위치 낱말의 대소문자(경미).** 줄 위치 표기가 섞여 있다.
   - 소문자: 실행 칩과 결과 나무는 `line 25`, `line 4`.
   - 대문자: 표 아래 관찰자 줄과 `Running` 값의 툴팁은 `Line 25`, `Line 17`.
   - `Running` 행 값의 첫 낱말도 `Test`와 `step`이다.
3. **고정 어휘대로인 것.**
   - 실행: `Paused · Breakpoint`, `No active run`, `Target not selected`, 위치 키 `Running` / `실행 중`, `No held resources`(`잡고 있는 자원 없음`, ux.md 575), `Armed observer`(`준비된 관측자`).
   - 결과: 칩 `1 failed`, `2 passed`, `stopped`(`실패 1`, `통과 2`, `정지 완료`).
   - 모니터 머리: `Simulation run <id> · Running`.
   - 출처: `Setpoint readback`, `Measurement`(`설정값 되읽기`, `측정`).
   - 0이나 통과로 채운 빈 값은 보지 못했다. Problems 층 행의 ✓가 없어졌다(D2-N5).
4. **영역 밖에서 본 것(판정하지 않음).** uc04-problems의 편집기 아래 띠가 `⊗ Unresolved Unresolved. The registry or type…`다(한국어 `풀리지 않음 풀리지 않음: …`). 풀리지 않음을 빨간 오류 아이콘 ⊗로 그리고 상태 낱말을 되풀이한다. J32와 J34에 걸리는지는 C 영역이 볼 일이다. 같은 장면의 상태 표시줄과 Problems는 풀리지 않음 아이콘 ?를 쓴다. 영역 B: uc01-welcome의 Project 패널 `No folder open`도 왼쪽 여백 0이다.

## 확인하지 못한 것
- **툴팁.** 꺼진 단추의 이유, 이력 행의 전체 이름과 `Record`, evidence의 출처·원천, Problems 행 전체 글, `Running` 행의 전체 위치, `Unknown`의 이유.
- **「…」 메뉴.** Show results, Extend pause, Delete selected record, 수동 세션 한계는 그림으로 보지 못했다.
- **장면에 없는 탭과 구역.** Breakpoints 탭과 Output 탭의 내용. 실행 설정의 접힌 아래(Target and profiles 안, Options, Image)는 코드로만 봤다(D2-N6, D43).
- **장면에 없는 상태.** 여러 프로필 실행의 DUT profiles(`1 / 2`와 프로필마다의 상태), 정해진 시간의 벤치 정지, Failures only를 켠 결과, 펼친 Export, 벤치 연결의 모니터 수동 폼과 효과 등급, Problems의 Project 범위와 경고 행.
- **확대·축소.** 결과, 모니터, Problems, 실행 설정의 확대·축소 장면이 없다.
- **Details의 둘째 줄부터.** 그림에는 `Record` 한 줄만 보인다. 나머지 키·값은 코드로 봤다(D12).
