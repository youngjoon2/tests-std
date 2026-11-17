# T055 r2 리뷰
- task: T055-shell | round: 2 | reviewed_commit: ffab4b3b65677b143b9dc82ec1af5e29be51e8c0
- main_at_review: db6eb47344b3812a8f6c0b9f74bd6e9d595afc14 | merge_tree: 6737476d2ae3c462ef9433aaa4316642eb753212 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 지시서: `brief-v2.md`. 이 작업의 첫 리뷰다(r1은 키트의 빈자리로 멈췄다).

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다.
   - `switch --detach db6eb47`, `merge --no-ff --no-edit ffab4b3`. 충돌은 없다. 시험 병합 커밋은 `b804ee0`, 트리는 `6737476d`다.
   - main의 gate 사본으로 돌렸다. 지시서는 `brief-v2.md`, `-ChangeBase`는 db6eb47이다. 같은 PowerShell 호출 안에서 `env.ps1`이 `hbstudio env OK`를 냈다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 13개
     - Paths 22개 승인
     - 통과한 시험 659개
     - 14:54:05~14:56:18(134초), 최소 여유 commit 9.9 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
2. **바뀐 경로**: 22개(+2771 −10)
   - 새 `crates/hbs_shell/**`
   - `crates/hbstudio`의 `main.rs`, `NOTICE.md`, 매니페스트, 새 시험 `tests/region_focus.rs`
   - `crates/hbs_ui`의 `focus.rs`, `lib.rs`, `NOTICE.md`
   - 접점 3·4 문서
   - 루트 members 한 줄, lock 10줄(새 외부 패키지 없음)
   - 모두 v2의 수정 가능 경로 안이다.

## 물은 것

1. **키트 쪽은 더하기뿐인가: 그렇다.**
   - `focus.rs`의 변경은 머리 주석 두 줄, import 확장, 새 `FocusRegion`(구조체와 `new`, `focus_handle`, `element`)뿐이다.
   - `focus_handle`, `focus_scope`, `restore_hidden_focus`의 본문과 서명은 바뀌지 않았다.
   - `lib.rs`는 재내보내기에 `FocusRegion` 하나를 더했다. `NOTICE.md`는 출처 행 하나를 더했다.
   - 다른 키트 파일과 T054의 시험은 건드리지 않았다. 기존 28개와 견본 1개가 그대로 통과한다.
   - 접점 3 문서에는 끝에 "T055 추가" 절만 더했다.
2. **입력 처리가 키트에 남는가: 그렇다**(`interfaces.md` 4.3).
   - Tab/Shift+Tab의 처리기는 `FocusRegion::element`의 `on_key_down` 하나다. 그 안에서 앞뒤 경계 handle로 순환하고 전파를 멈춘다.
   - `hbs_shell`에는 `"tab"` 키 처리, `focus_next`/`focus_prev` 호출, `on_key_down`이 없다.
   - 셸이 키로 하는 일은 고정 키맵의 action 셋(`ctrl-alt-right/left`, `ctrl-alt-m`)과 그 `on_action`뿐이다. 이것은 셸의 일(4.4의 키맵)이다.
   - 셸은 상태 줄 항목의 순서를 위해 `tab_index`/`tab_group` 속성을 직접 쓴다(`shell.rs`의 상태 항목 감싸기). 처리기가 아니라 순서 속성이다(관찰 1).
3. **셸이 `hbs_ui`에만 의존하는가: 그렇다.**
   - 일반 의존은 gpui와 `hbs_ui`, dev 의존은 gpui `test-support`뿐이다.
   - 원문의 `use`에 다른 `hbs_*`가 없다. gate의 구조 검사(R1·R2, 의존 방향)가 통과했다.
   - 셸 원문과 접점 4 문서에서 도메인 낱말(TC, 슬롯, 명령, hilbench, 검사, 실행, 대역, 에이전트와 그 영어) 검색 결과는 0건이다.

## 지시서의 요구(요점)

- **기준 5**
  - 1,440개 조합에서 겹침·음수·최소 크기 위반 없음, 또는 "창이 너무 작음"
  - 우측 → 좌측 순서의 숨김(변이 S2로 확인)
  - 중앙 최소가 안 들어가면 "창이 너무 작음"
- **기준 11**
  - 키맵은 `KEYMAP` 한 곳이다.
  - `RESERVED_KEYS`(F5/F6/F9/F10/F11)를 묶으면 실패하는 시험이 있다(변이 S1).
- **기준 12**: 영역 안 순환, 영역 이동, 숨김 복귀(변이 K1·K2·S5)
- **기준 13**
  - 판 1, 모르는 판의 거절(변이 S3)
  - 거절된 값은 호출자에게 돌아간다.
  - 화면 밖 창은 첫 화면의 가운데로 옮기고, 요청값과 적용값을 함께 알린다(변이 S4).
- **기준 15**: `hbstudio`는 기본 system/16/15, 키맵 설치, 메뉴 "종료" 등록, 셸 조립뿐이다. T049의 두 시험이 통과한다.

## 변이 시험

`cargo test -p hbs_ui -p hbs_shell -p hbstudio -j 4 --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(PowerShell 도구 직접, 14:56:36~14:57:58). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| K1 | `FocusRegion`이 경계에서 되감지 않음 | 잡힘: `tab_wraps…`, `shift_tab_wraps…`, `dynamic_and_empty_regions…` |
| K2 | `FocusRegion`이 Tab 전파를 멈추지 않음 | 잡힘: 위 셋과 셸 시험 둘 |
| S1 | 메뉴 키를 F10으로 | 잡힘: `fixed_keymap_cannot_bind_reserved_keys`, `reserved_keys_menu_and_empty_state_are_real_events` |
| S2 | 좌측을 먼저 숨김 | 잡힘: `compression_hides_right_before_left…`, 셸 시험 |
| S3 | 모르는 판도 받음 | 잡힘: `restore_roundtrip_rejects_bad_values…`, `rejected_state_stays_available…` |
| S4 | 화면 밖 창을 옮기지 않음 | 잡힘: `restore_roundtrip_rejects_bad_values_and_recovers_offscreen_placement` |
| S5 | 숨는 영역의 포커스를 복구하지 않음 | 잡힘: `region_keys_recover_hidden_focus_and_reveal_status_items` |

## 결함

없음.

## 관찰

1. **상태 줄 항목의 순서는 셸이 gpui 속성으로 직접 정한다.**
   - 각 등록 항목을 `tab_index(6 + i)`·`tab_stop(false)`·`tab_group()`으로 감싼다. 상태 줄 전체는 `FocusRegion`이다.
   - Tab 처리기가 아니므로 결정 1을 어기지 않는다. 다만 다음 셸 작업이 이런 속성을 늘린다면 키트로 올리는 것이 맞다.
2. **`FocusRegion`의 시험이 `hbs_ui`가 아니라 `crates/hbstudio/tests/region_focus.rs`에 있다.**
   - gate는 워크스페이스 전체를 돌리므로 회귀는 잡힌다(변이 K1·K2).
   - 그러나 `cargo test -p hbs_ui`만 돌리면 잡히지 않는다. T058(같은 `hbs_ui`)의 개발자가 그 패키지만 돌려 확인하면 놓칠 수 있다.
3. **점검표의 여는 명령이 상대 경로다**(`& .\target\debug\hbstudio.exe`).
   - 사용자는 `D:\hbstudio-wt\dev-a`에서 열어야 한다. 넘길 때 절대 경로로 적는 것이 좋겠다.
   - 그 파일은 debug 빌드라 콘솔 창이 함께 뜬다(T049의 subsystem 속성은 release에만 걸린다). 점검 항목에 그 점을 적어 두면 사용자가 결함으로 보지 않는다.
4. 지금 앱의 글꼴은 16으로 고정이다. 그래서 UI 12/24의 실제 모양 점검은 설정 작업 뒤로 미뤘다(보고서). 창 없는 시험은 세 글꼴에서 경계를 확인한다.
5. T058이 같은 `crates/hbs_ui/src/focus.rs`·`lib.rs`를 바꾸면 rebase가 필요하다(매니저 안내대로).
