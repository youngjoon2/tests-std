# T040 r1 보고
- Instruction-Rev: 9
- task: T040-test-wait-bounds | round: 1 | status: done
- branch: task/T040-test-wait-bounds | commit: 89dff0c1e7e9c6881b1df9c5b255b49138372bab | gate: PASS

## 변경 요약

- 세 모듈의 상대 프로세스 시험 65개를 시험 전용 감독 아래 실행한다. 원래 시험 본문·단정은 별도 libtest 프로세스에서 그대로 수행하며, 부모 시험은 절대 시한과 실제 wakeup 사건으로 완료를 기다린다.
- 시험 본문 전체 30초, 감독 대상 시작과 회수는 각각 10초다. 응답 future뿐 아니라 직접 파이프 읽기, Win32 사건, worker join, fixture Drop이 멈춘 경우도 같은 시험 프로세스 트리 안에서 제한된다. 제품의 무응답 의미·시간 정책은 바꾸지 않았다.
- 시험마다 새 전용 디렉터리를 만들고 모든 내부 fixture를 그 아래에 둔다. 전체 단정과 소유 트리 회수 성공 뒤에만 부모가 그 디렉터리를 삭제한다. 실패한 디렉터리와 이전 실행의 디렉터리는 보존한다.
- 역방향 요청 16개 경계 시험을 추가했다. 16번째는 수락하고, 17번째는 `RequestLimit`, Failed, 실제 stdin 닫기, 이후 송신 거부를 확인한다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 조사 | 아래 대기 위치 표. `transport.rs` 22개, `mcp.rs` 13개, RPC stdin 단위 시험 1개, inspect/job 14개, ACP 통합 14개와 새 단위 시험 1개를 감독한다. 그 시험이 띄운 중첩 대역·스레드·Drop도 포함한다. |
| 2 무응답 실증 | RPC·hilbench 무응답, ACP Q1·Q5 모두 아래 시간 내 실패했다. 각 실행 뒤 이 worktree의 target 실행 파일로 도는 프로세스 0개. |
| 3 직렬 잠금 | Q1 전체 ACP 결과 13 PASS / 3 FAIL, Q5는 12 PASS / 4 FAIL. 4개 libtest thread로 실행했으며, 기존 serial mutex 뒤의 모든 시험이 결과를 냈다. 실패 뒤 `handshake_raw_fields_updates_and_all_stop_reasons`, `pending_wire_id_duplicates_and_reused_ids_do_not_confuse_decision_tokens`, `unsupported_requests_reply_once_unknown_notifications_never_reply` 등도 PASS였다. |
| 4 정상 gate·시간 | 최종 동일 명령 정상 실행 PASS, 전체 gate PASS (377개 시험 PASS). 전후 시간은 아래 표. |
| 5 폴더 | 최종 정상 실행과 gate의 실행 전후 재귀 디렉터리 경로 집합을 JSON으로 저장해 완전 동일함을 확인했다. 추가 0, 삭제 0. 성공한 새 case 디렉터리는 남지 않았다. |
| 6 역방향 한도 | `acp::tests::sixteen_inflight_peer_requests_are_accepted_but_seventeenth_closes_input`. Q10 제거 변이에서는 17번 요청이 `AwaitingDecision`으로 수락되어 즉시 FAIL. |
| 7 범위·제품 불변 | 최종 diff는 지시서의 시험 경로 10개뿐이다. 제품 소스·모든 매니페스트·Cargo.lock diff 없음. 모든 임시 변이를 원래 바이트로 복원했다. |

### 조사: 프로세스를 띄우는 시험과 대기 위치

- `hbs_rpc/tests/transport.rs`는 `support/mod.rs`의 `connect`, `run`, native fixture command를 사용한다. `support/peer.rs`의 console·상속·tree·owner-exit 대역이 띄우는 자손도 감독 Job에 속한다. `.await`, 사건 handle 대기, `Command::output`, capture thread join, fixture Drop을 포함한다.
- `hbs_rpc/tests/mcp.rs`와 `mcp_support/peer.rs`: initialize/list/call/close를 구동하는 `drive`, receipt 장벽 `request_seen`, 직접 응답·사건 수신, peer의 `receive`, Drop 종료 대기.
- `hbs_rpc/src/mcp/tests.rs`: 초기화 응답, received/eof 알림, 실제 종료, fixture Drop, `stdin_peer`의 입력 읽기.
- `hbs_hilbench/src/inspect_tests.rs`: connect/prepare/inspect/close, `seen`, 사건 drain, Drop, peer의 receive와 ping 답. `job_tests.rs`는 같은 fixture로 start/get/cancel, `request_seen`, list ping·무응답 장벽을 기다린다.
- `hbs_agent/tests/acp.rs`와 `acp_support/mod.rs`: launch/open/finish, `drive`, `next_permission`, 직접 사건 수신, 권한 결정·cancel 쓰기, Process 종료 대기. `acp_support/peer.rs`의 역방향 답 읽기와 descendant-ready/EOF 읽기도 포함한다.
- 새 `hbs_agent/src/acp/tests.rs` 한도 시험의 go/권한/초과/EOF/종료도 동일하게 감독한다.
- 별도로 조사한 `hbs_rpc/src/windows.rs`의 `changing_membership_is_neither_an_error_nor_completion`은 정지 상태로 만든 프로세스의 Job 정리 시험이다. 상대 코드가 실행되지 않고 응답·프로토콜 사건을 기다리는 자리가 없다. kill 후 OS 회수를 검증하는 이 기존 시험은 수정 가능 경로 밖이므로 변경하지 않았다. OS의 종료 완료 보장 자체를 새로 주장하지 않는다(접점 10, 두 종료 정책 절).

다음은 최종 소스에서 찾은 대기 호출 위치다. 같은 줄에서 여러 호출이 있으면 한 번 표시했고, helper 호출부와 helper 내부가 함께 표시될 수 있다. 각 행의 **모든 위치**에 부모 감독의 30초 실행 상한이 적용된다. 개별 `.await`마다 시간을 다시 부여하지 않으므로, 계속 사건이 와도 전체 시한이 늘어나지 않는다.

| 시험/대역 파일 | 응답·사건·종료/IO 대기 위치(최종 소스 행) | 상한 |
|---|---|---|
| `crates/hbs_rpc/tests/transport.rs` | 16, 20, 27, 34, 38, 42, 53, 71, 77, 94, 134, 178, 205, 212, 218, 231, 237, 255, 269, 277, 278, 279, 281, 292, 293, 294, 311, 319, 321, 322, 328, 331, 335, 337, 342, 352, 364, 374, 384, 388, 389, 390, 391, 413, 420, 428, 432, 450, 453, 458, 461, 465, 476, 477, 479, 498, 509, 516, 520, 528, 539, 544, 562, 563, 569, 577, 581, 585, 586, 591, 594, 605, 606, 608, 610, 636, 638, 645, 661, 662, 667, 670, 671, 673, 676, 686, 687, 688, 712, 713, 726, 732, 750, 752, 760, 764, 767, 774, 788, 791, 797, 803, 805, 806, 825, 826, 840 | 전부 worker 전체 30초 |
| `crates/hbs_rpc/tests/support/mod.rs` | 75, 81, 131, 145, 153, 161, 182 | 전부 worker 전체 30초 |
| `crates/hbs_rpc/tests/support/peer.rs` | 34, 41, 74, 82, 105, 185, 214, 236, 237, 238, 252, 315 | 전부 worker 전체 30초 |
| `crates/hbs_rpc/tests/mcp.rs` | 49, 72, 76, 93, 119, 126, 167, 240, 243, 254, 264, 365, 366, 369, 372, 376, 389, 412, 413, 415, 421, 429, 446, 450, 451, 453, 456, 459, 482, 492, 497, 519, 528, 530, 562, 603, 605, 646, 656, 658, 660, 665, 668, 671, 674, 677, 682, 683, 687, 691, 693, 709, 710, 712, 718, 722, 723, 725, 729, 740, 741, 742, 753, 756, 757, 765, 772, 783, 857, 858, 861, 864, 879, 889, 892, 893, 896, 899, 908, 919, 929, 930, 932, 939, 955, 960, 962, 965, 969, 971 | 전부 worker 전체 30초 |
| `crates/hbs_rpc/tests/mcp_support/peer.rs` | 15 | 전부 worker 전체 30초 |
| `crates/hbs_rpc/src/mcp/tests.rs` | 27, 34, 48, 68, 81, 85, 105, 106, 118, 129 | 전부 worker 전체 30초 |
| `crates/hbs_hilbench/src/inspect_tests.rs` | 34, 137, 154, 180, 187, 200, 328, 576, 612, 664, 689, 697, 710, 727 | 전부 worker 전체 30초 |
| `crates/hbs_hilbench/src/job_tests.rs` | 54, 81, 103, 111, 126, 131, 191, 197, 204, 206, 325, 492, 501, 572, 581, 590, 591, 605, 636, 644 | 전부 worker 전체 30초 |
| `crates/hbs_agent/tests/acp.rs` | 26, 44, 52, 81, 99, 116, 135, 155, 177, 179, 183, 239, 240, 241, 258, 284, 299, 306, 322, 326, 327, 329, 352, 371, 374, 375, 377, 378, 387, 402, 413, 439, 442, 443, 445, 463, 474, 480, 498, 519, 520, 522, 541, 554, 569, 570, 572, 594, 595, 607, 611, 612, 614, 634, 636, 637, 638, 639, 642, 649, 650, 651, 653, 658, 664, 674, 682, 683, 685, 687, 694, 695, 697, 709, 710, 712, 713, 720, 733, 741, 742, 745, 748, 756, 761, 767, 778, 781, 783, 788, 797, 798 | 전부 worker 전체 30초 |
| `crates/hbs_agent/tests/acp_support/mod.rs` | 60, 75, 77, 82, 93, 118, 127, 140, 150, 153 | 전부 worker 전체 30초 |
| `crates/hbs_agent/tests/acp_support/peer.rs` | 17, 96, 123 | 전부 worker 전체 30초 |
| `crates/hbs_agent/src/acp/tests.rs` | 14, 28, 62, 71, 98, 105, 106, 119, 127 | 전부 worker 전체 30초 |


감독 자체의 `support/bounded.rs`는 `until(REAP_LIMIT, connect)`, `until(CASE_LIMIT, drive(wait))`, `until(REAP_LIMIT, drive(terminate))` 세 곳을 각각 제한한다. `recv_timeout`은 wakeup 채널의 사건 대기이며 sleep이나 주기적 프로세스 확인이 아니다. serial mutex는 감독 실행 전 획득하며, 기존 poison 복구를 유지했다. 앞선 시험이 시간 초과로 실패해도 해당 부모 스택이 풀려 다음 시험이 진행한다.

### 임시 변이 실증

모든 시험·gate는 `. .\ops\env.ps1` 뒤 PowerShell에서 직접 실행했다. cargo를 겹쳐 실행하지 않았다. 변이 파일은 작업 전 바이트를 target에 보관하고 각 명령의 finally에서 복원했다. 변이와 실행 보조 스크립트는 커밋하지 않는다.

| 변이 | 실행 명령 (`cargo test` 뒤) | 결과 / libtest 시간 | 명령 전체 시간 | 무응답 시험의 실패 메시지와 경과 | 종료 뒤 target 프로세스 |
|---|---|---|---:|---|---:|
| RPC: 대역 initialize 답을 생략하고 입력 루프 유지 | `-p hbs_rpc --test mcp -j 4 accepted_revisions_order_raw_fields_and_tools` | 0 PASS / 1 FAIL, 30.09초 | 31.756초 | `waiting for test accepted_revisions_order_raw_fields_and_tools ... limit=30s, elapsed=30.015066s: Err("deadline exceeded")` | 0 |
| hilbench: 대역 initialize 답을 생략하고 입력 루프 유지 | `-p hbs_hilbench --lib -j 4 prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response` | 0 PASS / 1 FAIL, 30.58초 | 33.867초 | `waiting for test inspect_tests::prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response ... elapsed=30.020557s: Err("deadline exceeded")` | 0 |
| Q1: `execute` 고정 거절 조건을 false로 변경 | `-p hbs_agent --test acp -j 4 -- --test-threads=4` | 13 PASS / 3 FAIL, 77.53초 | 81.378초 | `fixed_policy_denies_execute_outside_and_relative_paths_once`: 30.0160416초, `malformed_updates_permissions_and_response_keep_raw_and_connection`: 30.0156888초, 둘 다 `deadline exceeded` | 0 |
| Q5: cancel의 미결정 권한 token 목록을 비움 | 같은 ACP 전체 명령 | 12 PASS / 4 FAIL, 77.96초 | 80.308초 | `close_reaps_descendant_and_does_not_touch_another_session`: 30.021126초, `missing_reject_once_cancels_for_policy_and_caller_denial`: 30.012973초, 둘 다 `deadline exceeded` | 0 |
| Q10: 역방향 요청 수 검사만 제거, token 소진 검사는 유지 | `-p hbs_agent --lib -j 4 sixteen_inflight` | 0 PASS / 1 FAIL, 0.60초 | 3.102초 | 17번 요청이 `RequestLimit` 대신 `Permission ... AwaitingDecision`; 감독에서 관측한 실패 162.6343ms | 0 |

Q1/Q5의 전체 파일 시간은 직렬화된 여러 시험과 각각의 시한을 합한 것이다. 30초는 파일 전체가 아니라 각 시험 본문의 상한이다. 실패 메시지에는 시험 이름, 시한, 경과 시간, 마지막 대기 위치/응답 타입 및 원래 panic 출력이 포함된다. ACP 무응답에서는 `waiting for ACP response ... TurnResult ... while driving events`가, hilbench에서는 `SessionReady` 응답 대기 위치가 남았다.

프로세스 잔존 확인은 `Win32_Process`의 ExecutablePath가 **자기 worktree의 target 아래**인 항목 수를 확인했다. 이름으로 찾거나 종료하지 않았고, 창 정보는 읽지 않았다. 종료 자체는 감독이 소유한 `OwnedTree` handle을 통해서만 수행했다.

### 정상 시험 시간과 폴더

전후 동일 명령: `cargo test -p hbs_rpc -p hbs_hilbench -p hbs_agent -j 4 --no-fail-fast`. 아래는 libtest가 보고한 해당 패키지의 각 시험 파일 시간을 더한 값이며 빌드는 제외한다. doc-test는 모두 0개다.

| 모듈 | 변경 전 | 최종 변경 후 | 증감 |
|---|---:|---:|---:|
| hbs_rpc | 12.43초 | 18.91초 | +6.48초 |
| hbs_hilbench | 4.67초 | 8.55초 | +3.88초 |
| hbs_agent | 6.20초 | 11.44초 | +5.24초 |
| 합계 | 23.30초 | 38.90초 | +15.60초 |

명령 전체 경과는 36.206초 → 48.929초였다. 65개 시험 각각에 감독 대상 시험 프로세스 하나의 시작·회수가 추가됐고 성공 시 파일 정리도 수행하므로 시간이 늘었다. 단일 관측이며 공유 PC의 부하 영향은 분리 측정하지 않았다. 정상 성공 경로에 고정 대기나 sleep은 없다. 동기식 파이프·Drop·join까지 제한하면서 제품을 바꾸지 않기 위해 이 비용을 택했다.

| target 하위 | 작업 시작 | 최종 정상 실행 전 | 정상 실행 후 | gate 후 | 최종 전후 재귀 폴더 수 |
|---|---:|---:|---:|---:|---:|
| `rpc-tests` | 2031 | 2088 | 2088 | 2088 | 2130 → 2130 |
| `mcp-tests` | 1629 | 1707 | 1707 | 1707 | 1708 → 1708 |
| `mcp-stdin-tests` | 0 | 0 | 0 | 0 | 0 → 0 |
| `inspect-tests` | 377 | 454 | 454 | 454 | 455 → 455 |
| `acp-tests` | 53 | 80 | 80 | 80 | 89 → 89 |

작업 시작과 최종 정상 실행 전 사이의 증가는 **수정 전 기준 실행**이 남긴 기존 방식의 폴더와 의도적으로 실패시킨 시험 폴더다. 이 폴더들도 지우지 않았다. 최종 정상 실행 및 gate 동안 새로 생겨 남은 디렉터리는 0개이며, 기존 디렉터리 경로가 사라진 것도 0개다. gate 종료 후 target 실행 파일 프로세스도 0개다.

## 설계 결정과 이유

1. future별 타이머만으로는 synchronous read·Win32 wait·thread join·panic 중 Drop의 멈춤을 막지 못한다. 본문을 별도 시험 프로세스로 실행해 부모의 시간 제한이 본문 내부 대기와 독립되게 했다. 실제 AI나 hilbench 실행 파일을 띄우지 않고 `current_exe()`의 지정된 libtest 하나만 실행한다.
2. 소유권은 접점 10의 `OwnedTree`를 재사용한다. 정지 상태에서 Job에 등록한 뒤 시작하므로 fixture 생성 도중이나 자손 PID 보고 전 실패에도 트리가 소유 범위를 벗어나지 않는다. 종료는 `terminate`의 회수 결과를 확인한 후 실패를 알린다. 새 Win32 종료 구현이나 외부 크레이트는 없다.
3. 공통 감독 코드는 `hbs_rpc/tests/support/bounded.rs` 한 곳에 있고 시험 모듈들이 `#[path]`로 포함한다. 제품 모듈·공개 API·매니페스트에는 들어가지 않는다. 시험별 libtest `--skip` 표식으로 재실행을 구분하므로 새 환경 변수·설정·탐색 경로를 만들지 않았다.
4. fixture 단위 Drop에서 즉시 폴더를 지우면 나중 단정 실패의 진단 자료가 사라진다. 부모가 **시험 전체 성공**을 확인한 뒤 새로 만든 자기 폴더만 지우도록 했다. 저장된 ID를 같은 작업공간에서 다시 조회하는 job 시험도 그대로 유지한다.
5. 16개 한도는 미결정 권한 8개 한도와 별개다. 단위 시험은 먼저 15개의 미완료 쓰기 상태를 고정 pending future로 모델링하고 실제 pipe/Events로 16·17번째 권한 요청을 받는다. OS pipe 용량·writer 속도에 기대거나 큰 데이터를 채우지 않고, 실제 이벤트 판별·stdin 닫기·송신 거부를 확인한다. 기대값 16은 설명 문서에서 고정했다. Q10이 즉시 실패하는 것으로 회귀 검출을 확인했다.

## gate 출력

실행: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T040-test-wait-bounds\brief.md`.
종료 0. 실패 부분 없음. 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-a39cd890bf62466a8ffd7035c37dd71f.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

제안·변경 없음. 기존 접점 10의 시험 프로세스 소유·회수 계약만 사용했다.

## 지시서와 다른 점, 남은 것

없음. 수정 가능 경로 안의 시험 코드만 변경했다. 대역 패키지 시험, gate, 제품 시간 정책, 실제 AI·hilbench·장비·데스크톱은 건드리지 않았다. OS가 프로세스 종료 완료를 보장하지 않는 경우의 기존 접점 10 한계까지 없앴다고 주장하지 않는다. 감독의 회수도 10초를 넘으면 명시적으로 실패하며 Job handle을 놓는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. std와 기존 futures/hbs_rpc를 사용했다. 공통 감독 코드는 이 작업에서 작성했으며 외부 소스를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

없음. hilbench 연동 형식이나 동작에 관한 새 가정을 만들지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T040 r1: D:\hbstudio-wt\coord\tasks\T040-test-wait-bounds\brief.md를 읽고 수행
