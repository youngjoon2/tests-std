# FX-CREDIT 끝 앞의 credit 쓰기가 실행의 끝 원인을 바꾼다

## 문제

FX-START가 흔들리는 `stage_five` 시험을 재현하다 제품 쪽 경쟁을 찾았다(`packages/FX-START/report.md`의 "리드에게 요청" 1).

- 엔진은 끝날 때 남은 진행·모니터 배치를 확인 없이 먼저 보내고 곧 끝난다(`hbs_cli.md` FX-SIMMON 절).
- 클라이언트(`hbs_engine_client`의 `events.rs`, `message`)는 배치를 넘기면서 credit을 돌려준다. RPC가 전송 끝을 이미 보았으면 그 쓰기가 `Closed`(`send`, `transport ended`)로 거절된다.
- 그러면 세션이 `Ended(Transport(Fault))`로 끝나고, 뒤에 와 있던 `run.finished`는 모델에 가지 않는다.
- 그래서 모델이 보이는 끝 원인이 기록과 다르다. 기록에는 엔진이 스스로 남긴 `control_lost` `heartbeat_expired`가 있다. PC가 바쁠수록 잦다(이 PC에서 4번 중 3번).

FX-START 보고는 코드 읽기로 본 길 하나도 적었다(재현하지 않음): 실제 속도가 아닌 실행에서 `sim.advance`가 걸린 동안 디버그 일시 정지 신호가 적용되면 엔진의 기다림이 거둬지고, 그 뒤 온 답이 `TimeReached`로 엔진에 갈 수 있다.

## 목표

1. 전송이 끝난 뒤의 credit 쓰기 실패는 실행의 끝 원인을 바꾸지 않는다. 이미 받은 줄(`run.finished` 포함)은 모두 모델에 간다. 끝 원인은 엔진이 보낸 사실이다.
2. 전송 끝이 실제로 사실을 잃게 한 경우(끝 사건을 받지 못함)는 지금처럼 전송 끝으로 보인다. 숨기지 않는다.
3. FX-START가 넓힌 `stage_five` 시험의 모델 원인 단언을 `ControlLost(heartbeat_expired)`만 받게 되돌린다. 시험은 사건으로 촉발하고 늘 같은 결과다.
4. 코드 읽기로 본 `TimeReached` 길을 재현하는 시험을 쓴다.
   - 재현되면 고친다. 거둬진 기다림의 답은 엔진에 가지 않는다(FX-BENCH의 `waiting_until` 규칙과 같은 꼴).
   - 재현되지 않으면 그 사실을 지키는 시험을 남긴다.

## 판단 (주도 세션)

- 재시도하지 않는다. 실패를 삼키지 않는다: credit 쓰기의 실패는 그 사실(전송 끝 뒤의 쓰기)로 남는다. 그것이 끝 원인을 덮지 않을 뿐이다.
- 제어 통로의 꼴과 손 대화록은 바꾸지 않는다.

## 필독

- `AGENTS.md`(경로는 절대 경로만. 파일은 편집 도구로만 고친다. 범위 밖 파일은 잠시라도 고치지 않는다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`
- `packages/FX-START/report.md`, `packages/FX-BENCH/report.md`(`waiting_until`)
- `docs/interfaces/hbs_engine_client.md`, `hbs_rpc.md`, `hbs_cli.md`(엔진 제어, FX-SIMMON 절)

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-ASK1(n1)이 `hbs_cli`의 명령줄 호스트와 엔진을 고친다. 이 꾸러미는 클라이언트의 사건 받기와 엔진 제어의 기다림만 고친다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 감독된 재생 상대로, 끝 줄 앞에 배치를 보내고 곧 닫는 엔진을 흉내 낸 시험이 있다. 모델이 `run.finished`의 끝 원인을 받는다.
2. `stage_five` 시험이 모델 원인 `ControlLost(heartbeat_expired)`만 받고, 바쁜 PC에서도 늘 같은 결과다. 사건으로 촉발하고 sleep이 없다.
3. `TimeReached` 길의 시험(위 목표 4)이 있다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-CREDIT\report.md`
