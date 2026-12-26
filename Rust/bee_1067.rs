use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let x: i32 = input.trim().parse().unwrap();

    for i in (1..=x).step_by(2) {
        if i % 2 != 0 {
            println!("{}", i)
        }
    }
}
