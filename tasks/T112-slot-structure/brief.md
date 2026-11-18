# T112 슬롯 뷰 2차 2부(M2-C2): 행·슬롯·TC의 넣기·지우기·복제·이동과 번호 바꾸기 (`hbs_view_slot`)
- task: T112-slot-structure | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T112-slot-structure | base: main@fc25a8b324852e1f91744b0085a3bb3c4a64295c | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체
- 매니저(19:2x): 기준 main fc25a8b는 98efd49에 T108을 병합한 것이고, 그 트리(53a2992f)는 리뷰된 시험 병합 트리와 같다. 초안이 요구한 T107과 T108이 모두 있다.

기준 main에는 T105(M2-C 슬롯 편집 1부: 값 편집, 미리보기·반영·영향의 화면, 닫기 확인이 물을 조회)가 있어야 한다. main 98efd49에 있다. **T108(조립 3차)도 기준에 있어야 한다.** T108의 닫기 시험이 이 작업이 바꾸는 슬롯 뷰를 키로 움직여 단정하므로, 그 시험이 이 작업의 gate에서 함께 돌아야 한다. 둘 중 하나라도 없으면 시작하지 말고 보고한다. 그 안에 T075·T077·T086이 있다.

이 초안은 main 98efd49(T107까지)와 T108 브랜치 10f031a로 다시 대조했다(`reviewer.md` 2절). T107은 슬롯 코드를 바꾸지 않았다.
- **표면**: 기대는 표면을 코드로 확인했다(문제 4). T105의 미리보기 자리는 바뀌는 셀(`cells()`)만 그린다. 넣는·지우는·옮기는 행(`inserted()`·`removed()`·`moved()`)은 이 작업이 처음 그린다.
- **의존**: `hbs_view_slot`의 지금 의존으로 충분하다. 일반 의존은 gpui, `hbs_ui`, `hbs_project`, `hbs_doc`, `hbs_plan`, `hbs_catalog`이고, dev 의존은 gpui `test-support`다. 견본은 두지 않는다.
- **경로 밖 시험**: `hbstudio`의 T103 시험과 T108의 닫기 시험(`close\slot_tests.rs`)이 슬롯 뷰의 키·목록 차례·단추 이름·공개 조회에 기댄다. 그 기대를 그 밖의 제약에 하나씩 적었다.
- **겹침**: 이 작업은 `crates/hbs_view_slot/**`만 고친다. T108(기준), T109(`hbs_agent`·대화), C2(`hbstudio`·연결 뷰·검사 패널·`hbs_project`의 connection·inspection)와 겹치지 않는다.

## 문제

1. **구조를 바꾸는 편집을 화면에서 할 수 없다.** 모델에는 명령이 있다(접점 2 문서 14.1절). T105(M2-C)는 값 편집만 화면에 낸다.
   - 요구
     - SLOT-2: 행·슬롯·TC 추가/삭제/복제/이동. 행 순서 바꾸기와 번호 바꾸기는 다른 명령이다(SLOT-2 수용 기준, `ux.md` 5절)
     - SLOT-5: 편집 영향 안내
2. **T075 리뷰의 후속 후보.** legacy `Timeout` 헤더 파일에서는 슬롯·TC 복제가 `UnavailableColumn`으로 거절된다(T075 review-r2 관찰 1). 화면이 그 원인을 보여야 한다.
3. **지우기 미리보기의 raw 줄 표시(결정 기록 41)**
   - T086 리뷰 관찰 3: 지우기는 모델이 정한 줄을 지운다. 그 원문 줄이 화면이 생각하는 "그 슬롯의 행"이라는 보장은 없다(`AGENTS.md` 2절 6). 형식 원천에서는 블록 안의 주석·빈 줄·raw 줄도 지운다.
   - CSV 원천의 `DeleteSlot`·`DeleteTestCase`는 떨어진 행을 포함한 데이터 행만 지우고 주석·빈 줄은 두지만(14.1절), 지우는 줄의 원문이 칸으로 다시 읽히는 모양과 같다는 보장도 없다. 인용 안의 줄바꿈, 줄바꿈 종류, 깨진 셀이 있을 수 있다.
   - 결정 기록 41(조율 폴더 `notes\manager-decisions-M5-M7.md`): 사용자가 고르고 미리보기에서 본 뒤 지우는 것은 `AGENTS.md` 2절 6에 걸리지 않는다. 다만 **지우기 미리보기는 지워질 줄 가운데 raw(깨진) 줄을 따로 표시해 보인다**(M2-C2와 F4).
4. **지금 표면**(main 98efd49의 코드와 대조했다. 슬롯 쪽은 5562b1b와 같다)
   - 구조 명령(`hbs_project::slots::SlotCommand`)
     - `InsertRow { slot, at: SlotPosition, row: NewRow, newline }`. `SlotPosition`은 `Before(RowId) / End`다. `NewRow { command, params, window_time, description }`는 네 칸이다.
     - `DeleteRow { row }`, `DuplicateRow { row, newline }`, `MoveRow { slot, row, at, newline }`
     - `Renumber { target: NumberTarget::{Row, Slot, TestCase}, numbers: NumberChange { tc: Option<String>, sequence: Option<String> } }`. None은 그 번호를 그대로 둔다. Some("")은 비운다.
     - `DuplicateSlot { slot, numbers: Numbers { tc, sequence }, newline }`, `DeleteSlot { slot }`
     - `DuplicateTestCase { tc, new_tc, newline }`, `DeleteTestCase { tc }`
     - `NewSlot { numbers, at: DocumentPosition, newline }`, `NewTestCase { numbers, at, newline }`. `DocumentPosition`은 `Before(RowId) / After(RowId) / End`다.
   - `newline: Option<Newline::{Lf, CrLf}>`
     - 모델은 경계 바로 앞 줄 → 바로 뒤 줄 → 이 값의 순서로 줄바꿈을 고른다.
     - 셋 다 없으면 `SlotError::NewlineRequired`다. 인접 후보가 단독 CR이면 원래 `InvalidSeparator`다.
   - 미리보기의 `inserted()`·`removed()`는 `&[PreviewRow { id, source: String }]`이다. `source`는 줄바꿈을 포함한 원문이다(14.3절). `moved()`는 `&[RowMove { row, before_line, after_line }]`(전후 물리 줄)다.
     - 삽입 행의 ID는 미리보기 안에서만 유효하다(14.3절).
     - 미리보기 안의 ID를 실제 행 ID로 쓰지 않는다.
   - 모델은 번호를 고르거나 충돌을 검사하지 않는다. 읽히지 않는 번호(`01`, 빈 값)도 그대로 쓴다(T075 결정 5).
   - **T105(M2-C)가 준 것**(main의 `hbs_view_slot`)
     - 편집 자리 하나: 명령은 `ComboBox`(후보는 `Project::catalog()`의 `Catalog::search`, `candidates.rs`), 나머지는 `TextInput`
     - 미리보기 자리
       - 고정 높이 가상 목록이다. 준비는 백그라운드다.
       - `preview.rs`의 `prepare`가 `cells()`와 다섯 영향만 행으로 만든다.
       - 상태: `PreviewPhase`(계산 중·준비됨·낡음·제출됨 등), `EditFrame`
     - 문구 표(`preview.rs`의 `slot_error`·`edit_error`)
       - `SlotError` 모든 갈래와 `EditError` 갈래가 있다.
       - `UnavailableColumn`이 WindowTime이고 헤더가 legacy Timeout이면 "legacy Timeout 헤더라 시간 칸을 쓸 수 없음(문서 02 §1 L28)"이다.
       - `NewlineRequired`, `InvalidSeparator`, `UnresolvedRowBoundary`의 문구도 있다.
     - 키(`KEYMAP` 18개, 문맥 `HbsSlot`과 `HbsSlotList`)
       - 목록: `enter`(선택)
       - 슬롯·TC 이동: `alt-enter`(접기), `alt-up`·`alt-down`(슬롯), `alt-pageup`·`alt-pagedown`(TC)
       - 칸 편집: `f2`·`shift-f2`·`ctrl-f2`
       - Params: `alt-p`(펼치기), `HbsSlotList`의 `insert`·`ctrl-insert`·`delete`(쌍 넣기·끝에 넣기·쌍 지우기)
       - 미리보기: `ctrl-enter`(반영), `escape`(버리기)
       - 문서: `ctrl-z`·`ctrl-y`·`ctrl-s`
     - `SlotPanel::uncommitted_documents()`: 확정 전 입력, 계산 중·준비됨·낡음·제출됨의 미리보기, receipt 대기 중인 제출을 가진 문서. T108이 이것을 `CloseGuard`에 잇는다.

정해진 것(다시 정하지 않는다)
- T105(M2-C)의 "정해진 것" 전부(화면은 원천을 모른다, 미리보기 없이 반영하지 않는다, 지어내거나 고치지 않는다, 이름으로 추론하지 않는다, 키 등록 의무)
- **지우기의 확인은 미리보기다.** 따로 대화를 두지 않는다. 지워지는 행은 미리보기의 `removed()`로 보이고, 반영해야 지워진다. 되돌리기 한 번에 돌아간다.

## 목표

1. 데이터 행에서 넣기(앞·슬롯의 끝)·지우기·복제·이동(슬롯 안의 다른 행 앞 또는 끝)을 한다.
2. 행·슬롯·TC의 번호를 바꾼다.
3. 슬롯·TC를 복제·지우고, 새 슬롯·새 TC를 만든다.
4. 모두 T105(M2-C)의 미리보기를 거쳐 한 이력 단계로 반영된다.

## 매니저 결정

1. **나눔.** 이 작업은 `hbs_view_slot`만 바꾼다. 실행 파일은 그대로다. `hbs_project`·`hbs_ui`·`hbs_plan`은 바꾸지 않는다. 모자라면 멈추고 보고한다.
2. **입력**
   - 번호와 새 행의 칸은 T105(M2-C)의 입력 규칙(한 번에 하나, Enter로 미리보기, Escape로 버림)을 따른다.
   - **번호의 입력은 빈 칸에서 시작한다.**
     - 다음 번호를 계산해 채우거나 제안하지 않는다(T075 결정 5).
     - 바꾸기(`Renumber`)는 지금 번호 글자를 처음 값으로 보여도 된다. 그 글자를 고치지 않는다.
   - **`Renumber`의 None과 빈 값**
     - TC·Sequence 칸마다 "그대로"와 "새 글자"를 고를 수 있게 한다. "그대로"는 None이다.
     - 빈 새 글자는 Some("")이다. 빈 칸을 None으로 바꾸지 않는다.
   - 새 행(`InsertRow`, `NewSlot`, `NewTestCase`)의 칸 가운데 Command는 T105(M2-C)의 콤보박스와 후보 규칙을 쓴다. 나머지는 입력한 글자다. 빈 명령도 그대로 보낸다(T075 결정 5).
3. **자리**
   - 행 넣기·옮기기의 자리는 슬롯 안의 행 앞 또는 그 슬롯의 끝이다(`SlotPosition`).
   - 새 슬롯·새 TC의 자리는 문서의 행 앞·뒤 또는 끝이다(`DocumentPosition`). 자리를 고르는 방법(커서의 행 기준 등)은 네가 정해 보고서에 적는다.
   - 화면이 슬롯이나 TC의 경계를 추측해 자리를 고치지 않는다.
4. **줄바꿈**
   - 처음에는 `newline: None`으로 미리보기를 요청한다.
   - `NewlineRequired`가 오면 그 사실과 함께 LF·CRLF를 고르게 하고, 고른 값으로 다시 요청한다. 파일에서 다수결로 고르지 않는다.
   - `InvalidSeparator`는 원인으로 보인다.
5. **미리보기의 화면**(T105(M2-C) 결정 7에 더한다)
   - Ready에 넣는 행(`inserted`), 지우는 행(`removed`), 옮기는 행(`moved`. 전후 줄 번호)을 보인다.
   - 슬롯·TC 단위의 명령은 떨어진 행(HC-149)까지 모두 목록에 보인다.
   - 미리보기 안의 새 행 ID로 화면의 선택·접힘·커서를 정하지 않는다. 반영 뒤의 새 결과에서 다시 읽는다.
   - **legacy `Timeout` 파일**
     - 슬롯·TC 복제의 `UnavailableColumn` 거절이 "legacy Timeout 헤더라 이 행을 칸으로 복제할 수 없음(문서 02 §1 L28)"처럼 원인으로 보인다.
     - 아무것도 쓰지 않는다.
   - legacy Timeout 문구는 T105가 WindowTime 쓰기 거절에 둔 것이다. 슬롯·TC 복제의 거절도 원인(문서 02 §1 L28)이 보여야 한다. 문구가 복제에 맞지 않으면 고친다. 다른 칸으로 대신 복제하지 않는다.
   - 그 밖의 거절(`MissingSlot`, `MissingTestCase`, `RowOutsideSlot`, `UnresolvedRowBoundary` 등)은 이미 문구 표에 있다. 구조 명령의 맥락에 맞는지 보고 모자라면 더한다.
   - **raw 줄 표시(결정 기록 41)**
     - 지우는 줄(`removed()`)과 넣는 줄(`inserted()`)은 `PreviewRow.source`의 원문 그대로 보인다.
       - 칸으로 다시 해석해 보이지 않는다.
       - 줄바꿈 종류(LF·CRLF·없음)가 보이는 표시로 드러난다.
       - 인용 안의 줄바꿈을 지우거나 합치지 않는다.
       - 긴 줄은 줄이되 툴팁 등으로 원문 전체를 읽을 수 있다.
     - 그 줄을 "어느 슬롯의 행"이라고 이름 붙이지 않는다. 모델이 지운다고 한 원문이라는 사실만 보인다.
     - **깨진 줄의 따로 표시(결정 기록 41)**
       - 지우는 줄 가운데 정상 행이 아닌 줄에 "깨진 줄"이라는 표시를 따로 붙인다. 사용자가 "정상 행이 아닌 줄도 함께 지워진다"는 것을 알아보게 하기 위해서다.
       - 판정은 미리보기가 계산된 문서(그 stamp의 게시 스냅샷)의 `hbs_doc` 분류를 그대로 쓴다. `source` 글자를 화면이 다시 해석하지 않고, 새 규칙을 만들지 않는다.
         - 그 행의 줄이 `LineKind::Unresolved`다(원문 뷰의 "미확정 행").
         - 또는 그 행의 물리 줄에 `Document::diagnostics()`의 진단이 있다(`Severity::Error`는 "오류", `Severity::Unresolved`는 "미확정").
         - 헤더의 진단처럼 그 행의 줄이 아닌 진단은 들지 않는다.
       - 표시 옆에 모델이 준 이유를 원문 뷰와 같은 낱말로 보인다(진단 종류, 미확정 이유).
       - 미리보기 머리에 "지울 줄 N개 가운데 깨진 줄 M개" 같은 요약을 둔다. 가상 목록을 끝까지 내리지 않아도 알 수 있어야 한다.
       - 이 판정과 요약은 미리보기 준비와 함께 백그라운드에서 한다(PF-1·PF-3). 진단 목록은 줄 순서가 보장되지 않는다(T064 결정 6).
       - 넣는 줄(복제로 깨진 행이 함께 복제되는 경우)에도 같은 표시를 붙일지는 네가 정해 보고서에 적는다.
     - 반영 전에 사용자가 지워질 원문을 그대로 읽을 수 있어야 한다. 이것이 지우기의 확인이다("정해진 것").
6. **키와 메뉴**
   - 행·슬롯·TC 명령을 키와 패널 안의 단추로 연다. 배치는 네가 제안해 보고서에 적는다.
   - T077·T105의 18개 바인딩과 그 대상에서의 뜻은 그대로 둔다(문제 4).
     - 특히 `ctrl-enter`는 반영, `alt-up`·`alt-down`은 슬롯 이동, `HbsSlotList`의 `insert`·`ctrl-insert`·`delete`는 Params 쌍이다.
     - 원문 뷰의 같은 뜻 키(`ctrl-enter` 아래에 넣기, `ctrl-shift-enter` 위에 넣기, `ctrl-delete` 줄 지우기)를 그대로 쓸 수 없는 곳은 다른 키를 고른다.
   - 이미 묶인 키를 그것이 아무것도 하지 않는 다른 대상에 쓸지는 네가 정해 표에 적는다(예: 쌍이 아닌 데이터 행에서의 `delete`).
   - 셸의 예약 키(`f5`·`f6`·`f9`·`f10`·`f11`)와 셸 키(`ctrl-alt-→`·`ctrl-alt-←`·`ctrl-alt-m`)를 쓰지 않는다.
7. **담당과 리뷰.** 담당은 dev-b(UI)다. 리뷰는 reviewer-hbstudio-3이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- T105 지시서(조율 폴더 `tasks\T105-slot-edit\brief.md`)의 필독 전부. 이 문서의 "T105(M2-C)의 정해진 것·그 밖의 제약·추측 금지"는 그 지시서의 것이다
- `docs\spec\requirements.md` SLOT-2·SLOT-5와 그 수용 기준
- `docs\interfaces\hbs_project.md` 14.1절(구조 명령과 줄바꿈 선택), 14.3절(미리보기 ID의 한계)
- `docs\interfaces\hbs_doc.md` 6.2절(행 위치와 줄바꿈), 6.5절(경계 거절)
- 조율 폴더 `tasks\T075-slot-edits\review-r2.md`(관찰 1), `tasks\T086-script-model-2\review-r1.md`(관찰 3), `tasks\T105-slot-edit\report-r2.md`(설계·키·문구 표)
- `crates\hbs_view_slot\README.md`(T105의 키 표와 미리보기 자리), `src\preview.rs`, `src\panel\editing.rs`, `src\candidates.rs`

## 제약

### 수정 가능 경로
- crates/hbs_view_slot/**

### 이번에 허용하는 보호 경로
- 없음

### 접점
- 쓰는 접점: 모델 계층(접점 2: 슬롯 명령과 미리보기), 위젯 키트(접점 3), 명령 지식(접점 5: 검색)
- 제안할 접점: 없다

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.
- 대조한 것(main): `hbs_view_slot`의 일반 의존(gpui, `hbs_ui`, `hbs_project`, `hbs_doc`, `hbs_plan`, `hbs_catalog`)과 dev 의존(gpui `test-support`)으로 T105의 시험 열네 파일이 돈다. 구조 명령의 시험도 같은 길이다.

### 범위 밖
- 형식 원천의 구조 편집(F3-B·F4)
- 번호 충돌 검사, 번호 자동 매기기
- 명령 설명 패널(M2-D)
- `hbstudio`의 변경
- 형식 문서(`.hbtc`)의 raw 줄 표시(F4. 결정 기록 41의 나머지 반)

### 그 밖의 제약
- T105(M2-C)의 "그 밖의 제약" 전부(포그라운드와 render, 숨은 동작 없음, 창과 입력, 시험 파일, 기대값, 빌드: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`)
- **경로 밖의 기대를 지킨다**
  - T103의 `hbstudio` 시험(`assembly_tests.rs`)이 기대는 것:
    - `SlotPanel` 타입과 `create`의 서명
    - `frame().rows`가 비지 않음
    - `slot-fold` 단추(그리기 이름 `slot-fold-label`)
    - 패널의 `Token::EditorBackground` 바탕
  - T108이 기대는 것
    - 제품 코드(`close.rs`): `SlotPanel::uncommitted_documents()`의 이름과 뜻, `CloseGuard`가 받는 `Entity<SlotPanel>`
    - 닫기 시험(`close\slot_tests.rs`). 파일은 데이터 행 하나인 CSV(`TC#,…\n1,1,FakeAction,,100,original\n`)다.
      - 가운데 영역의 슬롯 탭을 `home right`로 고른다.
      - 패널에 포커스를 두고 `home down down`으로 첫 데이터 행에 간다. 목록의 처음이 TC 행 → 슬롯 행 → 첫 데이터 행이라는 데 기댄다.
      - `ctrl-f2`로 Description 편집을 연다. `editing_frame().input`이 Some이다.
      - 입력에서 `ctrl-a`와 글자 입력, `enter`(미리보기 요청)
      - 단추 그리기 이름 `slot-confirm-label`
      - `preview_phase()`가 `PreviewPhase::Ready`·계산 중이다.
      - `OpenDocument::slot_preview()`의 셀 `after_value`
      - 원문 뷰와 같은 문서의 닫기 줄이 하나다.
    - 이 작업은 위의 키 뜻, 목록의 처음 세 행의 차례(새 줄 종류를 둔다면 TC 행·슬롯 행과 첫 데이터 행 사이에 끼우지 않는다), 단추 이름, `PreviewPhase`의 갈래 이름, `editing_frame`·`preview_phase`·`uncommitted_documents`의 이름과 뜻을 바꾸지 않는다.
  - 구조 명령의 입력과 미리보기도 같은 조회에 들어야 한다(수용 기준 1-1). 이 기대를 바꿔야 하면 멈추고 보고한다.
  - T108이 먼저 병합되면 gate가 그 시험을 함께 돈다.
- 부품의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

모두 gate가 도는 창 없는 시험으로 확인한다.

1. 변경은 `crates/hbs_view_slot/**`뿐이다. T077·M2-C(T105)의 기존 시험과 `hbstudio`의 시험이 뜻을 바꾸지 않고 통과한다.
1-1. 구조 명령의 확정 전 입력(번호·새 행의 칸)과 계산 중·준비됨·제출됨의 구조 미리보기가 `uncommitted_documents()`에 그 문서로 나온다. 반영하거나 버리면 나오지 않는다.
1-2. raw 줄 표시(결정 5)
    - 지우기·넣기 미리보기의 줄이 `PreviewRow.source`와 같은 글자이고 줄바꿈 종류가 표시된다. 화면이 그 줄에 슬롯 이름을 붙이지 않는다.
    - **깨진 줄 표시**: 지우는 줄 가운데 깨진 줄에만 그 표시와 모델의 이유가 붙는다. 정상 행에는 붙지 않는다. 미리보기 머리의 요약 수가 실제 깨진 줄 수와 같다.
    - 시험 자료(지우기 명령으로 함께 지워지는 줄들)
      - 정상 데이터 행
      - 칸 수가 맞지 않는 행(`ColumnCount`, 오류)
      - 정수로 읽히지 않는 시간 칸의 행(`Integer`, 미확정)
      - 분류가 정해지지 않은 줄(`LineKind::Unresolved`)
      - 인용 안의 줄바꿈이 든 행, CRLF 행, 끝 줄바꿈 없는 마지막 행
    - 어떤 지우기 명령(`DeleteRow`·`DeleteSlot`·`DeleteTestCase`)으로 어떤 깨진 줄이 지워지는지 보고서에 적는다. 모델이 그 줄을 지우지 않는 명령이면 그 사실을 적는다. 지워지지 않는 줄에 표시를 지어내지 않는다.
2. 행 명령: 넣기(앞, 슬롯의 끝), 지우기, 복제, 이동(다른 행 앞, 슬롯의 끝)마다
   - 미리보기에 넣는·지우는·옮기는 행이 보인다.
   - 반영 뒤 문서 바이트가 접점 2 문서 14.1절의 CSV 동작과 같다.
   - 되돌리기 한 번에 돌아간다.
   - fixture에 BOM, CRLF·LF 혼합, 끝 줄바꿈 없음, 주석·빈 줄이 있다.
3. 번호
   - 행·슬롯·TC 대상마다 "그대로"(None)와 빈 새 글자(Some(""))가 다르게 명령에 들어간다.
   - 번호 입력에 미리 채운 다음 번호가 없다.
   - 읽히지 않는 번호(`01`)도 그대로 들어가고, 그 결과 미배치가 반영 뒤 계획에 보인다.
4. 슬롯·TC: 복제, 지우기, 새 슬롯, 새 TC의 미리보기에 떨어진 행까지 모든 대상 행이 보인다. 반영과 되돌리기 한 번을 확인한다.
5. 줄바꿈: 줄바꿈을 정할 이웃이 없는 문서(헤더만 있고 끝 줄바꿈 없음)에서 새 TC 만들기(끝)가 `NewlineRequired`를 보인다. LF를 고르면 그 줄바꿈으로 미리보기가 다시 계산된다.
6. legacy `Timeout` 파일에서 슬롯·TC 복제가 원인이 보이는 실패다. 파일과 문서가 그대로다.
7. 미리보기 안의 새 행 ID로 화면의 선택·커서가 바뀌지 않는다. 반영 뒤 새 결과에서 넣은 행이 보인다.
8. 키
   - 새 바인딩이 문맥이 있고 `install_text_input_keymap`보다 먼저 등록된다.
   - T077·T105(M2-C)의 키와 겹치지 않는다.
   - 키로 모든 명령을 열고 확정·취소할 수 있다.
9. 비용: 1만 행 문서의 TC 복제 미리보기 목록이 가상 목록이고, 만드는 행의 수가 보이는 범위에 비례한다.
10. **사용자 확인 필요 점검표**(10분)
    - 준비: T108과 이 작업이 병합된 main의 실행 파일, T105 점검표의 준비(대역 `classified`와 `fixtures\classified.csv`)
    - 볼 것: 행 넣기·지우기·복제·이동, 번호 바꾸기, 슬롯·TC 복제·지우기, 새 슬롯·새 TC, 줄바꿈 고르기, 지우기 미리보기의 원문 줄과 깨진 줄 표시·요약, legacy Timeout 파일의 복제 거절, 키보드만으로 하는 조작, 닫기 확인에 구조 미리보기
11. 보고서에 키·단추 배치, 자리 고르는 방법, 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- T105(M2-C)의 추측 금지 전부
- 번호 충돌이 없다고 쓰지 않는다. 모델과 화면은 번호 충돌을 검사하지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T112-slot-structure\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T112-slot-structure\brief.md`
- 창의 마지막 줄: `REPORT T112 r1 <커밋> gate=PASS|FAIL`
