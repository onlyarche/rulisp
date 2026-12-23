// Route 4 between packages whose C prefix is one (`a-b` and `a_b`, two
// versions of a package): the listed metadata is the other crate's, and the
// symbol it names resolves to this crate's shim, `&str` read from two u64s.

#[rulisp::handle]
pub struct Thing {
    s: String,
}

#[rulisp::export]
pub fn show(s: &str) -> String {
    s.to_owned()
}

rulisp::module! {
    name: "rulisp-tests",
    handles: [same_prefix::Thing],
    fns: [same_prefix::show],
}

fn main() {}
