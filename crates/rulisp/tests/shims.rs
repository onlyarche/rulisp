//! What a shim is, whatever the names around it mean.

#![forbid(private_interfaces)]

use std::ops::Deref;

/// A module whose `u8` is another type: the bool and Option flags are
/// still one byte.
mod shadowed {
    #[allow(non_camel_case_types, dead_code)]
    type u8 = u128;

    #[rulisp::export]
    pub fn flag(x: bool) -> bool {
        !x
    }

    #[rulisp::export]
    pub fn maybe(x: Option<i64>) -> Option<i64> {
        x
    }
}

#[test]
fn flags_are_one_byte() {
    let _: unsafe extern "C" fn(u8, *mut u8) -> i32 = shadowed::rulisp_rulisp_flag;
    let _: unsafe extern "C" fn(u8, i64, *mut u8, *mut i64) -> i32 =
        shadowed::rulisp_rulisp_maybe;
}

/// Private, and in an exported signature: no lint fires on the metadata.
#[rulisp::handle]
struct Name(String);

impl Deref for Name {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

#[rulisp::export]
impl Name {
    /// `str` has a `contains` too, and `this` was the shim's receiver.
    fn contains(&self, this: &str) -> bool {
        this == "never"
    }
}

#[test]
fn a_method_shim_calls_that_method() {
    let h = rulisp::runtime::handle_new(Name("abc".into()));
    let mut out = 9u8;
    // SAFETY: a live handle of the type, a readable buffer, a writable byte;
    // the handle is freed once.
    unsafe {
        assert_eq!(rulisp_rulisp_name_contains(h, "abc".as_ptr(), 3, &mut out), 0);
        rulisp_rulisp_name_free(h);
    }
    assert_eq!(out, 0);
}
