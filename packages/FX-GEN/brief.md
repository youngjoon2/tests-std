# FX-GEN 멀티 프로필: 명령줄과 계획 쪽, 테스트용 프로필의 회귀 fixture

## 문제

범용성 검토 GEN(판정 98, 99)이 소유자의 범용성 정의를 기준으로 막히는 곳을 찾았다. 정의(판정 98.5)는 이렇다: DUT 타입을 더하거나 빼도 같은 제품과 테스트가 멀티 프로필에 그대로 적용된다. 프로필마다 명령 셋에는 다른 부분과 공통 부분이 있다.

공통 테스트만 쓰는 길은 선다. 공통과 전용을 한 파일·한 실행에 섞으면 막힌다. 이 꾸러미가 그것을 고친다. 판단은 `packages/FR/judgment.md` 8.1절의 D-19~D-27이다.

검토 셋이 손으로 만든 테스트용 프로젝트도 저장소의 회귀 fixture로 넣는다. 모든 명령 종류와 프로필의 더하기·빼기·바꾸기가 자동 시험이 된다.

## 목표

1. 아래 판단대로 명령줄(`hbs check`, `plan`, `run --simulated`, `export`)과 계획이 동작한다.
2. 테스트용 프로젝트가 fixture로 들어가고, 그 전체 흐름을 도는 자동 시험이 핵심 gate에서 돈다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙)
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 8절(전부)과 9절의 FX-GEN 행
- 검토 원문:
  - `D:\hbstudio-wt\coord\packages\GEN\brief.md`(소유자 정의)
  - `GEN-X\review.md`, `GEN-C\review-GEN-R.md`, `GEN-C\review-GEN-V.md`
  - 부록 둘이 테스트용 프로젝트 전체다. 셋이 같은 결함을 따로 찾았다.
- `D:\hbstudio-wt\coord\packages\FX-PLAN\report.md`(D-7과 FR-FNA-13·14·19의 구현), `FX-MRG\report.md`(요청 2)
- 설계 2~6장, 14장. `docs/interfaces/hbs_plan.md`, `hbs_bench.md`(17·18·24절), `hbs_catalog.md`(16.7, 23절), `hbs_schema.md`(4.6), `hbs_files.md`(17·32절), `hbs_cli.md`(20절)

## 판단과 지적

| 판단 | 이 꾸러미의 몫 |
|---|---|
| D-19 | 명령줄 적재기가 `duts`의 모든 프로필의 절차 파일을 읽는다. 계획은 목록 프로필마다 자기 절차 파일과 자기 값으로 본다. 진단은 그 프로필 이름과 "절차 파일에 이 그룹이 없음"을 말한다(GEN-V-07) |
| D-20 | 실행에 적용되는 테스트가 쓰지 않는 `uses` 역할을 실행 프로필이 선언하지 않았으면, 오류가 아니라 그 테스트들의 건너뜀과 이유가 된다. 여러 파일 실행에서도 그렇다 |
| D-21 | 목록의 다른 프로필을 읽지 못하면 `duts` 줄에 경고가 선다. 원인은 없음과 읽지 못함을 가른다. 실행 프로필 자신을 읽지 못하면 거부한다 |
| D-22 | 절차 파일이 `import`를 쓴다(닫힘에 든다). `extends` 사슬의 절차는 그룹 이름 단위로 합친다(가까운 층이 이긴다). 기록 머리는 쓰인 절차 파일을 모두 싣는다 |
| D-23 | 목록 프로필에 대한 정적 검사가 역할의 존재, 타입, `needs` 그룹을 본다. 범위는 D-20대로 그 프로필에 적용되는 테스트다 |
| D-24 | 한 팩의 단위는 그 팩의 모든 타입 파일에서 보인다. 같은 기호에 같은 차원·배율이면 하나다. 뜻이 다른 같은 기호는 쓰는 자리에서만 모호함이다. 제품 단위 표에 압력(Pa), 힘(N), 길이(m), 질량(g), 에너지(J), 정전용량(F), 인덕턴스(H)를 더한다 |
| D-25의 계획 몫 | 한계에 묶인 인자의 음수는 DUT 한계가 `min`을 0보다 작게 명시했을 때만 받는다. 엔진 가드의 같은 규칙은 FX-ENG2가 한다. 이 꾸러미는 계획만 고치고, 엔진이 실행 때 거부하는 동안의 기대를 시험에 적는다 |
| D-27 | 프로필 상속에서 `[var]`은 키 단위로 합친다. `features`가 물려받은 기능을 잃으면 그 이름을 든 정보 진단이 선다 |
| GEN-R-15 | 타입 id도 팩 이름공간을 따른다. 예외는 정확히 id `std`뿐이다 |
| GEN-R-19 | 계획이 기록 줄 상한(`MAX_RECORD_LINES`)을 넘을 실행을 미리 알린다 |
| GEN-V-13의 첫째 | 프로젝트가 고정한 팩의 레지스트리 문제를 `hbs check`가 종료 코드로 센다 |
| (뺌) | FX-MRG 요청 2(모델의 쌍둥이 이름 검사)는 `tests/fx_cli`가 FX-STOP의 범위라 이 꾸러미에 넣지 않는다. FX-STOP 뒤에 따로 한다 |

## 회귀 fixture

- **자리와 내용.** `fixtures/s8/multi_profile/`에 둔다. GEN-V와 GEN-X 부록의 프로젝트를 합친다: 보드 계열과 다른 보드, 새 장비 타입 셋, 팩 그룹, 절차, 공통 명령 파일, 실패·한계·풀리지 않음 사례.
- **바이트.** 바이트는 손으로 쓴 그대로다. 실장비 값이 없다(주소는 192.0.2.0/24, 시리얼은 `EXAMPLE0001` 꼴).
- **시험이 하는 일.** 자동 시험(`crates/hbs_cli/tests/fx_gen/`)은 그 프로젝트를 시험의 임시 폴더로 복사한다. 그다음 실제 `hbs.exe`로 파일×프로필 표의 `fmt --check`, `check`, `plan`, `run --simulated`, `export --format junit|csv`를 돈다. 종료 코드와 판정 줄, 내보낸 행의 핵심 칸(테스트, 판정, DUT 프로필)을 손 기대와 대조한다.
- **변형.** 같은 시험이 사본에서 프로필 하나를 지우고, 하나를 더하고, 공통 그룹을 고친 뒤 다시 돈다. 그렇게 D-19~D-23의 기대를 지킨다.
- **아직 안 되는 것.** 코드 명령(`host_only`)이나 음수 한계처럼 FX-ENG2 몫이라 아직 안 되는 것은, 지금 동작을 기대로 적는다. 그 칸의 주석에 FX-ENG2가 바꿀 것이라고 적는다.

## 범위

- 범위 파일의 경로다.
- `hbs_cli`에서는 적재기(`loader.rs`, `loader_cases.rs`), `check.rs`, 새 시험 폴더 `tests/fx_gen/`만이다. `mod fx_gen;` 줄은 `tests/hbs_cli.rs`의 `mod exit;` 줄 바로 뒤에 둔다. 앞 줄과 붙지 않게 한다.
- `hbs_cli`의 `output.rs`, `run.rs`, `run_inputs.rs`, `engine_control.rs`, `load_text.rs`와 `hbs_engine`, `hbs_record`, `hbs_wire`, `hbs_run_store`는 같은 때 FX-STOP이 고친다. 고치지 않는다.
- `hbs_workspace`와 화면은 FX-UI1b가 고치는 중이다. 같은 판단의 작업공간 몫(앱의 「DUT 프로필과 벤치」 층, 완성, 벤치 파일의 남은 프로필 이름 GEN-X-05)은 그 뒤의 FX-GEN-W가 한다. 이 꾸러미가 바꾼 공개 표면 때문에 `hbs_workspace`의 컴파일이 깨지면 그 자리를 보고한다. 가능하면 더하기만 한다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 회귀 fixture 시험이 핵심 gate에서 돈다.
2. 판단마다 그 기대를 지키는 칸이 표에 있다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-GEN\report.md`
