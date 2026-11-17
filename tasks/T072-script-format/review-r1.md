# T072 r1 리뷰
- task: T072-script-format | round: 1 | reviewed_commit: e8173b11b07418fff09eb24a01561e4ea0147c1a
- main_at_review: cd15706b1d50a79266cf9dd0a8e9e3da875e8115 | merge_tree: fcf958735f84a78d559eea5f3d7e5a872045d003 | conflict: 없음
- gate_on_merge: 후보 커밋의 gate PASS(main의 gate는 예상대로 dependencies에서 `Unclassified workspace module 'hbs_script'`) | verdict: PASS(경미 1)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 운영 변경(조율 폴더 `notes\process-change-2026-11-17.md`)에 따라 보고를 보고 스스로 시작했다(19:37, START 보냄). 리뷰 깊이: 전체.

## 수행한 검증

1. **시험 병합**
   - 시작 전 여유 commit은 12.9 GiB였다(8 GiB 이상). review worktree는 깨끗했다.
   - `switch --detach cd15706`, `merge --no-ff --no-edit e8173b1`. 충돌은 없다. 시험 병합 커밋은 `47dd035`, 트리는 `fcf95873`이다.
2. **gate 둘**(`reviewer.md` 3절. 이 작업이 `tools\gate.ps1`을 고친다)
   - **main의 사본**(blob a06ad12, 19:37:49~19:42:54)
     - inputs·toolchain·format·clippy·tests(통과 846개)를 지났다.
     - dependencies에서 `[gate] FAIL [dependencies]: Unclassified workspace module 'hbs_script'; approve its layer in the gate policy.`로 멈췄다.
     - 새 모듈의 계층을 표에 올리는 것이 이 작업의 일이므로 예상된 실패다(`workflow.md` 7절).
   - **후보 커밋의 사본**(시험 병합 트리의 `tools\gate.ps1`, blob ab9e99f, 19:43:39~19:47:50, 251초, 최소 여유 commit 6.5 GiB)
     - PASS, exit 0
     - 워크스페이스 모듈 17개, Paths 13개 승인, 통과한 시험 846개
   - 같은 PowerShell 호출 안에서 `env.ps1`이 `hbstudio env OK`를 냈다. 끝난 뒤 남은 프로세스는 0개다.
   - `tools\test-gate.ps1`은 다시 돌리지 않았다. 개발자가 26개 경우 PASS를 보고했고(3,107초), gate의 변경이 모듈 표 두 줄뿐이다(아래). 리뷰어 규칙은 후보 사본의 gate를 요구한다.
3. **바뀐 경로**: 13개(+1565 −1)
   - 새 `crates/hbs_script/**`(`lib`, `model`, `parse`, `value`, `generate`, `fixtures`, 시험 둘)
   - 새 `docs/interfaces/hbs_script.md`
   - 루트 members 한 줄, lock의 `hbs_script` 항목 8줄, `tools/gate.ps1`의 두 줄
   - 새 외부 패키지는 없다.

## gate의 변경(기준 2)

```powershell
$pure = @('hbs_doc', 'hbs_catalog', 'hbs_plan', 'hbs_debug', 'hbs_script')
hbs_script = @('hbs_doc')
```

- 다른 순수 모듈의 허용 목록은 손으로 쓴 목록이라 `hbs_script`가 들지 않는다. 그래서 그것들은 `hbs_script`에 의존할 수 없다.
- IO·모델·UI·뷰의 허용 목록은 `$pure`에서 만들어지므로 의존할 수 있다(결정 2).
- `hbs_ui = @()`와 `hbs_shell = @('hbs_ui')`는 그대로다. 그 밖의 gate 동작은 바뀌지 않았다.
- 개발자가 `hbs_catalog`, `hbs_plan`을 임시로 의존에 넣어 dependencies 단계의 방향 오류로 실패함을 보였다(보고서의 원문).

## 지시서의 결정과 기준

- **경계(기준 1·3)**
  - 일반 의존은 `hbs_doc` 하나이고, dev 의존은 proptest =1.12.0(std)이다.
  - `src`에 `std::fs`, `std::process`, `std::net`, `std::env`, 스레드 생성이 없다(검색 0건).
  - 명령 이름을 보는 생성 코드가 없다. 생성은 `LineKind`와 창 값만 본다.
- **무손실(결정 5, 기준 4~6)**
  - 원문은 `String` 하나이고 `serialize`는 그 바이트를 복사한다.
  - 줄 경계는 CRLF/CR/LF를 그대로 기록한다. BOM은 따로 표시한다.
  - 잘못된 줄은 `LineKind::Invalid`와 진단(줄, 글자 단위 열, 바이트 위치, 원문)으로 남는다.
  - UTF-8이 아니면 `ParseError::InvalidUtf8 { valid_up_to, error_len }`이다.
  - 속성 시험이 임의 UTF-8에서 round-trip과 panic 없음을 단정한다(고정 seed, 각 256회).
- **어휘(결정 4)**
  - 들여쓰기는 0/2/4칸이다. 탭 들여쓰기와 그 밖의 폭은 오류다.
  - 값은 맨 앞이 `"`이면 전체 인용이다(`\" \\ \t \r \n`). 아니면 공백 또는 `|`까지(Params)나 줄 끝까지(Description)다.
  - `#`로 시작하는 줄(들여쓰기 뒤)은 주석이다.
  - `raw "<CSV 물리 한 줄과 그 EOL>"`가 형식으로 적을 수 없는 행을 나른다. 적을 수 없는 값은 셀 안의 CR/LF와 빈 Command뿐이라고 명세 2.3에 적혀 있다.
  - 같은 tc·slot 블록의 반복과 내림차순을 허용하고, 파일 순서 그대로다.
- **생성(결정 6, 기준 7~16)**
  - 헤더는 첫 줄이다. 출력은 UTF-8, BOM 없음, LF다.
  - 쉼표나 따옴표가 든 셀, 그리고 앞 공백 뒤 `#`로 시작하는 첫 셀만 CSV 인용하고 따옴표는 두 번 적는다.
  - WindowTime은 행 `@` → slot `window` → 빈 셀 순이다. 명시한 `@""`는 빈 값으로 덮는다.
  - 오류가 하나라도 있으면 `GenerateError`에 진단 전부를 담고 CSV는 없다.
  - raw는 바이트 그대로이고, EOL 없는 raw 뒤의 출력과 CR+LF로 합쳐지는 경계는 진단한다.
- **대응표(결정 7, 기준 17·18)**
  - CSV 줄 ↔ 원천 줄 양방향과 줄 종류(헤더, 행, 주석, 빈 줄, raw)를 낸다.
  - 행마다 `WindowOrigin::Row/Slot{line}/Empty`를 낸다.
- **산출물 감지(결정 8)**
  - "직전 저장 원천을 다시 생성한 바이트와 디스크의 CSV 비교"를 골랐다(명세 5절).
  - CSV에 표시를 더하지 않으므로 헤더 앞 `#` 줄 가정이 필요 없다.
  - 원천의 주석은 헤더 뒤에 낸다.
- **명세(기준 19)**: 1~8절에 다음이 있다.
  - 문법, 인용, 완전성과 raw, 오류와 회복, 생성
  - 대응표, 감지, 가져오기 표(F2), 슬롯 창의 참고 표(HC-151~154의 근거별 표시), fixture
  - 호출자가 가정하면 안 되는 셋(7절 끝)

## 찔러 본 것

- **인용 부호가 짝이 맞지 않는 주석**
  - 형식의 `# say "hi`와 `# note "open`(slot 안)을 생성했다. 생성 CSV에서 주석은 `#` 줄로 헤더 뒤에 나온다.
  - `hbs_doc`이 진단 없이 두 행을 정확히 읽었다(`1,1,A,k=v,300,first` 등).
  - 주석 줄의 `"`가 뒤의 행을 열린 인용으로 삼키지 않는다.
  - 탐침 시험은 review worktree에 잠시 두고 지웠다. 커밋하지 않았다.

## 변이 시험

`cargo test -p hbs_script -j 4 --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(PowerShell 도구 직접, 19:49:56~19:50:54. 시작 전 여유 commit 10.6 GiB). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| G1 | 첫 셀의 `#` 인용을 뺌 | 잡힘: `quote_syntax_preserves_all_special_characters`, 속성 `single_line_cells_always_decode_without_loss` |
| G2 | CSV 따옴표를 두 번 적지 않음 | 잡힘: 시험 셋 |
| G3 | slot 창이 행 `@`보다 앞섬 | 잡힘: `literal_cells_and_absent_vs_explicit_empty_window` |
| G4 | 빈 창을 `0`으로 | 잡힘: 시험 넷 |
| G5 | 오류가 있어도 생성 | 잡힘: 시험 넷(속성 시험 포함) |
| P1 | BOM을 첫 줄에 넣어 해석 | 잡힘: 시험 셋 |
| P2 | EOL 없는 raw 뒤 출력의 진단을 뺌 | 잡힘: `raw_boundaries_never_silently_join_physical_lines` |
| **P3** | **slot 머리말을 해석할 때 slot 맥락을 지우지 않음** | **살아남음(F1)** |
| Q1 | `quote_value`가 탭을 그대로 씀 | 잡힘: `quote_syntax_preserves_all_special_characters` |

## 결함

**F1 [경미] 잘못된 slot 머리말 뒤의 행이 앞 slot에 붙지 않는다는 명세의 약속을 지키는 시험이 없다.** `crates/hbs_script/src/parse.rs`의 indent 2 갈래 첫 줄 `context.slot = None;`. 명세 `docs/interfaces/hbs_script.md` 2.4절: "잘못된 slot 머리말은 slot 맥락을 끝낸다. … 실패한 머리말 아래 행이 직전 블록에 잘못 붙지 않게 한다."

- 실패 방식
  - 그 줄을 빼도(변이 P3) `hbs_script`의 시험이 모두 통과한다.
  - 그러면 `tc 1 / slot 1 / 행 A / slot(번호 없음) / 행 B`에서 B의 `LineKind::Row.slot_line`이 slot 1을 가리키고, B에는 `RowOutsideSlot`이 나지 않는다.
  - 생성은 오류 때문에 막히므로 CSV는 영향이 없다.
  - 그러나 해석 결과의 부모 연결은 공개 표면(`LineKind::Row { tc_line, slot_line }`)이다. 오류가 있는 문서를 보이는 F2(편집)와 F4(화면)가 그 행을 앞 slot의 행으로 보일 수 있다.
- 지금 시험이 잡지 못하는 이유: `malformed_lexemes_and_parent_recovery_are_explicit`는 번호 없는 `tc` 뒤의 slot과 행을 다룬다. tc 갈래는 맥락 전체를 지우므로 slot 갈래의 줄을 거치지 않는다.
- 지금 코드는 맞다. 경미이고 후속 후보다.

## 관찰

1. **잘못된 들여쓰기 한 줄이 그 뒤 같은 slot의 올바른 행들까지 `RowOutsideSlot`으로 만든다**(명세 2.4의 "잘못된 들여쓰기는 둘 다 끝낸다"). 앞 블록에 잘못 붙이지 않는 보수적 선택이고 생성도 막히므로 맞다. 다만 오타 하나에 진단이 여럿 나올 수 있으니, F4 화면이 첫 원인을 앞세워 보이면 좋겠다.
2. 생성에 `unreachable!` 둘(행이 tc/slot이 아닌 줄에 연결됨, `Invalid` 줄)이 있다.
   - 둘 다 해석기가 만든 불변식에 기대는 자리이고, 외부 입력으로 닿지 않는다.
   - 속성 시험이 임의 UTF-8의 생성에서 panic 없음을 단정한다(변이 G5에서 실패로 드러남).
3. 생성 CSV의 인용·LF가 hilbench에서 같게 읽힌다는 것은 HC-146이다. 보고서의 제안(HC-146의 적용 대상에 생성 쪽을 더함)은 매니저가 정할 일이다.
4. `hbs_doc`은 주석 줄 안의 `"`를 인용으로 보지 않았다(위 탐침). hilbench가 주석 줄을 무시하는지는 문서 02 §1 L27의 범위이고, 줄 안 내용의 처리까지는 문서에 없다.
