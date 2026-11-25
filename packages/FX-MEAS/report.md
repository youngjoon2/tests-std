# FX-MEAS 보고
- rev: 16 | package: FX-MEAS | status: done
- branch: pkg/FX-MEAS | commit: 6ffd1a9b38b83178b9bcc22c6b59e62cebd1b0d2 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일이다. 괄호 안은 시험이 잡는 변이다. 새 기능이라 고치기 전 코드에서는 시험이 쓰는 표면(`export_lines`, `--format csv-lines`, `role.<r>.rail.<f>`)이 없어 컴파일되지 않거나 거절된다.

**GEN-R-17 (내보내기에 측정값·한계·단위가 없다): 명령줄 몫은 고침. 결과 화면 몫은 요청(리드에게 요청 1).**
- 새 형식은 줄 단위 CSV다. `hbs_record::export_lines`와 `RecordLines`, `LINE_EXPORT_VERSION` 1이고, 명령줄은 `hbs export <폴더> --format csv-lines`다.
  - 판정 줄(`verdict`)과 측정 줄(`let`)마다 한 행이고 기록 순서다.
  - 행에 싣는 것: 테스트(파일, `test` 줄, `id`, 제목), 기록 줄 번호 `n`, 입력 사본의 그 줄(`line_file`, `line`, `text`), 종류(`verdict`/`measurement`), `part`(`setup`/`body`/`teardown`), `mode`, `let`의 이름, 판정과 이유, 잰 값과 단위, 출처(`origin`)와 원천(`source`, `rehearsal`), 표본 수, 경계(`op`, `min`, `min_unit`, `min_from`, `max`, `max_unit`, `max_from`), 시계와 증거 구간(`clock`, `from_ns`, `to_ns`), `dut`.
  - 기록에 없는 값은 빈 칸이다. 0이나 기본값으로 채우지 않는다.
  - 머리 행과 `export_version` 열이 있다. UTF-8, BOM 없음, CRLF이고, 따옴표 규칙은 판 2의 CSV와 같다.
- 판 2(JUnit, CSV)의 바이트와 `EXPORT_VERSION`은 그대로다. 기존 손 기준 시험이 모두 통과한다.
- 시험(`hbs_record` `tests/lines/`):
  - `the_line_report_of_a_record_of_version_1_is_the_hand_report`: 판 1 `suite`의 출력이 손 기준 `LINES_SUITE`와 바이트로 같다 (변이: `let` 행 빠짐, 열 자리 바뀜, 단위 없는 값, `never` 줄이나 미평가 줄의 칸을 채움).
  - `the_line_report_of_a_record_of_version_3_is_the_hand_report`: 판 3 `sim_lost`가 `LINES_SIM_LOST_CUT`과 같다 (변이: 표본이 없는 줄에 값이나 시각을 지음, 끊긴 줄의 경계 빠짐).
  - `a_record_without_lines_is_the_header_row_and_version_2_keeps_its_bytes` (변이: 테스트 자체의 행, 판 2 바이트가 바뀜).
  - `each_form_of_a_condition_gives_the_ends_it_writes` (변이: 배타 경계를 다른 끝에 둠, 허용 오차를 계산해 끝으로 씀, 참조 끝을 프로필에서 채움, 16진 정수를 다른 진법으로 씀, 따옴표 처리 빠짐).
  - `a_row_holds_what_its_line_recorded_and_nothing_else` (변이: 값을 0이나 기본값으로 바꿈, 모르는 단위를 버림, 계획한 줄 대신 주인 줄, 그룹 파일 대신 테스트 파일, 팩 파일의 줄 때문에 실패하거나 글을 지음).
  - `the_scopes_own_their_lines_and_other_lines_are_no_rows` (변이: 파일 범위의 줄에 앞 테스트를 붙임, 동작·읽기 줄이 행이 됨).
  - `a_missing_or_wrong_copy_and_a_line_it_does_not_hold_fail_the_report` (변이: 사본이 없는데 빈 글로 내보냄).
- 시험(`hbs_cli` `tests/fx_meas/`, 실제 `hbs.exe`):
  - `the_line_report_of_hand_records_of_versions_1_and_3_is_the_hand_report`: 판 1 `suite`, 판 3 `sim_lost`, 판 3 `rails`가 손 기준과 바이트로 같다. `--lang` 없음·`en`·`ko`에서 같다 (변이: 형식을 받지 않음, 언어를 따르는 바이트).
  - `a_real_run_of_the_rails_test_gives_the_hand_report_of_its_record`: `rails.hbt`를 `board_a`로 실제로 돌린 실행의 출력이 `LINES_RAILS`와 같다. 손 기록이 엔진이 쓰는 기록이라는 확인이다 (변이: 아무 실행도 쓰지 않는 손 기록).
  - `the_other_formats_stay_and_an_unknown_one_is_a_usage_error` (변이: `csv`가 새 형식으로 바뀜, `lines`·`csv-line`·`CSV-LINES`를 받음).

**GEN-V-09 (공통 테스트가 보드의 레일을 이름 없이 가리킬 수 없다): 고침.**
- `DutProfile::value_at`에 `role.<r>.rail.<nominal|min|max|max_current>`를 더했다. 그 역할이 `feeds`로 대는 레일의 값이다.
  - `feeds`가 없거나 그 레일이 프로필에 없으면 `Missing`이다.
  - 프로필에 없는 역할과 다른 `role` 경로는 지금 규칙대로 `NotAValue`다.
- `values()`는 그 경로를 이미지 뒤, 역할 차례로 낸다. 완성에도 나온다.
- `hbs_plan`은 바꾼 코드가 없다. 다른 `$dut.` 값처럼 `value_at`으로 읽고 `Missing`과 `NotAValue`는 `dut-value-missing`이다. 완성의 손 표 `completion_cases()`의 두 경우(`dut_values_of_the_type`, `references_in_a_group`)에 `$dut.role.main.rail.*` 셋을 더했다.
- 회귀 fixture: `all_boards.hbt`의 `watch always main.voltage > $dut.var.rail_floor`를 `$dut.role.main.rail.min`으로 바꿨다. 세 프로필(`nova_base`, `nova_b`, `orion`)에서 겹쳐 적던 `rail_floor`를 지웠다. 값은 모두 그 레일의 `min`과 같았다.
- 시험:
  - `hbs_bench` `dut_values`
    - `a_role_reads_the_four_fields_of_the_rail_it_feeds` (변이: `NotAValue`(지금의 틈), 다른 레일이나 필드)
    - `a_role_without_feeds_is_missing_and_other_role_paths_are_no_value` (변이: 모르는 역할이나 필드가 값이 됨, `feeds` 없는 역할이 `NotAValue`이거나 다른 레일이 됨)
    - 바꾼 `values_lists_every_readable_path_in_order` (변이: 완성에 경로가 없음)
  - `hbs_plan` `scenarios::binding::fx_meas`
    - `a_condition_over_the_rail_a_role_feeds_binds_that_rails_values` (변이: `dut-value-missing`, 다른 레일의 값)
    - `a_role_without_feeds_and_an_unknown_role_are_dut_value_missing`. 이미 맞던 동작을 지키는 시험이다 (변이: `feeds` 없는 역할이 아무 레일이나 읽음)
    - `completion_offers_the_rail_of_each_role_that_feeds_one` (변이: 완성에 없음, `feeds` 없는 역할을 냄)
  - `hbs_cli` `fx_meas::the_common_test_reads_the_rail_each_board_feeds_on_all_five_boards`: 다섯 보드(`nova_base`, `nova_a`, `nova_b`, 추가 변형의 `nova_c`, `orion`)마다 실제 `hbs.exe`와 시뮬레이터로 돈다.
    - `check` 0이다.
    - `plan`이 그 보드의 레일을 묶는다: `$dut.role.main.rail.min(9 V)`, nova_b는 `18 V`, orion은 `4.5 V`.
    - `run`은 0이고, 판정 줄 다섯이 손 기대와 같다(nova_c·orion은 Light 건너뜀).
    - 줄 단위 내보내기에서 watch 줄이 `watch_always`, `pass`, 그 보드의 전압, `op` `>`, `min_from` `role.main.rail.min`이고, 측정 `v` 세 행이 있다.
    - 변이: 경로 거절, `nova_b`가 부모 층의 9 V를 읽음, 보드의 실행이 바뀜, 경계의 출처가 보고에 없음.

**정리(판정 「FX-CLEAN의 요청에 대한 판정」 1): 고침.**
- `hbs_plan`의 `pub use hbs_schema::language::LocalizedText`를 지웠다.
- `hbs_knowledge_mcp`의 `[dependencies]`에 `hbs_schema`를 더했다. 같은 줄은 `[dev-dependencies]`에서 옮겼고, `calculate.rs`가 `hbs_schema::language::LocalizedText`를 부른다.
- `hbs_plan.md` 2절의 예외 문장과 표면 줄을 지웠다. `hbs_knowledge_mcp` 시험이 통과한다.

## 수용 기준별 근거
1. **공통 4절 1.** 위와 같다. GEN-R-17의 결과 화면 몫만 범위 밖이라 요청했다.
2. **공통 4절 2.** 걸린 D-* 판단은 없다. 지시의 판단 1~3대로 계약을 고쳤다. 절은 다루는 절 곁에 두었다.
   - `hbs_record.md`: 「내보내기 판 2」 아래 「줄 단위 내보내기 판 1」
   - `hbs_cli.md`: 「기록 내보내기 (계약 50)」 아래 FX-MEAS 절, 그 절의 표면 문장
   - `hbs_bench.md`: 18절 표와 18.1
   - `hbs_plan.md`: 2절, 3.3, 8절의 완성 표 문장
   - `docs/spec/scenario-and-export.md`
3. **공통 4절 3.** 사람, 장비, 스크린샷, sleep, 합성 입력을 쓰는 시험은 없다.
4. **공통 4절 4.** 최종 트리의 핵심 gate는 PASS다(아래).
5. **지시의 수용 기준 1.** 손 기준 기록의 출력이 손 기준과 바이트로 같다: 판 1 `suite`, 판 3 `sim_lost`와 `rails`. `hbs_record`와 실제 `hbs.exe` 양쪽에서 확인했다.
6. **지시의 수용 기준 2.** 실제 `hbs.exe export` 몫은 충족했다. 결과 화면의 내보내기는 범위 안에서 지을 수 없다(리드에게 요청 1). 그래서 "같은 바이트"는 아직 화면 쪽이 없다.
7. **지시의 수용 기준 3.** 값, `feeds` 없음, 역할 없음, 완성의 시험이 모두 있다: `hbs_bench`, `hbs_plan`.
8. **지시의 수용 기준 4.** 다섯 보드 시험이 있다. 위 `fx_meas` 다섯 보드 시험이다.

## 설계 결정과 이유
- **경계는 입력 사본이 쓴 그대로다.**
  - 판정 줄(`verdict`)에는 경계 멤버가 없다(`hbs_record.md` 4.2). "기록 줄에 있는 경계"는 없다.
  - 그래서 판 2가 `expected`를 읽는 같은 입력 사본에서 조건을 `hbs_script::parse`로 쓴 그대로 읽는다.
    - `in L .. H`는 두 끝이다. `>=`, `>`는 `min`이고 `<=`, `<`는 `max`다. 포함인지는 `op`가 말한다.
    - `==`, `!=`(허용 오차 포함), `contains`, `matches`, 사건은 끝이 없다.
  - 참조 끝은 값이 비고 출처 칸에 경로가 든다: `$dut.<경로>`는 `rail.vbat.max` 꼴(한계 항목의 `limit`과 같다), `$이름`은 `$이름`.
  - 허용 오차의 끝은 계산해야 나오므로 싣지 않는다. 계획이나 프로필에서 다시 계산하지 않는다(판단 2).
  - 리드가 "기록에 경계가 있다"고 본 것과 다르므로 「계약과 다른 점」에도 적는다.
- **`RunResult`에 멤버를 더하지 않았다.**
  - `RunResult`, `TestResult`, `LineResult`는 범위 밖의 `hbs_cli/src/output.rs` 시험이 구조체 식으로 짓는다. 멤버를 더하면 그 크레이트가 깨진다.
  - 손 결과 fixture 스물여 개에도 모든 줄의 값을 손으로 적어야 한다.
  - 그래서 줄을 따로 모은다(`RecordLines::push`). 접는 읽기의 `observe`에 붙어 기록 전체를 쥐지 않는다.
- **머리의 입력에 없는 파일의 줄.** 팩의 그룹 파일(`lab.check_voltage`)은 실행에 사본이 없다. 머리는 팩만 적는다. 그 줄은 `line_file`이 다이제스트이고 `text`와 경계가 빈 칸이며, 실패하지 않는다. 머리가 적은 입력의 사본이 없거나 다르면 판 2처럼 실패한다. 다섯 보드 실행에서 처음 재현했다(실패 원인 `could not read`).
- **명령줄 형식 이름은 `csv-lines`다.** CSV임이 이름에 보인다.
  - `ExportKind`(`Report(ExportFormat)` | `Lines`)는 `hbs_cli/src/export.rs`에 두었다. `hbs_record::ExportFormat`에 갈래를 더하면 `export()`가 그 갈래를 지을 수 없다.
  - `export_record`는 `impl Into<ExportKind>`를 받는다. 범위 밖 `run.rs` 시험의 `ExportFormat` 호출과 `main.rs`는 그대로다.
- **CRLF 손 기준은 Rust 상수다.** 이 환경의 편집 도구로는 CR 바이트를 파일에 쓸 수 없다.
  - 그래서 손 기준 CSV는 `hbs_record::fixtures`의 `LINES_*` 상수로 썼다. CRLF는 탈출 `\r\n`으로 썼고, 행마다 한 줄이다.
  - 손 기록(`rails.run.jsonl`)과 테스트 파일은 `fixtures/s9/measurements/`에 있다.
- **`rails.run.jsonl`의 머리.** `input_digest`는 가짜 `sha256:000…`이다. 경로는 손으로 `tests/rails.hbt`, `duts/board_a.*`로 적었다. 내보내기는 이 값들을 읽지 않는다. 실제 실행과의 비교 시험이 줄들을 확인한다.

새 화면·명령줄 라벨은 없다. 새 상태 낱말도 없다. 열 이름과 형식 철자(`csv-lines`, `verdict`, `measurement`, `setup`/`body`/`teardown`)는 기계 철자다.

## gate 출력

최종 트리(커밋 6ffd1a9)의 핵심 gate다(`D:\hbstudio-wt\g2\target\fxmeas-gate2.log`):
```
[gate] Selection: owners of changed files [hbs_bench, hbs_cli, hbs_knowledge_mcp, hbs_plan, hbs_record]; crate entries [hbstudio, hbs_cli]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 12 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2407 file(s) from 64 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 633 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
gate 밖에서 `hbs_workspace`, `hbs_view_source`, `hbs_view_command`의 시험도 돌렸고 모두 통과했다. `values()`와 회귀 fixture를 읽는 G 차선이다.

## 계약과 다른 점, 남은 것
- **판정 줄에 경계가 없다.** 경계는 입력 사본이 쓴 비교에서 읽는다(설계 결정 1).
  - `$dut.`·`$이름`으로 쓴 끝은 값이 비고 출처만 있다. 허용 오차의 끝은 없다.
  - 회귀 fixture의 `$dut.var.tp_nominal +- 5 %` 같은 생산형 줄은 경계 값을 싣지 못한다. 값을 실으려면 엔진이 판정 줄에 푼 경계를 적어야 한다(요청 4).
- **팩의 그룹 파일 줄.** 사본이 없어 글과 경계가 빈 칸이다.
- **판 2에 남은 결함(코드를 읽어 확인, 실행 안 함).** `export()`의 실패 근거는 결정한 줄의 사본을 읽는다. 결정한 줄이 팩의 그룹 파일에 있는 실패한 테스트(예: `call lab.check_voltage`의 `expect`가 실패)는 사본이 없어 `hbs export --format junit|csv` 전체가 `InputUnavailable`로 실패한다. 판 2 바이트를 그대로 두라는 지시라 고치지 않았다(요청 6).
- **`values()`가 역할 경로를 낸다.** 범위 밖 `hbs_cli/src/bench/observation.rs`의 벤치 관찰 항목에 `role.<r>.rail.*`의 `ProfileValue`가 더해진다. `hbs_cli` 시험은 모두 통과했다.
- **바꾼 루트 fixture**(공통 규칙 3절):
  - `fixtures/s8/multi_profile/tests/all_boards.hbt` 48행
  - `fixtures/s8/multi_profile/duts/nova_base.dut.toml`, `nova_b.dut.toml`, `orion.dut.toml`(`var.rail_floor` 지움)
- **새 fixture 폴더**(README에 옮길 설명):
  - 폴더: `fixtures/s9/measurements/`
  - 담는 것:
    - `rails.hbt`(LF, 테스트 파일): 파일 준비의 판정 줄, `let`, `$dut.role.main.rail.min .. max`, 쓴 상한, 허용 오차, `$floor`, 실패한 범위와 미평가
    - `rails.run.jsonl`(기록 판 3, `board_a` 시뮬레이션 실행)
  - 손으로 썼다. `input_digest`는 가짜다.
  - 읽는 시험:
    - `hbs_cli` `tests/fx_meas`(실제 `hbs.exe` 내보내기, 실제 실행과 비교)
    - `hbs_record::fixtures::LINES_RAILS`의 손 기준
- **결과 화면의 내보내기**(수용 기준 2의 화면 몫)는 하지 않았다. 계약 문서(`hbs_record.md`, `scenario-and-export.md`)에 아직 없다고 적었다. `hbs_view_results`, `hbstudio`는 바꾸지 않았다.

## 의존성과 lock 변경
- `crates/hbs_knowledge_mcp/Cargo.toml`: `hbs_schema`를 `[dev-dependencies]`에서 `[dependencies]`로 옮겼다(워크스페이스 의존, 계층 허용).
- `Cargo.lock`: 바뀌지 않았다(이미 dev 의존이라 의존 셋이 같다).

## 리드에게 요청
1. **결과 화면의 줄 단위 내보내기(GEN-R-17의 화면 몫, 수용 기준 2).**
   - 범위 안에서는 지을 수 없다. 화면 바이트는 `hbs_runs::RunResults::export(format)` → `hbs_record::export(header, result, format, load)`가 짓는다. 그 모델은 이 형식이 읽는 줄(통과한 줄의 값, `let` 줄, `n`)을 쥐지 않는다. 파일도 `hbs_runs::Runs::export_record`가 쓴다.
   - 필요한 것(`hbs_runs` 범위):
     - 기록을 읽을 때 `observe`로 `hbs_record::RecordLines`를 모아 `RunResults`에 둔다.
     - 줄 단위 형식을 받는 내보내기 종류(예: `hbs_record`에 형식 enum, 또는 `hbs_cli`의 `ExportKind` 같은 것)를 둔다.
     - 그 형식이면 `hbs_record::export_lines`를 부른다.
   - 그다음 `hbs_view_results`의 단추와 `hbstudio`의 팔레트 명령(`commands_wave3.rs`, 범위 밖)이 필요하다. 라벨 제안: `Export line CSV` / `줄 단위 CSV로 내보내기`, 팔레트 `Results: Export selected record as line CSV` / `결과: 선택한 기록을 줄 단위 CSV로 내보내기`.
   - 시험 기준은 `LINES_RAILS`와 같은 바이트다.
2. **사용법 줄.** 다음을 `--format junit|csv|csv-lines`로 고쳐야 한다:
   - `hbs_cli/src/main.rs`의 `EXPORT_USAGE`와 영어 줄
   - 그 줄을 박아 둔 `tests/fx_cli/mod.rs` 85·99행(범위 밖)
3. **`hbs_cli/src/lib.rs`에서 `export::ExportKind`를 다시 내보내기**(범위 밖). 지금은 크레이트 밖에서 이름으로 닿지 않는다.
4. **판정 줄의 경계(계약 변경 후보).** 엔진이 판정 줄에 푼 경계와 그 출처를 적는 기록 판 4(`hbs_engine`, `hbs_wire`, `hbs_record`)가 있으면, `$dut.`·`$이름`·허용 오차의 경계 값도 기록에서 옮길 수 있다.
5. **`fixtures/README.md`에 `fixtures/s9/measurements/`의 설명을 옮긴다**(위 「계약과 다른 점」).
6. **판 2 실패 근거와 팩 파일**(위 「판 2에 남은 결함」). 결정한 줄이 머리에 없는 파일에 있으면 실패 대신 그 줄의 글을 비우는 규칙이 필요하다. 판 2 바이트가 바뀌는 경우만 해당한다.

REPORT FX-MEAS 6ffd1a9b38b83178b9bcc22c6b59e62cebd1b0d2 gate=PASS
