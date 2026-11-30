# 🏗️ Module 09: Modules, Crates & Automated Testing

<div align="center">

[⬅️ Previous: 08 Iterators & Closures](../08-iterators-and-closures/README.md) • [🏠 Home](../README.md) • [➡️ Next: 10 Smart Pointers & Concurrency](../10-smart-pointers-and-concurrency/README.md)

![Level: Advanced](https://img.shields.io/badge/Level-Advanced-ff7b29?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-cargo%20test-2ea043?style=flat-square)

</div>

---

## 📦 Crates, Packages & Modules Explained Simply

As your codebase grows from 50 lines to 50,000 lines, keeping everything inside `main.rs` becomes messy. Here is how Rust organizes code cleanly:

| Term | Real-World Analogy | What It Is |
| :--- | :--- | :--- |
| **Package** | 🏢 The Warehouse | A folder with a `Cargo.toml` file |
| **Crate** | 📦 A Shipped Box | Either a **Library** (`src/lib.rs`) reusable by others, or a **Binary** (`src/main.rs`) you run |
| **Module (`mod`)** | 🗂️ Labeled Drawers | Sub-namespaces inside a crate (`mod math { ... }`) |
| **`pub`** | 🚪 Unlocked Door | Items are **private by default**! Add `pub` to expose functions/structs outside a module |
| **`use`** | ⚡ Shortcut Alias | Brings a long path (`use crate::math::stats::mean;`) into scope |

```mermaid
flowchart TD
    Pkg["📦 09-modules-cargo-and-testing"]
    Pkg --> Lib["📚 src/lib.rs (Library Crate)\npub mod math\npub mod text_utils"]
    Pkg --> Bin["🚀 src/main.rs (Binary Crate)\nCalls into lib.rs!"]
    Lib --> Tests["🧪 #[cfg(test)] mod tests\nVerified by `cargo test`"]
```

---

## 🧪 Built-In First-Class Testing (`cargo test`)

Unlike C++ (where setting up a test framework can take hours), Rust ships a **complete test runner right out of the box**!

```rust
#[cfg(test)] // 👈 Compiled ONLY when you run `cargo test` (zero bloat in production!)
mod tests {
    use super::*;

    #[test]
    fn addition_works() {
        assert_eq!(2 + 3, 5);
        assert!(5 > 1);
    }

    #[test]
    #[should_panic(expected = "divide by zero")]
    fn rejects_zero_divisor() {
        divide(10, 0);
    }
}
```

> [!TIP]
> **Doc-Tests Are Magical!** Even code blocks written inside `///` documentation comments in `lib.rs` are **compiled and tested** by `cargo test` — so your documentation examples never go out of date!

---

## ▶️ Run & Test This Folder

Notice this module has **both** [`src/lib.rs`](./src/lib.rs) and [`src/main.rs`](./src/main.rs)!

```bash
cd 09-modules-cargo-and-testing
cargo run
cargo test
```

---

## 🧪 Mini Practice Challenges

1. Add `pub fn median(nums: &mut [f64]) -> Option<f64>` inside `pub mod stats` in [`src/lib.rs`](./src/lib.rs).
2. Write two `#[test]` functions covering odd-length and even-length slices, then run `cargo test`!

---

<div align="center">

[⬅️ Previous: 08 Iterators & Closures](../08-iterators-and-closures/README.md) • [🏠 Home](../README.md) • [➡️ Next: 10 Smart Pointers & Concurrency](../10-smart-pointers-and-concurrency/README.md)

</div>
