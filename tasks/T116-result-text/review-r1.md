# T116 r1 리뷰
- task: T116-result-text | round: 1 | reviewed_commit: 8f2378e5c093d10ce009d91c006750d70e56cd50
- main_at_review: 4ccd2cbe0aeb88360df3a3041f4bbad3bfda308b | merge_tree: 66aed0569948b33eb79a36d92ea52241e159e54c
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-3. 리뷰 깊이: 전체(`brief.md`). 지시서 초안은 reviewer-hbstudio-1이 썼다.

요청을 받았을 때 main은 7d7214a였고 그 위에서 시험 병합과 gate를 시작했다. 도중에 T115 r2가 병합되어(main 4ccd2cb) 매니저의 요청대로 그 gate를 멈추고 4ccd2cb 위에서 다시 병합하고 gate를 돌렸다. 판정은 4ccd2cb 위의 결과로 한다. main에 T115(`hbs_view_run`)가 들어 있으므로, 이 gate는 T116이 더한 `fixtures/run_control.rs` 함수가 `hbs_view_run`의 시험·견본(같은 fixture를 path 모듈로 포함한다)에서도 컴파일되는지 함께 확인한다.

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 여유 commit 45.6 GiB, 다른 cargo·rustc 없음 |
| 1~2 | main = 4ccd2cbe0aeb88360df3a3041f4bbad3bfda308b. 보고된 커밋의 부모는 지시서의 기준 298fc41이다. 브랜치 `task/T116-result-text`가 8f2378e를 가리킨다(dev-a worktree는 다음 작업으로 옮겨 갔다) |
| 3 | `git merge --no-ff --no-edit 8f2378e` 충돌 없음 |
| 4 | merge_tree 66aed0569948b33eb79a36d92ea52241e159e54c |
| 5 | main의 gate 사본. `hbstudio env OK`, 통과(359초). 시험 결과 묶음 148개, 통과 1,551, 실패 0. `hbs_project` 단위 269, `results_text` 7, `run_control_results` 10, 기존 `results_consumer` 6, 기존 `run_control_consumer` 17, `hbs_view_run` 13과 견본 `run` 2가 통과했다. PowerShell 도구에서 직접 돌렸다. (7d7214a 위에서 시작한 첫 gate는 main이 움직여 도중에 멈췄고 판정에 쓰지 않는다. 그 병합 트리는 aa56e9a6이었다) |
| 6 | `git diff 4ccd2cb...8f2378e`를 처음부터 끝까지 읽었다. 바뀐 경로 14개, 모두 수정 가능 경로 안이다: `src/results.rs`, `src/results/{file_text,file_text_tests,test_support,text,text_tests}.rs`(새), `src/run/results.rs`, `src/run_control.rs`, `src/run_control/results.rs`(새), `fixtures/{results,run_control}.rs`(끝에 더하기만), `tests/{results_text,run_control_results}.rs`(새), `docs/interfaces/hbs_project.md`. 매니페스트·lock 변경 없음 |
| 7 | 변이 열다섯(아래) |

- 문서의 바뀐 줄: 20.1절 끝에 참조 한 줄(2027행), 20.6절 새 소절, 22.2절 표에 한 줄, 22.6절에 참조 한 줄, 22.7절 새 소절. 17·19·21절과 다른 절은 그대로다(수용 기준 1, 결정 8).
- 실행 조작의 기존 공개 enum(`UnavailableKind`, `Action`, `ActionPhase`, `*Display`)과 struct(`ControlSnapshot`, `RecordView`, `RecordActions`, `Rejection`, `ActionProgress`, `ConfirmedInputs`)의 선언은 diff에 없다. 더한 것은 `RunControlService`의 비공개 필드 둘과 새 모듈의 새 타입·새 메서드다(결정 9).
- grep: 새 소비자 시험 둘과 두 fixture에 `hbs_rpc`·`hbs_hilbench` 글자가 없고, `{:?}`가 없다(수용 기준 1). 새 제품 문구 파일에 Debug 서식이 없다(파생 `Debug`만 있다). 새 문구에 PASS·FAIL·성공·완료가 없다. "실패"는 `HashMissing::SummaryFailed`의 "요약 응답 실패"와 T114의 "파일 처리 실패"뿐이고 둘 다 사실의 이름이다.
- 기존 시험 파일(`tests/results_consumer.rs`, `src/run/tests/results_tests.rs`, `src/rowlink/tests.rs`, `tests/run_control_consumer.rs`, `src/run/tests.rs`, `tests/connection_consumer.rs`, `tests/inspection_consumer.rs`)은 diff에 없다.
- 프로세스·시각: 새 시험은 메모리 상대와 손으로 쓴 응답, fixture `target\` 아래 가짜 RESULT만 쓴다. sleep 없음. 파일을 읽는 코드는 기존 `read_selected`(T101) 그대로이고 이 작업은 바꾸지 않았다. 그래서 백업 권한 맥락의 재실행은 하지 않았다.

### 구현을 읽기 전에 정한 기대값(지시서, 접점 2 문서 20·22절, ux.md 3절에서)

| 입력·상태 | 기대 | 근거 |
|---|---|---|
| 경계 | 결과 모듈·실행 조작(문구 옮기기와 결과 요청)·fixture와 시험(더하기)·문서 20/22절의 정한 자리만. 뷰·실행 파일 변경 없음 | 결정 1·8 |
| 더하기만 | 실행 조작의 기존 enum에 갈래, 기존 struct에 필드를 더하지 않음. `stages()`는 길이 5의 빌림 그대로. Display가 바뀌는 것은 `ResultRequestError` 하나 | 결정 7·9 |
| 덮을 사실 | job(갈래 넷, terminal 조회 관측, 종료 코드 원래 토큰 `-0`·큰 정수, error 원문), 관찰 넷, 취소(없음/수락/거절과 code·message/시도했으나 결과 없음 — 대기와 불명을 단정하지 않음), 취소 증거 원문 셋, 요약 상태 여덟과 facts의 값·부재(참/거짓/없음, 0/N/없음, command_results는 원문이고 수가 아님), 어긋남, RESULT 상태·부분·줄·행 잇기, Timing 미확인, 증거는 이름만(종류 짐작 없음), 이유 17, 출처 7, 요청 오류 6 | 결정 2 |
| 같은 말 | `RecordView`의 문구가 바이트까지 그대로, 단계의 같은 사실 문구와 같음. 시도했으나 결과 없는 취소만 예외 | 결정 6 |
| 판정 금지 | PASS·FAIL·성공·완료가 결론으로 나오지 않음. 없음/거짓/0이 서로 다른 글 | 결정 5, FB-5 |
| 원문 | 다듬지 않음, 숫자 고쳐 쓰지 않음, 경로 글자 그대로(Debug 따옴표 없음) | 결정 5 |
| 비용 | 문구는 게시 때 백그라운드에서 준비. job·요약 갱신 때 RESULT 부분 문구를 다시 만들지 않음(Arc 다시 쓰기). 이유 수에 선형 | 결정 4, 20.5절 |
| 결과 요청 | 기록마다 고르기(절대 경로 그대로)·다시 읽기·다시 잇기, 기존 `RunService` 세 요청 그대로. `current`는 보이는 문서 경로가 `RunSource.path`와 같을 때만 그 스냅샷, 아니면 None(.hbtc·다른 문서 없음). 연결·terminal·요약 조건 없음. 즉시 거절은 서비스에 가지 않음. 동작 하나에 요청 하나, 재시도·자동 다시 읽기 없음. 경로를 만들지 않음. 프로젝트 세대 경계 | 결정 9 |

구현과 시험은 위와 맞는다. 다른 점은 "결함"과 "지시서의 문제"에 적는다.

### 읽은 것

- **문구 표면.** `RunResult.text: Arc<RunResultText>`와 `SelectedResult.text: Arc<SelectedResultText>`라는 공개 필드 둘을 더했다.
  - `RunResultText`는 `RunResult::assemble` 안, 즉 게시 작업의 백그라운드에서 만든다. `stages()`는 `TextStage` 다섯의 빌림 배열이다.
  - `SelectedResultText`는 `SelectedResult::new`(Reading·ReadFailed), `link_selected`의 끝, `relink_result`의 Reading 전환에서 `prepare_text`로 만든다. 부분·줄·셀·문제·잇기 문구와 파일 유래 이유(`reasons`, pub(super))를 한 번에 준비한다.
  - `assemble`은 이제 파일 유래 이유를 부분을 다시 돌지 않고 `selection.text.reasons`에서 복제해 같은 차례로 붙인다. 원래의 차례(AssociationUnverified, LocatorExecutableNotRecorded, 상태별, LinkRoute, 한계, 형태 오류, 줄 문제)는 그대로 옮겨졌다(diff 대조).
  - `SelectedResult.state`를 바꾸는 곳은 셋(`read_selected`의 ReadFailed 둘, `relink_result`의 Reading, `link_selected`)이다. 모두 뒤이어 `prepare_text`를 지난다. `read_selected` 뒤에는 늘 `link_selected`가 불린다(grep).
- **갈래.** 화면이 가를 것은 모델 정의 enum이다: `TextStage`, `PartText`(Bom/Undecoded/Line), `ResultLineDisplay`(일곱), `ResultFileDisplay`(넷), `JobClass`, `ReasonSource`. 나머지는 문자열이다. `CellText.span`·`LineText.span`은 순수 계층 `Span`이다. 행 이동은 기존 `ResultLinks.links`와 `source.row`를 그대로 쓴다.
- **원문.** 셀과 줄은 `decoded`가 아니라 span의 바이트를 그대로 옮긴다(인용·공백 보존). UTF-8이 아니면 "원문 글자 제공 안 됨(원본 바이트 보존)"이다. 종료 코드·error·data·warnings·files·증거는 `RawJson::as_str` 그대로다. 해시는 JSON 원문이라 따옴표가 붙은 채다. 경로는 `display()`이고 Debug 따옴표가 없다.
- **없음과 값.** `optional`/`raw`/`count`/`boolean`이 None을 "제공 안 됨"으로, `Some("")`을 빈 글로, 0을 "0"으로, false를 "거짓(false)"으로 따로 낸다. files가 `Some({})`이면 "이름별 존재 관찰(종류 추정 안 함)"이고 None이면 "제공 안 됨"이다.
- **같은 말.** `run_control.rs`의 `unavailable_text`, 관찰, 요약, job 문구와 응답이 있는 취소 문구를 `results/text.rs`로 옮겼다. 옮기기 전후의 문자열을 diff에서 한 줄씩 대조했고 같다. 큐 대기·응답 대기·시작 문구는 실행 조작에 남았다. 단계의 취소는 `cancel_attempted`이고 결과가 없으면 "취소를 시도했으나 결과 없음: 다시 보내지 않음"이다(결정 2 ①의 예외).
- **요청 오류.** `ResultRequestError`의 Display만 바뀌었다(Debug → 사람 문구 여섯).
- **결과 요청**(`run_control/results.rs`).
  - `select_result`·`reread_result`·`relink_result`는 `reconcile` 뒤 실행 서비스 없음(ServiceNotOpen), 기록 없음(MissingRun), 고른 것 없음(NotChosen), 읽은 바이트 없음(NoReadBytes)을 바깥 `Err`로 즉시 거절한다. 그 경우 `RunService`를 부르지 않는다.
  - 통과하면 `current`를 정하고 `RunService`의 같은 이름 요청을 한 번 부른다. `current`는 보이는 문서(`reconcile`이 `Workspace::visible()`로 맞춘다)의 게시 경로가 `RunSource.path`와 같고 형식 문서가 아닐 때의 `snapshot().document`다.
  - 요청마다 `ResultRequestId`를 두고 Waiting → Applied/Rejected로 `operations`에 게시한다. 다음 명시적 요청 때 끝난 항목을 치운다. 완료는 프로젝트 세대가 같을 때만 반영한다. 프로젝트가 바뀌면 `result_operations`를 비운다.
  - 반환 Task를 버려도 안쪽 spawn이 게시를 계속한다. 원격 동작 큐(`pending`)와 조회 예약에 들어가지 않는다.
  - `ResultControlSnapshot`은 기존 `ControlSnapshot`과 같은 백그라운드 작업에서 준비되고 같은 때 교체·해제된다.
- **문서.** 20.6절의 갈래별 문구 표와 22.7절의 메서드 표가 코드와 맞는다. 보고서의 표도 같다.

### 변이 (시험 병합 트리에서 하나씩 적용하고 `cargo test --locked -j 2 -p hbs_project --lib --test results_text --test run_control_results --test results_consumer --test run_control_consumer --no-fail-fast`를 돌린 뒤 되돌렸다)

변이 전마다 여유 commit이 8 GiB 이상이고 다른 cargo 빌드가 하나 이하인지 확인했다(결정 기록 37).

| # | 변이 | 결과 |
|---|---|---|
| T1 | `ResultRequestError::Superseded`의 Display를 Debug로 (기준 5) | 잡힘: `request_errors_and_model_labels_are_distinct_and_not_debug`, `superseded_and_forgotten_local_requests_publish_the_model_error` |
| T2 | 시도했으나 결과 없는 취소를 "취소 요청 안 함"으로 (결정 2 ①) | 잡힘: `every_summary_observation_and_cancel_scene_has_human_text` |
| T3 | 없는 수를 "0"으로 (FB-5) | 잡힘: `missing_values_unknown_status_and_terminal_start_are_distinct` |
| T4 | 다시 잇기의 읽는 중 전환에서 문구를 다시 준비하지 않는다 | **살아남음**(전부 통과). F1 |
| T5 | 잇기 뒤 문구를 다시 준비하지 않는다 (결정 4) | 잡힘: 열둘(기존 `results_consumer` 둘 포함) |
| T6 | 보이는 문서면 경로와 상관없이 `current`로 준다 (결정 9) | 잡힘: `only_visible_matching_csv_is_supplied_as_current` |
| T7 | 다음 명시적 요청 때 끝난 `operations` 항목을 치우지 않는다 (22.7절) | **살아남음**(전부 통과). F2 |
| T8 | 늦은 완료의 프로젝트 세대 검사를 지운다 (결정 9) | 살아남음. 관찰 1 |
| T9 | 게시마다 선택 문구를 새로 준비한다 (결정 4, 기준 6) | 잡힘: `ten_thousand_result_lines_share_prepared_text_across_job_publications`, `file_changes_edits_time_and_job_updates_need_explicit_reread_or_relink` |
| T10 | 셀 원문의 따옴표를 벗긴다 (결정 5) | 잡힘: `file_parts_problems_shapes_and_link_counts_are_ready_to_render` |
| T11 | terminal 시작 응답을 terminal 조회 관측으로 (결정 2 ①) | 잡힘: `missing_values_unknown_status_and_terminal_start_are_distinct` |
| T12 | 다시 잇기의 즉시 거절을 빼고 서비스에 맡긴다 (결정 9) | 잡힘: `unavailable_actions_and_file_failures_have_separate_branches_and_text` |
| T13 | `current`의 형식 문서 검사를 지운다 | 살아남음. 관찰 2 |
| T14 | UTF-8이 아닌 줄·셀 원문을 손실 변환 글로 | 살아남음. 관찰 3 |
| T15 | `run.passed` 거짓을 "제공 안 됨"으로 (FB-5) | 잡힘: 둘(`missing_values_…`, `prepared_stages_…`) |

모두 컴파일되었고 잡힌 것은 시험의 단정에서 실패했다. 살아남은 변이의 실행이 변이 밖의 시험 309개(단위 269, `results_consumer` 6, `results_text` 7, `run_control_consumer` 17, `run_control_results` 10) 통과를 함께 보였다. 소스를 되돌렸고 `git status --porcelain`이 비었다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 경계 | 확인됨 | 바뀐 경로 14개, 문서의 바뀐 자리, 실행 조작 공개 선언 불변, grep(위). gate paths 통과 |
| 2 덮음 | 확인됨 | `results_text`의 장면 시험 다섯(기존 장면 전부와 더한 MIXED_LINES·UNBOUND·OPEN_QUOTE·취소 넷·관찰 넷·요약 여덟·상태 없음·terminal 시작만). 크레이트 안 시험이 제품 경로로 못 만드는 갈래(`LinkRoute::SourceLocator`, `LocatorUnavailable::Reported`의 여덟, 해시 같음·다름, SourceLine 잇기, 불완전 조회, 내부 연결 오류, 끝에서 끊긴 UTF-8)를 직접 만들어 확인한다. 이유 17·요약 한계 10·RESULT 한계 8·줄 종류 7·계약 상태 3·위치 사유 8·해시 부재 7·Unlinked 12·요청 오류 6·JobClass 4·출처 7·부재 7이 비어 있지 않고 서로 다르다. T2·T5·T10 |
| 3 원문·판정 금지 | 확인됨 | `prepared_stages_keep_original_numbers_booleans_json_and_evidence`(`-0`, `1e-10`, `Executed=No`, `FAKE_REASON`, 인용 셀, 줄 원문 바이트, PASSED_ZERO의 참과 0, 이유에 PASS·성공·완료 없음), `missing_values_unknown_status_and_terminal_start_are_distinct`(큰 정수 종료 코드, 부재는 "제공 안 됨", `fake_future_state`, terminal 시작은 관측 아님). Timing 미확인. T3·T10·T11·T15 |
| 4 같은 말 | 확인됨 | `shared_facts_keep_run_control_record_text_byte_identical`(취소 수락 전후·요약 받음), 기존 `run_control_consumer` 17개가 바뀌지 않고 통과, 읽기 실패 문구는 `file_error_text` 자체를 부르고 단위 시험이 같은 글을 단정. 옮긴 문자열의 diff 대조(위) |
| 5 요청 오류 | 확인됨 | `request_errors_and_model_labels_are_distinct_and_not_debug`가 여섯 Display를 그대로 단정한다. `every_late_request_error_preserves_the_branch_and_same_display`가 조작 거절의 갈래·문구·원래 오류를 대조한다. T1 |
| 6 준비 비용 | 확인됨 | `ten_thousand_result_lines_share_prepared_text_across_job_publications`(1만 줄, job 넷의 다시 준비에서 같은 Arc), `file_changes_edits_time_and_job_updates_need_explicit_reread_or_relink`(실제 실행 조작의 job 조회 게시 전후 같은 Arc). T9. 이유 문구는 게시마다 다시 만든다(관찰 5) |
| 7 결과 요청 | 확인됨 | `run_control_results` 10개: 읽는 중→읽음과 원격 요청 수 불변(끊은 뒤), 보관 기록 복원 뒤 무연결 고르기, 파일 바꾼 뒤 다시 읽기 전까지 앞 바이트·다시 읽기 뒤 새 바이트·지운 뒤 디스크 없는 다시 잇기, 가짜 시각 3600초 뒤 같은 Arc, 보이는 소스 문서의 같음·편집 뒤 다름·다른 문서·숨김·.hbtc의 제공 안 됨, 요청 순간 캡처, 즉시 거절 넷과 선택 불변, 두 번 고르기의 밀림, 해소 뒤 MissingRun, 프로젝트 교체, 없는 파일·상대 경로가 결과의 읽기 실패이고 요청 오류가 아님. T6·T12. 다시 잇기 대기 중의 게시(F1)와 끝난 항목 치우기(F2)는 시험이 보지 않는다 |
| 8 기존 | 확인됨 | 지시서가 적은 기존 시험 파일이 diff에 없고 gate에서 통과. `stages()`는 diff에 없다. 이유의 차례는 옮긴 코드 대조와 기존 `results_consumer`로 확인 |
| 9 문서와 보고 | 확인됨 | 20.6절이 결정 3·4·5·8을, 22.7절이 결정 9를 담는다. 보고서에 표면의 꼴과 이유, 갈래별 문구 표와 근거, M6-2b가 빌릴 곳, 옮긴 함수 범위, 결과 요청 표, M6-2b가 할 일, 후속 후보, 시험 수·시간, gate 시간이 있다 |

## 결함

차단·주요 없음.

F1 [경미] `crates/hbs_project/tests/run_control_results.rs`(시험 공백), 대상 코드 `crates/hbs_project/src/run/results.rs`의 `relink_result`. 어긴 요구: 결정 9("읽는 중은 결과의 파일 상태로 보인다"), 결정 4, TS-1.
   실패 방식: 다시 잇기가 대기하는 동안 게시된 결과가 상태와 다른 문구를 보여도 시험이 모두 통과한다.
   - 변이 T4: `relink_result`에서 `state = Reading` 뒤의 `prepare_text()`를 뺐다.
     - 그러면 다시 잇기가 끝나기 전 게시에서 `SelectedResult.state`는 Reading인데, `text.kind`·`status`는 앞의 "RESULT 읽음"이고 `file` 문구도 남는다.
     - `RunResult.reasons`(이제 `text.reasons`에서 온다)에도 Reading이 없고 앞의 LinkRoute·한계·줄 문제가 남는다.
     - 그래도 전부 통과한다.
   - 지금 코드는 맞다(`prepare_text`가 있다. 읽어서 확인). 고르기의 읽는 중은 `select_publishes_reading_then_rows_without_any_remote_request`가 관찰한다. 다시 잇기의 대기 중 게시를 보는 시험이 없다.
   - 재현: 고르고 읽은 뒤 `hold_run_queue`로 큐를 잡고 `relink_result`를 부른다. 놓기 전의 `result(&t)`에서 `selected.state`와 `text.result.kind`, `reasons`를 비교한다.

F2 [경미] 같은 파일(시험 공백), 대상 코드 `crates/hbs_project/src/run_control/results.rs`의 `result_action`. 어긴 요구: 접점 22.7절("다음 명시적 동작에서 끝난 항목을 치운다"), TS-1.
   실패 방식: 끝난 RESULT 요청 항목이 `operations`에서 영영 치워지지 않아도 시험이 통과한다.
   - 변이 T7: 새 요청 때 끝난 항목을 거르는 `retain`을 지웠다. 그러면 한 세션의 Applied·Rejected 항목이 요청마다 쌓이고, 화면은 이미 지난 결과를 계속 받는다. 그래도 전부 통과한다.
   - 시험은 `operations`에 원하는 항목이 "있는지"(`any`, `last`, `[0]`)만 본다. 앞의 끝난 항목이 없어졌는지는 보지 않는다.
   - 지금 코드는 치운다(읽어서 확인).

F3 [경미] `crates/hbs_project/src/results/text.rs`의 `job_class`와 `crates/hbs_project/src/results.rs`의 `RunResult::job()`. 어긴 요구: `AGENTS.md` 8절("중복 구현을 남기지 않는다").
   실패 방식: job 상태를 넷으로 가르는 같은 규칙(없음 → NotProvided, `is_active` → Active, `is_terminal` → Terminal, 나머지 → Unknown)이 두 곳에 따로 있다.
   - `RunResultText.job.class`·`class_text`·`status`는 새 `job_class()`로 만든다.
   - 실행 조작 기록의 `job_text`(`run_control.rs`의 `record_view`)와 화면이 읽는 `RunResult::job().class`는 기존 `job()` 안의 match로 만든다.
   - 지금은 결과가 같다. 한쪽만 바뀌면 단계의 갈래와 기록·`stages()`의 갈래가 어긋나는데, 그것을 잡는 시험은 `shared_facts_…`의 두 장면(active, terminal)뿐이다.

## 이전 결함의 상태

첫 회차라 없음.

## 지시서의 문제

1. **행 잇기 문구가 ux.md 2절의 [요구]와 다르다**(매니저가 reviewer-hbstudio-1의 M6-2b 초안 작업에서 본 것을 알려 와 대조했다).
   - ux.md 2절 [요구]: 문제·결과에서 행으로 이동할 때 위치 찾기 결과를 "정확 / 모호(후보 목록) / 슬롯까지 / 없음"으로 보여 준다(계획 4장).
   - 기존 검사 패널(`hbs_view_problems/src/presentation.rs` 292·298·305행)은 "정확", "모호 · 후보 목록", "슬롯까지"를 쓴다. 접점 18절(1744행)도 "정확/모호/슬롯까지/없음"이다.
   - T116이 준비한 `LineText.link`는 "이은 행 / 모호: 후보 N개 / 슬롯만: 행 N개 / 찾지 못함"이다.
   - 이것은 지시서 결정 2 ③의 낱말("이은 행 / 모호와 후보 수 / 슬롯만과 행 수 / 찾지 못함")을 그대로 따른 것이다. 결정 5의 고정 어휘는 ux.md 3절만 가리킨다. 그래서 개발자의 결함으로 세지 않는다.
   - 행 잇기 문구를 검사 패널과 맞추는 일은 지시서가 범위 밖·후속 후보로 두었고, 보고서도 후속 후보로 적었다.
   - 매니저 설명으로는 M6-2b가 순수 계층 enum(`IndexedRowLookup`)을 갈라 ux의 넷을 붙인다. 그러면 화면은 막히지 않는다. 다만 그때 `LineText.link`의 이 네 문구는 화면에 쓰이지 않거나, ux와 다른 낱말로 같은 사실을 말하는 두 번째 출처가 된다. 정리는 매니저가 정한다.
2. 그 밖에 없음.

관찰(결함 아님)
1. 변이 T8(늦은 완료의 프로젝트 세대 검사 삭제)이 살아남는다. 프로젝트가 바뀌면 `result_operations`를 비우므로, 늦은 완료가 자기 `ResultRequestId`를 찾지 못하고 새 프로젝트의 게시만 다시 한다. `replacement_during_request_cannot_publish_into_new_project`는 그래서 두 방어 중 하나만 지워도 통과한다. 두 번째 방어선이다.
2. 변이 T13(`current`의 형식 문서 검사 삭제)이 살아남는다. 형식 문서에서 시작한 실행도 `RunSource.path`는 생성 CSV의 경로이고, 형식 경로는 `authoring`에 따로 있다(`run/authoring.rs` 97행). 그래서 보이는 형식 문서의 경로가 `RunSource.path`와 같은 경우가 생기지 않는다. 지금 길에서는 겹친 검사다.
3. 변이 T14(UTF-8이 아닌 줄·셀 원문의 손실 변환)가 살아남는다. RESULT가 UTF-8이 아니면 파일 전체가 `Undecoded` 한 부분이 되고 줄이 없다(`hbs_hilbench` `wire.rs` 87행). 그래서 `raw_span`의 "원문 글자 제공 안 됨" 갈래에는 지금 닿지 않는다.
4. `error_kind_text`의 `ErrorKind::UnknownSchema`는 "schema: 이 버전이 모르는 값"이고 원문(`excerpt`)을 싣지 않는다. ux.md 3절의 고정 어휘는 "이 버전이 모르는 값(원문과 함께)"다. 다만 이 함수는 `SourceLocatorUnavailable::InvalidRaw` 안에서만 불린다. 그 값을 만드는 위치 해석(`wire.rs` 2061~2092행)에서 `InvalidRaw`가 되는 것은 JSON 오류뿐이라 지금은 닿지 않는다. 위치의 모르는 schema는 따로 원문과 함께 보인다.
5. 게시마다 `RunResultText::prepare`가 이유 문구 전부를 다시 만든다. 이유에는 RESULT의 줄 문제가 줄마다 들어 있다. 그래서 깨진 줄이 많은 RESULT를 고르면 job 조회 게시마다 그 수만큼 문구를 다시 만든다(백그라운드).
   - 20.5절은 "결과 게시 때 이유 수에 비례한 목록을 만든다"를 이미 허용했다. T116 전에도 게시마다 이유를 복제했고, 부분 전체를 다시 돌았다.
   - 결정 4가 요구한 RESULT 부분 문구의 Arc 다시 쓰기는 지킨다. 20.6절도 "이후 게시에서는 최신 사실과 이유 수에 비례한다"고 적었다.
6. `RunResult`와 `SelectedResult`에 공개 필드 `text`가 더해졌다.
   - 결정 9가 필드 더하기를 막은 것은 실행 조작의 struct이고, 이 둘은 결정 4의 준비된 문구를 담는 자리다.
   - `SelectedResultText`에 pub(super) 필드가 있어, 이제 크레이트 밖에서 `SelectedResult`를 글자 그대로 만들 수 없다.
   - main 4ccd2cb에서 이 둘을 struct 글자로 만드는 곳은 `hbs_project` 안의 넷뿐이고, T116이 그 넷을 `SelectedResult::new`로 바꿨다. 크레이트 밖에는 없다(grep: `RunResult {`, `SelectedResult {`). 소비자는 `prepare_result`와 `ResultInput::Retained`로만 얻는다(20.5절).

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 hilbench의 요약·RESULT·job 응답과 그 문구가 맞는지 | 시험은 메모리 상대와 손으로 쓴 fixture만 쓴다. 결과 도구와 RESULT 형식은 연동 미검증이다(HC-215~225) |
| 결과 단계 화면에서의 표시 | 이 작업에 화면이 없다(M6-2b) |
| 성능 목표 | 재지 않았다. 1만 줄 RESULT에서 부분 문구 Arc가 같음만 시험으로 봤다 |
| 이 버전이 모르는 `ShapeProblem`(비공개 확장 enum)의 미래 갈래 | 지금 갈래 18개는 모두 따로 문구가 있고, 와일드카드는 `#[non_exhaustive]` 때문에 필요한 미래 갈래용이다. 만들 수 없어 시험하지 않았다 |

## gate 출력

시험 병합 트리(main 4ccd2cb 위)에서 main의 gate 사본을 돌렸다. 로그는 review worktree의 `target\t116-r1-gate.log`다. 머리, 이 작업의 시험과 같은 fixture를 쓰는 `hbs_view_run`의 시험, 끝부분이다.

```text
[gate] START inputs
> git merge-base --is-ancestor 298fc41090bcfd9f28e0ca3d4b52f8105cd19e23 HEAD
> git merge-base --is-ancestor 4ccd2cbe0aeb88360df3a3041f4bbad3bfda308b HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T116-result-text\brief.md; change-base=4ccd2cbe0aeb88360df3a3041f4bbad3bfda308b
[gate] START toolchain
...
Running unittests src\lib.rs (target\debug\deps\hbs_project-9495915fbec56280.exe)
test result: ok. 269 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.07s
Running tests\results_consumer.rs (target\debug\deps\results_consumer-ecf0c569762890bd.exe)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Running tests\results_text.rs (target\debug\deps\results_text-bc8e7a293928546a.exe)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
Running tests\run_control_consumer.rs (target\debug\deps\run_control_consumer-31c20f2366639711.exe)
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
Running tests\run_control_results.rs (target\debug\deps\run_control_results-2c46e7940beedd82.exe)
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
Running unittests src\lib.rs (target\debug\deps\hbs_view_run-44672beef7464f98.exe)
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.55s
Running unittests examples\run.rs (target\debug\examples\run-e79eaf62ba59d945.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.13s
...
[gate] START dependencies
[gate] Architecture: 25 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-3\Cargo.toml --metadata-path D:\hbstudio-wt\review-3\target\gate-dependencies-47070f4b000c4323a4d68411be60572a.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 14 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`, `gate exit 0 seconds 359.1`.
