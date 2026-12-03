# PKG-HINT-G 수정 회차 1 (판정 J181)

- reviewed_commit: 4e65bf5e4c3b65706b2664f7702083fbbd292768
- **F1 [주요] 시험 하나가 한도 안에 끝나지 않는다.** `hbs_cli` 통합 시험 `pack_commands::shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`가 이 커밋의 트리(`D:\hbstudio-wt\g1`)에서 감독기의 사례 한도 120 s에 걸려 실패한다(main 사본 gate 한 번, 같은 worktree에서 그 시험만 따로 한 번: `finished in 120.25s`, worker가 한도까지 돌고 있었음). 같은 시험이 main(d7f66696)에서는 따로 돌려 73 s에 통과한다. 기대: 이 꾸러미의 변경 뒤에도 그 시험이 main과 같은 결과와 비슷한 시간으로 통과한다. 원인을 찾아 고치고, 시험의 한도나 성질을 바꿔 통과시키지 않는다. 네 gate가 통과한 까닭도 보고에 적는다.
- 같은 worktree와 가지에 커밋을 더한다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\g1`이다.** 핵심 gate를 다시 통과시키고 보고를 「수정 회차 1」로 쓴다. 마지막 줄은 `REPORT PKG-HINT-G <커밋> gate=PASS|FAIL`.
