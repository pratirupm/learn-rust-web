use todo_web::domain::validate_title;

#[test]
fn title_is_trimmed() {
    assert_eq!(validate_title("  buy milk  ").unwrap(), "buy milk");
}

#[test]
fn empty_title_is_rejected() {
    assert_eq!(validate_title("   ").unwrap_err(), "Task cannot be empty.");
}

#[test]
fn too_long_title_is_rejected() {
    let long = "x".repeat(201);
    assert!(validate_title(&long).unwrap_err().contains("too long"));
}
