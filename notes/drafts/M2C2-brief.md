# __TASK__ 슬롯 뷰 2차 2부(M2-C2): 행·슬롯·TC의 넣기·지우기·복제·이동과 번호 바꾸기 (`hbs_view_slot`)
- task: __TASK__-slot-structure | assignee: __DEV__ | worktree: D:\hbstudio-wt\__DEV__
- branch: task/__TASK__-slot-structure | base: main@__MAIN__ | Instruction-Rev: 13
- 리뷰: __REVIEWER__ | 리뷰 깊이: 전체

기준 main에는 M2-C(같은 폴더의 `M2C-brief.md`: 칸과 대표 시간의 편집, 미리보기와 반영의 화면, 닫기 확인 연결)가 있어야 한다. 그 안에 T075·T077·조립 2차가 있다.

## 문제

1. **구조를 바꾸는 편집을 화면에서 할 수 없다.** 모델에는 명령이 있다(접점 2 문서 14.1절). M2-C는 값 편집만 화면에 낸다.
   - 요구
     - SLOT-2: 행·슬롯·TC 추가/삭제/복제/이동. 행 순서 바꾸기와 번호 바꾸기는 다른 명령이다(SLOT-2 수용 기준, `ux.md` 5절)
     - SLOT-5: 편집 영향 안내
2. **T075 리뷰의 후속 후보.** legacy `Timeout` 헤더 파일에서는 슬롯·TC 복제가 `UnavailableColumn`으로 거절된다(T075 review-r2 관찰 1). 화면이 그 원인을 보여야 한다.
3. **지금 표면**(main의 코드와 대조했다)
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
   - 미리보기의 `inserted()`, `removed()`(행 ID와 줄바꿈 포함 원문), `moved()`(전후 물리 줄)
     - 삽입 행의 ID는 미리보기 안에서만 유효하다(14.3절).
     - 미리보기 안의 ID를 실제 행 ID로 쓰지 않는다.
   - 모델은 번호를 고르거나 충돌을 검사하지 않는다. 읽히지 않는 번호(`01`, 빈 값)도 그대로 쓴다(T075 결정 5).
   - M2-C가 준 것: 미리보기·반영의 화면, 입력 하나의 규칙, 문구 표, 닫기 확인 연결

정해진 것(다시 정하지 않는다)
- M2-C의 "정해진 것" 전부(화면은 원천을 모른다, 미리보기 없이 반영하지 않는다, 지어내거나 고치지 않는다, 이름으로 추론하지 않는다, 키 등록 의무)
- **지우기의 확인은 미리보기다.** 따로 대화를 두지 않는다. 지워지는 행은 미리보기의 `removed()`로 보이고, 반영해야 지워진다. 되돌리기 한 번에 돌아간다.

## 목표

1. 데이터 행에서 넣기(앞·슬롯의 끝)·지우기·복제·이동(슬롯 안의 다른 행 앞 또는 끝)을 한다.
2. 행·슬롯·TC의 번호를 바꾼다.
3. 슬롯·TC를 복제·지우고, 새 슬롯·새 TC를 만든다.
4. 모두 M2-C의 미리보기를 거쳐 한 이력 단계로 반영된다.

## 매니저 결정

1. **나눔.** 이 작업은 `hbs_view_slot`만 바꾼다. 실행 파일은 그대로다. `hbs_project`·`hbs_ui`·`hbs_plan`은 바꾸지 않는다. 모자라면 멈추고 보고한다.
2. **입력**
   - 번호와 새 행의 칸은 M2-C의 입력 규칙(한 번에 하나, Enter로 미리보기, Escape로 버림)을 따른다.
   - **번호의 입력은 빈 칸에서 시작한다.**
     - 다음 번호를 계산해 채우거나 제안하지 않는다(T075 결정 5).
     - 바꾸기(`Renumber`)는 지금 번호 글자를 처음 값으로 보여도 된다. 그 글자를 고치지 않는다.
   - **`Renumber`의 None과 빈 값**
     - TC·Sequence 칸마다 "그대로"와 "새 글자"를 고를 수 있게 한다. "그대로"는 None이다.
     - 빈 새 글자는 Some("")이다. 빈 칸을 None으로 바꾸지 않는다.
   - 새 행(`InsertRow`, `NewSlot`, `NewTestCase`)의 칸 가운데 Command는 M2-C의 콤보박스와 후보 규칙을 쓴다. 나머지는 입력한 글자다. 빈 명령도 그대로 보낸다(T075 결정 5).
3. **자리**
   - 행 넣기·옮기기의 자리는 슬롯 안의 행 앞 또는 그 슬롯의 끝이다(`SlotPosition`).
   - 새 슬롯·새 TC의 자리는 문서의 행 앞·뒤 또는 끝이다(`DocumentPosition`). 자리를 고르는 방법(커서의 행 기준 등)은 네가 정해 보고서에 적는다.
   - 화면이 슬롯이나 TC의 경계를 추측해 자리를 고치지 않는다.
4. **줄바꿈**
   - 처음에는 `newline: None`으로 미리보기를 요청한다.
   - `NewlineRequired`가 오면 그 사실과 함께 LF·CRLF를 고르게 하고, 고른 값으로 다시 요청한다. 파일에서 다수결로 고르지 않는다.
   - `InvalidSeparator`는 원인으로 보인다.
5. **미리보기의 화면**(M2-C 결정 7에 더한다)
   - Ready에 넣는 행(`inserted`), 지우는 행(`removed`), 옮기는 행(`moved`. 전후 줄 번호)을 보인다.
   - 슬롯·TC 단위의 명령은 떨어진 행(HC-149)까지 모두 목록에 보인다.
   - 미리보기 안의 새 행 ID로 화면의 선택·접힘·커서를 정하지 않는다. 반영 뒤의 새 결과에서 다시 읽는다.
   - **legacy `Timeout` 파일**
     - 슬롯·TC 복제의 `UnavailableColumn` 거절이 "legacy Timeout 헤더라 이 행을 칸으로 복제할 수 없음(문서 02 §1 L28)"처럼 원인으로 보인다.
     - 아무것도 쓰지 않는다.
   - 그 밖의 거절(`MissingSlot`, `MissingTestCase`, `RowOutsideSlot`, `UnresolvedRowBoundary` 등)도 M2-C의 문구 표에 더한다.
6. **키와 메뉴**
   - 행·슬롯·TC 명령을 키와 패널 안의 단추로 연다. 배치는 네가 제안해 보고서에 적는다. T077·M2-C의 키는 그대로 둔다.
   - 원문 뷰의 같은 뜻의 키(`ctrl-enter` 아래에 넣기, `ctrl-shift-enter` 위에 넣기, `ctrl-delete` 줄 지우기, `alt-up`·`alt-down` 줄 옮기기)를 그대로 쓸지 정해 적는다.
     - T077이 슬롯 이동에 `alt-up`·`alt-down`을 쓰므로 그것은 바꾸지 않는다.
     - 겹치면 다른 키를 고른다.
7. **담당과 리뷰.** 담당은 __DEV__(UI)다. 리뷰는 __REVIEWER__이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `M2C-brief.md`의 필독 전부
- `docs\spec\requirements.md` SLOT-2·SLOT-5와 그 수용 기준
- `docs\interfaces\hbs_project.md` 14.1절(구조 명령과 줄바꿈 선택), 14.3절(미리보기 ID의 한계)
- `docs\interfaces\hbs_doc.md` 6.2절(행 위치와 줄바꿈), 6.5절(경계 거절)
- 조율 폴더 `tasks\T075-slot-edits\review-r2.md`(관찰 1)

## 제약

### 수정 가능 경로
- crates/hbs_view_slot/**

### 이번에 허용하는 보호 경로
- 없음

### 접점
- 쓰는 접점: 모델 계층(접점 2: 슬롯 명령과 미리보기), 위젯 키트(접점 3), 명령 지식(접점 5: 검색)
- 제안할 접점: 없다

### 승인된 의존성 변경
- 없음

### 범위 밖
- 형식 원천의 구조 편집(F3-B·F4)
- 번호 충돌 검사, 번호 자동 매기기
- 명령 설명 패널(M2-D)

### 그 밖의 제약
- M2-C의 "그 밖의 제약" 전부(포그라운드와 render, 숨은 동작 없음, 창과 입력, 시험 파일, 기대값, 빌드: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`)
- 부품의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

모두 gate가 도는 창 없는 시험으로 확인한다.

1. 변경은 `crates/hbs_view_slot/**`뿐이다. T077·M2-C의 기존 시험이 뜻을 바꾸지 않고 통과한다.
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
   - T077·M2-C의 키와 겹치지 않는다.
   - 키로 모든 명령을 열고 확정·취소할 수 있다.
9. 비용: 1만 행 문서의 TC 복제 미리보기 목록이 가상 목록이고, 만드는 행의 수가 보이는 범위에 비례한다.
10. **사용자 확인 필요 점검표**(10분): M2-C의 준비 그대로. 행 넣기·지우기·복제·이동, 번호 바꾸기, 슬롯·TC 복제·지우기, 새 슬롯·새 TC, 줄바꿈 고르기, legacy Timeout 파일의 복제 거절, 키보드만으로 하는 조작
11. 보고서에 키·단추 배치, 자리 고르는 방법, 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- M2-C의 추측 금지 전부
- 번호 충돌이 없다고 쓰지 않는다. 모델과 화면은 번호 충돌을 검사하지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\__TASK__-slot-structure\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\__TASK__-slot-structure\brief.md`
- 창의 마지막 줄: `REPORT __TASK__ r1 <커밋> gate=PASS|FAIL`
