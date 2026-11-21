# S2-BF 묶음 B 동결: 열린 항목을 닫는 글과 동결 기록
- package: S2-BF | 단계: 2 끝 | 차선: 문서

## 문제

2단계 끝에 프로토콜 묶음 B(계약 29)를 동결한다(ACC-2.8). 동결 전에 계약 문서에 남은 열린 항목을 주도 세션이 판정했다(`D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 57절). 항목마다의 자리와 원문은 조사 `D:\hbstudio-wt\coord\packages\S2-END\bundle-b-open.md`에 있다.

## 목표

1. 결정 57절의 1(확인한 읽기): 그 자리의 "주도 세션이 확인한다", "확인을 기다린다"를 "확인했다(S2-C 결정 57절)"로 바꾼다. 조사가 (A)로 권한 다른 항목도 같다.
2. 결정 57절의 2(닫힌 항목): 조사가 (D)로 적은 항목마다 글을 "닫혔다(닫은 결정)"로 고친다. 조사가 든 낡은 글(지난 상태, 미래형, 틀린 절 인용, 틀린 수)을 고친다.
3. 결정 57절의 3(C 항목): W14의 넓힌 `unsupported` 규칙, W15·W16의 V2·V5, `hbs_cli.md` 20.16의 9, 엔진 C-2·C-3의 문장, REC-2와 RPC-7의 글, W13의 기준 문장.
4. 결정 57절의 4와 3의 W3: `hbs_wire.md` 14절에 묶음 B의 동결을 적는다(덮는 것 (a)~(g), 이름 붙인 한계 1~10과 닫는 것, 자라는 규칙은 그대로). 관련 문서(`hbs_record.md`, `hbs_engine.md`, `hbs_sim.md`, `hbs_cli.md`, `hbs_rpc.md`, `hbs_run_store.md`)의 한계 자리에는 그 한계를 짧게 적고 `hbs_wire.md` 14절을 가리킨다.
5. `docs/architecture/interfaces.md`: 3.3의 계약 29 상태 칸을 `동결(2026-11-22, 2단계 끝)`로, 5절에 "묶음 B를 2단계 끝에 동결했다(2026-11-22, 계약 29). 이름 붙인 한계는 `hbs_wire.md` 14절"을 적는다.

## 필독

- `S2-C\decisions.md` 57절, `S2-END\bundle-b-open.md` 전체, 고칠 계약 문서.

## 계약과 접점

- 문서만 고친다. 코드, 시험, fixture, 기준 대화록은 고치지 않는다. 결정이 정하지 않은 규칙을 새로 정하지 않는다. 고치려면 새 규칙이 필요한 것은 고치지 말고 보고한다.
- 같은 때 S2-AN이 `hbs_engine.md`, `hbs_cli.md`, `hbs_plan.md`, `hbs_catalog.md`의 시험 목록과 "만든 방법" 절을 고칠 수 있다. 그 절들은 건드리지 않는다(병합 충돌을 피하려고).

## 수용 기준

1. 보고서에 조사의 항목마다(W, H, C, RPC, REC, RS, 그리고 cli의 번호) 한 일을 표로 적는다: 항목, 고친 자리, 판정(A, B, C, D).
2. 핵심 gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-BF\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
