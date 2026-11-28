use crate::operations::reusable::number::Numbers;

pub fn multiply(numbers: &Numbers) -> i32 {
    numbers.first * numbers.second
}