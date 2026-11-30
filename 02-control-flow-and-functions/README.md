# 🧭 Module 02: Functions & Control Flow

<div align="center">

[⬅️ Previous: 01 Variables & Data Types](../01-variables-and-data-types/README.md) • [🏠 Home](../README.md) • [➡️ Next: 03 Ownership & Memory](../03-ownership-and-memory/README.md)

![Level: Beginner](https://img.shields.io/badge/Level-Beginner-2ea043?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-cargo%20run-f74c00?style=flat-square)

</div>

---

## 🍳 Functions: Reusable Recipes

Instead of copy-pasting the same 10 lines of code everywhere, we package them into a **function** (`fn`). You hand it ingredients (*parameters*), and it hands back a finished dish (*return value*).

```rust
//         input a    input b    return type (`->`)
fn add_numbers(a: i32, b: i32) -> i32 {
    a + b   // 👈 Look closely: NO semicolon! This expression is returned!
}
```

### 💡 Crucial Rust Concept: Statements vs. Expressions

This tiny rule makes Rust code super expressive once it clicks:

| Kind | Ends with `;`? | Produces a Value? | Example |
| :--- | :---: | :---: | :--- |
| **Statement** | ✅ Yes | ❌ No (performs an action) | `let x = 5;` |
| **Expression** | ❌ **No** | ✅ **Yes (evaluates to a value!)** | `a + b` or `{ let y = 3; y * 2 }` |

> [!WARNING]
> If you accidentally put a semicolon at the end (`a + b;`), you turn that expression into a statement that returns `()` (*unit / nothing*), and Rust will kindly tell you: *"help: remove this semicolon to return this value"*.

---

## 🔀 Making Decisions with `if / else`

Because almost everything in Rust is an **expression**, you can even assign the result of an `if` directly to a variable!

```rust
let score = 85;

let grade = if score >= 90 {
    "A"
} else if score >= 80 {
    "B"
} else {
    "C"
};
```

> [!NOTE]
> Unlike Python or JavaScript, Rust never converts numbers into booleans automatically (`if 1` is an error; write `if count > 0`). Explicit code prevents subtle bugs!

---

## 🔁 Three Ways to Repeat Work (Loops)

```mermaid
flowchart TD
    Choose{"Which Loop Should I Use?"}
    Choose -->|"Repeat forever until `break`\n(and optionally return a value!)"| L1["♾️ loop { ... }"]
    Choose -->|"Repeat while a condition stays true"| L2["⏳ while ready { ... }"]
    Choose -->|"Step through a range or collection\n(Safest & most common!)"| L3["🎯 for n in 1..=5 { ... }"]
```

### Range Syntax Cheat Sheet
- `1..5` → `1, 2, 3, 4` *(exclusive of 5)*
- `1..=5` → `1, 2, 3, 4, 5` *(inclusive of 5!)*

```rust
for step in 1..=3 {
    println!("Training epoch {step}...");
}
```

---

## ▶️ Run the Code in This Folder

Explore [`src/main.rs`](./src/main.rs) and run:

```bash
cd 02-control-flow-and-functions
cargo run
```

---

## 🧪 Mini Practice Challenges

1. Write a function `is_even(n: i32) -> bool` (hint: `n % 2 == 0` with no semicolon!).
2. Write a `for` loop from `1..=15` that prints `"Fizz"` for multiples of 3, `"Buzz"` for multiples of 5, and `"FizzBuzz"` for multiples of both!

---

<div align="center">

[⬅️ Previous: 01 Variables & Data Types](../01-variables-and-data-types/README.md) • [🏠 Home](../README.md) • [➡️ Next: 03 Ownership & Memory](../03-ownership-and-memory/README.md)

</div>
