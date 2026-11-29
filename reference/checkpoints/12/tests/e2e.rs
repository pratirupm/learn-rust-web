use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::{Client, Response, StatusCode};
use tempfile::TempDir;
use tokio::task::JoinHandle;

struct TestApp {
    addr: SocketAddr,
    client: Client,
    handle: JoinHandle<()>,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("http://{}{}", self.addr, path)
    }

    async fn get(&self, path: &str) -> Response {
        self.client.get(self.url(path)).send().await.unwrap()
    }

    async fn get_text(&self, path: &str) -> String {
        self.get(path).await.text().await.unwrap()
    }

    async fn post_form(&self, path: &str, title: &str) -> Response {
        self.client
            .post(self.url(path))
            .form(&[("title", title)])
            .send()
            .await
            .unwrap()
    }

    async fn post(&self, path: &str) -> Response {
        self.client.post(self.url(path)).send().await.unwrap()
    }
}

impl Drop for TestApp {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

fn temp_db() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("todos.db");
    (dir, path)
}

async fn spawn_app(db_path: PathBuf) -> TestApp {
    let pool = todo_web::db::init(&db_path).await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let handle = tokio::spawn(async move {
        axum::serve(listener, todo_web::app(pool)).await.unwrap();
    });

    let client = Client::builder().redirect(Policy::none()).build().unwrap();

    TestApp {
        addr,
        client,
        handle,
    }
}

fn location(response: &Response) -> &str {
    response
        .headers()
        .get(reqwest::header::LOCATION)
        .unwrap()
        .to_str()
        .unwrap()
}

#[tokio::test]
async fn health_returns_ok() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;

    let response = app.get("/health").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.text().await.unwrap(), "ok");
}

#[tokio::test]
async fn index_shows_empty_state_and_form() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;

    let response = app.get("/").await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.text().await.unwrap();
    assert!(body.contains("Nothing here yet."));
    assert!(body.contains("action=\"/todos\""));
    assert!(body.contains("@picocss/pico"));
}

#[tokio::test]
async fn create_redirects_then_lists_task() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;

    let response = app.post_form("/todos", "learn rust").await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&response), "/");

    let body = app.get_text("/").await;
    assert!(body.contains("learn rust"));
    assert!(body.contains("1 active"));
}

#[tokio::test]
async fn invalid_titles_are_rejected_with_422() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;

    let response = app.post_form("/todos", "   ").await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = response.text().await.unwrap();
    assert!(body.contains("Task cannot be empty."));

    let long = "x".repeat(201);
    let response = app.post_form("/todos", &long).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = response.text().await.unwrap();
    assert!(body.contains("Task is too long"));
    assert!(body.contains(&long));

    assert!(!app.get_text("/").await.contains(&long));
}

#[tokio::test]
async fn toggle_flips_done_state() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;
    app.post_form("/todos", "toggle me").await;

    let response = app.post("/todos/1/toggle").await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert!(app.get_text("/").await.contains("<del>toggle me</del>"));

    let response = app.post("/todos/1/toggle").await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert!(!app.get_text("/").await.contains("<del>toggle me</del>"));
}

#[tokio::test]
async fn delete_removes_task_and_missing_ids_are_404() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;
    app.post_form("/todos", "delete me").await;

    let response = app.post("/todos/1/delete").await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert!(!app.get_text("/").await.contains("delete me"));

    let response = app.post("/todos/999/delete").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn filters_return_matching_subsets() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;
    app.post_form("/todos", "alpha-task").await;
    app.post_form("/todos", "beta-task").await;
    app.post("/todos/1/toggle").await; // alpha-task is done

    let active = app.get_text("/?filter=active").await;
    assert!(active.contains("beta-task"));
    assert!(!active.contains("alpha-task"));

    let done = app.get_text("/?filter=done").await;
    assert!(done.contains("alpha-task"));
    assert!(!done.contains("beta-task"));

    let all = app.get_text("/?filter=all").await;
    assert!(all.contains("alpha-task"));
    assert!(all.contains("beta-task"));

    let invalid = app.get("/?filter=lol").await;
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn edit_form_prefills_and_update_persists() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;
    app.post_form("/todos", "old title").await;

    let page = app.get_text("/todos/1/edit").await;
    assert!(page.contains("value=\"old title\""));
    assert!(page.contains("action=\"/todos/1\""));

    let response = app.post_form("/todos/1", "new title").await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    let body = app.get_text("/").await;
    assert!(body.contains("new title"));
    assert!(!body.contains("old title"));

    let missing = app.get("/todos/999/edit").await;
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);

    let response = app.post_form("/todos/999", "nope").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn titles_are_html_escaped() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;
    let payload = "<script>alert(1)</script>";
    app.post_form("/todos", payload).await;

    let body = app.get_text("/").await;
    assert!(body.contains("&#60;script&#62;alert(1)&#60;/script&#62;"));
    assert!(!body.contains(payload));
}

#[tokio::test]
async fn data_survives_a_server_restart() {
    let (_dir, db) = temp_db();

    {
        let app = spawn_app(db.clone()).await;
        app.post_form("/todos", "persisted task").await;
    }

    tokio::time::sleep(Duration::from_millis(100)).await;

    let app = spawn_app(db).await;
    assert!(app.get_text("/").await.contains("persisted task"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_creates_lose_no_writes() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;

    let mut set = tokio::task::JoinSet::new();
    for i in 0..20 {
        let client = app.client.clone();
        let url = app.url("/todos");
        set.spawn(async move {
            client
                .post(url)
                .form(&[("title", format!("concurrent-{i}"))])
                .send()
                .await
                .unwrap()
                .status()
        });
    }

    while let Some(result) = set.join_next().await {
        assert_eq!(result.unwrap(), StatusCode::SEE_OTHER);
    }

    let body = app.get_text("/").await;
    for i in 0..20 {
        assert!(
            body.contains(&format!("concurrent-{i}")),
            "missing concurrent-{i}"
        );
    }
}

#[tokio::test]
async fn unknown_routes_are_404_and_wrong_methods_are_405() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;

    let response = app.get("/does-not-exist").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(response.text().await.unwrap(), "not found");
    assert_eq!(
        app.get("/todos").await.status(),
        StatusCode::METHOD_NOT_ALLOWED
    );
}
