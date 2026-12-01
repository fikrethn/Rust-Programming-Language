# 🏗️ Module 09: Modules, Crates & Automated Testing

<div align="center">

[⬅️ Previous: 08 Iterators & Closures](../08-iterators-and-closures/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 10 Smart Pointers & Concurrency](../10-smart-pointers-and-concurrency/README.md)

![Level: Advanced](https://img.shields.io/badge/Level-Advanced-ff7b29?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-Lib%20%2B%203%20Programs-2ea043?style=flat-square)

</div>

---

## ☕ Zero-Code Everyday Analogy: A Restaurant Kitchen vs. The Dining Room

Imagine walking into a fine restaurant:
- 🍽️ **The Dining Room (`pub` Public API)**: Clean menu items customers are allowed to order (`pub fn make_espresso()`).
- 🚪 **The Back Kitchen (Private by Default!)**: Internal prep stations, secret spice ratios, and dishwashers (`fn calibrate_boiler_pressure()`). Customers **cannot** wander behind the counter and twist random valves!
- 🗂️ **Labeled Stations (`mod`)**: The pastry station (`mod bakery`), the grill (`mod grill`), and beverages (`mod bar`) keep 50 chefs from bumping into each other.
- 🧪 **Quality Taste-Testers (`#[test]`)**: Before opening every morning, automated checks taste every sauce to prove yesterday's recipe change didn't break today's soup!

```mermaid
flowchart TD
    Pkg["📦 Package Folder (Cargo.toml)"]
    Pkg --> Lib["📚 Library Crate (src/lib.rs)\nReusable engine imported by binaries & tests"]
    Pkg --> Bin["🚀 Binary Crate (src/main.rs)\nExecutable front door calling into lib.rs"]
    Pkg --> Ex["🛠️ Examples (examples/*.rs)\nStandalone demos using your library!"]
    Lib --> ModA["🗂️ pub mod stats"]
    Lib --> ModB["🗂️ pub mod security"]
    Lib --> ModC["🗂️ pub mod text_utils"]
```

---

## 🌍 How Rust Compares to Python, JavaScript/Node & C++

| Feature | 🐍 Python | 🟨 Node.js / JS | ⚙️ C++ | 🦀 **Rust** |
| :--- | :--- | :--- | :--- | :--- |
| **Package Manager** | Fragmented (`pip`, `poetry`, `conda`, `uv`) | `npm` / `pnpm` / `yarn` | Manual CMake / vcpkg | **One official `cargo` + [crates.io](https://crates.io)** |
| **Privacy Default** | Everything public (`_hint` is just polite!) | Explicit `export` | Header `.h` vs `.cpp` | **Private by default — unlock with `pub`** |
| **Unit Test Runner** | `pytest` (external install) | `vitest` / `jest` (config needed) | GoogleTest / Catch2 | **Built right into `cargo test`!** |
| **Tested Docs?** | Doctest (rarely used) | ❌ External plugins | ❌ Manual | ✅ **`///` Doc-comments compile & run as tests!** |

---

## 🔬 Concept-by-Concept & Line-by-Line Dissection

### 1️⃣ `src/lib.rs` vs `src/main.rs` (Why Real Projects Have Both!)

Up until Module 08, our projects only had `src/main.rs`. Professional Rust projects put **95% of their logic in `src/lib.rs`** (the *Library Crate*) and keep `src/main.rs` tiny! Why?
1. Other programs and `examples/*.rs` files can **import** functions from `src/lib.rs` (they cannot import from `src/main.rs`!).
2. Documentation tests (`///`) automatically run on `src/lib.rs`.

---

### 2️⃣ `mod`, `pub`, `use`, `crate::` & `super::` Explained

```rust
mod billing {
    // 🔒 Private helper: ONLY code inside `billing` can call this!
    fn round_cents(val: f64) -> f64 {
        (val * 100.0).round() / 100.0
    }

    // 🚪 `pub` unlocks the door so outside callers can use `billing::add_vat`!
    pub fn add_vat(price: f64) -> f64 {
        round_cents(price * 1.20)
    }
}

// `use` creates a clean shortcut so we don't type `billing::add_vat` every time:
use billing::add_vat;
```

| Keyword | Plain-English File-Folder Analogy |
| :--- | :--- |
| **`mod name { ... }`** | Creates a sub-folder namespace *(or loads `src/name.rs` if written as `mod name;`!)* |
| **`pub`** | Marks a function, struct, **or struct field** as visible outside its module |
| **`crate::`** | Starts from the **root** of your crate (like `/home/...` absolute path) |
| **`super::`** | Steps **up one parent module** (like `../` in terminal paths!) |
| **`use path::Item;`** | Brings `Item` into scope as a convenient nickname |

> [!WARNING]
> **Struct Field Privacy Surprise:** Marking `pub struct User { pub username: String, password_hash: String }` makes `User` public and `username` public, while keeping `password_hash` **strictly private**! Callers must go through `User::new(...)` so they can never forge an unhashed password.

---

### 3️⃣ Built-In Automated Testing (`#[cfg(test)]` & `///` Doc-Tests)

```rust
/// Multiplies two numbers.
///
/// ```
/// use modules_cargo_and_testing::stats::clamp;
/// assert_eq!(clamp(15.0, 0.0, 10.0), 10.0);
/// ```
pub fn clamp(val: f64, low: f64, high: f64) -> f64 { ... }

#[cfg(test)] // 👈 Tells `rustc`: compile this module ONLY during `cargo test`!
mod tests {
    use super::*; // Pull in everything from the parent module above

    #[test]
    fn basic_equality_check() {
        assert_eq!(2 + 2, 4);      // Checks left == right (prints both if unequal!)
        assert_ne!(2 + 2, 5);      // Checks left != right
        assert!(10 > 3);           // Checks boolean condition is `true`
    }

    #[test]
    #[should_panic(expected = "invalid range")]
    fn catches_expected_panic() {
        clamp(5.0, 10.0, 2.0);     // Test PASSES only if this panics with "invalid range"!
    }
}
```

---

## 💥 Common Beginner Mistakes & Friendly Compiler Fixes

### Mistake 1: Calling a Function Inside a `pub mod` When the Function Forgot `pub`
```rust
pub mod math {
    fn double(x: i32) -> i32 { x * 2 } // 👈 Forgot `pub` on `fn`!
}
// math::double(4); ❌ error[E0603]: function `double` is private
```
**Analogy:** Unlocking the outer building door (`pub mod math`) doesn't automatically unlock every office door inside (`pub fn double`)!

### Mistake 2: Hyphens `-` vs Underscores `_` in Crate Imports
In `Cargo.toml`, package names often use hyphens (`name = "modules-cargo-and-testing"`). Inside `.rs` code, `-` means subtraction, so Rust automatically turns hyphens into underscores:
`use modules_cargo_and_testing::stats::mean;`!

---

## 🛠️ Hands-On Real-World Examples in This Folder

| File / Command | What It Demonstrates |
| :--- | :--- |
| `cargo test -p modules-cargo-and-testing` | Runs unit tests, panic tests & live `///` documentation tests! |
| `cargo run -p modules-cargo-and-testing` | Binary (`src/main.rs`) importing `stats`, `text_utils` & `security` from `src/lib.rs` |
| `cargo run -p modules-cargo-and-testing --example password_strength_auditor` | Audits enterprise passwords using encapsulated `security::PasswordReport` |
| `cargo run -p modules-cargo-and-testing --example blog_post_analyzer` | Generates URL slugs, reading-time estimates & word metrics for Markdown articles |

---

## 🧩 Practice Exercises (Try First, Then Peek!)

### Exercise 1: Encapsulated `ApiKey` Struct
Create a `mod auth` with a `pub struct ApiKey` whose inner `secret: String` field is **private**, exposing `pub fn new(raw: &str) -> Option<Self>` (requiring prefix `"sk-"`) and `pub fn masked(&self) -> String` (`"sk-***"`).

<details>
<summary>💡 View Solution</summary>

```rust
pub mod auth {
    pub struct ApiKey {
        secret: String, // Private! Outside code cannot print `key.secret`!
    }

    impl ApiKey {
        pub fn new(raw: &str) -> Option<Self> {
            if raw.starts_with("sk-") && raw.len() >= 8 {
                Some(Self { secret: raw.to_string() })
            } else {
                None
            }
        }

        pub fn masked(&self) -> String {
            format!("{}***", &self.secret[..5])
        }
    }
}
```
</details>

### Exercise 2: Median Helper + Unit Tests
Write `pub fn median(values: &[f64]) -> Option<f64>` and test both an odd-length slice `[10.0, 2.0, 5.0]` (`5.0`) and an even-length slice `[1.0, 2.0, 3.0, 4.0]` (`2.5`).

<details>
<summary>💡 View Solution</summary>

```rust
pub fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        Some(sorted[mid])
    } else {
        Some((sorted[mid - 1] + sorted[mid]) / 2.0)
    }
}
```
</details>

### Exercise 3: Write a `///` Doc-Test
Add a `///` documentation comment with a triple-backtick code block above any `pub fn` in [`src/lib.rs`](./src/lib.rs) and verify `cargo test -p modules-cargo-and-testing --doc` compiles and runs it!

<details>
<summary>💡 View Solution</summary>

```rust
/// Estimates reading time in minutes (at 200 words per minute, minimum 1 min).
///
/// ```
/// use modules_cargo_and_testing::text_utils::reading_time_minutes;
/// assert_eq!(reading_time_minutes("hello world"), 1);
/// ```
pub fn reading_time_minutes(text: &str) -> usize {
    let words = text.split_whitespace().count();
    words.div_ceil(200).max(1)
}
```
</details>

---

<div align="center">

[⬅️ Previous: 08 Iterators & Closures](../08-iterators-and-closures/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 10 Smart Pointers & Concurrency](../10-smart-pointers-and-concurrency/README.md)

</div>
