#[test]
fn ownership_moves_and_borrows() {
    let text = String::from("Ada");
    assert_eq!(foundation_f03::take(text), 3);

    let text = String::from("Ada");
    assert_eq!(foundation_f03::borrow_len(&text), 3);
    assert_eq!(text, "Ada");
}
