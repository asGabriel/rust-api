use std::sync::Arc;

use async_trait::async_trait;
use http_error::{ext::OptionHttpExt, HttpError, HttpResult};
use uuid::Uuid;

use crate::modules::tasks::{
    domain::task::Task,
    handler::task::use_cases::{CreateTaskRequest, UpdateTaskRequest},
    repository::{list::DynTaskListRepository, task::DynTaskRepository},
};

pub type DynTaskHandler = dyn TaskHandler + Send + Sync;

#[async_trait]
pub trait TaskHandler {
    /// Every task of the client, pending and completed.
    async fn list_tasks(&self, client_id: Uuid) -> HttpResult<Vec<Task>>;

    async fn create_task(
        &self,
        client_id: Uuid,
        user_id: Uuid,
        request: CreateTaskRequest,
    ) -> HttpResult<Task>;

    async fn update_task(
        &self,
        client_id: Uuid,
        task_id: Uuid,
        request: UpdateTaskRequest,
    ) -> HttpResult<Task>;

    /// Permanently deletes a task.
    async fn delete_task(&self, client_id: Uuid, task_id: Uuid) -> HttpResult<()>;
}

#[derive(Clone)]
pub struct TaskHandlerImpl {
    pub task_repository: Arc<DynTaskRepository>,
    pub list_repository: Arc<DynTaskListRepository>,
}

impl TaskHandlerImpl {
    async fn get_owned_task(&self, client_id: Uuid, task_id: Uuid) -> HttpResult<Task> {
        let task = self
            .task_repository
            .get_by_id(&task_id)
            .await?
            .or_not_found("task", task_id)?;

        if !task.belongs_to(client_id) {
            return Err(Box::new(HttpError::forbidden(
                "You don't have permission to change this task",
            )));
        }

        Ok(task)
    }

    async fn ensure_owned_list(&self, client_id: Uuid, list_id: Uuid) -> HttpResult<()> {
        let list = self
            .list_repository
            .get_by_id(&list_id)
            .await?
            .or_not_found("list", list_id)?;

        if !list.belongs_to(client_id) {
            return Err(Box::new(HttpError::forbidden(
                "You don't have permission to use this list",
            )));
        }

        Ok(())
    }
}

#[async_trait]
impl TaskHandler for TaskHandlerImpl {
    async fn list_tasks(&self, client_id: Uuid) -> HttpResult<Vec<Task>> {
        self.task_repository.list(client_id).await
    }

    async fn create_task(
        &self,
        client_id: Uuid,
        user_id: Uuid,
        request: CreateTaskRequest,
    ) -> HttpResult<Task> {
        self.ensure_owned_list(client_id, request.list_id).await?;

        let task = Task::new(client_id, user_id, request.list_id, &request.name)?;

        self.task_repository.insert(task).await
    }

    async fn update_task(
        &self,
        client_id: Uuid,
        task_id: Uuid,
        request: UpdateTaskRequest,
    ) -> HttpResult<Task> {
        let mut task = self.get_owned_task(client_id, task_id).await?;

        if let Some(name) = request.name {
            task.set_name(&name)?;
        }
        if let Some(list_id) = request.list_id {
            self.ensure_owned_list(client_id, list_id).await?;
            task.set_list_id(list_id);
        }
        if let Some(due_date) = request.due_date {
            task.set_due_date(due_date);
        }
        if let Some(note) = request.note {
            task.set_note(note);
        }
        if let Some(completed) = request.completed {
            task.set_completed(completed);
        }

        self.task_repository.update(task).await
    }

    async fn delete_task(&self, client_id: Uuid, task_id: Uuid) -> HttpResult<()> {
        let task = self.get_owned_task(client_id, task_id).await?;

        self.task_repository.delete(task.id()).await
    }
}

pub mod use_cases {
    use chrono::NaiveDate;
    use serde::{Deserialize, Serialize};
    use util::serde_ext::deserialize_nullable;
    use uuid::Uuid;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct CreateTaskRequest {
        pub list_id: Uuid,
        pub name: String,
    }

    /// Absent fields keep their current value.
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct UpdateTaskRequest {
        pub list_id: Option<Uuid>,
        pub name: Option<String>,
        /// `null` clears the date.
        #[serde(default, deserialize_with = "deserialize_nullable")]
        pub due_date: Option<Option<NaiveDate>>,
        /// `null` clears the note.
        #[serde(default, deserialize_with = "deserialize_nullable")]
        pub note: Option<Option<String>>,
        /// `true` completes the task, `false` reopens it.
        pub completed: Option<bool>,
    }
}
