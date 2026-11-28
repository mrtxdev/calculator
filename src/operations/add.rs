use crate::operations::reusable::number::Numbers;

pub fn add(numbers: &Numbers) -> i32 {
    numbers.first + numbers.second
}