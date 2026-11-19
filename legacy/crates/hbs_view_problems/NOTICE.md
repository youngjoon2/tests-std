# 출처

이 패키지의 Rust 구현과 `assets/shield.svg`는 새로 작성했다.
GPUI 공개 API 사용·창 없는 시험 구성은 이 저장소의 `hbs_view_slot`,
`hbs_view_diagram`, `hbs_ui`를 참고했다. Zed GPL 크레이트는 열거나 복사하지 않았다.

GPUI의 고정 출처는 https://github.com/zed-industries/zed,
커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`이며 GPUI 계열은 Apache-2.0이다.
새 외부 소스나 이미지 자산을 가져오지 않았다. 테마와 돋보기 등 기존 아이콘은
`hbs_ui`의 공개 부품을 사용하며 해당 패키지의 고지를 따른다.

시험은 `crates/hbs_project/fixtures/inspection.rs`의 T099 손작성 가짜 응답을
직접 포함한다. 그 fixture는 `cfg(test)` 전용이라 실행 견본의 `examples/support`
에는 필요한 상수를 옮기고 panic 기반 시험 도우미 대신 오류를 반환하도록 작성했다.
견본 시험에서 원래 fixture와 바이트 동일성을 확인한다.
