# T069 r1 리뷰
- task: T069-diagram-minors | round: 1 | reviewed_commit: 0d023641292ee0e02889189c1ca7e15f43c170e5
- main_at_review: 73713b63fe575090ac196b953541717c3ab2b416 | merge_tree: e0e3ffb5f3d0e84f6ef7648543ad8a99228243b9 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 보고 상태: blocked(부분 완료).
  - 매니저 결정(결정 기록 30)에 따라 낡음 표시의 revision 글자(`panel.rs:507`)는 이번 범위에서 뺐다. 그 한 곳은 결함으로 세지 않는다.
  - `hbs_doc`에 공개 표시 수단이 없고, T070과 그 뒤의 후속이 다룬다.

## 수행한 검증

1. **시험 병합과 gate**
   - 시작 전 여유 commit은 11.4 GiB였다(8 GiB 이상). review worktree는 깨끗했다.
   - `switch --detach 73713b6`, `merge --no-ff --no-edit 0d02364`. 충돌은 없다. 시험 병합 커밋은 `843aa37`, 트리는 `e0e3ffb5`다.
   - main의 gate 사본으로 돌렸다. 같은 PowerShell 호출 안에서 `env.ps1`이 `hbstudio env OK`를 냈다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 14개
     - Paths 3개 승인
     - 통과한 시험 768개
     - 18:06:49~18:09:52(183초)
     - 그동안 여유 commit의 최솟값은 6.4 GiB였다. 다른 세션의 빌드와 겹친 것으로 보인다. 변이 시험은 12.1 GiB를 확인하고 시작했다.
   - 끝난 뒤 남은 프로세스는 0개다.
2. **바뀐 경로**: 3개(+102 −5), `crates/hbs_view_diagram/src/{labels,prepared,tests}.rs`. 매니페스트와 lock은 그대로다.

## 리뷰 결함의 상태(T066 r1)

- **F1 Debug 문구: 고쳐졌다**(빼기로 한 한 곳 밖).
  - 미배치 행의 영향: `전체 TC 범위` / `TC N`(`labels.rs`의 `Reason::UnplacedRows`)
  - 슬롯 키: `TC N / 슬롯 M`(`Reason::RelationSlotOrderUnspecified`)
  - 명령 후보: 쉼표로 구분한 명령 지식 항목 번호에 "(0부터)" 설명을 붙였다(`Reason::AmbiguousCommand`)
  - 분류: `동작(Action)` / `기대 결과 확인(Expect)` / `대기(Wait)`(`prepared.rs`가 `labels::classification`을 부름)
  - 이 패키지의 시험이 아닌 원문에서 `{:?}`, `:?}`, `:#?}`를 찾은 결과는 `panel.rs:507` 한 곳뿐이다(빼기로 한 곳).
  - 새 시험 넷이 정확한 한국어 문구를 단정한다. Debug 글자(`AllTestCases`, `TestCase(`, `[0, 2]`)가 없다는 것도 단정한다.
- **F2 누락 단정: 고쳐졌다.** `direct_wait_blocks_conditional_dashes_and_invalid_inputs_remain_separate`가 TC 1 / 슬롯 2의 머리에 "0 ms"가 없고 "추가 공유 대기 없음"이 있음을 단정한다(문서 03 §3 L46–47). 기존 직접 대기 100 ms 도형 단정도 남아 있다.

## 변이 시험

`cargo test -p hbs_view_diagram -j 4 --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(PowerShell 도구 직접, 18:10:06~18:11:45). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| L1 | 분류를 Debug로 | 잡힘: `detailed_classifications_use_korean_display_labels` |
| L2 | 전체 범위를 Debug로 | 잡힘: `unplaced_scope_reasons_name_the_affected_test_cases` |
| L3 | 명령 후보를 Debug로 | 잡힘: `ambiguous_command_candidates_keep_catalog_positions_in_readable_text` |
| L4 | 슬롯 키의 Sequence를 Debug로 | 잡힘: `relation_order_reason_names_the_test_case_and_slot` |
| W1 | `ActionOnlyZero`에서도 "계획 공유 관측 0 ms"를 씀 | 잡힘: `direct_wait_blocks_conditional_dashes_and_invalid_inputs_remain_separate`(F2의 새 단정)와 `four_observation_rules_tied_winners_and_unknowns` |

## 결함

없음. `panel.rs:507`은 결정 기록 30에 따라 세지 않는다.

## 관찰

1. **명령 후보의 "명령 지식 항목 번호(0부터)"는 사용자에게 낯설 수 있다.**
   - 모호한 경우는 이름이 같은 항목이 여럿인 경우라 이름으로는 가를 수 없다. 그래서 번호로 보이는 판단은 이해된다.
   - 다만 0부터 세는 번호는 화면의 다른 번호(줄은 1부터)와 다르다. 명령 설명 패널(M2)이 항목을 보일 때 같은 번호 체계를 쓰는지 맞추면 좋겠다.
2. 슬롯 키는 "TC N / 슬롯 M"이다. M은 Sequence 번호다. 다른 화면이 "Sequence M"이라고 부르면 용어를 맞추면 좋겠다(`ux.md`의 용어 표와 대조할 것).
3. T066 r1 관찰 O3(zero-cycle 머리의 같은 문구가 두 번)은 이 작업의 범위 밖이라 그대로 남아 있다.
