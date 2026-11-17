# T073 r1 보고
- Instruction-Rev: 11
- task: T073-close-unsaved | round: 1 | status: done
- branch: task/T073-close-unsaved | commit: e478d4a5fe6fb73e5439788ca4f188b8a33699e8 | gate: PASS
- base: cd15706b1d50a79266cf9dd0a8e9e3da875e8115

## 변경 요약

창의 닫기 요청과 앱 메뉴의 종료가 같은 미저장 확인을 거친다. 현재 프로젝트의 모든 열린 문서, 저장 중인 문서, 원문 뷰의 미확정 입력과 확정 응답 대기를 포함한다. 저장·버리기·취소를 구분하고, 응답 없음은 취소다. 저장 실패와 바깥 변경은 파일·원인을 보이며 닫지 않는다. 저장 중 버리기는 기존 저장의 완료를 기다리고, 실패하면 결과를 확인한 다음 닫는다.

바뀐 파일은 다음 다섯 개다. 매니페스트·lock·보호 경로 변경은 없다.

- `crates/hbstudio/src/main.rs`: 닫기 확인 엔터티와 원문 뷰를 조립하고 두 닫기 진입점을 연결.
- `crates/hbstudio/src/close.rs`: 확인 대화, 문서별 저장 요청·결과 구독, 완료 후 닫기 판단.
- `crates/hbstudio/src/close/tests.rs`: 창 없는 닫기 시험 14개.
- `crates/hbs_view_source/src/view.rs`: 미확정 입력을 가진 문서 조회와 확정 응답 대기 보존.
- `crates/hbs_view_source/src/tests.rs`: 위 조회의 IME·숨긴 입력·응답 대기·문서 이동 시험 2개.

## 수용 기준별 근거

아래 닫기 시험 이름은 `crates/hbstudio/src/close/tests.rs` 기준이다. 모든 창·키·포인터·대화 시험은 GPUI TestPlatform 안에서만 실행했다.

| 기준 | 근거 |
|---|---|
| 1 | 최종 gate paths: 허용된 5개 파일. `git diff --cached --check` 통과. 커밋 뒤 worktree 깨끗함. |
| 2 | `empty_and_clean_workspaces_close_without_prompt_and_quit_once`: 문서 없음/깨끗한 문서 모두 대화 없이 닫힘, 종료 요청 1회. 기존 `opens_one_named_window_and_requests_quit_after_close` 등 종료 시험 유지. |
| 3·4 | `dirty_cancel_discard_and_save_preserve_their_disk_contracts`: 파일 이름, 취소 시 dirty·바이트 유지, 버리기 시 추가 파일 없음, 저장 후 바이트·dirty·종료 횟수 확인. `closed_prompt_channel_cancels_and_actual_prompt_has_safe_button_kinds`는 실제 prompt 호출에 전달된 단추 순서와 Ok/Cancel 종류도 검사. |
| 5 | `hidden_document_is_included_and_repeated_close_has_one_prompt`: 보이지 않는 쪽만 dirty여도 그 파일이 대화에 포함됨. |
| 6 | `closed_prompt_channel_cancels_and_actual_prompt_has_safe_button_kinds`: 시험용 prompt renderer의 뷰를 해제하여 실제 GPUI 채널의 sender를 답 없이 닫음. 창·dirty·디스크 유지, 종료 요청 0회, 다시 닫기를 요청할 수 있음. |
| 7 | 위 숨김 문서 시험에서 중복 닫기 후 취소 응답 하나로 대화가 전부 없어짐. `discard_waits_for_inflight_save_and_does_not_leave_temporary_files`는 저장 대기 중 다시 닫아도 대화를 만들지 않음을 확인. |
| 8 | `menu_exit_uses_the_same_confirmation_and_last_window_quit`: 시험 플랫폼의 실제 셸 메뉴를 키로 열고 종료 항목 선택. 버리기 응답 전 종료 0회, 응답 후 1회. |
| 9·10 | `read_only_and_external_conflict_keep_window_and_original_bytes`: 시험 폴더의 읽기 전용 속성과 외부 바이트 변경을 각각 사용. 파일·ReadOnly 또는 바깥 변경 원인, dirty 유지, 원래/외부 바이트 보존. 이후 DetectChange 뒤에도 마지막 저장 실패 표시 유지. |
| 11 | `discard_waits_for_inflight_save_and_does_not_leave_temporary_files`: 실행기 작업 단위로 Saving을 게시한 뒤 응답을 처리하고, 그 시점에도 saving=true·창 열림을 단정. 완료 뒤 종료 및 임시 파일 없음. `save_all_sends_once_per_dirty_document_and_reuses_inflight_save`: 두 문서의 저장 시작 총 2회, 중복 요청 거절 없음. `discard_reports_inflight_failure_before_closing_on_acknowledgement`: 진행 중 저장 실패를 보이고 확인 전에는 닫지 않음. |
| 12 | `new_edit_during_save_keeps_the_window_and_reports_unsaved_changes`: 저장 요청을 넣은 뒤 Undo를 큐에 넣음. 성공 receipt의 source와 current가 다름을 단정하여 편집이 저장 완료보다 앞섰음을 검증. 새 미저장 안내, dirty 유지, 종료 0회. |
| 13 | `uncommitted_draft_cancel_preserves_text_and_discard_writes_nothing`, `discard_of_uncommitted_input_does_not_write_or_confirm_it`, `buttons_have_safe_defaults_and_cancel_kind`: 파일 이름·확정 전 입력 안내, 저장 단추 없음, 취소 후 입력 내용 보존, 버리기 시 문서·파일에 쓰지 않음. 원문 뷰의 `close_query_covers_draft_ime_hidden_and_pending_confirmation`은 시험 입력 handler로 한글 조합을 넣고 정확한 미확정 문서 조회·숨긴 입력·응답 대기·중복 제거를 검사. `close_query_retains_pending_confirmation_after_switching_documents`는 이동 뒤에도 원래 문서를 응답 완료까지 반환함을 검사. 실제 Windows IME와 native 대화의 결합은 아래 사용자 점검 대상. |
| 14 | 아래 10분 사용자 점검표와 release 실행 파일·가짜 CSV 준비. |
| 15 | 아래 설계와 접점 절. |
| 16 | 최종 gate PASS, 842 passed / 0 failed / 0 ignored. gate 230.48초. 새 시험 16개. 최종 두 패키지의 lib/bin 시험은 원문 뷰 19개/0.99초, hbstudio 17개/0.75초. |

## 설계 결정과 이유

`CloseGuard`는 실행 파일 안의 조립 상태다. Workspace와 SourceView를 참조하며 Project의 문서 목록 변경과 각 문서의 `DocumentEvent`를 구독한다. 뷰끼리 참조하거나 모델·셸·키트의 접점을 바꾸지 않았다.

닫기 요청 때 준비된 문서 스냅샷과 `SourceView::uncommitted_documents()`를 합친다. 문서 모델에 아직 dirty가 없어도 미확정 입력의 파일 이름이 보인다. 파일 이름이 겹치면 경로를 표시하고, 문서 목록은 앞 8개와 `외 N개`로 제한한다. 8은 일반 화면의 native 대화를 읽을 수 있게 하기 위한 표시 한도이며 코드 상수에 이유를 적었다. 문서 원문을 순회하거나 닫기 콜백에서 IO를 하지 않는다.

| 상태 | 처리 |
|---|---|
| 대기 | dirty·saving·미확정 입력이 없으면 native 닫기를 허용. 메뉴에서는 같은 판단 후 창 제거. |
| 확인 대기 | native 콜백은 false. 같은 상태의 추가 닫기를 거절. `Window::prompt` 응답만 기다림. 응답 없음·취소는 대기로 복귀. |
| 저장 또는 기존 저장 완료 대기 | 미저장 문서마다 Save 한 번. 이미 saving인 문서는 재요청하지 않음. 문서 이벤트로 모든 저장의 완료·실패를 수집. 요청 거절/채널 종료도 Operation 결과로 처리. 타이머·폴링·재시도 없음. |
| 결과 대화 | 실패·백업 정리 문제·새 미저장을 한국어 본문에 표시. 버리기 뒤 기존 저장의 실패는 확인 후 닫음. 결과 대화 중 새로 도착한 저장 결과도 보존. 답 없이 끝나면 닫지 않음. |
| 닫힘 | 명시적으로 창 제거. 기존 마지막 창 종료 알림이 앱 종료를 한 번 요청. |

저장 완료 알림은 합쳐질 수 있는 `observe`만으로 판정하지 않고, 각 receipt가 전달되는 `DocumentEvent`로 받는다. 저장 직전 source와 완료 시 current가 달라도 결과 자체는 보존하고, 모든 완료 뒤 최신 dirty와 미확정 입력을 다시 확인한다. 저장 성공 중 백업 정리 실패도 원인과 위치를 보여 준다. Conflict의 관찰 스냅샷을 저장 기준으로 채택하거나 덮어쓰지 않는다.

보통 대화의 첫 단추는 `Ok("저장하고 닫기")`, 둘째는 버리기, 셋째는 `Cancel("취소")`다. 미확정 입력 때문에 저장을 제공할 수 없을 때는 취소를 첫 단추로 두고 버리기를 뒤에 둔다. 이 경우에도 버리기가 기본이 되지 않는다. 본문과 단추는 한국어이며 native 제목은 GPUI가 정하는 영어다.

## gate 출력

최종 실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T073-close-unsaved\brief.md
```

- 최종 기록: `target/t073/gate-r1-final2.log`, `gate-r1-final2-time.txt`.
- 최종 gate: exit 0, 230.48초. `test result` 행 합계 842 passed / 0 failed / 0 ignored. 해당 행의 시험 시간 합계는 180.24초이며 전체 wall time과 다르다.
- 새 시험은 hbstudio 14개와 원문 뷰 2개다. gate에서 기존 시험과 함께 검증했다.
- 진단용 `cargo test --locked -p hbstudio --bin hbstudio -j 4 close::tests`는 14개 통과, 시험 0.73초, 컴파일 포함 16.52초였다. 마지막 접점 변경까지 검증한 근거는 최종 gate다.
- 최종 release 빌드: `cargo build --release --locked -p hbstudio -j 4`, exit 0, 7.94초. `target/t073/release-r1-final.log`에 기록했다. 실행 파일을 띄우지는 않았다.
- 그 전 gate는 초기 컴파일 오류로 2회 실패(26.70초, 8.30초), 시험 실행 순서의 잘못된 전제로 1회 실패(292.42초)했다. 이후 중간 gate가 통과(194.76초)했고, 미확정 입력의 파일 이름까지 포함하도록 최종 접점을 정리한 뒤 위 최종 gate를 다시 통과했다. 최초 release 빌드는 72.31초였다.

최종 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 16 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-a5b15cb788104536a048043a2ec8593a.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

초기 gate 실패 부분 원문:

```text
error[E0596]: cannot borrow `*saving` as mutable, as it is immutable for the pattern guard
   --> crates\hbstudio\src\close.rs:311:67
    |
311 |                 if matches!(result, OperationResult::Saved(_)) && saving.remove(&id) =>
    |                                                                   ^^^^^^ cannot borrow as mutable
    |
    = note: variables bound in patterns are immutable until the end of the pattern guard

error[E0716]: temporary value dropped while borrowed
   --> crates\hbstudio\src\close\tests.rs:109:28
    |
107 |           let bounds = self
    |  ______________________-
108 | |             .cx
109 | |             .debug_bounds(&format!("source-button-{index}"))
    | |____________________________^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^- argument requires that borrow lasts for `'static`
    |                              |
    |                              creates a temporary value which is freed while still in use
110 |               .unwrap();
    |                        - temporary value is freed at the end of this statement

Some errors have detailed explanations: E0596, E0716.
For more information about an error, try `rustc --explain E0596`.
error: could not compile `hbstudio` (bin "hbstudio" test) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
error: unused import: `AppContext`
 --> crates\hbstudio\src\close.rs:4:10
  |
4 |     App, AppContext, Context, Entity, EntityId, PromptButton, PromptLevel, Subscription, Window,
  |          ^^^^^^^^^^
  |
  = note: `-D unused-imports` implied by `-D warnings`
  = help: to override `-D warnings` add `#[allow(unused_imports)]`

For more information about this error, try `rustc --explain E0596`.
error: could not compile `hbstudio` (bin "hbstudio") due to 2 previous errors
[gate] FAIL [clippy]: cargo failed (exit 101)
```

```text
error[E0308]: mismatched types
   --> crates\hbstudio\src\close\tests.rs:111:27
    |
111 |             .debug_bounds(format!("source-button-{index}"))
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `&str`, found `String`

    Checking hbs_hilbench v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_hilbench)
For more information about this error, try `rustc --explain E0308`.
error: could not compile `hbstudio` (bin "hbstudio" test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

```text
failures:

---- close::tests::new_edit_during_save_keeps_the_window_and_reports_unsaved_changes stdout ----

thread 'close::tests::new_edit_during_save_keeps_the_window_and_reports_unsaved_changes' (74096) panicked at crates\hbstudio\src\close\tests.rs:163:13:
save never entered saving
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    close::tests::new_edit_during_save_keeps_the_window_and_reports_unsaved_changes

test result: FAILED. 16 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.80s

error: test failed, to rerun pass `-p hbstudio --bin hbstudio`
[gate] FAIL [tests]: cargo failed (exit 101)
```

처음 두 실패는 패턴 가드 안의 변경, debug selector의 수명/타입, 불필요한 import를 정리했다. 세 번째는 snapshot의 짧은 Saving 상태를 반드시 관찰할 수 있다고 가정한 시험이었다. 시험을 저장 요청 제출 직후의 실행기 경계에서 편집을 보내도록 고쳤고, 저장 receipt의 source/current 차이를 필수 단정으로 추가했다. 제품에 시험 hook·sleep·타이머를 추가하지 않았다. 실패했던 한 시험의 고유 `target/t073-close-*` 폴더는 진단용으로 남아 있고, 성공한 시험 폴더는 모두 정리된다.

## 접점

새 공개 조회는 다음 하나다.

```rust
pub fn uncommitted_documents(&self) -> Vec<Entity<OpenDocument>>
```

보이는/숨긴 줄 편집기, 그 안의 IME 조합, 확정을 보냈으나 결과를 아직 받지 않은 문서를 엔터티별 한 번 반환한다. 보이는 문서를 바꾸어도 응답 대기 중인 원래 문서가 포함된다. 빈 목록이면 해당 상태가 없다. 파일 IO, 입력 확정·취소, 문서 변경을 하지 않는다. 실행 파일은 이 목록으로 저장 단추의 제공 여부와 미확정 파일 이름을 정한다. 조회에 포함된 상태는 원문 뷰의 기존 notify와 응답 완료 notify로 갱신된다.

소비자 fixture는 위 원문 뷰 시험 두 개와 `crates/hbstudio/src/close/tests.rs`다. 기존 Workspace, Project, OpenDocument, 셸 등록과 키트 키맵 접점은 그대로 사용한다. 새 키 바인딩은 없다.

## 지시서와 다른 점, 남은 것

수정 범위·의존성의 차이는 없다. 미확정 편집의 조회를 단순 유무 대신 문서 목록으로 정한 것은, 모델이 깨끗한 줄 편집과 문서 이동 뒤의 응답 대기에서도 정확한 파일 이름을 표시하기 위해서다.

실제 창을 띄우거나 데스크톱 입력을 합성하지 않았고, 화면·창 목록·창 상태도 읽지 않았다. 시험 플랫폼의 prompt 단추 종류와 응답 처리는 확인했지만 실제 TaskDialog의 Tab·방향키·Enter·Esc, native 닫기 다섯 경로, 한국어 가독성·IME, 종료 후 프로세스 회수는 사용자 확인 필요다. 영어 제목은 알려진 GPUI 한계다. OS 종료·로그오프는 확인 못 함이며 범위 밖이다. 둘째 제품 창의 정책도 범위 밖이다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 의존성·매니페스트·lock 변경 없음. 외부 코드를 복사하지 않았다. 사용한 API는 고정 GPUI(`zed-industries/zed`, `e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0)의 `crates/gpui/src/window.rs`, `window/prompts.rs`, `app/context.rs`, `app/test_context.rs`, `platform/test/dispatcher.rs` 등에서 확인했다. GPL 크레이트를 읽거나 들여오지 않았다. 기존 마지막 창 종료 예제의 고지와 라이선스 파일은 그대로다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 실제 hilbench·장비·실제 AI 에이전트를 찾거나 실행하지 않았다. Zed가 같은 대화를 쓴다거나 OS 종료·로그오프가 이 확인을 거친다고 주장하지 않는다.

## 매니저에게 요청

없음. 아래 사용자 점검은 실제 Windows에서 확인할 항목이다.

## 사용자 지시

> [dev-b] T073 r1: D:\hbstudio-wt\coord\tasks\T073-close-unsaved\brief.md를 읽고 수행

## 사용자 확인 필요 점검표 (약 10분)

아래는 아직 실행하지 않은 사용자 점검이다. release 빌드와 가짜 파일은 준비했다.

- 실행 파일: `D:\hbstudio-wt\dev-b\target\release\hbstudio.exe`
- SHA-256: `54CAA89AD1BE8779706D82F17AE371D95DA64D4E52E5732478C1A0C658DBDE14`
- 가짜 파일: `D:\hbstudio-wt\dev-b\target\t073\manual-r1\sample.csv`
- 이후 다른 작업으로 target을 다시 빌드하면 실행 파일은 바뀔 수 있다.

```powershell
Set-Location D:\hbstudio-wt\dev-b
. .\ops\env.ps1
.\target\release\hbstudio.exe
```

가짜 CSV 내용:

```csv
TC#,Sequence,Command,Params,WindowTime,Description
1,1,FakeCommand,,0,fake-only
```

1. **준비·다섯 닫기 경로(3분).** 메뉴의 파일 열기로 sample.csv를 연다. 둘째 줄을 고르고 Enter로 편집하여 설명 글자를 바꾼 뒤 Enter로 확정한다. 다음 다섯 길을 각각 시도하고 매번 취소한다: 창 X / Alt+F4 / 시스템 메뉴의 닫기 / 작업 표시줄의 창 닫기 / 앱 메뉴의 종료. 모두 동일한 미저장 확인이 뜨고 취소하면 편집본이 남아야 한다.
2. **키보드·문구(2분).** 대화에서 Tab·방향키로 단추를 옮기고 Esc로 취소한다. 본문과 세 단추가 한국어이고 파일 이름이 보이는지 확인한다. 영어 제목은 알려진 한계다. 다시 대화를 열어 처음 상태에서 Enter를 눌렀을 때 저장하고 닫기가 선택되는지 본다. 앱을 다시 열고 파일에 편집 내용이 저장됐는지 확인한다. TaskDialog의 실제 키 동작은 자동 시험으로 확인한 것이 아니다.
3. **미확정 입력·한글(1분).** 줄 편집기를 연 채 글자를 바꾸고 아직 확정하지 않은 상태에서 닫기를 요청한다. 파일 이름과 먼저 확정/취소하라는 안내가 있고 저장하고 닫기는 없어야 한다. 취소 후 글자가 남는지 확인한다. 한글을 조합하는 중에도 같은 확인을 시도한다.
4. **버리기(1분).** 편집을 확정한 뒤 다시 고쳐서 닫기 → 저장하지 않고 닫기를 선택한다. 다시 열었을 때 마지막 저장본이 보이고 버린 편집은 없어야 한다.
5. **읽기 전용 실패(2분).** 앱을 닫고 Explorer에서 이 가짜 파일의 읽기 전용 속성을 켠다. 다시 열어 줄을 고치고 확정한 뒤 닫기 → 저장하고 닫기를 고른다. 파일과 원인이 담긴 실패 안내가 나오고 창·미저장 편집이 남아야 한다. 확인 후 버리기로 닫고, 가짜 파일의 읽기 전용 속성을 원래대로 돌린다.
6. **프로세스·범위 확인(1분).** 사용자가 작업 관리자에서 닫은 앱의 hbstudio.exe가 남지 않았는지 확인한다. 다른 작업의 프로세스는 종료하지 않는다. OS 종료·로그오프는 **확인 못 함**으로 기록하며 이 점검을 위해 재부팅하지 않는다.
