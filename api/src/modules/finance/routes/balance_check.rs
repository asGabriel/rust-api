use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use http_error::HttpResult;
use uuid::Uuid;

use crate::modules::{
    auth::domain::auth_user::AuthUser,
    finance::handler::balance_check::use_cases::{
        CreateBalanceCheckRequest, LatestBalanceCheckQuery,
    },
    routes::AppState,
};

pub fn configure_routes() -> Router<AppState> {
    Router::new().nest(
        "/balance-check",
        Router::new()
            .route("/", post(create_balance_check))
            .route("/latest", get(latest_balance_checks))
            .route("/{balance_check_id}", delete(soft_delete_balance_check)),
    )
}

async fn create_balance_check(
    state: State<AppState>,
    auth_user: AuthUser,
    Json(request): Json<CreateBalanceCheckRequest>,
) -> HttpResult<impl IntoResponse> {
    let check = state
        .finance_state
        .balance_check_handler
        .register_balance_check(auth_user.tenant_id(), request)
        .await?;

    Ok(Json(check))
}

async fn latest_balance_checks(
    state: State<AppState>,
    auth_user: AuthUser,
    Query(query): Query<LatestBalanceCheckQuery>,
) -> HttpResult<impl IntoResponse> {
    let snapshot = state
        .finance_state
        .balance_check_handler
        .latest_balance_checks(auth_user.tenant_id(), query.start_date)
        .await?;

    Ok(Json(snapshot))
}

async fn soft_delete_balance_check(
    state: State<AppState>,
    auth_user: AuthUser,
    Path(balance_check_id): Path<Uuid>,
) -> HttpResult<impl IntoResponse> {
    state
        .finance_state
        .balance_check_handler
        .soft_delete_balance_check(auth_user.tenant_id(), auth_user.user_id(), balance_check_id)
        .await?;

    Ok(StatusCode::OK)
}
