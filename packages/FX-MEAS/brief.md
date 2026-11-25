# FX-MEAS 측정을 싣는 내보내기와 역할이 대는 레일

## 문제

**GEN-R-17** (`packages/GEN-C/review-GEN-R.md`). 내보내기에 측정값, 한계, 단위가 없다.
- CSV 열은 `export_version,kind,source,rehearsal,file,line,id,title,verdict,reason,checks,verification`이고, 줄 단위가 아니라 테스트 단위 한 행이다.
- JUnit의 testcase도 판정과 이유뿐이다.
- 그래서 `let v = …`과 `expect main.current in 0.1 A .. 0.5 A`의 잰 값, 경계, 단위가 어디에도 없다.
- 생산 테스트나 추세 보기처럼 측정을 쓰는 외부 도구는 `run.jsonl`을 직접 해석해야 한다. 그 형식은 내부 계약에만 있다.

**GEN-V-09** (`review-GEN-V.md`). 공통 테스트가 보드의 레일을 이름 없이 가리킬 수 없다.
- 레일 이름이 보드마다 다르다(vbat, v5, v3). 그래서 레일 값을 프로필 변수로 겹쳐 적어야 한다.
- `$dut.rail.<이름>`만 있고, 역할이 대는 레일(`feeds`)을 따라 읽는 길이 없다(`hbs_bench.md` 18절).

## 목표

1. 내보내기에 새 형식이 하나 있다: 판정 줄과 측정 줄을 한 행씩 싣는 줄 단위 CSV.
   - 행마다 아래를 싣는다.
     - 테스트
     - 기록 줄 번호와 입력 사본의 줄
     - 종류: 판정 줄 / 측정
     - 판정
     - 잰 값
     - 단위
     - 출처와 원천
     - 경계: 최소, 최대, 그 출처(`rail.vbat.max` 같은 프로필 경로)
     - 표본 수
     - 시계와 시각
   - 기록에 없는 값은 비어 있다. 0으로 채우지 않는다.
   - 명령줄 `hbs export --format <새 이름>`과 결과 화면의 내보내기 메뉴 둘 다 같은 바이트를 쓴다(판정 97의 진입점 규칙).
2. 지금 형식(JUnit, CSV)의 바이트는 그대로다.
3. 테스트가 `$dut.role.<역할>.rail.<필드>`로 그 역할이 대는 레일의 값을 읽는다.
   - 필드는 지금 레일의 넷(`nominal`, `min`, `max`, `max_current`)이다.
   - 역할에 `feeds`가 없으면 `Missing`이다. 역할이 없으면 지금의 `NotAValue` 규칙을 따른다.
   - 완성(`values()`)에도 이 경로가 나온다.
4. 회귀 fixture의 공통 테스트가 레일 변수(`tp_lo` 같은 것) 대신 이 경로를 쓸 수 있다. 다섯 보드 모두 시험으로 본다.

5. 정리 하나(판정 「FX-CLEAN의 요청에 대한 판정」 1): `hbs_plan`이 `LocalizedText`를 다시 내보내는 예외를 지운다. `hbs_knowledge_mcp`의 `[dependencies]`에 `hbs_schema`(워크스페이스 의존, 계층이 허용)를 더하고 그 타입을 `hbs_schema`에서 부른다. `hbs_plan.md` 2절의 예외 문장도 지운다.

## 판단 (주도 세션)

1. **새 형식, 새 판.**
   - 줄 단위 CSV는 새 내보내기 형식이다. 머리 행과 `export_version` 열을 둔다.
   - 손 기준 출력을 손으로 쓴다(공통 규칙 2.5). 시험 대상 코드가 낸 바이트를 기준으로 삼지 않는다.
2. **기록이 아는 것만.**
   - 측정 줄의 값, 단위, 출처, 경계는 기록 줄에 있는 것만 옮긴다. 기록에 없는 것은 계획이나 프로필에서 다시 계산하지 않는다.
   - 경계의 출처가 기록에 없으면 빈 칸이다.
3. **간접 참조는 값 경로 하나.** `$dut`의 새 경로는 `hbs_bench`의 `value_at`·`values` 넓힘이다. 새 문법(함수, 식)을 넣지 않는다.

## 필독

- `AGENTS.md`(경로는 절대 경로만. PowerShell의 .NET 호출은 현재 폴더가 main일 수 있다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- 설계 6.3, 6.4절
- `docs/interfaces/hbs_record.md`(내보내기), `hbs_cli.md`(`export`), `hbs_bench.md` 15·18절, `hbs_plan.md`(`$dut` 값), `hbs_view_results.md`(내보내기 메뉴), `hbstudio.md`
- `docs/spec/scenario-and-export.md`
- `packages/FX-RES/report.md`(결과 화면의 내보내기), `packages/FX-GEN/report.md`(회귀 fixture)

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-CONF(n2)가 `hbs_bench`의 기술 파일(32절)과 `hbs_plan`의 형식·타입 검사를, FX-SAFE(g1)가 벤치와 안전 길을 고친다. 이 꾸러미는 `hbs_bench`의 `$dut` 값(18절)과 `hbs_plan`의 그 경로, 내보내기만 고친다.
- `fixtures/README.md`는 고치지 않는다(공통 규칙 3절).
- `hbstudio`의 새 시험이 필요하면 `tests/fx_meas/` 아래에 둔다. `mod fx_meas;` 줄은 `tests/hbstudio.rs`의 `mod fx_lane;` 줄 바로 앞에 둔다.
- 새 명령줄 시험은 `crates/hbs_cli/tests/fx_meas/` 아래에 둔다. `mod fx_meas;` 줄은 `tests/hbs_cli.rs`의 `mod fx_gen;` 줄 바로 앞에 둔다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 손으로 쓴 기준 기록(측정·한계가 든 것 하나 이상, 판 1과 판 3)의 새 형식 출력이 손으로 쓴 기준과 바이트로 같다.
2. 실제 `hbs.exe export`와 결과 화면의 내보내기가 같은 바이트를 쓴다.
3. `$dut.role.<역할>.rail.<필드>` 시험이 있다: 값, `feeds` 없음, 역할 없음, 완성.
4. 회귀 fixture의 다섯 보드가 레일 경로를 쓴 공통 테스트로 손 기대대로 돈다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-MEAS\report.md`
