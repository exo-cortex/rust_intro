use derive_more::{Add, Mul};

use std::ops::{Add, Mul};

#[derive(Add, Mul, Debug)]
struct State {
    x: f32,
    y: f32,
    z: f32,
}

impl Default for State {
    fn default() -> Self {
        State {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}

fn multiply_by_number<T>(thing: T, number: f32) -> T
where
    // we require 3 traits from T:
    T: Mul<f32, Output = T> + Add<Output = T> + Default,
{
    // we can now multiply ANY type T with f32 if T has `Mul<f32, Output = T>`.
    (thing * number) + T::default()
}

fn main() {
    let state1 = State {
        x: 100.0,
        y: 321.0,
        z: 3.1415,
    };

    let state2 = multiply_by_number(state1, 0.1);

    println!("before multiplication {:?}", state1);
    println!("after multiplication {:?}", state2);
}
