# T100 r4 수정 전달(rebase)
- task: T100-command-panel | round: 4 | based_on: report-r3.md, reviewer-hbstudio-3의 CONFLICT(r3를 main 9fba259에 시험 병합)
- rebase: 필요. 브랜치 `task/T100-command-panel`(r3 커밋 d9f11ed091dee8e3f1ff460b6f52dee79beba6e0)을 지금 main da18c8306f1921b5d9c7b828869a9469d21e46df에 rebase한다.
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 가벼운(r3 리뷰에 이어서. 충돌 해결이 아래 줄뿐인지 본다)
- 지시서: `brief-v2.md`

## 충돌

r3를 main에 시험 병합하면 워크스페이스 `Cargo.toml`의 members 줄이 충돌한다. T077이 `crates/hbs_view_slot`을 넣은 자리에 T100이 `crates/hbs_view_command`를 넣었기 때문이다. 내용의 충돌이 아니다.

## 할 일

1. rebase한다. 두 줄(`crates/hbs_view_slot`, `crates/hbs_view_command`)을 모두 남긴다. r3에서 고친 것 밖의 변경은 하지 않는다.
2. `Cargo.lock`이 충돌하면 main 쪽을 받은 뒤, cargo가 새 패키지 항목만 더하게 `--locked` 없이 한 번 빌드한다. 외부 패키지의 판이 바뀌지 않았음을 diff로 확인한다. 손으로 합치지 않는다.
3. gate를 `brief-v2.md`로 돌린다.
4. 보고서에 rebase 전후 커밋, 충돌 난 파일과 푼 방법, lock의 diff 요약을 적는다.

## 범위

수정 가능 경로와 보호 경로는 `brief-v2.md`의 것이다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T100-command-panel\report-r4.md(형식은 r3와 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T100-command-panel\brief-v2.md`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
- 창의 마지막 줄: `REPORT T100 r4 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-3다(가벼운).
