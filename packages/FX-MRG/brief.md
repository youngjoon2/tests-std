# FX-MRG FX-ENG1·FX-PLAN과 FX-CLI의 병합이 깬 시험 둘

## 문제

FX-CLI를 병합한 main(`63d7d9b`)의 전체 gate에서 `hbs_cli` 시험 둘이 실패한다. 둘 다 같은 물결의 다른 꾸러미가 먼저 바꾼 동작과 시험이 엇갈린 것이다. gate 출력은 `D:\hbstudio\target\lead\fx-cli-main-full.log`다.

1. `export::a_record_with_a_torn_last_line_exports_its_whole_lines_as_incomplete`(`crates/hbs_cli/tests/export/mod.rs:209`). FX-CLI가 손으로 쓴 기준 `fixtures/s7/export/torn-tail.csv`가 내보내기 판 1 꼴이다. 그런데 FX-ENG1이 내보내기를 판 2로 올렸다. 판 2에는 `dut`, `dut_digest`, `dut_model`, `evidence_line`, `expected`, `observed`, `origin` 열이 있다(`docs/interfaces/hbs_record.md`의 "내보내기 판 2").
2. `fx_cli::a_simulator_that_refuses_to_serve_leaves_its_words_in_the_fault`(`crates/hbs_cli/tests/fx_cli/mod.rs:507`, "one fault: []"). 이 시험은 시뮬레이터가 서빙을 거부하게 하려고 프로필에 없는 모델 역할을 쓴다. 그런데 FX-PLAN이 그 경우를 시뮬레이션 사전 점검의 `model-role-unknown`으로 먼저 거절하게 했다. 그래서 시뮬레이터가 뜨지 않고 결함이 없다.

## 목표

두 시험이 지키려던 동작을 지금 main 위에서 다시 잡는다.

1. 판 2 꼴의 손 기준이다. 찢긴 기록의 미완과 온전한 줄까지의 투영은 그대로 지킨다.
2. 시뮬레이터가 스스로 서빙을 거부하는 경우를 사전 점검이 거르지 못하는 입력으로 만든다. 거부할 때 쓴 stderr 글이 결함의 `detail.text`에 실리는지를 지킨다. 그런 입력이 없으면 사전 점검의 `model-role-unknown`이 시뮬레이터를 띄우지 않는다는 사실을 지키는 시험으로 바꾸고, 보고에 그 까닭을 적는다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FX-CLI\report.md`(FR-FNB-7·FR-VER-12, FR-VER-4의 기록 몫)
- `D:\hbstudio-wt\coord\packages\FX-ENG1\report.md`(내보내기 판 2)
- `D:\hbstudio-wt\coord\packages\FX-PLAN\report.md`(FR-VER-4의 정적 검사 몫)

## 수용 기준

1. 두 시험이 통과한다. 각 시험이 잡는 변이 하나를 보고에 이름 붙인다.
2. 기준 바이트는 손으로 쓴다. 시험 대상 코드가 낸 바이트를 기준으로 삼지 않는다.
3. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\FX-MRG\report.md`(AGENTS.md 8절의 꼴). 조율 폴더에 쓰지 못하면 마지막 메시지에 보고 본문 전체를 둔다.
