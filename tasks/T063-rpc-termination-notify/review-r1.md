# T063 r1 리뷰
- task: T063-rpc-termination-notify | round: 1 | reviewed_commit: bf6ea0251b0c4be7c4edfa5cf6aafbff1a30f36d
- main_at_review: 5915b736ff95625beff24b3cf4f3724166d99652 | merge_tree: ab7b51f26fa4fbeb030f1000aca48aa22c7d865e | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 시험 병합은 T058 병합(2f99783) 전에 시작했다. 매니저의 안내대로 5915b73 위에서 판정한다.

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다.
   - `switch --detach 5915b73`, `merge --no-ff --no-edit bf6ea02`. 충돌은 없다. 시험 병합 커밋은 `53c119a`, 트리는 `ab7b51f2`다.
   - main의 gate 사본으로 돌렸다. 같은 PowerShell 호출 안에서 `env.ps1`이 `hbstudio env OK`를 냈다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 13개
     - Paths 19개 승인
     - 통과한 시험 710개
     - 15:50:26~15:52:54(149초), 최소 여유 commit 10.3 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
2. **바뀐 경로**: 19개(+891 −38). `hbs_rpc`(새 `termination.rs`, `rpc.rs`, `mcp`, 시험), `hbs_hilbench`(`session.rs`, `lib.rs`, 시험), `hbs_project`(`run/backend.rs`·`events.rs`·`mod.rs`·`tests.rs`), 접점 문서 셋이다. 매니페스트와 lock은 그대로다(`hbs_hilbench`의 `futures`는 쓰지 않았다).

## 물은 것: 사건 없이 stdout EOF만 기록된 종료도 관측자를 깨우는가

깨운다.

- **`hbs_rpc`**
  - `Core::end`가 처음 정한 이유를 저장한 직후 `TerminationNotice::publish`를 부른다. stdout EOF, 읽기·쓰기 실패, `QueueFull`, 소유자 해제가 모두 이 한 곳을 지난다.
  - `TerminationSignal`이 주는 것
    - 이유 검사와 waker 등록을 같은 잠금 아래에서 한다. 깨움은 잠금 밖에서 한다. 그래서 놓친 깨움이 없다.
    - 늦게 기다려도 바로 같은 이유를 받는다. 처음 이유만 남는다.
    - 복제는 각자의 등록을 쓰고, 해제는 자기 등록만 지운다.
  - 상태는 `Arc<Mutex<State>>`(이유와 약한 waker 목록)뿐이다. `Core`, 연결, 프로세스 소유자를 쥐지 않는다.
  - 새 스레드나 타이머는 없다.
  - `tests/transport/termination.rs::idle_stdout_termination_is_independent_of_events_and_reaping_for_both_policies`가 다음 상황을 만든다. 대기 요청이 없고, 사건을 소비하지 않고(그리고 `Events`를 놓은 경우에도), 자식과 stderr를 해제 장벽에 남긴 채 stdout만 닫는다(`Cooperative`와 `OwnedTree` 모두).
  - 그때 `StdoutClosed`가 오고, `end_reason()`과 같고, 아직 `Ended`와 `wait` 완료가 없다는 것을 단정한다.
- **`hbs_hilbench`**: `Session::termination()`이 `McpClient::termination()`을 거쳐 연결의 신호를 그대로 돌려준다. 해석이나 변환은 없다. 같은 상황을 세션의 test-only 상대로 시험한다.
- **`hbs_project`**
  - `Backend::connect`가 사건 스트림과 함께 종료 future를 넘긴다. `EventDriver`가 둘을 함께 구동하고, 신호가 오면 연결 상태만 `Disconnected(Transport(이유))`로 바꾼 뒤 기존 `RunChanges`를 깨운다.
  - 사건 소비는 계속된다.
  - 새 연결이 이미 대기 중이면, 옛 신호는 새 상태를 덮지 않는다(`attach`와 같은 잠금).
  - `run::tests::gpui_service_publishes_idle_termination_without_events_or_requests`가 T061의 진단 상황을 회귀 시험으로 둔다.
    - 포그라운드의 `Disconnected(Transport(StdoutClosed))`와 엔터티 알림을 단정한다.
    - job·기록·저장 바이트가 바뀌지 않는다는 것도 단정한다.
    - 시각을 보내지 않는다.

## 접점 10 4.10에 더한 것

보고서 "매니저에게 요청"의 제안 두 문장은 코드와 맞는다. 병합 뒤 넣을 것은 다음이다.

- 연결의 종료 이유가 처음 정해지면, 사건 스트림·자식 회수·대기 요청과 무관한 복제 가능한 종료 신호가 관측자를 깨운다.
- 그 값은 `end_reason`과 같다. 늦게 기다려도 같은 이유를 받는다. 한 관측자를 놓아도 다른 관측자에 영향이 없다.
- 신호는 연결·세션·프로세스의 소유를 늘리지 않는다. 폴링, 타이머, 새 스레드를 만들지 않는다.
- MCP 클라이언트와 hilbench 세션이 그대로 넘긴다.
- 가정 금지: 신호가 오면 프로세스가 끝났다, 신호 뒤에 `Ended`가 곧 온다, 신호가 오면 사건을 모두 받았다.

세 접점 문서에는 이미 들어 있다. `hbs_rpc.md` 28·42·48·190행, `hbs_hilbench.md` 191·201·203행, `hbs_project.md`의 머리말·7·9·10.6·10.7절에서 "남은 통지 한계"가 지워졌다.

## 변이 시험

`cargo test -p hbs_rpc -p hbs_hilbench -p hbs_project -j 4 --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(PowerShell 도구 직접, 15:53:17~15:58:15). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| Q1 | `Core::end`가 신호를 게시하지 않음 | 잡힘: `hbs_rpc` 통합 시험 셋, `hbs_hilbench` 세션 시험 둘. 시험 감독의 상한으로 끝났다 |
| Q2 | 이미 끝난 뒤의 관측자가 바로 받지 못함 | 잡힘: 위와 `termination::tests` 둘 |
| Q3 | 한 관측자를 놓으면 모든 등록을 지움 | 잡힘: `independent_waiters_late_waiters_and_dropped_waiters_keep_the_first_reason` |
| Q4 | 나중 이유가 처음 이유를 덮음 | 잡힘: 같은 시험 |
| Q5 | `EventDriver`가 신호를 보지 않음(T061 이전의 동작) | 잡힘: `gpui_service_publishes_idle_termination_without_events_or_requests`와 `run::events` 경계 시험 셋 |
| Q6 | 옛 신호가 새 연결의 상태를 덮음 | 잡힘: `old_termination_cannot_overwrite_new_attachment_while_polling` |

변이 실행이 남긴 실패 시험의 폴더(`target\rpc-tests`, `target\inspect-tests`의 `case-*` 10개, `t053-model-*` 하나. 15:53 뒤)는 확인한 뒤 지웠다.

## 결함

없음.

## 관찰

1. `EventDriver::poll_termination`은 신호를 받으면 `saw_end`를 참으로 둔다. 그래서 그 뒤 스트림이 끝날 때의 끊김 이유는 신호의 이유가 그대로 남는다. 둘 다 `Core::end`의 처음 이유이므로 지금은 같다. 뒤에 스트림 쪽 끝 이유를 따로 보이려는 변경이 있으면 이 순서를 함께 보아야 한다.
2. ACP 연결(`hbs_agent`)은 결정 9대로 신호를 쓰지 않는다. 대화의 "사용 가능" 표시를 화면에 붙일 때 같은 신호를 쓸 수 있다.
