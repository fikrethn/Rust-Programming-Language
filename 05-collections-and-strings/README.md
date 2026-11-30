# 📚 Module 05: Collections — Vectors, Strings & HashMaps

<div align="center">

[⬅️ Previous: 04 Structs & Enums](../04-structs-and-enums/README.md) • [🏠 Home](../README.md) • [➡️ Next: 06 Error Handling](../06-error-handling/README.md)

![Level: Intermediate](https://img.shields.io/badge/Level-Intermediate-ffb347?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-cargo%20run-f74c00?style=flat-square)

</div>

---

## 🎒 Why Collections?

Arrays (`[i32; 4]`) have a fixed size baked in at compile time. In real life, you rarely know ahead of time how many messages a chat room will receive or how many words are in a document! Rust's **Collections** live on the **Heap**, meaning they can **grow and shrink dynamically** at runtime.

```mermaid
flowchart LR
    C["📦 Standard Collections"]
    C --> V["📋 Vec&lt;T&gt;\nGrowable list in order"]
    C --> S["🔤 String\nGrowable UTF-8 text"]
    C --> H["🗂️ HashMap&lt;K, V&gt;\nFast key-to-value dictionary"]
```

---

## 1️⃣ `Vec<T>`: The Dynamic List (Vector)

```rust
let mut tasks: Vec<&str> = Vec::new();
tasks.push("Install Rust");
tasks.push("Learn Ownership");

// Or initialize quickly with the `vec!` macro:
let mut scores = vec![90, 85, 98];
scores.push(100);
```

### 🛡️ Safe Reading: `[i]` vs `.get(i)`

| Syntax | Returns | What happens if index `99` doesn't exist? |
| :--- | :--- | :--- |
| `scores[99]` | `i32` | 💥 Program panics (stops immediately) |
| `scores.get(99)` | `Option<&i32>` | ✅ Safely returns `None` — zero crash! |

---

## 2️⃣ `String` vs `&str`: UTF-8 Text Done Right

Beginners often ask why Rust has **two** common string types:

| Type | Analogy | Owned or Borrowed? | Can Grow? |
| :--- | :--- | :---: | :---: |
| **`String`** | 📓 Your own notebook | Owned (Heap) | ✅ Yes (`.push_str(...)`) |
| **`&str`** | 🔍 Looking at a page in someone's notebook | Borrowed slice | ❌ Read-only view |

> [!NOTE]
> Every Rust string is **guaranteed valid UTF-8**, so international scripts (`"Merhaba"`, `"こんにちは"`, `"🦀🤖"`) work natively out of the box! Because UTF-8 characters take 1 to 4 bytes, iterate with `.chars()` instead of indexing `s[0]`.

---

## 3️⃣ `HashMap<K, V>`: Key-Value Dictionary

Need instant lookups by name or ID (like a phonebook or word-frequency counter)? Reach for `std::collections::HashMap`:

```rust
use std::collections::HashMap;

let mut inventory = HashMap::new();
inventory.insert("GPU_A100", 8);

// `.entry(...).or_insert(...)` inserts a default ONLY if the key is missing!
*inventory.entry("GPU_H100").or_insert(0) += 4;
```

---

## ▶️ Run the Code in This Folder

Open [`src/main.rs`](./src/main.rs) and run:

```bash
cd 05-collections-and-strings
cargo run
```

---

## 🧪 Mini Practice Challenges

1. Given a `Vec<i32>`, compute its average as an `f64`.
2. Modify the word frequency counter in [`src/main.rs`](./src/main.rs) so `"Rust"` and `"rust"` count as the same word (`.to_lowercase()`).

---

<div align="center">

[⬅️ Previous: 04 Structs & Enums](../04-structs-and-enums/README.md) • [🏠 Home](../README.md) • [➡️ Next: 06 Error Handling](../06-error-handling/README.md)

</div>
