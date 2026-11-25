# FX-CLI2 명령줄의 나머지

## 문제

물결 1과 범용성 검토에서 명령줄의 남은 몫이 나왔다(판정 96, 99와 9절).

- `hbs check`가 시뮬레이션 모델이 쓰는 역할의 잘못을 보이지 않는다(FR-VER-4. FX-PLAN이 `hbs_plan::model_refusals(dut, model)`을 만들었다).
- 무인 실행 허가를 나열하는 명령줄이 없다(FR-GAP-1의 남은 몫. 화면은 FX-UI2가 id·만료를 보이게 했다).
- 벤치 세션 안의 사람용 글이 한국어 한 벌이다(FX-CLI 요청 4).

## 목표

아래가 된다.

1. `hbs check`(과 같은 적재를 쓰는 `plan`)가 모델의 역할 잘못을 정적 검사의 줄로 보인다. 종료 코드는 진단의 규칙을 따른다.
2. `hbs permit list`가 이 PC의 무인 실행 허가를 보인다. 보이는 것: id, 만료(UTC), 묶인 벤치·대상, 테스트 묶음, 만료 여부. 기계 출력 꼴과 사람용 꼴은 계약에 적고, 사람용 글은 두 언어다. PC 저장소에는 쓰지 않는다(읽기만). 이름과 꼴이 기존 명령 구조에 맞지 않으면 구현 에이전트가 정하고 보고한다.
3. 아래 파일의 사람용 글이 콘솔 언어를 따른다(두 언어 짝): `bench/interactive.rs`, `bench/manual.rs`, `bench/manual_scope.rs`, `bench/observation.rs`, `bench/selection.rs`, `bench/service.rs`, `bench/drive/live.rs`, `bench/drive/commands.rs`, `machine.rs`(Debug 꼴도 사람의 글로). 기록에 실리는 값(철자, subject)은 언어와 상관없이 그대로다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙)
- `D:\hbstudio-wt\coord\packages\FX-CLI\report.md`(앞 물결이 정한 언어 방식: `_in` 읽기, `human_text!`·`console_format!` 짝, `data.reason`)
- `D:\hbstudio-wt\coord\packages\FX-PLAN\report.md`의 FR-VER-4와 요청 2
- 지적 원문: `FR-C\review-VER.md`(FR-VER-4), `FR-C\review-GAP.md`(FR-GAP-1)
- 설계 7장(무인 실행, 명령줄), `docs/interfaces/hbs_cli.md`, `hbs_machine_store.md`

## 범위

- 범위 파일의 경로다.
- `hbs_cli`의 `output.rs`, `run.rs`, `run_inputs.rs`, `engine_control.rs`, `load_text.rs`와 FX-STOP 몫의 시험 폴더는 같은 때 FX-STOP이 고친다. 고치지 않는다.
- 새 시험은 `crates/hbs_cli/tests/fx_cli2/` 아래에 두고, `mod fx_cli2;` 줄을 `tests/hbs_cli.rs`의 `mod args;` 줄 바로 뒤에 둔다. 공용 도우미 `tests/support/`는 고치지 않는다(자기 모듈 안에 둔다).

## 수용 기준

공통 규칙 4절. 고친 글마다 실제 `hbs.exe`로 `--lang` 없음, `en`, `ko`를 대조하는 시험이 있다. 장비가 필요해 프로세스로 닿지 않는 글은 단위 시험으로 대조하고, 보고에 그 까닭을 적는다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-CLI2\report.md`
