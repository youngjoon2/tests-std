# S2-N5 보고
- rev: 14 | package: S2-N5 | status: done
- branch: pkg/S2-N5 | commit: cc8363d990077f452e6a31f8bd43fa158a1cd97d | gate: PASS

## 변경 요약

### 수정

- 커밋: `cc8363d990077f452e6a31f8bd43fa158a1cd97d`. 보고한 커밋 `714e30e` 위에 커밋 하나를 더했다. 보고한 커밋은 다시 쓰지 않았다.
- 결함마다 한 일(`fix.md`, 결정 21절)
  - **F1 고침.** `tests/fmt/files.rs`에 프로세스 시험 둘을 더했다. 시험 파일은 손으로 쓴 글이고, 두 시험은 먼저 `hbs_script::parse`로 그 파일의 진단이 기대한 것인지 본다(전제가 깨지면 시험이 크게 실패한다).
    - `the_warning_of_a_file_that_is_not_refused_is_not_written`: 경고 `window-not-attached`(층 `structure`) 하나만 있고 첫 줄에 정리할 공백이 있는 파일이다. `--check`는 1, 경로 줄, 빈 stderr다. 쓰기는 0, 빈 stdout과 stderr, 손으로 쓴 정리 뒤의 바이트다. 정리한 파일(경고가 남는다)을 다시 하면 둘 다 0이고 아무것도 쓰지 않는다.
    - `a_refused_file_says_its_warning_and_its_error_and_counts_the_error`: 6줄의 경고와 9줄의 오류 `unknown-keyword`가 있는 파일이다. `--check`든 아니든 2, 빈 stdout이고, stderr는 정확히 세 줄이다: `<경로>:6:3 warning[window-not-attached] …`, `<경로>:9:1 error[unknown-keyword] …`, `hbs: <경로>: 정리하지 않았다(오류 진단 1개, 위에 적었다)`. 바이트는 그대로다.
    - 변이 셋으로 확인했다. 시험 하나씩이 실패했고 되돌린 뒤 통과한다.
      - 거절되지 않은 파일의 진단도 쓴다: 첫 시험이 실패한다(stderr에 경고 줄).
      - 거절된 파일에서 `error`만 쓴다: 둘째 시험이 실패한다(두 줄).
      - `<n>`이 쓴 진단 전부를 센다: 둘째 시험이 실패한다(`2개`).
  - **F4 고침.** 저장의 첫 걸음으로 비교를 더했다(`src/save.rs`).
    - `save(bytes, read, target, temporary)`는 먼저 대상을 열어 `read.len() + 1` 바이트까지 읽고 `read`와 견준다. 다르거나 대상이 없어졌으면 `SaveFailure::ChangedOnDisk`이고 아무것도 만들거나 쓰지 않는다. 열거나 읽지 못하면 새 걸음 `SaveStep::Compare`의 실패다. 견준 뒤 핸들을 닫고 임시 파일과 바꾸기로 간다.
    - `SaveFailure`는 열거가 되었다: `ChangedOnDisk`와 `Step { step, detail, leftover }`.
    - `src/fmt.rs`: 저장을 `Files::store`로 떼었다. `ChangedOnDisk`는 코드 2와 새 19.8절의 줄 `hbs: <경로>: 읽은 뒤 디스크에서 바뀌었다. 쓰지 않았다`다. 그 뒤의 파일은 그대로 처리한다.
    - `src/text.rs`: `changed_on_disk`와 걸음 낱말 `비교`를 더했다.
    - 시험
      - `save::tests::a_file_that_changed_after_it_was_read_is_not_written`: 같은 길이의 다른 바이트, 한 바이트 더 긴 것, 짧은 것, 빈 것, 없어진 것. 대상 바이트는 그대로이고 폴더에 다른 파일이 생기지 않는다. 없어진 파일은 다시 생기지 않는다.
      - `save::tests::a_target_that_cannot_be_read_fails_the_compare_and_nothing_is_made`: 공유 없이 잡은 대상은 걸음 `Compare`의 실패이고 임시 파일을 만들지 않는다.
      - `fmt::tests::a_file_that_changed_on_disk_after_it_was_read_is_not_written_and_is_a_failure`: 바뀐 파일과 없어진 파일은 `Errored`와 그 줄 하나다. 읽은 바이트가 그대로면 `Clean`이고 저장된다.
      - `text::tests`에 새 글 둘의 사례를 더했다.
      - 기존 저장 시험 셋은 읽은 바이트를 넘기게 고쳤고 같은 것을 본다.
    - 변이 넷으로 확인했다. 되돌린 뒤 통과한다.
      - 비교를 건너뜀: 시험 셋이 실패한다.
      - 없어진 대상을 같다고 봄: 시험 둘이 실패한다.
      - 읽은 길이만큼만 읽음: 시험 둘이 실패한다(한 바이트 더 긴 파일).
      - `ChangedOnDisk`를 0으로 돌려줌: `fmt::tests`가 실패한다.
    - 읽기와 저장 사이에 파일을 바꾸는 일은 `hbs.exe`를 띄우는 시험이 이음매 없이 일으킬 수 없다. 그래서 그 경우는 단위 시험이 본다. 읽은 바이트 대신 정리한 바이트를 기준으로 넘기는 변이는 저장하는 모든 프로세스 시험이 잡는다.
  - **F5 고침.**
    - 명령이 없을 때의 답을 `Missing { option: "<command>" }`로, 글을 `hbs: 명령이 없다. 이 단계의 명령은 run과 fmt다`로 바꿨다(`src/command.rs`, `src/main.rs`).
    - 그 답을 고정한 1단계 시험 둘이 새 답을 본다: `tests/args`의 `the_first_argument_is_the_command`(철자)와 `tests/binary`의 8.1절 행(글과 3.1절의 사용법 줄).
    - `hbs_cli.md`에서 고친 줄
      - 머리: 사용자 글의 줄(`fmt`의 글은 8.1절과 19.8절), 상태 줄(3~11절과 19절), 계약 50 줄("글만 있고 코드는 1단계 그대로다"를 지움).
      - 2절: 코드 묶음의 `Command`(`Fmt`)와 `UsageError`(`NotHbt`), `fmt` 표면의 자리(19.1절), 표의 `Command`와 `UsageError` 행, 글을 짓는 곳의 줄(사용법 줄 둘, `fmt`의 글).
      - 2.1절의 1: `Command::Fmt`의 길.
      - 3.1절: 그 사용법 줄은 `fmt`가 아닌 사용법 오류의 것이다.
      - 3.2절: 제목 "이 단계가 받는 것", `run`과 `fmt`의 항목, 뒤 계약의 명령에서 `fmt`를 뺌.
      - 3.3절 첫 인자 표의 "없음" 행.
      - 8.1절: 머리(사용법 줄을 첫 인자로 고름), `Missing { option: "<command>" }` 행, `NotHbt` 행에서 그 예외 글을 지움.
      - 15절 표의 `fmt` 행을 지움. 19절 머리의 "이 절이 대신한다" 글을 지움.
  - **F2 고침.** `tests/fmt/files.rs`의 `--check` 경로 줄을 stdout의 바이트 전체로 본다(`path_lines`: 경로마다 `Path::display`의 글과 LF). `lines_of`와 `line_of`로 보던 다섯 곳이 모두 바뀌었다. 경로 줄을 CRLF로 쓰는 변이에서 시험 다섯이 실패했고, 되돌린 뒤 통과한다.
  - **F3 고침.** `src/fmt.rs`의 `if formatted == bytes { return FmtCode::Clean; }`를 지웠다. 바뀌는지는 패치가 있는지로 본다. 19.2절의 4와 19.7절의 읽기 15를 그에 맞췄다.
- `hbs_cli.md`의 19절
  - 19.2절의 2: 저장의 걸음 셋. 19.2절의 4: 패치가 있는 파일이 바뀌는 파일이다.
  - 19.3절: 코드 2에 디스크에서 바뀐 파일을 더했다.
  - 19.4절: 보장 8(디스크에서 바뀐 파일은 쓰지 않는다)을 더했다. 다른 항목의 번호는 그대로다(시험과 글이 "19.4절의 6"을 가리킨다).
  - 19.5절: "저장 전에 견주지 않는다" 줄을 "비교와 바꾸기 사이에 쓴 바이트도 남는다. 파일을 잠그지 않는다"로 바꿨다.
  - 19.6절: 수정 회차와 새 시험.
  - 19.7절: 읽기 13과 15를 고치고 16과 17을 더했다.
  - 19.8절: 디스크에서 바뀐 파일의 행과 걸음 `비교`.
- 계획과 달라진 곳과 이유
  1. **명령 없음의 철자도 바꿨다.** `fix.md`의 F5는 글을 고정한 시험으로 `tests/args`도 들었다. 그런데 그 시험이 고정하는 것은 글이 아니라 `Missing { option: "run" }`이다. 그 철자도 `run`만 명령이라고 말하므로 `<command>`로 바꿨다(19.7절의 17). `<test.hbt>`, `<file.hbt>`처럼 자리를 대는 글이다. 받지 않으면 철자를 `"run"`으로 되돌리고 글만 남긴다.
  2. **비교에서 없어진 대상은 바뀐 것이다(19.7절의 16).** 편집기 저장은 없어진 파일을 새로 쓴다(`hbs_workspace.md` 3.7절 4의 1). 그것은 사용자가 편집한 문서를 저장하는 것이다. `fmt`는 없어진 파일에서 지은 바이트를 쓰게 되므로 사용자가 지운 파일을 되살리게 된다. 그래서 쓰지 않는다.
  3. **비교의 걸음 순서는 편집기와 같다.** 비교, 임시 파일, 바꾸기의 차례다. 비교와 바꾸기 사이의 틈은 남는다(19.5절). 그 틈을 닫으려면 파일을 잠가야 하고, 편집기 저장에도 그것은 없다.
- 그 밖의 1단계 시험은 고치지 않았고 모두 통과한다. 시험 수는 단위 47(전 44), `main` 1, 통합 88(전 86)이다.
- 1만 줄 문서의 시간(수용 기준 2)은 다시 재지 않았다. 결정 21절이 앞 보고의 측정을 그대로 두었다. 이 회차는 `--check`의 길을 바꾸지 않았다. 비교는 쓰기의 길에만 있다.
- 주도 세션에 넘길 요청: 아래 "리드에게 요청"의 6~9.

### 행 1

- 커밋: `714e30edf9f3bc7163ba02c7ba8614c03eeae89e`. 가지 `pkg/S2-N5`에서 base `037a3bbe3294db6df70e6e63b5ca7188f8d389f9` 위에 커밋 하나다.
- 한 일:
  - `src/command.rs`
    - `FmtRequest { files, check }`, `Command::Fmt`, `UsageError::NotHbt { argument }`를 더했다.
    - `parse_args`는 첫 인자가 `fmt`면 새 함수 `fmt_args`로 넘긴다(결정 20절의 1, 2, 6).
    - `LATER_COMMANDS`에서 `fmt`를 뺐다. `run`을 읽는 줄은 그대로다.
  - `src/fmt.rs`(새)
    - `pub enum FmtCode { Clean = 0, WouldChange = 1, Errored = 2 }`와 `pub fn fmt(request, out, err) -> FmtCode`.
    - 파일마다 이 차례로 한다: `read_input`, `TextDocument::parse`, `hbs_script::parse`, `hbs_script::format`, `TextBuffer::apply`로 패치 적용, 바이트 비교.
    - 그다음 `--check`면 경로 줄을 쓰고, 아니면 저장한다.
    - 파일마다 따로 하고 코드는 가장 큰 것이다(결정 20절의 3, 5, 7).
  - `src/save.rs`(새): ER-7의 저장.
    - 대상 옆에 `.hbs-save-<프로세스>-<n>.tmp`를 `create_new`로 만들어 쓰고 `sync_all`한 뒤 `fs::rename`으로 대상을 바꾼다.
    - 실패하면 만든 임시 파일을 지운다. 지우지 못하면 `Leftover`로 알린다.
    - 걸음은 `WriteTemporary`와 `Replace`다.
  - `src/text.rs`
    - 19.8절의 글 셋(`fmt_refused`, `save_failed`, `leftover`)과 그 단위 시험을 더했다.
    - 읽기 실패, UTF-8이 아닌 파일, 출력 실패는 이미 있던 `input`, `not_utf8`, `output`을 다시 쓴다.
  - `src/main.rs`
    - `Command::Fmt`는 설치 없이 `fmt`를 부르고 그 코드로 끝난다.
    - `NotHbt`의 메시지를 더했다.
    - 사용법 줄은 첫 인자가 `fmt`면 `사용법: hbs fmt <file.hbt>... [--check]`이고, 그 밖은 3.1절의 줄이다.
  - `src/lib.rs`: 모듈 `fmt`와 `save`를 더하고 `FmtRequest`, `FmtCode`, `fmt`를 내보낸다.
  - 시험
    - `tests/args/mod.rs`의 첫 인자 표를 새 답으로 바꿨다. 1단계에서 `fmt`의 박힌 답을 보던 곳이다.
    - 새 모듈 `tests/fmt/`(`mod.rs`, `args.rs`, `calls.rs`, `files.rs`)를 더했다.
    - `src/save.rs`에 단위 시험 셋을 두었다.
  - `docs/interfaces/hbs_cli.md`
    - 19절을 다시 썼다.
      - 19.1: 인자 표, 사용법 줄, 표면
      - 19.2: 동작
      - 19.3: 코드
      - 19.4: 보장
      - 19.5: 가정하면 안 되는 것
      - 19.6: 닫은 것
      - 19.7: 정한 일곱과 S2-N5의 읽기 8~15
      - 19.8(새 절): 메시지
    - 8.1절에 `NotHbt`의 행 하나를 더했다.
    - 3.3절 첫 인자 표의 `fmt` 행을 고쳤다(아래 "계약과 다른 점" 2).
- 계획과 달라진 곳과 이유: 아래 "계약과 다른 점, 남은 것"의 1~4.
- 주도 세션에 넘길 요청: 아래 "리드에게 요청"의 1~5.

## 수용 기준별 근거

1. 19절의 꼴, 동작, 종료 코드, 보장마다 시험이 있다.
   - **바뀔 파일과 그대로인 파일**
     - `fmt::files::every_format_case_is_left_in_its_formatted_bytes_and_is_then_standard`
       - `FMT_CASES` 다섯을 한글과 공백이 든 폴더와 파일 이름으로 쓴다.
       - 정리 뒤의 바이트가 `*.fmt.hbt`와 같다. `refused`는 2이고 바이트가 그대로다.
       - 다시 `--check`하면 0이고, 남은 임시 파일이 없다.
     - `fmt::files::a_file_already_in_the_standard_form_is_not_written`
       - 표준 표기인 파일을 공유 읽기만 허락해 잡아 둔다. 이러면 바꾸기가 실패한다.
       - 그래도 코드가 0이고 stderr가 비었으므로, 쓰려고 하지 않았다는 뜻이다.
   - **BOM과 CRLF**: `fmt::files::a_byte_order_mark_and_crlf_line_ends_stay`
     - BOM과 CRLF로 쓴 `spacing`은 BOM과 CRLF로 쓴 `spacing.fmt.hbt`가 된다.
     - 표준 표기인 `full_bom_crlf.hbt`는 `--check`와 쓰기 모두 0이고 바이트가 그대로다.
   - **`--check`의 stdout과 코드**: `fmt::files::check_writes_nothing_and_names_each_file_that_would_change`
     - 바뀔 파일은 경로 한 줄과 1이다.
     - 표준 표기인 파일은 빈 출력과 0이다.
     - `refused`는 2이다.
     - 모든 파일의 바이트가 그대로다.
   - **파일 여럿의 코드**: `fmt::files::the_code_of_several_files_is_the_largest_and_every_file_is_done`
     - 0과 1은 1이다.
     - 1과 2는 2이고 경로 줄은 남는다.
     - 바뀌는 파일, 없는 파일, 거절된 파일, 바뀌는 파일의 차례면 2다. 메시지는 파일 차례로 나오고, 실패 뒤의 파일도 저장된다.
     - 모두 표준 표기면 0이다.
   - **같은 파일 둘**
     - `fmt::files::a_file_given_twice_is_done_twice_in_order`: `--check`는 두 줄과 1이다. 쓰기는 0이고 바이트는 한 번 정리된 것이다.
     - `fmt::args::the_files_and_check_are_read_in_any_order_and_a_file_twice_stays_twice`
   - **저장 실패**
     - `fmt::files::a_failed_save_keeps_the_old_bytes_and_names_the_file_and_the_step`
       - 잡아 둔 파일은 2이고 `hbs: <경로>: 저장하지 못했다(바꾸기): …`를 쓴다.
       - 옛 바이트가 남고, 임시 파일은 남지 않는다. 다음 파일은 저장된다.
     - `fmt::calls::a_save_whose_temporary_name_is_taken_fails_its_first_step_and_the_next_file_is_saved`: 임시 이름이 이미 있으면 걸음 `임시 파일 쓰기`로 실패하고, 남의 파일을 건드리지 않는다.
     - `save::tests`의 셋.
   - **`.hbt`가 아닌 파일**: `fmt::args::every_rule_after_fmt_has_its_answer`
     - 본 이름: `a.txt`, `a.HBT`, `a.hbt.txt`, `a.hbt `, `.hbt`, `tests\.hbt`, `hbt`, `a`, `board_a.dut.toml`, `fmt`.
     - 실행 파일이 쓰는 줄은 아래 항목의 시험이 본다.
   - **인자 규칙의 거절과 사용법 줄**
     - `fmt::args::every_rule_after_fmt_has_its_answer`
     - `fmt::args::an_argument_after_fmt_that_is_not_unicode_is_refused_at_its_place`
     - `fmt::args::every_usage_error_of_fmt_is_its_message_and_the_fmt_usage_line_with_code_2`
       - 본 경우: 파일 없음 둘, `--check` 둘, `-h`, `.txt`, 유니코드가 아닌 인자.
       - 경우마다 8.1절의 메시지, 19.1절의 사용법 줄, 종료 2, 빈 stdout이다. 파일은 읽히지도 쓰이지도 않았다.
   - **그 밖의 19절**
     - UTF-8이 아닌 파일: `fmt::files::a_file_that_is_not_utf8_is_left_and_named_at_its_first_bad_byte`
     - 출력 실패: `fmt::calls::an_output_that_fails_is_said_once_and_the_code_stays`
     - 보장 6: `fmt::calls::a_run_does_not_format_its_test_file`
     - 표면과 코드의 수: `fmt::fmt_keeps_its_signature_and_its_codes`
     - 19.8절의 글: `text::tests::the_messages_of_fmt_have_the_words_of_19_8`
   - **변이 확인**: 시험이 변이를 잡는지 하나 확인했다.
     - "패치가 없거나 바이트가 같은 파일도 쓴다"로 바꾸면 `files`의 시험 다섯이 실패했다. 표준 표기인 파일을 잡아 둔 시험은 코드 2로 실패했다.
     - 되돌린 뒤에는 통과한다.
2. 1만 줄 문서: `fmt::files::a_document_of_ten_thousand_lines_is_checked_within_the_bound`
   - 문서
     - S3의 12~31줄(테스트 하나)을 번호 붙인 제목으로 500번 쓰고 들여쓰기를 두 배로 했다.
     - 10 000줄이고 약 416 KB다.
   - 결과: 들여 쓴 줄마다 바뀌므로 `--check`는 1이고 경로 한 줄을 쓴다. 바이트는 그대로다.
   - 한도: 감독기의 사례 120 s와 `run_bounded`의 60 s다. 시험은 시간을 `println!`으로 찍기만 하고 단언하지 않는다.
   - 잰 시간: 141, 140, 139, 147, 140 ms(다섯 번).
     - dev 프로필(최적화 없음)이다.
     - `run_bounded`가 `hbs.exe`를 띄워 끝을 거둘 때까지의 시간이다.
   - 읽은 방법
     - 감독기는 통과한 사례 폴더를 작업자 출력과 함께 지운다.
     - 그래서 같은 시험 실행 파일을 작업자 표식(`--skip "hbs-testkit worker <이름>"`)과 장벽 바이트 1로 직접 띄웠다. 작업 폴더는 `target\` 아래의 새 폴더였고, 거기서 그 줄을 읽었다.
     - 그때도 `hbs.exe`는 `run_bounded`의 Job과 한도 아래에서 돌았다. 쓴 폴더는 지웠다.
     - gate에서는 같은 시험이 감독기 아래에서 돈다.
3. 1단계 시험
   - 1단계에서 `fmt`의 박힌 답을 보던 시험은 `tests/args/mod.rs`의 `the_first_argument_is_the_command` 하나였다. 거기서 `["fmt", "x"]`가 `NotSupportedYet`이었다(`S2-C\step0.md` 1절).
   - 그 자리는 이제 셋을 본다.
     - `["fmt", "x.hbt"]`는 `Command::Fmt`
     - `["fmt", "x"]`는 `NotHbt`
     - `Fmt`는 `Unknown`
   - 그 밖의 1단계 시험은 고치지 않았고 모두 통과한다.
   - 시험 수는 단위 44, `main` 1, 통합 86이다. 통합 가운데 새 것은 17이다.
4. 핵심 gate: PASS(아래 "gate 출력").

## 설계 결정과 이유

1. **`FmtCode`를 따로 둔다.**
   - `hbs_record::ExitCode`의 0, 1, 2는 시험 결과의 뜻이다. 예를 들어 `Failed`는 "시험이 실패"다. 정리의 코드에 쓰면 이름이 거짓이 된다.
   - 갈래의 차례가 무게의 차례라서 `max`로 파일 여럿의 코드를 짓는다.
2. **`fmt`는 `Result`가 아니라 코드를 돌려준다.**
   - 실패가 파일마다 따로이고 다음 파일로 넘어가므로, 멈추게 하는 오류 값이 없다.
   - 메시지는 모두 `fmt`가 `err`에 쓴다. `run`과 같은 분담이다(18절 3).
3. **사용법 줄은 실행 파일이 첫 인자로 고른다.**
   - `UsageError`의 기존 갈래에 명령을 실으면 1단계 시험(`tests/args`, `tests/binary`)이 깨진다.
   - 글을 짓는 것은 2절대로 `main.rs`의 몫이다.
4. **`.hbt` 규칙은 `profile_name_of`가 `.dut.toml`에 두는 규칙과 같다.**
   - 마지막 경로 성분을 본다. 접미사는 대소문자까지 정확해야 하고, 그 앞의 이름이 비어 있으면 안 된다.
   - 경로는 바꾸지 않는다(3.3절).
5. **거절된 파일에는 거절 줄 하나를 더 쓴다.**
   - 글: `hbs: <경로>: 정리하지 않았다(오류 진단 <n>개, 위에 적었다)`.
   - 진단 줄만으로는 그 파일이 정리되지 않았다는 사실이 글로 남지 않는다.
   - 적재의 `Decode`와 같은 꼴이다. 19.7절에 읽기 11로 적었다.
6. **저장은 `hbs_cli` 안의 새 모듈이다.**
   - 1단계의 안전한 쓰기는 `hbs_workspace`(모델 계층, gpui)의 `pub(crate)`라서 실행 파일 계층이 쓸 수 없다. `hbs_files`에는 저장이 없다.
   - 걸음과 이름 꼴은 `hbs_workspace.md` 3.7절의 걸음 2, 3과 같게 했다.
   - 비교 걸음은 없다. 이것을 19.5절에 적었다.
   - 중복 구현은 리드에게 요청 4로 넘긴다.
7. **패치는 `TextBuffer::apply`로 적용한다.**
   - 범위와 겹침의 검사를 다시 짓지 않기 위해서다.
   - `apply`가 거절하면 `hbs_script`의 불변식이 깨진 것이므로 `unreachable!`이다. ER-5에 따른 것이고 `diagnostic.rs`의 `place`와 같은 처리다.
8. **바뀌는지는 적용한 바이트와 읽은 바이트를 견주어 본다.** 지시의 "바이트 그대로 둘 파일은 쓰지 않는다"를 패치가 있는지가 아니라 바이트로 지킨다.
9. **읽기는 `read_input`이다.**
   - 다이제스트는 쓰지 않지만, 읽는 길과 오류 글(8.2절)을 하나로 둔다.
   - 1만 줄 문서에서 다이제스트의 비용은 위에 잰 시간 안에 들어 있다.
10. **임시 파일의 번호는 `fmt` 호출마다 1부터다.**
    - 이름이 겹칠 수 있는 것은 같은 폴더에서 같은 호출이 시작한 저장끼리뿐이다.
    - 실패한 저장도 번호 하나를 쓴다.
11. **`--check`의 출력이 실패하면 한 번 말하고 코드는 그대로 둔다.**
    - 6.2절의 결과 줄과 같다.
    - 같은 실패를 줄마다 되풀이하지 않는다.
12. **시험의 자리**
    - `src/`의 시험은 fixture를 들일 수 없다. gate `layers`가 `hbs_script::fixtures`를 막는다. 첫 gate가 이것 때문에 `layers`에서 실패했다.
    - 그래서 이 프로세스에서 `fmt`를 부르는 시험 셋을 `tests/fmt/calls.rs`로 옮겼다.
      - 임시 이름이 이미 있는 시험: 이름에 저장하는 프로세스의 번호가 들어가므로 이 프로세스에서 불러야 한다.
      - 출력 실패 시험.
      - `run`을 곁에 둔 시험.
    - `surface/mod.rs`는 S2-C2와 겹치지 않도록 고치지 않았다. `fmt`의 시그니처는 `tests/fmt/mod.rs`에서 본다.

## gate 출력

### 수정 회차 (`cc8363d`)

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S2-N5\scope.txt base=037a3bbe3294db6df70e6e63b5ca7188f8d389f9; 14 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 14 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 255 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 316 include_str!/include_bytes! call(s) in 14 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 985 files outside legacy/ (985 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 38 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli]; crate entries [hbs_testkit]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 430 file(s) from 22 dep-info file(s); none under legacy/, every .rs file scanned; 184 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate 앞에 `.\tools\cargo.ps1 fmt --all`을 돌렸다. gate는 커밋 앞의 작업 트리에서 돌았고("committed since base, index, working tree, untracked"), 커밋은 그 트리 그대로다. 그 뒤에 고친 것은 없다.
- 바뀐 경로 14개는 base부터의 것이다: 행 1의 13개와 이 회차의 `tests/binary/mod.rs`.

### 행 1 (`714e30e`)

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S2-N5\scope.txt base=037a3bbe3294db6df70e6e63b5ca7188f8d389f9; 13 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 13 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 255 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 316 include_str!/include_bytes! call(s) in 14 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 985 files outside legacy/ (985 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 38 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli]; crate entries [hbs_testkit]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 430 file(s) from 22 dep-info file(s); none under legacy/, every .rs file scanned; 184 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋하기 전의 작업 트리에서 돌았다("committed since base, index, working tree, untracked"). 커밋은 그 트리 그대로이고, 그 뒤에 고친 것은 없다.

## 계약과 다른 점, 남은 것

1. **저장 실패 메시지의 자리**
   - 결정 20절의 4는 그 메시지를 "a row of 8", 곧 8절의 행으로 두라고 한다. 지시는 문서에서 19절과 8.1절의 새 행만 고치게 한다.
   - 그래서 저장 실패, 거절, 남은 임시 파일의 글을 8절이 아니라 새 19.8절에 두었고, 8절의 규칙을 따랐다.
   - 8.1절의 머리는 "메시지 뒤에 3.1절의 사용법 줄"이라고 한다. 그래서 8.1절의 새 행(`NotHbt`)에 `fmt`의 사용법 오류는 19.1절의 사용법 줄을 쓴다고 적었다.
2. **3.3절 첫 인자 표의 `fmt` 행을 고쳤다.**
   - 계약의 19.6절은 "3.3절 표의 `fmt` 행과 그 행을 고정한 1단계 시험(`tests/args`)은 S2-N5가 자기 범위에서 바꾼다"고 적었다. 지시는 "19.6을 닫음"을 요구한다.
   - 그러나 지시의 "19절과 8.1절의 새 행만"을 글자대로 읽으면 이 행은 범위 밖이다.
   - 받아들이지 않으면 되돌린다.
3. **고치지 않아서 지금의 코드와 맞지 않는 줄** (수정 회차가 모두 고쳤다: 위 "수정"의 F5)
   - 모두 지시의 문서 범위 밖이라 고치지 않았다. 대신 19절 머리에 "`fmt`에 관한 것은 이 절이 대신한다"고 적었다.
   - 머리의 10줄: "계약 50: … 글만 있고 코드는 1단계 그대로다: `fmt`는 구현 꾸러미 S2-N5까지 3.3절의 박아 둔 답을 준다."
   - 2절
     - 표면의 코드 묶음(`Command`, `UsageError`)
     - 표의 `Command` 행: "1단계는 `run`뿐이다"
     - 82줄: "실행 파일이 쓰는 글(8.1절의 글과 사용법 줄 …)"
   - 3.2절: "설계 7장의 다른 명령(`check`, `plan`, `fmt`, …)은 뒤 계약의 것이다"
   - 15절 표의 `fmt` 행
   - 8.1절의 `Missing { option: "run" }` 글과 3.3절의 첫 행
     - 글은 `hbs: 명령이 없다. 이 단계의 명령은 run 하나다`이다. `fmt`가 생겨서 사실이 아니게 되었다.
     - 다만 1단계 시험(`tests/binary`)이 그 글을 고정하고, 수용 기준 3이 그 시험을 그대로 두게 한다. 그래서 고치지 않았다.
4. **동작 시험이 없는 갈래**
   - 둘이다.
     - 임시 파일을 만든 뒤 쓰기(`write_all`, `sync_all`)가 실패하는 저장.
     - 실패한 저장의 임시 파일을 지우지 못한 경우(`leftover`).
   - 시험이 이음매 없이 그것을 일으킬 길이 없다. `hbs_workspace.md`도 같은 갈래를 같은 이유로 적었다.
   - 그 글은 `text::tests`가 본다.
5. 남은 것: 없음. `NotInThisStage`는 이 꾸러미의 코드에 없다.

## 의존성과 lock 변경

- 없음. `Cargo.toml`과 `Cargo.lock`은 그대로다.
- 통합 시험의 `hbs_script::fixtures`에는 기존 dev 의존 `hbs_record`의 `fixtures` 기능을 거쳐 닿는다. `tests/load`가 이미 그렇게 쓴다.

## 리드에게 요청

1~5는 행 1의 요청이다. 결정 21절이 1(그대로), 2(받음), 3(이 회차가 고침), 4(미룸)에 답했다. 6~9는 수정 회차의 것이다.

1. "계약과 다른 점" 1: 19.8절의 행을 8절(예: 8.6절)로 옮길지, 그대로 둘지 정해 달라.
2. "계약과 다른 점" 2: 3.3절 `fmt` 행의 변경을 받을지 정해 달라.
3. "계약과 다른 점" 3의 줄들을 어느 꾸러미가 고칠지 정해 달라(문서 패스나 S2-N16a).
   - 대상: 머리 10줄, 2절, 3.2절, 15절, `Missing { option: "run" }`의 글.
   - `Missing { option: "run" }`의 글은 1단계 시험이 고정한다. 고치는 꾸러미가 그 시험도 함께 바꿔야 한다.
4. 저장의 두 구현을 하나로 할지 정해 달라.
   - 두 구현: `hbs_cli/src/save.rs`와 `hbs_workspace/src/disk.rs`의 `write_replacing`.
   - 둘 다 닿을 수 있는 IO 크레이트(`hbs_files`)로 옮기려면 계층 크레이트의 의존과 표면이 바뀐다(AGENTS 10, 중복 구현).
5. S2-C2와의 병합
   - 이 꾸러미가 S2-C2의 파일 가운데 건드린 것은 둘뿐이다.
     - `tests/hbs_cli.rs`: 모듈 목록과 머리 주석.
     - `src/text.rs`: 끝에 더한 함수 셋과 시험 하나.
   - `tests/fmt/calls.rs`가 `crate::load::Case`와 `support::request`를 쓴다. S2-C2가 그 둘을 바꾸면 이 시험도 따라 바뀌어야 한다.
6. 명령 없음의 철자 `Missing { option: "<command>" }`(위 "수정"의 "계획과 달라진 곳" 1)를 받을지 정해 달라. 받지 않으면 `"run"`으로 되돌리고 글만 남긴다.
7. 비교에서 없어진 대상을 "디스크에서 바뀜"으로 보는 읽기(19.7절의 16)를 받을지 정해 달라. 편집기 저장과 다른 점이다.
8. 명령 없음의 글 `이 단계의 명령은 run과 fmt다`는 `check`, `plan`을 더하는 꾸러미(S2-N16a, S2-N16b)가 다시 맞춰야 한다. 대상은 `src/main.rs`의 글, `tests/binary`의 8.1절 행, `hbs_cli.md` 8.1절과 19.7절의 17이다. 그 꾸러미의 지시에 넣어 달라.
9. 저장 구현을 하나로 하는 뒤의 꾸러미(결정 21절에서 미룸)에 넘길 것
   - 두 구현에 이제 모두 비교 걸음이 있다.
   - 다른 점은 둘이다.
     - 기준: `hbs_cli`는 읽은 바이트이고, 편집기는 마지막으로 읽었거나 쓴 바이트나 본 판이다.
     - 없어진 대상: `hbs_cli`는 쓰지 않고, 편집기는 새로 쓴다.
   - `hbs_cli`는 바뀐 파일의 판을 짓지 않는다. 물음이 없어서 그 판을 쓸 곳이 없다.
   - S2-C2와의 병합: 이 회차가 S2-C2의 파일 가운데 바꾼 것은 `src/text.rs`뿐이다: 함수 하나(`changed_on_disk`), `save_failed`의 갈래 하나, `fmt` 글 시험의 사례 둘. `tests/hbs_cli.rs`와 `tests/support`는 바꾸지 않았다.

ROW 수정 cc8363d990077f452e6a31f8bd43fa158a1cd97d gate=PASS