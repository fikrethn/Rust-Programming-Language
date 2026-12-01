# 🏆 Module 12: Capstone Projects — Building Real CLI Applications

<div align="center">

[⬅️ Previous: 11 Rust for AI & ML](../11-rust-for-ai-and-ml/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md)

![Level: Capstone](https://img.shields.io/badge/Level-Capstone%20Projects-8957e5?style=flat-square)
![Apps](https://img.shields.io/badge/Included-2%20Complete%20CLI%20Apps-2ea043?style=flat-square)

</div>

---

## ☕ How Experienced Developers Design a Real Application

Beginners often stare at a blank `main.rs` file wondering: *"Where do I even start?!"*  
Here is the exact **4-Step Blueprint** Rust engineers follow for almost every project — whether it's a CLI tool, a web API, or an AI microservice:

```mermaid
flowchart LR
    S1["1️⃣ Model Your Data\n(`struct` & `enum`)"] --> S2["2️⃣ Define Valid Errors\n(`enum TaskError` + `Display`)"]
    S2 --> S3["3️⃣ Attach Safe Actions\n(`impl` methods + `Result` + iterators)"]
    S3 --> S4["4️⃣ Thin CLI Front Door + Tests\n(`fn main()` + `#[cfg(test)]`)"]
```

1. **Step 1 — Nouns become `struct`s and `enum`s:** What exists in our app? (`StudyTask`, `Priority`, `Expense`, `Category`).
2. **Step 2 — What could go wrong becomes an Error `enum`:** Empty title? Negative dollar amount? Non-existent ID? Put them in `TaskError` / `BudgetError`.
3. **Step 3 — Verbs become `impl` methods:** `add_task(&mut self)`, `complete_task(&mut self)`, `search(&self)` — keeping business logic 100% separate from printing!
4. **Step 4 — `fn main()` just connects user arguments to your methods**, while `#[cfg(test)]` proves every rule works!

---

## 🔬 Architecture Tour of Our Two Capstone Apps

### 🗂️ Capstone App #1: Smart Rust Study Tracker (`src/main.rs`)

| Rust Feature | Module Learned | How It Powers `StudyBoard` |
| :--- | :---: | :--- |
| **`enum Priority` + `Display`** | Mod 04 & 07 | Formats `Low`, `Medium`, `High` cleanly with emoji badges |
| **`enum TaskError` + `?`** | Mod 06 | Prevents blank tasks and invalid IDs without crashing |
| **`Vec<StudyTask>`** | Mod 05 | Stores growable task list in contiguous Heap memory |
| **`.iter().filter(...)`** | Mod 08 | Powers instant keyword search, high-priority filter & progress % |
| **`std::env::args()`** | Mod 12 | Reads terminal CLI flags (`high`, `search <word>`, `stats`) |

### 💰 Capstone App #2: Personal Budget & Expense Analyzer (`examples/personal_expense_tracker.rs`)

A complete second mini-application demonstrating financial modeling in Rust:
- Stores money safely in **integer cents (`u64`)** so floating-point rounding (`0.1 + 0.2 = 0.30000000000000004` in JS/Python!) **never** corrupts your wallet balance!
- Groups spending across categories (`Food`, `Housing`, `Tech`, `Education`) using **`HashMap<Category, u64>`**.
- Triggers budget threshold warnings (`⚠️ Over 80% budget!`) and prints ASCII bar charts right in your terminal!

> [!TIP]
> **Why store money as integer cents (`u64` / `i64`) instead of `f64`?**  
> Every bank and payment processor (like Stripe) stores `$19.99` as `1999` cents! Binary floating-point numbers cannot represent `0.10` exact to infinite decimals, whereas integer math is **100% exact to the penny**.

---

## 🛠️ Run Both Capstone Applications

```bash
# 1. Capstone #1: Smart Study Tracker (Default Dashboard)
cargo run -p capstone-mini-project

# Filter only HIGH priority tasks:
cargo run -p capstone-mini-project -- high

# Case-insensitive keyword search:
cargo run -p capstone-mini-project -- search ownership

# 2. Capstone #2: Personal Budget & Expense Tracker (with ASCII Charts!)
cargo run -p capstone-mini-project --example personal_expense_tracker

# 3. Verify all unit tests across both capstones:
cargo test -p capstone-mini-project --all-targets
```

---

## 🧩 Next-Level Portfolio Challenges (With Starter Blueprints!)

### Challenge 1: Add a `stats` Subcommand to `StudyBoard`
Add a `"stats"` branch in `main.rs` that prints how many tasks are `High`, `Medium`, and `Low` priority!

<details>
<summary>💡 View Solution</summary>

```rust
let high = board.tasks.iter().filter(|t| t.priority == Priority::High).count();
let med  = board.tasks.iter().filter(|t| t.priority == Priority::Medium).count();
let low  = board.tasks.iter().filter(|t| t.priority == Priority::Low).count();
println!("Breakdown -> High: {high}, Medium: {med}, Low: {low}");
```
</details>

### Challenge 2: Save & Load Tasks to Disk (Pure `std::fs`!)
Use `std::fs::write("tasks.tsv", content)` to export your task board to a tab-separated file!

<details>
<summary>💡 View Solution</summary>

```rust
fn export_tsv(board: &StudyBoard) -> String {
    board
        .tasks
        .iter()
        .map(|t| format!("{}\t{}\t{}\n", t.id, t.completed, t.title))
        .collect()
}
// Save with: std::fs::write("tasks.tsv", export_tsv(&board))?;
```
</details>

---

## 🎓 Where to Go After Completing Module 12?

Congratulations — you now know the core mental models behind **every production Rust codebase**! Depending on what excites you most, explore:
- 🌐 **Web Backends & APIs:** [`axum`](https://github.com/tokio-rs/axum) + [`tokio`](https://tokio.rs) + [`sqlx`](https://github.com/launchbadge/sqlx)
- 🤖 **AI & Deep Learning:** [`candle`](https://github.com/huggingface/candle) + [`burn`](https://burn.dev) + [`pyo3`](https://pyo3.rs)
- 🖥️ **CLI & Terminal UIs:** [`clap`](https://github.com/clap-rs/clap) + [`ratatui`](https://ratatui.rs)
- 🦀 **Desktop & Mobile Apps:** [`tauri`](https://tauri.app)

---

<div align="center">

🎉 **You went from Zero Coding Experience to Systems, Concurrency & AI in Rust!** 🎉  
[⬅️ Previous: 11 Rust for AI & ML](../11-rust-for-ai-and-ml/README.md) • [🏠 Back to Root README](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md)

</div>
