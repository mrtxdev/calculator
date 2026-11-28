pub struct Numbers {
    pub first: i32,
    pub second: i32,
}

impl Numbers {
    pub fn new(first: i32, second: i32) -> Self {
        Numbers {
            first,
            second,
        }
    }
}