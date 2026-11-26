# FX-MEAS2 보고
- rev: 16 | package: FX-MEAS2 | status: done
- branch: pkg/FX-MEAS2 | commit: 1c87e1580e8c150e5ea84faeacecdf87800dccb7 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

수정 회차 1이다. 보고한 커밋 `c477f1f`, `2cb1e61`은 그대로 두고, 그 위에 두 커밋을 더했다.
- `993e093d`: base `2e8d116e`의 병합(F2)
- `1c87e158`: F1

## 변경 요약

**fix.md 결함마다 한 일**
- **F1 [주요] 팔레트 명령 수 시험: 고침.**
  - `crates/hbstudio/tests/scenario/commands.rs`의 수에 FX-RES의 `+ 7` 다음 `+ 1`을 더했다(주석 "The results panel's line export of FX-MEAS2").
  - `hbstudio.md` 49.11.1.2의 시험 문장을 그에 맞췄다.
  - 시험: `scenario::commands::the_part2_commands_and_part1_are_every_registered_command`가 통과한다. `2cb1e61`에서는 81 대 80으로 실패했다.
- **F2 [주요] main과의 충돌: 고침.**
  - 허용대로 `git merge 2e8d116ec7211b0138a9018149025e9a328896d8`를 했다(병합 커밋 `993e093d`). fetch·rebase는 하지 않았다.
  - 충돌 둘은 편집 도구로 풀었다.
  - `crates/hbs_record/src/export.rs`의 근거 블록: FX-ASK1의 블록(`deciding_line`이 끊은 `operator`도 고름, `step = deciding.step()`, 사람의 답의 `observed`·`origin` `operator_answer`)을 그대로 두었다. `expected`를 짓는 부분만 `if files.contains_key(&step.input) { 사본을 읽고 확인해 그 줄 } else { String::new() }`로 감쌌다. 그래서 끊은 `operator` 줄이 머리의 입력에 없는 파일에 있어도 같은 규칙이다.
  - `docs/interfaces/hbs_record.md`: 「줄 단위 내보내기 판 1」의 「기록 판」은 main의 것(판 1~4, `ask`), 「진입점」은 이 꾸러미의 것이다.
  - 같은 문서 「실패의 근거」의 FX-MEAS2 하위 항목에 두 가지를 더했다: 판 4 사람의 줄은 그 답과 `operator_answer`, 끊은 `operator` 줄도 같다.
  - 병합 뒤 두 쪽의 손 기준이 모두 바이트로 같다.
    - FX-ASK1의 `hbs_cli` `fx_ask1`(`fixtures/s9/operator/*.xml`과 CSV 상수)과 `hbs_wire` `person_lines`가 통과한다. `hbs_wire`는 gate 밖에서 돌렸다.
    - 이 꾸러미의 `hbs_record` `group_evidence`·`lines`, `hbs_cli` `fx_meas`(손 기록과 실제 실행), `hbs_runs`·`hbs_view_results` `fx_meas2`, `hbstudio` `fx_meas`가 통과한다.
- 요청 3·4의 판단은 받았다. 이 회차에서 `fixtures/README.md`, 설명서, `evidence_file`은 고치지 않았다.

**FX-MEAS 요청 1 (결과 화면의 줄 단위 내보내기, 판정 97의 진입점): 고침(첫 회차).**
- 한 짓기(판단 1).
  - `hbs_record`에 `ExportKind { Report(ExportFormat), Lines }`와 `export_report(header, run, lines, kind, load)`를 더했다.
  - `hbs_cli::export_record`와 `hbs_runs::RunResults::export`가 둘 다 이것을 부른다. 화면 쪽에 따로 짓는 코드는 없다.
- 모델(`hbs_runs`).
  - 기록을 여는 읽기가 줄마다 `RecordLines::push`도 한다(`RunResults::record_lines()`, `Option`, `Arc`).
  - `RunResults::export`와 `Runs::export_record`는 `impl Into<ExportKind>`를 받는다.
  - 읽지 않고 지은 결과의 줄 단위 내보내기는 `ExportFailure::LinesNotRead`다.
- 결과 보기: `RecordAction::ExportLines`와 단추 [줄 단위 CSV로 내보내기]를 [CSV로 내보내기] 뒤에 더했다. `ALL`은 15개이고, 창이 제안하는 이름은 `<실행 폴더>-lines.csv`다.
- 팔레트: `결과: 선택한 기록을 줄 단위 CSV로 내보내기`(`hbstudio.results.export_lines`, `assembly_stage5.rs`의 5단계 명령 목록).
- 시험(괄호 안은 잡는 변이).
  - `hbs_runs` `results::fx_meas2`
    - `the_line_report_of_a_read_record_is_the_hand_report_of_hbs_export`: 판 1 `suite`, 판 3 `rails` (변이: 줄을 모으지 않는 읽기, 다른 짓기, 형식이 뒤바뀜)
    - `a_record_built_without_a_read_has_no_line_report` (변이: 머리 행만 있는 보고)
    - `the_line_report_is_written_to_the_chosen_file`
  - `hbs_view_results`
    - `results::fx_meas2::the_selected_record_is_exported_as_the_line_csv_of_hbs_export`: 두 언어 창, 단추, 이유, 경로 창, `LINES_RAILS` 바이트, 알림 (변이: 화면에 없음, 판 2 CSV, 언어를 따르는 바이트)
    - 단위 시험 `view::export::offered::…`: 제안 이름과 형식 이름 (변이: CSV 이름 자리에 제안)
  - `hbstudio`
    - `fx_meas::the_palette_exports_the_selected_record_as_its_line_csv` (변이: 팔레트에 없음)
    - `fx_meas::the_line_export_row_is_in_the_windows_language` (변이: 한 언어만의 행)

**FX-MEAS 요청 2 (사용법 줄): 고침.**
- `EXPORT_USAGE`와 영어 줄이 `--format junit|csv|csv-lines`다. 도움말도 같다.
- 시험
  - `fx_cli::help_shows_every_command_and_usage_line_in_the_chosen_language`(두 줄을 바꿈)
  - 새 `fx_meas::a_usage_error_of_export_names_the_three_formats_in_the_chosen_language` (변이: 옛 `junit|csv`, 다른 언어)

**FX-MEAS 요청 3: 고침.** `hbs_cli/src/lib.rs`가 `ExportKind`(= `hbs_record::ExportKind`)를 내보낸다.

**FX-MEAS 요청 6 (판 2 근거가 팩 그룹 파일에 있으면 내보내기 전체가 실패): 고침.**
- 먼저 실제 실행으로 재현했다: `multi_profile`의 `nova_base`, `group_fail.hbt`, `lab.check_voltage` 10행이 3.3 V로 실패한다. 고치기 전에는 `hbs export --format csv`가 종료 2(`Input sha256:65e3…: could not read`)였다.
- 머리의 입력에 없는 파일의 줄은 사본을 묻지 않는다. `expected`가 빈 글이다(CSV 빈 칸, JUnit `expected=""`). `evidence_line`, `observed`, `origin`은 싣는다.
- 머리가 적은 입력은 지금처럼 실패한다.
- 손 기록 `fixtures/s9/measurements/group_fail.run.jsonl`과 손 기준 `hbs_record::fixtures::GROUP_FAIL_CSV`, `GROUP_FAIL_JUNIT`이 있다.
- 시험(괄호 안은 잡는 변이).
  - `hbs_record` `group_evidence::a_deciding_line_in_a_file_the_header_does_not_list_has_no_text_and_the_report_goes_on` (변이: 사본을 묻고 글을 씀, `InputUnavailable`)
  - `group_evidence::a_deciding_line_in_a_file_the_header_lists_still_needs_its_copy` (변이: 예외를 넓힘)
  - `group_evidence::each_kind_of_report_is_its_own_functions_report`
  - `hbs_cli` `fx_meas::group_file::the_report_of_a_test_that_failed_in_a_packs_group_file_is_the_hand_report`, `fx_meas::group_file::a_real_run_that_fails_in_a_packs_group_gives_the_hand_report` (변이: 종료 2)
  - `hbs_runs`·`hbs_view_results`의 `fx_meas2` group_fail 시험 (변이: `ExportFailure::Input`)

## 수용 기준별 근거
1. **공통 4절 1.** 위와 같다. 모든 지적과 F1·F2를 고쳤고 시험이 핵심 gate에서 통과한다.
2. **공통 4절 2.** 걸린 D-* 판단은 없다. 계약은 다루는 절 곁에 두었다.
   - `hbs_record.md`: 「실패의 근거」 하위 항목, 「줄 단위 내보내기 판 1」의 진입점과 「FX-MEAS2 · 한 짓기와 결과 화면」
   - `hbs_runs.md`, `hbs_view_results.md`, `hbs_cli.md`: 각 FX-RES·FX-MEAS 절 아래 FX-MEAS2 하위 절
   - `hbstudio.md`: 49.11.1.2
   - `docs/spec/scenario-and-export.md`
3. **공통 4절 3.** 사람, 장비, 스크린샷, sleep, 합성 입력이 필요한 기준은 없다.
4. **공통 4절 4.** `1c87e158`의 핵심 gate는 PASS다.
5. **지시의 수용 기준 1.** 화면과 팔레트의 줄 단위 CSV가 `LINES_RAILS`와 바이트로 같다.
6. **지시의 수용 기준 2.** 실제 `hbs.exe`의 도움말과 사용법 오류 줄이 새 형식을 말한다.
7. **지시의 수용 기준 3.** 판 2 손 기준 `GROUP_FAIL_CSV`·`GROUP_FAIL_JUNIT`과 같다: 손 기록, 실제 실행, 화면 모델, 화면.
8. **지시의 수용 기준 4.** 기존 내보내기 손 기준 시험과 FX-ASK1의 손 기준 시험이 병합 뒤에도 통과한다.

## 설계 결정과 이유
- **`ExportKind`는 `hbs_record`에 둔다.** 화면 모델은 `hbs_cli`에 의존할 수 없고, 같은 뜻의 열거를 둘 두지 않는다. `From<ExportFormat>`가 있어 기존 호출은 그대로다.
- **모은 줄은 `Option<Arc<RecordLines>>`다.** `RunResults::new`로 지은 결과에는 없다. 머리 행만 있는 거짓 보고 대신 `LinesNotRead`로 거절한다.
- **JUnit의 빈 근거는 `expected=""`다**(지시의 "비운다"). 잣대는 머리의 입력 목록(`files.contains_key`)이고, 줄 단위 보고의 `text`와 같다.
- **병합의 풀이(F2).** 근거 후보를 고르는 규칙(FX-ASK1)과 사본이 없는 파일의 글(FX-MEAS2)은 서로 다른 축이다. 그래서 FX-ASK1의 블록 안에서 `expected`만 감쌌다. `observed`·`origin`은 FX-ASK1의 것 그대로다.
- **팔레트 명령의 자리.** FX-RES의 표는 범위 밖 `assembly_commands.rs`의 비공개 모듈이다. 그래서 `assembly_stage5.rs`의 5단계 목록 맨 앞에 두고 가용성과 수행도 그 파일에서 한다. 등록 차례는 FX-RES 일곱 바로 다음이다.
- **손 기록 `group_fail.run.jsonl`.** 실제 실행을 보며 손으로 썼다. `tool.version`, `started_utc`, 설치 자리의 절대 경로 셋은 `*`, `input_digest`는 가짜다. `run`은 `00000001`이다. 실제 실행의 판 2 두 형식이 손 기준과 같음을 시험이 본다.
- **CRLF 손 기준은 Rust 상수다**(`crates/hbs_record/src/fixtures/group_evidence.rs`).
- **`hbs_runs::fixtures`의 `RAILS_*`.** `hbstudio`가 `hbs_record`에 의존하지 않아 화면 시험이 함께 쓴다.

**새 라벨**(영어 / 한국어). 새 상태 낱말은 없다.
- 단추: `Export line CSV` / `줄 단위 CSV로 내보내기`
- 형식 이름: `line CSV` / `줄 단위 CSV`
- 실패: `Export failed · the record's lines were not read` / `내보내기 실패 · 기록의 줄을 읽지 않음`
- 팔레트: `Results: Export selected record as line CSV` / `결과: 선택한 기록을 줄 단위 CSV로 내보내기`
- 사용법 줄: `Usage: hbs export <run-folder> --format junit|csv|csv-lines` / `사용법: hbs export <실행 폴더> --format junit|csv|csv-lines`

## gate 출력

`1c87e1580e8c150e5ea84faeacecdf87800dccb7`(`D:\hbstudio-wt\g2\target\fxmeas2-gate4.log`):
```
[gate] Selection: owners of changed files [hbs_cli, hbs_record, hbs_runs, hbs_view_results, hbstudio]; crate entries [hbstudio, hbs_cli]; readers of changed files [hbs_record (fixtures/s9/measurements/group_fail.hbt, fixtures/s9/measurements/group_fail.run.jsonl), hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 8 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2286 file(s) from 61 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 661 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 그 앞의 `fxmeas2-gate3.log`는 병합을 커밋하기 전 트리였다. `[gate] FAIL [inputs]: Scope base 2e8d116… is not an ancestor of HEAD.`라서 병합과 F1을 커밋한 뒤 다시 돌렸다.
- gate 밖에서 `hbs_wire`(FX-ASK1의 `person_lines` 포함)와 `hbs_engine` 시험을 돌렸고 모두 통과했다.
- 커밋 뒤 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것
- **`evidence_line`의 파일.** 판 2에는 근거 줄의 파일 열이 없다. 판단대로 후속 후보로 둔다.
- **새 fixture**(README는 FX-DOC3의 몫, `fixtures/README.md`는 고치지 않았다).
  - 폴더: `fixtures/s9/measurements/`
  - `group_fail.hbt`(LF, 테스트 파일. `multi_profile`의 `nova_base`로 `lab.check_voltage`가 실패)
  - `group_fail.run.jsonl`(기록 판 3, 손으로 씀, 위의 값을 가림)
  - 읽는 시험: `hbs_cli` `tests/fx_meas/group_file.rs`, `hbs_runs`·`hbs_view_results`의 `tests/results/fx_meas2.rs`
  - 손 기준 출력: `hbs_record::fixtures::GROUP_FAIL_CSV`, `GROUP_FAIL_JUNIT`
- **바꾼 기존 시험.**
  - `hbs_cli` `fx_cli` 도움말의 export 두 줄
  - `hbs_cli` `tests/fx_meas/mod.rs`(하위 모듈과 시험 하나)
  - `hbstudio` `scenario::commands`의 수(`+ 1`)
  - 바꾼 루트 fixture는 없다.
- **공개 표면.** 넓히기만 했다. 서명이 바뀐 것은 아래다.
  - `RunResults::export`·`Runs::export_record`의 인자가 `ExportFormat`에서 `impl Into<ExportKind>`가 되었다. 기존 호출은 컴파일된다.
  - `ExportFailure::LinesNotRead` 갈래가 생겼다.
  - `RecordAction::ALL`이 `[Self; 15]`가 되었다.
- **소유자 확인 필요.**
  - 결과 패널의 단추 15개가 감기는 모양과 아래 dock 기본 높이에서 결과 행이 보이는 높이.
  - 경로 창이 제안하는 이름 `<실행 폴더>-lines.csv`.

## 의존성과 lock 변경
없음.

## 리드에게 요청
없음. 문서 2차(요청 3)와 `evidence_file`(요청 4)은 판단대로 이 회차의 몫이 아니다.

REPORT FX-MEAS2 1c87e1580e8c150e5ea84faeacecdf87800dccb7 gate=PASS
