# FX-MEAS2 보고
- rev: 16 | package: FX-MEAS2 | status: blocked
- branch: pkg/FX-MEAS2 | commit: 2cb1e61bea0198b2e98d2fafbfd4fdcc7fba3dba | gate: FAIL

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

막힌 것은 하나다. 팔레트 명령을 하나 더하면 범위 밖 `crates/hbstudio/tests/scenario/commands.rs`가 세는 명령 수(`+ 7`)가 맞지 않아, 그 시험 하나만 실패한다. 그래서 커밋을 둘로 나눴다.

- `c477f1ff40df7c16fffdd4d4634d4d1d4c564e3a`: 팔레트 명령을 뺀 전부. 핵심 gate PASS.
- `2cb1e61bea0198b2e98d2fafbfd4fdcc7fba3dba`: 팔레트 명령과 그 시험, `hbstudio.md`. 핵심 gate는 그 시험 하나로만 FAIL.

아래 「gate 출력」과 「리드에게 요청 1」에 있다.

## 변경 요약

지적마다 한 일이다. 괄호 안은 시험이 잡는 변이(고치기 전 코드에서 시험이 실패하는 방식)다.

**FX-MEAS 요청 1 (결과 화면의 줄 단위 내보내기, 판정 97의 진입점): 고침. 팔레트 몫만 두 번째 커밋이고, 그 커밋의 gate는 FAIL이다(요청 1).**
- 한 짓기(판단 1).
  - `hbs_record`에 `ExportKind { Report(ExportFormat), Lines }`와 `export_report(header, run, lines, kind, load)`를 더했다.
  - `hbs_cli`의 `ExportKind`(FX-MEAS)는 이 타입으로 옮겼다. `hbs_cli::export_record`와 `hbs_runs::RunResults::export`가 둘 다 `export_report`를 부른다. 화면 쪽에 따로 짓는 코드는 없다.
- 모델(`hbs_runs`).
  - 기록을 여는 읽기가 줄마다 `RecordLines::push`도 한다. 모은 줄은 `RunResults::record_lines()`(`Option`, `Arc`)다.
  - `RunResults::export`와 `Runs::export_record`는 `impl Into<ExportKind>`를 받는다. `ExportFormat`으로 부르던 곳은 그대로 된다.
  - 읽지 않고 지은 결과(`RunResults::new`)의 줄 단위 내보내기는 새 갈래 `ExportFailure::LinesNotRead`다. 머리 행만 있는 보고를 짓지 않는다.
- 결과 보기(`hbs_view_results`).
  - `RecordAction::ExportLines`와 단추 [줄 단위 CSV로 내보내기]를 [CSV로 내보내기] 바로 뒤에 더했다. `ALL`은 15개다.
  - 이유, 경로 창, 벤치 경고, 바꾸기 물음, 실행 폴더 거절은 다른 두 내보내기와 같다.
  - 창이 제안하는 이름은 `<실행 폴더>-lines.csv`다.
- 팔레트(`hbstudio`, 두 번째 커밋): `결과: 선택한 기록을 줄 단위 CSV로 내보내기`(`hbstudio.results.export_lines`).
- 시험.
  - `hbs_runs` `results::fx_meas2`
    - `the_line_report_of_a_read_record_is_the_hand_report_of_hbs_export`: 판 1 `suite`와 판 3 `rails`가 `LINES_SUITE`, `LINES_RAILS`와 같다. 판 2 바이트는 그대로다 (변이: 줄을 모으지 않는 읽기, 다른 짓기, 형식이 뒤바뀜)
    - `a_record_built_without_a_read_has_no_line_report` (변이: 머리 행만 있는 보고, 한 언어만의 글)
    - `the_line_report_is_written_to_the_chosen_file` (변이: 쓰기가 다른 종류의 바이트를 씀)
  - `hbs_view_results` `results::fx_meas2::the_selected_record_is_exported_as_the_line_csv_of_hbs_export`: 한국어 창과 영어 창. 단추가 그려지고, 이유(`고른 기록 없음`, `기록을 내보내는 중`), 경로 창의 폴더, 바이트 `LINES_RAILS`, 알림의 글을 본다 (변이: 화면에 줄 단위 내보내기가 없음, 판 2 CSV를 씀, 화면 언어를 따르는 바이트)
  - `hbs_view_results` 단위 시험 `view::export::offered::the_line_report_is_offered_beside_the_records_csv_and_named_in_both_languages` (변이: CSV 이름 자리에 제안. 창 없는 플랫폼은 제안 이름을 시험에 보이지 않아 단위 시험으로 둠)
  - `hbstudio` `fx_meas::the_palette_exports_the_selected_record_as_its_line_csv`: 기록 없이 꺼진 이유, 켜짐, 경로 창의 폴더, 고른 파일의 바이트가 `LINES_RAILS` (변이: 팔레트에 없음, 시험이 `no palette row`로 실패)
  - `hbstudio` `fx_meas::the_line_export_row_is_in_the_windows_language` (변이: 한 언어만의 행)

**FX-MEAS 요청 2 (사용법 줄): 고침.**
- `hbs_cli/src/main.rs`의 `EXPORT_USAGE`와 영어 줄을 `--format junit|csv|csv-lines`로 바꿨다. 도움말도 같은 줄을 쓴다.
- 시험
  - `fx_cli::help_shows_every_command_and_usage_line_in_the_chosen_language`의 두 줄을 새 줄로 바꿨다 (변이: 옛 `junit|csv`)
  - 새 `fx_meas::a_usage_error_of_export_names_the_three_formats_in_the_chosen_language`: 사용법 오류 뒤의 마지막 줄을 언어 선택 없음, `en`, `ko`에서 본다 (변이: 옛 줄, 다른 언어)

**FX-MEAS 요청 3 (`ExportKind` 다시 내보내기): 고침.** `hbs_cli/src/lib.rs`가 `ExportKind`를 내보낸다. 타입은 `hbs_record::ExportKind`다.

**FX-MEAS 요청 6 (판 2 근거 줄이 팩의 그룹 파일에 있으면 실패하던 결함): 고침.**
- 먼저 재현했다. `fixtures/s8/multi_profile`의 `nova_base`로 새 `group_fail.hbt`를 실제 `hbs.exe`와 시뮬레이터로 돌렸다. `lab.check_voltage`의 창(팩 `commands/check.hbt` 10행)이 3.3 V로 실패한다.
  - 그 결과 고치기 전 `hbs export --format csv`가 종료 2로 끝났다: `Input sha256:65e3…: …\inputs\65e3…: could not read`.
- `hbs_record::export`가 바뀌었다. 결정한 줄이 머리의 입력에 없는 파일에 있으면 사본을 묻지 않고 `expected`를 빈 글로 둔다. CSV는 빈 칸, JUnit은 `expected=""`다.
  - `evidence_line`, `observed`, `origin`은 그대로 싣는다.
  - 머리가 적은 입력은 사본이 없거나 다르거나 그 줄이 없으면 지금처럼 실패한다.
  - 줄 단위 보고의 `text` 규칙(`files.contains_key`)과 같다.
- 새 손 기록 `fixtures/s9/measurements/group_fail.run.jsonl`과 손 기준 출력 `hbs_record::fixtures::GROUP_FAIL_CSV`, `GROUP_FAIL_JUNIT`을 손으로 썼다.
- 시험
  - `hbs_record` `group_evidence::a_deciding_line_in_a_file_the_header_does_not_list_has_no_text_and_the_report_goes_on`: 두 형식에서 빈 `expected`를 본다. 그 파일의 사본은 묻지 않는다. 나머지 바이트는 같은 기록을 테스트 파일에서 결정한 것과 줄 번호·글만 다르다 (변이: 고치기 전 코드는 그 사본을 묻고 글을 쓴다. 로더가 사본을 안 주면 `InputUnavailable`이다)
  - `group_evidence::a_deciding_line_in_a_file_the_header_lists_still_needs_its_copy`: 사본이 없으면 실패, 다르면 `DigestMismatch`, 줄이 없으면 `MissingTest`, 있으면 그 글 (변이: 예외를 머리가 적은 파일까지 넓힘)
  - `group_evidence::each_kind_of_report_is_its_own_functions_report`: 종류마다 그 함수의 바이트와 실패 (변이: 종류가 뒤바뀜)
  - `hbs_cli` `fx_meas::group_file::the_report_of_a_test_that_failed_in_a_packs_group_file_is_the_hand_report`: 실제 `hbs.exe`, 두 형식, 세 언어 선택 (변이: 종료 2)
  - `hbs_cli` `fx_meas::group_file::a_real_run_that_fails_in_a_packs_group_gives_the_hand_report`: 실제 실행의 두 형식이 손 기준과 바이트로 같다 (변이: 고치기 전 종료 2. 엔진이 쓰지 않는 손 기록)
  - `hbs_runs` `results::fx_meas2::a_test_that_failed_in_a_packs_group_file_is_exported_from_the_screen` (변이: `ExportFailure::Input`)
  - `hbs_view_results` `results::fx_meas2::a_test_that_failed_in_a_packs_group_file_is_exported_as_csv` (변이: `내보내기 실패 · 입력 …` 알림)

## 수용 기준별 근거
1. **공통 4절 1.** 위와 같다. 팔레트 명령만 범위 밖 시험 때문에 두 번째 커밋의 gate가 FAIL이다(요청 1).
2. **공통 4절 2.** 걸린 D-* 판단은 없다. 지시의 판단 1~4대로 계약을 고쳤다. 절은 다루는 절 곁에 두었다.
   - `hbs_record.md`: 「내보내기 판 2」의 「실패의 근거」 하위 항목, 「줄 단위 내보내기 판 1」의 진입점과 그 아래 「FX-MEAS2 · 한 짓기와 결과 화면」
   - `hbs_runs.md`: FX-RES 절의 표면 두 줄과 그 아래 FX-MEAS2 하위 절
   - `hbs_view_results.md`: FX-RES 절의 단추 줄과 그 아래 FX-MEAS2 하위 절
   - `hbs_cli.md`: FX-MEAS 절의 표면·사용법 줄과 그 아래 FX-MEAS2 하위 절
   - `hbstudio.md`: 49.11.1.2(두 번째 커밋)
   - `docs/spec/scenario-and-export.md`
3. **공통 4절 3.** 사람, 장비, 스크린샷, sleep, 합성 입력이 필요한 수용 기준은 없다. 화면 시험은 창 없는 gpui다.
4. **공통 4절 4.** `c477f1f`는 PASS, `2cb1e61`은 범위 밖 시험 하나로 FAIL이다(아래).
5. **지시의 수용 기준 1.** 화면과 팔레트에서 줄 단위 CSV로 내보낸 파일이 같은 기록의 `LINES_RAILS`와 바이트로 같다. 팔레트 시험은 두 번째 커밋에 있다.
6. **지시의 수용 기준 2.** 실제 `hbs.exe`로 도움말과 사용법 오류 뒤의 줄을 확인했다.
7. **지시의 수용 기준 3.** 실패하지 않고 `expected`가 빈다. 판 2 손 기준 `GROUP_FAIL_CSV`, `GROUP_FAIL_JUNIT`과 바이트로 같다(`hbs_cli`의 손 기록과 실제 실행, `hbs_runs`, `hbs_view_results`).
8. **지시의 수용 기준 4.** 지금 내보내기 손 기준 시험이 모두 통과한다. `hbs_record` `export`, `lines`, `hbs_cli` `export`, `fx_meas`, `hbs_runs`·`hbs_view_results` `fx_res`·`fx_ui2e`, `hbs_wire`·`hbs_engine`의 내보내기 시험이다. `hbs_wire`·`hbs_engine`은 gate 밖에서 돌렸고 통과했다.

## 설계 결정과 이유
- **`ExportKind`는 `hbs_record`에 둔다.**
  - 화면 모델(`hbs_runs`)은 `hbs_cli`에 의존할 수 없다.
  - 종류를 두 크레이트에 따로 두면 같은 뜻의 열거가 둘이 된다.
  - `hbs_cli::ExportKind`와 `hbs_runs::ExportKind`는 다시 내보낸 것이다.
  - `From<ExportFormat>`가 있어 기존 호출(`run.rs`의 시험, 화면의 판 2)은 그대로다.
- **모은 줄은 `Option<Arc<RecordLines>>`다.** 읽기가 늘 채우고, `RunResults::new`로 지은 결과에는 없다(기록 걷기 `walk`와 같은 꼴).
  - 없는 줄을 머리 행만 있는 보고로 내면 "줄이 없다"는 거짓이 된다. 그래서 `LinesNotRead`로 거절한다.
  - 판정 줄을 `verdicts`와 함께 두 번 쥐는 비용이 있다. 범위 줄(테스트·파일의 `enter`/`leave`)이 `RunResults`에 없어서 다시 짓지 못한다.
- **JUnit의 빈 근거는 `expected=""`다.** 지시의 "글을 비운다"를 그대로 따랐다. 판정 줄의 글은 빈 일이 없으므로, 빈 속성은 사본이 없다는 뜻으로만 읽힌다. CSV는 빈 칸이다.
- **규칙의 잣대는 머리의 입력 목록이다(`files.contains_key`).** 줄 단위 보고의 `text`와 같은 잣대라, 두 형식이 같은 줄에 같은 결정을 한다.
- **팔레트 명령의 자리.** FX-RES의 표 `COMMANDS_WAVE3`(`commands_wave3.rs`)는 범위 밖 `assembly_commands.rs`의 비공개 모듈(`mod wave3;`)이다. `results_action_of`도 그 파일에 있다.
  - 그래서 범위 안 `assembly_stage5.rs`의 5단계 명령 목록 맨 앞에 두었다. 가용성과 수행도 그 파일에서 한다.
  - 등록 차례는 `command_titles`에서 FX-RES 일곱 바로 다음이다. `commands_wave3.rs`는 바꾸지 않았다.
- **손 기록 `group_fail.run.jsonl`.** 실제 실행이 쓴 줄을 보며 손으로 썼다.
  - `tool.version`, `started_utc`, 설치 자리의 절대 경로 셋(std 타입)은 `*`, `input_digest`는 가짜 `sha256:000…`이다.
  - `run`은 `00000001`로 두어 JUnit의 `run` 속성이 실제 실행과 같다.
  - 실제 실행의 판 2 두 형식이 손 기준과 바이트로 같음을 시험이 확인한다.
- **CRLF 손 기준은 Rust 상수다**(FX-MEAS와 같은 이유). `GROUP_FAIL_JUNIT`(LF)도 같은 모듈 `crates/hbs_record/src/fixtures/group_evidence.rs`에 두었다.
- **`hbs_runs::fixtures`에 `RAILS_RECORD`, `RAILS_INPUT`, `RAILS_INPUT_NAME`, `RAILS_LINES`를 더했다.** `hbstudio`는 `hbs_record`에 의존하지 않고(`Cargo.toml`은 보호), 화면 시험 셋이 같은 손 기준을 쓴다.

**새 화면·명령줄 라벨**(영어 / 한국어). 새 상태 낱말은 없다.
- 단추: `Export line CSV` / `줄 단위 CSV로 내보내기`
- 형식 이름: `line CSV` / `줄 단위 CSV`. 알림은 `Exported · line CSV · <경로>` / `내보냄 · 줄 단위 CSV · <경로>`다.
- 실패: `Export failed · the record's lines were not read` / `내보내기 실패 · 기록의 줄을 읽지 않음`
- 팔레트: `Results: Export selected record as line CSV` / `결과: 선택한 기록을 줄 단위 CSV로 내보내기`
- 사용법 줄: `Usage: hbs export <run-folder> --format junit|csv|csv-lines` / `사용법: hbs export <실행 폴더> --format junit|csv|csv-lines`

## gate 출력

`c477f1ff40df7c16fffdd4d4634d4d1d4c564e3a`(`D:\hbstudio-wt\g2\target\fxmeas2-gate1.log`):
```
[gate] Selection: owners of changed files [hbs_cli, hbs_record, hbs_runs, hbs_view_results]; crate entries [hbstudio, hbs_cli]; readers of changed files [hbs_record (fixtures/s9/measurements/group_fail.hbt, fixtures/s9/measurements/group_fail.run.jsonl)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2272 file(s) from 61 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 651 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

`2cb1e61bea0198b2e98d2fafbfd4fdcc7fba3dba`(마지막 커밋, `D:\hbstudio-wt\g2\target\fxmeas2-gate2.log`):
```
[gate] Selection: owners of changed files [hbs_cli, hbs_record, hbs_runs, hbs_view_results, hbstudio]; crate entries [hbstudio, hbs_cli]; readers of changed files [hbs_record (fixtures/s9/measurements/group_fail.hbt, fixtures/s9/measurements/group_fail.run.jsonl), hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 8 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2273 file(s) from 61 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 651 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
test scenario::commands::the_part2_commands_and_part1_are_every_registered_command ... FAILED
test result: FAILED. 293 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 47.28s
[gate] FAIL [tests]: cargo test failed (exit 101)
```

- 실패 내용은 `assertion left == right failed: the palette's rows`, `left: Some(81)`, `right: Some(80)`(`crates/hbstudio/tests/scenario/commands.rs:85`)이다. 등록한 명령이 하나 늘었다.
- `hbstudio`의 다른 293개, 그 가운데 새 `fx_meas` 둘과 `fx_res`는 통과했다.
- 커밋 뒤 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것
- **main과의 병합(FX-ASK1이 이미 main에 있다, `2e8d116e`).** `git merge-tree --write-tree main HEAD`로 보면 충돌이 둘이다.
  - `crates/hbs_record/src/export.rs`의 근거 블록.
    - FX-ASK1이 `line.step`을 `deciding.step()`(`step`)으로 바꾼 자리에, 이 꾸러미가 같은 줄을 `if files.contains_key(&line.step.input) { … } else { String::new() }`로 감쌌다.
    - 푸는 법: FX-ASK1의 블록을 그대로 두고, `checked`와 `line_text`로 `expected`를 짓는 부분만 `if files.contains_key(&step.input) { 그 부분 } else { String::new() }`로 감싼다. `observed`·`origin`(FX-ASK1의 사람의 답)은 그대로다.
  - `docs/interfaces/hbs_record.md`의 「줄 단위 내보내기 판 1」 끝 두 항목. 「기록 판」은 main(판 1~4), 「진입점」은 이 꾸러미의 것을 받으면 된다.
  - 나머지 파일(`lines.rs`, `lib.rs`, `hbs_cli.md` 등)은 자동 병합된다.
  - 병합한 트리는 이 worktree에서 짓거나 시험하지 않았다.
- **`evidence_line`의 파일.** 판 2에는 근거 줄의 파일을 적는 열이 없다. 들여온 파일이나 팩 그룹 파일의 줄이면 `evidence_line`은 그 행의 `file`이 아닌 다른 파일의 줄 번호다. 전부터 그랬고 바꾸지 않았다(계약 변경 후보, 요청 4).
- **새 fixture**(README에 옮길 설명, 공통 규칙 3절. `fixtures/README.md`는 고치지 않았다).
  - 폴더: `fixtures/s9/measurements/`(FX-MEAS의 폴더에 더함)
  - `group_fail.hbt`(LF, 테스트 파일): `uses supply main`, `uses lab.dmm meter`, `call lab.check_voltage meter=meter lo=4V hi=5V`와 그 뒤의 `expect`. `fixtures/s8/multi_profile`의 `nova_base`로 돈다.
  - `group_fail.run.jsonl`(기록 판 3): 그 실행. 팩의 `commands/check.hbt` 10행이 3.3 V로 실패한다. 손으로 썼고 가린 값은 위와 같다.
  - 읽는 시험
    - `hbs_cli` `tests/fx_meas/group_file.rs`(실제 `hbs.exe`. 실제 실행은 `multi_profile` 사본에 이 테스트 파일을 넣어 돈다)
    - `hbs_runs` `tests/results/fx_meas2.rs`, `hbs_view_results` `tests/results/fx_meas2.rs`(`hbs_record::fixtures::TEXT_RUN_GROUP_FAIL`)
  - 손 기준 출력은 `hbs_record::fixtures`의 `GROUP_FAIL_CSV`, `GROUP_FAIL_JUNIT`이다.
- **바꾼 기존 시험.**
  - `hbs_cli` `fx_cli::help_shows_every_command_and_usage_line_in_the_chosen_language`의 export 두 줄
  - `hbs_cli`의 `tests/fx_meas/mod.rs`에 `mod group_file;`과 시험 하나를 더함
  - 바꾼 루트 fixture는 없다.
- **공개 표면.** 넓히기만 했다. 둘은 서명이 바뀌었다.
  - `hbs_runs::RunResults::export`와 `Runs::export_record`의 인자가 `ExportFormat`에서 `impl Into<ExportKind>`로 바뀌었다. `ExportFormat`을 주는 호출은 그대로 컴파일된다.
  - `hbs_runs::ExportFailure`에 갈래 `LinesNotRead`가 더해졌다. 갈래를 모두 맞추는 곳은 범위 안의 `hbs_view_results`뿐이다.
  - `RecordAction::ALL`이 `[Self; 15]`가 되었다. 쓰는 곳은 이 범위다.
  - `hbs_cli`의 `export::ExportKind`는 같은 이름의 다시 내보내기라 경로가 그대로다.
- **소유자 확인 필요.**
  - 결과 패널 단추 줄: 15개가 감기는 모양과 아래 dock 기본 높이에서 결과 행이 보이는 높이.
  - 시스템 경로 창이 제안하는 이름 `<실행 폴더>-lines.csv`.

## 의존성과 lock 변경
없음. `Cargo.toml`과 `Cargo.lock`은 그대로다.

## 리드에게 요청
1. **명령 수 시험(질문).** 팔레트 명령(수용 기준 1의 팔레트 몫)은 `crates/hbstudio/tests/scenario/commands.rs` 73행의 `+ 7`을 하나 늘려야 통과한다. 예: 그 뒤에 `+ 1 // FX-MEAS2's line export (assembly_stage5.rs)`. 그 파일은 범위 밖이다. 다음 가운데 하나를 바란다.
   - 범위에 그 파일을 더한 수정 회차로 그 한 줄을 고친다. 그러면 `2cb1e61`까지 받을 수 있다.
   - `c477f1f`까지만 받는다. 팔레트 명령은 없고 화면 단추만 있다.
2. **main과의 충돌.** 위 「main과의 병합」대로 두 곳을 풀어야 한다. 병합 뒤 `hbs_record`, `hbs_cli`(`fx_meas`, `export`), `hbs_runs`, `hbs_view_results`의 시험을 다시 돌려 주기 바란다.
3. **문서 2차.**
   - `fixtures/README.md`에 위 새 fixture 설명을 옮긴다.
   - `docs/manual/README.md`(범위 밖)에는 아직 `Usage: hbs export <run-folder> --format junit|csv`(4006행)와 「이 줄은 아직 `csv-lines`를 적지 않습니다」(4238행)가 있다. 결과 화면의 [줄 단위 CSV로 내보내기]와 팔레트 명령, 팩 그룹 파일 근거의 빈 `expected`도 아직 없다.
4. **`evidence_line`의 파일(계약 변경 후보).** 판 2 행에 근거 줄의 파일 열(예: `evidence_file`)을 더하면, 들여온 파일과 팩 파일의 줄 번호가 어느 파일의 것인지 보인다. 내보내기 판이 바뀌는 일이라 하지 않았다.

REPORT FX-MEAS2 2cb1e61bea0198b2e98d2fafbfd4fdcc7fba3dba gate=FAIL
