# T121 AI-2a 변경 제안 검토의 모델 자료(모델만): 슬롯 검토 단위, 수집·반영 결과의 사람 문구, 프로세스 없는 제안 대본 (`hbs_project`)
- task: T121-proposal-review-model | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T121-proposal-review-model | base: main@b39fb308872f65cc5b106450ff63cba813e441ac | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체
- 매니저(12:1x): T118이 리뷰 PASS 뒤 그대로 main에 병합됐다(main b39fb30). 기준은 b39fb30이다. 같은 때 T120(dev-a, 리뷰 중)이 `hbs_project`의 결과 모듈과 접점 문서 20.6·22.7절을 바꾼다. 이 작업은 결과 모듈을 건드리지 않는다. 뒤에 DBG-1a(계획 재생 모델)도 접점 문서 끝에 새 절을 더한다. 절 번호가 겹치면 나중에 병합되는 쪽이 고친다.

**배분 시점.** T118(AI-1c-2, 진행 중)이 병합된 뒤 배분한다. T118이 더하는 `Rejection`의 사람 문구와 준비·수집 오류(`WorkspaceError`)의 설명을 그대로 쓰기 때문이다. 이 지시서는 그 함수의 이름을 쓰지 않는다. 이 초안은 main 4ccd2cb의 코드와 T118 지시서(결정 5)로 대조했다(`reviewer.md` 2절). T118 판정으로 그 표면이 바뀌면 매니저가 기준 줄만 고친다.

**나눔.** AI-2(변경 제안 검토, M5 종료 조건)는 둘이다. 이 문서는 첫째다.
- **AI-2a(이 작업, 모델만)**: 화면이 스스로 만들 수 없는 것을 `hbs_project`에 준비한다.
  - 제안의 슬롯 검토 단위와 요약 수
  - 수집 결과, 제안 밖 항목, 반영 결과, 미확정 표시의 사람 문구
  - 프로세스 없이 제안이 든 턴을 만드는 대본(시험과 견본용)
- **AI-2b(뒤, 따로, 뷰만)**: 새 변경 검토 패널. AI-2a의 자료와 기존 반영 길만 쓴다.
- **뒤의 것**: 대화 패널의 변경 요약 막대(T118 병합 뒤 대화 패널 작업), 실행 파일 등록과 "검토 열기" 키(조립 차수)

대조한 것
- **표면**: 제안과 반영의 모델 길은 이미 있다(문제 2). 화면에 모자란 것은 셋이다(문제 3). 기대는 표면은 모두 공개되어 있고 코드로 확인했다.
- **의존**: 매니페스트와 lock을 바꾸지 않는다. `hbs_project`는 이미 `hbs_agent`·`hbs_doc`에 의존한다. 시험은 지금 dev 의존(gpui `test-support`, `futures` `executor`)으로 돈다.
- **경로 밖 시험**
  - `ServiceError`·`ApplyError`의 Display 글자를 단정하는 시험이 없다(grep). 이 작업은 그 Display를 바꾸지 않는다.
  - `ScriptStep`은 경로 밖(`hbs_view_conversation`의 시험·fixture, `fixtures\conversation_display.rs`)에서 만들기만 하고 가르지 않는다(grep). 기존 단계의 동작은 그대로 둔다(결정 4).
- **겹침**
  - T118(dev-a): `conversation\types.rs`, `conversation\mod.rs`, `conversation\text.rs`, `tests\conversation_display.rs`, 접점 문서 17.8절. 이 작업은 그 파일들을 고치지 않는다. 접점 문서는 같은 파일의 새 23절(파일 끝)이다.
  - T116(리뷰 중): 접점 문서 20·22절. 이 작업의 새 절은 그 뒤다. T116이 먼저 병합된다.
  - T117(`hbstudio`), M6-2b(`hbs_view_run`): 겹치지 않는다.

## 문제

1. **AI 변경 제안을 검토할 화면이 없다**
   - 요구: AI-4·AI-5, AC-1.5, `roadmap.md` M5("슬롯 단위로 수락·거절·되돌리기, 미확정값 표시"), `ux.md` 2절(변경 검토 패널, 하단)·8절 7~8·8.1절, `overview.md` 8장 AI
   - 그 화면을 만들기 전에 모델에 모자란 것을 채운다(문제 3).
2. **지금 표면**(main 4ccd2cb와 대조했다)
   - **완료 턴의 제안**(17.5절)
     - `snapshot().turns: VecDeque<CompletedTurn>`. `CompletedTurn { id, result, controls, proposals: BTreeMap<AttachmentId, Arc<Proposal>> }`
     - `result`의 `TurnReport.collection: Option<Result<Collection, WorkspaceError>>`에 첨부별 `DocumentResult`(Unchanged / Proposal / InvalidUtf8 { size, excerpt } / Missing / TooLarge { size, limit } / Unreadable(WorkspaceError))와 `extras: ExtraListing { entries, truncated, errors }`가 있다. `TurnReport.extras: Vec<ExtraGroup>`도 있다.
     - `draft(turn)`의 첨부 `info()`: `AttachmentInfo { id, name, stamp, scope }`
   - **반영 길**(17.5절)
     - `proposal_availability(turn, attachment, cx)`: Current / Stale / DocumentClosed
     - `apply(turn, attachment, selected, cx) -> Task<ApplyResult>`: 기존 `DocumentCommand::ApplyProposal`을 한 번 보낸다. 선택 구간은 한 이력 단계이고 되돌리기 한 번으로 돌아간다. `last_apply()`
     - `ApplyResult::Applied(Result<Arc<OperationReceipt>, ServiceError>)` 또는 `Rejected(Rejection)`. 반영 거절은 `OperationResult::Edited(Err(ServiceError::Proposal(ApplyError)))` 등이다.
   - **제안**(`hbs_agent` 12.3·12.4절, `hbs_doc` 접점 8절)
     - `Proposal::diff() -> &DocumentDiff`: `changes()`의 `LineChange { kind, part, base, target }`, 각 쪽 `DiffRange { physical_lines, span, lines: Vec<DiffLine { number, row, slot }> }`, `base_text(i)`·`target_text(i)`
     - `Proposal::unknown_markers()`: `UnknownMarker { change_index, line, span, reason }`. `unknown_reason(&marker) -> Option<&str>`(깨진 표시는 None)
     - 한 구간이 여러 슬롯에 걸칠 수 있다. 구간 안을 나눠 고르는 기능은 없다. "슬롯 단위 UI 묶음·수락은 호출자 책임이다"(`hbs_doc` 8.2절, `hbs_agent` 12.4절).
     - 표시가 든 구간을 고르면 반영 전체가 거절된다(`Unconfirmed`). 반영은 `Proposal::apply`로만 한다.
   - **대본**(17.8절): `ScriptBackend`와 `ScriptStep::{Event, Finish, Disconnect}`. 끝낸 턴의 `collection`은 늘 None이라 **제안이 든 턴을 만들 수 없다**. 지금 제안을 만드는 시험(`tests\conversation.rs`)은 `hbs_agent`의 자식 프로세스 peer를 띄운다.
   - **작업공간**: `hbs_agent::Workspace::prepare(root, attachments)`, `collect()`가 공개다. `BackendTurn.attachments`에 그 턴의 첨부(문서와 revision)가 있다.
3. **모자란 것**
   - **슬롯 단위**: 화면이 슬롯 단위로 고르려면 구간과 슬롯의 대응을 묶어야 한다. 그 규칙(걸친 구간, 번호 바꾸기, 떨어진 같은 슬롯, 슬롯 없는 줄, 미확정 표시)은 정직성에 닿는다. 검토 패널과 뒤의 요약 막대가 같은 수를 보여야 한다.
   - **사람 문구**
     - `ApplyError`의 Display는 `proposal rejected: {self:?}`, `ServiceError`는 `model service: {self:?}`다.
     - `DocumentResult`, 제안 밖 항목, `UnknownReason`은 IO 계층 타입이다. 뷰가 가를 수 없다(C2 결정 3). 문구가 없다.
     - T118은 `Rejection`과 준비·수집 오류만 다룬다(T118 결정 5).
   - **대본**: 뷰 시험과 견본은 프로세스를 띄우지 않는다. 그래서 제안이 든 턴을 만들 길이 없다.

정해진 것(다시 정하지 않는다)
- 반영은 기존 `apply` 한 길이고 `Proposal::apply`만 쓴다. 자동 수락은 없다. 취소한 턴의 제안도 사용자가 고를 때만 반영한다(17.5절).
- 수락한 부분만 한 번에 되돌릴 수 있는 편집 하나로 반영한다(AI-4, `overview.md` 8장).
- 에이전트가 모른다고 밝힌 값(미확정 표시)은 사용자가 확정하기 전에는 문서에 들어가지 않는다(AI-4·AI-5, `hbs_agent` 12.4절).
- 도구 카드의 diff는 에이전트 보고이고 변경 제안이 아니다(17.4·17.8절).

## 목표

1. 화면이 제안 하나를 슬롯 단위로 보여 주고 고를 수 있다. 같이 바뀌어야 하는 슬롯과 반영할 수 없는 단위가 무엇인지 모델이 정한다.
2. 수집·반영의 모든 결과가 사람 문구로 보인다.
3. 프로세스 없이 제안이 든 턴을 만들어 뷰를 시험하고 견본을 띄울 수 있다.

## 매니저 결정

1. **나눔**
   - 이 작업: `hbs_project`의 새 모듈(검토 단위와 문구), 대본의 제안 단계, 그 fixture·시험, 접점 문서의 새 23절
   - 대화 서비스의 동작(`apply`, `proposal_availability`, 턴·수집·한도), `hbs_agent`, `hbs_doc`, 뷰는 바꾸지 않는다. 모자라면 멈추고 보고한다.
2. **검토 단위**(규칙. 꼴은 네가 정한다)
   - 대상은 제안 하나의 `diff().changes()`다.
   - 한 구간이 닿는 슬롯은 그 구간의 기준 쪽·대상 쪽 `lines`의 SlotKey 전부다. 번호를 바꾼 구간은 바꾸기 전과 뒤의 슬롯이 둘 다 든다. 어느 쪽 슬롯인지 구분해 남긴다.
   - **단위**: 슬롯을 함께 가진 구간들과 그 슬롯들이 이어진 묶음 하나다.
     - 한 구간이 두 슬롯에 걸치면 두 슬롯은 한 단위다(구간 안을 나눠 고를 수 없다, `hbs_doc` 8.2절).
     - 떨어진 두 구간도 같은 SlotKey면 한 단위다(HC-149).
     - 슬롯이 없는 줄(BOM, 머리, 주석, 빈 행, 번호 미확정, 미확정 구역)만으로 된 구간은 구간마다 따로 단위이고 "슬롯 없음"이다.
   - 모든 구간은 정확히 한 단위에 든다. 단위의 차례는 파일 차례(첫 구간 기준)다.
   - 단위마다 보이는 것
     - 슬롯 목록, 구간 번호(오름차순), 추가·삭제·변경의 행 수
     - 미확정 표시: 대상 물리 행 번호, 이유 원문(공백·인용 그대로) 또는 깨진 표시
     - 미확정 표시가 있으면 "반영 불가: 미확정값(사용자가 확정하기 전에는 반영하지 않음)"
   - **요약 수**: 제안의 슬롯 수와 행 수(`ux.md` 8.1절의 "변경 제안: 슬롯 N개, 행 M개"), 단위 수, 미확정 표시 수. 행 수를 어떻게 세는지(추가·삭제·변경, 기준·대상 쪽)는 네가 정해 접점 문서에 적는다.
   - **비용**: 구간·행·표시 수에 선형이다. 원문을 단위마다 복사하지 않는다. 화면이 백그라운드에서 제안마다 한 번 부를 수 있어야 한다. 파일 IO가 없다.
   - 양쪽 RowId를 같은 논리 행으로 잇지 않는다. 같은 SlotKey의 떨어진 행을 같은 행으로 보지 않는다(`hbs_doc` 8.2절).
3. **사람 문구**(C2 결정 3. 원래 Display는 바꾸지 않고 설명을 더한다)
   - **첨부별 수집 결과**(`DocumentResult` 여섯)
     - 바뀌지 않음, 변경 제안
     - UTF-8 아님: 실제 바이트 수와 앞부분 원시 바이트. 대체 문자로 글자를 만들지 않는다.
     - 없어짐: 문서 전체 삭제 제안이 아님
     - 크기 한도 초과: 크기와 한도
     - 읽지 못함: T118의 준비·수집 오류 설명
   - **턴 단위**
     - 수집하지 않음(준비 실패로 프롬프트를 보내지 않음), 수집 전체 실패(T118의 설명)
     - 제안 밖 항목(`ExtraListing`, `ExtraGroup`): 경로, 종류(파일·폴더·링크·기타), 파일 크기 또는 크기 없음, 목록 잘림, 목록 오류, 그 자리의 앞선 준비 실패
     - 제안 밖 항목에는 늘 "제안에 들지 않음: Studio가 반영하지 않음"과 "에이전트가 만들었다고 단정하지 않음"(11.4절)이 붙는다.
   - **반영 결과**(`ApplyResult` 전부)
     - 반영됨: 되돌리기 한 번으로 돌아간다는 안내. 검사·유효성·PASS가 아니다.
     - 낡음(기준 revision과 지금 revision), 미확정 거절(거절된 구간과 그 단위), 비교 엔진 거절 넷(기준 다름, 없는 구간, 겹친 선택, 편집 거절), 서비스 거절(`ServiceError`의 갈래), 요청 거절(`Rejection`의 T118 문구 그대로)
   - **지금 쓸 수 있는지**(`ProposalAvailability` 셋): 지금, 낡음(문서가 바뀜), 문서 닫힘
   - 문구에 Debug 글자를 넣지 않는다. 숫자·경로·원문은 고치지 않는다.
4. **프로세스 없는 제안 대본**
   - 제품 코드다(`#[cfg(test)]` 아님). 견본도 쓴다(T113·T118 견본의 대본과 같은 자리).
   - 그 턴의 첨부를 실제 `hbs_agent` 작업공간에 준비하고, 대본이 정한 대로 바꾼 뒤, 실제 `collect`로 수집해 턴을 끝낸다. 제안을 지어내지 않는다.
     - 바꾸는 것: 첨부 파일의 대상 바이트, 첨부 파일 지우기, 제안 밖 파일·폴더 만들기
   - 만들 수 있어야 하는 장면: 제안(미확정 표시 포함), 바뀌지 않음, 없어짐, UTF-8 아님, 크기 한도 초과, 제안 밖 항목. 수집 전체 실패는 만들 수 있으면 넣고, 못 하면 보고서에 적는다.
   - 작업공간 자리는 대본 backend의 기존 자리(`local_app_data` 아래 FAKE 자리)다. 호출자가 가짜 자리를 주는 기존 규칙 그대로다.
   - 기존 단계(Event, Finish, Disconnect)의 동작과 결과(collection None)는 그대로다.
   - `ScriptStep`에 갈래를 더할지 다른 꼴로 할지는 네가 정한다. 대본 해석·열기를 중복 구현하지 않는다.
   - 공유 fixture는 새 파일 `fixtures\proposal_review.rs`다. 뷰 시험(AI-2b)이 `#[path]`로 쓴다. 기존 `fixtures\conversation.rs`를 `#[path]`로 써도 된다.
5. **접점 문서**: 새 23절(파일 끝)에 쓴다.
   - 검토 단위의 규칙과 공개 표면, 요약 수의 정의, 문구 표(근거 절)
   - 대본의 제안 단계, 비용
   - 소비자가 가정하면 안 되는 것
   - 17절의 다른 소절은 고치지 않는다.
6. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-3이고 깊이는 전체다(미확정값과 슬롯 단위의 정직성, 새 접점). 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(실제 에이전트 금지, 사용자 정보), 4절, 8절, 9절
- `docs\spec\requirements.md` AI-4·AI-5와 그 아래 수용 문장, AC-1.5. `docs\roadmap.md` M5. `docs\spec\ux.md` 2절(변경 검토), 3절(고정 어휘), 8절·8.1절. `docs\spec\zed-reference.md` 4.3절. `docs\architecture\overview.md` 8장 AI
- `docs\architecture\quality-rules.md` PF-1·PF-3, FB-2·FB-5, ST-3, TS-1·TS-12
- `docs\interfaces\hbs_project.md` 17절 전부, `docs\interfaces\hbs_agent.md` 4·6·11.4·12.3~12.5절, `docs\interfaces\hbs_doc.md` 8절
- `docs\contracts\assumed-contract.md` HC-149
- 조율 폴더 `tasks\T118-conversation-panel-2\brief.md`(결정 5), `tasks\T113-conversation-panel\`의 마지막 보고서
- `crates\hbs_project\src\conversation\`(mod.rs, types.rs, backend.rs, script.rs), `crates\hbs_agent\src\workspace.rs`·`unknown.rs`, `crates\hbs_doc\src\diff.rs`
- `crates\hbs_project\fixtures\conversation.rs`·`conversation_display.rs`, `tests\conversation.rs`(제안·반영·되돌리기 시험)

## 제약

### 수정 가능 경로
- crates/hbs_project/src/lib.rs (새 모듈의 `pub mod` 한 줄만)
- crates/hbs_project/src/proposal_review.rs
- crates/hbs_project/src/proposal_review/**
- crates/hbs_project/src/conversation/script.rs (더하기만. 기존 단계의 동작은 그대로)
- crates/hbs_project/fixtures/proposal_review.rs (새 파일)
- crates/hbs_project/tests/proposal_review*.rs
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md (새 23절만)

### 접점
- 쓰는 접점: 접점 2(17절 대화 서비스), 접점 9(`hbs_agent`의 제안·작업공간), 접점 1(`hbs_doc` 8절)
- 제안할 접점: 접점 2의 새 23절(검토 단위, 문구, 대본의 제안 단계). AI-2b가 쓴다.

### 승인된 의존성 변경
- 없다. 매니페스트와 lock을 바꾸지 않는다.

### 범위 밖
- 변경 검토 패널(AI-2b), 대화 패널의 변경 요약 막대, 실행 파일 등록과 키(조립 차수)
- 대화 서비스·`hbs_agent`·`hbs_doc`의 동작 변경, `ServiceError`·`ApplyError`·`Rejection`의 Display 변경
- 미확정 표시를 값으로 채워 반영하기, 구간 안을 나눠 고르기, 반영을 따로 되돌리는 명령
- 형식 문서(`.hbtc`)의 제안(F5), 저장 전 변경 비교(DOC-7)

### 그 밖의 제약
- **기존 시험**: `hbs_project`의 대화 시험(`src\conversation\tests.rs`, `tests\conversation.rs`, `tests\conversation_display.rs`, `tests\agent_launch.rs`), `hbs_agent`의 시험, `hbs_view_conversation`의 시험이 뜻을 바꾸지 않고 통과한다.
- **프로세스**: 새 시험과 대본은 프로세스를 띄우지 않는다. 실제 에이전트·지식 통로·hilbench를 띄우지 않는다.
- **사용자 정보**: `target\` 아래 가짜 자리만 쓰고 지운다(TS-12). fixture에 실제 경로를 넣지 않는다. 대본의 내용은 명백한 가짜 값이다.
- **빌드**: gate는 `tools\gate.ps1`을 그대로 돌린다(`-j 2`, T080). gate 밖의 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 타입, 시그니처, 모듈 안의 나눔, 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**
   - 변경은 수정 가능 경로뿐이다. 매니페스트·lock이 바뀌지 않는다. T118의 경로를 고치지 않는다.
   - 새 문구에 Debug 글자가 없다(리뷰어가 grep으로 확인).
   - 새 코드가 프로세스를 띄우지 않는다.
2. **검토 단위**(결정 2). 대본으로 만든 실제 제안으로 확인한다.
   - 한 슬롯 안의 두 구간: 한 단위, 구간 둘
   - 두 슬롯에 걸친 한 구간: 한 단위, 슬롯 둘
   - 번호 바꾸기(기준 TC 1 / Sequence 1 → 대상 TC 1 / Sequence 2): 단위에 두 슬롯이 기준·대상 쪽 구분과 함께 든다.
   - 떨어진 두 구간의 같은 SlotKey: 한 단위
   - BOM만 바뀐 구간, 머리·주석·빈 행만 바뀐 구간: 각각 따로 "슬롯 없음" 단위
   - 미확정 표시가 든 구간: 그 단위가 반영 불가다. 표시마다 대상 줄 번호와 이유 원문(앞뒤 공백·인용 그대로)이 있고, 깨진 표시는 깨졌다고 나온다.
   - 모든 구간이 정확히 한 단위에 들고, 단위가 파일 차례다.
   - 미확정 없는 단위 하나의 구간을 모아 `apply`하면 그 단위만 반영되고 나머지 바이트가 그대로다. 문서의 되돌리기 한 번으로 원래 바이트다.
3. **요약 수**: 2의 장면에서 슬롯 수·행 수·단위 수·표시 수가 접점 문서의 정의와 같다.
4. **사람 문구**(결정 3)
   - `DocumentResult` 여섯, 수집하지 않음, 수집 전체 실패, 제안 밖 항목(네 종류, 크기 있음·없음, 잘림, 목록 오류, 앞선 준비 실패), `ApplyResult`의 모든 갈래, `ProposalAvailability` 셋에서 각 문구가 나오고 Debug 글자가 없다.
   - 제품 길로 만들 수 없는 갈래(예: 편집 엔진 거절)는 크레이트 안 시험에서 값을 직접 만들어 확인한다.
   - UTF-8 아님의 발췌가 글자로 바뀌지 않고, 크기·한도·revision 숫자가 원래 값이다.
   - "반영됨" 문구에 PASS·완료·검사 통과로 읽히는 말이 없다.
   - 요청 거절은 `Rejection`의 Display와 같다.
5. **대본**(결정 4)
   - 프로세스 없이 결정 4의 장면이 만들어지고, 제안은 실제 작업공간 수집의 결과다. 바로 뒤 `proposal_availability`가 Current다.
   - 기존 단계만 쓴 대본의 결과(collection None)와 기존 시험이 그대로다.
   - 공유 fixture로 뷰 패키지의 시험이 제안이 든 턴을 만들 수 있다(새 소비자 시험이 공개 표면과 fixture만 쓴다).
6. **비용**
   - 1만 행 제안의 검토 단위 준비가 시험에서 돈다.
   - 준비가 출력 크기에 비례하고 원문을 단위마다 복사하지 않는다(리뷰어가 코드로 확인).
7. **기존**: 그 밖의 제약의 시험이 뜻을 바꾸지 않고 통과한다. `apply`·`proposal_availability`의 동작이 그대로다.
8. **문서와 보고**: gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다. 보고서에 다음을 적는다.
   - 새 23절이 결정 2~4를 담는다.
   - 검토 단위의 공개 표면과 요약 수의 정의
   - 문구 표(근거 절)
   - 대본의 제안 단계와 만들 수 없었던 장면
   - AI-2b가 쓸 곳: 단위, 문구, fixture
   - 시험의 수와 시간, gate의 시간

## 추측 금지

- 미확정 표시가 없으면 값이 확정되었다고 쓰지 않는다. 표시 없이 지어낸 값은 가려낼 수 없다(`hbs_agent` 12.5절).
- 제안 밖 항목을 에이전트가 만든 파일로 단정하지 않는다(11.4절).
- 제안이나 반영을 TC 유효성, hilbench 검사, HW 결과로 쓰지 않는다.
- 도구 카드의 diff를 변경 제안으로 쓰지 않는다.
- 대본의 동작을 실제 에이전트의 동작처럼 쓰지 않는다. 실제 연동은 미검증이다(17.6절).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T121-proposal-review-model\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T121-proposal-review-model\brief.md`
- 창의 마지막 줄: `REPORT T121 r1 <커밋> gate=PASS|FAIL`
