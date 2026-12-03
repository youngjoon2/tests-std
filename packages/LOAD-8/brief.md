# LOAD-8 hbstudio 화면 시험의 부하 경합 (구현 에이전트, g1)

- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/LOAD-8`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙, 공용 PC 부하 규칙(J122)을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\g1`이다.**
- **원천.** 판정 J184, LOAD-3 보고(`packages\LOAD-3\report.md`의 「같은 위험이 남은 시험」), MON-FIX 보고(그 시험들의 화면 몫 분석). 본보기는 LOAD-3·LOAD-5·LOAD-6.
- **문제.** `hbstudio` 시험 `fx_brk::debug::a_breakpoint_removed_in_the_list_is_gone_from_the_run`이 다른 빌드와 겹친 전체 gate에서 거터 표시 `Unavailable`≠`Breakpoint`(`tests\fx_brk\debug.rs` 198행)로 떨어졌고 따로 돌리면 통과한다. LOAD-3이 같은 위험으로 남긴 시험들: `fx_brk/debug`, `fx_live`, `fx_replay/run`, `fx_start`, `aic_f/facts`(그리고 `fx_ask2`는 따로 판단).
- **목표.** 원인을 시험마다 가르고(시험이 실시간·백그라운드 작업의 끝을 가정함, 제품의 경합, 공유 상태), 결정적으로 고친다. sleep 없음, 사건으로 촉발(gpui 시험 시계, `run_until_parked`, 상태 발행), 시험이 보던 성질은 약하게 하지 않는다. 제품이 원인이면 제품을 고치되 계약은 바꾸지 않는다(바꿔야 하면 멈추고 보고).
- **확인.** 부하 아래(Idle, burner 8 이하, 10분 이하)에서 옛 코드와 새 코드의 실패 수, 변이. 핵심 gate PASS.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT LOAD-8 <커밋> gate=PASS|FAIL`.
