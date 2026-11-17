# T083 생성 CSV 문서의 행 ID를 원천 줄에 묶기 (`hbs_doc`, 접점 1에 더하기)
- task: T083-generated-row-ids | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T083-generated-row-ids | base: main@8fb66577a2be3044b82d2908387734cd1f6b069c | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

## 문제

T082(F3-A)가 막혔다. `D:\hbstudio-wt\coord\tasks\T082-script-model\report-r1.md`의 B1을 먼저 읽는다.
- 저작 형식 문서에서는 화면의 계획이 생성 CSV로 계산된다. 공유 선택과 슬롯 미리보기는 그 계획 문서(`hbs_doc::Document`)의 행 ID를 쓴다.
- 원천이 바뀌면 생성 CSV를 다시 만든다. 그런데 새 바이트를 따로 해석하면 행 ID가 새로 발급되어, 같은 원천 줄에서 온 행도 정체성을 잃는다. 선택이 원래 형식 줄을 따라가지 못한다.
- 생성기의 대응표는 생성 CSV의 줄마다 원천 줄을 알려 준다. 부족한 것은 그 정체성을 실제 Document의 행 ID에 반영하는 공개 경로다.
- 행 ID의 값은 crate 밖에서 만들 수 없다(`crates/hbs_doc/src/model.rs`). 그리고 기존 CSV 편집의 미확정 경계 거절을 약하게 하면 안 된다.

## 목표

접점 1에 "생성된 문서" 경로를 더한다. 같은 원천 줄에서 온 데이터 행은 다시 생성해도 같은 행 ID를 지닌다. 새 원천 줄에서 온 행은 새 ID를 받는다. 대응은 호출자(모델 계층)가 준다. 방법은 네가 정한다.

## 필독

- T082 보고서의 B1
- `docs\interfaces\hbs_doc.md`(접점 1. 행 ID의 수명, 편집, 비교), `docs\interfaces\hbs_script.md`(대응표)
- `AGENTS.md` 4절 규칙 5(원문 단일 원천, 편집 국소성), 9절

## 제약

### 수정 가능 경로
- crates/hbs_doc/**
- docs/interfaces/hbs_doc.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_doc.md

### 승인된 의존성 변경
- 없음. `hbs_doc`은 `hbs_script`를 모른다. 대응은 `hbs_doc`의 낱말(줄 번호, 불투명한 열쇠 등)로 받는다.

### 그 밖의 제약
- 더하기만 한다. 기존 Document·Editor의 뜻, 공개 서명, 미확정 경계의 거절은 그대로다.
- 행 ID는 계속 불투명하다. 글자에서 만들거나 밖에서 값을 고르는 길을 열지 않는다.
- 생성된 문서도 바이트 무손실이다(해석한 바이트 = 입력 바이트).
- 한 문서 안에서 행 ID가 겹치지 않는다. 사라진 원천 줄의 ID를 다른 줄에 다시 쓰지 않는다.
- 다른 모듈은 바꾸지 않는다. T082의 사용은 다음 회차다.
- gate는 `tools\gate.ps1`을 그대로 돌린다(`-j 2`). gate 밖에서 직접 돌리는 cargo도 `-j 2`다.

## 수용 기준

1. 같은 원천 대응으로 다시 만든 문서에서 변하지 않은 줄, 내용이 바뀐 줄, 자리가 옮겨진 줄의 행 ID가 그대로다. 새 원천 줄은 새 ID다. 사라진 줄의 ID는 다시 나오지 않는다. 각각 시험이 있다.
2. 대응이 없는 줄(원문 줄, 주석, 빈 줄 등)과 대응이 맞지 않는 입력에서의 동작이 정해져 있고 시험이 있다. panic하지 않는다.
3. 속성 시험: 임의의 생성 바이트와 대응에서 해석이 바이트 무손실이고, 행 ID가 한 문서 안에서 겹치지 않는다.
4. 기존 해석·편집 시험이 기대를 바꾸지 않고 통과한다.
5. 접점 1 설명 문서에 새 경로의 약속과 보장하지 않는 것이 있다.
6. gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T083-generated-row-ids\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T083-generated-row-ids\brief.md`
- 창의 마지막 줄: `REPORT T083 r1 <커밋> gate=PASS|FAIL`