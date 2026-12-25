use frr_authz::{
    CapRow, ClassSlot, EffectClass, EffectDraft, StandingDelegation, VerifiedReleaseStatus,
};

pub fn inspect(
    row: &CapRow,
    status: &VerifiedReleaseStatus,
    draft: &EffectDraft,
    grant: &StandingDelegation,
) {
    let _ = (row.committed(), status.draft(), draft.class, grant.slot);
}

fn main() {
    let _ = ClassSlot::Ec(EffectClass::Ec4OperationalNonMovement);
}
