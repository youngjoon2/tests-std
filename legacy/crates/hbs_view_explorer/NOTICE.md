# Sources and licenses

The implementation uses the existing hbs_ui, hbs_view_source and hbs_project
API patterns in this repository. No GPL crate or Zed UI implementation is used.

GPUI API references and headless test patterns originate in
https://github.com/zed-industries/zed at commit
e8bc16acee5ae1937600d571d441c4b5d7b0d288 (Apache-2.0):
crates/gpui/src/app.rs, platform.rs, window.rs, app/context.rs,
app/test_context.rs, and elements/div.rs. The full Apache-2.0 notice is kept
in ../hbs_ui/assets/LICENSE-GPUI-APACHE.

Icons are unchanged Lucide 0.577.0 SVG bytes (ISC with Feather MIT portions),
provided by hbs_ui. Exact upstream URLs, byte sizes, checksums, and license
text are in ../hbs_ui/NOTICE.md and ../hbs_ui/assets/lucide/LICENSE.
