//! Fragment specifiers decide *what kind* of syntax a `$var` captures:
//!
//! | specifier  | matches                         |
//! |------------|---------------------------------|
//! | `expr`     | an expression: `1 + 2`, `f(x)`  |
//! | `ident`    | an identifier: `foo`, `Led`     |
//! | `ty`       | a type: `u32`, `Vec<u8>`        |
//! | `literal`  | a literal: `42`, `"hi"`         |
//! | `tt`       | any single token tree           |
//! | `block`, `pat`, `path`, `stmt`, `item`, `vis`, `lifetime`, `meta` ...

/// `ident` lets a macro *name* things — here it generates whole functions.
macro_rules! make_getter {
    ($name:ident, $ty:ty, $value:expr) => {
        fn $name() -> $ty {
            $value
        }
    };
}

make_getter!(answer, u32, 42);
make_getter!(greeting, &'static str, "moin");

/// `stringify!` turns tokens into a string literal — handy for debug output.
macro_rules! show {
    ($e:expr) => {
        println!("{} = {:?}", stringify!($e), $e)
    };
}

/// Hygiene: the `x` inside the macro is a *different* `x` from the caller's,
/// even though they are spelled the same.
macro_rules! hygienic {
    ($e:expr) => {{
        let x = 100;
        $e + x
    }};
}

pub fn demo() {
    println!("answer() = {}", answer());
    println!("greeting() = {}", greeting());

    show!(1 + 2 * 3);
    show!(answer() / 2);

    let x = 1;
    // Expands to `{ let x = 100; x + x }` — but the caller's `x` stays 1.
    println!("hygienic!(x) = {}", hygienic!(x));
}
