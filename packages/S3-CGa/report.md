# S3-CGa 보고
- rev: 15 | package: S3-CGa | status: done
- branch: pkg/S3-CGa | commit: 0c3119994d56d794159332cd80eb397bc175d0f1 | gate: PASS

이 꾸러미는 행 a0만 한다(지시서의 "주도 세션의 결정", 판정 8절의 2). 행 a1은 꾸러미 S3-CGa1로 갔다.

## 변경 요약

### a0 셸 3단계

- **커밋.** `0c3119994d56d794159332cd80eb397bc175d0f1`(base `099050fda8e176fc5b607faa2dd9607b6a00cf5a`). 핵심 gate PASS.
- **한 일.**
  - 계약 55의 셸 표면(`crates/hbs_shell/src/`): 고정 키 넷(`F4` `RunStart`, `Shift-F5` `RunStop`, `Ctrl-Shift-F5` `RunRerun`, `Ctrl-Shift-M` `ShowProblems`)과 그 디스패치(진짜. `Ctrl+,`와 같은 `command_key` 길), 명령 id 넷(`RUN_START` = `shell.run.start`, `RUN_STOP` = `shell.run.stop`, `RUN_RERUN` = `shell.run.rerun`, `PROBLEMS_SHOW` = `shell.problems.show`), `RESERVED_KEYS`의 뜻을 키 전체로(상수는 그대로).
  - 하위 보기: `SubviewId`, `Subview::new`, `DocumentTab::with_subviews`, `SubviewFrame`, `TabEvent::SubviewChanged`, `Shell::set_subview`, `Shell::subview`. 대화 상자: `DialogId`, `ShellOverlay::Dialog`, `Shell::open_dialog`, `close_dialog`. 패널 보이기: `Shell::activate_panel`. 기록: `ShellFrame::metrics`, `ShellFrame::subview`, `ShellFrame: PartialEq`. 새 오류 갈래 `TabError::{UnknownSubview, DuplicateSubview, NotInThisStage}`, `ShellError::{DialogNotShown, UnknownPanel, NotInThisStage}`.
  - 골격(지시서의 "진짜와 골격"): `set_subview`, `open_dialog`, `close_dialog`, `activate_panel`, 하위 보기를 단 탭의 `open_tab`은 단계 표지를 돌려주고 아무것도 바꾸지 않는다. `subview()`와 `ShellFrame::subview`는 언제나 `None`(하위 보기를 단 탭이 열리지 않는다), `ShellFrame::metrics`는 기록하지 않아 언제나 `None`(글꼴 기록의 본문은 S3-GS). 표지는 S3-GS가 지운다.
  - fixture `src/fixtures/contract55.rs`: `expected_keymap_stage3()`(열여섯 줄과 근거: 2단계 `expected_keymap()` 열두 줄 그대로 + 손으로 쓴 네 줄), `expected_contract55_strings()`(명령 id 넷). 근거의 새 갈래 `Evidence::ZedDebuggerTable`(`src/fixtures/keys.rs`).
  - 시험: `tests/fixture/contract55.rs`(성질, 사본, 근거), `tests/surface/contract55.rs`(값, 오류 글, 네 키, 예약 키, 하위 보기 없는 탭, 탐침 V-3·V-4), S3-GS의 폴더 `tests/subviews`, `tests/dialog`, `tests/panels`(표지 시험), `tests/keys3`(비어 있음)를 `tests/hbs_shell.rs`에 이었다.
  - 문서: `docs/interfaces/hbs_shell.md`의 새 절 "계약 55 추가"(55.1~55.13)와 앞 절에서 거짓이 된 문장. `docs/spec/ux.md` 7.1·10·12절.
  - 조립: `crates/hbstudio/src/assembly_tabs.rs`의 `TabEvent` 짜 맞춤에 `SubviewChanged` 갈래(아무것도 하지 않음).
- **탐침의 답**(`hbs_shell.md` 55.11).
  - **V-3: 선다.** `surface::contract55::probe_v3_a_registrants_view_stands_in_the_kits_overlay_box_and_root_keys_reach_it`. 셸의 뿌리와 같은 꼴(키 문맥과 동작을 가진 포커스 범위, 그 아래의 내용, 마지막 자식인 키트 `overlay_layer`)에 등록한 쪽의 보기(포커스를 가진 상자와 그 안의 키트 `TextInput`)를 넣었다. 보기를 그린 경계가 `overlay-box`의 경계 안이었다. 뿌리 문맥에 묶은 네 키(`f4`, `shift-f5`, `ctrl-shift-f5`, `ctrl-shift-m`, 키트 입력 보호는 그 뒤에 등록)가 포커스가 상자에 있을 때와 입력 칸에 있을 때 모두 뿌리의 동작을 한 번씩 돌렸고 키는 받혔고 포커스는 그대로였다. 입력 칸은 그 뒤에도 글을 받았다. 보지 않은 것: 한글 조합 중(키트의 입력 보호가 앱 키를 막는다, T058 v2 결정 10).
  - **V-4: 선다.** `surface::contract55::probe_v4_hidden_subviews_keep_their_state_focus_moves_and_the_record_names_the_drawn_one`. 하위 보기 셋(저마다 포커스, 키 문맥, 키트 입력, `ScrollHandle` 목록)을 붙들고 활성 하나만 그리는 탭 보기. 처음에는 첫째만 paint되고 기록(paint 탐침)이 첫째. 첫째 입력에 글을 치고 목록을 200 DIP 내린 뒤 둘째로: 첫째는 다시 paint되지 않고, 둘째가 그려지고 기록이 둘째, 포커스가 둘째, 키가 둘째로. 셋째를 거쳐 첫째로 돌아오면 글과 스크롤 자리가 그대로, 키가 첫째로. 결론: 하위 보기의 상태는 entity(와 entity가 쥔 handle)에 두면 지켜진다. gpui element 상태는 보지 않았다(문서 55.8의 "가정하면 안 되는 것").
  - **V-6: 선다.** 소스 안 `tests::fixed_keymap_cannot_bind_reserved_keys`가 키 전체를 견주고(16줄), `fixture::the_keys_are_distinct_and_none_is_reserved`(16), 새 `surface::contract55::the_unmodified_reserved_keys_run_none_of_the_new_commands`, `fixture::contract55::ux_7_1_reserves_the_unmodified_keys_of_reserved_keys_and_no_key_of_the_map`. 1·2단계의 키 시험(소스 안 `reserved_keys_menu_and_empty_state_are_real_events`, `surface::install_keymap_binds_each_of_the_ten_keys_once_in_the_shell_context`, `tabs`의 탭 키, 키트의 7.1 대조 시험 `hbs_ui` `no_language_key_is_a_key_of_the_editor_the_find_bar_or_the_shell`, `no_editor_key_is_a_key_of_ux_7_1_except_the_tab_row_that_names_the_editor`)은 아래 목록 밖에서 고치지 않은 채 통과한다.
- **키마다 고른 근거 줄과 이유**(추측 금지 1).
  - `F4`: 참고서 §2.11 키 표의 `debugger::Start`, 문맥 "항상", 줄 35. §20.6에 같은 묶음(문맥 "없음", [키맵] 35행)이 있으나 그 문맥 칸이 code span이 아니어서 `Evidence::Zed`의 읽기(문맥 code span 하나)에 맞지 않고, 세 키가 한 표에 있으며 `ux.md` 7.1절 머리가 §2.11을 근거로 적는다.
  - `Shift-F5`: §2.11의 `debugger::Stop`, "세션 중에만", 1174. `Ctrl-Shift-F5`: §2.11의 `debugger::RerunSession`, "세션 중", 1175. §20.6은 되풀이하지 않는다.
  - §2.11의 표는 "Windows 기본 키" 표가 아니다(칸: 키, 동작, 문맥(언제 동작하는가), 줄). 근거로 쓴 까닭: 참고서 §1.1이 그 표를 키 표로 적고 `ux.md` 12절 "키" 행이 "참고서의 표는 참고서 §1.1이 적은 키 표다"라 한다. 새 갈래 `Evidence::ZedDebuggerTable { section, action, context, line }`로 적고, 근거 시험(`fixture::contract55::every_key_with_debugger_table_evidence_is_that_row_of_reference_2_11`)이 키 칸을 대소문자와 `+`·`-` 없이, 동작의 첫 code span, 문맥과 줄의 칸 글을 그대로 견준다.
  - `Ctrl-Shift-M`: §19.5의 `diagnostics::Deploy`, 문맥 `Workspace`, 키맵 698행 [키맵](`Evidence::Zed { section: "19.5", .. }`). 13.7은 문서 사이트의 [W]이고 문맥을 확인하지 못했다. 부록 1.1의 1이 적은 13.6은 글이지 표가 아니다. 기존 근거 시험이 `### 19.5 Windows 기본 키`를 그대로 읽는다(칸을 이름으로 찾으므로 "줄" 대신 "출처" 칸이어도 선다).
  - §25의 OD-13 줄은 `shift-f5`·`ctrl-shift-f5`의 문맥을 `Workspace && debugger_session`이라 적는다. 표가 아니므로 근거 시험은 §2.11 표의 칸을 본다.
- **바꾼 `ux.md`의 줄과 출처.**
  - 7.1절 표: `F4`, `Shift-F5`, `Ctrl-Shift-F5`의 근거 칸에 `참고서 §2.11`의 동작·문맥·줄을 더했다("설계 10장"은 그대로). `Ctrl-Shift-M | 문제 패널 보이기 | 참고서 §19.5 ...` 줄을 더했다(OD-14 (a), 판정 8절의 2).
  - 7.1절 글: 계약 48의 "열두 줄"을 "계약 48 뒤 ... 열두 줄이었다"로, 계약 55의 글머리(넷, 열여섯 줄, 근거, 명령을 돌림, 셸은 세션을 모름) 하나를 더했다(OD-13 (a), OD-14 (a)). 예약 키의 글을 "수식 없는 F5, F6, F9, F10, F11 ... 키 전체를 견준다"로(OD-13 (a)). `[미정] 세션 밖의 F5, F6, F11`을 "아무 일도 하지 않는다 ... Zed와 다르다"로(OD-29 (a)). 끝 표의 §13.7 줄을 "없다(3단계부터) ... 계약 55가 그 키를 받는다"로(OD-14 (a)).
  - 10절: 미정 표에서 "세션 밖의 F5, F6, F11"과 "문서의 하위 보기를 바꾸는 컨트롤"을 빼고, "3단계의 계약 계획에 주도 세션이 답해 닫은 칸" 표에 두 줄로 옮겼다(OD-29 (a), OD-12 (a)).
  - 12절 "키" 행: 참고서 §19.5, §20.6, §21.4, §22.5, §23.4, §24.5의 "Windows 기본 키" 표가 참고서의 표이고 근거는 고정 커밋의 키맵(참고서 §19.1)이라는 문장을 더했다(판정 5절의 2의 (3)). 그 아래 글에 3단계 표의 대조와 셸의 네 키의 근거 줄을 적은 글머리 하나를 더했다.
  - `ux.md`를 읽는 일곱 크레이트의 시험은 gate가 돌렸다(`hbs_shell`, `hbs_ui`, `hbs_view_explorer`, `hbs_view_settings`, `hbs_view_source`, `hbs_workspace`, `hbstudio`).
- **고친 기존 줄**(지시서 "기존 줄의 모양 바뀜").
  - `crates/hbs_shell/src/keymap.rs`: `KEYMAP` 길이 12 → 16, 네 동작과 `install_keymap`의 짜 맞춤, `RESERVED_KEYS`의 doc(값은 그대로). [keymap.rs 항목]
  - `crates/hbs_shell/src/tests.rs` 140~146행: `fixed_keymap_cannot_bind_reserved_keys`가 키 전체로 견주고 16. [tests.rs 항목]
  - `crates/hbs_shell/src/shell_tests.rs`: 고치지 않았다(예약 키 고리는 그대로 선다).
  - `crates/hbs_shell/src/fixtures/keys.rs`: 근거의 갈래 `ZedDebuggerTable`과 doc. `expected_keymap()`의 열두 줄은 그대로. [fixtures/keys.rs 항목]
  - `crates/hbs_shell/tests/fixture/mod.rs`의 시험 넷이 `expected_keymap_stage3()`을 본다: `the_keymap_equals_its_hand_written_copy`, `every_key_with_zed_evidence_is_that_row_of_reference_9_9_or_10_7` → 이름 `..._9_9_10_7_or_19_5`(8 → 9), `every_key_is_a_row_of_ux_7_1_with_its_source`(새 갈래), `the_keys_are_distinct_and_none_is_reserved`(12 → 16). [같은 항목]
  - `crates/hbs_shell/tests/fixture/contract48.rs`의 `ux_7_1_counts_twelve_shell_keys`를 지우고 `fixture/contract55.rs`의 `ux_7_1_counts_sixteen_shell_keys`로. [같은 항목]
  - `crates/hbstudio/src/assembly_tabs.rs`의 `TabEvent` match에 `SubviewChanged { .. } => {}`. [TabEvent 항목]
  - **목록 밖 하나:** `crates/hbs_shell/tests/palette/mod.rs`의 `every_row_of_the_key_table_does_its_action`. `ShellAction`을 빠짐없이 짜 맞추므로 새 갈래가 컴파일을 깬다. 계약 48 때(48.1)와 같은 꼴로 `expected_keymap_stage3()`(12 → 16)과 새 네 동작의 갈래(등록한 명령이 없어 받히고 아무 일도 없음)를 더했다. 범위(`crates/hbs_shell/tests/**`) 안이다. 인수 점검에서 받아 주기 바란다.
  - 그 밖의 기존 시험은 고치지 않았다. 다른 쓰임(`hbstudio`의 `text.rs:282`, `assembly_commands.rs:140`의 `ShellError`, `ShellOverlay`의 `matches!`)은 고칠 것이 없었다.
- **표지를 이름으로 부르는 곳**(수용 9). 소스: `src/command.rs`(갈래와 글), `src/document_tab.rs`(갈래와 글), `src/shell_tabs.rs`(`open_tab`), `src/shell_subview.rs`, `src/shell_dialog.rs`, `src/shell_panel.rs`. 시험: `tests/subviews/mod.rs`, `tests/dialog/mod.rs`, `tests/panels/mod.rs`. 모두 S3-GS의 범위(부록 4.1절)다. 문서 `docs/interfaces/hbs_shell.md`는 55.2(표면의 갈래)와 55.9(행 a0의 기록)에 이름만 적고 글을 적지 않는다: 행 a0의 기록이라 S3-GS가 지워도 거짓이 되지 않는다. `src/fixtures/**`, `tests/support/**`, `tests/surface/**`, `tests/fixture/**`, `tests/hbs_shell.rs`, 매니페스트에는 없다(`surface/contract55.rs`의 오류 글 시험은 표지를 빼고 본다). 그 밖에 S3-GS가 지울 것: `src/subview.rs`의 `#[expect(dead_code, reason = ...)]`(S3-GS가 필드를 읽으면 기대가 채워지지 않아 경고가 된다).
- **계획과 달라진 곳과 이유**(스케치와 다르게 정한 것. `hbs_shell.md` 55.13).
  1. `DocumentTab::subview(self, id, label, view, cx)`의 사슬 대신 `Subview::new(id, label, view, cx)`와 `DocumentTab::with_subviews(id, title, first, rest)`. 스케치의 꼴에서는 `DocumentTab::new`의 보기가 하위 보기를 단 탭에서 무엇인지 정할 수 없다. 첫 하위 보기를 서명으로 받으면 하위 보기는 하나 이상이고 버리는 보기가 없다.
  2. 단추 글은 `OneLine`(`FinderItem::label`과 같은 까닭: 만들 때 검사하면 오류 갈래가 없다).
  3. 스케치에 없는 오류 갈래 넷(`UnknownSubview`, `DuplicateSubview`, `DialogNotShown`, `UnknownPanel`): S3-GS가 표면을 넓히지 않게.
  4. `SubviewFrame`에 탭과 전환 띠의 경계를 더했다(S3-GS가 띠의 단추를 누를 자리).
  5. `ShellFrame`에 `PartialEq`(표지 시험이 기록 전체를 견준다).
  6. fixture는 `expected_keymap_stage3()`이 `expected_keymap()`에 네 줄을 잇는다(2단계 사본과 그 성질 시험을 고치지 않으려고). 같은 새 파일에 명령 id의 사본을 더했다.
  7. 행 a0이 정한 [출발점]과 읽기(아래 "설계 결정과 이유").
- **주도 세션에 넘길 요청**: 아래 "리드에게 요청".

## 수용 기준별 근거

(행 a0의 1~10. 행 a1의 11~18은 꾸러미 S3-CGa1의 몫이다.)

1. 고정 키 열여섯: `KEYMAP`(16), 사본 시험 `fixture::the_keymap_equals_its_hand_written_copy`(`expected_keymap_stage3()`), 근거 시험 `fixture::every_key_with_zed_evidence_is_that_row_of_reference_9_9_10_7_or_19_5`(9줄)와 `fixture::contract55::every_key_with_debugger_table_evidence_is_that_row_of_reference_2_11`(3줄), 7.1 대조 `fixture::every_key_is_a_row_of_ux_7_1_with_its_source`. 모두 핵심 gate에서 돈다.
2. 예약 키: `surface::contract55::the_unmodified_reserved_keys_run_none_of_the_new_commands`(네 명령을 등록한 셸에서 `f5`, `f6`, `f9`, `f10`, `f11`이 번지고 아무 명령도 돌지 않음), 키 전체 비교는 V-6.
3. 새 키 넷: `each_new_key_runs_its_registrants_command_once`(문서 탭 보기에 포커스, 키마다 그 명령만 한 번), `the_new_keys_run_nothing_while_their_command_cannot_run`, `the_new_keys_do_nothing_without_their_command`(사건·상태·기록 그대로), `the_new_keys_do_nothing_while_the_palette_is_shown`. 대화 상자 층이 떠 있을 때는 S3-GS의 `keys3`(본문 뒤).
4. 표지와 무변경: `subviews::opening_a_tab_with_subviews_is_not_in_this_stage_and_changes_nothing`, `subviews::choosing_a_subview_is_not_in_this_stage_and_changes_nothing`, `dialog::opening_a_dialog_is_not_in_this_stage_and_shows_nothing`, `dialog::closing_a_dialog_is_not_in_this_stage_and_changes_nothing`, `panels::activating_a_panel_is_not_in_this_stage_and_changes_nothing`(돌려줌, `frame()` 전체, 배치 상태, 포커스, 사건).
5. 1·2단계 시험(`hbs_shell`, `hbstudio`): 위 "고친 기존 줄" 말고는 고치지 않은 채 핵심 gate에서 통과.
6. V-3, V-4: 위 "탐침의 답". 핵심 gate에서 돈다.
7. `hbs_shell.md` "계약 55 추가": 표면(55.2), 동작 1~6(55.3~55.7), 보장·의무·가정하면 안 되는 것(55.8), 이 단계에 없는 것(55.9), 사례 목록(55.10), 탐침(55.11), 근거(머리, 55.3의 6, 55.12). 앞 절의 고친 문장: 머리 문단, 표면 표, 고정 키 표와 그 글, 4.4 대조표, 46.3의 하위 보기, 46.6, 46.13, 46.14, 48.3, 48.14, 48.15.
8. `ux.md` 12절 "키" 행, 7.1절(표와 글), 10절(두 칸). 근거 시험 `fixture::contract55::the_tables_the_new_keys_cite_are_reference_tables_of_ux_12`, `ux_7_1_counts_sixteen_shell_keys`, `ux_7_1_reserves_...`, `no_shell_key_is_a_key_ux_7_1_says_is_not_taken`. 일곱 크레이트의 `ux.md` 시험은 gate에서 통과.
9. 표지를 부르는 곳은 S3-GS의 범위뿐(위 목록). 물결의 폴더 넷이 `tests/hbs_shell.rs`에 이어져 있다.
10. 핵심 gate PASS(아래). 전체 gate는 주도 세션이 병합 뒤에 돌린다.

변이로 시험을 확인했다(작업 트리에서 바꾸고 되돌림, `target\a0-mut\`): `Shift-F5`가 `RUN_RERUN`을 돌림 → `each_new_key_runs_its_registrants_command_once` 실패. `KEYMAP`의 `shift-f5`를 `f5`로 → 사본 시험, 소스 안 예약 시험, 키 사건 시험 넷, `palette`의 키 표 시험 실패. `open_tab`의 하위 보기 검사를 지움 → `subviews::opening_a_tab_with_subviews_...` 실패. `command_key`의 층 검사를 지움 → `the_new_keys_do_nothing_while_the_palette_is_shown` 실패.

## 설계 결정과 이유

- 네 키의 받는 곳은 `Ctrl+,`와 같은 `command_key`(층이 있으면 아무것도, 없으면 `run_command`, 모름·쓸 수 없음은 조용히). G-24와 48.5가 같은 규칙이라 새 길을 두지 않았다. `shell.rs`의 render 사슬에 넣으면 rustfmt가 사슬 전체를 다시 들여 써서, 사슬 뒤의 문장 하나로 묶었다(동작은 같다).
- 명령 id `shell.run.start` 등: `FILE_FINDER`, `SETTINGS_OPEN`의 꼴. 시험이 `shell.` 이름공간, 서로와 계약 48의 둘과 다름, 셸의 명령 넷과 다름을 본다. 옛 어휘(`names.json`)가 아니다.
- 하위 보기를 단 탭의 `open_tab`은 행 a0에서 `InvalidTitle`, `DuplicateId`를 본 뒤 표지다. S3-GS는 그 줄을 본문(그리고 `DuplicateSubview`)으로 바꾸면 된다.
- [출발점](소유자 화면 확인표 2차, 부록 4.11절의 자리): 전환 띠의 자리(탭 본문 맨 위)와 단추 모양(키트 `Button`, 활성은 고른 모양), 하위 보기 하나인 탭도 띠를 그림, 바꿀 때 포커스가 그 하위 보기로, 연 때 `SubviewChanged`가 없음, 활성 하위 보기를 다시 고르면 사건 없음, 층이 떠 있을 때 `set_subview`의 `OverlayOpen`, 활성이 아닌 탭의 `set_subview`가 그 탭을 활성으로 함, 대화 상자의 자리(키트 층의 위 가운데)와 크기(보기가 정함), 대화 상자의 바깥 누르기는 아무것도 하지 않고 `escape`를 셸이 받지 않음, `activate_panel`이 `LayoutChanged`를 하나 보냄, 공간이 모자라 숨은 영역에는 포커스를 옮기지 않음. 키: 네 키가 실제 Windows에서 그 명령을 도는 것, 세션 밖 `F5`·`F6`·`F11`이 아무것도 하지 않는 것. TOML 탭은 하위 보기 없이 열린다(OD-12 (a)의 "하위 보기 하나").
- 읽기(주도 세션이 받거나 고친다): (1) 층이 떠 있을 때 `set_subview`는 `TabError::OverlayOpen`. 46.6(층에서 포커스를 빼앗지 않음)과 부록 1.1의 "`SubviewChanged`가 포커스가 옮겨진 뒤가 아닌 때 온다"를 가정하면 안 된다는 글을 함께 지키려면 거절이다. `TabError::OverlayOpen`의 쓰임이 하나 는다. (2) 활성이 아닌 탭의 `set_subview`는 그 탭을 먼저 활성으로 한다(`Activated` 뒤 `SubviewChanged`). (3) `activate_panel`의 검사 차례는 `UnknownPanel` → `OverlayOpen`. (4) 대화 상자가 떠 있는 동안 네 키도 아무 일도 하지 않는다(G-24의 "다른 층").
- 추측 금지(행 a0): 1은 위 "근거 줄". 2는 위 명령 id. 3은 `Subview::new`, `with_subviews`, 값 타입은 진짜, 하위 보기를 단 탭 열기는 표지, `subview()`·`ShellFrame::subview`·`ShellFrame::metrics`는 `None`(기본값이 아니라 "없음"). 4는 키트의 키 보호가 새 키를 막지 않았다(V-3. 조합 중에만 막는 것은 1단계의 규칙). 5는 위 [출발점]. 6은 아래 요청 2와 3.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S3-CGa\scope.txt base=099050fda8e176fc5b607faa2dd9607b6a00cf5a; 29 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 29 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 360 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 607 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1582 files outside legacy/ (1580 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 20 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 352 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 12 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_shell, hbstudio]; crate entries [hbs_ui, hbs_view_explorer, hbs_view_settings, hbs_view_source, hbs_workspace, hbstudio]; readers of changed files [hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/interfaces/hbs_shell.md, docs/spec/ux.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1260 file(s) from 49 dep-info file(s); none under legacy/, every .rs file scanned; 361 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 지시서 "기존 줄"의 목록 밖에서 고친 기존 시험 하나: `tests/palette/mod.rs`의 `every_row_of_the_key_table_does_its_action`(컴파일, 위).
- 스케치와 다른 이름과 꼴: 위 "계획과 달라진 곳과 이유".
- 13.7·12.6절의 이름표 차이(S3-Z1 요청 1, 판정 5절의 2의 (1), 8절의 2): 맞추지 않았다. `ux.md` 12절 "키" 행에 §19.5가 든 뒤에도 `f8`, `shift-f8`은 계약 28(`hbs_ui.md` 28.6, `ux.md` 4.1·4.8·10절)에서 "우리가 정함"이고, §19.5에서는 [키맵] 줄(문맥 `Editor`, 키맵 566-567행)이다. 키는 같고 근거의 이름표만 다르다. 이름 붙은 차이로 남고 S3-D(3단계 끝 문서)의 몫이다. `ctrl-i`(§12.4·§12.6 "확인하지 못함", §22.5 [키맵] 116행)와 §17.4의 `ctrl-r`(사이트 표기, 키맵 648행)도 같은 꼴이다.
- 남은 것: 본문(S3-GS, `hbs_shell.md` 55.9와 55.10).

## 의존성과 lock 변경

없음. 매니페스트, `Cargo.lock`, `tools/policy/`를 고치지 않았다. 새 외부 크레이트 없음. `hbs_ui`를 고치지 않았다.

## 리드에게 요청

1. **기존 시험 하나의 인수.** `tests/palette/mod.rs`의 `every_row_of_the_key_table_does_its_action`을 지시서 목록 밖에서 고쳤다(새 `ShellAction` 갈래가 빠짐없는 짜 맞춤을 깬다. 48.1의 전례와 같은 꼴).
2. **범위 밖에서 낡은 글.**
   - `docs/architecture/interfaces.md` 185행(4.4): "키맵은 상수 표 하나이고 열두 줄이다 ... 계약 48의 둘". 열여섯 줄(계약 55의 넷)로 고칠 자리다.
   - `docs/spec/ux.md` 2.1.1절 머리(128행): "1단계의 탭은 보기 하나를 담는다. 하위 보기를 바꾸는 컨트롤은 3단계에 정한다(10절)." 거짓은 아니지만(10절이 닫힌 칸으로 가리킨다) 계약 55를 가리키게 고칠 수 있다(이 행의 `ux.md` 자리 밖).
   - 설계 10장의 "참고서의 표" 글머리(1·2단계의 표만 든다): `ux.md` 12절 "키" 행에 §19.5~§24.5가 들었다.
   - 참고서 §1.1의 "19~25절은 ... 아직 인용하는 곳이 없다": 이제 `ux.md` 7.1·12절과 `hbs_shell.md` 55절이 인용한다(S3-Z1 요청 4와 같은 꼴, S3-D).
3. **3단계 키 표 여섯에서 가져오지 않는 Zed의 키.** `ux.md` 7.1절 끝에는 2단계 표의 목록만 있다. 3단계 표(§19.5~§24.5)의 가져오지 않는 키(예: §20.6 `ctrl-shift-d`, §19.5 `ctrl-r`)를 적는 자리는 그 화면의 계약 행(b1, b2, c2, d2)이나 S3-D가 정해 주기 바란다. 셸의 몫은 네 키뿐이다.
4. **읽기의 인수.** 위 "설계 결정과 이유"의 읽기 넷(층이 떠 있을 때 `set_subview` 거절, 활성이 아닌 탭의 `set_subview`, `activate_panel` 검사 차례, 대화 상자 위의 네 키).
5. **소유자 화면 확인표 2차.** 위 [출발점] 목록을 부록 4.11절의 "하위 보기", "실행 설정 화면", "키", "문제 패널" 칸에 올려 주기 바란다.
