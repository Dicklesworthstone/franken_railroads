use frr_authz::{CapRow, Money};

pub fn forgive(row: &mut CapRow, amount: Money) {
    row.committed = amount;
}

fn main() {}
