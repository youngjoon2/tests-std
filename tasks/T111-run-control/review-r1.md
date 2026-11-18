# T111 r1 리뷰
- task: T111-run-control | round: 1 | reviewed_commit: 803035843ee1527a0d6c2a39790c27a3a9f9acb9
- main_at_review: 5e28e15a2ade80e43dfced27e94d4e0edb4bd406 | merge_tree: f8e3f73e392b9e38d0f86e94277fad60df5194a6 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 매니저의 REVIEW-REQUEST로 시작했다(19:58, START 보냄). 매니저가 한 번만 보내기와 결과 불명을 특히 보라고 했다. 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 19:59:14에 여유 commit 11.4 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 5e28e15다(T110 병합 뒤). 매니저가 지정한 main이다.
   - `merge-tree`로 먼저 확인했다. `merge --no-ff --no-edit 8030358`. 충돌은 없다. 시험 병합 커밋은 `bb38cfc`, 트리는 `f8e3f73e`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 5e28e15`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 22개
     - Paths 7개 승인
     - 통과한 시험 1457개
     - 19:59:15~20:09:19, 최소 여유 commit 6.8 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 시험이 실행 기록을 상태 폴더에 저장한다.

   | 맥락 | 권한 | `hbs_project` |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 322개 ok, 실패 0(20:15:21~20:16:20) |

5. **바뀐 경로**: 7개(+2292, 모두 더하기)
   - `hbs_project`: 새 `src\run_control.rs`, `src\{lib,run\mod,run\tests}.rs`, 새 `fixtures\run_control.rs`, 새 `tests\run_control_consumer.rs`
   - 접점 2 문서
   - 매니페스트와 lock은 바뀌지 않았다. `connection.rs`·`inspection.rs`·대화·다른 패키지는 바뀌지 않았다(결정 1).

## 한 번만 보내기와 결과 불명(매니저가 지정한 것)

- **시작**
  - `start`는 진행 중인 조작이 하나라도 있으면 `in_progress`로 거절한다. 사용자의 동작마다 모델의 `start`를 한 번 큐에 넣는다.
  - 자동 재시도가 없다. busy나 결과 불명은 기록에서 관찰한다.
  - 미해결 기록이 새 시작을 막는 것은 기존 `start_availability`의 판정을 그대로 쓴다(9.2절).
  - 변이 R1(진행 중에도 시작)이 `confirmed_optional_inputs_and_busy_are_preserved_without_automatic_retry`에 잡혔다.
- **취소**
  - `cancel`은 먼저 그 기록의 동작 판정(`record_actions(id)?.cancel?`)으로 거른다. 그 뒤 `request_cancel`을 한 번 큐에 넣는다.
  - 응답은 큐 밖에서 기다린 뒤 `finish_cancel`로 적용한다. 수락은 끝이 아니다. 끝은 조회의 terminal뿐이다.
  - 변이 R4(동작 판정을 건너뜀)가 `cancellation_waits_outside_queue_and_acceptance_is_not_terminal` 등에 잡혔다.
- **조회 구동**(PF-4)
  - 타이머는 다음이 모두 참일 때만 하나 있다: 관찰 중, terminal을 보지 않음, job 있음, 연결됨, 취소 아닌 조작이 진행 중이 아님. 아니면 `timer = None`이다.
  - 타이머가 울리면 모델의 `query_due(now)`가 참일 때만 `poll_job`을 한 번 큐에 넣는다.
  - 변이 R2(끊겨도 타이머를 남김)가 `lost_cancel_response_stops_timer_on_disconnect_without_changing_job`에 잡혔다.
- **다시 관찰**
  - `RunModel::resume_observing`을 더했다(더하기만). 지금 세션을 요구하고, 연결·재시작·취소·실행 파일 변경이 없고, 보관한 job을 한 번 조회한다.
  - 실행 조작은 `reconnect`를 부르지 않는다(`run_control.rs`에 0건).
- fixture와 소비자 시험에 `hbs_rpc`·`hbs_hilbench` 글자가 없다(결정 9).

## 변이 시험

`cargo test -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(`cpus=14,15`, 20:09:33~20:14:35. 시작 전 같은 확인을 다시 했다: 여유 commit 12.6 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 실패 시험이 남긴 `t107-tests`의 4개는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| R1 | 진행 중에도 시작을 받음 | 잡힘: `confirmed_optional_inputs_and_busy_are_preserved_without_automatic_retry` |
| R2 | 끊긴 동안에도 조회 타이머를 남김 | 잡힘: `lost_cancel_response_stops_timer_on_disconnect_without_changing_job` |
| R3 | 타이머 조건에서 terminal 검사를 뺌 | 살아남음. 같은 뜻의 변이다(아래) |
| R4 | 취소의 동작 판정을 건너뜀 | 잡힘: `cancellation_waits_outside_queue_and_acceptance_is_not_terminal` 등 |

**R3은 같은 뜻의 변이다.**
- 실행 모델은 terminal 상태를 기록하는 같은 자리에서 관찰을 `Observation::Terminal`로 바꾼다(`run\mod.rs` 778~780행). 그래서 terminal을 본 기록이 `Watching`으로 남지 않는다.
- 다시 관찰이 끝난 기록을 잠시 `Watching`으로 두는 동안에는 조회 조작이 진행 중이다. 그때는 타이머 조건이 이미 거짓(`paused`)이다.
- 타이머 조건의 terminal 검사는 두 번째 보호다.

## 결함

없음.
