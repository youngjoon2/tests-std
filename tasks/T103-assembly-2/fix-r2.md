# T103 r2 수정 전달(막힘에 대한 매니저 결정)
- task: T103-assembly-2 | round: 2 | based_on: report-r1.md
- rebase: 필요 없음. 브랜치 `task/T103-assembly-2`의 r1 커밋(aefbb8b49f8edc9b7ba53515264ca28eac32db20)에 이어서 커밋한다. 기준은 그대로 main 9fba259다.
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체(r1은 리뷰하지 않았다)
- 지시서: 이제 `brief-v2.md`를 따른다(v1과 다른 것은 `hbs_view_settings`와 설정 접점 문서의 허용 범위뿐).

## 막힘과 결정

1. **설정 파일 없음의 상태 표시.** r1 보고의 막힘이 맞다. 수용 기준 1은 상태 표시줄에 "설정 파일 없음·기본값 사용"을 보이라고 하는데, v1은 `hbs_view_settings`에 포커스 표면만 허용했다. 지시서의 잘못이다. `brief-v2.md`로 연다.
   - 상태 항목이 설정 파일 없음(기본값 사용)과 위치 조회 실패(기본값 사용)를 보인다. 문구는 `ux.md`의 상태 표시 용어를 따른다.
   - 상태를 꾸미거나 다른 그리기로 대신하지 않는다. 서비스의 상태를 그대로 보인다.
   - 그 표시가 깨지면 실패하는 회귀 시험을 둔다. 기존 시험의 기대를 바꾸면 까닭을 보고서에 적는다.
2. **손대지 않은 대역 시험의 시간 초과.** 이 작업의 결함이 아니다. CPU 둘 묶음과 동시 빌드에서 감독 한도를 넘친 것이고, T102(리뷰 중)가 다룬다. 이 회차에서는 대역과 시간 한도를 고치지 않는다.
   - gate를 돌려 실패가 그 대역 시험의 시간 한도(r1의 두 시험)뿐이면, 그 출력과 각 시험을 따로 돌린 결과를 보고서에 적고 `gate=FAIL(대역 시간 한도만)`으로 보고한다. 다른 실패가 있으면 고친다.
   - 리뷰어가 T102가 병합된 main 위에서 시험 병합과 gate를 다시 한다.

## 범위

수정 가능 경로와 보호 경로는 `brief-v2.md`의 것이다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T103-assembly-2\report-r2.md(형식은 r1과 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T103-assembly-2\brief-v2.md`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
- 창의 마지막 줄: `REPORT T103 r2 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-3다(전체).
