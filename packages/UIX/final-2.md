# 마지막 고침의 확인 2. 아래 패널, 설정, 키트
- 본 그림: 75장
  - 견본 9장: full-m-run, -results, -monitor, -problems, -settings, -source, -welcome, -bench, -conversation(지적 ②의 권한 카드).
  - 장면 36장: uc06-run-settings, uc07-debug, uc08-results, uc10-monitor, uc04-problems, uc13-settings, uc01-welcome, uc03-project, uc09-bench의 영어·한국어 × One Dark·One Light.
    - 영어 One Dark는 원래 크기로 봤다.
    - 나머지 세 그림은 아래 패널(또는 설정 창 전체, 왼쪽 패널)을 잘라 쌓아서 봤다.
  - 확대·축소 23장: 모두 원래 크기로 봤다.
  - 그 밖 7장: `monitor-menu\` 5장(머리 메뉴를 연 모니터), uc11-conversation-en-dark, uc12-packs-en-dark.
- 대상: `D:\hbstudio-wt\g1` 커밋 `474e40c9`의 `target\uix\shots`. 코드는 `2b559804..474e40c9`의 차이를 읽기만 했다.
- 재는 법: 앞 대조와 같다(`crop.ps1`, `ink.ps1`). 같은 낱말의 잉크 폭·높이와 화소 색을 쟀다. 잘라 낸 그림은 `recompare\F2crops\`에 있다.

## F 번호마다
| F | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| F2 | 고쳐짐 | (+4에서 표 아래 가로 막대가 보인다(x 348~928, y 약 765). Age 머리와 `820 ms`가 보기 영역 끝에서 잘리는 것은 스크롤 영역의 가장자리라 J56·J57대로다. 기본 네 그림에는 Age와 Strip 열, 두 계열의 추세가 다 보인다. 막대를 끝까지 끈 그림은 없다. 시험 `uix::dragging_the_zoomed_monitor_bar_reveals_the_ages_and_simulation_strips`가 그 위치에서 Age·`820 ms`·Strip·두 추세가 보기 영역 안에 있는지 검사한다) | uc10-monitor-en-dark-zoom+4, uc10 ×4 |
| F6 | 고쳐짐 | (+4에서 Button depth의 네 선택지와 Reset이 한 줄이다. 오른쪽에 세로 막대(x 813~819, 손잡이 y 40~378)가 있고, 바닥 줄 `Bench state: Disconnected`와 `Defaults: …`가 보인다. UI font size 행이 바닥 줄 위에서 끊기는 것은 스크롤 가장자리다. 끝까지 내린 그림은 없다. 시험 `wheel_and_scrollbar_reveal_the_last_setting_above_the_fixed_footer`가 있다. 기본 네 그림은 그대로 맞다) | uc13-settings-en-dark-zoom+4, uc13 ×4 |
| F9 | 고쳐짐 | (흐린 시험 제목이 본문 단계다. 앱/견본: `Boot` 25/25, `Marker` 37/38, `RAM` 24/23, 같은 행의 파일 이름 79/78. 네 그림이 같다. +4에서 `Boot` 32(×1.29), 파일 이름 101이다. 코드 `settings.rs` 1888은 파일 행의 제목에서 `.secondary()`를 뺐다. 범위 행의 이유 글(`Unavailable (…)`)만 보조 단계다) | uc06 ×4, +4 |
| F10 | 고쳐짐 | (영어 칩은 `1 failed`, `2 passed`, `Stopped`다(`words.rs` 63, `ux.md` 450·972). 한국어 칩은 `실패 1`, `통과 2`, `정지 완료`다. 한국어 Running 두 줄은 `test · Boot banner and current · …`, `step · Start the target · boot.hbt …`이고 −2에서는 `… · 17줄`, `… · 21줄`까지 보인다. 코드 `panel.rs` 473~475는 `test`·`group`·`step`을 그대로 쓴다. 중단점 상태 글은 `breakpoints.rs`의 `"{}줄에서 멈춤"`이다. 시험 `a_moved_breakpoint_names_the_one_based_stop_line_in_both_languages`가 `25줄에서 멈춤`을, `fx_ui2`·`fx_ui2b`·`run/mod.rs`가 `실행 중 · test …`, `실행 중 · group …`을 확인한다) | uc08 ×4, +4, uc07 ×4, uc04-source-ko ±, 코드 |
| F11 | 고쳐짐 | (Problems의 Registry 층 행과 `5:8` 진단 행의 물음표가 오류 색이다. 가장 진한 화소가 One Dark `#D07277`, One Light `#D36151`이다. 편집기 띠, 도구 줄, 상태 표시줄, Command 머리의 같은 아이콘과 같은 색조다. 진하기 차이는 안티에일리어싱이다. 한국어도 같다. 인자 폼 쪽은 그림이 없다. 코드 `rows.rs` 508이 `DiagnosticKind::Unresolved.icon()`과 `StatusTone::Error`(곧 `Token::Error`, `DiagnosticKind::Unresolved.color()`와 같다)를 쓴다. 시험 `all_ten_hand_forms_preserve_the_declared_fields_and_raw_arguments`가 `Icon::Unresolved`를 본다) | uc04-problems ×4, +4, 코드 |
| F12 | 고쳐짐 | (경고 칩 네 변이 One Dark `#DEC184`, One Light `#A48819`이고 안은 패널 바탕 `#2F343E`·`#EBEBEC`다. 실행 머리 칩과 결과 `Stopped` 칩, 두 언어에서 같다. 실패·통과·정보 칩도 상태색 테두리다: 실패 `#D07277`·`#D36151`, 통과 `#A1C181`·`#669F59`, 모니터 정보 `#74ADE8`·`#5C78E2`. One Light에서도 테두리가 보인다) | uc07 ×2, uc08 ×4, uc10 ×2 |
| F13 | 고쳐짐 | (진단 수 끝에서 팩 아이콘까지 잉크 간격이 19 px다(앞 10 px). 상태 표시줄의 항목 사이는 19·20·19 px다. 한국어도 19 px 대 18~21 px다. 범위 밖의 남은 것: 진단 수 안쪽 간격(아이콘→수 2 px, `0`→`⚠` 2 px)은 상태 표시줄(6 px, 19 px)과 여전히 다르다. A4-N4의 뒷부분이고 F13의 줄은 아니다) | uc08·uc04-problems ×4 |
| F14 | 고쳐짐 | (세 이력 행 앞에 문서 아이콘이 없다. 판정 칩은 오른쪽에 남았다. 네 그림과 +4가 같다. 아이콘 자리였던 빈칸은 「새 경미」 1에 적었다) | uc08 ×4, +4 |
| F16 | 고쳐짐 | (Run 열과 Inspect에 세로 막대가 보인다. 기본에서 Run x 544~546(손잡이 y 615~805), Inspect x 1105~1107이다. 손잡이 색은 One Dark `#5D616B`, One Light `#B6B6B9`다. +4에는 Inspect의 가로 막대(y 797)도 있다. 손잡이를 보면 `DUT profiles` 머리 아래에 내용이 더 있음을 알 수 있다. −2에서도 보인다. 실행이 없는 장면은 넘치지 않아 막대가 없다) | uc07 ×4, +4, uc04-source ±, uc03-project ×4 |
| F17 | 고쳐짐 | (실행이 없을 때 DUT 행이 `ecu_a`다(uc06 ×4, uc09 ×4, uc04-csv-table·csv-refused +4, uc09-bench ±). 고른 프로필이 없으면 `No DUT profile selected`/`DUT 프로필을 고르지 않음`이다. 파일 이름은 툴팁에 있다(코드 `panel.rs` 1219~1226, 실행 중 행은 1186~1196). 수동 줄은 `Manual [Role ⌄][Member ⌄][Send]`이고 끝의 `…`가 없다. 머리 더 보기 메뉴에 `Enter manual session limit` + `Unavailable (no manual operation in a simulation session)`와 `Close panel`이 있다. 한국어는 `수동 세션 한계 입력`, `쓸 수 없음(…)`, `패널 닫기`다. 콤보 자리 글의 잉크 높이는 `Manual`, `Send`와 같다(y 799~807, 9 px. 앞 회차 11 px). 한국어도 799~809로 같다) | uc10 ×4, +4, monitor-menu 5장, uc06 ×4 |

## 새 주요
| 번호 | 장면 | 무엇 | 견본 또는 판정 | 앱 |
|---|---|---|---|---|
| 없음 | | | | |

## 새 경미(묶어서)
1. uc08 ×4, +4: 이력 행의 문서 아이콘은 없어졌다. 그러나 나무의 펼침 자리가 비어 남아, 시각이 패널 가장자리에서 26 px 들어가 시작한다(견본 12 px, 같은 패널의 `Record ·` 줄 7 px). +4에서는 이 빈칸만큼 DUT 이름이 더 잘린다(`Simulation · boa…`).
2. uc13 +4: Button depth의 설명이 약 100 px 폭으로 눌려 네 줄이 된다(`How buttons / and floating / surfaces stand / out.`). 잘리거나 겹치지는 않는다. 코드 기준으로 설명 최소 폭이 2 rem이다.
3. 코드에서만 본 것. 실행이 없을 때 DUT 행 툴팁은 프로필의 전체 경로(`frame.dut`)이고, 실행 중 행 툴팁은 파일 이름이다. 내 영역 밖의 것도 있다.
   - 한국어 `"줄 {}"`가 대화 칩(`hbs_view_conversation/src/chips.rs` 60·62)에 남아 있다. J50의 `n줄` 꼴이 아니다.
   - Inspect의 자원 보유자 낱말 `HeldBy::Test`가 `테스트`로 옮겨진다(`inspection.rs` 209). J61의 블록 낱말에 드는지는 판정할 일이다.

## 소유자의 세 지적
- **① 처음 켤 때 왼쪽의 벤치 단추: 풀렸다.**
  - uc01-welcome 네 그림: 왼쪽은 Project 머리와 `No folder open`/`열린 폴더 없음` 한 줄뿐이다. 아래는 Run and debug(`Target not selected`, `No DUT profile selected`)이고, 단추 격자는 없다.
  - uc03-project 네 그림: 왼쪽은 TEST SCRIPTS, COMMANDS, DUT PROFILES 세 구역의 트리다.
  - uc09-bench 네 그림: 견본 full-m-bench와 같은 짜임이다. 차례는 다음과 같다.
    - Bench 구역(Bench file, State, Ledger)
    - `[Discover] [Connect] [Arm…]`
    - 넓은 `Make safe … Ctrl+Shift+F12`
    - 이유 한 줄
    - `Devices in bench file` 아래 장치 다섯
  - 같은 짜임이 +4와 −2(영어·한국어)에서도 유지된다.
- **② 같은 역할의 글이 같은 크기인가: 예외 셋이 모두 풀렸다.** 앱/견본의 잉크 폭(px)이다.
  - 실행 설정의 시험 제목: `Boot` 25/25, `Marker` 37/38, `RAM` 24/23. 같은 행의 파일 이름은 79/78이다. 잉크 높이는 둘 다 y 144~154로 같다. 앞 회차는 `Boot` 22였다. 네 그림이 같다.
  - 모니터 수동 줄의 콤보 글: 자리 글 `Role` 23, `Member` 45. 같은 줄의 `Manual` 39, `Send` 26과 잉크 높이가 모두 y 799~807(9 px)이다. 앞 회차에는 콤보 글만 11 px였다. 한국어 `역할`·`멤버`도 `수동 조작`·`보내기`와 같은 799~809다. +4는 모두 781~792다.
  - 권한 카드 제목: `Permission` 62/62, `request` 43/42다. 굵은 본문이고 잉크 높이는 11 px로 같다. 흐린 경로 줄 `tests/boot.hbt`는 70/70이다. 앞 회차는 한 단계 작았다.
  - 따로 견준 것: 결과 칩 낱말, 이력 `Simulation` 58(견본 58), Run 구역 제목 `Run` 21/21은 그대로 맞다.
- **③ 확대·축소 23장: 잘림, 겹침, 사라짐은 없다. 주의할 곳이 하나 있다.**
  - 앞 회차에 깨졌던 여섯 곳은 그림에서 모두 풀렸다.
    - 설정 창: Reset이 같은 줄에 있고 세로 막대가 있다.
    - 모니터·CSV: 가로 막대가 있고 Params가 보인다.
    - 다이어그램: Selected가 범례 위에 쌓인다.
    - 팩 목록: 큐브 아이콘이 약 15 px이고 `std 0.7.1`, `acme.relay8 0.1.0`이 보인다. 상태 낱말 `Product location (verified)`가 온전하다.
    - CSV 빵부스러기: `t… › a… › 1`이다.
  - 보기 영역 끝에서 글이 잘리는 곳은 모두 그 방향의 막대가 함께 보인다(J56·J57).
    - 모니터의 Age, CSV의 WindowTime, CSV 거부의 Original
    - 설정 창 UI font size 행, 실행 설정의 Target and profiles 머리
    - Run 열의 DUT profiles, Inspect의 Origin 열
  - 겹침: 23장 어디에도 없다. 메뉴 팝업, 팔레트, 모니터 머리 메뉴는 창 안에 들어간다. Steps +4의 Timeline 이름표와 `Anchor — 3 s`도 겹치지 않는다.
  - 비례: 글과 행이 함께 커진다. 예: `Boot` 25→32, `Manual` 39→51, `tests/boot.hbt` 79→101, 모니터 수동 줄 높이 9→12 px. −2 네 장은 다 보이고 Running 값이 끝까지 읽힌다.
  - 주의(내 장면 밖, uc12-packs +4): 팩 상세가 목록 아래로 쌓이면서 Pack 구역의 Permission 행까지만 보인다. License, Contents, Drivers, Types는 아래에 있지만 세로 막대가 없어, 그 구역이 사라진 것처럼 보인다. 기본 크기 uc12-packs도 Types 아래가 넘치는데 막대가 없다(x 1094~1109에 손잡이 화소 없음). J57의 「여기에 드는 곳」 목록에는 없지만 첫 문장(넘치는 스크롤 영역은 막대를 보인다)에는 걸린다. 앞 대조 C4의 「확인하지 못한 것」에서는 「스크롤 밖」으로만 적혔다. 주도 세션이 판정할 일이다.

## 확인하지 못한 것
- **스크롤한 상태.** 다음 넷은 그림이 모두 맨 위 또는 맨 왼쪽이다.
  - 모니터 +4의 막대를 끝까지 끈 Strip
  - 설정 +4를 끝까지 내린 Content font size
  - Run 열을 내린 DUT 프로필 행
  - Inspect를 내린 관측자 줄

  앞의 둘은 시험 이름이 있다. Run 열과 Inspect의 세로 막대로 끝까지 닿는지 보는 전용 시험은 찾지 못했다. `run-summary-column`의 범위만 보는 시험은 있다.
- **툴팁.** DUT 행의 파일 이름, 결과 칩의 세부, 콤보 이름은 코드로만 봤다.
- **장면이 없는 것.**
  - Command의 인자 폼 쪽(F11), Breakpoints 탭의 `25줄에서 멈춤`(F10): 코드와 시험으로만 봤다.
  - 여러 프로필 실행의 `1 / 2`
  - 벤치 연결 때 모니터 수동 줄의 활성 폼과 머리 메뉴 항목
- **확대 그림이 없는 것.** 한국어와 One Light의 +4(원문·벤치 말고는), 설정 창의 −2.
