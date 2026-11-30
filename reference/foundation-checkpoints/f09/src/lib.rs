use std::time::Duration;

pub async fn add_later(left: i64, right: i64) -> i64 {
    tokio::time::sleep(Duration::from_millis(10)).await;
    left + right
}
