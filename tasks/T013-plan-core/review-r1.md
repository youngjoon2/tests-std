# T013 r1 리뷰
- task: T013-plan-core | round: 1 | reviewed_commit: d0f556e6c8a63033aa45fe2076cbae9cfb5711fb
- main_at_review: c0dd96c08f2f3505fcf10c08992a11fa2230f224 | merge_tree: ca6e52b455604773b8b3a43ff8b71498c020edcf | conflict: 없음
- gate_on_merge: PASS | verdict: PASS (결함 1건 [경미])
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`. 지시서 초안은 reviewer-hbstudio-1이 썼다)

## 수행한 검증

1. **문서에서 먼저 계산한 기대값.** 구현을 읽기 전에 지시서, 문서 03 §1·§3, 문서 02 §1·§3, 가정 대장의 해당 행만 보고 계산했다.

   | 입력 | 기대 | 근거 |
   |---|---|---|
   | 슬롯 순서 | TC# 오름차순, 그 안에서 Sequence 오름차순. 슬롯 안은 파일 순서. 떨어진 행도 한 슬롯 | 문서 03 §1 L8~L9, HC-040·041·149 |
   | Action 100/300 + Expect 1000 | 300ms, "Action 있음" 규칙. 정한 행은 300인 Action 행. 1400이 아니다 | L14, L19~L20, HC-043·047·151 |
   | Expect만 | 가장 긴 Expect WindowTime. 동률이면 그 행들 모두 | L15, HC-044 |
   | Action+Expect, Action 최댓값 0 | 5ms. Expect WindowTime이 길어도 5ms(HC-152). 5ms보다 길어지는 경우는 계산하지 않는다 | L16, HC-045·152 |
   | Action만, 최댓값 0 | 추가 공유 대기 없음(0) | L17, HC-046 |
   | 문서 02 §3 첫 슬롯(SetContextValue 0, ExpectContextValue 0. 분류는 명령 지식이 줄 때) | 5ms | 문서 02 §3 L52~L53, L57 |
   | `waitTime=50, WindowTime=100` | 직접 대기 50ms. CSV cycle 100ms | 문서 03 §3 L43~L45, HC-052~054 |
   | `waitTime=100, WindowTime=0` / 문서 02 §3 L54 | 직접 대기 100ms. cycle 0이지만 0ms 소요로 보이지 않는다 | L46~L47, HC-055 |
   | waitTime 빈 값, `0`, 숫자가 아님, 키 대소문자 후보 | 직접 대기 미확정. WindowTime으로 대신하지 않는다 | L48, HC-189, `hbs_doc.md` 2절 |
   | waitTime 없음 | 직접 대기 = CSV WindowTime. cycle 합성은 미정이라 미확정 | L43, HC-153 미정 |
   | 같은 슬롯에 Wait와 다른 행 | 공유 cycle 미확정 | HC-153 미정, Q-25 |
   | 빈 WindowTime / `-` / 숫자 | 0과 HC-020 / 0과 HC-148·020 / HC-187 | 문서 02 §1 L20 |
   | legacy `Timeout` 헤더 | 모든 슬롯 관측 미확정 | HC-147, 매니저 결정 4 |

   기준 테스트의 기대값은 모두 위와 같다(수용 기준 대조 7, 11).
2. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `c0dd96c08f2f3505fcf10c08992a11fa2230f224`. 매니저가 T012 병합 뒤 알린 값과 같다.
   - 기준 확인: `merge-base --is-ancestor 2a7e42c d0f556e` → 참.
   - 2~4단계: `switch --detach c0dd96c` → `merge --no-ff --no-edit d0f556e` 충돌 없음. 시험 병합 커밋은 `16d60c82d3817ebdb9c83fb98fa7aabfe4205d28`, `HEAD^{tree}`는 `ca6e52b455604773b8b3a43ff8b71498c020edcf`이다.
   - 5단계: 여유 commit 14.2 GiB를 확인했다. 같은 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 실행하고, 이어서 main의 `tools\gate.ps1 -Tree $wt -Brief …\T013-plan-core\brief.md -ChangeBase c0dd96c…`를 돌렸다 → PASS(아래 "gate 출력").
   - 6단계: `git diff --stat c0dd96c...d0f556e` → 10개 파일이다. 모두 `crates/hbs_plan/**`와 `docs/interfaces/hbs_plan.md`다.
     - `Cargo.toml`과 `Cargo.lock`은 바뀌지 않았다.
     - 기준(2a7e42c)부터 main까지 `crates/hbs_plan`과 `docs/interfaces/hbs_plan.md`를 고친 커밋은 없다.
     - gate의 Paths도 "10 changed paths authorized"다.
3. **코드 읽기** (`src/calculate.rs`, `row.rs`, `window.rs`, `model.rs`, `lib.rs` 전체)
   - **분류.**
     - 분류는 `Catalog::lookup`의 결과와 `Command::kind`에서만 온다(`row.rs:37~89`).
     - 이름, 접두사, alias, lifecycle, effect, KB 본문을 읽는 곳이 없다.
     - `CommandKind::Other`는 원문 문자열과 함께 미확정이 된다. 매칭 정책, 이름, alias, 분류의 근거(`Evidence`)는 모두 `Basis::catalog_evidence`에 담긴다. 그 근거가 슬롯의 `action_order`와 `observation`으로 합쳐진다.
   - **제품 코드의 문자열.**
     - 문자열 리터럴은 Params 키 `"waitTime"`(`row.rs:125`, 문서 03 §3 L43의 키), HC ID, 문서 참조뿐이다. 명령 이름은 없다.
     - release `libhbs_plan-*.rlib`(501,336 B)를 검색했다. `SetContextValue`, `ExpectContextValue`, `FakeAction`, `FakeExpect`, `WaitForCanSleep`, `FAKE-RUNNER`는 0건이다.
     - `WaitTime`은 10건이고 모두 `Reason`의 variant 이름(`EmptyWaitTime` 등 다섯 개 × 2)이다.
   - **미확정은 값이다.**
     - 슬롯 관측은 분류, WindowTime, 직접 대기, 소속, legacy 가운데 하나라도 이유가 있으면 계산하지 않는다(`window.rs:89~93`).
     - 이유가 없을 때만 `observation()`이 최댓값을 고른다. 0이나 기본 분류로 채우는 길은 없다.
     - `PlannedMillis(0)`은 두 곳뿐이다. 빈 셀과 `-`(HC-020, `row.rs:99~105`)와 Action-only cycle 0 규칙이다.
     - 후보가 없는 경우는 지금 도달할 수 없다. 그래도 미확정을 돌려준다.
   - **소속.**
     - 번호를 읽지 못한 행은 모두 `order.gaps`에 남는다.
     - TC만 읽혔으면 그 TC의 슬롯, TC도 못 읽었으면 모든 슬롯의 `action_order`와 `observation`이 `UnplacedRows`로 미확정이다(`calculate.rs:39~49`, `window.rs:17~22`).
   - **Wait.**
     - 직접 대기는 명령 지식이 Wait로 분류한 행에만 있다.
     - waitTime이 하나만 있으면 HC-189로 읽는다. ASCII 숫자만이고, 0이면 미확정이다. 없으면 WindowTime 사실을 그대로 쓴다. 대소문자 후보, 중복, 표기 미확정은 각각 미확정이다(`row.rs:116~179`).
     - 공유 cycle은 슬롯에 행이 하나뿐이고 그것이 Wait이며 waitTime이 명시된 양수일 때만 계산한다(`window.rs:65~88`). 그때도 행의 WindowTime을 Action처럼 다룰 뿐이다(HC-153). 직접 대기와 더하지 않고, 남은 창이나 끝나는 시점을 계산하지 않는다.
   - **시간.** 결과의 시간은 `PlannedMillis`뿐이고 `Plan::source`는 `TimeSource::StudioPlan` 하나다. 실측, live 위치, 합계 자리가 없다.
   - **입력 식별.** `Plan::inputs`가 문서 원문 전체와 명령 지식(버전과 명령 레코드 전체)을 소유한다(`calculate.rs:86~94`).
4. **`hbs_doc`과 `hbs_catalog`의 확정 표면.** diff에 두 크레이트의 파일이 없다. `cargo tree --locked -p hbs_plan -e normal`의 출력은 `hbs_catalog`와 `hbs_doc` 두 줄뿐이다.
5. **legacy 헤더 확인.** 시험 병합 트리에 임시 시험 파일(`tests/zz_review_probe.rs`)을 만들어 한 번 돌리고 지웠다.
   - legacy 문서에서 Timeout 셀이 빈 값, `-`, `100`인 행은 hbs_doc이 모두 `Unresolved(LegacyTimeoutMeaning)`으로 읽는다. 행의 `window`와, waitTime이 없는 Wait의 직접 대기도 미확정이다. 모든 슬롯 관측도 미확정이다.
   - 설명 문서 6절의 "WindowTime fallback은 legacy 의미 미확정을 그대로 따른다"와 맞는다.
6. **변이 시험.** 시험 병합 트리에서 하나씩 바꿨다. 매번 `cargo test --locked -p hbs_plan --no-fail-fast`를 돌리고 `git checkout`으로 되돌렸다. 변이마다 여유 commit을 확인했고 13.3~13.8 GiB였다. 이 크레이트만 빌드했다.

   | 변이 | 바꾼 것 | 결과 |
   |---|---|---|
   | sum_actions | 최댓값 대신 합 | 잡힘: contract 3개 |
   | expect_extends_action | Action 슬롯에서 Expect도 후보 | 잡힘: contract 2개, properties 1개 |
   | no_five_ms | Action+Expect cycle 0이 0ms | 잡힘: contract 2개, properties 1개 |
   | ignore_issues | 행 단위 미확정을 빼고 나머지로 계산 | 잡힘: `every_unreadable_window_or_classification_blocks_its_shared_window` |
   | no_unplaced_propagation | 소속 미확정을 슬롯에 전파하지 않음 | 잡힘: contract 2개 |
   | absent_wait_supported | waitTime 없는 단일 Wait도 cycle 계산 | 잡힘: `absent_wait_param_…` |
   | mixed_wait_supported | 다른 행과 함께 있는 Wait도 cycle 계산 | 잡힘: `mixed_wait_compositions_…` |
   | no_hc020 | 빈 WindowTime에서 HC-020을 뺌 | 잡힘: `original_empty_dash_digits_…` |
   | name_prefix_wait | 이름이 `Wait`로 시작하면 Wait | 잡힘: contract 3개 |
   | zero_wait_ok | `waitTime=0`을 0ms로 | 잡힘: `explicit_invalid_wait_…` |
   | drop_kind_evidence | 분류의 공급 근거를 버림 | 잡힘: contract 2개 |
   | **restrict_to_doc_relations** | 단일 Wait cycle을 `WindowTime == 0` 또는 `WindowTime >= waitTime`일 때만 계산 | **살아남음**(결함 F1) |
   | **no_hc153_single** | 행 분류 고리에서 Wait의 `HC-153`을 뺌(`action_order`의 근거에서 빠짐) | **살아남음**(결함 F1) |
   | legacy_ignored | 슬롯 단위 legacy 처리를 끔 | 살아남음. 결과가 같은 변이다(수행한 검증 5). 행 단위에서 이미 모두 미확정이다 |

   끝난 뒤 `git status --porcelain`은 비어 있다.

## 수용 기준 대조

| # | 결과 | 근거 |
|---|---|---|
| 1 | 확인됨 | `numeric_execution_order_…`: (10,2), (2,10), (2,2)를 섞어 넣으면 2/2, 2/10, 10/2 순서다. 떨어진 2/2 두 행이 파일 순서로 한 슬롯이 된다. 속성 시험 `generated_known_slots_…`도 독립 계산으로 확인한다 |
| 2 | 확인됨 | 빈 번호, `-`, 비숫자, `01`, 열린 인용 뒤의 행이 gaps에 남고 scope가 맞다. 변이 no_unplaced_propagation을 잡는다. 규칙은 설명 문서 4절 |
| 3 | 확인됨 | 지식 미도착, 이름 없음, 복수 후보, 분류 미제공, Other(원문), 명령 셀 없음·빈 값·미확정이 서로 다른 `Reason`이다 |
| 4 | 확인됨 | `supplier_name_alias_and_kind_evidence_survives_derivation`, 그리고 300ms 시험의 HC-154·HC-188 근거. 변이 drop_kind_evidence를 잡는다 |
| 5 | 확인됨 | 조회는 `Catalog::lookup`뿐이다. 이 모듈에 대소문자나 alias 비교가 없다 |
| 6 | 확인됨 | `Observation { duration, rule, determined_by }`, 미확정은 `Outcome::Undetermined(Vec<Issue>)` |
| 7 | 확인됨 | 네 규칙, 300ms와 정한 행, 문서 02 §3의 5ms가 수행한 검증 1의 표와 같다. 변이 셋을 잡는다 |
| 8 | 확인됨 | HC-151·152가 결과 근거에 있다. 5ms를 넘는 경우는 계산하지 않는다 |
| 9 | 확인됨 | 분류 미확정과 WindowTime 미확정 일곱 가지에서 300ms가 나오지 않는다. legacy에서는 모든 슬롯이 미확정이다. 변이 ignore_issues를 잡는다 |
| 10 | 확인됨 | 빈 값과 `-`는 0이고 HC-020이 붙는다(`-`는 HC-148도). `0007`은 7이고 HC-187이 붙는다. `7ms`는 미확정이다. 원래 `Reading`은 그대로다 |
| 11 | 확인됨 | 50/100 → 50, 100/0 → 100(관측 0과 따로), 문서 02 §3 L54 → 100이고 출처는 `ExplicitParam`이다. waitTime이 없으면 WindowTime(70/0/빈 값)이다 |
| 12 | 확인됨 | 빈 값, `0`, `000`, `false`, `-1`, `+1`, `1.5`, `1ms`, `١`, 범위 초과, 중복, `WaitTime=100`과 `waitTime=50;WaitTime=100`(키 대소문자 후보)이 각각 미확정이고 WindowTime으로 대신하지 않는다. `00050`은 50이다(HC-189가 HC-187과 같은 표기이므로 앞자리 0을 허용한다) |
| 13 | 부분 | 혼합 세 경우와 waitTime 생략은 미확정으로 고정됐다. 값을 내는 쪽은 문서의 두 숫자로만 고정됐다. 결함 F1 |
| 14 | 확인됨 | `WaitForFake`를 명령 지식이 Action으로 주면 Action이고 직접 대기가 없다. `WaitForCanSleep`을 Other로 주면 미확정이다. 변이 name_prefix_wait를 잡는다 |
| 15 | 확인됨 | 빈 문서, 헤더만 있는 문서, 헤더 없는 문서, 열린 인용, 빈 명령 지식, 지식 없음. 속성 시험 384회와 256회(고정 seed, 사례마다 새 입력) |
| 16 | 확인됨 | `input_identity_…`: 편집 전후, 지식 없음과 빈 지식, 버전이 없는 두 지식(분류만 다름)이 서로 다른 입력으로 구분된다 |
| 17 | 확인됨 | `TimeSource::StudioPlan`과 `PlannedMillis`만 있다. 실측 자리가 없다 |
| 18 | 확인됨 | 설명 문서 1~9절. 2·9·13번 규칙은 4·5·6절에 있다. 공급자 쪽 한계(아래 "매니저가 물은 것" 4)는 6절 첫 문단에 있다 |
| 19 | 확인됨 | gate PASS, `cargo tree` 두 줄 |
| 20 | 확인됨 | 보고서의 1만 행 측정(첫 계산 21.6ms, 편집 7.5ms, 재계산 21.3ms의 중앙값과 측정 방법). 리뷰어는 다시 재지 않았다 |

## 매니저가 물은 것

1. **기대값.** 수행한 검증 1의 표를 문서에서 먼저 계산했다. 기준 테스트의 기대값과 모두 같다.
2. **매니저 결정 1.**
   - 제품 코드와 release 라이브러리에 명령 이름이 없다.
   - 분류는 명령 지식에서만 온다.
   - 이름이 Wait로 시작해도 명령 지식이 Wait로 주지 않으면 Wait 규칙이 적용되지 않는다(수용 기준 14, 변이 name_prefix_wait).
   - 문서의 명령 이름은 fixture(`fixtures/plan.rs`, `#![cfg(test)]`)에만 있다. 모두 미검증 근거(HC-154·159·158)와 함께 공급된다.
3. **미확정.** 수행한 검증 3의 "미확정은 값이다"와 "소속", 변이 ignore_issues와 no_unplaced_propagation.
4. **공급자 쪽 한계.** 설명 문서 6절 첫 문단이 분명하다: "`CommandKind::Wait`는 공급자가 문서 03 §3 L42~L48의 직접 대기 의미로 분류한 경우에만 넘긴다. 조건 대기나 이 의미를 확인할 수 없는 명령은 `Other` 또는 분류 미제공으로 전달해야 한다." 보고서의 "매니저에게 요청"과도 같다.
5. **"단일 Wait + 명시 양수 waitTime"의 일반화.** 문서와 HC-153의 범위 안이라고 판단한다. 이유는 다음과 같다.
   - 내는 값은 둘이다. 직접 대기 = waitTime은 HC-052의 일반 문장이다. 공유 cycle = 그 행의 WindowTime은 HC-053의 일반 문장("CSV WindowTime은 직접 대기값과 별도로 공유 cycle을 정한다")과 HC-153의 가정이다. 둘 다 예시 숫자에 묶인 문장이 아니다.
   - HC-153이 미정으로 적은 세 가지를 모두 계산하지 않는다. 그 셋은 waitTime이 없을 때, "남은 창"의 기준 시점, 다른 Action과의 합성이다.
   - 두 값을 더하거나, 남은 창이나 끝나는 시점을 내지 않는다(설명 문서 6절 마지막 문단).
   - 그래서 문서 예시가 없는 `waitTime > WindowTime > 0`(예: 200/100)도 "직접 대기 200, 공유 cycle 100"이라는 서로 다른 두 사실일 뿐이고 합성 주장이 아니다.
   - 다만 이 일반화가 시험으로 고정되지 않았다. 결함 F1.

## 결함

### F1 [경미] 수용 기준 13의 "어느 쪽인지 시험으로 고정한다"가 값을 내는 쪽에서 지켜지지 않았다

- 위치: `crates/hbs_plan/tests/contract.rs`의 `wait_examples_keep_direct_wait_and_shared_cycle_separate`, `mixed_wait_compositions_…`
- 설명 문서 6절과 보고서 설계 결정 4는 단일 Wait의 cycle 계산이 "예시 숫자에만 제한하지 않는다"고 적었다. 그러나 값을 내는 쪽을 고정하는 시험은 문서의 두 숫자(50/100, 100/0)뿐이다.
- 실패 방식 1
  - 변이 restrict_to_doc_relations는 cycle을 `WindowTime == 0` 또는 `WindowTime >= waitTime`일 때만 계산하게 바꾼다. 이 변이가 모든 시험을 통과한다.
  - 즉 `waitTime=200, WindowTime=100`이 값을 낼지 미확정일지가 시험으로 정해져 있지 않다. 이 경우는 설명 문서가 값을 낸다고 한 경우다.
  - 나중에 이 경계가 바뀌어도 시험이 알리지 않는다. 그러면 접점 문서와 동작이 조용히 어긋난다.
- 실패 방식 2
  - Wait를 Action 순서에 넣는 것은 HC-153에 기댄다. 코드는 그 근거를 `action_order.basis`에 단다(`window.rs:29~32`).
  - 변이 no_hc153_single이 이 줄을 지워도 모든 시험이 통과한다. 시험은 `observation.basis`의 HC-153만 확인하는데, 그쪽은 `window.rs:70`에서 따로 붙기 때문이다.
  - 지시서 그 밖의 제약 "HC-153을 쓰는 계산 결과는 어느 가정에 기댔는지 알 수 있어야 한다"가 `action_order`에서 깨져도 드러나지 않는다.
- [경미]로 본 이유: 지금 코드의 동작은 설명 문서와 맞는다. 시험이 그 동작을 고정하지 않는다는 결함이다.

## 이전 결함의 상태

없음(첫 회차).

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 명령 지식으로 분류한 결과 | 공급자(`hbs_hilbench`, M4)가 아직 없다. fixture의 분류는 모두 가짜이고 미검증이다 |
| 명령 지식 크기에 따른 계산 비용 | `Plan::inputs`가 명령 지식 전체(KB 카드 포함, `hbs_catalog` `Command::kb_cards`)를 계산마다 복제하고 결과에 보관한다(`calculate.rs:90~93`). 보고서의 측정은 명령 2개짜리 지식이었다. 큰 지식에서 재계산 시간과 보관 메모리는 재지 않았다. 설명 문서 8절은 "전체 문서와 catalog 내용을 복사하므로 render 안에서 호출하지 않는다"고 적었다 |
| 1만 행 측정의 재현 | 리뷰어는 다시 재지 않았다. 개발자의 출력 원문이 보고서에 있다 |
| 슬롯 이유 목록의 중복 | legacy 문서에서 waitTime이 없는 Wait 행은 `LegacyTimeoutMeaning`이 행의 `window`와 직접 대기에서 한 번씩, 같은 행으로 두 번 들어간다(수행한 검증 5의 출력). 화면이 그대로 나열하면 같은 이유가 두 번 보인다. 동작의 틀림은 아니어서 결함으로 올리지 않았다 |

## gate 출력

main c0dd96c의 `tools\gate.ps1`을 review-2의 시험 병합 트리(16d60c8)에 돌린 출력이다. 리뷰어가 호출한 결과는 `target\t013-gate.log`에 저장했다. 아래는 그 원문에서 입력 단계, `hbs_plan`의 시험 부분 전체, 의존·경로 단계를 그대로 옮긴 것이다. 다른 크레이트의 시험은 결과 줄만 확인했고, 모두 `ok`이며 실패와 ignore는 없다. 시작 전 여유 commit은 14.2 GiB였고 exit 0이다.

```text
[gate] START inputs
> git merge-base --is-ancestor 2a7e42c5a4977a646cf7961da1831f6adde9664d HEAD
> git merge-base --is-ancestor c0dd96c08f2f3505fcf10c08992a11fa2230f224 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T013-plan-core\brief.md; change-base=c0dd96c08f2f3505fcf10c08992a11fa2230f224
…
     Running unittests src\lib.rs (target\debug\deps\hbs_plan-a3d801a0373315fe.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\contract.rs (target\debug\deps\contract-b8d99e64a934fbd2.exe)
running 24 tests
test equal_action_maxima_preserve_all_winning_rows ... ok
test action_only_zero_has_no_additional_shared_wait ... ok
test action_maximum_uses_the_winning_row_and_never_adds_windows ... ok
test action_expect_zero_uses_five_even_if_expect_is_longer ... ok
test classification_distinguishes_missing_catalog_missing_command_and_missing_kind ... ok
test context_document_example_requires_supplied_classification ... ok
test catalog_lookup_controls_alias_and_ascii_case_without_normalization ... ok
test legacy_timeout_blocks_all_windows_but_not_explicit_direct_wait ... ok
test maximum_representable_times_are_not_summed_or_narrowed ... ok
test expect_only_uses_the_longest_window_including_every_tie ... ok
test empty_headerless_and_broken_inputs_remain_total_without_fabricating_cells ... ok
test input_identity_tracks_content_versions_and_unversioned_catalog_changes ... ok
test ambiguous_other_and_unreadable_classifications_have_distinct_reasons ... ok
test absent_wait_param_uses_csv_for_direct_wait_but_leaves_composition_unknown ... ok
test every_unreadable_window_or_classification_blocks_its_shared_window ... ok
test mixed_wait_compositions_remain_unknown_but_position_is_preserved ... ok
test numeric_execution_order_groups_nonadjacent_rows_in_file_order ... ok
test supplier_name_alias_and_kind_evidence_survives_derivation ... ok
test original_empty_dash_digits_and_unresolved_window_inputs_remain_distinct ... ok
test wait_name_prefix_never_overrides_supplied_nonwait_classification ... ok
test wait_examples_keep_direct_wait_and_shared_cycle_separate ... ok
test unknown_tc_and_unresolved_csv_regions_are_never_silently_dropped ... ok
test explicit_invalid_wait_never_falls_back_to_csv ... ok
test unknown_sequence_blocks_its_tc_but_keeps_other_tc_known ... ok
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-b781335e81b63078.exe)
running 2 tests
test arbitrary_small_documents_and_catalogs_are_total_deterministic_and_lossless_in_identity ... ok
test generated_known_slots_agree_with_document_rule_oracle ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
…
   Doc-tests hbs_plan
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
…
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-835d60c4da6f4d7ba64526fbfade8bbc.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
