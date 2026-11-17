# T087 r1 리뷰
- task: T087-debug-client | round: 1 | reviewed_commit: ec56490b3f8e79153e018abd77ae26115135997b
- main_at_review: 5db22906246555e1136d02494b958362ab3563a2 | merge_tree: 7ec66927baad0772b21efdfecbe9cb4275cb7b5c | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(03:47, START 보냄).
- 독립성: 지시서는 reviewer-hbstudio-1이 썼다. 저는 그 배경인 나눔 제안(조율 폴더 `notes\drafts\M7-debug-split.md`)을 썼다. 지시서의 초안이 아니므로 리뷰했다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 03:48:10에 여유 commit 11.8 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 지시서의 기준과 같은 5db2290이다(HC-231~235 포함).
   - `merge --no-ff --no-edit ec56490`. 충돌은 없다. 시험 병합 커밋은 `aad4876`, 트리는 `7ec66927`이다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 5db2290`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개(구조 검사 포함)
     - Paths 20개 승인
     - 통과한 시험 1060개
     - 03:48:11~03:53:24, 최소 여유 commit 7.8 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 계약 시험이 대역 실행 파일을 복사해 띄운다.

   | 맥락 | 권한 | `hbs_hilbench`·`hbs_hilbench_double` |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 149개 ok(04:05:52~04:07:25) |

5. **바뀐 경로**: 20개(+2838/−23)
   - `hbs_hilbench`: `src\{debug,debug_tests,error,job,lib,session,wire}.rs`, `tests\debug_decode.rs`, `fixtures\debug-*`
   - `hbs_hilbench_double`: `src\{debug,job,main,mcp,mcp_responses,responses}.rs`, `tests\debug_contract.rs`, `README.md`
   - `docs\interfaces\hbs_hilbench.md`
   - 매니페스트와 lock은 바뀌지 않았다. `hbs_debug`·`hbs_project`·`hbs_rpc`는 바뀌지 않았다(결정 2).

## 지시서의 결정

- **결정 1·R3**: P1의 wire 글자(`debug_control`, `pause_seq`, `pause_on_entry`, `breakpoints`, `after_seq`, `slot_start`, `pending_stop`, `max_pause_ms`, 거절 code)는 `hbs_hilbench\src\wire.rs`에만 있다.
- **결정 3: 사용 가능 판정**(HC-231)
  - `debug_availability`가 다음을 각각 다른 이유로 낸다: capability 없음, 형태 오류(정수가 아닌 `schema` 등), 모르는 `schema`, `slot_start` 없음, `mock` 없음, 세션 미준비, 그리고 도구마다의 없음·중복·속성 부족.
  - 원문 capability를 함께 보존한다.
- **결정 4·5: 시작과 제어**
  - `start_debug_mock`은 `start_mock`과 같은 경로 검사를 거쳐 `debug` 객체를 한 번 보낸다.
  - 제어 넷(`debug_control`)과 이벤트는 호출 하나에 큐 한 번이다. 결과는 받아들여짐 / 거절(이름 있는 넷, 그 밖은 `Other`와 code·message 원문) / 결과 불명이다.
  - 결과 불명 뒤 재시도는 없다. 확인은 호출자의 `get_job`이다.
  - 정식 `start_mock`의 arguments에는 `debug`가 없다.
- **결정 6·7: 조회와 이벤트**
  - 모르는 `state`·`reason`·`kind`는 원문이다. `paused_ms`·`max_pause_ms`는 받은 값이다.
  - 이벤트 `seq`가 앞 값의 다음이 아니면(빠짐·중복·거꾸로) 그 응답 전체가 `EventSequenceGap` 형태 오류다. `source_line`은 원문 JSON이다. 타이머·반복이 없다.
- **결정 8: 대역**
  - 대역의 `src`는 `hbs_hilbench::`를 쓰지 않는다(R6, gate 구조 검사 통과).
  - 시계를 읽지 않고 sleep하지 않는다(`wait_ms`는 확인만 한다). 프로세스를 띄우지 않는다.
  - README에 가짜 슬롯 목록, 상태 기계의 차례, 주입 시나리오의 표가 있다.
- **기준 11**: 접점 7 문서의 P1 절에 지시서가 요구한 가정 금지 넷(대역의 정지·이벤트 = 실제 동작, `paused_ms` = 지금까지의 경과, `t_ms` = TIMING 시계, `source_line` = 원문 행)이 있다.

## 변이 시험

`cargo test -p hbs_hilbench -p hbs_hilbench_double -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(03:53:45~04:05:30. 시작 전 같은 확인을 다시 했다: 여유 commit 11.9 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다. 실패한 시험이 남긴 시험 폴더는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| P1 | `modes`에 `mock`이 없어도 사용 가능 | 잡힘: `capability_failures_are_distinct_and_preserve_raw` |
| P2 | `slot_start`가 없어도 사용 가능 | 잡힘: 같은 시험 |
| P3 | 모르는 `schema`도 사용 가능 | 잡힘: 같은 시험 |
| P4 | 이벤트 `seq`의 빠짐을 받음 | 잡힘: 해석 시험과 대역 주입 시험 |
| P5 | `stale_pause`를 이름 없는 거절로 | 잡힘: 해석 시험과 대역 주입 시험 |
| P6 | 제어를 두 번 보냄 | 잡힘: 시험 셋(`silent_control_is_enqueued_once_observable_by_get_and_unknown_on_eof`, 대역 차례 시험 포함) |
| P7 | 시작 도구의 `debug` 속성을 요구하지 않음 | 잡힘: `every_tool_must_be_unique_and_declares_sent_arguments` |

## 결함

없음.

## 관찰

1. 변이 한 번에 약 100초가 든다(대역 계약 시험이 대역 실행 파일을 띄운다). 변이 실행 뒤 review worktree의 `target\`에 시험 폴더(`debug contract-*`, `T048-supervisor-*`)가 남아 지웠다. 다음 리뷰에서도 정리가 필요하다.
