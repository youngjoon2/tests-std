# Third-party packages

The external packages that the programs of the app folder link, and the license texts their sources hold. Each file in `texts/` is the bytes of a license file of a package's source; a text that several packages carry is there once, named by the first 16 hexadecimal digits of its SHA-256.

- **What is listed.** The packages of `Cargo.lock` that a build of the packages hbs_cli, hbs_cmd_calc, hbs_control_mcp, hbs_driver_std, hbs_knowledge_mcp, hbs_simhost, hbstudio compiles for `x86_64-pc-windows-msvc`: their normal dependencies, with the features that build turns on (no dev-dependencies). Procedural macros and the packages they use are among them: they run in the compiler, and the code they write is in the programs.
- **How many.** 263 packages (249 from crates.io, 14 from https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288) and 161 license texts.
- **The license files of a package.** The files directly in its folder whose names start with LICENSE, LICENCE, COPYING, COPYRIGHT, NOTICE or UNLICENSE (any letter case), and the license-file its manifest names. A file that is a symbolic link in a git source is read as the file it names in the same commit; its row says so.
- **No license file.** 14 packages hold none in their source. Their row says so and gives the license of their manifest; the texts it names are license files of another package under that license, as the policy declares (`tools/policy/layers.json`, `appFolder.notices.thirdParty.borrowed`).
- **Where it comes from.** `tools/third-party.ps1` writes this folder from `Cargo.lock` and the package sources cargo keeps, offline; the gate checks that the folder is what it writes (`tools/README.md`, "Third-party licenses"). Do not edit it by hand.

| Package | Version | Source | License (manifest) | License files |
|---|---|---|---|---|
| accesskit | 0.24.1 | crates.io | MIT OR Apache-2.0 | none in the package source; borrowed: [LICENSE-APACHE of serde 1.0.229](texts/62c7a1e35f564068.txt) for Apache-2.0, [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| accesskit_consumer | 0.38.0 | crates.io | MIT OR Apache-2.0 | none in the package source; borrowed: [LICENSE-APACHE of serde 1.0.229](texts/62c7a1e35f564068.txt) for Apache-2.0, [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| accesskit_windows | 0.34.0 | crates.io | MIT OR Apache-2.0 | none in the package source; borrowed: [LICENSE-APACHE of serde 1.0.229](texts/62c7a1e35f564068.txt) for Apache-2.0, [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| adler2 | 2.0.1 | crates.io | 0BSD OR MIT OR Apache-2.0 | [LICENSE-0BSD](texts/861399f8c21c042b.txt), [LICENSE-APACHE](texts/8ada45cd9f843acf.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| aho-corasick | 1.1.5 | crates.io | Unlicense OR MIT | [COPYING](texts/01c266bced4a434d.txt), [LICENSE-MIT](texts/0f96a83840e146e4.txt), [UNLICENSE](texts/7e12e5df4bae12cb.txt) |
| anyhow | 1.0.104 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| arrayref | 0.3.9 | crates.io | BSD-2-Clause | [LICENSE](texts/1bc7e6f475b3ec99.txt) |
| arrayvec | 0.7.8 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/4da95ec4ecb65b73.txt) |
| async-channel | 2.5.0 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| async-task | 4.7.1 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| backtrace | 0.3.77 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/378f5840b258e277.txt) |
| base64 | 0.22.1 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/0dd882e53de11566.txt) |
| bit_field | 0.10.4 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/b40930bbcf80744c.txt), [LICENSE-MIT](texts/2346961b4509d62a.txt) |
| bitflags | 1.3.2 | crates.io | MIT/Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/6485b8ed310d3f03.txt) |
| bitflags | 2.13.2 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/6485b8ed310d3f03.txt) |
| block-buffer | 0.10.4 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a9040321c3712d8f.txt), [LICENSE-MIT](texts/d5c22aa3118d240e.txt) |
| bytemuck | 1.25.2 | crates.io | Zlib OR Apache-2.0 OR MIT | [LICENSE-APACHE](texts/e3ba223bb1423f0a.txt), [LICENSE-MIT](texts/9df9ba60a11af705.txt), [LICENSE-ZLIB](texts/84b34dd7608f7fb9.txt) |
| byteorder | 1.5.0 | crates.io | Unlicense OR MIT | [COPYING](texts/01c266bced4a434d.txt), [LICENSE-MIT](texts/0f96a83840e146e4.txt), [UNLICENSE](texts/7e12e5df4bae12cb.txt) |
| byteorder-lite | 0.1.0 | crates.io | Unlicense OR MIT | [LICENSE-MIT](texts/0f96a83840e146e4.txt), [UNLICENSE](texts/7e12e5df4bae12cb.txt) |
| bytes | 1.12.1 | crates.io | MIT | [LICENSE](texts/45f522cacecb1023.txt) |
| cfg-if | 1.0.5 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/378f5840b258e277.txt) |
| chrono | 0.4.45 | crates.io | MIT OR Apache-2.0 | [LICENSE.txt](texts/946c9835d8034d24.txt) |
| collections | 0.1.0 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| color_quant | 1.1.0 | crates.io | MIT | [LICENSE](texts/592dc80f1a865d20.txt) |
| concurrent-queue | 2.5.0 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| convert_case | 0.10.0 | crates.io | MIT | [LICENSE](texts/aed7b1758e35afa0.txt) |
| core_maths | 0.1.1 | crates.io | MIT | [LICENSE](texts/9ebf8c4cc0b735ca.txt) |
| cpufeatures | 0.2.17 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a9040321c3712d8f.txt), [LICENSE-MIT](texts/ae9baa7beea91027.txt) |
| crc32fast | 1.5.5 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/c6596eb7be8581c1.txt), [LICENSE-MIT](texts/61d383b05b87d78f.txt) |
| crossbeam-deque | 0.8.8 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/5734ed989dfca1f6.txt) |
| crossbeam-epoch | 0.9.21 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/5734ed989dfca1f6.txt) |
| crossbeam-utils | 0.8.23 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/5734ed989dfca1f6.txt) |
| crypto-common | 0.1.7 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a9040321c3712d8f.txt), [LICENSE-MIT](texts/3521672491a34794.txt) |
| data-url | 0.3.2 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/b38f11f6096706e6.txt) |
| derive_more | 2.1.1 | crates.io | MIT | [LICENSE](texts/8a35369f3ca263b3.txt) |
| derive_more-impl | 2.1.1 | crates.io | MIT | [LICENSE](texts/8a35369f3ca263b3.txt) |
| derive_refineable | 0.1.0 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| digest | 0.10.7 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a9040321c3712d8f.txt), [LICENSE-MIT](texts/9e0dfd2dd4173a53.txt) |
| displaydoc | 0.2.7 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| dunce | 1.0.5 | crates.io | CC0-1.0 OR MIT-0 OR Apache-2.0 | [LICENSE](texts/a2010f343487d3f7.txt) |
| dyn-clone | 1.0.20 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| either | 1.19.0 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/7576269ea71f767b.txt) |
| enumn | 0.1.14 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| equivalent | 1.0.3 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/7365cc8878a1d7ce.txt) |
| etagere | 0.2.15 | crates.io | MIT/Apache-2.0 | [LICENSE-APACHE](texts/2d56a37f3d1e461f.txt), [LICENSE-MIT](texts/9cfc9c9a4608501b.txt) |
| euclid | 0.22.14 | crates.io | MIT OR Apache-2.0 | [COPYRIGHT](texts/ec82b96487e9e778.txt), [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/62065228e42caebc.txt) |
| event-listener | 5.4.2 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| event-listener-strategy | 0.5.4 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| exr | 1.74.3 | crates.io | BSD-3-Clause | [LICENSE.md](texts/97e4d3aa7a9e8ac3.txt) |
| fax | 0.2.7 | crates.io | MIT | [LICENSE](texts/7101390b4c8edd75.txt) |
| fdeflate | 0.3.7 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/0d542e0c8804e39a.txt), [LICENSE-MIT](texts/c77a4cf9da729987.txt) |
| flate2 | 1.1.11 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/025436edff4cfcdd.txt) |
| float-cmp | 0.9.0 | crates.io | MIT | [LICENSE](texts/40be1e77825d7e49.txt) |
| float_next_after | 1.0.0 | crates.io | MIT | [LICENSE](texts/0604d5817110dacc.txt) |
| flume | 0.12.0 | crates.io | Apache-2.0/MIT | [LICENSE-APACHE](texts/d8621ec2eee5b9ca.txt), [LICENSE-MIT](texts/30fefc3a7d6a0041.txt) |
| foldhash | 0.2.0 | crates.io | Zlib | [LICENSE](texts/b1181a40b2a7b25c.txt) |
| fontdb | 0.23.0 | crates.io | MIT | [LICENSE](texts/59a1fdac3bd55004.txt) |
| form_urlencoded | 1.2.2 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/20c7855c364d57ea.txt) |
| futures | 0.3.34 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/275c491d6d116055.txt), [LICENSE-MIT](texts/6652c868f35dfe5e.txt) |
| futures-channel | 0.3.34 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/275c491d6d116055.txt), [LICENSE-MIT](texts/6652c868f35dfe5e.txt) |
| futures-core | 0.3.34 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/275c491d6d116055.txt), [LICENSE-MIT](texts/6652c868f35dfe5e.txt) |
| futures-executor | 0.3.34 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/275c491d6d116055.txt), [LICENSE-MIT](texts/6652c868f35dfe5e.txt) |
| futures-io | 0.3.34 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/275c491d6d116055.txt), [LICENSE-MIT](texts/6652c868f35dfe5e.txt) |
| futures-macro | 0.3.34 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/275c491d6d116055.txt), [LICENSE-MIT](texts/6652c868f35dfe5e.txt) |
| futures-sink | 0.3.34 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/275c491d6d116055.txt), [LICENSE-MIT](texts/6652c868f35dfe5e.txt) |
| futures-task | 0.3.34 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/275c491d6d116055.txt), [LICENSE-MIT](texts/6652c868f35dfe5e.txt) |
| futures-util | 0.3.34 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/275c491d6d116055.txt), [LICENSE-MIT](texts/6652c868f35dfe5e.txt) |
| generic-array | 0.14.7 | crates.io | MIT | [LICENSE](texts/c09aae9d3c77b531.txt) |
| getrandom | 0.3.4 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/aaff376532ea30a0.txt), [LICENSE-MIT](texts/29e9fe5074bd27e0.txt) |
| getrandom | 0.4.3 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/aaff376532ea30a0.txt), [LICENSE-MIT](texts/523a42c25d245dde.txt) |
| gif | 0.14.2 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/769f80b5bcb42ed0.txt), [LICENSE-MIT](texts/77257f3d2181236b.txt) |
| gpui | 0.2.2 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| gpui_macros | 0.1.0 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| gpui_platform | 0.1.0 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| gpui_shared_string | 0.1.0 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| gpui_util | 0.1.0 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| gpui_windows | 0.1.0 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| half | 2.7.1 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a6cba85bc92e0cff.txt), [LICENSE-MIT](texts/508a77d2e7b51d98.txt) |
| hash32 | 0.3.1 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/c986bcdb83103d4d.txt) |
| hashbrown | 0.16.1 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/ff8f68cb076caf8c.txt) |
| hashbrown | 0.17.1 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/ff8f68cb076caf8c.txt) |
| heapless | 0.9.3 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/035e70219855119d.txt) |
| heck | 0.5.0 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/7b63ecd5f1902af1.txt) |
| http | 1.5.0 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/8bb1b50b0e5c9399.txt), [LICENSE-MIT](texts/dc91f8200e4b2a1f.txt) |
| http-body | 1.1.0 | crates.io | MIT | [LICENSE](texts/248378d0a3383c17.txt) |
| http_client | 0.1.0 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| icu_collections | 2.4.0 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| icu_locale_core | 2.4.0 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| icu_locale_fallback | 2.4.0 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| icu_locale_fallback_data | 2.4.0 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| icu_normalizer | 2.4.0 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| icu_normalizer_data | 2.4.0 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| icu_properties | 2.4.0 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| icu_properties_data | 2.4.0 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| icu_provider | 2.4.0 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| icu_segmenter | 2.4.0 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| icu_segmenter_data | 2.4.0 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| idna | 1.1.0 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/b38f11f6096706e6.txt) |
| idna_adapter | 1.2.2 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/8b43ce8accd61e9d.txt) |
| image | 0.25.10 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/0d542e0c8804e39a.txt), [LICENSE-MIT](texts/c77a4cf9da729987.txt) |
| image-webp | 0.2.4 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/0d542e0c8804e39a.txt), [LICENSE-MIT](texts/c77a4cf9da729987.txt) |
| imagesize | 0.14.0 | crates.io | MIT | [LICENSE](texts/436637bd4909fde7.txt) |
| indexmap | 2.14.2 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/ecc269ef87fd38a1.txt) |
| inventory | 0.3.25 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| itertools | 0.14.0 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/7576269ea71f767b.txt) |
| itoa | 1.0.19 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| kurbo | 0.13.1 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/cfc7749b96f63bd3.txt), [LICENSE-MIT](texts/23c23145f6eac25c.txt) |
| lebe | 0.5.3 | crates.io | BSD-3-Clause | [LICENSE-BSD-3-Clause](texts/f1b2855ae21da69e.txt) |
| libm | 0.2.16 | crates.io | MIT | [LICENSE.txt](texts/3823dda7cf046602.txt) |
| litemap | 0.8.3 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| lock_api | 0.4.14 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/c9a75f18b9ab2927.txt) |
| log | 0.4.35 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/6485b8ed310d3f03.txt) |
| lyon | 1.0.19 | crates.io | MIT OR Apache-2.0 | none in the package source; borrowed: [LICENSE-APACHE of serde 1.0.229](texts/62c7a1e35f564068.txt) for Apache-2.0, [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| lyon_algorithms | 1.0.22 | crates.io | MIT OR Apache-2.0 | none in the package source; borrowed: [LICENSE-APACHE of serde 1.0.229](texts/62c7a1e35f564068.txt) for Apache-2.0, [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| lyon_geom | 1.0.20 | crates.io | MIT OR Apache-2.0 | none in the package source; borrowed: [LICENSE-APACHE of serde 1.0.229](texts/62c7a1e35f564068.txt) for Apache-2.0, [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| lyon_path | 1.0.19 | crates.io | MIT OR Apache-2.0 | none in the package source; borrowed: [LICENSE-APACHE of serde 1.0.229](texts/62c7a1e35f564068.txt) for Apache-2.0, [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| lyon_tessellation | 1.0.23 | crates.io | MIT OR Apache-2.0 | none in the package source; borrowed: [LICENSE-APACHE of serde 1.0.229](texts/62c7a1e35f564068.txt) for Apache-2.0, [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| memchr | 2.8.3 | crates.io | Unlicense OR MIT | [COPYING](texts/01c266bced4a434d.txt), [LICENSE-MIT](texts/0f96a83840e146e4.txt), [UNLICENSE](texts/7e12e5df4bae12cb.txt) |
| memmap2 | 0.9.12 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/04ea4849dba9dcae.txt), [LICENSE-MIT](texts/0d25d03b5ab49576.txt) |
| miniz_oxide | 0.8.9 | crates.io | MIT OR Zlib OR Apache-2.0 | [LICENSE](texts/4108245a1f2df9d4.txt), [LICENSE-APACHE.md](texts/0d542e0c8804e39a.txt), [LICENSE-MIT.md](texts/799e9ca9d179295e.txt), [LICENSE-ZLIB.md](texts/0a54e647fe541046.txt) |
| miniz_oxide | 0.9.1 | crates.io | MIT OR Zlib OR Apache-2.0 | [LICENSE](texts/4108245a1f2df9d4.txt), [LICENSE-APACHE.md](texts/0d542e0c8804e39a.txt), [LICENSE-MIT.md](texts/799e9ca9d179295e.txt), [LICENSE-ZLIB.md](texts/0a54e647fe541046.txt) |
| moxcms | 0.8.1 | crates.io | BSD-3-Clause OR Apache-2.0 | [LICENSE-APACHE.md](texts/90bf2d659c430451.txt), [LICENSE.md](texts/2aa92cada6431e75.txt) |
| multiversion | 0.8.1 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/cfc7749b96f63bd3.txt), [LICENSE-MIT](texts/3c92a19e541755a9.txt) |
| multiversion-macros | 0.8.1 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/cfc7749b96f63bd3.txt), [LICENSE-MIT](texts/3c92a19e541755a9.txt) |
| num-traits | 0.2.19 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/6485b8ed310d3f03.txt) |
| num_cpus | 1.17.0 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/391a5396cec6230b.txt) |
| once_cell | 1.21.4 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| parking | 2.2.1 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt), [LICENSE-THIRD-PARTY](texts/9a6d7a3c1b8edcc7.txt) |
| parking_lot | 0.12.5 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/c9a75f18b9ab2927.txt) |
| parking_lot_core | 0.9.12 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/c9a75f18b9ab2927.txt) |
| percent-encoding | 2.3.2 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/b38f11f6096706e6.txt) |
| pico-args | 0.5.0 | crates.io | MIT | [LICENSE](texts/f71452d91682fdae.txt) |
| pin-project | 1.1.13 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/0d542e0c8804e39a.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| pin-project-internal | 1.1.13 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/0d542e0c8804e39a.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| pin-project-lite | 0.2.17 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/0d542e0c8804e39a.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| png | 0.17.16 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/eaf40297c75da471.txt) |
| png | 0.18.1 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/eaf40297c75da471.txt) |
| pollster | 0.4.0 | crates.io | Apache-2.0/MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/cc02a53316678ca2.txt) |
| polycool | 0.4.0 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/cfc7749b96f63bd3.txt), [LICENSE-MIT](texts/23c23145f6eac25c.txt) |
| potential_utf | 0.1.6 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| ppv-lite86 | 0.2.21 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/0218327e7a480793.txt), [LICENSE-MIT](texts/4cada0bd02ea3692.txt) |
| proc-macro2 | 1.0.107 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| profiling | 1.0.18 | crates.io | MIT OR Apache-2.0 | none in the package source; borrowed: [LICENSE-APACHE of serde 1.0.229](texts/62c7a1e35f564068.txt) for Apache-2.0, [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| profiling-procmacros | 1.0.18 | crates.io | MIT OR Apache-2.0 | none in the package source; borrowed: [LICENSE-APACHE of serde 1.0.229](texts/62c7a1e35f564068.txt) for Apache-2.0, [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| pxfm | 0.1.30 | crates.io | BSD-3-Clause OR Apache-2.0 | [LICENSE-APACHE.md](texts/90bf2d659c430451.txt), [LICENSE.md](texts/2aa92cada6431e75.txt) |
| qoi | 0.4.1 | crates.io | MIT/Apache-2.0 | [LICENSE-APACHE](texts/8173d5c29b4f956d.txt), [LICENSE-MIT](texts/45adbcb6d50e4b28.txt) |
| quick-error | 2.0.1 | crates.io | MIT/Apache-2.0 | [LICENSE-APACHE](texts/c6596eb7be8581c1.txt), [LICENSE-MIT](texts/058f01fe181608d0.txt) |
| quote | 1.0.47 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| rand | 0.9.5 | crates.io | MIT OR Apache-2.0 | [COPYRIGHT](texts/90eb64f0279b0d94.txt), [LICENSE-APACHE](texts/35242e7a83f69875.txt), [LICENSE-MIT](texts/209fbbe0ad52d923.txt) |
| rand_chacha | 0.9.0 | crates.io | MIT OR Apache-2.0 | [COPYRIGHT](texts/90eb64f0279b0d94.txt), [LICENSE-APACHE](texts/35242e7a83f69875.txt), [LICENSE-MIT](texts/209fbbe0ad52d923.txt) |
| rand_core | 0.9.5 | crates.io | MIT OR Apache-2.0 | [COPYRIGHT](texts/90eb64f0279b0d94.txt), [LICENSE-APACHE](texts/6df43f6f4b5d4587.txt), [LICENSE-MIT](texts/209fbbe0ad52d923.txt) |
| raw-window-handle | 0.6.2 | crates.io | MIT OR Apache-2.0 OR Zlib | [LICENSE-APACHE.md](texts/0d542e0c8804e39a.txt), [LICENSE-MIT.md](texts/9c5a80639a57c1c9.txt), [LICENSE-ZLIB.md](texts/ae895c8576e682f3.txt) |
| rayon | 1.12.0 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/0621878e61f0d0fd.txt) |
| rayon-core | 1.13.0 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/0621878e61f0d0fd.txt) |
| ref-cast | 1.0.27 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| ref-cast-impl | 1.0.27 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| refineable | 0.1.0 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| regex | 1.13.1 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/6485b8ed310d3f03.txt) |
| regex-automata | 0.4.18 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/6485b8ed310d3f03.txt) |
| regex-syntax | 0.8.11 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/6485b8ed310d3f03.txt) |
| resvg | 0.46.0 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a6cba85bc92e0cff.txt), [LICENSE-MIT](texts/f5d934dc281b44e0.txt) |
| rgb | 0.8.53 | crates.io | MIT | [LICENSE](texts/457b464bc0fba8a3.txt) |
| roxmltree | 0.21.2 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/fffe218c1e349e1d.txt) |
| rustc-demangle | 0.1.28 | crates.io | MIT/Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/378f5840b258e277.txt) |
| rustc-hash | 2.1.3 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/95bd3988beee069f.txt), [LICENSE-MIT](texts/30fefc3a7d6a0041.txt) |
| rustybuzz | 0.20.1 | crates.io | MIT | [LICENSE](texts/3a7c3f0b887abb7c.txt) |
| ryu | 1.0.23 | crates.io | Apache-2.0 OR BSL-1.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-BOOST](texts/c9bff75738922193.txt) |
| scheduler | 0.1.0 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| schemars | 1.2.3 | crates.io | MIT | [LICENSE](texts/1954992a2b32e8a2.txt) |
| schemars_derive | 1.2.3 | crates.io | MIT | [LICENSE](texts/1954992a2b32e8a2.txt) |
| scopeguard | 1.2.0 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/fb77f0a9c53e473a.txt) |
| seahash | 4.1.0 | crates.io | MIT | none in the package source; borrowed: [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| serde | 1.0.229 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| serde_core | 1.0.229 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| serde_derive | 1.0.229 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| serde_derive_internals | 0.30.0 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| serde_json | 1.0.154 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| serde_urlencoded | 0.7.1 | crates.io | MIT/Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/b9eb266294324f67.txt) |
| sha1_smol | 1.0.1 | crates.io | BSD-3-Clause | [LICENSE](texts/282a21b0710441c3.txt) |
| sha2 | 0.10.9 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a9040321c3712d8f.txt), [LICENSE-MIT](texts/b4eb00df6e2a4d22.txt) |
| simd-adler32 | 0.3.10 | crates.io | MIT | [LICENSE.md](texts/42a35170233e83e1.txt) |
| simplecss | 0.2.2 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/0b5f24524360e15b.txt) |
| siphasher | 1.0.4 | crates.io | MIT OR Apache-2.0 | [COPYING](texts/c962ee4d1d05ddc1.txt), [LICENSE-APACHE](texts/cfc7749b96f63bd3.txt), [LICENSE-MIT](texts/f9c4c77baa382800.txt) |
| slab | 0.4.12 | crates.io | MIT | [LICENSE](texts/8ce0830173fdac60.txt) |
| slotmap | 1.1.1 | crates.io | Zlib | [LICENSE](texts/6cec81441b2ab2b5.txt) |
| smallvec | 1.16.5 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/0b28172679e0009b.txt) |
| smol_str | 0.3.7 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| spin | 0.10.1 | crates.io | MIT | [LICENSE](texts/6ac8711fb340c62c.txt) |
| spin | 0.9.9 | crates.io | MIT | [LICENSE](texts/6ac8711fb340c62c.txt) |
| stable_deref_trait | 1.2.1 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/5e05b024f653a5ce.txt) |
| static_assertions | 1.1.0 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/cfc7749b96f63bd3.txt), [LICENSE-MIT](texts/ea084a2373ebc1f0.txt) |
| strict-num | 0.1.1 | crates.io | MIT | [LICENSE](texts/3085885678bb161f.txt) |
| strum | 0.28.0 | crates.io | MIT | [LICENSE](texts/8bce3b45e49ecd14.txt) |
| strum_macros | 0.28.0 | crates.io | MIT | [LICENSE](texts/8bce3b45e49ecd14.txt) |
| sum_tree | 0.1.0 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| svg_fmt | 0.4.5 | crates.io | MIT/Apache-2.0 | none in the package source; borrowed: [LICENSE-APACHE of serde 1.0.229](texts/62c7a1e35f564068.txt) for Apache-2.0, [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| svgtypes | 0.16.2 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/f3c9fe731c701ed7.txt) |
| syn | 2.0.119 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| syn | 3.0.10 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| synstructure | 0.14.0 | crates.io | MIT | [LICENSE](texts/219920e865eee70b.txt) |
| taffy | 0.15.0 | crates.io | MIT | none in the package source; borrowed: [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| target-features | 0.1.6 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/cfc7749b96f63bd3.txt), [LICENSE-MIT](texts/6cfe51b21bd30814.txt) |
| thiserror | 2.0.21 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| thiserror-impl | 2.0.21 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| tiff | 0.11.3 | crates.io | MIT | [LICENSE](texts/20c097d0de27e2ad.txt) |
| tiny-skia | 0.11.4 | crates.io | BSD-3-Clause | [LICENSE](texts/6d41e05f1d54fe72.txt) |
| tiny-skia-path | 0.11.4 | crates.io | BSD-3-Clause | [LICENSE](texts/6d41e05f1d54fe72.txt) |
| tinystr | 0.8.5 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| tinyvec | 1.13.3 | crates.io | Zlib OR Apache-2.0 OR MIT | [LICENSE-APACHE.md](texts/cfc7749b96f63bd3.txt), [LICENSE-MIT.md](texts/fd80a26fbb3f644a.txt), [LICENSE-ZLIB.md](texts/84b34dd7608f7fb9.txt) |
| toml_datetime | 0.6.11 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/c6596eb7be8581c1.txt), [LICENSE-MIT](texts/6efb0476a1cc0850.txt) |
| toml_edit | 0.22.27 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/c6596eb7be8581c1.txt), [LICENSE-MIT](texts/6efb0476a1cc0850.txt) |
| tracing | 0.1.44 | crates.io | MIT | [LICENSE](texts/898b1ae9821e98da.txt) |
| tracing-attributes | 0.1.31 | crates.io | MIT | [LICENSE](texts/898b1ae9821e98da.txt) |
| tracing-core | 0.1.36 | crates.io | MIT | [LICENSE](texts/898b1ae9821e98da.txt) |
| ttf-parser | 0.25.1 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/f3c9fe731c701ed7.txt) |
| typenum | 1.20.1 | crates.io | MIT OR Apache-2.0 | [LICENSE](texts/db11fec9946737df.txt), [LICENSE-APACHE](texts/516b24e051bf5630.txt), [LICENSE-MIT](texts/a825bd853ab71619.txt) |
| unicode-bidi | 0.3.18 | crates.io | MIT OR Apache-2.0 | [COPYRIGHT](texts/edb20b474f6cbd4f.txt), [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/7b63ecd5f1902af1.txt) |
| unicode-bidi-mirroring | 0.4.0 | crates.io | MIT/Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/59a1fdac3bd55004.txt) |
| unicode-ccc | 0.4.0 | crates.io | MIT/Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/59a1fdac3bd55004.txt) |
| unicode-ident | 1.0.27 | crates.io | (MIT OR Apache-2.0) AND Unicode-3.0 | [LICENSE-APACHE](texts/62c7a1e35f564068.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt), [LICENSE-UNICODE](texts/f7db81051789b729.txt) |
| unicode-properties | 0.1.3 | crates.io | MIT/Apache-2.0 | [COPYRIGHT](texts/23860c2a7b5d96b2.txt), [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/7b63ecd5f1902af1.txt) |
| unicode-script | 0.5.9 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/7cbb56d1b5d83d73.txt), [LICENSE-MIT](texts/7ad3ea8ca3caf894.txt) |
| unicode-segmentation | 1.13.3 | crates.io | MIT OR Apache-2.0 | [COPYRIGHT](texts/23860c2a7b5d96b2.txt), [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/7b63ecd5f1902af1.txt) |
| unicode-vo | 0.1.0 | crates.io | MIT/Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/0b5f24524360e15b.txt) |
| url | 2.5.8 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/b38f11f6096706e6.txt) |
| usvg | 0.46.0 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a6cba85bc92e0cff.txt), [LICENSE-MIT](texts/f5d934dc281b44e0.txt) |
| utf8_iter | 1.1.0 | crates.io | Apache-2.0 OR MIT | [COPYRIGHT](texts/c30152c94a6d75e0.txt), [LICENSE-APACHE](texts/cfc7749b96f63bd3.txt), [LICENSE-MIT](texts/3fa4ca83dcc92378.txt) |
| utf_types | 1.0.0 | crates.io | Apache-2.0 OR MIT | [COPYRIGHT](texts/3210be7332b5bdf4.txt), [LICENSE-APACHE](texts/cfc7749b96f63bd3.txt), [LICENSE-MIT](texts/3fa4ca83dcc92378.txt) |
| uuid | 1.29.2 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/436bc5a105d8e57d.txt) |
| waker-fn | 1.2.0 | crates.io | Apache-2.0 OR MIT | [LICENSE-APACHE](texts/a60eea8175145316.txt), [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| web-time | 1.1.0 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/54a744942eb3fa63.txt), [LICENSE-MIT](texts/f428305bbf2e70fb.txt) |
| weezl | 0.1.12 | crates.io | MIT OR Apache-2.0 | [LICENSE-APACHE](texts/769f80b5bcb42ed0.txt), [LICENSE-MIT](texts/573f5227db835cd3.txt) |
| which | 8.0.6 | crates.io | MIT | [LICENSE.txt](texts/0041560f5d419c30.txt) |
| windows | 0.62.2 | crates.io | MIT OR Apache-2.0 | [license-apache-2.0](texts/c16f8dcf1a368b83.txt), [license-mit](texts/c2cfccb812fe4821.txt) |
| windows-collections | 0.3.2 | crates.io | MIT OR Apache-2.0 | [license-apache-2.0](texts/c16f8dcf1a368b83.txt), [license-mit](texts/c2cfccb812fe4821.txt) |
| windows-core | 0.62.2 | crates.io | MIT OR Apache-2.0 | [license-apache-2.0](texts/c16f8dcf1a368b83.txt), [license-mit](texts/c2cfccb812fe4821.txt) |
| windows-future | 0.3.2 | crates.io | MIT OR Apache-2.0 | [license-apache-2.0](texts/c16f8dcf1a368b83.txt), [license-mit](texts/c2cfccb812fe4821.txt) |
| windows-implement | 0.60.2 | crates.io | MIT OR Apache-2.0 | [license-apache-2.0](texts/c16f8dcf1a368b83.txt), [license-mit](texts/c2cfccb812fe4821.txt) |
| windows-interface | 0.59.3 | crates.io | MIT OR Apache-2.0 | [license-apache-2.0](texts/c16f8dcf1a368b83.txt), [license-mit](texts/c2cfccb812fe4821.txt) |
| windows-link | 0.2.1 | crates.io | MIT OR Apache-2.0 | [license-apache-2.0](texts/c16f8dcf1a368b83.txt), [license-mit](texts/c2cfccb812fe4821.txt) |
| windows-numerics | 0.3.1 | crates.io | MIT OR Apache-2.0 | [license-apache-2.0](texts/c16f8dcf1a368b83.txt), [license-mit](texts/c2cfccb812fe4821.txt) |
| windows-registry | 0.6.1 | crates.io | MIT OR Apache-2.0 | [license-apache-2.0](texts/c16f8dcf1a368b83.txt), [license-mit](texts/c2cfccb812fe4821.txt) |
| windows-result | 0.4.1 | crates.io | MIT OR Apache-2.0 | [license-apache-2.0](texts/c16f8dcf1a368b83.txt), [license-mit](texts/c2cfccb812fe4821.txt) |
| windows-strings | 0.5.1 | crates.io | MIT OR Apache-2.0 | [license-apache-2.0](texts/c16f8dcf1a368b83.txt), [license-mit](texts/c2cfccb812fe4821.txt) |
| windows-threading | 0.2.1 | crates.io | MIT OR Apache-2.0 | [license-apache-2.0](texts/c16f8dcf1a368b83.txt), [license-mit](texts/c2cfccb812fe4821.txt) |
| winnow | 0.7.15 | crates.io | MIT | [LICENSE-MIT](texts/cb5aedb296c5246d.txt) |
| writeable | 0.6.4 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| xmlwriter | 0.1.0 | crates.io | MIT | [LICENSE](texts/2cdce1ff4ca8f455.txt) |
| yoke | 0.8.4 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| yoke-derive | 0.8.4 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| zerocopy | 0.8.63 | crates.io | BSD-2-Clause OR Apache-2.0 OR MIT | [LICENSE-APACHE](texts/9d185ac6703c4b04.txt), [LICENSE-BSD](texts/83c1763356e822ad.txt), [LICENSE-MIT](texts/1a2f5c12ddc934d5.txt) |
| zerocopy-derive | 0.8.63 | crates.io | BSD-2-Clause OR Apache-2.0 OR MIT | [LICENSE-APACHE](texts/9d185ac6703c4b04.txt), [LICENSE-BSD](texts/83c1763356e822ad.txt), [LICENSE-MIT](texts/1a2f5c12ddc934d5.txt) |
| zerofrom | 0.1.8 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| zerofrom-derive | 0.1.8 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| zerotrie | 0.2.5 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| zerovec | 0.11.9 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| zerovec-derive | 0.11.7 | crates.io | Unicode-3.0 | [LICENSE](texts/f367c1b8e1aa2624.txt) |
| zmij | 1.0.23 | crates.io | MIT | [LICENSE-MIT](texts/23f18e03dc49df91.txt) |
| ztracing | 0.1.0 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| ztracing_macro | 0.1.0 | https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288 | Apache-2.0 | [LICENSE-APACHE](texts/752daf2fb234ca4a.txt) (in git a symbolic link to LICENSE-APACHE of its repository) |
| zune-core | 0.5.3 | crates.io | MIT OR Apache-2.0 OR Zlib | [LICENSE-APACHE](texts/c71d239df91726fc.txt), [LICENSE-MIT](texts/d30047bca3b51663.txt), [LICENSE-ZLIB](texts/d201d14804d3bcd3.txt) |
| zune-inflate | 0.2.54 | crates.io | MIT OR Apache-2.0 OR Zlib | none in the package source; borrowed: [LICENSE-APACHE of serde 1.0.229](texts/62c7a1e35f564068.txt) for Apache-2.0, [LICENSE-MIT of serde 1.0.229](texts/23f18e03dc49df91.txt) for MIT |
| zune-jpeg | 0.5.15 | crates.io | MIT OR Apache-2.0 OR Zlib | [LICENSE-APACHE](texts/c71d239df91726fc.txt), [LICENSE-MIT](texts/d30047bca3b51663.txt), [LICENSE-ZLIB](texts/d201d14804d3bcd3.txt) |
