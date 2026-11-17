# T090 r1 리뷰
- task: T090-debug-model | round: 1 | reviewed_commit: 03797bbfb2dfbd7ac80cabb582627a2bca978d1c
- main_at_review: 826a5f788f689d53fc915352876d7f3101b80340 | merge_tree: d40fab511796de799491fd8b374c5f7fd2d29368 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(05:57, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 05:57:36에 여유 commit 11.5 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 지시서의 기준과 같은 826a5f7이다.
   - `merge --no-ff --no-edit 03797bb`. 충돌은 없다. 시험 병합 커밋은 `c4da848`, 트리는 `d40fab51`이다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 826a5f7`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개(구조·의존 방향 검사 통과)
     - Paths 13개 승인
     - 통과한 시험 1097개
     - 05:57:37~06:03:01, 최소 여유 commit 7.2 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 대역을 띄우고 실행 상태 파일을 쓴다.

   | 맥락 | 권한 | `hbs_project` 단위 / 계약 |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 213 / 4 ok(06:05:37~06:05:52) |

5. **바뀐 경로**: 13개(+2564/−25)
   - `hbs_project`: `src\run\{debug,debug_bridge,backend,codec,authoring,mod,tests}.rs`, `src\run\tests\{debug_tests,double_contract}.rs`, `fixtures\live_run.rs`
   - `docs\interfaces\hbs_project.md` 16절
   - `Cargo.toml`에 `hbs_debug` 한 줄과 그 lock 연결이 있다. 지시서가 허락한 것이다.
   - `hbs_debug`·`hbs_hilbench`·대역은 바뀌지 않았다(결정 1).

## 지시서의 결정(골라 본 것)

- **결정 2: 사용 가능 여부**
  - `debug_support`는 다음을 각각의 이유로 돌려준다: 지식 없음, 연결 안 됨, 실행 파일이 다름(둘 다 담는다), T087의 판정(그 상세 이유 그대로).
  - 지식이나 연결이 바뀔 때 다시 판정한다. capabilities를 따로 조회하지 않는다.
- **결정 3·3-1: 시작과 옮기기**
  - 옮기는 코드는 `run\debug_bridge.rs` 한 곳이다.
  - 번호는 `Number::from_token`으로 옮긴다. 실패하면 `TranslationError`(필드와 원래 토큰)로 그 관측을 넣지 않는다. 0으로 바꾸지 않는다.
  - 이벤트의 슬롯은 `tc`·`sequence`가 둘 다 유효할 때만이다.
  - 실행 상태 파일은 판 3으로 쓴다(처음 보낸 breakpoint와 진입 정지를 intent부터 보관한다). 판 1·2는 이전대로 읽고, 모르는 판은 거절한다.
- **결정 4: 관측의 시점**
  - 이벤트는 조회의 `last_event_seq`가 세션의 `after_seq()`보다 클 때만 묻는다. `after_seq`는 세션의 값을 그대로 보낸다. `wait_ms`·`limit`은 보내지 않는다.
  - 이벤트의 실패·거절, 또는 세션이 묶음을 거절하면 `events_stopped`로 그 실행의 이벤트 읽기를 멈춘다. 반복하지 않고 상태 조회는 계속한다.
  - terminal이면 `observe_terminal`에 status와 data 원문을 넣고, 그때 남은 이벤트를 한 번 더 읽는다.
- **결정 6: 제어**
  - 세션의 `execute`가 낸 요청만 `bridge::control`로 옮겨 한 번 보낸다.
  - 클라이언트가 보내기를 거절하면 그 요청을 세션에 결과 불명으로 넣고 오류를 보인다. 다시 보내지 않는다.
  - 결과는 `RequestId`로 세션에 넣는다. stop은 기존 취소다.
- **결정 9**: 접점 2 문서 16절에 사용 가능 여부, 시작과 실행 복사본, 조회·이벤트·terminal, 제어와 breakpoint, 스냅샷·재연결·비용이 있다. 가정 금지에 8개 항목이 있다.

## 변이 시험

`cargo test -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(06:03:21~06:05:12. 시작 전 같은 확인을 다시 했다: 여유 commit 11.9 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다. 남은 시험 폴더는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| D1 | 새 이벤트 순번이 없어도 이벤트를 물음 | 잡힘: 시험 셋(`gpui_service_publishes_live_state_on_executor_time_without_idle_polling` 포함) |
| D2 | 이벤트 읽기를 멈춘 뒤에도 다시 물음 | 잡힘: `rejected_event_batch_stops_only_events_and_bad_slot_tokens_stay_raw` |
| D3 | 지식의 실행 파일과 연결한 실행 파일이 달라도 그 이유를 내지 않음 | 잡힘: `support_preserves_each_reason_and_document_start_requirements` |
| D4 | terminal을 세션에 넣지 않음 | 잡힘: 단위 시험과 대역 계약 시험 |
| D7 | 읽을 수 없는 번호를 0으로 | 잡힘: `invalid_number_rejects_whole_snapshot_and_preserves_cause` |

## 결함

없음.

## 관찰

1. **R3: hilbench의 JSON 키 글자가 `hbs_project`에 있다.**
   - `run\debug_bridge.rs`의 `event`가 이벤트의 `fields`에서 `"tc"`·`"sequence"`를 글자로 찾는다. T087의 `DebugEvent.fields`는 wire 키 이름을 열쇠로 하는 표이므로, 이 두 글자는 hilbench의 JSON 필드 이름이다.
   - 지시서 결정 3-1("fields의 tc·sequence")대로이고, `hbs_hilbench`는 이 작업에서 바꿀 수 없었다.
   - 그러나 규칙 3은 그 글자를 `hbs_hilbench`의 한 모듈에 둔다. 키 이름이 바뀌면 `hbs_project`의 슬롯이 조용히 None이 된다. T087 쪽에서 이벤트의 슬롯을 타입으로 내주는 후속 작업이 필요하다.
2. **대역 계약 시험의 결합.**
   - `run\tests\double_contract.rs`는 대역 패키지의 `tests\support\*.rs`를 `#[path]`로 가져오고, 이미 빌드된 `target\debug\hbs_hilbench_double.exe`를 복사해 쓴다. Cargo 의존은 없으므로 R6 검사는 통과한다.
   - 다만 `cargo test -p hbs_project`만 돌리면 대역 실행 파일이 없거나 옛 빌드일 수 있다. gate(워크스페이스 전체)에서는 문제가 없다.
3. terminal 뒤의 이벤트는 한 번만 더 읽는다. `more`가 참이면 나머지 쪽은 읽지 않는다(16절의 가정 금지에 적혀 있다). 지시서 결정 4대로다.
