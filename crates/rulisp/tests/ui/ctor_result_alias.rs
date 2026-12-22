// A constructor's value is boxed as the handle type its signature names.
// Behind a `Result` alias that swaps its parameters the two differed: the
// manifest named `B` while the shim boxed an `A`, which Lisp then called
// and freed as a `B`. The value is bound to the declared type, so the
// build fails.

use std::fmt;
use std::sync::Mutex;

type Result<X, Y> = std::result::Result<Y, X>;

#[rulisp::handle]
pub struct A {
    n: Mutex<i64>,
}

#[rulisp::handle]
pub struct B {
    s: Mutex<String>,
}

impl fmt::Display for B {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.s.lock().unwrap())
    }
}

#[rulisp::export]
impl A {
    #[rulisp(constructor)]
    pub fn new() -> Result<B, A> {
        Ok(A { n: Mutex::new(7) })
    }
}

fn main() {}
