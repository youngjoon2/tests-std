# FX-PROF 보고
- rev: 16 | package: FX-PROF | status: blocked
- branch: pkg/FX-PROF | commit: 89a36da4ea14a75f925e23642ea19a7474dd1151 | gate: FAIL

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다. 막힌 보고이고, 범위를 넓힌 뒤 같은 에이전트가 이어 간다.)

판단 D-28과 `check --bench`의 구현, 계약 문서, 시험은 끝났다. 그런데 범위 밖 시험 일곱이 지금의 답을 박아 두어 gate의 tests 단계에서 실패한다. 시험은 `tests/args`, `tests/binary`, `tests/fx_cli`, `tests/stage_options`에 있다. 그 밖의 398개는 통과하고, 새 시험도 모두 통과한다. 고칠 행과 새 답은 "리드에게 요청" 1에 있다.

## 변경 요약

**GEN-R-8, GEN-V-14 (판단 D-28): 고쳤다. gate는 범위 밖 시험으로 FAIL이다.**

- **받는 것.** `hbs run … --simulated`와 `hbs check`가 `--dut`를 여러 번 받는다. 받은 차례로 들고, 같은 파일을 두 번 주면 두 번 든다.
- **명령의 갈래.**
  - `--dut`가 하나면 지금 그대로 `Command::Run`, `Command::Check`다.
  - 둘 이상이면 새 갈래 `Command::RunProfiles`, `Command::CheckProfiles`다. 둘 다 `EachProfile<R> { request, duts }`를 지닌다.
- **돌리는 법.** 프로필마다 따로 실행(검사)한다.
  - 실행은 `run_console` 그대로다.
  - 기록 폴더는 `<out>\<이름>\<started_utc>-<run>`이다.
  - 기록 형식, 엔진, 내보내기는 그대로다.
- **줄.**
  - 프로필마다 stderr에 `hbs: DUT profile <n>/<total>: <path>`를 먼저 쓴다.
  - 끝에 stdout에 프로필마다 요약 행을 쓴다. 행은 프로필, 종료 코드, 판정 수, 기록 폴더를 보인다. 판정 수는 ux 3의 낱말을 이유와 함께 쓴다.
- **종료 코드.** 4, 2, 1, 0, 3 차례로 가장 나쁜 것이다.
- **적용되지 않는 프로필.** 지금 그대로 종료 3이고 `건너뜀(해당 없음)`이다. 요약 행이 그 이유와 수를 보인다.
- **`--dut` 하나만 받는 것.**
  - `plan`은 하나다.
  - 벤치 실행도 하나다. `--bench`와 함께 둘째 `--dut`를 주면 `Repeated`다.
- **콘솔·절전 신호.** 한 실행이 신호를 받으면 뒤의 프로필은 돌지 않는다. 그 행은 `미평가(<끝>)`다.
- **시험.**
  - `src/profiles.rs`의 넷: `each_profile_is_run_with_its_own_profile_and_folder_in_order`, `a_signal_ends_the_turns_after_the_run_it_reached`, `the_exit_code_is_the_worst_in_the_order_of_the_record`, `a_row_says_the_profile_its_code_its_verdicts_and_its_folder`
  - `tests/fx_prof/mod.rs`의 셋: `each_profile_is_a_run_of_its_own_and_the_summary_names_each`, `a_profile_the_tests_do_not_apply_to_runs_as_alone_and_its_row_says_why`, `a_failure_on_one_profile_is_the_code_and_its_row_counts_each_word`
  - `tests/fx_prof/check.rs`의 둘: `each_profile_is_checked_as_alone_and_its_row_says_the_skips`, `the_code_is_the_worst_profile_and_a_load_error_stops_only_its_profile`
  - `tests/fx_prof/args.rs`의 넷
- **고치기 전 코드에서의 실패(변이).** 둘째 `--dut`가 `Repeated`이고 종료 2다. 그래서 args 넷이 실패하고, 프로세스 시험은 모두 종료 2와 빈 stdout으로 실패한다.
- **잡는 변이.** 시험마다 문서 주석에 이름을 붙였다. 예:
  - 숫자 최대로 셈(3이 0을 가린다)
  - 한 폴더를 모든 프로필이 씀
  - 낱말 수를 테스트의 차례로 셈
  - Ctrl+C 뒤에 다음 프로필이 돎
  - 한 프로필의 기록이 그 프로필 하나로 돈 기록과 다름

**GEN-V-13의 둘째 (`hbs check --bench`): 고쳤다. 같은 까닭으로 gate가 FAIL이다.**

- **꼴.** `check` 다음 첫 인자가 `--bench`이면 `hbs check --bench <파일>`이다. 벤치 파일을 장비 없이 검사한다. 장비, 포트, 드라이버 프로세스를 열지 않는다.
- **보는 것.**
  - 복호기의 진단
  - 프로젝트 파일의 진단과 레지스트리 문제의 줄
  - 20.5.1의 지운 프로필 이름
  - 장비마다, 고른 팩 하나가 그 드라이버를 선언하는지
  - 배선마다, 그 장비가 벤치에 있는지
  - `dut` 표가 이름 짓는 프로필마다, 배선의 역할과 타입: `driver-type-mismatch`, `group-not-offered`, `wire-duplicate`, `role-unknown`, `role-not-wired`(힌트)
  - 한계: 역할이 한계에 묶였는데 드라이버가 `protects = "hardware"` 그룹을 선언하지 않으면 `software-limit-only` 경고다(ux 3의 「소프트웨어 한계뿐」).
- **종료 코드.** `check`의 규칙이다: 0, 1, 적재 오류 2.
- **시험.** `tests/fx_prof/bench.rs`의 넷, `tests/fx_prof/args.rs`의 `check_with_bench_first_is_the_bench_form`.
- **고치기 전 코드에서의 실패.** `check --bench`가 `Unknown`이고 종료 2라 넷 모두 실패한다.

**범위 안에서 기대를 바꾼 시험**

- `tests/check/mod.rs`의 `CHECK_USAGE`
- `src/main.rs`의 `the_usage_line_is_the_one_of_the_first_argument`: 사용법 줄 둘

**코드**

- 새 모듈
  - `src/profiles.rs`
  - `src/bench_check.rs`
- 고친 파일
  - `src/command.rs`
  - `src/check.rs`: `check_one`과 `Checked`. 함께 쓰려고 `pinned_pack_problems`, `project_files`, `removed_profiles`를 나눴다. `ProjectFiles.profiles`가 이제 경로도 지닌다.
  - `src/loader.rs`: `bench_file`, `bench_context`, `bench_profile`. A2, A3, A8의 길을 그대로 쓴다.
  - `src/output.rs`: `verdict_word`, `verdict_counts`. `stage`는 `pub(crate)`가 되었다.
  - `src/run_bridge.rs`: 첫 콘솔 신호를 기억한다.
  - `src/stage_three.rs`: `run_console_observed`
  - `src/main.rs`
  - `src/lib.rs`
- 계약 `docs/interfaces/hbs_cli.md`
  - 고친 절: 2, 2.1, 3.1, 3.3, 8.1, 20.3, 20.4
  - 새 하위 절: 20.3.1, 20.5.2, 20.5.3, 20.7.1. 다루는 절 곁에 두었고 파일 끝에 붙이지 않았다.

## 수용 기준별 근거

**공통 규칙 4절**

1. 고친 지적마다 시험이 있다(위). 그 시험은 핵심 gate의 tests 단계에서 통과했다. `fx_prof::` 13개와 `profiles::tests` 4개다.
2. 계약 문서를 판단 D-28과 GEN-V-13에 맞게 바꿨다.
3. 사람, 장비, 스크린샷, sleep이 필요한 확인은 없다. 소유자 확인 필요도 없다.
4. gate는 FAIL이다. 실패는 범위 밖 시험 일곱이고, paths, format, layers, scans, dependencies, clippy는 통과했다.

**지시의 수용 기준 1**

- `all_boards.hbt`를 `--dut` nova_a, nova_b, orion으로 `run --simulated` 했다.
  - 폴더가 셋 생긴다.
  - 결과 줄과 요약 행이 손으로 쓴 기대와 바이트로 같다.
  - 종료 0이다.
  - 각 기록이 그 프로필 하나로 돈 기록과 같다. `mask_header`로 머리를 가리고 견줬다.
- 적용되지 않는 프로필이 섞인 경우.
  - `orion_io.hbt`를 orion, nova_a, 없는 파일로 돌리면 종료 2이고, 없는 파일의 행은 `Summary gone: exit 2, No record`다.
  - 없는 파일을 빼면 0이다.
  - 적용되지 않는 프로필만이면 3이다.
- `nova_can.hbt`는 낱말 수를 보고 종료 1이다.
- `check`
  - `--dut` 셋으로 `orion_io.hbt`를 검사한다.
  - `limits_static.hbt`는 한 프로필에만 찾기가 있다.
  - 없는 프로필 파일은 그 프로필만 멈춘다.

**지시의 수용 기준 2**

- 회귀 fixture에는 벤치 파일이 없다. 그래서 그 프로젝트용 벤치 파일을 손으로 써서 `crates/hbs_cli/tests/fx_prof/`에 두었다. fixture는 바꾸지 않았다.
  - `desk.bench.toml`
  - `wrong.bench.toml`
  - `guarded.bench.toml`
- 결과
  - `desk`는 힌트 13줄이고 종료 0이다.
  - nova_b를 지운 사본에서는 20.5.1의 경고가 서고, nova_b는 검사하지 않으며, 종료 0이다.
  - `wrong`은 진단 다섯 줄을 바이트로 견주고 종료 1이다.
  - `fixtures/s7/d26` 팩으로 그룹이 `guard`이면 경고가 없고, `protection`이면 `software-limit-only` 한 줄이다.
  - 적재 오류는 종료 2다.
  - 프로젝트 밖의 벤치는 `No DUT profiles checked`다.

**지시의 수용 기준 3**

- 프로세스 시험은 `run_bounded`와 `supervised` 아래서 돈다. 종료와 EOF를 기다리고 sleep은 없다.

## 설계 결정과 이유

1. **공개 표면은 더하기만 했다.** `RunRequest`와 `CheckRequest`는 그대로다. `EachProfile<R>`과 새 갈래를 더했다. `Command`는 `#[non_exhaustive]`다. 새 공개 함수는 `run_profiles`, `check_profiles`, `check_bench`이고 새 타입은 `CheckBenchRequest`다.
2. **폴더는 `<out>\<이름>`이다.** CI가 프로필 이름으로 기록을 찾는다.
   - 같은 파일을 두 번 주면 두 번 돈다. 실행 id가 달라 폴더가 겹치지 않는다.
   - 파일 이름이 이름을 주지 않으면 `<out>`을 그대로 쓴다. 그러면 A4가 8.2의 글로 멈추고 폴더는 생기지 않는다.
3. **종료 코드의 나쁜 차례는 4, 2, 1, 0, 3이다.** `hbs_record.md` 7절의 "돈 테스트가 없을 때만 3"을 프로필 위로 올렸다. 그래서 적용되지 않는 프로필의 3이 0을 가리지 않는다. GEN-R-8의 불편이 사라진다.
4. **벤치 실행은 프로필 하나다(안전).** 벤치에서 프로필을 바꾸려면 사람이 보드를 바꿔 끼운다. 차례로 돌면 앞 프로필의 보드에 뒤 프로필의 테스트를 무장한다.
5. **콘솔 신호는 반복을 멈춘다.** Ctrl+C로 멈춘 명령이 다음 프로필로 넘어가지 않는다. 실행과 실행 사이의 Ctrl+C는 OS 기본 처리다. 그때는 장비도 시뮬레이터도 없다.
6. **요약 행은 기록을 다시 접어 짓는다.**
   - 판정 낱말에는 단계 라벨이 붙는다. 판정 낱말이 없는 행에는 라벨도 없다.
   - 차례는 ux 3의 판정 축이다. 한 판정 안에서 이유는 처음 나온 차례다.
   - 기록 폴더는 행 끝이다.
7. **`check --bench`의 꼴은 첫 인자로 고른다.** 테스트 파일 뒤의 `--bench`는 지금처럼 `Unknown`이다.
8. **검사하는 프로필은 벤치의 `dut` 표가 이름 짓는 프로젝트 프로필이다.** 그 이름의 파일은 모두 본다. 이유는 `wires_for`가 이름으로 고르기 때문이다. 검사한 프로필이 없으면 그렇다고 말한다. 이 꼴에 `--dut`는 두지 않았다.
9. **선언으로 아는 것만 본다.**
   - 보지 않는 것: 끝점, 채널, 정격, 이 PC의 팩 허용, `settings`와 `target`의 스키마, 주소의 꼴. 정격과 허용은 실행의 사전 점검과 무장의 몫이다.
   - 한계는 D-26의 선언으로만 본다.
10. **진단의 철자는 같은 사실에 이미 쓰는 철자가 있으면 그것을 쓴다.**
    - 새로 정한 것은 다섯이다: `driver-unknown`, `wire-device-unknown`, `wire-duplicate`, `role-type-unknown`, `software-limit-only`.
    - 배선 없음은 힌트다.
11. **화면 라벨(영어/한국어 짝).**
    - `hbs: DUT profile <n>/<total>: <path>` / `hbs: DUT 프로필 <n>/<전체>: <경로>`
    - `Summary` / `요약`
    - `exit` / `종료`
    - `tests` / `테스트`
    - `No record` / `기록 없음`
    - `[Static check] DUT profile: <name>[ (<path>)]` / `[정적 검사] DUT 프로필: <이름>[ (<경로>)]`
    - `No DUT profiles checked` / `검사한 DUT 프로필 없음`
    - `bench file name must be <name>.bench.toml` / `벤치 파일의 파일 이름은 <이름>.bench.toml이어야 한다`
    - 진단 글은 `hbs_cli.md` 20.5.2의 표에 있다.
    - 새 상태 낱말은 없다.

## gate 출력

커밋 89a36da4 그대로의 작업 트리에서 돌렸다. 작업 트리는 깨끗하다. 로그는 `D:\hbstudio-wt\n2\target\gate2.log`다.

```
[gate] Selection: owners of changed files [hbs_cli]; crate entries [hbs_cli]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 4 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1345 file(s) from 24 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 521 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] FAIL [tests]: cargo test failed (exit 101)
```

실패한 시험(`tests\hbs_cli.rs`: 398 passed; 7 failed):

```
    args::every_row_after_check_and_plan_has_its_answer
    args::every_row_after_run_has_its_answer
    binary::every_usage_error_is_its_message_and_the_usage_line_with_code_2
    fx_cli::a_permit_with_a_simulated_run_is_a_conflict_with_the_whole_usage_line
    fx_cli::help_shows_every_command_and_usage_line_in_the_chosen_language
    fx_cli::no_command_names_every_command_in_the_chosen_language
    stage_options::stage_options_validate_declarations_conflicts_and_preserve_equal_signs
```

lib 시험(144)과 bin 시험(5)은 모두 통과했다.

## 계약과 다른 점, 남은 것

- **벤치 파일 fixture.** 지시가 말한 "회귀 fixture의 벤치 파일"은 없다. 그래서 손으로 쓴 벤치 파일을 `tests/fx_prof/`에 두었다.
- **사실이 아니게 된 문서.**
  - `docs/manual/README.md`의 3377~3380행(옛 사용법 줄)과 3445행("`--dut` 한 번만 씁니다…")
  - 설계 6.7절의 문장
  - 둘 다 범위 밖이다.
- **`hbs_cli.md` 20.12 보장 2.** 실행 하나에 대해서는 그대로 맞다.
- **`check --bench`가 보지 않는 것.** 설계 결정 9에 적었다.

## 의존성과 lock 변경

없음. 보호 경로도 고치지 않았다.

## 리드에게 요청

1. **범위를 넓혀 주기를 요청한다(막힌 까닭).**
   - 더할 경로
     - `crates/hbs_cli/tests/args/**`
     - `crates/hbs_cli/tests/binary/**`
     - `crates/hbs_cli/tests/fx_cli/**`
     - `crates/hbs_cli/tests/stage_options/**`
   - 고칠 것은 시험의 기대뿐이다.
   - `tests/args/mod.rs`
     - 183행 근처: `run --dut a.dut.toml --dut b.dut.toml`이 `Repeated`를 기대한다. 지금 답은 `Missing { "<test.hbt>" }`다. 벤치 실행의 둘째 `--dut` 행으로 바꾸거나 지운다(`fx_prof::args`가 본다).
     - 434행 근처: `[command, "--dut", "a.dut.toml", "--dut"]`. 지금 `check`의 답은 `Missing { "--dut" }`이고, `plan`은 그대로 `Repeated`다.
   - `tests/binary/mod.rs`
     - 19행 `USAGE`: `run`의 새 줄로 바꾼다. 그 줄의 `--dut`는 `(--dut <file.dut.toml>)...`다.
   - `tests/fx_cli/mod.rs`
     - 83행과 97행: 도움말의 `check` 줄. 새 줄은 `... (--dut <file.dut.toml>)... [--test <id or title>]... [--tag <tag>]... | --bench <file>`와 그 한국어다.
     - 149행과 151행: `run_usage`의 두 언어 줄.
   - `tests/stage_options/mod.rs`
     - 88~96행: `check --bench`가 이제 `Missing { option: "--bench" }`다. `plan`은 `Unknown` 그대로다.
2. **문서 2차.** 위의 설명서 줄과 설계 6.7절의 문장을 고친다.
3. **확인해 주기를 바라는 결정.**
   - 새 진단 철자 다섯
   - 종료 코드의 나쁜 차례 4·2·1·0·3
   - 벤치 실행은 프로필 하나

REPORT FX-PROF 89a36da4ea14a75f925e23642ea19a7474dd1151 gate=FAIL
