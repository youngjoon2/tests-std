# GATE-TEST 보고 (에이전트가 파일을 쓰지 못해 주도 세션이 마지막 메시지에서 옮김)
- rev: 25 | package: GATE-TEST | status: done
- branch: pkg/GATE-TEST | commit: 489a9e37a661a56c5527d089622c12f179ae7701 | gate: PASS

## 변경 요약
- `hbs_cli`: 시험의 심장박동이 `engine.shutdown`에서 멈춘다(제품의 `end_session`과 같은 차례). 요청을 보내고 답을 기다리는 고리 일곱 벌을 `support/lease.rs`의 `Lease::call` 하나로 모았다.
- `hbs_simhost`: 재생은 `shutdown`의 답 뒤에 시뮬레이터의 끝을 기다려 받는다(`Live::settled`). 그 앞의 끝과 남은 메시지는 실패다.
- `hbs_testkit`: `Unread`는 트리를 거둔 다음에 stdin을 닫고 stdout을 읽는다. 계약 문서 14절을 맞췄다.
- `Cargo.toml`: dev에서 외부 크레이트만 opt-level 1. 제품 코드는 바꾸지 않았다.

## 수용 기준별 근거
1. `hbs_cli` `support::lease::tests`: `a_heartbeat_due_after_the_engine_answered_shutdown_and_ended_is_not_sent`, `an_engine_that_ends_before_it_answered_shutdown_fails_the_case`, `a_refused_shutdown_keeps_the_heartbeats`.
2. `hbs_simhost` `bundle_b`: `an_end_that_came_after_the_answer_to_shutdown_is_the_end_of_the_session`, `an_end_without_shutdown_and_a_message_left_at_shutdown_fail_the_replay`.
3. `hbs_testkit` `unread::tests::a_program_past_its_case_limit_is_still_held_when_it_is_reaped`: 거두기 바로 앞에 프로그램이 더 말할 틈(1초)을 준다.
4. 고친 동작만 되돌리면 새 시험이 실패한다. 지연을 넣으면 앞은 `hbs_cli` 고른 11개 모두, `bundle_b` 11개 중 9개, `hbs_testkit`의 기존 시험이 실패하고 뒤는 통과한다(한 번씩). 약해지지 않았는지 본 변이 일곱도 모두 잡혔다.
5. `hbstudio` 시험 507개: 124.0, 144.3초 → 47.2, 44.7초(gate 안 58.5초). 외부 크레이트를 지운 뒤 다시 짓기 128.8 → 252.1초. 외부 산출물 1.5 → 1.4 GiB, `target\debug` 24.45 → 24.81 GiB. g2, `-j 4`.
6. `#[test]` 7개가 늘고 준 것 없음. `#[ignore]` 늘지 않음.
7. 핵심 gate PASS(907초, 그 가운데 `hbs_cli` 통합 시험 247.8초).

## 설계 결정과 이유
- 심장박동의 실패를 넘기지 않고 `shutdown`부터 아예 보내지 않는다(진짜 끊김을 숨기지 않으려고). 때가 된 심장박동은 `shutdown` 바로 앞에 보낸다.
- 재생은 끝을 기다린다: `shutdown` 뒤 스스로 끝나는 것은 계약이다(`hbs_sim.md` 23절). `finish`와 `abort`가 같은 함수 `end`를 지나고 stdin도 거둔 뒤에 닫는다.

## 계약과 다른 점, 남은 것
- `tools/README.md`의 「Artifact policy」가 낡았다(지시대로 고치지 않음).
- opt-level 1의 시험은 핵심 gate가 고른 크레이트에서만 돌았다(`hbs_bench`, `hbs_cli`, `hbs_link`, `hbs_simhost`, `hbs_testkit`, `hbstudio`). 나머지는 전체 gate가 처음 본다.
- 절차 어긋남: `cargo metadata --offline`을 토큰 스크립트 없이 한 번 불렀다(빌드하지 않는 명령).

## 의존성과 lock 변경
없음. 뿌리 `Cargo.toml`은 dev 프로필만.

## 리드에게 요청
1. `tools/README.md` 「Artifact policy」. 2. 병합하면 worktree마다 외부 크레이트를 한 번 다시 짓는다.