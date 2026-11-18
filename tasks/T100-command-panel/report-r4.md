# T100 r4 보고
- Instruction-Rev: 13
- task: T100-command-panel | round: 4 | status: done
- branch: task/T100-command-panel | commit: 352c8a28c21d5119eeba5d77046db8a4d8e6064b | gate: PASS

## 변경 요약

fix-r4의 지정 기준 da18c8306f1921b5d9c7b828869a9469d21e46df 위로 T100의 세 커밋을 rebase했다. 충돌은 workspace Cargo.toml의 members 한 곳뿐이었다. 기존 hbs_view_slot과 T100의 hbs_view_command를 모두 남겼다. r3의 패널 구현·문서·fixture·시험은 바꾸지 않았다.

| 항목 | rebase 전 | rebase 후 |
|---|---|---|
| 기준 | 192adb93de6fede40ab91080a4568345c6fa44e1 | da18c8306f1921b5d9c7b828869a9469d21e46df |
| r1 | 63d514f8c5a2d3b5b978d50339bb4a8f10fa64d2 | 2dd588c647fe43e1301edad7ed8360c71a41c85a |
| r2 | a7e43b57ee55ddff69249b1615473fef3ea7aca8 | ee4963ee2461c80a94b41b7b1134889185ce3d11 |
| r3 / HEAD | d9f11ed091dee8e3f1ff460b6f52dee79beba6e0 | 352c8a28c21d5119eeba5d77046db8a4d8e6064b |

Cargo.lock은 충돌 없이 자동 병합됐다. 지정 main 대비 hbs_view_command 패키지 한 항목 13줄만 추가됐고 외부 패키지·버전·checksum 변경은 없다. 수동 lock 편집이나 unlocked 재생성은 필요하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| fix-r4 1: 두 member 유지, r3 밖 구현 변경 없음 | Cargo.toml의 두 항목 확인. r3와 최종 HEAD의 crates/hbs_view_command 트리 해시가 모두 7c9196c178fde287841f5595fcc006c7ee3155d9. 해당 경로의 git diff 없음. range-diff에서 r1·r3는 동일하고 r2는 members 패치의 문맥만 바뀜. |
| fix-r4 2: lock 보존 | Cargo.lock 충돌 없음. 지정 main 대비 diff는 hbs_view_command 13줄뿐. |
| fix-r4 3·4, brief-v2 1·13 | 아래 gate 결과, 일반 의존성 출력, rebase 전후 커밋과 충돌 설명. 기준 main 대비 변경 경로 10개, 모두 허용 범위. git diff --check 통과. |
| brief-v2 2~11 | 기존 패널 시험 16개를 전체 gate에서 재검증. 선택·출처·미확정·카드 상태·이어 읽기 토큰·재시도·가상화·포커스와 r3의 F1~F3 회귀 시험을 그대로 유지. 상세 기준별 시험 대응과 문구 표는 report-r3.md와 동일. |
| brief-v2 12 | 견본 실행 명령과 10분 점검표는 crates/hbs_view_command/README.md 그대로. 실제 외관은 사용자 확인 필요. |

## 설계 결정과 이유

- 구현 설계와 공개 표면은 그대로다. 충돌 블록의 표식만 제거하고 두 workspace member를 함께 둬 두 작업의 패키지를 보존했다.
- rebase는 fix-r4의 명시적 지시에 따라 수행했다. 기존 커밋 세 개를 재작성했고 별도 구현 변경 커밋은 만들지 않았다.
- gate에는 brief-v2.md와 함께 -ChangeBase da18c8306f1921b5d9c7b828869a9469d21e46df를 넘겼다. brief의 base는 여전히 192adb9이므로 기본값이면 그 사이 main의 다른 작업까지 T100 변경으로 검사한다. workflow 7절과 gate의 기존 인자를 사용해 실제 rebase 기준부터의 변경을 검사했다. brief·gate 파일은 수정하지 않았다.

## gate 출력

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T100-command-panel\brief-v2.md -ChangeBase da18c8306f1921b5d9c7b828869a9469d21e46df
```

- 최종 gate: 한 번 실행하여 PASS, 종료 코드 0, 벽시계 507.807776초. 로그는 target/t100-r4-gate.log, 시간·종료 코드는 target/t100-r4-gate-result.json.
- 전체 로그의 test result 요약 130개에서 passed 합계 1,258개, failed 0개, ignored 0개. 패널 시험 16개는 3.00초에 통과했다.
- gate는 -j 2로 실행했고 다른 cargo를 동시에 실행하지 않았다. 추가 시험·unlocked 빌드는 실행하지 않았다.
- gate 뒤 일반 의존성 조회가 성공했다. git diff --check 통과, 최종 커밋 확인, git status --porcelain=v1 출력 없음. 작업 트리는 깨끗하다.

패널 시험 출력 원문:

```text
Running unittests src\lib.rs (target\debug\deps\hbs_view_command-57c801160d2f9837.exe)

running 16 tests
test tests::empty_catalog_and_unavailable_failed_supply_stay_distinct ... ok
test tests::selection_catalog_states_and_non_row_guidance ... ok
test tests::absent_and_unverified_are_independent_and_wrong_presence_prevents_lookup ... ok
test tests::card_failures_use_readable_reasons_and_lossless_hex_excerpts ... ok
test tests::ten_thousand_lines_construct_only_visible_rows_at_each_position ... ok
test tests::reload_marks_old_card_stale_and_requests_new_generation_once ... ok
test tests::card_unavailable_reason_and_stale_failure_retry_rejection_are_visible ... ok
test tests::unique_alias_fields_raw_params_and_p11_evidence ... ok
test tests::partial_tokens_remain_raw_and_never_continue ... ok
test tests::late_card_does_not_replace_new_selection_or_empty_selection ... ok
test tests::failure_only_retries_on_user_activation_and_reports_rejection ... ok
test tests::malformed_command_and_unresolved_params_preserve_raw_input ... ok
test tests::tab_and_shift_tab_remain_in_panel_and_retry_is_keyboard_accessible ... ok
test tests::long_alias_collection_is_virtual_and_every_candidate_remains_reachable ... ok
test tests::physical_body_lines_paint_without_false_ellipsis_and_keep_long_line_tooltip ... ok
test tests::document_project_and_deleted_row_never_rebind_equal_row_ids ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.00s
```

gate 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 21 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-75c69ff0ad374b6d8bad17671a247cfa.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

변경 없음. create(workspace, supply, appearance, window, cx)와 기존 fixture를 유지했다. 키 바인딩은 추가하지 않았다.

## 지시서와 다른 점, 남은 것

gate 명령에 실제 rebase 기준의 -ChangeBase를 추가한 점은 위에 설명했다. 그 밖의 변경은 없다. 코드와 시험은 r3 그대로이며 변이 시험은 이번 회차에 반복하지 않았다.

사용자 확인 필요: 실제 한글 글리프·툴팁 외관·높은 DPI와 견본 점검표. 실제 창 실행·화면 읽기·데스크톱 입력 합성·실제 hilbench 및 장비 실행은 하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

workspace Cargo.toml은 지정 main 대비 hbs_view_command member 한 줄 추가뿐이다. Cargo.lock은 hbs_view_command v0.1.0 및 기존 의존 gpui·gpui_platform·hbs_catalog·hbs_doc·hbs_project·hbs_shell·hbs_ui를 담는 13줄 추가뿐이다. slot 및 기존 패키지 항목을 보존했다. 패널 매니페스트는 r3와 동일하다. 외부 패키지 추가·버전 변경·외부 코드 복사는 없다.

일반 의존성 확인:

```text
> cargo tree --locked -p hbs_view_command -e normal --depth 1
hbs_view_command v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_view_command)
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
├── hbs_catalog v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_catalog)
├── hbs_doc v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_doc)
├── hbs_project v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_project)
└── hbs_ui v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_ui)
```

## "연동 미검증"으로 둔 가정

변경 없음. HC-162·HC-203 및 기존 공급 근거 표시를 유지했다. 새 hilbench 동작이나 가정은 추가하지 않았다.

## 매니저에게 요청

없음. 지정된 rebase와 전체 gate 검증을 완료했다.

## 사용자 지시

> [dev-b] T100 r4: D:\hbstudio-wt\coord\tasks\T100-command-panel\fix-r4.md를 읽고 수행
