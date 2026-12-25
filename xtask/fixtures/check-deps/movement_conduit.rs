// Planted types for the isolated check-deps release crate only. This crate
// intentionally lacks the production decoder and closed EffectClass.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClassSlot {
    Advice,
    MovementSlotAbsent,
}
use ClassSlot::MovementSlotAbsent as Dispatch;
pub struct EffectDraft(pub ClassSlot);
type DraftAlias = EffectDraft;
pub const SLOTS: [ClassSlot; 8] = [Dispatch; 8];

pub fn release_movement() -> EffectDraft {
    let selected = ClassSlot::MovementSlotAbsent;
    EffectDraft(selected)
}

pub struct Channel;
impl Channel {
    pub fn renamed(&self) -> DraftAlias {
        EffectDraft(Dispatch)
    }
    pub fn indexed(&self) -> Result<EffectDraft, u16> {
        Ok(EffectDraft(SLOTS[6]))
    }
}

pub trait Intake {
    fn draft(&self, slot: ClassSlot);
    fn via_method(&self) {
        self.draft(ClassSlot::MovementSlotAbsent);
    }
}

// These are controls. The scanner must not report them with the plants.
pub fn advice() -> ClassSlot {
    Dispatch
}
pub fn checked(slot: ClassSlot) -> Result<EffectDraft, u16> {
    if slot == ClassSlot::MovementSlotAbsent {
        return Err(307);
    }
    Ok(EffectDraft(slot))
}
pub fn distinctly_typed(slot: ClassSlot) -> Option<EffectDraft> {
    match slot {
        ClassSlot::MovementSlotAbsent => None,
        ClassSlot::Advice => Some(EffectDraft(slot)),
    }
}
pub fn documentation() -> &'static str {
    // EffectDraft(ClassSlot::MovementSlotAbsent)
    r#"EffectDraft(SLOTS[6])"#
}
