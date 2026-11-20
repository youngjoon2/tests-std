# S2-C4 2단계 계약 변경(N 차선): 조각이 파일 바이트를 싣는다, `debugger@1` 쌍둥이의 `reset`, 앱 자리, 범위 패치의 규칙
- package: S2-C4 | 단계: 2 | 물결: 계약 변경(S2-N6 뒤, S2-N8 앞) | 차선: N

## 문제

병합된 계약 23, 24, 26에 빈 곳이 남았다(`D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 23절의 9, 25절, 27절).

1. **적재 문제의 발췌.** 팩을 적재할 때의 문제(`hbs_catalog`의 `PartProblem::NotToml`, `Manifest`, `Findings`)는 발췌를 싣지 못한다. 조각(`PackPart`, `TypeFilePart`)이 매니페스트와 타입 파일의 바이트를 지니지 않기 때문이다(`hbs_files.md` 16.1절의 마지막 행). 부록 B D-2.3은 지적이 그 파일의 바이트와 함께 남는다고 하고, ACC-2.3은 적재 문제의 발췌를 요구한다. 주도 세션이 길 (a)를 골랐다: 조각이 그 파일의 바이트를 싣는다.
2. **설계 14장의 `boot.hbt`가 시뮬레이션되지 않는다.** `debugger@1`의 쌍둥이에 `reset` 항목이 없어 `probe.reset mode=halt`가 `Unsupported`다. 설계 14장은 그 시뮬레이션 실행이 종료 코드 0으로 끝난다고 적는다. 설계 14장은 그대로 두고 쌍둥이를 넓힌다. 행 e1의 판단으로는 모드 낱말(`halt`, `run`)이 상태 낱말이 아니고 동작 항목에는 갈래가 없다(`hbs_catalog.md` 22절 13행).

3. **앱 자리.** 앱 조립과 작업공간이 로밍과 로컬의 `hbstudio\` 폴더, 제품 팩 자리를 얻을 길이 없다. 계획의 OD-43 (a)는 그것을 `hbs_files`의 함수 하나로 정했는데 계약 23에 들지 않았다(`hbs_workspace.md` 27.26의 1, `S2-CG\decisions.md` 21절의 1).
4. **범위 패치의 정하지 않은 규칙.** `hbs_files.md` 21절이 빈 문서, 줄바꿈 없는 마지막 줄 뒤의 넣기와 지우기, 뿌리 표의 몸 끝을 정하지 않았다. 주도 세션이 정했다(`S2-CG\decisions.md` 21절의 2: 규칙 (a)~(d)).

그리고 증명 규칙(L-7)의 남은 하나: `hbs_catalog.md` 16.4절의 예 `demo.speed`(결정 23절의 18).

## 목표

- 적재의 조각이 그 매니페스트와 타입 파일의 바이트를 싣고, 적재 문제마다 발췌가 계약에 있다. `hbs_files.md` 16.1절과 29.1절, `hbs_catalog.md` 23절이 그것을 적는다.
- `debugger@1`의 쌍둥이가 `reset(mode)`에 답한다: `mode = halt`면 멈춘 상태, `run`이면 도는 상태가 된다. 그 항목이 std 팩 파일, fixture, 다이제스트, 문서(`hbs_catalog.md` 17.2절, `hbs_sim.md` 13절의 debugger 표)에 있다. 쌍둥이의 꼴로 쓸 수 없으면 가장 작게 꼴을 넓히고, 넓힌 꼴의 해석은 계약 문서에 적는다(해석기 본문은 S2-N10의 몫이다).
- `hbs_catalog.md` 16.4절의 예가 팩 id `demo`를 쓰지 않는다.
- `hbs_files`에 앱 자리(로밍과 로컬의 `hbstudio\` 폴더, 제품 팩 자리)를 주는 함수가 있다: 표면, 문서, 시험. 아는 폴더는 Windows의 known-folder 호출로 얻고, 얻지 못하면 원인이 보이는 오류다(fallback 경로 없음, 환경 변수 읽기 없음). 폴더를 만들지 않는다(만드는 것은 쓰는 쪽이다, 결정 21절의 3). 제품 팩 자리의 규칙은 설계 4장과 `hbs_files.md`가 이미 적은 것을 따른다.
- `hbs_files.md` 21절이 규칙 (a)~(d)를 적는다. 패치의 본문은 S2-N8의 몫이다.
- `hbs_catalog`의 계약 26 몫 둘과 16.6절 하나(결정 28절의 1~3): `group_command`를 부른 쪽이 23.6절의 1부터 센 줄 번호를 얻는다(문서를 받거나 줄 id를 돌려준다. 네가 고른다). 값이 없는 범위·기본값의 그룹 줄은 그 줄과 지적을 실은 `GroupCommandError`의 갈래다. 16.6절이 '열거 타입의 필드는 그 열거의 낱말을 변수보다 먼저 읽는다'(24절의 읽기 4)를 규칙으로 적는다. 이 셋의 본문과 시험도 이 꾸러미가 쓴다(`hbs_catalog`의 마지막 물결 꾸러미 S2-N6이 병합된 뒤다).

## 필독

- `docs\interfaces\hbs_catalog.md`(16절, 17절, 21~23절), `hbs_files.md`(14절, 16.1절, 29절), `hbs_sim.md` 1~16절, `demo-pack.md` 4~5절, 설계 3장과 14장.
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 23~28절, `S2-C\part-data.md`(부록 B) D-2.3, D-3.3, D-3.5, D-4.
- `D:\hbstudio-wt\coord\packages\S2-C2\report.md`(수정 회차의 보고. 특히 "리드에게 요청" 3과 7), `S2-N6\report.md`.

## 계약과 접점

- 계약 변경 꾸러미다. 바꾸는 표면은 위 목표의 셋뿐이다. 바꾼 시그니처와 꼴은 문서의 "계획의 글자보다 더 정한 것" 표에 적는다.
- `debugger.type.toml`을 바꾸면 함께 바뀌는 것(S2-C2 수정 회차의 요청 7, 결정 28절의 5): `std_debugger_v1()`(그래야 `tests/std_decode`와 `build`가 통과한다), 다이제스트 다섯 자리(`std.txt`, `registry.txt`, `demo.txt`, `hbs_files.md` 29.4절, `demo-pack.md` 4절). 다이제스트는 손으로 계산하고 두 도구로 견준다.
- 매니페스트: `crates\hbs_files\Cargo.toml`(보호)에 `windows`의 known-folder에 필요한 기능만 더한다(`docs\architecture\dependencies.md`의 `windows` 기능 규칙, 판 =0.62.2 하나). `Cargo.lock`(보호)은 `update` 없이 바뀌고, `hbs_files` 항목과 `windows`의 기능 밖이 바뀌면 멈추고 보고한다. 앱 자리 함수는 장비나 네트워크를 건드리지 않는다. 시험은 실제 사용자 폴더의 경로를 fixture나 단언에 넣지 않는다(AGENTS 4절).
- `load_registry`의 본문은 S2-N8의 몫이다. 이 꾸러미는 조각의 모양, fixture, 문서와 그 모양을 짓는 하류의 리터럴을 고친다.
- 하류(`hbs_files`, `hbs_plan`, `hbs_sim`, `hbs_engine`, `hbs_simhost`, `hbs_cli`)가 컴파일되고 시험을 통과해야 한다(W-1).
- 같은 main에서 S2-N7(`hbs_bench`), S2-C3(`hbs_plan`, 엔진, 시뮬레이터 호스트, 명령줄, 기록), G 차선 꾸러미가 다른 worktree에서 돈다. 이 꾸러미는 그 크레이트의 src와 tests를 고치지 않는다. `hbs_sim.md`는 13절만 고친다(17~27절은 S2-C3의 몫).

## 범위 밖

- 각 크레이트의 본문(S2-N8 적재기, S2-N10 쌍둥이 해석기). 설계, 화면 기준, 결정 기록.

## 수용 기준

1. 조각이 파일 바이트를 싣고, 적재 문제마다 그 파일의 발췌가 있거나 없는 이유가 계약에 있다. 그 모양을 보는 시험이 있다.
2. `debugger@1`의 쌍둥이에 `reset` 항목이 있고, 파일과 fixture가 같다는 자료 시험(쌍둥이의 값 포함)이 통과한다. `hbs_sim.md` 13절의 debugger 표에 `reset`의 두 모드 행이 있다.
3. 다이제스트 다섯 자리가 새 바이트와 같다.
4. `crates/*/src`(`src/fixtures` 밖)와 std 팩, `hbs_catalog.md`의 예에 팩 id `demo`가 없다(`demo-pack.md` 5절의 검색).
5. 앱 자리 함수가 있고 시험이 있다(얻은 폴더의 꼴, 얻지 못할 때의 오류). `hbs_files.md` 21절에 규칙 (a)~(d)가 있다.
6. 핵심 gate가 통과한다(범위의 하류 크레이트 시험도 돈다).

## 추측 금지

- 쌍둥이의 꼴을 넓혀야 할 때 계약이 정하지 않은 문법을 만나면, 가장 작은 꼴을 고르고 그 이유를 보고한다. 설계 14장을 고치지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-C4\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
