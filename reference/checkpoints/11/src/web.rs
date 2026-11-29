use askama::Template;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Form, Router};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::db;
use crate::domain::{self, Counts, Filter, Todo};
use crate::error::{AppError, html};

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
}

pub fn router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/todos", post(create))
        .route("/todos/{id}/toggle", post(toggle))
        .route("/todos/{id}/delete", post(delete))
        .route("/todos/{id}/edit", get(edit_form))
        .route("/todos/{id}", post(update))
        .route("/health", get(health))
        .fallback(not_found)
        .with_state(AppState { pool })
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexPage {
    todos: Vec<Todo>,
    filter: String,
    counts: Counts,
    error: String,
    draft: String,
}

#[derive(Template)]
#[template(path = "edit.html")]
struct EditPage {
    todo: Todo,
    error: String,
    draft: String,
}

#[derive(Debug, Deserialize)]
struct IndexQuery {
    filter: Option<Filter>,
}

#[derive(Debug, Deserialize)]
struct TodoForm {
    title: String,
}

async fn health() -> &'static str {
    "ok"
}

async fn not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "not found")
}

async fn index(
    State(state): State<AppState>,
    Query(query): Query<IndexQuery>,
) -> Result<Response, AppError> {
    let filter = query.filter.unwrap_or_default();
    let page = index_page(&state.pool, filter, String::new(), String::new()).await?;
    Ok(html(&page)?.into_response())
}

async fn index_page(
    pool: &SqlitePool,
    filter: Filter,
    error: String,
    draft: String,
) -> Result<IndexPage, AppError> {
    let todos = db::all(pool).await?;
    let counts = domain::counts(&todos);
    let todos = domain::apply_filter(todos, filter);

    Ok(IndexPage {
        todos,
        filter: filter.as_str().to_string(),
        counts,
        error,
        draft,
    })
}

async fn create(
    State(state): State<AppState>,
    Form(form): Form<TodoForm>,
) -> Result<Response, AppError> {
    match domain::validate_title(&form.title) {
        Ok(title) => {
            db::create(&state.pool, &title).await?;
            Ok(Redirect::to("/").into_response())
        }
        Err(message) => {
            let page = index_page(&state.pool, Filter::All, message, form.title).await?;
            Ok((StatusCode::UNPROCESSABLE_ENTITY, html(&page)?).into_response())
        }
    }
}

async fn toggle(State(state): State<AppState>, Path(id): Path<i64>) -> Result<Response, AppError> {
    if db::toggle(&state.pool, id).await? {
        Ok(Redirect::to("/").into_response())
    } else {
        Err(AppError::NotFound)
    }
}

async fn delete(State(state): State<AppState>, Path(id): Path<i64>) -> Result<Response, AppError> {
    if db::delete(&state.pool, id).await? {
        Ok(Redirect::to("/").into_response())
    } else {
        Err(AppError::NotFound)
    }
}

async fn edit_form(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    let todo = db::get(&state.pool, id).await?.ok_or(AppError::NotFound)?;
    let draft = todo.title.clone();
    let page = EditPage {
        todo,
        error: String::new(),
        draft,
    };
    Ok(html(&page)?.into_response())
}

async fn update(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Form(form): Form<TodoForm>,
) -> Result<Response, AppError> {
    match domain::validate_title(&form.title) {
        Ok(title) => {
            if db::update_title(&state.pool, id, &title).await? {
                Ok(Redirect::to("/").into_response())
            } else {
                Err(AppError::NotFound)
            }
        }
        Err(message) => {
            let todo = db::get(&state.pool, id).await?.ok_or(AppError::NotFound)?;
            let page = EditPage {
                todo,
                error: message,
                draft: form.title,
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, html(&page)?).into_response())
        }
    }
}
