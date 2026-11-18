# T113 r2 수정 전달(rebase만)
- task: T113-conversation-panel | round: 2 | based_on: report-r1.md
- rebase: **필요하다.** 브랜치 `task/T113-conversation-panel`을 main 298fc41090bcfd9f28e0ca3d4b52f8105cd19e23 위로 rebase한다. 이 회차는 보고한 커밋을 다시 써도 된다(`AGENTS.md` 6절).
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체(r1 리뷰가 진행 중이고 r2에 이어진다)
- 지시서: `brief.md` 그대로다.

## 까닭

r1 뒤에 T114(C2 연결 화면)가 main에 들어왔다. T114도 워크스페이스 members와 `Cargo.lock`에 새 패키지(`hbs_view_connection`)를 더했다. 그래서 r1 커밋을 새 main에 얹으면 `Cargo.toml`과 `Cargo.lock`이 충돌한다(매니저가 `git merge-tree`로 확인). 그 밖의 파일은 충돌하지 않는다. 결함 전달이 아니다. r1 리뷰는 reviewer-hbstudio-3이 이어서 하고, 결함이 있으면 따로 전달한다.

## 제약

- 충돌을 풀 때 두 새 패키지 줄을 모두 남긴다.
- `Cargo.lock`은 손으로 합치지 않는다. main의 lock에서 시작해 cargo가 이 작업의 새 패키지 항목만 더하게 한다. 외부 패키지의 판이 바뀌면 안 된다.
- 이 회차에서 다른 변경은 하지 않는다. 수정 가능 경로와 보호 경로는 `brief.md` 그대로다.
- 이 PC의 CPU 둘 묶음은 2026-11-19에 풀렸다. rebase하면 새 main의 `ops\env.ps1`을 쓴다. 메모리 규칙은 그대로다. gate는 `tools\gate.ps1` 그대로(`-j 2`)이고, gate 밖에서 직접 돌리는 cargo도 `-j 2`다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T113-conversation-panel\report-r2.md(형식은 r1과 같다). rebase 전후 커밋, 충돌한 파일과 푼 방법, lock 차이(새 패키지 항목만인지)를 적는다.
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T113-conversation-panel\brief.md -ChangeBase 298fc41090bcfd9f28e0ca3d4b52f8105cd19e23`. `-ChangeBase`를 빼면 gate는 지시서의 base(5e28e15)부터 변경을 세서, 그사이 main에 들어온 다른 작업의 경로를 범위 밖으로 잡는다(`workflow.md` 5.3).
- 창의 마지막 줄: `REPORT T113 r2 <커밋> gate=PASS|FAIL`
