# T062 r1 보고
- Instruction-Rev: 10
- task: T062-agent-prompt | round: 1 | status: blocked
- branch: task/T062-agent-prompt | commit: 9a8a4e7768d9eaa4dd556ee4626f467308ee816c | gate: PASS

## 변경 요약

- 허용 경로 안의 구현을 커밋했다. 프롬프트 생성, 범위 검증, 미확정 표시 검출, 원자적 반영 거절, 가짜 대화 연결과 접점 설명을 추가했다.
- **전체 수용 완료는 아니다.** 수용 기준 2의 인용 안 줄바꿈을 포함한 레코드 선택은 현재 접점 1 계약과 충돌한다. 아래 차단 사유에 대한 매니저 결정이 필요하다.
- `PreparedPrompt`는 첨부 스냅샷에서 문맥과 사용자 원문 text 블록 둘을 만든다. `Conversation::turn_with_context`가 그 첨부를 그대로 기존 `turn`에 넘긴다. 범위 오류와 문맥 64 KiB 초과는 resync·전송 전에 반환한다.
- 제안을 거둘 때 대상 변경 행에서 표시를 한 번 읽어 저장한다. 선택에 표시가 든 구간이 있으면 `ApplyError::Unconfirmed`로 반영 전체를 거절한다. 기준·대상 원문과 `DocumentDiff`는 바꾸지 않는다.
- 새 시험 16개(프롬프트 순수 8, 표시·반영 순수 6, 감독 아래 가짜 대화 2)를 추가했다. gate의 전체 시험 675개가 통과했다. 실제 AI 에이전트, hilbench, 장비, 데스크톱 입력·화면 읽기는 사용하지 않았다.

## 수용 기준별 근거

| 기준 | 결과와 근거 |
|---|---|
| 1 | 충족. `prompt::tests::exact_context_has_two_text_blocks_and_snapshot_physical_lines`, `context_turn_preserves_prompt_and_blocks_only_marked_changes`. 손으로 쓴 문맥 전문과 가짜 에이전트의 수신 journal을 비교하며 사용자 공백·줄바꿈·Unicode를 보존한다. |
| 2 | **일부 미충족.** 떨어진 같은 슬롯, BOM·CRLF, TC 전체, 문서 전체, 이어진 물리 행 압축은 위 시험 및 `selecting_a_tc_lists_every_slot_and_nonadjacent_row`, `adjacent_rows_are_compacted_using_physical_numbers`로 확인했다. 인용 안 줄바꿈 레코드는 접점 1이 TC·슬롯으로 해석하지 않는다. `unknown_multiline_rows_remain_in_whole_attachment_without_inventing_membership`는 전체 첨부의 바이트 보존과 선택 오류를 확인하며, 요구된 여러 줄 레코드 선택의 성공 시험이 아니다. |
| 3 | 충족. `every_invalid_scope_returns_its_cause_without_a_prompt`는 없는 TC·슬롯, 중복, 양쪽 순서의 TC/슬롯 겹침, 첨부 밖 ID 등을 각각 원인 값으로 확인한다. `context_scope_errors_start_neither_resync_nor_prompt`는 다섯 필수 오류 뒤 파일이 쓰이지 않고 pending 턴이 없으며 다음 정상 응답까지 수신 프롬프트가 하나뿐임을 확인한다. |
| 4 | 충족. `context_accepts_exact_byte_budget_and_rejects_one_more_byte`: 손으로 쓴 형식에서 길이를 계산하여 65,536바이트 성공, 65,537바이트 오류를 확인한다. |
| 5 | 충족. `no_attachments_still_have_promises_and_user_message_has_no_context_limit` 및 첫 순수 시험의 반복 생성 바이트 비교. 가짜 대화의 다음 턴은 첨부 0개로 문맥을 새로 만들고 앞 파일 이름을 포함하지 않는다. |
| 6 | 충족. `literal_markers_report_exact_target_lines_spans_and_untrimmed_reasons`, `malformed_prefixes_are_blocking_and_closers_never_cross_physical_lines`. 아래 시험한 꼴 참조. |
| 7 | 충족. `base_only_unchanged_bom_and_other_notations_have_no_markers`: 삭제만 있는 구간, 기준 쪽에만 있는 표시, 바뀌지 않은 행, BOM만의 변경, 다른 표기를 제외한다. |
| 8 | 충족. `marked_selection_is_atomic_and_lists_every_marked_change`는 선택의 모든 표시 구간, 스냅샷 Arc 동일성, revision, 행 ID, undo·redo 양쪽 내용 및 거절 뒤 새 행 ID 발급을 확인한다. `same_proposal_can_apply_only_unmarked_changes_after_rejection`은 같은 제안의 표시 없는 구간만 반영하고 undo한다. |
| 9 | 충족. `context_turn_preserves_prompt_and_blocks_only_marked_changes`: 가짜 에이전트가 사본의 2행에 표시를 쓰고 떨어진 4행을 고친다. 프롬프트 두 블록, 정확한 사본, 제안 표시, 전체 거절, 정상 구간만 반영을 함께 단정한다. |
| 10 | 충족한 검증 범위. `arbitrary_utf8_and_many_nested_markers_are_deterministic`: 고정 seed의 UTF-8 조합 128개, 표시만 있는 입력, 닫힘 유무가 다른 중첩 표시 4,096개에서 panic 없이 위치·개수·결정성을 확인한다. 임의 입력 전부를 실행했다는 뜻은 아니다. |
| 11 | 문서 추가 완료. `docs/interfaces/hbs_agent.md` 12절에 표면, 고정 문장 전문, 범위·표시 규칙, 반영 전후와 호출자 금지 가정을 적었다. 기존 미구현 대조도 고쳤다. 여러 줄 레코드 선택의 미해결 차이를 숨기지 않았다. |
| 12 | gate PASS. 매니페스트·lock 변경 없음. |

## 설계 결정과 이유

### 스냅샷과 프롬프트

`PreparedPrompt::new(Vec<Attachment>, &[AttachmentScope], &str)`는 IO 없는 계산이다. 범위는 `WholeDocument` 또는 `Selected(Vec<ScopeItem>)`이고 항목은 `TestCase(u64)` 또는 `Slot(SlotKey)`다. 첨부마다 범위를 정확히 하나 요구한다. 누락·빈 선택을 전체 문서로 대체하지 않는다. 이름은 기존 순수 이름 검증 함수를 공유하고 JSON 문자열로 인용한다. 절대 경로·resource_link·파일 URI를 생성하지 않는다.

공개 읽기 메서드는 불변 참조다. `turn_with_context`는 소유한 첨부와 블록을 함께 꺼내 `turn`에 전달하므로 문맥의 스냅샷과 resync의 스냅샷이 어긋나지 않는다. 기존 `turn(attachments, blocks)`는 그대로 유지했다. 직접 호출하는 소비자는 설명 문서의 대응 계약을 지켜야 한다.

문맥 한도는 UTF-8 문자열 바이트 기준이다. 덧붙이기 전에 검사하며 자르지 않는다. 오류의 `size`는 처음 거절된 덧붙임까지의 크기이고, 끝까지 생성했을 가상 문맥의 총크기를 재계산하지 않는다. 사용자 메시지에는 새 한도를 추가하지 않는다. 기존 ACP/전송 한도는 그대로다.

### 고정 문장 전문과 근거

다음 각 행은 LF로 끝난다. 이후 첨부별 이름·범위, 또는 첨부가 없으면 `없음` 한 행을 넣는다. `src/prompt.rs`의 상수와 근거 주석이 단일 구현이다.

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
| 모르는 값과 표시·DUT 예시 추측 금지 | AI-5, 문서 01 §3, UX 8절 5, T062 결정 2·5.3 |
| 명령 이름·허용 키의 지식 조회 | 문서 01 §5, T062 결정 5.4 |
| 장비 초기화·실행·Flash 자동 연결 금지 | AI-5, 문서 01 §3, T062 결정 5.5 |
| 제목·첨부 목록 표기 | T062 결정 5의 Studio 문맥 구성 |

표시 문자열은 `UNKNOWN_MARKER_PREFIX/SEPARATOR/SUFFIX`에서 조합한다. 지식 통로 이름은 `KNOWLEDGE_SERVER_NAME` 한 상수를 session/new와 문맥이 공유한다. 설정·환경 변수로 바꾸는 길은 없다(ST-3·ST-4).

### 표시 읽기와 반영

대상 변경 구간의 물리 행 content에서 `⟦미확정`의 모든 출현을 찾는다. 바로 뒤가 콜론이고 같은 행의 뒤쪽에 닫는 괄호가 있으면 첫 닫는 괄호까지의 이유를 다듬지 않고 원문 span으로 보관한다. 그 외는 `Malformed`다. 정상 표시 위치는 전체 표시, 깨진 표시 위치는 확인된 prefix를 가리킨다. CSV·Params를 재해석하지 않는다.

닫는 괄호의 순방향 iterator를 공유하고 이유 문자열을 복사하지 않아 중첩된 표시도 원문 크기에 비례해 읽는다. 읽기는 `Proposal` 생성 시 한 번이다. 반영 시 다시 파일이나 원문을 읽지 않는다.

시험한 꼴: 셀 전체, Params 값, 인용된 셀과 이중 큰따옴표, 한 행의 복수 표시, 앞뒤 공백 및 빈 이유, BOM·CRLF·CR·LF, 마지막 줄바꿈 없음, 콜론 없음, 닫는 괄호 없음, 다른 물리 행의 닫는 괄호, 중첩 표시, 표시만 있는 원문, 많은 표시, 다른 표기, 기준에만 있는 표시, 바뀌지 않은 표시.

`apply`는 낡음 → 선택한 구간의 표시 → 기존 문서 비교 엔진 순으로 검사한다. `Unconfirmed.changes`에는 선택된 표시 구간 전부가 오름차순·중복 없이 들어간다. 하나라도 있으면 `Editor`를 호출하지 않는다. 값 채우기나 구간 내부 쪼개기는 추가하지 않았다.

## gate 출력

같은 PowerShell 호출에서 `. .\ops\env.ps1` 성공 뒤 지시서의 gate를 직접 실행했다. exit 0. cargo는 한 번에 하나, gate의 `-j 4`로 실행했다. 전체 시험 675개 통과, 실패·ignore 없음. 다음은 마지막 요약부 원문이다. 실패 부분은 없다.

```text
licenses ok, sources ok
[gate] START paths
[gate] Paths: 9 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

추가 확인: `git diff --check` 통과, 소스 LF, 매니페스트·lock 변경 없음. 새 가짜 대화 시험 두 개는 기존 T040·T056 감독 아래에서 수행됐고 `Tree::close`가 자기 프로세스 종료·작업공간·스냅샷 제거를 단정했다. 성공한 케이스 폴더는 기존 TS-12 감독이 정리한다.

## 접점

| 전 | 후 |
|---|---|
| T033 `ApplyError::{Stale, Diff}` | `Unconfirmed { changes: Vec<usize> }` 추가. 함수 시그니처는 그대로지만 exhaustive match 소비자는 새 오류를 처리해야 한다. |
| T033 현재 제안의 어떤 구간도 문서 엔진으로 전달 | 선택에 표시 구간이 있으면 반영 호출 전체 거절. 표시 없는 구간은 기존 계약대로 반영. |
| 표시 위치·이유 표면 없음 | `Proposal::unknown_markers()`, `unknown_reason()`, `UnknownMarker`, `UnknownReason` 추가. |
| T046 `turn(Vec<Attachment>, &[Box<RawValue>])` | 기존 표면 유지. `turn_with_context`와 `ContextTurnError`를 추가하여 첨부·범위·메시지를 함께 받음. |
| 호출자가 프롬프트 내용 전부 작성 | `PreparedPrompt`, `AttachmentScope`, `PromptScope`, `ScopeItem`, `PromptError`로 순수 문맥 생성 제공. |

소비자는 제안 반영에 `Proposal::apply`만 사용해야 한다. `proposal.diff()`를 `Editor::apply_diff`로 직접 넘기면 표시 거절과 낡음 검사를 건너뛴다. 슬롯 단위로 여러 구간을 모았을 때 표시 구간 하나가 섞여도 그 반영 전체가 거절된다. 표시 구간을 제외한 재선택은 화면의 일이다.

상대 트랙의 재사용 근거: `src/prompt/tests.rs`의 손으로 쓴 문맥·원문 fixture, `src/unknown.rs` 시험의 표시·혼합 구간 fixture, `tests/conversation.rs`의 두 새 공개 표면 호출 예. 제품 fixture나 실제 장비값을 추가하지 않았다. 확정 전의 추가 제안 표면이며, 접점 문서 12절에 함께 기록했다.

## 지시서와 다른 점, 남은 것

1. **차단: 여러 줄 레코드 선택.** `docs/interfaces/hbs_doc.md` §3.4는 여러 줄 CSV 레코드를 가정하지 않고 시작 행부터 파일 끝까지 `QuotedLineBreak`로 남겨 슬롯 해석을 중단한다. `crates/hbs_doc/tests/read_contract.rs::quoted_line_break_does_not_gain_unverified_semantics`는 `test_cases().is_empty()`를 요구한다. 따라서 T062 결정 4의 "hbs_doc이 읽은 번호만 사용"을 지키면서 수용 기준 2의 인용 안 줄바꿈 레코드를 선택하는 성공 사례를 만들 수 없다. 기존 공개 DTO는 Document 원문·색인을 변경할 수 없으며, 원문에서 번호를 따로 추측하면 결정 4와 정직성 규칙을 어긴다. 범위 밖 hbs_doc·HC-146은 수정하지 않았다.
2. **비용 제약의 차이.** 선택 범위를 만들 때 현재 `test_cases() -> &[TestCase]`를 한 번 순회해야 한다. 요청한 TC의 슬롯 조회 표를 한 번 만들고 선택 행만 방문하며 원문 전체는 훑지 않지만, 비용은 엄밀히 선택 개수·첨부 이름만에 비례하지 않는다. 전체 문서 범위는 행·색인을 순회하지 않는다. 정확한 비용을 접점 문서에 적었고 숨긴 캐시·다른 파서를 만들지 않았다.
3. 화면·모델 연결, 값 채워 반영, 범위 밖 변경 필터, 대화 메시지 분석, 실제 에이전트 점검은 지시서대로 남겼다.
4. 새 제품 파일 IO 코드는 없다. 기존 파일 이름 검증 함수의 crate 내부 가시성만 넓혔다. 새 가짜 대화 시험은 기존 `Tree`·peer·journal·감독의 파일 IO와 정리 경로를 재사용한다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·Cargo.toml·Cargo.lock 변경 없음. 외부 코드를 가져오지 않았다. Zed 소스나 다른 크레이트 소스를 열어 옮기지 않았다. 기존 `hbs_doc`, `serde_json`, 대화·시험 감독의 접점만 사용했다.

## "연동 미검증"으로 둔 가정

- 실제 에이전트가 한국어 약속을 따르고 표시를 쓰는지, 범위 안만 고치는지, 장비 단계를 붙이지 않는지는 연동 미검증이다.
- 표시가 없다고 모든 값이 확정된 것은 아니다. 표시 없이 지어낸 값과 대화 메시지로만 밝힌 불확실성은 검출하지 않는다.
- 행 번호는 턴 시작 사본의 물리 좌표이며 에이전트 편집 뒤 좌표나 hilbench 외부 오류 줄 번호(HC-166)를 보장하지 않는다.
- 64 KiB는 Studio의 문맥 한도이며 실제 에이전트의 수용량·약속 준수 보장이 아니다.
- 새 hilbench 동작을 가정하지 않았다. 표시 문법은 Studio의 반영 제한 약속이다. HC-146 변경은 임의로 제안 구현하지 않고 아래 결정 요청으로 남긴다.

## 매니저에게 요청

1. 수용 기준 2의 여러 줄 CSV 선택을 현 접점 1에 맞게 "미확정 행은 전체 첨부로만 보존하고 선택은 오류"로 조정할지, 또는 코어 트랙에서 HC-146 및 접점 1을 변경한 뒤 T062를 잇도록 할지 결정이 필요하다. 현 상태를 전체 수용 완료로 병합 승인 요청하지 않는다.
2. 선택 범위 구성에 기존 TC·선택 TC의 슬롯 색인 1회 순회를 허용할지, 엄밀한 선택 크기 비례가 필요하면 코어의 번호별 조회 접점을 별도 작업으로 제공할지 결정이 필요하다.
3. 접점 9의 새 표면과 T033 반영 오류 변경을 리뷰 후 확정해 주기 바란다. 새 의존성 요청은 없다.

## 사용자 지시

> [dev-b] T062 r1: D:\hbstudio-wt\coord\tasks\T062-agent-prompt\brief.md를 읽고 수행
