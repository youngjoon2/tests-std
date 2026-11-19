# S1-T2 도구: 자체 시험이 저장소의 목록에 기대지 않게
- package: S1-T2 | 단계: 1 | 물결: 계약과 병행 | 차선: N

## 문제

S1-T1의 수정 회차 검토가 남긴 경미 결함 셋이다. 첫째는 1단계 계약 꾸러미(S1-C)가 병합되는 순간 드러난다.

1. `tools\test-gate.ps1`의 사례 `scans-wire-keys`(1263행 근처)는 요약 줄을 `'1 wire field names and 3 wire key names'`라는 글로 견준다. fixture 틀은 저장소의 `tools\policy\wire-fields.txt`와 `wire-keys.txt`를 복사해 쓴다. S1-C가 `wire-fields.txt`에 이름 16개를 넣으면 요약 줄이 "17 wire field names"가 되어 이 사례가 실패한다. 주도 세션이 `wire-keys.txt`에 이름을 채울 때도 같다.
2. `tools\gate.ps1`(1210행 근처)은 기본 기능 빌드를 시작하기 전에 "(no --all-features, so without fixtures)"라고 찍는다. fixture가 켜지는 경우(사례 `full-fixtures-on`)에는 같은 빌드 뒤에 "built with the features [extras, fixtures]"가 찍힌다. 앞 줄이 아직 확인하지 않은 것을 사실로 말한다.
3. `tools\README.md`(129행 근처)는 "Each route is printed as the manifests write it"라고 적는다. 이름을 바꾼 의존은 매니페스트의 키가 아니라 패키지 이름으로(`hbs_text/extras`) 찍힌다.

## 목표

- 자체 시험의 통과 여부가 저장소의 정책 목록에 든 이름의 수와 내용에 달려 있지 않다.
- gate가 확인하기 전의 것을 확인한 것처럼 찍지 않는다.
- 문서가 실제 출력과 같다.

## 필독

- `tools\README.md`의 "Scans", "Gate stages", "Self-tests".
- `D:\hbstudio-wt\coord\packages\S1-T1\review.md`(F4, F5, F6).
- `AGENTS.md` 6절.

## 계약과 접점

- gate의 단계 이름과 순서, 마지막 줄의 형식, 종료 코드, 정책 파일의 형식을 바꾸지 않는다.
- `tools\policy\` 아래의 파일은 고치지 않는다.

## 범위 밖

- 새 검사나 새 규칙.

## 수용 기준

1. `tools\policy\wire-fields.txt`와 `tools\policy\wire-keys.txt`에 이름을 더하거나 뺀 트리에서도 `tools\test-gate.ps1`이 통과한다. 이것을 확인하는 사례가 있다: 저장소의 두 목록과 내용이 다른 목록을 가진 틀에서 같은 사례들이 통과한다. 다른 정책 파일(`names.json`, `layers.json`)의 내용에 같은 식으로 기대는 사례가 있으면 그것도 같은 기준으로 고치고 보고서에 나열한다.
2. 기본 기능 빌드의 앞 줄은 빌드 뒤에 판정되는 것(fixture가 켜졌는가)을 미리 단정하지 않는다. `full-fixtures-on` 사례의 출력에 서로 어긋나는 두 문장이 없다.
3. `tools\README.md`의 그 문장이 실제 출력과 같다.
4. `tools\test-gate.ps1`의 마지막 줄이 `[test-gate] PASS (...)`이고 통과 건수가 지금(221)보다 줄지 않는다. 핵심 gate가 통과한다.

## 추측 금지

- S1-C 가지의 목록 내용을 가정하지 않는다. 기준 1은 "어떤 내용이든"이다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-T2\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- `tools\test-gate.ps1`의 마지막 30줄을 원문 그대로 붙인다.
- 검토 에이전트는 꾸러미 worktree에서 `tools\test-gate.ps1`과 자기 탐침을 돌려도 된다(주도 세션의 허락). 탐침 파일은 그 worktree의 `target\` 아래에만 만든다.
