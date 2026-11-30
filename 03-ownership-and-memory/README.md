# 🔐 Module 03: Ownership, Borrowing & Memory (Rust's Superpower!)

<div align="center">

[⬅️ Previous: 02 Control Flow & Functions](../02-control-flow-and-functions/README.md) • [🏠 Home](../README.md) • [➡️ Next: 04 Structs & Enums](../04-structs-and-enums/README.md)

![Level: Core Rust](https://img.shields.io/badge/Level-Core%20Concept-f74c00?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-cargo%20run-f74c00?style=flat-square)

</div>

---

## 🌟 Why This Module Changes Everything

Every program uses computer memory (RAM). How does a language clean up memory when it is no longer needed?
- **Python / Java / Go:** Run a background janitor (*Garbage Collector*) that periodically freezes work to scan RAM.
- **C / C++:** Make *you* manually allocate and free RAM — forget once and your app leaks memory or crashes!
- **🦀 Rust:** Uses **Ownership** — 3 simple rules checked at compile time with **zero runtime cost**.

---

## 🍽️ Stack vs. Heap (Restaurant Analogy)

| Memory Region | Analogy | Speed | What Lives Here? |
| :--- | :--- | :---: | :--- |
| **Stack** | 🥞 A neat stack of cafeteria trays (fixed size, grab from top) | ⚡ Instant | Fixed-size values: `i32`, `f64`, `bool`, `[i32; 4]` |
| **Heap** | 🏢 Asking a restaurant host to find a table for a growing group | Fast (via pointer) | Growable/dynamic data: `String`, `Vec<T>` |

---

## 📜 The 3 Golden Rules of Ownership

1. **Every value in Rust has a single variable called its *owner*.**
2. **There can only be ONE owner at a time.**
3. **When the owner goes out of scope (`}`), the value is automatically dropped (freed)!**

### 🚚 Move vs. Copy vs. Clone

```mermaid
flowchart LR
    subgraph Move["🚚 Move (Heap Data: String)"]
        S1["s1 (invalidated ❌)"] -.->|"Ownership transferred!"| S2["s2 (sole owner ✅)"]
    end

    subgraph Clone["🧬 .clone() (Explicit Deep Copy)"]
        C1["a = String('Hi') ✅"] --> C2["b = a.clone() ✅"]
    end
```

```rust
let x = 42;
let y = x;                  // ✅ Simple numbers live on the Stack -> effortlessly Copied!

let s1 = String::from("AI");
let s2 = s1;                // 🚚 Ownership MOVES to `s2`! `s1` is retired so memory isn't freed twice!
// println!("{s1}");        // ❌ Compiler stops double-free / use-after-free bugs!

let s3 = s2.clone();        // 🧬 Explicit `.clone()` makes a fresh independent copy when needed.
```

---

## 🤝 Borrowing (`&`): Lend Without Giving Up Ownership!

Passing ownership everywhere would be annoying — imagine giving a friend the legal title to your house just so they can look at your living room! Instead, we lend a **reference (`&`)** — Rust calls this **borrowing**.

### 🚦 The Google Docs Rule of Borrowing

Think of sharing a Google Doc:
- 👀 **Shared Read-Only (`&T`)**: **Unlimited** people can *read* at the exact same time, as long as nobody is editing.
- ✍️ **Exclusive Mutable (`&mut T`)**: **Only ONE** person can *edit* at a time, and nobody else can even read until they finish!

```rust
let mut doc = String::from("Draft");

let r1 = &doc;       // 👀 Reader 1
let r2 = &doc;       // 👀 Reader 2 (multiple readers = 100% safe!)
println!("{r1} & {r2}"); // Readers finish here!

let editor = &mut doc; // ✍️ Single writer allowed now!
editor.push_str(" — Final");
```

> [!IMPORTANT]
> This single rule **mathematically eliminates data races** at compile time — one of the hardest bugs in computer science!

---

## 🍰 Slices (`&str` & `&[T]`): Safe Window Views

A **slice** lets you view a contiguous piece of a `String` or `Vec` without copying a single byte!

```rust
let phrase = String::from("Hello Rust");
let first_word: &str = &phrase[0..5];   // Views "Hello" with zero memory allocation!
```

---

## ▶️ Run the Code in This Folder

Read [`src/main.rs`](./src/main.rs) and run:

```bash
cd 03-ownership-and-memory
cargo run
```

---

## 🧪 Mini Practice Challenges

1. Write a function `append_crab(text: &mut String)` that appends `" 🦀"` without taking ownership.
2. Write a function `first_word(s: &str) -> &str` that returns everything up to the first space `' '`.

---

<div align="center">

[⬅️ Previous: 02 Control Flow & Functions](../02-control-flow-and-functions/README.md) • [🏠 Home](../README.md) • [➡️ Next: 04 Structs & Enums](../04-structs-and-enums/README.md)

</div>
