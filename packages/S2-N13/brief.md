# S2-N13 2단계 물결 4: `hbs_run_store` (기록 부분 B의 저장: 단위 표, 첨부 파일)
- package: S2-N13 | 단계: 2 | 물결: 4 | 차선: N

## 문제

계약 29c의 저장 부분(기록의 단위 표, 첨부 파일 `attachments\<handle>.jsonl`, 그 읽기)이 계약 2부와 3부로 병합되었다(S2-C2 행 e2, S2-C3). `hbs_run_store`는 아직 1단계의 저장만 하고, 새 표면은 골격(`StoreError::NotInThisStage`)으로 답한다. 이 꾸러미가 본문을 채운다. 명령줄의 `run`(S2-N16b)이 이것을 기다린다.

## 목표

- 부록 C 3.3.5와 3.3.6의 저장 부분: 첨부를 덧붙이고 다시 읽는다. 첨부가 있는 실행 폴더가 `mask_header` 뒤에 기준과 같다. 1단계 저장소 시험은 그대로 통과한다.
- 크레이트의 `NotInThisStage`가 사라진다.

## 필독

- `docs\interfaces\hbs_run_store.md` 전체(특히 14절), `hbs_record.md`(4절, 17절), `hbs_wire.md`(기록 줄의 꼴과 읽기, 쓰기). 설계 7장의 기록.
- `D:\hbstudio-wt\coord\packages\S2-C\part-proto.md` 3.3.5절, 3.3.6절.
- `D:\hbstudio-wt\coord\packages\S2-C\plan.md` 0절, 7.2절의 S2-N13 행. `S2-C\decisions.md` 31절의 12, 34절의 12, 39절.
- `D:\hbstudio-wt\coord\packages\S2-C2\report.md`(부록의 행 e2), `S2-C3\report.md`(수정 회차의 절과 행 j1 소절), `S2-N11\report.md`, `S2-N12\report.md`.

## 계약과 접점

- 표면, 동작, 기준 파일은 계약 문서가 정한다. 기준 파일과 fixture(`fixtures\`, 다른 크레이트의 `src/fixtures/**`)는 고치지 않는다. 본문이 기준과 다르게 답해야 하면 멈추고 보고한다.
- 결정 17절: 이 꾸러미가 없앤 골격과 정한 읽기를 `hbs_run_store.md`에 적는다. 결정 31절의 12: `hbs_run_store.md` 13절 14행을 맞춘다.
- **골격을 없애는 자리**(결정 34절의 12): `StoreError::NotInThisStage`를 없애면 `crates/hbs_cli/src/text.rs`의 그 갈래 줄과 `hbs_cli.md` 8.3·8.4절의 그 행도 함께 지운다(그 줄과 행만). 그것을 고정한 `hbs_cli`의 시험 사례가 있으면 그 사례만 고친다.
- 같은 main에서 S2-N14(`hbs_engine`)가 다른 worktree에서 돈다. S2-N14도 `hbs_cli/src/text.rs`의 다른 갈래 줄(`EngineError`)과 `hbs_cli.md`의 다른 행을 고친다: 이 꾸러미는 `StoreError`의 줄과 행 밖을 다시 쓰지 않는다(결정 36절과 같은 겹침).
- 하류(`hbs_cli`)가 그대로 컴파일되고 시험을 통과해야 한다(W-1).
- 시험이 디스크를 쓰면 이 worktree의 `target\` 아래에서만 쓴다.

- **S2-N12에서 넘어온 것**(`S2-N12\report.md`의 요청 4): `crates/hbs_run_store/src/units.rs`의 주석 둘이 S2-N12 뒤로 거짓이다(머리의 `units`를 이제 쓰고 읽는다). 이 꾸러미가 사실로 고친다. `hbs_run_store.md` 14.1절과 13절은 S2-N12 수정 회차가 이미 고쳤다.
## 범위 밖

- 기록의 접기(S2-N11), 줄의 읽기와 쓰기(S2-N12), 엔진(S2-N14), 명령줄의 `run`(S2-N16b).

## 수용 기준

1. 부록 C 3.3.6의 저장 부분: 첨부의 덧붙이기와 다시 읽기, 첨부가 있는 실행 폴더를 `mask_header` 뒤에 기준과 견줌, 같은 이름을 `stop` 뒤에 다시 쓰면 같은 파일에 이어 세는 것. 1단계 저장소 시험은 고치지 않은 채 통과한다.
2. `hbs_run_store.md` 14.3절이 이 꾸러미에 맡긴 것마다 시험이 있다.
3. 크레이트에 `NotInThisStage`가 없다. 범위의 하류 크레이트 시험이 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서와 부록이 정하지 않은 파일 이름, 줄의 꼴, 오류의 갈래를 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N13\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
