# T075 r2 결정 전달
- task: T075-slot-edits | round: 2 | based_on: report-r1.md (막힘 보고. 리뷰 전)
- rebase: main@93c83413f65ad598046ba4ca2642bcd0c77fd823 위로 rebase. 브랜치 `task/T075-slot-edits`의 r1 커밋(906238a5b452b6e5fbc9c0cd4ad0ec621b6151d9)을 그 위로 옮기고 이어서 커밋한다. 이 rebase는 이 파일이 허락한다(`AGENTS.md` 6절).
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

r1은 지시서 문제 둘로 멈추고 물었다(B1, B2). 멈추고 물은 것이 맞다. 결정 기록 35대로 정했다. 기준 main에는 T076(접점 1의 "행 바로 뒤" 위치), T074(명령 지식 공급), T065(탐색 뷰의 작업공간)가 들어 있다.

## 매니저 결정

1. **B1: 접점 1의 새 위치를 쓴다.** "그 슬롯의 마지막 행 다음"(행 넣기의 슬롯 끝), 행 복제의 "바로 뒤", 슬롯·TC 복제의 "마지막 행 다음"은 T076이 더한 "행 바로 뒤" 위치로 옮긴다. 그 뒤의 주석과 빈 줄은 새 행 아래에 남는다. 접점 1의 설명(`docs\interfaces\hbs_doc.md`)의 약속을 따른다.
2. **B2: 수용 기준 6을 접점 6의 계약대로 고친다.** 다섯 편집의 영향은 `hbs_plan`이 계산한 그대로 보인다. Expect의 슬롯 이동은 `Undetermined`이고 `EvidenceRangeNotModeled` 이유가 붙는다(접점 6 11절). 모델이 이것을 `Changed`로 올리지 않는다. 시험은 다섯 편집마다 영향의 결과와 이유가 접점 6의 문서와 같음을 단정한다.
3. **r1의 재현 시험은 네가 정한다.** 위 결정 뒤에도 뜻이 있으면 남기고, 막힘을 보이려고만 쓴 것이면 지운다. 지운 것은 보고서에 적는다.
4. **빌드.** gate는 `tools\gate.ps1`을 바꾸지 않고 그대로 돌린다(그 안의 `-j 4`). gate 밖에서 직접 돌리는 cargo는 `-j 2`다.
5. 나머지(형식 중립의 슬롯 명령, 미리보기, 한 이력 단계의 반영, 원천별로 옮기는 규칙의 표)는 지시서 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T075-slot-edits\report-r2.md (형식: docs\process\workflow.md 5.2)
- 결정 1·2를 지킨 방법, rebase 전과 후의 커밋, 푼 충돌, lock 차이(있으면)를 적는다.
- 검증: gate. rebase한 뒤에는 바뀐 경로를 새 기준에서 세어야 하므로 `-ChangeBase`를 준다. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T075-slot-edits\brief.md -ChangeBase 93c83413f65ad598046ba4ca2642bcd0c77fd823`
- 창의 마지막 줄: `REPORT T075 r2 <커밋> gate=PASS|FAIL`