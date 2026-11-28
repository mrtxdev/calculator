use crate::operations::reusable::number::Numbers;

pub fn divide(numbers: &Numbers) -> f64 {
    if numbers.second == 0 {
        panic!("Cannot divide by zero");
    }

    numbers.first as f64 / numbers.second as f64
}
