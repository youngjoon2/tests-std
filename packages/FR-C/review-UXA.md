# FR-UXA 검토
- tree: 39564011ee8202f2904c0059cf4ccd29016b61b4 | lens: UXA | reviewer: claude

## 수행한 검증
- **문서.** 끝까지 또는 해당 절을 읽었다.
  - `AGENTS.md`, FR `brief.md`
  - `docs/design/README.md`, 1장, 10장, 16장(4.4 표와 S4~S7 줄)
  - `docs/spec/requirements.md`(1장, EDT·UI·ACC-3.x·ACC-7.5·7.6)
  - `docs/spec/ux.md`(1, 2.1.1~2.1.3, 2.2, 3, 4.x, 5, 5.1, 6, 7.1, 11절)
  - `docs/spec/zed-reference.md`(팔레트, 프로젝트 패널, outline, 세션 복원 절)
  - 계약: `hbs_ui.md`(트리, 스크롤바), `hbs_shell.md`, `hbs_view_*.md`, `hbstudio.md` 해당 절
  - 설명서 `docs/manual/README.md`의 흐름 1~3 장 전부, 팔레트, 설정 창, 단축키, 상태 낱말, 문제 해결, 지금 판의 한계
- **코드.** 렌즈의 13개 크레이트를 읽었다. 영역을 넷으로 나눠 같은 렌즈의 하위 검토 넷으로 병렬로 읽었다.
  1. 처음 실행과 셸
  2. 원문 편집기
  3. 단계, 다이어그램, 명령 패널, 팔레트, 구조 편집
  4. 탐색, 개요, 문제, DUT, 벤치 설정 항목, CSV

  주요 지적은 모두 내가 코드에서 다시 확인했다: 1~15번, 16·17·22·23·24번. 나머지는 하위 검토가 파일:줄로 보고한 것이다.
- **보조 조사.** 키트의 트리, 목록, 라벨 줄임(`hbs_ui` tree.rs, list.rs, tooltip.rs, label_text.rs)과 gpui 고정 커밋의 `flex_1` 정의를 읽었다. 렌즈 크레이트 전체에서 한국어 전용 글을 찾는 스크립트를 돌렸다. 찾은 상수는 모두 `label(영어, 한국어)` 짝으로 쓰였다. 유휴 타이머와 시계 호출도 찾았다. 결과는 0건이다.
- **하지 않은 것.** cargo, gate, GUI 실행, 화면 읽기, 입력 합성은 하지 않았다. 파일은 아무것도 고치지 않았다.

## 지적

FR-UXA-1 [주요] [결함] 한글을 조합하는 동안 Ctrl+Shift+F12(안전 상태로)와 Ctrl+S가 듣지 않는다
   위치:
   - crates/hbs_ui/src/input_keymap.rs:51-90: 설치할 때 있던 앱 묶음 전부를 문맥 `HbsTextInput && composing`의 `NoAction`으로 다시 묶는다. 예외가 없다.
   - crates/hbstudio/src/assembly.rs:294-299: 셸 키맵을 먼저 설치하고 그다음에 보호를 설치한다.
   - crates/hbs_shell/src/keymap.rs:80, 105: `MakeSafe`는 문맥 `Shell || HbsSettings`의 보통 묶음이다.
   - 조합 문맥은 crates/hbs_ui/src/editor/element.rs:1221-1225, text_input.rs:848-849, text_area.rs:1084에서 붙는다.
   실패 방식:
   - 원문 편집기, 팔레트 검색 칸, 설정 창의 칸, 구조 편집 대화 상자의 칸에서 한글 조합 중(또는 포커스 넘김 대기 중)에 Ctrl+Shift+F12를 누르면 `MakeSafe`가 디스패치되지 않는다. 더 깊은 문맥의 `NoAction`이 이긴다.
   - Ctrl+S도 같다. 설명서의 "조합 중인 한글은 먼저 확정한 뒤 저장합니다"는 메뉴 「저장」 경로(assembly_tabs.rs:640-656)에만 맞는다.
   - 기대: 어떤 글자 칸도 안전 키를 삼키지 않는다.
   근거: 설계 10장 "안전 상태로" 행, ux.md 2.2("어떤 글자 입력 칸이나 모달도 삼키지 못하는 전용 키"), ux.md 7.1 Ctrl+Shift+F12 행, hbs_shell.md 1939행, 설명서 「상태 표시줄 > 안전 상태로 단추」(예외는 시스템 경로 창뿐)
   확인: 코드를 읽음. 실제 Windows 한국어 IME가 이 키를 앱에 넘기기 전에 조합을 확정하는지는 소유자 확인 필요. 안전 키라서 차단으로 올릴지는 주도 세션이 판단한다.

FR-UXA-2 [주요] [결함] 무장 중에도 DUT 프로필과 벤치 파일을 [원문] 보기에서 고치고 저장할 수 있다
   위치:
   - `safety_editable()`을 보는 곳은 두 설정 항목 보기뿐이다: crates/hbs_view_dut/src/lib.rs:269, crates/hbs_view_bench/src/editor.rs:309.
   - [원문]은 보통 원문 보기다: crates/hbstudio/src/assembly_tabs.rs:358-364.
   - 저장 요청에 무장 검사가 없다: assembly_tabs.rs:621-660(`save_requested`).
   - 편집에도 없다: crates/hbs_workspace/src/documents.rs:298-344(`edit`).
   - 두 보기의 [파일 열기]는 늘 켜져 있다: hbs_view_dut/src/lib.rs:405, hbs_view_bench/src/editor.rs:445.
   실패 방식:
   - 벤치가 `무장됨`이면 설정 항목 보기는 「안전 항목 읽기 전용」이다. 그런데 띠의 [원문]이나 [파일 열기]로 가면 `limit.*.max`를 글로 고칠 수 있고, Ctrl+S가 디스크에 쓴다.
   - 설정 항목 보기가 떠 있는 동안 Ctrl+S를 눌러도 저장된다.
   - 사용자는 설명서를 믿고 보호되고 있다고 여긴다.
   - 기대: 무장 중에는 어느 보기로도 안전 항목을 고치거나 저장하지 못한다.
   근거: 설계 10장 "DUT 프로필 쪽" 행("무장 중에는 안전 항목이 읽기 전용 … 안전 규칙이 이긴다"), 16장 S4-G5, 설명서 「설정 항목 보기」의 주의 상자("무장 중에는 두 파일을 고칠 수 없습니다")
   확인: 코드를 읽음. 저장된 변경이 엔진의 무장 지문을 바로 푸는지는 확인하지 못함.

FR-UXA-3 [주요] [결함] 다른 폴더를 열어도 앞 폴더의 DUT 프로필, 벤치, 대상 선택이 그대로 남는다
   위치:
   - crates/hbstudio/src/assembly.rs:588-598(`open_folder`), crates/hbstudio/src/assembly_finder.rs:126-141(`project_event`): 컨텍스트를 건드리지 않는다.
   - `WorkspaceContext::set`을 부르는 곳은 crates/hbstudio/src/assembly_selection.rs:223, 273과 assembly_welcome.rs:110, 172뿐이다.
   - crates/hbs_workspace/src/context.rs: 프로젝트와 묶이지 않는다.
   - 단추 글은 파일 이름만 보인다: assembly_selection.rs:46-62.
   - 분석은 `context.dut`를 그대로 쓴다: crates/hbs_workspace/src/analysis.rs:889, 1238.
   실패 방식:
   - 폴더 A에서 `board.dut.toml`을 고른 뒤 「폴더 열기」로 폴더 B를 연다. 상태 표시줄은 그대로 「DUT · board.dut.toml」이다.
   - B의 테스트의 「DUT 프로필과 벤치」 층 검사와 실행이 A의 프로필로 돈다.
   - 예제 프로젝트 두 벌처럼 이름이 같으면 사용자는 B의 프로필로 검사하고 실행했다고 믿는다. 벤치와 대상도 같다.
   - 기대: 폴더가 바뀌면 열린 프로젝트 밖의 선택을 풀거나, 다른 폴더의 것임을 보인다.
   근거: DUT-6, 설계 2장, hbstudio.md 694행(DUT 찾기는 "열린 프로젝트의" `*.dut.toml`), brief "화면과 실제 상태가 다름"
   확인: 코드를 읽음

FR-UXA-4 [주요] [결함] 처음 자리로 연 문서와 탭 바꾸기가 공유 선택을 정하지 않는다. 그래서 개요와 명령 패널이 화면의 문서를 따르지 않는다
   위치:
   - crates/hbs_view_source/src/view.rs:287-290: `reported`가 첫 줄로 시작한다.
   - view.rs:810-835(`report_caret`): 캐럿이 다른 줄로 갈 때만 `Navigator::select`를 부른다.
   - crates/hbstudio/src/assembly_tabs.rs:605-616: `TabEvent::Activated`가 선택을 알리지 않는다.
   - 따르는 쪽: crates/hbs_view_source/src/outline.rs:504-527, crates/hbs_view_command/src/view.rs:522-544.
   - 예제는 `NavTarget::Start`로 연다: assembly_welcome.rs:112.
   실패 방식:
   - 환영 탭에서 예제를 열면 `welcome.hbt`에 포커스가 있는데도 개요는 「열린 문서 없음」, 명령 패널은 `선택 없음`이다. 캐럿을 다른 줄로 옮겨야 바뀐다.
   - 탭 A와 B를 연 뒤 Ctrl+PageUp이나 탭 누르기로 A로 가도 개요와 명령 패널은 B를 보인다. 그 상태에서 명령 패널의 [적용]은 화면에 없는 B를 고친다.
   - 기대: 보이는 문서의 개요와, 그 문서의 줄을 다루는 명령 패널.
   근거: ux.md 4.8([요구] "문서가 없으면 `열린 문서 없음`"), 설명서 「개요」("지금 문서의 … 구조", 「열린 문서 없음」은 문서가 아니거나 닫혔을 때)와 「명령 패널」, zed-reference §14.2
   확인: 코드를 읽음

FR-UXA-5 [주요] [결함] 단계 보기가 편집 한 번 뒤에 고른 줄을 잃는다. 세 보기의 함께 강조가 깨지고, 다음 조작이 고른 줄 없이 돈다
   위치:
   - crates/hbs_view_steps/src/view.rs:755-761: 공유 선택의 판이 문서 판과 다르면 강조하지 않는다.
   - view.rs:383: 새 분석마다 `highlighted = None`이다.
   - 이동과 구조 편집 단추가 `selected_card()`를 쓴다: view.rs:904, 912-933.
   - crates/hbs_workspace/src/navigator.rs:30-32: "글이 더 새로운 쪽은 `line`만 쓴다"고 정해 두었다.
   - crates/hbstudio/src/assembly_author.rs:15
   실패 방식:
   - 카드를 고르고 [위로 옮기기]를 누르면, 새 분석이 온 뒤 강조가 사라진다. 두 번째 누르기는 아무 일도 하지 않는다.
   - 원문에서 같은 줄을 고친 뒤 [단계]로 바꾸면 그 줄이 강조되지 않는다. 다이어그램과 명령 패널은 같은 상태에서 그 줄을 강조한다.
   - 명령 패널로 값을 적용한 뒤 「시나리오: 구조 편집」을 열면 고른 줄이 없어서, 「파일에 추가」 말고는 모두 「선택한 줄 없음」으로 꺼진다.
   - 기대: 편집 뒤에도 같은 `LineId`가 세 보기에서 함께 강조된다.
   근거: EDT-10, ux.md 6절, UI-15, 설명서 「세 보기는 고른 줄을 함께 씁니다」. 계약의 문제: hbs_view_steps.md 4절("문서와 판을 확인하고")이 navigator의 규칙과 어긋난다.
   확인: 코드를 읽음

FR-UXA-6 [주요] [결함] 구조 편집 대화 상자의 목록 화면에서 Tab과 Shift+Tab이 먹혀 [다음], [이전], [취소]에 키보드로 갈 수 없다
   위치:
   - crates/hbs_ui/src/picker.rs:455-470: capture 단계에서 `tab`을 막고 전파를 끊는다. Shift 검사보다 먼저다.
   - crates/hbs_view_command/src/author.rs:203-234: 할 일, 선언, 목록 값 칸이 모두 이 Picker다.
   - author.rs:591-650: 대화 상자 쪽에는 Escape 처리만 있다.
   실패 방식:
   - 「할 일 고르기」, 「선언 고르기」, 목록으로 된 값 칸(연산자, 타입, 열거)에서 Tab을 눌러도 포커스가 그대로다.
   - 키보드만 쓰면 [이전]을 누를 길이 없다. 선언을 잘못 고르면 Escape로 닫고 처음부터 해야 한다.
   - 기대: 설명서의 Tab 차례 "목록이나 글 칸 → [적용] 또는 [다음] → [이전] → [취소]"와 "[이전]에는 따로 키가 없으니 Tab으로 가서 누르세요".
   근거: UI-15("키보드만으로도 된다"), ux.md 5.1, 설명서 「되돌리기와 키보드」
   확인: 코드를 읽음

FR-UXA-7 [주요] [결함] 목록 칸에 돌아오면 앞서 고른 값 대신 첫 항목이 강조되고, 오류 복귀는 첫 칸으로 간다
   위치:
   - crates/hbs_view_command/src/author.rs:430-439: 미리 보기 준비가 거부되면 `field_index = 0`이다.
   - author.rs:486-500: [이전]
   - crates/hbs_ui/src/picker.rs:354: 활성 항목은 늘 쓸 수 있는 첫 항목이다.
   - author.rs:268-272, 325-327: 고르면 값을 덮고 오류 글을 지운다.
   실패 방식:
   - `expect main.voltage`에서 `>=`를 고르고 값을 친 뒤 [이전]으로 연산자 칸에 돌아오면 `<`가 강조되어 있다. Enter를 누르면 연산자가 바뀐다.
   - 넣은 줄에 새 오류가 생겨 돌아오면 첫 칸(예: `uses`의 타입 목록)으로 간다. 그 칸에서 Enter를 치면 오류 글이 사라지고 고른 타입이 첫 타입으로 바뀐다.
   - 기대: 앞선 선택에 강조가 있고, 오류는 그 오류를 낸 칸에 보인다.
   근거: 설명서 「값 칸」, 「미리 보기와 적용」("값 칸으로 돌아가 까닭을 보입니다"), ux.md 5.1
   확인: 코드를 읽음

FR-UXA-8 [주요] [결함] 구조 편집 대화 상자를 닫은 뒤(적용이나 취소) 포커스가 연 자리로 돌아가지 않는다
   위치:
   - crates/hbs_view_command/src/author.rs:234: 생성 중에 자기 Picker에 포커스를 준다.
   - crates/hbstudio/src/assembly_author.rs:77-90: `AuthorDialog::new`가 `open_dialog`보다 먼저 돈다.
   - crates/hbs_shell/src/shell_tabs.rs:554: 층이 그때의 `window.focused`를 돌아갈 자리로 기억한다.
   - shell_tabs.rs:565-575
   실패 방식:
   - 원문 편집기, 단계 트리, 팔레트 어디서 열든 층이 기억하는 자리가 대화 상자 자신의 Picker다.
   - 닫힌 뒤 포커스는 그려지지 않는 손잡이에 남는다. 글자를 쳐도 편집기로 가지 않고, 트리의 방향 키도 듣지 않는다.
   - 기대: 층이 뜨기 전 자리로 돌아간다.
   근거: ux.md 2.1.1(층이 닫힐 때의 포커스), hbs_shell.md 46.6, UI-15
   확인: 코드를 읽음. 실제 창의 포커스는 소유자 확인 필요.

FR-UXA-9 [주요] [결함] 명령 패널에서 값을 적용하면 칸 입력이 다시 만들어져 Tab으로 다음 칸에 갈 수 없다
   위치:
   - crates/hbs_view_command/src/interaction.rs:205-214: 적용
   - crates/hbs_view_command/src/view.rs:623-631: 분석 사건이 오면 `request_current`
   - view.rs:263-268, 455-470: `invalidate`가 `mounted.clear()`로 칸 입력 엔티티를 버린다.
   실패 방식:
   - `main.set voltage=5V limit=1A`의 voltage 칸에 `6V`를 치고 Enter를 누른다. 새 분석이 오면 칸이 모두 새로 만들어지고, 포커스는 버려진 칸에 남는다.
   - Tab이 limit 칸에도 [적용]에도 가지 않는다.
   - 기대: "칸 → 그 칸의 [적용] → 다음 칸"으로 이어서 고친다.
   근거: ux.md 5절([요구] "키보드만으로 카드와 칸을 오가며 편집할 수 있다"), 설명서 「명령 패널」
   확인: 코드를 읽음. 포커스가 실제로 머무는 자리는 소유자 확인 필요.

FR-UXA-10 [주요] [결함] 명령 패널의 진단 문장이 영어 화면에서도 한국어다
   위치:
   - crates/hbs_view_command/src/rows.rs:300-308: `finding.diagnostic.message`를 쓰고 `message_in`을 쓰지 않는다.
   - crates/hbs_schema/src/diagnostic.rs:90-96, crates/hbs_script/src/kind.rs:359-371: `message`는 한국어이고 영어는 `translation`에 있다.
   - 언어를 바꿀 때 다시 쓰지 않는 곳: rows.rs:77(`Refused` 상태), author.rs:115-123(대화 상자의 `error`).
   실패 방식:
   - 언어 `en`에서 한계 밖 값을 적용하면 칸 아래 행이 `limit-exceeded · Problem · {한국어 문장}`이다.
   - 언어를 바꾼 뒤에는 거부 이유와 대화 상자 오류가 예전 언어로 남는다.
   - 기대: 메시지 띠처럼 화면 언어의 문장
   근거: UI-14, ACC-7.5(상태 칸이 "화면 크레이트의 한국어 전용 글 0건"이라고 적지만 이 자리가 남았다), 설명서 「다른 언어가 섞여 보이는 곳」(이 자리는 목록에 없다)
   확인: 코드를 읽음

FR-UXA-11 [주요] [부족] 인자 폼이 범위를 DUT 한계로 좁히지 않고, 한계 밖 값을 그대로 쓴다
   위치:
   - crates/hbs_view_command/src/rows.rs:236-262: 선언 범위와 한계를 글로만 보인다.
   - crates/hbs_view_command/src/editing.rs:41-118: 미리 보기에 범위·한계 검사가 없다.
   - docs/interfaces/hbs_view_command.md 4.6("범위·한계 밖이어도 그대로 쓴다", OD-22)
   - 대조: crates/hbs_workspace/src/form/author.rs:905
   실패 방식:
   - DUT 한계 max 5 V인 역할의 `voltage` 칸에 `12V`를 치면 미리보기가 나오고, [적용]이 원문에 12V를 쓴다. 경고는 다음 분석 뒤에야 온다.
   - 같은 일을 구조 편집으로 하면 「값이 DUT 한계를 넘음」으로 막힌다. 치지 않고 쓰는 두 길이 같은 값에 다르게 군다.
   근거: ux.md 5절([요구] "범위는 DUT 프로필의 한계로 좁혀진다"), 설계 10장 "타입 있는 인자 폼" 행, EDT-4, UC-3.3. 계약의 문제: 계약 4.6이 요구와 어긋난다. 설명서는 한계로 밝혀 두었다.
   확인: 코드를 읽음

FR-UXA-12 [주요] [부족] TOML 문법 오류의 위치가 GUI 어디에도 보이지 않는다
   위치:
   - crates/hbs_workspace/src/text_layer.rs:88-105: 해석이 거부되면 `not_toml`에 담고 발견은 비운다. 주석에 "the refusal is no diagnostic"이라고 적혀 있다.
   - analysis.rs:575-581: 레지스트리 층을 `Unavailable(NotToml)`로 둔다.
   - `not_toml`과 `TomlError`를 읽는 뷰가 없다(hbs_view_*와 hbstudio를 grep해서 0건).
   실패 방식:
   - `board.dut.toml`이나 `.bench.toml`에 문법 오류를 넣으면 진단 띠는 「레지스트리: 쓸 수 없음(TOML로 읽지 못함)」뿐이다.
   - 밑줄, 메시지 띠, F8의 목적지, 문제 패널의 발견 행이 없어서 몇 줄 몇 칸인지 알 수 없다.
   - 같은 앱의 설정 창은 `settings.toml`에 「설정 파일 오류: {줄}줄 {칸}칸」을 보인다.
   근거: AGENTS 2절의 2(원문과 함께 보인다), ux.md 4절(진단은 줄 안에), 흐름 2의 DUT 프로필과 벤치 설정
   확인: 코드를 읽음

FR-UXA-13 [주요] [결함] `.csv` 탭은 디스크에서 다시 읽을 길이 없고, 미리 보기가 낡았다고 보이지 않는다
   위치:
   - crates/hbs_workspace/src/documents.rs:275-282: 이미 열린 경로는 기존 문서로 답한다.
   - documents.rs:429-432: `TestCsv` 저장은 디스크 확인 전에 거부되어 "디스크의 파일이 바뀌었습니다" 물음이 뜨지 않는다.
   - crates/hbstudio/src/assembly_tabs.rs:842: reload는 그 물음의 답으로만 부른다.
   - 보기는 메모리를 변환한다: crates/hbs_view_source/src/test_format.rs:123-141.
   - 가져오기는 디스크를 읽는다: crates/hbs_workspace/src/scenario_file.rs:74-98.
   실패 방식:
   - [.hbt] 미리 보기의 거부 줄을 보고 CSV를 다른 편집기에서 고친다. 탭을 다시 열어도 옛 내용과 옛 거부가 `낡음` 없이 그대로다.
   - 반대로 미리 보기가 통과였는데 그 사이 파일이 바뀌었으면, 가져오기는 다른 결과를 쓰거나 거부한다.
   - 기대: 바뀐 것을 알아보거나 다시 읽는 길이 있고, 미리 보기가 가져오기와 같은 바이트를 본다.
   근거: 설명서 CSV 장의 팁("가져오기 전에 결과를 미리 보세요"), AGENTS 2절의 6, ux.md 3 신선도
   확인: 코드를 읽음

FR-UXA-14 [주요] [부족] 단계 카드에 창 레인이 없고, 타임라인 표지는 길이와 상관없이 같은 너비다
   위치: crates/hbs_view_steps/src/rows.rs:681-700(창은 글 한 줄 `계획 · 상대 · 기준 … | D ━ T`), crates/hbs_view_diagram/src/drawing.rs:79-145(표지 그림이 고정 너비 `space*16`)
   실패 방식:
   - 창이 붙은 동작의 카드에 시작 표식, 실제 구간, 길이 칩 그림이 없다. 반복 회차와 「창 이전」도 없다.
   - 다이어그램에서 1 ms 창과 10 s 창의 막대가 같은 길이다.
   근거: EDT-3("동작마다 그 창의 레인을 그린다"), EDT-5, ux.md 5절 [요구](레인: 시작 표식, 실제 구간, 길이 칩), ux.md 6절, requirements 표 286행. 설명서 「지금 판의 한계」에 적혀 있지만, 요구를 닫는 ACC가 없다.
   확인: 코드를 읽음. 그림은 소유자 확인 필요.

FR-UXA-15 [주요] [결함] UI 상태의 배치가 거절된 실행 내내 환영 탭과 팩 관리자 탭이 오류 글에 가려진다
   위치: crates/hbs_shell/src/shell.rs:850-875(가운데 본문은 문서 탭, `restore_message`, 등록 패널의 차례), shell.rs:404(`rejected`는 시작 때 한 번 정하고 지우지 않음), docs/interfaces/hbs_shell.md 206행
   실패 방식:
   - UI 상태 파일의 배치 글이 거절되면(모르는 판, 범위 밖 선호 크기 같은 것) 그 실행이 끝날 때까지 가운데에 「배치 복원 오류: … · 기본 배치」만 그려진다. 문서 탭이 활성일 때만 예외다.
   - 띠에서 환영이나 팩 관리자를 골라도, 「팩: 관리자 열기」를 돌려도 그 뷰가 그려지지 않는다.
   - 예제 열기와 내 벤치 설정은 환영 탭에만 있어서 그 실행에서는 할 수 없다.
   - 기대: 오류는 알리되 등록 패널은 쓸 수 있다.
   근거: ux.md 2.1.1(기본 배치로 뜨고 그 사실을 알림), 설명서 「화면 둘러보기」. 계약의 문제: 가운데 등록 패널이 없던 때의 규칙(hbs_shell.md 206, 387행)이 남았다.
   확인: 코드를 읽음. 손상되거나 손으로 고친 UI 상태 파일에서만 생긴다.

FR-UXA-16 [경미] [결함] 원문이 아닌 하위 보기가 떠 있을 때 편집기 명령과 줄로 가기가 보이지 않는 원문 편집기에 닿는다
   위치:
   - crates/hbstudio/src/assembly_commands.rs:404-437: 원문으로 바꾸는 것은 `COMMAND_EDITOR_COMPLETIONS`뿐이다.
   - crates/hbstudio/src/assembly_register.rs:726-734: 활성 탭이 있으면 `Available`이다.
   - crates/hbstudio/src/assembly_tabs.rs:244, 265-279: 일반 줄로 가기는 `source=false`라 하위 보기를 바꾸지 않는다.
   - crates/hbs_ui/src/editor/mod.rs:2147-2186: `open_find`가 찾기 칸에 포커스를 준다.
   실패 방식:
   - [단계], [다이어그램], `.dut.toml`·`.bench.toml`의 [설정 항목]이 떠 있을 때 「편집기: 찾기」, 「편집기: 바꾸기」, 「편집기: 빠른 수정」, 「편집기: 다음 진단」을 고르면 화면은 그대로다. 숨은 찾기 칸이 포커스를 받아, 치는 글이 보이지 않는 칸으로 간다.
   - 문제 패널이나 개요의 행을 Enter로 누르면 탭만 앞으로 오고, 캐럿은 보이지 않는 원문에서 움직인다.
   - 기대: 원문으로 바꿔 보이거나 「쓸 수 없음(이 탭에 해당 보기가 없음)」으로 꺼 둔다.
   근거: 설계 10장 팔레트 행, 설명서 「문제 패널」("원문의 그 범위로 갑니다")과 「개요」
   확인: 코드를 읽음. 포커스의 실제 자리는 소유자 확인 필요.

FR-UXA-17 [경미] [결함] [CSV] 보기와 `.csv` 탭에서 「보기: 원문」이 꺼진다
   위치: crates/hbstudio/src/assembly_register.rs:610-619(읽기 전용이면 id가 `hbstudio.editor.`로 시작하는 명령을 끔), crates/hbstudio/src/commands_part3.rs:5(`COMMAND_VIEW_SOURCE = "hbstudio.editor.view_source"`)
   실패 방식: `.hbt` 탭에서 [CSV]를 띄우고 「보기: 원문」을 고르면 「쓸 수 없음(이 탭에 해당 보기가 없음)」이다. 기대: [.hbt]로 간다.
   근거: 설명서 「단계와 다이어그램」("띠의 단추나 「보기: 원문」으로 먼저 바꾸세요"), 팔레트 표, hbstudio.md 49.31
   확인: 코드를 읽음

FR-UXA-18 [경미] [UX] 쓸 수 없는 조작이 켜진 모양이고, 이유를 보이지 않는다
   위치:
   - 환영 단추: crates/hbs_view_welcome/src/lib.rs:56-68(`disabled` 없음), crates/hbstudio/src/assembly_welcome.rs:13-43(누른 뒤 알림)
   - 앱 메뉴: crates/hbs_shell/src/shell.rs:327-332(항목이 늘 켜진 채. 키트는 `disabled(reason)`를 지원한다, crates/hbs_ui/src/menu.rs:48-57)
   - 설정 항목 보기: crates/hbs_view_bench/src/editor.rs:438-533, crates/hbs_view_dut/src/lib.rs:398-490
   실패 방식:
   - 벤치 연결 중이나 실행 중에도 환영의 두 단추가 보통 단추다. 문서 탭이 없어도 메뉴 「저장」이 켜진 모양이다.
   - 설정 항목 보기의 [되돌리기], [다시 하기], [저장]은 무장, 낡음, 요청 대기 가운데 무엇 때문인지 말하지 않고 꺼진다. 벤치 쪽에는 읽기 전용이라는 줄조차 없다.
   - DUT에서 물려받은 값이나 `needs`, `flash_regions` 행에서 Enter를 누르면 아무 일도 없다.
   - 기대: 「쓸 수 없음(이유)」로 꺼 둔다.
   근거: ux.md 3절("기능으로 가는 길이 없으면 숨기지 않고 이유와 함께 꺼 둔다"), hbs_view_dut.md 38.3(세 이유). 설명서는 지금 모양을 적었다.
   확인: 코드를 읽음

FR-UXA-19 [경미] [결함] 고른 카드가 없을 때 [위로 옮기기]와 [아래로 옮기기]가 알림 없이 아무 일도 하지 않는다
   위치: crates/hbs_view_steps/src/view.rs:912-933(`if let Some(line) = view.selected_card()`)
   실패 방식: 처음 연 단계 보기나, FR-UXA-5로 강조를 잃은 뒤에 누르면 문서도 메시지도 그대로다. 기대: 「쓸 수 없음({이유})」 알림
   근거: 설명서 「단계 보기」("옮길 수 없으면 알림 「쓸 수 없음({이유})」"), hbs_view_steps.md 5절
   확인: 코드를 읽음

FR-UXA-20 [경미] [결함] "강조된 카드"가 화면에 보이지 않고, 구조 편집이 받는 줄이 여는 길마다 다르다
   위치: crates/hbs_view_steps/src/view.rs:234-246(카드는 단추를 누를 때만 계산함), 776-781(고른 행만 선택함), 904, crates/hbstudio/src/assembly_author.rs:14-16(팔레트는 행의 줄을 씀)
   실패 방식:
   - step 안의 `main.set …` 행을 고르면 그 행만 강조된다. 그런데 [위로 옮기기]는 step 전체를 옮긴다.
   - [구조 편집]은 step 줄로 열리고, 「시나리오: 구조 편집」은 `main.set` 줄로 열린다. 그래서 「삭제」와 「복제」의 범위가 길마다 다르다.
   근거: 설명서 「단계 보기」("그 행이 든 카드가 강조됩니다"), 「여는 세 가지 길」 표
   확인: 코드를 읽음

FR-UXA-21 [경미] [결함] 목록 값 칸의 [다음]이 강조한 항목을 받지 않는다
   위치: crates/hbs_view_command/src/author.rs:599-607, 390-404, 325-327
   실패 방식: `uses`의 「타입」에서 방향 키로 `supply`를 강조하고 [다음]을 누르면 「값을 입력하세요」가 뜬다. 선택 칸이면 빈 값으로 지나간다.
   근거: 설명서 「대화 상자의 화면 차례」("[다음] 값을 검사하고 다음 칸으로")
   확인: 코드를 읽음

FR-UXA-22 [경미] [UX] 트리 행의 보조 글이 이름보다 먼저 폭을 차지하고, 툴팁 없이 잘린다
   위치:
   - crates/hbs_ui/src/tree.rs:585-617: 이름은 `TruncatedLabel`(flex_1, basis 0)이고, 보조 글은 툴팁 없는 `overflow_hidden`이다.
   - crates/hbs_ui/src/tooltip.rs:118-145. gpui 고정 커밋의 `flex_1`은 `flex_basis = relative(0.)`이다.
   - 나타나는 자리:
     - 문제 패널: crates/hbs_view_problems/src/rows.rs:264-302. 보조 글은 「{메시지} · {현재|낡음}」, 파일 행은 절대 경로를 끝에서 줄인다.
     - 단계 보기: crates/hbs_view_steps/src/rows.rs:681-700(계획 메모)
     - CSV와 변환 보기: crates/hbs_view_source/src/test_format.rs:26-36. 이름은 줄 번호, 보조 글은 줄의 글이다.
     - 명령 패널: crates/hbs_view_command/src/interaction.rs:285-296(목록 행)
   실패 방식:
   - 보조 글이 길면 이름(「문제 · 층 · 종류 · 줄:칸」, 원문 줄)이 남은 폭만 받아 먼저 줄거나 사라진다. 보조 글 끝의 `낡음`이나 계획 길이는 잘려도 볼 길이 없다.
   - CSV 보기는 글이 줄 번호 칸 오른쪽 끝에 붙어 들여쓰기를 읽기 어렵다. 행보다 긴 줄은 앱 안에서 끝까지 읽을 수 없다.
   - 문제 패널의 파일 행은 파일 이름이 먼저 잘린다.
   - 기대: 위치와 신선도는 늘 보이고, 전체 글에 닿는 길이 있다.
   근거: ux.md 3절(신선도 라벨은 늘 표시), brief "긴 글의 잘림"
   확인: 코드를 읽음. 그려진 모양은 소유자 확인 필요.

FR-UXA-23 [경미] [UX] 트리에는 스크롤 막대가 없다
   위치: crates/hbs_ui/src/tree.rs(스크롤바 없음), docs/interfaces/hbs_ui.md 1873행("1단계의 트리에는 스크롤 막대가 없다"), crates/hbs_ui/src/list.rs:117(목록은 opt-in이고, 켠 곳은 crates/hbs_view_command/src/view.rs:164 하나)
   실패 방식: 탐색, 개요, 문제, 단계, 다이어그램 사슬, DUT·벤치 설정 항목, CSV 보기가 길면 위치와 남은 양이 보이지 않는다. 마우스로는 휠로만 옮긴다. 7단계 끝에도 1단계의 한계 그대로이고, ux.md 2.1.3의 Zed와 다른 점 표에도 없다.
   근거: zed-reference §15(`scrollbar.show` auto, 프로젝트 패널), ux.md 0절(적히지 않은 차이는 결함)
   확인: 코드를 읽음

FR-UXA-24 [경미] [UX] 상태 낱말이 아이콘 없이 글만으로 보이는 곳
   위치: 상태 표시줄의 벤치 상태 글 crates/hbs_shell/src/shell.rs:1010-1016, 설정 창의 벤치 상태 crates/hbs_view_settings/src/view.rs:1167-1190, 찾기 막대의 `찾는 중`·`일치 없음`·「쓸 수 없음(일치 없음)」 crates/hbs_ui/src/editor/element.rs:1268-1294와 1413-1422, 진단 띠 끝의 중단점 메모 crates/hbs_view_source/src/view.rs:211
   실패 방식: 「무장 안 됨」, 「안전 미확인 · 낡음」, `중단점 확인 대기` 같은 고정 낱말이 맨 글이다. 바로 옆 항목은 `StatusLabel`로 아이콘과 함께 그린다.
   근거: ux.md 3절 [요구] "모든 상태 라벨은 아이콘 + 문구"(예외는 탭 띠의 저장 안 됨 하나), ux.md 12절
   확인: 코드를 읽음

FR-UXA-25 [경미] [결함] 화면 언어를 바꾼 뒤에도 옛 언어로 남는 글이 설명서의 예외 목록보다 많다
   위치:
   - 진단 띠의 중단점 메모: crates/hbs_view_source/src/view.rs:316-330(언어 관찰이 `refresh_debug_gutter`를 부르지 않음), gutter.rs:150-166
   - 벤치 설정 항목 보기: crates/hbs_view_bench/src/editor.rs:200-226, crates/hbs_workspace/src/bench_document.rs:105-235(드라이버 행의 팩 상태, 잘못된 값의 이유, 문제 줄, 편집 거절 글)
   - 알림 둘: crates/hbstudio/src/assembly_selection.rs:150-156, 261-267(`translated_notice`가 아님)
   - 명령 패널의 거부와 대화 상자 오류: FR-UXA-10
   실패 방식: 위 글은 화면 언어를 바꿔도 다음 편집이나 분석 전까지 예전 언어다.
   근거: ACC-7.5, 설명서 「다른 언어가 섞여 보이는 곳」("아래뿐입니다")
   확인: 코드를 읽음

FR-UXA-26 [경미] [UX] 같은 뜻을 다른 낱말로 쓴다
   위치:
   - 잘린 훑기의 영어: crates/hbstudio/src/assembly_register.rs:271("Too many entries; only some are shown"), crates/hbs_view_explorer/src/rows.rs:154("Too many items to display them all"). 한국어는 둘 다 「항목이 너무 많아 일부만 보입니다」다.
   - 레지스트리 미준비: crates/hbs_view_dut/src/lib.rs:176-182(「레지스트리 준비 안 됨」, 아이콘 없음), crates/hbs_view_bench/src/editor.rs:266-268(「찾는 중」), crates/hbs_view_source/src/test_format.rs:154-163(「쓸 수 없음(레지스트리 준비 중)」)
   - 구조 편집의 할 일: crates/hbs_view_command/src/author.rs:148-151은 「선택한 줄 없음」만 보인다. 선언 화면(164-169)은 「쓸 수 없음(…)」로 감싼다.
   근거: ux.md 3절("같은 뜻에 다른 낱말을 쓰지 않고", "가용성: 쓸 수 없음(이유)"), hbstudio.md 49.12
   확인: 코드를 읽음

FR-UXA-27 [경미] [UX] 팔레트 줄에 명령의 키가 거의 보이지 않는다
   위치: crates/hbs_shell/src/shell_palette.rs:278-309, 480-520(디버그 여섯과 탭 넷만)
   실패 방식: 「실행: 실행 시작」(F4), 「실행: 정지」, 「실행: 마지막 실행 다시」, 「문제: 문제 보기」, 「파일: 파일 찾기」, 「설정: 설정 열기」, 「편집기:」 여섯, 「검토: 변경 열기」, 「테스트 형식 전환」의 줄에 키가 없다. 팔레트가 키를 배우는 길인데 그 구실을 못 한다.
   근거: ux.md 2.1.2 [요구] "줄에 그 명령의 키가 보인다"(참고서 §10.3). 설명서 「지금 판의 한계」에 적혀 있다.
   확인: 코드를 읽음

FR-UXA-28 [경미] [결함] 명시적으로 부른 완성이 쓸 수 없을 때 아무것도 알리지 않는다
   위치: crates/hbs_workspace/src/completion.rs:91, 138-160(`problem: Some(reason)`, 항목 없음), crates/hbs_view_source/src/view.rs:1061-1110(`problem`을 읽지 않음)
   실패 방식: 둘 이상의 파일이 같은 팩 그룹을 선언한 문서에서 Ctrl+Space를 누르면 메뉴도 알림도 없다.
   근거: ux.md 4.8([요구] "명시적으로 부른 완성은 이유를 메시지로 알리고"), hbs_view_source.md 9.5의 2
   확인: 코드를 읽음

FR-UXA-29 [경미] [UX] 멤버, 인자, 낱말 완성 항목마다 경고 아이콘과 「팩: 알 수 없음」이 붙고, 허용 안 된 팩의 멤버에는 `허용 안 됨`이 붙지 않는다
   위치: crates/hbs_workspace/src/completion.rs:244, crates/hbs_view_source/src/strip.rs:260, crates/hbs_ui/src/editor/menu_view.rs:275-285
   실패 방식: 예제에서 `uart.`까지 치면 `line` 같은 가장 흔한 항목이 노란 경고를 단다. demo 팩처럼 허용 안 된 팩의 멤버도 같은 글이다.
   근거: ux.md 4.8([요구] 허용되지 않은 팩의 항목에는 `허용 안 됨`), ux.md 3절
   확인: 코드를 읽음

FR-UXA-30 [경미] [UX] TOML과 그 밖의 파일에서 진단 띠가 늘 「쓸 수 없음(이 파일 종류에는 없음)」을 보이고 「문제 0」을 한 번도 보이지 않는다
   위치: crates/hbs_view_source/src/strip.rs:125-139(0은 세 층이 모두 `Done`일 때만), crates/hbs_workspace/src/analysis.rs:572-601(TOML의 벤치 층은 늘 `NotThisKind`)
   실패 방식: 깨끗한 `board.dut.toml`을 열면 「DUT 프로필과 벤치: 쓸 수 없음(이 파일 종류에는 없음)」만 보이고, 적용되는 층이 다 돌았는지 확인할 수 없다. `settings.toml`에는 세 층의 「쓸 수 없음」이 나란히 뜬다.
   근거: ux.md 4.8(0은 그 층이 돌았을 때), ux.md 3절의 `쓸 수 없음` 뜻
   확인: 코드를 읽음

FR-UXA-31 [경미] [UX] `.hbt`에서 글자를 칠 때마다 gutter의 중단점과 멈춘 위치 표시가 지워진다
   위치: crates/hbs_ui/src/editor/mod.rs:1711-1712(`take_source`가 `breakpoints`와 `debug_position`을 비움), crates/hbs_view_source/src/gutter.rs:66-200, mod.rs:1486(세대가 같을 때만 다시 받음)
   실패 방식: 중단점 근처에서 계속 치면 다음 배경 계산 전까지 표시가 없다. 빨리 치는 동안에는 돌아오지 않는다. 색과 진단은 편집만큼 옮겨 그린다.
   근거: ux.md 4.8 "낡은 표시", 설명서 「디버그 > 중단점 모양」
   확인: 코드를 읽음. 화면의 깜박임은 소유자 확인 필요.

FR-UXA-32 [경미] [UX] 메시지 띠가 캐럿 아래 첫 진단 하나, 네 줄까지만 보인다
   위치: crates/hbs_ui/src/editor/strip.rs:36(`.first()`), decorations.rs:25(`MARK_MESSAGE_LINES_MAX = 4`), crates/hbs_view_problems/src/rows.rs:82-83(문제 패널은 첫 줄만)
   실패 방식: 한 토큰에 진단이 둘이면 둘째는 편집기 어디에도 없다. 다섯째 줄부터는 「외 {n}줄」뿐이고 툴팁도 펼치기도 없다. 문제 패널도 첫 줄만 보여서 GUI 어디서도 읽을 수 없다.
   근거: ux.md 4.1(Zed의 툴팁을 메시지 띠로 대신함), 4.8
   확인: 코드를 읽음

FR-UXA-33 [경미] [부족] 편집으로 여는 한도를 넘긴 문서는 경고 없이 저장되지만 다시 열리지 않는다. 설명서에는 한도가 없다
   위치: crates/hbs_workspace/src/documents.rs:298-344(`edit`에 크기와 줄 길이 검사가 없음), disk.rs:48-96(열 때만 2 MiB와 줄 64 KiB를 봄), docs/adr/0029-line-length-limit.md:44
   실패 방식: 64 KiB보다 긴 줄을 붙여 넣거나 문서를 2 MiB보다 크게 만들어 저장하면 경고가 없다. 다시 열거나 세션을 복원하면 거부된다. 설명서에는 두 한도가 없다.
   근거: ux.md 4.7, ADR 0029, 설명서 「지금 판의 한계」
   확인: 코드를 읽음

FR-UXA-34 [경미] [UX] 알아보기 힘든 내부 용어의 알림
   위치: crates/hbs_ui/src/editor/mod.rs:616-620(「지난 글에 대해 만든 요청입니다」), 633-637(「글의 주인이 편집을 거부했습니다」), crates/hbs_view_source/src/host.rs:102-112(거부의 종류를 넘기지 않음)
   실패 방식: 문서 서비스가 편집을 거부하면 이유 없이 「글의 주인이…」가 뜬다. 큰 문서에서 모두 바꾸기 중에 치면 「지난 글에 대해…」가 뜬다.
   근거: brief "알아보기 힘든 문구", ux.md 1절 알림
   확인: 코드를 읽음

FR-UXA-35 [경미] [UX] 상태 표시줄 안의 Tab 차례가 보이는 차례와 다르다
   위치: crates/hbs_shell/src/shell.rs:396(영역 단추 0~4), 417(DUT·벤치·대상 1~3), 419(안전 상태로 0), 974-978(항목 6+i), crates/hbs_ui/src/focus.rs:98-100(한 탭 묶음)
   실패 방식: Tab이 좌측 → 중앙 → DUT → 우측 → 벤치 → 하단 → 대상 → 보조 → 문서… 차례로 가서, 포커스가 줄의 양 끝을 오간다.
   근거: ux.md 7.1(현재 영역 안의 순환). 설정 창은 보이는 차례를 지킨다(crates/hbs_view_settings/src/view.rs:89-93).
   확인: 코드를 읽음. 실제 차례는 소유자 확인 필요.

FR-UXA-36 [경미] [부족] 저장되는 최근 폴더를 고를 길이 없다
   위치: crates/hbstudio/src/assembly.rs:592-595, assembly_quit.rs:187, assembly_window.rs:78(쓰고 읽기만 함), crates/hbs_view_welcome/src/lib.rs(단추 셋뿐)
   실패 방식: 최근 폴더 10개를 UI 상태에 저장하지만 환영, 메뉴, 팔레트 어디서도 고를 수 없다. 프로젝트를 바꿀 때마다 시스템 경로 창에서 찾아가야 한다.
   근거: ux.md 1절, ux.md 7.1 끝의 표(§17.4: "2단계에 없다"고 했으나 7단계에도 없음), zed-reference §17.1·17.3
   확인: 코드를 읽음

FR-UXA-37 [경미] [결함] 한 번도 저장하지 않은 새 문서를 「저장 안 함」으로 닫으면, 다음 시작에 「열지 못함」 오류가 뜬다
   위치: crates/hbstudio/src/assembly_quit.rs:161-182(모든 문서 탭의 경로를 세션에 넣음), crates/hbs_workspace/src/documents.rs:481-506(`create`는 파일을 쓰지 않음)
   실패 방식: 「새 문서」로 `a.hbt`를 만들고, 저장하지 않은 채 창을 닫으며 「저장 안 함」을 고른다. 다음 시작에 「열지 못함: …a.hbt: {시스템의 글}」이 뜬다.
   근거: ux.md 2.1.1(저장 안 된 글을 재시작 너머로 두지 않음)
   확인: 코드를 읽음

FR-UXA-38 [경미] [결함] 예제 만들기가 실패하거나 거부될 때 디스크 상태와 알림이 맞지 않는다
   위치: crates/hbs_workspace/src/example.rs:24-52, crates/hbstudio/src/assembly_welcome.rs:96-111
   실패 방식:
   - (a) 네 파일 가운데 하나를 쓰다 실패하면 반쯤 만든 `hbstudio-example`이 남는다. 다시 누르면 "이미 있음"으로 거부된다.
   - (b) 폴더를 고르는 사이에 실행이 시작되면 파일을 모두 쓴 뒤에 「쓸 수 없음(벤치 연결 또는 실행 중)」만 알린다. 만든 폴더는 알리지도 열지도 않는다.
   근거: 설명서 「환영 탭」, brief "화면과 실제 상태가 다름"
   확인: 코드를 읽음

FR-UXA-39 [경미] [UX] 알림 줄이 길면 끝의 「외 {n}건」과 「· 버린 알림 {d}건」이 잘려 보이지 않는다
   위치: crates/hbstudio/src/notices.rs(`line_in`이 수를 끝에 붙임), crates/hbstudio/src/items.rs:118-126(`max_w(24rem)`, `overflow_hidden`), crates/hbs_ui/src/button.rs:293-308
   실패 방식: 「열지 못함: {긴 경로}: {원인}」 같은 알림에서 남은 수와 버린 수가 칸 밖으로 밀린다. 툴팁에는 그 수가 없다.
   근거: ux.md 1절 메시지
   확인: 코드를 읽음. 모양은 소유자 확인 필요.

FR-UXA-40 [경미] [UX] 주 창과 설정 창에 OS 창 제목이 없고, 첫 실행에는 앱이 그린 제목도 비어 있다
   위치: crates/hbs_shell/src/state.rs:331-335(`title: None`), crates/hbstudio/src/assembly_window.rs:389(설정 창 `WindowOptions::default()`), crates/hbs_shell/src/shell.rs:608-618(폴더도 파일도 없으면 `""`)
   실패 방식: 처음 띄운 창 어디에도 앱 이름이 없다. 작업 표시줄과 Alt+Tab의 이름도 비어 있을 것으로 보인다.
   근거: zed-reference 9.8, ux.md 1절(제목 표시줄의 내용)
   확인: 코드를 읽음. 작업 표시줄의 모습은 소유자 확인 필요.

FR-UXA-41 [경미] [UX] Zed와 다른 환영 쪽의 동작이 ux.md의 차이표에 없다
   위치: docs/spec/ux.md 2.1.1 "Zed와 다른 점"(아직 "환영 쪽은 4단계에 생긴다"로 남음)
   실패 방식: Zed의 환영 쪽은 폴더를 열면 사라지고 최근 프로젝트를 보인다(zed-reference 17.1). hbstudio의 환영은 닫을 수 없는 첫 탭이고 단추 셋뿐이다. 이 차이가 적혀 있지 않다.
   근거: ux.md 0절(적히지 않은 차이는 결함)
   확인: 코드와 문서를 읽음

FR-UXA-42 [경미] [UX] DUT·벤치 설정 항목 보기가 값 하나를 고칠 때마다 목록을 비웠다 다시 채운다
   위치: crates/hbs_view_dut/src/lib.rs:97-106, 156-183, 244-262, crates/hbs_view_bench/src/editor.rs:171-193, 247-270, crates/hbs_ui/src/tree.rs:340-361
   실패 방식:
   - 값을 쳐서 Enter를 누르면 빈 원천을 거쳐 다시 지어진다. 그동안 「프로필 항목 없음」이나 「설정 항목 없음」이 보인다.
   - 고른 행이 풀리고 입력 칸이 사라진다. 값마다 행을 다시 찾아 골라야 한다.
   - 행에서 Enter를 눌러도 포커스는 트리에 남는다.
   근거: ux.md 3절(`찾는 중`을 '없음'으로 보이지 않음), 설명서 「설정 항목 보기」, brief "불필요하게 많은 조작"
   확인: 코드를 읽음. 목록 위치와 포커스의 실제 자리는 소유자 확인 필요.

FR-UXA-43 [경미] [UX] 문제 패널은 「저장된 내용 기준」을 보이지 않는다
   위치: crates/hbs_view_problems/src/view.rs:347-372(`AnalysisEvent::UnsavedInputs`를 버림), crates/hbs_workspace/src/analysis.rs:346-349, 1097-1111
   실패 방식: 고른 DUT 프로필에 저장 안 된 편집이 있을 때, 진단 띠는 「저장된 내용 기준: {이름}」을 보이고 문제 패널은 같은 층을 `현재`로만 보인다.
   근거: 설명서 「진단 띠」 표, AGENTS 2절
   확인: 코드를 읽음

FR-UXA-44 [경미] [UX] 층 이유 「DUT 프로필을 읽지 못함」과 「프로젝트 파일에 문제가 있음」이 원인을 버린다
   위치: crates/hbs_workspace/src/analysis.rs:1318-1345(`ProfileProblem::Chain(_)`과 `Findings(_)`의 내용을 쓰지 않음)
   실패 방식: 고른 프로필에 오류가 있으면 모든 테스트에 같은 한 줄만 보인다. 프로필을 열지 않았으면 어느 파일, 어느 줄인지 GUI에서 알 수 없다.
   근거: AGENTS 2절의 2, ux.md 3절
   확인: 코드를 읽음

FR-UXA-45 [경미] [부족] GUI에서 열지 않은 파일을 정적 검사할 길이 없다
   위치: crates/hbs_view_problems/src/view.rs:173-191(열린 문서만), docs/interfaces/hbs_view_problems.md 1절("프로젝트 전체 배경 검사는 4단계 범위를 정할 때 다룬다". 그 뒤 닫히지 않음)
   실패 방식: 프로젝트 전체의 오류를 보려면 파일을 하나씩 열거나 명령줄 `hbs check`를 써야 한다.
   근거: CHK-5, zed-reference §19(프로젝트 진단)
   확인: 코드와 문서를 읽음

FR-UXA-46 [경미] [부족] 벤치 쪽(가운데 탭)에 설계가 적은 탐색, 신원 확인, 연결 동작이 없다
   위치: crates/hbs_view_bench/src/editor.rs:443-461(단추는 파일 열기, 되돌리기, 다시 하기, 저장뿐), 41-102(평평한 목록)
   실패 방식: 설계 10장의 "벤치 쪽" 행은 "탐색, 신원 확인, 연결 동작이 있다"고 적는다. 화면에는 없고, 설명서는 그 일을 벤치 패널로 보낸다.
   근거: 설계 10장 표
   확인: 코드를 읽음

FR-UXA-47 [경미] [UX] 파일 찾기나 탐색으로 이미 열린 파일을 고르면 캐럿이 문서 처음으로 간다
   위치: crates/hbstudio/src/assembly_finder.rs:402-410(`NavTarget::Start`), crates/hbs_view_explorer/src/view.rs:425, crates/hbstudio/src/assembly_tabs.rs:258-279, crates/hbs_view_source/src/view.rs:485
   실패 방식: 긴 파일 중간에서 Ctrl+P로 다른 파일에 갔다가 같은 길로 돌아오면 1줄로 간다.
   근거: ux.md 2.1.2(이미 열린 파일은 그 탭을 활성으로)
   확인: 코드를 읽음

FR-UXA-48 [경미] [UX] 대문자 확장자(`.CSV`, `.HBT`)를 테스트 파일로 알아보지 못하고, 거부 글이 원인을 말하지 않는다
   위치: crates/hbs_files/src/kind.rs:34-50(대소문자까지 견줌), crates/hbs_workspace/src/scenario_file.rs:67-73, crates/hbstudio/src/assembly_test_file.rs:144-145
   실패 방식: `TC.CSV`를 열면 형식 단추가 없는 일반 편집 탭이 되어 고치고 저장할 수 있다. 가져오기로 고르면 「테스트 .hbt 또는 CSV 파일을 고르세요」로 거부된다.
   근거: 문서 없음(제안). 설명서 「거부되거나 실패할 때」
   확인: 코드를 읽음

FR-UXA-49 [경미] [UX] 문제 패널은 열린 문서에 글자 하나를 칠 때마다 트리를 감추고 `낡음` 한 줄을 보인다
   위치: crates/hbs_view_problems/src/view.rs:295-308, 359-368, 386-393, 477-479
   실패 방식: 아래 패널이 타자마다 트리와 `낡음`을 오간다. Zed의 진단 보기는 옛 결과를 그대로 둔다.
   근거: hbs_view_problems.md 4절(계약대로), zed-reference §19
   확인: 코드를 읽음. 깜박임은 소유자 확인 필요.

FR-UXA-50 [경미] [제안] 앱을 다시 띄우면 DUT, 벤치, 대상 선택이 사라져 예제도 바로 돌지 않는다
   위치: crates/hbstudio/src/assembly_quit.rs:161-195(`UiState`에 컨텍스트 없음), assembly_window.rs:285-299
   실패 방식: 재시작 뒤 「DUT · 선택 안 됨」이다. 진단 띠는 「DUT 프로필과 벤치: 쓸 수 없음(…)」을 보이고, F4의 확인 단추가 꺼진다. 시작할 때마다 다시 골라야 한다.
   근거: 문서 없음(제안). 설명서의 빠른 시작과 문제 해결이 지금 모습을 적어 두었다.
   확인: 코드를 읽음

FR-UXA-51 [경미] [제안] 화면 언어의 후보가 `en`, `ko` 코드뿐이고, 설정 검색은 지금 화면 언어로만 맞춘다
   위치: crates/hbs_view_settings/src/view.rs:178-187, crates/hbs_view_settings/src/prepare.rs:216-233
   실패 방식: 기본인 영어 화면에서 한국어 사용자가 「언어」로 찾으면 「No matching settings」다. 후보 목록에 English나 한국어 같은 이름이 없다.
   근거: 문서 없음(제안). brief의 사용자, ADR 0037
   확인: 코드를 읽음

FR-UXA-52 [경미] [제안] Ctrl+Space를 눌렀는데 후보가 없으면 아무 신호가 없다
   위치: crates/hbs_view_source/src/view.rs:1092-1106
   실패 방식: 키가 먹지 않은 것과 구별되지 않는다. 명시적 요청에 한해 「완성 후보 없음」을 알리는 것을 제안한다.
   근거: 문서 없음(제안)
   확인: 코드를 읽음

FR-UXA-53 [경미] [제안] `.hbt`의 오른쪽 단추가 구조 편집으로 바로 가서 클립보드 문맥 메뉴가 없고, 키보드로 줄 메뉴를 여는 키(메뉴 키, Shift+F10)도 없다
   위치: crates/hbs_ui/src/editor/element.rs:1234, crates/hbs_view_source/src/view.rs:334-357
   실패 방식: 마우스 사용자는 Zed처럼 잘라내기, 복사, 붙여넣기 메뉴를 기대한다. 키보드 사용자는 팔레트로만 닿는다.
   근거: 문서 없음(제안), ux.md 5.1("원문의 줄 메뉴")
   확인: 코드를 읽음

FR-UXA-54 [경미] [제안] 키워드 줄의 값(`within`과 `wait`의 시간, `expect`의 비교 값, `repeat` 횟수, 제목)을 치지 않고 고칠 길이 없다
   위치: crates/hbs_plan/src/form.rs:149-156(폼은 Action, Call, Start 줄만), crates/hbs_view_command/src/author.rs:134-143(할 일에 "고치기" 없음)
   실패 방식: 예제의 `within 1 s`를 바꾸려면 명령 패널은 `명령 줄 아님`이다. 대화 상자로는 지우고 다시 넣어야 하고, 딸린 주석도 함께 지워진다.
   근거: 문서 없음(제안). UI-15의 취지
   확인: 코드를 읽음

FR-UXA-55 [경미] [제안] 구조 편집의 미리 보기가 바뀌는 자리를 바이트 범위로만 보인다
   위치: crates/hbs_workspace/src/form/author.rs:339-345
   실패 방식: 긴 파일에서 「[18342..18342]」만으로는 어느 줄의 앞이나 뒤인지 알 수 없다.
   근거: 문서 없음(제안)
   확인: 코드를 읽음

FR-UXA-56 [경미] [제안] 팔레트에 명령 패널, 탐색, 개요를 여는 명령이 없고, 벤치 파일과 대상을 고르는 명령도 없다
   위치: crates/hbstudio/src/commands_part3.rs:20-46(DUT만), crates/hbstudio/src/assembly_stage5.rs:18-30
   실패 방식: 인자 폼으로 가는 명령이 없다. 벤치와 대상은 상태 표시줄 단추로만 고른다. ux.md 7.1에 따르면 탐색과 개요에는 여는 키도 없어서, 키보드로는 Ctrl+Alt+Right로 영역에 간 뒤 탭 띠를 다뤄야 한다.
   근거: 문서 없음(제안). DUT-6, ux.md 7.1 표
   확인: 코드를 읽음

FR-UXA-57 [경미] [제안] CSV 변환 보기의 거부 줄에서 원문의 그 줄로 갈 수 없다
   위치: crates/hbs_view_source/src/test_format.rs:77-87(트리 사건을 구독하지 않음)
   실패 방식: 「{줄} · 변환할 수 없음(…)」에서 Enter를 눌러도 아무 일이 없다. 줄 번호를 외워 [.hbt]로 돌아가야 한다.
   근거: 문서 없음(제안). 결과 패널과 문제 패널에는 줄로 가기가 있다.
   확인: 코드를 읽음

FR-UXA-58 [경미] [제안] 「새 문서」의 경로 창에 이름도 확장자도 없고, 빈 테스트의 골격도 없다
   위치: crates/hbstudio/src/assembly_commands.rs:331(`prompt_for_new_path(&directory, None)`)
   실패 방식: 사용자가 `first`만 치면 확장자 없는 파일이 되어 형식 단추, 단계, 구조 편집이 없다. 내보내기의 경로 창은 이름을 채운다(설명서 「가져오기와 내보내기」). 빈 `.hbt`에서 첫 테스트까지 가려면 팔레트를 거쳐 여러 화면을 지나야 한다.
   근거: 문서 없음(제안). 설명서 「빈 파일에 테스트와 step 더하기」의 2번
   확인: 코드를 읽음

## 잘 되어 있는 것
- **가상화와 render.** 트리와 목록은 고정 높이로 가상화되어 있다(`uniform_list`). 행은 배경 실행기에서 짓고, 늦은 결과는 세대나 epoch로 버린다. 편집기는 보이는 줄만 shape한다. 탐색, 문제, 개요, 단계, 다이어그램, 상태 항목, 설정 창은 render 안에서 IO, 해석, 정렬을 하지 않는다. 유휴 타이머와 캐럿 깜박임이 없다.
- **0의 정직성.** 진단 띠와 문제 패널은 층이 모두 돌았을 때만 0을 보인다. 첫 분석 전에는 `찾는 중`이다. 모르는 길이는 「모름(이유)」, 풀리지 않은 줄은 원문과 `풀리지 않음`이다. 탐색은 잘린 훑기와 읽지 못한 파일을 숨기지 않는다.
- **편집.** 찾기와 모두 바꾸기의 일치를 배경에서 찾는다. 모두 바꾸기, 구조 편집, 카드 이동은 되돌리기 한 걸음이다. 구조 편집은 넣은 결과를 실제 계획기로 검사하고, 새로 생긴 오류만 막는다.
- **덮어쓰지 않음.** 가져오기, 내보내기, 예제 만들기는 있는 파일을 덮어쓰지 않는다. 한 줄이라도 거부되면 아무것도 쓰지 않는다.
- **두 언어.** 두 언어의 짝이 넓게 갖춰져 있다. 패널 제목, 메뉴, 팔레트, 파일 찾기, 확인 창의 틀 글은 언어를 바꾸면 다시 붙는다. 알림 기록은 짝을 들고 있어 따라 바뀐다.
- **확인 창과 저장.** 확인 창의 첫 포커스는 [취소]다. 디스크에서 바뀐 파일의 물음은 두 언어다. 메뉴의 저장 경로는 IME 조합을 먼저 확정한다.
- **UI 상태.** 거절한 UI 상태 파일을 덮어쓰지 않고 보존한다. 창 닫기는 쓰기 끝 사건으로 기다리고, 그 사이 생긴 편집이 있으면 닫지 않는다.
- **팔레트.** 명령 39개가 설명서와 같다. 꺼진 명령은 이유와 함께 남고, 실행 직전에 다시 묻는다.

## 확인하지 못한 것
- **IME.** 실제 Windows 한국어 IME에서 Ctrl+Shift+F12와 Ctrl+S가 조합 중 상태로 앱에 도착하는지(FR-UXA-1). AltGr 배치에서 Ctrl+Alt+V가 글자 입력으로 가는지.
- **Ctrl+Alt+V.** 원문 편집기에 포커스가 있을 때 닿는지. 코드상으로는 편집기 키 표와 보호 목록에 없고 gpui가 묶음을 key_down보다 먼저 보내므로 닿을 것으로 보인다. 설명서의 "아직 확인하지 않았습니다" 두 곳은 실행으로 정리할 수 있다.
- **무장 지문.** 무장 중 저장한 DUT·벤치 변경이 엔진의 무장 지문을 바로 푸는지(FR-UXA-2).
- **실제 화면.** 트리 행에서 보조 글이 이름을 0 폭까지 밀어내는지(FR-UXA-22). 좁은 창에서 상태 표시줄 오른쪽 단추들이 영역 단추 무리를 얼마나 밀어내는지. 긴 미리 보기와 긴 완성 도움말이 넘치는지. 타임라인 그림.
- **포커스 자리.** FR-UXA-8, 9, 16, 42에서 포커스가 머무는 실제 자리. 세션 복원 뒤의 첫 포커스.
- **창 닫기와 칸 값.** 설정 창의 칸에 친 값을 Enter 없이 창 닫기 단추로 닫을 때 그 값이 쓰이는지.
- **폴더 없이.** 폴더 없이 「새 문서」나 가져오기를 할 때 경로 창이 시작하는 자리와 결과. 코드상으로는 가져오기가 파일을 쓰고 탭으로 연다.
- **재훑기 영향.** 재훑기가 레지스트리를 다시 읽을 때 DUT·벤치 보기가 선택을 잃고, 열린 문서의 분석이 모두 다시 도는지(registry.rs:399-415). 사용자가 보는 영향은 실행해 봐야 한다.
- **큰 문서.** 큰 문서에서 빨리 칠 때 글자마다 생기는 완성 배경 작업이 쌓이는지. 측정하지 않았다.
- **아이콘.** 「읽기 전용」 배지와 DUT의 「안전 항목 읽기 전용」에 아이콘이 없는 것이 ux.md 3절의 상태 라벨인지 메시지인지는 판정하지 않았다.
- **오른쪽 영역.** 패널 탭(명령, 대화, 검토)을 키보드로 바꾸는 길이 실제로 쓸 만한지.

REVIEW FR-UXA 39564011 findings=58
