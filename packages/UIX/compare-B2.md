# 다시 대조 B
- 본 그림: 9개 × 4(uc03-project, uc03-folders, uc03-outline, uc04-source, uc09-bench, uc09-setup, uc09-dut-form, uc11-conversation, uc11-review)에 더해, 좌우 패널만 본 장면 7개(uc01-welcome, uc02-menu, uc02-menu-view, uc04-problems, uc05-steps, uc08-results, uc12-packs는 주로 en-dark이고, uc05-steps는 ko-light도 봤다). 견본: full-m-source, -folders, -outline, -bench, -conversation, -review, -steps, -problems, -welcome. 견본 원본 `ui-mock.html`의 CSS(.phead, .lsec, .row .cnt, .sect-h/.sect-r, benchPanel, treeKinds)와 대조했다.
- 길이와 색은 그림의 픽셀 표본에서 읽었다(1400×860 그림 기준 px). 코드는 `D:\hbstudio-wt\g1`(f3ccf398)의 경로다.

## 앞 표의 줄마다
| 줄 | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| B1 | 일부 | 머리는 견본대로다: `PROJECT bench-demo`, `OUTLINE boot.hbt`, `BENCH desk3`, `COMMAND expect`, `CONVERSATION`이고, 도구가 있고 ×가 없다. 남은 것: 제목이 패널 왼쪽 끝에서 약 3px 떨어져 시작하고(견본 10px), 제목과 부제 사이가 약 3px다(견본 6px). 그래서 한국어에서는 `프로젝트bench-demo`가 한 낱말처럼 붙어 보인다. | uc04-source, uc03-project, uc09-bench 네 그림. 특히 ko-dark, ko-light |
| B2 | 고쳐짐 | | uc03-project 4, uc03-folders 4 |
| B3 | 고쳐짐 | 판정 J18대로다: Tests 보기에는 칸이 없고 Folders 보기에는 있다. | uc03-project, uc03-folders |
| B4 | 일부 | 띠, 대문자 흐린 제목, (i), 오른쪽 개수는 견본대로다. 남은 것: 구역 사이에 6px 틈이 없어 앞 구역의 마지막 행 바로 밑에 선이 온다. 띠 높이가 22px다(견본 ui×1.85 ≈ 26px). (i)가 제목만큼 밝다(견본은 placeholder색으로 흐리다). | uc04-source en-dark |
| B5 | 고쳐짐 | 행 글이 견본과 같은 단계다(`tests/boot.hbt`의 폭이 앱 약 79px, 견본 78.5px). 메모와 개수는 보조 크기다. | uc04-source, uc03-project |
| B6 | 일부 | 구역 머리의 개수는 오른쪽 끝에 있다. 파일 행의 개수는 여전히 이름 바로 뒤에 붙는다(`tests/boot.hbt 2`). 견본은 오른쪽 끝의 흐린 작은 글이다(`.row .cnt{margin-left:auto}`). | uc03-project, uc04-source 4 |
| B7 | 고쳐짐 | 파일, 초록 플라스크, 보라 그룹, 주황 칩이다. | uc04-source 4 |
| B8 | 고쳐짐 | | |
| B9 | 고쳐짐 | 오른쪽 끝에 강조색 작은 `Selected`/`고름`이 있다. | |
| B10 | 일부 | 파일 행이 구역 머리와 같은 깊이로 바로잡혔다. 남은 것: 트리 전체가 패널 안쪽 8px 여백 안에 있다. 그래서 행과 고른 행의 테가 패널 끝에 닿지 않고(x 8~262), 펼침표가 견본보다 약 8px 오른쪽에 있다. | uc04-source en-dark |
| B11 | 일부 | uc03-project, uc03-outline, uc04-source에서는 캐럿의 테스트가 골라진다(sel-row와 1px 테). 그러나 다음 장면에는 고른 행이 없다. uc04-problems는 `tests/diagnostic.hbt`를 펼쳤지만 `Unknown verb`를 고르지 않는다. uc05-steps도 고른 행이 없다. uc08-results는 Ln 1인데 `tests/boot.hbt`를 고르지 않는다. uc11-conversation과 uc11-review는 Ln 25인데 고르지 않는다. 견본은 m-steps, m-problems, m-conversation, m-review 모두 고른 행이 있다. 코드로 보면(추측): 따라가기가 펼침을 바꾸면 다시 짓기만 시작하고(`crates/hbs_view_explorer/src/view.rs` 697-701), 다 지은 뒤의 `finish_build`→`show`(456-492)는 `select_caret`를 다시 부르지 않는다. | 위 장면들 4 그림 |
| B12 | 일부 | (코드로만 봤다) 하위 머리 `Roles`와 `Simulation model`이 역할·모니터 아이콘과 메모를 단 보통 트리 행(깊이 2)이다. 견본은 아이콘 없는 흐린 작은 대문자 머리줄이다(`lhint subhdr`). 역할 행(role 아이콘과 타입)과 모델 행(monitor)은 견본대로다. | `crates/hbs_view_explorer/src/rows.rs` 341-398 |
| B13 | 일부 | 세 구역 모두 뜻을 푼 문장이 됐다(경미). 남은 것: Commands 설명에 테스트가 `call`로 부른다는 말이 없고, DUT 설명에 한계와 "테스트가 쓰는 역할 이름"이 빠졌다. | rows.rs 62-77 |
| B14 | 일부 | 뿌리 행과 테스트 플라스크가 생겼다. 남은 것은 N1이다: 뿌리 `bench-demo`가 단추로 그려지고 폴더 아이콘이 없으며, 자식의 들여쓰기가 다르다. | uc03-folders 4 |
| B15 | 일부 | 머리, 아이콘, `line N`, 펼침, 고른 행은 견본대로다(경미). 남은 것: 목록 아이콘이 회백색이다(견본 보라 c-group). 이름과 줄 메모 사이가 약 4px다(견본 약 10px). | uc03-outline 4 |
| B16 | 고쳐짐 | | |
| B17 | 고쳐짐 | 안쪽 여백과 요소 사이가 8px이다. | uc09-bench |
| B18 | 일부 | Bench 구역이 생겼다(Bench file `desk3.bench.toml`, State 아이콘과 `Disconnected`/`연결 안 됨`). 남은 것: 구역 머리 오른쪽의 (i)(벤치 파일이 하는 일)가 없다. | uc09-bench 4 |
| B19 | 고쳐짐 | [Discover][Connect][Arm…]이다. 나머지 동작은 머리 …(`crates/hbstudio/src/assembly_register.rs` 633-644)와 Bench 메뉴에 있다. | uc09-bench 4 |
| B20 | 일부 | 방패 아이콘과 키 표시는 생겼다. 남은 것: 단추가 패널 폭이 아니다(약 x 7~182). 키 `Ctrl+Shift+F12`가 단추 밖 오른쪽에 있고 글은 가운데 정렬이다. 견본은 넓은 단추 하나에 왼쪽 아이콘과 글, 오른쪽 흐린 키가 든다. 아래 이유 줄 `Make safe · Unavailable (Disconnected)`는 흐리지만 본문 크기다(`M`의 폭이 트리 글과 같은 11px). J10은 보조 단계다(`crates/hbs_view_bench/src/lib.rs` 884-889에 `.secondary()`가 없다). | uc09-bench 4 |
| B21 | 일부 | Bench 구역의 키·값 줄로 들어갔다. 남은 것(영어만): 키 `Energization ledger`가 두 줄로 감기고, 값이 `0 channels at la…`로 잘린다. J21은 짧은 값이다. 한국어 `마지막 조회 0채널`은 한 줄이다. | uc09-bench en-dark, en-light |
| B22 | 고쳐짐 | | |
| B23 | 일부 | 연결 전에도 선언된 장치와 역할이 보인다. 남은 것: 장치 아이콘이 벤치(모니터) 아이콘이다(견본 칩). 메모가 `Declared · rigol.dp800`(드라이버)이다(견본 `supply → main`, 타입 → 역할). 자식이 DUT별 역할 연결(`main Declared · ecu_a · psu1.ch1`)이고, 모두 펼쳐져 `Declared`가 열세 행에 되풀이된다. 낱말 문제는 N7이다. | uc09-bench 4 |
| B24 | 고쳐짐 | 패널은 `Arm…`이고, 메뉴는 `Bench setup…`, `Choose bench file…`이다(`assembly_menu.rs` 297-353). | |
| B25 | 고쳐짐 | 상태 표시줄 아이콘이 모니터다. | uc09-bench |
| B26 | 고쳐짐 | 굵은 제목, `× Esc`, 구분선, 어둡게 하는 막이 있다. | uc09-setup 4 |
| B27 | 고쳐짐 | 왼쪽 세로 단계 목록이다(N5 참고). | uc09-setup 4 |
| B28 | 고쳐짐 | 구분선, 오른쪽의 [Back][Next(채움)][Close], 왼쪽 상태 자리(1단계에서는 비어 있음, `setup.rs` 1778-1786)가 있다. | uc09-setup 4 |
| B29 | 고쳐짐 | 머리와 키가 겹치지 않는다. | uc09-setup 4 |
| B30 | 일부 | 나뉜 고르기는 오른쪽으로 갔다. 남은 것: 여전히 두 줄이다. 윗줄 오른쪽에 [Source\|Settings fields]만 있고, 아랫줄에 경로와 [Open file][Undo][Redo][Save]가 있다. 경로 `ecu_a.dut.toml`이 보기 영역 왼쪽 끝(x 271)에 붙어 있다. 견본(J14)은 한 줄이다: 왼쪽 경로, 오른쪽 고르기. | uc09-dut-form 4 |
| B31 | 일부 | 구역 머리 아래 키·값 줄, 구분선, 포커스 테 없음은 견본대로다. 남은 것: 키가 보조 크기다(`crates/hbs_view_dut/src/lib.rs` 113 `.secondary()`). 그래서 견본의 --lbl보다 작고, 같은 역할인 Bench·Command 구역의 키(본문, 키트 `section_row`)보다도 작다. | uc09-dut-form 4 |
| B32 | 고쳐짐 | | |
| B33 | 고쳐짐 | | uc04-source 4 |
| B34 | 일부 | 키워드(코드 글꼴, 굵게, 키워드색), 칩, `line 25`가 있다(경미). 남은 것: 제목 줄 아래 구분선이 없다. 칩 글이 본문 크기 `Keyword`다(견본은 작은 `keyword`). | uc04-source 4 |
| B35 | 일부 | 카탈로그 도움말이 보이지만 한 줄로 잘린다(`Check a condition. Inside a window it must …`, ko `…한 번이라…`). 견본은 패널 폭에서 줄을 바꿔 다 보인다. | uc04-source 4, uc03-project |
| B36 | 고쳐짐 | 판정 J17대로다(선언 자료가 없으면 Form을 보이지 않는다). | |
| B37 | 일부 | Arguments 키·값 세 줄이 있다(경미). 남은 것: 머리 오른쪽의 흐린 `on this line`이 없다. | uc04-source 4 |
| B38 | 고쳐짐 | 판정 J17대로다. | |
| B39 | 일부 | 단추가 하나가 됐다. 남은 것: 구역 바로 아래가 아니라 패널 맨 아래(y 약 805)에 패널 폭 단추로 붙어 있어, 구역과 단추 사이가 수백 px 빈다. 견본은 구역 바로 아래의 글 폭 단추다. | uc04-source, uc03-project, uc05-steps 4 |
| B40 | 일부 | 여백은 견본과 비슷해졌다. 남은 것: Arguments 구역 상자가 머리만 감싸고, 줄들은 상자 밖에 있다(좌우 테두리 없음, 목록 행). 견본은 상자 하나가 머리와 줄을 함께 감싼다. | uc04-source 4 |
| B41 | 고쳐짐 | 제목·본문·보조 단계다. 값 칸의 내용 글꼴은 판정 J20대로다. | |
| B42 | 고쳐짐 | 바탕이 #2f343e(light는 밝은 회색)이고 폭은 약 292px이다. | uc04-source en-dark, en-light |
| B43 | 고쳐짐 | 코드로만 봤다. 요약 쪽: Form 구역에 Title, Description, Effects, 매개변수의 키·값이 있고, Arguments에 값, Declared range, Limit의 키·값이 있다(`crates/hbs_view_command/src/rows.rs` 225-364). | 그림 없음 |
| B44 | 일부 | `CONVERSATION`, [Claude], [+], […]가 있다(경미). 남은 것: 에이전트 고르기가 왼쪽에 목록 아이콘(≡)을 달고 있고 오른쪽 꺾쇠(⌄)가 없다. | uc11-conversation, uc11-review 4 |
| B45 | 일부 | 그림에 첨부가 없어 코드로만 봤다. 첨부는 대화 위로 올라왔다. 남은 것: 한 줄의 알약이 아니라 한 행에 하나씩 쌓는 목록(최대 세 행)이고, 모서리가 둥글다(N6). | `crates/hbs_view_conversation/src/lib.rs` 1142-1209 |
| B46 | 일부 | 캡션은 작은 흐린 굵은 글이고 말은 패널 폭에서 줄을 바꾼다(경미). 남은 것: 캡션이 `User`·`Agent`다. 견본은 `You`·`Claude`이고, 머리에서 Claude를 고른 상태다. | uc11 4 |
| B47 | 일부 | [Allow once]가 채움 단추이고 단추가 한 줄이다. 남은 것: 카드 상자가 아니라 포커스 파랑(BorderFocused, #47679e)의 왼쪽 선과 아래 선뿐이고(lib.rs 1275-1295), 아래 선이 패널 오른쪽 끝까지 이어져 잘린 포커스 테처럼 보인다. 요청 제목 `Edit tests/boot.hbt`가 대화 줄과 카드 첫 줄에 두 번 나온다. `Kind · edit`, `Target · tests/boot.hbt`, `Tool call · boot-edit`가 본문 크기 보통 글색이다(견본은 흐린 작은 경로 한 줄). | uc11-conversation, uc11-review 4 |
| B48 | 고쳐짐 | 더 보기로 갔다(`header.rs` 103-122). | uc11 4 |
| B49 | 그대로 | `Proposed changes · 1 file · Lines −1 +1`(본문, 보통 색)과 [Open change review] 단추다. 견본은 흐린 작은 `1 change · open in Review` 한 줄이다. | uc11-conversation, uc11-review 4 |
| B50 | 일부 | 자리 글과 [Send](채움 단추, 턴 중이라 꺼짐)가 생겼다(경미). 남은 것: Send가 입력 칸 오른쪽 가운데에 있다(견본은 입력 칸 아래 오른쪽). 입력 칸이 패널 왼쪽 끝에 붙어 있다(N3). | uc11 4 |
| B51 | 고쳐짐 | `Usage · Unknown`/`사용량 · 알 수 없음`이다. | uc11 4 |
| B52 | 고쳐짐 | 견본도 카드와 아래 줄 사이가 빈다. | uc11 4 |
| B53 | 고쳐짐 | 저장된 배치가 없으면 왼쪽 Project, 오른쪽 Command, 아래 Run and debug다(`crates/hbstudio/src/assembly_window.rs` 110-127). 저장된 id가 없는 패널이면 그 영역의 첫 패널을 연다(`crates/hbs_shell/src/shell.rs` 489-498). uc01-welcome이 그 배치다. | uc01-welcome 4 |

## 새 차이
| 번호 | 장면 | 무엇 | 견본 | 앱 | 심각도(주요·경미) |
|---|---|---|---|---|---|
| N1 | uc03-folders(네 그림) | Folders 보기의 프로젝트 뿌리 행 | 폴더 아이콘이 있는 보통 트리 행이다. 자식은 한 단계(14px) 들어간다. | 펼침표와, 테두리·그림자가 있는 단추 `bench-demo`다(`view.rs` 894-924). 폴더 아이콘이 없다. 자식 펼침표가 뿌리 펼침표에서 8px만 들어간다(그 밑 단계는 14px). | 경미 |
| N2 | uc09-dut-form(en-dark, en-light) | Command 패널의 상태 칩 | (이 상태의 견본은 없다) | `Unavailable (Unavailable for this file type)`와 `DUT profile and bench: Unavailable (Unavailable for this file type)`가 주황 경고 칩 둘이다. 이유 안에 상태 낱말이 되풀이되고, 둘째 칩은 두 줄로 감긴다. 한국어 `쓸 수 없음(이 파일 종류에는 없음)`은 바르다. | 경미 |
| N3 | uc11-conversation, uc11-review(네 그림) | 대화 패널 아래쪽의 여백 | 패널 전체가 같은 안쪽 여백(10px)이다. | 대화 줄은 8px 들어가지만, 변경 요약, 입력 칸, `Usage · Unknown`, [Stop]은 패널 왼쪽 끝(x 1110)에 붙어 있다. 요약과 사용량은 본문 크기 보통 글색이다(J9의 흐린 보조 글이 아님). | 경미 |
| N4 | uc11-conversation, uc11-review(네 그림) | 턴 중의 [Stop] | 이런 줄이 없다(같은 허용 요청 상태에서 Send만 있다). | 패널 맨 아래에 패널 폭의 [Stop] 막대가 있다. | 경미 |
| N5 | uc09-setup(네 그림) | 마법사 몸 | (그림 없음, 견본 모달 규칙) | 첫 칸 위에 머리 없는 가로선이 떠 있다(`section_row`의 윗선, `setup.rs` 1690). 단계 목록의 글이 가운데 정렬된 나뉜 고르기 단추다. 1단계에서는 몸의 대부분이 빈다. | 경미 |
| N6 | (코드만) 대화 첨부 칩 | 칩 모서리 | 각진 모서리다(소유자 지침: 상자와 카드는 각진 모서리). | `.rounded_md()`(`crates/hbs_view_conversation/src/lib.rs` 1164) | 경미 |
| N7 | uc09-bench(네 그림) | 선언 장치 행의 낱말 | `psu1  supply → main`(타입 → 역할) | `psu1 Declared · rigol.dp800`, `main Declared · ecu_a · psu1.ch1`. `Declared`/`선언됨`은 `ux.md` 3절(434행) 드라이버 검증 수준의 고정 어휘인데, 여기서는 "벤치 파일에 적힘"의 뜻으로 드라이버 이름 바로 앞에 붙는다. 그래서 "rigol.dp800 드라이버의 검증 수준이 선언됨"으로 읽힌다(`crates/hbs_view_bench/src/rows.rs` 197, 218, 229). | 주요 |

## 소유자의 세 지적
- **① 처음 켤 때 왼쪽에 벤치 단추가 늘어놓인 것: 고쳐짐(작은 것이 남음).**
  - 저장된 배치가 없으면 왼쪽은 Project다. 없어진 패널 id가 저장돼 있으면 첫 패널로 간다(B53). uc01-welcome이 그 배치다.
  - Bench 패널은 견본의 짜임이다: Bench 구역, [Discover][Connect][Arm…], 넓은 안전 단추, 선언 장치 목록. 나머지 여덟 동작은 머리 …와 Bench 메뉴에 있다.
  - 남은 것: 안전 단추의 키가 단추 밖에 있고, 이유 줄이 본문 크기다(B20). 영어에서는 통전 기록부 줄이 두 줄이다(B21). Bench 구역의 (i)가 없다(B18). 낱말 `Declared`도 남았다(N7).
  - 저장된 배치에 Bench가 활성으로 남아 있으면 그대로 Bench가 열린다. 판정 J26의 설계다.
- **② 같은 역할의 글이 같은 크기인가: 내 영역의 목록 행은 같다. 키 칸과 보조 줄이 섞여 있다.**
  - 대문자 높이가 다음 모두에서 8~9px이다: 트리 행, Outline 행, 벤치 장치 행, Command 키, 대화 말, 결과의 실행 기록 행(uc08-results `17:31 UTC`).
  - `M`의 폭은 트리와 벤치에서 같은 11px이다. 실행 기록만 커 보이던 것은 이 그림들에서는 보이지 않는다.
  - 남은 섞임은 셋이다:
    - 키·값 줄의 키: DUT 폼은 보조 크기이고, Bench·Command·마법사는 본문 크기다(B31).
    - 안전 단추의 이유 줄은 본문 크기다(J10은 보조, B20).
    - 대화 아래쪽의 변경 요약과 사용량은 본문 크기 보통 글색이다(N3).
- **③ Ctrl+= / Ctrl+- 확대·축소: 메뉴는 있다. 확대한 그림이 없어 화면으로는 확인하지 못했다.**
  - uc02-menu-view의 View 메뉴에 Zoom In `Ctrl+=`, Zoom Out `Ctrl+-`, Reset Zoom `Ctrl+0`이 있다.
  - 내 영역 코드에는 글 크기와 함께 커지지 않는 고정 px이 남아 있다(ADR 0054 결정 5는 "간격도 비례"):
    - 키트 구역의 머리와 줄 안쪽 여백 10px, 키 칸 130px, 줄 위아래 4px(`crates/hbs_ui/src/surface.rs` 277, 304-312). Bench, Command, 마법사가 쓴다.
    - 대화 조작 행의 들여쓰기 24px(`crates/hbs_view_conversation/src/lib.rs` 1315, 1333).
    - 무장 대화상자 트리 높이 250px, 280px(`crates/hbs_view_bench/src/approval.rs` 691, 928).

## 정직성·어휘
- **N7(주요).** 벤치 패널의 선언 장치 행 `Declared · <드라이버>`는 드라이버 검증 수준의 고정 낱말 `Declared`/`선언됨`(ux.md 3절 434행)을 다른 뜻("벤치 파일의 선언")으로 쓴다. 정직성 규칙 8(검증 수준을 드러낸다)과 축이 겹쳐, 검증 수준으로 잘못 읽힐 수 있다.
- **N2(경미, 영어만).** `Unavailable (Unavailable for this file type)`는 `쓸 수 없음(이유)` 꼴의 이유 자리에 상태 낱말이 다시 들어간다. 한국어는 바르다.
- 그 밖에 내 영역에서 본 상태 글은 고정 어휘와 맞는다: `Disconnected`/`연결 안 됨`(427행), `Make safe · Unavailable (Disconnected)`, `No selection`·`Not a command line`(478행), `Usage · Unknown`/`사용량 · 알 수 없음`(1090행), `Selected`/`고름`.
- 대화 캡션 `User`/`Agent`는 어휘 위반은 아니지만, 알려진 에이전트 이름(Claude)을 보이지 않는다(B46).

## 확인하지 못한 것
- 툴팁의 실제 글과 자리: 구역 (i), 통전 기록부의 전체 값, 꺼진 Arm…의 이유, 첨부 칩.
- 펼친 DUT 프로필(B12), 팩 명령의 Command 패널(B43), 첨부 칩(B45)은 장면이 없어 코드로만 봤다.
- 무장한 상태(유휴 카운트다운, [Keep armed], 무인 허가 줄)와 벤치 머리 …를 펼친 모양.
- 확대·축소한 화면. 장면이 기본 크기뿐이다.
- 키보드로 포커스를 옮겼을 때의 테(J27).
- B11의 원인은 코드를 읽은 추측이다. 실행해 확인하지 않았다.
- uc09-setup ko-light, uc11-review en-light·ko-light는 마법사와 대화 영역만 확인했다.
