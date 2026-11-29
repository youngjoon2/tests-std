## 화면 대조 결과 (견본 6판 ↔ 앱 pkg/UIX 52a9d8d9)

견본과 다른 곳은 53곳이고, 같은 원인끼리 묶은 수다. 가장 큰 원인은 네 가지다.
- **트리 글자가 큼:** 트리의 행 글과 메모는 내용 글꼴 15px로 그려진다(`hbs_ui/src/tree.rs` 952, `tooltip.rs` 131-135). 견본은 행 글 12.25px, 개수·경로는 10.9px다.
- **구역 머리가 보통 행임:** 왼쪽 트리의 구역 머리가 다른 행과 같은 트리 행으로 그려진다.
- **Bench 패널이 견본과 다름:** 단추 11개와 상태 띠를 늘어놓았고, 견본의 Bench 구역(Bench file, State)과 장치 목록이 없다.
- **Command 패널의 내용이 다름:** 키워드 줄에 대해 원문 한 줄과 값 폼만 보인다.

파일, 시각, 색 값, 줄 번호는 앱 그림, 픽셀 표본, 코드에서 확인했다. Folders 보기, Outline, 펼친 DUT 프로필, 팩 명령의 Command 패널은 앱 그림이 없어 코드로만 판단했다.

| 번호 | 장면(앱 그림 파일) | 요소 | 견본 | 앱 | 무게 | 정당한 차이 후보(근거) |
|---|---|---|---|---|---|---|
| B1 | uc03-project, uc04-source, uc09-bench, uc11-review (en/ko, dark/light 모두) | 패널 머리(왼쪽·오른쪽 공통) | 제목은 작은 대문자 흐린 글(--small, 자간)이고 뒤에 대상 이름이 붙는다(PROJECT bench-demo, OUTLINE boot.hbt, BENCH desk3, COMMAND expect). 오른쪽에 그 패널의 도구가 있다(Project는 [Tests\|Folders]와 …, Bench와 Command는 …, Conversation은 [Claude ▾]와 [+]). 닫기 ×는 없다. | 제목은 보통 대소문자 굵은 글("Project", "Bench", "Command", "Conversation")이고 대상 이름이 없다. 오른쪽에 ×가 늘 있다. 머리에 있는 도구는 Bench의 …뿐이다(`hbs_shell/src/shell_status.rs` 328-385, `assembly_register.rs` 469). | 주요 | 없음 |
| B2 | uc03, uc04 | [Tests\|Folders] 자리 | 머리 줄 안의 작은 나뉜 고르기다. 고른 쪽은 보통 글색에 떠오른 바탕이다. | 본문 첫 줄에 있다. 패널 너비 가득한 테두리 상자에 두 단추가 왼쪽으로 붙어 있고, 고른 쪽 글이 강조색 파랑이다(`hbs_view_explorer/src/view.rs` 683-705). | 주요 | 없음 |
| B3 | uc03, uc04 | 태그 거르기 칸 "Filter by tag" | 없다. | 고르기 아래에 패널 너비 입력 칸이 늘 보인다. | 주요 | 후보: 계약 49.2가 "트리 위의 태그 거르기 칸"을 정한다(view.rs 1-2행). 기능은 그대로 둔다(ADR 0052 결정 8). 늘 보이는 칸을 견본처럼 없앨지는 계약 쪽 판단이 필요하다. |
| B4 | uc03, uc04 | 구역 머리(TEST SCRIPTS, COMMANDS, DUT PROFILES) | 따로 된 띠다. 접기 표시, 작은 대문자 흐린 굵은 제목, 제목 뒤의 흐린 (i)(툴팁이 그 (i)에 있음), 오른쪽 끝 개수 순이다. 바탕은 tabbar색이고 위아래 구분선이 있으며, 구역 사이가 6px 떨어진다. | 보통 트리 행이다. 접기 표시 다음에 (i) 아이콘이 제목 앞에 오고, "Test scripts 8"처럼 15px 보통 글 바로 뒤에 개수가 붙는다. 바탕과 구분선이 없다. 툴팁은 행 어디에 올려도 뜬다(`rows.rs` 227-247, view.rs 715-745). | 주요 | 없음 |
| B5 | uc03, uc04 | 트리 글자 단계 | 행 글은 --lbl 12.25px이다. 개수, 경로 메모, chosen은 --small 10.9px이다. | 행 글과 메모(개수, 경로, Selected) 모두 15px이다(tree.rs 952, TruncatedLabel `content_style(true)`). 행 높이는 23px로 견본(22.4px)과 같아 글이 꽉 차 보이고 자주 잘린다(`tests\stream_faul…`, `duts\ecu_a.dut.to… Selec…`). | 주요(크기 단계, ADR 0053 결정 3) | 없음 |
| B6 | uc03, uc04 | 개수 자리 | 파일 행과 구역 머리의 개수가 오른쪽 끝에 흐린 작은 글로 정렬된다. | 이름 바로 뒤에 붙는다. 메모를 detail로 왼쪽부터 그린다(tree.rs 870-888). | 주요 | 없음 |
| B7 | uc03, uc04 | 행 아이콘과 색 | 파일은 file(흐린색), 테스트는 플라스크(초록 --ok), 명령은 group(보라 --kw), DUT는 chip(주황 --num), 역할은 role(파랑), 시뮬레이션 모델은 monitor다. | 파일, 명령, DUT 모두 File 아이콘이고 테스트는 아이콘이 없다(rows.rs 308, 320, 675). 전부 같은 회색 Token::Icon이다(tree.rs 803-807). | 주요(아이콘), 경미(색) | 부분: ux.md 3절 「라벨의 아이콘」의 탐색 행이 "테스트 행에는 아이콘이 없다"([출발점], 49.4.3)고 해서 견본과 어긋난다. 문서를 고칠지 판단이 필요하다. |
| B8 | uc03, uc04 | 행 이름 | `tests/boot.hbt`처럼 빗금(/)을 쓴다. 명령 메모는 `commands/power.hbt`, DUT는 `ecu_a.dut.toml`(폴더 없이)이다. | 역빗금을 쓴다(`tests\boot.hbt`, `commands\po…`). DUT도 `duts\ecu_a.dut.toml`처럼 폴더가 붙는다(rows.rs 322). | 경미 | 없음 |
| B9 | uc03, uc04 | 고른 DUT 표시 | 오른쪽 끝에 강조색 작은 "chosen"이 있다. | 이름 뒤에 흐린 15px "Selected"(ko 고름)가 붙고 "Selec…"로 잘린다(rows.rs 323-327). | 경미 | 낱말: "Selected"/"고름"은 앱의 어휘다(ADR 0053 결정 1, design.md UC-3). 모양(강조색, 오른쪽, 작은 글)은 견본대로 할 수 있다. |
| B10 | uc03, uc04 | 들여쓰기와 여백 | 구역 머리는 트리 밖의 띠다. 파일 행은 깊이 0(왼쪽 8px), 테스트는 깊이 1이다. 행이 패널 끝까지 닿는다. | 구역 머리가 깊이 0 행이라 파일은 깊이 1, 테스트는 깊이 2로 한 단계씩 더 들어간다(rows.rs 270, 286). 패널 안쪽 여백 7px과 트리 테두리 1px이 있다(view.rs 677). | 경미 | 없음 |
| B11 | uc04 | 고른 행 | 편집기의 지금 테스트(Boot banner and current)가 트리에서 골라져 있다. 모양은 sel-row 바탕에 1px focus 테두리다. | 트리가 활성 문서와 커서를 따라 고르지 않는다. 앱에서 Tree::select를 부르는 곳이 없다. 고른 모양은 바탕색만 있고 줄 테두리가 없다(tree.rs 784-788). 포커스를 받으면 트리 전체에 테두리가 그려진다(956-961). | 경미 | 없음 |
| B12 | (코드만) | DUT 프로필을 펼친 모양 | 하위 머리가 두 줄 있다: "ROLES · names the tests use for devices", "SIMULATION MODEL · how the simulated board answers". 역할 행은 role 아이콘, 이름, 흐린 타입이다. 모델 행은 monitor 아이콘에 파일 이름이다. | 하위 머리가 없다. 역할 행과 모델 행 모두 Info 아이콘이고, 모델 행은 이름에 "Simulation model" 메모가 붙는다(rows.rs 340-375). | 주요(소유자가 "roles…가 무슨 역할인지 모르겠다"고 한 자리) | 없음 |
| B13 | uc03, uc04(툴팁) | 구역 (i) 설명 | 세 구역 모두 뜻을 풀어 쓴 문장이다. 예: "One file per board type. It names the roles the tests use…" | 짧은 구절이다: "Expand a script to see its tests", "Groups declared in project scripts", "Board roles, device types and simulation model"(rows.rs 62-77). | 경미 | 없음 |
| B14 | (코드만) | Folders 보기 | 맨 위에 프로젝트 뿌리 행 "bench-demo"가 있고 그 아래가 깊이 1이다. 테스트 행에 플라스크가 있다. | 뿌리 행이 없다(항목이 깊이 0부터, rows.rs 424-467). 테스트 행에 아이콘이 없다. 거르기 칸은 그대로 있다. | 경미 | 거르기 칸은 B3와 같다. |
| B15 | (코드만) | Outline 패널 | 머리는 "OUTLINE boot.hbt"다. setup, teardown, step 행은 list 아이콘이고 테스트는 플라스크다. 이름 뒤에 흐린 "line 7", "step, line 21"이 붙는다. 테스트 행은 펼치고 접는다. | 아이콘, 줄 번호 메모, 펼침이 모두 없다. 모든 행이 이름만 있는 잎이다(`hbs_view_source/src/outline.rs` 207-219). 머리는 "Outline"이다. | 주요 | 없음 |
| B16 | uc03, uc04 | Project 머리의 … | 있다. | 없다(header_menu는 Bench에만 있음). | 경미 | 없음 |
| B17 | uc09-bench | Bench 패널 여백 | 안쪽 여백 10px과 12px, 요소 사이 10px이 있다. | 여백도 간격도 없다. 상태 띠, 단추, 글이 패널 왼쪽 끝(x=0)에 닿고 단추끼리 붙어 있다(`hbs_view_bench/src/lib.rs` 750-796). | 경미(간격). 다만 소유자가 말한 "조잡"의 큰 몫이다. | 없음 |
| B18 | uc09-bench | Bench 구역 | "Bench" 구역에 (i)(벤치 파일이 하는 일)가 있고, 안에 키·값 두 줄이 있다: Bench file은 desk3.bench.toml, State는 Not connected다. | 벤치 파일 이름이 패널 어디에도 없다(상태 표시줄 "Bench · Not selected"뿐). 상태는 맨 위 파란 띠 "(i) Disconnected"로만 보인다. 구역, 키 이름, (i)가 없다. | 주요 | 부분: 낱말은 ux.md 3절 장비 축의 "Disconnected/연결 안 됨"이 맞다(견본의 Not connected는 예시다). 상태 라벨에는 아이콘과 문구가 함께 있어야 한다([요구]). 견본의 State 키·값 줄 안에 아이콘과 낱말을 넣어 보일 수 있다. |
| B19 | uc09-bench | 단추 | 한 줄에 [Discover][Connect][Arm…]이 있고, 아래에 넓은 [Safe state] 줄 하나가 있다. | 단추 11개에 [Reread energization ledger]가 더 있다. "Bench configuration" 머리 아래 4개, 머리 없는 줄 7개가 폭에 따라 들쭉날쭉 감긴다(아래 Bench 절). | 주요 | 부분: 기능은 남겨야 한다(ADR 0052 결정 8). design.md UC-9는 "그 명령들은 벤치 메뉴와 패널 머리의 [..]에도 있다"고 한다. |
| B20 | uc09-bench | 안전 상태로 단추 | 단추 줄 아래의 따로 된 넓은 줄이다. 방패 아이콘, 왼쪽 글, 오른쪽 흐린 작은 Ctrl+Shift+F12로 이루어진다. | 상태 띠 바로 아래(둘째 요소)에 글 폭만 한 "Make safe"가 꺼진 채 있다. 아이콘과 키 표시가 없다. 그 아래 보통 글색의 "(i) Make safe · Unavailable (Disconnected)" 줄이 있다(lib.rs 709-737). | 주요 | 부분: 꺼짐과 이유 라벨은 계약이다(`hbs_view_bench.md` FX-WIZ2, manual 2718행 "단추 아래에 표시"). 흐린 작은 글로 보일 수는 있다. 낱말 Make safe는 앱 어휘다. 자리, 폭, 아이콘, 키 표시는 근거가 없다. |
| B21 | uc09-bench | 통전 기록부 줄 | 없다. | 파란 띠 "(i) Energization ledger · 0 channels at last read"가 두 줄로 감긴다. | 주요 | 후보: 계약이다(ux.md 3절 벤치 패널의 통전 기록부 줄, FX-UI2b/FX-SAFE). Bench 구역의 키·값 줄 꼴(흐린 키, 짧은 값, 툴팁에 전체)로 보일 수 있다(추측). |
| B22 | uc09-bench | 구역 머리 | Bench 구역 하나뿐이고, 장치 목록은 구분선 아래 머리 없이 온다. | 굵은 "Bench configuration"과 "Devices" 머리가 있다. | 주요 | 없음 |
| B23 | uc09-bench | 장치 목록 | 연결 전에도 벤치 파일의 장치가 보인다: psu1 supply → main(chip 아이콘, 펼침) 아래 channel 1, 그리고 relay1, t32, con1, can1. | 엔진 관찰이 와야만 행이 생긴다. 그 전에는 넓은 빈칸 가운데 "No devices to display"가 있다. 관찰이 오면 접속점 > 장치 > 채널이고, 장치 메모는 "상태 · 신원 · 출처 · Age unknown"이다(`rows.rs` 263-353). | 주요 | 부분: 관찰과 선언을 섞지 않는다(정직성 3·4). 견본 행은 선언(타입 → 역할)만 보이므로 선언임이 드러나면 충돌하지 않는다(추측). 관찰 행의 출처와 나이는 남겨야 하지만 흐린 작은 글이나 툴팁으로 보일 수 있다. |
| B24 | uc09-bench | 단추 글의 말줄임표 | 견본 패널은 "Arm…"이다. 견본 Bench 메뉴는 "Bench setup…", "Choose bench file…"이다. | 패널은 "Arm", "Bench setup", "Choose bench file"로 말줄임표가 없다. 메뉴에는 붙어 있다. | 경미 | 없음 |
| B25 | uc09-bench(상태 표시줄) | Bench 패널 아이콘 | 모니터 모양(bench)이다. | 조절기처럼 보이는 아이콘이다. | 경미 | 없음 |
| B26 | uc09-setup | 마법사 틀 | 견본 HTML에는 그림이 없다. 견본 모달 규칙은 머리 띠(2.3rem, 굵은 제목, 구분선, × 아이콘 단추)와 뒤 화면 어둡게(scrim)다. | 제목이 굵지 않은 보통 글이고 머리 띠, 구분선, ×가 없다. 뒤 화면이 어두워지지 않는다(표본 #282c33, uc03과 같음). | 경미 | 없음 |
| B27 | uc09-setup | 단계 목록 | design.md UC-9: 왼쪽 세로 목록(지난 단계만 누를 수 있음)이고 오른쪽에 그 단계의 칸이 있다. | 위쪽 가로 탭 줄(1 Device type … 5 Roles and limits)이다. | 주요 | 없음 |
| B28 | uc09-setup | 아래 줄 | 위 구분선, 왼쪽 상태 글, 오른쪽 [이전][다음][닫기]다. 주 동작은 채움색이다. | [Back][Next][Close]가 왼쪽에 붙어 있다. 상태 글과 구분선이 없고 Next도 보통 단추다. 단추 아래가 비어 있다. | 주요 | 없음 |
| B29 | uc09-setup | 구역과 칸 | 구역 머리 아래 키·값 줄이다. | 구역 머리 "Device type" 아래 칸 키도 "Device type"이라 같은 말이 겹친다. | 경미 | 없음 |
| B30 | uc09-dut-form | 도구 줄 | 툴바 한 줄(2.1rem)이다. 왼쪽에 경로, 오른쪽에 나뉜 고르기가 있다. | 두 줄이다. [Source\|Settings fields]가 왼쪽 위에 있고, 그 아래에 [Open file][Undo][Redo][Save]가 있다. | 경미 | 편집기 툴바 검토와 원인이 같을 수 있다. |
| B31 | uc09-dut-form | 항목 목록 | 구역 머리 아래 키(흐린 글, 고정 폭)와 값 두 칸 줄이고, 줄마다 구분선이 있으며 글은 --lbl이다. | "Profile fields" 머리 아래 트리 목록이다. 한 줄에 "rail.vbat.nominal 12 V · Current profile"이 이어진 15px 글이다. 구분선이 없고, 잎 행인데 펼침 칸만큼(약 26px) 들어가 있으며, 목록 전체에 파란 포커스 테두리가 있다. | 주요 | 없음 |
| B32 | uc09-dut-form | 줄 끝 "· Current profile" | 없다. | 모든 줄 끝에 되풀이된다(comparison.rs 45, 80, 91, 118). | 경미 | 후보: 저장본과 비교한 출처의 낱말이다. 값이 같을 때도 줄마다 보여야 하는지는 확인하지 못했다. 흐린 작은 글로는 보일 수 있다. |
| B33 | uc04-source | "Current" 띠 | 없다. | 맨 위에 패널 너비 띠 "(✓) Current"가 있다(view.rs 761-815). | 주요 | 부분: ux.md 3절 [출발점] "신선도의 현재는 표시를 생략할 수 있다". 낡음과 찾는 중은 보여야 한다. |
| B34 | uc04-source | 제목 줄 | 큰 키워드 "expect"(코드 글꼴 14px, 굵게, 키워드색), 칩 "keyword", 오른쪽 흐린 "line 25"다. | 원문 한 줄 전체를 UI 글꼴(코드 글꼴 아님) 15px로 가운데에 그린다(interaction.rs 310-325). 그 아래 "Keyword line · expect"가 보통 글이다. 줄 번호가 없다. | 주요 | 없음 |
| B35 | uc04-source | 설명 글 | "Checks that a reading meets a condition inside the window above it."이다. | 없다. 키워드 줄은 도움말 없음으로 짓는다(rows.rs 173-188). | 주요 | 아님: 출처가 이미 있다. `hbs_catalog::KEYWORD_ENTRIES`의 help를 완성 메뉴가 쓴다(`hbs_view_source/src/tables.rs` 199-206). |
| B36 | uc04-source | Form 구역 | 코드 칸 "expect \<reading\> \<comparison\>"이다. | 없다. | 주요 | 후보: 키워드의 꼴을 선언한 자료가 없다(KeywordEntry는 title과 help뿐, FormHelp에도 꼴 없음). 지으면 정직성 1을 어긴다. 팩 명령은 선언된 매개변수로 지을 수 있다(추측). |
| B37 | uc04-source | Arguments 구역 | 머리 "Arguments"와 흐린 "on this line" 아래, 구역 안에 키·값 세 줄이 있다(reading, comparison, value). 값은 코드 글꼴이다. | 구역 머리 "Value form"만 상자에 들고, 그 밖에 "Value" 글, 입력 칸, [Apply]가 있다. reading과 comparison은 없다. | 주요 | 없음 |
| B38 | uc04-source | Example 구역 | 코드 칸 두 줄이다. | 없다. | 주요 | 후보: 예시를 선언한 자료가 없다(FormHelp는 title, description, parameters, effects). 계약을 바꾸지 않으면 지어내게 된다. |
| B39 | uc04-source | 인자 편집 | [Open argument form] 단추 하나다. | 칸마다 입력 칸과 [Apply]가 패널 안에 바로 보인다. | 주요 | 없음 |
| B40 | uc04-source | 구역과 여백 | 안쪽 여백이 12px과 14px이다. 구역 상자가 머리와 줄을 함께 감싸고 줄마다 구분선이 있다(ADR 0053 결정 3). | 구역 상자는 좌우로 8px 안쪽이고 머리만 감싼다. 그 밖의 글과 입력 칸은 여백 없이 붙는다. | 주요 | 없음 |
| B41 | uc04-source | 글자 단계 | 제목, 본문, 보조 세 단계다. | 원문 줄과 입력은 15px, 나머지는 12.25px로 섞여 있다. 소유자가 짚은 "텍스트 크기가 일관성 없음"이 그대로다. | 주요 | 없음 |
| B42 | uc04-source(en-dark, en-light) | 바탕과 폭 | 오른쪽 패널 바탕은 --panel(#2f343e, light #ebebec)이고 폭은 290px이다. | 본문 바탕이 편집기색이다(#282c33, light 흰색). 폭은 약 405px이다(uc11은 412, uc03은 290이라 장면 설정일 수 있음, 추측). | 경미 | 없음 |
| B43 | (코드만) | 팩 명령 줄의 Command 패널 | 같은 구역 꼴(Form, Arguments 키·값)이다. | "Command help" 아래 "Title: …", "Description: …", "Effects: …" 글줄, "Parameters"의 "이름 · 타입 · 도움말" 글줄, 칸마다 "Type…", "Declared range…", "Required…" 글줄이다(rows.rs 196-290, 315-404). | 주요 | 부분: 효과, 범위, 한계, "제공 안 됨" 같은 값은 남겨야 할 수 있다. 키·값 줄로는 보일 수 있다. |
| B44 | uc11-review | 대화 머리 | "CONVERSATION", [Claude ▾], [+]다. | "Conversation"과 ×다. 에이전트 고르기는 대화가 닫혔을 때만 본문에 [Claude][Codex][Copilot] 단추로 나온다(`hbs_view_conversation/src/lib.rs` 975-1034). 새 대화 단추가 없다. | 주요 | 없음 |
| B45 | uc11-review | 첨부 칩 | 머리 아래 한 줄의 알약이다(boot.hbt, copy of turn 1, base version). | 위에는 없다. [Close conversation] 아래 60px 목록에 "이름 범위 Base revision N" 글로 나온다(1332-1391). | 주요 | 없음 |
| B46 | uc11-review | 말 머리와 줄바꿈 | "You"와 "Claude"가 작은 흐린 굵은 캡션이고, 본문은 패널 폭에서 줄을 바꾼다. | "User" 캡션은 본문 크기 보통 글이고 본문이 12px 들어간다. 줄은 72자 고정 조각에 nowrap과 overflow_hidden이다(53행, 1159-1163). 290px 폭에서는 대략 40자 넘는 부분이 잘린다(추측 계산). | 주요 | 없음 |
| B47 | uc11-review | 허용 요청 카드 | 테두리 카드다. 굵은 "Permission request · write file", 흐린 작은 경로, 한 줄 단추 [Allow](채움색), [Always in this conversation], [Deny]로 이루어진다. | 카드 상자가 없다. 대화 줄로 "Permission", "Edit example.hbt"가 오고, 들여쓴 "Kind · edit", "Target ·"(두 줄), "Tool call · toolu_EXAMPLE"이 이어진다. [Allow once]와 [Reject once]가 한 줄에 하나씩, 둘 다 보통 단추다. | 주요 | 부분: 단추 글은 에이전트가 준 선택지 이름이다(option.name, 809행). Kind, Target, Tool call은 에이전트가 알린 사실이지만 흐린 작은 글로 보일 수 있다(추측). |
| B48 | uc11-review | 가운데 조작 단추 | 없다. | 패널 너비 단추가 있다: [Session options](꺼짐)와 그 아래 "Unavailable (a turn is in progress)", [Attachments](꺼짐)와 같은 이유, [Close conversation]. 글은 가운데 정렬이다(1279-1331). | 주요 | 부분: 기능과 꺼진 이유는 남겨야 한다(ux.md 3). 견본은 꺼진 단추를 흐린 글로 두고 이유를 툴팁에 넣으므로(Arm…, Pause) 그 꼴로 보일 수 있다. 견본에는 이 단추들의 자리가 없다. |
| B49 | uc11-review | 변경 요약 | 입력 칸 위에 흐린 작은 "1 change · open in Review"가 있다. | "Proposed changes · 1 file · Lines −1 +1"과 [Open change review] 단추다. | 경미 | 없음 |
| B50 | uc11-review | 입력 칸과 보내기 | 자리 글 "Message…"가 있는 칸과 오른쪽 [Send](채움색)다. | 자리 글 없는 빈 칸이고 [Send]가 없다. 턴이 진행 중일 때는 패널 너비 [Stop]이 있다. | 주요 | 없음 |
| B51 | uc11-review | "Unknown" 줄 | 없다. | 입력 칸 아래에 주어 없는 낱말 "Unknown"만 있다. 사용량을 모른다는 뜻이다(1432-1435). | 경미 | 후보: 모르는 값도 값이다(정직성 2). 하지만 무엇을 모르는지 말이 없다. 흐린 작은 글로는 보일 수 있다. |
| B52 | uc11-review | 대화와 아래 사이 | 메시지, 카드, 아래 입력 칸이 이어진다. | 대화 영역(flex_1)이 가운데에 큰 빈칸으로 남는다. | 경미 | 없음 |
| B53 | 기본 배치(코드) | 처음 켰을 때 아래 영역 | Run and debug다. | Problems다(등록 차례가 Problems 430행 → Run 527행). | 경미 | 내 몫 밖이라 참고로만 적는다. |

## Bench 패널

### 앱의 단추와 견본에서의 자리

앱 단추의 차례는 `hbs_view_bench/src/lib.rs` 47-101과 687-696이다.

| 앱 단추 | 앱의 자리 | 견본의 자리 |
|---|---|---|
| Bench setup | "Bench configuration" 줄 | 메뉴 막대 Bench › Bench setup…. 패널에는 없다. |
| Choose bench file | 같은 줄 | Bench › Choose bench file…, 상태 표시줄 "Bench · …" 단추(title "Choose bench file"). 패널에는 없다. |
| Bench page(고른 벤치 파일을 문서로 연다) | 같은 줄 | 없다. 앱에는 팔레트 명령도 없다(commands*.rs와 assembly_register.rs에서 찾지 못함). |
| Reread energization ledger | 같은 줄 | 없다. 팔레트 명령도 없다(위와 같음). |
| Discover | 둘째 줄 | 패널 단추 줄과 Bench › Discover |
| Run preflight | 둘째 줄 | 없다(MENUS.Bench, MENUS.Run 모두). 앱 팔레트에는 `hbstudio.bench.preflight`가 있다. |
| Connect | 둘째 줄 | 패널 단추 줄과 Bench › Connect |
| Arm | 둘째 줄 | 패널 "Arm…"(꺼짐, 툴팁에 이유)과 Bench › Arm… |
| Keep armed | 둘째 줄 | 없다. 팔레트에 `hbstudio.bench.keep`가 있다. |
| Unattended permit | 둘째 줄 | 없다. 팔레트에 `hbstudio.bench.permit`가 있다. |
| Close connection | 둘째 줄 | Bench › Close connection(꺼짐 "Unavailable (not connected)"). 패널에는 없다. |
| Make safe | 상태 띠 바로 아래 | 패널의 넓은 따로 된 줄 "Safe state … Ctrl+Shift+F12"와 Bench › Safe state |
| 머리 … | 머리 | 머리 …(내용은 견본에 없다. design.md는 Bench 메뉴의 명령이 여기 있다고 한다). 앱의 …는 메뉴 막대 Bench 묶음 10항목을 그대로 비춘다(`shell_status.rs` 387-405, `assembly_menu.rs` 299-342): Bench setup…, Choose bench file…, Choose DUT profile…, Discover, Connect, Close connection, Arm…, Make safe, Open monitor, Pack manager. 견본 MENUS.Bench와 같고, 다른 것은 "Make safe"와 "Safe state" 낱말뿐이다. |
| 머리 × | 머리 | 없다. |

**견본에 없고 앱에만 있는 것:**
- 상태 띠 "Disconnected": 견본에서는 Bench 구역의 State 줄이다.
- Make safe 이유 줄
- 무장했을 때의 허가 줄, 유휴 카운트다운, 상세(결함) 줄
- 통전 기록부 줄
- "Bench configuration"과 "Devices" 머리
- 빈 목록 글 "No devices to display"

**앱에 없는 것:**
- Bench file 줄
- 연결 전의 장치(선언) 목록
- 머리의 대상 이름(desk3)
- Safe state의 방패 아이콘과 키 표시

### 처음 켰을 때 왼쪽에 무엇이 열리는가

**저장된 배치가 없을 때는 Project가 열린다.**
- `crates/hbstudio/src/assembly_window.rs` 110-118: 저장된 layout이 없으면 `LayoutState::default()`를 쓴다(보조 영역은 닫고, 왼쪽 270/14 rem, 오른쪽 290/14 rem).
- `crates/hbs_shell/src/state.rs` 124-143: 모든 영역이 `open: true`, `active_panel: None`이다.
- `crates/hbs_shell/src/shell.rs` 483-491: `None`이면 그 영역에 등록된 첫 패널을 쓴다.
- `crates/hbstudio/src/assembly_register.rs`의 왼쪽 등록 차례: Project(360-375) → Outline(377-396, 분석이 있을 때만) → Bench(454-470).

**저장된 배치가 있을 때는 마지막에 활성이던 패널이 열린다.**
- 경로는 `ui-state.json`(`hbs_workspace/src/ui_state.rs` 30)의 layout 글 → `layout_from_text`(assembly_window.rs 91-106) → 영역마다 저장된 `active_panel` id(shell.rs 485-486)다.
- 마지막 세션이 왼쪽에 Bench를 띄운 채 끝났으면 Bench가 열린다. 배치 판(`STATE_VERSION = 1`)은 UIX에서 바뀌지 않아, UIX 전의 배치도 그대로 쓰인다.
- 덧붙임: 저장된 id가 등록되지 않은 패널이면(예: 분석이 없어 Outline이 없을 때) 첫 패널로 돌아가지 않는다. 그 영역에 "No panels"가 보인다(shell.rs 486, 902-907).
- 시작할 때 Bench를 앞으로 가져오는 코드는 없다. `activate_panel`은 보기 명령 `COMMAND_SHOW_BENCH`(assembly_commands.rs 340-348)와 상태 표시줄 아이콘(shell_status.rs 118)에서만 불린다.
- 그래서 소유자가 처음 켰을 때 Bench를 본 것은 저장된 배치(이전 세션에서 왼쪽 Bench가 활성) 때문일 가능성이 크다. 추측이고, 소유자의 ui-state.json은 보지 않았다.

### 견본과 문서끼리 어긋나는 곳
- 견본의 State "Not connected"에는 아이콘이 없다. ux.md 3절은 상태 라벨에 아이콘과 문구를 [요구]하고, 낱말은 Disconnected다.
- 견본 상태 표시줄은 "Bench · Not selected"인데, 같은 견본의 Bench 패널은 desk3.bench.toml을 고른 상태로 그렸다.
- ux.md 3절의 탐색 아이콘 표(테스트 행 아이콘 없음, 파일 File)가 견본의 아이콘과 어긋난다.

### 확인하지 못한 것
- Folders 보기, Outline, 펼친 DUT 프로필, 팩 명령의 Command 패널, 대화의 긴 말 잘림은 앱 그림이 없어 코드로만 봤다.
- 툴팁 글과 단추 입체감(soft shadow)의 실제 모양은 그림으로 판단하지 못했다.
- ko와 light 그림은 일부만 봤다(구조는 en-dark와 같았다).

참고로 비교에 쓴 자른 그림이 `<lead scratchpad>`에 있다(예: app-bench-left.png, app-cmd.png, mock-cmd.png).
