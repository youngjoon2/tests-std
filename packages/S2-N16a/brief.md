# S2-N16a 2단계 물결 4: `hbs_cli`의 적재기, `hbs check`, `hbs plan`
- package: S2-N16a | 단계: 2 | 물결: 4 | 차선: N

## 문제

계약 50(2단계의 명령줄과 적재: `hbs check`, `hbs plan`, 팩 자리에서 짓는 레지스트리, 목록의 프로필, 메시지)의 글과 골격이 계약 3부로 병합되었다(S2-C3 행 i3, 수정 회차 포함). `hbs.exe`는 아직 1단계의 적재 길과 `run`, `fmt`만 안다. 이 꾸러미가 세 명령이 같이 쓸 적재기와 `check`, `plan`을 채운다. `run`은 건드리지 않는다(S2-N16b).

## 목표

- `hbs_cli.md` 20.14절의 S2-N16a 행 전부: 20.4절의 A0~A10, 20.5절, 20.6절, 20.9절의 사용법 오류와 적재 오류, 레지스트리 문제의 줄, `parse_args`의 `check`와 `plan`, 사용법 줄, 명령 없음의 글.
- 부록 A 5절의 수용: `hbs check`가 `fixtures\s2\errors\boot.hbt`에 `boot.diag`의 줄을 `boot.messages`의 글로 보이고, `hbs plan`이 시나리오마다 `<id>.plan`을 보인다(`ex_boot`는 `ecu_a`와 `ecu_b`로).

## 필독

- `docs\interfaces\hbs_cli.md` 7절, 8절, 20절 전체. `hbs_files.md`(사슬, 발견과 적재, `find_project`, 이미지, import), `hbs_plan.md`(입력, `build`, 계획 글, 진단의 데이터), `hbs_catalog.md`(레지스트리와 그 문제, `group_command`). 설계 5장, 6.9절.
- `D:\hbstudio-wt\coord\packages\S2-C\part-lang.md` 5절(부록 A: 명령줄의 수용).
- `D:\hbstudio-wt\coord\packages\S2-C\plan.md` 0절, 7.2절의 S2-N16a 행. `S2-C\decisions.md` 21~22절(명령 없음의 글), 28절(S2-N7의 `ecu_b`), 29절의 2, 31절의 3, 32절의 2와 6, 34절의 12, 39절.
- `D:\hbstudio-wt\coord\packages\S2-C3\report.md`(수정 회차의 절, 행 i3 소절과 그 요청 9, 11), `S2-N8\report.md`, `S2-N9b\report.md`.

## 계약과 접점

- 표면, 동작, 진단과 계획의 기준 파일은 계약 문서가 정한다. 기준 파일(`fixtures\`)과 다른 크레이트의 fixture는 고치지 않는다. 명령이 기준과 다르게 답해야 하면 멈추고 보고한다.
- 결정 17절: 이 꾸러미가 없앤 골격과 정한 읽기를 `hbs_cli.md`에 적는다.
- **넘어온 것:**
  - 결정 31절의 3과 39절의 C4: 진단의 메시지 글은 `boot.messages`가 기준이다.
  - 결정 29절의 2: 팩 그룹의 줄은 `PlanInput::pack_groups`로 계획에 준다. 결정 32절의 2: 프로젝트 팩 자리는 그 폴더가 있을 때만 적재기에 준다. 결정 32절의 6: 발견은 링크를 따라가지 않고, `TooMany`인 자리는 팩을 주지 않는다.
  - 결정 34절의 12: 20.14절과 S2-C3 행 i3의 요청 9가 적은 넘김 목록(1단계 시험 가운데 이 꾸러미가 기대를 바꾸는 것, 수정 회차 F25가 더한 넷 포함)을 이 꾸러미가 바꾸고 근거를 보고서에 적는다. 그 밖의 1단계 시험은 고치지 않는다. `Install::packs()`를 `PRODUCT_PACKS`와 합친다(i3의 요청 11).
  - 결정 21~22절: `check`와 `plan`을 명령으로 만들면 명령 없음의 글이 20.9절의 글로 바뀌고 그 시험도 바뀐다(병합 때마다 사실).
  - 결정 28절: 1단계 적재에서 읽히지 않던 `ecu_b`가 이 적재기로 읽힌다.
  - 결정 39절의 C8: `hbs check`의 `[정적 검사] 건너뜀(<이유>): <제목>` 줄은 그대로다(`ux.md` 3절이 그 예외를 적었다).
- `run`의 적재 길(1단계의 6.1절 1~6, `STD_TYPE_FILES`, `Install::type_files`)은 바꾸지 않는다. `run`이 이 적재기로 바뀌는 것은 S2-N16b다.
- 시험은 실제 장비나 포트를 열지 않는다. 프로세스 시험은 testkit의 한도 있는 감독기 아래이고, 디스크는 이 worktree의 `target\` 아래 임시 폴더(한글과 공백이 든 이름)만 쓴다. 사용자 팩 자리(`%LOCALAPPDATA%`)를 읽지 않는다(OD-62).
- 같은 main에서 S2-N15(`hbs_simhost`)가 다른 worktree에서 돈다. 이 꾸러미는 `hbs_simhost`를 고치지 않는다.

- **S2-N9b에서 넘어온 것**(결정 42절의 6): `hbs check`의 말뭉치 글은 `Diagnostic::message` 그대로다(`boot.messages`와 같다). `hbs plan`의 `.plan` 대조는 파일 통째다.
- **S2-CGb3에서 넘어온 것**(S2-CG 결정 27절의 6, 7): 목록의 프로필(`duts` 줄이 부르는 이름)을 프로필 파일로 찾는 규칙은 `hbs_files`의 공개 함수 하나로 쓴다. 명령줄과 G 차선의 작업공간(S2-G11)이 같은 함수를 쓴다. 그 함수와 그 시험, `hbs_files.md`의 그 절만 고친다. TOML 복호기(`decode_bench`, `decode_dut_layer`)에 주는 이름은 그 파일의 이름이다(프로필은 `hbs_files::profile_name_of`, 벤치 파일도 같은 규칙). `hbs_cli.md` 20.4절에 적는다.
## 범위 밖

- `hbs run`의 넓힘과 스트림(S2-N16b), 데이터 경로의 전환(S2-CX).

## 수용 기준

1. `hbs_cli.md` 20.14절의 S2-N16a 행의 사례마다 시험이 있다: 건너뛴 테스트의 줄, 목록의 프로필(읽힘, 없음, 사슬 오류), `find_project`의 세 거절, 프로젝트가 다른 테스트 파일, 레지스트리 문제 행마다 하나.
2. 부록 A 5절: `boot.diag`와 `boot.messages`, 시나리오마다의 `<id>.plan`이 바이트로 같다(CHK-5의 `check`와 `plan` 쪽).
3. 넘김 목록의 1단계 시험만 바뀌었고 각각의 근거가 보고서에 있다.
4. 이 꾸러미 몫의 골격(`check`, `plan`)이 없다. 범위의 하류 크레이트 시험이 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서와 부록이 정하지 않은 메시지 글, 줄의 차례, 종료 코드, 적재의 차례를 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N16a\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
