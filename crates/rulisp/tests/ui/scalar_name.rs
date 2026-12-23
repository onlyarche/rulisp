// A scalar is known by its name, like a handle: another type called `i64`
// or `u8` was exported as the primitive, and its shim wrote 4096 bytes into
// Lisp's eight or made an invalid enum value from Lisp's byte. The shims
// use the primitives, so each of these fails to compile.

pub mod my {
    #![allow(non_camel_case_types)]
    #[derive(Clone, Copy)]
    pub struct i64(pub [::core::primitive::u8; 4096]);
    #[derive(Clone, Copy)]
    #[repr(u8)]
    pub enum i8 {
        One = 1,
    }
    pub type u16 = ::core::primitive::u64;
}

#[rulisp::export]
pub fn result() -> my::i64 {
    my::i64([7; 4096])
}

#[rulisp::export]
pub fn option_result() -> Option<my::i64> {
    None
}

#[rulisp::export]
pub fn vec_result() -> Vec<my::i64> {
    Vec::new()
}

#[rulisp::export]
pub fn param(_x: my::i8) {}

#[rulisp::export]
pub fn option_param(_x: Option<my::i8>) {}

#[rulisp::export]
pub fn slice_param(_x: &[my::i64]) {}

#[rulisp::export]
pub fn callback_param(_f: rulisp::Callback<(my::u16,), ()>) {}

#[rulisp::export]
pub fn stored_param(_f: rulisp::StoredCallback<(my::u16,)>) {}

fn main() {}
