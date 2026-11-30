# FU3-ENG 검토
- reviewed_commit: d12dd140d5b0ae7144d378148334dad600fb5665 | base: b93b2d44f4ee6336de3b501f5992fcabe14b56dd | verdict: 수정 필요

> 주도 세션이 옮김: 검토 에이전트의 마지막 메시지에 든 본문이다(하위 에이전트는 조율 폴더에 쓰지 못한다).

## 수행한 검증
- `brief.md`, `common.md`, `scope.txt`, `report.md`를 읽었다. worktree에서 `git diff b93b2d44...d12dd140`의 48개 파일 3871줄을 끝까지 읽었다. 커밋은 하나이고, 메시지는 영어이며 귀속 줄이 없다. 작업 트리는 깨끗하다.
- 범위: 바뀐 파일은 모두 `scope.txt`의 `path` 줄 안에 있다. 보호 경로 변경은 없다.
- 값: private 값이 없다(시험 값은 `EXAMPLE…`과 scratch 폴더). CR 바이트가 없다.
- E1을 코드로 따라갔다.
  - `engine_control.rs`의 `serve`: `holds`, `Ending`, 반환 조건(`lost && active.is_none() && bench.is_none()`), `engine.shutdown` 거부(`Service::busy`).
  - `bench/service.rs`: `connected`가 Connect를 `submit`할 때 참이 되고, 작업자가 끝날 때와 `teardown`에서 거짓이 된다.
  - `bench/interactive.rs`의 `teardown`: `connected(false)`가 close 답보다 앞이다.
  - `bench/drive/live.rs`: `finish_run`의 접기 작업자, 그리고 기록 실패 때의 `connected_after`.
  - `main.rs`: `code as u8`로 4가 그대로 나간다.
- 앱 쪽을 확인했다.
  - `hbs_station`의 `end_session`, `shutdown`, `abandon_session`, `SessionEnd::message_in`.
  - `hbs_view_run`의 `launch.rs`: 시뮬레이션 실행 뒤 `end_session`. 벤치 연결이 있으면 시뮬레이션을 거부한다.
  - `hbstudio`의 `assembly_quit.rs`와 `assembly_bench.rs`(창 닫기 전 `bench.close`).
  - 코어 gate가 고르지 않은 크레이트(`hbs_station`, `hbs_view_run`, `hbstudio`)의 `Exited { code: 0 }` / `os_exit` 단언을 읽었다.
- E2를 확인했다.
  - `hbs_driver_std` `worker.rs`의 `execute`: `deadline = min(absolute, now + reply_timeout)`이라 200 ms 진단이 맞다.
  - `hbs_testkit`의 `wait_for_journal_line`: `NotFound`면 기다리고, 기한이 지나면 `TimedOut`이다.
  - heartbeat fixture가 LF로 끝난다.
- E3/E4는 `Fault::detail`이 base 바이트와 같은지 자리마다 대조했다: `values.rs`, `host.rs`, `process.rs`, `bind.rs`.
  - 적합성 쪽(`hbs_link/src/conformance/**`)과 `hbs_cli/src/packs/**`에 남은 `{:?}`를 훑었다.
  - 남은 것은 실행 호스트 detail(기록 바이트)뿐이다.
- E5/E6를 확인했다.
  - 옛 `ProtocolFault::Body` 글을 기대하는 시험이나 문서는 저장소 전체에 없다.
  - `PartProblem`, `Diagnostic`, `QuantityError`의 정의를 대조했다.
- cargo와 gate는 돌리지 않았다(지시대로).

## 수용 기준 대조
1. **J73의 다섯 경우: 충족.**
   - 실행 없는 eof → 0: `control::the_end_of_the_input_with_no_run_held_ends_the_engine_with_0`(악수 뒤, 실행 뒤)와 `real::the_apps_close_after_a_run_ends_the_real_engine_with_0`.
   - 실행 중 eof → 2: `lost_control`의 EOF 두 시험, `real_debug_eof_while_held…`.
   - 실행 없는 heartbeat → 2: `idle_heartbeat_loss_drives_the_full_saved_plan…`. 심장박동은 쥔 것이 있을 때만 재므로 열린 벤치가 있어야만 닿는다.
   - 실행 중 heartbeat → 2: `a_missing_heartbeat_safes_with_its_own_recorded_reason`.
   - 확인되지 않은 끝 → 4: `exchange_faults`의 Body+ControlEof, rehearsal의 stalled와 lost heartbeat.
   - 판단의 표는 `ending_tests`가 본다.
2. **충족.**
   - `hbs_cli.md` 22.4절과 22.5절에 J73과 경계가 적혀 있다.
   - 정상 닫기 시험이 있다.
   - 문서의 사실 오류 하나가 있다(F7).
3. **명시한 두 시험은 충족.**
   - recovery는 `patient_driver` 뒤 상대의 답과 엔진의 답, 프로세스의 끝으로 정해진다. 남는 실시간 한도는 제품 호출 기한 5 s다.
   - crash는 대본 줄을 기다리며 심장박동을 보낸다. 무엇을 기다리는지 보고에 적혀 있다.
   - 다만 같은 꾸러미가 새 경합 단언을 하나 들였다(F1). 같은 꼴 목록에도 빠진 것이 있다(F3).
4. **충족.**
   - 한국어: 기본 언어 작업자. 영어: `presentation::select`로 고른 작업자.
   - base 바이트: `values.rs`의 공유 고장 셋.
   - `PackProcess` 쪽 detail 바이트는 시험이 고정하지 않는다(F6).
5. **시험이 있다**: `words::tests`, 쌍둥이 비교, `CompletionError::words`, 매니페스트 둘. 적합성 실패 글을 바꾼 자리 대부분은 시험이 고정하지 않는다(F6).
6. **충족.** `detail_in`이 `WireError::message_in`을 쓰고, 다섯 갈래를 두 언어로 시험한다.
7. **보고의 gate는 PASS.**
   - 재실행하지 않았다.
   - 코어 gate는 `hbs_engine_client`에 의존하는 크레이트(`hbs_station`, `hbs_view_run`, `hbstudio`)를 고르지 않았다.

## 결함
F1 [주요] `crates/hbs_cli/tests/bench_run/interactive/callback_faults.rs`의 `exercise`, fault `"record"`(`an_unwritable_host_record_refuses_the_annotation_before_pack_success`). 끝 코드 단언이 스레드 순서에 기댄다. `AGENTS.md` 12절(프로세스 시험은 사건으로 촉발)과 brief E2의 목표를 어긴다.
   - 실패 방식:
     - 이 사례는 `run.jsonl`을 잠가 기록이 실패한다. 그러면 `drive/live.rs`에서 `failure`가 `Some`이라 `connected_after`가 거짓이고, 벤치 세션이 스스로 닫힌다.
     - `run.finished`는 `finish_run`이 띄운 접기 작업자가 보낸다. `mail.connected(false)`는 그 뒤 `close_bound`, `equipment.finish`, `teardown`을 지나서야 선다.
     - 시험은 `run.finished`를 읽자마자 입력을 닫는다(`client.child.finish()`).
     - 엔진이 EOF를 `connected(false)`보다 먼저 보면 2, 나중에 보면 0이다. 부하와 스케줄에 따라 갈린다. 시험은 `LOST_WHILE_HELD`(2)만 받는다.
     - 기대: 판정이 관찰한 사건으로 정해진다. 같은 구조인 `debug_faults`의 `record`·`manual_record`와 `manual`의 `record_*`는 `until_closed` 뒤 0으로 정했다. 이 사례는 빠졌다. `hbs_cli.md`의 「끝 코드의 경합」 목록에도 없다.

F2 [경미] `engine_control.rs`의 `serve`에서 `Ready::Bench(Update::Ended(Err))` → `return Err(failure(e))`와 `service.join()?`. 끝 코드가 `Ending`을 거치지 않는다. 설계 7장과 J73의 「4는 다른 코드보다 먼저」에 어긋난다.
   - 실패 방식: 제어 상실이 끊은 벤치 실행의 `run.finished`가 4로 처리된 뒤 벤치 작업자가 `Err`로 끝나면, 엔진의 끝 코드는 `CliError::Control`의 2다. 기대는 4다.
   - 이 길은 내부 실패(진단 큐, 작업자 join)에서만 닿는 가장자리다.

F3 [경미] 같은 꼴의 부하 민감 시험이 목록에도 고침에도 빠졌다(brief E2 「같은 꼴… 이름을 적는다」).
   - `tests/gate/rehearsal.rs`의 `exercise`: "Holding"이나 `run.finished`까지 심장박동을 보내지 않는다.
     - 부하로 3 s 임대가 먼저 끝나면 stalled 사례는 기록 사유가 `Eof`가 아니라 `HeartbeatExpired`가 되어 실패한다.
     - closed 사례(`a_refused_product_plan_send…`)는 J73 뒤로 끝 코드가 0이 아니라 2나 4가 된다.
   - 새 시험 `control::the_end_of_the_input_with_no_run_held…`와 `real::the_apps_close_after_a_run…`도 사건 없는 500 ms가 지나야만 심장박동을 보낸다.
     - 진행 사건이 500 ms 안쪽 간격으로 3 s 넘게 이어지면 임대가 끝나 0이 2가 된다.
     - `hbs_engine_client`는 credit을 스스로 보내므로 진행이 계속 흐를 수 있다.

F4 [경미] `crates/hbs_link/src/words.rs`. 중복 구현(`AGENTS.md` 10절)이고, 같은 사실의 낱말이 갈린다.
   - 실패 방식:
     - `rpc_error`와 `end_reason_in`은 `hbs_engine_client/src/types.rs`의 `rpc_detail`과 EndReason 글을 다시 짓는다. UTF-8이 아닌 발췌의 꼴도 다르다: ` · ff 01` 대 ` ff 01`.
     - 같은 `hbs_cli` 콘솔 안에서도 갈린다.
       - `engine_control.rs`: `Input closed`/`입력 닫힘`, `생략된 메시지 / 오류`.
       - `hbs pack test`(`words.rs`): `Standard input closed`/`표준 입력이 닫힘`, `버린 메시지 / 형식 위반`.
     - 한 곳에서 짓는 길(예: `hbs_rpc`로 옮기기)에 대한 리드 요청이 보고에 없다.

F5 [경미] `crates/hbs_driver_std/src/load.rs`의 `findings`·`unlisted`, `words.rs`의 `quantity_fault_in`. 앞의 `Debug` 꼴에 있던 사실이 빠진다(정직성 2 「원문과 함께」). E6가 요구한 매니페스트 읽기 밖의 변경이다.
   - 실패 방식:
     - 디코더 발견은 `message`만 남고 `kind` 철자와 `range`(바이트 자리)가 빠진다.
     - `PartProblem::NotToml`은 `range`가 빠진다.
     - `QuantityError::DimensionMismatch`는 두 차원, `Number`는 수의 오류가 빠진다.
     - 기대: 사람이 읽는 꼴로 바꾸되, 어디서 무엇이 틀렸는지 원문의 사실은 남는다.

F6 [경미] 시험이 고정하지 않는 변경. 아래 가운데 어느 자리가 앞의 꼴로 돌아가도 모든 시험이 통과한다.
   - `hbs_link/src/command/process.rs`의 `Fault::detail` 바이트. 실행 호스트가 기록에 주는 것이다: `transport`의 `to_string()`, `{reason:?}`, `{e:?}`.
   - `value_fault_in`, `quantity_fault_in`의 글.
   - 적합성 쪽 호출 자리: `observations.rs`, `declarations.rs`, `runner/calls.rs`, `runner/streams.rs`, `runner/opening.rs`, `connection.rs`.
   - 예: `process.rs`의 `transport()`가 detail로 `words::rpc_error`를 주게 바뀌면 기록 바이트가 달라지는데, 어느 시험도 실패하지 않는다.

F7 [경미] 계약 글의 사실.
   - `hbs_cli.md` 22.5절 「엔진 모드의 종료 코드」의 머리 문장이 그대로 「실행의 결과는 기록과 `run.finished`에 있다(종료 코드가 아니다)」다. 바로 아래 새 4 줄(끊긴 실행의 4가 엔진 코드)과 어긋난다.
   - `hbs_engine_client.md`의 「꾸러미 FU3-ENG」와 새 시험의 문서 주석은 「실행 모델은 `run.finished`를 받은 뒤 입력을 닫는다(`hbs_runs`)」라고 한다.
     - `hbs_runs`에는 그런 닫기가 없다.
     - 앱의 시뮬레이션 실행 끝은 `hbs_view_run`의 `launch.rs` → `Station::end_session` → `engine.shutdown` → 답 뒤 `close`다.
     - 입력만 닫는 길은 `abandon_session`(끝내기)과 `Drop`이다.

F8 [경미] 문서 형태와 「문서에 고칠 것」.
   - `hbs_cli.md`, `hbs_driver_std.md`, `hbs_engine_client.md`, `hbs_link.md`의 끝 줄바꿈이 사라졌다. base에는 있었다.
   - `hbs_files.md`의 「꾸러미 FU-LIM」 기록 바이트 항목이 아직 `hbs_driver_std` `load.rs`의 `manifest read: {e:?}` `Debug` 꼴을 현재 사실로 적는다. 보고의 「문서에 고칠 것」에 빠졌다.
   - 보고의 「recovery 넷」은 셋이다. 넷째(`a_channel_the_engine_cannot_reach…`)는 드라이버를 쓰지 않는다.

## 계약의 문제
- **경계.** 「진행 중인 실행」을 열린 벤치 연결(열기 중 포함)까지 넓혔다. J73 글의 「진행 중인 실행이 없을 때의 eof는 0」보다 넓다. brief가 허용한 안전 쪽 결정이고 계약에 「FU3-ENG가 정함」으로 적었다. 주도 세션의 확정이 필요하다(보고 요청 2).
- **유휴 벤치의 미확인 끝.** 제어 상실로 끝난 유휴 열린 벤치의 미확인 안전화는 4가 아니라 2다(보고 요청 1).
- **`output_failed`·`protocol_fault`의 4.** J73은 이 둘을 「지금대로 2」라 했다. 구현은 끊긴 실행의 접힌 코드가 4면 4다(4 우선). `hbs_cli.md`에는 「(실행이 끊겨 4면 4)」로 적었지만, 보고의 「계약과 다른 점」에는 없다. 해석의 확정이 필요하다.

## 확인하지 못한 것
- cargo와 gate를 돌리지 않았다. F1의 경합은 코드를 읽어 추론한 것이고 관찰하지 않았다.
- 코어 gate가 고르지 않은 크레이트의 시험은 돌지 않았다: `hbs_station`, `hbs_view_run`, `hbstudio`, `hbs_runs`.
  - 읽은 단언들은 실행 끝이나 벤치 닫기 뒤의 shutdown·EOF라 0과 맞는다.
  - 실행 중 창 닫기(`hbstudio` `tests/run/close.rs`)는 코드를 단언하지 않는다.
  - 전체 gate로 확인해야 한다.
- recovery 세 시험은 여전히 제품 호출 기한 5 s에 묶인다(제품 기한이라 바꾸지 않음). 드라이버 스레드가 5 s 넘게 멈추면 결과가 바뀔 수 있다.

REVIEW FU3-ENG d12dd140d5b0ae7144d378148334dad600fb5665 verdict=수정 필요
