// Route 2: another crate's handle type of the same name, in each position a
// signature can name one. The manifest knows a handle by its bare name, so
// only the types tell this crate's `WordBag` from the wordbag crate's.

#[rulisp::handle]
pub struct WordBag {
    n: i64,
}

#[rulisp::export]
impl WordBag {
    pub fn get(&self) -> i64 {
        self.n
    }

    #[rulisp(constructor)]
    pub fn plain() -> wordbag::WordBag {
        wordbag::WordBag::new()
    }

    #[rulisp(constructor, name = "make-fallible")]
    pub fn fallible() -> Result<wordbag::WordBag, rulisp::Error> {
        Ok(wordbag::WordBag::new())
    }

    pub fn method_param(&self, other: &wordbag::WordBag) -> u64 {
        other.len()
    }
}

#[rulisp::export]
pub fn free_param(n: i64, bag: &wordbag::WordBag) -> i64 {
    n + bag.len() as i64
}

rulisp::module! {
    name: "rulisp-tests",
    handles: [WordBag],
    fns: [
        WordBag::get, WordBag::plain, WordBag::fallible, WordBag::method_param,
        free_param,
    ],
}

fn main() {}
