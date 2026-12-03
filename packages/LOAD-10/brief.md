# LOAD-10 남은 실시간 실패 셋 (구현 에이전트, n4)

- **worktree.** `D:\hbstudio-wt\n4`, 가지 `pkg/LOAD-10`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙, 공용 PC 부하 규칙(J122)을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\n4`이다.**
- **원천.** 판정 J196, LOAD-9 보고의 「사례 한도가 아닌 실시간 실패」(`packages\LOAD-9\report.md`). 본보기는 LOAD-5~9.
- **대상.**
  1. `hbs_driver_gdb` `native::a_cut_reply_on_tcp_ends_unknown_with_its_bytes_before_the_deadline`(REV-DBG-N의 새 시험): 부하에서 20~30% 실패(`device callback returned after its deadline`). 드라이버의 답(기한 100 ms 전, `ANSWER_MARGIN`)과 어댑터의 기한 답이 경주한다. 시험이 무엇을 보장해야 하는지(제품 계약: 드라이버가 기한 전에 원문과 함께 답함)를 실시간 경주 없이 보게 고친다. 제품의 기한·여유 상수를 바꾸는 것이 맞다고 보면 멈추고 근거와 함께 보고한다(계약 변경은 주도 세션이 정한다).
  2. `hbs_driver_std` 터널 사례(`scpi_…`, slcan BEL 사례, `actual_loopback_…`)의 팩 `reply_timeout`(200~250 ms) 꼴: LOAD-6의 patient 사본으로 다룰 수 있는 것은 다루고, 기한이 사례의 뜻인 것은 둔다.
  3. `hbs_cli` `bench_run::interactive::callback_faults`의 외부 명령 기한 5 s 꼴.
- **목표와 금지.** 원인을 가르고 결정적으로 고친다. sleep 없음, 시험의 성질은 약하게 하지 않음, 제품 상수·계약은 그대로(바꿔야 하면 멈추고 보고).
- **확인.** 부하 아래(Idle, burner 8 이하, 10분 이하)에서 옛 코드와 새 코드의 실패 수. 핵심 gate PASS. gate는 끝날 때까지 기다린 뒤 보고한다.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT LOAD-10 <커밋> gate=PASS|FAIL`.
