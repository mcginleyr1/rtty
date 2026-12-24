# rtty-view

rtty's pane: a terminal on its pty (or a tutti session's pane), the GPUI view that draws it
(`PaneView`), and everything under them, config and color schemes included. The `rtty` app in
`src/` is built on it, and another GPUI app may depend on it to show terminals, marking a pane
whose program is another party's with `PaneView::mark_foreign`.

Its files are listed in [docs/internals.md](../docs/internals.md). The color schemes, the shell
integration scripts and the config template it builds in are at the repository's root, and its
version is the workspace's. An app outside this workspace needs the `[patch.crates-io]` of the root
`Cargo.toml` for itself ([patches/](../patches/README.md)).
