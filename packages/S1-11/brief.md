# S1-11 hbs_engine 구현
- package: S1-11 | 단계: 1 | 물결: 4 | 차선: N

## 문제

계약 21(엔진 부분)(`docs\interfaces\hbs_engine.md`)의 골격이 main에 있다. 본문이 필요한 자리는 `NotInThisStage`를 돌려준다. 하류 크레이트가 이 본문을 기다린다.

## 목표

- `hbs_engine`의 골격 자리를 모두 채운다. `NotInThisStage` 갈래가 이 크레이트에서 없어진다.
- 계약 문서가 보장한다고 적은 동작이 시험으로 확인된다. ACC-1.5를 닫는다.

## 필독

- `docs\interfaces\hbs_engine.md` 전체. 특히 "구현 꾸러미가 닫는 것" 절이 이 꾸러미의 수용이다. 그 절이 함께 읽으라고 든 계약 문서.
- `docs\interfaces\hbs_cli.md`의 엔진 부분, `hbs_plan.md`, `hbs_record.md`, `hbs_sim.md`(엔진이 받는 계획, 내는 사건, 쌍둥이의 답).
- `docs\architecture\quality-rules.md` 7장(가드와 장비 안전), 설계 7장의 가드와 한계, 안전 계획과 사다리, 종료 경로.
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
2. `hbs_engine`에 `NotInThisStage`가 없다. 그것을 확인하던 골격의 시험은 동작의 시험으로 바뀌었다.
3. 핵심 gate가 통과한다(범위 파일의 `crate` 항목인 하류 크레이트의 시험도 함께 돈다).
4. 기준 사건(`hbs_record::fixtures::events_<id>()`)과 계획(`hbs_plan::fixtures::plan_<id>()`, `script_<id>()`)으로 엔진을 돌리면 사건열이 손으로 쓴 기대와 같다. 어긋나면 fixture를 고치지 말고 보고한다.
5. `limit_runtime`과 `unbound_runtime`은 결정 9절 52·58의 (a)다: 한계가 넓은 손 DUT 프로필로 지은 계획을 `board_a`로 돌려, 가드가 계획이 아니라 실행 때의 DUT 프로필에서 한계를 읽음을 보인다.
6. 가드는 깎지 않고 거부한다. 거부 기록은 어긴 규칙을 가른다(결정 10절 77). 인자 이름이 선언과 맞지 않는 계획은 `Engine::new`가 `ContextMismatch`로 거부한다(결정 10절 77). `CheckedCall`은 가드 모듈만 짓는다.
7. 이 꾸러미에는 별도 검토가 붙는다(ADR 0026: 장비 안전).

## 추측 금지

- 계약 문서와 결정이 정하지 않은 동작을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-11\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
