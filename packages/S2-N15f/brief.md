# S2-N15f 후속: `hbs_simhost` (사건 꺼내기의 자리, `device.safe`의 넘침, 파생 사건의 구독, 검토의 경미 결함)
- package: S2-N15f | 단계: 2 | 물결: 4(후속) | 차선: N

## 문제

S2-N15(`hbs_simhost`)가 별도 검토 PASS로 병합되었다. 검토의 경미 결함 여섯(F1~F6, `S2-N15\review.md`)과 계약의 문제에 대한 주도 세션의 답(`S2-C\decisions.md` 48절의 1~5)이 남았다. 이 꾸러미가 그것을 닫는다.

## 목표

- 결정 48절의 1~5가 본문과 `hbs_sim.md`에 있다:
  1. `sim.advance`의 모든 바뀌는 순간마다 세계의 사건을 꺼낸다. 살아 있는 구독이 있든 없든 같다. 시간이 갈 수 있는지가 구독에 기대지 않는다. 21.2절의 글과 지금의 답을 박은 시험(`twins::the_host_takes_the_events_of_every_call_...`의 "seven")을 맞춘다.
  2. 21.1절의 3을 읽기 인자가 있는 계약의 꼴로 넓힌다(5.5절의 1, `s2_flash`).
  3. `device.safe` 안의 `EventOverflow`는 요청 전체를 거부하지 않고 이미 지령한 항목을 되돌리지 않는다. 항목마다 답한다(`Ok(Done)`이 아니면 `commanded: false`와 그 까닭). 안전 경로에서 한 안전화는 되돌리지 않는다.
  4. 파생 사건 읽기의 구독은 `unsupported`와 그 까닭으로 답한다.
  5. 17절과 27절 머리의 "확인을 기다린다"를 사실로 고친다(H36~H41은 결정 40절이 확인했다).
- 검토의 F1~F6을 고친다(실패 방식은 `review.md`의 같은 번호).

## 필독

- `D:\hbstudio-wt\coord\packages\S2-N15\review.md`, `report.md`, `S2-C\decisions.md` 33절의 5, 34절, 40절, 47절의 7, 48절.
- `docs\interfaces\hbs_sim.md` 17~27절, `hbs_wire.md` 17절, 20절.

## 계약과 접점

- 범위는 `hbs_simhost`와 `hbs_sim.md`뿐이다. 기준 대화록과 fixture는 고치지 않는다. 바뀐 규칙이 기준 대화록과 다르게 답해야 하면 멈추고 보고한다.
- 시험은 실제 장비나 포트를 열지 않는다. 프로세스 시험은 testkit의 한도 있는 감독기로 띄우고 사건으로 촉발한다.

## 수용 기준

1. 결정 48절의 1~4마다 그 규칙이 깨지면 실패하는 시험이 있다(특히 3: 사건을 많이 내는 안전 항목에서 앞 항목이 지령된 채로 남고 요청이 `rejected`가 아니다).
2. F1~F6이 닫혔다.
3. 핵심 gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N15f\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
