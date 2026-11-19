# T124 AI-2b 변경 검토 패널(뷰만): 슬롯 단위 수락·거절, 미확정값, 한 번의 반영 (새 `hbs_view_review`)
- task: T124-review-panel | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T124-review-panel | base: main@b1b5778c75a98c2892a19fb742404d3682c62bd1 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체
- 매니저(14:2x): 초안 그대로 배분한다. 새 패키지 이름은 `hbs_view_review`다. 같은 때 T122(dev-b, 리뷰 중)가 `crates/hbstudio/Cargo.toml`과 `Cargo.lock`의 hbstudio 항목을 바꿨다. 이 작업은 워크스페이스 members와 `Cargo.lock`에 새 패키지만 더한다. 나중에 병합되는 쪽이 rebase로 맞춘다.

**배분 시점.** AI-2a(T121)는 main b1b5778에 병합됐다. 담당 예정 dev-b의 T122(조립 5차) 뒤에 배분한다. 이 초안은 main b1b5778의 코드와 접점 2 문서 23절로 대조했다(`reviewer.md` 2절).

**나눔.** AI-2(변경 제안 검토)는 둘이다. 이 문서는 둘째다.
- AI-2a(T121, 병합됨, 모델만): 슬롯 검토 단위와 요약 수, 수집·반영 결과의 사람 문구, 프로세스 없는 제안 대본(`hbs_project::proposal_review`, 23절)
- **AI-2b(이 작업, 뷰만)**: 새 변경 검토 패널
- **뒤의 것**: 대화 패널의 변경 요약 막대(대화 패널 작업), 실행 파일 등록과 "검토 열기" 키(조립 차수)

새 패키지 이름은 `hbs_view_review`를 제안한다. 매니저가 배분 때 정하고, 바꾸면 경로 줄도 함께 바꾼다.

대조한 것
- **표면**: 이 작업이 기대는 것은 모두 공개되어 있고 코드로 확인했다(문제 2). 화면은 모델을 바꾸지 않는다.
- **의존**
  - 구간의 종류(`hbs_doc`의 `ChangeKind`·`ChangePart`)를 가르려면 `hbs_doc`을 이름으로 써야 한다. `hbs_project`는 그 타입을 다시 내보내지 않는다(grep). `proposal_review`에도 구간 종류의 준비 문구는 없다.
  - 슬롯은 `ReviewSlot.description`을 쓰면 `SlotKey`를 이름으로 쓸 필요가 없다.
  - 같은 꼴의 `hbs_view_problems` 매니페스트가 gpui·`hbs_ui`·`hbs_project`·`hbs_doc`과 dev 의존 gpui `test-support`·`gpui_platform`·`futures`를 쓴다. 새 외부 패키지는 없다.
- **경로 밖 시험**: 새 패키지 하나라 경로 밖 시험이 단정하는 동작을 바꾸지 않는다.
- **겹침**
  - `hbs_view_conversation`을 고치지 않는다. 같은 대화 서비스를 읽기만 한다.
  - 워크스페이스 `Cargo.toml` members와 `Cargo.lock`에 새 패키지를 더한다. 다른 작업의 새 패키지와는 다른 항목이라 함께 갈 수 있다(사용자 결정 13:2x). 나중에 병합되는 쪽이 rebase로 맞춘다.
  - 접점 문서는 고치지 않는다.

## 문제

1. **AI 변경 제안을 검토할 화면이 없다**
   - 요구: AI-4·AI-5, AC-1.5, `roadmap.md` M5("슬롯 단위로 수락·거절·되돌리기, 미확정값 표시"), `overview.md` 8장 AI
   - `ux.md`
     - 2절: 변경 검토 패널은 하단이다.
     - 8절 7~8: "변경 검토 패널에 미확정값과 변경 비교가 보인다. 슬롯 단위로 수락·거절한다." "사용자가 확정하면 수락한 부분만 한 번에 되돌릴 수 있는 편집 하나로 반영된다."
     - 8.1절: 수락·거절 키는 Zed 배치 [출발점]
   - `zed-reference.md` 4.3절: 단위만 슬롯으로 다르고 모양은 같다. 되돌리기는 "확정한 것은 한 번에 되돌릴 수 있는 편집 하나"이고 그대로 둔다.
2. **지금 표면**(main b1b5778과 대조했다)
   - **대화 서비스**(17.5절)
     - `snapshot().turns`의 `CompletedTurn { id, result: Result<Arc<TurnReport>, TurnFailure>, controls, proposals: BTreeMap<AttachmentId, Arc<Proposal>> }`, `dropped_turns`
     - `draft(turn)`의 첨부 `info()`: `AttachmentInfo { id, name, stamp, scope }`. `name`은 작업공간 이름(`document-<ID>.csv`)이다. 사용자 문서는 `stamp`의 문서 ID로 프로젝트의 열린 문서에서 찾는다(T118 칩과 같은 길).
     - `proposal_availability(turn, attachment, cx) -> Result<ProposalAvailability, Rejection>`: Current / Stale / DocumentClosed. 부를 때 계산한다. 문서가 바뀌어도 대화 서비스가 따로 알리지 않는다.
     - `apply(turn, attachment, selected, cx) -> Task<ApplyResult>`: 기존 문서 명령을 한 번 보낸다. 선택 구간은 한 이력 단계다. 반환 Task를 놓아도 명령은 남는다. `last_apply()`는 마지막 결과 하나다(어느 제안의 것인지는 담지 않는다).
     - 턴 실패는 `TurnFailure::description()`(T118)
     - 문서 되돌리기는 `DocumentCommand::Undo`다. 기준 revision을 받지 않는다. 원문 뷰와 슬롯 뷰가 자기 키로 보낸다.
   - **검토 자료**(`hbs_project::proposal_review`, 23.1·23.2절)
     - `prepare(&BackgroundExecutor, Arc<Proposal>) -> Task<ProposalReview>`. 제안마다 한 번, render 밖
     - `ProposalReview`: `proposal()`, `units() -> &[ReviewUnit]`(파일 차례), `summary() -> &ReviewSummary`, `unit_for_change(index) -> Option<usize>`, `marker(index) -> Option<MarkerText>`
     - `ReviewUnit { changes(오름차순), slots: Vec<ReviewSlot>, rows, row_description, unknown_markers }`, `blocked_reason()`(미확정이면 `UNCONFIRMED` 문구), `slot_notice()`(슬롯이 없으면 "슬롯 없음")
     - `ReviewSlot { key, in_base, in_target, description }`: 어느 쪽 슬롯인지 "기준·대상" 문구까지 준비되어 있다.
     - `MarkerText { change_index, target_line(1부터), reason: Option<&str>(원문), description }`. None은 "깨진 미확정 표시"다.
     - `ReviewSummary { slots, rows, units, unknown_markers, description }`: "변경 제안: 슬롯 N개, 행 M개 · 검토 단위 U개 · 미확정 표시 K개"
     - **번호**: 구간·단위·표시 인덱스는 0부터, 물리 행 번호는 1부터다(23.1절).
   - **사람 문구**(23.3절)
     - `collection_text(&TurnReport) -> CollectionText { description, documents: Vec<CollectedDocumentText>, extras: Option<ExtraListingText>, extra_groups: Vec<ExtraGroupText> }`
       - `CollectedDocumentText { id, name, base_revision, result: DocumentResultText { description, raw_excerpt } }`. `raw_excerpt`는 원시 바이트다(글자로 바꾸지 않음).
       - `extras`가 None이면 목록이 수집되지 않은 것이지 빈 목록이 아니다.
       - `extra_groups`와 원본 목록은 같은 관찰의 두 표현이다. 합쳐서 항목 수를 이중으로 세지 않는다.
       - 제안 밖 자료에는 늘 `EXTRA_NOTICE`("제안에 들지 않음: Studio가 반영하지 않음")와 `EXTRA_ORIGIN`("에이전트가 만들었다고 단정하지 않음")이 붙는다.
     - `availability_description(&ProposalAvailability)`
     - `apply_result_description(&ApplyResult, Option<&ProposalReview>)`: 반영됨/변경 없음/낡음/미확정 거절/비교 엔진 거절/서비스 거절/요청 거절. 미확정 거절은 "미확정값으로 반영 전체 거절 · 구간 N (검토 단위 M)"이고 **N과 M은 0부터**다. 검토 자료를 주지 않으면 "검토 단위 제공 안 됨"이다.
   - **대본과 fixture**(23.4절)
     - 제품 코드: `ScriptStep::Collect { response, edits: Vec<ScriptEdit> }`. `ScriptEdit`는 WriteAttachment / RemoveAttachment / ResizeAttachment / ExtraFile / ExtraDirectory다. 실제 `Workspace::collect`의 결과로 턴을 끝낸다. 견본이 쓴다.
     - 시험용 공유 fixture `crates\hbs_project\fixtures\proposal_review.rs`(`#![cfg(test)]`): `Scene::new(base)`, `target(text)`, `collect(edits)`, `proposal()`, `close()`, 상수 `HEADER`·`BASE`·`TARGET`·`RESPONSE`. `fixtures\conversation.rs`를 `#[path]`로 넣는다.
     - 대본으로 만들 수 없는 장면: 수집 전체 실패, 제안 밖의 링크·기타 종류, 읽지 못함. 그 문구는 모델 시험이 값을 직접 만들어 확인했다(23.4절). 대본의 "앞선 준비 실패" 묶음은 시험되지 않은 길이다(T121 리뷰 관찰 1).
3. **모델이 주는 반영의 꼴**
   - 제안 하나는 한 번 반영하면 revision이 바뀌어 낡는다. 같은 제안의 나머지를 두 번째로 반영할 수 없다(`hbs_agent` 6절, `hbs_doc` 8.3절).
   - 그래서 Zed처럼 수락할 때마다 바로 적용하면 둘째 수락부터 거절된다. 슬롯마다 수락·거절을 표시해 두고, 확정할 때 한 번에 반영해야 한다(`ux.md` 8절 8의 "사용자가 확정하면").
4. **번호가 어긋날 수 있다**(T121 리뷰 관찰 3)
   - 모델의 반영 문구는 구간과 검토 단위를 0부터 센다("구간 5 (검토 단위 4)").
   - 화면이 단위를 1부터 세면, 같은 단위가 문구에서는 4이고 화면에서는 5가 된다. 사용자가 거절된 단위를 잘못 찾는다.

정해진 것(다시 정하지 않는다)
- 반영은 `apply` 한 길이다. 화면이 Editor에 직접 적용하거나 diff를 따로 넘기지 않는다(17.5절, 23절 머리).
- 자동 수락은 없다. 취소한 턴의 제안도 사용자가 고를 때만 반영한다(17.5절).
- 미확정 표시가 든 구간은 반영하지 않는다. 표시를 값으로 채우지 않는다(AI-4·AI-5).
- 검토 단위의 묶음과 요약 수의 정의는 23절이다. 화면이 다시 묶거나 다시 세지 않는다.
- 도구 카드의 diff는 에이전트 보고이고 변경 제안이 아니다(17.8절).

## 목표

1. 사용자가 턴마다 첨부 문서별 변경 제안을 슬롯 단위로 보고, 단위마다 수락·거절을 정한다.
2. 미확정값과 반영할 수 없는 이유가 보이고, 그 단위는 수락할 수 없다.
3. 확정하면 수락한 단위만 한 번의 편집으로 반영되고, 문서의 되돌리기 한 번으로 돌아간다. 낡거나 닫힌 제안은 그렇다고 보이고 반영할 수 없다.

## 매니저 결정

1. **나눔**
   - 이 작업: 새 뷰 패키지, 그 시험·견본·README, 워크스페이스 members 한 줄과 lock
   - 모델, 다른 뷰(대화 패널 포함), 키트, 셸, 실행 파일, 공유 fixture는 바꾸지 않는다. 모자라면 멈추고 보고한다.
   - 조립이 한 줄로 쓸 공개 생성 함수와 키 등록 함수를 둔다.
     - 생성 함수는 그 창의 Workspace, `Entity<ConversationService>`, 모양 객체를 받는다.
     - 뷰가 대화 서비스를 만들지 않는다. 생성자·render에서 키를 등록하지 않는다.
2. **갈래와 문구의 출처**(C2 결정 3)
   - 가를 수 있는 것: `hbs_project`의 enum(`ProposalAvailability`), 순수 계층의 `ChangeKind`·`ChangePart`
   - `DocumentResult`, `UnknownReason`, `ApplyError`, `ServiceError`·`OperationResult`의 안쪽, `WorkspaceError`, `ExtraEntry`의 종류 같은 IO 유래 값은 가르거나 `{:?}`로 보이지 않는다.
   - 보이는 글
     - 23.3절의 문구 함수와 상수
     - `ReviewUnit`·`ReviewSlot`·`ReviewSummary`·`MarkerText`의 준비된 문구
     - 원문(구간의 글, 미확정 이유, 경로)
   - 원문은 다듬지 않는다. `raw_excerpt`는 바이트로 보인다(16진수 등). 대체 문자로 글자를 만들지 않는다.
3. **목록**
   - 완료 턴마다 `collection_text`의 결과를 보인다. 턴의 차례(최근 위 또는 아래)는 네가 정해 적는다.
   - 턴이 실패했으면(`result`가 Err) `TurnFailure::description()`을 보인다.
   - **첨부 문서마다**
     - 어느 사용자 문서인지: 열려 있으면 그 경로, 닫혔으면 그 사실과 작업공간 이름
     - 제안이면 요약(`summary().description`)과 검토 단위 목록
     - 제안이 아니면 그 수집 결과의 문구. UTF-8 아님이면 원시 발췌 바이트도 보인다.
   - **턴마다**
     - 취소한 턴이면 그 사실
     - 제안 밖 항목: `extras`(None이면 수집 안 됨), `extra_groups`, 늘 붙는 두 안내. 이중으로 세지 않는다.
   - 밀린 턴 수(`dropped_turns`)가 있으면 보인다.
4. **지금 쓸 수 있는지**
   - 제안마다 `availability_description`의 문구를 보인다(지금 / 낡음 / 문서 닫힘).
   - 문서 편집, 다시 읽기, 문서 닫기, 프로젝트 바꾸기 뒤에 바로 바뀐다. 어떻게 알아챌지는 네가 정한다. 타이머·폴링은 쓰지 않는다.
   - 낡음·닫힘이면 반영이 비활성이고 이유가 보인다. 낡은 제안의 내용과 단위는 계속 볼 수 있다.
5. **단위마다 수락·거절**
   - 단위마다 수락 / 거절 / 정하지 않음을 표시한다. 처음은 정하지 않음이다.
   - 슬롯은 `ReviewSlot.description`으로, 슬롯이 없으면 `slot_notice()`로 보인다. 슬롯이 여럿인 단위는 한 구간이 걸쳐 함께 수락·거절된다는 이유를 보인다.
   - `blocked_reason()`이 있는 단위는 수락할 수 없다. 그 단위의 표시마다 `marker(i)`의 대상 줄 번호와 이유 원문을 보인다. 이유가 None이면 "깨진 미확정 표시"다.
   - 전체 수락은 수락할 수 없는 단위를 건너뛰고 건너뛴 수를 보인다. 전체 거절과 표시 지우기를 둔다.
   - 표시는 화면의 상태다. 표시할 때 모델에 아무것도 보내지 않는다.
6. **번호**(문제 4)
   - 모델 문구를 그대로 쓴다. 화면이 반영 문구를 고쳐 쓰거나 번호를 다시 매기지 않는다.
   - 화면이 검토 단위나 구간에 번호를 보이면 모델과 같은 0부터의 번호를 쓴다. 문구의 "검토 단위 M"과 화면의 단위 M이 같은 단위다. 1부터 다시 세지 않는다.
   - 번호 옆에 "0부터"임을 알 수 있게 할지(머리의 안내 등)는 네가 정한다.
7. **반영(확정)**
   - "반영"은 수락한 단위들의 `changes`를 모아(오름차순, 중복 없이) 그 제안의 `apply`를 한 번 부른다.
   - 수락한 단위가 없거나 지금이 아니면 비활성이다.
   - 보낸 뒤 결과가 올 때까지 같은 제안의 반영을 다시 보내지 않는다.
   - 결과는 `apply_result_description(결과, Some(그 제안의 검토 자료))`로 보인다. 그 결과가 어느 제안의 것인지 함께 보인다.
   - 반영 뒤 그 제안은 낡음이 된다. 어느 단위를 반영했는지, 남은 단위는 같은 제안으로 다시 반영할 수 없다는 것이 보인다.
   - **되돌리기**: 패널에 따로 두지 않는다(매니저 확인, 2026-11-19). 반영 결과 곁에 "문서의 되돌리기 한 번으로 이 반영 전체가 돌아감(원문·슬롯 뷰)"을 보인다.
     - 이력은 하나다(DOC-6).
     - 문서의 Undo 명령은 기준 revision을 받지 않는다. 그래서 패널 단추가 반영 뒤의 다른 편집을 되돌릴 수 있다.
8. **변경 원문**
   - 단위를 펼치면 구간마다 다음을 보인다.
     - 종류(추가·삭제·변경, BOM)
     - 기준·대상의 물리 행 번호
     - 기준 원문과 대상 원문(`base_text`·`target_text` 그대로, 줄바꿈 포함)
     - 단위의 `row_description`
   - 공백·인용·CRLF·BOM을 다듬지 않는다. 줄바꿈의 종류를 어떻게 보일지는 네가 정한다.
   - 대상 원문에서 미확정 표시의 자리를 구분해 보인다. 색만으로 구분하지 않는다(`ux.md` 3절).
   - 고정 높이 행의 가상 목록이다. 줄 나누기는 render 밖에서 한다.
   - 패널 머리에 "Studio가 턴 뒤 기준 revision과 행 단위로 비교한 변경 제안 · 도구 카드의 diff(에이전트 보고)와 다름"을 둔다.
9. **키**
   - 패널 문맥 키([출발점], `ux.md` 8.1절): 지금 단위 수락 Alt+Y, 거절 Ctrl+Alt+Z, 전체 수락 Shift+Alt+Y, 전체 거절 Shift+Alt+Z
   - Zed와 달리 이 키들은 표시다. 반영은 "반영"뿐이다(문제 3).
   - 키 등록 함수는 패널 문맥에만 묶는다. 조립이 키트의 입력 키맵보다 먼저 부른다(대화 패널과 같은 꼴).
   - 모든 동작은 Tab·Enter·Space로도 된다. 디버거 예약 키(F5·F6·F9·F10·F11)와 셸 키를 쓰지 않는다.
   - "검토 열기"(Ctrl+Shift+R)는 조립 차수의 일이다(원문 뷰의 다시 읽기와 같은 키라 그때 정한다. 매니저 확인).
10. **비용**(PF-1·PF-2·PF-3)
    - render에 IO·정렬·원문 나누기·문구 만들기가 없다.
    - 검토 자료는 제안마다 한 번 `proposal_review::prepare`로 백그라운드에서 준비한다. 같은 `Arc<Proposal>`이면 다시 준비하지 않는다. 수집·반영 문구도 render 밖에서 준비한다.
    - 큰 제안(1만 행)에서도 그리는 행은 보이는 범위에 비례한다. 타이머가 없다.
11. **견본**: `examples\` 아래 견본 하나(T113·T118 견본의 꼴)
    - 공개 `ScriptBackend`와 `ScriptStep::Collect`, 가짜 지식으로 장면을 메뉴로 고른다. 시험용 fixture는 견본에서 쓸 수 없다(`#![cfg(test)]`).
    - 장면
      - 미확정 표시(깨진 표시 포함)가 든 제안, 두 슬롯에 걸친 구간, 번호 바꾸기, BOM·주석만 바뀐 구간
      - 바뀌지 않음, 없어짐(RemoveAttachment), UTF-8 아님(WriteAttachment), 크기 한도 초과(ResizeAttachment), 제안 밖 파일·폴더(ExtraFile·ExtraDirectory)
      - 낡음(편집 뒤), 문서 닫힘
      - 반영과 되돌리기
    - 대본으로 만들 수 없는 장면(수집 전체 실패, 링크·기타 종류, 읽지 못함)과 시험되지 않은 "앞선 준비 실패" 묶음은 넣지 않는다.
    - 반영 결과를 견본에서 확인할 수 있게 문서 바이트나 원문을 보인다(방식은 네가 정한다).
    - 창 제목과 패널 머리에 "가짜 자료"를 보인다. 실제 에이전트·지식 통로·사용자 설정·실제 Local AppData를 쓰지 않는다. 자리는 견본 실행 파일 옆의 새 폴더다.
12. **담당과 리뷰.** 담당은 dev-b다. 리뷰는 reviewer-hbstudio-3이고 깊이는 전체다(새 모듈, 미확정값과 반영의 정직성). 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(실제 에이전트 금지, 창·입력·화면 읽기 금지), 4절 규칙 4, 8절, 9절
- `docs\spec\requirements.md` AI-4·AI-5와 그 아래 수용 문장, AC-1.5, DOC-6. `docs\roadmap.md` M5. `docs\spec\ux.md` 2절, 3절(고정 어휘), 8절·8.1절. `docs\spec\zed-reference.md` 4.3절
- `docs\architecture\quality-rules.md` PF-1·PF-2·PF-3, FB-2·FB-5, TS-1·TS-12
- `docs\interfaces\hbs_project.md` 17절(특히 17.5·17.8), 23절 전부. `docs\interfaces\hbs_agent.md` 6·11.4·12.3~12.5절. `docs\interfaces\hbs_doc.md` 8절
- 조율 폴더 `tasks\T121-proposal-review-model\`의 지시서·보고·리뷰(관찰 1·3), `tasks\T118-conversation-panel-2\`의 보고(칩의 사용자 문서 이름)
- `crates\hbs_project\src\proposal_review.rs`·`proposal_review\text.rs`, `src\conversation\`(mod.rs, types.rs, script.rs), `fixtures\proposal_review.rs`, `tests\proposal_review.rs`
- `crates\hbs_view_conversation\`(키 등록 함수와 견본의 꼴, 칩의 사용자 문서 이름), `crates\hbs_view_problems\`(새 뷰 패키지의 꼴)

## 제약

### 수정 가능 경로
- crates/hbs_view_review/**
- Cargo.toml
- Cargo.lock

### 이번에 허용하는 보호 경로
- crates/hbs_view_review/Cargo.toml (새 패키지의 매니페스트)
- Cargo.toml (워크스페이스 members에 새 패키지 한 줄)
- Cargo.lock (새 패키지 항목만. 새 외부 패키지는 없다)

### 접점
- 쓰는 접점: 접점 2(17절 대화 서비스, 23절 검토 자료), 접점 9(`hbs_agent`의 제안. `hbs_project`가 다시 내보낸 이름으로), 접점 1(`hbs_doc` 8절), 위젯 키트(접점 3: 단추, 가상 목록, 툴팁, 키 등록 의무)
- 제안할 접점: 없다. 생성 함수와 키 등록 함수는 패키지 README와 보고서에 적는다. 조립 차수가 쓴다.

### 승인된 의존성 변경
- **새 패키지**
  - 일반 의존: gpui, `hbs_ui`, `hbs_project`, `hbs_doc`(경로 의존)
  - dev 의존: gpui `test-support`, `gpui_platform`(견본의 실제 창), `futures`(=0.3.34, 기본 기능 없이 `std`·`async-await`·`executor`)
  - `[[example]]` 하나(`test = true`)
  - 대조한 꼴은 main의 `hbs_view_problems` 매니페스트다.
  - gate가 뷰에서 순수 계층·`hbs_project`·`hbs_ui`·`hbs_shell`로의 의존을 허용한다. `hbs_agent`·`hbs_rpc`·`hbs_hilbench`에는 의존하지 않는다.
- 새 외부 패키지는 없다. `hbstudio`의 매니페스트는 바꾸지 않는다(조립 차수).

### 범위 밖
- 실행 파일 등록, "검토 열기" 키, 패널 사이 포커스 이동(조립 차수)
- 대화 패널의 변경 요약 막대(대화 패널 작업)
- 모델·대화 서비스·공유 fixture의 변경, 검토 단위의 다른 묶음, 반영 문구의 번호 매김 변경
- 패널의 따로 된 되돌리기 단추, 미확정 표시를 값으로 채워 반영하기, 구간 안을 나눠 고르기
- 저장 전 변경 비교(DOC-7), 형식 문서(`.hbtc`)의 제안(F5)

### 그 밖의 제약
- **기존 시험**: `hbs_project`·`hbs_agent`·`hbs_view_conversation`의 시험이 그대로 통과한다(이 작업은 그 패키지를 바꾸지 않는다).
- **공유 fixture**
  - `crates\hbs_project\fixtures\proposal_review.rs`를 `#[path]`로 쓰고 고치지 않는다. 더 필요한 가짜 자료는 이 패키지의 시험·견본 안에 둔다.
  - 그 fixture가 `fixtures\conversation.rs`를 `#[path]`로 넣는다. 같은 시험 크레이트에 같은 파일을 두 번 넣으면 clippy `duplicate_mod`로 막힌다(T116·T117 보고).
- **프로세스**: 시험과 견본은 대본(`ScriptBackend`, `Collect`)과 메모리 지식만 쓴다. 에이전트·지식 통로·hilbench를 띄우지 않는다.
- **창과 입력**: gate의 시험은 gpui 시험 플랫폼이다. 시험 플랫폼 안의 가짜 키·클릭은 허용한다. 실제 창, 데스크톱 입력, 화면·창 상태 읽기는 쓰지 않는다. 견본을 띄우지 않는다.
- **사용자 정보**: `target\` 아래 가짜 자리만 쓰고 지운다(TS-12). fixture에 실제 경로를 넣지 않는다.
- **빌드**: gate는 `tools\gate.ps1`을 그대로 돌린다(`-j 2`, T080). gate 밖의 cargo도 `-j 2`다. 자기 worktree의 cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 부품의 모양과 배치, 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**
   - 변경은 수정 가능 경로뿐이고, 매니페스트·lock은 승인된 변경뿐이다.
   - 새 패키지 소스에 `hbs_agent`·`hbs_rpc`·`hbs_hilbench` 글자와 `{:?}` 표시가 없다(리뷰어가 grep으로 확인).
   - IO 유래 값(결정 2)을 가르지 않는다(리뷰어가 코드로 확인).
2. **목록**(결정 3). 공유 fixture와 대본(`Collect`)으로 확인한다.
   - 첨부 문서별 결과가 보인다: 제안이면 요약과 단위, 아니면 수집 결과 문구(바뀌지 않음, 없어짐, UTF-8 아님과 발췌 바이트, 크기 한도 초과)
   - 열린 문서의 경로가 보이고, 닫은 뒤에는 닫혔다는 사실과 작업공간 이름이 보인다.
   - 취소한 턴의 제안이 그 사실과 함께 보이고, 저절로 수락되지 않는다.
   - 제안 밖 파일·폴더가 두 안내와 함께 보인다. 원본 목록과 경로별 묶음에 같은 항목이 있어도 한 번만 센다.
3. **지금 쓸 수 있는지**(결정 4)
   - 대본의 턴이 끝난 직후: 지금
   - 그 문서를 편집한 뒤, 다른 바이트로 다시 읽은 뒤: 낡음. 반영이 비활성이고 이유가 보인다.
   - 문서를 닫은 뒤, 프로젝트를 바꾼 뒤: 문서 닫힘
   - 유휴에서 가짜 시각을 진행해도 그리기가 늘지 않는다.
4. **단위**(결정 5)
   - fixture의 `BASE`→`TARGET` 장면에서 단위·슬롯·이유가 보인다: 걸친 구간, 번호 바꾸기(기준·대상 슬롯), 떨어진 같은 슬롯, 슬롯 없는 구간(BOM, 주석·빈 행)
   - 미확정 표시가 든 단위는 단추로도 키로도 수락되지 않는다. 표시의 대상 줄 번호와 이유 원문(앞뒤 공백·CSV 인용 그대로)이 보이고, 깨진 표시는 "깨진 미확정 표시"다.
   - 전체 수락이 그 단위를 건너뛰고 건너뛴 수가 보인다.
   - 수락·거절을 표시해도 문서의 revision이 그대로이고 반영 결과가 생기지 않는다.
5. **번호**(결정 6)
   - 화면이 보이는 단위 번호가 `unit_for_change`의 값과 같다(0부터).
   - 표시가 든 구간을 고른 반영의 결과 문구(모델이 만든 "구간 N (검토 단위 M)")를 패널에 보이면, 패널에서 M으로 보이는 단위가 그 구간 N을 담은 단위다. 이를 확인하는 시험이 있다(그 결과를 어떻게 만들지는 네가 정한다. 패널의 반영은 그런 선택을 보내지 않는다).
   - 패널은 모델의 반영 문구를 고쳐 쓰지 않는다(문구가 모델 함수의 결과와 같다).
6. **반영**(결정 7)
   - 수락한 단위가 없으면 반영이 비활성이다.
   - 두 단위를 수락하고 하나를 거절한 뒤 반영하면 `apply`가 한 번이고, 그 두 단위의 `changes`만 오름차순·중복 없이 실린다. 문서 바이트는 그 구간만 바뀌고 나머지가 그대로다.
   - 문서의 되돌리기 한 번으로 원래 바이트로 돌아간다. 되돌리기 안내가 보인다.
   - 결과 문구가 그 제안 곁에 보인다. 반영 뒤 그 제안은 낡음이고, 반영한 단위가 보인다.
   - 결과가 오기 전에 다시 눌러도 둘째 요청이 가지 않는다.
7. **변경 원문**(결정 8)
   - 구간의 기준·대상 원문이 바이트 그대로 보인다(CRLF, BOM, 앞뒤 공백, 인용 포함).
   - 미확정 표시의 자리가 색 없이도 구분된다.
   - "변경 제안"과 "에이전트 보고" 구분 안내가 보인다.
   - 위의 글과 2·4·5·6의 글은 화면에 그려진 것으로 확인한다. 그려지지 않으면 시험이 실패한다(T115 r2 F2, T118 r1 F1과 같은 빈틈을 두지 않는다).
8. **비용**
   - 1만 행 제안에서 만드는 행이 보이는 범위에 비례한다.
   - 검토 자료 준비가 render 밖에서 제안마다 한 번이다.
9. **키보드**
   - Tab·Enter·Space만으로 2~7의 흐름이 된다.
   - 패널 문맥에서 Alt+Y·Ctrl+Alt+Z·Shift+Alt+Y·Shift+Alt+Z가 결정 9대로 동작한다. 새 앱 바인딩이 없다.
10. **견본**: 컴파일되고 시험된다(`test = true`). 결정 11의 장면이 메뉴에 있다.
11. **견본 점검표**(사용자 확인 필요, 10분. 실행 파일 점검은 조립 차수 뒤)
    - 단위의 수락·거절 표시와 키, 미확정 단위의 막힘과 이유
    - 걸친 슬롯의 안내, 번호 바꾸기의 두 슬롯, 단위 번호(0부터)
    - 원문의 공백·CRLF·BOM 표시, 긴 줄의 말줄임과 툴팁
    - 반영과 되돌리기, 낡음·닫힘
    - 높은 DPI와 좁은 패널
12. **보고**: 보고서에 다음을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.
    - 화면 배치, 턴 차례, 번호를 보이는 곳과 0부터임을 알리는 방법
    - 문구 표(근거: 17.5절, 23.3절)
    - 지금 쓸 수 있는지를 알아채는 방법
    - 생성 함수와 키 등록 함수(조립 차수가 쓸 것), 남긴 것
    - 시험의 수와 시간, gate의 시간

## 추측 금지

- 미확정 표시가 없으면 값이 확정되었다고 쓰지 않는다. 표시 없이 지어낸 값은 가려낼 수 없다(`hbs_agent` 12.5절).
- 반영을 TC 유효성, hilbench 검사, HW 결과, PASS로 쓰지 않는다. 반영 뒤 문서의 해석과 진단은 다른 패널이 다시 보인다.
- 제안 밖 항목을 에이전트가 만든 파일로 단정하지 않는다(11.4절).
- 도구 카드의 diff를 변경 제안으로 쓰지 않는다.
- 양쪽 RowId를 같은 논리 행으로 잇지 않는다(`hbs_doc` 8.2절).
- 대본의 동작을 실제 에이전트의 동작처럼 쓰지 않는다. 실제 연동은 미검증이다(17.6절, 23.4절).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T124-review-panel\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T124-review-panel\brief.md`
- 창의 마지막 줄: `REPORT T124 r1 <커밋> gate=PASS|FAIL`
