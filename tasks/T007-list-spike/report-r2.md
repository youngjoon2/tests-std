# T007 r2 보고
- Instruction-Rev: 6
- task: T007-list-spike | round: 2 | status: done
- branch: task/T007-list-spike | commit: ede7cb10c0ab559571d22b44e057f4f38ef8c34c | gate: PASS

## 변경 요약

F1의 당시 명령·중단·잔여물 기록을 바로잡았다. F2의 다른 창 열거·조회 코드를 전부
제거하고 자기 GPUI 창 상태와 가림 미측정을 구분했다. F3은 두 목록 크기의 비교 장면을
동일한 실제 이동 위치로 맞추고 보이던 항목이 남는 steady 이동을 검증했다.
변경은 `spikes/list`의 소스 5개와 README뿐이며 의존성·설정 변경은 없다.

기준 커밋 `7defa1283d9c616e165429a55031929512a6fad7` 위에 새 커밋을 쌓았다.
기준 브랜치의 AGENTS는 Rev 5지만 이번 창에 직접 제공된 Rev 6과 fix-r2의 더 엄격한
다른 창 금지를 적용했다. AGENTS를 수정하거나 다른 브랜치에 커밋하지 않았다.
새 점검표는 `list-checklist-r2.md`이며 r1 보고서·점검표 원본은 수정하지 않았다.

## 수용 기준별 근거

| 기준/결함 | 근거 |
|---|---|
| F1 | 아래 당시 호출의 정확한 cwd/명령/Ctrl-C 이력, 현재 GNU·downloads·tmp 파일 크기와 components. 삭제·설치·환경 수정 없음 |
| F2 / 결정 2 | native.rs의 직접 Win32 ABI·unsafe·열거 제거. main은 `window.is_visible()`와 `is_window_active()`만 읽음. 화면·기록·점검표에 가림 미측정 명시 |
| F3 / 결정 3 | `equal_pixel_steps_retain_steady_items_and_bound_construction_at_both_sizes`. 두 크기에서 실제 paint 이동 56/800 DIP, steady의 매 프레임 유지 항목 확인. release 원자료도 위반 0 |
| 1 | dev·release locked build, `cargo test --locked` 11개 성공 |
| 2 | 최종 PE OptionalHeader Subsystem=2. 탐색기 실행의 눈으로 보는 확인은 사용자 확인 필요 |
| 3 | 네 목록·가짜 데이터·통계 UI 유지. 기존 fixture 시험 통과 |
| 4 | rows/cards의 5천·5만 start/middle/end 생성 상한 시험 통과. visible+4 및 1000×600에서 독립 상한 26 유지 |
| 5 | cold_distant_jumps 및 scripted_pixel_traversal_reaches_last_item 시험 통과. 가변 미측정 높이/막대 한계 유지 |
| 6 | steady/fast 비교 장면, 별도 전체 통과 sweep, 처음/가운데/끝 jump. 자동 이동은 자기 목록 위치 변경뿐 |
| 7 / 결정 1 | CPU 측 경과와 제출 간격을 분리. 아래 n·중앙·p95·p99·최대·주사 주기 초과 표. 실제 표시 간격 미측정 유지 |
| 8 | 같은 위치·이동량·뷰포트의 steady/fast 비교표. sweep/jump는 이동 조건이 달라 규모 비용 비교에서 제외 |
| 9 | 첫 관측 제출 4개 아래 기록. 실제 첫 표시 시각으로 부르지 않음 |
| 10 | 새 `list-checklist-r2.md`. 실제 가림의 실행 전체 확인, 상태·자료 폴더·콘솔·휠·막대·종료 확인란 |
| 11 | 아래 M1 결론. r1의 가변 막대·너비 변경 한계 유지 |
| 12 | 아래 재현 명령 |
| 13 | 실행 1회, PID 68336. 실행 경로·시작 시각으로 소유 확인 후 PID 종료, 남은 PID 0 |

## 설계 결정과 이유

### F1: r1 기록 정정

r1의 “즉시 중단”, “설치 없음”이라는 표현은 잘못됐다. 실제로 GNU 툴체인 동기화·다운로드와
부분 설치가 진행됐고 잔여물이 남았다. 환경을 작업 범위 밖에서 바꾼 사실을 명확히 정정한다.

T007 r1 보조 작업의 해당 시각 세션 기록으로 명령을 복구했다. 근거는
`%USERPROFILE%\.codex\sessions\2026\11\16\rollout-2026-11-16T23-44-13-01a1e4d0-d175-7d10-bce1-341fe0804a93.jsonl`
49·51·55·58행이다. T007 해당 도구 기록만 읽었고 아래 명령은 재실행하지 않았다.

2026-11-16 **23:44:38.402 KST**, cwd는
`%USERPROFILE%\.cargo\git\checkouts\zed-a70e2ad075855582\e8bc16a`였고 전체 명령은 다음이었다.

```powershell
. D:\hbstudio-wt\dev-b\ops\env.ps1
rg -n 'pub fn|impl ListState|estimated|size_hint|overdraw|for ' crates/gpui/src/elements/list.rs
rg -n 'pub fn (on_next_frame|is_active|is_visible|display|draw|present)|pub fn.*frame|fn present' crates/gpui/src/window.rs
rg -n 'refresh_rate|refresh_interval|is_visible|is_active|fn present|fn draw' crates/gpui_windows/src/window.rs crates/gpui_windows/src/display.rs crates/gpui/src/platform.rs
```

env 내부의 `%USERPROFILE%\.cargo\bin\rustc.exe -vV`가 해당 cwd에서 GNU 선택·동기화를
시작했다. 23:44:48.596에 아래 출력과 실행 중 세션 `11554`를 반환했다. rg 출력은 없다.

```text
info: syncing channel updates for 1.98.1-x86_64-pc-windows-gnu
info: latest update on 2026-09-03 for version 1.98.1 (48a229cea 2026-09-01)
info: downloading 11 components
```

23:44:54.100에 `write_stdin({session_id:11554, chars:"\u0003", yield_time_ms:1000, max_output_tokens:1000})`
으로 Ctrl-C를 보냈다. 23:44:54.164에 빈 출력·exit code 1을 받았다.
호출부터 중단 요청까지 약 **15.698초**였으며 부분 설치는 되돌려지지 않았다.

2026-11-17 **01:00:56 KST** 읽기 전용 확인 결과(모두 `%USERPROFILE%\.rustup` 아래):

| 경로 | 파일 수 | 파일 Length 합계(bytes) | MiB | 파일 수정 시각(KST) |
|---|---:|---:|---:|---|
| toolchains/1.98.1-x86_64-pc-windows-gnu | 3,977 | 880,907,618 | 840.099 | 11-16 23:44:40–53 |
| downloads | 11 | 208,158,188 | 198.515 | 11-16 23:44:39–53 |
| tmp | 18 | 1,431 | 0.001 | 11-16 23:44:40–53 |

논리적 파일 크기 합계이므로 리뷰의 디스크 할당량 849 MB와 같다고 주장하지 않는다.
GNU의 `bin/rustc.exe`, `bin/rustdoc.exe`는 없고 cargo·clippy·rust-analyzer·rustfmt는 있다.
`lib/rustlib/components` 내용은 다음 10개다.

```text
clippy-preview-x86_64-pc-windows-gnu
cargo-x86_64-pc-windows-gnu
rust-analyzer-preview-x86_64-pc-windows-gnu
rust-mingw-x86_64-pc-windows-gnu
rust-src
rust-std-wasm32-unknown-unknown
rust-std-x86_64-pc-windows-gnu
rust-std-x86_64-unknown-linux-musl
rust-std-wasm32-wasip2
rustfmt-preview-x86_64-pc-windows-gnu
```

재발 방지로 이번 모든 셸은 **dev-b 루트를 cwd로 명시한 뒤 env를 실행**했고, cargo는
그 안의 `spikes/list`로 이동해 실행했다. 외부 캐시 소스는 경로를 지정하여 읽기만 했다.
MSVC 확인 실패는 없었다. 환경 스크립트·rustup 설정은 고치지 않았다. GNU 폴더·downloads·tmp는
읽기만 했으며 정리·삭제·설치하지 않았다. 사용자에게 보류된 정리 결정을 대신하지 않는다.
override 없는 캐시 cwd에서 다시 rustc/cargo를 호출해 이후 동작을 재현하지도 않았다.
감사 원자료는 `target/t007-r2/f1-audit.md`, `f1-history.md`에 있다.

### F2: 자기 창 상태와 가림을 분리

이전의 HWND 검색·Z-order·다른 창 사각형·cloaked 조회와 보수적 가림 분류를 제거했다.
`native::visibility(bool)`는 순수 상태 라벨 함수다. 고정 GPUI의
`crates/gpui/src/window.rs:2520,3204` 자기 창 API를 쓰고,
`crates/gpui_windows/src/window.rs:259–268`의 visibility는 **자기 HWND**의
`IsWindowVisible && !IsIconic`뿐이다. 새 Win32 ABI나 외부 의존성을 추가하지 않았다.

- `own_shown_occlusion_unmeasured`: 자기 창 표시·최소화 아님. 가림은 미측정.
- `own_hidden_or_minimized`: 자기 창 숨김/최소화.
- active는 별도 값이며 true도 가림이 없음을 증명하지 않는다.

따라서 작업 표시줄·항상 위 창·투명 창과의 사각형 겹침 때문에 프로그램이 모든 표본을
가려짐으로 폐기하는 경로는 없어졌다. 반대로 가려지지 않았다는 자동 인증도 하지 않는다.
CPU·제출 비용은 자기 창 상태와 미측정 제한을 명시해 조건부로 비교한다. 가려지지 않은
화면 성능 결론에는 사용자가 실행 내내 목록 전체가 가려지지 않았다고 확인해야 한다.
숨김·최소화 및 사용자가 실제 가림을 보고한 실행은 그 결론에서 제외한다.
표시 간격은 계속 미측정이며 제출 간격을 손실 프레임 판정으로 쓰지 않는다.

### F3: 동일한 이동 조건과 실제 paint 기록

steady는 fixture 처음부터 `56 × (step+1)` DIP, 60회다. fast는
`5600 + 800 × (step+1)` DIP, 90회다. **5천/5만 모두 같은 물리 위치**를 그린다.
fixture 내용도 같은 항목 번호에서 같으므로 목록 크기와 다른 콘텐츠를 동시에 비교하지 않는다.
초당 속도는 콜백 간격에 따라 달라지지만 프레임당 작업 조건은 같다.

기존 전체 통과는 별도 sweep 장면으로 남겼다(2초에 처음→끝). jump는 처음/가운데/끝을
60회 번갈아 요청한다. 이 둘은 크기별 이동량이 다르므로 규모별 CPU 비용 비교에서 제외한다.
아래 이동 표에서 장면별 실제 차이를 드러낸다. warmup은 요청 10회이며 첫 목록의 관측 쌍은
9개였다(초기 unmatched draw 1건). 없는 시간을 0으로 채우지 않았다.

`painted_offset_dip`는 첫 실제 paint 항목의 fixture 누적 높이에서 viewport 기준 top을
뺀 값이다. 카드 막대의 추정 offset을 실제 이동이라고 쓰지 않는다. 같은 장면·viewport의
연속 표본만 delta_dip·delta_viewports·retained_items를 기록한다. 장면 첫 표본이나 크기 변경,
한 콜백에서 draw 여러 개를 모은 경우 프레임당 이동은 unknown이다. 이번 실행은 모두 draw 1개씩이다.
fast 첫 진입은 직전 steady 끝 3360→6400, **3040 DIP(5.458배)**이며 두 크기에서 같다.
이 진입 표본은 CPU 통계에는 포함되지만 장면 내부 이동량 표에는 포함되지 않는다.

시험은 기존 fast 시험의 동일한 목록 entity에 steady를 함께 적용했다. 실제 paint 좌표의
이동과 기존 항목의 이동을 확인하고, 별도 96항목 카드 주기로 기대 좌표를 계산한다.
새 크기 비례 할당은 없다. runtime의 추가 상태도 가시 항목만 보관한다. 기존 fixture/prefix/
ListState 초기 생성 비용과 첫 layout·너비 변경의 O(N) 한계는 이번 수정으로 없애지 않았다.

### 측정 조건과 규모 비교

- release SHA-256: `A3D2C76CBCDF8D8C49D6004853F9D6F1228DD803FCEBE25B4CACC363A7D6E7D3`.
- 실행 1회, PID 68336. 프로그램 기록의 창 1180×850 DIP, 목록 viewport 557 DIP.
- reported refresh interval은 전부 16.666667ms(약 60Hz).
- 1,365개 쌍 모두 `own_shown_occlusion_unmeasured`, active=true. 실제 가림은 사용자 확인 전이다.
- CPU 측 경과는 draw_start→present_end 벽시계 시간으로 layout/prepaint/paint/제출과 대기를 포함한다.
  OS thread CPU 시간·GPU 실행 시간·실제 모니터 표시 시간은 아니다.
- 백분위는 nearest rank, 짝수 중앙값은 두 값 평균, 주기 초과는 엄격한 `>`다.
- profiler·통계 UI·직후 자기 창 조회의 비용이 있고 다른 시스템 부하는 통제하지 않았다.
  실행 중 이 작업의 빌드·시험은 없었다. 한 번의 순차 실행이라 목록 크기가 원인임을 분리하지 못한다.
- 원자료: `D:\hbstudio-wt\dev-b\target\t007-list\run-1794845221087-68336\`의
  `frames.csv`, `movement.csv`, `summary.md`, `conditions.txt`. 분석은 `target/t007-r2/analysis.txt`.

아래는 **가림 미측정 상태의 조건부 CPU 측 경과 비교**다. 가려지지 않은 화면 성능·프레임 손실
없음을 확정하지 않는다. steady 각 60개, fast 각 90개. 이동량은 장면 내부 연속 프레임 기준이다.

| 종류 | 장면 | 5천 중앙/p95 ms | 5만 중앙/p95 ms | DIP/프레임 | viewport 배수 | viewport DIP |
|---|---|---:|---:|---:|---:|---:|
| 줄 | steady | 1.117 / 1.447 | 1.271 / 1.532 | 56 | 0.100539 | 557 |
| 줄 | fast | 1.708 / 2.339 | 1.799 / 2.259 | 800 | 1.436266 | 557 |
| 카드 | steady | 1.193 / 1.432 | 1.287 / 1.715 | 56 | 0.100539 | 557 |
| 카드 | fast | 1.405 / 1.786 | 1.483 / 2.001 | 800 | 1.436266 | 557 |

이번 5만 표본의 중앙값은 5천보다 약 0.078~0.154ms 컸다. 단일 실행·미통제 부하·가림
미측정 때문에 이 차이를 항목 수의 인과 효과로 단정하지 않는다. steady 생성 경로는
가시 항목과 SumTree 탐색이고, 초기화/너비 변경의 전체 순회는 따로 남는다(r1 소스 근거 유지).
r1은 가림 판정·이동 조건·계측 오버헤드가 달라졌으므로 r1 대비 성능 개선치로 비교하지 않는다.

아래는 장면 내부 **절대 이동량의 중앙값 [최소, 최대]**다. 부호 있는 원자료는 movement.csv에
있다. sweep/jump 표는 이동 조건 설명이며 규모 비용 비교가 아니다. steady의 연속 프레임은
줄 18개, 카드 2~6개가 계속 보였다. 자동 실행의 생성 상한·이동량·유지 항목 위반은 모두 0건이다.

| Scene | n | viewport DIP | abs delta DIP | abs delta/viewports | retained items min-max |
|---|---:|---:|---:|---:|---:|
| cards-5000/fast | 90 | 557.000 | 800.000 [800.000, 800.000] | 1.436 [1.436, 1.436] | 0-1 |
| cards-5000/jump | 60 | 557.000 | 858908.000 [858743.000, 1717651.000] | 1542.025 [1541.729, 3083.754] | 0-0 |
| cards-5000/steady | 60 | 557.000 | 56.000 [56.000, 56.000] | 0.101 [0.101, 0.101] | 2-6 |
| cards-5000/sweep | 121 | 557.000 | 14577.500 [10364.000, 18280.000] | 26.171 [18.607, 32.819] | 0-0 |
| cards-5000/warmup | 10 | 557.000 | 0.000 [0.000, 0.000] | 0.000 [0.000, 0.000] | 6-6 |
| cards-50000/fast | 90 | 557.000 | 800.000 [800.000, 800.000] | 1.436 [1.436, 1.436] | 0-1 |
| cards-50000/jump | 60 | 557.000 | 8598631.000 [8598124.000, 17196755.000] | 15437.399 [15436.488, 30873.887] | 0-0 |
| cards-50000/steady | 60 | 557.000 | 56.000 [56.000, 56.000] | 0.101 [0.101, 0.101] | 2-6 |
| cards-50000/sweep | 122 | 557.000 | 144924.000 [10773.000, 186013.000] | 260.187 [19.341, 333.955] | 0-0 |
| cards-50000/warmup | 10 | 557.000 | 0.000 [0.000, 0.000] | 0.000 [0.000, 0.000] | 6-6 |
| rows-5000/fast | 90 | 557.000 | 800.000 [800.000, 800.000] | 1.436 [1.436, 1.436] | 0-0 |
| rows-5000/jump | 60 | 557.000 | 70000.000 [69443.000, 139443.000] | 125.673 [124.673, 250.346] | 0-0 |
| rows-5000/steady | 60 | 557.000 | 56.000 [56.000, 56.000] | 0.101 [0.101, 0.101] | 18-18 |
| rows-5000/sweep | 122 | 557.000 | 1143.000 [99.000, 1568.000] | 2.052 [0.178, 2.815] | 0-17 |
| rows-5000/warmup | 9 | 557.000 | 0.000 [0.000, 0.000] | 0.000 [0.000, 0.000] | 20-20 |
| rows-50000/fast | 90 | 557.000 | 800.000 [800.000, 800.000] | 1.436 [1.436, 1.436] | 0-0 |
| rows-50000/jump | 60 | 557.000 | 700000.000 [699443.000, 1399443.000] | 1256.732 [1255.732, 2512.465] | 0-0 |
| rows-50000/steady | 60 | 557.000 | 56.000 [56.000, 56.000] | 0.101 [0.101, 0.101] | 18-18 |
| rows-50000/sweep | 121 | 557.000 | 11591.000 [8440.000, 14793.000] | 20.810 [15.153, 26.558] | 0-0 |
| rows-50000/warmup | 10 | 557.000 | 0.000 [0.000, 0.000] | 0.000 [0.000, 0.000] | 20-20 |

첫 관측 draw/present 쌍 종료까지의 시간(실제 첫 표시 시각 미확인):

| 목록 | ms | 범위 |
|---|---:|---|
| 줄 5천 | 405.921 | main 시작→첫 관측 제출. 플랫폼/창 초기화·데이터 생성 포함 |
| 줄 5만 | 11.871 | 목록 전환 시작→첫 관측 제출. 데이터 생성 포함 |
| 카드 5천 | 8.173 | 동일 |
| 카드 5만 | 18.907 | 동일 |

### 장면별 원자료 집계

아래는 프로그램 summary.md의 표 그대로다. 모든 장면의 실제 표시 간격은 미측정이다.
완성 쌍 1,365, unmatched draw 1, unmatched present 0.

| Scene | Visibility | Active | Metric | n | Median ms | p95 ms | p99 ms | Max ms | > refresh | Refresh unknown |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| cards-5000/fast | own_shown_occlusion_unmeasured | true | CPU elapsed | 90 | 1.405 | 1.786 | 2.520 | 2.520 | 0 | 0 |
| cards-5000/fast | own_shown_occlusion_unmeasured | true | Submission interval | 89 | 17.070 | 19.714 | 21.004 | 21.004 | 46 | 0 |
| cards-5000/jump | own_shown_occlusion_unmeasured | true | CPU elapsed | 60 | 1.386 | 1.831 | 2.136 | 2.136 | 0 | 0 |
| cards-5000/jump | own_shown_occlusion_unmeasured | true | Submission interval | 59 | 16.596 | 19.963 | 20.454 | 20.454 | 29 | 0 |
| cards-5000/steady | own_shown_occlusion_unmeasured | true | CPU elapsed | 60 | 1.193 | 1.432 | 1.621 | 1.621 | 0 | 0 |
| cards-5000/steady | own_shown_occlusion_unmeasured | true | Submission interval | 59 | 16.738 | 19.406 | 19.653 | 19.653 | 30 | 0 |
| cards-5000/sweep | own_shown_occlusion_unmeasured | true | CPU elapsed | 121 | 1.585 | 2.237 | 2.495 | 2.684 | 0 | 0 |
| cards-5000/sweep | own_shown_occlusion_unmeasured | true | Submission interval | 120 | 16.953 | 20.027 | 20.453 | 21.041 | 61 | 0 |
| cards-5000/warmup | own_shown_occlusion_unmeasured | true | CPU elapsed | 10 | 1.151 | 2.467 | 2.467 | 2.467 | 0 | 0 |
| cards-5000/warmup | own_shown_occlusion_unmeasured | true | Submission interval | 9 | 16.803 | 18.612 | 18.612 | 18.612 | 6 | 0 |
| cards-50000/fast | own_shown_occlusion_unmeasured | true | CPU elapsed | 90 | 1.483 | 2.001 | 2.072 | 2.072 | 0 | 0 |
| cards-50000/fast | own_shown_occlusion_unmeasured | true | Submission interval | 89 | 17.204 | 19.918 | 21.364 | 21.364 | 45 | 0 |
| cards-50000/jump | own_shown_occlusion_unmeasured | true | CPU elapsed | 60 | 1.506 | 1.852 | 2.078 | 2.078 | 0 | 0 |
| cards-50000/jump | own_shown_occlusion_unmeasured | true | Submission interval | 59 | 16.635 | 20.480 | 21.445 | 21.445 | 29 | 0 |
| cards-50000/steady | own_shown_occlusion_unmeasured | true | CPU elapsed | 60 | 1.287 | 1.715 | 1.914 | 1.914 | 0 | 0 |
| cards-50000/steady | own_shown_occlusion_unmeasured | true | Submission interval | 59 | 17.709 | 20.865 | 24.715 | 24.715 | 31 | 0 |
| cards-50000/sweep | own_shown_occlusion_unmeasured | true | CPU elapsed | 122 | 1.520 | 2.456 | 2.723 | 2.946 | 0 | 0 |
| cards-50000/sweep | own_shown_occlusion_unmeasured | true | Submission interval | 121 | 16.804 | 21.249 | 21.695 | 21.826 | 61 | 0 |
| cards-50000/warmup | own_shown_occlusion_unmeasured | true | CPU elapsed | 10 | 1.242 | 5.521 | 5.521 | 5.521 | 0 | 0 |
| cards-50000/warmup | own_shown_occlusion_unmeasured | true | Submission interval | 9 | 15.678 | 19.563 | 19.563 | 19.563 | 3 | 0 |
| rows-5000/fast | own_shown_occlusion_unmeasured | true | CPU elapsed | 90 | 1.708 | 2.339 | 2.843 | 2.843 | 0 | 0 |
| rows-5000/fast | own_shown_occlusion_unmeasured | true | Submission interval | 89 | 16.466 | 20.338 | 21.502 | 21.502 | 44 | 0 |
| rows-5000/jump | own_shown_occlusion_unmeasured | true | CPU elapsed | 60 | 2.050 | 2.275 | 2.395 | 2.395 | 0 | 0 |
| rows-5000/jump | own_shown_occlusion_unmeasured | true | Submission interval | 59 | 16.459 | 19.450 | 20.820 | 20.820 | 29 | 0 |
| rows-5000/steady | own_shown_occlusion_unmeasured | true | CPU elapsed | 60 | 1.117 | 1.447 | 1.618 | 1.618 | 0 | 0 |
| rows-5000/steady | own_shown_occlusion_unmeasured | true | Submission interval | 59 | 16.427 | 20.177 | 21.454 | 21.454 | 27 | 0 |
| rows-5000/sweep | own_shown_occlusion_unmeasured | true | CPU elapsed | 122 | 2.016 | 2.540 | 2.979 | 3.399 | 0 | 0 |
| rows-5000/sweep | own_shown_occlusion_unmeasured | true | Submission interval | 121 | 16.374 | 20.671 | 21.331 | 23.185 | 58 | 0 |
| rows-5000/warmup | own_shown_occlusion_unmeasured | true | CPU elapsed | 9 | 1.259 | 6.519 | 6.519 | 6.519 | 0 | 0 |
| rows-5000/warmup | own_shown_occlusion_unmeasured | true | Submission interval | 8 | 15.868 | 20.250 | 20.250 | 20.250 | 1 | 0 |
| rows-50000/fast | own_shown_occlusion_unmeasured | true | CPU elapsed | 90 | 1.799 | 2.259 | 2.387 | 2.387 | 0 | 0 |
| rows-50000/fast | own_shown_occlusion_unmeasured | true | Submission interval | 89 | 16.396 | 20.259 | 22.877 | 22.877 | 43 | 0 |
| rows-50000/jump | own_shown_occlusion_unmeasured | true | CPU elapsed | 60 | 1.846 | 2.279 | 2.480 | 2.480 | 0 | 0 |
| rows-50000/jump | own_shown_occlusion_unmeasured | true | Submission interval | 59 | 16.619 | 19.514 | 19.795 | 19.795 | 29 | 0 |
| rows-50000/steady | own_shown_occlusion_unmeasured | true | CPU elapsed | 60 | 1.271 | 1.532 | 1.646 | 1.646 | 0 | 0 |
| rows-50000/steady | own_shown_occlusion_unmeasured | true | Submission interval | 59 | 16.558 | 20.245 | 20.801 | 20.801 | 29 | 0 |
| rows-50000/sweep | own_shown_occlusion_unmeasured | true | CPU elapsed | 121 | 1.929 | 2.490 | 2.741 | 2.780 | 0 | 0 |
| rows-50000/sweep | own_shown_occlusion_unmeasured | true | Submission interval | 120 | 16.980 | 19.937 | 21.374 | 21.900 | 62 | 0 |
| rows-50000/warmup | own_shown_occlusion_unmeasured | true | CPU elapsed | 10 | 1.042 | 1.455 | 1.455 | 1.455 | 0 | 0 |
| rows-50000/warmup | own_shown_occlusion_unmeasured | true | Submission interval | 9 | 15.438 | 19.681 | 19.681 | 19.681 | 4 | 0 |

### M1 위젯 키트를 위한 결론

고정 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`의 Apache-2.0 GPUI 근거를 유지한다.

| 대상 | 근거 | 결론 |
|---|---|---|
| 고정 높이 원문 | gpui/src/elements/uniform_list.rs:473–513,661–682 | visible range와 대표 행 측정. 5만에서도 생성 상한 확인. uniform_list 후보 유지 |
| 가변 카드 | gpui/src/elements/list.rs:664–678,1078–1125,1194–1228 | ListOffset 번호 앵커+SumTree, 가시 범위만 생성. cold jump와 5만 시험 통과 |
| 미측정 높이/막대 | list.rs:745–801,1667–1679 | 미측정=0, 현재 측정 높이 기반. 전체 문서의 안정적인 비례 막대는 미해결 |
| 첫 layout/너비 변경 | list.rs:1559–1574 | 전체 높이·힌트 무효화 O(N). 모든 draw 경로가 크기에 독립이라는 보장은 불가 |
| 실제 표시 | gpui_windows/src/directx_renderer.rs:245–253 | Present 호출 종료만 관측, scanout 미측정 |

외부 높이 색인·가변 가상화·높이 캐시 유지 접점은 별도 검토 대상이다. 제품 접점을 만들거나
GPUI를 포크하지 않았다. 이번 동일 이동 자료는 기준 결정의 재료이며 S3 성능 통과 판정이 아니다.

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

실행 시 자동 측정하며 `자동 측정 다시 실행`으로 반복한다. 실제 가림·휠·막대·정상 X 종료는
새 점검표로 사용자가 확인한다. 캐시 디렉터리를 cwd로 두고 env/cargo/rustc를 실행하지 않는다.

## gate 출력

독립 스파이크이므로 지시서의 검증 명령을 사용했다. 최종 출력 끝부분 그대로:

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\dev-b
> cargo build --locked
   Compiling hbstudio-list-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\list)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.11s
> cargo build --locked --release
   Compiling hbstudio-list-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\list)
    Finished `release` profile [optimized] target(s) in 4.94s
> cargo test --locked
    Finished `test` profile [unoptimized + debuginfo] target(s) in 6.64s
     Running unittests src\main.rs (../../target\debug\deps\hbstudio_list_spike-2beb28f9d9fdd666.exe)
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.41s
> cargo clippy --locked --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.20s
> cargo clippy --locked --bin hbstudio-list-spike -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.79s
> cargo fmt --check -- --config newline_style=Unix
(no output, exit 0)
> git diff --cached --check
(no output, exit 0)
PE subsystem=2
Rust CR-byte files=0
Runtime bound violations=0
Scripted displacement violations=0
Steady consecutive frames without retained items=0
Owned PID 68336 remaining=0
```

이번 구현의 build/test/clippy 실패는 없었다. 감사의 최초 rg glob 경로 인자 오류는 실제
디렉터리 경로를 명시해 고쳤다. 프로그램 종료 명령 직후에는 비동기 종료 중인 PID가 한 번
남아 `Owned PID 68336 remaining=1`, 명령 exit 1을 반환했다. 뒤의 정확한 PID 조회에서는
`remaining=0`을 확인했다. rg 금지 API 검색의 exit 1은 일치 없음이며 실행 오류가 아니다.
종료는 경로·시작 시각으로 검증한 자기 PID의 Stop-Process였다. X 정상 종료 검증은 아니다.

## 접점

없음. 스파이크 내부 함수·기록 형식만 변경했다.

## 지시서와 다른 점, 남은 것

- 가림은 매니저 결정대로 미측정이며 사용자의 실행 전체 확인이 필요하다. 표시 간격도 미측정 유지.
- 실제 휠·막대·글자·탐색기 실행·정상 X 종료는 사용자 확인 필요. 화면 도구나 입력 합성으로 대신하지 않았다.
- sweep은 전체 통과 요구를 유지하기 위한 진단 장면이며, 같은 이동량 비교는 새 steady/fast만 사용한다.
- r1의 GNU 잔여물은 사용자 결정 전까지 그대로 남는다. r2에서 시스템 설치·정리·환경 수정 없음.
- 이번에는 화면 캡처·창 목록·창 상태 읽기 도구를 사용하지 않았다. 프로그램도 자기 창 상태만 읽는다.
  실제 AI 프로세스·다른 앱·hilbench 실행/탐색 없음. 실행은 이 작업의 release exe 1회뿐이다.
- 카드 전체 비례 막대·너비 변경 O(N)은 미해결이다. 이번 범위 밖 코드는 고치지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·feature·Cargo.lock 변경 없음. r1의 고정 GPUI/GPUI platform과 profiler/test-support를 유지한다.
새 코드는 자체 구현이며 외부 코드 복사 없음. 기존 Apache-2.0 GPUI 참고·변형 고지는
해당 파일 머리·README·LICENSE-GPUI-APACHE에 유지했다. GPL 소스는 읽거나 옮기지 않았다.
F2 근거 확인도 고정 GPUI 계열의 공개 API·자기 HWND 구현만 읽었다.

## "연동 미검증"으로 둔 가정

없음. hilbench와 무관하다. 가림·실제 표시·실제 입력의 미확인은 위에 별도로 표시했다.

## 매니저에게 요청

새 의존성·접점 변경·결함 이의 요청 없음. `list-checklist-r2.md`의 사용자 확인과 원자료를
받은 뒤 가려지지 않은 화면 성능을 판단해 달라. GNU 잔여물 정리는 지시대로 사용자 결정에 남긴다.

## 사용자 지시

> [dev-b] T007 r2: D:\hbstudio-wt\coord\tasks\T007-list-spike\fix-r2.md를 읽고 수행
