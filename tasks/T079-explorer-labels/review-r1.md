# T079 r1 리뷰
- task: T079-explorer-labels | round: 1 | reviewed_commit: 037962eb757d974be33ea59e93c83f3e70301b86
- main_at_review: 345ddc57fa5d7f275b2e201ed8ab56f03943745c | merge_tree: 5edf2ba6b83377b67ee097cb7e634e1c0b7ca8ec
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-3. 리뷰 깊이: 가벼운(지시서). 시험 병합, gate, diff 읽기, 고친 결함(T065 F3)에 변이 하나를 했다. 매니저의 요청(시험 병합 main 345ddc5)으로 시작했다. 판정을 보내기 전 main은 리뷰 때와 같다.

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 여유 commit 11.2 GiB. 다른 cargo 없음 |
| 1~2 | main = `345ddc5…`. detached |
| 3 | `git merge --no-ff --no-edit 037962e…` 충돌 없음. 브랜치 `task/T079-explorer-labels`가 이 커밋을 가리키고, 지시서의 기준 93c8341을 조상으로 둔다 |
| 4 | merge_tree `5edf2ba6b83377b67ee097cb7e634e1c0b7ca8ec` |
| 5 | main의 gate 사본(T080 뒤라 cargo `-j 2`)을 `-ChangeBase 345ddc5…`로 돌렸다. PASS. PowerShell 도구에서 직접 돌렸다. `env.ps1` 출력에 `cpus=14,15`. `test result: ok` 124번, `FAILED` 0번이다. 탐색 시험 22개(T065의 20개 + 2개) |
| 6 | `git diff 345ddc5...037962e`를 읽었다. 바뀐 파일은 `crates/hbs_view_explorer/README.md`, `src/navigation.rs`, `src/tests.rs` 셋뿐이다. 수정 가능 경로 안이고 매니페스트·lock 변경이 없다 |
| 7 | 변이 하나(아래) |

이 회차의 파일 IO 코드 변경은 없다. 그래서 백업 권한 맥락의 재실행은 하지 않았다.

### 구현을 읽기 전에 정한 기대값(지시서와 T065 리뷰 F3에서)

| 입력 | 기대 | 근거 |
|---|---|---|
| TC 칸에 ` 1`(앞 공백)로 조회 | 요청 줄 `TC  1 · Sequence 1 · 명령 없음`(값의 공백 그대로, 따옴표 없음). 사유는 실제 컬럼 이름과 한국어 사유 `TC#: 둘레 공백` | 지시서 목표, T065 결정 6 |
| 값에 `"`, `'`, `\` | 그대로 보인다. escape(`\"`, `\\`)가 없다 | 지시서 목표 |
| 값에 LF, CR, 탭, 다른 제어 문자 | 화면이 깨지지 않는 꼴. 값은 고쳐 쓰거나 지우지 않는다. 표시 방법은 개발자가 정한다 | 지시서 "그 밖의 제약" |

구현과 시험의 기대 글자를 손으로 다시 셌다.
- `TC  01"\  · Sequence +2'\ · Command  한글"'\명령 `: 값 ` 01"\ ` 앞뒤의 공백과 구분자 ` · `의 공백이 겹쳐 두 칸이 된다. 맞다.
- `1\n2\r\n3\r4`는 `1〈줄바꿈 LF〉2〈캐리지 리턴 CR〉〈줄바꿈 LF〉3〈캐리지 리턴 CR〉4`가 된다. CRLF가 두 표식으로 나뉜다. 맞다.
- NUL, ESC, DEL, NEL(U+0085)은 `char::is_control`에 든다. 그래서 `〈제어 문자 U+XXXX〉`가 된다. U+2028과 U+2029는 그 함수에 들지 않아 따로 다룬다. 맞다.

### 읽은 것

- `navigation.rs`의 `problem()`은 `Column::name()`(CSV 머리의 이름 `TC#` 등)과 기존 한국어 사유 표를 쓴다.
- 요청 줄의 TC, Sequence, Command와 미확정 행의 원문 발췌는 `single_line()`을 거친다. 이 함수는 표시용 글자만 만든다. 조회에 보낸 값(`navigation.reference`)과 문서 원문은 바뀌지 않고, 시험이 둘 다 단정한다.
- 발췌의 120자 한도는 표식을 만들기 전의 원문 글자에 적용된다.
- `hbs_view_explorer/src`의 시험 밖에 `{:?}`와 `Debug` 서식이 더는 없다(grep).

### 변이 (review-3에서 적용하고 `cargo test --locked -j 2 -p hbs_view_explorer --lib`를 돌린 뒤 되돌렸다)

| # | 변이 | 결과 |
|---|---|---|
| V1 | `problem()`을 고치기 전의 Debug 꼴(`{:?}`로 컬럼)로 되돌림 | 잡힘: `navigation_shows_all_outcomes_and_requires_an_explicit_ambiguous_choice`(`Tc: 둘레 공백`과 `TC#: 둘레 공백`의 차이), `navigation_incomplete_labels_keep_original_quotes_and_visible_controls` |

요청 줄 쪽은 개발자가 `navigation.rs` 전체를 되돌려 세 시험이 실패함을 보였다(보고서). 이 리뷰에서는 요청 줄의 세 곳을 손으로 쓴 전체 문자열로 단정하는 것을 읽어 확인했다. 실패한 변이 시험이 `target\` 아래 남긴 폴더 둘은 지웠다. 소스를 되돌렸고 `git status --porcelain`이 비었다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | 손으로 쓴 기대 글자로 단정한다(위 시험 셋). V1에서 실패한다 |
| 2 | 확인됨 | `navigation_request_preserves_literals_and_marks_line_breaks_and_controls`(따옴표, 역슬래시, 공백, 한글, LF·CRLF·CR·탭·NUL·ESC·DEL·NEL·U+2028·U+2029, 빈 값, 명령 없음), `navigation_incomplete_labels_keep_original_quotes_and_visible_controls`(CSV 겹따옴표, 역슬래시, 탭, NUL이 든 실제 조회) |
| 3 | 확인됨 | gate PASS. 바뀐 경로 셋이 허용됨 |

## 결함

없음.

## 이전 결함의 상태

| 결함 | 상태 | 근거 |
|---|---|---|
| T065 F3 [경미] 위치 조회 문구의 Debug 꼴 | 해결 | 위 대조와 V1 |

## 지시서의 문제

없음.

관찰(결함 아님)
1. 원문에 표식 글자 자체(예: `〈탭〉`)가 들어 있으면 실제 탭과 화면에서 구분되지 않는다. 지시서가 방법을 개발자에게 맡겼고, 조회 값과 원문은 바뀌지 않는다. 그래서 결함으로 세지 않았다.
2. 표식은 원문 발췌에도 쓰인다. F3의 범위(사유와 요청 줄)보다 조금 넓다. 지시서의 "줄바꿈이나 제어 문자가 있을 때 화면이 깨지지 않게"에 든다고 보았다.
3. 보고서는 기준을 93c8341로 적었다. 이 리뷰의 시험 병합은 매니저가 정한 345ddc5 위다. 그사이 main의 변경(T076·T078·T080·문서)은 이 세 파일과 겹치지 않는다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 표식(〈 〉, 한글)의 실제 글리프, 높은 DPI, 좁은 창에서의 잘림 | 창 없는 시험으로만 봤다. 사용자 확인 필요 |
| 원문 발췌에서 표식 때문에 길어진 줄의 화면 모양 | 같은 이유 |
| 실제 hilbench | 이 작업은 hilbench와 무관하다 |

## gate 출력

시험 병합 트리(main 345ddc5 위)에서 main의 gate 사본을 돌렸다. 로그는 review worktree의 `target\t079-r1-gate.log`다. 머리, 이 패키지의 시험, 끝부분이다.

```text
[gate] START inputs
> git merge-base --is-ancestor 93c83413f65ad598046ba4ca2642bcd0c77fd823 HEAD
> git merge-base --is-ancestor 345ddc57fa5d7f275b2e201ed8ab56f03943745c HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T079-explorer-labels\brief.md; change-base=345ddc57fa5d7f275b2e201ed8ab56f03943745c
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-3
[gate] START format
...
     Running unittests src\lib.rs (target\debug\deps\hbs_view_explorer-301ed3d623c95b0c.exe)
running 22 tests
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.41s
...
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-3\Cargo.toml --metadata-path D:\hbstudio-wt\review-3\target\gate-dependencies-467b2a947b11461999c34ecb2e709a4b.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 3 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cpus=14,15`, `gate exit=0`. 이번 실행에서 `hbs_agent`의 `permissions_suspend_then_decide_or_cancel_and_dropped_turn_resumes`는 통과했다(T095 대상인 확률적 실패).
