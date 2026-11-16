# T002 gpui 고정 빌드 스파이크 (S1)
- task: T002-gpui-spike | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T002-gpui-spike | base: main@e837931fd927a175d2c7202d7269a06e968946de | Instruction-Rev: 2

## 문제

UI는 gpui를 Zed 저장소의 한 커밋에 고정한 git 의존으로 쓰기로 했다(`docs\adr\0005-inhouse-widgets-on-pinned-gpui.md`). crates.io의 gpui 0.2.2는 2025-10 이후 갱신이 없고 Windows 한글 IME 수정이 빠져 있기 때문이다. 그런데 이 방식은 이 PC에서 한 번도 빌드해 보지 않았다. 조사에서 나온 걸림돌은 이렇다(확인 전까지는 가설이다).

- Zed 루트 `Cargo.toml`의 `[patch.crates-io]`(async-task, async-process 등 13건)와 Zed의 rustflags는 gpui를 의존으로 쓰는 쪽에 적용되지 않는다. 일부가 없으면 빌드가 안 되거나 실행기가 다르게 동작할 수 있다.
- Zed main은 gpui를 `gpui`와 `gpui_platform` 등으로 나눴고, `gpui_platform`은 crates.io에 없다.
- 이 PC의 Visual Studio 2022는 17.8이다. Zed 빌드 문서가 요구하는 구성요소(Spectre 완화 라이브러리 등)가 없을 수 있다. gpui만 쓸 때도 필요한지는 모른다.

UI 작업 전체가 이 확인에 달려 있다. 로드맵의 M0 스파이크 S1이다(`docs\roadmap.md`).

## 목표

"gpui와 gpui_platform을 한 커밋에 고정하고 Rust 1.98.1 MSVC로 빌드해 창을 띄울 수 있는가"에 예 또는 아니오로 답한다. 예라면 다른 사람이 그대로 재현할 수 있는 조건을 기록한다. 아니오라면 어디서 왜 막히는지 기록한다.

## 필독

- `AGENTS.md`
- `docs\adr\0005-inhouse-widgets-on-pinned-gpui.md`
- `docs\architecture\dependencies.md`
- `docs\roadmap.md`의 M0

## 제약

### 수정 가능 경로
- spikes/gpui/**

### 이번에 허용하는 보호 경로
- spikes/gpui/**/Cargo.toml (독립 워크스페이스의 매니페스트)
- spikes/gpui/**/Cargo.lock (그 워크스페이스의 lock)
- spikes/gpui/**/.cargo/** (필요한 경우에만)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 없음

### 승인된 의존성 변경
- 이 스파이크의 독립 워크스페이스에 한해 `gpui`, `gpui_platform`(Zed 저장소, 커밋 고정)과, 빌드에 꼭 필요하다고 확인된 Zed `[patch.crates-io]` 항목의 복제. 루트 워크스페이스에는 아무것도 추가하지 않는다.

### 범위 밖
- 루트 `Cargo.toml`과 `crates\`. 같은 시간에 dev-a가 T001에서 만들고 있다.
- 위젯, 입력창, 한글 IME 조합 동작(S2), 대량 목록(S3), 캡처 자동화(S8). 뒤의 작업이다.

### 그 밖의 제약
- `spikes\gpui`는 루트 워크스페이스와 무관한 독립 Cargo 워크스페이스로 둔다.
- 이 브랜치는 main에 병합하지 않는다. main에 들어가는 것은 보고서의 결론뿐이다. 그래도 커밋은 한다. 리뷰어가 같은 커밋에서 빌드 시간과 라이선스를 따로 측정한다(S4, S5).
- 고정할 커밋은 Zed의 안정 릴리스 태그가 가리키는 커밋에서 고른다. 여러 커밋을 시도했다면 전부 기록한다.
- gpui-kit, gpui-component, gpui-pre 같은 제3자 패키지를 쓰지 않는다. GPL인 Zed 크레이트를 의존에 넣지 않는다. gpui 소스를 고치지 않는다.
- GNU 툴체인으로 시도하지 않는다.
- 시스템에 아무것도 설치하지 않는다. 빠진 구성요소가 있으면 무엇이 왜 필요한지 보고하고 멈춘다.
- 분량은 반나절이다. 그 안에 빌드가 안 되면 원인과 시도한 것을 보고하고 끝낸다. 그 경우 사용자가 다음 방법을 정한다.
- 창을 띄우는 확인은 짧게 하고 프로세스를 반드시 끝낸다. 사용자가 이 PC를 쓰고 있다.

## 수용 기준

보고서와 브랜치만 보고 확인할 수 있어야 한다.

1. `spikes\gpui`에서 `cargo build --locked`가 dev와 release 모두 성공한다. 명령과 출력 끝부분이 보고서에 있다.
2. 실행하면 창이 뜨고 한글 문자열과 영문 문자열이 보인다. 증거로 창 캡처 PNG 한 장을 `D:\hbstudio-wt\coord\tasks\T002-gpui-spike\`에 둔다. 캡처가 안 되면 이유를 적는다.
3. release exe를 다른 폴더로 복사해 실행해도 창이 뜬다. dev 빌드도 같은지 확인하고 차이가 있으면 적는다.
4. 보고서에 다음이 있다.
   - 고정한 커밋과 고른 근거
   - Zed의 `[patch.crates-io]` 중 복제해야 했던 항목과, 복제하지 않았을 때의 증상
   - 필요했던 rustflags, feature, 시스템 구성요소
   - 전체 빌드 시간과 한 줄 수정 후 빌드 시간(dev, release), release exe 크기
   - 의존 그래프에 들어온 git 출처 목록
   - 한글이 어떤 글꼴로 그려졌는지(확인할 수 있으면)
5. 빌드가 안 되면: 막힌 단계, 오류 원문, 시도한 커밋과 patch 조합, 다음에 시도할 만한 것.

## 추측 금지

- 빌드가 되는 이유나 안 되는 이유를 확인하지 못했으면 모른다고 쓴다.
- "문제"에 적은 걸림돌은 조사 결과이지 이 PC에서 확인한 사실이 아니다.
- hilbench와 무관한 작업이다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T002-gpui-spike\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate가 아직 없다. `.\ops\env.ps1` 실행 뒤 `spikes\gpui`에서 `cargo build --locked`, `cargo build --locked --release`, 그리고 수용 기준 2·3의 실행 확인.
- 창의 마지막 줄: `REPORT T002 r1 <커밋> gate=PASS|FAIL` (gate가 없으므로 수용 기준 1~3의 결과로 적는다)
