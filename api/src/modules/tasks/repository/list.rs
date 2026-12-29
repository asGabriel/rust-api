use async_trait::async_trait;
use chrono::Utc;
use http_error::{ext::OptionHttpExt, HttpResult};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::modules::tasks::domain::list::TaskList;

#[async_trait]
pub trait TaskListRepository {
    async fn list(&self, client_id: Uuid) -> HttpResult<Vec<TaskList>>;

    async fn insert(&self, list: TaskList) -> HttpResult<TaskList>;

    /// Does nothing if a concurrent request already created the default list.
    async fn insert_default(&self, list: TaskList) -> HttpResult<()>;

    async fn get_by_id(&self, id: &Uuid) -> HttpResult<Option<TaskList>>;

    async fn update(&self, list: TaskList) -> HttpResult<TaskList>;

    /// Moves the tasks to the client's default list and deletes `list`, atomically.
    async fn delete_moving_tasks(&self, list: TaskList) -> HttpResult<()>;
}

pub type DynTaskListRepository = dyn TaskListRepository + Send + Sync;

#[derive(Clone)]
pub struct TaskListRepositoryImpl {
    pool: Pool<Postgres>,
}

impl TaskListRepositoryImpl {
    pub fn new(pool: &Pool<Postgres>) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl TaskListRepository for TaskListRepositoryImpl {
    async fn list(&self, client_id: Uuid) -> HttpResult<Vec<TaskList>> {
        let rows = sqlx::query(
            r#"
            SELECT * FROM tasks.list
            WHERE client_id = $1
            ORDER BY is_default DESC, created_at ASC
            "#,
        )
        .bind(client_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .iter()
            .map(|row| TaskList::from(entity::TaskListEntity::from(row)))
            .collect())
    }

    async fn insert(&self, list: TaskList) -> HttpResult<TaskList> {
        let entity = entity::TaskListEntity::from(list);

        let row = sqlx::query(
            r#"
            INSERT INTO tasks.list (id, client_id, name, is_default, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING *
            "#,
        )
        .bind(entity.id)
        .bind(entity.client_id)
        .bind(&entity.name)
        .bind(entity.is_default)
        .bind(entity.created_at)
        .bind(entity.updated_at)
        .fetch_one(&self.pool)
        .await?;

        Ok(TaskList::from(entity::TaskListEntity::from(&row)))
    }

    async fn insert_default(&self, list: TaskList) -> HttpResult<()> {
        let entity = entity::TaskListEntity::from(list);

        sqlx::query(
            r#"
            INSERT INTO tasks.list (id, client_id, name, is_default, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (client_id) WHERE is_default DO NOTHING
            "#,
        )
        .bind(entity.id)
        .bind(entity.client_id)
        .bind(&entity.name)
        .bind(entity.is_default)
        .bind(entity.created_at)
        .bind(entity.updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_by_id(&self, id: &Uuid) -> HttpResult<Option<TaskList>> {
        let row = sqlx::query(r#"SELECT * FROM tasks.list WHERE id = $1"#)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(|r| TaskList::from(entity::TaskListEntity::from(&r))))
    }

    async fn update(&self, list: TaskList) -> HttpResult<TaskList> {
        let entity = entity::TaskListEntity::from(list);

        let row = sqlx::query(
            r#"
            UPDATE tasks.list SET
                name = $2,
                updated_at = $3
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(entity.id)
        .bind(&entity.name)
        .bind(entity.updated_at)
        .fetch_optional(&self.pool)
        .await?
        .or_not_found("list", entity.id)?;

        Ok(TaskList::from(entity::TaskListEntity::from(&row)))
    }

    async fn delete_moving_tasks(&self, list: TaskList) -> HttpResult<()> {
        let mut tx = self.pool.begin().await?;

        sqlx::query(
            r#"
            UPDATE tasks.task SET
                list_id = default_list.id,
                updated_at = $3
            FROM tasks.list AS default_list
            WHERE task.list_id = $1
                AND default_list.client_id = $2
                AND default_list.is_default
            "#,
        )
        .bind(list.id())
        .bind(list.client_id())
        .bind(Utc::now().naive_utc())
        .execute(&mut *tx)
        .await?;

        let result = sqlx::query(r#"DELETE FROM tasks.list WHERE id = $1"#)
            .bind(list.id())
            .execute(&mut *tx)
            .await?;

        if result.rows_affected() == 0 {
            return Err(Box::new(http_error::HttpError::not_found(
                "list",
                list.id(),
            )));
        }

        tx.commit().await?;

        Ok(())
    }
}

pub mod entity {
    use chrono::NaiveDateTime;
    use serde::{Deserialize, Serialize};
    use sqlx::postgres::PgRow;
    use sqlx::Row;
    use uuid::Uuid;

    use crate::modules::tasks::domain::list::TaskList;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TaskListEntity {
        pub id: Uuid,
        pub client_id: Uuid,
        pub name: String,
        pub is_default: bool,
        pub created_at: NaiveDateTime,
        pub updated_at: Option<NaiveDateTime>,
    }

    impl From<&PgRow> for TaskListEntity {
        fn from(row: &PgRow) -> Self {
            Self {
                id: row.get("id"),
                client_id: row.get("client_id"),
                name: row.get("name"),
                is_default: row.get("is_default"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            }
        }
    }

    impl From<TaskList> for TaskListEntity {
        fn from(list: TaskList) -> Self {
            Self {
                id: *list.id(),
                client_id: *list.client_id(),
                name: list.name().clone(),
                is_default: *list.is_default(),
                created_at: list.created_at().naive_utc(),
                updated_at: list.updated_at().map(|dt| dt.naive_utc()),
            }
        }
    }

    impl From<TaskListEntity> for TaskList {
        fn from(entity: TaskListEntity) -> Self {
            TaskList::from_row(
                entity.id,
                entity.client_id,
                entity.name,
                entity.is_default,
                entity.created_at.and_utc(),
                entity.updated_at.map(|dt| dt.and_utc()),
            )
        }
    }
}
