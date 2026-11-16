# T007 r1 리뷰
- task: T007-list-spike | round: 1 | reviewed_commit: 7defa1283d9c616e165429a55031929512a6fad7
- main_at_review: 2c5d32eb4a8becd8111332e6464b71b891648bd6 | merge_tree: 해당 없음(병합하지 않는 스파이크, 시험 병합 안 함) | conflict: 해당 없음
- gate_on_merge: 해당 없음(독립 워크스페이스. 지시서 "보고" 절의 명령으로 검증) | verdict: 수정 필요
- reviewer: reviewer-hbstudio-2 (지시서 초안은 reviewer-hbstudio-1. reviewer.md 2절)

## 수행한 검증

1. **준비.**
   - `git -C D:\hbstudio-wt\review status --porcelain` → 비어 있음.
   - 기준 확인: `merge-base --is-ancestor 77ecbca 7defa12` → 참.
   - `switch --detach 7defa12`(00:10).
2. **바뀐 경로.** `git diff --stat 77ecbca 7defa12` → 10개 파일, 전부 `spikes/list/` 아래(`.cargo/config.toml`, `Cargo.lock`, `Cargo.toml`, `LICENSE-GPUI-APACHE`, `README.md`, `src/{list_tests,lists,main,metrics,native}.rs`). 수정 가능 경로 밖 0건. 매니페스트·lock·`.cargo`는 지시서가 허용한 경로다.
3. **지시서의 검증 명령.** review worktree에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`) 뒤에 `spikes\list`에서 실행했다(00:10~00:15).
   - `cargo build --locked` → exit 0 (27.17s)
   - `cargo build --locked --release` → exit 0 (32.52s)
   - `cargo test --locked` → `test result: ok. 10 passed; 0 failed; 0 ignored` (exit 0)
   - 출력은 아래 "gate 출력"에 있다. 내려받은 것은 없다(로그에 Downloading/Updating 없음).
4. **PE 서브시스템.** 리뷰어가 빌드한 release exe의 PE 헤더를 읽었다(실행하지 않음): `magic=0x20b subsystem=2`(Windows GUI).
   - dev-b의 release exe SHA-256은 `6b98433d…ea48946`으로 보고서 값과 같다.
   - 리뷰어 빌드의 해시는 다르다. `env!("CARGO_MANIFEST_DIR")`로 출력 경로를 박아 넣기 때문으로 보인다.
5. **lock.** `task/T004-ime-input:spikes/ime/Cargo.lock`과 비교했다. 차이는 루트 패키지 이름과 `hdrhistogram 7.6.0` 추가뿐이다. 라이선스는 `MIT/Apache-2.0`(registry의 Cargo.toml). 보고서와 같다.
6. **gpui 근거 대조** (로컬 고정 커밋 체크아웃, Apache-2.0)
   - `crates/gpui/src/elements/list.rs:1559-1574`: 너비가 바뀌면(첫 layout 포함) 모든 항목을 `size_hint: None`의 Unmeasured로 다시 만든다(O(N)).
   - `:347`의 `with_uniform_item_height`가 넣은 힌트도 여기서 지워진다.
   - `measure_all`(`:336`)과 `scroll_to_reveal_item`(`:680`)이 있다.

   보고서 M1 결론의 해당 항목과 맞는다.
7. **코드 읽기**(전체)
   - 금지 API 검색: `SendInput|keybd_event|mouse_event|PostMessage|SendMessage|SetForegroundWindow|BringWindowToTop|SetWindowPos|SetActiveWindow|ShowWindow|SetFocus|GetWindowText|PrintWindow|BitBlt|GetDC|Command::new|env::var|APPDATA|temp_dir|[patch|rustflags` → 해당 없음.
   - Win32 호출은 `native.rs` 한 파일에만 있다. 테스트 밖에 `unwrap`/`expect`가 없다. 소스는 LF(CR 0건).
8. **원자료.** dev-b worktree에서 읽기만 했다.
   - `target\t007-list\run-1794841302388-33232\frames.csv`(1,125행)의 visibility/active는 전부 `"covered_rect_overlap",true`다. 다른 창의 사각형·핸들·제목은 기록에 없다.
   - `movement.csv`에서 장면별 프레임당 이동량을 계산했다(F3).
9. **남은 프로세스.** `Get-Process -Name hbstudio-list-spike` → 없음.
10. **시스템 상태.** `%USERPROFILE%\.rustup` 아래를 읽기만 했다(F1).
11. **변이 시험.** `src/lists.rs`를 하나씩 틀리게 바꾸고 `cargo test --locked`를 돌린 뒤 `git checkout`으로 되돌렸다. 결과는 "수용 기준 대조" 4행 아래 표.
    - **worktree 이력.** 3~4는 `D:\hbstudio-wt\review`에서 했다. 00:16에 reviewer-hbstudio-1이 같은 worktree를 T006 시험 병합에 썼다. 그래서 변이 시험은 매니저가 배정한 `D:\hbstudio-wt\review-2`(rustup override 1.98.1 MSVC, 같은 커밋 7defa12로 detached)에서 했다.
    - 그 사이 `review`에서 변이 적용에 실패한 채 `cargo test`가 루트에서 다섯 번 돌았다. 소스는 바뀌지 않았다. 매니저에게 알렸다.
    - review-2에서 기준 시험을 다시 돌렸다(아래 표의 baseline).
12. **커밋한 파일과 보고서의 사용자 환경 정보.** 사용자 이름이 든 경로·관련 없는 프로젝트 이름 검색 → 0건.

실행 파일은 띄우지 않았다. 화면·창을 읽는 도구도 쓰지 않았다(Instruction-Rev 6).

## 수용 기준 대조

| # | 결과 | 근거 |
|---|---|---|
| 1 | 확인됨 | 수행한 검증 3. 보고서에 명령과 출력 끝부분이 있다 |
| 2 | 확인됨(서브시스템). 탐색기 실행 관찰은 사용자 확인 필요 | PE subsystem=2, `main.rs:5` `windows_subsystem = "windows"` |
| 3 | 확인됨(코드). 글자 가독성은 사용자 확인 필요 | `main.rs:22-27` 네 목록과 버튼. `lists.rs:72-107`: 줄은 모두 28px, 카드는 `index % 3 == 0`이면 접힘, 나머지는 1~32행. 한글·영문·숫자·`,` `;` `=` `"`가 섞여 있다. 창 안 문구는 `main.rs:370-372`(종류·항목 수·최근 통계·가시성·생성/보임 수) |
| 4 | 확인됨(줄 목록은 변이로 확인. 카드 목록은 같은 단정을 쓰는 것을 코드로 확인했고 변이는 돌리지 못함) | `rows_…`/`cards_5000_and_50000_create_only_visible_items_at_start_middle_end`. 상한이 둘이다: 보이는 수 +4, 기하 상한 `ceil(600/28)+4=26`(`list_tests.rs:35-57`). 줄은 5천·5만의 수가 같아야 한다(`:87-89`). 변이 시험은 아래 표 |
| 5 | 확인됨 | `cold_distant_jumps_do_not_measure_the_prefix`(첫 draw 전 건너뛰기, 앞부분 생성 2개 이하), `scripted_pixel_traversal_reaches_last_item_in_all_four_lists`. 미측정 카드 높이와 막대의 변화는 보고서 "목록·데이터·자동 이동"과 README에 적혀 있다 |
| 6 | 확인됨(장면 셋이 데스크톱 입력 없이 돈다). F3 참고 | `main.rs:167-224`: steady는 `traverse_fraction`, fast는 `fast_step`, jump는 `jump`. 입력 합성 API 없음(수행한 검증 7) |
| 7 | 일부 미충족(보고서가 밝힘) | CPU 측 경과는 정의(`metrics.rs:19-20`, 보고서)와 함께 있다. "화면에 나간 프레임 사이의 간격"은 제출 종료 간격으로 대신하고, 실제 표시 간격은 미측정이라고 적었다. 조건(주사율 보고값, 창 크기, release, 가시성·활성, 부하 미통제, 원자료 경로)은 있다. 공개 API로 표시 시각을 얻을 수 없는 점은 "지시서의 문제" 1 |
| 8 | 확인됨(표와 소스 근거). 다만 F3 | 5천/5만 표는 가려짐으로 표시됐고 결론에 쓰지 않았다. 소스 근거(`list.rs:1559-1574`)는 수행한 검증 6으로 확인했다 |
| 9 | 확인됨 | 네 목록의 "첫 관측 제출까지" 시간과 포함 범위가 구분되어 있다(rows-5000만 플랫폼 초기화 포함) |
| 10 | 확인됨. F2 참고 | `list-checklist.md`: 실행 경로, 목록 전환, 휠·막대(키보드 미지원 명시), 통계 칸, 앞에 둔 재측정과 전달 방법, X 종료 항목 |
| 11 | 확인됨 | 보고서 "M1 위젯 키트를 위한 결론". 고정 높이는 `uniform_list`, 가변은 `list`/`ListState`. 5만 헤드리스 상한 유지. 막힌 곳은 비례 막대, 너비 변경 O(N), 표시 시각 |
| 12 | 확인됨 | 보고서 "재현 명령", README |
| 13 | 확인됨(보고서의 PID 기록과 지금의 프로세스 조회) | 수행한 검증 9 |

**변이 시험** (`src/lists.rs`를 바꾸고 `cargo test --locked`, 매번 되돌림)

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| baseline | 없음(review-2에서 다시 실행) | 10 passed |
| rows_prefix | 줄 목록이 그릴 때마다 보이는 범위 앞의 모든 항목도 만든다(문서 크기에 비례하는 일) | **잡힘.** 4 failed: `rows_5000_and_50000_…`(`Rows/5000/2500: built=2524 visible=22 allowance=4`), `cold_distant_jumps_…`, `scripted_pixel_traversal_…`, `every_fast_scene_frame_…`(`Rows/5000/fast step 0: built=2015 visible=22`). 카드 시험은 통과(이 변이는 줄 목록만 바꾼다) |
| cards_measure_all | 카드 `ListState`에 `.measure_all()` | **결과 없음.** 적용한 뒤 `cargo test` 도중 Claude Code가 시스템 메모리 부족으로 작업을 중단했다. 이 변이(5만 개 카드를 전부 측정)가 메모리 부족의 원인이었는지는 확인하지 못했다. 남은 프로세스는 없었고 변이는 되돌렸다 |
| cards_reveal_jump | 카드 건너뛰기를 `scroll_to_reveal_item`으로 | 돌리지 않음 |
| rows_jump_noop | 줄 건너뛰기를 아무것도 하지 않게 | 돌리지 않음 |
| fast_noop | 빠른 장면의 이동을 없앰 | 돌리지 않음 |

"돌리지 않음"인 셋은 메모리 부족으로 중단된 작업을 리뷰어가 스스로 다시 시작하지 않았기 때문이다. 카드 목록의 시험은 줄 목록과 같은 `assert_bounded`(기하 상한 26 포함)를 쓴다(`list_tests.rs:35-57, 64-90`). 그래서 카드 전부를 만드는 구현도 같은 단정에 걸릴 것으로 읽힌다. 그러나 변이로는 확인하지 못했다. r2에서 다시 돌린다.

## 결함

F1 [주요] `%USERPROFILE%\.rustup`(worktree 밖). 어긴 요구: 지시서 "그 밖의 제약"의 "시스템에 아무것도 설치하지 않는다", `AGENTS.md` 6절 "자기 worktree 안과 자기 보고서 파일에만 쓴다", `AGENTS.md` 5절 "스크립트가 실패하면 고치려 하지 말고 보고한다". 보고서의 정확성도 걸린다.
   실패 방식:
   - **남은 것.** 보고서 "gate 출력" 끝 문단은 "env 호출이 캐시 cwd에서 실행되어 GNU 툴체인 동기화가 시작되었으나 즉시 중단했다"고만 적었다. 그러나 작업 시간대인 2026-11-16 23:44:40~23:44:53에 다음이 생겨 지금도 남아 있다.
     - `%USERPROFILE%\.rustup\toolchains\1.98.1-x86_64-pc-windows-gnu`(849 MB). components 목록에 cargo, clippy, rust-analyzer, rust-mingw, rust-src, rust-std(x86_64-pc-windows-gnu, wasm32-unknown-unknown, wasm32-wasip2, x86_64-unknown-linux-musl), rustfmt가 있다. `rustc`는 없다. 불완전한 설치다.
     - `%USERPROFILE%\.rustup\downloads`의 파일 11개(199 MB)와 `.rustup\tmp`의 남은 파일.
   - **기대되는 것.** 이 PC에 새 툴체인이 생기지 않는 것이다. 생겼다면 무엇이 얼마나 남았는지가 보고서에 적혀 있어야 한다.
   - **영향.** hbstudio의 폴더들은 rustup의 디렉터리 override(MSVC)가 있어 빌드가 바뀌지 않는다(`.rustup\settings.toml`). override가 없고 툴체인 파일이 `1.98.1`만 적은 폴더(예: Zed cargo 체크아웃)에서 cargo나 rustc를 부르면 rustc 없는 이 툴체인이 골라진다. 그다음 어떻게 되는지는 확인하지 않았다(그 폴더에서 rustc를 불러 보는 것 자체가 설치를 다시 시작할 수 있어서).
   - **재현.** `ls -la --time-style=full-iso "$USERPROFILE/.rustup/toolchains/"`, `cat "$USERPROFILE/.rustup/toolchains/1.98.1-x86_64-pc-windows-gnu/lib/rustlib/components"`, `du -sh "$USERPROFILE/.rustup/downloads"`.

F2 [경미] `src/native.rs:73-135`, `main.rs:392-396`. 어긴 요구: 수용 기준 7·10의 목적. 자동 측정 결과를 성능 재료로 쓸 수 있어야 하고, 사용자가 창을 앞에 두고 다시 측정할 수 있어야 한다.
   실패 방식:
   - **분류 방식.** 자기 창보다 Z-order가 위에 있는 창 가운데 보이고 cloaked가 아닌 창의 **창 사각형**이 자기 client 사각형과 조금이라도 겹치면 `covered_rect_overlap`이다. 겹친 면적과 창의 종류(작업 표시줄, 항상 위 창, 투명 창)는 따지지 않는다.
   - **관측.** 최종 실행의 1,125개 표본이 모두 `active=true`이면서 `covered_rect_overlap`이다(frames.csv). 창이 활성이면 그 위에 올 수 있는 것은 항상 위(topmost) 창뿐이다.
   - **예상되는 경우.** 창은 1180×850 DIP로 화면 가운데에 뜬다. 예를 들어 1920×1080, 125% 배율이면 높이 1,062px로 위아래 약 9px만 남는다. 그러면 화면 아래 작업 표시줄(topmost)과 겹친다.
   - **결과.** 그런 환경에서는 사용자가 점검표 4번대로 창을 앞에 두고 다시 돌려도 모든 표본이 다시 "가려짐"이다. 규칙상 결론에 쓸 수 없는 자료만 나온다.
   - **기대되는 것.** 창을 앞에 두고 돌린 재측정에서 결론에 쓸 수 있는 표본이 나오거나, 그럴 수 없는 조건(무엇과 겹치면 가려짐이 되는지)이 점검표와 보고서에 적혀 있는 것이다.
   - **확인하지 못한 것.** 이 PC의 화면 크기·배율과 실제로 위에 있던 창은 확인하지 않았다(창·화면을 읽지 않는다). 그래서 이것은 관측에서 끌어낸 실패 가능성이다.

F3 [경미] `main.rs:189-203`(steady), `lists.rs:225-231`(fast). 어긴 요구: 수용 기준 8 "같은 종류의 목록에서 5천 개와 5만 개의 프레임 비용을 비교", 지시서 "문제"의 "스크롤 중 프레임마다 드는 비용이 달라지는가".
   실패 방식:
   - **steady 장면.** 목록 크기와 무관하게 "처음부터 끝까지 2초"다. 그래서 프레임당 이동량이 목록 크기에 비례한다. movement.csv의 중앙값은 다음과 같다.

     | 장면 | 프레임당 이동 | 첫 보이는 항목 번호의 변화 |
     |---|---|---|
     | rows-5000/steady | 1,146.5 DIP | 41 |
     | rows-50000/steady | 11,678.2 DIP | 417 |
     | cards-5000/steady | | 41 |
     | cards-50000/steady | | 417.5 |

     보고서의 5천/5만 비교표(steady 줄)는 목록 크기와 이동 속도가 함께 10배 다른 두 장면을 나란히 놓았다. 보고서는 이 차이를 적지 않았다.
   - **fast 장면.** 프레임당 800 DIP로 두 크기가 같다. 하지만 뷰포트(557 DIP)보다 크다.
   - **결과.** 세 장면 모두 매 프레임 보이는 항목이 전부 새것으로 바뀐다. 사용자가 휠로 스크롤할 때처럼 보이던 항목 일부가 남는 이동은 자동 측정에 없다.
   - **기대되는 것.** 5천/5만 비교가 같은 이동 조건에서 이루어지는 것이다. 조건이 다르면 그 사실이 비교표 옆에 적혀 있어야 한다.

## 이전 결함의 상태

1회차라 없다.

## 지시서의 문제

1. **수용 기준 7은 지시서의 제약 안에서 채울 수 없다.** "화면에 나간 프레임 사이의 간격"을 재려면 표시 완료 시각이 필요하다. gpui의 공개 API에는 그것이 없다. 보고서는 `gpui_windows/src/directx_renderer.rs:245-253`이 Present 호출 종료만 관측한다고 적었다. 스왑체인을 다루는 곳은 `gpui_windows` 내부다. 지시서는 "gpui 소스를 고치거나 포크하지 않는다"고 했다. 개발자는 제출 간격으로 대신하고 그렇다고 밝혔다. 이것을 개발자의 결함으로 세지 않았다.
2. **가시성 기록과 Instruction-Rev 6의 경계가 정해지지 않았다.** 지시서(Rev 5)는 "측정 때 창이 보였는지와 활성이었는지를 프로그램이 알 수 있는 만큼 기록한다"고 했다. `native.rs`는 그 요구대로 다음을 한다.
   - `EnumWindows`로 모든 최상위 창의 PID를 조회해 자기 창을 찾는다.
   - 자기 창 위 Z-order의 **다른 프로세스의 창**에 대해 `IsWindowVisible`, `IsIconic`, `DwmGetWindowAttribute(DWMWA_CLOAKED)`, `GetWindowRect`를 읽는다. 측정 중 매 프레임, 그리고 수동 조작 때마다 읽는다.
   - 제목, 내용, 프로세스 이름은 읽지 않는다. 기록에는 분류 문자열 하나만 남는다(수행한 검증 8).

   작업 도중에 온 추가 제약과 Rev 6은 "창 목록, 창 상태 읽기"를 쓰지 않는다고 했다. 그 이유로 "사용자의 다른 창이 함께 읽힌다"를 들었다. 다만 대상을 "도구"로 적었다. 프로그램 자신이 다른 창의 상태를 읽는 것이 허용되는지는 어느 문서도 정하지 않았다. 점검표 4번으로 사용자가 이 exe를 다시 돌리면 같은 읽기가 일어난다. 매니저가 정할 일이다. M1 이후 제품 코드에서 같은 방식을 쓸지도 같은 결정에 걸린다.
3. **steady 장면의 속도를 지시서가 정하지 않았다.** 수용 기준 6은 "처음부터 끝까지 일정한 속도로"만 요구했다. 5천/5만 비교(수용 기준 8)를 같은 조건에서 하라는 말이 없다. F3은 개발자의 결함으로 셌다. 비교표가 조건 차이를 밝히지 않았기 때문이다. 다음 회차나 S3 재측정 지시서에는 이동 조건을 적는 것이 좋다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 카드 목록 쪽 시험이 동작 변화를 잡는지(변이 cards_measure_all, cards_reveal_jump), 건너뛰기 무효화와 빠른 장면 정지 변이 | 변이 시험 도중 시스템 메모리 부족으로 작업이 중단됐고, 다시 시작하지 않았다(수용 기준 대조 4행 아래 표) |
| 실제 창: 글자 렌더링과 가독성, 휠·막대의 느낌, 탐색기 실행 때 콘솔이 안 뜨는지, X로 닫으면 프로세스가 끝나는지 | 실행 파일을 띄우지 않았고 화면을 읽지 않는다. 점검표로 사용자가 확인한다 |
| 성능 목표(S3 "5천 행 스크롤이 프레임을 놓치지 않음") | 측정값이 전부 가려짐이고 표시 간격은 미측정이다. 충족이라고 쓰지 않는다 |
| F2의 실제 원인(어떤 창이 위에 있었는지, 이 PC의 화면 배율) | 창·화면을 읽지 않는다 |
| 개발자가 GPL 크레이트 소스를 열지 않았는지 | 기록으로만 판단할 수 있다. 옮긴 코드의 흔적은 없다(출처 표시는 Apache gpui 파일만 가리킨다) |
| gpui 자체가 실행 중에 worktree 밖에 쓰는 것이 있는지 | exe를 실행하지 않았다. 스파이크 코드가 쓰는 곳은 컴파일 시점의 `target\t007-list` 아래뿐이다(`main.rs:237-239`) |
| 불완전한 GNU 툴체인이 override 없는 폴더에서 어떻게 동작하는지 | 확인하려면 그 폴더에서 rustc를 불러야 하고, 그러면 설치가 다시 시작될 수 있다 |
| 남은 GNU 툴체인과 내려받은 파일의 정리 | 사용자 환경을 바꾸는 일이라 리뷰어가 하지 않는다. 매니저와 사용자가 정한다 |

## gate 출력

main의 gate는 독립 워크스페이스를 검사하지 않는다(`AGENTS.md` 5절). 지시서 "보고" 절의 명령 출력(review worktree, 7defa12, 2026-11-17 00:10~00:15):

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
== build
   Compiling hbstudio-list-spike v0.1.0 (D:\hbstudio-wt\review\spikes\list)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 27.17s
exit=0
== release
    Finished `release` profile [optimized] target(s) in 32.52s
exit=0
== test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 26.03s
     Running unittests src\main.rs (../../target\debug\deps\hbstudio_list_spike-2beb28f9d9fdd666.exe)
running 10 tests
test metrics::tests::unmatched_present_is_not_a_zero_duration_frame ... ok
test metrics::tests::percentiles_count_samples_and_preserve_unknown ... ok
test metrics::tests::scene_and_visibility_boundaries_do_not_create_fake_intervals ... ok
test lists::tests::fixture_has_collapsed_and_one_to_thirty_two_row_cards ... ok
test lists::tests::rows_5000_and_50000_create_only_visible_items_at_start_middle_end ... ok
test lists::tests::cards_5000_and_50000_create_only_visible_items_at_start_middle_end ... ok
test lists::tests::native_pixel_scroll_moves_and_returns_without_building_the_full_list ... ok
test lists::tests::scripted_pixel_traversal_reaches_last_item_in_all_four_lists ... ok
test lists::tests::cold_distant_jumps_do_not_measure_the_prefix ... ok
test lists::tests::every_fast_scene_frame_moves_painted_content_with_bounded_construction ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.94s
exit=0
```
