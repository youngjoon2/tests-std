# 문서 반영 최종본: 프로필(ADR 0013, P9)과 저작 형식·반응성(ADR 0014, P10)

- 작성: reviewer-hbstudio-3, 2026-11-17.
- 합친 것: reviewer-hbstudio-1의 `notes\drafts\docs-profiles\`(16짝, 새 파일 둘)와 reviewer-hbstudio-3의 `notes\drafts\docs-format\`(19짝 중 E2·E14를 뺀 17짝, 새 파일 둘). 매니저의 합침 지시(결정 기록 29 뒤의 메시지)를 따랐다.
- 기준: main `c35749229679d52bfcbd6c0db561379805a87d41`(T064·T069 병합 뒤).
- 이 폴더의 파일은 저장소 경로 그대로의 **최종 전문**이다. 그대로 main에 복사하면 된다. 줄바꿈은 LF, CR 바이트는 없다.

## 바뀐 파일

| 파일 | 종류 | 한 줄 요약 |
|---|---|---|
| `AGENTS.md` | 바뀜 | Instruction-Rev 11. 1절의 TC 문장을 "hilbench가 읽는 TC는 CSV"로 바꾸고, 저작 형식(`.hbtc`, ADR 0014) 문장을 더했다 |
| `docs/adr/0013-profiles-via-hilbench.md` | 새 파일 | 프로필(보드)과 보드 의존 명령은 hilbench 기능으로 요청(P9). hbstudio는 고르기·표시. reviewer-hbstudio-1의 초안 그대로 |
| `docs/adr/0014-authoring-format.md` | 새 파일 | 저작 형식과 생성 CSV, 글자만 옮기는 생성, 가져오기, 산출물 보호, Wait 경고, "하지 않는 것". 초안에 매니저 기본값(`.hbtc`, `hbs_script`)을 적었다 |
| `docs/adr/README.md` | 바뀜 | 색인에 0013, 0014 줄(그 순서) |
| `docs/contracts/proposals/P9-profiles.md` | 새 파일 | 프로필 목록·프로필별 catalog·KB·실행의 프로필 입력·풀린 DUT 조회. reviewer-hbstudio-1의 초안 그대로 |
| `docs/contracts/proposals/P10-time-semantics-and-authoring-format.md` | 새 파일 | 행 WindowTime의 미정 다섯(필수 질문)과 저작 형식 채택(선택 질문). P2~P8의 틀 |
| `docs/contracts/proposals/README.md` | 바뀜 | 10건, 상태 "P1~P8은 2026-11-16, P9·P10은 2026-11-17", 색인에 P9·P10, "P2~P10은 같은 틀" |
| `docs/spec/requirements.md` | 바뀜 | 아래 "요구사항의 바뀐 곳" |
| `docs/spec/ux.md` | 바뀜 | 끊김 없는 이동(1절), 상태 표시줄의 활성 프로필(1절), 원문·명령 설명 패널 행(2절), 2절의 프로필 규칙, 원문 뷰의 저작 형식 줄 셋(4절), 미정에 "AI가 쓰는 파일 형식"(10절) |
| `docs/spec/glossary.md` | 바뀜 | "프로필"(bench 설정 뒤), "저작 형식"·"생성 CSV"(Pipeline, FUNC 뒤) |
| `docs/architecture/quality-rules.md` | 바뀜 | 1장의 초기 목표치를 반응성 목표 R1~R6과 측정 방법으로 바꿨다(측정은 단계 종료 때) |
| `docs/roadmap.md` | 바뀜 | 단계 종료 때의 반응성 측정, 새 절 "저작 형식 (ADR 0014)"(F1~F5), 사용자 점검표 줄 |

요구사항의 바뀐 곳
- RUN-5 줄과 그 수용 기준에 프로필을 더했다.
- 새 절 1.9.1 프로필(PRF-1~4)과 새 절 1.12 저작 형식(FMT-1~7). 둘 다 수용 기준이 있다.
- NFR-8(반응성) 줄과 그 수용 기준
- DOC-9 기준에 생성 CSV의 예외를 적었다.
- 2장 끝에 확인 항목 표 하나를 두었다(AC-P.1·2, AC-F.1~4, AC-R.1·2).
- 범위 밖에 다섯 줄을 더했다(프로필 하나, 형식·반응성 넷).
- 계약 공백에 P9·P10 줄을 더했다.
- 제안 수를 10건(⑨⑩)으로 고쳤다.

## 겹침을 푼 방법

| 겹친 곳 | 처리 |
|---|---|
| 요구사항의 새 절 | 프로필은 1.9.1(1.10 앞), 형식은 1.12(2장 앞) |
| 2장 끝의 확인 항목 | 표 하나. 프로필 쪽 초안에는 표가 없었다. AC-P.1·AC-P.2는 PRF의 수용 기준에서 옮겨 만들었다(닫는 단계 M6, PRF 주 단계의 "M6 실행 입력"). 필요 없으면 두 줄을 빼면 된다 |
| 제안 수 | requirements 4장 "제안 10건"과 ⑨⑩. proposals README의 머리말·상태·틀 문장 |
| 색인 | ADR은 0013 → 0014, 제안서는 P9 → P10 |
| 계약 공백 | 디버그 제어 줄 뒤에 P9, 그 뒤에 P10 줄 |
| 기본값 | `.hbtc`와 `hbs_script`를 ADR 0014(결정 2, 결과), `AGENTS.md`, FMT-2, 용어집에 적었다. R1의 p99 16.7ms, R4의 첫 창 500ms는 `quality-rules.md` 그대로 |

뺀 것: F1 병합 때의 짝 E2(`AGENTS.md` 4절 모듈 표)와 E14(`overview.md` 4장 모듈 표). `overview.md`는 이번에 바뀌지 않는다.

## 찾을 글자의 확인

- 기준 main c357492의 각 파일에서 두 초안의 찾을 글자 33개(프로필 16, 형식 15, 더한 것 2)를 셌다.
  - 더한 것 둘: `AGENTS.md`의 `Instruction-Rev: 10`, 용어집의 "Pipeline, FUNC" 줄
  - **모두 정확히 한 번**이었다.
- 차례로 적용하는 동안에도 다음 찾을 글자가 그 시점에 정확히 한 번 남았다. 33개 모두 통과했다.
- 적용 순서: 프로필 초안의 짝(R1~R7, U1~U3, A1, P1~P4, G1) → 형식 초안의 짝(E1, E3~E13, E15~E17) → 더한 것 둘

| 파일 | 짝 | 원본의 개수 / 적용 때의 개수 |
|---|---|---|
| `docs/spec/requirements.md` | R1~R7, E3~E8 | 모두 1 / 1 |
| `docs/spec/ux.md` | U1~U3, E9~E12 | 모두 1 / 1 |
| `docs/adr/README.md` | A1(0014 줄을 합침) | 1 / 1 |
| `docs/contracts/proposals/README.md` | P1~P4(P10 줄을 P3에 합침) | 모두 1 / 1 |
| `docs/spec/glossary.md` | G1, 용어 둘 | 모두 1 / 1 |
| `AGENTS.md` | E1, `Instruction-Rev` | 모두 1 / 1 |
| `docs/architecture/quality-rules.md` | E13 | 1 / 1 |
| `docs/roadmap.md` | E15~E17 | 모두 1 / 1 |

- 두 초안 사이에서 바꾼 글자
  - 프로필 쪽: R5에 P10 줄, R6·R7을 10건과 ⑩으로, P1·P2를 10건으로, P4를 P2~P10으로, A1·P3에 0014·P10 줄
  - 형식 쪽: E1에 `.hbtc`, E6의 FMT-2에 파일 이름 예, E7을 합친 표로

## F1 지시서

`notes\drafts\docs-format\brief-F1-script-format.md`를 그 자리에서 맞췄다.
- 기준 main에 들어 있어야 할 것을 합친 문서의 이름으로 적었다: 1.12절, 용어집의 두 용어, 로드맵 "저작 형식" 절, Instruction-Rev 11.
- T070이 진행 중이라는 문장을 뺐다.
- 결정 3에 "ADR 0014 결정 2, 매니저 기본값"을 적었다.
- 필독에 AC-F.1, 용어집, 로드맵 절을 더했다.
- 경로 두 절과 기준 줄은 gate의 inputs 꼴로 다시 확인했다(기준 줄은 해시를 채우면 하나).
- `__TASK__`=T072, `__DEV__`=dev-a, `__MAIN__`=문서 커밋은 매니저가 채운다.
