# LOAD-11 검토
- reviewed_commit: caaf0c287a34b9239936807ca9bf1cd4368dde26 | base: 276e20c8487153fefe8ba2d4aadb54d275a8a636 | verdict: 수정 필요

## 수행한 검증

- `brief.md`, `scope.txt`, `report.md`(주도 세션이 옮긴 것)를 읽었다. `git diff 276e20c8...caaf0c287`(6 파일)을 끝까지 읽었다. 커밋 하나, 작업 트리 깨끗함, 바뀐 경로 6개는 모두 `scope.txt`의 `path` 안이다(보호 경로 없음, `Cargo.lock`·`vendor/` 변화 없음).
- 멈춤의 원인 주장을 vendored 코드로 대조했다: `vendor/scheduler-0.1.0/src/test_scheduler.rs`(`run`/`step_filtered`가 상태 잠금 아래에서 목록을 보고, 다른 스레드의 `schedule_background_with_priority`·`schedule_local`도 같은 잠금을 잡고 넣은 뒤 `unparked`를 세움, `park`의 15 s 강제 한도), `vendor/gpui-0.2.2/src/executor.rs`(`run_until_parked` = `scheduler.run()`). async-task의 깨움은 SCHEDULED를 먼저 세우고 그 뒤 schedule 함수를 부르므로, 그 사이에 온 다른 깨움은 흡수된다. 채널 스레드의 `give.send`(`operate/link.rs` `serve`의 `Order::NextEvent`)와 시험 스레드의 명령(`finish_operation` → `Command::Reply`)이 같은 일(`drive_with`)을 깨운다. 게다가 다른 스레드의 schedule은 스케줄러 상태 잠금을 기다릴 수 있어(시험 스레드가 `step_filtered`에서 잡고 있을 때) 창이 선점보다 넓다. 보고의 원인(기다리는 쪽: 시험 스레드의 동기 `ReadFile`, 오지 않는 깨움: 흡수된 시험의 깨움, 차례: 채널 스레드가 SCHEDULED를 세운 뒤 목록에 넣기 전에 `run_until_parked`가 끝남)은 코드와 맞는다.
- 증거 파일 `target/load11/`: `s1`~`s3`(고치기 전 바이너리, 부하 아래 75/96/96회 중 16/19/20 실패. 실패는 `busy`·`look`의 60 s 사례 한도와 `a_long_answer…`의 단언 `a whole line after the close`), `s4`(고친 `operate` 320회 0 실패), `s5`(`hbs_control_mcp` 소스 안 시험 200회 0), `s6`(통합 60회 0), `twenty.txt`(20회 모두 `exit=0`), `gate2.txt`(마지막 줄 `[gate] PASS (core: …)`, 범위 파일과 base 일치, 커밋 시각 14:10:01 직전).
- `hbs_control_mcp` 바뀐 닫기를 손으로 따라갔다: 잠금 순서(`write_line`: writer → state, `finish`: state 풀고 writer, `close_now`: state만. 거꾸로 잡는 곳 없음), 핸들 수명(`finish`만 핸들을 닫고 그 전에 같은 잠금 아래에서 `end`를 세움. `close_now`는 `end.is_none()`일 때만 취소하므로 닫힌 핸들 번호를 취소하지 않음. `Channel::open` 실패 경로에는 닫는 이가 없음), 취소된 쓰기의 결과(대기 분기와 완료 분기 모두 `ERROR_OPERATION_ABORTED` → `Done::Stopped` → `reply`의 `Ended(Closed)`), `reply_without_waiting`의 `close_now` 재호출, 서버 쪽 `server/link.rs`의 `begin`(곧바로 호출, 동작 그대로).
- cargo와 gate는 돌리지 않았다(지시대로).

## 수용 기준 대조

1. 원인과 근거: 충족. 위의 대조로 확인했다. 보고의 "메모리 계측" 자체는 파일로 남지 않아 보지 못했다.
2. 결정적 시험: 충족. `an_answer_whose_wake_comes_after_the_turn_reaches_the_waiting_guest`는 차례가 끝난 뒤 다른 스레드가 전경의 일을 깨우게 하므로, 손님의 읽기가 스케줄러의 하나뿐인 스레드를 막으면(옛 `Guest::read`) 답이 넘겨지지 않아 언제나 멈춘다(잡는 변이: 시험 스레드에서 막히는 손님 읽기). 정확히 같은 흡수 경합을 재현하지는 않고 "늦게 오는 깨움"으로 대신하지만 시험 주석이 그렇게 밝힌다. 제품 쪽 `host::tests::a_closer_ends_a_waiting_write_before_it_returns`는 아무도 세우지 않는 사건(`never`)을 기다리는 쓰기를 써서 쓰는 스레드가 반응하지 않는 상태를 고정한다(잡는 변이: 멈춤을 알리기만 하는 닫기 → 온전한 줄, 그리고 완료 분기의 `ABORTED`를 `Stopped`로 읽지 않는 것 → `stopped == false`). 고치기 전 확인 방법이 보고에 있다.
3. 스무 번: 보고에 요약이 있고 `twenty.txt`에 20회 `exit=0`이 있다(아래 「확인하지 못한 것」).
4. 핵심 gate PASS: `gate2.txt`로 확인.

## 결함

F1 [주요] `crates/hbs_assist/src/operate/link/tests.rs`의 `answers_taken_are_written_without_the_tasks_next_turn`(349~370줄). 목표 1·2(멈춤의 원인을 고친다)에서 찾은 원인이 같은 범위(`crates/hbs_assist/**`) 안에 그대로 남았다.
   실패 방식: `Started::serving`이 인사의 사건을 받은 직후, 일(`drive_with`)은 `Order::NextEvent`를 내고 양보하며 채널 스레드가 `give.send`로 그 일을 깨운다. 같은 때 시험 스레드가 `Command::Reply` 둘을 보내고(같은 일을 깨움) `cx.run_until_parked()` 뒤 시험 스레드에서 동기 `Guest::line()`(`File::read`)으로 기다린다. 채널 스레드의 깨움이 SCHEDULED를 세운 뒤 목록에 넣기 전(선점, 또는 스케줄러 상태 잠금을 기다리는 동안)에 `run_until_parked`가 빈 목록으로 돌아오면, 시험의 깨움은 흡수되어 두 답이 채널 스레드에 넘겨지지 않고 읽기는 끝나지 않는다. 관찰되는 것: 감독기의 사례 한도 60 s에서 `hbs_assist` lib 시험 실패(전체 gate의 실패 모양이 시험 이름만 달리해 되풀이됨). 기대: 경합의 차례와 무관하게 통과하거나, 이 시험의 성질(일의 다음 차례 없이 씀)을 지키면서 그 차례에서도 끝남. 보고는 이 시험을 「확인 안 함(멈춤 보고 없어 그대로)」로 적었고, 부하 시험(`s4`~`s6`)도 이 바이너리를 돌리지 않았다.

F2 [경미] `crates/hbs_control_mcp/src/host.rs` `Shared::write_line`의 `begin`(쓰기 호출을 상태 잠금 아래에서 끝을 다시 보고 시작)과 `close_now`의 잠금 아래 취소. 계약 문서에 새로 쓴 문장 「쓰기의 호출은 닫기가 잡는 잠금 아래에서 시작하므로 닫기 뒤에 시작하는 쓰기는 없다」를 지키는 코드다.
   실패 방식: `begin`을 끝을 보지 않고 곧바로 `Some(call())`로 바꾸거나 `cancel_calls`를 상태 잠금 밖으로 옮겨도 새 시험과 기존 시험 어느 것도 실패하지 않는다(`write_line` 앞머리의 끝 검사와 `stop` 사건이 결정적 시험의 경로를 덮는다). 그 경우 `write_line`의 앞머리 검사와 `WriteFile` 사이, 또는 덩어리 사이에 온 닫기 뒤에 파이프가 곧바로 받는 줄이 쓰일 수 있다. 기대: 계약 문장에 그것이 깨지면 실패하는 시험이 있거나, 시험이 없음을 보고가 밝힌다.

## 계약의 문제

- 범위 밖의 낡은 서술(보고가 이미 적음, 확인함): `docs/architecture/code-map/app.md` 405줄 「막히는 파이프 읽기를 쓰는 네 시험」(이제 다섯이고 `tests/operate.rs`에는 막히는 읽기가 없음), 407줄, `docs/process/handover.md`의 같은 서술. 주도 세션의 몫이다.
- `hbs_control_mcp`(규약 크레이트)의 닫기 동작이 강해졌다(취소를 닫기 안에서 함, 완료 분기의 `ABORTED`를 멈춤으로 읽음, 서버 쪽 `pipe.rs`에도 같이 적용). 공개 서명은 그대로이고 계약 문서 10절을 범위 안에서 고쳤다. 별도 검토가 필요한지는 보고의 요청 1대로 주도 세션이 정한다.

## 확인하지 못한 것

- `twenty.txt`에는 회차별 `exit=0`만 있고 돌린 명령(`.\tools\cargo.ps1 test -p hbs_assist --all-features --test operate`인지)과 시험 수·시간이 없다. 보고의 「5 tests, 0.06~0.29 s」는 파일로 대조하지 못했다.
- 보고가 말한 메모리 계측(실패한 `busy` 사례의 차례)은 파일로 남지 않아 보지 못했다. 원인은 vendored 스케줄러와 async-task의 동작으로 따로 대조했다.
- 원래 실패의 사례 폴더(`D:\hbstudio\target\testkit\case-28632-2`, `case-1896-3`)는 열지 않았다.
- `ERROR_OPERATION_ABORTED`가 앱의 닫기 말고 다른 원인으로 올 수 있는지(서버 쪽에서 멈춤으로 읽혀 「the server stopped its end of the pipe」로 보이는 경우)는 Windows 동작으로만 판단했고 시험으로 확인하지 않았다. 지금 코드에서 그 원인은 찾지 못했다.
- cargo와 gate를 돌리지 않았다.

REVIEW LOAD-11 caaf0c287a34b9239936807ca9bf1cd4368dde26 verdict=수정 필요
