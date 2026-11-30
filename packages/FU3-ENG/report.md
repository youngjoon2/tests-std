# FU3-ENG 보고
- rev: 21 | package: FU3-ENG | status: done
- branch: pkg/FU3-ENG | commit: d12dd140d5b0ae7144d378148334dad600fb5665 | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지에 든 보고 본문이다(쓰기 도구가 하위 에이전트의 보고 파일 쓰기를 막았다).

## 변경 요약
- **E1 고침(엔진 끝 코드, J73).**
  - `crates/hbs_cli/src/engine_control.rs`의 `serve`가 제어 상실마다 `Ending`에 다음을 모아 끝 코드를 정한다: 통로 고장, 심장박동 만료, 쥔 것(`holds`)이 끊겼는지, 끊긴 실행의 `run.finished`가 4인지.
  - `stage_three.rs`의 `EngineCode`에 `Unconfirmed = 4`를 더했다.
  - 실행도 열린 벤치 연결도 없을 때의 입력 끝: 0.
  - 실행이나 열린 벤치 연결을 끊은 입력 끝과 심장박동 만료: 2.
  - 끊긴 실행의 접힌 코드가 4면: 4(다른 코드보다 먼저).
  - `output_failed`, `protocol_fault`: 앞대로 2.
  - `hbs_cli.md`: 22.4절 표, 22.5절의 「엔진 모드의 종료 코드」 표, 「바뀜(FU3-ENG, J73)」, 「"진행 중인 실행"의 경계」를 고쳤다.
  - `hbs_engine_client.md`에 「꾸러미 FU3-ENG」(앱의 닫기)를 더했다.
- **E2 고침(부하에 민감한 시험).**
  - recovery 넷은 `Case::patient_driver`로 돈다: 복사한 데모 팩의 `reply_timeout` 200 ms를 30 s로 바꾸고 팩을 다시 허용한다.
  - `gate::crash::ending_the_real_engine_keeps_its_simulator_alive_to_finish_the_saved_plan`은 대본 줄을 기다리는 동안 0.5 s마다 심장박동을 보낸다.
  - 같은 꼴 몇을 함께 고쳤다(「남은 것」 참고).
- **E3 고침(메모리 적합성 까닭의 언어).**
  - `hbs_link::command::Fault { detail, words }`를 새로 두었다.
  - 실행 호스트(`packs/command/host.rs`)는 `detail`을 쓴다. 바이트는 base와 같다.
  - `hbs pack test`(`packs/command_test.rs`)는 콘솔 언어의 `words`를 쓴다.
  - `Fault`를 돌려주는 것: `packs/command/values.rs`의 `run`·`invoked`·`finished_on`, `PackProcess`의 오류, `ProcessEvent::Detail`·`Closed`, `CompletionError::Lost`.
- **E4 고침(다른 크레이트의 글).**
  - 새 파일 `crates/hbs_link/src/words.rs`가 글을 짓는다: `rpc_error`, `end_reason_in`, `request_error_in`, `reaped_in`, `event_in`, `value_fault_in`, `quantity_fault_in`.
  - 적합성(`conformance/connection.rs`, `observations.rs`, `declarations.rs`, `peer_register.rs`, `runner.rs`, `runner/calls.rs`, `runner/opening.rs`, `runner/streams.rs`, `vectors.rs`)과 `hbs_cli`의 `packs/projection.rs`에서 `{:?}`와 `to_string()`을 그 글로 바꿨다.
  - 독립 쌍둥이와 다른 값은 `<이름>=<전송 철자>`로 보인다.
- **E5 고침.** `ProtocolFault::detail_in`의 `Body`가 `WireError::message_in(lang)` 뒤에 받은 줄을 붙인다. 이 크레이트의 갈래별 글은 지웠다. `hbs_wire`는 고치지 않았다.
- **E6 고침.** `hbs_driver_std/src/load.rs`의 매니페스트 읽기 글:
  - 넘은 한도: `InputError::message_in`(크기와 한도).
  - 그 밖의 읽기 실패: 운영체제 원문.
  - 같은 함수의 TOML 문법·디코더 발견·나열한 파일 문제도 글로 쓴다. 드라이버는 언어를 고르지 않으므로 영어다.

## 수용 기준별 근거
1. **J73의 다섯 경우(실제 엔진).**
   - 실행 없는 eof(0):
     - `control::the_end_of_the_input_with_no_run_held_ends_the_engine_with_0`
     - rehearsal의 `a_refused_product_plan_send_waits_for_one_observed_endpoint_loss`
     - `safety::an_unconfirmable_close_ends_at_commanded_after_the_adapter_eof_plan`
     - `hbs_engine_client`의 `real::the_apps_close_after_a_run_ends_the_real_engine_with_0`
   - 실행 중 eof(2):
     - `control::eof_during_an_energized_exchange_safes_and_records_the_end_and_tail`
     - `control::eof_immediately_after_start_still_finishes_the_created_record`
     - `real::real_debug_eof_while_held_records_loss_and_end_state_before_process_exit`
     - `debug_faults`의 `eof`
   - 실행 없는 heartbeat_expired(2):
     - `idle_heartbeat_loss_drives_the_full_saved_plan_before_releasing_the_lock`
     - `safety::heartbeat_loss_after_an_unconfirmed_energized_run_preserves_the_surviving_channel`
   - 실행 중 heartbeat_expired(2):
     - `control::a_missing_heartbeat_safes_with_its_own_recorded_reason`
     - `debug_faults`의 `heartbeat`
   - 확인되지 않은 벤치 끝(4):
     - `exchange_faults::running_read_…`의 `Body ControlEof`(벤치 실행의 걸린 읽기 중 입력 끝)
     - rehearsal의 `a_stalled_peer_…`(입력 끝)
     - rehearsal의 `a_lost_heartbeat_…`(심장박동 만료)
   - 판단의 표: `engine_control::ending_tests`.
   - 벤치 대화형 시험의 `control_owner`와 연습의 `control_entry`가 이제 엔진의 끝 코드로 `process::exit`한다. 그래서 그 시험 모두가 각 끝의 코드를 본다.
2. **계약 문서와 앱의 정상 닫기.**
   - 계약: `hbs_cli.md` 22.4절과 22.5절.
   - 정상 닫기 시험: `real::the_apps_close_after_a_run_ends_the_real_engine_with_0`.
   - 앱이 끝 코드를 어떻게 쓰는지 확인했다:
     - `hbs_engine_client`는 코드를 해석하지 않고 그대로 준다.
     - `hbs_station`은 「종료 코드 N」으로 보인다.
     - `hbs_runs`는 읽지 않는다.
   - 앱의 정상 닫기는 두 가지다: `run.finished` 뒤에 입력을 닫기, 그리고 `engine.shutdown`(벤치는 그 앞에 `bench.close`). 어느 쪽이든 엔진은 쥔 것이 없어 0이다.
3. **E2의 두 시험이 기다리는 사건.**
   - recovery:
     - 기다리는 것: 상대가 요청마다 보내는 답, 엔진의 답(`bench.recover`, `engine.shutdown`), 상대의 끝, 엔진 프로세스의 끝.
     - 이제 교환을 묶는 것은 제품 호출 기한 5 s다(바꾸지 않았다).
     - 원인: 200 ms가 쓰기까지 포함한 교환 기한이었다(`worker.rs`의 `execute`). 그래서 부하로 드라이버 스레드가 멈추면 `not_sent write: Timeout`이 났다.
   - crash:
     - 기다리는 것: 대본 줄 `hbs-sim: fault …; device.invoke; no_reply`.
     - 원인: 시험이 심장박동을 보내지 않았다. 부하로 3 s 임대가 먼저 끝나면 실행이 안전화되어 그 줄이 오지 않았다.
     - 줄을 기다리는 한도는 엔진 감독 한도 60 s다.
4. **콘솔 언어의 까닭과 실행 호스트 바이트.**
   - 한국어: `pack_commands::external::explicit_trust_…`. 까닭이 `failed · 응답 유실 뒤에 다른 장비 호출이 왔다`이고 영어 글이 없다.
   - 영어: 새 `the_reason_of_a_failed_memory_vector_is_in_the_console_language`(영어를 고른 작업자).
   - base 바이트: `values::tests::a_shared_fault_keeps_the_records_bytes_and_has_words_in_each_language`가 같은 고장의 `detail`이 base의 글과 같고 `words`가 두 언어인 것을 본다.
5. **Debug 꼴이 없음.**
   - `words::tests::the_transports_values_are_said_in_words`.
   - `conformance_process`의 두 쌍둥이 비교 실패 시험(`without_debug_form`).
   - `command_test::tests::the_reasons_of_a_failed_vector_have_both_languages_and_no_debug_form`.
   - `hbs_driver_std`의 `load::tests` 둘: 1 MiB를 넘는 매니페스트, 파일이 아닌 매니페스트, 나열한 파일, TOML.
6. **WireError 글을 짓는 곳 하나.** `protocol::messages::a_body_fault_is_said_in_the_codecs_words_of_that_fault`(다섯 갈래, 두 언어).
7. **gate PASS.** 아래 「gate 출력」.

## 설계 결정과 이유
- **"진행 중인 실행"의 경계(브리프 E1의 요청).**
  - 코드는 원래 J73보다 넓게 긋는다:
    - 심장박동은 `active.is_some() || bench.connected()`일 때 잰다.
    - 열린 벤치 연결의 제어 상실은 저장한 안전 계획을 구동한다.
  - 끝 코드도 같은 경계를 쓰게 했다(`holds`). 쥔 것:
    - 실행: 시작을 받아 `run.finished`나 거부를 아직 보내지 않은 것. 폴더 전의 걸린 시작도 든다.
    - 열린 벤치 연결: 연결 요청을 받은 때부터. 열기 중도 든다.
  - 안전 쪽인 까닭:
    - 열린 벤치를 연 채 입력이 끝나면 엔진은 제어 상실의 안전 길을 돈다. 0이면 그 끝이 정상 닫기처럼 보인다(정직성 6).
    - 앱의 정상 닫기는 `bench.close` 뒤라 바뀌지 않는다.
  - 쥔 것이 아니다: 탐색, 사전 점검, `bench.recover`처럼 연결 없이 걸린 요청. 제어 상실이 그것을 끊지 않는다.
- **유휴 열린 벤치의 미확인 끝은 4가 아니라 2.** 4 규칙은 실행의 접힌 끝에 있다. 유휴 벤치의 끝 상태는 통전 기록부와 station이 지닌다. 지어내지 않고 묻는다(요청 1).
- **`Fault::said`와 `Fault::kept`.** 기록 바이트(그 안의 Debug 꼴 포함)를 지키면서 사람이 읽는 글을 따로 지니려는 것이다. 콜백 거부의 철자는 그대로 두고 `hbs pack test`만 `callback refused (<철자>)`로 감싼다.
- **시험 쪽 경합 둘.**
  - 기록을 쓰지 못해 세션이 스스로 끝나는 사례는 실행마다 0과 2가 엇갈렸다. 시험은 `closed` 관찰(`Client::until_closed`) 뒤에 입력을 닫는다.
  - 대본 줄 기다림은 `Client::journal_line`이 심장박동을 보내며 기다린다.

## gate 출력
```
[gate] Selection: owners of changed files [hbs_cli, hbs_driver_std, hbs_engine_client, hbs_link]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1645 file(s) from 34 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 614 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```
첫 gate는 clippy에서 떨어졌다(시험 코드의 `useless_conversion`). 고친 뒤 다시 돌려 PASS다.

## 계약과 다른 점, 남은 것
- **경계.** J73의 글보다 넓게 그었다: 열린 벤치 연결도 쥔 것으로 친다. 유휴 미확인 끝은 2다.
- **함께 고친 시험.**
  - `control::eof_during_an_energized_exchange_…`: 준비 줄을 기다리는 동안 심장박동을 보낸다.
  - `bench_run::interactive`의 대본 줄 기다림 열두 곳. 앞에는 8~20 s 동안 심장박동 없이 기다렸다:
    - `callback_faults` 넷, `debug_faults`, `dll_fault`
    - `exchange_faults` 둘, `fx_bench::reached`
    - `manual`, `opening`, `protection_faults`
- **고치지 않은 같은 꼴.**
  - 200 ms에 기대는 나머지 `bench_run` 시험. 고치면 팩 다이제스트가 바뀌어 손으로 쓴 레지스트리 다이제스트를 다시 지어야 한다(`only_human_approval_…`).
  - `hbs_link` 적합성 연결의 5 s 기한(`conformance/connection.rs`의 `LIMIT`, 제품 상수).
  - `control::a_missing_heartbeat_…`는 일부러 3 s 기한에 기댄다.
- **남은 Debug 꼴.** 적합성 밖이라 기록·장비 오류의 바이트이므로 그대로 두었다:
  - `hbs_link`의 `host.rs`, `restart.rs`, `session.rs`
  - `hbs_driver_std`의 `config.rs`, `driver.rs`, `format.rs`, `register.rs`, `worker.rs`
  - `load.rs`의 `type declarations: {:?}`
- **코어 gate가 고르지 않은 크레이트.** `hbstudio`, `hbs_station`, `hbs_runs`의 실제 엔진 시험은 코드를 읽어 확인했다:
  - 실행이 끝난 뒤 `end_session`이나 입력 닫기로 끝내므로 0이 맞다.
  - `run::close`는 끝 코드를 단언하지 않는다.
  - 전체 gate에서 다시 봐야 한다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- `docs/manual/README.md` 「hbs engine」 절(4913행 근처): 「지금 판은 0, 정하지 않음」을 J73의 0/2/4로 고친다.
- `docs/spec/functional-spec.md` FS-ENG-13: 닫혔다. `hbs_cli.md` 22.5절을 가리키고 4(`Unconfirmed`)를 더한다.
- `docs/process/handover.md` 3.4절: 다음 넷이 닫혔다(FU3-ENG). BOARD의 ⑦, ⑩도 닫혔다.
  - FU-ENG 남은 것 2, 3
  - FU-LANG 남은 것 4
  - FU-LIM 요청 1
- `docs/interfaces/hbs_station.md`(관련 줄이 있으면): 제어 상실로 끝난 세션의 「종료 코드」는 2나 4일 수 있다.
- `docs/architecture/code-map/io.md`: 새 `hbs_link/src/words.rs`, `command.rs`의 `Fault`. 「기능에서 코드로」에는 `engine_control.rs`의 `Ending`과 `holds`.
- `docs/architecture/runtime.md`(엔진 끝을 적은 곳이 있으면): J73.

## 리드에게 요청
1. 유휴 열린 벤치가 제어 상실로 끊기고 안전화가 확인되지 않을 때 끝 코드를 2로 두었다. 4로 할지 정해 달라. 4로 하려면 벤치 작업자가 끝의 채널 상태를 넘기는 길과, "확인되지 않음"의 정의가 필요하다.
2. 열린 벤치 연결을 "진행 중"으로 친 경계를 판정해 달라.
3. 200 ms 기한에 기대는 나머지 `bench_run` 시험을 고칠지 정해 달라. 고치면 팩 다이제스트의 손 값을 다시 지어야 한다.

REPORT FU3-ENG d12dd140d5b0ae7144d378148334dad600fb5665 gate=PASS
