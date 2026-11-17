# T045 실행 모델의 근거 목록 약속 (`hbs_plan`, 접점 6 문서 3절과 그 시험)
- task: T045-plan-basis-doc | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T045-plan-basis-doc | base: main@cda7561f4bb974e77cff509f90e4be97391754eb | Instruction-Rev: 10

`hbs_plan`의 결과는 사실마다 근거(`Basis`: `rules`, `assumptions`, `catalog_evidence`)를 가진다. 접점 6 설명 문서 3절이 그 뜻을 정한다. 이 작업은 그 약속을 빠짐없이 적고, 시험으로 고정한다.

## 문제

T044 리뷰(`D:\hbstudio-wt\coord\tasks\T044-plan-basis-test\review-r1.md`)의 F1과 관찰 1이다.

1. **규칙의 이름이 문서에 없다.**
   - `Rule`의 갈래는 34개다(`crates/hbs_plan/src/model.rs`).
   - `docs\interfaces\hbs_plan.md`에 이름이 나오는 것은 34개 가운데 11개다: `EmptyWindowTimeIsZero`, 관측 규칙 넷(`ActionMaximum`, `ExpectMaximum`, `ActionExpectZeroMinimum`, `ActionOnlyZero`), `SingleWaitCycle`, `JudgmentTiming`, 조건 대기의 넷.
   - 나머지 23개는 문서에 없다. 예: 슬롯 관측에 늘 실리는 `FileRowOrder`, `CatalogClassification`, `WindowTimeInput`과 직접 대기의 `ExplicitDirectWait`.
   - 그래서 T044의 시험은 기대 규칙을 공개 열거형에서 골랐다. 문서만 읽어서는 어느 사실에 어느 규칙이 실리는지 셀 수 없다.
2. **문서 명시 행을 어디에 싣는지가 자리마다 다르다.**
   - 3절은 `assumptions`가 "문서 읽기와 Studio 계산에 사용한 HC ID. HC-020처럼 문서 명시 해석도 포함한다"라고만 한다.
   - 지금 코드에서 상태가 "문서 명시"인 행이 `assumptions`에 실리는 자리
     - 빈 WindowTime의 HC-020(`row.rs`)
     - 연결의 순서에 쓰는 HC-041(`relations.rs`)
     - 편집 영향의 HC-047·HC-061(`impact.rs`)
   - 같은 행이 다른 사실에서는 `Rule::reference()`의 문자열에만 있다. 예: 슬롯 관측의 `FileRowOrder`는 참조에 HC-041을 두지만, 관측의 `assumptions`에는 HC-041이 없다.
   - 그래서 T044의 기대 `assumptions`는 문서가 아니라 이 관례를 따랐다.
3. **순서의 약속을 시험할 수 없다.** 3절은 "각 목록은 처음 쓰인 순서"라고 한다. 그런데 계산이 어떤 차례로 근거를 쓰는지는 문서에 없다. 그래서 T044는 구성과 중복만 고정했다(T044 리뷰 관찰 1).

근거는 화면이 "이 값이 무엇에 기대는가"와 "연동 미검증"을 보이는 재료다(`AGENTS.md` 2절 1·2, 가정 대장 17절). 약속이 문서에 없으면 화면과 시험이 각자 구현을 읽어 정하게 된다.

## 목표

1. 접점 6 문서 3절이 근거 목록의 약속을 빠짐없이 적는다. 세 목록에 각각 무엇이 들고, 무엇이 들지 않으며, 순서와 중복을 어떻게 다루는지가 그 약속이다(매니저 결정 1·2·3).
2. 그 약속이 깨지면 실패하는 시험이 있다. 쓰지 않은 항목이 더해지거나, 쓴 항목이 빠지면 실패한다.
3. T044의 시험이 그 약속과 같은 뜻이다.

## 매니저 결정

1. **`assumptions`의 약속은 "가정" 상태의 행에만 둔다.** 가정 대장(`docs\contracts\assumed-contract.md`)에서 상태가 "가정"인 행을 말한다. 한 사실의 `assumptions`에는 그 사실이 기댄 "가정" 행이 빠짐없이, 쓰지 않은 것 없이 든다. 상태가 "문서 명시"인 행은 `Rule::reference()`로 드러난다. 그 행이 `assumptions`에 함께 있는지 없는지는 약속하지 않는다.
   - 이유: 화면이 근거로 보여야 할 것은 "이 값이 기댄 가정"이다(`AGENTS.md` 2절 1·2). 문서 명시 행은 문서의 문장이라 규칙의 참조로 충분하다.
2. **목록의 순서는 약속에서 뺀다.** 3절의 "처음 쓰인 순서"를 약속으로 두지 않는다. 중복이 없다는 것만 약속한다. 화면은 자기 기준으로 정렬한다.
   - 이유: 순서를 약속으로 두면 계산의 내부 순서가 접점이 되어, 계산을 고칠 때마다 접점 변경이 된다. 지금 순서에 기대는 호출자가 없다.
3. **3절에 `Rule`의 갈래 전부의 표를 둔다.** 갈래마다 이름, 뜻(문서의 어느 단계인가), `reference()`가 주는 문서 절과 HC, 어느 사실에 실리는가를 적는다.
   - 이유: 공개 열거형의 갈래는 접점의 일부다. 문서가 이름과 뜻을 주지 않으면 시험의 기대와 화면의 표시를 열거형을 읽어 정하게 된다(T044 리뷰 F1).
4. **범위.** 접점 6 문서 3절과 `hbs_plan`의 시험이다. 제품 코드는 바꾸지 않는다.
5. **확정된 접점의 변경이다.** 3절의 "처음 쓰인 순서"를 약속에서 빼는 것(결정 2)은 확정된 약속을 바꾸는 일이다. 바뀐 문장의 전과 후를 보고서 "접점" 절에 적는다.
6. **담당과 리뷰.** 담당은 dev-b다. 리뷰는 reviewer-hbstudio-2가 한다.

## 필독

- `AGENTS.md` (Instruction-Rev 10. 2절, 8절, 9절)
- `D:\hbstudio-wt\coord\tasks\T044-plan-basis-test\review-r1.md`(F1, 관찰 1, 기대 근거를 문서에서 센 표)
- `docs\interfaces\hbs_plan.md` 3절 전부, 그리고 근거를 말하는 5·6·6.1·8·10·11·13·14절
- `crates\hbs_plan\src\model.rs`의 `Rule`과 `Rule::reference()`, `Basis`
- `docs\contracts\assumed-contract.md` 1절(상태의 뜻), 17절(화면의 "연동 미검증")
- `docs\architecture\quality-rules.md` TS-1, TS-5

## 제약

### 수정 가능 경로
- docs/interfaces/hbs_plan.md
- crates/hbs_plan/tests/**

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_plan.md (3절의 근거 목록 약속과, 그것에 맞춰 고칠 다른 절의 근거 문장)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 실행 계획(접점 6) 3절의 근거 목록 약속을 바꾼다(매니저 결정 5)

### 승인된 의존성 변경
- 없음. 매니페스트와 `Cargo.lock`은 바뀌지 않는다.

### 범위 밖
- 제품 코드(`crates/hbs_plan/src/**`). 새 약속과 맞지 않는 제품 동작을 찾으면 고치지 말고 보고한다.
- 화면이 근거를 그리는 방법
- 가정 대장의 행 상태를 바꾸는 일
- 다른 모듈의 근거

### 그 밖의 제약
- **약속은 문서에 쓰고, 시험은 그 문서에서 기대를 정한다**(TS-5). 지금 구현의 출력을 옮겨 적지 않는다. 문서로 정할 수 없는 것이 남으면 그 항목과 이유를 보고서에 적는다.
- **기존 시험의 단정을 약하게 하지 않는다.** 새 약속 때문에 기존 기대가 바뀌는 자리(예: T044의 기대가 문서 명시 행을 다루는 방식)는 무엇을 왜 바꿨는지 보고서에 적는다.
- 규칙의 표(매니저 결정 3)와 열거형이 어긋나면 알 수 있어야 한다. 그 방법은 네가 정한다.
- 시험 입력은 작게 둔다. 값은 손으로 쓴 가짜 값이다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다. gate와 시험은 PowerShell에서 직접 돌린다.

## 수용 기준

1. 접점 6 문서 3절에 다음이 있다.
   - 세 목록(`rules`, `assumptions`, `catalog_evidence`) 각각에 무엇이 드는지와 들지 않는지(매니저 결정 1)
   - 순서와 중복의 약속(매니저 결정 2)
   - `Rule`의 갈래 전부의 이름과 뜻, 그리고 어느 사실에 실리는지(매니저 결정 3)
2. 1의 약속이 깨지면 실패하는 시험이 있다. 적어도 다음 사실에서다.
   - 슬롯 관측(T044의 세 경우를 포함)
   - 직접 대기
   - 실행 순서
   - 증거 표현과 Studio 검사 사실 각각 하나 이상
3. 그 시험은 다음 변경에서 각각 실패한다. 보고서에 각 변경과 실패한 시험을 적는다. 임시 변경은 자기 worktree 안에서만 하고, 커밋하지 않고, 원래 바이트로 되돌린다.
   - 쓰지 않은 "가정" 행 하나를 근거에 더한다(예: T035 리뷰의 W13, T044 리뷰의 V1)
   - 쓴 "가정" 행 하나를 근거에서 뺀다(예: 단일 Wait cycle의 HC-153)
   - 규칙 하나를 다른 갈래로 바꾼다
4. 규칙의 표와 열거형이 어긋나면(갈래를 더하거나 빼거나 참조 문자열이 다르면) 알 수 있다.
5. T044의 시험이 새 약속과 같은 뜻이다. 바꾼 기대가 있으면 전과 후와 이유를 보고서에 적는다.
6. 제품 소스, 매니페스트, lock의 diff가 없다. gate가 통과한다.

## 추측 금지

- hilbench에 관한 새 내용은 없다. 가정 대장의 행 상태를 이 작업에서 바꾸거나 새로 해석하지 않는다.
- 규칙이 문서의 어느 단계에 해당하는지는 `Rule::reference()`의 문서 절과 접점 문서의 문장으로 정한다. 이름의 뜻을 짐작해 붙이지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T045-plan-basis-doc\report-r1.md (형식: docs\process\workflow.md 5.2. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T045-plan-basis-doc\brief.md`
- 보고서의 "접점" 절에 3절의 바뀐 문장의 전과 후를 적는다.
- 창의 마지막 줄: `REPORT T045 r1 <커밋> gate=PASS|FAIL`
