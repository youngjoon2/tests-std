# T042 r1 보고
- Instruction-Rev: 10
- task: T042-gate-knowledge-row | round: 1 | status: done
- branch: task/T042-gate-knowledge-row | commit: 558395eb2c395e33b7d34904407a3bee406f3b91 | gate: PASS

## 변경 요약

- 지정된 기준 `960a4566dfd43ad7cdc6278a8d52fc1c4edeaccd`에서 작업 브랜치를 만들었다. 커밋한 파일은 `tools/gate.ps1`, `tools/test-gate.ps1` 둘뿐이다.
- gate의 이름 기반 분류 표에 `hbs_knowledge_mcp = $pure + @('hbs_rpc')`를 추가하고, `hbs_agent`와 `hbs_project`의 허용 목록에 이 이름을 추가했다. IO 계층인 지식 통로에는 gpui 도입 뒤에도 gpui를 허용하지 않는다는 주석을 붙였다.
- 회귀 스크립트는 기존 `[dependencies]` 표 안에 fixture 의존을 넣고, 표가 없을 때만 만든다. `Add-RpcFixture`와 순수 모듈 fixture가 이 준비 코드를 공유한다.
- 성공을 기대하는 `private-allowed-license`, `test-unwrap`은 원래 지시서의 임시 사본에 해당 fixture의 정확한 경로만 추가한다. 원래 지시서는 바꾸지 않고, 실패 사례와 마지막 baseline에는 원래 지시서를 사용한다. 사례의 이름·수·순서·기대 종료 상태·실패 단계·실패 이유는 그대로다.

## 수용 기준별 근거

| 기준 | 확인한 근거 |
|---|---|
| 1 | `allowed`: lib와 bin을 함께 가진 실제 임시 지식 통로 패키지에 순수 4개와 `hbs_rpc` 일반 의존을 선언해 구조 검사 PASS. `external`: 기존 lock에 있는 `serde_json = "=1.0.154"`를 추가해 PASS. |
| 2.1~2.3 | `knowledge-hilbench`, `knowledge-agent`, `knowledge-project`: 각각 의존 방향 위반으로 거절. |
| 2.4~2.5 | `catalog-knowledge`, `rpc-knowledge`, `hilbench-knowledge`: 각각 의존 방향 위반으로 거절. 순환이 생기는 catalog/rpc 사례는 지식 통로의 의존을 비웠다. |
| 2.6 | `knowledge-double`: bin 전용 대역으로 향하는 resolve 간선은 Cargo가 생략했지만, 선언 대조로 개발 전용 규칙 3에 따라 거절. |
| 2.7 | `double-knowledge-dev`: 실제 `kind: "dev"` 간선을 개발 전용 규칙 2에 따라 거절. |
| 3 | `agent-knowledge`, `project-knowledge`: 각각 구조 검사 PASS. 기준 커밋에는 `hbs_project`가 없으므로 이쪽도 임시 라이브러리로 확인했다. |
| 4 | 승인된 행 변경 2곳과 새 행·주석을 역치환한 gate 전체 문자열이 기준 커밋과 동일했다. 다른 허용 목록, `$pure`, R1/R2, 개발 전용 규칙 1~4, 다른 gate 단계는 그대로다. 임시 변경을 복원한 트리에서 전체 gate PASS. |
| 5 | 회귀 스크립트의 16개 사례가 전부 기대 결과를 냈다. 원래의 duplicate key 실패도 재현했다. 사례별 출력은 아래에 있다. 완료 뒤 `git status --porcelain`은 출력 없이 종료 코드 0. |
| 6 | 아래에 임시 변경, PowerShell 명령, 실제 `cargo metadata`의 `dep_kinds`와 구조 검사 출력을 붙였다. 모든 임시 변경은 원래 바이트로 복원하고 동일성을 확인했다. |
| 7 | 커밋 파일 목록은 두 스크립트뿐이다. 매니페스트·lock·제품 코드 변경은 없다. |
| 8 | `overview.md` 5장 그림의 agent → knowledge/rpc, knowledge → rpc, 모델 → IO/순수 전체와 보충의 지식 통로 → 순수/rpc가 gate와 일치한다. gpui 도입 전 모든 모듈 금지 및 도입 후 모델/UI 한정도 주석과 일치한다. 어긋나는 문장은 발견하지 못했다. |

### 임시 변경과 명령

PowerShell 도구에서 직접 실행했다. `target/T042/architecture.ps1`은 실제 파일에서 PowerShell AST로 `Check-Architecture` 함수 정의를 그대로 추출해 실행했다. 재구현하거나 metadata를 조작하지 않았다. 이는 T039 리뷰의 구조 검사 방식과 같다. 12개 탐침의 PASS는 **구조 검사 결과**이며 전체 gate 실행과는 구분한다. 전체 gate는 임시 변경 복원 후 별도로 실행했다.

공통으로 루트 `members`에 `target/T042/knowledge`, `target/T042/project`를 추가했다. 전자는 `src/lib.rs`(주석 한 줄)와 `src/main.rs`(`fn main() {}`)를 함께 가지며, 후자는 `src/lib.rs`만 가진다. 두 패키지의 version, edition, rust-version, publish는 workspace 값이다. project는 `project-knowledge` 이외에는 의존이 없다.

지식 통로의 기본 임시 매니페스트:

```toml
[package]
name = "hbs_knowledge_mcp"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
publish.workspace = true

[dependencies]
hbs_doc = { path = "../../../crates/hbs_doc" }
hbs_catalog = { path = "../../../crates/hbs_catalog" }
hbs_plan = { path = "../../../crates/hbs_plan" }
hbs_debug = { path = "../../../crates/hbs_debug" }
hbs_rpc = { path = "../../../crates/hbs_rpc" }
```

| 사례 | 공통 임시 트리에서 더한 변경 |
|---|---|
| allowed | 기본 매니페스트 그대로 |
| external | 지식 통로 일반 의존에 `serde_json = "=1.0.154"` 추가 |
| knowledge-hilbench | 일반 의존에 `hbs_hilbench = { path = "../../../crates/hbs_hilbench" }` 추가 |
| knowledge-agent | 일반 의존에 `hbs_agent = { path = "../../../crates/hbs_agent" }` 추가 |
| knowledge-project | 일반 의존에 `hbs_project = { path = "../project" }` 추가 |
| catalog-knowledge | 지식 통로의 의존을 비우고 catalog에 일반 의존 `hbs_knowledge_mcp = { path = "../../target/T042/knowledge" }` 추가 |
| rpc-knowledge | 지식 통로의 의존을 비우고 rpc의 기존 일반 의존 표에 위와 같은 경로 추가 |
| hilbench-knowledge | hilbench의 기존 일반 의존 표에 위와 같은 경로 추가 |
| knowledge-double | 지식 통로 일반 의존에 `hbs_hilbench_double = { path = "../../../crates/hbs_hilbench_double" }` 추가 |
| double-knowledge-dev | 대역의 기존 `[dev-dependencies]`에 지식 통로 경로 `../../target/T042/knowledge` 추가 |
| agent-knowledge | agent의 기존 일반 의존 표에 지식 통로 경로 `../../target/T042/knowledge` 추가 |
| project-knowledge | 임시 project의 일반 의존에 `hbs_knowledge_mcp = { path = "../knowledge" }` 추가 |

실행 명령:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File target\T042\architecture.ps1
# 스크립트는 자기 worktree 루트에서 다음을 실행한다.
. .\ops\env.ps1
cargo metadata --offline --format-version 1 --all-features
Check-Architecture $metadata
# 사례마다 finally에서 원본 바이트 복원과 바이트 동일성 확인.
git status --short

powershell -NoProfile -ExecutionPolicy Bypass -File target\T042\static-check.ps1
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T042-gate-knowledge-row\brief.md
# 위 gate PASS 뒤 커밋하고 아래 전체 회귀를 실행했다.
powershell -NoProfile -ExecutionPolicy Bypass -File tools\test-gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T042-gate-knowledge-row\brief.md
```

임시 외부 의존은 기존 lock의 버전을 사용했고 metadata와 회귀 fixture 준비는 `--offline`으로 실행했다. 새 외부 패키지를 내려받지 않았다. Cargo는 한 번에 하나만 실행했다.

### 실제 Cargo 의존 종류와 구조 검사 출력

`resolve.nodes[].deps[].dep_kinds`에서 일반 의존은 `kind: null`, dev 의존은 `kind: "dev"`였다. `knowledge-double`은 해당 resolve 간선이 없으므로 같은 metadata의 `packages[].dependencies` 선언을 붙였다. 각 사례의 실제 targets도 함께 기록했다.

```text
[allowed]
hbs_knowledge_mcp -> hbs_catalog: [{"kind":null,"target":null}]
hbs_knowledge_mcp -> hbs_debug: [{"kind":null,"target":null}]
hbs_knowledge_mcp -> hbs_doc: [{"kind":null,"target":null}]
hbs_knowledge_mcp -> hbs_plan: [{"kind":null,"target":null}]
hbs_knowledge_mcp -> hbs_rpc: [{"kind":null,"target":null}]
knowledge targets: [{"name":"hbs_knowledge_mcp","kind":["lib"]},{"name":"hbs_knowledge_mcp","kind":["bin"]}]
[gate] Architecture: 10 workspace modules; R1 and dependency directions PASS

[external]
hbs_knowledge_mcp -> hbs_catalog: [{"kind":null,"target":null}]
hbs_knowledge_mcp -> hbs_debug: [{"kind":null,"target":null}]
hbs_knowledge_mcp -> hbs_doc: [{"kind":null,"target":null}]
hbs_knowledge_mcp -> hbs_plan: [{"kind":null,"target":null}]
hbs_knowledge_mcp -> hbs_rpc: [{"kind":null,"target":null}]
hbs_knowledge_mcp -> serde_json: [{"kind":null,"target":null}]
knowledge targets: [{"name":"hbs_knowledge_mcp","kind":["lib"]},{"name":"hbs_knowledge_mcp","kind":["bin"]}]
[gate] Architecture: 10 workspace modules; R1 and dependency directions PASS

[knowledge-hilbench]
hbs_knowledge_mcp -> hbs_hilbench: [{"kind":null,"target":null}]
knowledge targets: [{"name":"hbs_knowledge_mcp","kind":["lib"]},{"name":"hbs_knowledge_mcp","kind":["bin"]}]
[gate] FAIL [dependencies]: Dependency direction: hbs_knowledge_mcp -> hbs_hilbench is not allowed (overview section 5).

[knowledge-agent]
hbs_knowledge_mcp -> hbs_agent: [{"kind":null,"target":null}]
knowledge targets: [{"name":"hbs_knowledge_mcp","kind":["lib"]},{"name":"hbs_knowledge_mcp","kind":["bin"]}]
[gate] FAIL [dependencies]: Dependency direction: hbs_knowledge_mcp -> hbs_agent is not allowed (overview section 5).

[knowledge-project]
hbs_knowledge_mcp -> hbs_project: [{"kind":null,"target":null}]
knowledge targets: [{"name":"hbs_knowledge_mcp","kind":["lib"]},{"name":"hbs_knowledge_mcp","kind":["bin"]}]
[gate] FAIL [dependencies]: Dependency direction: hbs_knowledge_mcp -> hbs_project is not allowed (overview section 5).

[catalog-knowledge]
hbs_catalog -> hbs_knowledge_mcp: [{"kind":null,"target":null}]
knowledge targets: [{"name":"hbs_knowledge_mcp","kind":["lib"]},{"name":"hbs_knowledge_mcp","kind":["bin"]}]
[gate] FAIL [dependencies]: Dependency direction: hbs_catalog -> hbs_knowledge_mcp is not allowed (overview section 5).

[rpc-knowledge]
hbs_rpc -> hbs_knowledge_mcp: [{"kind":null,"target":null}]
knowledge targets: [{"name":"hbs_knowledge_mcp","kind":["lib"]},{"name":"hbs_knowledge_mcp","kind":["bin"]}]
[gate] FAIL [dependencies]: Dependency direction: hbs_rpc -> hbs_knowledge_mcp is not allowed (overview section 5).

[hilbench-knowledge]
hbs_hilbench -> hbs_knowledge_mcp: [{"kind":null,"target":null}]
knowledge targets: [{"name":"hbs_knowledge_mcp","kind":["lib"]},{"name":"hbs_knowledge_mcp","kind":["bin"]}]
[gate] FAIL [dependencies]: Dependency direction: hbs_hilbench -> hbs_knowledge_mcp is not allowed (overview section 5).

[knowledge-double]
resolve.nodes[].deps omits the bin-only double; declaration: {"name":"hbs_hilbench_double","kind":null}
knowledge targets: [{"name":"hbs_knowledge_mcp","kind":["lib"]},{"name":"hbs_knowledge_mcp","kind":["bin"]}]
[gate] FAIL [dependencies]: Dev-only rule 3: hbs_knowledge_mcp -> hbs_hilbench_double is forbidden for every dependency kind (normal, dev, build).

[double-knowledge-dev]
hbs_hilbench_double -> hbs_knowledge_mcp: [{"kind":"dev","target":null}]
knowledge targets: [{"name":"hbs_knowledge_mcp","kind":["lib"]},{"name":"hbs_knowledge_mcp","kind":["bin"]}]
[gate] FAIL [dependencies]: Dev-only rule 2: hbs_hilbench_double -> hbs_knowledge_mcp is not an allowed workspace dev dependency.

[agent-knowledge]
hbs_agent -> hbs_knowledge_mcp: [{"kind":null,"target":null}]
knowledge targets: [{"name":"hbs_knowledge_mcp","kind":["lib"]},{"name":"hbs_knowledge_mcp","kind":["bin"]}]
[gate] Architecture: 10 workspace modules; R1 and dependency directions PASS

[project-knowledge]
hbs_project -> hbs_knowledge_mcp: [{"kind":null,"target":null}]
knowledge targets: [{"name":"hbs_knowledge_mcp","kind":["lib"]},{"name":"hbs_knowledge_mcp","kind":["bin"]}]
[gate] Architecture: 10 workspace modules; R1 and dependency directions PASS
```

### 회귀 스크립트의 기존 실패와 완료 결과

고치기 전 기준 트리는 T039 리뷰 기록대로 `forbidden-license` 준비에서 기존 `[dependencies]`와 새 표가 충돌해 멈춘다. 같은 원본 rpc 매니페스트에 종전 `Add-RpcFixture`의 추가 내용을 적용하고 `cargo generate-lockfile --offline`으로 아래 오류와 0이 아닌 종료 코드를 재현한 뒤 원래 바이트로 복원했다. 종전 스크립트의 앞 일곱 사례 전체를 다시 실행한 것은 아니다.

```text
error: duplicate key
  --> crates\hbs_rpc\Cargo.toml:25:2
   |
25 | [dependencies]
   |  ^^^^^^^^^^^^
```

새 회귀 스크립트의 출력 그대로:

```text
[test-gate] PASS missing-brief (exit=1)
[test-gate] PASS invalid-tree (exit=1)
[test-gate] PASS empty-protected-section (exit=1)
[test-gate] PASS gnu-host (exit=1)
[test-gate] PASS outside-path (exit=1)
[test-gate] PASS protected-path (exit=1)
[test-gate] PASS pure-external (exit=1)
[test-gate] PASS forbidden-license (exit=1)
[test-gate] PASS private-forbidden-license (exit=1)
[test-gate] PASS private-unlicensed (exit=1)
[test-gate] PASS private-allowed-license (exit=0)
[test-gate] PASS private-transitive-license (exit=1)
[test-gate] PASS production-unwrap (exit=1)
[test-gate] PASS crlf-source (exit=1)
[test-gate] PASS test-unwrap (exit=0)
[test-gate] PASS baseline (exit=0)
[test-gate] PASS all 16 cases; original source and lock bytes restored
```

`exit=1`은 해당 실패 단계·이유를 기대한 음성 사례가 통과했다는 뜻이다. 성공 사례 3개(private-allowed-license, test-unwrap, baseline)는 실제 전체 gate 종료 코드 0이다. positive fixture 지시서는 각각 원래 허용 범위에 `Cargo.toml`, `Cargo.lock`, `crates/hbs_rpc/Cargo.toml` 또는 `crates/hbs_doc/src/lib.rs`만 더한다. 외부 경로·보호 경로 실패 사례와 baseline은 원본 지시서를 사용하므로 실제 작업 범위 검사를 약화하지 않는다.

### 범위와 복원

구조 탐침 직후 `git status --short`:

```text
 M tools/gate.ps1
 M tools/test-gate.ps1
```

정적 확인 출력:

```text
[T042] PASS: only the approved gate rows/comments changed; 16 regression case expectations unchanged; ASCII/LF; scripts parse; exact positive-fixture scope
```

gate의 전체 diff:

```diff
diff --git a/tools/gate.ps1 b/tools/gate.ps1
index 8b851a6..f5b5519 100644
--- a/tools/gate.ps1
+++ b/tools/gate.ps1
@@ -124,10 +124,13 @@ function Check-Architecture($Metadata) {
         hbs_doc = @(); hbs_catalog = @()
         hbs_plan = @('hbs_doc', 'hbs_catalog'); hbs_debug = @('hbs_plan', 'hbs_doc', 'hbs_catalog')
         hbs_rpc = $pure
-        hbs_hilbench = $pure + @('hbs_rpc'); hbs_agent = $pure + @('hbs_rpc')
+        hbs_hilbench = $pure + @('hbs_rpc'); hbs_agent = $pure + @('hbs_rpc', 'hbs_knowledge_mcp')
+        # Read-only knowledge IO: GPUI remains forbidden, including after
+        # the GPUI integration task enables it for model/UI layers only.
+        hbs_knowledge_mcp = $pure + @('hbs_rpc')
         # Model: all pure and IO modules. R2 still forbids GPUI here until
         # the GPUI integration task enables it for model/UI layers only.
-        hbs_project = $pure + @('hbs_rpc', 'hbs_hilbench', 'hbs_agent')
+        hbs_project = $pure + @('hbs_rpc', 'hbs_hilbench', 'hbs_agent', 'hbs_knowledge_mcp')
     }
     $packages = @{}
     foreach ($package in $Metadata.packages) { $packages[$package.id] = $package }
```

`git diff --check` 통과. 커밋 이후 전체 회귀 전후의 `git status --porcelain`은 빈 출력이다. 매니페스트·lock·제품 소스는 원본과 같다. `target/review-probe`의 빈 폴더와 `target/gate-tests`는 필요한 보고 근거를 옮긴 후 제거했다. `target/T042/`에는 커밋하지 않는 이 작업의 검증 스크립트와 기록만 남겼으며 임시 패키지 매니페스트·소스는 제거했다.

커밋의 파일 목록:

```text
tools/gate.ps1
tools/test-gate.ps1
```

## 설계 결정과 이유

- 새 모듈은 IO 분류 표에만 추가했다. 기존 방향 검사와 개발 전용 검사가 그대로 작동하며 외부 일반 의존 금지 R1의 대상인 순수 계층에는 넣지 않았다. gpui 예외도 추가하지 않았다.
- 의존 fixture는 기존 일반 의존 표의 바로 다음 줄에 항목을 넣는다. 파일 끝에 넣으면 뒤의 target/dev/lints 표에 속할 수 있으므로 표의 경계를 명시적으로 선택했다. `hbs_doc`에는 현재 일반 의존 표가 없지만 같은 준비 함수를 사용해 추후 표가 생겨도 중복 생성하지 않는다.
- `Set-ExternalLicense`는 fixture 매니페스트 전체를 매번 새로 쓰므로 transitive 의존 추가 직전에는 `[dependencies]`가 없음을 확인했다. 그 경로에는 중복 표 문제가 없으며 바꾸지 않았다. `Exclude-ExternalFixture`는 이미 있는 `[workspace]` 안에 exclude 항목을 넣고, 기존 exclude가 있으면 명시적으로 오류를 내므로 같은 문제가 없다.
- 성공 사례의 임시 지시서는 test-gate 내부의 알려진 fixture 변경만 승인한다. 기존의 성공 기대를 마지막 paths 단계까지 유지하기 위한 준비 코드이며, 실제 gate 정책이나 실제 지시서에는 변경이 없다.

## gate 출력

임시 변경 없는 실제 작업 트리에서 테스트 437개가 통과했다. 마지막 요약부(종료 코드 0):

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-975607aa5c3b4e639a11039a47bfd8c1.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

회귀의 마지막 baseline(원본 지시서 사용, 종료 코드 0):

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-ee0bdb6eba904535919499dacf6f5579.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

없음.

## 지시서와 다른 점, 남은 것

없음. 실제 지식 통로 패키지는 T043의 범위이므로 만들지 않았다. 의존 방향 탐침은 구조 검사 함수 자체에 실제 metadata를 넣었고, 전체 gate 및 16개 회귀는 별도로 끝까지 실행했다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

커밋한 의존성·lock 변경과 외부에서 가져온 코드는 없음. 임시 변경은 모두 복원했다.

## "연동 미검증"으로 둔 가정

없음. hilbench 동작·계약을 새로 정의하지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T042 r1: D:\hbstudio-wt\coord\tasks\T042-gate-knowledge-row\brief.md를 읽고 수행
