# T095 r1 리뷰
- task: T095-agent-cancel-flake | round: 1 | reviewed_commit: ca88d2f0e2f5385e4e463d81da82e71e56b00143
- main_at_review: e3943c93f1c494e022e6fdb96cc5d1d65edc4f47 | merge_tree: f8244725dee56e0d607d6b5b392f8758697a685d | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(08:54, START 보냄).

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 08:54:36에 여유 commit 12.0 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 지시서의 기준과 같은 e3943c9다(CPU 묶음이 든 `ops\env.ps1`).
   - `merge --no-ff --no-edit ca88d2f`. 충돌은 없다. 시험 병합 커밋은 `7d56a2a`, 트리는 `f8244725`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase e3943c9`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 5개 승인
     - 통과한 시험 1148개
     - 08:54:37~09:02:30, 최소 여유 commit 8.0 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **수용 기준 2를 따로 다시 돌렸다**(시험 병합 트리, `ops\env.ps1`을 실행한 셸, `cpus=14,15`, 09:02:59~09:06:31)
   - `cargo test -p hbs_agent --test conversation -j 2 --target-dir <review-2>\target --locked --offline`를 20번 이어서 돌렸다. 실패 0, 매번 12개 통과.
   - 같은 꼴로 `--test acp`를 10번 돌렸다(이 작업이 고친 단정 6곳이 있다). 실패 0, 매번 20개 통과.
   - 실패하면 멈추거나 다시 돌리는 장치 없이 횟수와 실패 수만 셌다.
   - 비교 기준: 고치기 전 main e3943c9만으로는 같은 `conversation` 명령이 3번에 2번 실패했다(T094 리뷰 중 08:33).
5. **두 실행 맥락**: 시험이 작업공간 파일을 쓰고 대본 peer를 띄운다.

   | 맥락 | 권한 | `hbs_agent` lib / acp / conversation / workspace_contract / resync / safety |
   |---|---|---|
   | PowerShell 도구 직접(gate와 위 반복) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 63 / 20 / 12 / 14 / 2 / 13 ok(09:07:59~09:08:23) |

6. **바뀐 경로**: 5개(+179/−15). `hbs_agent`의 `src\acp\tests.rs`, `tests\{acp,conversation}.rs`, `tests\acp_support\mod.rs`와 접점 9 문서다. 제품 코드(`src`의 시험 밖)와 매니페스트·lock은 바뀌지 않았다.

## 원인의 판정

보고서의 판정(제품 경합이 아니라 시험의 차례 가정)은 코드와 맞다. 이 작업의 보고를 보기 전에 같은 결론을 따로 얻었다.

- `Client::cancel`(`acp\mod.rs` 356행)은 `refresh_turn`(82행)을 먼저 부른다. `refresh_turn`은 공유 응답이 이미 끝났으면 호출자가 그 future를 소비하지 않았어도 활성 턴을 지운다.
- 그 뒤 `cancel`(451행)은 활성 턴이 없으면 `WrongPhase`, 있고 이미 취소했으면 `AlreadyCancelled`다.
- 고치기 전 대본은 cancel 알림과 권한 답 둘을 받자마자 결과를 보냈다. 그래서 두 번째 취소 때 응답이 이미 와 있는지가 리더 스레드의 차례에 달렸다. CPU 둘 묶음이 그 차례를 바꿨다.
- 접점 9 문서의 기존 뜻("진행 중 턴에 한 번만")과 지금의 동작이 맞으므로, 제품을 바꾸지 않은 것은 맞다. 문서 11.3에 더한 글은 기존 동작을 적은 것이고 뜻을 바꾸지 않는다.

## 고친 시험이 차례에 기대지 않는가

- **장벽이 실제로 막는다.** 대본은 취소 뒤 `cancel-barrier` 권한 요청을 보내고 그 답(`{"receive":1}`)을 받아야 결과를 보낸다. 들어온 권한 요청에 답을 쓰는 것은 `Events::poll_next` → `handle`(`acp\events.rs` 207~225행, 취소된 턴의 답은 146~156행)뿐이고, 리더 스레드가 스스로 답하지 않는다. 시험은 두 번째 취소를 확인하기 전에 `Events`를 구동하지 않는다. 그래서 그때 턴은 늘 활성이다.
- **새 단위 시험** `duplicate_cancellation_depends_on_response_state_not_caller_polling`은 oneshot으로 공유 응답의 완료를 직접 정한다. 완료 전에는 `AlreadyCancelled`, 완료 후에는 호출자가 future를 소비하지 않았어도 `WrongPhase`다. 연결이 없어 두 거절 모두 IO 전에 멈춘다. 스레드와 시간을 쓰지 않는다.
- **`drive_until`**(`acp_support\mod.rs`)은 지정한 사건을 본 뒤에야 응답 future를 폴링하고, 사건이 다 오기 전에 스트림이 끝나면 실패한다. 6곳의 조건을 그 뒤의 단정과 견주었다. 조건이 단정이 보는 사건을 모두 덮는다(업데이트 2종, 거절 3개, 형태 오류 3개와 다른 세션·권한·업데이트 등). 지운 단정은 없다. `drive`는 조건이 늘 참인 `drive_until`이라 그것을 쓰는 다른 시험(`hbs_project`의 대화 시험 포함)의 동작은 같다.
- sleep, 시간 한도 늘리기, 다시 돌리기, `#[ignore]`가 없다.

## 변이 시험

`cargo test -p hbs_agent -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(`cpus=14,15`, 09:06:33~09:07:38. 시작 전 같은 확인을 다시 했다: 여유 commit 12.0 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 실패 시험이 남긴 시험 폴더 2개(`acp-tests`·`conversation-tests` 아래)는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| P1 | `Client::cancel`이 `refresh_turn`을 부르지 않음 | 잡힘: `acp::tests::duplicate_cancellation_depends_on_response_state_not_caller_polling` |
| P2 | 이미 취소한 턴의 두 번째 취소를 거절하지 않음 | 잡힘: 위 시험, `cancellation_answers_all_pending_and_later_requests_but_keeps_process_alive`, `permissions_suspend_then_decide_or_cancel_and_dropped_turn_resumes` |

## 결함

없음.
