# FX-UI1 보고
- rev: 16 | package: FX-UI1 | status: done
- branch: pkg/FX-UI1 | commit: f9c6caafd074f993e8f2d30bc9df33a568fcd58a | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일. 시험 이름 뒤 괄호는 고치기 전 코드에서 그 시험이 실패하는 자리(변이)다.

| 지적 | 한 일 | 시험 (고치기 전에 실패하는 것) |
|---|---|---|
| FR-UXA-1 (차단) | 고침. 키트에 `install_text_input_keymap_passing(cx, keys)`를 더했다. 넘긴 키는 조합 보호에서 빠진다. 조립은 셸의 `DEDICATED_KEYS`(`ctrl-s`, `ctrl-shift-f12`)를 넘긴다. 조합 중에도 안전 상태로가 돌고, Ctrl+S는 원문 보기의 조합을 확정하고 저장한다 | `fx_ui1::keys::the_safety_key_runs_while_the_editor_or_the_palette_composes`(편집기·팔레트 조합 중 `MakeSafe` 0회). `start::close::save_includes_a_pending_hangul_syllable`은 바꾼 시험이다. 옛 시험은 조합 중 Ctrl+S가 저장하지 않는다고 박아 두었다 |
| FR-ALL-03 (차단) | 먼저 재현했고 재현되었다. UI 상태 쓰기의 답에서 확정 때의 판과 다시 견준다. 그사이 편집이 있으면 창과 편집이 남는다. 그사이 시작된 저장이 있으면 그 끝을 기다렸다가 상태를 다시 쓴다 | `fx_ui1::close::an_edit_made_while_the_ui_state_is_written_keeps_the_window`(답 뒤 `quit`, 편집과 문서가 사라짐) |
| FR-UXA-2 | 고침. `Documents::set_safety_locked`를 더했다. 잠긴 동안 DUT 프로필과 벤치 파일의 편집·이동·되돌리기·다시 하기는 `EditFailure::SafetyLocked`, 저장은 `SaveError::SafetyLocked`다. 조립이 `StationEvent::Changed`마다 `!bench.safety_editable()`로 맞춘다. 설정 항목 보기와 같은 규칙이다. 원문 보기는 거절을 `편집: 쓸 수 없음(안전 항목 읽기 전용)`으로 알린다(`SourceNotice::EditRefused`) | `fx_ui1::armed::safety_files_are_read_only_in_every_view_while_armed`(무장 중 `y`가 들어가고 Ctrl+S가 씀) |
| FR-UXA-3 | 고침. `open_folder`가 다른 뿌리를 열면 그 밖의 DUT·벤치 선택과 대상을 푼다. 같은 폴더나 파일을 품은 폴더를 열면 그대로이고 세대도 그대로다 | `fx_ui1::folders::another_folder_clears_the_choices_of_the_folder_before`(다른 폴더 뒤에도 `DUT · board.dut.toml`) |
| FR-UXA-4 | 고침. 문서 탭이 활성이 될 때(처음 열 때 포함) 원문 보기의 `share_selection`을 부른다. 공유 선택이 다른 문서면 캐럿의 줄을 발행한다 | `fx_ui1::selection::the_visible_document_is_the_one_the_panels_follow`(처음 연 뒤 선택 없음, Ctrl+PageUp 뒤 다른 문서) |
| FR-UXA-5 | 고침(D-13). 단계 보기가 판을 견주지 않고 `line`만 쓴다. `MoveBlock`은 옮긴 줄을 새로 쓴다. 그래서 옮긴 카드의 새 머리 줄을 찾아 공유 선택으로 발행하고, 다음 이동이 같은 카드를 옮긴다. `hbs_view_steps.md` 4절과 5절을 고쳤다 | `fx_ui1::selection::the_steps_view_keeps_its_line_across_edits_and_moves`(편집 뒤 강조 `None`, 둘째 이동이 `이 문서의 카드가 아님`) |
| FR-UXA-6 | 고침. `Picker::set_tab_passes`를 더했고 구조 편집의 목록만 켠다. 대화 상자가 자기 Tab 차례를 돈다: 목록이나 칸 → [다음]/[적용] → [이전] → [취소]. 화면에 있는 것만 돌고, Shift+Tab은 거꾸로 돈다 | `fx_ui1::author::the_dialog_keeps_its_tab_order_choices_and_the_field_of_an_error`(목록에서 Tab 뒤 [취소]에 포커스 없음) |
| FR-UXA-7 | 고침. [이전]으로 돌아온 목록(할 일, 선언, 목록 값 칸)은 앞서 고른 항목을 강조한다. 준비한 편집이 거절되면 거절이 인용한 값의 칸으로 간다. 이를 위해 `AuthorIssue::originals`를 더했다 | 같은 시험(`relay` 대신 첫 항목이 강조됨, 거절 뒤 타입 목록으로 감) |
| FR-UXA-8 | 고침. 대화 상자가 만들어지는 동안 포커스를 가져가지 않는다. 셸의 층이 편집기를 기억하고, 닫힐 때 그 자리로 돌린다 | `fx_ui1::author::focus_goes_back_to_the_editor_when_the_dialog_closes`(닫은 뒤 편집기에 포커스 없음, `z`가 글에 안 들어감) |
| FR-UXA-9 | 고침. 같은 줄의 새 폼이 오면 칸 입력, 포커스, 행을 새 행이 올 때까지 지킨다. 받은 글을 보이던 입력은 새 글을 받고, 초안은 지킨다 | `hbs_view_command` `form::editing::after_an_applied_value_the_inputs_stay_and_tab_goes_on`(입력 엔티티가 바뀜, Tab Tab이 limit 칸에 안 감) |
| FR-UXA-10 | 고침. 발견 행은 `message_in`을 쓴다. 언어를 바꾸면 거절된 칸의 이유를 그 언어로 다시 짓는다. 구조 편집의 오류는 원인으로 쥐고, 언어를 바꾸면 다시 쓴다 | `form::editing::findings_and_refusals_follow_the_window_language`(영어 화면에 한국어 문장, 거절 이유가 옛 언어). `fx_ui1::author::the_dialog_keeps_its_tab_order_choices_and_the_field_of_an_error`의 끝(영어로 바꾼 뒤에도 한글) |
| FR-UXA-11 | 고침(D-14). 인자 폼은 다음 값을 구조 편집과 같은 이유로 `Refused`로 두고 쓰지 않는다: 선언 범위 밖의 값, 묶인 한계의 최댓값을 넘는 값, 한계에 묶였는데 0보다 작은 양. 한계의 최솟값 아래는 계획기처럼 받는다. `hbs_view_command.md` 4절 6과 E6을 고쳤다 | `form::editing::a_value_above_the_dut_limit_is_refused_and_nothing_is_written`(17 V를 원문에 씀). 옛 E6 시험은 이 시험과 `the_supplied_diagnostic_of_a_written_value_is_visible`로 나눴다 |
| FR-UXA-12 | 고침. 해석기가 거절한 TOML 문서의 텍스트 층에 발견 `toml-syntax` 하나를 둔다. 범위는 해석기의 범위이고 글은 `TOML이 아니다: {detail}` / `Invalid TOML: {detail}`이다. 계약 27.32의 2를 바꿨다(아래 "계약과 다른 점") | `hbs_workspace` `analysis::text::a_toml_document_the_parser_refuses_is_not_toml`(발견 0). `fx_ui1::files::a_toml_syntax_error_has_its_place_in_the_strip_and_the_problems`(띠에 수 없음, 문제 패널에 행 없음) |
| FR-UXA-13 | 고침. CSV 탭이 다시 활성이 되면 파일을 다시 읽는다. 이미 활성인 탭을 다시 열 때도 그렇다. 열린 CSV를 가져오기 원천으로 고르면 그 문서도 다시 읽는다 | `fx_ui1::files::a_csv_tab_reads_its_file_again_when_it_comes_back`(옛 바이트가 남음) |
| FR-UXA-15 | 고침(D-15). 문서 탭이 없을 때 복원 오류의 줄이 가운데 본문 맨 위에 서고, 그 아래에 활성 등록 패널이 그려진다. `hbs_shell.md` 206·387행 자리를 고쳤다 | `fx_ui1::layout::a_refused_layout_keeps_the_welcome_panel_usable`(환영 단추가 안 그려짐) |
| FR-ALL-19, FR-UXA-38 | 고침. (a) 예제는 통째로 만들거나 아무것도 남기지 않는다. 쓰기가 실패하면 이 호출이 쓴 파일과 폴더를 지운다. 지우기도 실패하면 `남은 폴더 {경로}: {원인}`을 붙인다. (b) 폴더를 고른 뒤 쓰기 전에 벤치 연결과 실행을 다시 본다. 쓰는 동안 시작되었으면 만든 폴더를 알린다 | `hbs_workspace` `example::tests::a_failed_write_leaves_nothing_and_the_same_parent_works_again`(둘째 시도가 "이미 있음"으로 거부됨), `example::tests::a_folder_that_cannot_be_removed_is_named_with_the_first_cause`, `fx_ui1::files::the_example_is_not_made_when_the_bench_connected_meanwhile`(폴더가 만들어짐) |
| FR-UXA-33 | 고침. 여는 한도(2 MiB, 줄 64 KiB)를 넘는 문서의 저장은 `SaveError::TooLarge`나 `LineTooLong`으로 거절한다. 원인은 여는 거절과 같은 글이다. 편집은 막지 않는다 | `hbs_workspace` `run_inputs::a_test_beyond_the_line_limit_is_not_saved_and_is_no_saved_input`은 바꾼 시험이다. 옛 시험은 한도를 넘는 줄의 저장이 디스크에 쓰인다는 것을 박아 두었다 |
| FR-UXA-37 | 고침. 세션은 저장한 적 없는 만든 문서의 경로를 싣지 않는다 | `fx_ui1::close::a_new_document_closed_unsaved_is_not_in_the_session`(세션에 `new.hbt`) |
| FR-FNB-26 | 요청. 예제에 `.gitignore`를 더하면 범위 밖 시험 `crates/hbstudio/tests/stage4/mod.rs:171`이 깨진다. "리드에게 요청" 1을 본다 |

그 밖의 변경:

- `hbs_workspace`의 `derived::toml::a_toml_document_that_is_no_tree_has_nothing_to_decode`는 "발견 없음"을 박아 두었다. 발견이 텍스트 층의 `toml-syntax` 하나뿐인 것으로 바꿨다.
- 고친 계약 문서:
  - `hbs_ui.md`: 통과 키, `set_tab_passes`
  - `hbs_shell.md`: D-15, 전용 키
  - `hbs_view_steps.md`: D-13, 옮긴 카드
  - `hbs_view_command.md`: D-14, 같은 줄의 새 폼, 언어, 구조 편집 대화 상자
  - `hbs_workspace.md`: 27.32의 2, 안전 잠금, 저장 한도, 예제, `AuthorIssue::originals`
  - `hbstudio.md`: 49.6의 2.4, FX-UI1 절
  - `ux.md`: 4.5(조합 중 전용 키), 4.7(저장 한도)
- 새 화면 라벨. 상태 낱말이 아닌 글이고, 영어 · 한국어 짝이다:
  - `Edit: {reason}` · `편집: {reason}`: 원문 보기의 편집 거절. `{reason}`은 `쓸 수 없음(안전 항목 읽기 전용)`이다.
  - `Invalid TOML: {detail}` · `TOML이 아니다: {detail}`: 명령줄과 같은 낱말이다.
  - `{cause} · Remaining folder {path}: {cause}` · `{cause} · 남은 폴더 {path}: {cause}`
  - `Example project created at {path} and not opened: Unavailable (bench connected or run in progress)` · `예제 프로젝트를 {path}에 만들었고 열지 않음: 쓸 수 없음(벤치 연결 또는 실행 중)`
  - 인자 폼의 거절은 구조 편집의 낱말을 그대로 쓴다: `Value exceeds the DUT limit` · `값이 DUT 한계를 넘음`, `Value outside the declared range` · `값이 선언 범위를 벗어남`, `Invalid declaration or argument` · `선언 또는 인자가 올바르지 않음`.
  - 저장 거절의 원인은 이미 있는 글을 다시 쓴다: 여는 거절의 `한도를 넘음: …`과 `줄이 너무 긺: …`, DUT 보기의 `안전 항목 읽기 전용`.
  - 상태 낱말은 `쓸 수 없음` 하나만 썼다(ux 3절).

## 수용 기준별 근거

1. 지적마다 위 표의 셋 가운데 하나다. 고친 지적의 시험은 핵심 gate의 선택(`hbstudio`, `hbs_workspace`, `hbs_view_command` 등)에서 돌고 통과한다. 키보드와 포커스의 지적(FR-UXA-6, 7, 8, 9)은 창 없는 gpui 시험에서 키 사건을 보내 확인한다. 포커스가 간 곳(`is_focused`, `contains_focused`)과 그린 글·프레임을 읽는다. FR-UXA-1은 조합 문맥이 걸린 칸(원문 편집기, 팔레트 검색 칸)에서 `MakeSafe`가 디스패치되는지 본다.
2. D-13, D-14, D-15는 판단대로 계약을 고쳤다.
3. 사람, 장비, 스크린샷이 필요한 확인은 수용 기준에 넣지 않았다. 아래 "소유자 확인 필요"에 적었다.
4. 핵심 gate PASS.

## 설계 결정과 이유

- **통과 키는 셸이 정한다.** 키트는 앱의 키를 모른다(AGENTS 5의 2). 받은 키를 조합 보호에서만 빼고, 바인딩이 없거나 한 키가 아닌 이름은 오류로 거절한다. `install_text_input_keymap`은 빈 목록으로 부르는 같은 함수로 남는다.
- **안전 잠금은 문서 서비스에 둔다.** 보기마다 무장을 검사하면 새 보기, AI 제안, 되돌리기가 빠진다. 서비스는 벤치를 모르므로 조립이 플래그를 맞춘다. 다시 읽기는 막지 않는다.
- **여는 한도는 저장에서 막는다.** 처음에는 편집에서 막았다. 그러자 R2 측정 예(`hbs_view_source` `examples/measure`)가 깨졌다. 그 예는 한도 크기의 문서에 글자를 친다. 붙여 넣은 긴 줄도 이유 없이 거절되었다. 저장에서 막으면 다시 열리지 않는 파일이 생기지 않고, 문서는 `저장 안 됨`으로 남는다.
- **TOML 거절은 텍스트 층의 발견이다.** 밑줄, 메시지 띠, F8, 진단 띠, 문제 패널이 모두 발견을 읽기 때문이다. `toml-syntax`는 `hbs_files`의 기술 파일 사례가 같은 거절에 이미 쓰는 철자다.
- **CSV는 다시 활성이 될 때 다시 읽는다.** 파일 감시는 없고 유휴 폴링은 금지다. CSV 문서에는 잃을 편집이 없다. 처음 열 때의 활성은 방금 읽었으므로 뺀다(`OpenTab::shown`).
- **다른 폴더의 선택.** 대상은 그 폴더의 DUT·벤치와 함께 고른 것이라 함께 푼다. 뿌리 안에 남는 파일 선택이 있을 때만 대상이 남는다. 바뀐 것이 없으면 `set`을 부르지 않는다.
- **구조 편집의 Tab.** 처음에는 키트 `FocusRegion`으로 감쌌다. 시험에서 포커스가 왼쪽 영역으로 나갔다. 겹침 층의 tab 경로가 아래 영역(차례 0~4)의 경로와 겹치기 때문이다. 그래서 실행 설정·허가 대화 상자처럼 자기 단추 차례를 직접 돈다. 조합 중인 칸에서는 Tab이 포커스를 옮기지 않는다.
- **거절이 가리키는 칸.** 먼저 인용과 같은 값의 칸, 다음으로 인용에 든 마지막 칸, 그것도 없으면 마지막 칸이다.
- **명령 패널의 입력.** 같은 문서·줄의 새 폼일 때만 입력을 지킨다.
- **예제의 원자성.** 임시 폴더를 만들고 이름을 바꾸는 길은 쓰지 않았다. Windows의 `rename`이 이미 있는 폴더를 어떻게 다루는지 확실하지 않아서다. 대신 이 호출이 만든 폴더에만 쓴다. 실패하면 이 호출이 쓴 파일을 지우고, 폴더는 비었을 때만 지운다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1989 file(s) from 76 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 409 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **FR-UXA-12의 계약.** `hbs_workspace.md` 27.32의 2에는 "발견은 없다: 해석기의 거절은 진단이 아니라 `not_toml`이다"라는 문장이 있었다. 4절 판단이 걸린 지적은 아니지만, 실패 방식을 없애는 가장 작은 길이라 그 문장을 바꿨다. `not_toml`은 그대로 있다. 다른 길을 원하면 되돌린다.
- **FR-UXA-5의 둘째 몫.** D-13만으로는 옮긴 카드가 강조를 잃었다. `MoveBlock`이 옮긴 줄을 새 줄로 쓰기 때문이다. 단계 보기가 자기 이동 뒤 새 머리 줄을 고르는 것으로 닫았다(`hbs_view_steps.md` 5절).
- **FR-UXA-6.** 팔레트와 찾기의 "Tab 소비" 규칙은 그대로다. 구조 편집의 목록만 Tab을 넘긴다(`hbs_ui.md` 46.16).
- **FR-UXA-34(물결 2)의 일부.** 원문 보기가 서비스의 거절 이유를 받는 길(`RefusalCell`)을 만들었다. 지금 이유를 보이는 것은 `SafetyLocked`뿐이다.
- **설명서.** `docs/manual/README.md`는 범위 밖이라 고치지 않았다. 흐름 1~3 장에서 맞출 것:
  - 저장 한도. 지적이 "설명서에 한도가 없다"고 적었다(FR-UXA-33).
  - 조합 중 Ctrl+S와 Ctrl+Shift+F12의 동작.
  - 무장 중 원문 보기의 거절 알림.
  - 다른 폴더를 열면 선택이 풀림.
  - CSV 탭이 다시 읽힘.
  - 인자 폼의 한계 거절.
  - 배치 복원 오류 뒤에도 환영 탭을 씀.
- **소유자 확인 필요.**
  - 실제 Windows 한국어 IME가 조합 중 Ctrl+Shift+F12와 Ctrl+S를 앱에 넘기는지(FR-UXA-1).
  - 복원 오류 줄과 환영 패널이 함께 그려진 모양(FR-UXA-15).
  - 구조 편집 대화 상자의 Tab 차례, 포커스 표시, 닫은 뒤 포커스(FR-UXA-6, 8).

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **FR-FNB-26.** 예제에 `.gitignore`(`.hbstudio/runs/` 한 줄)를 더하면 범위 밖 시험이 깨진다. `crates/hbstudio/tests/stage4/mod.rs:171`의 `assert_eq!(fs::read_dir(project.root).unwrap().count(), 4)`다(`the_welcome_project_refuses_an_existing_destination_without_changing_edited_files`). 그 줄을 5로 바꾸는 허용이나 물결 2 꾸러미를 요청한다. 코드는 `hbs_workspace::example`의 `EXAMPLE_FILES`에 한 항목을 더하는 일이다.
2. **FR-UXA-12의 계약 변경**(`hbs_workspace.md` 27.32의 2)을 확인해 달라.
3. 위 "설명서" 항목의 손질.
4. 위 소유자 확인 세 항목을 소유자 확인표에 올려 달라.

REPORT FX-UI1 f9c6caafd074f993e8f2d30bc9df33a568fcd58a gate=PASS
