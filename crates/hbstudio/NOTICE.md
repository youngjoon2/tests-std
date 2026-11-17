# GPUI source attribution

The last-window shutdown callback in `src/main.rs` is adapted from
`crates/gpui/examples/on_window_close_quit.rs` in
<https://github.com/zed-industries/zed>, commit
`e8bc16acee5ae1937600d571d441c4b5d7b0d288`.

The source is licensed under Apache-2.0. The license is preserved in
`LICENSE-GPUI-APACHE`. The application uses the callback with the registered
shell, one window, startup error reporting, and a Windows GUI release binary.

The headless fixture API usage in `tests/region_focus.rs` follows
`crates/hbs_ui/src/tests.rs` in this repository and the GPUI APIs in
`crates/gpui/src/app/test_context.rs` and `crates/gpui/src/elements/div.rs`
at the same upstream repository and commit (Apache-2.0).
The two-region fixture and its T055 acceptance assertions are original.
