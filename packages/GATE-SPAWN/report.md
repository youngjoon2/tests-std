# GATE-SPAWN 보고 (에이전트가 파일을 쓰지 못해 주도 세션이 마지막 메시지에서 옮김)
- rev: 25 | package: GATE-SPAWN | status: done
- branch: pkg/GATE-SPAWN | commit: 9075977c7b50cbdbe39cdad768a816aa47ab2af6 | gate: PASS

## 변경 요약
- `hbs_rpc`와 `hbs_testkit`은 PC 전체의 스레드 목록(ToolHelp)을 훑지 않는다. 막 띄운 자식의 핸들로 스레드만 담은 프로세스 스냅샷(`PssCaptureSnapshot`)을 찍어 읽는다.
- 연 스레드가 그 자식의 것인지 `GetProcessIdOfThread`로 본 뒤에만 깨운다(앞에는 없던 확인). 멈춘 스레드가 없으면 실패다(앞에는 성공으로 쳤다).
- 띄우는 차례(멈춘 채 생성 → Job 등록 → 깨움), 생성 플래그, `std::process::Command`, `Cooperative`의 길은 그대로. 실패 때 거두기는 크레이트마다 `start_suspended` 하나로 모음.
- 계약 문서: `hbs_rpc.md`의 「종료 정책」과 기능 목록, `hbs_testkit.md` 1·4·11절.

## 수용 기준별 근거
1. 두 크레이트에서 ToolHelp 호출을 지움. Pss 함수의 속은 볼 수 없어 측정으로 확인(4).
2. 변이(모두 소스를 고쳐 실패를 확인하고 되돌림)
   - Job에 넣기 전에 깨움: 새 `hbs_rpc` `a_child_its_job_refuses_never_runs_and_is_the_only_one_ended`, 새 `hbs_testkit` `a_program_its_job_refuses_never_runs_and_is_the_only_one_ended`
   - 멈추지 않고 띄움: 있던 시험 여럿(`transport::owned_tree_explicit_drop_and_owner_process_exit_reap_descendants`, `cases::breakaway::a_program_run_bounded_starts_cannot_start_a_process_outside_its_job` 등)
   - Job에 넣지 않음: 있던 `hbs_rpc` 시험 일곱(`hbs_testkit`은 돌리지 않음)
   - `SafeOnEof`에 kill-on-close: 있던 `transport::safe_eof::abrupt_owner_exit_preserves_safe_children_and_kills_owned_children` 등 셋
   - 실패 때 거두지 않음: 첫 줄의 둘, 새 `a_child_that_did_not_wait_to_join_its_job_is_refused_and_ended`, `a_program_that_did_not_wait_to_join_its_job_is_refused_and_ended`
   - 스레드의 주인을 확인하지 않음: 새 `a_thread_of_another_process_is_never_resumed`(두 크레이트)
3. `transport::argv_unicode_environment_and_hidden_console`을 세 정책 모두로 넓힘. `cases::peer::it_replays_a_script_and_journals_what_it_got`에 따옴표·역슬래시·빈 인자. 상속 환경은 앞과 같이 `Cooperative`만.
4. 시간(스레드 약 9,000개, 다른 worktree의 일이 함께 돎): 찾아 깨우기 하나씩 80 → 0.19 ms, 14개 함께 355 → 0.17 ms, 스레드 4,000개를 더한 뒤 169 → 0.18 ms·617 → 0.18 ms, 생성과 깨움 전체 97 → 9 ms(탐침 프로그램으로 잼, Job 등록 빠짐). `hbs_cli` 통합 시험 543개 292·288 → 232·240 s(어림). 제품에서 엔진이 뜨는 시간은 재지 않음.
5. `hbs_rpc.md`의 이름 붙은 한계 셋: 멈춘 스레드가 없으면 오류(다른 프로그램이 먼저 깨웠다면 Job 등록 뒤에 이미 돌았을 수 있음), 다른 프로그램이 겹쳐 멈춘 자식은 그것이 풀 때까지 멈춤(앞과 같음), 스냅샷을 막는 보안 프로그램 아래에서는 띄우지 못하고 오류(시험하지 않음).
6. 핵심 gate PASS.

## 설계 결정과 이유
- `CreateProcessW`를 직접 부르지 않음(명령줄·환경·파이프를 손으로 지어야 하고 `std`의 상속 잠금을 나눌 수 없음). `std`의 `main_thread_handle`, `ProcThreadAttributeList`는 1.98.1에서 nightly. Pss 함수는 문서에 있는 kernel32 함수(이번에 문서를 열어 보지는 않음).

## gate 출력
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)

## 계약과 다른 점, 남은 것
없음.

## 의존성과 lock 변경
`crates/hbs_rpc/Cargo.toml`의 `windows` 기능: `Win32_System_Diagnostics_ToolHelp`를 빼고 `…_ProcessSnapshotting`, `…_Debug`, `Win32_System_Kernel`을 더함. `Cargo.lock`, `vendor\` 그대로.

## 리드에게 요청
없음.