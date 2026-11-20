# S1-G1a 보고
- rev: 14 | package: S1-G1a | status: done
- branch: pkg/S1-G1a | commit: d260d3461515ac38eb9c27939ee68a1974a121a8 | gate: PASS

수정 회차 1이다(`fix.md`, reviewed_commit `93016f7`). 이 보고를 `D:\hbstudio-wt\coord\packages\S1-G1a\report.md`에 쓰려 했지만 도구가 거부했다(하위 에이전트는 보고 파일을 쓸 수 없다고 함). brief의 지시대로 같은 내용을 이 메시지에 담는다. 첫 회차에서도 같은 이유로 막혔다. 보고한 커밋 `93016f7`과 주도 세션의 병합 `4e227e6` 위에 커밋 하나(`d260d34`)를 더했다. 범위 파일의 base는 `324c765`다. worktree `D:\hbstudio-wt\g1`의 작업 트리는 깨끗하다.

## 변경 요약

수정 회차에서 한 일:

- **F1 (고침).** `crates/hbs_ui/tests/surface/editor.rs`의 시험 `a_new_editor_is_idle_at_generation_zero_with_the_caret_at_the_first_offset`.
  - 빈 frame과 `caret_bounds(0) == None` 두 단언을 그리기 전의 편집기로 옮겼다. 시험은 같은 창의 `Harness::update` 안에서 편집기 하나를 더 만들고, 그리지 않은 채 `frame() == &EditorFrame::default()`와 `caret_bounds(0) == None`을 본다. 그래서 "첫 paint 전에는 경계가 없다"는 성질이 이 시험에서 계속 시험된다. 그리지 않은 편집기의 `bounds_for_range`가 `None`인지는 `tests/editor/ime.rs`의 `candidate_bounds_are_none_before_the_first_paint_and_inside_the_viewport_after`도 따로 본다.
  - `Harness::new`가 그린 편집기에는 올바른 위젯에서 성립하는 단언을 두었다.
    - 세대 0, 캐럿 0, 조합 없음
    - `bounds`·`gutter`·`text`가 있다.
    - 막대가 없다(`find_bar == None`, `Hidden`).
    - `total_rows == 2`이고 그린 줄은 0과 1이다.
    - 포커스가 없고, 조합 밑줄과 일치도 없다.
    - `caret_bounds(0)`이 글의 보기 영역 안에 있다.
  - 이 시험이 잡는 변이는 둘이다. 그리기 전에 기록을 채우는 위젯, 그리고 첫 paint에서 기록이나 캐럿 자리를 남기지 않는 위젯.
- **F2 (고침).** `crates/hbs_ui/src/fixtures/cases.rs`의 사례 `"paste: LF in the clipboard into a CRLF row"`에서 끝의 선택과 요청의 선택을 `c(9)`에서 `c(8)`로 바꿨다. 넣은 글 `"x\r\ny\r\nz"`(7바이트)를 1에 넣으면 끝은 8이다. 다른 줄은 고치지 않았다.
- **F3 (고침).** `crates/hbs_ui/NOTICE.md`의 GPUI 표에 S1-G1b 보고서 "리드에게 요청" 1의 줄을 넣었다.
  - `src/modal.rs`: 기존 줄에 "and the box"와 `crates/gpui/src/elements/canvas.rs`를 더했다.
  - `src/tabs.rs`: 기존 줄은 `src/menu.rs`와 함께 쓰는 줄이라, 거기에 `div.rs`를 더하면 menu에도 붙는다. 그래서 `src/tabs.rs`만의 줄(표시, hover, 겹친 툴팁. `crates/gpui/src/elements/div.rs`)을 따로 두고, 위 줄에 더하는 것이라고 적었다.
  - `src/picker.rs`, `src/table.rs`·`src/tree.rs`의 줄은 보고서의 표 그대로다.
  - 견본 줄에는 `editor`를 함께 넣었다: `examples/gallery/{editor,picker,table,tree,modal,tabs}.rs`. 이 꾸러미의 `examples/gallery/editor.rs`도 `#[cfg(test)]`에서 같은 `test_context.rs`의 창 없는 시험 짜임을 쓰는데, 첫 회차에 그 줄을 빠뜨렸다(LC-3).

첫 회차의 구현(바뀌지 않았다):

- `src/editor/`를 채웠다.
  - `mod.rs`: 공개 표면, 위젯 상태, 동작, 찾기, 원본 바꾸기, 주인의 편집. `EditorError::NotInThisStage`는 없앴다.
  - `text.rs`: 원본을 줄, 캐럿 자리, 글자, 낱말로 읽는다.
  - `rules.rs`: 46.7의 편집 규칙.
  - `layout.rs`: 한 줄의 표시 글(탭 자리, 제어 그림 문자, 위치와 x의 대응).
  - `element.rs`: 그리기, gutter, frame 기록, 찾기 막대, 포인터 리스너.
  - `input.rs`: 키트의 `InputBuffer` 위에 둔 입력 handler.
- `input_buffer.rs`에는 더한 것만 있다: `load_row`, `target_bytes`, `mark_original`, `anchor`와 시험 하나. `input_focus.rs`는 바꾸지 않았다.
- `input_keymap.rs`: `install_text_input_keymap`이 `EDITOR_KEYMAP`에서 보호 키 24개에 없는 줄마다 `HbsEditor` 문맥의 `NoAction`을 더한다(46.6).
- `examples/gallery/editor.rs`: 편집기 견본 쪽과 `#[cfg(test)]` 사건 시험 넷.
- `tests/editor/`: 골격 시험을 동작 시험으로 바꿨다.
  - `cases.rs`: 293개 사례
  - `frame.rs`: frame 기록 11개
  - `keys.rs`: 키 표 6개
  - `ime.rs`: 입력 핵과 조합 7개
  - `find.rs`: 찾기 4개

## 수용 기준별 근거

1. **사례 되풀이.** `editor::cases::every_editor_case_gives_its_requests_bytes_selection_and_rejections`가 사례마다 새 `TestAppContext::single()`에서 되풀이한다. 비교하는 것은 요청, 바이트, 선택, 조합, 찾기 상태, 클립보드, `Rejected`·`FindRequested`·`ReplaceRequested`다. F2를 고친 뒤 293개가 모두 같다. 되풀이에 IME 묶음과 포인터 묶음이 드는지는 `the_replayed_cases_hold_the_ime_and_pointer_groups`가 본다.
2. **frame 기록.** `editor::frame`의 시험이 계획 1.3절 첫 칸의 항목을 하나씩 본다.
   - 5만 줄에서 보이는 줄만 그리고 만든다: `fifty_thousand_rows_...`
   - 캐럿, 선택, 조합, 일치의 사각형이 보기 영역 안이고, 그린 일치만 기록된다: `caret_selection_composition_and_matches_...`, `find::more_ranges_than_the_limit_...`
   - gutter의 줄 번호: `the_gutter_numbers_...`
   - 지금 줄과 포인터 아래 줄: `the_active_row_...`
   - 캐럿 드러내기와 여백: `keyboard_moves_keep_the_scroll_margins`
   - 탭과 홀로 선 CR의 자리: `a_tab_reaches_its_stop_...`
   - 가로 폭: `the_horizontal_extent_...`
   - 마지막 줄을 맨 위로: `the_last_row_can_be_scrolled_...`
   - 글꼴 12·16·24와 두 테마: `every_font_size_and_both_themes_...`
   - 두 축의 스크롤 막대: `the_kit_scroll_bars_scroll_both_axes`
   - 가장자리 클릭과 끌기: `a_click_near_the_edge_...`
   - 찾기 막대의 자리: `the_find_bar_takes_its_place_...`
   - 후보 경계가 첫 paint 전에는 `None`이고 그 뒤에는 보기 영역 안: `ime::candidate_bounds_are_none_before_the_first_paint_...`와 F1로 고친 surface 시험
3. **하나의 입력 핵.** `editor::ime::the_text_input_and_the_editor_reject_the_same_ranges_with_the_same_error`가 입력 함수 넷을 두 입력에 돌린다. 둘 다 같은 `InputError`를 내고, 아무것도 바꾸지 않으며, 요청도 없다.
4. **키 표.** `editor::keys`가 표 1과 표 2의 줄마다 동작을 본다. 찾기 칸에 포커스가 있으면 표 1의 줄은 동작하지 않는다. 표에 없는 키는 앱 바인딩에 닿는다. G-3의 두 시험(`fixture::editor`)도 통과한다.
5. **견본.** 병합 뒤의 견본 시험 18개가 모두 통과한다. 그 가운데 `editor.rs`의 `#[cfg(test)]` 넷이 쪽의 사건을 본다.
6. **입력 핵 파일과 확인할 문장 5.** `input_buffer.rs`에는 더한 것만 있다. 기존 입력 시험(병합 뒤 lib 116개)은 고치지 않은 채 통과한다. 확인할 문장 5는 첫 회차의 처음에 확인했고 맞다. 편집기는 `scrollbar.rs`와 `list.rs`를 고치지 않고, `ScrollHandle` 하나에 붙인 키트 `Scrollbar` 둘로 두 축을 쓴다.
7. **골격 표시.** `crates/hbs_ui` 아래에 `NotInThisStage`가 하나도 없다(grep 결과 0).
8. **NOTICE.** 이 꾸러미의 파일 줄(`src/editor/element.rs`, `input.rs`, `layout.rs`, `tests/editor/*.rs`, `examples/gallery/editor.rs`)과 S1-G1b가 보고한 줄(F3)이 있다. GPL 소스는 열지 않았다.
9. **gate.** 커밋 `d260d34`에서 핵심 gate가 PASS다. `hbs_shell`의 시험(11개, 38개)도 함께 돌았다.

## 설계 결정과 이유

- **F1의 시험 짜임.** `Harness::new`는 언제나 한 프레임을 그린다. 그래서 그리기 전의 상태를 보려면 그리지 않는 편집기가 하나 더 있어야 하고, 같은 창에서 `Harness::update`로 만든다. `ime.rs`의 후보 경계 시험과 같은 방법이다.
- 그린 편집기의 단언에는 두 가지만 쓴다: 46.12의 기록 표가 정하는 것과 `caret_bounds`의 문서. `frame.caret`은 단언하지 않았다. 계약은 "그린 캐럿"이라고만 적었고, 포커스가 없을 때 그것을 기록하는지는 이 구현의 읽기이기 때문이다.
- **F3의 `src/tabs.rs` 줄.** 기존 줄을 고치지 않고 따로 둔 이유는 위 변경 요약에 적었다.
- 첫 회차의 결정(편집의 길, 묶음, 조합, 그리기, 표시 글, frame 기록, 찾기 막대, 포인터)은 바뀌지 않았다. `constructed`는 그 프레임에 그린 줄 수다(결정 10절 요청 4).

## gate 출력

```
[gate] Selection: owners of changed files [hbs_ui]; crate entries [hbs_shell]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 207 file(s) from 8 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 116 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
test result: ok. 166 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.70s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.75s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

(gate는 커밋한 상태에서 다시 돌렸다. inputs 단계의 출력은 "base=324c765...; 18 changed path(s)", paths 단계는 "18 changed path(s) authorized"다. 전체 출력은 `D:\hbstudio-wt\g1\target\gate-fix1.txt`에 있다.)

## 계약과 다른 점, 남은 것

- 이 회차가 계약을 바꾼 곳은 결정 10절의 요청 1과 2, 둘뿐이다. `tests/surface/editor.rs`의 시험 하나(F1)와 `src/fixtures/cases.rs`의 사례 하나(F2)다. F1에는 그 시험에 쓰는 `UiAppearance` import 한 줄이 따른다. 두 파일의 다른 곳은 고치지 않았다.
- 첫 회차 보고의 "계약과 다른 점" 1~10은 받아들여졌다(결정 10절). 이 회차에서 고친 것은 없다.
- 남은 것: 실제 창에서의 모양과 실제 입력기는 확인하지 않았다(소유자 확인 필요). 아주 긴 줄은 통째로 배치한다. 한도는 2단계의 측정이 정한다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 보고 파일 쓰기가 막혀서 이 메시지에 담았다. `report.md`에는 이 내용을 그대로 넣어 달라.
