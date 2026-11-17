# T073 r3 rebase 전달
- task: T073-close-unsaved | round: 3 | based_on: report-r2.md (리뷰 전. main과 충돌)
- rebase: main@5ac806b08b449590c76d2880a73c20c5fa62abcb 위로 rebase. 브랜치 `task/T073-close-unsaved`의 r2 커밋(89fb58ba3d3aa753d38f6099660b52ef37a6bfc7)까지를 그 위로 옮긴다. 이 rebase는 이 파일이 허락한다(`AGENTS.md` 6절).
- 리뷰: reviewer-hbstudio-1 | 리뷰 깊이: 가벼운(r2의 시험 보강과 rebase를 한 번에 본다)

r2 보고 뒤 main에 T065(탐색 뷰)가 들어왔다. 지금 main 위의 시험 병합이 `crates/hbstudio/src/main.rs`에서 충돌한다. 그래서 rebase만 한다. 내용은 바꾸지 않는다.

## 범위

- 지시서(`D:\hbstudio-wt\coord\tasks\T073-close-unsaved\brief.md`)와 fix-r2 그대로다. 수정 가능 경로와 보호 경로도 같다.
- 충돌은 네가 rebase에서 푼다. main 쪽(탐색 뷰의 등록과 조립)은 그대로 두고 이 작업의 닫기 처리를 더하는 꼴로 푼다. 탐색 뷰가 연 문서도 닫기 확인의 대상이 되는지는 지시서의 "저장하지 않은 것" 정의대로 따른다. 새 동작을 더하지 않는다. 걸리는 것이 있으면 보고서에 적는다.
- `Cargo.lock`이 충돌하면 손으로 합치지 않고 다시 만든다.
- rebase로 생기는 컴파일 오류나 시험 실패를 고치는 것은 이 회차에 들어간다. 그 밖의 변경은 하지 않는다. 고친 것이 있으면 보고서에 적는다.
- gate와 시험은 PowerShell에서 직접 돌린다. cargo는 자기 worktree 안에서 한 번에 하나만, `-j 4`로 돌린다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T073-close-unsaved\report-r3.md (형식: docs\process\workflow.md 5.2)
- rebase 전과 후의 커밋, 푼 충돌과 그 방법, rebase로 고친 것(없으면 없다고)을 적는다.
- 검증: gate. rebase한 뒤에는 바뀐 경로를 새 기준에서 세어야 하므로 `-ChangeBase`를 준다. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T073-close-unsaved\brief.md -ChangeBase 5ac806b08b449590c76d2880a73c20c5fa62abcb`
- 창의 마지막 줄: `REPORT T073 r3 <커밋> gate=PASS|FAIL`