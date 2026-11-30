# 다시 대조 B
- 본 그림: 9개 × 4(uc03-project, uc03-folders, uc03-outline, uc04-source, uc09-bench, uc09-setup, uc09-dut-form, uc11-conversation, uc11-review). 좌우 패널만 본 장면 7개: uc01-welcome × 4, uc04-problems × 4(오른쪽), uc05-steps × 4(Command와 오른쪽 Details 열), uc02-menu(en-dark, ko-light), uc02-menu-view(en-dark), uc08-results(en-dark, ko-light), uc12-packs(en-dark, ko-dark). 확대·축소 20장: uc09-bench 넷, uc04-source 넷, uc11-conversation +4, uc05-steps +4는 전체를 봤고, 나머지 열 장(+4)은 좌우 도크만 오려 봤다.
- 견본: full-m-bench, -source, -source-light, -welcome, -folders, -outline, -conversation. 견본 원본 `ui-mock.html`의 CSS(.phead, .lsec, .row/.row .chev/.row .ico/.row .note/.row .cnt, .subhdr, .sect-h/.sect-r, .help, .permcard, .composer, benchPanel, treeKinds, treeFolders, outline)와 견줬다.
- 길이와 색은 그림의 픽셀 표본에서 읽었다(1400×860 그림 기준 px, 견본은 창 왼쪽 위를 0으로 옮긴 값). 잘라 낸 그림은 `B4crops\`에 있다. 코드는 `D:\hbstudio-wt\g1`(2b559804)의 경로다.

## 앞 표의 줄마다
| 줄 | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| B12 | 일부 | (장면 없음, 코드로만 봤다) 하위 머리가 견본의 설명 구절이 됐다(`Roles · names the tests use for devices`, `Simulation model · how the simulated board answers`, 한국어 `역할 · 테스트가 장치를 부르는 이름`). 아이콘 없이 작은 흐린 글로 그린다(`crates/hbs_view_explorer/src/rows.rs` 355-382, `source.rs` 162-166, `crates/hbs_ui/src/tree.rs` 1030). 남은 것: 견본 `.subhdr`는 대문자와 자간(.05em)인데 앱은 보통 대소문자 그대로다(`tree.rs` 1022의 대문자 바꿈은 구역 머리에만 쓴다). | 코드 |
| B15 | 고쳐짐 | 목록이 패널 끝까지 쓰고(고른 행 테 x 1~268), 첫 행이 머리 바로 아래다. 이름과 메모 사이가 13px(`setup` 끝 x 72 → `line 7` x 85, 견본 13px)이고 이름 시작 x 42가 견본과 같다. | uc03-outline 4 |
| B23 | 일부 | 장치 아이콘이 역할의 파랑이 됐다(#6da1d7 근처, 견본 c-role). 남은 것: 장치 목록과 그 위 구분선이 패널 안쪽 7px 안에 있다(구분선 x 7~262, 견본은 패널 끝까지 x 0~269). 그래서 장치 이름이 x 50이다(견본 43). 펼침표 칸은 비어 있고 행이 펼쳐지지 않는다(배선은 툴팁, J33). | uc09-bench 4 |
| B31 | 고쳐짐 | 키가 흐린 색(밝기 170, Bench 키 168)이고 크기도 Bench 키와 같다(어센더 9px). 값이 키 시작에서 138px 뒤(견본 130 + 10)에 온다. 이 고침으로 생긴 키 잘림은 N3에 적는다. | uc09-dut-form 4 |
| B40 | 고쳐짐 | Arguments 상자가 설명 글과 같은 선(x 1118, 글 x 1117)에서 시작하고 스크롤 막대 칸이 없다. 머리 오른쪽 글의 여백은 N2에 적는다. | uc04-source 4, uc03-project, uc04-problems |
| B47 | 일부 | 카드가 패널 안쪽에 들어왔고(x 1120~1389, 견본 안쪽 12·10px), 제목 `Permission request · Edit tests/boot.hbt`가 카드 안의 첫 줄이다. 남은 것: 제목이 보조 크기의 굵은 글이다(`Permission` 폭 57px, 견본 본문 굵은 글 62px). 카드 안이 흐린 작은 세 줄 `Kind · edit`, `Target · tests/boot.hbt`, `Tool call · boot-edit`이다(견본은 흐린 경로 한 줄). 카드 테두리가 깨진 것은 N1에 적는다. | uc11-conversation 4, uc11-review 4 |
| B49 | 고쳐짐 | `1 change · open in Review`/`변경 1개 · 검토에서 열기`가 입력 칸과 같은 왼쪽 선(x 1117)의 흐린 작은 글이다. | uc11-conversation 4, uc11-review 4 |
| B2-N1 | 고쳐짐 | 뿌리가 펼침표 x 13, 폴더 아이콘, 이름 x 45이고 자식은 견본 자리다(benches 이름 x 57, ecu_a.dut.toml x 70, 견본 57, 70). 뿌리만 2px 오른쪽이라 뿌리에서 자식까지 12px이다(견본 14px). 화소 몇 개라 고쳐짐으로 센다. | uc03-folders 4 |
| B3-N1 | 고쳐짐 | 머리, 세 행, 아래 테두리가 다 보이고 그 아래 9px 띄어 [Open argument form]이 온다. 값이 `$dut.var.boot_banner`까지 다 보인다. +4와 −2(영어·한국어)도 같다. uc03-project의 `Title  Boot banner and curr…`은 값이 패널 폭보다 길어 줄인 것이다(J34의 차례, 전체는 툴팁). | uc04-source 4, uc03-project, uc04-problems 4, uc04-source ±4장 |
| B3-N2 | 고쳐짐 | `No folder open`/`열린 폴더 없음`이 x 8에서 시작한다. Folders 보기의 `Filter by tag` 칸이 x 8~261이고 머리 아래 선에서 9px 띄어 있다. | uc01-welcome 4, uc03-folders 4 |
| B3-N3 | 고쳐짐 | 이름과 메모 사이가 Outline 13px, Commands 12px(`power_up` 끝 x 96 → x 108, 견본 12px), 벤치 장치 12px(`psu1` 끝 x 75 → `→` x 87)이다. | uc03-outline, uc03-project, uc09-bench 4 |
| B3-N4 | 고쳐짐 | `Devices in bench file (i)`/`벤치 파일의 장치 (i)`가 목록 머리 한 줄이고, 보조 크기(대문자 높이 8px)의 흐린 글(밝기 164, 장치 이름 217)이며 (i)가 글 뒤에 있다(J46). | uc09-bench 4, ±4장 |
| B3-N5 | 고쳐짐 | 머리 아래 선(y 57) 하나 뒤에 첫 구역 띠가 온다. 견본과 같은 한 줄이다. | uc03-project 4 |
| B3-N6 | 일부 | 그림에서는 고쳐졌다: Command 패널의 `Unresolved`/`풀리지 않음`이 편집기 도구 줄·진단 띠·Problems·상태 표시줄과 같은 물음표 원 아이콘과 색이다. 남은 것(코드로만 봤다): 같은 패널의 인자 폼 쪽([Open argument form]을 누른 뒤의 쪽)은 여전히 `Unresolved`를 오류 아이콘(`Icon::Error`, `StatusTone::Error`)으로 그린다(`crates/hbs_view_command/src/rows.rs` 503-510). J45는 「어디서나 같은 한 아이콘」이다. | uc04-problems 4, 코드 |
| B3 정직성·어휘(장치 행의 타입) | 고쳐짐 | J46대로 `psu1  → main (supply)`, `relay1  → ign (relay)`처럼 타입이 괄호 안에서 역할에 붙는다. 한국어도 같은 꼴이다. 툴팁(출처 프로필·역할·드라이버)은 그림으로 보지 못했다. | uc09-bench 4 |

## 새 차이
| 번호 | 장면 | 무엇 | 견본 | 앱 | 심각도(주요·경미) |
|---|---|---|---|---|---|
| N1 | uc11-conversation, uc11-review(네 그림씩), uc11-conversation +4 | 권한 카드의 테두리 | `.permcard` 상자 하나가 제목, 경로, 단추 줄을 모두 감싼다. | 카드 테두리가 ㄴ자로 깨진다. 글 줄의 오른쪽 테두리(x 1389)가 y 286에서 끝나고 그 오른쪽 아래에는 아랫선이 없다. 단추 줄만 따로 좁은 테두리(x 1120~1260, 아랫선 y 314)를 가져 카드 아래로 튀어나와 보인다. 카드의 줄마다 제 폭으로 좌우 테두리를 긋고(`crates/hbs_view_conversation/src/lib.rs` 1283-1308, 글 줄과 단추 줄이 각자 `w_auto()`와 `border_x_1()`), 아랫선은 단추 줄에만 있다. 단추 줄이 마지막 글 줄에 틈 없이 붙는다. | 주요 |
| N2 | Command 패널이 보이는 모든 장면의 네 그림(uc04-source, uc03-project, uc04-problems, uc09-bench 등), 확대·축소 모두 | Arguments 머리 오른쪽의 `on this line`/`이 줄의 인자` | `.sect-h`의 오른쪽 안쪽 여백 10px 안에 흐린 글이 끝난다. | 글 끝(x 1390)이 상자 오른쪽 테두리(x 1391)에 닿는다. 왼쪽 `Arguments`는 12px 들어가는데 오른쪽은 여백이 없다. +4, −2에서도 같다. | 경미 |
| N3 | uc09-dut-form(네 그림) | 긴 키의 잘림 | (같은 화면의 견본 없음. 견본 `.sect-r`의 키 칸은 130px) | B31을 고쳐 키 칸이 168px에서 130px가 되면서 `role.probe.flash_regi…`가 줄임표로 잘린다. 값 칸은 오른쪽에 600px 넘게 비어 있다. 다른 키는 모두 보인다. | 경미 |
| N4 | 트리가 있는 모든 장면의 네 그림(Project, Folders, Outline) | 펼침표 | `.row .chev`, `.lsec`의 꺾쇠는 흐린 색(muted-k: 어두운 테마 #787d89 근처, 밝은 테마 #939394 근처)이고 잉크가 4×6px다. | 꺾쇠가 본문 글색이다(어두운 테마 #d0d4d9, 밝은 테마 #37383b. 파일 이름과 거의 같은 밝기)이고 잉크가 6×8px다. 그래서 트리의 왼쪽 열이 견본보다 굵고 밝게 보인다. | 경미 |
| N5 | 트리가 있는 모든 장면, uc09-bench(장치 행), 네 그림 | 행 아이콘의 크기 | `.row .ico`는 ui × 0.85(11.9px)다. 잉크는 파일 8×10, 플라스크 8, 목록 10, 장치 10px. | 아이콘 상자가 ui × 1.0(14px, `crates/hbs_ui/src/metrics.rs` 138-140 `icon_size`)이다. 잉크는 파일 12×13, 플라스크 12, 목록 12, 장치 칩 14px이다. | 경미 |
| N6 | uc03-project, uc04-source 등 구역 머리(네 그림) | 구역 제목과 (i) 사이 | `.lsec` gap 6px. `TEST SCRIPTS` 끝에서 (i)까지 9px. | 5px이다(`SCRIPTS` 끝 x 105 → (i) x 110). | 경미 |
| N7 | uc04-problems(네 그림) | 풀리지 않은 줄의 원문 상자(Command 패널) | 견본 `.codebox`는 왼쪽 정렬(안쪽 여백 8·10px)이고, 구역 사이는 10px다. | `main.boost voltage=12V limit=2A`가 상자 가운데에 놓인다(상자 x 1117~1391, 글 x 1140~1372). 상자 아래(y 121)에 Arguments 상자(y 122)가 틈 없이 붙는다. | 경미 |
| N8 | uc09-bench, uc04-source 등(네 그림) | 패널 몸의 안쪽 여백 | 벤치 패널 `padding:10px 12px`(Bench 구역 상자 x 12~256), 키 칸 84px. Command 패널 `.help` `padding:12px 14px`(설명 글 x 14). | 벤치 패널의 Bench 구역 상자가 x 7~262이고 키 칸이 78px(`crates/hbs_view_bench/src/lib.rs` 879-893)라 값이 키에서 87px 뒤다(견본 94px). Command 패널의 글과 상자가 패널 왼쪽 8px, 오른쪽 7px에서 시작하고 끝난다. | 경미 |
| N9 | uc05-steps +4(en-dark) | 오른쪽 Details 열의 값 줄바꿈 | (+4 견본 없음) | 열이 좁아 키 칸 `Plan` 뒤의 값이 낱말마다 줄을 바꾼다(`Plan ·`/`Relative ·`/`Anchor`/`Action`/`command`/`· Length 3`/`s (from`/…, 10줄). 수 `3`과 단위 `s`가 다른 줄로 갈린다(J36의 「수와 단위를 끊지 않는다」). 기본 크기 네 그림은 줄이 잘리지 않고 간격도 있다. C 영역과 겹친다. | 경미 |
| N10 | uc01-welcome(네 그림) | 처음 켠 화면의 빈 상태 글 | (견본 없음) | 왼쪽 `No folder open`은 아이콘 없는 흐린 글(밝기 169, y 71~82)이고 오른쪽 `No selection`은 (i) 아이콘을 단 보통 글(밝기 214, y 67~78)이다. 같은 역할(패널의 빈 상태 문장)인데 색, 아이콘, 높이가 다르다. | 경미 |

## 소유자의 세 지적
- **① 처음 켤 때 왼쪽에 벤치 단추가 늘어놓인 것: 고쳐짐(작은 것이 남음).**
  - 처음 켠 화면(uc01-welcome 네 그림)의 왼쪽 도크는 Project다. 벤치 단추는 없다. `No folder open`이 패널 안쪽 8px에서 시작한다(B3-N2 고쳐짐). 오른쪽 빈 상태 글과 꼴이 다른 것은 N10이다.
  - uc03-project는 견본 m-source의 왼쪽 도크와 짜임이 같다: 구역 띠 셋, 오른쪽 개수, 파일·플라스크·그룹·칩 아이콘, 메모, `Selected`.
  - uc09-bench의 벤치 패널은 견본 짜임 그대로다: Bench 구역((i), Bench file, State `(i) Disconnected`, Ledger 한 줄), [Discover][Connect][Arm…], 패널 폭 [Make safe] 단추(방패, 오른쪽 흐린 키), 흐린 작은 이유 한 줄, 구분선, 목록 머리 `Devices in bench file (i)`(J46), 장치 행 `psu1  → main (supply)` 다섯(파란 칩 아이콘). 나머지 동작은 머리 …와 Bench 메뉴에 있다(`crates/hbstudio/src/assembly_menu.rs` 297-353).
  - 남은 것: 패널 바깥 여백과 키 칸(N8), 목록의 안쪽 들임(B23), 아이콘 크기(N5). 모두 화소 몇 개다.
- **② 같은 역할의 글이 같은 크기인가: 내 영역에서는 같다. 권한 카드 제목 하나가 한 단계 작다.**
  - 대문자 높이 9px(본문): 트리 행, Outline 행, 벤치 장치 이름, Bench 키, Command 키, DUT 폼 키, 대화 말(말 한 줄 폭 250px로 견본과 같다).
  - 대문자 높이 8px(보조): 목록 머리 `Devices in bench file`, 대화 캡션 `You`, 권한 카드의 정보 줄, 안전 단추의 이유 줄, 트리 메모·개수, `line 25`.
  - 남은 것: 권한 카드 제목이 보조 크기의 굵은 글이다. 견본은 본문 크기의 굵은 글이다(B47).
- **③ Ctrl+= / Ctrl+- 확대·축소: 좌우 도크는 함께 커지고 작아진다. 잘림이나 겹침은 없고, 기본 크기의 결함이 그대로 따라간다.**
  - uc09-bench −2/0/+4에서 머리, 구역, 단추, 안전 단추, 목록 머리, 장치 행, 아이콘이 같은 배수로 바뀐다(장치 이름 x 43/50/62).
  - uc04-source ±(영어·한국어)의 Project 트리와 Command 패널도 함께 바뀐다. Arguments 목록이 모든 크기에서 다 보인다(B3-N1).
  - +4 열두 장의 좌우 도크(Project, Command, Conversation)에도 넘침과 겹침이 없다.
  - 코드에서 내 영역의 남은 px 값(Bench 키 칸 78, Command 키 칸 84, DUT 키 칸 130, 대화 카드의 10·19·24)은 모두 `scaled_px`나 `section_row_with_label_width` 안에서 UI 크기에 비례한다(`crates/hbs_ui/src/surface.rs` 365-392).
  - 모든 크기에 남은 것: 권한 카드 테두리(N1, uc11-conversation +4에서도 같다), Arguments 머리 오른쪽 여백(N2). +4에서만: 오른쪽 Details 열의 낱말마다 줄바꿈(N9).

## 정직성·어휘
- J46: 장치 행의 타입이 역할에 붙는다(`→ main (supply)`). 장치의 타입처럼 읽히지 않는다. 연결된 역할이 없거나 타입을 모르는 장치는 이 장면에 없어 보지 못했다.
- J49: 이유 글은 소문자로 시작한다: `Make safe · Unavailable (disconnected)`, `Unavailable (unsupported file type)`. 홀로 선 상태 문장은 대문자다: `No selection`, `No folder open`, `Not a command line`, `Disconnected`.
- J50: `line 25`, `line 17`, Outline `step, line 21`, 한국어 `25줄`, `단계, 21줄`이다. 대문자 `Line`은 내 영역에서 보지 못했다.
- J51: Command의 종류 칩 `keyword`/`키워드`는 테두리(#464b57)만 있고 안은 패널 바탕(#2f343e, 밝은 테마 #ebebec)이다. 견본과 같다.
- J45: 그림에서는 맞다. 코드의 인자 폼 쪽이 아직 오류 아이콘이다(B3-N6).
- **확인 필요(경미).** 같은 상태 낱말 `Unavailable`/`쓸 수 없음`이 벤치 안전 단추의 이유 줄에서는 (i) 아이콘(정보), DUT 파일을 연 Command 패널에서는 경고 세모다. `ux.md` 3절에 이 낱말의 아이콘이 따로 없어 위반으로 세지는 않았다.
- 권한 카드의 `Edit tests/boot.hbt`, [Allow once][Deny]는 한국어 화면에서도 영어다. 에이전트가 보낸 원문이다(report 「정직성·어휘 판정」 A3). 차이로 세지 않았다.

## 확인하지 못한 것
- 툴팁의 실제 글: 장치 행(타입의 출처 프로필·역할·드라이버), 목록 머리 (i), Bench (i), Ledger, DUT 폼의 잘린 키(N3), Command의 `Boot banner and curr…`.
- 펼친 DUT 프로필(B12)과 Command의 인자 폼 쪽(B3-N6)은 장면이 없어 코드로만 봤다.
- 연결된 역할이 없거나 타입을 모르는 장치 행(J46의 둘째·셋째 경우)은 장면이 없다.
- 무장한 상태(유휴 카운트다운, [Keep armed], 무인 허가 줄), Bench·Project 머리 …를 펼친 모양, 대화 첨부 칩.
- 키보드로 포커스를 옮겼을 때의 테(J27).
- +4 열 장은 좌우 도크만 봤다. 가운데와 아래는 다른 영역의 몫이다.
