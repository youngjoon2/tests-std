# S2-G7 보고
- rev: 14 | package: S2-G7 | status: done
- branch: pkg/S2-G7 | commit: 2c521f0366d66341ac585ecf758c079e2e8228a3 | gate: PASS

(report.md에 쓰지 못했다. Write 도구가 "Subagents should return findings as text, not write report files"로 거절했다. brief의 "보고"에 따라 같은 내용을 여기에 싣는다.)

## 변경 요약

### S2-G7

- **커밋**: `2c521f0366d66341ac585ecf758c079e2e8228a3`. 핵심 gate PASS. gate를 돈 트리를 그대로 커밋했다. 작업 트리는 깨끗하다.
- **한 일**: `hbstudio` 조립 1부의 본문(`hbstudio.md` 49.3~49.13)이다. 첫 실행 가능한 앱이다.
  - **시작**(`src/assembly.rs`)
    - 차례: 키맵 셋(셸, 설정 창, 키트의 보호) → 모델 여섯 → 등록 → `UiStateStore::load`.
    - 등록(패널 `탐색`, 상태 항목 셋, `COMMANDS`, `MENU`)은 창까지 `Registry`로 쥔다.
    - `Err`는 키 보호의 거절과 등록의 거절뿐이다.
    - 단계 표지 `StartError::NotInThisStage`를 지웠다.
  - **창**(`src/assembly_window.rs`)
    - UI 상태의 답이 오면 배치 글을 읽고(`layout_from_text`, `PreparedLayout::for_app`) 주 창과 셸을 연다.
    - 앱 폴더를 모르거나, UI 상태 파일을 읽지 못했거나 거절했거나, 셸이 배치 글을 거절하면 기본 배치로 열고 알림 하나를 보인다.
    - 창이 열리지 않으면 `WindowFailed`를 내고 앱이 끝난다.
    - 세션 복원: 폴더, 그다음 문서를 세션의 차례로 하나씩 열고, 끝에 활성 문서를 활성으로 한다. 최근 폴더를 쥐고, `layout_rejected`를 저장마다 다시 쓴다.
    - 모양: 설정이 바뀔 때마다 두 창에 `set_mode`와 `set_fonts`를 부르고, 값이 없거나 잘못되면 기본값을 쓴다.
    - 설정 창은 둘째 창이다.
      - 뷰에 포커스를 주고, 이미 열려 있으면 그 창을 활성으로 한다.
      - `CloseRequested`와 `OpenFileRequested`를 받는다.
      - 시스템 닫기는 `on_window_closed`로 안다.
  - **탭**(`src/assembly_tabs.rs`)
    - 문서 하나에 탭 하나와 `SourceView` 하나다. 탭 id는 문서 id로 짓고 경로를 견주지 않는다.
    - 열기, 열지 못함(알림), `Created`, 저장 안 됨 표시를 다룬다.
    - `SaveRequested`는 `save`다. `Saved`이면 차례대로:
      - 표시를 먼저 고친다.
      - `report_saved`.
      - `then_close`이면 닫기를 다시 요청한다.
      - 설정 파일이면 `Settings::reload`.
    - 실패는 언제나 먼저 `report_save_failed`이고, 그 뒤에만 디스크에서 바뀐 파일의 물음이 뜬다.
      - `다시 읽기`.
      - `덮어쓰기`: 디스크가 또 바뀌었으면 다시 묻는다.
      - `취소`.
    - 쓰는 중에 닫힌 탭의 문서는 그 저장이 끝난 뒤 닫는다.
  - **창 닫기**(`src/assembly_quit.rs`)
    - `CloseConfirmed` 뒤 쓰는 중인 저장과 설정 쓰기가 끝나기를 그 사건으로 기다린다.
    - 그사이 편집이 생겼으면 멈춘다.
    - UI 상태를 쓰고 답을 기다린다.
      - `Saved`/`SaveRefused`: 문서를 닫고, 설정 창과 주 창을 지우고, `Quit` 뒤 `App::quit`.
      - `SaveFailed`: 창이 남고 둘째 원인을 든 알림이 뜬다. 다음 닫기는 쓰지 않고 끝낸다.
  - **파일 찾기**(`src/assembly_finder.rs`)
    - 훑기의 세대마다 목록 하나를 배경 실행기에서 짓는다(id는 상대 경로, label은 이름, detail은 폴더).
    - 훑는 동안과 목록을 짓는 동안은 `pending`, 잘린 훑기는 `incomplete`다.
    - 고른 파일은 `Navigator::go_to(Start)`로 연다. 앞 목록은 배경에서 놓는다.
  - **명령과 메뉴**(`src/assembly_register.rs`, `src/assembly_commands.rs`)
    - 명령 아홉. 쓸 수 있는지의 검사는 모델과 `CommandContext`만 읽는다.
    - 경로 창: 폴더 하나, 새 경로.
    - 메뉴 다섯은 팔레트처럼 `run_command`로 돌리고, 거절은 알림이다.
  - **상태 항목**(`src/items.rs`)
    - 키트의 `StatusLabel`과 `Tooltip`으로 그리는 `Render` 엔티티 셋이다. 줄은 바뀔 때 조립이 준비한다.
    - 누르기와 `enter`/`space`로 활성: 설정 항목은 설정 창을 열고, 메시지 항목은 보인 알림을 본 것으로 한다.
  - **글**(`src/text.rs`)
    - `open_error_text`: `줄이 너무 긺: {line}줄 {bytes}바이트, 한도 {limit}바이트`, `버퍼에 남은 번호가 없음`.
    - `app_folders_text`의 `NoCall`: `앱 폴더를 알 수 없음: 이 시스템에서 앱 폴더를 물을 수 없음`.
    - 둘째 원인을 싣는 비공개 알림 함수: 앱 폴더의 폴더와 시스템의 글, UI 상태 저장소의 `kept_aside_failure`와 `write_failure`.
  - **진짜 `main`**(`src/main.rs`)
    - `current_exe` → `hbs_workspace::app_places(..).folders` → `AppInputs::new` → `gpui_platform::application().run` → `Assembly::start`.
    - `WindowFailed`를 구독하고, 엔티티를 앱이 끝날 때까지 쥔다.
    - 경로를 모름, `start`의 `Err`, `WindowFailed`는 글을 표준 오류에 쓰고 0이 아닌 끝 코드로 끝난다.
  - **시험**: `tests/start/`(launch, documents, save, disk, close, restart, status, commands, settings, paths, 손으로 쓴 UI 상태 자료 파일 `data/broken.json`, `data/refused_layout.json`)와 `tests/finder/`. 새 시험은 43개이고 `hbstudio` 시험 83개가 모두 통과한다.
  - **문서**
    - `hbstudio.md`: 머리의 상태, 49.1, 49.2, 49.3의 5, 49.14, 49.17, 49.18, 49.19 끝의 "S2-G7의 읽기" 1~18.
    - `ux.md`:
      - 1절: 알림 표의 "문서를 열지 못함" 행, 그것을 참으로 지키려고 고친 행 셋, 설정 항목 문장의 `NoCall`.
      - 2.1.2: 파일 찾기의 글.
      - 2.1.3과 4.7: 낡은 문장 하나씩.
      - 11절: 결정 22절의 두 문장, 결정 25절의 2의 글 표 더함과 글 칸 안의 `Escape`.
- **계획과 달라진 곳과 이유**: 아래 "계약과 다른 점, 남은 것".
- **주도 세션에 넘길 요청**: 아래 "리드에게 요청".

## 수용 기준별 근거

1. **계획 1.2 물결 2의 조립 시작 사례.** 모두 `tests/start/`의 시험이다.
   - **훑는 동안 셸이 그려지고 탐색이 `찾는 중`(PF-5), UI 상태의 답 전에는 창이 없음**: `launch::the_window_waits_for_the_ui_state_only_and_the_shell_is_drawn_while_the_folder_is_scanned`.
   - **`open_folder`가 손으로 쓴 행을 채움**(`expected_explorer_after_open()`): 같은 시험, `documents::enter_on_a_file_row_opens_its_tab_and_the_view_shows_its_first_lines`.
   - **파일 행의 `enter`가 탭을 열고 원문 뷰가 첫 줄 1~4를 보이고 포커스를 받음**: 같은 시험.
   - **다른 철자로 같은 파일을 부르면 그 탭이 활성이 되고 둘째 탭이 없음**: `documents::the_same_file_by_another_spelling_activates_its_tab_and_opens_no_second_one`.
   - **열지 못한 파일은 알림이고 탭이 없음**(줄 길이의 한도 포함): `documents::a_file_that_does_not_open_is_a_notice_and_opens_no_tab`.
   - **타자가 표시와 `저장 안 됨`을 켬, `ctrl-s`가 `저장 중`을 보이고 끝남, 파일 바이트**: `save::typing_marks_the_tab_and_the_item_and_ctrl_s_shows_saving_then_writes_the_bytes`.
   - **실패한 저장이 `저장 안 됨`을 지키고 원인을 보임**: `save::a_failed_save_keeps_unsaved_and_shows_its_cause`. 곧바로 거절된 저장은 알림이다: `save::a_save_refused_at_once_is_a_notice`.
   - **디스크에서 바뀐 파일의 물음과 답마다의 결과**
     - `disk::the_question_has_its_words_and_reload_takes_the_disk_text_that_undo_takes_back`: fixture의 글, 다시 읽기, 되돌리기로 앞 글.
     - `disk::overwrite_writes_the_document_and_a_second_change_asks_again`.
     - `disk::cancel_does_nothing_and_the_document_stays_unsaved`.
   - **저장 안 된 탭이 있는 창 닫기의 물음과 답마다의 결과**
     - `close::closing_with_unsaved_tabs_asks_once_and_cancel_keeps_everything`.
     - `close::dont_save_quits_only_after_the_ui_state_write_answered`.
     - `close::save_all_writes_every_unsaved_tab_and_quits`.
     - `모두 저장`에서 저장 하나가 거절될 때:
       - `close::save_all_with_a_file_changed_on_disk_keeps_the_window_whatever_the_answer`: 취소도 다시 읽기도 창을 닫지 않고 편집을 잃지 않는다.
       - `close::save_all_with_a_save_refused_at_once_ends_the_pending_close`: `Err(InProgress)`.
   - **UI 상태 쓰기가 결과를 낸 뒤에야 끝남.** 키를 settle 없이 보내 쓰기의 답 전에 `Quit`이 없음을 본다. 문서·저장소·조립의 사건을 한 기록에 모아 `["ui state saved", "quit"]`의 차례를 본다.
     - 쓰는 중인 저장을 기다림: `close::a_running_save_is_waited_for_after_dont_save`.
     - 그사이의 편집이면 멈춤: `close::an_edit_made_while_the_quit_waits_keeps_the_window`.
     - UI 상태 쓰기의 실패: `close::a_failed_ui_state_write_keeps_the_window_and_the_next_close_quits_without_writing`.
     - 탭의 `저장`과 쓰는 중에 닫힌 탭: `close::a_tab_closes_after_its_save_and_a_tab_closed_while_writing_closes_its_document_later`.
   - **같은 앱 폴더로 다시 띄우면 폴더, 탭(차례와 활성), 배치가 되살아나고 저장 안 된 글은 없음**: `restart::a_second_app_restores_the_folder_the_tabs_and_the_layout_and_no_unsaved_text`. 사라진 파일과 폴더는 알림 하나씩이다: `restart::a_session_file_that_is_gone_is_one_notice_and_the_others_open`, `restart::a_session_folder_that_is_gone_is_one_notice_and_each_file_one_more`.
   - **셸이 거절한 배치 글이 다음 끝남 뒤에도 파일에 남음**: `launch::a_refused_layout_text_is_one_notice_and_is_still_in_the_file_after_the_next_quit`.
   - **그 밖의 시작 문제**
     - `launch::a_rejected_ui_state_file_opens_the_default_layout_and_is_one_notice`.
     - `launch::unknown_app_folders_open_the_window_with_one_notice_and_the_settings_item_unavailable`.
     - `launch::a_system_without_the_known_folder_call_is_named`.
2. **설정 창과 파일 찾기**
   - **설정 창**
     - `settings::ctrl_comma_opens_the_settings_window_its_escape_closes_it_alone_and_the_main_close_both`: 둘째 창, 검색 칸의 포커스, 둘째 `ctrl-,`는 셋째 창을 열지 않음, `escape`는 그 창만, 주 창을 닫으면 둘 다.
     - `settings::the_settings_file_opens_as_a_document_and_its_save_reads_the_settings_again`: `설정 파일 열기`가 주 창에 `settings.toml`을 열고, 저장 뒤 설정을 다시 읽는다.
     - `settings::the_settings_font_sizes_reach_the_window_and_invalid_ones_draw_the_default`.
   - **파일 찾기**
     - `finder::ctrl_p_finds_opens_and_activates_the_folders_files`: 셸의 순위, 탭과 포커스, 이미 연 파일의 둘째 `ctrl-p`.
     - `finder::escape_closes_the_finder_and_focus_goes_back`.
     - `finder::while_the_folder_is_scanned_the_finder_says_searching_then_lists`.
     - `finder::more_files_than_the_bound_stop_at_the_bound`.
     - `finder::with_no_folder_the_finder_command_is_off_with_its_reason`.
   - **그 밖의 시험**
     - `commands::*`: `COMMANDS`의 줄마다 팔레트에서 제목을 쳐서 고르면 그 id가 확인된다. 쓸 수 없는 명령의 이유, 메뉴가 명령을 돌리고 거절은 알림.
     - `paths::*`: 시험 플랫폼이 답하는 경로 창으로 폴더 열기와 새 문서. 고르지 않으면 아무 일도 없다. 그 자리에 파일이 있으면 알림이다.
     - `status::*`: 메시지 항목과 설정 항목의 누르기, 셸의 알림이 경고로 듦.
3. **`NotInThisStage`가 사라짐.** `crates/hbstudio`의 `.rs`에 그 낱말이 없다. 핵심 gate는 PASS다(아래).
4. **소유자 화면 확인표 1차**(`ux.md` 12절의 목록) 가운데 이 꾸러미로 처음 볼 수 있게 된 것.
   - 이 꾸러미 전에는 띄울 앱이 없었다. 그래서 목록의 1부 항목은 모두 처음 실제 창에서 보인다.
   - 2부는 아직 볼 수 없다: 원문 편집기의 언어 도움과 그 키, 개요(S2-G9, S2-G10).
   - **1단계의 것**
     - 편집기: 캐럿, 실제 입력기의 한글 조합, 조합 중의 Tab, 임시 글꼴, 제어 그림 문자, 가장자리를 넘는 끌기.
     - Tab이 편집기 안에 머무르는 것, 키보드로 편집기에서 나가기와 문서 바꾸기.
     - 찾기 막대.
     - 저장 안 된 표시와 긴 띠의 쪽 넘김.
     - 닫기 확인.
     - 명령 팔레트가 뜨는 자리와 상자의 폭.
     - [출발점]으로 받아들인 편집, 찾기, 팔레트, IME, 그리기의 규칙.
     - 키트 부품과 셸의 모양.
     - 이미 활성인 탭을 다시 누름.
   - **2단계의 것**
     - 탐색: 배치, 행, 태그 거르기, 잘린 행, 걸린 트리 행, 누르기와 `Enter`.
     - 파일 찾기: 뜨는 자리와 상자, 순위, 마지막 줄 둘, `찾는 중`.
     - 창 닫기: 확인의 모양과 글, 실제 창의 닫기 단추와 시스템 닫기가 그 흐름을 지나는 것.
     - 창이 뜨기까지: UI 상태 파일 하나만 기다린다.
     - 디스크에서 바뀐 파일의 물음.
     - 상태 표시줄 항목 셋: 모양, 아이콘과 색조, 툴팁, 메시지 항목의 누르기.
     - 설정 창: 둘째 창의 열기와 닫기, 두 창 사이의 활성 전환, 작업 표시줄, 시스템 닫기, 컨트롤과 배너, S2-G6의 [출발점].
     - 시스템의 경로 창: 폴더 열기와 새 문서.
     - 세션 복원.
     - 줄바꿈이 없는 글의 LF.
   - **이 꾸러미의 [출발점]**(`hbstudio.md` 49.19의 S2-G7 읽기)
     - 상태 항목 줄의 폭: 키트의 툴팁 최대 폭에서 잘린다. 줄 위의 툴팁.
     - 상태 항목의 `enter`/`space`.
     - 파일 찾기의 자리 문구 `파일 찾기`와 `일치하는 파일 없음`.
     - 뿌리를 읽지 못한 폴더에서 `파일: 파일 찾기`가 `쓸 수 없음(읽지 못함)`인 것.
     - 설정 창의 창 옵션: gpui의 기본(자리, 크기, 제목 없음).
     - 새 문서 경로 창이 처음 여는 자리.
     - 테마 모드가 두 창에 드는 것: 창 없는 시험으로 보지 못했다.

## 설계 결정과 이유

- **엔티티 하나와 자식 모듈.**
  - `Assembly`는 엔티티 하나이고 상태는 비공개다(49.19의 1).
  - 일은 `assembly.rs`의 자식 모듈 여섯(`assembly_*.rs`, `#[path]`)에 나눴다. 셸의 `shell_*.rs`와 같은 꼴이다.
  - 범위가 `src/*.rs`라 하위 폴더를 쓰지 않았다.
- **팩토리와 창의 부품.**
  - 등록의 팩토리는 조립이 갱신되는 동안 `Shell::new` 안에서 돈다. 그래서 조립을 건드리지 않는다.
  - 팩토리는 공유 칸(`WindowParts`)에서 그 창의 `UiAppearance`를 얻는다. 창의 빌더가 같은 함수로 먼저 만든다.
  - 팩토리가 만든 뷰는 칸에 남고, 조립이 창이 열린 뒤 꺼낸다. 대신 세우는 값은 없다.
- **창에 닿는 길.**
  - 이벤트 처리기는 `AnyWindowHandle::update`로 주 창에 들어가 셸의 창 메서드를 부른다. 사건은 창이 돌려진 뒤에 흐르므로 이 길이 선다.
  - 명령과 메뉴의 실행은 셸이 넘긴 창을 그대로 쓴다. 미룬 실행은 그 창의 갱신 안이다.
- **구독은 사건보다 먼저.** gpui의 구독은 다음 효과부터 산다. 그래서 원문 뷰를 만들고 구독한 뒤에 탭을 열고 드러낸다. 드러내기의 알림을 잃지 않으려는 것이다.
- **쓸 수 있는지의 검사.**
  - 검사는 모델과 `CommandContext`만 읽는다. 셸의 갱신 안에서 돌고, 그때 조립도 갱신 중일 수 있어서다.
  - 이유 글의 `OneLine`은 시작에서 한 번 검사한다. 셸이 받지 않을 글이면 등록 거절이다(`Fixed`).
- **`Saved`의 차례.**
  - 표시를 먼저 고치고 `report_saved`를 부른다. 셸은 알림을 받을 때 그 탭이 저장 안 됨이면 걸린 닫기를 `Edited`로 끝내기 때문이다.
  - 이 차례를 뒤집는 변이를 넣어 `close::save_all_writes_every_unsaved_tab_and_quits`가 실패하는 것을 확인하고 되돌렸다.
- **세션의 차례.** 배경 읽기가 끝나는 차례는 정해져 있지 않다. 그래서 세션의 문서를 하나씩 연다.
- **파일 찾기의 목록.**
  - 세대마다 한 번 배경에서 짓고, 늦게 온 세대의 결과는 버리고, 앞 목록은 배경에서 놓는다(PF-3).
  - id → 상대 경로의 표도 함께 짓는다. 고른 항목의 경로를 글에서 되짓지 않으려는 것이다.
- **끝내기의 기다림.**
  - 문서와 설정의 사건마다 `check_quit`이 본다. 타이머가 없다.
  - "그사이의 편집"은 확정 때의 판과 판이 다르면서 저장 안 됨인 문서다.
- **시험이 차례를 보는 방법.**
  - `run_until_parked`만으로 보이지 않는 차례가 셋이다: 쓰기의 답 전에 `Quit`이 없음, 저장이 도는 동안의 `저장 중`, 곧바로 거절되는 둘째 저장.
  - 그래서 키를 settle 없이 보내고(`press`), 세 엔티티의 사건을 한 기록에 모은다(`Log`).
  - 곧바로 창을 지우는 닫기에는 셸의 `request_close_window`를 쓴다(`request_close`). 시험 플랫폼의 `simulate_close`는 지운 창을 다시 만지기 때문이다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S2-G7\scope.txt base=a1b38412091b66f2f47a9fe29e485c526cbac488; 30 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 30 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 307 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 394 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1227 files outside legacy/ (1225 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 65 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbstudio]; crate entries []; readers of changed files [hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 936 file(s) from 35 dep-info file(s); none under legacy/, every .rs file scanned; 225 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

`tests\hbstudio.rs`: `test result: ok. 83 passed; 0 failed`. 전체 로그는 `D:\hbstudio-wt\g1\target\s2g7-gate.log`에 있다.

## 계약과 다른 점, 남은 것

1. **파일 찾기의 두 글.**
   - `FinderSpec`은 자리 문구와 "맞는 것 없음"의 글을 요구한다. 그런데 계약, `ux.md`, 참고서 어디에도 그 글이 없다.
   - 글이 없으면 기능이 서지 않는다. 그래서 팔레트와 설정 창의 꼴을 따라 `파일 찾기`와 `일치하는 파일 없음`을 [출발점]으로 두었다.
   - `hbstudio.md` 49.14와 `ux.md` 2.1.2에 적었다. 받아들일지는 주도 세션이 정한다(요청 1).
2. **`app_folders_text`의 `Unavailable` 글.**
   - 지시는 그 공개 함수가 폴더와 시스템의 글을 보인다고 적었다.
   - 그러나 범위 밖의 `tests/surface/text.rs`가 지금 글 `앱 폴더를 알 수 없음: 시스템 오류 {code}`를 글자 그대로 본다.
   - 결정 25절의 3("공개 글 함수 없이")을 따라 공개 함수의 글은 그대로 두었다. 시작의 알림만 비공개 함수가 ` · {폴더}: {시스템의 글}`을 더한다.
   - `NoCall`의 글은 공개 함수에 넣었다. 그 갈래를 보는 시험이 없었다.
3. **`ux.md` 1절에서 더 고친 곳.**
   - 지시는 알림 표의 "문서를 열지 못함" 행만 고치라 했다.
   - 이 꾸러미가 보이는 글이 바뀐 행 셋(앱 폴더를 모름, UI 상태 파일을 받지 않음, UI 상태를 저장하지 못함)과 설정 항목 문장의 `NoCall`도 고쳤다. 고치지 않으면 화면과 문서가 다르다(`ux.md` 0절: 적히지 않은 차이는 결함이다).
   - 되돌려야 하면 그 행들만 원래대로 두면 된다. 그 내용은 `hbstudio.md` 49.14와 49.19에도 있다.
4. **상태 항목을 그리는 부품.**
   - 계획 G-9는 키트의 `StatusLabel`과 `TruncatedLabel`만으로 그린다고 적었다.
   - `TruncatedLabel`의 툴팁은 자기 글이다. 그래서 줄의 전체 글(`StatusLine::tooltip`, 49.7)을 보일 수 없다.
   - 대신 줄마다 `StatusLabel`을 키트의 툴팁 최대 폭에서 자르고, 그 위에 키트의 `Tooltip`으로 전체 글을 둔다. 색, 아이콘, 글꼴은 모두 키트의 것이다.
5. **실행 파일의 경로를 모를 때의 글**(결정 22절, 지시): `실행 파일의 경로를 알 수 없음: {오류의 글}`.
   - 그때는 보일 창이 없다. `app_places`가 경로를 받아야 앱 폴더를 알고, 지어낸 폴더나 오류를 주면 안 된다(49.15).
   - 그래서 표준 오류에 쓰고 0이 아닌 코드로 끝난다. 콘솔이 없는 실행 파일에서는 끝 코드로만 알 수 있다(요청 4).
6. **시험하지 않은 것**(`hbstudio.md` 49.17에 적음).
   - 잘린 훑기의 파일 찾기(`incomplete`): 훑기의 상한이 50 000개다.
   - 테마 모드가 창에 드는 것: 공개 표면으로 읽을 길이 없다. 글꼴 크기는 셸의 배치와 편집기의 기록으로 본다.
   - 제목 표시줄의 글: 셸의 기록에 없다.
   - 실행 파일: 빌드만 한다.
   - `Test` 대상은 "문서가 열린다" 밖을 보지 않았다(계획 G-16).
7. **`Documents::close`의 거절.**
   - 49.6의 1은 "쓰는 중이어도" 닫는다고 적었다. 그러나 작업공간은 그때 `CloseError::Saving`으로 거절한다.
   - 조립은 탭을 먼저 지우고, 그 저장이 끝나면 문서를 닫는다(49.19의 S2-G7 읽기 8).

## 의존성과 lock 변경

없음. 새 크레이트도 없고 매니페스트와 `Cargo.lock`도 바꾸지 않았다.

## 리드에게 요청

1. **`hbstudio.md` 49.19 끝의 "S2-G7의 읽기" 1~18**을 받아들일지 정해 달라. 특히 다음 넷이다.
   - 2: 파일 찾기의 두 글.
   - 3: 뿌리를 읽지 못한 폴더의 찾기.
   - 7: 상태 항목을 그리는 꼴과 키.
   - 15: 설정 창의 창 옵션. 제목과 크기를 정하지 않았다.
2. **범위 밖의 낡은 글**: 다음 계약 꾸러미(예: S2-CGc2)가 고칠 것이다.
   - `crates/hbstudio/tests/support/mod.rs`: `AppHarness`의 설명("Contract row c1 has no caller …")과 그 `#[allow(dead_code, reason = …)]`. 이제 쓰인다.
   - `crates/hbstudio/tests/support/tests.rs`: 머리의 "`AppHarness::start` is not tested here …".
3. **테마 모드를 시험할 길**: 키트나 셸의 기록에 지금 모양의 모드가 실리면 된다. 계약 변경이다.
4. **실행 파일의 경로를 모를 때 보일 곳**: 창이 없다. 필요하면 그 길을 정해 달라. 지금은 표준 오류와 끝 코드다.
5. **소유자 화면 확인표 1차**: 위 "수용 기준별 근거"의 4.
