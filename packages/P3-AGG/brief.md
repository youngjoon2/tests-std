# P3-AGG 집계 읽기를 테스트에서 쓴다 (G 차선 worktree, Opus, 별도 검토 한 번)

## 목표

집계를 선언한 레벨 읽기(`aggregate = { of, over }`, 예: 창 25 ms 동안의 개수와 가장 긴 틈)를 테스트의 `read`·`expect`·`wait until` 같은 줄에서 쓰고, 시뮬레이션에서 돌아 기록에 근거(`basis`)와 함께 남는다. 벤치의 길도 같은 엔진과 링크를 지난다(벤치 드라이버가 근거를 주면 판정하고, 주지 않으면 계약대로 알아듣지 못함). 세션은 다음 꾸러미다.

쌍둥이(P3-N2T), 시뮬레이터 호스트(P3-N2S), 코덱(P3-N3W), 기록 판 7(P3-N3R)은 main에 있다. 남은 것은 링크와 호스트가 `basis`를 엔진에 넘기는 것, 엔진의 판정(`aggregate_cover`, 잃거나 덮지 못하면 판정 불가 `samples_lost`), 계획의 단계 거부 가운데 집계의 몫을 없애는 것이다.

계약: `hbs_engine.md`의 「P3-C2」(「집계의 판정」, 「단계 거부」), `hbs_wire.md`의 「집계의 근거」, `hbs_cli.md`·`hbs_link.md`의 「P3-C2」의 집계 몫, `hbs_plan.md`의 「P3-C1」. 손 기준 `fixtures/s15/aggregate/basis.cases`.

## 지켜야 할 것

근거가 없거나 잃거나 덮지 못한 값은 통과도 실패도 아니다. 집계가 아닌 읽기와 기존 실행의 판정과 기록은 그대로다. 세션, 비밀, 표 인자의 줄은 여전히 `not-in-this-stage`다.

## 수용 기준

1. `basis.cases`가 통과한다.
2. `hbs run --simulated`로 집계를 쓰는 테스트가 통과, 실패, 판정 불가(`samples_lost`)로 각각 끝나고, 기록의 줄에 `basis`가 있고 종료 코드가 맞다. 편집기의 검사도 그 줄을 오류로 보이지 않는다.
3. 근거 없는 답과 집계가 아닌 읽기에 온 근거는 알아듣지 못함이다.
4. 핵심 gate PASS.

변이를 돌리거나 대조표를 만들지 않는다. 문서는 바뀐 줄만 고친다. 계약이 정하지 않은 것을 만나면 멈추고 보고한다. 보고는 마지막 메시지에 스무 줄 안팎이고 마지막 줄은 `REPORT P3-AGG <커밋> gate=PASS|FAIL`이다.

## gate를 돌리는 때

main의 전체 gate가 지금 돌고 있다. `D:\hbstudio\target\lead\n3r-full.txt`의 끝에 `[gate] PASS`나 `[gate] FAIL`이 있기 전에는 cargo와 gate를 돌리지 않는다. 필요해졌는데 아직 없으면 턴을 `WAIT P3-AGG`로 끝낸다.
