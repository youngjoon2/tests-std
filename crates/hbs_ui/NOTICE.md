# Sources and notices

## One Dark and One Light

Only color values are transcribed from `docs/spec/ux.md` section 9. Its source
is `assets/themes/one/one.json` in
<https://github.com/zed-industries/zed>, commit
`e8bc16acee5ae1937600d571d441c4b5d7b0d288` (v1.28.1).
The original MIT notice is preserved in `assets/LICENSE-ONE-MIT`:
**Copyright (c) 2014 GitHub Inc.** No theme implementation is copied.

`src/theme.rs` defines 111 fully supplied tokens and separately represents
tokens whose source value is null or absent. Its tests read the independent
table in the repository's specification and compare each provided value.
Six of the tokens (`syntax.keyword`, `variable`, `function`, `number`,
`string`, `comment`; package S2-CGa2) are the `color` values of those keys
under `syntax` in the same file and commit, under the same MIT notice; the
tests also compare every value with `docs/spec/zed-reference.md` section 2.2.

## Lucide 0.577.0

All 48 SVG files and `assets/lucide/LICENSE` are unchanged bytes from upstream
<https://github.com/lucide-icons/lucide/releases/tag/0.577.0>.
Raw sources are `https://raw.githubusercontent.com/lucide-icons/lucide/0.577.0/icons/<file>`
and `https://raw.githubusercontent.com/lucide-icons/lucide/0.577.0/LICENSE`.
The license contains the ISC notice and the complete MIT notice for portions
derived from Feather. Feather's attribution is **Copyright (c) 2013-present
Cole Bemis**; the pinned upstream license spells its years as 2013-2026.

The initial icon set was reused from the audited T009 spike:
`task/T009-shell-theme-spike`, commit
`e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8`, `spikes/shell/assets/lucide/`.
The T009 review independently fetched and compared every file to upstream.
The panel, navigation and action icons were copied from the same pinned upstream release. `src/icons.rs` pins byte lengths and FNV-1a hashes
in its offline regression test; the SHA-256 source checksums are below.

| File | SHA-256 |
|---|---|
| menu.svg | AF6491988AC1BA30DC5414F485BC48713E957E1EDB0FBEF4A0DD8691C3C21598 |
| minus.svg | A0C743AB6DBF545D8A6E19EF3874F48EDE686CE68D25E231BD81F540D97B1F19 |
| square.svg | BD979354F0AB184B95CECF03EEDEFE40C2DC65830AC6D7E60017B2B25A354ACB |
| x.svg | 4A9CDAB38FBB96162E7DACE28E33F4CA0E49D8963A6162ABC3D4691B7D675117 |
| panel-left.svg | 029F67B9E3EEB7DDF7C7C499B174C50388725E8EA50D4EA59ED7DBAF8D61CB82 |
| panel-right.svg | 327D197328F9FEB1F88C36C9DB04E9B00FE717D877459F92FCD892F5E4C349FA |
| panel-bottom.svg | 7792F8B39919A347BA7BE86FDA059C41A46E38DBE23758F7BE6AA4514579703E |
| circle-x.svg | BCD8788901E6F29E1B231A81BA5E707D083D06CB4848A28F29407FAB4F8E0B64 |
| triangle-alert.svg | 4866F38B8560D410F21E3226413E0B77997B6DFBB6931FADFE0A0D5AEF9FFEB4 |
| circle-check.svg | 3E519680AB8E2A8AD8F56A340C10D61957D872237AAA868CF324B0900A74F384 |
| info.svg | BC977A64EB96F3E9C1041FFD09A3FCEB70E3E65C02B571F76064062ED31F3CB9 |
| chevron-left.svg | 83B0681AA38BF55E9D52A1E4B4CCED624ABE1FE7678ECAFDA133A574F1161D93 |
| chevron-right.svg | 2758143D7B2434E4AA7307DFD34405C87909FF4052F21B5F3F40D45224B4F19B |
| flask-conical.svg | A2CE857C159BEF4C128A6D9F0B6DCBD6504ECF1A2A670EE220EFD14FD032B561 |
| group.svg | D4508F45A9B78C3794653D57DCA88554FABDAAC410A098AD5E1701DBC2B72EC3 |
| cpu.svg | EC83BB69EC029D367D749AFC445B39C8E95891EBF99B0400652677C2B149B99C |
| plug.svg | 11BA780E4B6F15D37906A8A73537144B59720333D7A9FC8048A437D0389422F8 |
| shield.svg | BE32F6A86DF7CBE43A83C439DD8849E5BCF5145E484D23420C20D8B98A78E82B |
| arrow-up.svg | 8C22C25874C80BB062BEF985D207D8F1D4A4D7847237D0A8CF720A3235968518 |
| arrow-down.svg | 2B641C7A59D39450EDFED72067FCC9940A1A316A737346AF23B4B9103C0689F2 |
| pause.svg | F122EC4EA7F5693A0B1BAAFA9C708B53980DC87B4AACB297C6E6F71C1A4C115C |
| step-back.svg | AAEB883BD737E64A3C46651D2A9610BFE78D658415FA56BDFCC6F026303AAAF7 |
| step-forward.svg | 9253AD46E005B2B4A011E9BBEB66AADAB56306E4B3674E7DA3008AF2274A0BB7 |
| skip-back.svg | 901579624A7D28036A39B3B8BD9E6DA0E8CF771A79C67836D8A52B3E2287C031 |
| skip-forward.svg | F6BDC4B8D453332BAFCF1366A48D5ECE4BD4F15ECED97C85C3676BD22C5CADF9 |
| redo-2.svg | 4CBD2CDEBC70B6B7979C681ED3F313D9CBB102465DCF7D0D2D6A72C937B344BC |
| plus.svg | 7F6AF73BF1FF6C4BCA3F18351C8D1BDEC6749C0C2530C4DE5DA85D520C21DF17 |
| square-check.svg | 929CDFF3BF27AEAFF13260D4ACF9D1AFE62997E0CA88222032FB568DFC93005C |
| rotate-ccw.svg | 622685386AB4017EABFDE01CD74550A20B1924DF233B353F73B6B155371F2AFD |
| package.svg | 69D6BC7650D26C4D24DD55EB22791607B982CE7637073944C256F1F61575509D |
| LICENSE | 668DCC52803480E0A026B31140A4CAE668772663CD764E5991D252EEF03F98DB |

## GPUI API and the earlier experiments

The icon wrapper in `src/icons.rs` adapts our T009 file
`spikes/shell/src/icons.rs` from the commit above. That wrapper used the SVG
data API documented by `crates/gpui/src/elements/svg.rs` at the fixed GPUI
commit `e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0, in
<https://github.com/zed-industries/zed>. No upstream Rust implementation was
copied into the icon wrapper. The Apache-2.0 license is preserved at
`assets/LICENSE-GPUI-APACHE`.

The dimensions reuse T009's rem principle and its icon, spacing and splitter
dimensions. Sizes newly chosen in T054 are also local design choices. The
family names in `src/metrics.rs` name the three faces that `src/fonts.rs` bundles
(IBM Plex Sans KR and D2Coding; section "UIX studio fonts" below).

Additional GPUI API adaptations all refer to the same repository and full commit
above, under Apache-2.0 (full license `assets/LICENSE-GPUI-APACHE`):

| Local files | GPUI source paths |
|---|---|
| `src/appearance.rs` | `crates/gpui/src/app/context.rs` |
| `src/button.rs`, `src/toggle.rs`, `src/focus.rs`, `src/tooltip.rs` | `crates/gpui/examples/tab_stop.rs`, `crates/gpui/src/elements/div.rs` |
| `src/focus.rs` (`FocusRegion`, T055 addition) | `crates/gpui/src/window.rs`, `crates/gpui/src/elements/canvas.rs` |
| `src/list.rs`, `src/split.rs` | `crates/gpui/src/elements/uniform_list.rs`, `crates/gpui/src/elements/canvas.rs`, `crates/gpui/src/window.rs`, `crates/gpui/src/app/test_context.rs` |
| `src/tabs.rs`, `src/menu.rs` | `crates/gpui/examples/tab_stop.rs`, `crates/gpui/examples/popover.rs`, `crates/gpui/src/elements/canvas.rs`, `crates/gpui/src/elements/anchored.rs`, `crates/gpui/src/elements/uniform_list.rs`, `crates/gpui/src/app/test_context.rs`, `crates/gpui/src/window.rs` |
| `src/label_text.rs` | `crates/gpui/src/elements/text.rs`, `crates/gpui/src/text_system/line.rs`, `crates/gpui/src/window.rs` |
| `src/tests.rs` | `crates/gpui/src/app/test_context.rs`, `crates/gpui/src/elements/div.rs`, `crates/gpui/src/window.rs` |
| `src/modal.rs` (contract 46: the occluding overlay layer and its outside press, and the box) | `crates/gpui/src/elements/div.rs`, `crates/gpui/src/elements/canvas.rs` |
| `src/tabs.rs` (contract 46: the marks, hover and the stacked tooltip; adds to the `src/tabs.rs` row above) | `crates/gpui/src/elements/div.rs` |
| `src/picker.rs` (contract 46) | `crates/gpui/src/elements/uniform_list.rs`, `crates/gpui/src/elements/div.rs`, `crates/gpui/src/elements/text.rs`, `crates/gpui/src/elements/canvas.rs` |
| `src/table.rs`, `src/tree.rs` (contract 46) | `crates/gpui/src/elements/uniform_list.rs`, `crates/gpui/src/elements/div.rs`, `crates/gpui/src/elements/canvas.rs` |
| `examples/gallery/main.rs` (moved from `examples/gallery.rs`) | `crates/gpui/examples/hello_world.rs`, `crates/gpui/examples/on_window_close_quit.rs` |
| `examples/gallery/{editor,picker,table,tree,modal,tabs,decorations,completion,toggle}.rs` | `crates/gpui/src/app/test_context.rs` |
| `tests/support/mod.rs` | `crates/gpui/src/app/test_context.rs`, `crates/gpui/src/window.rs` |
| `tests/support/tests.rs` (the harness's own tests and their recording probe part) | `crates/gpui/src/app/test_context.rs`, `crates/gpui/src/window.rs`, `crates/gpui/src/elements/div.rs` |
| `src/editor/element.rs` (contract 46: the document editor's element, find bar, frame record and hover and drag listeners) | `crates/gpui/src/element.rs`, `crates/gpui/src/elements/div.rs`, `crates/gpui/src/elements/canvas.rs`, `crates/gpui/src/window.rs`, `crates/gpui/examples/input.rs` |
| `src/editor/input.rs` (contract 46: the document editor's input handler on the kit's `InputBuffer`) | `crates/gpui/examples/input.rs`, `crates/gpui/src/input.rs`, `crates/gpui/src/window.rs` |
| `src/editor/layout.rs` (contract 46: a row's display text, tab stops and control pictures) | `crates/gpui/src/text_system/line.rs`, `crates/gpui/src/text_system/line_layout.rs` |
| `src/editor/menu_view.rs` (contract 28: the editor's menu drawn above the window at a caret place, its virtual rows and the help beside it; follows `src/menu.rs` and the probe of `hbs_ui.md` 28.13) | `crates/gpui/src/elements/deferred.rs`, `crates/gpui/src/elements/anchored.rs`, `crates/gpui/src/elements/uniform_list.rs`, `crates/gpui/src/elements/canvas.rs`, `crates/gpui/src/elements/div.rs`, `crates/gpui/examples/popover.rs` |
| `src/editor/strip.rs` (contract 28: the strip of the mark under the caret and its frame record) | `crates/gpui/src/elements/div.rs`, `crates/gpui/src/elements/canvas.rs` |
| `tests/editor/*.rs` (contract 46: the editor's windowless tests) | `crates/gpui/src/app/test_context.rs`, `crates/gpui/src/window.rs` |
| `tests/{picker,table,tree,modal,tabs,toggle,corners}/mod.rs`, `tests/surface/{editor,kit}.rs` (contract 46: the windowless tests of the other kit parts and of the working surface; `corners` is package UI-CORNER, ADR 0046: the square corners of the boxes the kit parts paint, but the slightly rounded switch of a toggle, package TGL-SOFT, ADR 0050) | `crates/gpui/src/app/test_context.rs`, `crates/gpui/src/window.rs` |
| `tests/{decorations,completion}/mod.rs`, `tests/surface/contract28.rs` (contract 28, kit share: the windowless tests, and the probe of a menu at a caret place drawn above the editor) | `crates/gpui/src/app/test_context.rs`, `crates/gpui/src/window.rs`, `crates/gpui/src/elements/deferred.rs`, `crates/gpui/src/elements/anchored.rs`, `crates/gpui/src/elements/uniform_list.rs` |

The button, focus, tooltip and test adaptations reuse patterns from
`task/T009-shell-theme-spike`, commit
`e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8`,
`spikes/shell/src/shell.rs` and `spikes/shell/src/shell_tests.rs`.
The T007 list experiment (`task/T007-list-spike`, commit
`ede7cb10c0ab559571d22b44e057f4f38ef8c34c`) informed the choice of
`uniform_list`; its implementation is not copied. All control state machines,
public interfaces, validation and Korean truncation boundaries are authored here.

## T058 single-line input

The composition overlay and strict UTF-16 conversion in `src/input_buffer.rs`
adapt our original `spikes/ime/src/buffer.rs`, branch `task/T004-ime-input`,
commit `83c7f252988538014955ff788bc7954438a1b53b`. The anchor/caret selection,
bounded property checks, events, clipboard policy and cached drawing are added here.

`src/text_input.rs` and `src/text_input_tests.rs` adapt the handler/Element and
paint-scheduled focus handoff/test patterns in that commit's
`spikes/ime/src/input.rs` and `spikes/ime/src/input_tests.rs`. Their upstream is
<https://github.com/zed-industries/zed>, commit
`e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0:
`crates/gpui/examples/input.rs`, `crates/gpui/src/window.rs`,
`crates/gpui/src/app/test_context.rs`, `crates/gpui/src/app/context.rs`, and
`crates/gpui/src/text_system/line.rs`.

`src/input_keymap.rs` uses the same GPUI repository, commit and license:
`crates/gpui/src/keymap.rs`, `crates/gpui/src/keymap/binding.rs`, and
`crates/gpui/src/platform/keystroke.rs`. The r1 routing-only probe has been
replaced by tests of the product input and the v2 caller-registration contract.
The existing `src/focus.rs` API now delegates composing focus changes to this
input handoff; its public surfaces and region boundary algorithm remain intact.

Full Apache-2.0 text: `assets/LICENSE-GPUI-APACHE`. No GPL crate source is used.
No OS input, actual clipboard access, or native windows are used by tests.

## T068 combobox

`src/combobox.rs` reuses this kit's menu/list overlay and virtual-row patterns.
`src/combobox_tests.rs` reuses the headless event and paint observation patterns
from the kit's menu and input tests. Upstream for these API adaptations is
<https://github.com/zed-industries/zed>, commit
`e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0:
`crates/gpui/examples/popover.rs`,
`crates/gpui/src/elements/anchored.rs`,
`crates/gpui/src/elements/uniform_list.rs`,
`crates/gpui/src/elements/canvas.rs`,
`crates/gpui/src/elements/text.rs`,
`crates/gpui/src/style.rs`, `crates/gpui/src/window.rs`, and
`crates/gpui/src/app/test_context.rs`.
Candidate validation, value matching, input event coordination and example
filtering are authored here. No external package or asset was added.

## T071 scrollbar

Sectioned trees use the GPUI measured-list and scrollbar adapter APIs from
`crates/gpui/src/elements/list.rs` at the same Apache-2.0 revision cited below.

`src/scrollbar.rs`, `src/scrollbar_tests.rs` and the additions to `src/list.rs`
and `examples/gallery.rs` (now `examples/gallery/main.rs`) adapt the GPUI handle, canvas, hitbox, paint and
headless event API patterns from <https://github.com/zed-industries/zed>, commit
`e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0:
`crates/gpui/src/elements/div.rs`, `crates/gpui/src/elements/uniform_list.rs`,
`crates/gpui/src/elements/canvas.rs`, `crates/gpui/src/window.rs`, and
`crates/gpui/src/app/test_context.rs`. Full license: `assets/LICENSE-GPUI-APACHE`.
The scrollbar geometry, pointer state machine and tests are authored here;
no upstream scrollbar implementation or GPL source was read or copied.

## T065 explorer icons

Unchanged SVG bytes downloaded from the same Lucide 0.577.0 raw source URL
above (ISC + Feather MIT). Existing 13 icons remain byte-for-byte unchanged.

| File | SHA-256 |
|---|---|
| folder.svg | F0D92B94B797A8AB7D4C4AE33C3236C47F64068351B4E14BDB5014EE42898A39 |
| folder-open.svg | EE57452B40E71DF310214091DD9DA1941A397C83197B8FF8D7AE66DD4242578B |
| file.svg | 499039795D7412D67664FF79D2EB6B7412E746B24C18C8FD8ABA383C24DDADA0 |
| search.svg | 283D371C2E433817BB9C0C8310CAA6C77FA4177C0F4F1168D9C83B97AF7389DC |
| refresh-cw.svg | 2E10DD403C85A24F163D59FC6151AA21147FE9402E1305DFC8979208CAEE8944 |
| link.svg | 4F3237183DCAABFAC92F4E94C776A9A9E45C3C5E77A921061A6B34B61EB5413F |
| chevron-down.svg | 66EA878E72ED3488BB3B464C39DFDCCEE8D1F78E560DCCEA40E5E12DA0E87E87 |
| list.svg | FF97A7379EB962DDC3863BB59F0F45875AC8DA91AAC8A38A67361E7118D2D627 |
| monitor.svg | D1A443233345724859DE8E4FB48968BA91E885E12DDBD710701548BD91B39428 |
| terminal.svg | 4F9B6488B237757D5CB615CCD07502FA99774826839E2A99017784BDB2596F1A |
| play.svg | D7C34786135922A92B6896F6C2384CEEB0346AFBF6041DC79982011411409833 |
| clipboard-check.svg | E2BAC86A6B24CAA0D7D0DCC2719EC6B7870EC5EEF2D21AFAE498D8CB5EEFDA96 |
| activity.svg | 050FBCDA05E13C2051CF857683645E19C6B180861EF4D0CC28A6F09BA1EA1666 |
| message-square.svg | 5812A3BE783FDCD73EFD2B6026E03131E4B8C6649E7D52AA2DC7BF2E2023A59D |
| ellipsis.svg | 4F495CC72013FFDFEC677F03B33A150F7B4DD741979283FD6853A09024BCA112 |
| circle-question-mark.svg | 975DB087DA041530DBF59BA1E61A7B99C3519FAD43DAE6375E42CCC74BA63924 |
| arrow-down-to-line.svg | D44032BA6C8D27FA6B1589831A4CF5E22ACF3B1E7BB7852913C1BF323B1FD7DE |
| arrow-up-from-line.svg | 4B8F99C4836217108BEDC4122C4375ABCD8DDB45D0453FBF44775DF26656C5C8 |

## T110 multiline input

`src/text_area.rs`, `src/text_area_layout.rs`, and their tests reuse T058's
input/IME and headless fixture patterns. GPUI API sources inspected and adapted:
<https://github.com/zed-industries/zed>, commit
`e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0,
`crates/gpui/src/{window.rs,elements/div.rs,text_system.rs,app/test_context.rs}`
and `crates/gpui/src/text_system/{line.rs,line_layout.rs}`. The multiline cache,
wrapping, viewport geometry and shared `src/input_focus.rs` registry are local
code. Full license: `assets/LICENSE-GPUI-APACHE`. No GPL sources, dependencies
or assets were added. Tests use only TestPlatform events and submitted geometry.

## UIX studio fonts

The studio embeds the following unmodified faces under the SIL Open Font License 1.1. The UI uses IBM Plex Sans KR Regular and SemiBold. The editor uses D2Coding Regular without ligatures.

| Font file under `assets/fonts/` | Bytes | SHA-256 |
|---|---:|---|
| IBMPlexSansKR-Regular.ttf | 2533776 | 193af4c0c4f979251edd13708ea4c3eb4d0d07f9352b3d2a58b43b042767183b |
| IBMPlexSansKR-SemiBold.ttf | 2481868 | c1640995dae522401987918ac5caf90c2d7ecc90552216b653c97754fa941eb3 |
| D2Coding.ttf | 4119796 | d5f2b6bf5b1826cfbf3734c70582f0cd42ea2e1d6c2636ae681b612bc9c5682f |

IBM distributes the complete hinted TrueType faces in its Plex Sans KR package 1.1.0. [IBM source at ba3013d](https://github.com/IBM/plex/tree/ba3013d72a8419a22c758cc51c44e04ac7ea565b/packages/plex-sans-kr/fonts/complete/ttf/hinted) · [Included license](assets/fonts/OFL-IBM.txt)

NAVER distributes the regular face in the D2Coding folder of the VER1.4.0 archive. [NAVER release](https://github.com/naver/d2-coding-font/releases/tag/VER1.4.0) · [Included license](assets/fonts/OFL-D2Coding.txt)
