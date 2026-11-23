//! Test device for the product runtime. No alternate protocol server or device transport.
mod rig;

fn main() {
    match rig::run() {
        Ok(code) => std::process::exit(code),
        Err(detail) => {
            eprintln!("hbs-adapter-rig: {detail}");
            std::process::exit(74);
        }
    }
}
