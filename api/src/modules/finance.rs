use std::sync::Arc;

use axum::Router;

use crate::modules::{
    finance::handler::{
        balance_check::DynBalanceCheckHandler, debt::DynDebtHandler, income::DynIncomeHandler,
        list::DynListHandler, payment::DynPaymentHandler,
    },
    routes::AppState,
};

pub mod domain;
pub mod handler;
pub mod repository;
pub mod routes;

pub struct FinanceState {
    pub balance_check_handler: Arc<DynBalanceCheckHandler>,
    pub debt_handler: Arc<DynDebtHandler>,
    pub income_handler: Arc<DynIncomeHandler>,
    pub list_handler: Arc<DynListHandler>,
    pub payment_handler: Arc<DynPaymentHandler>,
}

pub fn configure_service_routes() -> Router<AppState> {
    Router::new().nest(
        "/finance",
        Router::new()
            .merge(routes::balance_check::configure_routes())
            .merge(routes::debt::configure_routes())
            .merge(routes::income::configure_routes())
            .merge(routes::list::configure_routes())
            .merge(routes::payment::configure_routes()),
    )
}
