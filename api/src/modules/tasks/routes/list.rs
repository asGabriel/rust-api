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
    tasks::handler::list::use_cases::{CreateTaskListRequest, UpdateTaskListRequest},
};

pub fn configure_routes() -> Router<AppState> {
    Router::new()
        .route("/list", get(list_lists).post(create_list))
        .route("/list/{list_id}", patch(update_list).delete(delete_list))
}

async fn list_lists(state: State<AppState>, auth_user: AuthUser) -> HttpResult<impl IntoResponse> {
    let lists = state
        .tasks_state
        .list_handler
        .list_lists(auth_user.tenant_id())
        .await?;

    Ok(Json(lists))
}

async fn create_list(
    state: State<AppState>,
    auth_user: AuthUser,
    Json(request): Json<CreateTaskListRequest>,
) -> HttpResult<impl IntoResponse> {
    let list = state
        .tasks_state
        .list_handler
        .create_list(auth_user.tenant_id(), request)
        .await?;

    Ok(Json(list))
}

async fn update_list(
    state: State<AppState>,
    auth_user: AuthUser,
    Path(list_id): Path<Uuid>,
    Json(request): Json<UpdateTaskListRequest>,
) -> HttpResult<impl IntoResponse> {
    let list = state
        .tasks_state
        .list_handler
        .update_list(auth_user.tenant_id(), list_id, request)
        .await?;

    Ok(Json(list))
}

async fn delete_list(
    state: State<AppState>,
    auth_user: AuthUser,
    Path(list_id): Path<Uuid>,
) -> HttpResult<impl IntoResponse> {
    state
        .tasks_state
        .list_handler
        .delete_list(auth_user.tenant_id(), list_id)
        .await?;

    Ok(StatusCode::OK)
}
