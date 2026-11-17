# T073 r3 보고
- Instruction-Rev: 12
- task: T073-close-unsaved | round: 3 | status: done
- branch: task/T073-close-unsaved | commit: d779059084c7c5a132932868527f27adad2279f3 | gate: PASS
- base / ChangeBase: 5ac806b08b449590c76d2880a73c20c5fa62abcb

## 변경 요약

fix-r3의 승인에 따라 T073의 두 커밋을 지정된 main 기준 위로 rebase했다. main의 탐색 뷰 등록·폴더 열기 메뉴·제목 연결을 보존하고 기존 닫기 처리를 합쳤다. 새 동작은 추가하지 않았다.

| 커밋 | rebase 전 | rebase 후 |
|---|---|---|
| r1 닫기 구현 | e478d4a5fe6fb73e5439788ca4f188b8a33699e8 | df8b80e715447bc6393101e5f63cf24bffc90efb |
| r2 시험 보강·최종 HEAD | 89fb58ba3d3aa753d38f6099660b52ef37a6bfc7 | d779059084c7c5a132932868527f27adad2279f3 |

rebase 전 기준은 cd15706b1d50a79266cf9dd0a8e9e3da875e8115, 새 기준은 5ac806b08b449590c76d2880a73c20c5fa62abcb다. 기준에서 들어온 AGENTS.md의 Instruction-Rev 12를 보고서에 적용했다.

## 수용 기준별 근거

| 지시·기준 | 근거 |
|---|---|
| r3: 지정된 기준 위로 rebase | 두 커밋을 모두 옮겼고 HEAD~2가 지정 기준임을 확인했다. range-diff에서 r2 시험 보강은 동일한 패치로 표시된다. |
| r3: main의 탐색 조립 보존 | main.rs의 탐색 키맵, 폴더 열기 메뉴의 window.defer, 왼쪽 탐색 패널, 공유 Workspace, connect_title 함수·구독·시험을 보존했다. explorer_menu_reopens_left_and_bindings_are_installed_before_ime_protection, title_connector_tracks_folder_file_switch_and_closed_document를 gate가 실행한다. |
| r3: 탐색에서 연 문서도 기존 정의대로 닫기 확인 | 탐색·원문 뷰·CloseGuard가 같은 Workspace를 공유한다. 탐색의 Workspace::open_entry도 공통 open_document → Project::open으로 열린 문서 목록에 넣고, CloseGuard는 그 Project::documents를 조회한다. 별도 분기나 새 정책은 없다. hidden_document_is_included_and_repeated_close_has_one_prompt가 현재 프로젝트의 숨긴 미저장 문서 포함을 지킨다. 탐색 클릭부터 창 닫기까지의 새 전용 시험을 추가했다는 뜻은 아니다. |
| r2 F1·F2 보강 보존 | discard_reports_save_failure_completed_while_confirmation_is_open, uncommitted_draft_actual_close_prompt_omits_save_button를 포함한 기존 닫기 시험을 그대로 유지했다. |
| 경계·검증 | 새 기준 대비 변경은 원래 허용된 5개 파일뿐이다. git diff --check 통과. 충돌 없는 닫기 구현·시험과 원문 뷰·시험 네 파일은 rebase 전 HEAD와 바이트가 같다. 최종 gate PASS, 작업 트리 깨끗함. |

## 설계 결정과 이유

실제 충돌은 crates/hbstudio/src/main.rs의 파일 머리 import 한 곳이었다. main 쪽 gpui import에 있는 Entity·SharedString·Subscription을 유지하고 T073의 mod close 선언을 함께 뒀다. 나머지 조립은 자동 병합된 내용을 대조했다.

Workspace 생성은 T073처럼 initialize에 두고 전체 조립은 initialize_workspace에서 한다. main의 폴더·탐색·제목 연결이 모두 그 Workspace를 사용하며, 원문 뷰를 만든 뒤 CloseGuard에 전달한다. 종료 메뉴와 native 닫기 요청은 기존 T073 확인을 거친다. Shell 생성 뒤 제목 구독을 연결하는 main의 순서와 T073의 반환값 매핑도 함께 보존했다.

Cargo.lock 충돌은 없었다. rebase로 인한 컴파일 오류·시험 실패 수정은 없다. 추가 커밋 없이 승인된 두 커밋의 rebase로 마쳤다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T073-close-unsaved\brief.md -ChangeBase 5ac806b08b449590c76d2880a73c20c5fa62abcb
```

최종 gate는 exit 0, 284.14초, 888 passed / 0 failed / 0 ignored다. test result 99행의 시험 시간 합계는 165.10초이며 전체 wall time과 다르다. hbstudio는 21개(닫기 시험 16개 포함), 1.25초로 통과했다. 이번 회차에 새로 추가하거나 고친 시험은 없다.

기록: target/t073/r3/gate.log, gate-time.txt, gate-stats.json. cargo는 자기 worktree에서 gate 하나로 직렬 실행했고 gate의 병렬 수는 -j 4다.

최종 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 18 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-af3e3c6301a04d5ca345cceb6081de20.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

이번 회차 gate 실패는 없다. rebase의 main.rs 충돌은 위 설계 절대로 해결했고 컴파일·시험 실패에 따른 후속 수정은 없었다. range-diff 원문은 target/t073/r3/range-diff.txt에 기록했다.

## 접점

새 접점·변경 없음. r1의 SourceView::uncommitted_documents, 기존 Workspace·Project·OpenDocument와 셸 접점을 그대로 사용한다. r2 시험 보강도 바뀌지 않았다.

## 지시서와 다른 점, 남은 것

범위 차이 없음. rebase 충돌 해결 외 변경은 없다. 실제 앱 창을 띄우거나 데스크톱 입력·화면·창 상태 도구를 쓰지 않았다. 실제 Windows 닫기 다섯 경로·TaskDialog 키 동작·IME·가독성·종료 후 프로세스 확인은 r1의 사용자 점검표대로 사용자 확인 필요다. 영어 대화 제목은 기존 GPUI 한계이며 OS 종료·로그오프는 확인 못 함이다. release 실행 파일은 이번 회차에 다시 만들지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 기준 대비 의존성·매니페스트·lock·보호 경로 변경 없음. 새 기준에 이미 있는 탐색 뷰와 hbs_script 등은 그대로 상속했다. 외부 코드를 새로 읽어 복사하거나 들여오지 않았다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 실제 hilbench·장비를 찾거나 실행하지 않았다. 이번 검증은 창 없는 GPUI 시험이며 native 대화의 실제 동작을 확인했다고 주장하지 않는다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T073 r3: D:\hbstudio-wt\coord\tasks\T073-close-unsaved\fix-r3.md를 읽고 수행
