# FU-GB 보고
- rev: 19 | package: FU-GB | status: done
- branch: pkg/FU-GB | commit: 863467189ce995b01d49f353b8162474feb767a8 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(이 실행 환경은 조율 폴더에 보고 파일을 쓰지 못하게 막았다. `D:\hbstudio-wt\coord\packages\FU-GB\report.md`는 쓰지 못했으니 보고 본문 전체를 여기에 둔다.)

## 변경 요약

1. **시작한 쪽의 글을 한 곳에서 짓는다.** `crates/hbs_record/src/started_by.rs`에 메서드 여섯을 더했다: `AgentName::display_name`, `AgentApproval::word`(승인 축의 `StatusWord`), `StartedBy::text_in(Language)`, `StartedBy::warns`, `StartedByRecord::text_in(Language)`, `StartedByRecord::warns`. 세 곳이 이것을 부른다.
   - `hbs_view_results/src/words.rs`의 `started_by`: 글은 `text_in`이 짓는다. 이 보기의 몫은 아이콘뿐이다(`warns`면 Warning).
   - `hbstudio/src/assembly_operate.rs`의 `started_by_row`: `started_by_words(by, lang)`로 나눴고, 그것이 `text_in`과 `warns`를 쓴다.
   - `hbs_cli/src/export.rs`: `started_by_words`를 지웠다. `started_by_note_in`이 `by.text_in(lang)`을 붙인다.
2. **셸이 조립의 명령 id를 모르게 했다.** 셸이 그 id를 쓰던 까닭은 둘이었다.
   - 키 동작 `OpenReview`(`ctrl-shift-r`)와 `SwitchTestFormat`(`TEST_FORMAT_KEY`)이 `command_key("hbstudio.…")`로 명령을 돌렸다.
   - `bound_hint`가 팔레트 줄의 키를 그 id로 찾았다.

   이 정보를 조립이 셸에 주는 꼴로 바꿨다.
   - `hbs_shell`에 공개 표면을 더했다: `CommandKey { OpenReview, SwitchTestFormat }`, `Command::bound_to(CommandKey)`, `RegistrationError::DuplicateKey(id)`. 오류의 글은 `text_in`에서 두 언어이고, `Display`는 영어 판이다.
   - 두 키는 묶인 등록 명령을 `command_key`처럼 돌린다(`Shell::bound_key`).
   - `bound_hint`는 묶음을 먼저 보고, 그다음 셸이 정한 id(`SETTINGS_OPEN` 같은 것)를 본다.
   - `shell.rs`의 `REVIEW_COMMAND`, `SWITCH_FORMAT_COMMAND`를 지웠다. 소스 안 시험의 `"hbstudio.panel.packs"`는 `"example.panel.packs"`로 바꿨다.
   - `hbstudio/src/assembly_register.rs`: 새 `shell_key(id)`가 `REVIEW`를 `OpenReview`에, `SWITCH`를 `SwitchTestFormat`에 묶는다.
3. **시험 도움의 폴더 지우기.** `crates/hbstudio/tests/support/mod.rs`의 `ScratchApp::finish`는 지우기가 실패해도 패닉하지 않는다. 폴더를 남기고, 그 폴더와 원인을 적은 줄 하나를 실제 stderr에 쓴다(`remove_or_leave`). 다시 시도하지 않고 기다리지 않는다.
4. **어긋난 주석을 코드대로 고쳤다.**
   - `keymap.rs`의 `KEYMAP`: 열여덟 줄을 센다.
   - `shell_window.rs`: `set_context_choices`에 그 함수의 주석을 달고, 옛 주석은 `set_connected_bench`로 옮겼다.
   - `fixtures/layout_text.rs`의 머리: 읽는 곳은 셸의 시험 둘이고, 조립의 시험은 읽지 않는다.
   - `context.rs`의 `WorkspaceContext`: 화면이 `set`으로 정하고 `restore`로 되살린다.
   - `analysis.rs`: `author_source`에 그 함수의 주석을 달고, 옛 주석은 `form`으로 옮겼다.
   - `documents.rs`: `set_live_breakpoints`에 그 함수의 주석을 달고, 옛 주석은 `set_live_step`으로 옮겨 다듬었다.
   - `registry.rs`: 머리 주석을 `load_registry_with_drivers`로 고쳤다. `pack_folder`에 그 함수의 주석을 달고, `state` 위에 그 주석을 옮겼다.
   - `hbs_station/Cargo.toml`의 `fixtures`: 켜는 것이 없다는 사실과 그 까닭을 적었다.
   - `hbstudio/src/status.rs`: 가리키는 이름을 `refusal_text_in`으로 고쳤다.
5. **예외 표의 이유.** `crates/hbstudio/tests/surface/one_language.rs`의 `SYSTEM_TEXT`에서 `hbs_workspace/src/registry.rs`의 `e.to_string()` 줄의 이유를 그 값대로 고쳤다. 그 값은 `hbs_files::InputLimitExceeded`의 영어 `Display`이고 시스템의 글이 아니다. 표 머리 주석에 이 한 자리를 적었다. 그 글이 화면까지 닿는 길은 「계약과 다른 점, 남은 것」 2에 적었다.
6. **계약 문서.** 절 제목은 바꾸지 않았다.
   - `hbs_shell.md`: 머리 글, Ctrl+Shift+R 줄, FX-UI1b의 팔레트 키 줄에 "뒤에 바뀜"을 달았다. 표면 표에 한 행을 더했고, 끝에 새 절 「꾸러미 FU-GB: 등록한 쪽이 명령을 묶는 셸 키」를 두었다.
   - `hbs_record.md`: 「시작한 쪽」에 「사람이 읽는 글(꾸러미 FU-GB)」을 더했다.
   - `hbs_view_results.md`: 낱말 줄에 "뒤에 바뀜"을 달았다.
   - `hbstudio.md`: 「한 언어 장치의 남은 자리」에 "바로잡음"을 달고, 끝에 새 절 「꾸러미 FU-GB」를 두었다.

## 수용 기준별 근거

1. **시작한 쪽의 글을 짓는 곳이 하나다.** 짓는 곳은 `hbs_record::started_by`의 `text_in` 둘이고, `StartedByRecord`의 것은 읽은 값을 `StartedBy`의 것에 맡긴다. 세 길의 글이 전과 같음은 손으로 적은 바이트와 견주는 시험이 본다.
   - **결과 보기:** 전부터 있던 `hbs_view_results`의 `tests/results/started_by.rs` 셋이 통과한다. 이 시험들은 에이전트 셋과 승인 셋의 아홉 값, 모르는 철자, 두 언어, 아이콘, 행의 자리, 이력 세부를 본다.
   - **조립의 실행 패널 행:** 새 단위 시험 `assembly_operate.rs`의 `the_run_panels_started_by_row_keeps_its_words_and_icon`(아홉 값, 두 언어, 아이콘)이 통과한다. 전부터 있던 `tests/aic_p/runs.rs`도 통과한다.
   - **`hbs export` 알림 줄:** 전부터 있던 `src/export.rs`의 `the_note_of_who_started_the_run_is_the_results_row_after_the_export_head`(아홉 값과 모르는 철자, 두 언어)와 `tests/aic_cli`의 넷이 통과한다.
   - **글을 짓는 한 곳:** `hbs_record`의 `src/started_by.rs`에 있는 `the_words_of_who_started_the_run_are_ux_3s_and_only_proceeding_without_approval_warns`가 본다.
2. **`hbs_shell`의 `src`에 `hbstudio.`로 시작하는 글자가 없다.**
   - 확인 방법: 커밋 뒤 `crates/hbs_shell/src`를 정규식 `hbstudio\.`로 찾았다(ripgrep, 대소문자 구별). 맞는 곳은 0개다. `APP_NAME = "hbstudio"`는 점이 없어 맞지 않는다.
   - `hbs_shell`의 시험 241개가 통과한다. 새 `tests/fu_gb` 다섯과 소스 안의 새 시험 하나가 이 수에 든다.
   - 조립 쪽에서는 `tests/fx_ui1b/chrome.rs`의 `the_palette_shows_the_keys_of_the_assemblys_commands`(`Ctrl+Alt+V`, `Ctrl+Shift+R`)와 `tests/test_formats`(`ctrl-alt-v`)가 통과한다.
3. **폴더 지우기의 새 동작.** `tests/support/tests.rs`의 `finish_leaves_a_folder_it_cannot_remove_and_says_which`가 본다.
   - 나눔 없이(`share_mode(0)`) 연 파일 하나 때문에 지우기가 실패해도 `finish`는 패닉하지 않는다.
   - 폴더는 남고, `remove_or_leave`의 글이 그 폴더를 이름 짓는다.
   - 파일을 놓은 뒤에는 지워진다.
   - gate 기록에는 이 시험의 줄 하나만 보인다(`… is left: removing it failed: … (os error 32)`). 다른 시험이 남긴 폴더는 없었다.
4. **핵심 gate PASS.** 아래 「gate 출력」에 있다.

새 시험마다 잡는 변이:

| 시험 | 잡는 변이 |
|---|---|
| `hbs_record` `the_words_of_who_started_the_run_are_ux_3s_and_only_proceeding_without_approval_warns` | 승인 낱말을 축의 다른 낱말로 바꿈. `display_name`이 기록의 철자(`claude`)를 냄. 모르는 철자의 머리를 `시작 · AI 에이전트`로 씀. `warns`가 `KindAllowed`나 모르는 철자에서 참이 됨 |
| `hbstudio` `the_run_panels_started_by_row_keeps_its_words_and_icon` | 행을 다른 언어로 지음(언어 짝이 틀림). 아이콘이 `warns`를 따르지 않음 |
| `hbs_shell` `tests/fu_gb::each_key_runs_the_command_bound_to_it_once` | 키가 셸의 옛 id로 명령을 찾음(그러면 옛 id로 등록한, 묶지 않은 명령이 돈다). 두 키의 묶음이 뒤바뀜 |
| `…::a_key_runs_nothing_while_its_command_cannot_run_or_the_palette_is_shown` | `bound_key`가 가용성 검사나 겹침 층을 건너뛰고 바로 실행함 |
| `…::a_key_with_no_command_bound_runs_nothing` | 묶인 명령이 없을 때 옛 id로 대신 돌림(fallback) |
| `…::the_palette_shows_the_key_a_command_is_bound_to` | 팔레트 줄의 키를 묶음이 아니라 id로 찾음 |
| `…::a_second_command_bound_to_one_key_is_refused` | 한 키의 둘째 묶음을 받아들임(어느 명령이 도는지 숨음). 거절이 다른 id를 이름 지음. 키 검사가 id 검사보다 먼저 옴. 글이 한 언어뿐임 |
| `src/shell_palette.rs` `a_command_bound_to_a_shell_key_shows_that_key` | id(`shell.debug.out`)를 묶음보다 먼저 봄. 키가 묶이지 않은 문맥에서도 키 글을 냄 |
| `hbstudio` `tests/fu_gb::the_review_key_runs_the_assemblys_review_command` | 조립이 `REVIEW`를 `OpenReview`에 묶지 않음(그러면 `ctrl-shift-r`이 아무것도 하지 않는다) |
| `hbstudio` `support::tests::finish_leaves_a_folder_it_cannot_remove_and_says_which` | 지우기가 실패하면 패닉하는 `finish`(FU-GB 전의 동작). 남은 폴더를 이름 짓지 않는 글. 폴더가 남았는데 지웠다고 답함 |

`tests/surface/mod.rs`의 `every_error_has_its_own_message`에 `DuplicateKey`를 더했다. 이 시험은 두 오류가 같은 글을 갖게 되는 변이를 잡는다.

## 설계 결정과 이유

1. **글의 자리는 `hbs_record::started_by`다.** 세 크레이트가 모두 닿을 수 있는 자리여야 했다.
   - 뷰인 `hbs_view_results`는 ui, 모델, 순수 크레이트에만 의존한다. 실행 파일인 `hbs_cli`는 gpui 크레이트에 닿지 못한다. 그래서 자리는 순수 크레이트여야 한다.
   - 범위 안의 순수 크레이트는 `hbs_record`이고, 시작한 쪽의 타입도 이미 거기 있다.
   - `hbstudio`는 `hbs_record`에 직접 의존하지 않고, 그 `Cargo.toml`은 보호 경로다. 그래서 다시 내보낸 같은 타입의 고유 메서드로 부른다(`hbs_assist::operate::StartedBy` = `hbs_wire::control::StartedBy` = `hbs_record::started_by::StartedBy`). 매니페스트는 바꾸지 않았다.
   - 아이콘은 `hbs_ui`의 타입이라 순수 크레이트가 알 수 없다. 그래서 `warns()`라는 사실만 주고, Info/Warning의 짝은 두 UI 쪽이 한 줄씩 짓는다.
   - 모르는 철자의 `warns`는 거짓이다. 그 멤버는 승인을 말하지 않기 때문이다. 아이콘은 전과 같은 Info다.
2. **셸 키의 묶음은 명령 자체에 단다(`Command::bound_to`).**
   - `Registry::bind(key, id)`처럼 id를 따로 주는 꼴은 쓰지 않았다. 그 꼴에서는 id의 글자가 어긋나면 키가 조용히 아무것도 하지 않는다. 코드 지도 `app.md`가 적은 실패 방식이 바로 이것이다.
   - 묶음은 등록하는 그 명령에 붙는다. 그래서 묶인 명령이 있으면 키가 반드시 돈다.
   - 한 키에 둘째 묶음을 받으면 어느 명령이 도는지가 숨은 선택이 된다. 그래서 등록에서 `DuplicateKey`로 거절한다.
   - 셸이 id를 정한 키(`shell.*` 상수, `DEBUG_COMMANDS`)는 셸의 이름공간이라 그대로 두었다.
   - `ShellAction`을 다시 쓰지 않고 `CommandKey`를 따로 두었다. `SwitchTestFormat`은 `KEYMAP`이 아니라 `install_debug_keymap`의 키이기 때문이다.
3. **폴더 지우기는 "남기고 적기"를 택했다.**
   - sleep과 시간 재시도는 금지다(`AGENTS.md` 12절, 공통 규칙 5). 곧바로 다시 시도하는 것도 재시도이고, 같은 쥔 쪽(끝나는 자식 프로세스의 핸들, 색인기) 앞에서는 결과도 같다.
   - 그 폴더는 `target\testkit\` 아래의 시험 자리다. `hbs_testkit::scratch_dir`는 남은 이름을 건너 새 이름을 쓴다.
   - 줄은 `eprintln!`이 아니라 `std::io::stderr()`에 바로 쓴다. 시험 틀은 통과한 시험의 `eprintln!` 출력을 버리므로, 그렇게 쓰지 않으면 남은 폴더가 출력에 보이지 않는다. 실제로 gate 기록에 그 줄이 보인다.
   - stderr 쓰기가 실패하면 `eprintln!`처럼 패닉한다(오류를 삼키지 않는다).
4. **주석의 사실은 그 자리의 코드에서 확인했다.**
   - `set_context_choices`: `shell.rs`의 그리기(세 단추, `disabled(!enabled)`, 누름이 `ContextChoice`를 냄).
   - `author_source`: 오류 셋과 `AuthorSource::new`. 부르는 곳은 `hbs_view_command/src/author.rs`와 `hbstudio/src/assembly_author.rs`(구조 편집)다.
   - `pack_folder`: 세 갈래의 `None`.
   - `hbs_station`: 일반 의존 가운데 `fixtures` 기능이 있는 것은 `hbs_schema`뿐이다. `src/fixtures`에는 `::fixtures` 이름이 없다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_cli, hbs_record, hbs_shell, hbs_station, hbs_view_results, hbs_workspace, hbstudio]; crate entries []; readers of changed files [hbstudio (docs/interfaces/hbs_shell.md, docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 5 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2600 file(s) from 66 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 686 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌렸고, 그 내용 그대로 커밋했다. gate 뒤에 고친 것은 없다. 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

1. **계약과 다른 점은 없다.**
   - 셸의 공개 표면이 늘었다: `CommandKey`, `Command::bound_to`, `RegistrationError::DuplicateKey`. `RegistrationError`는 `#[non_exhaustive]`가 아니다. 저장소 안에서 그 변형을 모두 맞추는 `match`는 셸 자신에만 있었다.
   - 사람이 보는 글, 키, 팔레트의 바이트는 그대로다(위의 시험들이 본다).
2. **`InputLimitExceeded`의 영어 `Display`가 화면에 닿는다.** 목표 5대로 추적만 했고 고치지 않았다.
   - **들어가는 자리:** `crates/hbs_workspace/src/registry.rs`의 `project_bytes`에서 `limit` 닫힘이 `InputLimitExceeded`를 `e.to_string()`으로 글로 바꾼다. 그 `Display`는 `message_in(Language::English)`, 곧 `Unavailable (input limit): size N bytes, limit M bytes`다. 이 글이 `ProjectFileProblem::Input(InputError::Read { detail })`의 `detail`이 된다.
   - **화면까지의 길:** `ProjectFileState::Problem` → `analysis.rs`의 `ProjectFileFault::File` → `LayerReason::ProjectFile` → `layer_reason_with_cause_in` → `project_file_cause` → `InputError::message_in`. 마지막 함수가 `"{경로} · 운영체제 원문: {detail}"`을 짓는다.
   - **결함 둘:** 한국어 창에 영어 글이 나온다. 그리고 운영체제의 글이 아닌 것을 "운영체제 원문"이라고 이름 짓는다.
   - **닿는 화면:** 문제 패널의 층 줄(`hbs_view_problems/src/rows.rs`), 원문 보기의 띠와 알림(`hbs_view_source/src/strip.rs`, `notice.rs`), AI 조작 `get_diagnostics`의 층 줄(`hbstudio/src/assembly_operate_check.rs`의 `layer_line`, 두 언어 모두에 영어 detail).
   - 고치면 `hbs_workspace`의 `tests/adopt/mod.rs` 147행도 바뀐다. 그 시험은 `detail == expected.to_string()`(영어)을 기대한다.
   - 판정 파일 9절의 `WireError` 보류(FX-UI2d 요청 3)와 같은 갈래다. 한 언어로 쓴 `Display`가 다른 크레이트를 지나 화면 글이 된다.
3. **문서 꾸러미 FU-DOC의 몫이다.** 범위 밖이라 고치지 않았다.
   - `docs/architecture/code-map/app.md`: 587행(`bound_hint` 설명), 621~622행(키 표의 `REVIEW_COMMAND`, `SWITCH_FORMAT_COMMAND`), 627행(셸 소스에 조립의 명령 id가 있다는 메모)이 낡았다. 1682~1684행의 조립 키 표는 지금도 맞다.
   - `docs/architecture/code-map/README.md`: 267행과 275행에 같은 이름이 나온다. 긴 줄이라 내용은 확인하지 않았다.
   - 코드 지도의 크레이트 항목: `hbs_record`, `hbs_view_results`, `hbs_cli`(`started_by_words`를 지움), `hbstudio`(`started_by_words`, `shell_key`, `tests/fu_gb`, `remove_or_leave`).
   - `docs/process/handover.md`: 121행, 164행, 183행의 상태가 바뀌었다.
   - `docs/architecture/overview.md`의 "`hbs_shell`은 특정 패널이나 도메인 타입을 모른다"는 이제 명령 id에 대해서도 맞다.
4. **확인하지 않은 것.**
   - 전체 gate(full mode)는 돌리지 않았다.
   - 의존하는 크레이트의 시험(`hbs_runs`, `hbs_wire`, `hbs_assist`)은 core 선택에 들지 않아 돌리지 않았다. `hbs_record`에는 메서드를 더하기만 했다.

## 의존성과 lock 변경

없다. `crates/hbs_station/Cargo.toml`은 주석만 고쳤다(`protected` 줄의 허락).

## 리드에게 요청

1. 「남은 것」 2(영어 `InputLimitExceeded` 글과 "운영체제 원문"이라는 이름)를 후속 후보로 둘지 정해 달라. 고칠 자리는 모델이다. 한 가지 방법은 값 `InputLimitExceeded`를 `ProjectFileProblem`에 그대로 지니고, `project_file_cause`에서 `message_in(language)`로 짓는 것이다. 그러면 `tests/adopt/mod.rs` 147행의 기대가 바뀐다.
2. 「남은 것」 3의 문서 자리를 FU-DOC에 넘겨 달라.

REPORT FU-GB 863467189ce995b01d49f353b8162474feb767a8 gate=PASS
