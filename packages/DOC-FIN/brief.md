# DOC-FIN 문서 정리의 마지막 맞춤 (글만, N)

## 문제

꾸러미 UI-CORNER와 DOC-TIDY2의 보고가 범위 밖이라 고치지 못한 것을 남겼다(`D:\hbstudio-wt\coord\packages\UI-CORNER\report.md`, `D:\hbstudio-wt\coord\packages\DOC-TIDY2\report.md`의 「리드에게 요청」과 「범위 밖에서 찾은 것」). 소유자 요청("문서 정리", 2026-11-28)의 마지막 몫이다.

## 목표와 판단 (주도 세션)

1. **`crates/hbs_ui/NOTICE.md`.** 창 없는 시험 행(`tests/{picker,table,tree,modal,tabs,toggle}/mod.rs`)에 `corners`를 더한다(UI-CORNER 요청 1).
2. **`docs/spec/zed-reference.md` 301행 둘레.** "[출발점]은 4px의 배수, 모서리 4px, 테두리 1px다"를 ADR 0046에 맞춘다: 모서리는 각지다(`ux.md` 9절의 [요구]). 간격과 테두리의 글은 그대로다(UI-CORNER 요청 2).
3. **설명서의 판 줄.** `docs/manual/README.md`의 판 줄 둘(3행, 81행 둘레)을 이 꾸러미의 기준 main으로 고친다(UI-CORNER 요청 4).
4. **`docs/adr/README.md`.** 91행 둘레의 O1(기한이 지난 "4단계의 꾸러미를 자르기 전까지 받는다")을 DOC-TIDY가 넣은 O1 글과 같은 뜻으로 맞추고, 44행 둘레의 "`legacy\`는 7단계에서 지운다"를 지난 사실로 고친다(7단계에 지웠다, ACC-7.1). 결정 기록 본문(`docs/adr/00NN-*.md`)은 고치지 않는다.
5. **`docs/process/lead.md` 11·12절의 "때" 칸.** 12절의 동작 탐침 "첫 무장 전(4단계)", 실장비 확인표 "7단계", 11절의 "공개 안정 선언은 … 실장비 검증 뒤다(7단계)": 단계는 장비 없이 지났고 ACC-4.4, ACC-7.3이 남았다. DOC-TIDY2가 12절 읽기 전용 탐침에 한 꼴("장비가 생긴 뒤, …(처음에는 …였다)")로 맞춘다.
6. **HB-11(`docs/architecture/quality-rules.md`).** 주도 세션의 판단: 마지막 문장 "터널을 무시할 수 있는 코드 어댑터 팩은 3단계 `hbs pack test`가 받지 않는다(ADR 0032의 N)"는 3단계의 글이다. 5단계 계약 34c(`docs/interfaces/conformance.md` 「5단계 계약 34c · 허용한 실행 드라이버와 독립 메모리 상대」)가 병합되어, 지금은 `test_peer`를 선언하고 현재 팩의 허용 기록(`pack enable`)이 있는 실행 드라이버(코드 어댑터)를 그 기록의 인터프리터로 띄워 적합성 세션에서 시험한다. 그 마지막 문장을 이 사실로 고친다. 꼭 적을 것: (a) 3단계에는 받지 않았고(ADR 0032의 N) 5단계 계약 34c가 들였다, (b) 그 코드가 적합성 세션에서 실제 포트에 닿지 않게 하는 것은 터널의 구조가 아니라 사람의 허용 기록이고, 팩에는 샌드박스가 없다(HB-26), (c) `test_peer`가 없는 실행 드라이버는 띄우지 않는다. 같은 행의 확인 칸 "invoke 길을 `hbs_link`에 가두는 훑기(주도 세션, 호스팅 구현의 병합 때)"는 gate에 없다(`tools/policy/layers.json`의 규칙과 `tools/`의 스크립트에 그 훑기가 없음). 지금 지키는 것(`hbs_link`의 `compile_fail` 문서 시험, 비공개 타입)을 사실대로 적고, 훑기가 없다는 것을 적는다. 이 밖의 HB 규칙은 고치지 않는다.

## 필독

- `AGENTS.md`(Rev 18)
- 위 두 보고
- `docs/adr/0046-square-corners.md`, `docs/adr/0032-stage-3-contract-decisions.md`의 N
- `docs/interfaces/conformance.md`의 계약 34c, `docs/architecture/quality-rules.md`의 HB-11과 HB-26
- `crates/hbs_link/src/conformance.rs` 머리, `crates/hbs_cli/src/packs/testing.rs`(읽기만)

## 범위

`scope.txt`의 경로다. 보호 경로는 `protected` 줄로 이 꾸러미에 허락한다.

## 수용 기준

1. 목표 1~6의 고친 자리와 근거가 보고의 표에 있다.
2. 목표 6의 새 글이 코드와 계약 34c에 맞음을 보인 근거(파일과 행)가 보고에 있다.
3. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\DOC-FIN\report.md`
