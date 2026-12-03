# REV-DBG-N 보고 (수정 회차 1)
- rev: 24 | package: REV-DBG-N | status: done
- branch: pkg/REV-DBG-N | commit: 57838c2d2547dc87056a372e817a191bd725437a | gate: PASS

## 변경 요약
결함마다 한 일:
- **F1 (고침, 판단: 벤치 길에도 같은 성질을 둔다).** `ANSWER_MARGIN`(100 ms)이 이제 TCP 길에도 걸린다(`crates/hbs_driver_gdb/src/backend.rs` `invoke`). 그래서 벤치에서도 드라이버가 호출 기한보다 100 ms 먼저 답하고, 잘린 답의 원문(`received_hex`)이 남는다. 어댑터의 기한 답(원문 없음)보다 먼저 가기 때문이다.
  - 까닭: 적합성이 통과시키는 원문 보존이 벤치에도 있게 하려는 것이다. 이 길은 판정의 정직성을 지키고 새 이름 붙은 한계를 만들지 않는다.
  - 새 시험 `native::a_cut_reply_on_tcp_ends_unknown_with_its_bytes_before_the_deadline`: TCP 루프백 상대가 잘린 답을 주면 호출은 `outcome_unknown`이고 `received_hex=2430312336`이 남는다.
  - 기존 `native` 시험 여덟도 통과한다.
  - 제품 동작이 바뀐 곳: TCP 길의 RSP 교환 기한이 호출 기한보다 100 ms 이르다. `hbs_driver_gdb.md`에 적었다.
- **F2 (고침).** 틀린 드라이버를 재생해 각 판정을 잡는 시험 셋을 `tests/conformance_process/rsp.rs`에 더했다.
  - `a_reply_with_a_wrong_checksum_must_be_neither_acknowledged_nor_taken`: 합계가 틀린 답에 `+`를 쓰는 드라이버(`rsp_fault_wait`)와, 그 값을 `done`으로 받아들이는 드라이버(`rsp_fault_answer`)를 실패시킨다.
  - `a_blocked_call_must_acknowledge_the_running_targets_console_output`: 도는 타깃의 막힌 `wait_halt`가 콘솔 출력에 확인 응답 대신 인터럽트를 쓰면 실패한다. 그 자리에 패킷을 쓰면 판정 전에 가상 타깃이 `acknowledgment`로 거부한다.
  - `a_run_state_that_differs_from_the_twin_fails_the_model_observation`: 명시 안전화 뒤 쌍둥이의 `state`가 가상 타깃과 다르면 「EOF state differs from independent twin at state …」로 실패한다.
  - 새 fixture: `fixtures/s14/debugger/rsp-bad-checksum-acked.transcript`, `rsp-bad-checksum-taken.transcript`, `rsp-blocked-console-wrong.transcript`, `rsp-safe-explicit.transcript`, `rsp-twin-wrong-state.transcript`.
- **F3 (고침).** `session::tests::the_safe_detach_after_a_loss_while_running_writes_nothing`를 더했다. `c`를 보낸 뒤 도는 중에 정지 답이 잘려 대응을 잃으면, `safe_detach`는 아무것도 쓰지 않고 `Unknown`을 낸다. 일지는 `$?#3f+$c#63`에서 끝난다.
- **F4 (고침).** `hbs_cli.md` 2927행을 지금 상태로 바꿨다. RSP 상대 복호와 binding 검사가 사례마다 진단을 내고, 골격은 REV-DBG-C 때의 것이었다고 적었다.
- **F5 (고침).** `peer_rsp.rs`: 날것의 `#`은 이제 늘 본문을 끝낸다. 그래서 `}` 바로 뒤의 `#`은 탈출 안에서 끝난 패킷이 되고 `checksum` 낱말로 거부된다.
  - 시험: `peer_rsp::tests::a_raw_hash_after_the_escape_ends_the_packet_inside_its_escape`. 탈출한 꼴 `}` 0x03은 본문 바이트로 받는다.
  - `conformance.md`의 거부 표에도 적었다.
- **6 (계약의 문제 둘을 이름 붙은 한계로).** `conformance.md`와 ADR 0068 결정 3에 둘을 더했다. 둘 다 판정이 바뀌지 않는 까닭을 함께 적었다.
  - **L-CONF-RSP-WRITE**
    - 쓰기, 중단점, `step`, `wait_halt`, `reg`는 쌍둥이 항목이 없어 독립 견줌이 없다.
    - 쓰기의 바이트를 잡는 손 바이트 벡터는 템플릿 드라이버 id에만 붙는다.
    - 판정이 그대로인 까닭: 노트로 드러나고, 통과 낱말은 `자기 시뮬레이션과 일치`이며, 쓰기와 읽기의 주소가 겹치면 실패한다.
  - **L-CONF-RSP-SAFEWAIT**
    - 터널 세션의 안전 항목은 가상 타깃의 답을 많아야 2 s(`TUNNEL_SAFE_REPLY`) 기다린다. 그래서 TCP 길과 다른 기한으로 돈다.
    - 판정이 그대로인 까닭: 명시 안전화의 답은 곧바로 오고, EOF 뒤에는 어느 길에서도 확인할 수 없다.
- 문서도 맞췄다: `conformance.md`, `hbs_link.md`, `hbs_driver_gdb.md`의 시험 목록, `fixtures/README.md`의 s14 표.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2431 file(s) from 58 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 757 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- F1로 벤치 TCP 길의 동작이 바뀌었다. 계약 변경으로 받아들일지는 주도 세션이 정한다.
- 검토가 「계약의 문제」로 든 나머지 넷은 손대지 않았다: 쌍둥이의 시작 상태, `-`의 재전송 글, 시험용 배치의 `dedicated_target`, 계약 fixture 수정. 이 회차 지시 밖이다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
없음.

REPORT REV-DBG-N 57838c2d2547dc87056a372e817a191bd725437a gate=PASS

## main 합침 (주도 세션 기록)
- main 9a3d3bd9를 합침(5ae06318, 충돌 둘: pack_commands/mod.rs의 mod 줄과 hbs_plan.md 끝 절, 둘 다 남김). 범위 파일 base를 9a3d3bd9로 옮김. 자기 gate PASS.
- REPORT REV-DBG-N 5ae063180f786c85890ee5dad577fa5679058d97 gate=PASS
