# T067 r2 rebase 전달
- task: T067-settings | round: 2 | based_on: report-r1.md (리뷰 전. main과 충돌)
- rebase: main@6dc4db08110f7c7d4381616c211b22260ec74936 위로 rebase. 브랜치 `task/T067-settings`의 r1 커밋(64c8e005019a69bdc8c39b306fea3050aa1c6969)을 그 위로 옮긴다. 이 rebase는 이 파일이 허락한다(`AGENTS.md` 6절).

r1 보고 뒤 main에 T066(다이어그램 뷰, 새 패키지 `hbs_view_diagram`), T068(키트 콤보박스), T064(원문 뷰, 새 패키지 `hbs_view_source`와 `hbs_project`의 공유 작업공간)가 들어왔다. 지금 main 위의 시험 병합이 충돌한다(충돌한 파일: `Cargo.lock`, `Cargo.toml`). 그래서 리뷰 전에 rebase만 한다. 내용은 바꾸지 않는다.

## 범위

- 지시서(`D:\hbstudio-wt\coord\tasks\T067-settings\brief.md`) 그대로다. 수정 가능 경로와 보호 경로도 같다.
- 충돌은 네가 rebase에서 푼다. `Cargo.toml`의 members는 양쪽 패키지를 모두 둔다. `Cargo.lock`은 손으로 합치지 않고 다시 만든다. 새 기준과의 lock 차이는 이 작업이 더한 패키지와 그것을 쓰는 항목뿐이어야 한다. 소스의 충돌(예: `hbs_project`의 모듈 선언)은 main 쪽의 것을 그대로 두고 이 작업의 것을 더하는 꼴로 푼다.
- 설정 쪽을 T064의 공유 작업공간에 잇는 일은 이 회차에 없다(실행 파일에 잇기는 다음 작업이다).
- rebase로 생기는 컴파일 오류나 시험 실패를 고치는 것은 이 회차에 들어간다. 그 밖의 변경은 하지 않는다. 고친 것이 있으면 보고서에 적는다.
- gate와 시험은 PowerShell에서 직접 돌린다. cargo는 자기 worktree 안에서 한 번에 하나만, `-j 4`로 돌린다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T067-settings\report-r2.md (형식: docs\process\workflow.md 5.2)
- rebase 전과 후의 커밋, 푼 충돌과 그 방법, lock 차이의 요약, rebase로 고친 것(없으면 없다고)을 적는다.
- 검증: gate. rebase한 뒤에는 바뀐 경로를 새 기준에서 세어야 하므로 `-ChangeBase`를 준다. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T067-settings\brief.md -ChangeBase 6dc4db08110f7c7d4381616c211b22260ec74936`
- 창의 마지막 줄: `REPORT T067 r2 <커밋> gate=PASS|FAIL`