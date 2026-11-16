# T004 r1 리뷰
- task: T004-ime-input | round: 1 | reviewed_commit: 5d85ebdc34e96c3ba1a4f7ff3498f3ae5f1deb76
- main_at_review: 23302237b7889a0b2963411ed811271a86186897(참고. 병합하지 않음) | merge_tree: 해당 없음: 병합하지 않는 스파이크
- gate_on_merge: 해당 없음(병합하지 않는 스파이크. 지시서 "보고" 절의 검증 명령은 PASS) | verdict: 판단 불가

판정을 "판단 불가"로 둔 이유: 기술 검증 대상은 모두 확인됐고 남은 결함은 경미 1건이다. 그러나 F1이 "private 데이터 노출"(차단)에 해당하는지를 저장소만으로 가릴 수 없다. 그 판단과 면제는 사용자만 할 수 있다(`reviewer.md` 6절).

## 수행한 검증

매니저 요청과 지시서("이 작업도 main에 병합하지 않는 스파이크")에 따라 시험 병합과 gate는 하지 않았다. 검증은 지시서 "보고" 절의 명령과 수용 기준 1~8이다. 실행 파일은 띄우지 않았다.

### 커밋과 변경 범위

- review worktree가 깨끗한 것을 확인한 뒤 `git switch --detach 5d85ebd`.
- 커밋 둘: c12ea96(부모는 지시서 base 37f71b7)과 5d85ebd. `task/T004-ime-input` = 5d85ebd.
- `git diff --stat 37f71b7 5d85ebd`: 11개 파일, 모두 `spikes/ime/` 아래다(밖의 경로 0). 보호 경로 변경은 `spikes/ime/Cargo.toml`, `Cargo.lock`, `.cargo/config.toml`(`target-dir = "../../target"`)이고 모두 허용 범위다. `spikes\gpui`는 바뀌지 않았다.
- 커밋된 11개 파일에 CR 바이트 0, 이미지·실행 파일·로그 0, 사용자 이름·사용자 경로 문자열 0.

### 지시서의 검증 명령 (review worktree, `spikes\ime`, `D:\hbstudio\ops\env.ps1` 확인 뒤)

```text
> cargo build --locked
   Compiling hbstudio-ime-spike v0.1.0 (D:\hbstudio-wt\review\spikes\ime)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.42s          (exit 0)
> cargo build --locked --release
   Compiling hbstudio-ime-spike v0.1.0 (D:\hbstudio-wt\review\spikes\ime)
    Finished `release` profile [optimized] target(s) in 10.54s                    (exit 0)
> cargo test --locked
running 23 tests
… (23개 모두 ok. 이름은 보고서와 같다)
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out     (exit 0)
```

release exe의 PE OptionalHeader Subsystem = 2(Windows GUI)다(`src/main.rs:5`의 `windows_subsystem = "windows"`). 탐색기 실행 때 콘솔 창이 함께 뜨지 않는 조건이다. 탐색기로 직접 실행해 보지는 않았다.

### 소스 읽기와 제약 검사

- 의존: 직접 의존은 gpui·gpui_platform(T002와 같은 rev) 둘이다. dev 의존에서 gpui `test-support`를 켰다. `[patch]`와 rustflags는 없다. cargo 공용 체크아웃의 gpui 소스는 T002 리뷰 때 깨끗했고, 이 스파이크도 경로 의존이나 patch로 gpui를 바꾸지 않는다.
- 입력 합성·다른 앱·활성화(소스 검색):
  - `SendInput`, `keybd_event`, `mouse_event`, `PostMessage`, `SendMessage`, `SetForegroundWindow`, `SetActiveWindow`가 0건이다.
  - `activate(`, `Command::new`, `ShellExecute`도 0건이다.
  - `unsafe`/FFI, 환경 변수 읽기도 0건이다.
  - 초기 포커스는 자기 창 안의 `window.focus`뿐이다(`src/main.rs`, 주석 "Do not activate or synthesize input").
- worktree 밖 쓰기: 사건 기록은 `env!("CARGO_MANIFEST_DIR")`의 두 단계 위(빌드한 worktree 루트)의 `target/t004-ime-events/`에만 쓴다(`src/trace.rs:167-199`). 기록 내용은 순서 번호, 입력창 이름, 사건, 키 이름, 표시·확정 값과 UTF-16 범위뿐이다. 시험이 남긴 기록에서 이를 확인했고 경로나 사용자 정보는 없었다.
- LC-3: 고쳐 쓴 세 파일에 출처가 있다.
  - 머리 주석: `src/input.rs`(gpui `examples/input.rs`), `src/main.rs`(`hello_world.rs`, `on_window_close_quit.rs`), `src/input_tests.rs`(`crates/gpui/src/window.rs` 시험 패턴). 저장소, 커밋, 파일, Apache-2.0이 적혀 있다.
  - `NOTICE`와 `LICENSE-GPUI-APACHE`에도 같은 내용이 있다. T002에서 지적한 점이 고쳐졌다.
  - `buffer.rs`와 `trace.rs`는 자체 작성으로 적혀 있다.
- 남은 프로세스: 리뷰 시점에 `hbstudio-ime-spike` 프로세스 0개.

### gpui 소스 근거 대조 (cargo 공용 체크아웃 e8bc16a, 읽기만)

| 보고서 | 확인 |
|---|---|
| G1 `gpui_windows/src/events.rs:729–773` | RESULTSTR를 `replace_text_in_range`로 먼저, COMPSTR를 `replace_and_mark_text_in_range`로 보낸다. 맞음 |
| G2 Windows 백엔드가 unmark를 부르지 않음 | `events.rs`에 `unmark_text` 호출이 없다. 맞음 |
| G4 `events.rs:694–721, 1392–1400` | `update_ime_enabled`는 `request_frame` 뒤에 불린다. 입력 받음이 true→false로 바뀌고 `GetFocus() == handle`일 때만 `ImmNotifyIME(NI_COMPOSITIONSTR, CPS_COMPLETE)`를 부른다. 맞음 |
| G5 `gpui/src/window.rs:2008–2042` | 다음 프레임 callback이 draw 전에 실행된다. 맞음 |
| G9 `events.rs:798–844` | 창 활성 상태 callback은 `executor.spawn`으로 비동기 실행되고, 이 경로에 조합 완료 요청이 없다. 맞음 |
| G10 `gpui/src/elements/div.rs:2824–2840` | `track_focus`의 mousedown 기본 동작이 즉시 포커스를 옮기고 `prevent_default`로 막을 수 있다. 맞음 |

창 비활성 뒤 중복 반례의 근거는 G9다. 비활성 알림이 비동기로 오고 그 경로에 조합 완료 요청이 없다. 그래서 위젯이 먼저 로컬로 확정한 뒤 RESULTSTR가 오면 같은 음절이 한 번 더 들어간다. 이 순서를 Windows가 실제로 만드는지는 이 근거로 정해지지 않는다. 보고서도 사용자 확인 항목으로 두었다.

### TS-1: 구현을 틀리게 바꿨을 때 시험이 실패하는가

`spikes/ime/src`를 하나씩 바꾸고 `cargo test --locked --no-fail-fast`를 돌린 뒤 매번 되돌렸다. 13개 가운데 11개가 시험에 걸렸다.

| 변이 | 결과 |
|---|---|
| 포커스 이동 중에도 이전 handler가 입력을 받음 | 걸림(tab_…, mouse_…) |
| 조합 중에도 포커스를 즉시 옮김 | 걸림(tab_…, mouse_…) |
| 마우스 기본 포커스 이동을 막지 않음 | 걸림(mouse_…) |
| 조합 중 편집 키를 위젯이 처리 | 걸림(marked_editing_keys_…) |
| 빈 COMPSTR 뒤 조합 표시를 남김 | 걸림(empty_compstr_…) |
| 확정 값에 조합 중 문자열이 들어감 | 걸림(모델 시험 4개) |
| 같은 문자열을 중복으로 보고 버림 | 걸림(repeated_equal_…, 반례 시험 2개) |
| paint가 포커스 이동을 예약하지 않음 | 걸림(tab_…, mouse_…) |
| 조합 갱신 때 원래 값을 잃음 | 걸림(모델 시험 3개, mouse_…) |
| UTF-16 오프셋을 UTF-8로 셈 | 걸림(모델 시험 4개) |
| 취소가 원래 값을 되돌리지 않음 | 걸림(cancel_restores_…) |
| **포커스 이동 마무리에서 로컬 확정을 뺌(결과가 오지 않는 경우)** | **살아남음(F2)** |
| 창 비활성 때의 로컬 확정을 뺌 | 살아남음. 보고서가 미해결로 둔 경로이고, 반례 시험은 `commit_local`을 직접 부른다(결함으로 세지 않음) |

### 보고서의 "자동 시험 / 사용자 확인 필요" 구분

수용 기준 2의 표를 소스·시험과 대조했다.

- "자동 통과"라고 적은 것은 해당 시험이 실제로 단정한다.
  - "한글" 조합의 callback 순서, Tab·마우스의 비활성 프레임을 거치는 이동 순서, 조합 중 편집 키 위임, 빈 COMPSTR 뒤 Backspace가 그렇다.
  - 위 변이로 확인했다.
- 실제 IME 결과, 메모장과의 동등성, 한/영, 한자 키와 후보 창 위치, 정상 종료는 모두 "사용자 확인 필요"로 남아 있다. 시험이 이것을 대신한다고 쓰지 않았다.
- Tab·마우스 시험은 RESULTSTR를 시험이 손으로 넣는다(`src/input_tests.rs:66-68`). 보고서가 "모형으로 전달한 RESULTSTR 순서에 대한 성공"이라고 밝혀 적었다. 과장은 없다.
- 반례 시험 2개(`local_unmark_alone_is_not_a_native_completion_barrier`, `unresolved_deactivate_then_late_result_duplicates`)는 결함이 **있음**을 단정한다. "23 passed"가 정상 동작 23개를 뜻하지 않는다는 점을 보고서·README·시험 주석이 모두 적었다.

## 수용 기준 대조

1. 부분 확인.
   - 확인한 것: 두 입력창과 확정 값·조합 표시가 소스에 있다(`src/input.rs` `render`의 `value_label`·`marked_label`, 조합 구간 밑줄). release exe가 GUI 서브시스템이다.
   - 확인하지 못한 것: 화면에 실제로 그렇게 보이는지는 개발자도 리뷰어도 보지 못했다. 사용자 점검표 1번과 준비 단계에 들어 있다.
2. 확인됨. 10개 조작 모두 의도, 근거(G 위치·시험 이름), 확인 방법이 있다. 위 대조와 같다.
3. 확인됨.
   - 창 없는 시험이 조합 시작·갱신·확정과 Tab·마우스 포커스 이동을 재현한다.
   - RESULTSTR가 오는 순서에서 중복·누락이 없음을 단정한다.
   - 결과가 오지 않는 순서는 고정되어 있지 않다(F2, 경미).
4. 확인됨. `ime-checklist.md`가 다음을 갖췄다.
   - exe 경로
   - 12개 항목(10개 조작, 글꼴, 정상 닫기와 프로세스)
   - 결과 칸
   - 기록 전달 방법

   분량은 표에 적힌 시간 합계로 항목 13분에 준비 1분, 약 14분이다.
5. 확인됨. 사건 순서 기록과 전달 방법이 있고 기록에 사용자 정보가 없다.
6. 확인됨. gpui를 고치지 않고 안 되는 항목(창 비활성 뒤 늦은 결과, 완료 요청의 성공 여부를 위젯이 알 수 없음)과 근거(G4, G9)가 있다. 고치는 방안은 제안으로만 적었다.
7. 부분 확인.
   - 확인한 것: 글꼴 비교 다섯 줄과 지정한 글꼴 이름이 실행 파일에 있다(`src/main.rs`).
   - 확인하지 못한 것: 캡처는 없고, 이유가 적혀 있다(지시서가 허용한 처리). 기준선·줄 높이·폭의 관찰은 하지 못했다. 사용자 점검표 11번에 들어 있다. 캡처를 시도한 방식은 F1에서 다룬다.
8. 확인됨. 보고서와 README에 다시 빌드·시험·실행하는 명령이 있다.

## 결함

F1 [차단 여부는 사용자 판단 필요] 보고서 "글꼴 재료와 확인 한계" 절(보고서 134~136행)과 요약 13~15행. 어긴 요구: 지시서 "그 밖의 제약" — "띄우는 것은 이 스파이크의 실행 파일뿐이고 캡처 대상도 그 창뿐이다", "보고서와 커밋하는 파일에 사용자 환경 정보 … 를 넣지 않는다"의 취지. 계획의 심각도 정의로는 결과에 따라 "private 데이터 노출"(차단)이다.
   관찰(보고서의 서술, 저장소로는 다시 확인할 수 없음):
   - 개발자가 글꼴 캡처를 위해 computer-use의 `sky.list_windows`로 창 목록을 받고 `get_window_state`를 호출했다.
   - 보고서는 반환 이미지가 "대상 창만의 픽셀을 보장하지 못해"(요약: "대상 창의 픽셀을 분리하지 못했다") 저장하지 않았다고 적었다.
   - 즉 이 스파이크의 창이 아닌 화면 내용(사용자의 다른 창)이 담겼을 수 있는 이미지와, 데스크톱의 창 목록이 개발자 세션에 읽혔다.
   - 키·마우스·활성화 입력은 보내지 않았다고 적혀 있다. dev-b worktree에 이미지 파일은 없다(리뷰 때 확인, 0개). 커밋과 조율 폴더에도 없다.

   기대: 캡처는 이 스파이크의 창만 대상으로 한다. 그럴 수 없으면 캡처하지 않고 이유를 적는다(지시서 수용 기준 7이 허용한 처리).

   판단할 수 없는 것: 그 이미지와 창 목록에 무엇이 담겼는지, 개발자 세션 밖(모델 제공자)으로 나갔는지. 사용자 정보가 담겼다면 차단이고, 면제는 사용자만 한다.

   참고: T002에서도 같은 도구가 쓰였다(T002 보고서. 그때는 창 활성화와 닫기 입력 시도까지 있었다). "지시서의 문제"에 이 지시서 쪽의 원인을 적었다.

F2 [경미] spikes/ime/src/input.rs:229-247(`finish_focus`의 `self.buffer.unmark()`와 주석 "unmark also handles no-result"), src/input_tests.rs:69-127(`finish_handoff_with_native_result`). 어긴 요구: quality-rules.md TS-1, 수용 기준 3("확정된 값에 조합 중 문자열이 … 빠지지 않음").
   실패 방식: 포커스 이동 마무리의 로컬 확정(`self.buffer.unmark()`)을 지워도 23개 시험이 모두 통과한다. GPUI 시험이 비활성 프레임과 다음 프레임 사이에 RESULTSTR를 늘 손으로 넣기 때문이다.

   보고서는 완료 요청의 결과가 위젯에 돌아오지 않는다고 했다(G4). 그러니 결과가 오지 않거나 늦게 오는 순서는 실제로 생길 수 있다. 그 순서에서 로컬 확정이 빠지면 다음 일이 생긴다.
   - 이전 입력창에 조합 표시가 남는다.
   - 확정 값에서 그 음절이 빠진다.

   지금 코드는 확정하지만, 그것을 고정한 시험이 UI 경로에 없다. 모델 시험 `focus_transfer_commits_old_field_exactly_once_and_isolates_new_field`는 `unmark`를 직접 부르므로 이 경로를 대신하지 않는다.

## 이전 결함의 상태

없음(1회차).

## 지시서의 문제

- 수용 기준 7은 글꼴 화면의 캡처를 요구하면서 캡처 방법을 정하지 않았다. 그 사이 BOARD의 열린 결정("화면 캡처 자동화를 돌려도 되는 시점과 범위", 사용자)은 아직 남아 있다. 지시서는 입력 합성 금지를 computer-use까지 넓혀 적었지만, 데스크톱 관찰 도구(창 목록, 화면 상태 읽기)의 사용은 명시적으로 막지 않았다. 개발자가 데스크톱 자동화 도구로 캡처를 시도한 데는 이 공백도 원인으로 보인다(F1).
- 수용 기준 1의 "화면에서 구분되어 보인다"와 7의 "눈에 띄는 점을 적는다"는 입력 합성 금지와 캡처 불가 아래에서 개발자가 확인할 방법이 없다. 사실상 사용자 점검 항목이다. 개발자 판정 gate=FAIL과 status partial은 이 구조에서 나온 것이다. 이 작업의 결함으로 세지 않았다.

## 확인하지 못한 것과 이유

- 실제 창에서의 동작 전부: 한글 IME 조합, Tab·클릭 이동의 실제 완료 결과, Enter·Esc·Backspace·방향키의 IME 처리, 한/영 유지, 한자 키와 후보 창 위치, 창 비활성 뒤 중복이 실제로 생기는지, 정상 닫기. 입력 합성 금지에 따라 사람이 확인한다(사용자 점검표).
- 화면 표시와 글꼴 비교: 실행 파일을 띄우지 않았다. 캡처도 없다.
- F1의 이미지와 창 목록에 무엇이 담겼는지: 개발자 세션의 기록 밖이다.
- 탐색기에서 실행했을 때 콘솔 창이 뜨지 않는지: PE 서브시스템으로만 확인했다.
- 시험이 실행마다 `target/t004-ime-events/`에 기록 파일을 남긴다. 리뷰 중 84개가 생겨 지웠다. `target\` 아래라 규칙 위반은 아니다.

## gate 출력

해당 없음: 병합하지 않는 스파이크(지시서 "보고" 절). 검증 명령 출력은 위 "지시서의 검증 명령"에 있다.
