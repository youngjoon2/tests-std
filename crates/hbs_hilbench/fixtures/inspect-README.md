# T027 검사 fixture

아래 파일은 문서와 가정 대장에서 손으로 옮긴 응답이다. 실제 hilbench에서 수집하거나 제품 해석기로 생성한 것이 아니다. 정상·대역 통과 모두 **연동 미검증**이다. UTF-8, BOM 없음, LF이며 테스트가 확인한다.

| 파일 | 근거와 의도 |
|---|---|
| inspect-tool.json | HC-085·095·209. 정확한 도구 이름, path 속성, required 생략, 모르는 descriptor 값. |
| inspect-mixed.json | HC-207·208·211, 문서 02 §5 L85~L87. 문자열/위치 오류의 순서, 메시지 없는 객체, 정확한 큰 정수·-0·문자열 표기, 잘림, 불투명 command_samples와 확장 값 내부의 중복. |
| inspect-empty.json | HC-086·109·211. 빈 오류 목록, 잘림 여부 모름, build 결과 제공 안 됨. |
| inspect-busy.json | HC-103·107·208, 문서 04 §6 L85·L89. code/message를 바꾸지 않는 envelope 오류. |

세 envelope 파일은 `content` 안의 단 하나의 text 블록에 JSON 문자열로 넣는다(HC-207). `tests/inspect_decode.rs`는 이 위치와 변형된 오류 형태를 검사한다. `src/inspect_tests.rs`의 가짜 서버는 libtest 실행 파일을 다시 띄우며, initialize/list/call/역방향 ping/무응답/종료/원문 수신 기록을 제공한다. 프로세스 입력과 기록은 자기 worktree의 `target/inspect-tests/`에만 둔다. 제품 실행 표면이나 환경 스위치가 아니다.

실제 `mcp serve --workspace <dir>` argv를 가짜 서버에 보내는 끝에서 끝까지의 시험은 T030의 범위다. 이 작업은 그 argv·CWD·환경·종료 정책을 프로세스 없이 확인하고, 가짜 서버에는 libtest 인자를 쓴다. 실제 사용자가 주는 실행 파일을 탐색하거나 실행하지 않는다.
