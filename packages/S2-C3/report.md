# S2-C3 보고
- rev: 14 | package: S2-C3 | status: done(수정 회차(결정 39)의 행 r1, r2, r3. r3이 회차의 마지막 행이다. 앞 회차: 행 h1, 행 h2와 29c, 행 i1과 i2, 행 i3, 행 j0, 행 j1, 행 j2, 행 j3)
- branch: pkg/S2-C3m | commit: fc29ce2914565a89d746a61056966d6861abc090(수정 회차 행 r3) | gate: PASS(core, `D:\hbstudio-wt\n1\target\r3\gate1.log`). 수정 회차의 앞 행: 7cde77e766dfa78130bca7bbc9683b3ab03bd6aa(행 r1, PASS), 6ccdb5188af18830d2f70cd53abf4315eaad9be7(행 r2, PASS). 앞 회차(가지 pkg/S2-C3): commit: 5578b9052bc5dd59454d7fafd34a9fb9c89a1366(행 h1), 75c8efabc1947cdaf9b7a1d7f6562f4a095f39a6(행 h2와 29c), 4c43f0987c8d1068bc4c03646e9b339553c33e13(행 i1과 i2), cd78b775f7a3e2ecd18c4704babbe7adaa8fdb49(행 i3), c54888f5fc372f997719e3c7a08ed7a2881ac2db(행 j1 첫 실행, 막힘), f55196b526f5f1a1c12c5393a8ea6500fa6ae798(행 j0), bdb3f2d59df8c1eaacbcff70c71594af37a9da5c(행 j1 마무리), 0d1c223348107f294bdeaa7b2d9b1860e608f20a(행 j2), 9af66085b9cf6aa1ae05a76128bd1d7a7d6809f6(행 j3) | gate: PASS(행 h1), PASS(행 h2와 29c), PASS(행 i1과 i2), PASS(행 i3), PASS(행 j0, `target\gate-j0.log`), PASS(행 j1 마무리), PASS(행 j2), PASS(행 j3)

## 변경 요약

### 수정 회차(결정 39)

꾸러미 S2-C 결정 39절과 `fix.md`의 판정대로, 검토(`review.md`, `9af6608`)의 결함 F1~F42와 계약의 문제 C1~C20을 `D:\hbstudio-wt\n1`의 가지 `pkg/S2-C3m`(바탕 main `0acdb2d`, 범위 `S2-C3/scope.txt`)에서 고쳤다. 커밋 셋이다. 보고한 커밋은 다시 쓰지 않았다.

| 행 | 커밋 | 맡은 것 | gate |
|---|---|---|---|
| r1 | `7cde77e766dfa78130bca7bbc9683b3ab03bd6aa` | 계획(`hbs_plan`, `hbs_schema`), 엔진, 시뮬레이터 | PASS(`target\r1\gate1.log`) |
| r2 | `6ccdb5188af18830d2f70cd53abf4315eaad9be7` | 기록, 전송, 명령줄 | PASS(`target\r2\gate2.log`) |
| r3 | `fc29ce2914565a89d746a61056966d6861abc090` | 앞 두 행이 남긴 것(C3의 나머지, C10의 엔진 자리, F35의 엔진 문장, 엔진 시험의 둘째 쪽), 행 사이의 맞춤, F1~F42와 C1~C20의 대조 | PASS(`target\r3\gate1.log`) |

#### 결함마다 한 일

**주요**

- **F1 고침(r1).** 새 `hbs_engine/tests/stage_two/lowering.rs`: 1단계 바탕 계획은 받아지고, 꼴 하나만 다른 계획(창 안 `never`, `for`, 지연, `full`, `Action`이 아닌 자리, 창 안 `let`, 둘째 창, `Literal`이 아닌 값, 인자 있는 읽기, `Near`·`Contains`·`Matches`·`Occurs`, `watch`, 건너뜀, `on fail continue`, 두 파일 범위, `NoneDeclared`, `position` 등 약 30가지)은 저마다 `NotInThisStage`다. `build`로 닿을 수 없는 갈래 셋(벤더 동작, 앵커가 `Action`이 아닌 창, 홀로 쓴 `$name`)은 `hbs_engine.md` 16.19절에 적었다.
- **F2 고침(r1).** `fit.rs`의 선언 점검(`Declared`: safe, invoke, observe)에 넷을 더했다: 안전 동작이 아닌 `Verb::pair` 동사, 조건이 읽는 필드의 `not_known`, `[identify]`와 `destructive` 호출, 호출하는 동사를 든 `allow_unguarded`. `BySafeSide`는 두 효과를 센다. `hbs_engine.md` 16.2절의 3, 16.24절의 1. 시험 `tests/stage_two/declarations.rs`.
- **F3 고침(r1).** `SET_ONLY` 계획: `off`나 `output`에 그룹을 걸면 줄의 쓰임 없이 `NotInThisStage`, 부르지 않는 멤버의 그룹은 `Ok`.
- **F4 고침(r2).** `hbs_cli.md` 21.3절의 "받는 분류" 표(`device.event`는 `Normal`, 그 밖은 `Lossy`), 6.4절, 18절의 11, 21.8절의 8.
- **F5 고침(r2).** `limits.rs` 주석, `hbs_cli.md` 21.4절, 21.8절의 6, 15절이 단언이 보이는 것만 적는다. 단언은 그대로다. `hbs_wire.md` 17.2절 B8의 끝 문장도 같은 뜻으로 고쳤다(r2의 맞춤 2). 보장은 3단계 안전 관문의 항목이다(C11).
- **F6 고침(r2, 글).** `hbs_cli.md` 21.3절의 "중단 길", 8.5절의 새 행, 6.1절, 20.7절, 21.8절의 9. 프로세스 시험은 S2-N16a·b의 몫이다.
- **F7 고침(r1, 글).** `hbs_engine.md` 16.11절의 7과 "신원 읽기의 줄", 16.23절의 2, 16.24절의 2: 틀린 조건이 하나라도 있으면 불일치(첫 틀린 조건의 두 값), 고장 `identity_mismatch`, 끝 안전화. 16.15절에 사례 `identity_mismatch_after_unverifiable`(S2-N14 몫).
- **F8 고침(r2).** `PreconditionCause`와 `IdentityCause`에 `ReadRefused`(`read_refused`). `hbs_engine.md` 6.2절과 16.11절, `hbs_record.md` 2절, 4.3절, 18.1절, 19절. 변형 줄 `n` 55.
- **F9 고침(r1).** `hbs_sim/tests/rating_reply`가 세계 `std_supply_v1()`을 부른다: `set(31 V, 2 A)`는 `OutsideRating`, `limit` 없는 `set(31 V)`는 `Rejected`, 둘 다 세계는 그대로.
- **F10.** S2-C3m의 `b809c98`이 닫았다(이 회차는 손대지 않았다).

**경미**

- **F11 고침(r1).** 시험 `binding::values::a_temperature_held_against_a_limit_of_another_scale_is_temperature_scales`.
- **F12 고침(r1).** `hbs_schema.md` 14.1절이 실제 시험 `a_record_path_takes_every_segment_of_a_step_path`를 든다.
- **F13 고침(r1, r3).** `hbs_schema.md` 2.1절: 와일드카드는 지금 없다. r3이 14.3절의 `DiagnosticData` 문장(그 열거를 가리는 `match`의 목록)에 `hbs_cli`의 `src/diagnostic.rs`를 더했다.
- **F14 고침(r1).** 완성 표에 `groups_after_call`, `types_after_uses`, `roles_past_the_bound`(205개 가운데 200, `omitted` 5). `CompletionCase`에 `imports`, `procedures`, `registry`(새 열거 `CaseRegistry`), `text: String`.
- **F15 고침(r1).** `render`가 계획 밖의 `tests`를 `tests ? <시작>..<끝>`로 쓴다. `Closure`는 파일마다 자기 `import` 답을 지닌다.
- **F16 고침(r1).** `hbs_plan.md` 4.13.1절의 데이터 칸이 `limit-exceeded`와 `limit-negative`를 가른다. 4.12절의 머리도 맞췄다.
- **F17 고침(r1, C5와 함께).** `DiagnosticData::SafeOrder { profile, role }`. 검사 사례의 데이터, 4.12절, 4.13.1절, 4.13.2절.
- **F18 고침(r1, 글).** 프로필이 없을 때의 `stimulus-unconfirmed`와 `left-held`(4.13절, 3.6절, 15절의 69).
- **F19 고침(r2, 글).** `hbs_record.md` 4.5절과 `UnknownUnit::symbol` 주석, `hbs_wire.md` 8절, 8.1절, 16절의 35: 빈 기호와 쓰는 표가 가진 기호는 `Unencodable`.
- **F20 고침(r2).** `hbs_record.md` 14절의 29와 38, 17절, `fold.rs` 주석이 `MAX_SCOPE_DEPTH`의 이유 하나를 말한다.
- **F21 고침(r1).** `declarations::the_declarations_come_before_the_fit`가 맞지 않는 역할의 프로필을 쓴다.
- **F22 고침(r1).** `hbs_sim.md` 17절과 27절의 머리(H20~H35는 받아들여졌고 H36~H41만 기다린다), `hbs_engine.md` 16.22절의 머리, `session.rs`에서 "(question Q3)"을 뺐다.
- **F23~F28 고침(r2, 글).** `hbs_cli.md` 11.3절의 `device.mark`(F23), A9의 `try_exists`(F24), 20.14절의 넘김 목록에 `hbs_cli/tests/load`의 넷(F25), A4와 20.13절의 사슬 한계(F26), A10의 파일마다 `listed`(F27), 6.1절 0번의 "넷 다"(F28).
- **F29 고침(r1).** 선택 시험이 `misfit()`을 쓴다: 전체 선택은 `ContextMismatch`, 빈 선택은 `NotInThisStage`.
- **F30 고침(r1).** `preflight.rs`의 `as_str` 주석(층 없음, 목록 `refusals`).
- **F31 고침(r2).** `CliError::Units(WireError)`, 종료 2, `tests/exit`.
- **F32 고침(r2, 글).** `outside_region`의 `first`, `last`는 4.5절의 주소 값이다(`hbs_record.md` 18절, 19.3절의 4).
- **F33 고침(r1, r2).** `hbs_engine.md` 16.1절(`Effect::Subscribe`, `StreamItem`), `port.rs` 주석, `hbs_sim.md` 21.2절·H35·H41, `hbs_record.md` 4.2절의 `subscribe`, `event`, `resource`.
- **F34 고침(r2).** `stage2.rs`의 모듈 주석.
- **F35 고침(r2, r3).** 기록은 그대로 두고 `hbs_record.md` 16.5절에 읽기 12(r2), `hbs_engine.md` 16.11절의 "조건의 묶음"에 기본값을 채우는 규칙과 16.24절의 7(r3). `hbs_record.md` 19.3절의 7과 19.4절의 2를 맞췄다(r3).
- **F36 고침(r2).** `stream_faults.run.jsonl`의 `n` 34와 `events_stream_faults()`에 `through` 3000000000.
- **F37 고침(r2, 글).** `hbs_record.md` 16.3절 셋째 step의 한계.
- **F38 고침(r2).** `hbs_cli.md` 21.7절과 21.3절의 3, `hbs_record.md` 704행 근처의 근거.
- **F39 확인(r2).** `b809c98`이 이미 맞췄다. 줄마다 다시 견주었고 바꾼 것은 없다.
- **F40 고침(r2).** `fixtures/s2/transcripts/variants.lines` 8줄 `args`에 `ratio`(`float`), `hbs_wire.md` 20.7절과 20.11절 표. 시험은 `args`에서도 모르는 철자를 요구한다.
- **F41 고침(r1, r2).** `hbs_sim.md` 26.1절(r1)과 `fixtures/README.md` 68행(r2)에 `sim_streams`의 `rejected` 두 줄 예외.
- **F42 고침(r1, r2).** `hbs_simhost`의 시험 둘(r1), `hbs_cli/tests/run_digests`(r2), `hbs_wire/tests/reissues`(r2)가 옮겨 둔 경로 글 대신 `hbs_catalog::fixtures`의 상수와 `runs.txt`의 `type supply@1` 줄을 쓴다.

#### 계약의 문제마다 한 일

- **C1 고침(r1 계획, r2 기록, r3 엔진 시험).** 규칙(`action.rs`의 `unconfirmed`, `hbs_plan.md` 3.6절, 15절의 68, 10절), `stimulus_unconfirmed_pass.hbt`, `suite.plan` 23행과 경고 602..607, `plan_suite()`, `suite.run.jsonl`의 `n` 27과 `events_suite()`의 `notes`. r3: 엔진 시험이 두 쪽을 본다(아래 새 시험).
- **C2 고침(r1, r2).** `DiagnosticData::File { input }`, 계획 글의 ` file <번호>`, `hbs check` 줄(`diagnostic.rs`).
- **C3 고침(r2 일부, r3 나머지).** r2: 꼴(`hbs_record.md` 19.2절)과 `Profile`의 한계 노트. r3: `RefusedDiagnostic::about: Option<RefusedAbout>`(`Profile(Name)`, `SafeOrder { profile, name }`, `File(Digest)`), 호스트가 데이터마다 채움(`hbs_cli/src/run.rs`의 `refused`), 쓰기는 `Some`을 `Unencodable`로 거절하고 읽기는 세 멤버를 모르는 멤버로 알림(S2-N12까지), 기록 변형 줄 `n` 56, 문서(`hbs_record.md` 2절, 4.2절, 10절, 19절, `hbs_wire.md` 8절과 19절, `hbs_cli.md` 6.1절의 8). 결정은 `Profile`만 들지만 `SafeOrder`와 `File`도 싣는다(이유는 `hbs_record.md` 19.2절, 주도 세션이 확인한다).
- **C4 고침(r2).** `hbs_cli.md` 7.3절: 메시지 글의 기준은 `boot.messages`.
- **C5 고침(r1).** F17과 함께.
- **C6 고침(r1).** `hbs_sim.md` 21.3절(지금의 호스트가 답하는 것, 계약의 답은 S2-N15), "세계의 사건" 항목(`EventOverflow`), H31, `session.rs` 주석.
- **C7 고침(r1, r2, 글).** 사실(S2-N16b까지 호스트가 정격과 그룹을 비움)을 `hbs_sim.md` 21.3절, `hbs_cli.md` 6.5절과 11.3절, `hbs_cli/src/session.rs`에 적었다. 지시는 주도 세션의 몫이다.
- **C8.** 받아들이지 않음(결정). 손대지 않았다.
- **C9 고침(r2).** `hbs_cli.md` 20.9절과 20.15절의 26: `쓸 수 없음(이 단계에서 읽지 않음)`.
- **C10 고침(r2 기록, r3 엔진과 호스트의 자리).** r2: `StreamEvent::through: Option<LineThrough>`(`Understood`, `Raw`), 줄의 `through_raw`, 변형 줄 `n` 54. r3: 엔진의 입력 `StreamBatch::through`가 `Option<hbs_record::LineThrough>`다(`hbs_engine.md` 2절, 16.1절, 16.24절의 6). 호스트는 넘기지 않는 워터마크를 `Raw`로 준다(`hbs_cli.md` 21.3절의 5, 21.2절, 20.16절의 9, 21.8절의 2). `hbs_wire.md` 20.4절의 대응표, `hbs_record.md` 4.2절, 10절, 19.2절. 이 단계의 엔진은 `Input::Stream`을 받지 않으므로 자리만 섰다(본문은 S2-N14와 S2-N16b, 바이트는 S2-N12).
- **C11 고침(r2).** F5대로 적은 보장을 사실로 맞췄다. 3단계 관문의 목록은 주도 세션의 몫이다.
- **C12 고침(r1, r2, r3).** `hbs_engine.md` 16.1절·E3·16.14절·16.24절의 3, `port.rs`(r1), `hbs_cli.md` 21.2절·21.3절의 6·6.5절·21.8절의 10, `hbs_record.md` 4.2절(r2), `hbs_record/src/event.rs`의 `StreamEvent::at` 주석(r3).
- **C13 고침(r1).** `hbs_engine.md` 16.13절의 괄호.
- **C14 고침(r2, 글).** `hbs_record.md` 6.3절의 규칙 5와 6.5절. 옛 답을 박은 1단계 시험 둘과 fold 본문은 S2-N11의 넘김으로 이름 붙였다.
- **C15.** 받아들임. 손댈 것이 없다.
- **C16 고침(r2, r3).** `hbs_record.md` 18.5절의 1(r2). r3: 결정 34절의 9를 인용한 `hbs_plan.md` 6.3절과 16절의 3, `hbs_cli.md` 20.15절의 19와 20.16절의 1에 39절의 8이 그 꼴로 고쳤다고 적었다.
- **C17 고침(r2).** `hbs_record.md` 16.4절의 2.
- **C18.** S2-C3m이 닫았다.
- **C19 고침(r1, r2).** `a_sim_faults`의 묶음 밖 메서드는 예약한 이름 `fixture.no_such_method`(`hbs_wire.md` 12절 표, 21.1절, 21.3절), `hbs_sim.md` 26.1절.
- **C20 고침(r2).** `a_sim_faults` 14줄의 멤버를 2단계 `supply@1`에 없는 `undeclared`로.

#### 행 r3이 한 것

- **앞 행이 남긴 "남의 경로에 필요한 변경".**
  - r1의 요청 1(C1 기록 쪽), 3(`hbs check`), 5(C12·F33 문서), 6(F41 README), 7(F42 cli·wire), 8(C19)은 r2가 이미 했다. 대어 보았고 남은 것이 없다.
  - r1의 요청 2와 r2의 요청 1(C3의 나머지): 위 C3. 공개 구조체 `RefusedDiagnostic`에 필드를 더하고 `hbs_wire`의 읽기·쓰기, `hbs_cli`의 `refused`, `hbs_record`의 fixture 빌더 넷(`builders.rs`, `scenarios.rs`, `stage2.rs`, `variants.rs`)과 `tests/builders`를 한 커밋에서 맞췄다.
  - r2의 요청 2(C10이 기록에 닿지 않음): 위 C10.
  - r2의 요청 3(F35의 엔진 문장): 앞선 시도가 남긴 `hbs_engine.md` 16.11절 "조건의 묶음"의 문장과 `hbs_record.md` 16.5절의 읽기 12를 `git diff`로 읽고 맞아서 그대로 이었다. 16.24절의 7과 `hbs_record.md` 19.3절의 7, 19.4절의 2를 맞췄다.
  - r2의 요청 5(엔진 시험의 한쪽): `the_stage_two_records_name_places_of_their_plans`가 E7의 둘째 쪽을 본다.
  - 나머지 요청(정책 파일, 설계 판단, 20.16절의 9, 3단계 관문의 목록, 19.4절의 미결)은 고칠 것이 아니라 판단이라 "리드에게 요청"에 옮겼다.
- **문서끼리의 대조.** 고친 계약 문서 여덟(`hbs_plan`, `hbs_engine`, `hbs_sim`, `hbs_cli`, `hbs_record`, `hbs_wire`, `hbs_schema`, `fixtures/README.md`)에서 C1(멤버 없는 그룹), C10(넘기지 않은 워터마크), C12(`Stream::at`), C14(범위의 판정), C16(사전 점검의 거절), F19(빈 기호), F33(구독의 이름), F38(credit 없는 메시지), F41, C19의 글을 찾아 견주었다. 어긋난 곳은 C10(호스트 "넘기지 않는다"와 기록 "남는다"), C16(결정 34절의 9를 고치지 않은 채 인용한 넷), C12(`StreamEvent::at` 주석의 "hand-over instant"), F13(`DiagnosticData`를 가리는 `match`의 목록)이었고 모두 고쳤다. 대조에서 결정을 다시 해야 하는 것은 찾지 못했다.
- **F1~F42, C1~C20을 worktree에 대어 본 것.** 결함마다 자리(시험 이름, 문서의 절, fixture의 줄)를 찾아 위의 일이 트리에 있는지 보았다. 빠진 것은 C3의 나머지, C10의 엔진 자리, F35의 엔진 문장(앞선 시도가 커밋하지 않은 채 남김), 엔진 시험의 둘째 쪽뿐이었다.

#### 새 시험과 잡는 변이

r1과 r2의 줄은 두 행을 닫은 에이전트의 보고(이 행을 띄운 글에 실렸다)에서 옮겼다. 변이를 넣어 확인한 것과 추론한 것의 구별도 그 보고 그대로다.

| 행 | 시험 | 잡는 변이 |
|---|---|---|
| r1 | `hbs_engine` `lowering::a_plan_that_differs_from_a_stage_one_plan_in_one_form_is_not_in_this_stage` | 낮춤이 든 꼴 하나를 받아들임 |
| r1 | `lowering::two_file_scopes_are_not_in_this_stage` | 두 범위를 받아들임 |
| r1 | `lowering::a_role_without_the_stage_one_safe_state_is_not_in_this_stage` | `NoneDeclared`나 `position`을 받아들임 |
| r1 | `declarations::a_member_of_a_capability_group_the_run_calls_is_not_in_this_stage` | `safe = true` |
| r1 | `declarations::a_verb_of_a_state_pair_that_takes_a_holding_is_not_in_this_stage` | pair 점검 제거, 안전 동사를 잡는 것으로 셈 |
| r1 | `declarations::a_field_with_a_not_known_word_that_a_condition_reads_is_not_in_this_stage` | not_known 점검 제거, 모든 필드를 봄, `requires_fresh`를 봄 |
| r1 | `declarations::identify_with_a_destructive_call_is_not_in_this_stage` | identify 점검 제거, 효과 무시, `BySafeSide`의 한쪽만 셈 |
| r1 | `declarations::allow_unguarded_naming_a_call_is_not_in_this_stage` | 점검 제거, 동사 이름으로만 맞춤, 효과 무시 |
| r1 | `declarations::the_declarations_come_before_the_fit` | 선언 점검을 맞춤 뒤로 옮김 |
| r1 | `a_selection_that_leaves_a_test_out_is_not_in_this_stage` | 선택 점검을 맞춤 뒤로 옮김 |
| r1 | `hbs_plan` `binding::values::a_temperature_held_against_a_limit_of_another_scale_is_temperature_scales` | `TemperatureScales => PlanKind::ValueType` |
| r1 | `hbs_plan` 완성 표의 세 경우 | `complete.rs`가 들여온 파일의 그룹을 뺌 |
| r1 | `hbs_plan` render 단위 시험 둘 | `get(..).or(Some(&[]))` |
| r1 | `checks::the_roles_of_the_check_profiles_carry_the_faults_of_their_cases` | fixture의 `horn`을 `main`으로 |
| r1 | `binding::stimulus`의 셋, `checks::the_stimulus_of_the_pass_file_is_confirmed_and_that_of_the_fail_file_is_not` | 멤버 없는 그룹을 보지 않는 옛 규칙 |
| r1 | `binding::runs`의 둘, render 시험, `plan_every_form`과 `plan_texts` | `role-conflict`에 데이터 없음, 이 파일의 다이제스트 |
| r1 | `hbs_sim` `tests/rating_reply` | 정격 거부에 `Rejected`, 정격 점검이 인자 확인보다 먼저, 거부 뒤 세계가 바뀜 |
| r2 | `hbs_record` `record_answers::a_read_the_guard_refused_is_a_cause_of_its_own`, `the_tables_row_j0_added_are_closed` | `read_refused` 행이 빠지거나 틀리거나 겹침(`ReadRefused => "read_rejected"`로 확인) |
| r2 | `stage_two_runs::the_notes_of_a_verdict_line_are_in_both_forms` | 한 꼴에만 있는 주석, 다른 줄의 주석, 두 꼴에서 빠진 주석 |
| r2 | `stage_two_runs::every_armed_event_observer_carries_the_watermark_of_its_stream` | 거부된 장벽 아래 관찰자 줄의 `through`가 빠짐 |
| r2 | `stage_two_records`의 변형 줄 시험 | `Raw` 갈래가 빠짐 |
| r2 | `hbs_wire` `reissues::a_sim_faults_invokes_a_member_the_stage_two_supply_does_not_declare` | `trip`으로 되돌림, 2단계 타입이 선언한 이름, `unsupported`가 아니거나 detail이 있는 답 |
| r2 | `reissues::a_sim_faults_asks_for_a_method_outside_bundles_a_and_b` | 묶음 C의 이름(`device.kick`) |
| r2 | `reissues`의 헤더 시험 `assert_ne` | `types board_a`가 1단계 supply를 적음(변이는 넣어 보지 않았다) |
| r2 | `variants`의 두 시험 | `args`의 모르는 철자가 빠짐 |
| r2 | `hbs_cli` `diagnostic::tests::the_data_of_a_finding_ends_its_line_as_section_7_3_writes_it` | `Profile`의 한계가 빠짐, 6.9절 줄에 프로필 이름, `SafeOrder`의 이름이 빠짐, 첫 파일, 경로 대신 다이제스트 |
| r2 | `diagnostic::tests::the_earlier_file_of_a_finding_is_the_test_file_with_that_digest` | `Shown`이 시험 파일을 넘기지 않음 |
| r2 | `tests/exit`의 `Units` | 종료가 2가 아님 |
| r3 | `hbs_cli` `run::tests::a_refused_line_keeps_the_data_of_its_diagnostic`(r2의 `a_refused_line_keeps_the_limit_note_of_a_listed_profile`을 넓히고 이름을 바꿨다) | `about`이 빠지거나 다른 갈래, `SafeOrder`의 두 이름이 바뀜, `None`과 `Limit`에 지어낸 `about`, 한계 노트가 빠짐 |
| r3 | `hbs_wire` `record_answers::the_data_of_a_refusing_diagnostic_is_s2_n12s` | 데이터를 바이트에서 빠뜨리고 쓰는 쓰기(세 갈래마다), 세 멤버 가운데 하나를 알리지 않고 먹는 읽기, 멤버가 없는 줄의 바이트가 바뀜 |
| r3 | `hbs_record` `stage_two_records::variants_b_has_its_version_line_and_one_line_per_typed_variant`(57), `variants_b_hold_every_spelling_member_and_value_form_of_part_b`(진단 데이터 셋) | 빠진 변형 줄 `n` 56, 다른 갈래로 바뀐 데이터 |
| r3 | `hbs_engine` `steps::stage_two::the_stage_two_records_name_places_of_their_plans`의 둘째 쪽 | 미확인 자리에서 통과한 `never`의 주석이 빠짐. `events_suite()`의 `n` 27에서 주석을 빼어 넣어 보았고 "suite: verdict 27 passed on an unconfirmed stimulus without the note"로 실패했다(되돌렸다) |
| r3 | `hbs_engine` `stage_two::the_boundary_types_of_contract_29d`의 `LineThrough` 단언 | 묶음 B 입력의 워터마크가 `Understood`(실행 시계)가 아님, `Raw`와 `Understood`를 같은 값으로 봄 |

#### 공개 표면과 G 차선 (이 회차 전체)

- `hbs_schema::DiagnosticData`: `SafeOrder`, `File`이 더해졌다(r1). `#[non_exhaustive]`다.
- `hbs_plan::fixtures::CaseRegistry`(새, `#[non_exhaustive]` 아님), `CompletionCase`의 필드와 `text: String`(r1).
- `hbs_record::PreconditionCause`, `IdentityCause`에 `ReadRefused`(r2). 닫힌 표, `#[non_exhaustive]` 아님.
- `hbs_record::LineThrough`(새, r2), `StreamEvent::through`가 `Option<LineThrough>`(r2). `#[non_exhaustive]` 아님.
- `hbs_record::RefusedAbout`(새, r3), `RefusedDiagnostic::about`(새 필드, r3). `RefusedAbout`은 `#[non_exhaustive]`가 아니다(`hbs_record.md` 2절: 세 갈래가 진단이 한계 노트 밖에 싣는 데이터의 전부이고, `DiagnosticData`에 갈래를 더하는 계약이 여기에도 더한다).
- `hbs_engine::StreamBatch::through`가 `Option<(Nanos, ClockName)>`에서 `Option<hbs_record::LineThrough>`로(r3).
- `hbs_cli::CliError::Units(WireError)`(r2). `#[non_exhaustive]` 아님.
- G 차선 크레이트(`hbs_workspace`, `hbs_view_*`, `hbstudio`, `hbs_shell`, `hbs_ui`)와 `hbs_run_store`, `hbs_testkit`은 위 타입을 쓰지 않는다(grep). 이 worktree에서 G 크레이트는 짓지 않았다.
- `tools\policy`는 고치지 않았다.

### 행 h1

- 커밋: `5578b9052bc5dd59454d7fafd34a9fb9c89a1366` (`S2-C3: 행 h1 (계약 25의 IR: 문서, 골격, render, 계획 fixture와 .plan 글, 닫힘과 완성의 표면. hbs_schema의 Value::Unit)`). 경로 54개가 바뀌었고 그 가운데 20개가 새 파일이다. 모두 범위 파일의 경로다: `crates/hbs_plan/src/**`(`src/fixtures/checks.rs`는 만들지 않았다), `crates/hbs_plan/tests/**`, `fixtures/s2/plans/**`, `docs/interfaces/hbs_plan.md`, `crates/hbs_schema/{src,tests}`, `docs/interfaces/hbs_schema.md`. W-3 적응으로 `crates/hbs_engine/{src,tests}`와 `crates/hbs_cli/src/load.rs`도 바꿨다. 작업 트리는 깨끗하다.

**한 일**

1. **계약 25의 IR(`hbs_plan`).** 부록 A 4.1절과 계획 계약 25의 표면을 코드로 옮겼다.
   - 입력(`input.rs`):
     - `SourceFile`과 `ImportTarget`. `ImportTarget`의 갈래는 `File`, `Missing`, `CaseMismatch`, `NotText`, 결정 23절 10의 `PathForm`, `Unreadable`, 골격의 `NotInThisStage`다.
     - `DutInput`, 그리고 `Listed`(`Profile`과 `NotLoaded{name, reason}`, OD-69 (a)).
     - `PlanInput{files, pack_groups, registry, dut: Option, listed}`(OD-70 (a)).
   - 계획(`plan.rs`):
     - `Plan`이 가진 것: 파일들, 프로필, 역할, `FileScope`, 테스트, 슬롯, 다른 파일의 진단.
     - `RunnablePlan`에 `images`와 `with_images`를 더했다.
     - `PlanRole`에 `position`과 `RoleSafe`(`Reach`/`Nothing`/`NoneDeclared`), `reach()`를 더했다.
     - `PlanTest`에 머리 일곱 필드를, `SourceMap`에 `file`을 더했다.
   - 노드(`node.rs`):
     - `PlanNodeKind`는 갈래 열셋이다.
     - 새 타입: `PlanCall`/`CallOrigin`, `PlanStart`, `PlanLet`, `WindowAnchor`, `WindowEntry`, `ObservedSource`/`ObservedReading`, `PlanValue`(`Literal`/`Dut`/`Slot`/`Default`), 슬롯 타입들.
     - 넓힌 것: `Invoke`(`vendor`, `windows`), `PlanWindow`, `ObserveMode::Never`, `Observer`(`hold`, `stimulus_unconfirmed`), `PlanTestExpr` 넷.
   - `limits.rs`, `closure.rs`, `complete.rs`, `preflight.rs`를 새로 두었다.
     - 골격(S): `close_imports`, `complete`, `preflight`, `build_run`.
     - 실제 본문: `listed_profiles`.
   - `PlanKind`에 계약 25의 종류 마흔셋과 `not-in-this-stage`를 더했다. `severity()`를 공개했다.
2. **`build`.** 1단계 결합을 넓힌 IR 위에서 그대로 한다(W-1).
   - 값은 `Literal`이다. 시간은 쓴 그대로의 양이고, ns 정수배 검사는 그대로다.
   - 프로필이나 파일이 없는 입력에는 단계 골격 계획(`not-in-this-stage` 하나)을 준다.
   - 맨 앞 매개변수를 선언한 동작(계약 24)의 맨 앞 값은 `not-supported-yet`이다. 1단계 입력의 답은 그대로다.
3. **`render`(실제).** `hbs-plan 1`을 쓴다. 문법은 `hbs_plan.md` 5절에 있다.
4. **fixture.**
   - 2단계 시나리오 열 개의 `plan_<id>()`, `runnable_<id>()`(`demo_fan_limit`은 빼고), `TEXT_PLAN_<ID>`를 두었다. 시나리오는 s1_boot, s2_flash, s3_cycle, suite, stream_faults, pair, ex_boot_ecu_a/b, demo_fan, demo_fan_limit이다.
   - `fixtures/s2/plans/<id>.plan` 열 개를 손으로 썼다.
   - 1단계 fixture 아홉은 넓힌 IR로, 내용은 그대로 다시 썼다.
   - `completion_cases()`(경우 아홉)와 `plan_every_form()`을 더했다.
5. **새 시험.**
   - `tests/plan_texts/`: `render`가 `.plan`과 바이트로 같은지, 파일의 꼴, 계획 글의 모든 꼴.
   - `tests/stage2_fixtures/`: runnable, 단계 참조와 원천이 같은 줄인지, 슬롯, 파일 범위, 역할, 경로.
   - `tests/skeleton/`: 골격 다섯 자리, 소스에서 골격 표식의 위치, `listed_profiles`, `with_images`, 종류 표.
   - `tests/completion_table/`: 표를 std 타입 파일과 `ecu_a`에 견준다.
   - 단위 시험: `src/plan.rs`, `src/render.rs`.
6. **`hbs_schema`(넓힘 1).** `Value::Unit(Unit)`을 더했다.
   - `unit.rs`의 주석과 `hbs_schema.md` 4.1절, 4.6절, 13.1절의 `demo.speed`를 `acme.speed`로 바꿨다(L-7).
   - 6절의 `Unit` 행, 12절, 2.1절, 14.1절을 고쳤다.
   - 시험 `tests/surface/a_unit_value_is_equal_only_to_the_same_unit`을 더했다.
7. **넘어온 것.**
   - 결정 9절 행 b의 9와 16절: `hbs_plan.md` 4.12절에 같은 철자를 가르는 법과 S2-N9a의 정리를 적었다. 사례 `later_forms_have_the_script_findings_only`의 이름을 `later_forms_are_not_supported_yet_by_the_binding`으로 바꿨다. 기대는 그대로다.
   - 결정 11절의 `+-` 줄: `hbs_plan.md` 11절을 고쳤다.
   - 결정 11·14·15절: `action.rs`와 `value.rs`의 `QuantityError` 와일드카드를 없앴다. 대신 종류 `temperature-scales`, `tolerance-below-zero`, `ratio-of-temperature`를 둔다. 낡은 주석도 고쳤다.
   - 결정 23절 7: `PlanValue::Default`를 두고 3.4절에 적었다. 2단계 fixture의 `mask`와 `verify`가 이것을 가진다.
   - 결정 23절 8: `operand-not-allowed` 행에 적었다.
   - 결정 23절 10: `ImportTarget`의 두 갈래와 종류 `import-path`, `import-unreadable`.
   - 결정 24절 7: `safe-word-unknown`의 두 뜻을 가르는 법을 적었다.
   - S2-C2 검토 F15: `hbs_schema.md` 8.3절을 고쳤다.
8. **W-3 적응.**
   - `hbs_engine/src/fit.rs`가 계획을 엔진 자신의 1단계 모양으로 낮춘다. 1단계 밖의 꼴은 `ContextMismatch`로, 1단계와 같다. `run.rs`와 `judge.rs`는 `use`와 이름만 바뀌었다.
   - 시험 적응: 엔진의 `tests/steps`, `tests/lines`. `hbs_cli/src/load.rs`. `hbs_plan`의 `tests/{support,scenarios,properties,handover,nodes,cases}`.

**계획과 달라진 곳과 이유**

1. **`PlanInput::pack_groups`.** 레지스트리에는 팩 그룹의 줄이 없고 `CommandDef`만 있다. 그래서 입력이 명령 파일을 함께 받는다.
2. **여러 파일의 실행.** `build_run(&[PlanInput])`(골격)로 한다. `Plan::scopes()`와 `FileScope::tests`가 있고, `tests()`는 모든 범위의 테스트를 차례로 준다.
3. **`let`.** 관측 대신 원천(`ObservedSource`)을 가진다.
4. **`PlanSlot`.** `step`과 `source`를 가진다.
5. **`PreflightKind`.** `PlanHasErrors`를 뺐고 `ImageUnreadable`, `DriverNotEnabled`를 더했다.
6. **`CandidateKind`.** `Reference`와 골격의 `NotInThisStage`를 더했다. 골격은 값으로 보인다.
7. **두 판단(3.6절, 4.13절).** `stimulus_unconfirmed`와 `left-held`를 정했다. 그 결과 `suite` 17행에 `left-held`, `stream_faults` 38행과 `demo_fan` 16행에 `stimulus-unconfirmed` 경고가 하나씩 생긴다. F30은 `demo_fan`에 경고가 없다고 보았다.
8. **1단계 fixture의 `effective_period`.** `None`이다. 1단계의 결합은 이 값을 내지 않는다.
9. **엔진의 `NotInThisStage`.** 엔진 계약(29d)의 일이라 이 행에서는 하지 않았다.
10. **완성 표.** 줄 머리의 키워드 경우는 없다. 키워드의 목록과 차례가 정해지지 않았다.

`hbs_plan.md` 15절의 26~43에 근거와 함께 적었다.

### 행 h2, 29c

- 커밋: `75c8efabc1947cdaf9b7a1d7f6562f4a095f39a6` (`S2-C3: 행 h2와 29c (계약 25의 검사 fixture와 기대 진단, 1단계 계획 fixture의 2단계 짝. 기록 쪽의 넓힘: 글을 지닌 값, as의 철자 둘, 머리의 선택과 이미지 해시)`). 부모는 행 h1의 `5578b90`이다. 경로 150개(새 파일 115개)이고, 모두 두 단위의 소유 경로 안이다. gate Paths 단계는 base 이후 197개를 모두 허가했다. 작업 트리는 깨끗하다.
- 닫는 에이전트가 고친 것: 없다. `fmt --all`은 아무것도 바꾸지 않았고 핵심 gate는 첫 회에 통과했다. `git status`의 바뀐 경로 44개(수정 35, 새 9)는 모두 아래 소유 경로 안이었다. `hbs_plan.md`의 차이는 4.13절(443~612행) 안에만 있다.

**단위 h2가 한 일 (계약 25의 검사)**

1. **검사 사례.** `fixtures/s2/checks/`에 검사 종류 35개마다 `<줄기>_pass.hbt`, `<줄기>_fail.hbt`, `<줄기>_fail.diag`(모두 105개)를 손으로 썼다. 줄기는 종류 이름의 `-`를 `_`로 바꾼 것이다. 실패 파일은 실패하는 자리 하나만 담고, 통과 파일은 진단이 없다.
2. **검사 프로필 둘.** `fixtures/s2/checks/duts/check_roles.dut.toml`, `check_order.dut.toml`. 프로필이 잘못을 지닌 사례(`limit-unbound`, `unguarded-not-allowed`, `safe-word-*`, `safe-order-*`)가 쓴다.
3. **오류 말뭉치.** `fixtures/s2/errors/boot.diag`, `cycle.diag`(스크립트 줄 `ERRORS_*_SCRIPT_DIAG` 그대로와 결합 줄. 결정 9절 행 b의 6: `boot.diag`의 세 스크립트 줄, 21행의 `path-needs-raw`, 6행의 `unresolved`), `boot.messages`(첫 줄 `hbs-messages 1`, 설계 6.9절의 열 줄, 줄 꼴은 `hbs_cli.md` 7.3절의 것이고 경로 자리는 파일 이름).
4. **fixture 코드.** 새 `crates/hbs_plan/src/fixtures/checks.rs`: `check_cases()`, `error_corpus()`, `CheckCase`, `CorpusFile`, `Expected`, `At`, `CheckProfile`, `dut_check_roles()`, `dut_check_order()`, `TEXT_ERRORS_BOOT_DIAG`, `TEXT_ERRORS_CYCLE_DIAG`, `TEXT_ERRORS_BOOT_MESSAGES`, `TEXT_DUT_CHECK_*`, 그리고 1단계 계획의 2단계 짝(OD-20 (b)) `plan_/runnable_{pass,fail_current,fail_teardown,foreign_setpoint,sim_lost}_s2()`. `src/fixtures/mod.rs`에 `mod checks;`, `pub use`, 문서 주석 줄.
5. **시험.** 새 `crates/hbs_plan/tests/checks/mod.rs`(19개), `tests/hbs_plan.rs`에 `mod checks;`와 문서 주석. 보는 것: `.diag`가 손으로 쓴 표를 바이트로 센 것과 같다. 해석기가 검사 파일에 진단을 내지 않고 말뭉치에는 계약 22의 스크립트 줄만 낸다. 지금의 1단계 `build`가 이미 그 답을 내는 파일 36개에서 표와 같다. `boot.messages`가 설계 6.9절의 글이고 그 위치와 종류가 말뭉치의 진단이다. 두 프로필 파일의 키와 범위가 fixture 값과 같다. 짝의 실효 주기, `needs-hold`, `energize-unset`의 자리를 규칙에서 다시 세어 맞춘다. 단위가 변이 셋(`boot.messages`의 `(6행)`→`(12행)`, `k1`의 `safe` 범위 끝 1바이트, pass 짝 9행의 실효 주기 100 ms)을 넣어 잡히는 것을 보고 되돌렸다.
6. **문서.** `hbs_plan.md` 4.13절을 4.13.1~4.13.7로 다시 썼다(검사마다의 규칙, 사례 파일과 입력, 말뭉치와 `boot.messages`, 짝, 사례가 없는 검사, fixture와 시험, 정한 것). 행 h1의 판단 셋(`left-held`, `stimulus-unconfirmed`, `window-from-send`)은 결정 29절의 3대로 그대로 두었고, `left-held`에서 무엇이 잡고 놓는지는 `Verb::pair`로 적었다.

**단위 29c가 한 일 (결정 23절의 넓힘 2~6)**

1. **글을 지닌 값(넓힘 2, 결정 23절의 3).** 새 `crates/hbs_record/src/value.rs`: `UnknownUnit { value: Decimal, symbol: String }`, `LineValue { Known(Value), UnknownUnit(..) }`, `LineQuantity { Known(Quantity), UnknownUnit(..) }`, `LineLimitNote`(`LimitNote`의 기록 쪽 짝). 각각 `From`과 `known()`. 기록 줄의 모든 값 자리(`ActionEvent`·`ReadEvent`의 `args`, `ReadValue::value`, `VerdictEvent::value`, `IterInfo::vars`, `LetEvent::value`, `StreamItemLine`의 `data`)와 양 자리(`LimitRefusal`의 세 갈래, `below_min`, `RefusedDiagnostic::exceeded`)를 바꿨다. 읽기와 쓰기의 본문은 S2-N12다: 그때까지 읽기는 W-2 (a)대로 `WrongType { field: "unit" }`을 지키고, 쓰기는 `UnknownUnit`을 `Unencodable`로 거절한다(`hbs_record.md` 4.5절, `hbs_wire.md` 8.1절).
2. **`as`의 `path`, `role`(넓힘 3, 결정 23절의 5).** `hbs_wire::device::ValueKind`에 `Path`, `Role`. `ALL`은 일곱. 이미지 값도 `path`다. 이 판은 `as`를 쓰지 않으므로 바이트는 그대로다.
3. **머리 멤버(넓힘 4, 결정 23절의 6).** `Header::selection: RunSelection { tests, tags }`(`is_empty`, 비면 줄에서 멤버 없음), `Header::images: Vec<ImageRef { name, input }>`(해시를 낸 이미지만). 줄 꼴은 `selection`? {`tests`, `tags`}, `images`? [{`name`, `in`}]. 이 판은 담긴 것을 `Unencodable`로 거절하고 읽을 때 모르는 멤버로 알린다. 채우는 것은 행 i3(계약 50)의 몫으로 적었다.
4. **`MAX_SCOPE_DEPTH`(넓힘 5, 결정 24절의 10).** 계약 25의 가장 깊은 계획: 테스트 1, `step` 1(`step-in-step`이 막는다), 호출 8, 반복 8. `MAX_LOOP_DEPTH`를 펼친 계획에서 호출 너머까지 세면 18겹으로 64가 충분하다. 파일마다 따로 세면 1+1+8+9×8 = 82겹으로 모자란다. 이 셈을 `fold.rs` 주석과 `hbs_record.md` 14절 38행에 적었고 값은 64 그대로다(요청 9).
5. **`with_units` 문제의 자리(넓힘 6, 결정 24절의 9).** 기록의 오류가 아니다. 머리 읽기는 선언을 거르지 않고 쓴 그대로 `units`에 두고, 보여 주는 쪽이 `unit_table(&header)`의 문제를 머리 곁에 보인다. 그 기호를 쓰는 값은 `UnknownUnit`으로 남는다. 저장소는 새 표면을 두지 않는다(`read_run`의 머리에서 같은 목록이 다시 나온다).
6. **하류 리터럴(W-3).** `hbs_engine` `src/{run,judge,guard}.rs`(`run.rs`에 새 `line_args`), `tests/{guard,lines,steps}`, `hbs_cli/src/run.rs`(머리 리터럴, `exceeded`), `hbs_run_store` `src/units.rs`, `tests/append`.
7. **문서.** `hbs_record.md`: 머리, 1, 2, 4.1, 4.2, 4.5(다시 씀), 6.1, 6.4, 8~12절, 14절 35~40행, 새 17절. `hbs_wire.md`: 머리, 1, 2, 4.1, 8, 8.1, 10, 12절, 16절 27·28행 고침과 35~38행, 새 18절.
8. **새 시험.** `hbs_record/tests/line_values`(5개: `From`과 `known`, `LineLimitNote`가 멤버를 옮김, `RunSelection::is_empty`, `UnknownUnit` 값의 줄이 같은 결과로 접힘, 선택과 이미지 해시가 든 머리가 같은 결과로 접힘). `hbs_wire/tests/line_values`(4개: 머리 두 멤버의 쓰기 거절, 읽을 때 모르는 멤버, `UnknownUnit` 쓰기 거절 다섯 자리, `path`·`role` 값의 쓰기 거절). 잡는 변이는 각 시험의 주석에 있다. 변이를 실제로 돌려 보지는 않았다.
9. `tools/policy/wire-fields.txt`는 고치지 않았다: 새 멤버 이름(`selection`, `tests`, `tags`, `images`)이 일반 낱말이라 `wire-keys.txt`의 몫이다(요청 8).

**고친 1단계·1부·2부 시험(수용 기준 2)**

- 기대가 바뀐 것은 하나다: `hbs_wire/tests/bundle_b`의 `log_levels_and_value_kinds_are_closed_tables`. `ValueKind`의 표가 일곱이 되었고, 철자가 아닌 글의 목록에서 `path`, `role`을 빼고 `Path`, `image`, `unit`을 넣었다. 근거는 결정 23절의 5(지시의 "결정 23절의 넓힘" 3).
- 기대 없이 리터럴만 바꾼 것(W-3, 지시의 "결정 23절의 넓힘" 2~4가 깨는 하류): `hbs_record` `tests/{builders,later_forms,spelling,support/record}`, `hbs_wire` `tests/{generated,lines,widened}`, `hbs_engine` `tests/{guard,lines,steps}`, `hbs_run_store` `tests/append`.
- `hbs_plan`의 1단계 시험은 바꾸지 않았다(`tests/hbs_plan.rs`에 새 모듈 줄만).
- gate의 tests 단계: 결과 줄 50개, 통과 1640(행 h1의 1612에서 +28), 실패 0, 무시 0. `hbs_cli`의 lib 시험도 돌았다(gate가 `hbs_simhost`, `hbs_testkit`의 bin을 먼저 지었다).

**계획과 달라진 곳과 이유**

단위 h2:

1. **사례 단위.** 설계 5장의 행마다가 아니라 검사 종류마다 사례 하나(35개)다. 부록 A 4.4절의 "행마다 셋"과 "실패 파일은 실패하는 줄 하나만"을 함께 지키려면 이렇게 해야 한다.
2. **사례가 없는 검사 둘**(4.13.5절). `vendor-action`: 벤더 동작의 선언이 열린 결정(OD-44 (c))이라 레지스트리에 벤더 동작이 없고 풀리는 줄도 없다. 모델 조건이 사건을 읽는 `operand-not-allowed`(결정 23절의 8): 계약 25의 표면에서 모델이 닿는 곳은 `preflight`뿐이고 그 답은 진단이 아니라 `Refusal`이며, `build`의 입력에는 모델이 없다. 지어내지 않았다(요청 1).
3. **2단계 짝은 다섯이다.** 계약 25의 검사가 계획을 바꾸는 pass, fail_current, fail_teardown, sim_lost, foreign_setpoint만 두었다. 나머지 넷(limit_static, nothing, no_verdict, peer_faults)은 2단계에서도 그대로 참이라 짝을 두면 중복이다. (계획 OD-20은 "여덟"이라 했고 행 h1이 다시 쓴 1단계 계획 fixture는 아홉이다.) 입력은 1단계 fixture와 같다(`registry_std()`, `board_a`). 바뀌는 것: `effective_period`(관측자 둘이면 200 ms, 하나면 100 ms), `needs-hold`(pass 9행, fail_current 9행, fail_teardown 18행), `energize-unset`(foreign_setpoint 4행).
4. **말뭉치에 설계 6.9절 밖의 줄 넷.** 정한 규칙대로라면 나온다: `boot.hbt` 6행 `box`의 `role-undeclared`(`ecu_a`에 역할 `box`가 없고 1단계 결합도 이 진단을 낸다), `boot.hbt` 11행 `main.on`과 15행 `ign.close`, `cycle.hbt` 8행 `main.on`의 `left-held`(놓는 줄이 없다). 말뭉치 `.hbt`는 계약 22의 것이고 범위 밖이라 고치지 않았다(요청 2).
5. **`boot.messages`의 글 하나가 6.9절과 다르다.** `dut-value-missing`의 `(12행)`이 말뭉치의 `duts` 줄인 `(6행)`이다(OD-25 (a): 위치는 말뭉치의 것). `(빠른 수정)`은 메시지 글에 넣었다.
6. **4.13.7절에 정한 읽기 11개**(확인 요청 4). 주요한 것: `energize-unset`은 노드가 없는 설정 줄(값이 묶이지 않은 줄)도 앞선 설정으로 센다(그래서 `boot.hbt` 11행에 이 경고가 없다). `safe-order-incomplete`는 역할이 쓸 수 있는 동작(기본 동작과 DUT 역할의 `needs`가 든 그룹의 동작)만 본다(행 h1의 `s2_flash`, `ex_boot` 계획에 진단이 없는 것과 맞다). `feature-missing`은 목록의 프로필이 다 적재되었을 때만 서고 실행의 프로필 때문에 건너뛴 테스트에도 선다. 그 밖에 노드가 남는지, `call`·`start`·읽기 줄의 범위, `within D .. T`의 길이를 T − D로 보는 것.

단위 29c:

1. **"값"을 넓게 잡았다.** 값 자리만이 아니라 한계 항목의 양 자리(`LineQuantity`, `LineLimitNote`)에도 글을 지닌 값을 둔다. 팩 한계 종류의 거부(`demo_fan_limit`의 `exceeded`, rpm)도 팩 단위의 양을 지니므로 한 자리라도 빠지면 그 자리에서 줄 오류가 난다.
2. **`UnknownUnit`의 수는 `Decimal`이다.** 글로 두는 것은 기호뿐이다. 수까지 글로 두면 표준 글이 아닌 수가 다른 바이트로 다시 쓰인다.
3. **빌더의 인자는 `Value`, `LimitNote` 그대로다.** 빌더가 `Known`으로 싼다(W-3).
4. **쓰기 거절 글 하나.** `Bytes`, `Address`, `Path`, `Role`의 거절 글이 "이 판이 모르는 값"에서 "`as`가 붙는 값, 아직 쓰지 않음"으로 바뀌었다(둘 다 `Unencodable`, 모두 1단계 입력이 아니다). `Int`, `Bool`, `Text`의 글은 W-1 때문에 그대로다.
5. **지시 밖이지만 범위 안의 수정 하나.** 증명 규칙 L-7(src가 데모 팩을 이름 짓지 않는다) 때문에 `hbs_run_store/src/units.rs`의 시험 모듈에서 `demo`/`demo.speed`를 `alpha`/`alpha.speed`로 바꿨다. 그 함수의 주석은 "표에 빠진 기호는 그 기호를 쓰는 값에서 보인다"는 새 규칙에 맞췄다(확인 요청 7).

**주도 세션에 넘길 요청**

단위 h2에서:

1. **`operand-not-allowed`(결정 23절의 8).** 모델 조건이 사건을 읽는 경우를 어느 함수가, 어느 파일 범위의 진단이나 거절로 내는지 정해 달라. 정해지면 사례를 쓴다.
2. **말뭉치의 6.9절 밖 줄 넷**을 받을지 정해 달라. 받지 않으면 계약 22의 `boot.hbt`, `cycle.hbt`를 고쳐야 한다. 단계 끝 문서 손질에서 설계 6.9절 목록을 말뭉치에 맞추고 `(12행)`을 `(6행)`으로 맞춰 달라.
3. **메시지 글의 주인.** `boot.messages`가 고정한 글과 지금 코드의 글이 다르다: 스크립트 층의 셋(`tab-in-line`, `window-not-attached`, `orphan-indent`)은 `hbs_script` `src/kind.rs`의 글과, 결합 층의 일곱은 줄의 이름이 들어가는 꼴이라 `hbs_plan` `src/kind.rs`의 고정된 글과 다르다. S2-N9b와 S2-N16a 전에 맞출 주인을 정해 달라.
4. **4.13.7절의 읽기 11개**를 확인하고 `hbs_plan.md` 15절 표(44번부터)에 옮겨 달라. 12.1절, 12.2절, 13.3절이 4.13.6절을 가리키게 하는 것도(이 행은 4.13절만 고쳤다).
5. **행 j3에 넘길 것.** `fixtures/README.md`에 `fixtures/s2/checks/duts/*.dut.toml`(주인 25, `dut_check_*`와 견준다), `boot.messages`의 꼴, 짝의 이름 `plan_<id>_s2()`/`runnable_<id>_s2()`.
6. **행 j3과 S2-N16b에 넘길 것.** 2단계 std 팩으로 지으면 `peer_faults` 6행 `main.on`에 `left-held`가 선다(`registry_std()`의 `supply@1`에는 `pair`가 없어 1단계에서는 안 선다). 그래서 `a_peer_faults`의 stderr 기대가 바뀐다.
7. **정리.** `tests/skeleton/mod.rs`(행 h1)가 골격 표식을 찾는 파일 목록에 `fixtures/checks.rs`가 없다(이 파일에 표식은 없다).

단위 29c에서:

8. **`wire-keys.txt`.** 병합 뒤 `selection`, `tests`, `tags`, `images`를 더해 달라(결정 23절의 17과 같은 방식). 일반 낱말이라 `wire-fields.txt`에는 두지 않았다.
9. **반복 깊이.** `hbs_plan.md`(계약 25)에 `repeat-limit`의 `MAX_LOOP_DEPTH`가 펼친 계획의 깊이(호출 너머)를 센다고 적어 달라. 아니면 64 < 82다. S2-N9a가 이 읽기를 시험하고, S2-N11이나 두 상수가 함께 보이는 크레이트에서 `MAX_SCOPE_DEPTH >= 2 + MAX_CALL_DEPTH + MAX_LOOP_DEPTH`를 컴파일 때 단언하면 좋겠다(`hbs_record`는 `hbs_plan`을 보지 못한다).
10. **`Value::Unit`의 기록·전송 철자.** 정해지지 않았다(`hbs_wire.md` 16절 28행, `hbs_record.md` 14절 39행). 읽기 인자 `unit`이 `read` 줄이나 묶음 A의 `args`에 설 수 있다. 예: `as: unit`.
11. **S2-N12 지시에 넣을 것.** 1단계 시험 `hbs_wire/tests/lines`의 `a_value_is_a_quantity_of_the_product_table_or_a_word`가 박아 둔 기호 `Volt`, `v`, `mV2`의 `WrongType`을 W-2 (a)의 넘김으로 `UnknownUnit` 기대로 바꾼다(빈 기호의 답은 그대로). 머리를 읽을 때 `units`를 거르지 않는다. `tests/line_values`의 거절 시험을 본문 시험으로 바꾼다.
12. **`hbs_run_store.md` 13절 14행**(범위 밖)을 `hbs_record.md` 4.5절의 자리(머리와 `UnknownUnit`)에 맞춰 달라.
13. **확인할 결정.** `path`, `role`이 한 표(`ValueKind`)여서 묶음 A·B의 `as`에도 선다. `images`는 해시를 낸 이미지만 든다. `selection`은 `Option`이 아니고 비면 "선택 없음"이다. 위 "달라진 곳" 29c의 5(`units.rs`의 `demo` → `alpha`).
14. **행 i1·i3과 겹친 파일.** `hbs_engine` `src/run.rs`(새 `line_args`), `judge.rs`, `guard.rs`와 `hbs_cli` `src/run.rs`(머리 리터럴, `exceeded`)를 이 행이 고쳤다. 그 행들은 이 커밋 위에서 일한다.

**확인하지 못한 것**

- 검사 파일 70개 가운데 34개, 말뭉치의 결합 줄, 짝은 계약 25의 `build`가 아직 없어 실제로 지어 보지 못했다(S2-N9b가 닫는다). 두 검사 프로필은 base에 2단계 프로필 복호(S2-N7)가 없어 `hbs_bench`로 복호해 보지 못했고 글 단위 시험으로만 맞췄다. `hbs check`의 출력은 S2-N16a의 몫이다.
- G 크레이트는 빌드하지 않았다. G 크레이트 가운데 `hbs_record`나 `hbs_wire`에 의존하는 것은 없다(단위 29c가 매니페스트에서 확인). `hbs_plan`에서 이 행이 바꾼 것은 더한 것(fixture와 시험 모듈)뿐이라 그것을 의존하는 G 크레이트(`hbs_view_source`, `hbstudio`)를 깨지 않을 것으로 보지만, 전체 gate는 주도 세션의 몫이다.

### 행 i1, i2

- 커밋: `4c43f0987c8d1068bc4c03646e9b339553c33e13` (`S2-C3: 행 i1과 i2 (29d 엔진 경계, 29e 시뮬레이터 호스트와 띄우는 인자)`). 부모는 행 h2와 29c의 `75c8efa`다. 경로 18개가 바뀌었다(수정 17개, 새 파일 1개: `crates/hbs_engine/tests/stage_two/mod.rs`). gate Paths 단계는 base 이후 213개를 모두 허가했다. 작업 트리는 깨끗하다.
- 두 단위(i1, i2)가 작업 트리에 남긴 변경을 닫는 에이전트가 읽고, 갈래 하나를 더하고, gate를 돌려 커밋했다. 두 단위의 보고 원문은 `D:\hbstudio-wt\coord\packages\S2-C3\units-i1-i2.md`에 있다.

**닫는 에이전트가 본 것과 고친 것**

1. **경로.** `git status`의 바뀐 경로 17개(수정 16, 새 1)는 모두 두 소유 안이었다.
   - 행 i1: `crates/hbs_engine/{src,tests}`, `docs/interfaces/hbs_engine.md`, `crates/hbs_cli/src/session.rs`(차이는 `OpenedRole` 리터럴의 두 필드와 그 주석뿐이다).
   - 행 i2: `crates/hbs_simhost/src`의 `args.rs`, `session.rs`, `text.rs`, `crates/hbs_simhost/tests/premises/mod.rs`, `docs/interfaces/hbs_sim.md`. 그 문서의 차이는 17~27절 안에만 있다(첫 덩이가 옛 922행이고 17절은 916행에서 시작한다. 옛 문서의 끝 절이 27절이다). `hbs_simhost/src/text.rs`의 `SimError::NotInThisStage` 갈래 줄(S2-N10의 것)은 건드리지 않았다.
2. **고친 것(W-3의 하류 적응).** `crates/hbs_cli/src/text.rs`의 `engine()`에 `EngineError::NotInThisStage` 갈래 하나를 더했다.
   - 글: `hbs: 쓸 수 없음(이 단계에 없음): 이 단계가 돌리지 않는 실행`. 꼴은 같은 파일의 다른 단계 표지 줄(`StoreError`, `WireError`, `FoldError`의 `NotInThisStage`)을 따랐다: 주석이 계약 절을 가리키고 `hbs_cli.md`의 행이 행 i3의 몫이라고 적는다. 기록 경로가 없는 엔진 오류라 `<기록>:` 자리가 없다(같은 함수의 다른 세 줄과 같다).
   - 그 글을 고정하는 시험은 더하지 않았다(이 행의 `text.rs` 경로는 그 갈래 줄이다). 요청 i1-1.
   - `docs/interfaces/hbs_engine.md` 16.21절의 둘째 줄("그 파일과 `hbs_cli.md` 8.4절의 행은 행 i3의 몫이다")을 이 사실에 맞췄다: 갈래는 이 행이 더했고, 글을 고정하는 시험과 8.4절의 행은 행 i3의 몫이다.
3. `.\tools\cargo.ps1 fmt --all`을 돌렸다. `clippy -p hbs_cli --all-targets --all-features --locked -- -D warnings`가 통과했고, 핵심 gate가 첫 회에 통과했다.

**단위 i1이 한 일 (29d 엔진 경계)**

1. **표면(`src/port.rs`, `src/engine.rs`, `src/lib.rs`).**
   - `OpenedRole`에 `ratings: Vec<Rating>`, `groups: Vec<Name>`.
   - 새 타입 `StreamItem`, `ItemIn`(`Understood`, `Raw`), `StreamBatch`. `Input`에 `Subscribed`, `Marked`, `Stream`, `Effect`에 `Subscribe`, `Mark`, `Capture`. 스트림 이름은 `hbs_record::StreamRef`다(계획 2절의 13).
   - `EngineError::NotInThisStage`. `Effect`의 `#[expect(clippy::large_enum_variant)]`를 뺐다(`Capture`도 `EventBody`를 지녀 그 lint가 더 나지 않는다).
2. **골격(`src/fit.rs`, `src/run.rs`, `hbs_engine.md` 16.2절).**
   - 계약 25의 꼴: `fit.rs`의 `later`가 `NotInThisStage`이고 역할을 대지 않는다(결정 29절의 1).
   - 새 `declarations_in_this_stage`: 프로필이 `safe_order`를 선언했거나, 실행이 부르는 멤버(동작, 그 `requires_fresh` 읽기, 읽기, 안전 동작, 확인 읽기)가 능력 그룹에 들면 `NotInThisStage`다. 3절의 맞춤(`ContextMismatch`)보다 먼저 돈다.
   - `Started`: 4.4절 규칙을 먼저 보고, 그다음 `ratings`나 `groups`가 빈 목록이 아니면 `NotInThisStage`다. 거부한 `Started`는 엔진을 시작하지 않은 채로 둔다.
   - 묶음 B의 세 입력은 `Finished` 전의 어느 때든(`Started` 전에도) `NotInThisStage`다. `Finished` 뒤는 `AlreadyFinished`다.
3. **시험.**
   - 1단계 시험 셋(`tests/harness`, `tests/inputs`, `tests/surface`)의 `OpenedRole` 리터럴에 빈 `ratings`와 `groups`만 더했다. 기대는 그대로다(W-3, `step0.md` 6절의 i1).
   - 새 `tests/stage_two/mod.rs`(시험 일곱, `tests/hbs_engine.rs`에 등록): 2단계 시나리오 아홉의 runnable 계획이 `NotInThisStage`, 단계의 답이 맞춤보다 먼저, `safe_order`, 부르는 그룹 멤버(부르지 않는 멤버는 상관없음), 정격이나 그룹을 알린 `Started`, `pass`의 모든 걸음에 끼운 묶음 B의 입력이 줄을 바꾸지 않음, 새 타입의 필드와 파생. 잡는 변이는 `hbs_engine.md` 16.19절의 표에 있다.
4. **`hbs_cli`.** `src/session.rs`의 `OpenedRole` 리터럴에 빈 `ratings`와 `groups`와 주석(1단계 호스트는 열기 답의 두 멤버를 읽지 않고 1단계 시뮬레이터는 둘 다 비워 보낸다. S2-N16b가 `ratings_from_wire`와 `Endpoint::groups`로 짓는다).
5. **문서(`hbs_engine.md`).** 1~15절의 해당 줄(상태 줄, 2절의 표면과 표, 3절의 나중 꼴이 이제 `NotInThisStage`, 4.4절, 8절의 7, 10절의 두 표, 15절의 29행)과 새 16절(소절 22개): 넓힌 표면, 골격의 자리 전부(엔진이 계획을 1단계 모양으로 낮춘다는 것, 결정 29절의 1과 행 h1 요청 9), 구동 모델, E1~E10과 시뮬레이션 실행만의 이름 붙은 예외, L1~L5, W, T, X, S(OD-66과 선택), H1~H5, 안전 동작이 아닌 동작이 켠 것을 3단계 안전 관문의 항목으로 이름 붙임(결정 25절 F2, 지시의 "행 i1" 둘째 항목), 2단계 가드(차례와 일곱 걸음, 영역, 신원 OD-67 (a), 값), 끝 안전화(`safe_order` OD-65 (a), 보내는 것이 없는 역할 OD-64 (a), 모름 낱말의 행), 판정 줄 표의 더한 행, 쌍둥이 포트의 스트림, 프로세스 없는 사례(부록 C 3.4.4절과 계획 1.4절, 더해 `rating_refused`), 보장, 가정하면 안 되는 것, 없는 것, 시험과 변이, 정해지지 않은 것, 하류 적응, 더 정한 것 15행. `OpenedRole::ratings`의 출처(`ratings_from_wire`의 `Received<Vec<Rating>>`, `unknown_fields`는 29f)와 `groups`의 출처(`Endpoint::groups`)는 16.1절에 있다(지시의 "행 i1" 첫째 항목).

**단위 i2가 한 일 (29e 시뮬레이터 호스트와 띄우는 인자)**

1. **문서(`hbs_sim.md` 17~27절).** 17절의 상태와 근거 표에 29e 줄. 새 소절: 18.1(2단계의 인자, OD-47 (a): `dut` 사슬은 잎이 먼저이고 `PROFILE_CHAIN_MAX`개까지, `type`은 역할이 쓰는 타입마다, 팩 단위는 타입 파일 안, 타입 집합 다이제스트로 악수), 19.1(시작: `decode_dut_layer`, `resolve_profile`, 단위 표), 20.1(구독이 있는 세션의 서빙: `device.credit`만 받는 칸이 `Normal`, V4의 기다림과 모아 둔 요청, 결정성), 21.2(묶음 B의 메서드와 스트림: 구독 `u<k>`, 세계 사건을 꺼내고 B5로 버림, 항목과 메시지, `seq`, `through_ns`, 메서드 표, 넓힌 `device.open`/`invoke`/`safe`/`close`, `sim.advance`의 V3 걸음과 상한. 열기 답의 `ratings`는 `ratings_to_wire`, 정격이 없으면 `{}`), 21.3(이 계약 행의 답). 22~25절에 29e 줄, 26.1절(S2-N15가 닫을 것과 넘김 목록), 27절의 "없는 것" 표와 H20~H35, Q1~Q4.
2. **`src/session.rs`.** `of_bundle_b`를 없앴다. `handle`이 `Option<&RawValue>`를 받고 `read`가 params 없음을 거절한다. 묶음 B의 답은 이제 `handle` 한 곳에만 있다(전에는 `answer`의 거르개와, 거기에 가려 닿지 않는 `handle`의 갈래, 두 곳). 답은 그대로다(`unsupported`, params를 읽지 않음). `open`에 21.2절과 21.3절을 가리키는 주석.
3. **`src/text.rs`.** `quantity`의 `QuantityError` 와일드카드를 없애고 `TemperatureScales`, `ToleranceBelowZero`, `RatioOfTemperature`에 각자의 글을 주었다(행 h1과 같은 결정 11·14절). 낡은 주석 셋("its stage stub", `ValueFault::NotInThisStage`, `WireError::NotInThisStage`)을 고쳤다. 단위 시험 `each_quantity_error_contract_14_widened_adds_says_its_own_cause`를 더했다(단위가 와일드카드를 되돌려 넣어 실패하는 것을 보고 되돌렸다).
4. **`src/args.rs`.** 모듈 주석 석 줄(18.1절, W-2 (a): 둘째 `dut`은 S2-N15까지 사용 오류).
5. **`tests/premises/mod.rs`의 두 시험**(`only_sim_faults_holds_error_replies_and_they_answer_the_requests_of_the_table`, `every_error_answer_has_the_kind_of_section_22_for_its_request_and_no_detail`). 묶음 A를 `Method::ALL[..8]`와 따로 적은 묶음 B 다섯으로 가르던 것을, 손으로 쓴 목록 하나 `BUNDLE_A`와 `of_bundle_a`로 가른다. 기대하는 답은 그대로다.

**고친 1단계·1부·2부 시험(수용 기준 2)**

- 기대가 바뀐 것은 없다.
- 리터럴만: `hbs_engine` `tests/{harness,inputs,surface}`의 `OpenedRole`(W-3, `step0.md` 6절의 i1).
- 가르는 법만: `hbs_simhost` `tests/premises/`의 두 시험(지시의 "행 i2", 결정 23절의 S2-C2 행 e2 요청 4, `hbs_sim.md` 21.3절).
- gate의 tests 단계: `test result:` 줄 43개, 통과 1648(행 h2의 1640에서 +8: `hbs_engine` `tests/stage_two`의 7, `hbs_simhost` 단위 시험 1), 실패 0, 무시 0. `hbs_cli`의 lib 시험 49개와 통합 시험 88개도 돌았다. 행 h2 소절의 "결과 줄 50개"는 다른 셈이다: 같은 셈으로 행 h2의 로그(`target\gate-h2.log`)를 세면 43줄, 1640이다.

**계획과 달라진 곳과 이유**

단위 i1(`hbs_engine.md` 16.22절에 15행으로 적었다):

1. **`NotInThisStage`를 계획의 꼴 밖에도 둔다**: 선언(`safe_order`, 실행이 부르는 그룹 멤버)과 정격이나 그룹을 알린 열기. 1단계 엔진이 이것들을 받으면 정격, 그룹, 안전 차례 점검을 소리 없이 건너뛴다(장비 안전, 계획 W-2 (b)).
2. **계약 24의 꼴(`SafeDecl::ByRole`, `SafeDecl::None`, `EffectDecl::BySafeSide`)은 `ContextMismatch`로 남는다.** 행 d2의 2부 시험 `tests/fitting/`의 `a_safe_state_or_an_effect_chosen_by_the_role_does_not_fit_yet`이 그 답을 고정했고 수용 기준 2로 고칠 수 없다. 그래서 그런 타입을 위치 없이 부르는 계획은 이 단계에 "내부 결함" 줄을 받는다.
3. **가드의 차례**: 효과 등급과 대상(`allow_unguarded`, `destructive`는 `[identify]`가 있어야), 그룹, 묶음, 실제 한계(묶음과 정격을 한 걸음으로), 영역, 사전 조건 읽기, 신원. 계획은 6.1절의 넷(사전 조건 읽기 포함)을 먼저 두어 보내는 읽기가 그룹과 영역 점검 앞에 오고 한계를 두 번 본다. 1단계 결정 15절의 15("선언만으로 거부되는 호출에는 읽기도 없다")와 `effect_refused`의 1단계 자리를 지키려고 바꿨다.
4. **신원**: 확인되면 실행 내내 확인, 확인 불가면 다음 `destructive` 호출이 다시 읽음, 불일치면 실행을 멈추고 `teardown`과 남은 테스트 없이 끝 안전화. 조건은 `Engine::new`가 묶는다.
5. **끝 상태의 "모름" 행**은 "쓸 수 없음" 행과 같게 지령됨(확인 불가) 또는 알 수 없음이고 결코 실패가 아니다(계획은 알 수 없음만 적었다).
6. 나머지: 저장하는 안전 계획의 차례가 `safe_order`를 따르고 지연은 0. `NoneDeclared`는 보내는 것이 없는 위치처럼. `intersect`의 `Err(Compare)`는 `incomparable`. 영역은 주소 하나와 이미지 구간으로 보고 `write_reg`에는 영역 점검이 없다.

단위 i2:

7. **`ratings_to_wire`와 `World::opened`를 코드에서 부르지 않는다.** 둘 다 이 가지에서 골격이다(S2-N12, S2-N10). 부르면 1단계의 모든 `device.open`이 `rejected`가 되어 W-1이 깨진다. 규칙은 21.2절에 적고 코드는 1단계의 `[]`와 `{}`를 둔다. 이 단계의 `World::new`가 그룹이나 정격이 있는 쌍둥이를 거부하므로(4.6절) 서빙하는 모든 세계에서 두 멤버는 계약의 답과 같은 바이트다. `channels`만 다르다(이 단계는 채널 `1` 하나, 21.2절은 채널이 없는 타입에 `[]`, Q3).
8. **묶음 B의 서비스 본문이 없다.** 기대는 것(묶음 B의 `Body::decode`, `data_to_wire`, 계약 24의 세계)이 모두 골격이고, 1단계 기준(`sim_faults`, `tests/session/`의 `device.subscribe`)이 `unsupported`를 고정한다. W-2 (a)대로 1단계 답을 남겼고 `NotInThisStage` 표지는 두지 않았다(21.3절, H31). S2-N15의 수용이 그 자리를 덮는다.
9. **인자의 사슬은 문서에만 있다(18.1, 19.1절).** 1단계 시험 `start::every_usage_error_…`의 사례 "two duts"가 둘째 `dut`을 사용 오류로 고정하고, `decode_dut_layer`와 `resolve_profile`은 골격이다. `args.rs`는 그대로이고 S2-N15가 바꾼다(26.1절).
10. 계획 7.1절은 행 i2의 소유를 `hbs_simhost`(src)로 적었다. 지시와 띄운 글이 `tests/premises/`의 두 시험을 주어서 그것만 고쳤다.

닫는 에이전트:

11. **`hbs_cli/src/text.rs`의 갈래를 이 행이 더했다.** `hbs_engine.md` 16.21절과 단위 i1의 보고는 그 파일을 행 i3의 것으로 적었지만, 갈래가 없으면 `hbs_cli`가 컴파일되지 않아 이 행의 gate가 서지 않는다. 주도 세션의 띄운 글대로 갈래 줄 하나와 그 글만 더하고 16.21절을 맞췄다. 글을 고정하는 시험과 8.4절의 행은 행 i3에 남겼다.

**확인하지 못한 것**

- 단위 i1의 변이 주장(16.19절의 표)은 코드를 읽어서 한 추론이다. 실제로 변이를 넣어 돌리지 않았다.
- 21.2절의 동작과 2단계 std `supply@1`의 열기 답 바이트(`"ratings":{"items":[{"kind":"voltage","max":{"value":"30","unit":"V"}},…]}`)는 본문이 없어(S2-N15, S2-N12) 시험하거나 대 보지 못했다.
- 닫는 에이전트가 `hbs_engine.md` 16.14절(쌍둥이 포트의 스트림)과 `hbs_sim.md` 21.2절을 대 보았다. 열기, 둘째 구독(B4), 사건을 꺼내고 버림(B5), 차례, 장벽, 대기의 걸음은 같다. 다른 곳 둘은 아래 요청 i1-8에 적었다.

**주도 세션에 넘길 요청**

단위 i1에서:

1. **`EngineError::NotInThisStage`의 글.** 이 행이 갈래를 더했다(위 11). 행 i3이 `hbs_cli.md` 8.4절에 그 행(`hbs: 쓸 수 없음(이 단계에 없음): 이 단계가 돌리지 않는 실행`)을 쓰고, `text.rs`의 `the_stage_stubs_of_contract_29_say_not_in_this_stage`나 `the_engine_and_fold_errors_have_the_words_of_8_4`에 그 글을 고정하는 단언을 더하도록 행 i3의 지시에 넣어 달라. 글 자체도 확인해 달라.
2. **`hbs_plan.md` 185행이 낡았다.** 나중 꼴이 `ContextMismatch`라고 적혀 있지만 이제 `NotInThisStage`다. 그 문서의 주인 행에 넘겨 달라.
3. **기록 계약(`hbs_record.md`, 29c)에 없는 것.** 2단계 가드 거부의 `error` 철자와 멤버(그룹 없음, 영역 밖, 이미지 사실 없음, 신원 불일치와 두 값, 신원 확인 불가와 원인), 거부된 읽기의 줄(`read` 줄에는 `refused`가 없다), 신원 읽기의 `cause`, 신원 불일치가 실행을 멈춘 것을 말하는 줄(선택이 뺀 테스트도 기록에 줄이 없으므로 이것이 없으면 둘을 가를 수 없다), 아무것도 보내지 않는 역할의 `safe_plan` 줄이 지닐 위치(OD-64 (a)). 신원 읽기 줄은 행 j1의 `s2_flash` 기록에 필요하다.
4. **채널이 없는 역할(`per_channel = false`).** 묶음 A가 동결한 `SafePlanEntry::channel`, `SafeChannel::channel`, `end_state.channel`은 모두 채널 하나를 요구하는데, `uart`(console), `bus`(can), `cooler`(demo fan)는 안전 동작이 있고 채널이 없다. 선택지: (a) 시뮬레이션 열기가 채널 `1`을 알린다(계약 24/29e 변경), (b) 끝점 id를 채널로 쓴다. 행 j1·j2의 `s1_boot`, `s3_cycle`, `demo_fan`과 S2-N14가 이것에 막힌다(단위 i2의 Q3과 같은 물음).
5. **선택이 엔진에 오는 길(계약 25).** `Preflight::selected`를 `RunnablePlan`에 싣는 길이 없다(예: `with_images`와 같은 꼴).
6. **3단계 안전 관문의 항목.** "안전 동작이 아닌 동작이 켠 것(디버거의 대상 전원)을 내리는 규칙"을 설계 12장의 관문 목록에 더해 달라(`hbs_engine.md` 16.10절이 이름 붙였다).
7. **확인해 달라.** `hbs_engine.md` 16.22절의 15행, 특히 4(가드의 차례), 7(신원 불일치 때 `teardown` 없이 안전화), 9(모름 행의 지령됨(확인 불가) 칸). 그리고 계약 24의 꼴을 `ContextMismatch`로 남긴 것(바꾸려면 행 d2의 시험 하나를 넘김으로 허가해야 한다).
8. **(닫는 에이전트) 16.14절과 `hbs_sim.md` 21.2절이 다른 곳 둘.** 16.14절은 "둘이 다르면 `hbs_sim.md`가 맞다"고 적는다.
   - 구독: 16.14절은 쌍둥이가 그 스트림을 내지 않으면(`twin.streams`) `unsupported`로 거른다. 21.2절은 사건 읽기만 보고 이 물음을 Q4(아래 i2-4)로 열어 두었다.
   - `through`: 16.14절은 메시지마다 (그 순간, `virtual`)이다. 21.2절은 한 순간을 나눈 메시지에서는 마지막 것만 싣는다(H27).
   - Q4와 H27의 답과 함께 16.14절을 맞춰 달라(S2-N14의 쌍둥이 포트가 이것을 따른다).

단위 i2에서:

1. **Q1, 시뮬레이터의 단위 표.** `with_units`는 선언한 팩의 id를 받는데 인자(OD-47 (a))에도 타입 파일에도 팩 id가 없고, 타입 id의 이름공간은 팩 id가 아니다(`acme.relay8`). 길은 셋: (a) 인자가 타입마다 팩을 싣는다, (b) 실행의 팩 단위 선언을 입력 하나로 준다, (c) 계약 14를 넓힌다. `demo_fan`(`rig_a`가 `rpm`을 쓴다)의 실제 시뮬레이터 실행이 이 답을 기다린다.
2. **Q2, 정격의 거부를 가르기.** 정격의 거부는 장비의 거부(`outcome` `rejected`, 기록의 낱말 `device_rejected`, 5.5절의 2, 12절)로 옮겨야 하는데 세계는 인자의 거부와 같은 `TwinReply::Rejected`로 답한다. `hbs_sim`이 갈래를 따로 줘야 한다(계약 24, S2-N10 안이나 그 전).
3. **Q3, 채널이 없는 타입(console, can, debugger, raw, demo.fan).** 열기 답은 `channels: []`인데 묶음 A의 안전 계획 항목과 `device.safe` 답의 `channel`은 필수 글이고, 1단계 엔진과 호스트는 역할마다 채널이 정확히 하나라고 본다(`open_failed`). `s1_boot`의 `uart`가 여기에 닿는다. 행 i1(29d), i3(50)과 같은 답이 필요하다(위 i1-4).
4. **Q4.** 구독을 `twin.streams`나 열기 답이 알린 그룹으로도 거르는가? H35는 부록 C대로 사건 읽기만 본다(위 i1-8).
5. **확인 요청: H20~H35.** 특히 H29(구독이 있는 `sim.advance`의 걸음 수에 상한, 넘으면 `rejected`이고 세계는 그대로), H32(`data_to_wire` 실패는 전송 실패, 코드 1), H28(기다리는 동안 모아 두는 요청은 16개까지).
6. **지시에 넣을 것.**
   - S2-N15: 26.1절의 넘김 목록. `tests/session/`의 `device.subscribe` 고리, `tests/start/`의 "two duts", `tests/premises/`와 `tests/transcripts/`를 `a_<id>`로.
   - 행 j3(`a_sim_faults`): 21.2절 아래에서 `device.subscribe {}`의 답은 `rejected`이고 그 `detail` 글은 계약이 아니다. 그러니 `unsupported`의 사례에는 묶음 A와 B 밖의 메서드(예: 묶음 C의 `device.kick`)를 쓰기를 권한다.
   - 행 j2: 실제 시뮬레이터 대화록은 21.2절을 따른다. 2단계 `supply@1`의 열기 답에는 `groups`와 `ratings`가 들고, 나눈 메시지는 마지막 것만 `through_ns`를 싣는다(H27).
   - 행 i1: `hbs_engine.md`의 스트림 포트 글은 `hbs_sim.md` 20.1절과 21.2절("세계의 사건", "항목과 메시지", `sim.advance`의 2~5)을 가리키면 된다(위 i1-8: 16.14절은 지금 그 뜻을 다시 적고 두 곳이 다르다).
   - 행 i3: 18.1절의 인자 꼴. `type` 수의 상한과 그 오류는 `hbs.exe`의 몫이다(H20).

### 행 i3

- 커밋: `cd78b775f7a3e2ecd18c4704babbe7adaa8fdb49` (`S2-C3: 행 i3 (계약 50의 fmt 밖 전부와 29f: check, plan, run의 넓힘, 적재, 메시지 표)`). 부모는 행 i1과 i2의 `4c43f09`다. 경로 20개가 바뀌었다(수정 18, 새 파일 2: `crates/hbs_cli/src/check.rs`, `crates/hbs_cli/tests/stage_two/mod.rs`). 모두 행 i3의 소유 경로(`crates/hbs_cli/{src,tests}`, `docs/interfaces/hbs_cli.md`, `docs/interfaces/hbs_testkit.md`의 한 문장) 안이다. gate Paths 단계는 base 이후 230개를 모두 허가했다. 작업 트리는 깨끗하다.

**한 일**

1. **문서 `hbs_cli.md`.**
   - 새 20절(계약 50의 `fmt` 밖 전부): 20.1 근거, 20.2 넓힌 표면, 20.3 명령줄(`check`, `plan`, `run`의 테스트 파일 여럿과 `--test`, `--tag`, 사용법 줄, 명령 없음의 글), 20.4 적재(A0~A12: 절대 경로와 `find_project`, 실행에 프로젝트 하나, 두 팩 자리와 `load_registry`, `Registry::build`, 세대 1, 사슬, 모델·절차 파일·이미지의 경로는 그 값을 쓴 층의 폴더에서, import의 닫힘, 목록의 프로필, 이미지의 사실, 계획, 시뮬레이터의 타입, 실행 입력 다이제스트), 20.5 `hbs check`, 20.6 `hbs plan`, 20.7 `hbs run`의 넓힘(사전 점검, 종료 3, 중단 길의 차례), 20.8 기록 머리와 시뮬레이터의 인자, 20.9 메시지(사용법, 적재 오류, 사슬 오류의 발췌 줄, 레지스트리 문제마다의 줄, 이미지 사실의 글), 20.10 상한, 20.11 골격과 시험, 20.12 보장, 20.13 가정하면 안 되는 것, 20.14 S2-N16a와 S2-N16b가 닫을 것, 20.15 정한 것 18, 20.16 정하지 않은 것 7.
   - 새 21절(단위 29f): 효과와 입력의 행, 받기(연결과 레지스트리에 대해, OD-71 (a)), credit과 구독의 상한, `log`의 줄과 상한, 자세한 것의 낱말 셋, 이 판과 S2-N16b, 정한 것 7. 새 11.3절: `device.subscribe`, `device.mark`, 구독이 있는 `sim.advance`(V5, `hbs_wire.md` 6.1절이 가리키는 절), 2단계 `device.open`의 `groups`와 `ratings`(그 `unknown_fields`는 알아듣지 못함이고 `open_failed`).
   - 고친 곳: 머리 줄과 상태, 1절 표, 2절의 코드 묶음과 표, 3.2절, 4절 표(`packs()`), 6.1절 0번(선택의 단계 골격), 6.5절(`OpenedRole`의 넷, 21.2절로 가는 줄), 8.1~8.5절(아래 2), 11절 머리, 11.2절의 `sim.advance` 행, 15절 표.
2. **지시의 "행 i3"과 "결정 23절의 넓힘" 4.**
   - `FLOW_SEND_SLOTS`(결정 9절 행 a의 6): `src/limits.rs`가 `STREAM_BUDGET <= hbs_rpc::FLOW_SEND_SLOTS`를 컴파일 때 단언한다. B8이 이유로 든 받는 큐도 함께 묶는다: `STREAM_BUDGET × STREAM_CREDIT < hbs_rpc::EVENT_CAPACITY`(21.4절).
   - `find_project`에 `..`가 없는 절대 경로를 준다(`std::path::absolute`의 답, 그 밖에는 고치지 않음, 20.4절). 거절의 글: `NotAbsolute` "절대 경로가 아님", `ParentSegment` "..가 든 경로", `Read`(20.9절). 사슬 오류(`Toml`, `NotText`, `Cycle`, `TooDeep`, `ExtendsForm`)는 오류가 실은 발췌로 발췌 줄 `  <줄> | <글>`을 쓴다(20.9절).
   - 8절의 행: `FoldError::TooDeep`, `FoldError::NotInThisStage`, `EngineError::NotInThisStage`(8.4절), `StoreError::NotInThisStage`와 `WireError::NotInThisStage`(8.3절). 행 i1의 요청 1: `EngineError::NotInThisStage`의 글을 `text::tests::the_engine_and_fold_errors_have_the_words_of_8_4`가 단언한다. `src/text.rs`의 낡은 주석 넷("contract 50's to write")을 고쳤다.
   - 명령 없음의 글: 이 행은 `parse_args`에 명령을 더하지 않았다(박아 둔 답이 남는다, 계획 W-2 (a)). 그래서 `hbs: 명령이 없다. 이 단계의 명령은 run과 fmt다`는 그대로 사실이고 시험도 그대로다. S2-N16a가 바꿀 글(`run, fmt, check, plan`)과 시험을 20.3절, 20.9절에 적었다.
   - 머리를 채우는 계약(20.8절): `selection`은 쓴 그대로(둘 다 비면 없음), `images`는 `Present`인 이미지만 프로필의 차례로, `packs`는 고른 팩과 읽지 않은 자리, 두 `PackPlace`는 갈래마다 옮김, `inputs`의 차례, `registry`는 레지스트리 내용 다이제스트. 실행 입력 다이제스트는 계획 3.5절의 줄 그대로다(이미지 줄 없음). **같은 파일이 `dut`와 `listed_dut`에 함께 들 때**: 목록마다 온전하다. 든 자리마다 항목 하나와 다이제스트 줄 하나이고, 목록의 프로필에서 실행 프로필의 이름은 뺀다(20.8절, 20.15절의 14).
   - 결정 5절의 safety-4(중단 길의 안전화 차례): 저장한 안전 계획의 차례(`safe_order`의 연 역할, 그다음 연 차례). 1단계 입력에서는 연 차례 그대로다(20.7절).
   - 부록 C 3.6절: 21절과 11.3절.
3. **코드.** 계약 50의 표면과 골격이다. `parse_args`의 답과 1단계의 동작은 그대로다.
   - `src/limits.rs`: `STREAM_CREDIT` 1, `STREAM_BUDGET` 8(컴파일 때 단언 둘), `LOG_LINES_MAX` 100, `TYPE_INPUTS_MAX` 32. 상수마다 이유를 주석에 적었다.
   - `src/command.rs`: `CheckRequest`, `PlanRequest`, `Command::{Check, Plan}`, `RunRequest::selection`(`hbs_plan::Selection`), `UsageError::NotAName`.
   - 새 `src/check.rs`: `CheckCode { Clean = 0, Findings = 1 }`, `check`, `plan`. 골격: `hbs: check: 쓸 수 없음(이 단계에 없음)`(`plan`도 같은 꼴) 한 줄과 `Err(CliError::NotInThisStage { what })`. 아무것도 읽지 않는다.
   - `src/error.rs`: `CliError`의 새 갈래 여섯(`AbsolutePath`, `Project`, `ProjectsDiffer`, `Chain`, `TooManyTypes`, `NotInThisStage`). 모두 종료 2.
   - `src/load.rs`: 비지 않은 선택은 `TestCount` 다음에 단계 골격(`--test`나 `--tag`)으로 멈춘다. 1단계 적재 길은 파일의 모든 테스트를 돌므로 그대로 받으면 선택을 말없이 버린다(W-2 (b)).
   - `src/install.rs`: `Install::packs()`(제품 팩 자리, 진짜).
   - `src/text.rs`: `not_in_this_stage(what)`. `src/main.rs`: 8.1절의 새 두 글(`plan`의 둘째 테스트 파일 `Repeated { option: "<test.hbt>" }`, `NotAName`)과 그 단위 시험.
   - `src/session.rs`의 효과 `match`는 그대로다: 이 판의 엔진은 스트림이 있는 계획에 `NotInThisStage`로 답하므로 `Subscribe`, `Mark`, `Capture`가 호스트에 오지 않는다(21.7절).
4. **시험.** 새 `tests/stage_two/`(2개: `check`와 `plan`의 골격, 선택이 있는 `run`의 골격과 폴더 없음). 넓힘: `tests/surface`(새 시그니처와 상수), `tests/limits`(상수 넷의 값), `tests/install`(제품 팩 자리), `tests/exit`(새 갈래 여섯이 2), `text::tests`(골격의 글, 엔진 골격의 글), `main::tests`(사용법 글 둘). 잡는 변이는 각 시험의 주석과 20.11절에 있다. `src/limits.rs`의 두 단언이 값을 넘기면 컴파일되지 않는 것은 값을 바꿔 돌려 보지 않았다.
5. **`hbs_testkit.md` 6.2절의 한 문장.** 묶음 B의 대화록에서 `> ` 줄은 알림(`device.credit`)일 수 있고 그 뒤에 `< ` 줄이 없을 수 있으며 `< ` 줄도 알림(`device.event`, `log`)일 수 있다. 코드는 그대로다(부록 C 3.2.4절).
6. `.\tools\cargo.ps1 fmt --all`을 돌렸다. `clippy -p hbs_cli --all-targets --all-features --locked -- -D warnings`가 통과했고 핵심 gate가 통과했다(첫 실행은 셸에 `ops\env.ps1` 없이 띄워 toolchain 단계에서 멈췄고, 둘째 실행은 문서 한 줄을 고치려고 도중에 멈췄다. 셋째 실행이 커밋한 트리 그대로에서 통과했다).

**고친 1단계·1부·2부 시험(수용 기준 2)**

- 기대가 바뀐 것은 없다.
- 리터럴만(W-3, `RunRequest::selection`, 20.2절): `tests/args/mod.rs`의 `run_of`, `tests/support/mod.rs`의 `request`, `src/session.rs`의 단위 시험의 `RunRequest`. 빈 선택이다.
- 기대를 바꾸지 않고 단언을 더한 시험: `tests/exit`의 `errors_before_a_record_exists_exit_with_2`(새 갈래 여섯), `text::tests::the_engine_and_fold_errors_have_the_words_of_8_4`(`EngineError::NotInThisStage`, 행 i1의 요청 1).
- gate의 tests 단계: `test result:` 줄 43개, 통과 1655(행 i1과 i2의 1648에서 +7: `tests/stage_two` 2, `tests/surface` 1, `tests/limits` 1, `tests/install` 1, `text::tests` 1, `main::tests` 1), 실패 0, 무시 0.

**계획과 달라진 곳과 이유**

1. **표면을 이 행이 정했다.** 계획은 "stubs for functions that are new"만 적었다. `check`와 `plan`은 `run`처럼 적재 오류가 있어 `Result<CheckCode, CliError>`를 돌려준다(`fmt`의 `FmtCode`와 다르다). 선택은 `RunRequest`의 멤버로 이 행이 더했다: 물결 꾸러미가 공개 모양을 바꾸지 않게 하려는 것이다(W-3).
2. **선택이 있는 `run`은 단계 골격이다.** `parse_args`는 `--test`, `--tag`를 계속 `NotSupportedYet`으로 막지만 라이브러리 호출자는 `selection`을 줄 수 있다. 1단계 적재 길은 그것을 모르므로 `NotInThisStage`로 멈춘다.
3. **`hbs_record.md` 5.4절의 낱말 셋**(`credit_exceeded`, `subscription_unknown`, `stream_budget`)을 이 행이 더하지 못했다. 그 문서는 행 i3의 소유 경로 밖이다(요청 6).
4. **`TestCount`의 글**은 S2-N16b가 바꾼다(테스트 파일 0개만, `hbs: 테스트 파일이 없다`). 지금 그것을 고정한 시험은 그 꾸러미의 넘김이다(20.3절, 요청 9).
5. 20.15절의 18개와 21.8절의 7개는 계획, 부록, 결정이 정하지 않아 이 행이 정한 것이다(요청 10).

**주도 세션에 넘길 요청**

1. **사전 점검의 거절을 기록에 싣는 꼴**(20.16절의 1). `refused` 줄의 진단은 입력, 위치, 범위, 층, 종류를 요구하는데 `hbs_plan::Refusal`은 원천이 없을 수 있고(`source: None`) 층(`Layer`)과 종류의 철자(`PreflightKind`의 `as_str`)가 없다. 계약 29c와 계약 25 가운데 어디가 정하는지. S2-N16b 전에 필요하다.
2. **선택이 엔진에 가는 길**(20.16절의 2): `Preflight::selected`를 돌 수 있는 계획에 싣는 표면(계약 25). 행 i1의 요청 5와 같다.
3. **머리의 `units`**(20.16절의 3): 고른 팩의 단위 선언을 그 팩과 함께 내주는 레지스트리의 표면(계약 26)이 없다.
4. **채널이 없는 역할**(20.16절의 4): 행 i1의 요청 4, 행 i2의 Q3과 같은 물음. 이 행은 11.2절의 "채널 정확히 하나"를 바꾸지 않았다. `s1_boot`의 `uart`가 막힌다.
5. **arch-3**(20.16절의 5): 계약 50만으로는 닫을 수 없다(`fold(&[Event])`, `read_run`, 계약 25에 표본 수의 상한이 없다). 어느 계약이 닫을지 정해 달라.
6. **`hbs_record.md` 5.4절**: "포트를 잃은 이유"에 `credit_exceeded`, `subscription_unknown`(`text`는 그 `subscription`)을, 첫 표(호출과 교환의 줄)에 `stream_budget`(보내지 않은 구독)을 더해 달라(21.6절). 그때까지 `hbs_cli.md` 6.5절의 "그 목록 밖의 낱말을 쓰지 않는다"와 21.6절이 어긋난다.
7. **`hbs_engine.md` 16.21절**의 "그 글을 고정하는 시험과 `hbs_cli.md` 8.4절의 행은 행 i3의 몫이다"는 이 행으로 닫혔다. 그 문서의 주인이나 단계 끝 손질에서 맞춰 달라.
8. **골격을 없애는 꾸러미의 범위.** S2-N11(`FoldError::NotInThisStage`), S2-N12(`WireError::NotInThisStage`), S2-N13(`StoreError::NotInThisStage`), S2-N14(`EngineError::NotInThisStage`)가 그 갈래를 없애면 `hbs_cli/src/text.rs`의 갈래와 그 시험(`the_stage_stubs_of_contract_29_say_not_in_this_stage`, `the_fold_errors_of_contract_29c_name_their_line`, `the_engine_and_fold_errors_have_the_words_of_8_4`의 한 줄)과 `hbs_cli.md` 8.3, 8.4절의 행이 함께 가야 한다. 그 꾸러미들의 범위에 그 경로를 넣어 달라.
9. **S2-N16a와 S2-N16b의 넘김.** S2-N16a: `tests/args`의 첫 인자 표(`check`, `plan`, 명령 없음), `tests/binary`의 `check` 행(사용법 줄)과 명령 없음 행, `tests/stage_two`의 `check`·`plan` 골격 시험을 동작 시험으로. S2-N16b: `tests/args`의 `--test`, `--tag`, 둘째 테스트 파일 행, `tests/binary`의 둘째 테스트 파일 행, `tests/load`의 `a_request_without_exactly_one_test_file_stops_at_once`, `text::tests::the_load_errors_have_the_words_of_8_2`의 `test_count` 단언, `tests/stage_two`의 선택 골격 시험, `tests/install`의 `type_files` 시험(`STD_TYPE_FILES`를 없앨 때).
10. **확인해 달라: 20.15절과 21.8절.** 특히 12(머리의 `registry`는 레지스트리 내용 다이제스트: 행 j3의 `a_<id>`와 `runs.txt`가 따른다), 14(같은 파일은 든 자리마다), 15(중단 길의 차례), 7(레지스트리의 문제는 멈추지 않고 `check`의 종료 코드에 세지 않는다), 5(프로젝트가 다른 테스트 파일은 멈춘다), 8(목록의 프로필의 절차 파일은 읽지 않는다), 16(`TYPE_INPUTS_MAX` = 32), 그리고 20.9절의 글 전부.
11. **S2-C4와 이 문서.** 20.4절과 20.9절은 main에 병합된 S2-C4의 표면(`TypeFilePart::text`, 바이트를 실은 `PartProblem`, `hbs_files::PRODUCT_PACKS`와 `app_places`)과 S2-N6의 `RegistryProblem`(골격 갈래 없음)을 가리킨다. 이 가지(바탕 `78149aa`)에는 그 표면이 없고 이 행의 코드는 그것을 쓰지 않는다. 3b 병합 때 문서와 main이 맞는지 봐 달라. `Install::packs()`와 `PRODUCT_PACKS`가 같은 경로를 두 곳에서 짓는다: S2-N16a가 하나로 모을지 정해 달라(20.15절의 17).
12. **`sim.advance`의 알아들은 거부**(11.2절, 20.16절의 6): 이 행은 1단계의 읽기(`not_understood`와 원문)를 그대로 두었다. 낱말을 나누려면 `hbs_record.md` 5.4절이 바뀐다.

**확인하지 못한 것**

- 20.4~20.8절과 21절의 동작은 본문이 없어(S2-N8, S2-N9a/b, S2-N12, S2-N16a/b) 대 보지 못했다. 특히 A10의 `files`와 `pack_groups`를 짓는 법, 닫힘의 파일 번호와 계획의 `SourceMap::file`이 맞는지는 `hbs_plan`의 본문(S2-N9a)이 정한다.
- G 크레이트는 빌드하지 않았다. `hbs_cli`에 의존하는 G 크레이트는 없다.

### 행 j1

행 j1은 두 번 돌았다. 첫 실행은 기준 기록 하나와 변형 줄을 쓰고 물음 셋에 막혀 멈췄고(그 보고는 쓰기가 막혀 `row-j1-first.md`에 있다), 행 j0이 답을 계약에 적은 뒤(결정 34절의 1~3) 둘째 실행이 나머지를 썼다. 두 실행을 여기에 함께 적는다.

- 커밋
  - 첫 실행: `c54888f5fc372f997719e3c7a08ed7a2881ac2db` (`S2-C3: 행 j1 (기록: 시나리오의 run.jsonl, 첨부, events·result·exit fixture, 기록 variants, demo 실행)`). 부모는 행 i3의 `cd78b77`. 경로 15개(수정 11, 새 파일 4). 그 트리에서 핵심 gate는 PASS였고, 막힌 행이라 마지막 줄은 `gate=FAIL`이었다.
  - 둘째 실행: `bdb3f2d59df8c1eaacbcff70c71594af37a9da5c` (`S2-C3: 행 j1 마무리 (나머지 기준 기록 일곱, s3_cycle 첨부, events·result·exit fixture)`). 부모는 행 j0의 `f55196b`. 경로 26개(수정 12, 새 파일 14).
  - 모든 경로가 행 j1의 소유 경로(`fixtures/s2/runs/`, `fixtures/s2/demo/runs/`, `hbs_record`의 fixture 파일과 시험, `crates/hbs_engine/tests/steps/`, 시나리오 글을 고칠 때 다시 내는 스크립트·계획 fixture·`.plan` 글·다이제스트 줄)와 띄운 글이 준 문서 절(`hbs_record.md` 16절, `demo-pack.md` 3.7절) 안이다. gate의 Paths 단계가 base 이후 267개를 모두 허가했다. 작업 트리는 깨끗하다.
- 상태: 끝남. 계획 7.1절 행 j1의 기준(기록 여덟, 첨부, `events/result/exit_<id>()`, 기록의 `variants.lines`, 데모 실행 둘, 단계 참조의 이른 견줌)이 모두 있다.

**첫 실행이 한 일**(`row-j1-first.md`의 요약)

1. `stream_faults` 여섯째 step(`Window end without a watermark`)은 시뮬레이션 실행에서 낼 수 없는 잘못이라(B16 (c)) 같은 길이의 `Matching item of a weak origin`으로 바꾸고, 같은 커밋에서 다이제스트, 스크립트·계획 fixture, `.plan` 글을 다시 냈다(결정 34절의 4가 받아들였다).
2. `hbs_script/tests/s2_scenarios`에 `the_parser_gives_every_file_its_hand_built_script`(시나리오 글 넷과 데모 `.hbt` 셋의 `parse(&document_<id>()) == script_<id>()`, 행 g의 요청 2).
3. `demo_fan_limit` 기록(머리, `refused`, 꼬리, 종료 2)과 그 fixture, 기록 부분 B의 `variants.lines`(54줄)와 `line_variants_b()`, 시험 `tests/stage_two_records/`(5개).
4. `hbs_record.md` 16.4절에 선택이 뺀 테스트가 기록에 보이는 것(행 g의 요청 7), 16.5절에 결정 29절의 3과 행 e1의 요청 8. `demo-pack.md` 3.7절의 "기대하는 진단은 없다"를 `stimulus-unconfirmed` 하나로 고쳤다.

**둘째 실행이 한 일**

1. **기준 기록 일곱**(`hbs_record.md` 16.5절의 표): `s1_boot`(37줄, 종료 0), `s2_flash`(31줄, 0), `s3_cycle`(68줄, 0), `suite`(93줄, 1), `stream_faults`(54줄, 2), `pair`(32줄, 1)는 `fixtures/s2/runs/`에, `demo_fan`(42줄, 0)은 `fixtures/s2/demo/runs/`에.
   - 결정 34절의 1: 채널이 없는 타입(`uart`, `bus`, `probe`, `cooler`)의 채널은 `twin`이다(`safe_plan`, `safe`, `end_state`).
   - 결정 34절의 2: `s2_flash`가 `probe.load` 앞의 신원 읽기(원인 `identity`, `read32 addr=0x1FFF0000 mask=0xFFFFFFFF`, `0xEC0A0001`)와 보내는 것이 없는 `probe`의 안전 계획(`nothing` `leave`, 끝 안전화의 줄 없음)을 쓴다.
   - 결정 34절의 3: `pair`는 `uart`를 열지 않고(머리의 `roles`에는 든다) `Console open`의 줄이 없으며, 머리에 `selection` `{"tests":[],"tags":["pair"]}`이 있다.
   - 결정 29절의 3(경고 셋): `suite` 17행 `left-held`는 테스트 끝에 엔진이 놓는 `ign.open`(`release` `engine`)과 결과의 `engine_released`, `stream_faults` 38행과 `demo_fan` 16행 `stimulus-unconfirmed`는 그 `never` 판정 줄의 `notes` `stimulus_unconfirmed`이다.
   - 행 e1의 요청 8: `s3_cycle`의 `M7` 프레임은 둘째 회차부터 프레임 스트림의 장벽 앞에 놓이고, `M3`과 `M4`는 시각 0에 쓰이며, `s1_boot`의 배너와 250 mA는 `ign.close` 뒤 300 ms부터다.
2. **첨부** `fixtures/s2/runs/s3_cycle.trace.jsonl`(6줄): `start bus.log as trace`의 스트림 `s1`의 `event` 줄을 파일 안에서 0부터 센 것. 기록의 `stop`과 `attach`가 6을 센다.
3. **알아듣지 못한 항목의 원문** `fixtures/s2/runs/stream_faults_raw.lines`(첫 줄 `hbs-lines 1 raw item`, 그다음 셋): `stream_faults` 셋째 step의 항목(모르는 멤버, 모르는 출처, 맞지 않는 값). 전송 멤버 이름을 담으므로 Rust 글자가 아니라 데이터 파일이다(1단계 `peer_faults_results.lines`와 같은 까닭, 설계 11장 규칙 5).
4. **fixture**(`hbs_record::fixtures`). 새 파일 `src/fixtures/build_b.rs`(도움 함수), `records_b.rs`(`TEXT_RUN_<ID>`, `events_<id>()`, `run_input_digest_<id>()`, `TEXT_TRACE_S3_CYCLE`, `trace_s3_cycle()`, `TEXT_RAW_ITEMS_STREAM_FAULTS`, 그리고 이 크레이트가 의존하지 않는 `hbs_files`의 값 둘 `digest_pack_acme_relay8()`, `digest_image_ecu_a()`), `results_b.rs`(`result_<id>()`, `exit_<id>()`). `src/fixtures/mod.rs`가 내보낸다.
5. **`stream_faults` 일곱째 step을 고쳤다**(41행, `Event without credit` → 같은 길이의 `Unknown subscription`).
   - 까닭: 계약 29f의 호스트에서는 `credit_exceeded`가 나지 않는다. 구독의 처음 credit이 1이고, 호스트는 메시지를 하나씩 받아 credit을 쓰고 줄을 덧붙인 뒤 곧바로 하나를 돌려준다(`hbs_cli.md` 21.3절의 3, 4, 7). 그래서 다음 메시지를 볼 때 남은 credit은 언제나 1이다.
   - 같은 B9의 다른 위반(`subscription_unknown`, 호스트가 받은 적 없는 `u3`)을 같은 줄들(41~44행)로 낸다.
   - 같은 커밋에서 다시 낸 것: `scenarios.txt`(`sha256:a00c9461097631662f8321a0e510c6c5285a1166d42b1bd0b36e2aa752ca4883`, `sha256sum`과 `Get-FileHash`로 따로 셌다), `hbs_script::fixtures`의 다이제스트와 `script_stream_faults()`의 제목, `hbs_plan::fixtures::plan_stream_faults()`의 제목, `stream_faults.plan`의 `file` 줄과 제목, `hbs_script/tests/s2_scenarios`의 제목 목록, `hbs_record.md` 16.1절과 16.3절. 바이트 수(1086), 줄(44), 모든 범위는 그대로다(38행의 경고 912..917도).
6. **실행 입력 다이제스트 일곱**: 해시한 글을 `target\j1\run_<id>.txt`에 써서 `sha256sum`과 `Get-FileHash`로 따로 셌고 같았다. 글과 값은 `hbs_record.md` 16.5절에 있다.
7. **시험.**
   - `hbs_record/tests/stage_two_runs/`(새, 6개): 줄의 바이트 성질과 줄마다 종류와 자리, 머리의 `inputs` 차례와 기록이 인용하는 다이제스트가 정확히 그 입력·단계 파일·레지스트리·팩·이미지·실행 입력 다이제스트의 것, 두 값이 `registry.txt`와 `example.txt`의 값, 첨부가 잡기의 스트림 줄 그대로(타입 있는 꼴, 그리고 `n` 밖의 바이트)이고 `stop`과 `attach`가 그 수를 셈, 알아듣지 못한 항목이 데이터 파일의 글이고 기록 바이트가 그것을 JSON 글로 지님, 결과 fixture가 기록의 테스트·판정 줄·범위(단계, 종류, 제목)·범위마다의 판정 줄·`checks`·끝 상태·파일 범위·첨부·고장을 지니고 `exit_code(&result_<id>()) == exit_<id>()`.
   - `hbs_engine/tests/steps/stage_two.rs`(새): `the_stage_two_records_name_places_of_their_plans`가 여덟 기록을 계약 25의 계획 fixture에 견준다(계획 5절의 이른 견줌). 단계가 있는 모든 줄(엔진이 넣는 `iter:<i>`를 뺀 경로)이 계획의 맞는 자리를 가리키고, 제목, 역할, 동작, 인자, 읽기와 그 인자와 필드, 모드, 주석, 슬롯 이름, 장벽의 스트림, 핸들, 안전 동작이 같고, 파일 범위가 그 첫 줄에서 열린다. 첫 실행의 `the_stage_two_records_bind_the_roles_and_refusals_of_their_plans`(`demo_fan_limit`만)는 이 시험의 사례 하나가 되었다(검사는 그대로 옮겼다).
   - 변이 넷을 넣어 잡히는 것을 보고 되돌렸다: `s3_cycle`의 `call` 제목(결과 시험), `s1_boot` 장벽의 단계 17행 → 18행(엔진 쪽 시험: 그 스트림이 그 줄의 읽기가 아님), `suite` 첫 테스트의 `checks` 8 → 7(결과 시험), 첨부 첫 줄의 `1792` → `1793`(첨부의 바이트 견줌). 되돌린 뒤 백업과 `cmp`로 같음을 보았고 mtime을 새로 했다. 백업과 도구는 `target\j1\` 아래다.
8. **문서.** `hbs_record.md` 16.1절(두 실행의 제목 고침), 16.3절(일곱째 step의 행과 고친 이유), 16.5절(다시 썼다: 기준 기록의 표, 머리, 실행 입력 다이제스트의 글과 값, 시나리오마다의 경과, 만든 방법, 기록이 정한 읽기 11, fixture와 시험. 첫 실행의 `demo_fan_limit`, 변형 줄, 경고, 입력 문단은 그대로 남겼고 "아직 쓰지 않은 것"을 지웠다). `demo-pack.md` 3.7절(`demo_fan` 기록의 경과와 실행 입력 다이제스트로 "아직 쓰지 않았다"를 대신했다).
9. 진행: `.\tools\cargo.ps1 fmt --all`을 돌렸다. `clippy -p hbs_record -p hbs_engine --all-features --all-targets -- -D warnings`가 처음에 `clone_on_copy`(복사 타입 `Verdict`의 `clone`)로 멈춰 고쳤다. 핵심 gate가 첫 회에 통과했고 커밋은 그 트리 그대로다.

**만든 방법**

- 시나리오마다 시간표를 한 번 손으로 썼다(계획 fixture와 `.plan` 글, 모델 두 파일, 타입 파일, `hbs_sim.md` 13.8~13.10절의 쌍둥이 표, `hbs_record.md` 4~5절과 18절, `hbs_engine.md` 5절과 16절에서 줄마다). `target\j1\gen.py`(커밋하지 않았다)가 그 시간표에서 바이트와 타입 있는 꼴(도움 함수 호출)을 함께 적었다. 두 꼴은 같은 손의 값이고, 시험 대상 코드(`hbs_wire`, `hbs_engine`, `fold`)가 낸 것이 아니다. 둘 사이의 어긋남은 스크립트의 철자 매핑에서만 날 수 있다: 멤버 차례는 4.2절의 표와 변형 줄의 꼴을 보고 줄마다 확인했고, 멤버마다의 견줌은 S2-N12의 코덱이 한다.
- 결과 fixture는 따로 손으로 썼고 시험이 기록과 견준다.

**고친 1단계·1부·2부 시험(수용 기준 2)**

- 기대가 바뀐 것은 하나다: `hbs_script/tests/s2_scenarios`의 `the_stream_faults_test_has_one_step_per_fault`(행 g)의 제목 목록. 첫 실행이 여섯째, 둘째 실행이 일곱째 제목을 바꿨다. 근거: 계획 7.1절 행 j1("may amend the four scenario texts … and then re-issues … their script fixtures, plan fixtures, `.plan` texts and digest lines").
- `hbs_engine/tests/steps/mod.rs`에서 첫 실행이 더한 시험 하나를 `stage_two.rs`로 옮겨 넓혔다(행 j1 자신의 시험이고 앞 행의 것이 아니다). 1단계 시험 둘은 그대로다.
- 그 밖에는 시험을 더하기만 했다(둘째 실행: `hbs_record` 6. `hbs_engine`은 옮긴 하나).
- gate의 tests 단계: `test result:` 줄 43개, 통과 1686, 실패 0, 무시 0(행 i3의 1655에서 첫 실행, 행 j0, 둘째 실행의 시험이 더해졌다).

**계획과 달라진 곳과 이유**

1. **`stream_faults`의 일곱째 step**을 고쳤다(위 5). 계획 1.3절의 "event without credit"은 계약 29f의 호스트에서 낼 수 없다. `credit_exceeded`의 기준 기록은 없다.
2. **두 꼴을 한 시간표에서 적었다**(위 "만든 방법"). 1단계는 두 꼴을 따로 손으로 썼다. 줄이 363개(기록 일곱 357줄과 첨부 6줄)라 따로 옮겨 적는 실수를 줄이려고 한 손의 시간표에서 적었고, 기계적인 어긋남은 S2-N12의 코덱 견줌이 잡는다.
3. **결과 fixture가 fold의 읽기를 정했다**(`hbs_record.md` 16.5절의 읽기 10): 판정 줄이 없는 범위, 무게 없는 줄만 있는 범위, `call` 아래 창의 줄이 드는 범위.
4. **알아듣지 못한 항목의 원문을 데이터 파일로 두었다**(`stream_faults_raw.lines`): 계획 1.2절의 목록에 없는 파일이다. 설계 11장 규칙 5 때문이다.
5. **`runs.txt`와 `fixtures/README.md`는 고치지 않았다**: 행 j3의 것이다.
6. **`hbs_record.md` 11절의 fixture 목록**은 범위 밖이라 고치지 않았다(결정 34절의 12: 단계 끝 손질).

**주도 세션에 넘길 요청**

1. **기록이 정한 읽기 11개를 확인해 달라**(`hbs_record.md` 16.5절의 표). 계약의 글을 바꿔야 하는 것:
   - 1 `Stream::at`: `hbs_cli.md` 21.2절과 6.5절(`at: 지금`, `now`는 `TimeReached`로만 움직인다)과 `hbs_engine.md` 16.14절(`at` = 지금)이 시뮬레이션 실행의 대기 중 메시지에 앞 순간을 준다. 기록은 메시지의 순간(항목과 `through`의 가상 시각)을 썼다(E10 "그 사건의 순간에 창을 끝낸다"). 그 글을 맞춰 달라(S2-N14, S2-N16b 전에).
   - 2 파일 범위의 `enter`·`leave` 단계: 계획 IR의 `FileScope`에 `setup`·`teardown` 줄의 단계가 없어 범위의 첫 줄을 썼다. 키워드 줄을 원하면 계약 25가 단계를 실어야 하고 이 기록 셋(`suite`, `pair`, `demo_fan`)을 다시 낸다.
   - 4(실패한 구독·장벽의 판정 줄의 자리와 꼴), 5(감시 위반이 끊은 `wait D`의 줄 없음), 6(포트를 잃을 때 안쪽 범위부터 `leave`, 판정 줄 없음)은 `hbs_engine.md` 16.4~16.9절이 정하지 않은 엔진 동작이다. S2-N14가 이 기록에 견주므로 그 지시에 넣어 달라.
   - 10 결과의 범위 판정은 `hbs_record.md` 6.5절에 S2-N11이 옮길 규칙이다.
2. **`credit_exceeded`는 계약 29f의 호스트에서 닿지 않는다**(위 "한 일" 5). 그 낱말(`hbs_record.md` 5.4절)과 B9의 그 갈래를 둘지, "이 호스트에서는 닿지 않는다"를 `hbs_cli.md` 21.3절에 적을지 정해 달라. S2-N16b의 재생 상대도 그 갈래를 낼 수 없다.
3. **행 j2(대화록)에 넘길 것.** `stream_faults`의 재생 각본이 이 기록을 내야 한다: 열기는 실제 시뮬레이터와 같은 그룹·정격·채널(읽기 11); 첫 장벽의 비우기로 `seq` 1의 `"BOOT OK"`(시각 0); 둘째 step의 `send_line` 답 앞에 `seq` 3(`"status"`, 빈틈); 셋째 step의 `bus.send` 답 앞에 `stream_faults_raw.lines`의 세 항목 그대로와 `through_ns` 3 000 000 000, `clock` `adapter`; 넷째 step의 `device.subscribe`(`main.trip`)에 오류 `rejected` `subscription refused`; 다섯째 step의 `device.mark`에 오류 `rejected` `mark refused`; 여섯째 step의 대기(3.5 s까지) 동안 3.2 s에 `commanded_unconfirmed`의 `"QUIET"`(`seq` 4)와 이른 멈춤의 답 3.2 s; 일곱째 step의 대기(4.5 s까지) 동안 구독 `u3`의 `device.event`. 구독 id는 `u1`(`uart.line`), `u2`(`bus.frame`). `log` 알림 하나 이상.
4. **행 j3에 넘길 것.** `runs.txt`에 블록 여덟(`demo_fan_limit`과 이 일곱, 해시한 글은 `hbs_record.md` 16.5절과 `target\j1\run_<id>.txt`). README 2단계 표에 `fixtures/s2/runs/<id>.run.jsonl` 여섯, `s3_cycle.trace.jsonl`, `stream_faults_raw.lines`, `fixtures/s2/demo/runs/`의 둘, 새 fixture 이름(`records_b.rs`, `results_b.rs`의 것).
5. **S2-N11, S2-N12, S2-N13, S2-N14 지시에 넣을 것.** S2-N11: `fold(&events_<id>()) == Ok(result_<id>())` 일곱(읽기 10). `suite`는 건너뛴 테스트가 있어도 실패가 있어 종료 1이다(6.5절 규칙 6과 무관). S2-N12: 일곱 기록, 첨부, 원문 파일의 모든 줄이 `events_<id>()`·`trace_s3_cycle()`로 읽히고 같은 바이트로 다시 쓰임(예제 머리는 `units`가 없고, `demo_fan`은 머리의 `units`로 `rpm`을 읽는다). S2-N13: 첨부가 있는 실행 폴더를 `mask_header` 뒤에 이 기준과 견줌. S2-N14: 읽기 1~9가 엔진이 낼 줄이다.
6. 결정 34절의 12대로 `demo-pack.md` 9절 192행과 11절 218행("`demo_fan`은 진단 없이 지난다")은 S2-N9b가 맞춘다(이 행의 범위는 3.7절뿐이다).

**확인하지 못한 것**

- 바이트와 타입 있는 꼴의 멤버마다의 견줌(S2-N12). 이 행의 시험은 종류, 자리, 다이제스트, 첨부의 바이트를 보고 멤버 이름을 쓰지 않는다.
- 엔진과 시뮬레이터가 실제로 이 줄을 내는지(S2-N14, S2-N15, S2-N16b).
- G 크레이트는 빌드하지 않았다. `hbs_plan`과 `hbs_script` fixture에서 바뀐 것은 step 제목 하나와 다이제스트 값뿐이다.

### 행 j2

- 커밋: `0d1c223348107f294bdeaa7b2d9b1860e608f20a` (`S2-C3: 행 j2 (대화록: 시나리오의 transcript, 메시지 variants, demo 대화록)`). 부모는 행 j1 마무리의 `bdb3f2d`. 경로 22개(새 파일 16, 수정 6).
- 경로는 셋이다.
  - 계획 7.1절 행 j2의 소유 경로: `fixtures/s2/transcripts/`의 `a_` 밖 아홉, `fixtures/s2/demo/transcripts/`의 하나.
  - 그 자기 시험: `hbs_wire/tests/stage_two_transcripts/`(새 폴더), `hbs_simhost/tests/stage_two_premises/`(새 폴더), 두 시험 대상의 뿌리 파일에 모듈 한 줄과 문서 주석.
  - 대화록을 적는 설명 문서: `hbs_wire.md` 20절(새)과 서두·17.1절의 한 문장, `hbs_sim.md` 22절과 26.1절의 한 문장씩, `demo-pack.md`의 두 자리, `hbs_cli.md` 21.7절의 한 문장.
- gate의 Paths 단계가 base 이후 284개를 모두 허가했다. 작업 트리는 깨끗하다.
- 상태: 끝남. 계획 7.1절 행 j2의 기준(대화록, 메시지 `variants.lines`, 데모 대화록)이 모두 있다.

**한 일**

1. **대화록 여덟**(`hbs_wire.md` 20.1절의 표). 첫 줄은 모두 `hbs-transcript 1 bundle B`다.
   - 실제 시뮬레이터가 답하는 여섯: `s1_boot`(75줄), `s2_flash`(63), `s3_cycle`(95), `suite`(161), `pair`(41)는 `fixtures/s2/transcripts/`에, `demo_fan`(67)은 `fixtures/s2/demo/transcripts/`에 있다.
   - 재생 상대의 각본 `stream_faults`(72줄)는 행 j1의 요청 3을 그대로 따랐다(20.5절의 표).
   - 시뮬레이터만의 시험 `sim_streams`(49줄, 계획 1.3절)는 예제 프로젝트의 `ecu_a`로 띄운다(20.6절).
   - `demo_fan_limit`은 자식을 띄우지 않으므로 대화록이 없다.
2. **메시지 변형 줄** `fixtures/s2/transcripts/variants.lines`(첫 줄 `hbs-lines 1 bundle B`, 그다음 40줄, 20.7절).
   - 부록 C 3.2.4절이 든 모양을 모두 담는다. 29b가 묶음 A에 더한 멤버도 담는다: `as`의 일곱 철자와 모르는 철자, `ratings`의 내용, 채널 `twin`.
   - 모르는 멤버가 든 줄 넷(5줄은 `ratings` 안)과 모르는 철자가 든 줄 다섯을 문서에 목록으로 적었다.
3. **따른 규칙**(`hbs_wire.md` 20.2절에 적었다).
   - `hbs_sim.md` 21.2절의 열기 답: 2단계 `supply@1`은 `groups`와 `ratings`를 싣고, 쌍둥이마다 13.7절의 그룹과 정격을 싣는다. 데모 `cooler`의 정격은 `speed` 최대 5000 rpm이다.
   - 채널이 없는 타입은 열기 답, 안전 계획, 호출, 구독, 안전 답에서 채널 `twin`이다(결정 34절의 1).
   - 구독 id는 `u<k>`다. 메시지의 `through_ns`는 그 순간이다. 한 순간을 나눈 메시지는 이 세션들에 없어서, 마지막 메시지만 `through_ns`를 싣는 규칙이 닿는 자리가 없다.
   - 끼어듦: 한 `> ` 줄 아래의 `< ` 줄은 어댑터가 그 줄을 읽은 뒤 다음 `> ` 줄을 읽기 전에 쓰는 것이다(부록 C 3.2.4절). 그래서 메시지는 그 요청의 답 앞에 선다. 호스트의 `device.credit`(B8)은 메시지마다 하나씩, 그 차례로, 그 교환의 답 뒤이자 다음 요청 앞에 선다.
   - `initialize`의 `manifest_sha256`은 그 실행이 시뮬레이터에 주는 타입 파일의 타입 집합 다이제스트다(`hbs_cli.md` 20.8절의 A11, `hbs_sim.md` 18.1절). `ecu_a`는 std 다섯으로 `b12c447320832abdca7d5a0ae3772441313f554c0149ef5d847c3654de3ddd60`, `rig_a`는 `demo.fan@1`과 `supply@1`로 `16e4ce58ba6e3048d77c794dde35707902d2d750ea1dfe8cd34d6764576541cf`다.
   - 해시한 글은 `target\j2\typeset_*.txt`에 있고 `sha256sum`과 `Get-FileHash`로 따로 셌다. `hbs_simhost`의 새 시험이 `hbs_files::registry_digest`로 다시 셈한다.
4. **시험**(`hbs_wire.md` 20.9절).
   - `hbs_wire/tests/stage_two_transcripts/`(새, 시험 17개): `sessions` 13, `records` 1, `variants` 3. 도구로 `data`(파일과 줄 읽기)와 `shapes`(3절, 4.1절, 17.1절, 17.3절의 멤버 표를 손으로 적은 것)를 둔다. 일반 JSON으로 읽는다(묶음 B 본문은 S2-N12 전까지 골격이다).
   - 기록과의 대응(20.4절): 기준 기록을 `hbs_record::fixtures::TEXT_RUN_<ID>`로 읽어 교환마다 그 기록 줄과 견준다.
   - `hbs_simhost/tests/stage_two_premises/`(새, 시험 1개): 여덟 세션의 `initialize`가, 그 실행의 타입 파일로 `hbs_files::registry_digest`가 셈하는 값을 적는다. 멤버 이름을 글자로 쓰지 않는다.
   - 변이 스물을 넣어, 저마다 하나 이상의 시험이 잡는 것을 보고 되돌렸다(20.9절의 목록). 다이제스트 변이는 `hbs_simhost`의 시험도 잡았다.
   - 처음에는 이른 멈춤의 묻는 시각을 바꾼 변이(`suite`의 3 s → 2.3 s)를 잡는 시험이 없었다. 그래서 둘을 더했다: `every_early_stop_is_the_one_the_plan_and_the_model_give`(이른 멈춤의 목록과 그 까닭), 그리고 기록 쪽의 두 규칙(끝까지 간 `wait`는 그 끝으로의 `sim.advance`이고, 이른 멈춤 뒤에는 같은 시각을 다시 묻는다).
   - 변이 도구, 백업, 로그는 `target\j2\mut\` 아래다. 되돌린 뒤 `sha256sum -c`로 같음을 보았다.
5. **문서.**
   - `hbs_wire.md` 20절(새): 파일과 입력, 세션의 꼴, 악수의 다이제스트, 기록과의 대응, `stream_faults`, `sim_streams`, `variants.lines`, 만든 방법, 시험, 구현 꾸러미가 닫는 것, 정한 것 일곱. 서두와 17.1절의 "손으로 쓴다"가 20절을 가리키게 했다.
   - `hbs_sim.md`: 22절의 `sim_streams` 줄(20.11절의 6), 26.1절의 대화록 줄(입력은 `hbs_wire.md` 20.1절).
   - `demo-pack.md`: 상태 줄, 3.7절(대화록의 줄 수, 입력, 다이제스트, `cooler`의 열기 답, 이른 멈춤).
   - `hbs_cli.md` 21.7절: `stream_faults`의 각본과 그 끝.
6. **진행.** `.\tools\cargo.ps1 fmt --all`을 돌렸다. `clippy -p hbs_wire -p hbs_simhost --all-features --all-targets -- -D warnings`는 처음에 `type_complexity` 하나로 멈춰 고쳤다. 핵심 gate는 첫 회에 통과했고 커밋은 그 트리 그대로다.

**만든 방법**

- 세션마다 시간표를 한 번 손으로 썼다. 교환마다 시나리오 글, 모델 둘, 타입 파일, `hbs_sim.md` 13.7~13.10절과 21.2절, `hbs_wire.md` 3절·4절·6.1절·17절, `hbs_engine.md` 5절·16절, `hbs_cli.md` 6.5절·21절에서 정했다.
- `target\j2\gen_tr.py`(커밋하지 않았다)가 그 시간표에서 바이트를 적었다. 기준 기록을 읽어 옮기지 않았고 제품 코드를 부르지 않았다. 셋째 step의 알아듣지 못한 항목만 `stream_faults_raw.lines`의 줄을 그대로 옮겼다.
- 그 뒤에 `target\j2\check.py`(개발용)와 Rust 시험이 대화록을 기록과 견주었다. 일곱 기록 모두 처음부터 맞았다. 행 j1의 시간표와 이 행의 시간표는 따로 쓰였고 같은 이야기를 한다.

**고친 1단계·1부·2부 시험(수용 기준 2)**

- 없다. 시험을 더하기만 했다(`hbs_wire` 17, `hbs_simhost` 1). 두 시험 대상의 뿌리 파일에는 모듈 한 줄과 문서 주석을 더했다.
- gate의 tests 단계: `test result:` 줄 43개, 통과 1704, 실패 0, 무시 0(행 j1 마무리의 1686에 이 행의 18).

**계획과 달라진 곳과 이유**

1. **시험의 자리.** 계획 7.1절 행 j2의 소유는 fixture 폴더 둘뿐이다. 그러나 행마다 "a self-test per data file"이 있어야 한다. 그래서 1단계 대화록의 자기 시험이 있는 `hbs_wire`에 시험 폴더(`tests/stage_two_transcripts/`)를 두었다. 다이제스트를 셀 수 있는 `hbs_simhost`에도 시험 폴더(`tests/stage_two_premises/`)를 두었다. 둘 다 꾸러미 범위 안이고 다른 행의 파일을 고치지 않는다.
2. **`sim_streams`에 경우 둘을 더했다**(20.11절의 5): 쌍둥이가 내지 않는 스트림의 구독(`unsupported`, H35)과 `device.close` 뒤의 장벽(`rejected`, B3). 계획 1.3절의 다섯만으로는 그 둘의 바이트가 어디에도 없다.
3. **`hbs_sim.md` 22절의 "바이트로 고정한다"를 맞췄다**(20.11절의 6). 같은 절이 `rejected`의 `detail` 글은 계약이 아니라고 한다. 그래서 그 오류 줄은 종류와 비지 않은 `detail`로 견준다.
4. **이름.** 부록 C 3.2.4절의 파일 이름(`boot`, `cycle`, `demo`, `flash`)이 아니라 계획 1.3절의 시나리오 id(`s1_boot`, `s3_cycle`, `demo_fan`, `s2_flash`)를 썼다. 계획이 부록보다 앞선다.

**주도 세션에 넘길 요청**

1. **`hbs_wire.md` 20.11절의 정한 것 일곱을 확인해 달라.** 특히 셋이다.
   - 2: `stream_faults`의 마지막 `sim.advance`에 답이 없고, `u3`의 메시지는 4 s의 `"BYE"` 하나다.
   - 5: `sim_streams`의 입력과 더한 경우 둘.
   - 6: `detail`을 견주지 않는 오류 줄 둘.
2. **행 j3에 넘길 것.**
   - `fixtures/README.md`의 2단계 표에 넣을 것: `fixtures/s2/transcripts/`의 대화록 일곱과 `variants.lines`, `fixtures/s2/demo/transcripts/demo_fan.transcript`.
   - `a_<id>` 대화록의 꼴을 정해야 한다: 이 꼴(`hbs-transcript 1 bundle B`)을 따를지, 1단계 대화록의 재발행이면 그 형식 줄을 둘지.
   - `a_<id>`의 열기 답은 2단계 std `supply@1`의 그룹과 정격을 실어야 한다. `hbs_sim.md` 21.2절에서 1단계 바이트 그대로인 것은 그룹과 정격을 선언하지 않은 쌍둥이뿐이다.
   - `a_<id>`의 `manifest_sha256`은 그 실행의 타입 집합 다이제스트다(1단계 프로젝트의 프로필이 쓰는 타입).
   - `hbs_wire`의 `tests/stage_two_transcripts/`는 이 행의 여덟만 읽는다. `a_` 파일의 자기 시험은 행 j3이 더한다.
3. **S2-N12 지시에 넣을 것.**
   - 같은 바이트 시험에서 빼는 줄: `stream_faults` 44줄(`items.0.note`), `variants.lines` 34, 35, 41줄.
   - `variants.lines` 5줄에서는 `ratings_from_wire`가 `items.0.quality`와 `source`를 모르는 멤버로 낸다.
   - 모르는 철자가 든 줄(20.7절)은 `Known::Unrecognized`로 읽혀 같은 바이트로 쓰인다.
4. **S2-N15 지시에 넣을 것.**
   - 대화록마다의 입력(20.1절). 데모는 단위 입력을 포함한다.
   - `sim_streams`의 credit 기다림: 그 요청 아래에는 줄이 없고, `u1`의 credit 뒤에 메시지와 답이 온다.
   - `detail` 비교(20.11절의 6).
   - 1단계 `sim_faults`가 물러나는 것(26.1절).
5. **S2-N16b 지시에 넣을 것.**
   - `stream_faults`의 일지는 대화록의 `> ` 줄과 같다(credit 줄 넷 포함). 마지막 줄은 답 없는 `sim.advance`다.
   - 상대는 stdin의 끝에서 0으로 끝난다.
   - `log` 한 줄이 `err`에 `hbs: 시뮬레이터 log warn: u1: 1 message dropped`로 보인다.
6. **S2-N14에 알릴 것.** 이 대화록의 `sim.advance` 줄은 두 가지를 담는다(20.4절): 이른 멈춤 뒤에 엔진이 같은 시각을 다시 묻는다(`suite`의 200 ms, `stream_faults`의 3.5 s). 대기의 목표는 표본 순간, 창 끝, `wait`의 끝 가운데 가장 이른 것이다. 엔진이 다른 목표를 고르면 대화록과 기록의 시각이 갈린다.
7. **행 j1의 요청 2**(`credit_exceeded`가 이 호스트에서 닿지 않는다)는 이 행이 바꾸지 않았다. `hbs_cli.md` 21.7절의 "credit 없는 메시지(`stream_faults`)"는 낡은 글이다. 그 판정에 따라 맞춰 달라. 이 행은 그 줄에 각본의 자리만 더했다.

**확인하지 못한 것**

- 실제 시뮬레이터와 재생 상대가 이 줄을 내는지(S2-N15, S2-N16b). 이 행의 가지에서는 계약 24 세계와 묶음 B 본문이 골격이다.
- 묶음 B 본문의 멤버마다의 왕복(S2-N12). 이 행의 시험은 멤버 표와 순서, 모르는 멤버와 철자를 일반 JSON으로 본다.
- G 크레이트는 빌드하지 않았다. 이 행은 G 크레이트가 읽는 파일을 바꾸지 않았다.

### 행 j3

- 커밋: `9af66085b9cf6aa1ae05a76128bd1d7a7d6809f6` (`S2-C3: 행 j3 (a_<id> 아홉의 재발행, runs.txt, fixtures/README.md의 2단계 절)`). 부모는 행 j2의 `0d1c223`. 경로 28개(새 파일 21, 수정 7).
- 경로는 셋이다.
  - 계획 7.1절 행 j3의 소유 경로: `fixtures/s2/runs/a_*.run.jsonl` 아홉, `fixtures/s2/transcripts/a_*.transcript` 여덟, `fixtures/s2/digests/runs.txt`(새), `fixtures/README.md`.
  - 그 자기 시험(행 j2와 같은 까닭, 아래 "달라진 곳" 1): `hbs_wire/tests/reissues/`, `hbs_simhost/tests/reissues/`, `hbs_cli/tests/run_digests/`(모두 새 폴더), 세 시험 대상의 뿌리 파일에 모듈 한 줄과 문서 주석.
  - 이 기준을 적는 설명 문서: `hbs_record.md` 16.6절(새)과 서두 한 문장, `hbs_wire.md` 21절(새)과 서두·20절 첫 문단의 한 문장씩, `hbs_sim.md` 26.1절의 한 문장.
- gate의 Paths 단계가 base 이후 306개를 모두 허가했다. 작업 트리는 깨끗하다.
- 상태: 끝남. 계획 7.1절 행 j3의 기준(`a_<id>` 아홉의 재발행: 기록과 대화록, `runs.txt`, README 2단계 절의 고침)이 모두 있다. 꾸러미의 마지막 행이라 "수용 기준별 근거"에 꾸러미 전체(행 h1~j3)의 대조를 적었다.

**한 일**

1. **기록 아홉** `fixtures/s2/runs/a_<id>.run.jsonl`(`pass` 32줄, `fail_current` 37, `fail_teardown` 40, `limit_static` 3, `foreign_setpoint` 13, `nothing` 2, `no_verdict` 13, `peer_faults` 42, `sim_lost` 11). 1단계 기록(`fixtures/s1/runs/`)에서 다른 것은 아래뿐이고 나머지 줄은 바이트로 같다(`hbs_record.md` 16.6절).
   - 머리(`hbs_cli.md` 20.8절, 결정 34절이 받은 행 i3의 읽기 12): `registry`는 레지스트리 내용 다이제스트 `registry.txt`의 `registry std`(`sha256:028b2492…`), `input_digest`는 `runs.txt`의 `run a_<id>`, `inputs`의 `type`은 2단계 `supply.type.toml`(`std.txt`의 `sha256:a77b8fb4…`), `flags` 뒤에 `packs` [`std` 0.2.0 `product_unverified`(`registry.txt`의 팩 다이제스트), 사용자 자리 `not_read`]. 프로젝트 파일이 없어 프로젝트 자리의 항목도 고정도 없다. `units`, `selection`, `images`는 없다.
   - `a_peer_faults`: 첫 테스트가 놓지 않은 `main.on`(6행)을 엔진이 테스트 끝에 역할의 안전 동작으로 놓는다(`hbs_engine.md` 16.10절의 H2: 2단계 `supply@1`은 `on`과 `off`를 쌍 `output`으로 선언한다. `hbs_plan.md` 4.13.4의 `left-held`, 행 h2의 요청 6). 그 줄 `{"k":"action","n":6,"step":<첫 테스트의 enter 단계>,"verb":"main.off","t":[0,0],"clock":"virtual","outcome":"done","release":"engine","source":"simulated"}`이 그 테스트의 `leave` 앞에 서고(16.5절의 읽기 8), 그 뒤의 `n`이 하나씩 밀린다.
   - 다른 여덟에는 해제가 없고, 가드의 실제 한계(묶음과 정격의 교집합), 그룹, 실효 주기, 쌍둥이 규칙이 줄을 바꾸지 않는다: 까닭을 16.6절에 하나씩 적었다.
2. **대화록 여덟** `fixtures/s2/transcripts/a_<id>.transcript`(`pass` 77줄, `fail_current` 87, `fail_teardown` 87, `foreign_setpoint` 21, `no_verdict` 25, `sim_faults` 21, `peer_faults` 41, `sim_lost` 15). 1단계 대화록에서 다른 것은 아래뿐이다(`hbs_wire.md` 21절).
   - 첫 줄 `hbs-transcript 1 bundle B`(행 j2의 요청 2. `hbs_wire.md` 20.11절의 4와 같은 규칙).
   - `initialize`의 `manifest_sha256`(양쪽)은 2단계 `supply.type.toml` 하나의 타입 집합 다이제스트 `2a591c5e1f077cdeab28fed2447c6bc177568a6b489a0f99f40d2136b0c1cde5`다(`board_a`의 역할은 `main` 하나).
   - `main`의 열기 답은 `hbs_wire.md` 20.2절의 표 그대로다(그룹 셋과 정격 둘, 행 j2의 요청 2).
   - `a_peer_faults`: `on`의 교환 뒤에 해제의 `device.invoke`(`off`, `rpc:7`, `c4`, 답 `done`) 하나. 그 뒤의 요청 id와 호출 번호가 하나씩 밀린다.
   - `a_sim_faults`: 1단계의 `device.subscribe`(`params` `{}`) 자리에 묶음 C의 `device.kick`(`params` `{}`)을 둔다(행 i2의 요청 6: 2단계 시뮬레이터는 `device.subscribe`의 `params`를 먼저 읽어 계약이 아닌 `detail`의 `rejected`를 낸다). 답은 1단계 그대로 `unsupported`이고 `detail`이 없다.
3. **`fixtures/s2/digests/runs.txt`**(새, 블록 스물). `registry.txt`의 꼴(둘째 칸이 이름표, 해시한 글이 블록 안): `run <id>` 여덟(행 j1의 `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `demo_fan`, `demo_fan_limit`. 행 j1의 요청 4, 첫 실행의 요청 6), `run a_<id>` 아홉, `types ecu_a`, `types rig_a`, `types board_a`(대화록의 악수 다이제스트. 행 j2가 `target\j2\`에 둔 해시한 글을 저장소에 올렸다). 해시한 글은 `target\j1\run_<id>.txt`, `target\j2\typeset_*.txt`, `target\j3\run_a_<id>.txt`, `target\j3\typeset_board_a.txt`이고, 값은 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 셌고 같았다. `a_pass`와 `a_sim_lost`는 1단계처럼 같은 입력이라 같은 값이다.
4. **`fixtures/README.md`의 2단계 절**(다시 썼다).
   - 파일 표: 예제 프로젝트 행에 `hbs_files::fixtures::example_project()`(와 `demo_project()`), 이미지 행에 `example.txt`의 두 이미지 다이제스트와 `digest_elf_ecu_{a,b}()`, `segments_elf_ecu()`(S2-C2 행 d1의 요청 6). `errors/*.diag`와 `boot.messages`를 두 행으로 나누고 `boot.messages`의 꼴(행 h2의 요청 5). `checks/`의 사례 파일과 `checks/duts/*.dut.toml`(주인 25, `dut_check_*`와 견준다, 행 h2의 요청 5). `.plan` 열 개의 id. 기록 행을 파일 이름과 fixture(`events_<id>()`, `result_<id>()`, `exit_<id>()`)로, 첨부, `stream_faults_raw.lines`(새 행), 기록 `variants.lines`(`line_variants_b()`), 대화록 행을 일곱과 데모 하나로, 대화록 `variants.lines`의 예외 줄, `a_<id>` 기록과 대화록 행(무엇이 다른지), 다이제스트 행(행 j1의 요청 6, 행 j2의 요청 2).
   - 새 소절 "다이제스트 파일의 두 꼴": 파일의 줄(둘째 칸이 경로)과 해시한 글의 블록(둘째 칸이 이름표: `registry.txt`, `demo.txt`, `runs.txt`)(S2-C2 행 f의 요청 5, 행 g의 요청 3). 머리의 `registry`가 레지스트리 내용 다이제스트라는 것(행 i3의 결정).
   - 새 소절 "Rust fixture (2단계)": `product_place()`, `example_project()`, `demo_project()`, 이미지 fixture, `plan_<id>()`·`runnable_<id>()`·`TEXT_PLAN_<ID>`, `completion_cases()`, `plan_every_form()`(결정 29절의 8), `check_cases()`·`error_corpus()`·`dut_check_*()`, 짝 `plan_<id>_s2()`·`runnable_<id>_s2()`(행 h2의 요청 5), `hbs_record`의 행 j1 fixture 이름(`records_b.rs`, `results_b.rs`, `stage2.rs`, 행 j1의 요청 4).
   - 물러나는 기준 표: "파일 목록은 행 j3이 이 표에 적는다"를 1단계 대화록 여덟, 기록 아홉, 그 다이제스트(`fixtures/s1/digests/runs.txt`, `digest_texts/`)의 목록으로 채웠다. 참으로 남는 1단계 변형 줄과 `peer_faults_results.lines`를 적었다.
   - 덧붙임 6(새): 2단계 적재로 돈 `a_<id>`의 `err`에 2단계 검사의 경고(`needs-hold`, `energize-unset`, `a_peer_faults`의 `left-held`)와 레지스트리 문제의 줄이 더해진다(행 h2의 요청 6. S2-N16b가 고정한다).
   - 결정 9절 행 b의 3(`fixtures/s2/errors/*.hbt`의 문장과 `DIAG_CASES`)은 S2-C1의 수정 회차가 이미 반영해 두었다. 그 문장과 물러나는 기준 표의 행을 그대로 두고 확인했다.
5. **시험**(새 시험 열둘).
   - `hbs_wire/tests/reissues/`(8): 기록마다 머리가 1단계 머리에 정한 바뀜만 한 것(값은 `registry.txt`, `std.txt`, `runs.txt`에서 읽는다)이고 본문 줄이 1단계 줄과 바이트로 같음(`a_peer_faults`는 해제 뒤의 `n`만 밀림). 해제 줄과 그 자리와 단계, 아홉 기록에 해제가 그 하나뿐임. 대화록마다 1단계 줄을 `serde_json`으로 읽어 바뀜만 한 뒤 다시 쓴 바이트가 그 줄임(해제 교환 둘 포함). `main`의 열기 답이 2단계 대화록 `s1_boot`의 것과 같음. `a_sim_faults`의 메서드가 묶음 A와 B 밖이고(`Method::parse`가 모르고 `device.subscribe`는 안다) 오류 넷에 `detail`이 없음. `runs.txt`의 블록이 이름표의 차례이고 열일곱 기록의 머리가 그 값을 인용하며 해시한 글이 머리의 `inputs`(타입 파일 밖)와 `registry`임. `types` 블록 셋의 파일 다이제스트가 그 프로필 기록의 `type` 입력이고 대화록이 그 값을 인용함. 열여덟 파일의 바이트 성질.
   - `hbs_simhost/tests/reissues/`(1): 여덟 대화록의 `initialize`가 2단계 `supply.type.toml`로 `hbs_files::registry_digest`가 셈하는 값을 요청과 답에 한 번씩 적고 1단계 타입 집합을 적지 않음. 멤버 이름을 글자로 쓰지 않는다.
   - `hbs_cli/tests/run_digests/`(3): 블록마다 값이 해시한 글의 `hbs_files::digest`. `run` 블록의 글이 그 실행이 읽는 파일(테스트 파일, 프로필, 모델, 목록의 프로필)을 다시 해시한 다이제스트와 레지스트리 내용 다이제스트(`registry.txt`, `demo.txt`)로 지은 글이고 값이 `run_inputs_digest`, 행 j1의 여덟은 `hbs_record::fixtures::run_input_digest_<id>()`. `types` 블록이 그 타입 파일들의 `registry_digest`.
   - 변이 여덟을 넣어 저마다 하나 이상의 시험이 잡는 것을 보고 되돌렸다(아래 "만든 방법"). 되돌린 뒤 생성 스크립트를 다시 돌린 바이트와 `sha256sum -c`로, `runs.txt`는 다시 지은 파일과 `cmp`로 같음을 보았다.
6. **문서.** `hbs_record.md` 16.6절(새): 기록 아홉의 표와 바뀜, 해제의 근거, 다른 여덟에 해제가 없고 2단계 규칙이 줄을 바꾸지 않는 까닭, `err`이 이 기록의 일이 아님, `runs.txt`의 꼴과 블록 표와 값, 만든 방법, 시험, 구현 꾸러미가 닫는 것. `hbs_wire.md` 21절(새): 대화록 여덟의 표와 바뀜 1~5, `trip`의 읽기, 시험, 구현 꾸러미가 닫는 것, 정한 것 넷. `hbs_sim.md` 26.1절: `a_sim_faults`가 `device.kick`을 둔다는 한 문장.
7. 진행: `.\tools\cargo.ps1 fmt --all`을 돌렸다. `clippy -p hbs_wire -p hbs_simhost -p hbs_cli --all-targets --all-features --locked -- -D warnings`는 처음에 `type_complexity` 하나(`hbs_cli` 시험의 반환 타입)로 멈춰 타입 이름을 하나 두어 고쳤다. 핵심 gate는 커밋 전의 작업 트리에서 첫 회에 통과했고 커밋은 그 트리 그대로다.

**만든 방법**

- 바뀜을 정한 것은 손이다: 위 1, 2의 바뀜을 계약 문서(`hbs_cli.md` 20.4절과 20.8절, `hbs_engine.md` 16.10~16.12절, `hbs_sim.md` 21.2절과 22절, `hbs_wire.md` 20.2절과 20.3절, `hbs_plan.md` 4.13.4절)에서 줄마다 정했다.
- `target\j3\gen.py`(커밋하지 않았다)가 1단계 기준(손으로 쓴 파일)에 그 바뀜만 글로 바꾸어 적었다: 머리 멤버 셋의 바꿈과 `packs`의 넣음, 해제 한 줄과 `n`, 형식 줄, 악수 다이제스트, 열기 답, 해제 교환과 번호, 메서드 이름. 바꿀 글이 정확히 한 번 있는지를 스크립트가 단언했다. 제품 코드를 부르지 않았다.
- 시험은 다른 길로 같은 줄을 짓는다: 1단계 줄을 `serde_json`(기능 `preserve_order`)으로 읽어 바꾸고 다시 쓴 바이트(먼저 1단계 줄 자신이 그렇게 같은 바이트로 다시 쓰이는지 본다).
- 변이 여덟(`target\j3\mut\`): 머리의 `registry`를 1단계 값으로, 해제 줄의 `release` 빼기, `a_fail_current` 본문의 값 하나, `a_sim_faults`의 메서드를 `device.subscribe`로 되돌리기, 열기 답의 정격 하나, `runs.txt`의 해시한 줄 한 자리, `a_no_verdict`의 타입 집합을 1단계 값으로(`hbs_simhost`의 시험도 잡았다), `a_peer_faults`의 호출 번호 하나. 저마다 `hbs_wire`의 시험 하나 이상이 실패했고, 여섯째는 `hbs_cli`의 시험 둘도 실패했다.

**고친 1단계·1부·2부 시험(수용 기준 2)**

- 없다. 시험을 더하기만 했다(`hbs_wire` 8, `hbs_simhost` 1, `hbs_cli` 3). 세 시험 대상의 뿌리 파일에는 모듈 한 줄과 문서 주석을 더했다.
- gate의 tests 단계: `test result:` 줄 43개, 통과 1716(행 j2의 1704에 이 행의 12), 실패 0, 무시 0.

**계획과 달라진 곳과 이유**

1. **시험의 자리.** 계획 7.1절 행 j3의 소유는 데이터 파일과 README뿐이다. 행마다 "a self-test per data file"이 있어야 해서 행 j2처럼 꾸러미 범위 안의 시험 폴더를 새로 두었다: 기록과 대화록을 일반 JSON으로 읽고 전송 필드 이름을 쓸 수 있는 `hbs_wire`, 타입 집합을 셀 수 있는 `hbs_simhost`, `runs.txt`를 읽는 쪽이고 `hbs_files`로 다시 해시할 수 있는 `hbs_cli`. 다른 행의 파일은 고치지 않았다(뿌리 파일의 모듈 줄 밖).
2. **`a_<id>`에 Rust fixture를 두지 않았다.** 본문이 1단계 기록의 것이라 타입 있는 꼴은 1단계의 `events_<id>()`이고, 머리만 다르다. 계획 7.1절의 행 j3도 fixture 파일을 소유하지 않는다. 시험은 파일을 직접 박아 넣는다.
3. **`runs.txt`에 `types` 블록 셋을 두었다.** 계획 1.2절의 `runs.txt`는 "the reference rows"이고, 1단계 `runs.txt`는 1단계 악수 다이제스트(그때의 레지스트리 다이제스트)의 글도 실었다. 2단계 머리에는 타입 집합 다이제스트가 없고 대화록만 인용하므로, 그 해시한 글이 저장소에 있게 하려고 같은 파일에 실었다(행 j2는 `target\`에만 두었다).
4. **`a_sim_faults`의 `trip`을 그대로 두었다**(`hbs_wire.md` 21.3절의 3). 2단계 `supply@1`에서 `trip`은 그룹 `protection`의 사건 읽기라 이 사례가 고정하는 것이 "타입에 없는 멤버"에서 "사건 읽기"로 바뀐다. 답의 바이트는 같다(`unsupported`, `detail` 없음). 다른 이름은 계약과 계획 어디에도 없어 지어내지 않았다(요청 3).
5. **`a_peer_faults`가 1단계와 다르다.** 재발행은 "1단계 시나리오를 2단계의 적재와 팩으로"이고 2단계 팩이 그 시나리오의 계획을 바꾼다(`left-held`, 행 h2의 요청 6). 그 결과(엔진의 해제)를 기록과 대화록에 실었다. 묶음 A와 기록 핵심의 줄 꼴은 그대로다(`release`는 행 d3의 넓힘이고 `suite`의 기록에도 있다).

**주도 세션에 넘길 요청**

1. **확인해 달라: `hbs_wire.md` 21.3절의 정한 것 넷과 `hbs_record.md` 16.6절.** 특히 형식 줄 `bundle B`, `a_sim_faults`의 `device.kick`, `a_peer_faults`의 해제(교환이 `on` 바로 뒤이고 재생 상대의 답이 `done`), `runs.txt`의 `types` 블록.
2. **S2-N15 지시에 넣을 것.** `tests/premises/`와 `tests/transcripts/`를 1단계 대화록에서 `a_<id>`로 옮긴다: 시뮬레이터가 답하는 여섯(`a_pass`, `a_fail_current`, `a_fail_teardown`, `a_foreign_setpoint`, `a_no_verdict`, `a_sim_faults`)의 입력은 `board_a`(또는 `board_a_foreign`), 모델, 2단계 `supply.type.toml` 하나다(`hbs_wire.md` 21.1절). 1단계 `premises`의 레지스트리 다이제스트(`a60433e3…`)는 `types board_a`(`2a591c5e…`)가 된다. `a_sim_faults`의 넷째 요청 `device.kick`은 `unsupported`이고 `params`를 읽지 않는다.
3. **`a_sim_faults`의 `trip`**(위 "달라진 곳" 4). "타입에 없는 멤버"의 사례를 따로 고정하려면 그 이름을 2단계 `supply@1`에 없는 이름으로 바꿔야 한다(계약 변경). 지금은 사건 읽기의 `unsupported`를 고정한다. 정해 달라.
4. **S2-N16b 지시에 넣을 것.**
   - 1단계 시나리오 아홉을 2단계 적재로 돌려 `a_<id>` 기록과 같고(`mask_header` 뒤), 머리의 `registry`와 `input_digest`가 `registry.txt`의 `registry std`와 `runs.txt`의 `run a_<id>`다. 재생 상대의 일지가 `a_<id>` 대화록의 `> ` 줄과 같다(`a_peer_faults`는 해제의 `off`가 하나 더 있다).
   - 각 실행의 `err`(README 덧붙임 6, `hbs_record.md` 16.6절): 1단계 기대에 2단계 검사의 경고와 레지스트리 문제의 줄이 더해진다. 정확한 줄은 이 행이 쓰지 않았다(계약 50의 메시지와 S2-N9b의 검사 본문이 정한다).
   - `runs.txt`의 블록의 글과 값은 `hbs_cli/tests/run_digests/`가 이미 본다. S2-N16b는 `hbs run`이 지은 값이 그 블록의 값인지를 본다.
5. **S2-N12 지시에 넣을 것.** `a_<id>` 기록과 대화록의 모든 줄이 읽히고 같은 바이트로 쓰인다(기록의 본문은 1단계 줄 그대로이고 머리는 2단계의 `packs`를 지닌다. 대화록의 `a_sim_faults` 넷째 요청은 묶음 밖이라 본문이 없다).
6. **S2-N11 지시에 넣을 것.** `a_peer_faults`의 fold는 1단계 `result_peer_faults()`에서 첫 테스트의 `engine_released`만 참이어야 한다(`hbs_record.md` 6.5절의 규칙 5).
7. **`a_<id>`의 결과 fixture.** 이 행은 `result_a_<id>()`를 두지 않았다(위 "달라진 곳" 2). S2-N11이나 S2-N16b가 `a_peer_faults`의 결과를 손의 값으로 견주려면 그 fixture가 필요하다: 계약 변경 꾸러미의 몫인지 정해 달라.
8. **`hbs_wire.md` 9.1절과 16절의 5**(1단계 `sim_faults`: "묶음 A에 없는 메서드 `device.subscribe`", "타입에 없는 멤버 `trip`")는 1단계 대화록에 대해 참으로 남는다. S2-N15가 1단계 대화록을 물리면 단계 끝 문서 손질에서 `a_sim_faults`로 맞춰 달라.

**확인하지 못한 것**

- 실제 시뮬레이터와 `hbs.exe`가 이 줄을 내는지(S2-N15, S2-N16b). 이 가지에서 2단계 쌍둥이(계약 24 세계), 열기의 `groups`와 `ratings`(`ratings_to_wire`), 가드의 정격 교집합, 엔진의 해제(H2)는 골격이다.
- 2단계 검사(S2-N9b)가 1단계 시나리오 파일에 내는 진단 전부. `hbs_plan.md` 4.13.4절의 짝과 `peer_faults`의 `left-held` 밖은 셈하지 않았다. 진단은 기록 줄이 아니므로 이 기록과 대화록은 그것에 기대지 않는다.
- G 크레이트는 빌드하지 않았다. 이 행은 G 크레이트가 읽는 파일을 바꾸지 않았다.

## 수용 기준별 근거

### 행 h1

1. **골격과 시험.**
   - 골격이 컴파일되고 fixture가 값을 준다.
   - 실제 본문마다 시험이 있다: `render`, `listed_profiles`, `with_images`, 종류, `into_runnable`, 1단계 `build`.
   - `.plan` 열 개는 `render(plan_<id>())`와 바이트로 같다.
   - `NotInThisStage`는 11절의 다섯 자리에만 있다. `the_stage_stub_stands_only_where_the_document_says`가 이것을 소스에서 본다.
2. **1단계, 1부, 2부의 시험.** 기대는 바꾸지 않았다.
   - 바꾼 것은 W-3의 모양 적응(부록 A 4.1절의 "Shape changes")과 사례 이름 하나(결정 16절)다.
   - gate의 tests 단계 결과: 결과 줄 50개, 통과 1612, 실패 0, 무시 0. `hbs_cli`의 lib 시험도 돌았다.
3. **계획 글.** 행 h1의 몫인 계획 글 열 개가 다 있다. 기록, 대화록, 재발행은 j1~j3의 몫이다.
4. **문서.** `hbs_plan.md`를 계약 43과 25의 문서로 다시 썼다(표면, 모양 바뀜, IR, 결합, 계획 글, 사전 점검, 닫힘, 완성, 보장, 가정하면 안 되는 것, 없는 것, 출처, 정한 것). `hbs_schema.md`도 고쳤다.
5. **범위.** 범위 밖을 고치지 않았다. gate Paths 단계에서 54개가 모두 허가되었다.

### 꾸러미 전체 (행 h1~j3, 행 j3이 적는다)

이 대조는 이 파일의 행마다의 소절, 커밋, gate 기록을 읽어 적었다. 행 j0(`f55196b`, 결정 34절의 1~10을 계약에 적은 행)은 이 파일에 소절이 없다: 그 행에 대해서는 커밋의 경로와 차이, `target\gate-j0.log`의 마지막 줄(`[gate] PASS (core: …)`)만 보았다.

**1. 행마다 골격, fixture, 진짜 함수의 시험, 기준 파일의 자기 시험, `NotInThisStage`의 자리, 핵심 gate.**

| 행 | 골격과 진짜 함수의 시험 | 기준 파일과 그 자기 시험 | `NotInThisStage` | gate |
|---|---|---|---|---|
| h1 | 계약 25 IR이 컴파일된다. 진짜: `render`, `listed_profiles`, `with_images`, 종류, `into_runnable`, 1단계 `build`(`tests/plan_texts`, `stage2_fixtures`, `skeleton`, `completion_table`, 단위 시험) | `.plan` 열 개가 `render(plan_<id>())`와 바이트로 같다 | `hbs_plan.md` 11절의 다섯 자리뿐(`the_stage_stub_stands_only_where_the_document_says`가 소스에서 본다) | PASS `5578b90` |
| h2, 29c | 29c의 새 타입(`LineValue` 등, `ValueKind`의 둘, 머리 멤버 둘)과 그 시험(`hbs_record/tests/line_values` 5, `hbs_wire/tests/line_values` 4) | 검사 파일 105개, 검사 프로필 둘, 말뭉치 `.diag` 둘, `boot.messages`, 짝 다섯(`hbs_plan/tests/checks` 19) | 읽기와 쓰기의 본문은 W-2 (a)의 답(`hbs_record.md` 4.5절, `hbs_wire.md` 8.1절) | PASS `75c8efa` |
| i1, i2 | 29d의 표면과 골격 자리(`hbs_engine/tests/stage_two` 7), 29e(`hbs_simhost` 단위 시험 1, `tests/premises`의 둘) | 없음(문서 절 17~27) | `hbs_engine.md` 16.2절의 자리 | PASS `4c43f09` |
| i3 | 계약 50과 29f의 표면, `check`·`plan`의 골격, 상한(`hbs_cli/tests/stage_two` 2와 `surface`, `limits`, `install`, `exit`, `text`, `main`의 넓힘) | 없음 | `hbs_cli.md` 20.11절의 자리 | PASS `cd78b77` |
| j0 | 결정 34절의 답: 선택(`hbs_plan/tests/selection`), 기록의 새 꼴(`hbs_record`·`hbs_wire`의 `tests/record_answers`), 정격 거부(`hbs_sim/tests/rating_reply`), 엔진(`hbs_engine/tests/stage_two`), `pack_units` | 없음 | (확인하지 못함: 소절이 없다) | PASS(`target\gate-j0.log`) |
| j1 | `hbs_record` fixture(`events_<id>()` 등)와 단계 참조의 이른 견줌(`hbs_engine/tests/steps/stage_two.rs`) | 기록 여덟, 첨부, 항목 원문, 기록 B부의 `variants.lines`(`hbs_record/tests/stage_two_runs` 6, `stage_two_records` 5). 고친 `stream_faults.hbt`와 `scenarios.txt`(`hbs_script/tests/s2_scenarios`) | 이 판의 `fold`가 B부 줄에 답하는 자리(`hbs_record.md` 6.4절) | PASS `c54888f`(막힌 첫 실행), `bdb3f2d` |
| j2 | 없음(데이터) | 대화록 여덟과 묶음 B의 `variants.lines`(`hbs_wire/tests/stage_two_transcripts` 17, `hbs_simhost/tests/stage_two_premises` 1) | 없음 | PASS `0d1c223` |
| j3 | 없음(데이터) | `a_<id>` 기록 아홉과 대화록 여덟, `runs.txt`(`hbs_wire/tests/reissues` 8, `hbs_simhost/tests/reissues` 1, `hbs_cli/tests/run_digests` 3) | 없음 | PASS `9af6608` |

- 요약 줄 `fixtures/s2/digests/*.txt` 가운데 이 꾸러미가 쓴 것: `scenarios.txt`(행 j1이 다시 냈다. `hbs_script`, `hbs_files`가 본다)와 `runs.txt`(행 j3. `hbs_cli/tests/run_digests`가 블록마다 SHA-256과 입력 파일을, `hbs_wire/tests/reissues`가 인용하는 기록과 대화록을 본다). 나머지 다이제스트 파일은 S2-C1, S2-C2의 것이다.
- 마지막 gate(행 j3)의 tests 단계: `test result:` 줄 43개, 통과 1716, 실패 0, 무시 0. 행 h1의 1612에서 꾸러미의 시험이 더해졌다.

**2. 1단계, 1부, 2부의 시험은 계획과 지시가 나열한 곳 말고는 고치지 않았다.** 행마다 고친 곳과 근거:

| 행 | 기대를 바꾼 시험 | 리터럴이나 모양만 바꾼 시험(W-3) |
|---|---|---|
| h1 | `hbs_plan/tests/cases`의 사례 이름 하나(`later_forms_are_not_supported_yet_by_the_binding`, 결정 16절). 기대는 그대로 | `hbs_engine/tests/{steps,lines}`, `hbs_plan/tests/{support,scenarios,properties,handover,nodes,cases}`(부록 A 4.1절의 모양 바뀜) |
| h2, 29c | `hbs_wire/tests/bundle_b`의 `log_levels_and_value_kinds_are_closed_tables`(`ValueKind`의 일곱, 결정 23절의 5 = 지시의 넓힘 3) | `hbs_record/tests/{builders,later_forms,spelling,support/record}`, `hbs_wire/tests/{generated,lines,widened}`, `hbs_engine/tests/{guard,lines,steps}`, `hbs_run_store/tests/append` |
| i1, i2 | 없음. `hbs_simhost/tests/premises`의 두 시험은 가르는 법만(지시의 행 i2) | `hbs_engine/tests/{harness,inputs,surface}`의 `OpenedRole` |
| i3 | 없음. `tests/exit`와 `text::tests`에 단언을 더했다 | `hbs_cli` `tests/args`, `tests/support`, `src/session.rs`의 `RunRequest` |
| j0 | 없음(차이를 읽었다) | `hbs_cli/tests/scenarios/peer.rs`, `hbs_record/tests/{builders,properties,steps,support/record,verdicts}`, `hbs_wire/tests/lines`, `hbs_engine/tests/surface`: `ActionOutcome::Issued`, `preflight: Vec::new()`, `nothing: None`, `ReadCause::Identity`의 갈래 |
| j1 | `hbs_script/tests/s2_scenarios`의 `stream_faults` step 제목 목록(계획 7.1절 행 j1: 시나리오 글을 고치고 그 fixture를 다시 낸다) | 없음 |
| j2, j3 | 없음 | 없음(시험 대상의 뿌리 파일에 모듈 줄만) |

**3. 시나리오마다 계획 글, 기록, 대화록, 1단계 기준의 2단계 짝, `a_<id>` 아홉.**

| 시나리오(계획 1.3절) | 계획 글 | 기록 | 대화록 |
|---|---|---|---|
| `s1_boot`, `s2_flash`, `s3_cycle`, `suite` | `fixtures/s2/plans/<id>.plan` | `fixtures/s2/runs/<id>.run.jsonl`(`s3_cycle`은 첨부도) | `fixtures/s2/transcripts/<id>.transcript` |
| `stream_faults` | 있다 | 있다(항목 원문 `stream_faults_raw.lines`) | 재생 상대의 각본 |
| `pair` | 있다(`build_run`) | 있다 | 있다 |
| `demo_fan` | 있다 | `fixtures/s2/demo/runs/` | `fixtures/s2/demo/transcripts/` |
| `demo_fan_limit` | 있다 | 있다(머리, `refused`, 꼬리) | 없다: 자식을 띄우지 않는다 |
| `ex_boot` | `ex_boot_ecu_a.plan`, `ex_boot_ecu_b.plan` | 없다: 실행 기준이 없다(OD-3) | 없다 |
| `sim_streams` | 없다: 시뮬레이터만의 시험이다 | 없다 | 있다 |
| `a_pass` … `a_sim_lost` | 1단계 계획 fixture(행 h1이 넓힌 IR로 다시 썼다)와 그 2단계 짝 다섯(행 h2). `.plan` 글은 없다(아래 "남은 것") | `fixtures/s2/runs/a_<id>.run.jsonl` 아홉 | `fixtures/s2/transcripts/a_<id>.transcript` 여덟(`limit_static`, `nothing`은 자식이 없고 `sim_faults`가 더해진다) |

- 1단계 기준 파일의 2단계 짝: 계획 fixture의 짝 다섯(`plan_<id>_s2()`, `runnable_<id>_s2()`, 나머지 넷은 2단계에도 참이다, `hbs_plan.md` 4.13.4절), 기록과 대화록의 `a_<id>`(행 j3), 1단계 진단 사례의 짝(`fixtures/s2/script/diag/`, S2-C1). 손으로 썼고 시험 대상 코드가 낸 것을 옮기지 않았다(행마다 "만든 방법").

**4. 설명 문서.** 넓힌 표면, 보장, 가정하면 안 되는 것, 이 단계에 없는 것, 출처를 적은 곳: `hbs_plan.md`(행 h1, h2, j0), `hbs_schema.md`(h1), `hbs_record.md`(29c, j0, j1 16.5절, j3 16.6절), `hbs_wire.md`(29c, j0, j2 20절, j3 21절), `hbs_engine.md`(i1 16절, j0), `hbs_sim.md` 17~27절(i2, j0, j2와 j3의 한 문장), `hbs_cli.md`(i3 20~21절, j0, j2의 한 문장), `hbs_testkit.md`(i3의 한 문장), `hbs_catalog.md` 23.13절(j0), `demo-pack.md`(j1 3.7절, j2), `fixtures/README.md`(j3). 지시의 "넘어온 것" 가운데 문서 항목: 행 h1의 여덟(h1 소절의 7), 행 h2(`boot.diag`의 세 줄 등, h2 소절), 행 i1(`ratings`와 `groups`의 출처 16.1절, 안전 동작이 아닌 동작이 켠 것을 3단계 관문 항목으로 16.10절), 행 i2(`ratings_to_wire`, `of_bundle_b`와 `handle`, `premises`의 둘, `text.rs`), 행 i3(`FLOW_SEND_SLOTS`, `find_project`의 경로와 글, 8절의 행, 명령 없음의 글), 행 j1(`s2_scenarios`의 파싱, `pair`의 기록, `hbs_record.md` 16절, `stream_faults`의 step), 행 j3(README의 항목들, 위 소절의 4). 각 행이 단계 끝 손질이나 물결 꾸러미에 넘긴 문서 항목은 그 행의 "주도 세션에 넘길 요청"에 있다.

**5. 범위.** 행마다 gate의 Paths 단계가 base 이후의 모든 경로를 범위 파일로 허가했다(마지막 행 j3: 306개). 행마다의 소유 경로 밖을 쓴 곳은 그 행의 "계획과 달라진 곳"에 적었다(행 i1·i2의 `hbs_cli/src/text.rs` 갈래, 행 j1·j2·j3의 시험 폴더, 행 h2·29c의 `hbs_run_store/src/units.rs` 시험 모듈).

## 설계 결정과 이유

### 행 h1

- 엔진은 1단계 모양으로 낮춘다. 그래서 run과 judge의 동작이 바뀌지 않는다.
- 큰 갈래와 큰 `Err`에는 이유를 단 `#[expect]`를 썼다.
- 계획 글은 원천 위치와 메시지를 쓰지 않는다. 슬롯은 `$이름#번호`로 쓴다.

## gate 출력

### 수정 회차(결정 39), 행 r3

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=0acdb2dd316c1d958412359ab27a55b6f43d8081; 296 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 296 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 309 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 594 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1407 files outside legacy/ (1405 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 139 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_catalog, hbs_cli, hbs_engine, hbs_plan, hbs_record, hbs_run_store, hbs_schema, hbs_script, hbs_sim, hbs_simhost, hbs_wire]; crate entries [hbs_schema, hbs_script, hbs_catalog, hbs_bench, hbs_files, hbs_plan, hbs_record, hbs_wire, hbs_run_store, hbs_sim, hbs_engine, hbs_simhost, hbs_cli, hbs_testkit]; readers of changed files [...] (이 줄의 뒤는 7972자라 줄였다)
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1651 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 455 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

전체 로그: `D:\hbstudio-wt\n1\target\r3\gate1.log`. 수정 회차의 앞 행의 로그: `target\r1\gate1.log`(r1, PASS), `target\r2\gate2.log`(r2, PASS).

### 행 h1
```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 54 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 54 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 289 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 385 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1115 files outside legacy/ (1113 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 183 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1227 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 257 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들과 `Selection` 줄. `Selection` 줄 내용: 주인 `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_schema`. crate 항목 열넷. 읽는 크레이트는 `hbs_plan`(`.plan` 열 개).
- 커밋은 gate를 통과한 트리 그대로다. 로그: `D:\hbstudio-wt\n3\target\gate-h1.log`

### 행 h2, 29c
```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 197 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 197 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 290 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 496 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1230 files outside legacy/ (1228 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 183 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1455 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 368 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄. `Selection` 줄 내용: 주인 `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_schema`, `hbs_wire`. crate 항목 열넷. 읽는 크레이트는 `hbs_plan`(`fixtures/s2/checks/`의 107개, `fixtures/s2/errors/`의 셋, `.plan` 열 개). 풀리지 않은 읽는 쪽 없음.
- gate는 커밋 전의 작업 트리에서 돌았고, 커밋은 그 트리 그대로다(그 뒤 고친 것 없음). 로그: `D:\hbstudio-wt\n3\target\gate-h2.log`

### 행 i1, i2
```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 213 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 213 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 290 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 496 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1231 files outside legacy/ (1229 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 215 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1456 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 368 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄. `Selection` 줄 내용: 주인 `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_schema`, `hbs_simhost`, `hbs_wire`. crate 항목 열넷. 읽는 크레이트는 `hbs_plan`(`fixtures/s2/checks/`의 107개, `fixtures/s2/errors/`의 셋, `.plan` 열 개). 풀리지 않은 읽는 쪽 없음.
- gate는 커밋 전의 작업 트리에서 첫 회에 통과했고, 커밋 `4c43f0987c8d1068bc4c03646e9b339553c33e13`은 그 트리 그대로다(그 뒤 고친 것 없음). 로그: `D:\hbstudio-wt\n3\target\gate-i1i2.log`

### 행 i3
```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 230 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 230 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 291 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 496 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1233 files outside legacy/ (1231 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 229 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1459 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 368 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄. `Selection` 줄 내용: 주인 `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_schema`, `hbs_simhost`, `hbs_wire`. crate 항목 열넷. 읽는 크레이트는 `hbs_plan`(`fixtures/s2/checks/`의 107개, `fixtures/s2/errors/`의 셋, `.plan` 열 개). 풀리지 않은 읽는 쪽 없음.
- gate는 커밋 전의 작업 트리에서 통과했고, 커밋 `cd78b775f7a3e2ecd18c4704babbe7adaa8fdb49`은 그 트리 그대로다(그 뒤 고친 것 없음). 로그: `D:\hbstudio-wt\n3\target\gate-i3.log`

### 행 j1

첫 실행(`c54888f`)의 gate 요약부는 `row-j1-first.md`에 있다(PASS, 240 경로, `test result:` 줄 50개, 통과 1662). 아래는 둘째 실행(마무리)이다.

```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 267 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 267 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 291 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 509 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1255 files outside legacy/ (1253 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 246 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1498 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 381 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄. `Selection` 줄 내용: 주인 `hbs_catalog`, `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_schema`, `hbs_script`, `hbs_sim`, `hbs_simhost`, `hbs_wire`. crate 항목 열넷. 바뀐 파일을 읽는 크레이트: `hbs_plan`(`checks` 107개, `errors` 셋, `.plan` 열 개), `hbs_record`(`fixtures/s2/runs/`의 기록 여섯·첨부·원문 파일·`variants.lines`, `fixtures/s2/demo/runs/`의 둘), `hbs_script`(`scenarios.txt`, `stream_faults.hbt`). 풀리지 않은 읽는 쪽 없음.
- tests 단계: `test result:` 줄 43개, 통과 1686, 실패 0, 무시 0.
- gate는 커밋 전의 작업 트리에서 첫 회에 통과했고, 커밋 `bdb3f2d59df8c1eaacbcff70c71594af37a9da5c`은 그 트리 그대로다(그 뒤 고친 것 없음). 로그: `D:\hbstudio-wt\n3\target\gate-j1b.log`

### 행 j2

```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 284 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 284 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 291 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 532 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1271 files outside legacy/ (1269 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 246 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1528 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 404 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄.
- `Selection` 줄 내용: 주인은 `hbs_catalog`, `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_schema`, `hbs_script`, `hbs_sim`, `hbs_simhost`, `hbs_wire`다. crate 항목은 열넷이다.
- 바뀐 파일을 읽는 크레이트: 앞 행들의 `hbs_plan`, `hbs_record`, `hbs_script`, 그리고 이 행의 `hbs_wire`(대화록 여덟과 `variants.lines`), `hbs_simhost`(대화록 여덟). 풀리지 않은 읽는 쪽은 없다.
- tests 단계: `test result:` 줄 43개, 통과 1704, 실패 0, 무시 0.
- gate는 커밋 전의 작업 트리에서 첫 회에 통과했다. 커밋 `0d1c223348107f294bdeaa7b2d9b1860e608f20a`은 그 트리 그대로다(그 뒤 고친 것 없음). 로그: `D:\hbstudio-wt\n3\target\gate-j2.log`(UTF-16)

### 행 j3

```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 306 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 306 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 291 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 599 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1292 files outside legacy/ (1290 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 246 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1595 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 468 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄.
- `Selection` 줄 내용: 주인은 `hbs_catalog`, `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_schema`, `hbs_script`, `hbs_sim`, `hbs_simhost`, `hbs_wire`다. crate 항목은 열넷이다. 이 행의 파일을 읽는 크레이트: `hbs_wire`(`a_<id>` 기록 아홉과 대화록 여덟, `runs.txt`), `hbs_simhost`(대화록 여덟), `hbs_cli`(`runs.txt`). 풀리지 않은 읽는 쪽은 없다.
- tests 단계: `test result:` 줄 43개, 통과 1716, 실패 0, 무시 0.
- gate는 커밋 전의 작업 트리에서 첫 회에 통과했다. 커밋 `9af66085b9cf6aa1ae05a76128bd1d7a7d6809f6`은 그 트리 그대로다(그 뒤 고친 것 없음). 로그: `D:\hbstudio-wt\n3\target\gate-j3.log`(UTF-8)

## 계약과 다른 점, 남은 것

### 행 h1

- 계약 25의 본문은 S2-N9a와 S2-N9b의 몫이다. 2단계 fixture는 그 결합이 낼 답이다.
- `hbs_schema`의 `tests/pack_units/`는 팩 id `demo`를 그대로 쓴다. 문서의 표만 `acme`로 바꿨고, 문서가 그 차이를 적는다.
- G 크레이트(`hbs_view_source`, `hbstudio`)는 `hbs_plan` fixture를 의존하지만 아직 쓰지 않는다. 전체 gate는 주도 세션의 몫이다.

### 행 j3 (꾸러미 전체에 남은 것)

- **`a_<id>`의 2단계 계획.** `a_<id>` 시나리오의 계획은 1단계 계획 fixture(1단계 `registry_std()`로 지은 것)와 그 2단계 짝 다섯뿐이다. 2단계 std 팩(`std_registry()`)으로 지은 계획 fixture와 `.plan` 글은 없다. 그 계획은 `peer_faults`에서 `left-held`가 서는 것(그리고 쌍둥이의 그룹, 정격, `RoleSafe`)이 다르다. 기록과 대화록은 계획의 진단에 기대지 않으므로 이 행은 쓰지 않았다. S2-N9b나 S2-N16b가 그것을 손의 값으로 견주려면 계약 변경이 필요하다.
- **골격인 채로 쓴 기준.** 이 꾸러미의 기준(계획, 검사, 기록, 대화록, 재발행)은 본문이 골격인 가지에서 손으로 썼다. 진짜 본문이 그 바이트를 내는지는 물결 꾸러미(S2-N9a/b, S2-N11~S2-N16b)가 처음 본다. 그때 어긋남은 계획 7.1절의 말대로 그 단위 하나의 값이다.
- **결과 fixture가 없는 기록.** `a_<id>` 아홉(행 j3 요청 7).
- **행 j0의 보고.** 이 파일에 행 j0의 소절이 없다. 그 행의 결정과 시험은 커밋 `f55196b`와 그 문서들(`hbs_record.md` 18절, `hbs_wire.md` 19절, `hbs_engine.md` 16절, `hbs_sim.md` 18.1·21절, `hbs_cli.md` 20절, `hbs_plan.md` 6절, `hbs_catalog.md` 23.13절)에 있다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

### 수정 회차(결정 39)

1. **새 기록 키와 정책 파일.** 기록 B부에 새 키가 넷 생겼다: `event` 줄의 `through_raw`(행 r2, C10), `refused` 줄의 진단 항목의 `profile`, `safe_order`, `file`(행 r3, C3). `tools/policy/wire-fields.txt`(보호)나 `wire-keys.txt`에 넣을지 정해 달라. 이 회차는 정책 파일을 고치지 않았다. `profile`과 `file`은 흔한 낱말이라 키로만 막는 `wire-keys.txt`가 맞아 보인다. 지금 `hbs_wire` 밖의 Rust 글자에 이 넷을 따옴표 친 키로 쓴 곳은 없다(gate의 scans 단계가 통과했다).
2. **C3를 셋으로 넓힌 것의 확인.** 결정 39절의 2는 `Profile` 데이터만 들었다. 이 회차는 `SafeOrder`와 `File`도 싣는다: 같은 회차의 C5와 C2가 그 데이터를 주었고, 빠지면 거부된 실행의 기록에서 모르는 이름과 앞 파일이 사라진다(`hbs_record.md` 19.2절, 19.3절의 9).
3. **C3의 이 판 동작.** S2-N12 전까지 쓰기는 `about`이 있는 `refused` 줄을 `Unencodable`로 거절한다(다른 29c 멤버와 같은 길). 그래서 이 판에서 그런 진단으로 거부된 실행은 기록 덧붙임이 `StoreError::Line`으로 실패하고 미완 기록과 그 오류로 멈춘다(`hbs_cli.md` 6.1절의 8). 데이터를 뺀 줄을 쓰지 않는다. 그 진단은 2단계의 꼴(`duts` 줄, `$dut`, `call dut.`, `safe_order`, 시험 파일 둘)에서만 난다. S2-N12의 지시에 세 멤버의 쓰기와 읽기(기준은 기록 `variants.lines`의 `n` 56)를 넣어 달라. 그 전에 세 멤버를 써야 한다면(S2-N16a가 먼저 2단계 입력의 거부를 기록한다든지) 정해 달라.
4. **C10의 엔진 자리 확인.** 엔진의 입력 `StreamBatch::through`가 `Option<hbs_record::LineThrough>`가 되었다(`hbs_engine.md` 16.24절의 6, `hbs_record.md` 19.3절의 10, `hbs_cli.md` 21.8절의 2). 행 r2가 "계약 29d와 29f의 판단"으로 넘긴 자리이고, 결정 C10("버리는 워터마크는 기록에 남는다")이 서려면 기록 줄을 쓰는 엔진이 그것을 받아야 해서 이 행이 정했다.
5. **물결 꾸러미의 지시에 넣을 것.**
   - S2-N14: 16.2절의 3에 더한 선언 넷의 본문(쌍의 보유와 H2, `not_known`의 L5, `[identify]`의 신원, `allow_unguarded`), F7의 신원 차례(16.15절의 `identity_mismatch_after_unverifiable`), F35의 기본값 채움(16.11절 "조건의 묶음"), C10의 `Raw`(세지 않고 `through_raw`로 씀), C12의 `at`, C13, E7의 주석(엔진 시험이 두 쪽을 본다).
   - S2-N16b: 받는 분류(F4), 중단 길(F6), C10(넘기지 않는 워터마크를 `Raw`로 줌), C12의 `at`, 20.14절의 넘김 목록(F25), A4·A9·A10(F26, F24, F27), `CliError::Units`(F31).
   - S2-N12: `through_raw`, `refused` 진단의 데이터 셋, F19의 빈 기호, F32의 `region` 주소 값, `read_refused`의 바이트.
   - S2-N11: C14의 넘김(`hbs_record.md` 6.3절의 1단계 시험 둘과 fold 본문).
   - S2-N15: C6, C7(S2-N16b까지 호스트가 정격과 그룹을 비운다), C20(1단계 대화록 시험을 `a_<id>`로 옮길 때 "타입에 없는 멤버 → `unsupported`" 기준이 남는다), C19의 예약한 이름.
   - S2-N9b: `hbs_plan.md` 17절의 넘김(`safe-order-*`의 `SafeOrder` 데이터, `suite` 23행의 경고, 프로필 없는 `left-held`).
6. **앞 행의 요청 가운데 판단인 것(고치지 않았다).**
   - r1의 9(a): 타입이 확인 읽기의 출처와 능력 그룹의 관계를 선언하는 키(계약 24). 있으면 C1의 넓은 규칙을 좁힐 수 있다(예: `can`의 `fd`). (b): 파일 그룹과 절차의 `about`을 완성 후보의 `help`로 볼지.
   - r2의 6: `hbs_cli.md` 20.16절의 9(실행 시계의 순간을 지니지 않은 메시지의 `Stream::at`), B8을 3단계 안전 관문 목록에 올리는 것(C11)과 벤치 어댑터의 중단 길, (선택) `hbs_files::InputError::Read`가 "없음"의 종류를 지니면 A9의 `try_exists`가 필요 없다.
   - r2의 7: `hbs_record.md` 19.4절의 1(판정 줄이 `skipped`나 `no_verdict`뿐인 범위의 판정)과 4(메시지 수준의 모르는 멤버 자신은 기록에 남지 않는다).
   - 확인을 기다리는 표: `hbs_engine.md` 16.23절(행 j0)과 16.24절(수정 회차), `hbs_sim.md` H36~H41, `hbs_record.md` 19.3절, `hbs_cli.md` 21.8절의 수정 회차 행, `hbs_plan.md` 15절의 68~73.
7. **G 차선과 전체 gate.** 이 worktree에서 G 차선 크레이트를 짓지 않았다. 이 회차가 바꾼 공개 표면(변경 요약의 "공개 표면과 G 차선")은 grep으로 G 크레이트, `hbs_run_store`, `hbs_testkit`이 쓰지 않는다. 병합 뒤 전체 gate로 확인해 달라.

### 행 h1

1. **행 i1 (엔진의 `NotInThisStage`).** 계획 2절 1번과 9절대로라면 엔진은 계약 25의 꼴에 `NotInThisStage`로 답해야 한다. 지금은 `ContextMismatch`다. 바꿀 자리는 `hbs_engine/src/fit.rs`의 `program`에 있는 `later` 한 곳이다.
2. **팩 그룹의 줄.** 둘 중 하나를 정해 달라.
   - 레지스트리(계약 26)가 그룹 명령 파일을 지닌다.
   - 적재기(S2-N16a, G 작업 공간)가 그 파일을 `pack_groups`로 넘긴다.
3. **확인할 판단: `stimulus_unconfirmed`와 `left-held`.**
   - 규칙은 `hbs_plan.md` 3.6절과 4.13절에 있다.
   - 그 결과 생기는 경고: suite 17행, stream_faults 38행, demo_fan 16행.
   - j1의 기록도 이 판단을 따른다.
4. **S2-N9a 지시에 넘김 적기.** 결합의 `always-needs-window`와 `empty-window`를 없애는 넘김이다. 1단계 시험 셋이 바뀐다: `tests/cases`의 두 사례와 `tests/kind`의 `KINDS`.
5. **수용 나누기.**
   - S2-N9a: 노드, 역할, 슬롯, 결합 진단.
   - S2-N9b: 정적 검사 진단(`left-held`, `stimulus-unconfirmed`).
6. **행 h2.**
   - 1단계 fixture의 2단계 짝은 `effective_period`, `needs-hold`, `energize-unset`을 가진다.
   - 4.13절의 정적 검사 절을 쓰고, 위 판단과 맞춘다.
7. **완성 표의 키워드.** 줄 머리 키워드의 목록과 차례를 정해 달라.
8. **행 j3.** `fixtures/README.md`에 `.plan` 파일, `completion_cases()`, `plan_every_form()`을 넣어 달라.
9. **행 i1의 `hbs_engine.md`.** 엔진이 계획을 1단계 모양으로 낮추는 것(`fit.rs`)을 적어 달라.
10. **확인할 값(OD-33).**
    - `MAX_REPEAT`: 1000000
    - `MAX_LOOP_DEPTH`: 8
    - `MAX_EACH_VALUES`: 1024
    - `MAX_PLAN_NODES`: 65536
    - `MAX_CLOSURE_FILES`: 64
    - `$dut.image.<이름>`의 값: 프로필이 쓴 경로(`Value::Path`)

### 행 h2~j3

행마다의 요청은 "변경 요약"의 그 행 소절 끝("주도 세션에 넘길 요청")에 있다. 행 j3의 요청은 여덟이다: 21.3절과 16.6절의 확인, S2-N15·S2-N16b·S2-N12·S2-N11 지시에 넣을 것, `a_sim_faults`의 `trip`, `a_<id>`의 결과 fixture, `hbs_wire.md` 9.1절과 16절의 5의 단계 끝 손질.

## 부록: 행 j0의 보고

행 j0의 닫는 에이전트가 report.md에 쓰지 못해 마지막 메시지로 낸 글을 주도 세션이 그대로 옮겼다.

S2-C3 행 j0 보고. report.md에 쓰지 않았다. 이 세션의 규칙이 하위 에이전트의 보고 파일 쓰기를 막는다(초안 파일 쓰기가 거절되었다). 지시("파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다")대로 report.md에 넣을 두 소절을 아래에 그대로 싣는다. 하나는 "변경 요약"의 `### 행 j0`이고, 다른 하나는 "gate 출력"의 `### 행 j0`이다. 행 j1의 소절도 report.md에 아직 없다(`row-j1-first.md`에 있다).

머리의 commit, gate 목록에 더할 것: 행 j0 `f55196b526f5f1a1c12c5393a8ea6500fa6ae798`, PASS.

---

### 행 j0

- 커밋: `f55196b526f5f1a1c12c5393a8ea6500fa6ae798`
  - 메시지: `S2-C3: 행 j0 (결정 34절의 계약 답: 채널이 없는 역할, s2_flash의 기록 줄, 선택과 pair, 시뮬레이터의 단위 표, 정격 거부, 구독, 사전 점검 거절의 기록)`
  - 부모는 행 j1의 `c54888f`다.
  - 바뀐 경로는 44개다. 수정이 40개이고 새 파일이 4개다.
  - 새 파일: `crates/hbs_record/tests/record_answers/mod.rs`, `crates/hbs_wire/tests/record_answers/mod.rs`, `crates/hbs_plan/tests/selection/mod.rs`, `crates/hbs_sim/tests/rating_reply/mod.rs`.
  - 모든 경로가 띄운 글이 준 경로 안이다: 크레이트 `hbs_record`, `hbs_wire`, `hbs_engine`, `hbs_sim`, `hbs_plan`, `hbs_cli`, 파일 `crates/hbs_catalog/src/registry.rs`, 문서 일곱. `hbs_catalog.md`는 23절 안만 고쳤다.
  - `hbs_simhost` 코드와 `hbs_catalog/tests`는 고치지 않았다.
  - 작업 트리는 깨끗하다.

**한 일 (결정 34절의 항목마다)**

1. **채널이 없는 역할(34절의 1).** 그런 장치의 채널은 하나이고 이름은 끝점 id(시뮬레이터에서 `twin`)다. 열기 답이 그 이름을 채널로 알린다: `"channels":["twin"]`.
   - 같은 이름을 쓰는 곳: 안전 계획 항목, `device.safe` 답, `invoke`와 `subscribe`의 `channel`, 기록의 `safe_plan`, `safe`, `end_state`.
   - 29e(`hbs_sim.md` 21.2, 21.3, 22, H23, H39, Q3의 답): 타입의 `per_channel`이 거짓이면 시뮬레이터가 끝점 id 하나를 싣는다. 계약 24의 `TwinOpened`는 그대로다.
   - 29d(`hbs_engine.md` 16.12, 16.14): 엔진의 4.4절은 그대로다. 쌍둥이 포트도 `twin`을 쓴다.
   - 50(`hbs_cli.md` 11.2, 6.5, 20.15의 22): 2단계 호스트는 그 채널이 끝점 id인지 본다. 아니면 알아듣지 못한 열기 답이다.
   - 29c(`hbs_record.md` 18.1): 채널 글이 끝점 id라는 것만 적었다. 꼴은 그대로다.
2. **`s2_flash`의 줄(34절의 2, 계약 29c).** 타입과 철자는 `hbs_record`에 있고 진짜다. 문서는 `hbs_record.md` 18절과 `hbs_engine.md` 16.11, 16.12다.
   - 둘째 묶음의 거부:
     - `GroupNotOffered { group }`(`group_not_offered`)
     - `OutsideRegion(Vec<RegionNote { from, range: AddressRange }>)`(`outside_region`)
     - `ImageUnavailable { from, image, cause: ImageCause }`(`image_unavailable`, 원인은 `no_entry`, `missing`, `unreadable`)
     - `IdentityMismatch(Box<IdentityNote { check, field, expected: Vec<LineValue>, got }>)`(`identity_mismatch`, 두 값)
     - `IdentityUnverified { check, cause: IdentityCause }`(`identity_unverified`, 원인 여덟)
   - 거부된 읽기: `ReadEvent::outcome`이 `ActionOutcome`이 되었다(W-3). `read` 줄에 `outcome` `refused`가 생기고, `action` 줄과 같은 `error`와 멤버를 쓴다.
   - 신원 읽기의 원인: `ReadCause::Identity`(`identity`).
   - 신원 불일치로 실행이 멈춘 줄: 고장 `FaultKind::IdentityMismatch`(`identity_mismatch`).
     - 차례: 거부된 `action`, 고장 줄, 열린 범위의 `leave`(`stopped_on_error`), 끝 안전화.
   - 보내는 것이 없는 역할의 안전 계획(행 i1의 요청 3, OD-64 (a)):
     - 타입: `SafePlanEvent::nothing: Option<SafeNothing>`, 갈래는 `Position(Name)`과 `NoneDeclared`.
     - 줄의 멤버: `nothing` {`reason`, `position`?}.
   - fold:
     - 원인이 `identity`이거나 결과가 `refused`인 `read`는 `NotInThisStage`다(S2-N11).
     - 나머지는 1단계 규칙으로 접힌다. 둘째 묶음의 거부는 오류이고, 고장은 종료 2이며, `nothing`은 결과를 바꾸지 않는다.
   - `hbs_wire`(`hbs_wire.md` 19.1):
     - 새 라벨 둘은 지금 쓰고 읽는다.
     - 새 멤버는 쓰기가 `Unencodable`로 거절하고, 읽기는 1단계의 답이다.
3. **`pair`(34절의 3).** 새 표면 `hbs_engine::roles_to_open(&RunnablePlan) -> Result<Vec<Name>, EngineError>`다.
   - 실행이 돌지 않는 부분만 쓰는 역할은 열지 않는다. 그런 부분은 선택이 뺀 테스트와, 고른 테스트가 없는 파일의 범위다.
   - 이 단계의 골격: 선택이 모든 테스트면 계획의 역할을 그대로 주고, 아니면 `NotInThisStage`다.
   - 고른 테스트가 없는 파일은 아무것도 돌지 않고 기록에 줄이 없다.
   - 문서: `hbs_engine.md` 16.9, `hbs_cli.md` 20.7의 11, `hbs_record.md` 16.4의 3과 5.
4. **선택이 엔진에 가는 길(34절의 5, 계약 25).**
   - 새 표면(진짜): `RunnablePlan::selected()`, `with_selected(Vec<usize>) -> Result<RunnablePlan, RunnablePlan>`.
   - `into_runnable`과 fixture의 `assemble`은 모든 테스트를 고른다.
   - 차례가 아니거나, 같은 번호가 둘이거나, 계획 밖인 목록은 계획을 그대로 돌려준다.
   - `Preflight::selected`에 건너뛴 테스트도 든다(뜻을 넓혔다).
   - 엔진(16.2의 2): 모든 테스트가 아닌 선택은 맞춤보다 먼저 `NotInThisStage`다.
5. **시뮬레이터의 단위 표(34절의 6).**
   - 계약 26(`registry.rs`, `hbs_catalog.md` 23.13): `Registry::pack_units() -> &[(TypeName, UnitDecl)]`. 본문은 진짜이고, `Content`의 필드 하나와 단위 시험 하나를 더했다.
   - `hbs_wire::record`(`hbs_wire.md` 19.2):
     - `pack_unit_table`은 진짜다. `unit_table`이 이것을 부른다.
     - `encode_units`와 `decode_units`는 골격이다. 단위 입력의 글은 머리 `units`의 철자다.
   - 29e(`hbs_sim.md` 18.1, 19.1의 3, H36~H38, Q1의 답):
     - 인자 `--input units <digest> <path>`를 더했다. 자리는 `type` 뒤, `dut` 앞이고, 없거나 하나다.
     - 시뮬레이터의 표는 그 목록의 `pack_unit_table`이다.
   - 50(`hbs_cli.md` 20.4의 A11, 20.8):
     - 머리의 `units`는 `pack_units()`다.
     - 같은 글을 입력 저장소에 두고 `--input units`로 준다.
     - `inputs`와 실행 입력 다이제스트에는 넣지 않는다.
6. **정격 거부(34절의 7, 계약 24).** 새 갈래 `TwinReply::OutsideRating { detail }`다.
   - 문서: `hbs_sim.md` 2.2, 5.5의 2, 13.13. 13.13의 표에서 행 2~5와 9가 `OutsideRating`이 되었고, 행 7은 인자의 확인이 먼저라 `Rejected`로 남는다.
   - 호스트(21.2)는 이 답을 `outcome` `rejected`로 옮긴다. H40, Q2의 답.
   - 시험: `tests/rating_reply/`.
7. **구독(34절의 8).** `hbs_sim.md` 21.2, H35, H41.
   - 사건 읽기의 구독은 부록 C대로 받는다.
   - 타입 스트림은 `twin.streams`에 있을 때만 받는다. 항목은 그 스트림이 `records`하는 읽기의 사건이다.
   - 쌍둥이가 내지 않는 스트림은 `unsupported`다. 열기 답의 그룹으로는 거르지 않는다.
   - 한 순간을 나눈 메시지에서는 마지막 메시지만 `through`를 싣는다(H27).
   - `hbs_engine.md` 16.14를 이것에 맞췄다.
8. **사전 점검 거절의 기록(34절의 9).**
   - 계약 25(`hbs_plan.md` 6.3): `PreflightKind::as_str()`(진짜, 케밥 철자 열둘). 거절에는 층이 없다. 원천이 없는 거절은 자리 없이 선다.
   - 계약 29c(`hbs_record.md` 18.1):
     - 타입: `Refused::preflight: Vec<PreflightRefusal { kind, subject, place: Option<RefusedPlace> }>`.
     - 줄의 멤버: `refusals` [{`kind`, `subject`, `in`?, `line`?, `column`?, `range`?}].
   - 계약 50: `hbs_cli.md` 20.7의 8.
9. **34절의 10.**
   - `hbs_record.md` 5.4에 `credit_exceeded`, `subscription_unknown`, `stream_budget`을 더했다. `hbs_cli.md` 21.6을 거기에 맞췄다.
   - `hbs_engine.md` 16.21의 낡은 문장을 고쳤다.

**W-3 모양 바뀜(기대는 그대로)**

- 바뀐 타입:
  - `Refused`에 `preflight`.
  - `SafePlanEvent`에 `nothing`.
  - `ReadEvent::outcome`이 `ActionOutcome`.
  - `ReadCause`에 `Identity`.
- 리터럴을 맞춘 곳:
  - `hbs_record`: fixture 다섯, fold, 시험 `builders`, `properties`, `support`, `verdicts`, `steps`.
  - `hbs_wire`: `line_read`, `line_write`, `tests/lines`의 한 줄.
  - `hbs_engine`: `src/run.rs`의 세 자리, `tests/surface`의 한 견줌.
  - `hbs_cli`: `src/run.rs`, `tests/scenarios/peer.rs`의 한 견줌.
- `RunnablePlan`에는 비공개 필드 하나가 더해졌다. 모든 `runnable_<id>()`는 `into_runnable`의 답과 그대로 같다.

**더한 시험(잡는 변이는 주석에 적었다)**

- `hbs_record/tests/record_answers/`(7)
- `hbs_wire/tests/record_answers/`(4)
- `hbs_plan/tests/selection/`(4)
- `hbs_engine/tests/stage_two`의 `a_selection_that_leaves_a_test_out_is_not_in_this_stage`(1)
- `hbs_sim/tests/rating_reply/`(1)
- `hbs_catalog` `src/registry.rs`의 단위 시험(1)
- 변이를 실제로 넣어 돌려 보지는 않았다.

**고친 1단계·1부·2부 시험(수용 기준 2)**

- 기대가 바뀐 시험은 없다.
- 리터럴과 견줌의 꼴만 바꿨다(W-3, 결정 34절의 2와 9):
  - `hbs_record`의 `tests/builders`, `tests/properties`, `tests/verdicts`, `tests/support/record.rs`, `tests/steps`. `steps`에서는 닫힌 `match`에 `Identity`를 "1단계 기록에 없는 원인"의 갈래로 더했다.
  - `hbs_wire`의 `tests/lines`.
  - `hbs_engine`의 `tests/surface`.
  - `hbs_cli`의 `tests/scenarios/peer.rs`.
- gate의 tests 단계: `test result:` 줄 43개(행 i3과 같은 셈법)다. 통과 1680, 실패 0, 무시 0이다.

**계획과 달라진 곳과 이유**

1. **이 가지에는 `hbs_sim`의 정격 본문과 `hbs_catalog`의 `build` 본문이 없다.**
   - 띄운 글은 그 둘의 "본문과 시험도 쓴다"고 했다. 그런데 그 본문(S2-N10, S2-N6)은 main에만 있다. 이 가지의 바탕은 `78149aa`다.
     - 이 가지의 `World::new`는 정격이 있는 쌍둥이를 골격으로 거부한다.
     - 이 가지의 `Registry::build`는 골격이다.
   - main을 이 가지에 합치는 것은 주도 세션의 일이다. 합치면 Paths 단계도 멈춘다.
   - 그래서 이 행은 갈래, 접근자, 필드, 문서, 이 가지에서 도는 시험만 썼다.
   - 세계가 `OutsideRating`으로 답하게 하는 일과 `pack_units`를 채우는 일은 3b 병합의 몫이다(요청 1).
2. **사전 점검 거절에 층을 주지 않았다.**
   - `hbs_schema::Layer`는 닫힌 셋이고 이 행의 범위 밖이다. 그 셋의 하나를 쓰면 단계가 섞인다.
   - 그래서 `refusals`라는 목록이 그 단계를 말한다.
   - 자리 없는 거절을 `RefusedDiagnostic`에 넣으려면 입력, 위치, 범위를 지어내야 한다.
3. **`Preflight::selected`의 뜻을 넓혔다.**
   - 건너뛴 테스트를 빼면 엔진이 건너뜀의 범위(S4)를 쓸 수 없다.
   - 이것과 `PreflightKind::as_str`(결정 34절의 9)이 `preflight.rs`에 있다.
   - 띄운 글은 `hbs_plan`에서 `RunnablePlan`의 표면만 고치라 했다. 그래서 `preflight.rs`에서는 문서 주석과 `as_str`만 고쳤고, 결합 코드는 건드리지 않았다.
4. **`safe_plan`에 `nothing`을 더했다.** 34절의 2의 목록에는 이름이 없다. 그러나 근거로 든 행 i1의 요청 3에 있고, `s2_flash`의 `probe`(`leave`)가 이 줄을 쓴다.
5. **신원 불일치는 새 줄 종류가 아니라 고장 줄 `identity_mismatch`로 적었다.** fold가 이미 고장을 종료 2로 접는다.
6. **`roles_to_open`을 엔진 크레이트의 함수 하나로 두었다.** 호스트(여는 쪽)와 엔진(`Started`를 보는 쪽)이 같은 목록을 써야 하기 때문이다.
7. **`IdentityMismatch`를 `Box`로 쌌다.** 싸지 않으면 엔진 가드의 `Result`가 clippy `result_large_err`에 걸린다.

**주도 세션에 넘길 요청**

1. **3b 병합에서 맞출 자리.**
   - (a) `hbs_sim`:
     - main의 `src/world.rs`에서 `rating_refusal` 자리의 `Rejected`를 `OutsideRating`으로 바꾼다.
     - main의 `tests/ratings/`, `tests/demo_twin/`과 정격 거부를 `Rejected`로 기대하는 사례를 바꾼다.
     - main 판 `hbs_sim.md` 1~16절의 정격 문장을 이 행의 2.2, 5.5의 2, 13.13에 맞춘다.
   - (b) `hbs_catalog`:
     - main의 `src/build.rs`가 `Content::pack_units`를 채운다(23.4의 5에서 넘기는 선언 목록).
     - `src/fixtures/registry.rs`와 `src/fixtures/demo.rs`의 레지스트리가 그 목록을 싣는다. 예: `registry_demo()`의 `(demo, rpm)`.
     - 근거: `hbs_catalog.md` 23.13.
   - (c) 이 행이 고친 `hbs_sim.md`, `hbs_catalog.md`의 줄이 main의 같은 문서와 부딪는 곳.
2. **확인해 달라: 사전 점검 거절의 꼴.** 층이 없는 `refusals` 목록과 자리 없는 거절이다. 근거는 `hbs_record.md` 18.5의 1과 `hbs_plan.md` 16의 3이다. 층의 철자가 필요하면 `Layer`를 넓히는 계약 변경이 따로 필요하다.
3. **확인해 달라: 이 행의 읽기 표.**
   - 표: `hbs_record.md` 18.5, `hbs_engine.md` 16.23, `hbs_sim.md` H36~H41, `hbs_cli.md` 20.15의 19~22, `hbs_plan.md` 16.
   - 특히 볼 것:
     - 신원 조건을 보는 차례.
     - 고장 줄과 그 차례.
     - 고른 테스트가 없는 파일의 범위가 쓰는 역할도 열지 않는 것.
     - 단위 입력을 입력 저장소에 두되 `inputs`와 다이제스트에 넣지 않는 것.
     - 채널 이름을 호스트가 확인하는 것.
4. **`wire-keys.txt`에 더할 이름(3b 병합 뒤).** `refusals`, `subject`, `nothing`, `position`, `group`, `region`, `first`, `last`, `image`, `identity`, `check`, `field`, `expected`. 이 행은 이 이름들을 Rust 글자로 쓰지 않았다.
5. **사전 점검 거절의 `err` 글을 정해 달라**(`hbs_cli.md` 20.16의 8). S2-N16b 전에 필요하다.
6. **지시에 넣을 것.**
   - S2-N11: 원인 `identity`와 결과 `refused`인 `read` 줄의 fold.
   - S2-N12: `hbs_record.md` 18.1의 바이트, `encode_units`와 `decode_units`의 본문.
   - S2-N14:
     - `roles_to_open`의 규칙.
     - 선택을 받는 엔진.
     - 둘째 묶음의 거부, 신원 읽기와 고장 줄, `nothing`.
     - 쌍둥이 포트의 채널 `twin`.
   - S2-N15: `--input units`, 채널 `twin`, `OutsideRating`을 `outcome` `rejected`로 옮기기, 구독을 거르기(`hbs_sim.md` 26.1).
   - S2-N16b: `hbs_cli.md` 20.7의 8, 9, 11, 20.8, 11.2.
   - 행 j1: 남은 기록 일곱과 첨부를 이 답으로 쓴다(`hbs_record.md` 16.5가 가리킨다).

**확인하지 못한 것**

- 이 가지에서는 `OutsideRating`과 `pack_units`의 채움이 돌지 않는다(위 1).
- 넓힌 동작은 본문이 없어 대 보지 못했다.
- G 크레이트는 빌드하지 않았다. grep으로 보면 바뀐 기록 타입을 짓는 G 크레이트는 이 가지에도 main에도 없다.

---

### gate 출력

### 행 j0
```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-C3\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 253 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 253 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 291 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 498 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1241 files outside legacy/ (1239 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 245 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1470 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 370 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄.
- `Selection` 줄의 내용:
  - 바뀐 파일의 주인: `hbs_catalog`, `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_schema`, `hbs_script`, `hbs_sim`, `hbs_simhost`, `hbs_wire`.
  - crate 항목은 열넷이다.
  - 바뀐 파일을 읽는 크레이트: `hbs_plan`(`checks`, `errors`, `.plan`), `hbs_record`(`demo_fan_limit.run.jsonl`, `variants.lines`), `hbs_script`(`scenarios.txt`, `stream_faults.hbt`).
  - 풀리지 않은 읽는 쪽은 없다.
- gate 직전에 `.\tools\cargo.ps1 fmt --all`을 같은 명령에서 돌렸다.
- 커밋은 gate가 통과한 트리 그대로다. 그 뒤에 고친 것은 없다.
- 로그: `D:\hbstudio-wt\n3\target\gate-j0.log`
