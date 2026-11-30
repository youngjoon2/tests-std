# FU3-CONF 보고
- rev: 21 | package: FU3-CONF | status: done
- branch: pkg/FU3-CONF | commit: a624d79fd89195c8483808b10305466bb1eacc76 | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지 본문이다.

## 변경 요약
- 지시서의 문제(적합성 시험의 판정이 부하로 뒤집힘)는 고쳤다. 근거: hbs_cli 통합 시험 실행 파일을 기본 병렬로 세 번 돌렸고 모두 통과했다. 핵심 gate도 통과했다. 제품의 기한은 바꾸지 않았다(J78).
- `hbs_testkit`에 `supervise_alone(test_name, limits) -> Role`을 더했다.
  - 새 파일 `src/turns.rs`가 시험 프로세스마다의 차례(`Turns`, `Sharing`, static `TURNS`)를 둔다.
  - `supervise`는 공유 차례를 받는다. `supervise_alone`은 혼자 차례를 받는다.
  - 혼자 차례는 지금 쥔 공유 차례가 모두 돌아오기를 기다린다. 혼자 차례가 기다리거나 쥐어진 동안 오는 공유 차례는 기다린다. 그래서 혼자 사례가 뒤에 온 공유 사례에 계속 밀리지 않는다.
  - 기다림은 사건(차례를 돌려줌)으로 끝난다. 사례 한도에는 들지 않는다.
  - 차례는 Drop으로 돌려준다. 사례가 panic해도 돌아온다.
  - 작업자 쪽은 `supervise`와 같다. panic 문구의 함수 이름만 `supervise_alone`이다.
- 혼자 도는 시험은 열다섯이다.
  - `hbs_cli`(새 도우미 `support::supervised_alone`)
    - `pack_commands::shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`
    - `pack_commands::bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start`
    - `fx_conf`의 셋: `the_register_test_pack_and_the_modbus_tcp_template_pass_against_the_product_driver`, `modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause`, `the_failures_of_the_modbus_tcp_copies_read_in_english_when_english_is_selected`
    - 같은 꼴로 더한 셋(`pack_commands::external`): `explicit_trust_and_each_memory_vector_are_required_to_pass_command_conformance`, `the_reason_of_a_failed_memory_vector_is_in_the_console_language`(코드 명령 적합성, `command_test.rs`의 `LIMIT` 5 s), `the_two_file_python_template_binds_only_the_approved_interpreter_and_reports_a_failed_vector`(적합성 세션 `LIMIT` 5 s)
  - `hbs_link`의 `tests/conformance_process`에 있는 일곱(`conformance::runner::tests::…`). 그 파일의 도우미 `supervised`를 `supervise_alone`으로 바꿨다.
- 첫 핵심 gate가 다른 시험에서 떨어져서, 원인인 경합을 함께 고쳤다. 기한 문제가 아니다.
  - 떨어진 시험: `bench_run::interactive::dll_fault::blocked_vendor_call_and_failed_reopen_leave_the_station_channel_unconfirmed`.
  - 관찰: 붙잡혀야 할 `read_memory`가 `Issued { Done }`으로 끝났고, 기록에 `Unknown`이 없었다.
  - 원인: 대역 DLL(`hbs_testkit/src/t32_standin.rs`의 `arrival`)이 일지를 먼저 쓰고 그다음 선택 파일을 읽었다. 시험은 일지 줄을 본 뒤 선택 파일을 `attach return -19`로 바꾼다. 부하로 그 사이가 벌어지면, 이미 진입한 호출이 바뀐 선택을 읽었다.
  - 고침: 선택을 먼저 읽고(`selection()` → `Selection`) 그다음 일지를 쓴다. 반환 코드, 사건, 일지 줄은 앞과 같다.
  - 확인: `hbs_driver_t32` 시험 8개와 dll_fault 시험이 통과했다. 이 시험은 lead 로그 어디에서도 떨어진 적이 없었다.
- 문서(범위 안):
  - `docs/interfaces/hbs_testkit.md`: 근거 행, 2절 표면, 3.2절 1번(공유 차례), 11절의 문 닫힌 시험, 16절 「뒤에 바뀜」(대역의 차례), 새 18절
  - `docs/interfaces/hbs_cli.md`: FU3-ENG L2 줄에 「뒤에 바뀜」, 새 절 「꾸러미 FU3-CONF」
  - `docs/interfaces/hbs_link.md`: 새 절 「꾸러미 FU3-CONF」

## 수용 기준별 근거
1. 부하로 뒤집히지 않음: 기본 병렬(16 스레드)로 세 번씩 돌렸고 모두 통과했다. 로그는 `D:\hbstudio-wt\n1\target\fu3\runs\`에 있다.
   - `cargo test -p hbs_cli --all-features --test hbs_cli`
     - run 1: `test result: ok. 457 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 186.53s`
     - run 2: `test result: ok. 457 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 186.83s`
     - run 3: `test result: ok. 457 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 189.37s`
     - 대역 수정 뒤의 핵심 gate 안에서 한 번 더: `457 passed; 0 failed … finished in 192.16s`
   - `cargo test -p hbs_link --all-features --lib`: 세 번 모두 `test result: ok. 44 passed; 0 failed …`(5.20s, 3.80s, 4.40s)
   - 고치기 전의 기준선은 한 번 돌렸다: `457 passed … finished in 127.79s`. 이 PC에서는 그 한 번이 통과했다. main의 두 실패는 lead 로그에 있다.
   - 이 시험들이 기다리는 사건: 감독 쪽은 지금 도는 감독된 시험이 모두 차례를 돌려주기를 기다린 뒤 작업자를 띄운다. 작업자 안의 사건은 앞과 같다(`pack_test`의 반환, `run_bounded`로 띄운 `hbs.exe`의 끝).
   - 그 기한 안에 드라이버가 할 일:
     - `device.open` 5 s(`LIMIT`): 터널 열기, 신원 질의, 정상 열기
     - `device.safe` 5 s: 안전 쓰기와 그 확인(`*OPC?`)
     - `device.invoke` 4 s(`calls.rs`): 요청 바이트 쓰기와 상대의 답 읽기
     - 코드 명령: 띄우기, 교환, 끝이 각 5 s
2. 제품 코드와 상수: 바꾸지 않았다. 바꾼 `.rs`는 `crates/hbs_cli/tests/**`, `crates/hbs_link/tests/**`, `crates/hbs_testkit/**`(dev 전용 크레이트)뿐이다. `LIMIT`, 4000 ms, `command_test.rs`의 `LIMIT`은 그대로다.
3. 핵심 gate: 기본 설정으로 PASS(아래).

새 시험과 각 시험이 잡는 변이. 변이 셋은 손으로 확인했다(각각 실패).
- `turns::tests::an_alone_turn_waits_for_the_shared_turns_and_holds_back_the_shared_turns_asked_meanwhile`: 혼자 차례가 공유 차례 곁에서 잡힌다, 기다리는 혼자 차례보다 공유 차례가 먼저다, 혼자 차례를 쥔 동안 공유 차례가 잡힌다. 「기다리는 혼자 차례를 무시하는 공유 차례」 변이로 60 s에 실패하는 것을 확인했다.
- `turns::tests::shared_turns_are_held_together_and_alone_turns_one_at_a_time`: 공유끼리 직렬화된다, 혼자 둘이 동시에 쥐어진다.
- `turns::tests::the_turn_of_a_case_that_panics_is_given_back`: panic한 사례의 차례가 돌아오지 않는다.
- `supervisor::tests::the_alone_and_the_shared_cases_take_their_turns_of_the_test_process`: 실제 작업자로 본다(문 닫힌 시험 `alone_worker`, `shared_worker`).
  - 「`supervise_alone`이 공유 차례를 받음」 변이: 확인함. 120 s에 "the alone case did not wait for the held shared turn"으로 실패.
  - 「`supervise`가 혼자 차례를 받음」 변이: 확인함. "the shared case did not end beside a held shared turn"으로 실패.
  - 「차례를 받지 않음」 변이는 손으로 돌리지 않았다. 혼자 차례를 쥔 동안 공유 사례가 기다림 목록에 보여야 하는 단계가 잡을 것이다.
- `cases::supervise::an_alone_case_runs_its_body_in_a_worker_that_supervises_nothing_else`: 본문이 작업자가 아닌 곳에서 돈다, 거부 문구가 `supervise`를 적는다.

## 설계 결정과 이유
- 범위는 같은 시험 프로세스 안의 배타다. gate의 `cargo test`는 시험 실행 파일을 하나씩 돌린다. 관찰된 실패는 같은 바이너리 안의 병렬 시험 때문이었다(main `76d88d55`, 다른 빌드 없음). 그래서 프로세스 밖의 잠금(이름 있는 뮤텍스)은 두지 않았다.
- 무거운 시험끼리만 배타로 하지 않았다(J82의 문구보다 넓다). 로그에서 fx_conf 셋은 pack_commands보다 훨씬 앞서 끝났다. 실패한 `shipped_templates…`는 무거운 다른 시험과 겹치지 않았고, `scenarios::*`, `streams::*` 같은 다른 프로세스 시험과 겹쳤다.
- 쓰기 우선(혼자 차례가 기다리면 새 공유 차례도 기다림)을 골랐다. 혼자 사례가 끝없이 밀리지 않고, 제자리 근처에서 돈다. std `RwLock`의 우선 정책은 보장이 없어서 Mutex+Condvar로 직접 정했다.
- 잠금 독(poison) 처리: 잠근 동안 panic하는 코드가 없으므로 `PoisonError::into_inner`로 받는다. Drop 안에서 두 번째 panic이 나지 않게 하려는 것이다.
- 기다림 목록의 이름은 시험이 누가 기다리는지 보는 데 쓴다(`#[cfg(test)] seen_waiting`). 같은 이름과 공유 방식의 항목은 서로 같으므로 그 첫 항목을 지운다.
- 비용: hbs_cli 통합 시험이 한 번 128 s에서 187~192 s가 되었다(+60 s 안팎). hbs_link lib 시험은 1.6 s에서 4~5 s가 되었다. 공유만 쓰는 다른 크레이트는 동작이 같다(차례가 늘 비어 곧바로 받는다).

## gate 출력
```
[gate] Paths: 13 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Selection: owners of changed files [hbs_cli, hbs_link, hbs_testkit]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```
(첫 gate `target\fu3\gate-1.log`는 `[gate] FAIL [tests]: cargo test failed (exit 101)`였다. 원인은 위 dll_fault 경합이다. 고친 뒤의 gate가 `target\fu3\gate-2.log`다.)

## 계약과 다른 점, 남은 것
- 계약 47에 공개 함수 하나(`supervise_alone`)를 더했다. 범위가 `crates/hbs_testkit/**`와 `hbs_testkit.md`를 허락해 그 문서 18절에 적었다.
- 다른 시험 프로세스와 PC의 부하(다른 worktree의 gate, 빌드)는 막지 않는다. 그 부하가 크면 이 시험들도 기한으로 떨어질 수 있다.
- 감독되지 않은 인프로세스 시험은 혼자 사례와 함께 돈다.
- 같은 꼴로 남긴 것: 데모 팩 200 ms 기한에 기대는 `bench_run` 시험들(J75의 3, 보류). 적합성 시험이 아니어서 손대지 않았다.
- `hbs_testkit`를 dev 의존으로 쓰는 다른 크레이트는 핵심 gate가 고르지 않았다(의존 크레이트는 선택되지 않는다). 확인은 `hbs_driver_t32`(대역 DLL 사용)만 따로 돌렸다. 나머지는 전체 gate가 본다.
- 대역 차례 고침에는 결정적 변이 시험이 없다. 일지와 선택 읽기 사이에 끼워 넣을 고리가 없어서다. dll_fault 시험의 판정이 결정적이 된 것이 근거다.

## 의존성과 lock 변경
없음

## 문서에 고칠 것
- `docs/process/handover.md` 3.4절, 행 「제품 드라이버로 적합성을 돌리는 시험이 부하에서 기한으로 실패할 수 있음」(하지 않기로 함, J78의 1): 닫힘(FU3-CONF 병합 커밋)으로 바꾼다. 새 사실은 셋이다.
  - 그 시험 여덟과 `conformance_process` 일곱은 `hbs_testkit::supervise_alone`으로 같은 시험 실행 파일 안에서 혼자 돈다. 기한은 그대로다.
  - 다른 프로세스의 부하는 막지 않는다.
  - hbs_cli 통합 시험은 약 +60 s.
- `docs/architecture/code-map/io.md`
  - hbs_link 절(441행 근처): 「제품 드라이버로 돌리는 적합성 시험은 부하가 크면 그 기한으로 실패할 수 있다(판정 J78, 알려진 한계)」 → 그 시험은 혼자 돈다(FU3-CONF)
  - hbs_testkit 절
    - 표의 `src`: 16 파일, 4515줄
    - 모듈 표: `turns.rs` 행을 더한다(시험 프로세스마다의 차례: `Turns`, `Sharing`, `TURNS`)
    - `supervisor.rs`와 `lib.rs`의 대표에 `supervise_alone`을 더한다
    - `t32_standin.rs`: 선택을 읽은 뒤 일지를 쓴다
    - 157행·「입구」: 「프로세스를 띄우는 시험은 `supervise`(제품 기한이 판정하는 사례는 `supervise_alone`)로 감싼다」
- `docs/architecture/quality-rules.md` TS-11: 「감독기는 `supervise`다」에 `supervise_alone`(18절)을 덧붙인다.
- `docs/architecture/code-map/README.md` 245행(프로세스 시험 도구): `crates/hbs_testkit/src/turns.rs`를 더한다.
- `docs/spec/functional-spec.md` FS-PCK-5: 제품의 한계 문장은 그대로 참이다. 시험 쪽은 혼자 돈다는 사실과 `hbs_cli.md`의 「꾸러미 FU3-CONF」 참조를 더할 수 있다.

## 리드에게 요청
- 혼자 사례 때문에 hbs_cli 통합 시험이 한 번에 약 60 s 길어진다. 받아들일지 판단해 달라. 줄이려면 `external.rs`의 재생 상대 시험 셋(제품 드라이버가 아님)을 공유로 되돌릴 수 있다. 다만 그 셋도 5 s `LIMIT`에 묶인다.

REPORT FU3-CONF a624d79fd89195c8483808b10305466bb1eacc76 gate=PASS
