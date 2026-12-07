# P3-N2S 시뮬레이터 호스트가 세션과 집계를 돌린다 (N 차선, Opus, 별도 검토 한 번)

## 목표

`hbs-sim.exe`가 묶음 E(`device.session_start/update/read/stop`, `device.session_event`, 세션 항목이 든 안전 계획, 집계 읽기의 `basis`)를 쌍둥이(`hbs_sim`, 꾸러미 P3-N2T)로 돌린다. 전송의 코덱은 있다(P3-N3W). 지금은 모두 거절한다.

계약: `hbs_wire.md`의 「P3-C2」(특히 V7, V8)와 「P3-C2A」, `hbs_sim.md`의 「P3-C1」·「P3-C2A」와 시뮬레이터 호스트의 절, `hbs_cli.md`의 「P3-C2」의 「세션 메서드의 답」. 손 기준 `fixtures/s15/bundle_e/session.transcript`.

## 주도 세션이 정한 것

- 요청이 닿기 전에 스스로 끝난 세션의 갱신은 쌍둥이의 거부가 아니라 `done`과 그 끝 상태다(`hbs_cli.md`의 표).
- 쌍둥이가 `Err(Value)`를 낸 집계는 `failed`로 답하고 값을 짓지 않는다.
- 동작의 `secret` 인자는 표지가 있는지만 보고 받는다(`hbs_sim.md`의 「비밀 인자」).

## 범위 밖

엔진, 링크, 어댑터(벤치), 기록 판 7. 계획의 `not-in-this-stage`는 그대로다: 테스트에서는 아직 세션을 쓸 수 없다.

## 수용 기준

1. `session.transcript`의 재생이 손 기준과 같다.
2. 스스로 끝난 세션의 사건이 그 가상 순간에 서고(V7, V8), 한 세션에 하나다. 안전 계획과 `device.safe`가 살아 있는 세션을 먼저 멈춘다. 한 채널에 동작 항목이 둘인 계획의 답이 그 채널을 항목마다 든다.
3. 세션이 없는 연결의 바이트는 그대로다(있는 시험 통과).
4. 핵심 gate PASS.

변이를 돌리거나 대조표를 만들지 않는다. 문서는 바뀐 동작의 줄만 고친다. 계약이 정하지 않은 것을 만나면 멈추고 보고한다. 보고는 마지막 메시지에 스무 줄 안팎이고 마지막 줄은 `REPORT P3-N2S <커밋> gate=PASS|FAIL`이다.
