use std::sync::Arc;

use async_trait::async_trait;
use chrono::NaiveDate;
use http_error::{ext::OptionHttpExt, HttpError, HttpResult};
use util::DeletedBy;
use uuid::Uuid;

use crate::modules::finance::{
    domain::balance_check::{BalanceCheck, BalanceCheckSnapshot},
    handler::balance_check::use_cases::CreateBalanceCheckRequest,
    repository::balance_check::DynBalanceCheckRepository,
};

pub type DynBalanceCheckHandler = dyn BalanceCheckHandler + Send + Sync;

#[async_trait]
pub trait BalanceCheckHandler {
    /// Always inserts: checks are append-only history.
    async fn register_balance_check(
        &self,
        client_id: Uuid,
        request: CreateBalanceCheckRequest,
    ) -> HttpResult<BalanceCheck>;

    /// Latest and previous active checks dated on or after `start_date`.
    async fn latest_balance_checks(
        &self,
        client_id: Uuid,
        start_date: NaiveDate,
    ) -> HttpResult<BalanceCheckSnapshot>;

    async fn soft_delete_balance_check(
        &self,
        client_id: Uuid,
        user_id: Uuid,
        balance_check_id: Uuid,
    ) -> HttpResult<()>;
}

#[derive(Clone)]
pub struct BalanceCheckHandlerImpl {
    pub balance_check_repository: Arc<DynBalanceCheckRepository>,
}

#[async_trait]
impl BalanceCheckHandler for BalanceCheckHandlerImpl {
    async fn register_balance_check(
        &self,
        client_id: Uuid,
        request: CreateBalanceCheckRequest,
    ) -> HttpResult<BalanceCheck> {
        let check = BalanceCheck::new(client_id, request.amount, request.check_date)?;

        self.balance_check_repository.insert(check).await
    }

    async fn latest_balance_checks(
        &self,
        client_id: Uuid,
        start_date: NaiveDate,
    ) -> HttpResult<BalanceCheckSnapshot> {
        let checks = self
            .balance_check_repository
            .list_most_recent(&client_id, start_date, 2)
            .await?;

        Ok(BalanceCheckSnapshot::from_most_recent_first(checks))
    }

    async fn soft_delete_balance_check(
        &self,
        client_id: Uuid,
        user_id: Uuid,
        balance_check_id: Uuid,
    ) -> HttpResult<()> {
        let check = self
            .balance_check_repository
            .get_by_id(&balance_check_id)
            .await?
            .or_not_found("balance check", balance_check_id.to_string())?;

        if !check.belongs_to(&client_id) {
            return Err(Box::new(HttpError::forbidden(
                "You don't have permission to delete this balance check",
            )));
        }

        self.balance_check_repository
            .soft_delete(balance_check_id, DeletedBy::new(user_id))
            .await
    }
}

pub mod use_cases {
    use chrono::NaiveDate;
    use rust_decimal::Decimal;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct CreateBalanceCheckRequest {
        pub amount: Decimal,
        /// Required: sent by the client in its local date, since the server's
        /// UTC "today" can already be the next day.
        pub check_date: NaiveDate,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct LatestBalanceCheckQuery {
        pub start_date: NaiveDate,
    }
}
