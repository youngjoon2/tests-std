//! The values of the assembly's start (`hbstudio.md` 49.2, 49.3, 49.14).

use hbs_shell::RegistrationError;
use hbstudio::{AssemblyEvent, StartError};

/// Catches a start error whose text does not say what failed or loses the text it carries.
/// The stage stub's text is not seen here (S2-CG decisions 9).
#[test]
fn a_start_error_says_what_failed_with_the_text_it_carries() {
    use hbs_ui::UiLanguage::Korean;
    assert_eq!(
        StartError::Keymap("입력 보호 등록 전 앱 키 바인딩에 문맥이 필요합니다".into())
            .message_in(Korean),
        "키를 등록하지 못함: 입력 보호 등록 전 앱 키 바인딩에 문맥이 필요합니다"
    );
    assert_eq!(
        StartError::Registration(RegistrationError::StatusCapacity).message_in(Korean),
        "등록하지 못함: status row accepts at most 16 registered items"
    );
    assert_eq!(
        StartError::Window("no display".into()).message_in(Korean),
        "창을 열지 못함: no display"
    );
    let failed = AssemblyEvent::WindowFailed(StartError::Window("no display".into()));
    assert_eq!(failed.clone(), failed);
    assert_ne!(failed, AssemblyEvent::Quit);
}
