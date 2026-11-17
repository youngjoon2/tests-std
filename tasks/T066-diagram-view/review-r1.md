# T066 r1 리뷰
- task: T066-diagram-view | round: 1 | reviewed_commit: 0d8741cfe953e37ebf6891e9fa477c37c0f54a47
- main_at_review: 1814c5504f0b5895991b81aa6cf1180c3225650e | merge_tree: 2160cb3697c21c2a65cad6f335f37572d3a1d5bd
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-3(review worktree `D:\hbstudio-wt\review-3`). 지시서 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

### 시험 병합과 gate (reviewer.md 3절)

| 단계 | 결과 |
|---|---|
| 0 | review worktree 깨끗함 |
| 1~2 | main = `1814c5504f0b5895991b81aa6cf1180c3225650e`(기준 3100ed9 뒤에 문서 커밋 하나). detached로 섰다 |
| 3 | `git merge --no-ff --no-edit 0d8741c…` 충돌 없음. 11개 파일, 3094줄 추가 |
| 4 | merge_tree `2160cb3697c21c2a65cad6f335f37572d3a1d5bd` |
| 5 | main의 gate 사본(`D:\hbstudio\tools\gate.ps1`, `-ChangeBase` 위 main 전체 해시)으로 시험 병합 트리를 검사. **PASS**. PowerShell 도구에서 직접 돌렸다(Git Bash 아님). gate 안의 cargo는 `-j 4` |
| 6 | `git diff 1814c55...0d8741c`를 처음부터 끝까지 읽음. 바뀐 경로 11개가 모두 수정 가능 경로 안: `crates/hbs_view_diagram/**` 9개, `Cargo.toml`(members 한 줄), `Cargo.lock`(새 패키지 항목 13줄. 새 외부 패키지 없음) |
| 7 | 문서에서 뽑은 입력으로 찔러 봄(아래) |

- 처음 gate 시도는 `ops\env.ps1`에서 멈췄다(review-3에 rustup override가 없었음). 매니저가 override를 넣은 뒤 다시 돌렸다. 그 전에 cargo는 실행하지 않았다.
- 백업 권한 맥락의 재실행(reviewer.md 3절)은 하지 않았다. 제품 코드에 파일 IO가 없고, 시험만 `target\` 아래 CSV를 쓰고 지운다.

### 구현을 읽기 전에 문서에서 계산한 기대값

| 입력 | 문서가 말하는 결과 | 근거 |
|---|---|---|
| 한 슬롯에 Action 100·300 + Expect 1000 | 공유 관측 300 ms. 1300이나 1400이 아님. 결정 행은 300의 행 | 문서 03 §1 L14·L19·L20 |
| Expect만 있는 슬롯 | 가장 긴 Expect WindowTime | 문서 03 §1 L15 |
| Action+Expect이고 cycle 0 (Action WT 0, Expect WT 900 포함) | 최소 5 ms. Action이 있으면 Expect WT는 구간을 늘리지 않음 | 문서 03 §1 L16·L19 |
| Action만, cycle 0 | 추가 공유 대기 없음, inline 동작 수행. "0 ms"로 쓰지 않음 | 문서 03 §1 L17, §3 L47 |
| Wait waitTime=50, WT=100 | 직접 대기 50과 cycle 100이 따로. 더하지 않음 | 문서 03 §3 L44·L45 |
| Wait waitTime=100, WT=0 | 직접 대기 100. 슬롯을 0 ms 소요로 보이지 않음 | 문서 03 §3 L46·L47 |
| Wait에 waitTime 없음 | 직접 대기값은 CSV WindowTime | 문서 03 §3 L43 |
| 명시 waitTime 빈 값·비수치·0 이하 | build 오류. Studio에서는 미확정과 이유 | 문서 03 §3 L48 |
| 조건 대기 | 최대 timeout과 실제 충족 시점을 구분 | 문서 03 §3 L49 |
| 이름이 Wait인 행 | 이름만으로 Wait 규칙을 적용하지 않음 | 문서 03 §3 L51 |
| 수신 / 상태 확보 / 저장 결과 | 구간 / 끝 부근 지점 / 데이터 연결. 저장 결과를 수신 구간으로 그리지 않음 | 문서 03 §2 L36, §4 L55·L57·L59 |
| 판정 | 증거 확보와 PASS/FAIL 계산은 다른 시점일 수 있음 | 문서 03 §4 L58 |
| 순서 | TC# 오름차순 → Sequence 오름차순, 슬롯 안 Action은 파일 순서 | 문서 03 §1 L8·L9 |
| 합계 | 계획 합계를 실제 전체 시간이나 프레임 수로 보이지 않음 | 문서 03 §5 L73 |
| 문서 02 §1 예시(SendCanMsgOnce 300 + ExpectCanRx 0) | 같은 300 ms 관측 구간 | 문서 02 §1 L10·L11·L24 |
| 문서 02 §3 예시 | 첫 슬롯 최소 5 ms, 둘째 슬롯 Wait 100/0은 직접 대기 100 | 문서 02 §3 L52~L58 |

구현과 시험의 기대값이 위와 모두 맞는다(`tests.rs`의 `four_observation_rules_…`, `direct_wait_blocks_…`, `three_evidence_shapes_…`, 예제 시험).

### 찔러 본 입력(리뷰어 시험, 끝나고 지움)

review worktree의 `crates/hbs_view_diagram/tests/`에 통합 시험 하나를 잠시 두고 `cargo test --locked -j 4 -p hbs_view_diagram --test <이름> -- --nocapture`로 돌렸다. 모두 통과했다. 그 뒤 파일과 폴더를 지웠고 `git status --porcelain`이 비었다. 가짜 명령 지식은 시험 안에서만 만들었다(HC-154·HC-159·HC-190 미검증 근거).

| # | 입력 | 기대(위 표) | 관찰 |
|---|---|---|---|
| P1 | 문서 02 §1 예시 두 행(Action 300, 수신 Expect 0) | 슬롯 300 ms, Expect 수신 0~300 | "계획 공유 관측 300 ms · Action 최댓값 · 결정 줄 2", `Reception { 0, 300 }` |
| P2 | 문서 02 §3 예시 세 행(상태 확보 Expect) | 슬롯 1은 5 ms, 슬롯 2는 "0 ms"가 아님, 직접 대기 100 | 슬롯 1 "계획 공유 관측 5 ms · 최소 관측", Expect `NearEnd { window_end: 5 }`. 슬롯 2 "추가 공유 대기 없음(inline 동작은 수행)", Wait `DirectWait { 100, waitTime }` |
| P3 | `1,1,Wait,waitTime=100,0,` 이고 명령 지식의 Wait에 분류가 없음 | 이름으로 Wait로 보지 않음 | 미확정 행, 도형 없음, "분류 제공 안 됨" |
| P4 | Action 300 + 저장 결과 Expect | 데이터 연결, 수신 구간이 아님 | `StoredConnection`, "시각 없음 · 다른 끝 미정 · 판정 시점 미정" |
| P5 | TC#가 `x`인 행, Sequence가 `-`인 행, Params·WindowTime·Description이 `-`인 행 | 자리 못 정한 행은 원인과 함께, 축·도형 없음 | 두 행 Unplaced, 원인("십진 정수 표기 아님", "dash 의미 미확정"), 축·도형 없음. 영향받은 슬롯 관측은 미확정과 이유. TC 머리에 "순서가 불완전함" |
| 공통 | 위 다섯 입력의 모든 생성 문구(제목, 주석, 축, 도형 라벨) | ms가 있는 문구에는 "계획". 합계·전체 실행·프레임 수·PASS·FAIL이 없음 | 모두 만족 |

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | 일반 의존: gpui, hbs_ui, hbs_project, hbs_doc, hbs_plan, hbs_catalog. dev: gpui(test-support), gpui_platform. gate 구조 검사 PASS. 보고서에 `cargo tree` 출력 있음 |
| 2 | 확인됨 | diff에 다른 뷰, IO 계층, `hbs_project`, `hbstudio` 변경 없음. 제품 코드(`src/{panel,prepared,drawing,labels,lib}.rs`)에 `std::fs`, 프로세스, 환경 변수, 네트워크 없음(grep). 예제의 `Command::new`는 hbs_catalog의 명령 기록이다 |
| 3 | 확인됨 | `numeric_slot_order_nonadjacent_actions_and_both_gap_scopes`. P5 |
| 4 | 확인됨 | `four_observation_rules_tied_winners_and_unknowns`(300과 동률 결정 줄 3·4, 40, 5, zero-cycle 문구, 미확정). zero-cycle 슬롯에 "0 ms" 없음을 단정함 |
| 5 | 확인됨 | `direct_wait_blocks_conditional_dashes_and_invalid_inputs_remain_separate`(50/100의 블록과 공유 100, 100/0의 블록, 빈 값·비수치·0·음수의 미확정, 조건 250과 "더 짧을 수 있음", 빈 상한의 이유, 대기 성격 미제공 7행). 100/0 슬롯 머리에 "0 ms"가 없음은 리뷰어 P2로 확인(경미 F2) |
| 6 | 확인됨 | `actual_paint_records_shapes_axes_source_and_exact_text`: 그린 Action 행에 축이 없고 주석에 ms가 없다 |
| 7 | 확인됨 | `three_evidence_shapes_…`와 paint 시험: 세 모양이 서로 다른 값(구간·지점·연결)이고 `drawing.rs::symbol`의 모양도 다르다. 미제공·Other·관측 미확정은 도형 없이 이유. 판정 완료 문구 없음 |
| 8 | 확인됨 | 패널 머리 "계획(Studio 계산)". 생성 문구의 ms에 "계획"(시험 + P1~P5). 합계·전체 시간 문구 없음 |
| 9 | 확인됨 | `absent_and_empty_catalogs_are_distinct_and_names_are_never_guessed`: 두 문구가 다르고 분류는 모두 미확정 |
| 10 | 확인됨 | `first_result_edit_and_catalog_staleness_block_selection_until_new_display`: 첫 결과 전 Calculating, 편집 게시 사건 안에서 Stale과 선택 불변, 새 값 450, 새 catalog Arc의 낡음. sleep 없음(문서 사건 구독과 `run_until_parked`) |
| 11 | 확인됨 | `shared_row_slot_tc_selection_external_highlight_missing_and_document_release`(Row·Slot·TestCase와 현재 stamp, 밖에서 고른 행의 강조와 보이는 범위, 행 삭제 뒤 Missing에서 강조 없음). 자세한 사실의 근거는 `exact_decoded_cells_…`(분류·WindowTime·대기 성격·증거 종류·규칙·HC ID) |
| 12 | 확인됨 | `ten_thousand_rows_…`: 20,001 표시행에서 처음·가운데·끝 모두 생성 40 미만 |
| 13 | 확인됨 | 코드: `panel.rs`의 `prepare`가 `prepare_analysis`를 background executor에서 돌린다. `render`는 고정 개수의 상태 문구와 두 목록 엔터티만 만든다. 목록 콜백은 준비된 행 하나만 쓴다. render 안에 해석·정렬·문서 순회·IO가 없다 |
| 14 | 확인됨 | `exact_decoded_cells_…`(둘레 공백, 한글, 인용 값이 그대로), `long_exact_description_has_a_tooltip_…`(툴팁, 글꼴 극값에서 행 높이) |
| 15 | 확인됨 | `keys_jump_…`: 바인딩은 `HbsDiagram`·`HbsDiagramList` 문맥. 시험 앱에서 `install_text_input_keymap` 앞에 등록하고 그 초기화가 성공한다(문맥 없는 바인딩이 있으면 실패하는 함수다). F 키·셸 Ctrl-Alt 키 없음. 슬롯·TC 넘김, 상세 열고 닫기, 버튼 Enter |
| 16 | 일부 확인 | 예제의 dev 빌드와 창 없는 시험(`fake_title_and_both_document_examples_are_drawn`, 제목과 패널 머리의 가짜 표시)은 gate에서 통과. 예제에 파일 IO 없음(코드). **release 빌드는 리뷰어가 다시 하지 않았다**(메모리 여유 때문. 보고서는 dev-b worktree에서 PASS라고 적었다) |
| 17 | 확인됨 | 보고서의 점검표 8항목. 아래 "확인하지 못한 것"의 시간 추정 참고 |
| 18 | 확인됨 | 시험 13개 + 예제 1개, 시간, gate 시간, API 출처(NOTICE.md와 파일 머리 주석, Apache-2.0)가 보고서에 있다 |
| 19 | 확인됨 | 시험 병합 트리에서 main의 gate PASS. 변경 11개 경로 모두 허용 |

정직성과 규칙 점검(reviewer.md 4절)
- 정직성: 분류·증거·대기를 이름이나 Params에서 추론하는 코드가 없다. 모두 `Analysis`의 Fact를 읽는다(P3). 미확정은 이유와 함께 보이고 0이 되지 않는다. 계획·live·실측: live와 실측 표시가 아예 없고, 모든 시간이 "계획"이다(DIAG-6). 가짜 지식은 시험과 예제에만 있고 "가짜 명령 지식 — 개발용 견본"이 늘 보인다.
- fallback: `unwrap_or_default`는 낡음 문구의 revision 표시(`panel.rs:508`)에만 있다. Stale은 bound가 있을 때만 생기므로 실제로는 비지 않는다. 사용자 데이터를 기본값으로 바꾸는 곳은 없다.
- 계층: 뷰는 다른 뷰나 IO 계층을 참조하지 않는다. 의존 방향은 gate PASS.
- 테스트 밖 `unwrap`·`expect`·`dbg!`·`todo!` 없음. `#[allow]` 두 곳은 시험 모듈과 예제 시험이며 이유가 적혀 있다. `#[ignore]` 없음.
- TS-12: 시험 폴더는 `target\` 아래 `t066-diagram-<pid>-<n>`이고, `create_dir` 원자성과 충돌 시 다음 번호로 다른 폴더와 겹치지 않는다. 성공하면 지운다. gate와 리뷰어 시험 뒤 `target\`에 남은 `t066-*` 폴더 없음.
- 의존·라이선스: 새 외부 패키지 없음. licenses ok, sources ok. GPL 코드 흔적 없음.
- 보호 경로: `Cargo.toml` members 한 줄, `Cargo.lock` 새 항목, 새 매니페스트. 모두 지시서가 허용했다. 소스 LF(gate format 단계).
- fixture의 private 값: 가짜 명령 이름과 문서 예시값(network=A, id=0x123)뿐.

## 결함

F1 [경미] `crates/hbs_view_diagram/src/labels.rs:101`(그리고 `:86`, `:119`), `prepared.rs:430`, `panel.rs:507`. 지시서 매니저 결정 5("이유와 규칙의 한국어 문구 표는 이 뷰의 상수다").
   실패 방식: 사용자에게 보이는 문구 몇 곳이 Rust의 Debug 출력이다.
   - 전체 범위의 자리 못 정한 행이 있는 파일(예: TC# 칸이 `x`인 행)에서 슬롯 머리가 "공유 관측: 미확정 — 자리 못 정한 행의 영향(AllTestCases); 미배치 행 참조"로 보인다. TC 범위면 "(TestCase(1))"이다(리뷰어 P5의 출력).
   - 같은 꼴: 명령 후보 목록(`{candidates:?}`), 슬롯 키(`{key:?}`), 자세한 사실의 분류 값(`Action`/`Expect`/`Wait`), 낡음 표시의 기준 revision(`{:?}`).
   - 기대: 나머지 이유 표처럼 한국어 문구(예: 전체 TC 범위 / TC 1)로 보인다.
   - 동작과 정직성에는 영향이 없다. 뜻은 읽힌다.

F2 [경미] `crates/hbs_view_diagram/src/tests.rs:189-195`. 수용 기준 5("waitTime=100, WindowTime=0 → 직접 대기 100 ms. '0ms 소요'가 없다"), TS-1.
   실패 방식: 이 시험은 그 행의 도형(직접 대기 100)만 단정한다. 그 슬롯 머리에 "0 ms"가 없다는 것은 단정하지 않는다.
   - 지금 동작은 맞다: hbs_plan이 이 슬롯에 `ActionOnlyZero`를 주고 뷰가 그것을 "추가 공유 대기 없음"으로 쓴다(리뷰어 P2. 접점 6 문서 6절).
   - 뷰는 `Rule::ActionOnlyZero`일 때만 "0 ms"를 피한다(`prepared.rs:314-318`). 단일 Wait의 0 cycle이 다른 규칙으로 오면 머리가 "계획 공유 관측 0 ms"가 되는데, 이 패키지의 시험은 그것을 잡지 못한다.
   - Action-only 쪽은 `four_observation_rules_…`가 "0 ms" 없음을 단정해 잡는다.

## 이전 결함의 상태

1회차라 없음.

## 지시서의 문제

- 결정 6의 "대기 성격이 미제공인 행의 수"는 분류와 무관하게 센다. 구현(`prepared.rs:251-255`)은 그 문장 그대로 모든 행을 센다. 대기 성격은 분류와 독립된 공급 사실이다(접점 6 문서 6.1). 그래서 명령 지식이 대기 명령에만 대기 성격을 주면, Action·Expect 행도 "조건 대기인지 모름"의 수에 든다. 시험의 가짜 지식에서는 7행이다. 개발자의 결함이 아니다. 이 수가 무엇을 세야 하는지는 다음 다이어그램 작업 때 정하면 된다.

관찰(결함 아님. 다음 작업이나 사용자 점검에서 볼 것)
- O1 저장 결과와 증거 종류를 모르는 Expect 행에도 슬롯 상대 축 "계획 0 ms ─ 계획 N ms"가 가는 선과 함께 그려진다(`drawing.rs:124-153`). 결정 7은 Expect 한 줄마다 축을 그리라고 했으니 지시서대로다. 저장 결과 행은 축 옆에 □─? 연결이 따로 그려진다. 그 행이 화면에서 수신 구간처럼 읽히지 않는지(문서 03 §4 L59)를 사용자 점검표 3번에서 함께 보면 좋다.
- O2 공유 선택이 이 문서의 것이고 Present이면, 문서나 파생 모델이 알릴 때마다 목록 커서가 공유 선택의 행으로 다시 간다(`panel.rs:634-645`가 `refresh`에서 불린다). 사용자가 방향키로 커서만 옮겨 둔 상태에서 다른 패널의 편집이 게시되면 커서가 되돌아간다. 앱에 잇는 작업에서 볼 것이다.
- O3 zero-cycle 슬롯 머리에 같은 문구가 두 번 나온다: "추가 공유 대기 없음(inline 동작은 수행) · zero-cycle: 추가 공유 대기 없음(inline 동작은 수행)"(`prepared.rs:314-321`과 `labels.rs:15`).
- O4 보고서의 "사용자 지시"에는 매니저의 배분 한 줄이 인용되어 있다. 사용자가 창에 입력한 지시가 아니다(`AGENTS.md` 0절).

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 창의 그리기: 세 증거 모양의 구분, 글리프(◇, □, ?), 높은 DPI, 좁은 창, 포커스 테두리, 툴팁 위치 | 창 없는 시험과 그리기 기록으로만 봤다. 견본은 띄우지 않았다(`AGENTS.md` 3절). 사용자 확인 필요 |
| 사용자 점검표의 시간 | 8항목이다. 1~6과 8은 10분 안팎이다. 7(높은 DPI, 좁은 창)은 배율을 바꾸거나 다른 화면으로 옮기면 몇 분 더 든다. 지시서의 상한 15분 안이다. 견본에는 낡음·공유 선택이 없다고 점검표 8번이 밝히고 있다 |
| 견본의 release 빌드와 exe | 리뷰어가 다시 빌드하지 않았다. 사용자 확인에 쓸 exe는 따로 빌드해야 한다(보고서의 경로는 dev-b worktree다) |
| 실제 hilbench의 명령 지식: 분류, 증거 종류, 대기 성격, 조건 대기 키 | 이 PC에 없다. 시험과 견본은 가짜 지식(HC-154·HC-190·HC-213 미검증)으로만 그렸다. 연동 미검증 |
| 성능 목표(1만 행의 준비 시간, 프레임) | 재지 않았다. 확인한 것은 만들어진 행 수가 보이는 범위에 비례한다는 것뿐이다 |
| 문서가 정의하지 않은 것: "유효 Action 시간", 조건 대기의 cycle 기여, 판정 시점 | 기대값을 만들지 않았다. 구현이 미확정·미정으로 보이는 것만 확인했다 |
| 계획 재생, 지속 자원 트랙, 앱 등록 | 이번 범위 밖(결정 1) |

## gate 출력

시험 병합 트리에서 main의 사본을 돌렸다. 아래는 단계의 머리, 이 패키지의 시험, 마지막 요약부를 그대로 옮긴 것이다. 전체 로그(1906줄)는 review worktree의 `target\t066-r1-gate.log`에 있다. 그 로그에서 `test result: ok`는 87번이고 `FAILED`는 0번이다.

```text
[gate] START inputs
> git merge-base --is-ancestor 3100ed9ae874a820165c900276059a113f4fb985 HEAD
> git merge-base --is-ancestor 1814c5504f0b5895991b81aa6cf1180c3225650e HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T066-diagram-view\brief.md; change-base=1814c5504f0b5895991b81aa6cf1180c3225650e
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-3
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked -j 4 --target-dir D:\hbstudio-wt\review-3\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 12s
[gate] START tests
> cargo test --workspace --all-features --locked -j 4 --target-dir D:\hbstudio-wt\review-3\target
...
     Running unittests src\lib.rs (target\debug\deps\hbs_view_diagram-9509f3fdfec6d36f.exe)

running 13 tests
test tests::exact_decoded_cells_raw_source_and_detailed_provenance_are_retained ... ok
test tests::absent_and_empty_catalogs_are_distinct_and_names_are_never_guessed ... ok
test tests::four_observation_rules_tied_winners_and_unknowns ... ok
test tests::numeric_slot_order_nonadjacent_actions_and_both_gap_scopes ... ok
test tests::three_evidence_shapes_have_no_judgment_or_invented_capture_timestamp ... ok
test tests::direct_wait_blocks_conditional_dashes_and_invalid_inputs_remain_separate ... ok
test tests::actual_paint_records_shapes_axes_source_and_exact_text ... ok
test tests::long_exact_description_has_a_tooltip_and_font_extremes_keep_rows_bounded ... ok
test tests::project_close_releases_document_and_reload_never_reuses_another_editors_cursor ... ok
test tests::first_result_edit_and_catalog_staleness_block_selection_until_new_display ... ok
test tests::keys_jump_headings_and_details_use_region_focus_without_reserved_keys ... ok
test tests::shared_row_slot_tc_selection_external_highlight_missing_and_document_release ... ok
test tests::ten_thousand_rows_construct_only_visible_range_at_start_middle_and_end ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.60s

     Running unittests examples\diagram.rs (target\debug\examples\diagram-85f8e9fca2f7520e.exe)

running 1 test
test tests::fake_title_and_both_document_examples_are_drawn ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
...
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 14 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-3\Cargo.toml --metadata-path D:\hbstudio-wt\review-3\target\gate-dependencies-8ae45c36185a4f17b555b8c225285bc4.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-3`, `gate exit=0`.
