# T082 r3 결정 전달
- task: T082-script-model | round: 3 | based_on: report-r2.md (막힘 보고. 리뷰 전)
- rebase: 필요 없음. 브랜치 `task/T082-script-model`의 r2 커밋(7ee5dc57132d4cecab4ac2775c4cc1c272e75369)에 이어서 커밋한다.
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

r2는 B1을 풀었고, B2에서 멈추고 물었다. 처음부터 진단이 있는 형식 원천에는 생성 CSV가 없다. 그래서 `DocumentSnapshot`의 필수 계획 문서 칸에 넣을 것이 없다. 빈 값이나 다른 문서를 대신 넣지 않은 것이 맞다(없는 데이터는 없다고 보인다).

## 매니저 결정

1. **기존 `DocumentSnapshot`과 그 소비자는 이번에 바꾸지 않는다.** CSV 문서의 꼴과 뜻은 그대로다. 원문 뷰, 다이어그램, 슬롯 뷰, 탐색 뷰, 실행 파일을 고치지 않는다.
2. **형식 문서는 따로 나타낸다.**
   - 형식 문서의 스냅숏은 계획이 있는지 없는지를 명시적인 상태로 담는다. 없을 때는 그 이유(원천의 진단)를 담는다. 빈 문서나 낡은 계획을 현재 계획처럼 보이지 않는다.
   - 저장한 원천과, 그 저장 때 만든 생성 계획을 구분할지는 네가 정한다. 정한 것과 이유를 설명 문서에 적는다.
   - 꼴(타입, 이름, 두 종류를 묶는 방법)은 네가 정한다. 더하기만 한다.
3. **형식 문서를 화면에 보이는 일은 F4다.** F3 동안 형식 문서는 모델 시험으로만 확인한다. 공유 선택이나 작업공간의 기존 표면이 `DocumentSnapshot`만 받아서 형식 문서를 따로 둘 수 없으면, 멈추고 그 자리를 적는다.
4. **빌드.** gate는 `tools\gate.ps1`을 그대로 돌린다(`-j 2`). gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
5. 나머지는 지시서와 fix-r2 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T082-script-model\report-r3.md (형식: docs\process\workflow.md 5.2)
- 결정 1~3을 지킨 방법, 계획이 없는 상태의 꼴과 시험, rebase를 했으면 그 전후 커밋을 적는다.
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T082-script-model\brief.md -ChangeBase bb939e11f62a2dff082be0e66c18fb477638aba2`
- 창의 마지막 줄: `REPORT T082 r3 <커밋> gate=PASS|FAIL`