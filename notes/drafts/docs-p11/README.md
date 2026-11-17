# 제안 P11(명령 분류) 문서 초안 (결정 기록 34)

- 작성: reviewer-hbstudio-1, 2026-11-17. 기준 main 80549f9078fc041ad1989613822e9aa4a821c735.
- 근거: 조율 폴더 `notes\drafts\classification-supply.md`. 계약 작업의 지시서 초안은 같은 폴더의 `P11-classification-contract-brief.md`이고, 이 문서들의 최종 행 번호에 맞췄다.
- 각 파일은 최종 전문이다. 경로는 저장소 경로 그대로 이 폴더 아래에 있다. 기존 파일은 기준 커밋의 파일에서 바꾼 곳 말고는 바이트까지 같다. 스크립트로 찾을 글자가 한 번씩 있는지 확인하고 바꿨다. 줄바꿈은 LF다.

## 바뀐 파일

| 파일 | 바뀐 것 |
|---|---|
| `docs/contracts/proposals/P11-command-classification.md` | 새 파일. P2~P10의 틀: 문제(문서 인용) → 최소 요청 → capability 이름 → hbstudio가 하는 일 → 없을 때 → 열린 질문 다섯 |
| `docs/contracts/assumed-contract.md` | 0절 출처 줄의 `제안 P1~P8` → `P1~P11`. 15절(제안에만 있는 것)에 HC-226~HC-230. HC-199 끝의 "분류·역할·증거 종류는 이 원소에서 읽지 않는다" 뒤에 P11 예외를 가리키는 문장 하나 |
| `docs/contracts/questions-for-hilbench.md` | Q-03·Q-04·Q-48의 질문 칸 끝에 "제안 P11(…)이 그 자리를 제안한다" |
| `docs/contracts/proposals/README.md` | 10건 → 11건, 날짜 줄(P9~P11), 색인 표에 P11 행, "P2~P11은 같은 틀" |
| `docs/spec/requirements.md` | 제안 수 11건과 ⑪. 계약 공백 표의 분류 줄: 대기 성격·역할·증거 종류도 같다는 것, 처리 칸에 제안 P11과 대역의 표시 |

## 행의 짜임

- **HC-226**: capability `command_classification`과 읽는 규칙 ①~⑥이다. 지시서 결정 2·3이 이 행을 본다.
  - 값은 객체이고, `schema`의 원문이 `1`일 때만 읽는다.
  - capability가 없거나 맞지 않으면 원소의 P11 키를 읽지 않는다. 그때도 capabilities는 성공이다.
  - 키 없음과 `"undetermined"`는 둘 다 "제공 안 됨"이다.
  - 형태 오류는 HC-196·HC-199와 같다.
  - 읽은 값은 미검증이다.
- **HC-227~HC-230**: 키 하나에 한 행이다. 각 행에 키 이름, 타입, 필수·선택, 값의 글자와 접점 5의 내부 의미, 모르는 글자(`Other`), 형태 오류를 적었다.
  - HC-227 `kind`
  - HC-228 `wait`(`kind`, `timeout_param`)
  - HC-229 `roles`(`items`, `complete`)
  - HC-230 `evidence`
- **상태**는 모두 `제안`이다(0절의 상태 표). HC-178~HC-185와 같이 15절에 둔다.

## 매니저가 볼 것

- **행이 넷이 아니라 다섯이다.** 요청은 HC-226~HC-229였다. capability와 공통 규칙을 한 행으로 떼어, 키 네 행이 같은 규칙을 되풀이하지 않게 했다. 지시서 초안도 HC-226~HC-230으로 고쳤다.
- **역할의 완전함(`complete`)은 제안에는 넣고 읽기에는 쓰지 않는다**(HC-229).
  - 접점 5의 `roles`는 완전함을 나타내지 못한다. 빈 목록도 완전하지 않다고 본다(접점 6 문서 10절 `EmptyRolesNotExhaustive`).
  - 계약 작업은 `complete`의 형태만 확인한다.
  - 완전함을 계산에 쓰려면 접점 5와 접점 6을 바꾸는 별도 작업이 필요하다. 그때까지 자원·context 연결은 대역에서도 미확정이 남을 수 있다.
- **"정할 수 없음"과 키 없음은 구분이 남지 않는다.** 접점 5의 `Knowledge::NotProvided`에는 이유가 없다. 구분이 필요해지면 접점 5의 변경이다.
- **호출 경로의 사실**(코드와 대조했다)
  - `Query::Catalog`의 해석은 capabilities를 보지 않는다. 셋을 묶는 것은 `KnowledgeSnapshot::new`다.
  - 지시서 초안은 T074의 경로에서 분류가 보이게 한다. 다만 capability 아래의 형태 오류(HC-226 ④)를 낼 자리가 지금 없으므로, 스냅샷 생성이 실패할 수 있게 하고 T074의 호출 한 곳을 그 실패에 잇는 것을 허용한다(2026-11-17 재점검).
- **MCP**
  - 클라이언트에는 지금 MCP의 catalog 조회가 없다(`hilbench_command_catalog`, 문서 04 §3).
  - P11은 CLI와 MCP 양쪽에 같은 키를 요청한다. 계약 작업은 CLI만이다.
- **손대지 않은 것**
  - HC-154·HC-190·HC-213: "catalog 또는 KB에서 기계적으로 읽을 수 있다"는 가정으로 그대로 둔다. P11은 그 가정이 기댈 자리를 제안할 뿐이다.
  - `plan.md`, `roadmap.md`, ADR: 제안 수를 세는 곳이 이 다섯 파일 밖에는 없다(main에서 찾았다).
