# S2-CGa2 보고
- rev: 14 | package: S2-CGa2 | status: done
- branch: pkg/S2-CGa2 | commit: 8a7554dec6ede8e808c69e754babc80bc39b5008 | gate: PASS

이 꾸러미의 행은 하나(행 1)이고 이 에이전트가 혼자 했다. 아래의 수용 기준 대조는 꾸러미 전체의 것이다.

## 변경 요약

### 행 1

- 커밋: `8a7554dec6ede8e808c69e754babc80bc39b5008` (가지 `pkg/S2-CGa2`, base `27ca717eeb91ba5662563d1a4e6623537c0419b6` 위). 핵심 gate PASS(아래 "gate 출력").
- 맡은 경로: `crates/hbs_ui/**`(src, tests, examples, NOTICE.md), `docs/interfaces/hbs_ui.md`. `docs/spec/ux.md`와 `docs/spec/zed-reference.md`는 구문 색 행만 고쳤다. 그 밖의 파일, 매니페스트, lock, 정책은 그대로다.

**한 일.**

1. **트리의 행 원천(OD-46 (b)).**
   - `src/tree.rs`의 묶음 표면 `Tree::set_rows(Vec<TreeRow>)`를 지우고 원천 표면 하나만 남겼다.
   - 새 trait `TreeSource`의 메서드는 `len`, `is_empty`(주어진 함수), `row(index) -> Option<TreeRow>`, `position(id) -> Option<usize>`, `parent(index) -> Option<usize>`다. 주인이 구현하고 `Tree::set_source(Rc<dyn TreeSource>, cx)`로 준다. 편집기의 `EditorSource`와 같은 모양이다.
   - 트리는 그리는 행과 키·누르기가 닿는 행만 묻는다. 묻는 행은 물을 때마다 검사한다. 검사는 아래 차례로 하고 첫 결함 하나에서 멈춘다.
     - `MissingRow`(새 갈래): `len()` 안의 번호인데 `row`가 `None`이다. 앞 행이 없으면 다음 행도 앞 행의 번호로 이 결함이다.
     - `DepthJump`: 1단계 규칙 그대로다.
     - `WrongParent`(새 갈래): `parent`의 답이 깊이가 정하는 부모가 아니다. 앞 행보다 한 단계 깊으면 부모는 앞 행이다. 아니면 앞 행에서 원천의 `parent`를 그 깊이까지 거슬러 올라간 형제의 부모다.
     - `DuplicateId`: 뜻을 "`position(식별)`이 이 행이 아님"으로 넓혔다.
     - `EmptyLabel`: 1단계 그대로다.
   - 걸린 행은 숨기지도 고쳐 그리지도 않는다. 그 자리에 원천이 준 깊이, 갈매기 표시, 아이콘, 이름으로 그리고, 이름 뒤에 결함의 글을 `Icon::Error`와 `error` 토큰으로 붙인다. 새 필드 `TreeRowFrame::fault`가 기록한다.
   - 걸린 행은 누구에게도 이름으로 알리지 않는다.
     - 선택은 그 행에 갈 수 있지만 `Selected`를 보내지 않고 `selected()`는 `None`이다.
     - 그 행에서 키 넷, 갈매기 표시, 두 번 누르기는 사건이 없다.
     - `select(그 식별)`은 그 행의 결함을 돌려준다.
   - `set_source`는 검사도 복사도 하지 않는다. 선택이 있으면 그 식별의 `position`과 그 행·앞 행·그 부모만 묻고 선택을 식별로 옮긴다. 그 행이 없거나 걸렸으면 선택은 `None`이고 사건은 없다. 안에서 세는 세대로, 앞 원천으로 그린 행의 누르기를 버린다.
   - `tests/tree/mod.rs`를 새 표면으로 다시 썼다. 1단계의 키, 포인터, 선택, 빈 트리, 글꼴 시험은 단언을 그대로 남겼다. 새 시험은 다음을 본다.
     - 5만 행 원천의 한 프레임이 묻는 행의 수와 번호.
     - 선택이 없을 때와 있을 때 `set_source`가 묻는 횟수.
     - 5만 행 떨어진 부모로 가는 `left`가 그 사이의 행을 묻지 않음.
     - 걸린 원천 아홉이 각각 제자리에 그려짐.
     - 가운데가 빈 원천.
     - 걸린 행이 이름으로 불리지 않음.
     - 앞 원천으로 그린 행의 누르기.
   - fixture `src/fixtures/rows.rs`:
     - `RowSource`를 새로 두었다. 손으로 쓴 행 위의 `TreeSource`이고, 물은 행 번호와 `position`·`parent`의 횟수를 기록한다. `with_len`과 `with_parent`로 의무를 어기는 원천을 만든다.
     - `tree_rows_invalid()`를 `tree_sources_invalid()`로 바꾸었다. 아홉 원천이 결함 다섯 갈래를 모두 다룬다.
   - 그 밖의 시험: `tests/fixture/kit.rs`의 독립 검사기를 원천 위의 정의로 다시 썼다. `tests/surface/kit.rs`의 오류 글 시험에 새 갈래 둘을 더했다.
   - 견본 `examples/gallery/tree.rs`는 쪽의 원천 `PageRows`를 만들어 준다.

2. **구문 색 토큰.**
   - 값은 고정 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`의 `assets/themes/one/one.json`에서 읽었다. 읽은 곳은 cargo git 체크아웃이고, 그 파일의 git blob `698b8febceaf53daa45fb98eda61b1c35a8d59c6`이 커밋의 것과 같음을 확인했다. 값은 `syntax`의 여섯 키의 `color`다.

     | 행 | One Dark (줄) | One Light (줄) |
     |---|---|---|
     | syntax.keyword | #b477cf (253) | #a449ab (670) |
     | syntax.variable | #acb2be (393) | #242529 (810) |
     | syntax.function | #73ade9 (243) | #5b79e3 (660) |
     | syntax.number | #bf956a (278) | #ad6e25 (695) |
     | syntax.string | #a1c181 (348) | #649f57 (765) |
     | syntax.comment | #5d636f (203) | #a2a3a7 (620) |

   - 줄 번호는 `color`가 있는 줄이고, 키 이름은 그 바로 앞 줄에 있다. 여섯 모두 두 테마에서 `font_style`과 `font_weight`가 `null`이다.
   - 참고서 §2.2의 표에 먼저 실었다. 표 아래 문단에 읽는 법, 출처, 6.2절의 검증 대상이 아니라는 것을 적었다.
   - `ux.md` 9절의 토큰 값 표에 같은 행을 같은 자리에 더했다.
   - 테마에 `Token::SyntaxKeyword`, `SyntaxVariable`, `SyntaxFunction`, `SyntaxNumber`, `SyntaxString`, `SyntaxComment`(이름 `syntax.*`)를 더했다. 토큰 수는 105에서 111이 되었다.
   - 두 문서, 테마, 시험이 한 커밋이다. 더한 뒤에 두 문서의 여섯 행을 그 파일과 기계로 대조했고 불일치는 0이었다.
   - `ux.md` 9절 "구문 색"의 [미정] 문장을 값이 실린 곳을 가리키는 문장으로 바꾸었다. 10절의 열린 칸 "구문 색의 값"을 지우고, 닫은 칸 표의 그 행을 고쳤다.
   - 테마 시험: 기존 시험이 새 행을 그대로 본다. 새 시험 `every_color_matches_the_reference_table_too_and_it_holds_the_six_syntax_colors`는 같은 해석기로 참고서 §2.2의 표를 읽어 모든 토큰의 두 테마 값을 견주고, `syntax.*` 토큰이 꼭 여섯임을 본다.

3. **단계 표지의 고정 풀기.**
   - `tests/fixture/contract28.rs`에서 `EditorError::NotInThisStage.to_string()` 단언을 지웠다.
   - `src/fixtures/completion.rs`에서 `not_in_this_stage` 필드와 값을 지웠다.
   - `hbs_ui.md` 28.14의 fixture 줄에서 그 글을 뺐다. 28.16에 표지가 있는 곳의 표와 지워 본 결과를 적었다.
   - 덧붙여 `src/fixtures/keys.rs`의 낡은 주석 한 줄을 고쳤다. "and the stage stub's text"라고 적혀 있었지만 그런 필드는 없다.

4. **출처 줄.** `tests/support/tests.rs`는 `mod.rs`와 같은 gpui 시험 방식(`test_context.rs`, `window.rs`)을 쓴다. 여기에 `div.rs`의 키·포인터·휠 리스너로 사건을 기록하는 탐침 부품이 있다. 다른 시험 파일과 같은 정도로 옮긴 코드다. 그래서 머리에 출처 줄을 달고 `NOTICE.md`에 행을 더했다.

5. **문서.**
   - `hbs_ui.md` 46.18을 다시 썼다: 표면, 원천에 묻는 것, 검사의 때·자리·차례, 걸린 행, 원천 바꾸기와 세대, 선택, 펼침, 키, 포인터, 읽기, 기록, 보장, 호출자의 의무, 가정하면 안 되는 것, 사례 목록.
   - 같은 문서에서 다음을 고쳤다:
     - 머리의 표면 표, 46 머리 표, 46.2, 46.21의 fixture 줄.
     - "토큰 목록과 요소 대응": 111, 참고서 대조, `syntax.*` 줄.
     - 28 머리의 상태, 28.4의 종류→토큰 짝, 28.13의 새 측정.
     - 28.14, 28.16, 28.17의 요청 1에 대한 답.
   - `NOTICE.md`의 One 절을 고쳤다.

**탐침(확인할 것 7을 원천으로 다시).**
- 시험은 `probe_tree_source_of_50_000_rows_asks_for_the_painted_rows_and_reports_the_time_of_a_new_source`다.
- 행 1과 같은 탐색 화면 모양의 5만 행이다. 가운데 행을 고른 채 원천을 7번 준다.
- 시험 하나만 `--test-threads 1`로 두 번 돌렸다(값은 1회째 / 2회째).
- 빌드는 test 프로필(`opt-level` 0)이다. 이 worktree의 다른 빌드는 없었고, 다른 worktree의 빌드는 통제하지 않았다.

| 잰 것 | 최소 | 중앙 | 최대 |
|---|---|---|---|
| `set_source` 호출 하나(갱신 안), 주인이 앞 원천을 쥠 | 6 / 6 µs | 6 / 6 µs | 7 / 7 µs |
| 같은 것을 갱신 전체로(호출 + 갱신 끝에 시험 플랫폼이 그리는 프레임 하나) | 3.42 / 3.45 ms | 3.47 / 3.49 ms | 3.53 / 3.55 ms |
| `set_source` 호출 하나, 트리가 앞 원천의 마지막 손잡이를 쥠(5만 행을 풂) | 2.54 / 2.58 ms | 2.79 / 2.81 ms | 4.63 / 4.90 ms |

- 프레임 하나가 원천에 물은 행은 22다(만든 행 21, 그린 행 19). 원천의 행 수와 상관없다.
- **찾은 것.** gpui 시험 플랫폼은 알린 갱신이 끝날 때 창을 그린다. 갱신 뒤에 읽은 물음 횟수에 프레임 하나가 들어 있어서 알았다. 그래서 행 1의 `harness.update(set_rows)` 측정(22.4~27.3 ms)에도 프레임 하나(이 모양에서 약 3.5 ms)가 들어 있었다. 이번에는 호출만 잰 값과 갱신 전체의 값을 따로 적었다.
- 전경에 남는 일은 앞 원천의 메모리를 푸는 것뿐이다(표의 셋째 줄). 이것은 주인의 의무로 적었다(46.18의 "앞 원천의 메모리").

**계획과 달라진 곳과 이유.**

1. 테마 토큰의 이름이 계획 5.2와 다르다. 계획의 `SyntaxName`, `SyntaxCommand`, `SyntaxLiteral`, `SyntaxText` 대신 `SyntaxVariable`, `SyntaxFunction`, `SyntaxNumber`, `SyntaxString`이다. `Token`의 다른 변형이 모두 One 테마의 키 이름을 따르고 `name()`이 표의 행 이름이기 때문이다. 종류→토큰의 짝은 `hbs_ui.md` 28.4에 적었다. 짝을 코드로 두는 일은 S2-G1이 그리기와 함께 한다.
2. `TreeError`에 `MissingRow`와 `WrongParent`를 더하고 `DuplicateId`의 뜻을 넓혔다. 원천은 `len`과 `row`가 어긋날 수 있다. 또 `left`가 행을 거슬러 읽지 않으려면 원천이 준 부모를 확인해야 한다.
3. 원천은 `Rc<dyn TreeSource>`이고 앞 원천의 메모리는 주인이 다룬다. 키트가 `Arc<dyn TreeSource + Send + Sync>`를 받아 앞 원천을 백그라운드에서 놓는 길도 있었다. 그러면 원천에 `Send + Sync`가 붙고 편집기의 원천과 모양이 갈라져서 택하지 않았다. 측정값과 의무는 문서에 적었다.
4. 걸린 행의 처리는 이 꾸러미가 정했다. 그 자리에 결함과 함께 그리고, 선택은 가지만 이름으로 알리지 않는다. 결함을 알리는 사건은 두지 않았다. 프레임마다 같은 결함이 되풀이되기 때문이다.
5. 테마 시험이 여섯 행만이 아니라 참고서 §2.2의 표 전체를 테마와 견준다. 이것으로 "ux.md 9절의 표는 §2.2를 옮긴 것"이라는 문장을 시험이 지킨다.
6. fixture의 `tree_rows_invalid()`를 `tree_sources_invalid()`로 바꾸었다. 묶음의 거절이 없어졌기 때문이다. `tree_rows_valid()`는 그대로다.

**주도 세션에 넘길 요청.**

1. **S2-G5 지시와 계획 7.2절 5.**
   - 계획의 "only the finished batch is given to the kit tree ... checks it on the foreground"는 이제 맞지 않는다.
   - 탐색 화면은 행과 `position`·`parent`의 표를 백그라운드에서 만들어 `TreeSource`로 준다. 앞 원천의 행은 `Arc`로 나눠 쥐고 백그라운드에서 놓는다(46.18 호출자의 의무).
   - 계획 7.2절 6의 사례는 그대로 맞는다.
2. **문서 꾸러미 S2-D2.**
   - 소유자 화면 확인표 1차에 두 가지를 올리기를 청한다: 걸린 트리 행의 모양(이름 뒤의 결함 글과 아이콘)과, 이름 토큰이 범위 밖의 글과 같은 색으로 보인다는 것이다. `syntax.variable`은 두 테마에서 `editor.foreground`와 값이 같다. 이 사실은 `ux.md` 9절에 적었다.
   - 원하면 `ux.md` 2.1.3에 트리가 원천을 묻는다는 한 줄을 더한다.
3. **S2-G1 병합 뒤의 문서 정리.** `hbs_ui.md`의 28.1 오류 갈래 줄, 28.8 표, 28.16은 이 단계의 자리를 적은 기록이다. S2-G1이 갈래를 지운 뒤 문서 정리가 고친다(28.16에 적었다).

## 수용 기준별 근거

1. **5만 행 원천에서 묻는 행의 수와 원천을 바꾸는 호출.** `tests/tree/mod.rs`:
   - `a_frame_of_fifty_thousand_rows_asks_and_builds_only_the_rows_of_the_viewport`: 처음·가운데·끝을 고르고 프레임 하나를 그린다.
     - 물은 행: 그린 행 이상, 만든 행 + 1 이하.
     - 만든 행: 그린 행 + 4 이하.
     - 물은 번호: 0(높이를 재는 행)이거나 그리는 범위 바로 앞부터 범위 안.
     - `position`은 만든 행 이하, `parent`는 만든 행 + 2 이하.
   - `giving_a_source_asks_only_for_the_selected_ids_row`:
     - 선택이 없으면 새 원천에 묻는 것이 (0, 0, 0)이고 앞 원천은 읽지 않는다.
     - 선택이 있으면 행 2, `position` 2, `parent` 2 이하다(호출 안에서 센 값).
   - `left_goes_to_a_far_parent_through_the_source_without_scanning`: 49 999번 행에서 0번 부모로 가며 100..49 900의 행을 묻지 않는다.
   - 탐침이 같은 것을 측정과 함께 본다.
2. **46.18의 동작과 걸린 행.**
   - 1단계 단언을 그대로 새 표면에서 본다: `the_list_keys_move_the_selection`, `right_and_left_request_toggles_or_move_to_a_child_and_a_parent`, `enter_and_space_toggle_a_row_that_can_expand_and_activate_a_leaf`, `a_press_selects_a_chevron_press_toggles_and_a_double_press_activates`, `select_refuses_an_unknown_id_and_changes_nothing`, `the_selection_survives_a_new_source_by_id`, `an_empty_tree_shows_its_label_and_takes_no_key`, `the_frame_records_depth_expansion_selection_and_no_fault`, `the_rows_follow_the_font`, 견본의 두 시험.
   - 걸린 행: `each_faulty_row_is_drawn_in_its_place_with_its_fault`(fixture 아홉), `a_missing_row_is_drawn_as_a_leaf_of_depth_0_and_the_row_after_it_names_it`, `a_faulty_row_takes_the_selection_but_is_named_to_no_one`, `a_row_whose_id_leads_elsewhere_is_never_named_by_that_id`, `a_press_on_a_row_drawn_from_an_earlier_source_does_nothing`.
   - fixture: `each_invalid_tree_source_breaks_exactly_the_rule_its_error_names_at_its_row`, `the_row_source_answers_from_its_rows_and_counts_what_it_is_asked`.
3. **테마의 토큰 수와 두 표.** `theme.rs`의 시험 둘이 본다. `every_color_matches_the_independent_ux_table_in_both_themes`는 `ux.md` 표의 행 수가 `Token::ALL.len()`과 같은지(111)와 모든 값을 본다. `every_color_matches_the_reference_table_too_and_it_holds_the_six_syntax_colors`는 참고서 §2.2의 모든 값과 `syntax.*` 여섯을 본다.
4. **`NotInThisStage`를 지우는 변경.**
   - 그 갈래를 이름으로 부르는 곳:
     - `crates/hbs_ui/src/editor/mod.rs`: 정의, `Display`, `set_options`, `set_decorations`, `set_menu`, `perform`의 네 동작, 주석.
     - `crates/hbs_ui/tests/decorations/mod.rs`: 시험 둘과 주석.
     - `crates/hbs_ui/tests/completion/mod.rs`: 시험 셋과 주석.
     - `examples/gallery/decorations.rs`, `completion.rs`: 컴파일에 닿지 않는 주석. 계획 10.2에서 S2-G1의 범위다.
     - 문서: `hbs_ui.md` 28.1, 28.8, 28.16.
   - `tests/fixture/**`, `src/fixtures/**`, `tests/surface/**`에는 없다.
   - 지워 본 결과:
     - 그 세 범위 안 파일만 고쳐 갈래를 지웠다: 갈래와 글을 지우고, 다섯 자리의 본문을 바꾸고, 표지 시험 다섯을 지웠다.
     - `cargo check -p hbs_ui -p hbs_shell --all-features --all-targets`가 통과했다.
     - `cargo test -p hbs_ui --all-features --lib --tests`가 117 + 199 + 견본 18 모두 통과했다.
     - 그 변경은 `git checkout`으로 되돌렸고 커밋에 없다.
5. **`hbs_ui.md`.** 46.18이 새 표면, 보장, 호출자의 의무, 가정하면 안 되는 것, 사례 목록을 적는다. 28.13이 측정값을 적는다. 28.14와 28.16을 맞추었다.
6. **핵심 gate.** PASS(아래).

## 설계 결정과 이유

- **원천의 모양.** trait 하나에 메서드 다섯이다. `row`는 빌린 값이 아니라 `TreeRow`를 돌려준다. 그래서 주인은 키트의 행을 쌓아 두지 않고, 물을 때 자기 행에서 만들 수 있다. `position`은 선택을 식별로 옮기는 데 쓴다. `parent`가 있어서 `left`가 행을 거슬러 읽지 않는다.
- **검사는 물을 때 한다.** 원천 전체를 검사하면 행 수에 비례하므로 하지 않는다. 그리는 경로는 앞 행과 그 부모의 답을 다음 행에 넘겨, 같은 것을 두 번 묻지 않는다.
- **부모의 확인.** 깊이가 정하는 부모를, 앞 행에서 원천의 `parent`를 거슬러 올라 찾는다. 행을 훑지 않고도 "가장 가까운 앞 행"인지 확인된다(fixture 아홉째). 오르는 횟수는 앞 행과의 깊이 차이를 넘지 않는다.
- **세대.** 공개하지 않는 수 하나로 둔다. 사건은 식별을 싣고, 번호를 쓰는 것은 누르기뿐이다.
- **견본.** 쪽이 2 011행을 전경에서 만든다(1단계와 같다). 많은 행은 백그라운드에서 만든다고 주석에 적었다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_ui]; crate entries [hbs_shell]; readers of changed files [hbs_shell (docs/spec/ux.md, docs/spec/zed-reference.md), hbs_ui (docs/spec/ux.md, docs/spec/zed-reference.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 257 file(s) from 8 dep-info file(s); none under legacy/, every .rs file scanned; 4 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 95 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.71s
test result: ok. 117 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
test result: ok. 204 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.65s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.85s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌았고, 통과한 그대로 커밋했다. gate 앞에 따로 돌린 `cargo clippy`가 `clippy::manual_range_contains` 하나로 멈췄고, 고친 뒤에 gate를 돌렸다.

## 계약과 다른 점, 남은 것

- 계획과 다른 점: 행 1 소절의 "계획과 달라진 곳과 이유" 1~6.
- 남은 것:
  - 앞 원천의 메모리를 푸는 일은 주인의 의무로 남겼다.
  - 걸린 행의 모양과 이름 토큰의 색은 소유자가 눈으로 봐야 한다(요청 2).
  - `NotInThisStage`를 적은 문서 줄은 S2-G1 뒤의 문서 정리 몫이다(요청 3).

## 의존성과 lock 변경

없음.

## 리드에게 요청

행 1 소절의 "주도 세션에 넘길 요청" 1~3. S2-G5의 지시를 쓰기 전에 볼 것은 1이다.

ROW 행 1 8a7554dec6ede8e808c69e754babc80bc39b5008 gate=PASS