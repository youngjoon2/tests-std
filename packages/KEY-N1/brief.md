# KEY-N1 키 파일 해석과 유효 표 (구현 에이전트, n1)

- **worktree.** `D:\hbstudio-wt\n1`, 가지 `pkg/KEY-N1`.
- **공통.** `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. 이 PC는 공용이다. CPU 부하 시험은 J122대로만 한다(`ONB\common.md` 끝).
- **계약은 정해져 있다(KEY-C가 병합함).**
  - ADR 0064·0065
  - 계약 `docs\interfaces\hbs_keymap.md` 전체, `hbs_files.md` 42절
  - 손 fixture `fixtures\s12\keymap\`
  - 설계 초안 `packages\DRAFT\DRAFT-KEY.md` 6절의 수용 기준
  - 소유자 결정 J126, 판정 J133(`packages\IMP\plan.md`)- **이 꾸러미가 하는 일.** 순수 크레이트 `hbs_keymap`의 골격 함수 여섯을 구현하고 `NotInThisStage`를 지운다: `KeySequence::parse`, `Catalog::new`, `decode_keymap`, `effective`, `check_candidate`, `continuations`.
  - 키 글자의 문법과 정규형
  - 카탈로그 규칙: 잠긴 묶음, 정책 셋
  - 파일 풀기: 행과 행 오류
  - 유효 표 계산: 기본 − `unbind` + `bind`, 그 위에 잠긴 묶음
  - 충돌 계산
  - 녹화 판정
  - 대기 중 이어질 묶음
  - TOML 바이트의 해석은 `hbs_files`와 `hbs_schema`의 나무를 쓴다(계약대로). gpui에는 닿지 않는다.
- **수용 기준(DRAFT-KEY 6 KEY-N1 + 계약).**
  1. 키 글자 정규형의 왕복. 목록 밖 이름과 길이 초과는 이유가 다른 오류다.
  2. fixture마다 기대한 행과 행 오류가 나온다: 줄, 이유, 원문. `keymap.cases`를 그대로 읽어 맞추고, 손 바이트는 바꾸지 않는다.
  3. 잠긴 키에 닿는 행은 모든 꼴이 거절된다. 어떤 입력에서도 결과에 잠긴 묶음이 그대로 있다. 이것을 임의의 행 목록으로 속성 시험한다.
  4. 첫 키 규칙, 부품 키, 정책 `키 없음`의 거절이 저마다의 이유로 나온다.
  5. 충돌 넷이 저마다의 상태로 나오고, 이기는 줄이 등록 차례의 규칙과 같다.
  6. 임의의 바이트에서 panic이 없다(속성 시험).
  7. 계약과 코드가 맞지 않으면 계약을 고치지 말고 보고한다.
  8. 핵심 gate PASS.
- **별도 검토.** 병합 전에 Fable 5.2가 입력 검증 렌즈로 본다. KEY-N2와 함께 본다.
- **보고.** 마지막 줄은 `REPORT KEY-N1 <커밋> gate=PASS|FAIL`.