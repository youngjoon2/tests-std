# FX-GEN 보고
- rev: 16 | package: FX-GEN | status: done
- branch: pkg/FX-GEN | commit: 0b1dc41d106eb927c8a1e8425dd22bc72352354c | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(이 실행 환경에서는 하위 에이전트가 보고 파일을 쓸 수 없다. `D:\hbstudio-wt\coord\packages\FX-GEN\report.md`에 옮길 보고 전체를 아래에 둔다.)

## 변경 요약

판단과 지적마다 한 일이다. 시험은 모두 핵심 gate에서 돈다. "변이"는 고치기 전 코드에서 그 시험이 잡는 실패다.

- **D-19 (GEN-X-01, GEN-R-1, GEN-V-01, GEN-V-07): 고침.**
  - 적재기 A8이 목록 프로필마다 사슬과 함께 그 프로필의 절차 파일과, 그 파일의 import 닫힘을 읽는다. 계획에는 `Listed::Profile(DutInput { procedures: Some(..) })`와 먼 층의 파일들로 넘긴다.
  - 그룹이 없는 프로필(실행 프로필 포함)은 `unresolved`다. 글은 프로필 이름과 "절차 파일에 이 그룹이 없음"을 말한다. 절차 파일 자체가 없으면 그 사실을 말한다. 예: "DUT profile nova_a: its procedure file has no group selftest."
  - 시험:
    - `hbs_plan` `scenarios::binding::fx_gen::a_profile_without_the_procedure_names_itself_and_its_procedure_file`. 변이: 레지스트리의 글이 나옴.
    - `hbs_cli` `fx_gen::files_of_some_boards_skip_on_the_others_without_an_error`. `duts nova_a nova_b`에 `call dut.boot`. 변이: check 1, run 2.
    - `hbs_cli` `fx_gen::each_profile_has_its_own_procedures_and_roles`.
- **D-20 (GEN-X-02, GEN-R-2, GEN-V-02): `duts`·`needs` 몫은 고침. 선택(`--test`·`--tag`) 몫은 요청.**
  - `role-undeclared`를 미뤄서 낸다. 실행이 묶는 줄이 그 역할을 부를 때만 선다. 그런 줄은 파일 `setup`·`teardown`, 적용되는 테스트, 그 줄이 부르는 그룹이다.
  - 건너뛰는 테스트만 그 역할을 쓰면 오류가 아니다. 어느 테스트도 쓰지 않는 `uses` 줄은 설계 6.9 말뭉치(`boot.hbt`의 `box`)대로 오류로 남는다. 여러 파일 실행에서는 파일마다 따로 본다.
  - 시험:
    - `hbs_plan` `fx_gen::a_role_only_skipped_tests_use_does_not_stop_the_run`. 변이: `uses` 줄 때문에 계획 거절.
    - `hbs_cli` `fx_gen::files_of_some_boards_skip_on_the_others_without_an_error`. orion의 `nova_can`, nova의 `orion_io`가 check 0, run 3이다.
- **D-21 (GEN-X-03, GEN-R-6, GEN-V-03): 명령줄과 계획의 몫은 고침. 앱의 층은 FX-GEN-W 몫.**
  - `dut-profile-unknown`과 `dut-profile-unreadable`은 경고가 되었다. 글은 프로필 이름과 원인을 든다.
    - 파일이 없으면(`try_exists`가 거짓) 적재기가 그 프로필을 입력에서 뺀다. 그러면 계획이 "없음"을 뜻하는 `dut-profile-unknown`을 낸다.
    - 파일을 읽지 못하면 `NotLoaded`이고, 이유가 함께 실린다.
  - 같은 파일의 다른 테스트는 실행 프로필로 돈다. 실행 프로필 자신을 읽지 못하면 지금처럼 2다.
  - 시험:
    - `hbs_plan` `fx_gen::a_listed_profile_that_is_not_there_is_a_warning_and_the_tests_run`.
    - `hbs_cli` `loader_cases::the_listed_profiles_are_read_beside_the_run_s_profile`, `check::calls::the_listed_profiles_count_as_the_plan_finds_them`, `fx_gen::a_removed_board_leaves_a_warning_and_the_others_run`.
    - 변이: 오류로 세어져 파일 전체가 거절됨.
- **D-22 (GEN-R-4, GEN-V-06, GEN-X-04): 계획, 적재, check, plan의 몫은 고침. 기록 머리 몫은 요청.**
  - 절차 파일의 `import`가 닫힘에 든다. 절차 파일의 이름 공간은 자기 그룹과 들여온 그룹이다.
  - `procedures`를 쓴 층마다 그 파일을 읽는다(`ProfileLayerFindings::procedures`, `DutLayer::procedures()`). 계획이 그룹 이름 단위로 합치고, 가까운 층이 이긴다.
  - 계획의 새 입력은 `hbs_plan::ProcedureLayers`이고, 새 함수는 `build_with`와 `build_run_with`다. 기존 `build`와 `build_run`은 먼 층이 없는 경우로 그대로 둔다.
  - 기록 머리는 `run_inputs.rs`(FX-STOP 범위)가 절차 파일을 하나만 적는다. 그래서 `hbs run`은 계획이 다른 절차 파일의 줄을 돌릴 때 멈춘다.
    - 다른 절차 파일은 먼 층의 것과 절차 파일이 import한 것이다.
    - 멈출 때는 진단을 모두 쓴 뒤 `hbs: --dut: Unavailable (the plan runs lines of procedure files the record of this version cannot name ...: <파일>)`을 쓴다. 종료 2이고 실행 폴더는 없다.
    - 쓰이지 않는 먼 층의 파일은 막지 않는다. 목록 프로필의 절차 파일은 그 프로필의 `listed_dut`에 든다.
  - 시험:
    - `hbs_plan` `fx_gen::procedures_of_a_chain_merge_by_group_name_and_take_their_imports`. 변이: 먼 층의 `purge`가 `unresolved`, import한 그룹이 `import-missing`.
    - `hbs_cli` `fx_gen::each_profile_has_its_own_procedures_and_roles`.
- **D-23 (GEN-R-3): 고침.**
  - 테스트와 파일 `setup`·`teardown`이 쓰는 역할을, 그 테스트가 적용되는 목록 프로필마다 본다(`needs` 기준). 없으면 `role-undeclared`, 타입이 다르면 `role-type-mismatch`, 그룹이 없으면 `group-missing`이다.
  - 진단은 `uses` 줄의 토큰에 서고, 데이터는 `Profile { profile }`이며, 글에 프로필 이름이 들어간다.
  - 시험: `hbs_plan` `fx_gen::the_roles_a_test_uses_are_held_against_every_listed_profile`, `hbs_cli` `fx_gen::each_profile_has_its_own_procedures_and_roles`.
- **D-24 (GEN-X-11, GEN-R-14, GEN-V-05): 대부분 고침. 둘은 요청.**
  - 팩의 단위는 그 팩의 모든 타입 파일에서 보인다. `Registry::build`가 판단해서, 다른 팩의 기호에만 `unit-foreign`을 낸다.
  - 공개 `decode_type`은 받은 표의 모든 단위를 받는다. 시뮬레이터(`hbs_simhost`)가 레지스트리가 받은 파일을 다시 복호하기 때문이다. 이렇게 하지 않으면 fixture의 gauge 타입을 시뮬레이터가 거부했다(실행 2, 재현함).
  - 제품 차원과 기준 단위를 더했다: pressure Pa, force N, length m, mass g, energy J, capacitance F, inductance H.
  - 뜻이 다른 기호는 그 기호를 쓰는 자리의 `unit-unknown` 글이 "모호하다"와 선언한 팩을 말한다(`Registry::ambiguous_unit`). 계획과 타입 파일 모두 그렇다.
  - 요청 1: "같은 차원·배율의 같은 기호 선언은 하나다"는 구현했다가 되돌렸다. `hbs_simhost` `start::the_units_input_builds_the_table_the_registry_builds`가 같은 `rpm` 둘의 거절을 박아 두었고, 그 크레이트는 범위 밖이다. 이제는 단위가 팩 전체에서 보이므로 다시 선언할 필요는 없다.
  - 요청 2: 모호한 기호를 쓰는 타입 파일은 파일째 복호되지 않는다. 그 기호를 쓰지 않는 멤버만 남기는 것은 복호기 설계 변경이다.
  - 시험:
    - `hbs_schema` `unit::*`(표가 42줄), `pack_units::a_symbol_of_two_meanings_is_left_out_with_its_packs`.
    - `hbs_catalog` `build::a_unit_of_one_type_file_is_the_packs_in_its_other_files`(변이: gauge의 `unit-foreign`), `schema::decode_type_takes_every_unit_of_the_table_it_is_given`.
    - `hbs_plan` `fx_gen::a_unit_of_two_meanings_is_ambiguous_where_it_is_written`.
    - `hbs_cli` `fx_gen::the_pack_types_and_what_fx_eng2_will_change`(`cell`).
- **D-25의 계획 몫 (GEN-X-10): 고침.**
  - 한계에 묶인 인자의 음수는 그 묶음의 `min`이 0보다 작을 때만 받는다. 실행 프로필과 목록 프로필 모두 그렇다.
  - 시험: `hbs_plan` `fx_gen::a_negative_value_is_taken_only_under_a_minimum_below_zero`, `hbs_cli` `fx_gen::...fx_eng2...`(`signed`).
  - `signed`는 지금 check 0, run 2다. 런타임 거절은 FX-ENG2가 바꿀 몫이라고 시험에 적었다.
- **D-27 (GEN-V-08, GEN-R-5): `features` 힌트는 고침. `[var]` 키 단위 합침은 요청.**
  - 층의 `features`가 바꾸는 층의 기능을 빠뜨리면 힌트 `features-dropped`(심각도 hint)가 선다. 힌트는 빠진 기능과 그 층 이름을 든다.
  - 시험: `hbs_bench` `chains`의 두 시험(기대를 바꿈), `hbs_cli` `fx_gen::an_added_board_runs_the_common_files_and_names_the_features_it_drops`.
  - `[var]` 합침은 구현했다가 되돌렸다. `ecu_b`가 `alive_id`를 물려받게 되어 범위 밖의 것이 깨지기 때문이다:
    - 설계 6.9 오류 말뭉치 `fixtures/s2/errors/cycle.hbt`와 `boot.messages`
    - `fixtures/s7/diagnostics/boot.en.messages`
    - `hbs_workspace/tests/derived/layers.rs`
- **GEN-R-15: 고침.**
  - 매니페스트 id 규칙의 예외는 id가 정확히 `std`인 팩뿐이다.
  - 타입 id도 팩 이름공간을 따른다. 이름공간 밖이면 `Registry::build`가 `type-id-invalid`를 내고 그 타입을 받지 않는다. 다른 팩의 같은 id를 지우지도 않는다.
  - 시험: `hbs_bench` `manifest_files::ids_keep_the_pack_namespace`(`std.extra`), `hbs_catalog` `build::a_type_id_outside_its_packs_name_space_is_refused`.
- **GEN-R-19: 고침.**
  - `hbs_plan::warn_record_lines(plan, limit)`가 기록 줄 수를 아래쪽으로 어림한다. 한계를 넘으면 테스트 제목에 경고 `record-lines-exceeded`를 단다.
  - 적재기가 `hbs_record::MAX_RECORD_LINES`로 이 함수를 부른다.
  - 시험: `hbs_plan` `fx_gen::a_test_that_writes_more_record_lines_than_a_record_holds_is_warned`, `hbs_cli` `fx_gen::a_common_edit_reaches_every_board_and_the_pack_and_record_limits_are_told`.
- **GEN-V-13의 첫째: 고침.**
  - `hbs check`가 프로젝트 `[pack]`이 고정한 팩의 레지스트리 문제를 종료 코드로 센다.
  - 시험: 같은 `fx_gen` 시험. 기술 파일에서 안전 동작의 `send`를 빼면 종료가 0에서 1로 바뀐다.
- **회귀 fixture: 넣음.**
  - `fixtures/s8/multi_profile/`에 GEN-V와 GEN-X를 합쳤다:
    - 보드 계열(nova_base, nova_a, nova_b)과 다른 보드 orion
    - 새 타입 넷(lab.dmm, lab.gpio, lab.cell, lab.gauge)
    - 팩 그룹 넷, 코드 명령 하나, 기술 파일
    - import하는 절차 파일, 공통 명령 파일
    - 테스트 파일 13개
  - 변형은 `fixtures/s8/multi_profile_variants/`에 있다. 바이트는 LF이고 ASCII다. 시리얼은 `EXAMPLE0001` 꼴이고 주소는 없다.
- **(뺌) FX-MRG 요청 2.** 지시대로 하지 않았다.

지금 동작을 박아 둔 시험 가운데 바꾼 것:
- `hbs_cli`
  - loader_cases: `the_listed_profiles_are_read_beside_the_run_s_profile`, `each_test_file_gets_the_listed_profiles_it_names`
  - `each_registry_problem_row_shows_its_line`의 `cli-problem-duptype`: 팩을 `dup`과 `dup.two`로 바꿈
  - `check::calls::the_listed_profiles_count_as_the_plan_finds_them`, `check::limits::import_and_listed_profile_keep_refusals_in_plan_findings`
- `hbs_plan`
  - `skeleton`의 심각도 두 개
  - `scenario_csv` 두 시험: 타입을 팩 이름공간 안으로 옮김
- `hbs_catalog`
  - `build::one_type_id_twice_is_neither…`: `acme2`를 `acme.two`로
  - `schema::a_unit_another_file_declared_is_foreign`를 `decode_type_takes_every_unit_of_the_table_it_is_given`로 바꿈
- `hbs_schema`: `unit::*`의 표
- `hbs_bench`: `chains` 두 시험, 종류 표 두 개

## 수용 기준별 근거
1. 회귀 fixture 시험 `crates/hbs_cli/tests/fx_gen/`의 일곱이 핵심 gate에서 돈다.
   - 이 시험들은 실제 `hbs.exe`와 실제 시뮬레이터를 쓴다.
   - 파일×프로필 칸마다 `fmt --check`, `check`, `plan`, `run --simulated`, `export junit|csv`를 돌린다.
   - 대조하는 것은 종료 코드, `[Simulation run]` 판정 줄, CSV의 핵심 칸(kind, 제목, 판정, dut)이다.
   - 변형은 셋이다: nova_b 삭제, nova_c 추가, 공통 그룹 편집. 여기에 기술 파일 깨기와 긴 soak 시험을 더했다.
2. 판단마다 지키는 칸:
   - D-19: `nova_can`, `selftest_listed`
   - D-20: `nova_can`×orion, `orion_io`·`limits_orion`×nova
   - D-21: 삭제 변형
   - D-22: `procedures`
   - D-23: `selftest_listed`
   - D-24: `cell`
   - D-25: `signed`
   - D-27: 추가 변형
   - GEN-V-13, GEN-R-19: 편집 변형
3. 공통 규칙 4:
   - 지적마다 "고침, 이의, 요청" 가운데 하나다(위).
   - 계약 문서는 판단대로 고쳤다. 모두 해당 절 안에 넣었고 파일 끝에는 붙이지 않았다:
     - `hbs_cli.md` 20.4 A6·A8·A10, 20.5의 4, 20.8, 20.13, 20.15·20.16
     - `hbs_plan.md` 표면, 4.1, 4.10의 7·20, 4.12
     - `hbs_bench.md` 17, 24, 25
     - `hbs_catalog.md` 16.7, 16.10, 23.4의 6
     - `hbs_schema.md` 4.5, 4.6
     - `hbs_files.md` 37
   - 사람이나 장비가 필요한 확인은 없다.
   - 핵심 gate는 PASS다.

## 설계 결정과 이유
- **공개 표면은 넓히기만 했다.** `PlanInput`, `DutInput`, `Listed`, `UnitTable`, `DutProfile`은 그대로다. 다른 크레이트가 구조체 리터럴로 짓기 때문이다.
  - 먼 층은 새 `ProcedureLayers`와 `build_with` 계열로 받는다.
  - D-21의 "없음"은 입력에서 빼는 것으로 나타낸다. `Listed`에 갈래를 더하지 않았다.
- **D-22 실행 몫.** `run_inputs.rs`를 고칠 수 없다. 기록에 없는 입력으로 도는 숨은 상태를 막으려고, 쓰이는 줄이 있을 때만 "쓸 수 없음(이유)"로 멈춘다.
- **D-24.** 팩 단위가 보이는 범위의 규칙은 팩을 아는 레지스트리에 둔다. 시뮬레이터 쪽 복호와 어긋나지 않게 하려는 것이다.
- **D-20.** 쓰이는지를 이름 글자로 추측하지 않는다. 결합기가 실제로 그 역할을 부를 때 표시한다(`role_of`).
- **D-23.** 결합하지 않는 목록 프로필에 대해서는 역할 낱말을 구문으로 모은다. 모으는 것은 동작과 `start`의 역할, 읽기의 역할, `call`의 낱말 인자다. 넓게 모으는 쪽이 안전한 쪽이다.
- 새로 지은 화면·명령줄 라벨(영어 / 한국어). 상태 낱말은 새로 짓지 않았다:
  - "DUT profile {p}: its procedure file has no group {g}." / "DUT 프로필 `{p}`의 절차 파일에 그룹 `{g}`이 없다."
    - 절차 파일이 없을 때: "… names no procedure file, so it has no group {g}." / "… 절차 파일이 없어 그룹 `{g}`도 없다."
  - "DUT profile {p}: missing (there is no profile of this name). The test runs on the other profiles of this line." / "DUT 프로필 `{p}`이 없다(…). 이 테스트는 이 줄의 다른 프로필로 돈다."
    - 읽지 못할 때: "… could not read it: {reason}. …" / "…을 읽지 못했다: {reason}. …"
  - 역할 세 글: "DUT profile {p} does not declare the role {r}.", "… gives the role {r} the type {t}, not {u}.", "In DUT profile {p} the role {r} does not need the group {g}."
    - 한국어 짝: "DUT 프로필 `{p}`에 역할 `{r}`이 없다.", "…은 역할 `{r}`에 타입 `{t}`를 준다(`{u}`가 아니다).", "…의 역할 `{r}`의 needs에 그룹 `{g}`이 없다."
  - 모호한 단위: "Unit {s} is ambiguous: the packs {packs} declare it with different meanings." / "`{s}` 단위는 모호하다: 팩 {packs}가 서로 다른 뜻으로 선언했다."
  - 기능 힌트: "features: these inherited features are not in this profile's features: …" / "features: 물려받은 기능 가운데 이 프로필의 features에 없는 것: …"
  - 타입 이름공간: "Type {t} is outside the name space of pack {p}: …" / "타입 `{t}`가 팩 `{p}`의 이름공간 밖이다: …"
  - 기록 줄: "A run of this test writes at least {n} record lines; a record holds {m}. …" / "이 테스트의 실행은 기록 줄을 적어도 {n}개 쓴다. …"
  - 실행 멈춤: "hbs: --dut: Unavailable (the plan runs lines of procedure files the record of this version cannot name …)" / "hbs: --dut: 쓸 수 없음(계획이 이 판의 기록이 적지 못하는 절차 파일의 줄을 돌린다 …)"

## gate 출력
```
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_files, hbs_plan, hbs_schema]; crate entries [hbs_cli, hbs_engine, hbs_simhost]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 43 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1928 file(s) from 42 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 568 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 동작이 바뀐 것: `decode_type`이 `unit-foreign`을 내지 않는다. 그 규칙은 `Registry::build`로 옮겼다.
- 아직 안 되는 것(fixture에 지금 동작을 기대로 적었다):
  - D-20의 선택 몫
  - D-22의 기록 머리. 지금은 run 2로 멈춘다.
  - D-24의 같은 선언 합침과 멤버 단위 유지
  - D-27의 `[var]` 합침
  - 실행 프로필 자신의 `role-undeclared` 글에는 프로필 이름이 없다. 전부터 있던 고정 글이다.
  - FX-ENG2 몫: `signed`와 `code`의 run 2
- 전체 gate에서 볼 것: G 차선 시험(`hbs_workspace`, `hbs_view_*`)에 바뀐 동작에 기대는 것이 있을 수 있다. 예를 들면 다음 동작들이다:
  - 경고가 된 `dut-profile-*`
  - 제품 단위 일곱이 더해져 바뀐 단위 목록
  - 음수 한계
  - 쓰이지 않는 역할
- 워크스페이스 전체 `cargo check --all-targets --all-features`는 통과했다.
- 루트 `fixtures/`의 기존 파일은 바꾸지 않았다. 새로 더한 것은 `fixtures/s8/` 하나다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. **D-20의 선택 몫.** `--test`·`--tag` 선택으로 고르지 않은 테스트만 쓰는 역할도 오류가 아니게 하려면 선택이 계획까지 와야 한다. 지금 `run.rs`의 `loader::Request`에는 선택이 없다. FX-STOP 범위라서 하지 않았다.
2. **D-22의 기록 머리.** FX-STOP 뒤에 다음을 해야 한다:
   - `run_inputs.rs`가 `procedure`를 여러 개 적는다(실행 프로필 절차 파일 모두와 그 import).
   - `hbs_files::RunInputFiles.procedure`를 목록으로 바꾼다.
   - 그다음 `loader.rs`의 `unlisted_procedures` 멈춤을 지운다. `tests/fx_gen`의 `procedures` 기대(run 2)도 바꾼다.
3. **D-24.** 다음 두 가지가 필요하다:
   - 같은 차원·배율 선언을 하나로 보려면 `hbs_simhost` `tests/start/mod.rs` 798행 근처의 "rpm declared twice" 기대를 바꿔야 한다.
   - 모호한 기호를 쓰지 않는 멤버를 남기려면 `hbs_catalog` 복호기가 부분 복호를 해야 한다. 설계 판단이 필요하다.
4. **D-27의 `[var]` 키 합침.** 다음을 함께 바꾸는 꾸러미가 필요하다:
   - `fixtures/s2/errors/cycle.hbt`와 `boot.messages`, `fixtures/s7/diagnostics/boot.en.messages`
   - 설계 6.9의 `ecu_b` 예시
   - `hbs_workspace/tests/derived/layers.rs`
   - 그리고 `hbs_bench` `fixtures::dut_ecu_b`, `layer.rs`의 `Part::Vars`를 키별로
5. **FX-GEN-W.** 작업공간 몫이다: `build_with`, 목록 프로필의 절차 파일, D-21의 「DUT 프로필과 벤치」 층, `hbs_workspace.md`의 목록 프로필 절, GEN-X-05.
6. **FX-ENG2.** 가드의 D-25 규칙과 `host_only`(D-8)가 들어가면 `tests/fx_gen`의 `signed`와 `code` 칸 기대를 바꾼다. 그 칸 주석에 적어 두었다.

REPORT FX-GEN 0b1dc41d106eb927c8a1e8425dd22bc72352354c gate=PASS
