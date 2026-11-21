# S2-N1f 수정: `hbs_schema`의 허용 오차 속성 시험이 정당한 넘침에 실패함
- package: S2-N1f | 단계: 2 | 차선: N

## 문제

main(`e0bfce4`)의 전체 gate가 `hbs_schema`의 속성 시험 하나로 실패했다: `tests/tolerance/mod.rs`의 `an_absolute_tolerance_is_the_distance_to_each_end`. 무작위 입력이 드물게 이런 경우를 만든다:

- 입력: 중심 0(`scale` 11, 단위 kHz), 허용 오차 1701411834604692318(`scale` 0, 단위 GHz).
- 관찰: `bounds`는 `Ok`를 준다. 그런데 시험의 확인 `(high - center).compare(&tolerance)`가 `Err(Number(Overflow))`를 내어 408행의 `Ok(Equal)` 단언이 실패한다.

시험은 S2-N1(`7e8f058`, 수정 `81a452f`)이 썼고 그 뒤로 바뀌지 않았다. 지금까지는 무작위로 그 입력이 나오지 않아 통과했다. 같은 파일의 다른 속성 시험은 `Err(_)`을 받아들이는 갈래가 있다.

## 목표

- 이 속성 시험이 동작이 깨질 때만 실패한다: 정당한 넘침(값의 범위를 넘는 단위 바꿈)에는 실패하지 않고, 허용 오차의 거리 규칙이 깨지면 여전히 실패한다.
- `bounds`가 낸 끝을 같은 차원의 다른 단위로 견주는 것이 넘침을 낼 수 있다는 것이 계약(`hbs_schema.md`)의 말과 맞는지 본다. 맞지 않으면(계약이 그런 견줌의 성공을 약속하면) 멈추고 보고한다.

## 필독

- `docs\interfaces\hbs_schema.md`(허용 오차, `bounds`, `compare`, 넘침), `crates\hbs_schema\tests\tolerance\mod.rs`, `D:\hbstudio-wt\coord\packages\S2-N1\report.md`.

## 계약과 접점

- 제품 코드의 뜻을 바꾸지 않는다. 시험의 생성기나 단언을 고친다. 시험이 잡는 변이(거리가 허용 오차와 다름, 음수를 크기로 받음)는 그대로 잡혀야 한다: 보고서에 그 변이를 적고, 가능하면 넣어 보아 확인한다.
- 실패한 입력을 고정 사례로 하나 더해, 그 입력에서 시험이 무엇을 보는지 적는다.

## 수용 기준

1. 위 입력을 고정 사례로 둔 시험이 통과하고, 속성 시험이 넘침에서 실패하지 않는다.
2. 거리 규칙을 깨는 변이를 시험이 여전히 잡는다.
3. 핵심 gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N1f\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
