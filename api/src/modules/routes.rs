use std::sync::Arc;

use axum::{response::IntoResponse, routing::get, Json, Router};
use chrono::{DateTime, Utc};
use http_error::HttpResult;
use serde::{Deserialize, Serialize};

use crate::modules::{
    auth::{self, AuthState},
    finance::{self, FinanceState},
    finance_manager::{self, FinanceManagerState},
    matchmaking::{self, MatchmakingState},
    tasks::{self, TasksState},
};

#[derive(Clone)]
pub struct AppState {
    pub finance_manager_state: Arc<FinanceManagerState>,
    pub finance_state: Arc<FinanceState>,
    pub auth_state: Arc<AuthState>,
    pub matchmaking_state: Arc<MatchmakingState>,
    pub tasks_state: Arc<TasksState>,
}

pub fn configure_services() -> Router<AppState> {
    let finance_manager_routes = finance_manager::configure_service_routes();
    let finance_routes = finance::configure_service_routes();
    let auth_routes = auth::configure_service_routes();
    let matchmaking_routes = matchmaking::configure_service_routes();
    let tasks_routes = tasks::configure_service_routes();

    Router::new().nest(
        "/api",
        Router::new()
            .merge(finance_manager_routes)
            .merge(finance_routes)
            .merge(auth_routes)
            .merge(matchmaking_routes)
            .merge(tasks_routes)
            .route("/status", get(api_status)),
    )
}

async fn api_status() -> HttpResult<impl IntoResponse> {
    #[derive(Debug, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct ApiStatusResponse {
        status_code: u16,
        message: String,
        timestamp: DateTime<Utc>,
        service: String,
    }

    let response = ApiStatusResponse {
        status_code: 200,
        message: "API is online and running".to_string(),
        timestamp: Utc::now(),
        service: "rust-api".to_string(),
    };

    Ok(Json(response))
}
