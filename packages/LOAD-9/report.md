# LOAD-9 보고
- rev: 24 | package: LOAD-9 | status: done
- branch: pkg/LOAD-9 | commit: 88654679e68420035bdc63ae53d312a5222b97f0 | gate: PASS

## 변경 요약
- **원인(J191).** 코드 결함이 아니다. 한 사례에 일이 너무 많이 묶여 있었다. `runtime::five_shipped_packs_…`는 사례 하나(30 s) 안에서 팩 다섯을 잇달아 처리했다. 팩마다 드라이버 exe와 팩을 새 자리에 복사하고 드라이버를 두 번 띄운다. 쉬는 PC에서는 3.6~5.4 s, 부하 아래에서는 평균 25~27 s였고 한도에 걸렸다. 사례 시간은 사본 수와 드라이버 실행 수에 비례했다.
- **고침.** LOAD-7과 같은 방식이다. 한 사례 안의 팩 사본(또는 세션)마다 사례를 하나씩 두었다. 단언, 손 바이트, 사례 한도(30 s, 45 s), 제품 기한과 상수, 시험 환경은 그대로다. `supervise_alone`은 쓰지 않았다. 문제는 사례 안의 일의 합이었고 제품 기한이 아니었다.
  - hbs_driver_std
    - `runtime::shipped::<팩>_initializes_with_exact_bytes_and_rejects_a_wrong_digest` 다섯(새 파일 `tests/runtime/shipped.rs`).
    - relay_eof: 가족마다 하나씩 둘. 손 파일의 가족이 정확히 `[ascii_relay, hex_relay]`인지 사례마다 본다.
    - MBAP: 세션마다 하나씩 셋. 세션 목록 단언은 남겼다.
    - mismatched/absent: 둘.
    - scpi/hex: 둘.
    - slcan safe_only: 셋.
  - hbs_driver_t32
    - `dll_admission` 넷, `selected_dll_errors` 넷, `the_native_driver_uses_the_test_dll…` 셋, `native_symbols` 셋.
    - template `the_completed_template_opens_and_the_shipped_one_loads_no_library` 셋.
    - `tests/states.rs` 주석의 시험 이름도 고쳤다.
  - hbs_driver_gdb
    - `refused_lost_cancelled_and_disconnected_…` 넷, `native_symbols` 셋.
- **문서.** `docs/interfaces/hbs_driver_std.md`에 「꾸러미 LOAD-9」 절을 새로 썼다(원인, 고침, 고른 기준, 둔 것, 근거).
- 시간 계측은 testkit에 일시로 넣었다가 되돌렸다. 커밋하지 않았다.

**표: 범위 안 크레이트의 짧은 한도(60 s 이하).** 쉬는 PC 값은 다른 worktree의 gate가 돌던 때 한 번 잰 것이다. 부하 값은 가장 긴 사례다(Idle, burner 8, 9분씩 다섯 번).

| 시험 | 한도 | 쉬는 PC | 부하 | 처리 |
|---|---|---|---|---|
| std `five_shipped_…` | 30 s | 5.4 s | 30.4 s(한도) | 고침 |
| std relay_eof / mbap / mismatched / scpi+hex | 30 s | 1.9~2.7 s | 22.8~28.6 s | 고침 |
| std slcan safe_only(세션 셋) | 30 s | 1.7 s | 13.6 s | 고침 |
| t32 dll_admission / selected_dll / native_driver / native_symbols / template completed | 45 s | 3.8~6.8 s | 24.6~27.0 s | 고침 |
| gdb refused_lost / native_symbols | 45 s | 2.0~2.7 s | 21.0 / 16.3 s | 고침 |
| std 사본 하나·세션 하나 열여섯, startup 둘 | 30 s | 0.9~1.9 s | 18~21 s(PC 전체 멈춤 구간에 모든 시험이 함께 늘었다) | 둠 |
| t32 `eof_while_a_vendor_read…`, `debugger_state_vector…` | 45 s | 7.1 / 2.5 s | 17.2 / 20.3 s | 둠 |
| gdb `adapter_uses_hand_rsp…`(가장 가까운 남은 것), `a_cut_reply…` 등 | 45 s | 1.4~1.7 s | 19.9 / 10.3 s | 둠 |
| simhost `PROGRAM`(hbs-sim 한 번): `twins::a_safe_entry_that_overflows…` | 30 s | 6.5 s | 16.2 s(0.54) | 둠(아래) |
| cli `gate/rehearsal` `LIMIT` | 55 s | 5.6 s | 15.4 s | 둠 |
| cli `PROGRAM`(hbs.exe 한 번, `streams` 등) | 60 s | 10.5 s | 10.5 s | 둠 |
| cli `bench_run::interactive` 소유자 세션(start_bounded) | 60 s | 17.1 s | 22.9 s | 둠(제품 기한 대기가 대부분이다) |
| link conformance/gate, adapter serving·contract, cmd_calc, transport tcp, rpc process, testkit started | 30~60 s | 0.1~5.4 s | 7.5~21.9 s(0.37 이하) | 둠 |
| testkit 자체 시험(2 s, 10 s 한도) | 의도된 한도 | — | 한도 그대로 | 해당 없음 |

## 수용 기준별 근거
- **부하 아래 실패 수(옛 코드, 사례 한도).** 부하 스크립트, burner, 시험 트리를 모두 Idle로 띄웠고 burner 8개, 한 번 9분이었다(J122).
  - 옛 실행 파일만 돌린 때: `five_shipped_…` 10/32회.
  - 옛 것과 새 것을 같은 때 함께 돌린 두 번:
    - 옛 `five_shipped_…` 8/31, 4/16. 평균 27.1 s, 25.8 s.
    - 새 shipped 다섯: 0/245 사례, 0/125 사례. 평균 6.0~6.8 s, 가장 길게 12.5 s.
    - 나눈 다른 시험: 옛 평균 9~19 s가 새 사례마다 4~7 s가 되었다.
  - 새 코드에서 사례 한도로 떨어진 것은 없다. t32는 옛 것과 새 것 모두 0이었다.
  - 범위 안 나머지 크레이트 14개 실행 파일(adapter, cmd_calc, link, transport, rpc, testkit, simhost, cli lib, cli `streams`, engine_client)도 부하 아래에서 돌렸다. 실패 0이었다.
- **각 새 시험이 잡는 변이.** 옛 단언을 그대로 옮겼으므로 잡는 변이도 같다. 다만 이제 사본이나 세션 하나에 대해 잡는다.
  - shipped: 팩의 initialize 답에 어댑터나 다이제스트가 빠짐, 틀린 다이제스트로 성공함, 초기화 전 open을 받음.
  - relay_eof와 MBAP의 목록 단언: 손 파일에 가족이나 세션이 늘거나 빠지면 떨어진다. 나눈 뒤 돌지 않고 남는 사례가 생기지 않는다.
- **핵심 gate: PASS.**

## 설계 결정과 이유
- **고른 기준.** 한 사례에서 팩 사본을 여럿 쓰는 시험은 모두 나눴다. 사본 하나에서 세션을 여럿 도는 시험은 옛 코드가 부하 아래에서 한도의 45%를 넘은 것만 나눴다(slcan safe_only, t32 selected_dll·native_driver, gdb refused_lost). 그 밖은 위 표의 시간으로 두었다.
- **혼자 돌리기는 하지 않았다.** 다른 시험 프로세스를 막지 못하고, 걸린 것은 제품 기한이 아니라 사례 안의 일의 합이었다.
- **한도는 늘리지 않았다.**

## gate 출력
```
[gate] Clippy pass: all targets
[gate] Compiled sources: 833 file(s) from 28 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 205 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **계약 표면은 그대로다.** 시험 이름만 바뀌었다(하나가 여럿이 됨).
- **사례 한도가 아닌 실시간 실패(부하 아래, 고치지 않음).**
  - **gdb `native::a_cut_reply_on_tcp_ends_unknown_with_its_bytes_before_the_deadline`(REV-DBG-N에서 새로 들어옴).** 옛 코드 4/29, 6/28, 새 코드 9/29로 실패했다. 이 꾸러미가 바꾼 시험이 아니다.
    - 실패 글: `device callback returned after its deadline`.
    - 원인: 드라이버의 답과 어댑터의 기한 답이 제품 상수 `ANSWER_MARGIN` 100 ms 차이로 경주한다(`hbs_driver_gdb/src/backend.rs`). 호출 기한을 늘려도 이 여유는 그대로다. 제품 쪽 결정이 필요하다.
  - **std 터널 사례: 팩 `reply_timeout`(200~250 ms) 안에 시험이 입력을 넣지 못함(`absolute exchange deadline`).** 옛 코드와 새 코드에서 25회에 한 번꼴이었다.
    - 해당 시험: `scpi_…`, slcan BEL 사례, `actual_loopback_…`.
    - LOAD-6의 patient 사본(복사본의 응답 기한 늘리기와 손 다이제스트)으로 다룰 수 있는 꼴이다. 기한이 사례의 뜻과 얽힌 것도 있어 이 꾸러미에서는 하지 않았다.
  - **cli `bench_run::interactive::callback_faults`의 셋이 한 회차에서 함께 떨어졌다(1/4회).** 원인은 제품의 외부 명령 기한 5 s(`external command deadline elapsed`)이고, 그 뒤 시험의 일지 대기 60 s도 지났다. LOAD-5·6과 같은 꼴이다.
- **simhost `twins::a_safe_entry_that_overflows…`.** hbs-sim 한 번의 실행이 부하에서 16.2/30 s였다.
  - 그 일은 제품 상수 `MAX_PENDING_EVENTS`(65 536)를 넘기기 위한 홍수 모델이다. 나눌 수 없어 그대로 두었다.
- **범위 밖이라 보지 않은 것.** J193의 `hbstudio`(gpui) 실제 엔진 실행 시험(`fx_newprj`, `stage6::author` 등). 그 밖의 비gpui 크레이트 가운데 범위 파일에 없는 것(hbs_agent, hbs_knowledge_mcp, hbs_machine_store, hbs_run_store, hbs_control_mcp의 30~60 s 한도)과 범위 크레이트의 `src/` 안 시험.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. 시험을 나눈 것을 받아 달라.
2. 범위 밖 문서의 옛 시험 이름을 고쳐 달라.
   - `docs/interfaces/safety-gate.md` 228행: `ascii_and_hex_eof_finish_all_eight_channels_…`
   - 같은 파일 247·248행: `refused_lost_cancelled_and_disconnected_…`
   - 같은 파일 249·250행: `selected_dll_errors_…`, `dll_admission_fails_…`, `the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof`
   - `docs/interfaces/hbs_driver_t32.md` 28행: `template::the_completed_template_opens_and_the_shipped_one_loads_no_library`
   - `docs/interfaces/hbs_driver_gdb.md` 27행: `native::refused_lost_cancelled_and_disconnected_…`
   - 새 이름은 `hbs_driver_std.md`의 「꾸러미 LOAD-9」 절에 있다.
   - 코드 지도에 `tests/runtime/shipped.rs`를 적어야 하면 그것도 부탁한다.
3. gdb `a_cut_reply…`의 100 ms 여유 경주(부하에서 20~30% 회차 실패)를 다룰 길을 정해 달라. 제품 상수라 이 꾸러미는 손대지 않았다.
4. std 터널 사례의 팩 기한 꼴과 cli `callback_faults`의 외부 명령 5 s 꼴을 다룰 후속(LOAD-6식 patient 사본)을 정해 달라.

REPORT LOAD-9 88654679e68420035bdc63ae53d312a5222b97f0 gate=PASS
