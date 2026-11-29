# 다시 대조 A. 틀과 글자
- 본 그림: 24개 × 4(영어·한국어 × One Dark·One Light. 영어 One Dark는 24장 모두 원래 크기로 봤고, 나머지는 원래 크기나 잘라 키운 그림, 일부는 반 크기 묶음으로 봤다). 견본 그림 22장.
- 대상: `D:\hbstudio-wt\g1` 커밋 `f3ccf398`의 장면 그림(`target\uix\shots`). 파일과 worktree는 고치지 않았고 cargo, gate, 앱은 돌리지 않았다. 글자 크기는 그림의 화소로 잰 낱말 폭과 대문자 높이로 견줬다(같은 낱말이 같은 폭이면 같은 단계다).

## 앞 표의 줄마다
| 줄 | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| A1 | 고쳐짐 | (판정 J10대로 이유가 오른쪽 칸에 보조 단계 흐린 글로 간다. 다만 이 때문에 생긴 이름 잘림은 N1) | uc02-menu 4장 |
| A2 | 고쳐짐 | | uc02-menu, uc02-menu-view |
| A3 | 고쳐짐 | | uc02-menu |
| A4 | 고쳐짐 | | uc02-menu-view(영역 토글은 팔레트에만 남음) |
| A5 | 고쳐짐 | (J30: 이 회차에 더하지 않음. 코드의 Help는 Keyboard shortcuts, About hbstudio) | 코드 |
| A6 | 고쳐짐 | | 전 장면 |
| A7 | 고쳐짐 | | 전 장면(높이 30, 단추 간격·크기 같음) |
| A8 | 고쳐짐 | | 전 장면(#3b414d, 밝은 테마 #dcdcdd) |
| A9 | 일부 | 한 줄 머리(대문자 흐린 제목 + 부제 + 오른쪽 도구 + `…`, × 없음)는 견본대로다. 남은 것: 머리 왼쪽 여백이 3.5px(견본 10px)이고 제목과 부제 사이가 약 3px(견본 약 7px)라 `PROJECTbench-demo`, `COMMANDexpect`, 한국어 `프로젝트bench-demo`처럼 붙어 보인다(`hbs_shell/src/shell_status.rs` dock_header의 `px(space)`, `gap(space*0.5)`) | 옆·아래 패널이 있는 전 장면, 4장 모두 |
| A10 | 고쳐짐 | | uc03-project, uc04-source |
| A11 | 일부 | 대문자 보조 단계 제목, 오른쪽 개수는 견본대로다. 남은 것: (i) 아이콘이 14px(견본 10px), 위아래 구분선이 양쪽 8px 안쪽에서 끊기고(견본은 패널 폭 가득), 첫 구역 머리 위에 8px 빈 띠가 있다 | uc03-project, uc04-source en-dark |
| A12 | 고쳐짐 | (활성 탭의 이름과 × 사이가 약 19px로 견본 9px보다 넓다. N8에 묶음) | 탭이 있는 전 장면 |
| A13 | 고쳐짐 | | 전 장면(포인터로 고른 영역에 파란 틀 없음) |
| A14 | 고쳐짐 | | 전 장면(1px #363c46, 밝은 테마 #dfdfe0) |
| A15 | 일부 | 한 줄(빵부스러기, 진단 수, 팩 상태, 보기 고르기, ▷)은 됐다. 남은 것: 빵부스러기의 둘째 구분자가 쉼표처럼 낮게 그려지고 두 구분자 모두 앞뒤 간격이 없으며 앞 마디가 흐리지 않다(N2). 확인된 팩의 파란 (i) 아이콘이 `.hbt` 단추 테두리에 붙어 있다. DUT 문서의 도구 줄은 두 줄이다(N11) | uc04-source, uc03-*, uc05-*, uc07-debug 4장 모두 |
| A16 | 고쳐짐 | | uc04-source 등(둘째 칩 줄 없음) |
| A17 | 고쳐짐 | | 나뉜 고르기가 있는 전 장면(높이 24, 구분선, 고른 것 떠오른 바탕) |
| A18 | 고쳐짐 | | 문서 탭 장면 4장 모두(붉은 ⊗, 노란 ⚠ 그려짐) |
| A19 | 고쳐짐 | | 전 장면(monitor 모양) |
| A20 | 고쳐짐 | | uc03-outline, uc08-results |
| A21 | 고쳐짐 | | 전 장면(고른 패널은 파란 아이콘만) |
| A22 | 고쳐짐 | (높이 25, 무리 사이 구분선. 여백·간격 차이는 N8) | 전 장면 |
| A23 | 고쳐짐 | | uc07-debug, uc10-monitor |
| A24 | 고쳐짐 | | uc14-palette, uc06-run-settings, uc09-setup(막 있음, 팔레트 위 70, 대화상자 위 60) |
| A25 | 고쳐짐 | | uc14-palette |
| A26 | 고쳐짐 | | uc14-palette(이유가 오른쪽 칸 보조 단계, 견본과 낱말 폭 같음) |
| A27 | 고쳐짐 | | uc14-palette |
| A28 | 고쳐짐 | | uc14-palette(폭 620, 행 25) |
| A29 | 고쳐짐 | | uc06-run-settings, uc09-setup(머리 줄, × Esc, 바닥 줄 오른쪽 단추) |
| A30 | 고쳐짐 | | uc13-settings 4장(820×520, 머리·바닥 줄) |
| A31 | 고쳐짐 | | uc13-settings |
| A32 | 고쳐짐 | | uc13-settings(`en English ⌄`) |
| A33 | 고쳐짐 | | uc13-settings(`− 14 +`) |
| A34 | 고쳐짐 | | uc13-settings(`Reset`, 기본값이면 꺼짐. ko는 언어가, light는 테마가 기본값이 아니라 켜짐: 맞음) |
| A35 | 고쳐짐 | (영어는 견본 낱말. 한국어와의 어긋남은 N10) | uc13-settings en |
| A36 | 고쳐짐 | | uc01-welcome |
| A37 | 고쳐짐 | | uc01-welcome |
| A38 | 고쳐짐 | | uc01-welcome |
| A39 | 일부 | CSV 표·거부의 `Read-only`, `Cannot convert`는 안쪽으로 들어왔다. 여전히 x=0에 붙은 글: Run and debug의 DUT profiles 줄 `ecu_a.dut.toml`(전 장면), 결과의 `Record · Simulation · event 2 …`, 다이어그램의 `Plan`, `Line 24`, `Window · Plan …`, 모니터의 `Manual`과 `Unavailable (No manual operation …)`, 대화의 `Proposed changes …`, `Usage · Unknown`, 검토의 `Lines 24 → 24`, 팩의 `Pack ID to permit`, DUT 폼의 `ecu_a.dut.toml`, Inspect 표 머리 `Reading`, 실행 설정의 `Target` 이름표, 환영의 `No DUT profile selected`, `No halt inspection` | uc01, uc04-source, uc05-diagram, uc06, uc08, uc09-dut-form, uc10, uc11-*, uc12 4장 모두 |
| A40 | 고쳐짐 | | uc04-source, uc12-packs(모두 #2f343e) |
| A41 | 고쳐짐 | | 전 장면(#2c3a52 + 1px 테, 밝은 테마 #dfe3fa) |
| A42 | 고쳐짐 | | 전 장면(글 단추 24px) |
| A43 | 고쳐짐 | | uc04-source(칸 56px, 번호와 코드 사이 14px) |
| A44 | 고쳐짐 | (판정: 내용 글꼴 15 유지) | |
| A45 | 고쳐짐 | | 트리·목록 전 장면(`Marker in RAM` 78px로 견본과 같음, 메모 `commands/power.hbt` 109px 대 견본 108px) |
| A46 | 일부 | 그림이 없어 코드로 봤다: 상태 표시줄 항목의 StatusLabel 글은 보조 단계가 됐지만(`hbs_ui/src/button.rs` StatusLabel의 `secondary_size`) 여전히 색 바탕과 테두리가 있는 칩이다. 견본의 상태 표시줄 글은 바탕 없는 글 | 코드(`hbstudio/src/items.rs`) |
| A47 | 일부 | 결과 도구 줄은 영어에서도 한 줄이다. 벤치 패널은 영어에서 이름표 `Energization ledger`가 두 줄로 접히고 값이 `0 channels at la…`로 잘린다. 한국어는 한 줄 | uc09-bench-en-dark, uc09-bench-en-light |

## 새 차이
| 번호 | 장면 | 무엇 | 견본 | 앱 | 심각도(주요·경미) |
|---|---|---|---|---|---|
| N1 | uc02-menu-en-dark, -en-light | 꺼진 메뉴 항목의 이름이 잘림(A1을 고치며 생김) | 이름 `New project…`는 온전하고 이유는 오른쪽 칸 | `New projec…`로 잘리고 오른쪽 칸에 `Unavailable (bench connected or run in progress)`. 한국어 `새 프로젝트...`는 온전하다. 팝업 폭 계산(`hbs_ui/src/menu.rs` 약 249~281행)이 그려진 행보다 좁게 나오는 것으로 보임(추측) | 주요 |
| N2 | 캐럿이 테스트나 step 안에 있는 편집기 장면(uc03-*, uc04-source, uc04-problems, uc05-*, uc07, uc09-bench, uc10, uc11-conversation), 4장 모두. 간격 없는 첫 구분자는 도구 줄이 있는 전 장면 | 빵부스러기 구분자 | `tests › boot.hbt › Boot banner and current`. 구분자 앞뒤 간격, 앞 마디는 흐린 글, 마지막 마디는 Text | `tests ›boot.hbt ,Start the target`. 둘째 구분자가 기준선 아래로 내려간 쉼표 모양으로 그려지고, 두 구분자 모두 간격이 없고, 모든 마디가 같은 색. 첫 구분자는 경로 글에 이어 붙인 ` › `(`hbstudio/src/assembly_tabs.rs` 559행)이고 둘째는 맨 글자 `"›"` 자식(`hbs_view_source/src/view.rs` 256행)이라 서로 다르게 그려짐 | 주요 |
| N3 | uc11-conversation, uc11-review 4장 모두 | 대화 입력 칸의 글자 크기 | `Message…` 본문 단계 | `Write a message…`가 내용 글꼴 크기 15px(대문자 높이 12px, 같은 패널의 말 본문은 9px). `hbs_view_conversation/src/lib.rs` 245행이 `InputTextStyle::Content`. J20은 내용 글꼴을 코드 글에만 쓴다 | 주요 |
| N4 | uc09-bench 4장 모두 | 안전 상태 단추의 꺼진 이유 줄 크기 | (J10·J21) 보조 단계의 흐린 한 줄 | `Make safe · Unavailable (Disconnected)`가 본문 단계(낱말 `Make` 28px로 단추 이름표와 같음) | 경미 |
| N5 | uc08-results, uc11-conversation, uc11-review 4장 모두 | 키트 메뉴 단추의 모양 | `[Export ⌄]`, `[Claude ⌄]`. 꼭 맞는 폭, 뒤에 꺾쇠 | 앞에 ≡ 아이콘, 꺾쇠 없음. 결과의 `Export`는 팝업 폭만큼(약 222px) 늘어나 머리 가운데를 차지함(`hbs_ui/src/menu.rs` 635행 `.icon(Icon::Menu)`, 657행 `w(popup_width)`) | 경미 |
| N6 | uc01, uc04-*, uc06, uc09-bench, uc13, uc14 등 | 키·값 줄의 값이 상태 칩일 때 크기 | Run의 `Simulation run · ecu_a`, `Paused (breakpoint)`, 벤치의 `Not connected`가 키와 같은 본문 글 | StatusLabel 칩(보조 단계 + 색 바탕)이라 같은 표에서 값이 키보다 작다(`Simulation` 52px 대 본문 58px). 칩 안에서 글이 접힘: `Target · Simulation / run`(uc06, uc09, uc14, uc04-csv-* 영어) | 경미 |
| N7 | Run and debug가 열린 전 장면 4장 모두 | 패널 안 탭(Inspect, Breakpoints, Output) | 글 탭, 고른 탭에 1px 강조색 밑줄 | 가운데 탭 줄과 같은 모양(회색 띠, 구분선, 상자 모양의 고른 탭) | 경미 |
| N8 | 전 장면 | 상태 표시줄과 탭의 간격 | 상태 표시줄 왼쪽 여백 약 14px, 아이콘 사이 약 30px, 오른쪽 아이콘 무리 안에 구분선 없음. 탭 이름과 × 사이 9px | 왼쪽 여백 약 3px, 아이콘 사이 약 20px, ∿와 >_ 사이에 구분선이 더 있음. 탭 이름과 × 사이 약 19px | 경미 |
| N9 | uc02-menu, uc02-menu-view 4장 모두 | 펼친 메뉴의 위치 | 팝업이 제목 막대 아래 끝에서 시작 | 팝업 위 테두리(y=25)가 제목 막대(y 0~29) 안으로 약 5px 올라와 겹침 | 경미 |
| N10 | uc13-settings-ko-dark, -ko-light | 한국어 설정 이름과 설명 | (영어 견본) `Theme` / `One Dark, One Light, or follow the system.` | 영어는 견본 낱말로 바뀌었으나 한국어는 계약 표(`hbs_view_settings.md` 160~164행) 그대로라 두 언어가 다른 말을 함: `테마 모드`, `비었으면 dark. One Dark로 표시한다.`, `비었으면 soft_shadow. …`(설정 파일의 원값이 화면 글에 나옴) | 경미 |
| N11 | uc09-dut-form 4장 모두 | DUT 문서의 도구 줄 | (J14) 한 줄: 빵부스러기, 오른쪽 보기 고르기 | 두 줄: 첫 줄에 `[Source \| Settings fields]`만 오른쪽에, 둘째 줄에 x=0의 `ecu_a.dut.toml`과 `[Open file] [Undo] [Redo] [Save]`. 빵부스러기 없음 | 경미 |
| N12 | Run and debug의 Inspect가 보이는 장면(uc03-*, uc04-source, uc05-*, uc07, uc10, uc11-*, uc12) | Inspect 표의 행 높이 | 행 27px | 행 16px이라 15px 코드 값(`closed`, `0.21 A`)이 행을 꽉 채우고 위아래 여백이 없음. 같은 앱의 모니터 표는 28px. D 영역과 겹침 | 경미 |
| N13 | uc04-source, uc07-debug 등 ko 장면, en 장면 | Run 구역 값의 줄바꿈 | 한 줄 `0.84 s` | 한국어 `관찰 시각 · 840 ms · 가` / `상 시계`로 낱말 `가상` 가운데서 끊김. 영어는 `840` / `ms`로 수와 단위가 갈림. 값 안에 키 `Observation time`이 되풀이됨. D 영역과 겹침 | 경미 |
| N14 | uc03-folders 4장 모두 | Folders 보기의 뿌리 행 | 꺾쇠 + 폴더 아이콘 + `bench-demo` | `bench-demo`가 테두리 있는 단추 모양 상자로 그려지고 폴더 아이콘이 없으며 행이 더 높음. B 영역과 겹침 | 경미 |
| N15 | uc05-steps 4장 모두 | 슬롯 카드 제목의 글꼴 | 카드 제목 `Start the target`은 UI 글꼴 굵은 본문 | 카드 제목이 모두 코드 글꼴 15px. 코드 조각(`probe.connect`)뿐 아니라 step 제목 `Start the target`도. C 영역과 겹침 | 경미 |

## 소유자의 세 지적
- **① 처음 켤 때 왼쪽의 벤치 단추.** 해결(내 영역 몫). 저장된 배치가 없는 첫 장면(uc01-welcome)은 왼쪽 Project(`No folder open`), 오른쪽 Command, 아래 Run and debug다(J26). 벤치 패널(uc09-bench)은 Bench 구역 키·값 줄, `[Discover] [Connect] [Arm…]`, 넓은 `Make safe` 줄, 장치 목록이고 격자로 늘어놓인 단추는 없다. 남은 작은 것: 영어에서 `Energization ledger`가 두 줄로 접힘(A47), 꺼진 이유 줄의 크기(N4). 단축키가 단추 밖에 있는 것은 B 영역.
- **② Run history의 글만 큰 것.** 해결. 실행 기록 행이 본문 단계다: `17:31` 33px, `Simulation` 58px로 견본과 같고, 트리 행(`Marker in RAM` 78px)과도 같은 단계다. 24개 장면에서 역할별 크기를 재 보니 행·키·구역 제목·대화상자 제목·설정 이름은 본문(12.25), 메모·개수·키 칸·상태 표시줄·설정 설명은 보조(10.9), 코드와 값 칸은 15로 대체로 맞다. 남은 예외 넷: 대화 입력 칸 15px(N3), 안전 상태 이유 줄이 본문(N4), 상태 칩 값이 키보다 작음(N6), 슬롯 카드 제목이 코드 글꼴(N15).
- **③ Ctrl+= / Ctrl+- 확대·축소.** 들어갔다. View 메뉴 끝 구획에 `Zoom In Ctrl+=`, `Zoom Out Ctrl+-`, `Reset Zoom Ctrl+0`(한국어 `확대`, `축소`, `원래 크기`)이 네 그림 모두에 있다. 키(`ctrl-=`, `ctrl-shift-=`, `ctrl--`, `ctrl-0`, `hbs_shell/src/keymap.rs` 129~136행)와 팔레트 명령이 있고, 시험(`hbstudio/tests/start/zoom.rs`)이 키, 메뉴, 팔레트의 키 글, 설정 파일 바이트의 무손실 편집, 다시 읽은 크기, 범위 끝과 잘못된 모양 설정에서 두 입구가 함께 꺼지는 것을 본다. `quality-rules.md` 설정 7·8 행과 `ux.md`, 설계 10장, 설명서에 키가 있다. 확대한 화면의 그림은 없어 눈으로는 확인하지 못했다.

## 정직성·어휘
- uc09-dut-form 영어: Command 패널이 `Unavailable (Unavailable for this file type)`, `DUT profile and bench: Unavailable (Unavailable for this file type)`로 낱말을 되풀이한다. 꼴(`쓸 수 없음(이유)`)은 지키지만 이유 글이 다시 `Unavailable`로 시작한다. 한국어는 `쓸 수 없음(이 파일 종류에는 없음)`으로 괜찮다. 경미.
- 꺼진 이유의 대소문자가 입구마다 다르다: 메뉴 `Unavailable (bench connected or run in progress)`는 소문자, 팔레트 `Unavailable (No connected bench)`는 대문자 시작. 견본은 둘 다 소문자. 경미.
- 주도 세션 판단 필요: uc04-problems에서 문서에 풀리지 않음 진단이 1개 있고 편집기 도구 줄은 붉은 `⊗ 1`을 보이는데, 상태 표시줄은 `⊗ 0 ⚠ 0`만 보인다(풀리지 않음은 상태 표시줄 수에 없다). 견본의 상태 표시줄도 ⊗와 ⚠ 둘뿐이라 견본과는 같다. 다만 상태 표시줄만 보면 실행을 막는 진단이 없는 것처럼 읽힌다(`ux.md` 531행: 풀리지 않음은 별도의 심각도).
- 그 밖에 0이나 통과로 채운 값, 고정 어휘 밖의 상태 낱말은 내 영역 장면에서 찾지 못했다. `Disconnected`, `Make safe`, `Selected`, `Not selected`, `Unavailable (…)`/`쓸 수 없음(…)`, `Virtual clock`은 고정 어휘대로다.

## 확인하지 못한 것
- 확대·축소한 상태의 화면(행 높이, 간격이 함께 바뀌는지)과 범위 끝에서 꺼진 Zoom 항목의 모양: 그런 장면 그림이 없다. 코드와 시험으로만 봤다.
- Edit, Run, Debug, Bench, Help 메뉴의 펼친 모양: 그림은 File, View뿐이다.
- 포인터를 올린 모양, 툴팁(꺼진 단추의 이유, 진단 수의 낱말, 기록의 전체 이름), 키보드로 옮긴 포커스 테, 메뉴의 키보드 활성 행: 그림이 없다.
- 상태 표시줄의 StatusLabel 항목(문서·설정·메시지, A46): 어느 장면에도 나오지 않는다.
- 창이 비활성일 때의 제목 막대 색.
