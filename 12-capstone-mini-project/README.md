# 🏆 Module 12: Capstone Project — Smart Rust Study Tracker CLI

<div align="center">

[⬅️ Previous: 11 Rust for AI & ML](../11-rust-for-ai-and-ml/README.md) • [🏠 Home](../README.md)

![Level: Capstone](https://img.shields.io/badge/Level-Capstone%20Project-8957e5?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-CLI%20App-2ea043?style=flat-square)

</div>

---

## 🎯 Putting Every Concept Together!

Reading small snippets is great — building a **cohesive mini-application** cements everything in your mind! This capstone CLI brings together concepts from the entire repository:

| Concept Used | Where It Appears in [`src/main.rs`](./src/main.rs) |
| :--- | :--- |
| **`struct` & `impl`** (Mod 04) | `StudyTask` and `StudyBoard` domain models |
| **`enum` & `match`** (Mod 04) | `Priority` (`Low`, `Medium`, `High`) and `TaskError` |
| **Ownership & Borrowing** (Mod 03) | `&self` queries, `&mut self` updates, `&str` search filters |
| **`Vec<T>` Collections** (Mod 05) | Dynamic task storage inside `StudyBoard` |
| **`Result<T, E>` & `?`** (Mod 06) | Validating empty titles and non-existent task IDs safely |
| **`Display` Trait** (Mod 07) | Clean custom terminal formatting (`println!("{task}")`) |
| **Iterators & Closures** (Mod 08) | Filtering high-priority tasks, searching keywords, calculating progress % |
| **Unit Tests** (Mod 09) | Full test suite verifying creation, completion, and error edge cases |

```mermaid
flowchart LR
    CLI["⌨️ CLI Args\n(list / high / search)"] --> Board["🗂️ StudyBoard"]
    Board --> Validate["🛡️ Result&lt;u32, TaskError&gt;"]
    Board --> Pipeline["⚡ Iterator Analytics\nCompletion % &amp; Filters"]
    Pipeline --> Output["📊 Formatted Terminal Dashboard"]
```

---

## ▶️ Run the Capstone CLI

Try running it in different modes right from your terminal!

```bash
cd 12-capstone-mini-project

# 1. Default full dashboard showcase
cargo run

# 2. Show only HIGH-priority tasks
cargo run -- high

# 3. Search tasks by keyword (case-insensitive)
cargo run -- search ai

# 4. Run the automated test suite
cargo test
```

---

## 🚀 Ideas to Extend Your Portfolio Version

Want to make this project uniquely yours on GitHub? Try adding:
1. **JSON Persistence:** Add `serde` + `serde_json` to `Cargo.toml` so tasks save to `tasks.json` on disk!
2. **Due Dates:** Add an `Option<String>` due-date field to `StudyTask`.
3. **Interactive Colored Terminal:** Add the `colored` or `clap` crate for rich CLI flags (`--add`, `--done`).

---

<div align="center">

🎉 **You made it from Module 00 all the way to the Capstone!** 🎉  
[⬅️ Previous: 11 Rust for AI & ML](../11-rust-for-ai-and-ml/README.md) • [🏠 Back to Root README](../README.md)

</div>
