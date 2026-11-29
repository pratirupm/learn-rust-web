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

async fn post_form(app: &Router, body: &str) -> Response {
    app.clone()
        .oneshot(
            Request::post("/todos")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap()
}

#[tokio::test]
async fn create_redirects_and_lists_task() {
    let (_dir, app) = test_app().await;

    let response = post_form(&app, "title=learn+rust").await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(response.headers().get("location").unwrap(), "/");

    let response = app
        .oneshot(Request::get("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert!(body_text(response).await.contains("learn rust"));
}

#[tokio::test]
async fn invalid_title_re_renders_with_422() {
    let (_dir, app) = test_app().await;

    let response = post_form(&app, "title=+++").await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body_text(response).await.contains("Task cannot be empty."));
}
