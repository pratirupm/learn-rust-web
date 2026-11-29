use todo_web::db;

async fn test_pool() -> (tempfile::TempDir, sqlx::SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::init(&dir.path().join("todos.db")).await.unwrap();
    (dir, pool)
}

#[tokio::test]
async fn create_and_list() {
    let (_dir, pool) = test_pool().await;

    db::create(&pool, "first").await.unwrap();
    db::create(&pool, "second").await.unwrap();

    let todos = db::all(&pool).await.unwrap();
    assert_eq!(todos.len(), 2);
    assert_eq!(todos[0].title, "second");
    assert!(!todos[0].done);
}

#[tokio::test]
async fn toggle_flips_done() {
    let (_dir, pool) = test_pool().await;
    db::create(&pool, "task").await.unwrap();

    let id = db::all(&pool).await.unwrap()[0].id;
    assert!(db::toggle(&pool, id).await.unwrap());
    assert!(db::all(&pool).await.unwrap()[0].done);
    assert!(db::toggle(&pool, id).await.unwrap());
    assert!(!db::all(&pool).await.unwrap()[0].done);
}
