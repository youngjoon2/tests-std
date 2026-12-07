# GATE-SPAWN 검토
- reviewed_commit: 9075977c7b50cbdbe39cdad768a816aa47ab2af6 | base: 9e0c62393f7bf3bb49d83065a3bab2f192ac13ba | verdict: PASS

## 수행한 검증
- `git diff <base>...<커밋>` 아홉 파일을 끝까지 읽음. `hbs_rpc/src/windows.rs`, `windows/identity.rs`, `hbs_testkit/src/bounded.rs`의 둘레와 `hbs_rpc.md` 종료 정책 표도 읽음. cargo와 시험은 돌리지 않음(gate PASS와 변이 결과, 시간은 보고의 것).
- Microsoft Learn의 `PssCaptureSnapshot`, `PssFreeSnapshot`, `PssWalkSnapshot`, `PSS_THREAD_ENTRY`를 열어 대조함: 모두 문서에 있는 kernel32 함수(Windows 8.1부터), 오류는 반환값, `ERROR_NO_MORE_ITEMS`가 끝, 이 프로세스에서 찍은 스냅샷은 `GetCurrentProcess()`로 놓음. 코드와 같다. `GetProcessIdOfThread`, `OpenThread`, `ResumeThread`의 문서는 열지 않음.
- `hbs_testkit`이 손으로 쓴 `ThreadEntry`의 자리를 문서의 구조와 손으로 맞춤: 스레드 id 20, 멈춘 수 108, 전체 120. 상수(0x80, 3, 0x0800, 259)는 vendor의 `windows` 0.62.2와 같거나 알려진 값과 같음.
- 범위: 바뀐 파일은 모두 범위 안이고 보호 경로는 `crates/hbs_rpc/Cargo.toml` 하나. `Cargo.lock`, `vendor/` 그대로. private 값 없음.

초점마다:
- **엔진이 강제로 끝났을 때.** `SafeOnEof`의 Job 한계, breakaway 판단, 파이프가 base와 같다. `abrupt_owner_exit_preserves_safe_children_and_kills_owned_children`이 그대로 있고 EOF 뒤의 생존과 종료 코드 37을 본다.
- **Job 밖의 틈.** 멈춘 채 생성 → 등록 → 깨움의 차례가 `start_suspended` 한 곳에 있다. 이 프로그램이 만드는 틈은 없다. 남이 먼저 깨운 때는 F1.
- **남는 것.** 스냅샷, 걷기 표지, 스레드 핸들은 모든 갈래에서 Drop으로 놓인다. 실패한 자식은 kill과 wait. 예외는 F1.
- **엉뚱한 프로세스.** 자식의 핸들로 찍고, 연 스레드의 주인을 확인한 뒤 같은 핸들로 깨운다. 자식의 핸들을 쥔 동안 PID는 재사용되지 않는다. 앞보다 좁아졌다. 거두기는 `Child`의 핸들로만 한다.
- **`unsafe`의 전제.** 버퍼의 정렬과 크기(컴파일 때 확인), 초기화, 한 번만 놓기가 맞다. `MaybeUninit`은 성공 뒤에만 읽는다.

## 수용 기준 대조
1. 충족. ToolHelp 호출과 기능이 두 크레이트에서 사라졌다. Pss 함수의 속은 문서에 없어 보고의 측정(스레드 4,000개를 더해도 0.18 ms)이 근거다.
2. 충족. 새 시험마다 잡는 변이:
   - `a_child_its_job_refuses_…`, `a_program_its_job_refuses_…`: 등록 전에 깨움, 실패 때 거두지 않음, 이웃을 끝냄
   - `a_child_that_did_not_wait_…`, `a_program_that_did_not_wait_…`: 멈춘 스레드가 없는데 성공으로 침
   - `a_thread_of_another_process_is_never_resumed`(둘): 주인 확인을 뺌
   - `SafeOnEof`에 kill-on-close: 있던 시험
3. 충족. `argv_unicode_environment_and_hidden_console`이 세 정책을 모두 돈다. 띄우기는 계속 `std::process::Command`다.
4. 충족. 앞뒤 값과 재지 않은 것이 보고에 있다.
5. F1의 한 문장을 빼고 충족.
6. 보고의 gate PASS(다시 돌리지 않음).

## 결함
F1 [경미] `docs/interfaces/hbs_rpc.md` 93줄의 한계 (1) 「그때도 Job 등록 뒤다」. `windows.rs`와 `job.rs`의 `start_suspended` 주석 「only this child, which has not run」도 같다. 수용 기준 5.
   실패 방식: 다른 프로그램이 생성과 Job 등록 사이에 자식을 깨우면 자식은 Job 밖에서 돌고, 그때 띄운 자손은 Job의 구성원이 아니다. 등록은 그 뒤에 성공하고, 코드는 `resume child` 오류를 내며 자식 하나만 끝낸다. Job 밖의 자손은 남는다. `SafeOnEof`면 등록 뒤에 띄운 자손도 남는다(kill-on-close가 없고 Job의 주인이 사라진다). 계약은 자식이 등록 뒤에만 돌았다고 적고, 남는 자손은 적지 않는다. 코드는 언제 깨워졌는지 모르고, 시험 `a_child_that_did_not_wait_to_join_its_job_is_refused_and_ended`는 바로 등록 전에 돈 자식을 만든다. 기대: 한계의 글이 실제와 같다. 남의 프로그램이 끼어야 하고, 등록 전의 틈은 base에도 있었으므로 경미로 본다.

F2 [경미] `crates/hbs_rpc/src/windows.rs`의 시험 `a_child_that_did_not_wait_…`의 주석 「The child runs no test」.
   실패 방식: 그 자식은 시험 `reads_until_eof`를 돌려 stdin을 읽는다. 글과 동작이 다르다. 시험의 결과에는 영향이 없다.

## 계약의 문제
없음.

## 확인하지 못한 것
- 실제 실행: gate, 변이의 실패, 시간.
- 스냅샷을 막는 보안 프로그램 아래의 동작(보고도 시험하지 않음).
- breakaway가 허용된 감싼 Job에서의 실행(자동 시험이 닿지 않음. base와 같다).
