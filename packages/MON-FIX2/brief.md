# MON-FIX2 같은 엔진 세션의 같은 실행 id 다음 실행 (구현 에이전트, g1)

- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/MON-FIX2`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\g1`이다.**
- **원천.** MON-FIX 보고의 「남은 것」(`packages\MON-FIX\report.md`), 판정 J166.
- **결함(정직성 4·6).** 한 엔진 세션 안에서 같은 실행 id의 다음 실행이 시작해 첫 배치를 보내기 전에는:
  1. 조립이 패널에 주는 실행의 사실(`RunFacts`: generation, run)이 끝난 실행의 것과 같아, 모니터 패널이 머리를 다음 실행의 상태(`실행 중`) 위에 끝난 실행의 값을 단다. `Assembly::monitor_run`의 계획 역할 캐시도 `(generation, engine_run)`이 키라 앞 실행의 계획 타입을 다시 쓸 수 있다.
  2. 실행 패널의 멈춤 들여다보기(`hbs_view_run` `inspection::monitor_of`)가 끝난 실행의 모니터를 찾아 그 역할 읽기와 콘솔을 다음 실행의 것으로 보인다(첫 줄 중단점 같은 때).
  - 기대: 다음 실행의 머리 아래, 다음 실행의 들여다보기에는 그 실행의 값만 보인다. 아직 값이 없으면 없다고 보인다.
- **필독.** MON-FIX 보고와 그 계약 절(`hbs_station.md`, `hbs_view_monitor.md`의 「MON-FIX」), `hbs_view_run.md`, `hbstudio.md`.
- **수용 기준.**
  1. 한 엔진 세션에서 같은 id의 다음 실행이 시작했고 첫 배치가 아직 없는 프레임에서, 모니터 패널과 실행 패널의 들여다보기 어디에도 앞 실행의 값이 다음 실행의 것으로 보이지 않는다. 이를 사건 촉발(sleep 없음)로 보는 시험이 있고, 고침을 되돌리면 실패한다.
  2. 계획 역할 캐시가 다음 실행의 계획을 쓴다(같은 시험이나 따로).
  3. 다른 엔진 세션의 경우(MON-FIX가 고친 것)는 그대로 통과한다.
  4. 계약 문서, 기능 사양서, 코드 지도. 핵심 gate PASS.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT MON-FIX2 <커밋> gate=PASS|FAIL`.
