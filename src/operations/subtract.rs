use crate::operations::reusable::number::Numbers;

pub fn subtract(numbers: &Numbers) -> i32 {
    numbers.first - numbers.second
}