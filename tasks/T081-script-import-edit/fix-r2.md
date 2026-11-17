# T081 r2 결정 전달
- task: T081-script-import-edit | round: 2 | based_on: report-r1.md (막힘 보고. 리뷰 전)
- rebase: 필요 없음. 브랜치 `task/T081-script-import-edit`의 r1 커밋(27623e31a18429b8b985ee45d037a61555b07a42)에 이어서 커밋한다.
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

r1은 B1(raw 줄이 홑 CR로 끝나고 그 뒤에 빈 줄이 오면, 생성할 때 두 물리 줄이 한 CRLF 줄로 합쳐져 빈 줄이 사라진다)에서 지시서가 정책을 주지 않아 멈추고 물었다. 멈추고 물은 것이 맞다. Studio의 바이트 규칙끼리 부딪치는 경우다.

## 매니저 결정

1. **보고서의 권고대로 한다.** 물리 줄 경계를 지킬 수 없는 입력은 가져오기를 거절한다.
   - 거절에는 원인(무엇이 합쳐지는지)과 CSV의 위치(줄 번호)가 실린다.
   - 원래 CSV는 바뀌지 않는다. 부분 결과는 주지 않는다.
   - 생성 규칙과 형식의 표현 규칙은 바꾸지 않는다. 예외 표현도 새로 두지 않는다.
2. **같은 꼴을 빠짐없이 막는다.** B1의 최소 입력만이 아니라, 생성한 줄이 이웃 줄과 합쳐져 경계가 바뀌는 모든 경우가 같은 거절로 가야 한다.
   - 속성 시험으로 보인다: 받아들인 가져오기는 다시 생성했을 때 물리 줄의 수와 셀 값과 행 순서가 원래 CSV와 같다(AC-F.2).
   - 거절된 입력은 원인이 거절에 실린다.
3. **설명 문서**(`docs\interfaces\hbs_script.md`)에 이 거절 사유와 예를 적는다. 보장하지 않는 것도 적는다.
4. **빌드.** gate는 `tools\gate.ps1`을 바꾸지 않고 그대로 돌린다. gate 밖에서 직접 돌리는 cargo는 `-j 2`다.
5. 나머지(편집 모델, T072 리뷰의 경미 F1 시험, 1만 행 측정)는 지시서 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T081-script-import-edit\report-r2.md (형식: docs\process\workflow.md 5.2)
- 결정 1·2를 지킨 방법, 거절 사유의 꼴, 속성 시험, 남은 수용 기준의 결과를 적는다.
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T081-script-import-edit\brief.md`
- 창의 마지막 줄: `REPORT T081 r2 <커밋> gate=PASS|FAIL`