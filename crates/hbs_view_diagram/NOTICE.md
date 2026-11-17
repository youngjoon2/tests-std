# hbs_view_diagram

The implementation and its in-memory tests were written for this package. No
upstream Rust implementation or graphical assets were copied into it.

GPUI public API references consulted:

- Repository: https://github.com/zed-industries/zed
- Commit: `e8bc16acee5ae1937600d571d441c4b5d7b0d288`
- `crates/gpui/src/app/context.rs`, `app/entity_map.rs`,
  `app/async_context.rs`, `window.rs`: observations, weak entity ownership,
  background tasks, headless window contexts and drawing.
- License: Apache-2.0. The workspace pins this revision.

Widgets, theme tokens and icons come through the existing `hbs_ui` package;
its `NOTICE.md` and asset licenses remain their attribution source. The example
uses only fabricated catalog records and document example values. It is not
linked by the product executable.
