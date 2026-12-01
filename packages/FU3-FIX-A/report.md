# FU3-FIX-A 보고
- rev: 21 | package: FU3-FIX-A | status: done
- branch: pkg/FU3-FIX-A | commit: a83233486d6d49fd9b3f510e3cc9871feb251918 | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지 본문이다(1회차). 2회차는 `fix-2.md`.

## 변경 요약

항목마다 고침, 근거, 확인한 시험이다.

- **A-F1 (차단): 고침.** AI 조작이 짓는 모든 글이 자리를 다음처럼 말한다. 시스템의 글은 그대로다.
  - 열린 프로젝트(J84: 앱이 연 폴더) 아래의 자리는 그 뿌리에서의 상대 경로다.
  - 그 밖의 자리는 역할 이름이다.
  - 조작이 받은 인자로 고른 파일은 받은 인자 그대로다.
  - 자리의 판정은 새 순수 함수 `hbs_files::relative_in(root, path)`다. 대소문자 없이 견주고, `\\?\` 접두어는 같은 드라이브로 보고, `..`가 든 경로는 밖으로 친다.
  - 조립의 `paths::shown`·`place_in`이 역할 이름을 붙인다. 역할은 여덟이다(두 언어): `실행 기록`, `임시 파일`, `실행 입력`, `프로젝트 파일`, `프로필 입력`, `DUT 프로필`, `벤치 입력`, `엔진 프로그램`.
  - 리뷰가 든 길:
    - `get_record`의 읽기 실패(`record_unread`)와 테스트 id 조회(`ExportFailure::message_with_paths`)
    - `export_record`의 읽기 실패와 `InsideRecord`·`Write`·`Input`(`export_failure`)
    - `import_test`·`export_test`의 읽기 실패와 연결 대상의 최종 이름(`file_error`: 고른 파일은 받은 인자로)
  - 같은 꼴로 더 찾아 고친 길:
    - `list_records`의 이력 실패(`history_failed`, `hbs_runs`의 `history_reason`)
    - `open_document`·`new_test`의 실패(받은 프로젝트 경로로), `save_document`의 남은 임시 파일
    - 실행 패널이 조작의 시작에 알리는 실패(`hbs_view_run`의 `fail_placed`, `OperationStart::project`)
    - 엔진의 거부와 실행 상태 낱말(`RunOutcome::message_with_paths`, `RunView::state_words_with_paths`)
    - [시작]의 판단, 정거장 오류, 엔진 없음 글 속의 엔진 경로(`엔진 프로그램`)
    - `replay_plan`의 실행 입력 까닭
    - 벤치 점검의 파일 읽기(`BenchFilesError`)와 엔진 세션 실패
  - 시험: `aic_f::places::the_records_above_the_open_folder_are_named_by_their_role`, `aic_f::places::the_files_an_operation_names_are_named_by_their_arguments`(열린 폴더가 프로젝트의 하위 폴더), 그리고 아래 표의 단위 시험.
  - 고치기 전 실패의 확인: `get_record`의 글을 옛 `message_in`으로 되돌려 돌렸더니 앞의 시험이 `Unavailable (…\example\.hbstudio\runs\not-a-run: run.jsonl · …)`로 실패했다. 그 뒤 되돌려 놓았다.
- **A-F2: 고침(J85).**
  - `HeldPath::open`이 이제 `HeldPathError { System(io::Error), NameChanged, NoParent, NoFileName, NotAFolder }`를 준다.
  - 조립의 `held_refused`가 두 언어의 까닭을 짓는다. 예: `경로를 확인하지 못함 {path}: 확인하는 동안 이름이 바뀜`. 시스템이 거부한 단계는 운영체제의 글이다.
  - 조상 폴더는 재분석 지점 속성이 있어도 폴더 속성이면 붙든다(`holds_a_folder`).
  - 없는 대상의 `reader`는 열기에서 운영체제가 준 "없음"의 코드로 답한다(`entity not found`가 아니다).
  - 시험: `held_path.rs`의 넷(`a_folder_that_is_a_reparse_point_holds_the_names_below_it`, `a_name_that_changes_while_it_is_checked_is_said_so`, `a_drive_root_has_no_parent_to_hold`, `a_missing_selection_reads_as_the_systems_not_found`)과 `assembly_operate_paths.rs`의 `a_refused_path_says_why_in_both_languages`.
- **A-F3: 고침.**
  - 벤치 실행의 요청 파일이 시뮬레이션처럼 검사가 준 작업공간의 이름이다(`Held::names`).
  - 최종 이름은 `RunChoices::selected_file`로 엔진에만 간다.
  - 시험: `aic_p::bench::an_armed_bench_run_waits_for_the_persons_confirmation`에 요청 파일의 단언을 더했다. 옛 코드에서는 `\\?\…`라 실패한다.
- **A-F4: 고침.**
  - `get_diagnostics`·`get_plan`의 층 줄이 열린 프로젝트의 뿌리를 받는다. 안의 입력은 상대 경로로, 밖은 역할로 말한다.
  - `ProcedureProblem::NotUnicode`의 갈래도 `show`를 지난다.
  - 시험: `a_layers_cause_names_project_files_from_the_root_and_others_by_role`, `every_location_of_a_layer_reason_is_the_callers_to_name`.
- **A-F5, D-F1: 고침.** 계약 문서마다 적은 것:
  - `hbs_files.md`: 「고른 파일」 절, 36절의 골격.
  - `hbs_workspace.md`: 새 절, `saved_bench_devices(bench, shown)`, 시나리오 절의 낡은 줄.
  - `hbs_runs.md`: `selected_file`, `read_from`, `test_id_lookup`, `*_with_paths`, 이력의 실패.
  - `hbs_wire.md`: `TestListPage`, 큰 단독 항목, 빈 쪽.
  - `hbs_view_run.md`: `OperationStart`의 `selected`·`project`, 「조작의 시작: 고른 파일과 글의 자리」.
  - `hbstudio.md`: 「글의 자리」.
  - 계약 59: 3절의 「열린 프로젝트」(J84), 4.4절의 실행 요청 파일과 재분석 지점·까닭(J85), 7절의 「글의 자리」, 13절의 5·6.
- **C-F18: 고침.** `selected_document_reads_the_handle_after_the_link_changes`가 문서가 검사한 위치에 묶였는지 본다(`selected_document(&selected) == Some(id)`).
- **C-F19: 고침.** 프로필 갈래의 안·밖 경우를 `a_layers_cause_…`가 본다.
- **C-F20: 고침.** `facts_and_approval_must_be_the_operations`에 두 경우를 더했다: 끝 전의 빈 쪽은 거부, 끝의 빈 쪽은 받음.
- **C-F21: 고침.**
  - 상위 폴더가 없는 승인 조작: `aic_f::places::the_files_…`의 `new_test nodir/new.hbt`.
  - `create_selected`의 부모 없음: `a_new_document_whose_checked_parent_is_missing_is_not_made`.
  - `held.path() != path`: `a_save_with_the_selection_of_another_file_writes_nothing`.
  - `read_leaf`: `a_link_at_the_name_is_compared_as_itself_not_its_target`.
  - `HeldPath::open`의 사슬과 재확인: `held_path.rs`의 시험. 최종 이름을 묻는 함수를 바꿔 끼우는 `open_with`로 본다.
- **C-F25: 고침.** `crates/hbstudio/Cargo.toml`의 `[[example]] uix_scenes`에 `test = true`를 더했다. 그 시험은 순수 계산이라 창 없이 돈다(`--example uix_scenes`에서 0.00s 통과).
- **`save_selected(.., Replace)`: 고침.**
  - `save_selected`가 새 타입 `SelectedBaseline { Unchanged, Absent, Seen }`을 받는다. `From`으로 `SaveBaseline`이 된다.
  - 비교 함수도 그 타입을 받아 `unreachable!`이 없어졌다. 받을 수 없는 값은 타입으로 막힌다.
  - 시험: `a_selected_save_answers_every_baseline_it_takes`.
- **J84·J85의 계약 글: 고침.** 위 A-F5의 계약 59 절들.

## 수용 기준별 근거

1. **결함마다 고침과 시험.** 위의 변경 요약이다. 새 시험은 고친 동작을 직접 단언한다. 옛 동작에서는 절대 경로, 최종 이름, Rust 오류의 글, 다른 위치, 쓰인 파일 가운데 하나가 나와 실패한다. 대표 하나는 실제로 되돌려 실패를 확인했다(A-F1).
2. **글을 짓는 곳의 목록.** 아래 표다. 「자리」 칸의 안은 상대 경로, 밖은 역할 이름, 인자는 받은 글이다.

| 길 | 글을 짓는 곳 | 자리 | 시험 |
|---|---|---|---|
| 경로 검사의 거부(모든 경로 인자) | `paths::check`, `held_refused`, `not_checked`, `with_path`, `remote_refused` | 인자 + 운영체제의 글 또는 J85의 까닭 | `a_refused_path_says_why_in_both_languages`, `a_failure_names_the_argument_and_the_systems_text`, `remote_and_device_paths_are_refused_without_resolving` |
| 상위 폴더가 없는 승인 조작 | `checked`, `missing_parent` | 인자 | `aic_f::places::the_files_…` |
| `get_state`·`get_run`의 실행 상태 | `look::run_state` → `state_words_with_paths` | 안 / `실행 입력` | `export_failures_and_run_ends_name_their_files_by_the_callers_words` |
| `get_run`의 `file` | 요청 파일(A-F3), `named` | 프로젝트 경로 | `aic_p::bench::an_armed_…` |
| `list_records`의 읽지 못한 기록 | `record_unread` | 안 / `실행 기록` | `aic_f::places::the_records_…`, `aic_f::same::an_unreadable_record_is_listed_with_its_reason`, `record_failures_name_the_record_store_from_the_open_folder` |
| `list_records`의 이력 실패 | `history_failed`, `history_reason` | 안 / `실행 기록` | `record_failures_…`, `a_record_folder_that_cannot_be_listed_is_not_named_in_its_reason` |
| `get_record`의 읽기 실패 | `record_unread` | 안 / `실행 기록` | `aic_f::places::the_records_…` |
| `get_record`의 테스트 id | `record_facts` → `ExportFailure::message_with_paths` | 안 / `실행 기록` | `export_failures_and_run_ends_…`(글 함수만) |
| `list_profiles`·`list_benches`·`list_packs` | `place_in`(`DUT 프로필`), `saved_bench_devices(path, shown)`, `registry_problem_fact_in` | 안 / 역할(BB2) | `aic_f::pickers`, BB2의 시험 |
| `list_tests`, 프로젝트 진단의 읽지 못한 파일 | `open_error_note`, `not_read_text_in` | 경로 없음(운영체제의 글) | 해당 없음 |
| `get_diagnostics`·`get_plan`의 층 줄 | `layer_line`(뿌리를 받음), `layer_reason_with_paths` | 안 / `프로젝트 파일`·`프로필 입력` | `a_layers_cause_…`, `a_project_search_failure_reaches_diagnostics_with_its_role_and_cause`, `every_location_of_a_layer_reason_…` |
| `open_folder`, `new_project`, `open_example` | 그대로 | 조작이 준 절대 경로와 고정 이름 | 기존 시험 |
| `open_document`의 실패 | `open_failed_text_in(given)` | 인자 | `aic_f::places::the_files_…` |
| `new_test`의 실패 | `create_refused_text_in`·`create_failed_text_in(given)` | 인자 | `aic_f::places::the_files_…` |
| `save_document`의 실패 | `text::save_error_text_with_paths` | 안 / `임시 파일` | `a_failed_save_and_a_file_error_name_their_files_by_the_callers_words` |
| `import_test`·`export_test`의 실패 | `file_error` → `FileError::message_with_paths` | 인자 / 안 / `임시 파일` | `aic_f::places::the_files_…`, `a_file_error_names_the_selection_by_its_argument` |
| `export_record`의 읽기 실패 | `export_record_for` | 안 / `실행 기록` | `aic_f::places::the_records_…` |
| `export_record`의 `InsideRecord`·`Write`·`Input` | `export_failure` | 인자 / 안 / `실행 기록`·`임시 파일` | `an_export_failure_names_the_target_by_its_argument_and_the_store_by_its_place` |
| `start_*`의 [시작] 판단 | `RunStartBlock::answer_with_paths`·`clause_with_paths`, `start_for_operation` | `엔진 프로그램` | `an_engines_file_is_named_by_its_role_in_an_operations_words` |
| `start_*`의 실행 패널 실패 | `fail_placed`·`fail_with`, `reason_with_paths`, `station_error_with_paths` | 안 / `실행 입력` / `엔진 프로그램` | `aic_f::places::the_files_…`(`bad.hbt`), `a_run_input_is_named_from_the_open_project_or_by_its_role` |
| `start_*`의 엔진 거부 | `operate_runs` → `RunOutcome::message_with_paths` | 안 / `실행 입력` | `export_failures_and_run_ends_…` |
| `replay_plan`의 거부 | `StageFailure::notice_text_with_paths` | 안 / `실행 입력` | `a_run_input_is_named_…`(글 함수만) |
| `bench_connect`·`bench_preflight`의 파일 읽기 | `InspectRead`, `BenchFilesError`, `bench_input_place` | 안 / `벤치 입력` | `aic_f::bench::a_connect_whose_files_cannot_be_read_ends_with_the_notices_words` |
| 점검·탐색의 정거장 오류, `bench_discover`의 엔진 없음 | `station_words`, `engine_unavailable_with_paths` | `엔진 프로그램` | `an_engines_file_…` |
| 그 밖 | `set_setting`, `choose_*`, 중단점·디버그, 벤치 고장·점검 행, 성공 사실(`export_location`), `저장 안 된 편집 {shown}` | 경로 없음 또는 계약 그대로 | 기존 시험 |

3. **계약 문서와 코드.** 위 문서 일곱의 골격과 표면은 코드의 이름에서 옮겼다.
4. **핵심 gate.** PASS(아래).

## 설계 결정과 이유

- **자리의 판정은 디스크를 보지 않는다(`relative_in`).** 일부 사실은 전경에서 짓는다(`list_records`). 그래서 IO 없는 견줌으로 했다.
  - 한쪽에만 있는 연결점이나 짧은 이름은 밖으로 친다. 그러면 역할 이름이 되어, 틀려도 경로가 나가지 않는 쪽으로 틀린다.
  - `.` 조각은 `Path::components`가 없애므로 견줌에 들지 않는다.
- **한 글이 여러 자리를 말하는 `export_record`.** 알려진 값으로 가른다: 고른 대상은 인자, 기록 저장소는 `실행 기록`, 그 밖은 `임시 파일`.
- **실행 패널은 같은 실패를 두 번 짓는다.** 화면의 글은 그대로 경로다. 조작에 알리는 글(`OperationStep::Failed`, `start_for_operation`의 `Err`)만 자리로 짓는다. 사람의 시작은 바뀌지 않는다.
- **엔진 경로는 글 안에서 그 값만 바꾼다.** 엔진 없음의 글은 범위 밖 `hbs_station`이 짓는다. 글을 두 번 짓지 않으려고, 그 글 속 `EngineUnavailable`의 `path` 철자만 역할 이름으로 바꿨다(`engine_named`). 같은 글이 표시만 다를 때 화면의 글과 어긋나지 않는지는 시험이 본다.
- **이력 실패의 글.** `HistoryState::Failed`의 `detail`이 `out`을 다시 싣지 않는다. 결과 패널의 글은 `쓸 수 없음({out}: {out} · {원인})`에서 `쓸 수 없음({out}: {원인})`이 된다. 같은 경로의 중복만 빠졌다.
- **미리 지은 글을 값으로 바꿨다.** 화면과 조작이 같은 실패를 따로 지어야 해서다.
  - `RunInputsReason::Input`은 `InputProblem`/`InputCause`가 됐다.
  - `saved_bench_files`의 오류는 `BenchFilesError`가 됐다.
  - `create_document`는 `Words` 대신 `CreateError`를 돌려준다.
- **이름 바뀜 갈래의 시험.** 핸들이 공유를 막으므로 이름 바뀜은 방어 갈래다. 그래서 최종 이름을 묻는 함수를 받는 `open_with`를 두었다.
- **`SelectedBaseline`.** 고른 파일의 저장에는 비교 없는 전체 쓰기라는 뜻이 없다. 그래서 오류 갈래가 아니라 타입으로 막았다.
- **시험의 손 줄.** 조작 서버에 보내는 줄과 사실의 조각은 `tests/aic_f/lines.txt`의 손 줄이다. 전송 필드 이름은 `hbs_wire` 밖의 Rust 글에 둘 수 없다(gate의 scans가 거부했다).
- **`Language` 고정 선택 대신 `spoken`.** 고정 선택은 언어 표면 시험이 거부했다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2895 file(s) from 68 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 811 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **엔진이 쓴 글은 그대로다.** 다음은 엔진·운영체제의 글이라 바꾸지 않았다: 엔진 거부의 `Usage`·`Load` 글, 엔진이 쓴 두 언어 글, 제어 통로의 끝과 클라이언트 오류의 `detail_in`.
  - `hbs_rpc`의 프로세스 오류가 경로를 싣는 것은 띄우기와 그 검증뿐이다.
  - 프로그램 경로는 위의 바꿈이 덮는다. 작업 폴더 경로(`existing absolute directory required` 갈래)는 덮지 않는다(범위 밖).
- **`get_record`의 테스트 id 길.** 글 함수는 시험했지만, 부르는 세 줄에는 끝에서 끝 시험이 없다. 입력 사본이 없는 기록을 손으로 짓기가 무거워서다.
- **재분석 지점의 실물.** 클라우드 자리 표시자와 마운트 지점은 만들지 않았다(권한과 서비스가 필요하다). 판단은 속성 값으로만 시험했다.
- **링크 권한.** 새 시험 `a_link_at_the_name_is_compared_as_itself_not_its_target`은 파일 심볼릭 링크를 만든다. 앞의 링크 시험들과 같은 권한이 든다.
- **작업 중의 실수(알림).** PowerShell `[IO.File]`에 상대 경로를 주어 `D:\hbstudio\crates\hbs_workspace\src\documents.rs`의 두 줄을 한 번 바꿨다. 곧바로 같은 두 줄을 되돌렸고, `D:\hbstudio`의 `git status`가 깨끗한 것을 확인했다. 주도 세션도 확인했다.

## 의존성과 lock 변경

없음. `crates/hbstudio/Cargo.toml`은 예제의 `test = true`와 그 주석뿐이다(범위가 허락한 보호 경로). `Cargo.lock`은 그대로다.

## 문서에 고칠 것

- **`docs/spec/functional-spec.md` AI 조작 절(1207행 부근).** 셋을 적는다.
  - 「글의 자리」(J84): 뿌리는 앱이 연 폴더, 안은 상대 경로, 밖은 역할 이름, 고른 파일은 받은 인자. 실행 패널이 조작에 알리는 실패와 엔진 경로도 이 규칙을 따른다.
  - 경로 거부의 까닭(J85의 글, 재분석 지점을 받음).
  - 벤치 실행의 요청 파일(A-F3).
- **`docs/manual/README.md` AI 조작 절(4201행 부근, D-F4와 함께).** 에이전트에게 가는 글의 자리 규칙, 역할 이름, 경로 거부의 까닭 글.
- **`docs/spec/ux.md` 3절 「AI 조작의 이유 글」.** 새 고정 글:
  - `확인하는 동안 이름이 바뀜` / `The name changed while it was checked`
  - `경로에 상위 폴더가 없음` / `The path has no parent folder`
  - `경로에 파일 이름이 없음` / `The path has no file name`
  - `경로의 한 부분이 폴더가 아님` / `A part of the path is not a folder`
  - 역할 이름 여덟과 그 영어 짝
- **`docs/architecture/code-map/io.md`.** `hbs_files`의 `held_path.rs`(`HeldPathError`, `open_with`, `holds_a_folder`), `project.rs`(`relative_in`), `save.rs`(`SelectedBaseline`).
- **`docs/architecture/code-map/app.md`.**
  - `hbs_workspace`: `run_inputs.rs`(`InputProblem`, `InputCause`), `bench_pins.rs`(`BenchFilesError`), `document_words.rs`(`*_with_paths`).
  - `hbs_runs`: `export.rs`·`lib.rs`·`load.rs`(`*_with_paths`, `history_reason`).
  - `hbs_view_run`: `lib.rs`(`operation_place`, `engine_role`, `engine_unavailable_with_paths`, `station_error_with_paths`, `run_inputs_reason_with_paths`), `launch.rs`(`fail_placed`, `fail_with`), `panel.rs`(`answer_with_paths`, `clause_with_paths`).
  - `hbstudio`: `assembly_operate_paths.rs`(`shown`, `place_in`, `role`, `held_refused`), `_act.rs`(`file_error`, `export_failure`), `_look.rs`(`run_state`, `record_unread`, `history_failed`), `assembly_operate.rs`(`station_words`, `bench_input_place`, `Held::names`), `assembly_bench.rs`(`InspectRead`, `inspection_failed_placed`), `assembly_stage5.rs`(`notice_text_with_paths`), `text.rs`(`save_error_text_with_paths`).
  - 시험: `tests/aic_f/places.rs`, `tests/aic_p/mod.rs`의 `operated_below`·`Above`.
- **`docs/architecture/runtime.md`.** 결과 패널의 이력 실패 글이 기록 폴더를 한 번만 싣는다는 것(해당 줄이 있으면).
- **`docs/process/handover.md` 3.4절.** 리뷰 FU3의 A-F1~F5, C-F18~F21, C-F25, D-F1, `save_selected` 줄을 「닫힘(꾸러미 FU3-FIX-A, 병합 커밋)」으로. J84·J85를 계약 59에 적었다는 사실.

## 리드에게 요청

1. **판정 C4의 틈으로 보이는 것(코드로 읽었고 관찰하지 않았다).**
   - AI 조작의 실행 시작이 저장 안 된 편집을 확인하는 파일은 넷이다: 테스트 파일, DUT 프로필, 벤치 파일, `.sim.toml`(`run_file_state`).
   - 가져온 파일(`import`)이나 절차 파일의 문서에 저장 안 된 편집이 있으면 실행 패널(`Launch::advance`, EXE-8)이 그것을 먼저 저장한다.
   - 계약 59 4.4절 C4의 「AI가 시작하는 실행은 사람 대신 저장하지 않는다」와 어긋나 보인다. 판정을 바란다.
2. **`hbs_station`에 경로를 받는 낱말 함수.** `EngineUnavailable::message_in`·`StationError::message_in`이 경로를 받으면 `hbs_view_run`의 `engine_named`(글 속 철자의 바꿈)가 필요 없다. 범위 밖이라 요청한다.
3. **`hbs_rpc`의 작업 폴더 경로.** 엔진 띄우기 전 검증의 작업 폴더 경로는 조작의 글에서도 그대로 남는다. 범위 밖이다.

REPORT FU3-FIX-A a83233486d6d49fd9b3f510e3cc9871feb251918 gate=PASS
