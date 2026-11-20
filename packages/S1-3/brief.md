# S1-3 hbs_rpc 구현
- package: S1-3 | 단계: 1 | 물결: 1 | 차선: N

## 문제

계약 20(장비용 hbs_rpc)(`docs\interfaces\hbs_rpc.md`)의 골격이 main에 있다. 본문이 필요한 자리는 `NotInThisStage`를 돌려준다. 하류 크레이트가 이 본문을 기다린다.

## 목표

- `hbs_rpc`의 골격 자리를 모두 채운다. `NotInThisStage` 갈래가 이 크레이트에서 없어진다.
- 계약 문서가 보장한다고 적은 동작이 시험으로 확인된다. ACC-1.3를 닫는다.

## 필독

- `docs\interfaces\hbs_rpc.md` 전체. 특히 "구현 꾸러미가 닫는 것" 절이 이 꾸러미의 수용이다. 그 절이 함께 읽으라고 든 계약 문서.
- `docs\interfaces\hbs_rpc.md`의 "장비용 추가 (계약 20)" 절. 이 크레이트 문서에는 "구현 꾸러미가 닫는 것"이라는 절 이름이 없고, 그 절의 끝 네 항목("물결 1의 `hbs_rpc` 꾸러미가 닫는 것(ACC-1.3)"부터)이 이 꾸러미의 수용이다.
- `docs\interfaces\hbs_testkit.md`(계약 47. 프로세스 시험은 이 감독기 아래에서 돈다), `docs\architecture\interfaces.md` 4.10절(계약 10의 보장. 결정 OD-37이 장비 연결에서만 바꾼 것 말고는 그대로다).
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
2. `hbs_rpc`에 `NotInThisStage`가 없다. 그것을 확인하던 골격의 시험은 동작의 시험으로 바뀌었다.
3. 핵심 gate가 통과한다(범위 파일의 `crate` 항목인 하류 크레이트의 시험도 함께 돈다).
4. 기존 프로세스 시험을 `hbs_testkit`으로 옮기고 `tests/support/`의 자체 감독기를 지운다. 계약 10의 기존 시험은 그대로 통과한다(옮긴 뒤에도).
5. 실제 시간 한도가 지나는 시험은 계약 문서가 적은 둘뿐이다. 관측한 순서로 단언하고 걸린 시간으로 단언하지 않는다. sleep으로 맞추지 않는다.
6. 이 꾸러미에는 별도 검토가 붙는다(ADR 0026: 프로토콜과 프로세스에 닿는 크레이트).

7. 꾸러미 S1-F1이 `hbs_testkit`의 거두기에서 찾은 것과 같은 문제가 `crates/hbs_rpc/src/windows.rs`의 `drain_members`에 있다(S1-F1의 보고: `D:\hbstudio-wt\coord\packages\S1-F1\report.md`의 "리드에게 요청"). (1) 한 칸 목록에서 하나를 끝낸 뒤에야 다음을 잡아, 그 구성원과 함께 끝나는 구성원을 기다리지 못한다. (2) 세었지만 목록에 없는 상태를 `yield_now`로 되풀이해 기다린다. 계약 10의 보장(`OwnedTree`의 강제 종료 뒤 무엇이 끝났는가)에 비추어 결함이면 고치고 시험으로 고정한다. `hbs_testkit`의 방식(끝내기 전에 모두 핸들로 잡고, 끝낸 뒤 신호를 기다림)과 그 근거를 참고한다.

## 추측 금지

- 계약 문서와 결정이 정하지 않은 동작을 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-3\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
