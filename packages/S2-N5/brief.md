# S2-N5 2단계 물결 1c: `hbs fmt` (명령줄의 표준 표기)
- package: S2-N5 | 단계: 2 | 물결: 1c | 차선: N

## 문제

`hbs_script`의 표준 표기(`format`, S2-N4b)가 동작한다. 명령줄의 `hbs fmt`는 아직 1단계에서 박아 둔 답(`쓸 수 없음`)을 낸다. 계약 50의 `fmt` 절(`docs\interfaces\hbs_cli.md` 19절)이 꼴, 동작, 종료 코드, 보장을 정했다. 이 꾸러미가 그 본문을 쓴다(ACC-2.1의 "`hbs fmt`").

## 목표

- `hbs fmt <file.hbt>... [--check]`가 19절과 아래의 결정대로 동작한다.
- 1단계에서 `fmt`를 박아 둔 답과 그 시험이 새 동작으로 바뀐다(`D:\hbstudio-wt\coord\packages\S2-C\step0.md` 1절의 목록).

## 필독

- `docs\interfaces\hbs_cli.md` 전체(특히 3.3절, 8절, 19절), `docs\interfaces\hbs_script.md`의 표준 표기 절(25절)과 3.2절 11, `hbs_testkit.md`.
- `D:\hbstudio-wt\coord\packages\S2-C\part-lang.md` 5절, `S2-C\plan.md` 7.2절의 S2-N5 행, `S2-C\step0.md` 1절.
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 9절 행 c의 5, 19절, 20절.

## 계약과 접점

- 19.7절의 일곱은 주도 세션이 정했다(결정 20절):
  1. `fmt` 뒤 인자는 3.3절의 `run`과 같은 규칙이다: 순서 자유, 두 번 쓴 `--check`는 `Repeated { option: "--check" }`, `-`로 시작하는 다른 인자는 `Unknown`, 파일이 없으면 `Missing { option: "<file.hbt>" }`. 사용법 줄은 둘째 줄로 `사용법: hbs fmt <file.hbt>... [--check]`.
  2. `.hbt`가 아닌 파일은 `UsageError`의 새 갈래 하나이고, 8.1절에 그 행이 하나 생긴다.
  3. 파일마다 따로 처리한다. 한 파일이 실패해도 나머지를 처리한다. 종료 코드는 파일들의 코드 가운데 가장 큰 것이다(2, 1, 0의 차례).
  4. 저장 실패는 코드 2이고, 경로와 실패한 걸음을 말하는 8절의 행이다.
  5. `--check`는 바뀔 파일마다 그 경로 한 줄을 stdout에 쓴다.
  6. 같은 파일을 두 번 받으면 받은 차례대로 두 번 처리한다(경로를 정규화해 견주지 않는다, 3.3절).
  7. 거절되지 않은 파일의 경고도, 단계 라벨도 쓰지 않는다. 정리는 검사가 아니고 경고는 `hbs check`가 보인다.
- 저장은 1단계와 같은 안전한 쓰기(임시 파일, 바꾸기)를 쓴다. 바이트 그대로 둘 파일은 쓰지 않는다.
- 메시지는 8절의 표와 고정 어휘를 따르고, stderr의 비교 규칙(OD-20 (b))을 지킨다.
- 이 꾸러미는 `docs\interfaces\hbs_cli.md`의 19절(19.7의 일곱을 정한 대로 적고 19.6을 닫음)과 8.1절의 새 행만 고친다(결정 17절).
- **S2-C2와 함께 돈다**(결정 20절): S2-C2가 `hbs_cli`의 `load.rs`, `run.rs`, `link.rs`, `session.rs`, `output.rs`와 그 시험을 적응한다. 이 꾸러미는 `fmt`에 필요한 곳(인자, 명령의 갈래, 새 `fmt` 모듈과 그 시험, 메시지 표)만 고치고 그 파일들의 다른 줄을 다시 쓰지 않는다.
- 프로세스 시험은 `hbs_testkit`의 한도 있는 감독기로 `hbs.exe`를 띄운다. 시험 파일은 이 worktree의 `target\` 아래 scratch에 쓴다.

## 범위 밖

- `check`, `plan`, `run`의 변경(S2-N16a, S2-N16b). 다른 크레이트, fixture.

## 수용 기준

1. 19절의 꼴, 동작, 종료 코드, 보장마다 시험이 있다: 바뀔 파일과 그대로인 파일, BOM과 CRLF를 지킴, `--check`의 stdout과 코드, 파일 여럿의 코드, 같은 파일 둘, 저장 실패, `.hbt`가 아닌 파일, 인자 규칙의 거절과 사용법 줄.
2. 1만 줄 문서의 `hbs fmt --check`를 한도 있는 감독기로 돌리고 걸린 시간을 보고서에 적는다(시험은 시간을 단언하지 않는다. `part-lang.md` 3.7의 7).
3. 1단계 `fmt`의 박힌 답을 보던 시험은 새 동작의 시험이 되었고, 그 밖의 1단계 시험은 그대로 통과한다.
4. 핵심 gate가 통과한다.

## 검토

- `hbs_cli`는 ADR 0026의 목록이므로 별도 검토가 하나 있다. 받아들인 결함은 한 번의 수정 회차로 고친다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N5\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
