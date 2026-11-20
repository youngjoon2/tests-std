# S1-F1 보고
- rev: 14 | package: S1-F1 | status: done
- branch: pkg/S1-F1 | commit: e08661b5ca70b98b818188f03073b2f9e0f6c2da | gate: PASS

## 변경 요약

- 원인: `Job::reap_by`는 `TerminateJobObject`를 부른 뒤 구성원 목록이 비면 돌아왔다. 그런데 끝난 구성원은 핸들이 닫히기 전에 목록에서 빠진다(아래 실험 A).
  - 평소에는 거두기 뒤 출력 파이프의 EOF를 기다리는 사이에 프로세스 정리도 끝나서 시험이 통과했다.
  - 부하가 있으면, 자손의 파이프 핸들은 닫혔지만 배타적으로 연 파일 핸들은 아직 열린 순간에 돌아왔다(os error 32).
- `crates/hbs_testkit/src/job.rs`: `reap_by`를 다시 썼다. 매 회차에 이렇게 한다.
  1. 구성원 목록 전체를 묻는다. 버퍼가 센 수보다 작으면 키워서 다시 묻는다.
  2. 아직 끝남을 보지 못한 구성원을, 어느 것도 끝내기 전에 모두 핸들로 잡는다(`OpenProcess`, `IsProcessInJob`).
  3. 잡은 핸들로 끝내고(`TerminateProcess`), 핸들마다 `WaitForSingleObject`로 신호를 기다린다.
  4. 목록에 끝남을 보지 못한 구성원이 없으면 돌아온다.
  - 없앤 것: `TerminateJobObject`, 한 칸짜리 목록, `Changing`의 `yield_now` 반복.
  - `Members`는 이제 한도가 지났을 때의 진단이다: `NotAsked`, `Incomplete`, `SeenEnded`, `Ending(pid)`.
- 감독기(`supervise`)도 같은 `reap_by`를 쓴다. 이 보장이 필요했다.
  - 감독기는 거두기 직후 사례 폴더를 지운다. 남은 프로세스의 작업 폴더 핸들과 파일이 그 폴더 안에 있다.
  - 같은 경쟁이 `a_passing_worker_that_leaves_a_process_running_passes_and_nothing_outlives_it`에도 있었다.
- 시험(`src/supervisor.rs`):
  - `supervisor::tests::a_reap_returns_only_after_the_processes_it_ended_closed_their_handles`를 더했다.
  - 헬퍼를 `descendant_command`와 `wait_until_ready`로 나눴다.
  - `job.rs`의 빈 Job 시험은 `list()`를 쓴다.
- 문서 `docs/interfaces/hbs_testkit.md`:
  - 1절 근거 5줄 추가.
  - 3.2절 7번: 거두기 절차와 핸들 보장.
  - 4절 6번.
  - 7절: 보장 1줄 보강, 1줄 추가.
  - 8절 1줄, 10절, 11절.
  - `run_bounded`의 doc comment도 고쳤다.

## 수용 기준별 근거

1. 부하가 있어도 통과한다. 근거는 문서와 실험이다.
   - 문서:
     - Microsoft Learn `ExitProcess` 비고의 순서: 6 "All of the object handles opened by the process are closed.", 그다음 8 "The state of the process object becomes signaled".
     - `TerminateProcess` 비고: "TerminateProcess is asynchronous ... If you need to be sure the process has terminated, call the WaitForSingleObject function with a handle to the process."
     - 같은 비고: "After a process has terminated, calls to TerminateProcess ... fails with ERROR_ACCESS_DENIED (5)".
     - 구성원이 언제 목록에서 빠지는지는 문서에 없다. 그래서 실험했다.
   - 실험 A(옛 방식): 파일을 배타적으로 연 구성원 하나를 두고 `TerminateJobObject` 직후 목록을 물었다.
     - 첫 질의부터 목록이 비어 있었다. 그때 구성원은 신호되지 않았고 파일은 잠겨 있었다.
     - 부하 없이 100/100, 바쁜 스레드 24개(논리 코어 16개)에서 300/300.
     - 신호된 뒤의 파일 열기 실패는 0/400이었다.
     - 신호된 뒤에도 `IsProcessInJob`은 400/400 참이었다.
   - 실험 B(새 `reap_by`): 바쁜 스레드 24개로 300회 돌렸다. 거두기 직후 파일 읽기 실패 0/300, 거두기 최대 137 ms.
   - 병렬 부하: 통합 시험 실행 파일 8개를 동시에 띄우는 것을 되풀이했다(`target\s1-f1-load\load.ps1`).
     - 옛 코드: 대상 시험이 40회 중 2회 실패했다. 문구는 gate와 같다: "descendant-live is still held or missing ... (os error 32)".
     - 커밋한 코드: 80회 중 0회 실패.
     - 단위 시험 실행 파일(감독기 시험 포함): 40회 중 0회 실패.
   - 회귀 시험: 새 시험을 옛 `reap_by`로 4번 돌리면 4번 모두 os error 32로 실패한다. 새 코드에서는 통과한다.
2. sleep도 재시도 반복도 없다.
   - 기다림은 프로세스 핸들에 대한 `WaitForSingleObject`뿐이다.
   - 목록을 다시 묻는 것은 두 경우뿐이다: 버퍼를 키운 뒤 한 번, 그리고 끝낸 것의 신호를 본 뒤.
   - 매 회차 앞에서 거두기 기한을 확인한다. 한도를 넘으면 지금처럼 이유를 적고 실패한다.
3. 핵심 gate는 PASS다. 커밋 뒤 `.\tools\cargo.ps1 test -p hbs_testkit --all-features --locked`를 다섯 번 이어 돌렸고 다섯 번 모두 exit 0이었다(단위 18, 통합 24 통과, 실패 0).

## 설계 결정과 이유

- `TerminateJobObject`를 쓰지 않는다. 그것은 잡지 않은 구성원(목록을 본 뒤에 생긴 것)까지 끝내고, 그 구성원은 곧 목록에서 빠져 기다릴 수 없다.
- 끝내기 전에 모두 잡는다. 작업자가 끝나면, 작업자가 쥔 `run_bounded`의 안쪽 Job(kill-on-close)이 닫혀 그 구성원도 같이 끝나기 때문이다.
- 끝남을 본 핸들은 거두기가 끝날 때까지 쥔다. 목록의 id가 그 가운데 하나와 같으면 건너뛴다.
  - Job Objects 문서: "the association cannot be broken". 실험에서도 신호된 뒤 `IsProcessInJob`이 참이었다.
  - 핸들을 쥐고 있는 동안 그 id는 재사용되지 않는다.
- 버퍼가 넉넉한데 목록이 센 수보다 짧으면, 목록이 전부다.
  - 처음에는 문서대로 이 경우를 오류로 두었다. 그러자 gate의 `cases::peer::a_directive_before_any_request_applies_at_start`가 "2 members counted but 1 listed in room for 2"로 실패했다.
  - 실험해 보니, `CREATE_NO_WINDOW`로 띄운 콘솔 프로그램의 `conhost.exe`가 같은 Job의 구성원이다. 프로그램이 끝난 뒤 그 conhost는 (센 수 1, 목록 1)에서 (1, 0)을 거쳐 (0, 0)이 된다.
  - 세었지만 목록에 없는 것은 끝나는 중인 구성원이다. id가 없어 기다리지 않는다. 이것을 계약 8절에 적었다.
- 목록 버퍼는 `Vec<usize>`다. 0번 칸에 `u32` 카운트 두 개가 든다. 64비트라는 가정은 const assert로 묶었다.
- panic 문구와 기존 시험의 기대 문구는 바꾸지 않았다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S1-F1\scope.txt base=7b751309092a4f1cb2d7895851af5f74762c08a4; 4 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 4 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s); fixture paths checked in 102 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 384 files outside legacy/ (384 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 88 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_testkit]; crate entries []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 31 file(s) from 5 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 계약 문장은 약해지지 않고 강해졌다. `run_bounded`가 돌아오거나 panic할 때, 프로그램과 거두기가 끝낸 프로세스는 핸들을 모두 닫았다. 감독기가 사례 폴더를 지울 때도 같다.
- 새로 적은 한계(8절): 거두기가 잡기 전에 스스로 끝나기 시작해 목록에서 빠진 구성원은 기다리지 않는다(예: conhost.exe). 이전 코드도 기다리지 않았고 문서에 없었다. id 없이 기다릴 길은 보장되지 않는 완료 알림뿐이다.
- 남은 좁은 경쟁: 목록을 본 뒤, 끝내기 전에 새로 생긴 프로세스가 잡힌 구성원과 함께 끝나는 경우다. 시험에서는 만들지 못했다.
- 시험으로 겨냥하지 못한 분기:
  - 끝남을 본 구성원이 목록에 남는 경우(실험에서 0/400).
  - `pin`에서 id가 사라지거나 재사용된 경우.
  - `Incomplete` 문구.
  - 버퍼를 키우는 분기는 구성원이 둘 이상인 기존 시험(사례 한도 시험)이 지난다.
- 1절의 출처로 "꾸러미 S1-F1의 실험"을 적었다. 실험 코드는 커밋하지 않았다. 실험 코드, 부하 스크립트, 실행 기록은 `D:\hbstudio-wt\n1\target\s1-f1-load\`에 있다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

- 범위 밖이라 고치지 않은 것: `crates/hbs_rpc/src/windows.rs`의 `drain_members`. 핸들로 잡고 끝내고 기다리는 것은 같지만 두 가지가 다르다.
  1. 한 칸 목록에서 하나를 끝낸 뒤에야 다음을 잡는다. 그래서 그 구성원과 함께 끝나는 구성원(그것이 쥔 kill-on-close Job의 구성원)은 기다리지 못한다.
  2. 세었지만 목록에 없는 상태(`Changing`)를 `yield_now`로 되풀이해 기다린다. 이 상태는 conhost 실험에서 실제로 나타났다.
- 이 둘을 결함으로 볼지 판단해 달라.
