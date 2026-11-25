# FX-PROF 보고
- rev: 16 | package: FX-PROF | status: done
- branch: pkg/FX-PROF | commit: 9f5f1acd0a9b8c182fb90f3651f3417f6e77e48c | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

- 막힌 보고는 `report-r1.md`로 옮겨졌다. 그때 커밋은 89a36da4다.
- 막힘의 판정은 `packages/FR/judgment.md`의 「FX-PROF의 막힘과 요청에 대한 판정」이다. 주도 세션이 범위에 넷을 더했다: `tests/args/**`, `tests/binary/**`, `tests/fx_cli/**`, `tests/stage_options/**`.
- 이 회차에는 그 범위 안의 시험 기대만 고쳤다. 89a36da4는 다시 쓰지 않았고, 커밋 9f5f1acd 하나를 더했다.

## 변경 요약

**이 회차(커밋 9f5f1acd): 막힘 판정 요청 1을 고쳤다. 고친 것은 기대뿐이고 코드는 그대로다.**

- `tests/args/mod.rs`
  - `every_row_after_run_has_its_answer`
    - 옛 행 `run --dut a --dut b`는 판단 D-28 뒤에 `Repeated`가 아니다.
    - 그 자리를 벤치 실행의 둘째 `--dut` 행으로 바꿨다: `run --bench b.bench.toml --dut a.dut.toml --dut b.dut.toml`은 `Repeated { --dut }`다.
    - 여러 프로필의 행은 `fx_prof::args`가 본다.
  - `every_row_after_check_and_plan_has_its_answer`
    - `[command, "--dut", "a.dut.toml", "--dut"]`의 답이 `plan`은 `Repeated`, `check`는 `Missing { --dut }`다. `check`는 둘째 `--dut`를 받으므로 빠진 값을 말한다.
- `tests/binary/mod.rs`: `USAGE`를 `run`의 새 사용법 줄로 바꿨다. `--dut` 부분이 `(--dut <file.dut.toml>)...`가 되었다.
- `tests/fx_cli/mod.rs`
  - 도움말의 `check` 줄을 두 언어 모두 바꿨다: `… (--dut <file.dut.toml>)... … | --bench <file>`.
  - `run_usage`의 두 언어 줄을 바꿨다.
  - 이 둘이 도움말, 명령 없음, 허가와 시뮬레이션의 충돌 시험 셋을 고친다.
- `tests/stage_options/mod.rs`: 값 없는 `check --bench`는 `Missing { option: "--bench" }`다(20.5.2). `plan --bench`와 나머지는 그대로 `Unknown`이다.

**첫 회차(커밋 89a36da4)의 내용은 `report-r1.md` 그대로다.** 요약은 이렇다.

- **GEN-R-8, GEN-V-14(판단 D-28): 고쳤다.**
  - `run --simulated`와 `check`가 `--dut`를 여러 번 받는다. 새 갈래는 `Command::RunProfiles`, `Command::CheckProfiles`이고, 둘 다 `EachProfile<R>`을 지닌다.
  - 프로필마다 따로 실행한다. 기록 폴더는 `<out>\<이름>\<run>`이다.
  - stderr에는 프로필마다 차례 줄을 쓰고, stdout에는 끝에 프로필별 요약 행을 쓴다.
  - 종료 코드는 가장 나쁜 것이고 차례는 4·2·1·0·3이다.
  - 콘솔·절전 신호를 받은 실행 뒤의 프로필은 돌지 않는다.
  - `plan`과 벤치 실행은 `--dut` 하나다.
  - 시험은 `src/profiles.rs`의 넷, `tests/fx_prof/mod.rs`의 셋, `tests/fx_prof/check.rs`의 둘, `tests/fx_prof/args.rs`의 넷이다.
- **GEN-V-13의 둘째: 고쳤다.** `hbs check --bench <파일>`이 장비 없이 다음을 본다.
  - 드라이버와 장비
  - 배선의 역할과 타입, 그룹
  - 한계의 하드웨어 보호: 보호가 없으면 `software-limit-only`, 곧 「소프트웨어 한계뿐」이다.
  - 지운 프로필의 이름(20.5.1)
  - 시험은 `tests/fx_prof/bench.rs`의 넷과 `fx_prof::args::check_with_bench_first_is_the_bench_form`이다.
- **계약**: `hbs_cli.md` 20.3.1, 20.5.2, 20.5.3, 20.7.1을 새로 두었다. 고친 곳은 3.1, 3.3, 2, 2.1, 8.1, 20.3, 20.4다.
- **고치기 전 코드에서는** 둘째 `--dut`와 `check --bench`가 사용법 오류(종료 2)여서 새 시험이 모두 실패한다.

## 수용 기준별 근거

- **공통 4절**
  1. 지적마다 시험이 있고, 핵심 gate에서 통과한다: `fx_prof::` 13개와 `profiles::tests` 4개다.
  2. 계약 문서는 판단 D-28과 GEN-V-13에 맞게 바뀌었다.
  3. 사람, 장비, sleep이 필요한 확인은 없다.
  4. gate는 `[gate] PASS (core: …)`이다(아래).
- **지시 1**
  - 실제 `hbs.exe`로 회귀 fixture의 프로젝트를 돌린다. `run --simulated`는 `--dut` 셋(nova_a, nova_b, orion)으로, `check`는 `--dut` 셋으로 돌린다.
  - 프로필마다 기록 폴더가 생긴다.
  - 각 기록은 같은 프로필 하나로 돈 기록과 같다. 머리는 `mask_header`로 가리고 견준다.
  - 요약 행과 종료 코드는 손으로 쓴 기대와 같다.
  - 적용되지 않는 프로필이 섞인 경우(`orion_io.hbt`)와 없는 프로필 파일도 본다.
- **지시 2**
  - 회귀 fixture에는 벤치 파일이 없다. 그래서 그 프로젝트용 손 벤치 파일 `tests/fx_prof/desk.bench.toml`, `wrong.bench.toml`, `guarded.bench.toml`을 썼다. 판정이 받아들였다.
  - 사본과 nova_b를 지운 사본에서 손 기대의 진단과 종료 코드(0, 1, 2)를 견준다.
- **지시 3**: 프로세스 시험은 `run_bounded`와 `supervised` 아래서 종료와 EOF로 촉발한다. sleep은 없다.

## 설계 결정과 이유

첫 회차(`report-r1.md`의 1~11) 그대로이고, 판정이 모두 받아들였다.

- 새 진단 철자 다섯
- 종료 코드의 차례 4·2·1·0·3
- 벤치 실행은 프로필 하나

이 회차의 결정:
- `tests/args`의 옛 `run` 행은 지우지 않았다. 같은 자리에서 아직 `Repeated`인 경우(벤치 실행)로 바꿔, 그 행이 잡던 변이(둘째 `--dut`를 말없이 받음)를 계속 잡게 했다.

화면 라벨의 영어·한국어 짝은 첫 회차 11에 있다. 새 상태 낱말은 없다.

## gate 출력

커밋 9f5f1acd 그대로의 작업 트리에서 돌렸고, 작업 트리는 깨끗하다. 로그는 `D:\hbstudio-wt\n2\target\gate3.log`다. hbs_cli의 통합 시험은 405개가 통과하고 0개가 실패했다. lib 시험은 144개, bin 시험은 5개가 통과했다.

```
[gate] Selection: owners of changed files [hbs_cli]; crate entries [hbs_cli]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 4 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1345 file(s) from 24 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 521 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 문서 2차의 몫이다(판정 요청 2).
  - `docs/manual/README.md` 3377~3380행: 옛 사용법 줄이다.
  - 같은 파일 3445행: "`--dut` 한 번만 씁니다" 문장이다.
  - 설계 6.7절의 문장.
- `check --bench`는 다음을 보지 않는다. 계약 20.5.2의 「보지 않는 것」에 적었다.
  - 끝점, 채널, 정격
  - 팩 허용
  - `settings`와 `target`의 스키마
  - 주소의 꼴
- 화면의 실행 설정에서 프로필 여럿을 고르는 것은 FX-START의 몫이다.

## 의존성과 lock 변경

없다. 보호 경로도 고치지 않았다.

## 리드에게 요청

없다. 첫 회차의 요청 1과 3은 판정이 받았고, 2는 문서 2차의 몫이다.

REPORT FX-PROF 9f5f1acd0a9b8c182fb90f3651f3417f6e77e48c gate=PASS
