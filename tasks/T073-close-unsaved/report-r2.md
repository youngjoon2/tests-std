# T073 r2 보고
- Instruction-Rev: 11
- task: T073-close-unsaved | round: 2 | status: done
- branch: task/T073-close-unsaved | commit: 89fb58ba3d3aa753d38f6099660b52ef37a6bfc7 | gate: PASS
- parent: e478d4a5fe6fb73e5439788ca4f188b8a33699e8 (r1, rebase 없음)

## 변경 요약

F1·F2의 시험 공백을 보완했다. 수정한 파일은 crates/hbstudio/src/close/tests.rs 하나이며, 창 없는 시험 두 개를 추가했다. 제품 로직과 공개 접점은 그대로다.

## 수용 기준별 근거

| 결함·기준 | 수정과 근거 시험 |
|---|---|
| F1 · 매니저 결정 5, 수용 기준 11, ER-4, TS-1 | discard_reports_save_failure_completed_while_confirmation_is_open: 저장 중에 닫기 확인을 띄우고, 답하지 않은 상태에서 저장 실패를 완료시킨다. saving=false·dirty=true·Saved(Err(Conflict))와 원래 확인 대화의 유지를 단정한 뒤 버리기를 선택한다. 실패한 파일과 바깥 변경 원인이 보이고, 확인 전 창 유지·종료 요청 0회, 확인 뒤 종료 요청 1회·외부 바이트와 파일 개수 보존을 확인한다. |
| F2 · 수용 기준 13, TS-1 | uncommitted_draft_actual_close_prompt_omits_save_button: 줄 입력을 바꾼 상태에서 실제 닫기 콜백을 호출한다. GPUI prompt builder가 받은 단추가 정확히 취소·저장하지 않고 닫기 순서이며 첫 단추가 Cancel 종류임을 검사한다. 취소 응답 뒤 창·줄 편집기 유지, 종료 요청 0회, 문서와 디스크에 쓰지 않음을 확인한다. |
| 경계 · 수용 기준 1·16 | r2 변경은 허용된 시험 파일 하나, 85줄 추가다. 보호 경로·매니페스트·lock 변경 없음. LF 유지와 git diff --check를 확인했다. 최종 gate PASS. |

기존 discard_reports_inflight_failure_before_closing_on_acknowledgement는 저장이 끝나기 전에 버리기를 선택하는 순서의 시험으로 유지했다. 새 F1 시험은 그 반대 순서를 별도로 지킨다.

## 설계 결정과 이유

F1은 실패 안내 자체뿐 아니라 저장 실패가 사용자의 답보다 먼저 완료됐다는 전제도 단정한다. 실행기를 한 번 진행시켰다는 사실만으로 순서를 추정하지 않는다. F2는 close_buttons 함수만 부르지 않고 제품의 native 닫기 콜백에서 Window::prompt로 전달된 단추를 관찰한다. 기존 시험 전용 PromptProbe를 재사용하고 PromptResponse로 취소한다.

시험은 기존 GPUI TestPlatform과 가짜 파일을 사용한다. sleep·타이머·제품 시험 hook 없이 기존 실행기의 작업 진행으로 순서를 만든다. 성공한 시험 폴더는 기존 fixture가 정리한다.

## gate 출력

최종 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T073-close-unsaved\brief.md
```

최종 gate는 exit 0, 334.11초, 844 passed / 0 failed / 0 ignored다. test result 93행의 시험 시간 합계는 215.28초이며 전체 wall time과 다르다. hbstudio는 19개(닫기 시험 16개 포함), 0.92초로 통과했다. 이번 회차의 정상 코드에 대한 gate 실패는 없다.

최종 gate 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 16 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-50f20f2ed78a43ae868b35b05e529a3f.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

닫기 시험 사전 진단은 cargo test --locked -p hbstudio --bin hbstudio -j 4 close::tests로 16 passed / 0 failed / 0 ignored, 시험 0.89초, 컴파일 포함 16.26초였다.

TS-1 확인을 위해 지적된 결함에 해당하는 임시 변이를 하나씩 적용해 새 시험을 실행했다. 세 경우 모두 컴파일된 시험의 단정에서 실패했다. 최종 gate 전에 close.rs를 원래 바이트로 복원하고 git diff --exit-code로 확인했다. 변이와 진단 스크립트는 커밋에 포함하지 않는다.

| 변이 | 임시 변경 | 탐지한 시험 | 실행 결과·시간 |
|---|---|---|---|
| M12a | 확인 대기 중 완료한 실패를 issues에 수집하지 않음 | F1 새 시험 | exit 101, 0 passed / 1 failed, 시험 0.29초 / 전체 8.17초 |
| M19 | 버리기 선택 때 누적 issues를 빈 목록으로 바꿈 | F1 새 시험 | exit 101, 0 passed / 1 failed, 시험 0.26초 / 전체 9.28초 |
| M8 | 실제 닫기 요청에서 close_buttons(false)를 항상 사용 | F2 새 시험 | exit 101, 0 passed / 1 failed, 시험 0.17초 / 전체 7.51초 |

M12a 실패 부분 원문:

```text
running 1 test
test close::tests::discard_reports_save_failure_completed_while_confirmation_is_open ... FAILED

failures:

---- close::tests::discard_reports_save_failure_completed_while_confirmation_is_open stdout ----

thread 'close::tests::discard_reports_save_failure_completed_while_confirmation_is_open' (72596) panicked at crates\hbstudio\src\close\tests.rs:416:5:
the save failure needs acknowledgement first
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    close::tests::discard_reports_save_failure_completed_while_confirmation_is_open

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 18 filtered out; finished in 0.29s

error: test failed, to rerun pass `-p hbstudio --bin hbstudio`
```

M19 실패 부분 원문:

```text
running 1 test
test close::tests::discard_reports_save_failure_completed_while_confirmation_is_open ... FAILED

failures:

---- close::tests::discard_reports_save_failure_completed_while_confirmation_is_open stdout ----

thread 'close::tests::discard_reports_save_failure_completed_while_confirmation_is_open' (56904) panicked at crates\hbstudio\src\close\tests.rs:416:5:
the save failure needs acknowledgement first
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    close::tests::discard_reports_save_failure_completed_while_confirmation_is_open

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 18 filtered out; finished in 0.26s

error: test failed, to rerun pass `-p hbstudio --bin hbstudio`
```

M8 실패 부분 원문:

```text
running 1 test
test close::tests::uncommitted_draft_actual_close_prompt_omits_save_button ... FAILED

failures:

---- close::tests::uncommitted_draft_actual_close_prompt_omits_save_button stdout ----

thread 'close::tests::uncommitted_draft_actual_close_prompt_omits_save_button' (4628) panicked at crates\hbstudio\src\close\tests.rs:484:9:
assertion `left == right` failed
  left: ["저장하고 닫기", "저장하지 않고 닫기", "취소"]
 right: ["취소", "저장하지 않고 닫기"]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    close::tests::uncommitted_draft_actual_close_prompt_omits_save_button

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 18 filtered out; finished in 0.17s

error: test failed, to rerun pass `-p hbstudio --bin hbstudio`
```

기록은 target/t073/r2 아래 gate.log, gate-time.txt, close-baseline.log, mutation-M12a.log, mutation-M19.log, mutation-M8.log, mutation-results.json이다. 의도적으로 실패시킨 변이 시험의 가짜 파일 폴더는 기존 fixture 정책대로 target 아래 진단용으로 남았다.

## 접점

제안·변경 없음. r1의 SourceView::uncommitted_documents와 Workspace·OpenDocument의 기존 접점을 그대로 사용한다. 시험 fixture는 crates/hbstudio/src/close/tests.rs에 있다.

## 지시서와 다른 점, 남은 것

범위 차이 없음. F1·F2 이외의 변경은 없다. 실제 창 실행·데스크톱 입력 합성·화면·창 목록·창 상태 읽기를 하지 않았다. 시험 플랫폼에서 확인한 결과이며 Windows TaskDialog의 실제 키 동작·IME·가독성·native 닫기 경로 확인은 사용자 확인 필요다. 이번 회차는 시험 변경뿐이므로 release 실행 파일을 다시 만들지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 의존성·매니페스트·lock 변경 없음. 외부 코드를 열어 복사하거나 들여오지 않았다. 저장소의 기존 GPUI 시험 fixture와 PromptProbe를 재사용했다.

## "연동 미검증"으로 둔 가정

새 가정 없음. hilbench·장비를 찾거나 실행하지 않았다. Zed가 같은 대화를 쓴다고 주장하지 않는다. OS 종료·로그오프 처리는 확인 못 함이다.

## 매니저에게 요청

없음. F1·F2 해결.

## 사용자 지시

> [dev-b] T073 r2: D:\hbstudio-wt\coord\tasks\T073-close-unsaved\fix-r2.md를 읽고 수행

## 사용자 확인 필요 점검표

r1 보고서의 약 10분 점검표를 유지한다. 실제 확인은 이번 회차에도 수행하지 않았다.

- 다섯 닫기 경로: 창 X, Alt+F4, 시스템 메뉴, 작업 표시줄의 창 닫기, 앱 메뉴 종료.
- TaskDialog의 Tab·방향키·Enter·Esc, 한국어 본문과 단추. 영어 제목은 알려진 GPUI 한계다.
- 확정 전 줄 편집과 한글 조합 중 저장하고 닫기 단추가 없는지, 취소 후 입력이 보존되는지.
- 읽기 전용 저장 실패의 파일·원인 표시와 미저장 유지, 버리기 후 디스크 바이트 보존.
- 닫은 뒤 자기가 실행한 앱 프로세스가 남지 않는지. OS 종료·로그오프는 확인 못 함.

실행 파일 준비와 가짜 CSV·실행 방법은 같은 작업 폴더의 report-r1.md 점검표를 따른다. 이후 빌드로 실행 파일이 바뀔 수 있다는 r1의 제한도 그대로다.
