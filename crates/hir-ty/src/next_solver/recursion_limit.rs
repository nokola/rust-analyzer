//! How deep the trait solver goes before it says that a goal has no end.

use base_db::Crate;
use hir_def::nameres::crate_def_map;
use salsa::{Durability, Setter};

use crate::db::HirDatabase;

/// Less than rustc's 128, so that a build without optimizations has the stack for it.
const DEFAULT_LIMIT: usize = 50;

/// Whether the trait solver goes as deep as rustc does.
#[salsa::input(singleton, debug)]
struct RecursionLimitOfCrates {
    #[returns(copy)]
    enabled: bool,
}

/// With `enabled` the trait solver goes as deep in a crate as rustc does: to its
/// `#![recursion_limit = "..."]`, and to 128 without one. Otherwise it ends at 50.
///
/// Needed to run what rustc compiled: an iterator with 25 calls of `chain()` is deeper than 50.
/// Call it before the first question about types: answers from before stay as they are.
///
/// WARNING: in a build without optimizations 60 types in each other take more than the 2 MB of
/// stack that a thread has. With optimizations 256 KB are enough for a limit of 128.
pub fn set_recursion_limit_of_crates(db: &mut dyn HirDatabase, enabled: bool) {
    if let Some(setting) = RecursionLimitOfCrates::try_get(db) {
        if setting.enabled(db) != enabled {
            setting.set_enabled(db).with_durability(Durability::HIGH).to(enabled);
        }
    } else {
        _ = RecursionLimitOfCrates::builder(enabled).durability(Durability::HIGH).new(db);
    }
}

pub(super) fn recursion_limit(db: &dyn HirDatabase, krate: Option<Crate>) -> usize {
    match (RecursionLimitOfCrates::try_get(db), krate) {
        (Some(setting), Some(krate)) if setting.enabled(db) => limit_of_crate(db, krate),
        _ => DEFAULT_LIMIT,
    }
}

/// A query of its own: the answer stays the same when an edit changes the crate's items.
#[salsa::tracked(returns(copy))]
fn limit_of_crate(db: &dyn HirDatabase, krate: Crate) -> usize {
    crate_def_map(db, krate).recursion_limit() as usize
}
