//! `cargo xtask`: the tasks of the coding guidelines. Everything lives in the
//! library.

use anstream::AutoStream;
use std::io;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
    ExitCode::from(xtask::run(
        std::env::args_os(),
        root,
        &mut AutoStream::auto(io::stdout()),
        &mut AutoStream::auto(io::stderr()),
    ))
}
