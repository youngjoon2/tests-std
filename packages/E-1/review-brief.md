# E-1 별도 검토 (Fable 5.2, n1)

- **너.** 검토 에이전트다(`AGENTS.md` 9절). E-1은 gate의 `inputs`, `toolchain`, `paths`, `format` 단계를 Rust 네이티브 gate `hbs-gate.exe`로 옮기고 `gate.ps1`이 그것을 부르게 했다. gate는 모든 병합의 신뢰 근거이므로 별도 검토다(판정 J200의 5).
- **worktree.** `D:\hbstudio-wt\n1`, 가지 `pkg/E-1`, 커밋 `359801d7d2b3b43a1ac0024c6057fcb5183f89a8`. 변경은 `git -C D:\hbstudio-wt\n1 diff 8ad22ed87293180ff9265d2acbb59d4263c0fe68...359801d7d2b3b43a1ac0024c6057fcb5183f89a8`다.
- **읽을 것.** `packages\E-1\brief.md`, `scope.txt`, `report.md`(「리드에게 요청」 1의 볼 곳), ADR 0069, `tools/README.md`의 단계 표와 「Where each stage runs」, 판정 J200·J203(`packages\IMP\plan.md`).
- **볼 것.**
  1. 옮긴 네 단계가 옛 `gate.ps1`이 거부하던 것을 모두 거부하는가(범위 밖 경로, 보호 경로, 범위 파일 오류, base가 조상이 아님, 형식, LF·ASCII·CRLF 규칙, catch 절). 옛 구현보다 느슨해진 곳이 있는가(거짓 PASS의 길).
  2. 넘김 파일: 남은 `gate.ps1` 단계가 받는 값(바뀐 경로, 범위, 크레이트, vendor 아래 경로)이 옛 구현과 같은가. 파일이 낡거나 다른 실행의 것일 때, 비거나 잘렸을 때의 동작. 쓰고 읽고 지우는 차례의 경합.
  3. 신뢰 사본: 정책·훑개·catch 스크립트·`hbs-gate.exe`가 꾸러미 트리(`-Tree`)가 아니라 gate를 돌린 저장소의 것인가. 꾸러미가 `crates/hbs_gate`를 고친 경우에도 main 사본 gate가 main의 `hbs-gate.exe`를 쓰는가.
  4. 끝 줄과 끝 코드: PASS는 열한 단계가 모두 돈 뒤에만 나오는가. INCOMPLETE·REFUSED·FAIL이 PASS로 읽힐 길이 없는가.
  5. catch 절 확인을 PowerShell로 띄우는 것: 돌지 못할 때 까닭 있는 FAIL이고 건너뛰지 않는가.
  6. 새 시험마다 잡는 변이 하나. 두 진입점의 같은 FAIL 줄 비교가 실제로 같은 결함 트리에서 도는가.
- **할 수 없는 것.** 고치지 않는다. cargo와 gate는 꼭 필요할 때만 그 worktree에서(매 호출 `Set-Location D:\hbstudio-wt\n1`과 `.\ops\env.ps1`). `D:\hbstudio`에는 쓰지 않는다. GUI, 실장비, 네트워크는 쓰지 않는다.
- **보고.** `review.md` 형식으로 마지막 메시지에 낸다. 마지막 줄은 `REVIEW E-1 359801d7d2b3b43a1ac0024c6057fcb5183f89a8 verdict=<판정>`이다.
