// Refused at load before 0.9.0 ("duplicate handle lisp name").

#[rulisp::handle]
pub struct Counter {
    n: i64,
}

rulisp::module! {
    name: "rulisp-tests",
    handles: [Counter, Counter],
    fns: [],
}

fn main() {}
