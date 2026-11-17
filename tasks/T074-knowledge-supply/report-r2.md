# T074 r2 보고
- Instruction-Rev: 12
- task: T074-knowledge-supply | round: 2 | status: done
- branch: task/T074-knowledge-supply | commit: c9d31666961f4cede0b0a8a839f5aad2b5232eaf | gate: PASS

## 변경 요약

- 승인된 `hbs_shell`을 `hbs_view_knowledge`의 **dev 의존성에만** 추가했다. 일반 의존성은 gpui/hbs_ui/hbs_project 그대로다.
- 기존 시험용 Root를 삭제하고 실제 `Registry::add_status(StatusItem::new(...))`와 `Shell::new`로 두 뷰 시험을 조립했다.
- 생성 콜백이 등록만으로 호출되지 않고 셸 생성 때 정확히 한 번 호출되는지 확인한다. 항목을 별도로 render하거나 notify하지 않고 실제 셸이 그린 문구·아이콘과 상태 행 안의 배치를 확인한다.
- 프로젝트 삽입, 경로 변경, 키보드 다시 불러오기, 실패·사용 불가의 표시가 같은 설정 service·Workspace·공급자를 통해 갱신된다. 수용 기준 10의 r1 막힘을 해소했다.
- 접점 문서 12.5절에 실제 셸 통합시험을 설명했다. 제품 코드와 실행 파일은 r2에서 변경하지 않았다.

## 수용 기준별 근거

| 기준 / 결정 | 근거 |
|---|---|
| r2 결정 1, 수용 기준 10 | `crates/hbs_view_knowledge/src/tests.rs::shell_registered_status_tracks_project_path_and_keyboard_reload`. 루트가 실제 Shell이며 상태 항목은 Registry 생성 콜백에서만 생성한다. 하나의 SettingsService/Workspace/KnowledgeSupply를 공유한다. 생성 후 조회 0회, 프로젝트 삽입과 Checking/Unavailable, FilePresent 조회, 대역 성공, Enter/Space 재조회, 실패, 다른 경로와 잘못된 경로까지 render 기록의 변화를 확인한다. |
| 수용 기준 10의 실제 그리기 | Test::draw는 창 없는 시험 플랫폼의 window.draw만 호출한다. Shell::frame().status와 항목 내부 canvas의 경계를 비교하고 렌더링 기록이 존재함을 확인한다. 본문이 다른 상태로 바뀌어야 하는 각각의 지점에서 새 문구를 검사하므로 서비스·뷰 관찰 연결이 빠지면 실패한다. OS 창 상태나 화면은 읽지 않는다. |
| 수용 기준 6~9 회귀 | 위 시험의 다섯 상태 아이콘, 원인·경로·시작 시각, 대역 유지, 연동 미검증, 판 셋·프로필, 재조회 키 사건. `details_open_scroll_and_close_by_keyboard_while_query_keeps_running`도 실제 셸 안에서 상세 열기·스크롤·닫기와 조회 유지 확인. |
| r2 결정 2 | 분류·대기 성격·역할·증거 종류를 추론하거나 추가 공급하지 않았다. r1의 미제공 설명과 동작을 유지했다. |
| r2 결정 3 | 아래 rebase 기록. 충돌 없음. 양쪽 workspace member 유지. lock 갱신은 Cargo에 맡겼고 새 외부 패키지 없음. |
| 수용 기준 1~5, 11~14 | r1의 모델 시험 8개와 접점·경계 설명 유지. 새 기준 전체 gate로 회귀 확인. hbstudio와 hbs_script는 새 기준에서 변경 없음. 허용 경로 13개만 변경. |

## 설계 결정과 이유

- 별도 가짜 Root와 새 통합시험을 병렬로 유지하지 않았다. 기존 두 시험 자체를 실제 셸에 연결하여 같은 상태 시나리오와 키 사건이 제품 셸 경로를 검증하도록 했다.
- 등록 콜백에서 만들어진 항목을 시험이 보관하는 것은 상태/기록 관찰용이다. 그리는 소유자는 Shell뿐이다. 생성 중복과 미호출도 assertion으로 드러난다.
- 시험이 항목에 직접 notify하여 누락된 관찰 알림을 보완하지 않도록 했다. 첫 검증 도중 이 보조 동작을 제거했으므로 최종 코드로 gate를 다시 수행했다.
- 셸 키맵 다음, 마지막에 `install_text_input_keymap`을 등록한다. 뷰의 새 전역 바인딩은 없다.

### rebase 기록

- 이전 기준: `cd15706b1d50a79266cf9dd0a8e9e3da875e8115`.
- rebase 전 r1: `65547e8933d43c4a2a6e3e73d30bb0f095122d26`.
- fix-r2가 지정한 새 기준: `80549f9078fc041ad1989613822e9aa4a821c735`.
- rebase 후 r1: `df462151b9744f1343ce58eee24308cfd80ea5d1`.
- r2 후속 커밋: `c9d31666961f4cede0b0a8a839f5aad2b5232eaf`.
- 실행: `git rebase 80549f9078fc041ad1989613822e9aa4a821c735`. r1 한 커밋을 옮겼으며 충돌은 없었다. 직접 푼 충돌도 없다. rebase는 fix-r2의 명시적 승인에 따라 했다.
- `Cargo.toml`에는 새 기준의 hbs_script와 T074의 hbs_view_knowledge가 모두 있다. 새 기준과의 members 차이는 hbs_view_knowledge 한 줄뿐이다.
- dev 의존성을 매니페스트에 추가한 뒤 `cargo metadata --offline --format-version 1 --all-features`로 Cargo가 lock 연결을 갱신하게 했다. r2에서 lock을 수작업으로 합치지 않았다.

## gate 출력

명령:

```text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T074-knowledge-supply\brief.md -ChangeBase 80549f9078fc041ad1989613822e9aa4a821c735
```

Rust 1.98.1 MSVC, -j 4, cargo는 한 번에 하나만 실행했다.

- 최종 gate 벽시계: **3분 32.1869838초**.
- cargo 보고 통과 합계: **856개**, 실패 0개.
- hbs_view_knowledge: 실제 셸 통합시험 **2개 / 0.16초**. r1의 두 시험을 교체했으며 개수를 늘리지 않았다.
- r1 모델 시험 8개를 포함한 hbs_project 전체: **117개 / 2.30초**.
- 기존 hbstudio: **3개 / 0.02초**.

최종 gate 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 18 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-670e1570d030477ba3068935750b217e.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

첫 gate도 PASS였으며 4분 28.4250345초였다. 다만 그 빌드 후 시험 보조 코드의 직접 notify를 제거했으므로 최종 검증으로 대신하지 않았다. 위 최종 gate가 실제 커밋할 코드의 검증 결과다. r2 gate 실패는 없다.

## 접점

- 새 제품 접점 변경 없음. 접점 2 문서 12.5에 실제 셸 등록 시험의 조립과 확인 방법만 추가했다.
- 소비자 시험 본보기: `crates/hbs_view_knowledge/src/tests.rs`의 Test::new와 두 시험.
- 응답과 순서 제어는 r1의 `crates/hbs_project/fixtures/knowledge.rs`를 계속 사용한다. 실제 hilbench·대역 실행 파일·네트워크·sleep을 추가하지 않았다.

## 지시서와 다른 점, 남은 것

- r2 결정과 다른 점 없음. 수용 기준 10의 막힘은 해소되어 done이다.
- 실행 파일의 서비스 생성·상태 항목 등록과 실제 Windows 외관·키보드 사용자 점검은 원래 지시서대로 조립 2차다. r1의 생성 순서와 사용자 점검표, 타임아웃 없음과 분류 미제공의 한계는 그대로 적용된다.
- r2는 새 파일 IO 구현을 추가하지 않았다. 시험은 r1의 target 아래 배타 Sandbox와 기존 SettingsService를 사용하며 성공 시 자기 시험 폴더를 지운다.
- 최종 작업 트리는 깨끗하다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- `crates/hbs_view_knowledge/Cargo.toml`의 dev-dependencies에 hbs_shell 한 줄. Cargo metadata의 kind=dev를 확인했다. 일반 의존에 hbs_shell은 없다.
- 새 기준과 `Cargo.lock`의 차이는 hbs_view_knowledge 패키지 블록 10줄뿐이다. 그 의존 목록은 gpui, hbs_project, hbs_shell, hbs_ui다. 기존 패키지·버전·외부 소스 변경 없음. rebase 후 r1과의 lock 차이는 hbs_shell 연결 한 줄이다.
- 새 외부 소스 복사 없음. 저장소의 hbs_shell 공개 등록·레이아웃 API와 기존 Shell 시험 조립 방식을 사용했다. GPUI는 기존 고정 커밋 e8bc16acee5ae1937600d571d441c4b5d7b0d288의 Apache-2.0 의존성을 그대로 사용한다.

## "연동 미검증"으로 둔 가정

새 가정 없음. r1의 Query::contracts 미검증, 대역과 실설치 확인의 구별, 판 셋의 제공 안 됨, 프로필 미지원, 분류 미제공을 유지한다. 셸 통합시험 통과를 실제 hilbench 연동 완료로 세지 않는다.

## 매니저에게 요청

없음. r1의 시험 전용 hbs_shell 의존성 요청은 fix-r2 결정 1로 승인되어 적용했다.

## 사용자 지시

> [dev-a] T074 r2: D:\hbstudio-wt\coord\tasks\T074-knowledge-supply\fix-r2.md를 읽고 수행
