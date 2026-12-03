# REV-DBG-N 별도 검토 (Fable 5.2, n4)

- **너.** 검토 에이전트다(`AGENTS.md` 9절). REV-DBG-N은 RSP 디버거 팩의 가상 타깃 적합성 상대, gdb 드라이버의 적합성 터널과 「잃은 대응 뒤의 disconnect」, `hbs pack test`의 투영이다. 장비 안전과 프로토콜에 닿으므로 별도 검토다(ADR 0026).
- **worktree.** `D:\hbstudio-wt\n4`, 가지 `pkg/REV-DBG-N`, 커밋 `d77669b1b92bb2be4fa94220667437b76963cf45`. 변경은 `git -C D:\hbstudio-wt\n4 diff 8b624e56c977329fa659922742ff2c83bbe28615...d77669b1b92bb2be4fa94220667437b76963cf45`다.
- **읽을 것.** `packages\REV-DBG-N\brief.md`, `scope.txt`, `report.md`(「별도 검토가 볼 곳」 1~7), ADR 0068, 계약 `conformance.md`의 「RSP 가상 타깃 상대」, `hbs_driver_gdb.md`, `hbs_bench.md` 36절, `hbs_link.md`, `quality-rules.md` 7장(가드)과 HB-27, `packages\REV-DBG-C\report.md`.
- **볼 것.**
  1. 잃은 대응 뒤의 disconnect: 정지를 확인하지 못한 세션(continue 뒤, 모르는 상태)에서 `D`를 쓰는 길이 있는가. 제품 TCP 경로에서 터널 주소가 지어질 수 있는가. 새 상수 둘(`TUNNEL_SAFE_REPLY`, `ANSWER_MARGIN`)이 제품 경로에 닿는가.
  2. 가상 타깃의 독립성: 드라이버 코덱이나 `debugger_layout`을 부르거나 같은 표를 나눠 쓰는가.
  3. 잘못된 답과 재송신 판정이 붙잡은 답에서만 지어지는가. 거짓 통과(틀린 드라이버가 `자기 시뮬레이션과 일치`를 얻는 길)가 있는가.
  4. EOF 뒤의 관찰과 콘솔 출력 장벽(결정 1)이 판정을 흐리거나 숨은 상태를 만드는가.
  5. `[given]` 값이 장비 기본값이나 벤치로 새는가. 검증 수준이 실장비 쪽으로 올라가는 길이 있는가.
  6. 정직성 낱말, 거부 글이 이름에서 까닭을 짓는가.
  7. 새 시험마다 잡는 변이 하나.
- **할 수 없는 것.** 고치지 않는다. cargo는 꼭 필요할 때만 그 worktree의 `.\tools\cargo.ps1`로(매 호출 `Set-Location D:\hbstudio-wt\n4`와 `.\ops\env.ps1`). `D:\hbstudio`에는 쓰지 않는다. GUI, 실장비, 네트워크, GPL 소스(GDB, gdbserver)는 쓰지 않는다.
- **보고.** `review.md` 형식으로 마지막 메시지에 낸다. 마지막 줄은 `REVIEW REV-DBG-N d77669b1b92bb2be4fa94220667437b76963cf45 verdict=<판정>`이다.
