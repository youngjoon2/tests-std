# T003 r1 리뷰 요청 메모 (매니저)

- reviewed target: 924e9fd59606e5262ce4828a45af9b21dc45dc2f (branch task/T003-acp-spike)
- brief: D:\hbstudio-wt\coord\tasks\T003-acp-spike\brief.md
- report: D:\hbstudio-wt\coord\tasks\T003-acp-spike\report-r1.md
- out: D:\hbstudio-wt\coord\tasks\T003-acp-spike\review-r1.md

## 순서

T002(+S4·S5) 다음이다. 그 사이 T001 r2가 보고되면 그것을 T003보다 먼저 본다. T001이 핵심 경로다.

## 보통 리뷰와 다른 점

병합하지 않는 스파이크다.

- 시험 병합, `merge_tree`, gate는 리뷰 파일에 "해당 없음: 병합하지 않는 스파이크"라고 적는다. 검증은 지시서 "보고" 절의 명령과 수용 기준 1~7이다.
- **실제 에이전트 관측을 다시 돌리지 않는다.** 보고서 5절의 재실행 명령은 사용자의 구독 사용량을 쓰고, 사용자의 기존 설정(다른 MCP 서버 포함)을 물려받은 에이전트를 띄운다(보고서 7절 6번). 오프라인 검증까지만 한다: review worktree에서 그 커밋을 detached로 받아 `spikes\acp`의 `cargo build --locked`, `cargo test --locked`, 보고서의 오프라인 검사. `evidence.py`는 실행하기 전에 읽는다.
- dev-a의 worktree는 T001 r2로 넘어간다. dev-a 폴더가 아니라 커밋을 기준으로 본다.

## 볼 것

- 변경이 `spikes/acp/**` 안인지.
- 보고서의 관측 표와 MCP 전달 표의 칸이 커밋된 JSONL의 해당 seq와 맞는지. 적어도 다음을 표본으로 본다: 일반 편집에서 알림과 파일 변경의 선후, 권한 거절 뒤 파일 미변경, Codex가 무상태 방식 MCP 서버에서 받은 -32022, 취소 뒤 정리의 `remaining=[]`.
- 커밋된 기록에 토큰, 계정 식별자, 이메일, 사용자 이름이 든 절대 경로가 없는지. 매니저가 인수 때 사용자 이름, 이메일, 원격 저장소 계정 문자열로 `spikes/acp`와 보고서를 찾아봤고 0건이었다. 독립적으로 다시 본다.
- 제약 위반이 없는지: ACP·MCP용 SDK 크레이트나 tokio, `.cmd`·`.bat`·`npx` 실행, 내려받은 바이너리나 `node_modules`의 커밋, hilbench를 흉내 낸 MCP 도구 이름.
- 보고서가 관측하지 못한 것을 추정으로 채우지 않았는지.
