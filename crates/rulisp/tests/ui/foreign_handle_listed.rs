// Route 4: another crate's metadata listed here. Its symbols carry that
// crate's prefix and are looked up under this one's, where an export of
// the same name answers with its own type.

rulisp::module! {
    name: "rulisp-tests",
    handles: [wordbag::WordBag],
    fns: [],
}

fn main() {}
