use crate::models::{Priority, Task, TaskList};
use anyhow::{Context, Result};
use chrono::NaiveDate;
use directories::ProjectDirs;
use std::cmp::Reverse;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tempfile::NamedTempFile;

pub struct Store {
    path: PathBuf,
}

impl Store {
    /// Initialize a cross-platform data path like:
    /// - Windows: C:\Users\<you>\AppData\Roaming\todo\tasks.json
    /// - Linux:   ~/.local/share/todo/tasks.json
    /// - macOS:   ~/Library/Application Support/todo/tasks.json
    pub fn init() -> Result<Self> {
        let proj = ProjectDirs::from("com", "example", "todo")
            .ok_or_else(|| anyhow::anyhow!("Could not determine data directory"))?;
        let dir = proj.data_dir();
        fs::create_dir_all(dir)
            .with_context(|| format!("create data dir {}", dir.display()))?;
        let path = dir.join("tasks.json");
        Ok(Self { path })
    }

    pub fn data_path(&self) -> &PathBuf {
        &self.path
    }

    fn load(&self) -> Result<TaskList> {
        if !self.path.exists() {
            return Ok(TaskList::default());
        }
        let data = fs::read_to_string(&self.path)
            .with_context(|| format!("read {}", self.path.display()))?;
        let list: TaskList =
            serde_json::from_str(&data).with_context(|| "parse tasks.json")?;
        Ok(list)
    }

    fn save(&self, list: &TaskList) -> Result<()> {
        let json = serde_json::to_string_pretty(list)?;
        let parent = self
            .path
            .parent()
            .ok_or_else(|| anyhow::anyhow!("invalid data path"))?;
        let mut tmp =
            NamedTempFile::new_in(parent).with_context(|| "create temp file")?;
        tmp.write_all(json.as_bytes())?;
        tmp.flush()?;
        tmp.persist(&self.path).with_context(|| "persist file")?;
        Ok(())
    }

    pub fn add(
        &self,
        text: String,
        priority: Option<Priority>,
        due: Option<NaiveDate>,
    ) -> Result<Task> {
        let mut list = self.load()?;
        let id = list.next_id();
        let task = Task::new(id, text, priority, due);
        list.tasks.push(task.clone());
        self.save(&list)?;
        Ok(task)
    }

    pub fn list(&self, all: bool) -> Result<Vec<Task>> {
        let mut tasks = self.load()?.tasks;

        // Sort: not done first, higher priority first, earlier due date first.
        let far_future = NaiveDate::from_ymd_opt(9999, 12, 31).unwrap();
        tasks.sort_by_key(|t| {
            (
                t.done,                              // false < true
                Reverse(t.priority.rank()),          // 3 (High) before 2,1
                t.due.unwrap_or(far_future),         // earliest first, None goes last
            )
        });

        if all {
            Ok(tasks)
        } else {
            Ok(tasks.into_iter().filter(|t| !t.done).collect())
        }
    }

    pub fn mark_done(&self, id: u32) -> Result<()> {
        let mut list = self.load()?;
        let mut found = false;
        for t in &mut list.tasks {
            if t.id == id {
                t.done = true;
                found = true;
                break;
            }
        }
        if !found {
            anyhow::bail!("No task with id {}", id);
        }
        self.save(&list)
    }

    pub fn remove(&self, id: u32) -> Result<()> {
        let mut list = self.load()?;
        let before = list.tasks.len();
        list.tasks.retain(|t| t.id != id);
        if list.tasks.len() == before {
            anyhow::bail!("No task with id {}", id);
        }
        self.save(&list)
    }

    pub fn clear(&self) -> Result<()> {
        self.save(&TaskList::default())
    }
}
