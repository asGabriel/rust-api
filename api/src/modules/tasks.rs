use std::sync::Arc;

use axum::Router;

use crate::modules::{
    routes::AppState,
    tasks::handler::{list::DynTaskListHandler, task::DynTaskHandler},
};

pub mod domain;
pub mod handler;
pub mod repository;
pub mod routes;

pub struct TasksState {
    pub list_handler: Arc<DynTaskListHandler>,
    pub task_handler: Arc<DynTaskHandler>,
}

pub fn configure_service_routes() -> Router<AppState> {
    Router::new().nest(
        "/tasks",
        Router::new()
            .merge(routes::list::configure_routes())
            .merge(routes::task::configure_routes()),
    )
}
