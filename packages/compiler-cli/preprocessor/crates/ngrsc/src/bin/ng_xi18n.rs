//! Standalone native Rust `ng-xi18n` CLI binary.

#![forbid(unsafe_code)]

use std::process;

fn main() {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let args = match ngrsc_lib::extract_i18n::parse_args(&raw_args) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("Error: {e}");
            eprintln!("{}", ngrsc_lib::extract_i18n::USAGE);
            process::exit(1);
        }
    };
    if args.help {
        println!("{}", ngrsc_lib::extract_i18n::USAGE);
        return;
    }
    if args.version {
        println!("ng-xi18n {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if let Err(e) = ngrsc_lib::extract_i18n::run(args) {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}
