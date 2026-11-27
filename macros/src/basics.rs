//! The basics: a macro is a set of `pattern => expansion` arms, matched top to bottom.

/// The simplest macro: no arguments, expands to an expression.
macro_rules! hello {
    () => {
        println!("Hello from a macro!")
    };
}

/// Multiple arms: like a `match` on the tokens you pass in.
macro_rules! greet {
    () => {
        println!("Hello, stranger!")
    };
    ($name:expr) => {
        println!("Hello, {}!", $name)
    };
    ($greeting:literal, $name:expr) => {
        println!("{}, {}!", $greeting, $name)
    };
}

/// Repetition: `$( ... ),*` matches zero or more comma-separated items,
/// and the same `$( ... )*` in the expansion repeats once per match.
macro_rules! my_vec {
    ( $( $x:expr ),* $(,)? ) => {{
        let mut v = Vec::new();
        $( v.push($x); )*
        v
    }};
}

/// Recursion: peel off one argument, call yourself with the rest.
/// Something a regular function can't do — it takes any number of arguments.
macro_rules! max {
    ($x:expr) => { $x };
    ($x:expr, $( $rest:expr ),+) => {{
        let a = $x;
        let b = max!($( $rest ),+);
        if a > b { a } else { b }
    }};
}

/// Why macros aren't functions: `$x` is pasted as tokens, so a naive
/// expansion would evaluate it twice. Binding it to a local first avoids that.
macro_rules! square {
    ($x:expr) => {{
        let v = $x;
        v * v
    }};
}

pub fn demo() {
    hello!();

    greet!();
    greet!("Rustacean");
    greet!("Servus", "ESE Kongress");

    #[allow(clippy::vec_init_then_push)] // we re-implement vec![] on purpose
    let v = my_vec![1, 2, 3, 4,];
    println!("my_vec! -> {v:?}");

    println!("max!(3, 9, 4, 7) -> {}", max!(3, 9, 4, 7));

    let mut calls = 0;
    let mut next = || {
        calls += 1;
        3
    };
    println!("square!(next()) -> {}", square!(next()));
    println!("next() was called {calls} time(s)");
}
