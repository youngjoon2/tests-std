# T039 r1 리뷰
- task: T039-gate-project-row | round: 1 | reviewed_commit: 56880c5932a1e6ceaa753019d2fe17c8197662b2
- main_at_review: 7c92054636ad3c4aeb49b2d2d1d34e8a148558d8 | merge_tree: 58277e4b8ad357f895583c01dd72159b63dc88f0
- gate_on_merge: PASS(main 사본, 후보 사본 둘 다) | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

리뷰 도중 main이 c7044fc(T035 병합과 문서 커밋)로 움직였다. 매니저의 말대로 7c92054 위의 시험 병합으로 판정했다. 그 사이에 `tools/gate.ps1`과 `overview.md`는 바뀌지 않았다.

## 수행한 검증

### 시험 병합과 gate(`reviewer.md` 3절의 gate를 고치는 작업의 절차)

- review worktree가 깨끗한 것을 확인했다.
- **시험 병합**: `switch --detach 7c92054`, `merge --no-ff --no-edit 56880c5`. 충돌은 없다.
- 바뀐 파일은 둘이다: `tools/gate.ps1` +3, `docs/architecture/overview.md` +5 −3.
- **main 사본의 gate**(`D:\hbstudio\tools\gate.ps1`, `-ChangeBase 7c92054…`): PASS, `GATE_EXIT=0`(08:05:52~08:08:39). 바뀐 경로 2개가 허용됐고, 구조 검사는 "8 workspace modules"다.
- **후보 사본의 gate**(병합 트리의 `tools\gate.ps1`, 같은 인자): PASS, `GATE_EXIT=0`(08:08:39~08:11:03). 정책 파일도 후보 쪽 `deny.toml`이 쓰였다(출력의 `--config` 줄).
- 두 실행 모두 PowerShell 도구에서 직접 했다. SeBackupPrivilege는 Disabled다. 파일 IO 코드의 변경이 아니어서 둘째 맥락은 돌리지 않았다.
- 시험은 두 실행 모두 375개가 통과했다.

### 구현을 읽기 전에 정한 기대(TS-5)

근거는 지시서 결정 1~3, `overview.md` 5장(그림, R1~R5), `AGENTS.md` 4절 규칙 1·2다.
- 분류표에 `hbs_project` 한 행이 더해지고, 허용 의존은 순수 넷과 IO 셋이다.
- 순수·IO 모듈이 `hbs_project`에 의존하면 의존 방향 위반이다.
- 대역과의 관계는 개발 전용 규칙 2·3으로 거절된다.
- UI 이름은 여전히 Unclassified다.
- R1(외부 일반 의존 금지)은 순수 계층에만 걸리고, R2(gpui 금지)는 모든 모듈에 그대로다.
- 다른 행과 규칙은 한 글자도 바뀌지 않는다.

### diff 읽기

- **`tools/gate.ps1`**: `$allowed`에 주석 두 줄과 `hbs_project = $pure + @('hbs_rpc', 'hbs_hilbench', 'hbs_agent')` 한 줄을 더했다.
  - 기준 383aeb4와 줄 단위로 비교하면 지운 줄은 0이고 더한 줄은 그 셋뿐이다.
  - ASCII이고 CR이 없다.
  - `$pure`, `$devOnly`, `$devAllowed`, 다른 모듈의 행, R1(`$pure -contains`), R2(`^gpui`), 개발 전용 규칙 1~4, 방향 검사의 코드는 그대로다.
  - 방향 검사는 dev·build를 포함한 모든 종류의 내부 의존에 `$allowed`를 적용한다. 그래서 새 행도 일반·dev 의존 모두 일곱 모듈로 제한된다.
- **`overview.md`**: 바뀐 곳은 모두 5장(72~113행) 안이다. 5장 밖의 문자열은 383aeb4와 같다(5장을 잘라 낸 비교).
  - 그림: `모델 hbs_project ─▶ IO 계층 전체, 순수 계층 전체`.
  - R2: "gpui 도입 후 … 모델·UI 계층뿐 … 도입 전에는 모든 모듈에서 gpui 의존을 금지한다".
  - 보충 둘을 더했다.
    - 허용 일곱과 역방향 금지, R5.
    - gpui가 아직 없고 R2가 모델에서도 거절한다는 것, UI 이름이 Unclassified라는 것.
  - 대역 단락의 마지막 두 문장을 바꿨다: "gate에 분류되지 않은 새 워크스페이스 패키지는 분류 승인이 필요하다. 개발 전용 규칙은 제품 모듈의 허용 목록과 R1·R2를 완화하지 않는다." 전의 "이 이름 이외의 … 제품 모듈의 허용 목록과 R1·R2는 바뀌지 않는다"는 T025 시점의 서술이었다. 새 문장이 지금의 gate와 같은 뜻이다.

### 탐침: 임시 트리(review worktree. `target\T039r\` 아래 임시 패키지, 루트 members 한 줄, `cargo metadata --offline`으로 만든 lock. 사례마다 원래 바이트로 되돌림)

- 검사는 gate 파일에서 `Check-Architecture` 함수를 그대로 잘라 와, 그 트리의 `cargo metadata --format-version 1 --all-features --locked` 결과에 돌렸다.
- 각 사례 뒤 `git status --porcelain`은 비어 있었다.

| 사례 | 임시 변경 | 후보 사본 | main 사본 |
|---|---|---|---|
| allowed | `hbs_project`가 일곱 모듈 모두에 일반 의존 | `Architecture: 9 workspace modules; … PASS` | `Unclassified workspace module 'hbs_project'` |
| external | 위에 `serde_json = "=1.0.154"` 더함(lock에 있는 판) | PASS | 돌리지 않음 |
| pure-upward | `hbs_doc`이 `hbs_project`(의존 없음)에 일반 의존 | `Dependency direction: hbs_doc -> hbs_project is not allowed` | 같은 메시지 |
| io-upward | `hbs_rpc`이 `hbs_project`에 일반 의존 | `Dependency direction: hbs_rpc -> hbs_project …` | 돌리지 않음 |
| model-double | `hbs_project`가 대역에 일반 의존 | `Dev-only rule 3: hbs_project -> hbs_hilbench_double …`. cargo는 bin 전용이라 간선을 버린다는 경고를 낸다. 선언 대조가 잡는다 | 돌리지 않음 |
| double-model-dev | 대역의 dev 의존에 `hbs_project` | `Dev-only rule 2: hbs_hilbench_double -> hbs_project …` | 돌리지 않음 |
| ui | 의존 없는 임시 패키지의 이름이 `hbs_ui` | `Unclassified workspace module 'hbs_ui'` | 돌리지 않음 |
| project-ui(더한 것) | `hbs_project`가 임시 `hbs_ui`에 일반 의존 | `Dependency direction: hbs_project -> hbs_ui is not allowed` | 돌리지 않음 |

보고서의 일곱 사례가 같은 결과를 냈다. main 사본에서는 `allowed`가 거절된다. 그래서 이 행이 있어야 T038의 패키지가 main의 gate를 지날 수 있다.

### `tools\test-gate.ps1`(gate의 회귀 스크립트)

- 리뷰어 쪽에서 후보 커밋의 트리(review worktree를 `56880c5` detached로)에서 돌렸다. 거기서는 gate의 기본 변경 기준이 지시서의 기준 383aeb4가 된다. 명령은 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\test-gate.ps1 -Brief <T039 지시서> -Tree D:\hbstudio-wt\review`이고, PowerShell 도구에서 08:12:57~08:22:03에 돌렸다.
- 결과: **일곱 사례가 통과한 뒤 여덟째에서 스크립트 자체가 멈췄다**(`EXIT=1`).
  - 통과: missing-brief, invalid-tree, empty-protected-section, gnu-host, outside-path, protected-path, pure-external.
  - 멈춤: `forbidden-license`의 준비 단계(`Prepare-ProbeLock`), `error: duplicate key --> crates\hbs_rpc\Cargo.toml:25:2 [dependencies]`.
- 원인은 T039와 관계없다.
  - 스크립트의 `Add-RpcFixture`는 `crates/hbs_rpc/Cargo.toml` 끝에 `[dependencies]` 표를 새로 붙인다.
  - 그 매니페스트에는 T014(ce63807, 2026-11-17)부터 `[dependencies]` 표가 있다. 스크립트가 들어온 T001(714efd9) 때는 없었다.
  - 그래서 T014 이후로는 main에서도 이 스크립트가 같은 자리에서 멈춘다. gate 파일과 무관한 준비 단계이고, T039의 변경은 이 경로에 닿지 않는다.
- 돌지 못한 사례는 여덟이다: forbidden-license, private-* 넷, production-unwrap, crlf-source, test-unwrap, baseline. 이 사례들이 보는 단계(라이선스, clippy, format, 시험)의 코드는 T039가 바꾸지 않았다. 후보 사본의 정상 gate는 위에서 PASS였다.
- 스크립트가 끝에서 되돌린 뒤 `git status --porcelain`은 비어 있었다. 남은 빈 폴더 `target\review-probe\{ext,transitive}\src`와 기록 `target\gate-tests`는 내가 지웠다.

## 수용 기준 대조

| # | 판정 | 근거 |
|---|---|---|
| 1 | 충족 | 탐침 allowed·external(후보 사본에서 구조 검사 PASS) |
| 2.1~2.4 | 충족 | 탐침 pure-upward, io-upward, model-double, double-model-dev. 메시지가 어긴 규칙을 가리킨다 |
| 3 | 충족 | 탐침 ui(Unclassified). `hbs_project → hbs_ui`도 같은 단계(dependencies)에서 거절된다. 다만 메시지는 Unclassified가 아니라 의존 방향이다(관찰 1) |
| 4 | 충족 | diff에서 지운 줄이 0이고 더한 줄은 셋. 임시 변경 없는 트리에서 두 사본의 gate가 PASS |
| 5 | 충족 | 보고서에 임시 매니페스트, 명령, metadata의 `dep_kinds` 발췌, gate 줄, 되돌린 뒤의 `git status`가 있다 |
| 6 | 충족 | 그림, R2, 보충이 서로 맞고 gate와 같은 뜻이다. 5장 밖은 그대로다 |
| 7 | 충족 | 커밋된 파일은 둘이다 |

## 매니저가 물은 것

1. **더한 행의 범위.** `hbs_project`만 분류한다. 다른 모듈의 허용 목록, R1, R2, 개발 전용 규칙 1~4의 코드는 한 글자도 바뀌지 않았다. 줄 단위 비교에서 지운 줄은 0이다.
2. **일곱 임시 사례.** 일곱 모두 후보 사본에서 보고서와 같은 결과를 냈다(위 표). 더해 본 `hbs_project → hbs_ui`도 거절된다. main 사본에서는 allowed가 `Unclassified 'hbs_project'`로 거절된다.
3. **overview 5장.**
   - 그림, R2 표, 보충이 gate와 같은 뜻이다: 모델 → 순수·IO 일곱, 역방향 금지, gpui는 지금 모든 모듈에서 금지, UI 이름은 Unclassified.
   - 5장 밖은 바이트가 같다.
   - 대역 단락의 문장 교체도 지금의 gate와 맞다.
4. **test-gate.ps1.**
   - 개발자의 이유는 맞다. 그 스크립트는 `ops/env.ps1`(보호 경로), `crates/hbs_doc/src/lib.rs`, `crates/hbs_doc/Cargo.toml`, `crates/hbs_rpc/Cargo.toml`, 루트 `Cargo.toml`, `Cargo.lock`을 임시로 바꾼다. worktree 루트에 `gate-outside-probe.txt`도 만든다. 지시서가 허용한 임시 변경은 "임시 패키지, 루트 `Cargo.toml`의 members, 그에 따른 `Cargo.lock`"뿐이다.
   - 리뷰어 쪽 실행 결과는 위 test-gate 절에 있다.

## 결함

없음.

## 관찰(결함 아님)

1. **`hbs_project`가 UI 이름에 의존하는 트리의 메시지.** 거절은 되지만, 워크스페이스 멤버의 순서 때문에 `hbs_project`를 먼저 검사해서 메시지가 "Unclassified 'hbs_ui'"가 아니라 "Dependency direction: hbs_project -> hbs_ui"다. 수용 기준 3의 "그 단계에서 거절된다"는 맞는다. UI 행이 더해지면 그때는 방향 검사로 허용 여부가 정해진다.
2. **허용 범위는 dev 의존에도 같다.** 방향 검사가 의존의 종류를 가리지 않아서 `hbs_project`의 dev 의존도 일곱 모듈로 제한된다(코드 읽기). 지금의 다른 모듈과 같은 방식이고, overview 5장의 `hbs_debug` 보충과도 어긋나지 않는다.
3. **리뷰 도중의 내 실수(결과에는 영향 없음).**
   - test-gate가 도는 동안, 다른 일(접점 기록 패치)의 스크립트가 경로 치환에 실패해 review worktree의 `docs/architecture/interfaces.md`를 잠시 고쳤다. 약 08:12에서 08:13:24 사이다. 08:13:24에 `git checkout`으로 되돌렸다.
   - 그때 돌던 test-gate 사례는 outside-path였다. 그 기록(`target\gate-tests\outside-path.log`, 08:15:52)의 paths 단계에는 `gate-outside-probe.txt` 한 줄만 있고 `interfaces.md`는 없다. 앞의 format 단계는 CR과 ASCII를 보는데, 그 파일은 LF였다. 그래서 이 사례와 뒤의 사례에 영향이 없다.

4. **`tools\test-gate.ps1`은 T014 뒤로 끝까지 돌지 못한다**(위 test-gate 절). 매니저가 물은 4의 "이 변경 뒤에도 통과하는가"에는 "앞의 일곱 사례는 통과, 나머지는 스크립트가 T039와 무관한 이유로 멈춰 확인하지 못함"으로 답한다. gate를 고치는 다음 작업의 회귀 확인에도 같은 문제가 남는다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- **실제 `hbs_project` 패키지(T038)에서의 동작**: 아직 없다. 이름과 의존을 흉내 낸 임시 패키지로만 봤다.
- **gpui가 들어온 뒤의 R2와 UI 행**: 이 작업의 범위 밖이다(결정 2·3).

## gate 출력

### main 사본

`D:\hbstudio\tools\gate.ps1 -Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T039-gate-project-row\brief.md -ChangeBase 7c92054636ad3c4aeb49b2d2d1d34e8a148558d8`, PowerShell 도구, 08:05:52~08:08:39.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T039-gate-project-row\brief.md; change-base=7c92054636ad3c4aeb49b2d2d1d34e8a148558d8
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.60s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.39s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.38s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.82s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.44s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 43.19s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 19.20s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.80s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.01s
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.50s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.63s
[gate] START dependencies
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0 END 08:08:39
```

### 후보 사본

`D:\hbstudio-wt\review\tools\gate.ps1`(병합 트리 = 후보 커밋의 사본), 같은 인자, 08:08:39~08:11:03.

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T039-gate-project-row\brief.md; change-base=7c92054636ad3c4aeb49b2d2d1d34e8a148558d8
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.51s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.29s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.36s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.50s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.44s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 37.32s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.04s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.65s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.27s
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.96s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
[gate] START dependencies
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0 END 08:11:03
```

(시험이 0개인 크레이트의 줄, 명령 줄, 시험 하나하나의 줄은 뺐다.)
