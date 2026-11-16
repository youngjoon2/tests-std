# T011 명령 지식 접점의 근거 ID 표현
- task: T011-catalog-evidence | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T011-catalog-evidence | base: main@3510bbb203cbd99c64d84c92c802c3c3f2665168 | Instruction-Rev: 7

확정된 접점 5(명령 지식)를 바꾸는 별도 작업이다(`AGENTS.md` 8절). T008 리뷰(`D:\hbstudio-wt\coord\tasks\T008-catalog\review-r1.md`)의 F1, F2와 "지시서의 문제" 1에서 나왔다. 작은 작업이다.

## 문제

- `hbs_catalog`는 값마다 "연동 미검증"의 근거가 되는 가정 대장의 행(HC ID)을 싣는다. 지금 실을 수 있는 ID는 정해진 일부(HC-007~012, 154, 157~162, 188)뿐이다.
- 가정 대장(`docs\contracts\assumed-contract.md` 17절)은 `가정` 행뿐 아니라 `문서 명시` 행도 `확인됨`이 아니면 "연동 미검증"의 근거로 센다. 값을 읽는 데 쓴 행이 그 일부 밖에 있으면 실을 수 없다.
- 설명 문서 4절은 공급자에게 "선택한 조회 경로의 미검증 계약은 공급 값의 근거에 함께 넣는다"고 한다. 그런데 조회 경로의 행(HC-004, HC-075, HC-076, HC-083, HC-084)은 실을 수 없다. 공급자가 문서의 지시를 따를 수 없다(T008 리뷰 F1).
- 설명 문서 두 곳과 소스 주석 한 곳이 "HC-188은 아직 가정 대장에 없다"는 뜻으로 적혀 있다. HC-188은 main 1ddb997에서 등록됐다. 낡은 문장이다(T008 리뷰 F2).

T008의 지시서가 추적 범위를 `가정` 행으로 좁게 잡은 데서 나온 문제다. 매니저가 정했다: 근거로 실을 수 있는 것은 가정 대장의 어느 행이든이다.

## 목표

공급자(`hbs_hilbench`가 될 모듈)가 값을 읽는 데 쓴 가정 대장의 행을 빠짐없이 근거로 실을 수 있고, 호출자가 그 ID를 그대로 읽을 수 있다. 설명 문서가 공개 표면, 가정 대장과 맞는다.

## 필독

- `AGENTS.md` (Instruction-Rev 7)
- T008 리뷰 `D:\hbstudio-wt\coord\tasks\T008-catalog\review-r1.md`의 "결함"과 "지시서의 문제"
- `docs\interfaces\hbs_catalog.md` 전체
- `docs\contracts\assumed-contract.md` 17절(상태와 "연동 미검증"의 규칙), HC-004, HC-075, HC-076, HC-083, HC-084, HC-188 행
- `docs\architecture\interfaces.md` 3장의 접점 5 행과 5장

## 제약

### 수정 가능 경로
- crates/hbs_catalog/**
- docs/interfaces/hbs_catalog.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_catalog.md (접점 설명 문서를 고친다)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 5 명령 지식의 변경. 확정된 접점을 바꾸는 별도 작업이고, 바꾸는 범위는 근거 ID의 표현과 그에 따른 것뿐이다

### 승인된 의존성 변경
- 없음. 일반 의존 0개를 유지한다. `Cargo.toml`과 `Cargo.lock`은 바꾸지 않는다

### 범위 밖
- 조회, 검색, 분류, KB의 동작. T008에서 확정한 그대로 둔다.
- hilbench 응답의 해석과 조회 경로의 구현(`hbs_hilbench`의 일).
- `docs\contracts\assumed-contract.md`, `docs\architecture\interfaces.md`. 매니저가 고친다.

### 그 밖의 제약
- 이 모듈은 파일을 읽지 않는다(순수 계층). 가정 대장 파일을 읽어 ID를 확인하지 않는다.
- 명령 이름을 내장하지 않는다. fixture는 제품에 들어가지 않는다(T008의 매니저 결정 그대로).
- 미검증 값은 근거 ID를 하나 이상 갖는다는 지금의 보장을 유지한다. 근거 없이 "확인됨"으로 올라가는 길을 만들지 않는다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. 이 PC는 메모리 여유가 적다(`AGENTS.md` 5절).

## 수용 기준

1. 공급자가 가정 대장의 어느 행이든 근거로 실을 수 있다. HC-004, HC-075, HC-076, HC-083, HC-084를 근거로 실은 값을 만들어 조회하면 그 ID들이 빠짐없이, 넣은 글자 그대로 나온다. 이를 확인하는 계약 테스트가 있다.
2. T008에서 쓰던 ID(HC-007~012, 154, 157~162, 188)를 실은 값의 조회 결과는 그대로다.
3. 가정 대장의 ID 모양이 아닌 값을 근거로 넣으려 할 때의 동작을 정한다(무엇을 받고 무엇을 거절하는지). 설명 문서에 적고 테스트로 고정한다. 받은 값을 조용히 바꾸거나 버리지 않는다.
4. 설명 문서 4절의 "조회 경로의 미검증 계약을 근거에 넣는다"를 공급자가 문서대로 따를 수 있다. 계약 테스트 하나가 그 절이 말하는 대로 값을 만들어 보인다.
5. HC-188이 등록되지 않았다고 말하는 문장이 `crates/hbs_catalog`와 `docs/interfaces/hbs_catalog.md`에 남아 있지 않다. T008 리뷰 F2가 가리킨 세 곳(설명 문서 66행과 100행, `src/knowledge.rs` 19행)이 등록된 사실과 맞는다.
6. T008의 계약 테스트 11개, 속성 테스트 2개, doctest가 계속 통과한다. 공개 표면이 바뀌어 테스트를 고친 곳은 보고서 "접점" 절에 바뀌기 전과 뒤로 적는다.
7. release로 빌드한 라이브러리에 fixture 데이터와 명령 이름이 들어가지 않는다는 것을 다시 확인한다. 방법과 결과를 보고서에 적는다.
8. gate가 통과한다. `cargo tree --locked -p hbs_catalog -e normal`의 출력이 자기 자신뿐이다.

## 추측 금지

- 가정 대장의 번호가 어디까지 있는지, 앞으로 어떤 번호가 생길지를 코드에 가정하지 않는다.
- hilbench의 조회 응답 형식은 문서 01~05에 없다. 이 작업에서 만들지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T011-catalog-evidence\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T011-catalog-evidence\brief.md`
- 창의 마지막 줄: `REPORT T011 r1 <커밋> gate=PASS|FAIL`
