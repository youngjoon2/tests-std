# T037 r1 리뷰
- task: T037-double-job | round: 1 | reviewed_commit: 2439bd6c9df1aca8f9d93a34288bcf6afcb40aa5
- main_at_review: 960a4566dfd43ad7cdc6278a8d52fc1c4edeaccd | merge_tree: f25b946d33d79fe4121285f6e65813b9a3368a51 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS (경미 2)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 대상: 기준 70fb979 위의 커밋 하나(2439bd6). 지시서는 reviewer-hbstudio-1의 초안이다.
- main은 리뷰 중에 faa48fe로 움직였다(T040 병합과 품질 규칙 TS-11·TS-12의 문서 커밋. 대역 패키지와 겹치지 않음). 시험 병합과 gate는 이미 960a456 위에서 했으므로 매니저의 안내대로 그 위에서 판정한다. 다만 결함 F2는 faa48fe에 들어온 TS-12에 비추어 적었다.

대역의 계약이다. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다. 시작 전 여유 commit은 8.2 GiB였다.
   - `switch --detach 960a456`, `merge --no-ff --no-edit 2439bd6`. 충돌은 없다. 시험 병합 커밋은 `ccad216`, 트리는 `f25b946d`다.
   - gate는 main의 사본으로 돌렸다(`-ChangeBase 960a456…`). 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`을 먼저 돌렸고 `hbstudio env OK`가 나왔다.
   - 실행 맥락은 PowerShell 직접 실행이다(High 무결성, 백업·복원 권한 Disabled).
   - 결과: PASS, exit 0. 통과한 시험은 443개다. 시간은 09:16:51~09:18:44(113초)다.
   - 대역 패키지의 시험 시간(gate 안): `main` 0.02초(3개), `cli` 22.03초, `contract` 9.59초, `inspect_contract` 4.89초, 새 `job` 3.97초(5개), `mcp` 6.22초. 합은 46.72초다.
   - 끝난 뒤 이 worktree 아래 실행 파일인 프로세스는 0개였다.
2. **바뀐 경로**: 8개(+1470 −14). 모두 `crates/hbs_hilbench_double/` 안이다. 매니페스트와 lock은 바뀌지 않았다.
3. **구현을 읽기 전에 문서에서 계산한 기대값**
   - 근거: HC-215~HC-224, 문서 04 §5 L66~L80, 문서 05 §5 L68~L76, 지시서의 결정과 수용 기준.
   - 도구: 정상 목록은 검사 도구 다음에 실행 도구 넷이다. 시작은 `script`·`mode`·`bench_config`·`elf_path`·`report`(문자열)와 `required: ["script","mode"]`이고, 나머지 셋은 `job_id`(문자열)와 `required: ["job_id"]`다.
   - 시작: text 원소 하나의 envelope, `ok:true`, `data`의 `job_id`(문자열)와 `status:"queued"`(HC-218).
   - 조회: `status`는 필수. `job_id`는 받은 값 그대로, terminal이면 정수 `exit_code`(HC-220). running이면 진행 키(HC-221). 100이나 `reporting`이어도 active(HC-100).
   - 취소: `ok:true`는 접수일 뿐이다. 끝은 조회의 terminal로만 본다(HC-222·HC-172).
   - 결과 요약: `data`의 `run.passed`, `test_cases`, `command_results`, `reporting_complete`, `warnings`, `files.*.exists`(HC-224). 모두 선택이다.
   - 대역의 출력은 이 기대와 모두 맞는다. README의 상태 표와 결과 요약의 고정 값이 그대로 코드(`src/job.rs`)에 있다.
4. **해석기를 따라 만든 흔적이 없는가**(물은 것 1)
   - 대역의 `src/`와 새 시험 `tests/job.rs`에 `hbs_hilbench`나 `hbs_rpc`의 사용이 없다(검색). 일반 의존은 그대로 `serde_json` 하나다.
   - 해석기의 fixture(`crates/hbs_hilbench/fixtures/job-*.json`)와 값이 다르다.
     - 대역: `placeholder-job-id`, 속성 schema `{"type":"string"}`, `sequence` 11·12, `current_tc` `"007"`
     - 해석기 fixture: `FAKE-ONLY 한글 "job"`, 속성 schema `{}`, `sequence` 42, `current_tc` `" 001 "`
   - 같은 것은 가정 행에서 나오는 키 이름과 도구 이름뿐이다.
5. **상태와 파일**(물은 것 2)
   - 상태는 `Job` 구조체(프로세스 메모리)에만 있다. 유효한 조회 호출이 칸을 하나씩 나아가고 2에서 멈춘다. 취소 호출은 취소 쪽 열로 바꾼다.
   - job ID로 찾는 표가 없다. 새 프로세스는 어떤 ID의 조회에도 시나리오의 열을 처음부터 낸다. 그래서 재연결은 상태를 이어받지 않은 고정 답이다.
   - `src/`에 `std::fs`, 시계(`SystemTime`, `Instant`), `sleep`, `env::var`가 없다(검색).
   - 새 시험은 대역이 자기 폴더에 아무것도 만들지 않았음을 매번 확인한다(`finish`가 폴더 안의 항목 수가 1, 곧 복사한 실행 파일뿐임을 단정).
6. **기존 기대값을 바꾼 자리**(물은 것 3)
   - `tests/inspect_contract.rs`: 정상 행의 도구 수가 1에서 5가 됐다. 시작·조회·취소가 `Err(ToolAbsent)`에서 `is_ok()`가 됐다.
   - `tests/mcp.rs`: 정상 목록의 도구 수가 1에서 5가 됐다.
   - 셋 모두 결정 1의 범위다. 그 밖의 diff는 주석뿐이다.
   - 목록 함수는 이름이 `mcp-`로 시작하지 않는 시나리오에만 실행 도구를 더한다. 그래서 `mcp-*`의 목록 바이트는 그대로다. T030 r3의 `mcp-no-tools` 확인(경계, ping, 수신 확인)도 그대로이고, gate에서 계약 시험이 통과했다.
7. **목록에 없는 실행 도구의 호출**(탐침 P1. F1)
   - 대역 실행 파일을 네 시나리오 이름의 사본으로 띄웠다(review worktree의 `target` 아래 임시 폴더. 끝나고 지웠다).
   - 보낸 것: `initialize`, `notifications/initialized`, `tools/list`, 그리고 `hilbench_start_run` 호출(`{"script":"C:/w/a.csv","mode":"mock"}`).
   - 결과는 표와 같다.

     | 시나리오 | 목록의 `hilbench_` 도구 수 | 시작 호출의 답 |
     |---|---|---|
     | `job-no-tools` | 1(검사만) | `ok:true`, `job_id:"placeholder-job-id"`, `status:"queued"` |
     | `job-no-start` | 4(검사, 조회, 취소, 요약) | 같다 |
     | `mcp-no-tools` | 0 | 같다 |
     | `mcp-busy` | 1(검사만) | 같다 |

   - 끝난 뒤 남은 프로세스는 0개였다.
8. **변이**: 아래 "변이" 절. 한 번에 cargo 하나.
9. **실행 맥락(WU-10)**: 바뀐 제품 쪽 코드(대역의 `src/`)는 파일을 열거나 쓰지 않는다. 새 시험의 폴더 만들기와 지우기는 T029·T030의 시험과 같은 방식이다. 그래도 백업 권한이 켜진 맥락(Git Bash를 거쳐 띄운 PowerShell. `whoami /priv`의 SeBackupPrivilege가 "사용")에서 `job`과 `inspect_contract`를 한 번 더 돌렸다. 결과는 PowerShell 직접 실행과 같다(5개, 2개 통과, exit 0). 남은 `target\JOB …` 폴더는 0개다.

## 변이

대역의 `src/job.rs`를 가정 행이나 README와 다르게 바꾸고 `cargo test -j 4 --locked --no-fail-fast -p hbs_hilbench_double --test job`을 돌렸다. 모든 변이는 커밋하지 않았고, 각 실행 뒤 원래 파일로 되돌렸다.

| # | 바꾼 것 | 결과 |
|---|---|---|
| J1 | 시작의 `status`를 `queued`에서 `running`으로 | 잡힘(4개 실패) |
| J2 | 조회가 받은 `job_id`를 되돌려 주지 않고 고정 값을 냄 | 잡힘(정상, 재연결) |
| J3 | 100·`reporting` 단계를 건너뜀 | 잡힘 |
| J4 | 취소가 취소 쪽 열로 바꾸지 않음 | 잡힘 |
| J5 | terminal 전에도 결과 요약을 냄 | 잡힘 |
| J6 | `mode`가 `"mock"`이 아니어도 받음 | 잡힘 |
| J7 | 모르는 인자 키를 받음 | 잡힘 |
| J8 | 한 프로세스의 두 번째 시작을 받음 | 잡힘 |
| J10 | `job-no-location`에도 `current_sequence`를 냄 | 잡힘 |
| J11 | `job-start-duplicate-envelope`의 겹친 `ok`를 하나로 | 잡힘 |
| J12 | `job-report-incomplete`의 `reporting_complete`를 참으로 | 잡힘 |
| J13 | `job-exit-code`의 `exit_code` 17을 0으로 | 잡힘 |
| J14 | terminal 응답에 `progress`를 더함 | 잡힘(4개 실패) |
| J15 | `job-reconnect`의 terminal을 한 단계 늦춤 | 잡힘(재연결) |
| J16 | 조회에 답하지 않음(시험 쪽 상한의 탐침) | 잡힘. 11.32초에 `bounded MCP response, without sleep or polling: Timeout`(`tests/job.rs` 116행)으로 실패 |
| J17 | `job-unknown-job`이 `ok:false` 대신 정상 스냅샷을 냄 | 잡힘 |

16개 모두 실패로 잡혔다. 모든 변이 뒤에 이 worktree 아래 프로세스와 `target\JOB …` 폴더는 0개였다. 끝난 뒤 worktree는 깨끗하다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 도구 목록 | 충족 | `job::tools()`와 README 표가 지시서의 `inputSchema`와 같다. 바뀐 기존 기대 셋은 "수행한 검증" 6 |
| 2 시작 | 충족 | text 원소 하나의 envelope, `ok:true`, `job_id`와 `queued`. `script`·선택 값은 답을 바꾸지 않는다(bin 단위 시험 `job_transcripts_repeat_bytes_and_ignore_opaque_start_values`). J1 |
| 3 두 번째 시작 | 충족 | README: 첫 job이 terminal이어도 `busy`. J8 |
| 4 조회의 `data` | 충족 | 받은 `job_id`를 바이트 그대로 되돌린다. terminal이면 정수 `exit_code`. J2·J13 |
| 5 상태의 순서 | 충족 | README의 상태 표와 `Job::get`이 같다. J3·J14 |
| 6 재연결 | 충족 | 두 프로세스 시험. B는 A의 상태를 이어받지 않는다. J15 |
| 7 취소 | 충족 | `ok:true`, `data:{}`. 뒤의 조회는 `cancelling` → `cancelled`. 되풀이 취소는 되감지 않는다. J4 |
| 8 결과 요약 | 충족 | HC-224의 키. terminal 전에는 `placeholder-job-not-terminal`. J5·J12 |
| 9 시나리오 | 충족 | README 표 27개가 지시서 표의 20개 상황(따로 둔 것 포함)을 모두 담는다. 겹친 키 둘은 원문에서 같은 객체의 직접 멤버로 확인한다. J10·J11·J17 |
| 10 대역 자신의 오류 | 충족 | 객체 아님·모르는 키·빠진 필수 키·문자열 아님·mock 아님이 `-32602`. initialized 전은 `-32002`. 연결은 이어진다. J6·J7 |
| 11 README의 오류 표 | 충족 | 대역의 계약으로 적었고 hilbench의 것이라고 하지 않는다 |
| 12 기존 동작 | 충족(경미 F1) | CLI와 검사의 응답, `mcp-*`의 목록 바이트, T023·T024·T029·T030의 시험이 그대로다. 다만 `mcp-*`에서 실행 도구를 부르면 T037 전의 `-32602`가 아니라 정상 답이 나온다(F1) |
| 13 의존 | 충족 | 매니페스트와 lock이 그대로다. gate의 개발 전용 검사 PASS |
| 14 HC 추적 | 충족 | `src/job.rs`의 필드 묶음마다 HC 주석, README "실행 응답의 출처" 표, `exit_code` 이름 변경 예 |
| 15 README의 실행 도구 절 | 충족 | 도구 넷의 `inputSchema`, 상태 표, 재연결 규칙, 결과 요약의 고정 값, 시나리오 표, 오류, "파일을 쓰지 않는다", TS-10 문장 |
| 그 밖의 제약: 시험이 끝없이 기다리지 않음 | 충족 | 모든 줄 기다림에 10초 `recv_timeout`. J16이 11.32초에 실패하고 프로세스와 폴더가 남지 않았다 |

## 매니저가 물은 것

1. **가정 행에서 손으로 옮겼는가**: 그렇다. 문서에서 따로 계산한 기대와 대역의 출력이 모두 맞는다("수행한 검증" 3). 해석기의 소스·타입·fixture를 쓰거나 따라 만든 흔적은 없다("수행한 검증" 4).
2. **상태와 파일**: 상태는 조회와 취소 호출로만 나아간다. 시계와 sleep이 없다. 재연결은 시나리오의 고정 답이다. 파일을 쓰지 않는다("수행한 검증" 5).
3. **바꾼 기존 기대값**: 셋 모두 결정 1의 범위다. 그 밖의 기존 기대는 그대로다. T030 r3의 `mcp-no-tools` 확인도 그대로 돈다("수행한 검증" 6).
4. **mode와 인자의 오류**: 모두 `-32602 "Invalid job arguments"`이고, README의 "대역 자신의 오류와 종료" 표에 대역의 계약으로 있다. hilbench의 것이라고 하지 않는다. 다섯 경우가 같은 code와 message다(관찰 2).
5. **결과 요약이 "통과"로 읽히지 않는가**
   - README가 `run.passed`를 "terminal 종류와 무관한 고정 값"이라고 적고, "이것만 보고 취소·빈 TC·누락 결과를 PASS로 만들면 안 된다"(HC-112·HC-113)고 적는다.
   - `job-empty-tc`와 `job-report-incomplete`는 `run.passed:true`를 둔 채 `test_cases:[]`나 `reporting_complete:false`만 바꾼다. 판정 원문과 다른 확인이 어긋나는 입력이라 R7에 쓸모가 있다.
   - `job-summary-empty`(`data:{}`)와 `job-summary-not-found`(`ok:false`)는 따로다.
6. **시험 쪽 상한, 남는 것, 시간**
   - 새 시험의 줄 기다림에는 모두 10초 상한이 있다. 대역이 답하지 않으면 실패로 끝나고 프로세스를 남기지 않는다(J16). TS-11과 맞는다.
   - 시험 시간은 이 리뷰의 gate에서 `job` 3.97초, 패키지 합 46.72초다.
   - 프로세스 수는 새 시험 파일이 30개다(주입 26, 재연결 2, 정상 2. 코드로 셌다).
   - 폴더 이름은 TS-12에 어긋난다(F2).
7. **주입 시나리오가 표를 덮는가**: 덮는다. M6 나눔 2절의 여덟 줄과 지시서 표의 스무 줄이 모두 시나리오로 있다. 두 표에 없지만 계약 시험 3(R7)에서 쓸 만한 상황은 관찰 1에 적었다.

## 결함

F1 [경미] `crates/hbs_hilbench_double/src/mcp.rs`의 `call` 첫 갈래(이름이 실행 도구 넷 가운데 하나이면 시나리오와 목록에 상관없이 `job.call`로 보낸다)
- 어긴 요구
  - 대역 자신의 계약: README "대역 자신의 오류와 종료" 표의 "모르는 도구 → `-32602`".
  - 수용 기준 12: "`mcp-*` 시나리오가 바뀌지 않는다. 결정 1에 따른 정상의 도구 목록만 다르다." T037 전에는 `mcp-*`에서 실행 도구를 부르면 `-32602 "Unknown tool"`이었다.
  - MCP 2025-11-25 tools의 오류 처리: 목록에 없는 도구의 호출은 프로토콜 오류(JSON-RPC 오류)다.
- 실패 방식
  - 탐침 P1("수행한 검증" 7): 목록이 시작 도구를 알리지 않는 네 시나리오(`job-no-tools`, `job-no-start`, `mcp-no-tools`, `mcp-busy`)에서 `hilbench_start_run`을 부르면, 모두 `ok:true`, `job_id:"placeholder-job-id"`, `status:"queued"`로 시작된다.
  - 그래서 `job-no-tools`·`job-no-start`는 HC-216의 "도구가 목록에 없음"을 목록에서만 보이고, 호출에서는 도구가 있는 것처럼 답한다.
  - 클라이언트가 목록에 없는 도구를 부르는 회귀(HC-216 위반)가 생겨도, 대역은 오류 대신 시작된 job을 준다. R7은 그 회귀를 서버의 답으로는 볼 수 없다.
  - 지금은 이 길을 타는 시험이나 클라이언트가 없다. T036의 해석기는 도구가 없으면 보내기 전에 거절한다. 그래서 경미로 둔다.

F2 [경미] `crates/hbs_hilbench_double/tests/job.rs` 39~45행(`Peer::new`가 `target\JOB 대역 시험 <pid> <번호>`를 `fs::create_dir`로 배타적으로 만들고, 실패하면 panic)
- 어긴 요구: `quality-rules.md` TS-12(faa48fe에 들어옴): "다른 시험이나 이전 실행이 남긴 폴더와 이름이 겹쳐도 시험이 그것 때문에 실패하지 않고, 그 폴더를 열거나 덮거나 지우지 않는다."
- 실패 방식
  - 이름이 프로세스 ID와 번호뿐이다. T040 r1 F1과 같은 꼴이다.
  - Drop이 성공과 실패 모두에서 그 폴더를 지우므로 보통은 남지 않는다.
  - 시험 프로세스가 강제로 끝나면(리뷰어 실행기의 상한으로 트리를 끝낼 때, 정리 중 다시 panic해 abort될 때) 폴더가 남는다. 그 뒤 같은 ID가 다시 쓰이면 `create own target directory` panic으로, 동작과 무관하게 시험이 실패한다.
  - 겹침이 생기려면 강제로 끝난 이전 실행이 있어야 하므로 경미로 둔다. 이 작업의 지시서는 TS-12보다 먼저 쓰였다.

## 관찰(결함 아님)

1. **계약 시험 3(R7)의 재료: 두 표에 없는 상황**(물은 것 7)
   - 시작의 `isError:true`와 형태가 맞는 `ok:false` envelope(HC-219: 시작되지 않음), `isError:true`와 `ok:true` envelope(HC-219: 결과 불명). 194c6f1이 HC-219에 더한 문장의 두 갈래다.
   - 조회·취소·요약의 JSON-RPC 오류와 응답 없이 끝남. 지금은 시작(`job-start-rpc-error`, `-exit`, `-silent`)과 취소(`job-cancel-exit`)에만 있다. 재연결 뒤의 조회가 응답 없이 끝나는 경우(HC-097)도 없다.
   - 조회 `data`의 형태 오류: `status`가 없거나 문자열이 아님, `exit_code`가 정수가 아님, `progress`가 숫자가 아님, 알려진 키의 `null`, `data` 안의 겹친 키, 모르는 `data` 키(HC-220 "그 밖의 키는 원문으로").
   - 결과 요약 `data`의 형태 오류: `run.passed`가 참·거짓이 아님, `test_cases`가 배열이 아님, `files`의 값에 `exists`가 없음.
   - 취소의 `ok:false`(예: `unknown_job`)와 조회의 다른 `ok:false` code(찾지 못함이 아닌 것).
   - 조회·취소·요약 도구 하나씩의 부재와 schema 문제. 지금은 시작 도구에만 있다(`job-no-start`, `job-extra-required`).
   - terminal `error`. 대역이 내는 terminal은 `passed`, `failed`, `cancelled`뿐이다(HC-096의 넷 가운데 셋).
   - 조회의 `queued`. 대역의 조회는 `queued`를 내지 않는다.
2. **인자 오류가 모두 같은 글자다**: 다섯 경우(객체 아님, 모르는 키, 빠진 필수 키, 문자열 아님, mock 아님)가 모두 `-32602 "Invalid job arguments"`다. 지시서 결정 3의 목적(Studio가 mock만 보내는지 R7에서 드러냄)은 이 code로도 볼 수 있다. 다만 R7이 "mock이 아니어서 거절됨"과 다른 인자 오류를 대역의 답으로는 가를 수 없다.
3. **이미 있던 같은 꼴(이 작업의 변경 아님)**: T030의 `tests/inspect_contract.rs`는 `target\검사 계약 시험 <pid> <번호>`를 `create_dir_all`로 만든다. 그 이름이 이미 있으면 그 폴더를 그대로 쓰고(실행 파일을 덮어 복사하고 CSV를 쓴다), 끝에서 폴더째 지운다. TS-12의 "열거나 덮거나 지우지 않는다"와 어긋난다. 같은 패키지의 R7에서 함께 볼 자리다.
4. **고정 값의 읽기**: 취소로 끝난 job의 terminal 조회도 `exit_code:0`이고, 그 job의 결과 요약도 `run.passed:true`다. README가 둘 다 뜻을 붙이지 않는 주입 값이라고 적었다. 받는 쪽이 terminal 종류, 종료 코드, 판정 원문을 섞지 않는지 R7이 볼 수 있는 입력이다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- 실제 hilbench가 필요한 것 전부다: 도구 이름과 schema(Q-09·Q-55), 상태의 실제 순서와 속도(Q-29), 취소의 끝(Q-31), 결과 요약이 JSON인지(Q-56), 오류 code 목록(Q-33). 이 PC에 설치본이 없다. 대역 통과는 연동 완료가 아니다(TS-10).
- 해석기(T036)로 이 대역을 끝에서 끝까지 확인하는 것. 계약 시험 3(R7)의 범위다.

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review-2 -Brief D:\hbstudio-wt\coord\tasks\T037-double-job\brief.md -ChangeBase 960a4566dfd43ad7cdc6278a8d52fc1c4edeaccd`이고, 시간은 09:16:51~09:18:44(113초)다. 시험 줄은 줄였다(모두 ok).

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2
[gate] START inputs
> git merge-base --is-ancestor 70fb9791845515d345a55ebdd91e8ffe1ab4dd86 HEAD
> git merge-base --is-ancestor 960a4566dfd43ad7cdc6278a8d52fc1c4edeaccd HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T037-double-job\brief.md; change-base=960a4566dfd43ad7cdc6278a8d52fc1c4edeaccd
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
[gate] START tests
…
     Running tests\job.rs (target\debug\deps\job-edcb880b48ca216b.exe)
running 5 tests
test duplicate_oracle_counts_only_direct_members_in_the_same_object ... ok
test normal_lifecycle_has_strict_inputs_opaque_ids_and_terminal_summary ... ok
test normal_cancel_has_an_active_transition_and_does_not_reset_when_repeated ... ok
test reconnect_uses_a_fresh_fixed_sequence_without_shared_state_or_files ... ok
test each_job_injection_has_one_process_and_keeps_other_messages_normal ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.97s
     Running tests\mcp.rs (target\debug\deps\mcp-4e87d96c223d8116.exe)
…
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-b83d9440061148b4b5432e7b4c938b15.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```
