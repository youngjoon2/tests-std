# T100 r2 수정 전달(막힘에 대한 매니저 결정)
- task: T100-command-panel | round: 2 | based_on: report-r1.md
- rebase: 필요 없음. 브랜치 `task/T100-command-panel`의 r1 커밋(63d514f8c5a2d3b5b978d50339bb4a8f10fa64d2)에 이어서 커밋한다. 기준은 그대로 main 192adb9다.
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체
- 지시서: 이제 `brief-v2.md`를 따른다.

## 막힘

r1 보고의 막힘이 맞다. 견본 실행 파일이 실제 창을 열려면 `gpui_platform::application()`이 필요한데, 지시서의 승인된 dev 의존에 `gpui_platform`이 없었다(`dependencies.md` 2절 3항: 지시서가 명시한 작업에서만 더한다). 지시서의 잘못이다.

## 매니저 결정

1. `hbs_view_command`의 dev 의존에 `gpui_platform.workspace = true`를 승인한다(`brief-v2.md`). 일반 의존에는 넣지 않는다. `hbs_view_settings`·`hbs_view_diagram`의 견본과 같은 꼴이다.
2. 견본 창은 개발자가 띄우지 않는다. 사용자 확인 대상으로 남긴다(지시서 그대로).
3. 그 밖의 결정과 수용 기준은 그대로다.

## 범위

수정 가능 경로와 보호 경로는 `brief-v2.md`의 것이다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T100-command-panel\report-r2.md(형식은 r1과 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T100-command-panel\brief-v2.md`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
- 창의 마지막 줄: `REPORT T100 r2 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-3다(전체).
