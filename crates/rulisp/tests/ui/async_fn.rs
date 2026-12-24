// An async fn's call only makes a future. With a `()` result the shim
// dropped it unpolled: up to 0.8.2 this compiled, and a call returned NIL
// without running the body. A dump hook is an export like this one.

#[rulisp::export]
pub async fn shutdown_all() {}

fn main() {}
