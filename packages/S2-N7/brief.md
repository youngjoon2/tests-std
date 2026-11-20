# S2-N7 2단계 물결 2a: `hbs_bench` (TOML 스키마 전체: 프로필, 벤치, 프로젝트, 매니페스트, 시뮬레이션 모델)
- package: S2-N7 | 단계: 2 | 물결: 2a | 차선: N

## 문제

계약 23(`hbs_bench`의 스키마 전체)과 계약 24의 시뮬레이션 모델, 계약 30(demo 팩)이 `hbs_bench`의 표면, fixture, 예제 자료와 함께 병합되었다(S2-C2). 크레이트의 본문은 아직 1단계의 부분 복호와 골격(`NotInThisStage`), 과도기 표지(`NotSupportedYet`)다. 이 꾸러미가 본문을 채운다. 물결 2b(`hbs_files`)와 물결 3a(`hbs_sim`, `hbs_plan`)가 이것을 기다린다.

## 목표

- 계약 23과 계약 24의 모델 부분이 `hbs_bench`에 준 동작이 진짜 본문이다: DUT 프로필 층의 복호와 `extends` 풀기, 벤치와 배선, 프로젝트와 매니페스트, 한계의 교집합, 안전 지문, 시뮬레이션 모델의 복호.
- 크레이트의 `NotInThisStage`와 `NotSupportedYet`가 사라진다.

## 필독

- `docs\interfaces\hbs_bench.md` 전체, `hbs_schema.md`, `hbs_script.md`(조건과 값의 꼴), `demo-pack.md`, `hbs_files.md`(`hbs_bench`를 부르는 자리).
- `D:\hbstudio-wt\coord\packages\S2-C\part-data.md`(부록 B): D-2.1, D-2.2, D-2.5의 첫 항목, D-3.6, D-5.2. 부록의 `S2-D2`가 이 꾸러미다.
- `D:\hbstudio-wt\coord\packages\S2-C\plan.md` 0절(W-1~W-4), 7.2절의 S2-N7 행.
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 23절과 그 앞의 결정 가운데 `hbs_bench`에 닿는 것.
- `D:\hbstudio-wt\coord\packages\S2-C2\report.md`: 행 d1, e1, g의 "계획과 달라진 곳"과 문서의 "계획의 글자보다 더 정한 것"(`hbs_bench.md` 29절, 5.4절). 계획과 다르면 병합된 계약이 지금의 main이다.

## 계약과 접점

- 표면, 동작, fixture는 계약 문서가 정한다. fixture와 자료 파일(`src/fixtures/**`, `fixtures\`)은 고치지 않는다. 본문이 fixture와 다르게 답해야 하면 멈추고 보고한다.
- 결정 17절: 이 꾸러미가 없앤 골격과 표지, 이 꾸러미가 정한 읽기를 `hbs_bench.md`에 적는다(그 밖의 문장은 고치지 않는다).
- **넘김**(결정 23절). 아래 1단계와 2부 시험은 이 꾸러미 뒤에 새 답을 받는다(`hbs_bench.md` 16.7절, 5.1절). 이 꾸러미가 그 기대를 고치고, 고친 시험마다 근거(계약 절)를 보고서에 적는다. 그 밖의 1단계 시험은 고치지 않는다.
  - `tests/profile_findings`의 `a_root_key_outside_the_subset_is_not_supported_yet_and_the_file_gives_no_value`, `a_role_key_outside_the_subset_is_not_supported_yet_and_the_file_gives_no_value`, `a_table_outside_the_subset_is_one_finding_on_its_key`
  - `tests/skeleton`의 `the_stage_1_profile_decoder_keeps_its_answer_for_the_keys_of_contract_23`
  - `tests/model_findings`의 `emit_is_not_supported_yet_on_the_key_and_the_file_gives_no_value`와 `contains`, `+-`의 사례
  - `src/decode_model.rs`의 단위 시험 `every_later_form_of_a_condition_is_no_model_form`
- 이 꾸러미 뒤에 `decode_dut_profile`은 `extends`가 있는 파일에 `extends-needs-chain`을 준다. 그래서 `hbs_cli`의 1단계 적재는 S2-N16a 전까지 `ecu_b`를 읽지 못한다. `hbs_cli`의 시험이 그 때문에 바뀌어야 하면 고치지 않고 보고한다.
- 하류(`hbs_plan`, `hbs_sim`, `hbs_files`, `hbs_cli`)가 그대로 컴파일되고 시험을 통과해야 한다(W-1).
- 같은 main에서 S2-N6(`hbs_catalog`)과 `hbs_workspace`의 계약 꾸러미가 다른 worktree에서 돈다. 범위가 겹치지 않는다.

## 범위 밖

- `hbs_catalog`(S2-N6), `hbs_files`의 적재기와 프로필 사슬 읽기(S2-N8), `hbs_sim`(S2-N10), `hbs_cli`(S2-N16a/b).

## 수용 기준

1. 예제와 demo의 자료 파일(프로필, 벤치, 프로젝트, 매니페스트, 시뮬레이션 모델)이 복호되어 fixture와 같다. 층을 손으로 쓴 시험에서 `resolve_profile`이 `ecu_b`의 fixture와 같다.
2. 계약 23 문서의 `extends`, 배선, 정격, 지문 표마다 행별 시험이 있다. `safe_order`가 없을 때, 선언했을 때, 비워 선언했을 때의 사례가 있다.
3. 발견의 종류(`hbs_bench.md` 25절의 22개)마다 그 종류를 내는 시험이 하나 이상 있고 종류, 층, 범위를 본다.
4. 새 복호기에 계약 문서가 적은 속성이 속성 시험으로 있다.
5. 크레이트에 `NotInThisStage`와 `NotSupportedYet`가 없다. 범위의 하류 크레이트 시험이 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서와 부록이 정하지 않은 복호 규칙, 병합 규칙, 지문의 줄을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N7\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
