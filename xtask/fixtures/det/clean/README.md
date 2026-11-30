BD-0003.1 `xtask check-det` fixture workspace (clean control). The tests copy it and plant one change per
case. Strict: `pure` (D0) and `offline` (D3, registered under [t2]); `helper` is a normal dependency of
`pure`, `clocky` only a dev-dependency, `shell` a non-strict dependent that may read the clock.
