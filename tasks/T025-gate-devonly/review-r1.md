# T025 r1 리뷰
- task: T025-gate-devonly | round: 1 | reviewed_commit: 8a7f27fd4b0b38967298553dcda5670a4e704c74
- main_at_review: 162c13d39cda487234520c27e18f64248f0d706b | merge_tree: 6abddef1bd12c7786a004870af4905829a7d8479 | conflict: 없음
- gate_on_merge: PASS(main 사본과 후보 사본 모두. hbs_rpc 간헐 실패 0회) | verdict: PASS (결함 없음)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)

## 수행한 검증

1. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `162c13d39cda487234520c27e18f64248f0d706b`(매니저가 알린 값과 같다).
   - 기준 확인: 기준은 ceb4450이고 커밋은 하나다. ceb4450..162c13d 사이에 `tools/`와 `docs/architecture/overview.md`를 고친 커밋은 없다.
   - 2~4단계: `switch --detach 162c13d` → `merge --no-ff --no-edit 8a7f27f` 충돌 없음. 시험 병합 커밋은 `243da1487b4bd8ca21a664a48bcfc3f39cd42aff`, `HEAD^{tree}`는 `6abddef1bd12c7786a004870af4905829a7d8479`다.
   - 5단계: 이 작업은 gate를 고치므로 두 사본으로 돌렸다(3절 "작업이 gate나 정책 파일을 고치는 경우"). 각각 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`) 뒤에 돌렸고, 인자는 `-Tree $wt -Brief …\T025-gate-devonly\brief.md -ChangeBase 162c13d…`다.
     - main 사본(`D:\hbstudio\tools\gate.ps1`): PASS, exit 0. 시험 219개, `Architecture: 7 workspace modules`, `Paths: 2 changed paths authorized`.
     - 후보 사본(시험 병합 트리의 `tools\gate.ps1`): PASS, exit 0. 결과가 같다.
     - T020으로 고친 hbs_rpc의 간헐 실패("query owned tree: missing process identifier")는 두 실행 모두에서 나오지 않았다.
   - 6단계: `git diff --stat 162c13d...8a7f27f` → `docs/architecture/overview.md`(+13 −4)와 `tools/gate.ps1`(+39 −1) 두 파일이다.
   - 줄바꿈과 인코딩: `git ls-files --eol`로 보면 두 파일이 `i/lf w/lf`다. `tools/gate.ps1`은 16,197바이트이고 CR 0개, 127 넘는 바이트 0개다(ASCII).
2. **코드 읽기** (병합 상태의 `Check-Architecture` 전체)
   - 분류: `$package.name -cne $devOnly`를 분류 조건에 더했다. 대소문자까지 같은 `hbs_hilbench_double` 하나만 허용 표 밖에서 받는다.
   - 규칙 3(들어오는 의존)은 두 경로로 검사한다.
     - 워크스페이스 멤버마다 매니페스트 선언(`packages[].dependencies`)을 본다. 선언된 이름이 대역이고 `path`가 실제 대역 멤버의 디렉터리와 같으면 거절한다. 의존 종류와 target은 가리지 않는다.
     - resolve 간선이 대역을 향하면 거절한다(대역에 lib target이 생긴 경우).
   - 규칙 1·2·4: 대역에서 나가는 resolve 간선마다 `dep_kinds`를 전부 본다. kind가 `null`이면 normal로 읽는다.
     - 내부 패키지: dev가 아니면 규칙 1이다. dev라도 대상 이름이 `hbs_hilbench`나 `hbs_catalog`가 아니면 규칙 2다. 대상 이름은 별칭이 아닌 실제 패키지 이름이다.
     - 외부 패키지: dev가 아니면 규칙 4다.
     - 그 뒤 `continue`로 제품 규칙(R1, 방향, R2)을 건너뛴다. 대역의 외부 dev 의존은 공통 라이선스 검사만 받는다. 지시서 규칙 4와 같다.
   - 제품 규칙: `$pure`, `$allowed` 표, R1, 방향, R2의 줄은 diff에서 바뀌지 않았다. 새 코드는 거절을 더할 뿐이다. 대역이 아닌 패키지에 대해 통과를 새로 만드는 분기는 없다.
   - 메시지는 다섯 가지다: `Dev-only rule 1/2/3/4: <출발> -> <대상> …`과 기존 `Unclassified workspace module`. 규칙 번호, 출발·대상 패키지, 의존 종류가 보인다.
   - 새 설정, 환경 변수 읽기, fallback은 없다.
3. **실제 `cargo metadata`로 찔러 보기**
   - 방법
     - 후보 사본 `tools\gate.ps1`의 AST에서 `Check-Architecture` 함수만 읽어 정의했다. 그 함수에 `cargo metadata --offline --format-version 1 --all-features`의 실제 출력을 넣었다.
     - 임시 변경은 review-2 안에만 했다. 대역은 `target\t025-probe\double`(bin 전용, `fn main() {}`)에 두고, 루트 members에 한 줄을 더했다. 경우에 따라 `crates\hbs_agent\Cargo.toml`이나 `crates\hbs_rpc\Cargo.toml`에 선언을 더했다.
     - 매 경우가 끝나면 네 파일(루트 매니페스트, lock, 두 매니페스트)을 원본 바이트로 되돌리고 임시 디렉터리를 지웠다. 끝난 뒤 `git status --porcelain`은 비어 있었다.
     - 외부 패키지는 lock에 있는 `serde_json =1.0.154`만 썼다. `--offline`이라 새로 내려받은 것은 없다.
     - 스크립트는 scratchpad의 `t025r1_probe.ps1`(ASCII)이다.
   - 공통 대역 매니페스트의 `[dev-dependencies]`는 `hbs_hilbench`, `hbs_catalog`(경로)다.

   | 경우 | 임시 변경 | 결과 |
   |---|---|---|
   | allowed | 없음 | 통과 |
   | r1-normal-internal | 대역 `[dependencies]`에 `hbs_catalog` | Dev-only rule 1 (normal) |
   | r1-target-internal | 대역 `[target.'cfg(windows)'.dependencies]`에 `hbs_catalog` | Dev-only rule 1 (normal) |
   | r2-dev-hbs_doc | 대역 dev에 `hbs_doc` | Dev-only rule 2 |
   | r2-dev-renamed | 대역 dev에 `plan_alias = { package = "hbs_plan", … }` | Dev-only rule 2 (`-> hbs_plan`. 별칭이 아닌 실제 이름으로 판정) |
   | r3-agent-dev | `hbs_agent` dev에 대역(경로) | Dev-only rule 3 |
   | r3-agent-renamed | `hbs_agent` dev에 `dbl = { package = "hbs_hilbench_double", … }` | Dev-only rule 3 (선언의 `name`은 패키지 이름, `rename=dbl`) |
   | r3-agent-workspace | 루트 `[workspace.dependencies]`에 대역, `hbs_agent` dev에 `hbs_hilbench_double.workspace = true` | Dev-only rule 3 (상속된 선언에도 `path`가 있다) |
   | r3-rpc-target | `hbs_rpc` `[target.'cfg(windows)'.build-dependencies]`에 대역 | Dev-only rule 3 (선언 kind=build, target=cfg(windows)) |
   | r3-lib-target | 대역에 `src/lib.rs`를 더하고 `hbs_agent` dev에 대역 | Dev-only rule 3 (이때는 resolve 간선 `hbs_agent -> hbs_hilbench_double kinds=dev`도 있다) |
   | r4-normal-external | 대역 `[dependencies]`에 `serde_json` | Dev-only rule 4 (normal) |
   | r4-target-external | 대역 `[target.'cfg(windows)'.dependencies]`에 `serde_json` | Dev-only rule 4 (normal) |
   | external-dev | 대역 dev에 `serde_json` | 통과(라이선스 검사만 받는다) |
   | unclassified | 이름을 `hbs_other_probe`로 | Unclassified workspace module |
   | case-variant | 이름을 `hbs_hilbench_Double`로 | Unclassified workspace module |

   - 매니저가 짚은 관찰(Cargo가 bin 전용 패키지로의 간선을 생략한다)이 맞다.
     - bin 전용 대역을 향하는 r3 경우 넷에서 `resolve.nodes`에는 대역으로 가는 간선이 없다. `packages[].dependencies`에는 선언이 남는다.
     - cargo가 같은 경고를 낸다: `warning: hbs_agent v0.1.0 (…\crates\hbs_agent) ignoring invalid dependency `hbs_hilbench_double` which is missing a lib target`.
     - 그래서 선언 대조가 없으면 이 네 경우는 통과한다. lib target이 생기면 resolve 간선으로도 잡힌다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | 보고서 `allowed`(구조 검사 PASS 뒤 paths에서 임시 매니페스트 때문에 거절). 리뷰어의 allowed 경우도 통과 |
| 2.1 | 확인됨 | 보고서 `internal-normal`. 리뷰어의 r1 경우 둘(target 한정 포함) |
| 2.2 | 확인됨 | 보고서 `disallowed-dev`. 리뷰어의 r2 경우 둘(별칭 포함) |
| 2.3 | 확인됨 | 보고서 `incoming-dev`(순환이 없게 `hbs_agent`에서). 리뷰어의 r3 경우 다섯 |
| 2.4 | 확인됨 | 보고서 `external-normal`. 리뷰어의 r4 경우 둘 |
| 3 | 확인됨 | 보고서 `unclassified`. 리뷰어의 unclassified와 대소문자만 다른 이름 |
| 4 | 확인됨 | diff에서 `$allowed`, R1, 방향, R2의 줄이 그대로다. 임시 변경 없는 병합 트리에서 두 사본 모두 gate PASS |
| 5 | 확인됨 | 보고서에 임시 변경 표, 명령, `dep_kinds` 발췌, 경우마다 gate 출력, 복원 뒤의 `git status`가 있다 |
| 6 | 확인됨 | 5장: 그림이 제품 계층이라는 문장, 개발 전용 규칙 표 넷, 이유(보충 L97), R3 표와 보충의 예외 문장. 그림, 규칙 표, 보충이 서로 어긋나지 않는다. 4장의 "개발 전용" 행("실행 파일", "제품에 포함되기, 클라이언트의 타입으로 응답 만들기" 금지)과도 맞다 |
| 7 | 확인됨 | 커밋의 변경 파일이 둘이다 |

매니저가 눈여겨보라고 한 곳
- (1) 네 규칙이 지시서의 문장과 같다. build 의존은 결정 2대로 일반 의존과 함께 금지된다. 메시지는 규칙 번호를 가리킨다.
- (2) 선언 대조는 필요하고 맞게 동작한다(수행한 검증 3). 이름은 패키지 이름이고, 경로까지 견주므로 외부의 같은 이름 패키지를 잘못 잡지 않는다.
- (3) 제품 모듈의 허용 목록, R1, R2는 그대로다.
- (4) R3의 문장 변경은 제품 모듈의 규칙을 느슨하게 하지 않는다. "제품 모듈의"를 앞에 붙였을 뿐, 제품 모듈에 대한 두 문장의 내용은 같다. 대역에 대한 결과는 "지시서의 문제"에 적었다.
- (5) `.ps1`은 ASCII이고 LF다.

## 결함

없음.

## 지시서의 문제

- **R3의 범위가 대역의 프로세스·네트워크 호출까지 풀린다.**
  - 지시서 기준 6은 "R3은 제품 모듈에 대한 규칙이다"라고 적었다. 개발자는 그대로 R3 전체를 제품 모듈로 한정했다.
  - 그래서 예외로 요청된 것은 "대역 fixture의 연동 문자열"이지만, 결과적으로 대역의 프로세스·네트워크 호출도 R3 밖이 됐다. 대역이 자식 프로세스를 띄우거나 소켓을 여는 것을 막는 규칙이 이제 어디에도 없다.
  - 개발자의 결함은 아니다. 대역에 그 제약이 필요한지는 매니저가 정할 일이다. T023 지시서에 적을 수 있다.
- **매니저가 관리하는 두 문서가 새 R3과 다르다.**
  - `AGENTS.md` 4절 리뷰어 확인 규칙 3: "프로세스·네트워크 호출은 `hbs_rpc`에만 있다. hilbench의 인자·도구 이름·JSON 필드·결과 파일 형식은 `hbs_hilbench`의 한 모듈에만 있다."
  - `docs\process\reviewer.md` 4절 표 5번: "hilbench 관련 문자열은 `hbs_hilbench`의 한 모듈에만 있다."
  - 둘 다 제품 한정도 대역 예외도 없다. T023의 대역 fixture가 들어오면 이 두 문장으로는 위반처럼 읽힌다.
  - 이 작업의 수정 가능 경로 밖이라, 병합할 때 매니저가 맞추는 편이 좋다.

## 확인하지 못한 것과 이유

- 실제 대역 패키지(T023)에서의 동작: 패키지가 아직 없다. 위 표의 임시 패키지(빈 `main`)로만 확인했다.
- 리뷰어의 찔러 보기는 전체 gate 실행이 아니다. gate 함수 `Check-Architecture` 하나를 실제 metadata에 적용했다. 경우마다 전체 gate를 돌린 결과는 개발자 보고서에 있다. 리뷰어는 임시 변경 없는 트리에서만 전체 gate(두 사본)를 돌렸다.
- 경로 표기가 다른 같은 디렉터리(junction, symlink)로 대역을 선언하는 경우는 보지 않았다. 대역이 bin 전용이면 Cargo가 그 의존을 무시하므로 코드가 이어지지는 않는다. lib target이 있으면 resolve 간선 검사가 따로 잡는다.
- 대역이 워크스페이스 멤버가 아닌 경우(`workspace.exclude`)는 보지 않았다. 루트 매니페스트는 보호 경로라 지시서 없이는 바뀌지 않는다.

## gate 출력

main 사본(`D:\hbstudio\tools\gate.ps1`)의 실행이다. 전체 로그는 `D:\hbstudio-wt\review-2\target\t025r1-gate-main.log`다. 후보 사본의 로그는 `…\target\t025r1-gate-candidate.log`이고 dependencies와 paths 단계의 줄이 같다. tests 단계에서는 둘 다 219개가 통과했고 실패는 0이다.

```text
[gate] START inputs
> git merge-base --is-ancestor ceb4450e7af2a9d55a5610af0ea6b3b2cd5cdd0f HEAD
> git merge-base --is-ancestor 162c13d39cda487234520c27e18f64248f0d706b HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T025-gate-devonly\brief.md; change-base=162c13d39cda487234520c27e18f64248f0d706b
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
[gate] START clippy
[gate] START tests
...
(219개 통과, 실패 0)
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
