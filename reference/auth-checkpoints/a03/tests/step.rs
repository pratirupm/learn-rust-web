#[test]
fn sessions_expire_and_are_not_stored_raw() {
    let mut sessions = auth_a03::Sessions::new();
    let token = sessions.create(7, 100, 60);
    assert!(!sessions.rows.contains_key(&token));
    assert_eq!(sessions.user(&token, 120), Some(7));
    assert_eq!(sessions.user(&token, 200), None);
}
