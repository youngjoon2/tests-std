# FX-SIMCMD 시뮬레이션 실행의 host_only 코드 명령 (D-8의 명령줄 몫)

## 문제

판단 D-8: `sim = "host_only"`를 선언한 코드 명령은 시뮬레이션 세션에서 돈다. FX-ENG3이 엔진과 사전 점검의 몫을 했다.
- 엔진은 시뮬레이션 대상에서도 `host_only` 코드 명령을 시작한다.
- 사전 점검에는 `PreflightTarget::SimulatedCommands`가 생겼다.

그러나 실행 호스트(`hbs_cli`)가 시뮬레이션에서 코드 명령을 허락하지도 잇지도 않는다. 그래서 `hbs run --simulated`와 앱의 시뮬레이션 실행에서 `host_only` 명령은 지금 `code-host-unavailable`로 거부된다(`packages/FX-ENG3/report.md`의 "리드에게 요청" 1).

## 목표

`hbs run --simulated`와 앱의 시뮬레이션 실행(`hbs.exe engine`)에서 `host_only` 코드 명령이 돌고, 그 결과가 기록과 판정에 실린다. `host_only`가 아닌 코드 명령은 지금처럼 「시뮬레이션할 수 없음」이다.

## 필독

- `AGENTS.md`(특히 3절 장비 안전, 4절의 프로세스 띄우기: 네이티브 exe, `node.exe <entry.js>`, 팩이 선언한 인터프리터만 argv로)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 4절 D-8, 「FX-ENG3의 요청에 대한 판정」 1
- `packages/FX-ENG3/report.md`(전체)
- 설계 5장(코드 명령), 7장, 14장의 `acme.adc_read`
- `docs/interfaces/hbs_cli.md`(실행, 엔진 모드, 코드 명령), `hbs_engine.md`(코드 명령 절과 "시뮬레이션 세션의 `host_only` 코드 명령"), `hbs_plan.md` 6.2.1

## 판단 (주도 세션)

1. **허락.**
   - 시뮬레이션에서도 `required_commands`의 명령마다 `packs::command::selected`로 허락을 세운다. 벤치와 같은 규칙이고, 사람이 고른 팩만 허락된다.
   - 사전 점검은 `PreflightTarget::SimulatedCommands`로 부른다.
2. **잇기.** 시뮬레이션 세션이 `Effect::Command`를 잇는다.
   - 띄우는 법은 벤치(`bench/drive/commands.rs`)와 같다: argv로 띄운다.
   - 콜백 `Invoke`는 엔진의 `Call`로 쌍둥이에 간다. 가드를 지난다.
   - 콜백 `Wait`는 가상 시계를 전진시킨다.
   - 명령 프로세스에는 실제 시간 한도를 둔다. 한도는 코드 상수다. 넘으면 그 프로세스를 끝내고, 그 줄은 이유가 보이는 오류다.
3. **안전.**
   - 시험은 실제 장비, 포트, 벤더 DLL, 바깥 네트워크를 열지 않는다.
   - 코드 명령 대역은 시험 전용 네이티브 exe다. 이미 있는 대역(예: `hbs-peer.exe`)을 쓸 수 있으면 쓴다.
4. **`tests/fx_gen`의 `code` 칸.** 끝까지 도는 동작으로 기대를 바꾸고, `fixtures/s8/multi_profile/tests/code.hbt`의 주석을 고친다.

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-ENG4(n1)가 `hbs_cli/src/output.rs`, `text.rs`, 엔진의 끝 경로, `hbs_record`를 고친다. 이 꾸러미는 그 파일들을 고치지 않는다. 새 사람용 글은 이 꾸러미의 모듈 안에 둔다.
- `run.rs`에서는 시뮬레이션 대상의 허락과 사전 점검 대상만 고친다. 선택과 적재 요청은 뒤의 FX-GEN2가 고친다.
- 새 시험은 `crates/hbs_cli/tests/fx_simcmd/`에 두고, `mod fx_simcmd;` 줄을 `tests/hbs_cli.rs`의 `mod fx_eng3;` 줄 바로 뒤에 둔다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 설계 14장의 `acme.adc_read` 꼴인 `host_only` 코드 명령으로 실제 `hbs.exe`를 돌린다. `hbs run --simulated`에서 그 명령이 돌고, 판정과 기록을 낸다.
2. 같은 명령에서 `host_only`를 빼면 「시뮬레이션할 수 없음」이다.
3. 한도를 넘는 명령 프로세스는 끝나고, 그 줄은 이유가 보이는 오류다.
4. `let s = call …`(코드 명령의 출력)과 `let t = $s`(이름 복사)를 실제 `hbs.exe`로 돌리면, 기록에 `let` 줄이 원천과 함께 남는다. 원천은 `command`와 `from`이다(`packages/FX-ENG4/report.md`의 요청 2, `hbs_record.md`의 `LetSource`). FX-ENG4가 아직 병합되지 않았으면 이 기준은 보고에 남은 것으로 적는다.
5. 앱의 엔진 모드(`hbs.exe engine`)도 같은 동작이다. 시험은 재생 상대나 기존 엔진 모드 시험의 꼴로 한다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-SIMCMD\report.md`
