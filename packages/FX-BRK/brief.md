# FX-BRK 중단점 목록 (물결 3)

## 문제

설계에 있는 디버거 화면에 중단점 목록이 없다(`packages/FR/judgment.md` 3절 물결 3의 「중단점 목록」).

- **FR-GAP-23, FR-UXB-30.** 여러 파일과 그룹 파일에 건 중단점을 한곳에서 볼 수 없다. 그래서 끄거나 지우거나 그 줄로 가려면 파일을 하나씩 열어 gutter에서 찾아야 한다.
- **본보기.** Zed 디버그 패널에는 Breakpoints 목록이 있다(`docs/spec/zed-reference.md` §2.11, §20.2, §20.6). Space로 켜고 끄고, Backspace로 지운다.
- **ux에 적히지 않은 차이.** ux 0절은 적히지 않은 차이를 결함으로 본다. 이 차이는 ux 2.1절에 적혀 있지 않다.

## 목표

1. 실행·디버그 패널(또는 설계 10장이 정한 디버거 자리)에 중단점 목록이 있다. 목록은 열린 프로젝트의 모든 중단점을 보인다.
   - 한 행은 파일, 줄, 그 줄의 원문 앞부분, 상태다.
   - 상태 낱말은 ux 3절의 중단점 축이다: 켜짐·꺼짐, 확인 대기, 위치 잃음, 걸 수 없는 이유.
2. 목록에서 할 수 있는 일:
   - 켜고 끈다(Space).
   - 지운다(Backspace·Delete).
   - 모두 지운다. 확인을 거친다.
   - 그 줄로 간다(Enter).
   - 키보드와 팔레트로 모두 닿는다.
3. 목록과 gutter는 같은 상태다. 한쪽에서 바꾸면 다른 쪽이 바로 따른다.
4. ux 2.1절의 디버거 행이 이 목록을 적는다.

## 필독

- `AGENTS.md`(11절: 모델은 스냅샷과 사건, 뷰는 render 안에서 계산하지 않음, 행 높이 고정과 가상화)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- 지적 원문: `FR-C\review-GAP.md`(FR-GAP-23), `FR-C\review-UXB.md`(FR-UXB-30)
- 설계 8장(디버깅), 10장(실행·디버그 패널)
- `docs/spec/ux.md`(0절, 2.1절, 3절의 중단점 축, 7절 키), `docs/spec/zed-reference.md` §2.11, §20.2, §20.6
- `docs/interfaces/hbs_workspace.md`(중단점), `hbs_view_run.md`, `hbs_view_source.md`(gutter), `hbs_debug.md`, `hbstudio.md`

## 판단 (주도 세션)

1. **진실의 자리.** 중단점의 진실은 지금 gutter가 쓰는 작업공간의 중단점 모델이다. 목록은 그 스냅샷을 그린다. 따로 상태를 두지 않는다.
2. **실행 중.** 실행 중에 목록에서 바꾼 중단점은 gutter에서 바꾼 것과 같은 길로 엔진에 간다. 그래서 「확인 대기」도 같다.
3. **사라진 파일.** 파일이 지워졌거나 프로젝트 밖으로 나간 중단점은 목록에서 숨기지 않는다. 그 사실과 함께 보인다. 지우는 것은 사람이다.

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-LANE(g1)이 `hbs_view_steps`, `hbs_view_diagram`, `hbs_ui`의 레인을 고친다.
- 뒤에 FX-GEN-W2가 `hbs_workspace`의 분석과 완성을, FX-UI2e가 `hbs_view_run`과 `hbs_view_results`의 낱말을 고친다.
- 이 꾸러미는 중단점과 그 목록만 고친다. 고친 줄이 적을수록 병합이 쉽다.
- `hbstudio`의 새 시험은 `tests/fx_brk/` 아래에 두고, `mod fx_brk;` 줄을 `tests/hbstudio.rs`의 `mod fx_ui1;` 줄 바로 앞에 둔다. 새 팔레트 명령은 새 표 파일(`commands_brk.rs`)에 둔다. `assembly_commands.rs`의 명령 사슬에 한 줄을 더하되, 다른 표의 줄과 붙지 않게 한다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 두 파일과 그룹 파일에 중단점을 건 예제로 창 없는 gpui 시험을 한다. 본다:
   - 목록이 모두를 보인다.
   - Space로 켜고 끈다. Backspace로 지운다. 모두 지우기는 확인을 거친다. Enter로 그 줄로 간다.
   - gutter가 같은 상태를 보인다.
2. 실행 중 바꾼 중단점이 목록에서 「확인 대기」다. 엔진 확인 뒤에는 바뀐다. 재생 상대나 기존 디버그 시험의 꼴로 본다.
3. 지워진 파일의 중단점이 그 사실과 함께 남는다.
4. 새 화면 라벨은 두 언어다. 새 상태 낱말은 없다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-BRK\report.md`
