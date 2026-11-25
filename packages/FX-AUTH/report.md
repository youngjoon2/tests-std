# FX-AUTH 보고
- rev: 16 | package: FX-AUTH | status: done
- branch: pkg/FX-AUTH | commit: 3b115650e71b6e5607701fa6104d7ec1d0552ef7 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일:

- **FR-UXA-53 — 고침.** `.hbt` 원문의 오른쪽 단추, `Shift+F10`, 메뉴 키가 같은 문맥 메뉴를 연다. 메뉴의 차례는 잘라내기, 복사, 붙여넣기, 모두 선택, 구조 편집이다. 고를 수 없는 항목은 숨기지 않고 `쓸 수 없음(이유)`로 꺼진다(`선택 없음`, `클립보드에 글 없음`, `테스트 파일이 아님`). 키보드로 열면 메뉴는 캐럿에 뜬다. `Esc`로 닫히고 포커스는 원문에 남는다. 구조 편집 항목은 메뉴를 연 줄에서 구조 편집 대화 상자를 연다. 시험은 `hbstudio`의 `fx_auth::context_menu::{the_right_button_opens_the_context_menu_in_each_language, the_keys_open_the_menu_at_the_caret_and_its_items_act, the_structure_item_of_a_file_that_is_no_test_says_why}`다. 고치기 전 코드에서는 오른쪽 단추가 메뉴 없이 바로 `AuthorLine`을 보내서 `menu()`가 `None`이었다. `shift-f10`·`menu` 키는 아무 일도 하지 않았다. 그래서 세 시험 모두 실패한다.
- **FR-UXA-54 — 고침.** 커서가 값을 쓴 키워드 줄에 있으면 명령 패널이 그 줄의 값 폼을 보인다. 대상 줄은 `within`, `wait`, `wait until`, `expect`, `always`, `never`, `watch`, `repeat`, `test`, `step`이다. 값은 해석기·계획기와 같은 규칙으로 검사한다: 시간은 `Quantity::to_nanos`, 횟수는 `0..=MAX_REPEAT`, 제목은 해석기가 같은 제목으로 다시 읽는지 본다. 맞지 않는 값은 이유와 함께 거부한다. 편집은 그 값의 바이트 하나만 바꾼다(`ReplaceToken`). 시험은 다음과 같다.
  - `hbs_plan`의 `keyword_form::{a_keyword_line_has_the_form_of_the_values_it_writes, a_toleranced_contains_and_matches_value_is_kept_as_written}`
  - 속성 시험 `keyword_form::replacing_a_value_of_the_form_changes_only_its_bytes`
  - `hbstudio`의 `fx_auth::value_form::the_values_of_a_keyword_line_are_edited_in_the_command_panel`(두 언어)

  고치기 전 코드에서는 `form`이 키워드 줄에 `NotACommand`를 답해서 모두 실패한다. `stage3::behavior`의 두 시험은 키워드 줄이 `NotACommand`라고 박아 두었다. 그 기대를 키워드 폼으로 고쳤다(`test`, `wait` 줄).
- **FR-UXA-58의 골격 — 일부 고침과 요청.**
  - 고친 몫:
    - `hbs_workspace::new_test_skeleton(language)`: `test New test` / `test 새 테스트`와 LF 하나. 표준 꼴이고 해석기·정적 검사의 진단이 없다.
    - `Documents::create_with`: 새 문서가 그 글로 시작한다. 되돌릴 것이 없고, `dirty`이고, 파일은 쓰지 않는다.
    - 새 팔레트 명령 `파일: 새 테스트` / `File: New test`: `.hbt`를 골격으로 시작한다.
  - 시험: `hbs_workspace`의 `fx_auth::{the_skeleton_is_one_test_in_the_standard_form_without_a_finding, a_document_created_with_the_skeleton_starts_with_it}`, `hbstudio`의 `fx_auth::skeleton::a_new_test_file_starts_with_the_skeleton_of_one_test`(두 언어). 고치기 전에는 새 테스트 파일이 비어 있어 실패한다.
  - 요청한 몫: `파일: 새 문서` 자체는 여전히 빈 문서다. 처음에 `새 문서`가 골격으로 시작하게 했더니 범위 밖 시험 셋이 깨졌다. `stage6::author`의 두 시험(`bytes(&h).is_empty()`, 빈 파일에서 쓰는 ADR 0037 B 시나리오)과 범위 안의 `start::paths` 하나다. 그래서 `새 문서`는 되돌리고 새 명령으로 냈다(아래 "리드에게 요청" 1).
  - 이름·확장자의 몫은 FX-UI1b가 이미 했다(`new.hbt`, 확장자 없는 이름에 `.hbt`). 재현되지 않아 이의로 둔다. 근거는 `fx_ui1b::palette::a_new_document_without_an_extension_is_a_test`다.
- **FR-UXA-50, FR-GAP-21 — 고침.**
  - 프로젝트 폴더마다 마지막 DUT 프로필, 벤치 파일, 대상을 UI 상태의 세션에 둔다(`SessionState::choices`, 판 1의 선택 멤버 `choices`).
  - 다시 열 때 파일이 그대로 있으면 되살린다. 상태 표시줄의 그 단추가 ` · 되살림` / ` · Restored`를 붙인다.
  - 파일이 없거나 읽지 못하면 되살리지 않는다. 다른 것을 고르지 않고 `선택 안 됨`으로 남는다. 이유는 알림 `DUT 프로필 되살리지 않음: {경로} · 파일 없음`으로 보인다.
  - 다른 프로젝트는 자기 선택을 쓴다. 새 설정 키는 없다.
  - 시험: `hbs_workspace`의 `fx_auth::{the_choices_of_each_folder_are_kept_in_the_session_text, choices_over_the_bounds_are_refused, a_restored_choice_is_marked_until_it_is_changed, the_memory_keeps_each_folder_once_most_recent_first, the_remembered_files_still_there_are_restored, a_restore_overtaken_by_a_choice_or_a_folder_changes_nothing}`, `hbstudio`의 `fx_auth::remembered::{the_last_choices_of_the_folder_come_back_marked_restored, a_remembered_file_that_is_gone_is_not_restored_and_says_why, each_project_folder_restores_its_own_choices}`(앞의 둘은 두 언어).
  - 고치기 전에는 재시작 뒤 문맥이 비어 있어 실패한다. UI 상태 글에 `choices` 멤버가 없어 자료 파일 읽기도 거절된다.

변경한 곳:

- `hbs_ui` 편집기
  - `MenuPurpose::Context`, `EditorAction::OpenContextMenu`, `CONTEXT_MENU_KEYMAP`(`shift-f10`, `menu`)
  - `ContextItem`, `DocumentEditor::{clipboard_items, show_context_menu}`
  - 고를 수 없는 메뉴 항목: 그리기, 건너뛰기, 받지 않기. `EditorMenuRowFrame::available`
  - 문맥 메뉴는 한 번 누르면 받는다
  - 오른쪽 단추는 선택 밖이면 캐럿을 옮기고 포커스를 준다
- `hbs_view_source`: 문맥 메뉴를 짓고 받는다. `CONTEXT_EDIT_STRUCTURE`, `CONTEXT_NOT_A_TEST_FILE`
- `hbs_plan`: `FormCommand::Keyword { keyword }`와 `form/keyword.rs`
- `hbs_view_command`
  - `FieldKind::{Duration, Title}`
  - 키워드 폼의 행: `키워드 줄 · …`, `값 폼`, 칸 이름표
  - 시간, 제목, 횟수의 검사
- `hbs_workspace`
  - `ProjectChoices`, `Restored`, `RestoreRequest`/`RestoreCheck`, `NotRestored`/`RestoreFault`/`RememberedFile`, `PROJECT_CHOICES_MAX`
  - `WorkspaceContext::{restore, remember, remembered, set_remembered, open_project, finish_restore, project}`, `ContextSnapshot::restored`
  - UI 상태 글의 `session.choices`
  - `Documents::create_with`, `new_test_skeleton`, `NEW_TEST_TITLE`
  - 키워드 폼의 도움말은 없음
- `hbs_shell`: `set_context_restored`, `CONTEXT_RESTORED`, `ShellFrame::{context_restored, context_shown}`
- `hbstudio`
  - 기억과 되살림의 연결(`assembly_window.rs`), 끝낼 때의 기록(`assembly_quit.rs`)
  - `파일: 새 테스트`(`commands_part4.rs`, `assembly_commands.rs`)
- 계약 문서
  - `hbs_ui.md` 28.18, `hbs_view_source.md` 「원문의 문맥 메뉴」
  - `hbs_plan.md` 18.3의 규칙 1과 F11, 18.3.1
  - `hbs_view_command.md` 2절과 4.1
  - `hbs_workspace.md` 27.3.1, 27.8의 1·2, 27.8.1
  - `hbs_shell.md` 「선택 단추의 되살림」, `hbstudio.md` 49.10.1, 49.11.2
  - 절은 모두 다루는 절 곁에 두었고 파일 끝에 붙이지 않았다

## 수용 기준별 근거

- 공통 4절 1(지적마다 고침, 이의, 요청): 위 변경 요약.
- 공통 4절 2(4절 판단): 해당하는 계약 판단이 없다. 판정 97의 제안이다. 대신 계약 문서는 바뀐 동작대로 고쳤다. `hbs_plan.md` 18.3 규칙 1과 F11이 키워드 줄을 `NotACommand`라고 적고 있었다.
- 공통 4절 3: 눈으로 볼 것은 아래 "소유자 확인 필요"에 적었다.
- 공통 4절 4: 핵심 gate PASS(아래).
- 지시 1(목표마다 창 없는 gpui 시험, 두 언어): `hbstudio`의 `fx_auth`에 넷이 있다.
  - `context_menu`: 한국어·영어 메뉴
  - `value_form`: 한국어·영어 행과 거절
  - `skeleton`: 한국어·영어 골격
  - `remembered`: 한국어·영어 표시와 알림
- 지시 2(값 폼의 국소성 속성 시험): `hbs_plan`의 `keyword_form::replacing_a_value_of_the_form_changes_only_its_bytes`(proptest 256개, `failure_persistence: None`).
  - 만든 줄: `wait`(빈칸 수), `within D .. T`, `repeat`, 시간을 쓴 `expect … for D`, `test` 제목. 주석은 있을 때와 없을 때 둘 다 만든다.
  - 칸마다 `ReplaceToken`이 그 범위 한 패치인지, 범위 앞뒤 바이트가 그대로인지(주석 포함), 다시 해석한 폼이 같은 칸에 새 값을 읽는지 본다.
- 지시 3(선택 기억의 세 경우)
  - 되살림: `the_last_choices_of_the_folder_come_back_marked_restored`
  - 파일이 사라져 되살리지 않음: `a_remembered_file_that_is_gone_is_not_restored_and_says_why`
  - 다른 프로젝트는 자기 선택: `each_project_folder_restores_its_own_choices`. 끝낼 때 쓴 UI 상태에 두 폴더가 다 든다.
  - 모델 몫: `hbs_workspace`의 `fx_auth::the_remembered_files_still_there_are_restored`(없음, 파일 아님, 다른 폴더)와 `a_restore_overtaken_by_a_choice_or_a_folder_changes_nothing`
- 지시 4(새 화면 라벨은 두 언어, 새 상태 낱말 없음): 아래 표. 상태 낱말은 기존의 `쓸 수 없음`, `선택 안 됨`만 썼다.

새 화면 라벨(영어 / 한국어):

| 자리 | English | 한국어 |
|---|---|---|
| 문맥 메뉴 | Cut, Copy, Paste, Select all, Edit structure | 잘라내기, 복사, 붙여넣기, 모두 선택, 구조 편집 |
| 문맥 메뉴의 이유(`Unavailable (…)` / `쓸 수 없음(…)` 안) | No selection, No text on the clipboard, Not a test file | 선택 없음, 클립보드에 글 없음, 테스트 파일이 아님 |
| 명령 패널 | Keyword line · {키워드}, Value form | 키워드 줄 · {키워드}, 값 폼 |
| 키워드 칸 | Start delay, Duration, Timeout, Hold, Value, Low end, High end, Pattern, Count, Title | 시작 지연, 시간, 시간 한계, 유지 시간, 값, 아래 끝, 위 끝, 패턴, 횟수, 제목 |
| 시간 칸의 타입 줄 | Type: duration · Unit: … | 타입: 시간 · 단위: … |
| 거절 | Duration is not a whole number of nanoseconds; The line would read another title | 시간이 ns의 정수배가 아님; 줄이 다른 제목으로 읽힘 |
| 상태 표시줄 단추 | · Restored | · 되살림 |
| 알림 | {DUT profile\|Bench file} not restored: {path} · {No file\|Not a file\|시스템 원인} | {DUT 프로필\|벤치 파일} 되살리지 않음: {경로} · {파일 없음\|파일이 아님\|시스템 원인} |
| 팔레트 | File: New test | 파일: 새 테스트 |
| 그 명령의 거절 | File: New test: Unavailable (bench connected; File: New document asks first) | 파일: 새 테스트: 쓸 수 없음(벤치 연결 중. 파일: 새 문서는 먼저 묻습니다) |
| 골격의 제목(문서 글) | New test | 새 테스트 |

## 설계 결정과 이유

1. **선택 기억의 자리는 `SessionState::choices`다.** `UiState`의 새 필드로 두지 않았다.
   - `UiState` 리터럴을 짓는 범위 밖의 `hbstudio` 시험 넷이 깨지기 때문이다(`fx_ui1/layout.rs`, `lang/windows.rs`, `scenario/mod.rs`, `surface/text.rs`).
   - 글에서는 `session`의 선택 멤버다. `conversation_choices`처럼 빈 목록은 쓰지 않고, 없는 글은 빈 목록으로 읽는다. 판은 그대로 1이라 옛 파일이 거절되지 않는다.
   - 대가: 연 폴더 없이 끝내면 세션이 없어 기억도 쓰지 않는다. 지금 앱에는 폴더를 닫는 명령이 없다. 그래서 그런 경우는 처음부터 폴더를 열지 않은 실행이나 깨진 세션뿐이다.
2. **되살리기는 요청/검사/마침의 세 걸음이다.** `open_project` → 배경 실행기의 `RestoreRequest::check()` → `finish_restore`다.
   - `WorkspaceContext`에 둘째 사건 타입(`EventEmitter<NotRestored>`)을 두면 범위 밖의 `hbs_view_run`이 깨진다. 그 크레이트는 `cx.subscribe(&context, |_, _, _, cx| …)`처럼 사건 타입을 추론에 맡긴다.
   - 그래서 되살리지 못한 것은 `finish_restore`의 반환값으로 주고, 알림은 조립이 낸다.
   - 늦은 답은 폴더 번호와 문맥 세대로 버린다. 그 사이의 사용자 선택을 덮지 않는다.
3. **기억은 문맥의 `Changed`마다, 그때 연 폴더로 한다.** 연결은 `assembly_window.rs`에 있다.
   - `open_folder`는 범위 밖이다. 그 안에서 「다른 폴더의 선택」(FR-UXA-3)이 문맥을 바꾼다. 이 바뀜의 사건은 프로젝트 사건 뒤에 처리된다.
   - 그래서 새 폴더의 되살림 요청은 그 바뀜이 기억을 덮기 전에 이미 받아 둔다.
   - DUT와 벤치가 모두 없는 선택(대상만 있는 것 포함)은 되살릴 것이 없다. 그래서 그 폴더를 목록에서 빼기만 한다. 아무것도 고르지 않은 폴더가 다른 폴더의 기억을 밀어내지 않는다.
   - 대상은 기억한 파일을 모두 되살렸을 때만 되살린다. 폴더를 바꿀 때의 규칙과 같다.
4. **되살림 표시는 모델의 사실이다(`ContextSnapshot::restored`).** 셸은 받은 글 뒤에 라벨만 붙인다(`set_context_restored`). 단추 글을 짓는 `assembly_selection.rs`가 범위 밖이기 때문이다. `set`은 값이 그대로인 선택의 표시만 남긴다.
5. **문맥 메뉴는 28.6의 메뉴를 다시 쓴다(`MenuPurpose::Context`).**
   - 고를 수 없는 항목은 위젯 안의 표시 배열로 둔다. `MenuItem`·`EditorMenu`에 필드를 더하면 그것을 짓는 범위 밖의 시험과 견본(`hbs_ui/tests`, `examples/gallery`, `hbstudio/tests/lang`)이 깨진다.
   - 키는 새 표 `CONTEXT_MENU_KEYMAP`이다. `EDITOR_KEYMAP`과 `LANGUAGE_KEYMAP`은 범위 밖의 사본·근거 시험이 지킨다.
   - 클립보드 항목은 선택과 클립보드를 아는 위젯이 짓고, 받은 항목은 주인이 `perform`한다. 문맥 메뉴는 한 번 누르면 받는다.
   - `LineMenuRequest`는 그대로 두고 키로도 보낸다(필드를 더하지 않았다).
6. **키워드 폼은 기존 `Form`에 `FormCommand::Keyword`를 더한 것이다.**
   - `hbs_plan/src/lib.rs`가 범위 밖이라 새 공개 타입을 다시 내보낼 수 없다. 그래서 기존 타입을 넓혔다.
   - 칸 이름(`delay`, `length`, `duration`, `timeout`, `hold`, `value`, `low`, `high`, `pattern`, `count`, `title`)은 폼의 것이다. 화면 이름은 뷰의 표에서 온다.
   - 타입을 모르는 비교 값은 `extra`에 원문 그대로 둔다. `call`·`$` 원천, 선언에 없는 읽기, 허용 오차, `contains`, `matches`가 그렇다. 이때 `WrittenArgument::name`은 폼의 이름이고, 범위는 값의 범위다(줄에 이름 토큰이 없다).
   - 시간의 검사는 계획기와 같은 `Quantity::to_nanos`를 쓴다. 뷰가 칸을 엔진의 시간으로 아는 근거는 폼의 키워드 명령이다(`FieldKind::Duration`).
   - 제목은 해석기가 `test {글}`을 같은 제목으로 다시 읽는지로 본다. `#`은 제목의 일부다(해석기 규칙). 시험에 넣었다.
7. **`파일: 새 테스트`**는 `파일: 새 문서`의 경로 창을 쓴다. 벤치가 연결된 동안에는 경로 창을 열지 않고 거절 알림을 낸다.
   - `새 문서`는 그때 먼저 묻는다(`before_path`). 하지만 그 물음 뒤의 이어짐(`PathPurpose`, `assembly_bench.rs`)이 범위 밖이라 "골격으로 만들기"를 이어 줄 수 없다.
8. 골격의 제목은 창의 언어다. 문서 글이지만 사용자가 바꿀 자리라서 화면 글처럼 두 언어 짝(`NEW_TEST_TITLE`)으로 두었다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2093 file(s) from 65 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 405 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **`파일: 새 문서`는 아직 빈 문서다.** 지시 목표 3("새 `.hbt` 문서가 첫 테스트의 골격을 가지고 시작한다")은 새 명령 `파일: 새 테스트`로만 이룬다. 요청 1을 보라.
- 문맥 메뉴의 두 키(`shift-f10`, `menu`)는 판정 97의 것이다. 참고서 §8은 `editor::OpenContextMenu` 묶음을 싣지 않았다(1382행). 그래서 근거 시험의 사본 표에 넣지 않고 새 표(`CONTEXT_MENU_KEYMAP`)로 두었다.
- 연 폴더 없이 끝내면 선택 기억을 쓰지 않는다(설계 결정 1).
- 소유자 확인 필요(눈으로)
  - 문맥 메뉴의 모양: 줄의 키 글, 꺼진 줄의 색과 `Icon::Info`, 자리
  - Windows에서 메뉴 키(`VK_APPS`)가 실제로 `menu`로 오는지
  - 상태 표시줄 단추의 ` · 되살림` 길이와 줄임
  - 명령 패널의 키워드 폼 행

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **`파일: 새 문서`의 골격.** 판단이 필요하다.
   - `새 문서`가 골격으로 시작하려면 범위 밖 `crates/hbstudio/tests/stage6/author.rs`의 두 시험이 바뀌어야 한다. 하나는 `keyboard_authoring_from_empty_project_matches_the_handwritten_scenario`로, `assert!(bytes(&h).is_empty())`와 빈 파일에서 쓰는 손 시나리오를 박아 두었다. 다른 하나는 `keyboard_authoring_in_the_korean_screen_writes_the_same_bytes`다.
   - 그 시험들이 바뀌면 `assembly_commands.rs`의 `system_new_document`가 `prompt_new_path(true, cx)`를 부르게 하는 한 줄이면 된다. 그러면 `파일: 새 테스트`는 지울 수 있다.
   - 이 꾸러미에서 범위 안의 `start::paths::the_new_path_window_makes_an_unsaved_document_in_a_tab`도 빈 바이트를 기대한다. 지금은 바꾸지 않았다.
2. **설명서(`docs/manual/README.md`, 범위 밖) 갱신**
   - 「여는 세 가지 길」의 "메뉴 없이 바로 뜨고 캐럿은 그대로입니다"와 「빈 파일에 테스트와 step 더하기」의 8번: 이제 문맥 메뉴의 「구조 편집」이고, 캐럿이 누른 자리로 간다.
   - 「DUT 벤치 대상 단추」에 ` · 되살림`과 되살리지 않은 알림
   - 「명령 패널」에 키워드 줄의 값 폼
   - 「빠른 시작」 사진 설명의 "앱을 다시 띄운 뒤 찍어서 DUT가 「선택 안 됨」"
   - 팔레트의 `파일: 새 테스트`
3. **`ux.md` 7.1의 키 표(범위 밖)에 `shift-f10`·메뉴 키(문맥 메뉴)를 적는 일.** `ux.md` 5.1의 "원문의 줄 메뉴"가 문맥 메뉴라는 것도 함께 적어야 한다.
4. **물결 병합 간섭 주의.** `COMMANDS_WAVE2`(`commands_part4.rs`)가 28개에서 29개가 되었다. FX-RES도 팔레트 명령을 더하면 `scenario::commands`의 전체 행 수 시험과 겹칠 수 있다. 그 시험은 `COMMANDS_WAVE2.len()`을 세므로 이 표만 쓰면 함께 맞는다.

REPORT FX-AUTH 3b115650e71b6e5607701fa6104d7ec1d0552ef7 gate=PASS
