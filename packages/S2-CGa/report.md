# S2-CGa 보고
- rev: 14 | package: S2-CGa | status: done
- branch: pkg/S2-CGa | commit: 70ef201f16c9a9b93a51d9ef3a6a7f0b715e276a | gate: PASS

이 꾸러미는 행마다 에이전트 하나가 한다(brief.md의 "보고"). 이 파일은 행 1을 닫은 에이전트가 만들었고 행 2(마지막 행)를 닫은 에이전트가 소절, 꾸러미 전체의 수용 기준 대조, 머리를 더하고 고쳤다. 위의 커밋과 gate는 행 2의 것이다. 행 0(`9ff62fde0efe754aee58e9ed702139499cc6eb93`: 비계, `hbs_shell`의 serde 의존, 결정 5절의 출처 줄과 `allow` 이유)의 소절은 없다.

## 변경 요약

### 행 1

- 커밋: `dbde81f9f7b8abf6047995ae152d1e6d24b2be75` (가지 `pkg/S2-CGa`, 행 0 `9ff62fde0efe754aee58e9ed702139499cc6eb93` 위). 핵심 gate PASS.
- 맡은 경로: `crates/hbs_ui/**`, `crates/hbs_shell/src/shell.rs`와 `shell_tabs.rs`(G-13의 두 구조 분해만), `docs/interfaces/hbs_ui.md`.

**한 일.**

1. 계약 28 키트 몫의 표면(`hbs_ui.md` 28.1). `src/editor/decorations.rs`: `TokenKind`(여섯), `TokenSpan`, `MarkStyle`(넷), `Mark`, `MarkSegment`, `Decorations`(접근자 넷), 상수 셋. `src/editor/completion.rs`: `MenuItem`, `MenuPurpose`, `EditorMenu`, `MenuAction`, `MENU_ITEMS_MAX`, `COMPLETION_KEYMAP`(7줄), `LANGUAGE_KEYMAP`(4줄), 고정 문구 셋. `src/editor/mod.rs`: `LineMove`와 `EditRequest::line_move`, `EditorAction`의 넷, `EditorError`의 여덟(`NotInThisStage` 포함, 글 `이 단계에 없음`), `EditorEvent`의 넷, 프레임 타입 다섯과 `EditorFrame`의 새 필드 다섯, `set_options`, `set_decorations`, `set_menu`, `menu`.
2. 동작하는 본문: `Decorations::new`(검사 네 단계, 표시의 줄 조각, `Send + Sync`), `MoveLines` 요청의 `line_move`(`rules::move_lines`), 언어 키 넷의 키 보호(`install_text_input_keymap`)와 키 연결(`text_key_down`), `TabSelected::changed`(지금 보내는 사건은 모두 `true`).
3. 단계 표지(계획 G-1): `set_decorations`, `set_menu`는 `Err(NotInThisStage)`, `set_options`는 옵션을 그대로 두고 `Rejected(NotInThisStage)`, 네 동작은 `perform`이 `Err(NotInThisStage)`이고 키는 `Rejected(NotInThisStage)`. 목록은 `hbs_ui.md` 28.16. 이 자리를 보는 시험은 S2-G1이 다시 쓸 `tests/decorations/mod.rs`, `tests/completion/mod.rs`에 두었다(1단계의 `tests/editor/mod.rs`와 같은 방식). `tests/surface/contract28.rs`는 S2-G1 뒤에도 참인 것만 본다.
4. G-13의 자리: `TabSelected` 여섯(셸 둘, `tests/tabs/mod.rs` 셋, `tests/surface/kit.rs` 하나), `EditRequest` 넷(`editor/mod.rs`의 `send`, `fixtures/cases.rs`의 `request`, `tests/editor/ime.rs`, `tests/fixture/editor.rs`).
5. fixture `src/fixtures/completion.rs`(행 0이 만든 파일): `expected_completion_keymap()`, `expected_language_keymap()`(근거 타입 `SiteEvidence`: 참고서의 표, 동작, 문맥, 출처 표시, 또는 우리가 정함과 키가 "확인하지 못함"인 참고서 줄), `expected_contract28_strings()`.
6. 시험. `tests/fixture/contract28.rs`: 두 키 표의 사본·근거 시험(참고서 §12.6, §13.7을 `include_str!`로 읽음), 문구·상한 사본, `낡음`이 `ux.md` 3절 신선도 낱말인가, 메뉴 키는 모두 `EDITOR_KEYMAP`의 키, 언어 키는 편집기·찾기 막대·`ux.md` 7.1에 없음. `tests/surface/contract28.rs`: 값 타입, `Decorations::new`의 검사마다·줄 조각·차례·조각 상한(정확히 상한은 받고 하나 더는 거부)·`Send`, 줄 옮기기의 행, 언어 키 보호, 확인할 것 4의 탐침 넷, 확인할 것 7의 측정.
7. `docs/interfaces/hbs_ui.md`: 새 절 "계약 28 추가 (키트 몫)" 28.1~28.17(표면, 보장, 가정하면 안 되는 것, 호출자의 의무, 두 키 표와 근거, 사례 목록, 출처, 이 단계의 자리, 계획과 다른 곳, 요청). 앞 절은 머리 문단, 표면 표의 두 줄, 46.15의 첫 줄, 46.20의 `TabSelected` 줄만 고쳤다.
8. `crates/hbs_ui/NOTICE.md`: 새 시험 파일 셋의 gpui 출처 줄.

**확인할 것 4 (편집기 안의 완성 메뉴): 성립한다.** 탐침 넷(`probe_a_menu_*`, `probe_a_press_*`)이 편집기 뿌리처럼 자식을 자르는 상자 안의 편집기와, 그 상자의 자식인 `deferred(anchored().attach(caret_bounds, BottomLeft).snap_to_window())` 안의 `uniform_list` 200항목으로 확인했다: 캐럿 줄 바로 아래(±1 px), 자르는 상자 밖으로 이어지며 창의 content mask 아래에서 그려짐, 아래 자리가 없으면 캐럿 줄 바로 위, 오른쪽 끝에서는 창 안으로 밀림, 프레임마다 만드는 항목은 보이는 줄과 재기용 줄뿐(가장 큰 번호 < 10), 글 위의 항목을 누르면 항목이 받고 캐럿은 그대로이며 포커스는 편집기에 남음. 메뉴가 쓰는 키트 파일은 `src/editor/completion.rs`, `element.rs`, `mod.rs`이고 `src/editor/**` 밖에서 바꿀 파일은 없다(`hbs_ui.md` 28.13). S2-G1의 범위에 더할 키트 파일은 없다.

**확인할 것 7 (`Tree::set_rows`에 50 000행): 측정값.** 시험 `probe_tree_set_rows_takes_50_000_rows_and_reports_its_time`. 행은 탐색 화면 모양(폴더 50 × 하위 폴더 9 × 파일 110, 경로 모양 식별, 모든 폴더 펼침)이고, 행 묶음을 만든 뒤 시계를 켜서 `set_rows` 호출 하나(모든 행의 검사, 식별 색인, 바뀌는 행의 버림, `notify`)를 7번 쟀다.

| 실행 | 빌드 | 부하 | 최소 | 중앙 | 최대 |
|---|---|---|---|---|---|
| 시험 하나만, `--test-threads 1`, 1회째 | test 프로필(최적화 없음, `opt-level` 0) | 이 worktree의 다른 빌드 없음. 다른 worktree의 빌드는 통제하지 않음 | 22.4 ms | 22.7 ms | 27.3 ms |
| 같은 것, 2회째 | 같음 | 같음 | 22.4 ms | 23.6 ms | 27.2 ms |
| 계약 28 surface 시험 16개와 함께(병렬) | 같음 | 같은 시험 실행의 다른 시험이 동시에 돎 | 22.4 ms | 24.5 ms | 26.2 ms |

- gpui 시험 플랫폼의 값이고 Windows 창이나 최적화 빌드의 값이 아니다. 최적화 빌드는 재지 않았다(gpui 전체를 release로 빌드해야 하고 공유 빌드 자리를 오래 쥔다). 필요하면 `.\tools\cargo.ps1 test -p hbs_ui --all-features --release --test hbs_ui '--' probe_tree --nocapture --test-threads 1`이 같은 시험으로 잰다.
- OD-46의 기준(전경 검사 1 ms 아래)과 견주면 test 프로필에서 약 22배다.

**계획과 달라진 곳과 이유** (`hbs_ui.md` 28.17에도 적었다).

1. `MenuAction`의 `PageDown`, `PageUp` 대신 `Last`, `First`. 참고서 §12.6이 `pageup`/`pagedown`을 `editor::ContextMenuFirst`/`ContextMenuLast`에 묶는다. 한 쪽 넘김의 근거 줄이 없다.
2. `EditorError::InvalidMark { index }`를 더했다. 계획의 `InvalidSpan { index }` 하나로는 번호가 토큰 목록의 것인지 표시 목록의 것인지 알 수 없다.
3. 줄 조각의 수도 `DECORATION_SPANS_MAX`로 묶었다(`TooManySpans`). 표시마다 모든 줄에 걸칠 수 있어 조각 수가 표시 수로 묶이지 않는다.
4. `EditorError::EmptyMenu`(항목 없는 메뉴를 거부)와 `NoFixUnderCaret`(계획 5.2의 8 "with none it emits `Rejected` with a reason"의 이유)을 더했다.
5. `LANGUAGE_KEYMAP`을 따로 두었다. 네 동작의 키를 둘 상수가 계획에 없고, `EDITOR_KEYMAP`(56줄)에 더하면 계약 46의 사본 시험과 46.6의 표가 바뀐다(G-13 밖). 키: `ctrl-space`(§12.6), `ctrl-.`(§13.7 `editor::ToggleCodeActions`), `f8`/`shift-f8`(우리가 정함: 결정 6절. §13.7이 키를 확인하지 못함).
6. `COMPLETION_KEYMAP`의 `tab` → `Accept`(§12.5의 글 "tab이나 enter로 받는다" [사이트 표기]), `escape` → `Dismiss`(우리가 정함, 결정 6절).
7. 줄 옮기기의 행(`line_move`)은 계획 10.2가 S2-G1에 준 일이지만 행 1이 본문을 썼다. 계약 46의 `editor_cases()`는 요청 전체를 견주고 wave 꾸러미는 fixture를 고칠 수 없다. 행을 `None`인 자리로 두면 S2-G1은 그 사례를 깨지 않고는 채울 수 없고, fixture에 `Some`을 적고 본문을 비우면 행 1의 gate가 깨진다. 그래서 `fixtures/cases.rs`의 줄 옮기기 사례 가운데 요청이 있는 열둘에 행을 적었다(도우미 `mv`). G-13은 이 줄들을 적지 않았다.
8. G-13이 적지 않은 자리 하나 더: `examples/gallery/editor.rs`의 사건 `match`(모든 갈래를 적은 `match`라 새 사건 넷의 갈래가 없으면 컴파일되지 않는다). 그 쪽은 메뉴와 장식이 없어 아무것도 하지 않는 갈래를 더했다.
9. `Decorations`의 접근자 넷과 `MarkSegment`, `TokenKind::ALL`, `MarkStyle::ALL`, 프레임 타입의 세부(`EditorMarkFrame::bounds`, `MarkMessageFrame::mark`, `EditorMenuFrame::purpose`, `EditorMenuRowFrame`)를 더했다. 계약 시험이 줄 조각을 보려면 접근자가 필요하다.
10. 결정 5절의 둘째(보이는 영역이 0인 동안의 `EditorFrame`)는 `hbs_ui.md` 28.4에서 "그린 것이 없다고 기록한다"로 정하고 고치는 일은 S2-G1(`element.rs`)에 두었다. 1단계 시험은 그 기록을 보지 않는다.
11. 하지 못한 것: 테마 토큰 여섯(`Token::SyntaxKeyword` 등)과 `ux.md` 9절의 값 행. 아래 요청 1.

**주도 세션에 넘길 요청.**

1. **구문 색의 값(막힘, S2-G1 전에 필요).** 계획 5.5는 새 테마 토큰을 "주도 세션이 `ux.md` 9절에 행을 더한 뒤" 기존 테마 시험으로 본다고 했고 10.1은 그 행을 S2-CGa의 base에 요구했다. 지금 main의 `ux.md` 9절에는 `syntax` 값이 없고 참고서 §2.2에도 없다(`ux.md` 10의 [미정]). `theme.rs`의 시험이 표의 모든 행과 `Token`의 수를 견주므로 토큰과 행이 한 커밋에 들어와야 하는데(`ux.md` 9절의 문장), `ux.md`는 이 꾸러미의 범위 밖이다. 그래서 행 1은 `Token`을 넓히지 않았다. 필요한 것: 값(참고서 §2.2에 먼저)과, `ux.md` 9절과 `crates/hbs_ui/src/theme.rs`를 한 커밋에서 고치는 꾸러미(S2-G1의 범위에 `ux.md`를 넣거나 따로 작은 꾸러미). 그 전에는 S2-G1이 `frame().tokens`의 토큰으로 칠할 색이 없다.
2. **OD-46.** 위 측정값으로 정해 주기 바란다.
3. **`ux.md`에 적을 것**(문서 꾸러미): 28.4의 아이콘(`Error`/`Warning`/`Info`는 같은 이름의 키트 아이콘, `Hint`는 `Icon::Info`, 낡음은 `Icon::Refresh`, 메뉴의 `note`는 `Icon::Warning`)을 3절에. 28.15의 차이(띠, `pageup`/`pagedown`, 없는 것)와 우리가 정한 키 셋(`escape`, `f8`, `shift-f8`)·트리거 집합·메뉴의 돎·빠른 수정 메뉴의 닫힘을 4.1과 4.8에. `ux.md` 10의 "완성 메뉴, 다음·이전 진단, 빠른 수정의 키" 줄을 닫는 일.
4. **받아들일지 정할 읽기**: 트리거 집합의 "이름 글자"를 키트의 낱말 글자(46.5)로 읽었다(위젯은 언어를 모른다). 항목 없는 메뉴는 거부(`EmptyMenu`). 다음·이전 메뉴 항목은 끝에서 돈다(키트 `Menu`와 같다). 빠른 수정 메뉴는 친 글자에 닫힌다.
5. **행 2에 남기는 것**: 셸의 `center_selected`는 지금 `changed`를 보지 않는다(구조 분해만 고쳤다). S2-G1이 다시 누름을 보내기 시작하면 셸은 같은 탭에 `make_active`를 다시 부른다. 그 처리는 계약 48(행 2, S2-G4)의 몫이다.

### 행 2

- 커밋: `70ef201f16c9a9b93a51d9ef3a6a7f0b715e276a` (가지 `pkg/S2-CGa`, 행 1 `dbde81f9f7b8abf6047995ae152d1e6d24b2be75` 위). 핵심 gate PASS(아래 "gate 출력").
- 맡은 경로: `crates/hbs_shell/**`(src, tests), `docs/interfaces/hbs_shell.md`. 그 밖의 파일은 고치지 않았다. 매니페스트와 `Cargo.lock`은 행 0의 것 그대로다.

**한 일.**

1. 계약 48의 표면(`hbs_shell.md` 48.2). 새 파일 `src/finder.rs`(`FinderId`, `FinderItem`, `FinderSpec`, `FinderEvent`, `FILE_FINDER`, `FINDER_RESULTS_MAX`, `FINDER_FOREGROUND_MAX`, `FINDER_MORE`), `src/window_close.rs`(`CLOSE_WINDOW_*` 넷, `close_window_message`, `WindowEvent`, `CloseCancel`), `src/prompt.rs`(`PromptEvent`), `src/notice.rs`(`ShellNotice`). `keymap.rs`: `ShellAction`에 `ToggleFileFinder`, `OpenSettings`, `KEYMAP` 열두 줄(`ctrl-p`, `ctrl-,`). `command.rs`: `SETTINGS_OPEN`, `ShellError`에 `ClosePending`, `FinderNotShown(FinderId)`, `NotInThisStage`. `shell.rs`: `ShellOverlay`에 `Finder { id }`, `CloseWindowConfirm`, `Prompt { id }`, 두 키를 받는 곳, `EventEmitter<ShellNotice>`. `shell_finder.rs`, `shell_window.rs`, `shell_prompt.rs`(행 0의 빈 자식 모듈): `open_finder`, `set_finder_items`, `finder`, `request_close_window`, `report_saved`, `report_save_failed`, `open_prompt`과 사건 셋의 `EventEmitter`.
2. 동작하는 본문(48.16): `close_window_message`, 배치의 글 `layout_to_text`와 `layout_from_text`(`LayoutTextError`, `LAYOUT_TEXT_EXCERPT_MAX`; 판을 먼저 읽고, 판 1의 파생 구조에 `deny_unknown_fields`로 읽고, 발췌를 단다), `FinderId::new`, 두 키(층이 없으면 등록한 쪽의 명령 `FILE_FINDER`, `SETTINGS_OPEN`을 `run_command`처럼 돌리고 그 밖에는 아무 일도 없음, `shell_palette.rs`의 `command_key`), 팔레트 검색 칸의 `Rejected`, `RenderFailed`를 `ShellNotice`로(1단계에는 버렸다), `report_saved`와 `report_save_failed`의 id 검사(걸린 닫기가 아직 없으므로 아무것도 바꾸지 않음), `TabError::OverlayOpen`과 `ShellError::OverlayOpen`의 글을 어느 층이든 말하게.
3. 단계 표지(계획 G-1): `open_finder`, `set_finder_items`, `open_prompt`, `request_close_window`는 `Err(NotInThisStage)`이고 아무것도 바꾸지 않는다. `finder()`는 `None`. 그 표지를 보는 시험은 S2-G4가 다시 쓸 `tests/finder`, `tests/window`, `tests/prompt`에만 두었다(G-16). `surface`와 `fixture`는 단계 끝에도 참인 것만 본다.
4. 다시 누름(48.9): 셸의 `center_selected`는 1단계 그대로 `changed`를 보지 않고, 다시 누름도 누름으로 처리한다(문서 탭이면 `Activated`를 다시 보내고 그 보기로 포커스, 등록 패널이면 포커스 그대로). 행 1의 요청 5에 대한 답이다. 소스 안 시험 둘(`shell_tests.rs`)이 가운데 띠의 사건 `TabSelected { cause: Pointer, changed: false }`를 직접 보내 확인한다. 그래서 S2-G1이 키트의 사건을 켜도 셸 쪽은 더 할 일이 없다.
5. fixture(`src/fixtures/`): `expected_keymap()` 열두 줄(새 근거 갈래 `Evidence::ZedKeyTable`: 참고서 §3.2의 키, 동작, 출처 표), `expected_close_window()`(`CloseWindow`, 제목 하나·여덟·열하나의 글), `layout_text_v1()`(`LayoutText`; 글은 자료 파일 `layout_text_v1.json`, 아래 "달라진 곳" 7), `expected_contract48_strings()`(새 파일 `contract48.rs`).
6. 시험. `tests/fixture/contract48.rs`(13): 새 키 줄, §3.2 근거(넓힌 근거 읽기), 가져오지 않는 Zed 키 아홉이 §9.9의 줄이고 사본에 없음, `ux.md` 7.1의 "열두 줄", 창 닫기의 사본·근거(`ux.md` 2.1.1 "창을 닫을 때")·글의 성질, 찾기의 문구와 상한의 사본·근거(`ux.md` 2.1.2 "파일 찾기"), 배치의 글이 한 줄이고 그 상태를 말하고 상태가 맞고 기본값과 다름. `tests/surface/contract48.rs`(22): `close_window_message`, 배치의 글(fixture와의 왕복, 기본 상태의 왕복, 다른 차례·공백·CRLF·정수, 두 번 쓴 멤버와 모르는 멤버(확인할 것 9), 빠진 멤버와 모양, 판 다섯, 발췌의 상한과 줄, 읽혔지만 맞지 않는 값이 `prepare`에서 `RejectedState`, 유한하지 않은 수), 값 타입, 새 오류의 글, 두 키(명령을 돌림, 쓸 수 없으면 아무것도, 팔레트가 떠 있으면 아무것도), 팔레트의 알림, 걸린 닫기 밖의 두 알림, 확인할 것 8. `tests/finder`, `window`, `prompt`: 표지 하나씩. 소스 안 `shell_tests.rs`: 다시 누름 둘.
7. `docs/interfaces/hbs_shell.md`: 새 절 "계약 48 추가" 48.1~48.19(구현과 시험, 표면, 겹침 층, 찾기, 두 키, 창 닫기와 걸린 닫기, 물음, 알림, 다시 누름, 배치의 글, 가져오지 않는 키, 1단계의 한계, 보장·의무·가정하면 안 되는 것, fixture·시험 대상·S2-G4의 사례 목록, 이 단계의 자리, 확인할 것 8과 9, Zed와의 차이, 계획과 다른 곳·읽기·요청). 앞 절은 48 머리에 적은 문장들만 고쳤다(머리 문단, 표면 표, 고정 키 표, 4.4 대조, 46.4, 46.6, 46.8, 46.11, 46.12, 46.13, 46.14).

**확인할 것 8 (should-close 콜백을 "아니오"로 답하고 뒤에 앱이 창을 닫음): 성립한다.** 탐침 `probe_check_8_the_should_close_callback_answers_no_and_the_app_closes_the_window_later`: `Window::on_window_should_close`의 콜백이 거짓이면 `VisualTestContext::simulate_close()`가 거짓이고 창이 남는다. 콜백 안에서 entity를 고치고 사건을 보낼 수 있고 구독자가 받는다. 둘째 닫기도 같은 콜백에 묻는다. 뒤에 `Window::remove_window`로 창이 닫히고 콜백은 불리지 않는다. Windows 쪽은 고정 커밋의 소스로 읽었다(`crates/gpui_windows/src/events.rs`의 `handle_close_msg`: `WM_CLOSE`가 콜백에 묻고 거짓이면 `Some(0)`으로 처리해 창이 남는다. 셸의 닫기 단추 자리도 `WM_CLOSE`를 보낸다). 한계: gpui는 콜백에서 앱에 닿지 못하면 "닫음"으로 답한다(`window.rs`의 `unwrap_or(true)`). 실제 창은 소유자 화면 확인표에 올리기를 요청한다(요청 4).

**확인할 것 9 (`deny_unknown_fields` 파생 구조가 두 번 쓴 멤버와 모르는 멤버를 거절): 성립한다.** 탐침 `probe_check_9_a_repeated_member_is_refused_at_every_level`(맨 위, 영역 안, `preferred` 안, `version`), `probe_check_9_an_unknown_member_is_refused_at_every_level`(맨 위, `regions` 안, 영역 안, `normal_bounds` 안). 모두 손으로 쓴 글(fixture의 글에 멤버 하나를 더함)이고 `Malformed`이며 발췌가 그 멤버의 이름을 담는다. 덧붙여 찾은 것: 파생은 빠진 `Option` 멤버를 `None`으로 읽는다. 그래서 `active_panel`에 `deserialize_with`를 달아 꼭 쓰게 했다(시험 `a_missing_member_or_a_wrong_shape_is_malformed`). S2-CGb 행 a의 UI 상태도 같은 점을 만난다. 셋째 겹침 거절 읽기는 필요 없다.

**계획과 달라진 곳과 이유** (`hbs_shell.md` 48.19에도 적었다).

1. `FinderItem::label`은 `OneLine`, `detail`은 `Option<OneLine>`(계획: `SharedString` 둘, "detail may be empty"). 키트 고르기 목록은 줄바꿈이 든 항목 하나로 묶음 전체를 거절하므로(`hbs_ui.md` 46.16) 만들 때 검사한 한 줄 글로 받는다(계획 G-7, 팔레트의 이유·설명과 같다).
2. `ShellError::ClosePending`, `FinderNotShown(FinderId)`를 더했다. 걸린 닫기 동안의 둘째 요청과 떠 있지 않은 찾기의 목록 바꾸기를 알릴 갈래가 계획에 없었다.
3. `LayoutTextError::NotInThisStage`를 두지 않았다. 계획 6.4가 행 2에 손으로 쓴 글과의 왕복과 확인할 것 9를 시험하라 했으므로 배치의 글은 본문까지 썼고, 쓰지 않는 표지를 남기지 않았다(AGENTS 10).
4. 상수 이름 `SETTINGS_OPEN`(계획은 id만), `FINDER_MORE`, `LAYOUT_TEXT_EXCERPT_MAX`, `FinderId::new`와 `Display`.
5. `confirmation()`을 물음 층 셋(저장 안 된 변경 확인, 창 닫기 확인, 물음)의 `Modal`로 넓혔다(문서 48.3. 본문은 S2-G4). 새 접근자를 더하지 않았다.
6. 바뀐 기존 시험이 G-13이 적은 "열 줄을 단언하는 시험 하나"보다 넷 많다: `fixture`의 `the_keys_are_distinct_and_none_is_reserved`(10 → 12), `every_key_with_zed_evidence_is_that_row_of_reference_9_9_or_10_7`(Zed 근거 7 → 8), `every_key_is_a_row_of_ux_7_1_with_its_source`(새 근거 갈래도 `참고서 §3.2`를 봄), `palette`의 `every_row_of_the_key_table_does_its_action`(10 → 12, 새 두 동작의 갈래: 등록된 명령이 없으니 키를 먹고 아무 일도 없음), 소스 안 `tests.rs`의 `fixed_keymap_cannot_bind_reserved_keys`(10 → 12). 모두 같은 줄 수를 단언하거나 `ShellAction`을 빠짐없이 가르는 곳이다. 시험 이름 `install_keymap_binds_each_of_the_ten_keys_once_in_the_shell_context`는 고치지 않았다(`KEYMAP.len()`을 보아 통과).
7. **배치의 글의 `version` 멤버와 `tools/policy/wire-keys.txt`.** 첫 핵심 gate가 `scans`에서 멈췄다: `version`은 wire 키 이름이라 `hbs_wire` 밖의 Rust 글자 리터럴이 `"version":`을 담을 수 없다. 제품 코드는 파생 구조라 리터럴이 없다. fixture의 글은 자료 파일 `src/fixtures/layout_text_v1.json`(한 줄, 끝 줄바꿈 없음)으로, `version`을 담은 시험 글은 `tests/surface/layout_text/reordered.json`과 `other_versions.jsonl`로 옮겼다(정책 머리의 "Fixture data files ... are not scanned"). 두 번 쓴 `version`의 글은 fixture 글의 첫 멤버를 두 번 이어 만든다. 정책은 고치지 않았다. 아래 요청 2.
8. 행 2가 본문까지 쓴 것(두 키, 팔레트의 알림, 걸린 닫기 밖의 두 알림, 다시 누름의 시험): 키 표 시험(`palette`, 물결 범위 밖)과 `surface`가 단계 끝에도 참인 것을 지금 볼 수 있게 하려고.

**읽기**(주도 세션이 받아들이거나 고친다; `hbs_shell.md` 48.19의 "읽기" 아홉): 창 닫기 요청과 다른 층(저장 안 된 탭이 없으면 층이 있어도 확정, 있으면 `OverlayOpen`), 두 키의 명령이 없거나 쓸 수 없으면 아무 일도 없음, 여는 키는 자기 층만 다룸(`toggle_palette`는 다른 층에 `OverlayOpen`), 아직 저장 안 됨인 탭의 `report_saved`는 `Edited`(없으면 걸린 닫기가 끝나지 않는 길이 있다), 닫힌 탭은 묶음에서 빠짐, 찾기의 마지막 줄 둘(제목 `더 있음`, 이유 `외 {n}개` 또는 `incomplete`의 글: 키트의 꺼 둔 줄은 이유가 있어야 한다), 창 닫기 확인의 글의 꼴(`'가', '나' 외 3개의 변경 내용을 저장할까요?`)과 덧붙임 없음, 다시 누름의 `Activated` 다시 보냄, 창이 먼저 닫히면 물음의 답이 없음.

**주도 세션에 넘길 요청.**

1. **행 1의 표지가 S2-G1의 범위 밖에 있다(수용 기준 3).** `crates/hbs_ui/tests/fixture/contract28.rs`의 `the_strings_and_bounds_equal_their_hand_written_copy`가 `EditorError::NotInThisStage.to_string()`을 `expected_contract28_strings().not_in_this_stage`(`src/fixtures/completion.rs`)와 견주고, `hbs_ui.md` 28.14의 fixture 줄도 "`NotInThisStage`의 글"을 적는다. S2-G1은 그 갈래를 지워야 하는데(28.16, 계획 10.2) `tests/fixture/**`, `src/fixtures/**`, `docs/**`는 물결 범위가 아니다. 행 2의 경로 밖이라 고치지 않았다. 병합 전에 그 세 줄을 빼는 작은 수정이나 S2-G1 범위에 그 셋을 더하는 것이 필요하다. 셸의 표지는 S2-G4가 다시 쓰는 모듈에만 두었다.
2. **`wire-keys.txt`와 판의 멤버 `version`**(위 7): 지금처럼 자료 파일로 둘지, `hbs_rpc`처럼 `except hbs_shell`을 더할지. S2-CGb 행 a의 `ui-state.json`(계획 4.3의 35, `version` 멤버)도 같은 검사를 만난다. 계획 9절의 "정책 변경 없음"에 이 줄이 빠져 있었다.
3. **OD-46**: 결정 2절대로 행 2 병합 전에 행 1의 측정값(test 프로필 50 000행 `set_rows` 22.4~27.3 ms)으로 정해 주기 바란다. S2-G5의 탐색이 그 답을 기다린다.
4. **`ux.md`에 적을 것**(문서 꾸러미): 48.4의 5와 6(찾기의 마지막 줄 둘), 48.6의 3(창 닫기 확인의 글의 꼴), 48.3(여는 키는 자기 층만), 48.5(쓸 수 없는 명령의 키는 아무 일도 없음), 48.6의 2(다른 층과의 규칙)를 2.1.1과 2.1.2에. `ctrl-alt-,`(참고서 §3.2, 설정 파일)를 가져오지 않는 키로 2.1.1이나 11절에. 소유자 화면 확인표 1차(12절)에: 찾기의 모양과 두 마지막 줄, 창 닫기 확인, 실제 창의 닫기 단추와 시스템 닫기(확인할 것 8은 시험 플랫폼과 소스 읽기다).
5. **`interfaces.md` 4.4**: 고정 키 열두 줄, 찾기, 창 닫기의 보장(계획 12의 4).
6. 행 1의 요청 1(구문 색의 값과 `ux.md` 9절의 행)은 그대로 열려 있다.

## 수용 기준별 근거

꾸러미 전체(행 0 `9ff62fde0efe754aee58e9ed702139499cc6eb93`, 행 1 `dbde81f9f7b8abf6047995ae152d1e6d24b2be75`, 행 2 `70ef201f16c9a9b93a51d9ef3a6a7f0b715e276a`). 행 2가 마지막 행이다.

1. **골격 컴파일, real 함수와 fixture마다 시험, G-3, 확인할 것 4·7·8·9.**
   - 두 크레이트의 골격이 컴파일되고 핵심 gate의 clippy 두 번과 시험이 행마다 통과했다(행 2: `hbs_shell` 19 + 95, `hbs_ui` 116 + 197 + 18).
   - real 함수의 시험: 키트 몫은 행 1의 "수용 기준" 1(`tests/surface/contract28.rs`, `tests/fixture/contract28.rs`, 계약 46 줄 옮기기 사례, `tests/surface/kit.rs`). 셸 몫은 `tests/surface/contract48.rs`(창 닫기의 글, 배치의 글 전부, 두 키, 알림, 두 알림, 값 타입), 소스 안 `shell_tests.rs`(다시 누름). fixture마다의 성질 시험: `tests/fixture/contract28.rs`, `tests/fixture/contract48.rs`.
   - G-3: 키트의 두 키 표(참고서 §12.6, §13.7)와 셸의 열두 줄(§9.9, §10.7, 새로 §3.2의 키 표, `ux.md` 7.1)이 사본 시험과 근거 시험을 통과한다. 고정 문구와 상한도 사본과 `ux.md` 근거(2.1.1 "창을 닫을 때", 2.1.2 "파일 찾기", 3절)로 본다.
   - 확인할 것 4: 성립(행 1, 탐침 넷, `hbs_ui.md` 28.13). 7: 측정값(행 1 소절의 표: test 프로필 50 000행 `set_rows` 최소 22.4 ms, 중앙 22.7~24.5 ms, 최대 26.2~27.3 ms). 8: 성립(행 2, `hbs_shell.md` 48.17). 9: 성립(행 2, 같은 절).
   - 하지 못한 것: 테마의 구문 색 토큰 여섯(행 1 요청 1, `ux.md` 9절의 값이 없다).
2. **두 설명 문서.** `hbs_ui.md` 28.1~28.17(행 1), `hbs_shell.md` 48.1~48.19(행 2)가 넓힌 표면, 보장, 가정하면 안 되는 것, 호출자의 의무, 사례 목록(28.14, 48.15), 출처(참고서의 절, `ux.md`의 절, 계획과 결정)를 적는다. 앞 절에서 고친 문장은 각 절 머리에 적었다.
3. **뒤의 범위(S2-G1, S2-G4)가 매니페스트, lock, 정책, fixture, 하네스, 문서를 고칠 필요.**
   - S2-G4: 없다. 본문은 모두 `src/*.rs`에 들어가고(새 층의 `LayerKind`, `overlay()`, `confirmation()`, `toggle_palette`, 바깥 누르기, should-close 콜백, 걸린 닫기, 찾기, 물음), 시험은 `tests/finder`, `window`, `prompt`와 소스 안이다. 하네스는 공개 `cx`(`simulate_close`, 키, 입력 처리기)로 충분하다. 단계 표지를 보는 시험은 그 셋에만 있다. 배치의 글의 사례는 행 2가 이미 썼다.
   - S2-G1: **하나 있다.** 행 1이 `EditorError::NotInThisStage`의 글을 `tests/fixture/contract28.rs`, `src/fixtures/completion.rs`(`not_in_this_stage`), `hbs_ui.md` 28.14에 적었는데 S2-G1은 그 갈래를 지워야 하고 그 셋은 물결 범위 밖이다(행 2 요청 1). 그 밖에는 행 1의 판단대로다(메뉴가 `src/editor/**` 밖의 키트 파일을 고칠 필요 없음, 줄 옮기기 사례는 행 1이 맞춤). 구문 색 토큰은 `ux.md`를 고치는 꾸러미가 필요하다(행 1 요청 1).
4. **1단계 시험.** 계획이 적은 자리(G-13의 여섯과 넷, 키맵 줄 수) 말고 고친 곳: 행 1의 줄 옮기기 사례의 기대 요청과 견본 `editor.rs`의 `match`, 행 2의 키맵 줄 수를 단언하거나 `ShellAction`을 가르는 넷(행 2 "달라진 곳" 6). 모두 넓힌 표면을 따라 바뀐 것이고 그 밖은 고치지 않았으며 모두 통과한다. 결정 5절의 `hbs_ui` 남은 일: 견본의 `allow` 이유와 시험 폴더의 출처 줄·`NOTICE.md` 줄은 행 0과 행 1, 보이는 영역이 0인 프레임의 기록은 `hbs_ui.md` 28.4(고치는 일은 S2-G1).
5. **핵심 gate.** 행 0, 행 1, 행 2 모두 PASS(행 2의 출력은 아래). 전체 gate는 주도 세션이 병합 뒤에 돌린다.

## 설계 결정과 이유

행 1:

- 단계 표지를 보는 시험은 S2-G1이 다시 쓸 모듈(`tests/decorations`, `tests/completion`)에 두었다. `tests/surface/`는 wave 꾸러미의 범위가 아니므로 거기서 표지를 굳히면 S2-G1이 본문을 채울 때 깨진다(1단계 `tests/surface/kit.rs` 머리의 규칙).
- `Decorations`의 줄 조각은 시작 위치와 표시 번호의 차례로 둔다. 조각은 제 줄 안에 있으므로 "시작 < 그리는 첫 줄의 시작"이 단조여서 `partition_point` 하나로 그리는 줄의 첫 조각을 찾는다(품고 겹치는 표시가 있어도).
- 탐침은 편집기 내부를 고치지 않고 공개 표면(`caret_bounds`)과 gpui 요소로 편집기 뿌리와 같은 자르는 상자를 흉내 냈다. 키트의 `Menu`가 쓰는 길(`deferred` + `anchored().attach`)과 같아 S2-G1이 그대로 옮길 수 있다.
- 측정 시험은 시간을 판정하지 않는다(시계에 기대는 판정은 흔들린다). 결과와 보이는 행의 수를 보고 시간은 표준 오류로 찍는다.

행 2:

- 값 타입은 셸 크레이트의 새 파일에, 셸의 메서드는 행 0이 만든 `shell`의 자식 모듈에 두었다(1단계의 `document_tab.rs`와 `shell_tabs.rs`의 나눔과 같다).
- 배치의 글은 두 번 읽는다: 먼저 `version`만 가진 구조(모르는 멤버를 건너뜀)로 판을 보고, 그다음 판 1의 파생 구조에 `deny_unknown_fields`로 읽는다. 그래야 다른 판의 글이 "모양이 틀림"이 아니라 `Version { found }`가 된다. 판 1의 구조는 바깥 표면과 따로 둔 비공개 구조라 `LayoutState`의 타입이 serde를 모른다.
- 발췌는 serde_json이 알린 줄과 바이트 열로 자리를 잡고, 그 줄에서 그 자리에서 끝나는 글을 scalar로 자른다(문자 가운데면 문자 끝으로). 모르는 멤버와 두 번 쓴 멤버에서는 그 멤버의 이름으로 끝난다.
- 두 키는 새 길을 만들지 않고 1단계의 `run_command`를 탄다(미룸, 쓸 수 있는지 다시 물음). 결과가 `UnknownCommand`와 `Unavailable` 둘뿐임을 `match`로 드러냈다.
- 단계 표지를 보는 시험은 S2-G4가 다시 쓸 `finder`, `window`, `prompt`에만 두고 fixture에는 표지의 글을 넣지 않았다(행 1의 것과 달리: 요청 1).
- 다시 누름은 셸 코드를 고치지 않았다. 1단계의 처리가 이미 그 규칙이므로 소스 안 시험이 띠의 사건을 직접 보내 고정했다.

## gate 출력

행 2(`70ef201f16c9a9b93a51d9ef3a6a7f0b715e276a`):

```
[gate] Selection: owners of changed files [hbs_shell, hbs_ui]; crate entries []; readers of changed files []; unresolved readers []
[gate] Note: workspace-wide files changed (Cargo.lock); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 256 file(s) from 8 dep-info file(s); none under legacy/, every .rs file scanned; 4 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
test result: ok. 95 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.78s
test result: ok. 116 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
test result: ok. 197 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.68s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.86s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

행 2의 앞선 두 번은 `FAIL [scans]`(위 "달라진 곳" 7의 wire 키)와 `FAIL [clippy]`(`clippy::cmp_owned` 하나)였고, 고친 뒤 위처럼 통과했다. 커밋은 통과한 그대로다.

## 계약과 다른 점, 남은 것

- 행 1: 행 1 소절의 "계획과 달라진 곳과 이유" 1~11.
- 행 2: 행 2 소절의 "계획과 달라진 곳과 이유" 1~8과 "읽기".
- 남은 것: 테마의 구문 색 토큰 여섯과 `ux.md` 9절의 값 행(행 1 요청 1), 키트 표지의 글이 물결 범위 밖에 있는 것(행 2 요청 1), `wire-keys.txt`와 판의 `version`(행 2 요청 2), OD-46(행 2 요청 3). 본문은 S2-G1(`hbs_ui.md` 28.16)과 S2-G4(`hbs_shell.md` 48.16)의 몫이다.

## 의존성과 lock 변경

- 행 0: `crates/hbs_shell/Cargo.toml`에 `serde = { workspace = true, features = ["derive"] }`, `serde_json.workspace = true`(계획 9절). `Cargo.lock`은 `hbs_shell` 항목의 의존 두 줄(`serde`, `serde_json`)만 바뀌었다. 새 외부 크레이트는 없다.
- 행 1, 행 2: 없다.

## 리드에게 요청

행 1 소절의 "주도 세션에 넘길 요청" 1~5(5는 행 2가 답했다: 48.9)와 행 2 소절의 "주도 세션에 넘길 요청" 1~6. 병합 전에 볼 것은 행 2의 1(S2-G1이 표지를 지울 수 있게), 2(정책), 3(OD-46)이다.
