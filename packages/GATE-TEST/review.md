# GATE-TEST 검토
- reviewed_commit: 489a9e37a661a56c5527d089622c12f179ae7701 | base: 4ee0bcaa47f83275886884f5a05f8d7dccb32f24 | verdict: PASS

## 수행한 검증
- 지시, 범위, 보고, GATE-DIAG 진단을 읽고 base부터 커밋까지의 차이(14개 파일)를 끝까지 읽었다. cargo와 gate는 돌리지 않았다. 아래는 모두 코드로 본 것이다.
- 고친 시험이 기대는 쪽을 대조했다: `hbs_rpc`의 끝 사건과 `wait`/`reap_within`/`close_stdin`의 차례(`rpc.rs`, `queue.rs`), 대역 `hbs-peer`의 `aside`·`exit`·`hold`(`hbs_testkit/src/main.rs`), `hbs_testkit`의 거두기(`job.rs`), `hbs_station`의 `end_session`, 계약 `hbs_cli.md` 22.5절과 `hbs_sim.md` 23절.
- 범위: 바뀐 파일은 모두 `scope.txt` 안이고 보호 경로는 `Cargo.toml`뿐이다. 제품 코드는 바뀌지 않았다. private 값, 새 설정, `allow`, 재시도, 한도 늘림은 없다. 더한 `#[test]` 7, 뺀 것 0, `#[ignore]` 변화 없음.

**초점: 진짜 고장을 여전히 잡는가**

| 고장 | 지금 잡는 자리 |
|---|---|
| `hbs_cli`: `shutdown` 앞의 끊김 | `Lease::keep`의 `notify().unwrap()`과 `ask`의 `request().unwrap()`. 그대로다 |
| `hbs_cli`: `shutdown`을 받고 답 없이 끝남 | `answer`의 `unwrap`(`NoResponse(StdoutClosed)`). 심장박동이 멈춰도 답의 미래가 실패한다 |
| `hbs_cli`: `shutdown`에 답하지 않고 남음 | `call`이 한도에서 `None`, 일곱 호출자가 모두 panic. 한도는 앞과 같다 |
| `hbs_cli`: 거부된 `shutdown`(`busy`) 뒤의 임대 | `closing`이 풀려 심장박동이 이어진다. 풀리지 않으면 실행이 임대를 잃는다 |
| `hbs_simhost`: `shutdown` 없는 끝 | `shut_down`이 거짓이라 `Ended`가 `other`에서 panic |
| `hbs_simhost`: `shutdown` 뒤 남은 메시지 | 끝까지 읽으며 메시지마다 panic. 앞에는 그 순간 와 있던 것만 봤고 뒤에 온 것은 줄 수로만 걸렸다. 더 세졌다 |
| `hbs_simhost`: `shutdown`에 답하고 끝나지 않음 | `settled`가 stdin을 연 채 끝을 기다려 사례 한도에서 실패. 앞에는 `finish`가 stdin을 닫아 가려졌다. 더 세졌다 |
| `hbs_simhost`: 다른 이유의 끝(`Fault`), 0이 아닌 종료 코드 | `StdoutClosed`만 받는다. 코드는 재생을 부르는 시험이 모두 0으로 단언한다 |
| `hbs_testkit`: 끝나지 않는 프로그램, 남은 트리, 닫히지 않는 출력 | `finish_by`의 판정 차례와 문구가 그대로다 |

시험은 약해지지 않았다.

**새 시험이 잡을 변이**
- `a_heartbeat_due_after_…_is_not_sent`: `keep`에서 `closing` 갈래를 뺀다. 엔진의 끝을 기다리고 심장박동의 때를 손으로 당겨, 시간에 기대지 않는다.
- `an_engine_that_ends_before_it_answered_shutdown_…`: 끊긴 통로의 `notify` 오류를 삼킨다. 답 없는 끝을 답으로 본다.
- `a_refused_shutdown_keeps_the_heartbeats`: 거부 뒤 `closing`을 풀지 않는다. `shutdown` 앞의 때가 된 심장박동을 뺀다. `close_stdin`이 받은 쓰기를 다 흘려보내고 닫아 일지가 흔들리지 않는다.
- `an_end_that_came_after_the_answer_to_shutdown_…`: `Ended`를 받는 갈래를 뺀다. `wait`는 `Ended`가 사건 줄에 든 뒤에 풀리므로 결정적이다.
- `an_end_without_shutdown_and_a_message_left_…`: `Ended`를 언제나 받는다. `shutdown` 뒤를 보지 않는다.
- `a_program_past_its_case_limit_is_still_held_…`: `end`에서 stdout 읽기나 stdin 닫기를 거두기 앞으로 옮긴다.
- `held_program`은 위 시험이 띄우는 문 닫힌 프로그램이다(기존 관례).

## 수용 기준 대조
1. 충족. 새 시험 셋. 둘 다 사건으로 촉발한다.
2. 충족. 새 시험 둘.
3. 충족. 되돌림을 잡는 시험이 있다(F1은 그 한계).
4. 보고에 흔들림마다 앞뒤 결과가 있다. 앞의 코드가 새 시험에서 실패한다는 것은 코드로 맞다. 다시 돌려 보지는 않았다.
5. `Cargo.toml`은 맞다(`"*"`는 작업공간 밖 크레이트만, release는 그대로). 잰 값과 조건이 보고에 있다.
6. 충족.
7. 보고는 PASS. 원문을 확인하지 못했다(아래).

## 결함
F1 [경미] `crates/hbs_testkit/src/unread.rs` `a_program_past_its_case_limit_is_still_held_when_it_is_reaped`. `AGENTS.md` 12절(시간에 기대지 않는다).
   실패 방식: 거두기 앞에 stdout을 읽는 되돌림이 들어온 상태에서 부하로 프로그램이 1초(`CHANCE`) 안에 stderr에 말하지 못하면, 시험이 통과한다. 되돌림은 언제나 실패해야 하고, 주석은 "lost here every time"이라고 적는다. 거꾸로 멀쩡한 코드가 실패하는 일은 없어 gate를 흔들지 않는다. 통과할 때마다 실제 1초를 기다린다.

F2 [경미] `crates/hbs_testkit/src/unread.rs` `Unread::abort`, `docs/interfaces/hbs_testkit.md` 14절 5(「3과 4의 실패도 같은 차례다」). 더한 계약 문장을 보는 시험이 없다.
   실패 방식: `abort`가 `end` 앞에서 `self.input.take()`를 부르게 되돌리면(고치기 전의 차례), stdin을 기다리던 프로그램이 거두어지기 전에 EOF를 보고 더 말할 수 있다. 어느 시험도 실패하지 않는다. 새 시험은 `finish` 길만 지난다.

## 계약의 문제
- `tools/README.md`의 「Artifact policy」가 뿌리 `Cargo.toml`과 어긋난다: 조각에 `opt-level = 1`이 없고 "Optimization levels are unchanged, so tests behave as before"가 이제 거짓이다. 범위 밖이고 구현 에이전트가 지시대로 보고했다. 주도 세션의 몫이다.

## 확인하지 못한 것
- 핵심 gate의 PASS. 옮겨 적은 `report.md`에 「gate 출력」 절(`AGENTS.md` 8절의 5)이 없고 worktree에도 gate 기록이 남아 있지 않다.
- 기준 4의 앞뒤 실행과 변이 일곱, 기준 5의 시간과 크기. `target\gate\gt\`의 `before1/2.txt`, `after1/2.txt`는 0바이트라 원자료로 대 볼 수 없다.
- opt-level 1에서 핵심 gate가 고르지 않은 크레이트의 시험(보고도 적었다). 병합 뒤의 전체 gate가 처음 본다.

REVIEW GATE-TEST 489a9e37a661a56c5527d089622c12f179ae7701 verdict=PASS
