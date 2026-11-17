# Source panel notices

The panel and physical-line operations are original hbstudio code. GPUI API usage
and headless test scaffolding follow the existing hbs_ui / hbs_shell examples,
whose API references are the Apache-2.0 GPUI crate in
https://github.com/zed-industries/zed at
`e8bc16acee5ae1937600d571d441c4b5d7b0d288`:

- `crates/gpui/src/app/context.rs` (subscriptions and window tasks)
- `crates/gpui/src/app.rs`, `platform.rs` (file picker)
- `crates/gpui/src/window.rs`, `elements/canvas.rs` (deferred callbacks and internal paint observations)
- `crates/gpui/src/app/test_context.rs` (headless event and drawing fixtures)

The license is included as `LICENSE-GPUI-APACHE`. No Zed application/UI crate code
is used. Icons, text shaping and the One color tokens are supplied by hbs_ui and
retain that package's notices. No new raster, SVG, font or color assets are copied.
