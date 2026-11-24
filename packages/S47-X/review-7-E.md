# S47-X 검토 (7단계, 렌즈 E: 계약, 범위, 단계 끝)
- reviewed_commit: 499ca9d4d84fb9c24916591a08711396f6484f89 | base: 범위 1 6d48d88de32ced0732d5c2db74c4c1759ead17cb(…38271668), 범위 2 d793800fff2bdeccba120ab2bcb9df92dc0ce0ef | verdict: 수정 필요

## 수행한 검증

- 읽은 것: worktree의 `AGENTS.md`, `brief.md`, `scope.txt`, `review-brief-7.md`, `plan-7.md`, `report-7.md`, `report.md`(머리, 진행 표, 전체 마감), 판정 74·85~90절, 설계 16장 7절(끝 조건, 기능, UC-7.6·7.7, 구현 계획, 넘겨받은 일), `quality-rules.md` 1~2장, ADR 0037(main), `requirements.md`의 ACC-7.x(가지와 main), 계약 `scenario-csv.md`, `hbs_cli.md`, `hbs_files.md`, `hbs_record.md`의 내보내기 절, `hbs_schema.md`의 언어 절, 새 명세 `docs/spec/scenario-and-export.md`, `glossary.md`·`ux.md`의 바뀐 줄. 비교용으로 `review-6-E.md`와 `S2-CG/decisions.md` 19·20절(측정 선례).
- 차이: 두 범위의 `git diff --stat`·`--name-status`, 커밋 목록. 범위 1은 S7-N1·S7-L·S7-GP 전부, 범위 2는 계약·명세·fixture·팩·정책 파일 전부와 이 렌즈가 걸치는 코드(`hbs_catalog/src/csv.rs`, `hbs_plan/src/scenario_csv/mod.rs`, `hbs_workspace/src/scenario_file.rs`, `hbs_files`의 `kind.rs`·`save.rs`·`product.rs`·`load.rs`의 CSV 몫, `hbs_cli`의 `command.rs`·`main.rs`·`export.rs`·`presentation.rs`·`output.rs`·`text.rs`의 시험 몫, `hbs_testkit/src/measurement.rs`, `hbstudio`의 `examples/studio_measure`·`tests/measurements`, 시험 `hbs_plan/tests/scenario_csv`, `hbs_cli/tests/export`·`binary`·`check/acceptance`, `hbstudio/tests/stage6/author.rs`·`test_formats`).
- 범위: 두 범위의 모든 경로가 `scope.txt`의 `path` 줄 안이다. 보호 경로 변경은 뿌리 `Cargo.toml`(`exclude = ["legacy"]` 삭제, 판정 87.1이 받아들임), `crates/hbstudio/Cargo.toml`(예제 `studio_measure`, 87.1), `crates/hbs_runs/Cargo.toml`(`futures` dev→일반), `tools/policy/names.json`뿐이고 모두 `protected` 줄에 있다.
- 정책: base(ed4d3360)부터의 `tools/` 차이는 6단계의 `layers.json`(판정 85.1·86.7)과 `names.json` 두 줄뿐이다. `names.json`은 `WindowTime`과 `Sequence` 정규식 두 항목만 빠졌고 main의 파일과 바이트가 같다(`git diff main 499ca9d4 -- tools/policy/names.json` 빈 출력). 두 범위에 `layers.json` 변경은 없다.
- 의존성: 두 범위에 `Cargo.lock` 변경이 없다. `hbs_runs`의 `futures` 일반 의존은 `dependencies.md` 15행이 이미 적은 것이고 쓰는 것은 `futures::channel::oneshot` 하나다. 새 외부 패키지 없음.
- 단계 표지: 499ca9d4의 `.rs` 어디에도 `NotInThisStage`와 `NotSupportedYet` 식별자가 없다(`not-supported-yet` 철자는 시험의 옛 종류 이름 대조뿐). `stageEndCrates`는 `["hbs_plan"]`로 남았고 리드 요청 1에 있다.
- legacy: `git ls-tree 499ca9d4 legacy`가 비고 폴더가 없다. 지운 19개(`legacy/README.md`, 옛 ADR 15편과 목차, 옛 계약 둘)가 보고와 맞는다. 옮긴 세 크레이트(`hbs_agent`, `hbs_knowledge_mcp`, `hbs_view_conversation`)에 피벗 전 꾸러미 번호(`T0nn`), 옛 ADR 0001~0015 인용, `legacy`·`pre-pivot` 경로가 없다(6단계 E-F12가 고쳐졌다).
- 보고의 시험: `report-7.md`가 이름 든 시험 35개가 모두 코드에 있다. 두 범위에서 새로 생긴 시험 이름 28개 가운데 27개가 보고에 나온다.
- fixture: `fixtures/s7/`의 새 파일은 모두 시험이 읽는다(`csv/` 아홉, `author/` 둘, `diagnostics/boot.en.messages`, `export/` 다섯).
- private 값: 두 범위의 더한 줄, `report-7.md`, `plan-7.md`에서 사용자 경로·이름, COM 포트, 문서용이 아닌 IP 주소, 시리얼 꼴을 찾았고 없었다. 새 DUT·팩 fixture는 지어낸 값이다.
- cargo와 gate는 돌리지 않았다(검토 초점의 지시). 아래 F3의 실패 방식은 코드를 읽어 추론한 것이다.

## 수용 기준 대조

| 수용 | 닫는 근거 | 이 렌즈의 판단 |
|---|---|---|
| ACC-7.1 | `legacy\` 없음(트리와 폴더), 뿌리 `exclude` 삭제, `names.json`은 88.5의 두 항목만. 자동 확인은 gate의 이름 훑기 | 가지 몫은 맞다. "예외 목록이 비었다"는 `names.json`의 `about`("The only exception is legacy/."), `tools/README.md`, gate의 legacy 예외라 74.7·85.3대로 주도 세션 몫이다 |
| ACC-7.2 | 내보내기: `hbs_record`의 시험 셋과 `export_uses_only_the_named_record_and_writes_exact_bytes_to_stdout`(실제 `hbs.exe`, 기본·en·ko 바이트 같음, 사본 누락·해시 불일치·없는 폴더·틀린 형식에서 stdout 비고 2). 최종 문서: `docs/spec/scenario-and-export.md`. 성능 예제: `hbstudio`의 `studio_measure`와 `sample_reports_all_views_and_each_latency_boundary` | 성능 예제의 측정 항목과 보고 칸이 R1~R5와 품질 규칙 1장의 보고 요구에 다 미치지 못한다(F2) |
| ACC-7.5 | `choosing_language_updates_both_open_windows_without_translating_the_query`(6단계 시험), `console_language_selects_usage_and_preserves_argument_text`, `check_shows_the_corpus_findings_in_the_words_of_boot_messages`, `a_parsed_finding_keeps_its_range_and_changes_its_explanation` | 시험은 있다. CLI의 단위 시험 일부가 언어를 밝히지 않고 다른 시험이 정한 프로세스 전역 언어에 기댄다(F3). CSV 거부 이유의 한 줄에 두 언어가 섞인다(F6) |
| ACC-7.6 | `keyboard_authoring_from_empty_project_matches_the_handwritten_scenario`: 구조 편집으로 작성, 한 걸음 되돌리기, 저장 바이트가 `fixtures/s6/author/scenario.hbt`와 같음, F4로 실제 `hbs.exe`·시뮬레이터 실행, 기록의 입력 사본 바이트, 원천 Simulated, `NoVerdict`, `checks == 0`, 세션 종료 코드 0 | 닫힌다 |
| ACC-7.7 | `hand_pair_and_planner_agree_in_both_directions`(손 짝 양방향과 계획 시간선, `timing.txt`), `refuses_every_unrepresentable_line_and_retains_the_original_spelling`, `a_typed_action_uses_only_its_declared_role_verb_and_parameter_keys`, `received_events_share_the_maximum_window_and_preserve_evidence_order`, `only_a_listed_csv_map_contributes_verified_bytes_and_aliases_to_the_registry`, `formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion`, `destination_created_after_the_initial_comparison_survives_publication` | 시험은 있다. 계약이 팩 대응표의 필수 키를 적지 않는다(F1) |

## 결함

F1 [주요] `docs/interfaces/scenario-csv.md` 19행(팩 대응과 변환)과 `crates/hbs_catalog/src/csv.rs` 62~139행, `crates/hbs_plan/src/scenario_csv/mod.rs` 110~116행. 판정 88.3("동작/기대/대기의 종류, 역할을 고르는 규칙"을 계약 문서에 적는다)과 계약이 코드와 맞아야 한다는 규칙.
   - 계약은 "kind는 wait, action, expect다"라고만 적는다. 복호기는 `kind = "expect"`일 때 키 `observe`(`event` 또는 `level-end`)가 있어야만 받고, 없으면 `kind / observe` 오류다. `observe`라는 키와 두 값은 어느 계약·명세에도 없다(손 fixture `fixtures/s7/csv/example-map.toml`에만 있다).
   - 계약에 없는 다른 규칙: 대기 항목은 `member = "wait"`이고 `params`가 정확히 하나이며 그 대상이 `duration_ms`여야 한다. 문서 한도 `MAX_BYTES` 8 MiB와 `MAX_ROWS` 100,000, 거부 이유 `문서 한도`와 `팩 선언 오류`도 없다.
   - 선택된 팩 하나의 `csv-map.toml`이라도 복호 오류가 있으면 모든 문서의 모든 변환이 1행 `팩 선언 오류`로 거부된다. 그 오류는 팩 관리자나 문제 목록에 나오지 않는다(`csv_commands().errors()`를 읽는 곳은 `convert` 하나다). 계약은 이 동작을 말하지 않는다.
   실패 방식: 계약만 보고 쓴 팩의 `[[command]] names = ["ReadX"] kind = "expect" type = "supply@1" member = "voltage" role = "fixed:main" params = { value = "expected" }`는 복호되지 않는다. 그 팩을 고른 프로젝트에서는 CSV·`.hbt` 보기 전환, 가져오기, 내보내기가 모두 `팩 선언 오류`로 거부된다. 팩 화면은 그 팩에 문제가 없다고 보인다. 기대: 팩 작성자가 읽는 계약에 복호기가 요구하거나 받는 키와 값, 한도, 선언 오류가 미치는 범위가 모두 적혀 있다.

F2 [주요] S7-GP 성능 예제(`crates/hbstudio/tests/measurements/mod.rs`, `crates/hbstudio/examples/studio_measure/main.rs`)와 `report-7.md` "개발 측정". ACC-7.2("성능 예제(R1~R5)"), `quality-rules.md` 1장(R1 "스크롤과 키 이동 중 … 편집기, 다이어그램, 단계 카드에서", R3 "파생 화면(계획, 검사, 다이어그램, 단계 카드)", "보고에는 빌드, 창 크기, 표본 수, 중앙값·p95·p99·최댓값, 부하를 통제했는지를 함께 적는다"), 설계 16장 F7.5와 UC-7.6 2·4.
   - 부하 통제: 예제의 머리 줄(351행)과 `report-7.md`의 측정 절 어디에도 부하를 통제했는지가 없다. 2단계 선례(S2-CG 판정 19·20절)는 "other builds running"을 적었다.
   - 표본 수와 분위: 반복 측정은 `measure(24)`로 표본 24개, 예열 1개다. 가까운 순위 규칙에서 n = 24의 p99는 24번째 값, 곧 최댓값이다. 보고 표의 n = 24인 열 줄 모두 p99와 최대가 같다. R1의 p99 16.7 ms 목표를 판단할 수 있는 p99가 아니다. 2단계 선례는 표본 200개, 예열 10개였다.
   - 빠진 항목: R1의 키 이동 프레임은 어느 보기에서도 재지 않는다(재는 것은 휠 스크롤뿐이다). R2는 편집기에서만 잰다(UC-7.6 2는 편집기, 다이어그램, 단계 카드). R3는 "edit to current plan" 하나이고 검사, 다이어그램, 단계 카드가 현재가 되는 시각은 없다.
   실패 방식: 주도 세션이 이 예제를 release로 돌려도 부하 통제 칸, 의미 있는 p99, R1의 키 이동, R3의 파생 화면 셋이 없는 보고가 나온다. `report-7.md`는 "실제 조립을 사용하는 창 없는 성능 예제가 R1~R5를 측정한다"고 적는다. 기대: 품질 규칙 1장과 UC-7.6이 요구하는 항목과 칸이 측정 보고에 있다.

F3 [주요] `crates/hbs_cli/src/presentation.rs` 6~20행(프로세스 전역 `OnceLock` 언어, 정하지 않으면 영어)과 그것을 읽는 글 함수를 한국어로 단언하는 단위 시험: `crates/hbs_cli/src/text.rs` 시험 모듈의 8절 행 시험(1196행 `the_load_errors_have_the_words_of_8_2`, 1285행 `the_store_errors_have_the_words_of_8_3` 등, 그 모듈의 시험 열셋 가운데 한국어 글을 단언하는 것), `crates/hbs_cli/src/output.rs` 341행 `every_verdict_has_its_word_and_its_reason`. ADR 0037 "결과"("한국어 글을 단언하던 시험은 언어를 밝히거나 두 언어를 함께 본다")와 AGENTS 12절(시험은 동작이 깨지면 실패해야 한다).
   - 이 시험들은 `korean_transcript()`나 `presentation::select`를 부르지 않는다. 한국어가 정해지는 것은 같은 시험 실행 파일 안의 다른 시험(`diagnostic.rs`, `load_text.rs`, `loader.rs`, `loader_cases.rs`, `peer.rs`)이 먼저 `korean_transcript()`를 불렀을 때뿐이다.
   - 같은 행의 영어 글(이제 기본 출력)을 행마다 보는 단위 시험은 없다.
   실패 방식: `hbs_cli`의 lib 시험을 `text::`나 `output::`만 골라 돌리면 `not_unicode`, `store`, 판정 낱말이 영어로 나와 한국어 단언이 실패한다(코드 읽기로 추론, 실행하지 않음). 전체 실행에서 지나는 것은 시험 이름의 정렬과 스레드 배정에 달렸다. 반대로 영어 글의 한 낱말이 바뀌어도 이 시험들은 실패하지 않는다. 기대: 글을 단언하는 시험은 스스로 언어를 정하고, 그 결과가 다른 시험의 실행에 달리지 않는다.

F4 [경미] 7단계 뒤 현재 시제로 거짓인 계약·명세 글.
   - `hbs_files.md` 33절 865행 "기대 표": 제품이 싣는 것은 `std 0.4.0`, 팩 지문 `sha256:ac5f4157…`, 원문은 `fixtures/s4/transport/std.digests`라 적는다. 코드(`crates/hbs_files/src/product.rs` 23~29행)는 `0.5.0`, `sha256:1fd7237f…`, `fixtures/s7/csv/std.digests`다. `fixtures/s4/transport/std.digests`는 이제 어느 시험도 읽지 않는다.
   - `hbs_files.md` 306행의 `FileKind`와 24절 표에 `*.csv` → `TestCsv`가 없고, 표의 "그 밖 … `Other`"가 `.csv`에는 거짓이다(`crates/hbs_files/src/kind.rs`).
   - `hbs_files.md` 36절 991·993행은 저장이 "닫아 rename으로 대상을 바꾼다", "비교와 교체 사이를 … 막는다고 가정하지 않는다"고 적는다. c5536398 뒤 `SaveBaseline::Absent`(테스트 파일 가져오기·내보내기, 설정 파일의 첫 저장)는 Windows에서 닫지 않은 핸들로 바꾸지 않는 이름 바꾸기를 하고, 비교 뒤에 생긴 대상을 보존하며 `Step { Replace }`로 실패한다.
   - `hbs_cli.md` 8.1절 397행과 20.9절 1094행의 `Missing { option: "<command>" }` 글은 "run, fmt, check, plan, engine"이다. 코드는 두 언어 모두 export, pack, probe, safe까지 아홉을 적는다. 15절 664행은 "JUnit, CSV 내보내기 | 7단계"로 남았다. 사람용 글의 표(8절, 19.8절, 20.9절)는 한국어 한 벌이고 기본 출력인 영어 글은 계약에 없다(ADR 0037 A의 6 "화면 글의 영어판은 명세의 표에 열로 더한다").
   - `docs/spec/scenario-and-export.md` 5행 "설정 창의 Language / 언어에서 한국어를 고르면": 한국어 화면의 항목 이름은 `화면 언어`이고, 고르는 값은 `en`과 `ko`다(`crates/hbs_view_settings/src/items.rs` 66~73행, `view.rs` 159~163행).
   실패 방식: 계약을 보고 제품 팩 확인, 파일 종류, 저장 경합, CLI 글을 확인하는 호출자와 검토가 코드와 다른 답을 얻는다. 설명서를 따르는 사용자는 `언어`나 `한국어`라는 항목을 찾지 못한다.

F5 [경미] 계약 문서에 없는 7단계의 새 공개 표면(판정 86.14 "적히지 않은 공개 표면을 고친다"). `hbs_catalog.md`, `hbs_plan.md`, `hbs_files.md`의 7단계 절은 `scenario-csv.md`를 가리키는 한두 줄이고, `scenario-csv.md`는 Rust 표면을 적지 않는다.
   - `hbs_catalog`: `CsvCommand`, `CsvKind`(`Wait`, `Action`, `Event`, `LevelEnd`), `CsvRole`, `CsvMap`, `CsvCommands`, `CsvLookup`, `decode_csv_map`, `Registry::csv_commands`, 매니페스트 조각의 `csv_map`.
   - `hbs_plan::scenario_csv`: `convert`, `Format`, `Reason`, `Refusal`(`label`, `translated`), `HEADER`, `MAX_BYTES`, `MAX_ROWS`.
   - `hbs_workspace::scenario_file`: `FileError`, `format`, `read`, `prepare`, `publish`와 다시 내보낸 `convert`·`Format`·`RegistrySnapshot`(`hbs_workspace.md`는 바뀌지 않았다).
   - `hbs_cli`: `Command::Export`, `command_language`, `export_record`, 공개 모듈 `presentation`(`select`, `language`, `label`, `is_english`)과 `#[macro_export]` 매크로 `console_format!`, `console_write!`, `console_writeln!`.
   - `hbs_schema`: `Language::label`, `LocalizedText`, `human_format!`, `human_text!`(`hbs_schema.md`에는 `translation`과 `message_in`만 있다).
   - `hbs_testkit::measurement`(`Stats`, `commit`)(`hbs_testkit.md`에 없다).
   실패 방식: 계약 문서로 크레이트 표면을 확인하는 호출자와 다음 검토가 이 표면과 불변식(예: `presentation`의 첫 선택이 이기고 다시 고르면 `Err`, `Refusal.translated`가 있을 때만 다른 언어)을 알 수 없다.

F6 [주요] CSV 변환 거부 글의 언어와 내부 표기(`crates/hbs_plan/src/scenario_csv/mod.rs` 66~87행 `Refusal::label`, `cells.rs`의 세부 글, `crates/hbs_files/src/load.rs` 394행). 판정 90.2·90.3, ADR 0037 A의 1, ACC-7.5. 화면 렌즈 C와 겹친다.
   - 거부 줄은 화면 언어의 고정 낱말과 이유 이름 뒤에 `detail`을 붙인다. `detail`은 `.hbt` 구문 진단(`reverse.rs` 41행)만 번역이 있고, 나머지(`missing equals`, `unterminated quote`, `trailing quoted field data`, `six columns`, `{MAX_BYTES} bytes / {MAX_ROWS} lines`, 팩 대응표의 `csv-map.toml: command 1: kind / observe`, `missing provider or spelling`)는 영어 한 벌이다.
   - 팩 대응표의 TOML 오류는 `format!("csv-map.toml: {err:?}")`, 곧 `TomlError`의 Rust `Debug` 꼴로 `detail`에 들어가 같은 줄에 나온다.
   실패 방식: 화면 언어 `ko`에서 `fixtures/s7/csv/refusal.csv`를 가져오면 그 4행의 알림이 `4 · 변환할 수 없음 (매개변수 오류: missing equals) · 1,3,Wait,waitTime,2,missing equals`처럼 한 줄에 두 언어가 섞인다. 깨진 `csv-map.toml`이 있는 팩에서는 Rust 구조체 표기가 보인다. `formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion`은 고정 낱말과 원문 행이 들어 있는지만 보므로 이 상태를 잡지 못한다. 기대: 호스트가 지은 글은 화면 언어 한 벌이고, 원문 값만 받은 그대로이며, `Debug` 꼴이 화면에 없다.

F7 [경미] `report-7.md`의 빠진 몫(지시 "보고", AGENTS 8절).
   - 새 시험 `presentation_words_in_either_language_are_outside_diagnostic_identity`(`crates/hbs_schema/tests/diagnostic/mod.rs` 61행)가 보고에 없고, 잡는 변이도 적히지 않았다.
   - 지시가 요구하는 "설계를 고쳐야 할 곳" 절이 없다. 고칠 곳이 있다. 설계 16장 F7.4(main 1859행)는 아직 "판정 낱말을 ux 3절의 고정 어휘 그대로 싣는다"이고 코드와 판정 86.10은 기록 철자다. UC-7.6 1(main 1955행)은 측정 명령으로 2단계의 `hbs_view_source --example measure`를 든다.
   - 리드 요청 3의 "병합 후 release 측정"에 쓸 예제 이름(`hbstudio`의 예제 `studio_measure`)과 명령이 보고 어디에도 없다.
   실패 방식: 주도 세션이 보고만 보고는 새 시험 하나의 질을 판정할 수 없고, 설계 글을 고칠 자리와 release 측정의 대상을 찾으려면 코드를 읽어야 한다.

## 계약의 문제

1. ACC-7.1의 "이름 훑기의 예외 목록이 비었다"는 가지 밖의 몫이다: `names.json`의 `about` 첫 줄("The only exception is legacy/."), `tools/README.md`의 legacy 절, gate 스크립트의 예외. 74.7·85.3대로 주도 세션이 병합 때 거둔다. `stageEndCrates = ["hbs_plan"]`도 남은 빈 예외다(트리의 `.rs`에 `NotSupportedYet`이 없다).
2. 범위 밖이라 가지가 고칠 수 없는, `legacy\`가 있다고 현재 시제로 적은 문장: `docs/architecture/overview.md` 40행, `interfaces.md` 35·139·146행, `dependencies.md` 7행. 설계 16장 F7.6("legacy를 가리키던 문장을 고친다")의 몫이다. `quality-rules.md` NM-1("`legacy\` 밖에 나오지 않는다")은 범위 안이지만 폴더가 없어진 뒤의 읽기는 주도 세션이 정한다.
3. `docs/spec/glossary.md`는 첫머리에 "이 문서는 주도 세션이 고친다"라고 적는데 `scope.txt`의 `docs/spec/**`가 S47-X에게 그 파일을 열어 주어 S7-D가 한 행을 고쳤다. 고친 행의 "영어 식별자" 칸은 `태그 \`pre-pivot\``다. 어느 쪽이 그 문서의 주인인지 정해야 한다.
4. `hbs_cli.md`는 `--lang`을 "전역 옵션"이라고만 적는다. 코드(`command_language`)는 첫 인자일 때만 받고, `export … --lang ko`처럼 뒤에 두면 `Unknown`이다. 자리를 계약이 정해야 한다.
5. ADR 0037 A의 6("화면 글의 영어판은 명세의 표에 열로 더한다")이 `docs/interfaces/`의 사람용 글 표(`hbs_cli.md` 8절 등)에도 적용되는지는 주도 세션이 정한다. F4의 넷째 항목은 적용된다고 읽었다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않았다. F3의 실패는 코드 읽기에서 나온 추론이다. release 측정과 실제 화면·장비는 이 검토의 몫이 아니다.
- 원격 태그 `pre-pivot`이 있는지, 옮긴 세 크레이트가 그 태그의 원천과 어떻게 다른지는 대조하지 않았다(S7-P0, 주도 세션 몫).
- CSV 문법과 슬롯 시간 규칙의 `pre-pivot` 대조, 변환 짝의 정확성(렌즈 A), 내보내기 바이트(렌즈 B), 화면 글 전체의 언어(렌즈 C), 디버그 경쟁과 지식 통로(렌즈 D)는 이 렌즈가 걸친 곳만 보았다.
- 6단계 검토 범위였던 S7-CX(8208bbab)는 계약 글이 지금 코드와 맞는지만 보았다.

REVIEW S47-X 499ca9d4d84fb9c24916591a08711396f6484f89 verdict=수정 필요
