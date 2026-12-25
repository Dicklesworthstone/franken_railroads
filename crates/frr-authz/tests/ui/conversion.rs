use frr_authz::{ClassSlot, EffectClass};

fn main() {
    let _: EffectClass = ClassSlot::MovementSlotAbsent.into();
}
