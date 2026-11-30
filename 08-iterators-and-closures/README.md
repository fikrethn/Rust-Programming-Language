# ⚡ Module 08: Closures & Zero-Cost Iterators

<div align="center">

[⬅️ Previous: 07 Generics & Traits](../07-generics-and-traits/README.md) • [🏠 Home](../README.md) • [➡️ Next: 09 Modules, Cargo & Testing](../09-modules-cargo-and-testing/README.md)

![Level: Advanced](https://img.shields.io/badge/Level-Advanced-ff7b29?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-cargo%20run-f74c00?style=flat-square)

</div>

---

## 🎯 1. Closures (`|x| ...`): Pocket-Sized Anonymous Functions

A **closure** is a mini function you can write right inline, store in a variable, or pass to `.map()` and `.filter()`. Even better: closures can **capture variables** from their surrounding scope!

```rust
let tax_rate = 1.20;
let add_tax = |price: f64| price * tax_rate; // Captures `tax_rate` automatically!

println!("Total: {:.2}", add_tax(100.0));    // 120.00
```

---

## 🏭 2. Iterator Pipelines (Clean Like Python, Fast Like C!)

Think of an **iterator** as an assembly line conveyor belt: items roll down the belt one by one, passing through stations like `.filter()` and `.map()` before being gathered by `.collect()` or `.sum()`.

```mermaid
flowchart LR
    Raw["[1, 2, 3, 4, 5, 6]"] --> Iter[".iter()"]
    Iter --> Filter[".filter(|n| n is even)\n-> 2, 4, 6"]
    Filter --> Map[".map(|n| n * 10)\n-> 20, 40, 60"]
    Map --> Collect[".collect::&lt;Vec&lt;_&gt;&gt;()\n-> vec![20, 40, 60]"]
```

### 🔑 Common Iterator Methods

| Method | Kind | What It Does |
| :--- | :---: | :--- |
| `.iter()` | Producer | Borrows each item (`&T`) lazily |
| `.map(\|x\| ...)` | Adapter | Transforms each item into something new |
| `.filter(\|x\| ...)` | Adapter | Keeps only items where the condition returns `true` |
| `.enumerate()` | Adapter | Pairs each item with its index `(0, item), (1, item)...` |
| `.collect()` | Consumer | Pulls items off the belt into a `Vec`, `HashMap`, or `String` |
| `.sum()` / `.fold(...)` | Consumer | Combines all items into a single final result |

> [!IMPORTANT]
> **Laziness + Zero-Cost Abstraction:** Iterators do **zero work** until a consumer (like `.collect()` or `.sum()`) runs! At compile time, Rust fuses the entire chain into a single tight machine-code loop — **zero extra arrays allocated in between!**

---

## ▶️ Run the Code in This Folder

Open [`src/main.rs`](./src/main.rs) and run:

```bash
cd 08-iterators-and-closures
cargo run
```

---

## 🧪 Mini Practice Challenges

1. Use `.iter().filter(...).count()` to count how many temperatures in a slice exceed `30.0`.
2. Use `(1..=10).map(|n| n * n).sum::<u32>()` to compute the sum of squares from 1 to 10 in one line!

---

<div align="center">

[⬅️ Previous: 07 Generics & Traits](../07-generics-and-traits/README.md) • [🏠 Home](../README.md) • [➡️ Next: 09 Modules, Cargo & Testing](../09-modules-cargo-and-testing/README.md)

</div>
