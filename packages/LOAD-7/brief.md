# LOAD-7 팩 적합성 통합 시험의 부하 민감성 (구현 에이전트, n5)

- **worktree.** `D:\hbstudio-wt\n5`, 가지 `pkg/LOAD-7`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙, 공용 PC 부하 규칙(J122)을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\n5`이다.**
- **원천.** 판정 J181·J183, PKG-HINT-G 수정 회차 보고(`packages\PKG-HINT-G\report.md`). 본보기는 LOAD-5·LOAD-6 보고.
- **문제.** `hbs_cli` 통합 시험 `pack_commands::shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`(템플릿 아홉과 데모를 제품 드라이버와 독립 시뮬레이터로 적합성 시험)는 쉬는 PC에서 약 36 s, 다른 worktree의 시험·빌드와 겹치면 60~120 s이고 감독기 사례 한도 120 s에 걸려 실패한다. 템플릿 하나의 시간이 같은 바이너리에서 다섯 배 흔들린다.
- **목표.** 이 시험이 부하로 실패하지 않게 한다. 길(감독기에서 홀로 돌리기, 템플릿마다 사례로 나누기, 그 밖)은 네가 정한다. 시험이 보는 성질(템플릿 아홉과 데모가 모두 통과, 제품 드라이버와 독립 시뮬레이터)과 제품의 기한·상수는 바꾸지 않는다. 한도를 늘리는 것만으로 통과시키지 않는다. 같은 꼴의 다른 적합성 통합 시험이 있으면 함께 본다.
- **확인.** 부하 아래(Idle, burner 8 이하, 10분 이하)에서 옛 코드와 새 코드의 실패 수. 핵심 gate PASS.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT LOAD-7 <커밋> gate=PASS|FAIL`.
