# T025 r1 보고
- Instruction-Rev: 8
- task: T025-gate-devonly | round: 1 | status: done
- branch: task/T025-gate-devonly | commit: 8a7f27fd4b0b38967298553dcda5670a4e704c74 | gate: PASS

## 변경 요약

- `tools/gate.ps1`의 `Check-Architecture`에 이름이 정확히 `hbs_hilbench_double`인 개발 전용 패키지의 분류와 네 의존 규칙을 추가했다. 위반 메시지는 규칙 번호, 출발·대상 패키지와 의존 종류를 보여 준다.
- `docs/architecture/overview.md` 5장에 제품 계층 밖의 개발 전용 패키지, 네 규칙과 이유, R3의 대역 fixture 예외를 적었다.
- 기준 커밋은 지시서의 `ceb4450e7af2a9d55a5610af0ea6b3b2cd5cdd0f`다. 커밋한 파일은 위 두 파일뿐이다. 대역 패키지 구현은 포함하지 않는다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | `allowed`: 실제 bin 전용 임시 패키지의 dev 의존에 `hbs_hilbench`, `hbs_catalog`만 두었다. 구조 검사와 라이선스·출처 검사는 통과했고, 임시 매니페스트·lock 변경 때문에 마지막 paths 단계에서 예상대로 거절됐다. |
| 2.1 | `internal-normal`: 기존 dev 의존에 더해 `hbs_hilbench` 일반 의존을 선언했다. Cargo는 같은 대상의 kind를 `null`과 `dev`로 함께 반환했고, gate는 규칙 1로 거절했다. |
| 2.2 | `disallowed-dev`: dev 의존에 `hbs_doc`을 추가하자 규칙 2로 거절했다. |
| 2.3 | `incoming-dev`: 의존 순환이 없는 `hbs_agent`에 대역의 dev 의존을 추가했다. Cargo는 bin 전용 대역으로 향하는 간선을 resolve 그래프에서 생략했지만 매니페스트 의존 선언에는 남겼다. gate는 실제 워크스페이스 대역 경로와 선언을 대조해 규칙 3으로 거절했다. |
| 2.4 | `external-normal`: 이미 lock에 있는 `serde_json = "=1.0.154"` 일반 의존을 추가하자 규칙 4로 거절했다. |
| 3 | `unclassified`: 같은 임시 패키지 이름을 `hbs_unclassified_probe`로 바꾸자 기존 `Unclassified workspace module` 메시지로 거절했다. |
| 4 | 아래 gate diff와 별도 문자열 비교로 기존 제품 허용 표·R1·R2 검사 코드가 그대로임을 확인했다. 임시 변경을 모두 복원한 뒤 원본 지시서로 전체 gate가 PASS했다. |
| 5 | 아래에 임시 변경, 실제 실행 명령, Cargo 의존 종류 발췌, gate 출력과 복원 후 상태를 적었다. 각 사례의 `finally`에서 원본 바이트를 복원하고 동일성을 확인했다. |
| 6 | 5장 본문은 그림이 제품 계층에 관한 것임을 밝히고, 개발 전용 네 규칙과 해석 코드 재사용·제품의 대역 의존을 막는 이유를 적었다. R3 표와 보충 모두 제품 모듈에 적용하며 대역 fixture 문자열은 예외임을 명시한다. |
| 7 | `git show --name-only`의 변경 파일은 `docs/architecture/overview.md`, `tools/gate.ps1`뿐이며, 커밋 후 `git status --short` 출력이 없다. |

추가로 `internal-build`는 규칙 1, `external-build`는 규칙 4로 거절됨을 확인했다. `incoming-normal`, `incoming-build`도 규칙 3으로 거절됐다. `external-dev`는 구조 검사와 공통 라이선스·출처 검사를 통과했다. 총 11개 실제 임시 트리를 순차 검증했다.

### 임시 변경과 명령

모든 실행은 자기 worktree 안에서 했으며 cargo를 동시에 실행하지 않았다. 검증 스크립트·metadata·diff·로그는 커밋하지 않는 `target/T025/`에 두었다. 임시 패키지는 `target/T025/probe-package/`이고 루트 members에 이 경로를 한 줄 추가했다. 공통 소스는 `src/main.rs`의 `fn main() {}` 한 줄뿐이다. 새 외부 패키지는 내려받지 않았다.

공통 임시 매니페스트:

```toml
[package]
name = "hbs_hilbench_double"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
publish.workspace = true

[dev-dependencies]
hbs_hilbench = { path = "../../../crates/hbs_hilbench" }
hbs_catalog = { path = "../../../crates/hbs_catalog" }
```

| 경우 | 공통 매니페스트에 대한 임시 변경 |
|---|---|
| `allowed` | 없음 |
| `internal-normal` | `[dependencies]`에 `hbs_hilbench = { path = "../../../crates/hbs_hilbench" }` 추가 |
| `disallowed-dev` | `[dev-dependencies]`에 `hbs_doc = { path = "../../../crates/hbs_doc" }` 추가 |
| `incoming-dev` | `crates/hbs_agent/Cargo.toml`의 새 `[dev-dependencies]`에 `hbs_hilbench_double = { path = "../../target/T025/probe-package" }` 추가 |
| `incoming-normal` | 같은 의존을 `hbs_agent`의 기존 `[dependencies]`에 추가 |
| `incoming-build` | 같은 의존을 `hbs_agent`의 새 `[build-dependencies]`에 추가 |
| `external-normal` | `[dependencies]`에 `serde_json = "=1.0.154"` 추가 |
| `unclassified` | 패키지 이름만 `hbs_unclassified_probe`로 변경 |
| `internal-build` | `[build-dependencies]`에 `hbs_hilbench = { path = "../../../crates/hbs_hilbench" }` 추가 |
| `external-build` | `[build-dependencies]`에 `serde_json = "=1.0.154"` 추가 |
| `external-dev` | `[dev-dependencies]`에 `serde_json = "=1.0.154"` 추가 |

각 사례의 lock에는 임시 패키지와 해당 의존 목록이 반영됐다. `incoming-*`는 `hbs_agent` 의존 목록도 바뀌었다. 실행 종료 시 루트 매니페스트·lock·`hbs_agent` 매니페스트를 원본 바이트로 복원하고, 생성한 임시 패키지의 매니페스트와 소스를 제거했다.

실제 호출:

```powershell
.\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File target\T025\probe.ps1 -Case allowed -Brief D:\hbstudio-wt\coord\tasks\T025-gate-devonly\brief.md
powershell -NoProfile -ExecutionPolicy Bypass -File target\T025\probe.ps1 -Case internal-normal -Brief D:\hbstudio-wt\coord\tasks\T025-gate-devonly\brief.md
foreach ($probeCase in @('disallowed-dev', 'incoming-dev', 'external-normal', 'unclassified', 'internal-build', 'external-build', 'external-dev')) {
    powershell -NoProfile -ExecutionPolicy Bypass -File target\T025\probe.ps1 -Case $probeCase -Brief D:\hbstudio-wt\coord\tasks\T025-gate-devonly\brief.md
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
# After fixing the bin-only dependency declaration check:
foreach ($probeCase in @('incoming-dev', 'incoming-normal', 'incoming-build', 'external-normal', 'unclassified', 'internal-build', 'external-build', 'external-dev')) {
    powershell -NoProfile -ExecutionPolicy Bypass -File target\T025\probe.ps1 -Case $probeCase -Brief D:\hbstudio-wt\coord\tasks\T025-gate-devonly\brief.md
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
```

각 검증 스크립트에서 실행한 핵심 명령:

```powershell
cargo metadata --offline --format-version 1 --all-features
git diff -- Cargo.toml Cargo.lock crates/hbs_agent/Cargo.toml
powershell -NoProfile -ExecutionPolicy Bypass -File tools/gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T025-gate-devonly\brief.md
# finally: restore original bytes and remove the two generated fixture files.
git status --short
```

metadata 실행만 임시 lock을 갱신하며, gate는 기존 `--locked`를 그대로 사용한다. 지시서와 gate의 다른 단계는 검증을 위해 바꾸지 않았다. 첫 반복은 `incoming-dev`에서 예상했던 dependencies 거절 대신 paths 거절이 나와 검증 스크립트가 종료 코드 1로 중단했다. 이를 발견해 선언 검사로 수정한 뒤 재실행했다. 최종 11개 사례의 전체 gate 종료 코드는 모두 1이며, 검증 스크립트는 예상한 단계와 메시지를 확인해 모두 종료 코드 0으로 끝났다. 허용 사례의 paths 거절을 전체 gate PASS로 계산하지 않았다.

선언 검사 보완 전에 실행한 `allowed`, `internal-normal`, `disallowed-dev`는 저장된 실제 metadata를 최종 gate의 `Check-Architecture`에 다시 입력해 각각 통과·규칙 1·규칙 2 결과가 같음을 확인했다. 최종 파일의 PowerShell AST에서 해당 함수만 읽어 정의한 뒤 호출했으며, metadata를 새로 만들거나 수정하지 않았다.

### Cargo 의존 종류 실측

이 PC의 `cargo metadata`가 반환한 `resolve.nodes[].deps[].dep_kinds` 발췌다. 아래 JSON은 대상 노드의 해당 의존 배열을 그대로 옮겼다.

`allowed: hbs_hilbench_double -> hbs_catalog`:

```json
[{"kind":"dev","target":null}]
```

`allowed: hbs_hilbench_double -> hbs_hilbench`:

```json
[{"kind":"dev","target":null}]
```

`internal-normal: hbs_hilbench_double -> hbs_hilbench`:

```json
[{"kind":null,"target":null},{"kind":"dev","target":null}]
```

`internal-build: hbs_hilbench_double -> hbs_hilbench`:

```json
[{"kind":"dev","target":null},{"kind":"build","target":null}]
```

`external-normal: hbs_hilbench_double -> hbs_hilbench`:

```json
[{"kind":"dev","target":null}]
```

`external-normal: hbs_hilbench_double -> serde_json`:

```json
[{"kind":null,"target":null}]
```

`external-build: hbs_hilbench_double -> hbs_hilbench`:

```json
[{"kind":"dev","target":null}]
```

`external-build: hbs_hilbench_double -> serde_json`:

```json
[{"kind":"build","target":null}]
```

`external-dev: hbs_hilbench_double -> hbs_hilbench`:

```json
[{"kind":"dev","target":null}]
```

`external-dev: hbs_hilbench_double -> serde_json`:

```json
[{"kind":"dev","target":null}]
```

`incoming-dev`에서 Cargo가 출력한 경고의 핵심은 ``ignoring invalid dependency `hbs_hilbench_double` which is missing a lib target``이었다. `hbs_agent`의 resolve node에는 `hbs_rpc`만 남았다. 반면 같은 metadata의 `packages[].dependencies`에는 `name: "hbs_hilbench_double"`, `kind: "dev"`, `path: <대역 디렉터리>`가 있었다. 이 실제 선언 경로를 workspace member인 대역의 `manifest_path` 디렉터리와 대조해 규칙 3을 검사한다. 실제 경로 값은 위 상대 경로 표로 표시했다.

### 범위와 복원 확인

기준 커밋과 비교해 `Check-Architecture`를 제외한 gate 전체, 기존 제품 `$allowed` 표, R1·기존 의존 방향·R2 검사 블록, 문서 5장 밖 내용을 각각 문자열로 비교했다. 모두 동일했다. `tools/gate.ps1`은 ASCII이며 CR 바이트가 없다. `git diff --check`도 통과했다.

gate의 전체 diff:

```diff
diff --git a/tools/gate.ps1 b/tools/gate.ps1
index 3a496a0..ae26f75 100644
--- a/tools/gate.ps1
+++ b/tools/gate.ps1
@@ -118,6 +118,8 @@ function Check-SourceFormat {
 
 function Check-Architecture($Metadata) {
     $pure = @('hbs_doc', 'hbs_catalog', 'hbs_plan', 'hbs_debug')
+    $devOnly = 'hbs_hilbench_double'
+    $devAllowed = @('hbs_hilbench', 'hbs_catalog')
     $allowed = @{
         hbs_doc = @(); hbs_catalog = @()
         hbs_plan = @('hbs_doc', 'hbs_catalog'); hbs_debug = @('hbs_plan', 'hbs_doc', 'hbs_catalog')
@@ -126,21 +128,57 @@ function Check-Architecture($Metadata) {
     }
     $packages = @{}
     foreach ($package in $Metadata.packages) { $packages[$package.id] = $package }
+    $devOnlyPaths = @(
+        foreach ($id in $Metadata.workspace_members) {
+            if ($packages[$id].name -ceq $devOnly) {
+                [IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($packages[$id].manifest_path))
+            }
+        }
+    )
     $nodes = @{}
     foreach ($node in $Metadata.resolve.nodes) { $nodes[$node.id] = $node }
     foreach ($id in $Metadata.workspace_members) {
         $package = $packages[$id]
-        if (-not $allowed.ContainsKey($package.name)) {
+        if (-not $allowed.ContainsKey($package.name) -and $package.name -cne $devOnly) {
             throw "Unclassified workspace module '$($package.name)'; approve its layer in the gate policy."
         }
         $manifest = [IO.Path]::GetFullPath($package.manifest_path)
         if (-not $manifest.StartsWith($script:TreeRoot + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
             throw "Workspace member is outside the inspected tree: $manifest"
         }
+        # Cargo omits dependencies on bin-only packages from resolve.nodes[].deps.
+        # Check declarations too, matching the actual workspace package path.
+        foreach ($declaration in $package.dependencies) {
+            if ($declaration.name -cne $devOnly -or -not $declaration.PSObject.Properties['path']) { continue }
+            $path = [IO.Path]::GetFullPath($declaration.path).TrimEnd('\', '/')
+            if ($devOnlyPaths -contains $path) {
+                throw "Dev-only rule 3: $($package.name) -> $($declaration.name) is forbidden for every dependency kind (normal, dev, build)."
+            }
+        }
         foreach ($dependency in $nodes[$id].deps) {
             $normal = @($dependency.dep_kinds | Where-Object { $null -eq $_.kind }).Count -gt 0
             $target = $packages[$dependency.pkg]
             $internal = $Metadata.workspace_members -contains $dependency.pkg
+            if ($internal -and $target.name -ceq $devOnly) {
+                throw "Dev-only rule 3: $($package.name) -> $($target.name) is forbidden for every dependency kind (normal, dev, build)."
+            }
+            if ($package.name -ceq $devOnly) {
+                foreach ($depKind in $dependency.dep_kinds) {
+                    $kind = $depKind.kind
+                    if ($null -eq $kind) { $kind = 'normal' }
+                    if ($internal) {
+                        if ($kind -ne 'dev') {
+                            throw "Dev-only rule 1: $($package.name) -> $($target.name) has a forbidden workspace $kind dependency."
+                        }
+                        if ($devAllowed -cnotcontains $target.name) {
+                            throw "Dev-only rule 2: $($package.name) -> $($target.name) is not an allowed workspace dev dependency."
+                        }
+                    } elseif ($kind -ne 'dev') {
+                        throw "Dev-only rule 4: $($package.name) -> $($target.name) has a forbidden external $kind dependency."
+                    }
+                }
+                continue
+            }
             if ($normal -and $pure -contains $package.name -and -not $internal) {
                 throw "R1: pure module $($package.name) has an external normal dependency: $($target.name) ($($target.id))"
             }
```

11개 사례 모두 복원 직후 `git status --short`가 같았다:

```text
 M docs/architecture/overview.md
 M tools/gate.ps1
```

최종 복원 후 `git diff --exit-code -- Cargo.toml Cargo.lock crates`는 출력 없이 종료 코드 0이었다. 커밋 후 `git status --short`도 출력 없이 종료 코드 0이었다. `target/T025/`의 검증 스크립트와 로그만 남아 있으며 추적 파일에 임시 변경은 없다.

## 설계 결정과 이유

- 기존 제품 모듈 허용 표는 그대로 두고 정확한 패키지 이름 하나를 개발 전용으로 분류했다. 다른 이름은 기존대로 거절한다.
- 내부 여부는 기존과 같이 Cargo ID의 workspace membership으로 판별한다. 개발 전용 내부 허용 목록은 의존 별칭이 아닌 실제 대상 패키지 이름과 대조한다.
- `dep_kinds` 전체를 순회하므로 dev 의존이 함께 있어도 일반·build 의존 금지를 우회하지 못한다. 대역으로 향하는 의존은 종류와 관계없이 규칙 3으로 먼저 거절한다.
- Cargo가 무시하는 bin 전용 의존도 금지해야 하므로 metadata의 매니페스트 의존 선언을 함께 검사한다. 단순 이름 일치로 외부 동명 패키지를 오판하지 않도록 실제 워크스페이스 대역의 디렉터리 경로까지 대조한다. resolved 간선의 규칙 3 검사도 유지한다.
- 외부 dev 의존은 개발 전용 구조 검사를 통과한 뒤 기존 공통 라이선스·출처 검사를 받는다. 제품 모듈의 R1·R2 검사 동작은 그대로다.
- 별도 읽기 검토에서도 코드·문서 범위와 네 규칙, 실제 metadata에 근거한 경로 기반 선언 검사의 필요성을 확인했다.

## gate 출력

각 임시 트리에서 실제 출력된 해당 부분:

`allowed`:

```text
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] FAIL [paths]: Outside allowed paths: Cargo.lock
Protected path not authorized by brief: Cargo.lock
Outside allowed paths: Cargo.toml
Protected path not authorized by brief: Cargo.toml
```

`internal-normal`:

```text
[gate] FAIL [dependencies]: Dev-only rule 1: hbs_hilbench_double -> hbs_hilbench has a forbidden workspace normal dependency.
```

`disallowed-dev`:

```text
[gate] FAIL [dependencies]: Dev-only rule 2: hbs_hilbench_double -> hbs_doc is not an allowed workspace dev dependency.
```

`incoming-dev`:

```text
[gate] FAIL [dependencies]: Dev-only rule 3: hbs_agent -> hbs_hilbench_double is forbidden for every dependency kind (normal, dev, build).
```

`incoming-normal`:

```text
[gate] FAIL [dependencies]: Dev-only rule 3: hbs_agent -> hbs_hilbench_double is forbidden for every dependency kind (normal, dev, build).
```

`incoming-build`:

```text
[gate] FAIL [dependencies]: Dev-only rule 3: hbs_agent -> hbs_hilbench_double is forbidden for every dependency kind (normal, dev, build).
```

`external-normal`:

```text
[gate] FAIL [dependencies]: Dev-only rule 4: hbs_hilbench_double -> serde_json has a forbidden external normal dependency.
```

`unclassified`:

```text
[gate] FAIL [dependencies]: Unclassified workspace module 'hbs_unclassified_probe'; approve its layer in the gate policy.
```

`internal-build`:

```text
[gate] FAIL [dependencies]: Dev-only rule 1: hbs_hilbench_double -> hbs_hilbench has a forbidden workspace build dependency.
```

`external-build`:

```text
[gate] FAIL [dependencies]: Dev-only rule 4: hbs_hilbench_double -> serde_json has a forbidden external build dependency.
```

`external-dev`:

```text
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] FAIL [paths]: Outside allowed paths: Cargo.lock
Protected path not authorized by brief: Cargo.lock
Outside allowed paths: Cargo.toml
Protected path not authorized by brief: Cargo.toml
```

임시 변경 복원 후 최종 실행(종료 코드 0):

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T025-gate-devonly\brief.md
```

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

없음.

## 지시서와 다른 점, 남은 것

없음.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

커밋한 의존성·매니페스트·lock 변경과 가져온 외부 코드는 없음. 임시 외부 의존 시험은 기존 lock에 있는 `serde_json 1.0.154`를 사용했다. 모든 임시 매니페스트·lock 변경을 원본 바이트로 복원했다.

## "연동 미검증"으로 둔 가정

없음. hilbench 동작이나 연동 계약을 새로 정의하지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T025 r1: D:\hbstudio-wt\coord\tasks\T025-gate-devonly\brief.md를 읽고 수행
