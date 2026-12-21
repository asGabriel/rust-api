use async_trait::async_trait;
use chrono::NaiveDate;
use http_error::{HttpError, HttpResult};
use sqlx::types::Json;
use sqlx::{Pool, Postgres};
use uuid::Uuid;

use util::DeletedBy;

use crate::modules::finance::domain::balance_check::BalanceCheck;

#[async_trait]
pub trait BalanceCheckRepository {
    async fn insert(&self, check: BalanceCheck) -> HttpResult<BalanceCheck>;

    /// Up to `limit` active checks of the client dated on or after
    /// `start_date`, most recent first (by `check_date`, then `created_at`).
    async fn list_most_recent(
        &self,
        client_id: &Uuid,
        start_date: NaiveDate,
        limit: i64,
    ) -> HttpResult<Vec<BalanceCheck>>;

    async fn get_by_id(&self, id: &Uuid) -> HttpResult<Option<BalanceCheck>>;

    async fn soft_delete(&self, id: Uuid, deleted_by: DeletedBy) -> HttpResult<()>;
}

pub type DynBalanceCheckRepository = dyn BalanceCheckRepository + Send + Sync;

#[derive(Clone)]
pub struct BalanceCheckRepositoryImpl {
    pool: Pool<Postgres>,
}

impl BalanceCheckRepositoryImpl {
    pub fn new(pool: &Pool<Postgres>) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl BalanceCheckRepository for BalanceCheckRepositoryImpl {
    async fn insert(&self, check: BalanceCheck) -> HttpResult<BalanceCheck> {
        let dto = entity::BalanceCheckEntity::from(check);

        let row = sqlx::query(
            r#"
            INSERT INTO finance.balance_check (
                id,
                client_id,
                amount,
                check_date,
                created_at
            )
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#,
        )
        .bind(dto.id)
        .bind(dto.client_id)
        .bind(dto.amount)
        .bind(dto.check_date)
        .bind(dto.created_at)
        .fetch_one(&self.pool)
        .await?;

        Ok(BalanceCheck::from(entity::BalanceCheckEntity::from(&row)))
    }

    async fn list_most_recent(
        &self,
        client_id: &Uuid,
        start_date: NaiveDate,
        limit: i64,
    ) -> HttpResult<Vec<BalanceCheck>> {
        let rows = sqlx::query(
            r#"
            SELECT * FROM finance.balance_check
            WHERE client_id = $1 AND check_date >= $2 AND deleted_by IS NULL
            ORDER BY check_date DESC, created_at DESC
            LIMIT $3
            "#,
        )
        .bind(client_id)
        .bind(start_date)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| BalanceCheck::from(entity::BalanceCheckEntity::from(&row)))
            .collect())
    }

    async fn get_by_id(&self, id: &Uuid) -> HttpResult<Option<BalanceCheck>> {
        let row = sqlx::query(
            r#"SELECT * FROM finance.balance_check WHERE id = $1 AND deleted_by IS NULL"#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| BalanceCheck::from(entity::BalanceCheckEntity::from(&r))))
    }

    async fn soft_delete(&self, id: Uuid, deleted_by: DeletedBy) -> HttpResult<()> {
        let result = sqlx::query(
            r#"
            UPDATE finance.balance_check
            SET deleted_by = $1
            WHERE id = $2 AND deleted_by IS NULL
            "#,
        )
        .bind(Json(deleted_by))
        .bind(id)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(Box::new(HttpError::not_found("balance check", id)));
        }

        Ok(())
    }
}

pub mod entity {
    use chrono::{NaiveDate, NaiveDateTime};
    use rust_decimal::Decimal;
    use serde::{Deserialize, Serialize};
    use sqlx::postgres::PgRow;
    use sqlx::types::Json;
    use sqlx::Row;
    use uuid::Uuid;

    use util::DeletedBy;

    use crate::modules::finance::domain::balance_check::BalanceCheck;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct BalanceCheckEntity {
        pub id: Uuid,
        pub client_id: Uuid,
        pub amount: Decimal,
        pub check_date: NaiveDate,
        pub created_at: NaiveDateTime,
        pub deleted_by: Option<DeletedBy>,
    }

    impl From<&PgRow> for BalanceCheckEntity {
        fn from(row: &PgRow) -> Self {
            Self {
                id: row.get("id"),
                client_id: row.get("client_id"),
                amount: row.get("amount"),
                check_date: row.get("check_date"),
                created_at: row.get("created_at"),
                deleted_by: row
                    .get::<Option<Json<DeletedBy>>, _>("deleted_by")
                    .map(|j| j.0),
            }
        }
    }

    impl From<BalanceCheck> for BalanceCheckEntity {
        fn from(check: BalanceCheck) -> Self {
            Self {
                id: *check.id(),
                client_id: *check.client_id(),
                amount: *check.amount(),
                check_date: *check.check_date(),
                created_at: check.created_at().naive_utc(),
                deleted_by: check.deleted_by().clone(),
            }
        }
    }

    impl From<BalanceCheckEntity> for BalanceCheck {
        fn from(dto: BalanceCheckEntity) -> Self {
            BalanceCheck::from_row(
                dto.id,
                dto.client_id,
                dto.amount,
                dto.check_date,
                dto.created_at.and_utc(),
                dto.deleted_by,
            )
        }
    }
}
