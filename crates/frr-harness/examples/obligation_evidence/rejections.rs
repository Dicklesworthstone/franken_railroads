//! The seven isolated PO-DET-8 replay controls. The resolver integration
//! test runs the same expectations against independently assembled receipts.
//! This table is deliberately outside the verifier that produces the errors.
const MIDPOINT: &str = "inactive, invalid or surviving mutant mut-dr-13-midpoint";
pub(super) const REJECTIONS: [(&str, &str); 7] = [
    ("survived", MIDPOINT),
    ("inactive", MIDPOINT),
    ("swapped", MIDPOINT),
    ("miscount", "selection, outcomes or counts differ (n=11)"),
    ("wrong-po", "wrong PO or scope"),
    (
        "edited-output",
        "invalid selection or incomplete run for typed_eq",
    ),
    ("second", "wrong PO or scope"),
];
