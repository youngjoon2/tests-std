# KEY-N2 키 파일의 행 패치 (구현 에이전트, g2)

- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/KEY-N2`.
- **공통.** `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. 이 PC는 공용이다. CPU 부하 시험은 J122대로만 한다(`ONB\common.md` 끝).
- **계약은 정해져 있다(KEY-C가 병합함).**
  - ADR 0064·0065
  - 계약 `docs\interfaces\hbs_keymap.md` 전체, `hbs_files.md` 42절
  - 손 fixture `fixtures\s12\keymap\`
  - 설계 초안 `packages\DRAFT\DRAFT-KEY.md` 6절의 수용 기준
  - 소유자 결정 J126, 판정 J133(`packages\IMP\plan.md`)- **이 꾸러미가 하는 일.** `hbs_files` 42절의 행 패치 셋을 구현한다: `[[표]]` 행 더하기, 지우기, 값 바꾸기. 이미 있는 것은 쓰고, 없는 것만 더한다. 오류는 기존 `PatchError` 다섯 갈래로 답한다.
- **수용 기준(DRAFT-KEY 6 KEY-N2 + 계약 42절).**
  1. 행을 더하고, 지우고, 값을 바꾼 뒤 건드리지 않은 바이트가 그대로다(편집 국소성). 주석, CRLF, BOM 없음을 포함한다. 속성 시험으로 본다.
  2. 패치를 적용한 결과를 다시 해석하면 기대한 나무다.
  3. 거부(없는 행, 겹친 키, 꼴이 다른 표)가 계약의 갈래로 나온다.
  4. 핵심 gate PASS.
- **KEY-N1과 나란히 돈다.** `hbs_keymap`은 고치지 않는다.
- **별도 검토.** KEY-N1과 함께 입력 검증 렌즈로 본다.
- **보고.** 마지막 줄은 `REPORT KEY-N2 <커밋> gate=PASS|FAIL`.