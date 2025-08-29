<<<<<<< HEAD
# Todo CLI

A simple command-line todo list manager built in Rust.  
This project demonstrates how to build an industry-standard CLI tool with argument parsing, file-based storage, and a clean modular design.



## Features
- Add new tasks with descriptions  
- List all tasks in a table format  
- Mark tasks as done  
- Remove tasks  
- Persistent storage in a local JSON file (`todo.json`)  

---

## 🛠 Tools & Libraries
- [Rust](https://www.rust-lang.org/) — systems programming language  
- [Clap](https://crates.io/crates/clap) — command-line argument parsing  
- [Serde](https://crates.io/crates/serde) + [Serde JSON](https://crates.io/crates/serde_json) — serialize/deserialize tasks into JSON  
- [Anyhow](https://crates.io/crates/anyhow) — error handling  

---

## 📂 Project Structure
todo_cli/
├── Cargo.toml # Project configuration & dependencies
└── src/
├── main.rs # CLI entrypoint
├── models.rs # Task model (structs & enums)
└── storage.rs # JSON storage handler

yaml
Copy code

---

## 🚀 Installation

Clone the repository:

git clone https://https://github.com/Gen3ratorX/todo_cli.git
cd todo_cli


Build in release mode:
cargo build --release


Install globally:
Copy code
cargo install --path .


Now you can run it anywhere as:
todo


📖 Usage
Add a new task
todo add "Prepare for job interview"

List all tasks
todo list


Mark a task as done
todo done 1

Remove a task
todo remove 2


💾 Storage
All tasks are saved automatically to a JSON file:
todo.json

This ensures your tasks persist even after closing the terminal.

🎯 Why This Project Matters
This project shows:

Practical Rust usage (ownership, modules, error handling).

Industry-standard CLI design (Clap-based commands).

Real-world persistence (Serde + JSON).

It’s a great beginner-to-intermediate Rust project that mimics tools companies build internally for task automation.
=======
# todo_cli
>>>>>>> c8485d6fb1045a34e084ee2d24cbd0939e2e90ad
