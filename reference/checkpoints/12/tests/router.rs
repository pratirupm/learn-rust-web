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

#[tokio::test]
async fn health_returns_ok() {
    let (_dir, app) = test_app().await;

    let response = app
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response).await, "ok");
}

#[tokio::test]
async fn index_renders_empty_state() {
    let (_dir, app) = test_app().await;

    let response = app
        .oneshot(Request::get("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_text(response).await;
    assert!(body.contains("Nothing here yet."));
    assert!(body.contains("action=\"/todos\""));
}

#[tokio::test]
async fn create_redirects_and_lists_task() {
    let (_dir, app) = test_app().await;

    let response = app
        .clone()
        .oneshot(
            Request::post("/todos")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from("title=learn+rust"))
                .unwrap(),
        )
        .await
        .unwrap();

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

    let response = app
        .oneshot(
            Request::post("/todos")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from("title=+++"))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body_text(response).await.contains("Task cannot be empty."));
}

async fn post_title(app: &Router, title: &str) -> Response {
    app.clone()
        .oneshot(
            Request::post("/todos")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from(format!("title={}", urlencode(title))))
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

fn urlencode(value: &str) -> String {
    value.replace(' ', "+")
}

#[tokio::test]
async fn toggle_and_delete_change_the_list() {
    let (_dir, app) = test_app().await;
    post_title(&app, "toggle me").await;

    let response = app
        .clone()
        .oneshot(
            Request::post("/todos/1/toggle")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert!(get_text(&app, "/").await.contains("<del>toggle me</del>"));

    let response = app
        .clone()
        .oneshot(
            Request::post("/todos/1/delete")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert!(!get_text(&app, "/").await.contains("toggle me"));

    let response = app
        .oneshot(
            Request::post("/todos/999/delete")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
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

#[tokio::test]
async fn unknown_routes_are_404_and_wrong_methods_are_405() {
    let (_dir, app) = test_app().await;

    let response = app
        .clone()
        .oneshot(Request::get("/missing").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert!(body_text(response).await.contains("not found"));

    let response = app
        .oneshot(Request::get("/todos").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}
