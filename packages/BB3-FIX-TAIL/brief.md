# BB3-FIX-TAIL BB3 문서 꾸러미가 찾은 코드의 끝 (구현 에이전트, g1)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\BB3-FIX\common.md`를 끝까지 읽는다. GUI를 띄우지 않는다.
- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/BB3-FIX-TAIL`, base는 `scope.txt`의 `base`다.
- **원천.** `D:\hbstudio-wt\coord\packages\BB3-FIX-DOC\report.md`의 「리드에게 요청」 1~3과 판정 J104(`packages/BB3/judgment.md`)다.

## 고칠 것

1. **J101의 코드 주석.** `crates/hbs_files/src/held_path.rs`의 주석 둘이 J101이 바로잡은 주장을 그대로 한다. 계약 `hbs_files.md`의 「바로잡음」과 같은 사실로 고친다. 주석만 고치고 동작은 바꾸지 않는다.
   - 모듈 주석의 「the directory handles keeping its final name stable」
   - `holds_a_folder`의 「holds the names below it」
2. **J85 꼴이 남은 곳.** 이유 세부에 Rust `ErrorKind`의 `Debug` 꼴이 실리지 않게 한다(J85: Rust가 지은 글을 시스템의 글로 싣지 않는다).
   - 자리: `crates/hbstudio/src/assembly_assist_review.rs`의 `assess_new`. 지금은 이유를 `format!("{} · {:?}", file.target, found.kind())`로 짓는다.
   - 세부는 운영체제의 글이거나 `ux.md` 3절의 고정 낱말이다(BB3-FIX-OP의 `system_text`와 같은 규칙).
   - 같은 꼴(`{:?}`로 지은 사람의 글)이 조립의 다른 곳에도 있는지 찾는다. 찾은 곳은 고치거나, 사람의 글이 아닌 까닭을 보고에 적는다.
   - 두 언어의 시험이 있다.
3. **`고른 기록 없음`의 영어.**
   - 지금 영어가 셋이다: `No record selected`, 괄호 안의 `no record selected`, `No record chosen`(`assembly_stage5.rs`의 `StageFailure::NoRecord`와 그 시험).
   - 용어집과 `ux.md`의 `No record selected`로 맞춘다. 괄호 안의 소문자 꼴은 다른 이유 글(`Unavailable (no open document tab)`)과 같은 규칙이므로 그대로 둔다.
   - 시험이 그 글을 본다.

## 수용 기준

1. 2와 3에는 고침과 그것을 잡는 시험이 있다. 1은 주석만 고친다.
2. 사람이 보는 글이 바뀐 곳의 목록(전과 뒤)이 보고에 있다.
3. 핵심 gate PASS.

## 보고

공통의 「보고」대로 한다. 마지막 줄은 `REPORT BB3-FIX-TAIL <커밋> gate=PASS|FAIL`이다.
