// Both attribute macros dropped their arguments unread up to 0.8.2, so a
// name was ignored without a word. `name` on a fn or a method is the Lisp
// name; anything else is refused.

#[rulisp::handle(name = "bag")]
pub struct Named;

#[rulisp::handle]
pub struct Bag;

#[rulisp::export(nmae = "my-add")]
pub fn unknown_key() {}

#[rulisp::export(name = "has space")]
pub fn bad_name() {}

#[rulisp::export(name = "a", name = "b")]
pub fn two_names() {}

#[rulisp::export(name = "bag")]
impl Bag {
    pub fn a(&self) {}
}

#[rulisp::export]
impl Bag {
    #[rulisp(name = "a,b")]
    pub fn b(&self) {}
}

#[rulisp::export(name = "a`b")]
pub fn backquote() {}

#[rulisp::export]
impl Bag {
    #[rulisp()]
    pub fn empty(&self) {}
}

// the method's own spelling is #[rulisp(name = "…")]
#[rulisp::export]
impl Bag {
    #[rulisp::export(name = "bag-c")]
    pub fn c(&self) {}
}

fn main() {}
