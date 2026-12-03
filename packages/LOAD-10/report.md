# LOAD-10 보고
- rev: 24 | package: LOAD-10 | status: done (3번은 제품 쪽 결정이 필요해 시험 쪽 완화까지만 했다. 「리드에게 요청」 1)
- branch: pkg/LOAD-10 | commit: 6f599af84875f821d3fa19cfcc1e15c2394d5ae9 | gate: PASS

## 변경 요약
- **1. gdb `a_cut_reply…`: 이제 실시간 경주를 하지 않는다.**
  - 원인: 시험이 루프백 상대를 잘린 답(`+$01#6`) 뒤에 조용하게 두고 호출 기한을 400 ms로 주었다. 드라이버는 300 ms에 교환을 끝내고(`ANSWER_MARGIN` 100 ms) 원문과 함께 답한다. 어댑터는 콜백이 400 ms를 넘겨 돌아오면 `device callback returned after its deadline`을 낸다. 그래서 판정이 Idle 시험 트리의 스레드 지연 100 ms에 달려 있었다. 제품 상수는 맞다고 보고 바꾸지 않았다.
  - 고침: 성질을 두 시험으로 나눴다.
    - 새 단위 시험 `backend::tests::a_cut_reply_ends_the_exchange_100_ms_before_the_call_deadline_with_its_bytes`(`src/backend.rs`). 시계 없는 가짜 채널 위에서 `Backend::invoke`를 부른다. 본다: 쓰기 기한이 정확히 `end - 100 ms`(손 값), 모든 읽기 기한이 그 이하, 결과가 `OutcomeUnknown`과 받은 바이트 `$S05#b`, 쓰기는 한 번. 기다림이 없다.
    - 프로세스 시험 이름을 `native::a_cut_reply_on_tcp_ends_unknown_with_its_bytes`로 바꿨다. 이제 상대가 잘린 바이트 뒤에 연결을 닫는다(`loopback_disconnect`). TCP 길에서 원문 보존(`received_hex=2430312336`)과 다시 쓰지 않음(일지 `$?#3f+$m1000,1#8b`)을 경주 없이 본다.
- **2. std 터널·루프백 사례에 인내 사본을 썼다.**
  - `Layout::patient`: 기술 파일의 `reply_timeout`(200/250 ms, 정확히 하나)을 `"30 s"`로 바꾸고 손 다이제스트 `PATIENT`를 쓴다.
  - 손 다이제스트는 sha256sum+sed와 .NET SHA-256 두 도구로 계산했다. 두 도구 모두 바꾸지 않은 팩의 기록값을 그대로 냈다. 데모 값은 cli `Case::patient_driver`의 값과 같다.
  - 바꾼 시험: `actual_loopback_…`, `stream_samples_…`, `scpi_…`(scpi_supply와 hex_relay), `rtu_requires_…`, `rejected_identification_…`(손 다이제스트 `39281ee3…`로 새로 냄), slcan 셋.
  - 응답 기한이 사례의 뜻이라 둔 것: `mismatched_and_absent_…`(없는 답, 그리고 `nonsense\n`은 터미네이터 `\r\n`이 없어 기한이 끝낸다), `an_opc_step_…`, `full_safe_write_…`(EOF 뒤 OPC가 기한으로 끝남. 30 s면 EOF 기한과 경주한다), 1 s 손 팩(health/drain/register), `relay_eof`, 제품 팩 다섯의 초기화.
- **3. cli `callback_faults`: 원인을 가르고 완화했다. 결정적인 고침은 아니다.**
  - 원인(일시 계측으로 확인, 커밋하지 않음): 엔진의 명령 호출 기한 5 s 안에 호스트가 팩 프로세스(`sample.exe`, 방금 복사한 hbs-peer)를 띄운다(`PackProcess::open`, `Bound::Deadline`).
    - 시작 답에서 팩 프로세스 `main`까지: 부하 아래 중앙값 1.4 s, 99 %가 4.5 s, 최대 5.3 s. 그 뒤 콜백이 장비에 닿기까지 0.03~0.3 s, 일지 fsync는 1~100 ms.
    - 떨어진 사례 7개는 모두 5 s 안에 팩 프로세스가 `main`에 이르지 못했다.
  - 완화: `install_pack`이 복사한 팩 exe를 실행 전에 한 번 입력 없이 띄우고(`warm`: 끝 코드 0, stdout과 일지가 빔) 그 일지를 지운다.
    - 같은 때 견줌: 시작 중앙값 2.0 → 1.3 s, 99 % 4.9 → 3.8 s. 실패 2/79 → 0/78.
    - 시작 자체는 여전히 기한 안에 있다.
- 문서: `hbs_driver_gdb.md`(51행의 시험 이름 「뒤에 바뀜」, 「꾸러미 LOAD-10」 절), `hbs_driver_std.md`, `hbs_cli.md`에 「꾸러미 LOAD-10」 절.

## 수용 기준별 근거
부하 조건: 부하 스크립트, burner 8개, 시험 트리를 모두 Idle로 띄웠고 한 번 7~8분이다. 다른 worktree의 gate와 시험도 함께 돌았다. 옛 실행 파일(base로 지음)과 새 실행 파일을 같은 때 돌렸다.

| 대상 | 옛 코드 | 새 코드 |
|---|---|---|
| gdb `a_cut_reply…`, 부하 A | 6/109 실패 | 0/120 |
| gdb `a_cut_reply…`, 부하 B | 36/145 실패 | 0/132 |
| std `runtime::`, 부하 A | 0 | 0 |
| std `runtime::`, 부하 B | `stream_samples_…` 2/16 실패(열기 신원이 200 ms로 끝남) | 0 |
| cli `callback_faults`·`commands`, 부하 C | 2 실패 | 0 |
| cli 전체 `bench_run::`, 부하 C | 2 실패 | 0 |

- std 부하 B에서 `five_shipped_…`는 옛 것 3, 새 것 4로 사례 한도에 걸렸다. LOAD-9가 이미 고친 시험이다.
- cli 부하 B(cli 전체 한 줄)에서는 `callback_faults`가 같은 꼴로 떨어졌다(셋이 한 회차에 함께 떨어진 회차들).
- 잡는 변이
  - gdb 단위 시험: 여유를 없앤 변이(`exchange_end = end`)를 실제로 넣어 돌렸고, 쓰기 기한이 100 ms 어긋나 떨어졌다.
  - 그 밖에 잡는 것: 원문 손실, 다른 결과, 요청 재전송.
  - gdb 프로세스 시험: TCP 길의 원문 손실, 읽기 재전송.
  - std: 단언이 그대로라 잡는 변이도 같다. 다이제스트가 틀리면 초기화에서 떨어진다.
  - warm: 시작이 실패하거나 일지가 비지 않으면 떨어진다.
- 핵심 gate PASS.

## 설계 결정과 이유
- gdb: 제품의 100 ms 여유는 성질 자체(드라이버의 답이 어댑터의 답보다 먼저 감)라 바꾸지 않았다. 그 여유는 정확한 Instant 비교로 보았다.
- 단위 시험은 bin 크레이트 안에 있다. `Backend` 내부가 bin에만 있기 때문이다. 팩은 scratch 폴더에 fixture로 짓는다.
- cli: 결정적으로 고치려면 제품을 바꿔야 해서 지시대로 멈췄다. 시험 쪽 완화만 넣었고, 효과와 한계를 문서에 적었다.

## gate 출력
```
[gate] Clippy pass: all targets
[gate] Compiled sources: 1695 file(s) from 34 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 632 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 제품 상수와 계약은 그대로다. gdb 프로세스 시험의 이름이 바뀌었다(`_before_the_deadline`을 뺐다).
- cli 명령 호출 기한 안의 팩 프로세스 시작은 남는다. 더 무거운 부하에서는 떨어질 수 있다.
- 부하 C에서 cold 쪽에 `streams::retired_alarm_messages_…`가 2회 떨어졌다. 범위 밖이라 보지 않았다.
- `dll_fault::blocked_vendor_call…`의 실패는 계측 때 exe를 옮겨 생긴 것이다(옆에 `hbs_testkit.dll`이 없음). 실제 결함이 아니다.
- LOAD-9(pkg/LOAD-9, 아직 병합 전)와 겹친다.
  - std: LOAD-9가 `scpi_…`를 둘로, slcan `safe_only_…`를 셋으로 나눴다. 합칠 때 나뉜 사례에서도 `Layout::patient`를 쓴다.
  - 문서: 두 꾸러미 모두 `hbs_driver_std.md` 끝에 절을 더했다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. cli 명령 호출의 결정적 고침을 정해 달라. 길은 둘이다.
   - 팩 프로세스의 시작과 인사를 호출 기한 밖으로 옮긴다(예: 실행이나 무장 때 미리 띄움).
   - 시험이 그 시작을 기다릴 제품 쪽 자리를 둔다.
   - 둘 다 이 범위(tests, testkit) 밖이다. 지금의 `warm`은 그때까지의 완화다.
2. LOAD-9와 합칠 때 위 「겹침」대로 해 달라.

REPORT LOAD-10 6f599af84875f821d3fa19cfcc1e15c2394d5ae9 gate=PASS

## main 합침 (주도 세션 기록)
- main e69884a4를 합침(59e63584, 충돌은 std runtime/mod.rs의 나뉜 scpi 사례와 hbs_driver_std.md, 나뉜 사례에도 patient). 범위 파일 base를 e69884a4로 옮김. 자기 gate PASS.
- REPORT LOAD-10 59e635848bcccfc50d2d3a6da168b052e524e6e7 gate=PASS
