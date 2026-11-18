# T112 r2 수정 전달(막힘에 대한 매니저 결정)
- task: T112-slot-structure | round: 2 | based_on: report-r1.md
- rebase: 필요 없음. 브랜치 `task/T112-slot-structure`의 r1 커밋(45953a9a682fa7dc33dafd830ea58081a4306f93)에 이어서 커밋한다. 기준은 그대로 main fc25a8b다. 그 뒤 main에 들어온 T109는 `hbs_agent`와 `hbs_project`의 대화 모듈만 바꿨다.
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체(r1은 리뷰하지 않았다)
- 지시서: `brief.md` 그대로다. 아래 결정 하나만 바뀐다.

## 막힘과 결정

1. **새 슬롯·새 TC의 네 칸.** r1 보고의 막힘이 맞다. 지시서의 잘못이다.
   - 지시서 매니저 결정 2(82행)는 새 행의 네 칸 입력에 `NewSlot`·`NewTestCase`를 넣었다. 그러나 같은 지시서 문제 절(33행)과 확정 접점(접점 2 문서 14.1절)의 두 명령은 번호와 자리와 줄바꿈만 받고 네 칸이 빈 행 하나를 만든다.
   - **결정: 네 칸 입력은 `InsertRow`에만 한다.**
     - 새 슬롯·새 TC는 번호와 자리만 받는다. 확정 접점대로 네 칸이 빈 행 하나를 한 미리보기와 한 이력 단계로 만든다.
     - 사용자는 그 뒤 기존 값 편집(T105)으로 칸을 채운다. 이것은 따로 된 단계다.
     - 82행의 "빈 명령도 그대로 보낸다"는 `InsertRow`에 그대로 쓴다.
   - 새 행이 빈 명령인 것을 숨기거나 채우지 않는다. 화면은 모델이 만든 행을 그대로 보인다.
   - 반영 뒤 새 행을 고르거나 포커스를 옮기는 일은 확정 접점이 허락하는 길로만 한다. 미리보기의 새 ID를 다음 편집의 좌표로 쓰지 않는다(접점 2 문서 14절). 그런 길이 없으면 하지 않고, 보고서에 그 사실을 적는다.
   - 수용 기준 4·5와 사용자 점검표의 "새 슬롯·새 TC"는 이 결정대로 읽는다.
   - 새 슬롯·새 TC를 네 칸과 함께 한 단계로 만드는 모델 확장은 이 작업이 아니다. 보드의 후속 후보로 올린다.

## 범위

수정 가능 경로와 보호 경로는 `brief.md`의 것이다. `hbs_project`·`hbs_ui`·`hbs_plan`과 실행 파일은 바꾸지 않는다(매니저 결정 1).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T112-slot-structure\report-r2.md(형식은 r1과 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T112-slot-structure\brief.md`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
- 창의 마지막 줄: `REPORT T112 r2 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-3다(전체).
