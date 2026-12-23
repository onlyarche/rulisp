// A handle type that `handles:` leaves out was refused at load ("unknown
// handle type"); since 0.9.0 it does not compile. `&self` is a handle
// position like the others.

#[rulisp::handle]
pub struct Counter {
    n: i64,
}

#[rulisp::export]
impl Counter {
    pub fn get(&self) -> i64 {
        self.n
    }
}

rulisp::module! {
    name: "rulisp-tests",
    handles: [],
    fns: [Counter::get],
}

fn main() {}
