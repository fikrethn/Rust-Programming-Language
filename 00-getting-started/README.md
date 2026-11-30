# 👋 Module 00: Getting Started with Programming & Rust

<div align="center">

[🏠 Home](../README.md) • [➡️ Next: 01 Variables & Data Types](../01-variables-and-data-types/README.md)

![Level: Beginner](https://img.shields.io/badge/Level-Absolute%20Beginner-2ea043?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-cargo%20run-f74c00?style=flat-square)

</div>

---

## 🧠 Never Coded Before? Start Here!

**What is a computer program?**  
Computers are remarkably fast, yet they have zero imagination. They only understand binary electrical signals (`0`s and `1`s). A **programming language** like Rust lets humans write clear, logical recipes (*source code*) and translate them into ultra-fast machine instructions (*compiling*).

```mermaid
flowchart LR
    A["📝 Source Code\n(src/main.rs)"] --> B["🦀 Rust Compiler\n(rustc / cargo)"]
    B --> C{"Any Mistakes?"}
    C -- "Yes ❌" --> D["💡 Friendly Error Hint\n(Fix before running)"]
    C -- "No ✅" --> E["⚡ Native Executable\n(Runs at hardware speed)"]
```

> [!TIP]
> Unlike interpreted languages (like Python or JavaScript) that read code line-by-line *while* running, Rust translates your **entire program ahead of time**. That is why Rust catches bugs early and runs dramatically faster!

---

## 🧰 Meet Your Two Best Friends: `rustc` & `cargo`

| Tool | Real-World Analogy | What It Does |
| :--- | :--- | :--- |
| **`rustc`** | 🔧 The Engine | Translates a `.rs` file directly into an executable binary |
| **`cargo`** | 🧑‍✈️ The Workshop Manager | Creates projects, downloads libraries (*crates*), builds, tests, and runs code |

Every Cargo project has two tiny essentials:
```text
00-getting-started/
├── Cargo.toml      # 📋 Project ID card (name, version, dependencies)
└── src/
    └── main.rs     # 🚀 Where your Rust code lives!
```

---

## 🔍 Anatomy of Your First Rust Program

```rust
fn main() {
    println!("Hello, Rust world! 🦀");
}
```

Let's break down every single symbol — nothing is magic:

1. **`fn`** — Short for *function* (a named block of instructions).
2. **`main`** — A special reserved name. Every executable Rust program **always** starts inside `fn main()`. Think of it as the front door of a house.
3. **`()`** — Parentheses hold inputs (*parameters*). Empty `()` means no inputs needed.
4. **`{ ... }`** — Curly braces wrap the body of instructions belonging to `main`.
5. **`println!(...)`** — Prints text to your screen. Notice the **`!`**! In Rust, `!` means this is a **macro** (a supercharged helper that can take flexible formatting arguments).
6. **`;`** — Semicolon marks the end of a statement, just like a period `.` at the end of an English sentence.

---

## 🎨 Formatting Text & Comments

```rust
// Double slashes start a comment — the computer completely ignores this line!

fn main() {
    let language = "Rust";
    let year = 2015;

    // Put variable names or {} placeholders directly inside quotes:
    println!("Welcome to {language}, first stabilized in {year}!");

    // Debug printing {:?} is super handy for inspecting lists or complex data:
    println!(" Quick math: 6 * 7 = {}", 6 * 7);
    println!(" Debug list: {:?}", [10, 20, 30]);
}
```

> [!IMPORTANT]
> Forgetting the `!` in `println!("Hi");` is the #1 mistake every newcomer makes! If you write `println("Hi")`, Rust will politely say: *"help: use `!` to invoke the macro: `println!`"* — see how helpful the compiler is?

---

## ▶️ Run the Code in This Folder

Open [`src/main.rs`](./src/main.rs) to read the annotated code, or run it in your terminal:

```bash
cd 00-getting-started
cargo run
```

---

## 🧪 Mini Practice Challenges

1. Edit [`src/main.rs`](./src/main.rs) to print **your own name** and **why you are learning Rust**.
2. Try deleting the `!` in `println!` and run `cargo check` just to meet Rust's helpful error message!

---

<div align="center">

[🏠 Home](../README.md) • [➡️ Next: 01 Variables & Data Types](../01-variables-and-data-types/README.md)

</div>
