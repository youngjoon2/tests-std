# KEY-G3 별도 안전 검토 (Fable 5.2, g1)

- **너.** 검토 에이전트다(`AGENTS.md` 9절). KEY-G3은 편집기·찾기 막대·완성의 키를 유효 표로 옮긴다. 키트의 키 처리와 등록 차례가 바뀌고 잠긴 안전 키가 닿으므로 안전 렌즈로 본다(ADR 0065).
- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/KEY-G3`, 커밋 `8bd21c5e25fc1e23aff9e58bd0f8fcc7ca3091ba`. 변경은 `git -C D:\hbstudio-wt\g1 diff 5ee40f06a097c1b4736508b2f579695ea56885ab...8bd21c5e25fc1e23aff9e58bd0f8fcc7ca3091ba`다.
- **읽을 것.** `packages\KEY-G3\brief.md`, `scope.txt`, `report.md`(끝의 「안전 렌즈 검토가 볼 곳」), ADR 0064·0065, 계약 `docs\interfaces\hbs_keymap.md`, `KEY-C\review.md`, `KEY-G1\review.md`, `KEY-G2\review.md`.
- **볼 것.**
  1. 편집기 포커스, 찾기 막대의 두 칸, 완성·문맥 메뉴가 보일 때, chord 대기 중, 조합(IME) 중에 `ctrl-shift-f12`가 안전 동작을 정확히 한 번 돌리는가. 새 등록 차례(부품 보호 → 앱 묶음 → 조합 보호), 편집기 묶음의 `NoAction`, 문맥 정렬이 그 키를 삼키거나 늦추는 길이 있는가.
  2. 어떤 사용자 키 파일로도 편집기 동작이 잠긴 키를 얻거나, `키 없음` 동작이 키를 얻는 길이 있는가.
  3. 사용자 파일이 없을 때 편집기·찾기·완성의 동작이 KEY-G3 전과 같은가.
  4. 키 편집기가 보이는 충돌·가림과 실제 동작이 갈리는 곳이 있는가.
  5. 새 시험마다 잡는 변이 하나.
- **할 수 없는 것.** 고치지 않는다. cargo는 꼭 필요할 때만 그 worktree의 `.\tools\cargo.ps1`로 돌린다(매 호출 `Set-Location D:\hbstudio-wt\g1`과 `.\ops\env.ps1`). `D:\hbstudio`에는 쓰지 않는다. GUI, 실장비, 네트워크, Zed 코드는 쓰지 않는다.
- **보고.** `review.md` 형식으로 마지막 메시지에 낸다. 마지막 줄은 `REVIEW KEY-G3 8bd21c5e25fc1e23aff9e58bd0f8fcc7ca3091ba verdict=<판정>`이다.
