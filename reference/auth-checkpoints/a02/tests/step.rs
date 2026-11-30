#[test]
fn passwords_are_hashed_and_verified() {
    assert!(auth_a02::validate_password("short").is_err());
    let hash = auth_a02::hash_password("correct horse battery staple").unwrap();
    assert!(hash.starts_with("$argon2"));
    assert!(auth_a02::verify_password("correct horse battery staple", &hash));
    assert!(!auth_a02::verify_password("wrong password", &hash));
}
