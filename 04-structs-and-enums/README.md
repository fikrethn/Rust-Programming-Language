# 🧩 Module 04: Structs, Enums & Pattern Matching

<div align="center">

[⬅️ Previous: 03 Ownership & Memory](../03-ownership-and-memory/README.md) • [🏠 Home](../README.md) • [➡️ Next: 05 Collections & Strings](../05-collections-and-strings/README.md)

![Level: Intermediate](https://img.shields.io/badge/Level-Intermediate-ffb347?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-cargo%20run-f74c00?style=flat-square)

</div>

---

## 🏗️ `struct`: Build Your Own Custom Blueprints

Numbers and strings are great, but real apps model **Users**, **Products**, **Sensors**, or **AI Models**. A **`struct`** groups named fields together, and an **`impl`** block attaches methods (actions) to it!

```rust
#[derive(Debug)] // Lets us print the struct easily with `{:?}`
struct Robot {
    name: String,
    battery: u8,
}

impl Robot {
    // Associated constructor (called with `Robot::new(...)`)
    fn new(name: &str) -> Self {
        Self { name: name.to_string(), battery: 100 }
    }

    // Method borrowing `&self`
    fn is_ready(&self) -> bool {
        self.battery >= 20
    }
}
```

---

## 🎭 `enum`: One Type, Rich Possibilities

While a `struct` holds *Field A **AND** Field B*, an **`enum`** represents *Variant A **OR** Variant B **OR** Variant C* — and in Rust, **each variant can carry its own data!**

```mermaid
flowchart TD
    Payment["💳 enum PaymentMethod"]
    Payment --> Cash["💵 Cash"]
    Payment --> Card["💳 CreditCard { last4: String }"]
    Payment --> Crypto["🪙 Crypto { wallet: String, amount_btc: f64 }"]
```

---

## 🚫 Why Rust Has NO `null` (`Option<T>`)

Tony Hoare, who invented `null` references in 1965, famously called it his **"Billion-Dollar Mistake"** (`NullPointerException`, `TypeError: Cannot read properties of undefined`).

Rust **completely eliminated `null`**. Whenever a value might be missing, Rust uses a built-in enum called **`Option<T>`**:

```rust
enum Option<T> {
    Some(T), // ✅ Present: wraps the actual value!
    None,    // 📭 Absent: safely signals nothing is there!
}
```

You **cannot** accidentally use an `Option<i32>` as an `i32` until you check whether it is `Some` or `None`!

---

## 🎯 `match`: The Compiler-Verified Decision Machine

`match` inspects an enum and forces you to handle **every single case**. Forget one variant and your code won't even compile!

```rust
match maybe_discount {
    Some(percent) => println!("🎉 Apply {percent}% discount!"),
    None          => println!("No discount code applied."),
}
```

> [!TIP]
> Only care about **one** specific variant? Use the concise `if let` shorthand:
> ```rust
> if let Some(percent) = maybe_discount {
>     println!("Saved {percent}%!");
> }
> ```

---

## ▶️ Run the Code in This Folder

Explore [`src/main.rs`](./src/main.rs) and run:

```bash
cd 04-structs-and-enums
cargo run
```

---

## 🧪 Mini Practice Challenges

1. Add a `recharge(&mut self)` method to `SensorNode` that resets battery back to `100`.
2. Add a new variant `Disconnected` to `DeviceState` and watch how the compiler points you straight to `match` so you handle it safely!

---

<div align="center">

[⬅️ Previous: 03 Ownership & Memory](../03-ownership-and-memory/README.md) • [🏠 Home](../README.md) • [➡️ Next: 05 Collections & Strings](../05-collections-and-strings/README.md)

</div>
