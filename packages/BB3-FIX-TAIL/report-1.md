# BB3-FIX-TAIL 보고 (1회차)
- rev: 21 | package: BB3-FIX-TAIL | status: done
- branch: pkg/BB3-FIX-TAIL | commit: d3da4e0aa55aaa2d6943455b5f4b431bd5f02036 | gate: PASS

> 주도 세션이 옮김: 에이전트의 마지막 메시지 본문이다. 에이전트는 보고 파일을 쓰지 못했다(하네스가 거절).

## 변경 요약
1. **J101의 코드 주석(주석만).** `crates/hbs_files/src/held_path.rs`
   - 모듈 주석과 `holds_a_folder`의 주석을 계약 `hbs_files.md`의 「바로잡음」과 같은 사실로 고쳤다.
     - 조상 폴더의 핸들은 그 폴더의 이름 바꾸기를 막지 않는다.
     - 지키는 성질은 최종 이름을 다시 묻는 데서 온다(`NameChanged`). 조립은 수행 바로 전에 경로 검사를 다시 돌린다.
   - 시험 `a_folder_that_is_a_reparse_point_holds_the_names_below_it`의 doc 주석도 고쳤다. 시험 이름은 그대로 두었다.
2. **J85 꼴(`assess_new`) 고침.** `crates/hbstudio/src/assembly_assist_review.rs`
   - 대상 자리 판단을 `nothing_at(target, found)`로 나눴다. 있으면 `파일이 이미 있음`이고, "없음"이면 빈 자리다.
   - 그 밖의 오류는 `ReviewRefusal::NoAnalysis`다. 글은 경로 검사의 `paths::not_checked`(→ `system_text`, 통로 `operate::not_checked`)가 짓는다: `경로를 확인하지 못함 {대상}: {운영체제의 글 | 시스템의 글 없음}`.
   - 시험: `new_file_target::a_target_that_could_not_be_checked_says_the_systems_text`
     - 두 언어를 본다.
     - 오류 경우 둘: 코드 5의 OS 오류, 코드 없는 실제 NUL 오류.
     - 옛 꼴에서 실패하는 것을 확인했다.
   - **조립의 다른 `{:?}` 꼴.** 찾은 것 넷은 모두 사람의 글이 아니다:
     - `unreachable!` 패닉 글
     - 탭 내부 id
     - 시험 assert
     - 장면 도구
3. **`고른 기록 없음`의 영어.**
   - `StageFailure::NoRecord`의 영어를 `No record chosen`에서 `No record selected`로 바꿨다.
   - 괄호 안의 소문자 꼴은 그대로다.
   - 시험: `failure_words::the_stage_five_notices_are_in_both_languages`(옛 글에서 실패를 확인함)

문서: `hbstudio.md`(`symlink_metadata` 항목), `ux.md` 3절 「새 파일 제안의 검토」.

## 사람이 보는 글이 바뀐 곳
| 자리 | 전 | 뒤 |
|---|---|---|
| AI 새 파일 검토 행 메모(대상 자리를 묻는 일이 "없음" 밖의 오류로 끝남) | `경로를 확인하지 못함 · {대상} · {ErrorKind Debug}` | `쓸 수 없음(검사할 수 없음) · 경로를 확인하지 못함 {대상}: {운영체제의 글}`(코드 없으면 `시스템의 글 없음`) |
| 5단계 명령 알림 `StageFailure::NoRecord`(영어) | `No record chosen` | `No record selected` |

## 설계 결정과 이유
- **`Explained` 대신 `NoAnalysis`.** `Explained`의 세부는 두 언어에 같은 글 하나다. 그래서 `시스템의 글 없음` 짝을 실을 수 없다. `NoAnalysis(LocalizedText)`가 계약 `hbs_assist.md` 「새 파일의 제안」과 맞는다.
- **같은 함수.** 새 파일 행과 조작 카드가 같은 함수(`paths::not_checked`)와 같은 규칙을 쓴다.
- **`nothing_at`.** 파일 시스템 없이 시험하려고 나눴다.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **새 파일 메모의 두 꼴.** 대상을 쥐지 않은 경우(`Assembly::new_file`)는 여전히 `경로를 확인하지 못함 · {대상}`이다. 오류 값이 없는 경우라 고치지 않았다.
- **`io_text_in`(`hbs_workspace`, 계약 ER-2).** 글이 비고 OS 코드도 없으면 `ErrorKind`의 철자를 낸다. 범위 밖이다.
- **`unknown_text_in`과 통로 글의 Debug 철자.** 문서가 그 꼴로 정한 것이라 J85 대상이 아니다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- **`docs/manual/README.md`** 「AI가 제안한 새 파일」의 글 표(6924행 근처): 새 꼴과, 두 꼴이 남는 경우.
- **`docs/architecture/code-map/app.md`.** `assembly_assist_review.rs`의 `nothing_at`, `operate::not_checked`.
- **`docs/spec/glossary.md`.** `시스템의 글 없음`이 쓰이는 곳.

## 리드에게 요청
1. 시험 이름 `a_folder_that_is_a_reparse_point_holds_the_names_below_it`의 변경(`hbs_files.md` 시험 목록과 함께)
2. `io_text_in`의 `ErrorKind` 철자 대체를 J85에 맞출지
3. 새 파일 메모의 두 꼴을 맞출지

REPORT BB3-FIX-TAIL d3da4e0aa55aaa2d6943455b5f4b431bd5f02036 gate=PASS
