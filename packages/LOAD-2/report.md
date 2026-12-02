# LOAD-2 보고
- rev: 23 | package: LOAD-2 | status: done
- branch: pkg/LOAD-2 | commit: 278fd1ee43e3d3f6c4c9af92b3fa2d9fa9ab766c | gate: PASS

> 주도 세션이 옮김(요약).

## 변경 요약
- **원인.** 감독기는 원인이 아니다.
  1. **데모 팩의 `reply_timeout` 200 ms.** `direct_manual_scope_pins`, `explicit_safety_*` 셋, `uncredited_monitor_batches`, `required_target_is_checked_before_open`.
  2. **안전 전용 재시작의 기한 5 s.** `a_wrong_safety_readback_refuses_to_close`, `heartbeat_loss_after_an_unconfirmed_energized_run`.
     - 루프백 상대가 재시작 연결을 거절하면 Windows는 약 2 s 뒤에 알린다. 부하로 5 s를 넘었다.
     - 이 길에서 제품 결함 하나가 드러났다: 기한 뒤에 온 재시작 결과가 `internal error: engine refused host input: no safe-only restart is pending`이 되어 벤치 세션을 끝낸다.
  3. **적합성 `pack_commands::shipped_templates_…`는 그대로 둠.** 묶는 기한은 팩이 선언한 `reply_timeout`이고, 그 창은 판정 대상이다.
- **고침.** 제품 코드와 계약 상수는 그대로다.
  - `hbs_testkit`: `LoopbackPeer::close_later_connections()`, `later_connections()`. 뒤의 연결을 받자마자 닫아 재시작이 바로 실패하게 한다.
  - 1의 시험은 `patient_driver`를 쓰고, 2의 시험은 `close_later_connections()`와 `later_connections() == 1`을 본다. `heartbeat_loss`는 `restart_failed` 원인도 본다.
  - 문서: `hbs_testkit.md` 2·12.4절, `hbs_cli.md` 「꾸러미 LOAD-2」.

## 수용 기준별 근거
- **기제 재현(일시 계측, 커밋하지 않음).**
  - 답을 300 ms 늦추면 옛 시험 여섯이 지시서의 꼴로 떨어지고, 새 시험은 여덟 모두 통과한다.
  - 재시작을 늦추면 3.5 s에서는 새 둘이 통과하고, 4.5 s에서는 새 둘도 떨어진다.
- **부하(J122: 트리 전체 Idle, burner 8, 10분 이하, 3벌 동시).**
  - 새 코드 new-b: 576회 중 567회 통과. 실패 아홉은 제품 상수를 넘은 것이다(심장박동, 재시작 5 s).
  - 새 코드 new-a: 앞 360회 모두 통과. 뒤는 외부 포화 구간이었다.
  - 옛 코드 old-b: 200 ms와 재시작 꼴의 실패가 수십 회.
- **변이.** `later_connections_end_at_once_and_are_counted_only_when_asked`가 세지 않는 변이를 잡는다(0 ≠ 1로 실패함을 확인).

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
- 다섯째에 PASS였다(`hbs_cli` 468, `hbs_testkit` 62).
- 앞의 넷:
  - format
  - 자기 결함(잠금을 쥔 panic)
  - 부하로 떨어진 `exchange_faults` 셋
  - 부하로 떨어진 `watchdog_prior_read_faults_never_arm`

## 남은 것
- **제품: 늦은 재시작 결과.** 기한 뒤에 온 재시작 결과가 내부 오류로 벤치 세션을 끝낸다. 실장비의 느린 열기도 같은 길이다.
- **적합성 시험의 부하 의존.** `shipped_templates_…`, `bad_descriptors_…`, `fx_conf` 셋.
- **목록 밖의 같은 재시작 꼴.** `scratch_permit_runs_real_guard_and_reports_unconfirmed_readback`.
- **극심한 부하에서의 제품 상수 경계.** 재시작 5 s, 연결 기한, 심장박동 3 s, 받기 큐 16.

## 리드에게 요청
1. 늦은 재시작 결과를 다룰 꾸러미를 정해 달라.
2. 적합성 시험의 부하 의존을 어떻게 할지 정해 달라.
3. 계약 47 표면의 더함을 받아 달라.

REPORT LOAD-2 278fd1ee43e3d3f6c4c9af92b3fa2d9fa9ab766c gate=PASS