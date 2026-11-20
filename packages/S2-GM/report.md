# S2-GM 보고
- rev: 14 | package: S2-GM | status: done
- branch: pkg/S2-GM | commit: 4cb5f80ecbb4e55c5b005c7f08ef4d2612e4344d | gate: PASS

## 변경 요약

### 행 1

- 커밋: `4cb5f80ecbb4e55c5b005c7f08ef4d2612e4344d`. base `477569751d42d893502d0c8ea3eaffdd73c2f36e` 위의 커밋 하나다.
- 한 일(`crates/hbs_view_source/examples/measure/`만 고쳤다. 매니페스트, 원문 뷰, 키트, fixture는 그대로다):
  - `main.rs`: 행 c1의 빈 자리를 채웠다. 문서 셋을 만들고, 하나씩 재고, 보고를 찍는다. 표본 수는 상수 `PLAN`(준비 10회, 타자 200, 바퀴 사건 200)이다.
  - `documents.rs`: 문서 셋을 예 안에서 만든다. 예에서는 fixture 이름을 부를 수 없다(`tools/README.md` "Fixture paths").
    - 1만 줄 문서: 304 720바이트, 가장 긴 줄 60바이트.
    - 한도 크기 문서: 정확히 `DOCUMENT_MAX_BYTES`(2 097 152바이트), 68 290줄.
    - 아주 긴 줄 변형: 역시 2 097 152바이트, 34 191줄. 가운데에 1 MiB(1 048 576바이트) ASCII 줄이 하나 있다.
    - 평범한 줄은 `.hbt` 모양의 줄 여덟 꼴을 돌아가며 쓴다(2칸 들여쓰기, 한글 주석 줄, 20~60바이트).
  - `run.rs`: 문서 하나를 잰다. 순서는 이렇다.
    1. 파일을 `hbs_testkit::scratch_dir`의 폴더(`target\testkit\` 아래)에 쓴다.
    2. `TestAppContext::single()`에서 진짜 `Documents`로 연다.
    3. 1920×1080 시험 창에 `SourceView`를 두고 포커스를 준다.
    4. 재는 줄을 `reveal`로 드러낸다.
    5. 바퀴 사건으로 넘기기를 잰다. 그다음 같은 줄의 머리에서 타자를 잰다.
    6. 폴더를 지운다.
    - 창은 시험 플랫폼의 것이다. `gpui_platform`도, 실제 창도, OS 입력도 쓰지 않는다(결정 13절).
    - 사건 하나는 update 하나로 보낸다. 시험 플랫폼은 그 update의 끝에서 더러워진 창을 그린다. 그래서 사건, 그 사건이 낳은 효과, 그 사건이 청한 프레임이 모두 그 update 안에 든다.
    - 뿌리 뷰의 `render`가 프레임마다 시작 시각을 적는다. 한 프레임의 끝은 다음 프레임의 시작이거나 update의 끝이다.
  - `report.rs`: 보고의 필드와 통계를 맡는다. 통계는 가장 가까운 순위(nearest rank)로 고른다.
  - `build_info.rs`: 빌드 프로필과 커밋을 읽는다.
    - 프로필은 `cfg!(test)`와 `cfg!(debug_assertions)`에서 읽는다. 읽은 근거도 함께 찍는다.
    - 커밋은 git의 파일(`.git` → `gitdir` → `HEAD` → `commondir` 아래의 ref 파일, 없으면 `packed-refs`)에서 읽는다. 프로세스는 띄우지 않는다.
    - 읽지 못하면 `알 수 없음(이유)`를 찍는다.
  - `tests.rs`: 창 없는 시험 둘.
    - 시험 하나는 `main`과 같은 측정을 돌리고 필드가 모두 찍히는지 본다. 시간은 단언하지 않는다. sleep도 쓰지 않는다.
    - 다른 시험은 손으로 계산한 표본으로 nearest rank를 본다.
- 계획과 달라진 곳과 이유:
  - 창 없는 시험이 표본 수를 줄이지 않고 `main`과 같은 측정을 돌린다. 그래서 시험이 보는 출력이 예가 찍는 출력 그대로다. 대가로 이 시험은 test 프로필에서 약 80초 걸린다(gate의 tests 단계에서 80.19초).
  - `hbs_workspace.md` 222행과 273행은 측정 예가 `fixtures::doc_at_limit()`(`main.on` 262 144줄)로 R2를 잰다고 적는다. 그러나 예에서는 fixture 경로를 부를 수 없다(gate의 `layers`). 그래서 brief대로 한도 크기의 문서를 예 안에서 만들었다(요청 3).
- 주도 세션에 넘길 요청: 아래 "리드에게 요청"의 1~4.

## 수용 기준별 근거

1. **예가 창 없이 돌고 필드를 모두 찍는다. 그 시험이 핵심 gate에서 돈다.**
   - `cargo run -p hbs_view_source --example measure`가 시험 플랫폼에서 돈다.
   - 찍는 것:
     - 빌드: `빌드 프로필:`과 `빌드 커밋:` 줄.
     - 배치한 창의 크기: `창 크기: 1920×1080 논리 픽셀, 배치한 글 영역 48행 × 206칸`. 행은 글 영역 높이를 행 높이로 나눈 수다. 칸은 글 영역 폭을 내용 글꼴의 빈칸 폭(키트와 같이 잰 것)으로 나눈 수다.
     - 측정마다: 표본 수, 중앙값, p95, p99, 최댓값.
     - 부하: `부하 통제:` 줄. 이 예는 부하를 통제하지 않는다고 찍고, 함께 돌던 일은 돌린 사람이 보고에 적는다고 찍는다.
     - 시험 플랫폼의 글자 체계가 Windows의 것이 아니라는 문장(`글자 체계:`).
     - CPU 쪽 벽시계 시간만 잰다는 문장(`잰 시간:`).
   - 시험 `tests::the_report_prints_the_build_the_window_the_samples_the_statistics_and_the_load_field`가 보는 것:
     - 위의 줄이 모두 있다. 커밋은 40자리나 64자리 16진수여야 한다.
     - 문서 셋의 머리에 손으로 쓴 값이 있다: 10 000줄, 2 097 152바이트 둘, 가장 긴 줄 1 048 576바이트.
     - 문서마다 창 크기 줄이 있고 행과 칸이 1 이상이다.
     - 타자 줄과 넘기기 줄에 표본 수, 그리고 ms 단위의 네 값이 있다. 타자 표본은 200개이고 넘기기 표본은 200개 이상이다.
   - 이 시험이 잡는 변이:
     - 필드 하나를 빼거나 이름을 바꾸면 실패한다.
     - 측정이 표본을 하나도 내지 않아도 실패한다. `Stats::of`가 panic하기 때문이다.
     - 문서가 한도 크기가 아니어도 실패한다. 머리 값이 손으로 쓴 값과 다르기 때문이다.
     - 커밋을 읽는 길이 깨지면 실패한다. `알 수 없음`은 16진수가 아니기 때문이다.
   - `tests::statistics_take_the_nearest_rank_of_the_sorted_samples`가 잡는 변이: 순위 계산이 틀리는 것(올림 대신 내림, 0부터 센 순위, 정렬하지 않음).
   - 측정 자체도 확인하며 잰다. 바퀴 사건마다 스크롤 거리가 기대한 만큼(0.5 px 안) 움직였는지 본다. 키 사건마다 위젯이 쥔 글이 1바이트 늘었는지 본다. 둘 다 프레임이 적어도 하나 그려졌는지 본다. 하나라도 어긋나면 panic하고 값을 내지 않는다.
   - gate의 tests 단계가 이 예의 시험을 돌렸다: `Running unittests examples\measure\main.rs`, `2 passed`, `finished in 80.19s`.
2. **이 worktree에서 한 번 돌린 값(test 프로필), 돌린 명령, 그때의 부하.**
   - 명령(커밋 `4cb5f80`의 깨끗한 작업 트리, `D:\hbstudio-wt\g2`, `.\ops\env.ps1` 뒤):
     `.\tools\cargo.ps1 test -p hbs_view_source --example measure --all-features --locked '--' --nocapture`
   - 부하:
     - 시작 직전에 다른 worktree의 cargo 하나가 빌드 자리 slot-1을 쥐고 있었다(22:13:06 시작, cargo 프로세스 둘). 그때 CPU 전체 사용률은 42%였다(`\Processor(_Total)\% Processor Time`, 2초 표본 하나).
     - 이 측정은 slot-2를 받았다. 끝난 뒤에는 자리를 쥔 이가 없었고 cargo도 돌지 않았다.
     - 그 빌드가 측정 동안 언제까지 돌았는지는 모른다. 부하는 통제하지 않았다. 논리 프로세서는 16개다.
   - 값(test 프로필, 최적화 없음, 시험 플랫폼의 글자 체계, 창 1920×1080 논리 픽셀, 글 영역 48행 × 206칸, 행 높이 22.5 px, 빈칸 폭 9 px. 측정마다 준비 10회는 뺐다):

     | 문서 | 측정 | 표본 | 중앙값 | p95 | p99 | 최댓값 |
     |---|---|---|---|---|---|---|
     | 1만 줄(304 720 B) | 타자 한 글자 | 200 | 2.043 ms | 2.598 ms | 2.944 ms | 3.023 ms |
     | 1만 줄 | 넘기기 한 프레임 | 200 | 1.127 ms | 1.641 ms | 1.696 ms | 1.897 ms |
     | 한도 크기(2 097 152 B, 68 290줄) | 타자 한 글자 | 200 | 6.166 ms | 7.693 ms | 8.332 ms | 8.495 ms |
     | 한도 크기 | 넘기기 한 프레임 | 200 | 1.121 ms | 1.597 ms | 1.728 ms | 1.956 ms |
     | 한도 크기, 1 MiB 줄 하나 | 타자 한 글자 | 200 | 205.349 ms | 230.944 ms | 265.114 ms | 483.185 ms |
     | 한도 크기, 1 MiB 줄 하나 | 넘기기 한 프레임 | 200 | 77.098 ms | 96.446 ms | 179.613 ms | 255.302 ms |

     - 타자: 키 사건 하나부터 그 글자가 든 첫 프레임의 끝까지다. 재는 줄의 머리에서 a부터 z까지 차례로 친다. 문서는 끝에서 210바이트 커진다.
     - 위젯이 첫 프레임 뒤에 프레임 하나를 더 청한 표본(배치한 줄이 넓어짐, `hbs_ui.md` 46.12)은 문서마다 188개, 195개, 200개였다. 그 프레임은 타자 시간에 들지 않는다.
     - 넘기기: 프레임 하나의 시작부터 끝까지다. 바퀴 사건 한 번에 3행씩 넘기고, 재는 줄이 보이는 채로 오르내린다. 사건마다 프레임은 하나였다.
   - 같은 날 개발 중에 부하를 적지 않고 두 번 더 돌렸다(dev 프로필 한 번, test 프로필 한 번). 값은 위와 같은 크기였다. 1 MiB 줄 문서의 타자 중앙값은 216.5 ms와 205.5 ms, 넘기기 중앙값은 76.7 ms와 75.9 ms였다. 이 둘은 근거로 내지 않는다.
3. **핵심 gate가 통과한다.** 아래 gate 출력. 마지막 줄은 `[gate] PASS (core: ...)`다. 커밋은 gate를 통과한 작업 트리 그대로다.

## 설계 결정과 이유

- **창 없음과 글자 체계.**
  - `TestAppContext::single()`의 시험 플랫폼만 쓴다(OD-25 (a), 결정 13절).
  - 시험 플랫폼의 글자 체계는 글자 모양을 실제 글꼴로 잡지 않고 글리프를 그리지 않는다. 그래서 출력의 `글자 체계:` 줄이 Windows의 것이 아니라고 말한다.
  - 1 MiB 줄의 값은 특히 Windows에서 다를 것이다. 시험 플랫폼의 줄 배치는 글자 수에 비례하는 단순한 일이고, DirectWrite의 모양 잡기와 래스터화는 들지 않는다.
- **무엇을 한 표본으로 보는가.**
  - R2는 입력 사건부터 그 변경이 든 프레임의 제출 끝까지다. 그래서 타자 표본은 키 사건 직전부터 첫 프레임의 끝까지다.
  - 첫 프레임 뒤에 위젯이 청한 프레임은 실제 앱에서는 다음 vsync에 그려진다. 그래서 타자 표본에 넣지 않고 수만 찍는다.
  - R1은 한 프레임의 CPU 쪽 시간이다. 그래서 넘기기 표본은 프레임 하나다. 사건 하나가 그린 프레임은 모두 표본에 넣는다.
  - 제출 끝: 시험 플랫폼에는 렌더러가 없다. 프레임의 끝은 `Window::draw`가 끝난 뒤의 첫 시각, 곧 다음 프레임의 `render` 시작이나 update의 끝이다. 그 사이의 효과 처리(미룬 notify 하나)도 들어간다.
- **창 크기.** 1920×1080(시험 디스플레이 전체, 배율 1)이다. 편집기가 창을 채운다. 한 프레임이 그리는 줄이 많은 쪽, 곧 비관적인 쪽을 골랐다. 셸의 패널, 탭, 상태 표시줄은 없다.
- **넘기기 방식.**
  - 한 번에 3행씩이다. Windows 기본 바퀴 한 눈금이 3줄이다. 픽셀 델타로 보낸다. 키트의 시험과 같은 길이다.
  - 재는 줄이 보이는 채로 오르내린다. 1 MiB 줄 변형에서 모든 프레임이 그 줄을 그리게 하려는 것이다. 다른 두 문서에도 같은 방식을 써서 셋을 견줄 수 있다.
- **타자 자리.**
  - 줄의 머리에서 친다. 1 MiB 줄에서 캐럿이 가로로 멀리 가지 않는다. 그래도 위젯은 보이는 줄을 통째로 다시 배치한다. 원본의 세대가 바뀌면 배치한 행을 모두 버리기 때문이다(`hbs_ui` `editor/element.rs`의 `prepare`).
  - 이어 친다. 실제 타자처럼 이력이 한 걸음으로 합쳐진다.
- **1 MiB 줄.** 한도의 절반이다. 시험 플랫폼의 폭으로 약 9.4M px이고 2^24 px 아래라서, `f32` 위치의 반올림(`ux.md` 4.6)이 측정에 섞이지 않는다. 한도에 가까운 줄(약 2M 글자)은 재지 않았다.
- **커밋 읽기.**
  - 빌드 스크립트는 둘 수 없고(매니페스트는 범위 밖) 프로세스도 띄울 수 없다(설계 11장 규칙 3). 그래서 git의 파일을 읽는다.
  - 찍는 커밋은 돌릴 때의 HEAD다. 커밋하지 않은 변경이 있었는지는 보지 않는다. 출력도 그렇게 말한다.
  - 실행 중에는 환경 변수를 읽지 않는다. 컴파일 때의 `env!("CARGO_MANIFEST_DIR")`만 쓴다(`hbs_testkit::scratch_dir`과 같다).
- **프로필.** cargo는 예에 프로필 이름을 주지 않는다. 그래서 `cfg(test)`와 `debug_assertions`에서 읽고, 그렇게 읽었다고 찍는다. `cargo run --profile test`는 `dev (예 빌드, …)`로 찍힌다. 이 작업공간에서는 두 프로필의 설정이 같다.
- **표본 수.** 200이다(nearest rank에서 p99는 198번째 값). 일회성 비용을 빼려고 준비 10회는 뺐다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\S2-GM\scope.txt base=477569751d42d893502d0c8ea3eaffdd73c2f36e; 6 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 6 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 258 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 316 include_str!/include_bytes! call(s) in 14 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 984 files outside legacy/ (984 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 24 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_view_source]; crate entries []; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 403 file(s) from 15 dep-info file(s); none under legacy/, every .rs file scanned; 165 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
     Running unittests examples\measure\main.rs (target\debug\examples\measure-63f8800250307214.exe)
running 2 tests
test tests::statistics_take_the_nearest_rank_of_the_sorted_samples ... ok
test tests::the_report_prints_the_build_the_window_the_samples_the_statistics_and_the_load_field ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 80.19s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

(`[gate]` 줄은 전부다. tests 단계의 cargo 출력에서는 이 예의 부분만 옮겼다. 전체 로그는 D:\hbstudio-wt\g2\target\s2gm-gate.log, 측정 실행의 로그는 D:\hbstudio-wt\g2\target\s2gm-measure.log다.)

## 계약과 다른 점, 남은 것

- `hbs_workspace.md` 222행과 273행은 `fixtures::doc_at_limit()`를 적는다. 예는 같은 크기(`DOCUMENT_MAX_BYTES`)의 문서를 스스로 만든다. 줄의 꼴은 다르다(`main.on` 8바이트 대신 20~60바이트의 `.hbt` 모양 줄).
- 재지 않은 것:
  - 한글 조합의 타자(R2가 포함하라는 것). brief는 "글자 하나를 친 일"만 요구했고, 시험 플랫폼의 IME는 실제 입력기가 아니다.
  - 키 이동 중의 프레임(R1).
  - 창 크기를 바꾸는 동안(R5).
  - 열기, 해석, 계획(R4).
  - 릴리스 빌드.
- 이번 값은 최적화 없는 test 프로필의 것이다. 목표 R1~R5(릴리스 빌드)와 바로 견줄 수 없다.
- 창 없는 시험이 gate에서 약 80초 걸린다. 대부분 1 MiB 줄 문서의 몫이다.
- 소유자 확인 필요: 없음. 창을 띄우지 않았고 화면을 읽지 않았다.

## 의존성과 lock 변경

없음. 매니페스트와 `Cargo.lock`은 그대로다. 예는 이미 선언된 일반 의존과 dev 의존만 쓴다: `gpui`(test-support), `hbs_ui`, `hbs_workspace`, `hbs_text`, `hbs_view_source`, `hbs_testkit`.

## 리드에게 요청

1. **GD-15와 GD-21을 판단할 때 릴리스 빌드의 값도 보기를 권한다.** 목표 R1~R6은 릴리스 빌드의 것이다. 명령은 `.\tools\cargo.ps1 run -p hbs_view_source --example measure --release`다. worktree의 `target\release`에 gpui부터 새로 빌드한다. 이 꾸러미에서는 돌리지 않았다.
2. **1 MiB 줄의 비용이 어디서 오는지는 재지 않았다.**
   - test 프로필에서 그 문서의 타자 중앙값은 205 ms, 넘기기는 77 ms다. 같은 크기의 평범한 문서는 6.2 ms와 1.1 ms다. 늘어난 몫은 그 줄을 배치하고 그리는 일이다.
   - 넘기기 중에는 위젯이 그 줄의 배치를 지켜 다시 쓰는데도 프레임마다 77 ms가 든다. 이 비용이 그리기에서 오는지 배치를 다시 쓰는 일에서 오는지는 나누어 재지 않았다.
   - 줄 길이의 한도를 정하려면 길이를 몇 단계로 바꾼 측정이 더 필요할 수 있다. 그 측정은 이 꾸러미의 범위 밖이다.
3. `hbs_workspace.md` 222행과 273행의 `fixtures::doc_at_limit()` 문장을 "측정 예가 같은 크기의 문서를 예 안에서 만든다"로 고칠지 정해 달라. 예는 fixture 경로를 부를 수 없다.
4. 이 예의 시험은 gate에서 약 80초 걸린다. 줄여야 하면 시험만 표본 수를 줄이는 길이 있다. 그 경우 시험이 보는 출력이 `main`의 출력과 달라진다.

