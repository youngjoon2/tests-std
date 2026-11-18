# T102 감독 한도를 쓰는 시험이 CPU 둘 묶음과 부하에서도 맞게: 시험 전용 감독과 무거운 시험 (시험 코드만)
- task: T102-deadline-tests | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T102-deadline-tests | base: main@9fba2597e92f97cca0088975484ea7750d3624ba | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준은 main 67b7a6c다. 이 초안은 그 main의 코드로 대조했다. 대조한 것은 셋이다.
- 시험 전용 감독(`bounded.rs` 두 벌)의 공개 함수를 누가 어떻게 쓰는지
- 시험 안의 벽시계 한도 전부
- 바뀌는 동작을 기대하는 기존 시험이 수정 가능 경로 밖에 있는지(`reviewer.md` 2절)

`hbs_project`의 시험은 T101과 겹치므로 이 작업에서 고치지 않는다(아래 "겹침").

리뷰 깊이를 전체로 둔 까닭: 고치는 코드는 시험뿐이지만, 감독은 워크스페이스의 감독 아래 시험 백여 개가 함께 쓴다. 진짜 멈춤을 잡는다는 약속(TS-11)이 그대로인지 보아야 한다.

## 문제

1. **멈춘 것이 아닌데 감독 한도를 넘었다.**
   - reviewer-hbstudio-2의 T077 gate(13:26~13:32)에서 `hbs_hilbench`의 lib 시험 `job_tests::feature_schemas_reject_independently_and_keep_original_list`가 "limit=30s, elapsed=30.12s: deadline exceeded"로 실패했다.
   - 단정이 틀린 것이 아니다. worker가 peer를 띄우고 닫는 일을 되풀이하던 중에 한도를 넘었다. 그 시험은 도구 셋 × 결함 다섯, 곧 **peer를 열다섯 번 차례로** 띄운다.
   - 그때 다른 review worktree의 gate가 함께 돌았다. 모든 세션이 `ops\env.ps1`로 같은 논리 CPU 14·15에 묶여 있어 빌드 둘이 CPU 둘을 나눠 썼다. 오늘 앞선 gate에서는 같은 시험이 모두 통과했다.
2. **한도가 진행이 아니라 벽시계로 걸린다**(main 67b7a6c와 대조했다)
   - **`crates\hbs_rpc\tests\support\bounded.rs`**(T040·T056)
     - `CASE_LIMIT` 30 s: 시험 하나 전체(모든 peer의 답·사건·정리)
     - `REAP_LIMIT` 10 s: 띄우기·회수 각각
     - `until()`이 절대 기한 하나로 깨어남을 기다린다. `supervise(group)`, `directory(prefix)`, `block_on` 등이 공개다.
     - `#[path]`로 쓰는 곳: `hbs_rpc`(`tests/mcp.rs`, `src/mcp/tests.rs`), `hbs_hilbench`(`src/inspect_tests.rs`. 다른 `*_tests.rs`가 그것을 다시 쓴다), `hbs_agent`(`src/acp/tests.rs`, `tests/acp_support/mod.rs`), `hbs_knowledge_mcp`(`tests/process.rs`)
     - `hbs_project`도 `hbs_agent`의 `acp_support`를 거쳐 쓴다(`tests/agent_launch.rs`, `tests/conversation.rs`).
   - **`crates\hbs_hilbench_double\tests\support\bounded.rs`**(따로 된 한 벌): `LIMIT_MS` 60 s(Job 기다림). `job_object.rs`에 10 s 기한이 있다. 대역의 시험들과 `hbs_project`의 `src\run\tests\double_contract.rs`가 쓴다.
   - **대역 시험의 메시지마다 기다림**: `tests\cli.rs`, `tests\job.rs`, `tests\mcp.rs`의 `recv_timeout(10 s)`
   - 그 밖에 시험에 나오는 시간(`advance_clock`, `poll_job(Duration)`, `query_due`)은 가짜 시계나 논리 시각이다. 벽시계 한도가 아니다.
   - 대역 실행 파일과 `hbs_agent`의 시험 지원 코드에는 따로 된 벽시계 한도가 없다.
3. **한도를 적은 문서**: 대역 README 515줄("시험 하나의 … 전체 상한은 60초"), `docs\interfaces\hbs_knowledge_mcp.md` 169줄("한 case 30초, 생성/회수 각 10초")

정해진 것(다시 정하지 않는다)
- **TS-11은 그대로다.**
  - 자식의 답이나 사건을 기다리는 시험에는 시험 쪽 상한이 있다.
  - 답이 오지 않으면 정해진 시간 안에 실패로 끝나고, 무엇을 기다렸는지 보이고, 자기가 띄운 프로세스를 남기지 않는다.
  - 상한을 sleep으로 되풀이해 확인하는 고리로 만들지 않는다. 감독 아래 시험은 하나도 돌지 않았을 때 통과하지 않는다.
- **제품 코드에는 한도를 넣지 않는다**(TS-11, ST-3). 고치는 것은 시험 코드와 시험 전용 지원 코드뿐이다.
- **통과시키는 꼼수를 쓰지 않는다**: 단정을 느슨하게 하기, 실패하면 다시 돌리기, `#[ignore]`, 시험 지우기(`AGENTS.md` 9절)

## 목표

1. 감독 한도를 쓰는 시험이 CPU 둘 묶음과 다른 부하 하나 아래에서도 실패하지 않는다.
2. 진짜 멈춤(진행 없음)은 여전히 정해진 시간 안에 실패로 잡고, 무엇을 기다렸는지와 프로세스 회수를 보인다.
3. 워크스페이스의 같은 꼴(시험 안의 벽시계 한도, 감독, deadline)을 함께 다룬다.

## 매니저 결정

1. **방법은 네가 정한다.** 예를 들면 다음과 같다. 보고서에 고른 방법과 이유, 잰 시간을 적는다.
   - 시험의 일을 줄인다(한 시험이 띄우는 peer 수를 줄이거나, 같은 단정을 여러 감독 시험으로 나눈다).
   - 한도가 진행이 없을 때만 걸리게 한다.
   - 숫자를 키운다. 이 경우에는 부하 아래에서 잰 시간과 여유를 근거로 적는다. 진짜 멈춤을 잡는 데 걸리는 시간도 함께 적는다.
2. **진행에 묶는 한도를 고르면**
   - 무엇을 "진행"으로 볼지 정해 적는다.
   - 끝없이 진행하는 시험(예: peer를 끝없이 띄움)도 끝없이 기다리지 않는다. 전체 상한은 남긴다.
   - 진행 신호를 만들려고 sleep이나 폴링을 쓰지 않는다(TS-6).
3. **두 벌의 감독**
   - `hbs_rpc`의 것과 대역의 것을 같은 원칙으로 다룬다. 대역의 감독은 `hbs_rpc`에 의존하지 않는 따로 된 코드이고, 그대로 둔다(대역 README, R6). 하나로 합치지 않는다.
   - 대역 시험의 메시지마다 기다림(10 s)도 같은 원칙으로 본다. 바꾸지 않으면 그 이유를 적는다.
4. **공개 함수의 꼴을 지킨다.** `supervise(group)` 등 다른 패키지가 `#[path]`로 부르는 함수의 서명과 뜻을 바꾸지 않는다. `hbs_project`의 시험이 고치지 않은 채로 컴파일되고 통과해야 하기 때문이다. 더하는 것은 된다.
5. **문서**
   - 대역 README와 `hbs_knowledge_mcp.md`의 한도 문장을 바뀐 사실에 맞게 고친다.
   - `quality-rules.md` TS-11의 문장이 바뀐 감독과 맞지 않으면 고치지 말고 보고서에 제안한다(매니저 문서).
6. **겹침**
   - T101(`hbs_project`)과 겹치지 않게, `hbs_project`의 파일은 고치지 않는다.
   - `hbs_project`의 감독 시험에 같은 문제가 보이면 그 시험의 이름과 잰 시간을 보고서에 적는다. 그 고침은 T101 뒤의 작업이다.
7. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 3절(자기가 띄운 프로세스만 PID로 끝냄), 5절(cargo 동시 실행 금지, `-j 2`, `ops\env.ps1`), 9절
- `docs\architecture\quality-rules.md` TS-6·TS-11
- `crates\hbs_rpc\tests\support\bounded.rs`, `bounded_tests.rs`, `worker_output.rs`
- `crates\hbs_hilbench_double\tests\support\bounded.rs`, `job_object.rs`와 대역 README의 감독 절
- `ops\env.ps1`(CPU 묶음)

## 제약

### 수정 가능 경로
- crates/hbs_rpc/tests/**
- crates/hbs_rpc/src/mcp/tests.rs
- crates/hbs_hilbench/src/*_tests.rs
- crates/hbs_hilbench_double/tests/**
- crates/hbs_hilbench_double/README.md
- crates/hbs_agent/tests/**
- crates/hbs_agent/src/acp/tests.rs
- crates/hbs_knowledge_mcp/tests/**
- docs/interfaces/hbs_knowledge_mcp.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_knowledge_mcp.md (169줄의 한도 문장만)

### 접점
- 쓰는 접점: 없음(시험 전용 코드)
- 제안할 접점: 없음

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다. dev 의존도 그대로다.

### 범위 밖
- 제품 코드(모든 `src`의 시험 밖 코드, 대역 실행 파일의 동작)
- `hbs_project`의 시험(T101 뒤)
- gate와 `tools\`, `ops\`(CPU 묶음 자체)
- `quality-rules.md`의 고치기(보고서에 제안만)

### 그 밖의 제약
- **cargo는 한 번에 하나다**(`AGENTS.md` 5절). 아래 재현의 "다른 부하"는 두 번째 cargo가 아니다.
- 자기가 띄운 프로세스만 PID로 끝낸다. 시험이 남긴 프로세스가 없음을 확인한다.
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. gate와 시험은 PowerShell 도구에서 직접 돌린다.

## 수용 기준

1. 변경은 수정 가능 경로뿐이다. 매니페스트·lock·제품 코드가 그대로다. 단정이 느슨해지거나, 다시 돌리기·`#[ignore]`·지운 시험이 없다. 리뷰어가 diff로 확인한다.
2. **부하 아래 재현**(보고서에 명령과 결과를 붙인다)
   - 준비
     - `ops\env.ps1`을 실행한 셸(CPU 14·15에 묶임)에서 시험 실행 파일을 먼저 빌드한다(`--no-run`).
     - 같은 셸에서 CPU를 쓰는 부하 둘을 띄운다(예: 끝없는 빈 고리의 PowerShell 둘). 그 셸에서 띄우면 같은 묶음을 물려받는다. 두 번째 cargo를 띄우지 않는다.
     - 부하는 끝날 때 자기가 띄운 PID로만 끝낸다.
   - 고치기 전: 실패한 시험을 `--exact`로 10번 연속 돌려 실패한 수와 걸린 시간(최대값)을 적는다. 재현되지 않았으면 그대로 적는다.
   - 고친 뒤
     - 같은 시험을 **20번 연속** 돌려 실패가 0이다. 걸린 시간의 최대값을 적는다.
     - 이 작업이 고친 패키지마다 감독 아래 시험 전체를 같은 부하에서 **3번 연속** 돌려 실패가 0이다.
3. **진짜 멈춤**
   - 진행 없이 멈추는 worker를 감독이 정해진 시간 안에 실패로 끝내는 시험이 있다. 실패 글에 무엇을 기다렸는지가 있고, 프로세스 트리가 회수된다.
   - 진행에 묶는 한도를 골랐다면, 끝없이 진행하는 worker가 전체 상한에서 끝나는 시험도 있다.
   - 두 시험은 고친 감독의 조건을 지운 변이에서 실패한다. 보고서에 그 변이와 결과를 적는다.
4. **같은 꼴**: 문제 2의 벽시계 한도마다 다룬 방법(바꿈 또는 그대로 둔 이유)이 보고서의 표에 있다.
5. **문서**: 대역 README와 `hbs_knowledge_mcp.md`의 한도 문장이 바뀐 사실에 맞다. TS-11과 어긋나는 점이 있으면 보고서에 제안이 있다.
6. `hbs_project`의 시험이 고치지 않은 채 통과한다(gate).
7. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 이 PC의 부하 재현이 모든 사용자 PC의 부하를 대신한다고 쓰지 않는다.
- 감독 시간이 제품의 응답 시간이나 hilbench의 시간이라고 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T102-deadline-tests\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T102-deadline-tests\brief.md`
- 창의 마지막 줄: `REPORT T102 r1 <커밋> gate=PASS|FAIL`
