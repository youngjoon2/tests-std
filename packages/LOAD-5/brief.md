# LOAD-5 hbs_cli의 부하에 흔들리는 시험들 (구현 에이전트, n5)

- **worktree.** `D:\hbstudio-wt\n5`, 가지 `pkg/LOAD-5`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙, 공용 PC의 부하 규칙(J122: Idle 우선순위, burner 8 이하, 10분 이하)을 따른다.
- **매 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\n5`다.** 두 에이전트가 첫 cargo를 `D:\hbstudio`에서 띄운 일이 있었다(J172·J173).
- **본보기.** LOAD, LOAD-2, LOAD-4N의 보고(`packages\LOAD\report.md`, `packages\LOAD-2\report.md`, `packages\LOAD-4N\report.md`).
- **문제.** 아래 시험들이 다른 빌드와 겹친 gate에서 떨어지고, 따로 돌리면 통과한다.
  1. `peer::tests::what_a_simulator_writes_…`(LOAD-4N이 남긴 것)
  2. `bench::rehearsal`의 셋(LOAD-4N이 남긴 것. 이름은 그 모듈의 시험에서 찾는다)
  3. 판정 J165의 다섯: `bench_run::interactive::a_wrong_safety_readback_refuses_to_close_and_keeps_the_outgoing_channel_unknown`, `bench_run::interactive::debug_faults::failed_bench_check_expires_without_operator_input`, `bench_run::interactive::opening::a_competing_connect_preserves_the_first_owners_lock_and_device`, `bench_run::interactive::protection::malformed_protection_and_watchdog_readback_frames_cannot_authorize_the_resident_bench`, `scenarios::peer::an_open_that_gets_no_reply_is_open_failed_and_nothing_follows`. 거부 글은 `absolute exchange deadline`(교환 기한)이었다(`D:\hbstudio\target\lead\main-keyg2-full.log`에 실패 원문이 있다. 읽기만).
- **목표.**
  - 시험마다 원인을 가른다: 시험의 가정(실시간 기한), 제품, 공유 상태.
  - 결정적으로 고친다. sleep을 쓰지 않고, 시험이 보던 성질은 약하게 하지 않는다(AGENTS.md 12절: 시간에 기대는 논리는 주입한 시계, 프로세스 시험은 사건으로 촉발).
  - 제품이 원인이면 제품을 고치되 계약은 바꾸지 않는다. 계약을 바꿔야 하면 멈추고 보고한다. 장비 안전의 기한(교환 기한, 감시)을 늘려서 통과시키지 않는다.
- **확인.** 부하 아래에서 여러 번 돌려 시험마다 옛 코드와 새 코드의 실패 횟수를 적는다. 고침을 되돌리면 실패하는지(변이) 적는다. 핵심 gate PASS.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT LOAD-5 <커밋> gate=PASS|FAIL`.
