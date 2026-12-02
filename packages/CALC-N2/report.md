# CALC-N2 보고 (수정 회차 1)
- rev: 24 | package: CALC-N2 | status: done
- branch: pkg/CALC-N2 | commit: bf9c966225d30ab6e22fa1f30131d189d74fa02c | gate: PASS(핵심), 자체 시험 PASS(601)

> 주도 세션이 옮김(요약). 1회차는 `report-1.md`.

- **앱 폴더.** 두 빌드 스크립트가 `hbs_cmd_calc`를 짓고 `packs\calc\bin\hbs-cmd-calc.exe`에 넣는다.
  - gate가 스크립트의 목록을 코드 표 `PRODUCT_PROGRAM_PACKS`와 견준다.
  - third-party 뿌리에 calc를 더했다.
  - 자체 시험 사례 11개를 더했다.
  - 고지문은 README의 뿌리 줄만 바뀌었다.
- **문서.** `runtime.md` 6.3, 설명서, 기능 사양서, `interfaces.md` 168, 설계 11장, `tools/README.md`, `setup.md`, README를 고쳤다(크레이트 53개).
- **main 합침.** c0e76ddd(963e6bc4).
- **fx_ask2.** `hbstudio` 439개가 통과한다.
- **gate.** 핵심 gate PASS(1575), 자체 시험 PASS(601).

REPORT CALC-N2 bf9c966225d30ab6e22fa1f30131d189d74fa02c gate=PASS
