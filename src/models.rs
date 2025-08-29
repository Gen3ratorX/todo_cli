use chrono::{DateTime, NaiveDate, Utc};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Default for Priority {
    fn default() -> Self {
        Priority::Medium
    }
}

impl Priority {
    pub fn rank(self) -> u8 {
        match self {
            Priority::Low => 1,
            Priority::Medium => 2,
            Priority::High => 3,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    pub id: u32,
    pub text: String,
    pub created_at: DateTime<Utc>,
    pub done: bool,
    pub priority: Priority,
    pub due: Option<NaiveDate>,
}

impl Task {
    pub fn new(id: u32, text: String, priority: Option<Priority>, due: Option<NaiveDate>) -> Self {
        Self {
            id,
            text,
            created_at: Utc::now(),
            done: false,
            priority: priority.unwrap_or_default(),
            due,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct TaskList {
    pub tasks: Vec<Task>,
}

impl TaskList {
    pub fn next_id(&self) -> u32 {
        self.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1
    }
}
