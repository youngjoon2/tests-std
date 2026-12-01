# CSVD CSV 초안 가져오기 (구현 에이전트, n5)

- 공통 `D:\hbstudio-wt\coord\packages\P2\common.md`를 먼저 읽는다. worktree `D:\hbstudio-wt\n5`, 가지 `pkg/CSVD`.
- **설계.** `DRAFT-2.md` 4절 전체다. 소유자 결정은 J113의 4다.
  - 자리는 새 줄 머리 키워드 `unconverted`다.
  - 대응표 판 2에 `kind = "call"`을 넣는다.
- **이 꾸러미는 계약 변경과 N 구현을 함께 한다.**
  - **ADR 0056.** ADR 0038의 결정 4·5·9를 고친다.
  - **설계 6장.** 6.2·6.4·6.6절의 키워드, 문법, 줄 표를 고친다.
  - **13장.** CSV 줄을 고친다.
  - **계약.** 4.5절의 계약 문서들이다.
  - **fixture.** 이유마다 하나인 짝 fixture(CSV와 기대 초안 `.hbt`), 대응표 판 2의 fixture를 손으로 쓴다.
  - **구현.** `hbs_script`(키워드, 줄의 꼴, `fmt`), `hbs_catalog`(대응표 판 2), `hbs_plan`(`scenario_csv`의 초안 방향, 다시 변환, `unconverted-line` 진단), `hbs_cli`(`--draft`).
- **화면은 하지 않는다.** 가져오기 갈래, 빠른 수정, 탭 표시, 카드의 자리 줄은 뒤의 CSVD-G가 한다. 다만 G가 쓸 공개 표면(초안 변환 결과, 다시 변환 함수, 진단 수)은 이 꾸러미가 계약에 적고 시험한다.
- **수용 기준.** `DRAFT-2.md` 4.6절의 CSVD-N 1~6, 그리고 핵심 gate PASS.
- **경계.**
  - 엄격한 변환과 CSV 보기 토글의 동작은 바뀌지 않는다.
  - AI의 `import_test`는 초안 갈래를 쓰지 않는다.
  - 형식 판 `hbt 1`은 그대로 둔다.