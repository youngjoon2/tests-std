# KEY-G2 별도 안전 검토 (Fable 5.2, g1)

- **너.** 검토 에이전트다(`AGENTS.md` 9절). KEY-G2는 설정 창의 키 편집기다. 키 녹화와 키 파일 쓰기에 잠긴 안전 키가 닿으므로 안전 렌즈로 본다(J133).
- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/KEY-G2`, 커밋 `547fc6e4ba0f8f7456ea7eb6084f400d1b90546f`. 변경은 `git -C D:\hbstudio-wt\g1 diff ac3e79c9...547fc6e4`다.
- **읽을 것.** `packages\KEY-G2\brief.md`와 `report.md`(끝의 「안전 검토가 볼 곳」), ADR 0065, `KEY-C\review.md`, `KEY-G1\review.md`, 판정 J133·J149.
- **볼 것.**
  1. 녹화 중, [키로 찾기] 중, 물음이나 대화 상자가 떠 있을 때 `ctrl-shift-f12`가 안전 동작을 정확히 한 번 돌리는가. 가로채기가 그 키를 삼키거나 늦추는 길이 있는가.
  2. 키 파일 쓰기가 잠긴 키나 `키 없음` 동작에 묶는 행을 만들 수 있는가. 판정과 실제 쓰기가 갈리는 길(경합, 디스크 바뀜, 쓰는 중의 쓰기)이 있는가.
  3. 「모두 기본값으로」와 지우기가 사람의 확인 없이 일어나는 길이 있는가.
  4. 쓰기가 실패하거나 거절될 때 앞의 등록이 남고, 이유가 보이는가.
  5. 새 시험마다 잡는 변이 하나.
- **할 수 없는 것.** 고치지 않는다. cargo는 꼭 필요할 때만 그 worktree의 `.\tools\cargo.ps1`로 돌린다(매 호출 `Set-Location D:\hbstudio-wt\g1`과 `.\ops\env.ps1`). `D:\hbstudio`에는 쓰지 않는다. GUI, 실장비, 네트워크, Zed 코드는 쓰지 않는다.
- **보고.** `review.md` 형식으로 마지막 메시지에 낸다. 마지막 줄은 `REVIEW KEY-G2 547fc6e4ba0f8f7456ea7eb6084f400d1b90546f verdict=<판정>`이다.
