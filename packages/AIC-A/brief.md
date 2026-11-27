# AIC-A 대화의 통로, 조작 카드의 모델, 새 파일의 제안 (AI 조작 통로, 물결 3, G)

## 문제

소유자 요구(2026-11-27): AI 에이전트가 앱의 주요 동작을 사람의 명령과 같은 길로 조작하고, 바꾸거나 실행할 때만 사람이 승인하며, 파일 변경은 검토를 거친다. 서버와 파이프(AIC-M), 코덱(AIC-W), 카드의 뷰(AIC-V), 설정 11(AIC-S)이 병합되었다. 대화가 조작 서버를 에이전트에 넘기는 일(`hbs_agent::open_with_control`), 대화마다의 통로와 카드 모델(`hbs_assist::operate`), AI의 가져오기가 내는 새 파일의 제안(`propose_new_file`과 변경 검토의 행)은 아직 골격이다.

## 목표

세 크레이트의 골격을 채운다. 내용은 `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 「AIC-A」 절이다.

## 판단 (주도 세션)

1. 모델의 공개 필드와 갈래는 골격 그대로다(plan.md 「앞 물결이 기대는 표면」, AIC-V가 그것으로 그린다). 더해야 하면 막고 보고한다. 서명도 바꾸지 않는다.
2. 모델은 가용성도 수행도 하지 않는다. 그것은 조립(AIC-P)이 사람의 명령과 같은 판단과 같은 일로 한다. 모델은 카드의 차례, 승인(설정 11, 늘 허용), 턴과 대화의 끝, 철회, 답을 맡는다. 시험은 조립 몫을 `card_available`, `card_waits`, `card_resumes`, `finish_operation`으로 맡는다.
3. 조회와 안전 쪽은 승인을 묻지 않는다. 바꿈·실행·벤치는 설정 11이 꺼졌고 늘 허용하지 않았으면 사람의 [허용]을 기다린다. 사람의 창(무장 확인, 벤치 실행 확인, 실행 전 확인, 마법사)을 기다리는 카드는 설정 11과 늘 허용으로 건너뛰지 않는다(계약 59의 4.2·4.3절).
4. 새 파일의 제안은 파일을 쓰지 않는다. 사람이 수락하면 새로 쓰기를 알리고(덮지 않는다), 그새 파일이 생겼으면 수락이 거부된다(계약 59의 4.4절 (b)).
5. 표(ticket) 파일은 대화 폴더의 `control\ticket.json`이다. 회수를 확인한 닫기 뒤에만 지운다. 회수하지 못하면 남긴다.
6. 판정 파일 「AIC-M」이 이 꾸러미에 넘긴 계약 글 둘을 맞춘다(AIC-M에 수정 회차가 없을 때): 계약 59의 10절(`serve`의 입력 `Send + 'static`, `ChannelError::Unwritable`), 6.5절("앱이 답하기 전에 통로가 끝난 호출도 `channel_closed`다. 수행 여부는 서버가 모른다"). AIC-M에 수정 회차가 있으면 그쪽이 한다. 이 꾸러미를 띄울 때 주도 세션이 어느 쪽인지 이 줄 아래에 적는다.
   - **주도 세션(2026-11-28): AIC-M은 별도 검토 PASS로 수정 회차 없이 병합했다. 이 꾸러미가 한다.** 계약 59의 10절 골격 블록과 상태 줄도 판정대로 맞춘다.
7. 판정 파일 「AIC-M」의 검토 계약의 문제 1~3(이 꾸러미 몫):
   - 철회가 방금 답한 요청을 가리킬 수 있다(서버의 두 스레드). 모델은 이미 답한 요청의 철회를 받고 아무것도 하지 않는다. 계약 6.4절에 적는다.
   - `host::Channel::reply`는 서버가 파이프를 읽지 않으면 막힐 수 있다. 모델은 `reply`를 전경(gpui 주 스레드)에서 부르지 않는다. 막힌 `reply`는 `close`가 끝낸다. 계약 10절과 `hbs_assist.md`에 적고 시험으로 본다.
   - 줄 한도를 넘는 답에 서버가 id 없는 -32014를 곧바로 쓰는 이 판의 읽기를 계약 6.5·6.6절에 적는다.
8. `hbs_control_mcp` 크레이트의 코드는 고치지 않는다(같은 물결의 AIC-M2가 고친다).

## 필독

- `AGENTS.md`(Rev 18)
- `docs/adr/0045-ai-agent-operates-the-app.md`
- `docs/interfaces/hbs_control_mcp.md` 전부(특히 4·5·9·10·11절)
- `docs/interfaces/hbs_agent.md`, `hbs_assist.md`, `hbs_view_review.md`의 「AI 조작」 절
- `docs/spec/ux.md` 3절의 AI 조작 낱말과 8.1절(카드, 늘 허용 목록)
- `fixtures/s10/control/` 전부와 `fixtures/README.md`의 「AI 조작의 폴더」
- `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 머리, 「앞 물결이 기대는 표면」, 「겹침의 차례」, 「AIC-A」
- `D:\hbstudio-wt\coord\packages\AIC-M\report.md`, `AIC-V\report.md`, `AIC-W\report.md`
- `packages/FR/judgment.md`의 「AIC-C」~「AIC-V」 절

## 범위

`scope.txt`의 경로다. 같은 물결의 AIC-R(G, 기록과 결과 보기)과 겹치지 않는다.

## 수용 기준

plan.md 「AIC-A」의 수용 기준 1~7이다. 덧붙여:

8. 새 시험마다 그것이 잡을 변이 하나를 보고에 적는다.
9. `docs/interfaces/hbs_control_mcp.md`에서 이 꾸러미가 쓴 자리의 「시험」 줄과 상태 줄을 맞춘다.
10. 시험은 실제 AI 에이전트를 띄우지 않는다(testkit의 재생 상대). `%LOCALAPPDATA%\hbstudio`에 쓰지 않는다.

## 추측 금지

- 카드 한도와 빠진 수의 꼴, 턴 묶음의 규칙은 계약 59의 4·5절과 `hbs_assist.md`에서만 읽는다. 없으면 짓지 말고 보고한다.
- 변경 검토의 새 파일 행 글은 `hbs_view_review.md`와 `ux.md`에서만 읽는다.

## 보고

`D:\hbstudio-wt\coord\packages\AIC-A\report.md`
