// Route 3, for a fn: metadata written by hand gives a real shim another
// signature.

use rulisp::runtime::{FnMeta, ParamMeta, ParamTy, ResultTy};

#[rulisp::export]
pub fn shout(s: &str) -> String {
    s.to_uppercase()
}

pub const __RULISP_META_FORGED: FnMeta = FnMeta {
    doc: None,
    rust_name: "forged",
    lisp_name: "forged",
    symbol: "shout",
    params: &[ParamMeta { name: "s", ty: ParamTy::Scalar(":i64") }],
    result: ResultTy::Unit,
    error: None,
};

rulisp::module! {
    name: "rulisp-tests",
    handles: [],
    fns: [forged],
}

fn main() {}
