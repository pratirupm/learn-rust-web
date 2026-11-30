#[test]
fn accounts_need_unique_emails() {
    let mut store = auth_a01::Store::new();
    let id = store.create("ada@example.com", "hash").unwrap();
    assert_eq!(id, 1);
    assert!(store.create("ada@example.com", "other").is_err());
    assert_eq!(store.users.len(), 1);
}
