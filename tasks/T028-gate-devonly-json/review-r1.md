# T028 r1 리뷰
- task: T028-gate-devonly-json | round: 1 | reviewed_commit: b5a774fdbe8f7792964fec3d30c3a0d44aa18dea
- main_at_review: 574433614d3b0e14cd5cae6c82e33e7467ec8151 | merge_tree: b91939e4a468a1af2d270606acbb4b305c9207e8 | conflict: 없음
- gate_on_merge: PASS(main 사본과 후보 사본 모두. `missing process identifier` 없음) | verdict: PASS (결함 없음)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 찔러 보기는 main 52910a1c889b02a5fb1bb5ac34527df0fbf68daf 위의 시험 병합(tree `1a4bbb915193654ef6ef2f9822994fa8058c1984`)에서 했다. 그 뒤 main에 들어온 T022 r2는 `tools/`와 `overview.md`를 바꾸지 않는다.

## 수행한 검증

1. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `574433614d3b0e14cd5cae6c82e33e7467ec8151`(매니저가 알린 값과 같다). 브랜치의 기준은 27068b1이고 커밋은 하나다.
   - 기준 뒤에 main에서 `overview.md`를 바꾼 커밋은 52910a1 하나다(66행 둘레, 4장 표의 대역 담당 칸). `tools/`를 바꾼 커밋은 없다.
   - 2~4단계: `switch --detach 5744336` → `merge --no-ff --no-edit b5a774f` 충돌 없음. 시험 병합 커밋은 `a52bd40d1a1c28cbaa19a04ee418c88e7427ed11`, `HEAD^{tree}`는 `b91939e4a468a1af2d270606acbb4b305c9207e8`다. 52910a1..5744336(T022 병합, 문서 커밋 둘)은 `tools/`와 `overview.md`를 바꾸지 않았다.
   - 병합 결과와 main의 차이는 T028의 두 곳뿐이다.
     - `gate.ps1`: 규칙 4의 조건 한 곳
     - `overview.md`: 5장의 규칙 4 행과 그 아래 두 문단
     - 52910a1의 66행 변경과 겹치지 않는다.
   - 5단계: 이 작업은 gate를 고치므로 두 사본으로 차례로 돌렸다(3절). 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 돌린 뒤 실행했다. 인자는 `-Tree $wt -Brief …\T028-gate-devonly-json\brief.md -ChangeBase 5744336…`이고, 시작 전 여유 commit은 11.2 GiB였다.
     - main 사본(`D:\hbstudio\tools\gate.ps1`): PASS, exit 0. 시험 288개, `Architecture: 8 workspace modules`, `Paths: 2 changed paths authorized`.
     - 후보 사본(시험 병합 트리의 `tools\gate.ps1`): PASS, exit 0. 결과가 같다.
     - 두 실행 모두 실제 대역 패키지(T023)가 든 트리를 구조 검사로 통과시켰다.
     - `query owned tree: missing process identifier`는 나오지 않았다.
   - 6단계: `git diff --stat 27068b1...b5a774f` → `docs/architecture/overview.md`(+4 −2), `tools/gate.ps1`(+2 −1)이다. 수정 가능 경로 안이고, 보호 경로 허용(규칙 4와 5장)의 범위 안이다.
   - `gate.ps1`은 16,288바이트이고 127 넘는 바이트 0개, CR 0개다(ASCII, LF). 두 파일 모두 `i/lf w/lf`다.
2. **코드 읽기**
   - 바뀐 조건은 외부 의존 갈래 하나다.
     - 전: `elseif ($kind -ne 'dev')`
     - 후: `elseif ($kind -ne 'dev' -and -not ($kind -eq 'normal' -and $target.name -ceq 'serde_json'))`
   - 그래서 외부 dev 의존은 지금처럼 통과한다. 외부 일반 의존은 대상 패키지의 실제 이름이 대소문자까지 `serde_json`일 때만 통과한다. 외부 build 의존은 대상이 무엇이든 거절된다.
   - `dep_kinds`를 모두 도는 구조는 그대로라서, 같은 대상에 일반·dev·build가 섞여도 build가 있으면 거절된다.
   - 규칙 1·2(내부 의존), 규칙 3(들어오는 의존: 선언 대조와 resolve 간선), 분류 조건, `$pure`, `$allowed`, R1, 방향, R2의 줄은 diff에 없다.
   - 거절 메시지는 그대로다("Dev-only rule 4: <출발> -> <대상> has a forbidden external <kind> dependency.").
   - 커밋에는 매니페스트, lock, 임시 패키지가 없다(diff는 두 파일뿐).
3. **실제 대역 패키지로 찔러 보기**
   - 방법
     - main에 이미 들어온 `crates/hbs_hilbench_double/Cargo.toml`(일반 의존 없음, dev 의존 serde_json)을 경우마다 잠시 고쳤다.
     - 두 gate 사본의 `Check-Architecture`를 AST로 읽어 정의했다. 후보 사본은 시험 병합 트리의 것이고, main 사본은 `D:\hbstudio\tools\gate.ps1`이다.
     - 두 함수에 같은 `cargo metadata --offline --format-version 1 --all-features` 출력을 넣었다.
     - 매번 매니페스트 둘과 lock을 원본 바이트로 되돌렸다. 끝난 뒤 `git status --porcelain`은 비어 있었다.
     - 외부 패키지는 lock에 있는 `serde_json =1.0.154`, `serde =1.0.229`만 썼다. 스크립트는 scratchpad의 `t028r1_probe.ps1`(ASCII)이다.

   | 경우 | 임시 변경 | 후보 사본 | main 사본 |
   |---|---|---|---|
   | real-as-is | 없음 | 통과 | 통과 |
   | serde_json-normal | 대역 `[dependencies] serde_json` | **통과** | 규칙 4 (normal) |
   | serde_json-target | 대역 `[target.'cfg(windows)'.dependencies] serde_json` | **통과** | 규칙 4 (normal) |
   | serde-normal | 대역 `[dependencies] serde` | 규칙 4 (`-> serde`, normal) | 같음 |
   | serde_json-build | 대역 `[build-dependencies] serde_json` | 규칙 4 (build) | 같음 |
   | serde_json+serde-normal | 대역 `[dependencies]`에 둘 다 | 규칙 4 (`-> serde`) | 같음 |
   | hbs_rpc-normal | 대역 `[dependencies] hbs_rpc` | 규칙 1 (`-> hbs_rpc`) | 같음 |
   | hbs_doc-dev | 대역 dev에 `hbs_doc` | 규칙 2 | 같음 |
   | incoming-agent-dev | `hbs_agent` dev에 대역 | 규칙 3 | 같음 |

   - 두 사본이 다르게 답하는 것은 `serde_json`의 일반 의존(target 한정 포함) 하나뿐이다.
   - 실제 패키지는 두 사본 모두 통과한다. 그래서 이 변경이 main에 들어와도 지금의 대역이 막히지 않는다.
   - `json = { package = "serde_json", … }`처럼 이름을 바꾼 일반 의존은 시험하지 못했다. 실제 대역이 같은 크레이트를 dev 의존에서 다른 이름으로 이미 쓰고 있어 cargo가 받지 않는다. 코드는 대상 패키지의 실제 이름(`$target.name`)으로 견주므로 별칭과 무관하다(코드 읽기).

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | 보고서의 `allowed`(임시 패키지). 리뷰어의 실제 패키지에 serde_json 일반 의존을 더한 경우 |
| 2.1 | 확인됨 | 보고서 `external-normal`(serde). 리뷰어의 serde-normal, serde_json+serde-normal |
| 2.2 | 확인됨 | 보고서 `external-build`. 리뷰어의 serde_json-build |
| 3.1 | 확인됨 | 보고서 `internal-normal`. 리뷰어의 hbs_rpc-normal(지시서가 이름을 든 `hbs_rpc`) |
| 3.2 | 확인됨 | 보고서 `incoming-dev`. 리뷰어의 incoming-agent-dev |
| 3·4 | 확인됨 | diff가 조건 한 곳뿐이다. 임시 변경 없는 병합 트리에서 두 사본 모두 gate PASS |
| 5 | 확인됨 | 보고서에 임시 매니페스트, 경우별 변경, 명령, `dep_kinds` 발췌, gate 출력, 복원 뒤의 `git status`가 있다 |
| 6 | 확인됨 | 5장의 규칙 4 행과 그 아래 문단. 이유(JSON-RPC 요청을 읽어야 하고, 손으로 쓴 읽기는 해석기의 결함을 가릴 수 있다), 그대로인 것(워크스페이스 일반 의존 금지, `hbs_rpc` 포함, 해석기 코드로 응답 만들기 금지), 직접 의존만 본다는 범위가 있다. 규칙 표와 문단이 서로 맞고, 코드와도 맞다 |
| 7 | 확인됨 | 커밋의 변경 파일이 둘이다 |

매니저가 짚은 곳
- 규칙 1~3과 제품 모듈의 허용 목록은 그대로다. diff와 찔러 보기에서 두 사본이 같은 규칙, 같은 메시지로 답한다.
- 임시 변경은 커밋에 남지 않았다. diff는 두 파일이고, 매니페스트와 lock은 바뀌지 않았다.
- 5장의 문장은 바뀐 조건과 맞다.

## 결함

없음.

## 지시서의 문제

없음. 이 작업의 수정 범위 밖에서 맞출 문서가 하나 있다.
- `docs/architecture/dependencies.md` 14행의 serde_json 행은 쓰는 곳을 "IO·모델·UI 계층", 상태를 "허용, 미도입"으로 적는다.
- 실제로는 이미 다음이 쓴다.
  - `hbs_rpc`, `hbs_hilbench`(일반 의존)
  - 대역 `hbs_hilbench_double`(dev 의존)
- T028 뒤로는 개발 전용 대역도 일반 의존으로 쓸 수 있다.
- 리뷰어가 4절 6번(새 크레이트가 `dependencies.md`에 승인되어 있는가)으로 대역의 다음 작업을 볼 때 이 행과 어긋난다. 매니저가 맞추는 편이 좋다.

## 확인하지 못한 것과 이유

- 대역이 실제로 serde_json을 일반 의존으로 쓰는 것: 그 작업(대역의 MCP 쪽)은 아직 없다. 위 표는 실제 패키지의 매니페스트를 잠시 고친 것이다.
- 이름을 바꾼 serde_json 일반 의존: 위 3번의 이유로 실제로 넣어 보지 못했고, 코드 읽기로만 보았다.
- 리뷰어의 찔러 보기는 전체 gate가 아니라 `Check-Architecture` 하나다. 경우마다 전체 gate를 돌린 결과는 보고서에 있다. 리뷰어는 임시 변경 없는 트리에서만 전체 gate(두 사본)를 돌렸다.

## gate 출력

main 사본(`D:\hbstudio\tools\gate.ps1`)의 실행이다. 전체 로그는 `D:\hbstudio-wt\review-2\target\t028r1-gate-main.log`다. 후보 사본의 로그는 `…\target\t028r1-gate-candidate.log`이고 dependencies와 paths 단계의 줄이 같다. tests 단계에서는 둘 다 288개가 통과했고 실패는 0이다.

```text
[gate] START inputs
> git merge-base --is-ancestor 27068b11b83f2e147654e1816712d76097314a93 HEAD
> git merge-base --is-ancestor 574433614d3b0e14cd5cae6c82e33e7467ec8151 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T028-gate-devonly-json\brief.md; change-base=574433614d3b0e14cd5cae6c82e33e7467ec8151
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
[gate] START clippy
[gate] START tests
...
(288개 통과, 실패 0)
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-2ec01a5e3cec4fcd81103ac77dc9fa48.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
