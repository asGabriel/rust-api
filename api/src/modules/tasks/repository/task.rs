use async_trait::async_trait;
use http_error::{ext::OptionHttpExt, HttpResult};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::modules::tasks::domain::task::Task;

#[async_trait]
pub trait TaskRepository {
    async fn list(&self, client_id: Uuid) -> HttpResult<Vec<Task>>;

    async fn insert(&self, task: Task) -> HttpResult<Task>;

    async fn get_by_id(&self, id: &Uuid) -> HttpResult<Option<Task>>;

    async fn update(&self, task: Task) -> HttpResult<Task>;

    async fn delete(&self, id: &Uuid) -> HttpResult<()>;
}

pub type DynTaskRepository = dyn TaskRepository + Send + Sync;

#[derive(Clone)]
pub struct TaskRepositoryImpl {
    pool: Pool<Postgres>,
}

impl TaskRepositoryImpl {
    pub fn new(pool: &Pool<Postgres>) -> Self {
        Self { pool: pool.clone() }
    }
}

// Every query joins auth.users to resolve `created_by_name`.
#[async_trait]
impl TaskRepository for TaskRepositoryImpl {
    async fn list(&self, client_id: Uuid) -> HttpResult<Vec<Task>> {
        let rows = sqlx::query(
            r#"
            SELECT task.*, users.name AS created_by_name
            FROM tasks.task
            LEFT JOIN auth.users ON users.id = task.created_by
            WHERE task.client_id = $1
            ORDER BY task.created_at DESC
            "#,
        )
        .bind(client_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .iter()
            .map(|row| Task::from(entity::TaskEntity::from(row)))
            .collect())
    }

    async fn insert(&self, task: Task) -> HttpResult<Task> {
        let entity = entity::TaskEntity::from(task);

        let row = sqlx::query(
            r#"
            WITH inserted AS (
                INSERT INTO tasks.task (
                    id, client_id, list_id, name, note, due_date,
                    created_by, completed_at, created_at, updated_at
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
                RETURNING *
            )
            SELECT inserted.*, users.name AS created_by_name
            FROM inserted
            LEFT JOIN auth.users ON users.id = inserted.created_by
            "#,
        )
        .bind(entity.id)
        .bind(entity.client_id)
        .bind(entity.list_id)
        .bind(&entity.name)
        .bind(&entity.note)
        .bind(entity.due_date)
        .bind(entity.created_by)
        .bind(entity.completed_at)
        .bind(entity.created_at)
        .bind(entity.updated_at)
        .fetch_one(&self.pool)
        .await?;

        Ok(Task::from(entity::TaskEntity::from(&row)))
    }

    async fn get_by_id(&self, id: &Uuid) -> HttpResult<Option<Task>> {
        let row = sqlx::query(
            r#"
            SELECT task.*, users.name AS created_by_name
            FROM tasks.task
            LEFT JOIN auth.users ON users.id = task.created_by
            WHERE task.id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| Task::from(entity::TaskEntity::from(&r))))
    }

    async fn update(&self, task: Task) -> HttpResult<Task> {
        let entity = entity::TaskEntity::from(task);

        let row = sqlx::query(
            r#"
            WITH updated AS (
                UPDATE tasks.task SET
                    list_id = $2,
                    name = $3,
                    note = $4,
                    due_date = $5,
                    completed_at = $6,
                    updated_at = $7
                WHERE id = $1
                RETURNING *
            )
            SELECT updated.*, users.name AS created_by_name
            FROM updated
            LEFT JOIN auth.users ON users.id = updated.created_by
            "#,
        )
        .bind(entity.id)
        .bind(entity.list_id)
        .bind(&entity.name)
        .bind(&entity.note)
        .bind(entity.due_date)
        .bind(entity.completed_at)
        .bind(entity.updated_at)
        .fetch_optional(&self.pool)
        .await?
        .or_not_found("task", entity.id)?;

        Ok(Task::from(entity::TaskEntity::from(&row)))
    }

    async fn delete(&self, id: &Uuid) -> HttpResult<()> {
        let result = sqlx::query(r#"DELETE FROM tasks.task WHERE id = $1"#)
            .bind(id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(Box::new(http_error::HttpError::not_found("task", id)));
        }

        Ok(())
    }
}

pub mod entity {
    use chrono::{NaiveDate, NaiveDateTime};
    use serde::{Deserialize, Serialize};
    use sqlx::postgres::PgRow;
    use sqlx::Row;
    use uuid::Uuid;

    use crate::modules::tasks::domain::task::Task;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TaskEntity {
        pub id: Uuid,
        pub client_id: Uuid,
        pub list_id: Uuid,
        pub name: String,
        pub note: Option<String>,
        pub due_date: Option<NaiveDate>,
        pub created_by: Uuid,
        pub created_by_name: Option<String>,
        pub completed_at: Option<NaiveDateTime>,
        pub created_at: NaiveDateTime,
        pub updated_at: Option<NaiveDateTime>,
    }

    impl From<&PgRow> for TaskEntity {
        fn from(row: &PgRow) -> Self {
            Self {
                id: row.get("id"),
                client_id: row.get("client_id"),
                list_id: row.get("list_id"),
                name: row.get("name"),
                note: row.get("note"),
                due_date: row.get("due_date"),
                created_by: row.get("created_by"),
                created_by_name: row.get("created_by_name"),
                completed_at: row.get("completed_at"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            }
        }
    }

    impl From<Task> for TaskEntity {
        fn from(task: Task) -> Self {
            Self {
                id: *task.id(),
                client_id: *task.client_id(),
                list_id: *task.list_id(),
                name: task.name().clone(),
                note: task.note().clone(),
                due_date: *task.due_date(),
                created_by: *task.created_by(),
                created_by_name: task.created_by_name().clone(),
                completed_at: task.completed_at().map(|dt| dt.naive_utc()),
                created_at: task.created_at().naive_utc(),
                updated_at: task.updated_at().map(|dt| dt.naive_utc()),
            }
        }
    }

    impl From<TaskEntity> for Task {
        fn from(entity: TaskEntity) -> Self {
            Task::from_row(
                entity.id,
                entity.client_id,
                entity.list_id,
                entity.name,
                entity.note,
                entity.due_date,
                entity.created_by,
                entity.created_by_name,
                entity.completed_at.map(|dt| dt.and_utc()),
                entity.created_at.and_utc(),
                entity.updated_at.map(|dt| dt.and_utc()),
            )
        }
    }
}
