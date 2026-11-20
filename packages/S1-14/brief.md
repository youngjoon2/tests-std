# S1-14 hbs_simhost 구현
- package: S1-14 | 단계: 1 | 물결: 4 | 차선: N

## 문제

계약 44(시뮬레이터 호스트)(`docs\interfaces\hbs_sim.md`)의 골격이 main에 있다. 본문이 필요한 자리는 `NotInThisStage`를 돌려준다. 하류 크레이트가 이 본문을 기다린다.

## 목표

- `hbs_simhost`의 골격 자리를 모두 채운다. `NotInThisStage` 갈래가 이 크레이트에서 없어진다.
- 계약 문서가 보장한다고 적은 동작이 시험으로 확인된다. 계약 44의 호스트 시험를 닫는다.

## 필독

- `docs\interfaces\hbs_sim.md` 전체. 특히 "구현 꾸러미가 닫는 것" 절이 이 꾸러미의 수용이다. 그 절이 함께 읽으라고 든 계약 문서.
- `docs\interfaces\hbs_sim.md` 17절부터(호스트 부분), `docs\interfaces\hbs_wire.md`, `docs\interfaces\hbs_rpc.md`, `docs\interfaces\hbs_testkit.md`.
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
2. `hbs_simhost`에 `NotInThisStage`가 없다. 그것을 확인하던 골격의 시험은 동작의 시험으로 바뀌었다.
3. 핵심 gate가 통과한다(범위 파일의 `crate` 항목인 하류 크레이트의 시험도 함께 돈다).
4. 실제 시뮬레이터 대화록(`fixtures/s1/transcripts/`의 시뮬레이터가 답하는 것과 `sim_faults`)을 `hbs-sim.exe`에 요청 하나씩 보내면 답의 바이트가 대화록과 같다. 프로세스 시험은 `hbs_testkit`의 한도 있는 감독기 아래에서 돌고 사건(EOF, 종료, 거부)으로 촉발한다.
5. 봉투의 키는 정렬된 차례로 쓴다(결정 9절 61). `hbs_sim.md` 21.1절대로 `hbs_wire`의 `arg_from_wire`와 `value_out_to_wire`를 쓴다.
6. `hbs_sim.md` 26절의 새 항목: `tests/premises/`에 `hbs_wire` 코덱으로 읽는 전제 시험(읽기 답과 `supply_v1()` 선언의 맞대기, 오류 종류와 `detail` 없음)을 더한다. 이 크레이트의 시험에 묶음 A의 멤버 이름 글자를 쓰지 않는다(결정 11절 79, 80).
7. `HostError::NotInThisStage`가 없어진다(결정 9절 70). `tests/support/mod.rs`의 낡은 주석("`hbs_wire` is a skeleton here")을 지금에 맞춘다(결정 12절).
8. 이 꾸러미에는 별도 검토가 붙는다(ADR 0026: 프로토콜).

## 추측 금지

- 계약 문서와 결정이 정하지 않은 동작을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-14\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
