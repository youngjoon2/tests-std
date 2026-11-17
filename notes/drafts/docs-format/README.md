# 저작 형식과 반응성의 문서 반영 초안

- 작성: reviewer-hbstudio-3, 2026-11-17. 근거는 결정 기록 29(사용자 결정 17:5x와 매니저 기본값)와 초안 `notes\drafts\direction-review-format-perf.md`다.
- 기준: main 73713b6. 기존 파일의 짝은 모두 그 판에서 "찾을 글자가 정확히 한 번"인지, 그리고 차례로 적용해도 겹치지 않는지 스크립트로 확인했다(19짝 모두 통과).

## 파일

| 이 폴더의 파일 | 넣을 곳 | 꼴 |
|---|---|---|
| `0014-authoring-format.md` | `docs/adr/0014-authoring-format.md` | 새 파일 전문 |
| `P10-time-semantics-and-authoring-format.md` | `docs/contracts/proposals/P10-time-semantics-and-authoring-format.md` | 새 파일 전문(P2~P8의 틀) |
| `edits.md` | 아래 표의 기존 파일 | "찾을 글자 → 바꿀 글자" 19짝 |
| `brief-F1-script-format.md` | 조율 폴더 `tasks\__TASK__-script-format\brief.md` | 지시서 초안(로드맵 F1) |

`edits.md`의 짝

| 짝 | 파일 | 무엇 | 넣는 때 |
|---|---|---|---|
| E1 | `AGENTS.md` | 1절의 TC 문장(Instruction-Rev 11) | 문서 반영 |
| E2 | `AGENTS.md` | 4절 모듈 표에 `hbs_script` | F1 병합 때 |
| E3~E8 | `docs/spec/requirements.md` | DOC-9 기준, NFR-8, NFR 기준, 1.12 FMT 묶음, 중간 요구의 확인 항목, 범위 밖 | 문서 반영 |
| E9~E12 | `docs/spec/ux.md` | 끊김 없는 이동, 원문 패널 행, 원문 뷰의 형식 줄, 미정(AI가 쓰는 형식) | 문서 반영 |
| E13 | `docs/architecture/quality-rules.md` | 1장의 반응성 목표 R1~R6과 측정 방법 | 문서 반영 |
| E14 | `docs/architecture/overview.md` | 4장 모듈 표에 `hbs_script` | F1 병합 때 |
| E15~E17 | `docs/roadmap.md` | 단계 종료의 반응성 측정, "저작 형식" 절(F1~F5), 사용자 점검 | 문서 반영 |
| E18 | `docs/adr/README.md` | 0014 색인 줄 | 문서 반영 |
| E19 | `docs/contracts/proposals/README.md` | P10 색인 줄 | 문서 반영 |

## 매니저가 볼 것

1. **reviewer-hbstudio-1의 초안과 같은 자리.** 같은 자리에 들어가는 것들이 있다.
   - 요구사항 1.12절. 프로필 묶음도 2장 앞에 들어가면 번호 하나를 옮긴다.
   - 2장 끝의 확인 항목 표.
   - ADR 색인. 0013이 0014 앞이다.
   - 제안서 색인. P9가 P10 앞이다. 제안서 README의 "8건", "8건 모두", "P2~P8은 같은 틀"은 P9와 함께 고친다(E19에 적었다).
2. **결정 기록 29의 요약에 없는 초안 값 둘.** "권고대로"에 든다고 보고 넣었다. 다르면 E13의 그 칸만 고친다.
   - R1의 p99 16.7ms
   - R4의 "실행부터 첫 창 그리기까지 500ms"
3. **지시서에서 정한 이름 둘**(매니저 결정으로 적었다. ADR에는 넣지 않았다)
   - 새 순수 모듈 `hbs_script`
   - 형식 파일의 확장자 `.hbtc`. `.hbs`는 다른 도구의 템플릿 확장자로 널리 쓰여 피했다.
4. **지시서의 기준과 Rev.**
   - 지시서는 Instruction-Rev 11이고 ADR 0014와 FMT 묶음을 필독으로 든다. 그래서 E1과 ADR이 main에 들어간 뒤의 커밋을 기준으로 배분한다.
   - `__TASK__`, `__DEV__`, `__MAIN__`을 채운다.
5. **지시서 넘기기 전의 점검 셋**(`reviewer.md` 2절)
   - 보호 경로: 다섯 줄 모두 수정 가능 경로에도 있다. gate의 inputs 단계 꼴(`Read-Patterns`)로 두 절과 기준 줄을 확인했다(기준 줄은 해시를 채우면 하나).
   - 의존: `hbs_doc`(워크스페이스)과 dev 의존 proptest(=1.12.0, 다른 순수 모듈과 같은 선언)다. 둘 다 승인 목록에 있다. 새 모듈이라 gate의 모듈 표를 고쳐야 하므로 `tools/gate.ps1`을 열었다(`workflow.md` 7절).
   - 접점 표면: 지시서가 기대는 `hbs_doc`의 읽기 표면(`Document::from_text`, 행·셀·해석 값·헤더·진단, `Column::name`)은 main에 있다. `hbs_doc`에 셀을 CSV 글자로 쓰는 공개 함수가 없어서, 인용 규칙은 새 모듈이 정하고 `hbs_doc`의 읽기로 확인하게 했다. T070이 `hbs_doc`을 고치는 중이라 이 작업은 `hbs_doc`을 바꾸지 않는다.
6. **F1 병합 때 매니저가 더할 것**
   - E2, E14
   - `docs/architecture/interfaces.md` 3장 표에 새 접점 "저작 형식"의 줄(번호는 그때의 다음 번호)
   - 필요하면 `docs/spec/glossary.md`에 "저작 형식", "생성 CSV". 이 초안에는 넣지 않았다.
7. **가정 목록.** 헤더 앞의 `#` 줄과 인용 방식은 F1 개발자가 보고서에서 가정 항목으로 제안한다(지시서 기준 20). P10의 필수 질문 5와 같은 내용이다.
