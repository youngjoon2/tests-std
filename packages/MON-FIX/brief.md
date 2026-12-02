# MON-FIX 모니터가 다음 실행으로 넘어갈 때의 옛 행 (구현 에이전트, g2)

- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/MON-FIX`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. 이 PC는 공용이다(J122).
- **원천.** 판정 J127(`packages\IMP\plan.md`), LOAD-3 보고의 「남은 것」(`packages\LOAD-3\report.md`).
- **결함(정직성 4·6).**
  - 상황: 같은 실행 id의 다음 실행으로 모니터가 넘어간다.
  - 관찰: 새 행이 지어질 때까지 다음 실행의 머리 아래에 끝난 실행의 값이 보인다.
  - 기대: 다음 실행의 머리 아래에는 그 실행의 값만 보인다. 아직 값이 없으면 없다고 보인다(0이나 앞 값이 아니다).
- **필독.** `docs\interfaces\hbs_view_monitor.md`, 모니터 모델의 계약(그 문서가 가리키는 `hbs_runs`/`hbs_station` 절), `docs\spec\ux.md` 3절(고정 어휘), 설계 10장의 모니터.
- **수용 기준.**
  1. 한 실행이 끝나고 같은 실행 id의 다음 실행이 시작된 프레임에서, 행이 다시 지어지기 전에도 모니터의 어느 행도 앞 실행의 값을 다음 실행의 것으로 보이지 않는다. 이를 사건 촉발(sleep 없음, 주입한 시계나 gpui 시험 시계)로 확인하는 시험이 있다. 그 시험은 고침을 되돌리면 실패한다.
  2. 같은 위험을 가진 다른 자리(LOAD-3이 든 `fx_brk/debug`, `fx_live`, `fx_replay/run`, `fx_start`, `aic_f/facts`의 화면 몫)가 같은 결함을 갖는지 확인하고, 가지면 같은 꾸러미에서 고친다. 갖지 않으면 근거를 보고에 적는다. 고칠 곳이 범위 밖(예: `crates/hbstudio`)이면 고치지 말고 보고한다.
  3. 계약 문서와 기능 사양서를 고친다. 핵심 gate PASS.
- **범위 밖.** 실행 엔진, 전송, 기록. 화면 배치.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT MON-FIX <커밋> gate=PASS|FAIL`.
