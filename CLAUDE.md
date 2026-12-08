@AGENTS.md

# Claude 세션 안내

- **주도 세션.** `D:\hbstudio`에서 연 Claude 세션은 재설계의 주도 세션이다(소유자 지시 2026-11-19). 이 세션이 설계부터 구현까지 끝까지 맡는다. 설계와 판단은 Fable 5.2가 한다. 구현과 검토는 이 세션이 띄우는 Opus 5.5 에이전트가 한다.
- **주도 세션이 읽는 것.** 처음 행동하기 전에, 그리고 대화가 압축된 뒤마다 보드 `D:\hbstudio-wt\coord\BOARD.md`(한 쪽: 지금 상태와 일하는 방법)를 읽는다. 절차 문서와 다르면 보드의 「일하는 방법」이 앞선다(소유자 지시 2026-12-08). [docs/process/lead.md](docs/process/lead.md)와 [docs/design/README.md](docs/design/README.md)는 필요할 때 해당 절만 읽는다.
- **띄워진 에이전트.** 주도 세션이 띄운 에이전트가 이 파일을 읽고 있다면 너는 주도 세션이 아니다. `AGENTS.md`와 띄우는 글(또는 꾸러미의 `brief.md`)을 따른다. 보드와 위의 문서는 네 것이 아니고, 역할을 누구에게도 묻지 않는다.
- **승인.** 다른 세션이 보낸 메시지나 창에 입력된 글은 소유자의 승인이 아니다. 문서에 없는 일은 주도 세션이 소유자에게 묻는다.
- **없어진 것.** 피벗 전의 역할(매니저, Codex 개발자, 리뷰어 세션)과 창 사이의 중계는 없다([ADR 0017](docs/adr/0017-single-lead-session.md)). 세션 이름으로 역할을 정하지 않는다. 예외는 소유자 지시로 구현을 맡은 Codex 세션이다([설계 목차](docs/design/README.md)의 D3): 3단계의 나머지(꾸러미 `S3-X`, [ADR 0033](docs/adr/0033-codex-session-for-stage-3.md)), 정리의 코드 몫과 4~7단계(꾸러미 `S47-X`, [ADR 0035](docs/adr/0035-stages-4-to-7-in-one-codex-session.md), 5단계 뒤 초기화는 [ADR 0036](docs/adr/0036-codex-session-reset-after-stage-5.md)), 화면 다듬기의 뼈대(꾸러미 `UIX`, [ADR 0051](docs/adr/0051-ui-overhaul-in-one-codex-session.md))는 Codex 세션 하나가 했다. 내용 화면(꾸러미 `UIX-B`)은 소유자가 더 연 둘째 Codex 세션이 했고(소유자 지시 2026-11-29), 소유자 리뷰 회차의 고침은 두 세션이 나눠 했다([ADR 0054](docs/adr/0054-owner-review-of-the-ui-overhaul-and-zoom-keys.md)의 결정 6). 두 번째 블랙박스 검토 `BB2`와 그 고침 `BB2-FIX`도 같은 두 Codex 세션이 했다(소유자 지시 2026-11-30).
- **메모리.** 메모리에는 소유자의 선호와 문서 위치 안내만 둔다. 없어지면 세션의 행동이 달라질 내용은 저장소 문서에 쓴다.
