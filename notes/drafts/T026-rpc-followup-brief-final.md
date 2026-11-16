# T026 `hbs_rpc` 후속 묶음: 끝까지 실행의 실패에 관측값 남기기, T020 리뷰의 경미한 결함 둘
- task: T026-rpc-followup | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T026-rpc-followup | base: main@__MAIN__ | Instruction-Rev: 9

확정된 접점 10을 바꾸는 별도 작업이다(`AGENTS.md` 8절). 작은 작업이다. 접점 10을 쓰는 `hbs_hilbench`의 조회(T022)도 그 변경에 맞춘다. 두 모듈 모두 이 작업 동안 dev-a가 맡는다.

## 문제

1. **끝까지 실행이 실패하면 관측한 것이 사라진다.**
   - 접점 10의 "끝까지 실행해 출력 받기"가 실패하면 오류만 돌아온다. 그때까지 받은 stdout과 stderr, 관측한 종료 값은 호출자에게 가지 않는다(T022 보고서 "매니저에게 요청").
   - 그래서 `hbs_hilbench`의 조회는 실행 실패에서 "무엇이 나왔는지"를 보일 수 없다. 예: catalog 출력이 캡처 한도보다 크면 한도 초과만 보이고, 받은 앞부분과 stderr는 보이지 않는다.
   - "필수 오류는 원문 발췌와 함께 보인다"(FB-1, 문서 04 §2 L33의 취지)를 실행 실패에서 지킬 길이 없다. T022는 이 경우 진단을 "제공 안 됨"으로 드러냈다(`tasks\T022-hilbench-query\decision-1.md`).
2. **T020 r1 리뷰의 F1(경미).** 트리 종료의 순회에서 Job 조회가 "배정 수는 양수인데 PID 0개"를 주는 상태에 대해 접점 문서가 두 가지를 적지 않았다(`tasks\T020-rpc-mcp\review-r1.md`).
   - 그 상태가 언제 끝나는지(관측에 근거해)
   - 그 상태가 이어지는 동안 정리가 쉬지 않고 다시 조회한다는 것
   - 리뷰어의 관측: 종료 400회(자연 종료 200, 강제 종료 200) 가운데 337회에서 나타났다. 매번 종료 신호 뒤였고, 매번 다음 조회 한 번에 끝났다.
3. **T020 r1 리뷰의 F2(경미).** 접점 문서가 약속한 두 동작을 고정하는 시험이 없다.
   - 초기화가 실패하거나 초기화를 포기한 뒤 stdin을 닫는 것. 그 줄을 빼도 시험이 통과한다(시험이 끝에서 다시 닫기 때문이다).
   - 2024-11-05로 연결됐을 때 `structuredContent`와 `outputSchema`를 그 개정의 알려진 필드가 아닌 확장 필드처럼 보존하는 것. 그 개정을 구조화 결과가 있는 개정으로 바꿔도 시험이 통과한다.

## 목표

1. 끝까지 실행이 실패해도, 호출자가 원래 오류와 함께 그때까지 관측한 것을 얻는다. 관측하지 못한 것은 "없음"으로 구분된다.
2. `hbs_hilbench`의 조회가 실행 실패에서 그 관측값을 진단으로 드러낸다.
3. 접점 문서가 F1의 두 가지를 적는다.
4. F2의 두 동작을 시험이 고정한다.

## 필독

- `AGENTS.md` (Instruction-Rev 9)
- `docs\interfaces\hbs_rpc.md` 전체, `docs\architecture\interfaces.md` 4.10
- `docs\interfaces\hbs_hilbench.md`(T022. 오류와 진단의 절)
- `D:\hbstudio-wt\coord\tasks\T022-hilbench-query\report-r1.md`의 "매니저에게 요청"과 `decision-1.md`
- `D:\hbstudio-wt\coord\tasks\T020-rpc-mcp\review-r1.md`의 결함 F1, F2와 탐침의 표
- `docs\architecture\quality-rules.md` FB-1, ER-1, ER-2, ER-5, TS-1, TS-6

## 제약

### 수정 가능 경로
- crates/hbs_rpc/**
- crates/hbs_hilbench/**
- docs/interfaces/hbs_rpc.md
- docs/interfaces/hbs_hilbench.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_rpc.md (끝까지 실행의 실패 표면, 트리 종료의 그 상태에 대한 설명)
- docs/interfaces/hbs_hilbench.md (실행 실패의 진단)

### 접점
- 쓰는 접점: 접점 10 | 제안할 접점: 접점 10의 변경(끝까지 실행의 실패가 돌려주는 것), 접점 7의 조회에서 실행 실패의 진단

### 승인된 의존성 변경
- 없음. 어떤 `Cargo.toml`도 `Cargo.lock`도 바뀌지 않는다

### 범위 밖
- 끝까지 실행의 성공 경로, 줄 단위 JSON-RPC, MCP의 동작 변경(F2는 시험만 더한다).
- 트리 종료의 동작 변경(F1은 문서다. 동작을 바꿔야 한다고 판단하면 멈추고 보고한다).
- `hbs_hilbench`의 그 밖의 변경: 응답 해석, 가정 행, 대역 표시.
- 타임아웃, 재시도, 재연결(없다. `interfaces.md` 4.10).

### 그 밖의 제약
- 없는 값을 지어내지 않는다. 관측하지 못한 stdout, stderr, 종료 값을 빈 바이트나 0으로 채우지 않는다(`AGENTS.md` 2절 5번).
- 실패 때 보관하는 바이트는 지금의 캡처 한도를 넘지 않는다. 한도를 넘은 쪽은 한도까지 받은 것만 남긴다.
- 강제로 끝내지 않는 종류는 이 변경 뒤에도 어떤 경로로도 강제 종료되지 않는다(T014 지시서의 수용 기준 18). 실행은 한 번만 한다.
- 시험은 지금처럼 sleep 없이 사건으로 기다리고, 띄운 대역을 남기지 않는다. 실제 hilbench, 에이전트, 네트워크를 쓰지 않는다.
- 공개 표면을 어떻게 바꿀지는 네가 정한다. 전과 후를 보고서 "접점" 절에 적는다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 수용 기준

끝까지 실행의 실패

1. 끝까지 실행이 실패로 끝날 때, 호출자는 원래 오류와 함께 다음을 얻는다. 얻지 못한 것은 "없음"으로 구분된다.
   - 그때까지 받은 stdout과 stderr(캡처 한도 안에서)
   - 관측했다면 종료 값(원래 값 그대로)
2. 다음 경우를 각각 시험한다(기존 integration test의 대역 방식으로).
   - stdout이 캡처 한도를 넘음: 한도까지 받은 stdout과, 받은 stderr가 온다.
   - stderr가 캡처 한도를 넘음: 받은 stdout과, 한도까지 받은 stderr가 온다.
   - 실행 전 거절과 실행 실패: 셋 다 "없음"이다.
   - 재현할 수 있으면 읽기나 대기의 실패. 재현할 수 없으면 그 이유를 보고서에 적는다.
3. 성공 경로의 결과와 기존 시험의 기대값은 바뀌지 않는다. 바꿔야 하는 기대값이 있으면 전과 후를 보고서에 적는다.

조회의 진단

4. `hbs_hilbench`의 조회가 실행 실패로 끝나면, 오류에 접점 10이 준 원래 오류와 관측한 진단(stdout 발췌, stderr 발췌, 종료 값)이 붙는다. 관측하지 못한 것은 지금처럼 "제공 안 됨"이다. 손으로 만든 실패 값으로 시험한다.
   - 예: 캡처 한도 초과에서 받은 앞부분의 발췌와 stderr 발췌가 보인다.
5. 응답을 받은 오류(형태 오류, 모르는 schema 버전 등)의 진단과 성공 경로는 바뀌지 않는다.

T020 리뷰에서 넘어온 것

6. F1: 접점 문서가 그 상태(Job 조회의 "배정 수는 양수인데 PID 0개")에 대해 다음을 적는다.
   - 언제 나타나고 언제 끝나는지. 근거는 리뷰어의 관측 수치와 직접 관측한 것이다.
   - 그 상태가 이어지는 동안 정리가 쉬지 않고 다시 조회한다는 것.
   - 그 상태가 끝나지 않으면 정리도 끝나지 않는다는 것(이미 적혀 있으면 그대로 둔다).
7. F2: 두 동작을 시험이 고정한다. 각 동작을 빼면 시험이 실패하는 것을 직접 확인하고 보고서에 적는다.
   - 초기화가 실패하거나 초기화를 포기하면 그때 stdin이 닫힌다. 연결을 닫기 전에 관찰한다.
   - 2024-11-05로 연결된 서버가 객체가 아닌 `structuredContent`나 모양이 다른 `outputSchema`를 보내도, 도구 결과와 도구 목록이 오류가 되지 않고 원문 그대로 온다.

접점과 검증

8. `docs\interfaces\hbs_rpc.md`와 `docs\interfaces\hbs_hilbench.md`가 고친 동작과 같다.
9. 의존이 바뀌지 않는다. gate가 통과한다.

## 추측 금지

- hilbench가 어떤 출력을 얼마나 내는지(catalog의 크기 등)는 문서에 없다. 한도의 값을 hilbench에 맞춰 바꾸지 않는다.
- 그 Job 상태에 대한 OS의 보장을 지어내지 않는다. 문서에 없는 것은 관측으로만 적고 관측이라고 밝힌다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T026-rpc-followup\report-r1.md (형식: docs\process\workflow.md 5.2. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T026-rpc-followup\brief.md`
- 보고서의 "접점" 절에 접점 10과 접점 7에서 바뀐 표면을 전과 후로 적는다.
- 창의 마지막 줄: `REPORT T026 r1 <커밋> gate=PASS|FAIL`
