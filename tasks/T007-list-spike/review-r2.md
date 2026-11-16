# T007 r2 리뷰
- task: T007-list-spike | round: 2 | reviewed_commit: ede7cb10c0ab559571d22b44e057f4f38ef8c34c
- main_at_review: 28473f8 이후(병합하지 않는 스파이크라 시험 병합 안 함) | merge_tree: 해당 없음 | conflict: 해당 없음
- gate_on_merge: 해당 없음(독립 워크스페이스. 지시서 "보고" 절의 명령으로 검증) | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`. r1도 이 세션이 리뷰했다)

## 수행한 검증

1. **준비와 범위**
   - `D:\hbstudio-wt\review-2`의 `status --porcelain` → 비어 있음.
   - `merge-base --is-ancestor 7defa12 ede7cb1` → 참. r1 커밋 위의 커밋 하나다.
   - `switch --detach ede7cb1`.
   - `git diff --stat 7defa12 ede7cb1` → 6개 파일(`README.md`, `src/{list_tests,lists,main,metrics,native}.rs`), 전부 `spikes/list/` 아래. 매니페스트·lock 변경 없음.
2. **지시서의 검증 명령.** review-2에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`) 뒤 `spikes\list`에서 `-j 4`로 실행했다. 명령마다 여유 commit을 읽었다.

   | 명령 | 시작 전 여유 commit | 결과 |
   |---|---|---|
   | `cargo build --locked -j 4` | 14.0 GiB | exit 0, 26.10s |
   | `cargo build --locked --release -j 4` | 14.1 GiB | exit 0, 50.38s |
   | `cargo test --locked -j 4` | 13.8 GiB | `11 passed; 0 failed; 0 ignored`, exit 0 |

   release exe 헤더(실행하지 않음): `subsystem=2`.
3. **F1 기록 대조.** `%USERPROFILE%\.rustup`을 읽기만 했다.

   | 대상 | 보고서 | 리뷰어가 센 값 |
   |---|---|---|
   | `toolchains\1.98.1-x86_64-pc-windows-gnu` | 3,977개, 880,907,618 B | 3,977개, 880,907,618 B |
   | `downloads` | 11개, 208,158,188 B | 11개, 208,158,188 B |
   | `tmp` | 18개, 1,431 B | 18개, 1,431 B |
   | components | 10개 | 10개 |
   | `bin\rustc.exe` | 없음 | 없음(`bin`에는 cargo, cargo-clippy, cargo-fmt, clippy-driver, rust-analyzer, rustfmt) |
   | 파일 수정 시각 | 11-16 23:44:39~53 | 가장 이른 23:44:39.95, 가장 늦은 23:44:53.90 |

   - r1 리뷰가 적은 849 MB는 `du`의 디스크 할당량이다. 보고서의 840.1 MiB(논리 크기)와 다른 이유도 보고서가 맞게 적었다.
   - `.rustup\toolchains`에 그 뒤 새로 생긴 툴체인은 없다.
4. **F2와 매니저 결정 2**
   - `src/native.rs`는 `visibility(own_visible: bool) -> &'static str` 순수 함수와 그 시험뿐이다.
   - 소스 전체에서 `extern|unsafe|#[link|HWND|EnumWindows|GetWindow|IsWindowVisible|IsIconic|DwmGetWindowAttribute|GetWindowRect|FindWindow|SendInput|PostMessage|SetForegroundWindow|Command::new|env::var|APPDATA|temp_dir`를 검색했다 → 0건.
   - `main.rs`는 `native::visibility(window.is_visible())`와 `window.is_window_active()`만 쓴다. 고정 커밋의 `gpui_windows/src/window.rs:259-268`(Apache-2.0)에서 `visibility()`는 **자기 `self.hwnd`**의 `IsWindowVisible && !IsIconic`뿐이다. 주석에 "fully covered … reports `Visible`"이 있는 것도 확인했다.
   - 원자료 `D:\hbstudio-wt\dev-b\target\t007-list\run-1794845221087-68336\frames.csv`(읽기만 함)의 visibility·active는 1,365개 모두 `"own_shown_occlusion_unmeasured",true`다. 다른 창의 사각형·핸들·제목은 없다.
5. **F3과 매니저 결정 3**
   - `lists.rs`: steady는 `traverse_offset((step+1) × 56)`, fast는 `5600 + (step+1) × 800`이다. 목록 크기와 무관한 위치라 5천과 5만이 같은 물리 위치를 지난다. 같은 번호의 항목은 두 크기에서 내용과 높이가 같다(fixture가 번호로 만든다).
   - 2초 전체 통과는 sweep으로 따로 두고 규모 비교에서 뺐다.
   - 원자료 `movement.csv`를 다시 계산했다.

     | 장면 | 프레임당 이동 | 남은 항목 |
     |---|---|---|
     | 줄·카드 steady(두 크기) | 56 DIP(최소=최대) | 줄 18–18, 카드 2–6 |
     | fast(두 크기) | 800 DIP | 0–1 |

     보고서의 비교표 옆에 DIP/프레임, viewport 배수(0.1005 / 1.4363), viewport 557 DIP가 있다.
6. **새 시험.** `equal_pixel_steps_retain_steady_items_and_bound_construction_at_both_sizes`를 읽었다.
   - 기대 위치는 `expected_item_top`이 구현과 따로 계산한다. 카드 높이가 lcm(3, 32) = 96 주기로 반복되는 것을 쓴다.
   - 56·800은 시험에 숫자로 박혀 있다.
   - 매 steady 프레임마다 앞 프레임에 보였던 항목이 하나 이상 남아 정확히 56 DIP 올라갔는지, 생성 수가 보이는 수 +4와 26 이하인지를 두 크기·두 종류에서 단정한다.
7. **변이 시험**(r1에서 돌리지 못한 카드 쪽 포함). review-2에서 `src/lists.rs`를 하나씩 바꿨다. 매번 `cargo test --locked -j 4`를 돌리고 `git checkout`으로 되돌렸다. 변이마다 여유 commit 13.8~15.2 GiB를 확인했다.
   - `measure_all`은 매니저 지시대로 **항목 수를 줄인 형태**로 바꿨다. 매 그리기마다 앞 200개를 더 만든다. 5만 개를 다 만들지 않으므로 메모리가 목록 크기에 비례하지 않는다.

   | 변이 | 바꾼 것 | 결과 |
   |---|---|---|
   | cards_extra_200 | 카드 목록이 매 그리기마다 앞 200개를 더 만듦(줄인 measure_all) | 잡힘: 카드 시험 5개(예: `Cards/5000/0: built=206 visible=6`, `Cards/5000/steady step 0: built=205 visible=5`) |
   | cards_reveal_jump | 카드 건너뛰기를 `scroll_to_reveal_item`으로 | 잡힘: `cards_5000_and_50000_…`, `cold_distant_jumps_…` |
   | rows_jump_noop | 줄 건너뛰기가 늘 0번으로 | 잡힘: `rows_5000_and_50000_…`, `cold_distant_jumps_…` |
   | fast_noop | fast 장면이 움직이지 않음 | 잡힘: `equal_pixel_steps_…`(painted offset 5600, expected 6400) |
   | steady_scales_with_size | steady 이동을 목록 크기에 비례하게(r1의 결함) | 잡힘: 같은 시험(Rows/50000 painted offset 560, expected 56) |
   | steady_800 | steady를 프레임당 800 DIP로(남는 항목 없음) | 잡힘: 같은 시험(painted offset 800, expected 56) |

   끝난 뒤 `git status --porcelain`은 비어 있다.
8. **사용자 환경 정보.**
   - r2 커밋의 바뀐 파일 6개에서 사용자 이름·사용자 경로·`.codex`·관련 없는 이름을 검색했다 → 0건.
   - 보고서와 `list-checklist-r2.md`에서 같은 검색을 했다 → `report-r2.md:47`의 Codex 세션 기록 경로 한 줄. 판단은 "지시서의 문제" 아래 "매니저가 물은 것"에 적었다.

실행 파일은 띄우지 않았다. 화면·창을 읽는 도구도 쓰지 않았다.

## 수용 기준 대조

수정 전달이 요구한 것(F1 기록, F2, F3, 매니저 결정 2·3)을 기준으로 봤다. 나머지 기준은 r1에서 확인한 것을 바뀐 부분만 다시 봤다.

| 대상 | 결과 | 근거 |
|---|---|---|
| F1(기록 정정) | 확인됨 | 수행한 검증 3. 당시의 cwd, 명령, rustup 출력, 중단 시각, 지금 남은 것이 보고서에 있고 리뷰어가 센 값과 같다. 정리는 보류(수정 전달)이고 손대지 않았다 |
| F1(재발 방지) | 확인됨(보고서와 상태) | 보고서는 모든 셸을 dev-b 루트에서 시작했다고 밝혔다. 새 툴체인이 생기지 않았다(수행한 검증 3) |
| F2 / 결정 2 | 확인됨 | 수행한 검증 4. 다른 프로세스의 창을 읽는 길이 없다. 가림은 판정하지 않고 `own_shown_occlusion_unmeasured`로 "미측정"이라 적는다. `list-checklist-r2.md` 4번이 사용자에게 "실행 내내 목록 전체가 실제로 가려지지 않았음: 예 / 아니오 / 확인 못 함"과 비활성·최소화·크기 변경 여부를 확인받는다. 가림 확인이 없으면 조건부 자료로만 쓴다고 적었다 |
| F3 / 결정 3 | 확인됨 | 수행한 검증 5·6. 같은 이동 조건, 보이던 항목이 남는 이동(steady), 비교표 옆의 이동량과 viewport 배수 |
| 1 | 확인됨 | 수행한 검증 2 |
| 2 | 확인됨(서브시스템) | `subsystem=2` |
| 4·5 | 확인됨 | 기존 시험이 그대로 통과한다. r1에서 못 한 카드 쪽 변이를 이번에 잡았다(수행한 검증 7) |
| 6~8 | 확인됨 | 장면 다섯(warmup, steady, fast, sweep, jump). CPU 경과와 제출 간격을 따로 적는다. 실제 표시 간격은 미측정(결정 1) |
| 10 | 확인됨 | `list-checklist-r2.md`(새 파일, r1 점검표는 고치지 않음) |
| 13 | 확인됨(보고서의 PID 기록) | 실행 한 번, 자기 PID만 정리 |

## 결함

없음.

## 이전 결함의 상태

| r1 결함 | 상태 | 근거 |
|---|---|---|
| F1 [주요] worktree 밖에 남은 GNU 툴체인과 보고서의 축소 기술 | 해결(기록과 재발 방지). 남은 것의 정리는 수정 전달대로 사용자 결정 대기 | 수행한 검증 3 |
| F2 [경미] 작업 표시줄·항상 위 창과의 사각형 겹침만으로 전부 "가려짐" | 해결 | 다른 창을 읽는 코드 자체가 없어졌다. 가림은 미측정으로 두고 사용자 점검으로 넘긴다 |
| F3 [경미] steady 이동이 목록 크기에 비례, 남는 항목이 있는 이동 없음 | 해결 | 같은 위치 56/800 DIP, steady의 매 프레임 남는 항목. 시험이 고정한다(변이 steady_scales_with_size·steady_800) |

## 지시서의 문제

없음.

**매니저가 물은 것: 개발자가 자기 Codex 세션 기록을 읽고 그 경로를 보고서에 적은 것.** 파일은 열지 않았고 보고서에 남은 것만 봤다.
- **보고서에 남은 것.**
  - 경로 `%USERPROFILE%\.codex\sessions\2026\11\16\rollout-2026-11-16T23-44-13-<UUID>.jsonl` 한 줄(`report-r2.md:47`).
  - 그 파일에서 복구한 명령 4줄: env.ps1 호출과 `rg` 세 줄, 경로는 `D:\hbstudio-wt\dev-b\…`과 `%USERPROFILE%\.cargo\git\checkouts\…`.
  - rustup 출력 3줄과 중단 호출 한 줄.
- **`AGENTS.md` 3절에 비춘 판단: 걸리지 않는다고 본다.**
  - 사용자 이름이 든 경로가 아니다. `%USERPROFILE%` 자리표시자이고, 같은 형식의 경로는 `setup.md` 등 이 저장소의 문서도 쓴다.
  - 이 저장소와 무관한 프로젝트·MCP 서버·스킬의 이름과 설명이 없다. Codex는 이 저장소의 개발자 도구다.
  - credential, 장비 값도 없다.
  - 읽은 것은 개발자 자신의 작업 기록이다. 3절이 금지하는 것은 "화면이나 창을 읽는 도구"다. 쓰기는 worktree 밖에서 일어나지 않았다(6절).
- **남는 점(결함으로 세지 않음).**
  - 세션 파일 이름의 UUID와 기록 폴더 위치는 독자에게 쓸모가 없는 환경 세부다. 이 보고서가 coord로 커밋되어 원격에 올라가면 함께 공개된다. 민감도는 낮다.
  - 그 세션 기록에는 개발자 대화 전체가 들어 있을 수 있다. 다만 보고서에 옮긴 것은 위의 명령·출력뿐이다.
  - 앞으로 세션 기록을 읽는 것을 허용할지는 지침이 정하지 않았다. 필요하면 매니저가 정할 일이다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 창: 글자, 휠·막대의 느낌, 탐색기 실행 때 콘솔, X 정상 종료, 실행 중 실제 가림 | 실행 파일을 띄우지 않고 화면을 읽지 않는다. `list-checklist-r2.md`로 사용자가 확인한다 |
| 가려지지 않은 화면에서의 성능(S3 판정) | 가림은 설계상 미측정이고, 실제 표시 간격도 미측정이다(결정 1). 보고서도 결론을 내리지 않았다 |
| 개발자가 F1 명령을 복구하려고 세션 기록에서 실제로 읽은 범위 | 그 파일을 열지 않았다(매니저 요청대로). 보고서는 49·51·55·58행만 읽었다고 적었다 |
| 재발 방지(모든 셸을 자기 worktree에서 시작했는지) | 실행 기록이 아니라 보고서로만 판단했다. 결과로 새 툴체인은 생기지 않았다 |
| measure_all 원형 그대로의 변이 | 메모리 때문에 200개로 줄인 형태로만 돌렸다(수행한 검증 7) |

## gate 출력

main의 gate는 독립 워크스페이스를 검사하지 않는다(`AGENTS.md` 5절). 지시서 "보고" 절의 명령 출력이다(review-2, ede7cb1). 리뷰어의 기록 파일 `target\t007r2-review-build.log`에서 옮겼다. PowerShell이 cargo의 stderr를 감싼 `NativeCommandError` 머리 줄과 gpui 계열 Compiling 줄은 지웠다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2
== cargo build --locked -j 4 | free_commit_GiB=14
   Compiling hbstudio-list-spike v0.1.0 (D:\hbstudio-wt\review-2\spikes\list)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 26.10s
exit=0
== cargo build --locked --release -j 4 | free_commit_GiB=14.1
   Compiling byteorder v1.5.0
   Compiling hash32 v0.3.1
   Compiling hdrhistogram v7.6.0
   Compiling heapless v0.9.3
   Compiling hbstudio-list-spike v0.1.0 (D:\hbstudio-wt\review-2\spikes\list)
    Finished `release` profile [optimized] target(s) in 50.38s
exit=0
== cargo test --locked -j 4 | free_commit_GiB=13.8
   Compiling hbstudio-list-spike v0.1.0 (D:\hbstudio-wt\review-2\spikes\list)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 6.72s
     Running unittests src\main.rs (../../target\debug\deps\hbstudio_list_spike-2beb28f9d9fdd666.exe)
running 11 tests
test metrics::tests::percentiles_count_samples_and_preserve_unknown ... ok
test native::tests::own_shown_state_never_claims_unobscured_content ... ok
test metrics::tests::unmatched_present_is_not_a_zero_duration_frame ... ok
test metrics::tests::scene_and_visibility_boundaries_do_not_create_fake_intervals ... ok
test lists::tests::fixture_has_collapsed_and_one_to_thirty_two_row_cards ... ok
test lists::tests::rows_5000_and_50000_create_only_visible_items_at_start_middle_end ... ok
test lists::tests::cards_5000_and_50000_create_only_visible_items_at_start_middle_end ... ok
test lists::tests::native_pixel_scroll_moves_and_returns_without_building_the_full_list ... ok
test lists::tests::scripted_pixel_traversal_reaches_last_item_in_all_four_lists ... ok
test lists::tests::cold_distant_jumps_do_not_measure_the_prefix ... ok
test lists::tests::equal_pixel_steps_retain_steady_items_and_bound_construction_at_both_sizes ... ok
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.76s
exit=0
== done
```
