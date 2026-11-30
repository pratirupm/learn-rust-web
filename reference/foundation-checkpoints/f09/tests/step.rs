#[tokio::test]
async fn async_functions_are_awaited() {
    assert_eq!(foundation_f09::add_later(2, 3).await, 5);
}
