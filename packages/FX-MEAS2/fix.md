# FX-MEAS2 수정 회차 1
- reviewed_commit: 2cb1e61bea0198b2e98d2fafbfd4fdcc7fba3dba | base(새): 2e8d116ec7211b0138a9018149025e9a328896d8

주도 세션이 보고(`report-r1.md`)와 차이의 요점을 읽었다. 결함과 판단은 아래뿐이다. 나머지는 받는다.

## 결함

F1 [주요] 팔레트 명령 수 시험. 범위가 좁았다(주도 세션의 잘못).
- 범위에 `crates/hbstudio/tests/scenario/commands.rs`를 더했다.
- 실패 방식: `2cb1e61`에서 `scenario::commands::the_part2_commands_and_part1_are_every_registered_command`가 81 대 80으로 실패한다. 기대는 새 팔레트 명령까지 센 수로 통과하는 것이다.

F2 [주요] main과의 충돌.
- 범위 파일의 base가 `2e8d116ec7211b0138a9018149025e9a328896d8`(FX-ASK1이 든 main)로 바뀌었다.
- 이 회차에서는 그 커밋을 가지에 `git merge`하는 것을 허용한다. fetch는 하지 않는다. 그 커밋은 이미 저장소에 있다.
- 충돌은 보고가 적은 두 곳(`crates/hbs_record/src/export.rs`의 근거 블록, `docs/interfaces/hbs_record.md`의 「줄 단위 내보내기 판 1」)에서 풀어라.
- 실패 방식: 지금 가지를 main에 병합하면 두 파일이 충돌한다. 기대는 둘 다 지켜지는 것이다.
  - FX-ASK1의 근거 규칙(끊은 `operator`도 근거 후보, 사람의 답의 `observed`·`origin`)
  - 이 꾸러미의 규칙(머리의 입력에 없는 파일의 줄이면 `expected`가 빈 글)
- 병합 뒤 FX-ASK1의 손 기준과 이 꾸러미의 손 기준이 모두 바이트로 같아야 한다. FX-ASK1의 손 기준은 `fixtures/s9/operator/*.xml`과 `hbs_cli` `tests/fx_ask1`의 CSV 상수다.

## 요청에 대한 판단

- 요청 3(문서 2차): 받는다. `fixtures/README.md`의 새 fixture와 설명서는 FX-DOC3이 한다. 이 회차에서 고치지 않는다.
- 요청 4(`evidence_file` 열): 하지 않는다. 내보내기 판이 바뀌는 계약 변경이다. 후속 후보로 적어 둔다.

## 하는 법

- 같은 worktree와 가지(`pkg/FX-MEAS2`)에 커밋을 더한다. 보고한 커밋은 다시 쓰지 않는다.
- 핵심 gate를 새 범위 파일로 다시 통과시킨다.
- `report.md`를 새로 쓴다. 「변경 요약」의 맨 앞에 F1, F2마다 한 일을 적는다.
