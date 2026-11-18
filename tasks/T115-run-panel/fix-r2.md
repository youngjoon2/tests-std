# T115 r2 수정 전달(rebase만)
- task: T115-run-panel | round: 2 | based_on: report-r1.md
- rebase: **필요하다.** 브랜치 `task/T115-run-panel`을 main 7d7214abfbf7567f4ec5c3df61f9b4e0704f0c4c 위로 rebase한다. 이 회차는 보고한 커밋을 다시 써도 된다(`AGENTS.md` 6절).
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체(r1 diff 읽기를 먼저 시작하고 r2로 판정한다)
- 지시서: `brief.md` 그대로다.

## 까닭

r1 뒤에 T113(AI 대화 패널 1부)이 main에 들어왔다. T113도 워크스페이스 members에 새 패키지(`hbs_view_conversation`)를 같은 자리에 더해서, r1 커밋을 새 main에 얹으면 `Cargo.toml`이 충돌한다(매니저가 `git merge-tree`로 확인. `Cargo.lock`은 자동으로 합쳐지지만 다시 만든다). 그 밖의 파일은 충돌하지 않는다. 결함 전달이 아니다.

## 제약

- 충돌을 풀 때 두 새 패키지 줄을 모두 남긴다.
- `Cargo.lock`은 손으로 합치지 않는다. main의 lock에서 시작해 cargo가 이 작업의 새 패키지 항목만 더하게 한다. 외부 패키지의 판이 바뀌면 안 된다.
- 이 회차에서 다른 변경은 하지 않는다. 수정 가능 경로와 보호 경로는 `brief.md` 그대로다.
- rebase하면 새 main의 `ops\env.ps1`(CPU 묶음 없음)을 쓴다. gate는 `tools\gate.ps1` 그대로(`-j 2`)이고, gate 밖에서 직접 돌리는 cargo도 `-j 2`다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T115-run-panel\report-r2.md(형식은 r1과 같다). rebase 전후 커밋, 충돌한 파일과 푼 방법, lock 차이(새 패키지 항목만인지)를 적는다.
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T115-run-panel\brief.md -ChangeBase 7d7214abfbf7567f4ec5c3df61f9b4e0704f0c4c`. `-ChangeBase`를 빼면 gate가 지시서의 base(298fc41)부터 변경을 세서, 그사이 main에 들어온 다른 작업의 경로를 범위 밖으로 잡는다(`workflow.md` 5.3).
- 창의 마지막 줄: `REPORT T115 r2 <커밋> gate=PASS|FAIL`