# AIC-V 수정 회차 1

- reviewed_commit: db88db9656abee9450d5b8f40608536bf86a8d0e | 검토: 없음(별도 검토가 붙지 않는 꾸러미) | 판정: 이 파일과 `packages/FR/judgment.md`의 「AIC-V」 절
- 앞 보고는 `report-r1.md`(status: blocked)다. 이 회차의 보고를 `report.md`에 새로 쓴다. "변경 요약"의 맨 앞에 아래 번호마다 한 일(고침, 또는 이의와 근거)을 적는다.
- **기준이 옮겨졌다.** 주도 세션이 main `79b9e61`(AIC-W 병합, `hbs_wire::operate`의 철자 함수 `as_str()` 등이 든다)을 `pkg/AIC-V`에 합쳤다(커밋 `39639256`). `scope.txt`의 `base`는 `79b9e61`이다. 같은 worktree, 같은 가지에 커밋을 더한다.
- **범위가 넓어졌다**(`scope.txt`): `crates/hbstudio/src/assembly_assist.rs`, `crates/hbs_assist/src/operate.rs`, `docs/interfaces/hbs_assist.md`, `crate hbs_assist`.

## 주도 세션의 판정

V1. **`hbstudio`의 `ConversationAction` 가림(R1, 막힘).** `crates/hbstudio/src/assembly_assist.rs`의 `chat()`에 새 갈래 둘의 팔을 더한다. 팔은 그 답을 모델에 그대로 넘긴다: `AnswerOperation`은 `Assist::answer_card`, `RevokeAllowed`는 `Assist::revoke_allowed`. 모델의 오류는 다른 갈래와 같은 꼴로 사람에게 보인다. 그 파일에서 그 밖의 것은 고치지 않는다(조립의 나머지는 AIC-P). 모델의 두 메서드 본문은 아직 골격이다(AIC-A가 채운다). 그 사이에 그 답이 그 오류로 보이는 것은 받는다.

V2. **인자 타입의 다시 내보내기(R2, R8).** 계약 변경을 주도 세션이 이 파일로 허락한다. `hbs_assist::operate`가 뷰에 필요한 `hbs_wire::operate`의 타입과 표를 다시 내보낸다: `Operation`의 인자 타입(`RecordFormat`, `LookSetting`, `SettingInput`, `RunTargetChoice`, `DebugAction`, `SimulationStart`, `BenchStart` 등 뷰와 시험이 짓고 읽는 것), 동작의 표(`OPERATIONS`나 이름으로 찾는 함수). `pub use`만 더한다. 새 타입이나 본문은 짓지 않는다. `docs/interfaces/hbs_assist.md`의 「AI 조작」에 그 목록을 적는다. 뷰는 인자의 철자 값을 표의 철자로 그린다(정직성 1절). `Debug` 글로 그리지 않는다. 철자 함수가 없는 타입(`SettingInput`)은 갈래로 가려 그린다. 늘 허용 줄의 제목은 이름으로 표에서 찾는다. 제목 시험은 서른다섯 동작 모두를 짓는다.

V3. **그려진 `수행함` 카드(R3).** 이 크레이트에서 짓지 않는다. `RawJson`을 다시 내보내지 않는다. `수행함`은 이 회차처럼 낱말 함수로 보고, 그려진 `수행함` 카드는 AIC-P의 앱 시험이 실제 모델로 본다. 보고의 「남은 것」에 적는다.

V4. **카드의 자리(R4).** 기록 끝, 카드의 차례로 둔다(지금 구현). 도구 호출과 잇는 id가 통로에 없기 때문이다. `docs/interfaces/hbs_view_conversation.md`의 「AI 조작 카드」에 그 꼴과 까닭을 적는다.

V5. **사실의 줄(R5).** 카드에 사실의 줄(`수행함 · 실행 <engine_run>` 같은 것)을 두지 않는다. 카드의 결과는 상태 줄이다(낱말, 이유, 승인). 뷰는 전송 필드 이름을 읽지 않는다. 사람은 조작의 결과를 앱의 해당 화면(실행 패널, 결과 보기, 탭)에서 본다. `hbs_view_conversation.md`와 `hbs_assist.md`에서 사실의 줄을 말하는 글을 이 뜻으로 고친다(범위 안의 문서만. 범위 밖 문서에 같은 글이 있으면 보고에 적는다).

V6. **`ChannelEnd::Io`의 이유(R6).** `통로가 닫힘: <시스템의 글>` / `Channel closed: <system text>`를 받는다. `ux.md` 3절의 문구 표에 그 행을 더한다(시스템의 글은 OS의 글 그대로).

V7. **R7(`hbs_view_run`의 `File not in the project`)은 이 꾸러미가 고치지 않는다.** AIC-P가 계약 59의 영어(`No such file in the project`)와 맞춘다.

## 수용 기준

1. 핵심 gate PASS(`hbstudio`가 컴파일되고 gate가 고른 모든 크레이트의 시험이 통과).
2. V2: 인자가 있는 동작 서른다섯 모두 카드의 인자 줄이 표의 철자로 그려진다(두 언어). 제목 시험이 서른다섯을 모두 견준다. 카드가 한도로 다 빠진 뒤에도 늘 허용 줄이 제목으로 보인다.
3. V1: `AnswerOperation`과 `RevokeAllowed`가 조립에서 모델의 그 메서드로 가는 것을 보는 시험(창 없는 앱 시험, 모델의 골격 오류가 사람의 글로 보임으로 보아도 된다).
4. V4·V5·V6이 계약 문서와 `ux.md` 3절에 있다.
5. 새 시험마다 잡을 변이를 보고에 적는다.
