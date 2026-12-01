<div align="center">

<img src="./assets/banner.svg" alt="Rust Programming Language Banner" width="100%" />

<br />

[![Rust](https://img.shields.io/badge/Rust-Stable%20%7C%202021%20Edition-f74c00?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![CI](https://img.shields.io/github/actions/workflow/status/fikrethn/Rust-Programming-Language/ci.yml?branch=main&style=for-the-badge&label=CI%20Tests)](https://github.com/fikrethn/Rust-Programming-Language/actions)
[![Level](https://img.shields.io/badge/Level-Zero%20to%20Advanced-ffb347?style=for-the-badge)](#%EF%B8%8F-learning-roadmap--modules)
[![AI Ready](https://img.shields.io/badge/Focus-Systems%20%26%20AI-8957e5?style=for-the-badge)](#-why-rust-in-artificial-intelligence-ai--ml)
[![Runnable](https://img.shields.io/badge/Code-38%20Runnable%20Programs%20%26%20Tests-2ea043?style=for-the-badge)](#%EF%B8%8F-how-to-use-this-repository)
[![License: MIT](https://img.shields.io/badge/License-MIT-0969da?style=for-the-badge)](./LICENSE)

**A clean, visual, step-by-step textbook & hands-on lab for learning Rust from absolute scratch — even if you have never written a single line of code before.**

[📖 Beginner Symbol Glossary](./GLOSSARY.md) •
[🦀 What is Rust?](#-what-is-rust) •
[🤖 Why Rust in AI?](#-why-rust-in-artificial-intelligence-ai--ml) •
[🛠️ Installation](#%EF%B8%8F-how-to-install-rust) •
[🗺️ Modules & 25+ Real Apps](#%EF%B8%8F-learning-roadmap--modules) •
[⚡ Cheat Sheet](#-quick-cheat-sheet)

</div>

---

> [!IMPORTANT]
> **🆕 Brand-New to Programming?**  
> Don't worry about unfamiliar symbols like `::`, `->`, `&mut`, or `?`! Keep our **[📖 Plain-English Glossary & Rust Symbol Decoder (`GLOSSARY.md`)](./GLOSSARY.md)** open in a tab — it translates every single punctuation mark and computer science word into everyday language, and every module below starts with a **zero-code real-life analogy**, **Python/JS/C++ comparisons**, and **step-by-step solved exercises**.

---

## 🦀 What is Rust?

Imagine building a Formula 1 race car that has **both** top-tier speed **and** an unbreakable roll cage that stops crashes *before the engine even starts*. That is **Rust**.

**Rust** is a modern programming language created at Mozilla Research and now backed by the independent **Rust Foundation** (supported by AWS, Google, Microsoft, Meta, Huawei, and Cloudflare). For nearly a decade, developers worldwide have voted Rust the **most admired programming language** in the Stack Overflow Developer Survey.

### 🧩 The Problem Rust Solves (In Simple Terms)

Historically, programmers had to pick between two uncomfortable extremes:

```mermaid
flowchart LR
    subgraph HighLevel["🐍 Python / JavaScript / Java"]
        H1["✅ Easy to write & memory-safe"]
        H2["🐢 Slower execution & heavy RAM usage"]
        H3["⏸️ 'Garbage Collector' pauses your program"]
    end

    subgraph LowLevel["⚙️ C / C++"]
        L1["⚡ Maximum hardware speed"]
        L2["💥 Easy to cause crashes & security bugs"]
        L3["😰 Manual memory management"]
    end

    subgraph RustZone["🦀 Rust (Best of Both Worlds)"]
        R1["⚡ C/C++ level native speed"]
        R2["🛡️ Memory-safe at compile time"]
        R3["🚫 Zero Garbage Collector pauses"]
    end

    HighLevel -.->|"Add Native Speed"| RustZone
    LowLevel -.->|"Add Memory Safety"| RustZone
```

| Feature | 🐍 Python / JS | ⚙️ C / C++ | 🦀 **Rust** |
| :--- | :---: | :---: | :---: |
| **Execution Speed** | Moderate / Slow | ⚡ Blazing Fast | ⚡ **Blazing Fast** |
| **Memory Safety** | ✅ Yes (via GC) | ❌ Manual & risky | ✅ **Guaranteed at compile time** |
| **Garbage Collector (GC)** | Yes (uses extra RAM) | No | **No (Zero runtime overhead)** |
| **Safe Multi-Threading** | Limited / Hard | Error-prone | ✅ **"Fearless Concurrency"** |
| **Compiler Error Messages** | Runtime surprises | Cryptic messages | 💡 **Friendly teacher-like hints** |

> [!TIP]
> **New to programming?** Think of the **Rust compiler (`rustc`)** as a helpful senior engineer sitting beside you. Instead of letting your app crash in front of users at 3:00 AM, Rust catches mistakes while you are writing code and explains *how* to fix them.

---

## 🌍 What Can You Build With Rust?

Because Rust produces tiny, ultra-fast, crash-resistant binaries, it powers critical software everywhere:

- 🤖 **AI & Machine Learning Infrastructure** — High-speed LLM tokenizers, vector databases, inference servers, and tensor engines.
- 🖥️ **Operating Systems & Kernels** — Official second language in the **Linux Kernel**, core components of **Windows 11** and **Android**.
- ☁️ **Cloud & Backend Systems** — **AWS Firecracker** (powers AWS Lambda), **Cloudflare** edge proxies, **Discord** real-time services (eliminated latency spikes by switching from Go to Rust).
- 🛠️ **Blazing-Fast Developer Tools** — `uv`, `ruff`, `ripgrep`, `turbopack`, `Biome`, `tauri`, `Alacritty`.
- 🌐 **WebAssembly (Wasm)** — Run near-native Rust code directly inside web browsers (**Figma**, **1Password**, photo/video editors).
- 🔌 **Embedded, IoT & Robotics** — Microcontrollers, drones, automotive safety systems with zero operating system required (`#![no_std]`).

---

## 🤖 Why Rust in Artificial Intelligence (AI & ML)?

A common question beginners ask is: *"Wait — isn't AI written in Python?"*

Here is the industry secret: **Python is the steering wheel, while C++ and increasingly Rust are the engine under the hood.** When you train or serve modern Large Language Models (LLMs), Python alone is far too slow to process billions of words or vectors per second.

### 🔥 5 Reasons AI Teams Are Rapidly Adopting Rust

1. **⚡ Breaking the Python Bottleneck (No GIL)**
   Python's Global Interpreter Lock (GIL) restricts true CPU multi-threading. Rust effortlessly scales preprocessing, tokenization, and data loading across **all CPU cores** simultaneously.
2. **⏱️ Zero Garbage-Collection Pauses in LLM Serving**
   When thousands of users stream tokens from an AI model, a 150ms Garbage Collector pause ruins latency. Rust frees memory deterministically at compile time — zero stutters, predictable tail latency.
3. **🔒 Secure Model Loading (`safetensors`)**
   Old Python `.pkl` (pickle) model files could execute malicious code when loaded! Hugging Face built **`safetensors` in Rust** to load multi-gigabyte model weights safely and instantaneously via zero-copy memory mapping.
4. **🤝 Seamless Python Integration (`PyO3` & `Maturin`)**
   You don't have to abandon Python! With `PyO3`, engineers write high-speed logic in Rust and import it in Python (`import tokenizers`) as if it were a regular Python library.
5. **📦 Run AI Anywhere (Edge, Mobile & Browser)**
   Shipping a Python AI app often requires a 3–8 GB Docker image. A Rust AI binary (using **Candle** or **Burn**) can be a **single self-contained executable** running on a laptop, Raspberry Pi, iPhone, or inside a browser via WebAssembly.

```mermaid
flowchart TB
    User["👩‍💻 AI Researcher / App Developer (Python / HTTP API)"]
    User --> PyLayer["🐍 Thin Python API Layer (PyO3 Bindings)"]
    PyLayer --> RustCore

    subgraph RustCore["🦀 High-Performance Rust AI Stack"]
        direction LR
        T["📝 Hugging Face Tokenizers\n(Fast LLM Text Splitting)"]
        S["🛡️ Safetensors\n(Safe Zero-Copy Model Weights)"]
        P["📊 Polars / LanceDB / Qdrant\n(Dataframes & Vector Search)"]
        C["🔥 Candle & Burn\n(Pure-Rust Tensor & LLM Engines)"]
    end

    RustCore --> HW["⚡ CPU SIMD • NVIDIA CUDA • Apple Metal • WebAssembly"]
```

### 🏆 Famous AI & Data Tools Built in Rust

| Project | Organization / Ecosystem | What Rust Does Inside It |
| :--- | :--- | :--- |
| **`tokenizers`** | Hugging Face | Tokenizes a gigabyte of LLM text in under 20 seconds |
| **`safetensors`** | Hugging Face | Industry-standard safe, zero-copy format for storing AI weights |
| **`candle`** | Hugging Face | Minimalist ML/LLM framework in Rust (runs Llama, Whisper, Flux) |
| **`burn`** | Tracel AI | Full deep-learning training & inference framework in pure Rust |
| **`polars`** | Open Source | Next-gen DataFrame library (often 10x–50x faster than Pandas) |
| **`pydantic-core`** | Pydantic (OpenAI / FastAPI) | Rewritten in Rust (Pydantic v2) for **5x–50x faster** AI schema validation |
| **`qdrant` & `lancedb`** | Vector Databases | Ultra-fast RAG & embedding similarity search for AI agents |
| **`uv` & `ruff`** | Astral | Rust-powered package manager & linter now standard across AI repos |

> [!IMPORTANT]
> Want to see AI algorithms written in pure, readable Rust with **zero external dependencies**? Jump straight to [**`11-rust-for-ai-and-ml`**](./11-rust-for-ai-and-ml/) where we build a Tokenizer, Cosine Similarity Vector Search, and a trainable Neural Perceptron from scratch!

---

## 🛠️ How to Install Rust

Rust uses an official installer and version manager called **`rustup`**. Installing it automatically gives you:
- **`rustc`** — The official Rust compiler
- **`cargo`** — Rust's build tool, package manager, and test runner

### 🐧 macOS & Linux
Open your terminal and run:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
Then restart your terminal (or run `source "$HOME/.cargo/env"`).

### 🪟 Windows
**Option A (Official Installer):**
Download and run **[`rustup-init.exe`](https://win.rustup.rs/x86_64)** from [rust-lang.org/tools/install](https://www.rust-lang.org/tools/install) and follow the on-screen prompts.

**Option B (Via Winget in PowerShell):**
```powershell
winget install Rustlang.Rustup
```

> [!NOTE]
> **Windows Tip:** By default, Rust on Windows can use either the Microsoft C++ Build Tools (`msvc`) or the self-contained GNU toolchain (`stable-x86_64-pc-windows-gnu`), which requires no heavy Visual Studio installation:
> ```powershell
> rustup toolchain install stable-x86_64-pc-windows-gnu
> rustup default stable-x86_64-pc-windows-gnu
> ```

### ✅ Verify Your Installation
```bash
rustc --version
cargo --version
```

### 💻 Recommended Editor Setup
Install **[Visual Studio Code](https://code.visualstudio.com/)** + the official **[`rust-analyzer`](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)** extension for inline type hints, instant autocompletion, and one-click `Run | Debug` buttons above `fn main()`.

---

## 🗺️ Learning Roadmap & Modules

Every folder in this repository is **100% self-contained**. You can study them in order from `00` to `12`, or jump straight into the exact topic you want to learn!

```mermaid
flowchart LR
    subgraph S1["🌱 Stage 1: Zero to Basics"]
        M00["00 Getting Started"] --> M01["01 Variables & Types"] --> M02["02 Control Flow & Functions"]
    end

    subgraph S2["🔐 Stage 2: Core Rust"]
        M03["03 Ownership & Memory"] --> M04["04 Structs & Enums"] --> M05["05 Collections & Strings"] --> M06["06 Error Handling"]
    end

    subgraph S3["🚀 Stage 3: Intermediate & Advanced"]
        M07["07 Generics & Traits"] --> M08["08 Iterators & Closures"] --> M09["09 Modules & Testing"] --> M10["10 Smart Pointers & Concurrency"]
    end

    subgraph S4["🤖 Stage 4: AI & Real World"]
        M11["11 Rust for AI & ML"] --> M12["12 Capstone CLI Project"]
    end

    S1 --> S2 --> S3 --> S4
```

### 📂 Module Directory (13 Chapters + 25 Real-World Mini-Apps)

Every module includes a **350+ line visual guide** (everyday analogies, line-by-line symbol breakdowns, Python/JS/C++ comparisons, common compiler errors, and expandable exercise solutions), a core **`src/main.rs`** walkthrough, and **real-world `examples/` mini-programs**:

| # | Folder | Level | What You Will Learn | Core Tour & Real-World Hands-On Apps |
| :-: | :--- | :---: | :--- | :--- |
| **📖** | [**`GLOSSARY.md`**](./GLOSSARY.md) | 🟢 Zero-Code | Plain-English dictionary of every Rust symbol (`::`, `->`, `&mut`, `?`) & CS term | Reference Guide |
| **00** | [**`00-getting-started`**](./00-getting-started/) | 🟢 Beginner | Compiling vs interpreting, `fn main()`, `println!`, formatting, Cargo basics | [`main.rs`](./00-getting-started/src/main.rs) • [`business_card.rs`](./00-getting-started/examples/business_card.rs) • [`execution_steps.rs`](./00-getting-started/examples/execution_steps.rs) |
| **01** | [**`01-variables-and-data-types`**](./01-variables-and-data-types/) | 🟢 Beginner | `let` vs `let mut`, `const`, shadowing, bit sizes, `as` casting, tuples & arrays | [`main.rs`](./01-variables-and-data-types/src/main.rs) • [`coffee_shop_bill.rs`](./01-variables-and-data-types/examples/coffee_shop_bill.rs) • [`character_stats_sheet.rs`](./01-variables-and-data-types/examples/character_stats_sheet.rs) |
| **02** | [**`02-control-flow-and-functions`**](./02-control-flow-and-functions/) | 🟢 Beginner | Statements vs expressions, `if/else`, `loop`, `while`, `for` ranges & loop labels | [`main.rs`](./02-control-flow-and-functions/src/main.rs) • [`atm_machine_simulator.rs`](./02-control-flow-and-functions/examples/atm_machine_simulator.rs) • [`grade_and_bmi_calculator.rs`](./02-control-flow-and-functions/examples/grade_and_bmi_calculator.rs) |
| **03** | [**`03-ownership-and-memory`**](./03-ownership-and-memory/) | 🟢 Beginner+ | Stack vs Heap, Ownership rules, Move vs Clone, Borrowing (`&` / `&mut`), Slices | [`main.rs`](./03-ownership-and-memory/src/main.rs) • [`library_book_checkout.rs`](./03-ownership-and-memory/examples/library_book_checkout.rs) • [`log_parser_slices.rs`](./03-ownership-and-memory/examples/log_parser_slices.rs) |
| **04** | [**`04-structs-and-enums`**](./04-structs-and-enums/) | 🟡 Intermediate | `struct`, `impl` methods, data-carrying `enum`s, `Option<T>` (no `null`!), `match` | [`main.rs`](./04-structs-and-enums/src/main.rs) • [`ecommerce_order_lifecycle.rs`](./04-structs-and-enums/examples/ecommerce_order_lifecycle.rs) • [`vending_machine.rs`](./04-structs-and-enums/examples/vending_machine.rs) |
| **05** | [**`05-collections-and-strings`**](./05-collections-and-strings/) | 🟡 Intermediate | Dynamic `Vec<T>`, UTF-8 `String` vs `&str` byte safety, `HashMap<K, V>` | [`main.rs`](./05-collections-and-strings/src/main.rs) • [`shopping_cart_and_inventory.rs`](./05-collections-and-strings/examples/shopping_cart_and_inventory.rs) • [`student_gradebook.rs`](./05-collections-and-strings/examples/student_gradebook.rs) |
| **06** | [**`06-error-handling`**](./06-error-handling/) | 🟡 Intermediate | `panic!` vs `Result<T, E>`, `?` propagation, custom error enums & `From` | [`main.rs`](./06-error-handling/src/main.rs) • [`bank_transfer_validator.rs`](./06-error-handling/examples/bank_transfer_validator.rs) • [`user_registration_parser.rs`](./06-error-handling/examples/user_registration_parser.rs) |
| **07** | [**`07-generics-and-traits`**](./07-generics-and-traits/) | 🟡 Intermediate | Generics `<T>`, `trait` contracts, `Box<dyn Trait>`, lifetimes `'a` demystified | [`main.rs`](./07-generics-and-traits/src/main.rs) • [`payment_gateway_plugins.rs`](./07-generics-and-traits/examples/payment_gateway_plugins.rs) • [`generic_stats_tracker.rs`](./07-generics-and-traits/examples/generic_stats_tracker.rs) |
| **08** | [**`08-iterators-and-closures`**](./08-iterators-and-closures/) | 🟠 Advanced | Closures `\|x\|`, `.iter()`, `.filter_map()`, `.zip()`, `.fold()`, zero-cost loops | [`main.rs`](./08-iterators-and-closures/src/main.rs) • [`ecommerce_product_filter.rs`](./08-iterators-and-closures/examples/ecommerce_product_filter.rs) • [`server_log_analytics.rs`](./08-iterators-and-closures/examples/server_log_analytics.rs) |
| **09** | [**`09-modules-cargo-and-testing`**](./09-modules-cargo-and-testing/) | 🟠 Advanced | `lib.rs` vs `main.rs`, `mod`, `pub`, privacy encapsulation, `#[test]` & doc-tests | [`lib.rs`](./09-modules-cargo-and-testing/src/lib.rs) • [`main.rs`](./09-modules-cargo-and-testing/src/main.rs) • [`password_strength_auditor.rs`](./09-modules-cargo-and-testing/examples/password_strength_auditor.rs) • [`blog_post_analyzer.rs`](./09-modules-cargo-and-testing/examples/blog_post_analyzer.rs) |
| **10** | [**`10-smart-pointers-and-concurrency`**](./10-smart-pointers-and-concurrency/) | 🟠 Advanced | `Box<T>`, `Rc<T>`, `Arc<Mutex<T>>`, `mpsc` channels & zero-clone `thread::scope` | [`main.rs`](./10-smart-pointers-and-concurrency/src/main.rs) • [`parallel_word_counter.rs`](./10-smart-pointers-and-concurrency/examples/parallel_word_counter.rs) • [`live_ticket_booking.rs`](./10-smart-pointers-and-concurrency/examples/live_ticket_booking.rs) |
| **11** | [**`11-rust-for-ai-and-ml`**](./11-rust-for-ai-and-ml/) | 🟣 AI Focus | Pure-Rust Tokenizer, Softmax, Cosine Vector Search, Perceptron, RAG & Regression | [`main.rs`](./11-rust-for-ai-and-ml/src/main.rs) • [`mini_rag_search_engine.rs`](./11-rust-for-ai-and-ml/examples/mini_rag_search_engine.rs) • [`linear_regression_house_prices.rs`](./11-rust-for-ai-and-ml/examples/linear_regression_house_prices.rs) |
| **12** | [**`12-capstone-mini-project`**](./12-capstone-mini-project/) | 🟣 Capstone | 2 Complete CLI Apps: Smart Study Tracker + Exact-Cent Personal Budget Analyzer | [`main.rs`](./12-capstone-mini-project/src/main.rs) • [`personal_expense_tracker.rs`](./12-capstone-mini-project/examples/personal_expense_tracker.rs) |

---

## ▶️ How to Use This Repository

### 📖 Way 1: Browse Directly in Your Browser (Zero Setup)
1. Skim [**`GLOSSARY.md`**](./GLOSSARY.md) first if you are brand-new to coding.
2. Open any numbered folder (`00` through `12`) to read its illustrated `README.md`, inspect the `.rs` files, and try the collapsible `<details>` practice exercises!

### 💻 Way 2: Clone & Run Any Module or Real-World Example Locally
This repository is a single **Cargo Workspace** with zero external dependencies — everything compiles out of the box in seconds:

```bash
# 1. Clone the repository
git clone https://github.com/fikrethn/Rust-Programming-Language.git
cd Rust-Programming-Language

# 2. Run any module's main interactive walkthrough:
cargo run -p getting-started
cargo run -p ownership-and-memory
cargo run -p rust-for-ai-and-ml

# 3. Run any module's real-world hands-on `--example` mini-apps:
cargo run -p variables-and-data-types --example coffee_shop_bill
cargo run -p control-flow-and-functions --example atm_machine_simulator
cargo run -p error-handling --example bank_transfer_validator
cargo run -p smart-pointers-and-concurrency --example live_ticket_booking
cargo run -p rust-for-ai-and-ml --example mini_rag_search_engine
cargo run -p capstone-mini-project --example personal_expense_tracker

# 4. Run all 70+ unit & documentation tests across the entire workspace:
cargo test --workspace --all-targets && cargo test --workspace --doc
```

---

## ⚡ Quick Cheat Sheet

### 🧰 Essential `cargo` Commands

| Command | What It Does |
| :--- | :--- |
| `cargo new my_app` | Creates a brand-new Rust project folder |
| `cargo run` | Compiles and runs your code in development mode |
| `cargo check` | Quickly checks your code for errors without building an executable |
| `cargo build --release` | Builds a maximum-speed optimized binary for production |
| `cargo test` | Runs all unit and integration tests |
| `cargo clippy` | Runs Rust's linter to suggest cleaner, more idiomatic code |
| `cargo fmt` | Automatically formats all `.rs` files cleanly |

### 🔤 Rust Syntax at a Glance

```rust
fn main() {
    let name = "Ferris";            // Immutable variable (cannot change)
    let mut score = 10;             // Mutable variable (can change)
    score += 5;

    let items = vec![1, 2, 3, 4];   // Growable list (Vector)
    let doubled: Vec<i32> = items   // Functional iterator pipeline
        .iter()
        .map(|n| n * 2)
        .collect();

    println!("Hello {name}! Score: {score}, Doubled: {doubled:?}");
}
```

---

## 🤝 Contributing & Feedback

Found a typo, want to add an extra example, or improve an explanation for beginners?
1. Fork this repository
2. Create a feature branch (`git checkout -b improve-module-03`)
3. Run `cargo test --workspace` to make sure everything compiles cleanly
4. Open a Pull Request!

If this repository helped you understand Rust, consider giving it a **⭐ Star** on GitHub so other learners can discover it too!

---

<div align="center">

Built with 🦀 and ❤️ to make systems & AI programming accessible to everyone.  
Licensed under the [MIT License](./LICENSE).

</div>
