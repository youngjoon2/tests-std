# T082 저작 형식 3차 1부(F3-A): 모델에서 형식 문서를 열고 고치고 저장하기, 생성 CSV로 계획, 산출물 지키기와 가져오기 (`hbs_project`, 접점 2에 더하기)
- task: T082-script-model | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T082-script-model | base: main@8fb66577a2be3044b82d2908387734cd1f6b069c | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준 main에는 다음이 있어야 한다.
- T081(F2): `hbs_script`의 가져오기와 편집 모델
- T075(M2-B): 모델의 슬롯 명령과 미리보기(접점 2 문서 14절)

로드맵 "저작 형식"의 F3를 둘로 나눈 앞쪽이다. 뒤쪽(F3-B)은 형식 원천의 슬롯 명령, 위치 옮기기(FMT-6), 실행 기록(형식·CSV 보관), Wait 경고(FMT-7)다. 같은 폴더의 `F3B-brief.md`다.

## 문제

1. **모델이 형식 파일을 모른다.**
   - `hbs_script`는 해석·생성·가져오기·편집을 하는 순수 모듈이다. 그러나 파일을 열고, 고친 것을 저장하고, 저장할 때 CSV를 만드는 곳이 없다(FMT-1·FMT-2).
   - 계획과 Studio 검사는 생성 CSV로 계산해야 한다(FMT-3). 지금 파생 계산은 열린 CSV 문서만 받는다.
2. **산출물을 지킬 곳이 없다**(FMT-5, ADR 0014 결정 5).
   - 감지 규칙은 명세에만 있다(`docs\interfaces\hbs_script.md` 5절, "F3 구현").
   - 처음 생성 CSV로 바꿀 때 바뀌는 바이트를 보이고 확인받는 절차가 없다.
   - T081 리뷰 관찰 1: 다시 생성하면 원래 헤더 앞에 있던 주석·빈 줄·raw가 헤더 뒤로 간다. 물리 줄 수와 헤더 밖 줄의 상대 순서는 같다. 첫 생성의 차이로 사용자에게 보여야 한다.
3. **가져오기는 새 파일을 만든다.** 그런데 파일 계층에 새 파일을 만드는 표면이 없다(접점 2 문서 1절: "새 파일 만들기·다른 이름으로 저장은 없다").
4. **지금 표면**(main의 코드와 대조했다)
   - **문서 서비스**(접점 2 문서 10절)
     - `Project::open(path)`이 `open_file`로 읽어 Worker(그 안의 `hbs_doc::Editor`)를 만든다. `Workspace::open_path`·`open_entry`가 그것을 부른다.
     - `DocumentSnapshot { stamp, document: Arc<hbs_doc::Document>, saved_document, disk, dirty, can_undo, can_redo, saving }`. 뷰, 공유 선택, 파생 계산, T073 닫기 확인, T075 슬롯 미리보기가 이것을 읽는다.
     - `DocumentCommand`: `Edit { base, edits: Vec<hbs_doc::Edit> }`, `ApplyProposal`, `Undo`, `Redo`, `Save`, `DetectChange`, `Reload`
     - `OperationResult`: `Edited`, `Saving`, `Saved(Result<Saved, SaveError>)`, `Detected`, `Reloaded`, `Rejected`
     - `DerivedModel`은 `(stamp, Arc<hbs_doc::Document>, catalog)`로 계산하고 `last_applied()`에 `DerivedResult { stamp, catalog_generation, analysis }`를 둔다. 현재·낡음은 T061의 규칙 하나다.
   - **revision**
     - `RevisionStamp`는 비공개 필드 `document`, `editor`, `revision: hbs_doc::Revision`을 가진다.
     - 공개 표면: `new(document, editor, revision)`, `document_id`, `editor_id`, `revision() -> hbs_doc::Revision`, `freshness`
     - 뷰 둘이 `stamp.revision()`의 표시를 쓴다(다이어그램, 탐색).
   - **공유 선택**: `SelectionTarget::Row(RowId)`의 RowId는 계획에 쓰인 문서의 것이다. 슬롯 미리보기(T075)도 그 RowId와 `SlotKey`를 받는다.
   - **파일 계층**(접점 2 문서 1~5절)
     - `open_file`, `detect_change`, `save_file(&DiskSnapshot, &hbs_doc::Document)`. 저장은 같은 관찰 상태일 때만 임시·백업·`ReplaceFileW`로 바꾸고 실제 바이트를 다시 읽어 확인한다.
     - 목록은 `.csv`만 보인다.
     - 새 파일을 만드는 표면은 없다. 실행 기록 저장소(9.3절)는 `create_new`로 새 파일을 만들고 바이트를 확인한다.
   - **`hbs_script`**(접점 12)
     - `Document::parse`, `generate() -> Result<GeneratedCsv, GenerateError>`(진단이 있으면 CSV 없음), `GeneratedCsv { bytes, map, rows, .. }`, `generated_csv_path`, `SOURCE_EXTENSION`
     - `import_csv(&[u8]) -> Result<ImportedCsv, ImportError>`. `ImportedCsv { original, source, csv_to_source, raw }`
     - `Editor`(9절): 묶음, undo·redo, `hbs_script::Revision`(`r0`, `r1`, …), `LineId`, `EditOutcome.reparented`
   - **`hbs_doc`**: `Editor::apply_diff`(행 비교의 선택 적용, 접점 1 문서 8절)와 행 ID 정책(6.4절)이 있다.
   - `hbs_project`의 일반 의존에 `hbs_script`가 없다. gate는 모델 계층이 순수 계층(`hbs_script` 포함)에 의존하는 것을 허용한다.

정해진 것(다시 정하지 않는다)
- **원천은 형식 파일이고, hilbench가 읽는 것은 생성 CSV다**(ADR 0014 결정 2). 화면의 계획과 Studio 검사도 생성 CSV로 계산한다(FMT-3).
- **생성 CSV를 Studio에서 편집하지 않는다**(ADR 0014 "하지 않는 것").
- **생성은 명령 지식 없이 글자만 옮긴다**(FMT-2). 이 작업은 생성 규칙(명세 3절)을 바꾸지 않는다.
- **감지 규칙은 명세 5절이다**: CSV 안에 표시를 넣지 않는다. 직전 저장 원천으로 만든 예상 바이트와 디스크 CSV의 전체 바이트를 비교한다. 일치가 아니면 조용히 덮지 않는다.
- **숨은 자동 저장이 없다**(DOC-7). 저장은 명시적 `Save`뿐이다.

## 목표

1. 모델이 `.hbtc` 파일을 형식 문서로 연다. 형식의 편집·undo·redo·저장이 기존 문서 서비스의 순서와 통지로 된다.
2. 형식 문서의 계획과 검사는 생성 CSV로 계산된다. 생성 CSV의 행 ID는 형식 줄을 따라 안정되어, 공유 선택이 편집을 넘어 같은 줄을 따른다.
3. 저장이 형식 파일과 생성 CSV를 함께 다루고, 생성 CSV의 상태를 보이며, 손으로 고친 CSV를 덮지 않는다.
4. 명시적 생성과 가져오기가 바뀌는 바이트를 미리 보이고 확인받은 뒤에만 쓴다.

## 매니저 결정

1. **나눔**
   - 이 작업(F3-A): 형식 문서의 열기·편집·저장, 생성 CSV를 계획 문서로, 산출물 상태와 명시적 생성, 가져오기, 새 파일 만들기
   - F3-B: 형식 원천의 슬롯 명령(T075 표의 형식 열), 위치 옮기기(FMT-6), 실행 기록, Wait 경고(FMT-7)
   - F4(UI): 형식의 원문 뷰, 탐색 목록에 `.hbtc` 보이기, 가져오기·생성 확인 화면, 변경 검토
   - 이 작업 동안 실행 파일과 뷰는 그대로다. 목록이 `.csv`만 보이므로 사용자가 형식 문서를 열 길은 아직 없다. 모델의 시험이 확인한다.
2. **여는 길**
   - 경로의 확장자가 `.hbtc`(ASCII 대소문자 무시. `hbs_script::generated_csv_path`의 규칙)면 형식 문서로 연다. 다른 경로는 지금과 같다.
   - 형식 문서는 `.hbtc`의 바이트를 `hbs_script`로 해석한다. UTF-8이 아니면 지금 열기 실패와 같은 갈래의 원인이 보이는 오류다.
   - 연 때 생성 CSV 자리(`generated_csv_path`)의 디스크 상태도 관찰한다(결정 6).
3. **계획 문서와 행 ID**
   - 형식 문서의 `DocumentSnapshot.document`는 지금 원천을 생성한 CSV를 `hbs_doc`으로 읽은 문서다. 파생 계산, 공유 선택, 슬롯 미리보기가 그대로 그것을 쓴다.
   - **형식 줄 ID가 같은 구조 행·raw 줄은 생성 CSV에서도 같은 RowId다.**
     - 칸 편집, 다른 줄의 편집, 옮기기, undo·redo를 넘어서다.
     - 새로 넣은 줄은 새 RowId다. 지운 줄의 RowId는 다시 나오지 않는다.
     - 방법(예: 생성 CSV를 따르는 `hbs_doc::Editor`에 `apply_diff`, 또는 줄 ID에서 행 ID로의 대응)은 네가 정해 접점 문서에 적는다.
   - **형식에 진단이 있으면 CSV를 만들지 않는다**(명세 3절).
     - 그 revision의 계획 문서는 없다. "형식 오류 N개로 CSV를 만들 수 없음"이 원인과 함께 보인다.
     - 앞 결과는 T061 규칙대로 낡음으로만 보인다. 지금 결과처럼 보이지 않는다.
4. **stamp**
   - 형식 문서의 stamp는 형식 원천이 바뀌면 달라진다. 생성 CSV가 그대로인 편집(예: 같은 값의 인용만 다름)도 그렇다. 편집의 기준 검사와 슬롯 미리보기의 낡음이 이것으로 맞는다.
   - **공개 서명은 더하기만 한다.**
     - `RevisionStamp::new`와 `revision() -> hbs_doc::Revision`은 그대로다.
     - 권고: 형식 원천의 revision을 stamp 안에 따로 담고(동등성과 `freshness`에 들게) 그것을 읽는 공개 함수를 더한다. `revision()`은 계획 문서 쪽 값이다.
     - 다른 방법을 고르면 이유를 적는다. 기존 공개 서명을 바꿔야 하면 멈추고 보고한다.
5. **편집 명령**
   - 형식 문서에는 형식 편집 묶음(`hbs_script::Edit`)을 받는 명령을 더한다. 한 묶음이 한 이력 단계이고, 기준 stamp 검사와 게시 순서는 `Edit`와 같다(접점 2 문서 10.2).
   - `Undo`·`Redo`는 형식 편집기의 이력이다.
   - **형식 문서에서 거절하는 것.** 원인이 보이는 `Rejected`다. 원문 치환으로 바꿔 하지 않는다.
     - `hbs_doc` 편집(`Edit`)과 `ApplyProposal`: 생성 CSV는 편집하지 않는다.
     - 슬롯 미리보기 요청: 형식의 슬롯 명령은 F3-B다.
   - CSV 문서의 동작은 그대로다.
6. **생성 CSV의 상태**(명세 5절)
   - 형식 문서는 생성 CSV 자리의 상태를 늘 보인다. 기준은 **직전 저장 원천**으로 만든 예상 바이트다.
     | 상태 | 뜻 |
     |---|---|
     | 일치 | 디스크 CSV가 예상 바이트와 같다 |
     | 다름 | 디스크 CSV가 있고 예상과 다르다. 예상과 실제의 차이를 얻을 수 있다 |
     | 없음 | 그 자리에 파일이 없다 |
     | 확인 불가 | 예상을 만들 수 없다(기준 원천에 진단, 기준 파일을 읽을 수 없음), 또는 CSV를 읽을 수 없거나 파일이 아니다. 원인이 보인다 |
   - `DetectChange`와 열기·저장이 두 파일을 함께 관찰한다.
   - 상태를 읽는 표면과 그 뜻을 접점 문서에 적는다. 표시 글은 F4다.
7. **저장**(`Save`)
   - 순서:
     1. `.hbtc`의 디스크가 저장 기준과 같은지 본다(지금의 Conflict 규칙).
     2. 생성 CSV의 상태를 본다.
     3. `.hbtc`를 쓴다(지금의 저장 절차와 같은 보장).
     4. 지금 원천이 생성되고 CSV 상태가 **일치**일 때만 새 CSV 바이트를 쓴다(같은 저장 절차. 실제 바이트 확인 포함).
   - 결과는 두 파일을 따로 알린다. CSV를 쓰지 않았으면 그 이유(상태, 생성 불가)를 알린다. 쓰고 확인하지 않은 CSV를 썼다고 알리지 않는다.
   - `.hbtc` 저장이 실패하면 CSV를 건드리지 않는다. `.hbtc`는 저장됐고 CSV 쓰기가 실패하면, 그 사실과 원인을 알리고 CSV 상태를 다시 관찰한다.
   - `dirty`는 형식 원천이 저장본과 다른지다. T073의 닫기 확인이 이것과 `saving`을 쓴다.
   - 진단이 있는 원천을 저장하면 `.hbtc`만 쓰인다. 다음 저장의 기준 원천이 생성되지 않으므로 CSV 상태는 확인 불가가 되고, CSV는 결정 8의 명시적 생성으로만 쓰인다(명세 5절 그대로). 이 마찰을 다른 규칙으로 없애지 않는다.
8. **명시적 생성**
   - 생성 CSV를 쓰는 명령과 그 미리보기를 더한다. 상태가 일치가 아닐 때(다름, 없음, 확인 불가) 사용자가 고른다.
   - 미리보기는 지금 원천의 새 CSV 바이트와, 관찰한 디스크 CSV(있으면) 사이의 줄 단위 차이다. 그 stamp와 관찰한 디스크 스냅샷에 묶인다.
   - 반영은 그 미리보기로만 한다. 그사이 원천이나 디스크 CSV가 바뀌었으면 `Stale` 또는 `Conflict`로 거절한다.
   - 지금 원천에 진단이 있으면 미리보기를 만들지 않고 원인을 보인다.
   - 없는 CSV는 새 파일 만들기(결정 10)로, 있는 CSV는 관찰 스냅샷 기준의 저장으로 쓴다.
9. **가져오기**
   - 프로젝트 안의 CSV 경로 하나를 받는다. 대상은 같은 폴더·같은 stem의 `.hbtc`다(`routing.csv` → `routing.hbtc`).
   - 미리보기에 드는 것:
     - `import_csv`의 거절(UTF-8 아님, 헤더 없음, legacy `Timeout`, 다른 헤더, 경계)과 그 원인. 그러면 쓰지 않는다.
     - 형식 원천, raw 줄과 그 이유
     - **첫 생성의 차이**: 원래 CSV 바이트와 생성 바이트의 줄 단위 차이. 무엇이 바뀌는지 종류로도 알 수 있어야 한다: 파일 맨 앞 BOM 제거, 구조 행의 줄바꿈이 LF로, 인용 방식, 주석 `#` 앞 공백 제거, 헤더 앞의 주석·빈 줄·raw가 헤더 뒤로(T081 관찰 1)
     - 같은 이름의 `.hbtc`가 이미 있으면 그 사실(쓰지 않는다)
   - 미리보기는 관찰한 원래 CSV의 디스크 스냅샷에 묶인다. 반영할 때:
     1. `.hbtc`를 새 파일로 만든다(결정 10). 이미 있으면 거절이다.
     2. 원래 CSV를 생성 바이트로 바꾼다(관찰 스냅샷 기준의 저장. 그사이 바뀌었으면 Conflict).
   - 1이 성공하고 2가 실패하면 그 사실과 원인을 알린다. `.hbtc`는 남고 원래 CSV는 그대로다. 그 뒤 CSV 상태는 다름이며 결정 8로 고칠 수 있다. 되돌리려고 `.hbtc`를 지우지 않는다.
   - 가져온 뒤 그 `.hbtc`를 형식 문서로 열지는 네가 정한다. 원래 CSV를 연 CSV 문서가 있으면 그 문서의 바깥 변경 감지가 지금 규칙대로 드러낸다.
10. **새 파일 만들기**
    - 파일 계층에 새 파일 하나를 만드는 공개 함수를 더한다. 만들 수 있는 것: 가져오기의 `.hbtc`, 없는 생성 CSV
    - 보장(실행 기록 저장소의 새 파일과 같은 수준):
      - `create_new`로만 만들고, 이미 있으면 덮지 않고 오류다.
      - 쓰고 flush한 뒤 실제 바이트를 다시 읽어 확인한다.
      - 실패하면 자기가 만든 것만 정리한다.
      - 경로 규칙은 1절과 같다.
    - 접점 2 문서 1·4·5절에 더한다. "새 파일 만들기는 없다"는 문장을 사실에 맞게 고친다. 다른 이름으로 저장은 여전히 없다.
11. **비용**
    - 형식 편집마다 해석·생성·`hbs_doc` 읽기·행 ID 대응이 든다. 모두 백그라운드다(PF-3). 포그라운드는 게시와 상태 교체만 한다.
    - 1만 행 형식 문서에서 칸 편집 한 번부터 새 계획 게시까지의 시간, 1만 행 CSV의 가져오기 미리보기 시간을 시험 실행기에서 재어 보고서와 접점 문서에 적는다. 시험이 시간을 단정하지는 않는다.
12. **접점 문서**
    - `docs\interfaces\hbs_project.md`에 "저작 형식 문서" 절을 더한다. 적을 것:
      - 여는 길
      - 계획 문서와 행 ID 대응
      - stamp
      - 편집 명령과 거절
      - 생성 CSV의 상태와 저장 순서
      - 명시적 생성, 가져오기, 새 파일 만들기
      - 비용
      - 호출자가 가정하면 안 되는 것
    - `hbs_script.md` 5절의 "(F3 구현)"은 그 절을 가리키게 한 줄만 고친다.
13. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절, 4절 규칙 1·3·5, 6절의 보호 경로, 8절, 9절
- `docs\adr\0014-authoring-format.md` 전부
- `docs\spec\requirements.md` 1.12절(FMT-1~FMT-5와 수용 기준), DOC-7, AC-F.4
- `docs\interfaces\hbs_script.md` 1절, 3~6절, 9절
- `docs\interfaces\hbs_project.md` 1~8절(파일 계층), 9.3절(새 파일의 보장), 10절, 11절, 14절(T075 슬롯 명령)
- `docs\interfaces\hbs_doc.md` 6.4절(행 ID), 8절(`apply_diff`)
- `docs\architecture\quality-rules.md`: PF-3, ER-2·ER-4·ER-7, FB-1, TS-1·TS-5·TS-6·TS-8·TS-12
- 조율 폴더 `tasks\T081-script-import-edit\review-r2.md`(관찰 1), `tasks\T075-slot-edits\brief.md` 결정 2

## 제약

### 수정 가능 경로
- crates/hbs_project/**
- Cargo.lock
- docs/interfaces/hbs_project.md
- docs/interfaces/hbs_script.md

### 이번에 허용하는 보호 경로
- crates/hbs_project/Cargo.toml (일반 의존에 `hbs_script = { path = "../hbs_script" }` 한 줄)
- Cargo.lock (hbs_project → hbs_script 의존 연결. 새 외부 패키지는 없다)
- docs/interfaces/hbs_project.md ("저작 형식 문서" 절을 더하고 1·4·5절의 새 파일 만들기 문장을 고친다. 앞 작업이 쓴 다른 절은 그대로)
- docs/interfaces/hbs_script.md (5절의 "(F3 구현)" 한 줄만. 매니저 결정 12)

### 접점
- 쓰는 접점: 저작 형식(접점 12: 해석, 생성, 가져오기, 편집 모델), 문서(접점 1: 읽기, 행 ID, `apply_diff`), 실행 계획(접점 6, 그대로)
- 제안할 접점: 접점 2에 형식 문서, 생성 CSV의 상태와 명시적 생성, 가져오기, 새 파일 만들기(더하기)

### 승인된 의존성 변경
- `hbs_project`의 일반 의존에 `hbs_script`(워크스페이스 경로). 새 외부 패키지는 없다.

### 범위 밖
- 결정 1의 F3-B·F4 몫 전부
- 탐색 목록에 `.hbtc` 보이기(F4), 뷰와 실행 파일의 변경
- `hbs_script`, `hbs_doc`, `hbs_plan`의 코드 변경. 모자라면 멈추고 보고한다
- 다른 이름으로 저장, 형식 파일 지우기

### 그 밖의 제약
- **숨은 동작이 없다**(FB-1, DOC-7)
  - 일치가 아닌 CSV를 덮지 않는다. 실패를 성공으로 알리지 않는다. 다른 이름이나 다른 자리로 대신 쓰지 않는다.
  - 원천을 고쳐 진단을 없애지 않는다.
  - 저장 때 묻지 않고 가져오지 않는다.
- **포그라운드**(PF-3): 파일 IO, 해석, 생성, 차이 계산은 백그라운드다.
- **기존 동작**: CSV 문서의 열기·편집·저장·슬롯 미리보기와 기존 공개 서명이 그대로다. 기존 시험이 뜻을 바꾸지 않고 통과한다.
- **시험 파일**: 시험은 `target\` 아래 자기 폴더에 가짜 파일을 쓰고 연다. 성공하면 지우고, 다른 시험과 이름이 겹치지 않는다(TS-12). 읽기 전용·바깥 변경은 그 폴더의 파일로 만든다. 실제 사용자 폴더를 쓰지 않는다.
- **fixture**: 인계 문서 예시와 명백한 가짜 값만 쓴다. 바이트가 중요한 fixture는 바이트를 명시하고 그 성질을 단정한다(TS-8).
- **시험**: 기대 바이트는 명세와 문서에서 손으로 계산한다(TS-5). 시험 실행기의 순서 제어로 재현하고 sleep을 쓰지 않는다(TS-6).
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 표면의 모양과 내부 구조는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

경계

1. 변경은 수정 가능 경로뿐이다. `hbs_project`의 새 일반 의존은 `hbs_script` 하나이고, 새 외부 패키지가 없다. 기존 공개 서명이 그대로이고 기존 시험이 통과한다.

열기·편집·계획

2. `.hbtc`(대소문자 섞임 포함)가 형식 문서로 열리고, `.csv`는 지금처럼 열린다. UTF-8이 아닌 `.hbtc`는 원인이 보이는 열기 실패다.
3. 형식 편집 묶음이 한 이력 단계다. `Undo` 한 번에 돌아간다. 기준 stamp가 낡았으면 `Stale`로 거절되고 원문이 그대로다.
4. 계획 문서
   - 형식 문서의 계획과 검사가 생성 CSV의 것이다. 슬롯 창 300을 적은 형식(명세 2절의 예)에서 계획 문서의 그 슬롯 행 WindowTime이 모두 `300`이다.
   - 형식에 진단이 생기면 그 revision의 계획 문서가 없고 원인이 보이며, 앞 결과는 낡음이다. 진단을 고치면 새 결과가 지금 결과다.
5. 행 ID(결정 3): 칸 편집, 다른 줄 넣기·지우기, 옮기기, undo·redo 뒤에 같은 형식 줄의 RowId가 같다. 공유 선택이 그 행을 따른다. 넣은 줄은 새 RowId다.
6. stamp(결정 4): 생성 CSV가 바뀌지 않는 형식 편집 뒤에도 앞 stamp는 낡음이다.
7. 거절(결정 5): 형식 문서에서 `hbs_doc` 편집, `ApplyProposal`, 슬롯 미리보기 요청이 원인이 보이는 거절이다. 원문이 그대로다.

저장과 산출물

8. 상태(결정 6): 시험 폴더의 파일로 일치, 다름(손으로 한 줄 고친 CSV, 줄바꿈만 바꾼 CSV), 없음, 확인 불가(진단이 있는 저장 원천, 폴더인 CSV 자리)를 각각 만들고 상태와 원인을 단정한다.
9. 저장(결정 7)
   - 일치면 두 파일이 새 바이트가 되고, 디스크 CSV가 새 원천의 생성 바이트와 같다.
   - 다름·없음·확인 불가면 `.hbtc`만 쓰이고, CSV 바이트가 그대로이며, 그 이유가 결과에 있다.
   - `.hbtc`에 바깥 변경이 있으면 Conflict이고 두 파일이 그대로다.
   - `.hbtc`는 쓰였고 CSV 쓰기가 실패하면(읽기 전용 CSV) 그 사실과 원인이 결과에 있다.
   - 진단이 있는 원천의 저장은 `.hbtc`만 쓴다.
10. 명시적 생성(결정 8)
    - 다름의 CSV를 미리보기로 보인 차이대로 덮는다.
    - 그사이 디스크 CSV가 바뀌었으면 Conflict로 거절한다.
    - 없는 CSV는 새로 만든다.
    - 진단이 있으면 미리보기가 없다.
11. 가져오기(결정 9)
    - 문서 02 §1 L8~L11의 CSV를 가져오면 `.hbtc`가 새로 생기고, 원래 CSV가 생성 바이트로 바뀐다. 다시 읽은 셀 값과 행 순서가 원래와 같다.
    - 헤더 앞에 주석·빈 줄과 raw가 있는 CSV의 미리보기 차이에 그 줄들이 헤더 뒤로 가는 것이 보인다(T081 관찰 1). BOM, CRLF, 인용 차이, 주석 앞 공백도 종류로 보인다.
    - 같은 이름의 `.hbtc`가 있으면 거절이고 아무것도 쓰지 않는다.
    - 미리보기 뒤 원래 CSV가 바뀌었으면 반영이 Conflict다.
    - legacy `Timeout` CSV는 거절이다.
    - 원래 CSV 바꾸기가 실패하면 `.hbtc`가 남고 원래 CSV가 그대로이며, 그 사실이 결과에 있다.
12. 새 파일 만들기(결정 10): 없는 자리에 만들고 실제 바이트를 확인한다. 이미 있으면 덮지 않고 오류다. 실패하면 자기가 만든 것만 남지 않는다.
13. 닫기 확인: 고친 형식 문서가 T073의 미저장 확인에 든다(`dirty`, `saving`).

보고

14. 보고서에 적을 것: 행 ID 대응과 stamp의 방법과 이유, 저장 순서와 실패 갈래 표, 결정 11의 측정값과 조건, 접점 문서에 더한 절, F3-B가 쓸 표면(생성 대응표와 형식 줄 ID의 연결)
15. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 생성 CSV를 hilbench가 원래 CSV와 같은 뜻으로 읽는다고 쓰지 않는다(HC-146).
- 형식의 slot `window`가 관측 창이라고 쓰지 않는다. 계획은 생성 CSV의 계산이다(명세 7절).
- 두 파일의 저장이 함께 원자적이라고 쓰지 않는다.
- 가져오기가 바이트를 보존한다고 쓰지 않는다. 그대로인 것은 raw뿐이다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T082-script-model\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T082-script-model\brief.md`
- 창의 마지막 줄: `REPORT T082 r1 <커밋> gate=PASS|FAIL`
