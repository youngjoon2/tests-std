# T039 r1 보고
- Instruction-Rev: 9
- task: T039-gate-project-row | round: 1 | status: done
- branch: task/T039-gate-project-row | commit: 56880c5932a1e6ceaa753019d2fe17c8197662b2 | gate: PASS

## 변경 요약

- `tools/gate.ps1`의 `Check-Architecture` 허용 표에 모델 계층 `hbs_project` 행과 주석만 추가했다. 순수 4개와 IO 3개 모듈에 의존할 수 있다. R2는 그대로이며 주석에 gpui 도입 작업에서 모델·UI에만 허용할 것을 적었다.
- `docs/architecture/overview.md` 5장의 그림, R2 표와 보충을 맞췄다. 모델의 하위 계층 의존과 역방향 금지, 현재 gpui 금지와 UI 미분류 상태를 명시했다.
- 지시서의 기준 `383aeb410d6bea633a0fe718c17e7aa5ac36fd98`에서 작업 브랜치를 만들었다. 커밋에는 위 두 파일만 있다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | `allowed`: 임시 `hbs_project` 라이브러리에 순수·IO 7개 모두 일반 의존으로 선언했다. `external`: 같은 트리에 기존 lock의 `serde_json = "=1.0.154"` 일반 의존을 더했다. 두 경우 모두 구조·라이선스 검사를 통과하고 임시 매니페스트·lock 때문에 마지막 paths 단계에서 거절됐다. 이 거절을 전체 gate PASS로 계산하지 않았다. |
| 2.1 | `pure-upward`: 의존을 비운 임시 모델에 `hbs_doc`이 일반 의존하자 `Dependency direction: hbs_doc -> hbs_project`로 거절됐다. |
| 2.2 | `io-upward`: 의존을 비운 임시 모델에 `hbs_rpc`이 일반 의존하자 `Dependency direction: hbs_rpc -> hbs_project`로 거절됐다. |
| 2.3 | `model-double`: 임시 모델이 bin 전용 대역에 일반 의존하자 개발 전용 규칙 3으로 거절됐다. Cargo가 resolve 간선을 생략하더라도 기존 선언 검사가 잡았다. |
| 2.4 | `double-model-dev`: 대역에 임시 모델의 dev 의존을 더하자 개발 전용 규칙 2로 거절됐다. |
| 3 | `ui`: 의존 없는 임시 라이브러리 이름을 `hbs_ui`로 두자 `Unclassified workspace module 'hbs_ui'`로 거절됐다. |
| 4 | gate에서 추가한 행·주석 3줄을 제거한 전체 문자열이 기준 커밋과 동일함을 확인했다. 기존 허용 목록·R1·R2·개발 전용 규칙 1~4와 나머지 단계가 모두 그대로다. 임시 변경 복원 후 전체 gate PASS. |
| 5 | 아래에 임시 매니페스트 변경, 실행 명령, 실제 metadata 의존 종류와 gate 출력을 첨부했다. 각 사례의 finally에서 원본 바이트 복원 및 동일성 검사를 했다. |
| 6 | 문서 5장의 그림은 `hbs_project → IO 계층 전체, 순수 계층 전체`를 표시한다. R2 표와 보충은 gpui 도입 전 금지 및 도입 후 모델·UI 한정 허용을 일치시켰다. 5장 밖의 문자열은 기준 커밋과 동일하다. |
| 7 | 커밋 파일 목록과 최종 상태는 아래와 같다. 매니페스트·lock·제품 코드는 커밋하지 않았다. |

### 임시 변경과 실행 명령

모든 사례는 PowerShell에서 직접 순차 실행했다. 임시 패키지와 검증 스크립트·metadata·diff·로그는 `target/T039/` 아래에만 생성했다. 임시 라이브러리의 `src/lib.rs`는 `// Synthetic model-layer dependency probe.` 한 줄이다. 루트 members에 `"target/T039/probe-package"` 한 줄을 추가했다.

공통 임시 매니페스트:

```toml
[package]
name = "hbs_project"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
publish.workspace = true
```

`allowed`의 일반 의존:

```toml
[dependencies]
hbs_doc = { path = "../../../crates/hbs_doc" }
hbs_catalog = { path = "../../../crates/hbs_catalog" }
hbs_plan = { path = "../../../crates/hbs_plan" }
hbs_debug = { path = "../../../crates/hbs_debug" }
hbs_rpc = { path = "../../../crates/hbs_rpc" }
hbs_hilbench = { path = "../../../crates/hbs_hilbench" }
hbs_agent = { path = "../../../crates/hbs_agent" }
```

| 사례 | 임시 변경 |
|---|---|
| `allowed` | 위 7개 일반 의존을 사용 |
| `external` | 위 일반 의존에 `serde_json = "=1.0.154"` 추가 |
| `pure-upward` | 모델 의존을 비우고 `crates/hbs_doc/Cargo.toml`의 새 `[dependencies]`에 `hbs_project = { path = "../../target/T039/probe-package" }` 추가 |
| `io-upward` | 모델 의존을 비우고 `crates/hbs_rpc/Cargo.toml`의 기존 `[dependencies]`에 같은 `hbs_project` 의존 추가 |
| `model-double` | 모델의 유일한 일반 의존을 `hbs_hilbench_double = { path = "../../../crates/hbs_hilbench_double" }`로 설정 |
| `double-model-dev` | 모델 의존을 비우고 `crates/hbs_hilbench_double/Cargo.toml`의 기존 `[dev-dependencies]`에 `hbs_project = { path = "../../target/T039/probe-package" }` 추가 |
| `ui` | 모델 의존을 비우고 공통 매니페스트의 이름을 `hbs_ui`로 변경 |

각 경우의 lock은 아래 offline metadata 명령으로 준비했다. 기존 외부 의존 버전을 바꾸거나 새 외부 패키지를 내려받지 않았다. gate는 원본 지시서와 기존 `--locked`를 사용했다.

실제 실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File target\T039\probe.ps1 -Case allowed -Brief D:\hbstudio-wt\coord\tasks\T039-gate-project-row\brief.md
foreach ($probeCase in @('external', 'pure-upward', 'io-upward', 'model-double', 'double-model-dev', 'ui')) {
    powershell -NoProfile -ExecutionPolicy Bypass -File target\T039\probe.ps1 -Case $probeCase -Brief D:\hbstudio-wt\coord\tasks\T039-gate-project-row\brief.md
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
```

각 사례 내부의 핵심 명령:

```powershell
cargo metadata --offline --format-version 1 --all-features
git diff -- Cargo.toml Cargo.lock crates/hbs_doc/Cargo.toml crates/hbs_rpc/Cargo.toml crates/hbs_hilbench_double/Cargo.toml
powershell -NoProfile -ExecutionPolicy Bypass -File tools/gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T039-gate-project-row\brief.md
# finally: restore original bytes, compare them, remove the two generated fixture files.
git status --short
```

각 probe는 gate의 예상 종료 코드 1과 해당 단계·규칙 메시지를 확인한 뒤 종료 코드 0으로 끝났다. 허용 사례 두 개는 구조 검사 PASS 뒤 paths FAIL, 금지 사례 다섯 개는 dependencies FAIL이다.

### Cargo 의존 종류 실측

이 PC의 실제 `cargo metadata`에서 `resolve.nodes[].deps[].dep_kinds`를 추출했다. 일반 의존의 kind는 `null`, dev 의존은 `"dev"`로 나왔다.

**allowed**

```text
hbs_project -> hbs_agent: [{"kind":null,"target":null}]
hbs_project -> hbs_catalog: [{"kind":null,"target":null}]
hbs_project -> hbs_debug: [{"kind":null,"target":null}]
hbs_project -> hbs_doc: [{"kind":null,"target":null}]
hbs_project -> hbs_hilbench: [{"kind":null,"target":null}]
hbs_project -> hbs_plan: [{"kind":null,"target":null}]
hbs_project -> hbs_rpc: [{"kind":null,"target":null}]
```

**external**

```text
hbs_project -> hbs_agent: [{"kind":null,"target":null}]
hbs_project -> hbs_catalog: [{"kind":null,"target":null}]
hbs_project -> hbs_debug: [{"kind":null,"target":null}]
hbs_project -> hbs_doc: [{"kind":null,"target":null}]
hbs_project -> hbs_hilbench: [{"kind":null,"target":null}]
hbs_project -> hbs_plan: [{"kind":null,"target":null}]
hbs_project -> hbs_rpc: [{"kind":null,"target":null}]
hbs_project -> serde_json: [{"kind":null,"target":null}]
```

**pure-upward**

```text
hbs_doc -> hbs_project: [{"kind":null,"target":null}]
```

**io-upward**

```text
hbs_rpc -> hbs_project: [{"kind":null,"target":null}]
```

**double-model-dev**

```text
hbs_hilbench_double -> hbs_project: [{"kind":"dev","target":null}]
```

`model-double`에서는 Cargo가 bin 전용 대역에 향하는 resolve 간선을 생략했다. 같은 metadata의 `packages[].dependencies` 선언에는 `{"name":"hbs_hilbench_double","kind":null}`이 남았다. gate는 기존의 실제 워크스페이스 경로 대조로 규칙 3을 적용했다.

### 범위와 복원 확인

기준 커밋과 문자열 비교로 gate의 변경이 모델 행·주석에만, 문서 변경이 5장에만 있음을 확인했다. `tools/gate.ps1`은 ASCII·LF이며 `git diff --check`도 통과했다. 전체 gate diff:

```diff
diff --git a/tools/gate.ps1 b/tools/gate.ps1
index bcd4950..8b851a6 100644
--- a/tools/gate.ps1
+++ b/tools/gate.ps1
@@ -125,6 +125,9 @@ function Check-Architecture($Metadata) {
         hbs_plan = @('hbs_doc', 'hbs_catalog'); hbs_debug = @('hbs_plan', 'hbs_doc', 'hbs_catalog')
         hbs_rpc = $pure
         hbs_hilbench = $pure + @('hbs_rpc'); hbs_agent = $pure + @('hbs_rpc')
+        # Model: all pure and IO modules. R2 still forbids GPUI here until
+        # the GPUI integration task enables it for model/UI layers only.
+        hbs_project = $pure + @('hbs_rpc', 'hbs_hilbench', 'hbs_agent')
     }
     $packages = @{}
     foreach ($package in $Metadata.packages) { $packages[$package.id] = $package }
```

각 임시 사례 복원 후 `git status --short`:

```text
 M docs/architecture/overview.md
 M tools/gate.ps1
```

최종 `git diff --exit-code -- Cargo.toml Cargo.lock crates`는 출력 없이 종료 코드 0이었다. 커밋 파일 목록:

```text
docs/architecture/overview.md
tools/gate.ps1
```

커밋 후 `git status --short`는 출력 없이 종료 코드 0이다. 커밋하지 않는 검증 스크립트·로그는 `target/T039/`에 남겼으며 임시 패키지의 매니페스트와 소스는 제거했다.

## 설계 결정과 이유

- 기존 이름 기반 분류 표에 `hbs_project = $pure + @('hbs_rpc', 'hbs_hilbench', 'hbs_agent')`만 추가했다. 방향 규칙은 하위 7개 전부를 허용하되 실제 의존 필요성은 매니페스트·지시서(R5)가 정한다.
- 순수·IO 모듈의 허용 표를 바꾸지 않아 모델로 향하는 역방향은 기존 방향 검사로 거절한다. 모델도 기존 개발 전용 규칙과 R2 검사를 받는다.
- 모델은 `$pure`에 넣지 않으므로 R1의 외부 일반 의존 금지가 적용되지 않는다. 외부 의존은 기존 라이선스·출처 검사를 그대로 받는다.
- UI 행이나 gpui 허용 분기를 추가하지 않았다. gpui 도입 작업의 책임과 현재 상태를 코드 주석·문서에 명시했다.

## gate 출력

실제 임시 트리에서의 해당 출력:

**allowed**

```text
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] FAIL [paths]: Outside allowed paths: Cargo.lock
Protected path not authorized by brief: Cargo.lock
Outside allowed paths: Cargo.toml
Protected path not authorized by brief: Cargo.toml
```

**external**

```text
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] FAIL [paths]: Outside allowed paths: Cargo.lock
Protected path not authorized by brief: Cargo.lock
Outside allowed paths: Cargo.toml
Protected path not authorized by brief: Cargo.toml
```

**pure-upward**

```text
[gate] FAIL [dependencies]: Dependency direction: hbs_doc -> hbs_project is not allowed (overview section 5).
```

**io-upward**

```text
[gate] FAIL [dependencies]: Dependency direction: hbs_rpc -> hbs_project is not allowed (overview section 5).
```

**model-double**

```text
[gate] FAIL [dependencies]: Dev-only rule 3: hbs_project -> hbs_hilbench_double is forbidden for every dependency kind (normal, dev, build).
```

**double-model-dev**

```text
[gate] FAIL [dependencies]: Dev-only rule 2: hbs_hilbench_double -> hbs_project is not an allowed workspace dev dependency.
```

**ui**

```text
[gate] FAIL [dependencies]: Unclassified workspace module 'hbs_ui'; approve its layer in the gate policy.
```

최종 복원 후 실행(종료 코드 0):

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T039-gate-project-row\brief.md
```

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-adc29dbdac7f49c3918755398696bdbe.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

별도 `tools/test-gate.ps1`은 실행하지 않았다. 기존 스크립트는 `ops/env.ps1`과 `crates/hbs_doc/src/lib.rs`도 임시 변경하므로, 이번 지시서가 허용한 임시 패키지·매니페스트·lock 변경 범위 밖이다. 이 작업은 지시서가 지정한 실제 임시 트리 7개와 복원 후 전체 gate로 검증했다.

## 접점

없음.

## 지시서와 다른 점, 남은 것

없음. 지시서의 수용 기준을 모두 확인했다. 범용 gate 회귀 스크립트의 미실행 사유는 위에 명시했다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

커밋한 의존성·lock 변경과 가져온 외부 코드는 없음. 임시 외부 의존 시험은 기존 lock의 `serde_json 1.0.154`를 사용했고 원래 매니페스트·lock 바이트를 모두 복원했다.

## "연동 미검증"으로 둔 가정

없음. hilbench 동작·계약을 새로 정의하지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T039 r1: D:\hbstudio-wt\coord\tasks\T039-gate-project-row\brief.md를 읽고 수행
