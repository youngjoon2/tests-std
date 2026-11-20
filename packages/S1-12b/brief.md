# S1-12b hbs_wire 후속: 값 읽기의 사례 하나와 십진수 철자
- package: S1-12b | 단계: 1 | 물결: 5(후속) | 차선: N

## 문제

`hbs_wire`(S1-12, 병합됨)의 검토가 경미한 것 둘을 남겼다(`D:\hbstudio-wt\coord\packages\S1-12\review.md`의 F2와 계약의 문제 6, 주도 세션의 판정은 `D:\hbstudio-wt\coord\packages\S1-C\decisions.md` 12절과 13절).

- F2: 값을 돌려받는 시험이 언제나 아는 출처, `[0,0]`, 가상 시계만 넣는다. 그래서 `value_from_wire`가 출처나 시계가 모르는 철자일 때, 또는 시각의 앞 끝이 없을 때 값을 거절하도록 바뀌어도 시험이 통과한다. 계약(`hbs_wire.md` 4절)은 `value_from_wire`가 출처와 시각을 보지 않는다고 적는다.
- 문제 6: 기록 줄의 십진수는 `Decimal`의 표준 글이다(`hbs_record.md` 4.1절). 그런데 읽기는 `Decimal::parse`의 문법을 그대로 받아서, `"+12"`나 `"-0"`이 든 줄이 읽히고 다시 쓰면 `"12"`나 `"0"`이 되며 `unknown_fields`에는 아무것도 남지 않는다. 무손실 왕복이 깨진다.

## 목표

- 출처나 시계가 모르는 철자인 값, 시각의 앞 끝이 없는 값도 선언된 타입에 맞으면 `value_from_wire`가 `Ok`를 준다는 것이 시험으로 고정된다.
- 기록 줄에서 표준 글이 아닌 십진수는 읽기가 `WrongType`으로 거절한다. 받아들인 줄은 모두 같은 바이트로 다시 쓰인다.

## 필독

- `docs\interfaces\hbs_wire.md`(4절, 5절, 10절), `docs\interfaces\hbs_record.md` 4.1절, `docs\interfaces\hbs_schema.md`의 `Decimal`.
- 위 검토 파일의 F2와 계약의 문제 6, 결정 12절과 13절.
- `AGENTS.md` 11절과 12절.

## 계약과 접점

- 공개 표면은 바꾸지 않는다. `docs\interfaces\`는 범위 밖이다. 문서에 적을 문장은 보고서의 "리드에게 요청"에 쓴다.
- `src\fixtures\`와 `fixtures\`는 고칠 수 없다. 의존성 변경은 없다.

## 범위 밖

- 검토의 F1(가림 함수의 `DuplicateKey`): 코드는 그대로 두고 문서가 고친다(결정 13절).
- 다른 크레이트.

## 수용 기준

1. 모르는 출처(`peer_faults`의 값과 같은 꼴), 모르는 시계, 앞 끝이 없는 시각을 가진 값마다 `value_from_wire`가 선언된 타입에 맞으면 `Ok(Value)`이고 그 값의 바이트가 같다는 시험이 있다. 그 시험은 `value_from_wire`가 출처나 시계를 보도록 바꾸면 실패한다.
2. 기록 줄의 십진수 자리에 표준 글이 아닌 철자(`+12`, `-0`, `012`, `1.50`처럼 `Decimal`의 표준 글과 다른 것)가 있으면 `decode_line`이 `WrongType`을 준다. 표준 글은 그대로 읽힌다. 기준 기록과 `variants.lines`의 기존 시험은 고치지 않은 채 통과한다.
3. 생성기 시험(`tests/generated/`)이 표준 글만 만드는지 확인하고, 아니면 맞춘다.
4. 핵심 gate가 통과한다(범위 파일의 `crate` 항목인 하류 크레이트의 시험도 함께 돈다).

## 추측 금지

- 어느 철자가 `Decimal`의 표준 글인지는 `hbs_schema`의 표면(`Decimal`의 글 만들기)이 정한다. 그 함수의 결과와 같은 글만 표준이다. 다른 규칙을 지어내지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-12b\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
