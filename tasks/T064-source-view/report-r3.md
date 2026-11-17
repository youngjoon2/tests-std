# T064 r3 보고
- Instruction-Rev: 10
- task: T064-source-view | round: 3 | status: done
- branch: task/T064-source-view | commit: b99372f90d8615261ad39290184b23113c15e5ad | gate: PASS

## 변경 요약

review-r2의 F1과 F2를 모두 보강했다. r2 커밋 826a662 위에서 시험 파일 두 개만 변경했다. 제품 코드와 공개 접점은 그대로다.

- F1: 동시 열기 시험을 두 완료 순서의 시험으로 분리했다. 고정된 GPUI 실행 순서(seed 0, 1)를 한 작업씩 진행하며 실제 완료 순서도 단정한다. seed 0은 뒤 요청→앞 요청, seed 1은 앞 요청→뒤 요청이다. 앞 요청은 언제 끝나도 Superseded이고, 뒤 요청만 보이는 문서를 게시한다. 앞 요청이 먼저 끝나면 뒤 요청의 열기 진행 상태가 유지되고, 뒤 요청이 먼저 끝나면 그 문서와 완료 상태가 유지된다. 오류 상태와 마지막 파일의 원문도 확인한다. 이후 잘못된 경로 요청·프로젝트 교체에 대한 기존 시험은 별도 시험으로 유지했다.
- F2: 비조합 입력 중 문서 단축키 아홉 개를 각각 보내고, 키마다 알림 없음·stamp/원문 불변·저장 중 아님·입력값 보존을 단정한다. 문서 동작이 호출된 뒤 입력 중이라는 이유로 거절하는 변이도 알림으로 잡힌다. 기존 조합 중 Enter/Escape/방향키 보호 검증은 유지했다.

## 수용 기준별 근거

| 기준·리뷰 결함 | 근거 |
|---|---|
| 15·16, 접점 2 문서 11절, F1 | `workspace::tests::concurrent_open_uses_latest_choice_in_both_completion_orders`: 두 완료 순서, 각 완료 직후 visible/is_opening/open_error, Superseded와 최종 파일 바이트. `invalid_open_and_project_switch_reject_old_completion`: 뒤의 잘못된 경로 요청과 프로젝트 교체가 앞 완료를 무효화하는 기존 검증. |
| 11·18, brief-v2 결정 8, F2 | `tests::input_context_excludes_document_shortcuts_and_composition_actions`: Ctrl+Z/Y/S/Enter/Shift+Enter/Delete/Shift+R, Alt+Up/Down을 입력 중 각각 검증. |
| TS-1, F1 | 토큰 비교를 `.is_some_and(|_| true)`로 바꾸면 새 시험이 seed 1에서 실패한다. 실제 값 Ok(Entity), 기대값 Err(Superseded). 1개 실행, 1개 실패, exit 101. |
| TS-1, F2 | 편집 중 패널의 `SourceEditing`을 `SourceCommands`로 바꾸면 Ctrl+Z 직후 `먼저 입력을 확정하거나 취소하세요` 알림 때문에 실패한다. 1개 실행, 1개 실패, exit 101. |
| 1~14·17~19의 나머지 | 제품 구현과 기존 시험의 요구는 r2 보고서대로다. 최종 gate가 기존 전체 시험과 새 시험을 함께 실행했다. |
| 20 | 아래 사용자 확인 필요 점검표. 실제 Windows 확인은 수행하지 않았다. |
| 21·22 | 아래 시험 수·시간과 gate 원문. r3 변경은 허용된 시험 파일 두 개뿐이다. |

## 설계 결정과 이유

두 완료 순서는 우연한 스케줄이나 sleep에 의존하지 않는다. 고정 seed에 더해 각 Task가 준비된 순서를 단정하므로, GPUI의 실행 순서가 바뀌어 두 사례가 같은 순서가 되면 시험이 실패한다. `TestDispatcher::tick(false)`는 대기 중인 시험 작업 하나를 실행하며, 작업이 없으면 종료한다. 제품에 시험용 hook이나 다른 열기 경로를 추가하지 않았다.

입력 시험은 문서가 변하지 않았다는 사실에 더해 사용자가 보게 되는 알림을 검증한다. 각 키 직후 검사하므로 앞 키의 부작용을 뒤 키가 가릴 수 없다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T064-source-view\brief-v2.md
```

- 전체 gate: PASS, exit 0, 174.80초. 740 passed, 0 failed, 0 ignored. 출력의 test result 소요 시간 합은 96.54초이며 wall time과 다르다.
- 이번 회차 gate는 첫 실행에 통과했다. 변이 시험의 의도된 실패는 아래에 별도로 적었다.
- paths의 17개는 brief-v2 기준 커밋 이후 T064 전체 변경 수다. r3 커밋은 시험 파일 두 개만 바꾼다.

마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 14 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-dfd1280dd62b4a2b92b6c66302c9b6ba.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 17 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

수정 후 정상 코드의 두 패키지 lib 시험은 104개 모두 통과했다(`hbs_project` 87개/1.78초, `hbs_view_source` 17개/1.07초). 컴파일은 11.78초였다.

변이 시험은 각각 7.14초, 5.94초(컴파일 포함)였고 두 변이가 모두 실패했다. 각각 실행한 뒤 원래 소스 바이트를 finally에서 복원했으며, 실패 시험이 만든 자기 target 하위 폴더만 정리했다. 복원 후 전체 gate를 실행했다.

실행 기록은 자기 worktree의 `target/t064/tests-r3.log`, `mutation-r3-f1.log`, `mutation-r3-f2.log`, `gate-r3.log`, `gate-r3-time.json`이다. 생성물은 커밋하지 않았다.

## 접점

변경 없음. 접점 2 문서 11절의 기존 약속을 검증한다. 소비자 fixture는 `crates/hbs_project/src/workspace/tests.rs`이며, 기존 `fixtures::PLAIN_TC`와 `MIXED_TC`를 그대로 쓴다.

## 지시서와 다른 점, 남은 것

fix-r3의 지시대로 회차는 r3, gate 입력은 brief-v2.md, 보고서는 report-r3.md로 했다. rebase하지 않았고 보고한 r2 커밋을 다시 쓰지 않았다.

실제 Windows IME·파일 고르기·글꼴 대체·높은 DPI·가독성·체감 성능은 사용자 확인 필요다. 실제 창·입력 합성·화면 또는 창 상태 조회는 하지 않았다. 지금은 창을 닫으면 저장하지 않은 편집을 잃는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 의존성·매니페스트·lock 변경 없음. 외부 코드를 복사하지 않았다. 시험 실행 API는 고정된 GPUI(`zed-industries/zed`, e8bc16acee5ae1937600d571d441c4b5d7b0d288, Apache-2.0)의 `crates/gpui/src/platform/test/dispatcher.rs`와 `crates/gpui/src/app/test_context.rs`에서 확인했다. GPL 크레이트를 읽거나 들여오지 않았다. 제품 의존 트리는 r2 보고서와 같다.

## "연동 미검증"으로 둔 가정

새 가정 없음. hilbench 실행·연결·장비 조회를 하지 않았다.

## 매니저에게 요청

없음. F1·F2 모두 변이 실패를 확인했다.

## 사용자 지시

> [dev-a] T064 r3: D:\hbstudio-wt\coord\tasks\T064-source-view\fix-r3.md를 읽고 수행

## 사용자 확인 필요 점검표 (약 10분)

현재 브랜치에서 cargo build --locked -p hbstudio -j 4를 실행해 성공했다(8.36초). 실행 파일은 띄우지 않았다. 아래 실행 파일과 r2의 가짜 파일(sample.csv, read-only.csv, long.csv, 50000.csv)은 자기 worktree의 target 아래에 있다. 가짜 파일 폴더는 D:\hbstudio-wt\dev-a\target\t064\manual-r2다. 다음 작업에서 target을 다시 빌드하면 실행 파일이 바뀔 수 있다.

```powershell
& 'D:\hbstudio-wt\dev-a\target\debug\hbstudio.exe'
```

1. 파일 열기(1분): 가짜 CSV의 주석·빈 줄·깨진 행·진단을 확인하고, 두 파일을 연달아 골라 마지막 파일이 남는지 확인한다.
2. 한글 IME(2분): 줄 편집에서 조합 중 Enter/Esc와 확정 뒤 Enter, 입력 중 Ctrl+Z/Y/S를 확인한다. 문서 조작이나 불필요한 확정/취소 안내가 없어야 한다.
3. 줄 조작(2분): 위/아래 삽입·지우기·옮기기와 undo/redo, 미확정 경계의 거절을 확인한다.
4. 저장과 바깥 변경(2분): 가짜 파일 저장, 읽기 전용 가짜 파일 저장 실패의 원인과 미저장 유지, 다른 프로그램에서 수정 후 돌아왔을 때 감지 및 다시 읽기 확인을 본다.
5. 긴 줄·5만 줄·DPI(3분): 잘림 표시와 편집창 가로 이동, 목록 처음/중간/끝의 넘김, 높은 DPI의 가독성과 겹침을 확인한다. 해당 환경이 없으면 미확인으로 남긴다. 종료 전에 필요한 변경을 저장한다. 지금은 창을 닫으면 저장하지 않은 편집을 잃는다.
