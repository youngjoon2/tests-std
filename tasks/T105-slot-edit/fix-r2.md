# T105 r2 수정 전달(막힘에 대한 매니저 결정)
- task: T105-slot-edit | round: 2 | based_on: report-r1.md
- rebase: 필요 없음. 브랜치 `task/T105-slot-edit`의 r1 커밋(44e67bba4f001b418edcc4eb0c51982a45095cce)에 이어서 커밋한다. 기준은 그대로 main a47b624다.
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체

## 막힘

r1 보고의 막힘(B1)이 맞다. 결정 7은 슬롯 오류의 모든 갈래에 문구를 두라고 했다. 그런데 T086의 형식 원천 갈래 넷(AuthoringEdit, AuthoringPlan, SourceCorrespondence, DifferentSlotBlock)의 원인 타입은 `hbs_script`의 것이고, `hbs_project`가 다시 내보내지 않는다. 지시서는 `hbs_script` 의존을 승인하지 않았다. 지시서의 잘못이다.

## 매니저 결정

1. 결정 7의 범위를 이렇게 정한다.
   - 형식 원천 갈래 넷은 갈래마다 한국어 문구 하나를 보인다.
   - 원인이 스스로 사람이 읽는 글자(Display)를 내면 그 글자를 원문으로 덧붙이고, 아니면 문구만 보인다. Debug 꼴은 쓰지 않는다.
   - 원인의 타입을 이름으로 다루거나 원인별로 나눈 문구를 만들지 않는다. 그래서 새 의존(`hbs_script`)도 접점 변경도 없다.
2. 형식 문서는 아직 Workspace의 보이는 문서가 아니므로(F4), 이 갈래들은 지금 화면에 나오지 않는다. 원인별 문구는 형식 화면 작업(F4)에서 정한다.
   - 시험은 그 갈래의 값을 만들 수 있는 범위에서 문구(와 원문)가 보이는지 본다.
   - 만들 수 없으면 그 사실과 까닭을 보고서에 적는다.
3. 그 밖의 결정과 수용 기준은 그대로다. 구현 전체를 이 회차에서 한다.

## 범위

수정 가능 경로와 보호 경로는 지시서 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T105-slot-edit\report-r2.md(형식은 r1과 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T105-slot-edit\brief.md`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
- 창의 마지막 줄: `REPORT T105 r2 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-3다(전체).
