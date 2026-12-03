# LOAD-6 hbs_cli의 같은 꼴로 남은 실시간 시험 (구현 에이전트, n5)

- **worktree.** `D:\hbstudio-wt\n5`, 가지 `pkg/LOAD-6`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙, 공용 PC의 부하 규칙(J122)을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\n5`이다.**
- **원천.** LOAD-5 보고(`packages\LOAD-5\report.md`)의 「같은 꼴로 남았지만 목록에 없어 고치지 않은 것」과 판정 J175. 본보기는 그 보고의 고침들이다(`! ready`, patient 드라이버, 재시작 띄우기를 막기, `session::run_paced`).
- **대상.**
  1. `safety.rs`의 `heartbeat_loss_after_an_unconfirmed_energized_run_…`: 재시작 프로세스의 시작이 5 s 사다리에 걸린다.
  2. `scenarios::peer`의 다른 `SHORT` 사례(`a_request_that_ends_the_session_and_gets_no_reply…` 등): 인사와 앞 요청이 2 s 안에 끝나야 한다.
  3. `bench_run`의 다른 `case.driver()` 사용자: 데모 팩의 200 ms 교환 기한에 묶인 것.
  4. 위를 찾는 동안 만난 같은 꼴(시험이 실시간 기한에 기대는 것). 무엇을 고쳤고 무엇을 두었는지 표로 적는다.
- **목표와 금지.** LOAD-5와 같다: 원인을 가르고 결정적으로 고친다. sleep 없음, 시험이 보던 성질은 약하게 하지 않음, 제품의 기한·상수·계약은 그대로(바꿔야 하면 멈추고 보고). 200 ms나 1 s 자체가 그 사례의 뜻인 시험은 그대로 둔다.
- **확인.** 부하 아래(Idle, burner 8 이하, 10분 이하)에서 옛 코드와 새 코드의 실패 수, 변이. 핵심 gate PASS.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT LOAD-6 <커밋> gate=PASS|FAIL`.
