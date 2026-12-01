# FU3-FIX-A 보고 (2회차)
- rev: 21 | package: FU3-FIX-A | status: done
- branch: pkg/FU3-FIX-A | commit: 12780d2ab1728d8aea81f53ef5904d6bbb2e2c9b | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지 본문이다. 1회차는 `report.md`.

## 변경 요약
2회차는 fix-2.md의 N1~N3만 고쳤다. 커밋 둘을 더했다: 1회차의 끝 커밋 `a83233486` 위에 `48042a4b`, 그리고 `12780d2a`다. 보고한 커밋은 다시 쓰지 않았다.

- **N1 고침. AI가 시작한 실행은 저장하지 않는다.**
  - 관찰 먼저: 새 시험 `crates/hbstudio/tests/aic_f/places.rs`의 `an_operations_run_saves_no_unsaved_input_of_the_person`으로 확인했다.
    - 장면: `main.hbt`가 `lib.hbt`를 가져오고, `lib.hbt`를 열어 편집한 채 `start_simulation {file:"main.hbt"}`를 부른다.
    - 고침을 끈 변이로 돌리니 실패했다. 실행 패널이 `lib.hbt`를 저장하고 실행을 시작했다는 뜻이다. 되돌린 뒤 통과한다.
  - 고침: `crates/hbs_view_run/src/launch.rs` `Launch::advance`에 갈래를 하나 더했다.
    - 조건: 실행 입력 가운데 저장 안 된 문서(`RunInputsReason::Unsaved`가 모은 것)가 있고, 조작이 시작한 실행이다.
    - 그러면 저장하지 않고 `OperationStep::Unavailable(저장 안 된 편집 {자리})`로 끝낸다.
    - 자리는 「글의 자리」(`operation_place`)를 따르고, 여럿이면 `, `로 잇는다.
    - 화면의 글은 같은 까닭을 경로로 말한다(새 `operation_unavailable_placed`).
    - 사람의 시작은 지금처럼 먼저 저장한다(EXE-8).
  - 쓸 수 없음이 `CouldNotPerform`으로 바뀌지 않게 `start_operation`도 바꿨다. 시작이 시작된 뒤에는 `Ok`를 돌려주고, 끝(Failed, Unavailable, Started)은 차례(step)가 말한다.
  - 시험이 보는 것: 이유 `Unsaved edits lib.hbt` / `저장 안 된 편집 lib.hbt`, 디스크의 바이트가 그대로임, 문서가 여전히 dirty임, 실행이 없음.
- **N2 고침. 정거장 글이 경로를 받아 짓는다.**
  - `hbs_station`에 경로마다 `show`를 받아 글을 짓는 함수를 더했다:
    - `EngineUnavailable::message_with_paths`
    - `StationError::reason_with_paths`, `message_with_paths`
    - `SessionEnd::message_with_paths`
    - `EngineUnavailable::path()`
  - `message_in`과 `reason_in`은 경로를 그대로 주어 위 함수를 부른다. 그래서 화면의 글은 같다. 시험이 손으로 쓴 두 언어의 글로 고정한다.
  - `SpawnFailed`의 세부: 프로세스 오류(`ClientError::Launch`, `ClientError::Transport`)이면 `hbs_rpc::Error::said_with_paths(show)`로 짓는다.
  - `hbs_view_run`에서 지운 것: `engine_named`(글 속 철자 바꿔 끼우기), `engine_role`, `engine_unavailable_with_paths`, `station_error_with_paths`.
  - 새로 낸 것:
    - `engine_place(lang, root, engine, path)`: 프로젝트 아래면 상대 경로, 엔진의 파일이면 `엔진 프로그램`, 그 밖은 `엔진 폴더`.
    - `station_engine(error)`.
  - `RunStartBlock::answer_with_paths`와 `clause_with_paths`는 정거장의 `*_with_paths`를 부른다. `RunStartBlock::engine()`도 새로 냈다.
  - 부르는 자리를 모두 새 길로 옮겼다:
    - launch.rs의 세션 시작 오류와 `SessionEnd::Unavailable`(뿌리는 새 `operation_root()`)
    - panel.rs의 `start_for_operation`
    - hbstudio의 `station_words`(이제 뿌리를 받는다), `finish_refusal`, run.rs의 `bench_discover` 엔진 없음, assembly_bench.rs의 두 호출
- **N3 고침. 띄우기 검증의 작업 폴더 경로.**
  - `hbs_rpc`에 `Error::said_with_paths(show)`를 더했다. `said()`는 이 함수에 경로를 그대로 준다.
  - AI 조작의 글에서는 정거장을 지나 `engine_place`가 작업 폴더를 `엔진 폴더` / `Engine folder`로 말한다.
  - 계약 59의 7절 역할 목록에 이 역할을 더했다. 엔진 클라이언트가 프로그램의 폴더에서 띄우므로, 엔진 파일 말고 그 글에 나오는 자리는 이 폴더뿐이다.
- **gate 1차 실패의 고침(`12780d2a`).** `tests/surface/one_language.rs`의 `DEFAULTS` 표에서 `hbs_station/src/lib.rs` 줄을 고쳤다.

## 수용 기준별 근거
- **N1**
  - `aic_f::places::an_operations_run_saves_no_unsaved_input_of_the_person`. 변이를 넣은 실행에서 실패하는 것을 먼저 관찰했다.
  - 기존 `aic_p::runs`, `aic_p::bench`, `aic_f::*` 36개가 통과한다.
  - 사람의 저장은 hbs_view_run의 시험 셋이 통과한다: `failed_save_keeps_foreign_bytes_and_starts_no_session`, `save_and_run_names_the_documents_it_saves`, `saved_current_input_opens_one_session_and_reuses_the_selection`.
- **N2**
  - `hbs_station` `engine_words::an_engines_words_name_its_locations_as_the_caller_names_them`.
  - `hbs_view_run` `operation_words::an_engines_locations_are_named_by_their_places_in_an_operations_words`.
  - `engine_named`는 저장소에서 사라졌다(grep 0).
- **N3**
  - `hbs_rpc` `process::tests::a_missing_working_folder_is_the_path_of_its_refusal`: 실제 `LaunchSpec::command`가 없는 작업 폴더를 거부한다. `said_with_paths`가 그 이름만 바꾼다.
  - `said::tests`에 `show` 단언을 더했다.
  - 정거장 시험의 셋째 원인에서 작업 폴더가 `FOLDER`로 나온다. `engine_place`의 폴더는 `엔진 폴더`다.

## 설계 결정과 이유
- **거부를 실행 패널에서 한다.** 분석이 모은 실행 입력(가져온 파일, 절차 파일)을 아는 곳이 거기뿐이다.
- **`start_operation`은 시작이 시작된 뒤 `Ok`다.** `Err`를 돌려주면 조립이 먼저 `CouldNotPerform`으로 끝내 버린다. 그러면 쓸 수 없음과 수행하지 못함이 섞인다.
- **정거장이 `show`로 글을 짓는다.** 그래서 화면과 조작의 글이 한 곳에서 나온다.
- **정거장 시험의 작업 폴더 오류는 손으로 고친 값이다.** 진짜 거부는 hbs_rpc 시험이 본다.

## gate 출력
1차(`48042a4b`)는 `[gate] FAIL [tests]`였다. 원인은 `surface::one_language::the_detector_lists_a_default_put_back_to_korean`이었고 위처럼 고쳤다. 2차(`12780d2a`)의 마지막 줄:
```
[gate] Clippy pass: all targets
[gate] Compiled sources: 2970 file(s) from 72 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 820 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 계약 문서를 고쳤다:
  - `docs/interfaces/hbs_view_run.md`
  - `hbs_station.md`
  - `hbs_rpc.md`
  - `hbs_control_mcp.md`: 4.4절 C4의 모든 입력, 7절 역할 `엔진 폴더`, 시스템 글 줄
  - `hbstudio.md`
- `run_file_state`의 `저장 안 된 편집 {shown}`(프로젝트 밖이면 파일 이름)은 계약 그대로 두었다.

## 의존성과 lock 변경
없음

## 리드에게 요청
없음

REPORT FU3-FIX-A 12780d2ab1728d8aea81f53ef5904d6bbb2e2c9b gate=PASS
