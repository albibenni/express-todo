use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Default)]
pub struct TaskDraft {
    pub title: String,
    pub description: String,
    pub schedule: String,
    /// Todoist's user-facing priority: P1 is urgent, P4 is normal.
    pub priority: u8,
    pub project_id: Option<String>,
    pub labels: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TaskPayload {
    pub content: String,
    pub description: String,
    pub priority: u8,
    pub labels: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_string: Option<String>,
}

impl TaskDraft {
    pub fn validate(self) -> Result<TaskPayload> {
        ensure!(!self.title.trim().is_empty(), "Enter a task name.");
        ensure!(
            (1..=4).contains(&self.priority),
            "Choose a priority from P1 to P4."
        );
        Ok(TaskPayload {
            content: self.title.trim().to_owned(),
            description: self.description,
            priority: 5 - self.priority,
            labels: self.labels,
            project_id: self.project_id.filter(|id| !id.is_empty()),
            due_string: (!self.schedule.trim().is_empty()).then(|| self.schedule.trim().to_owned()),
        })
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    #[serde(default, alias = "inbox_project")]
    pub is_inbox_project: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Label {
    pub name: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Due {
    #[serde(default)]
    pub string: String,
    #[serde(default)]
    pub date: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Task {
    pub id: String,
    pub content: String,
    pub project_id: String,
    pub due: Option<Due>,
}
