# 📦 Module 01: Variables, Mutability & Data Types

<div align="center">

[⬅️ Previous: 00 Getting Started](../00-getting-started/README.md) • [🏠 Home](../README.md) • [➡️ Next: 02 Control Flow & Functions](../02-control-flow-and-functions/README.md)

![Level: Beginner](https://img.shields.io/badge/Level-Beginner-2ea043?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-cargo%20run-f74c00?style=flat-square)

</div>

---

## 🏷️ What is a Variable?

Think of a **variable** as a **labeled storage box** in your computer's memory. Instead of remembering memory address `0x7ffee4b8`, you put a value inside a box labeled `score`!

### 🔒 Rust's Golden Surprise: Immutable by Default

In most languages, any variable can be overwritten accidentally anywhere in your code. In Rust, **boxes are sealed shut by default** (`let`), unless you explicitly unlock them with **`mut`** (*mutable*).

```mermaid
flowchart LR
    subgraph Sealed["🔒 Immutable: let x = 5;"]
        S1["Read x ✅"]
        S2["Change x = 6 ❌ Compiler Error!"]
    end

    subgraph Unlocked["🔓 Mutable: let mut y = 5;"]
        M1["Read y ✅"]
        M2["Change y = 6 ✅ Allowed!"]
    end
```

```rust
let birth_year = 2001;       // 🔒 Cannot be changed later
let mut score = 0;           // 🔓 Can be updated!
score = 10;                  // ✅ Works!

const MAX_PLAYERS: u32 = 4;  // 🏛️ Constant: fixed forever at compile time (type required)
```

> [!TIP]
> **Why default to immutable?** When reading 1,000 lines of code, seeing `let config = ...` gives you instant peace of mind: *nothing further down can secretly mutate `config`!*

### 🌗 Shadowing (Re-binding a Name)

Rust lets you declare a **brand-new** variable with the same name using `let` again — even changing its data type! This is super clean when transforming input data:

```rust
let spaces = "   ";          // Type: text (&str)
let spaces = spaces.len();   // Type: number (usize = 3) — no need for `spaces_count_num`!
```

---

## 🧱 Rust's Core Data Types

Rust is **statically typed** (it knows every variable's exact type before running), yet **type inference** means it usually figures out the type automatically!

### 1️⃣ Scalar Types (Single Values)

| Category | Common Types | Example | Notes |
| :--- | :--- | :--- | :--- |
| **Signed Integers** | `i8`, `i16`, `i32` *(default)*, `i64`, `i128` | `-42`, `1_000_000` | Can be negative or positive (`_` improves readability!) |
| **Unsigned Integers** | `u8`, `u16`, `u32`, `u64`, `usize` | `0`, `255` | Only `0` and positive numbers (`usize` = collection index size) |
| **Floating-Point** | `f32`, `f64` *(default)* | `3.14159`, `-0.5` | Decimal numbers (`f32` is heavily used in AI tensors!) |
| **Boolean** | `bool` | `true`, `false` | Used in `if` conditions |
| **Character** | `char` | `'A'`, `'🦀'`, `'∑'` | Single quotes! Full 4-byte Unicode (emojis work natively!) |

### 2️⃣ Compound Types (Grouping Values Together)

| Type | Fixed Size? | Mixed Types Allowed? | Example & Access |
| :--- | :---: | :---: | :--- |
| **Tuple** | ✅ Yes | ✅ Yes | `let user = ("Ada", 28, true);` → access with `user.0` |
| **Array** | ✅ Yes | ❌ Same type only | `let days = ["Mon", "Tue", "Wed"];` → access with `days[0]` |

> [!WARNING]
> **Out-of-Bounds Safety:** In C/C++, reading `days[99]` reads garbage or secret memory! In Rust, array bounds are checked — Rust immediately stops safely rather than leaking memory.

---

## ▶️ Run the Code in This Folder

Check out [`src/main.rs`](./src/main.rs) and run:

```bash
cd 01-variables-and-data-types
cargo run
```

---

## 🧪 Mini Practice Challenges

1. Create a mutable `temperature_celsius: f64` variable, convert it to Fahrenheit (`C * 1.8 + 32.0`), and print both.
2. Create a tuple representing a 3D point `(f32, f32, f32)` and destructure it with `let (x, y, z) = point;`.

---

<div align="center">

[⬅️ Previous: 00 Getting Started](../00-getting-started/README.md) • [🏠 Home](../README.md) • [➡️ Next: 02 Control Flow & Functions](../02-control-flow-and-functions/README.md)

</div>
