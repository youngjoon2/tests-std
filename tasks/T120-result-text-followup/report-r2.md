# T120 r2 보고
- Instruction-Rev: 13
- task: T120-result-text-followup | round: 2 | status: done
- branch: task/T120-result-text-followup | commit: 2c98ac4ad460e2c42e6d3353f937157c50c5f5cc | gate: PASS

## 변경 요약

r1 중간 커밋의 남은 검증을 모두 마쳤다. 기본 시험 20개가 통과했고, T4·T7을 하나씩 주입하면 해당 회귀 시험이 단정에서 실패했다. 두 변이를 원본 바이트로 복구한 뒤 전체 gate도 통과했다. 추가 소스 수정이 필요하지 않아 r1 커밋을 그대로 보고한다. 커밋을 다시 쓰거나 빈 후속 커밋을 만들지 않았다.

최종 구현:
- RESULT 행 잇기 문구: 정확 / 모호: 후보 N개 / 슬롯까지: 행 N개 / 없음. SourceLine 연결도 정확으로 시작하며 다른 열·없는 열을 보존한다. 불완전 조회의 부분 관찰도 동일한 낱말을 쓴다.
- job 상태의 네 갈래 분류를 results.rs의 비공개 함수 하나로 통합했다. 결과 문구와 RunResult::job()이 이를 사용하고, 실행 기록은 기존처럼 RunResult::job()에서 분류를 얻는다.
- 다시 잇기 대기 게시의 상태·문구·이유 일치, 끝난 요청 제거와 대기 요청 보존, job 네 갈래의 결과·기록 일치를 시험한다.
- 접점 문서 20.6절·22.7절의 행 잇기 문구를 맞췄다. 공개 표면의 타입·필드·메서드는 변경하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | results_text의 file_parts_problems_shapes_and_link_counts_are_ready_to_render: 네 갈래 문구를 정확히 단정하며 후보 2개·슬롯 행 1개 정보를 유지. file_text_tests의 source_line_links_hash_raw_and_incomplete_lookups_are_prepared: SourceLine의 정확 표시·다른 열·없는 열·불완전 부분 관찰 단정. 모두 최종 gate 통과. |
| 2 | docs/interfaces/hbs_project.md 20.6절 표·22.7절 안내를 같은 네 문구로 변경. diff로 문서의 다른 절이 바뀌지 않았음을 확인. |
| 3 | relink_waiting_publication_keeps_file_state_text_and_reasons_consistent: 이전 파일의 연결 경로·한계·깨진 줄 문제가 있음을 확인하고, 다시 잇기의 Reading 게시에서 상태·준비 문구·파일 문구 부재·이유 목록·이유 문구가 일치함을 단정. T4를 잡고 복구 후 gate 통과. |
| 4 | explicit_result_actions_remove_finished_operations_and_keep_waiting_requests: Select/Reread/Relink 각각 다음 동작의 목록 길이·요청 식별자로 끝난 Applied/Rejected의 제거를 확인하고, 추가 동작 시 기존 Waiting 보존도 단정. T7을 잡고 복구 후 gate 통과. |
| 5 | results.rs::job_class 한 곳에서 분류. all_job_classes_agree_between_result_stages_and_run_control_records: 제공 안 됨·active·terminal·이 버전이 모르는 값의 네 경우에 실행 기록, RunResult::job(), 원래 stages(), 준비 문구 stages()의 분류·문구 일치 확인. 최종 gate 통과. |
| 6 | 아래 변이 기록과 최종 gate 출력. T4·T7 모두 시험 단정 실패를 확인하고 원본 복구 후 통과. |

### 변이 검증

각 변이만 따로 적용하고 다음 명령으로 해당 시험 하나를 실행했다. 두 실행 모두 컴파일을 마친 뒤 종료 코드 101로 실패했다. finally에서 해당 소스를 시작 전 원본 바이트로 복구했으며, 최종 gate 직전에 git diff --exit-code가 0이었다.

```text
cargo test --locked -j 2 -p hbs_project --test run_control_results relink_waiting_publication_keeps_file_state_text_and_reasons_consistent -- --exact
cargo test --locked -j 2 -p hbs_project --test run_control_results explicit_result_actions_remove_finished_operations_and_keep_waiting_requests -- --exact
```

| 변이 | 실제 실패 시험과 단정 | 복구 후 |
|---|---|---|
| T4: run/results.rs의 relink_result에서 Reading 뒤 prepare_text()만 제거 | relink_waiting_publication_keeps_file_state_text_and_reasons_consistent, tests/run_control_results.rs:120. 준비 문구 종류가 Read이고 기대값은 Reading | 최종 gate에서 통과 |
| T7: run_control/results.rs의 result_operations.retain만 제거 | explicit_result_actions_remove_finished_operations_and_keep_waiting_requests, tests/run_control_results.rs:215. 다음 동작의 요청 목록 길이가 2이고 기대값은 1 | 최종 gate에서 통과 |

T4 실패 출력 발췌:
```text
test relink_waiting_publication_keeps_file_state_text_and_reasons_consistent ... FAILED
assertion `left == right` failed
  left: Read
 right: Reading
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 12 filtered out; finished in 0.04s
```

T7 실패 출력 발췌:
```text
test explicit_result_actions_remove_finished_operations_and_keep_waiting_requests ... FAILED
assertion `left == right` failed
  left: 2
 right: 1
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 12 filtered out; finished in 0.04s
```

## 설계 결정과 이유

- 상태 분류는 결과 모델의 사실 판단이므로 문구 모듈에서 결과 모델로 옮겨 중복을 제거했다. 실행 기록과 결과 단계가 동일한 규칙을 사용한다.
- 다시 잇기 시험은 요청을 큐에 먼저 넣고 보류 작업을 뒤에 둔다. begin의 Reading 게시를 관찰하면서 finish 반영만 막는다. 파일 상태뿐 아니라 문구 종류·내용과 이유 목록까지 함께 확인한다.
- 요청 정리 시험은 끝난 항목의 부재와 대기 항목의 보존을 모두 확인한다. 목록에 원하는 항목이 있다는 단정만으로 통과하지 않는다.
- 기존 단정은 행 잇기 낱말만 바꿨다. 후보·행 수, 원문·다른 문구의 단정을 약하게 하지 않았다. 리뷰의 관찰 항목과 범위 밖 모듈은 변경하지 않았다.

## gate 출력

검증 명령:
```text
cargo test --locked -j 2 -p hbs_project --test run_control_results --test results_text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T120-result-text-followup\brief.md
```

첫 명령은 results_text 7개와 run_control_results 13개가 모두 통과했다. 변이 복구 뒤 최종 gate는 종료 코드 0, 508.2322484초였다. 148개 시험 결과 묶음에서 1,554개 통과·실패 0·무시 0이다. hbs_project 단위 시험 269개, results_text 7개, run_control_results 13개가 통과했다.

복구 후 최종 gate의 관련 시험 출력 발췌:
```text
test results::file_text::tests::source_line_links_hash_raw_and_incomplete_lookups_are_prepared ... ok
test relink_waiting_publication_keeps_file_state_text_and_reasons_consistent ... ok
test explicit_result_actions_remove_finished_operations_and_keep_waiting_requests ... ok
test all_job_classes_agree_between_result_stages_and_run_control_records ... ok
```

최종 gate 마지막 요약부 원문:
```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 25 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-3a436ccb554a4dabbaf76401076befc1.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

로그는 자기 worktree의 target/t120-r2-baseline.log, target/t120-r2-t4.log, target/t120-r2-t7.log, target/t120-r2-gate.log에 있다. git diff --check와 최종 git status --porcelain도 비어 있다.

## 접점

공개 표면 변경 없음. 행 잇기 문구 계약만 승인 범위에서 수정했다. 기존 fixtures/results.rs와 fixtures/run_control.rs를 그대로 재사용하며 fixture 변경은 없다. 다른 트랙에 필요한 코드 변경 요청은 없다.

## 지시서와 다른 점, 남은 것

없음. fix-r2.md에 따라 자기 worktree의 cargo만 하나씩 -j 2로 실행했다. 다른 worktree의 cargo를 기다리거나 종료하지 않았다. r1의 동시 실행 규칙 해석을 바로잡았으며 남은 검증을 완료했다. 추가 소스 결함이 드러나지 않아 후속 커밋은 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 매니페스트·Cargo.lock 변경과 외부 코드 도입 없음. gate의 의존 방향·라이선스·출처 검사 통과.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 연동 미검증 표시와 근거를 유지한다. 실제 hilbench·장비 연동 확인을 새로 주장하지 않는다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T120 r1: D:\hbstudio-wt\coord\tasks\T120-result-text-followup\brief.md를 읽고 수행

> [dev-a] T120 r2: D:\hbstudio-wt\coord\tasks\T120-result-text-followup\fix-r2.md를 읽고 수행
