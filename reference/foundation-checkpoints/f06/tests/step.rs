#[test]
fn titles_are_validated() {
    assert_eq!(foundation_f06::validate_title("  milk  ").unwrap(), "milk");
    assert_eq!(
        foundation_f06::validate_title("   ").unwrap_err(),
        "Task cannot be empty."
    );
    assert!(foundation_f06::validate_title(&"x".repeat(201)).is_err());
}
