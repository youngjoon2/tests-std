# T076 r2 결정 전달
- task: T076-row-after | round: 2 | based_on: report-r1.md (막힘 보고. 리뷰 전)
- rebase: 필요 없음. 브랜치 `task/T076-row-after`의 r1 커밋(0741b960eca476e2f29caab3cd96a50103de5102)에 이어서 커밋한다(지금 main ba6351c 위의 시험 병합에 충돌이 없다).
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

r1은 지시서의 `-j 2`와 gate 안의 `-j 4`가 어긋나 멈추고 물었다. 멈추고 물은 것이 맞다. 지시서의 문장이 gate까지 덮는 것처럼 읽혔다.

## 매니저 결정

1. **gate는 `tools\gate.ps1`을 바꾸지 않고, 감싸지도 않고 그대로 돌린다.** gate 안의 `-j 4`가 그대로 쓰인다. 이것이 이 작업의 기준 6이다.
2. **지시서의 `-j 2`는 gate 밖에서 네가 직접 돌리는 cargo(부분 시험, clippy, 빌드)에만 해당한다.** 메모리는 리뷰어 쪽 빌드를 한 번에 하나로 묶어 지킨다.
3. `tools\gate.ps1`의 병렬 수를 바꾸는 일은 이 작업에 없다. 필요하면 매니저가 따로 작업으로 낸다.
4. 나머지는 지시서 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T076-row-after\report-r2.md (형식: docs\process\workflow.md 5.2)
- 전체 gate의 결과와 r1에서 남긴 것(기준 6)을 적는다. 코드를 더 고쳤으면 그것도 적는다.
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T076-row-after\brief.md`
- 창의 마지막 줄: `REPORT T076 r2 <커밋> gate=PASS|FAIL`