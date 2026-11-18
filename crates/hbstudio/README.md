# hbstudio 조립

실행 파일은 공용 Workspace·설정·지식 공급·연결 서비스·창별 UiAppearance를 뷰에 전달한다.
앱·셸·뷰 키 등록이 모두 끝난 뒤 입력창의 IME 보호를 등록한다.

| 패널 | 영역 | 생성 함수 |
|---|---|---|
| 탐색 | 왼쪽 | `hbs_view_explorer::create` |
| 원문 | 중앙 | `hbs_view_source::create` |
| 슬롯 | 중앙 | `hbs_view_slot::create` |
| 다이어그램 | 중앙 | `hbs_view_diagram::create` |
| 명령 설명 | 오른쪽 | `hbs_view_command::create` |
| 검사 | 아래 | `hbs_view_problems::create` |

명령 설명은 Studio가 보관한 지식 공급을 공유한다. 닫기 확인은 원문·슬롯의
확정 전 입력과 미반영 미리보기를 문서별 한 줄로 모은다. 이 내용이 남으면
`저장하고 닫기` 없이 취소와 `저장하지 않고 닫기`를 제공한다.

시작 Reload 뒤 같은 설정·Workspace로 지식 공급을 만들고, 그 세 엔터티와 시작 때
얻은 SettingsLocations로 연결 서비스를 만든다. Studio가 두 서비스를 보관한다.
프로젝트를 열면 연결 서비스가 실행 저장소를 연다. 상태 폴더는
`<Local AppData>/hbstudio/run-state`다. 시작이나 저장소 열기는 MCP 연결을 요청하지 않는다.
지식 공급의 기존 CLI 조회와 MCP 연결은 별개다.

상태 표시줄에는 `settings`, `knowledge`, `connection`을 등록한다. 연결 항목은
`ConnectionStatusView::new(connection, appearance, cx)`로 만들며 새 패널·메뉴·앱 키는 없다.
연결 단추로만 세션을 연결하고, 검사 패널은 그 프로젝트의 같은 실행·검사 서비스를 쓴다.
지식 전달은 연결 서비스가 담당한다. 연결 전 검사는 연결 사유와 상태 표시줄 안내를 보인다.
Studio 검사와 hilbench 검사는 계속 별도 목록이며, 연결됨은 검사 통과를 뜻하지 않는다.

## 사용자 확인 필요 — 15분

아래는 실제 Windows 입력·배치·DPI 및 개발 대역을 함께 확인하는 점검표다.
자동 시험은 창 없는 GPUI TestPlatform과 주입 backend만 사용한다. 실제 앱을
띄우거나 데스크톱 입력을 보내거나 화면·창 상태를 읽어 확인한 결과가 아니다.

준비:

- 이 작업이 병합된 main의 `target/debug/hbstudio.exe`를 사용한다.
- 빈 시험 폴더를 만들고 개발용 `target/debug/hbs_hilbench_double.exe`를 세 이름으로
  복사한다: `hbs_hilbench_double-classified.exe`,
  `hbs_hilbench_double-next-offset.exe`, `hbs_hilbench_double-next-part.exe`.
- `crates/hbs_hilbench_double/fixtures/classified.csv`도 그 폴더에 복사한다.
  시나리오는 [대역 지정과 호출](../hbs_hilbench_double/README.md#지정과-호출)을 따른다.
- 부분 카드 점검용으로 아래 내용을 `FAKE-card.csv`로 저장한다. `next-offset`과
  `next-part`는 정상 대역의 명령 목록을 사용하므로 `classified.csv`의 Fake 명령 대신
  이 CSV의 `ExpectCanRx` 행을 고른다. 이 파일은 대역 조회용이며 실행하지 않는다.
- 기존 설정 1의 값을 기록해 두고 점검 후 복구한다. TC 편집은 시험 사본에서 한다.

```csv
TC#,Sequence,Command,Params,WindowTime,Description
1,1,ExpectCanRx,,0,FAKE card lookup only
```

| 시간 | 확인 |
|---|---|
| 4분 — 명령 설명 | 설정 1에 `-classified` 사본을 지정하고 시험 폴더를 연다. 상태줄의 `불러옴`, `대역 classified`, `연동 미검증`을 확인한다. `classified.csv`의 행을 고르면 오른쪽 명령 설명에 해당 명령 정보·대역·연동 미검증이 보인다. 설정 1을 `-next-offset`으로 바꾸고 새 대역 이름을 확인한다(필요하면 지식 다시 불러오기). `FAKE-card.csv`의 `ExpectCanRx` 행에서 카드의 `부분`, `next_offset` 원문, 이어 읽기 단추가 없음을 확인한다. `-next-part`에서도 같은 행을 골라 `부분`과 `next_part` 원문을 확인한다. |
| 3분 — 검사 | 설정 1을 `-classified`로 되돌리고 `classified.csv`를 다시 연다. 아래 검사 패널에 해당 CSV의 Studio 진단이 보이는지 확인한다. 원문에서 한 행을 깨뜨려 확정하면 새 revision의 목록으로 바뀐다. 연결 전 hilbench 검사는 `사용 불가(연결): 연결 안 됨`과 상태 표시줄 연결 안내, `결과 없음 · 연동 미검증`을 보인다. 대역 검사는 아래 연결 점검표를 따른다. |
| 3분 — 닫기 확인 | 슬롯 카드의 칸에 입력하고 확정하지 않은 채 X를 누른다. 문서 이름, 안내, `저장하고 닫기`가 없는 대화를 확인한다. 취소하면 입력이 남는다. Enter로 미리보기를 띄우고 메뉴 종료에서도 같은 대화를 확인한다. `저장하지 않고 닫기` 뒤 시험 CSV의 바이트가 그대로인지 확인한다. |
| 2분 — 설정 창 키 | `Ctrl+,`로 열고 `Ctrl+F`로 검색 칸 이동을 확인한다. 경로 칸의 확정 전 입력에서 첫 `Escape`는 입력만 취소하고 다음 `Escape`는 설정 창만 닫는다. 다시 열어 `Ctrl+W`도 확인한다. 설정 창 안의 `Ctrl+,`는 무반응이어야 한다. |
| 3분 — 배치·DPI | 좁은 창과 높은 DPI에서 오른쪽·아래의 글자·탭·툴팁을 확인한다. `Ctrl+Alt+→`·`Ctrl+Alt+←` 영역 이동과 영역 안의 Tab 순환을 확인한다. |

대역 응답은 실제 hilbench 동작의 검증이 아니다. 대역 표시가 없다는 이유로 실제
hilbench로 판정하지 않는다. 높은 DPI·한글 IME·실제 창의 시각 품질은 이 사용자
점검을 마치기 전까지 확인되지 않았다.

## 연결·hilbench 검사 사용자 확인 필요 — 15분

이 작업이 병합된 main의 release 실행 파일로 확인한다. 빈 시험 폴더에 개발 대역
`hbs_hilbench_double.exe`와 `-classified`, `-mcp-init-error`, `-mcp-no-tools`,
`-mcp-exit` 사본을 준비한다. 이름 규칙과 응답은
[대역 README](../hbs_hilbench_double/README.md#지정과-호출)에 있다.
아래 CSV를 `card.csv`로 저장한다. 가짜 점검 자료이며 실제 장비 값을 넣지 않는다.

```csv
TC#,Sequence,Command,Params,WindowTime,Description
1,1,ExpectCanRx,,100,FAKE card check
1,2,Wait,,,FAKE second slot
```

1. 설정 1에 정상 대역 경로를 넣고 시험 폴더와 `card.csv`를 연다. 지식 조회와 별개로
   hilbench 연결 항목은 `연결 안 됨`이며 MCP 연결을 아직 요청하지 않는다.
2. `연결`을 누른다. `연결 중` 뒤 `연결됨`, `대역 normal`, `연동 미검증`을 확인한다.
   빠른 완료에서는 중간 상태가 보이지 않을 수 있다. 상태 요약을 눌러 실행 파일,
   작업 폴더, 상태 폴더와 근거 계약 ID를 확인한다. Tab·Enter·Space로도 조작한다.
3. 아래 검사 패널에서 `hilbench 검사`를 누른다. 정상 대역의 고정 오류
   `placeholder-string-error`, `placeholder-location-error`와 가짜 좌표가 보인다.
   좌표가 이 CSV와 이어지지 않으면 행으로 이어지지 않음으로 보인다. 잘림 값은
   `false`에 맞게 보이고, 요청 성공을 PASS로 표시하지 않는다(대역 README 정상 검사 결과).
4. 연결된 채 설정 1을 `-classified`로 바꾼다. `다시 연결하면 적용`이 나타나고 기존
   세션 표시는 유지된다. `다시 연결` 뒤 `대역 classified`로 바뀌는지 확인한다.
5. `끊기`를 누른다. `끊는 중` 뒤 `끊김` 또는 `연결 안 됨`이고 검사 패널도 연결 사유로
   바뀐다. 끊김을 job 취소·실패나 PASS로 보이지 않는다.
6. `-mcp-init-error`로 연결한다. 초기화 실패 원래 문구가 상세에 남고 자동 재시도하지 않는다.
7. `-mcp-no-tools`로 연결한다. 연결 상태와 별도로 검사 패널에 검사 도구 없음의 사람 문구가 보인다.
8. `-mcp-exit`로 연결한 뒤 검사한다. 연결 끊김 이유와 검사 `결과 불명`을 확인한다.
9. 선택 점검: 같은 작업 폴더를 두 번째 앱에서 열면 상태 폴더 임차 오류로 사용 불가다.
10. 좁은 창과 높은 DPI에서 지식·연결 항목의 배치, 상태 표시줄 높이, 상세 팝업과 키보드
    접근을 확인한다. 이는 자동 시험으로 확인한 실제 화면 결과가 아니다.

마치면 설정 1을 `기본값으로` 되돌린다. 상태 폴더는 그대로 두어도 된다. 이 폴더는
Studio 실행 기록 자리이며 hilbench의 state-dir 위치를 뜻하지 않는다.
실제 hilbench 연동은 계속 `연동 미검증`이다.
