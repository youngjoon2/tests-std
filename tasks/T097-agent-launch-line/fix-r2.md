# T097 r2 수정 전달(막힘에 대한 매니저 결정)
- task: T097-agent-launch-line | round: 2 | based_on: report-r1.md
- rebase: 필요 없음. 브랜치 `task/T097-agent-launch-line`의 r1 커밋(d3b8b76419073305651687163487f0728b2387d0)에 이어서 커밋한다. 기준은 그대로 main ec7886d다.
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체
- 지시서: 이제 `brief-v2.md`를 따른다(v1과 다른 것은 수정 가능 경로 한 줄뿐).

## 막힘

r1 보고의 막힘이 맞다. 결정 4-1(결정 기록 48)대로 설정 9번의 `.exe` 아닌 값을 다른 경로 칸처럼 받으면, `crates/hbs_view_settings/src/tests.rs`의 시험(343행 부근, 345행의 파일 동일성, 그 뒤의 Escape 기대)이 옛 거절 동작을 기대해 실패한다. 지시서가 그 경로를 허용하지 않은 것은 지시서의 잘못이다.

## 매니저 결정

1. `crates/hbs_view_settings/**`를 수정 가능 경로에 더한다(`brief-v2.md`). 고치는 것은 결정 기록 48에 따라 바뀌는 시험의 기대와 그에 딸린 동작뿐이다. 그 밖의 화면 변경은 하지 않는다. 기대를 바꾼 시험마다 바뀐 까닭을 보고서에 적는다.
2. 보고서가 남은 것으로 적은 둘은 이 회차에 지시서 범위 안에서 마저 한다.
   - 새 reparse 시험의 시험 폴더를 독점 예약으로 만든다(TS-12).
   - 설정 접점 문서 하단의 옛 A4·M1 서술을 고친다.
3. 그 밖의 결정과 수용 기준은 그대로다.

## 범위

수정 가능 경로와 보호 경로는 `brief-v2.md`의 것이다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T097-agent-launch-line\report-r2.md(형식은 r1과 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T097-agent-launch-line\brief-v2.md`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
- 창의 마지막 줄: `REPORT T097 r2 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-2다(전체).
