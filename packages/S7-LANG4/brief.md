# S7-LANG4: 한국어를 고정으로 고르는 기본

## 문제

수용 ACC-7.5(모든 화면의 글이 화면 언어를 따른다). S7-LANG3(`D:\hbstudio-wt\coord\packages\S7-LANG3\report.md`)이 화면 크레이트 23개의 한국어 전용 글을 없앴다. 그 보고의 "남은 것"에 따르면, 어휘 장치(`crates/hbstudio/tests/surface/one_language.rs`)는 짝을 쓰되 **한국어를 고정으로 고르는** 꼴을 보지 못한다:

- 화면 크레이트 안: `Language::Korean`이나 `|_, ko| ko`로 한국어를 고정해 고르는 기본 함수와 `Display`(`hbs_ui`의 키트 오류 `Display` 일곱, `hbs_shell` 넷, `hbstudio::text`의 `*_text`, `hbs_view_settings::text`, `hbs_view_source::strip`/`tables`, `hbs_workspace`의 `document_words::io_text` 등과 `breakpoints.rs`). 대부분은 시험이나 `Display`만 부른다고 하지만, 어느 화면 경로가 부르는지 장치가 보지 않는다.
- 화면 크레이트 밖이지만 화면에 닿는 것: `hbs_engine_client`의 `ClientError::detail()`(엔진 시작 실패의 세부, `hbs_station`의 `session.rs`), `hbs_machine_store`의 `StoreError` `Display`(팩 관리자의 "허용 기록을 읽지 못함 · {이유}").

## 목표

- 화면에 닿는 글은 어디서 오든 그 창의 화면 언어로 그려진다. 한국어를 고정으로 고르는 기본이 화면 경로에 없다.
- 장치에 둘째 규칙: 화면 크레이트의 제품 원문에서 한국어를 고정으로 고르는 꼴을 찾는다. 남겨야 하는 자리(예: 시험 전용, 설정을 읽기 전의 기본 영어처럼 까닭이 있는 고정)가 있으면 그 까닭이 보이는 꼴로만 남긴다.
- 화면 밖 크레이트의 두 오류(`ClientError::detail()`, `StoreError`)가 화면 언어로 보인다.

## 필독

- `AGENTS.md`, 이 폴더의 `scope.txt`
- `D:\hbstudio-wt\coord\packages\S7-LANG2\report.md`, `S7-LANG3\report.md`(장치와 쓴 방식)
- `docs/adr/0037-ui-language-and-typing-free-authoring.md`, `docs/spec/ux.md` 3절, `docs/spec/requirements.md`의 UI-14·ACC-7.5
- 판정 `D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 84절의 5, 86절의 12, 91절의 4

## 범위 밖

- 전송·기록·파일의 철자, CLI의 기계 출력, 엔진이 쓴 산문(판정 91.4의 이름 붙은 한계). ux 3절 표의 낱말.

## 수용 기준

1. 장치의 둘째 규칙이 화면 크레이트 23개에서 0건이고, 위 목록의 한 자리를 한국어 고정 선택으로 되살리면 실패하는 변이 시험이 있다(크레이트마다 하나 이상, 보고에 이름 붙인다).
2. `ClientError::detail()`이 닿는 엔진 시작 실패의 세부와 `StoreError`가 닿는 팩 관리자의 글을 창 없는 시험(또는 그 화면의 모델 시험)이 두 언어로 읽는다.
3. 지운 기본 함수와 `Display`를 부르던 화면 경로가 모두 화면 언어를 받는다(컴파일러로 찾은 호출자를 보고에 적는다).
4. 핵심 gate가 통과한다.

## 보고

`D:\hbstudio-wt\coord\packages\S7-LANG4\report.md`(AGENTS.md 8절의 꼴). 조율 폴더에 쓰지 못하면 마지막 메시지에 보고 본문 전체를 둔다.
