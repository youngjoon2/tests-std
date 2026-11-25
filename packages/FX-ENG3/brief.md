# FX-ENG3 시뮬레이션의 코드 명령과 파생 읽기

## 문제

전체 검토 FR이 찾은 결함 셋이다. 셋 모두 계획과 정적 검사는 받아들이는데, 시뮬레이션 실행에서 엔진이 막는다.

- **FR-FNA-16 (판단 D-8).** `sim = "host_only"`를 선언한 코드 명령도 시뮬레이션의 사전 점검이 `cannot-simulate`로 거부한다(`hbs_plan` `preflight.rs`). 설계 5장은 `host_only`일 때 시뮬레이션 세션에서 돈다고 적는다. 설계 16장 5.8의 S5-OD-3은 열린 결정으로 남아 있다. D-8이 그것을 닫는다.
- **FR-ALL-06.** 선택하지 않은 테스트의 파생 읽기(예: `uart.number`) 때문에 엔진이 실행 전체를 시작하지 않는다(`hbs_engine` `fit.rs`).
  - 고른 테스트의 판정이 없고, 기록에는 머리만 남는다. 종료는 4다.
  - 같은 테스트를 단독 파일로 돌리면 통과한다.
- **FR-ALL-07.** 표준 콘솔 타입이 선언한 숫자 읽기(`uart.number`, `pattern`과 `unit`)를 엔진이 시뮬레이션에서 읽지 못한다(`hbs_engine.md` 16.33의 한계). 설계 6.4의 예제가 장비 없이 돌지 않는다.
- **FX-MRG 요청 2.** 사전 점검과 `hbs check`가 모델의 쌍둥이 이름을 타입의 쌍둥이에 대어 보지 않는다. 대어 볼 이름은 draw의 입력, `initial`의 상태 변수, 조건의 읽기와 필드, `put`의 표다. 지금은 시뮬레이터가 시작할 때에야 거부한다. 대어 보게 되면 `crates/hbs_cli/tests/fx_cli/mod.rs`의 시뮬레이터 거부 시험의 입력이 사전 점검에 걸린다. 그 시험은 시뮬레이터가 스스로 거부하는 다른 입력으로 바꾼다(`packages/FX-MRG/report.md`).
- **FX-GEN 요청 6의 D-8 몫.** `crates/hbs_cli/tests/fx_gen`의 `code` 칸 기대를 바꾼다. 그 칸 주석에 적혀 있다.

## 목표

1. `host_only` 코드 명령이 시뮬레이션 세션에서 돌고, 그 결과가 기록과 판정에 실린다.
   - 그 안에서 부른 장비 호출은 쌍둥이를 거치고 가드를 지난다.
   - 기록의 원천(`source`)은 지금 규칙대로 시뮬레이션 세션이다. 코드 명령의 줄과 장비 호출의 줄은 지금 기록 형식대로 각자 남는다. 기록 형식은 바꾸지 않는다(기록은 같은 때 FX-ENG4의 범위다).
   - `host_only`가 아닌 코드 명령은 지금처럼 「시뮬레이션할 수 없음」이다.
2. 엔진은 실행에 적용되는 노드만 보고 시작을 판단한다. 고르지 않은 테스트의 무엇도 고른 테스트의 시작을 막지 않는다.
3. 파생 읽기(타입 파일이 선언한 `pattern`·`unit`의 숫자 읽기)가 시뮬레이션에서 돌고, 수치 판정을 낸다.
   - 응답에서 값을 뽑지 못하면 그 사실이 원문과 함께 미평가나 실패의 이유가 된다. 0이나 통과로 채우지 않는다.
4. 모델의 쌍둥이 이름이 타입과 맞지 않으면 `hbs check`와 사전 점검이 그 줄에 진단을 세운다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 4절 D-8, 9절
- 지적 원문: `FR-C\review-FNA.md`(FR-FNA-16, 17), `FR-X\review.md`(FR-ALL-06, 07), `GEN-X\review.md`(GEN-X-09)
- `packages/FX-ENG2/report.md`, `packages/FX-GEN/report.md`(요청 6)
- 설계 3장(효과 등급), 5장(코드 명령), 6.4절, 7장, 14장의 `acme.adc_read`, 16장 5.8(S5-OD-3)
- `docs/interfaces/hbs_engine.md`(16.33 포함), `hbs_plan.md`(사전 점검), `hbs_sim.md`(시뮬레이터 `hbs-sim.exe`도 여기), `hbs_catalog.md`(`sim`), `hbs_record.md`(읽기만)

## 판단 (주도 세션)

1. **`host_only`의 뜻(D-8).**
   - 코드 명령은 호스트에서 팩이 선언한 인터프리터로 돈다(AGENTS 4절의 argv 규칙).
   - 그 명령이 장비 역할을 부르면 시뮬레이션 세션에서는 쌍둥이가 받는다. 그 호출도 가드를 지난다.
   - 코드 명령 자신이 장비나 포트를 직접 열지 않는다는 것이 `host_only`의 선언이다. 엔진은 그 선언을 믿되, 시험은 실제 장비나 포트를 열지 않는다(AGENTS 3절).
   - S5-OD-3을 닫는 ADR은 문서 꾸러미가 쓴다. 보고에 결정과 이유를 적는다.
2. **시작 판단의 범위.** 엔진의 적합 검사(fit)는 실행에 적용되는 노드만 본다. 적용 범위는 `duts`, `needs`, 선택이다. 고르지 않은 테스트에 엔진이 못 하는 것이 있으면, 그 테스트는 기록의 `not_run`이나 미평가로도 나타나지 않는다. 고르지 않은 것이기 때문이다.
3. **파생 읽기.** 타입 파일의 선언(`pattern`, `unit`)으로 원문 응답에서 값을 뽑는다. 뽑는 규칙은 계획과 엔진이 같은 함수를 쓴다. 단위와 출처, 원문이 기록에 실린다.

## 범위

- 범위 파일의 경로다.
- 화면(G 차선)은 고치지 않는다.
- 새 시험은 `crates/hbs_cli/tests/fx_eng3/`에 두고, `mod fx_eng3;` 줄을 `tests/hbs_cli.rs`의 `mod fx_gen;` 줄 바로 뒤에 둔다.
- 같은 때 FX-ENG4(n1)가 엔진의 끝 경로(`control.rs`, `ladder.rs`, `run.rs`의 끝), `let` 줄, 사건 판정, `hbs_record`, `hbs_wire`, `hbs_cli/src/output.rs`를 고친다. 이 꾸러미는 그것들을 고치지 않는다. 계약 문서는 다루는 절 곁에 쓴다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 설계 14장의 `acme.adc_read` 꼴인 `host_only` 코드 명령이 `hbs run --simulated`에서 돌고, 판정과 기록을 낸다. 같은 명령에서 `host_only`를 빼면 「시뮬레이션할 수 없음」이다.
2. FR-ALL-06의 재현(환영 예제에 `uart.number` 테스트를 더하고 다른 테스트만 고름)이 고른 테스트의 판정을 내고 종료 0이다.
3. FR-ALL-07의 재현(숫자 조건)이 수치 판정을 낸다. 뽑지 못하는 응답의 사례도 시험한다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-ENG3\report.md`
