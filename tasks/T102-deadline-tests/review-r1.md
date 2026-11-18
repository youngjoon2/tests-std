# T102 r1 리뷰
- task: T102-deadline-tests | round: 1 | reviewed_commit: 94423cacf2b234d0bd009550ca1e58e8d33944b7
- main_at_review: da18c8306f1921b5d9c7b828869a9469d21e46df | merge_tree: b4bcbfc91ad8a8d5ef95c465b686798da98935e4 | conflict: 없음
- gate_on_merge: PASS | verdict: 수정 필요
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(15:28, START 보냄). 초안은 reviewer-hbstudio-1이 썼다. 매니저가 리뷰 중에 T103 r1 gate의 실패를 판정에 넣어 달라고 했다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 15:28:29에 여유 commit 11.5 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 da18c83이다. 지시서의 기준 뒤에 T077·T101과 문서가 병합된 main이고, 이 작업과 경로가 겹치지 않는다.
   - `merge --no-ff --no-edit 94423ca`. 충돌은 없다. 시험 병합 커밋은 `88d6625`, 트리는 `b4bcbfc9`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase da18c83`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 20개
     - Paths 8개 승인
     - 통과한 시험 1250개
     - 15:28:29~15:34:39, 최소 여유 commit 7.8 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 감독이 Job을 만들고 프로세스 트리를 띄운다.

   | 맥락 | 권한 | `hbs_rpc` + `hbs_hilbench_double` |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 140개 ok, 실패 0(15:41:55~15:43:37) |

5. **바뀐 경로**: 8개(+264/−17)
   - `hbs_rpc`: `tests\support\{bounded,bounded_tests,worker_output}.rs`
   - `hbs_hilbench_double`: `tests\support\bounded.rs`, 새 `tests\supervisor.rs`, README
   - `hbs_hilbench`: `src\inspect_tests.rs`(주석 한 줄)
   - `docs\interfaces\hbs_knowledge_mcp.md`
   - 제품 코드, 매니페스트, lock, `hbs_project`의 파일은 바뀌지 않았다(결정 6, 수용 기준 1·6).

## 고른 방법과 맞는 것

- **방법**: 고정 전체 상한을 늘렸다. RPC 감독은 30초에서 120초로, 대역 감독은 60초에서 180초로다. 진행이나 출력으로 연장하지 않는다.
- **잰 시간**(보고서): 공유 부하 아래 최댓값이 RPC 32.25초(여유 약 3.7배), 대역 146.17초(여유 약 1.23배)다. 진짜 멈춤의 감지는 120초·180초로 늦어진다고 적었다(결정 1).
- **결정 4**: `supervise(group)`의 서명과 뜻을 지켰다. 짧은 한도는 새 함수 `run_case_with_limit`·`run_with_limit`로만 들어간다. 설정이나 환경 변수로 바꿀 길이 없다.
- **결정 3**: 두 벌의 감독을 합치지 않았다. 대역 감독은 여전히 `hbs_rpc`에 의존하지 않는다.
- **멈춤 시험**(수용 기준 3)
  - 두 감독에 각각 `stalled_worker_deadline_reports_wait_and_reaps_tree`가 있다. 같은 실행·회수 길을 5초 한도로 돈다.
  - 실패 글의 "deadline exceeded", "limit=5s", "owned tree reaped", 기다린 것을 단정한다.
  - worker와 자손이 끝없는 기다림 동안 배타적으로 잡은 파일을, 회수 뒤 읽을 수 있음으로 프로세스 트리의 회수를 보인다. sleep이 없다.
  - 그 fixture는 표시 파일이 없으면 곧바로 돌아가, 보통의 시험 실행에서 멈추지 않는다.
- **결정 5**: 두 문서의 한도 문장이 바뀐 사실(120초·180초, 진행으로 연장 안 함, 교환당 10초)과 맞다.

## 변이 시험

한 번에 하나씩 돌렸다(`cpus=14,15`, 15:34:58~15:41:04. 시작 전 같은 확인을 다시 했다: 여유 commit 10.3 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개). B1은 `cargo test -p hbs_rpc`, B2는 `cargo test -p hbs_hilbench_double --test supervisor`다. 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 실패 시험이 남긴 폴더(`T102-stalled-tree-*`, `T048-supervisor-*`, `rpc-tests`의 2개)는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| B1 | RPC 감독이 주어진 한도 대신 늘 `CASE_LIMIT`(120초)을 씀 | 잡힘: `support::bounded_tests::stalled_worker_deadline_reports_wait_and_reaps_tree`(176초) |
| B2 | 대역 감독이 주어진 한도 대신 늘 `CASE_LIMIT`(180초)을 씀 | 잡힘: `stalled_worker_deadline_reports_wait_and_reaps_tree`(189초) |

## 결함

### F1 [주요] 대역 감독의 Job 회수 기다림(10초)이 공유 CPU 부하에서 넘쳐, 멈추지 않은 시험이 실패한다

- 위치: `crates\hbs_hilbench_double\tests\support\job_object.rs`의 `Tree::reap`(120~145행). `TerminateJobObject` 뒤 10초 기한 안에 `JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO`를 기다린다.
- 보고서의 표는 이 기다림을 "Job 종료 완료 사건 대기. 진행에 따라 갱신하지 않음. 자손 포함 회수 시험 통과"라며 10초로 두었다. RPC의 생성·회수 10초도 같은 근거("단일 생성/Job 회수 작업. 누적 15 peer 작업이 아니다")로 두었다. 그 근거에 대해 부하 아래 잰 회수 시간은 보고서에 없다.
- 관측된 실패: dev-b의 T103 r1 최종 gate(`tasks\T103-assembly-2\report-r1.md`)다. 대역 패키지를 바꾸지 않은 브랜치이고 이 회수 코드는 이 작업과 같다. 대역의 `completed_shapes_are_saved_before_each_cli_and_mcp_wait`가 다음으로 실패했다.

  ```text
  thread 'completed_shapes_are_saved_before_each_cli_and_mcp_wait' (51104) panicked at crates\hbs_hilbench_double\tests\support\job_object.rs:69:5:
  assertion `left != right` failed: Windows test Job: 대기 작동이 시간 초과되었습니다. (os error 258)
  ```

  69행은 `check`이고, `reap` 안의 `GetQueuedCompletionStatus(…, remaining)`가 10초 기한에서 `WAIT_TIMEOUT`(258)으로 돌아온 것이다. 그 시험의 트리는 `rustc`로 peer를 빌드하고 띄운다(T089).
- 실패 방식
  - 단정이 틀리지 않고 멈추지도 않은 감독 시험이, 공유 두 CPU에서 트리를 끝내는 데 10초를 넘기면 실패한다. 지시서 목표 1(CPU 둘 묶음과 다른 부하 하나 아래에서 실패하지 않음)이 이 한도에서 지켜지지 않는다.
  - 그 gate 때의 부하가 "다른 부하 하나"보다 컸는지(dev-a의 T102 측정 부하가 겹쳤는지)는 확인하지 못했다.

### F2 [주요] Job 회수가 기한을 넘기면 실패 글에 무엇을 기다렸는지와 시험 이름이 없다

- 위치: 같은 `job_object.rs`의 `Tree::reap`(129~138행)과 `check`(68~69행). 그리고 `tests\support\bounded.rs`의 `run_with_limit`(`tree.reap()`을 부른 뒤에 감독의 실패 단정을 한다).

  ```rust
  assert!(remaining > 0, "waiting for owned test Job to become empty");
  ...
  check(GetQueuedCompletionStatus(self.port.0, &mut message, &mut key, &mut process, remaining as u32));
  ```

- 기한이 지나면 `GetQueuedCompletionStatus` 자신이 실패(0, `WAIT_TIMEOUT`)를 돌려준다. 그래서 `check`가 OS 오류 글만으로 먼저 패닉하고, "waiting for owned test Job to become empty"에는 닿지 않는다. 그 패닉은 `run_with_limit`의 실패 단정(시험 이름, 한도, 경과, worker 출력 꼬리)보다 앞서 일어난다.
- 근거: TS-11(답이 오지 않으면 무엇을 기다렸는지 보인다), 지시서 목표 2와 수용 기준 3("실패 글에 무엇을 기다렸는지가 있고").
- 실패 방식: F1의 실패 글이 바로 이 꼴이다. "Windows test Job: 대기 작동이 시간 초과되었습니다. (os error 258)"만 남고, 어느 감독 시험이 어떤 트리의 비워짐을 기다렸는지, worker의 출력이 무엇이었는지가 없다. RPC 감독의 회수 실패는 "reaping owned test tree {name}"과 진단을 보이므로, 두 감독이 같은 원칙이 아니다(결정 3).

## 관찰

1. 대역의 전체 상한 여유는 잰 최댓값의 약 1.23배다(146.17초 / 180초). 같은 측정 조건보다 부하가 크면 다시 넘칠 수 있다. 보고서가 그 사실과 수를 적었다.
