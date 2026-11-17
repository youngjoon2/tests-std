# T070 r1 리뷰
- task: T070-revision-display | round: 1 | reviewed_commit: 720177102d3470b013c74fbf928515b15339464e
- main_at_review: c35749229679d52bfcbd6c0db561379805a87d41 | merge_tree: 9ebe7d3962e0e53d5719326e249c9c8e722476a1 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)

## 수행한 검증

1. **시험 병합과 gate**
   - 시작 전 여유 commit은 12.4 GiB였다(8 GiB 이상). review worktree는 깨끗했다.
   - `switch --detach c357492`, `merge --no-ff --no-edit 7201771`. 충돌은 없다. 시험 병합 커밋은 `9f2d78c`, 트리는 `9ebe7d39`다.
   - main의 gate 사본으로 돌렸다. 같은 PowerShell 호출 안에서 `env.ps1`이 `hbstudio env OK`를 냈다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 15개
     - Paths 4개 승인
     - 통과한 시험 792개
     - 18:18:46~18:21:53(187초), 최소 여유 commit 9.4 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
2. **바뀐 경로**: 4개(+117 −1). `crates/hbs_doc/src/edit.rs`, 새 `crates/hbs_doc/tests/revision_display_contract.rs`, 접점 문서 둘이다. 매니페스트와 lock은 그대로다.

## 물은 것

1. **같은 revision은 같은 글자, 다른 revision은 다른 글자: 그렇다.**
   - `Display`는 `r` 다음에 내부 `u64`의 10진 표기를 그대로 쓴다(`write!(f, "r{}", self.0)`). 단사이고, 같음은 기존 `derive(PartialEq)`와 같다.
   - `display_distinguishes_revisions_through_edits_undo_and_redo`는 r0~r12(두 자리 포함)의 모든 쌍에서 "revision이 같다 ⇔ 글자가 같다"를 단정한다.
     - 그 가운데에는 같은 바이트로 돌아온 편집·undo·redo가 있다. 바이트가 같아도 글자는 다르다.
     - 보관한 값의 글자가 Editor가 나아간 뒤에도 그대로라는 것도 단정한다.
   - `unchanged_and_rejected_edits_keep_the_display_label`은 빈 묶음, 빈 이력의 undo/redo, 같은 원문 치환, 거절된 범위에서 revision과 글자가 그대로임을 단정한다.
2. **Debug 꼴이 아니다: 그렇다.** 기대 글자를 손으로 쓴 `"r0"`…`"r12"`로 단정한다. 타입 이름과 괄호가 없다(변이 D2).
3. **글자에서 revision을 되살리는 공개 길이 없다: 없다.**
   - `Revision(u64)`의 필드는 비공개다. `edit.rs`에서 `Revision`의 생성은 crate 안의 `Revision(0)` 등뿐이다. 이 작업이 더한 공개 구현은 `Display` 하나다(`FromStr`, `From<u64>`, `TryFrom`, serde 없음).
   - 문서 시험 `compile_fail,E0277`이 `"r1".parse::<hbs_doc::Revision>()`이 컴파일되지 않음을 고정한다.
   - 변이 D4(`FromStr`을 더함)에서 그 문서 시험이 실패했다. 이 문서 시험이 실제로 지키고 있다는 뜻이다.
4. **같음과 낡음 판정이 그대로다: 그렇다.**
   - `Revision`의 derive(`Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash`)와 발급 코드는 바뀌지 않았다.
   - `hbs_project`의 `RevisionStamp`(T061)와 다른 모듈의 코드는 건드리지 않았다. gate의 모델 신선도 시험이 그대로 통과했다.
5. **설명 문서의 "보장하지 않는 것": 있다.** 접점 1 문서 6.1(표면 표의 행)과 6.3(표시 계약)에 적혀 있다.
   - 유일성이나 정체성 대응을 보장하지 않는 범위: 다른 문서, 다른 Editor 수명(다시 열기·다시 파싱), 다른 앱 실행. 같은 글자가 다시 나올 수 있다.
   - 문자열의 비교·정렬로 낡음이나 순서를 판단하지 않는다.
   - 직렬화나 영속 식별자가 아니다. 저장한 글자를 되살리지 않는다.
   - 접점 2 문서 9.6의 문장은 "표시가 더해졌지만 직렬화·복원은 여전히 없고, 실행 기록은 아직 Debug 문자열을 불투명하게 보관한다"로 바뀌었다. 지금 구현과 맞다.

## 변이 시험

`cargo test -p hbs_doc -j 4 --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(PowerShell 도구 직접, 18:22:08~18:24:02, 시작 전 여유 commit 13.3 GiB). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| D1 | 글자를 늘 `r`로 | 잡힘: `display_distinguishes_revisions_through_edits_undo_and_redo` |
| D2 | 글자를 Debug 꼴로 | 잡힘: 같은 시험 |
| D3 | 번호를 10으로 나눈 나머지로(r0과 r10이 같아짐) | 잡힘: 같은 시험 |
| D4 | `FromStr`을 더함 | 잡힘: `edit.rs - edit::Revision (line 20) - compile fail` 문서 시험 |

## 결함

없음.

## 관찰

1. 다시 읽기(새 Editor)는 r0부터 다시 센다. 그래서 다시 읽은 뒤 낡은 결과에 "기준 r3"이 보이는 동안, 새 문서도 r3에 이를 수 있다. 화면이 "낡음(기준 r3)"만 보이면 사용자가 지금 r3과 같은 것으로 오해할 수 있다. 판정은 stamp로 하므로 맞다. 뷰에 붙이는 후속(T069의 남은 한 곳)에서는 다시 읽기 전의 결과임을 함께 보이는 문구를 고려하면 좋겠다.
2. `compile_fail`의 오류 번호(`E0277`) 대조는 rustdoc이 stable에서 하지 않을 수 있다. 그 경우에도 컴파일 실패 자체는 대조되므로(변이 D4) 지금 목적에는 충분하다.
