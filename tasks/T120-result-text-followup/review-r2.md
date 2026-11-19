# T120 r2 리뷰 (첫 리뷰)
- task: T120-result-text-followup | round: 2 | reviewed_commit: 2c98ac4ad460e2c42e6d3353f937157c50c5f5cc
- main_at_review: b39fb308872f65cc5b106450ff63cba813e441ac | merge_tree: ac42af24ad6c78e36988104a8e6aa054c687f365
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-1. 리뷰 깊이: 가벼운(`brief.md`, `fix-r2.md`). 지시서는 매니저가 직접 썼다.

r1은 시험 전에 멈춘 중간 보고(`status: blocked`)라 리뷰하지 않았다. r2는 새 커밋 없이 r1의 중간 커밋 2c98ac4를 그대로 보고했다. 보고된 커밋의 부모는 지시서의 기준 4cc279b다.

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review worktree 깨끗함. 여유 commit 45.2 GiB. 시작 때 다른 cargo 빌드 없음 |
| 1~2 | main = b39fb308872f65cc5b106450ff63cba813e441ac(T118 병합). 매니저가 요청 때 트리 깨끗함, 최종 gate PASS를 확인했다 |
| 3 | `git merge --no-ff --no-edit 2c98ac4` 충돌 없음(접점 문서는 자동 병합) |
| 4 | merge_tree ac42af24ad6c78e36988104a8e6aa054c687f365 |
| 5 | main의 gate 사본, `-ChangeBase b39fb30…`. `hbstudio env OK`, 통과(368초). 시험 결과 묶음 148개, 통과 1,585, 실패 0, 무시 0. PowerShell 도구에서 직접 돌렸다 |
| 6 | `git diff b39fb30...2c98ac4`를 처음부터 끝까지 읽었다. 바뀐 경로 7개는 모두 수정 가능 경로 안이다 |
| 7 | 고친 결함마다 변이 하나(문구는 둘), 모두 다섯(아래). 변이를 시작할 때 다른 빌드 둘(review-3, dev-b)이 돌고 있어, 하나 이하가 될 때까지 기다렸다 |

- 바뀐 경로
  - 소스: `crates/hbs_project/src/results.rs`, `results/file_text.rs`, `results/file_text_tests.rs`, `results/text.rs`
  - 시험: `tests/results_text.rs`, `tests/run_control_results.rs`
  - 문서: `docs/interfaces/hbs_project.md`
  - 매니페스트·lock·fixture는 바뀌지 않았다.
- 보호 경로: 접점 문서는 20.6절 표의 "행 잇기" 줄과 22.7절 끝 문단의 한 문장만 바뀌었다. 지시서가 허용한 줄이다.
- 공개 표면: 바뀌지 않았다. 지운 `text.rs`의 `job_class`는 `pub(crate)`였고, 새 `results.rs`의 `job_class`는 비공개 `fn`이다. 타입·필드·메서드의 이름과 꼴은 그대로다.
- 대화 모듈(T118)은 건드리지 않았다.

### 읽은 것

- **행 잇기 문구**(`file_text.rs`)
  - `lookup_text`: 정확 / 모호: 후보 N개 / 슬롯까지: 행 N개 / 없음
  - `row_link_text`의 SourceLine: "정확: SourceLine · 다른 열: … · 없는 열: …"
  - 불완전한 조회의 부분 관찰도 같은 `lookup_text`를 쓴다("부분 관찰 정확").
  - 남은 "찾지 못함"은 job·요약의 not_found 문구뿐이고 행 잇기가 아니다(grep).
- **job 상태 네 갈래**: 규칙이 `results.rs`의 `job_class` 하나다. `RunResult::job()`과 `RunResultText::prepare`(`text.rs`)가 그것을 부른다. 실행 조작 기록(`run_control.rs`의 `record_view`)은 `result.job().class`를 읽으므로 같은 규칙에서 나온다. 다른 곳의 `is_terminal()`·`is_active()`는 네 갈래를 가르는 규칙이 아니다(terminal 관측·요약 조건 등).
- **새 시험**(`run_control_results.rs`)
  - `relink_waiting_publication_keeps_file_state_text_and_reasons_consistent`: 읽은 뒤 다시 잇기를 큐에 넣고 큐를 잡아, 대기 중 게시를 본다.
    - 파일 상태 Reading, 바이트 그대로, `selected.text`와 `text.result`가 같은 Arc
    - kind Reading, "RESULT 읽는 중", `file` 없음
    - 파일 유래 이유 셋(연관·실행 파일 미기록·읽는 중)과 그 문구
    - operations의 Relink Waiting 하나
    - 놓은 뒤 Read로 돌아오고 Reading 이유가 사라짐
  - `explicit_result_actions_remove_finished_operations_and_keep_waiting_requests`: 고르기·다시 읽기·다시 잇기마다 다음 동작에서 끝난 항목이 없어지고(길이 1, 요청 식별자가 새 것), 둘째 요청 때 대기 항목이 남는지(길이 2, 순서와 식별자) 본다.
  - `all_job_classes_agree_between_result_stages_and_run_control_records`: 네 갈래(시작 거절로 status 없음, running, cancelled, 모르는 status)에서 아래 넷이 같은 갈래·문구다.
    - 기록의 `job_class`·`job_text`
    - `RunResult::job().class`
    - 원래 `stages()`의 Job
    - 준비 문구의 `class`·`class_text`·`status`·`stages()`
- **기존 단정**: 행 잇기 낱말만 바뀌었다(`results_text.rs` 3줄, `run_control_results.rs` 1줄, `file_text_tests.rs` 3줄). 후보 수·행 수와 다른 단정은 그대로다.

### 변이 (병합 트리에서 하나씩 적용하고 `cargo test --locked -j 2 -p hbs_project --lib --test results_text --test run_control_results`를 돌린 뒤 되돌렸다)

| # | 변이(고친 결함) | 결과 |
|---|---|---|
| W1 | `lookup_text`의 정확을 옛 "이은 행"으로(지시서의 문제 1, 기준 1) | 잡힘: `results::file_text::tests::source_line_links_hash_raw_and_incomplete_lookups_are_prepared`(부분 관찰 문구) |
| W2 | SourceLine 문구를 옛 "SourceLine으로 이은 행 …"으로(기준 1) | 잡힘: 같은 시험 |
| T4 | `relink_result`에서 Reading 뒤의 `prepare_text()`를 뺀다(F1, 기준 3) | 잡힘: `relink_waiting_publication_keeps_file_state_text_and_reasons_consistent` |
| T7 | 새 요청 때 끝난 항목을 거르는 `retain`을 모두 남기게 바꾼다(F2, 기준 4) | 잡힘: `explicit_result_actions_remove_finished_operations_and_keep_waiting_requests`와 `relink_waiting_…`(operations 길이) |
| F3 | `RunResult::job()`만 status가 있으면 늘 Active로 가른다(준비 문구는 `job_class` 그대로)(F3, 기준 5) | 잡힘: `all_job_classes_agree_between_result_stages_and_run_control_records` |

모두 컴파일되었고 시험의 단정에서 실패했다. W1·W2는 단위 시험 실행 파일에서 먼저 실패해서 cargo가 뒤의 두 시험 실행 파일을 돌리지 않았다. 그 둘도 같은 낱말을 단정한다(`results_text.rs`의 RESULT 5·6·7번 줄 단정, `run_control_results.rs`의 고르기 시험. 읽어서 확인). 각 변이 뒤 파일을 되돌렸다. 끝난 뒤 `git status --porcelain`이 비었고 트리 해시가 ac42af2 그대로다.

개발자가 보고한 T4·T7의 실패 시험(각 시험 이름과 줄)은 위 결과와 맞는다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | `file_parts_problems_shapes_and_link_counts_are_ready_to_render`(정확, 모호: 후보 2개, 슬롯까지: 행 1개, 없음), `source_line_links_…`(SourceLine의 정확, 다른 열·없는 열, 불완전의 부분 관찰). W1·W2 |
| 2 | 확인됨 | 20.6절 표의 행 잇기 줄과 22.7절 문장이 1과 같다. 문서의 다른 절은 바뀌지 않았다 |
| 3 | 확인됨 | `relink_waiting_…`이 대기 중 게시의 파일 상태·문구 종류·이유 목록을 함께 본다. T4 |
| 4 | 확인됨 | `explicit_result_actions_…`. T7 |
| 5 | 확인됨 | 규칙이 `results.rs::job_class` 한 곳이다. 네 갈래 시험. F3 |
| 6 | 확인됨 | 보고서에 T4·T7의 실패 시험 이름·줄·단정과 되돌린 뒤 gate 통과가 있다 |

## 결함

없음.

## 이전 결함의 상태

T116 리뷰(`tasks\T116-result-text\review-r1.md`)가 남긴 것:

| 항목 | 상태 | 근거 |
|---|---|---|
| 지시서의 문제 1(행 잇기 낱말이 ux.md 2절과 다름) | 해결 | 기준 1·2, W1·W2 |
| F1(다시 잇기 대기 게시의 문구 불일치를 시험이 못 잡음) | 해결 | T4가 잡힘 |
| F2(끝난 RESULT 요청 항목을 치우는지 시험이 못 잡음) | 해결 | T7이 잡힘 |
| F3(job 상태 네 갈래 규칙의 중복) | 해결 | 한 곳으로 모였고, 어긋나게 하는 변이를 시험이 잡음 |

## 지시서의 문제

없음.

관찰(결함 아님)
1. 모호의 문구는 "모호: 후보 N개"다. ux.md 2절의 "모호(후보 목록)"와 낱말로 시작하는 것은 같고, 목록 대신 수를 싣는다. 지시서 목표("모호와 후보 수")대로다. 후보 목록 자체는 화면이 공유 색인에서 그린다(T119).
2. T119는 행 잇기 네 결과의 이름을 순수 계층 enum에서 직접 붙이고, 이 준비 문구는 쓰지 않는다(T119 지시서 머리의 매니저 줄). 이제 두 출처의 낱말이 같다.

## 확인하지 못한 것과 이유

- 실제 화면에서 이 문구가 보이는 모습: 이 작업은 모델 문구뿐이다. 화면은 T119의 일이다.
- 실제 hilbench가 필요한 모든 것: RESULT의 실제 형식, 행 잇기의 실제 대응. 메모리 상대와 가짜 RESULT로만 확인했고 연동 미검증이다.
- 측정하지 않은 성능 목표: 이 작업은 성능을 바꾸지 않는다.

## gate 출력

main b39fb30의 gate 사본으로 시험 병합 트리(ac42af2)를 검사했다. 맥락: PowerShell 도구에서 직접.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] Brief=D:\hbstudio-wt\coord\tasks\T120-result-text-followup\brief.md; change-base=b39fb308872f65cc5b106450ff63cba813e441ac
     Running unittests src\lib.rs (hbs_project)
test results::file_text::tests::source_line_links_hash_raw_and_incomplete_lookups_are_prepared ... ok
test result: ok. 269 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.53s
     Running tests\results_consumer.rs
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\results_text.rs
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
     Running tests\run_control_consumer.rs
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.67s
     Running tests\run_control_results.rs
test relink_waiting_publication_keeps_file_state_text_and_reasons_consistent ... ok
test explicit_result_actions_remove_finished_operations_and_keep_waiting_requests ... ok
test all_job_classes_agree_between_result_stages_and_run_control_records ... ok
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
[gate] Architecture: 25 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
gate_exit=0 seconds=368.2033828
```

시험 결과 묶음 148개, 통과 1,585, 실패 0, 무시 0. `Running` 줄의 실행 파일 경로는 줄였고, 시험 줄은 관련된 것만 옮겼다.
