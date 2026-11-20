# S2-N5 검토
- reviewed_commit: 714e30edf9f3bc7163ba02c7ba8614c03eeae89e | base: 037a3bbe3294db6df70e6e63b5ca7188f8d389f9 | verdict: 수정 필요

## 수행한 검증

- 읽은 것
  - `AGENTS.md`(Rev 14), `brief.md`, `scope.txt`, `report.md`.
  - 필독 문서
    - 검토한 커밋의 `docs/interfaces/hbs_cli.md` 전체.
    - `hbs_script.md` 4.2, 20, 25절. `hbs_testkit.md` 3~5, 7, 8절.
    - `S2-C\decisions.md` 9절 행 c, 17, 19, 20절. `S2-C\step0.md` 1절. `S2-C\part-lang.md` 3.7, 5절. `S2-C\plan.md`의 S2-N5 행.
- `git diff 037a3bb...714e30e`의 13개 파일을 끝까지 읽었다. 대상은 `src/command.rs`, `fmt.rs`, `lib.rs`, `main.rs`, `save.rs`, `text.rs`, `tests/args/mod.rs`, `tests/fmt/*`, `tests/hbs_cli.rs`, `docs/interfaces/hbs_cli.md`다.
- 대조한 코드
  - `src/save.rs`와 `crates/hbs_workspace/src/disk.rs`의 `write_replacing`.
  - `crates/hbs_script/src/standard.rs`의 `format`: 패치를 내는 조건과 `HasErrors`의 조건.
  - 시험 도우미 `tests/support/mod.rs`(`lines_of`, `supervised`, `case_folder`)와 `tests/load/mod.rs`의 `Case`.
  - `FMT_CASES`의 파일 아홉(`fixtures/s2/script/fmt/`).
- 범위
  - 바뀐 경로는 모두 `scope.txt`의 `path` glob에 맞는다. 보호 경로, `Cargo.toml`, `Cargo.lock`은 바뀌지 않았다.
  - S2-C2의 파일(`load.rs`, `run.rs`, `link.rs`, `session.rs`, `output.rs`와 그 시험)은 건드리지 않았다.
- worktree: HEAD가 검토한 커밋이고 작업 트리는 깨끗하다.
- 하지 않은 것: cargo와 gate(지시대로).

## 수용 기준 대조

1. 19절의 꼴, 동작, 종료 코드, 보장마다 시험이 있는가: **대부분 있다. 빈 곳이 하나다(F1).**
   - 바뀔 파일과 그대로인 파일: `files::every_format_case_…`, `files::a_file_already_in_the_standard_form_is_not_written`. 둘째 시험은 대상을 공유 읽기만 허락해 잡아 둔다. 그래서 그 파일을 쓰려 하는 변이를 잡는다.
   - BOM과 CRLF: `files::a_byte_order_mark_and_crlf_line_ends_stay`. BOM과 CRLF로 쓴 `spacing`으로 바꾸어 쓰기를 거쳐서 본다.
   - `--check`의 stdout과 코드: `files::check_writes_nothing_…`, `calls::an_output_that_fails_…`.
   - 파일 여럿의 코드: `files::the_code_of_several_files_…`. "마지막 파일의 코드"로 바꾼 변이와 "처음 0이 아닌 코드"로 바꾼 변이를 모두 잡는다.
   - 같은 파일 둘: `files::a_file_given_twice_…`, `args::the_files_and_check_…`.
   - 저장 실패: `files::a_failed_save_…`(걸음 `바꾸기`), `calls::a_save_whose_temporary_name_is_taken_…`(걸음 `임시 파일 쓰기`, 남의 파일을 건드리지 않음), `save::tests`의 셋.
   - `.hbt`가 아닌 파일, 인자 규칙의 거절, 사용법 줄: `args`의 넷. 실행 파일 시험은 메시지, 19.1절의 사용법 줄, 2, 빈 stdout을 바이트로 본다.
   - 빈 곳: 19.2절의 5와 7(결정 20절의 7)을 보는 시험이 없다(F1).
2. 1만 줄 문서의 `--check`: `files::a_document_of_ten_thousand_lines_…`가 감독기 아래에서 돈다. 1과 경로 줄을 단언하고 시간은 찍기만 한다.
   - 보고서에 141, 140, 139, 147, 140 ms가 있다.
   - 그 수는 감독기를 거치지 않고 시험 실행 파일을 작업자로 직접 띄워 얻은 것이다(계약의 문제 5).
3. 1단계 시험: **충족.**
   - 1단계 시험 가운데 바뀐 것은 `tests/args/mod.rs`의 `the_first_argument_is_the_command` 하나와 `tests/hbs_cli.rs`의 모듈 목록뿐이다. 이것이 `step0.md` 1절의 목록이다.
   - 다른 1단계 시험 파일은 차이에 없다.
4. 핵심 gate: 보고서의 출력은 PASS다. 다시 돌리지 않았다.

## 결함

F1 [주요] `crates/hbs_cli/tests/fmt/` 전체. 수용 기준 1을 어긴다("19절의 … 동작 … 마다 시험이 있다"). 대상 동작은 `hbs_cli.md` 19.2절의 7(결정 20절의 7: 거절되지 않은 파일의 경고는 쓰지 않는다)과 19.2절의 5다. 19.2절의 5는 거절된 파일에서 층 `syntax`와 `structure`의 진단을 심각도와 상관없이 쓰고, `<n>`은 `error`만 센다.
   - 실패 방식: 아래처럼 바꾸어도 모든 시험이 통과한다.
     - `fmt`가 거절되지 않은 파일의 스크립트 진단(경고 `window-not-attached`)도 stderr에 쓴다.
     - 거절된 파일에서 `error` 진단만 쓴다.
     - `<n>`이 쓴 진단 전부를 센다.
   - 이유
     - fmt 시험이 쓰는 파일 가운데 거절되지 않은 것은 진단이 0개다: `FMT_CASES`의 넷, BOM과 CRLF로 쓴 `spacing`, `full_bom_crlf`, 1만 줄 문서.
     - 거절되는 `refused.hbt`는 `error` 진단(`unknown-keyword`) 하나뿐이다.
     - 그래서 경고가 있는 파일이 어느 시험에도 없다.
   - 기대: 둘을 보는 시험이 있다.
     - 거절되지 않았고 경고가 있는 파일: 코드는 0(또는 `--check`의 1)이고 stderr는 비어야 한다.
     - 거절되었고 경고와 오류가 있는 파일: 두 진단 줄이 목록 순서로 나오고, 거절 줄의 `<n>`은 오류의 수여야 한다.

F2 [경미] `crates/hbs_cli/tests/fmt/files.rs`의 경로 줄 비교(`lines_of(&ran.stdout) == [line_of(&path)]`). 대상은 19.2절의 3 "줄 끝은 LF다"다.
   - 실패 방식: `--check`가 경로 줄을 `<경로>\r\n`으로 써도 시험이 통과한다.
   - `support::lines_of`는 흐름이 `\n`으로 끝나는지만 보고, `str::lines`로 줄 끝의 `\r`까지 떼어 낸다.
   - 기대: 경로 줄의 바이트가 `<경로>\n`인지 보는 시험이 있다.

F3 [경미] `crates/hbs_cli/src/fmt.rs`, `Files::one`의 `if formatted == bytes { return FmtCode::Clean; }`. AGENTS 10을 어긴다(쓰지 않는 코드를 남기지 않는다).
   - 실패 방식: 어떤 입력에서도 이 갈래가 돌지 않는다. 이 갈래를 지워도 어떤 시험도 실패하지 않는다.
   - 이유
     - `hbs_script::format`은 바이트가 다른 곳에만 패치를 낸다(`standard.rs`).
       - `reindent`는 폭이 다를 때만 패치를 낸다. 노드 줄의 들여쓰기에 탭이 있으면 그 파일은 `Broken`이라 거절된다.
       - 코드 패치는 글이 다를 때만 낸다.
       - `hbs_script.md` 25절: "이미 표준인 문서는 패치가 없다".
     - 그래서 패치가 있으면서 적용한 바이트가 읽은 바이트와 같은 파일은 없다.
     - 19.7절의 읽기 15는 이 갈래를 계약으로 적었다. 그 행의 이유 칸도 "둘은 같다"고 쓴다.

## 계약의 문제

1. **저장 전의 비교 걸음이 없다(19.5절에 새로 적은 줄).**
   - 일어나는 일: `hbs fmt`가 파일을 읽은 뒤, 바꾸기 전에 다른 프로그램이 그 파일을 쓰면 그 바이트가 사라진다. 그 자리에는 정리한 옛 바이트가 들어가고, 아무 메시지도 없다.
   - 지시의 글은 "1단계와 같은 안전한 쓰기(임시 파일, 바꾸기)"다. 1단계 편집기의 저장(`hbs_workspace.md` 3.7절)은 첫 걸음이 비교다. S2-N5는 둘째와 셋째 걸음만 가져왔다.
   - ER-7은 지킨다. 명령줄의 정리에 비교 걸음이 필요한지는 주도 세션이 정할 일이다. 보고서는 이것을 19.5절에 적었을 뿐 요청에 넣지 않았다.
2. **저장 구현이 둘이 되었다.**
   - `hbs_cli/src/save.rs`는 `hbs_workspace/src/disk.rs`의 `write_replacing`과 거의 줄마다 같다: `create_new`, `sync_all`, `rename`, `discard`, 걸음 둘, 임시 파일 이름의 꼴.
   - `hbs_workspace`는 모델 계층이고 그 함수는 `pub(crate)`라서 실행 파일 계층이 쓸 수 없다. AGENTS 10(중복 구현)을 이 꾸러미 안에서는 풀 수 없다(보고서의 요청 4).
3. **저장 실패 메시지의 자리.**
   - 결정 20절의 4는 "a row of 8"이라고 했다. 지시는 문서에서 19절과 8.1절의 새 행만 고치게 했다.
   - 그래서 그 행이 19.8절에 있다(보고서의 요청 1).
4. **맞지 않게 된 줄.** 결정 17절은 꾸러미가 끝낸 단계 상태의 문장을 고칠 수 있게 한다. 그러나 지시는 19절과 8.1절의 새 행으로 좁혔다. 그래서 아래 줄이 지금의 코드와 맞지 않는다.
   - `hbs_cli.md`
     - 머리의 "계약 50" 줄: "글만 있고 코드는 1단계 그대로다".
     - 2절의 코드 묶음(`Command`, `UsageError`)과 `Command` 행("1단계는 `run`뿐").
     - 3.2절의 "뒤 계약의 명령" 목록과 15절의 `fmt` 행.
     - 8.1절 머리 "(메시지 뒤에 3.1절의 사용법 줄)": `NotHbt` 행의 칸에 적은 예외와 어긋난다.
     - 19절 머리는 3.2절, 2절, 15절을 19절이 대신한다고 적었다. 머리 줄과 8.1절 머리는 들지 않았다.
   - 사용자가 보는 글 `hbs: 명령이 없다. 이 단계의 명령은 run 하나다`(`Missing { option: "run" }`)
     - `fmt`가 생겨서 이제 사실이 아니다(정직성).
     - 1단계 시험 `tests/binary`가 이 글을 고정하고, 수용 기준 3이 그 시험을 그대로 두게 한다(보고서의 요청 2, 3).
   - 3.3절 첫 인자 표의 `fmt` 행은 고쳤다.
     - 옛 19.6절이 S2-N5에게 이 행을 바꾸라고 했고, 결정 17절에도 맞는다.
     - 지시의 글자와는 다르다.
5. **수용 기준 2의 측정과 감독기.**
   - 감독기는 통과한 사례 폴더를 작업자의 stdout 파일과 함께 지운다(`hbs_testkit.md` 3.2절의 9, 3.3절). 그래서 시험이 찍는 시간은 gate나 cargo 실행에서 볼 수 없다.
   - 보고서의 수는 시험 실행 파일을 작업자 표식과 손으로 쓴 장벽 바이트로 직접 띄워 얻은 것이다. 그 작업자는 감독기의 Job 밖에 있었다. `hbs.exe`만 `run_bounded`의 Job 안에 있었다.
   - "한도 있는 감독기로 돌리고 걸린 시간을 보고서에 적는다"를 감독기를 통해 다시 해 볼 길이 지금의 도구에는 없다.

## 확인하지 못한 것

- gate PASS, 시험 수(단위 44, `main` 1, 통합 86), 잰 시간 다섯, 보고서의 변이 확인("시험 다섯이 실패")은 다시 해 보지 않았다(cargo를 돌리지 않았다).
- 잡아 둔 파일의 바꾸기 실패
  - 대상은 `FILE_SHARE_READ`만 허락한 핸들이 잡은 파일이다. `fs::rename`이 이 파일의 바꾸기에서 실패하는 데 두 시험이 기댄다.
  - 이 실패가 Windows의 빌드마다 같은지 보지 않았다. 이 PC의 gate에서는 통과했다고 보고되었다.
- 경로 끝에 구분자가 있는 인자는 실행해 보지 않았다.
  - 예: `a.hbt\`. Rust의 `file_name`이 끝 구분자를 무시하므로 `.hbt` 검사를 지난다.
  - 코드를 읽어 보면 그 뒤 읽기에서 시스템의 글과 함께 2로 끝난다.

REVIEW S2-N5 714e30edf9f3bc7163ba02c7ba8614c03eeae89e verdict=수정 필요
