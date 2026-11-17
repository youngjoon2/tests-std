# T064 r4 rebase 전달
- task: T064-source-view | round: 4 | based_on: report-r3.md (리뷰 전. main과 충돌)
- rebase: main@73713b63fe575090ac196b953541717c3ab2b416 위로 rebase. 브랜치 `task/T064-source-view`의 r3 커밋(b99372f90d8615261ad39290184b23113c15e5ad)까지를 그 위로 옮긴다. 이 rebase는 이 파일이 허락한다(`AGENTS.md` 6절).

r3 보고 뒤 main에 T066(다이어그램 뷰, 새 패키지 `hbs_view_diagram`)과 T068(키트 콤보박스)이 들어왔다. 지금 main 위의 시험 병합이 `Cargo.toml`과 `Cargo.lock`에서 충돌한다. 그래서 리뷰 전에 rebase만 한다. 내용은 바꾸지 않는다.

## 범위

- 지시서(`D:\hbstudio-wt\coord\tasks\T064-source-view\brief-v2.md`)와 r3까지의 결정 그대로다. 수정 가능 경로와 보호 경로도 같다.
- rebase에서 충돌이 나면 손으로 합치지 않는다. `Cargo.toml`의 members는 양쪽 패키지를 모두 둔다. `Cargo.lock`은 다시 만든다. 새 기준과의 lock 차이는 이 작업이 더한 패키지(`hbs_view_source`)와 그것을 쓰는 항목뿐이어야 한다.
- rebase로 생기는 컴파일 오류나 시험 실패를 고치는 것은 이 회차에 들어간다. 그 밖의 변경은 하지 않는다. 고친 것이 있으면 보고서에 적는다.
- gate와 시험은 PowerShell에서 직접 돌린다. cargo는 자기 worktree 안에서 한 번에 하나만, `-j 4`로 돌린다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T064-source-view\report-r4.md (형식: docs\process\workflow.md 5.2)
- rebase 전과 후의 커밋, lock 차이의 요약, rebase로 고친 것(없으면 없다고)을 적는다.
- 검증: gate. rebase한 뒤에는 바뀐 경로를 새 기준에서 세어야 하므로 `-ChangeBase`를 준다. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T064-source-view\brief-v2.md -ChangeBase 73713b63fe575090ac196b953541717c3ab2b416`
- 창의 마지막 줄: `REPORT T064 r4 <커밋> gate=PASS|FAIL`