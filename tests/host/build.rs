//! Turns crates/dualkem/src/lib.rt into Rust, by removing what only Rattle reads: the
//! attributes, the `ghost` lines and the contracts between a function's signature and its
//! body. The code itself is not touched, and anything unexpected left over fails to compile.
use std::{env, fs, path::Path};

fn main() {
    let source = "../../crates/dualkem/src/lib.rt";
    println!("cargo:rerun-if-changed={source}");
    let text = fs::read_to_string(source).unwrap();
    let mut out = String::new();
    for line in text.lines() {
        let t = line.trim_start();
        let removed = t.starts_with("#![") || t.starts_with("#[total]") || t.starts_with("//!") || t.starts_with("ghost {")
            || t.starts_with("ensures ") || t.starts_with("requires ");
        if removed && !t.starts_with("//!") && !t.starts_with('#') {
            // A contract must close on its own line, or removing the line would not be enough.
            assert_eq!(t.matches('{').count(), t.matches('}').count(), "split contract: {line}");
        }
        if !removed {
            out.push_str(line);
        }
        out.push('\n');
    }
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("dualkem.rs"), out).unwrap();
}
