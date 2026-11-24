# S7-T: gate의 `legacy\` 예외 없애기

## 문제

`legacy\` 폴더는 7단계 앞부분(S7-L, main에 병합)에 없어졌다. 그런데 gate와 정책 파일, 도구 문서에는 아직 그 폴더를 특별히 다루는 규칙이 남아 있다: `paths`를 뺀 모든 단계(이름·전송 필드·API·형식 훑기, 작업공간)가 `legacy/`를 건너뛰고, 컴파일 원천 검사와 경로 의존성 검사는 그 폴더를 따로 이름 붙여 거부한다. 수용 ACC-7.1은 "`legacy\`를 지웠다. 이름 훑기의 예외 목록이 비었다"이다(`docs/spec/requirements.md`). 또 `tools/policy/names.json`의 `subsetMarker.stageEndCrates`에 `hbs_plan`이 남았는데, 작업공간의 `.rs` 어디에도 그 표지(`NotSupportedYet`)가 없다.

## 목표

- gate의 어느 단계에도 `legacy/`라는 경로를 특별히 다루는 규칙이 없다. 트리의 모든 파일이 같은 규칙으로 훑기와 검사를 받는다.
- 그 예외가 지키던 보호는 잃지 않는다: 크레이트가 작업공간 밖의 원천을 컴파일하거나 읽는 것, 작업공간 밖의 경로 패키지에 기대는 것은 여전히 거부된다.
- `names.json`의 `subsetMarker.stageEndCrates`가 빈 목록이다(표지가 어디에 있든 `-StageEnd`가 거부한다). `about` 글이 지금 규칙을 말한다.
- `tools/README.md`가 바뀐 규칙과 맞는다.

## 필독

- `AGENTS.md`, 이 폴더의 `scope.txt`
- `tools/README.md` 전부, `tools/gate.ps1`, `tools/test-gate.ps1`, `tools/policy/names.json`
- `docs/spec/requirements.md`의 ACC-7.1
- 판정 `D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 74절의 7, 85절의 3, 91절의 10

## 범위 밖

- `AGENTS.md`, `docs/process/`(주도 세션이 고친다), 제품 크레이트, 그 밖의 정책 파일.
- `names.json`의 금지 낱말 목록(`terms`)과 `exempt`(낱말을 담는 이 파일 자신)는 바꾸지 않는다.

## 수용 기준

1. 시험 트리의 `legacy/` 아래에 금지 낱말, 금지된 전송 필드 이름, 형식이 틀린 파일이 있으면, 다른 폴더에 있을 때와 같은 단계에서 같은 이유로 실패한다(gate 자체 시험).
2. 크레이트가 `#[path]`, `include_str!`/`include_bytes!`, 경로 의존성으로 작업공간 밖의 파일이나 패키지에 닿으면 지금처럼 거부된다. 예전에 `legacy/`를 그 예로 쓰던 자체 시험은 보호를 잃지 않는 꼴로 남는다.
3. `stageEndCrates`가 빈 목록이고, 시험 트리의 어느 크레이트에 그 표지가 있으면 `-Mode full -StageEnd`가 실패한다(자체 시험).
4. `tools/test-gate.ps1`이 통과하고, main 트리에서 `-Mode full -StageEnd`가 통과한다.
5. 핵심 gate가 통과한다.

## 추측 금지

- gate가 `legacy/` 말고 다른 경로 예외(예: `crates/hbs_wire/`의 전송 필드, `names.json` 자신)를 두는 까닭은 이 꾸러미의 일이 아니다. 그 규칙은 그대로 둔다.

## 보고

`D:\hbstudio-wt\coord\packages\S7-T\report.md`(AGENTS.md 8절의 꼴).
