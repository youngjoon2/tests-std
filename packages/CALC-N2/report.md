# CALC-N2 보고 (1회차, blocked)
- branch: pkg/CALC-N2 | commit: e96d848a7b2da1696af1892ca6f49bc461ef8de3 | gate: PASS(핵심, 자체 시험 590). 막힘: 앱 폴더

> 주도 세션이 옮김(요약).

- **한 일.**
  - `hbs_cmd_calc`: 묶음 D, 명령 열둘, 까닭 여덟, 십진 계산, `regex` 1.13.1. 켠 기능은 `std`, `unicode-perl`, `unicode-case`다. `perf`와 속성 표는 껐다.
  - `packs/calc`는 fixture와 같은 바이트다.
  - 제품 확인 표 `PRODUCT_PROGRAM_PACKS`는 프로그램을 뺀 선언 다이제스트로 확인한다.
  - `hbs pack test`에 손 계산 벡터를 넣었다. 형식 벡터의 인자는 첫 `outputs` 사례의 인자를 쓴다.
  - 시험 설치에는 std만 둔다. calc는 `calc_pack`이 넣는다.
- **근거.** 형식 벡터 12와 손 벡터 31을 통과했다. 까닭 여덟, 기준 기록과 대화록이 바이트 그대로 맞는다. EOF에는 종료 0이다.
- **받기 단계는 필요 없었다.** regex 셋은 이미 vendor에 있었다.
- **막힘.** 앱 폴더에 `hbs-cmd-calc.exe`를 넣으려면 `ops/build-app.cmd`와 `tools/test-gate.ps1`이 필요하다. 둘 다 범위 밖이었다.
- **요청.**
  - 앱 폴더의 범위
  - 제품 확인 길의 승인
  - 결정 4·5·7의 추인
  - `hbstudio` `fx_ask2`의 판 4 손 기록
  - 범위 밖 문서 셋: `interfaces.md` 168, 설계 11장 31, `tools/README.md` 477

REPORT CALC-N2 e96d848a7b2da1696af1892ca6f49bc461ef8de3 gate=FAIL
