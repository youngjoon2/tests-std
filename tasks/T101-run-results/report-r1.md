# T101 r1 보고
- Instruction-Rev: 13
- task: T101-run-results | round: 1 | status: done
- branch: task/T101-run-results | commit: 6eb6db88f46ec0ebe801d551739835d0dae8a117 | gate: PASS

## 변경 요약

- `results`에 실행별 job → SUMMARY → RESULT → TIMING → 증거의 고정 5단계와 앞 단계 사실을 더했다. 기존 원문과 부재를 그대로 제공하며 종합 판정을 만들지 않는다.
- `RunSnapshot.results` 및 `RunService::result`가 준비된 결과를 제공한다. 기존 실행 관찰 통지로 job·요약·취소 변경을 반영한다.
- 사용자 선택 RESULT의 읽기·다시 읽기·다시 잇기를 추가했다. 기존 observe_file과 T098만 사용하며 경로 추론, 폴더 탐색, P4 capabilities 추정은 없다.
- 선택은 실행별 메모리 전용이다. 세대 토큰과 모델 소유자를 확인해 오래된 완료·다른 모델·forget 뒤 완료가 현재 선택을 덮거나 되살리지 못한다.
- 소비자 주입 자리, 손작성 fixture, 창 없는 시험 12개, 접점 20절을 추가했다.

## 수용 기준별 근거

1. 변경 10개 경로는 모두 `crates/hbs_project/**` 또는 `docs/interfaces/hbs_project.md`다. Cargo.toml/lock, hbs_doc/hbs_hilbench, 기존 T098/T099 시험 내용은 변경하지 않았다. 기존 실행 시험에는 새 시험 모듈 선언 한 줄만 더했다. gate의 paths·dependencies·전체 시험으로 확인했다.
2. `ordered_stages_keep_independent_original_facts`, `later_stages_include_nonterminal_and_every_summary_absence`: 고정 순서, active/unknown/terminal/부재, 요약 전·요청 중·이전 시도·사용 불가·NotFound·Envelope·Failed, 뒤 단계의 앞 사실, 원문 종료 코드, 숫자 없는 TIMING, MCP mock 표식을 확인한다.
3. `ordered_stages_keep_independent_original_facts`, `missing_values_and_error_tokens_are_never_defaults`: cancelled·취소 요청 수락, 실행 TC 0, run.passed 참/거짓/부재, command_results 분리, RESULT Fail/FAKE_REASON/Executed=No와 큰 종료 코드·error 원문을 확인한다. 준비 실패 키 추출이나 PASS/FAIL/미실행 종합 갈래는 없다.
4. `limitations_keep_sources_original_errors_and_all_unavailable_content`, `injected_header_utf8_reading_and_file_errors_keep_distinct_reasons`: 모든 SummaryLimitation·UnavailableContent, RESULT limitations·형태 오류·줄 문제, 획득 불가·연결 미검증·실행 파일 미보관·Lookup 경로의 출처를 확인한다. 모든 결과에 고정 획득 불가 이유가 남는다.
5. `selected_file_keeps_exact_observation_until_explicit_reread`, `real_file_errors_preserve_missing_directory_size_and_absolute_path_policy`, `stale_wrong_owner_and_forgotten_completions_never_restore_selection`, `reloading_run_storage_never_restores_selected_results`: BOM/CRLF/비 UTF-8·DiskSnapshot 보존, 바이트 Arc 공유, Missing/폴더/TooLarge/상대 경로 거절, 선택 교체·명시적 다시 읽기·디스크 없는 다시 잇기, forget·재시작 수명을 검증한다. 실제 읽기는 `run/results.rs::read_selected`의 observe_file 한 곳뿐이다.
6. `links_keep_ambiguity_current_ids_and_explicit_relink_boundary`: 반복 Fake 두 행은 모호와 물리 줄 4·5 후보, SameBytes의 현재 행 ID, DifferentBytes, availability=None과 Lookup(CapabilitiesNotProvided), 경로 한계를 검증한다. 요약 갱신은 선택과 링크 Arc를 재사용한다.
7. `tests/results_consumer.rs` 6개 시험은 실제 파일·프로세스·제품 조립 없이 공개 prepare_result에 손작성 기록과 바이트를 주입한다. `foreground_service_publishes_selection_record_updates_and_forget`는 엔터티 관찰·Task receipt 해제 뒤 완료·요약 갱신·forget 게시를 검증한다. `runs_keep_separate_files_and_completion_uses_latest_job_facts`는 여러 실행의 선택 독립성과 읽는 중 바뀐 job·요약이 완료 시 보존되는지를 검증한다.
8. 접점 문서 20절에 단계·사실·이유·호출 순서·원문·비용·수명·주입·fixture·가정 금지를 썼다. 기존 9절에는 20절을 가리키는 문장만 추가했다.
9. 추가 시험은 12개(단위 6개, 공개 소비자 6개)이며 모두 통과했다. hbs_project 단위 전체 255개는 13.27초, results_consumer 6개는 0.04초다. 전체 워크스페이스는 1,222 passed / 0 failed / 0 ignored이며, 126개 시험 배치의 출력상 실행 시간 합은 411.55초다(새 시험 12개만의 분리 측정은 아님). 최종 gate 전체 벽시계 시간은 537.43초이고 Clippy 5.36초, 시험 빌드는 26.34초였다. gate 시간은 빌드·시험·의존성 검사 등을 포함하며 동시 PC 부하는 통제하지 않았다.

## 설계 결정과 이유

- 선택을 RunRecord/codec에 넣지 않고 RunModel의 별도 메모리 표에 둔다. 실행 기록 저장 형식을 유지하고 파일 선택의 영구 보관을 막는다. RunResult는 최신 실행 기록과 선택의 Arc를 함께 가진다.
- begin → 독립 백그라운드 complete → finish의 소유 작업으로 나눴다. 파일 읽기와 T098 계산 중 실행 모델의 가변 borrow를 유지하지 않아 job·요약 조작이 가능하다. finish는 모델 정체성과 선택 세대를 확인한다.
- 단계와 이유를 변경 시 백그라운드에서 준비한다. render용 stages는 고정 배열과 빌림만 사용한다. 스냅샷 교체와 서비스 해제 때 큰 과거 결과는 백그라운드에서 놓는다.
- 요약의 모든 사실은 기존 SummaryFacts를 사용한다. files 키는 불투명하므로 TRACE/BLF 등의 이름으로 매핑하지 않는다. 준비 실패 키도 추정하지 않는다.
- 선택 파일의 유효한 바이트는 파일 관찰과 동일한 Arc를 보유한다. T098이 보관한 원문·근거·모호·후보는 그대로다. 형태 오류는 읽기 실패와 분리한다.
- 새 job/요약 게시 때 재연결하지 않는다. 최신 사실은 RunResult.run이며 ResultLinks.run은 마지막 연결 당시 기록이다. 명시적 읽기/다시 잇기 때만 current 문서를 비교한다.
- RESULT 내용의 도구 획득 불가와 사용자 파일 선택을 별도 출처로 유지한다. 실제 실행 파일의 동일성을 확인할 수 없으므로 availability=None만 사용한다.

## gate 출력

검증 명령은 지시서의 gate 하나다. 새 PowerShell마다 ops/env.ps1을 실행하여 Rust 1.98.1 MSVC를 확인했다. cargo 동시 실행을 시작하지 않았으며 gate의 -j 2를 그대로 사용했다.

```text
test result: ok. 255 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.27s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-be8d525dc8644c8cbd064b9ecdfbec61.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

중간 실패와 수정: 1차 gate 40.08초는 fixture 중복 모듈 포함과 미사용 import를 거절했다. 중복 포함을 없애고 독립 손작성 fixture로 정리했다. 2차 171.95초는 빌드 중 공개 타입과 소비자 시험을 보완하면서 이미 컴파일된 라이브러리와 새 시험 소스가 어긋나 ResultShapeProblem 해석에 실패했다. 공개 표면과 시험을 맞춘 뒤 gate를 처음부터 재실행했다. 3차 318.04초는 새 시험의 저장 재개용 fixture에 시작 응답 원문이 빠진 2건과 서비스 해제 전 파일 잠금 정리 1건을 발견했다. 가짜 시작·조회 응답 증거를 채우고 엔터티 해제 및 백그라운드 회수 완료를 확인하도록 수정했다. 기존 제품 계약을 약화하지 않았다. 최종 4차 gate는 537.43초에 통과했다. 아래는 각 실패 부분의 실제 출력이다.

```text
error: file is loaded as a module multiple times: `crates\hbs_project\src\rowlink\..\..\fixtures\rowlink.rs`
  |
  = help: replace all but one `mod` item with `use` items
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#duplicate_mod
  = note: `-D clippy::duplicate-mod` implied by `-D warnings`
  = help: to override `-D warnings` add `#[allow(clippy::duplicate_mod)]`

error: unused import: `AppContext`
 --> crates\hbs_project\src\run\tests\results_tests.rs:3:12
  |
3 | use gpui::{AppContext, TestAppContext};
  |            ^^^^^^^^^^
  |
  = note: `-D unused-imports` implied by `-D warnings`
  = help: to override `-D warnings` add `#[allow(unused_imports)]`

    Checking hbs_view_explorer v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_view_explorer)
    Checking hbs_view_source v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_view_source)
error: could not compile `hbs_project` (lib test) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

```text
error[E0433]: cannot find type `ResultShapeProblem` in this scope
   --> crates\hbs_project\tests\results_consumer.rs:294:76
    |
294 |                 assert!(matches!(links(&result).file.shape_errors[0].kind, ResultShapeProblem::InvalidUtf8 { vali
d_up_to: 3, .. }));
    |                                                                            ^^^^^^^^^^^^^^^^^^ use of undeclared t
ype `ResultShapeProblem`
    |
help: an enum with a similar name exists
    |
294 -                 assert!(matches!(links(&result).file.shape_errors[0].kind, ResultShapeProblem::InvalidUtf8 { vali
d_up_to: 3, .. }));
294 +                 assert!(matches!(links(&result).file.shape_errors[0].kind, ResultLineProblem::InvalidUtf8 { valid
_up_to: 3, .. }));
    |

For more information about this error, try `rustc --explain E0433`.
error: could not compile `hbs_project` (test "results_consumer") due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [tests]: cargo failed (exit 101)
```

```text
failures:

---- run::tests::results_tests::runs_keep_separate_files_and_completion_uses_latest_job_facts stdout ----

thread 'run::tests::results_tests::runs_keep_separate_files_and_completion_uses_latest_job_facts' (75184) panicked at crates\hbs_project\src\run\tests\results_tests.rs:242:30:
called `Result::unwrap()` on an `Err` value: Storage(StoreError { path: None, reason: "job checkpoint has no start response", raw: None })

---- run::tests::results_tests::reloading_run_storage_never_restores_selected_results stdout ----

thread 'run::tests::results_tests::reloading_run_storage_never_restores_selected_results' (58052) panicked at crates\hbs_project\src\run\tests\results_tests.rs:185:27:
called `Result::unwrap()` on an `Err` value: Storage(StoreError { path: None, reason: "job checkpoint has no start response", raw: None })

---- run::tests::results_tests::foreground_service_publishes_selection_record_updates_and_forget stdout ----

thread 'run::tests::results_tests::foreground_service_publishes_selection_record_updates_and_forget' (23192) panicked at crates\hbs_project\src\run\tests.rs:505:17:
run fixture cleanup: 다른 프로세스가 파일을 사용 중이기 때문에 프로세스가 액세스 할 수 없습니다. (os error 32)


failures:
    run::tests::results_tests::foreground_service_publishes_selection_record_updates_and_forget
    run::tests::results_tests::reloading_run_storage_never_restores_selected_results
    run::tests::results_tests::runs_keep_separate_files_and_completion_uses_latest_job_facts

test result: FAILED. 252 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.44s

error: test failed, to rerun pass `-p hbs_project --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

## 접점

- 제안: 접점 2 문서 20절과 `hbs_project::results`, RunSnapshot.results/result, RunService의 select_result/reread_result/relink_result/result, RunModel의 PendingResult/ResultReply 경로.
- 상대 UI 트랙 fixture: `crates/hbs_project/fixtures/results.rs`. 사용 예는 `tests/results_consumer.rs`다. fixture에서 필요한 타입은 모델 경계에서 공개한다.
- 기존 RunRecord 필드·저장 codec, T098 link_results, T099 검사 표면은 변경하지 않았다.
- 요청 Task의 Ok는 백그라운드 모델 반영 완료다. 화면은 기존 엔터티 관찰 통지로 게시된 스냅샷을 읽는다. 파일 실패 여부는 SelectedResult.state를 읽는다.

## 지시서와 다른 점, 남은 것

- 범위 변경 없음. 파일 대화상자·화면·제품 조립·선택 영구 보관·P4 실행 파일 기록·TIMING/증거 내용 획득은 범위 밖 그대로다.
- 실제 hilbench·장비·네트워크·AI 에이전트·화면 읽기·입력 합성을 사용하지 않았다. 이 모델 작업에 육안 확인은 요구되지 않는다.
- 소비자가 보관한 과거 Arc 스냅샷은 그 소비자가 놓을 때 해제된다. forget은 현재 모델과 새 게시 목록에서 선택을 제거한다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 의존성·Cargo.toml·Cargo.lock 변경 없음. 기존 gpui/futures와 프로젝트 모듈만 사용한다.
- 외부 코드를 가져오지 않았다. fixture는 명백한 가짜 입력으로 손작성했고 기존 프로젝트의 시험·행 연결 API 사용 방식을 참고했다.

## "연동 미검증"으로 둔 가정

- HC-216의 획득 도구 부재, HC-220 종료 코드·job 형태, HC-223·224 SUMMARY, HC-175·225 RESULT 읽기 계약은 그대로 미검증이다.
- 파일과 실행의 연결은 사용자 주장이다(HC-122·177). 줄 연결은 Lookup이며 동일 실행 바이트를 hilbench가 읽었다는 증거가 아니다.
- 추가 hilbench 동작 가정 없음. 메모리 수명·파일 선택·요청 세대·주입 구조는 Studio 결정이다.

## 매니저에게 요청

- 차단 또는 새 의존성 요청 없음.
- 후속 문서 정리 제안: assumed-contract.md의 HC-216/225에는 아직 RESULT가 fixture로만 시험되거나 받는 길이 없다는 문구가 있다. 도구 획득은 여전히 없지만 T101은 사용자 선택 파일 경로를 추가하므로, 병합 시 해당 Studio 소비 경로 설명을 갱신할 수 있다. 이번 허용 경로 밖이라 수정하지 않았다.

## 사용자 지시

> [dev-a] T101 r1: D:\hbstudio-wt\coord\tasks\T101-run-results\brief.md를 읽고 수행
