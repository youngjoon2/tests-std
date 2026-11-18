# 명령 설명 패널

`create(workspace, supply, appearance, window, cx)`는 `Entity<CommandPanel>`을 반환한다.
같은 창의 Workspace, KnowledgeSupply, UiAppearance를 조립부가 전달한다.
별도 키 바인딩은 없다. 앱의 모든 키 등록 뒤 `install_text_input_keymap`을 호출한다.

```rust,ignore
registry.add_panel(Panel::new("command", "명령 설명", Region::Right,
    move |window, cx| hbs_view_command::create(workspace, supply, appearance, window, cx)))?;
```

위쪽은 명령 정보, 아래쪽은 KB 카드의 고정 높이 가상 목록이다. 허용 Params 키와
선택 행의 Params 원문은 위 목록의 두 열에 나란히 표시한다. 목록에 포커스를 두고
방향키·PageUp/PageDown·Home/End로 읽을 수 있다. Tab/Shift+Tab은 패널 안에서 돈다.
긴 문구·값·본문 줄은 툴팁으로 원문 전체를 읽는다. 본문의 CRLF/LF/CR은 원문에
그대로 보관하고, 한 줄 라벨과 툴팁에서는 줄끝만 제외한다. 빈 줄은 빈 행이고
너비를 넘는 줄만 말줄임한다. 물리 줄 나누기는 백그라운드에서 결과마다 한 번 한다.

이름을 바꾸거나 추론하지 않는다. 읽을 수 없는 행, 모호한 이름, 현재 지식에 없는
명령, 빈 지식, 조회 실패를 각각 표시한다. KB 본문을 해석하여 필수 키·타입·단위나
Expect 후보를 만들지 않는다. 출처 식별자는 파일 열기 링크가 아니다.

`전부`는 이어 읽기 키가 없다는 뜻일 뿐이다. `부분` 카드의 next_part/next_offset은
원문으로 표시하고 이어 읽기는 호출하지 않는다(Q-05, HC-203). 카드 id 규칙은
HC-162의 연동 미검증 가정이다. 실패한 카드는 사용자가 `다시 시도`를 고를 때만
모델의 retry_card를 한 번 호출한다. 지식 재조회 동안 앞 카드는 `낡음`이다.

## 사용자 확인 필요: 견본 10분 점검

개발자는 실제 창을 실행하거나 화면을 읽지 않았다. 저장소 루트 PowerShell에서
다음을 사용자가 실행한다.

```powershell
. .\ops\env.ps1
cargo run --locked -p hbs_view_command --example command -j 2
```

견본은 실행 파일 옆 `t100-command-example` 아래 새 전용 폴더에 가짜 CSV·설정을
만든다. 같은 이름의 앞 실행 폴더를 열거나 덮어쓰지 않는다. 가짜 `.exe`는 경로
관찰용 텍스트 파일이고 실행하지 않는다. 실제 hilbench·사용자 설정·장비를 쓰지
않고 모든 조회는 주입된 메모리 backend가 답한다. 창 제목과 패널 탭은 가짜 자료를
명시한다. 해당 전용 폴더는 견본 종료 후에도 점검 자료로 남는다.

1. 셸 메뉴에서 `가짜 전체·다른 응답 id`를 고른다. 명령 이름·alias·허용 키와
   Params 두 열, 대역·연동 미검증·근거 HC ID, 프로필과 명령 출처의 사용 불가를 확인한다.
2. 요청 id와 다른 응답 id, 한글 본문, 중복된 출처 식별자를 확인한다.
3. `가짜 부분 next_offset`와 `가짜 부분 next_part`를 차례로 고른다.
   부분 설명과 토큰의 원문이 보이며 이어 읽기 버튼이 없는지 확인한다.
4. `가짜 실패·다시 시도`에서 오류 종류·원문을 읽고 다시 시도를 누른다.
   이 가짜 backend는 첫 실패 뒤 재시도에 가짜 완료 카드를 준다.
5. `가짜 긴 본문 1만 줄`에서 휠·스크롤 막대·Home/End/PageDown을 사용한다.
   긴 줄의 툴팁과 처음·가운데·끝의 반응을 확인한다.
6. `가짜 모호`, `가짜 지식에 없음`, `가짜 빈 명령`, `선택 해제`의 서로 다른
   안내를 확인한다. `가짜 지식 다시 불러오기` 후 선택한 카드가 새 결과로 바뀌는지 확인한다.
7. Tab/Shift+Tab, Enter/Space 재시도, 좁은 우측 영역, 높은 DPI에서 문구·툴팁·
   스크롤 막대·포커스가 잘 보이는지 확인한다.

실행 파일에 패널을 등록하고 실제 대역의 classified·next-offset 시나리오로
점검하는 일은 후속 조립 작업에 남긴다.
