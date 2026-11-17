# T071 r1 보고
- Instruction-Rev: 10
- task: T071-kit-scrollbar | round: 1 | status: done
- branch: task/T071-kit-scrollbar | commit: 8a31c4e46ea9bd5e7532ac79e3b595430a051fe8 | gate: PASS

## 변경 요약

- 고정 높이 가상 목록과 일반 `ScrollHandle` 영역에 붙이는 세로·가로 overlay 막대. 프레임별 handle 값으로 손잡이를 계산하고 끌기·한 번의 트랙 누르기로 같은 handle만 갱신한다.
- `VirtualList::set_scrollbar(true, cx)`로 선택적으로 켠다. 기존 생성 서명과 기본 막대 없음은 유지했다. 활성화한 목록에 PageUp/PageDown 선택 이동을 추가했다.
- 견본에 5만 행 막대와 키보드로도 이동할 수 있는 일반 양축 영역을 추가했다. 접점 설명은 기존 절을 변경하지 않고 T071 절로 덧붙였다.

## 수용 기준별 근거

시험은 `crates/hbs_ui/src/scrollbar_tests.rs`의 창 없는 GPUI 시험 플랫폼에서 실행했다. 아래 시험 이름의 공통 접두사는 `scrollbar::tests::`다.

| 기준 | 근거 |
|---|---|
| 1 | 매니페스트·lock 변경 없음. 일반 의존 gpui 하나. 공개 표면은 `ScrollAxis`, `ScrollSource`, `Scrollbar`, `ScrollbarFrame` |
| 2 | 기존 hbs_ui 시험 67개 기대값 변경 없음. `VirtualList`의 생성 시 `scrollbar: None`, 기존 키·배치 경로 유지. `list_sizes_start_middle_end_and_default_layout`은 활성화 전후 행 폭 400 DIP 동일 확인 |
| 3 | `list_sizes_start_middle_end_and_default_layout`: 1/100/50,000개, 처음·가운데·끝. 800 DIP viewport의 100행은 손잡이 800×800/3200=200, 5만 행은 최소 32 DIP. 1개는 없음 |
| 4 | `list_changes_are_reflected_in_exactly_one_draw`: Down·PageDown·End·휠(내용/막대 위)·select·개수·12/16/24 글꼴. 사건 알림을 전달한 뒤 draw 한 번. 240 DIP viewport에서 row 7 하단 256 → offset 16, row 14 하단 480 → offset 240 |
| 5 | `regular_axes_follow_offset_keys_wheel_content_and_fonts`: 세로 240/1200, 가로 400/1000의 처음·중간·끝, scroll_to_item, 키·휠·내용 크기·글꼴 변경 |
| 6 | `drag_outside_track_clamps_releases_and_preserves_selection_focus`: 목록과 일반 양축, 20 DIP 끌기 비율, 트랙 밖 이동, 양 끝 clamp, 놓기 자체의 이동 적용·종료, 선택/포커스 유지 |
| 7 | `track_pages_once_in_each_direction_and_clamps`: 목록·일반 세로/가로, 양방향 한 페이지, 누른 채 이동/추가 프레임에도 한 번, 남은 거리보다 큰 이동은 끝에서 정지 |
| 8 | `focus_region_has_no_scrollbar_tab_stop`: Tab·Shift+Tab은 목록과 버튼만 순환. 다른 버튼에 포커스가 있을 때 목록 막대를 끌어도 그 버튼에 유지 |
| 9 | 기하 시험과 `paint_tokens_and_minimum_thumb_scale_in_both_themes`: 12/16/24에서 표적 6/8/12, 두께 4.5/6/9, 최소 길이 24/32/48 DIP, 선 1 DIP. 목록 행 폭 불변 |
| 10 | `paint_tokens_and_minimum_thumb_scale_in_both_themes`: 두 테마의 기본·hover·끌기·트랙·테두리를 paint에 실제 제출한 색과 토큰으로 단정. 기본 thumb alpha < 1 |
| 11 | `fifty_thousand_row_drag_has_bounded_work_and_reports_frame_cpu`: 120회 끌기 프레임, 생성 수는 ceil(240/32)+4=12 이하 및 paint 행 수+4 이하. 마지막 행 49,999 확인. 시간은 아래 별도 기록 |
| 12 | `empty_zero_viewport_and_content_disappearing_during_drag`, `regular_empty_and_zero_viewport_clear_drag`: 0개·1개·0 viewport·작은 내용·끌기 중 내용 제거, 손잡이 없음/끌기 정리 |
| 13 | `docs/interfaces/hbs_ui.md`의 T071 추가 절: 사용 순서·표면·값 출처·조작·치수/토큰·키보드 판단·확장 경계·금지 가정 |
| 14 | 아래 사용자 점검표. 실제 창은 실행하지 않았고 견본은 빌드했다 |
| 15 | 아래 시험 수·시간·출처·후속 한 줄 |
| 16 | 최종 gate PASS. 변경은 `crates/hbs_ui/**`, `docs/interfaces/hbs_ui.md`뿐 |

## 설계 결정과 이유

1. `ScrollSource`가 출처 경계다. 현재 두 출처는 모두 GPUI의 같은 `ScrollHandle`을 공유하므로 새 offset이나 전체 항목 정보를 보관하지 않는다. 가변 높이 목록 추가 시 이 경계 내부에 별도 어댑터를 더할 수 있다. 사용하지 않는 ListState 구현은 없다.
2. 막대 canvas를 소유 영역 뒤의 절대 위치 형제로 배치한다. 소유 영역의 prepaint가 개수/크기/scroll_to_item을 반영한 뒤 막대 prepaint가 읽으므로 한 프레임 안에서 맞는다. 일반 영역 호출자는 이 배치 순서와 기존 키보드/포커스 표시를 제공해야 한다.
3. 끌기의 직전 포인터 좌표만 보관한다. 매 이동마다 최신 handle offset에 `pointer_delta × max_offset / thumb_travel`을 더한다. 바깥으로 움직여도 capture 단계에서 받으며 놓는 좌표까지 적용한다. 트랙은 mouse-down 한 번에 viewport만큼 움직이고 재실행 예약을 하지 않는다.
4. `BlockMouseExceptScroll` hitbox로 아래 행 클릭을 차단하되 휠은 원래 스크롤 영역에 전달한다. 막대에는 focus handle/Tab 자리/키 리스너가 없다. 끌기 시 hover 토큰을 쓰는 것은 T071의 자체 결정이다.
5. 양축의 모서리는 나중에 그린 축이 입력을 받는다(접점 문서에 명시). 트랙 끝 반 DIP의 clamp 시험은 축별로 분리했고, 양축 동시 표시는 끌기·휠·기하 시험에서 검증했다. 첫 실행에서 이 겹침을 세로 트랙으로 가정한 시험 좌표를 바로잡았다.
6. 최소 길이가 viewport 전체를 채우는 매우 작은 영역은 끌 여유가 없다. 0으로 나누지 않으며 기존 휠·키 이동은 유지한다. 폭 자체가 0.5rem보다 작으면 부모 폭 안으로 제한한다.

### 비용 측정

| 표본 수 | 중앙값 | 최댓값 | 프레임당 최대 생성 행 |
|---:|---:|---:|---:|
| 120 | 1.3549 ms | 1.8057 ms | 11 (시험 상한 12) |

gate 이후 같은 시험 바이너리의 해당 시험만 `--exact --nocapture`로 한 번 실행해 측정 출력을 얻었다(1 passed, 0.18s). 별도의 cargo나 실제 창을 병렬 실행하지 않았다.

조건: Rust 1.98.1 MSVC, debug 시험 바이너리, GPUI test-support, 논리 창 402×242 DIP(목록 내부 400×240), UI 16/내용 15, 행 32 DIP, `Row 00000` 형식의 글자, 50,000행. 손잡이의 208 DIP 이동을 120회로 나누었다. 각 가짜 마우스 이동 뒤 `Window::draw` 시작부터 arena 정리까지의 CPU 측 경과를 잰다. 시간으로 성공/실패를 단정하지 않는다. 외부 부하는 통제하지 않았다.

실제 Windows 창의 표시·프레임 간격·R1(p95/p99) 목표 충족을 확인한 값이 아니다. 애니메이션·타이머·유휴 폴링은 추가하지 않았다.

## gate 출력

최종 gate 112.90초, exit 0. 전체 774개 통과(문서 시험 포함), 실패/무시 0. 각 harness가 출력한 실행 시간의 합은 85.80초이며 빌드 시간은 제외한 값이다. hbs_ui는 기존 67개 + 신규 10개 = 77개 통과, 0.26초. `cargo build --locked -p hbs_ui --example gallery -j 4`로 사용자가 실행할 일반 견본 exe도 빌드했다(실행하지 않음).

최종 실행의 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
    Blocking waiting for file lock on package cache
    Blocking waiting for file lock on package cache
[gate] Architecture: 14 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-768daa0e673f40c68348c813e6c9c6e6.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

- 접점 3에 스크롤 막대를 추가 제안했다. 기존 T054·T055·T058·T068 절은 그대로다.
- 컴파일되는 사용 예: `crates/hbs_ui/examples/gallery.rs`. 창 없는 fixture: `crates/hbs_ui/src/scrollbar_tests.rs`.
- 다이어그램 `panel.rs`의 목록 생성 직후: `list.update(cx, |list, cx| list.set_scrollbar(true, cx));`. 세부 목록도 같은 방법으로 `detail_list.update(cx, |list, cx| list.set_scrollbar(true, cx));`를 추가한다.
- 원문 뷰의 `VirtualList` 생성 직후도 `list.update(cx, |list, cx| list.set_scrollbar(true, cx));` 한 줄이다. 해당 뷰의 지역 변수명에 맞춘다. 이 작업에서는 어느 뷰도 수정하지 않았다.

## 지시서와 다른 점, 남은 것

구현 범위 차이 없음. `VirtualList`에 기존 Page 키 처리가 없어서 막대를 켠 경우에만 추가했고, 기본 동작은 유지했다. 가변 높이 목록·메뉴/콤보 팝업·뷰/셸 활성화·실제 창 측정은 범위 밖으로 남겼다.

### 사용자 확인 필요 — 10분 점검표

실행 명령(PowerShell, 절대 경로):

```powershell
& 'D:\hbstudio-wt\dev-b\target\debug\examples\gallery.exe'
```

1. (2분) 왼쪽 5만 행 목록의 손잡이를 처음↔끝으로 여러 번 끈다. 멈칫함/끊김과 트랙 밖으로 움직였다 놓을 때의 종료를 본다. 행 선택과 기존 포커스가 바뀌지 않는지 본다.
2. (2분) 손잡이 위·아래 트랙을 한 번씩 누른다. 한 페이지 즉시 이동하고 계속 눌러도 반복하지 않는지 본다. 막대 위 휠, 목록의 Down/PageDown/End, 처음·가운데·끝 버튼 뒤 손잡이가 따라오는지 본다.
3. (1분) Light/Dark를 번갈아 고른다. 기본 손잡이 아래 글자가 비치는지, hover와 끄는 중의 색, 트랙과 테두리를 본다.
4. (2분) UI 12/16/24 버튼을 누른다. 폭·길이가 함께 커지고 잡기 쉬운지 본다. 사용자 환경에서 가능한 높은 DPI(예: 150%)에서도 확인한다. 이번 작업은 배율을 바꾸거나 실제 화면을 읽지 않았다.
5. (2분) 오른쪽을 아래로 넘겨 일반 영역 견본에서 세로·가로 막대를 각각 끈다. 내용 클릭 후 방향키/PageUp·Down/Home·End와 휠, 두 막대의 반영을 본다. 겹친 오른쪽 아래 모서리는 가로 막대가 입력을 받는다.
6. (1분) 왼쪽 빈 목록/5만 전환으로 손잡이의 사라짐/복귀를 본다. 견본을 닫는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

매니페스트·Cargo.lock·외부 의존 변경 없음. 자체 기하·상태기계·시험을 작성했다. GPUI API 패턴의 원출처는 `https://github.com/zed-industries/zed`, 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0: `crates/gpui/src/elements/{div,uniform_list,canvas}.rs`, `window.rs`, `app/test_context.rs`. 해당 파일 머리와 `crates/hbs_ui/NOTICE.md`에 고지했다. GPL 구현을 열거나 옮기지 않았다. 기존 다섯 색 토큰과 MIT 고지를 재사용했다. 자산 추가 없음.

## "연동 미검증"으로 둔 가정

없음. 도메인 연동을 다루지 않았다. 실제 화면·DPI·Windows 프레임 시간은 사용자 확인/후속 측정으로 명시했다.

## 매니저에게 요청

접점 3 추가분 리뷰와 뷰별 막대 활성화 후속 작업. 새 의존성·범위 밖 수정 요청은 없다.

## 사용자 지시

> [dev-b] T071 r1: D:\hbstudio-wt\coord\tasks\T071-kit-scrollbar\brief.md를 읽고 수행
