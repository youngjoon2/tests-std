# Source attribution

The public GPUI APIs used for window decoration, focus, action binding,
subscriptions, scrolling, and paint probes come from
<https://github.com/zed-industries/zed>, commit
`e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0:

- `crates/gpui/src/window.rs`
- `crates/gpui/src/platform.rs`
- `crates/gpui/src/app/context.rs`
- `crates/gpui/src/app/test_context.rs`
- `crates/gpui/src/elements/div.rs`
- `crates/gpui/src/elements/canvas.rs`
- `crates/gpui/examples/on_window_close_quit.rs`

The license is retained in `LICENSE-GPUI-APACHE`.
The layout policy and dimensions follow this project's T009 report
(`task/T009-shell-theme-spike`, `e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8`)
and T055 brief. The geometry implementation, registration model, state values,
and acceptance tests are original. No spike source was copied.
Colors, icons and widgets are provided by `hbs_ui`; its notices apply to those assets.
