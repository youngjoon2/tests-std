# T105 슬롯 뷰 2차 1부(M2-C): 칸과 대표 시간의 편집, 미리보기와 반영, 편집 영향 안내 (`hbs_view_slot`, `hbs_project`에 읽기 하나)
- task: T105-slot-edit | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T105-slot-edit | base: main@a47b6246d6064db648707e5b38d158a45d8a7e11 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체

기준 main에는 T075(모델의 슬롯 명령과 미리보기, 접점 2 문서 14절), T077(슬롯 뷰 1차 `hbs_view_slot`), T086(형식 원천의 슬롯 명령)이 있어야 한다. 모두 main a47b624에 있다. 조립 2차(T103)에는 기대지 않는다.

이 초안은 main a47b624의 코드로 대조했다(`reviewer.md` 2절).
- **표면**: 기대는 표면이 공개되어 있고 그 뜻대로 쓸 수 있는지 확인했다. 지금 프로젝트의 catalog를 읽는 공개 표면이 없어 이 작업이 하나 더한다(결정 3).
- **의존**: dev 의존과 시험이 쓰는 것까지 봤다. `hbs_view_slot`의 지금 의존으로 충분하다.
- **경로 밖 시험**: T103 브랜치(0850a2b)의 `hbstudio` 시험이 슬롯 뷰에 기대는 것을 찾았다(그 밖의 제약).
- **T103과의 겹침**: T103은 `hbstudio`를 고친다. 그래서 이 작업은 `hbstudio`를 고치지 않는다. 닫기 확인에 슬롯 뷰를 잇는 일은 T103 뒤의 조립 작업이다(결정 9).

M2 계획(조율 폴더 `notes\drafts\M2-slot-plan.md`)의 M2-C를 둘로 나눈 앞쪽이다. 뒤쪽(M2-C2, 같은 폴더의 `M2C2-brief.md`)은 행·슬롯·TC의 넣기·지우기·복제·이동과 번호 바꾸기다.

## 문제

1. **슬롯 카드에서 고칠 수 없다.**
   - 슬롯 뷰(T077)는 보기와 선택뿐이다.
   - 모델에는 원천에 중립인 슬롯 명령과 미리보기가 있다(T075). 그것을 쓰는 화면이 없다.
   - 요구
     - SLOT-2: 칸 편집, 한 이력 단계
     - SLOT-4: 대표 시간을 고치면 어느 행의 WindowTime을 바꾸는지 보인다(문서 03 §1 L22)
     - SLOT-5: 편집 영향 안내
     - CAT-2: 명령 후보는 catalog의 이름·alias
2. **T075 리뷰의 후속 후보.** legacy `Timeout` 헤더 파일에서는 슬롯 창 쓰기가 `UnavailableColumn`으로 거절된다(T075 review-r2 관찰 1). 화면이 그 원인을 보여야 한다.
3. **미저장 입력이 닫기 확인에 들지 않는다.** T073의 닫기 확인은 원문 뷰의 확정하지 않은 입력만 안다(`SourceView::uncommitted_documents`). 슬롯 뷰에 입력창이 생기면 그 입력도 닫기 확인에 들어야 한다(T073 매니저 결정 2와 같은 뜻).
4. **지금 표면**(main a47b624의 코드와 대조했다)
   - **슬롯 명령**(`hbs_project::slots`, 접점 2 문서 14절)
     - 값 편집 명령
       - `SetRow { row, field: RowField::{Command, WindowTime, Description}, value }`
       - `Param { row, command: ParamCommand::{SetValue, Rename, Insert, Remove} }`
       - `SetWindow { slot, value }`
     - `OpenDocument`의 `request_slot_preview(base, command, cx) -> SlotPreviewId`, `slot_preview()`, `slot_preview_freshness(cx)`, `apply_slot_preview(&id, cx) -> Result<Operation, SlotError>`
     - `SlotPreviewStatus`: `Calculating / Ready(Arc<SlotPreview>) / Failed(SlotError) / Submitted(..)`. Submitted는 반영 성공이 아니다.
     - `SlotPreview`: `changed()`, `cells()`(행 ID, 컬럼, 전후 원문, 전후 해제 값), `inserted()`, `removed()`, `moved()`, `impacts()`(hbs_plan의 다섯 영향)
     - `SlotError`: `Edit(EditError)`, `MissingSlot`, `MissingTestCase`, `RowOutsideSlot`, `NewlineRequired`, `Stale`, `Superseded`, `NotReady`, `AlreadySubmitted`, 그리고 T086이 더한 형식 원천의 `AuthoringEdit`, `AuthoringPlan`, `SourceCorrespondence`, `DifferentSlotBlock`
     - 소비 순서: 14.4절 "M2-C 소비 순서"
   - **슬롯 뷰**(T077, main)
     - 표면: `create(workspace, appearance, window, cx)`, `install_keymap(cx)`, `SlotPanel`의 `state()`·`prepared()`·`visible()`·`frame()`·`highlighted()`
     - 실행 파일은 이미 `hbs_view_slot::install_keymap`을 부른다. 새 바인딩을 같은 함수에 넣으면 실행 파일을 고치지 않아도 된다.
     - 행의 종류: TC 머리, 슬롯 머리, 데이터 행(네 칸), 미배치 행. 모두 키트의 고정 높이 한 행이다.
     - 키: ↑↓·Home·End·PageUp·PageDown은 커서, Enter·클릭은 공유 선택, Alt+Enter 접기, Alt+↑↓ 슬롯, Alt+PageUp/PageDown TC, Tab 순환. 문맥은 `HbsSlot`/`HbsSlotList`다.
     - README: "M2-C는 `SlotRowKind::Row`의 네 칸에 입력창을 놓을 수 있다. Params 쌍을 펼칠 때에는 같은 고정 높이 투영에 쌍별 행을 더할 수 있다."
   - **키트**
     - `TextInput`(T058): 한 줄 입력, 조합, 키 등록 의무
     - `ComboBox`(T068)
       - 후보는 호출자가 만든다. `set_candidates(value, candidates)`는 늦은 값이면 `Ok(false)`다.
       - `ComboBoxCandidate { id, label, detail, matches: Vec<Range<usize>>(UTF-8 바이트), disabled_reason }`
       - 사건: `Changed`, `Confirmed`, `Selected { index, id }`, `Cancelled`, ..
       - 키트는 고른 후보를 입력값에 넣지 않는다.
     - `VirtualList`와 막대, `Button`, `StatusLabel`, `FocusRegion`, `restore_hidden_focus`
   - **지금 프로젝트의 catalog**: `Project::set_catalog`는 있으나 읽는 공개 표면이 없다(`catalog` 필드는 비공개). 명령 지식 공급이 세 조회에 모두 성공했을 때 넣는 바로 그 Arc다(접점 2 문서 13.3절).
   - **명령 지식**: `Catalog::search(&str) -> Vec<CommandMatch>`(접점 5 문서 3절)
     - 이름·alias의 부분 일치. 자르거나 점수로 정렬하지 않는다. 순서는 명령 순서 → 이름 → alias 순서 → 일치 위치다.
     - 일치 위치(`MatchLocation.characters`)는 **Unicode scalar 단위**다. 콤보박스의 `matches`는 UTF-8 바이트 범위이므로 옮겨야 한다.
     - 빈 질의는 빈 결과다. 비교는 ASCII 대소문자만 무시한다(HC-188).
   - **Params**(`hbs_doc::Params`)
     - `input: Input<()>`과 `pairs: Vec<ParamPair { span, key_span, value_span, key, value }>`
     - 쌍 편집은 Params 전체가 미확정이면 `UnresolvedParams`로 거절된다(접점 1 문서 6.5).
   - **문서의 되돌리기·저장**: 원문 뷰는 `ctrl-z`·`ctrl-y`·`ctrl-s`를 자기 문맥에서 `DocumentCommand::Undo`·`Redo`·`Save`로 보낸다.
   - **닫기 확인**(T073)
     - `hbstudio`의 `CloseGuard`가 `SourceView::uncommitted_documents()`를 묻는다.
     - 확정하지 않은 입력이 있으면 "저장하고 닫기" 단추를 두지 않고 안내를 적는다.

정해진 것(다시 정하지 않는다)
- **화면은 원천을 모른다**(T075 결정 2). 이 뷰는 `SlotCommand`와 미리보기만 다룬다. `hbs_doc::Edit`을 만들지 않는다.
- **미리보기 없이 반영하지 않는다**(접점 2 문서 14.4절). 반영은 지금 Ready이고 낡지 않은 미리보기 하나다.
- **번호와 값을 지어내거나 고치지 않는다**(T075 결정 5). 입력한 글자 그대로 명령에 넣는다. trim, 숫자 검사, 대소문자 바꾸기가 없다.
- **이름으로 추론하지 않는다**(문서 03 §3). 후보는 catalog의 이름·alias뿐이다.
- **키 바인딩 등록 의무**(T058 결정 10): 문맥이 있고, `install_text_input_keymap`보다 먼저 등록하는 함수 하나로 한다. F5/F6/F9/F10/F11과 셸 키를 쓰지 않는다.

## 목표

1. 데이터 행의 Command·WindowTime·Description과 Params 쌍을 슬롯 카드에서 고친다.
2. 슬롯 머리에서 대표 시간(슬롯 창)을 쓴다. 미리보기가 바뀌는 행을 보인다.
3. 모든 편집이 미리보기(바뀌는 셀, 다섯 영향)를 보인 뒤 반영된다. 반영은 한 이력 단계이고 되돌리기 한 번에 돌아간다.
4. 슬롯 뷰가 확정하지 않은 입력과 반영하지 않은 미리보기를 가진 문서를 알리는 조회를 낸다. 닫기 확인에 잇는 것은 T103 뒤의 조립 작업이다.

## 매니저 결정

1. **나눔**
   - 이 작업(M2-C)
     - 값 편집 명령 셋(`SetRow`, `Param`, `SetWindow`)
     - 미리보기·반영·영향의 화면
     - 닫기 확인이 물을 조회
     - 슬롯 패널의 되돌리기·다시 하기·저장 키
     - `Project`의 catalog 읽기 하나
   - M2-C2: 나머지 구조 명령(넣기·지우기·복제·이동·번호·새 슬롯·새 TC). 이 작업의 미리보기 화면을 그대로 쓴다. 지우기 미리보기의 raw 줄 표시(결정 기록 41)도 M2-C2의 일이다.
   - **T103 뒤의 조립 작업**: `hbstudio`의 `CloseGuard`에 이 작업의 조회를 잇기
   - `hbstudio`, `hbs_ui`, `hbs_plan`, 다른 뷰는 바꾸지 않는다. `hbs_project`는 결정 3의 읽기 하나만 더한다. 모자라면 멈추고 보고한다.
2. **입력은 한 번에 하나**
   - 슬롯 패널에서 동시에 열린 입력은 하나다(칸 하나, 쌍 하나, 또는 대표 시간). 원문 뷰의 줄 편집과 같은 생각이다.
   - 입력 중에 보이는 문서나 결과가 바뀌면 그 입력은 버리고 그 사실을 보인다. 원문 뷰의 "보이는 문서가 바뀌어 확정 전 입력을 버렸습니다"와 같은 규칙이다.
   - 입력을 확정하면(Enter) 반영하지 않고 미리보기를 요청한다. Escape는 입력과 미리보기를 버린다.
   - 편집을 여는 키와 편집 안의 이동은 네가 제안해 보고서에 적는다. T077의 키는 그대로 둔다. Enter는 지금처럼 공유 선택이다.
3. **명령 칸**
   - `ComboBox`를 쓴다.
   - **catalog 읽기**: `Project`에 지금 catalog를 읽는 공개 표면 하나를 더한다(예: `catalog() -> Option<&Arc<Catalog>>`). `set_catalog`가 넣은 그 값 그대로다. 더하기만 하고 다른 동작은 바꾸지 않는다. 접점 2 문서의 Project 표에 한 줄 적는다.
   - **후보**: 그 catalog로 `Catalog::search(입력값)`. 결과 순서 그대로다.
     - 후보마다 일치한 철자(이름 또는 alias)를 `label`로 한다.
     - `detail`에 그 명령의 이름과 출처(이름/alias)를 적는다.
     - 일치 위치는 문자 단위에서 UTF-8 바이트 범위로 옮긴다. 한글·BMP 밖 문자가 든 이름에서 강조가 그 글자에 맞아야 한다.
   - **지식이 없을 때**
     - catalog가 없으면 후보가 없고 "명령 지식 없음"이 보인다.
     - 빈 catalog는 "명령 지식에 명령이 없음"이다. 둘을 합치지 않는다.
     - 후보가 없어도 입력한 글자로 확정할 수 있다(`Confirmed`).
   - 고른 후보는 그 철자를 입력값으로 넣는다. alias를 이름으로 바꾸지 않는다.
   - 후보 계산이 1 ms를 넘을 수 있으면 백그라운드에서 한다(PF-3). 늦은 결과는 `set_candidates`의 값 검사로 버린다.
4. **WindowTime·Description 칸**
   - `TextInput`이다. 입력한 글자 그대로 `SetRow`에 넣는다.
   - WindowTime의 숫자 여부를 검사하지 않는다. 읽히지 않는 값은 반영 뒤 계획의 미확정으로 드러난다.
5. **Params 쌍**
   - 데이터 행의 Params를 펼치면, 쌍마다 한 줄(고정 높이)이 그 행 아래에 생긴다. 줄에는 키와 값이 따로 있다.
   - 할 수 있는 것: 값 바꾸기, 키 바꾸기, 쌍 넣기(앞 또는 끝), 쌍 빼기. 각각 `ParamCommand`의 SetValue·Rename·Insert·Remove다.
   - Params 전체가 미확정(`input`이 Unresolved)이면 쌍 편집을 열지 않는다. 원문 Params 글자와 그 이유를 보인다. 모델이 거절할 편집을 화면이 보내지 않는다.
   - 펼침은 화면 상태다. 접힘처럼 행 ID로 기억하고 저장하지 않는다.
6. **대표 시간 쓰기**
   - 슬롯 머리에서 그 슬롯의 창 값 W를 입력해 `SetWindow`를 요청한다.
   - 미리보기는 WindowTime이 실제로 바뀌는 행의 목록이다(줄 번호, 전 글자 → W). 이미 W인 행은 목록에 없다(SLOT-4, 문서 03 §1 L22).
   - 대표 시간(계획 공유 관측)과 입력한 W는 다른 것이다. 미리보기의 영향과 반영 뒤의 계획으로만 새 대표 시간이 보인다. 입력한 W를 대표 시간으로 바로 보이지 않는다.
7. **미리보기와 반영의 화면**
   - 슬롯 패널 안의 미리보기 자리다. 키트에 모달이 없다(T073 결정 1).
   - 보이는 것:
     | 상태 | 보이는 것 |
     |---|---|
     | Calculating | 계산 중 |
     | Failed | 원인. `SlotError`의 모든 갈래(형식 원천 넷 포함)와 그 안의 편집 오류마다 한국어 문구. 문구 표는 이 뷰의 상수이고 근거를 주석에 둔다(ST-3) |
     | Ready | 바뀌는 셀마다 줄 번호·칸·전후 글자(원문과 해제 값). 다섯 영향마다 종류·Changed/NoChange/Undetermined·이유·notice. 바뀌는 것이 없으면 "바뀌는 것 없음" |
     | 낡음(`slot_preview_freshness`가 Stale) | "문서가 바뀌어 다시 계산해야 함". 반영할 수 없다 |
     | Submitted | 반영 요청을 보냄. 결과 receipt가 오기 전에는 성공으로 보이지 않는다 |
   - **legacy `Timeout` 파일**
     - WindowTime 칸 쓰기와 대표 시간 쓰기의 `UnavailableColumn` 거절이 "legacy Timeout 헤더라 시간 칸을 쓸 수 없음(문서 02 §1 L28)"처럼 원인으로 보인다.
     - 아무것도 쓰지 않는다. 다른 칸으로 대신 쓰지 않는다.
   - **반영**
     - 반영은 Ready이고 낡지 않은 미리보기만이다(버튼과 키).
     - receipt가 `Edited(Ok)`면 끝이다. `Stale`이나 편집 오류면 그 원인이 보인다. 자동으로 다시 계산하거나 재제출하지 않는다.
   - 미리보기의 목록은 셀이 많을 수 있다(큰 슬롯의 대표 시간 쓰기). 가상 목록(고정 높이)으로 그리고 비용이 보이는 행에 비례한다.
   - **영향의 문구**
     - 다섯 영향과 그 이유의 문구 표는 이 뷰의 상수다. 근거(`Rule::reference()` 또는 문서 절)를 주석에 둔다.
     - 영향은 "계획(Studio 계산)"이다. 실행의 변화라고 쓰지 않는다(문서 03 §6).
8. **되돌리기·다시 하기·저장**
   - 슬롯 패널의 문맥에서 `ctrl-z`·`ctrl-y`·`ctrl-s`가 원문 뷰와 같은 `DocumentCommand::Undo`·`Redo`·`Save`를 보낸다.
   - 입력이 열려 있는 동안에는 보내지 않는다. 원문 뷰의 편집 중 저장 거절과 같다.
9. **닫기 확인이 물을 조회**
   - 슬롯 뷰가 공개 조회를 낸다. 확정하지 않은 입력과 반영하지 않은 미리보기(Calculating, Ready, Submitted 뒤 receipt 전)를 가진 문서를 알린다. 모양은 원문 뷰의 `SourceView::uncommitted_documents()`를 따른다.
   - **이 작업은 `hbstudio`를 고치지 않는다.** `CloseGuard`가 이 조회를 묻게 잇는 것은 T103 뒤의 조립 작업이다. 그 전에는 슬롯 뷰의 확정하지 않은 입력이 닫기 확인에 들지 않는다. 문서의 저장하지 않은 편집은 지금처럼 T073이 묻는다. 이 사실을 보고서와 점검표에 적는다.
10. **지식과 원천**
    - 지식이 없으면 영향은 `hbs_plan`의 미확정 이유 그대로이고, 바뀌는 셀 목록은 나온다(14.3절). 화면이 영향을 지어내지 않는다.
    - 형식 문서(`.hbtc`)는 `Workspace`의 보이는 문서가 아니라 이 뷰의 대상이 아니다. 형식 원천의 슬롯 명령(T086)을 쓰는 화면은 F4의 일이다. `SlotError`의 형식 원천 갈래도 문구는 둔다(결정 7).
11. **담당과 리뷰.** 담당은 dev-b(UI)다. 리뷰는 reviewer-hbstudio-3이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(창·입력·화면 읽기 금지), 4절 규칙 2·4, 8절, 9절
- `docs\03_슬롯_시간_증거_표시.md` §1·§3·§6, `docs\02_CSV_Params_Batch_핵심.md` §1·§2
- `docs\spec\requirements.md` 1.3절(SLOT-1~6과 수용 기준), CAT-2, AC-2.2·AC-3.1·AC-3.2
- `docs\spec\ux.md` 3절(상태와 출처 라벨), 5절(슬롯 카드), 9절(스타일)
- `docs\interfaces\hbs_project.md` 10.2절(편집 요청과 게시), 10.5절, 13.3절(catalog를 넣는 때), 14절 전부, 15.9절(T086의 형식 원천 슬롯 명령)
- `docs\interfaces\hbs_ui.md` T058 절, T068 절(콤보박스), T071 절
- `docs\interfaces\hbs_catalog.md` 3절(검색과 일치 위치)
- `docs\interfaces\hbs_doc.md` 6.2·6.5절(Params 쌍 편집과 거절)
- `docs\architecture\quality-rules.md`: PF-1~PF-3, ST-1·ST-3·ST-4, FB-1, TS-1·TS-5·TS-6·TS-12
- `crates\hbs_view_slot\README.md`, 조율 폴더 `tasks\T077-slot-view\report-r2.md`(설계와 키), `tasks\T075-slot-edits\review-r2.md`(관찰 1), `tasks\T073-close-unsaved\brief.md`(결정 2·5)

## 제약

### 수정 가능 경로
- crates/hbs_view_slot/**
- crates/hbs_project/src/service.rs (Project의 catalog 읽기 하나를 더하기만. 결정 3)
- crates/hbs_project/src/service/tests.rs (그 읽기의 시험만)
- docs/interfaces/hbs_project.md (Project 표에 그 한 줄만)

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md (Project 표에 catalog 읽기 한 줄. 나머지는 그대로)

### 접점
- 쓰는 접점: 모델 계층(접점 2: 슬롯 명령과 미리보기, 문서 명령, 공유 선택, 명령 지식), 위젯 키트(접점 3: 입력창, 콤보박스, 목록), 명령 지식(접점 5: 검색)
- 제안할 접점: 접점 2의 Project에 catalog 읽기 하나(더하기). 슬롯 뷰가 새로 내는 조회(결정 9)는 보고서와 패키지의 문서 주석에 적는다. 조립 작업이 그것을 쓴다.

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.
- 대조한 것(main)
  - `hbs_view_slot`의 일반 의존은 gpui, `hbs_ui`, `hbs_project`, `hbs_doc`, `hbs_plan`, `hbs_catalog`이고, dev 의존은 gpui `test-support`다.
  - 가짜 명령 지식(`hbs_catalog`), 가짜 문서(`hbs_project`), 조합 사건(gpui 시험 플랫폼)으로 시험할 수 있다.
- 견본 실행 파일은 두지 않는다. 두려면 dev 의존 `gpui_platform`이 필요하다. 사용자 점검은 T103 뒤의 실행 파일로 한다.

### 범위 밖
- M2-C2의 구조 명령과 지우기 미리보기의 raw 줄 표시(결정 기록 41)
- `hbstudio`의 변경: 닫기 확인 잇기, 등록(T103 뒤의 조립 작업)
- 명령 설명 패널(M2-D), Expect 후보(CAT-4)
- 형식 원천의 슬롯 편집(F3-B·F4)
- `hbs_project`의 결정 3 밖 변경, `hbs_ui`, `hbs_plan`, 다른 뷰의 변경

### 그 밖의 제약
- **포그라운드와 render**(PF-1·PF-3): render 안에 IO, 계산, 정렬, 문서 크기에 비례하는 일이 없다. 후보 계산과 큰 목록 준비는 render 밖이다.
- **숨은 동작이 없다**(FB-1)
  - 미리보기 없이 반영하지 않는다. 낡은 미리보기를 반영하지 않는다.
  - 거절을 다른 편집으로 대신하지 않는다. 입력을 고쳐 넣지 않는다.
  - 저절로 확정하지 않는다.
- **창과 입력**: gate의 시험은 gpui 시험 플랫폼이다. 시험 플랫폼 안의 가짜 키·마우스·IME 사건은 허용한다. 실제 창, 데스크톱 입력, 화면·창 상태 읽기는 쓰지 않는다(`AGENTS.md` 3절). 실행 파일을 띄우지 않는다.
- **시험 파일**: 열린 문서가 필요한 시험은 `target\` 아래 자기 폴더에 가짜 CSV를 쓰고 연다. 성공하면 지운다(TS-12).
- **경로 밖의 기존 시험을 지킨다**: T103의 `hbstudio` 시험(`assembly_tests.rs`, 브랜치 0850a2b)이 슬롯 뷰에서 기대는 것이 셋 있다. 이 셋을 바꾸지 않는다. T103이 먼저 병합되면 gate가 그 시험을 함께 돈다.
  - `SlotPanel::frame().rows`가 비지 않음
  - 접기 단추의 그리기 이름 `slot-fold-label`과 그 단추의 키트 그리기
  - 패널이 자기 편집기 바탕색(`Token::EditorBackground`)을 그림
- **기대값**: 문서와 접점 문서에서 손으로 계산한다(TS-5). 기대값 옆에 근거를 적는다.
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 부품의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

모두 gate가 도는 창 없는 시험으로 확인한다. 눈으로 볼 것은 사용자 점검표로 넘긴다.

경계

1. 변경은 수정 가능 경로뿐이다. `hbstudio`가 바뀌지 않는다. 매니페스트·lock이 그대로다. T077의 기존 시험과 `hbs_project`의 시험이 뜻을 바꾸지 않고 통과한다. 그 밖의 제약의 세 기대(T103의 시험)가 그대로다.
1-1. catalog 읽기: `set_catalog`로 넣은 Arc와 같은 값이 나온다. None을 넣으면 None이다.

칸과 대표 시간

2. 명령 칸
   - 가짜 명령 지식에서 입력한 글자의 후보가 `search` 순서로 나온다.
   - 강조 범위가 한글·BMP 밖 문자가 든 이름에서 그 글자에 맞는다(바이트 범위로 단정).
   - 후보를 고르면 미리보기의 Command 셀이 전 → 고른 철자다. alias를 고르면 alias 글자다.
   - 반영하면 문서의 그 셀이 바뀌고, 되돌리기 한 번에 돌아간다.
3. 지식 없음과 빈 지식이 서로 다른 문구다. 후보 없이 입력한 글자로 확정한 값이 그대로 미리보기에 간다.
4. WindowTime·Description: 둘레 공백, 쉼표, 큰따옴표, 한글이 든 입력이 그 글자 그대로 미리보기의 해제 값이 된다. 숫자가 아닌 WindowTime도 거절하지 않는다.
5. Params 쌍
   - 쌍마다 줄이 생긴다.
   - 값 바꾸기, 키 바꾸기, 넣기, 빼기의 미리보기가 그 Params 셀의 전후를 보인다. 생략·`key=`·`0`·`false`가 서로 다르게 보인다(AC-2.2).
   - 미확정 Params는 쌍 편집이 없고 원문과 이유가 보인다.
6. 대표 시간(결정 6)
   - Action 100·300과 Expect 1000의 슬롯(문서 03 §1 L20)에 W=300을 쓰면, 미리보기 목록은 100과 1000의 두 행이고 300의 행은 없다.
   - 반영 뒤 세 행이 300이고, 대표 시간은 새 계획의 값이다.
7. legacy `Timeout` 파일에서 WindowTime 칸 쓰기와 대표 시간 쓰기가 원인이 보이는 실패다. 파일과 문서가 그대로다.

미리보기와 반영

8. 상태: Calculating, Ready, Failed, 낡음, Submitted가 각각 결정 7의 표대로 보인다. 시험 실행기의 순서 제어로 재현한다(sleep 없이).
9. 낡음: 미리보기 뒤 문서를 바꾸면(시험이 보낸 편집) 반영할 수 없고, 다시 계산하라는 문구가 보인다.
10. 마지막 요청이 이긴다. 계산 중에 두 번째 입력을 확정하면 화면의 미리보기가 두 번째 것이다.
11. 바뀌는 것 없음: 같은 값을 쓰면 "바뀌는 것 없음"이고, 반영해도 이력 단계가 생기지 않는다.
12. 영향: 다섯 영향이 종류·결과·이유와 함께 보이고 "계획" 출처가 붙는다. 지식이 없으면 미확정 이유가 보이고 셀 목록은 있다.
13. 반영 receipt: Stale과 편집 오류가 원인으로 보인다. 자동 재제출이 없다.

입력·키·닫기

14. 입력
    - 입력은 하나뿐이다.
    - 입력 중 보이는 문서가 바뀌면 입력이 버려지고 그 사실이 보인다.
    - Escape는 입력과 미리보기를 버린다.
    - 조합 중 Enter는 미리보기를 요청하지 않는다(시험 플랫폼의 IME 사건).
15. 키
    - 새 바인딩은 문맥이 있고, `install_text_input_keymap`보다 먼저 등록된다. 예약 키를 쓰지 않는다.
    - 편집 열기·확정·취소·반영·되돌리기·다시 하기·저장이 키로 된다.
    - 입력 중에는 되돌리기·저장을 보내지 않는다.
16. 닫기 확인의 조회(결정 9)
    - 확정하지 않은 입력, Calculating·Ready 미리보기, Submitted 뒤 receipt 전에는 조회가 그 문서를 알린다.
    - 반영이 끝나거나 버리면 알리지 않는다.
    - 실행 파일의 닫기 대화와의 연결은 이 작업의 시험이 아니다(조립 작업).
17. 비용: 1만 행 문서에서 편집 입력과 미리보기 목록이 있어도 만드는 행의 수가 보이는 범위에 비례한다(PF-2).

보고

18. **사용자 확인 필요 점검표**(10분)
    - 준비: T103과 이 작업이 병합된 main의 실행 파일, 설정 1번에 대역 `hbs_hilbench_double-classified.exe`(T078), 대역의 견본 `fixtures\classified.csv`를 시험 폴더에 복사해 연다.
    - 볼 것:
      - 명령 칸의 후보와 강조
      - WindowTime·Params 쌍 편집
      - 대표 시간 쓰기의 바뀌는 행 목록
      - 영향 안내
      - 반영 뒤 되돌리기 한 번
      - legacy Timeout 파일의 거절 문구
      - 키보드만으로 하는 편집
      - 한글 입력
      - (닫기 확인은 조립 작업의 점검표로 넘긴다. 그 전에는 슬롯 뷰의 확정하지 않은 입력이 닫기 대화에 들지 않는다)
    - 화면의 "대역"과 "연동 미검증"이 늘 보이는지
19. 보고서에 적을 것: 편집 키 배치, 미리보기 자리의 모양, 문구 표와 근거, 닫기 확인의 조회와 조립이 이을 순서, 시험의 수와 시간, gate의 시간. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 영향이 실제 실행의 변화라고 쓰지 않는다(문서 03 §6).
- 입력한 대표 시간 W가 곧 공유 관측 창이라고 쓰지 않는다. 공유 관측은 계획의 계산이다(문서 03 §1).
- 후보 목록이 설치본의 명령 전부라고 쓰지 않는다(접점 5 문서 3절의 `Missing`).
- 시험 플랫폼의 입력·그리기가 실제 Windows와 같다고 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T105-slot-edit\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T105-slot-edit\brief.md`
- 창의 마지막 줄: `REPORT T105 r1 <커밋> gate=PASS|FAIL`
