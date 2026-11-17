# 프로필 문서 초안 (결정 기록 29의 1, ADR 0013)

- 작성: reviewer-hbstudio-1, 2026-11-17. 매니저가 검토해 main에 넣는다.
- 기준: main 73713b6. main 6dc4db0(T064 병합 뒤)에서도 바뀌는 곳의 글자가 그대로다.

## 파일

| 이 폴더의 파일 | 넣을 자리 | 종류 |
|---|---|---|
| `0013-profiles-via-hilbench.md` | `docs/adr/0013-profiles-via-hilbench.md` | 새 파일, 전문 |
| `P9-profiles.md` | `docs/contracts/proposals/P9-profiles.md` | 새 파일, 전문 |
| `edits.md` | 기존 파일 다섯의 바꿀 곳(찾을 글자 → 바꿀 글자 16짝) | 아래 |

`edits.md`가 바꾸는 파일:
- `docs/spec/requirements.md` R1~R7
  - RUN-5의 줄과 수용 기준
  - 새 묶음 `1.9.1 프로필 (PRF)`(PRF-1~4)
  - 범위 밖 한 줄, 계약 공백 한 줄, 제안의 수
- `docs/spec/ux.md` U1~U3: 상태 표시줄, 명령 설명 패널, 패널 절의 프로필 규칙
- `docs/adr/README.md` A1: 0013 색인 줄
- `docs/contracts/proposals/README.md` P1~P4: 9건, 색인 줄, "P2~P9"
- `docs/spec/glossary.md` G1: "프로필" 용어. 요청 밖이라 매니저가 고르면 넣는다

## 가정 행(assumed-contract)은 지금 필요 없다

- 이번 결정이 기대는 hilbench 동작은 모두 이미 가정 행이 있는 문서 사실이다.
  - 실행 요청의 `bench_config`: HC-092
  - bench 파일의 `dut` 포인터: HC-130·HC-131
  - 병합 순서: HC-135
  - Batch의 `bench_id`: HC-142
- P9의 내용은 지금 hilbench에 없는 것의 요청이다. 그래서 가정 목록이 아니라 제안서에 둔다(`proposals/README.md`의 "무엇이고 무엇이 아닌가").
- 가정 행이 필요해지는 때는 둘이다: 대역이 P9의 제안 계약으로 응답하게 하는 작업, 또는 P9의 답이 온 뒤의 클라이언트 작업. 그때 그 작업의 지시서가 행을 올린다.

## 겹칠 수 있는 곳(reviewer-hbstudio-3의 저작 형식 초안)

결정 기록 29에 따르면 reviewer-hbstudio-3이 ADR 0014와 P10, 요구사항·UX 줄을 같이 쓴다. 다음 짝은 같은 줄을 건드릴 수 있다.
- **R6·R7**(`requirements.md`의 "제안 8건"과 ⑧ 줄), **P1·P2**(`proposals/README.md`의 "8건")
  - P10도 같은 줄을 바꾼다.
  - 둘을 다 넣으면 수는 10건이고, ⑨ 뒤에 ⑩이 붙는다.
- **A1**(`adr/README.md`의 0012 줄 뒤): 0014의 줄도 같은 자리에 붙는다. 0013 → 0014 순으로 넣으면 된다.
- **P4**("P2~P8은 같은 틀을 쓴다"): P10이 같은 틀이면 "P2~P10은"이 된다.
- 그 밖의 짝은 이 초안만의 자리다. 다만 R3의 찾을 글자 `### 1.10 품질·공학 (NFR)`을 저쪽도 쓰면 순서에 따라 깨진다. 그때는 저쪽 묶음을 1.9.1 다음에 둔다.

## 쓰지 않은 것

- `docs/architecture/interfaces.md`의 접점 표에는 줄을 더하지 않았다. 프로필이 접점 5(명령 지식)·7(hilbench 클라이언트)에 들어가는 모양은 P9의 답 뒤의 작업이 정한다.
- `quality-rules.md` ST-1(UI 상태 목록)은 바꾸지 않았다. 폴더별 마지막 프로필을 기억할지는 P9의 답 뒤에 정한다(ADR 0013 "정하지 않은 것").
- 사용자 요구의 원문 번호(U9 등)는 매기지 않았다. 출처 칸에는 "사용자 중간 요구 N(2026-11-17)"이라고 적었다. 번호를 매긴다면 저작 형식 초안과 함께 `requirements.md` 0절에서 한 번에 정하는 것이 좋다.
