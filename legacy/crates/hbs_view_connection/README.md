# hilbench 연결 상태 항목

`ConnectionStatusView::new(connection, appearance, cx)`는
`Entity<ConnectionService>`와 `Entity<UiAppearance>`를 받아 셸의 상태 항목으로
그린다. 조립부는 연결 서비스를 뷰와 별도로 보관한다.

```rust,ignore
cx.new(|cx| ConnectionStatusView::new(connection, appearance, cx))
```

상태 요약 단추를 누르면 실행 파일·작업 폴더·상태 폴더, 사용 불가 이유, 원래
동작 오류, 끊김 이유와 최근 사건, 계약 ID를 펼친다. 상세는 창 안에서 크기가
제한되는 스크롤 팝업이며 상태 표시줄 높이를 바꾸지 않는다. 상태 항목은 셸의
기존 가로 스크롤과 초점 항목 드러내기를 사용한다.
연결·끊기를 요약보다 왼쪽에 둔다. 긴 경로나 오류로 항목이 창보다 넓어져도 셸이
항목의 왼쪽을 드러낼 때 조작 단추가 먼저 보인다.

| 상태 | 표시 | 동작 |
|---|---|---|
| NotConnected | 연결 안 됨 | 연결 |
| Unavailable | 사용 불가와 모델의 이유 | 조건이 허용되면 연결, 아니면 비활성 |
| Connecting | 연결 중 | 두 동작 비활성 |
| Connected | 연결됨 | 다시 연결, 끊기. 새 연결 조건은 별도로 확인 |
| Disconnecting | 끊는 중 | 두 동작 비활성 |
| Disconnected | 끊김과 모델의 이유 | 다시 연결 |

대역은 같은 실행 파일의 지식에 관한 모델의 판단대로 `대역 <시나리오>`,
표시 없음, `대역 여부 확인 안 됨`을 구분한다. `연동 미검증`은 계속 보이며
설정이 달라지면 `다시 연결하면 적용`을 붙인다. 연결됨을 검사·실행 기능의
지원이나 job 결과로 표시하지 않는다. 근거는 접점 2 문서 21절·UX 1·3절이다.

Tab으로 연결·끊기·상세 단추에 닿고 Enter·Space로 작동한다. 비활성 단추도 기존
위젯 키트의 Tab 순서에 남지만 요청은 보내지 않는다. 상세에서는 방향키,
PageUp·PageDown·Home으로 읽고 Escape나 Tab으로 닫는다. 앱 키맵을 추가하지 않는다.
사용자 동작 한 번이 서비스 호출 한 번이다. 관찰과 render에서는 연결하거나 끊지
않는다. 모델이 현재 조건을 다시 검사해 거절하면 이유를 즉시 표시하며 재시도하지
않는다. 다음 명시적 동작까지 거절 문구를 보관한다.

`presentation()`은 최근 모델 통지 때 준비한 `ConnectionPresentation` 참조를
준다. summary·details·connect_label·활성 상태·rejection을 읽을 수 있다. 모델의
`ConnectionViewSnapshot::text()`를 생성 및 통지 시점에 호출하고, render는 준비된
문자열만 읽는다. 문구와 상태 전이의 근원은 모델이다.

시험은 기존 `hbs_project/fixtures/connection.rs`의 Harness·Peer, 가짜 폴더와
GPUI 시험 플랫폼만 쓴다. 포인터·Tab·Enter·Space, 중복 제출 차단, 끝나지 않는
close, 대역 세 갈래, 설정 변경, 원래 오류·즉시 거절, 끊김과 최근 사건, 위치·설정·
저장소 사유를 확인한다. 실제 프로세스나 데스크톱 입력·화면 읽기는 하지 않는다.
긴 사용 불가 이유가 있는 좁은 시험 창에서도 조작 단추가 요약 왼쪽과 창 안에
배치되는지는 시험 플랫폼의 레이아웃 기록으로 확인한다.
