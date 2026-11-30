#[test]
fn borrows_read_and_write() {
    let text = String::from("hello");
    assert_eq!(foundation_f04::length(&text), 5);

    let mut items = Vec::new();
    foundation_f04::push_item(&mut items, "milk");
    assert_eq!(items, vec!["milk".to_string()]);
}
