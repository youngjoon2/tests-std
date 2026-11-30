# 다시 대조 D. 아래 패널과 실행 설정
- 본 그림: 11개 × 4, 확대·축소 20장
  - 전부 본 장면: uc07-debug, uc08-results, uc10-monitor, uc04-problems, uc06-run-settings.
  - 아래 영역만 본 장면: uc01-welcome, uc03-project, uc04-source, uc04-csv-table, uc09-bench, uc09-dut-form. 네 그림의 아래 패널을 잘라 쌓아 놓고 봤다.
  - 확대·축소 전부 본 것: uc06-run-settings, uc07-debug, uc08-results, uc10-monitor의 +4.
  - 확대·축소 아래 패널만 본 것: uc04-source와 uc09-bench의 +4·−2(영어·한국어), uc02-menu, uc04-csv-table, uc05-steps, uc05-diagram, uc11-conversation, uc12-packs, uc14-palette의 +4. uc13-settings +4는 설정 창(820×520)이라 아래 패널이 없다.
- 견본: full-m-source, full-m-source-light(Run and debug), full-m-results, full-m-monitor, full-m-problems, full-m-run. `ui-mock.html` 969행(모니터 수동 줄), 333행(`.input`)과 견줬다.
- 글자 크기와 열은 같은 낱말의 잉크 폭과 x를 화소로 쟀다. 색은 화소를 읽었다. 잘라 낸 그림은 `recompare\D4crops\`에 있다.
- 코드: `D:\hbstudio-wt\g1`의 `2b559804`를 읽기만 했다. 앞 대조 `46e83e37`과의 차이도 읽었다.

## 앞 표의 줄마다
| 줄 | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| D5 | 일부 | Run 구역은 맞았다. DUT 행 `ecu_a.dut.toml`이 x 282, 머리 `DUT profiles`와 키가 283이다. 모니터에는 남았다. `Manual`과 이유 줄은 x 282이고 표 머리·행 글은 285~286이라 3~4 px 왼쪽이다(앞 7 px). 견본은 `Manual`과 표 글이 같은 열(x 362)이다 | uc10 ×4, uc06 ×4 |
| D13 | 고쳐짐 | 근거 행에 ⓘ가 없다. `evidence`/`근거`는 흐린 색(One Dark 162, One Light 97~105)이고 값은 본문 색(208~215 / 56~60)이다. 시각은 오른쪽의 흐린 `Virtual · 0..0 ns`다. 견본은 낱말 뒤에 빈칸을 두고 앱은 `·`를 둔다. 이 차이는 세지 않았다 | uc08 ×4 |
| D24 | 일부 | 판정대로 된 것(J53): 실행이 없으면 이름 행 하나이고 높이 32 px로 다른 키·값 행과 같다. 고른 프로필이 없으면 `No DUT profile selected`(`DUT 프로필을 고르지 않음`)이다. 실행 중이면 키가 `ecu_a`, 값이 상태인 키·값 행이다. 여럿이면 머리 오른쪽에 `1 / 2`가 붙는다(`panel.rs` 1170-1197, `series.rs`). 남은 것 둘. ① 실행 중인 장면(uc07, uc03-project, uc04-source, uc05-diagram ×4, +4 일곱 장, −2 둘) 어디서도 프로필 행이 보이지 않는다. `DUT profiles` 머리만 패널 바닥에 걸리고 행은 패널 밖이다. 스크롤해야만 닿고 막대도 없다(N8). 견본은 같은 높이에서 `1 / 2`, `ecu_a  Running`, `ecu_b  Not run yet`을 보인다. ② 실행이 없을 때 이름 행은 파일 이름 `ecu_a.dut.toml`이다. 실행 중 행의 키와 견본은 프로필 이름 `ecu_a`다 | 위 장면들, uc06, uc04-csv-table, uc09 ×4 |
| D26 | 고쳐짐 | `probe.state` 행은 Value가 흐린 `Unknown`, Origin이 흐린 `Unknown`, Source가 본문 `Simulation`, Clock이 흐린 `Unknown`이다(한국어는 `알 수 없음`과 `시뮬레이션`). 원천은 실행 요청의 대상에서 온다(`inspection.rs` 109-113). 이유는 칸마다 툴팁이다 | uc07 ×4 |
| D28 | 고쳐짐 | 모니터 머리 칩의 안이 패널 바탕이다(47,52,62 / 235,235,236). 테두리만 정보 색이다. 테두리 세기는 N1에 적었다 | uc10 ×4 |
| D34 | 일부 | 이름표가 없어지고 한 줄이 됐다: `Manual [Role ⌄][Member ⌄][Send] …`. 이름은 빈 콤보의 자리 글과 툴팁에 있다(`form.rs` 170-191). [Read \| Verb]는 시뮬레이션에서 숨고 벤치에서만 보인다(`form.rs` 834-836). 남겨 둔 근거는 보고서의 D34 행과 「설계 결정」에 있다. 남은 것: ① `Manual`이 표 글보다 3~4 px 왼쪽이다(D5). ② 줄 끝에 견본에 없는 `…`(수동 세션 한계 입력, `form.rs` 871-893)이 있고 그 근거는 보고서에 없다. 결정 2는 견본에 없는 동작을 머리의 「더 보기」로 보낸다. ③ 콤보 자리 글의 크기(N2)와 줄의 자리(N3) | uc10 ×4, +4 |
| D3-N1 | 일부 | 영어는 판정대로다. 키 칸이 하나다(값이 모두 x 350, 키 칸 58 DIP에 배율을 곱한다). 값은 `test · Boot banner and current · …`, `step · Start the target · boot.hbt …`이고, −2에서는 `… · line 21`까지 보인다. 남은 것: 한국어는 `테스트 · Boot banner…`와 `step · Start the target …`이다. 블록 낱말 가운데 test만 번역됐다(`panel.rs` 457-459: `lang.label("test", "테스트")`, `"group"`/`"그룹"`, step은 그대로). 사슬(다이어그램)은 한국어에서도 `test`, `step`이다(J50) | uc07 ko ×2, uc04-source ko ×2·±, uc03-project ko, uc05-diagram ko |
| D3-N2 | 고쳐짐 | 표와 `No held resources` 사이에 줄 사이가 있다. 어느 배율에서도 반쯤 잘린 채 끝나는 줄이 없다. 관측자 줄은 패널 밖에 있어 스크롤해야 보인다. +4에서 가로 막대와 아래 줄 사이는 12 px다 | uc07 ×4, +4, uc04-source ±, uc04-csv-table·uc05 +4 |
| D3-N3 | 고쳐짐 | 두 패널 모두 `"closed"`, `"BOOT ecu_a"`다. 코드도 둘 다 `{:?}`다(`hbs_view_run/src/inspection.rs` 458, `hbs_view_monitor/src/series.rs` 180) | uc07 ×4, uc10 ×4 |
| D3-N4 | 고쳐짐 | 다음 값 앞에 ⓘ가 없다: Kind(`Simulation run · ecu_a`, `Target · Simulation run`, `Target not selected`), Details의 `Record` 값, 근거 행. 상태 값(State의 ⚠·ⓘ, 칩)에만 아이콘이 있다 | uc07, uc06, uc01, uc04-csv-table, uc09, uc08 ×4 |
| D3-N5 | 고쳐짐 | 실행 머리의 칩 `Paused · Breakpoint · line 25`와 `No active run`은 안이 패널 바탕이다(47,52,62 / 235,235,236). 테두리 세기는 N1에 적었다 | uc07, uc01, uc06 ×4 |
| D3-N6 | 고쳐짐 | 층 이름 셋이 모두 x 327이다(아이콘 자리 310을 비운다) | uc04-problems ×4 |
| D3-N7 | 고쳐짐 | `No documents to save`(`settings.rs` 2200). 한국어 `저장할 문서 없음` | uc06 ×4, +4 |
| D3-정직성1 | 고쳐짐 | D26과 같다 | uc07 ×4 |
| D3-정직성2 | 고쳐짐 | 화면의 줄 표기는 모두 소문자 `line 25`이고 한국어는 `25줄`이다: 실행 칩, 결과 나무(`line 4`, `line 11`, `line 15`), `Running` 값(`line 21`, −2), 관측자 줄(`lib.rs` 303). `Running` 값의 첫 낱말은 영어에서 `test`, `step`이다. 한국어 첫 낱말은 D3-N1에 적었다. 코드에 남은 한국어 `줄 {}에서 멈춤`은 「정직성·어휘」 2에 적었다 | uc07, uc08 ×4, uc04-source −2 |

- 앞 표에서 고쳐짐이던 줄(D6, D12, D14, D19, D22, D23, D25, D27, D36, D37, D40, D41, D43, D46, D47, D2-N1~N10, D2-정직성2~5)은 다시 나빠진 것이 없다. D2-N10(모니터 값이 잘리지 않음)은 기본 배율에서 그대로 맞고, +4에서 잘리는 것은 N4에 적었다.

## 새 차이
| 번호 | 장면 | 무엇 | 견본 | 앱 | 심각도(주요·경미) |
|---|---|---|---|---|---|
| N1 | uc07, uc03-project, uc04-source, uc05-diagram ×4(One Light에서 가장 흐리다), uc08 ×4(`stopped` 칩) | 경고 칩의 테두리 | 테두리가 상태 색 그대로이고 글과 같다: One Dark 222,193,132, One Light 164,136,25 | 키트 칩이 `WarningBorder` 토큰을 쓴다(`button.rs` 542, 570-574). One Dark에서 93,76,47이다. One Light에서는 244,231,209로 바탕(235,235,236)보다 밝아 테두리가 거의 안 보이고, 칩이 맨 노란 글처럼 보인다. 결과 이력의 `stopped` 칩도 같다. 정보 칩(One Light 203,205,246)과 실패·통과 칩의 테두리는 보인다 | 경미 |
| N2 | uc10 ×4, +4 | 수동 줄 콤보의 자리 글 크기 | 콤보 안의 글(`main`, `set`)이 줄의 다른 글(`Manual`, `Send`)과 같은 본문 단계다(`.input`은 글자 크기를 물려받는다, `ui-mock.html` 333) | 자리 글 `Role`, `Member`가 내용 글꼴 크기다. 콤보가 `InputTextStyle::Content`를 쓴다(`form.rs` 86, 118). `l`의 높이가 11 px로 `Manual`(9 px)과 `Send`보다 크다. 한 줄에서 이 글만 커 보인다(지적 ②와 같은 꼴). 「내용 글꼴 15」 판정이 입력 칸의 값까지 덮는지는 판정할 일이다 | 경미 |
| N3 | uc10 ×4 | 수동 줄의 자리 | 표의 마지막 행 바로 아래에 위 테두리를 두고 `Manual …` 줄이 온다(`ui-mock.html` 969, `border-top`) | 표 끝(y 753)과 수동 줄 사이에 약 30 px 빈자리가 있다. 수동 줄과 이유 줄은 패널 바닥에 붙고 위 테두리가 없다. 앞에서는 줄이 두 줄 높이라 이 빈자리가 보이지 않았다 | 경미 |
| N4 | uc10-monitor +4 | +4에서의 모니터 표 | 견본에는 확대 장면이 없다. 같은 배율의 Inspect는 값이 온전하고 가로 막대가 보인다 | 열 폭이 비율로 정해져 값이 말줄임된다: `"BOOT ecu…`, `Virtual · 800 ms..84…`, `main.current.…`, `Setpoint read…`. 표는 가로로 넘친다(최소 폭 44 rem, `lib.rs` 525). 그래서 Age 열이 패널 끝에서 글자 중간(`820 m`)에 잘리고 Strip 열은 밖에 있다. 가로 스크롤 막대가 보이지 않는다 | 경미 |
| N5 | uc08-results +4 | +4에서의 결과 행 | 견본에는 확대 장면이 없다 | 이력 행은 `00:00 UTC · Simulation · …`로 DUT 이름이 잘린다. 나무 행은 `Simulation run · Passed · …`로 테스트 이름이 잘린다. 행마다 같은 앞말(`Simulation run`)은 남고 행을 가르는 말이 먼저 사라진다 | 경미 |
| N6 | uc06 ×4, +4 | Tests 행의 시험 제목 크기(`A3-N3`와 같은 것) | 본문 단계다(`Boot` 25 px) | 아직 보조 단계다(`Boot` 22 px, +4에서 29 px). 파일 이름은 본문이다(`tests/boot.hbt` 79 px, 견본 78). 코드의 `settings.rs` 1880-1890은 `.secondary()` 그대로다. 보고서의 A3-N3 고침은 `One run per profile`의 크기(1649)만 바꿨다 | 경미 |
| N7 | 장면 없음(코드) | 여러 프로필 실행의 DUT 행 | 프로필 행의 값이 Run 구역의 값과 같은 열에 있다(견본 x 476) | 여러 프로필의 행은 `section_row`(키 칸 130)를 쓴다(`panel.rs` 1192-1197). 한 프로필의 행과 Run 구역은 키 칸이 58이다. 그래서 여러 프로필의 값은 약 72 DIP 오른쪽에서 시작한다 | 경미 |
| N8 | uc07, uc03-project, uc04-source, uc05-diagram ×4, 확대·축소 | 넘친 내용의 표시 | 견본은 넘치지 않는다 | Run 열과 Inspect 탭은 내용이 패널보다 길어(프로필 행, 관측자 줄) 스크롤한다. 그러나 스크롤 막대가 보이지 않는다. 결과 패널은 나무와 Details에 세로 막대를 보인다. 그래서 `DUT profiles` 머리 아래가 빈 것처럼 보인다(D24) | 경미 |
| N9 | uc04-problems ×4 | Problems 행의 심각도 아이콘 색 | 견본 문제 행의 ⚠는 경고 색이다(211,184,128) | 층 행과 진단 행의 풀리지 않음 아이콘이 글 색이다(One Dark 220,224,229, One Light 36,37,41). 같은 장면의 편집기 아래 띠, 도구 줄, 상태 표시줄은 같은 아이콘을 200,111,116(One Light 213,104,88)으로 그린다. Problems 나무가 `row_icon_color`를 주지 않아 키트 기본값 `Token::Icon`으로 그려진다(`hbs_ui/src/tree.rs` 125, 992). J45의 「같은 한 아이콘」이 색에서 갈린다 | 경미 |
| N10 | uc08 ×4, +4 | 결과 이력 행 앞의 문서 아이콘 | 이력 행에는 시각과 `Simulation · ecu_a`만 있고 아이콘이 없다 | 행마다 문서 아이콘이 있다. J51은 상태가 아닌 값(Record 같은 것) 앞에 아이콘을 두지 않게 한다. 앞 대조의 그림에도 있었다 | 경미 |
| N11 | uc04-csv-table, uc04-problems, uc07 외 도구 줄 ×4 | 팩 상태와 진단 수 사이(J55. C 영역과 겹친다) | J55: 상태 표시줄의 항목 사이와 같은 폭 | 잉크 간격은 10 px다(진단 수의 끝 → 팩 아이콘). 상태 표시줄의 항목 사이는 17~19 px다(`⊗ 0`→`⚠ 0` 17, `Ln 25, Col 9`→`DUT` 19). 코드는 `status_group_gap()`을 쓴다(9 DIP, 상태 표시줄의 무리 구분선 폭. `hbs_view_source/src/view.rs` 315, 364). 아이콘은 팩(정육면체)이라 진단 아이콘과 겹치지 않는다 | 경미 |

### 이번 판정(J49~J55)의 확인(그림과 코드)
- **J49 맞음.** 홀로 선 상태 문장은 모두 대문자로 시작한다: `No documents to save`, `No active run`, `No held resources`, `No halt inspection`, `No recorded frame`, `No DUT profile selected`. 이유 글은 소문자로 시작한다: `Unavailable (no tags to select)`, `(cursor outside a test)`, `(no manual operation in a simulation session)`. 남은 질문 하나는 결과 칩 `stopped`다(「정직성·어휘」 1).
- **J50 영어 맞음.** `test · …`, `step · … · line 21`이고 칩, 결과, 관측자 줄도 `line n`이다. 한국어 `25줄`, `21줄`, `4줄`도 맞다. 남은 것: 한국어 `테스트`(D3-N1), 코드의 `줄 {}에서 멈춤`(「정직성·어휘」 2).
- **J52 맞음.** D26, D3-N2, D3-N3을 보라.
- **J53.** 키 칸 하나는 맞다(영어·한국어 모두 값이 x 350). `No DUT profile selected`도 맞다. DUT 행은 D24(일부), N7, N8에 적었다.
- **J54 맞음.** 한 줄이고 이름표가 없다. 이름은 자리 글과 툴팁에 있다. [Read \| Verb]는 시뮬레이션에서 숨고, 남긴 근거가 보고서에 있다. 남은 것은 D34에 적었다.
- **J55.** 아이콘은 맞다. 간격은 N11에 적었다.

## 소유자의 세 지적
1. **처음 켤 때 왼쪽의 벤치 단추.** 왼쪽은 이 영역이 아니다. 아래 영역만 보면, uc01-welcome 네 그림 모두 아래가 Run and debug이고 단추 격자가 없다. 왼쪽은 Project(`No folder open`)다.
2. **Run history의 글만 큰 것.** 고쳐진 채다. 같은 역할의 글은 네 그림에서 같은 크기다. 잰 값(잉크 폭):
   - 이력 행과 결과 나무의 `Simulation`이 58 = 58이고 견본 이력 행도 58이다. 한국어 `시뮬레이션`은 이력 53, 나무 53이다. One Light도 같다.
   - 트리와 목록 행: 왼쪽 트리의 `tests/diagnostic.hbt` 110 = Problems 파일 행 110.
   - 표 머리: Inspect `Origin` 30 = 모니터 `Origin` 30.
   - 표 값: `Measurement`가 Inspect 75 = 모니터 75.
   - 진단 메시지: Problems `Unresolved.` 64 = 편집기 띠 64.
   - 「쓸 수 없음」 이유 줄: 모니터 `Unavailable` 56 = 실행 설정 56.
   - 키: `Kind` 23(견본 23).
   - 예외 둘: 모니터 수동 줄 콤보의 자리 글이 같은 줄의 글보다 크다(N2). 실행 설정의 시험 제목이 견본보다 작다(N6).
3. **Ctrl+= / Ctrl+-.** 아래 패널은 함께 커지고 작아진다.
   - 글(+4, 예상 ×1.286): `Measurement` 75 → 97, 이력 `Simulation` 58 → 74, `tests/boot.hbt` 79 → 101, `Boot` 22 → 29, `Manual` 39 → 51.
   - 행: 모니터·Inspect 행 28 → 36.
   - 키 칸, 안쪽 여백, 아이콘, 칩, 머리 단추도 함께 바뀐다.
   - 고정 px: 네 뷰 크레이트(`hbs_view_run`, `_results`, `_monitor`, `_problems`)에 남은 숫자 px는 1 px 선과 `key_width = px(58.)`뿐이다. `key_width`는 키트가 배율을 곱한다(`surface.rs` 363-386).
   - 잘림과 넘침:
     - +4 모니터: 값이 말줄임되고 Age가 패널 끝에서 잘린다. 가로 막대가 없다(N4).
     - +4 결과: 이력 행과 나무 행의 가르는 말이 잘린다(N5).
     - +4 Inspect: 가로 스크롤과 막대가 있다. 설계대로다.
     - 모든 배율: DUT 프로필 행이 패널 밖에 있다(D24, N8).
     - 기본·+4: `Running` 값이 말줄임된다(전체는 툴팁). −2에서는 다 보인다.
   - 겹침은 없다. 한국어 +4에서 `"BOOT ecu_a"`와 `측정` 사이는 14 px다.

## 정직성·어휘
1. **결과 이력 칩 `stopped`(판정 요청, 경미).** 뷰가 일부러 소문자로 만든다(`hbs_view_results/src/words.rs` 64, `word(W::Stopped).to_ascii_lowercase()`). `ux.md` 450의 고정 어휘는 `Stopped`(`정지 완료`)이고, J49는 홀로 선 상태를 대문자로 시작하게 한다. 견본 칩은 `stopped`다. 같은 패널의 나무 행은 `Passed`, `Failed`를 대문자로 쓴다. 칩이 견본과 J49 가운데 어느 쪽을 따를지 정해야 한다. `1 failed`, `2 passed`는 수 다음의 낱말이라 견본대로다.
2. **중단점 툴팁의 한국어 줄 표기(코드에서만, 경미).** `breakpoints.rs` 705는 `"Stops at line {}"` / `"줄 {}에서 멈춤"`이다. 한국어가 J50의 `25줄` 꼴이 아니다. 그림이 없다.
3. **고정 어휘대로인 것.**
   - 실행: `Paused · Breakpoint`, `No active run`, `Target not selected`, 위치 키 `Running` / `실행 중`, `No held resources`(`잡고 있는 자원 없음`).
   - Inspect: `Unknown` / `알 수 없음`, 원천 `Simulation` / `시뮬레이션`.
   - 결과: `No recorded frame`.
   - 모니터 머리: `Simulation run example · Running`.
   - 출처: `Setpoint readback`, `Measurement`(`설정값 되읽기`, `측정`).
   - 이유: `Unavailable (…)` / `쓸 수 없음(…)`.
4. 0이나 통과로 채운 빈 값은 보지 못했다. 읽지 못한 칸은 모두 `Unknown`이다(D26).

## 확인하지 못한 것
- **툴팁.** `Unknown` 칸의 이유, `Running` 행의 전체 위치, 콤보 이름, 이력 행의 전체 시각, 칩의 세부.
- **스크롤한 상태.** Run 열을 내린 프로필 행의 실제 모양과 Inspect를 내린 관측자 줄. 그림은 모두 맨 위에 스크롤된 상태다.
- **여러 프로필 실행.** 머리 `1 / 2`와 프로필별 상태는 장면이 없어 코드로만 봤다(N7).
- **벤치 연결의 모니터 수동 줄.** [Read \| Verb], 인자 칸, 효과 등급.
- **Problems의 확대·축소.** 장면이 없다. 한국어와 One Light의 +4도 없다(+4는 영어 One Dark뿐이다).
- **장면에 없는 탭과 구역.** Breakpoints와 Output 탭, 실행 설정의 접힌 아래(Target and profiles, Options, Image).
