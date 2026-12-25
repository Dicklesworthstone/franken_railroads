use frr_authz::{Digest, RouteRef, VerifiedReleaseStatus};

pub fn forge(draft: Digest, route: RouteRef, release: Digest, receipt: Digest) {
    let _ = VerifiedReleaseStatus {
        draft,
        route,
        release,
        receipt,
    };
}

fn main() {}
