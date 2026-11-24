# S7-LANG2 보고
- rev: 16 | package: S7-LANG2 | status: done
- branch: pkg/S7-LANG2 | commit: d094a8e65a5f26e8c95c87e28edb741b3e4adc12 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

화면 글을 영어(기본)와 한국어의 짝으로 바꿨다. 열린 창과 떠 있는 겹침 층은 언어를 바꾸면 곧바로 따른다. 한국어로만 된 화면 글을 찾는 장치를 시험으로 두었다. 커밋은 둘이다: `7f1d6703`(중간), `d094a8e6`(끝).

- **`hbs_ui`**: 키트의 고정 문구를 `UiPhrase`(영어·한국어의 짝)로 바꿨다(찾기 막대의 자리 문구 둘, 대소문자·바꾸기·모두 바꾸기 단추, 툴팁 셋, 상태, `쓸 수 없음(…)` 셋, ` or more`; 완성 메뉴 `More`; 표시 띠 `{n} more lines`·`Stale`; 탭 띠의 툴팁 넷과 빈 띠 `No tabs`; 고르기 목록·콤보 상자 `Searching`; 콤보 상자 `No candidates`; 메뉴 `No items`). `Tooltip::localized`로 열린 툴팁이 창의 언어를 따른다. 편집기는 언어가 바뀌면 찾기 칸의 자리 문구를 다시 단다. 키트 오류(`InputError`, `EditorError`, `ModalError`, `TabItemError`, 표·트리)는 `message_in`으로 두 언어를 준다. 그린 글을 시험이 읽도록 `painted_text`·`text_selector`(`text:{글}`)를 더했다.
- **`hbs_shell`**: 셸 명령·디버그 명령 제목, 저장 안 된 변경·창 닫기 확인, 파일 찾기의 `More`·`{n} more`, 가운데의 `Layout restore error: {원인} · Default layout`, 하위 보기 단추를 두 언어로. 열린 파일 찾기는 언어가 바뀌면 다시 단다. `ShellNotice::QueryRejected`는 키트의 `InputError`를 그대로 싣는다.
- **`hbs_view_settings`**: `Make safe`/`안전 상태로` 단추, 범주 이름. 칸 오류 사건 `FieldRejected`·`RenderFailed`는 `[영어, 한국어]`를 싣는다.
- **`hbs_view_source`**: 알림, 띠, 표. 심각도 이름은 `StatusWord`의 선언된 짝, 층 이름과 빠른 수정 제목은 `UiPhrase`.
- **단추 다섯**: 디버그 `Pause`/`일시 정지`, 벤치 `Run preflight`/`사전 점검 시작`, 모니터 `Enter manual session limit`/`수동 세션 한계 입력`, 실행 설정 확인 단추는 저장하거나 세션을 여는 동안에도 조작 이름(`Save and run`, `Run`)을 보이고 상태 `Saving`·`Opening session`은 선언된 짝에서 읽어 새 `RunSettingsFrame::confirm_status()`로 단추 옆에 보인다.
- **`hbstudio`**: 명령 표 넷과 메뉴를 `UiPhrase`로. 고정 칸, 디버그 명령이 꺼진 이유, 판정 행에서 원문으로 갈 때의 답(`LineMiss`), 원문 탭을 보이지 못한 까닭(`ShowFailed`), 5단계 실패(`StageFailure`, `PromptFailure`), 환영 쪽 폴더 창의 물음, 디스크에서 바뀐 파일의 물음, 시작 오류(`StartError::message_in`, 실행 파일은 영어로 씀)를 두 언어로. 알림은 오류를 그대로 받아 창의 언어로 쓴다(`translated_notice`, `error_notice`).
- **시험**: `tests\lang` 14개, `tests\surface\one_language.rs` 3개, `fixtures::english`와 그 사본 시험, 단위 시험(`assembly_register::fixed_words`, `assembly_stage5::failure_words`, `hbs_ui`의 빈 탭 띠·콤보 상자 상태, `hbs_view_run`의 `settings::confirm_words`, `hbs_shell`의 `finder::a_cut_list_draws_its_last_row_in_the_window_language`). 기본 언어가 영어라 기대값을 영어로 고친 기존 시험 둘(`scenario::recorded_line`, `start::settings`).
- **문서**: `hbs_ui.md`, `hbs_shell.md`, `hbs_view_settings.md`, `hbs_view_source.md`, `hbs_view_run.md`, `hbstudio.md`의 서명, 두 언어 표, 7단계 절. `ux.md`는 고치지 않았다.

## 수용 기준별 근거

1. 표의 모든 자리를 마지막 프레임의 `text:{글}` 선택자로 읽어 한 언어의 글이 그려졌고 다른 언어의 글이 없는지 본다: `lang::source::the_subview_buttons_are_drawn_in_the_window_language`, `lang::finder::the_file_finder_is_drawn_in_the_window_language_and_follows_a_change`, `lang::finder::the_workspace_pickers_are_drawn_in_the_window_language`, `lang::source::the_find_bar_is_drawn_in_the_window_language_and_follows_a_change`, `lang::source::the_menu_and_the_mark_strip_are_in_the_window_language`, `lang::source::the_tab_strip_tooltips_are_in_the_window_language_and_follow_a_change`(빈 띠는 `hbs_ui`의 `tabs::tooltip_tests::the_empty_strip_line_is_in_the_window_language`), `lang::windows::the_settings_window_make_safe_button_is_in_the_window_language`, `lang::windows::the_settings_combo_box_draws_its_empty_list_in_the_window_language`(`찾는 중`은 `hbs_ui`의 `combobox_tests::the_list_states_are_drawn_in_the_window_language`), `lang::windows::the_welcome_folder_windows_ask_in_the_window_language`, `lang::windows::the_center_layout_restore_error_is_in_the_window_language`, `lang::commands::the_palette_gives_the_debug_reasons_in_the_window_language`, `lang::commands::the_way_from_a_verdict_to_the_source_answers_in_the_window_language`, `assembly_stage5::failure_words`.
2. `surface::one_language::the_screen_crates_show_no_text_in_korean_only`: 범위 크레이트 아홉의 제품 원문에서 영어 짝이 없는 한국어 글과 한국어 상수의 쓰임을 찾는다(지금 0건). `the_detector_lists_a_table_place_put_back_to_korean_only`: 변이 아홉(`assembly_register.rs`의 하위 보기 `Source`와 `FINDER_EMPTY`, `hbs_ui`의 `FIND_SEARCHING`·`TAB_EMPTY`·`COMBOBOX_NO_CANDIDATES`, `hbs_view_settings`의 `Make safe`, `assembly_stage5.rs`의 디버그 이유, `assembly_welcome.rs`의 예제 폴더 물음, `hbs_shell`의 배치 복원 오류의 영어 줄)을 하나씩 되살리면 그 자리를 찾아낸다. `the_detector_reads_pairs_ids_tests_and_fields`가 손으로 쓴 줄 열둘로 규칙을 고정한다.
3. `lang::commands::the_five_buttons_name_their_operation`(`Pause · Unavailable ({이유})`, `Run preflight`, `Enter manual session limit`), `hbs_view_run`의 `settings::confirm_words::the_button_names_its_operation_and_the_state_stands_beside_it`.
4. 찾기 막대(열려 있던 툴팁 포함), 파일 찾기, 탭 띠 툴팁, 설정 창 단추, 키트·셸 차원의 콤보 상자 상태 줄·빈 탭 띠·잘린 목록.
5. 핵심 gate PASS.

## 설계 결정과 이유

- 키트와 셸은 `hbs_schema`를 모르므로 짝을 `UiPhrase`로 둔다. 키트와 셸의 고정 어휘가 선언된 짝과 같은지는 `hbstudio`의 `lang::commands::the_kit_and_shell_fixed_words_are_the_declared_pairs`가 본다.
- 그린 글은 gpui 디버그 선택자(`debug_bounds`)로 읽는다. 화면을 읽는 도구는 쓰지 않는다.
- 오류는 값으로 옮기고 보이는 곳에서 번역한다.
- 실행 파일의 시작 오류는 설정을 읽기 전이라 영어로 쓴다.
- 장치는 어휘 수준이다(많이 드는 쪽). 예외 표시는 두지 않았다.
- 단추는 조작의 이름이고 상태는 단추 옆의 상태 표로 옮겼다. 디버그 이유의 영어는 `Not possible at the current debug position`.

## gate 출력

```text
[gate] Compiled sources: 1862 file(s) from 67 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 401 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 조립을 지나 그린 글로 확인하지 못한 여섯 자리(`탭 없음`, 설정 창 콤보 상자의 `찾는 중`, 파일 찾기의 잘림 이유, `팩 확인 창 없음`, 판정 행에서 원문으로 갈 때의 답, 환영 쪽 물음)는 키트·단위 시험이나 탐색기의 답 글로 확인했다.
- 범위 밖 크레이트의 한국어 전용 후보(같은 규칙으로): `hbs_workspace`(`form.rs` 11, `setup_write.rs` 10, `project.rs` 2, `analysis.rs` 2, `registry.rs` 1, `example.rs` 1), `hbs_station`(`lib.rs` 9, `monitor.rs` 6, `bench.rs` 4), `hbs_view_diagram`(`timeline.rs` 12, `view.rs` 1, `drawing.rs` 1), `hbs_view_problems`(`labels.rs` 7, `view.rs` 4), `hbs_view_command` 2, `hbs_view_steps` 1, `hbs_view_review` 1, `hbs_view_results` 1, `hbs_runs` 1. 일부는 파일에 쓰는 글이거나 거짓 양성일 수 있다.
- `hbs_view_bench`의 실제 승인 시험은 `hbs_cli`의 예제 `approval_session.exe`를 쓴다. 낡은 빌드가 남아 있으면 실패하고 다시 지으면 통과한다.
- 소유자 확인 필요: 두 언어에서 글이 칸에 맞는지, 영어로 길어진 단추·툴팁의 배치, 실행 설정 확인 단추 옆 상태 표의 배치.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 새로 정한 영어 낱말(ux 3절·7.1절에 정해진 것은 그대로 썼다): 하위 보기와 찾기(Steps, Diagram, Settings fields, Find file, No matching files, Choose DUT profile, Too many entries; only some are shown, More, {n} more), 찾기 막대(Find, Previous match, Next match, Match case, Replace all, Unavailable (No search text / Searching / No matches), ` or more`), 띠와 메뉴({n} more lines, No candidates, No items, Previous tab, Next tab, No tabs), 가운데와 확인(Layout restore error: {원인} · Default layout, Save changes to '{title}'?, Save changes to {list}?), 단추(Run preflight, Enter manual session limit, Pause), 디버그 이유(No source test tab, No record position to step to, Not possible at the current debug position), 판정 행에서 원문으로(A newer navigation request exists 등 여덟), 조립의 실패(The source window is unavailable 등 여섯), 폴더 창(Choose a folder for the new example project, Choose a folder for the bench settings file), 그 밖(Breakpoint · {}, Completion: {}, Quick fix: {}), 시작 오류(Could not register keys, Could not register, Could not open the window), 키트 오류(Editor text could not be drawn, Input text could not be drawn 등).
2. 범위 밖 한국어 전용 후보를 다음 꾸러미에서 다뤄 달라. 장치를 넓히려면 `tests\surface\one_language.rs`의 `SCANNED`에 크레이트를 더한다.
3. ux 3절 표의 변경은 요청하지 않는다.

REPORT S7-LANG2 d094a8e65a5f26e8c95c87e28edb741b3e4adc12 gate=PASS
