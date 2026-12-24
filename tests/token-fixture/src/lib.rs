//! The exports whose signature uses a type token that the previous release's
//! loader does not know. `make compat` shows that loader each export alone
//! (tests/compat/new-tokens.lisp): it must refuse every one but those named
//! there, which need only the old vocabulary.

use std::sync::atomic::{AtomicU64, Ordering};

static LIVE_ITEMS: AtomicU64 = AtomicU64::new(0);

/// Items not dropped yet.
#[rulisp::export]
pub fn items_live() -> u64 {
    LIVE_ITEMS.load(Ordering::SeqCst)
}

/// The handle type of this crate's signatures.
#[rulisp::handle]
pub struct Item {
    id: u64,
}

impl Drop for Item {
    fn drop(&mut self) {
        LIVE_ITEMS.fetch_sub(1, Ordering::SeqCst);
    }
}

#[rulisp::export]
impl Item {
    #[rulisp(constructor)]
    pub fn new(id: u64) -> Item {
        LIVE_ITEMS.fetch_add(1, Ordering::SeqCst);
        Item { id }
    }

    pub fn id(&self) -> u64 {
        self.id
    }
}

rulisp::module! {
    name: "tokfix",
    handles: [Item],
    fns: [items_live, Item::new, Item::id],
}
