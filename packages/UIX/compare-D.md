아래가 견본(`ui-mock.html` 6판, `--ui`=14, `--lbl`=12.25, `--small`=10.92, `--content`=13.1)과 앱 그림(`D:\hbstudio-wt\g1\target\uix\shots\`)을 맞대어 본 결과입니다. 앱 코드는 `D:\hbstudio-wt\g1`의 52a9d8d9입니다. 파일은 하나도 고치지 않았습니다. 맞대 보려고 확대 그림 몇 장을 스크래치패드에만 만들었습니다(`<lead scratchpad>`).

**먼저 알아 둘 것 하나.** 견본 그림(full-m-source, full-m-monitor)에서 읽기 표의 행이 흐리게 보이는 것은 의도한 "낡은 값의 흐림"이 아닌 것으로 보입니다.
- 견본 HTML에는 흐림을 주는 class가 없습니다(`.btable td`에 색이 없음, ui-mock.html 353-356, 945-949).
- 흐린 글자의 화소 색은 #1d2128입니다. 이것은 견본 페이지 바탕(본문 글자) 색 `--fg`와 같은 값입니다.
- 견본 파일에 `<!doctype>`이 없어서 quirks 모드로 그려지며 표가 창 안 글자색을 물려받지 못한 것으로 추정합니다(추측).
- 그러니 앱에 흐림을 만들라고 지시하면 안 됩니다. 앱에도 흐림은 없습니다.

## 차이 표

| 번호 | 장면(앱 그림 파일) | 요소 | 견본 | 앱 | 무게 | 정당한 차이 후보(근거) |
|---|---|---|---|---|---|---|
| D1 | uc04/06/07/08/10 전부 | 패널 머리의 제목 | `RESULTS`, `RUN AND DEBUG` 꼴. 대문자, `--small` 10.92px, 흐린 색, 자간 .06em(mock 79-80) | `Results`. 12.25px semibold, 대소문자 그대로, 본문 색(`hbs_shell/src/shell_status.rs:337-353`) | 주요(크기 단계) | 없음 |
| D2 | 같음 | 패널 동작 단추의 자리 | 머리 한 줄의 오른쪽에 도구가 들어감(mock 971, ADR 0052 결정 3). Problems도 [Open documents\|Project][Check project]가 머리에 있음 | 머리에는 제목과 ×만 있음. 도구는 본문 위쪽의 별도 줄(results `view/failures.rs:64-113`, run `panel.rs:796-865`, problems `view.rs:915-926`, monitor `form.rs:754-841`) | 주요(배치) | 없음 |
| D3 | 같음 | 머리의 × | 아래 패널 머리에 닫기가 없음(상태 표시줄 아이콘으로 켜고 끔). **Results의 ×는 "Delete records"**(mock 952) | 모든 패널에 "Close panel" ×가 있음 | 경미. 단, 견본대로 삭제를 ×로 옮기면 모양이 겹침 | 없음 |
| D4 | uc07/08/10 | 도구 단추의 꼴 | 아이콘 단추(바탕 없음, 올리면 뜸, 23.8px, ADR 0052 결정 4). 단추 사이 6px | 테두리 있는 글 단추. 높이 28px(`button.rs:149-155`). 사이 간격 0으로 붙어 있음(`flex()`에 gap 없음) | 주요(모양). 간격은 경미 | 없음 |
| D5 | uc07/08/10 | 여백 없는 맨 글 줄 | 모든 글이 구역이나 행 안에 있고 10px 들여 있음 | 왼쪽 여백 0. DUT 경로 줄, `Observation time · 840 ms · Virtual clock`, 결과 위치 줄, Role/Member 이름표, `Unavailable (No manual operation…)` | 경미 | 없음 |
| D6 | uc06/07/08/10 | 상태 표시 | 작은 테두리 칩 `pill`(10.92px, 1px 테두리, 머리 안). 또는 구역 안의 이름-값 행 | 전체 폭으로 색을 깐 띠 `StatusLabel`(12.25px, 아이콘 14px, `button.rs:327-374`). 줄마다 하나씩 쌓임 | 주요(구조, 크기) | 상태에 아이콘과 낱말이 있어야 함(ux.md 3 머리). 칩 꼴로도 지킬 수 있음 |
| D7 | uc08, uc04 Problems | 트리 행의 글자 크기 | 12.25px(`.mock{font-size:--lbl}`, `.row`가 바꾸지 않음. mock 56-58, 90) | **15px**(내용 글꼴 크기). 아래 「실행 기록 글이 큰 까닭」 참고 | 주요(크기 단계. ADR 0053 결정 3의 세 단계를 어김) | 없음 |
| D8 | uc07/08/10 | 장면의 짜임 | 아래 패널 높이 250px, 왼쪽(270)·오른쪽(290) 패널이 열린 채 가운데 열 아래에 있음 | 양옆 패널이 닫혀 아래 패널이 창 폭 전체. 높이 392~476px | 경미(장면 설정) | 없음 |
| D9 | uc08-results-* | 실행 기록 행 | `17:40` 흐린 글 · `Simulation · ecu_a` · 오른쪽에 결과 칩 | 아이콘 + `Record · 20260101T000000Z UTC · Simulation run · Simulation · <폴더> · Exit code n · n B`, 그 뒤에 흐린 `DUT board_a · rails.hbt · …`(`hbs_view_results/src/view.rs:594-620`). 두 언어 모두 `…`로 잘려 DUT와 결과가 안 보임 | 주요(내용) | UTC와 위치 낱말 `기록`은 필수(ux.md 3 규칙 509). 견본의 `17:40`은 이것을 어김. `17:40 UTC`처럼 짧게 보이고 나머지(폴더, 종료 코드, 크기)는 툴팁이나 Details로 보낼 수 있음 |
| D10 | uc08 | 기록 행의 결과 칩 | `1 failed`(빨강), `2 passed`(초록), `stopped`(노랑) | 없음 | 주요(내용) | 없음. 판정 요약은 실행 패널에 이미 있음(`end_facts::summary`) |
| D11 | uc08 | 결과 나무의 구조 | 접히는 나무: 시험 행에 ⌄, 그 아래 evidence 행이 40px 들여져 있음 | 평평한 목록. depth 0, 접기 없음(`record.rs:145-152`). evidence도 같은 높이의 행 | 주요(구조) | 없음 |
| D12 | uc08 | 결과 위쪽의 기록 머리 행 | 없음 | `Simulation run · 00000001 · Record · … UTC · Simulation · D:\…`, `DUT profile · …`, `Test file · …`, `Selection · …`, `Flags · None`, `main · Simulation · Unknown driver`(`record.rs:366-428`) | 주요(내용) | 원천과 드라이버 검증 수준(AGENTS 2절 5·8)은 보여야 함. ADR 0053 결정 4대로 Details 구역에 둘 수 있음 |
| D13 | uc08 | evidence 행 | 흐린 `evidence` + 짧은 확인 글 + 오른쪽 끝에 작은 `engine 0.84 s` | `Event 7 · Simulation · Value on · Origin Setpoint readback · Measurement · 0..0 ns · Virtual · Samples 1 · Longest gap unknown` 한 줄(`words.rs:152-`). 시각이 오른쪽 열로 따로 있지 않음 | 주요(내용) | 출처, 원천, 시계는 필요(규칙 4·5). 짧은 줄 + 툴팁/Details 꼴로 가능 |
| D14 | uc08 | 결과 행 뒤의 덧붙임 | `line 28`(10.92px 흐림, 앞에 6px) | `rails.hbt · Line 4 · Document is not open`을 15px 흐린 글로 바로 붙임(`record.rs:124-144`) | 주요(크기) / 경미(내용) | `Document is not open`은 기록의 줄 축 낱말(ux.md 444). 작게 하거나 툴팁으로 보낼 수 있음 |
| D15 | uc08 | 판정 아이콘 | 실패 ⊗ 빨강, 통과는 시험 아이콘 초록 | 실패는 원 안 !, 통과는 원 안 ✓. 모두 같은 아이콘 색(`tree.rs:803-807`이 `Token::Icon`으로 그림) | 경미(색, 모양) | 색만으로 신호를 주지 않는 규칙은 지켜짐 |
| D16 | uc08 | 구역 머리 `Run history` / `Results` | 없음(330px 왼쪽 열과 나머지, 구분선만. mock 358) | 테두리 구역 둘. 왼쪽 32%(`view.rs:845-861`) | 경미 | 없음 |
| D17 | uc08 en/ko | 위치 줄 | 없음 | `Record · Simulation · event 2 · 0 ns · Virtual clock ·`. 끝에 빈 `·`가 남음. frames가 비면 빈 글이 끼기 때문(`view/playback.rs:126-158`) | 경미(덧붙음) + 결함 | 빈 위치를 아무것도 안 보이는 것은 규칙 6(없는 것은 없다고)에 걸림 |
| D18 | uc08-results-en-* | 도구 줄 | 5개(Failures only, ↑, ↓, Export ⌄, ×) | 13개(아래 대응표). **영어판만 두 줄로 넘어감**(`Source line` 혼자 둘째 줄). 한국어판은 한 줄 | 주요 | 없음 |
| D19 | uc08 | Export 단추 | `Export ⌄`. 글 폭에 맞고 화살표가 뒤 | `☰ Export`. 아이콘이 앞이고 폭이 펼친 목록 폭(≥16rem=224px, `hbs_ui/src/menu.rs:585, 603-607`) | 주요(ADR 0052 결정 5 "글에 맞춰 넓어진다") | 없음 |
| D20 | uc07-debug-* | 실행·디버그 도구 | 머리 오른쪽 아이콘: ▷ Continue, ‖ Pause(꺼짐), ↷ Over, ↓ In, ↑ Out, \| □ Stop, ↻ Rerun, \| 노란 칩. Start, Extend pause, Show results는 없음(Start는 Run 메뉴 F4) | 본문 안 글 단추 두 줄. `Start · Unavailable (Another run is in progress)` `Stop` `Rerun last · Unavailable (…)` / `Continue` `Pause · Unavailable (Run already paused)` `Step Over` `Step In` `Step Out` `Extend pause · Unavailable (No timed bench pause)` | 주요(구조, 배치) | 꺼진 이유는 보여야 함(ux.md 443·510). 견본은 툴팁(`title="Pause F6 · Unavailable (already paused)"`)에 둠 |
| D21 | uc07 | 꺼진 이유를 이름표에 붙임 | 툴팁에 둠 | `button_text`가 이유를 이름표에 붙이고 `.disabled()`로 끔(`hbs_view_run/src/panel.rs:750-764, 822-829`, `debug_controls.rs:309-316`). 키트에는 이유를 툴팁에 넣는 `.unavailable()`이 이미 있음(`button.rs:73-79`) | 주요 | 같음(툴팁 꼴로 지킬 수 있음) |
| D22 | uc07 | 멈춤 상태 | 머리의 노란 칩 `Paused (breakpoint) · line 25` | 파란 info 띠 `Paused · Breakpoint · Execution position · boot.hbt · Line 25`(본문, 전체 폭) | 주요 | 고정 어휘는 `Paused · Breakpoint`(ux.md 449). 견본의 `(breakpoint)`는 고정 어휘가 아님 |
| D23 | uc07 | Run 구역 | 구역 `Run`: Kind `Simulation run · ecu_a` / State `Paused (breakpoint)` / Engine clock `0.84 s` | 띠 `Simulation run`, 이름표 없는 절대 경로 `D:\…\bench-demo\duts/ecu_a.dut.toml`(`\`와 `/` 섞임), 띠 `Running`, 맨 글 `Observation time · 840 ms · Virtual clock`(`panel.rs:886-912`, `debug_controls.rs:345`) | 주요(구조, 내용) | 실행 상태(`Running`)와 디버그 정지는 다른 축(ux.md 446·449)이라 두 행이 맞음. 시뮬레이션의 시계 이름은 `Virtual`이 맞음(ux.md 509). 견본의 `engine`이 부정확함 |
| D24 | uc07 | DUT profiles 구역 | `DUT profiles 1 / 2`, ecu_a Running, ecu_b Not run yet | 장면에 없음. 여러 프로필로 돌릴 때도 구역이 아니라 띠 줄(`series_lines`, `panel.rs:923-927`)로 나옴. 장면이 프로필 하나여서 안 보이는 것으로 추정(추측) | 주요(구조) | 없음 |
| D25 | uc07 | [Inspect \| Breakpoints 2 \| Output] 탭 | 오른쪽에 부속 탭 셋 | 탭 없음. `Position`, `Halt inspection`, `Breakpoints · 0 [Go to line][Remove][Remove all]` 세 열이 나란히 있음(`panel.rs:942-982`). Output은 따로 된 아래 패널. `No breakpoints`는 15px | 주요(구조) | 없음 |
| D26 | uc07 | 읽기 표 | 열 Reading / Value(코드 글꼴 13.1px) / Origin / Source / Clock. 모르는 값은 흐린 `unknown`, `span unknown` | 표가 없음. `Role reading · main.current.value · 0.21 A · Measurement · Simulation · Age 0 ns · Virtual clock` 같은 info 띠 줄(두 줄로 넘어감). `No held resources`, `Target state · probe · Unknown · not read in this run`(경고 띠), `Armed observer …` 줄이 섞임 | 주요(구조, 내용) | 모르는 값을 이유와 함께 보이는 것(규칙 2)과 시계 이름(규칙 4)은 필요. 표의 칸 안에서 지킬 수 있음 |
| D27 | uc07 | 실행 중 위치 | 없음(칩에 `line 25`만) | `Position` 구역에 `Running · Test · … · Line 17`, `Running · step · … · Line 21` | 경미 | 위치 낱말 `Running`(규칙 4). Details 후보 |
| D28 | uc10-monitor-* | 모니터 머리 | 머리 안에 칩 `Simulation run · ecu_a`와 작은 흐린 글 `Effect class: read` | 본문 맨 위에 info 띠 `Simulation run example · Running`. 단계 낱말과 id 사이에 `·`가 없음(`hbs_view_monitor/src/lib.rs:593`) | 주요(배치) | 머리 꼴 `시뮬레이션 실행 <id> · <실행 상태>`는 명세에 있음(ux.md 559) |
| D29 | uc10 | 표 머리 | 10.92px, 흐린 색, weight 500, 아래에 선. `Clock and span`, `Band` | 12.25px, 본문 색, 선 없음(`lib.rs:473-497`). `Clock · Interval`, `Strip` | 경미(크기, 색) | 낱말은 앱 어휘를 따름(ADR 0053 결정 1) |
| D30 | uc10 | 행 | 행마다 아래 선 | 행 선 없음. 행 높이 28px | 경미 | 없음 |
| D31 | uc10 | 값 칸 | 코드 글꼴 13.1px, 글은 따옴표 `"BOOT ecu_a"` | UI 글꼴 12.25px, `BOOT ecu_a`(따옴표 없음) | 경미 | 없음 |
| D32 | uc10 | 시계와 구간, 나이 | `engine 0.80..0.84 s`, `20 ms` | `Virtual · 800000000..840000000 ns`, `0 ns (Virtual · 840000000 ns)`. ns 원값 그대로(`series.rs:131-172`) | 주요(내용) | 시계 이름은 필요(규칙 4). ns 원값과 괄호 속 기준은 필수가 아님. 사람이 읽는 단위와 툴팁 꼴로 가능 |
| D33 | uc10 | 띠(spark) | 레벨 읽기 행에 작은 그래프(90×14) | Strip 열이 비어 있음. 장면에 레벨 판정용 레지스트리나 역할 타입이 없어서로 추정(`series.rs:178-189`, 추측) | 경미(확인 필요) | 없음 |
| D34 | uc10 | 수동 조작 | 한 줄: `Manual [main ⌄][set ⌄][voltage 12 V][limit 2 A][Send]` | info 띠 `Disconnected`, 꺼진 단추 줄 [Read][Verb][Manual request][Enter manual session limit], 위에 이름표 `Role`/`Member`가 붙은 빈 상자 둘(100px), 맨 글 `Unavailable (No manual operation in a simulation session)`(`form.rs:745-883`) | 주요(구조) | 꺼진 이유 표시는 필요(규칙 7). 꺼진 칸 + 툴팁 + 흐린 한 줄 꼴로 가능. 시뮬레이션 실행 중에 `Disconnected` 띠가 나오는 것은 혼동을 줌 |
| D35 | uc04-source-*(Problems) | 파일 행 | `⌄ 🗋 tests/boot.hbt`, 오른쪽 끝에 개수 `1` | `🗋 D:\hbstudio-wt\…\tests\boot.hbt` 절대 경로, 접기 없음, 개수 없음(`hbs_view_problems/src/rows.rs:429-433, 462-469`) | 주요 | 없음 |
| D36 | uc04 | 층 요약 행 | 없음 | `Text: Problem 0, Warning 0, Unresolved 0, Hint 0 · Current`, `Registry: …`, `DUT profile and bench · ecu_a.dut.toml: …`(`rows.rs:344-389, 434-443`). 영어판은 셋째 행이 `…`로 잘림 | 주요(내용) | 층을 나눠 보이는 것(규칙 3), 돈 층만 0(ux.md 527). `Current`는 생략 가능([출발점], ux.md 513). 개수 + 툴팁/Details 꼴 후보 |
| D37 | uc04(코드로 본 것, 장면에 발견 없음) | 발견 행 | `⚠ 26:57`(흐림, 52px) + 메시지 | 이름표 `Warning · <층> · <kind> · 26:57`, 흐린 덧붙임 `메시지 · Current`(`rows.rs:238-260`) | 주요(추측: 그림으로 확인 못 함) | 층 낱말(규칙 3). 작게 줄일 수 있음 |
| D38 | uc06-run-settings-* | 창의 크기와 틀 | 680px, 위에서 60px. 머리 줄(제목 12.25 semibold, 아래 선, × 닫기). 본문 안쪽 14/16px. 뒤를 어둡게 하는 막(`.scrim`) | 약 536px(내용 폭), 위에서 28px, 높이 0.85×min(창,616)(`settings.rs:1965-1972`). 제목 `Run setup`이 14px로 테두리에 붙어 여백 없음. × 없음. 테두리는 포커스 색. 막 없음(`hbs_ui/src/modal.rs:427-456`에 배경 없음) | 주요 | 없음 |
| D39 | uc06 | 목록 위의 띠 | 없음. 대상은 구역 안의 [Simulation\|Bench]이고 Bench는 꺼짐+툴팁 | info 띠 `Simulation run`, 경고 띠 `Unavailable (no connected bench)`, `DUT profile <절대 경로>` 행(`settings.rs:1883-1911`) | 주요 | `벤치 선택 불가`는 Warning 라벨(ux.md 550). 나뉜 고르기 옆에 둘 수 있음 |
| D40 | uc06 | Tests 구역 | 세 줄. 파일 체크박스 + 흐린 시험 제목들. 머리 힌트 `1 of 3 files chosen` | 한 스크롤 목록에 범위 선택(`File · <절대 경로> Selected`, `Test · …` ×2, `Tag Unavailable(…)`, `Test at cursor Unavailable(…)`)과 프로젝트 파일 전부(`Test file · commands/power.hbt` 포함)가 14줄 넘게 이어짐. `Target and profiles`와 `Options`는 같은 목록의 접힌 아래쪽에 있고 스크롤바가 안 보임(`settings.rs:66-111`) | 주요(구조, 길이) | 꺼진 범위의 이유 표시는 필요(ux.md 511) |
| D41 | uc06 | 체크 표시 | 네모 체크박스(켜면 채우고 ✓) | 켜짐은 원 안 ✓(`Icon::Success`), 꺼짐은 빈 네모(`settings.rs:1634-1637`). 모양이 서로 다름 | 경미 | 없음 |
| D42 | uc06(코드로 본 것, 그림은 접힌 아래) | Options | 토글 스위치 + 제목 + 한 줄 설명 | 행 끝에 `Selected`/`Not selected` 글과 ✓/□ 아이콘. 설명 없음(`settings.rs:203-234`) | 주요(ADR 0053 결정 3 "옵션에는 한 줄 설명") | 없음 |
| D43 | uc06(코드) | DUT profiles와 Image | 한 줄 체크박스 `ecu_a ecu_b · One run per profile`. `Image [Not chosen][Browse…]` | `DUT profile · <절대 경로>` 행을 프로필마다 하나씩. `Image · <이름>` 행(눌러야 경로 창이 열림, Browse 단추 없음, `settings.rs:175-222`) | 주요 | 없음 |
| D44 | uc06 | 아래 줄 | 안쪽 10/16px. 왼쪽 흐린 `No documents to save`, 오른쪽 [Cancel][Run 주 단추] | [Cancel][Run]이 창 오른쪽 아래 테두리에 바로 붙음(여백 0). 왼쪽 글 없음. 저장 목록은 단추 뒤에 나옴(`settings.rs:1949-1964`) | 주요(배치) | 없음 |
| D45 | uc06, uc07 | 경로의 구분자 | 짧은 이름 | `…\bench-demo\duts/ecu_a.dut.toml`(`\`와 `/` 섞임) | 경미 | 없음 |
| D46 | 글자 크기(종합) | 같은 역할인데 단계가 다른 글 | 제목 14(한 단계 위), 본문 12.25, 보조 10.92(ADR 0053 결정 3) | 트리 행과 덧붙임 15(D7, D14). 패널 제목 12.25(D1). 표 머리 12.25(D29). 칩 12.25+14px 아이콘(D6). 값 12.25(UI 글꼴, D31). Run setup 제목 14(D38). VirtualList 안의 빈 목록 글과 맨 글 15(`hbs_ui/src/list.rs:270-273`: `No breakpoints`, `No observations to display`, 실행 설정의 `Target` 이름표. 마지막 둘은 코드로 본 추측) | 주요 | 없음 |
| D47 | 언어와 테마 | 언어나 테마에서만 생기는 것 | — | 영어판만: 결과 도구 줄 두 줄(D18), Problems 셋째 요약 행 잘림(D36). 두 언어 공통: 기록 행 잘림(D9), 멈춤 들여다보기 줄이 두 줄로 넘어감. 테마에서만 생기는 잘림이나 겹침은 없음. 참고(내 몫 밖): uc07/uc10의 상태 표시줄 항목마다 `· Unavailable (Running)`이 붙어 견본보다 훨씬 김 | 경미 | — |

## 결과 도구 줄 단추와 견본 자리의 대응

| 앱 단추(en / ko) | 견본에서의 자리 |
|---|---|
| Delete selected record / 선택한 기록 삭제 | 머리 오른쪽 끝 아이콘 ×(title "Delete records"). 앱 머리의 ×(패널 닫기)와 자리와 모양이 겹침 |
| Failures only / 실패만 보기 | 머리의 글 단추 [Failures only] |
| Previous failure row / 이전 실패 | 머리의 아이콘 ↑. Run 메뉴 "Previous failure" |
| Next failure row / 다음 실패 | 머리의 아이콘 ↓. Run 메뉴 "Next failure" |
| ☰ Export / ☰ 내보내기 (JUnit XML·CSV·줄 CSV) | 머리의 [Export ⌄](구분선 뒤). Run 메뉴 "Export record ▸" |
| Go to start / 처음으로 | 없음 |
| Step Back / 한 걸음 뒤로 | 없음 |
| Continue / 계속 | 결과 패널에는 없음. Debug 메뉴의 Continue F5는 실행의 명령이지 기록 걷기가 아님 |
| Step Over / Step In / Step Out | 결과 패널에는 없음. Debug 메뉴 F10 / F11 / Shift+F11(위와 같은 단서) |
| Go to end of record / 기록 끝으로 | 없음 |
| Source line / 원본 줄 | 없음 |
| (머리) × Close Results panel | 없음(견본의 아래 패널에는 닫기가 없고 상태 표시줄 아이콘으로 켜고 끔) |

기록 걷기 단추 여덟(Go to start부터 Source line까지)은 견본에 자리가 없습니다. 기능은 ADR 0053 결정 9에 따라 남겨야 하므로, 어디에 둘지는 주도 세션이 정해야 합니다.

실행·디버그 쪽도 같습니다. Start, Extend pause, Show results는 견본의 도구 줄에 없습니다. Start는 Run 메뉴 "Start run… F4", Show results는 Run 메뉴에 있고, Extend pause는 견본 어디에도 없습니다.

## 실행 기록 글이 큰 까닭

실행 기록 행은 15px이고 둘레의 글은 12.25px입니다. 약 1.22배 큽니다.

- 결과 보기의 실행 기록과 결과는 둘 다 키트의 `Tree`입니다(`D:\hbstudio-wt\g1\crates\hbs_view_results\src\view.rs:84-102`).
- `Tree`의 뿌리가 `.text_size(px(metrics.content_font_size()))`와 같은 줄 높이를 씁니다(`D:\hbstudio-wt\g1\crates\hbs_ui\src\tree.rs:951-955`).
- 행의 이름표와 흐린 덧붙임은 `TruncatedLabel::…content_style(true)`입니다(`tree.rs:811-816`, `tree.rs:880-886`). 이것이 내용 글꼴 크기로 IBM Plex Sans KR을 그립니다(`D:\hbstudio-wt\g1\crates\hbs_ui\src\label_text.rs:84-90`, 53-57).
- 내용 글꼴 크기는 설정 8(기본 15)입니다. UI 본문은 0.875×14 = 12.25입니다(`D:\hbstudio-wt\g1\crates\hbs_ui\src\metrics.rs:92-98`, 35).
- 같은 패널 안의 다른 글은 모두 12.25입니다. 구역 머리 `Run history`(`surface.rs:257`), 단추(`button.rs:157-161`), 위치 줄(`focus.rs:23-24`)이 그렇습니다. 그래서 트리 행만 튀어 보입니다.
- 행 높이는 견본과 거의 같습니다(ceil(1.6×14)=23px, `metrics.rs:120-122`). 그 안에 15px 글이 들어가 더 빽빽해 보입니다.
- 견본의 `.row`는 크기를 따로 정하지 않아 12.25px입니다(mock 56-58, 90).
- 같은 원인이 다른 곳에도 있습니다. Problems(`hbs_view_problems/src/view.rs:252, 277`), 프로젝트 트리(`hbs_view_explorer/src/view.rs:189`), 개요와 그 밖의 `Tree`를 쓰는 곳이 모두 15px입니다. `VirtualList`의 뿌리도 내용 크기라서(`list.rs:270-273`) 빈 목록 글과 맨 글이 15px입니다.
- 결과 화면에서 "유독" 커 보이는 까닭은 추측입니다. 좁은 왼쪽 열에 한 줄짜리 긴 이름표가 12.25px 구역 머리와 위치 줄 바로 아래에 있기 때문으로 봅니다. 이 장면에서는 왼쪽 프로젝트 트리가 닫혀 있어 다른 트리와 견줄 것이 없었습니다.
