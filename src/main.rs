pub mod operations;

use crate::operations::{add, divide, multiply, subtract};

fn main() {
    let numbers = operations::reusable::number::Numbers::new(10, 5);
    println!("Add: {}", add(&numbers));
    println!("Subtract: {}", subtract(&numbers));
    println!("Multiply: {}", multiply(&numbers));
    println!("Divide: {}", divide(&numbers));
}
