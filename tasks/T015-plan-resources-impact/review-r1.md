# T015 r1 리뷰
- task: T015-plan-resources-impact | round: 1 | reviewed_commit: cdda5d590bb4848b3e12927f0933d72413606401
- main_at_review: e22c30300a2275032da09b28b9f61931de6aa76c | merge_tree: 643807a7def48abfadcb69595c71bb78f2115137 | conflict: 없음
- gate_on_merge: PASS | verdict: 수정 필요 (주요 1, 경미 1)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`. 지시서는 매니저가 썼다)

## 수행한 검증

1. **문서에서 먼저 세운 기대**
   - 실행 순서
     - 슬롯은 TC# → Sequence 오름차순이다.
     - 슬롯 안에서 순서가 정해진 것은 Action뿐이다. "같은 TC#/Sequence가 한 슬롯이며 Action은 파일 순서다."(문서 03 §1 L9, HC-041)
     - Wait는 HC-153으로 Action 순서에 든다.
     - T013의 실행 순서(`PlannedSlot::action_order`)도 Action과 Wait만 담는다. 설명 문서 2절: "Expect는 이 목록에 넣지 않고 슬롯 rows에 보존한다".
     - Expect가 슬롯의 Action과 어떤 순서로 평가되는지는 문서에 없다. 관련 문장은 둘뿐이다.
       - "CAN/UDP 수신은 슬롯 시작부터 윈도우 끝까지 받은 프레임을 사용한다."(§4 L55)
       - "inline 상태 검사는 끝 부근에 확보한 값을 근거로 한다."(§4 L57)
   - 기준 테스트의 기대값(문서 03 §1 L14~L20, 문서 02 §3 L54)

     | 편집 | 기대 |
     |---|---|
     | Action 100/300 + Expect 1000에서 Expect 1000 → 2000 | 공유 300 그대로. 근거 L19 |
     | 300인 Action → 400 | 300 → 400. 결정 행은 그 Action |
     | Expect를 Sequence 2로 옮김 | 옛 슬롯은 Action 100/300이라 300. 새 슬롯은 Expect만 있어 1000 |
     | `1,2,Wait,waitTime=100,0`을 다른 Sequence로 옮김 | 직접 대기 100 그대로, 위치만 바뀜 |

   - 연결: start/stop과 context는 명령 지식이 짝을 주지 않으므로 모두 후보다(HC-069, HC-190).
2. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `e22c30300a2275032da09b28b9f61931de6aa76c`(매니저가 알린 값과 같다).
   - 기준 확인: `merge-base --is-ancestor 77acb80 cdda5d5` → 참. 77acb80부터 main까지 `crates/`를 고친 커밋은 없다.
   - 2~4단계: `switch --detach e22c303` → `merge --no-ff --no-edit cdda5d5` 충돌 없음. 시험 병합 커밋은 `f2839204cac8794709b7826de5b14c9bdc302a06`, `HEAD^{tree}`는 `643807a7def48abfadcb69595c71bb78f2115137`이다.
   - 5단계: 여유 commit 13.5 GiB를 확인했다. 같은 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 실행하고, 이어서 main의 `tools\gate.ps1 -Tree $wt -Brief …\T015-plan-resources-impact\brief.md -ChangeBase e22c303…`를 돌렸다 → PASS. 통과한 시험은 모두 154개이고, hbs_plan은 49개(contract 25, impact 12, properties 2, relations 10)다.
   - 6단계: `git diff --stat e22c303...cdda5d5` → 10개 파일이다. 모두 `crates/hbs_plan/**`와 `docs/interfaces/hbs_plan.md`다. `Cargo.toml`과 `Cargo.lock`은 바뀌지 않았다.
3. **코드 읽기** (`src/relations.rs`, `src/impact.rs`, `src/model.rs`, `src/lib.rs`의 diff 전체)
   - **역할의 출처.** 역할은 `Command.roles`에서만 온다(`relations.rs:131~174`).
     - `lifecycle.role`과 `family`는 읽지 않는다.
     - 키는 `lifecycle.context_param`이 가리키는 Params 키의 값이다(`relations.rs:275~309`). 한 행의 모든 역할이 같은 키를 쓴다.
     - 제품 코드의 문자열 리터럴은 HC 번호, `T015-A1`·`T015-A2`, 그리고 Params 값을 글자로 옮기는 `"0"`, `"false"`뿐이다.
     - release `libhbs_plan-*.rlib`(1,337,422 B)를 검색했다. `SetContextValue`, `ExpectContextValue`, `FakeBegin`, `FakeEnd`, `FakeAction`, `FakeExpect`, `counter`, `contextVar`는 0건이다. `token` 1건은 `impact.rs:14`의 문서 주석이다.
   - **확정을 만드는 길은 없다.** `ConnectionCertainty`의 갈래는 `Candidate` 하나다.
   - **사건의 순서.**
     - 각 행의 위치는 T013 슬롯의 `rows`(파일 순서) 안의 인덱스다(`relations.rs:98~109`).
     - 사건은 숫자 슬롯 순서, 그 안에서는 파일 순서로 처리된다(`relations.rs:193~197`).
     - 행의 분류(Action, Expect, 미확정)는 이 순서에 쓰이지 않는다. 결함 F1.
   - **후보 고르기.**
     - 시작은 같은 키의 다음 끝까지 열려 있다.
     - 끝은 그동안 열린 모든 시작을 닫는다.
     - 참조는 같은 키의 가장 최근 정함을 후보로 고른다(`relations.rs:311~388`).
     - TC가 바뀌어도 지우지 않는다.
   - **미확정 전파.**
     - 역할이 미확정인 행이나 키를 모르는 사건이 문서 어디에든 있으면, 모든 연결의 상태가 `RelationParticipationIncomplete`가 된다.
     - 미배치 행이 있으면 `RelationOrderIncomplete`가 된다(`relations.rs:176~232`).
   - **편집 영향.**
     - `EditSession`이 `Editor`를 소유한다. 밖으로 내보내는 것은 `editor()`(읽기), `apply`, `undo`, `redo`뿐이다(`impact.rs:16~44`).
     - `compare_edits`는 세션 동일성(`Arc::ptr_eq`)과 명령 지식 내용을 확인한다. 맞으면 다섯 영향을 늘 낸다(`impact.rs:148~187`).
4. **임시 시험.** 시험 병합 트리에 `tests/zz_review_probe.rs`를 만들어 한 번 돌리고 지웠다. 입력은 T015의 fixture `fixtures/relations.rs`다.

   | 확인 | 입력 | 관측 |
   |---|---|---|
   | 같은 슬롯에서 참조가 정함보다 위 | `1,1,ExpectContextValue,contextVar=counter;expected=3;op=EQ,0,check` 다음 줄 `1,1,SetContextValue,key=counter;value=3,0,set` | 참조 연결의 상태가 `Determined(ReferenceWithoutDefinition)`이다. `unknown_roles`는 0개다(결함 F1) |
   | 편집과 무관한 미확정 | `1,1,FakeBegin,token=a,100,x`와 `9,1,MissingFake,,5,y`에서 첫 행 WindowTime 100 → 300 | 다섯 영향이 모두 `Undetermined`다. 네 행 영향에는 같은 `CommandMissing`(RowId 2)이 4~6번 들어 있다 |
   | 실제 세션으로 미리보기 | 사용자가 Description을 고치고 undo해서 redo가 있는 상태. 같은 세션에서 snapshot → WindowTime 편집 → snapshot → compare → undo | 그 뒤 `redo()`가 사용자의 편집이 아니라 미리보기 편집(WindowTime 300)을 되살린다(결함 F2) |

5. **변이 시험.** 시험 병합 트리에서 하나씩 바꿨다. 매번 `cargo test --locked -p hbs_plan --no-fail-fast`를 돌리고 `git checkout`으로 되돌렸다. 변이마다 여유 commit을 확인했고 13.5~13.7 GiB였다. 이 크레이트만 빌드했다.

   | 변이 | 바꾼 것 | 결과 |
   |---|---|---|
   | f1_restrict_to_doc_relations | 단일 Wait cycle을 `WindowTime == 0` 또는 `>= waitTime`일 때만 계산(T013 F1 실패 방식 1) | 잡힘: `single_wait_cycle_is_independent_…` |
   | f1_no_hc153_action_order | `action_order`에서만 HC-153을 뺌(T013 F1 실패 방식 2) | 잡힘: 같은 시험(contract.rs:465) |
   | no_participation_taint | 역할 미확정이 연결을 미확정으로 만들지 않음 | 잡힘: `unplaced_rows_and_hidden_roles_…` |
   | cut_at_tc | TC가 바뀌면 열린 자원과 정함을 지움 | 잡힘: relations 4개 |
   | earliest_definition | 참조가 가장 이른 정함을 고름 | 잡힘: relations 1개, impact 1개 |
   | empty_roles_not_involved | 알려진 빈 역할 목록을 관여 없음으로 봄 | 잡힘: `roles_unknown_empty_other_…` |
   | impact_ignores_issues | 영향의 미확정 이유를 무시 | 잡힘: impact 3개 |
   | accept_other_sessions | 다른 세션의 스냅샷을 받아들임 | 잡힘: `unrelated_editors_and_changed_catalog_…` |
   | no_hc047_notice | HC-047 안내를 내지 않음 | 잡힘: `doc03_expect_time_…` |
   | no_evidence_scope_notice | 슬롯 이동의 증거 범위 안내를 내지 않음 | 잡힘: `expect_slot_move_…` |

   끝난 뒤 `git status --porcelain`은 비어 있다.

## 수용 기준 대조

| # | 결과 | 근거 |
|---|---|---|
| 1 | 확인됨 | 연결마다 시작, 끝, 키, 상태, 근거, `Candidate`가 있다. `resource_order_crosses_tc_…` |
| 2 | 확인됨 | TC를 넘는다(변이 cut_at_tc). 미배치는 `RelationOrderIncomplete`와 `gaps`로 남는다 |
| 3 | 확인됨 | 키 미제공, 부재, 중복, 대소문자 후보, 빈 값, 표기 미확정이 각각 이유를 가진다. 다른 키로 대신하지 않는다 |
| 4 | 확인됨 | 역할 미제공, 알려진 빈 목록, Other, 명령 없음, 명령 지식 없음이 `unknown_roles`에 남는다(변이 empty_roles_not_involved) |
| 5 | 확인됨 | 중첩 시작 사슬, 시작 없는 끝, 문서 끝까지 열림. 경고로 표시하지 않는다 |
| 6 | **부분** | TC를 넘고 가장 최근 정함을 고른다(변이 earliest_definition). 그러나 "실행 순서를 따르고"가 같은 슬롯 안에서 지켜지지 않는다. 결함 F1 |
| 7 | 확인됨 | 문서 02 §3 L52~L53의 두 행과 가짜 공급 역할로 counter 연결이 나온다. 역할이 없으면 두 행이 `unknown_roles`에 남는다 |
| 8 | **부분** | 정의 전 참조를 사실로 내고, build 검사 결과로 표시하지 않는다. 다만 문서가 순서를 정하지 않은 입력에서도 확정된 사실로 낸다. 결함 F1 |
| 9 | 확인됨 | 다섯 영향마다 종류, 행, 슬롯, 전후 사실 참조, 근거가 있다 |
| 10 | 확인됨 | 다섯 경우의 시험이 수행한 검증 1의 기대값과 같다 |
| 11 | 확인됨 | 같은 슬롯 재정렬은 HC-066과 `ChannelIdentityNotProvided`다 |
| 12 | 확인됨 | 수행한 검증 1의 표와 같다 |
| 13 | 확인됨 | 미확정은 NoChange가 되지 않는다(변이 impact_ignores_issues). 이 판단을 문서 전체로 넓혀 적용한 것은 "매니저가 물은 것" 6 |
| 14 | 확인됨 | 다른 세션과 다른 명령 지식은 빈 영향 목록과 이유다(변이 accept_other_sessions). 설명 문서 11절 |
| 15 | 확인됨 | 생성 문서 240개, 결정성 |
| 16 | 확인됨 | 새 사실마다 규칙, 행, 가정, 공급 근거가 있다 |
| 17 | 확인됨 | 설명 문서 1절, 10~12절. 미리보기의 쓰는 법은 결함 F2 |
| 18 | 확인됨 | gate PASS, `cargo tree` 두 줄, T013 기대값 그대로 |
| 19 | 확인됨 | 보고서의 측정과 원소 수 확인 |
| 20 | 확인됨 | 200/100, 17/3, 8/8, 7/91. 변이 f1_restrict_to_doc_relations를 잡는다 |
| 21 | 확인됨 | 변이 f1_no_hc153_action_order를 잡는다. 보고서는 변이를 직접 돌리지 않았다고 적었고, 리뷰어가 돌렸다 |

## 매니저가 물은 것

1. **후보 고르기 규칙이 hilbench의 사실처럼 읽히는지.**
   - 연결 자체는 그렇지 않다. 모두 `Candidate`다. 설명 문서 10.2절도 "실제 평가 시점을 새로 정의하지 않는다", "다른 가능성을 부정하지 않는다"고 적었다.
   - 그러나 그 고르기에서 나오는 `ReferenceWithoutDefinition`과 `StopWithoutStart`는 확정된 상태값(`Determined`)이다.
   - 이 값은 슬롯 안 파일 순서에 기대는데, 문서는 Action에 대해서만 그 순서를 정한다. 그래서 Expect가 정함보다 위에 적힌 슬롯에서 "정의 전 참조"가 사실로 나온다. 결함 F1.
2. **`EditSession`이 다른 쪽과 Editor를 함께 쓰는 것을 막는지.**
   - 함께 쓸 수는 없다. 세션이 Editor를 소유하고 되돌려주지 않는다. 세션은 `apply`, `undo`, `redo`만 넘기고, 확정된 접점 1의 `Editor::apply_diff`(AI 제안을 한 단계로 적용)는 없다. 그래서 모델 계층이 세션을 본 문서의 Editor로 쓰면 AI 제안 적용을 그 이력에 넣을 수 없다.
   - 막히지 않는 길도 있다. 모델 계층은 자기 Editor를 그대로 가지고, 미리보기마다 현재 문서의 복사본으로 새 세션을 만든다. `EditSession::new(document.clone())`은 행 ID를 그대로 둔다.
   - 그러나 설명 문서는 이 쓰는 법을 적지 않았다. 11절의 예는 원문을 다시 읽어 새 세션을 만든다. 다시 읽으면 행 ID가 본 문서와 대응하지 않는다(`hbs_doc.md` 2절).
   - 실제 세션으로 미리보기를 하면 사용자의 redo를 잃는다(수행한 검증 4). 결함 F2.
3. **`examples/measure_relations.rs`.**
   - 제품 라이브러리에 들어가지 않는다. 지시서 수용 기준 19가 요구한 측정 도구이고, T006·T012·T013의 `measure_*` 예제와 같은 자리다.
   - gate의 clippy(`--all-targets`)가 빌드하므로 버려진 코드는 아니다.
   - 입력은 1만 행(402,005 B)으로 고정이다. 입력 크기에 따라 커지는 시험이 아니다.
   - 결함으로 보지 않았다.
4. **기준 21의 변이.** 리뷰어가 두 변이를 돌렸고 둘 다 잡혔다(수행한 검증 5).
5. **가정 후보 T015-A1·A2의 문장.** 고칠 곳이 있다.
   - **A1**
     - 지금 문장: "lifecycle.context_param은 해당 행의 Params 키 이름을 가리킨다"
     - 빠진 것: 코드는 그 키의 값 하나로 한 행의 **자원 역할과 context 역할을 모두** 가른다(`relations.rs:149`). 이것도 같은 가정의 일부로 적어야 한다. 예: "그 값이 그 행이 시작·끝내는 자원과, 정하거나 참조하는 context를 함께 가리킨다"
     - 지시서가 적게 한 한계도 문장에 넣는 편이 맞다. `family`를 쓰지 않으므로 다른 종류의 자원이 같은 값이면 한 후보로 묶인다.
   - **A2**
     - 지금 문장: "공백 제거 … 없이 해석된 문자열 그대로 비교"
     - 실제 동작과 다른 점: 둘레 공백이 있는 값은 `hbs_doc`이 미확정으로 두므로(HC-150) 견주지 않는다. 그런 값은 키 미확정이 된다(설명 문서 10.1절). "공백을 지우지 않고 견준다"로 읽히면 실제 동작과 다르다.
     - 함께 적을 것
       - 인용된 값은 HC-150대로 푼 값으로 견준다.
       - `0`과 `false`는 글자로 견준다.
       - 대소문자를 구분한다는 점은 명령 이름의 HC-188(ASCII 대소문자 무시)과 다르다.
6. **참고(결함으로 올리지 않음).** 편집 영향 다섯 가지는 문서 전체에서 종류마다 하나로 모인다.
   - 그래서 편집과 무관한 TC에 명령을 찾지 못한 행이 하나 있어도, 네 행 영향과 관계 영향이 모두 미확정이 된다(수행한 검증 4). 관계 영향은 문서 전체의 역할 미확정 때문이다.
   - 설명 문서 11절이 "분류 미확정은 … 네 행 편집 항목에 보수적으로 영향을 준다"고 밝혔으므로 정한 동작이다.
   - 그러나 명령 지식이 덜 채워진 실제 문서에서는 SLOT-5의 안내가 대부분 "미확정"이 된다. 같은 원인이 영향 하나에 4~6번 들어가는 것도 화면에 그대로 보인다.
   - 관계 쪽도 같다. HC-190 때문에 알려진 빈 역할 목록도 미확정이므로, 모든 명령에 비어 있지 않은 역할 목록이 공급되기 전에는 연결이 전부 미확정이다.

## 결함

### F1 [주요] 같은 슬롯 안에서 문서가 순서를 정하지 않은 행의 사건을 파일 순서로 놓고, 그 순서에서 확정된 상태를 낸다

- 위치
  - `crates/hbs_plan/src/relations.rs:98~109`: 위치를 슬롯 `rows`의 파일 인덱스로 잡는다.
  - `relations.rs:193~197`: 그 순서로 사건을 처리한다.
  - `relations.rs:375~385`: 정함이 없으면 `ReferenceWithoutDefinition`
  - `relations.rs:342~364`: 열린 시작이 없으면 `StopWithoutStart`
- 어긴 요구
  - 수용 기준 6 "실행 순서를 따르고"
  - 수용 기준 8
  - `AGENTS.md` 2절 3·4번: 모르는 것은 미확정이다. 계획과 실측을 섞지 않는다.
  - 심각도 정의의 "근거도 '연동 미검증' 표시도 없는 hilbench 가정"
- 결함
  - 문서가 슬롯 안에서 순서를 정한 것은 Action뿐이다(문서 03 §1 L9, HC-041). Wait는 HC-153으로 Action 순서에 든다.
  - T013의 실행 순서(`action_order`)도 Expect를 넣지 않는다.
  - Expect가 그 슬롯의 Action과 어떤 순서로 평가되는지는 문서에 없다. 문서 03 §4 L55, L57은 오히려 관측이 창 끝까지 이어지고 상태가 끝 부근에서 확보된다고 말한다.
  - 그런데 이 구현은 분류와 무관하게 모든 행의 사건을 파일 순서로 놓는다. Expect 행과 분류 미확정 행도 마찬가지다.
  - 그 순서에서 나온 "앞선 정함 없음"과 "앞선 시작 없음"을 확정된 상태값으로 낸다.
  - 결과의 근거(`Basis`)에는 이 순서에 대한 가정 ID도 "연동 미검증" 표시도 없다. 붙은 것은 HC-068, 069, 071, 190, T015-A1, A2뿐이다.
- 실패 방식: 리뷰어의 임시 시험에서 관측한 것이다. 명령 지식은 T015 fixture `fixtures::relations::snapshot()`이다.
  - 문서는 다음과 같다.
    ```
    TC#,Sequence,Command,Params,WindowTime,Description
    1,1,ExpectContextValue,contextVar=counter;expected=3;op=EQ,0,check
    1,1,SetContextValue,key=counter;value=3,0,set
    ```
  - 이것은 문서 02 §3 L52~L53과 같은 두 행을 슬롯 안에서 순서만 바꾼 것이다.
  - 관측: `calculate_relations`의 참조 연결이 `definition: None, state: Determined(ReferenceWithoutDefinition)`이다. `unknown_roles`는 0개이고 미확정 이유가 없다.
  - 기대: 두 행은 같은 슬롯이고, Expect의 평가가 Action보다 앞인지 뒤인지 문서가 정하지 않는다. 그러니 "정의 전 참조"를 확정할 수 없다.
  - 같은 이유로, 같은 슬롯에서 Expect 아래에 다른 정함이 있으면, 참조의 "가장 최근 정함" 후보가 앞 슬롯의 정함으로 정해진다.
  - 지시서는 이 사실을 T017이 "정의 전 참조"와 활성 자원 경고에 쓴다고 했다(범위 밖 3번째 줄, 수용 기준 5). 그러면 hilbench에서는 아무 문제가 없을 수 있는 슬롯에 Studio가 정의 전 참조를 보이게 된다.

### F2 [경미] 편집 영향의 미리보기 쓰는 법이 설명 문서에 없고, 세션이 Editor의 변경 표면 일부만 넘긴다

- 위치: `crates/hbs_plan/src/impact.rs:16~44`, `docs/interfaces/hbs_plan.md` 11절
- 결함
  - 지시서의 문제 절은 "슬롯 카드에서 편집하기 **전에** 그 영향이 안내되어야 한다"고 한다.
  - 설명 문서 11절의 예(`fn preview`)는 원문을 다시 읽어 새 세션을 만들고 편집한다. 본 문서의 Editor를 가진 모델 계층이 이것을 따라 하면 다음 두 길 가운데 하나가 된다.
    - 원문을 다시 읽은 세션: 그 결과의 행 ID는 본 문서의 행 ID와 대응하지 않는다(`hbs_doc.md` 2절).
    - 본 문서의 세션으로 적용했다가 되돌리기: 사용자의 이력이 바뀐다.
  - 현재 문서의 복사본으로 세션을 만들면 행 ID가 그대로라는 점, 그리고 그렇게 해야 한다는 점이 문서에 없다.
  - 세션은 `apply`, `undo`, `redo`만 넘긴다. 그래서 그 세션을 본 문서의 Editor로 쓰면 `Editor::apply_diff`를 쓸 수 없다.
- 실패 방식: 수행한 검증 4의 셋째 줄이다. 사용자가 편집하고 undo해 redo가 남은 상태에서, 같은 세션으로 "snapshot → 편집 → snapshot → compare → undo"를 하면, 그 뒤 `redo()`가 사용자의 편집 대신 미리보기 편집을 되살린다.
- [경미]로 본 이유: 계산은 맞다. 막히지 않는 쓰는 법이 있다. 빠진 것은 그 쓰는 법과 한계에 대한 설명이다.

## 이전 결함의 상태

T013 r1 리뷰의 F1이 이 작업으로 넘어왔다.

| 결함 | 상태 | 근거 |
|---|---|---|
| T013 F1 실패 방식 1(값을 내는 Wait 합성의 일반화가 시험으로 고정되지 않음) | 해결 | 200/100 등 네 쌍. 변이 f1_restrict_to_doc_relations를 잡는다 |
| T013 F1 실패 방식 2(`action_order`의 HC-153 근거) | 해결 | 같은 시험의 따로 된 단정. 변이 f1_no_hc153_action_order를 잡는다 |

## 지시서의 문제

없음. 지시서 수용 기준 6의 "실행 순서를 따르고"를 슬롯 안의 Expect에 대해 더 분명히 적었다면 F1을 피하기 쉬웠을 것이다. T013 설명 문서 2절에 이미 "Expect는 이 목록에 넣지 않고"가 있다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 명령 지식의 역할로 만든 연결 | 공급자(`hbs_hilbench`, M4)가 없다. fixture의 역할은 모두 가짜다 |
| 1만 행 측정의 재현 | 리뷰어는 다시 재지 않았다. 보고서에 출력 원문과 원소 수 확인이 있다 |
| 같은 명령에 중복 역할이 많을 때의 크기 | 보고서가 "공급자가 한 명령에 N개 중복 역할을 주고 그 명령을 N행 쓰면 R=N²"라고 적었다. 리뷰어는 재지 않았다 |
| 자원 역할을 가진 Expect 행 | F1과 같은 순서 문제가 자원 쪽(`StopWithoutStart`, 시작과 끝의 짝)에도 생길 수 있다. 시험으로 확인한 것은 context 쪽뿐이다 |

## gate 출력

main e22c303의 `tools\gate.ps1`을 review-2의 시험 병합 트리(f283920)에 돌린 출력이다. 리뷰어가 호출한 결과는 `target\t015-gate.log`에 저장했다. 아래는 그 원문에서 입력 단계, `hbs_plan`의 시험 부분 전체, 의존·경로 단계를 옮긴 것이다. 다른 크레이트의 시험도 모두 `ok`이고 실패와 ignore는 없다. 통과한 시험은 모두 154개다. 시작 전 여유 commit은 13.5 GiB였고 exit 0이다.

```text
[gate] START inputs
> git merge-base --is-ancestor 77acb80be25aaa302ddd885c5b931784333098f2 HEAD
> git merge-base --is-ancestor e22c30300a2275032da09b28b9f61931de6aa76c HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T015-plan-resources-impact\brief.md; change-base=e22c30300a2275032da09b28b9f61931de6aa76c
…
     Running unittests src\lib.rs (target\debug\deps\hbs_plan-a3d801a0373315fe.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\contract.rs (target\debug\deps\contract-b8d99e64a934fbd2.exe)
running 25 tests
test catalog_lookup_controls_alias_and_ascii_case_without_normalization ... ok
test classification_distinguishes_missing_catalog_missing_command_and_missing_kind ... ok
test action_expect_zero_uses_five_even_if_expect_is_longer ... ok
test empty_headerless_and_broken_inputs_remain_total_without_fabricating_cells ... ok
test action_only_zero_has_no_additional_shared_wait ... ok
test action_maximum_uses_the_winning_row_and_never_adds_windows ... ok
test context_document_example_requires_supplied_classification ... ok
test equal_action_maxima_preserve_all_winning_rows ... ok
test expect_only_uses_the_longest_window_including_every_tie ... ok
test ambiguous_other_and_unreadable_classifications_have_distinct_reasons ... ok
test absent_wait_param_uses_csv_for_direct_wait_but_leaves_composition_unknown ... ok
test legacy_timeout_blocks_all_windows_but_not_explicit_direct_wait ... ok
test maximum_representable_times_are_not_summed_or_narrowed ... ok
test input_identity_tracks_content_versions_and_unversioned_catalog_changes ... ok
test every_unreadable_window_or_classification_blocks_its_shared_window ... ok
test numeric_execution_order_groups_nonadjacent_rows_in_file_order ... ok
test mixed_wait_compositions_remain_unknown_but_position_is_preserved ... ok
test original_empty_dash_digits_and_unresolved_window_inputs_remain_distinct ... ok
test supplier_name_alias_and_kind_evidence_survives_derivation ... ok
test single_wait_cycle_is_independent_of_explicit_wait_magnitude_and_has_order_basis ... ok
test unknown_tc_and_unresolved_csv_regions_are_never_silently_dropped ... ok
test wait_examples_keep_direct_wait_and_shared_cycle_separate ... ok
test wait_name_prefix_never_overrides_supplied_nonwait_classification ... ok
test unknown_sequence_blocks_its_tc_but_keeps_other_tc_known ... ok
test explicit_invalid_wait_never_falls_back_to_csv ... ok
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\impact.rs (target\debug\deps\impact-499db532a0c27185.exe)
running 12 tests
test doc02_wait_move_preserves_direct_wait_and_exposes_new_position ... ok
test wait_move_inside_action_order_reports_positions_even_if_shared_cycle_is_unknown ... ok
test expect_only_time_edit_recalculates_the_shared_maximum ... ok
test expect_reordering_keeps_consumption_notice_without_guessing_channel_keys ... ok
test action_reordering_exposes_before_and_after_action_sequence ... ok
test expect_slot_move_reports_both_windows_and_unknown_reception_range ... ok
test unrelated_editors_and_changed_catalog_content_never_produce_row_impacts ... ok
test doc03_expect_time_does_not_extend_actions_and_action_edit_changes_winner ... ok
test duplication_reports_new_overlap_and_changed_context_source_with_evidence ... ok
test description_edits_and_undo_report_no_change_when_semantics_are_known ... ok
test unknown_facts_do_not_become_no_effect_even_when_unchanged ... ok
test many_changed_rows_share_slot_facts_once_and_wait_unknowns_are_indirect ... ok
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-b781335e81b63078.exe)
running 2 tests
test arbitrary_small_documents_and_catalogs_are_total_deterministic_and_lossless_in_identity ... ok
test generated_known_slots_agree_with_document_rule_oracle ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
     Running tests\relations.rs (target\debug\deps\relations-cc8b10d71fef4fd6.exe)
running 10 tests
test unplaced_rows_and_hidden_roles_taint_pairing_without_losing_endpoints ... ok
test roles_unknown_empty_other_missing_command_and_no_catalog_remain_visible ... ok
test doc02_context_roles_make_candidates_and_retain_supplier_assumptions ... ok
test resource_order_crosses_tc_and_slot_boundaries_with_overlap_chain ... ok
test context_persists_and_references_use_latest_preceding_supplied_definition ... ok
test multiple_roles_survive_and_supplier_order_is_not_an_intra_row_execution_order ... ok
test exact_values_are_case_sensitive_without_coercion_and_family_is_ignored ... ok
test keys_never_fall_back_and_keep_ambiguity_and_notation_reasons ... ok
test long_overlap_runs_have_linear_edge_and_provenance_counts ... ok
test generated_small_documents_and_role_catalogs_are_total_deterministic_and_bounded ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
…
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-75f42b2b43084b8b87d5b94ed199e9e3.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
