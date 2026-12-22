// An async constructor's call yields a future, not the handle. Up to 0.8.1
// the shim boxed that future as the handle, and every later call read it
// as the handle type (undefined behaviour); the shim now boxes only a
// HandleType, so the build fails.

use std::sync::Mutex;

#[rulisp::handle]
pub struct Counter {
    n: Mutex<i64>,
}

#[rulisp::export]
impl Counter {
    #[rulisp(constructor)]
    pub async fn new() -> Self {
        Counter { n: Mutex::new(0) }
    }
}

fn main() {}
