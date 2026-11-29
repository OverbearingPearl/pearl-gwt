// The macro's refusals, as the compiler prints them. Each message is what a
// person reads when a story is written wrong, so it is a promise: if a
// message moves, the change shows up here rather than in a stranger's build.

#[test]
fn names_its_refusals() {
    let refusals = trybuild::TestCases::new();
    refusals.compile_fail("tests/refusals/*.rs");
}
