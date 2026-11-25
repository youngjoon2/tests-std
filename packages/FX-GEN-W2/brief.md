# FX-GEN-W2 멀티 프로필: 작업공간의 남은 것과 편집 화면의 결함

## 문제

FX-GEN2가 명령줄 적재기의 입력 조립을 계획의 함수 하나(`hbs_plan::assemble`)로 모았다. 기록 머리에는 쓰인 절차 파일을 모두 싣게 했다(기록 판 3). 작업공간은 아직 옛 꼴이다. FX-GEN-W, FX-GEN2, FX-DOC1이 작업공간과 편집 화면 쪽에 남긴 것이 있다. 판정은 `packages/FR/judgment.md`의 「FX-GEN-W의 요청에 대한 판정」, 「FX-GEN2의 요청에 대한 판정」, 「FX-DOC1의 요청에 대한 판정」이다.

| 지적 | 지금의 실패 방식 |
|---|---|
| FX-GEN-W 요청 1, FX-GEN2 요청 3 | 작업공간이 A6·A8·A10의 조립을 따로 적는다. 저장한 실행 입력은 가장 가까운 층의 절차 파일 하나만 싣는다. 그래서 먼 층이나 import한 절차 파일이 있는 프로필로 앱의 엔진 모드 실행을 하면, 명령줄과 다이제스트가 달라 `digest_mismatch`로 거부된다 |
| FX-GEN-W 요청 2 | 앱의 목록 프로필 이유가 영어 한 글이라, 한국어 진단 안에 영어 원인이 든다 |
| FX-GEN-W 요청 3 | 완성의 `dut.` 후보와 폼이 가장 가까운 층의 절차 파일만 본다(`CompletionInput`과 `form`이 `ProcedureLayers`를 받지 않는다) |
| FX-GEN-W 요청 5 | 프로필 사슬 풀이의 경고와 힌트(예: `features-dropped`)가 앱 어디에도 보이지 않는다 |
| FX-DOC1 6a | 인자 폼(`hbs_view_command/src/editing.rs`의 `out_of_range`)이 한계에 묶인 음수를 `min`과 상관없이 거부한다. 계획과 가드는 D-25로 받는다 |
| FX-DOC1 6b의 뷰 몫 | 앱의 뷰가 진단 데이터 `DiagnosticData::Profile`을 보이지 않는다 |
| FX-DOC1 6d | 구조 편집(`hbs_workspace/src/form/author.rs`)이 `개발 중` 팩의 코드 명령을 끈다. 사전 점검과 `packs::command::selected`는 받는다 |
| FX-BRK 요청 2 | 팔레트의 중단점 명령 넷이 늘 켜진 모양이다. 쓸 수 없을 때는 돌린 뒤에야 이유의 알림이 선다(ux 2.1.2는 이유와 함께 꺼 둔다). 가용성 검사는 `assembly_register.rs`에 있다 |
| FX-BRK 요청 3 | `hbstudio/tests/stage6/mod.rs`의 `review_scenario`가 DUT 프로필과 `example.hbt`를 한 번에 연 뒤, `example.hbt` 탭이 활성이라고 가정하고 F4를 누른다. 백그라운드 일의 차례가 바뀌면 DUT 탭이 활성이 되어 두 시험이 실패한다 |
| FX-DOC1 계약 | `hbs_workspace.md` 27.32의 「2단계에는 고르는 화면이 없으므로 앱에서는 늘 이것이다」(`NoDutProfile`)가 낡았다 |

## 목표

위 실패 방식이 나오지 않는다. 같은 프로젝트와 같은 실행 프로필이면 앱과 명령줄이 같은 입력과 같은 다이제스트로 계획을 짓는다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 8절, 위 세 판정
- `packages/FX-GEN-W/report.md`, `packages/FX-GEN2/report.md`(와 `report-r1.md`), `packages/FX-DOC1/report.md`의 "코드와 명세의 어긋남"
- `docs/interfaces/hbs_plan.md`(4.10.1 `assemble`, 2절 표면), `hbs_workspace.md`(27.32, 27.40, 27.40.1), `hbs_files.md`(29절 `RunInputFiles`), `hbs_view_command.md`, `hbs_view_problems.md`, `hbs_view_source.md`, `hbs_cli.md` 20.4

## 판단 (주도 세션)

1. **한 함수.** 작업공간의 벤치 층, 구조 편집의 넣기 검사, 저장한 실행 입력이 `hbs_plan::assemble`(과 `build_assembled`)를 부른다. 작업공간에 따로 적은 조립은 지운다(중복 구현을 남기지 않는다).
2. **실행 입력.** 저장한 실행 입력이 명령줄 A12와 같은 차례로 모든 절차 파일을 싣는다. 같은 입력이면 다이제스트가 명령줄과 같다는 것을 시험이 본다.
3. **완성과 폼의 먼 층.** `CompletionInput`과 `form`이 `ProcedureLayers`를 받는다. 먼 층 그룹의 `dut.` 후보가 나온다.
4. **사슬 풀이의 진단.** 프로필 문서(`*.dut.toml`)의 레지스트리 층이 사슬 풀이의 진단을 그 파일의 줄에 보인다. 명령줄과 같은 줄이다.
5. **음수(D-25).** 인자 폼은 계획과 같은 규칙으로, `min`이 0보다 작은 한계에 묶인 음수를 받는다.
6. **`개발 중` 코드 명령.** 구조 편집이 그 명령을 켠다. 팩의 상태는 화면에 보인다.
7. **정리.** `RunInputFiles`의 `Option` 꼴과 `Listed::NotLoaded`의 한 글 꼴을 정리한다. 다만 쓰는 곳이 모두 범위 안일 때만 한다. 범위 밖(`hbs_cli`, `hbs_knowledge_mcp`)이 깨지면 정리하지 말고 보고한다.
8. **팔레트 가용성(FX-BRK 요청 2).** `availability`가 중단점 명령 넷에 `BreakpointList::reason`을 묻는다.
9. **`stage6`의 경쟁(FX-BRK 요청 3).** 시험이 F4 전에 원문 탭을 명시적으로 활성화한다. 시험의 뜻은 바꾸지 않는다.

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-LANE(g1)이 `hbs_view_steps`·`hbs_view_diagram`·`hbs_ui`의 레인을, FX-BRK(g2)가 중단점을 고칠 수 있다.
- 같은 때 N 차선이 `hbs_engine`, `hbs_record`, `hbs_cli`를 고친다.
- 이 꾸러미는 그것들을 고치지 않는다. `hbs_plan`에서는 `assemble`, 완성, 폼, `Listed`만 고친다.
- `hbstudio`의 새 시험은 `tests/fx_gen_w2/` 아래에 두고, `mod fx_gen_w2;` 줄을 `tests/hbstudio.rs`의 `mod fx_res;` 줄 바로 뒤에 둔다.

## 수용 기준

공통 규칙 4절. 더해서:

1. `fixtures/s8/multi_profile/`의 `procedures` 칸으로 작업공간의 저장한 실행 입력 다이제스트를 계산하고, 명령줄(`hbs_cli`의 `fx_gen2` 시험이 적은 값)과 같은지 손 기대로 본다.
2. 먼 층 그룹의 `dut.` 완성 후보가 나온다.
3. `features-dropped`가 프로필 문서의 그 줄에 보인다.
4. 인자 폼이 `min < 0`인 한계의 음수를 받고, `min ≥ 0`이면 지금처럼 거부한다.
5. 새 화면 라벨은 두 언어다. 새 상태 낱말은 없다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-GEN-W2\report.md`
