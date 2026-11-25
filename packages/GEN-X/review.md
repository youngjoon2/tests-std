# GEN-X 검토

- tree: 39564011ee8202f2904c0059cf4ccd29016b61b4 | lens: X | reviewer: codex

## 수행한 검증

**보드를 추가하거나 삭제해도 보편적으로 적용 가능한가.** 공통 역할과 같은 이름의 보드별 절차만 사용하는 `common.hbt`는 가능했다. 보드 세 종류에서 통과했고, 한 종류를 삭제하고 다른 종류를 추가한 뒤에도 테스트 원문을 그대로 썼다. 가장 큰 제약은 한 파일에 공통 테스트와 보드 전용 테스트를 함께 둘 때 나타났다. 실제로 있는 절차가 `unresolved`가 되고, 적용 대상 밖 테스트의 역할 선언이 선택한 공통 테스트까지 막았다.

- GEN-R과 GEN-V를 한 검토자가 수행했다. 지정 커밋과 가지 `pkg/GEN-X`를 확인했다. 설계 색인과 0–7·11·13·14장, 요구사항·용어집, catalog·bench·sim·files(팩 적재)·adapter·driver_std·conformance·demo-pack 계약, 설명서의 DUT·실행·팩·명령줄·기록 내보내기 항목을 대조했다. 제품 `packs/std`, 전송별 템플릿과 `welcome`, S1–S7 fixture의 단계별 예와 외부 demo 팩을 참고했다.
- Rust 1.98.1 MSVC에서 `.\tools\cargo.ps1 build --offline --locked --target-dir target/gen/build -p hbs_cli -p hbs_simhost`가 성공했다. 실제 설치 배치대로 빌드한 두 실행 파일 옆에 제품 `packs/`를 복사했다. 프로젝트 입력과 실행 증거는 `target/gen/` 아래에만 만들었다. 모든 장비 동작은 시뮬레이션과 가상 시계를 사용했다.
- GUI는 실행하지 않았다. 프로필 선택 사건에서 명령 작성·완성 후보·문제·계획·실행 준비까지 코드를 따라갔다. 아래에서 화면 관련 결과에는 코드 검토임을 표시했다.

## 실습 결과 (GEN-V, GEN-X)

### 같은 테스트를 여러 보드에서 실행한 결과

| 보드 종류 | 역할과 절차 | 같은 `common.hbt`의 계획과 실행 |
|---|---|---|
| `alpha` | 전원·콘솔·CAN·새 압력 셀. `family.hbt`의 `settle`, `purge` | 레일 5 V, `dut.settle` 12 ms, 통과 |
| `beta` | `extends = "alpha"`. 절차와 시뮬레이션 모델을 상속하고 레일을 교체 | 6 V, 12 ms, 통과 |
| `gamma` | 전원·콘솔. `solo.hbt`의 `settle`, 전용 `signal` | 5 V, 24 ms, 통과 |
| `delta` | 삭제 실습 후 추가. `alpha`를 상속하고 절차와 레일을 교체 | 7 V, 36 ms, 통과 |

1. **초기 상태.** `common.hbt`는 `duts`를 생략해 모든 프로필에 적용했다. `all_three.hbt`는 세 보드를 명시했다. 각각 세 번 모두 통과했다. `listed.hbt`의 family 테스트는 `gamma`에서 해당 없음이었고 같은 파일의 공통 테스트는 통과했다. `--tag family`로 그 테스트만 고르면 건너뜀을 기록하고 종료 3이었다. 한 호출에 `--dut` 두 번은 사용법 오류 2였다.
2. **삭제.** 현재 프로젝트에서 `duts/beta.dut.toml`만 지웠다. 공통 테스트는 남은 두 보드에서, 전용 테스트는 각 대상에서 통과했다. `beta`를 직접 선택하면 파일 읽기 오류 2에 기록 폴더가 생기지 않았다. 남은 보드로 실행해도 파일에 `duts ... beta`가 있으면 해당 이름에 `dut-profile-unreadable`이 생겼다. 삭제 전 `beta`의 기록을 삭제 상태에서 양식 둘로 다시 내보냈을 때 각각 종료 0, 원래 출력과 행 단위 차이 0이었다.
3. **추가.** 삭제 상태에서 `delta.dut.toml`과 `delta.hbt`만 추가했다. 공통 테스트는 `alpha/gamma/delta` 전부 통과했고 `delta`의 압력 셀도 통과했다. 삭제된 이름을 계속 열거한 파일은 여전히 거부됐다. 목록 한 줄의 `beta`를 `delta`로 바꾸자 세 보드 모두 통과했다.
4. **공유와 전용.** `commands/shared.hbt` 한 곳에서 7 ms를 17 ms로 바꿨다. `alpha/gamma/delta`에서 계획의 `wait 17 ms`와 실행 통과를 확인했다. `beta`를 복원한 뒤에도 같았다. 각 보드의 `dut.settle` 시간은 위 표대로 따로 남았다. 반대로 `delta.hbt`에서 `purge`만 빼면 공통 테스트는 통과하고 이를 부르는 셀 테스트만 거부됐다. 아래 부록의 `project/`는 재현을 위해 초기 세 보드로 복원한 상태다.
5. **화면.** 설명서의 상태 표시줄에는 선택한 DUT 파일 이름 또는 선택 안 됨, 실행 설정에는 선택한 DUT가 표시된다. 실행 설정은 프로젝트 파일 종류로 프로필 목록을 만들며 프로젝트·컨텍스트 변경에서 갱신한다(`hbs_view_run/src/settings.rs:154,347,465,604`, 경로 앞의 `crates/` 생략). 파일을 지운 뒤 이전 선택 경로가 남더라도 읽지 못한 프로필은 분석 계층에서 사유를 내고, 실행 준비는 선택 경로와 저장 입력을 대조한다(`hbs_workspace/src/derived.rs:497`, `hbs_view_run/src/launch.rs:280`). 명령 폼은 선택 프로필과 절차를 캡처하고, 작성 후보는 문서 역할과 프로필 역할 및 해당 절차 파일을 읽는다(`hbs_workspace/src/form.rs:164`, `form/author.rs:242,706`). 완성은 선택 프로필의 역할·필요 그룹·절차를 후보로 삼는다(`hbs_plan/src/complete.rs:396,841`). 문제 패널은 분석 갱신·낡음 사건을 받고 계획은 컨텍스트 세대를 키에 포함한다(`hbs_workspace/src/analysis.rs:735,1010`, `hbs_view_problems/src/view.rs:355`). 목록 속 다른 프로필의 절차, 늦게 도착한 완성, 선언형 그룹 작성은 지적 X-01·06·07의 제약이 있다.

### 재현 명령과 판정

기준 디렉터리는 검토 worktree의 뿌리다. 아래 `hbs`는 `target/gen/build/debug/hbs.exe`, `T`는 `target/gen/project/tests/<파일>.hbt`, `D`는 `target/gen/project/duts/<프로필>.dut.toml`이다. 각 행마다 다음 여섯 명령을 실행했다. `OUT`은 사례별로 분리했고 `R`은 `run.jsonl`이 생긴 실제 실행 폴더다. 입력 적재 단계에서 기록이 없을 때도 내보내기를 요청하여 두 형식 모두 파일 오류 2임을 확인했다.

```text
hbs --lang L fmt T --check
hbs --lang L check T --dut D
hbs --lang L plan T --dut D
hbs --lang L run T --dut D --simulated --out OUT [--test TITLE | --tag TAG]
hbs --lang L export R --format junit
hbs --lang L export R --format csv
```

- `cell.hbt`는 프로젝트 팩의 새 장비 `lab.cell@1`, 사용자 차원 `lab.pressure`, 단위 `Pa/kPa`를 쓴다. 기본 인자 1 kPa를 가진 팩 그룹을 호출하고 1000 Pa를 읽었다. CAN ID `0x321`와 바이트 `01 02`가 가상 시각 30 ms, 압력 셀 사건 코드 7이 50 ms에 찍혔다. 역할 동사·팩 그룹·DUT 절차, `within`, 허용 오차 비교, `let` 값, `repeat`, `for each`, CAN 송신과 안전 위치 복귀를 거쳐 판정 8개가 통과했다. `common.hbt`는 콘솔 줄, 상시 `watch`, `wait until`, `$dut`와 정리를 검증했다.
- `fail.hbt`는 실제 모의 측정 0 Pa가 기대 구간 밖이라 실행 실패 1이다. `limit.hbt`는 3 kPa 한계에 4 kPa를 요청해 정적 검사 1, 실행 거부 2였다. `code.hbt`의 네 번째 명령 종류인 코드 명령은 계획에 단위와 출력까지 생겼고, 시뮬레이션 사전 점검에서 종료 2였다. 팩 프로세스 실행 성공으로 세지 않았다.
- 정상 실행은 영어·한국어 모두 종료 0이었다. 한계 초과는 두 언어 모두 같은 진단 코드와 인자·한계를 보였다. 고른 제목·태그의 통과, 해당 없음, 선택한 테스트 밖 결함의 영향을 별도 행에 보였다.
- 원본 `run.jsonl` 머리는 `record=1`, `protocol=1`, `target=simulated`, `clock=virtual`, `dut.name`·프로필 다이제스트·입력·팩·단위를 담았다. 측정 행에는 원천 `simulated`, 출처 `measured`, 단위와 시각 구간이 있었다. 새 폴더에 `run.jsonl`만 복사하면 두 export가 입력 해시 오류 2, 원래의 형제 `inputs/`도 복사하면 둘 다 0이었고 원래 결과와 행 단위 차이가 없었다. 다른 PC에서 실행한 시험은 아니다.
- 단계별 원문·계획·기록·내보내기는 `target/gen/evidence/<단계>/<사례>/`에 있다. 다음 표의 수는 실제 프로세스 종료 코드다. `foreign/redeclared`는 선택하지 않은 타입의 레지스트리 문제가 stderr에 있어도 해당 테스트가 실행 가능한 경우 0이다. `export=0`은 기록 변환 성공이며 그 테스트의 통과 여부는 run 열에 있다.

행 이름의 순서는 파일·보드·언어이며, 선택을 쓴 경우 마지막에 옵션과 값을 표시했다. 제목의 밑줄은 표에서 공백을 나타낸다. 테스트 파일의 62개 조합과 그룹·절차 파일을 독립 입력으로 지정한 5개 조합에서 여섯 명령씩 실행했다. libraries 행의 charge/shared/family/solo/delta-file은 각각 같은 이름의 그룹·절차 파일이다. 테스트 정의가 없어 독립 실행은 모두 3이고, 이 파일의 그룹은 위의 테스트를 통해 실제로 실행했다.

| 단계 | 파일·보드·언어·선택 | fmt | check | plan | run | JUnit | CSV |
|---|---|---:|---:|---:|---:|---:|---:|
| baseline | all_three-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | all_three-beta-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | all_three-gamma-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | cell-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | cell-beta-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | cell-gamma-en | 0 | 1 | 1 | 2 | 0 | 0 |
| baseline | code-alpha-en | 0 | 0 | 0 | 2 | 0 | 0 |
| baseline | common-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | common-beta-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | common-beta-ko | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | common-gamma-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | exclusive-alpha-en | 0 | 1 | 1 | 2 | 0 | 0 |
| baseline | exclusive-gamma-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | fail-alpha-en | 0 | 0 | 0 | 1 | 0 | 0 |
| baseline | limit-alpha-en | 0 | 1 | 1 | 2 | 0 | 0 |
| baseline | limit-alpha-ko | 0 | 1 | 1 | 2 | 0 | 0 |
| baseline | listed-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | listed-alpha-en-test-Family_selection | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | listed-beta-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | listed-gamma-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | listed-gamma-en-tag-family | 0 | 0 | 0 | 3 | 0 | 0 |
| baseline | missing-alpha-en | 0 | 1 | 1 | 2 | 0 | 0 |
| baseline | missing-gamma-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | mixed-alpha-en | 0 | 1 | 1 | 2 | 0 | 0 |
| baseline | mixed-alpha-en-test-Common_console | 0 | 1 | 1 | 2 | 0 | 0 |
| baseline | mixed-gamma-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | mixed-gamma-en-tag-common | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | optional_role-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | optional_role-gamma-en-tag-common | 0 | 1 | 1 | 2 | 0 | 0 |
| baseline | procedures_listed-alpha-en | 0 | 1 | 1 | 2 | 0 | 0 |
| baseline | procedures_listed-beta-en | 0 | 1 | 1 | 2 | 0 | 0 |
| baseline | signed-alpha-en | 0 | 1 | 1 | 2 | 0 | 0 |
| baseline | single_procedure-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| baseline | single_procedure-gamma-en | 0 | 1 | 1 | 2 | 0 | 0 |
| removed | all_three-alpha-en | 0 | 1 | 1 | 2 | 0 | 0 |
| removed | cell-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| removed | common-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| removed | common-beta-en | 0 | 2 | 2 | 2 | 2 | 2 |
| removed | common-gamma-en | 0 | 0 | 0 | 0 | 0 | 0 |
| removed | exclusive-gamma-en | 0 | 0 | 0 | 0 | 0 | 0 |
| removed | listed-gamma-en-test-Any_board | 0 | 1 | 1 | 2 | 0 | 0 |
| added | all_three-delta-en | 0 | 1 | 1 | 2 | 0 | 0 |
| added | cell-delta-en | 0 | 0 | 0 | 0 | 0 | 0 |
| added | common-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| added | common-delta-en | 0 | 0 | 0 | 0 | 0 | 0 |
| added | common-gamma-en | 0 | 0 | 0 | 0 | 0 | 0 |
| relisted | all_three-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| relisted | all_three-delta-en | 0 | 0 | 0 | 0 | 0 | 0 |
| relisted | all_three-gamma-en | 0 | 0 | 0 | 0 | 0 | 0 |
| edited | common-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| edited | common-beta-en | 0 | 0 | 0 | 0 | 0 | 0 |
| edited | common-delta-en | 0 | 0 | 0 | 0 | 0 | 0 |
| edited | common-gamma-en | 0 | 0 | 0 | 0 | 0 | 0 |
| override | cell-delta-en | 0 | 1 | 1 | 2 | 0 | 0 |
| override | common-delta-en | 0 | 0 | 0 | 0 | 0 | 0 |
| signed | cell-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| signed | signed-alpha-en | 0 | 1 | 1 | 2 | 0 | 0 |
| data | cell-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| foreign | cell-alpha-en | 0 | 0 | 0 | 0 | 0 | 0 |
| foreign | common-gamma-en | 0 | 0 | 0 | 0 | 0 | 0 |
| redeclared | cell-alpha-en | 0 | 2 | 2 | 2 | 2 | 2 |
| redeclared | common-gamma-en | 0 | 0 | 0 | 0 | 0 | 0 |
| libraries | charge-file-alpha-en | 0 | 0 | 0 | 3 | 0 | 0 |
| libraries | delta-file-delta-en | 0 | 0 | 0 | 3 | 0 | 0 |
| libraries | family-file-alpha-en | 0 | 0 | 0 | 3 | 0 | 0 |
| libraries | shared-file-alpha-en | 0 | 0 | 0 | 3 | 0 | 0 |
| libraries | solo-file-gamma-en | 0 | 0 | 0 | 3 | 0 | 0 |

## 지적

### GEN-X-01 [주요] [결함] 실제로 있는 DUT 절차가 두 번째 프로필부터 미해결이 된다

- 위치: `crates/hbs_cli/src/loader.rs:1074`, `crates/hbs_workspace/src/derived.rs:530`, `crates/hbs_plan/src/expand.rs:382`, `crates/hbs_plan/src/head.rs:490`.
- 실패 방식: `alpha`와 `beta`는 같은 `family.hbt`를 사용한다. `duts alpha beta`의 `call dut.settle`은 어느 보드를 선택해도 상대 보드에 대해 `unresolved`다. 선택한 프로필만 절차 파일을 적재하고, 나머지에는 `procedures: None`을 넘기는데 계획기는 이를 정의 누락으로 해석한다. 건너뛸 테스트도 이 검사를 받는다. `mixed.hbt`의 gamma 전용 `signal` 때문에 alpha의 유효한 `--test "Common console"`도 실행되지 않는다. 두 프로필에 절차가 실제로 있으면 검사에 통과하고, gamma 전용 테스트는 alpha에서 해당 없음이어야 한다.
- 근거: 설계 6.7·6.8, DUT-3. CLI 계약 20.4 A8·20.13은 목록의 절차 파일을 읽지 않는 한계를 명시한다. 목록의 파일을 읽지 않은 상태에서 계획기가 내는 부재 진단과 충돌한다.
- 확인: 명령을 돌림. `procedures_listed` alpha/beta 모두 check·plan 1, run 2. 대조군 `single_procedure` alpha와 `common` alpha/beta는 0. `mixed` gamma 0, alpha의 공통 제목 선택은 2. alpha 계획에는 전용 테스트의 `skip not_applicable`와 `unresolved profile gamma`가 함께 있다.

### GEN-X-02 [주요] [범용성] 전용 장비 역할 하나가 같은 파일의 공통 테스트를 막는다

- 위치: `crates/hbs_plan/src/roles.rs:62,112`, `crates/hbs_plan/src/head.rs:298`, `crates/hbs_cli/src/run.rs:376`.
- 실패 방식: `optional_role.hbt`의 공통 테스트는 전원만 사용한다. 압력 셀은 `duts alpha`인 별도 테스트에서만 사용한다. 셀이 없는 gamma에서 공통 태그만 골라도 파일 머리의 `uses lab.cell vessel`이 `role-undeclared`가 된다. 보드 전용 장비를 갖는 테스트와 공통 테스트를 한 파일에서 운용하려면 적용 대상 밖 역할이 공통 실행을 막지 않아야 한다. X-01과 달리 이 예에는 DUT 절차 호출이 없다.
- 근거: DUT-2·3, 설계 6.4의 파일 범위 `uses`와 6.7의 테스트별 적용 범위, 소유자 정의 4.
- 확인: 명령을 돌림. alpha run 0. gamma `--tag common`은 전용 테스트의 건너뜀을 표시한 상태에서 check·plan 1, run 2. 같은 역할 구성의 gamma로 `common.hbt`는 0.

### GEN-X-03 [주요] [범용성] 삭제된 보드를 참조한 다른 테스트가 선택된 공통 테스트까지 중단시킨다

- 위치: `crates/hbs_cli/src/loader.rs:822,1063`, `crates/hbs_cli/src/run.rs:376`, `crates/hbs_plan/src/preflight.rs:233`.
- 실패 방식: `listed.hbt`에서 `Family selection`만 beta를 명시한다. beta 삭제 후에도 유효한 gamma와 `--test "Any board"`를 골랐지만, 다른 테스트의 `duts`에서 오류가 나서 아무 테스트도 실행하지 않는다. 삭제된 참조 자체는 파일과 위치를 맞게 진단한다. 선택한 공통 테스트까지 멈추므로 보드 하나를 퇴역시킨 뒤 같은 파일의 독립 회귀를 유지하기 어렵다.
- 근거: 소유자 정의 2·3, DUT-3. CLI 계약 20.4 A8/A10의 파일 전체 검사와 실행 선택의 적용 순서에서 생기는 제약이다.
- 확인: 명령을 돌림. `removed/listed-gamma-en-test-Any_board`는 check·plan 1, run 2. 같은 삭제 상태에서 `common` alpha/gamma와 `exclusive` gamma는 0. 목록을 고친 `relisted/all_three`는 세 보드 모두 0.

### GEN-X-04 [경미] [범용성] 자식 프로필에서 절차 하나를 바꾸면 나머지 부모 절차도 이름공간에서 사라진다

- 위치: `crates/hbs_bench/src/profile.rs:29`, `crates/hbs_bench/src/layer.rs:202`, `crates/hbs_plan/src/expand.rs:316`.
- 실패 방식: delta에서 `dut.settle`의 대기만 바꾸려고 자식 절차 파일에 그 그룹만 적었다. 부모가 제공하던 `dut.purge`도 해석되지 않았다. 실습의 정상 추가본에는 `purge`를 다시 선언했다. 프로젝트 그룹을 `import`하거나 팩 그룹을 재사용할 수 있지만 같은 `dut.*` 인터페이스에서 여러 절차 중 하나만 덮어쓸 수는 없다.
- 근거: `docs/interfaces/hbs_bench.md` 17절. `procedures`는 가장 가까운 층의 단일 경로다. 소유자 정의 4의 계열 공통·변형 요구.
- 확인: 명령을 돌림. `added/cell-delta` 0, `override/cell-delta` check·plan 1, run 2. 같은 변경의 `override/common-delta`는 0.

### GEN-X-05 [경미] [부족] 벤치 파일에 남은 퇴역 보드 이름은 프로필 삭제 진단을 받지 않는다

- 위치: `crates/hbs_bench/src/bench.rs:81,96,254`, `crates/hbs_workspace/src/derived.rs:571`.
- 실패 방식: `benches/example.bench.toml`에 `[dut.beta.wiring]`을 남긴 채 beta를 지웠다. 벤치 복호기는 해당 표의 이름과 모양을 읽고, 배선 조회는 선택한 DUT 이름과 일치하는 표만 사용한다. 벤치 문서의 이 검사에는 프로젝트 프로필 목록이 전달되지 않아 삭제된 이름 자체를 알릴 수 없다. 다른 보드의 배선 격리는 적절하지만, 운영자는 퇴역한 배선 항목을 진단으로 찾을 수 없다.
- 근거: 소유자 정의 2, DUT-2, `hbs_bench.md` 19·20절. 프로젝트 전체의 역참조 검사에 대한 별도 계약은 문서 없음(제안).
- 확인: 코드를 읽음. 삭제 단계에서 같은 벤치 파일을 보존했다. 시뮬레이션은 이 벤치 파일을 읽지 않는다. 화면·벤치 연결에서 본 결과로 판정하지 않았다.

### GEN-X-06 [주요] [결함] 늦게 도착한 자동 완성에 이전 DUT의 절차가 남을 수 있다

- 위치: `crates/hbs_workspace/src/completion.rs:87,124,171`, `crates/hbs_workspace/src/analysis.rs:1303`, `crates/hbs_view_source/src/view.rs:1074,1211`.
- 실패 방식: gamma로 `call dut.` 완성을 요청하고, 문서·커서·레지스트리는 같은 채 alpha로 컨텍스트가 바뀐 뒤 이전 답이 도착하는 순서다. 답은 요청 당시 gamma 절차로 만들어진다. 소비자는 요청 번호·문서 판·레지스트리·위젯 세대·포커스를 검사하지만 DUT 컨텍스트 세대는 비교하지 않는다. 편집기에 다시 포커스가 있고 새 요청이 없다면 gamma의 `signal`이 alpha에서 후보가 될 수 있다. 이미 보인 후보의 확정 시점에도 현재 DUT 대조가 없다. 현재 보드의 후보만 적용되어야 한다.
- 근거: DUT-6, CMD-4, 소유자 정의 5. 기준 문서가 바뀌지 않아도 프로필 변경은 의미 분석을 낡게 만든다.
- 확인: 코드를 읽음. `AnalysisKey.context`와 완성 응답의 필드·발행·수락 조건을 대조했다. 실제 포커스·사건 순서는 소유자 확인 필요.

### GEN-X-07 [경미] [범용성] 시뮬레이션에서 쓸 수 있는 선언형 팩 그룹을 구조 편집으로 고를 수 없다

- 위치: `crates/hbs_workspace/src/form/author.rs:682,694,753`, `crates/hbs_view_command/src/author.rs:165,255`.
- 실패 방식: `run` 선언을 제거한 데이터 전용 lab 팩의 `lab.charge`는 원문으로 쓰면 여러 프로필에서 쓸 수 있는 그룹이다. 작성 UI는 선택된 팩의 모든 그룹·코드 명령에 같은 상태 검사를 적용하고 `not_enabled`이면 그룹 행도 비활성화한다. 그래서 팩 프로세스를 시작할 필요가 없는 그룹도 원문 입력 경로와 구조 편집 경로의 가용성이 다르다.
- 근거: 사용자 설명서 구조 편집의 비활성 사유 표, 설계 4장의 선언 읽기, PCK-3·CMD-4, 소유자 정의 4·5.
- 확인: 명령을 돌림 및 코드를 읽음. 데이터 전용 변형 `data/cell-alpha`는 모두 0이고 기록에 `lab not_enabled`, `std product`가 남았다. GUI 비활성은 코드 판정이다.

### GEN-X-08 [주요] [부족] JUnit·CSV에서 같은 테스트를 실행한 보드를 구별할 수 없다

- 위치: `crates/hbs_record/src/export.rs:289,308,351`, `crates/hbs_view_results/src/view.rs:426`, `crates/hbs_view_results/src/record.rs:572`.
- 실패 방식: alpha/beta/gamma의 공통 테스트를 각각 CI 결과로 내보냈다. 원본 머리에는 서로 다른 `dut.name`과 입력 해시가 있다. JUnit 속성과 CSV 열에는 DUT가 없고 실행 번호·테스트 경로·이름·판정까지 같으면 출력이 완전히 같다. 이력 목록도 시각·대상·원천·폴더·종료 코드·크기로 표시한다. 결과 보기의 비교는 기록 원문과 열려 있는 문서를 대상으로 한다. 두 보드 결과를 비교하려면 원본 머리나 외부 CI 축이 필요하다.
- 근거: 소유자 정의 3, EXE-4, 설명서 「실행 기록 내보내기」. 프로필을 export v1에 싣는 요구는 문서 없음(제안).
- 확인: 명령을 돌림 및 코드를 읽음. `baseline/common-{alpha,beta,gamma}-en`의 보드별 JUnit 출력은 셋이 동일, CSV도 셋이 동일했다. 실습 도구가 같은 방식으로 저장한 SHA-256 앞 12자리는 각각 `84f8ac082eb7`, `66ee56af79d3`이다.

### GEN-X-09 [주요] [결함] headless 시뮬레이션은 host_only 코드 명령도 일괄 거부한다

- 위치: `crates/hbs_plan/src/preflight.rs:218`, `crates/hbs_cli/src/run.rs:397,413`.
- 실패 방식: `lab.sample@1`은 `host_only`, 관측 효과, 압력 셀 역할, 단위 있는 출력을 선언했다. check·plan은 이를 정상적으로 묶었다. 사전 점검은 시뮬레이션 대상의 모든 코드 명령을 `CannotSimulate`로 분기한다. 따라서 팩의 신뢰·인터프리터 준비가 되더라도 이 분기에서는 선언에 맞춘 모의 실행을 할 수 없다. 선언형 그룹으로 표현하기 어려운 프로필별 계산·측정 로직의 장비 없는 검증이 막힌다.
- 근거: 설계 5장, SIM-5, CMD-6, `demo-pack.md` 13절.
- 확인: 명령을 돌림 및 코드를 읽음. `code-alpha-en`에서 `check call lab.sample@1 ... -> pressure` 계획, stderr `[Preflight] cannot-simulate: lab.sample@1`, run 2. 허용 상태를 바꿔서 돌린 실험은 없으며 무조건 분기라는 근거는 코드다.

### GEN-X-10 [주요] [범용성] 음수를 포함하는 물리량에 프로필 한계를 그대로 적용할 수 없다

- 위치: `crates/hbs_plan/src/action.rs:490`, `crates/hbs_engine/src/guard.rs:1095`.
- 실패 방식: 게이지압의 허용 범위를 −2 kPa부터 3 kPa까지 적고 −1 kPa를 요청했다. 비교 가능한 단위이고 범위 안인데도 한계 인자의 부호만으로 `limit-negative`다. 새 타입이 단위를 선언해도 영하 온도나 상대압처럼 음수가 물리적으로 유효한 설정을 같은 한계 메커니즘으로 검증할 수 없다.
- 근거: DUT-4·TYP-3, `hbs_engine.md` 6.1의 음수 거부 규칙. 현행 가드 규칙이 새 물리량에 주는 제약이다.
- 확인: 명령을 돌림. `signed/signed-alpha` check·plan 1, run 2. 같은 프로필에서 양수만 쓰는 `signed/cell-alpha`는 모두 0.

### GEN-X-11 [주요] [범용성] 같은 팩의 다른 장비 타입이 이미 선언한 새 단위를 재사용할 수 없다

- 위치: `crates/hbs_catalog/src/forms.rs:167`, `crates/hbs_catalog/src/build.rs:91`, `crates/hbs_schema/src/unit.rs:225`.
- 실패 방식: lab 팩에 두 번째 타입 `lab.gauge`를 추가하고 `lab.cell`과 같은 Pa 읽기를 선언했다. 참조만 하면 `unit-foreign`으로 새 타입이 거부된다. 똑같은 Pa 선언을 복사하면 심볼 충돌로 기준 단위 자체가 빠지고, 변경 전 통과하던 alpha의 3 kPa 한계도 읽지 못한다. 압력 셀·압력 센서가 같은 SI 단위를 쓰는 조합을 그대로 표현할 수 없다.
- 근거: PCK-1, `hbs_catalog.md` 16.7의 파일별 단위 가시성과 `hbs_schema.md` 4.6의 심볼 유일성.
- 확인: 명령을 돌림. `foreign`에서 새 파일 8행의 `unit-foreign`과 기존 alpha 셀 0을 함께 확인했다. `redeclared`에서는 gamma의 표준 역할 테스트는 0이고 stderr에 심볼 충돌이 보인다. alpha 셀의 check·plan·run은 모두 2, 기록 없음이었다.

## 잘 되어 있는 것

- DUT와 장비 타입은 독립적으로 확장된다. `alpha/beta/gamma/delta` 같은 보드 열거 상수 없이 새 프로필을 선택했고, `source/logport/vessel/network`라는 임의의 역할 이름으로 장비를 묶었다. 이름에서 장비를 알아낼 필요가 없었다. 제품 팩에는 기본 다섯 타입과 raw 끝점이 있고, `std`의 비한정 이름 예외는 매니페스트에 국한된다(`crates/hbs_bench/src/manifest.rs:234`). `feeds`는 전압·전류 전용이며 다른 물리량의 한계는 명시적 `role.*.limits`로 묶을 수 있다.
- `lab.cell`은 setpoint·energize·de_energize 효과와 `vent` 안전 위치, 읽기·사건·쌍둥이를 선언으로 제공했다. 같은 방식으로 DMM·부하·챔버 등 사용자가 정의하는 타입의 동사·인자·읽기·그룹을 등록할 수 있다. 새 장비를 손에 넣지 않아도 DUT 모델과 조합한 논리 회귀는 가능했다. 새 전송·고속 파형·임의 버스 트랜잭션까지 자동 지원된다는 근거는 없다.
- 장비 연결은 SCPI 직렬/TCP, ASCII·hex 프레임, Modbus RTU, HID, SLCAN 기술 파일 및 명시적 외부 어댑터 프로토콜 경로가 있다. GDB RSP·TRACE32 같은 업체·프로토콜 지식은 전용 드라이버에 있고 드라이버와 쌍둥이가 분리된다. 장비 없는 적합성은 독립 메모리 상대와 능력별 증거가 대상이다. I2C·SPI 어댑터의 바이트 스키마를 템플릿으로 표현할 수 없는 경우 해당 팩의 드라이버 코드가 필요하다. 실제 공급사 장비 지원은 여기서 검증하지 않았다.
- 그룹 기본값·타입 인자·직접 import, DUT 변수를 통한 레일 전환, 프로필별 절차 재정의, 허용 오차, 구간 판정, 레벨과 사건이 서로 다른 보드에 적용됐다. 전원 시퀀스·부트 로그·CAN 송수신은 실습했고, 이미지·영역 검사를 포함한 플래시는 `fixtures/s2/example/tests/s2_flash.hbt`와 계약으로 확인했다. 바이트 리터럴, 정수 16진 주소, 열거, 선언된 읽기의 `mask`로 비트 필드 검사가 가능하다. 단위는 양의 정확한 십진 배율로 등록한다. 오프셋 변환은 이 선언으로 표현할 수 없으며 온도 단위 기호가 다르면 별도 오류다(`hbs_schema/src/unit.rs:604`).
- 실행 기록은 판·프로필·출처·원천·가상 시각을 보존한다. 보드 삭제 후에도 입력 저장소를 함께 보관하면 독립 재열람과 CI 변환이 가능했다. CLI와 UI의 언어는 en/ko로 정해져 있으며 기록 필드와 명령 철자는 공통이다. 실행 파일 옆 제품 팩·시뮬레이터, Windows 사용자 폴더·PC별 허용은 명시적 배치다. 프로젝트의 상대 경로와 내용 해시는 옮길 수 있지만 PC별 장비 신원과 허용은 별개다.
- **일반 벤치 도구와의 비교.** 한 벤치는 공통 배선과 `[dut.<이름>.wiring]`을 저장할 수 있고 한 실행은 한 DUT다. 병렬 DUT·원격 벤치, 조건문·산술·자료 표·`for each` 튜플은 설계 13장, DUT-10, HBT-14의 명시적 제외다. 단일 값 목록·그룹 인자·프로필 변수로 간단한 매개변수 실험은 가능하다. 현재 한도는 프로필 상속 사슬 8, `for each` 1,024개, 반복 1,000,000회, 중첩 8, 계획 노드 65,536개다(`hbs_files/src/chain.rs:15`, `hbs_plan/src/limits.rs:11`). 짧은 회귀에는 충분했지만 다축 한계표나 대규모 파형 수집 용량은 실측하지 않았다. 실행 도중 운영자 응답을 받아 판정하는 테스트 줄, 보드별 결과를 검색·비교하는 통합 저장소, 자동 장비 풀 할당은 문서 없음(제안)이다. 기존 사전 승인 대화상자와 실행 폴더 이력은 각각 다른 용도다.

## 확인하지 못한 것

- GUI의 실제 표시·포커스·전환 순서, 선택 중인 보드 파일이 외부에서 지워졌을 때의 즉시 화면 반응은 소유자 확인 필요. 실행 설정과 벤치의 남은 참조는 계약·코드로 검토했다.
- 실장비·포트·외부 네트워크, 실장비 명령의 검증 수준, 새 장비의 실제 드라이버, 허용된 인터프리터에서의 `sample.py` 실행, 다른 PC에서의 신원·허용 이식은 검증하지 않았다. 지시에 따라 PC 저장소에 쓰는 팩 허용·허가 발급·적합성 결과 저장을 실행하지 않았다. 코드 명령 출력이나 실장비 안전 상태를 실습 성공으로 계산하지 않았다.

## 부록: 테스트용 프로젝트 (GEN-V, GEN-X)

`target/gen/project/`의 초기 입력 전체와 `target/gen/variants/`의 단계별 추가·교체 파일 전체를 아래에 실었다. 파일은 UTF-8, LF, 마지막 개행 포함이다. 제품 `packs/std`는 위 커밋 버전을 사용한다. 증거 폴더와 바이너리는 회귀 fixture의 입력에서 제외한다.

단계 재현은 초기본에서 시작한다. `removed`에서는 beta 프로필 하나를 삭제하고, `added`는 그 상태에 아래 두 파일을 추가한다. `relisted`는 추가 상태의 명시 목록을 교체한다. `edited`는 공유 그룹을 교체하며 beta 재확인에만 초기 beta 파일을 돌려놓는다. `override`는 delta 절차 파일을 교체한다. `signed`, `data`, `foreign`은 각각 별개로 초기본에 덮어쓴다. `redeclared`는 `foreign`에 이어 gauge 파일만 다시 교체한다.

### project/.hbstudio/packs/lab/commands/charge.hbt

```text
group charge
  param chamber lab.cell
  param amount lab.pressure in 0 Pa .. 10 kPa = 1 kPa
  chamber.adjust amount=$amount
  chamber.apply
```

### project/.hbstudio/packs/lab/pack.toml

```toml
id = "lab"
version = "0.1.0"
host_api = "^1"
license = "MIT"
files = ["pack.toml", "types/cell.type.toml", "commands/charge.hbt", "sample.py"]

[[type]]
file = "types/cell.type.toml"

[[command]]
id = "lab.charge@1"
file = "commands/charge.hbt"

[[command]]
id = "lab.sample@1"
run = { interpreter = "python", args = ["sample.py"] }
roles = { cell = "lab.cell" }
outputs = { pressure = { unit = "Pa", origin = "measured", class = "level" } }
effects = ["observe"]
sim = "host_only"
```

### project/.hbstudio/packs/lab/sample.py

```python
"""Read a simulated or bench value through the declared host role."""
import json
import sys

def read():
    line = sys.stdin.buffer.readline(262145)
    if not line:
        raise EOFError
    if len(line) > 262144 or not line.endswith(b"\n"):
        raise ValueError("invalid frame")
    return json.loads(line)

def send(**fields):
    print(json.dumps({"jsonrpc": "2.0", **fields}), flush=True)

def serve():
    while True:
        message = read()
        key, method = message["id"], message["method"]
        if method == "initialize":
            params = message["params"]
            if params["protocol"] != 1:
                raise ValueError("unsupported protocol")
            send(id=key, result={"protocol": 1, "adapter": {"name": "lab", "version": "0.1.0"},
                                 "manifest_sha256": params["manifest_sha256"]})
        elif method == "command.run" and message["params"]["command"] == "lab.sample@1":
            send(id="read-1", method="host.invoke",
                 params={"parent": key, "role": "cell", "member": "pressure", "args": {}})
            reply = read()
            if reply.get("id") != "read-1" or reply.get("result", {}).get("outcome") != "done":
                raise ValueError("no pressure reading")
            send(id=key, result={"outcome": "done", "outputs": {
                "pressure": reply["result"]["values"]["pressure"]}})
        elif method == "shutdown":
            send(id=key, result={})
            return
        else:
            send(id=key, error={"code": 5, "message": "unsupported",
                                "data": {"kind": "unsupported", "detail": method}})

if __name__ == "__main__":
    try:
        serve()
    except EOFError:
        pass
```

### project/.hbstudio/packs/lab/types/cell.type.toml

```toml
type = "lab.cell@1"
title = "Pressure test cell"
per_channel = false
safe = { verb = "vent", confirm = "state == idle" }
limit_kinds = ["pressure"]

[unit.Pa]
dimension = "lab.pressure"
factor = "1"

[unit.kPa]
dimension = "lab.pressure"
factor = "1000"

[verb.adjust]
effect = "setpoint"
[verb.adjust.param.amount]
type = "lab.pressure"
limit = "pressure"

[verb.apply]
effect = "energize"
pair = "active"
confirmed_by = "state"

[verb.vent]
effect = "de_energize"
pair = "active"
confirmed_by = "state"

[reading.state]
class = "level"
values = ["idle", "active"]
origin = "setpoint_readback"
poll_period = "10 ms"

[reading.pressure]
class = "level"
unit = "Pa"
origin = "measured"
poll_period = "10 ms"

[reading.threshold]
class = "event"
origin = "measured"
[reading.threshold.field.code]
type = "int"

[twin]
state = { target = "0 Pa", state = "idle" }
[twin.verb.adjust]
set = { target = "{amount}" }
[twin.verb.apply]
set = { state = "active" }
[twin.verb.vent]
set = { state = "idle" }
[twin.reading.pressure]
when = ["state == active"]
value = "target"
otherwise = "0 Pa"
[twin.reading.state]
value = "state"
[twin.rating.pressure]
max = "10 kPa"
```

### project/benches/example.bench.toml

```toml
schema = 1
name = "example"

[device.port]
driver = "example.line"
address = "tcp:192.0.2.23:12345"

[dut.beta.wiring]
logport = "port"
```

### project/commands/shared.hbt

```text
group configure
  param psu supply
  psu.set voltage=$dut.rail.feed.nominal limit=0.5A
  wait 7 ms
```

### project/duts/alpha.dut.toml

```toml
schema = 1
name = "alpha"
sim = "cell.sim.toml"
procedures = "family.hbt"
safe_order = ["vessel", "source"]

[rail.feed]
nominal = "5 V"
min = "3 V"
max = "8 V"
max_current = "1 A"

[role.source]
type = "supply"
feeds = "feed"

[role.logport]
type = "console"

[limit.ceiling]
max = "3 kPa"

[role.vessel]
type = "lab.cell"
[role.vessel.limits]
pressure = "ceiling"

[role.network]
type = "can"
```

### project/duts/beta.dut.toml

```toml
schema = 1
name = "beta"
extends = "alpha"

[rail.feed]
nominal = "6 V"
min = "4 V"
max = "8 V"
max_current = "1 A"
```

### project/duts/cell.sim.toml

```toml
schema = 1

[[rule]]
when = ["source.output == on"]
after = "40 ms"
emit = { role = "logport", line = "READY" }

[[rule]]
when = ["vessel.state == active"]
after = "30 ms"
emit = { role = "network", frame = { id = "0x321", data = 'hex"01 02"', dlc = "2" } }

[[rule]]
when = ["vessel.state == active"]
after = "50 ms"
emit = { role = "vessel", threshold = { code = "7" } }
```

### project/duts/family.hbt

```text
group settle
  wait 12 ms

group purge
  param chamber lab.cell
  chamber.vent
```

### project/duts/gamma.dut.toml

```toml
schema = 1
name = "gamma"
sim = "solo.sim.toml"
procedures = "solo.hbt"
safe_order = ["source"]

[rail.feed]
nominal = "5 V"
min = "3 V"
max = "8 V"
max_current = "1 A"

[role.source]
type = "supply"
feeds = "feed"

[role.logport]
type = "console"
```

### project/duts/solo.hbt

```text
group settle
  wait 24 ms

group signal
  param port console
  port.send_line text="OK"
```

### project/duts/solo.sim.toml

```toml
schema = 1

[[rule]]
when = ["source.output == on"]
after = "40 ms"
emit = { role = "logport", line = "READY" }
```

### project/hbstudio.toml

```toml
schema = 1

[pack]
lab = "=0.1.0"

[type]
supply = 1
console = 1
can = 1
"lab.cell" = 1
```

### project/tests/all_three.hbt

```text
uses supply source

test Listed boards
  duts alpha beta gamma
  expect source.output == off
```

### project/tests/cell.hbt

```text
uses lab.cell vessel
uses can network

test Cell commands
  tags cell
  call lab.charge chamber=vessel
    within 300 ms
      expect network.frame id=0x321
      expect vessel.threshold.code == 7
  let first = vessel.pressure
  expect vessel.pressure == 1000 Pa +- 1 Pa
  expect vessel.pressure == $first +- 1 Pa
  for each level in 1200 Pa, 2 kPa
    vessel.adjust amount=$level
    expect vessel.pressure == $level +- 1 Pa
  repeat 2
    expect vessel.state == active
  network.send id=0x210 data=hex"01 02"
  teardown
    call dut.purge chamber=vessel
```

### project/tests/code.hbt

```text
uses lab.cell vessel

test Pack output
  expect call lab.sample cell=vessel in 0 Pa .. 100 Pa
```

### project/tests/common.hbt

```text
import '../commands/shared.hbt'
uses supply source
uses console logport

test Common boot
  tags common
  watch never logport.line contains "FAULT"
  call configure psu=source
  call dut.settle
  source.on
    within 500 ms
      expect logport.line contains "READY"
  wait until source.output == on timeout 200 ms
  let observed = source.voltage
  expect source.voltage == $observed +- 10 mV
  expect source.voltage == $dut.rail.feed.nominal +- 10 mV
  teardown
    source.off
```

### project/tests/exclusive.hbt

```text
uses console logport

test Solo signal
  tags solo
  duts gamma
  call dut.signal port=logport
  expect logport.state == open
```

### project/tests/fail.hbt

```text
uses lab.cell vessel

test Outside sample band
  expect vessel.pressure in 1 kPa .. 2 kPa
```

### project/tests/limit.hbt

```text
uses lab.cell vessel

test Above board limit
  vessel.adjust amount=4kPa
```

### project/tests/listed.hbt

```text
uses supply source

test Family selection
  tags family
  duts alpha beta
  expect source.output == off

test Any board
  tags all
  expect source.output == off
```

### project/tests/missing.hbt

```text
uses console logport

test Require solo procedure
  call dut.signal port=logport
  expect logport.state == open
```

### project/tests/mixed.hbt

```text
uses console logport

test Common console
  tags common
  expect logport.state == open

test Solo signal
  tags solo
  duts gamma
  call dut.signal port=logport
  expect logport.state == open
```

### project/tests/optional_role.hbt

```text
uses supply source
uses lab.cell vessel

test Common rail
  tags common
  expect source.output == off

test Family sensor
  duts alpha
  expect vessel.pressure == 0 Pa +- 1 Pa
```

### project/tests/procedures_listed.hbt

```text
uses supply source

test Listed shared procedure
  duts alpha beta
  call dut.settle
  expect source.output == off
```

### project/tests/signed.hbt

```text
uses lab.cell vessel

test Vacuum setpoint
  vessel.adjust amount=-1kPa
```

### project/tests/single_procedure.hbt

```text
uses supply source

test Alpha procedure
  duts alpha
  call dut.settle
  expect source.output == off
```

### variants/added/duts/delta.dut.toml

```toml
schema = 1
name = "delta"
extends = "alpha"
procedures = "delta.hbt"

[rail.feed]
nominal = "7 V"
min = "4 V"
max = "8 V"
max_current = "1 A"
```

### variants/added/duts/delta.hbt

```text
group settle
  wait 36 ms

group purge
  param chamber lab.cell
  chamber.vent
```

### variants/data/.hbstudio/packs/lab/pack.toml

```toml
id = "lab"
version = "0.1.0"
host_api = "^1"
license = "MIT"
files = ["pack.toml", "types/cell.type.toml", "commands/charge.hbt"]

[[type]]
file = "types/cell.type.toml"

[[command]]
id = "lab.charge@1"
file = "commands/charge.hbt"
```

### variants/edited/commands/shared.hbt

```text
group configure
  param psu supply
  psu.set voltage=$dut.rail.feed.nominal limit=0.5A
  wait 17 ms
```

### variants/foreign/.hbstudio/packs/lab/pack.toml

```toml
id = "lab"
version = "0.1.0"
host_api = "^1"
license = "MIT"
files = ["pack.toml", "types/cell.type.toml", "types/gauge.type.toml", "commands/charge.hbt", "sample.py"]

[[type]]
file = "types/cell.type.toml"

[[type]]
file = "types/gauge.type.toml"

[[command]]
id = "lab.charge@1"
file = "commands/charge.hbt"

[[command]]
id = "lab.sample@1"
run = { interpreter = "python", args = ["sample.py"] }
roles = { cell = "lab.cell" }
outputs = { pressure = { unit = "Pa", origin = "measured", class = "level" } }
effects = ["observe"]
sim = "host_only"
```

### variants/foreign/.hbstudio/packs/lab/types/gauge.type.toml

```toml
type = "lab.gauge@1"
per_channel = false
safe = "none"
twin = "none"

[reading.pressure]
class = "level"
unit = "Pa"
origin = "measured"
poll_period = "10 ms"
```

### variants/override/duts/delta.hbt

```text
group settle
  wait 36 ms
```

### variants/redeclared/.hbstudio/packs/lab/types/gauge.type.toml

```toml
type = "lab.gauge@1"
per_channel = false
safe = "none"
twin = "none"

[reading.pressure]
class = "level"
unit = "Pa"
origin = "measured"
poll_period = "10 ms"

[unit.Pa]
dimension = "lab.pressure"
factor = "1"
```

### variants/relisted/tests/all_three.hbt

```text
uses supply source

test Listed boards
  duts alpha delta gamma
  expect source.output == off
```

### variants/signed/duts/alpha.dut.toml

```toml
schema = 1
name = "alpha"
sim = "cell.sim.toml"
procedures = "family.hbt"
safe_order = ["vessel", "source"]

[rail.feed]
nominal = "5 V"
min = "3 V"
max = "8 V"
max_current = "1 A"

[role.source]
type = "supply"
feeds = "feed"

[role.logport]
type = "console"

[limit.ceiling]
min = "-2 kPa"
max = "3 kPa"

[role.vessel]
type = "lab.cell"
[role.vessel.limits]
pressure = "ceiling"

[role.network]
type = "can"
```

### run-case.ps1

검토용 PowerShell 실행기다. 동일 사례를 다시 돌릴 때에는 새 단계 이름을 사용하여 원래 기록을 보존한다. 인자는 단계, 파일 이름, 보드, 언어, 선택 종류, 선택 값 순서다. HbtPath는 그룹 파일을 독립 입력으로 지정할 때만 준다.

```powershell
param([string]$Phase,[string]$Case,[string]$Board,[string]$Language="en",[string]$Pick="",[string]$Value="",[string]$HbtPath="")
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)
$utf = New-Object Text.UTF8Encoding($false)
$exe = '.\target\gen\build\debug\hbs.exe'
$caseId = "$Case-$Board-$Language"
if ($Pick) { $caseId += "-$Pick-$($Value.Replace(' ','_'))" }
$root = "target/gen/evidence/$Phase/$caseId"
[IO.Directory]::CreateDirectory([IO.Path]::GetFullPath($root)) | Out-Null
$file = "target/gen/project/tests/$Case.hbt"
if ($HbtPath) { $file = $HbtPath }
$dut = "target/gen/project/duts/$Board.dut.toml"
function Invoke-Recorded([string]$name, [string[]]$words) {
    $errPath = "$root/$name.err"
    $lines = @(& $exe --lang $Language @words 2> $errPath)
    $code = $LASTEXITCODE
    [IO.File]::WriteAllLines([IO.Path]::GetFullPath("$root/$name.out"),[string[]]$lines,$utf)
    return $code
}
$fmt = Invoke-Recorded 'fmt' @('fmt',$file,'--check')
$check = Invoke-Recorded 'check' @('check',$file,'--dut',$dut)
$plan = Invoke-Recorded 'plan' @('plan',$file,'--dut',$dut)
$runArgs = @('run',$file,'--dut',$dut,'--simulated','--out',"$root/runs")
if ($Pick) { $runArgs += @("--$Pick",$Value) }
$run = Invoke-Recorded 'run' $runArgs
$record = Get-ChildItem -Path "$root/runs/*/run.jsonl" -File -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Directory -First 1
if ($record) { $folder = $record.FullName } else { $folder = "$root/runs/no-record" }
$junit = Invoke-Recorded 'junit' @('export',$folder,'--format','junit')
$csv = Invoke-Recorded 'csv' @('export',$folder,'--format','csv')
"$Phase|$caseId|$fmt|$check|$plan|$run|$junit|$csv" | Tee-Object -FilePath "$root/codes.txt"
```

REVIEW GEN-X 39564011 findings=11
