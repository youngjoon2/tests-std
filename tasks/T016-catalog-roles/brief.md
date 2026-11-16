# T016 명령 지식 접점에 역할과 증거 종류의 통로 더하기
- task: T016-catalog-roles | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T016-catalog-roles | base: main@bc81e2dfe2aef6ed2cb925d85100a6cfed5602b8 | Instruction-Rev: 8

확정된 접점 5(명령 지식)에 항목을 더하는 별도 작업이다(`AGENTS.md` 8절). 작은 작업이다. 코어·연동 트랙의 모듈(`hbs_catalog`)이지만 dev-b가 맡는다. 매니저 결정이다: UI 제품 모듈이 결정 대기에 막혀 있는 동안의 배치이고, 이 작업 동안 `hbs_catalog`의 담당은 dev-b 하나다. 실행 모델 2차(T015)가 이 작업 뒤에 온다.

## 문제

- 실행 모델은 행마다 다음을 알아야 한다(문서 03 §2·§4·§5, 문서 02 §3. 요구사항 SLOT-5, DIAG-3, DIAG-4).
  - 그 명령이 지속 자원을 시작하는지 끝내는지
  - context를 정하는지 참조하는지
  - Expect라면 어떤 종류의 증거를 요구하는지(수신 구간, 상태 확보, 저장 결과 검사)
- 지금 명령 지식 접점은 lifecycle의 `role`, `family`, `context_param`을 뜻 없는 문자열로만 준다(`docs\interfaces\hbs_catalog.md` 2절). 증거 종류를 주는 항목은 없다.
- 실행 모델이 그 문자열의 뜻을 스스로 정하면 hilbench의 어휘를 추측해 코드에 넣게 된다. hilbench의 필드와 값의 이름은 `hbs_hilbench`의 한 모듈에만 둔다(`AGENTS.md` 4절 규칙 3). `role`의 값 집합과 뜻은 문서에 없다(HC-159, Q-27).
- 분류(Action / Expect / Wait)는 이미 이렇게 한다: 뜻은 공급자가 정해서 넘기고, 이 모듈과 실행 모델은 받은 뜻만 쓴다(T013 지시서의 매니저 결정 1). 역할과 증거 종류도 같은 방식이어야 한다.

## 목표

공급자(`hbs_hilbench`가 될 모듈)가 명령마다 지속 자원·context에서의 역할과 증거 종류를, 뜻이 정해진 값으로, "알려짐 / 제공 안 됨 / 미검증"과 근거와 함께 넘길 수 있다. 호출자는 그것을 그대로 읽는다. 원래 문자열(`role`, `family`, `context_param`)은 지금처럼 보존된다.

## 필독

- `AGENTS.md` (Instruction-Rev 8)
- `docs\interfaces\hbs_catalog.md` 전체, `docs\interfaces\hbs_plan.md` 6절(공급자 쪽 한계)
- `docs\03_슬롯_시간_증거_표시.md` §2, §4, §5. `docs\02_CSV_Params_Batch_핵심.md` §3. `docs\01_*.md` §5
- `docs\contracts\assumed-contract.md` 17절, HC-060~HC-072, HC-154, HC-159
- `docs\contracts\questions-for-hilbench.md` Q-03, Q-04, Q-27
- `docs\architecture\interfaces.md` 4.5, 4.6

## 제약

### 수정 가능 경로
- crates/hbs_catalog/**
- docs/interfaces/hbs_catalog.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_catalog.md (접점 설명 문서를 고친다)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 5 명령 지식에 항목 더하기. 확정된 접점을 바꾸는 별도 작업이고, 기존 항목의 뜻과 동작은 바꾸지 않는다

### 승인된 의존성 변경
- 없음. 일반 의존 0개를 유지한다. `Cargo.toml`과 `Cargo.lock`은 바꾸지 않는다

### 범위 밖
- 실행 모델의 계산(`hbs_plan`). 이 작업에서 `crates/hbs_plan`을 고치지 않는다.
- hilbench 응답의 해석과 값 채우기(`hbs_hilbench`). 이 작업은 받는 통로만 만든다.
- 조회, 검색, 분류, KB, 근거 ID의 동작(T008과 T011에서 확정한 그대로).
- `docs\contracts\assumed-contract.md`, `docs\architecture\interfaces.md`. 매니저가 고친다.

### 그 밖의 제약
- 이 모듈은 받은 문자열(`role`, `family`, `context_param`, effect, 명령 이름, alias, KB 본문)에서 역할이나 증거 종류를 끌어내지 않는다. 채우는 것은 공급자뿐이다.
- 역할과 증거 종류의 갈래는 문서 01~05에 적힌 것에서만 가져온다. 갈래마다 근거 문서의 절과 줄을 설명 문서에 적는다. 문서에 없는 갈래를 만들지 않는다.
- 공급자가 뜻을 정하지 못한 값을 버리지 않는다. 원문과 함께 "그 밖"으로 넘길 수 있어야 한다(분류의 `Other`와 같다).
- 한 명령이 역할을 여럿 가질 수 있는지는 문서로 판단하고, 판단과 근거를 설명 문서에 적는다. 문서로 정할 수 없으면 여럿을 막지 않는다.
- 지금 main의 `hbs_plan`(T013)이 소스를 고치지 않고 빌드되고 그 시험이 통과해야 한다. 그럴 수 없으면 멈추고 보고한다.
- 명령 이름을 내장하지 않는다. fixture는 제품에 들어가지 않는다(T008의 매니저 결정 그대로).
- 미검증 값은 근거 ID를 하나 이상 갖는다는 지금의 보장을 새 항목에도 적용한다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. 이 PC는 메모리 여유가 적다(`AGENTS.md` 5절).
- 접점의 모양(타입, 함수, 표현)은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 공급자가 명령마다 지속 자원·context에서의 역할을 넘길 수 있다.
   - 적어도 문서가 말하는 갈래가 구분된다: 지속 자원의 시작과 끝, context를 정함과 참조함.
   - 값마다 "알려짐 / 제공 안 됨 / 미검증"이 구분된다. 미검증에는 근거 ID가 하나 이상 있고 조회 결과에서 그대로 읽힌다(기존 항목과 같은 규칙).
   - 정확 조회와 검색의 결과에서 넣은 그대로 읽힌다.
2. 공급자가 명령마다 증거 종류를 같은 방식으로 넘길 수 있다. 갈래는 문서 03 §4가 말하는 것이다.
3. 공급자가 뜻을 정하지 못한 역할이나 증거 종류는 원문과 함께 "그 밖"으로 전달되고, 호출자가 알려진 갈래와 구분할 수 있다. 원문은 바뀌지 않는다(한글, BMP 밖 문자 포함).
4. 이 모듈은 문자열의 글자에서 역할이나 증거 종류를 만들지 않는다. 시험: `role`, `family`, effect, 이름이 시작이나 끝처럼 보이는 낱말이어도, 공급자가 역할을 주지 않으면 "제공 안 됨"이다. 증거 종류도 같다.
5. 기존 항목(이름, alias, 허용 키, lifecycle의 세 문자열, effect, 분류, KB, 버전, 근거 ID)의 조회 결과는 바뀌지 않는다. T008과 T011의 시험이 기대값을 바꾸지 않고 통과한다. 공개 표면이 바뀌어 시험을 고친 곳은 보고서 "접점" 절에 전과 후로 적는다.
6. main의 `hbs_plan`이 고치지 않고 빌드되고 그 시험(계약 24, 속성 2)이 통과한다. gate가 확인한다.
7. `docs\interfaces\hbs_catalog.md`에 다음이 있다.
   - 새 항목과 쓰는 법
   - 갈래마다 근거 문서의 절과 줄
   - 공급자가 지킬 것(뜻을 확인할 수 없으면 "그 밖"이나 제공 안 됨으로 넘긴다)
   - 기댄 가정과, 가정 대장에 올릴 후보
   - 호출자가 가정하면 안 되는 것. 예: 제공 안 됨을 "자원이 아님"으로 읽는다. `role` 문자열을 스스로 해석한다.
8. 공용 fixture에 새 항목이 든 가짜 명령이 있다: 알려짐, 제공 안 됨, 미검증, "그 밖"이 모두 들어 있다. release로 빌드한 라이브러리에 fixture 데이터와 명령 이름이 없다(확인 방법과 결과를 보고서에).
9. gate가 통과한다. `cargo tree --locked -p hbs_catalog -e normal`의 출력이 자기 자신뿐이다.

## 추측 금지

- hilbench의 catalog가 역할이나 증거 종류를 어떤 필드와 값으로 주는지는 문서에 없다(HC-159, Q-04, Q-27). 이 작업은 받는 통로만 만든다. `role` 문자열의 값 집합을 지어내지 않는다.
- "역할과 증거 종류를 catalog나 KB에서 기계적으로 읽을 수 있다"는 것은 가정이다(HC-154와 같은 모양). 보고서의 "'연동 미검증'으로 둔 가정"에 가정 대장에 올릴 행으로 제안한다(내용, 이유, 미정, 틀렸을 때 영향).
- 예시의 명령 이름(SetContextValue, ExpectContextValue, SendCanMsgOnce 등)의 역할과 증거 종류는 시험 fixture로만 준다. 이름에서 만들지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T016-catalog-roles\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T016-catalog-roles\brief.md`
- 창의 마지막 줄: `REPORT T016 r1 <커밋> gate=PASS|FAIL`
