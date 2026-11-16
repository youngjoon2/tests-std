# T036 r2 수정 전달
- task: T036-hilbench-job | round: 2 | based_on: report-r1.md (r1은 `status: blocked`로 끝나 리뷰하지 않았다)
- rebase: 필요 없음. 브랜치 `task/T036-hilbench-job`의 r1 커밋(5853efe6c0da34828e8f01e21e4fafc00b344e67) 위에 새 커밋으로 잇는다.

막힌 원인은 지시서의 잘못이다. "수정 가능 경로"의 한 줄에 설명을 gate가 받지 않는 꼴로 붙였다. 지시서나 gate를 고치지 않고, 검사를 돌아가지 않고 멈춘 것이 맞았다.

## 매니저 결정

1. **지시서를 `brief-v2.md`로 다시 냈다.**
   - 경로: D:\hbstudio-wt\coord\tasks\T036-hilbench-job\brief-v2.md
   - `brief.md`와 다른 것은 둘뿐이다: "수정 가능 경로"의 그 한 줄의 꼴, "보고" 절의 gate 명령이 가리키는 파일 이름.
   - 뜻은 같다. 대역 패키지의 시험(`crates/hbs_hilbench_double/tests/**`)은 호출 자리 맞추기로만 고친다. 기대값, 시나리오, 대역의 소스와 README는 바꾸지 않는다.
2. **이 회차부터 gate는 `brief-v2.md`로 돌린다.** 범위, 매니저 결정, 수용 기준은 그대로다.
3. **질문의 답: 그렇다.** 이 회차에서 남은 구현과 검증과 문서를 이어서 끝낸다. r1의 커밋은 검증 전 초안이고 병합하지 않는다는 것도 맞다.

## 기각하거나 보류한 것과 이유

- 없음. 리뷰가 없었다.

## 범위

- `brief-v2.md`의 전부다. r1 보고서가 미완료로 적은 것을 끝낸다: 컴파일과 clippy와 시험의 실행, 수용 기준의 누락 검토, 접점 문서(4절, 9절, job 절), fixture 설명, 최종 gate.
- 알릴 것: T030(검사의 계약 시험, dev-b)이 곧 시작한다. 아직 main에 없다. 지시서 결정 5대로, 늦게 병합하는 쪽이 대역 패키지 시험의 호출 자리를 맞춘다. 지금은 그 파일들을 고칠 일이 없다.
- gate와 시험은 지금처럼 PowerShell에서 직접 돌린다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T036-hilbench-job\report-r2.md (형식은 r1과 같다. 해당 없는 절은 "없음". 맨 위의 Instruction-Rev는 지금 `AGENTS.md`의 번호를 적는다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T036-hilbench-job\brief-v2.md`
- 창의 마지막 줄: `REPORT T036 r2 <커밋> gate=PASS|FAIL`
