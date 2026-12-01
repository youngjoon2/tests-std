# BB3-FIX-FN 보고
- rev: 21 | package: BB3-FIX-FN | status: done
- branch: pkg/BB3-FIX-FN | commit: 25b22d63332127c667d7c73d36b4753bda570642 | gate: PASS

> 주도 세션이 옮김: 에이전트의 마지막 메시지 본문이다. 에이전트는 `target\bb3fix\report.md`를 쓰지 못했다고 적었다. 하네스가 부속 에이전트의 보고 파일 쓰기를 막았다.

## 변경 요약

1. **FN-F1 (고침).** `.hbt` → CSV 변환이 대응표보다 먼저 줄이 풀리는지 본다.
   - **방법.** 새 `scenario_csv::values::declared`가 `member_row`에서 `reverse_map` 앞에 역할 타입의 동작·읽기와 인자 이름을 본다.
   - **결과.**
     - 선언 없는 동작은 `Unresolved`, 세부 `역할.동작`이다.
     - 선언 없는 인자는 `Unresolved`, 세부 `역할.동작 · 인자`다. 대응의 유무와 상관없다.
     - `Unmapped`는 선언된 줄에만 남는다.
   - **시험.** `crates/hbs_plan/tests/scenario_csv`의 `an_undeclared_member_or_argument_is_unresolved_whatever_the_map`. 이 시험이 가르는 경우:
     - 선언 없는 동작(대응 있음과 없음), 선언 없는 인자
     - 선언은 있으나 대응 없는 동작, 읽기의 선언 없는 인자
   - **같은 시험이 보는 FN-F16의 `hbs_plan` 몫.** 세부 `input.edge · expected`와 `wait`, 대응 있는 줄의 손 CSV 바이트다.
2. **FN-F2 (고침).** 엔진 모드가 닫을 때 마지막 답의 영수증 실패를 버리지 않는다.
   - **동작.** stderr에 한 줄을 쓰고 `output_failed`로 센다(2, 4가 먼저). 이미 출력 고장으로 잃은 세션은 다시 말하지 않는다.
   - **글.** `finish_output`의 글은 `Transport message: <operation> · <detail> · <excerpt>`다.
   - **길 확인.**
     - 고치기 전에 실제 `hbs.exe engine`을 돌렸다. stdout 읽는 쪽을 닫고(새 `hbs_testkit::run_closed_stdout`) 손 악수 한 줄과 입력 끝을 주었다.
     - 세 언어 모두 0과 빈 stderr였다. 입력 끝이 먼저 사건 흐름을 닫으면 쓰기 고장 사건은 버려지고 영수증에만 남는다.
   - **시험.** `crates/hbs_cli/tests/bb3_fn`의 `the_last_answer_the_engine_cannot_write_ends_it_with_2`. 2, 원인 한 번, 발췌가 손 악수의 답인지를 본다.
3. **J96의 2 (고침).** 실행 폴더 전에 거부된 시작 뒤의 입력 끝이 0이다.
   - **고치기 전.** 같은 꼴의 시험이 세 언어 모두 2였다.
   - **방법.** `Ending`에 `awaiting`, `started`, `rejected`를 두었다. 답하지 않은 시작 동안의 상실은 그 답이 정한다.
     - 폴더가 생기면 끊긴 실행이다.
     - 폴더 전 거부면 쥔 것 없음이다.
     - 답이 오지 않으면 쥔 것으로 친다(안전 쪽).
   - **시험.**
     - `tests/bb3_fn`의 `a_start_refused_before_its_folder_holds_nothing_at_the_end_of_the_input`(실제 엔진)
     - `engine_control::ending_tests::a_loss_while_a_start_is_unanswered_waits_for_its_answer`
4. **FN-F13 (고침).**
   - **방법.** 끝나는 제어 사건을 갈래 하나로 모았고, 줄은 `loss_line`이 짓는다. `Ended(EndReason::Fault)`도 `Fault`와 같은 줄을 쓴다.
   - **시험.** 단위 시험 `ending_tests::the_end_of_the_input_by_a_fault_is_said_and_its_close_is_not`. 프로세스 시험으로는 그 사건이 홀로 닿게 만들 수 없다.
5. **FN-F6 (고침).**
   - **동작.** `hbs help extra`는 `hbs: unknown argument: extra`, run 사용법 줄, 2다.
   - **시험.** `help_with_an_argument_names_that_argument`
6. **FN-F7 (고침).**
   - **방법.** `export_record`가 기록과 입력 사본을 준 철자에서 지은 경로로 읽는다. 폴더가 `.`나 `..`이면 `parent_as_given`을 쓴다.
   - **시험.** `an_export_that_cannot_read_names_its_paths_as_given`
7. **FN-F8 (고침).**
   - **동작.** `pack list <폴더>`가 폴더가 아닌 경로를 거부한다: `쓸 수 없음(폴더 없음)` / `Unavailable (No such folder)`, 2.
   - **시험.** `tests/pack_commands::list_of_a_folder_that_is_not_there_is_refused_and_lists_nothing`
8. **FN-F9 (고침).**
   - **동작.** `Error::said`가 UTF-8이 아닌 발췌를 ` · ` 뒤에 쓴다. `hbs_rpc.md`를 맞췄다.
   - **시험.** `said::tests::the_values_of_the_transport_are_said_in_words`, `tests/bb3_fn::a_control_line_that_is_not_utf8_is_said_in_hex_after_its_separator`
9. **FN-F10 (고침, 종료 코드는 1).**
   - **동작.** 인자 오류는 stderr 두 줄이다: `Error: <사람 글>`과 `Usage: hbs_control_mcp --ticket <absolute path>`.
   - **종료 코드가 1인 까닭.** `layers.json`의 `control-mcp` 규칙이 `std::process`(`ExitCode` 포함)를 막는다. 그래서 `main`이 `Stopped`를 돌려주고 표준 라이브러리가 1로 끝낸다.
   - **계약.** 계약 59 6.1절에 글과 코드를 적었다.
   - **시험.** `crates/hbs_control_mcp/tests/server::the_server_refuses_other_arguments_in_words`
10. **FN-F15 (고침).**
    - **동작.** 낱말 없는 차원을 단위로 이름 짓는다: `the dimension of uV, mV, V, kV` / `…의 차원`. 단위도 없으면 `낱말도 단위도 없는 차원`이다.
    - **시험.** `words::tests::a_dimension_without_a_word_is_named_by_its_units`
11. **`unencodable` 중복 (고침).** `hbs_link::command::Fault::unencodable` 하나만 남겼다.
12. **FN-F16 그 밖 (고침).**
    - `stage_options`의 설명서 읽기 시험을 `an_image_override_replaces_only_a_declared_image_and_is_checked_where_the_plan_loads_it`로 바꿨다.
    - `each_fault_keeps_the_detail_of_base_and_says_it_in_words`의 기대 글을 손으로 적었다.
    - `Lease`를 `crates/hbs_cli/tests/support/lease.rs` 하나로 모았다. 지운 사본은 일곱이다. 500 ms 간격과 3 s 기한은 그대로다.
13. **J96의 1 (문서와 시험).**
    - `hbs_cli.md` 22.5 표에 두 줄을 더했다: 쥔 것 없이 잘린 마지막 줄(0), 쥔 것 없는 읽기 고장 끝.
    - 시험: `a_last_line_cut_by_the_end_of_the_input_is_said_and_ends_with_0`
14. **J96의 3, 4.** 「문서에 고칠 것」에 적었다.

고친 계약 문서: `hbs_cli.md`, `hbs_rpc.md`, `hbs_plan.md`, `scenario-csv.md`, `hbs_link.md`, `hbs_control_mcp.md` 6.1절, `hbs_testkit.md`.

## 수용 기준별 근거
| 기준 | 근거 |
|---|---|
| 1. 항목마다 고침과 시험 | 1~12. 고치기 전에 돌려 실패를 본 것: F2(0), J96-2(2), F6, F7, F9. 검토가 관찰한 실패: F1, F8, F10. 고치기 전에 대상 함수가 없던 것: F13, F15. 13·14는 문서 |
| 2. 엔진 종료 코드 표의 줄이 바뀌지 않음 | 갈래별 코드는 그대로다(출력 실패 2, 쥔 것 없는 입력 끝 0, 4가 먼저). 버려지던 쓰기 실패는 「출력 실패 2」 줄에, 폴더 전 거부는 「쥔 것 없음 0」 줄에 든다 |
| 3. 핵심 gate PASS | 아래 |

## 설계 결정과 이유
- **F2.** 새 상실 이유를 만들지 않고 `OutputFailed`로 센다.
- **J96-2.** 상실 순간에는 폴더가 생길지 몰라 답이 올 때 정한다. 바뀌는 것은 `eof`뿐이다.
- **F13.** 사건 꼴에 따라 줄이 갈리지 않게 갈래 하나로 모았다.
- **F7.** 오류 글의 경로를 나중에 바꿔 쓰지 않고, 처음부터 준 철자의 경로로 읽는다.
- **F8.** `ux.md`의 기존 짝 `폴더 없음` / `No such folder`를 쓴다.
- **F10.** 정책은 고치지 않고 1을 계약에 적었다.
- **`unencodable`.** `Fault`가 `hbs_link`의 타입이라 그쪽에 두었다.

## gate 출력
```
[gate] Selection: owners of changed files [hbs_cli, hbs_control_mcp, hbs_link, hbs_plan, hbs_rpc, hbs_testkit]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1894 file(s) from 39 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 601 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **`hbs_assist` 시험 한 줄(범위 밖).** `crates/hbs_assist/src/display.rs` 539·540행이 옛 발췌 꼴 `… EXAMPLE.exe ff 01`을 기대한다. 전체 gate에서 실패한다.
- **`Lease` 사본 하나(범위 밖).** `crates/hbs_engine_client/tests/real/mod.rs`에 남았다.
- **쓰기 실패 발췌의 LF.** 출력 실패의 stderr 줄은 `)` 앞에서 줄이 바뀐다. 앞의 `Event::Fault(Write)` 길도 같다. 22.5 표에 적었다.
- **고치기 전 실패의 조건.** F2와 J96-2의 프로세스 시험은 고치기 전에는 흔한 차례(입력 끝이 먼저)에서 실패한다. 고친 뒤에는 차례와 상관없이 통과한다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- **`docs/manual/README.md`**
  - **「hbs engine」(4941행 근처).**
    - 쥔 것 없이 잘린 마지막 줄은 0이고, stderr에 `hbs: Engine control: Unavailable (Transport message: stdin · EOF before LF · {잘린 줄})`를 쓴다.
    - 폴더 전 거부 뒤의 입력 끝은 0이다.
    - 마지막 답을 쓰지 못함은 2다.
    - 심장박동은 실행(걸린 시작 포함)이나 열린 벤치 연결이 있을 때만 잰다.
    - 16진 예는 `… · ff fe 41`이다.
  - **「종료 코드」 표(4779행).** run의 4에 `--out` 폴더를 만들지 못한 끝을 적고, engine의 0에 위의 두 끝을 더한다.
  - **「프로젝트 팩」(3462행)과 「hbs run」.** run도 판이 맞지 않는 고정 팩을 쓰지 않는다. 문제 줄을 쓰고 계획대로 돈다. 그 팩의 명령을 쓰는 테스트는 정적 검사가 거부한다.
  - **「사용법 오류」(4627행).** `hbs help extra`의 글을 적는다.
  - **「hbs export」 실패 글(4901행).** 입력 사본 경로는 `{폴더의 부모}\inputs\{hex}`이고 준 철자 그대로다.
  - **`pack list`와 종료 코드 표.** 없는 폴더나 파일은 2다.
  - **CSV 절(1307·1370·5603·5812행).** 선언 없는 동작·인자는 `풀리지 않음`이다.
  - **AI 조작 준비(3926행 근처).** `hbs_control_mcp.exe`의 틀린 인자는 `Error: {까닭}`, 사용법 줄, 1이다.
- **`docs/spec/functional-spec.md`.** 위 사실을 각 기능 행에 적는다.
- **`docs/architecture/code-map/`**
  - `io.md`: `said.rs`, `hbs_link`의 `Fault::unencodable`과 `words.rs::by_units`, `hbs_control_mcp`의 `main.rs::Stopped`, `hbs_testkit`의 `bounded.rs::run_closed_stdout`
  - `pure.md`: `scenario_csv/values.rs::declared`
  - cli 지도: `engine_control.rs`의 `loss_line`, `lose`, `transport_words`, `Ending`의 세 함수, `export.rs::parent_as_given`, `packs/trust.rs::given_folder`, `tests/bb3_fn`, `tests/support/lease.rs`
- **`docs/process/handover.md`**
  - 닫힘: FN-F1, F2, F6~F10, F13, F15, F16, J96의 1·2·5
  - 열림: `hbs_engine_client`의 `Lease` 사본, 쓰기 실패 발췌의 LF

## 리드에게 요청
1. `crates/hbs_assist/src/display.rs` 539·540행의 기대 글을 `… EXAMPLE.exe · ff 01`로 바꿔 달라. 병합 전에 하지 않으면 전체 gate가 실패한다.
2. `hbs_engine_client/tests/real/mod.rs`의 `Lease` 사본을 어떻게 할지 정해 달라.
3. J95의 별도 검토 대상: `engine_control.rs`(닫는 갈래, `Ending`, `lose`, `loss_line`)와 `hbs_rpc/src/said.rs`.
4. 계약 59 6.1절의 종료 코드: 2로 하려면 `control-mcp` 정책이나 설계의 결정이 먼저다. 지금은 1이다.

REPORT BB3-FIX-FN 25b22d63332127c667d7c73d36b4753bda570642 gate=PASS
