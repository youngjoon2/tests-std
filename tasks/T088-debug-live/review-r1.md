# T088 r1 리뷰
- task: T088-debug-live | round: 1 | reviewed_commit: 58e0ce29474150b074aebda64cb96e7dac44d396
- main_at_review: ac510cf6b58291b7ff0364f3efb69ba510e1534a | merge_tree: fb2c167d83fc8e9058072fc5ba4cd795c41df4b7 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(04:27, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 04:27:19에 여유 commit 11.5 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 지시서의 기준과 같은 ac510cf다.
   - `merge --no-ff --no-edit 58e0ce2`. 충돌은 없다. 시험 병합 커밋은 `82f5239`, 트리는 `fb2c167d`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase ac510cf`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 9개 승인
     - 통과한 시험 1081개
     - 04:27:25~04:31:56, 최소 여유 commit 9.2 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **바뀐 경로**: 9개(+2011/−81). `crates\hbs_debug\**`와 `docs\interfaces\hbs_debug.md`뿐이다.
   - `hbs_debug\Cargo.toml`은 바뀌지 않았다. 일반 의존은 `hbs_plan`·`hbs_doc`이고, `hbs_hilbench`가 없다(결정 2).
   - 순수 계층이고 시험에 파일 IO가 없어, 두 번째 실행 맥락은 해당이 없다.
   - 기존 시험 파일은 바뀌지 않았다(`tests\` diff는 새 `live_contract.rs`뿐). 계획 재생 시험이 그대로 통과한다.

## 지시서의 결정

- **결정 2: 자기 타입과 번호**
  - 관측 입력(상태, 이벤트, terminal, 제어 결과)과 출력(`ControlRequest`)이 `hbs_debug`의 타입이다. 모르는 state·reason·kind·거절은 원문으로 보존한다.
  - `Number`는 받은 10진 토큰을 그대로 둔다(앞자리 0 거절, u64 한도 없음). 정지 순번은 비교와 복사만 하고 산술이 없다. `successor`는 이벤트 커서에만 쓴다.
- **결정 4: 위치**: 정지면 재개 슬롯, 실행 중이면 마지막 `slot_started` / 슬롯 사이 / 위치 모름, 끝이면 terminal 원문이다. 근거(`LiveEvidence`)가 붙고, 명령 위치는 만들지 않는다.
- **결정 5: 한 번만**
  - 진행 요청(continue·step)을 내면 그 정지 순번이 `last_progress_pause`가 된다. 그 순번 이하의 정지에서는 다시 낼 수 없다(`PauseAlreadyUsed`). 수락 뒤라도 같은 정지의 재관측이면 그렇다.
  - 결과를 기다리는 동안(`ControlPending`), 결과 불명(`OutcomeUnknown`), `stale_pause`(`StalePause`)는 다음 관측으로 진행이 확인될 때까지 막는다.
  - Pause는 다음 관측 전까지 `PauseRequested`로 한 번이다.
  - step in은 늘 `SlotBoundaryOnly`, stop은 `CancelThroughModel`이다.
  - 가능 여부 조회는 상태를 바꾸지 않는다.
- **결정 6: breakpoint**
  - 슬롯 키 집합을 받아 실행 계획의 슬롯이면 슬롯 경계로, 아니면 "실행 복사본에 없는 슬롯"으로 해소한다. 미해소 키도 보낸다.
  - 받은 `verified`와, 보낸 목록·받은 목록의 차이를 따로 보인다.
- **결정 7: 이벤트**
  - 응답 사이의 이음을 검사한다. 앞 응답의 마지막 다음이 아니거나 겹치면, 그 묶음 전체를 커서와 기록을 바꾸지 않고 거절한다.
  - 보관은 `LIVE_EVENT_LIMIT`개이고 버린 수를 센다.
- **결정 8**: 정지 경과와 한도, `t_ms`는 받은 값이다. 세션은 시계를 읽지 않는다.
- **기준 8**: 접점 8 문서의 live 절에 입출력 타입, 묶임, 위치, 조작 표, 한 번만의 규칙, breakpoint, 이벤트, 가정 금지가 있다. 가정 금지에는 수락 = 슬롯 완료가 아님, 경계 정지의 판정 영향, 이벤트 순서의 미검증, `source_line` ≠ 행, 가까운 슬롯으로 바꾸지 않음, 대역 통과 ≠ 연동이 든다.

## 변이 시험

`cargo test -p hbs_debug -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(04:32:17~04:33:01. 시작 전 같은 확인을 다시 했다: 여유 commit 11.5 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| H1 | 쓴 정지 순번에서 다시 진행 요청 | 잡힘: 시험 둘(`all_rejections_keep_raw_details_and_never_reuse_the_same_pause` 포함) |
| H2 | 결과 불명이 막지 않음 | 잡힘: `unknown_result_and_stale_pause_require_observation_not_retransmission` |
| H3 | `stale_pause` 거절이 막지 않음 | 잡힘: 같은 시험 |
| H4 | 응답 사이의 이벤트 빠짐을 받음 | 잡힘: `event_batches_join_exactly_and_reject_gaps_duplicates_and_bad_tails_atomically` |
| H5 | 정지 순번이 줄어든 관측을 받음 | 잡힘: `wrong_job_and_regressing_snapshots_do_not_mutate_the_session` |
| H6 | 예약된 pause가 있어도 다시 pause | 잡힘: `pause_is_a_request_and_pending_unknown_or_missing_stop_is_visible` |
| H9 | 버린 이벤트 수를 세지 않음 | 잡힘: `retention_is_bounded_counts_evictions_and_keeps_position_evidence` |

## 결함

없음.
