# __TASK__ 저작 형식 3차 2부(F3-B): 형식 원천의 슬롯 명령, 형식 줄로 위치 옮기기, 실행 기록의 형식 보관, Wait 경고 (`hbs_project`, 접점 2에 더하기)
- task: __TASK__-script-model-2 | assignee: __DEV__ | worktree: D:\hbstudio-wt\__DEV__
- branch: task/__TASK__-script-model-2 | base: main@__MAIN__ | Instruction-Rev: 13
- 리뷰: __REVIEWER__ | 리뷰 깊이: 전체

기준 main에는 F3-A(같은 폴더의 `F3-brief.md`)가 있어야 한다. 그 안에 T081(F2)과 T075(M2-B)가 있다. 로드맵 "저작 형식"의 F3를 둘로 나눈 뒤쪽이다.

## 문제

1. **형식 문서에서 슬롯 명령이 거절된다**(F3-A 결정 5). T075의 명령 표에는 형식 원천의 열이 뜻으로만 있다(접점 2 문서 14.1절).
   - 슬롯 창 쓰기 = slot 줄의 `window` 하나. 자기 `@` 값을 가진 행은 그대로
   - 행 = 형식의 줄 하나
   - 번호 = tc·slot 줄의 글자
2. **위치가 형식의 줄로 가지 않는다**(FMT-6).
   - 공유 선택과 위치로 이동은 계획 문서(형식 문서에서는 생성 CSV)의 RowId로 한다(접점 2 문서 10.5).
   - 그것을 형식의 어느 줄인지 알리는 표면이 없다.
3. **실행 기록이 형식을 모른다**(ADR 0014 "결과", FMT-6).
   - `RunSource { path, bytes, revision_label, revision, stamp }`는 실행한 파일 하나의 바이트만 담는다.
   - 형식 문서를 실행하면 hilbench는 생성 CSV를 읽는다. 그 결과를 형식의 줄로 옮기려면 그때의 형식 바이트가 필요하다.
4. **Wait의 함정을 알리지 않는다**(FMT-7, ADR 0014 결정 6).
   - waitTime 없는 Wait 행이 슬롯의 창 값을 물려받으면 그 값이 직접 대기값이 된다(문서 03 §3 L43~L44).
   - `hbs_plan`의 Studio 검사는 형식을 모른다. 그 행의 창이 slot에서 왔는지는 생성 대응표(`GeneratedRow`의 `WindowOrigin`)에만 있다.
5. **지금 표면**(main 8fb6657의 코드와 F3-A 지시서로 썼다. F3-A가 병합되면 그 표면과 다시 대조한다)
   - **슬롯 명령**(T075, 접점 2 문서 14절)
     - `SlotCommand`: `SetRow`, `Param`, `SetWindow`, `InsertRow`, `DeleteRow`, `DuplicateRow`, `MoveRow`, `Renumber`, `DuplicateSlot`, `DeleteSlot`, `DuplicateTestCase`, `DeleteTestCase`, `NewSlot`, `NewTestCase`
     - 미리보기의 내용: `cells()`(바뀐 셀의 전후 원문·해제 값), `inserted()`, `removed()`, `moved()`, `impacts()`(hbs_plan의 다섯 영향)
     - 줄바꿈 선택 규칙: 경계 바로 앞 → 바로 뒤 → 명령의 값
     - 거절: `Superseded`, `NotReady`, `AlreadySubmitted`, `Stale`, 편집 오류
   - **형식 편집**(`hbs_script::Editor`, 접점 12 문서 9절)
     - `SetField`(번호·Command·Params 전체·Description), `SetWindow`(slot `window`, 행 `@`. None은 제거)
     - `InsertLine`(Tc/Slot/Row/Comment/Blank/Raw), `DeleteLine`, `DuplicateLine`, `MoveLine`
     - `LinePosition::Before/After/End`
     - `EditOutcome.reparented`(건드리지 않았는데 부모 tc·slot이 바뀐 줄)
   - **생성 대응표**(`GeneratedCsv.rows`): 구조 행마다 CSV 줄, 원천 줄, 부모 tc·slot 줄, `WindowOrigin::{Row, Slot, Empty}`
   - **F3-A**가 주는 것: 생성 CSV의 RowId가 형식 줄 ID를 따른다는 대응, 형식 원천의 revision을 담은 stamp, 생성 CSV의 상태
   - **실행**(접점 2 문서 9절)
     - `RunModel::start(disk, document, stamp, ..)`는 그 문서의 바이트가 디스크와 같을 때만 시작한다.
     - 기록은 Studio JSON 판 1이다. 읽을 때 필수·추가 키를 검사한다.
   - **Studio 검사**(`hbs_plan`): `StudioCheck { source, kind, target, fact }`. `CheckKind`는 `ExplicitWaitTime`, `ActiveResource`, `ReferenceBeforeDefinition`이다. 계획의 Wait 행에는 직접 대기와 그 근거(`DirectWaitSource::{ExplicitParam, WindowTime}`)가 있다.

정해진 것(다시 정하지 않는다)
- **화면은 원천을 모른다**(T075 결정 2). 화면은 같은 `SlotCommand`와 미리보기를 쓴다. 형식으로 옮기는 코드는 모델 안의 한 곳이다.
- **형식에는 CSV 밖의 의미가 없다**(ADR 0014 결정 3). 영향은 생성 CSV로 `hbs_plan`이 계산한 그대로다.
- **번호와 줄바꿈을 지어내지 않는다**(T075 결정 5).
- **결과의 모호함은 그대로 드러낸다**(FMT-6, 명세 4절). tc/seq/name의 모호함을 줄 순서로 풀지 않는다. 결과 행을 지금의 다른 원천 줄에 대응시키지 않는다.
- **Wait 경고는 오류가 아니다**(ADR 0014 결정 6). 분류가 미검증(HC-154)이다.

## 목표

1. 형식 문서에서 T075의 모든 슬롯 명령이 미리보기와 반영을 가진다. 화면은 CSV 문서와 같은 표면으로 쓴다.
2. 계획 문서의 행과 슬롯이 형식의 어느 줄인지 알 수 있다. 실행 결과는 그 실행 때의 형식 줄로 간다.
3. 형식 문서의 실행 기록이 형식 바이트·생성 CSV 바이트를 함께 담는다.
4. 슬롯 창을 물려받은 waitTime 없는 Wait 행이 경고로 보인다.

## 매니저 결정

1. **나눔**
   - 이 작업은 모델 계층이다. 화면(미리보기의 형식 줄 표시, 위치로 가기, 경고 목록)은 F4다.
   - `hbs_script`, `hbs_doc`, `hbs_plan`은 바꾸지 않는다.
2. **슬롯 명령을 형식 편집으로**
   - 명령은 지금처럼 계획 문서의 RowId와 `SlotKey`를 가리킨다. 모델이 그것을 형식 줄 ID로 옮겨 `hbs_script` 편집 묶음 하나를 만든다. 한 이력 단계다.
   - 아래 표가 형식에서 관찰되는 결과다. 그 밖의 줄은 바이트가 그대로다.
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
   - **미리보기**
     - 지금의 내용은 생성 CSV 기준으로 그대로다: `cells()`, `inserted()`, `removed()`, `moved()`, `impacts()`
     - 형식 쪽을 더한다: 바뀌는 형식 줄(전후 원문), 넣고 지우는 형식 줄, `reparented`
     - 형식 편집이 거절되면(`hbs_script` 오류) 원인이 보이는 미리보기 실패다.
     - 지금 원천에 진단이 있어 생성할 수 없으면 계산하지 않고 그 원인을 보인다.
   - 반영의 낡음과 거절 규칙(`Stale`, `Superseded` 등)은 T075 그대로이고, stamp는 F3-A의 형식 원천 revision을 따른다.
3. **위치를 형식 줄로**
   - 지금 계획 문서의 RowId와 `SlotKey`에서 형식 줄 ID와 지금 줄 번호를 찾는 표면을 더한다. 거꾸로도 찾는다. 공유 선택과 위치로 이동(10.5)은 그대로 계획 문서에서 하고, 화면이 이 표면으로 형식 줄을 안다.
   - raw 줄의 행도 형식 줄로 간다. 그 행의 의미는 주장하지 않는다.
   - **다른 stamp의 위치**(실행 결과, 낡은 조회)
     - 그 stamp 때의 대응으로만 옮긴다.
     - 그 형식 줄 ID가 지금도 있으면 지금 줄 번호를, 없으면 "없어짐"을 준다.
     - 줄 번호나 순서로 가까운 줄을 고르지 않는다.
4. **실행 기록**
   - 형식 문서의 실행은 생성 CSV로 한다(I9).
     - 시작할 수 있는 것은 저장됐고 생성 CSV 상태가 일치일 때뿐이다. 아니면 원인이 보이는 시작 불가다.
     - `RunModel::start`에는 생성 CSV의 디스크 스냅샷과 그 문서를 넘긴다.
   - 기록은 실행한 CSV(경로와 바이트, 지금 그대로)와 함께, 형식 파일의 경로와 그때의 바이트를 담는다.
     - 대응표는 그 형식 바이트로 다시 생성해 만든다. 다시 만든 CSV가 기록한 CSV 바이트와 다르면 대응을 쓰지 않고 그 사실을 보인다.
   - 실행 상태 파일의 판을 어떻게 올릴지(새 판 또는 추가 키)는 네가 정한다. 그 읽기 검사도 같은 작업에서 고친다.
     - 지금 판의 파일은 지금처럼 읽힌다. 형식 정보가 없는 기록은 "형식 없음"이다.
     - 모르는 판은 지금처럼 거절이다.
5. **Wait 경고**
   - 형식 문서의 분석에 모델 쪽 경고 목록을 더한다. `hbs_plan`의 `StudioCheck`를 바꾸지 않는다.
   - **조건**: 다음을 모두 만족하는 행
     - 계획의 분류가 Wait다(공급된 분류, 미검증 포함).
     - 직접 대기의 근거가 WindowTime이다. 곧 waitTime이 없다.
     - 생성 대응표의 `WindowOrigin`이 Slot이다.
   - 경고에 드는 것: 그 행(계획 문서 RowId와 형식 줄), slot 줄, 물려받은 창 글자, 근거(문서 03 §3 L43~L44, HC-154)
   - **분류를 알 수 없는 행**
     - 명령 지식이 없거나, 분류가 제공되지 않았거나, 이름이 맞지 않는 행이다.
     - 경고가 "없음"이 아니라 "확인 못 함"과 그 수다. 이름으로 Wait를 정하지 않는다(문서 03 §3 L51).
   - 경고는 계획과 같은 stamp·지식 세대에 묶인다.
6. **비용**
   - 명령 번역과 미리보기는 T075처럼 백그라운드다. 형식 편집·생성·계획 두 번이 든다.
   - 1만 행 형식 문서에서 `SetWindow` 미리보기와 `Renumber`(행) 미리보기의 시간을 재어 보고서와 접점 문서에 적는다. 시험이 시간을 단정하지는 않는다.
7. **접점 문서**
   - `docs\interfaces\hbs_project.md` 14.1절의 형식 열을 "F3 구현 예정"에서 이 작업의 동작으로 고친다.
   - F3-A의 "저작 형식 문서" 절에 더한다: 위치 옮기기, 실행 기록의 형식 정보, Wait 경고, 비용, 호출자가 가정하면 안 되는 것
8. **담당과 리뷰.** 담당은 __DEV__(코어·연동)다. 리뷰는 __REVIEWER__이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절, 4절 규칙 1·3·5, 8절, 9절
- `docs\adr\0014-authoring-format.md` 전부
- `docs\spec\requirements.md` 1.12절(FMT-3·FMT-6·FMT-7), SLOT-2, AC-F.3
- `docs\03_슬롯_시간_증거_표시.md` §3
- `docs\interfaces\hbs_script.md` 3·4절, 7절, 9절
- `docs\interfaces\hbs_project.md` 9절(실행), 10.5절, 14절, F3-A가 더한 "저작 형식 문서" 절
- `docs\interfaces\hbs_doc.md` 6.2절(Params 쌍 편집)
- `docs\interfaces\hbs_plan.md` 6절(직접 Wait), 14절(Studio 검사)
- `docs\architecture\quality-rules.md`: PF-3, FB-1, TS-1·TS-5·TS-6·TS-12
- 조율 폴더 `tasks\T075-slot-edits\brief.md` 결정 1·2·5

## 제약

### 수정 가능 경로
- crates/hbs_project/**
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md (14.1절의 형식 열과 F3-A의 "저작 형식 문서" 절에 더하기. 앞 작업이 쓴 다른 절은 그대로)

### 접점
- 쓰는 접점: 저작 형식(접점 12), 문서(접점 1: Params 쌍 편집의 규칙), 실행 계획(접점 6)
- 제안할 접점: 접점 2에 형식 원천의 슬롯 명령, 형식 줄로 위치 옮기기, 실행 기록의 형식 정보, Wait 경고(더하기)

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다(F3-A가 `hbs_script` 의존을 더했다).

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
- **기존 동작**: CSV 문서의 슬롯 명령, 선택, 실행, 기존 실행 기록의 읽기가 그대로다. 기존 시험이 통과한다.
- **시험 파일**: `target\` 아래 자기 폴더(TS-12). 실제 hilbench·네트워크·장비·sleep을 쓰지 않는다(TS-6). 실행은 지금 실행 시험의 test-only 상대를 쓴다.
- **기대값**: 형식과 생성 CSV의 기대 바이트는 손으로 계산한다(TS-5).
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 표면의 모양과 내부 구조는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

경계

1. 변경은 수정 가능 경로뿐이다. 매니페스트·lock이 그대로다. 기존 공개 서명이 그대로이고 기존 시험이 통과한다.

슬롯 명령

2. 형식 문서에서 표의 명령마다 미리보기·반영·한 번 undo를 시험한다. 형식과 생성 CSV의 전체 기대 바이트를 단정한다.
   - 형식 fixture: 떨어진 같은 슬롯 블록, 자기 `@`를 가진 행, 주석·빈 줄, raw, CRLF와 끝 줄바꿈 없음
3. `SetWindow`: 그 슬롯의 모든 slot 줄의 `window`가 바뀌고 `@` 행은 그대로다. 미리보기 `cells()`에 바뀌는 행만 있다.
4. `Renumber`(행 하나): 생성 CSV에서 그 행의 TC·Sequence만 바뀐다. 다른 행의 셀과 순서가 그대로다. 미리보기에 `reparented`가 있으면 보인다.
5. `Param`: 같은 명령을 같은 내용의 CSV 문서에 했을 때와 생성 CSV의 Params 해제 값이 같다.
6. 거절: 원천 진단, 형식 편집 거절, 낡은 미리보기가 각각 원인이 보이는 값이고 원문이 그대로다.

위치·실행·경고

7. 위치: 계획 문서의 RowId·`SlotKey`에서 형식 줄로, 형식 줄에서 RowId로 간다. 낡은 stamp의 위치는 그때의 대응으로 가고, 그 줄을 지웠으면 "없어짐"이다.
8. 실행
   - 저장되지 않았거나 CSV 상태가 일치가 아니면 시작 불가다.
   - 시작한 기록에 실행한 CSV와 형식의 경로·바이트가 있다.
   - 앱을 다시 연 뒤에도 그 기록이 읽힌다.
   - 지금 판의 기존 기록 파일도 그대로 읽힌다.
   - 형식 바이트로 다시 만든 CSV가 기록과 다르면 대응을 쓰지 않는다.
9. Wait 경고: 가짜 명령 지식(분류 Wait)으로
   - 슬롯 창을 물려받은 waitTime 없는 Wait 행은 경고다.
   - 다음은 경고가 아니다: 자기 `@`를 가진 행, waitTime이 있는 행, 분류가 Wait가 아닌 행
   - 지식이 없으면 "확인 못 함"이다.
   - 경고가 계획과 같은 stamp에 묶인다.

보고

10. 보고서에 적을 것: 명령별 형식 편집 표, `Renumber`(행)의 줄 구성, 실행 상태 파일의 판 결정, 경고의 조건과 근거, 결정 6의 측정값과 조건
11. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 경고가 hilbench의 판정이라고 쓰지 않는다. 생성 CSV를 문서 03 §3으로 읽은 Studio의 경고이고, 분류는 미검증이다(HC-154).
- 결과 행과 형식 줄의 대응이 hilbench의 행 식별자로 확인됐다고 쓰지 않는다(HC-166, 제안 P4).
- 형식 원천의 미리보기 영향이 실제 실행의 변화라고 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\__TASK__-script-model-2\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\__TASK__-script-model-2\brief.md`
- 창의 마지막 줄: `REPORT __TASK__ r1 <커밋> gate=PASS|FAIL`
