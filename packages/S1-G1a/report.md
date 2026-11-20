# S1-G1a 보고
- rev: 14 | package: S1-G1a | status: blocked
- branch: pkg/S1-G1a | commit: 93016f79e50c4f0a112b4ac860d27868dcc82100 | gate: FAIL

이 보고를 `D:\hbstudio-wt\coord\packages\S1-G1a\report.md`에 쓰려 했지만 막혔다(하위 에이전트는 보고 파일을 쓸 수 없다고 도구가 거부함). brief의 지시대로 같은 내용을 이 메시지에 담는다. worktree `D:\hbstudio-wt\g1`의 작업 트리는 깨끗하고 모든 변경이 커밋되어 있다.

막힌 이유는 둘이고 둘 다 범위 밖의 계약 시험이다. 구현은 끝났다. 핵심 gate는 tests 앞의 모든 단계를 통과하고, tests에서 아래 두 시험에서만 실패한다(아래 "리드에게 요청" 1, 2). 그 밖의 시험은 모두 통과한다: hbs_ui 통합 대상 121개 가운데 119개, hbs_ui lib 114개, hbs_shell 49개, 견본 9개.

## 변경 요약

- `src/editor/`를 채웠다.
  - `mod.rs`: 공개 표면은 계약 그대로이고 `EditorError::NotInThisStage`만 없앴다. 위젯 상태, 동작, 찾기, 원본 바꾸기, 주인의 편집이 여기 있다.
  - `text.rs`: 원본을 줄·캐럿 자리·글자·낱말로 읽는다. 글을 훑지 않는다.
  - `rules.rs`: 46.7의 편집 규칙을 바이트 편집과 편집 뒤의 선택으로 바꾼다.
  - `layout.rs`: 한 줄의 표시 글(탭 자리, 제어 그림 문자, 위치와 x의 대응).
  - `element.rs`: 그리기, gutter, frame 기록, 찾기 막대, 포인터 리스너.
  - `input.rs`: 입력 handler를 키트의 `InputBuffer` 위에 둔다.
- `input_buffer.rs`에는 더한 것만 있다: `load_row`(줄의 글을 홀로 있는 CR까지 그대로 싣는다), `target_bytes`(범위의 바이트 목표), `mark_original`, `anchor`, 그리고 그 시험 하나. 있는 함수는 바꾸지 않았다. `input_focus.rs`는 바꿀 필요가 없었다.
- `input_keymap.rs`: `install_text_input_keymap`이 `EDITOR_KEYMAP`에서 24개 보호 키에 없는 줄마다 `HbsEditor` 문맥의 `NoAction`을 더한다(46.6). 새 설치 함수는 없다.
- `examples/gallery/editor.rs`: 견본 자신의 글(줄 나누기 포함), 되돌리기 저장소, 글자 그대로 찾기, 선택·마지막 요청 종류·되돌리기 깊이를 보이는 줄. `#[cfg(test)]` 사건 시험이 넷 있다.
- `tests/editor/`: 골격 시험을 동작 시험으로 바꿨다.
  - `cases.rs`: 293개 사례 되풀이
  - `frame.rs`: frame 기록 11개
  - `keys.rs`: 키 표 6개
  - `ime.rs`: 입력 핵과 조합 7개
  - `find.rs`: 찾기 답과 막대 단추 4개
- `NOTICE.md`: 새 파일 넷의 줄(gpui Apache-2.0 API 사용).

## 수용 기준별 근거

1. **사례 되풀이.** `editor::cases::every_editor_case_gives_its_requests_bytes_selection_and_rejections`가 모듈 문서대로 사례마다 새 `TestAppContext::single()`에서 되풀이한다. 요청, 바이트, 선택, 조합, 찾기 상태, 클립보드, `Rejected`·`FindRequested`·`ReplaceRequested`를 비교한다. 293개 가운데 292개가 같고, 다른 하나는 fixture의 산술 오류로 보인다(요청 2). IME 묶음과 포인터 묶음이 되풀이에 드는지는 `the_replayed_cases_hold_the_ime_and_pointer_groups`가 본다.
2. **frame 기록.** `editor::frame`의 시험이 계획 1.3절 첫 칸의 항목을 하나씩 본다.
   - 5만 줄에서 보기 영역의 줄만 그리고 만든다: `fifty_thousand_rows_...`
   - 캐럿·선택·조합·일치 사각형이 글의 보기 영역 안이고, 그린 일치만 기록된다: `caret_selection_composition_and_matches_...`. 일치 상한의 경우는 `find::more_ranges_than_the_limit_...`도 본다.
   - gutter 번호와 4자리 이상: `the_gutter_numbers_...`
   - 지금 줄과 포인터 아래 줄의 토큰, 칠한 사각형: `the_active_row_...`
   - 세로 여백 3, 가로 여백 5, 한 쪽: `keyboard_moves_keep_the_scroll_margins`
   - 탭 자리, 홀로 선 CR, U+0000, U+007F의 자리: `a_tab_reaches_its_stop_...`
   - 가로 폭은 늘고 줄지 않으며 `Reset`에서 새로 시작한다: `the_horizontal_extent_...`
   - 마지막 줄을 맨 위로: `the_last_row_can_be_scrolled_...`
   - 글꼴 12·16·24와 두 테마: `every_font_size_and_both_themes_...`
   - 두 축의 키트 스크롤 막대와 휠, 유휴 프레임 없음: `the_kit_scroll_bars_scroll_both_axes`
   - 가장자리 클릭은 넘기지 않고, 끌기는 이동 사건에서만 넘긴다: `a_click_near_the_edge_...`
   - 막대의 자리와 일치 토큰: `the_find_bar_takes_its_place_...`
3. **하나의 입력 핵.** `editor::ime::the_text_input_and_the_editor_reject_the_same_ranges_with_the_same_error`가 사례마다 `replace_text_in_range`, `replace_and_mark_text_in_range`, `set_selected_text_range`, `text_for_range` 넷을 두 입력에 돌린다. 둘 다 같은 `InputError` 넷을 내고(편집기는 `Input(..)`로 감싼다), 값·선택·조합이 그대로이고, 요청이 없다.
4. **키 표.** `editor::keys`가 본다.
   - 표 1의 줄마다 키와 `perform(action)`의 결과(바이트, 선택, 요청, 클립보드, 찾기 상태, 포커스, 사건)가 같고, 준비한 상태에서 무언가 바뀐다.
   - 표 2의 줄마다 그 칸에서 동작한다.
   - 찾기 칸에 포커스가 있으면 표 1의 줄이 요청도 선택 변경도 만들지 않는다.
   - 표에 없는 키는 앱 바인딩에 닿는다. 표 1의 키(`ctrl-z`, 막대가 없을 때의 `f3`)는 보호 때문에 닿지 않는다. 조합 중에는 앱 키가 막힌다.
   - G-3의 두 시험(`fixture::editor`)도 통과한다.
5. **견본.** `main.rs`의 세 시험(모든 쪽, 쪽 키, 쪽 바꾸기)이 통과한다. `editor.rs`의 `#[cfg(test)]`가 쪽의 사건을 본다: 친 글자의 묶음과 되돌리기 깊이, 선택 줄, 막대의 답, 모두 바꾸기가 한 단계인 것, 다시 찾기.
6. **입력 핵 파일과 확인할 문장 5.** `input_buffer.rs`는 더하기만 했고 기존 입력 시험(lib 114개)은 고치지 않고 통과한다. 확인할 문장 5는 처음에 확인했고 맞다. 키트의 `Scrollbar`는 `ScrollHandle`의 bounds, max_offset, offset만 읽는다. 그래서 편집기가 `overflow_scroll` div에 `track_scroll`한 handle 하나에 세로·가로 `Scrollbar` 둘을 붙이면 `scrollbar.rs`와 `list.rs`를 고치지 않고 두 축이 동작한다. 견본 `기본`의 `ScrollExample`과 같은 짜임이고, 시험 `the_kit_scroll_bars_scroll_both_axes`가 두 막대의 트랙 누르기와 휠로 확인한다.
7. **골격 표시.** `hbs_ui::editor`에 `NotInThisStage`가 없다. 크레이트에 남은 표시는 S1-G1b의 부품의 것이다. `tests/editor/`는 동작 시험이다.
8. **NOTICE.** gpui 소스의 API 사용을 옮긴 새 파일의 줄을 `NOTICE.md`에 넣었다: `src/editor/element.rs`, `input.rs`, `layout.rs`, `tests/editor/*.rs`. GPL 소스는 열지 않았다.
9. **gate.** 핵심 gate는 FAIL이다. tests 전까지의 단계(paths, format, layers, scans, dependencies, clippy 두 번, compiled sources)는 모두 통과했고, tests에서 아래 두 시험만 실패한다.

## 설계 결정과 이유

- **편집의 길.** 동기 host와 세대를 쓴다(GD-27). 요청은 `EditorHost::edit` 한 번이고, 받은 원본마다 세대가 오른다. 세대가 오르면 일치를 곧바로 버리고, 막대가 보이면 다시 묻는다.
- **묶음(`continues`).** 위젯 상태 `Run`이 기억한다: 끝 위치를 아는 입력, 같은 방향의 한 스칼라 지우기, 조합 전 지우기. 캐럿 이동, 다른 요청, `set_source`, 포커스 잃음, 거부된 요청이 묶음을 끊는다. `Err`로 끝난 호출은 건드리지 않는다. "한 스칼라"는 글자 그대로 읽었다: CRLF 지우기(스칼라 둘)는 묶음에 들지도 잇지도 않는다.
- **조합.**
  - 키트 `InputBuffer` 하나에 머리 줄을 실어 쥔다. `Composing`은 만들 때 mark, 문자열, 원문 길이를 읽어 둔다.
  - 조합을 끝내는 편집은 버퍼의 표적 범위와 원문으로 계산한다.
  - 조합 중의 `tab`/`shift-tab`은 `request_handoff`에 "아무 일 없음" 동작으로 넘기고 키를 소비한다.
  - 다른 입력과의 조합 이전은 `input_focus`의 경로 그대로다.
- **그리기.**
  - 글 영역은 `overflow_scroll` div(세로 flex)이고, 그 안에 내용 크기의 요소 하나와 `h(relative(1.))` 여백 하나가 있다. 여백이 보기 영역 높이라서 마지막 줄을 맨 위로 올릴 수 있다. 이 높이 계산은 시험 창에서 먼저 확인했다.
  - 줄의 배치(shape)는 prepaint에서 보기 영역의 줄만 하고, 원본·조합·모양·보기 영역이 바뀔 때만 한다. 캐시에는 보기 영역의 줄만 둔다. render는 요소만 만든다.
  - 더 넓은 줄 때문에 레이아웃 크기가 낡으면 다음 프레임을 한 번 청한다. gpui는 그리는 중의 알림을 받지 않으므로 `defer`로 청한다.
  - 키 처리(위아래 이동)와 보기 밖으로 끄는 포인터는 그 한 줄을 그때 배치한다.
- **표시 글.** 탭 사이의 조각마다 shape한다. 탭은 빈칸 폭 `EDITOR_TAB_COLUMNS`개의 다음 배수까지 간다. C0 제어 문자와 U+007F는 그림 문자로 `text.muted` 색에 그린다. 위치와 x의 대응은 조각마다의 제어 문자 위치로 계산한다.
- **frame 기록.**
  - prepaint에서 그린 것으로 새로 쓴다.
  - `constructed`는 그 프레임을 위해 만든 줄(새로 배치했거나 지난 프레임에서 지킨 줄)의 수, 곧 그린 줄 수다. 처음에는 "새로 배치한 줄"로 셌는데, gpui 시험 모드가 알림마다 다시 그려서 시험이 바로 그 프레임을 읽을 수 없었다.
  - 캐럿과 선택은 키트의 입력처럼 포커스가 없어도 기록하고, 포커스가 있을 때만 칠한다(`focused`가 그것을 말한다).
  - `caret_bounds`는 그린 줄의 캐럿 자리를 자르지 않고 돌려준다(클릭 지점 계산용).
  - 입력기 좌표 무효화는 캐럿이나 원점이 바뀐 프레임에서만 한다. 유휴 프레임에서 다음 프레임 요청이 없음을 시험이 본다.
- **찾기 막대.**
  - 두 칸은 키트 `TextInput`이다. 막대의 키는 막대 요소의 capture 리스너가 받고, 칸이 조합 중이거나 이전을 기다리면 아무것도 하지 않는다.
  - 단추는 포커스 handle이 없는 div이고, 누르기에서 `prevent_default`로 포커스를 옮기지 않는다.
  - 검색어는 검색 칸의 `Changed`로만 따라간다.
  - 바꾸기 단추가 할 수 없을 때는 꺼 두고, 이유(`쓸 수 없음(…)`)를 툴팁과 바꾸기 줄의 글로 보인다.
- **포인터.** 누르기는 div 리스너가 받는다. 끌기의 이동과 놓기는 paint에서 등록한 창 수준 리스너가 받는다. div의 `on_mouse_move`는 포인터가 그 위에 있을 때만 오는데, 가장자리 밖으로 끄는 경우를 받아야 하기 때문이다. 끌기는 여백 없이, 키보드 이동은 여백과 함께 드러내고, 클릭은 드러내지 않는다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_ui]; crate entries [hbs_shell]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 207 file(s) from 8 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 114 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
failures:
    editor::cases::every_editor_case_gives_its_requests_bytes_selection_and_rejections
    surface::editor::a_new_editor_is_idle_at_generation_zero_with_the_caret_at_the_first_offset

test result: FAILED. 119 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.57s

error: test failed, to rerun pass `-p hbs_ui --test hbs_ui`
[gate] FAIL [tests]: cargo test failed (exit 101)
```

gate의 tests 단계는 첫 실패 대상에서 멈춰 견본 예제 시험을 돌리지 않는다. 따로 돌린 `cargo.ps1 test --all-features -p hbs_ui -p hbs_shell --no-fail-fast`에서 견본 9개는 모두 통과했다.

## 계약과 다른 점, 남은 것

계약 문서가 정하지 않아 내가 읽은 것이다. 모두 [출발점]의 빈칸이고, 바꾸려면 말해 달라.

1. `Replaced { old, new }`가 맞으려면 `old.start == new.start`이어야 한다고 보았다(앞부분이 그대로라는 쌍의 뜻). 선택의 끝이 `old`의 닫힌 구간 안(`old.start`과 `old.end` 포함)에 있으면 `new.end`로 간다. 옮긴 끝이 새 글에서 CRLF 사이에 떨어지면 CR 앞으로 당긴다.
2. host가 준 `changed.end`가 캐럿 자리가 아니면, 그 앞의 가장 가까운 자리로 당긴다. host의 계약 위반에 대한 방어이고 사례는 없다.
3. 붙여 넣은 홀로 선 CR이나 지운 글자 때문에 새 글에서 CR과 LF가 이어지면, 그 사이에 떨어질 캐럿은 CR 앞에 둔다.
4. 선택이 있을 때의 낱말 지우기는 선택을 지운다. 선택이 있을 때의 위아래·낱말 이동은 머리에서 옮기고 접는다.
5. 쪽 이동에 A1.5를 넓혔다: 첫 줄의 `pageup`은 0열로, 마지막 줄의 `pagedown`은 줄 끝으로 간다. 다른 줄에서는 첫 줄이나 끝 줄에서 멈추고 가로 위치를 지킨다. 첫 줄에서 `up`한 뒤의 `down`도 지켜 둔 가로 위치로 돌아간다.
6. `CloseFind`는 바꾸기 줄도 접는다. 그래서 다음 `ctrl-f`는 바꾸기 줄 없이 연다.
7. 막대가 없을 때 `perform`의 `FindNext`, `FindPrevious`, `ToggleFindCase`, `CloseFind`, `ToggleReplace`는 키처럼 아무 일도 하지 않는다.
8. 이전·다음 단추는 끄지 않는다. 그 둘에 쓸 이유 문구가 없고, 일치가 없으면 눌러도 아무 일도 없다. 20개 Lucide 아이콘에 대소문자에 맞는 것이 없어 대소문자 단추는 고정 문구 `대소문자 구분`을 글로 보인다. 이전·다음은 `Prev`·`Next`, 닫기는 `Close` 아이콘이다.
9. 그 밖의 작은 읽기:
   - 모양(글꼴, 테마)이 바뀌면 캐럿을 드러낸다(키트의 목록·여러 줄 입력과 같다).
   - gutter를 누르면 보이는 글의 왼쪽 끝 열에 캐럿을 놓는다.
   - 두 번 누르기의 덩어리는 지점 뒤 글자의 부류다(줄 끝이면 앞 글자).
   - 포인터 아래 줄의 번호 토큰은 포인터가 gutter든 글이든 그 줄 위에 있을 때 쓴다. 지금 줄이 그 위에 있으면 지금 줄 토큰이 이긴다.
10. **찾기 칸에서의 앱 바인딩.** 찾기 칸에는 `HbsEditor` 문맥이 없다. 있으면 칸의 `ctrl-z` 같은 표 밖 키도 앱에 닿지 못한다(46.6 표 2 아래 둘째 항목에 어긋난다). 그래서 24개 보호 키 밖의 막대 키(`ctrl-f`, `ctrl-h`, `f3`, `shift-f3`, `alt-c`, `ctrl-enter`, `shift-enter`)를 앱이 같은 키로 묶으면, 바인딩이 막대 리스너보다 먼저 돈다(gpui는 바인딩을 키 리스너보다 먼저 보낸다). 계약은 이것을 정하지 않았다. 지금 셸의 고정 키와 겹치는 것은 없다.

남은 것: 실제 창에서의 모양(글꼴, 색, 막대 배치, 제어 그림 문자 글리프)과 실제 입력기는 확인하지 않았다(소유자 확인 필요). 아주 긴 줄은 통째로 배치한다(한도는 2단계 측정).

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`은 바뀌지 않았다.

## 리드에게 요청

1. **범위 밖 시험의 모순(차단).** `crates/hbs_ui/tests/surface/editor.rs` 166~167행(`a_new_editor_is_idle_at_generation_zero_with_the_caret_at_the_first_offset`)은 `Harness::new` 뒤에 `editor.frame() == &EditorFrame::default()`와 `caret_bounds(0) == None`을 단언한다. `Harness::new`는 한 프레임을 그린다. 골격은 아무것도 그리지 않아 통과했지만, 본문이 채워진 편집기는 첫 paint에서 경계·줄·캐럿을 기록하므로 어떤 올바른 구현에서도 실패한다. 같은 시험의 세대 0, 캐럿, 조합 없음 단언은 통과한다. 계약 변경으로 그 두 줄을 "그린 뒤의 기록"에 맞게 바꾸거나 빼 달라.
2. **fixture 사례의 오류로 보이는 것(차단).** `src/fixtures/cases.rs` 2211~2219행 `"paste: LF in the clipboard into a CRLF row"`의 기대가 맞지 않는다.
   - 사례는 `("ab", "\r\n")`, 캐럿 1에 `"x\ny\nz"`를 붙인다. 넣는 글 `"x\r\ny\r\nz"`(7바이트)와 바이트 `"ax\r\ny\r\nzb\r\n"`은 맞다.
   - 그런데 `selection_after`와 끝의 선택을 `c(9)`로 적었다. 넣은 글의 끝은 1 + 7 = 8(`z` 뒤, `b` 앞)이고, 9는 `b` 뒤다.
   - 다른 붙여넣기 사례(`c(4)` 셋, `c(6)`, `c(2)` 둘)는 모두 "넣은 글의 끝"에 캐럿을 둔다. 위젯은 8을 보낸다.
   - 사례를 `c(8)`로 고쳐 달라. 내가 고칠 수 없는 경로다.
3. 위 "계약과 다른 점, 남은 것"의 1~10 가운데 받아들이지 않는 것이 있으면 알려 달라. 특히 10(찾기 칸의 막대 키 보호)은 계약에 한 줄이 필요해 보인다.
4. `docs/interfaces/hbs_ui.md`의 46.2 골격 표와 46.12의 `constructed` 설명("그 프레임에 만든 줄 수")을 위 설계 결정(그린 줄 수)에 맞춰 다듬을지 정해 달라.
