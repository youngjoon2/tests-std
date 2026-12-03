# LOAD-9 N 크레이트의 사례 한도가 짧은 프로세스 시험 (구현 에이전트, n5)

- **worktree.** `D:\hbstudio-wt\n5`, 가지 `pkg/LOAD-9`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙, 공용 PC 부하 규칙(J122)을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\n5`이다.**
- **원천.** 판정 J191(`hbs_driver_std` `runtime::five_shipped_packs_initialize_with_exact_bytes_and_reject_wrong_digest`가 부하에서 사례 한도 30 s에 걸림, 따로는 3.6 s), J193. 본보기는 LOAD-5·6·7 보고.
- **대상.** gpui 없는 크레이트(`hbs_driver_std`, `hbs_driver_gdb`, `hbs_driver_t32`, `hbs_simhost`, `hbs_link`, `hbs_transport`, `hbs_adapter`, `hbs_rpc`, `hbs_engine_client`, `hbs_cmd_calc`, `hbs_cli` 등)의 감독기 시험 가운데 사례 한도가 짧아(대략 60 s 이하) 부하에서 한도에 닿을 수 있는 것. J191의 시험부터. 목록을 표로 적고(한도, 쉬는 PC의 시간, 부하 아래 시간), 고친 것과 둔 것을 가른다.
- **목표와 금지.** LOAD-5~7과 같다: 원인을 가르고 결정적으로 고친다(일을 나누기, 혼자 돌기, 사건 촉발). 한도를 늘리는 것만으로 통과시키지 않는다. 제품의 기한·상수·계약은 그대로(바꿔야 하면 멈추고 보고).
- **확인.** 부하 아래(Idle, burner 8 이하, 10분 이하)에서 옛 코드와 새 코드의 실패 수. 핵심 gate PASS.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT LOAD-9 <커밋> gate=PASS|FAIL`.
