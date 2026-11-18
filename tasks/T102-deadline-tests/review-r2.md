# T102 r2 리뷰
- task: T102-deadline-tests | round: 2 | reviewed_commit: 64be69fd4196e88d9c66acea4b668d82ba65a423
- main_at_review: c99e3d56d5db274b2c2f9d9492c7a4a30787f65d | merge_tree: dfefa55ab22df7fa3a5f64408b6e537198f11f69 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 가벼운(fix-r2). 보고를 보고 스스로 시작했다(16:57, START 보냄).

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 16:57:36에 여유 commit 11.7 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드는 1개였다(규칙의 한도 안).
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 c99e3d5다(T100·T103 병합 뒤). 이 작업과 경로가 겹치지 않는다.
   - `merge --no-ff --no-edit 64be69f`. 충돌은 없다. 시험 병합 커밋은 `5c2223d`, 트리는 `dfefa55a`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase c99e3d5`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 21개
     - Paths 9개 승인
     - 통과한 시험 1296개
     - 16:57:37~17:04:09, 최소 여유 commit 8.5 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **r2의 diff**(`git diff 94423ca 64be69f`): 5개 파일(+151/−36)
   - `hbs_hilbench_double`: `tests\support\{job_object,bounded}.rs`, `tests\supervisor.rs`, README
   - `hbs_rpc`: `tests\support\bounded.rs`
   - 모두 수정 가능 경로 안이다. 제품 코드는 바뀌지 않았다.

## r1 결함의 처리

**F1 [주요] 대역 감독의 Job 회수 기다림(10초)이 공유 CPU 부하에서 넘쳐, 멈추지 않은 시험이 실패한다** → **고쳐짐.**

- 대역의 회수 상한을 따로 `REAP_LIMIT` 60초로 두었다. 고정 전체 상한도 180초에서 360초로 늘렸다. 둘 다 진행이나 출력으로 연장하지 않는다.
- 근거가 이제 잰 값이다(보고 r2). 부하는 CPU 14·15에 묶인 빈 고리 둘이다.
  - 대역 회수: 최대 0.32초. 살아 있는 자손을 끝낸 측정은 0.12초다. 60초는 T103 gate에서 넘친 10초보다 넉넉하다.
  - 대역 전체: r1의 최대 146.17초 대비 약 2.46배다.
  - RPC: 생성 최대 3.52초, 회수 최대 0.52초다. 각 10초를 유지하고, 두 경과를 성공·실패 모두에 따로 기록한다.
- 이번 재현에서 10초 넘김은 다시 일어나지 않았다고 보고서가 적었다. 원인이 된 부하의 크기는 여전히 확인되지 않았다.

**F2 [주요] Job 회수가 기한을 넘기면 실패 글에 무엇을 기다렸는지와 시험 이름이 없다** → **고쳐짐.**

- `Tree::reap(limit)`은 이제 `io::Result`를 돌려준다. 패닉하지 않는다.
- `GetQueuedCompletionStatus`의 실제 실패(`WAIT_TIMEOUT` 포함)와 기한 소진은 모두 "waiting for owned test Job to become empty: …"라는 맥락을 갖는다.
- 감독(`run_with_limits`)은 그 오류를 받아 "reaping owned test tree {name}"과 함께 다음을 남긴다: 회수·전체 상한, 회수·전체 경과, case 완료 여부, worker stdout·stderr 꼬리. RPC 감독과 같은 원칙이다.
- 시험
  - `empty_completion_queue_timeout_returns_wait_context`: 빈 완료 포트에서 실제 `WAIT_TIMEOUT`(os error 258)을 받아, 오류가 패닉이 아니고 맥락을 가짐을 본다.
  - `reap_deadline_keeps_test_name_limits_and_worker_output`: 회수 상한 0으로 기한 실패를 확정적으로 만들어, 실패 글의 이름·기다림·상한·경과·출력 꼬리를 단정한다.
- 변이(`cargo test -p hbs_hilbench_double --test supervisor -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`, 17:21:28~17:21:40. 시작 전 여유 commit 12.0 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개). `git checkout`으로 되돌렸고, 남은 프로세스와 시험 폴더는 0개다.

  | 변이 | 바꾼 것 | 결과 |
  |---|---|---|
  | F2m | 완료 포트 기다림 실패의 맥락("waiting for owned test Job to become empty")을 뺌 | 잡힘: `empty_completion_queue_timeout_returns_wait_context` |

## 결함

없음.
