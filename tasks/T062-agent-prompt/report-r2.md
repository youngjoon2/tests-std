# T062 r2 보고
- Instruction-Rev: 10
- task: T062-agent-prompt | round: 2 | status: done
- branch: task/T062-agent-prompt | commit: 2f35c40b781c3d9c67a620140c0be1df3442db53 | gate: PASS

## 변경 요약

- `brief-v2.md`의 결정에 맞춰 r1의 두 차단 사유를 해소했다. r1 커밋 `9a8a4e7768d9eaa4dd556ee4626f467308ee816c` 위에서 이어 작업했다.
- 미해석 행 시험을 강화했다. 인용 안 줄바꿈이 있는 행과 그 뒤의 겉보기 행에 적힌 번호를 TC·슬롯으로 각각 선택하면 `UnknownTestCase`·`UnknownSlot`이 반환된다. 전체 첨부는 BOM·CRLF·원문·동일 스냅샷·revision을 보존한다.
- 접점 문서의 미해결 설명을 v2의 범위 규칙으로 교체하고, 허용된 TC·슬롯 색인 1회 순회와 실제 비용을 명시했다. 소스 주석도 같은 기준으로 정리했다.
- r2 변경은 `src/prompt.rs`, `src/prompt/tests.rs`, `docs/interfaces/hbs_agent.md` 세 파일이다. 제품 동작과 공개 타입은 r1 구현 그대로이며 접점 1·HC-146·매니페스트·lock은 변경하지 않았다.
- v2 지시서로 실행한 gate가 통과했다. 전체 시험 675개 통과, 실패·ignore 없음. 작업 트리는 깨끗하다.

## 수용 기준별 근거

모든 기준은 `brief-v2.md` 기준이다. 아래 시험은 이번 gate에서 통과했다.

| 기준 | 근거 |
|---|---|
| 1 | `exact_context_has_two_text_blocks_and_snapshot_physical_lines`, `context_turn_preserves_prompt_and_blocks_only_marked_changes`: 손으로 쓴 문맥 전문과 가짜 에이전트 수신 블록의 바이트를 비교한다. 두 번째 블록은 사용자 원문이다. |
| 2 | `unreadable_rows_reject_tc_and_slot_selection_but_preserve_whole_attachment`: BOM과 CRLF가 있는 4개 물리 행을 손으로 센다. 인용 시작 행의 `(TC 1, Sequence 1)`과 그 뒤의 겉보기 행 `(TC 2, Sequence 3)`에 대해 TC·슬롯 선택 네 가지를 각각 오류로 확인한다. `WholeDocument`는 원문·스냅샷·revision을 그대로 보존한다. 떨어진 슬롯 행과 TC/문서 전체는 `exact_context_has_two_text_blocks_and_snapshot_physical_lines`, `selecting_a_tc_lists_every_slot_and_nonadjacent_row`, `adjacent_rows_are_compacted_using_physical_numbers`가 확인한다. |
| 3 | `every_invalid_scope_returns_its_cause_without_a_prompt`, `context_scope_errors_start_neither_resync_nor_prompt`: 없는 TC·슬롯, 중복, 겹침, 첨부 밖 ID를 각각 확인한다. 가짜 대화는 오류 호출 뒤 resync·pending 턴·프롬프트가 없음을 확인한다. |
| 4 | `context_accepts_exact_byte_budget_and_rejects_one_more_byte`: 손으로 쓴 형식으로 65,536바이트 성공, 65,537바이트 오류를 확인한다. |
| 5 | `no_attachments_still_have_promises_and_user_message_has_no_context_limit` 및 동일 입력의 블록 바이트 반복 비교. 가짜 대화의 다음 턴도 첨부 0개로 문맥을 새로 만든다. |
| 6 | `literal_markers_report_exact_target_lines_spans_and_untrimmed_reasons`, `malformed_prefixes_are_blocking_and_closers_never_cross_physical_lines`: 구간 인덱스·대상 물리 행·UTF-8 원문 위치·정확한 이유 또는 깨진 표시를 확인한다. |
| 7 | `base_only_unchanged_bom_and_other_notations_have_no_markers`: 삭제·기준 쪽·바뀌지 않은 행·BOM·다른 표기를 제외한다. |
| 8 | `marked_selection_is_atomic_and_lists_every_marked_change`: 모든 선택된 표시 구간을 원인에 담고 스냅샷·revision·행 ID·후속 ID 발급·undo·redo 내용을 유지한다. `same_proposal_can_apply_only_unmarked_changes_after_rejection`은 같은 제안의 정상 구간만 반영한다. |
| 9 | `context_turn_preserves_prompt_and_blocks_only_marked_changes`: 가짜 에이전트가 사본 2행에 표시를 쓰고 떨어진 4행을 고친다. 문맥 원문, 표시, 전체 반영 거절, 정상 구간만 반영 및 undo를 확인한다. |
| 10 | `arbitrary_utf8_and_many_nested_markers_are_deterministic`: 고정 seed UTF-8 조합 128개, 표시만 있는 입력, 닫힘 유무가 다른 중첩 표시 4,096개에서 panic 없이 개수·위치·결정성을 확인한다. |
| 11 | `docs/interfaces/hbs_agent.md` 12절: 공개 표면, 고정 문장 전문·근거, v2 범위 규칙·비용, 표시 규칙, 반영 오류 전후, 슬롯 단위 영향과 호출자가 가정하면 안 되는 항목을 명시했다. |
| 12 | gate PASS. 매니페스트·lock 변경 없음. |

## 설계 결정과 이유

### v2 결정의 적용

범위는 기존 `Document::test_cases()`에 있는 번호만 사용한다. 인용 안 줄바꿈으로 읽지 못한 구역의 번호를 원문에서 다시 읽거나 닫는 인용을 찾아 복구하지 않는다. 해당 TC·슬롯 선택은 원인 값이 있는 오류이며 다른 범위로 대체하지 않는다. 사용자가 `WholeDocument`를 명시하면 그 미해석 원문도 전체 사본에 보존된다(접점 1 §3.4, HC-146, T062 v2 수용 기준 2).

선택 범위 구성은 TC 색인을 한 번 순회하고 요청한 TC의 슬롯 색인을 각각 한 번 순회하여 조회 표를 만든다. 그 뒤 선택한 RowId와 물리 행 위치를 조회한다. 비용에는 첨부 이름·선택 목록, TC 색인 크기, 요청한 TC의 슬롯 수, 선택 행 수와 행별 위치 이진 탐색이 포함된다. 전체 문서 범위에서는 행·색인을 훑지 않는다. 원문 전체 재해석은 없다. v2에서 이 색인 순회를 허용했으므로 추가 조회 API나 캐시가 필요하지 않다.

`PreparedPrompt`가 문맥과 첨부를 함께 보관하고 `turn_with_context`가 같은 첨부를 기존 `turn`에 넘기는 설계는 유지한다. 범위 오류와 문맥 초과는 resync·전송 전에 반환한다. 사용자 메시지에는 새 한도를 두지 않고, 문맥의 64 KiB는 UTF-8 문자열 바이트 기준이다.

### 고정 문장 전문과 근거

각 행은 LF로 끝난다. 이후 첨부별 이름·범위, 또는 첨부가 없으면 `없음` 한 행을 더한다. r2에서 문장을 바꾸지 않았다.

```text
Studio 문맥
붙인 파일은 사용자 파일의 사본입니다. 변경은 사용자가 검토해 고른 구간만 원본 문서에 반영됩니다.
범위는 이번 턴에 붙인 사본의 물리 행 번호(1부터)를 가리키는 안내입니다. 파일 전체가 붙으며, 범위 밖 변경도 제안에 포함됩니다.
ID, payload, 기대값, 관측 시간처럼 모르는 값은 지어내지 말고 그 값 자리에 ⟦미확정: <이유>⟧를 쓰십시오. 예시값을 실제 DUT 값으로 채우지 마십시오.
명령 이름과 허용 키는 hbstudio-knowledge 지식 도구로 확인하십시오. 도구가 알려 주지 않는 것은 미확정으로 두십시오.
TC에 장비 초기화·실행·Flash를 자동으로 붙이지 마십시오.
붙인 파일과 범위:
```

| 문장 | 근거 |
|---|---|
| 사본·검토·선택 반영 | AI-1·AI-4, UX 8절 3·7·8, T062 결정 5.1 |
| 범위·물리 행·전체 사본 | T062 결정 4·5.2, 접점 1 §2, HC-149 |
| 모르는 값의 표시·DUT 예시 추측 금지 | AI-5, 문서 01 §3, UX 8절 5, T062 결정 2·5.3 |
| 명령 이름·허용 키의 지식 조회 | 문서 01 §5, T062 결정 5.4 |
| 장비 초기화·실행·Flash 자동 연결 금지 | AI-5, 문서 01 §3, T062 결정 5.5 |
| 제목·첨부 목록 | T062 결정 5의 Studio 문맥 구성 |

문장 상수와 근거 주석은 `src/prompt.rs`에 있다. 표시의 prefix·separator·suffix를 문맥과 검출이 공유한다. 지식 통로 이름은 `KNOWLEDGE_SERVER_NAME`을 session/new와 문맥이 공유한다. 설정·환경 변수로 바꾸지 않는다.

### 표시 읽기와 시험한 꼴

제안 생성 시 대상 변경 구간의 물리 행에서 `⟦미확정`의 모든 출현을 한 번 찾는다. 바로 뒤가 콜론이고 같은 행의 뒤쪽에 닫는 괄호가 있으면 첫 닫는 괄호까지의 이유를 다듬지 않고 원문 span으로 보관한다. 그 외는 `Malformed`다. 정상 표시는 전체 표시의 span, 깨진 표시는 확인된 prefix의 span을 제공한다. CSV·Params를 해석하지 않는다.

시험한 꼴은 셀 전체, Params 값, 인용된 셀과 이중 큰따옴표, 복수·중첩 표시, 앞뒤 공백·빈 이유, BOM·CRLF·CR·LF, 끝 줄바꿈 없음, 콜론 없음, 닫는 괄호 없음, 다른 물리 행의 닫는 괄호, 표시만 있는 원문, 많은 표시, 기준에만 있거나 바뀌지 않은 표시다. `[미확정]`·`TBD`·빈 칸은 이 표시가 아니다. 이유는 문자열 복사 대신 span으로 보관하고 닫는 괄호 iterator는 순방향으로만 이동한다.

반영은 낡음 → 선택한 구간의 표시 → 기존 문서 비교 엔진 순서다. 표시 구간 하나라도 있으면 Editor를 호출하지 않고 선택된 모든 표시 구간을 `Unconfirmed.changes`에 담는다. 원문·ID·revision·이력은 변하지 않는다.

## gate 출력

PowerShell에서 `. .\ops\env.ps1` 성공 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T062-agent-prompt\brief-v2.md`를 직접 실행했다. exit 0. cargo는 한 번에 하나, gate의 `-j 4`로 실행했다. 전체 675개 시험 통과, 실패·ignore 없음. 마지막 요약부 원문은 다음과 같다. 실패 부분은 없다.

```text
licenses ok, sources ok
[gate] START paths
[gate] Paths: 9 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

gate의 9개 경로는 기준 main부터 r1+r2 누적 변경이다. r2 자체는 3개 파일이다. `git diff --check`도 통과했다. 기존 가짜 대화 시험은 T040·T056 감독과 TS-12 폴더 정리를 사용하며 자기 프로세스 종료·작업공간·스냅샷 제거를 확인한다. 실제 AI 에이전트·hilbench·장비·데스크톱 입력·화면 읽기는 사용하지 않았다.

## 접점

T033부터 T062의 변경은 아래와 같다. r2에서 추가로 바꾼 공개 표면은 없다.

| 전(T033) | 후(T062) |
|---|---|
| `ApplyError::{Stale, Diff}` | `Unconfirmed { changes: Vec<usize> }` 추가 |
| 현재 제안의 선택 구간을 문서 비교 엔진에 전달 | 선택에 미확정 표시 구간이 있으면 반영 호출 전체 거절 |
| 미확정 표시의 위치·이유 표면 없음 | `Proposal::unknown_markers()`, `unknown_reason()`, `UnknownMarker`, `UnknownReason` 제공 |

`Proposal::apply`의 함수 시그니처는 유지한다. 제안은 이 함수로만 반영해야 한다. `proposal.diff()`를 `Editor::apply_diff`로 직접 넘기면 표시 거절과 낡음 검사를 건너뛴다. 슬롯 단위 선택에서도 표시 구간이 섞이면 호출 전체를 거절하며, 제외 후 다시 고르는 것은 화면의 책임이다.

T046의 `turn(Vec<Attachment>, &[Box<RawValue>])`는 유지하고 `turn_with_context`와 `ContextTurnError`를 추가한 상태다. `PreparedPrompt`, 범위 타입 및 `PromptError`로 IO 없는 문맥 구성을 제공한다. 다른 트랙은 `src/prompt/tests.rs`의 문맥·원문 fixture, `src/unknown.rs`의 표시·거절 fixture, `tests/conversation.rs`의 공개 호출 예를 재사용할 수 있다.

## 지시서와 다른 점, 남은 것

- v2 머리말과 직접 받은 r2 지시에 따라 r2 보고서를 작성하고 `brief-v2.md`로 검증했다. 하단 보고 예시에 남은 r1 표기보다 이번 회차 지시를 적용했다.
- r1의 다중 행 선택과 색인 비용에 대한 결정 대기는 모두 해소됐다. 남은 차단 항목은 없다.
- 화면·모델 연결, 제안 값을 채워 반영하는 화면, 범위 밖 변경 필터, 대화 메시지 분석, 실제 에이전트 점검은 지시서의 범위 밖이다.
- 이번 회차에 파일을 열고 쓰고 지우는 제품 코드나 시험 IO를 추가하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 의존성·매니페스트·lock 변경 없음. 외부 코드나 Zed 코드를 가져오지 않았다. 기존 접점·시험 fixture만 사용했다.

## "연동 미검증"으로 둔 가정

- 실제 에이전트가 한국어 약속과 표시를 따르는지, 범위 안만 고치는지, 장비 단계를 붙이지 않는지는 연동 미검증이다.
- 표시 없이 지어낸 값이나 대화 메시지로만 밝힌 불확실성은 검출하지 않는다. 표시가 없음을 값의 확정이나 hilbench 검사 성공으로 취급하지 않는다.
- 물리 행 번호는 턴 시작 사본의 좌표이며 편집 뒤 좌표나 외부 오류 줄 번호(HC-166)를 보장하지 않는다.
- 64 KiB는 Studio 정책이고 실제 에이전트의 수용량·이해·준수를 보장하지 않는다.
- 새 hilbench 가정은 추가하지 않았다. HC-146을 유지하며 Studio 표시 문법을 hilbench 문법으로 해석하지 않는다.

## 매니저에게 요청

추가 결정·의존성 요청 없음. v2 수용 기준으로 리뷰 가능한 상태다.

## 사용자 지시

> [dev-b] T062 r2: D:\hbstudio-wt\coord\tasks\T062-agent-prompt\brief-v2.md를 읽고 수행
