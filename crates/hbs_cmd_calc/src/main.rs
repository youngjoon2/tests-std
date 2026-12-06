//! `hbs-cmd-calc.exe`: the program of the product pack `calc` (ADR 0059 3, package CALC-N2).
//!
//! It answers bundle D on its stdin and stdout (`hbs_wire.md` 32 and its section "P2-C") for the
//! twelve computed code commands of `packs/calc/pack.toml`, whose contract is `hbs_catalog.md`,
//! "계산 코드 명령 팩 `calc`". It computes from the arguments of each call alone: it reaches no
//! device, opens no file and no network, reads no environment variable and takes no argument of
//! its own. It ends by itself when its stdin ends (exit code 0), or with exit code 1 when its
//! connection breaks.

mod calc;
mod number;
mod pattern;
mod serve;
mod text;

fn main() -> std::process::ExitCode {
    serve::run()
}
