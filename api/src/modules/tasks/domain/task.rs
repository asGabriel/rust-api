use chrono::{DateTime, NaiveDate, Utc};
use http_error::{HttpError, HttpResult};
use serde::{Deserialize, Serialize};
use util::{from_row_constructor, getters};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    id: Uuid,
    client_id: Uuid,
    list_id: Uuid,
    name: String,
    note: Option<String>,
    due_date: Option<NaiveDate>,
    created_by: Uuid,
    /// Read from the user on every query; `None` once their access is revoked.
    created_by_name: Option<String>,
    /// `None` while the task is pending.
    completed_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: Option<DateTime<Utc>>,
}

impl Task {
    pub fn new(client_id: Uuid, created_by: Uuid, list_id: Uuid, name: &str) -> HttpResult<Self> {
        Ok(Self {
            id: Uuid::new_v4(),
            client_id,
            list_id,
            name: Self::valid_name(name)?,
            note: None,
            due_date: None,
            created_by,
            created_by_name: None,
            completed_at: None,
            created_at: Utc::now(),
            updated_at: None,
        })
    }

    pub fn belongs_to(&self, client_id: Uuid) -> bool {
        self.client_id == client_id
    }

    pub fn is_completed(&self) -> bool {
        self.completed_at.is_some()
    }

    pub fn set_name(&mut self, name: &str) -> HttpResult<()> {
        self.name = Self::valid_name(name)?;
        self.touch();
        Ok(())
    }

    /// A blank note is the same as no note.
    pub fn set_note(&mut self, note: Option<String>) {
        self.note = note
            .map(|note| note.trim().to_string())
            .filter(|note| !note.is_empty());
        self.touch();
    }

    pub fn set_due_date(&mut self, due_date: Option<NaiveDate>) {
        self.due_date = due_date;
        self.touch();
    }

    pub fn set_list_id(&mut self, list_id: Uuid) {
        self.list_id = list_id;
        self.touch();
    }

    /// Completes or reopens the task. Completing it again keeps the original date.
    pub fn set_completed(&mut self, completed: bool) {
        if completed == self.is_completed() {
            return;
        }

        self.completed_at = completed.then(Utc::now);
        self.touch();
    }

    fn valid_name(name: &str) -> HttpResult<String> {
        let name = name.trim();

        if name.is_empty() {
            return Err(Box::new(HttpError::bad_request(
                "Task name must not be empty",
            )));
        }

        Ok(name.to_string())
    }

    fn touch(&mut self) {
        self.updated_at = Some(Utc::now());
    }
}

getters!(
    Task {
        id: Uuid,
        client_id: Uuid,
        list_id: Uuid,
        name: String,
        note: Option<String>,
        due_date: Option<NaiveDate>,
        created_by: Uuid,
        created_by_name: Option<String>,
        completed_at: Option<DateTime<Utc>>,
        created_at: DateTime<Utc>,
        updated_at: Option<DateTime<Utc>>,
    }
);

from_row_constructor! {
    Task {
        id: Uuid,
        client_id: Uuid,
        list_id: Uuid,
        name: String,
        note: Option<String>,
        due_date: Option<NaiveDate>,
        created_by: Uuid,
        created_by_name: Option<String>,
        completed_at: Option<DateTime<Utc>>,
        created_at: DateTime<Utc>,
        updated_at: Option<DateTime<Utc>>,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task() -> Task {
        Task::new(Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), " Lavar ").unwrap()
    }

    #[test]
    fn new_task_is_pending_with_trimmed_name() {
        let task = task();

        assert_eq!(task.name(), "Lavar");
        assert!(!task.is_completed());
    }

    #[test]
    fn blank_name_is_rejected() {
        let id = Uuid::new_v4();

        assert!(Task::new(id, id, id, "  ").is_err());
        assert!(task().set_name("").is_err());
    }

    #[test]
    fn completing_twice_keeps_the_original_date() {
        let mut task = task();
        task.set_completed(true);
        let completed_at = *task.completed_at();

        task.set_completed(true);

        assert!(task.is_completed());
        assert_eq!(*task.completed_at(), completed_at);
    }

    #[test]
    fn reopening_clears_the_completion() {
        let mut task = task();
        task.set_completed(true);

        task.set_completed(false);

        assert!(!task.is_completed());
    }

    #[test]
    fn blank_note_becomes_none() {
        let mut task = task();

        task.set_note(Some(" com sabão ".to_string()));
        assert_eq!(task.note().as_deref(), Some("com sabão"));

        task.set_note(Some("  ".to_string()));
        assert_eq!(*task.note(), None);
    }
}
