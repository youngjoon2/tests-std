# S1-15 hbs_cli 구현
- package: S1-15 | 단계: 1 | 물결: 5 | 차선: N

## 문제

계약 21(명령줄과 입력 전달)(`docs\interfaces\hbs_cli.md`)의 골격이 main에 있다. 본문이 필요한 자리는 `NotInThisStage`를 돌려준다. 하류 크레이트가 이 본문을 기다린다.

## 목표

- `hbs_cli`의 골격 자리를 모두 채운다. `NotInThisStage` 갈래가 이 크레이트에서 없어진다.
- 계약 문서가 보장한다고 적은 동작이 시험으로 확인된다. ACC-1.6를 닫는다.

## 필독

- `docs\interfaces\hbs_cli.md` 전체. 특히 "구현 꾸러미가 닫는 것" 절이 이 꾸러미의 수용이다. 그 절이 함께 읽으라고 든 계약 문서.
- `hbs_cli.md`가 가리키는 계약 문서 전부: `hbs_engine.md`, `hbs_plan.md`, `hbs_record.md`, `hbs_run_store.md`, `hbs_wire.md`, `hbs_sim.md`(호스트 부분), `hbs_rpc.md`, `hbs_files.md`, `hbs_catalog.md`, `hbs_bench.md`, `hbs_script.md`.
- `docs\architecture\quality-rules.md` 7장(장비 안전)과 설계 7장의 프로세스 모델과 명령줄.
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
2. `hbs_cli`에 `NotInThisStage`가 없다. 그것을 확인하던 골격의 시험은 동작의 시험으로 바뀌었다.
3. 핵심 gate가 통과한다(범위 파일의 `crate` 항목인 하류 크레이트의 시험도 함께 돈다).
4. 메시지 표를 짓는 코드는 아래 크레이트의 `NotInThisStage`가 모두 없어진 이 base에서 쓴다(결정 9절 74). `tests/link/`는 그대로 남긴다. `tests/scenarios/`의 기대 줄로 실제 stdout을 견준다.
5. `hbs_cli.md` 16절의 항목을 모두 닫는다. 특히 유니코드가 아닌 인자, 쓰기가 실패하는 `--out`과 `Output`의 코드(종료 코드는 기록의 fold), 포트를 잃은 실제 끝 이유의 낱말(`hbs_record.md` 5.4절의 목록 하나), 8.5절의 `<까닭>` 표, 11.2절 `device.open`의 채널 하나(결정 11절 82).
6. 상대의 답에서 `detail.text`가 빈 글이면 호스트가 알아듣지 못한 답(`not_understood`, 받은 원문)이다. 호스트는 `encode_line`이 거절하는 줄을 쓰지 않는다(결정 12절, S1-12의 2).
7. 호스트는 시뮬레이터에 요청을 하나씩 쓰고 그 답을 기다린 뒤 다음을 쓴다. 시뮬레이터의 받는 쪽은 답보다 앞서 쓴 요청을 `EVENT_CAPACITY`개까지만 받는다(결정 15절, S1-14의 2).
8. 이 꾸러미의 시나리오 실행(`hbs run --simulated`로 기준 시나리오를 실제 `hbs-sim.exe`와 돌려 기록과 종료 코드가 기준과 같다)이 1단계의 시나리오다. 실제 장비, 포트, 바깥 네트워크를 열지 않는다. 실장비 연결과 무장의 스위치는 없다.
9. 명령줄이 계산한 입력 다이제스트가 `fixtures/s1/digests/runs.txt`(와 그것이 가리키는 다이제스트 글)의 값과 같다는 시험이 있다(S1-7 요청 1, 결정 16절).
10. 이 꾸러미에는 별도 검토가 붙는다(ADR 0026: 엔진 호스트와 프로토콜).

## 추측 금지

- 계약 문서와 결정이 정하지 않은 동작을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-15\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
