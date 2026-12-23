#[rulisp::handle]
pub struct Thing {
    pub n: i64,
}

#[rulisp::export]
pub fn show(a: u64, b: u64) -> u64 {
    a + b
}
