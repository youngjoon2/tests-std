# T086 저작 형식 3차 2부(F3-B): 형식 원천의 슬롯 명령, 형식 줄로 위치 옮기기, 실행 기록의 형식 보관, Wait 경고 (`hbs_project`, 접점 2에 더하기)
- task: T086-script-model-2 | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T086-script-model-2 | base: main@4c4520c39c4a7997e7ecff5029b7edb639d57117 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준 main에는 다음이 있어야 한다. 로드맵 "저작 형식"의 F3를 둘로 나눈 뒤쪽이다.
- T082(F3-A): 형식 문서 `OpenAuthoring`, 생성 계획, 두 stamp, 산출물 관찰, 명시적 생성, 가져오기(접점 2 문서 15절)
- T083: 생성 문서의 원천 줄 정체성(`hbs_doc::GeneratedDocument`, 접점 1 문서 10절)
- T075: 슬롯 명령과 미리보기(접점 2 문서 14절)

## 문제

1. **형식 문서에서 슬롯 명령이 거절된다.**
   - 지금 `AuthoringCommand::SlotPreview`는 `Rejected(SlotCommandsPending)`이다(15.4절).
   - T075의 명령 표에는 형식 원천의 열이 뜻으로만 있다(14.1절).
     - 슬롯 창 쓰기 = slot 줄의 `window` 하나. 자기 `@` 값을 가진 행은 그대로
     - 행 = 형식의 줄 하나
     - 번호 = tc·slot 줄의 글자
2. **위치가 형식의 줄로 가지 않는다**(FMT-6).
   - 공유 선택은 생성 계획의 document(RowId)로 한다(15.3절).
   - 그 행이 형식의 어느 줄인지 알리는 공개 표면이 없다.
3. **실행 기록이 형식을 모른다**(ADR 0014 "결과", FMT-6).
   - `RunSource { path, bytes, revision_label, revision, stamp }`는 실행한 파일 하나의 바이트만 담는다.
   - `revision_label`은 `stamp.revision()`의 표시다. 형식의 생성 계획 stamp에서 그 칸은 생성 수명 첫 CSV의 읽기 revision이고, 원천 revision이 아니다(15.3절).
4. **Wait의 함정을 알리지 않는다**(FMT-7, ADR 0014 결정 6).
   - waitTime 없는 Wait 행이 슬롯 창 값을 물려받으면 그 값이 직접 대기값이 된다(문서 03 §3 L43~L44).
   - 창의 출처는 생성 대응표의 `WindowOrigin`에만 있다.
5. **지금 표면**(main의 코드와 접점 문서 14·15절, 접점 1 문서 10절과 대조했다)
   - **형식 엔터티**(15절)
     - `OpenAuthoring::snapshot() -> AuthoringSnapshot`
       - `source: Arc<hbs_script::Document>`
       - `plan: Result<Arc<GeneratedPlan>, Arc<PlanError>>`
       - `saved_source`, `saved_plan`, `disk`, `artifact`
       - `dirty`, `can_undo`, `can_redo`, `saving`
     - `GeneratedPlan { document, csv: Arc<GeneratedCsv>, source_lines: Arc<[Option<LineId>]>, stamp }`
       - `source_lines[i]`는 생성 CSV i+1번째 물리 줄의 원천 `LineId`다.
       - `stamp`는 `with_source_revision`을 붙인 `RevisionStamp`다.
     - `SourceStamp`(DocumentId·EditorId·`hbs_script::Revision`)는 원천 편집의 기준이다. 초기 오류에도 있다.
     - `derived()`: 첫 유효 계획 전에는 None이다. 오류 중에는 입력이 멈추고 앞 결과는 낡음이다.
     - `submit(AuthoringCommand::{Edit, SlotPreview, PreviewGeneration, Generate})`와 공통 `DocumentCommand`. 단일 백그라운드 큐이고, receipt와 `AuthoringEvent`가 있다.
     - **공유 선택**: 유효 계획을 게시할 때 `SelectionModel::refresh`에 생성 document와 그 stamp를 넘긴다. 계획이 Err면 `suspend_document`로 그 문서의 조회·검사를 멈춘다(T082 r4).
   - **생성 문서의 행 ID**(접점 1 문서 10절, 결정 기록 39)
     - `GeneratedDocument<LineId>`가 발급한다.
     - 같은 생성 수명 안에서 같은 `LineId` 키의 데이터 후보는 같은 RowId다. 키가 사라졌다 돌아와도 처음 ID가 되살아난다.
     - 생성 수명은 형식 EditorId 하나다. Reload 성공과 다시 열기는 새 수명이다.
     - 독립 재파싱·다른 EditorId의 LineId/RowId는 비교하지 않는다(15.3절).
   - **슬롯 명령**(T075, 14절)
     - 명령: `SlotCommand`(`SetRow`, `Param`, `SetWindow`, `InsertRow`, `DeleteRow`, `DuplicateRow`, `MoveRow`, `Renumber`, `DuplicateSlot`, `DeleteSlot`, `DuplicateTestCase`, `DeleteTestCase`, `NewSlot`, `NewTestCase`)
     - CSV 문서의 표면: `request_slot_preview(base, command)`, `slot_preview()`, `slot_preview_freshness`, `apply_slot_preview`
     - 미리보기: `SlotPreviewStatus`, `SlotPreview`(`cells`, `inserted`, `removed`, `moved`, `impacts`), `SlotError`
     - 영향은 `hbs_plan::EditSession`(`new`, `apply`, `apply_diff`, `snapshot`)과 `compare_edits`로 계산한다.
   - **형식 편집**(접점 12 문서 9절): `SetField`, `SetWindow`, `InsertLine`, `DeleteLine`, `DuplicateLine`, `MoveLine`, `LinePosition`, `EditOutcome.reparented`
   - **생성 대응표**(`GeneratedCsv.rows`): 구조 행마다 CSV 줄, 원천 줄, 부모 tc·slot 줄, `WindowOrigin::{Row, Slot, Empty}`
   - **실행**(9절)
     - `RunModel::start_availability(disk, document)`와 `start(disk, document, stamp, ..)`는 그 문서의 바이트가 디스크와 같을 때만 시작한다.
     - 기록은 Studio JSON 판 1이다. 읽을 때 필수·추가 키를 검사한다.
   - **Studio 검사**(`hbs_plan`)
     - `StudioCheck { source, kind, target, fact }`. `CheckKind`는 `ExplicitWaitTime`, `ActiveResource`, `ReferenceBeforeDefinition`이다.
     - 계획의 Wait 행에는 직접 대기와 그 근거(`DirectWaitSource::{ExplicitParam, WindowTime}`)가 있다.

정해진 것(다시 정하지 않는다)
- **화면은 원천을 모른다**(T075 결정 2). 같은 `SlotCommand`와 미리보기 타입을 쓴다. 형식으로 옮기는 코드는 모델 안의 한 곳이다.
- **형식 문서는 `DocumentSnapshot`과 따로 나타낸다**(결정 기록 40). 기존 CSV 소비자와 그 표면은 그대로다.
- **형식에는 CSV 밖의 의미가 없다**(ADR 0014 결정 3). 영향은 생성 CSV로 `hbs_plan`이 계산한 그대로다.
- **번호와 줄바꿈을 지어내지 않는다**(T075 결정 5).
- **결과의 모호함은 그대로 드러낸다**(FMT-6, 명세 4절). 결과 행을 지금의 다른 원천 줄에 대응시키지 않는다. 독립 재파싱의 줄 ID를 지금 편집기의 ID와 견주지 않는다(15.3절).
- **Wait 경고는 오류가 아니다**(ADR 0014 결정 6). 분류가 미검증(HC-154)이다.

## 목표

1. 형식 문서에서 T075의 모든 슬롯 명령이 미리보기와 반영을 가진다. 화면은 CSV 문서와 같은 꼴로 쓴다.
2. 생성 계획의 행과 슬롯이 형식의 어느 줄인지 알 수 있다. 실행 결과는 그 실행 때의 형식 줄로 간다.
3. 형식 문서의 실행 기록이 형식 바이트와 생성 CSV 바이트를 함께 담는다.
4. 슬롯 창을 물려받은 waitTime 없는 Wait 행이 경고로 보인다.

## 매니저 결정

1. **나눔**
   - 이 작업은 모델 계층이다. 화면(미리보기의 형식 줄 표시, 위치로 가기, 경고 목록)은 F4다.
   - `hbs_script`, `hbs_doc`, `hbs_plan`은 바꾸지 않는다. 모자라면 멈추고 보고한다.
2. **형식 원천의 슬롯 명령**
   - **표면**
     - `OpenAuthoring`에 CSV 문서의 14.2절과 같은 꼴의 요청·관찰·낡음·반영을 둔다. `AuthoringCommand::SlotPreview`를 쓸지 따로 둘지는 네가 정한다.
     - `SlotCommand`, `SlotPreviewStatus`, `SlotPreview`, `SlotError`를 그대로 쓰고, 형식 쪽 내용과 오류는 더하기로 낸다.
     - 지금의 `Rejected(SlotCommandsPending)`는 없어진다. 그것을 기대하던 시험은 이 작업의 동작으로 바꾼다.
   - **좌표와 기준**
     - 명령은 지금 생성 계획의 document의 RowId와 `SlotKey`를 가리킨다.
     - 기준은 원천 revision을 담은 stamp다. 지금의 자리표 변형은 `AuthoringCommand::SlotPreview { base: SourceStamp, command }`다. 좌표를 읽은 생성 계획이 그 원천 revision의 것이어야 하고, 원천이 바뀌면 `Stale`이다.
     - 계획이 Err면 계산하지 않고, 그 `PlanError`가 원인인 실패다.
   - **옮기기**
     - 모델이 RowId·SlotKey를 `source_lines`와 대응표로 형식 줄 ID로 옮겨 `hbs_script` 편집 묶음 하나를 만든다.
     - 반영은 `AuthoringCommand::Edit`와 같은 큐·기준 재검사·한 이력 단계다.
   - **형식에서 관찰되는 결과.** 그 밖의 줄은 바이트가 그대로다.
     | 명령 | 형식에서 |
     |---|---|
     | `SetRow` | 그 행 줄의 Command·`@`·Description. WindowTime 쓰기는 그 행의 `@`다(slot `window`는 그대로) |
     | `Param` | 그 행의 Params 글자 전체를 쓴다. 새 글자는 같은 Params 셀에 `hbs_doc`의 쌍 편집을 한 것과 같은 해제 값이다(접점 1 문서 6.2) |
     | `SetWindow` | 그 슬롯 키의 모든 slot 줄(떨어진 블록 포함)의 `window`. 자기 `@`를 가진 행은 그대로다 |
     | `InsertRow` / `DuplicateRow` / `MoveRow` / `DeleteRow` | 같은 슬롯 블록 안의 행 줄 하나. 자리는 명령이 가리킨 행의 앞·뒤 또는 슬롯의 마지막 행 뒤 |
     | `Renumber`(슬롯·TC) | 그 키의 tc·slot 줄의 번호 글자 |
     | `Renumber`(행 하나) | 그 행만 새 번호가 되도록 그 행 앞에 새 tc·slot 줄을 넣고, 뒤의 행들이 원래 번호를 지키도록 그 행 뒤에 원래 tc·slot 줄을 다시 넣는다. 생성 CSV에서 바뀌는 셀은 그 행의 TC·Sequence뿐이다 |
     | `DuplicateSlot` / `DeleteSlot` / `DuplicateTestCase` / `DeleteTestCase` | 그 키의 블록(떨어진 블록 포함)의 줄들. 복제는 마지막 원본 블록 뒤에 새 번호의 블록으로 |
     | `NewSlot` / `NewTestCase` | 주어진 번호의 tc·slot 줄과 빈 행 하나 |
   - `SetWindow`가 CSV 원천과 다르게 동작하는 것(`@` 행은 그대로)은 T075 표대로다. 미리보기의 `cells()`가 실제로 바뀌는 행만 보이므로 그 차이가 화면에 드러난다.
   - 줄바꿈은 T075의 선택 규칙을 형식의 물리 줄에 그대로 쓴다.
   - **미리보기의 내용**
     - 생성 CSV 쪽은 지금 꼴 그대로다: `cells()`, `inserted()`, `removed()`, `moved()`, `impacts()`
     - **반영하면 실제로 생기는 생성 CSV와 미리보기의 생성 CSV 쪽이 같아야 한다.** 형식 편집을 복사본에 적용해 다시 생성한 바이트로 확인한다.
     - **옮긴 행은 영향 계산에서도 같은 행이다.** CSV 원천의 `MoveRow`와 같은 영향 종류가 나와야 하며, 지우고 넣은 것으로 보이지 않는다. 계산 방법(`EditSession`에 무엇을 넣는지)은 네가 정해 접점 문서에 적는다.
     - 형식 쪽을 더한다: 바뀌는 형식 줄(전후 원문), 넣고 지우는 형식 줄, `reparented`
     - 형식 편집이 거절되면(`hbs_script` 오류) 원인이 보이는 실패다.
   - 낡음·대신하기·거절 규칙(`Stale`, `Superseded`, `NotReady`, `AlreadySubmitted`)은 T075 그대로다.
3. **위치를 형식 줄로**
   - **지금 계획**: 유효한 생성 계획의 RowId·`SlotKey`에서 형식 줄 ID와 지금 줄 번호를 찾는 표면, 거꾸로 형식 줄에서 RowId를 찾는 표면을 더한다.
     - 행은 `source_lines`로 간다. 슬롯은 그 키의 slot 줄들(떨어진 블록 포함)로 간다.
     - raw 줄의 행도 형식 줄로 간다. 그 행의 의미는 주장하지 않는다.
   - **계획이 Err면** "계획 없음(형식 오류)"이다. 선택이 멈추는 것(T082 r4)과 같이, 옛 계획의 대응을 지금 사실로 보이지 않는다.
   - **다른 stamp의 RowId**(낡은 조회 등)
     - 같은 생성 수명이고 그 RowId가 지금 계획에 있으면 그 행의 지금 줄이다.
     - 지금 계획에 없으면 "지금 계획에 없음"이다.
     - 다른 수명(Reload 성공, 다시 열기)이면 "대응 없음"이다.
     - 줄 번호나 순서로 가까운 줄을 고르지 않는다.
4. **실행 기록**
   - 형식 문서의 실행은 생성 CSV로 한다(I9).
     - 시작할 수 있는 것은 `dirty`가 false이고, 계획이 Ok이고, `artifact`가 `Matches`일 때뿐이다. 아니면 원인이 보이는 시작 불가다.
     - `RunModel`에는 산출물 관찰의 CSV 디스크 스냅샷, 생성 계획의 document, 생성 계획의 stamp를 넘긴다.
   - 기록은 실행한 CSV(경로와 바이트, 지금 그대로)와 함께 형식 파일의 경로와 그때의 바이트(`saved_source`)를 담는다.
   - 기록의 revision 표시는 형식 원천 revision이다. 생성 계획 stamp의 `revision()`을 형식의 revision으로 보이지 않는다(15.3절).
   - **결과의 형식 줄**
     - 기록의 형식 바이트로 다시 생성해 대응을 만든다. 다시 만든 CSV가 기록한 CSV 바이트와 다르면 대응을 쓰지 않고 그 사실을 보인다.
     - 결과 행은 **실행 당시 형식의 줄 번호**로 간다. 그 다시 파싱한 원천의 줄 ID를 지금 편집기의 ID와 견주지 않는다.
     - 지금 원천의 바이트가 기록의 형식 바이트와 같을 때만 같은 줄 번호가 지금 원천의 줄이다. 다르면 "지금 원천과 다름: 실행 당시 줄만"이다.
   - 실행 상태 파일의 판을 어떻게 올릴지(새 판 또는 추가 키)는 네가 정한다. 그 읽기 검사도 같은 작업에서 고친다.
     - 지금 판의 파일은 지금처럼 읽힌다. 형식 정보가 없는 기록은 "형식 없음"이다.
     - 모르는 판은 지금처럼 거절이다.
5. **Wait 경고**
   - 형식 문서의 분석에 모델 쪽 경고 목록을 더한다. `hbs_plan`의 `StudioCheck`를 바꾸지 않는다.
   - **조건**: 다음을 모두 만족하는 행
     - 계획의 분류가 Wait다(공급된 분류, 미검증 포함).
     - 직접 대기의 근거가 WindowTime이다. 곧 waitTime이 없다.
     - 그 행의 생성 대응표 `WindowOrigin`이 Slot이다.
   - 경고는 파생 결과(`derived()`의 결과)와 **같은 stamp의** 생성 계획으로 계산한다. stamp가 다르면 계산하지 않고 낡음이다.
   - 경고에 드는 것: 그 행(생성 계획 RowId와 형식 줄), slot 줄, 물려받은 창 글자, 근거(문서 03 §3 L43~L44, HC-154)
   - **계산하지 못하는 경우**
     - 명령 지식이 없거나, 분류가 제공되지 않았거나, 이름이 맞지 않는 행은 경고 "없음"이 아니라 "확인 못 함"과 그 수다. 이름으로 Wait를 정하지 않는다(문서 03 §3 L51).
     - 계획이 Err면 경고를 계산하지 않고 "계획 없음"이다.
6. **비용**
   - 명령 번역과 미리보기는 T075처럼 백그라운드다. 복사본의 형식 편집, 생성 두 번, 계획 두 번이 든다.
   - 1만 행 형식 문서에서 `SetWindow`와 `Renumber`(행)의 미리보기 시간을 재어 보고서와 접점 문서에 적는다. 시험이 시간을 단정하지는 않는다.
7. **접점 문서**
   - `docs\interfaces\hbs_project.md` 14.1절의 형식 열을 "F3 구현 예정"에서 이 작업의 동작으로 고친다.
   - 15절에 더한다: 형식 원천의 슬롯 명령, 위치 옮기기, 실행 기록의 형식 정보, Wait 경고, 비용, 호출자가 가정하면 안 되는 것. 15.4절 표의 `SlotPreview` 행은 바뀐 동작으로 고친다.
8. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절, 4절 규칙 1·3·5, 8절, 9절
- `docs\adr\0014-authoring-format.md` 전부
- `docs\spec\requirements.md` 1.12절(FMT-3·FMT-6·FMT-7), SLOT-2, AC-F.3
- `docs\03_슬롯_시간_증거_표시.md` §3
- `docs\interfaces\hbs_script.md` 3·4절, 7절, 9절
- `docs\interfaces\hbs_project.md` 9절(실행), 10.5절, 14절, 15절 전부
- `docs\interfaces\hbs_doc.md` 6.2절(Params 쌍 편집), 10절(생성 문서의 원천 줄 정체성)
- `docs\interfaces\hbs_plan.md` 6절(직접 Wait), 11절(편집 영향), 14절(Studio 검사)
- `docs\architecture\quality-rules.md`: PF-3, FB-1, TS-1·TS-5·TS-6·TS-12
- 조율 폴더 `tasks\T075-slot-edits\brief.md` 결정 1·2·5, T082의 결정 기록 39·40과 r4

## 제약

### 수정 가능 경로
- crates/hbs_project/**
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md (14.1절의 형식 열, 15절에 더하기와 15.4절의 SlotPreview 행. 앞 작업이 쓴 다른 절은 그대로)

### 접점
- 쓰는 접점: 저작 형식(접점 12), 문서(접점 1: Params 쌍 편집, 생성 문서), 실행 계획(접점 6: 편집 영향, Studio 검사)
- 제안할 접점: 접점 2에 형식 원천의 슬롯 명령, 형식 줄로 위치 옮기기, 실행 기록의 형식 정보, Wait 경고(더하기)

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.

### 범위 밖
- 화면 전부(F4)
- `hbs_script`, `hbs_doc`, `hbs_plan`의 변경. 모자라면 멈추고 보고한다
- 형식 원천의 AI 변경 제안(F5)
- 실행 결과·진행 화면(M6)

### 그 밖의 제약
- **숨은 보정이 없다**(FB-1)
  - 번호를 고르거나 고치지 않는다.
  - 모호한 위치를 가까운 줄로 고르지 않는다.
  - 다시 만든 대응이 기록과 다르면 쓰지 않는다.
  - 경고를 확인 못 한 것을 경고 없음으로 보이지 않는다.
  - 옛 계획의 대응을 지금 사실로 보이지 않는다.
- **기존 동작**: CSV 문서의 슬롯 명령, 선택, 실행, 기존 실행 기록의 읽기, T082의 형식 문서 동작이 그대로다. 기존 시험이 통과한다(결정 2의 `SlotCommandsPending` 시험은 예외).
- **시험 파일**: `target\` 아래 자기 폴더(TS-12). 실제 hilbench·네트워크·장비·sleep을 쓰지 않는다(TS-6). 실행은 지금 실행 시험의 test-only 상대를 쓴다.
- **기대값**: 형식과 생성 CSV의 기대 바이트는 손으로 계산한다(TS-5).
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 표면의 모양과 내부 구조는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

경계

1. 변경은 수정 가능 경로뿐이다. 매니페스트·lock이 그대로다. 기존 공개 서명이 그대로이고 기존 시험이 통과한다(결정 2의 예외는 보고서에 적는다).

슬롯 명령

2. 형식 문서에서 표의 명령마다 미리보기·반영·한 번 undo를 시험한다. 형식과 생성 CSV의 전체 기대 바이트를 단정한다.
   - 형식 fixture: 떨어진 같은 슬롯 블록, 자기 `@`를 가진 행, 주석·빈 줄, raw, CRLF와 끝 줄바꿈 없음
   - 미리보기의 생성 CSV 쪽이 반영 뒤 실제로 생성된 CSV와 바이트가 같다.
3. `SetWindow`: 그 슬롯의 모든 slot 줄의 `window`가 바뀌고 `@` 행은 그대로다. 미리보기 `cells()`에 바뀌는 행만 있다.
4. `Renumber`(행 하나): 생성 CSV에서 그 행의 TC·Sequence만 바뀐다. 다른 행의 셀과 순서가 그대로다. 미리보기에 `reparented`가 있으면 보인다.
5. `MoveRow`: 영향의 종류가 같은 내용의 CSV 문서에서 `MoveRow`를 했을 때와 같다. 옮긴 행이 지우고 넣은 것으로 나오지 않는다.
6. `Param`: 같은 명령을 같은 내용의 CSV 문서에 했을 때와 생성 CSV의 Params 해제 값이 같다.
7. 거절: 계획 Err(형식 진단), 형식 편집 거절, 낡은 미리보기가 각각 원인이 보이는 값이고 원천이 그대로다.

위치·실행·경고

8. 위치
   - 유효 계획의 RowId·`SlotKey`에서 형식 줄로, 형식 줄에서 RowId로 간다.
   - 계획이 Err면 "계획 없음"이다.
   - 같은 수명에서 그 줄을 지운 뒤의 옛 RowId는 "지금 계획에 없음"이고, 되돌리면 다시 그 줄이다.
   - Reload 성공 뒤의 옛 RowId는 "대응 없음"이다.
9. 실행
   - `dirty`, 계획 Err, `artifact`가 `Matches`가 아님이 각각 시작 불가와 원인이다.
   - 시작한 기록에 실행한 CSV와 형식의 경로·바이트가 있다. revision 표시가 형식 원천 revision이다.
   - 앱을 다시 연 뒤에도 그 기록이 읽힌다. 지금 판의 기존 기록 파일도 그대로 읽힌다.
   - 결과 행이 실행 당시 형식의 줄 번호로 간다.
   - 지금 원천이 기록과 다르면 "실행 당시 줄만"이다.
   - 형식 바이트로 다시 만든 CSV가 기록과 다르면 대응을 쓰지 않는다.
10. Wait 경고: 가짜 명령 지식(분류 Wait)으로
    - 슬롯 창을 물려받은 waitTime 없는 Wait 행은 경고다.
    - 다음은 경고가 아니다: 자기 `@`를 가진 행, waitTime이 있는 행, 분류가 Wait가 아닌 행
    - 지식이 없으면 "확인 못 함"이다.
    - 계획이 Err면 "계획 없음"이다.
    - 파생 결과와 생성 계획의 stamp가 다르면 경고가 낡음이다.

보고

11. 보고서에 적을 것: 명령별 형식 편집 표, `Renumber`(행)의 줄 구성, 영향 계산의 방법(결정 2), 위치 대응의 표면, 실행 상태 파일의 판 결정, 경고의 조건과 근거, 결정 6의 측정값과 조건
12. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 경고가 hilbench의 판정이라고 쓰지 않는다. 생성 CSV를 문서 03 §3으로 읽은 Studio의 경고이고, 분류는 미검증이다(HC-154).
- 결과 행과 형식 줄의 대응이 hilbench의 행 식별자로 확인됐다고 쓰지 않는다(HC-166, 제안 P4).
- 형식 원천의 미리보기 영향이 실제 실행의 변화라고 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T086-script-model-2\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T086-script-model-2\brief.md`
- 창의 마지막 줄: `REPORT T086 r1 <커밋> gate=PASS|FAIL`
