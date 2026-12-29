use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, patch},
    Json, Router,
};
use http_error::HttpResult;
use uuid::Uuid;

use crate::modules::{
    auth::domain::auth_user::AuthUser,
    routes::AppState,
    tasks::handler::task::use_cases::{CreateTaskRequest, UpdateTaskRequest},
};

pub fn configure_routes() -> Router<AppState> {
    Router::new()
        .route("/task", get(list_tasks).post(create_task))
        .route("/task/{task_id}", patch(update_task).delete(delete_task))
}

async fn list_tasks(state: State<AppState>, auth_user: AuthUser) -> HttpResult<impl IntoResponse> {
    let tasks = state
        .tasks_state
        .task_handler
        .list_tasks(auth_user.tenant_id())
        .await?;

    Ok(Json(tasks))
}

async fn create_task(
    state: State<AppState>,
    auth_user: AuthUser,
    Json(request): Json<CreateTaskRequest>,
) -> HttpResult<impl IntoResponse> {
    let task = state
        .tasks_state
        .task_handler
        .create_task(auth_user.tenant_id(), auth_user.user_id(), request)
        .await?;

    Ok(Json(task))
}

async fn update_task(
    state: State<AppState>,
    auth_user: AuthUser,
    Path(task_id): Path<Uuid>,
    Json(request): Json<UpdateTaskRequest>,
) -> HttpResult<impl IntoResponse> {
    let task = state
        .tasks_state
        .task_handler
        .update_task(auth_user.tenant_id(), task_id, request)
        .await?;

    Ok(Json(task))
}

async fn delete_task(
    state: State<AppState>,
    auth_user: AuthUser,
    Path(task_id): Path<Uuid>,
) -> HttpResult<impl IntoResponse> {
    state
        .tasks_state
        .task_handler
        .delete_task(auth_user.tenant_id(), task_id)
        .await?;

    Ok(StatusCode::OK)
}
