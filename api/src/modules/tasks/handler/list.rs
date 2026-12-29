use std::sync::Arc;

use async_trait::async_trait;
use http_error::{ext::OptionHttpExt, HttpError, HttpResult};
use uuid::Uuid;

use crate::modules::tasks::{
    domain::list::{TaskList, TaskListNameValidator},
    handler::list::use_cases::{CreateTaskListRequest, UpdateTaskListRequest},
    repository::list::DynTaskListRepository,
};

pub type DynTaskListHandler = dyn TaskListHandler + Send + Sync;

#[async_trait]
pub trait TaskListHandler {
    /// Lists the client's lists, default first. Creates the default list on the
    /// client's first access.
    async fn list_lists(&self, client_id: Uuid) -> HttpResult<Vec<TaskList>>;

    async fn create_list(
        &self,
        client_id: Uuid,
        request: CreateTaskListRequest,
    ) -> HttpResult<TaskList>;

    async fn update_list(
        &self,
        client_id: Uuid,
        list_id: Uuid,
        request: UpdateTaskListRequest,
    ) -> HttpResult<TaskList>;

    /// Deletes a list, moving its tasks to the default one.
    async fn delete_list(&self, client_id: Uuid, list_id: Uuid) -> HttpResult<()>;
}

#[derive(Clone)]
pub struct TaskListHandlerImpl {
    pub list_repository: Arc<DynTaskListRepository>,
}

impl TaskListHandlerImpl {
    async fn get_editable_list(&self, client_id: Uuid, list_id: Uuid) -> HttpResult<TaskList> {
        let list = self
            .list_repository
            .get_by_id(&list_id)
            .await?
            .or_not_found("list", list_id)?;

        if !list.belongs_to(client_id) {
            return Err(Box::new(HttpError::forbidden(
                "You don't have permission to change this list",
            )));
        }

        list.ensure_editable()?;

        Ok(list)
    }
}

#[async_trait]
impl TaskListHandler for TaskListHandlerImpl {
    async fn list_lists(&self, client_id: Uuid) -> HttpResult<Vec<TaskList>> {
        let lists = self.list_repository.list(client_id).await?;

        if lists.iter().any(|list| *list.is_default()) {
            return Ok(lists);
        }

        self.list_repository
            .insert_default(TaskList::new_default(client_id))
            .await?;

        self.list_repository.list(client_id).await
    }

    async fn create_list(
        &self,
        client_id: Uuid,
        request: CreateTaskListRequest,
    ) -> HttpResult<TaskList> {
        // Through `list_lists` so the default list exists and its name is taken.
        let existing = self.list_lists(client_id).await?;
        let name = TaskListNameValidator::new(&existing).validate_new(&request.name)?;

        self.list_repository
            .insert(TaskList::new(client_id, name))
            .await
    }

    async fn update_list(
        &self,
        client_id: Uuid,
        list_id: Uuid,
        request: UpdateTaskListRequest,
    ) -> HttpResult<TaskList> {
        let mut list = self.get_editable_list(client_id, list_id).await?;

        let existing = self.list_repository.list(client_id).await?;
        let name = TaskListNameValidator::new(&existing).validate_rename(list_id, &request.name)?;
        list.set_name(name);

        self.list_repository.update(list).await
    }

    async fn delete_list(&self, client_id: Uuid, list_id: Uuid) -> HttpResult<()> {
        let list = self.get_editable_list(client_id, list_id).await?;

        self.list_repository.delete_moving_tasks(list).await
    }
}

pub mod use_cases {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct CreateTaskListRequest {
        pub name: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct UpdateTaskListRequest {
        pub name: String,
    }
}
