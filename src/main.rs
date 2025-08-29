mod models;
mod storage;

use anyhow::Result;
use chrono::NaiveDate;
use clap::{Parser, Subcommand};
use models::{Priority, Task};
use storage::Store;

#[derive(Parser)]
#[command(name = "todo", version, about = "A simple, safe To-Do CLI in Rust")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new task
    Add {
        /// The task description
        text: Vec<String>,
        /// Priority: low, medium, high
        #[arg(short, long, value_enum)]
        priority: Option<Priority>,
        /// Due date (YYYY-MM-DD)
        #[arg(short = 'd', long)]
        due: Option<NaiveDate>,
    },
    /// List tasks (default shows only pending)
    List {
        /// Include completed tasks
        #[arg(short, long, default_value_t = false)]
        all: bool,
    },
    /// Mark a task as done by id
    Done {
        id: u32,
    },
    /// Remove a task by id
    Remove {
        id: u32,
    },
    /// Clear all tasks
    Clear,
    /// Show where your data is stored
    Path,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let store = Store::init()?;

    match cli.command {
        Commands::Add { text, priority, due } => {
            let text = text.join(" ");
            let task = store.add(text, priority, due)?;
            println!("Added #{} [{}] {}", task.id, fmt_priority(task.priority), task.text);
        }
        Commands::List { all } => {
            let tasks = store.list(all)?;
            if tasks.is_empty() {
                println!("No tasks {}.", if all { "(including done)" } else { "(pending)" });
            } else {
                print_table(&tasks);
            }
        }
        Commands::Done { id } => {
            store.mark_done(id)?;
            println!("Marked #{} as done.", id);
        }
        Commands::Remove { id } => {
            store.remove(id)?;
            println!("Removed #{}.", id);
        }
        Commands::Clear => {
            store.clear()?;
            println!("All tasks cleared.");
        }
        Commands::Path => {
            println!("{}", store.data_path().display());
        }
    }

    Ok(())
}

fn fmt_priority(p: Priority) -> &'static str {
    match p {
        Priority::High => "HIGH",
        Priority::Medium => "MED",
        Priority::Low => "LOW",
    }
}

fn print_table(tasks: &[Task]) {
    println!("{:<4} {:<5} {:<12} {}", "ID", "Pri", "Due", "Task");
    for t in tasks {
        let due = t
            .due
            .map(|d| d.to_string())
            .unwrap_or_else(|| "-".to_string());
        println!(
            "{:<4} {:<5} {:<12} {}{}",
            t.id,
            fmt_priority(t.priority),
            due,
            t.text,
            if t.done { " (done)" } else { "" }
        );
    }
}
