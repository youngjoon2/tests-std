# 화면 틀·공통 부분·글자 크기 대조 결과 (견본 6판 ↔ pkg/UIX 52a9d8d9)

파일은 고치지 않았고 cargo, gate, 앱은 돌리지 않았습니다. 그림을 확대하고 화소를 찍은 도구는 내 작업 폴더 `<lead scratchpad>`에만 두었습니다. 같은 scratchpad의 `crop.ps1`은 다른 에이전트가 덮어써서 건드리지 않았습니다.

가장 큰 것 셋은 이렇습니다.
- **트리 글자가 큽니다(A45).** 키트의 트리와 목록이 행 글자를 본문(12.25px)이 아니라 "내용 글꼴"(15px)로 그립니다. 이 근거가 계약 `hbs_ui.md` 88행에 있어서, 고치려면 계약 문제로 다뤄야 합니다.
- **상태 표시줄 진단 아이콘이 그려지지 않습니다(A18).** 결함입니다.
- **벤치 아이콘이 저장(디스켓)처럼 보입니다(A19).** 소유자가 짚은 그 아이콘입니다.

## 대조표

| 번호 | 장면(앱 그림 파일) | 요소 | 견본 | 앱 | 무게 | 정당한 차이 후보(근거) |
|---|---|---|---|---|---|---|
| A1 | uc02-menu-* | 메뉴의 꺼진 항목 | 이름은 흐린 글. 이유(`Unavailable (no bench connection)`)는 오른쪽 키 칸에 작은 흐린 글. design.md UC-2도 같음 | `hbs_ui/src/menu.rs:75-83` `MenuEntry::disabled`가 이름 뒤에 ` — 이유`를 붙여 이름 칸에 같은 크기로 이어 씀. 오른쪽 칸에는 키가 그대로 남음 | 주요(배치) | 이유가 보여야 하는 것은 맞음(ux.md 1절 "메뉴를 펼치면 … 쓸 수 없는 이유를 볼 수 있다"). 견본처럼 오른쪽 칸에 둬도 규칙을 지킴 |
| A2 | uc02-menu-* | 메뉴 구분선·안쪽 여백 | 구분선이 위아래 4px 여백을 가진 따로 된 줄. 팝업 위아래 4px 여백 | 구분선이 행 아래 테두리로 붙음(`menu.rs:512-522`). 팝업 여백이 없어 첫 행이 위 테두리에 닿음 | 경미 | |
| A3 | uc02-menu-* | 펼친 직후의 행 | 포인터를 올린 행만 sel-row(푸른 기운 #2c3a52) | 열자마자 첫 행이 회색 GhostSelected(#454a56)에 파란 BorderFocused 테두리 | 경미 | |
| A4 | (코드) View 메뉴 | 항목 | Next/Previous diagnostic에서 끝남 | 뒤에 `Toggle left/right/bottom/auxiliary/center area` 다섯 항목 구획이 더 있음(`hbstudio/src/assembly_menu.rs:203-222`) | 경미 | ADR 0052 결정 1("항목은 지금 있는 명령") |
| A5 | (코드) Help 메뉴 | 항목 | Keyboard shortcuts, About hbstudio, Open manual | 앞의 둘만 | 경미 | ADR 0052 결정 1, AGENTS 4절(브라우저 같은 다른 프로그램을 띄우는 항목은 넣지 않고 보고) |
| A6 | 전 장면 | 창 제목 글 | `bench-demo — boot.hbt` | `bench-demo / boot.hbt`(`hbs_shell/src/shell.rs:632`) | 경미 | |
| A7 | 전 장면 | 제목 막대 높이·창 단추 | 높이 ui×2.15=30px. 창 단추는 흐린 색(muted), 폭 40.6px | 2.25rem=31.5px(`hbs_shell/src/layout.rs:4`). 단추 폭 3rem, 색은 Icon 토큰이라 더 밝음 | 경미 | |
| A8 | 전 장면 | 제목 막대 바탕 | #3b414d(상태 표시줄과 같고 패널보다 밝음). 밝은 테마 #dcdcdd | 그림에서는 #2e343e, 밝은 테마 #ebebec(패널과 거의 같음) | 경미 | 촬영 조건일 가능성(추측): `shell.rs:1046-1050`은 창이 비활성이면 TitleBarInactiveBackground를 씀. 촬영 때 창을 활성화하지 않았음 |
| A9 | 옆·아래 패널이 있는 전 장면 | 패널 머리 | 한 줄 안에 세 가지: 작은 대문자 제목(--small 10.9px, 600, 자간 .06em, muted), 부제(--lbl, Text: `bench-demo`, `expect`, `boot.hbt`, `desk3`), 오른쪽 도구(나뉜 고르기, 아이콘 단추, `…`). RESULTS, RUN AND DEBUG도 도구가 머리 안에 있음 | `hbs_shell/src/shell_status.rs:328-385`. 제목은 12.25px semibold Text 색에 대소문자 그대로, 부제 없음. 오른쪽에는 닫기 ×(벤치 패널만 `…`도). 패널 도구는 머리 아래 몸 안의 줄로 내려감: Project [Tests\|Folders]+Filter, Problems [Open documents\|Project]+[Check project], Results 두 줄 글 단추, Run and debug 글 단추 줄, Monitor 등 | 주요 | ADR 0052 결정 3("패널마다 한 줄 머리: 제목과 동작 아이콘")에 견본이 맞음 |
| A10 | uc01/03/04/06/14(왼쪽) | Project 패널 윗부분 | [Tests\|Folders]는 머리 안에 있고 거르기 칸은 없음 | 몸 맨 위에 폭 가득한 [Tests\|Folders] 줄과 `Filter by tag` 칸. 폴더를 열지 않았을 때도, Tests 보기에서도 보임(`hbs_view_explorer/src/view.rs:681-706`) | 주요 | 일부: 필터는 있는 기능임(ux.md 2.1.3 "머리는 현재 필터에 해당하는 수"). 다만 ux.md 2.1.3 345행은 "Folders를 고르면 … 태그 필터가 열린다"라서 Tests 보기에서는 숨겨도 됨 |
| A11 | uc03/04/06/14 | 트리 구역 머리(Test scripts, Commands, DUT profiles) | `.lsec`: 꺽쇠, 대문자 --small 600 muted, (i), 개수는 오른쪽 끝, 위아래 구분선 | 트리 행(15px Text)으로 `(i) Test scripts 8`. 아이콘이 이름 앞, 개수는 이름 바로 뒤. 구역 머리(15px)가 패널 머리(12.25px)보다 커서 크기 단계가 뒤집힘 | 주요 | |
| A12 | 탭이 있는 전 장면 | 가운데 탭 줄 | 탭 사이 세로 구분선. 비활성 탭 글은 muted, 활성 탭은 편집기 바탕+Text. 밑줄 없음 | 구분선 없음. 모든 탭 글이 Text. 활성 탭에 2px 강조색 밑줄(`hbs_ui/src/tabs.rs` 약 856행) | 경미 | |
| A13 | 전 장면 | 포커스 영역 테두리 | 영역에 테두리 없음 | 포커스가 든 영역 전체에 1px 파란 틀을 늘 그림. 키보드·포인터를 가리지 않음(`hbs_ui/src/focus.rs:150-170`). 편집기를 누르면 가운데가 늘 파란 틀이고, 메뉴를 열면 제목 막대 아래에 파란 선 | 경미 | 키보드 포커스 표시(접근성). 단추처럼 `last_input_was_keyboard`일 때만 그리면 견본에 가까워짐 |
| A14 | 전 장면 | 영역 사이 | 1px 선(border-var) | 0.5rem=7px 띠(Background #363c46 / 밝은 테마 #dfdfe0, `layout.rs:6` SPLIT) | 경미 | |
| A15 | uc04-source, uc03, uc05, uc07, uc10 | 편집기 도구 줄 | 한 줄(29px): 왼쪽에 빵부스러기 `tests › boot.hbt › Boot banner and current`, 오른쪽에 [.hbt\|CSV\|Steps\|Diagram]과 ▷(Start run… F4) | `hbs_shell/src/shell_subview.rs:131-175`. 왼쪽 정렬된 나뉜 고르기만 있는 28px 줄. 빵부스러기(코드에 없음)와 실행 단추 없음 | 주요 | |
| A16 | uc04-source, uc03, uc07, uc10, uc14 | 진단 칩 줄 | 없음. 진단은 상태 표시줄 ⊗0 ⚠1과 물결 밑줄로만 보임 | 도구 줄 아래 둘째 줄(약 32px)에 테두리와 색 바탕이 있는 StatusLabel 칩 다섯: Problem 0, Warning 0, Unresolved 0, Hint 0, std: Product location (verified)(`hbs_view_source/src/view.rs:186-245`). 편집기 위에 두 줄(약 60px)이 쓰임 | 주요(구조) | ux.md 4.8 875행 [요구] 진단 띠(심각도별 수, 층의 이유·낡음, 팩 상태)와 487행(`제품 자리(확인됨)`이 띠에 보임). 테두리 없는 작은 흐린 글(아이콘+낱말+수)로 도구 줄 한 줄에 넣을 수 있고, 아이콘과 낱말은 남아야 함(ux.md 3) |
| A17 | 나뉜 고르기가 있는 전 장면 | 나뉜 고르기 모양 | 버튼 사이 1px 구분선, 높이 ui×1.55=21.7px. 고른 것은 Text 색에 떠오른 바탕, 안 고른 것은 muted | `hbs_ui/src/surface.rs` control/segment_group. 구분선 없음, 높이 28px. 고른 것이 파란 글(TextAccent), 안 고른 것이 밝은 글(Text)이라 강조가 반대 | 경미 | |
| A18 | 문서 탭이 있는 전 장면 | 상태 표시줄 진단 수 | 붉은 ⊗ 아이콘+`0`, 노란 ⚠ 아이콘+`1` | `Problem 0`, `Warning 0` 글만 보이고 아이콘 자리는 빔. 원인: `hbs_ui/src/button.rs:236-241`이 status_item 아이콘을 `gpui::svg()`에 `text_color` 없이 그림. gpui `Svg::paint`는 `style.text.color`가 None이면 칠하지 않으므로 아이콘이 그려지지 않음(어두운·밝은 테마 둘 다 확대해 확인) | 주요(결함) | 낱말은 정당: ux.md 3절 527행("진단의 수가 이 낱말을 아이콘과 함께 보인다"). 아이콘이 없는 지금은 ux.md 3절 415행(아이콘+문구) 위반 |
| A19 | 전 장면 | 상태 표시줄 왼쪽 셋째(벤치) 아이콘 | 모니터 모양(화면+받침) | `Icon::Bench` = lucide `circuit-board.svg`(`hbs_ui/src/icons.rs:100,133`, 등록 `hbstudio/src/assembly_register.rs:468`). 14px에서 네모 안 선이 디스켓(저장)처럼 보임 | 주요 | 키트 아이콘은 고정된 lucide 묶음이라 `monitor`를 더하려면 NOTICE와 지문 시험(`icons.rs` tests)을 함께 고쳐야 함 |
| A20 | 전 장면 | 그 밖의 아이콘 | Outline=목록, Results=클립보드+체크, 오류=원 안 X | Outline=`list-tree`, Results=`list-checks`, 오류(Error)=`circle-alert`(원 안 !)(`icons.rs:86,99,103`) | 경미 | |
| A21 | 전 장면 | 패널 단추의 고른 상태 | 강조색 아이콘만, 바탕 없음. 아이콘 11.9px, 단추 높이 18.9px | 고른 단추에 떠오른 바탕+테두리+그림자. 아이콘 14px, 단추 28×28 | 경미 | |
| A22 | 전 장면 | 상태 표시줄 구분선·높이 | 무리 사이 세로 구분선 넷, 높이 ui×1.75=24.5px | 구분선 없음, 높이 2rem=28px(`layout.rs:5`) | 경미 | |
| A23 | uc07-debug-*, uc10-monitor-* | 실행 중 DUT·Bench·Target | 짧은 글 `DUT · ecu_a.dut.toml` | 셋 다 `… · Unavailable (Running)`이 붙어 상태 표시줄 대부분을 차지 | 경미 | ux.md 1절("실행 중에는 고르기가 꺼진다")과 쓸 수 없음(이유) 때문에 필요한 글. 흐리게 짧게 쓰고 전체를 툴팁에만 두면 ux.md 3절 417행(툴팁에만 있는 낱말의 예외는 하나)과 부딪칠 수 있어 주도 세션 판단 필요 |
| A24 | uc14, uc06, uc09-setup | 떠 있는 층의 자리와 바탕 | 바탕을 어둡게 덮는 막(scrim .28. 견본 그림에서 #282c33이 #1c1f24로 어두워짐). 팔레트는 top 70px, 모달은 top 60px(탭 줄 아래) | `hbs_ui/src/modal.rs:427-455` overlay_layer. 막이 없음. 상자를 창 맨 위에서 28px 아래(445행)에 두어 제목 막대(31.5px)의 아래 3.5px를 덮음 | 경미 | |
| A25 | uc14-palette-* | 팔레트 찾기 줄 | 돋보기 아이콘+글(--ui 14px), 칸 테두리 없이 아래 구분선만, 높이 ui×2.4 | 여백 안에 테두리 있는 입력 칸(포커스 파란 테두리), 돋보기 없음 | 경미 | |
| A26 | uc14-palette-* | 팔레트의 꺼진 이유와 키 | 이유를 오른쪽 칸(키 자리)에 --small 흐린 글로 | 이유를 이름 바로 뒤에 같은 크기 흐린 글로 이어 쓰고, 키는 오른쪽에 UI 크기로(`hbs_ui/src/picker.rs:601-618`). 예: `Run: Stop Unavailable (No run to stop) … Shift+F5` | 주요(배치) | 이유는 보여야 함(design.md UC-14 "키는 오른쪽에 맞추고, 쓸 수 없는 명령은 이유"). 견본의 칸으로 옮겨도 규칙을 지킴 |
| A27 | uc14-palette-* | 순서와 맞춤 표시 | 등록 차례(Start run, Start simulation run, Start bench run, Rerun last, Stop, Show Run and debug), 첫 행 강조, `Run`만 강조 | 순위→시작 위치→길이 순(`hbs_shell/src/shell_palette.rs:76-101`)이라 꺼진 `Run: Stop`이 맨 위이고 강조는 둘째 행. 흩어진 글자 맞춤까지 나와 `Results: Next failure…`의 R·e·s… 낱자가 굵게 강조됨 | 경미 | |
| A28 | uc14-palette-* | 팔레트 폭·행 높이 | 620px(창의 44%), 행 25px | 32rem=448px(`shell_palette.rs:25`), 행 28px | 경미 | |
| A29 | uc06-run-settings-*, uc09-setup-* | 대화상자 틀 | `.modal`. 머리 줄(굵은 제목, 오른쪽 × Esc, 아래 구분선), 몸(14·16px 여백), 바닥 줄(왼쪽 흐린 상태 글, 오른쪽 Cancel과 주 동작) | 머리 띠가 없음. `Run setup`(`hbs_view_run/src/settings.rs:1876-1881`, 14px)과 `Bench setup`이 상자 왼쪽 위에 여백 없이 붙고 × 없음. Bench setup은 Back/Next/Close가 내용 바로 아래 왼쪽에 있음 | 주요 | |
| A30 | uc13-settings-* | 설정의 틀 | 820×520 상자. 머리 `Settings — hbstudio`+×. 바닥 줄 `Bench state: no connection` / `Defaults: One Dark · Soft shadow · UI 14` | 따로 된 창(1536×1095). 머리·바닥 줄 없음. 내용이 창 폭 가득이라 칸과 단추가 이름에서 멀리 오른쪽 끝에 있음 | 주요 | 따로 된 창 자체는 정당: design.md UC-13 "따로 된 창", 계약 49. 바닥의 벤치 상태 글은 design.md에도 있는데 그림에 없음(추측: 벤치 상태가 None이면 그리지 않음) |
| A31 | uc13-settings-* | 찾기와 범주 목록 | 돋보기+찾기 칸. 범주는 왼쪽 정렬 행이고, 고른 행은 sel-row 바탕+포커스 테두리 | 돋보기 없는 입력 칸. 범주는 가운데 정렬 글 단추(테두리 상자)이고, 고른 것은 파란 글 | 경미 | |
| A32 | uc13-settings-*(그리고 모니터 수동 폼) | Language 칸 | 170px 펼침 목록 `en  English ▾` | 꺽쇠 없는 글 칸 `en`이 남은 폭 가득(`hbs_view_settings/src/view.rs:1231-1240` flex_1). 키트 `combobox.rs`에 펼침 아이콘이 아예 없어 모든 콤보 상자가 글 칸처럼 보임 | 주요(모양) | |
| A33 | uc13-settings-* | 글자 크기 칸 | `[−] 14 [+]`, 값은 보통 글 | `[-] [14] [+]`. 값이 입력 칸 안의 흐린 글이고 기호는 하이픈 | 경미 | 추측: 파일에 값이 없어 기본값을 자리 글로 보이는 것이면 정직성 2절 6("없는 것은 없다고 보인다")에 맞음 |
| A34 | uc13-settings-* | Reset 단추 | `Reset`, 기본값이면 꺼짐 | `Reset to default` / `기본값으로`. Language·Theme mode는 기본값인데도 켜짐 | 경미 | 낱말은 ux.md 어휘(ADR 0053 결정 1). 켜짐은 추측: 설정 파일에 값이 적혀 있어서 |
| A35 | uc13-settings-* | 항목 이름·설명 | `Theme` / `One Dark, One Light, or follow the system.` 등 | `Theme mode` / `Choose One Dark, … Defaults to One Dark.` | 경미 | ux.md 11절 1332행의 고정 설명 글(ADR 0053 결정 1: 견본의 영어 낱말은 예시) |
| A36 | uc01-welcome-* | 시작 목록의 아이콘 | ▷(play), folder, 모니터(bench), folder | ›(Next), Folder, Link(사슬), FolderOpen(`hbs_view_welcome/src/lib.rs:147-150`) | 경미 | |
| A37 | uc01-welcome-* | 시작 항목 글 | `New project…`, `Set up my bench…`, `Open folder…` | 말줄임 없음(`lib.rs:33-35`). 같은 명령이 메뉴에는 `New project…`, `Open folder…`라 앱 안에서도 어긋남 | 경미 | |
| A38 | uc01-welcome-* | 구역 머리 | `START`, `RECENT FOLDERS`(대문자, 자간) | `Start`, `Recent folders`(크기·굵기·색은 같음) | 경미 | |
| A39 | uc04-csv-*, uc06, uc07, uc08, uc10, uc11, uc12 | 패널 안 글의 왼쪽 여백 | 모든 글이 가장자리에서 10~12px 안쪽 | 여러 줄이 x=0에 붙음: `Read-only`, `Cannot convert`, `Record · Simulation · event 2 · 0 ns · Virtual clock ·`(끝에 `·`가 매달림), `D:\…\ecu_a.dut.toml`, `Observation time…`, `Role`/`Member`, `Absolute pack folder path`, Details의 줄 | 경미(여러 화면에 공통) | |
| A40 | uc04(오른쪽), uc07, uc12 | 패널 안 목록의 바탕 | 패널 안은 --panel | VirtualList 바탕이 EditorBackground(#282c33, `hbs_ui/src/list.rs:267`)라 Command 패널, 중단점 목록, 팩 목록이 트리(#2f343e)와 바탕이 다름 | 경미 | |
| A41 | uc05, uc08, uc14 등 | 고른 행 | sel-row(푸른 기운 #2c3a52, 밝은 테마 #dfe3fa)+1px 포커스 테두리 | 회색 GhostSelected(#454a56). 트리 행엔 테두리 없음 | 경미 | |
| A42 | 전 장면 | 단추 높이 | 글 단추 ui×1.7=23.8px, 아이콘 단추 23.8px 정사각 | 2rem=28px(`metrics.rs` button_height) | 경미 | 계약 값: `hbs_ui.md` 치수 표("버튼·탭·목록 행 높이 2rem") |
| A43 | uc04-source-*, uc03 | 편집기 줄번호 칸 | 56px 칸, 오른쪽 맞춤, 14px 여백, 중단점 점 | 줄번호 뒤 약 6px에서 바로 코드가 시작하는 좁은 칸(uc07에서는 넓음) | 경미 | |
| A44 | uc03/04 | 편집기 코드 글자 | --content = ui×0.9375 = 13.1px | 15px(내용 글꼴 기본값) | 경미 | ADR 0053 결정 2("내용 글꼴 크기는 그대로 15"). 견본 CSS가 근사한 값 |
| A45 | 트리·목록이 있는 전 장면 | 목록·트리 행 글자 크기 | --lbl 12.25px. 노트·개수는 --small | 15px. 아래 「글자 크기」 절 | 주요 | 계약 문제(`hbs_ui.md` 88행) |
| A46 | (그림 없음, 코드) | 상태 표시줄의 StatusLabel 항목(문서·설정·메시지, 벤치 상태) | 상태 표시줄 글은 --small | StatusLabel(12.25px, 테두리와 색 바탕, 높이 약 28px)로 그려져 다른 상태 글(10.9px)보다 크고 무거움(`hbstudio/src/items.rs:142-146`, `shell_status.rs:189-205`) | 경미 | 추측: 그림에 나타나지 않음 |
| A47 | uc08-results-en-*, uc09-bench-en-* | 언어에서만 생기는 접힘 | 한 줄 | 영어에서만 Results 도구 줄이 두 줄로 접히고(`Source line`이 둘째 줄), 벤치 패널 `Energization ledger · 0 channels at last read`가 접힘. 한국어는 한 줄 | 경미 | |

**테마·언어에서만 생기는 잘림이나 겹침은 A47 말고는 찾지 못했습니다.** 밝은 테마 그림의 차이는 A8 하나이고 촬영 조건으로 보입니다. 한국어 결과 도구 줄의 `Step Over/In/Out`이 영어로 남은 것은 ux.md 480행의 고정 어휘라 결함이 아닙니다.

## 글자 크기

### 견본의 단계와 키트의 단계
- **견본(UI 14 기준).** --ui 14px(팔레트 찾기 줄, 슬롯 제목, 도움말 제목), --lbl 12.25px(모든 행·트리·표 칸·단추·탭·메뉴·구역 머리·코드 칸), --small 10.92px(패널·구역 대문자 머리, 개수, 노트, 키, 상태 표시줄), --content 13.1px(편집기·사슬·diff 코드), 환영 제목 22.4px. 목록과 트리 행은 본문 --lbl입니다.
- **키트(`hbs_ui/src/metrics.rs`).** `title_size` 14, `ui_font_size`/`body_size` 12.25, `secondary_size` 10.92, `content_font_size`는 따로 정하는 설정 값 15(UI 크기와 비례하지 않음).
  - 줄 높이: 트리·목록·표는 내용 글꼴 px, StatusLabel은 `tree_row_height` 23px, `code_box`는 1rem=14px(견본은 1.55배라 앱 코드 칸이 빽빽함).
- **계약.** `docs/interfaces/hbs_ui.md` 88행 "내용 글꼴은 목록의 내용에, UI 글꼴은 버튼과 탭 등에서 쓴다"가 지금의 15px 목록 글자의 근거입니다. 이 문장이 ADR 0053 결정 3("패널 안의 글자 크기는 세 단계뿐")과 견본(`.row`=--lbl)과 부딪칩니다. 계약 변경 꾸러미가 필요한 자리입니다.

### 단계 밖에서 크기를 정하는 코드
**1. 키트가 UI 글을 내용 크기(15px)로 정하는 곳(근본 원인).**
- `crates/hbs_ui/src/tree.rs:952-955`: 트리 뿌리의 text_size·line_height가 `content_font_size`.
- `crates/hbs_ui/src/tree.rs:816`, `tree.rs:885`: 행 이름과 세부(detail)가 `TruncatedLabel.content_style(true)`. 세부는 견본에서 --small인 노트인데 15px 흐린 글로 그려짐.
- `crates/hbs_ui/src/tree.rs:975-983`: 빈 트리 글(`No open documents`, `No devices to display`)이 15px.
- `crates/hbs_ui/src/list.rs:270-273`: VirtualList 뿌리가 `content_font_size`. 그 안에 맨 글(painted_text, 문자열)을 넣은 행과 빈 목록 글(`No breakpoints`)이 15px.
- `crates/hbs_ui/src/table.rs:493-496`: 표 몸이 `content_font_size`(머리는 `table.rs:408` ui). CSV 칸은 TruncatedLabel이라 12.25px로 보임.
- `crates/hbs_ui/src/label_text.rs:84-88`: `content_style(true)`이면 UI 글꼴(IBM Plex Sans KR)인 채로 15px. 코드 글꼴이 아님.

**2. 뷰가 내용 크기를 직접 고른 곳.**
- `crates/hbs_view_command/src/interaction.rs:323`: 명령 패널의 원문 줄.
- `crates/hbs_view_packs/src/lib.rs:82`: 팩 목록과 상세의 줄.
- `crates/hbs_view_settings/src/view.rs:490`: 설정의 모르는 키 목록.
- `crates/hbs_view_steps/src/view.rs:1713`: Details의 레인 이름표(`probe.go · wit…`).
- `crates/hbs_view_review/src/lib.rs:240-262`: 검토 목록 행. 맨 글 두 줄이 VirtualList에서 15px을 이어받아 28px 행에 줄 높이 15로 두 줄이 붙어 그려짐(uc11).

**3. Tree를 쓰는 뷰 전부(행이 15px).**
- explorer `view.rs:189`, outline `outline.rs:381`, problems `view.rs:252,277`, results `view.rs:85,96`, steps `view.rs:210`, dut `lib.rs:69`.
- bench `lib.rs:259`, `editor.rs:221`, `approval.rs:362,838`, source `test_format.rs:92`.
- 감싼 쪽에서 ui 크기를 줘도 트리 뿌리가 덮어써서 소용없음: `hbs_view_explorer/src/view.rs:681`, `hbs_view_source/src/outline.rs:341`.

**4. 단계 함수를 쓰지 않은 크기.**
- `crates/hbs_view_welcome/src/lib.rs:263`: `rem_pixels(1.6)`(22.4px, 견본 h2와 같은 값).
- 그 밖의 뷰·셸 지정은 단계 함수를 쓰고 견본과도 맞음: `shell_status.rs:132,174`, `welcome lib.rs:221,249`, `settings view.rs:1221,1225,1297`, `steps cards.rs:130`, `bench lib.rs:728`, `source view.rs:224`.
  - 다만 `hbs_view_run/src/settings.rs:1880`(대화상자 제목 `title_size` 14px)은 견본 모달 머리(--lbl, 굵게)보다 한 단계 큼.

**5. 키트 안에서 견본과 단계가 어긋난 곳.**
- 패널 머리 제목이 12.25px Text 색(`shell_status.rs:348-353`). 견본은 --small 대문자 muted + 부제.
- 팔레트 키 칸(`picker.rs:610-615`)이 ui 크기. 견본은 --small.

### Run history가 유독 커 보이는 까닭
- 실행 기록과 결과 목록은 키트 Tree입니다(`crates/hbs_view_results/src/view.rs:85` history, `:96` rows).
- Tree는 행 이름과 세부를 내용 글꼴 15px로 그립니다(`tree.rs:816, 885, 952`).
- 같은 패널의 다른 글은 모두 본문 12.25px입니다: 패널 머리(`Results`), 도구 단추(`Delete selected record` 등), 기록 줄(`Record · Simulation · event 2 …`), 구역 머리(`Run history`, `Results`, `surface.rs` section의 body_size).
- 그래서 행만 약 22%(15/12.25) 큽니다. 세부(`DUT board_a · r…`)도 견본의 작은 노트가 아니라 15px입니다. 실행 기록 칸이 좁아 큰 글이 일찍 잘리니 더 두드러집니다(uc08 확대에서 바로 위 줄과 크기 차이가 뚜렷함).
- 같은 원인이 프로젝트 트리, Problems, Steps의 Rows, DUT 필드, 벤치 장비, 팩, 검토 목록, 빈 목록 글에도 똑같이 있습니다.
- 행 높이는 UI 크기(1.6rem)를 따르고 글자는 내용 크기를 따르므로, "Content font size" 설정을 바꾸면 트리 글자가 바뀝니다.

## 확인하지 못한 것
- 앱 그림에는 File 메뉴만 있습니다. Edit·View·Run·Debug·Bench·Help 메뉴의 항목, 키, 꺼진 모양은 코드(`assembly_menu.rs`, `menu.rs`)로만 견줬습니다.
- 포인터를 올린 모양, 툴팁, 창이 활성일 때의 제목 막대 색, 상태 표시줄 StatusLabel 항목(A46)은 그림이 없습니다.
- 견본 그림은 창이 1400×860이고 앱 그림은 1280×800이라, 폭은 비율로 견줬습니다.
