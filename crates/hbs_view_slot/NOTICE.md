# 출처와 사용 범위

슬롯 표시·편집·후보·미리보기·준비·투영·시험은 이 작업에서 작성했다. 저장소의
`hbs_ui`, `hbs_view_diagram`, `hbs_view_source`의 공개 계약과 관찰/시험
패턴을 참고했다. 다른 뷰를 의존하지 않는다.

GPUI 공개 API(엔터티 관찰, 백그라운드 task, 요소, headless 시험)의 기준은
<https://github.com/zed-industries/zed> 고정 커밋
`e8bc16acee5ae1937600d571d441c4b5d7b0d288`, `crates/gpui`(Apache-2.0)다.
GPUI 구현이나 GPL 크레이트의 소스를 복사하지 않았다.
아이콘·테마·잘림·툴팁·스크롤 막대는 기존 `hbs_ui`를 사용하며 해당 고지는
그 패키지에 있다. 실제 데스크톱 입력이나 화면 읽기를 사용하지 않는다.
