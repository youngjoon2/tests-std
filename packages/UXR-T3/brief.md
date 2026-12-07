# UXR-T3 물결 3의 남은 것 3: 섞인 언어, 되풀이한 날짜 코드, 시험의 남은 것 (G 차선 worktree, Opus, 별도 검토)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\UXR-W\common.md`를 끝까지 읽는다. GUI 실물 확인은 없다.

## 문제와 목표

1. **벤치의 거부 이유에 섞인 언어.** `packages\SIM-REAP\review.md`의 F1. 앱의 한국어 이유에 영어 문장이 섞인다. 같은 자리의 앞부터 있던 `still running`도 같다. 목표: 앱의 각 언어가 제 글만 보인다. 밖에서 온 원문은 ADR 0070의 규칙대로다.
2. **`1 stop bits`.** `hbs_transport`의 `words.rs`가 값이 1일 때 문법이 틀린 글을 낸다(`hbs_cli`의 `language_sources\grammar.rs`가 예외로 적어 두었다). 목표: 글이 맞고 예외 줄이 없다.
3. **UTC 날짜 계산이 네 벌.** `hbs_cli`의 `utc.rs`와 `permits.rs`, `hbs_view_bench`의 `approval.rs`, `hbs_assist`의 `closed.rs`. 목표: 계산은 한 곳이다(`AGENTS.md` 10절 「중복 구현」). 보이는 글과 받는 범위는 지금과 같다. 한 벌이 하는 일이 다른 것(예: 글을 읽는 쪽)이면 그대로 두고 까닭을 적는다.
4. **`hbs_cli`의 시험.** `packages\GATE-SPLIT\report.md`의 요청 1(시험의 끝에서 혼자 남아 도는 `gate::runs`의 긴 사례를 나눔)과 `packages\GATE-SPLIT\review.md`의 F1·F3(주석).

## 필독

`AGENTS.md` 2·4·5·8·12절, `docs/adr/0070-ui-review-owner-answers-and-language-rule.md`, `docs/spec/ux.md` 13절, 위에 적은 보고와 검토, 고치는 크레이트의 계약 문서, `tools/policy/layers.json`(읽기만).

## 범위 밖

- 잠금, 종료 정책, 기한 같은 동작. 글과 그 짓는 자리만 바뀐다.
- `hbs_link`·`hbs_rpc`·엔진의 남은 한 언어 산문(ADR 0070의 이름 붙은 한계).
- UXR-T1이 고치는 크레이트. 범위 파일에 적힌 파일만 고친다. 새 크레이트와 의존 변경.

## 수용 기준

1. 목표 1: 남은 구성원, 도는 드라이버, 회수의 오류 셋에서 거부의 영어 이유와 한국어 이유가 각각 제 글임을 보는 시험. 콘솔의 글은 지금과 같다.
2. 목표 2: 값 1과 그 밖의 값의 글을 보는 시험. 언어 원본 시험의 예외가 없다.
3. 목표 3: 남은 구현이 하나이고, 앞의 네 자리의 시험이 보던 값(1970년 앞, 윤년, 큰 값 포함)이 모두 그대로 통과한다.
4. 목표 4: 나눈 사례가 나누기 전에 본 결함의 조합과 단언을 모두 본다(대조표). `hbs_cli` 시험의 시간을 앞뒤로 재어 조건과 함께 적는다. 줄지 않으면 넣지 않고 그렇게 보고한다.
5. 시험의 수가 줄지 않는다. 새 시험마다 잡을 변이 하나를 이름 붙인다.
6. 핵심 gate PASS.

## 별도 검토의 초점

글을 고치며 동작(잠금, 실패의 판정, 안전)이 바뀐 곳이 있는가. 나눈 시험이 앞과 같은 고장을 잡는가.

## 보고

`common.md`의 「보고」대로다(worktree의 `target\uxr\report.md`, 쓰지 못하면 마지막 메시지). 마지막 줄 `REPORT UXR-T3 <커밋> gate=PASS|FAIL`.
