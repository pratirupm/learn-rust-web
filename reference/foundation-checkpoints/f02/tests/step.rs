#[test]
fn functions_return_values() {
    assert_eq!(foundation_f02::add(2, 3), 5);
    assert_eq!(foundation_f02::classify(0), "zero");
    assert_eq!(foundation_f02::classify(-1), "negative");
}
