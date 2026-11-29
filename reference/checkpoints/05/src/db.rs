use std::path::Path;
use std::time::Duration;

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};

use crate::domain::Todo;

pub async fn init(path: &Path) -> anyhow::Result<SqlitePool> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS todos (
            id    INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            done  INTEGER NOT NULL DEFAULT 0
        )",
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}

pub async fn all(pool: &SqlitePool) -> sqlx::Result<Vec<Todo>> {
    sqlx::query_as::<_, Todo>("SELECT id, title, done FROM todos ORDER BY id DESC")
        .fetch_all(pool)
        .await
}

pub async fn get(pool: &SqlitePool, id: i64) -> sqlx::Result<Option<Todo>> {
    sqlx::query_as::<_, Todo>("SELECT id, title, done FROM todos WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn create(pool: &SqlitePool, title: &str) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO todos (title, done) VALUES (?, 0)")
        .bind(title)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn toggle(pool: &SqlitePool, id: i64) -> sqlx::Result<bool> {
    let result = sqlx::query("UPDATE todos SET done = 1 - done WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn update_title(pool: &SqlitePool, id: i64, title: &str) -> sqlx::Result<bool> {
    let result = sqlx::query("UPDATE todos SET title = ? WHERE id = ?")
        .bind(title)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn delete(pool: &SqlitePool, id: i64) -> sqlx::Result<bool> {
    let result = sqlx::query("DELETE FROM todos WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn test_pool() -> (tempfile::TempDir, SqlitePool) {
        let dir = tempfile::tempdir().unwrap();
        let pool = init(&dir.path().join("todos.db")).await.unwrap();
        (dir, pool)
    }

    #[tokio::test]
    async fn create_and_list() {
        let (_dir, pool) = test_pool().await;

        create(&pool, "first").await.unwrap();
        create(&pool, "second").await.unwrap();

        let todos = all(&pool).await.unwrap();
        assert_eq!(todos.len(), 2);
        assert_eq!(todos[0].title, "second");
        assert!(!todos[0].done);
    }

    #[tokio::test]
    async fn toggle_flips_done() {
        let (_dir, pool) = test_pool().await;
        create(&pool, "task").await.unwrap();

        let id = all(&pool).await.unwrap()[0].id;
        assert!(toggle(&pool, id).await.unwrap());
        assert!(all(&pool).await.unwrap()[0].done);
        assert!(toggle(&pool, id).await.unwrap());
        assert!(!all(&pool).await.unwrap()[0].done);
    }

    #[tokio::test]
    async fn update_and_delete() {
        let (_dir, pool) = test_pool().await;
        create(&pool, "old").await.unwrap();

        let id = all(&pool).await.unwrap()[0].id;
        assert!(update_title(&pool, id, "new").await.unwrap());
        assert_eq!(all(&pool).await.unwrap()[0].title, "new");

        assert!(delete(&pool, id).await.unwrap());
        assert!(all(&pool).await.unwrap().is_empty());
        assert!(!delete(&pool, id).await.unwrap());
    }

    #[tokio::test]
    async fn survives_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("todos.db");

        let pool = init(&path).await.unwrap();
        create(&pool, "kept").await.unwrap();
        pool.close().await;

        let pool = init(&path).await.unwrap();
        let todos = all(&pool).await.unwrap();
        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].title, "kept");
    }
}
