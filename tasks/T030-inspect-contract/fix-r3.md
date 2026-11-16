# T030 r3 수정 전달
- task: T030-inspect-contract | round: 3 | based_on: review-r2.md
- rebase: 없음. 브랜치 `task/T030-inspect-contract`의 지금 커밋(74ca1fcdd351b9c63f9a4f0d315d4e8414e93564)에 이어서 커밋한다. 보고한 커밋은 다시 쓰지 않는다.

리뷰 r2(`D:\hbstudio-wt\coord\tasks\T030-inspect-contract\review-r2.md`)의 판정은 "수정 필요(주요 1)"다. 리뷰어가 문서에서 따로 계산한 30개 시나리오의 기대는 네 시험의 기대와 모두 같았다. 해석기와 대역 가운데 한쪽만 바꾼 변이 18개에서 16개가 그 행의 실패로 잡혔다. "어긋남 없음"이라는 보고도 리뷰어가 맞다고 봤다. 고칠 것은 아래 하나다.

## 반드시 고칠 결함

리뷰 파일의 문장 그대로다. 끝의 "재현" 항목은 리뷰어 세션의 임시 폴더에 있는 스크립트를 가리켜서 옮기지 않았다. 변이의 내용은 "실패 방식"에 글로 있다.

> F1 [주요] `crates/hbs_hilbench_double/tests/inspect_contract.rs` 697~700행(`ready_before_close`, `ended_before_close`의 기록)과 762~764행(그 두 단정)
> - 어긴 요구
>   - 수정 전달 결정 2: "도구가 하나도 없는 시나리오에서 대역이 끝나는 것은 세션을 닫은 뒤임을 확인한다."
>   - `AGENTS.md` 9절: 테스트는 동작이 깨지면 실패해야 한다.
>   - 확인할 동작의 근거는 접점 7 문서 9.1·10.1이다: "네 도구 모두 사용 불가인 목록도 준비가 완료된 세션으로 남으며 stdin을 닫지 않는다."
> - 실패 방식
>   - 변이 I8: `crates/hbs_hilbench/src/session.rs`의 준비 성공 갈래(166행)에서, 네 기능이 모두 사용 불가면 `self.client.close_stdin()`을 부른다. 준비 상태(`ready`)는 그대로 둔다. T036 r2 리뷰의 변이 M12와 같은 꼴이다. T036의 시험은 그 변이를 잡았다.
>   - 이 변이에서 계약 시험이 모두 통과한다(exit 0, 23초). 이 대역은 검사 도구 하나만 알리므로 `mcp-no-tools`, `mcp-no-path`, `mcp-extra-required`, `mcp-duplicate-properties` 넷 모두 네 기능이 사용 불가다. 넷 모두 이 갈래를 탄다.
>   - 탐침 P1: 같은 변이에서 `mcp-no-tools`는 명시적 닫기 전에 이미 끝났다. 사건 스트림이 `Transport(Ended(StdoutClosed))`로 끝나고, `ready()`는 있고, `end_reason()`은 `Some(StdoutClosed)`다.
>   - 시험이 이것을 놓치는 까닭: `ended_before_close`는 준비가 끝난 직후에 `end_reason()`을 한 번 읽는다. 그 값은 읽기 스레드가 stdout EOF를 본 뒤에야 생긴다(`crates/hbs_rpc/src/rpc.rs` 280행). 그런데 시험의 그 읽기는 stdin이 닫히고 대역이 끝나 EOF가 보이는 것보다 먼저 일어난다. 그래서 `None`이 나오고 단정이 통과한다. `ready_before_close`는 해석기가 준비 상태를 그대로 두면 참이다. 닫은 뒤의 exit 0은 대역이 EOF에서 0으로 끝나므로(README "대역 자신의 오류와 종료") 두 경우가 같다.
>   - 그래서 보고서의 근거("close 직전 ready Some·end_reason None, close 후 exit 0")는 닫기 전에 stdin이 열려 있었다는 증거가 되지 못한다.

리뷰의 변이 표에서 이 결함에 해당하는 줄이다.

> | I8 | 해석기 | 네 기능이 모두 사용 불가면 준비 도중 stdin을 닫음(준비 상태는 둠) | **살아남음**(통과, 23초) | F1 |

## 매니저 결정

1. **확인할 동작은 그대로다**(수정 전달 r2의 결정 2). 도구 쪽 시나리오에서 해석기는 준비가 끝난 뒤에도 stdin을 닫지 않는다. 대역이 끝나는 것은 호출자가 세션을 닫은 뒤다(접점 7 문서 9.1·10.1). 이 회차의 일은 그 확인이, 그 동작이 깨지면 실패하게 하는 것이다.
2. **기준은 리뷰의 변이 I8이다.** 해석기가 네 기능이 모두 사용 불가일 때 준비 도중 stdin을 닫고 준비 상태는 그대로 두는 변경을 임시로 걸면, 계약 시험이 실패해야 한다. 적어도 도구가 하나도 없는 시나리오(`mcp-no-tools`)에서 실패한다.
3. **확인은 결정적이어야 한다.** 읽는 시점에 따라 결과가 갈리는 관찰에 기대지 않는다. sleep하거나, 정해진 시간 동안 "아직 끝나지 않았다"를 지켜보는 방식도 쓰지 않는다(TS-6, `AGENTS.md` 9절). 방법은 네가 정한다.
4. **대역 쪽을 바꿔도 된다.** 이 확인을 세우는 데 대역의 `src`나 README를 바꿔야 하면 바꾼다(수정 전달 r2의 결정 4는 그 회차의 것이다). 규칙은 같다: 응답은 가정 행에서 손으로 옮긴다. 대역 자신의 계약(시나리오, 오류, 종료)은 README에 적고 hilbench의 것이라고 주장하지 않는다. 해석기의 코드로 응답을 만들지 않는다. 시나리오를 더하면 README의 표, 대역의 목록, `tests/mcp.rs`의 목록 검사가 함께 맞아야 한다.
5. **해석기는 고치지 않는다.** `crates/hbs_hilbench`는 수정 가능 경로가 아니다. 결정 2의 임시 변경은 자기 worktree 안에서만 하고, 커밋하지 않고, 원래 바이트로 되돌린다.

## 기각하거나 보류한 것과 이유

- 기각한 결함은 없다.
- 리뷰의 관찰은 이 회차의 요구가 아니다.
  - 관찰 1(계약 시험에 시험 쪽 대기 상한이 없다): 실행 기능의 계약 시험을 만드는 뒤 작업에서 함께 다룬다. 같은 문제를 세 모듈의 시험에서 고치는 작업(T040)이 리뷰 중이고, 그 방식이 정해진 뒤에 맞춘다.
  - 관찰 2(오류 경로의 철자가 문서에 없다): 접점 7 설명 문서를 고치는 작업에서 다룬다. 이 시험의 그 단정은 그대로 둔다.
  - 관찰 3(닫기 전에 panic하는 자리의 정리 순서): 리뷰어가 코드 읽기로만 본 것이고 지금의 대역으로는 닿지 않는 경로다. 요구하지 않는다.

## 범위

- 위의 결함 하나다. 수정 가능 경로와 그 밖의 제약은 지시서(`D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md`)와 수정 전달 r2와 같다.
- 다른 시나리오의 기대값과 단정은 바꾸지 않는다. 바꿔야 하는 자리가 생기면 무엇을 왜 바꿨는지 보고서에 적는다.
- gate와 시험은 지금처럼 PowerShell에서 직접 돌린다. cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T030-inspect-contract\report-r3.md (형식은 r2와 같다. 해당 없는 절은 "없음". 맨 위의 Instruction-Rev는 지금 `AGENTS.md`의 번호를 적는다)
- 보고서에 더 적을 것
  - 결정 2의 확인: 임시 변경의 내용, 돌린 명령, 실패한 행과 실패 메시지, 걸린 시간. 되돌린 뒤의 `git status`.
  - 확인을 어떻게 결정적으로 만들었는지와 그 이유. 대역을 바꿨으면 바꾼 것과 README의 해당 줄.
  - 시험 시간과 프로세스 수, 남은 프로세스와 시험 폴더의 확인.
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md -ChangeBase 194c6f1b829a701a2bc9de8ddabf5dfaa29ef2ba`
- 창의 마지막 줄: `REPORT T030 r3 <커밋> gate=PASS|FAIL`
