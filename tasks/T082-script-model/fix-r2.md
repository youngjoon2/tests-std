# T082 r2 결정 전달
- task: T082-script-model | round: 2 | based_on: report-r1.md (막힘 보고. 리뷰 전)
- rebase: main@bb939e11f62a2dff082be0e66c18fb477638aba2 위로 rebase. 브랜치 `task/T082-script-model`의 r1 커밋(e7cfbd85984f85716d4fc84f2e2a86f8be68f22f)을 그 위로 옮기고 이어서 커밋한다. 이 rebase는 이 파일이 허락한다(`AGENTS.md` 6절). gate에 `-ChangeBase bb939e11f62a2dff082be0e66c18fb477638aba2`를 준다.
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

r1은 B1(생성 CSV 문서의 행 ID를 원천 줄에 묶을 접점 1의 길이 없다)으로 멈추고 물었다. 멈추고 물은 것이 맞다. 결정 기록 38·39대로 T083이 그 길을 만들었고 main에 들어왔다.

## 매니저 결정

1. **T083의 생성된 문서 경로를 쓴다.** 원천의 줄 ID를 열쇠로 넘긴다. 같은 열쇠는 다시 생성해도, 지운 뒤 되돌려도 같은 행 ID를 지닌다. 행 ID는 다른 열쇠에 가지 않는다(`docs\interfaces\hbs_doc.md` §10). 이것으로 지시서 결정 3을 지킨다.
2. **짝 표의 수명은 이 모델이 정한다.** T083의 짝 표는 한 수명 동안 줄지 않는다(§10.4). 어느 때 새 수명(새 생성 문서)을 시작하는지(예: 문서를 다시 열 때, 원천을 바깥에서 바꿀 때)를 정하고 설명 문서에 적는다.
3. **빌드.** gate는 `tools\gate.ps1`을 그대로 돌린다(`-j 2`). gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
4. 나머지는 지시서 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T082-script-model\report-r2.md (형식: docs\process\workflow.md 5.2)
- 결정 1·2를 지킨 방법, rebase 전과 후의 커밋, 푼 충돌, lock 차이를 적는다.
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T082-script-model\brief.md -ChangeBase bb939e11f62a2dff082be0e66c18fb477638aba2`
- 창의 마지막 줄: `REPORT T082 r2 <커밋> gate=PASS|FAIL`