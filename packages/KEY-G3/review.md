# KEY-G3 검토
- reviewed_commit: 8bd21c5e25fc1e23aff9e58bd0f8fcc7ca3091ba | base: 5ee40f06a097c1b4736508b2f579695ea56885ab | verdict: 수정 필요

## 수행한 검증
- `brief.md`, `review-brief.md`, `scope.txt`, `report.md`, ADR 0064·0065를 읽었다. `hbs_keymap.md`는 4·9·10절, 399행(충돌의 짝), 16절을 읽었다.
- `git diff 5ee40f06...8bd21c5e`의 코드와 시험을 전부 읽었다(23개 파일). 문서는 계약 셋(`hbs_keymap.md`, `hbs_ui.md`, `hbstudio.md`)과 `ux.md`의 바뀐 줄을 읽었다.
- gpui의 실제 규칙은 벤더 소스에서 확인했다.
  - `vendor/gpui-0.2.2/src/keymap.rs`의 `resolve_bindings_for_input`: 깊이 내림차순, 그다음 등록 차례 내림차순. `NoAction` 뒤는 버린다. 대기는 `binding_ix > ix`이면 버린다.
  - `key_dispatch.rs`의 `dispatch_key`와 `replay_prefix`.
  - `window.rs`의 `dispatch_key_event`: 맞은 묶음을 차례로 돌리고, 동작이 `propagate`하면 **다음 묶음**을 돌린다. `dispatch_action_on_node`의 bubble 규칙도 읽었다.
- 그 규칙에 `replace_key_bindings`의 세 무리, `registration`의 정렬, `text_action`·`bar_action`, 요소의 문맥을 대조했다.
- cargo는 돌리지 않았다. 아래 결함은 모두 코드를 읽어 낸 것이고 실행으로 재현하지 않았다.
- 범위: 바뀐 파일은 모두 `scope.txt` 안이고 보호 경로는 바뀌지 않았다. 커밋은 하나, 영어, 귀속 줄 없음. 작업 트리는 깨끗하다. private 값은 없다.

## 수용 기준 대조
1. **충족.** `key_g3::a_key_files_editor_rows_are_applied_and_act_in_the_editor`와 키트의 `rebind.rs`. 「한 줄 지우기」 동작이 계약에 없어 `editor.delete.backward`를 쓴 것은 보고대로이고 타당하다.
2. **충족.** 같은 시험의 `backspace` `unbind`, 그리고 `rebind::a_new_key_runs…`.
3. **충족.**
   - 등록된 묶음 가운데 `ctrl-shift-f12`를 쓰는 것은 잠긴 둘뿐이다. 행 판정이 `LockedKey`로 막고, `locked_key_check`가 `NoAction`까지 포함해 다시 본다.
   - 부품 보호의 편집기 `NoAction`은 편집기 묶음의 키만 따르므로 그 키를 가질 수 없다.
   - 조합 보호는 `passing`을 뺀다.
   - 그 키로 시작하는 묶음이 없어 대기에 들지 않는다.
   - 정렬 뒤에도 잠긴 둘은 깊이 0 무리의 맨 끝이다.
   - 시험: 글, 찾기 두 칸, 각각의 `ctrl-k` 대기, 검색 칸 조합 중, 메뉴. 글의 조합 중은 KEY-G1의 `locked.rs`가 본다.
4. **충족.** `key_g3::the_key_editor_changes_the_editors_rows`.
5. **충족, 예외 하나.** 기본 표에서의 동작은 읽어 본 범위에서 전과 같다.
   - 메뉴 키가 먼저다. 막대가 없을 때의 찾기 넷은 놓아 보내되 앱 묶음은 막힌다. 조합 중에는 `tab`·`shift-tab`만 받는다.
   - 찾기 칸의 키는 칸의 편집 키보다 앞선다.
   - 기본 `Shell` 키 가운데 찾기 막대의 키와 겹치는 것은 없다.
   - 예외는 보고된 `ctrl-k` → `ctrl-j` 시험 수정 하나이고 까닭이 맞다.
6. **충족.** `EditorKeyFixed`, `ToggleComment` 동작, `TOGGLE_COMMENT_ID`가 남지 않았다. 문서를 고쳤다.
7. 보고의 gate PASS를 그대로 받았다. 다시 돌리지 않았다.

검토 지시의 다섯 항목:
1. **삼키거나 늦추는 길을 찾지 못했다.** 근거는 위 3이다.
2. **길이 없다.** `bind_bindings`가 `LockedKey`와 `NoKeyPolicy`를 문맥과 상관없이 먼저 본다. `editor_key_binding`은 선언된 문맥에서만 짓는다.
3. **같다.** 위 5.
4. **갈리는 곳이 있다.** F1, F2.
5. **새 시험마다 잡는 변이.**

| 시험 | 잡는 변이 |
|---|---|
| `a_key_files_editor_rows…` | `text_action`이나 `bar_action`이 여전히 상수 표의 키만 받음. 편집기 행을 거절하는 갈래를 되살림 |
| `the_menu_outranks…` | `registration`의 정렬을 뺌 |
| `the_key_editor_changes…` | 편집기 기본 묶음을 `fixed = true`로 넣음 |
| `locked` 셋(글, 찾기 칸, 메뉴) | 부품 보호가 편집기 묶음만이 아니라 모든 앱 묶음의 키를 그 문맥에 `NoAction`으로 넣음. 조합 보호가 `passing`을 빼지 않음 |
| `no_row_gives_the_locked_key…` | `bind_bindings`의 잠긴 키 검사가 문맥 있는 행을 건너뜀 |
| `rebind`의 넷 | 위젯이 제 표를 계속 읽음. 찾기 문맥을 막대 요소에 둬 `HbsTextInput`의 `NoAction`에 가려짐. `menu` 문맥이 메뉴 없이도 켜짐. 조합 보호가 편집기 묶음을 빼놓음 |

## 결함
F1 [주요] `crates/hbs_ui/src/editor/mod.rs`의 `text_action`(놓아 보내기)과 `crates/hbs_ui/src/input_keymap.rs`의 부품 보호 차례. 어긴 요구: `hbs_keymap.md` 399행 「진 묶음은 어디서도 돌지 않는다」, 9.3(진 묶음은 보이지 않는다), 검토 지시 4.
   실패 방식:
   - 입력: 키 파일에 `[[bind]] key = "ctrl-z"`, `action = "editor.find.next"`, `context = "Editor"`. `find.previous`, `find.toggle_case`, `find.close`도 같다. 키 편집기의 [키 더하기]로도 같은 행을 만들 수 있다.
   - 화면: 유효 표와 키 편집기는 기본 `ctrl-z → editor.undo`를 `가려짐(사용자 키)`로 보이고 되돌리기 줄에 그 키가 없다.
   - 관찰: 찾기 막대가 숨은 채 글에서 `ctrl-z`를 누르면 되돌리기가 실행된다.
   - 까닭: 같은 깊이에서 맞은 묶음은 [사용자 find.next, 기본 undo, `NoAction`]의 차례다. `text_action`이 막대가 없다고 `propagate`하면 gpui가 다음 묶음인 진 묶음을 돌린다. 보호의 `NoAction`은 앱 묶음보다 앞에 등록돼 두 묶음 뒤에야 온다.
   - 기대: 진 묶음은 돌지 않는다. 막대가 없으면 그 키는 아무 일도 하지 않는다. 얕은 문맥의 묶음이 막히는 것과 같아야 한다.
   - 범위: 기본 표만으로는 생기지 않는다. `Editor` 안에 같은 키의 묶음이 둘이고 이긴 쪽이 막대가 필요한 넷 가운데 하나일 때만 생긴다. 이 조합을 보는 시험은 없다.

F2 [경미] `crates/hbstudio/src/assembly_keys.rs`의 `registration`(정렬). 어긴 요구: `hbs_keymap.md` 10절의 `prefix`(「1초가 지나거나 맞지 않는 키가 오면 짧은 쪽」).
   실패 방식:
   - 입력: 사용자 `Shell` 행의 chord 첫 키가 편집기 묶음의 키 하나와 같다. 예: `ctrl-f ctrl-x`를 `Shell`의 어떤 명령에 묶고, 기본 `Editor`의 `ctrl-f`가 그대로 있다.
   - 화면: 표와 키 편집기는 두 줄에 `키 겹침(대기 1초)`를 보인다.
   - 관찰: 글에 포커스가 있으면 `ctrl-f`가 대기 없이 곧바로 돌고, 그 chord는 편집기 안에서 끝내 닿지 않는다.
   - 까닭: 정렬로 깊은 문맥의 온전한 묶음이 언제나 뒤에 등록되고, gpui가 `binding_ix > ix`로 대기를 버린다.
   - 전과 다른 점: KEY-G3 전에는 편집기 키가 원시 키였고 사용자 행이 맨 뒤라서 이 경우는 대기했다.
   - 보고가 「리드에게 요청」에 적은 KEY-G1부터의 현상과 같은 갈래이고 판정을 기다린다. 다만 보고는 정렬이 고친 방향(편집기 chord 대 `Shell`의 `ctrl-k`)만 적었다. 이 반대 방향은 이번 정렬이 새로 만든 것이다.

F3 [경미] `give_editor_keys`, `set_shown_editor_keys`, `shown_editor_key`. 지시의 목표 「메뉴…의 키 글자도 등록된 표에서 온다」를 확인하는 시험이 없다.
   실패 방식: `apply_registration_over`에서 `give_editor_keys` 호출을 빼거나 `shown_editor_key`가 늘 `None`을 내도 어떤 시험도 실패하지 않는다. 이를테면 잘라내기의 키를 바꾼 뒤 문맥 메뉴가 옛 키를 보여도 그렇다. `ContextItem.detail`을 단언하는 시험은 base에도 이 커밋에도 없다.

F4 [경미] `crates/hbstudio/tests/key_g3/locked.rs`의 `the_locked_key_runs_once_while_the_editors_menu_is_shown`.
   실패 방식:
   - 수용 기준 3의 「완성 목록이 열린 상태」를 문맥 메뉴로만 본다. 두 메뉴는 같은 `menu` 문맥이라 동작은 같지만 완성 메뉴 자체는 띄우지 않는다.
   - 메뉴 상태에서는 `ctrl-k` 대기 뒤의 잠긴 키를 누르지 않는다. 다른 상태가 쓰는 `press_locked`를 여기서는 쓰지 않는다.
   - `hbstudio.md`의 시험 설명 「보이는 메뉴에서 chord 대기 중에도」는 시험보다 넓게 적혀 있다.
   - 코드를 읽어 본 바로는 그 상태에서도 한 번 돈다.

## 계약의 문제
- **F2와 보고의 범위 밖 발견은 한 문제다.** gpui는 접두부에 온전히 맞는 묶음이 chord보다 뒤에 등록되면 대기를 버린다. `hbs_keymap.md` 10절의 `prefix`는 언제나 「대기 1초」라고 한다. 계약이 등록 차례에 따른 실제를 적거나, 등록이 계약을 지키게 해야 한다. 정렬이 들어온 뒤의 실제 규칙은 이렇다.
  - 깊은 문맥의 짧은 묶음은 얕은 chord를 대기 없이 죽인다.
  - 얕은 문맥의 짧은 묶음은 깊은 chord를 죽이지 못한다.
  - 같은 문맥에서는 뒤 행의 짧은 묶음이 앞의 chord를 죽인다.
  - 안전 키는 접두부가 될 수 없어 이 문제에 닿지 않는다.
- **`HbsFindBar`를 칸의 요소에 단 것**(보고의 「계약과 다른 점」)은 문제가 없다. `hbs_keymap.md` 4절의 뜻(「두 칸 가운데 하나」)과 맞고, 16절 3이 열어 둔 두 길 가운데 하나다. 문서에도 적혔다.
- **문맥의 위 문맥 수로 정렬하는 것은 ADR 0064 결정 12의 「유효 표를 문맥과 함께 등록」에 차례를 더한 것이다.** 계약 문서에는 적혔다. ADR은 범위 밖이라 그대로다.

## 확인하지 못한 것
- 실행으로 확인한 것이 없다. F1·F2는 벤더 gpui의 코드에서 추론했다. gate와 시험의 통과는 보고를 따랐다.
- 실제 키보드와 한글 입력기에서의 편집기 키, 그리고 조합 중 chord는 소유자 확인이 필요하다. 창 없는 시험은 조합을 `replace_and_mark_text_in_range`로 흉내 낸다.
- gpui의 `should_match`(글자 키의 `key_char` 맞춤)와 옛 `keystroke_is`가 자판 배열에 따라 다르게 맞추는지는 보지 않았다. 대상은 `ctrl-]`, `ctrl-[`, `ctrl-/` 같은 기호 키다.
- 설명서, 기능 사양서, 코드 지도의 바뀐 글은 훑어만 보았고 문장마다 대조하지 않았다.

REVIEW KEY-G3 8bd21c5e25fc1e23aff9e58bd0f8fcc7ca3091ba verdict=수정 필요
