# T095 r1 보고
- Instruction-Rev: 13
- task: T095-agent-cancel-flake | round: 1 | status: done
- branch: task/T095-agent-cancel-flake | commit: ca88d2f0e2f5385e4e463d81da82e71e56b00143 | gate: PASS

## 변경 요약

제품 코드의 경합이 아니라 시험의 차례 가정이었다. 제품 구현과 접점 9의 공개 표면은 바꾸지 않았다.

기존 대본은 cancel 알림과 미결정 권한 답 2개를 받은 즉시 프롬프트 응답을 보냈다. 시험은 취소 쓰기 future가 끝난 뒤에도 턴이 진행 중이라고 가정하고 두 번째 취소를 항상 AlreadyCancelled로 단정했다. 그러나 그 사이 공유 응답이 완료되면 Client::cancel → State::refresh_turn이 활성 턴을 지우므로 WrongPhase가 맞다. 두 경우 모두 추가 취소는 보내지 않는다.

근거 위치:
- crates/hbs_agent/src/acp/mod.rs:82 — refresh_turn은 호출자의 future 소비 여부와 무관하게 공유 응답을 확인하고 활성 턴과 미결정 권한을 정리한다.
- 같은 파일:356 — Client::cancel은 refresh_turn 뒤에 취소 상태를 검사한다.
- 같은 파일:451 — 활성 턴이 없으면 WrongPhase, 진행 중인 취소된 턴이면 AlreadyCancelled다.
- crates/hbs_agent/tests/conversation.rs:562 — 문제의 대본과 단정. 이제 cancel-barrier 권한 요청의 답을 기다린 뒤에만 완료 응답을 보내므로 중복 취소를 검사하는 동안 활성 턴이 확실히 남는다.
- crates/hbs_agent/tests/acp_support/mod.rs:121 및 tests/acp.rs의 drive_until 호출 6곳 — 응답 완료와 사건 전달 사이의 순서를 가정하던 단정을 필요한 사건의 관측 조건으로 바꿨다.

## 수용 기준별 근거

1. 기준 커밋 e3943c93f1c494e022e6fdb96cc5d1d65edc4f47에서 수정 전 cargo test -p hbs_agent --test conversation -j 2를 한 번 실행하여 재현했다. 결과는 11 passed / 1 failed이며 실패는 지시서의 permissions_suspend_then_decide_or_cancel_and_dropped_turn_resumes, 두 번째 resumed.cancel의 AlreadyCancelled 단정이었다. 원인과 상태 전이는 위 코드 위치 및 아래 결정적 시험으로 확인했다.
2. 수정 후 CPU 14,15 제한을 유지한 셸에서 아래 명령을 순차적으로 20회 실행했다. 실패하면 즉시 중단하도록 했으며 실패 후 통과할 때까지 재시도하는 방식은 쓰지 않았다.

```powershell
.\ops\env.ps1
# 아래 명령을 for ($run = 1; $run -le 20; $run++) 안에서 한 번씩 실행
cargo test -p hbs_agent --test conversation -j 2
```

```text
run=01 exit=0
run=02 exit=0
run=03 exit=0
run=04 exit=0
run=05 exit=0
run=06 exit=0
run=07 exit=0
run=08 exit=0
run=09 exit=0
run=10 exit=0
run=11 exit=0
run=12 exit=0
run=13 exit=0
run=14 exit=0
run=15 exit=0
run=16 exit=0
run=17 exit=0
run=18 exit=0
run=19 exit=0
run=20 exit=0
conversation sequential runs=20 failures=0
```

각 회는 conversation 12개 시험을 실행했다. 개별 원본 로그는 자기 worktree의 target/t095-verification/conversation-01.log ~ conversation-20.log에 있다.

3. 제품 구현을 수정하지 않았으므로 제품 경합 수정 조건은 해당 없음. 다만 응답 도착 전/후를 결정적으로 구분하는 시험을 추가했다.
   - acp::tests::duplicate_cancellation_depends_on_response_state_not_caller_polling: oneshot으로 공유 응답의 완료를 직접 제어한다. 응답 전 AlreadyCancelled, caller future를 소비하기 전 완료 응답을 넣은 뒤 WrongPhase, 취소 표시와 원래 응답 보존을 검증한다. OS 스레드 차례나 시간에 의존하지 않는다.
   - permissions_suspend_then_decide_or_cancel_and_dropped_turn_resumes: 권한 답을 기다리는 대본으로 진행 중의 중복 취소를 고정한다. 완료된 Turn에서 WrongPhase도 따로 확인하고, 취소 2회·권한별 답 1회라는 전송 수를 단정한다. 다음 정상 턴이 cancelled가 아닌지도 확인하여 T046 r1 리뷰 F1의 회귀 공백을 함께 메웠다.
   - 다른 ACP 시험 6곳: handshake_raw_fields_updates_and_all_stop_reasons, fixed_policy_denies_execute_outside_and_relative_paths_once, cancellation_answers_all_pending_and_later_requests_but_keeps_process_alive, unsupported_requests_reply_once_unknown_notifications_never_reply, malformed_updates_permissions_and_response_keep_raw_and_connection, response_loss_is_not_normal_stop_and_preserves_process_exit. 사건 조건을 만족한 뒤 응답을 소비한다. 내용·종류·개수의 기존 단정은 유지한다.
   - cargo test -p hbs_agent -j 2: 124 passed / 0 failed (lib 63, acp 20, conversation 12, workspace_contract 14, workspace_resync 2, workspace_safety 13). doc-tests 0.
4. PASS. 커밋 변경은 허용된 crates/hbs_agent/** 및 docs/interfaces/hbs_agent.md의 5개 파일뿐이다.

## 설계 결정과 이유

- 진행 중인 턴과 가장 최근 턴의 취소 이력은 다른 상태다. 원격 응답이 먼저 도착하면 활성 턴을 지우는 기존 동작은 늦은 권한 결정을 보내지 않는 계약에도 필요하다. AlreadyCancelled를 완료된 턴까지 늘리는 제품 변경은 하지 않았다.
- 대본의 cancel-barrier 요청은 기존 ACP 시험 도구만 사용한다. 중복 취소 검사 전에는 Events를 구동하지 않으므로 그 요청의 답과 턴 응답이 나갈 수 없다. 검사 후 실제 cancelled 답을 확인하고 수집까지 진행한다.
- drive_until은 호출자가 지정한 사건을 관측하기 전에는 응답 future를 소비하지 않는다. 응답 유실의 정리가 선행하여 아직 읽지 않은 update의 세션 정보가 사라지는 순서 가정도 없앴다. 필요한 사건이 없이 스트림이 끝나면 실패하며, 응답/사건 무응답의 상한은 기존 T040·T056 감독 그대로다.
- sleep, 시간 한도 증가, 재시도, ignore, 환경·설정 추가는 없다. 실제 에이전트와 hilbench를 실행하지 않았다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T095-agent-cancel-flake\brief.md
```

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-65da719f4bfc4b3186fee6193504bb38.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

공개 타입·시그니처·동작 변경 없음. docs/interfaces/hbs_agent.md 11.3에 기존 중복 취소 결과의 경계를 명시했다. 활성 취소 턴은 AlreadyCancelled, 공유 응답 완료로 활성 턴이 없으면 WrongPhase다. 이미 받은 TurnReport는 다음 프롬프트가 바꾸지 않는다.

## 지시서와 다른 점, 남은 것

없음. 지정 기준 커밋에서 task/T095-agent-cancel-flake를 만들었다. ops/env.ps1은 바꾸지 않았고 검증 출력에서 cpus=14,15를 확인했다. 수정 전 실패가 남긴 시험 진단 폴더와 검증 로그는 target/ 아래에 보존했다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 외부 코드 도입, 새 의존성, 매니페스트 및 lock 변경 없음.

## "연동 미검증"으로 둔 가정

새 가정 없음. 실제 ACP 에이전트의 취소 동작을 추측하지 않았으며 기존 실제 연동 미검증 표시는 그대로다. 검증 대상은 Studio 상태와 손으로 쓴 대본 peer다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T095 r1: D:\hbstudio-wt\coord\tasks\T095-agent-cancel-flake\brief.md를 읽고 수행
