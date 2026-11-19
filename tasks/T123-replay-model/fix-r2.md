# T123 r2 rebase 전달
- task: T123-replay-model | round: 2 | based_on: report-r1.md (리뷰 전. main과 충돌)
- rebase: main@b1b5778c75a98c2892a19fb742404d3682c62bd1 위로 rebase. 브랜치 `task/T123-replay-model`의 r1 커밋(fc2ee78eab42cc750b221fae663978ee07079eb5)까지를 그 위로 옮긴다. 이 rebase는 이 파일이 허락한다(`AGENTS.md` 6절).
- 리뷰: reviewer-hbstudio-1 | 리뷰 깊이: 전체(r1은 리뷰하지 않았다. rebase한 r2를 본다)

r1의 기준(32803c9) 뒤에 main에 T119(`hbs_view_run`)와 T121(AI-2a 변경 제안 검토 모델. `hbs_project`의 `lib.rs`와 접점 2 문서 23절)이 들어왔다. 지금 main 위의 시험 병합이 충돌한다(충돌한 파일: `crates/hbs_project/src/lib.rs`, `docs/interfaces/hbs_project.md`). 지시서의 매니저 줄에 적은 대로 rebase만 한다. 내용은 바꾸지 않는다.

## 범위

- 지시서 그대로다. 수정 가능 경로와 보호 경로도 같다.
- 충돌은 네가 rebase에서 푼다. main 쪽(T121의 모듈 선언과 접점 2 문서의 23절 "변경 제안 검토")은 그대로 두고 이 작업의 것을 더하는 꼴로 푼다.
  - 이 작업이 접점 문서에 더한 절은 main의 23절 뒤 번호를 받는다. 이 작업의 시험 주석, fixture 주석, 보고서가 그 절을 23절로 가리킨 곳도 새 번호로 맞춘다.
  - 기존 문서의 바이트는 그대로 두고 새 절만 더한다(r1과 같은 원칙).
- rebase로 생기는 컴파일 오류나 시험 실패를 고치는 것은 이 회차에 들어간다. 그 밖의 변경은 하지 않는다. 고친 것이 있으면 보고서에 적는다.
- cargo는 자기 worktree 안에서 한 번에 하나만 돌린다. 다른 worktree의 cargo는 기다릴 이유가 아니다(T120 fix-r2와 같다). gate는 `tools\gate.ps1`을 그대로 돌린다(`-j 2`).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T123-replay-model\report-r2.md (형식: docs\process\workflow.md 5.2. 수용 기준별 근거는 r1을 가리켜도 된다)
- rebase 전과 후의 커밋, 푼 충돌과 그 방법, 새 절 번호, rebase로 고친 것(없으면 없다고)을 적는다.
- 검증: gate. rebase한 뒤에는 바뀐 경로를 새 기준에서 세어야 하므로 `-ChangeBase`를 준다. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T123-replay-model\brief.md -ChangeBase b1b5778c75a98c2892a19fb742404d3682c62bd1`
- 창의 마지막 줄: `REPORT T123 r2 <커밋> gate=PASS|FAIL`
