# T102 r2 수정 전달
- task: T102-deadline-tests | round: 2 | based_on: review-r1.md (reviewed_commit 94423cacf2b234d0bd009550ca1e58e8d33944b7)
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 가벼운
- rebase: 필요 없음. 브랜치 `task/T102-deadline-tests`의 r1 커밋(94423cacf2b234d0bd009550ca1e58e8d33944b7)에 이어서 커밋한다. 보낼 때 main은 c99e3d5이다(T100, T103 병합. 이 작업의 경로와 겹치지 않는다). 리뷰어가 그 위에서 시험 병합한다.
- 배분: dev-a의 T104 r1 보고 뒤에 새 대화로 보낸다(16:19).
- 지시서: `brief.md`(범위와 수용 기준 그대로)

## 결함

### F1 [주요] 대역 감독의 Job 회수 기다림(10초)이 공유 CPU 부하에서 넘쳐, 멈추지 않은 시험이 실패한다

- 위치: `crates\hbs_hilbench_double\tests\support\job_object.rs`의 `Tree::reap`(120~145행). `TerminateJobObject` 뒤 10초 기한으로 `JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO`를 기다린다.
- r1 보고의 표는 이 기다림을 단일 작업이라는 근거로 10초로 두었다. RPC의 생성·회수 10초도 같은 근거다. 부하 아래 잰 회수 시간은 없다.
- 관측된 실패: T103 r1 최종 gate(`tasks\T103-assembly-2\report-r1.md`, 대역 패키지 미변경)에서 대역의 `completed_shapes_are_saved_before_each_cli_and_mcp_wait`가 실패했다.

  ```text
  panicked at crates\hbs_hilbench_double\tests\support\job_object.rs:69:5:
  assertion `left != right` failed: Windows test Job: 대기 작동이 시간 초과되었습니다. (os error 258)
  ```

  `reap`의 `GetQueuedCompletionStatus`가 10초 기한에서 `WAIT_TIMEOUT`으로 돌아온 것이다.
- 실패 방식: 멈추지 않은 감독 시험이, 공유 두 CPU에서 트리를 끝내는 데 10초를 넘기면 실패한다. 지시서 목표 1이 이 한도에서 지켜지지 않는다. 그 gate 때의 부하가 "다른 부하 하나"보다 컸는지는 확인하지 못했다.

### F2 [주요] Job 회수가 기한을 넘기면 실패 글에 무엇을 기다렸는지와 시험 이름이 없다

- 위치: 같은 파일의 `Tree::reap`(129~138행)과 `check`(68~69행). `tests\support\bounded.rs`의 `run_with_limit`는 `tree.reap()` 뒤에 감독의 실패 단정을 한다.

  ```rust
  assert!(remaining > 0, "waiting for owned test Job to become empty");
  ...
  check(GetQueuedCompletionStatus(self.port.0, &mut message, &mut key, &mut process, remaining as u32));
  ```

- 기한이 지나면 `GetQueuedCompletionStatus`가 실패를 돌려주어, `check`가 OS 오류 글만으로 먼저 패닉한다. "waiting for owned test Job to become empty"와, 시험 이름·한도·경과·worker 출력 꼬리가 든 `run_with_limit`의 실패 단정에 닿지 않는다.
- 근거: TS-11, 지시서 목표 2와 수용 기준 3("실패 글에 무엇을 기다렸는지가 있고").
- 실패 방식: 회수가 넘치면 "Windows test Job: 대기 작동이 시간 초과되었습니다. (os error 258)"만 남는다. 어느 감독 시험이 무엇을 기다렸는지 알 수 없다. RPC 감독의 회수 실패는 "reaping owned test tree {name}"과 진단을 보이므로, 두 감독의 원칙이 갈린다(결정 3).

## 후속 후보(이번 회차에 고치지 않아도 된다)

1. 대역의 전체 상한 여유는 잰 최댓값의 약 1.23배다(146.17초 / 180초).

## 기각하거나 보류한 것과 이유

- 기각: 없음.
- 리뷰의 관찰(대역 전체 상한의 여유가 약 1.23배)도 이번에 함께 본다(매니저 결정). F1과 같은 근거, 곧 부하 아래 잰 시간으로 상한의 여유를 정하고 그 근거를 표에 적는다.
- 리뷰 깊이: 가벼운(리뷰어의 제안대로).

## 범위

F1, F2와 위 관찰만 고친다. 그 밖의 변경은 하지 않는다. 수정 가능 경로와 보호 경로는 지시서 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T102-deadline-tests\report-r2.md(형식은 r1과 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T102-deadline-tests\brief.md`
- 창의 마지막 줄: `REPORT T102 r2 <커밋> gate=PASS|FAIL`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
