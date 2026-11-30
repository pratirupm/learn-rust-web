#[test]
fn csrf_needs_a_matching_cookie() {
    assert!(auth_a06::csrf_ok(Some("abc"), "abc"));
    assert!(!auth_a06::csrf_ok(Some("abc"), "abd"));
    assert!(!auth_a06::csrf_ok(None, "abc"));
}
