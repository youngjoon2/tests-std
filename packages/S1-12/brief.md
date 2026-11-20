# S1-12 hbs_wire 구현
- package: S1-12 | 단계: 1 | 물결: 3 | 차선: N

## 문제

계약 18(묶음 A)(`docs\interfaces\hbs_wire.md`)의 골격이 main에 있다. 본문이 필요한 자리는 `NotInThisStage`를 돌려준다. 하류 크레이트가 이 본문을 기다린다.

## 목표

- `hbs_wire`의 골격 자리를 모두 채운다. `NotInThisStage` 갈래가 이 크레이트에서 없어진다.
- 계약 문서가 보장한다고 적은 동작이 시험으로 확인된다. ACC-1.6의 일부와 ACC-1.8의 확인를 닫는다.

## 필독

- `docs\interfaces\hbs_wire.md` 전체. 특히 "구현 꾸러미가 닫는 것" 절이 이 꾸러미의 수용이다. 그 절이 함께 읽으라고 든 계약 문서.
- `D:\hbstudio-wt\coord\packages\S1-C\decisions.md`(주도 세션의 결정. 계약 문서와 다르면 결정이 맞다)
- `AGENTS.md` 11절과 12절(Rust 방식, 시험 규칙), `tools\README.md`의 금지 API와 fixture 경로 규칙.

## 계약과 접점

- 공개 표면(시그니처, 파생 trait, 오류 갈래)은 계약 그대로다. `NotInThisStage` 갈래만 없앤다. 표면을 바꿔야 한다면 멈추고 보고한다.
- `src\fixtures\`, `fixtures\`, `packs\`, `docs\interfaces\`는 고칠 수 없다(범위 밖). fixture나 기준 파일이 틀렸다고 보이면 고치지 말고 보고한다.
- 의존성 변경은 없다.

## 범위 밖

- 다른 크레이트. 계약 문서가 "이 단계에 없음"으로 적은 것.

## 수용 기준

1. 계약 문서의 "구현 꾸러미가 닫는 것" 절의 항목이 모두 시험으로 닫혀 있다. 속성 시험은 `failure_persistence: None`으로 돈다.
2. `hbs_wire`에 `NotInThisStage`가 없다. 그것을 확인하던 골격의 시험은 동작의 시험으로 바뀌었다.
3. 핵심 gate가 통과한다(범위 파일의 `crate` 항목인 하류 크레이트의 시험도 함께 돈다).
4. 기준 기록(`fixtures/s1/runs/`)과 대화록(`fixtures/s1/transcripts/`)의 모든 줄과 두 `variants.lines`가 이 코덱으로 읽히고 같은 바이트로 다시 쓰인다. 타입 있는 사건 fixture(`hbs_record::fixtures::events_<id>()`)와 기준 기록의 바이트를 견준다(계획 5장 규칙 8). 어긋나면 fixture를 고치지 말고 보고한다.
5. 봉투의 키는 정렬된 차례로 쓴다(결정 9절 61). 모르는 멤버가 든 variants 줄은 예외다(9절 62).
6. `hbs_wire.md` 13절의 항목을 모두 닫는다. 특히 `arg_from_wire`의 갈래마다 사례, `value_out_to_wire`의 다섯 종류마다 사례와 왕복, 거부 항목(`refusal`)의 세 규칙(`above_max`, `negative`, `incomparable`)의 왕복(결정 11절 81).
7. 이 꾸러미에는 별도 검토가 붙는다(ADR 0026: 프로토콜).

## 추측 금지

- 계약 문서와 결정이 정하지 않은 동작을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-12\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
