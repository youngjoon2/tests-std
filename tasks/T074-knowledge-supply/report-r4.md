# T074 r4 보고
- Instruction-Rev: 12
- task: T074-knowledge-supply | round: 4 | status: done
- branch: task/T074-knowledge-supply | commit: 1bc7e6bea0d1d46a045f15d91bca4c87edb713c7 | gate: PASS

## 변경 요약

- fix-r4의 승인에 따라 T074의 세 커밋을 `5ac806b08b449590c76d2880a73c20c5fa62abcb` 위로 rebase했다.
- `Cargo.toml`, `Cargo.lock`, `crates/hbs_project/src/workspace.rs`, `docs/interfaces/hbs_project.md`의 충돌을 해결했다. T065 변경을 보존하고 T074 변경을 더했다.
- T074 제품 구현과 r3 시험은 이전 HEAD와 동일하다. 문서의 T074 절 번호만 12에서 13으로 옮겼다.
- rebase로 생긴 컴파일 오류나 시험 실패는 없었다. 추가 수정 커밋은 없고, rebase된 세 커밋이 최종 결과다.

## 수용 기준별 근거

| 요구 | 근거 |
|---|---|
| 지정 기준 위로 rebase | `git merge-base --is-ancestor 5ac806b08b449590c76d2880a73c20c5fa62abcb HEAD` 성공. 아래 전후 커밋 대응표. |
| T065 보존 | 새 기준과 비교해 `hbs_project/Cargo.toml`, `workspace/folders.rs`, `workspace/tests.rs`, `hbs_view_explorer`의 차이가 없다. 접점 문서의 기존 전체 본문이 결과 파일의 앞부분과 동일함을 확인했다. |
| T074 내용 보존 | rebase 전 HEAD와 비교해 `knowledge.rs`, `knowledge/`, `fixtures/knowledge.rs`, `hbs_view_knowledge`의 차이가 없다. `git range-diff`에서 r2·r3 커밋은 `=`이며, r1 차이는 충돌 주변 문맥과 문서 절 번호뿐이다. |
| 양쪽 members와 lock 연결 | explorer와 knowledge를 모두 유지했다. 새 기준 대비 members는 knowledge 한 줄, lock은 knowledge 패키지 블록 10줄만 추가된다. |
| 메모리 제한 | 이 세션의 cargo를 순차 실행했다. gate의 clippy·test는 아래 PowerShell 래퍼로 실제 `-j 2` 실행을 확인했다. |
| 회귀·경계 | 전체 gate PASS, 시험 880개 성공. T074 지식 공급 8개, 실제 셸 등록 2개와 T065 탐색 뷰 20개를 포함한다. 변경 경로 13개 모두 승인 범위다. |

## 설계 결정과 이유

기존 두 작업의 기능 계약을 합치는 rebase만 수행했다.

| 충돌 파일 | 해결 방법 |
|---|---|
| `Cargo.toml` | 새 기준의 `hbs_view_explorer` member 다음에 T074의 `hbs_view_knowledge` member를 더했다. |
| `Cargo.lock` | 충돌한 lock을 새 기준 쪽 lock으로 복원한 뒤, 합쳐진 매니페스트에 대해 `cargo metadata --offline --format-version 1 --all-features`로 Cargo가 갱신하게 했다. 나머지 커밋 적용 후에도 같은 명령으로 최종 일관성을 확인했다. 손으로 패키지 블록을 합치지 않았다. |
| `workspace.rs` | `set_project`에서 T065의 `folder_change = None`, `folder_request = None`을 그대로 두고, 이어서 T074의 `project_generation = ProjectGeneration::default()`를 수행한다. 폴더 교체 상태 정리와 지식 세대 무효화를 모두 유지한다. 그 밖의 T065 작업공간 변경을 보존했다. |
| 접점 2 문서 | T065의 12절 전체를 그대로 두고 T074의 명령 지식 공급을 13절과 13.1~13.5로 배치했다. 두 작업의 본문을 유지하고 중복 절 번호를 해소했다. |

### rebase 전후 커밋

- 이전 기준: `80549f9078fc041ad1989613822e9aa4a821c735`.
- 새 기준: `5ac806b08b449590c76d2880a73c20c5fa62abcb`.
- 실행: `git rebase 5ac806b08b449590c76d2880a73c20c5fa62abcb`.

| 회차 | rebase 전 | rebase 후 |
|---|---|---|
| r1 | `df462151b9744f1343ce58eee24308cfd80ea5d1` | `121feb485f6c96f7e41d1036e9fe1747349f7e43` |
| r2 | `c9d31666961f4cede0b0a8a839f5aad2b5232eaf` | `0c9a2d743f359e4832b1c1c80ed5cc3802992544` |
| r3 | `ce3d26e9ef469f256421fa318c7df4f7689eb77c` | `1bc7e6bea0d1d46a045f15d91bca4c87edb713c7` |

충돌은 r1 적용에서 네 파일에 발생했다. 해결 뒤 r2·r3는 추가 충돌 없이 적용됐다. fix-r4가 허용한 이력 재작성만 했으며 다른 브랜치는 수정하지 않았다.

## gate 출력

새 기준의 `tools/gate.ps1`도 clippy와 test를 `-j 4`로 고정하며 병렬 수 인자를 제공하지 않는다. fix-r4의 `-j 2` 지시와 보호 경로를 함께 지키기 위해, 자기 target 아래 ASCII PowerShell 래퍼에서 해당 두 cargo 호출의 병렬 수만 바꿨다. gate 파일은 새 기준과 동일하다. 다른 인자·단계·검사 및 종료 코드 전달은 유지했고 설정·환경 변수는 추가하지 않았다.

실행 명령:

```text
powershell -NoProfile -ExecutionPolicy Bypass -File target\t074-r4-gate.ps1
```

래퍼의 전체 내용:

```powershell
. .\ops\env.ps1
if (-not $?) { exit 1 }

# fix-r4 requires two jobs; the unchanged repository gate hard-codes four.
# Override only this process's cargo command and preserve all other arguments.
$global:T074CargoExecutable = (Get-Command cargo.exe -CommandType Application).Source
function global:cargo {
    $forwarded = @($args)
    if ($forwarded.Count -gt 0 -and $forwarded[0] -in @('clippy', 'test')) {
        $jobsIndex = [Array]::IndexOf($forwarded, '-j')
        if ($jobsIndex -lt 0 -or $jobsIndex + 1 -ge $forwarded.Count) {
            throw 'Expected the repository gate to supply an explicit -j argument.'
        }
        $forwarded[$jobsIndex + 1] = '2'
        Write-Host ('[T074 r4] actual: cargo ' + ($forwarded -join ' '))
    }
    & $global:T074CargoExecutable @forwarded
    $global:LASTEXITCODE = $LASTEXITCODE
}

& .\tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T074-knowledge-supply\brief.md -ChangeBase 5ac806b08b449590c76d2880a73c20c5fa62abcb
exit $LASTEXITCODE
```

gate 자체의 명령 표시에는 원래 `-j 4`가 남고, 바로 뒤에 래퍼가 실제 전달 인자를 기록한다. 실제 실행 기록 원문:

```text
[T074 r4] actual: cargo clippy --workspace --all-targets --all-features --locked -j 2 --target-dir D:\hbstudio-wt\dev-a\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
[T074 r4] actual: cargo test --workspace --all-features --locked -j 2 --target-dir D:\hbstudio-wt\dev-a\target
```

- Rust 1.98.1 MSVC, 자기 worktree에서 실행.
- gate **1회 PASS**, 벽시계 **306.5866588초(5분 6.5866588초)**.
- 전체 **880개 통과**, 실패 0개.
- hbs_project **119개 / 2.56초**(T074 지식 공급 시험 8개 포함).
- hbs_view_explorer **20개 / 0.51초**.
- hbs_view_knowledge **2개 / 0.18초**.
- hbstudio **5개 / 0.07초**.

마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-9f96a414ad784d4d91384f046fb6f08a.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

기능 접점 변경 없음. 접점 2 문서에서 T065는 12절을 유지하고 T074는 13절로 이동했다. 기존 T074 구현·공개 표면·fixture·r3 시험의 내용은 그대로다.

## 지시서와 다른 점, 남은 것

- rebase에 따른 컴파일·시험 오류를 고친 것은 **없다**. 충돌 해결과 절 번호 조정 외 변경은 없다.
- gate 호출은 위에 공개한 실행용 래퍼를 거쳤다. 보호된 gate 수정 없이 fix-r4의 메모리 제한을 적용하기 위한 조치다. 래퍼·metadata·실행 로그는 자기 target 아래에만 있으며 커밋하지 않는다.
- r3의 변이 검증은 이번 회차에 반복하지 않았다. 해당 구현과 시험의 동일성을 비교했고 새 기준의 전체 gate로 회귀를 확인했다.
- 새 제품 파일 IO, 실제 hilbench·장비·AI 에이전트 실행, 화면·창 읽기, 데스크톱 입력 합성은 없다.
- 최종 작업 트리는 깨끗하다. 이번 rebase 작업의 미완료 항목은 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 새 기준 대비 `Cargo.lock` 차이는 `hbs_view_knowledge` 블록 **10줄**뿐이다. 연결은 gpui, hbs_project, hbs_shell, hbs_ui다. hbs_shell은 fix-r2가 승인한 dev 의존성이다.
- 기존 explorer 패키지와 연결, 모든 외부 패키지 버전·소스는 보존했다. 새 외부 의존성이나 외부 코드 도입은 없다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 T074의 미검증 표시와 조회 계약·판·분류 미제공 한계를 유지한다. 새 기준의 P11 문서를 근거로 제품 동작을 추가하거나 응답을 추론하지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T074 r4: D:\hbstudio-wt\coord\tasks\T074-knowledge-supply\fix-r4.md를 읽고 수행
