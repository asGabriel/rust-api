use chrono::{DateTime, Utc};
use http_error::{HttpError, HttpResult};
use serde::{Deserialize, Serialize};
use util::{from_row_constructor, getters};
use uuid::Uuid;

const DEFAULT_LIST_NAME: &str = "Geral";

/// Groups tasks. Every client has one default list, which can't be renamed or
/// deleted and receives the tasks of the lists that are.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskList {
    id: Uuid,
    client_id: Uuid,
    name: String,
    is_default: bool,
    created_at: DateTime<Utc>,
    updated_at: Option<DateTime<Utc>>,
}

impl TaskList {
    pub fn new(client_id: Uuid, name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            client_id,
            name,
            is_default: false,
            created_at: Utc::now(),
            updated_at: None,
        }
    }

    pub fn new_default(client_id: Uuid) -> Self {
        Self {
            is_default: true,
            ..Self::new(client_id, DEFAULT_LIST_NAME.to_string())
        }
    }

    pub fn belongs_to(&self, client_id: Uuid) -> bool {
        self.client_id == client_id
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
        self.updated_at = Some(Utc::now());
    }

    /// Rejects changes to the default list.
    pub fn ensure_editable(&self) -> HttpResult<()> {
        if self.is_default {
            return Err(Box::new(HttpError::bad_request(
                "The default list cannot be renamed or deleted",
            )));
        }

        Ok(())
    }

    fn has_same_name(&self, name: &str) -> bool {
        self.name.to_lowercase() == name.to_lowercase()
    }
}

/// Validates list names against the lists the client already has.
pub struct TaskListNameValidator<'a> {
    existing: &'a [TaskList],
}

impl<'a> TaskListNameValidator<'a> {
    pub fn new(existing: &'a [TaskList]) -> Self {
        Self { existing }
    }

    /// Returns the trimmed name of a list about to be created.
    pub fn validate_new(&self, name: &str) -> HttpResult<String> {
        self.validate(name, None)
    }

    /// Returns the trimmed new name of `list_id`, which may only change casing.
    pub fn validate_rename(&self, list_id: Uuid, name: &str) -> HttpResult<String> {
        self.validate(name, Some(list_id))
    }

    fn validate(&self, name: &str, renamed_id: Option<Uuid>) -> HttpResult<String> {
        let name = name.trim();

        if name.is_empty() {
            return Err(Box::new(HttpError::bad_request(
                "List name must not be empty",
            )));
        }

        if self.is_taken(name, renamed_id) {
            return Err(Box::new(HttpError::conflict(
                "There is already a list with this name",
            )));
        }

        Ok(name.to_string())
    }

    fn is_taken(&self, name: &str, renamed_id: Option<Uuid>) -> bool {
        self.existing
            .iter()
            .any(|list| Some(list.id) != renamed_id && list.has_same_name(name))
    }
}

getters!(
    TaskList {
        id: Uuid,
        client_id: Uuid,
        name: String,
        is_default: bool,
        created_at: DateTime<Utc>,
        updated_at: Option<DateTime<Utc>>,
    }
);

from_row_constructor! {
    TaskList {
        id: Uuid,
        client_id: Uuid,
        name: String,
        is_default: bool,
        created_at: DateTime<Utc>,
        updated_at: Option<DateTime<Utc>>,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use http_error::HttpErrorKind;

    fn lists() -> Vec<TaskList> {
        let client_id = Uuid::new_v4();
        vec![
            TaskList::new_default(client_id),
            TaskList::new(client_id, "Casa".to_string()),
        ]
    }

    #[test]
    fn default_list_is_not_editable() {
        let lists = lists();

        assert!(lists[0].ensure_editable().is_err());
        assert!(lists[1].ensure_editable().is_ok());
    }

    #[test]
    fn new_name_is_trimmed() {
        let lists = lists();
        let name = TaskListNameValidator::new(&lists).validate_new("  Carro ");

        assert_eq!(name.unwrap(), "Carro");
    }

    #[test]
    fn blank_name_is_rejected() {
        let lists = lists();
        let error = TaskListNameValidator::new(&lists)
            .validate_new("   ")
            .unwrap_err();

        assert_eq!(error.kind, HttpErrorKind::BadRequest);
    }

    #[test]
    fn repeated_name_is_rejected_ignoring_case() {
        let lists = lists();
        let error = TaskListNameValidator::new(&lists)
            .validate_new("CASA")
            .unwrap_err();

        assert_eq!(error.kind, HttpErrorKind::Conflict);
    }

    #[test]
    fn rename_may_change_only_the_casing() {
        let lists = lists();
        let validator = TaskListNameValidator::new(&lists);

        assert!(validator.validate_rename(lists[1].id, "CASA").is_ok());
        assert!(validator.validate_rename(lists[1].id, "geral").is_err());
    }
}
