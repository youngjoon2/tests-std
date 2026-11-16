# T036 r2 리뷰
- task: T036-hilbench-job | round: 2 | reviewed_commit: a90ed881ff3e3a9efafe803e55697aded323c043
- main_at_review: 383aeb410d6bea633a0fe718c17e7aa5ac36fd98 | merge_tree: c2cde973e266055b4a5b609966d9178cece80960 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS (결함 없음)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 대상: 기준 7c0d317부터 a90ed88까지의 전체(커밋 5853efe, a90ed88). r1은 지시서의 형식 오류로 막힘이었고 리뷰하지 않았다. 지시서는 `brief-v2.md`이고 gate도 그 파일로 돌렸다.
- main은 리뷰 중에 ee78cee로 움직였다(T032 병합과 문서 커밋. 겹치는 경로 없음). 매니저의 안내대로 383aeb4 위에서 판정한다.

연동 미검증. 실제 hilbench로 확인한 것이 아니다(TS-10).

## 수행한 검증

1. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `383aeb410d6bea633a0fe718c17e7aa5ac36fd98`(요청을 받은 때의 main).
   - 2~4단계: `switch --detach 383aeb4` → `merge --no-ff --no-edit a90ed88` 충돌 없음. 시험 병합 커밋은 `82ca69be1c1d25954f2afa6ae996f624e45df3b6`, `HEAD^{tree}`는 `c2cde973e266055b4a5b609966d9178cece80960`다.
   - 5단계: 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 돌린 뒤 main의 gate를 돌렸다.
     - 인자: `-Tree $wt -Brief …\T036-hilbench-job\brief-v2.md -ChangeBase 383aeb4…`
     - 결과: PASS, exit 0. 통과한 시험은 355개다(개발자 보고와 같다). gate 전체는 170초(07:30:50~07:33:41)였다. 시작 전 여유 commit은 13.0 GiB였다.
     - `hbs_hilbench` 시험 시간: lib 16개 10.33초(T027 때 1.74초), `inspect_decode.rs` 9개 0.19초, `job_decode.rs` 7개 0.46초.
   - **실행 맥락**(`reviewer.md` 3절)
     - gate와 변이는 PowerShell 도구에서 직접 돌렸다. 이 세션의 토큰은 High 무결성이고 SeBackupPrivilege·SeRestorePrivilege는 Disabled다(`whoami /priv`).
     - 백업 권한이 켜진 맥락(Git Bash 경로)의 재실행은 하지 않았다. 해당하지 않기 때문이다. 이 작업의 제품 코드는 파일을 열고 쓰고 지우지 않는다. 경로 판정은 글자 비교이고 IO는 접점 10의 파이프뿐이다. 파일을 만드는 것은 시험의 가짜 서버(수신 기록)뿐이다.
   - 6단계: `git diff --stat 383aeb4...a90ed88` → 17개 경로, +2359 −357. 모두 `crates/hbs_hilbench/**`와 `docs/interfaces/hbs_hilbench.md` 안이다(gate `Paths: 17 changed paths authorized`). 매니페스트와 lock은 바뀌지 않았다. 일반 의존 `futures`는 쓰지 않았다(허용만 됐다).

2. **구현을 읽기 전에 가정 행(HC-096~HC-101, HC-169, HC-172, HC-215~HC-222)에서 정한 기대값과 대조**

   | 대상 | 기대(행) | 구현 |
   |---|---|---|
   | 시작 인자 | `script`(작업 폴더 안의 절대 경로, 역슬래시만 `/`), `mode:"mock"`. 선택 셋은 준 것만, properties에 있을 때만 (HC-217) | 같다. `MockRun`에 mode 칸이 없고 `MODE`는 `MOCK`과만 실린다(`wire.rs` 967행) |
   | 시작 결과 | ① `ok:true` + `job_id`·`status` 문자열 → 시작됨 ② 형태가 맞는 `ok:false` → 시작되지 않음 ③ 그 밖 → 결과 불명 (HC-218·HC-219) | 같다. 결과 불명은 JobFailure의 세 갈래(Invalid, ToolFailure, Mcp)로 원인이 남는다 |
   | 상태 | active 셋, terminal 넷, 그 밖은 둘 다 아님 (HC-096·HC-220) | `JobState::Unknown`은 `is_active`도 `is_terminal`도 거짓이다. 빈 문자열도 Unknown이다 |
   | 종료 코드 | 정수 원문, bench 뜻·PASS 없음, terminal이 아니면 끝난 값이 아님 (HC-220) | `observed_exit_code`는 토큰 그대로다. `terminal_exit_code()`는 terminal일 때만 준다 |
   | 진행 | progress 숫자 원문, phase 원문, sequence는 위치가 아님, 위치는 `current_tc`·`current_sequence` 둘 다 있을 때만 (HC-100·HC-101·HC-221) | 같다. sequence는 타입을 가정하지 않는 원문이고 `row_reference()`에 들어가지 않는다 |
   | 조회 | `job_id` 다르면 형태 오류, `unknown_job`·`not_found`는 찾지 못함 (HC-220) | 같다(`JobIdMismatch`, `NotFound`) |
   | 취소 | `ok:true`는 수락일 뿐, 응답 없음은 취소 요청의 결과 불명 (HC-222) | `Accepted`는 job 상태를 만들지 않는다. `CancelOutcome::Unknown`은 `StartOutcome::Unknown`과 다른 타입이다 |

3. **변이 시험**
   - 방법
     - 원문에 한 번만 나오는 자리를 바꾼 뒤 `cargo test -j 4 --locked --no-fail-fast -p hbs_hilbench --lib --test job_decode --test inspect_decode`를 돌렸다.
     - 변이마다 원래대로 되돌렸고, cargo는 한 번에 하나만 돌렸다.
     - 변이가 시험을 끝나지 않게 만들 경우에 대비해 300초 상한을 두고, 넘으면 이 실행기가 띄운 cargo 트리만 PID로 끝내게 했다. 실제로 넘은 변이는 없었다.
   - 결과: **23개 모두 잡혔다.**

   | # | 변이 | 잡은 시험 |
   |---|---|---|
   | M01 | job 도구의 `isError`를 무시(isError+ok:true가 시작됨이 됨) | `start_failure_records…`, `three_start_outcomes…`, `query_rejection…` |
   | M02 | isError + 형태가 맞는 ok:false를 결과 불명으로 | `three_start_outcomes…` |
   | M04 | 모르는 status를 running으로 | `three_start_outcomes…`, `states_progress…` |
   | M05 | 종료 코드를 terminal이 아니어도 terminal 값으로 | `states_progress…` |
   | M06 | 위치 키 하나만 있어도 위치를 냄 | `location_spelling…` |
   | M08 | 기록 순번 `sequence`를 위치로 대신 씀 | `location_spelling…` |
   | M09 | `unknown_job`·`not_found`를 찾지 못함으로 보지 않음 | `query_rejection…` |
   | M10 | 응답 없는 취소를 거절로 | `query_rejection…`, `carrier_envelope…` |
   | M11 | 검사 도구가 없으면 준비 전체가 실패 | `tool_checks…`, `unavailable_features…` |
   | M12 | 모든 기능이 불가이면 stdin을 닫음 | `unavailable_features…` |
   | M13 | properties에 없는 선택 인자를 그대로 보냄 | `start_preflight…` |
   | M14 | 주지 않은 required를 놓침 | `start_preflight…` |
   | M15 | 상대 경로의 bench_config·elf_path를 받음 | `start_preflight…` |
   | M16a | COM·LPT 뒤 위첨자를 예약 이름에서 뺌 | `start_preflight…` |
   | M16b | 확장자가 붙은 예약 이름을 받음 | `start_preflight…` |
   | M16c | 점 앞의 공백을 지우지 않음(`NUL .csv`를 받음) | `start_preflight…` |
   | M17 | 과한 거절: `COM1x`·`LPT1x`도 예약으로 | `start_preflight…`(`COM10`·`LPT10`이 받아져야 함) |
   | M18 | 돌아온 job_id가 달라도 받음 | `query_rejection…` |
   | M19 | 보내는 job_id를 trim | `shared_session…`, `saved_ids_reconnect…` |
   | M20 | F1: content 원소가 여럿이면 첫 원소를 씀 | `two_valid_text_envelopes…`, `carrier_envelope…` |
   | M21 | F3: `ExpectedStringOrObject`를 `ExpectedObject`로 | `two_valid_text_envelopes…` |
   | M22 | 시작이 script의 작업 폴더 판정을 건너뜀 | `start_preflight…` |
   | M23 | progress에 숫자가 아닌 JSON을 받음 | `carrier_envelope…` |

4. **연동 문자열(매니저가 물은 6)**
   - 찾은 문자열(제품 소스, 시험 파일 제외)
     - 도구 이름 셋
     - 인자 키: `script`, `mode`, `bench_config`, `elf_path`, `report`, `job_id`
     - 결과 키: `exit_code`, `progress`, `phase`, `current_tc`, `current_sequence`
     - 상태 값과 `mock`
     - 오류 code: `busy`, `unknown_job`, `not_found`
   - 모두 문자열로는 `wire.rs`에만 있다.
   - `job.rs`에 걸린 것은 공개 필드 이름(`bench_config`, `current_tc` 등)이다. 연동 문자열이 아니다.
   - 폐기한 이름(`InspectSession`, `InspectReady`, `InspectRequest`, `InspectUnavailable`, `PathArgumentAbsent`)은 코드와 문서 어디에도 남지 않았다.

5. **예약 장치 이름(F2)의 근거 대조**
   - Microsoft Learn "Naming Files, Paths, and Namespaces"를 오늘 받아 원문과 견줬다. 원문의 목록은 CON, PRN, AUX, NUL, COM1~COM9, COM¹·²·³, LPT1~LPT9, LPT¹·²·³이고 "these names followed immediately by an extension"도 피하라고 한다(예 `NUL.txt`, `NUL.tar.gz`).
   - 구현의 목록과 같다. COM0·LPT0은 원문에 없고 구현도 받는다.
   - 과한 거절은 시험이 막는다. `COM0`, `COM10`, `LPT0`, `LPT10`, `nul-file.csv`, `null.csv`가 "안"이다(M17이 잡힌다). 코드 읽기로는 `CONFIG.csv`, `icon.csv`, `CON1.csv`, `aux_test.csv`도 받는다(줄기 전체가 예약 이름일 때만 거절).
   - 남는 보수적 거절은 관찰 3.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 같은 연결 | 충족 | `shared_session…`: 한 가짜 서버에 검사·시작·조회·취소. initialize·tools/list 한 번, 요청마다 ping 답 |
| 2 기능별 도구 확인 | 충족 | `unavailable_features…`·`feature_schemas…`: 검사 없음(job 됨), 시작 없음(조회 됨), 넷 모두 없음(준비 성공, stdin 유지를 목록 뒤 ping 답으로 증명), 이름·모호·properties·required·겹친 키. 초기화 실패는 stdin이 닫힌 것을 종료 사건으로 확인한다. M11·M12가 잡힌다 |
| 3 시작 인자 | 충족 | 받은 `arguments` 원문이 `script`, `mode:"mock"`, 준 선택 셋 그대로다. 선택이 없으면 둘뿐이다 |
| 4 보내기 전의 오류 | 충족 | `start_preflight…`: 준비 전, 상대·밖·폴더 자체 script, 상대 bench_config·elf_path, properties 없는 선택 셋, 빠진 required. 송신 0. M13~M15·M22가 잡힌다 |
| 5 시작의 세 갈래 | 충족 | 해석 시험과 연결 시험 아홉 갈래(EOF, 무응답, JSON-RPC 거절, job_id 없음, envelope·결과 겹친 키, envelope 없는 isError, busy, 모르는 code). 요청 기록(입력, 송신 script, 작업 폴더, 인자 원문)과 받은 원문이 붙는다. M01·M02가 잡힌다 |
| 6 한 번만 | 충족 | 매니저가 물은 1 |
| 7 조회 | 충족 | 상태 일곱과 Unknown, 종료 코드 원문, 찾지 못함, envelope·도구·MCP·형태 오류, job_id 불일치. M04·M05·M09·M18이 잡힌다 |
| 8 진행 | 충족 | running + progress 100 + reporting은 terminal이 아니다. 진행 키 없는 passed는 모두 None이다. sequence는 위치가 아니다. M06·M08·M23이 잡힌다 |
| 9 조회 한 번 | 충족 | 수신 기록 |
| 10 취소 | 충족 | Accepted는 상태를 만들지 않는다. Rejected와 결과 불명이 따로다. 한 번만 나간다. M10이 잡힌다 |
| 11 재연결 | 충족 | A 시작 → 닫기 → 같은 작업 폴더의 B → 복원한 ID로 조회. 한글, 공백 둘, 따옴표·역슬래시·개행, 빈 문자열. B가 받은 인자를 확인한다. M19가 잡힌다 |
| 12 F1 | 충족 | 유효한 envelope 둘을 담은 text 원소 둘이 `ExpectedSingleText`다. M20이 잡힌다(보고서는 변이를 돌리지 않았다고 적었다. 리뷰어가 돌렸다) |
| 13 F2 | 충족 | 수행한 검증 5. 검사의 path와 시작의 script 둘 다다. 보고서에 목록, 근거 문서, 이 PC의 관측이 나뉘어 있다 |
| 14 F3 | 충족 | `#[non_exhaustive]`, 4절에 전체 종류와 뜻, 새 둘(`ExpectedNumber`, `JobIdMismatch`)을 시험이 단정한다. M21이 잡힌다 |
| 15 근거 | 충족 | job 결과와 실패, 기능별 Unavailable, 준비의 합집합 |
| 16 조회·검사 불변 | 충족 | 조회 시험 세 파일은 바뀌지 않았다. 검사 시험에서 바뀐 기대는 결정 2가 허락한 표면 변경뿐이다: 도구 문제가 "준비 실패"에서 "준비 뒤 검사만 사용 불가"로 옮겨 갔다. 목록 자체의 겹친 키는 여전히 준비 실패다. 검사 응답의 기대값은 그대로다 |
| 17 연동 문자열 | 충족 | 수행한 검증 4. `EXIT_CODE`는 `wire.rs` 100행 |
| 18 panic 없음·결정성 | 충족 | 작은 임의 결과 512개, fixture 접두사·글자 손상 |
| 19 T030이 먼저 병합된 경우 | 해당 없음 | T030은 기준에 없다. 대역 패키지를 바꾸지 않았다 |
| 20 접점 문서 | 충족 | 4절(전체 종류와 non_exhaustive), 9절(공용 세션 표면, 예약 이름), 10.1~10.6(job), 10.6의 가정하면 안 되는 것 여덟이 지시서의 여덟과 같다. 전과 후의 표는 보고서 "접점" 절에 있다 |

## 결함

없음.

## 매니저가 물은 것

1. **한 번만 보낸다.**
   - 시작·조회·취소 모두 실패 갈래와 무응답, future 포기에서 `tools/call`이 한 번이다(`start_failure_records…`, `lost_get_and_cancel…`, `abandoning_pending_job_calls…`). 포기한 경우 수신 줄이 정확히 넷이라 취소 알림이 없다.
   - 제품 소스에 타이머·재시도·재연결·자동 취소가 없다. 각 메서드는 검증 뒤 한 번 큐에 넣고 future를 돌려준다(`session.rs` 256~329행).
2. **시작의 세 갈래와 isError**
   - 형태가 맞는 `ok:false`만 시작되지 않음이다. envelope의 `ok:false`라도 `message`가 없거나 키가 겹치면 형태 오류라서 결과 불명이다.
   - 결과 불명에 요청 기록과 받은 원문이 붙는다.
   - isError의 처리는 HC-219의 구조와 맞는다. HC-219 ③은 "envelope 없는 `isError`"만 결과 불명으로 들고, ②는 "형태가 맞는 `ok:false` envelope"이다. 그래서 envelope이 있으면 envelope이 정한다는 읽기다.
     - isError + ok:false → 시작되지 않음
     - isError + ok:true → 결과 불명. `isError`가 성공을 막는다. HC-207 "isError가 참이면 도구 실패"
   - 다만 행의 글자가 이 둘을 직접 말하지는 않는다(관찰 1).
3. **상태와 진행**: 수행한 검증 2와 수용 기준 7·8. 모르는 status는 어느 쪽으로도 읽히지 않는다. exit_code에 뜻이 붙지 않는다. 위치는 둘 다 있을 때만 나온다. sequence는 위치가 아니다. 변이 M04~M08·M23이 잡힌다.
4. **세션 표면의 변경**
   - 검사의 뜻과 응답 해석은 그대로다.
   - 도구 문제는 그 기능만 막고, 초기화·목록 실패만 준비 전체 실패(stdin 닫기)다.
   - 모든 기능이 불가여도 stdin이 유지된다(시험이 목록 뒤의 ping 답으로 증명).
   - 폐기한 이름의 호환 분기가 없다.
   - 4·9·10절이 새 계약을 다 말하고, 전과 후는 보고서의 표에 있다.
5. **T027 r2의 경미 셋**
   - 풀렸다. F1은 M20, F2는 M16a~M17·M22, F3은 M21이 잡힌다.
   - 과한 거절은 시험이 막는다(`COM10`, `null.csv` 등). 이름에 CON이 들어간 보통 파일은 받는다(수행한 검증 5).
6. **연동 문자열과 mode**: `wire.rs`에만 있다. mock이 아닌 mode를 보낼 길이 없다(수행한 검증 4).
7. **시험이 끝나지 않을 수 있는가**(의견. 관찰 2)

## 관찰(결함 아님)

1. **HC-219의 글자.**
   - isError에 envelope이 실린 두 경우의 처리는 이 작업의 읽기다(설계 결정 2, 접점 문서 10.2). 그 읽기는 행의 구조와 맞는다.
   - 하지만 대역의 job 쪽(T037)은 같은 행을 따로 옮긴다. 행에 그 두 경우가 글자로 없으면 대역이 다르게 옮길 수 있다.
   - HC-219에 한 문장을 더하는 것을 권한다: "`isError`여도 envelope이 있으면 ②·③은 envelope으로 가르고, `ok:true`는 결과 불명이다."
2. **시험이 끝나지 않는 구조**(매니저가 물은 7)
   - 최종 트리의 gate는 끝났다(355개 통과, 170초). 변이 23개도 상한 300초 안에 모두 끝났다.
   - 그래도 구조상 남은 자리가 있다. 가짜 서버가 살아 있으면서 답하지 않으면, 시험의 `block_on(drive(…))`는 응답을 영영 기다린다. 무응답은 제품이 받아들이는 상태라서(I7, 시간 상한 없음) 시험만이 끊을 수 있다. 예는 셋이다.
     - 응답 줄이 깨져 짝이 맞지 않는 경우(개발자가 겪은 fixture의 LF)
     - 가짜 서버가 기다리는 줄을 시험이 보내지 않는 경우
     - 접점 10이 서버의 ping에 답하지 않게 되는 회귀. 가짜 서버가 ping 답을 기다리며 막힌다
   - 가짜 서버가 끝나거나 panic하면 EOF가 되어 시험은 실패로 끝난다(멈추지 않는다).
   - gate에서 그렇게 되면 리뷰어 쪽에 남는 것
     - 끝나지 않는 cargo·시험 실행 파일과 그 자식 가짜 서버(이 worktree의 `target\debug\deps\` 아래)
     - 끝나지 않는 백그라운드 작업. 리뷰어는 자기가 띄운 프로세스만 PID로 끝내야 한다
     - `target\inspect-tests`의 폴더
     - 판정은 "판단 불가"가 된다(`reviewer.md` 3절: gate가 실행되지 않으면)
   - 대역 패키지의 시험(T023·T029)은 시험 쪽에서만 줄을 기다리는 시간에 10초 상한을 두어 이런 경우를 실패로 바꾼다. 이 크레이트의 연결 시험에는 그런 상한이 없다. 시험 쪽 상한을 요구할지는 매니저가 정할 일이다(TS-6은 sleep을 금하지만 사건을 기다리는 상한은 금하지 않는다).
3. **보수적인 예약 이름 거절**
   - 확장자가 붙은 이름(`con.csv`)과 폴더 구성요소(`C:\tc\aux\a.csv`)도 거절한다.
   - T027 r2 리뷰 때 이 PC(Windows 10.0.26200)의 `GetFullPathNameW` 확인에서는 `NUL`만 장치로 바뀌고 `CON`, `AUX`, `COM1`, `NUL.csv`는 그대로였다. 그래서 이 PC에서는 그런 이름의 보통 파일과 폴더가 검사·실행 대상이 될 수 없다.
   - 접점 문서와 보고서에 "보수적인 Studio 선택"으로 적혀 있고, Microsoft 문서의 권고와 맞다.
   - `bench_config`·`elf_path`도 같은 글자 검사를 거치므로 같은 거절을 받는다.
4. **`target\inspect-tests`**
   - lib 시험 한 번에 폴더 76개가 쌓인다(T027 때 28개). 폴더 하나는 약 0.4 KB다.
   - 이 리뷰의 gate 한 번과 변이 23번 뒤 review-2에 1,763개, 737,048바이트가 있었고 지웠다. dev-a의 181개와 같은 원인이다(지시서가 범위 밖으로 둠).
5. **lib 시험 시간**은 1.74초에서 10.33초가 됐다. 가짜 서버를 띄우는 연결 시험이 늘었기 때문이다. 받아들일 만하다.

## T030과 어긋날 자리(매니저의 부탁)

T030 r1의 시나리오 표(`tasks\T030-inspect-contract\report-r1.md` 41~72행) 가운데 T036이 기대를 바꾸는 줄이다.

- **도구 쪽 넷**(`mcp-no-tools`, `mcp-no-path`, `mcp-extra-required`, `mcp-duplicate-properties`)
  - prepare가 실패에서 **성공**(`SessionReady`)으로 바뀐다. 이유는 `SessionReady.inspect`의 `Err`와 검사 호출의 `Unavailable`로 옮겨 간다.
  - `PathArgumentAbsent`는 `ArgumentAbsent("path")`가 된다.
  - 그 `Unavailable`의 근거는 지금처럼 검사 목록이다.
  - `mcp-no-tools`(도구 0개)에서는 stdin이 열린 채로 남으므로, 대역이 끝나는 것은 명시적 close 뒤다.
- **준비 실패 둘**(`mcp-init-error`, `mcp-unknown-scenario`): 이유는 같다. 하지만 준비 단계의 근거 목록이 검사와 job의 합집합(HC ID 순서)으로 바뀐다. 그래서 T030이 "DocumentedUnverified 12개와 AssumedUnverified 14개를 정확한 순서로" 대조한 준비 성공·실패의 근거 단정이 바뀐다. 준비 성공 행(`normal` 등)도 같다.
- **나머지 시나리오**(검사 결과의 해석, ping, silent, exit, rpc-error): 이름 바꾸기(`SessionRequest`, `Session`, `SessionReady`, `Unavailable`, `UnavailableReason`) 말고는 기대가 바뀌지 않는다. 검사 응답의 근거 목록도 그대로다.
- `normal`의 `SessionReady`에서 시작·조회·취소는 `ToolAbsent`다. T029의 대역은 검사 도구만 알린다. T030이 그 필드를 단정한다면 그 기대도 적어야 한다.

## 지시서의 문제

없음. r1의 막힘(경로 절의 꼴)은 `brief-v2.md`가 풀었다.

## 확인하지 못한 것과 이유

- 실제 hilbench가 필요한 것 전부다.
  - mock의 표기와 지원 범위(Q-28)
  - 도구 이름·schema(Q-09)
  - `ok:false`가 "시작 안 됨"을 보장하는지(Q-57)
  - 같은 작업 폴더의 재연결(Q-11)
  - 진행 필드의 자리(Q-30)
  - 취소의 끝(Q-31)
  - 이 PC에 설치본이 없다. 대역 통과는 연동 완료가 아니다(TS-10).
- 대역을 띄운 끝에서 끝까지의 job 확인. T037·계약 시험의 범위다.
- 백업 권한이 켜진 맥락의 시험(수행한 검증 1의 이유로 해당 없음).
- ee78cee 위의 시험 병합(매니저가 재게이트로 요청한다고 했다).

## gate 출력

시험 병합 트리에서 main 사본으로 돌린 실행이다. 단계 줄, `hbs_hilbench` 부분, 끝부분을 원문에서 옮긴다. 다른 패키지의 시험 줄은 줄였다(모두 ok, 합계 355개). 전체 출력은 `C:\Users\venbo\AppData\Local\Temp\claude\4f60777b415b3086\b3278223-b180-4103-aeb6-207616dfc8ff\scratchpad\t036r2_gate.txt`에 있다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T036-hilbench-job\brief-v2.md; change-base=383aeb410d6bea633a0fe718c17e7aa5ac36fd98
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
[gate] START clippy
[gate] START tests
…
     Running unittests src\lib.rs (target\debug\deps\hbs_hilbench-0ad26cfec43d2678.exe)
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.33s
…
     Running tests\inspect_decode.rs (target\debug\deps\inspect_decode-1da1529a978d4eeb.exe)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s
     Running tests\job_decode.rs (target\debug\deps\job_decode-ddfcd22117c4d5b6.exe)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s
…
[gate] START dependencies
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
[gate] START paths
[gate] Paths: 17 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```
