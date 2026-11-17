# T062 r2 리뷰
- task: T062-agent-prompt | round: 2 | reviewed_commit: 2f35c40b781c3d9c67a620140c0be1df3442db53
- main_at_review: 2425ea4f35cab566460e2c3e77c682f85a52a76c | merge_tree: d6aac32895118610e46f96477ee5a7075686a2d7
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

이 작업의 첫 리뷰다. r1은 gate PASS였고 두 가지를 물었다. brief-v2가 답했다. r2는 그 답에 맞춰 시험과 문서를 고쳤다(`src/prompt.rs`, `src/prompt/tests.rs`, 접점 9 문서). 구현 설명은 `report-r1.md`에 있다.

## 수행한 검증

### 시험 병합과 gate

- main 2425ea4(T061 병합 뒤)에 detached로 서서 2f35c40을 `--no-ff`로 시험 병합했다. 충돌은 없었고, 병합 트리는 d6aac32895118610e46f96477ee5a7075686a2d7다.
- main의 gate 사본을 `brief-v2.md`로 돌렸다(PowerShell 도구 직접, 15:29:18~15:31:58). PASS다. 시험 결과 줄 698개가 모두 ok이고 FAILED는 0이다. 판정 직전에도 main은 그대로였다.
- **바뀐 경로.** 9개이고 모두 `crates/hbs_agent/`와 접점 9 문서다. 매니페스트와 lock은 바뀌지 않았다.
  - 제품: `prompt.rs`, `unknown.rs`(새 파일), `workspace.rs`, `conversation.rs`, `lib.rs`, `filesystem.rs`(`valid_name`의 공개 범위 한 줄)
  - 시험: `prompt/tests.rs`, `tests/conversation.rs`
- **두 번째 맥락**(백업 권한이 켜진 실행)은 돌리지 않았다. 새 파일 IO가 없다. `filesystem.rs`의 변경은 이름 검사 함수의 공개 범위뿐이고, `conversation.rs`는 새 표면 `turn_with_context`가 기존 `turn`을 부르는 것뿐이다.

### 결정과 코드의 대조

| 결정 | 확인한 것 |
|---|---|
| 2 표시의 글자 | 상수 셋(`⟦미확정`, `:`, `⟧`)이 `unknown.rs` 한 곳에 있다. 약속 문장(`prompt.rs`의 `Context::new`)이 그 상수로 꼴을 만든다. 읽기는 각 변경의 대상 쪽 물리 행 `content`(줄 끝 제외)에서 접두사를 모두 찾는다. 콜론과 같은 행 안의 닫는 괄호가 있으면 이유이고, 없으면 꼴이 깨진 표시(미확정)다. `ChangePart::Lines`만 보고 기준 쪽은 보지 않는다. `Line.span`과 `content`는 둘 다 BOM을 뺀 같은 시작점이라 위치가 어긋나지 않는다(`hbs_doc` model.rs) |
| 3 반영의 거절 | `Proposal::apply`가 낡음 검사 다음, `Editor`를 건드리기 전에 고른 구간 가운데 표시가 든 것을 모두 모아 `ApplyError::Unconfirmed { changes }`로 끝낸다. 제안은 `Proposal::new`(crate 안) 하나로만 만들어지고 표시를 그때 한 번 계산한다. 모델 계층(T061 `service.rs`)도 `Proposal::apply`를 쓰고 오류를 `ServiceError::Proposal`로 그대로 감싼다. 그래서 거절을 건너뛰는 호출이 지금 없다 |
| 4 붙인 범위(v2) | 번호는 `test_cases()`의 것만 쓴다. 읽지 못한 행은 어느 슬롯에도 없으므로 그 번호를 고르면 `UnknownTestCase`/`UnknownSlot`이다. 중복과 겹침은 `BTreeSet`으로 미리 거절한다. 행 번호는 `hbs_doc`이 준 행 경계로만 세고, 이어진 행만 범위로 합친다 |
| 5·6 문맥 블록과 크기 | text 블록 둘이다. 고정 문장은 상수이고, 사용자 메시지는 그대로다. 문맥은 `Context::push`마다 64 KiB를 넘는지 보고, 넘으면 `ContextTooLarge`다 |
| 7 첨부의 어긋남 | `turn_with_context`가 프롬프트를 만든 첨부를 그대로 `turn`에 넘긴다. 범위 오류는 resync와 전송 전에 돌아온다 |

### 변이

하나씩 걸고 `cargo test --locked -j 4 --no-fail-fast -p hbs_agent`로 돌렸다(PowerShell 직접). 끝날 때마다 원래 바이트로 되돌렸다. 모두 끝난 뒤 `git status --porcelain`은 비어 있고, 실행 기록은 지웠다.

| # | 변이 | 결과 |
|---|---|---|
| A1 | 표시가 든 구간도 반영 | 잡힘(3개, 대화 시험 포함) |
| A2 | 거절의 원인에 첫 구간만 | 잡힘(2개) |
| A3 | 한 행에서 첫 표시만 찾음 | 잡힘(3개) |
| A4 | 콜론 없이도 이유로 읽음 | 잡힘(1개) |
| A5 | BOM 구간도 훑음 | 살아남음(관찰 1) |
| P1 | TC와 그 안의 슬롯의 겹침을 허용 | 잡힘(2개, 대화 시험 포함) |
| P2 | 한도 바로 안(정확히 64 KiB)도 거절 | 잡힘(1개) |
| P3 | 한 행 건너 떨어진 행도 범위로 합침 | 잡힘(3개) |

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 text 블록 둘, 손으로 쓴 문맥 | 확인됨 | 가짜 에이전트가 받은 원문과 바이트 대조(보고서의 시험). P3 |
| 2 행 번호(v2) | 확인됨 | 떨어진 행, 읽지 못한 행의 선택 오류, BOM·CRLF, TC 하나와 문서 전체. P3 |
| 3 범위의 오류 | 확인됨 | 넷 각각, 대화 시험에서 resync·전송 없음. P1 |
| 4 한도 | 확인됨 | 65,536 통과, 65,537 오류. P2 |
| 5 첨부 0개, 결정성 | 확인됨 | 보고서의 시험 |
| 6·7 표시의 구간 | 확인됨 | 셀·Params·인용, 한 행에 둘, 끝 줄바꿈 없음, 닫힘·콜론 없음, 기준 쪽·BOM·다른 꼴 제외. A3·A4 |
| 8 반영의 거절 | 확인됨 | 원자적 거절과 모든 원인, 표시 없는 구간만 반영. A1·A2 |
| 9 대화 시험 | 확인됨 | 가짜 에이전트가 표시와 떨어진 수정을 쓰고, 반영 거절과 나머지 반영을 확인한다. A1 |
| 10 panic 없음 | 확인됨 | 고정 seed 128개, 표시만, 중첩 표시 4,096개 |
| 11 문서 | 확인됨 | 12절. 4.9 대조표의 "미구현"이 고쳐졌다. 12.5절의 가정 금지에 지시서의 여섯과 둘이 더 있다 |
| 12 gate, 매니페스트·lock | 확인됨 | 위 |

## 결함

없음.

## 이전 결함의 상태

없음(첫 리뷰).

## 지시서의 문제

없음(r1이 물은 둘은 brief-v2가 정했다).

## 관찰(결함 아님)

1. **A5는 동작이 같은 변이다.** BOM 구간에는 물리 행이 없어서, 훑어도 표시가 나오지 않는다. BOM 구간이 든 시험이 이 변이에서도 통과했다.
2. **접점의 확정 요청.** 새 표면(`PreparedPrompt`, `AttachmentScope`, `turn_with_context`, `UnknownMarker`, `Proposal::unknown_markers`·`unknown_reason`, `KNOWLEDGE_SERVER_NAME`)과 T033 반영 오류의 변경(`ApplyError::Unconfirmed`)이 결정 2~7과 맞는다. 접점 9 문서 12절과 2절에도 적혀 있다. 확정은 매니저가 병합 때 한다.

## 확인하지 못한 것과 이유

- 실제 에이전트가 한국어 약속을 따르고 표시를 쓰는지: 실제 에이전트를 띄우지 않는다(ADR 0012). 연동 미검증이다.
- 변경 검토 화면에서의 미확정 강조와 "값을 채워 반영": 범위 밖이다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`)을 PowerShell 도구에서 직접 돌렸다. 시험 병합 트리는 d6aac328, `-Brief ...\brief-v2.md -ChangeBase 2425ea4f35cab566460e2c3e77c682f85a52a76c`다. 시험 줄은 줄였다(698개 모두 ok):

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T062-agent-prompt\brief-v2.md; change-base=2425ea4f35cab566460e2c3e77c682f85a52a76c
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
[gate] START dependencies
[gate] Architecture: 13 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
[gate] START paths
[gate] Paths: 9 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
