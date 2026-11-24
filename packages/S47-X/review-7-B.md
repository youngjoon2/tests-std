# S47-X 검토 (7단계, 렌즈 B: 기록 내보내기와 바이트)
- reviewed_commit: 499ca9d4d84fb9c24916591a08711396f6484f89 | base: d793800fff2bdeccba120ab2bcb9df92dc0ce0ef (범위 1: 6d48d88de32ced0732d5c2db74c4c1759ead17cb...38271668) | verdict: 수정 필요

## 수행한 검증

- 읽은 것: worktree의 `AGENTS.md`, `brief.md`, `scope.txt`, `plan-7.md`, `report-7.md`, `review-brief-7.md`, 판정 85·86의 10·87·88·89·90절, main의 설계 7장 113행 부근과 16장 7절(F7.3·F7.4, UC-7.1~7.3, 7.4 물결, 7.6), main의 requirements EXE-6, 계약 `hbs_record.md`의 내보내기 판 1과 10절, `hbs_cli.md`의 기록 내보내기 절과 15절, `hbs_files.md` 36절, `hbs_run_store.md`의 fold_run·MissingLf 글, `docs/spec/scenario-and-export.md`.
- 범위 1(`git diff 6d48d88d...38271668`)의 `hbs_record`(S7-N1)를 끝까지 읽었다. 그 판의 한국어 판정 낱말과 `판정 줄 없음`은 6단계 수정 회차(5f851212, 주도 세션이 읽음)에서 기록 철자로 바뀌어 있어, 결함은 499ca9d4의 최종 상태로 판단했다.
- 범위 2에서 렌즈 B의 것을 끝까지 읽었다: `hbs_cli`의 `export.rs`, `command.rs`의 `export_args`, `main.rs`의 내보내기 갈래, `tests/export/mod.rs`(S7-N2), `hbs_files/src/save.rs`의 `write_and_publish`와 그 시험, `rename.rs`의 `rename_handle_no_replace`, `hbs_workspace/src/scenario_file.rs`, `documents.rs`의 CSV 읽기 전용 갈래, `hbstudio/src/assembly_test_file.rs`, `hbstudio/tests/test_formats/mod.rs`(가져오기·내보내기의 바이트 몫만), `hbstudio/tests/stage6/author.rs`(S7-AUTHOR-E2E)와 `fixtures/s7/author/*`.
- 최종 상태로 읽은 것: `hbs_record/src/export.rs`, `hbs_record/tests/export/mod.rs`, `hbs_run_store::read_input`·`fold_run`·`Lines`, `hbs_runs/src/load.rs`의 입력 사본 읽기, `hbs_text::TextDocument::parse`·`as_bytes`, `hbs_wire`의 머리 `level` 읽기와 `malformed_header_metadata_is_never_silently_discarded`.
- 기준 파일: `fixtures/s7/export/*` 전부를 `cat -A`로 보았다(XML은 LF, CSV는 CRLF, BOM 없음, 판 필드 있음). `bench.hbt`와 `fixtures/s1/project/tests/no_verdict.hbt`의 SHA-256을 계산해 시험의 손 다이제스트(`cd8d1055…`, `f58db699…`)와 같은 것을 확인했다.
- cargo와 gate는 돌리지 않았다(지시). 아무 파일도 고치지 않았다.

## 수용 기준 대조

| 기준(렌즈 B) | 확인 | 판단 |
|---|---|---|
| 판정 여덟 가지의 JUnit·CSV 바이트 | `every_bench_verdict_keeps_source_checks_reason_and_reported_capability`가 여덟 판정, 이유, checks, `hbs.id` 행을 `bench.xml`·`bench.csv`와 바이트로 견준다. failure 1, error 3, skipped 3, tests 8 | 닫힘 |
| 판정 없음 = skipped, `no_verdict_line`, `checks=0`, 통과로 옮기지 않음 | `completed_simulation_without_judging_lines_is_skipped_and_preserves_zero_checks`(손 기록 fold → 손 바이트) | 닫힘 |
| 미완 기록, 제어 상실 | `rehearsal_run_issue_and_ambiguous_path_match_the_hand_report`(`run-edge.*`), `record_failures_are_run_level_…` | 이 둘만 닫힘. 거부·사고·무장 거부·확인되지 않은 끝 상태·테스트 없음은 시험이 없다(F1) |
| 연습·시뮬레이션·벤치의 라벨 | `hbs [simulated] [rehearsal]`, `hbs [bench]`, CSV의 `source`·`rehearsal` 칸을 손 바이트로 본다 | 닫힘. 다만 `[bench]` 기준은 손 벤치 기록이 아니다(F1) |
| 알 수 없는 검증 철자를 통과로 바꾸지 않음 | `VerificationLevel`은 닫힌 셋이고 머리 줄의 모르는 `level`은 `hbs_wire`가 거부한다(`malformed_header_metadata_is_never_silently_discarded`). 그러면 `fold_run`이 실패해 `hbs export`는 종료 코드 2다. 검증이 없는 역할은 CSV 빈 칸, JUnit 속성 없음이다 | 구조로 닫힘. 내보내기 층의 시험은 없다(계획의 약속, 결함으로 세지 않음) |
| XML 특수문자, 속성의 탭·CR·LF, XML에 쓸 수 없는 글자 | `run-edge.xml`의 `&#9;&#13;&#10;`, `bench.xml`의 `&amp;`·`&quot;`, U+0000 거부 | `<`·`>`는 시험 없음(F3) |
| CSV 인용 | `bench.csv` 1행(쉼표와 큰따옴표) | CR·LF 셀은 시험 없음(F3) |
| 입력 사본에서 읽는 id, 해시 불일치·누락의 실패 | 순수 층: `missing_input_mismatched_digest_and_missing_test_line_fail_the_projection`. CLI: 실제 `read_input`이 바이트를 해시하고 불일치·없음에서 stdout 빈 채 종료 2. id는 `bench.hbt` 9행의 `id example_id`가 `hbs.id` 행이 되는 것을 손 바이트로 본다 | 닫힘. `AmbiguousId`는 시험 없음(F2) |
| `hbs export`의 표준 출력, 종료 코드, 화면 언어와 무관한 바이트 | `export_uses_only_the_named_record_and_writes_exact_bytes_to_stdout`: 감독한 실제 `hbs.exe`, 한글·공백 경로, 기본·`en`·`ko`에서 같은 바이트, stderr 빔. 없는 폴더와 `--format xml`에서 종료 2. 내보내기는 `current_exe`·`app_places` 앞에서 끝나 프로젝트·팩·설치 자리를 읽지 않는다 | 닫힘. 입력 자리가 실행 폴더의 부모라는 것은 시험이 가리지 못한다(F4) |
| S7-AUTHOR-E2E 저장 바이트와 기록의 입력 사본 | 손 기준 `fixtures/s6/author/scenario.hbt`와 저장 파일, 실행 뒤 원본 파일, `RunResults::input_text`(디스크의 `inputs\<hex>`를 `read_input`으로 해시 확인해 읽음)를 바이트로 견준다. 원천 Simulated, NoVerdict, checks 0, 엔진 종료 0 | 닫힘 |
| 데이터 손실(BOM, 혼합 개행, 끝 개행) | `.hbt`→`.hbt`의 가져오기·내보내기는 읽은 바이트나 `TextDocument::as_bytes`를 그대로 쓴다. `test_formats`가 BOM+CRLF 원문의 가져오기와 내보내기 바이트를 본다. 혼합 개행 사례는 없지만 경로가 변환 없이 바이트를 복사한다 | 닫힘 |
| 새 파일 게시 때 기존 파일 보존 | `SaveBaseline::Absent`는 Windows에서 같은 핸들로 덮어쓰지 않는 이름 바꾸기로 게시한다. `destination_created_after_the_initial_comparison_survives_publication`이 비교 뒤 생긴 파일의 바이트와 임시 파일 정리를 본다. 앱 시험은 이미 있는 대상(`owned`)의 보존을 본다 | 동작은 닫힘. 계약 36절의 글이 거짓이 됐다(F5) |

## 결함

F1 [주요] `crates/hbs_record/src/export.rs`의 `run_outcome`과 `crates/hbs_record/tests/export/mod.rs`. 계약 `hbs_record.md` 내보내기 판 1("종료되지 않은 기록, 제어 상실, 거부·사고, 확인되지 않은 끝 상태는 실행 수준의 별도 testcase `[run]`에 error로 싣는다. 완료했으나 테스트가 하나도 없으면 같은 자리에 skipped를 쓴다"), 판정 86절의 10(`[run]`에 손 기준), 설계 16장 7.6("`[bench]`는 손 벤치 기록으로만 본다"), AGENTS 12절(시험은 동작이 깨지면 실패해야 한다), 정직성 2절의 6.
   실패 방식: 실행 수준의 갈래 가운데 시험이 닿는 것은 `incomplete`와 `control_lost` 둘뿐이다. (1) 테스트가 모두 통과하고 꼬리까지 있는 벤치 기록에 끝 상태 `unknown`·`failed`·`commanded`가 있을 때, `end_states` 갈래를 지우거나 조건을 뒤집어도 어떤 시험도 실패하지 않는다. 그 변이 아래에서 JUnit은 `failures="0" errors="0"`인 통과 묶음이 되어 CI가 안전 상태를 모르는 벤치 실행을 녹색으로 본다. 반대로 확인된(`confirmed`) 끝 상태까지 `[run]` 오류로 내는 변이도 잡히지 않는다: 내보내기 시험의 어느 기록에도 `end_state`가 없다. (2) `refused`, `arm_refusal`(`arm.<state>`), `fault` 줄의 갈래를 지워도 시험이 실패하지 않는다. (3) 완료했고 테스트가 0개인 기록의 `no_tests` skipped 갈래를 지우면 `tests="0"`인 빈 묶음이 나오는데 이것도 잡히지 않는다. `[bench]` 기준(`bench.xml`·`bench.csv`)은 손 벤치 기록이 아니라 시뮬레이션 손 기록의 fold를 메모리에서 원천·시계·검증만 바꾼 값이라, 실제 벤치 기록이 갖는 무장 머리와 `end_state` 줄을 거친 투영은 어디서도 바이트로 보지 않는다. 기대: 이 갈래들 각각이 바뀌면 실패하는 손 기준 시험.

F2 [경미] `crates/hbs_record/src/export.rs`의 `test_ids`(`ExportError::AmbiguousId`). 계약 내보내기 판 1("한 테스트의 복수 id는 오류다").
   실패 방식: 입력 사본의 한 `test` 블록에 `id` 줄이 둘 있을 때, 오류 대신 첫 id(또는 마지막 id)를 골라 내보내도록 바꿔도 어떤 시험도 실패하지 않는다. `AmbiguousId`를 만드는 시험이 없다. 기대: 그 입력에서 두 형식 모두 오류이고 이를 시험이 단언한다.

F3 [경미] `crates/hbs_record/src/export.rs`의 `csv_row`와 `xml_attr`, 기준 `fixtures/s7/export/*`. 계약 내보내기 판 1("쉼표, 인용 부호, CR 또는 LF가 있는 셀은 큰따옴표로 감싼다", XML 특수문자 이스케이프), `report-7.md`의 ACC-7.2 행("CSV 인용을 손 바이트와 대조").
   실패 방식: `csv_row`의 인용 조건에서 `'\r'`·`'\n'`을 빼도 시험이 실패하지 않는다. 그러면 원문의 홀로 선 CR(`TextDocument`는 LF가 따르지 않는 CR을 내용으로 둔다)이 든 제목이 CSV에서 인용 없이 나가 표 도구가 행을 나눈다. CSV 기준 셋 가운데 CR·LF가 든 셀은 없고, LF·탭이 든 제목은 JUnit에서만 본다. 마찬가지로 `xml_attr`의 `<`·`>` 갈래를 지워도 시험이 실패하지 않는다(기준의 사용자 글에 `<`·`>`가 없다). 기대: 이 인용·이스케이프가 바뀌면 손 바이트 대조가 실패한다.

F4 [경미] `crates/hbs_cli/tests/export/mod.rs`(`export_uses_only_the_named_record_and_writes_exact_bytes_to_stdout`). `hbs_cli.md` 기록 내보내기 절과 `scenario-and-export.md`("명령에 넘기는 폴더는 run.jsonl이 들어 있는 실행 하나다. 그 상위 폴더의 inputs에…"), AGENTS 12절.
   실패 방식: 자식 `hbs.exe`의 현재 폴더가 실행 폴더의 부모와 같아서, 입력 사본을 실행 폴더의 부모가 아니라 현재 폴더의 `inputs`에서 찾도록 바꿔도 시험이 통과한다. 다른 실행 폴더에서 CI가 `hbs export records/<실행>`을 부르면 그 변이 아래에서는 사본을 찾지 못하고 실패한다. 시험 이름이 말하는 "이름 붙인 기록만 쓴다"도 검사되지 않는다: 자리에 기록이 하나뿐이라 다른 실행 폴더(예: 가장 최근 실행)를 읽는 변이를 가리지 못한다. 기대: 이 두 변이가 시험을 실패시킨다.

F5 [경미] `crates/hbs_files/src/save.rs`의 `write_and_publish`(S7-G-CSV 커밋 c5536398)와 `docs/interfaces/hbs_files.md` 36절. brief "설계와 계약"(병합된 계약의 규칙을 바꾸면 계약 글을 함께 고친다), AGENTS 10절.
   실패 방식: `SaveBaseline::Absent`의 저장(새 문서 첫 저장, 설정 파일 첫 저장, 테스트 파일 가져오기·내보내기)이 이제 임시 파일을 닫지 않은 채 같은 핸들로 덮어쓰지 않는 이름 바꾸기를 한다. 비교 뒤에 대상이 생기면 결과는 `Step { step: Replace, failure: AlreadyExists, leftover: None }`이다. 36절은 여전히 "sync_all한 뒤 닫아 rename으로 대상을 바꾼다", "비교와 교체 사이를 잠그지 않으므로 그 사이의 바깥 변경을 막는다고 가정하지 않는다"라고 적고, 표의 "새 문서 첫 저장 | Absent | 있을 때 ChangedOnDisk(그 판)"만 말한다. 계약을 읽는 호출자는 이 경쟁에서 `ChangedOnDisk`를 기대하지만 `Step(Replace)`를 받는다. 실제로 `scenario_file::FileError::message`는 `ChangedOnDisk`만 `Destination already exists`/`대상 파일이 이미 있음`으로 보이고, 같은 사실이 경쟁으로 생기면 교체 단계의 OS 실패 글로 보인다. 기대: 계약 글이 Absent의 게시 방식과 그 경쟁의 결과를 말한다.

F6 [경미] `docs/interfaces/hbs_record.md` 10절 표의 "JUnit, CSV 내보내기 | 7단계의 내보내기 절과 기준 파일에 대응을 고정한다" 행과 `docs/interfaces/hbs_cli.md` 15절 표의 "JUnit, CSV 내보내기 | 7단계(EXE-6)" 행. brief "뒤 커밋은 거짓이 된 문장만 고친다", 설계 16장 7.5(이 두 행은 S7-CX·N1·N2의 몫).
   실패 방식: 7단계 끝 트리에서 `hbs_record::export`와 `hbs export`가 있는데, 두 계약의 "이 단계에 없는 것" 표가 내보내기를 아직 없는 것으로 적는다. `hbs_record.md` 10절은 닫힌 행을 표에서 뺀다고 스스로 적는다(표 아래 글). 기대: 단계 끝 계약에 있는 표면을 없다고 말하는 행이 없다.

F7 [경미] `crates/hbs_cli/src/command.rs` 250~257행. 검토 초점의 "글이 코드와 맞는가"(문서 주석이 붙은 함수의 동작을 말해야 한다).
   실패 방식: `run_args`의 문서 주석("The arguments after `run` … every other argument a test file, in the order given.")과 `export_args` 사이에 `export_args`가 끼어 들어가, 그 주석이 이제 `export_args`의 문서다. `export_args`는 폴더 하나만 받고 둘째 위치 인자를 `Repeated`로 거부하므로 주석이 동작과 반대를 말하고, `run_args`는 문서가 없어졌다. 기대: 각 함수의 문서가 그 함수의 동작을 말한다.

## 계약의 문제

1. **`[run]` 행의 이유 철자.** 계약 내보내기 판 1은 실행 수준 항목이 error나 skipped라는 것만 정하고 message의 글을 정하지 않는다. 코드는 `incomplete`, `control_lost`, `refused`, `arm.<state>`, 사고 철자, `<role>/<channel>=<state>`를 `; `로 잇고, 테스트가 없으면 `no_tests`를 쓴다. 판 1의 바이트가 CI의 입력인데 이 꼴과 차례, 구분자가 계약에 없어 주도 세션의 판정이 필요하다(F1의 손 기준이 무엇을 고정해야 하는지도 여기에 기댄다).
2. **설계 16장의 CSV 낱말.** main의 16장 F7.4("판정 낱말을 ux 3절의 고정 어휘 그대로 싣는다")와 UC-7.2 흐름 3("판정 칸은 고정 어휘를 바꾸지 않고 싣는다")이 판정 86절의 10, EXE-6, 설계 7장(기록 철자, 화면 언어와 무관)과 맞서 있다. F7.3과 7장은 87절의 3에서 고쳐졌고 이 두 곳은 남았다. 설계는 주도 세션 몫이다.
3. **id가 있는 행의 `file`.** 계약은 id가 있으면 "file과 title은 기록의 경로와 제목"이라고만 적는다. 같은 다이제스트에 경로가 여럿이거나 경로가 없을 때 코드는 id 없는 행과 같이 다이제스트를 싣는다. 계약 글에 그 경우가 없다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않아 시험 통과는 보고서의 gate 줄로만 안다.
- 기준 파일이 손으로 쓴 값인지는 이력으로 증명할 수 없다(코드와 같은 커밋에 들어왔다). 내용은 계약 글과 손 계산(다이제스트, 개수, 이스케이프)으로 대조했다.
- `rename_handle_no_replace`의 Windows 동작(`FILE_RENAME_INFO`의 ReplaceIfExists가 0, DELETE 접근)은 코드와 시험 하나로만 읽었다.
- 실제 벤치 기록(무장 머리, `end_state` 줄)을 fold한 결과가 `[bench]` 기준과 같은 꼴인지는 손 벤치 기록이 없어 대조하지 못했다(F1).
- 한국어 오류 글(`explain`, `store`)의 낱말과 언어 섞임은 렌즈 C가 본다. CSV 문법과 변환의 뜻은 렌즈 A가 본다.
- 실제 CI 도구가 이 JUnit을 읽는지는 설계에 없는 확인이라 하지 않았다.

REVIEW S47-X 499ca9d4d84fb9c24916591a08711396f6484f89 verdict=수정 필요
