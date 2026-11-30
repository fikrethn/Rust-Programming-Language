# 👋 Module 00: Getting Started with Programming & Rust

<div align="center">

[🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 01 Variables & Data Types](../01-variables-and-data-types/README.md)

![Level: Absolute Beginner](https://img.shields.io/badge/Level-Absolute%20Beginner-2ea043?style=flat-square)
![Edition: 2021](https://img.shields.io/badge/Rust%20Edition-2021-f74c00?style=flat-square)
![Dependencies: Zero](https://img.shields.io/badge/Dependencies-Zero%20(std%20only)-007ec6?style=flat-square)

</div>

---

Welcome! Whether you are switching from another language or you have **never written a single line of code in your entire life**, this chapter starts from absolute zero. No jargon is assumed — every word, symbol, and punctuation mark will be translated into plain English.

---

## ☕ Zero-Code Everyday Analogy: The Master Chef & Recipe Translator

### Why Do Programming Languages Exist at All?

Deep inside your laptop or phone sits a processor chip (CPU) made of billions of microscopic electrical switches. Each switch can only do two things: turn **OFF (`0`)** or turn **ON (`1`)**.

Because of that physical hardware reality, your computer literally only understands giant streams of binary numbers like `01001000 01101001`. Humans are terrible at reading billions of `0`s and `1`s, while computers cannot understand casual English conversations.

A **programming language** is the bridge between you and the machine:
- **Source Code** is a crystal-clear, step-by-step recipe written by a human in a `.rs` text file (like `src/main.rs`).
- **Machine Code (Binary)** is the native `0`s and `1`s your CPU executes at lightning speed.

### Compiler (`rustc`) vs. Interpreter (Python / JavaScript)

Imagine an English-speaking Master Chef wants a French-only kitchen crew to cook a 50-page banquet menu. There are **two ways** to translate that cookbook:

| Approach | Everyday Kitchen Analogy | Programming Equivalent | Pros & Trade-offs |
| :--- | :--- | :--- | :--- |
| **Live Interpreter** *(Python, JS)* | A translator stands next to the hot stove on live TV, reading **one line at a time** out loud while the cooks chop and fry. | An interpreter program reads your code line-by-line *while* the app is running. | Quick to start, **but** slower (translating every single time!) and if Page 49 has a typo, dinner crashes on live TV! |
| **Ahead-of-Time Compiler** *(Rust `rustc`, C++)* | Before anyone turns on a stove, a master translator reads the **entire 50-page cookbook**, catches every typo upfront, and prints a laminated French edition for the crew. | **`rustc`** translates your entire `.rs` program into a standalone native executable *before* it runs. | Catches bugs **before** users ever run your app, and runs at raw hardware speed with zero translator overhead! |

```mermaid
flowchart LR
    A["📝 Human Recipe (src/main.rs)"] --> B["🦀 Rust Compiler (rustc)"]
    B --> C{"Any Typos or Bugs?"}
    C -- "Yes ❌" --> D["💡 Friendly Coach Message (Fix before cooking!)"]
    C -- "No ✅" --> E["⚡ Native Binary (.exe / app)"]
    E --> F["🖥️ Runs Directly on CPU (0s & 1s)"]
```

> [!TIP]
> Think of the Rust compiler (`rustc`) not as a strict teacher grading you harshly, but as a **friendly co-pilot** proofreading your recipe *before* your customers ever taste a dish!

---

## 🌍 How Rust Compares to Python, JavaScript & C++

Historically, programmers had to make a painful choice: pick an **easy, friendly language** (like Python or JavaScript) that runs slower, or pick a **blazingly fast systems language** (like C or C++) notorious for cryptic crashes and headaches setting up tools.

Rust was created to give you **both**: C++-level raw hardware speed *plus* modern tooling (`cargo`) as pleasant as Python or JavaScript — with rock-solid safety guarantees.

| Feature | 🐍 Python | 🌐 JavaScript (Node.js) | ⚙️ C++ | 🦀 Rust |
| :--- | :--- | :--- | :--- | :--- |
| **How it runs** | Interpreted | JIT-Compiled / Interpreted | Compiled to Machine Code | **Compiled to Machine Code** |
| **Raw Execution Speed** | 🐢 Slower (10x–50x slower) | 🏃 Fast | ⚡ Maximum Hardware Speed | **⚡ Maximum Hardware Speed** |
| **Built-in Project Tool** | Scattered (`pip`, `venv`, `uv`) | `npm` / `pnpm` | None built-in (`CMake`, etc.) | **`cargo` (All-in-One!)** |
| **Error Messages** | Runtime tracebacks | Runtime exceptions | Infamously cryptic | **Best-in-class helpful hints** |
| **Memory Safety** | Garbage Collected (pauses) | Garbage Collected (pauses) | Manual (easy to crash!) | **Guaranteed at Compile Time** |

Look at `"Hello, World!"` side-by-side across three languages:

```python
# Python: super short, but needs Python installed to interpret every run
print("Hello, World!")
```

```cpp
// C++: fast native binary, but no standard built-in package manager
#include <iostream>
int main() {
    std::cout << "Hello, World!\n";
    return 0;
}
```

```rust
// Rust: clean, readable, and `cargo run` compiles + runs a native binary!
fn main() {
    println!("Hello, World!");
}
```

---

## 🧰 Cargo & Project Anatomy Explained Step-by-Step

When you install Rust, you get two tools working side by side:
1. **`rustc`** — The **Rust Compiler** itself (the engine that turns `.rs` code into machine code).
2. **`cargo`** — Your **Workshop Manager**. You will use `cargo` 99% of the time! It creates folders, invokes `rustc`, runs tests, checks code quality, and manages libraries (*crates*).

### Folder Anatomy of `00-getting-started`

```text
00-getting-started/
├── Cargo.toml                  # 📋 Project ID card (name, version, Rust edition)
├── README.md                   # 📖 The chapter guide you are reading right now
├── src/
│   └── main.rs                 # 🚪 Main program entry point (`cargo run`)
└── examples/
    ├── business_card.rs        # 🪪 Mini-app 1: Business Card & Café Receipt
    └── execution_steps.rs      # 🪜 Mini-app 2: Execution Flow & Progress Bar
```

- **`Cargo.toml`**: Written in TOML (*Tom's Obvious, Minimal Language*). It tells Cargo your package's `name = "getting-started"`, `version = "0.1.0"`, and `edition = "2021"`.
- **`src/main.rs`**: `src` is short for *source*. Cargo automatically looks for `src/main.rs` as the front door of your application.

### Essential `cargo` Commands Cheat Sheet

| Command | Plain-English Meaning | When to Use It |
| :--- | :--- | :--- |
| `cargo new my_app` | Creates a brand-new folder with `Cargo.toml` and `src/main.rs` ready to go. | Starting a fresh project from scratch. |
| `cargo check` | Proofreads your code for mistakes **without** spending time building an executable file. | Every few minutes while editing — super fast! |
| `cargo run` | Compiles your code (in Debug mode) and immediately runs the program in your terminal. | Testing and seeing your program's output live. |
| `cargo build --release` | Spends extra time optimizing every instruction for maximum speed (`target/release/`). | Shipping your finished app or benchmarking speed. |
| `cargo test` | Runs all automated `#[test]` functions to verify your math and logic still work. | Making sure changes didn't break anything. |
| `cargo clippy` | Runs Rust's smart style & bug linter to suggest cleaner, more idiomatic code. | Polishing your code to professional standards. |

---

## 🔬 Line-by-Line & Word-by-Word Dissection

Let's put a magnifying glass over every symbol you will see in `src/main.rs` so **zero** punctuation feels mysterious:

```rust
// A single-line comment ignored by the computer
fn main() {
    println!("Hello, {}! Price: ${:.2}", "Ferris", 4.5);
}
```

### 1. Structure Symbols (`fn`, `main`, `()`, `{}`, `;`)

| Piece | Name | Exact Translation for Humans |
| :--- | :--- | :--- |
| `fn` | **Function keyword** | Short for *function* — declares a named recipe of steps. |
| `main` | **Entry-point name** | Reserved name! Every Rust program starts right inside `fn main()`. |
| `()` | **Parentheses** | Holds input ingredients (*parameters*). Empty `()` means "needs zero inputs". |
| `{ ... }` | **Curly braces** | Marks the **start `{`** and **end `}`** of a block of code (the walls of the room). |
| `;` | **Semicolon** | Marks the end of an instruction, just like a period `.` ends an English sentence. |
| `// ...` | **Line comment** | Everything until the end of the line is a note for humans; `rustc` ignores it. |
| `/* ... */` | **Block comment** | Multi-line note for humans; everything between `/*` and `*/` is ignored. |

### 2. Printing Macros (`println!`, `print!`, `eprintln!`)

> [!NOTE]
> **Why is there an exclamation mark `!` in `println!`?**  
> In Rust, normal functions look like `do_something()`. When a name ends with **`!`**, it is a **Macro** — a compile-time code generator that can accept a *variable number of arguments* and verify your `{}` placeholders before your code ever runs!

- **`println!("Hi");`** — Prints `"Hi"` to Standard Output (`stdout`) **and** moves the cursor to a brand-new line (like pressing <kbd>Enter</kbd>).
- **`print!("Loading...");`** — Prints `"Loading..."` **without** starting a new line, so the next print continues right beside it.
- **`eprintln!("Warning!");`** — Prints to Standard Error (`stderr`), the dedicated channel for warnings, diagnostics, and error logs.

### 3. Placeholders, Alignment & Debug Formatting

Inside double quotes `"..."`, curly braces `{}` become fill-in-the-blank slots:

| Placeholder | Mode / Meaning | Example Code | Output Printed |
| :--- | :--- | :--- | :--- |
| `{}` | **Display** (clean user output) | `println!("2 + 3 = {}", 2 + 3);` | `2 + 3 = 5` |
| `{name}` | **Named variable** slot | `println!("Hi, {name}!");` | `Hi, Ferris!` |
| `{:.2}` | **2 decimal places** | `println!("${:.2}", 4.5);` | `$4.50` |
| `{:>8}` | **Right-align** in 8 spaces | `println!("[{:>8}]", 42);` | `[      42]` |
| `{:<8}` | **Left-align** in 8 spaces | `println!("[{:<8}]", "Tea");` | `[Tea     ]` |
| `{:0>4}` | **Zero-pad** to width 4 | `println!("#{:0>4}", 7);` | `#0007` |
| `{:?}` | **Debug** (compact developer view) | `println!("{:?}", [1, 2, 3]);` | `[1, 2, 3]` |
| `{:#?}` | **Pretty Debug** (indented multi-line) | `println!("{:#?}", (10, 20));` | Multi-line tuple |
| `\n` `\t` `\"` | **Escape characters** | `println!("A\t\"B\"\nC");` | Tab, quote, newline |

> [!TIP]
> What if you actually want to print literal `{}` curly braces on screen without Rust treating them as a placeholder? Double them up! Writing `println!("Use {{}} here");` prints `Use {} here`.

---

## 💥 Common Beginner Mistakes & Friendly Compiler Messages

Making mistakes is how every programmer learns! Here are the **top 3 errors** every Rust newcomer meets in week one — and how `rustc` coaches you through fixing each one.

### Mistake 1: Forgetting the `!` on `println!`

```rust
fn main() {
    println("Hello, Rust!"); // ❌ Oops! Missing `!`
}
```

**What `rustc` says:**
```text
error[E0423]: expected function, found macro `println`
 --> src/main.rs:2:5
  |
2 |     println("Hello, Rust!");
  |     ^^^^^^^ not a function
  |
help: use `!` to invoke the macro
  |
2 |     println!("Hello, Rust!");
  |            +
```
**Fix:** Add `!` right after `println` -> `println!("Hello, Rust!");`. Rust literally points an arrow `+` at the exact spot!

### Mistake 2: Forgetting a Closing Semicolon `;`

```rust
fn main() {
    println!("Step 1") // ❌ Missing `;` at the end of this statement!
    println!("Step 2");
}
```

**What `rustc` says:**
```text
error: expected `;`, found `println`
 --> src/main.rs:2:23
  |
2 |     println!("Step 1")
  |                       ^ help: add `;` here
3 |     println!("Step 2");
  |     ------- unexpected token
```
**Fix:** End every statement with `;` -> `println!("Step 1");`.

### Mistake 3: Using Single Quotes `'Hello'` Instead of Double Quotes `"Hello"`

In Python or JavaScript, `'Hello'` and `"Hello"` mean the exact same thing. **Not in Rust!**
- **Single quotes `'A'`** hold **one single character** (`char`), like `'R'` or `'🦀'`.
- **Double quotes `"Hello"`** hold **text strings** of any length (`""`, `"A"`, `"Hello, World!"`).

```rust
fn main() {
    println!('Hello!'); // ❌ Single quotes cannot hold multiple characters!
}
```

**What `rustc` says:**
```text
error: character literal may only contain one codepoint
 --> src/main.rs:2:14
  |
2 |     println!('Hello!');
  |              ^^^^^^^^
  |
help: if you meant to write a string literal, use double quotes
  |
2 |     println!("Hello!");
  |              ~      ~
```
**Fix:** Always wrap text strings in double quotes `"Hello!"`.

---

## 🛠️ Hands-On Examples in This Folder

Everything in this chapter is 100% runnable right now! Run these commands from the workspace root (or omit `-p getting-started` if your terminal is already inside `00-getting-started/`):

| Target File | Command to Run | What You Will See |
| :--- | :--- | :--- |
| [`src/main.rs`](./src/main.rs) | `cargo run -p getting-started` | Interactive 6-part tour of `println!`, `print!`, `{}` math, `{:.2}` padding, `{:?}` vs `{:#?}`, and `\n` escapes. |
| [`examples/business_card.rs`](./examples/business_card.rs) | `cargo run -p getting-started --example business_card` | Renders a bordered **Developer Business Card** and a **Ferris Roasters Café Receipt** with live tax math. |
| [`examples/execution_steps.rs`](./examples/execution_steps.rs) | `cargo run -p getting-started --example execution_steps` | Visualizes top-to-bottom `main()` flow, helper `fn` jumps, `println!` vs `eprintln!`, and an ASCII progress bar. |
| **Unit Tests** | `cargo test -p getting-started` | Runs automated test suites verifying formatting and progress-bar logic across the module. |

---

## 🧩 Practice Exercises

Try solving these three beginner challenges on your own inside `src/main.rs` before clicking **View Solution**!

### Exercise 1: Your Personal Rustacean Badge 🪪
Write a `main` function that prints a 3-line boxed introduction showing **your name**, **your dream Rust project**, and **how many hours a week** you plan to practice — plus compute how many hours that equals in a **52-week year** right inside `{}`!

<details>
<summary>💡 View Solution</summary>

```rust
fn main() {
    let name = "Sam";
    let dream_project = "a multiplayer space game";
    let hours_per_week = 5;

    println!("========================================");
    println!("👋 Hi, I'm {name}!");
    println!("🚀 Goal: Build {dream_project} in Rust.");
    println!(
        "⏱️  {hours_per_week} hrs/week = {} hours of Rust in 1 year!",
        hours_per_week * 52
    );
    println!("========================================");
}
```

</details>

### Exercise 2: Neat Bookstore Price Tag Alignment 📚
Print a mini 2-row table with left-aligned book titles (`{:<18}`) and right-aligned dollar prices formatted to **2 decimal places** (`{:>6.2}`) for:
- `"The Rust Book"` at `39.9`
- `"CLI Craft"` at `24.5`
Include a `TOTAL` row that adds both prices together!

<details>
<summary>💡 View Solution</summary>

```rust
fn main() {
    let book_one_price = 39.9_f64;
    let book_two_price = 24.5_f64;
    let total = book_one_price + book_two_price;

    println!("{:<18} | {:>7}", "Title", "Price");
    println!("-------------------|--------");
    println!("{:<18} | ${:>6.2}", "The Rust Book", book_one_price);
    println!("{:<18} | ${:>6.2}", "CLI Craft", book_two_price);
    println!("-------------------|--------");
    println!("{:<18} | ${:>6.2}", "TOTAL", total);
}
```

</details>

### Exercise 3: Debug Inspector & Diagnostic Logger 🔍
1. Create a list of 4 temperatures: `[18.5, 21.0, 23.4, 19.8]`.
2. Print it compactly on one line using `{:?}`, and pretty-printed across multiple lines using `{:#?}`.
3. Send a status message `"Sensor check complete"` to **Standard Error** using `eprintln!`.

<details>
<summary>💡 View Solution</summary>

```rust
fn main() {
    let temperatures = [18.5, 21.0, 23.4, 19.8];

    println!("Compact view: {temperatures:?}");
    println!("Pretty view:\n{temperatures:#?}");

    eprintln!("[STATUS] Sensor check complete");
}
```

</details>

---

<div align="center">

[🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 01 Variables & Data Types](../01-variables-and-data-types/README.md)

</div>
