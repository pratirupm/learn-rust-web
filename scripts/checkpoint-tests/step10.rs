#[tokio::test]
async fn real_server_answers_health() {
    let dir = tempfile::tempdir().unwrap();
    let pool = todo_web::db::init(&dir.path().join("todos.db"))
        .await
        .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let handle = tokio::spawn(async move {
        axum::serve(listener, todo_web::app(pool)).await.unwrap();
    });

    let response = reqwest::get(format!("http://{addr}/health")).await.unwrap();
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    assert_eq!(response.text().await.unwrap(), "ok");

    handle.abort();
}
