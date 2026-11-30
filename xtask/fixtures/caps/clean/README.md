BD-0003.2 `check-caps` fixture workspace (clean control). Scanned statically, never compiled: the sources name
asupersync's `CapSet`, `Cx::restrict` and `open_child_region` without depending on it. `fixture-runtime` holds the
two registered constructor sites and region aliases; `fixture-model` is pure; `fixture-shell` is not pure and may
do I/O. The tests copy it and plant one change per case.
