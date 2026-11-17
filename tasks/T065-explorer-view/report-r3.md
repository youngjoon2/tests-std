# T065 r3 보고
- Instruction-Rev: 11
- task: T065-explorer-view | round: 3 | status: done
- branch: task/T065-explorer-view | commit: f1245f87d8917604c4fe16a85c00591f0b9277bd | gate: PASS

## 변경 요약

- F1: 문서 닫기 완료가 진행 중인 폴더 읽기·바꾸기 확인을 취소하지 않도록 했다. 취소 단추는 현재 표시된 확인 하나만 취소한다.
- F1: 두 확인이 겹치면 문서 닫기 확인을 먼저 표시한다. 폴더 요청은 모델에 유지하고, "문서 닫기 확인을 마친 뒤 폴더 바꾸기를 확인하세요" 문구로 대기를 드러낸다. 문서 확인을 승인하거나 취소하면 폴더 확인이 다시 보인다.
- F2: 실제 저장 시작 이벤트에서 저장 중인 문서의 목록 닫기와 확인 단추를 각각 호출하는 회귀 시험을 추가했다.
- 이번 회차에서 바꾼 파일은 `crates/hbs_view_explorer/src/view.rs`, `crates/hbs_view_explorer/src/tests.rs` 둘이다.

## 수용 기준별 근거

| 결함 / 기준 | 수정과 이를 지키는 시험 |
|---|---|
| F1(가), 기준 3·4·9 / 결정 1·3 | `closing_clean_document_keeps_reading_and_confirming_folder_requests`: 실행기를 진행시키기 전의 폴더 읽기, 이미 표시된 폴더 확인 두 상태에서 깨끗한 문서를 닫는다. 폴더 요청이 남고, 최종 목적지가 선택한 새 폴더이며 닫힌 문서 엔터티가 해제되는지 검증한다. |
| F1(가), 기준 4·9 | `cancelling_document_confirmation_keeps_folder_read_request`: 폴더 읽기 도중 문서 닫기 확인을 취소해도 읽기가 계속되고, 이후 폴더 확인과 실제 교체가 가능한지 검증한다. |
| F1(나), 기준 4·9 | `folder_and_document_confirmations_remain_independent_in_both_orders`: 폴더 확인 먼저 / 문서 확인 먼저와 문서 닫기 승인 / 취소의 네 조합을 검증한다. 문서 확인·이름 목록·폴더 대기 문구가 보이고, 문서 확인 처리 뒤에도 폴더 요청과 확인이 남으며 별도로 교체되는지 확인한다. |
| F2, 기준 9 / 결정 3 / TS-1 | `list_close_keeps_a_saving_document_open`: 깨끗한 문서를 실제로 저장하면서 목록의 닫기를 호출한다. `saving` 스냅샷, 호출 횟수 1, 프로젝트 소유권, 보이는 문서, 확인창 없음, 닫기 거부 문구, 최종 저장 성공을 확인한다. |
| F2, 기준 9 / 결정 3 / TS-1 | `confirmation_keeps_a_saving_document_open`: 미저장 문서의 닫기 확인을 만든 뒤 실제 저장 시작 시 확인 단추의 처리 함수를 호출한다. `saving` 스냅샷, 호출 횟수 1, 프로젝트 소유권, 보이는 문서, 기존 확인 유지, 거부 문구, 최종 저장 성공을 확인한다. |
| 기준 22·23 | 탐색 시험 20개(기존 15개 + 이번 5개), 0.53초. 전체 gate에서 850개 통과, 실패·무시 0개. 각 테스트 실행 묶음의 출력 시간 합은 202.40초이며 병렬 시험의 개별 소요 시간 합은 아니다. 최종 gate 경과 시간 311.15초. |

저장 중 두 분기 중 하나가 빠지면 해당 시험에서 문서의 프로젝트 소유권·보이는 문서 유지 단정이 실패하는 구조다. 저장 상태를 직접 덮어쓰거나 가짜 행 플래그로 대신하지 않았다. 이 회차에서 변이 실행은 별도로 하지 않았다. 모든 실행 검증은 지정 gate로 했다.

## 설계 결정과 이유

- 폴더 요청은 `Workspace`, 문서 닫기 확인은 탐색 뷰의 기존 상태로 유지한다. 공개 접점이나 추가 대기열 없이 두 요청의 수명만 분리했다.
- 표시 우선순위는 문서 닫기 확인이다. 폴더 확인을 뒤에 표시한다는 문구가 있고, 확인 대상 이름을 섞지 않는다. 폴더 교체 직전 미저장 목록·revision·저장 상태 재검사는 기존 모델에 맡긴다.
- 문서 닫기 완료는 문서 확인만 지운다. 확인 취소는 문서 확인이 있으면 그것만 지우고, 없으면 폴더 요청을 취소한다.
- F2 시험은 기존 공개 `DocumentEvent`의 `OperationResult::Saving`을 구독한다. 알림 병합에 기대지 않고 실제 `snapshot.saving`과 실행 횟수를 함께 단정한다. sleep, 새 시험용 공개 API, 외부 의존성을 추가하지 않았다.

## gate 출력

명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T065-explorer-view\brief.md -ChangeBase cd15706b1d50a79266cf9dd0a8e9e3da875e8115
```

첫 실행(29.45초)은 추가 시험의 이벤트 콜백 인자가 이미 참조인데 참조를 한 번 더 씌운 타입 오류로 실패했다. `Some(doc)`와 `contains(doc)`로 고친 뒤 같은 gate를 다시 실행해 통과했다. 첫 실패 부분 원문:

```text
error[E0308]: mismatched types
   --> crates\hbs_view_explorer\src\tests.rs:510:45
    |
510 |             assert_eq!(workspace.visible(), Some(&doc));
    |                                             ^^^^^^^^^^ expected `Option<&Entity<OpenDocument>>`, found `Option<&&
Entity<OpenDocument>>`
    |
    = note: expected enum `std::option::Option<&gpui::Entity<_>>`
               found enum `std::option::Option<&&gpui::Entity<_>>`
help: try using `.map(|v| &**v)` to convert `std::option::Option<&&gpui::Entity<hbs_project::service::OpenDocument>>` t
o `std::option::Option<&gpui::Entity<hbs_project::service::OpenDocument>>`
    |
510 |             assert_eq!(workspace.visible(), Some(&doc).map(|v| &**v));
    |                                                       ++++++++++++++

For more information about this error, try `rustc --explain E0308`.
error: could not compile `hbs_view_explorer` (lib test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

최종 실행의 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 17 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-284c712f9c884aae978831894575cd92.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 28 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

출력의 28개 승인 경로는 지정 ChangeBase부터의 T065 누적 변경이다. 이번 회차 변경은 위 두 파일뿐이다. 전체 로그는 자기 worktree의 `target/t065-r3-gate.log`, `target/t065-r3-gate-2.log`에 있다.

## 접점

없음. 공개 인터페이스, 모델, 키트, 조립부는 변경하지 않았다.

## 지시서와 다른 점, 남은 것

- 지시서와 다른 점 없음. r2 커밋 `f6189deafa4a33fd3a48a1e79eb4a2c9efcb98dd` 위에 이어서 커밋했으며 rebase하지 않았다.
- 보류된 F3의 위치 조회 문구와 T073 이후의 확정하지 않은 원문 편집 연동은 이번 회차에 넣지 않았다.
- 사용자 확인 필요: 실제 Windows 화면의 배치·표시는 이번 창 없는 시험으로 확정하지 않는다. 실행 파일, 실제 창, 입력 합성, 화면 읽기 도구를 사용하지 않았다. r1의 전체 점검표에 아래 두 항목을 추가한다(약 2분).
  1. 미저장 문서가 있는 폴더에서 다른 폴더를 열어 바꾸기 확인을 띄운 다음, 열린 문서 목록에서 그 문서의 닫기를 누른다. 문서 닫기 확인과 폴더 대기 문구가 함께 보이고 이름이 중복되지 않는지 확인한다.
  2. 문서 닫기를 취소하면 문서가 남고 폴더 확인이 다시 보이는지, 문서 닫기를 승인하면 문서가 닫히고 폴더 확인이 남는지 각각 확인한다. 폴더 바꾸기는 별도의 확인으로 완료한다.

사용자 확인용 실행 명령(개발자는 실행하지 않음):

```powershell
Set-Location 'D:\hbstudio-wt\dev-b'; . 'D:\hbstudio-wt\dev-b\ops\env.ps1'; cargo run --locked -p hbstudio -j 4
```

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 새 의존성·lock 변경·외부 코드 반입 없음.

## "연동 미검증"으로 둔 가정

없음. hilbench 관련 가정을 추가하거나 변경하지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T065 r3: D:\hbstudio-wt\coord\tasks\T065-explorer-view\fix-r3.md를 읽고 수행
