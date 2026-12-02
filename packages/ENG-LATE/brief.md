# ENG-LATE 늦은 안전 전용 재시작 결과 (구현 에이전트, n1)

- **worktree.** `D:\hbstudio-wt\n1`, 가지 `pkg/ENG-LATE`.
- **공통.** `D:\hbstudio-wt\coord\packages\P2\common.md`를 먼저 읽는다. 이 PC는 공용이다(J122, `ONB\common.md` 끝).
- **문제(J128).** 안전 전용 재시작의 사다리가 기한(5 s)으로 포기한 뒤 재시작 결과가 늦게 오면, 엔진이 `internal error: engine refused host input: no safe-only restart is pending`으로 답해 벤치 세션이 끝난다(`closed`, `detail` `invalid_request`). LOAD-2 보고(`packages\LOAD-2\report.md`)가 재현 방법을 적었다. 실장비의 느린 열기도 같은 길이다.
- **목표.**
  - 늦은 결과가 내부 오류로 세션을 끝내지 않는다.
  - 늦게 열린 어댑터는 그대로 두지 않는다. 안전 쪽으로 정리되고(닫기, 안전화의 차례는 계약에서 정한다), 그 사실이 출처와 함께 기록과 화면에 보인다. 대신 세우지 않는다: 포기한 사다리를 늦은 결과로 「성공」으로 바꾸지 않는다.
  - 가드는 그대로다. 실제 포트는 시험에서 쓰지 않는다(루프백 상대와 연습 세션).
- **이 꾸러미가 하는 일.** 계약 변경과 구현을 함께 한다.
  - `hbs_engine.md`의 사다리 표, 필요하면 `hbs_cli.md`, `hbs_wire.md`, `hbs_record.md`에 늦은 결과의 규칙(받는 쪽, 적는 자리, 늦게 열린 어댑터의 처리)을 적는다.
  - 구현하고, LOAD-2의 `close_later_connections`나 지연 상대로 결정적으로 시험한다(sleep 없음).
- **별도 검토.** 안전 경로다. 병합 전에 Fable 5.2가 안전 렌즈로 본다. 보고에 볼 곳을 적는다.
- **보고.** 마지막 줄은 `REPORT ENG-LATE <커밋> gate=PASS|FAIL`.