# T089 r3 수정 전달
- task: T089-shape-probe | round: 3 | based_on: review-r2.md
- rebase: 필요 없음(리뷰 때 main 826a5f7과 충돌 없음. 매니저가 보낼 때 main이 움직였으면 매니저가 이 줄을 고친다)
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 가벼운 | 배분: dev-a의 T090 r1 뒤(새 대화)

## 반드시 고칠 결함

review-r2.md의 F1을 그대로 옮긴다.

**F1 [주요] 끝나지 않는 단계가 있어도 앞 단계의 보고가 남는다는 것을 MCP 단계에서 시험하지 않고, 보고서에 대역으로 시험할 수 없는 이유도 없다.** 지시서 결정 10-2("한 단계가 응답하지 않거나 끝나지 않아도, 끝난 단계들의 보고를 사용자가 얻는다", "대역으로 시험할 수 없으면 그 이유를 보고서에 적는다")와 수용 기준 11.

- 실패 방식
  - `crates/hbs_hilbench/src/probe/mod.rs`의 `mcp`에서 `report.save(file, "McpListTools")?`(목록 대기 전)나 `report.save(file, "McpClose")?`(닫기 대기 전)를 빼도 모든 시험이 통과한다.
  - 그 상태에서는 다음이 일어난다.
    - 실제 hilbench의 MCP가 `tools/list`에 답하지 않으면, 사용자가 받는 파일에 이미 받은 initialize 응답의 형태가 없다.
    - MCP 서버가 stdin 닫기 뒤 끝나지 않으면, 받은 도구 목록의 형태가 없다.
    - 닫기에는 시간 한도도 kill도 없으므로, 그 뒤의 마지막 저장은 오지 않는다.
- 지금 시험이 잡지 못하는 이유
  - 저장을 확인하는 시험은 `Report::save`를 직접 부르는 단위 시험이다. `run`·`mcp`가 대기 전에 저장하는지(저장의 자리)는 보지 않는다.
  - 대역 시나리오는 모두 stdin EOF에 끝나므로, 끝에서 끝까지 시험도 대기 중의 파일 내용을 보지 않는다.
  - 보고서에 "대역으로 시험할 수 없는 이유"가 없다. 이 작업의 수정 가능 경로는 대역의 `tests\**`뿐이다.

## 후속 후보

이번 회차에 고치지 않는다.

1. CLI 단계의 대기 전 저장도 저장의 자리를 시험하지 않는다(review-r2.md 관찰 1). F1을 고치는 방법이 CLI에도 그대로 쓰이면 함께 다뤄도 된다.

## 기각하거나 보류한 것과 이유

- 기각: 없음.
- 후속 후보 1(CLI 단계의 대기 전 저장의 자리)도 이번 회차에 함께 고친다(매니저 결정). 같은 파일, 같은 꼴이고 작다. CLI 단계의 대기 전 저장을 빼면 실패하는 시험을 둔다.
- 리뷰 깊이: 가벼운(시험을 더하는 회차다. 고친 결함마다 변이 하나).

## 범위

위 결함만 고친다. 그 밖의 변경은 하지 않는다. 수정 가능 경로와 보호 경로는 지시서와 fix-r2 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T089-shape-probe\report-r3.md(형식은 r2와 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T089-shape-probe\brief.md`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
- 창의 마지막 줄: `REPORT T089 r3 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-2다.
