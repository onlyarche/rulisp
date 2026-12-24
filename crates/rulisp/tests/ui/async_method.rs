// The same on a method, where the signature also has a type the vocabulary
// lacks: the async refusal comes first.

#[rulisp::handle]
pub struct Client;

#[rulisp::export]
impl Client {
    pub async fn send(&self, body: String) {}
}

fn main() {}
