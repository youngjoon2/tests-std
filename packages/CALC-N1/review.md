# CALC-N1 검토 (별도 검토, Fable 5.2)
- reviewed_commit: 1b20bc559fc3479324d992d3cfcf40852f2ad656 | base: 6fb47d9a6fdcfc4454df962cdbc1702c5eefe1b0 | verdict: 수정 필요

> 주도 세션이 옮김(요약).

## 수행한 검증
- 소스 diff 전부와 `docs/interfaces`·`docs/spec`의 바뀐 곳을 읽었다. `rank`/`at_most`/`is_weak`/`Origin::parse`의 호출자 전부, 출처를 지닌 기록 줄 다섯 종류를 따라갔다.
- cargo는 돌리지 않았다.
- **렌즈별.**
  - 프로토콜: 옛 바이트가 그대로다. `detail`·`t`/`clock` 규칙과 콜백 거부가 계약대로다.
  - 기록: 판 5 앞의 기록에 계산 줄이 있으면 거부한다. 넓힌 규칙 4는 계약과 맞는다.
  - 정직성:
    - `at_most`의 호출자 열 곳은 앞의 비교와 뜻이 같다.
    - 장비가 보낸 `computed` 값은 거절된다.
    - 실패한 계산이 값이 되는 길은 없다.
    - 장비에 닿는 길은 세 곳에서 막힌다.

## 결함
- **F1 [주요] 「알 수 없음」 약함이 계산을 거치며 사라진다.**
  - 자리: `value.rs`의 `inputs_of`, `walk.rs`의 `begin`(`resolve_args`의 약함을 버림), `judge.rs`의 `computed`.
  - 상황: 읽기 필드가 「알 수 없음」 낱말을 선언하고(`not_known`), 측정 출처로 그 낱말을 지닌 값 `s`를 열거 인자를 받는 계산 명령에 넘긴다. 그 출력에 조건을 건다.
  - 관찰: 판정이 통과나 실패로 나온다.
  - 기대: 같은 `s`에 직접 건 조건처럼 판정 불가(약한 근거)여야 한다.
  - 기록의 근원 원소 `{arg, origin}`에는 이 약함을 적을 자리가 없다.
- **F2 [경미]** `hbs_link`의 `at_most` 네 곳을 옛 비교로 되돌리는 변이를 잡는 시험이 없다.
- **F3 [경미]** 시험이 없는 갈래가 둘이다: 사건 항목의 `computed`를 `Misplaced`로 보는 것, 장비 출처로 선언한 명령의 `computed` 출력을 호스트가 거부하는 것.
- **F4 [경미]** `inputs_of`의 차례와 겹침 지우기에 시험이 없다.
- **F5 [경미]** 지식 입력의 새 철자 셋(`any_quantity`, `like`, `like_unit`)이 계약 글과 보고에 없고 왕복 시험도 없다.
- **F6 [경미]** 엔진의 콜백 거부가 팩에 닿으면 전송 `detail`이 `rejected`다. 계약 낱말은 `computed_command`다. 지금 구조에서는 닿지 않는다.

## 계약의 문제
1. **내보내기의 근원.** 수용 1-5와 구현자가 더한 「싣지 않는다」 글 가운데 하나를 고른다.
2. **손 기준 n 9.** 구현자가 옳다. fixture를 고치는 계약 변경이 필요하고, 시험 둘도 함께 바꾼다.
3. **`hbs_schema::ValueType`을 넓힌 것.** 타당하지만 `hbs_schema.md` 6절의 계약 변경이므로 추인이 필요하다.
4. **L5의 약함을 기록에 적는 방법.** 계약이 정해야 한다(F1).
5. **`detail`의 범위.** ADR과 `hbs_wire.md`(`failed`·`rejected`만)와 받는 쪽 규칙 1(`done`만 거부) 사이를 정리한다.

## 확인하지 못한 것
- gate
- F1의 재현
- 제품 자리의 머리 바이트(CALC-N2)
- `hbs pack test`의 형식 벡터
- `detail` 길이와 줄 한도
- 화면

REVIEW CALC-N1 1b20bc559fc3479324d992d3cfcf40852f2ad656 verdict=수정 필요