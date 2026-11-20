# S1-3 보고
- rev: 14 | package: S1-3 | status: done
- branch: pkg/S1-3 | commit: de3f1a2aa53f0bfe69f8a59019f0fbc9318e6c0b | gate: PASS

하네스가 `D:\hbstudio-wt\coord\packages\S1-3\report.md` 쓰기를 막았다("Subagents should return findings as text"). 그래서 brief의 "보고" 절에 따라 같은 내용을 이 메시지에 넣는다. 그 파일은 이번 회차에 다시 쓰지 못했고, 지금 있는 것은 앞 회차의 내용이다.

수정 회차다(`fix.md`, reviewed_commit 9b86cd6b58b49bcc1381283822a84572bfff5640). 보고한 커밋 9b86cd6 위에 커밋 하나(de3f1a2)를 더했다. 보고한 커밋은 다시 쓰지 않았다.

## 변경 요약

결함마다 한 일:

- **F1 고침** (`crates/hbs_rpc/src/windows.rs`).
  - 정리의 순회를 함수 `drain` 하나로 옮겼다. 이 함수는 `Members` trait(목록, 고정, 끝내기, 기다리기) 위에서 돈다. 제품은 `Owned`(소유 Job의 Windows 호출)로만 부른다. `Job::drain_members`는 완료 표시 잠금과 목록 주입 자리만 맡는다.
  - 끝남을 본 구성원의 핸들은 그 PID가 가장 최근의 완전한 목록에 있을 때만 쥔다. 목록에서 빠지면 그 회차에 닫는다(`ended.retain`).
  - 다음 조회의 칸은 직전 조회가 센 수(최소 1)다. 늘기만 하지 않고 줄어든다.
  - 그래서 쥔 핸들은 가장 최근 목록의 PID 수를, 목록 버퍼는 직전 조회가 센 수를 넘지 않는다.
  - 함께 끝나는 구성원을 기다리는 것(한 회차의 구성원을 모두 고정한 뒤 끝냄)은 그대로다.
  - 시험 `a_drain_holds_handles_and_list_room_for_the_listed_members_only`를 더했다.
- **F2 고침** (`crates/hbs_rpc/src/rpc.rs`, `server.rs`).
  - `Writer::new(stream)`가 파이프 이름을 받는다. 자식 쪽은 `"stdin"`, 받는 쪽은 `"stdout"`이다.
  - 자식 stdin 쓰기 실패는 base와 같이 `operation: "stdin"`이다. 닫힌 뒤 거절의 detail은 `"stdin closed"`다.
  - 받는 쪽은 `operation: "stdout"`, detail `"stdout closed"`다. 출력을 닫다가 실패하면 `operation: "close stdout"`이다. 자식 stdin의 닫기는 파이프를 놓는 것이라 실패하지 않는다.
  - 시험 `a_writer_names_its_pipe_in_refusals_and_failures`를 더했다.
- **결정 3 (`Changing`의 완료 조건)**: `hbs_testkit`의 거두기와 같게 했다.
  - 칸이 넉넉한데 목록이 센 수보다 짧으면 목록은 완전하다. 목록에 없는 구성원은 끝난 것으로 본다.
  - 목록의 PID가 모두 이 정리가 끝남을 본 구성원이면(빈 목록 포함) 완료다. `yield_now`는 이 크레이트에서 없어졌다.
  - 계약 10의 시험 `changing_membership_is_neither_an_error_nor_completion`은 이 결정과 반대인 것(완료가 아님)을 단언했다. 그래서 `a_list_shorter_than_its_count_in_room_enough_completes_the_drain`으로 바꿨다. 옛 이름은 이제 뜻과 반대라서 이름도 바꿨다.
- **결정 4 (`docs/interfaces/hbs_rpc.md`)**.
  - 정리 절차: 다음 곳을 새 방식에 맞게 고쳤다.
    - `terminate` 행
    - 91·93·95·99·101·103행의 문단
    - T020 기준 21의 증거 행
  - 메모리 한도를 새 문단으로 적었다. 정리의 단위 시험 목록도 적었다.
  - "이 단계의 상태" 표에서 골격 행을 지웠다. 넓힌 열거에서 "이 단계에 없음" 갈래를 지웠다.
  - 시험 폴더(188행, 442행)를 감독기의 사례 폴더(`target\testkit\case-*`)로 고쳤다.
  - (a)~(f)를 그대로 적었다.
  - 받는 쪽이 출력을 닫을 때 표준 출력 자리를 비우는 것도 적었다.
    - 그 뒤의 `print!`는 버려진다.
    - stderr가 같은 핸들이면 그 자리도 비운다.
    - Windows 밖에서는 쓰기만 멈춘다.
  - "시험" 절에 ACC-1.3의 각 항목을 닫은 시험 이름을 더했다.
- **그 밖** (`server.rs`): `SERVING`의 주석 "Never cleared"가 (f)와 맞지 않아서 고쳤다. 동작은 바꾸지 않았다.
- **F3**: `fix.md`가 보류했으므로 고치지 않았다.

## 수용 기준별 근거

1. 계약 문서의 "물결 1의 `hbs_rpc` 꾸러미가 닫는 것(ACC-1.3)" 항목은 이번 회차에서 바뀌지 않았다. 앞 회차의 근거가 그대로다.
   - 감독 아래의 사건 촉발 프로세스 시험: 모든 프로세스 시험의 첫 줄이 `supervised("<전체 이름>")`이다.
   - 받는 쪽 EOF: `served::the_served_side_sees_the_input_end_while_its_caller_is_blocked_and_still_answers`.
   - 자식의 종료와 거절 경로: `device::a_child_that_exits_ends_the_urgent_request_and_both_lanes_refuse_later_ones`와, 홍수 시험의 `PendingLimit`·`QueueFull`.
   - 홍수 속의 긴급 요청: `device::an_urgent_request_is_the_next_frame_and_its_reply_comes_through_a_flood`.
   - 버린 것을 센다: 같은 홍수 시험, `device::each_receive_class_meets_its_own_limit_in_an_unread_queue`, `served::the_served_side_drops_lossy_messages_and_keeps_a_slot_for_an_urgent_one`.
   - 속성 시험: 이 꾸러미에는 없다. 계약 20이 요구하지 않고, `hbs_rpc`는 proptest에 의존하지 않는다.
2. `NotInThisStage`는 `crates/hbs_rpc`에서 0건이다. 계약 문서에서도 그 언급을 지웠다.
3. 핵심 gate PASS(아래). 선택은 `hbs_rpc`와, `crate` 항목인 `hbs_simhost`, `hbs_cli`다.
4. 시험 옮기기: 앞 회차대로다. 계약 10의 시험 가운데 하나만 결정 3 때문에 바뀌었다(위 "변경 요약"). 나머지 계약 10 시험은 그대로 통과한다.
5. 실제 시간 한도가 지나는 시험은 그대로 둘이다.
   - `device::an_elapsed_wait_keeps_the_request_and_the_same_future_gets_the_late_reply`
   - `device::reap_within_reports_a_held_child_as_running_and_then_its_exit`
   - 이번 회차에 더한 시험 셋은 프로세스도 시간도 쓰지 않는다.
6. 이 꾸러미의 별도 검토는 끝났다. `fix.md`에 따라 재검토는 없다.
7. `drain_members`.
   - (1) 한 회차의 구성원을 모두 고정한 뒤 끝낸다. 다음 두 시험이 그대로 통과한다. 기대값도 같다(칸 질의 `[1, 2, 2]`).
     - `every_member_listed_in_a_round_is_waited_for_even_when_the_next_list_omits_it`(주입 목록)
     - `a_member_ended_by_the_end_of_another_member_is_waited_for`(실제 중첩 Job)
   - (2) 결정 3대로 고쳤다. `yield_now` 되풀이가 없다.
   - F1의 기준(결정 1): 쥔 핸들과 목록 버퍼가 동시에 있는 구성원 수로 묶인다.

이번 회차에 더하거나 바꾼 시험과, 각 시험이 잡는 변이. 변이마다 실제로 넣어 실패를 확인하고 되돌렸다.

- `a_drain_holds_handles_and_list_room_for_the_listed_members_only`(모형 트리).
  - 처음에 구성원이 넷이다. 그 뒤로는 마지막 구성원이 끝날 때마다 새 구성원이 생긴다(30번). 끝난 구성원은 다음 완전한 목록 하나에 더 남는다.
  - 단언:
    - 구성원 34개가 각각 정확히 한 번 끝나고 한 번 기다려진다.
    - 고정할 때마다 쥔 수는 가장 최근 목록의 PID 수 이하다(최대 5).
    - 각 조회의 칸은 직전 조회가 센 수 이하다.
    - 돌아온 뒤 쥔 핸들은 0이다.
  - 변이 1: 끝낸 핸들을 끝까지 쥔다(F1의 결함, 앞 회차 코드). "6 pins held, 2 listed"로 실패했다.
  - 변이 2: 끝낸 핸들을 회차마다 모두 놓는다. 그러면 아직 목록에 있는 끝난 구성원을 다시 고정해 다시 끝낸다. 끝낸 수 2로 실패했다.
  - 변이 3: 칸이 늘기만 한다. "lists [(5, 2), (5, 2)]"로 실패했다.
- `a_list_shorter_than_its_count_in_room_enough_completes_the_drain`(프로세스 없음).
  - 주입한 응답은 (센 수 2, 목록 0)이다.
  - 칸 1에서는 부분 목록이라 칸 2로 다시 묻는다. 칸 2에서는 완료다.
  - 완료한 정리를 다시 부르면 아무것도 묻지 않는다.
  - 변이 4: (0, 0)이 될 때까지 `yield_now` 뒤 되묻는다(앞 회차 코드). `[1, 2, 2]`(기대 `[1, 2]`)로 실패했다. 이 상태를 오류로 보는 변이는 `?`에서 실패한다.
- `a_writer_names_its_pipe_in_refusals_and_failures`.
  - `"stdin"`과 `"stdout"`마다 본다.
    - 쓰기 실패의 `operation`, 발췌, 처음 끝난 이유
    - 닫힌 뒤 거절의 detail(`<stream> closed`)
    - 닫기 실패의 `operation`(`close <stream>`)
  - 변이 5: 쓰기 실패의 `operation`을 `"write"`로 되돌린다(F2의 결함). `(Write, "write")`(기대 `(Write, "stdin")`)로 실패했다.

## 설계 결정과 이유

- **`Members` trait을 둔 이유.**
  - F1의 실패(끝낸 수만큼 핸들이 쌓임)는 실제 OS로는 결정적으로 볼 수 없다. 프로세스 객체의 수명이 다른 보유자(콘솔 호스트, 시스템 프로세스)에 달려 있고, PID가 재사용되기 때문이다.
  - 그래서 순회는 일반화한 함수 하나로 두었다. 제품은 `Owned`로, 시험은 모형으로 같은 함수를 부른다. 순회의 구현은 하나다.
  - 실제 Windows 경로는 기존의 실제 프로세스 시험 셋이 본다.
- **핸들을 놓는 때.**
  - 쥐고 있는 동안 그 PID는 다른 프로세스에 주어지지 않는다. 그래서 목록에 같은 PID가 있으면 그 끝난 프로세스다. 건너뛰고, 다시 끝내지 않는다.
  - PID가 최근 목록에서 빠지면 놓는다. 그 뒤 같은 PID가 목록에 나오면 새 구성원이므로 고정하고 끝낸다.
  - 놓기는 완전한 목록을 받은 회차에만 한다. 부분 목록이라 다시 묻는 동안에는 아무것도 놓지 않는다.
- **목록 칸.** 다음 조회의 칸은 직전 조회가 센 수(최소 1)다. 늘어난 트리에서는 부분 목록 규칙이 칸을 넓혀 다시 묻는다. 줄어든 트리에서는 칸도 줄어든다.
- **완료 조건.**
  - 목록의 PID가 모두 이 정리가 끝남을 본 구성원이면 완료다. `hbs_testkit`의 `reap_by`와 같다.
  - 목록에 있지만 고정하지 못한 구성원(사라졌거나 PID가 재사용됨)이 있으면 바로 다시 묻는다. base도 이 경우 기다림 없이 다시 물었다.
  - 그 구성원은 다음 목록에 없다. 근거는 `hbs_testkit`의 `pin` 주석과 같다.
- **파이프 이름.** `Writer`의 필드 `stream: &'static str`다. 이름은 만드는 곳이 정한다. 문자열 상수 둘 말고 새 상수나 설정은 없다.
- **문서에 `LOSSY_HEADROOM`의 값은 적지 않았다.**
  - (a)는 규칙("넣기 전의 빈칸 수가 여유 칸 수 이상")과 그 결과(빈 큐에 `EVENT_CAPACITY - 여유 칸 수 + 1`개)로 적었다.
  - 값과 이유는 계약대로 소스의 상수 주석에만 있다(결정 6절 10, 고정 한도 표).
- **추가 검증.**
  - `.\tools\cargo.ps1 test -p hbs_rpc --lib`: 33개 통과.
  - 위 변이 다섯을 하나씩 넣고 돌린 뒤 되돌렸다. `MUTATION` 표시가 남지 않았음을 확인했다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S1-3\scope.txt base=b1c98611c74f501f4da5f50f3f5f09b7ba33e7ee; 21 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 21 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s); fixture paths checked in 102 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 389 files outside legacy/ (389 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 43 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_rpc]; crate entries [hbs_simhost, hbs_cli]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 224 file(s) from 24 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 커밋하기 전의 작업 트리에서 돌렸고, 그 뒤 고치지 않고 그대로 커밋했다. 로그는 `D:\hbstudio-wt\n1\target\s1-3-fix-gate.log`다. 그 파일에서는 콘솔 폭 때문에 긴 줄이 접혀 있어서, 위에는 줄을 이어 붙였다.
- 43건의 `NotInThisStage`는 다른 크레이트에 있다(`hbs_bench`, `hbs_catalog`, `hbs_files`, `hbs_script`).
- 변경 경로 21개는 base 이후 전체다. 앞 회차의 20개에 `docs/interfaces/hbs_rpc.md`가 더해졌다.

## 계약과 다른 점, 남은 것

- 결정 3에 따라 계약 10의 동작이 바뀌었고, 문서에 적었다.
  - 칸이 넉넉한데 센 수보다 짧은 목록은 완료다.
  - 스스로 끝나기 시작해 고정되기 전에 목록에서 빠진 구성원은 기다리지 않는다. base에서도 그런 구성원은 목록에 보이지 않아 기다리지 않았다. 다만 base는 센 수가 0이 될 때까지 되물었다.
- 남은 좁은 경쟁(앞 회차와 같고, S1-F1 보고에 적힌 것과도 같다): 목록을 받은 뒤 끝내기 전에 새로 생긴 프로세스가 고정된 구성원과 함께 끝나면, 그 프로세스는 기다리지 않는다. 시험으로 만들지 못했다.
- 시험하지 못한 분기. 앞 회차와 같고, 하나만 줄었다.
  - 긴급 송신 칸이 차서 `QueueFull`이 나는 경로: 프로세스로는 시험하지 못했고 단위 시험만 있다.
  - `serve_stdio`의 핸들 없음 오류와 스레드 생성 실패.
  - stdout과 stderr가 같은 핸들인 경우.
  - 받는 쪽의 쓰기 실패(줄어든 하나): 프로세스 시험은 없지만, `Writer`의 단위 시험이 같은 경로(`Writer::run`)를 `"stdout"` 이름으로 본다.
- 고치지 않은 것.
  - F3(시험 모듈의 한도 중복): `fix.md`가 보류했다.
  - `quality-rules.md` TS-11의 본보기 경로: 주도 세션의 몫이다(`fix.md` 5).
  - `architecture/interfaces.md` 4.10의 "어긋난 입력은 버리지 않고": 주도 세션의 몫이다(결정 OD-37).
- 문서에 더하지 않은 것: 받는 쪽 분류는 도착 순서를 바꾸지 않는다. 예약 칸의 `Urgent` 메시지도 앞의 사건 뒤에 온다.
  - 코드는 그렇게 하고, 앞 회차 보고의 "설계 결정"에도 있었다.
  - 그러나 결정 4가 받아들인 여섯 가지에 들지 않는다.
  - 받는 쪽(`serve_stdio`)은 계약에 이미 "도착 순서대로"라고 적혀 있다. 장비 연결(`connect_device`)에는 적힌 것이 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 장비 연결의 받는 쪽 분류가 도착 순서를 바꾸지 않는다는 것(예약 칸의 `Urgent`도 앞의 사건 뒤에 온다)을 계약에 적을지 정해 달라. 지금 코드는 그렇게 한다(위 "남은 것").
2. 계약 10의 시험 하나가 결정 3 때문에 바뀌었다(`changing_membership_is_neither_an_error_nor_completion` → `a_list_shorter_than_its_count_in_room_enough_completes_the_drain`). 수용 기준 4("계약 10의 기존 시험은 그대로 통과한다")의 예외로 받아들여 달라.
3. 하네스가 구현 에이전트의 `report.md` 쓰기를 두 회차 모두 막았다. 이 메시지의 내용을 그 파일에 옮겨 달라.
