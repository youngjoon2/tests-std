# S4 빌드 시간·exe 크기·동시 빌드 측정 (M0)

- 측정자: reviewer-hbstudio | 일시: 2026-11-16 21:47~21:59 (KST)
- 대상: `task/T002-gpui-spike` 커밋 37f71b7d670bcbb2b4addcbaf7dd8793e9758b60의 `spikes\gpui`(gpui·gpui_platform, Zed e8bc16ac 고정)
- 위치: `D:\hbstudio-wt\review`(detached). 통과 기준은 없고 기록이 목적이다(로드맵 M0 S4).

## 결과

| 측정 | 명령 | 시간(초) | cargo가 출력한 시간 |
|---|---|---:|---|
| dev 전체 | `cargo build --locked` | 98.1 | 1m 37s |
| release 전체 | `cargo build --locked --release` | 113.4 | 1m 52s |
| dev 한 줄 수정 | 위와 같음 | 4.46 | 4.31s |
| release 한 줄 수정 | 위와 같음 | 4.27 | 4.16s |
| dev 전체 ×3 동시 | `cargo build --locked --target-dir <서로 다른 폴더>` 세 개를 동시에 시작 | 전체 150.3 (각 147.2 / 149.6 / 150.2) | 2m 27s / 2m 29s / 2m 30s |
| release 전체 ×3 동시 | `cargo build --locked --release --target-dir <같은 세 폴더>` | 전체 214.2 (각 210.1 / 214.2 / 214.1) | 3m 29s / 3m 34s / 3m 33s |

| 산출물 | 크기 |
|---|---|
| release exe | 10,411,008바이트(9.93 MiB). 기본 release 프로필, LTO·strip 없음 |
| dev exe | 26,809,856바이트 |
| target 폴더 하나(dev + release) | 약 3.0 GB(`du -sh`). dev 쪽 약 2.5 GB, release 쪽 약 1.0 GB |

비교:

- 동시 세 개는 단독 대비 dev 1.53배(150.3 / 98.1), release 1.89배(214.2 / 113.4) 걸렸다. 세 개를 차례로 빌드하면 각각 294초, 340초로 추정된다(단독 × 3). 동시에 하는 쪽이 전체로는 빠르다.
- 한 줄 수정 뒤 빌드는 dev와 release 모두 약 4~5초다. 스파이크 크레이트 하나만 다시 컴파일한다(`Compiling` 1줄).
- T002 보고서 값(dev 119.0, release 137.3, 한 줄 수정 4.36 / 2.66초)과 같은 규모다. 보고서도 적었듯이 그쪽은 release 빌드 중에 창 확인이 겹쳤다.

## 측정 방법

- 각 측정은 `Start-Process`로 `%USERPROFILE%\.cargo\bin\cargo.exe`를 띄우고(작업 디렉터리 `spikes\gpui`, 출력은 파일로) 끝날 때까지 기다렸다. "시간"은 프로세스 시작~종료(`ExitTime - StartTime`)이고, 동시 측정의 "전체"는 셋을 띄우기 직전부터 셋이 모두 끝날 때까지의 Stopwatch 시간이다.
- 순서: dev 전체 → release 전체 → `src/main.rs`의 문자열 한 줄 수정(`"hbstudio GPUI build spike S1"` → `"... S1 R"`) → dev → release → 소스 복원 → 동시 dev ×3 → 동시 release ×3. 사이에 다른 빌드는 하지 않았다.
- "전체"의 출발점:
  - 단독 dev·release는 `.cargo/config.toml`이 지정한 `D:\hbstudio-wt\review\target`에서 했다. 거기에는 T001 리뷰 때 빌드한 다른 크레이트 7개의 dev 산출물만 있었고, gpui 그래프의 산출물은 없었다.
  - 동시 dev는 비어 있는 새 폴더 세 개(`target\s4\par-1..3`)에서 했다. 동시 release는 그 세 폴더에서 dev 산출물만 있는 상태로 했다(프로필이 달라 release는 처음부터 빌드한다).
  - 모든 "전체" 빌드는 `Compiling` 273줄이다(스파이크 포함 Windows normal/build 그래프의 패키지 수와 같다).
- 다운로드는 시간에 들어 있지 않다. crates.io 소스와 Zed git 체크아웃이 cargo 홈(`C:`)에 이미 있었고, 로그에 `Downloading`/`Updating` 줄이 없다.
- 동시 빌드는 cargo 홈의 패키지 캐시 잠금을 함께 쓴다. 로그에 `Blocking waiting for file lock on package cache`가 실행마다 3~4번 나왔다(단독 측정에서는 0번). 각 대기 시간은 따로 재지 않았다.
- 세 폴더 동시 빌드는 "개발자 둘과 리뷰어가 동시에 빌드"하는 상황의 근사다. 실제로는 worktree마다 소스 폴더가 다르고 같은 커밋도 아니다. 여기서는 같은 소스 폴더에서 target만 나눴다.

## 측정 조건

| 항목 | 값 |
|---|---|
| CPU | AMD Ryzen 7 7700, 8코어 16스레드 |
| 메모리 | 63 GB(67,771,465,728바이트) |
| 디스크 | target은 D:(측정 전 여유 약 490 GB). cargo 홈은 C: |
| 전원 구성표 | 균형 조정 |
| 백신 | Microsoft Defender 실시간 보호 켜짐. 예외 폴더 설정은 확인하지 않음 |
| 툴체인 | Rust 1.98.1 x86_64-pc-windows-msvc(`ops\env.ps1` 확인), VS 2022 17.8, SDK 10.0.22621(T002 보고서 기록) |
| 다른 세션 | 매니저·dev-a·dev-b 세션이 열려 있었다. 각 측정의 시작과 끝에 `rustc.exe`, `cargo.exe`, `link.exe`, `cl.exe` 프로세스를 세었더니 review 밖의 것은 매번 0개였다. 측정 중간은 표본을 뜨지 않았다 |
| CPU 부하 표본(측정 직전 / 직후) | dev 전체 15% / 18%, release 전체 23% / 6%, 한 줄 dev 20% / 11%, 한 줄 release 16% / 14%, 동시 dev 1% / 8%, 동시 release 12% / 11%(`Win32_Processor.LoadPercentage` 한 번 읽은 값) |

## 해석할 때 주의할 것

- 한 번씩만 쟀다. 반복 측정과 분산은 없다.
- 사용자가 PC를 쓰는 중이었다. 측정 중간의 다른 부하는 기록하지 않았다.
- 빌드 산출물은 경로에 따라 바이트가 달라진다(release exe의 SHA-256이 T002 보고서 값과 다르고 크기는 같다). 시간 비교에는 영향이 없다.
- 이 수치는 gpui 최소 창 하나의 그래프다. 제품 크레이트가 늘면 전체 빌드 시간도 늘어난다.

측정 스크립트와 로그는 review worktree의 `target\` 아래에서 쓰고 지웠다. 이 문서의 숫자는 그 로그에서 옮겼다.
