# T037 hilbench 대역의 job 쪽: 실행 도구 넷에 가정 행대로 답하기 (`hbs_hilbench_double`)
- task: T037-double-job | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T037-double-job | base: main@<매니저가 채운다. T030이 병합되고 HC-215~HC-225가 들어간 main> | Instruction-Rev: 9

> 초안(reviewer-hbstudio-1, 2026-11-17). 리뷰는 reviewer-hbstudio-2.
> - 끝의 "매니저가 정해야 하는 것"을 정한 뒤 "매니저 결정"에 옮기고, 그 절과 이 인용 줄은 지운다.
> - 결정에 걸린 곳은 [결정 N]으로 표시했고 권고안 기준으로 썼다.

M6 나눔(`notes\drafts\M6-run-results-split.md`)의 R6이다. T029가 만든 대역의 MCP 서버에 실행 도구 넷을 더한다.
- 해석 쪽(T036, dev-a)과 같은 가정 행(HC-215~HC-224)에서 따로 옮긴다. T036과 동시에 진행한다.
- 이 대역을 띄워 T036의 job 수명을 끝에서 끝까지 확인하는 계약 시험은 R7이다.

## 문제

- 실행은 hilbench의 MCP 서버로만 한다(I6·I10, HB-3).
- 그런데 지금의 대역은 검사 도구 하나만 알린다(T029 결정 2. README "MCP 검사 서버"). 실행 도구에는 "Method not found"나 "모르는 도구"로 답한다.
- 그래서 T036의 시작·조회·취소와 R3·R4의 결과 요약을 실제 인자로 띄워 확인할 상대가 없다.
- T029 결정 2의 이유는 "다른 도구의 인자와 결과는 가정 대장에 없다"였다. 이제 실행 도구의 모양은 가정 행 HC-215~HC-224에 있다.

문서와 가정 대장이 정한 것:
- **흐름**: 시작 → job_id 보관 → 조회 → terminal 확인 → 결과 요약(문서 04 §3 L40~L42, HC-089~HC-091)
- **상태**: active 셋(queued/running/cancelling), terminal 넷(passed/failed/error/cancelled)(문서 04 §5 L75, HC-096)
- **시작 응답과 busy**(L66~L72)
- **끊김, 취소, 재전송 금지, 진행**(L76~L80, HC-097~HC-101)
- **도구와 모양**
  - HC-215: 결과의 자리(검사와 같음)
  - HC-216: 도구 넷과 확인 규칙
  - HC-217: 시작 인자
  - HC-218·HC-219: 시작 결과
  - HC-220: 조회
  - HC-221: 진행
  - HC-222: 취소
  - HC-223: 결과 요약(SUMMARY와 같은 키 경로의 JSON)
  - HC-224: SUMMARY 키
- **결과 파일**: artifact/log 도구의 이름이 문서에 없다. 그래서 RESULT·TIMING·BATCH_SUMMARY의 내용은 도구로 주지 않는다(HC-216).

## 목표

1. 대역의 MCP 서버가 `hilbench_start_run`, `hilbench_get_job`, `hilbench_cancel_job`, `hilbench_result_summary`에 HC-215~HC-224 모양으로 답한다.
2. job의 상태는 프로세스 안에서 시나리오가 정한 순서로 나아간다. 파일을 쓰지 않고, 시계를 읽지 않는다(M6 결정 5).
3. 재연결은 이렇게 한다. 새 프로세스가 자기가 시작하지 않은 job_id를 조회받으면, 시나리오가 정한 답을 낸다.
4. M6 나눔 2절의 주입 상황을 시나리오로 둔다.
5. 대역 자신의 시험이 실제 인자로 대역을 띄워 메시지의 순서와 모양을 확인한다. 해석기(`hbs_hilbench`)를 쓰지 않는다.
6. 조회(CLI)와 검사(MCP)의 기존 동작은 결정 1이 말하는 도구 목록 말고는 바뀌지 않는다.

## 필독

- `AGENTS.md` (Instruction-Rev 9. 3절, 4절의 규칙 6, 5절)
- `crates\hbs_hilbench_double\README.md` 전부. 특히 "MCP 검사 서버"의 메서드·시나리오·대역 자신의 오류·응답의 출처
- `docs\04_CLI_MCP_연동_핵심.md` §3(L37~L42), §4, §5, §6(L84~L90)
- `docs\05_HW_설정과_결과_핵심.md` §4~§5(결과 요약의 뜻)
- `docs\contracts\assumed-contract.md`
  - 9절(HC-089~HC-095)과 10절(HC-096~HC-101)
  - 11절의 HC-103·HC-107·HC-108·HC-111~HC-113
  - 12절의 HC-114~HC-122
  - 14.2절의 HC-165·HC-168, HC-196(①~⑦), HC-207·HC-208
  - 14.3절의 HC-169~HC-177과 **HC-215~HC-224**
  - 14.4절
- `docs\contracts\questions-for-hilbench.md` Q-28~Q-34, Q-37, Q-55~Q-58
- `D:\hbstudio-wt\coord\notes\drafts\M6-run-results-split.md` 2절(주입 상황 표)과 3절(결정)
- `D:\hbstudio-wt\coord\tasks\T029-double-mcp\brief.md`(같은 패키지의 직전 작업. 규칙과 수용 기준의 틀)
- `docs\architecture\overview.md` 5장(개발 전용 규칙)
- 해석기(`hbs_hilbench`)의 소스, 타입, fixture는 읽지 않는다. T036이 진행 중이어도 같다(아래 "그 밖의 제약").

## 제약

### 수정 가능 경로
- crates/hbs_hilbench_double/**
- Cargo.lock(바뀌지 않을 것으로 본다)

### 이번에 허용하는 보호 경로
- 없음. `crates/hbs_hilbench_double/Cargo.toml`과 `Cargo.lock`은 바뀌지 않는다. 일반 의존 `serde_json`과 dev 의존(T024·T030이 넣은 것)으로 충분하다. 다른 의존이 필요하면 더하지 말고 보고서에 요청한다.

### 접점
- 쓰는 접점: 없음. 해석기(접점 7)나 `hbs_rpc`(접점 10)의 코드·타입을 쓰지 않는다.
- 제안할 접점: 없음. 대역의 계약은 README에 적는다.

### 범위 밖
- **계약 시험(R7)**: T036의 해석기로 대역을 확인하는 것. T024·T030의 기존 계약 시험은 결정 1에 따른 도구 목록 말고는 바뀌지 않는다.
- **도구와 기능**
  - artifact/log 도구(HC-216. 이름을 가정하지 않는다)
  - `hilbench_start_batch`(M6 결정 7)
  - hardware 실행(M6 결정 6)
  - 준비·Flash 인자(HC-093)
- **파일**: 결과 파일과 상태 파일을 쓰는 것, `script`나 경로 인자를 해석해 파일을 여는 것(T029 결정 5와 같다)
- **다른 패키지**: `tools/`, `docs/`, 다른 패키지의 수정

### 그 밖의 제약
- **응답은 가정 행에서 손으로 옮긴다**(FX-3, AGENTS.md 4절 규칙 6).
  - `hbs_hilbench`나 `hbs_rpc`의 소스, 타입, fixture를 읽거나 복사해 응답을 만들지 않는다.
  - 응답의 각 필드가 어느 HC 행에서 왔는지 응답 옆에서 알 수 있다.
- **값은 가짜다**(FX-1·FX-2). job_id, 메시지, 오류 code(문서의 글자가 아닌 것), SUMMARY 안의 값은 누가 봐도 지어낸 자리표시 값이다. 실제 장비, 이미지, 경로를 나타내지 않는다.
- **파일을 쓰지 않는다**(M6 결정 5, T023·T029와 같다).
  - job의 상태는 한 프로세스의 메모리에만 있다. 다른 프로세스와 나누지 않는다.
  - 재연결은 상태를 이어받는 것이 아니다. 시나리오가 정한 고정 답이다(목표 3).
- **시계를 읽지 않는다. sleep하지 않는다.** 상태는 시간이 아니라 시나리오가 정한 사건(조회 호출, 취소 호출)으로 나아간다 [결정 2].
- **시나리오는 실행 파일의 이름으로만 고른다**(T023·T029와 같다). 인자 값(`script`, `job_id`, `--workspace`)으로 시나리오나 답을 바꾸지 않는다. 예외는 조회의 `job_id`를 그대로 되돌려 주는 것이다.
- **mock만 받는다**(HB-3, M6 결정 6). `mode`가 `"mock"`이 아니면 대역 자신의 오류로 답한다 [결정 3].
- **조용히 정상인 척하지 않는다.** 모르는 인자, 빠진 필수 인자, 타입이 다른 인자에는 정해진 JSON-RPC 오류로 답한다. 그 모양은 대역의 계약이며 hilbench의 것이라고 주장하지 않는다.
- **하는 일만 한다.** stdin의 줄을 읽고 stdout에 MCP 메시지만 쓴다. 파일, 네트워크, 다른 프로세스, 창이 없다. stdin이 닫히면 끝난다.
- 외부 입력으로 panic하지 않는다(ER-5). 받은 줄을 쌓아 두지 않는다.
- **시험 시간**: 시나리오 하나에 프로세스 하나가 기준이다(T029·T030과 같다). 재연결 시험은 프로세스 둘이 필요하다. 보고서에 프로세스 수와 이 패키지의 시험 전체가 gate에서 쓴 시간을 적는다.
- 이 PC에서 hilbench를 찾거나 실행하지 않는다. cargo는 한 번에 하나, 자기 worktree 안에서만 실행한다.
- 패키지 안의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

### 매니저 결정
(초안: 아래 "매니저가 정해야 하는 것"을 정한 뒤 옮긴다.)

## 수용 기준

gate가 도는 시험과 보고서로 확인할 수 있어야 한다. 기대값 옆에 근거(HC ID, 문서 절과 줄)를 적는다. 시험은 대역의 출력을 원문 바이트로 읽어 확인한다(겹친 키는 JSON 값으로 읽으면 보이지 않을 수 있다).

도구 목록

1. 정상 시나리오의 `tools/list`가 검사 도구와 실행 도구 넷을 알린다(HC-216) [결정 1].
   - 실행 도구 넷의 `inputSchema`는 다음과 같다. `properties`의 값 타입과 `required`는 대역이 고른 모양이고, README에 그렇게 적는다.
     - `hilbench_start_run`: `type: "object"`, `properties`에 `script`·`mode`·`bench_config`·`elf_path`·`report`(문자열), `required`는 `["script","mode"]`
     - `hilbench_get_job`, `hilbench_cancel_job`, `hilbench_result_summary`: `properties`에 `job_id`(문자열), `required`는 `["job_id"]`
   - 검사 도구와 그 결과는 T029 그대로다.
   - 결정 1 때문에 바뀌는 기존 시험의 기대값(정상의 도구 수)은 전과 후를 보고서에 적는다.

시작

2. 정상 시나리오의 `hilbench_start_run`에 HC-218 모양으로 답한다.
   - 자리: `content`의 text 원소 하나에 envelope(HC-215)
   - `ok: true`, `data`에 `job_id`(자리표시 문자열)와 `status: "queued"`
   - 인자 `script`·`mode`의 값은 답을 바꾸지 않는다. `mode`가 `"mock"`이 아니면 대역 자신의 오류다(수용 기준 11).
3. 한 프로세스 안에서 시작은 job 하나를 만든다. 같은 프로세스가 두 번째 시작을 받을 때의 답을 README에 정한다. 예: busy, 또는 대역 자신의 오류. 시험한다.

조회와 진행

4. 정상 시나리오의 `hilbench_get_job`은 `data`에 다음을 담는다(HC-220).
   - `job_id`: 받은 값 그대로. 한글·공백·따옴표·빈 문자열도 바이트 그대로 되돌려 준다
   - `status`
   - terminal이면 `exit_code`(정수)
5. 상태는 프로세스 안에서 조회 호출마다 시나리오가 정한 순서로 나아간다 [결정 2]. 정상 시나리오의 순서는 README에 표로 적는다. 예:
   1. `running`. 진행 `progress`, `phase`, `sequence`, `current_tc`, `current_sequence`가 있다(HC-221)
   2. `running`. `progress: 100`, `phase: "reporting"`이다. 아직 active다(HC-100)
   3. `passed`와 `exit_code: 0`. 그 뒤로는 같은 답을 되풀이한다
6. 조회의 `job_id`가 이 프로세스가 시작한 것이 아니어도 시나리오가 정한 답을 낸다. 이것이 재연결이다(목표 3, HC-097·HC-168).
   - 시험은 이렇게 확인한다.
     - 프로세스 A에서 시작해 job_id를 받는다.
     - A를 닫는다.
     - 같은 시나리오의 프로세스 B에 그 job_id로 조회한다.
     - B가 시나리오의 답과 받은 job_id를 그대로 돌려주는지 본다.
   - B는 A의 상태를 이어받지 않는다. README에 그렇게 적는다.

취소

7. 정상 시나리오의 `hilbench_cancel_job`은 `ok: true`로 답한다(HC-222). 그 뒤의 조회는 `cancelling`을 거쳐 `cancelled`로 끝난다(HC-172). 받은 `job_id`는 답을 바꾸지 않는다.

결과 요약

8. 정상 시나리오의 `hilbench_result_summary`는 terminal인 job에 대해 `data`에 HC-224의 키를 담는다(HC-223).
   - `run.passed`, `test_cases`(원소 둘의 배열), `command_results`, `reporting_complete: true`, `warnings: []`
   - `files`: 값마다 `exists`를 가진 객체. 키 이름은 자리표시다
   - 값은 모두 가짜다. 판정이나 장비를 나타내지 않는다.
   - terminal이 아닌 job에 대한 답을 README에 정한다. 예: `ok:false`와 자리표시 code. 시험한다.

시나리오

9. 시나리오는 적어도 다음을 둔다. 이름(예: `job-…`)과 대상, 내는 것, 근거 행, 받는 층의 기대(접점 10 / 해석기 / 모델 계층)를 README의 표에 적는다. 다른 메시지는 정상과 같다.

   | 상황 | 내는 것 | 근거 |
   |---|---|---|
   | busy | 시작에 `ok:false`, `error.code: "busy"` | HC-103·HC-218, 문서 04 §5 L71 |
   | 시작 응답 유실 | 시작을 받고 답 없이 0이 아닌 코드로 끝남. 따로 답 없이 EOF까지 기다림 | HC-099·HC-219 |
   | 시작 결과 불명(형태) | `ok:true`인데 `job_id` 없음. 따로 envelope 최상위의 겹친 키. 따로 결과 객체의 겹친 키. 따로 JSON-RPC 오류. 따로 envelope 없는 `isError` | HC-219, HC-196 ⑦, `interfaces.md` 4.10 |
   | 재연결 | 어느 job_id에도 active 다음 terminal의 고정 순서 | HC-097·HC-168 |
   | 완료 아닌 100 | 여러 번 조회해도 `progress: 100`, `phase: "reporting"`, active | HC-100 |
   | 위치 없음 | `current_tc`만 있고 `current_sequence` 없음 | HC-101·HC-221 |
   | 취소 뒤 다른 끝 | 취소는 `ok:true`이고, 조회는 `passed`로 끝남 | HC-098·HC-172 |
   | 취소 응답 유실 | 취소를 받고 답 없이 끝남 | HC-222 |
   | 빈 TC | terminal `passed`, 결과 요약의 `test_cases: []` | HC-113·HC-224 |
   | 보고 미완 | `reporting_complete: false`, `files`의 한 값의 `exists: false` | HC-121·HC-224 |
   | 결과 요약 없음 | 결과 요약에 `ok:false`(code `not_found`). 따로 `data: {}`(키 모두 없음) | HC-107·HC-223·HC-224 |
   | 모르는 상태 | 조회의 `status`가 자리표시 값 | HC-220, FB-2 |
   | 모르는 오류 code | 시작에 `ok:false`와 자리표시 code | HC-107·HC-218 |
   | job 없음 | 조회에 `ok:false`, `unknown_job`. 따로 `not_found` | HC-107·HC-220 |
   | 접근 거부 | 시작에 `ok:false`, `access_denied` | HC-107 |
   | job_id 어긋남 | 조회 `data.job_id`가 받은 값과 다름 | HC-220 |
   | 종료 코드 | terminal `failed`와 `exit_code: 17`(임의의 주입 값) | HC-111(뜻을 붙이지 않음)·HC-220 |
   | 실행 도구 없음 | `tools/list`가 검사 도구만 | HC-216 |
   | 시작 도구만 없음 | `tools/list`에 시작 도구가 없음 | HC-216 |
   | 모르는 필수 인자 | 시작 도구의 `required`에 자리표시 키 | HC-216·HC-217 |

   - 겹친 키 시나리오에서는 시험이 겹친 두 키가 같은 객체 안에 있음을 원문으로 확인한다(T029 r1 리뷰와 같다).
   - 한 시나리오는 실행마다 같은 바이트를 낸다(받은 요청의 id와 job_id만 들어간다).

대역 자신의 오류

10. 다음에 각각 정해진 JSON-RPC 오류로 답한다. 연결은 계속된다. 시험이 각 경우를 확인한다.
    - 모르는 실행 도구 인자(`properties` 밖의 키), 빠진 필수 인자, 문자열이 아닌 인자
    - `mode`가 `"mock"`이 아님 [결정 3]
    - `initialized` 전의 실행 도구 요청(T029의 규칙과 같다)
11. 오류 code와 메시지, 종료 코드는 README의 "대역 자신의 오류와 종료" 표에 더한다. hilbench의 것이라고 적지 않는다.

조회·검사의 기존 동작과 패키지

12. CLI 조회의 인자, 응답, 시나리오, 대역 표시가 바뀌지 않는다. 검사의 응답과 `mcp-*` 시나리오가 바뀌지 않는다.
    - 결정 1에 따른 정상의 도구 목록만 다르다.
    - T023·T024·T029·T030의 시험이 그 밖의 기대값을 바꾸지 않고 통과한다.
13. 대역의 일반 의존은 `serde_json` 하나다. 일반·build 의존에 워크스페이스 패키지가 없다. gate의 개발 전용 검사가 통과한다. 보고서에 `cargo tree --locked -p hbs_hilbench_double -e normal`의 출력을 붙인다.
14. 응답의 각 필드가 어느 HC 행에서 왔는지 알 수 있다(FX-3). 보고서에 가정 행 하나가 바뀔 때 고칠 곳의 예를 적는다(예: HC-220의 `exit_code` 이름).
15. README에 실행 도구 절이 있다. 다음이 들어간다.
    - 도구 넷의 `inputSchema`
    - 상태의 순서 표
    - 재연결의 규칙(고정 답, 상태를 이어받지 않음)
    - 결과 요약의 고정 값
    - 시나리오 표
    - 대역 자신의 오류
    - "파일을 쓰지 않는다"
    - "실제 hilbench가 아니며 대역 통과는 연동 완료가 아니다"(TS-10)

## 추측 금지

- 가정 대장에 없는 도구, 인자, 결과 키, 상태 값을 hilbench의 것처럼 만들지 않는다. 필요하면 구현하지 말고 보고서에 행을 제안한다.
- 다음을 정하지 않는다. 대역은 가정 행 하나의 모양과 시나리오의 순서를 따를 뿐이다.
  - 실제 hilbench의 상태가 어떤 순서와 속도로 나아가는지
  - mock이 실행하는 명령의 범위
  - 취소가 걸리는 시간
  - 결과 요약이 JSON인지(Q-56)
- 상태의 순서(결정 2)와 대역의 오류 code·종료 코드를 hilbench의 동작이라고 적지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T037-double-job\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T037-double-job\brief.md`
- 보고서에 다음을 적는다.
  - 시나리오 목록
  - 상태의 순서 표
  - 응답 표의 위치
  - 가정 행을 바꿀 때 고칠 줄의 예
  - 바뀐 기존 기대값(결정 1)
  - 프로세스 수와 시험 시간
  - `cargo tree` 출력
- 창의 마지막 줄: `REPORT T037 r1 <커밋> gate=PASS|FAIL`

---

## 매니저가 정해야 하는 것

(배분 전에 이 절은 지운다.)

1. **정상 시나리오의 도구 목록.**
   - (가) 권고. 검사 도구와 실행 도구 넷을 모두 알린다.
     - 설정 1에 기본 대역(`hbs_hilbench_double.exe`)을 넣고 앱을 개발할 때 실행 패널도 쓸 수 있다.
     - T029 결정 2의 이유(인자와 결과가 가정 대장에 없음)는 HC-215~HC-224로 풀렸다.
     - 대가로, 정상의 도구가 하나라고 단정하는 기존 시험(T029, T030)의 기대값이 바뀐다. 같은 패키지이고 같은 담당이다. 보고서에 전과 후를 적게 했다.
   - (나) 정상은 그대로 검사 도구 하나이고, 실행 도구는 `job-…` 시나리오에서만 알린다. 기존 기대값은 그대로지만, 기본 대역으로는 실행을 확인할 수 없다.
2. **상태가 나아가는 방식.**
   - (가) 권고. 한 프로세스 안에서 조회 호출마다 시나리오의 상태 열을 하나씩 나아간다. 마지막 상태에서 멈춘다. 취소 호출은 그 열을 취소 쪽으로 바꾼다. 시계와 sleep이 없고 결정적이다.
   - (나) 조회는 늘 같은 답이다. 시나리오마다 한 상태만 보인다. 진행이 바뀌는 모습과 취소 뒤의 변화를 끝에서 끝까지 볼 수 없다.
3. **`mode`의 검사.**
   - (가) 권고. `"mock"`이 아니면 대역 자신의 오류(`-32602`)다. Studio가 mock만 보내는지(HB-3, M6 결정 6)를 계약 시험에서 드러낸다.
   - (나) 값을 보지 않는다. T029 결정 5(`path`를 해석하지 않음)와 같은 태도다. 해석기의 잘못된 `mode`가 가려진다.
4. **담당과 시점.**
   - 담당은 dev-b다. 기준은 T030이 병합되고 HC-215~HC-225가 들어간 main이다(같은 패키지라 T030 다음이다).
   - T036(dev-a)과는 경로가 겹치지 않아 동시에 진행한다. 단, T036이 결정 5에 따라 대역 시험의 호출 자리를 맞추면 이 작업과 같은 파일을 만질 수 있다. 늦게 병합하는 쪽이 맞춘다.
   - 리뷰는 reviewer-hbstudio-2다.
