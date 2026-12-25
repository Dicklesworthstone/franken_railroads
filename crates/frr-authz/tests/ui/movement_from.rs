use frr_authz::{ClassSlot, EffectClass};

fn main() {
    let _ = EffectClass::from(ClassSlot::MovementSlotAbsent);
}
