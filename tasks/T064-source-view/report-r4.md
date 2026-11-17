# T064 r4 보고
- Instruction-Rev: 10
- task: T064-source-view | round: 4 | status: done
- branch: task/T064-source-view | commit: 29da6b1b1a6379a8ba905ddb3ac0c09bef2887b1 | gate: PASS

## 변경 요약

fix-r4가 지정한 main `73713b63fe575090ac196b953541717c3ab2b416` 위로 T064의 두 커밋을 rebase했다. 제품 동작·시험 내용·접점 제안은 바꾸지 않았다.

| 커밋 | rebase 전 | rebase 후 |
|---|---|---|
| 원문 뷰·Workspace 구현(r2) | 826a6623e6ae963e2f19cfdd1d5f2eea5f50b1e6 | 1831552af761b25ae57b24427bf528ba5bf1be91 |
| 완료 순서·단축키 시험 보강(r3) | b99372f90d8615261ad39290184b23113c15e5ad | 29da6b1b1a6379a8ba905ddb3ac0c09bef2887b1 |

이전 기준은 `2f99783b34ee493757af0188f9503936be36df9c`였다. 충돌은 `Cargo.toml`과 `Cargo.lock` 두 개였다.

## 수용 기준별 근거

| r4 요구 | 근거 |
|---|---|
| 지정된 기준으로 r3까지 이동 | `HEAD~2`가 지정 기준과 같고 그 기준이 HEAD의 조상임을 확인했다. 작업 브랜치에서 rebase 완료. |
| 두 패키지의 members 유지 | 새 기준의 members에 `crates/hbs_view_source` 한 줄만 추가했다. 기존 `crates/hbs_view_diagram`은 유지했다. |
| Cargo로 lock 재작성·변경 제한 | 새 기준의 lock을 입력으로 `cargo update --offline --workspace`를 실행했다. 변경은 아래 12줄뿐이며 외부 패키지·버전·출처·checksum은 불변이다. 충돌 난 lock을 손으로 병합하지 않았다. |
| 내용 유지 | r3와 새 HEAD의 `crates/hbs_view_source/**`, `crates/hbstudio/**`, `hbs_project/src/lib.rs`, `workspace.rs`, `workspace/tests.rs`를 `git diff --exit-code`로 대조해 차이 없음. 접점 2 문서 11절도 동일하다. `git range-diff`에서 r3 시험 커밋은 동일(`=`)이고 r2의 차이는 새 기준의 주변 문맥뿐이다. |
| 새 기준에서 gate | 아래 명령에 `-ChangeBase 73713b63fe575090ac196b953541717c3ab2b416`을 명시했다. |
| 기존 T064 수용 기준 | r2·r3 보고서의 근거와 시험을 유지했다. r3의 두 완료 순서 시험과 입력 중 단축키 시험도 새 기준에서 전체 gate에 포함됐다. 실제 Windows 관찰은 여전히 사용자 확인 필요다. |

## 설계 결정과 이유

설계 변경 없음. 새 기준의 `Cargo.toml`을 유지하고 원문 패키지 한 줄만 더했다. lock도 새 기준에서 Cargo가 워크스페이스 의존 그래프를 갱신하게 하여 기존 외부 의존의 해석을 유지했다. 다른 작업의 다이어그램·콤보박스·전송 종료 변경은 그대로 보존했다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T064-source-view\brief-v2.md -ChangeBase 73713b63fe575090ac196b953541717c3ab2b416
```

- 첫 실행에 PASS, exit 0. 전체 gate 161.25초.
- 전체 785 passed, 0 failed, 0 ignored. 출력의 test result 소요 시간 합 83.70초이며 wall time과 다르다.
- 형식·clippy·전체 시험·의존 방향·라이선스·경로 검사를 통과했다.

마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 15 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-1da7f475164b4fc6adf49a24ed51172d.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 17 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 기록은 자기 worktree의 `target/t064/lock-r4.log`, `gate-r4.log`, `gate-r4-time.json`이다. 생성물은 커밋하지 않았다.

## 접점

변경 없음. `docs/interfaces/hbs_project.md` 11절은 r3와 같다. 새 기준에 있는 T063의 10절 문서 수정은 보존했다. 소비자 fixture와 공개 표면도 그대로다.

## 지시서와 다른 점, 남은 것

없음. rebase에 따른 컴파일 오류·시험 실패를 고치기 위한 추가 소스 변경도 없었다. fix-r4의 허락에 따라 보고한 두 커밋을 다시 썼고, 별도의 기능 변경 커밋은 만들지 않았다.

실제 앱을 띄우거나 데스크톱 입력을 합성하지 않았고, 화면·창 상태를 읽지 않았다. 실제 IME·파일 고르기·높은 DPI·체감 성능은 r3 보고서의 사용자 확인 필요 점검표로 남는다. 이 회차에는 사용자 실행용 exe를 다시 빌드하지 않았다. 지금은 창을 닫으면 저장하지 않은 편집을 잃는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 기준 대비 `Cargo.lock`은 12줄 추가뿐이다.

- 워크스페이스 패키지 `hbs_view_source` 항목 10줄(구분 빈 줄 포함): version 0.1.0, 의존 gpui·hbs_doc·hbs_project·hbs_ui.
- 기존 `hbstudio` 의존 목록에 `hbs_project`, `hbs_view_source` 두 줄 추가.

새 외부 패키지, 외부 패키지 업데이트, 라이선스 변경, 가져온 코드 없음. r2·r3에 기록된 의존과 고지를 유지했다. `cargo update --offline --workspace` 출력은 `Locking 1 package`와 `Adding hbs_view_source v0.1.0`이다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 실제 hilbench·장비·AI 에이전트를 실행하지 않았다.

## 매니저에게 요청

없음. 새 HEAD로 리뷰하면 된다.

## 사용자 지시

> [dev-a] T064 r4: D:\hbstudio-wt\coord\tasks\T064-source-view\fix-r4.md를 읽고 수행
