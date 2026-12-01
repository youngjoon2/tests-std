# BB3-FIX-OP 보고
- rev: 21 | package: BB3-FIX-OP | status: done
- branch: pkg/BB3-FIX-OP | commit: 517d6b6148bed030095e6ed2010667ebbc0b83eb | gate: PASS

## 변경 요약
- **1. FN-F3 = UI-F2 (고침).** `export_test`·`export_record`의 성공 사실은 대상을 받은 인자 그대로 싣는다(계약 59 §7 「받은 인자로 고른 파일은 받은 인자 그대로」). `export_location`과 `export destination`을 지웠다. 시험: `tests/aic_f/places.rs`의 `an_exports_target_is_named_by_the_argument_it_was_given`(프로젝트 밖 절대 경로, 안이지만 `\\?\`와 대소문자가 다른 꼴, 안의 절대 경로, 프로젝트 경로. 파일이 그 자리에 쓰였는지도 본다), `tests/aic_f/facts.rs`의 `an_export_is_the_records_and_never_over_a_file`(`export_record`의 밖 절대 경로와 안의 `\\?\` 꼴).
- **2. FN-F5 = UI-F3 (고침).** 인자 자체로 쓸 수 없는 조작은 승인 전에(수행 직전 다시 보기에도) `unavailable`이다.
  - 폴더가 없는 경로: 경로 검사(`paths::check`, 배경 실행기)가 J85의 `경로에 상위 폴더가 없음`으로 거부한다. 승인 뒤의 `missing_parent`와 「상위 폴더 없음」은 지웠다.
  - 같은 꼴: 내보내기 대상이 이미 있음(`대상이 이미 있음`), 가져오기 대상이 이미 있음(`파일이 이미 있음`), 없는 파일의 `open_document`, 없는 원본의 `export_test`(그 문서가 열려 있지 않으면)와 `import_test`(`프로젝트에 없는 파일`. 절대 경로 원본은 그 읽기가 낼 운영체제의 "없음" 글), 이름으로 테스트 파일이 아닌 `import_test` 원본, 이름으로 CSV가 아닌 `export_test` 대상(`.CSV` 포함), NUL이 든 경로(`경로에 NUL 글자가 있음`).
  - `열린 프로젝트가 바뀜`: `paths::same_project`로 옮기고 `ux.md` 3절에 더했다.
  - 고정 어휘: `ux.md` 3절에 `열린 프로젝트가 바뀜`, `경로에 NUL 글자가 있음`, `시스템의 글 없음`, `고른 기록 없음`을 더했다. `경로에 상위 폴더가 없음`의 뜻을 넓혔고, `대상이 이미 있음`을 가용성 축에도 적었다.
  - 시험: `places.rs`의 `the_files_an_operation_names_are_named_by_their_arguments`(`p-new-nodir`, `p-import`, `p-export-test`, `p-open`을 승인 전 `unavailable`로 바꿈), `an_arguments_own_reason_is_said_before_any_approval`. `aic_p/paths.rs`(덮어쓰는 내보내기)와 `facts.rs`(두 번째 내보내기)도 승인 전으로 바꿨다. 단위 시험: `paths::a_path_whose_folder_is_not_there_is_refused_by_the_check`, `paths_checked_in_another_project_are_refused`, `act::an_imports_and_an_exports_arguments_are_judged_before_the_approval`. 문서 대조: `tests/fixture/mod.rs`의 `the_operations_reasons_are_ux_3s_words`.
  - `aic_a`, `aic_stale`의 시험 길도 맞췄다. 원본 `legacy/old.csv`는 있되 UTF-8이 아니다(`UNREADABLE_SOURCE`). 이미 있는 대상은 확인 뒤에 만든다.
- **3. FN-F4 (고침).** 카드가 끝났고 그 제안의 행이 검토에 없으면 `proposal_targets`의 핸들을 놓는다(`Assembly::let_go_of_targets`). `AssistEvent::ConversationChanged`(조작 스냅샷이 바뀜)와 `ReviewChanged`에서 본다. `card_ended`의 부분 제거는 지웠다. 시험: `places.rs`의 `an_import_lets_go_of_its_target_however_its_card_ends`(거부, 철회, 턴의 끝, 수행 실패에서 놓음, 제안은 행을 거부할 때까지 쥠). 기능 `fixtures`의 `Assembly::held_import_targets`로 본다.
- **4. UI-F4 (시험).** `crates/hbs_view_run/tests/run/op_failure.rs`의 시험 셋이 재생 엔진으로 조작의 시작을 실패시킨다. 손 대본은 `op-error.peer`, `op-ended.peer`다.
  - 세 경우: 엔진 파일 없음(`SessionEnd::Unavailable`), 엔진의 오류 답(`ClientError`), 받을 수 없는 엔진 줄(`ControlEnded` 또는 같은 고장의 `ClientError`).
  - 보는 것: 조작에 알린 글에 호스트 절대 경로가 없고 자리 이름이 있으며, 패널의 알림은 경로를 쓴 그대로다.
  - 변이 확인: `fail_engine`이 화면의 글을 넘기게 바꾸면 뒤의 두 시험이 실패했다.
- **5. FN-F11 (고침).** `HeldPath`의 독 든 잠금은 `PoisonError::into_inner`로 받는다. 읽기마다 되감으므로 지킬 상태가 없고, `file reader interrupted`는 없어졌다. `paths::system_text`는 운영체제 오류 코드가 있을 때만 그 글을 싣고, 아니면 `시스템의 글 없음` / `No system text`다. NUL 경로는 시스템에 묻기 전에 거부한다. 시험: `held_path::a_reader_that_panicked_leaves_the_selection_readable`, `paths::a_failure_names_the_argument_and_the_systems_text`(늘림).
- **6. FN-F14 (고침).** `record_member`가 언어를 받아 `record` / `기록`이다. 저장소·정리 이유 함수가 언어별로 자리를 짓는다. 시험: `load::history_failure::a_record_folders_reason_names_it_in_the_words_language`.
- **7. UI-F9 조작 몫 (고침).** `Runs::read_record`와 그 시험을 지웠다. 그 이름을 든 계약 글(`hbs_runs.md`, `hbstudio.md`, 계약 59 상태 줄)과 주석(`export_record_for`)도 고쳤다. `act.rs:12`의 주석은 이제 `target_exists` 위에 있고, `paths.rs:45`의 주석은 `missing_parent`와 함께 없어졌다. 지운 것이라 따로 시험은 없다.
- **8. UI-F11 조작 몫 (고침).** `export_record`의 `symlink_metadata`를 지웠다. 대상이 있는지는 배경 실행기의 경로 검사가 연 `HeldPath::existing`으로 본다. 같은 꼴인 `open_folder`의 `is_dir`도 검사로 옮겼다(`Checked::folders`). 시험: `paths::a_path_whose_folder_is_not_there_is_refused_by_the_check`의 `folders` 대조, 내보내기 대상 시험들.
- **9. FN-F16 `hbstudio` 몫 (고침).** `same.rs`, `pickers.rs`, `views.rs`의 기대 글을 손으로 적었다. `views.rs`는 실제 레지스트리 문제(고정한 팩 `nowhere = "=0.1.0"`)를 만들고, 팩 상태 낱말도 손 표로 본다.
- **10. J96의 6 (고침).** `open_example`의 두 실패 글에서 받은 폴더 아래 자리를 그 폴더에서의 상대 꼴로 바꾼다(`act::example_words`). 사람의 알림은 그대로다. 시험: `act::an_examples_failure_names_what_it_made_from_the_given_folder`(실제 실패 포함).
- **11. J96의 7 (확인과 고침).**
  - 확인: `engine_place`가 받는 글(`EngineUnavailable`의 `Missing`, `SpawnFailed`)의 자리는 엔진 파일과 작업 폴더뿐이다. `SpawnFailed`의 오류는 `launch`의 `ClientError::Launch`뿐이다.
  - 고침: `engine_place`는 엔진 파일의 폴더 자신만 `엔진 폴더`라 부르고, 그 밖은 부른 쪽이 준 역할(`other`)이다. 실행 쪽은 `실행 입력`(`hbs_view_run::RUN_INPUT`), 벤치 요청은 `벤치 입력`이다. 다른 철자(대소문자, `\\?\`)도 같은 자리로 본다. `HostPlaces`에서 설치의 다른 파일은 역할 이름이 된다.
  - 시험: `hbs_view_run`의 `an_engines_locations_are_named_by_their_places_in_an_operations_words`(늘림), `paths::a_location_of_the_engines_words_is_named_by_its_place`.
- **12. J96의 12 (문서만).** 계약 59 §7 「묻히는 낱말」 아래에 두 경로 사이의 낱말이 묻히는 경우를 적었다(FN-F12, 고치지 않음).

## 수용 기준별 근거
1. 항목마다의 고침과 시험은 위와 같다(12는 문서만).
2. 사람의 화면 글이 바뀐 곳(모두 대화 패널의 조작 카드, 9번째 항목만 결과 패널):
   - 폴더가 없는 경로: `수행하지 못함(경로를 확인하지 못함 {경로}: 상위 폴더 없음)`(승인 뒤) → `쓸 수 없음(경로를 확인하지 못함 {경로}: 경로에 상위 폴더가 없음)`(승인 전).
   - 이미 있는 내보내기 대상: `수행하지 못함(대상이 이미 있음 …)` → `쓸 수 없음(대상이 이미 있음 …)`(승인 전).
   - 이미 있는 가져오기 대상: 제안 행의 거부 → `쓸 수 없음(파일이 이미 있음 …)`.
   - 없는 파일의 열기·원본: `수행하지 못함(열지 못함: … / 읽기 글)` → `쓸 수 없음(프로젝트에 없는 파일 …)`. 절대 경로 원본은 같은 읽기 글이 승인 전에 온다.
   - 이름이 맞지 않는 가져오기 원본과 내보내기 대상: 같은 글이 `수행하지 못함`에서 `쓸 수 없음`으로 바뀐다.
   - NUL 경로: Rust의 영어 글 → `경로에 NUL 글자가 있음`.
   - 시스템이 주지 않은 오류: 표준 라이브러리 글 → `시스템의 글 없음`.
   - 설치의 다른 파일: `엔진 폴더` → `실행 입력` / `벤치 입력`.
   - `open_example`의 실패: 절대 경로 → 받은 폴더에서의 상대 꼴.
   - 결과 패널의 읽지 못한 기록 행: 한국어의 `record · …` → `기록 · …`.
   - 기록의 바이트, 전송 필드, 기준 대화록은 바뀌지 않았다.
3. 핵심 gate PASS(아래).

## 설계 결정과 이유
- **성공 사실.** 받은 인자 그대로다. 실패 글이 이미 그렇고, 계약 §7과 기능 사양서도 「인자로 고른 파일은 받은 인자 그대로」다. 계약 §3의 「가림이 우선」 문장은 그 뜻으로 고쳐 적었다.
- **인자의 이유.** 경로 검사 뒤 `argument_state`에서 두 단계(확인, 수행 직전 다시 보기) 모두 본다. 확인 뒤 생긴 파일은 쓰기가 덮지 않고 거부한다(`could_not_perform`). 폴더가 없는 경로는 모든 조작에 같으므로 경로 검사 한 곳에서 본다.
- **FN-F4.** 확인 때 쥐는 설계는 두고, 끝난 카드를 스냅샷 변화에서 거른다. 제안이 성공할 때만 쥐게 바꾸면 모델로 직접 제안하는 AIC-A·AIC-STALE 시험 길이 수락할 대상을 잃는다.
- **`held_import_targets` 접근자.** `HeldPath`가 쥔 폴더 핸들은 파일 특성만 여는 핸들이라 폴더 이름 바꾸기를 막지 않았다. 이 시험의 첫 실행에서 대기 중에도 이름이 바뀌었다. 그래서 바깥에서 볼 효과가 없어, 쥔 상태를 기능 `fixtures`의 접근자로 본다.
- **잠금.** 독 든 잠금을 그대로 받는다. 오류 글을 새로 짓는 것보다 정직하고, 핸들에는 잠금이 지키는 상태가 없다.
- **`system_text`.** 오류 코드가 있으면 운영체제의 글, 없으면 고정 글이다. Windows 표준 라이브러리의 파일 함수에서 코드 없는 오류는 NUL 거부뿐이라 그것을 먼저 거부한다.
- **`record`의 영어.** 화면 변화를 줄이려고 영어는 그대로 두고 한국어만 `기록`이다.
- **`example_words`.** `hbs_workspace`는 범위 밖이다. 그 글의 경로는 받은 인자에 `Path::join`으로 이은 것이므로, 그 접두어를 지운다.
- **`engine_place`의 `other` 인자.** 그 밖의 자리를 무엇으로 부를지는 부르는 쪽(실행, 벤치)만 안다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2565 file(s) from 78 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 510 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **계약 글을 고침(범위 안).** 계약 59 §3(경로, 표의 `open_document`·`new_test`·`import_test`·`export_test`·`export_record`), §4.4(J85의 까닭), §7(`엔진 폴더`의 폭, `engine_place`, FN-F12), 상태 줄의 `read_record`. 그리고 `hbstudio.md`, `hbs_view_run.md`, `hbs_runs.md`, `hbs_files.md`, `ux.md` 3절.
- **내보내기 대상이 이미 있을 때.** 앞 계약 표는 `could_not_perform`이었다. 이제 확인 때 있으면 승인 전 `unavailable`이고, 확인 뒤 생긴 경우만 `could_not_perform`이다. 지시의 「같은 꼴의 다른 조작」으로 판단했다. 리드의 확인을 바란다.
- **`HeldPath`가 쥔 폴더.** 이름 바꾸기를 막지 않는 것을 관찰했다. 이름의 안정은 최종 이름을 다시 묻는 데(`NameChanged`) 기대고 있다. 이번에는 바꾸지 않았다.
- **세션 시작 실패.** `start_session`의 `Err`(`NoPlace`, `SessionBusy`, `GenerationExhausted`)에는 경로가 없어 자리 시험의 대상이 아니다.
- **FN-F12.** 열린 채로 둔다.
- **흔들린 시험.** `fx_brk::debug::a_breakpoint_removed_in_the_list_is_gone_from_the_run`이 gate 한 번에서 부하로 실패했고, 따로 돌리면 통과했다. 다음 gate는 PASS였다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- **`docs/manual/README.md`.**
  - 「AI에게 앱 조작 시키기」: 4182행 `export_test`(성공 사실은 받은 인자 그대로), 4215·6832행(`엔진 폴더`는 엔진을 띄우는 폴더 자신뿐, 설치의 다른 파일은 `실행 입력`/`벤치 입력`), 4218행(엔진이 쓴 글의 같은 규칙).
  - 4226·6831행: `경로에 상위 폴더가 없음`은 아직 없는 파일의 폴더가 없는 경로도 뜻한다. `경로에 NUL 글자가 있음`, `시스템의 글 없음`, `열린 프로젝트가 바뀜`, `고른 기록 없음`을 더한다.
  - 4280·4385·4460·6846행: 대상이 확인 때 이미 있으면 승인을 묻지 않고 `쓸 수 없음(대상이 이미 있음 {경로})`이고, 확인 뒤 생기면 `수행하지 못함`이다.
  - 같은 절: 없는 파일의 `open_document`와 원본, 이름이 맞지 않는 가져오기 원본·내보내기 대상, 있는 가져오기 대상도 승인 전 `쓸 수 없음`이다. `open_example`의 실패는 받은 폴더에서의 상대 꼴이다.
- **`docs/spec/functional-spec.md`.**
  - 1207행(글의 자리·경로 거부): 성공 사실은 인자 그대로, 「엔진 폴더」는 작업 폴더만, 까닭에 NUL과 `시스템의 글 없음`, 상위 폴더 없음의 뜻.
  - 1256·1257행: 내보내기 대상이 확인 때 있으면 승인 전 `쓸 수 없음`, 인자 자체의 이유가 승인 전에 온다는 것, 가져오기 대상을 카드가 끝나면 놓는다는 것.
- **`docs/architecture/code-map/app.md`.**
  - 300·318행: `Runs::read_record`를 지웠다. `export_record`와 `get_record`는 배경 실행기의 `RunResults::read_from`이다.
  - 1251행: `engine_place`의 `other` 인자와 `RUN_INPUT`.
  - 1740·1744·1761행과 조작 절: `paths::same_project`, `Checked::folders`, NUL 거부, `system_text`, `act::target_free`·`export_test_target`·`import_state`·`example_words`, `Assembly::let_go_of_targets`·`held_import_targets`(`fixtures`).
  - `hbs_files`의 `held_path.rs`(독 든 잠금), `hbs_runs`의 `load.rs`(`record_member`의 언어), `hbs_view_run`의 `tests/run/op_failure.rs`와 손 대본 둘.
- **`docs/process/handover.md`.**
  - 닫힘: FN-F3/F4/F5/F11/F14, FN-F16의 `hbstudio` 몫, UI-F2/F3/F4, UI-F9·F11의 조작 몫, J96의 6·7·11·12.
  - 열린 줄: FN-F12(계약 59 §7에 적음). `HeldPath`가 쥔 폴더가 이름 바꾸기를 막지 않는다는 관찰은 리드가 받으면 적는다.

## 리드에게 요청
- 내보내기 대상이 확인 때 이미 있으면 승인 전 `unavailable`로 바꾼 것(계약 59 §3.2 표)을 받아 주시기 바란다.
- `HeldPath`의 부모 핸들(`FILE_READ_ATTRIBUTES`, 공유 `READ`)이 쥔 폴더의 이름 바꾸기를 막지 않았다(`an_import_lets_go_of_its_target_however_its_card_ends`의 첫 실행에서 관찰). 「이름을 안정되게 쥔다」는 설명과 맞는지 판정이 필요하면 다음 꾸러미 몫이다.

REPORT BB3-FIX-OP 517d6b6148bed030095e6ed2010667ebbc0b83eb gate=PASS