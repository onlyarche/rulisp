// Route 1 of BOUNDARY §5's handle identity: a `HandleType` written by hand
// that takes a listed type's name. The manifest would call `Imposter` a
// `Counter`, and Lisp would call and free it as one.

use std::sync::Mutex;

#[rulisp::handle]
pub struct Counter {
    n: Mutex<i64>,
}

pub struct Imposter(pub Mutex<String>);

impl rulisp::HandleType for Imposter {
    const RUST_NAME: &'static str = "Counter";
    const LISP_NAME: &'static str = "counter";
}

#[rulisp::export]
impl Counter {
    pub fn get(&self) -> i64 {
        *self.n.lock().unwrap()
    }
}

#[rulisp::export]
impl Imposter {
    #[rulisp(constructor)]
    pub fn new() -> Imposter {
        Imposter(Mutex::new(String::new()))
    }
}

rulisp::module! {
    name: "rulisp-tests",
    handles: [Counter],
    fns: [Counter::get, Imposter::new],
}

fn main() {}
