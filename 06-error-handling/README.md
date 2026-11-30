# 🛡️ Module 06: Bulletproof Error Handling (`Result` & `?`)

<div align="center">

[⬅️ Previous: 05 Collections & Strings](../05-collections-and-strings/README.md) • [🏠 Home](../README.md) • [➡️ Next: 07 Generics & Traits](../07-generics-and-traits/README.md)

![Level: Intermediate](https://img.shields.io/badge/Level-Intermediate-ffb347?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-cargo%20run-f74c00?style=flat-square)

</div>

---

## 🚦 How Rust Thinks About Errors

In languages with `try / catch` exceptions, *any* function can secretly throw an error and crash your server if you didn't read its docs carefully.

Rust makes errors **visible right in the function's return type** by separating failures into two clear categories:

| Category | Tool | Real-World Example | What Happens? |
| :--- | :--- | :--- | :--- |
| **Unrecoverable Bug** | `panic!("...")` | Broken internal invariant / array index `999` | Safely unwinds stack & stops immediately |
| **Recoverable Failure** | **`Result<T, E>`** | Missing config file, invalid user input, network timeout | Caller handles `Ok(val)` or `Err(reason)` explicitly! |

---

## 📦 Meet `Result<T, E>`

Just like `Option<T>`, `Result<T, E>` is a simple built-in enum:

```rust
enum Result<T, E> {
    Ok(T),  // ✅ Operation succeeded -> gives you value `T`
    Err(E), // ❌ Operation failed    -> gives you error details `E`
}
```

---

## ✨ The Magic `?` Operator (Clean Error Propagation)

Instead of writing nested `match` blocks everywhere, putting **`?`** at the end of a `Result`-returning call does this automatically:
- If `Ok(value)` → unwraps `value` and keeps going!
- If `Err(err)` → **immediately returns `Err(err)`** from the current function to the caller!

```mermaid
flowchart LR
    Step1["parse_port(raw)?"]
    Step1 -- "Ok(8080)" --> Step2["validate_range(8080)?"]
    Step1 -- "Err(InvalidNumber)" --> EarlyExit["↩️ Return Err immediately!"]
    Step2 -- "Ok(8080)" --> Done["✅ Return Ok(8080)"]
    Step2 -- "Err(ReservedPort)" --> EarlyExit
```

```rust
fn parse_and_double(input: &str) -> Result<i32, std::num::ParseIntError> {
    let number: i32 = input.trim().parse()?; // 👈 One character replaces 6 lines of boilerplate!
    Ok(number * 2)
}
```

> [!WARNING]
> **Avoid `.unwrap()` in production!** Calling `.unwrap()` tells Rust: *"Give me the `Ok` value, or `panic!` and crash if it's `Err`."* Great for quick prototypes or tests — in real apps, prefer `match`, `.unwrap_or(...)`, or `?`!

---

## ▶️ Run the Code in This Folder

Check out [`src/main.rs`](./src/main.rs) and run:

```bash
cd 06-error-handling
cargo run
```

---

## 🧪 Mini Practice Challenges

1. Add a `NegativeDeposit` error variant to `BankError` and reject deposits `<= 0.0`.
2. Chain two calls using `?` inside a `transfer` function that withdraws from Account A and deposits into Account B.

---

<div align="center">

[⬅️ Previous: 05 Collections & Strings](../05-collections-and-strings/README.md) • [🏠 Home](../README.md) • [➡️ Next: 07 Generics & Traits](../07-generics-and-traits/README.md)

</div>
