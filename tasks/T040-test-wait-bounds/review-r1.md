# T040 r1 리뷰
- task: T040-test-wait-bounds | round: 1 | reviewed_commit: 89dff0c1e7e9c6881b1df9c5b255b49138372bab
- main_at_review: 7f07ca00d261db065bb8a7d29cdbc1b8c1396405 | merge_tree: 696e2616b91a068bb57dbefb622e474a5daa370f | conflict: 없음
- gate_on_merge: PASS | verdict: 수정 필요 (주요 1, 경미 1)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 대상: 기준 7c92054 위의 커밋 하나(89dff0c). 매니저의 안내대로 T039가 병합된 main 7f07ca0 위에서 시험 병합과 gate를 했다. 변이는 그 전에 main 97c324c 위의 임시 병합(트리 d0449856)에서 시작했다. 두 main 사이에 이 작업과 겹치는 경로는 없다(T039의 `tools/gate.ps1`·overview 5장, 문서).

hilbench와 관계없는 작업이다. 시험의 구동만 다룬다.

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다. 시작 전 여유 commit은 10.2 GiB였다(끝날 무렵 9.9 GiB).
   - `switch --detach 7f07ca0`, `merge --no-ff --no-edit 89dff0c`. 충돌은 없다. 시험 병합 커밋은 `490c5c3`, 트리는 `696e2616`이다.
   - gate는 main의 사본으로 돌렸다(`-ChangeBase 7f07ca0…`). 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`을 먼저 돌렸다. 이번 출력 방식으로는 그 줄이 로그에 잡히지 않아, 같은 worktree에서 따로 돌려 `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`를 확인했다. gate의 toolchain 단계도 같은 판을 확인했다.
   - 실행 맥락은 PowerShell 직접 실행이다(High 무결성, 백업·복원 권한 Disabled).
   - 결과: PASS, exit 0. 통과한 시험은 389개다. 시간은 08:35:47~08:37:44(117초)다.
   - 세 모듈의 시험 시간(gate 안, libtest의 `finished in`): `hbs_agent` 6.06초(lib 0.24, `acp` 5.82), `hbs_hilbench` 4.49초(lib 3.71 외), `hbs_rpc` 6.37초(lib 0.81, `mcp` 3.27, `transport` 2.29).
2. **바뀐 경로**: 10개(+546 −57). 모두 수정 가능 경로 안이다. 제품 소스, 매니페스트, lock은 바뀌지 않았다.
3. **기대값이 약해지지 않았는가**(물은 것 2): diff에서 지운 줄을 모두 읽었다. 지운 것은 `block_on` 가져오기, 공유 기록 폴더를 만들던 코드(`SERIAL`과 `create_dir_all`), 주석 셋뿐이다. 지운 단정은 없다. 더한 것은 각 시험 첫머리의 `if bounded::supervise(…) { return; }`, 폴더 함수의 교체, 대기 위치를 stderr에 적는 `eprintln!`, 새 한도 시험이다.
4. **감독 밖에 남은 시험**: 세 모듈의 모든 `#[test]`를 셌다. 자식을 띄우는 시험은 모두 감독 아래에 있다. 감독 밖의 것은 가짜 상대의 진입점(`peer_entry`, `request_limit_peer` 등. 자기 이름이 인자에 없으면 바로 돌아간다), 순수 해석 시험, `hbs_rpc/src/process.rs`(가짜 읽기 객체만 쓴다)와 `windows.rs`(보고서가 설명한 정지 상태 프로세스의 Job 시험)다.
5. **sleep과 끝내는 방법**(물은 것 7)
   - 더한 줄에서 `sleep`은 주석에만 있다. 시간을 다루는 것은 `CASE_LIMIT`(30초)·`REAP_LIMIT`(10초) 상수와, 깨움 채널의 `recv_timeout`(남은 시간까지 다음 깨움을 기다림)뿐이다. 주기적으로 다시 확인하는 고리는 없다.
   - 끝내는 것은 감독이 `Termination::OwnedTree`로 띄운 자기 트리뿐이다(`connection.terminate()`). 이름이나 PID로 프로세스를 찾지 않는다.
6. **기준 측정**(물은 것 4·8). 임시 병합 트리에서, 변이 없이.
   - 시험 하나씩: 감독을 거친 시험 65개(와 `--list`에 나온 상대 진입점)를 실행 파일에서 하나씩 `--exact`로 돌렸다. 가장 오래 걸린 것은 1.51초(`job_tests::feature_schemas_reject_independently_and_keep_original_list`), 다음은 1.35초(`mcp::duplicate_survey_list_and_call_rows_fail_whole_operations`)였다.
   - 세 모듈을 함께(`cargo test -p hbs_rpc -p hbs_hilbench -p hbs_agent`, libtest 기본 16 스레드): 20.4초. 실행 파일 하나의 `finished in`은 가장 긴 것이 5.06초(`acp`, 직렬 잠금 포함)였다.
   - 그동안 이 worktree 아래 실행 파일인 프로세스를 표본으로 셌다(표본 14번). 가장 많을 때 13개, private 메모리 합 14.5 MiB였다.
   - 실행 전과 후의 기록 폴더 수는 같았다(2,327 → 2,327).
7. **변이**: 아래 "변이" 절. 한 번에 cargo 하나. 실행기는 변이마다 상한 600초를 두고, 넘으면 자기가 띄운 cargo의 트리만 PID로 끝낸다. 상한에 걸린 변이는 없었다.
8. **실행 맥락 둘(WU-10)**
   - 바뀐 시험 코드는 폴더를 만들고 지운다. 그래서 백업 권한이 켜진 맥락에서도 세 모듈의 시험을 한 번 더 돌렸다.
   - 그 맥락은 Git Bash를 거쳐 띄운 PowerShell이다. `whoami /priv`에서 SeBackupPrivilege와 SeRestorePrivilege가 "사용"이었다.
   - 결과는 PowerShell 직접 실행과 같다: 모두 통과, exit 0, 남은 프로세스 0개, 폴더 목록은 실행 전과 같다.
   - 판정은 PowerShell 직접 실행의 gate로 한다.
9. **F1의 재현**: 결함 절에 적었다.

## 변이

모든 변이는 시험 코드나 제품 코드를 임시로 바꾼 것이고 커밋하지 않았다. 각 변이 뒤에 원래 파일로 되돌렸다.

| # | 바꾼 것 | 명령(`cargo test -j 4 --locked` 뒤) | 결과 |
|---|---|---|---|
| A1 | `transport.rs`의 `captures_bytes_stderr_numeric_exit_and_true_empty_output`에서 `assert_eq!(output.exit.code, Some(4))`를 `Some(5)`로 | `-p hbs_rpc --test transport <그 이름>` | 실패(0.22초). 부모의 메시지에 시험 이름, 상한, 경과 89.6ms, 자식 종료 `Some(101)`, 자식의 `left: Some(4)` / `right: Some(5)`가 있다 |
| A1T1 | A1과 같다 | 위에 `-- --test-threads=1` | 실패. 부모를 단일 스레드로 돌려도 자식이 그 시험을 실제로 돌린다 |
| S1A1 | A1에 더해, 감독이 자식에게 넘기는 `--exact`의 이름을 어떤 시험과도 맞지 않는 글자로 | `-p hbs_rpc --test transport` | **23개 모두 통과**(F2) |
| A2 | `acp.rs`의 `handshake_raw_fields_updates_and_all_stop_reasons`에서 `.contains("1.23000000000000009")`를 `…08`로 | `-p hbs_agent --test acp` | 1개 실패, 15개 통과. 직렬 잠금 뒤의 시험들이 각자 결과를 냈다 |
| Q10 | `hbs_agent/src/acp/events.rs` 64행에서 `state.peer_ids.len() >= MAX_PEER_REQUESTS ||`만 지움(토큰 소진 검사는 둠) | `-p hbs_agent --lib sixteen_inflight` | 실패(0.24초) |
| H1 | `hbs_rpc/tests/mcp_support/peer.rs`가 `initialize`에 답하지 않고 입력을 계속 읽음 | `--no-fail-fast -p hbs_rpc --test mcp` | 13개 실패, 1개 통과(상대 진입점). 파일 전체 30.67초. 각각 30.01초 안팎에 `deadline exceeded`. 마지막 대기 위치(`waiting at crates\hbs_rpc\tests\mcp.rs:264:5`)가 메시지에 있다 |
| H2 | `hbs_hilbench`의 시험 상대(`inspect_tests.rs`)가 `initialize`에 답하지 않고 입력을 계속 읽음 | `--no-fail-fast -p hbs_hilbench --lib` | 14개 실패, 2개 통과. 파일 전체 30.69초. 각각 30.02초 안팎에 `deadline exceeded` |
| Q1 | `hbs_agent/src/acp/policy.rs`의 `execute` 고정 거절을 끔 | `-p hbs_agent --test acp` | 3개 실패, 13개 통과(64.94초). 둘은 30.02초에 `deadline exceeded`이고, 메시지에 `waiting for ACP response … TurnResult … while driving events`가 있다 |
| Q5 | 취소가 미결정 권한에 답하지 않음(`cancel`의 토큰 목록을 비움) | `-p hbs_agent --test acp` | 4개 실패, 12개 통과(67.04초). 둘은 30.01~30.02초에 `deadline exceeded`, 둘은 단정 실패(143ms, 204ms) |

- 모든 변이 뒤에 이 worktree 아래 실행 파일인 프로세스는 0개였다.
- 실패한 시험마다 `case-<pid>-<n>` 폴더 하나가 남았다(모두 38개). 변이 전에 적어 둔 폴더 목록은 하나도 사라지거나 바뀌지 않았다. 남은 38개는 F1의 충돌 씨앗이 되므로 리뷰가 끝난 뒤 지웠고, 지운 뒤의 목록은 변이 전과 같다.
- 끝난 뒤 worktree는 깨끗하다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 조사 | 충족 | 보고서의 대기 위치 표. 리뷰어가 세 모듈의 모든 `#[test]`를 세어, 자식을 띄우는 시험이 모두 감독 아래에 있음을 확인했다("수행한 검증" 4). 상한이 시험 하나의 본문 전체에 걸리므로 "모든 위치가 30초 안"이라는 보고가 맞다 |
| 2 실증 | 충족 | H1(`hbs_rpc`), H2(`hbs_hilbench`), Q1·Q5(`hbs_agent`)가 30초 안팎에 실패로 끝났다. 메시지에 시험 이름, 상한, 경과, 마지막 대기 위치가 있다. 끝난 뒤 남은 프로세스는 0개 |
| 3 직렬 잠금 | 충족 | A2, Q1, Q5에서 잠금 뒤의 시험들이 각자 결과를 냈다 |
| 4 정상 gate | **미충족(F1)** | 이 리뷰의 gate는 통과했다(389개). 하지만 예전 폴더와 이름이 겹치면 정상 실행이 실패한다. 시간은 "수행한 검증" 1·6 |
| 5 폴더 | 충족 | 정상 실행 전후의 폴더 수가 같다. 실패한 시험의 폴더는 남는다. 이전 폴더는 목록 대조로 그대로다("변이"의 덧붙임) |
| 6 역방향 한도 | 충족 | Q10에서 실패한다. 시험의 꾸밈은 관찰 1 |
| 7 제품 불변 | 충족 | diff는 시험 경로 10개뿐. 매니페스트와 lock이 그대로다 |

## 매니저가 물은 것

1. **빈 통과**
   - 부모는 자식의 종료 코드가 `Some(0)`인지만 본다(`bounded.rs` 150행). 자식이 몇 개의 시험을 돌렸는지는 보지 않는다.
   - 지금의 코드에서는 자식이 그 시험을 실제로 돌린다. 자식에게 넘기는 이름이 libtest의 시험 스레드 이름에서 오기 때문이다. A1, A1T1, A2에서 자식의 단정 실패가 부모의 실패로 올라왔고, 메시지에 자식의 단정 내용이 있다.
   - 하지만 자식이 시험을 0개 돌려도 부모는 통과한다(S1A1). F2(경미).
2. **기대값이 약해지지 않았는가**: 약해지지 않았다. 지운 단정이 없다("수행한 검증" 3).
3. **수용 기준 2·3**: 충족. 무응답 변이 넷 모두 상한 안에 실패로 끝났다. 메시지에 기다린 것이 보이고, 남은 프로세스는 없다. 잠금 뒤의 시험들도 결과를 냈다("변이").
4. **상한 값의 위험**
   - 정상 실행에서 시험 하나가 가장 오래 걸린 것은 1.51초다. 실행 파일 하나 전체는 가장 길어도 5.82초(gate의 `acp`)다. 세 모듈을 함께 돌린 것이 20.4초다.
   - 30초는 시험 하나에 대해 20배쯤, 가장 긴 실행 파일 전체에 대해서도 5배쯤이다. 시작과 회수의 10초는 정지 상태로 띄워 Job에 넣는 일과 Job을 끝내는 일이라 짧다.
   - 그래서 시간 상한 때문에 정상 실행이 실패할 위험은 낮다고 본다. 이 리뷰가 찾은 거짓 실패의 원인은 시간이 아니라 폴더 이름이다(F1).
5. **수용 기준 5**: 충족. 성공한 시험은 자기 폴더를 지우고, 실패한 시험의 폴더는 남고, 이전 폴더는 그대로다. 다만 남는 폴더의 이름 꼴이 F1의 원인이다.
6. **수용 기준 6**: 충족. 시험의 앞 15개는 내부 상태를 직접 꾸민 것이고, 16·17번째는 실제 파이프와 사건으로 받는다. 한도 검사는 제품 경로를 지나고 Q10에서 실패한다. 관찰 1.
7. **sleep과 끝내는 방법**: sleep으로 되풀이해 확인하는 곳은 없다. 끝내는 것은 자기가 `OwnedTree`로 띄운 트리뿐이다("수행한 검증" 5).
8. **프로세스 수와 메모리**
   - libtest는 이 PC에서 기본 16 스레드로 돈다(논리 CPU 16). 그래서 실행 파일 하나 안에서 감독 자식이 16개까지 함께 뜨고, 그 자식이 각자 상대를 1~3개 띄운다. 구조상 많아야 수십 개다.
   - 표본으로 본 최댓값은 13개, private 메모리 합 14.5 MiB였다. 여유 commit 10 GiB에 비추면 걱정할 크기가 아니다.

## 결함

F1 [주요] `crates/hbs_rpc/tests/support/bounded.rs` 104~113행(`supervise`가 `target\<묶음>\case-<pid>-<n>`을 `create_dir`로 만들고, 실패하면 panic)
- 어긴 요구
  - 수용 기준 4: 정상 실행(임시 변경 없음)에서 전체 gate가 통과한다.
  - `quality-rules.md` TS-1의 뜻: 시험은 동작이 깨졌을 때 실패해야 한다. 이 실패는 동작과 관계가 없다.
  - 지시서 "기록 폴더": 이미 있는 폴더는 그대로 둔다. 감독은 그 폴더를 건드리지 않지만, 그 폴더 때문에 정상인 시험이 실패한다.
- 실패 방식
  - 새 감독은 시험 하나마다 `target\<묶음>\case-<프로세스 ID>-<번호>`를 배타적으로 만든다. 번호는 그 시험 프로세스 안에서 0부터 센다.
  - `target\rpc-tests`에는 이 작업 전의 시험이 같은 꼴(`case-<pid>-<번호>`)로 남긴 폴더가 쌓여 있다. 이 review worktree에 1,241개, 개발자 보고서의 dev-a에는 `rpc-tests` 아래 2,088개다.
  - Windows는 프로세스 ID를 다시 쓴다. 지금 시험 프로세스의 ID와 번호가 예전 폴더와 같으면 `create_dir`가 실패하고 시험이 바로 실패한다. 메시지: `create only this case's new directory: Os { code: 183, kind: AlreadyExists, message: "파일이 이미 있으므로 만들 수 없습니다." }`(bounded.rs 113행).
  - 재현: 임시 병합 트리에서 `target\debug\deps\transport-*.exe --exact malformed_input_is_visible_and_connection_continues --test-threads=1`을 되풀이해 돌렸다. 46번째에 위 메시지로 실패했다. 기준 측정 6의 "하나씩" 실행 71번 가운데서도 이 시험이 한 번 0.04초 만에 실패했고, 다시 돌리면 통과했다.
  - gate에서: `transport` 실행 파일은 한 프로세스에서 감독 시험 22개를 번호 0~21로 연다. 그 프로세스 ID로 예전 폴더가 하나라도 있으면 gate가 실패한다. 동작은 아무것도 깨지지 않았다.
  - 이 확률은 시간이 갈수록 는다. 새 방식은 실패한 시험의 폴더를 같은 꼴(`case-<pid>-<n>`)로 남기므로(지시서의 요구), 다섯 묶음(`rpc-tests`, `mcp-tests`, `mcp-stdin-tests`, `inspect-tests`, `acp-tests`) 모두에 충돌할 이름이 쌓인다. 리뷰어의 변이 실행과 개발자의 실패한 실행이 모두 그렇다.
  - 그래서 리뷰와 병합 점검의 gate가 동작과 무관하게 흔들린다(물은 것 4). gate가 실패하면 리뷰 판정은 다시 돌려야 하거나 "판단 불가"가 된다.

F2 [경미] `crates/hbs_rpc/tests/support/bounded.rs` 148~154행(부모가 자식의 `Exit { code: Some(0) }`만 확인)
- 어긴 요구: `quality-rules.md` TS-1(시험은 동작이 깨지면 실패해야 한다). 매니저가 물은 1.
- 실패 방식
  - libtest는 고른 시험이 하나도 없어도 종료 코드 0으로 끝난다(`0 passed`). 부모는 그것을 그 시험의 통과로 받는다.
  - 변이 S1A1: 단정 하나를 깨뜨리고(A1), 감독이 자식에게 넘기는 `--exact`의 이름을 어떤 시험과도 맞지 않는 글자로 바꿨다. `transport`의 감독 시험 22개와 상대 진입점이 모두 통과했다(23 passed).
  - 지금은 이름이 맞으므로 일어나지 않는다. 자식에게 넘기는 이름은 libtest의 시험 스레드 이름에서 온다. A1·A1T1에서 자식이 실제로 그 시험을 돌렸다.
  - 이름이 맞지 않게 되는 변화가 생기면 감독 아래의 시험 65개가 실패 신호 없이 통과한다. 그런 변화의 예: 감독 코드의 회귀, 시험 스레드가 아닌 곳에서 `supervise`를 부르는 새 시험, libtest의 스레드 이름 규칙 변화.

## 관찰(결함 아님)

1. **역방향 한도 시험의 꾸밈**(물은 것 6)
   - 시험은 클라이언트의 내부 상태에 직접 넣는다: 준비 단계, 세션, 진행 중인 턴, 끝나지 않는 답 쓰기 15개(`peer_ids`).
   - 그다음 실제 상대가 파이프로 16번째와 17번째 권한 요청을 보낸다. 16번째는 `AwaitingDecision`으로 받고, 17번째는 `RequestLimit`, `Failed`, 실제 쓰기 닫힘(`hbs_rpc::ErrorKind::Closed`), 상대가 본 EOF로 끝난다.
   - 그래서 한도 검사 자체는 제품의 사건 경로를 지난다(Q10에서 실패한다). 한도 16은 설명 문서의 값을 상수와 대조한다.
   - 이 시험이 보지 않는 것: 실제 요청 15개가 쌓이는 과정, 곧 진행 중 요청을 기록하고 답을 다 쓰면 지우는 일. 보고서도 "15개의 미완료 쓰기 상태를 고정 pending future로 모델링"했다고 적었다.
2. **시험 시간**: 보고서는 세 모듈의 시험이 23.30초에서 38.90초로 늘었다고 적었다. 이 리뷰의 gate에서는 세 모듈 합이 약 16.9초였다. 시험마다 감독 자식을 하나 띄우는 값이다. 받아들일 만하다.
3. **같은 꼴의 폴더는 다른 worktree에도 있다**(F1의 범위): 개발자 보고서의 dev-a 수치(`rpc-tests` 2,088개)로 보면 그 worktree에도 같은 충돌이 있다. main 폴더와 다른 리뷰 worktree는 이 리뷰가 세지 않았다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- 여러 세션이 함께 빌드하는 부하에서의 시간. 이 리뷰의 측정은 그런 부하를 일부러 만들지 않았다(cargo를 겹쳐 돌리지 않는다). 상한 30초와 정상 실행의 여유는 "물은 것 4"의 배수로만 적었다.
- 표본으로 센 프로세스 수는 0.25초 간격을 목표로 했지만 실제 표본은 14번이었다(프로세스 목록을 읽는 데 시간이 걸렸다). 그 사이의 순간 최댓값은 더 클 수 있다.
- F1이 gate 한 번에서 일어날 확률. 리뷰어의 되풀이 실행(한 번에 시험 하나, 번호 0)에서 46번에 한 번, 기준 측정에서 71번에 한 번 일어났다. gate는 한 프로세스에서 번호 0~21을 쓰므로 그보다 잦을 수 있다. 정확한 값은 재지 않았다.

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review-2 -Brief D:\hbstudio-wt\coord\tasks\T040-test-wait-bounds\brief.md -ChangeBase 7f07ca00d261db065bb8a7d29cdbc1b8c1396405`이고, 시간은 08:35:47~08:37:44(117초)다. 시험 줄은 줄였다(모두 ok).

```text
[gate] START inputs
> git merge-base --is-ancestor 7c92054636ad3c4aeb49b2d2d1d34e8a148558d8 HEAD
> git merge-base --is-ancestor 7f07ca00d261db065bb8a7d29cdbc1b8c1396405 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T040-test-wait-bounds\brief.md; change-base=7f07ca00d261db065bb8a7d29cdbc1b8c1396405
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review-2\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.90s
[gate] START tests
…
     Running tests\transport.rs (target\debug\deps\transport-be3ccb8b68035493.exe)
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.29s
…
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-c5970019809945ce92f59803f4e607fb.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```
