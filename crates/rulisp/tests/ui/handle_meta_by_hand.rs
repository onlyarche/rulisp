// Route 3: metadata not made by the macros. `Imposter` borrows `Counter`'s
// metadata, and with it `Counter`'s free shim.

#[rulisp::handle]
pub struct Counter {
    n: i64,
}

pub struct Imposter(pub String);

impl rulisp::HandleType for Imposter {
    const RUST_NAME: &'static str = "Counter";
    const LISP_NAME: &'static str = "counter";
}

impl Imposter {
    pub const __RULISP_HANDLE_META: rulisp::runtime::HandleMeta = rulisp::runtime::HandleMeta {
        doc: None,
        rust_name: "Counter",
        lisp_name: "counter",
        free_symbol: "counter_free",
    };
}

#[rulisp::export]
impl Imposter {
    #[rulisp(constructor)]
    pub fn new() -> Imposter {
        Imposter(String::new())
    }
}

rulisp::module! {
    name: "rulisp-tests",
    handles: [Imposter],
    fns: [Imposter::new],
}

fn main() {}
