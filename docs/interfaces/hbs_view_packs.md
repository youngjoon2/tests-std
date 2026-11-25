# hbs_view_packs · 팩 관리자

레지스트리가 보고한 버전·원천 위치·상태·충돌·해시를 표시한다. 사용자 선택과 허용은 그때 보여 준 버전·해시에 묶는다. 목록 변경과 새로 고침, 허용·해제·설치 실패를 실제 읽기 결과에 따라 갱신한다. 설치하지 않은 입력과 제품 팩의 경계는 기존 팩 계약을 따른다.

파일 설치와 허용 기록 쓰기는 창 없는 엔진이 맡는다. 확인 화면에는 실행 argv, 명시한 인터프리터, 나열한 파일, 라이선스, 해시와 그 범위 밖, 통신 수단, 능력별 검증 수준 및 샌드박스 유무를 보인다. 같은 id와 다른 내용의 충돌과 읽기 오류는 이유를 보인다. 프로젝트 안에서 개발 중으로 지정하면 대화상자와 실행 기록에 남기고 무인 허가의 발급과 사용에서 거부한다.

## 한국어를 고르던 기본을 지움 (S7-LANG4, ACC-7.5)

레지스트리가 기계 저장소를 읽지 못한 문제(`RegistryReady::trust_problem`)는 `허용 기록을 읽지 못함 · {이유}`/`Cannot read the grant · {reason}`이고 이유는 `StoreError::message_in`의 창의 언어다(전에는 저장소의 한국어 `Display`였다). 폴더·식별 칸의 입력 거절도 `InputError::message_in`의 창의 언어다. 시험: `src/manager/tests.rs`의 `the_grant_problem_is_worded_in_the_window_language`(뿌리가 절대 경로가 아닌 저장소, 두 언어의 창). 패널은 이 문제를 값으로 쥐고, 화면 언어가 바뀌면 그 줄이 아직 보이는 동안 곧바로 새 언어로 다시 짓는다(보드의 후속 후보, FX-UI2). 그 뒤의 다른 알림은 덮지 않는다. 시험: `src/manager/tests.rs`의 `the_unreadable_trust_record_line_follows_the_language_at_once`.
