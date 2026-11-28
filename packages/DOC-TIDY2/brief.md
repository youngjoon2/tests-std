# DOC-TIDY2 낡은 상태 문장 정리의 나머지 (글만, N)

## 문제

꾸러미 DOC-TIDY가 낡은 상태 문장을 고쳤고, 그 보고(`D:\hbstudio-wt\coord\packages\DOC-TIDY\report.md`의 「범위 밖에서 찾은 것」과 「리드에게 요청」)가 남은 것을 적었다. 소유자 요청("문서 정리", 2026-11-28)의 나머지다.

## 목표와 판단 (주도 세션)

1. **O1 문장.** DOC-TIDY가 네 곳에 넣은 O1 글(요구 0장, 설계 목차, 설계 0장, setup 9절과 같은 글)을 `docs/design/12-migration.md` 36행, `docs/design/15-owner-decisions.md` 7·12행, `docs/process/lead.md` 70·71·311행에도 맞춘다. lead.md의 "3단계를 시작할 때 다시 묻는다"는 지난 일이다(물었고 답은 ADR 0030). 결정의 뜻(타입 집합은 기본 다섯)은 바꾸지 않는다.
2. **설계 16장.** 2단계 끝에 쓴 계획 문서다. 본문의 잠정 표현과 기한은 그때의 기록으로 둔다. 장의 머리(상태 줄 둘레)에 한 문단만 더한다: 이 장은 2단계 끝의 계획이고, 3~7단계는 그 뒤 끝났으며(수용 체크리스트), 본문의 기한과 "잠정"은 쓸 때의 것이다.
3. **화면 언어(PRD-9, O7).** 소유자 지시(2026-11-24)로 화면은 영어·한국어 두 언어이고 기본은 영어다(ADR 0037, UI-14). `requirements.md` PRD-9, 설계 0장의 O7 행, 15장의 O7에 ADR 0037이 그것을 바꿨다는 사실을 적는다. 결정의 원래 글은 지우지 않고 무엇이 바꿨는지 덧붙인다.
4. **D3.** 3단계의 나머지와 4~7단계의 구현은 소유자 지시로 Codex 세션 하나가 했다(ADR 0033, 0035). 그 뒤의 꾸러미(전체 검토의 수정, AI 조작 등)는 다시 주도 세션이 띄운 Opus 5.5 에이전트가 했다. 설계 목차와 설계 0장의 D3에 그 예외를 덧붙인다(`CLAUDE.md`의 예외 문장과 같은 뜻). 결정의 원래 글은 지우지 않는다.
5. **HB-11.** `docs/architecture/quality-rules.md` HB-11의 "터널을 무시할 수 있는 코드 어댑터 팩은 3단계 `hbs pack test`가 받지 않는다"를 지금의 동작(`docs/interfaces/hbs_cli.md` 2067행 둘레, 선언한 `test_peer`로 시험)과 코드·시험에서 확인해 맞춘다. 같은 규칙의 "device.invoke를 짓는 타입은 이 둘뿐"도 지금 사실인지 코드에서 확인한다. 규칙의 안전한 뜻을 좁히거나 넓히게 되면 고치지 말고 멈추고 보고한다.
6. **setup.md.** 7절 180행 둘레("`Add`, `Switch`, `Remove`의 실제 실행은 … 한 번도 없었다"), 2절 38행 둘레("지금 worktree는 coord, g1, g2다"), 4절 70행 둘레(override 목록): 지금은 1단계부터 이 동작들을 써 왔고, worktree는 조율, G 차선 둘, 꾸러미마다 만들고 지우는 N 차선이다. 특정 시점의 목록 대신 그 규칙을 적는다. 이 PC의 사용자 경로나 이름을 쓰지 않는다.
7. 위 파일들에서 같은 꼴로 낡은 다른 상태 문장을 찾으면 고치고 보고에 적는다. 결정, 계약, 설계의 뜻을 바꾸지 않는다.

## 필독

- `AGENTS.md`(Rev 18)
- `D:\hbstudio-wt\coord\packages\DOC-TIDY\report.md`
- `docs/adr/0030-stage-3-without-devices.md`, `0033-codex-session-for-stage-3.md`, `0035-stages-4-to-7-in-one-codex-session.md`, `0037-*.md`
- `CLAUDE.md`

## 범위

`scope.txt`의 경로다. 보호 경로는 `protected` 줄로 이 꾸러미에 허락한다.

## 수용 기준

1. 목표 1~6의 고친 자리와 근거가 보고의 표에 있다. 목표 5에서 멈췄으면 그 까닭이 있다.
2. 목표 7로 고친 것과 범위 밖에서 찾은 것이 보고에 있다.
3. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\DOC-TIDY2\report.md`

## 추가 (띄운 뒤에 더함, 2026-11-28)

8. **D5와 ADR 0046.** 소유자 지시로 상자의 모서리는 각지다(ADR 0046, 꾸러미 UI-CORNER가 main에 넣는 중). 설계 0장(`00-conclusion-and-decisions.md`)의 D5 행과 설계 목차(`docs/design/README.md`)의 「확정된 소유자 결정」 D5에, 모서리만은 ADR 0046이 정한다는 사실을 덧붙인다(D3·O7과 같은 꼴: 원래 글은 지우지 않음). ADR 0046 파일은 이 꾸러미의 기준에 아직 없을 수 있다. 링크를 걸면 경로는 `../adr/0046-square-corners.md`이고, 이 꾸러미의 링크 확인에서 그 하나는 없는 것으로 보고에 적는다.
