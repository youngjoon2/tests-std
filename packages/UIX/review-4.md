# UIX 검토 (몫 4: 문서)
- reviewed_commit: 82a541f18705ed173c94da54e8363be642b70226 | base: f67aa0aead6c9d4fb0580c4e31044b77849cfe40 | verdict: 수정 필요

## 수행한 검증

- `brief.md`(UIX: 목표 4, 추가 1의 5, 추가 2~6), UIX-B `brief.md`, 두 `report.md`(UIX-B의 「문서 몫」 포함), `scope.txt`, ADR 0051·0052·0053, worktree 루트 `AGENTS.md`(Rev 20)를 읽었다.
- `git diff f67aa0a...82a541f1 -- '*.md'`의 34개 파일을 끝까지 읽었다: `docs/spec/ux.md`, `docs/design/10-ui.md`, `docs/architecture/quality-rules.md`, `docs/architecture/dependencies.md`, `docs/manual/README.md`, `docs/spec/functional-spec.md`, `docs/architecture/code-map/README.md`·`app.md`, `docs/interfaces/`의 21개, `README.md`, `README.ko.md`, `docs/README.md`, `docs/README.ko.md`, `crates/hbs_ui/NOTICE.md`.
- 범위 안이지만 바뀌지 않은 `docs/spec/zed-reference.md`와, 바뀐 문서의 바뀌지 않은 절에서 낡은 글을 찾았다(`맑은 고딕`/`Malgun`, `UI 16`, `[메뉴]`, `앱 메뉴`, `영역 단추`, `탭 줄`, `종류별`, `보조 영역`, `탐색` 패널 이름, `비었으면 system`).
- 코드와 대조한 곳: 메뉴 일곱과 그 항목·하위 목록(`crates/hbstudio/src/assembly_menu.rs`), Help 화면의 글(`assembly_menu_help.rs`), 패널 등록과 영역(`assembly_register.rs`), 보조 영역의 기본 닫힘(`assembly_window.rs:112`), 상태 표시줄 칸의 차례와 아이콘 툴팁(`crates/hbs_shell/src/shell_status.rs`), 메뉴의 꺼진 항목 글(`hbs_shell/src/shell_palette.rs`, `hbs_ui/src/menu.rs`), 영역 이름 글(`hbs_shell/src/state.rs`), 설정 항목·설명·나뉜 고르기 이름·잘못된 값의 이유(`hbs_view_settings/src/items.rs`, `view.rs`, `text.rs`), 설정 표 시험(`hbs_workspace/tests/surface/contract27/settings.rs`), 탐색기 구역·표시(`hbs_view_explorer/src/rows.rs`, `view.rs`), 환영의 차례(`hbs_view_welcome/src/lib.rs`), 모니터·슬롯·다이어그램·CSV·결과 내보내기의 머리 글, 키트 치수와 글자 세 단계·트리 행(`hbs_ui/src/metrics.rs`), 입체감·구역 API(`surface.rs`, `appearance.rs`, `tooltip.rs`, `table.rs`), 아이콘 자산(`hbs_ui/src/icons.rs`, `assets/panels/`, `assets/lucide/`), 내용 글꼴 크기를 쓰는 부품(`list.rs`, `table.rs`, `tree.rs`, `text_input.rs`), 팔레트 명령 수 시험(`hbstudio/tests/scenario/commands.rs`).
- 글꼴 세 파일의 바이트 수와 SHA-256을 `crates/hbs_ui/NOTICE.md`·보고서의 값과 견줬다(모두 같다). `OFL-IBM.txt`, `OFL-D2Coding.txt`의 머리가 SIL OFL 1.1이고 각 저작권자가 적혀 있다.
- `docs/manual/images/`, `docs/adr/`, `docs/process/`에 차이가 없음을 `git diff --name-status`로 확인했다. 더한 줄에서 사용자 경로, 드라이브 경로, 실제 주소·포트·시리얼을 찾았고 없었다.
- cargo와 gate는 돌리지 않았다. 어떤 파일도 고치지 않았다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 수용 기준 7(목표 4의 문서) | 일부 | 아래 결함 F1~F9. 절 제목은 바꾸지 않아 링크 문제는 없다(그 대신 F9의 제목 불일치) |
| 추가 1의 5: `quality-rules.md` 2장 설정 표·키 표·ST-3 | 충족 | 6 `dark`. One Dark, 7 `14`, 12 `button_depth` `flat`/`bevel`/`soft_shadow`/`gradient`, 비었을 때 `soft_shadow`, 즉시. 키 표에 `button_depth` 12. ST-3이 설정 12를 ADR 0053로 든다. ADR 0053 결정 2와 맞다 |
| 같은 곳: 3장 FB의 예외 | 미충족 | F3 |
| `ux.md` 2절(영역, 제목 표시줄과 메뉴, 프로젝트 패널, 단계·다이어그램·CSV) | 일부 | 메뉴 일곱, 패널 아이콘, Tests 세 구역, 형식 띠, 모니터 열은 맞다. 대화의 자리와 2.1 표가 낡았다(F1, F7) |
| `ux.md` 9절(글꼴, 층과 입체감, 구역, 글자 세 단계, 밀도) | 일부 | 글꼴, 1.14/1/0.88 rem, 입체감 넷은 코드와 맞다. 아이콘 출처(F4), 4px 간격(F7) |
| `ux.md` 11절(설정) | 일부 | 범주의 차례, 컨트롤 종류, 설명 글, 파일의 키는 맞다. 값의 이유 표(F7) |
| 설계 10장 화면별 표 | 일부 | 새 행 셋은 맞다. 「AI 대화와 검토」 행(F1), 「설정」 행(F8) |
| 계약 문서(`hbs_ui`, `hbs_shell`, `hbs_workspace` 설정 절, 뷰, `hbstudio`) | 일부 | 키트 API·치수·설정 키·기본값은 맞다. F1, F4, F5 |
| 설명서(처음 띄우기, 둘러보기, 제목 표시줄과 메뉴, 상태 표시줄, 탐색, 단계와 다이어그램, CSV, 실행 설정, 설정 창, 화면 글 대조표) | 일부 | 메뉴 표의 항목과 차례, 상태 표시줄의 차례, 영역 표(대화는 오른쪽, 보조는 닫힘), 환영의 차례, CSV·모니터·슬롯·다이어그램 머리는 코드와 맞다. 대조표와 팔레트 목록(F2), 그 밖(F9) |
| 기능 사양서, 코드 지도, README 둘, 문서 목차 둘 | 일부 | README 둘과 목차 둘은 맞다. F1, F4, F8 |
| `dependencies.md`(글꼴 자산과 OFL 1.1), `NOTICE.md` | 일부 | 자산 표와 고지문 줄, NOTICE의 파일·바이트·SHA-256은 맞다. 3장 후보 줄(F6) |
| 설명서 사진을 고치지 않음 | 충족 | `docs/manual/images/` 차이 없음 |
| 결정 기록·이어받기 안내를 고치지 않음 | 충족 | `docs/adr/`, `docs/process/` 차이 없음 |
| 추가 6의 6: UIX-B 「문서 몫」 반영 | 대부분 | 여섯 줄 모두 설명서·ux·10장·기능 사양서에 들어갔다. 프로필의 「타입」과 구역 머리 (i)의 글이 빠졌다(F2, F9) |
| private 값 | 충족 | 없음 |

## 결함

F1 [주요] 대화 패널의 자리: `docs/spec/ux.md:31·34`(2절 그림의 오른쪽 「명령 도움말과 인자 폼」, 보조 「AI 대화」), `ux.md:44-46`(1절 [출발점] "AI 대화는 보조에 둔다", "보조 영역의 대화와 가운데의 검토를 함께 본다"), `ux.md:123`(2.1 표 「AI 대화와 검토」), `docs/design/10-ui.md:28`("대화는 보조 영역에 있고"), `docs/architecture/code-map/app.md:1332`("`Region::Auxiliary`에 등록하고 `Panel::formerly_in`으로 옛 자리 `Region::Right`"), `app.md:1464`("대화는 보조"), `docs/interfaces/hbstudio.md:514·1054-1056·1076-1078`("대화와 검토는 보조 영역의 패널", "오른쪽 영역에는 명령 패널이 남는다. 그래서 대화나 검토를 보는 동안 명령 도움말과 인자 폼이 보인다", "보조 영역에 대화, 오른쪽에 명령 패널이 함께 그려짐"), `docs/spec/zed-reference.md:736`. 어긴 요구: 목표 4, 추가 1의 5(ux 2절의 영역), 계약 문서가 코드와 같음.
   실패 방식: 기본 배치로 앱을 띄우면 코드는 대화를 `Region::Right`에 등록하고 `formerly_in(Region::Auxiliary)`만 두며(`crates/hbstudio/src/assembly_register.rs:471-491`), 보조 영역을 닫아 둔다(`assembly_window.rs:112`). 그래서 대화를 열면 오른쪽의 명령 패널이 바뀌어 가려진다. 설명서(「영역 다섯」 표, 「대화 패널 열기」, 「검토 열기」)와 기능 사양서(FS-AST-3, FS-UI-1, 3.4 표)는 이것을 말하지만, 화면 기준 `ux.md`, 설계 10장, 코드 지도, 조립 계약, Zed 참고서는 대화가 보조 영역에 있고 명령 패널과 함께 보인다고 말한다. 기대: 모든 문서가 같은 자리(오른쪽, 명령과 한 영역을 나눔, 보조는 기본 닫힘과 옛 자리 복원)를 말한다.

F2 [주요] 설명서의 팔레트 목록과 화면 글 대조표: `docs/manual/README.md:4953`(「검색어가 비어 있으면 명령 82개가 모두 보입니다」), `:6769`(「명령 82개를 목록 차례대로 적었습니다」)와 그 표, 「메뉴와 상태 표시줄」 묶음(`:5844`), `:5812`. 어긴 요구: 추가 1의 5(설명서의 화면 글 대조표), 정직성 2절의 1(선언한 대로).
   실패 방식: (1) UIX가 팔레트 명령 16개를 더했다(`assembly_menu.rs`의 `added_commands`: 「파일: 파일 열기」, 「편집: 실행 취소」·「다시 실행」·「잘라내기」·「복사」·「붙여넣기」, 「보기: 명령 팔레트」, 「실행: 시뮬레이션 실행 시작」·「벤치 실행 시작」, 「보기: 왼쪽/오른쪽/아래/보조/가운데 영역 열고 닫기」, 「도움말: 키 목록」·「hbstudio 정보」. 시험 `scenario/commands.rs:83`의 `+ 16`). 빈 검색의 팔레트는 82개가 아닌 수를 보이는데, 설명서는 82개라 하고 16개를 「명령 목록」에도 대조표의 「명령 팔레트의 글」에도 두지 않는다(「파일: 파일 열기」와 「실행: 시뮬레이션 실행 시작」은 같은 제목의 AI 조작으로만 설명서에 있다). (2) 메뉴의 항목은 74개인데 「메뉴와 상태 표시줄」 묶음은 메뉴 제목 일곱과 항목 여덟만 적고, 나머지 가운데 설명서 어디에도 영어 짝이 없는 것이 있다(예: 「탭 닫기」/Close tab, 「명령 팔레트」/Command palette, 「왼쪽 영역 열고 닫기」/Toggle left area 등 영역 다섯, 「줄 단위 CSV」/Line CSV(기록 내보내기의 하위 목록), 「중단점 목록」/Breakpoint list). 영어가 기본 화면인데 설명서의 「파일 → 새 문서…」 같은 경로를 영어 화면에서 찾을 짝이 없다. (3) 새 화면 글이 빠졌다: Help 화면의 「스튜디오와 편집기 명령」/Studio and editor commands, 「임베디드 보드 벤치 테스트 스튜디오」, 「버전 {version}」, 환영의 설명 「임베디드 보드의 벤치 테스트를 작성하고…」, 탐색기 구역 머리 (i)의 글 셋(「파일을 펼치면 테스트가 보입니다」 등, `hbs_view_explorer/src/rows.rs:214-235`), 테마 모드 칸의 「One Dark」·「One Light」·「시스템」(System)(`hbs_view_settings/src/view.rs:236-246`), 단추 입체감의 잘못된 값 이유(F7). (4) `:5812`는 「설정 값(`en`, `ko`, `system` 같은 것)은 어느 언어에서나 같습니다」라 하지만 설정 창의 테마 칸은 `system`을 「시스템」/「System」으로, 입체감 칸은 「평평」/「Flat」처럼 언어마다 다르게 보인다. 기대: 목록의 수와 대조표가 지금 등록된 명령과 메뉴·새 화면의 글을 빠짐없이 적는다.

F3 [주요] `docs/architecture/quality-rules.md:128`(3장 FB의 "예외 하나"). 어긴 요구: 추가 1의 2("잘못된 값은 지금의 설정 규칙(ST-6, 2장의 잘못된 모양 설정)대로…기본값으로 그린다"), FB 규칙과 코드의 일치.
   실패 방식: 설정 파일에 `button_depth = "round"`가 있으면 코드는 원문과 이유를 보이고 은은한 그림자로 그린다(`hbs_workspace.md` 27.7: "잘못된 모양 값(6, 7, 8, 10, 12)은…기본값…으로 그리고"). FB의 유일한 예외는 "잘못된 모양 설정(테마 모드, UI·내용 글꼴 크기)"만 들어, 규칙 문서대로 읽으면 설정 12의 기본값 그리기는 금지된 대체 경로(FB)다. 기대: 예외가 설정 12(와 이미 같은 길인 화면 언어 10)를 든다.

F4 [주요] 아이콘의 출처: `docs/spec/ux.md:1244`(9절 [요구] "아이콘은 upstream Lucide에서 가져온다"), `docs/interfaces/hbs_ui.md:135-141`(「아이콘 출처」: Lucide 0.577.0의 `.svg` 20개), `docs/architecture/code-map/app.md:551`("`Icon`의 변형 하나가 `assets/lucide/`의 SVG 파일 하나", "`Icon::ALL`(길이가 `[Self; 20]`…)"). 어긴 요구: 계약 문서가 코드와 같음, 가져온 자산의 출처를 드러냄(AGENTS 4절), ux 9절의 [요구].
   실패 방식: 코드의 `Icon::ALL`은 28개이고(`crates/hbs_ui/src/icons.rs:46`), 그 가운데 8개(`Outline`, `Bench`, `Command`, `Run`, `Results`, `Monitor`, `Conversation`, `More`)는 Lucide가 아니라 `assets/panels/`의 견본 그림이다(`icons.rs:132-139`. `NOTICE.md`의 「Studio panel icons」만 이를 적는다). 화면 기준·키트 계약·코드 지도를 읽은 사람은 상태 표시줄과 패널 머리의 아이콘이 모두 Lucide 원본이고 20개라고 알게 된다. 보고서의 「계약과 다른 점」에도 [요구]와 다른 이 점이 없다. 기대: 세 문서가 자산 두 묶음과 수, 출처를 사실대로 말한다(또는 [요구]와 다른 점을 보고한다).

F5 [주요] 바뀐 동작과 다른 계약 문서의 글. 어긴 요구: 목표 4(바뀐 뷰·조립의 계약 문서), 계약 문서가 코드와 같음.
   실패 방식(곳마다):
   - `docs/interfaces/hbs_view_welcome.md:7·13`: "세 동작은 순서대로 예제 열기, 내 벤치 설정, 폴더 열기다. 그 뒤에 넷째 동작 새 프로젝트", "세 동작 뒤에 선다. 앞의 셋의 차례와 자리…는 그대로다". 코드의 `WelcomeAction::ALL`은 예제, 새 프로젝트, 내 벤치 설정, 폴더 열기다(`hbs_view_welcome/src/lib.rs:21-26`, UIX가 바꿈). 설명서와 기능 사양서 FS-UI-5는 새 차례를 말한다. `ux.md:119`(2.1 「첫 실행」, "넷째 동작 「새 프로젝트」")도 옛 차례다.
   - `docs/interfaces/hbstudio.md:178`(49.3): 왼쪽에 "패널 `탐색`(`hbs_view_explorer::EXPLORER_TITLE`)"을 등록한다고 한다. 코드는 `Panel::localized(EXPLORER_PANEL, "Project", "프로젝트", …)`로 등록한다(`assembly_register.rs:360-375`).
   - `docs/interfaces/hbs_shell.md:380`: "다른 영역의 띠는 계약 4 그대로 이름으로 채운다". 가운데 밖의 영역에는 띠가 없고 패널 머리 하나다(같은 문서 125행). `hbs_shell.md:2002`: 상태 표시줄의 Tab 차례를 "영역 단추, 안전 단추, 선택 단추, 등록 항목"이라 한다. 영역 단추는 없고 차례는 안전 단추, 왼쪽 패널 아이콘, 진단 둘, 등록 항목, 줄·열, 벤치, 고르기 셋, 아래·오른쪽·보조 아이콘이다(`shell_status.rs:21-31`). `hbs_shell.md:127`: "각 패널 아이콘은 이름과 열림 상태를 툴팁으로 보인다". 툴팁은 이름, 키, 영역이 좁을 때의 ` · 공간 부족`이고 열림 상태 글은 없다(`shell_status.rs:86-94`).
   - `docs/interfaces/hbs_view_settings.md:180`: `fault_text_in`의 갈래에 `UnknownDepth`(→ `flat, bevel, soft_shadow, gradient 가운데 하나가 아님`, `hbs_view_settings/src/text.rs:88-97`)가 없다(`UnknownLanguage`도 없다).
   - `docs/interfaces/hbs_workspace.md:2029`: 시험이 "`quality-rules.md` 2의 번호 행 1~11"을 본다고 한다. 시험은 1~12를 본다(`contract27/settings.rs:194`).
   기대: 각 계약 문서가 지금 코드의 차례, 이름, 칸, 글을 말한다.

F6 [주요] 낡은 글꼴·기본값 글: `docs/architecture/dependencies.md:53`(3장 「나중에 정할 후보」의 「한글 글꼴」: "소유자 화면 확인표 뒤…번들하는 글꼴의 라이선스는 5장 목록 밖일 수 있어(예: OFL) 정할 때 소유자가 정한다", 근거로 `ux.md` 10절), `docs/spec/zed-reference.md:273`("hbstudio 쪽…기본값은 Zed와 같은 16과 15다…한글 글리프가 있는 글꼴 조합은 아직 정하지 않았다(ux.md 9절, 10절)"), `zed-reference.md:79`(번들 글꼴과 한글 글리프 → `ux.md` 10절), `zed-reference.md:25`("hbstudio의 설정은 아홉…모양 셋"). 어긴 요구: ADR 0052 「대체하는 기록」("`dependencies.md` 3장의 "한글 글꼴" 후보 줄은 이 기록으로 바뀐다"), 추가 1의 5(바뀐 설정을 말하는 모든 문서), 이 검토 몫의 "UI 16 기본" 낡은 글.
   실패 방식: 같은 커밋에서 `dependencies.md` 자산 표는 IBM Plex Sans KR와 D2Coding(OFL 1.1)을 실었다고 하고 `ux.md` 10절의 글꼴 [미정] 줄은 지워졌는데, 3장은 여전히 한글 글꼴이 정해지지 않은 후보이고 지워진 `ux.md` 10절을 근거로 든다. 범위 안의 Zed 참고서는 hbstudio의 UI 기본이 16이고 글꼴이 미정이며 설정이 아홉이라고 말한다. 기대: 후보 줄이 정한 것으로 바뀌고, 참고서의 hbstudio 쪽 글이 UI 14, 실은 글꼴, 설정 열한 개를 말한다.

F7 [경미] `docs/spec/ux.md`의 남은 곳. 어긴 요구: 추가 1의 5(ux 2·9·11절).
   실패 방식: (1) 2.1 표는 "그 표(설계 10장)에 뷰 크레이트와 단계를 붙인 것"이라 하지만 10장에 더한 행(「제목 표시줄과 메뉴」, 「프로젝트와 패널 전환」, 「슬롯과 다이어그램」)이 없고, 「탐색」(106행, 태그 거르기만), 「다이어그램」(110행, "곧은 사슬과 타임라인"), 「첫 실행」(119행, F5)이 옛 화면이다. (2) 9절 1237행 "[출발점] 간격은 4px의 배수"는 기본 UI 14에서 0.25 rem = 3.5 DIP인 지금 치수(`hbs_ui.md`의 표)와 맞지 않는다. (3) 9절의 "[요구] 글꼴 이름 설정은 두지 않는다. 키트의 글꼴은 코드 상수다"가 지워졌다(ST-3과 판단 4는 그대로다). (4) 11절 1330행 「값의 이유」에 단추 입체감의 이유 `flat, bevel, soft_shadow, gradient 가운데 하나가 아님`이 없다(그 표는 "따옴표 안의 낱말만 이 문서의 것"이라 한다).

F8 [경미] 설계 10장과 기능 사양서. 어긴 요구: 목표 4.
   실패 방식: (1) `docs/design/10-ui.md:30` 「설정」 행은 "기본 One Dark와 화면 글자 14px, 본문 15px, 단추 입체감…, 에이전트 경로, AI 조작의 승인…만"이라 해서 화면 언어와 테마 모드 고르기가 "만"의 목록에서 빠졌고, 「본문 15px」은 `ux.md` 9절의 "본문은 1rem"(UI 14)과 같은 낱말로 다른 크기(내용 글꼴 15)를 가리킨다. (2) `docs/spec/functional-spec.md:1551`이 EDT-11의 제외를 "단계의 범용 표 편집기, 사용자 지정 pane 분할, 키맵 편집기"로 고쳐 적었는데 `requirements.md:181`과 설계 13장의 EDT-11은 "표 보기, pane 분할, 키맵 편집기"다. 규범이 아닌 지도가 요구의 글을 다르게 옮긴다(아래 계약의 문제 2). (3) `functional-spec.md:779`는 `.hbt` 탭의 하위 보기를 "원문 / 단계 / 다이어그램"으로만 적어 같은 띠의 CSV가 빠졌다.

F9 [경미] 설명서의 그 밖의 곳. 어긴 요구: 추가 1의 5, 정직성 2절의 1.
   실패 방식: (1) `docs/manual/README.md:5116` 「내용 글꼴 크기」의 뜻을 "원문·코드 등 고정폭 내용의 D2Coding 글꼴"이라 하지만, 이 크기는 IBM Plex Sans KR로 그리는 목록·표·트리 행, 툴팁, 값 칸도 정한다(`hbs_ui/src/list.rs:270`, `table.rs:481`, `tree.rs:952`, `text_input.rs:419`). 사용자가 이 값을 바꾸면 설명에 없는 곳의 글이 바뀐다. (2) `:881` 창 레인 칸의 "한 번에 다섯 행까지 보입니다"를 지웠는데 코드는 그대로 다섯 행이다(`hbs_view_steps/src/view.rs:102`의 `LANE_ROWS`). (3) `:5820-5824`의 영역 이름 「좌측」·「중앙」·「우측」·「하단」·「보조」를 "보기 메뉴…에서 쓰는" 이름이라 하지만 보기 메뉴는 「왼쪽 영역 열고 닫기」 꼴을 쓰고 `Region::label_in`을 부르는 곳이 없다. `:5857-5858`의 「열림」·「닫힘」도 지금 화면에 그리는 곳이 없다(아이콘 툴팁의 ` · 공간 부족`만 남았다). (4) `:580`의 DUT 프로필 구역은 펼치면 "역할과 시뮬레이션 모델"이 보인다고 하나 코드는 역할의 타입도 보인다(UIX-B 「문서 몫」의 "역할·타입·시뮬레이션·오류", ADR 0053 결정 5). `ux.md:343`과 FS-EDT-10도 같다. (5) 절 제목 「앱 메뉴」(`:299`)와 「영역 단추」(`:353`)는 남았고 내용은 메뉴 막대 일곱과 패널 아이콘이다. (6) 「사진에 대해」(`:108`)에서 "사진의 단추 모양으로 켜짐과 꺼짐을 판단하지 마세요"가 지워졌는데 사진(5단계 판)은 꺼진 단추를 켜진 모양으로 그린 판이고 없어진 [메뉴] 단추와 영역 탭 줄을 보인다.

## 계약의 문제

1. 대화를 오른쪽 영역에 두어 명령 패널과 한 영역을 나누게 한 것은 `hbstudio.md` FX-AI의 FR-UXB-24("대화나 검토를 보는 동안 명령 도움말과 인자 폼이 보인다", 판정 96)와 `ux.md` 1절 [출발점]을 뒤집는다. 확정 설계안 `design.md`(UC-11, 상태 표시줄 범례)는 대화를 오른쪽에 그렸다. 어느 쪽을 계약으로 할지 주도 세션이 정하고, 설계 10장(보호 경로)과 `ux.md`를 그에 맞춰야 한다(F1). 설계 16장 1543행("보조 영역의 AI 대화")도 같은 사실을 말한다(범위 밖).
2. ADR 0053 결정 8의 CSV 표 보기와 요구 EDT-11·설계 13장의 제외 "표 보기"가 글로 부딪친다. 기능 사양서가 제외를 "단계의 범용 표 편집기"로 고쳐 옮겼다(F8). 요구와 13장의 글을 어떻게 읽을지는 주도 세션의 결정이다.
3. 상태 표시줄의 패널 아이콘 여덟이 Lucide가 아니라 견본에서 옮긴 그림이다. `ux.md` 9절 [요구](Lucide에서 가져온다)를 바꿀지, 아이콘을 Lucide로 바꿀지 주도 세션이 정해야 한다(F4).
4. `quality-rules.md` ST-3, `hbs_ui.md`, `NOTICE.md`, 기능 사양서가 ADR 0053을 글로 가리키는데 그 파일은 g1 가지(f67aa0a에서 시작)에 없고 main(`8f8ff0f`)에만 있다. 병합 뒤에는 맞다.

## 확인하지 못한 것

- NOTICE의 D2Coding 출처 URL(`github.com/naver/d2-coding-font/releases/tag/VER1.4.0`)이 지시가 허용한 `naver/d2codingfont` 저장소의 배포물인지, 그 판이 있는지는 바깥 네트워크를 쓰지 않아 확인하지 못했다. 바이트 수와 SHA-256은 저장소의 파일과 같다.
- 찍은 그림(`target/uix/shots/`, `target/uix/manual/`)은 보지 않았다(화면을 읽는 도구 금지). 설명서 사진 후보와 화면의 실제 모양은 소유자 확인 필요.
- `hbs_view_steps.md`의 "트리 아래의 레인 칸"(72·206행)이 새 슬롯 배치(Slots·Timeline·Rows·Details)에서 어디인지는 코드를 끝까지 읽지 않아 판정하지 못했다.
- 링크와 앵커는 gate의 links 단계 결과를 믿었다. cargo와 gate는 돌리지 않았다.
- 코드의 차이(문서 밖)는 이 몫이 아니라 보지 않았다.

REVIEW UIX-4 82a541f18705ed173c94da54e8363be642b70226 verdict=수정 필요
