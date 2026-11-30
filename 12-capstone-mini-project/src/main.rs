// ============================================================================
// Module 12: Capstone Mini-Project — Smart Rust Study Tracker CLI
// Combines structs, enums, traits, ownership, Result<T, E>, iterators & tests!
//
// Try running:
//   cargo run -p capstone-mini-project
//   cargo run -p capstone-mini-project -- high
//   cargo run -p capstone-mini-project -- search ownership
// ============================================================================

use std::env;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Priority {
    Low,
    Medium,
    High,
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Priority::Low => "🟢 Low   ",
            Priority::Medium => "🟡 Medium",
            Priority::High => "🔴 High  ",
        };
        write!(f, "{label}")
    }
}

#[derive(Debug, PartialEq)]
enum TaskError {
    EmptyTitle,
    NotFound(u32),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskError::EmptyTitle => write!(f, "Task title cannot be blank"),
            TaskError::NotFound(id) => write!(f, "No task found with ID #{id}"),
        }
    }
}

#[derive(Debug, Clone)]
struct StudyTask {
    id: u32,
    title: String,
    priority: Priority,
    completed: bool,
}

impl fmt::Display for StudyTask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let check = if self.completed { "✅" } else { "⬜" };
        write!(
            f,
            "#{:<2} | {} | {} | {}",
            self.id, check, self.priority, self.title
        )
    }
}

struct StudyBoard {
    tasks: Vec<StudyTask>,
    next_id: u32,
}

impl StudyBoard {
    fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    fn add_task(&mut self, title: &str, priority: Priority) -> Result<u32, TaskError> {
        let clean = title.trim();
        if clean.is_empty() {
            return Err(TaskError::EmptyTitle);
        }
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.push(StudyTask {
            id,
            title: clean.to_string(),
            priority,
            completed: false,
        });
        Ok(id)
    }

    fn complete_task(&mut self, id: u32) -> Result<(), TaskError> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(TaskError::NotFound(id))?;
        task.completed = true;
        Ok(())
    }

    fn completion_percentage(&self) -> f64 {
        if self.tasks.is_empty() {
            return 0.0;
        }
        let done = self.tasks.iter().filter(|t| t.completed).count();
        (done as f64 / self.tasks.len() as f64) * 100.0
    }

    fn search(&self, query: &str) -> Vec<&StudyTask> {
        let q = query.to_lowercase();
        self.tasks
            .iter()
            .filter(|t| t.title.to_lowercase().contains(&q))
            .collect()
    }
}

fn seed_sample_board() -> Result<StudyBoard, TaskError> {
    let mut board = StudyBoard::new();
    let t1 = board.add_task("Install rustup, rustc, and cargo", Priority::High)?;
    let t2 = board.add_task("Master Ownership, Borrowing & Slices", Priority::High)?;
    board.add_task("Practice Enums, Option<T> & Result<T, E>", Priority::Medium)?;
    board.add_task("Build pure-Rust AI Perceptron in Module 11", Priority::High)?;
    board.add_task("Share repo on GitHub & LinkedIn", Priority::Low)?;

    board.complete_task(t1)?;
    board.complete_task(t2)?;
    Ok(board)
}

fn main() {
    println!("============================================================");
    println!("🏆 Module 12 Capstone: Smart Rust Study & Task Tracker CLI");
    println!("============================================================\n");

    let board = match seed_sample_board() {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Startup error: {e}");
            return;
        }
    };

    let args: Vec<String> = env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("high") => {
            println!("🔴 Filtering HIGH-priority tasks only:\n");
            for task in board.tasks.iter().filter(|t| t.priority == Priority::High) {
                println!("  {task}");
            }
        }
        Some("search") => {
            let keyword = args.get(1).map(String::as_str).unwrap_or("");
            println!("🔍 Search results for \"{keyword}\":\n");
            for task in board.search(keyword) {
                println!("  {task}");
            }
        }
        _ => {
            println!("📋 All Roadmap Tasks:\n");
            for task in &board.tasks {
                println!("  {task}");
            }
            println!(
                "\n📊 Progress: {:.0}% complete ({}/{} tasks done)",
                board.completion_percentage(),
                board.tasks.iter().filter(|t| t.completed).count(),
                board.tasks.len()
            );
            println!("\n💡 Try CLI filters: `cargo run -- high` or `cargo run -- search ai`");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_tracks_completion_and_rejects_invalid_inputs() {
        let mut board = StudyBoard::new();
        assert_eq!(
            board.add_task("   ", Priority::Low),
            Err(TaskError::EmptyTitle)
        );

        let id1 = board.add_task("Learn Rust", Priority::High).unwrap();
        let _id2 = board.add_task("Build AI Engine", Priority::Medium).unwrap();

        board.complete_task(id1).unwrap();
        assert_eq!(board.complete_task(999), Err(TaskError::NotFound(999)));
        assert!((board.completion_percentage() - 50.0).abs() < 1e-6);
        assert_eq!(board.search("ai").len(), 1);
    }
}
