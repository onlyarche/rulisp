// The shim calls `<Client>::stop`, which is the inherent async fn and not
// the plain trait method that is exported: a `()` result is checked to be
// one, or the future would be dropped unpolled.

#[rulisp::handle]
pub struct Client;

impl Client {
    pub async fn stop(&self) {}
}

pub trait Blocking {
    fn stop(&self);
}

#[rulisp::export]
impl Blocking for Client {
    fn stop(&self) {}
}

fn main() {}
