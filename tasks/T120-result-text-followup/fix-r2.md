# T120 r2 재개 전달(막힘에 대한 매니저 답)
- task: T120-result-text-followup | round: 2 | based_on: report-r1.md
- rebase: 필요 없음. 브랜치 `task/T120-result-text-followup`의 r1 중간 커밋(2c98ac4ad460e2c42e6d3353f937157c50c5f5cc)에 이어서 커밋한다. 기준은 그대로 main 4cc279b다. 그 뒤 main에 들어온 T117은 `hbstudio`와 `Cargo.lock`의 hbstudio 항목만 바꿨다.
- 리뷰: reviewer-hbstudio-1 | 리뷰 깊이: 가벼운
- 지시서: `brief.md` 그대로다.

## 막힘과 답

r1은 시험을 돌리기 전에 "다른 cargo 실행이 있다"는 확인에서 멈췄다. 결함이 아니고 규칙을 좁게 읽은 것이다.

- `AGENTS.md` 5절의 "cargo를 동시에 여러 개 돌리지 않는다"는 **자기 worktree 안에서** 한 번에 하나라는 뜻이다. 다른 worktree(다른 개발자, 리뷰어)의 cargo는 기다릴 이유가 아니다. 이 PC의 운영 규칙도 "cargo는 worktree마다 하나씩, 빌드는 `-j 2`"다.
- 매니저가 11:5x에 확인했을 때 이 PC에서 도는 cargo·rustc는 없었고 메모리 여유는 충분했다.
- 그러니 기다리지 말고 남은 검증을 한다. gate는 `tools\gate.ps1`을 그대로 돌린다(`-j 2`, T080). gate 밖에서 직접 돌리는 cargo도 `-j 2`다. 자기 worktree의 cargo는 한 번에 하나다.
- 빌드가 메모리 부족으로 실패하면 그 원문을 보고서에 적고 멈춘다. 그때도 다른 worktree의 cargo를 끝내지 않는다.

## 할 일

r1 보고의 "재개 시 필요한 검증" 1~4 그대로다. 수용 기준 1~6을 모두 채운다. 결함이 드러나 소스를 고치면 이어지는 커밋으로 남긴다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T120-result-text-followup\report-r2.md(형식은 r1과 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T120-result-text-followup\brief.md`
- 창의 마지막 줄: `REPORT T120 r2 <커밋> gate=PASS|FAIL`
