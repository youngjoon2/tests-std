# FU-GA 대화 닫기 검토의 경미 넷, 견본 창의 토글, 단계 보기의 층 시험, 주석 둘 (G)

## 문제

공통 `D:\hbstudio-wt\coord\packages\FU\common.md`를 본다. 이어받기 안내 3.4절의 다음 항목이다.

1. **대화 닫기 검토(꾸러미 AIC-CLOSE의 별도 검토 `D:\hbstudio-wt\coord\packages\AIC-CLOSE\review.md`)의 경미 넷.**
   - F1: `docs/interfaces/hbs_control_mcp.md` 5절은 서버를 기다리던 답만 말한다. 코드(`crates/hbs_assist/src/operate/link.rs`의 `close_with`)와 `docs/interfaces/hbs_assist.md`는 쓰이지 않은 답을 모두 끊는다.
   - F2: 채널 스레드가 패닉하면 보고가 끊기고 `ChannelEnd::Closed`를 보낸다. 사람에게는 정상 닫힘과 같게 보인다.
   - F3: `crates/hbs_assist/src/operate/link/tests.rs`의 시험은 모두 일을 끝까지 돌리고, `link::Closing`을 버려서 `Drop`이 닫는 것을 보는 시험이 없다.
   - F4: 같은 파일의 `answers_taken_are_written_without_the_tasks_next_turn`이 시험 스레드에서 막히는 읽기를 쓴다. 깨진 판에서 그 시험이 끝나지 않는다(이 크레이트의 dev 의존에 한도 있는 감독기가 없다).
2. **견본 창의 토글.** `crates/hbs_ui/examples/gallery/main.rs`의 쪽 여덟에 키트 `Toggle`을 쓰는 쪽이 없다(꾸러미 AIC-TGL이 토글을 들였다).
3. **단계 보기의 층.** `StepsFrame::layer`를 직접 보는 시험이 없다(`crates/hbs_view_steps/tests/`, `crates/hbstudio/tests/`).
4. **주석 둘.** `crates/hbs_view_settings/src/text.rs`가 `[fault_text]`를 가리키지만 함수 이름은 `fault_text_in`이다. `crates/hbs_view_problems/Cargo.toml`의 `src/fixtures/` 설명이 실제(`#[cfg(test)]` 단위 시험 하나)와 다르다.

## 목표

1. F1: 계약 59 5절의 글을 코드대로 넓힌다. F2: 채널 스레드의 패닉이 정상 닫힘과 다른 끝으로 보이게 한다(어떤 끝 낱말로 보일지는 `ux.md` 3절의 고정 어휘와 계약 59의 끝 값에서 고른다. 없으면 만들지 말고 보고한다). F3: `Closing`을 버리면 닫히는 것을 보는 시험. F4: 그 시험이 깨진 판에서도 끝나게 한다(한도 있는 감독기 `hbs_testkit`을 dev 의존으로 들이는 것은 승인한다. 다른 길이 낫다면 이유를 적는다).
2. 견본 창에 토글 쪽을 더한다(꺼짐, 켜짐, 꺼진(쓸 수 없는) 토글, 두 테마). 견본은 사람이 띄우는 예제다. 띄우지 않는다.
3. `StepsFrame::layer`를 보는 시험을 더한다. 그 필드의 뜻은 코드와 계약 `docs/interfaces/hbs_view_steps.md`에서 읽는다.
4. 주석 둘을 코드대로 고친다.

## 판단 (주도 세션)

1. F2의 끝은 사람에게 보이는 값이다(AGENTS.md 2절의 6: 없는 것을 정상으로 바꾸지 않는다). 패닉의 원문을 기록이나 화면에 어떻게 남길지는 계약 59와 `hbs_assist.md`가 정한 꼴 안에서 정한다.
2. `crates/hbs_view_problems/Cargo.toml`, `crates/hbs_assist/Cargo.toml`(dev 의존)은 `protected` 줄로 허락한다. `Cargo.lock`이 바뀌면 그 줄만이어야 한다.

## 범위

`scope.txt`의 경로다.

## 수용 기준

1. F1~F4가 고쳐졌고, F2·F3·F4마다 시험이 잡는 변이를 보고에 적었다.
2. 견본 창이 빌드된다(`.\tools\cargo.ps1 build -p hbs_ui --example gallery`).
3. 층의 시험이 있다.
4. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\FU-GA\report.md`

## 범위의 덧말 (주도 세션)

같은 물결의 다른 꾸러미와 범위가 겹치지 않게 나눴다. 시험 하네스 파일(`crates/hbs_cli/tests/hbs_cli.rs`, `crates/hbstudio/tests/hbstudio.rs` 같은 것)은 범위에 든 꾸러미만 고친다. 범위 밖의 파일을 고쳐야 하면 멈추고 보고한다(뒤의 문서 꾸러미 FU-DOC가 문서 몫을 모은다).
