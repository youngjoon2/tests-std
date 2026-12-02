# SUITE-N2 실행 묶음의 명령줄과 여러 기록의 내보내기 (구현 에이전트, n4)

- **worktree.** `D:\hbstudio-wt\n4`, 가지 `pkg/SUITE-N2`.
- **공통.** `D:\hbstudio-wt\coord\packages\P2\common.md`를 먼저 읽는다. 이 PC는 공용이다(J122, `ONB\common.md` 끝).
- **설계와 계약.** ADR 0058, `packages\DRAFT\DRAFT-2.md` 2절, 계약에서 `SUITE-N2`라고 적힌 곳 전부(`hbs_cli.md`, `hbs_record.md`, `hbs_files.md` 등). SUITE-N1(main에 병합됨)의 보고 `packages\SUITE-N1\report-1.md`의 「남은 것」.
- **이 꾸러미가 하는 일.**
  - 명령줄 `hbs run --suite <파일> (--simulated | --bench …) --out`, `hbs check --suite`, `hbs plan --suite`(계획 글에 묶음 범위).
  - 사용법 오류: `--suite`와 파일 인자·`--tag`·`--test`를 함께 주면 거부한다. 묶음이 `duts`를 선언했는데 `--dut`도 주면 거부한다.
  - `FileKind::Suite`와 탐색, 무인 허가의 다이제스트에 묶음 파일의 닫힘.
  - `hbs export`가 실행 폴더 여럿을 받아 JUnit 한 파일로 낸다(계약이 정한 꼴).
  - 디버그 색인, 들여다보기의 `HeldBy`, 투영과 영향이 묶음 범위를 아는 것은 계약이 SUITE-N2에 맡긴 것만 한다. 맡기지 않은 것은 보고한다.
- **수용 기준.** DRAFT-2 2.6의 SUITE-N2와 계약의 시험 절. 실제 `hbs.exe`로 손 fixture `fixtures\s11\suites\`의 묶음을 돌려 손 기록과 같게 나온다. 사용법 오류는 저마다의 글과 종료 코드다. 핵심 gate PASS.
- **별도 검토 없음.** 엔진과 기록의 몫은 SUITE-N1이 검토받았다.
- **보고.** 마지막 줄은 `REPORT SUITE-N2 <커밋> gate=PASS|FAIL`.