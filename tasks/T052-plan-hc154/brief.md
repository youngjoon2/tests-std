# T052 실행 모델의 근거에 HC-154를 싣는다 (`hbs_plan`, 접점 6의 알려진 어긋남 고치기)
- task: T052-plan-hc154 | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T052-plan-hc154 | base: main@24a91c933a45c0d0bda9f70a9f7bd192c13d132e | Instruction-Rev: 10

T045(근거 목록의 약속)의 리뷰가 찾은 제품 동작의 어긋남을 고친다. T045가 병합된 뒤의 작업이다.

## 문제

- 접점 6 설명 문서(`docs\interfaces\hbs_plan.md`) 3절의 약속: 한 사실의 `assumptions`에는 그 사실이 기댄 "가정" 상태의 행이 빠짐없이 든다. `CatalogClassification`을 적용한 사실은 HC-154(명령마다 Action / Expect / Wait 계열 구분을 기계적으로 읽을 수 있다는 가정)에 기댄다.
- 지금 제품은 `CatalogClassification`을 싣지만 HC-154를 `assumptions`에 싣지 않는다. 같은 모양의 HC-190과 HC-213은 싣는다(T045 r1 리뷰 F1, `D:\hbstudio-wt\coord\tasks\T045-plan-basis-doc\review-r1.md`).
- 그래서 근거를 그리는 화면이 분류에 기댄 값들(직접 대기, 슬롯의 Action 순서와 관측, 관계, 증거 표현, Studio 검사 등)에 HC-154를 보이지 못한다. HC-154는 가정 대장의 위험 칸이 "모든 행의 분류가 미확정이 되어 슬롯 대표 시간·다이어그램·계획 재생이 미확정"이라고 적는 행이다.
- T045는 이것을 문서 3.3절에 "알려진 어긋남 — T052"로 적었고, 시험의 한 자리(`crates/hbs_plan/tests/support/basis.rs`의 T052 허용)에서만 임시로 허용했다.

## 목표

1. `CatalogClassification`을 적용하거나 그 분류 근거를 전달받는 모든 사실의 `assumptions`에 HC-154가 든다. 분류가 미확정이어도 같다(3절).
2. 문서 3.3절의 알려진 어긋남과 시험의 임시 허용이 없어진다. 시험은 완전한 약속을 그대로 검사한다.
3. 그 밖의 근거(규칙, 다른 가정 행, 공급 근거)는 바뀌지 않는다.

## 매니저 결정

1. **약속은 3절 그대로다.** 이 작업은 약속을 바꾸지 않고 제품을 약속에 맞춘다. 3.3절은 지우고, 3절과 3.2절에서 3.3절을 가리키는 문장이 있으면 함께 고친다.
2. **HC-154가 들어갈 자리는 3절과 3.2절이 정한 사실 전부다.** 어느 사실이 분류 근거를 전달받는지는 문서가 정한다. 문서와 다른 자리를 찾으면 고치지 말고 보고한다.
3. **담당과 리뷰.** 담당은 dev-b다(T045를 했다). 리뷰는 reviewer-hbstudio-2다(T045를 리뷰했다).

## 필독

- `AGENTS.md` (Instruction-Rev 10. 2절, 8절, 9절)
- `docs\interfaces\hbs_plan.md` 3절 전부(3.1, 3.2, 3.3)와 그것이 가리키는 절
- `D:\hbstudio-wt\coord\tasks\T045-plan-basis-doc\`의 `review-r1.md`(F1), `fix-r2.md`, `report-r2.md`
- `docs\contracts\assumed-contract.md`의 HC-154 행
- `docs\architecture\quality-rules.md` TS-1, TS-5

## 제약

### 수정 가능 경로
- crates/hbs_plan/**
- docs/interfaces/hbs_plan.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_plan.md (3.3절을 지우고 그것을 가리키는 문장을 고친다)

### 접점
- 쓰는 접점: 명령 지식(접점 5) | 제안할 접점: 실행 계획(접점 6)의 동작을 3절의 약속에 맞춘다. 공개 표면의 모양은 바꾸지 않는다.

### 승인된 의존성 변경
- 없음. 매니페스트와 `Cargo.lock`은 바뀌지 않는다.

### 범위 밖
- 3절의 약속 자체를 바꾸는 일
- 다른 모듈. `hbs_plan`의 근거를 그대로 옮기는 모듈(예: `hbs_debug`)의 시험이 이 변경으로 실패하면 고치지 말고 멈추고 보고한다. 그 시험의 이름과 실패 출력을 적는다.
- 가정 대장의 행 상태를 바꾸는 일

### 그 밖의 제약
- **기대는 문서에서 정한다**(TS-5). 지금 구현의 출력을 옮겨 적지 않는다.
- **기존 시험의 단정을 약하게 하지 않는다.** 기대를 바꾼 시험은 HC-154를 더한 것뿐이어야 한다. 그 밖의 기대를 바꿔야 하면 멈추고 보고한다.
- 시험 입력은 작게 둔다. 값은 손으로 쓴 가짜 값이다.
- gate와 시험은 PowerShell 도구에서 직접 돌린다. cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 수용 기준

1. 3절·3.2절이 분류 근거를 쓴다고 한 사실마다, 분류 규칙이 적용된 경우 `assumptions`에 HC-154가 한 번 든다. 분류가 미확정인 경우도 시험한다.
2. 분류 근거를 쓰지 않는 사실(실행 순서, WindowTime, 증거 종류 `kind` 자체 등)에는 HC-154가 없다.
3. 문서 3.3절과 시험의 T052 허용이 없다. T045의 시험이 완전한 약속을 그대로 검사한다.
4. 다음 임시 변경에서 시험이 실패한다. 보고서에 각 변경과 실패한 시험을 적는다. 임시 변경은 커밋하지 않고 원래 바이트로 되돌린다.
   - 분류 사실 하나에서 HC-154를 뺀다
   - 분류 근거를 쓰지 않는 사실 하나에 HC-154를 더한다
5. 기대를 바꾼 기존 시험의 목록과, 각각 HC-154를 더한 것 말고 바뀐 것이 없다는 확인이 보고서에 있다.
6. 제품 소스는 `crates/hbs_plan/src` 안만 바뀐다. 매니페스트와 lock이 바뀌지 않는다. gate가 통과한다.

## 추측 금지

- hilbench에 관한 새 내용은 없다. HC-154의 상태를 바꾸거나 새로 해석하지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T052-plan-hc154\report-r1.md (형식: docs\process\workflow.md 5.2. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T052-plan-hc154\brief.md`
- 보고서의 "접점" 절에 바뀐 문서 문장의 전과 후를 원문으로 적는다.
- 창의 마지막 줄: `REPORT T052 r1 <커밋> gate=PASS|FAIL`
