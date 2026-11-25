# FX-ENG2 판정의 뜻, 가드, 정지의 이유

## 문제

전체 검토 FR과 범용성 검토 GEN에서 엔진이 판정하는 뜻이 설계 6.5~6.7절과 다른 곳이 나왔다. 가드와 무장의 규칙이 일반 팩 타입에 맞지 않는 곳도 있다. 판단은 `packages/FR/judgment.md` 4절과 8.1절이다.

## 지적과 판단

| 지적 | 판단 | 한 줄 |
|---|---|---|
| FR-FNA-4 | - | 판정 줄 없는 노드(`wait`, `repeat`, `for each`)의 오류가 기록에 아무 줄도 남기지 않아 테스트가 통과로 접힌다. `hbs_record.md`의 `NodeError` 행대로 남긴다 |
| FR-FNA-5 | D-2 | 벤치·연습의 창 판정이 시뮬레이션의 점 시각만 가정한다 |
| FR-FNA-10 | D-3 | 약한 출처나 모름 낱말의 표본 하나가 창 안 `expect`와 `wait until`을 끝낸다 |
| FR-FNA-9 | D-4 | 계획이 받아들인 `$이름`·`call` 원천을 엔진이 `wait until`, `watch`, 창에서 처리하지 못한다 |
| FR-FNA-11 | D-5 | 계획이 받아들인 바이트 `contains`, 주소의 차례·범위를 엔진이 언제나 견줄 수 없음으로 판정한다 |
| FR-FNA-25 | - | 코드 명령의 `let x = call …`과 `let y = $x`가 `let` 줄을 남기지 않는다 |
| GEN-X-10 | D-25 | 가드가 한계에 묶인 인자의 음수를 언제나 거부한다. DUT 한계가 `min`을 0보다 작게 명시했을 때만 받는다. 계획 쪽은 FX-GEN이 했다 |
| GEN-R-12 | D-26 | 무장의 하드웨어 보호와 워치독을 엔진이 그룹 이름 글자(`protection`, `watchdog`)로 알아본다. 뜻은 타입 파일의 선언에서 온다. std `supply`가 그 선언을 단다. 선언이 없는 같은 이름의 팩 그룹은 보통 그룹이고 무장 전체를 막지 않는다 |
| FX-STOP 요청 1 | D-1 | 정지가 끊은 판정 줄의 미평가 이유가 `earlier_error`다. 오류가 없었으므로 정직하지 않다. `hbs_schema::NotEvaluatedReason`에 `stopped`를 더하고 엔진이 그 이유로 쓴다 |
| FX-STOP 요청 2 | D-1을 넓힘 | "안전 상태로"(`SessionControl::Safety`), 제어 상실, 포트 상실로 끝난 실행도 남은 선택 테스트를 `not_run`으로 남긴다. 이유 철자를 더한다 |
| FX-GEN 요청 6의 D-25 몫 | - | `crates/hbs_cli/tests/fx_gen`의 `signed` 칸 기대를 바꾼다(칸 주석에 적혀 있다) |

## 목표

위 지적의 실패 방식이 더는 나오지 않는다. 판단대로 계약 문서가 바뀐다. 동결된 프로토콜 묶음과 기록 형식을 바꾸면 이 꾸러미가 그 범위의 계약 변경 꾸러미다(공통 규칙 2절의 5).

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 4절 D-1~D-5, 8.1절 D-25·D-26, 9절
- 지적 원문:
  - `FR-C\review-FNA.md`(FR-FNA-4, 5, 9, 10, 11, 25)
  - `GEN-X\review.md`(GEN-X-10), `GEN-C\review-GEN-R.md`(GEN-R-12)
  - `packages/FX-STOP/report.md`(요청 1·2), `packages/FX-GEN/report.md`(요청 6)
- 설계 3장(효과 등급, 그룹), 6.4~6.7절, 7장(가드와 한계, 무장, 기록), 8장
- `docs/interfaces/hbs_engine.md`(5.3, 5.6, 6.1, 15절, 16.25, 17절), `hbs_record.md`(기록 판 2), `hbs_plan.md`, `hbs_catalog.md`, `hbs_schema.md`

## 범위 밖

- 시뮬레이션의 코드 명령(D-8, FR-FNA-16)과 파생 읽기(FR-ALL-06, 07)는 다음 꾸러미 FX-ENG3이 한다. `tests/fx_gen`의 `code` 칸도 그때 바꾼다.
- 기록 머리의 절차 파일 목록과 뿌리 표시(FX-GEN2), 화면(G 차선).
- `hbs_cli`의 적재기·실행 쪽 파일. 이 꾸러미의 `hbs_cli` 범위는 `tests/fx_gen` 하나다.

## 수용 기준

공통 규칙 4절. D-2·D-3은 시뮬레이션의 점 시각과 벤치·연습의 실제 시각 모두에서 판정을 확인한다. 엔진 시험의 재생 상대나 연습 세션을 쓰고, 실장비와 sleep은 쓰지 않는다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-ENG2\report.md`
