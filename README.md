# `re_viewer_context` — Cerulion sparse fork

A **sparse crate fork** of
[`re_viewer_context`](https://crates.io/crates/re_viewer_context) `0.34.1`
(from [`rerun-io/rerun`](https://github.com/rerun-io/rerun)) carrying **one
localized Cerulion patch**: a process-global switch that keeps every `StoreHub`
off the on-disk blueprint files. Tracked in Linear CER-2270. The full delta is in
[`CERULION-PATCH.md`](./CERULION-PATCH.md).

The switch is **off by default** (stock upstream behaviour). Until an embedder
calls `set_blueprint_disk_persistence(false)`, the crate behaves byte-for-byte
like upstream.

This is a *single-crate* fork (one crate at the repo root), not a fork of the
whole rerun monorepo. It is consumed by `cerulion-studio`'s native shell as a
`git` `[patch.crates-io]` pin — the same model as
[`cerulion-inc/re_ui`](https://github.com/cerulion-inc/re_ui),
[`cerulion-inc/re_viewport`](https://github.com/cerulion-inc/re_viewport),
[`cerulion-inc/re_view_time_series`](https://github.com/cerulion-inc/re_view_time_series),
[`cerulion-inc/re_renderer`](https://github.com/cerulion-inc/re_renderer) and
[`cerulion-inc/re_grpc_server`](https://github.com/cerulion-inc/re_grpc_server).

## What the patch fixes

`re_viewer::App::new` builds its `StoreHub` with a disk blueprint loader, saver
and deleter for every app that is not running as a test, whatever
`StartupOptions::persist_state` says, and keeps them in a private field. The
saver writes the active layout of each application id to
`<eframe storage dir "rerun">/blueprints/<app id>.rbl`; the loader reads that
file back for the next recording with the same application id.

Cerulion Studio shows several user accounts, one after the other, in one OS
session. A layout saved in account A's session (its views are named after A's
topics) was loaded for account B after A signed out, and after a restart.
`persist_state = false` stops the writes, but not the reads of a file that is
already on disk. The embedder has no public seam to remove the loader, so this
fork adds one.

## Branch model

| Branch | Contents |
|---|---|
| `upstream` | The crates.io `re_viewer_context` 0.34.1 tarball **verbatim** at repo root (packaging artifacts `.cargo_vcs_info.json` / `Cargo.toml.orig` stripped, `/target` ignored). Tagged `upstream/0.34.1`. |
| `main` | `upstream` + the Cerulion patch. This is the branch consumers pin (tagged `pin/cerulion-studio`). |

Keeping the pristine upstream tree on its own branch makes the Cerulion delta a
reviewable `git diff upstream..main` and makes version bumps a clean merge.

## Testing

```sh
cargo test --test blueprint_disk_persistence
```

## Upgrading to a new upstream release

```sh
# 1. Refresh the upstream branch to the new crates.io tarball + tag it.
./import-upstream.sh 0.35.0

# 2. Bring the patch forward onto main (resolve any conflicts in the Rust).
git checkout main
git merge upstream

# 3. Rebuild + retest the Studio shell, then update the pinned rev in the
#    consumer's Cargo.toml [patch.crates-io].
```

The version stays lockstep with the rest of the re_* graph
(`cargo tree | grep re_`).

## Exit condition

Drop this fork once an upstream release lets an embedder turn off blueprint
disk persistence (for example, a `StoreHub` that honours `persist_state` for
loads, or a public persistence setter) — see `CERULION-PATCH.md`.

## License

Same as upstream rerun: dual-licensed under [MIT](./LICENSE-MIT) or
[Apache-2.0](./LICENSE-APACHE), at your option.
