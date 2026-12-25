use frr_authz::{ClassSlot, EffectDraft};

pub fn reclassify(mut draft: EffectDraft) -> EffectDraft {
    draft.class = ClassSlot::MovementSlotAbsent;
    draft
}

fn main() {}
