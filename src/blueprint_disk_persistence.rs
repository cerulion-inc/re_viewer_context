// CERULION FORK (CER-2270): a process-global switch an embedder sets once, before it builds
// its `re_viewer::App`, to keep every `StoreHub` off the on-disk blueprint files.
//
// Upstream installs a disk loader, saver and deleter in every non-test `StoreHub`, whatever
// `StartupOptions::persist_state` says, and keeps them in a private field. An embedder that
// shows several user accounts in one OS session (Cerulion Studio) must never hand one
// account's saved layout to the next, so it needs a seam to turn them off. A no-op (stock
// behaviour) until `set_blueprint_disk_persistence(false)` is called.

use std::sync::atomic::{AtomicBool, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(true);

/// Allow (`true`, the default) or forbid (`false`) every `StoreHub` built after this call to
/// load, save or delete blueprint files on disk. The validator is kept.
pub fn set_blueprint_disk_persistence(enabled: bool) {
    ENABLED.store(enabled, Ordering::SeqCst);
}

/// Whether `StoreHub`s built now may touch blueprint files on disk.
pub fn blueprint_disk_persistence() -> bool {
    ENABLED.load(Ordering::SeqCst)
}

pub(crate) fn gate(
    persistence: crate::store_hub::BlueprintPersistence,
) -> crate::store_hub::BlueprintPersistence {
    if blueprint_disk_persistence() {
        return persistence;
    }
    crate::store_hub::BlueprintPersistence {
        loader: None,
        saver: None,
        validator: persistence.validator,
        deleter: None,
    }
}
