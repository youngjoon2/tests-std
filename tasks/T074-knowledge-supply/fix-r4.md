# T074 r4 rebase 전달
- task: T074-knowledge-supply | round: 4 | based_on: report-r3.md (리뷰 전. main과 충돌)
- rebase: main@5ac806b08b449590c76d2880a73c20c5fa62abcb 위로 rebase. 브랜치 `task/T074-knowledge-supply`의 r3 커밋(ce3d26e9ef469f256421fa318c7df4f7689eb77c)까지를 그 위로 옮긴다. 이 rebase는 이 파일이 허락한다(`AGENTS.md` 6절).
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 가벼운(r3의 시험 보강과 rebase를 한 번에 본다)

r3의 기준 뒤에 main에 T065(탐색 뷰. `hbs_project`의 작업공간과 매니페스트·lock)와 문서 커밋이 들어왔다. 지금 main 위의 시험 병합이 충돌한다(충돌한 파일: `Cargo.lock`, `Cargo.toml`, `crates/hbs_project/src/workspace.rs`, `docs/interfaces/hbs_project.md`). 그래서 rebase만 한다. 내용은 바꾸지 않는다.

## 범위

- 지시서와 fix-r2·fix-r3 그대로다. 수정 가능 경로와 보호 경로도 같다.
- 충돌은 네가 rebase에서 푼다. main 쪽(T065의 작업공간 변경과 접점 2 문서의 절)은 그대로 두고 이 작업의 것을 더하는 꼴로 푼다. members는 양쪽 패키지를 모두 둔다. `Cargo.lock`은 손으로 합치지 않고 다시 만든다. 새 기준과의 lock 차이는 이 작업이 더한 패키지와 그 연결뿐이어야 한다.
- rebase로 생기는 컴파일 오류나 시험 실패를 고치는 것은 이 회차에 들어간다. 그 밖의 변경은 하지 않는다. 고친 것이 있으면 보고서에 적는다.
- **메모리**: 이 PC에서 다른 큰 프로그램이 다시 돌고 있다. cargo는 자기 worktree 안에서 한 번에 하나만, `-j 2`로 돌린다(지시서의 `-j 4` 대신).
- gate와 시험은 PowerShell에서 직접 돌린다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T074-knowledge-supply\report-r4.md (형식: docs\process\workflow.md 5.2)
- rebase 전과 후의 커밋, 푼 충돌과 그 방법, lock 차이의 요약, rebase로 고친 것(없으면 없다고)을 적는다.
- 검증: gate. rebase한 뒤에는 바뀐 경로를 새 기준에서 세어야 하므로 `-ChangeBase`를 준다. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T074-knowledge-supply\brief.md -ChangeBase 5ac806b08b449590c76d2880a73c20c5fa62abcb`
- 창의 마지막 줄: `REPORT T074 r4 <커밋> gate=PASS|FAIL`