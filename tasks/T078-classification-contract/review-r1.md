# T078 r1 리뷰
- task: T078-classification-contract | round: 1 | reviewed_commit: cf661db2e19e0ac387303c5b3373705e171fbe18
- main_at_review: 93c83413f65ad598046ba4ca2642bcd0c77fd823 | merge_tree: 19050b3a7c7e3eb9dd9cf958efdf3d729af569d0 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(21:39, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(매니저 규칙 20:5x)
   - 21:40:22에 여유 commit 10.1 GiB였다.
   - `review`·`review-3`에서 돌고 있는 cargo·rustc·시험 실행 파일은 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 93c8341이다. 지시서의 기준 ba6351c 뒤에 T076이 병합된 main이다.
   - `switch --detach 93c8341`, `merge --no-ff --no-edit cf661db`. 충돌은 없다. 시험 병합 커밋은 `1fbf802`, 트리는 `19050b3a`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 93c8341`).
   - 리뷰어 실행 조건(매니저 21:12 승인)에 따라 같은 프로세스 안의 `cargo` 함수가 clippy·test의 `-j` 값만 2로 바꿨다. 실제 인자는 기록에 남겼다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 15개 승인
     - 통과한 시험 912개
     - 21:40:23~21:47:05, 최소 여유 commit 3.7 GiB(다른 세션의 빌드와 겹친 때)
   - 끝난 뒤 남은 프로세스는 0개다.
4. **바뀐 경로**: 15개(+976/−19). 모두 지시서의 수정 가능 경로다.
   - `hbs_hilbench`: `src\{wire,model}.rs`, `tests\{classification,queries}.rs`, `fixtures\{README.md, classification-capabilities.json, classification-invalid.json}`
   - `hbs_hilbench_double`: `src\responses.rs`, `tests\contract.rs`, `README.md`, `fixtures\classified.{json,csv}`
   - `hbs_project\src\knowledge\{backend,tests}.rs`
   - `docs\interfaces\hbs_hilbench.md`
   - 매니페스트와 lock은 바뀌지 않았다.

## 지시서의 결정과 기준

- **R3**
  - P11의 키 글자(`command_classification`, `kind`, `wait`, `timeout_param`, `roles`, `items`, `complete`, `evidence`, `undetermined`)는 `hbs_hilbench\src\wire.rs`에만 있다.
  - 대역 fixture에는 대역 규칙대로 그 글자가 있다.
  - `hbs_knowledge_mcp\src\codec.rs`의 같은 낱말은 그 모듈 자신의 스냅샷 형식이고, 이번 변경과 무관하다.
- **결정 2: capability가 문을 연다**
  - `classification_supported`는 다음을 모두 만족할 때만 읽는다(HC-226 ②): `features.command_classification`이 객체이고, 중복 없는 `schema`의 원문이 `1`이다. 중복 검사는 escape를 푼 이름으로 한다.
  - 그 밖은 읽지 않고, capabilities는 성공이다. 기능 값은 원문으로 남는다(HC-197).
  - capability가 없으면 `classify_catalog`가 아무것도 하지 않으므로, P11 키의 형태가 틀려도 성공한다(HC-226 ①).
  - `CatalogReply`의 원소 원문은 명령과 일대일이다. `catalog()`가 모든 원소를 해석하고, 하나라도 틀리면 응답 전체가 실패하므로 zip이 어긋나지 않는다.
- **생성자의 실패**
  - `KnowledgeSnapshot::new`가 `Result<Self, Error>`가 되었다. 같은 일을 하는 두 번째 생성자는 없다.
  - 원소 원문은 이 안에서 소비되고 스냅샷에 남지 않는다.
  - T074의 호출 한 곳(`backend.rs`)이 그 실패를 `KnowledgeFailure`(조회 종류 catalog)로 돌려준다. 공급의 다른 동작은 그대로다.
- **결정 3: 값을 옮기는 규칙**(HC-227~230과 대조했다)
  - 알려진 글자는 내부 의미로 옮긴다. 모르는 글자는 `Other(원문)`이다.
  - `kind`·`wait.kind`·`evidence`의 `"undetermined"`와 키 없음은 "제공 안 됨"이다.
  - `timeout_param`은 conditional일 때만 필수로 읽고, 빈 문자열까지 보존한다.
  - `roles`는 `items` 문자열 배열을 순서와 중복 그대로 옮긴다. `complete`는 boolean 형태만 확인하고 옮기지 않는다.
  - `null`은 `optional`/`nonnull`에서 형태 오류다.
  - 근거는 기존 catalog 행에 HC-197·HC-226과 해당 키의 행을 더한 미검증이다.
  - P11 키는 HC-199의 키(`name`, `aliases`, `allowed_keys`, `lifecycle`, `effect`)와 겹치지 않는다.
- **형태 오류(기준 4)**
  - 오류 원소 전체를 발췌로 단다. catalog 조회 때의 stdout·stderr·exit를 보존하고, 부분 목록을 내지 않는다.
  - 모델 시험은 다음을 단정한다: 앞선 지식이 있던 재조회가 Failed/catalog가 되고, 경로 `$.commands[1].wait.timeout_param`, 원소 발췌, stderr 원문이 있고, 재조회가 없고, 열린 문서의 지식이 없음이 된다.
- **결정 4: 대역 시나리오 `classified`**
  - 응답은 손으로 쓴 `fixtures\classified.json`이다(R6). 클라이언트 코드·타입을 쓰지 않는다.
  - capabilities는 정상 시나리오의 기능에 `"command_classification":{"schema":1}`만 더한다.
  - 견본 CSV(데이터 17행)의 각 행 앞 주석에 문서 03의 절과 줄이 있다. 저는 문서 03 원문과 줄 번호를 하나씩 대조했다.
    - 슬롯 1/1: 공유 300(§1 L14·L19~L20)
    - 1/2: Expect-only 300(L15)
    - 1/3: 최소 5ms(L16)
    - 1/4: 추가 공유 대기 없음(L17)
    - 1/5·1/6: 직접 대기 50/100·100/0(§3 L45·L46)
    - 1/7: `waitTime` 없이 WindowTime 25(L43)
    - 1/8: 조건 상한 200, cycle 75(L49~L51)
    - TC 2·3: 자원·context가 TC 경계를 넘음(§2 L38, §5 L67~L68)
    - 증거 셋(§2 L36, §4 L55~L59)
    - README가 인용한 §5 L73도 실제 줄이다.
  - 가짜 이름만 쓰고, `FakeUnclassified`에는 키가 없다.
  - `FakeConditional`의 Action 분류가 이 가짜 명령에만 정한 예시라는 것을 README가 밝힌다.
- **기준 8**: 접점 7의 12절이 capability, 키 이동 표, 생성자·읽기 표면의 변경, 미검증, 설치본 결과가 그대로라는 것을 적는다. 가정 금지에 지시서가 요구한 둘(대역의 분류 = 실제 분류, capability 없음 = 분류 없음)과 넷을 더 적었다.
- **기준 9**: 보고서에 사용자 점검 순서가 있다(대역 복사 이름, 설정 1, 견본 CSV, 슬롯 화면과 다이어그램에서 볼 것).
- **접점 변경**: `CatalogReply.commands`(공개 필드)가 `commands() -> &[Command]`가 되었고, 생성자 반환형이 바뀌었다. 둘 다 접점 7 문서 12.1절에 있다. gate가 워크스페이스 전체를 컴파일했고, 바뀐 소비자는 수정 가능 경로 안뿐이다.

## 변이 시험

`cargo test <패키지> -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(PowerShell 도구 직접, 21:47:28부터. 시작 전 여유 commit 10.1 GiB, 다른 리뷰 빌드 0개). 패키지는 C1~C7이 `hbs_hilbench`·`hbs_hilbench_double`, C8이 `hbs_project`다.

**C5를 도는 중에 Claude Code가 이 PC의 메모리 부족으로 백그라운드 실행을 멈췄다.** C5~C8은 실행 결과가 없다. 멈춘 뒤 바뀐 파일을 `git checkout`으로 되돌렸다. worktree는 시험 병합 트리 `19050b3a`로 깨끗하고, 남은 프로세스는 0개다. 다시 돌리지 않았다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| C1 | capability 검사를 늘 참으로 | 잡힘(실행): 시험 넷(capability 부재, 미지원 capability, 형태 오류 표, 기존 `catalog_snapshot_retains_order_missing_empty_and_all_value_evidence`) |
| C2 | `schema`의 값을 보지 않음 | 잡힘(실행): `unsupported_capability_preserves_raw_value_without_capabilities_error` |
| C3 | `kind`의 `undetermined`를 Action으로 채움(숨은 기본값) | 잡힘(실행): `missing_undetermined_empty_roles_and_empty_timeout_remain_distinct` |
| C4 | 근거에서 HC-226과 해당 키의 행을 뺌 | 잡힘(실행): 시험 다섯(클라이언트 넷과 대역 계약 `classified_snapshot_supplies_only_fake_p11_semantics_and_other_queries_stay_normal`) |
| C5 | `roles.complete`의 형태 검사를 뺌 | 실행 못 함. 읽어서 확인: 형태 오류 표(`classification.rs` 264~293행)가 `complete` 없음·`null`·`1`을 `roles.complete`의 형태 오류로 단정하므로 실패할 것이다 |
| C6 | conditional의 `timeout_param`을 빈 문자열로 | 실행 못 함. 읽어서 확인: 83행이 `" 최대\n😀 "`의 보존을, 249행이 키 없음의 형태 오류를 단정한다 |
| C7 | 형태 오류에서 원소 발췌를 뺌 | 실행 못 함. 읽어서 확인: 333행이 발췌 바이트를 오류 원소 전체와 같다고 단정한다 |
| C8 | 공급의 실패를 KB status 조회로 표시 | 실행 못 함. 읽어서 확인: 모델 시험이 `failure.query == KnowledgeQuery::Catalog`를 단정한다 |

## 두 실행 맥락

권한이 사용인 두 번째 맥락(Git Bash에서 띄운 `powershell.exe`)은 메모리 부족 뒤라 돌리지 않았다. 새 대역 계약 시험은 기존의 대역 복사 helper(`contract.rs`의 `fs::copy`)를 그대로 쓴다. `hbs_hilbench`의 새 시험은 바이트만 다룬다. 새 파일 IO 코드는 없다.

## 결함

없음.

## 관찰

1. **실행하지 못한 것**: 변이 C5~C8과 두 번째 실행 맥락은 위 이유로 실행 결과가 없다. 읽어서 본 판단은 실행만큼 확실하지 않다. 메모리가 넉넉할 때 다시 돌릴지는 매니저가 정한다.
2. `roles.items`의 `"undetermined"`는 `Other`다(접점 7 문서 12.2절에 적혀 있다). HC-226 ⑥은 네 키의 값에 대한 것이고, HC-229는 역할을 정할 수 없으면 키를 뺀다고 하므로 맞다.
3. 원소 원문의 복사본은 catalog 응답 크기에 비례하고 스냅샷 생성까지만 산다(12.1절). 큰 catalog에서는 그동안 응답 크기만큼 더 든다.
