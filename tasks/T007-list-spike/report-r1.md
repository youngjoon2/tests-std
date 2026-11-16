# T007 r1 보고
- Instruction-Rev: 5
- task: T007-list-spike | round: 1 | status: partial
- branch: task/T007-list-spike | commit: 7defa1283d9c616e165429a55031929512a6fad7 | gate: PASS
- base: 77ecbcac72d0b715c82483aa9f8b8305d02a16e0

## 변경 요약

`spikes/list/`에 독립 워크스페이스를 만들었다. 고정 GPUI를 수정하지 않고 줄/카드 ×
5천/5만 목록, 실제 factory/paint 계수, 창 없는 시험, 자동 스크롤, profiler 원자료,
수동 점검 UI를 구현했다. release exe와 같은 폴더의 `list-checklist.md`를 제공한다.

gate는 지시서가 지정한 수용 기준 1·2·4·5의 빌드/PE/헤드리스 결과로 PASS다.
**S3 성능 목표 달성 판정은 아니다.** 최종 원자료 1,125개가 모두 가려짐으로 분류되어
성능 결론에서 제외했다. 실제 화면 표시 간격과 첫 scanout은 공개 API로 측정하지 못했다.
따라서 작업 전체는 partial이다. 실제 글자/휠/막대/정상 X 종료는 사용자 확인 필요다.

## 수용 기준별 근거

| 번호 | 결과와 근거 |
|---|---|
| 1 | Rust 1.98.1 MSVC에서 debug/release locked 빌드, locked 시험 10개 통과. 아래 출력 |
| 2 | 최종 PE OptionalHeader Subsystem=2(Windows GUI), `windows_subsystem="windows"`. AllocConsole/콘솔 생성 코드 없음. 바이너리를 읽어 e_lfanew+24+68의 UInt16으로 확인. 탐색기 직접 실행 시각 관찰은 사용자 확인 필요 |
| 3 | 같은 exe의 네 목록 버튼. 28px 고정 줄, 접힌 카드 및 1~32행 펼친 카드. 혼합 문자 fixture와 프레임 통계 UI. 코드/헤드리스로 확인, 실제 화면 가독성은 사용자 확인 필요 |
| 4 | `rows_5000_and_50000_create_only_visible_items_at_start_middle_end`, `cards_5000_and_50000_create_only_visible_items_at_start_middle_end`. 실제 factory 호출·paint 교차 검사. 여유분 +4, 독립 상한 26. 수치 아래 표 |
| 5 | `cold_distant_jumps_do_not_measure_the_prefix`, `scripted_pixel_traversal_reaches_last_item_in_all_four_lists`. 첫 draw 전부터 가운데/마지막을 요청하고 실제 paint 범위에 포함됨을 확인 |
| 6 | 자동 측정: 2초 일정 픽셀/초 전체 궤적, 연속 +800px 90프레임, 처음/가운데/끝 60프레임. 입력 합성 없음. `movement.csv`의 fast 네 장면 각각 90개, 연속 paint 위치 중복 0 |
| 7 | draw 시작→제출 종료 경과와 제출 간격의 n/중앙/p95/p99/max/주사 주기 초과 수 확보. 실제 화면 표시 간격은 미측정, 전 표본 가려짐. 요구의 화면 표시 부분 미완료 |
| 8 | 아래 5천/5만 비교표는 가려진 상태의 진단 자료로만 보존. 성능 결론에는 사용하지 않음. steady 경로와 전체 크기에 비례하는 width invalidation을 소스로 구분 |
| 9 | 네 목록 첫 관측 draw/present 쌍까지의 시간을 기록. 생성 포함. 실제 첫 표시 시각은 미확인이고 초기 unmatched draw 1건을 숨기지 않음 |
| 10 | `list-checklist.md`: 실행 경로, 네 목록·휠·막대·통계·재측정·파일 전달·X 종료를 약 5분에 확인 |
| 11 | 아래 M1 결론에 방식·GPUI 소스 위치·5만 시험·제약 기록 |
| 12 | 아래 재현 명령과 README. 자동 재측정은 같은 exe 시작 또는 UI 버튼 |
| 13 | 띄운 PID 67872, 33232를 경로 일치 확인 후 각각 종료. 두 번 모두 해당 PID 잔류 0. 외부 앱/프로세스는 종료하지 않음 |

1000×600 DIP 헤드리스 창, 28px 최소 항목 높이에서 실제 생성 호출 수:

| 목록 | 처음 | 가운데 | 마지막 | 허용 조건 |
|---|---:|---:|---:|---|
| 줄 5천 | 24 | 24 | 24 | 보이는 수 +4 이하, 전체 상한 ceil(600/28)+4=26 |
| 줄 5만 | 24 | 24 | 24 | 동일 |
| 카드 5천 | 6 | 4 | 4 | 동일 |
| 카드 5만 | 6 | 2 | 3 | 동일 |

대표 행 측정의 중복 생성도 센다. 보이는 수는 항목 canvas와 GPUI content mask의 양의
교차로 얻는다. 카드 길이가 다르므로 카드 두 크기의 정확한 생성 수가 같은 것을 요구하지
않고 동일한 상한을 검증한다. 별도 시험에서 작은 native 픽셀 이동/복귀를 검증한다.
fast 시험은 네 조합의 360프레임 모두 실제 첫 paint 항목/좌표 변화와 +4 상한을 확인한다.
최종 실제 실행의 movement 기록에서도 상한 위반은 0건이다.

## 설계 결정과 이유

### 목록·데이터·자동 이동

`lists.rs`: 원문 형태 줄은 uniform_list, 가변 카드는 ListState/list다. 생성 시 가짜 문자열과
fixture 누적 높이를 준비하고 render에서는 현재 보이는 항목만 만든다. 본문 문자열 32개는
공유한다. 카드의 시간 의미는 "미확정"이다. 실제 TC나 장비 값을 읽지 않는다.

먼 위치는 줄의 strict scroll_to_item과 카드의 ListOffset(item_ix, offset_in_item) 앵커로
요청한다. 앞부분 높이를 알아야 하는 scroll_to_reveal_item은 쓰지 않는다. GPUI에 정확한
fixture 높이를 주입하지 않는다. 미측정 카드 높이는 0이고 막대는 측정된 총높이만 반영한다.
새 카드 측정으로 막대 크기/위치가 변하며 drag_started/ended 동안 추정 총높이가 고정된다.
이 막대가 전체 5만 카드에 대한 비례 위치를 제공한다고 주장하지 않는다.

자동 steady는 fixture 총 픽셀 거리를 2초에 통과하는 일정 속도 궤적을 프레임 시각마다
샘플링한다. 빠른 장면은 40% 위치에서 +800px씩 90회다. jump는 처음/가운데/마지막을
60회 번갈아 요청한다. 실제 휠·막대 사건을 재현한 것은 아니다. 초기 구현의 빠른 장면은
native scroll_by를 썼으나 미측정 높이 0 때문에 끝으로 건너뛰어 정지한 프레임을 섞을 수
있어 fixture 궤적으로 바꿨고, 실제 이동 여부를 검증하는 시험·movement 기록을 추가했다.
원래 native 동작은 수동 ↑/↓·휠과 작은 픽셀 이동 시험에 남아 있다.

초기 데이터·ListState 생성은 목록 교체 시 수행한다. 이는 foreground 초기 준비 비용이며
steady draw 비용에 포함되지 않는다. 첫 관측 제출 시간에는 포함한다. M1의 백그라운드
문서 준비 설계를 대신하는 제품 구현은 아니다. 유휴에서는 다음 프레임을 계속 예약하지 않는다.
파일 IO는 측정 종료 후 worker에서 수행한다. 새 설정·환경 변수·옵션·의존 경로 없음.

### 계측 정의와 조건

`metrics.rs`가 profiler::FrameTimingCollector로 Draw/Present를 짝짓는다.
CPU 측 경과 = draw_start→present_end의 elapsed wall time이다. layout/prepaint/paint와
DirectX 제출, 스케줄링·제출 대기를 포함한다. OS의 순수 thread CPU 시간은 아니다.
간격 = 같은 장면/가시성/활성/크기의 연속된 새 프레임 present_end 차이다.
**모니터 scanout 간격이나 실제 표시 완료 시각이 아니다.** 표시 시각을 얻는 공개 접점은
확인하지 못했다. GPUI profiler 자체의 프레임 예산 기본값은 쓰지 않고 실제 reported
refresh_interval과 엄격한 `>`로 비교한다. 작은 jitter도 초과에 포함되며 손실 프레임
판정으로 해석하지 않는다. 백분위 nearest rank, 짝수 중앙값 두 값 평균이다.

- 최종 실행: release, SHA-256 `6B98433D99549B08003DA79CFCD46BD7D26A4EAC1888AD2D73EBCE034EA48946`.
- GPUI viewport: 1180×850 DIP. 측정 목록 영역 크기는 movement.csv의 viewport_dip.
- reported 주사 주기: 모든 표본 16.666667ms, 약 60Hz. VRR이면 GPUI가 최대 주기를 보고하는 계약이다.
- 모든 표본 active=true, `covered_rect_overlap`. 가려진 측정은 결론에 사용하지 않는다.
- 프로그램 내부의 읽기 전용 EnumWindows + GetWindow(GW_HWNDPREV), 창 사각형·cloaked 상태로
  자기 client와 위 창의 겹침을 보수적으로 관측했다. GPUI의 숨겨진 0×0 helper HWND는 제외한다.
  투명/비직사각형 창은 가려짐으로 과도하게 분류할 수 있고, 프레임 직후 표본이므로 원자적인
  가시성 증명이 아니다. 다른 창 제목·프로세스 이름은 프로그램에서 수집하지 않았다.
- 창 활성화/입력 합성 없음. GPUI Windows visibility는 덮인 창을 감지하지 못하므로 단독으로 쓰지 않았다.
- 다른 시스템 부하는 통제/식별하지 않았다. 측정 중 이 작업의 빌드·시험은 실행하지 않았다.
  profiler, 통계 UI, 직후 가시성 조회 자체의 오버헤드가 있다. 조회/집계는 draw 구간 밖이지만
  제출 간격에는 영향을 준다.
- 최종 원자료: `D:\hbstudio-wt\dev-b\target\t007-list\run-1794841302388-33232\`의
  `frames.csv`, `movement.csv`, `summary.md`, `conditions.txt`.
- 완성 쌍 1,125, unmatched draw 1, unmatched present 0. 초기 unmatched draw는 첫 실제
  표시를 증명하지 못하는 이유다. 없는 시간을 0으로 만들지 않았다.
- 초기 점검 실행 67872의 자료도 target에 남지만 최종 수치에 섞지 않았다.

첫 관측 draw/present 쌍 종료까지의 시간(실제 첫 화면 표시 시간은 미확인):

| 목록 | ms | 포함 범위 |
|---|---:|---|
| 줄 5천 | 483.893 | main 시작→관측 제출. 플랫폼/창 초기화·데이터 생성 포함 |
| 줄 5만 | 12.096 | 목록 전환 시작→관측 제출. 데이터/메타데이터 생성 포함 |
| 카드 5천 | 7.012 | 동일 |
| 카드 5만 | 31.696 | 동일 |

5천/5만 CPU 측 경과 중앙값 비교(단위 ms, **전부 가려짐 — 성능 결론에서 제외**):

| 종류 | 장면 | 5천 | 5만 |
|---|---|---:|---:|
| 줄 | steady | 1.866 | 1.987 |
| 줄 | fast | 2.000 | 2.002 |
| 줄 | jump | 2.029 | 1.854 |
| 카드 | steady | 1.507 | 1.554 |
| 카드 | fast | 1.484 | 1.460 |
| 카드 | jump | 1.411 | 1.454 |

차이의 원인을 위 가려진 수치로 추론하지 않는다. 소스에서 확인한 steady 경로는 가시 범위의
요소 생성과 SumTree 탐색이다. 반면 첫 layout/너비 변경에는 전체 항목 메타데이터 순회가
있으며, 초기 프레임과 steady 비용을 섞으면 규모 효과를 오판할 수 있다.

### 장면별 원자료 집계

아래 표 전체가 가려짐으로 분류된 진단 자료다. 화면 표시 간격은 모든 장면에서 미측정이다.

| Scene | Visibility | Active | Metric | n | Median ms | p95 ms | p99 ms | Max ms | > refresh | Refresh unknown |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| cards-5000/fast | covered_rect_overlap | true | CPU elapsed | 90 | 1.484 | 2.246 | 2.699 | 2.699 | 0 | 0 |
| cards-5000/fast | covered_rect_overlap | true | Submission interval | 89 | 16.645 | 18.386 | 19.782 | 19.782 | 43 | 0 |
| cards-5000/jump | covered_rect_overlap | true | CPU elapsed | 60 | 1.411 | 2.299 | 3.125 | 3.125 | 0 | 0 |
| cards-5000/jump | covered_rect_overlap | true | Submission interval | 59 | 16.652 | 18.340 | 22.379 | 22.379 | 29 | 0 |
| cards-5000/steady | covered_rect_overlap | true | CPU elapsed | 122 | 1.507 | 2.387 | 2.976 | 3.138 | 0 | 0 |
| cards-5000/steady | covered_rect_overlap | true | Submission interval | 121 | 16.610 | 18.507 | 19.723 | 20.913 | 56 | 0 |
| cards-5000/warmup | covered_rect_overlap | true | CPU elapsed | 10 | 1.064 | 2.547 | 2.547 | 2.547 | 0 | 0 |
| cards-5000/warmup | covered_rect_overlap | true | Submission interval | 9 | 16.567 | 17.644 | 17.644 | 17.644 | 4 | 0 |
| cards-50000/fast | covered_rect_overlap | true | CPU elapsed | 90 | 1.460 | 2.041 | 8.842 | 8.842 | 0 | 0 |
| cards-50000/fast | covered_rect_overlap | true | Submission interval | 89 | 16.716 | 19.426 | 35.220 | 35.220 | 46 | 0 |
| cards-50000/jump | covered_rect_overlap | true | CPU elapsed | 60 | 1.454 | 1.917 | 2.756 | 2.756 | 0 | 0 |
| cards-50000/jump | covered_rect_overlap | true | Submission interval | 59 | 16.511 | 19.028 | 21.436 | 21.436 | 25 | 0 |
| cards-50000/steady | covered_rect_overlap | true | CPU elapsed | 121 | 1.554 | 2.562 | 4.467 | 8.620 | 0 | 0 |
| cards-50000/steady | covered_rect_overlap | true | Submission interval | 120 | 16.663 | 19.407 | 21.514 | 32.570 | 60 | 0 |
| cards-50000/warmup | covered_rect_overlap | true | CPU elapsed | 10 | 1.200 | 8.472 | 8.472 | 8.472 | 0 | 0 |
| cards-50000/warmup | covered_rect_overlap | true | Submission interval | 9 | 16.274 | 17.817 | 17.817 | 17.817 | 3 | 0 |
| rows-5000/fast | covered_rect_overlap | true | CPU elapsed | 90 | 2.000 | 2.566 | 3.664 | 3.664 | 0 | 0 |
| rows-5000/fast | covered_rect_overlap | true | Submission interval | 89 | 16.665 | 18.253 | 19.755 | 19.755 | 44 | 0 |
| rows-5000/jump | covered_rect_overlap | true | CPU elapsed | 60 | 2.029 | 3.073 | 3.906 | 3.906 | 0 | 0 |
| rows-5000/jump | covered_rect_overlap | true | Submission interval | 59 | 16.676 | 18.935 | 21.034 | 21.034 | 30 | 0 |
| rows-5000/steady | covered_rect_overlap | true | CPU elapsed | 122 | 1.866 | 2.425 | 2.820 | 3.319 | 0 | 0 |
| rows-5000/steady | covered_rect_overlap | true | Submission interval | 121 | 16.405 | 20.832 | 22.339 | 23.026 | 55 | 0 |
| rows-5000/warmup | covered_rect_overlap | true | CPU elapsed | 9 | 1.102 | 5.821 | 5.821 | 5.821 | 0 | 0 |
| rows-5000/warmup | covered_rect_overlap | true | Submission interval | 8 | 16.892 | 18.309 | 18.309 | 18.309 | 5 | 0 |
| rows-50000/fast | covered_rect_overlap | true | CPU elapsed | 90 | 2.002 | 2.764 | 3.059 | 3.059 | 0 | 0 |
| rows-50000/fast | covered_rect_overlap | true | Submission interval | 89 | 16.729 | 19.326 | 22.517 | 22.517 | 46 | 0 |
| rows-50000/jump | covered_rect_overlap | true | CPU elapsed | 60 | 1.854 | 2.403 | 2.554 | 2.554 | 0 | 0 |
| rows-50000/jump | covered_rect_overlap | true | Submission interval | 59 | 16.731 | 18.150 | 18.437 | 18.437 | 31 | 0 |
| rows-50000/steady | covered_rect_overlap | true | CPU elapsed | 121 | 1.987 | 2.632 | 3.965 | 4.701 | 0 | 0 |
| rows-50000/steady | covered_rect_overlap | true | Submission interval | 120 | 16.610 | 18.922 | 19.755 | 19.787 | 58 | 0 |
| rows-50000/warmup | covered_rect_overlap | true | CPU elapsed | 10 | 1.156 | 2.281 | 2.281 | 2.281 | 0 | 0 |
| rows-50000/warmup | covered_rect_overlap | true | Submission interval | 9 | 16.582 | 19.382 | 19.382 | 19.382 | 4 | 0 |

### M1 위젯 키트를 위한 결론

근거는 모두 `https://github.com/zed-industries/zed`의 고정 커밋
`e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0 GPUI 계열이다.

| 용도/동작 | 근거 경로·행 | 결론 |
|---|---|---|
| 고정 줄 | `crates/gpui/src/elements/uniform_list.rs:473–513,661–682` | visible range만 생성, 대표 행 두 번 측정. M1 원문/고정 높이 목록에 사용할 후보. 5만에서도 헤드리스 생성 상한 유지 |
| 가변 카드 | `crates/gpui/src/elements/list.rs:664–678,1078–1125,1194–1228` | 번호 앵커 + SumTree + viewport만 측정. cold jump/5만 생성 상한 확인 |
| 미측정 높이/막대 | `list.rs:745–801,1667–1679` | unknown=0, 측정된 높이 기반 막대. 전체 문서의 안정적인 비례 막대에는 불충분 |
| 너비 변경 | `list.rs:1559–1574` | 첫 layout와 너비 변경에서 모든 높이·힌트를 지우는 O(N). PF-1을 항상 만족한다고 할 수 없음 |
| 초기 높이 힌트 | `list.rs:347,375–395` | uniform hint를 줘도 첫 layout에서 지워짐. measure_all로 해결하면 O(N) 렌더 비용이라 채택하지 않음 |
| 계측 수집 | `crates/gpui/src/profiler.rs:790–982,1617–1655` | draw/present 원자료 공개 API 사용 |
| 프레임 순서 | `crates/gpui/src/window.rs:2008–2043,3660,3836` | next-frame에서 직전 완료 프레임 수집 후 다음 장면 요청 |
| 실제 표시 | `crates/gpui_windows/src/directx_renderer.rs:245–253` | Present(0) 호출 종료만 관측. scanout은 미확인 |
| 가려짐 | `crates/gpui_windows/src/window.rs:259–268` | GPUI visible만으로 다른 창의 가림을 알 수 없음 |

가변 목록의 번호 이동·가상 생성은 5만에서 확인했다. 안정적인 전체 막대, 너비 변경의
전체 순회 제거, 실제 표시 완료 계측은 미해결이다. 외부 높이 색인/별도 가변 가상화,
측정 힌트 유지·개별 높이 갱신 접점이 다음 검토 후보다. 공개 API만으로 모든 대안이
불가능하다고 증명한 것은 아니다. GPUI 수정/포크는 하지 않았고 별도 승인 판단에 남긴다.

Windows 관측 API 의미는 Microsoft 공식
[GetWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindow),
[EnumWindows](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-enumwindows)를 확인했다.
EnumWindows의 열거 순서를 가정하지 않고 GetWindow의 명시적 Z-order 관계를 사용한다.

### 재현 명령

```powershell
Set-Location D:\hbstudio-wt\dev-b
. .\ops\env.ps1
Set-Location spikes\list
cargo build --locked
cargo build --locked --release
cargo test --locked
..\..\target\release\hbstudio-list-spike.exe
```

실행 시 자동 측정한다. 사용자 창을 앞에 둔 상태의 재측정은 `자동 측정 다시 실행` 버튼.
화면을 읽는 도구 없이 프로그램 출력 파일로 결과를 검증한다. 최종 exe는 커밋한 소스로
빌드·측정했으며 이후 소스 변경은 없다.

## gate 출력

독립 스파이크라 main gate 대신 지시서의 명령을 실행했다. 최종 출력 끝부분:

```text
> cargo build --locked
   Compiling hbstudio-list-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\list)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.69s
> cargo build --locked --release
   Compiling hbstudio-list-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\list)
    Finished `release` profile [optimized] target(s) in 4.13s
> cargo test --locked -- --nocapture
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.87s
> cargo clippy --locked --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.18s
> cargo clippy --locked --bin hbstudio-list-spike -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.42s
> cargo fmt --check -- --config newline_style=Unix
(no output, exit 0)
> git diff --cached --check
(no output, exit 0)
Final PE subsystem=2
Owned PID 33232 remaining=0
rows-5000/fast n=90 repeated=0
rows-50000/fast n=90 repeated=0
cards-5000/fast n=90 repeated=0
cards-50000/fast n=90 repeated=0
Runtime bound violations=0
CR-byte files=0
Base packages=637 final packages=638
```

`cargo test --locked` 자체도 중간 통합의 9개 시험에서 통과했고, 최종은 출력 확인용
`--nocapture`만 더해 새 fast 시험까지 10개를 실행했다. OS 창/입력/네트워크/sleep을
시험에서 쓰지 않았다. 실패를 숨기는 ignore/allow는 없다.

작업 중 실패와 수정:

```text
error: cannot update the lock file ... because --locked was passed to prevent this
     Locking 1 package to latest Rust 1.98.1 compatible version
      Adding hdrhistogram v7.6.0
error: failed to download `hdrhistogram v7.6.0`
Caused by: attempting to make an HTTP request, but --offline was specified
error[E0282]: type annotations needed for `&_` (scrollbar MouseDownEvent listener)
error[E0277]: the trait bound `ElementId: From<(&str, i32)>` is not satisfied
error: manual implementation of `.is_multiple_of()`
```

승인된 profiler feature의 전이 패키지를 통상 cargo 다운로드로 받았고, event 타입/id 타입,
is_multiple_of를 수정했다. 최종 locked 검증은 모두 성공했다. 소스 확인 중 보조 작업의
한 env 호출이 캐시 cwd에서 실행되어 GNU 툴체인 동기화가 시작되었으나 즉시 중단했다.
그 위치에서 빌드하지 않았고 env 스크립트는 고치지 않았다. 실제 검증은 모두 dev-b에서
env의 Rust 1.98.1 MSVC 확인 후 수행했다.

## 접점

제품 접점 변경·제안 없음. 내부 스파이크 API만 있다. 외부 모듈 fixture 없음.

## 지시서와 다른 점, 남은 것

- 실제 화면 표시 시각/간격은 미측정. 제출 시각을 대신 실제 표시로 부르지 않는다.
- 첫 observed paired submit은 얻었으나 초기 draw 1건은 짝이 없고 실제 첫 scanout은 미확인.
- 모든 최종 표본은 가려짐. S3의 프레임 손실 없음/5만 규모 성능 유지 결론을 내리지 않는다.
- 가변 카드 막대는 아직 그리지 않은 영역의 비례 위치를 제공하지 않는다. 너비 변경 O(N)도 남는다.
- 글자 가독성, 휠·막대 느낌, 탐색기 실행 관찰, X 정상 종료는 사용자 확인 필요.
- 화면 캡처·computer-use·키 입력·마우스·창 활성화 도구를 사용하지 않았다.
  **추가 제약 도착 전** 종료 확인 명령에서 `Get-Process -Id 67872`의
  `MainWindowTitle`을 한 번 읽어 `T007 virtual list spike`라는 값을 출력했다.
  읽은 창 정보는 이 제목 하나이며, 다른 창 목록/창 상태/이미지를 도구로 읽지 않았다.
  추가 제약 이후에는 창 속성을 도구로 읽지 않고 내부 기록/헤드리스만 사용했다.
- 프로세스 PID/실행 경로 조회·종료는 자기 PID에만 했다. 정상 X 종료를 강제 종료로 대체해
  검증했다고 주장하지 않는다. 설치, 다른 앱 실행, 실제 AI 프로세스, hilbench 실행·탐색 없음.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 직접 의존성 gpui/gpui_platform 두 개, 승인된 동일 전체 rev. gpui의 profiler를 production에,
  test-support를 dev-dependency에 켰다. profiler 원자료 및 TestPlatform 사용 목적이다.
- lock은 `task/T004-ime-input:spikes/ime/Cargo.lock`에서 시작했다. root package 이름 변경과
  hdrhistogram 7.6.0 추가. 전체 637→638 package(자기 package 포함), 외부 637개.
  기존 브랜치나 lock은 수정하지 않았다. 추가 patch/rustflags/다른 직접 크레이트 없음.
- main.rs의 창 수명 패턴은 같은 커밋의 gpui/examples/{hello_world,on_window_close_quit}.rs,
  list_tests.rs의 TestAppContext/draw 패턴은 gpui/src/{window.rs,elements/list.rs}에서 참고·변형했다.
- lists.rs/metrics.rs는 Apache GPUI 공개 API를 참고한 자체 fixture/막대/계측 구현이다.
  native.rs는 공식 Windows ABI를 선언한 자체 관측 코드다.
- 각 해당 파일 머리와 README 양쪽에 저장소·rev·경로·Apache-2.0 출처를 남겼으며
  LICENSE-GPUI-APACHE 전문을 포함했다. GPL 크레이트 소스는 열지 않았다.

## "연동 미검증"으로 둔 가정

hilbench와 무관하므로 assumed-contract 제안 없음. GPUI 표시·가시성·실제 입력의 미확인은
위와 같이 별도로 표시했다. 장비 동작이나 명령 시간 의미를 추측하지 않았다.

## 매니저에게 요청

1. 점검표로 실제 사용자 화면과 가려지지 않은 재측정 자료를 받아 달라. 현재 결과로 S3 성능
   판정이나 ms 기준을 확정하지 않는다.
2. M1 가변 목록의 전체 높이/막대와 너비 무효화 전략을 별도 과제로 다뤄 달라.
3. 실제 표시 간격이 반드시 필요하면 표시 완료 timestamp를 얻을 접점을 별도로 정해야 한다.
   이번 spike의 제출 계측을 그 값으로 승인해 해석하지 않는다. 포크 결정은 요청하지 않았다.

## 사용자 지시

> [dev-b] T007 r1: D:\hbstudio-wt\coord\tasks\T007-list-spike\brief.md를 읽고 수행

> [dev-b] T007 추가 제약(매니저): 화면이나 창을 읽는 도구를 쓰지 않는다. computer-use의 창 목록, 창 상태 읽기, 스크린샷이 모두 해당한다. 창이 떴는지와 무엇이 보이는지는 프로그램 안의 기록과 창 없는 시험으로만 확인하고, 눈으로 봐야 하는 것은 사용자 확인 필요로 남긴다. 이번 작업에서 이미 그런 도구를 썼다면 무엇을 읽었는지 보고서에 적는다.
