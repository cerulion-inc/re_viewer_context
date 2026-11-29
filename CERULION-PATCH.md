# CERULION fork of `re_viewer_context` 0.34.1 — CER-2270

This repository (`cerulion-inc/re_viewer_context`) is a **sparse crate fork** of
**upstream `re_viewer_context` 0.34.1** (from `rerun-io/rerun`, exactly as
published to crates.io) **plus one localized patch**: a switch that keeps
`StoreHub` off the on-disk blueprint files. It is pinned into the consumer
(`cerulion-studio`'s native shell) via `native/studio-shell/Cargo.toml`
`[patch.crates-io]` git rev, like the other Cerulion `re_*` forks.

The `upstream` branch holds the crates.io 0.34.1 tarball verbatim; `main` is
`upstream` plus the patch. See `README.md` for the branch model and the
`./import-upstream.sh` upgrade procedure.

## Why a fork

In `re_viewer` 0.34.1, `App::new` builds
`StoreHub::new(blueprint_loader(), ...)` for every `AppEnvironment` except
`Test`. `blueprint_loader()` installs a disk loader, saver and deleter
(`re_viewer/src/saving.rs`, a private module). `StartupOptions::persist_state`
only gates `App::save`; it does not gate the loader, which
`StoreHub::load_persisted_blueprints_for_app` calls for any application id that
has no active blueprint. `StoreHub.persistence` is private and `App` exposes no
`StoreHub` accessor, so an embedder cannot remove the loader. Using
`AppEnvironment::Test` is not an option: it also swaps in test `AppOptions`.

Threading a flag through `StoreHub::new` would need a `re_viewer` fork too
(`App::new` calls it). So the seam is a **process-global switch** in this crate.
Blast radius: **this one crate**.

## The patch (delta vs upstream 0.34.1)

Every deviation carries a `// CERULION FORK (CER-2270): ...` banner so a rebase
can find them.

| File | Change |
|---|---|
| `src/blueprint_disk_persistence.rs` | **New module.** An `AtomicBool` that defaults to `true`; `pub fn set_blueprint_disk_persistence(bool)`, `pub fn blueprint_disk_persistence() -> bool`, and `pub(crate) fn gate(BlueprintPersistence) -> BlueprintPersistence`, which returns the input unchanged while the switch is on, and otherwise the same value with `loader`, `saver` and `deleter` set to `None` (the `validator` is kept). That is the shape of upstream's own `noop_blueprint_loader`. |
| `src/lib.rs` | `mod blueprint_disk_persistence;` + `pub use` of the two public functions at the crate root. |
| `src/store_hub.rs` | **One line** in `StoreHub::new`: `persistence: crate::blueprint_disk_persistence::gate(persistence)`. |
| `tests/blueprint_disk_persistence.rs` | **New integration test** (own binary, because the switch is process-global). Unset: one disk load and one disk save, like upstream. Off: zero loads and zero saves, and the validator still runs. Back on: upstream behaviour again. |
| `Cargo.toml` | The `[[test]] name = "blueprint_disk_persistence"` entry (the crate sets `autotests = false`). No dependency change. |

### Seam semantics

- **No-op by default.** With the switch untouched, `gate` returns its input and
  `StoreHub` is byte-identical in behaviour to upstream.
- **Read at construction.** The switch is read in `StoreHub::new`. Set it before
  building the `re_viewer::App`; a hub built earlier keeps what it had.
- **No file is deleted.** Turning the switch off removes the deleter too: the
  embedder neither reads, writes nor removes another program's saved layouts in
  the shared `rerun` storage folder.

## `Cargo.toml` transformation — the `[[test]]` entry only

The crates.io-normalized `Cargo.toml` on `upstream` builds standalone, so `main`
keeps it **verbatim** except for the new `[[test]]` target. The `version` stays
`0.34.1` (lockstep with the re_* graph; required for the `[patch.crates-io]`
match).

## Exit condition

Drop this fork entirely (revert the consumer to the crates.io
`re_viewer_context` and prune the `[patch.crates-io]` rev) once the `re_*` graph
moves to an upstream release that lets an embedder turn off blueprint disk
loading. Verify with the consumer's `tests/blueprint_disk_isolation.rs` against
stock before dropping.
