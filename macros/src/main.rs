//! A tiny tour of declarative macros (`macro_rules!`).
//!
//! - `basics`    — matching, multiple arms, repetition, recursion
//! - `fragments` — fragment specifiers (`ident`, `ty`, `literal`, ...) and hygiene
//! - `codegen`   — macros that generate items: an embedded-style register with bitfields

mod basics;
mod codegen;
mod fragments;

fn main() {
    println!("=== basics ===");
    basics::demo();

    println!("\n=== fragments ===");
    fragments::demo();

    println!("\n=== codegen ===");
    codegen::demo();
}
