//! The files that `include_bytes!` names.

use std::path::PathBuf;

use hir_def::{ExpressionStoreOwnerId, expr_store::ExpressionStore, hir::ExprId};
use hir_expand::{MacroCallId, builtin::include_bytes_path};
use salsa::Setter;

use crate::db::HirDatabase;

#[salsa::input(singleton, debug)]
struct IncludedFiles {
    /// How often `read_included_files` was called.
    #[returns(copy)]
    round: u32,
}

/// `include_bytes!("a.bin")` gets a type with the length of that file, and a constant can read it.
/// Without this call its type is `&[u8; _]`.
///
/// Needed for the layout of `Aligned([u8; _])` in `&Aligned(*include_bytes!("a.bin"))`.
///
/// Call it before the first question about types: answers from before stay as they are.
///
/// WARNING: nothing watches these files. Call it again when one has changed.
pub fn read_included_files(db: &mut dyn HirDatabase) {
    if let Some(files) = IncludedFiles::try_get(db) {
        let round = files.round(db) + 1;
        files.set_round(db).to(round);
    } else {
        _ = IncludedFiles::new(db, 0);
    }
}

/// How long the file is that the `include_bytes!` at `expr` names.
pub(crate) fn included_length(
    db: &dyn HirDatabase,
    owner: ExpressionStoreOwnerId,
    expr: ExprId,
) -> Option<u64> {
    IncludedFiles::try_get(db)?;
    length(db, call_at(db, owner, expr)?)
}

/// A query, so that after `read_included_files` only those bodies get new types that include a
/// file with another length.
#[salsa::tracked(returns(copy))]
fn length(db: &dyn HirDatabase, call: MacroCallId) -> Option<u64> {
    std::fs::metadata(path(db, call)?).ok().map(|file| file.len())
}

pub(crate) fn included_bytes(
    db: &dyn HirDatabase,
    owner: ExpressionStoreOwnerId,
    expr: ExprId,
) -> Option<Box<[u8]>> {
    IncludedFiles::try_get(db)?;
    std::fs::read(path(db, call_at(db, owner, expr)?)?).ok().map(Vec::into_boxed_slice)
}

fn call_at(
    db: &dyn HirDatabase,
    owner: ExpressionStoreOwnerId,
    expr: ExprId,
) -> Option<MacroCallId> {
    let (_, source_map) = ExpressionStore::with_source_map(db, owner);
    source_map.expr_syntax(expr).ok()?.file_id.macro_file()
}

fn path(db: &dyn HirDatabase, call: MacroCallId) -> Option<PathBuf> {
    // Whoever asks gets a new answer after the next `read_included_files`.
    IncludedFiles::get(db).round(db);
    include_bytes_path(db, call)
}
