# S1-Z1 검토
- reviewed_commit: f861b00d55b7c75f85f0095c9a660ba29b859412 | base: 93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc | verdict: PASS

## 수행한 검증

- 수정 회차다. `AGENTS.md`(Instruction-Rev 14), `brief.md`, `scope.txt`, `fix.md`(reviewed_commit 67bfd62), 앞 회차의 `review.md`를 읽었다. `report.md`는 앞 회차의 것 그대로다("확인하지 못한 것").
- `git diff 67bfd62..f861b00`(+768 −363)와 `git diff 93adee5...f861b00`(+904 −7)을 끝까지 읽었다. 고친 파일은 `docs/spec/zed-reference.md` 하나이고 scope의 `path`와 맞다. 보호 경로 변경 없음. 가지는 `pkg/S1-Z1`, 작업 트리는 깨끗하고, 커밋 메시지는 `S1-Z1: ...` 꼴이다.
- 절 번호: 기준 커밋과 검토 커밋의 `##`~`####` 제목 목록을 견줬다. 0~7절의 제목은 한 글자도 다르지 않고 8~11절이 끝에 붙었다. 다른 문서가 인용하는 절(1.1절 표의 2.2~4.5, 6.1)은 그대로 있다.
- 상대 링크: `git ls-files '*.md'`에서 `legacy/`를 뺀 49개 파일의 `[글](대상)`을 임시 스크립트로 검사했다(코드 블록과 코드 글 제외). 링크 350개 중 없는 파일 0, 제목 조각 11개 중 맞지 않는 것 0.
- 훑기: `tools/policy/names.json`의 낱말 16개를 본문 그대로와 공백을 한 칸으로 줄인 본문에 대조했다(0건). BOM, CR, NUL이 없고 LF로 끝난다. 사용자 폴더 경로, IP 주소, COM 포트 꼴이 없다. gate와 cargo는 돌리지 않았다(9절 3).
- 고정 커밋 자료와의 대조. cargo의 git 체크아웃(HEAD가 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`인 것을 확인)에서 `assets/keymaps/default-windows.json`, `docs/README.md`, `docs/src/`의 Markdown만 열었다. 크레이트 소스와 다른 키맵 파일은 열지 않았다.
  - "Windows 기본 키" 표 셋(8.12, 9.9, 10.7절)의 모든 묶음 222개를 키맵 파일과 기계로 대조했다: 줄, 키, 동작, 인자, 문맥(그 줄을 담은 묶음의 `context`). 불일치 0.
  - 표에 있는 동작의 다른 묶음을 키맵 전체에서 뽑았다. 표에 없는 것은 다른 화면의 문맥(터미널, 프로젝트 패널, 에이전트, git, 설정 창, 디버거 hover 등)이고, 본문의 "이 표에 없는 묶음"이 그 일부를 적는다. 예외는 F5.
  - 본문이 "묶음이 없다"고 적은 동작 45개(문단 단위 이동, 줄 끝까지 지우기, `search::CycleMode`, `buffer_search::UseSelectionForFind`, 반 쪽 스크롤, `workspace::FormatAndSave`, `pane::TogglePreviewTab`, 데리고 분할 넷, `pane::JoinAll` 등)가 Windows 키맵에 하나도 없다.
  - 글에 적은 키맵 줄 60여 개(8.1절의 사이트 표기 표, 8.6절 프로젝트 패널·터미널, 8.12절 "같은 키의 다른 묶음", 9.2·9.5·9.9절의 다른 문맥, 10.6절 picker)를 열어 키, 동작, 문맥을 확인했다. 모두 맞다.
  - 8~10절 설정 표의 행 56개와 글의 "설정 문서 N행" 인용 61개를 `reference/all-settings.md`의 그 줄과 대조했다(설정 이름, 기본값, 설명). 모두 맞다.
  - 8~11절의 `Z:docs/...:줄` 인용 93개(key-bindings, multibuffers, vim, getting-started, troubleshooting, terminal, tab-switcher, project-panel, json, extensions/languages, glossary, visual-customization, migrate/vs-code 등)를 그 줄과 대조했다. 인용문과 [W], [Linux], [예시] 표시가 원문과 맞다.
- 문서 사이트 대조. 2026-11-20에 `https://zed.dev/docs/` 아래의 Markdown 쪽 22개, `all-actions.md`, `theme/plugins.js`를 일반 User-Agent로 받았다(사본은 이 검토 세션의 임시 폴더). 그 밖의 주소는 열지 않았다.
  - 22쪽에서 `{#kb 동작}` 자리를 차례로 맞춰 사이트의 둘째 값과 Windows 키맵을 견줬다. 8.1절 표의 넷(`editor::Format`, `editor::FormatSelections`, `menu::Confirm`, `editor::ToggleComments`)의 사이트 값과 키맵 값이 표와 같다. 나머지 동작은 둘째 값이 키맵에 있다. 분류의 문제는 F4.
  - 8.1절의 판 차이(`file_finder.prefill_query_from_selection`의 기본값, Git Dates 절, `title_bar.show`, Project Bookmarks 절)를 확인했다.
  - `D:all-actions`의 설명 30여 개(`editor::LineUp`·`MoveUp`, `editor::Tab`, `command_palette::RemoveSelected`의 빈 설명, `picker::ConfirmInput`, `menu::Restart`, `workspace::ToggleEditorZoom`, `workspace::ClearNavigationHistory` 등)가 원문과 맞다.
  - `plugins.js`가 macOS·iOS가 아니면 둘째 값을 보이고 그 값을 linux 키라고 부른다는 8.1절의 서술이 맞다.
- hbstudio를 말하는 문장(8.2 여러 커서, 8.11 "hbstudio 쪽", 9.7, 10.5, 5절의 새 행, 6.1절의 "넘어가는 곳" 칸, 11절)을 ux.md 1·2.1·4·7.1·12절, `quality-rules.md` WU-5~WU-7, `interfaces.md` 3.2절의 계약 46, `hbs_ui.md`의 "gpui 근거와 확인 범위"와 대조했다. 모두 그 문서의 요약이고 새 동작을 정하지 않는다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1. 에디터 절 | 충족 | 8.2(글자·낱말·subword·줄·문단·쪽·문서 단위의 이동과 선택), 8.3(여러 줄 들여쓰기·내어쓰기), 8.4(줄 주석, 선택이 없을 때의 대상), 8.5, 8.6(선택 없을 때는 확인하지 못함으로 6.1절에), 8.7(여는 키, 다음·이전, 옵션, 닫기), 8.8, 8.9, 8.10. Windows 키는 8.12절 표에 있고 줄 단위로 맞다 |
| 2. 문서 탭 절 | 충족 | 9.2(열기·닫기), 9.3(전환), 9.4(저장 안 된 표시, 닫을 때의 확인), 9.5(preview), 9.6(순서, 닫힌 탭 다시 열기), 9.7(분할). 키는 9.9절 표 |
| 3. 명령 팔레트 절 | 충족 | 10.1~10.5. fix.md의 계약의 문제 4에 따라 10.6절(picker의 이동·고르기·닫기의 키와 문맥, 검색 글자와 목록)을 더했다. 키는 10.7절 표 |
| 4. 확인하지 못한 것을 6.1절에 | 충족 | 본문 절마다의 "확인하지 못한 것" 항목(8.1~8.12, 9.2, 9.4, 9.6, 9.8, 10.2~10.6)이 6.1절 표의 31줄에 모두 있다. "넘어가는 곳"은 ux.md 절, 소유자 화면 확인표, 주도 세션이다 |
| 5. 대응 표 | 충족 | 11절: ux.md 4절의 위젯 몫 여섯 묶음(9줄), 2.1절의 문서 탭 줄(4줄), 명령 팔레트 줄(1줄). 근거 없음은 IME와 저장 안 된 표시. 주석 줄은 문서의 글을 근거로 든다 |
| 6. 인용, 링크, gate | gate만 확인하지 못함 | 절 번호와 인용, 상대 링크는 확인했다. 이번 커밋의 gate 결과는 보고서가 없어 확인하지 못했다 |
| 7. hbstudio 동작을 새로 정하지 않음 | 충족 | "수행한 검증"의 마지막 항목 |

## 결함

fix.md의 결함:

- F1 해결. 8.4절이 `Z:docs/src/languages/json.md:24`의 문장을 [Linux] 표시와 함께 옮기고, 대상("지금 줄이나 선택")과 `ctrl-/`가 Windows 키맵의 두 키 가운데 하나라는 것, 사이트 표기(`ctrl-k ctrl-c`)와 문서의 글이 적는 키가 다르다는 것을 적는다. 6.1절의 줄 주석 행과 11절의 주석 줄은 그 두 가지를 근거 없음으로 적지 않는다. 원문과 키맵 562~563행을 열어 확인했다.
- F2 해결. 앞 검토가 나열한 항목은 키맵에서 키를 찾아 표로 옮겼거나(찾기 막대의 옵션, 새 줄, 탭 번호, 저장 계열, 순서 바꾸기, pane 동작 등) 6.1절의 행이 되었다(이력의 상한, 줄 번호의 정렬, 스크롤 세부, 실행 뒤의 포커스 등). 본문의 "확인하지 못한 것" 항목 가운데 6.1절에 없는 것은 없다.
- F3 해결. [macOS] 표시가 없어졌다. 8.1절의 "VS Code 이전 안내의 키 표" 항목이 그 표가 OS를 적지 않는다는 사실과 그래서 그 키를 쓰지 않는다는 것을 적고, 본문은 그 표의 키를 근거로 쓰지 않는다. 인용한 예(`Cmd + W`, `Cmd + Opt + Arrow`, `Cmd + Ctrl + Up/Down`, `Cmd + K, Arrow Keys`)가 `Z:docs/src/migrate/vs-code.md:207-242`와 맞다.

이번 회차에서 본 것:

F4 [경미] `docs/spec/zed-reference.md` 873~882행(8.1절의 사이트 표기 표와 그 뒤 항목). 수용 기준 1(키의 근거), `AGENTS.md` 2절 1.
   실패 방식: 873행은 "사이트의 둘째 값이 Windows 키맵과 다른 것은 아래 넷"이라고 하고 880행에 `editor::ToggleComments`(사이트 값 `ctrl-k ctrl-c`)를 넣는다. 그런데 `ctrl-k ctrl-c`는 Windows 키맵 563행에서 같은 문맥(`Editor`)의 그 동작의 키이고, 같은 행의 셀도 그렇게 적는다. 882행은 "둘째 값이 Windows 키맵의 키 가운데 하나와 같았다"를 같은 쪽의 기준으로 쓰므로, 그 기준이면 ToggleComments는 같은 쪽이다. 873행만 읽은 사람은 사이트가 보인 `ctrl-k ctrl-c`가 Windows 키가 아니라고 받아들인다. 기대: 표에 넣는 기준과 882행의 기준이 하나이고, ToggleComments가 그 기준대로 분류된다.

F5 [경미] 1171행(8.12절 표의 범위 문장)과 1252, 1257행(`editor::ToggleFoldAll`, `text_finder::Toggle`의 행). 수용 기준 1, fix.md의 계약의 문제 3(이 표만이 키 검사의 기준).
   실패 방식: 1171행은 표가 8.2~8.11절이 다루는 동작의 묶음만 싣는다고 하지만, 두 동작은 8.7절의 동작 표와 글 어디에도 없다(막대 문맥의 묶음을 통째로 옮긴 것으로 보인다). 게다가 `text_finder::Toggle`은 막대 문맥의 묶음(키맵 421행)만 실리고 같은 키의 편집기 문맥 묶음(`ctrl-alt-f`, `Editor && mode == full`, 키맵 144행)은 표에도 "같은 키의 다른 묶음"에도 없다. 이 표를 기준으로 키 시험을 쓰는 사람은 설명 없는 두 동작의 키를 기준으로 받고, `ctrl-alt-f`의 묶음을 반만 본다. 기대: 표의 행이 1171행이 말하는 범위와 맞는다.

F6 [경미] 1281~1288행(8.12절의 "같은 키의 다른 묶음"). 수용 기준 1.
   실패 방식: 목록은 표의 키가 `Editor` 계열 문맥에서 다른 동작에 묶인 것을 적는다(`editor::ContextMenu*` 894~898행, `editor::ConfirmCompletion` 842행 등). 같은 성격인데 빠진 것이 있다: `up`·`down` → `editor::SignatureHelpPrevious`·`SignatureHelpNext`(`Editor && showing_signature_help && !showing_completions`, 키맵 905·906행), `shift-enter` → `editor::ConfirmCompletionReplace`(`Editor && showing_completions`, 843행), `alt-l` → `editor::AcceptEditPrediction`(`Editor && edit_prediction`, 870행). 이 목록으로 편집 키와 겹치는 묶음을 고르는 사람은 이 셋을 모른다. 기대: 목록이 그 범위에서 빠짐없거나, 일부만 든다고 적는다.

## 계약의 문제

1. ux.md 7.1절은 "키 배치는 Zed의 Windows 기본값과 같다(참고서 §2.11)"라고 2.11절만 가리킨다. 이 꾸러미 뒤로 에디터, 탭, 팔레트의 Windows 기본 키는 8.12, 9.9, 10.7절에 있다(참고서 1.1절의 키 표 행은 이미 그렇게 적는다). ux.md는 이 꾸러미의 범위 밖이고, fix.md가 ux.md의 정리를 주도 세션의 몫으로 두었으므로 알리기만 한다.

## 확인하지 못한 것

- 이번 커밋(f861b00)의 핵심 gate 결과. 꾸러미 폴더의 `report.md`는 앞 회차(커밋 67bfd62)의 것이고 이번 회차의 보고(결함마다 한 일, gate 출력)가 없다. 검토도 gate를 돌리지 않았다.
- 8.1절의 "사이트 22쪽 가운데 19쪽은 글이 같다"는 판단. 다른 세 쪽의 차이는 확인했지만 19쪽 전부를 글 단위로 견주지는 않았다.
- 6.1절에 모은 것(실제로 도는 묶음, 인자의 뜻, 저장 안 된 표시 등)은 문서와 키맵에 없다는 것만 확인했다. Zed를 실행하지 않았다.
- 문서 사이트와 v1.28.1 문서의 `all-actions` 설명이 같은지(고정 커밋에는 목록이 없다. 참고서도 확인하지 못함으로 둔다).
