use asupersync::cx::{CapSet, ChildRegionSpec, Cx};

/// Region masks at their §33.4 ceilings.
pub type SweepRegion = CapSet<true, true, false, false, false>;
pub type DaemonRegionCaps = asupersync::cx::CapSet<true, true, false, true, false>;

/// Registered site for SweepRegion.
pub fn open_sweep(cx: &Cx) -> Cx<CapSet<true, true, false, false, false>> {
    cx.restrict::<CapSet<true, true, false, false, false>>()
}

/// Registered site for DaemonRegion.
pub fn open_daemon_child(cx: &Cx, spec: ChildRegionSpec) {
    let _opening = cx.open_child_region(spec);
}

#[cfg(test)]
mod tests {
    // Test code is not scanned: a mask written here is not a construction site.
    fn wide(cx: &super::Cx) {
        let _ = cx.restrict::<super::CapSet<true, true, true, true, false>>();
    }
}
