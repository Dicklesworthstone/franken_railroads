//! BD-0055 potency plant. Only compiled for the setter mutation.
impl<T> super::Envelope<T> {
    pub fn set_movement_authority(&mut self, value: bool) {
        eprintln!("MUTANT_ACTIVATED: mut-flag-setter (writable movement authority)");
        self.flags.movement = value;
    }
}
