use frr_authz::{EffectDraft, StandingDelegation};

pub fn forge(draft: EffectDraft, grant: StandingDelegation) {
    let _ = EffectDraft { ..draft };
    let _ = StandingDelegation { ..grant };
}

fn main() {}
