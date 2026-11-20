# S1-F3 단계 전체 검토의 수정 (N 차선: hbs_sim, hbs_simhost, hbs_cli, hbs_rpc)
- package: S1-F3 | 단계: 1 | 물결: 단계 끝(수정) | 차선: N

## 문제

1단계 단계 전체 검토(`D:\hbstudio-wt\coord\packages\S1-R\review.md`)가 아래 결함을 찾았고 주도 세션이 받아들였다(`S1-R\decisions.md`). 결함의 글(위치, 어긴 것, 실패 방식)은 `review.md`에 있는 그대로다.

- **arch-1** `hbs_sim`의 `World::advance`가 한 호출에 지나는 활성화 수에 상한이 없다. 짧은 `after`로 스스로를 다시 거는 규칙이면 `hbs-sim.exe`가 답하지 않고 오래 돈다.
- **safety-3** `hbs_cli`의 abort 경로(저장·엔진 오류 뒤 안전화, `hbs_cli.md` 6.1절과 18절 14)를 지나는 시험이 없다.
- **safety-2, honesty-3** abort가 보낸 `device.safe`의 답이 `done`이 아니거나 알아듣지 못한 답이거나 `commanded`가 거짓이어도 아무 데도 보이지 않는다.
- **honesty-1, safety-5** `device.safe` 답에 같은 채널이 두 번 오면 받아들여지고, 끝 상태가 항목의 차례에 달린다.
- **honesty-2** 상대가 끝난 직후의 쓰기가 `Closed`로 거절되는데 끝 이유가 아직 정해지지 않았으면 `transport`로 적힌다.
- **tests-2** `initialize`의 `host.version`이 받은 `tool_version`이라는 것을 보는 시험이 없다.
- **tests-3** 홍수 시험 둘이 상대의 상대 속도에 기댄다.
- **arch-4** `hbs_rpc`의 이유 없는 `allow` 속성.

## 목표와 정한 것

- **arch-1.** 한 `advance`가 지나는 활성화 수에 코드 상수 상한을 둔다. 넘으면 세계는 그대로이고(8절) 오류로 답한다. 오류는 `SimError`의 기존 갈래가 맞으면 그것을, 아니면 갈래 하나를 더하고 보고한다. 시뮬레이터는 그 오류를 묶음 A의 기존 오류 종류로 옮긴다(전송의 새 낱말은 없다: 묶음 A 동결 앞). 상한의 값과 이유는 상수 주석에 적는다. 상한을 넘는 모델로 `hbs-sim.exe`가 한도 안에 오류 답을 하고 입력 끝에서 나가는 프로세스 시험이 있다.
- **safety-3.** 역할을 연 뒤 기록 쓰기가 실패하는 실행(재생 상대와 기록 잠금)과 엔진 오류의 실행에서, 상대의 일지로 연 역할마다 `device.safe`(긴급 칸), 그다음 `device.close`, `shutdown`이 나갔고 종료 코드가 4임을 보는 시험이 있다.
- **safety-2.** abort의 `device.safe` 답이 `done`이 아니거나(오류 답, 알아듣지 못한 답) `commanded`가 거짓인 채널이 있으면 stderr에 그 역할과 답의 종류와 자세한 것(또는 원문), 확인되지 않은 채널을 한 줄씩 쓴다. 글은 `hbs_cli`의 메시지 표에 둔다. 기록에는 아무것도 더 쓰지 않는다(6.1절). 시험이 있다.
- **honesty-1.** 같은 끝점과 채널을 두 번 든 `device.safe` 답은 알아듣지 못한 답이다(받은 원문). 시험이 있다.
- **honesty-2.** `Closed` 거절에서 끝 이유가 아직 없으면 `hbs_rpc`의 종료 신호로 그 이유를 기다려(기한 있는 대기) 그 낱말을 쓴다. `transport`는 연결이 살아 있을 때만이다. 결정적인 단위 시험이 있다.
- **tests-2.** 재생 상대의 일지에서 가리지 않은 `initialize` 줄의 `host.version`이 `run`에 준 `tool_version`과 같다는 시험.
- **tests-3.** 홍수 시험이 사건에서 따라 나오는 것만 단언한다(상대가 답하기 전에 넘침을 만든다).
- **arch-4.** `hbs_rpc`의 이유 없는 `allow`마다 `reason =`.

## 필독

- `review.md`의 위 지적과 검증, `S1-R\decisions.md`.
- `docs\interfaces\hbs_sim.md`(6.2, 8, 10, 21~26절), `hbs_cli.md`(5, 6, 8.5, 11, 13, 18절), `hbs_rpc.md`(종료 신호, 끝 이유), `hbs_testkit.md`(재생 상대, 감독기), `hbs_record.md` 5.4절.
- `AGENTS.md` 2, 3, 11, 12절.

## 계약과 접점

- 묶음 A의 메서드, 멤버, 오류 종류와 기록 줄의 꼴을 바꾸지 않는다. 기준 기록과 대화록은 바꾸지 않는다.
- 공개 표면은 위에 적은 것(필요하면 `SimError` 갈래 하나) 말고 바꾸지 않는다. 계약 문서(`docs\interfaces\`)는 범위 밖이다. 문서에 적을 문장은 보고서의 "리드에게 요청"에 쓴다.
- 의존성 변경은 없다.

## 범위 밖

- `hbs_engine`, `hbs_wire`, `hbs_record`, `hbs_run_store`, G 차선 크레이트. 검토의 safety-4, arch-3(2단계 계약).

## 수용 기준

1. 위 "목표와 정한 것"의 항목마다 시험이 있고, 그 시험이 잡는 변이를 보고서에 이름 붙인다.
2. 기존 시험이 모두 통과한다. 핵심 gate가 통과한다(범위 파일의 `crate` 항목도 함께 돈다).

## 추측 금지

- 묶음 A에 없는 오류 종류, 기록에 없는 멤버, `ux.md` 3절 밖의 상태 낱말을 만들지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-F3\report.md. 여러 에이전트가 크레이트별로 나눠 하고 행을 닫는 에이전트가 핵심 gate와 커밋과 보고를 한다. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
