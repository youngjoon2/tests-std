# 다시 대조 B
- 본 그림: 9개 × 4(uc03-project, uc03-folders, uc03-outline, uc04-source, uc09-bench, uc09-setup, uc09-dut-form, uc11-conversation, uc11-review)에 더해, 좌우 패널만 본 장면 7개(uc01-welcome은 × 4, uc04-problems는 오른쪽 × 4, uc02-menu, uc02-menu-view, uc05-steps, uc08-results, uc12-packs는 en-dark). 확대·축소 8장 가운데 uc09-bench 넷과 uc04-source 넷(en-dark +4·−2, ko-dark +4·−2)을 봤다. 견본: full-m-source, -source-light, -welcome, -folders, -outline, -bench, -conversation, -review, -steps, -problems, -results, -packs. 견본 원본 `ui-mock.html`의 CSS(.phead, .lsec, .row/.row .cnt/.row .note, .sect-h/.sect-r, benchPanel, treeKinds, treeFolders, outline)와 대조했다.
- 길이와 색은 그림의 픽셀 표본에서 읽었다(1400×860 그림 기준 px). 코드는 `D:\hbstudio-wt\g1`(46e83e37)의 경로다.

## 앞 표의 줄마다
| 줄 | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| B1 | 고쳐짐 | 제목이 패널 왼쪽 10~11px에서 시작하고 부제와 7~8px 떨어진다(견본 10px, 8px). 한국어 `프로젝트 bench-demo`, `벤치 desk3`, `명령 expect`도 띄어 보인다. | uc03-project, uc09-bench, uc04-source, uc11-conversation 네 그림 |
| B4 | 고쳐짐 | 구역 사이 6px 틈, 띠 높이 26px(견본 25.9), (i)가 제목보다 흐리다(제목 #a9afbc, (i) #9196a3). | uc03-project 4 |
| B6 | 고쳐짐 | 파일 행의 개수가 오른쪽 끝(x 256~260, 견본 x 255~260)의 흐린 작은 글이다. | uc03-project 4, uc04-source 4 |
| B10 | 고쳐짐 | Project 트리의 고른 행 테가 x 1~268이다(패널 0~269, 견본도 패널 끝까지). 펼침표 x 11, 파일 이름 끝 x 120으로 견본과 같다. Outline의 남은 안쪽 여백은 B15에 적는다. | uc03-project, uc04-source |
| B11 | 고쳐짐 | 앞에서 고른 행이 없던 장면 모두 캐럿을 따라 고른다: uc04-problems `Unknown verb`, uc05-steps와 uc11-conversation·uc11-review `Boot banner and current`, uc08-results(Ln 1) `tests/boot.hbt`, uc09-dut-form `ecu_a.dut.toml`. | 위 장면들 |
| B12 | 일부 | (장면 없음, 코드로만 봤다) `Roles`와 `Simulation model`에서 아이콘이 빠지고 구역 머리 꼴(대문자 머리, 띠 바탕, 1.85rem 높이)로 그린다(`crates/hbs_view_explorer/src/source.rs` 167-168, `crates/hbs_ui/src/tree.rs` 900-974). 남은 것: 견본의 설명 구절(`Roles · names the tests use for devices`, `Simulation model · how the simulated board answers`)이 없다. 머리 글이 `Roles` 한 낱말이고 툴팁도 같은 낱말이다. 견본은 띠가 아닌 흐린 작은 대문자 한 줄(`lhint subhdr`)이다. | `crates/hbs_view_explorer/src/rows.rs` 355, 366 |
| B13 | 고쳐짐 | Commands는 `Tests use call to run these groups…`, DUT는 `…the role names tests use, their device types and limits, and the simulation model.`이다(코드). | rows.rs 64-75 |
| B14 | 고쳐짐 | 뿌리 행(폴더 아이콘)과 테스트 플라스크가 있다. 남은 들여쓰기는 B2-N1에 적는다. | uc03-folders 4 |
| B15 | 일부 | 목록 아이콘이 보라, 테스트가 초록 플라스크다(견본대로). 남은 것: 이름과 줄 메모 사이가 5px다(`setup` 끝 x 79 → `line 7` x 85. 견본 12px, `.row .note` margin 6 + gap 5). 목록 전체가 왼쪽·위·오른쪽 8px 안쪽에 있어 고른 행 테가 x 8~261이고 첫 행이 머리 아래 8px에서 시작한다(견본은 머리 바로 아래, 패널 끝까지). | uc03-outline 4 |
| B18 | 고쳐짐 | Bench 구역 머리 오른쪽에 (i)가 있다. | uc09-bench 4 |
| B20 | 고쳐짐 | 패널 폭(x 7~262)의 단추 하나에 방패, 왼쪽 `Make safe`, 오른쪽 흐린 `Ctrl+Shift+F12`가 든다. 아래 이유 줄은 보조 크기(대문자 높이 8px)의 흐린 글이다. | uc09-bench 4 |
| B21 | 고쳐짐 | `Ledger · (i) Last read: 0 channels`, ko `통전 기록부 · 마지막 조회 0채널`이 한 줄이다. | uc09-bench 4 |
| B23 | 일부 | 칩 아이콘, `psu1 supply → main` 꼴, `Declared` 없음, 드라이버와 배선은 툴팁(J33대로). 남은 것: 장치 아이콘이 흰 회색이다(#d9dde2. 견본은 파랑 c-role #6fa7df 근처). 목록이 패널 안쪽 8px에서 시작해 장치 이름이 x 50이다(견본 상대 x 43). | uc09-bench 4 |
| B30 | 고쳐짐 | 한 줄이다: 왼쪽 `duts › ecu_a.dut.toml`, 오른쪽 [Open file][Undo][Redo][Save]와 [Source\|Settings fields]. | uc09-dut-form 4 |
| B31 | 일부 | 키 크기는 Bench·Command·Run의 키와 같다(어센더 9px). 남은 것: 키가 보통 글색이다(#d1e0d0. Bench 키 #a5a9aa, 견본 `.sect-r > .k2`는 흐린 색). 코드도 키에 색을 주지 않는다(`crates/hbs_view_dut/src/lib.rs` 108-112). 키 칸이 12rem(168px)이다(견본 130px). | uc09-dut-form 4 |
| B34 | 고쳐짐 | 칩 글 `keyword`가 작은 소문자, `line 25`가 흐린 보조 글, 제목 줄 아래 구분선이 있다. | uc04-source 4 |
| B35 | 고쳐짐 | 도움말이 패널 폭에서 줄을 바꿔 끝까지 보인다(`…it must be / true at least once.`). | uc04-source 4, uc03-project, uc05-steps |
| B37 | 고쳐짐 | Arguments 머리 오른쪽에 흐린 `on this line`/`이 줄의 인자`가 있다. | uc04-source 4 |
| B39 | 고쳐짐 | [Open argument form]이 구역 바로 아래의 글 폭 단추다. 다만 틈 없이 붙는다(N1). | uc04-source 4 |
| B40 | 일부 | 한 테두리가 머리와 인자 행을 함께 감싼다. 남은 것: 상자가 설명 글보다 11px 안쪽(x 1128, 글 x 1117)에서 시작하고 오른쪽에 스크롤 막대 칸이 따로 있다(견본은 상자의 왼쪽·오른쪽이 설명 글과 같은 선). 아래 테두리는 잘려 보이지 않는다(N1). | uc04-source 4, uc03-project 4 |
| B44 | 고쳐짐 | `[Claude ⌄]`(앞 아이콘 없음, 뒤 꺾쇠), [+], […]다. | uc11-conversation 4, uc11-review 4 |
| B45 | 고쳐짐 | (장면 없음, 코드로만 봤다) 대화 위 가로 한 줄(`overflow_x_scroll`)에 테두리 칩이 하나씩 놓인다(`crates/hbs_view_conversation/src/lib.rs` 1151-1208). | 코드 |
| B46 | 고쳐짐 | 캡션이 `You`/`나`와 `Claude`이고 작은 흐린 굵은 글(대문자 높이 8px)이다. | uc11-conversation 4 |
| B47 | 일부 | 카드 테두리, 한 줄 단추 [Allow once](채움)[Deny], 요청 제목이 한 번만 나온다. 남은 것: 카드가 패널 왼쪽 끝(x 1110)부터 오른쪽 끝(x 1399)까지 바깥 여백 없이 닿는다(견본은 패널 안쪽 10px). 제목 `Permission`이 카드 밖의 캡션이고, 카드 첫 줄 `Edit tests/boot.hbt`가 굵지 않은 흐린 작은 글이다(견본은 카드 안 굵은 `Permission request · write file`). `Kind · edit`, `Target · tests/boot.hbt`, `Tool call · boot-edit`이 행 높이(28px)마다 한 줄씩이라 카드가 길다(견본은 흐린 경로 한 줄). | uc11-conversation 4, uc11-review 4 |
| B49 | 일부 | 흐린 작은 한 줄 `1 change · open in Review`/`변경 1개 · 검토에서 열기`가 됐다. 남은 것: 줄이 패널 가운데 정렬이다(x 1192~1318. 단추로 그린다, lib.rs 1398-). 견본은 입력 칸과 같은 왼쪽 선(x 10)의 글이다. | uc11-conversation 4, uc11-review 4 |
| B50 | 고쳐짐 | 입력 칸이 x 1117~1392이고 [Stop]이 입력 칸 아래 오른쪽에 있다. | uc11 4 |
| B2-N1 | 일부 | 뿌리는 펼침표와 폴더 아이콘이 있는 트리 행이고 자식부터는 견본과 같은 자리다(benches 이름 x 57, boot.hbt x 71, 테스트 x 85, 견본 상대 57, 71, 85). 남은 것: 뿌리만 5px 왼쪽이다(펼침표 x 6, 이름 x 38. 견본 11, 43. Tests 보기의 깊이 0 행도 펼침표 x 11). 그래서 뿌리에서 자식까지가 19px이다(다른 단계와 견본은 14px). | uc03-folders 4 |
| B2-N2 | 고쳐짐 | `⚠ Unavailable (unsupported file type)` 한 줄이고 칩 바탕이 없다. ko `쓸 수 없음(이 파일 종류에는 없음)`. | uc09-dut-form 4 |
| B2-N3 | 고쳐짐 | 입력 칸, `Usage · Unknown`, 변경 요약이 패널 여백 안이고 보조 단계 흐린 글이다. 가운데 정렬은 B49에 적는다. | uc11 4 |
| B2-N4 | 고쳐짐 | [Stop]이 입력 칸 아래 오른쪽, [Send]의 자리다. | uc11 4 |
| B2-N5 | 고쳐짐 | 단계 목록 글이 왼쪽 정렬이고 첫 칸 위의 떠 있는 선이 없다. | uc09-setup 4 |
| B2-N6 | 고쳐짐 | (코드) 첨부 칩에 `rounded`가 없다(`crates/hbs_view_conversation/src/` 전체에 없음). | 코드 |
| B2-N7 | 고쳐짐 | 장치 행이 `psu1 supply → main`이고 `Declared`/`선언됨`이 없다. 타입의 출처는 「정직성·어휘」에 적는다. | uc09-bench 4 |

## 새 차이
| 번호 | 장면 | 무엇 | 견본 | 앱 | 심각도(주요·경미) |
|---|---|---|---|---|---|
| N1 | Command 패널이 보이는 모든 장면(uc03-project, uc03-outline, uc03-folders, uc04-source, uc04-problems, uc05-steps, uc02-menu-view, uc09-bench, uc12-packs)의 네 그림, 확대·축소 장면 모두 | Arguments 목록의 높이 | 머리와 모든 행, 아래 테두리가 보이고 그 아래 8px 띄어 [Open argument form]이 온다. 값이 다 보인다(`$dut.var.boot_banner`). | 목록 칸 높이가 `행 높이 × 행 수`로 고정돼(`crates/hbs_view_command/src/view.rs` 889-897) 실제 행(28px)보다 작다. 마지막 행의 아래 4~5px과 아래 테두리가 잘리고(uc04-source: Value 행 y 225~250, 칸 끝 y 247), 세 행뿐인데 오른쪽에 스크롤 막대(x 1388~1390)가 생기며, [Open argument form]이 y 251에서 틈 없이 붙는다. 값이 `$dut.var.boot_…`, `Boot banner an…`, `limit=…`로 잘린다(상자 안쪽 들임과 스크롤 막대 칸이 폭을 먹는다). +4와 −2에서도 같다. | 주요 |
| N2 | uc01-welcome(네 그림), uc03-folders(네 그림) | 패널 안쪽 여백이 없는 글과 칸 | 패널 안 글은 안쪽 여백(8~10px)을 둔다. | 처음 켠 화면의 Project에서 `No folder open`/`열린 폴더 없음`이 x 1부터 시작해 패널 왼쪽 끝에 닿는다(오른쪽 Command의 `No selection`은 8px 들어감). Folders 보기의 `Filter by tag` 칸 테두리가 패널 양 끝(x 0, 269)과 머리 아래 선에 바로 붙는다. B10에서 트리 바깥 여백을 걷으며 함께 없어진 것으로 보인다(추측). | 경미 |
| N3 | uc03-project·uc04-source(네 그림)의 Commands 행, uc09-bench(네 그림)의 장치 행 | 이름과 메모 사이 | `.row .note` margin 6 + gap 5 ≈ 12px(`power_up` 끝 → `commands/power.hbt` 13px, `psu1` → `supply → main` 13px). | 4~5px이다(`power_up` x 96 → 메모 x 101, `psu1` x 75 → x 80). 트리 행의 이름과 메모 사이가 `metrics.space()` 하나다(`crates/hbs_ui/src/tree.rs` 908). B15의 Outline과 같은 원인이다. | 경미 |
| N4 | uc09-bench(네 그림, 확대·축소 포함) | 장치 목록 위의 `(i) Devices in bench file`/`벤치 파일의 장치` 줄 | 견본에는 이 줄이 없다. J33은 「구역 머리에 한 번, 보조 단계의 흐린 글과 (i) 툴팁」이다. | 장치 행과 같은 본문 크기(대문자 높이 9px), 보통 글색(#d5dbde)의 트리 행이고 (i)가 글 앞에 있다(`crates/hbs_view_bench/src/rows.rs` 200-215). 장치 이름보다 눈에 띄어 또 하나의 머리처럼 보인다. | 경미 |
| N5 | uc03-project, uc04-source(네 그림) | Project 머리 아래의 선 | 머리의 아래 선 하나 뒤에 첫 구역 띠가 바로 온다(`.lsec:not(:first-child)`만 윗선). | 머리 아래 선(y 57), 1px 틈, 첫 띠의 윗선(y 59)이 겹쳐 두 줄로 보인다. | 경미 |
| N6 | uc04-problems(네 그림) | Command 패널의 `Unresolved`/`풀리지 않음` 아이콘 | (같은 상태의 견본 없음) | Command 패널은 경고 세모(⚠)로 그리고, 같은 화면의 편집기 도구 줄·상태 표시줄·Problems는 같은 낱말을 물음표 원으로 그린다. 같은 상태 낱말이 패널마다 다른 아이콘이다(J32의 「풀리지 않음은 자기 아이콘」과 어긋남). | 경미 |

## 소유자의 세 지적
- **① 처음 켤 때 왼쪽에 벤치 단추가 늘어놓인 것: 고쳐짐(작은 것이 남음).**
  - 처음 켠 화면(uc01-welcome 네 그림)의 왼쪽은 Project다. 벤치 단추는 보이지 않는다. 다만 `No folder open`이 패널 왼쪽 끝에 붙어 있다(N2).
  - uc09-bench의 Bench 패널은 견본의 짜임 그대로다: Bench 구역((i), Bench file, State `(i) Disconnected`, Ledger 한 줄), [Discover][Connect][Arm…], 패널 폭 [Make safe] 단추(방패, 오른쪽 흐린 키), 그 아래 흐린 작은 이유 한 줄, 구분선, 장치 행 `psu1 supply → main` 다섯. 나머지 동작은 머리 …와 Bench 메뉴에 있다. 구역의 행 높이(31px)와 머리(26px), 단추 높이(24px)가 견본과 같다.
  - 남은 것: 장치 목록 위의 본문 크기 `Devices in bench file` 줄(N4), 장치 아이콘 색(B23), 이름과 메모 사이(N3), 패널 바깥 여백 8px(견본 12px. 경미).
- **② 같은 역할의 글이 같은 크기인가: 내 영역에서는 같다. 색 하나가 남았다.**
  - 대문자 높이 9px: 트리 행, Outline 행, 벤치 장치 행, Bench 키(`Bench file`), Command 키(`Reading`), Run 키(`Kind`), DUT 폼 키, 대화 말.
  - 대문자 높이 8px(보조): 대화 캡션 `You`, 권한 카드의 줄, `Usage · Unknown`, 변경 요약, 안전 단추의 이유 줄, 트리 메모·개수, `line 25`.
  - 남은 것: DUT 폼의 키만 보통 글색이다(다른 패널의 키는 흐린 색. B31).
- **③ Ctrl+= / Ctrl+- 확대·축소: 좌우 도크는 함께 커지고 작아진다. 잘림 하나가 모든 크기에 남았다.**
  - uc09-bench −2/0/+4에서 머리 높이 24/28/36px(UI × 2), 도크 폭 232/270/348px, 구역의 바깥 여백 6/8/9px, 키 칸, 단추, 안전 단추, 장치 행이 같은 배수로 바뀐다. 같은 크기로 줄여 겹쳐 보면 배치가 같다. 고정 px로 남은 것은 그림에서 찾지 못했다.
  - 코드에서도 앞에 적은 고정 px이 비례로 바뀌었다: 키트 구역 줄(`crates/hbs_ui/src/surface.rs` 353-380의 `scaled_px`), 대화 조작 행 들여쓰기(`scaled_px(24.)`), 무장 대화상자 트리(`scaled_px(250.)`, `rem_pixels(20.)`).
  - uc04-source +4·−2(영어·한국어)의 Project 트리와 Command 패널도 글, 행, 아이콘이 함께 바뀌고 넘침이 없다.
  - 남은 것: Command 패널 Arguments 목록의 마지막 행 잘림, 스크롤 막대, 단추 붙음(N1)이 −2, 0, +4 모두에서 보인다.

## 정직성·어휘
- 앞 표의 N7은 풀렸다. 벤치 장치 행에 `Declared`/`선언됨`이 없다.
- 내 영역에서 본 상태 글은 고정 어휘와 맞는다: `Disconnected`/`연결 안 됨`, `Make safe · Unavailable (disconnected)`/`안전 상태로 · 쓸 수 없음(연결 안 됨)`, `Unavailable (unsupported file type)`/`쓸 수 없음(이 파일 종류에는 없음)`, `Unresolved`/`풀리지 않음`, `Not a command line`/`명령 줄 아님`, `No selection`, `Usage · Unknown`/`사용량 · 알 수 없음`, `Selected`/`고름`. 영어 이유 글은 소문자로 시작한다(J34).
- **확인 필요(경미).** 장치 행의 타입(`supply`)은 벤치 파일의 장치가 아니라 고른 DUT 프로필에서 그 장치에 배선된 역할의 선언 타입이다(`crates/hbs_view_bench/src/rows.rs` 255-258, 270). 벤치 파일의 장치에는 드라이버만 있고 타입이 없다(`crates/hbs_bench/src/bench.rs` 26-40). 그래서 `psu1 supply → main`은 「psu1이 supply다」로 읽히지만 실제로는 「역할 main의 타입이 supply다」다. 드라이버가 그 타입을 내는지는 이 행이 확인하지 않는다. 프로필이 없으면 `Unknown type`으로 보여 0이나 통과로 채우지는 않는다. 정직성 1(선언한 대로만 안다)에 맞는지 주도 세션의 판단이 필요하다.
- N6: 같은 상태 낱말 `Unresolved`가 Command 패널에서만 경고 아이콘이다.

## 확인하지 못한 것
- 툴팁의 실제 글과 자리: 구역 (i), Bench (i), Ledger의 전체 값, 장치 행의 드라이버·배선 툴팁, 꺼진 Arm…의 이유, 첨부 칩.
- 펼친 DUT 프로필(B12), 첨부 칩(B45, B2-N6), 팩 명령의 Command 패널은 장면이 없어 코드로만 봤다.
- 무장한 상태(유휴 카운트다운, [Keep armed], 무인 허가 줄)와 Bench·Project 머리 …를 펼친 모양.
- 키보드로 포커스를 옮겼을 때의 테(J27).
- uc02-menu, uc02-menu-view, uc05-steps, uc08-results, uc12-packs는 en-dark만 봤다(다른 장면과 같은 패널이다).
- 한국어 도움말이 낱말 가운데서 줄을 바꾼다(`참`/`이어야`, uc04-source ko). 견본(브라우저)도 한글을 음절에서 끊을 수 있어 차이로 세지 않았다.
