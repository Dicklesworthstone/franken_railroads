BD-0003.5 `xtask deny` fixture workspace (clean control). The tests copy it, write the committed deny.toml
into the copy with only the advisory database pointed at a fixture snapshot, and plant one change per case.
`vendor/` holds non-member stand-ins named like real crates (asupersync 0.6.2/0.7.0/0.8.0 under the rider
licence, fastmcp-core, fs-ports, fs-system, a GPL crate and two versions of `dupx`); `advisory-db/` is the
fixture advisory database's base content.
