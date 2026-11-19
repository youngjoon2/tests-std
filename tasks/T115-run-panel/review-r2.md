# T115 r2 리뷰 (첫 리뷰)
- task: T115-run-panel | round: 2 | reviewed_commit: 8ced769cd2f07747d10e81a693b84a5925fe63d1
- main_at_review: 7d7214abfbf7567f4ec5c3df61f9b4e0704f0c4c | merge_tree: 939e8fa48bc4a28ca8ba73aaa8d18338eeea471c
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-3. 리뷰 깊이: 전체(`brief.md`, `fix-r2.md`). 지시서 초안은 reviewer-hbstudio-1이 썼다.

r1(`78481db`, 기준 298fc41)은 main 7d7214a(T113 병합 뒤)와 워크스페이스 `Cargo.toml` members에서 충돌해, 매니저가 rebase만 하는 r2를 보냈다. 매니저의 요청대로 diff 읽기와 변이는 r1 커밋 자체(review-3을 그 커밋에 detached로 두고)에서 먼저 했고, 판정은 r2의 시험 병합과 gate로 한다. r1과 r2의 내용이 같음은 `git range-diff`와 트리 해시로 확인한다.

## 수행한 검증

### r2 (판정의 근거)

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 여유 commit 45.4 GiB, 다른 cargo·rustc 없음 |
| 1~2 | main = 7d7214abfbf7567f4ec5c3df61f9b4e0704f0c4c. 보고된 커밋 8ced769의 부모가 이 main이다. dev-b worktree의 HEAD가 8ced769이고 깨끗하다 |
| 내용 동일 | `git range-diff 298fc41..78481db 7d7214a..8ced769`: 차이는 `Cargo.toml` members 위치의 문맥(main에 들어온 `hbs_view_conversation` 줄)뿐이다. `crates/hbs_view_run`의 트리 해시가 r1과 r2에서 같다(05ba663a). `Cargo.lock`의 더한 덩어리는 r1과 같은 `hbs_view_run` 항목 11줄이다(외부 패키지의 추가·삭제·판 변경 없음). 새 기준 대비 바뀐 경로는 r1과 같은 10개다 |
| 3 | `git merge --no-ff --no-edit 8ced769` 충돌 없음 |
| 4 | merge_tree 939e8fa48bc4a28ca8ba73aaa8d18338eeea471c |
| 5 | main의 gate 사본. `hbstudio env OK`, 통과(294초). 시험 결과 묶음 146개, 통과 1,527, 실패 0. `hbs_view_run` 13개, 견본 `run` 2개 통과. PowerShell 도구에서 직접 돌렸다 |
| 6 | 내용이 r1과 같아 r1 커밋 위에서 한 diff 읽기와 변이(아래)를 그대로 쓴다 |

### r1 커밋 위에서 한 검토

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 여유 commit 44.5 GiB. 변이 도중 다른 cargo 빌드가 둘일 때 두 번 기다렸다(결정 기록 37) |
| 6 | `git diff 298fc41...78481db`를 처음부터 끝까지 읽었다. 바뀐 경로 10개: `Cargo.toml`(members 한 줄), `Cargo.lock`(새 패키지 항목만), `crates/hbs_view_run/**`(매니페스트, README, `examples/run.rs`, `examples/support/mod.rs`, `src/{lib,panel,presentation,tests}.rs`). 모두 수정 가능 경로 안이다 |
| 7 | 변이 열하나(아래). 살아남은 변이의 실행이 r1 그대로의 시험 13개 통과를 함께 보였다 |

- 매니페스트: 일반 의존 gpui·`hbs_ui`·`hbs_project`, dev 의존 gpui `test-support`·`gpui_platform`·`futures`(=0.3.34, 기본 기능 없이 `std`·`async-await`·`executor`), `[[example]] run`(`test = true`). 새 외부 패키지 없음.
- 수용 기준 1의 grep: `crates/hbs_view_run/{src,examples}`에 `hbs_rpc`·`hbs_hilbench`·`hbs_agent` 글자와 `{:?}`가 없다. `Rejection.original`과 `RecordView.result`를 읽지 않는다.
- 견본의 `current_exe().unwrap()` 등은 견본 안의 시험 모듈(`#[allow(clippy::unwrap_used, …)]`)에 있다. 시험 밖이 아니다.
- 프로세스: 시험과 견본은 공개 `Backend`의 메모리 상대와 손으로 쓴 MCP 응답만 쓴다. hilbench·대역 실행 파일을 띄우지 않는다. 견본의 자리는 실행 파일 옆 `fake-run-<pid>-<serial>`이고 프로젝트와 상태 폴더가 따로다. 제품 코드에 파일 IO가 없어 백업 권한 맥락의 재실행은 하지 않았다.

### 구현을 읽기 전에 정한 기대값(지시서, 접점 2 문서 22절에서)

| 입력·상태 | 기대 | 근거 |
|---|---|---|
| 생성 | (workspace, `Entity<RunControlService>`, appearance, …). 서비스를 만들지 않음. 생성자·render에서 키 등록 없음, 앱 단축키 없음 | 결정 2 |
| 갈래 | `run_control`의 enum만. `Rejection.original`·`RecordView.result` 안쪽·IO 타입을 가르거나 `{:?}`로 보이지 않음 | 결정 3 |
| 시작 자리 | 대상은 보이는 문서 경로(읽기 전용). 확인 중/가능/사용 불가(description). 연결 이유면 상태 표시줄 안내 | 결정 4 |
| 입력 셋 | 처음 None. Enter 확정만 실림. 확정 값과 쓰는 글이 구분됨. 지우면 None. 빈 글 확정의 규칙을 적음. 파일 존재를 읽지 않음 | 결정 4 |
| 실행 | 그때의 확정 값으로 `start` 한 번. 즉시 거절은 description. 진행 중은 비활성. "조건 다시 확인"은 `refresh_availability`. 저장을 대신하지 않음 | 결정 4 |
| 기록 | 가상 목록. 문구는 `*_text` 그대로, job status·진행 넷은 원문 또는 "제공 안 됨"(숫자 토큰·앞자리 0 그대로, 막대·백분율 없음), 마지막 조회 경과는 게시 때 값 | 결정 5 |
| 동작 | 취소·다시 관찰·관찰 멈춤·해소는 `actions`대로 활성/비활성과 이유, 누르면 한 번. 해소는 "기록에서 지움(원격 취소 아님)" | 결정 5 |
| 대기 | `operations`의 description, `next_query_at`이면 "다음 조회 예약 있음". 화면 타이머 없음 | 결정 5, PF-4 |
| 안내 | 머리에 연동 미검증과 "MCP mock 결과(실장비 결과 아님)"가 늘 | 결정 6 |
| 정직성 | Started·ok·progress=100·취소 수락·요약 받음을 성공·완료·취소됨으로 쓰지 않음. 끊김을 job 끝으로 쓰지 않음 | 22.6절 |

구현과 시험은 위와 맞는다. 다른 점은 "결함"에 적는다.

### 읽은 것

- 구조: `create(workspace, control, appearance, window, cx)`. 서비스 관찰 때 스냅샷을 백그라운드에 넘겨 `presentation::prepare`로 문구 행을 만들고 Arc를 바꾼다. render는 준비된 값과 보이는 행만 쓴다. 기록은 키트 가상 목록이고 최근 기록이 위다.
- 시작 자리: 대상 경로는 보이는 문서의 디스크 경로(없으면 "보이는 문서 없음")다. 사용 가능 여부는 `Availability`의 Ok면 "사용 가능", Err면 `description`이다. `NotConnected`·`ConnectionBusy`일 때만 "상태 표시줄의 hilbench 항목에서 연결"을 더한다.
- 입력 셋: 세 `TextInput`이다. `Confirmed` 사건에서만 확정한다. 빈 글은 None이고, 공백만인 글은 그대로 Some이다(trim 없음). "확정 값: …"으로 확정 값을 따로 보이고, 확정과 다른 편집 중이면 안내한다. "확정 지우기"는 확정만 지운다. 경로 둘은 `PathBuf::from`이고 report는 문자열이다. 대화상자는 없다.
- 요청: 시작·취소·다시 관찰·관찰 멈춤·해소는 `request`에서 서비스 메서드를 한 번 부른다. 성공은 "조작 제출됨(완료를 뜻하지 않음)", 거절은 `description`이다.
  - 그린 표시가 지금 스냅샷이 아니거나 프로젝트 세대가 바뀌었으면 보내지 않고 "표시 갱신 중"이다.
  - 해소는 패널 안 "기록 지우기 확인"·"돌아가기"의 두 단계이고, 선택이나 프로젝트가 바뀌면 확인이 풀린다.
- 기록 행: 시작·job·job status 원문·관찰·조회·마지막 조회 경과(ms, 없으면 제공 안 됨)·취소·요약·진행 원문 넷. 동작 단추 넷은 기록의 `actions` 그대로 활성/비활성과 이유다. 선택 기록에 `result_notice`가 있다.
- 머리: `integration_notice`와 `result_notice`를 늘 그린다. 대기는 `operations`의 description이고, 다음 조회는 "예약 있음/없음"이며, 마지막 오류는 `failure.description` 또는 "마지막 오류 없음"이다.
- 견본은 장면 14개(연결 안 됨, 시작 가능, 시작됨→active→terminal, busy, 시작 결과 불명, 조회 대기, 취소 수락→terminal cancelled, 취소 결과 불명, 찾지 못함, 관찰 멈춤, 해소, 보관 기록 복원 뒤 다시 관찰, 저장 안 됨, 형식 문서)다. 창 제목과 머리에 "가짜 자료"가 있고, 조회는 실제 1초이나 메모리 상대에만 간다.

### 변이 (r1 트리에서 하나씩 적용하고 `cargo test --locked -j 2 -p hbs_view_run --lib`를 돌린 뒤 되돌렸다)

변이 전마다 여유 commit이 8 GiB 이상이고 다른 cargo 빌드가 하나 이하인지 확인했다(결정 기록 37).

| # | 변이 | 결과 |
|---|---|---|
| R1 | 확정 글을 trim한다 (결정 4) | 잡힘: `empty_defaults_and_only_enter_confirmed_values_are_sent_once` |
| R2 | 처음 확정 값을 `Some("")`로 (결정 4) | 잡힘: 같은 시험 |
| R3 | ConnectionBusy에 연결 안내를 붙이지 않는다 (결정 4) | 잡힘: `every_start_rejection_keeps_model_description_and_connection_guidance` |
| R4 | 없는 진행 값을 "0"으로 (결정 5) | 잡힘: `numeric_hundred_remains_raw_while_reporting_is_still_watching`, `lost_start_retains_unknown_and_notices_without_resending` |
| R5 | 다음 조회 예약 문구를 뒤집는다 (결정 5) | 잡힘: 둘(`stop_resume_and_confirmed_forget_are_local_and_keyboard_reachable` 등) |
| R6 | 해소를 확인 없이 바로 보낸다 (결정 5) | 잡힘: 셋(`narrow_panel_tabs_reveal_actions_and_forget_confirmation_without_native_input` 등) |
| R7 | 사용 불가여도 단추를 켠다 (결정 5) | 잡힘: 넷(`every_start_rejection_…`, `restored_record_requires_connection_then_resumes_exact_job_without_connecting` 등) |
| R8 | 제출 성공 안내를 "완료"로 (정직성) | **살아남음**(13개 통과). F1 |
| R9 | 머리의 연동 미검증 안내를 그리지 않는다 (결정 6) | **살아남음**(13개 통과). F2 |
| R10 | 그린 표시가 낡았을 때 보내지 않는 검사를 지운다 | 살아남음. 관찰 1 |
| R11 | 기록을 오래된 것부터 | 살아남음. 관찰 2 |

모두 컴파일되었고 잡힌 것은 시험의 단정에서 실패했다. 소스를 되돌렸고 `git status --porcelain`이 비었다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | 바뀐 경로, 매니페스트, lock, grep(위) |
| 2 | 확인됨 | `every_start_rejection_keeps_model_description_and_connection_guidance`(열한 갈래), `empty_defaults_and_only_enter_confirmed_values_are_sent_once`, `explicit_refresh_detects_external_change_and_failure_is_visible`. R1~R3·R7 |
| 3 | 확인됨 | `lost_start_retains_unknown_and_notices_without_resending`, `cancellation_is_single_request_and_acceptance_is_not_terminal`, `numeric_hundred_remains_raw_while_reporting_is_still_watching`, `summary_wait_missing_rejected_and_unknown_use_model_text`. R4 |
| 4 | 확인됨 | `stop_resume_and_confirmed_forget_are_local_and_keyboard_reachable`, `cancellation_is_single_request_and_acceptance_is_not_terminal`, `restored_record_requires_connection_then_resumes_exact_job_without_connecting`, `obsolete_project_controls_cannot_act_on_reused_local_record_ids`. R6·R7 |
| 5 | 확인됨 | `pending_query_exposes_queued_cancel_and_unknown_without_retry`(대기·뒤 취소의 큐·응답 뒤 한 번·가짜 시각 3600초에 요청과 그리기 수 그대로). R5 |
| 6 | 확인됨(시험 공백 하나) | 머리에 두 안내를 그린다(코드). 시험은 준비한 값만 보고 머리의 그리기는 보지 않는다(F2, R9) |
| 7 | 확인됨 | `ten_thousand_records_build_only_visible_rows_and_tab_visits_inputs`(만든 행 15 미만, 그린 행 7 이하) |
| 8 | 확인됨 | 동작 시험의 Tab·Enter·Space, `narrow_panel_tabs_…`. 새 앱 바인딩 없음(코드) |
| 9 | 확인됨 | 견본의 `handwritten_payloads_match_the_shared_contract_fixture`, `every_menu_scene_uses_the_model_and_restored_scene_reads_saved_intent`(`test = true`) |
| 10 | 확인됨 | README의 10분 점검표 |
| 11 | 확인됨 | 보고서에 배치, 문구 표, 입력 규칙, 해소 방식, 기록 차례, 조립 4차와 M6-2로 넘긴 것, 시험 수와 시간, gate 시간이 있다 |

## 결함

차단·주요 없음.

F1 [경미] `crates/hbs_view_run/src/tests.rs`. 어긴 요구: `AGENTS.md` 2절 4(상태를 섞지 않는다), 22.2절("동작 반환의 `Ok(())`는 큐에 넣었다는 뜻이며 시작됨·취소됨·PASS가 아니다"), TS-1.
   실패 방식: 조작을 보낸 뒤의 안내가 "완료"라고 말해도 시험이 모두 통과한다.
   - 변이 R8: `panel.rs`의 `request`에서 성공 안내 "조작 제출됨(완료를 뜻하지 않음)"을 "완료"로 바꿨다. 그러면 시작·취소·해소를 누른 직후 화면이 끝났다고 보인다. 그래도 13개가 통과한다.
   - 지금 코드는 맞는 문구를 보인다(읽어서 확인). 그 안내 글을 단정하는 시험이 없다.

F2 [경미] 같은 파일. 어긴 요구: 수용 기준 6("연동 미검증과 MCP mock 결과 안내가 늘 보인다"), 결정 6, TS-1.
   실패 방식: 패널 머리의 연동 미검증 안내가 그려지지 않아도 시험이 통과한다.
   - 변이 R9: render에서 `run-integration` 줄을 뺐다. 그래도 13개가 통과한다.
   - 시험은 준비한 `integration_notice` 값을 본다. 머리에 그려지는지는 보지 않는다.
   - 지금 코드는 그린다(읽어서 확인).

## 이전 결함의 상태

첫 리뷰라 없음(r1은 판정 전에 rebase).

## 지시서의 문제

없음.

관찰(결함 아님)
1. 변이 R10(그린 표시가 지금 스냅샷이 아니거나 프로젝트 세대가 바뀌었을 때 보내지 않는 검사)을 지워도 `obsolete_project_controls_cannot_act_on_reused_local_record_ids`가 통과한다. 프로젝트가 바뀌면 `refresh`가 선택을 비워 동작 단추가 먼저 막히기 때문이다. 두 번째 방어선이다.
2. 기록 차례(R11)는 지시서가 개발자에게 맡겼다. 보고서와 README에 "최근 기록부터"라고 적었으나 시험이 고정하지 않는다.
3. `Action::Query`는 뷰가 보내지 않는 갈래라 `Ok(())`로 둔다. 그 갈래로 오면 "조작 제출됨"이 보이지만 지금 길에서는 닿지 않는다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 hilbench·대역 실행 파일로 하는 시작·조회·취소·요약 | 시험과 견본은 메모리 상대만 쓴다. 실행 결과는 MCP mock이고 연동 미검증이다 |
| 실제 창: 배치, 좁은 패널과 높은 DPI, 긴 경로의 말줄임과 툴팁, 한글 입력 | 시험 플랫폼만 썼다. 견본을 띄우지 않았다. README의 점검표가 사용자 확인 필요로 넘긴다 |
| 실행 파일 등록 | 이 작업의 범위가 아니다(조립 4차) |
| 성능 목표 | 재지 않았다. 1만 기록에서 만든 행 수만 봤다 |

## gate 출력

r2의 시험 병합 트리(main 7d7214a 위)에서 main의 gate 사본을 돌렸다. 로그는 review worktree의 `target\t115-r2-gate.log`다. 머리, 이 작업의 패키지 시험, 끝부분이다.

```text
[gate] START inputs
> git merge-base --is-ancestor 298fc41090bcfd9f28e0ca3d4b52f8105cd19e23 HEAD
> git merge-base --is-ancestor 7d7214abfbf7567f4ec5c3df61f9b4e0704f0c4c HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T115-run-panel\brief.md; change-base=7d7214abfbf7567f4ec5c3df61f9b4e0704f0c4c
[gate] START toolchain
...
Running unittests src\lib.rs (target\debug\deps\hbs_view_run-44672beef7464f98.exe)
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.53s
Running unittests examples\run.rs (target\debug\examples\run-e79eaf62ba59d945.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.63s
...
[gate] START dependencies
[gate] Architecture: 25 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-3\Cargo.toml --metadata-path D:\hbstudio-wt\review-3\target\gate-dependencies-d846eece4fdf43b689be44b45ae35b8b.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`, `gate exit 0 seconds 293.9`.
