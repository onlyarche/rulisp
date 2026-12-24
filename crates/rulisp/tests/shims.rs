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

/// Parameters named like a local of the shim, as it is (`__frame`) or was
/// up to 0.8.2 (`out`, `x_ptr`), and like the fn itself.
#[rulisp::export]
fn out(out: i64, x: &str, x_ptr: i64, __frame: i64) -> Option<i64> {
    Some(out + x_ptr + __frame + x.len() as i64)
}

/// Raw identifiers lose the `r#` in every name derived from them.
#[allow(non_camel_case_types)]
#[rulisp::handle]
struct r#struct;

#[rulisp::export]
impl r#struct {
    #[rulisp(name = "kind?")]
    fn r#type(&self, r#in: i64) -> i64 {
        r#in
    }
}

#[rulisp::export(name = "my-match")]
fn r#match() {}

#[allow(non_camel_case_types)]
#[derive(Debug)]
struct r#enum;

impl std::fmt::Display for r#enum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("enum")
    }
}

#[rulisp::export]
fn fails() -> Result<(), r#enum> {
    Err(r#enum)
}

#[test]
fn parameter_and_raw_names_do_not_reach_the_shim() {
    let (mut some, mut n) = (0u8, 0i64);
    let h = rulisp::runtime::handle_new(r#struct);
    // SAFETY: as above.
    unsafe {
        assert_eq!(rulisp_rulisp_out(1, "abc".as_ptr(), 3, 10, 100, &mut some, &mut n), 0);
        assert_eq!((some, n), (1, 114));
        assert_eq!(rulisp_rulisp_struct_type(h, 5, &mut n), 0);
        assert_eq!(n, 5);
        rulisp_rulisp_struct_free(h);
        assert_eq!(rulisp_rulisp_match(), 0);
    }
    let method = r#struct::__RULISP_META_TYPE.meta();
    assert_eq!((method.rust_name, method.lisp_name), ("struct::type", "kind?"));
    assert_eq!(method.params[1].name, "in");
    let free = __RULISP_META_MATCH.meta();
    assert_eq!((free.rust_name, free.lisp_name), ("match", "my-match"));
    assert_eq!(__RULISP_META_FAILS.meta().error, Some("enum"));
}
