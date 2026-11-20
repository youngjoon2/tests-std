# S1-G5 보고
- rev: 14 | package: S1-G5 | status: done
- branch: pkg/S1-G5 | commit: c09c6ddd186c191d9d3d2586917cb568244f9554 | gate: PASS

## 변경 요약

- **tests-1.** `crates/hbs_workspace/tests/documents/save.rs`에 시험 `a_file_appended_to_changed_in_place_or_cut_short_is_not_overwritten`을 더했다.
  - 시험의 흐름: `DOC_LF`를 열고 고친 뒤, 다른 프로그램이 쓴 것처럼 디스크의 파일을 바꾸고 저장한다.
  - 디스크 파일의 세 경우:
    - 아는 바이트 뒤에 `  main.off\n`을 덧붙인 것
    - 길이는 같고 마지막 바이트만 LF에서 CR로 바꾼 것
    - 마지막 줄을 뺀 것(아는 바이트의 앞부분)
  - 경우마다 다음을 확인한다. 실패 글에는 경우 이름이 들어간다.
    - 끝 사건이 `SaveFailed`이고 오류가 `ChangedOnDisk`다.
    - 파일 바이트는 다른 프로그램이 쓴 그대로다.
    - 폴더에는 대상 파일 하나만 있다(임시 파일 없음).
    - 문서는 저장 안 됨이고, `saving`은 비었고, `save_error`는 `ChangedOnDisk`이고, 판은 고친 판 그대로다.
  - 기존 시험 `a_file_changed_on_disk_is_not_overwritten_and_a_missing_one_is_written`은 그대로 두었다. 제품 코드(`disk.rs`)는 고치지 않았다.
- **arch-2.** `crates/hbs_ui/src/editor/element.rs`의 `EditorElement::prepaint`에서, 보기 영역이 0일 때 부르던 `editor.redraw_later(cx)`를 지우고 주석을 고쳤다. 이제 이 경우에는 아무것도 그리지 않고 `None`을 돌려준다.
  - 시험: `crates/hbs_ui/tests/editor/frame.rs`의 `a_viewport_of_zero_height_asks_for_no_frame_until_something_changes`.
  - 만드는 상태: 바꾸기 줄까지 연 찾기 막대가 창 높이를 다 차지하도록 창을 줄인다. 그러면 글 영역(`flex_1`, `min_h_0`)의 높이가 0이 된다.
  - 확인하는 것:
    1. 막대의 경계가 그대로이고 글이 그려지지 않는다(지금 줄 바탕 사각형이 없다).
    2. 바뀐 것이 없는 프레임 둘은 편집기 notify도 다음 프레임 callback도 남기지 않는다.
    3. 새 글(`set_source` `Reset`)은 알려지고, 그 뒤의 프레임 둘도 아무것도 청하지 않는다.
    4. 창을 다시 키우면 새 글의 줄 0과 1이 그려진다.
- **private-1.** 아래 파일들의 머리(`//!` 문서 뒤)에 출처 줄을 더했다. `NOTICE.md`에는 이미 해당 행(81, 86행)이 있어 고치지 않았다.
  - `examples/gallery/editor.rs`: `gallery/picker.rs` 등 다른 견본 쪽과 같은 글이다.
  - `tests/editor/{mod,cases,find,frame,ime,keys}.rs`: 같은 꼴이다. 가리키는 곳은 `crates/gpui/src/{app/test_context.rs,window.rs}`와 `../support/mod.rs`이고, `NOTICE.md` 86행의 `tests/editor/*.rs` 행과 같은 경로다.
- **arch-4.** `hbs_ui`에서 이유가 없던 `allow` 일곱 곳에 `reason =`을 더했다. 끄는 lint는 그대로다.
  - 검토가 든 여섯 곳: `src/input_buffer.rs`, `src/text_area_layout.rs`, `src/scrollbar_tests.rs`, `src/text_area_tests.rs`, `src/text_input_tests.rs`, `src/combobox_tests.rs`.
  - 일곱째: 범위 안의 `examples/gallery/editor.rs`. 그 위의 주석은 범위("no native window")를 말할 뿐 lint를 끄는 이유가 아니다.

## 수용 기준별 근거

1. 목표마다 시험이 있다. 시험이 잡는 변이를 실제로 넣고 돌려 확인했다. 변이는 시험을 도는 동안만 파일에 두었고 커밋에 없다.
   - **저장의 "디스크에서 바뀜".** `disk.rs`의 `compare`에 변이 다섯을 하나씩 넣고 `-- documents::save::a_file`을 돌렸다. 다섯 모두에서 새 시험이 실패했다. 기존 `ChangedOnDisk` 시험은 다섯 모두에서 통과했다. 검토가 말한 빈틈이 이것이다.

     | 변이 | 실패한 경우(실패 글) |
     |---|---|
     | `take(known.len() + 1)`에서 `+ 1`을 뺌(검토의 변이) | `ws-appended: the save did not fail: Saved {..}` |
     | 앞 `known.len()` 바이트만 견줌: `bytes.get(..known.len()) == Some(known)`(검토의 변이) | `ws-appended` |
     | 길이만 견줌 | `ws-replaced` |
     | 길이가 같으면 마지막 바이트 앞까지만 견줌 | `ws-replaced` |
     | 디스크가 아는 바이트의 앞부분이면 받아들임: `known.starts_with(&bytes)` | `ws-shortened` |

   - **보기 영역이 0인 편집기.** prepaint의 0 갈래에 `editor.redraw_later(cx);`를 되살리면 새 시험이 `the editor asked for frame after frame`로 실패한다(0.07 s).
     - 이유: 시험 플랫폼은 효과가 다 돌면 더러운 창을 곧바로 그린다(gpui `App::flush_effects`). 그래서 프레임마다 다음 프레임을 청하는 편집기는 한 update 안에서 끝없이 그린다. arch-2가 말한 "계속 다시 그림"이 이것이다.
     - 처음 판의 시험은 이 변이에서 끝나지 않고 돌았다. 그래서 편집기 notify 수에 상한 `NOTIFICATIONS_MAX = 64`를 두고, 넘으면 관찰자 안에서 실패하게 했다.
     - 고친 코드에서는 바뀐 것 없는 프레임의 (notify, 다음 프레임 callback) 수가 (0, 0)이다.
     - `on_next_frame`으로 청하는 변이는 `simulate_next_frame`의 수가 잡는다.
   - **출처 줄.** grep `zed-industries` 결과:
     - `examples/gallery/editor.rs:14`
     - `tests/editor/cases.rs:4`
     - `tests/editor/find.rs:5`
     - `tests/editor/frame.rs:10`
     - `tests/editor/ime.rs:6`
     - `tests/editor/keys.rs:7`
     - `tests/editor/mod.rs:12`

     모두 `// The windowless test pattern follows https://github.com/zed-industries/zed,`로 시작한다. 다음 두 줄에 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`, 경로, `(Apache-2.0)`, `See ../../NOTICE.md.`가 있다.
   - **`reason =`.** grep 결과는 아래와 같다.
     - `gallery/editor.rs:452`: "test setup and assertions unwrap on purpose: a value that is not there fails the test"
     - `combobox_tests.rs:8`, `text_area_tests.rs:9`, `text_input_tests.rs:8`: "test setup and assertions fail loudly on purpose, also in helpers outside #[test] functions"
     - `input_buffer.rs:354`, `text_area_layout.rs:156`: "test assertions unwrap on purpose: a value that is not there fails the test"
     - `scrollbar_tests.rs:8`: "test setup and assertions fail loudly on purpose, with the expectation as the message"
2. 기존 시험이 모두 통과한다.
   - `hbs_workspace`: 52 + 4 + doc 2
   - `hbs_ui --all-features`: 116 + 167 + 견본 18
   - 커밋 위에서 다시 돌린 핵심 gate가 PASS다.

## 설계 결정과 이유

1. **0 영역에서 다시 그림을 청하지 않아도 되는 이유.**
   - 보기 영역은 `editor-scroll` div의 `ScrollHandle` 경계다. gpui `Interactivity::prepaint`는 자식을 prepaint하기 전에 `clamp_scroll_position`에서 이 경계를 쓴다(div.rs, e8bc16a). 그래서 `EditorElement::prepaint`가 보는 0은 이 프레임 배치의 값이고, 다음 프레임도 배치, 글, 상태가 바뀌기 전에는 같은 0이다.
   - 무엇이 바뀌든 그 원인이 프레임을 가져온다. 창 크기는 플랫폼의 다시 그리기가, 글과 상태는 notify가 가져온다. 이 저장소에는 `.cached()` 뷰가 없어서 창 전체가 다시 그려진다.
   - 지운 주석이 가정한 "아직 경계가 없는 첫 프레임"은 이 순서에서는 생기지 않는다. 첫 프레임을 그리는 `Harness::new`를 포함해 기존 시험 전부가 고친 뒤에도 통과한다.
2. **"프레임을 청함"을 세는 방법.** gpui는 창이 더러운지를 공개하지 않는다(`invalidator`는 `pub(crate)`). 그래서 공개 API로 보이는 두 길을 센다.
   - 엔티티 notify: `cx.observe`로 센다. `redraw_later`가 하는 일이다.
   - 다음 프레임 callback: `simulate_next_frame`의 수로 센다.
   - 세기 전에 `Editor::settle`로 앞 프레임이 남긴 callback을 먼저 돌린다. 막대를 열 때 찾기 칸의 포커스 넘김 등으로 둘이 남는데, 첫 판은 이것을 0 영역 탓으로 셌다.
3. **0 영역을 만드는 방법.** 검토가 든 장면을 그대로 만들었다.
   - 영역이 정말 0인지: 막대의 debug 경계(`editor-find-bar`)가 줄이기 전과 같고 창을 다 차지하는지로 확인한다.
   - 그려지지 않았는지: 지금 줄 바탕 색의 사각형이 없는지로 확인한다.
   - 제품에는 debug selector를 더하지 않았다.
4. **저장 시험의 값.**
   - 세 디스크 바이트는 fixture `DOC_LF`에서 시험이 손으로 만든다. 뺀 마지막 줄은 글자로 적고 `strip_suffix`로 확인한다.
   - 같은 길이 경우에서 마지막 바이트를 바꾼 이유: 앞부분만 견주는 비교를 모두 잡기 위해서다.
   - 짧은 경우를 아는 바이트의 앞부분으로 한 이유: "디스크가 아는 것의 앞부분"을 받아들이는 비교를 잡기 위해서다. 기존 시험의 짧은 파일은 0 바이트부터 달라서 이 비교를 잡지 못한다.
5. **`reason`의 꼴.** `expect`로 바꾸지 않고 `allow`에 `reason =`만 더했다. 글은 `hbs_cli/tests/hbs_cli.rs`와 `hbs_simhost`의 꼴을 따랐다. 이유를 주석으로 이미 적은 `allow`는 고치지 않았다: `list.rs`, `menu.rs`, `metrics.rs`, `split.rs`, `tabs.rs` 두 곳, `tests.rs`, `theme.rs`.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S1-G5\scope.txt base=d65d898dfd33444319f4c65540d8f541808128f4; 15 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 15 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 195 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 147 include_str!/include_bytes! call(s) in 9 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 690 files outside legacy/ (690 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_ui, hbs_workspace]; crate entries [hbs_shell]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 266 file(s) from 13 dep-info file(s); none under legacy/, every .rs file scanned; 4 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 계약, 공개 표면, fixture, 의존성은 바꾸지 않았다.
- 범위 밖이라 고치지 않은 것:
  1. `examples/gallery/{main,modal,picker,table,tabs,tree}.rs`의 시험 모듈에 있는 `#[allow(clippy::unwrap_used)]` 일곱 곳(`main.rs`에 둘). 위의 주석이 범위("In-memory events and frames only; no native window is opened.")만 말한다. `gallery/editor.rs`와 같은 이유로 LN-4의 이유가 없다고 읽을 수 있다. 검토의 arch-4 목록에는 없다.
  2. private-1이 함께 지적한 불일치. `tests/{picker,table,tree,modal,tabs,surface}`는 같은 창 없는 시험 꼴을 쓰는데, 머리 출처 줄도 `NOTICE.md` 행도 없다.
- 0 보기 영역의 그리기 기록: prepare를 건너뛰므로 `EditorFrame`이 마지막으로 그린 프레임의 줄과 경계를 그대로 가진다. 고치기 전과 같은 동작이다. 46.12의 "그 프레임에 그린 줄"을 엄밀히 읽으면 맞지 않는다.
- 새 편집기 시험이 잡지 못하는 변이 하나: prepaint가 `window.refresh()`로 다시 그림을 청하는 경우. 엔티티 notify가 없어 상한에 걸리지 않고, 시험 플랫폼의 그리기 고리 안에서 끝나지 않는다. 공개 API로는 창의 더러움을 셀 수 없다. 지운 코드의 모양(notify)과 `on_next_frame` 모양은 잡는다.

## 의존성과 lock 변경

없음

## 리드에게 요청

- "범위 밖이라 고치지 않은 것" 1과 2(`hbs_ui`의 `examples/gallery/*.rs`, `tests/*/mod.rs`)를 어느 꾸러미가 맡을지 정해 주기 바란다.
- 0 보기 영역에서 `EditorFrame` 기록을 비울지 정해 주기 바란다.
