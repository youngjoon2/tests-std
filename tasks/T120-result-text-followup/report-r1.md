# T120 r1 보고
- Instruction-Rev: 13
- task: T120-result-text-followup | round: 1 | status: blocked
- branch: task/T120-result-text-followup | commit: 2c98ac4ad460e2c42e6d3353f937157c50c5f5cc | gate: FAIL

## 변경 요약

중간 커밋이다. 구현과 시험 추가를 마쳤지만 컴파일·시험·변이 검증·gate를 실행하지 못했다. 다른 cargo 실행이 진행 중이어서 추가 cargo를 시작하지 않았다. AGENTS.md 5절의 cargo 동시 실행 금지와 7절의 차단 시 대기·폴링 없이 중간 커밋·보고하는 절차를 따랐다. gate: FAIL은 미통과 표시이며 gate가 실행되어 결함을 발견했다는 뜻이 아니다.

- RESULT 행 잇기 문구를 정확 / 모호: 후보 N개 / 슬롯까지: 행 N개 / 없음으로 맞췄다. SourceLine 연결도 정확으로 시작하며 다른 열·없는 열을 보존한다. 불완전 조회 안의 부분 관찰에도 같은 낱말을 쓴다.
- job 네 갈래 분류를 results.rs의 비공개 함수 하나로 모았다. RunResult::job()과 준비된 결과 문구가 함께 사용하며 실행 기록은 기존대로 RunResult::job()에서 분류를 얻는다.
- 다시 잇기 대기 게시, 끝난 요청 제거와 대기 요청 보존, job 네 갈래의 기록·결과 일치 시험을 추가했다.
- 접점 문서는 허용된 20.6절·22.7절의 행 잇기 문구만 바꿨다.

## 수용 기준별 근거

아래 시험은 작성 및 정적 검토만 했고 아직 실행하지 않았다.

| 기준 | 근거 및 현재 상태 |
|---|---|
| 1 | results_text::file_parts_problems_shapes_and_link_counts_are_ready_to_render의 네 갈래 문자열 단정을 새 낱말로 변경. 후보 2개·행 1개 단정 유지. file_text_tests::source_line_links_hash_raw_and_incomplete_lookups_are_prepared의 SourceLine·부분 관찰 문구도 변경. 실행 미확인. |
| 2 | docs/interfaces/hbs_project.md 20.6절 표와 22.7절 안내를 동일한 네 문구로 변경. diff 확인. |
| 3 | relink_waiting_publication_keeps_file_state_text_and_reasons_consistent 추가. 이전 파일에 연결 경로·한계·깨진 줄 문제가 있음을 확인하고, 다시 잇기 begin 뒤 finish 앞을 큐에서 보류한다. Reading 상태, 문구 종류·내용, 파일 문구 부재, 이유 목록과 이유 문구를 함께 단정한다. 실행 미확인. |
| 4 | explicit_result_actions_remove_finished_operations_and_keep_waiting_requests 추가. Select/Reread/Relink 각각 다음 요청의 목록 길이·식별자로 끝난 Applied/Rejected 제거를 확인하고, 추가 요청 시 기존 Waiting 보존을 단정한다. 실행 미확인. |
| 5 | results.rs::job_class로 중복 분류 제거. all_job_classes_agree_between_result_stages_and_run_control_records에서 제공 안 됨·active·terminal·이 버전이 모르는 값 각각 RecordView, RunResult::job(), 두 stages() 표면과 준비 문구를 비교한다. 실행 미확인. |
| 6 | 미충족. T4·T7 주입 및 실패 시험 확인, 복구 후 통과 확인은 아직 하지 않았다. |

## 설계 결정과 이유

- 상태 분류는 문구 모듈이 아니라 결과 모델에 둔다. 공개 타입·필드·메서드의 이름과 꼴은 변경하지 않았다.
- 대기 게시 시험은 다시 잇기 요청을 큐에 먼저 넣고 보류 작업을 뒤에 넣는다. begin의 Reading 게시를 관찰하면서 finish 반영을 막기 위한 순서다. sleep이나 실제 시계 대기는 없다.
- 요청 정리 시험은 완료 항목을 모두 버리는 동시에 대기 항목은 보존하는 계약을 확인한다. 단순히 원하는 항목이 존재하는지만 확인하지 않는다.
- 기존 단정은 행 잇기 낱말만 수정했다. 결과 단계의 다른 문구, 리뷰의 관찰 항목, 대화 모듈과 뷰는 변경하지 않았다.

## gate 출력

gate는 실행하지 않았다. 따라서 마지막 gate 요약 출력도 없다. 시험 실행 전 동시 cargo 방지 확인에서 중단된 원문:

```text
Another cargo invocation is active; no additional cargo started.
```

실행 예정이던 시험은 시작되지 않았고 target/t120-baseline-tests.log도 생성하지 않았다.

완료한 비빌드 확인:
- ops/env.ps1: Rust 1.98.1 MSVC 확인.
- 수정한 Rust 파일의 rustfmt --check --edition 2024 --config skip_children=true: 종료 코드 0.
- git diff --check: 종료 코드 0.
- 변경 경로 7개 모두 지시서 범위 안. 커밋 후 worktree 깨끗함.

재개 시 필요한 검증:
1. 추가한 시험의 컴파일·실행 확인.
2. T4: run/results.rs에서 relink_result의 Reading 뒤 prepare_text()만 제거하여 relink_waiting_publication_keeps_file_state_text_and_reasons_consistent 실패 확인 후 복구.
3. T7: run_control/results.rs에서 result_operations.retain만 제거하여 explicit_result_actions_remove_finished_operations_and_keep_waiting_requests 실패 확인 후 복구.
4. 복구된 소스로 지시서의 gate 실행, 실제 실패 시험 이름과 복구 후 통과 결과를 다음 보고에 기록.

## 접점

공개 표면 변경 없음. 기존 fixtures/run_control.rs와 fixtures/results.rs를 그대로 재사용했다. 문구 계약의 낱말만 수정했다.

## 지시서와 다른 점, 남은 것

구현은 중간 커밋으로 보관했다. 빌드·시험·T4/T7 변이·최종 gate 검증이 남았다. 지시서의 수용 기준을 모두 충족했다고 보고하지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 매니페스트·Cargo.lock 변경과 외부 코드 도입 없음.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 연동 미검증 표시와 근거를 유지한다.

## 매니저에게 요청

다른 cargo 실행이 끝난 뒤 남은 검증을 수행할 수 있도록 재개 지시를 요청한다. 이미 보고한 중간 커밋은 다시 쓰지 않고 필요한 수정은 후속 커밋으로 남긴다.

## 사용자 지시

> [dev-a] T120 r1: D:\hbstudio-wt\coord\tasks\T120-result-text-followup\brief.md를 읽고 수행
