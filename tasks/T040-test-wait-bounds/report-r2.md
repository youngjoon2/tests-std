# T040 r2 보고
- Instruction-Rev: 9
- task: T040-test-wait-bounds | round: 2 | status: done
- branch: task/T040-test-wait-bounds | commit: df2a185971d22e1af96ae7d33653e53d2d6b2c0f | gate: PASS

## 변경 요약

- F1: 시험 폴더 이름에 생성 시각을 넣고, 배타적 생성이 AlreadyExists이면 같은 묶음 안의 다른 이름을 확보한다. 시각·PID가 재사용되어도 기존 폴더·파일을 열거나 덮어쓰거나 지우지 않는다.
- F2: 자식이 감독 대상 시험에 진입할 때 실제 libtest 시험 이름을 새 파일에 한 번 기록한다. 부모는 트리 회수와 종료 0뿐 아니라 그 이름의 일치까지 확인한 뒤에만 성공 폴더를 지운다. 시험 0개 실행은 실패한다.
- transport에 결정적 충돌·동시 예약 회귀 시험과 시험 0개 실행 회귀 시험을 추가했다. 이번 회차 변경은 시험 파일 3개다. 제품 소스, 매니페스트, lock은 그대로다.

## 수용 기준별 근거

| r2 기준 | 근거 |
|---|---|
| 1 기존 이름 충돌에도 성공, 원본 보존 | `support::bounded_tests::occupied_case_names_survive_concurrent_supervised_cases`. 자기 전용 루트 안에 옛 이름, 현재 이름, 추가 번호 이름의 폴더와 파일을 먼저 만든다. barrier로 출발한 두 생성자가 같은 후보를 요청한다. 각자 다른 새 폴더에서 실제 `malformed_input_is_visible_and_connection_continues`를 감독 실행한다. 성공 폴더 삭제, 기존 이름 집합과 파일 바이트(BOM·CRLF·NUL·비 UTF-8 포함)의 완전 일치를 단정한다. gate에서 실행됐다. |
| 2 반복 실행 | 아래 명령으로 같은 시험을 100회 실행하여 100 PASS / 0 FAIL. 기존 target 폴더는 정리하지 않았으며, 반복 전후 경로·파일 해시가 같다. |
| 3 시험 0개 실행 검출 | `support::bounded_tests::zero_selected_tests_fail_and_keep_the_failed_case_directory`가 자식 exit 0에도 부모 panic과 실패 폴더 보존을 확인한다. 별도 S1A1 임시 변이에서 원래 감독 시험 65개 전부 FAIL, 신규 충돌 회귀 시험도 FAIL이었다. 아래 표 참조. |
| 4 r1 조건 유지·gate | 네 무응답 변이와 Q10을 재실행했다. 시간 상한, 직렬 잠금 뒤 진행, 남는 프로세스 0개 확인. 정상 세 모듈·반복·gate 전후 기존 디렉터리와 파일 해시 완전 동일. gate 379개 PASS. 제품·매니페스트·lock diff 없음. |

### S1A1: 실제 시험이 실행되지 않은 경우

`bounded.rs`에서 자식의 `--exact` 이름만 `T040-no-such-libtest-case`로 바꾸고, transport의 DuplicateKey 단정 하나를 반대로 바꿨다. 실행 명령은 `cargo test -p hbs_rpc -p hbs_hilbench -p hbs_agent -j 4 --no-fail-fast`다. 두 파일은 실행 후 원래 바이트로 복원했다.

| 대상 | 결과 |
|---|---|
| hbs_agent 단위 / ACP 통합 | 감독 시험 1 / 14개 FAIL |
| hbs_hilbench inspect·job | 감독 시험 14개 FAIL |
| hbs_rpc stdin / MCP / transport | 감독 시험 1 / 13 / 22개 FAIL |
| 새 충돌 회귀 시험 | 실제 transport 시험을 실행하지 못해 FAIL |
| 새 0개 선택 회귀 시험 | 예상한 부모 실패를 검증하여 PASS |

전체 감독 대상 65개에서 성공이 나오지 않았다. 실행 결과: `case=s1a1 exit=101 elapsed=16.5819364 remaining=0`.

대표 메시지 원문:

```text
supervised test duplicate_ids_do_not_complete_any_request_and_valid_replies_still_work did not run exactly once with the expected name: entry=Err(Os { code: 2, kind: NotFound, message: "지정된 파일을 찾을 수 없습니다." }), exit=Ok(Ok(Exit { code: Some(0) }))
```

진입 기록 검사가 stdout의 `0 passed` 문구에 의존하는 것은 아니다. 자식이 맞는 시험에 진입했는지는 새 파일, 본문 단정의 통과는 libtest 종료 코드로 각각 확인한다. 기록을 두 번 만들면 배타적 생성이 실패하므로 복수의 감독 대상 진입도 성공하지 못한다.

### 무응답·직렬 잠금·요청 한도 재확인

모든 실행은 자기 worktree의 PowerShell에서 `. .\ops\env.ps1` 후 직접 수행했으며, cargo는 한 번에 하나만 실행했다. 임시 변이는 `finally`에서 원본 바이트를 복원했다.

| 변이 | 결과 / libtest 시간 | 명령 전체 시간 | 시간 초과 경과 또는 검출 | 종료 뒤 target 프로세스 |
|---|---|---:|---|---:|
| RPC initialize 응답 생략 | 0 PASS / 1 FAIL, 30.11초 | 32.023초 | 30.0172267s | 0 |
| hilbench initialize 응답 생략 | 0 PASS / 1 FAIL, 30.11초 | 32.149초 | 30.019036s | 0 |
| Q1 execute 고정 거절 끔 | 13 PASS / 3 FAIL, 63.51초 | 67.055초 | 30.0115489s, 30.0130498s | 0 |
| Q5 cancel의 미결정 권한 응답 생략 | 12 PASS / 4 FAIL, 64.22초 | 66.463초 | 30.0219449s, 30.0123339s | 0 |
| Q10 진행 중 요청 수 검사 제거 | 0 PASS / 1 FAIL, 0.22초 | 2.033초 | 17번째 요청 수락을 단정 실패로 검출 | 0 |

명령(`cargo test` 뒤):

- RPC: `-p hbs_rpc --test mcp -j 4 accepted_revisions_order_raw_fields_and_tools`
- hilbench: `-p hbs_hilbench --lib -j 4 prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response`
- Q1, Q5 각각: `-p hbs_agent --test acp -j 4 -- --test-threads=4`
- Q10: `-p hbs_agent --lib -j 4 sixteen_inflight`

시간 초과 메시지는 `waiting for test <시험 이름> (all peer replies/events and cleanup), limit=30s, elapsed=...: Err("deadline exceeded")`다. RPC는 `accepted_revisions_order_raw_fields_and_tools`, hilbench는 `inspect_tests::prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response`, Q1은 `fixed_policy_denies_execute_outside_and_relative_paths_once`·`malformed_updates_permissions_and_response_keep_raw_and_connection`, Q5는 `close_reaps_descendant_and_does_not_touch_another_session`·`missing_reject_once_cancels_for_policy_and_caller_denial`에서 시한을 확인했다.

Q1/Q5 모두 ACP 16개 전체가 결과를 냈다. serial mutex 뒤의 `handshake_raw_fields_updates_and_all_stop_reasons`, `pending_wire_id_duplicates_and_reused_ids_do_not_confuse_decision_tokens`, `unsupported_requests_reply_once_unknown_notifications_never_reply`도 PASS였다. 파일 전체 시간은 여러 직렬 시험의 시간을 합한 것이며 시험 하나의 상한은 30초 그대로다. Q10에서는 17번째 요청이 `RequestLimit` 대신 `AwaitingDecision`으로 수락되어 원래 단정이 실패한다. 기대값 16과 stdin 닫기·이후 송신 거부는 `docs/interfaces/hbs_agent.md` 권한 절에 근거한다.

각 변이 후와 최종 정상 검증 후 `Win32_Process.ExecutablePath`가 자기 worktree `target\` 아래인 항목 수는 0개였다. 프로세스 이름으로 찾아 종료하거나 창 상태를 읽지 않았다. 종료는 감독이 소유한 OwnedTree의 handle로만 수행했다.

### 정상 시험 시간과 반복 실행

동일 명령: `cargo test -p hbs_rpc -p hbs_hilbench -p hbs_agent -j 4 --no-fail-fast`. 아래는 각 패키지의 libtest 시험 파일 시간을 더한 값이며 빌드는 제외한다. 작업 전·r1 값은 이미 보고한 r1 측정, r2는 이번 회차 측정이다.

| 모듈 | T040 작업 전 | r1 | r2 |
|---|---:|---:|---:|
| hbs_rpc | 12.43초 | 18.91초 | 7.43초 |
| hbs_hilbench | 4.67초 | 8.55초 | 4.06초 |
| hbs_agent | 6.20초 | 11.44초 | 5.96초 |

r2 명령 전체: `normal exit=0 elapsed=23.3139957`. 공유 PC에서 각 한 번 측정했으므로 부하 영향은 분리하지 않았다. r2의 추가 비용은 시험당 진입 파일 하나의 작성·검증과 새 감독 회귀 시험 두 개다. 고정 대기와 sleep은 없다.

리뷰 재현 명령을 다음과 같이 100회 실행했다. `repeat runs=100 failures=0 elapsed=50.5824717`.

```powershell
for ($repeatIndex = 1; $repeatIndex -le 100; $repeatIndex++) {
    & .\target\debug\deps\transport-be3ccb8b68035493.exe --exact malformed_input_is_visible_and_connection_continues --test-threads=1
    if ($LASTEXITCODE -ne 0) { throw "Repeated transport failed at $repeatIndex" }
}
```

### 정상 실행 전후 폴더와 바이트

| target 하위 | 정상 실행 전 | 세 모듈 후 | 100회 반복 후 | gate 후 | 재귀 폴더 수 전후 |
|---|---:|---:|---:|---:|---|
| `rpc-tests` | 2168 | 2168 | 2168 | 2168 | 2216 → 2216 |
| `mcp-tests` | 1798 | 1798 | 1798 | 1798 | 1800 → 1800 |
| `mcp-stdin-tests` | 1 | 1 | 1 | 1 | 1 → 1 |
| `inspect-tests` | 545 | 545 | 545 | 545 | 547 → 547 |
| `acp-tests` | 122 | 122 | 122 | 122 | 140 → 140 |

네 시점의 모든 하위 디렉터리 경로, 파일 경로와 SHA-256 집합이 완전히 같다. 정상 검증 중 추가되어 남은 폴더 0, 사라진 기존 폴더 0, 변경된 기존 파일 0이다. 의도적으로 실패시킨 변이의 새 폴더도 정상 검증 전에 포함해 보존했다. 이미 쌓인 폴더를 정리하지 않았다. 회귀 시험이 만든 고정 충돌물과 예상 실패 fixture는 그 회귀 시험 전체가 성공한 뒤 자기 전용 루트와 함께 정리한다.

### 조사: 자식 프로세스를 기다리는 시험 위치

r1의 65개 감독 본문과 기대값은 그대로다. transport의 native peer·자손, MCP/inspect/job의 initialize·요청·ping·응답·EOF·Drop, ACP의 권한·취소·턴 응답·종료, 요청 한도 단위 시험 모두 같은 worker 전체 30초 안에 있다. 시험에서 띄운 중첩 상대와 thread join·동기 read도 포함한다. 아래 행은 현재 소스에서 대기 호출이 있는 줄이다(호출부와 helper가 함께 포함될 수 있다).

| 시험/대역 파일 | 응답·사건·종료/IO 대기 위치 | 상한 |
|---|---|---|
| `crates/hbs_rpc/tests/transport.rs` | 16, 20, 27, 34, 38, 42, 53, 71, 77, 94, 134, 178, 205, 212, 218, 231, 237, 255, 269, 277, 278, 279, 281, 292, 293, 294, 311, 319, 321, 322, 328, 331, 335, 337, 342, 352, 364, 374, 384, 388, 389, 390, 391, 413, 420, 428, 432, 450, 453, 458, 461, 465, 476, 477, 479, 498, 509, 516, 520, 528, 539, 544, 562, 563, 569, 577, 581, 585, 586, 591, 594, 605, 606, 608, 610, 636, 638, 645, 661, 662, 667, 670, 671, 673, 676, 686, 687, 688, 712, 713, 726, 732, 750, 752, 760, 764, 767, 774, 788, 791, 797, 803, 805, 806, 825, 826, 840 | worker 전체 30초 |
| `crates/hbs_rpc/tests/support/mod.rs` | 76, 82, 132, 146, 154, 162, 183 | worker 전체 30초 |
| `crates/hbs_rpc/tests/support/peer.rs` | 34, 41, 74, 82, 105, 185, 214, 236, 237, 238, 252, 315 | worker 전체 30초 |
| `crates/hbs_rpc/tests/mcp.rs` | 49, 72, 76, 93, 119, 126, 167, 240, 243, 254, 264, 365, 366, 369, 372, 376, 389, 412, 413, 415, 421, 429, 446, 450, 451, 453, 456, 459, 482, 492, 497, 519, 528, 530, 562, 603, 605, 646, 656, 658, 660, 665, 668, 671, 674, 677, 682, 683, 687, 691, 693, 709, 710, 712, 718, 722, 723, 725, 729, 740, 741, 742, 753, 756, 757, 765, 772, 783, 857, 858, 861, 864, 879, 889, 892, 893, 896, 899, 908, 919, 929, 930, 932, 939, 955, 960, 962, 965, 969, 971 | worker 전체 30초 |
| `crates/hbs_rpc/tests/mcp_support/peer.rs` | 15 | worker 전체 30초 |
| `crates/hbs_rpc/src/mcp/tests.rs` | 27, 34, 48, 68, 81, 85, 105, 106, 118, 129 | worker 전체 30초 |
| `crates/hbs_hilbench/src/inspect_tests.rs` | 34, 137, 154, 180, 187, 200, 328, 576, 612, 664, 689, 697, 710, 727 | worker 전체 30초 |
| `crates/hbs_hilbench/src/job_tests.rs` | 54, 81, 103, 111, 126, 131, 191, 197, 204, 206, 325, 492, 501, 572, 581, 590, 591, 605, 636, 644 | worker 전체 30초 |
| `crates/hbs_agent/tests/acp.rs` | 26, 44, 52, 81, 99, 116, 135, 155, 177, 179, 183, 239, 240, 241, 258, 284, 299, 306, 322, 326, 327, 329, 352, 371, 374, 375, 377, 378, 387, 402, 413, 439, 442, 443, 445, 463, 474, 480, 498, 519, 520, 522, 541, 554, 569, 570, 572, 594, 595, 607, 611, 612, 614, 634, 636, 637, 638, 639, 642, 649, 650, 651, 653, 658, 664, 674, 682, 683, 685, 687, 694, 695, 697, 709, 710, 712, 713, 720, 733, 741, 742, 745, 748, 756, 761, 767, 778, 781, 783, 788, 797, 798 | worker 전체 30초 |
| `crates/hbs_agent/tests/acp_support/mod.rs` | 60, 75, 77, 82, 93, 118, 127, 140, 150, 153 | worker 전체 30초 |
| `crates/hbs_agent/tests/acp_support/peer.rs` | 17, 96, 123 | worker 전체 30초 |
| `crates/hbs_agent/src/acp/tests.rs` | 14, 28, 62, 71, 98, 105, 106, 119, 127 | worker 전체 30초 |

공통 감독 `support/bounded.rs`는 launch 10초, case wait 30초, tree reap 10초를 각각 절대 시한으로 제한한다. 새 `bounded_tests.rs`의 자식 실행도 동일한 `run_case`를 호출한다. 기존 `hbs_rpc/src/windows.rs`의 정지 프로세스 Job 정리 시험은 상대 프로토콜 응답을 기다리지 않으며 수정 범위 밖이라 그대로다. OS 종료 완료 자체를 보장한다고 주장하지 않는다(접점 10, 두 종료 정책).

## 설계 결정과 이유

1. 기본 이름은 `case-<pid>-<프로세스 내 번호>-<생성 시각 nanoseconds>`다. 시각은 PID 재사용과 이전 실행의 이름 중복을 줄인다. 유일성을 시각에 맡기지는 않는다. `create_dir` 성공만 소유권의 근거이며 AlreadyExists이면 `-1`, `-2` 등 다음 후보를 같은 루트에서 배타적으로 예약한다. 기존 항목은 검사·변경하지 않는다. 다른 IO 오류는 경로와 원인을 포함한 실패다. 새 설정·환경 변수·다른 저장 위치는 없다.
2. 충돌 회귀 시험은 생성 시각이나 OS PID의 우연에 의존하지 않도록 고정 후보를 주입한다. 동시 생성과 폴더·파일 점유를 함께 확인하고, 실제 원래 transport 시험을 감독 실행해 정리까지 검증한다.
3. 진입 기록은 새로 소유한 cwd의 `worker-entered`다. 자식의 실제 시험 스레드 이름을 `File::create_new`로 한 번만 쓴다. 부모는 자식·자손 회수와 exit 0, 이름의 바이트 일치가 모두 성립해야 성공한다. libtest 출력의 문구·형식이나 진단 로그 64 KiB 제한에 성공 판정이 좌우되지 않는다.
4. 실패 판정은 기존처럼 트리 회수 뒤에 수행하고, 폴더 삭제는 모든 성공 확인 뒤에만 수행한다. 30초 상한, 직렬 잠금과 poison 복구, 원래 본문·단정과 역방향 한도 검증을 바꾸지 않았다.

## gate 출력

실행: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T040-test-wait-bounds\brief.md`.
gate exit=0 elapsed=96.6920456. 실패 부분 없음. 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-311cb5840b8a48dfbe1cd05075ae6335.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

없음. 제품 공개 접점 변경 없이 시험 내부 helper만 변경했다.

## 지시서와 다른 점, 남은 것

없음. r1 커밋을 다시 쓰거나 rebase하지 않고 후속 커밋을 추가했다. 임시 변이는 복원했으며 제품 소스·매니페스트·lock diff는 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 기존 std·futures·hbs_rpc만 사용했고 외부 코드를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

없음. 실제 hilbench·AI 에이전트·장비를 실행하지 않았다. hilbench에 관한 새 형식이나 동작을 가정하지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T040 r2: D:\hbstudio-wt\coord\tasks\T040-test-wait-bounds\fix-r2.md를 읽고 수행
