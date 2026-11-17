# __TASK__ 반응성 측정 실행 파일 1차: 원문 뷰와 다이어그램의 R1~R5 장면 (`spikes\perf-probe`, 독립 측정 워크스페이스)
- task: __TASK__-perf-probe | assignee: __DEV__ | worktree: D:\hbstudio-wt\__DEV__
- branch: task/__TASK__-perf-probe | base: main@__MAIN__ | Instruction-Rev: 11

기준 main에 있어야 하는 것
- T064(원문 뷰), T066·T069(다이어그램 뷰)
- 반응성 목표(`quality-rules.md` 1장 R1~R6)
- `docs\architecture\dependencies.md`의 hdrhistogram 줄("측정 워크스페이스 전용", 결정 기록 32)

초안은 reviewer-hbstudio-3이 썼다.

- 트랙: UI(개발 전용 측정 도구)
- 담당 후보: dev-b(UI 트랙). 매니저가 고른다. 배분은 M2 뒤쪽(M2-E 자리)이다.
- 이 작업은 독립 워크스페이스라 gate 대상이 아니다(`AGENTS.md` 5절). 검증은 "보고" 절의 명령으로 한다.

## 문제

1. **반응성 목표는 있는데 잴 도구가 없다.**
   - 사용자 결정(2026-11-17, 결정 기록 29)으로 60Hz 기준 목표 R1~R6이 정해졌다(`quality-rules.md` 1장). 단계 종료 때 잰다.
   - 1장은 측정을 "개발 전용 측정 실행 파일"로 한다고 정했다. 그런 실행 파일이 없다. 그래서 M2를 닫을 수 없다(로드맵: "측정 실행 파일은 M2를 닫기 전에 만든다", AC-R.1).
2. **지켜야 할 것**(`quality-rules.md` 1장 "측정 방법")
   - 제품에 측정 스위치를 두지 않는다. 설정이나 명령줄 옵션이 된다(ST-4).
   - 재는 것은 자기 프로세스 안의 CPU 측 시간이다.
     - 그리기 시작부터 제출 끝까지
     - 입력 사건부터 그 변경이 든 프레임의 제출 끝까지
     - GPU 실행과 실제 표시 시각은 재지 않는다. 그 부분은 R6(사용자 점검)이 맡는다.
   - 다른 프로세스의 창 상태를 읽지 않는다. 가림은 "미측정"이다(`AGENTS.md` 3절). T007 r1은 다른 창의 상태를 읽어 리뷰에서 막혔다. 그 방법을 다시 쓰지 않는다.
   - 보고에는 조건을 붙인다: 빌드, 창 크기, 주사율 보고값, 표본 수, 중앙값·p95·p99·최댓값, 부하 통제 여부.
3. **지금 표면**(main의 코드와 대조했다)
   - **gpui의 프레임 기록**(`profiler` 기능, 고정 커밋 `gpui/src/profiler.rs`)
     - `FrameEvent::Draw(FrameTiming)`: `draw_start`·`draw_end`·`dirty_at`(첫 무효화)·창 ID
     - `FrameEvent::Present(PresentTiming)`: `present_start`·`present_end`
     - `FrameTimingCollector::collect_unseen`으로 새 사건만 꺼낸다. 고리 버퍼라 늦게 꺼내면 잃을 수 있다.
     - `profiler` 기능은 외부 패키지 `hdrhistogram`(7.5.4)을 끌어온다. 그 의존 `byteorder`, `num-traits`는 주 워크스페이스의 lock에도 있다.
   - **자기 창에 사건을 보내는 gpui 공개 API**(OS 입력이 아니다)
     - `Window::dispatch_event`(휠·키·마우스 사건), `dispatch_keystroke`, `dispatch_action`, `resize`
     - 포커스를 가져가지 않고 여는 `WindowOptions`의 `focus`
   - **원문 뷰**(T064)
     - `hbs_view_source::create(workspace, window, cx)`. 반환은 원문 뷰 엔터티다.
     - 그린 줄의 기록: `SourceView::painted_lines`
     - `Workspace::open_path`. 파일을 실제로 연다.
   - **다이어그램**(T066): `DiagramPanel::from_analysis`(모델 없이 `Analysis` 하나로 그린다), `DiagramPanel::new`(프로젝트의 문서를 관찰한다), 그리기 기록 `frame()`
   - **키트의 목록**은 픽셀 단위 스크롤 API를 내지 않는다. 휠 사건을 창에 보내면 목록이 움직인다.
   - **슬롯 카드는 아직 없다**(M2). 이번에 장면을 만들지 않는다.
   - **주 워크스페이스**
     - gpui는 루트 `[workspace.dependencies]`의 Zed 고정 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`이다.
     - 루트 `Cargo.toml`에 `[patch]`가 없다(Zed의 patch는 복제하지 않는다. `dependencies.md` 3장).
     - `.gitignore`는 모든 `target/`을 가린다.

## 목표

1. `spikes\perf-probe`의 독립 워크스페이스가 측정 실행 파일 하나를 만든다.
   - 창 하나에 가짜 1만 행 CSV를 원문 뷰와 다이어그램으로 띄운다.
   - R1~R5의 장면을 정해진 순서로 스스로 돈다.
   - 각 장면의 표본을 기록하고 목표와 나란히 적은 결과 파일을 남긴다.
2. 측정 빌드는 제품과 같은 패키지와 같은 gpui 커밋을 쓴다. 다른 것은 `profiler` 기능과 그것이 끌어오는 `hdrhistogram`뿐이라는 것을 명령으로 보일 수 있다.
3. 주 워크스페이스(lock, gate의 시험 구성, 제품 빌드)는 그대로다.
4. 사용자가 명령 한 줄로 띄우고 몇 분 기다리면 끝난다. 결과 파일은 exe 옆 폴더에 남아 매니저와 리뷰어가 읽을 수 있다.
5. 집계와 장면의 순서는 창 없는 시험으로 확인된다.

## 매니저 결정

1. **자리와 꼴**(결정 기록 32)
   - `spikes\perf-probe`에 독립 워크스페이스를 둔다. 자기 `Cargo.toml`(`[workspace]`)과 자기 `Cargo.lock`을 가진다.
   - 실행 파일 하나다. 패키지와 실행 파일의 이름은 네가 정한다.
   - 주 워크스페이스의 멤버가 아니다. 주 워크스페이스의 `Cargo.toml`, `Cargo.lock`, 어느 패키지의 매니페스트도 바꾸지 않는다.
   - 제품 실행 파일은 이것을 모른다.
2. **의존**
   - 제품 패키지(`hbs_view_source`, `hbs_view_diagram`, `hbs_project`, `hbs_ui`, 가짜 데이터에 필요하면 `hbs_doc`·`hbs_plan`·`hbs_catalog`)에 **경로 의존**으로 기댄다. 제품 코드를 복사하지 않는다.
   - gpui와 gpui_platform은 주 워크스페이스와 **같은 Zed 고정 커밋**이다. gpui에만 `profiler` 기능을 더한다.
   - `[patch]`는 주 워크스페이스와 같다(지금은 없다).
   - **새 외부 패키지는 `hdrhistogram` 하나다.** 이 워크스페이스 전용으로 승인됐다(결정 기록 32).
   - **lock**
     - 이 워크스페이스의 lock은 주 워크스페이스의 `Cargo.lock`을 복사해 시작한다. cargo가 더하고 빼는 것만 받는다. 판을 올리는 명령(`cargo update` 등)을 쓰지 않는다.
     - 그 결과 두 lock에 함께 있는 패키지는 이름·판·출처가 같다. 이 lock에만 있는 외부 패키지는 `hdrhistogram`뿐이다.
   - **같음을 확인하는 스크립트를 둔다**(`spikes\perf-probe` 안, ASCII `.ps1`). 확인할 것은 셋이다.
     - 두 lock의 Zed 출처가 모두 같은 한 커밋이다.
     - 함께 있는 패키지의 판·출처가 같고, 이 lock에만 있는 외부 패키지가 `hdrhistogram` 하나다(이 워크스페이스 자신의 패키지는 뺀다).
     - 두 `Cargo.toml`의 `[patch]`가 같다.
     - 어긋나면 무엇이 다른지 출력하고 실패한다. 자기 worktree 안의 파일만 읽는다.
3. **장면**(1만 행, 60Hz 기준. `quality-rules.md` 1장)

   | 장면 | 무엇을 하는가 | 재는 것 | 목표 |
   |---|---|---|---|
   | R1-a 원문 휠 | 원문 뷰를 프레임마다 같은 DIP씩 휠 사건으로 처음에서 끝까지 | 프레임마다 draw_start → present_end | p95 8ms, p99 16.7ms 이하 |
   | R1-b 원문 PageDown 반복 | 목록의 페이지 이동을 정해진 간격으로 되풀이 | 같다 | 같다 |
   | R1-c 원문 처음↔끝 | 처음과 끝을 오간다 | 같다 | 같다 |
   | R1-d~f 다이어그램 | 같은 셋 | 같다 | 같다 |
   | R2 키 입력 | 원문 뷰의 줄 편집기에 글자를 넣는다(한글 확정 문자열 포함) | 입력을 보낸 때 → 그 글자가 든 프레임의 present_end | 16.7ms 이하 |
   | R3 편집 확정 | 줄 편집을 확정한다 | 확정 → 새 글자가 원문 뷰에 그려진 프레임(프레임 수). 확정 → 다이어그램이 현재가 된 때 | 2프레임 안, 150ms 안 |
   | R4 열기와 첫 창 | 실행 파일 시작 → 첫 프레임 present_end. 파일 열기 요청 → 계획이 현재가 된 때 | 두 시간 | 500ms, 100ms 이하 |
   | R5 크기 바꾸기 | R1-a를 돌리며 정해진 크기 사이로 창 크기를 바꾼다 | R1과 같다 | R1과 같다 |

   - 장면의 순서·길이·간격·DIP와 크기 값은 네가 정해 코드 상수로 두고 근거를 주석에 적는다(ST-3). 명령줄 옵션이나 환경 변수로 바꾸지 않는다.
   - 표본이 너무 적은 장면(예: 100개 미만)은 그 사실을 결과에 적는다.
   - R2의 "입력을 보낸 때"는 프로그램 안에서 사건을 보낸 때다. OS 입력의 지연은 들지 않는다고 결과에 적는다.
   - R4의 "실행 파일 시작"은 `main` 진입 시각이다. 프로세스가 만들어진 때가 아니라고 적는다.
4. **입력과 창**
   - 장면은 gpui 공개 API로 자기 창에 사건과 동작을 보내 움직인다(`dispatch_event`, `dispatch_action`, 뷰의 공개 표면).
   - OS의 입력 API(SendInput 등)를 쓰지 않는다. 다른 창을 활성화하거나 읽지 않는다. 화면을 캡처하지 않는다(`AGENTS.md` 3절).
   - 창은 포커스를 가져가지 않게 연다(`WindowOptions`의 `focus: false`). 사용자가 다른 일을 하는 중일 수 있다. 실제로 포커스를 가져가지 않는지는 사용자 확인이다.
   - 가림은 늘 "미측정"으로 적는다. 자기 창의 상태(gpui가 주는 활성·보임)는 적어도 된다. 그것을 "가리지 않았다"의 뜻으로 쓰지 않는다.
5. **데이터.** 가짜 1만 행 CSV를 실행 파일이 만든다.
   - 값은 지어낸 것이다: 가짜 명령 이름, 문서 02 §1의 예시값 꼴(FX-1·FX-2).
   - 파일은 exe가 있는 폴더 아래 전용 폴더에 쓰고 연다. 사용자 폴더(문서, AppData)를 쓰지 않는다.
   - 다이어그램의 명령 지식도 실행 파일 안의 가짜다. 창 제목과 결과 파일에 "가짜 데이터 — 개발용 측정"을 적는다.
6. **결과**
   - 결과는 exe 옆 전용 폴더에 두 파일로 남긴다.
     - 원자료: 장면·프레임마다의 시간
     - 요약
   - 요약에 들어가는 것
     - 조건: release 여부, 창 크기, 주사율 보고값, 시작 시각, 가림 미측정, 부하 미통제
     - 장면마다 n, 중앙값, p95, p99, 최댓값, 16.7ms를 넘은 수
     - 목표 값
     - "이 실행의 표본에서 목표 이하인가"
   - debug 빌드로 돌면 요약 맨 위에 "debug — 목표 판정에 쓰지 않는다"를 적는다.
   - 결과는 저장소에 커밋하지 않는다.
   - 끝나면 창에 요약을 보이고 스스로 닫지 않는다. 사용자가 닫는다.
7. **누가 돌리는가.**
   - 개발자는 빌드하고 창 없는 시험을 돌린다. 실제 창은 띄우지 않는다.
   - 첫 측정은 사용자가 띄운다(보고서의 명령 한 줄). 단계 종료의 측정도 같다.
8. **범위 밖**
   - 슬롯 카드 장면(M2 뒤 다음 작업)
   - 고주사율 목표
   - GPU·표시 시각
   - 반응성을 고치는 일(P2·P3. 결과를 본 뒤 매니저가 정한다)
   - 제품 코드와 주 워크스페이스 매니페스트·lock의 변경
9. **담당과 리뷰.** 담당은 __DEV__다. 리뷰어는 매니저가 정한다. 초안을 쓴 reviewer-hbstudio-3은 리뷰하지 않는다. 리뷰어는 gate 대신 "보고" 절의 검증 명령을 직접 돌린다(`reviewer.md` 3절).

## 필독

- `AGENTS.md`(Instruction-Rev 11): 3절(입력 합성·화면 읽기 금지, 띄우는 창), 4절 규칙 2·4, 5절(독립 워크스페이스, 툴체인, `target\`, 메모리), 6절, 8절, 9절
- `docs\architecture\quality-rules.md` 1장 전부(PF-1~PF-5, 반응성 목표 R1~R6, 측정 방법), ST-3·ST-4, FX-1·FX-2, TS-5·TS-6·TS-9·LN 전부
- `docs\spec\requirements.md` NFR-8과 그 수용 기준, 2장 끝 AC-R.1·AC-R.2
- `docs\roadmap.md` 단계 표 아래의 반응성 측정 줄
- `docs\architecture\dependencies.md` 1장(hdrhistogram의 "측정 워크스페이스 전용" 줄), 3장(patch), 5장, 6장
- `docs\process\workflow.md` 7절(라이선스 검사와 `publish` 제한)
- `docs\interfaces\hbs_project.md` 10절·11절(Workspace, 열기, 파생 결과의 현재/낡음)
- `docs\interfaces\hbs_ui.md`(목록, T058 키 등록 의무)
- 조율 폴더 `tasks\T007-list-spike\report-r2.md`의 "측정 조건과 규모 비교"와 리뷰 r1·r2(무엇이 잘못됐고 무엇을 재지 못했는가)
- T064·T066 보고서의 공개 표면(조율 폴더 `tasks\T064-source-view\report-r3.md`, `tasks\T066-diagram-view\report-r1.md`)

## 제약

### 수정 가능 경로
- spikes/perf-probe/**

### 이번에 허용하는 보호 경로
- 없음

### 접점
- 쓰는 접점: 모델 계층(접점 2: Workspace, 열기, 파생 결과), 키트(접점 3), 원문 뷰와 다이어그램의 공개 표면(T064·T066 보고서)
- 제안할 접점: 없다.

### 승인된 의존성 변경
- 이 워크스페이스에서만
  - gpui 기능 `profiler`
  - 새 외부 패키지 `hdrhistogram` 7.5.4. `dependencies.md`의 "측정 워크스페이스 전용" 줄, 결정 기록 32
  - 제품 패키지에 경로 의존
- 주 워크스페이스는 바꾸지 않는다.

### 범위 밖
- 결정 8 전부
- `spikes/perf-probe/**` 밖의 모든 변경. 제품 패키지에 표면이 모자라 보이면 멈추고 보고한다.

### 그 밖의 제약
- **제품과 분리.** 제품 코드와 제품 실행 파일에 측정 코드나 스위치가 없다(ST-4). 측정 코드는 이 워크스페이스에만 있다.
- **장면의 입력.** 결정 4대로 gpui 공개 API로 자기 창에만 보낸다. OS 입력 API, 다른 창의 열거·상태 읽기, 화면 캡처가 없다. 리뷰어가 코드로 확인한다.
- **기다림.** 장면 사이의 기다림은 프레임 사건과 모델의 알림으로 한다. 시험에서 sleep을 쓰지 않는다(TS-6). 실제 창의 장면 간격은 프레임 수로 센다.
- **메모리.** 1만 행 하나로 한다. 기록은 장면마다 정해진 상한 안에서 한다. 상한은 코드 상수이고 근거를 주석에 적는다(ST-3).
- **빌드 위치와 툴체인**
  - cargo는 자기 worktree 루트를 현재 폴더로 두고 `--manifest-path spikes\perf-probe\Cargo.toml`로 부른다.
  - 산출물은 `--target-dir target\perf-probe`로 자기 worktree의 `target\` 아래에 둔다. `CARGO_TARGET_DIR`을 쓰지 않는다.
  - `spikes\perf-probe`에 툴체인 파일을 두지 않는다. 루트의 override가 그대로 쓰인다.
  - gpui를 따로 한 번 빌드하므로 `-j 4`, cargo는 한 번에 하나다.
- **lint.** 이 워크스페이스도 주 워크스페이스와 같은 lint를 쓴다: rustfmt, clippy 경고 0, 테스트 밖 `unwrap`·`expect`·`dbg!`·`todo!` 금지. 소스는 LF, `.ps1`은 ASCII다(LN).
- **시험**
  - 창 없는 시험이 다음을 확인한다.
    - 집계: n, 중앙값, p95·p99의 백분위 방식, 최댓값, 넘은 수. 손으로 계산한 기대값과 비교한다(TS-5).
    - Draw와 Present 사건의 짝짓기: 짝 없는 사건을 숨기지 않고 센다.
    - 장면의 순서
    - 결과 요약의 문구: 미측정, debug, OS 입력 제외, 표본 부족
  - 시험 플랫폼의 시간은 실제 시간이 아니다. 시험에서 목표 판정을 단정하지 않는다.
- 장면의 구현, 집계의 구조, 결과 파일의 꼴은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

경계

1. 커밋된 변경은 `spikes/perf-probe/**`뿐이다. 주 워크스페이스의 다음이 기준 커밋과 같다: `Cargo.toml`, `Cargo.lock`, 모든 패키지의 매니페스트(`git diff --exit-code <기준> -- Cargo.toml Cargo.lock crates`가 비었다).
2. 주 워크스페이스의 제품 빌드에 `profiler`가 없다.
   - `cargo tree --locked -p hbstudio -e features -i gpui`의 출력에 `profiler`가 없다.
   - 주 워크스페이스의 `Cargo.lock`에 `hdrhistogram`이 없다.
   - 두 출력을 보고서에 붙인다.
3. 같음 확인 스크립트(결정 2)가 통과한다.
   - Zed 출처가 하나의 같은 커밋이다.
   - 함께 있는 패키지의 판·출처가 같다.
   - 이 lock에만 있는 외부 패키지가 `hdrhistogram` 하나다.
   - `[patch]`가 같다.
   - 스크립트가 실패해야 하는 두 경우를 임시로 만들어 실패를 보이고 되돌린다: 다른 커밋의 Zed 출처, 이 lock에만 있는 외부 패키지 하나 더.
4. 이 워크스페이스의 라이선스·출처 검사가 통과한다. 명령은 "보고"의 4다.
   - `hdrhistogram`의 라이선스가 허용 목록 안이다(`dependencies.md` 5장).
   - Zed의 git 패키지는 3이 보인 대로 주 워크스페이스의 gate가 확인한 것과 같은 커밋이다.
5. 측정 코드에 다음이 없다: OS 입력 API, 다른 창의 열거·상태 읽기, 화면 캡처, 명령줄 인자 해석, 환경 변수 읽기, 네트워크.

동작(창 없는 시험)

6. 집계가 손으로 계산한 값과 같다. 짝수·홀수 표본, 같은 값이 겹친 표본, 표본 1개, 0개를 넣는다.
   - 표본 0개는 "표본 없음"이다. 0ms가 아니다(FB-5).
7. Draw와 Present 사건을 짝지어 draw_start → present_end를 만든다. 짝 없는 Draw와 Present의 수가 결과에 남는다.
8. 장면이 결정 3의 순서로 돈다. 각 장면이 다음 장면 전에 끝난다(시험 플랫폼에서 장면의 단계 수를 센다).
9. 요약에 결정 6의 조건과 문구가 모두 있다: 가림 미측정, 부하 미통제, OS 입력 지연 제외(R2), 시작 시각의 뜻(R4), debug 표시, 표본 부족 표시.
10. 가짜 데이터의 파일이 exe 옆 전용 폴더에만 쓰인다. 다른 자리에 쓰는 길이 코드에 없다.

빌드와 보고

11. "보고"의 검증 명령 1~6이 모두 통과한다. 보고서에 출력의 끝부분을 그대로 붙인다.
12. release 실행 파일의 절대 경로를 보고서에 적는다. 개발자는 띄우지 않는다.
13. **사용자가 띄울 때의 안내**를 보고서에 붙인다.
    - 명령 한 줄
    - 걸리는 시간
    - 그동안 창을 가리지 말 것(가림은 재지 않으므로 결과가 달라질 수 있다)
    - 결과 파일의 자리
    - 끝난 뒤 창을 닫는 법
14. 시험의 수와 시간, 빌드 시간(gpui를 따로 빌드한 첫 빌드 포함)과 `target\perf-probe`의 크기를 적는다.

## 추측 금지

- CPU 측 시간이 목표 이하라는 것을 "끊김이 없다"로 쓰지 않는다. 표시는 R6의 사용자 점검이다.
- 주사율 보고값이 실제 모니터의 주사율이라고 단정하지 않는다. gpui가 보고한 값이라고 적는다.
- 시험 플랫폼의 시간으로 성능을 말하지 않는다.
- T007의 수치를 이번 결과와 직접 비교하지 않는다(장면과 계측이 다르다).
- 측정 빌드가 제품 빌드와 같은 성능이라고 쓰지 않는다. 다른 것(`profiler` 기능의 기록)을 결과에 적는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\__TASK__-perf-probe\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증(gate 대상이 아니다. 자기 worktree 루트에서 `. .\ops\env.ps1` 뒤, 차례로 하나씩)
  1. `cargo fmt --manifest-path spikes\perf-probe\Cargo.toml --all -- --check`
  2. `cargo clippy --locked --manifest-path spikes\perf-probe\Cargo.toml --all-targets --target-dir target\perf-probe -j 4 -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo`
  3. `cargo test --locked --manifest-path spikes\perf-probe\Cargo.toml --target-dir target\perf-probe -j 4`
  4. `cargo deny --manifest-path spikes\perf-probe\Cargo.toml --all-features --locked --target x86_64-pc-windows-msvc --config deny.toml check licenses sources`
     - 주 워크스페이스의 `deny.toml`을 그대로 쓴다.
     - `publish = false`인 패키지(Zed git 패키지와 우리 패키지)는 cargo-deny가 건너뛸 수 있다. 그 몫은 3의 같은 커밋 확인이 맡는다(`workflow.md` 7절).
  5. `powershell -NoProfile -ExecutionPolicy Bypass -File spikes\perf-probe\<같음 확인 스크립트>`
  6. `cargo build --locked --release --manifest-path spikes\perf-probe\Cargo.toml --target-dir target\perf-probe -j 4`
  7. 주 워크스페이스에서: `cargo tree --locked -p hbstudio -e features -i gpui`, `git diff --exit-code <기준> -- Cargo.toml Cargo.lock crates`, 주 `Cargo.lock`에서 `hdrhistogram` 찾기(없어야 한다)
- 보고서에 적을 것
  - 장면의 상수와 근거
  - 결과 파일의 꼴
  - 같음 확인 스크립트의 출력과, 실패해야 하는 두 경우의 출력(기준 3)
  - 검증 7의 출력(기준 2)
  - 창을 연 꼴(결정 4)
  - 사용자 안내(기준 13)
- 창의 마지막 줄: `REPORT __TASK__ r1 <커밋> gate=PASS|FAIL` (gate 대상이 아니므로 검증 1~7의 결과로 적는다)
