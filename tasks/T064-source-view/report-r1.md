# T064 r1 보고
- Instruction-Rev: 10
- task: T064-source-view | round: 1 | status: blocked
- branch: task/T064-source-view | commit: 120bc8c7f93be2aa7610867a2fea75859972c8fb | gate: PASS

## 변경 요약

지시서가 지정한 기준 커밋 `871a951cfaeb674fdb010dfbceabd0487103419b`에서 작업 브랜치를 만들었다. 필수 선행 작업 T061이 기준에 포함되어 있지 않아 구현 전에 중단했다. 제품 코드·매니페스트·lock·접점 문서 변경은 없다. 차단 상태를 기록하는 빈 커밋만 남겼다.

gate 결과는 변경 없는 기준 트리의 결과다. T064 기능의 구현 또는 수용 기준 충족을 뜻하지 않는다.

## 수용 기준별 근거

| 기준 | 결과와 근거 |
|---|---|
| 1~19 | 미구현·미검증. 필수 모델 서비스 누락으로 기능 구현에 들어가지 않음 |
| 20 | 미수행. 원문 패널이 없으므로 사용자에게 실행·점검을 요청하지 않음 |
| 21 | 아래 gate 출력에 실행 수·시간 기록. 새 시험 0개, 가져온 코드 없음 |
| 22 | 기준 트리의 gate 결과는 아래 기록. 소스 변경 0개 |

차단 근거:

1. 기준의 `crates/hbs_project/src/lib.rs`와 모듈에는 `OpenDocument`, `DocumentSnapshot`, `RevisionStamp`, `Project` 서비스가 없다.
   - 확인: `rg -n 'OpenDocument|DocumentSnapshot|RevisionStamp|pub struct Project' crates/hbs_project docs/interfaces/hbs_project.md`
   - 결과: 일치 없음.
2. 기준의 `docs/interfaces/hbs_project.md`는 9.6절까지이며, 필독으로 지정된 T061의 10절이 없다.
3. 기준의 `crates/hbs_project/Cargo.toml`에는 gpui 의존성도 없다. 이번 지시서는 그 매니페스트를 바꾸지 말라고 명시한다.
4. T061 서비스 구현 커밋은 `2f714ea9a9f9ee75910f6c4d8eae6f71050cbc00`, 병합 커밋은 `2425ea4f35cab566460e2c3e77c682f85a52a76c`이다.
   - `git merge-base --is-ancestor 2f714ea9a9f9ee75910f6c4d8eae6f71050cbc00 871a951cfaeb674fdb010dfbceabd0487103419b` → 종료 코드 1.
   - T061 구현 커밋에는 접점 문서 10.1~10.7절과 서비스 코드가 있다. T061 변경은 18개 파일이며, `hbs_project/Cargo.toml` 변경도 포함한다.

## 설계 결정과 이유

T061을 재구현하거나 뷰에서 직접 Editor·파일 IO를 다루지 않았다. 지시서의 “모든 편집, 되돌리기, 저장, 감지, 다시 읽기는 OpenDocument::submit으로 보낸다” 및 “T061 표면은 더하기만” 조건을 지키기 위해서다.

T061을 임의로 병합·cherry-pick하거나 기준을 바꾸지 않았다. 지시서의 수정 가능 범위는 `hbs_project`에서 열린 프로젝트·보이는 문서의 자리만 허용하며, 매니페스트 변경은 금지한다. AGENTS.md 7절은 범위 밖 변경이 필요하면 중단·보고하도록 정한다.

줄 조작 설계, 줄별 준비 값의 위치, 키 배치, 결정 3의 공개 표면은 아직 구현·확정하지 않았다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T064-source-view\brief.md
```

종료 코드 0. gate 전체 135.53초. 로그의 `test result` 84개 결과 레코드 합계로 680개 통과(문서 시험 포함), 실패 0개. 시험별 보고 시간 합계는 98.30초이며, 빌드·gate 전체 시간과 구별한다. 새 시험은 0개다.

실패 부분 없음. 마지막 출력 그대로:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 13 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-9fa8fd69da3b45c4829e57cc29a546a4.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 0 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

gate 후 빈 커밋을 만들었으며 검사한 파일 트리와 최종 커밋의 파일 트리는 같다. 작업 트리는 깨끗하다.

## 접점

제안하거나 변경한 접점 없음. T061 접점과 구현이 있는 기준을 받은 뒤 결정 3의 모델 상태를 더해야 한다. 소비자용 fixture도 아직 없다.

## 지시서와 다른 점, 남은 것

필수 선행 작업이 지정 기준에 빠져 있어 전체 기능이 남아 있다. 실제 앱을 띄우거나 OS 입력·화면·창 상태를 읽지 않았다.

사용자 확인 필요 점검표는 구현 완료 뒤 제공해야 한다. 현재는 원문 패널이 없으므로 점검 대상과 실행 명령을 제품 완료물처럼 제공하지 않는다. 완료 보고 때 파일 열기, 한글 IME 확정·취소, 줄 넣기·지우기·옮기기·되돌리기, 저장·실패·외부 변경, 긴 줄·진단, 5만 줄·높은 DPI 항목을 포함해야 한다. “지금은 창을 닫으면 저장하지 않은 편집을 잃는다”는 안내도 유지한다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 새 패키지를 만들지 않아 `cargo tree --locked -p hbs_view_source -e normal --depth 1`은 실행하지 않았다. 외부 코드 도입도 없다.

## "연동 미검증"으로 둔 가정

없음. hilbench 관련 의미를 새로 가정하지 않았다.

## 매니저에게 요청

T058 입력창과 T061 서비스가 모두 들어 있는 기준 커밋을 지정하고, 그 기준으로 rebase하는 수정 전달을 요청한다. 현 기준에는 T058만 있고 T061이 없다. 갱신된 지시서의 base도 실제 기준과 맞춰야 T061 선행 변경을 T064의 변경 경로 위반으로 세지 않는다.

## 사용자 지시

> [dev-a] T064 r1: D:\hbstudio-wt\coord\tasks\T064-source-view\brief.md를 읽고 수행

