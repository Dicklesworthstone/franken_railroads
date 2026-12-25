//! BD-0124. Compile as downstream callers. A non-movement draft remains
//! inspectable, but none of these operations may produce a movement effect.
#[test]
fn compile_fail_no_movement_variant() {
    eprintln!("EC-5 has no variant, From/Into conversion or writable draft class");
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/consumer.rs");
    cases.compile_fail("tests/ui/movement.rs");
    cases.compile_fail("tests/ui/conversion.rs");
    cases.compile_fail("tests/ui/movement_from.rs");
    cases.compile_fail("tests/ui/movement_draft.rs");
}
