# T003 r2 수정 전달
- task: T003-acp-spike | round: 2 | based_on: review-r1.md
- rebase: 필요 없음

r1의 판정은 PASS다. 경미한 결함 하나가 남았다. 이 회차는 그 결함이 지금 이 PC에 남긴 위험만 없앤다. 코드 변경과 커밋은 없다.

## 반드시 고칠 결함

> F1 [경미] spikes/acp/prepare.ps1:33-36. 어긴 요구: 지시서 "사용자 설정 파일(Claude, Codex, npm) 수정을 하지 않는다", "전역 npm 설치 … 를 하지 않는다"의 취지. 지금 어긴 것은 아니고, 위험을 남긴다.
>
> 실패 방식: 준비 스크립트가 무시 폴더 `spikes\acp\downloads\codex\package\node_modules\@openai\codex`를 사용자가 설치한 Codex 패키지(`%APPDATA%\npm\node_modules\@openai\codex`. 개발자 세션이 쓰는 그 CLI다)를 가리키는 junction으로 만든다. `downloads`는 이 브랜치의 `.gitignore`로만 무시되므로, worktree가 다른 브랜치로 가면 untracked로 보인다. 그래서 치우게 되기 쉽다(BOARD의 메모와 같다). 이때 junction을 따라 들어가는 재귀 삭제를 쓰면 사용자의 Codex 설치 내용이 지워진다. Windows PowerShell 5.1의 `Remove-Item -Recurse`가 junction을 따라간다고 알려져 있다. 이 PC에서는 시험하지 않았다. README 67행 부근에 "junction 안에서 재귀 삭제나 npm install을 하지 않는다"는 경고가 있다. 그러나 경고만으로는 정리하는 쪽이 junction의 존재를 알기 어렵다.

이번 회차에서 다루는 것은 이 결함이 지금 남긴 상태다. T001 r2 보고서에 따르면 그 junction이 `D:\hbstudio-wt\dev-a\target\T003-local-artifacts\downloads\codex\package\node_modules\@openai\codex`에 남아 있다. 누군가 `target\`을 재귀 삭제하면 위와 같은 일이 일어난다.

끝났을 때 확인되어야 하는 것:

1. 그 junction이 더 이상 없다. worktree 안에 worktree 밖을 가리키는 junction이나 심볼릭 링크가 하나도 남아 있지 않다. 확인한 방법을 적는다.
2. junction의 대상이던 사용자의 Codex 설치는 그대로다. 없애기 전과 뒤에 그 설치 전체의 파일 경로, 크기, SHA-256을 비교해 보인다(T001 r2에서 한 것과 같은 수준).
3. 나머지 T003 로컬 자료(`runs`, `local-*.json`, 내려받은 어댑터)는 지워지지 않았다.

## 기각하거나 보류한 것과 이유

- `prepare.ps1`이 junction을 만드는 방식 자체의 변경은 보류한다. 바꾼 준비 절차를 확인하려면 실제 에이전트를 띄워야 하는데, 실제 에이전트를 띄우는 작업은 사용자 결정이 있기 전에는 배분하지 않는다. Copilot 관측을 다시 할 때 그 작업의 수용 기준으로 넣는다.

## 범위

- 위 junction을 없애고 확인하는 것만 한다. 소스, 스크립트, 문서를 고치지 않는다. 커밋하지 않는다. 브랜치는 지금 그대로 둔다.
- 실제 에이전트(Claude, Codex, Copilot과 그 어댑터)를 띄우지 않는다. `prepare.ps1`을 실행하지 않는다.
- 사용자의 설치 폴더는 읽기만 한다.
- 없애는 방법은 네가 정한다. junction의 대상 안으로 들어가는 재귀 동작을 쓰지 않는다는 조건을 지킨다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T003-acp-spike\report-r2.md (형식은 r1과 같다. 해당 없는 절은 "없음"이라고 쓴다)
- commit 칸에는 r1 커밋 `924e9fd59606e5262ce4828a45af9b21dc45dc2f`를 적는다. 이 회차에는 새 커밋이 없다.
- 창의 마지막 줄: `REPORT T003 r2 924e9fd59606e5262ce4828a45af9b21dc45dc2f gate=PASS|FAIL` (위 1~3의 결과로 적는다)
