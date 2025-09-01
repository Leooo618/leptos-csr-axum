use axum::extract::Path;
use axum::{Json, Router, extract::State, routing::post};
use common::{TodoCreateInput, TodoOutput, TodoSearchInput};
use sqlx::prelude::FromRow;
use sqlx::{Pool, Sqlite};

use crate::error::{R, bad_request};
use crate::utils;

pub fn router() -> Router<Pool<Sqlite>> {
    let router = Router::new()
        .route("/create", post(create_todo))
        .route("/list", post(find_todos_by_status))
        .route("/complete/{id}", post(complete_todo));

    Router::new().nest("/todo", router)
}

async fn create_todo(
    State(pool): State<Pool<Sqlite>>,
    Json(create_todo_input): Json<TodoCreateInput>,
) -> R<Json<TodoOutput>> {
    if create_todo_input.title.trim().is_empty() {
        return Err(bad_request("Todo title is empty"));
    }

    let todo: Todo = sqlx::query_as(
        "INSERT INTO todo (title, is_active, created_at) VALUES (?, ?, ?) RETURNING *",
    )
    .bind(&create_todo_input.title)
    .bind(0)
    .bind(utils::get_current_timestamp())
    .fetch_one(&pool)
    .await?;

    Ok(Json(todo.into()))
}

async fn find_todos_by_status(
    State(pool): State<Pool<Sqlite>>,
    Json(todo_search_input): Json<TodoSearchInput>,
) -> R<Json<Vec<TodoOutput>>> {
    let sql = match todo_search_input.is_active {
        1 => {
            "SELECT id, title, is_active, created_at, updated_at FROM todo 
            WHERE is_active = 1 ORDER BY created_at DESC"
        }
        0 => {
            "SELECT id, title, is_active, created_at, updated_at FROM todo 
            WHERE is_active = 0 ORDER BY created_at DESC"
        }
        _ => {
            "SELECT id, title, is_active, created_at, updated_at FROM todo 
            ORDER BY created_at DESC"
        }
    };

    let todos: Vec<Todo> = sqlx::query_as(sql).fetch_all(&pool).await?;
    let todos: Vec<TodoOutput> = todos.into_iter().map(|todo| todo.into()).collect();

    Ok(Json(todos.into()))
}

async fn complete_todo(
    State(pool): State<Pool<Sqlite>>,
    Path(id): Path<i64>,
) -> R<Json<TodoOutput>> {
    let todo: Todo =
        sqlx::query_as("UPDATE todo SET is_active = 1, updated_at = ? WHERE id = ? RETURNING *")
            .bind(utils::get_current_timestamp())
            .bind(id)
            .fetch_one(&pool)
            .await?;

    Ok(Json(todo.into()))
}

#[derive(Debug, Clone, FromRow)]
struct Todo {
    id: i64,
    title: String,
    is_active: bool,
    created_at: i64,
    updated_at: i64,
}

impl From<Todo> for TodoOutput {
    fn from(value: Todo) -> Self {
        Self {
            id: value.id,
            title: value.title,
            is_active: value.is_active,
            created_at: utils::format_timestamp(value.created_at),
            updated_at: utils::format_timestamp(value.updated_at),
        }
    }
}
