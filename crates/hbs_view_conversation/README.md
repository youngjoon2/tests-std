# AI 대화 패널 1차 1부

Workspace가 소유하는 대화·실행 줄 서비스를 표시하는 뷰다. 조립이 다음 순서로 쓴다.

1. 앱의 키 바인딩과 `hbs_view_conversation::install_keymap(cx)`를 등록한다.
2. 마지막에 `hbs_ui::install_text_input_keymap(cx)`를 호출한다. 생성자/render는 키를 등록하지 않는다.
3. 창의 Workspace, KnowledgeSupply, SettingsService, ConversationService, LaunchService를 조립이 만들고 보관한다.
4. `create(workspace, conversation, launch, knowledge_executable, appearance, window, cx)`로 패널 엔터티를 만든다. 지식 통로 경로는 조립의 명시적 값이다. 뷰는 서비스를 만들거나 실행 파일을 찾지 않는다.
5. 창 닫기는 조립에서 `ConversationService::close` → Ended/CloseReport 관찰 → 실패와 남은 경로 표시 → 소유권 해제 순서다. 패널을 숨기는 것은 대화 닫기가 아니다.

`ConversationPanel::new`도 같은 인자를 받는다. `mark_as_fixture`는 주입 대본을 쓰는 견본의 머리에 ‘가짜 자료’를 표시하는 명시적 표면이며, 실패 시 대체 경로나 서비스 교체가 아니다.

## 화면과 키

머리에는 단계·세션·열 때의 지식·확인 대기·닫기 결과를 표시한다. 닫힌 상태의 에이전트 선택 → 새 prepare → 확인 카드 → ‘띄우기’만 open을 한 번 호출한다. 확인 카드의 요청은 소비되며 취소·재선택 때 재사용되지 않는다. 로그인 안내는 인증 필요인 열기 오류에만 나온다.

가운데는 턴별 가상 기록이다. TextPages를 순서대로 읽어 최대 80 Unicode scalar 또는 LF까지의 표시 조각으로 준비한다. 원문을 합치거나 잘라 버리지 않는다. 좁은 폭에 잘린 조각은 툴팁에서 읽는다. 사용자/에이전트/생각, 도구의 원문 kind·status·title, 계획, 알림, 짧은 원문, 종료 이유, 잘림을 구분한다. 원문 사건 미리보기는 160 scalar이며 잘림을 명시한다. 이 숫자는 고정 높이 목록을 위한 Studio의 표시 정책이지 모델/ACP 한도가 아니다.

아래에는 대기 글, 첨부 칩, 여러 줄 입력, 사용량, 보내기·정지·닫기가 있다. 하나의 보이는 CSV만 문서 전체로 캡처한다. 칩은 캡처 당시 이름/revision/범위다. 대기 글 편집은 입력이 비어 있을 때 시작하며 `edit_queued` 성공 뒤 비운다. 대기 글이 먼저 처리되면 입력을 보존하고 거절을 보인다.

| 키 | 동작 |
|---|---|
| Tab / Shift+Tab | 패널 FocusRegion 안의 보이는 조작 자리 순환 |
| Enter / Space | 포커스 단추 활성화 |
| 입력란 Enter | 비조합일 때 보내기 또는 대기 글 편집 저장 |
| Shift+Enter | 줄바꿈(키트 동작) |
| 조합 중 Enter | native 조합 경로만 유지(키트 동작) |
| 입력란 Escape | 대기 글 편집 종료, 입력 유지 |
| 기록 Up/Down/Home/End, PageUp/PageDown | 가상 기록 이동(키트 동작) |
| Shift+Alt+A / Shift+Alt+X | 현재 `active.pending_permissions`의 첫 요청 한 번 허용/거절 |

단축키 문맥은 `HbsConversation`이다. 첫 대기 도구 ID를 머리에 표시한다. 여러 요청을 한 번에 처리하지 않으며, 반복 호출은 같은 요청을 중복 전송하지 않는다. 카드 선택지는 에이전트 name과 원문 kind를 그대로 표시한다. 항상/미지 선택지는 이유 있는 비활성이다. `reject_once`가 없으면 Reject의 턴 취소 결과를 그대로 표시한다. 과거 AwaitingDecision은 현재 권한이 아니다.

끝 따라가기는 게시 직전 마지막으로 그린 프레임에서 이전 마지막 행의 아래끝이 뷰포트 안(1 DIP 오차 이내)에 있거나 기록이 비었을 때만 적용한다. 사용자가 위로 이동한 상태에서는 새 글이 위치를 바꾸지 않는다. End로 마지막 행을 다시 보이면 이후 게시부터 따라간다.

문구 상수는 `src/labels.rs`다. ACP v1 발췌 §4.2의 다섯 종료 이유, §5의 도구 kind 10종/status 4종, §5.1의 선택지 kind 4종을 원문과 한국어로 표시한다. `end_turn`은 TC 생성/편집 성공 판정이 아니며 취소 쓰기만으로 ‘취소됨’을 만들지 않는다.

## 검증과 견본

`src/tests.rs`는 공유 `conversation_display` 대본과 TestPlatform을 사용한다. `fixtures/scenes.rs`는 프로세스 없는 재사용 장면이다. `examples/conversation.rs`는 같은 공개 ScriptBackend와 메모리 지식 backend를 사용한다. 실행 파일 옆의 배타적으로 만든 가짜 폴더만 사용하며 실제 사용자 설정/Local AppData/에이전트를 쓰지 않는다. gate가 견본도 컴파일하고 시험한다. 개발자는 실제 창을 열지 않는다.

사용자 확인 필요(15분): 메뉴의 각 장면에서 고르기·확인·로그인·지식 없음, 긴 답 스크롤과 끝 따라가기, 권한 단추/Shift+Alt+A·X, 대기 글 편집/삭제/지금 보내기, 취소 요청/완료, 끊김, 사용량 부재, 닫기 결과를 확인한다. 한글 조합 Enter·Shift+Enter·붙여넣기, 좁은 패널과 높은 DPI도 실제 Windows에서 확인한다. TestPlatform은 실제 IME/화면의 증거가 아니다.

1c-2로 남긴 범위: TC/슬롯·여러 첨부, 도구 content/diff/locations/source 상세, 원문 전체, 열 때 지식 상세. 이후 작업: 변경 제안 검토/반영, 모델·모드, 알림, 실행 파일 등록/창 닫기 조립. 실제 에이전트와 MCP 상속 차단은 연동 미검증이다.

외부 소스 복사 없음. 기존 저장소의 T104 패널/견본, T110 TextArea 시험 패턴을 사용했다. 기반 GPUI API는 고정 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`의 Apache-2.0 API이며 GPL 소스를 열거나 가져오지 않았다.
