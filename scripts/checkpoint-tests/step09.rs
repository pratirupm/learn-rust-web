use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::Response;
use http_body_util::BodyExt;
use tower::ServiceExt;

async fn test_app() -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    let pool = todo_web::db::init(&dir.path().join("todos.db"))
        .await
        .unwrap();
    (dir, todo_web::app(pool))
}

async fn body_text(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

async fn post_title(app: &Router, title: &str) -> Response {
    app.clone()
        .oneshot(
            Request::post("/todos")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from(format!("title={}", title.replace(' ', "+"))))
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn get_text(app: &Router, path: &str) -> String {
    let response = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    body_text(response).await
}

#[tokio::test]
async fn filters_and_edit_work() {
    let (_dir, app) = test_app().await;
    post_title(&app, "alpha-task").await;
    post_title(&app, "beta-task").await;
    app.clone()
        .oneshot(
            Request::post("/todos/1/toggle")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let active = get_text(&app, "/?filter=active").await;
    assert!(active.contains("beta-task"));
    assert!(!active.contains("alpha-task"));

    let done = get_text(&app, "/?filter=done").await;
    assert!(done.contains("alpha-task"));
    assert!(!done.contains("beta-task"));

    let invalid = app
        .clone()
        .oneshot(Request::get("/?filter=lol").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);

    let page = get_text(&app, "/todos/1/edit").await;
    assert!(page.contains("value=\"alpha-task\""));

    let response = app
        .clone()
        .oneshot(
            Request::post("/todos/1")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from("title=new+title"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert!(get_text(&app, "/").await.contains("new title"));

    let missing = app
        .oneshot(Request::get("/todos/999/edit").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}
