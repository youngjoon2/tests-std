# SUITE-G 실행 묶음의 화면 (구현 에이전트, g2)

- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/SUITE-G`. `D:\hbstudio-wt\coord\packages\P2\common.md`를 따른다. 이 PC는 공용이다(J122). GUI는 띄우지 않고 창 없는 시험만 쓴다.
- **설계와 계약.**
  - ADR 0058, `packages\DRAFT\DRAFT-2.md` 2절(2.6 SUITE-G)
  - 계약에서 `SUITE-G`라고 적힌 곳 전부
  - SUITE-N1·N2 보고(`packages\SUITE-N1\report-1.md`, `packages\SUITE-N2\report.md`)
  - LB-G 보고의 탐색기 몫(`packages\LB-G\report-1.md`. 같은 `rows.rs`를 고쳤다)
- **이 꾸러미가 하는 일.**
  - **탐색기.** `*.suite.toml`(`FileKind::Suite`)을 보이고 연다. 묶음 파일의 진단을 보인다.
  - **실행 설정의 「무엇을」.** 묶음을 고를 수 있다. 엔진 제어의 시작이 `suite`를 싣는다. 묶음과 테스트 파일·거르기를 함께 고를 수 없는 규칙은 명령줄(SUITE-N2)과 같다.
  - **결과 패널.** 묶음 실행의 결과를 항목(entry)별로 묶어 보인다. `미평가(묶음 중단)`, `오류(묶음 준비 실패)`, 묶음 범위의 준비·정리 줄도 보인다.
  - **무인 허가와 AI 조작.** 계약이 정한 몫이 있으면 한다. 정하지 않았으면 보고한다.
- **수용 기준.**
  - DRAFT-2 2.6 SUITE-G와 계약의 시험 절을 창 없는 시험으로 본다. 손 fixture `fixtures\s11\suites\`를 쓴다.
  - 화면 낱말은 `ux.md` 3절의 고정 어휘만 쓴다.
  - 눈으로 볼 것은 「소유자 확인 필요」로 보고한다.
  - 핵심 gate PASS.
- **보고.** 마지막 줄은 `REPORT SUITE-G <커밋> gate=PASS|FAIL`.