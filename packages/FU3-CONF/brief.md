# FU3-CONF 부하가 판정을 바꾸는 적합성 시험 (구현 에이전트, n1)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\FU3\common.md`를 끝까지 읽는다. 이 꾸러미는 GUI를 띄우지 않는다.
- **worktree.** `D:\hbstudio-wt\n1`, 가지 `pkg/FU3-CONF`, base는 `scope.txt`의 `base`(FU3-DOC까지 든 main)다.
- **범위.** `scope.txt`다. 시험 코드와 그 계약 문서의 시험 절뿐이다. 제품 코드는 고치지 않는다.
- **판정.** J78, J82(조율 가지 `packages/FR/judgment.md`).

## 문제

- main 전체 gate에서 제품 드라이버로 적합성을 돌리는 시험이 되풀이해 떨어진다. 대표는 `hbs_cli`의 `pack_commands::shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`다.
  - 관찰: `templates/modbus_relay`의 `relay@1 base declared_base step 3: conformance_failed (… "outcome_unknown" … "absolute exchange deadline; received_hex=" …)`. 앞서는 `templates/slcan_can`, `templates/scpi_supply`에서도 같은 꼴이었다.
  - main `76d88d55`의 전체 gate가 두 번 연달아 이 시험에서 떨어졌다. 다른 빌드나 에이전트는 없었다. 로그는 `D:\hbstudio\target\lead\main-doc-full.log`와 `main-doc-full-2.log`다.
  - 같은 시험을 홀로 돌리면 통과한다(35.7 s, `D:\hbstudio\target\lead\pack-test-alone-1.log`).
  - 원인: 같은 시험 바이너리 안의 다른 시험이 병렬로 돌면, 제품 드라이버의 교환이 제품의 절대 기한(적합성 `LIMIT` 5 s, 호출 4 s)을 넘긴다.
- 같은 꼴(FU3-ENG 보고의 목록):
  - `pack_commands::bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start`
  - `fx_conf::the_register_test_pack_and_the_modbus_tcp_template_pass_against_the_product_driver`
  - `fx_conf::modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause`
  - `fx_conf::the_failures_of_the_modbus_tcp_copies_read_in_english_when_english_is_selected`
  - `hbs_link`의 `tests/conformance_process`

## 목표

- 이 시험들의 판정이 gate의 병렬 부하로 뒤집히지 않는다(`AGENTS.md` 12절).
- 제품의 기한과 상수는 바꾸지 않는다(J78). 새 설정, 환경 변수, `RUST_TEST_THREADS` 같은 시험 환경의 바꿈은 쓰지 않는다(`AGENTS.md` 4절, FU3 공통).
- 방법은 네가 정한다. 시험이 기다리는 사건과, 그 기한 안에 드라이버가 할 일을 보고에 적는다.
- 같은 꼴이 더 있으면 이름을 적고 같이 다룬다.

## 수용 기준

1. 위 시험들이 같은 시험 바이너리의 다른 시험과 함께 돌 때도 기한 때문에 뒤집히지 않는다는 근거가 보고에 있다. 예: 같은 시험 바이너리를 기본 병렬로 세 번 이상 돌려 모두 PASS인 출력.
2. 제품 코드(`crates/*/src/` 가운데 시험 모듈이 아닌 것)와 제품 상수의 변경이 없다.
3. 핵심 gate PASS(기본 설정).

## 보고

공통의 「보고」대로. 보고 본문은 마지막 메시지로 낸다(주도 세션이 옮긴다). 마지막 줄은 `REPORT FU3-CONF <커밋> gate=PASS|FAIL`.
