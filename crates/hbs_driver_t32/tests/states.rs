use hbs_driver_t32::{DebuggerState as State, state_result};
#[test]
fn a_failed_query_never_turns_its_untouched_output_into_a_state() {
    assert_eq!(state_result(-4, 2), Err(-4));
    for (raw, expected) in [
        (0, State::Down),
        (1, State::Bootstall),
        (2, State::Halted),
        (3, State::Running),
        (9, State::Other(9)),
    ] {
        assert_eq!(state_result(0, raw), Ok(expected));
    }
}

#[cfg(windows)]
#[test]
fn the_test_only_library_returns_each_state_through_the_documented_c_abi() {
    use hbs_transport::t32::{ApiError, RemoteApi};
    let root = hbs_testkit::scratch_dir("t32-abi");
    let built = std::env::current_exe()
        .unwrap()
        .with_file_name("hbs_testkit.dll");
    let dll = root.join("example-api.dll");
    std::fs::copy(built, &dll).unwrap();
    // SAFETY: this is the known independent DLL produced from hbs_testkit in this build.
    let api = unsafe { RemoteApi::load_trusted(&dll) }.unwrap();
    let mut observations = Vec::new();
    for (method, result) in [
        ("T32_Init", api.initialize().map(|()| None)),
        ("T32_GetState", api.state().map(Some)),
        ("T32_Go", api.go().map(|()| None)),
        ("T32_GetState", api.state().map(Some)),
        ("T32_Break", api.halt().map(|()| None)),
        ("T32_GetState", api.state().map(Some)),
        ("T32_Exit", api.exit().map(|()| None)),
        ("T32_GetState", api.state().map(Some)),
    ] {
        let status = result.unwrap();
        observations.push(match status {
            Some(n) => format!("{method} -> 0, {n}"),
            None => format!("{method} -> 0"),
        });
    }
    let fixture = include_str!("../../../fixtures/s5/debugger/state.lines");
    assert_eq!(fixture.lines().next(), Some("hbs-debugger-abi 1 t32"));
    assert_eq!(observations, fixture.lines().skip(1).collect::<Vec<_>>());
    assert_eq!(api.attach(1), Err(ApiError::Status(-1)));
    assert_eq!(
        api.configure("NODE=", "example\0x"),
        Err(ApiError::EmbeddedNul)
    );
    drop(api);
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(windows)]
mod native;
