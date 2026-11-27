# AIC-M2 조작 서버와 파이프의 후속 (AIC-M 별도 검토의 경미 셋)

## 문제

AIC-M(조작 서버와 파이프, 계약 59)이 별도 검토 PASS로 병합되었다(main `aea15b4`). 검토 `D:\hbstudio-wt\coord\packages\AIC-M\review.md`가 경미 셋을 냈고, 판정 파일 `packages/FR/judgment.md`의 「AIC-M」 절이 모두 받았다. 지적마다 검토 파일의 위치와 실패 방식을 끝까지 읽는다.

| 지적 | 한 줄 |
|---|---|
| F1 | 매니페스트가 `windows` 기능 `Win32_Security_Authorization`을 제품 의존으로 켠다. 쓰는 곳은 시험(`GetSecurityInfo`)뿐이다 |
| F2 | 앱 쪽 끝(`host::Channel`)의 쓰기 실패가 늘 `Io`다. 서버가 막 끝나 파이프가 닫히는 중(`os error 232`)일 때와, 인사한 손님이 답을 읽기 전에 떠날 때도 `Ended(Closed)`가 아니라 `Io`로 말한다 |
| F3 | 손 기준이 모두 인사의 답을 `initialize`보다 먼저 둔다. `initialize`가 먼저 와서 인사의 답을 기다려야 하는 길은 스레드의 때로만 돈다 |

## 목표

셋을 고친다. 방법은 네가 정한다.

## 판단 (주도 세션)

1. F1: 제품 빌드의 `windows` 기능은 제품 코드가 쓰는 것뿐이다. 시험만 쓰는 기능은 시험의 의존으로 둔다. 새 패키지를 들이지 않는다. `docs/architecture/dependencies.md`의 `windows` 행에서 판정 전의 글("판정을 기다림" 같은 것)을 판정대로 고친다(Win32_Security_Cryptography는 받았다).
2. F2: 파이프의 끝을 뜻하는 OS 오류(파이프가 닫히는 중을 포함)는 `Ended(Closed)`로 말하고, 그 밖의 쓰기 실패만 `Io`다. 어느 오류가 파이프의 끝인지 고른 근거를 보고에 적는다.
3. F3: 그 차례를 사건으로 촉발하는 시험을 둔다(sleep이나 때에 기대지 않는다, `AGENTS.md` 12절). 인사의 답이 오기 전에 `initialize`의 성공을 답하는 서버라면 그 시험이 실패해야 한다.
4. 손 기준 `fixtures/s10/control/`은 고치지 않는다. 시험에 필요한 이 크레이트만의 대화록은 이 크레이트의 `tests/data/`에 둔다(AIC-M과 같다).
5. 계약 59(`docs/interfaces/hbs_control_mcp.md`)는 같은 때 AIC-A가 고친다. 고치지 않는다. 계약의 글을 바꿔야 할 것 같으면 보고에 적는다.

## 필독

- `AGENTS.md`(Rev 18)
- `D:\hbstudio-wt\coord\packages\AIC-M\review.md`, `AIC-M\report.md`
- `packages/FR/judgment.md`의 「AIC-M」 절
- `docs/interfaces/hbs_control_mcp.md`의 6절과 10절, `docs/architecture/dependencies.md`의 `windows` 행

## 범위

`scope.txt`의 경로다. 같은 때 도는 AIC-R(G), AIC-A(G)와 겹치지 않는다.

## 수용 기준

1. F1: 제품 빌드(시험 아닌 대상)의 `windows` 기능에 `Win32_Security_Authorization`이 없고, 파이프의 DACL을 읽는 시험은 그대로 통과한다. `Cargo.lock`의 바뀜을 보고에 적는다(없으면 없다고).
2. F2: 서버가 끝난 뒤 앱이 `reply`를 부르는 경우와, 인사한 손님이 답을 읽기 전에 떠나는 경우를 사건으로 만들어 `Ended(Closed)`임을 보는 시험. 다른 쓰기 실패는 `Io`로 남음을 보는 시험.
3. F3: 판단 3의 시험.
4. 핵심 gate PASS. 새 시험마다 잡을 변이를 보고에 적는다.

## 보고

`D:\hbstudio-wt\coord\packages\AIC-M2\report.md`
