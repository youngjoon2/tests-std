# FX-PROF 프로필 축의 실행과 벤치 파일 검사 (명령줄)

## 문제

- **GEN-R-8, GEN-V-14** (판단 D-28, `packages/FR/judgment.md` 8.1절).
  - `hbs run`·`check`·`plan`은 `--dut`를 한 번만 받는다. 두 번째는 사용법 오류 2다.
  - 같은 테스트를 `duts`의 모든 프로필에 돌리려면 CI가 프로필마다 실행, 폴더, 내보내기를 스크립트로 짜야 한다.
  - 그 반복에서 적용되지 않는 프로필의 실행은 종료 3이라 따로 걸러야 한다.
- **GEN-V-13의 둘째.** 벤치 파일을 창 없이 검사할 길이 없다(`hbs check --bench`는 unknown argument). 보드를 지운 뒤 남은 `[dut.<프로필>.wiring]`을 CI에서 볼 수 없다.

검토 원문: `packages/GEN-C/review-GEN-R.md`, `review-GEN-V.md`.

## 목표

1. `hbs run`, `hbs check`가 `--dut`를 여러 번 받는다(D-28).
   - 프로필마다 따로 실행(검사)한다. 프로필의 차례는 명령줄에 적힌 차례다.
   - `run`은 프로필마다 따로 기록 폴더를 둔다. 폴더 이름의 규칙은 네가 정하고 계약에 적는다. 한 실행의 기록 형식은 바뀌지 않는다.
   - 마지막에 프로필별 요약을 보인다: 프로필, 기록 폴더, 종료 코드, 판정 수.
   - 종료 코드는 가장 나쁜 것이다. 차례는 계약에 적는다.
2. 테스트가 적용되지 않는 프로필(`duts` 밖)의 처리는 지금 한 프로필 때의 것과 같고, 요약 행에 그 이유가 보인다.
3. `hbs check --bench <파일>`이 벤치 파일을 장비 없이 검사한다.
   - 남은 지운 프로필의 이름(FX-GEN2의 20.5.1), 배선의 역할과 타입, 한계를 본다.
   - 종료 코드는 `check`의 규칙을 따른다.
   - 장비, 포트, 드라이버 프로세스를 열지 않는다.
4. `hbs plan`의 `--dut`는 지금처럼 하나다. 여러 개를 받을지는 네가 정하지 않는다. 사용법 오류 그대로다.

## 판단 (주도 세션)

1. **실행 바깥의 반복.** 여러 프로필은 실행을 여러 번 하는 것이다. 한 기록에 여러 프로필을 섞지 않는다. 엔진, 기록 형식, 내보내기 형식은 바꾸지 않는다.
2. **사람용 글.** 요약 행은 두 언어의 사람용 명령줄 글이다(`hbs_cli`의 언어 규칙). 상태 낱말은 고정 어휘다.
3. **설계 문장.** 설계 6.7절의 "프로필을 바꿔 가며 돌리는 일은 실행 바깥의 일" 문장은 주도 세션이 문서 2차에서 고친다. 이 꾸러미는 `hbs_cli.md`만 고친다.
4. **화면 몫은 다른 꾸러미다.** 실행 설정에서 프로필 여럿을 고르는 것은 FX-START가 한다.

## 필독

- `AGENTS.md`(경로는 절대 경로만. PowerShell의 .NET 호출은 현재 폴더가 main일 수 있다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `packages/FR/judgment.md` 8절(D-19~D-28)
- `docs/interfaces/hbs_cli.md`(3.3, 6, 8, 20절)
- `packages/FX-GEN/report.md`, `packages/FX-GEN2/report.md`(멀티 프로필 회귀 fixture `fixtures/s8/multi_profile/`)

## 범위

- 범위 파일의 경로다.
- 새 시험은 `crates/hbs_cli/tests/fx_prof/` 아래에 둔다. `mod fx_prof;` 줄은 `tests/hbs_cli.rs`의 `mod fx_gen;` 줄 바로 뒤에 둔다.
- 회귀 fixture `fixtures/s8/multi_profile/`를 그대로 쓴다. 바꾸지 않는다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 실제 `hbs.exe`로 회귀 fixture의 프로젝트를 `--dut` 셋으로 `run --simulated`와 `check`에 돌리는 시험이 있다.
   - 프로필마다 기록 폴더가 있다.
   - 각 기록이 같은 프로필 하나로 돈 실행의 기록과 같다(가린 칸 밖).
   - 요약 행과 종료 코드가 손 기대와 같다.
   - 적용되지 않는 프로필이 섞인 경우도 본다.
2. `hbs check --bench`가 회귀 fixture의 벤치 파일과 지운 프로필이 남은 사본에서 손 기대의 진단과 종료 코드를 낸다.
3. 프로세스 수준 시험은 사건(종료, EOF)으로 촉발한다. sleep은 없다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-PROF\report.md`
