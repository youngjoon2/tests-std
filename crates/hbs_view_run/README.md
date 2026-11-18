# 실행 패널 (M6-1)

`hbs_view_run::create(workspace, control, appearance, window, cx)`는
`Entity<RunPanel>`을 만든다. 조립부는 같은 창의 Workspace,
`Entity<RunControlService>`, `Entity<UiAppearance>`를 넘긴다. 연결과 실행 조작
서비스는 조립부가 패널의 표시 여부와 별도로 보관한다. 접점 2 §21.1·22.1의
순서대로 만들고 하단 실행 패널에 등록하는 일은 조립 4차다.

앱 키맵 뒤, 창 생성 전에 `hbs_ui::install_text_input_keymap`을 호출한다.
이 패널은 바인딩·연결 서비스·실행 조작 서비스·타이머를 만들지 않는다.

## 배치와 입력

- 머리에 모델의 `integration_notice`, `result_notice`를 항상 표시한다.
- 실행 대상은 Workspace의 보이는 문서 경로이며 읽기 전용이다.
- bench_config·elf_path·report는 빈 입력으로 시작한다. Enter로 확정한 값만
  실행 요청에 전달한다. 경로 두 개는 PathBuf, report는 문자열이다.
- 빈 글을 확정하거나 ‘확정 지우기’를 누르면 None이다. 공백뿐인 글은 빈 글로
  취급하지 않으며 trim·경로 정규화·파일 존재 확인을 하지 않는다.
- 입력 칸은 편집 중인 글, 그 아래는 확정 값을 표시한다. 확정 지우기는 확정만
  지우고 편집 글을 남긴다. 새 편집은 Enter 전까지 이전 확정 값을 대체하지 않는다.
- 실행·조건 다시 확인 다음에 사용 가능 여부, 연결 안내, 조회 예약 유무,
  조작 대기 문구, 마지막 오류와 즉시 거절 문구를 표시한다.
- 최근 기록부터 보이는 가상 목록 아래에 선택 기록의 전체 상태·원문 값·동작을
  표시한다. ‘이전 기록’·‘다음 기록’으로 Tab·Enter·Space만으로도 모든 기록을
  선택할 수 있다. 목록의 방향키 이동도 지원한다.
- 해소는 ‘해소’ 다음 ‘기록 지우기 확인’을 눌러야 한다. ‘돌아가기’로 철회한다.
  설명은 `기록에서 지움(원격 취소 아님)`이다.
- 긴 경로와 문구는 키트의 말줄임·전체 글 툴팁을 사용한다. 좁거나 낮은 패널은
  본문이 스크롤되고 키보드 포커스로 도달한 조작을 화면 안으로 드러낸다.

## 문구의 출처

접점 2 §22.2·22.5의 준비된 문구를 소비한다. 아래 필드는 표시 갱신 때 준비하며
render에서는 파일 IO·정렬·전체 기록 복제·문구 생성 없이 사용한다.

| 화면 | 출처 |
|---|---|
| 실행 사용 불가, 기록별 동작 불가 | Rejection.description |
| 연결 안내의 노출 | UnavailableKind::NotConnected / ConnectionBusy |
| 시작·job·관찰·조회·취소·요약 | start_text / job_text / observation_text / query_text / cancel_text / summary_text |
| job status, progress, phase, current_tc, current_sequence | 원문 문자열. None만 ‘제공 안 됨’ |
| 마지막 조회 경과 | last_query_elapsed의 게시 시점 값, ms 단위. None은 ‘제공 안 됨’ |
| 조작 대기 | ActionProgress.description |
| 조회 예약 | next_query_at의 존재 여부. 카운트다운 없음 |
| 마지막 오류 | failure.description |
| 두 안내 | integration_notice / result_notice |

취소 수락, 시작됨, terminal status, 100/reporting, 요약 수신은 종합 판정으로
올리지 않는다. 결과 내부·원래 오류의 내부 타입을 가르거나 Debug로 표시하지 않는다.
모델 스냅샷이 바뀌거나 프로젝트가 교체된 동안 이전 표시의 조작을 보내지 않는다.

M6-2로 남긴 것은 다섯 결과 단계, RESULT 선택·다시 읽기·다시 잇기,
실행 당시 행·증거 이동이다. 이 패널은 요약 단계 문구까지만 표시한다.

## 견본과 검증

사용자가 `cargo run -p hbs_view_run --example run -j 2`로 열 수 있다.
에이전트는 견본의 실제 창을 띄우지 않는다. 제목과 패널에 ‘가짜 자료’를 표시한다.
메뉴에는 연결 안 됨·시작 가능·시작/active/terminal·busy·시작 결과 불명·조회 대기·
취소 수락/terminal cancelled·취소 결과 불명·찾지 못함·관찰 멈춤·해소·보관 복원·
저장 안 됨·형식 문서 장면이 있다. 취소 장면은 패널의 취소를 누른다. 조회 대기는
견본의 ‘가짜 조회 응답 풀기’로 푼다. 복원 장면은 실제 가짜 보관 파일을 다시 읽고,
패널의 ‘다시 관찰’로 이어 본다.

견본의 조회는 실제 1초 간격으로 메모리 상대에만 간다. 실행 파일 옆에 매번 새
`fake-run-*` 폴더를 만들고 project와 state를 분리한다. 사용자 설정·실제 Local
AppData를 쓰지 않는다. 메모리 Backend의 손작성 응답은 공개 decode를 지난다.
견본 시험은 가짜 시각과 시험 플랫폼만 쓰며 성공한 폴더를 지운다.

소비자 시험은 모델 공유 fixture를 사용해 요청 수·원문 값·보관 복원·대기·
키보드·1만 기록의 가상화·유휴 그리기 불변을 확인한다. gate는 기존 모델 시험도
그대로 실행한다. 실제 연동은 미검증이다(문서 04 §3·§5·§6, 문서 05 §4).

사용자 확인 필요(10분): 메뉴의 모든 장면, 한글 경로의 확정 전후/지우기,
수락과 terminal의 구분, 결과 불명, 조회 대기, 해소 확인, 다시 관찰,
높은 DPI와 좁은 패널, 긴 경로 툴팁. 실행 파일 점검은 조립 4차 뒤에 한다.

외부 코드를 가져오지 않았다. 위젯은 저장소의 hbs_ui를 사용하고, 메모리 상대는
저장소 T111 fixture를 견본에 맞게 작성했다. ScrollHandle과 포커스 API는 승인된
GPUI(Apache-2.0)의 공개 API를 사용한다.
