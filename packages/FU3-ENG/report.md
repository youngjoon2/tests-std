# FU3-ENG 보고 (수정 회차)
- rev: 21 | package: FU3-ENG | status: done
- branch: pkg/FU3-ENG | commit: f83ffd86497ec8c107b5b43c1f53a235697484c4 | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지에 든 보고 본문이다. 첫 회차의 보고는 이 파일의 git 이력(`7c326327`)에 있다.

## 변경 요약
번호마다 아래 한 커밋 `f83ffd86497ec8c107b5b43c1f53a235697484c4`에 있다. 보고한 커밋 d12dd140 위에 더했다.

- **L1 고침.** 원인: `fx_stop`의 디버그 정지 시험은 사건 없는 0.5 s가 지나야 심장박동을 보냈고, 답을 기다리는 동안(`call`)에는 보내지 않았다. 고친 뒤:
  - `Lease`가 0.5 s마다 제때 보낸다. 진행이 이어져도, 답을 기다리는 동안에도 보낸다.
  - `next`, `ready`, `call`, `peer_run`, `stop`이 이 lease를 쓴다.
  - 이제 사람의 정지가 끝을 정한다. 실행은 2로 접히고, 엔진은 입력 끝에 0으로 끝난다.
- **L2 시험 쪽에서는 고치지 못함(까닭을 계약에 적음).** 기한은 제품 것이다.
  - 적합성 실행기가 `deadline_ms`로 드라이버에 준다. `device.open`과 안전 호출은 `LIMIT` 5 s(`conformance/connection.rs`), 호출은 4 s(`runner/calls.rs`)다.
  - 드라이버(`hbs_driver_std` `worker.rs`)는 그것을 교환 전체의 절대 기한으로 쓴다.
  - `hbs pack test`를 부르는 시험에는 그 기한을 늦출 길이 없다(새 설정이 되거나 제품 상수가 바뀐다). 기다릴 사건도 그 기한 안의 드라이버 일이다.
  - **이 회차의 첫 핵심 gate도 이 꼴로 실패했다:** `templates/scpi_supply` `safe_explicit`, `main action sent; OPC confirmation failed: absolute exchange deadline`. 답 바이트 `310a`는 왔지만 기한 뒤였다. 다시 돌린 gate는 PASS다.
  - 같은 꼴(제품 드라이버로 적합성을 돌리는 시험):
    - `pack_commands::shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`
    - `pack_commands::bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start`
    - `fx_conf::the_register_test_pack_and_the_modbus_tcp_template_pass_against_the_product_driver`
    - `fx_conf::modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause`
    - `fx_conf::the_failures_of_the_modbus_tcp_copies_read_in_english_when_english_is_selected`
    - `hbs_link`의 `tests/conformance_process`(`conformance::runner::tests::…`)도 같은 `LIMIT`에 묶인다. 드라이버가 대본 재생 상대라 하는 일은 적다.
  - 기록한 곳: `hbs_cli.md` 끝의 「수정 회차」.
- **F1 고침.** `callback_faults`의 `record`는 이제 `Client::until_closed`로 벤치 세션이 닫힌 것을 관찰한 뒤 입력을 닫고 0을 단언한다. `hbs_cli.md`의 「끝 코드의 경합」 목록에 더했다.
- **F2 고침.** `serve`를 `serve`(판단)와 `serving`(세션)으로 나눴다.
  - 내부 `Err`는 stderr에 그 오류 한 줄(`hbs.exe`의 오류 줄과 같다)로 말하고 `Ending::failed(error.exit_code())`를 지난다. 그 오류의 4나 끊긴 실행의 4가 먼저이고, 아니면 2다.
  - 바로 돌아가던 두 길도 `Ending`을 지난다: 프로토콜 불일치는 `Ending::mismatched`로 2, shutdown은 잃은 것이 없어 0이다.
  - 단위 시험: `an_internal_failure_ends_by_the_same_judgment_and_4_comes_first`.
- **F3 고침.** 시간 기준 lease를 넣은 곳:
  - `fx_stop`, `fx_pause`, `fx_start`, `fx_ask2`, `fx_live`, `fx_simmon`의 `Engine`(`keep`, 그리고 `call`이 답을 기다리는 동안에도).
  - `tests/control`: `lost_control`의 EOF 사례(시작 답 기다림 포함), `the_end_of_the_input_with_no_run_held_ends_the_engine_with_0`, `exercise_in`, `start_refusals…`, `real_engine_and_simulator_match_the_control_and_record_references`(심장박동이 아예 없었다).
  - `tests/gate/rehearsal.rs`의 `exercise`: 사례의 위치(Holding, closed 사례는 끝)까지.
  - 벤치 상대의 바이트 기다림: 새 `Client::received`로 기다림을 다른 스레드로 옮기고 채널로 기다린다. `opening`, `protection`, `safety`의 둘, `debug_faults`의 `manual_overlap`이 쓴다. 지난 보고에서 "고칠 수 없다"고 한 것은 틀렸다: `LoopbackPeer`는 Send라 옮길 수 있다.
  - `hbs_engine_client` `tests/real`의 다섯 시험(`Lease::next`, `answered`).
  - 일부러 보내지 않는 것: 심장박동 만료 사례들, 그리고 입력을 닫은 뒤.
- **F4 고침.** 새 `hbs_rpc/src/said.rs` 한 곳에서 사람 글을 짓는다.
  - `pub type Labels = fn(&'static str, &'static str) -> &'static str`.
  - `Error::said()`, `EndReason::said(labels)`, `RequestError::said`, `Reaped::said`, `StderrLoss::said`, `DropCount::said`, `Event::said`.
  - 쓰는 곳:
    - `hbs_engine_client`: `EngineEnd::detail_in`과 `ClientError` 세부. `rpc_detail`은 지웠다. `events.rs`의 `{count:?}`도 바꿨다.
    - `hbs_link`: `connection.rs`와 `command/process.rs`. `words.rs`의 rpc 함수는 지웠다.
    - `hbs_cli` 콘솔: `engine_control`의 `Engine control: Unavailable (…)` 줄.
  - 낱말이 하나로 모였다. 콘솔에서 바뀐 것:
    - `Input closed`/`입력 닫힘` → `Standard input closed`/`표준 입력이 닫힘`.
    - `생략된 메시지 / 오류` → `버린 메시지 / 형식 위반`.
    - 고장 글에 발췌가 붙는다. 예: `… response has no outstanding request · <받은 줄>`.
  - 시험 `bb_fn`과 `fx_stop`을 새 글로 바꿨다.
- **F5 고침.**
  - `hbs_driver_std`의 발견: `<종류> <시작>..<끝>: <메시지>`.
  - `NotToml`: `TOML syntax <시작>..<끝> · parser message: …`.
  - `quantity_fault_in`: `different dimensions: voltage and current`처럼 두 차원을 말한다.
  - `Number`: 새 `decimal_fault_in`의 글을 붙인다.
- **F6 고침.**
  - `command::process::tests::each_fault_keeps_the_detail_of_base_and_says_it_in_words`: 연결의 고장을 모두 이름 있는 도움 함수로 모았다. 함수마다 `detail`이 base 식의 바이트(손으로 쓴 값)와 같은지, `words`가 두 언어인지 본다.
  - `words::tests` 두 개: `value_fault_in`, `quantity_fault_in`의 글.
  - 적합성 대표 사례 둘:
    - modbus 레지스터의 `unit` 거부가 `상대: 레지스터의 양: 차원이 다르다: current와 voltage`.
    - `vectors::a_quantity_the_vectors_cannot_read_is_said_in_words`가 `vector line 5: Unknown unit missing`.
  - `driver_std`의 `a_manifest_finding_keeps_its_kind_and_its_range`(바이트를 손으로 셌다).
  - `rpc`의 `said::tests`.
- **F7 고침.**
  - `hbs_cli.md` 22.5 머리 문장: 엔진 코드는 세션의 끝을 말하고, 끊긴 실행의 4만 실행에서 온다.
  - `hbs_engine_client.md`와 시험 주석: 앱의 실제 길로 고쳤다.
    - 실행 화면 → `Station::end_session` → `engine.shutdown` → 답 뒤 `close`.
    - 버린 세션(`abandon_session`)과 `Drop`은 입력만 닫는다.
  - `the_apps_close_after_a_run_ends_the_real_engine_with_0`가 두 길을 모두 본다.
- **F8 고침.**
  - 네 문서(`hbs_cli.md`, `hbs_engine_client.md`, `hbs_link.md`, `hbs_driver_std.md`)의 끝 줄바꿈을 되살렸다.
  - 「recovery 넷」을 「셋」으로 고쳤다.
  - `hbs_files.md`의 FU-LIM 줄은 아래 「문서에 고칠 것」에 적었다.
- **J75.** 「주도 세션 판정 J75」로 고쳤다. 유휴 벤치의 미확인 끝은 2(J75)라고 적었다.
- **J76.** 22.5 표의 `protocol_fault`와 `output_failed` 줄, 그리고 J73 목록에 적었다: 끊긴 실행의 접힌 코드가 4면 엔진도 4다.

## 수용 기준별 근거
- L1: `fx_stop::a_debug_stop_of_the_real_simulator_…` 통과.
- F1: `callback_faults`의 `record`가 `until_closed` 뒤 0.
- F2: `ending_tests::an_internal_failure_ends_by_the_same_judgment_and_4_comes_first`.
- F3: 위 목록의 시험들이 gate에서 통과.
- F4: `said::tests::the_values_of_the_transport_are_said_in_words`, `bb_fn`, `fx_stop`, `hbs_engine_client` `tests/protocol/messages.rs`.
- F5, F6: 위 F6의 시험들.
- F7, F8, J75, J76: 문서의 해당 절.

## 설계 결정과 이유
- `hbs_rpc`에는 `hbs_schema` 의존이 없고 `Cargo.toml`은 보호 경로다. 그래서 언어 대신 짝 고르개(`Labels`)를 받는다. `Language::labels()`가 같은 꼴이다.
- `Error`의 `Display`는 그대로 뒀다. 기록 바이트(`Fault::detail`)가 그것을 쓴다.
- 연결 고장을 이름 있는 함수로 모은 것은 자리마다 base 바이트를 시험으로 고정하기 위해서다.
- 내부 실패도 `serve` 안에서 말한다. 그래야 끝 코드가 한 판단을 지난다. `main.rs`의 오류 길은 `serve` 앞에서만 쓰인다.

## gate 출력
```
[gate] Clippy pass: all targets
[gate] Compiled sources: 1688 file(s) from 36 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 614 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```
같은 트리의 첫 실행은 `[gate] FAIL [tests]`였다. 원인은 L2의 `scpi_supply` 기한이고, 그 사이에 바뀐 것은 문서 한 줄뿐이다. 두 번째 실행이 위의 PASS다.

## 계약과 다른 점, 남은 것
- L2는 남았다(위).
- `hbs_assist`의 `display.rs`(범위 밖)에도 `입력 닫힘`, `생략된 메시지 / 오류` 같은 자기 글이 남아 있다.
- **문서에 고칠 것(FU3-DOC):**
  - `docs/interfaces/hbs_files.md` 1180행(「꾸러미 FU-LIM」의 기록 바이트): `hbs_driver_std` `load.rs`의 `manifest read: {e:?}` `Debug` 꼴을 지금의 사실로 적고 있다. 지금은 `manifest read: <경로> · …`의 글이다.
  - `docs/manual/README.md` 4912행의 예: `… response has no outstanding request)`에 이제 ` · <받은 줄>`이 붙는다.
  - 첫 회차 보고의 「문서에 고칠 것」(git 이력 `7c326327`)도 그대로 남는다.
- 코어 gate가 고르지 않은 크레이트(`hbs_station`, `hbs_view_run`, `hbstudio`, `hbs_assist`)의 시험은 돌리지 않았다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. L2 판단: 제품 기한을 손볼지(적합성 `LIMIT`과 호출 4 s), 아니면 그대로 둘지.
2. `hbs_assist` `display.rs`의 전송 글도 `hbs_rpc`의 `said`로 모을지. 범위 밖이라 손대지 않았다.

REPORT FU3-ENG f83ffd86497ec8c107b5b43c1f53a235697484c4 gate=PASS
