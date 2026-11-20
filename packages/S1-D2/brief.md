# S1-D2 1단계 문서 꾸러미: 병합된 계약과 결정에 문서를 맞춘다
- package: S1-D2 | 단계: 1 | 물결: 5(문서) | 차선: N(문서)

## 문제

1단계의 계약과 구현이 main에 들어오는 동안, 주도 세션이 받아들인 읽기와 결정이 계약 문서, 화면 기준, 요구, 품질 규칙, 설계에 아직 적히지 않았다. 구현이 끝난 크레이트의 계약 문서는 여전히 "골격이다", "이 단계에 없음"이라고 적는다. 다음 단계의 꾸러미가 이 문서만 읽고 지어내지 않으려면 문서가 지금의 main과 결정을 말해야 한다.

## 목표

- 아래 "고칠 것"의 항목마다 그 문서가 main의 코드와 주도 세션의 결정과 같은 것을 말한다.
- 설계의 장을 고치는 것은 결정 기록 하나(ADR 0027)와 함께다.
- 코드, 시험, fixture, 도구, 정책은 바뀌지 않는다.

## 필독

- 결정 파일 전부: `D:\hbstudio-wt\coord\packages\S1-C\decisions.md`(특히 7~13절), `D:\hbstudio-wt\coord\packages\S1-CG\decisions.md`(특히 4~12절), `D:\hbstudio-wt\coord\packages\S1-CG\plan.md` 7.2절, `D:\hbstudio-wt\coord\packages\S1-C\plan.md` 6장 끝의 "Document follow-ups for the lead".
- 각 항목이 가리키는 꾸러미의 `report.md`(그 꾸러미가 적은 "설계 결정과 이유", "계약과 다른 점", "리드에게 요청")와 `review.md`. 꾸러미 폴더는 `D:\hbstudio-wt\coord\packages\<id>\`다.
- 고치는 문서 전부와, 그 문서가 말하는 크레이트의 main 소스(문서가 코드와 같은지 보려고 읽는다).
- `docs\adr\README.md`(결정 기록의 형식), `docs\process\lead.md` 14절(설계를 바꾸는 방식), `AGENTS.md` 2절(정직성 규칙)과 `docs\spec\ux.md` 3절(고정 어휘).

## 고칠 것

**A. G 차선 계약 문서와 접점 등록부** (`docs\interfaces\hbs_ui.md`, `hbs_shell.md`, `hbs_workspace.md`, `docs\architecture\interfaces.md`)

1. 세 문서의 골격 글(머리의 "상태: 계약을 병합할 때는 골격이다", 표면 표의 "이 단계에 없음" 칸, 시험 모듈 표의 "골격에서는 … 확인한다")을 지금의 구현에 맞춘다. 꾸러미 S1-G1a, S1-G1b, S1-G2, S1-G3가 병합되었다.
2. S1-CG 결정 6~12절이 받아들인 읽기를 해당 절에 적는다: 편집기(46.3, 46.6의 호출자 의무: 결정 10절 요청 3, 46.7, 46.9, 46.11, 46.12의 `constructed`는 그 프레임에 그린 줄 수, 46.23), 키트 부품(결정 9절의 아홉 읽기를 46.16~46.21에, gallery의 `Ctrl+W`), 셸(결정 7절과 12절의 읽기, 46.1 표, 46.14, 46.15의 "확인이 필요하다"를 확인된 것으로), 문서 서비스(결정 8절과 11절: 열기 오류 둘의 차례는 크기 먼저라 `TooLarge`(4절, 10절 10), `notify`를 부르지 않음, 임시 파일을 못 지운 둘째 원인은 알리지 않음, 계약 46을 가리키던 곳을 `hbs_ui.md`와 `hbs_shell.md`로).
3. `interfaces.md` 4.3과 4.4절에 계약 46이 넓힌 보장을 적는다(두 계약 문서의 보장에서 옮긴다. 4.4의 계약 4 키 목록은 이제 열이다). 4.10절에 장비 연결의 받기(계약 20, `hbs_rpc.md`)를 적는다: 압력 아래에서 형식이 틀린 줄과 손실 허용 메시지를 버리고 세는 것은 장비 연결에만 있는 개정이고, `Urgent`는 따로 예약 칸을 가진다(S1-C 계획의 OD-37). "어긋난 입력은 버리지 않고"는 그 예외와 함께 적는다.

**B. N 차선 계약 문서** (`docs\interfaces\hbs_text.md`, `hbs_schema.md`, `hbs_script.md`, `hbs_bench.md`, `hbs_files.md`, `hbs_catalog.md`, `hbs_rpc.md`, `hbs_testkit.md`, `hbs_plan.md`, `hbs_record.md`, `hbs_wire.md`, 그리고 `hbs_sim.md`의 1~16절만)

4. 구현이 끝난 크레이트의 골격 글(머리의 상태 줄, "이 단계의 상태" 표의 골격 행, `NotInThisStage` 언급, 시험 폴더의 옛 경로)을 지금에 맞춘다.
5. S1-C 결정 12절의 읽기를 적는다: `hbs_plan.md` 13절(S1-8의 읽기), `hbs_record.md`(S1-9의 결정 1~3, 4.3절의 모르는 철자 문장은 묶음 A의 다섯 멤버로 좁히고 기록 줄의 라벨은 `WrongType`이라고), `hbs_sim.md`(조건은 단락 없이 모두 평가, 한 순간의 정착 차례에 코드 상수 상한이 있고 넘으면 `Unsettled { at }`: 꾸러미 S1-10b), `hbs_wire.md`(읽는 깊이의 상한 128과 그 답 `NotObject`, 쓰기가 거절하는 것의 넓은 목록, `RawJson`은 받은 글 그대로 쓴다, 가림 함수의 셋째 답 `DuplicateKey`: 결정 13절).
6. `hbs_rpc.md`: 장비 연결의 받는 쪽 분류가 도착 순서를 바꾸지 않는다(결정 13절, S1-3 요청 1).
7. `hbs_text.md`와 `hbs_catalog.md`의 골격 글(S1-1, S1-5가 남긴 것).

**C. 화면 기준, 요구, 품질 규칙, 설계** (`docs\spec\ux.md`, `glossary.md`, `requirements.md`, `zed-reference.md`, `docs\architecture\quality-rules.md`, `docs\design\10-ui.md`, `12-migration.md`, `14-example.md`, 새 `docs\adr\0027-stage-1-contract-alignment.md`, `docs\adr\README.md`)

8. `ux.md`: S1-CG 계획 7.2절의 `ux.md` 항목 가운데 아직 없는 것, 계약 46의 [출발점] 규칙(S1-CG 결정 6절 a·c·d·e와 7절, 편집 규칙 A1.1~A1.13, 표의 포인터, 모달의 돌기, 층이 닫힐 때의 포커스, 바깥 누르기로 팔레트 닫기, 명령의 설명)을 4.3·4.4절, 2.1.1·2.1.2절에 [출발점]으로, 소유자 화면 확인표(12절)에 S1-G1b 보고의 10과 S1-G2 보고의 "남은 것" 6과 활성 탭을 다시 누름(결정 12절 1)을. 1절의 상태 표시줄 목록에 활성 문서의 저장 안 됨과 저장 중 항목(2단계 [요구]). 3절의 고정 어휘에 "저장 중"이 없으면 더하고 근거(GD-19)를 적는다.
9. `glossary.md` 3장 머리와 `requirements.md` UI-2(241행 근처), UI-11(250행 근처)에 탭 띠의 저장 안 됨 표시가 이름 붙은 예외라는 것(ADR 0025, S1-CG 결정 4절 4).
10. `zed-reference.md`: 이미 쓴 절을 "쓴다"(미래)로 적은 곳.
11. `quality-rules.md`: ER-6에 문서 크기 한도(GD-15, `DOCUMENT_MAX_BYTES`), PF-3에 글 편집이 동기이고 그 한도로 묶인다는 주, TS-11의 본보기 경로를 지금의 감독기(`hbs_testkit`)로.
12. 설계 `10-ui.md` 32행 근처의 "언제나 아이콘과 글자"에 탭 띠 예외. `12-migration.md`의 1단계: 실제로 돈 계약과 꾸러미(계약 43~47, 키트 목록의 모달, `hbs_ui` 꾸러미 둘, G 계약 꾸러미 둘, `hbs_wire`를 물결 3으로, `hbs_run_store`와 `hbs_simhost`를 물결 4로), 2단계 조립 줄에 활성 문서의 상태 표시줄 항목. `14-example.md`의 판정 줄과 기록 줄(S1-C 계획 OD-13, 3.10절: 줄마다 `clock`과 `source`, 멤버 차례)과 타입 파일·시뮬레이션 모델의 키(OD-3)를 병합된 기준 파일(`fixtures\s1\`)과 같게.
13. ADR 0027: 위 12의 설계 개정과 그 이유(계약이 정한 것에 설계가 따라옴)를 적는다. 형식은 `docs\adr\README.md`. 상태는 "제안"으로 두고 README 색인에 한 줄을 더한다. 주도 세션이 받아들이며 "승인"으로 바꾼다.

## 범위 밖

- `docs\interfaces\hbs_engine.md`, `hbs_run_store.md`, `hbs_cli.md`, `hbs_sim.md` 17절부터: 물결 4·5가 돌고 있다. 단계 끝의 문서 꾸러미가 한다.
- 결정 기록 0001~0026의 본문(승인된 기록은 고치지 않는다), `docs\process\`, `AGENTS.md`, `CLAUDE.md`, 코드와 시험과 fixture, 도구와 정책.
- 결정 파일에 없는 새 결정. 문서끼리 다른데 결정이 없으면 고치지 말고 보고한다.

## 수용 기준

1. "고칠 것" 1~13마다 고친 곳(파일과 절)과 근거(결정 파일의 절, 꾸러미 보고의 항목)를 보고서에 적는다. 고치지 않은 항목은 이유를 적는다.
2. 구현이 끝난 크레이트의 계약 문서에 그 크레이트를 골격으로 말하는 글이 없다(`NotInThisStage`의 언급은 그 갈래가 아직 남은 크레이트에만 있다). 확인한 grep을 보고서에 적는다.
3. 바꾼 문서의 상대 링크와 절 번호 인용이 모두 있는 곳을 가리킨다. 확인한 방법을 보고서에 적는다.
4. 문서가 코드와 다르게 말하는 곳을 새로 만들지 않는다. 문서에 적은 동작마다 main의 코드나 시험에서 그것을 찾을 수 있다.
5. 핵심 gate가 통과한다(이름 훑기와 private 값 포함).

## 추측 금지

- 결정과 보고에 없는 동작, 낱말, 키를 지어내지 않는다. 화면의 모양은 확인할 수 없다.
- 고정 어휘(`ux.md` 3절) 밖의 상태 낱말을 쓰지 않는다. 새 낱말은 8의 "저장 중"뿐이다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-D2\report.md. 이 꾸러미는 여러 에이전트가 A, B, C로 나눠 하고, 행을 닫는 에이전트가 핵심 gate와 커밋과 보고를 한다. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
