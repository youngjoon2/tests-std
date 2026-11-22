//! `hbs-adapter-rig.exe`: the test-only executable of this package that runs the adapter
//! runtime in an adapter process for the crate's own tests (N plan OD-44 (a)). It is not part
//! of the product install layout. The contract row S3-C3a c writes it.

fn main() {
    eprintln!("{}", hbs_adapter::STAGE_DIAGNOSTIC);
    std::process::exit(2);
}
